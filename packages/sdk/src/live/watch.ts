import { createClient, type Transport as ConnectTransport } from '@connectrpc/connect';

import { RpcError } from '../core/errors.ts';
import { type EventEnvelope, LiveService } from '../generated/proto/lavaup/live/v1/live_pb.ts';
import { toSdkError } from './connect.ts';

export type ConnectionStatus = 'idle' | 'connecting' | 'open' | 'reconnecting' | 'closed';

export interface LiveStreamError {
  readonly kind: 'malformed-frame' | 'stream-failed';
  readonly reason: string;
  readonly frame: number | null;
}

export interface WatchTiming {
  readonly baseDelayMs: number;
  readonly maxDelayMs: number;
  readonly resetAfterMs: number;
  readonly heartbeatTimeoutMs: number;
  readonly random?: () => number;
  readonly now?: () => number;
}

export interface WatchCallbacks {
  readonly onEnvelope: (envelope: EventEnvelope) => void;
  readonly onStatus: (status: ConnectionStatus) => void;
  readonly onError: (error: LiveStreamError) => void;
  readonly onCursor: (cursor: string) => void;
  readonly onUnauthenticated: () => void;
}

const MALFORMED_LIMIT = 3;

export function backoffDelay(attempt: number, timing: WatchTiming): number {
  const ceiling = Math.min(timing.maxDelayMs, timing.baseDelayMs * 2 ** Math.max(0, attempt - 1));
  return Math.floor((timing.random ?? Math.random)() * ceiling);
}

function sleep(ms: number, signal: AbortSignal): Promise<void> {
  return new Promise((resolve) => {
    const timer = setTimeout(done, ms);
    signal.addEventListener('abort', done, { once: true });
    function done(): void {
      clearTimeout(timer);
      signal.removeEventListener('abort', done);
      resolve();
    }
  });
}

export async function runWatch(
  transport: ConnectTransport,
  stop: AbortSignal,
  timing: WatchTiming,
  callbacks: WatchCallbacks,
  initialCursor: string,
): Promise<void> {
  const client = createClient(LiveService, transport);
  const now = timing.now ?? Date.now;
  const stopped = (): boolean => stop.aborted;
  let cursor = initialCursor;
  let attempt = 0;
  while (!stopped()) {
    callbacks.onStatus(attempt === 0 ? 'connecting' : 'reconnecting');
    const connection = new AbortController();
    const abortConnection = (): void => {
      connection.abort();
    };
    stop.addEventListener('abort', abortConnection, { once: true });
    let watchdog: ReturnType<typeof setTimeout> | undefined;
    const feedWatchdog = (): void => {
      clearTimeout(watchdog);
      watchdog = setTimeout(abortConnection, timing.heartbeatTimeoutMs);
    };
    let openedAt: number | null = null;
    let frame = 0;
    let malformed = 0;
    try {
      feedWatchdog();
      for await (const response of client.watch({ cursor }, { signal: connection.signal, timeoutMs: 0 })) {
        feedWatchdog();
        if (openedAt === null) {
          openedAt = now();
          callbacks.onStatus('open');
        }
        frame += 1;
        if (response.event === undefined || response.event.payload.case === undefined) {
          malformed += 1;
          callbacks.onError({ kind: 'malformed-frame', reason: 'frame without an event', frame });
          if (malformed >= MALFORMED_LIMIT) {
            abortConnection();
          }
          continue;
        }
        malformed = 0;
        if (response.cursor !== '' && response.cursor !== cursor) {
          cursor = response.cursor;
          callbacks.onCursor(cursor);
        }
        callbacks.onEnvelope(response.event);
      }
    } catch (error: unknown) {
      const failure = toSdkError(error, undefined);
      if (failure instanceof RpcError && failure.code === 'unauthenticated') {
        clearTimeout(watchdog);
        stop.removeEventListener('abort', abortConnection);
        callbacks.onStatus('closed');
        callbacks.onUnauthenticated();
        return;
      }
      if (!stopped() && !connection.signal.aborted) {
        callbacks.onError({ kind: 'stream-failed', reason: failure.message, frame: null });
      }
    } finally {
      clearTimeout(watchdog);
      stop.removeEventListener('abort', abortConnection);
    }
    if (stopped()) {
      break;
    }
    attempt = openedAt !== null && now() - openedAt >= timing.resetAfterMs ? 1 : attempt + 1;
    await sleep(backoffDelay(attempt, timing), stop);
  }
  callbacks.onStatus('closed');
}
