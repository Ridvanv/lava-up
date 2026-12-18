import { describe, expect, it } from 'vitest';

import { type AuthStrategy, csrfFromCookies, readCookie } from '../src/core/auth.ts';
import { resolveConfig } from '../src/core/config.ts';
import { AbortedError, NetworkError, TimeoutError } from '../src/core/errors.ts';
import { parseJson } from '../src/core/json.ts';
import { serializeQuery } from '../src/core/query.ts';
import { createTransport, joinUrl, type TransportOptions } from '../src/core/transport.ts';
import { fakeFetch, json } from './helpers.ts';

describe('parseJson', () => {
  it('returns unknown values and never throws', () => {
    expect(parseJson('{"a":1}')).toEqual({ ok: true, value: { a: 1 } });
    expect(parseJson('null')).toEqual({ ok: true, value: null });
    expect(parseJson('')).toEqual({ ok: false, reason: 'empty body' });
    expect(parseJson('<html>').ok).toBe(false);
  });
});

describe('serializeQuery', () => {
  it('repeats arrays, writes booleans, drops absent values and sorts keys', () => {
    expect(serializeQuery({ status: ['a', 'b'], archived: false, cursor: undefined, after: null, limit: 10 })).toBe(
      '?archived=false&limit=10&status=a&status=b',
    );
    expect(serializeQuery({})).toBe('');
    expect(serializeQuery(undefined)).toBe('');
  });
});

describe('cookies', () => {
  it('reads the prefixed CSRF cookie first and the dev name second', () => {
    expect(readCookie('a=1; lavaup_csrf=x%20y', 'lavaup_csrf')).toBe('x y');
    expect(csrfFromCookies('__Host-lavaup_csrf=secure; lavaup_csrf=dev')).toBe('secure');
    expect(csrfFromCookies('lavaup_csrf=dev')).toBe('dev');
    expect(csrfFromCookies('other=1')).toBeNull();
  });
});

describe('resolveConfig', () => {
  const auth: AuthStrategy = { kind: 'browser-cookie' };
  it('rejects a trailing slash and non-positive timeouts', () => {
    expect(() => resolveConfig({ baseUrl: '/api/v1/', auth })).toThrow(TypeError);
    expect(() => resolveConfig({ baseUrl: '/api/v1', auth, timeoutMs: 0 })).toThrow(TypeError);
    expect(resolveConfig({ baseUrl: '/api/v1', auth }).timeoutMs).toBe(30_000);
  });
});

describe('transport', () => {
  const base: Omit<TransportOptions, 'fetch'> = {
    baseUrl: 'http://x/api/v1',
    timeoutMs: 1000,
    credentials: 'same-origin',
    headers: () => Promise.resolve({}),
  };

  it('joins URLs, adds JSON headers and the query', async () => {
    const { fetch, requests } = fakeFetch(() => json(200, {}));
    await createTransport({ ...base, fetch }).send({
      method: 'POST',
      path: '/tasks',
      query: { a: 1 },
      body: { kind: 'json', value: { b: 2 } },
    });
    expect(requests[0]?.url).toBe('http://x/api/v1/tasks?a=1');
    expect(requests[0]?.headers.get('content-type')).toBe('application/json');
    expect(requests[0]?.body).toBe('{"b":2}');
    expect(requests[0]?.credentials).toBe('same-origin');
    expect(joinUrl('/api/v1/', '//x')).toBe('/api/v1/x');
  });

  it('maps a rejected fetch to NetworkError, a caller abort to AbortedError and a timeout to TimeoutError', async () => {
    const failing = createTransport({ ...base, fetch: () => Promise.reject(new TypeError('offline')) });
    await expect(failing.send({ method: 'GET', path: '/x' })).rejects.toBeInstanceOf(NetworkError);

    const hanging = createTransport({
      ...base,
      fetch: (_url, init) =>
        new Promise((_resolve, reject) => {
          const fail = (): void => {
            reject(new DOMException('aborted', 'AbortError'));
          };
          if (init.signal?.aborted === true) {
            fail();
          }
          init.signal?.addEventListener('abort', fail);
        }),
    });
    const controller = new AbortController();
    const aborted = hanging.send({ method: 'GET', path: '/x', signal: controller.signal });
    controller.abort();
    await expect(aborted).rejects.toBeInstanceOf(AbortedError);
    await expect(hanging.send({ method: 'GET', path: '/x', timeoutMs: 10 })).rejects.toBeInstanceOf(TimeoutError);
  });
});
