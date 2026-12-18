import { createAuthHandler } from './core/auth.ts';
import { type ClientConfig, resolveConfig } from './core/config.ts';
import { createTransport, type Transport } from './core/transport.ts';
import { createResources, type Resources } from './generated/rest/resources/index.gen.ts';
import { createLiveCalls, type LiveCalls } from './live/client.ts';
import { createLiveTransport } from './live/connect.ts';
import { createLiveEvents, type LiveEvents } from './live/events-client.ts';
import { browserTabEnvironment } from './live/tab-leader.ts';
import { createRestHttp } from './rest/request.ts';

export interface LavaUpClient {
  readonly api: Resources;
  readonly live: LiveCalls & { readonly events: LiveEvents };
  readonly auth: {
    onSignedOut(listener: () => void): () => void;
  };
}

export function createLavaUpClient(config: ClientConfig): LavaUpClient {
  const resolved = resolveConfig(config);
  const signedOut = new Set<() => void>();
  let liveEvents: LiveEvents | null = null;
  const onUnauthenticated = (): void => {
    liveEvents?.stop();
    resolved.onUnauthenticated();
    for (const listener of [...signedOut]) {
      listener();
    }
  };

  let transport: Transport | null = null;
  const auth = createAuthHandler(resolved.auth, () => {
    if (transport === null) {
      throw new Error('transport not ready');
    }
    return transport;
  });
  transport = createTransport({
    baseUrl: resolved.baseUrl,
    fetch: resolved.fetch,
    timeoutMs: resolved.timeoutMs,
    credentials: auth.credentials,
    headers: (request) => auth.headers(request),
  });

  const connect = createLiveTransport({
    baseUrl: resolved.baseUrl,
    fetch: resolved.fetch,
    auth,
    timeoutMs: resolved.timeoutMs,
  });
  liveEvents = createLiveEvents({
    transport: connect,
    timing: resolved.live,
    canWatch: auth.canWatch,
    tabs: resolved.live.shareAcrossTabs ? browserTabEnvironment() : null,
    onUnauthenticated,
  });

  return {
    api: createResources(createRestHttp(transport, auth, onUnauthenticated)),
    live: { ...createLiveCalls(connect), events: liveEvents },
    auth: {
      onSignedOut(listener) {
        signedOut.add(listener);
        return () => signedOut.delete(listener);
      },
    },
  };
}
