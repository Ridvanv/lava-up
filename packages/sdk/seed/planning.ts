import type { StatusResponse } from '../src/rest/index.ts';
import { faker, type People, pick, required, step } from './context.ts';
import type { Session } from './session.ts';
import type { SpaceSeed } from './structure.ts';

/** One planned piece of work: a month, a sale price, an estimate in hours, how far it got. */
interface PlanItem {
  readonly title: string;
  readonly month: string;
  readonly price: number | null;
  readonly hours: number;
  readonly state: 'done' | 'wrapping' | 'doing' | 'todo';
  /** Subtasks (ClickUp's "SLA - November" and "Team taken" rows). */
  readonly subtasks?: readonly string[];
  readonly checklist?: number;
}

const MONTHS = [
  '2026-04-01',
  '2026-05-01',
  '2026-06-01',
  '2026-07-01',
  '2026-08-01',
  '2026-09-01',
  '2026-10-01',
  '2026-11-01',
  '2026-12-01',
];

function plan(): PlanItem[] {
  const items: PlanItem[] = [];
  for (const [index, month] of MONTHS.entries()) {
    const past = month < '2026-11-01';
    const current = month === '2026-12-01';
    const monthName = new Date(`${month}T00:00:00Z`).toLocaleDateString('en-GB', { month: 'long', timeZone: 'UTC' });
    items.push({
      title: `SLA - ${monthName}`,
      month,
      price: null,
      hours: 14,
      state: past ? 'done' : current ? 'doing' : 'done',
      subtasks: ['Uptime check', 'Security updates', 'Backup restore test', 'Support tickets'],
    });
    if (index % 2 === 0) {
      items.push({
        title: 'Team tasks',
        month,
        price: null,
        hours: faker.number.int({ min: 20, max: 120 }),
        state: past ? 'done' : 'doing',
        subtasks: ['Code reviews', 'Planning sessions', 'Onboarding', 'Tooling upgrades'],
      });
    }
    if (index % 3 === 1) {
      items.push({
        title: pick(['Extra tasks', 'Small fixes', 'Go-live preparation', 'Customer workshop']),
        month,
        price: pick([1500, 2500, null]),
        hours: faker.number.int({ min: 3, max: 25 }),
        state: past ? 'done' : 'doing',
      });
    }
  }
  return items;
}

async function planningStatuses(admin: Session, groupId: string): Promise<Record<PlanItem['state'], StatusResponse>> {
  const wrapping = await admin.api.statuses.create(groupId, {
    name: 'Wrapping up',
    category: 'active',
    color: '#E5486F',
  });
  const all = (await admin.api.statuses.list(groupId)).items;
  const named = (name: string) =>
    required(
      all.find((status) => status.name === name),
      `planning status ${name}`,
    );
  return { todo: named('To Do'), doing: named('In Progress'), wrapping, done: named('Done') };
}

/** A few manual time entries inside the month, at most 8 hours each, adding up to about `minutes`. */
async function logTime(person: Session, taskId: string, month: string, minutes: number): Promise<void> {
  let left = minutes;
  let dayOfMonth = 2;
  while (left > 0 && dayOfMonth <= 26) {
    const chunk = Math.min(left, 8 * 60);
    await person.api.time.createManual(taskId, {
      started_at: `${month.slice(0, 8)}${String(dayOfMonth).padStart(2, '0')}T08:00:00Z`,
      duration_seconds: chunk * 60,
      note: 'Planned work',
    });
    left -= chunk;
    dayOfMonth += 3;
  }
}

/** The real sprints were adopted into the planning: give them a budget, a price and an owner. */
async function enrichSprints(
  admin: Session,
  teamId: string,
  priceId: string,
  workers: readonly Session[],
  everyone: readonly Session[],
): Promise<void> {
  const planning = await admin.api.workspaces.getWorkspacesPlanning(teamId);
  for (const item of planning.items) {
    if (item.sprint === null) continue;
    await admin.api.time.setEstimate(item.task.id, { minutes: faker.number.int({ min: 40, max: 75 }) * 60 });
    await admin.api.fields.set(item.task.id, priceId, { value: pick([7500, 10000, 10000, 12500]) });
    await admin.api.tasks.addAssignee(item.task.id, pick(workers.length > 0 ? workers : everyone).userId);
  }
}

const PREP_STEPS = [
  'Scope agreed with the client',
  'Estimate and price approved',
  'Designs ready',
  'Stories written and refined',
  'Team and lead available',
  'Kick-off planned',
];

