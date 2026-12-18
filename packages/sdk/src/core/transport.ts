import { AbortedError, NetworkError, TimeoutError } from './errors.ts';
import { type QueryParams, serializeQuery } from './query.ts';

export type HttpMethod = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';

export type RequestBody =
  | { readonly kind: 'json'; readonly value: unknown }
  | {
      readonly kind: 'binary';
      readonly value: Blob | ArrayBuffer | Uint8Array<ArrayBuffer> | ReadableStream<Uint8Array>;
      readonly contentType: string;
    };

export interface TransportRequest {
  readonly method: HttpMethod;
  readonly path: `/${string}`;
  readonly query?: QueryParams | undefined;
  readonly body?: RequestBody | undefined;
  readonly headers?: Readonly<Record<string, string>> | undefined;
  readonly signal?: AbortSignal | undefined;
  readonly timeoutMs?: number | null | undefined;
}

export interface Transport {
  send(request: TransportRequest): Promise<Response>;
}

export type FetchFunction = (input: string, init: RequestInit) => Promise<Response>;

export interface TransportOptions {
  readonly baseUrl: string;
  readonly fetch: FetchFunction;
  readonly timeoutMs: number;
  readonly credentials: RequestCredentials;
  readonly headers: (request: TransportRequest) => Promise<Readonly<Record<string, string>>>;
}

export const SAFE_METHODS: ReadonlySet<HttpMethod> = new Set(['GET']);

export function joinUrl(baseUrl: string, path: string): string {
  return `${baseUrl.replace(/\/+$/u, '')}/${path.replace(/^\/+/u, '')}`;
}

export function segment(value: string): string {
  return encodeURIComponent(value);
}

export function createTransport(options: TransportOptions): Transport {
  return {
    async send(request) {
      const timeoutMs = request.timeoutMs === undefined ? options.timeoutMs : request.timeoutMs;
      const timeout = timeoutMs === null ? null : AbortSignal.timeout(timeoutMs);
      const signals = [request.signal, timeout].filter((signal) => signal !== undefined && signal !== null);
      const signal = signals.length === 0 ? undefined : AbortSignal.any(signals);
      const headers = new Headers({ Accept: 'application/json' });
      for (const [name, value] of Object.entries(await options.headers(request))) {
        headers.set(name, value);
      }
      for (const [name, value] of Object.entries(request.headers ?? {})) {
        headers.set(name, value);
      }
      let body: BodyInit | undefined;
      if (request.body?.kind === 'json') {
        headers.set('Content-Type', 'application/json');
        body = JSON.stringify(request.body.value);
      } else if (request.body?.kind === 'binary') {
        headers.set('Content-Type', request.body.contentType);
        body = request.body.value;
      }
      const init: RequestInit = { method: request.method, headers, credentials: options.credentials };
      if (body !== undefined) {
        init.body = body;
        if (request.body?.kind === 'binary' && request.body.value instanceof ReadableStream) {
          Object.assign(init, { duplex: 'half' });
        }
      }
      if (signal !== undefined) {
        init.signal = signal;
      }
      const url = joinUrl(options.baseUrl, request.path) + serializeQuery(request.query);
      try {
        return await options.fetch(url, init);
      } catch (error: unknown) {
        throw classifyFailure(error, request.signal, timeout);
      }
    },
  };
}

export function classifyFailure(
  error: unknown,
  callerSignal: AbortSignal | undefined,
  timeout: AbortSignal | null,
): Error {
  if (callerSignal?.aborted === true) {
    return new AbortedError('request aborted', { cause: error });
  }
  if (timeout?.aborted === true) {
    return new TimeoutError('request timed out', { cause: error });
  }
  if (error instanceof AbortedError || error instanceof TimeoutError || error instanceof NetworkError) {
    return error;
  }
  return new NetworkError(error instanceof Error ? error.message : 'network failure', { cause: error });
}
