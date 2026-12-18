import type { Action, CreateWidgetRequest, Trigger } from '../src/rest/index.ts';
import { faker, moment, type People, pick, required, some, step } from './context.ts';
import type { WorkSeed } from './work.ts';

function widgets(work: WorkSeed): CreateWidgetRequest[] {
  const scope = { kind: 'group', id: work.group.id };
  const dropdown = required(
    work.fields.find((field) => field.kind === 'dropdown'),
    'dropdown field',
  );
  const at = (x: number, y: number, width = 6, height = 4) => ({ x, y, width, height });
  return [
    {
      kind: 'status_breakdown',
      title: 'Status by category',
      layout: at(0, 0),
      configuration: { kind: 'status_breakdown', scope, group_by: 'category' },
    },
    { kind: 'workload', title: 'Workload', layout: at(6, 0), configuration: { kind: 'workload', scope } },
    {
      kind: 'sprint_burndown',
      title: 'Current sprint burndown',
      layout: at(0, 4, 12),
      configuration: { kind: 'sprint_burndown', sprint_id: work.sprints.active.id },
    },
    {
      kind: 'time_tracked',
      title: 'Time by person',
      layout: at(0, 8),
      configuration: { kind: 'time_tracked', scope, group_by: 'user' },
    },
    {
      kind: 'custom_field_summary',
      title: 'Customer impact',
      layout: at(6, 8),
      configuration: { kind: 'custom_field_summary', scope, field_id: dropdown.id },
    },
    {
      kind: 'task_list',
      title: 'Due soon',
      layout: at(0, 12, 12),
      configuration: { kind: 'task_list', group_id: work.group.id, sort: { kind: 'due_date' }, limit: 10 },
    },
    {
      kind: 'note',
      title: 'Read me',
      layout: at(0, 16, 12, 2),
      configuration: { kind: 'note', markdown: `**${work.group.name}** dashboard, seeded for demos.` },
    },
  ];
}

async function seedAutomations(people: People, work: WorkSeed): Promise<void> {
  const manager = work.space.lead;
  const rules: { name: string; trigger: Trigger; actions: Action[] }[] = [
    {
      name: 'Notify watchers when work is done',
      trigger: { kind: 'status_changed', to: { type: 'category', category: 'completed' } },
      actions: [
        { kind: 'notify', watchers: true },
        { kind: 'post_comment', body: 'Marked done automatically noticed by the bot.' },
      ],
    },
    {
      name: 'Escalate overdue work',
      trigger: { kind: 'due_date_reached', offset_days: 0 },
      actions: [{ kind: 'set_priority', priority: 'urgent' }],
    },
  ];
  for (const rule of rules) {
    await manager.api.automations.create(work.group.id, { ...rule, enabled: true });
  }
  const open = work.tasks.filter((task) => task.kind === 'task' && task.status.category !== 'completed');
  for (const task of open.slice(0, 2)) {
    await manager.api.tasks.update(task.id, { status_id: work.group.statuses.done.id });
  }
}

export async function seedExtras(people: People, works: readonly WorkSeed[]): Promise<void> {
  for (const work of works) {
    const manager = work.space.lead;
    step(`${work.group.key}: dashboards, automations, field visibility`);
    const dashboard = await manager.api.dashboards.createWorkspacesDashboards(work.space.id, {
      name: `${work.group.name} overview`,
      visibility: 'workspace',
      group_id: null,
    });
    for (const widget of widgets(work)) {
      await manager.api.dashboards.createDashboardsWidgets(dashboard.id, widget);
    }
    await seedAutomations(people, work);
    const hidden = required(
      work.fields.find((field) => field.kind === 'number'),
      'number field',
    );
    await people.admin.api.workspaces.putField(work.space.id, { field_id: hidden.id, visibility: 'manager' });
  }
  const spaces = [...new Map(works.map((work) => [work.space.id, work])).values()];
  for (const work of spaces) {
    const manager = work.space.lead;
    step(`${work.space.name}: sharing, todo lists, templates`);
    await manager.api.sharing.createLink({
      resource_type: 'task',
      resource_id: required(work.tasks[0], 'task').id,
      expires_at: null,
    });
    await manager.api.sharing.createLink({ resource_type: 'group', resource_id: work.group.id, expires_at: moment(30) });
    const outsider = people.everyone.find((member) => member !== people.admin && !work.space.members.includes(member));
    if (outsider !== undefined) {
      await manager.api.sharing.createGrant({
        resource_type: 'group',
        resource_id: work.group.id,
        grantee_email: outsider.email,
        expires_at: null,
      });
    }
    for (const name of ['Launch checklist', 'Office move']) {
      const list = await manager.api.todoLists.create(work.space.id, { name, description: faker.lorem.sentence() });
      for (let index = 0; index < 5; index += 1) {
        const item = await manager.api.todoLists.createItem(list.id, { text: faker.hacker.phrase().slice(0, 200) });
        if (index < 2) {
          await manager.api.todoLists.updateItem(item.id, { done: true });
        }
      }
    }
    const template = await manager.api.templates.create(work.space.id, {
      kind: 'todo_list',
      name: 'Weekly release',
      description: 'Everything we check before a release.',
      payload: {
        items: ['Freeze main', 'Run the full test suite', 'Write release notes', 'Tag the release'].map((text) => ({
          text,
        })),
      },
    });
    await manager.api.templates.instantiate(template.id, { title: 'Release this week' });
    await manager.api.templates.create(work.space.id, {
      kind: 'checklist',
      name: 'Code review',
      payload: { items: [{ text: 'Tests cover the change' }] },
    });
  }
  step('push devices, notification reads');
  for (const member of some(people.everyone, 2, 3)) {
    await member.api.push.registerDevice({
      platform: pick(['ios', 'android']),
      token: `demo-${faker.string.alphanumeric(32)}`,
      device_name: faker.commerce.productName(),
    });
    await member.api.push.setPreference({ push_enabled: true });
  }
  for (const member of people.everyone) {
    const unread = await member.api.notifications.list({ limit: 20 });
    for (const notification of unread.items.slice(0, Math.floor(unread.items.length / 2))) {
      await member.api.notifications.markRead(notification.id);
    }
  }
}
