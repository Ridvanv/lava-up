import type { Transport as ConnectTransport } from '@connectrpc/connect';

import type { EventEnvelope } from '../generated/proto/lavaup/live/v1/live_pb.ts';
import { LiveDispatcher, type LiveEventName, type LiveListener } from './events.ts';
import {
  decodeTabMessage,
  encodeTabMessage,
  holdLeadership,
  type TabEnvironment,
  type TabMessage,
} from './tab-leader.ts';
import { type ConnectionStatus, type LiveStreamError, runWatch, type WatchTiming } from './watch.ts';

export interface LiveEvents {
  on<E extends LiveEventName>(name: E, listener: LiveListener<E>): () => void;
  readonly status: ConnectionStatus;
  onStatus(listener: (status: ConnectionStatus) => void): () => void;
  onError(listener: (error: LiveStreamError) => void): () => void;
  start(): void;
  stop(): void;
  dispose(): void;
}

export interface LiveEventsOptions {
  readonly transport: ConnectTransport;
  readonly timing: WatchTiming;
  readonly canWatch: boolean;
  readonly tabs: TabEnvironment | null;
  readonly onUnauthenticated: () => void;
}

export function createLiveEvents(options: LiveEventsOptions): LiveEvents {
  const dispatcher = new LiveDispatcher();
  const statusListeners = new Set<(status: ConnectionStatus) => void>();
  const errorListeners = new Set<(error: LiveStreamError) => void>();
  let status: ConnectionStatus = 'idle';
  let cursor = '';
  let running: AbortController | null = null;

  const setStatus = (next: ConnectionStatus): void => {
    if (next !== status) {
      status = next;
      for (const listener of [...statusListeners]) {
        listener(next);
      }
    }
  };
  const reportError = (error: LiveStreamError): void => {
    for (const listener of [...errorListeners]) {
      listener(error);
    }
  };

  function lead(stop: AbortSignal, post: (message: TabMessage) => void): Promise<void> {
    return runWatch(
      options.transport,
      stop,
      options.timing,
      {
        onEnvelope(envelope: EventEnvelope) {
          dispatcher.dispatch(envelope);
          post({ type: 'event', envelope });
        },
        onStatus(next) {
          setStatus(next);
          post({ type: 'status', status: next });
        },
        onCursor(next) {
          cursor = next;
          post({ type: 'cursor', cursor: next });
        },
        onError: reportError,
        onUnauthenticated() {
          running?.abort();
          running = null;
          options.onUnauthenticated();
        },
      },
      cursor,
    );
  }

  function startShared(tabs: TabEnvironment, stop: AbortSignal): void {
    const channel = tabs.openChannel('lavaup-live');
    let leader = false;
    const post = (message: TabMessage): void => {
      channel.postMessage(encodeTabMessage(message));
    };
    channel.onmessage = (event: MessageEvent<unknown>) => {
      const message = decodeTabMessage(event.data);
      if (message === null) {
        reportError({ kind: 'malformed-frame', reason: 'invalid message from another tab', frame: null });
      } else if (message.type === 'hello') {
        if (leader) {
          post({ type: 'status', status });
          post({ type: 'cursor', cursor });
        }
      } else if (!leader) {
        if (message.type === 'event') {
          dispatcher.dispatch(message.envelope);
        } else if (message.type === 'cursor') {
          cursor = message.cursor;
        } else {
          setStatus(message.status);
        }
      }
    };
    stop.addEventListener(
      'abort',
      () => {
        channel.close();
      },
      { once: true },
    );
    post({ type: 'hello' });
    void holdLeadership(tabs, stop, async () => {
      leader = true;
      await lead(stop, post);
      leader = false;
    });
  }

  return {
    on: (name, listener) => dispatcher.on(name, listener),
    get status() {
      return status;
    },
    onStatus(listener) {
      statusListeners.add(listener);
      return () => statusListeners.delete(listener);
    },
    onError(listener) {
      errorListeners.add(listener);
      return () => errorListeners.delete(listener);
    },
    start() {
      if (running !== null || !options.canWatch) {
        return;
      }
      const controller = new AbortController();
      running = controller;
      if (options.tabs === null) {
        void lead(controller.signal, () => undefined);
      } else {
        startShared(options.tabs, controller.signal);
      }
    },
    stop() {
      running?.abort();
      running = null;
      setStatus('closed');
    },
    dispose() {
      this.stop();
      dispatcher.clear();
      statusListeners.clear();
      errorListeners.clear();
    },
  };
}
