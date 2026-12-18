import type { Role } from '../src/rest/index.ts';
import { faker, type People, step } from './context.ts';
import type { SeedEnv } from './env.ts';
import { activationToken } from './mailpit.ts';
import { type Session, signIn } from './session.ts';

const ROLES: readonly Role[] = [
  'project_manager',
  'project_manager',
  'product_owner',
  'developer',
  'developer',
  'developer',
  'developer',
  'developer',
];

export async function seedPeople(env: SeedEnv): Promise<People> {
  step('people: admin, 2 project managers, 1 product owner, 5 developers');
  const admin = await signIn(env, env.adminEmail, env.adminPassword);
  const existing = await admin.api.users.list({ limit: 100 });
  const sessions: { role: Role; session: Session }[] = [];
  for (const role of ROLES) {
    const first = faker.person.firstName();
    const last = faker.person.lastName();
    const email = faker.internet
      .email({ firstName: first, lastName: last, provider: 'demo.lavaup.local' })
      .toLowerCase();
    if (!existing.items.some((user) => user.email === email)) {
      await admin.api.users.invite({ email, display_name: `${first} ${last}`, role });
      const token = await activationToken(env.mailpitUrl, email);
      await admin.api.auth.activate({ token, password: env.userPassword });
    }
    sessions.push({ role, session: await signIn(env, email, env.userPassword) });
  }
  const of = (role: Role): Session[] => sessions.filter((entry) => entry.role === role).map((entry) => entry.session);
  const owner = of('product_owner')[0];
  if (owner === undefined) {
    throw new Error('seed: no product owner');
  }
  const managers = of('project_manager');
  const developers = of('developer');
  return { admin, managers, owner, developers, everyone: [admin, ...managers, owner, ...developers] };
}