/** Sprints still in prep for January: details and a prep checklist, waiting for "Plan". */
async function prepWork(
  admin: Session,
  groupId: string,
  todoId: string,
  priceId: string,
  spaces: readonly SpaceSeed[],
): Promise<void> {
  const projects = spaces.flatMap((space) => space.groups.map((group) => group.name)).slice(0, 3);
  for (const [index, project] of projects.entries()) {
    const task = await admin.api.tasks.createGroupsTasks(groupId, {
      title: `${project} Sprint - January`,
      description: `Next sprint for ${project}: ${faker.company.catchPhrase().toLowerCase()}.`,
      status_id: todoId,
    });
    await admin.api.time.setPlannedMonth(task.id, { planned_month: '2027-01-01' });
    await admin.api.time.setEstimate(task.id, { minutes: faker.number.int({ min: 40, max: 70 }) * 60 });
    await admin.api.fields.set(task.id, priceId, { value: pick([7500, 10000, 12500]) });
    const checklist = await admin.api.checklists.createTasksChecklists(task.id, { name: 'Prep' });
    for (const [step, text] of PREP_STEPS.entries()) {
      const updated = await admin.api.checklists.createChecklistsItems(checklist.id, { text, assignee_id: null });
      const entry = updated.items.at(-1);
      if (entry !== undefined && step < 4 - index) {
        await admin.api.checklists.update(entry.id, { done: true });
      }
    }
  }
}

/** Team docs: the company handbook and the planning rules, next to the planning in the team space. */
async function teamDocs(admin: Session, teamId: string): Promise<void> {
  const docs = [
    {
      name: 'Team handbook',
      pages: [
        { title: 'Welcome', body: faker.lorem.paragraphs(2) },
        { title: 'How we work', body: faker.lorem.paragraphs(3) },
      ],
    },
    {
      name: 'Planning rules',
      pages: [
        {
          title: 'Capacity',
          body: "Plan at most 85% of everyone's month. Sprints get an estimate before the month starts.",
        },
      ],
    },
  ];
  for (const plan of docs) {
    const doc = await admin.api.docs.createWorkspacesDocs(teamId, { name: plan.name });
    for (const page of plan.pages) {
      await admin.api.docs.createDocsPages(doc.id, page);
    }
  }
}

/**
 * One team space for the whole company (ClickUp "Team & Company") with the single planning list
 * ("Planning V2"): every space's sprints per month, sale prices, capacity, plus team docs.
 */
export async function seedPlanning(people: People, spaces: readonly SpaceSeed[]): Promise<void> {
  const { admin, everyone } = people;
  step('Team: planning with every sprint, prep work, sale prices, capacity, docs');
  const team = await admin.api.workspaces.createTeam({ name: 'Lava Team' });
  const teamId = team.workspace_id;
  const groupId = required(team.planning_group_id ?? undefined, 'team planning list');
  const statuses = await planningStatuses(admin, groupId);
  const price = await admin.api.fields.createGroupsFields(groupId, { kind: 'number', name: 'Sale price' });
  // A part-timer and a four-day week, so the capacity view shows different months.
  const [partTimer, fourDays] = everyone.slice(-2);
  if (partTimer !== undefined) {
    await admin.api.workspaces.setCapacity(teamId, partTimer.userId, { weekly_capacity_minutes: 16 * 60 });
  }
  if (fourDays !== undefined) {
    await admin.api.workspaces.setCapacity(teamId, fourDays.userId, { weekly_capacity_minutes: 32 * 60 });
  }
  const workers = everyone.filter((member) => member !== partTimer);
  for (const item of plan()) {
    const task = await admin.api.tasks.createGroupsTasks(groupId, {
      title: item.title,
      status_id: statuses[item.state].id,
    });
    await admin.api.time.setPlannedMonth(task.id, { planned_month: item.month });
    await admin.api.time.setEstimate(task.id, { minutes: item.hours * 60 });
    if (item.price !== null) {
      await admin.api.fields.set(task.id, price.id, { value: item.price });
    }
    const assignees = item.subtasks === undefined ? [pick(workers)] : [];
    if (faker.datatype.boolean({ probability: 0.3 }) && item.subtasks === undefined) {
      assignees.push(pick(everyone));
    }
    for (const person of new Set(assignees)) {
      await admin.api.tasks.addAssignee(task.id, person.userId);
    }
    for (const title of item.subtasks ?? []) {
      await admin.api.tasks.createGroupsTasks(groupId, {
        title,
        parent_task_id: task.id,
        status_id: statuses[item.state].id,
      });
    }
    if (item.checklist !== undefined) {
      const checklist = await admin.api.checklists.createTasksChecklists(task.id, { name: 'Sprint scope' });
      const done = item.state === 'done' ? faker.number.int({ min: 4, max: 12 }) : faker.number.int({ min: 0, max: 4 });
      for (let index = 0; index < item.checklist; index += 1) {
        const updated = await admin.api.checklists.createChecklistsItems(checklist.id, {
          text: `Story ${String(index + 1)}`,
          assignee_id: null,
        });
        const entry = updated.items.at(-1);
        if (entry !== undefined && index < done) {
          await admin.api.checklists.update(entry.id, { done: true });
        }
      }
    }
    if (item.month < '2026-12-01' && item.state !== 'todo') {
      const ratio =
        item.state === 'done'
          ? faker.number.float({ min: 0.6, max: 1.05 })
          : faker.number.float({ min: 0.1, max: 0.5 });
      await logTime(pick(everyone), task.id, item.month, Math.round(item.hours * 60 * ratio));
    }
  }
  await enrichSprints(admin, teamId, price.id, workers, everyone);
  await prepWork(admin, groupId, statuses.todo.id, price.id, spaces);
  await teamDocs(admin, teamId);
}
