import type { LinkRelation, TaskResponse } from '../src/rest/index.ts';
import { faker, type People, pick, some, step } from './context.ts';
import type { Session } from './session.ts';
import { fieldValue, type WorkSeed } from './work.ts';

const CHECKLISTS = ['Definition of done', 'Release checklist', 'Review'];
const RELATIONS: readonly LinkRelation[] = ['blocks', 'blocked_by', 'relates_to'];

async function decorate(work: WorkSeed, manager: Session, task: TaskResponse): Promise<void> {
  const assignees = some(work.group.members, 1, 2);
  for (const assignee of assignees) {
    await manager.api.tasks.addAssignee(task.id, assignee.userId);
  }
  work.assignments.set(task.id, assignees);
  for (const tag of some(work.space.tags, 0, 2)) {
    await manager.api.tasks.addTag(task.id, tag.id);
  }
  for (const field of some(work.fields, 3, 6)) {
    await manager.api.fields.set(task.id, field.id, { value: fieldValue(field, work.group.members) });
  }
  if (faker.datatype.boolean({ probability: 0.5 })) {
    const checklist = await manager.api.checklists.createTasksChecklists(task.id, { name: pick(CHECKLISTS) });
    for (let index = 0; index < faker.number.int({ min: 2, max: 5 }); index += 1) {
      const updated = await manager.api.checklists.createChecklistsItems(checklist.id, {
        text: faker.hacker.phrase().slice(0, 200),
        assignee_id: faker.datatype.boolean() ? pick(work.group.members).userId : null,
      });
      const item = updated.items.at(-1);
      if (item !== undefined && faker.datatype.boolean({ probability: 0.4 })) {
        await manager.api.checklists.update(item.id, { done: true });
      }
    }
  }
}

async function runSprints(work: WorkSeed, manager: Session): Promise<void> {
  const { past, active, next } = work.sprints;
  const shuffled = faker.helpers.shuffle(work.tasks.filter((task) => task.kind === 'task'));
  const inPast = shuffled.slice(0, 6);
  const inActive = shuffled.slice(6, 12);
  const inNext = shuffled.slice(12, 15);
  await manager.api.sprints.addTasks(past.id, { task_ids: inPast.map((task) => task.id) });
  await manager.api.sprints.start(past.id);
  for (const task of inPast.slice(0, 4)) {
    await manager.api.tasks.update(task.id, { status_id: work.group.statuses.done.id });
  }
  await manager.api.sprints.complete(past.id, { move_to_sprint_id: active.id });
  await manager.api.sprints.addTasks(active.id, { task_ids: inActive.map((task) => task.id) });
  await manager.api.sprints.start(active.id);
  for (const task of inActive.slice(0, 2)) {
    await manager.api.tasks.update(task.id, { status_id: work.group.statuses.done.id });
  }
  await manager.api.tasks.update(required(inActive[2]).id, { status_id: work.group.statuses.blocked.id });
  await manager.api.sprints.addTasks(next.id, { task_ids: inNext.map((task) => task.id) });
}

function required(task: TaskResponse | undefined): TaskResponse {
  if (task === undefined) {
    throw new Error('seed: not enough tasks for the sprints');
  }
  return task;
}

export async function seedDetails(people: People, work: WorkSeed, others: readonly WorkSeed[]): Promise<void> {
  step(`${work.group.key}: assignees, tags, field values, checklists, links, sprints`);
  const manager = work.space.lead;
  for (const task of [...work.tasks, ...work.subtasks]) {
    await decorate(work, manager, task);
  }
  for (const watcher of work.group.members) {
    for (const task of some(work.tasks, 1, 3)) {
      await watcher.api.tasks.watch(task.id);
    }
  }
  const plain = work.tasks.filter((task) => task.kind === 'task');
  for (let index = 0; index + 1 < plain.length && index < 8; index += 2) {
    await manager.api.tasks.createTasksDependencyLinks(required(plain[index]).id, {
      task_id: required(plain[index + 1]).id,
      relation: pick(RELATIONS),
    });
  }
  const sibling = others.find((other) => other.space.id === work.space.id && other.group.id !== work.group.id);
  if (sibling !== undefined) {
    for (const task of some(plain, 1, 2)) {
      await manager.api.tasks.createTasksLinks(task.id, { group_id: sibling.group.id });
    }
  }
  await manager.api.tasks.update(required(plain.at(-1)).id, { status_id: work.group.statuses.cancelled.id });
  await runSprints(work, manager);
}
