import { createLavaUpClient, isApiError, isRpcError, type FetchFunction } from '../../src/index.ts';

function env(name: string): string {
  const value = process.env[name];
  if (value === undefined || value === '') {
    throw new Error(`${name} is not set`);
  }
  return value;
}

const origin = env('LAVAUP_ORIGIN');
const cookies = new Map<string, string>();

const browserLikeFetch: FetchFunction = async (url, init) => {
  const headers = new Headers(init.headers);
  headers.set('Origin', origin);
  if (cookies.size > 0) {
    headers.set('Cookie', [...cookies].map(([name, value]) => `${name}=${value}`).join('; '));
  }
  const response = await fetch(url, { ...init, headers });
  for (const line of response.headers.getSetCookie()) {
    const [pair = ''] = line.split(';');
    const separator = pair.indexOf('=');
    cookies.set(pair.slice(0, separator), pair.slice(separator + 1));
  }
  return response;
};

const client = createLavaUpClient({
  baseUrl: env('LAVAUP_API_URL'),
  fetch: browserLikeFetch,
  auth: {
    kind: 'browser-cookie',
    readCookies: () => [...cookies].map(([name, value]) => `${name}=${value}`).join('; '),
  },
  live: { shareAcrossTabs: false },
});

function check(condition: boolean, message: string): void {
  if (!condition) {
    throw new Error(`contract smoke: ${message}`);
  }
  console.log(`ok  ${message}`);
}

const login = await client.api.auth.login({ email: env('LAVAUP_EMAIL'), password: env('LAVAUP_PASSWORD') });
check(login.status === 'authenticated', 'login returns an authenticated session');

const me = await client.api.auth.meAuthMe();
check(me.email === env('LAVAUP_EMAIL'), 'auth/me returns the signed-in user');

const created = await client.api.workspaces.createWorkspaces({
  name: `Contract ${String(Date.now())}`,
  description: null,
});
check(created.name.startsWith('Contract'), 'POST /workspaces validates against the schema');

const page = await client.api.workspaces.listWorkspaces({ limit: 100 });
check(
  page.items.some((workspace) => workspace.id === created.id),
  'GET /workspaces lists it ({ items, next_cursor })',
);

const invalid = await client.api.workspaces.createWorkspaces({ name: '' }).catch((error: unknown) => error);
check(
  isApiError(invalid) && invalid.status === 422 && invalid.code === 'validation_error',
  'an empty name is a 422 validation_error',
);

const missing = await client.api.tasks.get('0190f6d5-4c7e-7000-8000-000000000000').catch((error: unknown) => error);
check(isApiError(missing, 'not_found'), 'an unknown task is a 404 not_found');

const opened = new Promise<void>((resolve) => {
  client.live.events.onStatus((status) => {
    if (status === 'open') {
      resolve();
    }
  });
});
client.live.events.start();
await Promise.race([
  opened,
  new Promise((_resolve, reject) =>
    setTimeout(() => {
      reject(new Error('Watch did not open'));
    }, 40_000),
  ),
]);
check(client.live.events.status === 'open', 'Watch opens over the cookie session (first frame received)');

const rpc = await client.live
  .call('docSubscribe', { pageId: '0190f6d5-4c7e-7000-8000-000000000000', connectionId: crypto.randomUUID() })
  .catch((error: unknown) => error);
check(
  isRpcError(rpc, 'not_found') || isRpcError(rpc, 'permission_denied'),
  `DocSubscribe on an unknown page is an RpcError (${rpc instanceof Error ? rpc.message : ''})`,
);

client.live.events.dispose();
console.log('contract smoke: passed');
