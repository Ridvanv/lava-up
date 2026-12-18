import type { EventEnvelope } from '../generated/proto/lavaup/live/v1/live_pb.ts';

type Payload = Exclude<EventEnvelope['payload'], { case: undefined }>;

export type LiveEventName = Exclude<Payload['case'], 'heartbeat'>;

export interface LiveEvent<E extends LiveEventName> {
  readonly id: string;
  readonly occurredAt: string;
  readonly payload: Extract<Payload, { case: E }>['value'];
}

export type LiveEventMap = { readonly [E in LiveEventName]: LiveEvent<E> };

export type LiveListener<E extends LiveEventName> = (event: LiveEventMap[E]) => void;

type ListenerSets = { readonly [E in LiveEventName]: Set<LiveListener<E>> };

export class LiveDispatcher {
  readonly #listeners: ListenerSets = {
    notification: new Set(),
    taskChanged: new Set(),
    sprintChanged: new Set(),
    resync: new Set(),
    docChanged: new Set(),
    awareness: new Set(),
    docSubscriptionEnded: new Set(),
    taskViewPresence: new Set(),
    taskFieldPresence: new Set(),
    taskFieldValueChanged: new Set(),
    chatMessage: new Set(),
    chatTyping: new Set(),
  };

  on<E extends LiveEventName>(name: E, listener: LiveListener<E>): () => void {
    const set: Set<LiveListener<E>> = this.#listeners[name];
    set.add(listener);
    return () => {
      set.delete(listener);
    };
  }

  clear(): void {
    for (const set of Object.values(this.#listeners)) {
      set.clear();
    }
  }

  dispatch(envelope: EventEnvelope): boolean {
    const meta = { id: envelope.id, occurredAt: envelope.occurredAt };
    const payload = envelope.payload;
    switch (payload.case) {
      case undefined:
      case 'heartbeat':
        return false;
      case 'notification':
        return emit(this.#listeners.notification, { ...meta, payload: payload.value });
      case 'taskChanged':
        return emit(this.#listeners.taskChanged, { ...meta, payload: payload.value });
      case 'sprintChanged':
        return emit(this.#listeners.sprintChanged, { ...meta, payload: payload.value });
      case 'resync':
        return emit(this.#listeners.resync, { ...meta, payload: payload.value });
      case 'docChanged':
        return emit(this.#listeners.docChanged, { ...meta, payload: payload.value });
      case 'awareness':
        return emit(this.#listeners.awareness, { ...meta, payload: payload.value });
      case 'docSubscriptionEnded':
        return emit(this.#listeners.docSubscriptionEnded, { ...meta, payload: payload.value });
      case 'taskViewPresence':
        return emit(this.#listeners.taskViewPresence, { ...meta, payload: payload.value });
      case 'taskFieldPresence':
        return emit(this.#listeners.taskFieldPresence, { ...meta, payload: payload.value });
      case 'taskFieldValueChanged':
        return emit(this.#listeners.taskFieldValueChanged, { ...meta, payload: payload.value });
      case 'chatMessage':
        return emit(this.#listeners.chatMessage, { ...meta, payload: payload.value });
      case 'chatTyping':
        return emit(this.#listeners.chatTyping, { ...meta, payload: payload.value });
    }
  }
}

function emit<T>(listeners: ReadonlySet<(event: T) => void>, event: T): boolean {
  for (const listener of [...listeners]) {
    try {
      listener(event);
    } catch (error: unknown) {
      queueMicrotask(() => {
        throw error;
      });
    }
  }
  return true;
}
