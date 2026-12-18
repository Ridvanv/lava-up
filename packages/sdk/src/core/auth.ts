import { isRecord, parseJson } from './json.ts';
import { SAFE_METHODS, type Transport, type TransportRequest } from './transport.ts';

export interface BearerTokenStore {
  read(): Promise<{ readonly accessToken: string; readonly refreshToken: string } | null>;
  write(tokens: { readonly accessToken: string; readonly refreshToken: string } | null): Promise<void>;
}

export type AuthStrategy =
  | { readonly kind: 'browser-cookie'; readonly readCookies?: () => string }
  | {
      readonly kind: 'forwarded-cookie';
      readonly cookieHeader: string | null;
      readonly forwardedFor: string | null;
      readonly userAgent: string | null;
      readonly origin: string;
    }
  | { readonly kind: 'bearer'; readonly tokens: BearerTokenStore };

export interface AuthHandler {
  readonly credentials: RequestCredentials;
  readonly canWatch: boolean;
  headers(request: TransportRequest): Promise<Readonly<Record<string, string>>>;
  recover(request: TransportRequest): Promise<boolean>;
  rememberCsrfToken(token: string | null): void;
}

const CSRF_COOKIES = ['__Host-lavaup_csrf', 'lavaup_csrf'] as const;
export const CSRF_HEADER = 'X-CSRF-Token';
const REFRESH_PATH = '/auth/refresh';
const TOKEN_REFRESH_PATH = '/auth/token/refresh';

export function readCookie(cookies: string, name: string): string | null {
  for (const part of cookies.split(';')) {
    const separator = part.indexOf('=');
    if (separator > 0 && part.slice(0, separator).trim() === name) {
      return decodeURIComponent(part.slice(separator + 1).trim());
    }
  }
  return null;
}

export function csrfFromCookies(cookies: string): string | null {
  for (const name of CSRF_COOKIES) {
    const value = readCookie(cookies, name);
    if (value !== null && value !== '') {
      return value;
    }
  }
  return null;
}

function isAuthPath(path: string): boolean {
  return path === '/auth' || path.startsWith('/auth/');
}

function documentCookies(): string {
  return typeof document === 'undefined' ? '' : document.cookie;
}

function singleFlight(task: () => Promise<boolean>): () => Promise<boolean> {
  let running: Promise<boolean> | null = null;
  return () => {
    running ??= task().finally(() => {
      running = null;
    });
    return running;
  };
}

export function createAuthHandler(strategy: AuthStrategy, transport: () => Transport): AuthHandler {
  switch (strategy.kind) {
    case 'browser-cookie':
      return browserCookie(strategy.readCookies ?? documentCookies, transport);
    case 'forwarded-cookie':
      return forwardedCookie(strategy);
    case 'bearer':
      return bearer(strategy.tokens, transport);
  }
}

function browserCookie(readCookies: () => string, transport: () => Transport): AuthHandler {
  let csrfToken: string | null = null;
  const csrf = (): string | null => csrfToken ?? csrfFromCookies(readCookies());
  const refresh = singleFlight(async () => {
    const token = csrf();
    const response = await transport().send({
      method: 'POST',
      path: REFRESH_PATH,
      headers: token === null ? {} : { [CSRF_HEADER]: token },
    });
    if (!response.ok) {
      return false;
    }
    const body = parseJson(await response.text());
    const value = body.ok && isRecord(body.value) ? body.value['csrf_token'] : undefined;
    csrfToken = typeof value === 'string' ? value : null;
    return true;
  });
  return {
    credentials: 'same-origin',
    canWatch: true,
    headers(request) {
      const token = SAFE_METHODS.has(request.method) ? null : csrf();
      return Promise.resolve(token === null ? {} : { [CSRF_HEADER]: token });
    },
    recover: (request) => (isAuthPath(request.path) ? Promise.resolve(false) : refresh()),
    rememberCsrfToken(token) {
      csrfToken = token;
    },
  };
}

function forwardedCookie(strategy: Extract<AuthStrategy, { kind: 'forwarded-cookie' }>): AuthHandler {
  const base: Record<string, string> = { Origin: strategy.origin };
  if (strategy.cookieHeader !== null) {
    base['Cookie'] = strategy.cookieHeader;
  }
  if (strategy.forwardedFor !== null) {
    base['X-Forwarded-For'] = strategy.forwardedFor;
  }
  if (strategy.userAgent !== null) {
    base['User-Agent'] = strategy.userAgent;
  }
  let csrfToken = strategy.cookieHeader === null ? null : csrfFromCookies(strategy.cookieHeader);
  return {
    credentials: 'omit',
    canWatch: false,
    headers(request) {
      const headers = { ...base };
      if (!SAFE_METHODS.has(request.method) && csrfToken !== null) {
        headers[CSRF_HEADER] = csrfToken;
      }
      return Promise.resolve(headers);
    },
    recover: () => Promise.resolve(false),
    rememberCsrfToken(token) {
      csrfToken = token;
    },
  };
}

function bearer(store: BearerTokenStore, transport: () => Transport): AuthHandler {
  const refresh = singleFlight(async () => {
    const tokens = await store.read();
    if (tokens === null) {
      return false;
    }
    const response = await transport().send({
      method: 'POST',
      path: TOKEN_REFRESH_PATH,
      body: { kind: 'json', value: { refresh_token: tokens.refreshToken } },
    });
    const body = response.ok ? parseJson(await response.text()) : null;
    const access = body?.ok === true && isRecord(body.value) ? body.value['access_token'] : undefined;
    const refreshToken = body?.ok === true && isRecord(body.value) ? body.value['refresh_token'] : undefined;
    if (typeof access !== 'string' || typeof refreshToken !== 'string') {
      await store.write(null);
      return false;
    }
    await store.write({ accessToken: access, refreshToken });
    return true;
  });
  return {
    credentials: 'omit',
    canWatch: true,
    async headers(request) {
      if (request.path === TOKEN_REFRESH_PATH) {
        return {};
      }
      const tokens = await store.read();
      return tokens === null ? {} : { Authorization: `Bearer ${tokens.accessToken}` };
    },
    recover: (request) => (isAuthPath(request.path) ? Promise.resolve(false) : refresh()),
    rememberCsrfToken() {},
  };
}
