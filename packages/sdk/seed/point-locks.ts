import { type People, step } from './context.ts';
import type { WorkSeed } from './work.ts';

/**
 * Hidden sprint points: the development admin locks the points of the first list's active sprint,
 * and of that space's backlog, and hides them from a few of its developers. Signed in as one of them, the "Sprint points" column
 * shows a lock instead of values; as the admin, the lock next to the header can change or remove it.
 */
export async function seedPointLocks(people: People, works: readonly WorkSeed[]): Promise<void> {
  const work = works[0];
  if (work === undefined) {
    return;
  }
  const developers = people.developers.filter((developer) => work.group.members.includes(developer)).slice(0, 3);
  if (developers.length === 0) {
    return;
  }
  const sprint = work.sprints.active;
  step(`hidden sprint points: ${sprint.name} (${work.group.name}) locked by the admin from ${String(developers.length)} developers`);
  await people.admin.api.sprints.lockPoints(sprint.id, {
    hidden_from: developers.map((developer) => developer.userId),
  });
  step(`hidden backlog points: ${work.space.name} backlog locked by the admin from the same developers`);
  await people.admin.api.sprints.lockBacklogPoints(work.space.id, {
    hidden_from: developers.map((developer) => developer.userId),
  });
}
