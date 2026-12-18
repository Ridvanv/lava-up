import type { ErrorCode } from '../generated/rest/types.gen.ts';

export type { ErrorCode };

export class ApiError extends Error {
  override readonly name = 'ApiError';
  readonly status: number;
  readonly code: ErrorCode;
  readonly fields: Readonly<Record<string, string>> | null;
  readonly retryAfterSeconds: number | null;
  readonly requestId: string | null;

  constructor(init: {
    status: number;
    code: ErrorCode;
    message: string;
    fields: Readonly<Record<string, string>> | null;
    retryAfterSeconds: number | null;
    requestId: string | null;
  }) {
    super(init.message);
    this.status = init.status;
    this.code = init.code;
    this.fields = init.fields;
    this.retryAfterSeconds = init.retryAfterSeconds;
    this.requestId = init.requestId;
  }
}

export class NetworkError extends Error {
  override readonly name = 'NetworkError';
}

export class TimeoutError extends Error {
  override readonly name = 'TimeoutError';
}

export class AbortedError extends Error {
  override readonly name = 'AbortedError';
}

export class ResponseValidationError extends Error {
  override readonly name = 'ResponseValidationError';
  readonly operation: string;
  readonly status: number;
  readonly issues: readonly string[];

  constructor(operation: string, status: number, issues: readonly string[]) {
    super(`${operation}: response does not match the contract (${issues.slice(0, 5).join(', ')})`);
    this.operation = operation;
    this.status = status;
    this.issues = issues;
  }
}

export class UnexpectedResponseError extends Error {
  override readonly name = 'UnexpectedResponseError';
  readonly status: number;
  readonly requestId: string | null;

  constructor(status: number, requestId: string | null, detail: string) {
    super(`unexpected response (HTTP ${String(status)}): ${detail}`);
    this.status = status;
    this.requestId = requestId;
  }
}

export type RpcCode =
  | 'invalid_argument'
  | 'unauthenticated'
  | 'permission_denied'
  | 'not_found'
  | 'already_exists'
  | 'failed_precondition'
  | 'aborted'
  | 'resource_exhausted'
  | 'unavailable'
  | 'internal'
  | 'canceled'
  | 'deadline_exceeded'
  | 'unimplemented'
  | 'unknown';

export class RpcError extends Error {
  override readonly name = 'RpcError';
  readonly code: RpcCode;
  readonly restCode: ErrorCode;
  readonly httpStatus: number | null;

  constructor(code: RpcCode, message: string, restCode: ErrorCode, httpStatus: number | null) {
    super(message);
    this.code = code;
    this.restCode = restCode;
    this.httpStatus = httpStatus;
  }
}

export type SdkError =
  ApiError | NetworkError | TimeoutError | AbortedError | ResponseValidationError | UnexpectedResponseError | RpcError;

export function isApiError(error: unknown, code?: ErrorCode): error is ApiError {
  return error instanceof ApiError && (code === undefined || error.code === code);
}

export function isRpcError(error: unknown, code?: RpcCode): error is RpcError {
  return error instanceof RpcError && (code === undefined || error.code === code);
}
