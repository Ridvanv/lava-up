import type { z } from 'zod';

import type { AuthHandler } from '../core/auth.ts';
import { ApiError, ResponseValidationError, UnexpectedResponseError } from '../core/errors.ts';
import { parseJson } from '../core/json.ts';
import type { QueryParams } from '../core/query.ts';
import type { HttpMethod, RequestBody, Transport, TransportRequest } from '../core/transport.ts';
import { zErrorResponse } from '../generated/rest/zod.gen.ts';

export interface CallOptions {
  readonly signal?: AbortSignal;
  readonly timeoutMs?: number;
}

export type BinaryBody = Blob | ArrayBuffer | Uint8Array<ArrayBuffer> | ReadableStream<Uint8Array>;

export interface Download {
  readonly blob: Blob;
  readonly filename: string | null;
  readonly contentType: string | null;
}

interface Operation {
  readonly operation: string;
  readonly method: HttpMethod;
  readonly path: `/${string}`;
  readonly query?: QueryParams | undefined;
  readonly body?: RequestBody | undefined;
  readonly options?: CallOptions | undefined;
}

export interface RestHttp {
  json<S extends z.ZodType>(operation: Operation & { readonly schema: S }): Promise<z.output<S>>;
  empty(operation: Operation): Promise<void>;
  binary(operation: Operation): Promise<Download>;
}

export function createRestHttp(transport: Transport, auth: AuthHandler, onUnauthenticated: () => void): RestHttp {
  async function send(operation: Operation): Promise<Response> {
    const request: TransportRequest = {
      method: operation.method,
      path: operation.path,
      query: operation.query,
      body: operation.body,
      signal: operation.options?.signal,
      timeoutMs: operation.options?.timeoutMs,
    };
    const response = await transport.send(request);
    if (response.ok) {
      return response;
    }
    const error = await toError(response);
    if (error instanceof ApiError && error.code === 'unauthenticated') {
      if (await auth.recover(request)) {
        const retried = await transport.send(request);
        if (retried.ok) {
          return retried;
        }
        throw await toError(retried);
      }
      if (!request.path.startsWith('/auth/')) {
        onUnauthenticated();
      }
    }
    throw error;
  }

  return {
    async json(operation) {
      const response = await send(operation);
      const parsed = parseJson(await response.text());
      if (!parsed.ok) {
        throw new ResponseValidationError(operation.operation, response.status, [`(body): ${parsed.reason}`]);
      }
      const result = operation.schema.safeParse(parsed.value);
      if (!result.success) {
        const issues = result.error.issues.map(
          (issue) => `${issue.path.map(String).join('.') || '(root)'}: ${issue.message}`,
        );
        throw new ResponseValidationError(operation.operation, response.status, issues);
      }
      rememberCsrf(auth, parsed.value);
      return result.data;
    },
    async empty(operation) {
      const response = await send(operation);
      await response.body?.cancel();
    },
    async binary(operation) {
      const response = await send(operation);
      return {
        blob: await response.blob(),
        filename: filenameFrom(response.headers.get('content-disposition')),
        contentType: response.headers.get('content-type'),
      };
    },
  };
}

function rememberCsrf(auth: AuthHandler, value: unknown): void {
  if (typeof value === 'object' && value !== null && 'csrf_token' in value && typeof value.csrf_token === 'string') {
    auth.rememberCsrfToken(value.csrf_token);
  }
}

export async function toError(response: Response): Promise<ApiError | UnexpectedResponseError> {
  const requestId = response.headers.get('x-request-id');
  const parsed = parseJson(await response.text());
  const body = parsed.ok ? zErrorResponse.safeParse(parsed.value) : null;
  if (body?.success !== true) {
    return new UnexpectedResponseError(response.status, requestId, parsed.ok ? 'not an error body' : parsed.reason);
  }
  const retryAfter = Number.parseInt(response.headers.get('retry-after') ?? '', 10);
  return new ApiError({
    status: response.status,
    code: body.data.error.code,
    message: body.data.error.message,
    fields: body.data.error.fields ?? null,
    retryAfterSeconds: Number.isFinite(retryAfter) ? retryAfter : null,
    requestId,
  });
}

export function filenameFrom(disposition: string | null): string | null {
  if (disposition === null) {
    return null;
  }
  const extended = /filename\*=UTF-8''([^;]+)/iu.exec(disposition);
  if (extended?.[1] !== undefined) {
    return decodeURIComponent(extended[1]);
  }
  const plain = /filename="?([^";]+)"?/iu.exec(disposition);
  return plain?.[1] ?? null;
}
