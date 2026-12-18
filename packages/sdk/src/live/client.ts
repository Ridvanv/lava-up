import type { MessageInitShape, MessageShape } from '@bufbuild/protobuf';
import {
  type CallOptions as ConnectCallOptions,
  createClient,
  type Transport as ConnectTransport,
} from '@connectrpc/connect';

import { LiveService } from '../generated/proto/lavaup/live/v1/live_pb.ts';
import type { CallOptions } from '../rest/request.ts';
import { toSdkError } from './connect.ts';

type Methods = typeof LiveService.method;

export type LiveUnaryMethod = {
  [K in keyof Methods]: Methods[K]['methodKind'] extends 'unary' ? K : never;
}[keyof Methods];

export type LiveInput<M extends LiveUnaryMethod> = MessageInitShape<Methods[M]['input']>;
export type LiveOutput<M extends LiveUnaryMethod> = MessageShape<Methods[M]['output']>;

type UnaryCalls = {
  [K in LiveUnaryMethod]: (input: LiveInput<K>, options: ConnectCallOptions) => Promise<LiveOutput<K>>;
};

export interface LiveCalls {
  call<M extends LiveUnaryMethod>(method: M, input: LiveInput<M>, options?: CallOptions): Promise<LiveOutput<M>>;
}

export function createLiveCalls(transport: ConnectTransport): LiveCalls {
  const client = createClient(LiveService, transport);
  const calls: UnaryCalls = {
    docSubscribe: (input, options) => client.docSubscribe(input, options),
    docSync: (input, options) => client.docSync(input, options),
    docUpdate: (input, options) => client.docUpdate(input, options),
    docAwareness: (input, options) => client.docAwareness(input, options),
    docUnsubscribe: (input, options) => client.docUnsubscribe(input, options),
    docSaveVersion: (input, options) => client.docSaveVersion(input, options),
    reportTaskViewPresence: (input, options) => client.reportTaskViewPresence(input, options),
    reportTaskFieldPresence: (input, options) => client.reportTaskFieldPresence(input, options),
    updateTaskFieldValue: (input, options) => client.updateTaskFieldValue(input, options),
  };
  return {
    async call(method, input, options) {
      const connectOptions: ConnectCallOptions = {};
      if (options?.signal !== undefined) {
        connectOptions.signal = options.signal;
      }
      if (options?.timeoutMs !== undefined) {
        connectOptions.timeoutMs = options.timeoutMs;
      }
      try {
        return await calls[method](input, connectOptions);
      } catch (error: unknown) {
        throw toSdkError(error, options?.signal);
      }
    },
  };
}
