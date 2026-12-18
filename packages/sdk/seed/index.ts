import { seedAvailability } from './availability.ts';
import { seedChat } from './chat.ts';
import { seedCollaboration } from './collaboration.ts';
import { seedDetails } from './details.ts';
import { seedDocs } from './docs.ts';
import { loadEnv } from './env.ts';
import { seedExtras } from './extras.ts';
import { seedNotifications } from './notifications.ts';
import { seedPeople } from './people.ts';
import { seedPlanning } from './planning.ts';
import { seedPointLocks } from './point-locks.ts';
import { seedShowcase } from './showcase.ts';
import { seedStructure } from './structure.ts';
import { seedTeams } from './teams.ts';
import { seedWork, type WorkSeed } from './work.ts';
import { seedWorkNotes } from './workflow.ts';

const started = Date.now();
const env = loadEnv();
console.log(`Seeding ${env.apiUrl} (emails via ${env.mailpitUrl})`);

const people = await seedPeople(env);
const spaces = await seedStructure(people);
const works: WorkSeed[] = [];
for (const space of spaces) {
  const planners = [...people.managers, people.owner].filter((member) => space.members.includes(member));
  for (const group of space.groups) {
    const authors = planners.filter((member) => group.members.includes(member));
    works.push(await seedWork(people, space, group, authors.length > 0 ? authors : [space.lead]));
  }
}
for (const work of works) {
  await seedDetails(people, work, works);
}
for (const [index, work] of works.entries()) {
  await seedCollaboration(people, work, index === 0);
}
for (const space of spaces) {
  await seedDocs(
    people,
    works.filter((work) => work.space.id === space.id),
  );
}
await seedExtras(people, works);
await seedPlanning(people, spaces);
await seedTeams(people, spaces);
await seedNotifications(people, works);
await seedShowcase(people, spaces);
await seedWorkNotes(people, works);
await seedAvailability(people);
await seedChat(people, spaces, works);
await seedPointLocks(people, works);

const tasks = works.reduce((total, work) => total + work.tasks.length + work.subtasks.length, 0);
console.log(
  `\nDone in ${String(Math.round((Date.now() - started) / 1000))} s: ${String(spaces.length)} workspaces, ${String(works.length)} groups, ${String(tasks)} tasks.`,
);
console.log(`Sign in as ${env.adminEmail} (DEV_ADMIN_PASSWORD), or as any of:`);
for (const person of people.everyone.slice(1)) {
  console.log(`  ${person.email}`);
}
const locked = works[0];
if (locked !== undefined) {
  const hidden = people.developers.filter((developer) => locked.group.members.includes(developer)).slice(0, 3);
  console.log(
    `Sprint points of ${locked.sprints.active.name} (${locked.group.name}) and the ${locked.space.name} backlog are hidden from: ${hidden.map((person) => person.email).join(', ')}`,
  );
}
console.log('with the password from SEED_USER_PASSWORD (default "lava up demo password").');
