import { describe, expect, it } from 'vitest';
import { z } from 'zod';

import { type AuthStrategy, createAuthHandler } from '../src/core/auth.ts';
import { ApiError, ResponseValidationError, UnexpectedResponseError } from '../src/core/errors.ts';
import { createTransport, type FetchFunction, type Transport } from '../src/core/transport.ts';
import { createRestHttp, filenameFrom } from '../src/rest/request.ts';
import { apiError, fakeFetch, json } from './helpers.ts';

function rest(
  fetch: FetchFunction,
  strategy: AuthStrategy = { kind: 'browser-cookie', readCookies: () => 'lavaup_csrf=cookie-csrf' },
) {
  let transport: Transport | null = null;
  const auth = createAuthHandler(strategy, () => {
    if (transport === null) {
      throw new Error('not ready');
    }
    return transport;
  });
  transport = createTransport({
    baseUrl: '/api/v1',
    fetch,
    timeoutMs: 1000,
    credentials: auth.credentials,
    headers: (request) => auth.headers(request),
  });
  let signedOut = 0;
  const http = createRestHttp(transport, auth, () => {
    signedOut += 1;
  });
  return { http, signedOut: () => signedOut };
}

const zThing = z.object({ id: z.uuid(), name: z.string() });
const THING = { id: '0190f6d5-4c7e-7000-8000-000000000001', name: 'a' };
const get = { operation: 'things_get', method: 'GET', path: '/things/1', schema: zThing } as const;

describe('REST responses', () => {
  it('returns the validated body', async () => {
    const { fetch } = fakeFetch(() => json(200, THING));
    await expect(rest(fetch).http.json(get)).resolves.toEqual(THING);
  });

  it('rejects a body that breaks the contract with the failing paths', async () => {
    const { fetch } = fakeFetch(() => json(200, { id: 'not-a-uuid' }));
    const error: unknown = await rest(fetch)
      .http.json(get)
      .catch((caught: unknown) => caught);
    expect(error).toBeInstanceOf(ResponseValidationError);
    expect(error).toMatchObject({ operation: 'things_get', status: 200 });
    expect(error instanceof ResponseValidationError ? error.issues.join() : '').toContain('name');
  });

  it('maps the error contract, fields, Retry-After and the request id', async () => {
    const { fetch } = fakeFetch(
      () => apiError(422, 'validation_error', 'invalid', { fields: { name: 'required' } }),
      () =>
        new Response(JSON.stringify({ error: { code: 'too_many_requests', message: 'slow down' } }), {
          status: 429,
          headers: { 'retry-after': '7', 'x-request-id': 'r-1' },
        }),
    );
    const { http } = rest(fetch);
    await expect(http.json(get)).rejects.toMatchObject({
      status: 422,
      code: 'validation_error',
      fields: { name: 'required' },
    });
    await expect(http.json(get)).rejects.toMatchObject({
      code: 'too_many_requests',
      retryAfterSeconds: 7,
      requestId: 'r-1',
    });
  });

  it('turns a non-contract error body into UnexpectedResponseError', async () => {
    const { fetch } = fakeFetch(() => new Response('<html>Bad gateway</html>', { status: 502 }));
    await expect(rest(fetch).http.json(get)).rejects.toBeInstanceOf(UnexpectedResponseError);
  });

  it('reads download file names', () => {
    expect(filenameFrom('attachment; filename="report.xlsx"')).toBe('report.xlsx');
    expect(filenameFrom("attachment; filename*=UTF-8''r%C3%A9sum%C3%A9.pdf")).toBe('résumé.pdf');
    expect(filenameFrom(null)).toBeNull();
  });
});

describe('browser cookie session', () => {
  it('sends CSRF only on unsafe methods and prefers the token from the last session response', async () => {
    const { fetch, requests } = fakeFetch(() => json(200, { ...THING, csrf_token: 'fresh' }));
    const { http } = rest(fetch);
    await http.json({ ...get, method: 'POST' });
    await http.json(get);
    await http.json({ ...get, method: 'DELETE' });
    expect(requests.map((request) => request.headers.get('x-csrf-token'))).toEqual(['cookie-csrf', null, 'fresh']);
  });

  it('refreshes once for concurrent 401s, then retries each request', async () => {
    let refreshed = false;
    const { fetch, requests } = fakeFetch((request) => {
      if (request.url.endsWith('/auth/refresh')) {
        refreshed = true;
        return json(200, { csrf_token: 'after-refresh' });
      }
      return refreshed ? json(200, THING) : apiError(401, 'unauthenticated');
    });
    const { http, signedOut } = rest(fetch);
    await Promise.all([http.json(get), http.json(get), http.json(get)]);
    const refreshes = requests.filter((request) => request.url.endsWith('/auth/refresh'));
    expect(refreshes).toHaveLength(1);
    expect(refreshes[0]?.headers.get('x-csrf-token')).toBe('cookie-csrf');
    expect(signedOut()).toBe(0);
  });

  it('signs out and rethrows when the refresh fails, and never refreshes /auth calls', async () => {
    const { fetch, requests } = fakeFetch((request) =>
      request.url.endsWith('/auth/refresh') ? apiError(401, 'unauthenticated') : apiError(401, 'unauthenticated'),
    );
    const { http, signedOut } = rest(fetch);
    await expect(http.json(get)).rejects.toBeInstanceOf(ApiError);
    expect(signedOut()).toBe(1);
    await expect(http.json({ ...get, path: '/auth/me' })).rejects.toMatchObject({ code: 'unauthenticated' });
    expect(requests.filter((request) => request.url.endsWith('/auth/refresh'))).toHaveLength(1);
  });
});

describe('forwarded cookie session (SSR)', () => {
  const strategy = (cookie: string): AuthStrategy => ({
    kind: 'forwarded-cookie',
    cookieHeader: cookie,
    forwardedFor: '203.0.113.9',
    userAgent: 'test-agent',
    origin: 'https://app.example',
  });

  it('forwards the caller headers, never refreshes, and keeps clients isolated', async () => {
    const { fetch, requests } = fakeFetch((request) =>
      request.headers.get('cookie')?.includes('one') === true ? apiError(401, 'unauthenticated') : json(200, THING),
    );
    const first = rest(fetch, strategy('lavaup_session=one; lavaup_csrf=c-one'));
    const second = rest(fetch, strategy('lavaup_session=two; lavaup_csrf=c-two'));
    const [a, b] = await Promise.allSettled([
      first.http.json({ ...get, method: 'POST' }),
      second.http.json({ ...get, method: 'POST' }),
    ]);
    expect(a.status).toBe('rejected');
    expect(b.status).toBe('fulfilled');
    expect(requests.map((request) => request.headers.get('x-csrf-token'))).toEqual(['c-one', 'c-two']);
    expect(requests[0]?.headers.get('x-forwarded-for')).toBe('203.0.113.9');
    expect(requests[0]?.headers.get('user-agent')).toBe('test-agent');
    expect(requests[0]?.credentials).toBe('omit');
    expect(requests.some((request) => request.url.includes('/auth/refresh'))).toBe(false);
  });
});
