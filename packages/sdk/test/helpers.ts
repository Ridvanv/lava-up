import type { FetchFunction } from '../src/core/transport.ts';

export interface RecordedRequest {
  readonly url: string;
  readonly method: string;
  readonly headers: Headers;
  readonly body: string | null;
  readonly credentials: RequestCredentials | undefined;
  readonly signal: AbortSignal | null;
}

export type Responder = (request: RecordedRequest) => Response | Promise<Response>;

export function fakeFetch(...responders: Responder[]): { fetch: FetchFunction; requests: RecordedRequest[] } {
  const requests: RecordedRequest[] = [];
  const queue = [...responders];
  const fetch: FetchFunction = async (url, init) => {
    const body = init.body;
    const text = typeof body === 'string' ? body : body instanceof Uint8Array ? new TextDecoder().decode(body) : null;
    const request: RecordedRequest = {
      url,
      method: init.method ?? 'GET',
      headers: new Headers(init.headers),
      body: text,
      credentials: init.credentials,
      signal: init.signal ?? null,
    };
    requests.push(request);
    const responder = queue.length > 1 ? queue.shift() : queue[0];
    if (responder === undefined) {
      throw new Error(`unexpected request ${request.method} ${url}`);
    }
    return responder(request);
  };
  return { fetch, requests };
}

export const json = (status: number, value: unknown, headers: Record<string, string> = {}): Response =>
  new Response(JSON.stringify(value), { status, headers: { 'Content-Type': 'application/json', ...headers } });

export const apiError = (status: number, code: string, message = code, extra: Record<string, unknown> = {}): Response =>
  json(status, { error: { code, message, ...extra } });

export function frame(value: unknown, flags = 0): Uint8Array {
  const payload = new TextEncoder().encode(JSON.stringify(value));
  const bytes = new Uint8Array(5 + payload.length);
  bytes[0] = flags;
  new DataView(bytes.buffer).setUint32(1, payload.length);
  bytes.set(payload, 5);
  return bytes;
}

export const endStream = (error?: { code: string; message: string }): Uint8Array =>
  frame(error === undefined ? {} : { error }, 0x02);

export function streamResponse(chunks: readonly Uint8Array[], options: { hold?: AbortSignal | null } = {}): Response {
  const stream = new ReadableStream<Uint8Array>({
    start(controller) {
      for (const chunk of chunks) {
        controller.enqueue(chunk);
      }
      if (options.hold === undefined || options.hold === null) {
        controller.close();
      } else {
        options.hold.addEventListener('abort', () => {
          controller.error(new DOMException('aborted', 'AbortError'));
        });
      }
    },
  });
  return new Response(stream, { status: 200, headers: { 'Content-Type': 'application/connect+json' } });
}

export function concat(...parts: readonly Uint8Array[]): Uint8Array {
  const result = new Uint8Array(parts.reduce((total, part) => total + part.length, 0));
  let offset = 0;
  for (const part of parts) {
    result.set(part, offset);
    offset += part.length;
  }
  return result;
}

export async function until(predicate: () => boolean, timeoutMs = 2000): Promise<void> {
  const started = Date.now();
  while (!predicate()) {
    if (Date.now() - started > timeoutMs) {
      throw new Error('condition not reached');
    }
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}
