import type { TaskResponse } from '../src/rest/index.ts';
import { faker, type People, pick, some, step } from './context.ts';
import type { Session } from './session.ts';
import type { WorkSeed } from './work.ts';

const DONE_WORK: readonly string[] = [
  'Implemented the change behind a feature flag and covered the happy path and the empty state with unit tests. Verified on staging in Chrome and Safari.',
  'Refactored the request handler, added input validation and a regression test for the bug in the ticket. QA can follow the steps in the description.',
  'Built the UI from the Figma spec, wired it to the API and checked keyboard navigation and screen reader labels. Screenshots are attached to the PR.',
  'Fixed the race condition by moving the write into the transaction. Load-tested with 200 concurrent requests; no duplicates anymore.',
  'Migrated the old records with a backfill script (dry run first, then for real). Spot-checked 50 rows; numbers match the export.',
  'Added the endpoint, documented it in the OpenAPI spec and updated the SDK. The mobile team can start integrating.',
  'Tuned the query with a composite index: p95 went from 840 ms to 45 ms on the production-sized dataset.',
  'Updated copy and translations, checked the layout on small screens and in dark mode.',
];

const FOLLOW_UPS: readonly string[] = [
  'Reviewer asked for an extra test around time zones; added it and re-ran the suite.',
  'Product checked the flow on staging and approved the copy change.',
  'Found one edge case while testing acceptance (empty list); fixed in a follow-up commit.',
];

/** The session that may move the task: an assignee who can edit, else the admin. */
function moverFor(people: People, task: TaskResponse): Session {
  const ids = new Set(task.assignees.map((person) => person.user_id));
  const assignees = people.developers.filter((person) => ids.has(person.userId));
  return assignees[0] ?? people.admin;
}

async function moveWithNote(people: People, task: TaskResponse, statusId: string, note: string): Promise<boolean> {
  for (const session of [moverFor(people, task), people.admin]) {
    try {
      await session.api.tasks.update(task.id, { status_id: statusId, work_note: note });
      return true;
    } catch {
      // A viewer cannot move tasks; the admin can.
    }
  }
  return false;
}

/**
 * The "Acceptance" status asks for a work note. Some tasks and subtasks of every active sprint sit
 * there with what their developer did; a few went on to Done with a second note.
 */
export async function seedWorkNotes(people: People, works: readonly WorkSeed[]): Promise<void> {
  step('work notes: tasks moved to Acceptance with what was done');
  let notes = 0;
  for (const work of works) {
    const { acceptance, done } = work.group.statuses;
    const inSprint = [...work.tasks, ...work.subtasks].filter((task) => task.sprint_id === work.sprints.active.id);
    const pool = inSprint.length > 0 ? inSprint : work.tasks;
    for (const stale of some(pool, 2, 4)) {
      const task = await people.admin.api.tasks.get(stale.id);
      if (!(await moveWithNote(people, task, acceptance.id, pick(DONE_WORK)))) {
        continue;
      }
      notes += 1;
      if (faker.datatype.boolean({ probability: 0.35 })) {
        await moverFor(people, task)
          .api.tasks.createTasksWorkNotes(task.id, { body: pick(FOLLOW_UPS) })
          .catch(() => people.admin.api.tasks.createTasksWorkNotes(task.id, { body: pick(FOLLOW_UPS) }));
        notes += 1;
      }
      if (faker.datatype.boolean({ probability: 0.25 })) {
        await people.admin.api.tasks.update(task.id, { status_id: done.id });
      }
    }
  }
  console.log(`  ${String(notes)} work notes`);
}
