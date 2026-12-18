import type { AuthStrategy } from './auth.ts';
import type { FetchFunction } from './transport.ts';

export interface ReconnectOptions {
  readonly baseDelayMs?: number;
  readonly maxDelayMs?: number;
  readonly resetAfterMs?: number;
}

export interface LiveOptions {
  readonly reconnect?: ReconnectOptions;
  readonly heartbeatTimeoutMs?: number;
  readonly shareAcrossTabs?: boolean;
}

export interface ClientConfig {
  readonly baseUrl: string;
  readonly auth: AuthStrategy;
  readonly fetch?: FetchFunction;
  readonly timeoutMs?: number;
  readonly onUnauthenticated?: () => void;
  readonly live?: LiveOptions;
}

export interface ResolvedConfig {
  readonly baseUrl: string;
  readonly auth: AuthStrategy;
  readonly fetch: FetchFunction;
  readonly timeoutMs: number;
  readonly onUnauthenticated: () => void;
  readonly live: {
    readonly baseDelayMs: number;
    readonly maxDelayMs: number;
    readonly resetAfterMs: number;
    readonly heartbeatTimeoutMs: number;
    readonly shareAcrossTabs: boolean;
  };
}

function positive(name: string, value: number | undefined, fallback: number): number {
  const result = value ?? fallback;
  if (!Number.isFinite(result) || result <= 0) {
    throw new TypeError(`${name} must be a positive number`);
  }
  return result;
}

export function resolveConfig(config: ClientConfig): ResolvedConfig {
  if (config.baseUrl === '' || config.baseUrl.endsWith('/')) {
    throw new TypeError('baseUrl must be non-empty and must not end with "/" (e.g. "/api/v1")');
  }
  const fetchFunction: FetchFunction | undefined =
    config.fetch ?? (typeof globalThis.fetch === 'function' ? globalThis.fetch.bind(globalThis) : undefined);
  if (fetchFunction === undefined) {
    throw new TypeError('no fetch implementation: pass config.fetch');
  }
  const reconnect = config.live?.reconnect;
  return {
    baseUrl: config.baseUrl,
    auth: config.auth,
    fetch: fetchFunction,
    timeoutMs: positive('timeoutMs', config.timeoutMs, 30_000),
    onUnauthenticated: config.onUnauthenticated ?? (() => undefined),
    live: {
      baseDelayMs: positive('live.reconnect.baseDelayMs', reconnect?.baseDelayMs, 1_000),
      maxDelayMs: positive('live.reconnect.maxDelayMs', reconnect?.maxDelayMs, 30_000),
      resetAfterMs: positive('live.reconnect.resetAfterMs', reconnect?.resetAfterMs, 60_000),
      heartbeatTimeoutMs: positive('live.heartbeatTimeoutMs', config.live?.heartbeatTimeoutMs, 75_000),
      shareAcrossTabs: config.live?.shareAcrossTabs ?? true,
    },
  };
}
