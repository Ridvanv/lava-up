import { create, toBinary } from '@bufbuild/protobuf';
import { describe, expect, it } from 'vitest';

import { createAuthHandler } from '../src/core/auth.ts';
import type { Transport } from '../src/core/transport.ts';
import { EventEnvelopeSchema } from '../src/generated/proto/lavaup/live/v1/live_pb.ts';
import { createLiveTransport } from '../src/live/connect.ts';
import { createLiveEvents } from '../src/live/events-client.ts';
import { decodeTabMessage, encodeTabMessage, type TabEnvironment } from '../src/live/tab-leader.ts';
import { endStream, fakeFetch, frame, streamResponse, until } from './helpers.ts';

function fakeLocks(): LockManager {
  const queues = new Map<string, (() => void)[]>();
  const held = new Set<string>();
  function request<T>(name: string, callback: LockGrantedCallback<T>): Promise<Awaited<T>>;
  function request<T>(name: string, options: LockOptions, callback: LockGrantedCallback<T>): Promise<Awaited<T>>;
  function request<T>(
    name: string,
    optionsOrCallback: LockOptions | LockGrantedCallback<T>,
    maybeCallback?: LockGrantedCallback<T>,
  ): Promise<Awaited<T>> {
    const options = typeof optionsOrCallback === 'function' ? {} : optionsOrCallback;
    const callback = typeof optionsOrCallback === 'function' ? optionsOrCallback : maybeCallback;
    if (callback === undefined) {
      return Promise.reject(new TypeError('no callback'));
    }
    return new Promise((resolve, reject) => {
      const grant = (): void => {
        held.add(name);
        void Promise.resolve(callback(null))
          .then(resolve, reject)
          .finally(() => {
            held.delete(name);
            queues.get(name)?.shift()?.();
          });
      };
      options.signal?.addEventListener('abort', () => {
        const queue = queues.get(name) ?? [];
        const index = queue.indexOf(grant);
        if (index >= 0) {
          queue.splice(index, 1);
          reject(new DOMException('aborted', 'AbortError'));
        }
      });
      if (held.has(name)) {
        queues.set(name, [...(queues.get(name) ?? []), grant]);
      } else {
        grant();
      }
    });
  }
  return { request, query: () => Promise.resolve({ held: [], pending: [] }) };
}

describe('tab channel messages', () => {
  it('round-trips events and rejects malformed messages', () => {
    const envelope = create(EventEnvelopeSchema, {
      id: 'e',
      occurredAt: 't',
      payload: { case: 'resync', value: { reason: 'r' } },
    });
    const decoded = decodeTabMessage(encodeTabMessage({ type: 'event', envelope }));
    expect(decoded?.type === 'event' ? decoded.envelope.payload : null).toMatchObject({ case: 'resync' });
    expect(decodeTabMessage({ type: 'event', envelope: new Uint8Array([255, 255]) })).toBeNull();
    expect(
      decodeTabMessage({ type: 'event', envelope: toBinary(EventEnvelopeSchema, create(EventEnvelopeSchema)) }),
    ).toBeNull();
    expect(decodeTabMessage({ type: 'status', status: 'exploded' })).toBeNull();
    expect(decodeTabMessage('hello')).toBeNull();
    expect(decodeTabMessage({ type: 'cursor', cursor: 'c' })).toEqual({ type: 'cursor', cursor: 'c' });
  });
});

describe('tab leader election', () => {
  it('runs one stream for two tabs, shares its events, and hands over when the leader stops', async () => {
    const hold = new AbortController();
    const notification = frame({
      event: { id: 'e1', occurredAt: 't', resync: { reason: 'from-leader' } },
      cursor: 'c1',
    });
    const { fetch, requests } = fakeFetch(
      () => streamResponse([notification], { hold: hold.signal }),
      () => streamResponse([endStream()], { hold: null }),
    );
    const noRest = (): Transport => {
      throw new Error('unused');
    };
    const auth = createAuthHandler({ kind: 'browser-cookie', readCookies: () => '' }, noRest);
    const transport = createLiveTransport({ baseUrl: 'http://app/api/v1', fetch, auth, timeoutMs: 1000 });
    const tabs: TabEnvironment = { locks: fakeLocks(), openChannel: (name) => new BroadcastChannel(name) };
    const timing = { baseDelayMs: 1, maxDelayMs: 5, resetAfterMs: 60_000, heartbeatTimeoutMs: 5000, random: () => 1 };
    const make = () =>
      createLiveEvents({ transport, timing, canWatch: true, tabs, onUnauthenticated: () => undefined });

    const leader = make();
    const follower = make();
    const seen: string[] = [];
    follower.on('resync', (received) => seen.push(received.payload.reason));
    leader.start();
    follower.start();
    await until(() => seen.length === 1);
    expect(seen).toEqual(['from-leader']);
    expect(requests).toHaveLength(1);

    leader.stop();
    hold.abort();
    await until(() => requests.length >= 2);
    expect(requests[1]?.body).toContain('"cursor":"c1"');
    follower.dispose();
  });
});
