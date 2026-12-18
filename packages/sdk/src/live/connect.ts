import { Code, ConnectError, type Interceptor, type Transport as ConnectTransport } from '@connectrpc/connect';
import { createConnectTransport } from '@connectrpc/connect-web';

import type { AuthHandler } from '../core/auth.ts';
import { AbortedError, type ErrorCode, NetworkError, RpcError, type RpcCode, TimeoutError } from '../core/errors.ts';
import { type FetchFunction, joinUrl } from '../core/transport.ts';

const REST_CODES: Readonly<Record<RpcCode, ErrorCode>> = {
  invalid_argument: 'bad_request',
  unauthenticated: 'unauthenticated',
  permission_denied: 'forbidden',
  not_found: 'not_found',
  resource_exhausted: 'too_many_requests',
  unavailable: 'service_unavailable',
  internal: 'internal_error',
  already_exists: 'internal_error',
  failed_precondition: 'internal_error',
  aborted: 'internal_error',
  canceled: 'internal_error',
  deadline_exceeded: 'internal_error',
  unimplemented: 'internal_error',
  unknown: 'internal_error',
};

const RPC_CODES: Readonly<Record<Code, RpcCode>> = {
  [Code.Canceled]: 'canceled',
  [Code.Unknown]: 'unknown',
  [Code.InvalidArgument]: 'invalid_argument',
  [Code.DeadlineExceeded]: 'deadline_exceeded',
  [Code.NotFound]: 'not_found',
  [Code.AlreadyExists]: 'already_exists',
  [Code.PermissionDenied]: 'permission_denied',
  [Code.ResourceExhausted]: 'resource_exhausted',
  [Code.FailedPrecondition]: 'failed_precondition',
  [Code.Aborted]: 'aborted',
  [Code.OutOfRange]: 'invalid_argument',
  [Code.Unimplemented]: 'unimplemented',
  [Code.Internal]: 'internal',
  [Code.Unavailable]: 'unavailable',
  [Code.DataLoss]: 'internal',
  [Code.Unauthenticated]: 'unauthenticated',
};

export function toSdkError(error: unknown, signal: AbortSignal | undefined): Error {
  if (signal?.aborted === true) {
    return new AbortedError('call aborted', { cause: error });
  }
  if (
    error instanceof RpcError ||
    error instanceof AbortedError ||
    error instanceof TimeoutError ||
    error instanceof NetworkError
  ) {
    return error;
  }
  if (error instanceof ConnectError) {
    if (error.code === Code.DeadlineExceeded) {
      return new TimeoutError(error.rawMessage, { cause: error });
    }
    if (error.code === Code.Canceled) {
      return new AbortedError(error.rawMessage, { cause: error });
    }
    if (error.code === Code.Unknown && error.cause instanceof TypeError) {
      return new NetworkError(error.rawMessage, { cause: error });
    }
    const code = RPC_CODES[error.code];
    return new RpcError(code, error.rawMessage, REST_CODES[code], null);
  }
  return new NetworkError(error instanceof Error ? error.message : 'network failure', { cause: error });
}

function authInterceptor(auth: AuthHandler): Interceptor {
  return (next) => async (request) => {
    const path = new URL(request.url, 'http://sdk.invalid').pathname;
    const headers = await auth.headers({ method: 'POST', path: `/rpc/${path.split('/rpc/').pop() ?? ''}` });
    for (const [name, value] of Object.entries(headers)) {
      request.header.set(name, value);
    }
    return next(request);
  };
}

export function createLiveTransport(options: {
  readonly baseUrl: string;
  readonly fetch: FetchFunction;
  readonly auth: AuthHandler;
  readonly timeoutMs: number;
}): ConnectTransport {
  const fetchWithCredentials: typeof globalThis.fetch = (input, init) => {
    const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
    return options.fetch(url, { ...init, credentials: options.auth.credentials });
  };
  return createConnectTransport({
    baseUrl: joinUrl(options.baseUrl, '/rpc'),
    fetch: fetchWithCredentials,
    useBinaryFormat: false,
    jsonOptions: { ignoreUnknownFields: false },
    defaultTimeoutMs: options.timeoutMs,
    interceptors: [authInterceptor(options.auth)],
  });
}
