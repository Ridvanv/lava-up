import { describe, expect, it } from 'vitest';

import { createAuthHandler } from '../src/core/auth.ts';
import { AbortedError, RpcError } from '../src/core/errors.ts';
import type { Transport } from '../src/core/transport.ts';
import { createLiveCalls } from '../src/live/client.ts';
import { createLiveTransport } from '../src/live/connect.ts';
import { createLiveEvents } from '../src/live/events-client.ts';
import type { ConnectionStatus, LiveStreamError } from '../src/live/watch.ts';
import { concat, endStream, fakeFetch, frame, json, type Responder, streamResponse, until } from './helpers.ts';

const noTransport = (): Transport => {
  throw new Error('no REST transport in live tests');
};

function live(responders: Responder[], cookies = 'lavaup_csrf=csrf-1') {
  const { fetch, requests } = fakeFetch(...responders);
  const auth = createAuthHandler({ kind: 'browser-cookie', readCookies: () => cookies }, noTransport);
  const transport = createLiveTransport({ baseUrl: 'http://app/api/v1', fetch, auth, timeoutMs: 1000 });
  return { transport, requests };
}

const event = (id: string, cursor: string, payload: Record<string, unknown>) => ({
  event: { id, occurredAt: '2026-11-28T10:00:00Z', ...payload },
  cursor,
});

describe('unary LiveService calls', () => {
  it('sends proto JSON with CSRF and parses the typed result', async () => {
    const { transport, requests } = live([() => json(200, { sequence: '42', stateVector: 'AQI=' })]);
    const result = await createLiveCalls(transport).call('docSubscribe', { pageId: 'p1', connectionId: 'c1' });
    expect(result.sequence).toBe(42n);
    expect([...result.stateVector]).toEqual([1, 2]);
    const request = requests[0];
    expect(request?.url).toBe('http://app/api/v1/rpc/lavaup.live.v1.LiveService/DocSubscribe');
    expect(request?.headers.get('x-csrf-token')).toBe('csrf-1');
    expect(request?.credentials).toBe('same-origin');
    expect(JSON.parse(request?.body ?? '{}')).toEqual({ pageId: 'p1', connectionId: 'c1' });
  });

  it.each([
    ['unauthenticated', 401, 'unauthenticated'],
    ['permission_denied', 403, 'forbidden'],
    ['not_found', 404, 'not_found'],
    ['invalid_argument', 400, 'bad_request'],
    ['resource_exhausted', 429, 'too_many_requests'],
    ['unavailable', 503, 'service_unavailable'],
    ['internal', 500, 'internal_error'],
  ])('maps %s to RpcError with REST code %s', async (code, status, restCode) => {
    const { transport } = live([() => json(status, { code, message: 'nope' })]);
    const call = createLiveCalls(transport).call('docSync', { pageId: 'p', connectionId: 'c' });
    await expect(call).rejects.toBeInstanceOf(RpcError);
    await call.catch((error: unknown) => {
      expect(error).toMatchObject({ code, restCode, message: 'nope' });
    });
  });

  it('turns a caller abort into AbortedError', async () => {
    const controller = new AbortController();
    const { transport } = live([
      (request) =>
        new Promise((_resolve, reject) => {
          const fail = (): void => {
            reject(new DOMException('aborted', 'AbortError'));
          };
          if (request.signal?.aborted === true) {
            fail();
          }
          request.signal?.addEventListener('abort', fail);
        }),
    ]);
    const call = createLiveCalls(transport).call(
      'docUnsubscribe',
      { pageId: 'p', connectionId: 'c' },
      { signal: controller.signal },
    );
    controller.abort();
    await expect(call).rejects.toBeInstanceOf(AbortedError);
  });
});

const fastTiming = { baseDelayMs: 1, maxDelayMs: 5, resetAfterMs: 60_000, heartbeatTimeoutMs: 1000, random: () => 1 };

describe('Watch stream', () => {
  it('delivers typed events, resumes after the cursor and reconnects after the stream ends', async () => {
    const first = concat(
      frame(
        event('e1', 'c1', { notification: { id: 'n1', workspaceId: 'w', title: 'T', body: 'B', createdAt: 'now' } }),
      ),
      frame(event('e2', 'c1', { heartbeat: {} })),
    );
    const second = frame(event('e3', 'c2', { resync: { reason: 'lagged' } }));
    const { transport, requests } = live([
      () => streamResponse([first, endStream()]),
      () => streamResponse([second.slice(0, 3), second.slice(3), endStream()]),
      () => streamResponse([], { hold: new AbortController().signal }),
    ]);
    const events = createLiveEvents({
      transport,
      timing: fastTiming,
      canWatch: true,
      tabs: null,
      onUnauthenticated: () => undefined,
    });
    const titles: string[] = [];
    const reasons: string[] = [];
    const listener = (received: { payload: { title: string } }): void => {
      titles.push(received.payload.title);
    };
    events.on('notification', listener);
    events.on('notification', listener);
    events.on('resync', (received) => reasons.push(received.payload.reason));
    events.start();
    await until(() => reasons.length === 1);
    expect(titles).toEqual(['T']);
    const bodies = requests.map((request) => request.body);
    expect(bodies[0]?.endsWith('{}')).toBe(true);
    expect(bodies[1]).toContain('"cursor":"c1"');
    expect(requests[0]?.headers.get('content-type')).toBe('application/connect+json');
    events.dispose();
  });

  it('stops for good on unauthenticated', async () => {
    let signedOut = 0;
    const { transport, requests } = live([
      () => streamResponse([endStream({ code: 'unauthenticated', message: 'gone' })]),
    ]);
    const statuses: ConnectionStatus[] = [];
    const events = createLiveEvents({
      transport,
      timing: fastTiming,
      canWatch: true,
      tabs: null,
      onUnauthenticated: () => {
        signedOut += 1;
      },
    });
    events.onStatus((status) => statuses.push(status));
    events.start();
    await until(() => signedOut === 1);
    await new Promise((resolve) => setTimeout(resolve, 30));
    expect(requests).toHaveLength(1);
    expect(statuses.at(-1)).toBe('closed');
  });

  it('reports frames without an event and reconnects a silent stream', async () => {
    const errors: LiveStreamError[] = [];
    const hold = new AbortController();
    const { transport, requests } = live([
      () => streamResponse([frame({ cursor: 'x' })], { hold: hold.signal }),
      () => streamResponse([], { hold: hold.signal }),
    ]);
    const events = createLiveEvents({
      transport,
      timing: { ...fastTiming, heartbeatTimeoutMs: 30 },
      canWatch: true,
      tabs: null,
      onUnauthenticated: () => undefined,
    });
    events.onError((error) => errors.push(error));
    events.start();
    await until(() => requests.length >= 2);
    expect(errors[0]).toMatchObject({ kind: 'malformed-frame', frame: 1 });
    events.stop();
    hold.abort();
    expect(events.status).toBe('closed');
  });

  it('never opens a stream for strategies that cannot watch', () => {
    const { transport, requests } = live([() => json(500, {})]);
    const events = createLiveEvents({
      transport,
      timing: fastTiming,
      canWatch: false,
      tabs: null,
      onUnauthenticated: () => undefined,
    });
    events.start();
    expect(requests).toHaveLength(0);
  });
});
