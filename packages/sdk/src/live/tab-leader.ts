import { fromBinary, toBinary } from '@bufbuild/protobuf';

import { isRecord } from '../core/json.ts';
import { type EventEnvelope, EventEnvelopeSchema } from '../generated/proto/lavaup/live/v1/live_pb.ts';
import type { ConnectionStatus } from './watch.ts';

export const LOCK_NAME = 'lavaup-live';
export const CHANNEL_NAME = 'lavaup-live';

const STATUSES: ReadonlySet<string> = new Set(['idle', 'connecting', 'open', 'reconnecting', 'closed']);

export type TabMessage =
  | { readonly type: 'event'; readonly envelope: EventEnvelope }
  | { readonly type: 'cursor'; readonly cursor: string }
  | { readonly type: 'status'; readonly status: ConnectionStatus }
  | { readonly type: 'hello' };

export function encodeTabMessage(message: TabMessage): unknown {
  return message.type === 'event'
    ? { type: 'event', envelope: toBinary(EventEnvelopeSchema, message.envelope) }
    : message;
}

function isStatus(value: unknown): value is ConnectionStatus {
  return typeof value === 'string' && STATUSES.has(value);
}

export function decodeTabMessage(data: unknown): TabMessage | null {
  if (!isRecord(data)) {
    return null;
  }
  const type = data['type'];
  if (type === 'event') {
    const bytes = data['envelope'];
    if (!(bytes instanceof Uint8Array)) {
      return null;
    }
    try {
      const envelope = fromBinary(EventEnvelopeSchema, bytes);
      return envelope.payload.case === undefined ? null : { type, envelope };
    } catch {
      return null;
    }
  }
  if (type === 'cursor') {
    const cursor = data['cursor'];
    return typeof cursor === 'string' ? { type, cursor } : null;
  }
  if (type === 'status') {
    const status = data['status'];
    return isStatus(status) ? { type, status } : null;
  }
  return type === 'hello' ? { type } : null;
}

export interface TabEnvironment {
  readonly locks: LockManager;
  readonly openChannel: (name: string) => BroadcastChannel;
}

export function browserTabEnvironment(): TabEnvironment | null {
  if (typeof navigator === 'undefined' || typeof BroadcastChannel === 'undefined' || !('locks' in navigator)) {
    return null;
  }
  return { locks: navigator.locks, openChannel: (name) => new BroadcastChannel(name) };
}

export async function holdLeadership(
  environment: TabEnvironment,
  stop: AbortSignal,
  lead: () => Promise<void>,
): Promise<void> {
  try {
    await environment.locks.request(LOCK_NAME, { signal: stop }, lead);
  } catch (error: unknown) {
    if (!stop.aborted) {
      throw error;
    }
  }
}
