import { createLavaUpClient, type FetchFunction, type LavaUpClient } from '../src/index.ts';
import type { SeedEnv } from './env.ts';

const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

export interface Session {
  readonly client: LavaUpClient;
  readonly api: LavaUpClient['api'];
  readonly userId: string;
  readonly email: string;
  readonly name: string;
}

function cookieJar(env: SeedEnv): { fetch: FetchFunction; header: () => string } {
  const cookies = new Map<string, string>();
  const header = (): string => [...cookies].map(([name, value]) => `${name}=${value}`).join('; ');
  const fetchWithJar: FetchFunction = async (url, init) => {
    for (let attempt = 1; ; attempt += 1) {
      const headers = new Headers(init.headers);
      headers.set('Origin', env.origin);
      if (cookies.size > 0) {
        headers.set('Cookie', header());
      }
      const response = await fetch(url, { ...init, headers });
      for (const line of response.headers.getSetCookie()) {
        const [pair = ''] = line.split(';');
        const separator = pair.indexOf('=');
        cookies.set(pair.slice(0, separator), pair.slice(separator + 1));
      }
      if (response.status !== 429 || attempt > 20) {
        if (!response.ok) {
          const detail = await response.clone().text();
          console.error(`  ${init.method ?? 'GET'} ${new URL(url).pathname} -> ${String(response.status)} ${detail.slice(0, 300)}`);
        }
        return response;
      }
      const wait = Number.parseInt(response.headers.get('retry-after') ?? '5', 10);
      console.log(`  rate limited; waiting ${String(wait)} s`);
      await sleep((Number.isFinite(wait) ? wait : 5) * 1000 + 250);
    }
  };
  return { fetch: fetchWithJar, header };
}

export async function signIn(env: SeedEnv, email: string, password: string): Promise<Session> {
  const jar = cookieJar(env);
  const client = createLavaUpClient({
    baseUrl: env.apiUrl,
    fetch: jar.fetch,
    timeoutMs: 120_000,
    auth: { kind: 'browser-cookie', readCookies: jar.header },
    live: { shareAcrossTabs: false },
  });
  const login = await client.api.auth.login({ email, password });
  if (login.status !== 'authenticated') {
    throw new Error(`${email} needs a second factor; the seed cannot sign in as this account`);
  }
  return { client, api: client.api, userId: login.user.id, email, name: login.user.display_name };
}
