import type { FieldKind, FieldResponse, SprintResponse, TaskPriority, TaskResponse } from '../src/rest/index.ts';
import { day, faker, type People, pick, required, some, step } from './context.ts';
import type { Session } from './session.ts';
import type { GroupSeed, SpaceSeed } from './structure.ts';

export interface WorkSeed {
  readonly group: GroupSeed;
  readonly space: SpaceSeed;
  readonly fields: readonly FieldResponse[];
  readonly epics: readonly string[];
  readonly sprints: { readonly past: SprintResponse; readonly active: SprintResponse; readonly next: SprintResponse };
  readonly tasks: readonly TaskResponse[];
  readonly subtasks: readonly TaskResponse[];
  readonly assignments: Map<string, Session[]>;
}

const FIELDS: readonly { name: string; kind: FieldKind; options?: string[] }[] = [
  { name: 'Customer impact', kind: 'dropdown', options: ['Low', 'Medium', 'High', 'Critical'] },
  { name: 'Platforms', kind: 'labels', options: ['Web', 'iOS', 'Android', 'Desktop'] },
  { name: 'Effort (hours)', kind: 'number' },
  { name: 'Release date', kind: 'date' },
  { name: 'Needs QA', kind: 'checkbox' },
  { name: 'Spec', kind: 'url' },
  { name: 'Requester', kind: 'email' },
  { name: 'Reviewer', kind: 'user' },
  { name: 'Notes', kind: 'text' },
];

const PRIORITIES: readonly TaskPriority[] = ['urgent', 'high', 'normal', 'normal', 'low'];

function title(): string {
  const verb = pick([
    'Build',
    'Fix',
    'Refactor',
    'Design',
    'Document',
    'Test',
    'Ship',
    'Investigate',
    'Migrate',
    'Polish',
  ]);
  return `${verb} ${faker.hacker.adjective()} ${faker.hacker.noun()} ${pick(['flow', 'screen', 'endpoint', 'report', 'integration', 'settings'])}`;
}

function description(): string {
  return [
    faker.lorem.paragraph(),
    '',
    '**Acceptance criteria**',
    ...Array.from({ length: 3 }, () => `- ${faker.lorem.sentence()}`),
  ].join('\n');
}

async function seedFields(manager: Session, group: GroupSeed): Promise<FieldResponse[]> {
  const fields: FieldResponse[] = [];
  for (const field of FIELDS) {
    fields.push(
      await manager.api.fields.createGroupsFields(group.id, {
        name: field.name,
        kind: field.kind,
        options: (field.options ?? []).map((name) => ({
          name,
          color: faker.color.rgb({ format: 'hex' }).toUpperCase(),
        })),
      }),
    );
  }
  return fields;
}

async function seedSprints(manager: Session, group: GroupSeed): Promise<WorkSeed['sprints']> {
  const lead = pick(group.members).userId;
  const create = (name: string, from: number, to: number) =>
    manager.api.sprints.create(group.id, {
      name,
      start_date: day(from),
      end_date: day(to),
      lead_id: lead,
      goal: faker.company.catchPhrase(),
    });
  return {
    past: await create(`${group.key} Sprint 1`, -28, -15),
    active: await create(`${group.key} Sprint 2`, -14, -1),
    next: await create(`${group.key} Sprint 3`, 0, 13),
  };
}

async function createTask(author: Session, group: GroupSeed, parent: TaskResponse | null): Promise<TaskResponse> {
  const start = faker.number.int({ min: -30, max: 20 });
  return author.api.tasks.createGroupsTasks(group.id, {
    title: title(),
    description: description(),
    priority: pick(PRIORITIES),
    story_points: pick([1, 2, 3, 5, 8, 13]),
    start_date: day(start),
    due_date: day(start + faker.number.int({ min: 2, max: 14 })),
    status_id: pick([group.statuses.todo.id, group.statuses.doing.id, group.statuses.review.id]),
    parent_task_id: parent?.id ?? null,
  });
}

export async function seedWork(
  people: People,
  space: SpaceSeed,
  group: GroupSeed,
  editors: readonly Session[],
): Promise<WorkSeed> {
  step(`${group.key}: fields, epics, sprints, tasks`);
  const manager = space.lead;
  const fields = await seedFields(manager, group);
  const epics: string[] = [];
  for (let index = 0; index < 3; index += 1) {
    const epic = await manager.api.epics.create(group.id, {
      name: faker.commerce.productName(),
      description: faker.lorem.sentence(),
      color: faker.color.rgb({ format: 'hex' }).toUpperCase(),
      start_date: day(-30 + index * 14),
      target_date: day(index * 14 + 10),
    });
    epics.push(epic.id);
  }
  const sprints = await seedSprints(manager, group);
  const tasks: TaskResponse[] = [];
  const subtasks: TaskResponse[] = [];
  for (let index = 0; index < 16; index += 1) {
    const task = await createTask(pick(editors), group, null);
    tasks.push(task);
    for (let child = 0; child < faker.number.int({ min: 0, max: 3 }); child += 1) {
      subtasks.push(await createTask(pick(editors), group, task));
    }
  }
  for (const name of ['Beta release', 'General availability']) {
    tasks.push(
      await manager.api.tasks.createGroupsTasks(group.id, {
        title: `${group.name}: ${name}`,
        kind: 'milestone',
        start_date: day(name === 'Beta release' ? 10 : 30),
        due_date: day(name === 'Beta release' ? 10 : 30),
      }),
    );
  }
  for (const task of some(tasks, 6, 10)) {
    await manager.api.tasks.setEpic(task.id, { epic_id: pick(epics) });
  }
  return { group, space, fields, epics, sprints, tasks, subtasks, assignments: new Map() };
}

export function fieldValue(field: FieldResponse, members: readonly Session[]): boolean | number | string | string[] {
  const options = field.options.map((option) => option.id);
  switch (field.kind) {
    case 'dropdown':
      return pick(options);
    case 'labels':
      return some(options, 1, 3);
    case 'number':
      return faker.number.int({ min: 1, max: 40 });
    case 'date':
      return day(faker.number.int({ min: 5, max: 60 }));
    case 'checkbox':
      return faker.datatype.boolean();
    case 'url':
      return `https://docs.example.com/specs/${faker.string.alphanumeric(8).toLowerCase()}`;
    case 'email':
      return faker.internet.email({ provider: 'customer.example.com' }).toLowerCase();
    case 'user':
      return required(pick(members), 'member').userId;
    case 'text':
      return faker.lorem.sentence();
  }
}
