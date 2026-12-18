import { day, moment, type People, step } from './context.ts';
import type { SpaceSeed } from './structure.ts';

const TEMPLATES: readonly { name: string; description: string; items: readonly string[] }[] = [
  {
    name: 'New teammate onboarding',
    description: 'First-week checklist for someone joining the team.',
    items: [
      'Create accounts (email, GitHub, Lava Up)',
      'Add to the right spaces and teams',
      'Pair on a first small ticket',
      'Walk through the release process',
      'Schedule a 30-day check-in',
    ],
  },
  {
    name: 'Sprint retrospective',
    description: 'Run the same retro every sprint.',
    items: ['Collect what went well', 'Collect what to improve', 'Vote on one change', 'Assign an owner', 'Share notes'],
  },
  {
    name: 'Client kickoff',
    description: 'Before any work starts on a new client project.',
    items: ['Agree scope and budget', 'Name a contact on each side', 'Share the planning board', 'Book the first demo'],
  },
];

/**
 * Makes the admin's "My Work" and the Template Center look lived-in: due dates spread over
 * overdue / today / this week / later, time tracked this week, and a few useful templates.
 */
export async function seedShowcase(people: People, spaces: readonly SpaceSeed[]): Promise<void> {
  const admin = people.admin;
  step('my work: due dates and this week’s time');
  const mine = await admin.api.tasks.mine({ archived: false, top_level: true, limit: 50 });
  const open = mine.items.filter((task) => task.status.category === 'not_started' || task.status.category === 'active');
  const offsets = [-3, -1, 0, 0, 2, 4, 6, 12, 20];
  for (const [index, task] of open.slice(0, offsets.length).entries()) {
    await admin.api.tasks.update(task.id, { start_date: null, due_date: day(offsets[index] ?? 0) });
  }
  const weekday = (new Date().getDay() + 6) % 7;
  for (const [index, task] of open.slice(0, 4).entries()) {
    const offset = -Math.min(weekday, index);
    await admin.api.time.createManual(task.id, {
      started_at: moment(offset, 9 + index),
      duration_seconds: (index + 2) * 45 * 60,
      note: 'Focused work',
    });
  }

  step('template center');
  for (const space of spaces.slice(0, 2)) {
    for (const template of TEMPLATES) {
      await space.lead.api.templates.create(space.id, {
        kind: 'todo_list',
        name: template.name,
        description: template.description,
        payload: { items: template.items.map((text) => ({ text })) },
      });
    }
  }
}
