import { faker, type People, pick, some, step } from './context.ts';
import type { Session } from './session.ts';
import type { WorkSeed } from './work.ts';

/**
 * Gives the development admin (the account "Fill demo credentials" signs in as) a realistic inbox.
 * Notifications are never written directly: teammates assign, mention, comment and move work
 * through the real API, and the backend notifies the admin as it would anyone. The admin joins
 * the first workspace and its lists for that, since the earlier steps leave them out of all of them.
 */
export async function seedNotifications(people: People, works: readonly WorkSeed[]): Promise<void> {
  const first = works[0];
  if (first === undefined) {
    return;
  }
  step('notifications: teammates assign, mention and comment for the admin');
  const { admin } = people;
  const space = first.space;
  const lists = works.filter((work) => work.space.id === space.id);

  const spaceMembers = await admin.api.workspaces.listWorkspacesMembers(space.id, { limit: 100 });
  if (!spaceMembers.items.some((member) => member.user_id === admin.userId)) {
    await admin.api.workspaces.add(space.id, admin.userId);
    await admin.api.workspaces.putRole(space.id, admin.userId, { workspace_role: 'manage' });
  }
  for (const work of lists) {
    const listMembers = await admin.api.groups.listGroupsMembers(work.group.id, { limit: 100 });
    if (!listMembers.items.some((member) => member.user_id === admin.userId)) {
      await admin.api.groups.add(work.group.id, admin.userId);
    }
  }

  const others = (work: WorkSeed): Session[] => work.group.members.filter((member) => member !== admin);
  // The seed's task copies predate sprint planning: ask for the active sprint's tasks as they are now.
  const sprintTasks = async (work: WorkSeed) =>
    (
      await admin.api.tasks.listGroupsTasks(work.group.id, {
        sprint_id: work.sprints.active.id,
        top_level: true,
        limit: 100,
      })
    ).items.filter((task) => task.kind === 'task' && task.status.category !== 'completed');

  for (const work of lists) {
    const teammates = others(work);
    const lead = work.space.lead;
    if (teammates.length === 0) {
      continue;
    }

    // Assignments, oldest first: a couple of tasks and a subtask (subtasks count as their work too).
    const assigned = some(await sprintTasks(work), 2, 3);
    for (const task of assigned) {
      await lead.api.tasks.addAssignee(task.id, admin.userId);
      await admin.api.tasks.watch(task.id);
    }
    const subtask = work.subtasks.find((item) => assigned.some((task) => task.id === item.parent_task_id));
    if (subtask !== undefined) {
      await lead.api.tasks.addAssignee(subtask.id, admin.userId);
    }

    // Comments on the admin's tasks reach them as a watcher; mentions reach them anywhere.
    for (const task of assigned) {
      await pick(teammates).api.comments.create(task.id, {
        body: faker.lorem.sentences({ min: 1, max: 2 }),
      });
    }
    for (const task of some(work.tasks, 1, 2)) {
      await pick(teammates).api.comments.create(task.id, {
        body: `<@${admin.userId}> ${pick(['can you review this before standup?', 'need your call on scope here.', 'this one is blocked on your approval.'])}`,
      });
    }

    // Someone moves the admin's work along.
    const moving = assigned[0];
    if (moving !== undefined) {
      // Developers may only edit tasks assigned to them: a co-assignee moves it, else the lead.
      const mover =
        teammates.find((member) => moving.assignees.some((person) => person.user_id === member.userId)) ?? lead;
      await mover.api.tasks.update(moving.id, { status_id: work.group.statuses.review.id });
    }
  }

  // Give the inbox a history: the oldest few are already read.
  await new Promise((done) => setTimeout(done, 500));
  const inbox = await admin.api.notifications.list({ limit: 100 });
  for (const notification of inbox.items.slice(Math.ceil(inbox.items.length / 2))) {
    await admin.api.notifications.markRead(notification.id);
  }
  console.log(
    `  ${String(inbox.items.length)} notifications for the admin, ${String(Math.ceil(inbox.items.length / 2))} unread`,
  );
}
