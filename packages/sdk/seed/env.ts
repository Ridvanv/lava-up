import { existsSync, readFileSync } from 'node:fs';

export interface SeedEnv {
  readonly apiUrl: string;
  readonly origin: string;
  readonly mailpitUrl: string;
  readonly adminEmail: string;
  readonly adminPassword: string;
  readonly userPassword: string;
}

function readDotEnv(path: string): Map<string, string> {
  const values = new Map<string, string>();
  if (!existsSync(path)) {
    return values;
  }
  for (const line of readFileSync(path, 'utf8').split('\n')) {
    const match = /^\s*([A-Z0-9_]+)\s*=\s*(.*)\s*$/u.exec(line);
    if (match?.[1] !== undefined && match[2] !== undefined) {
      values.set(match[1], match[2].replace(/^"(.*)"$/u, '$1'));
    }
  }
  return values;
}

export function loadEnv(): SeedEnv {
  // The repository's .env: three levels up from seed/, four when run from the compiled .seed-build/.
  const dotEnv = readDotEnv(
    ['../../../.env', '../../../../.env']
      .map((relative) => new URL(relative, import.meta.url).pathname)
      .find((path) => existsSync(path)) ?? '.env',
  );
  const value = (name: string, fallback?: string): string => {
    const found = process.env[name] ?? dotEnv.get(name) ?? fallback;
    if (found === undefined || found === '') {
      throw new Error(`${name} is not set (environment or .env)`);
    }
    return found;
  };
  return {
    apiUrl: value('SEED_API_URL', `http://localhost:${value('APP_PORT', '8080')}/api/v1`),
    origin: value('APP_PUBLIC_URL', 'http://localhost:3000'),
    mailpitUrl: value('SEED_MAILPIT_URL', 'http://localhost:8025'),
    adminEmail: value('DEV_ADMIN_EMAIL'),
    adminPassword: value('DEV_ADMIN_PASSWORD'),
    userPassword: value('SEED_USER_PASSWORD', 'lava up demo password'),
  };
}
