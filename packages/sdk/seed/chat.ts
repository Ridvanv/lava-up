import type { ChannelResponse, Mention, MentionResultResponse, TaskResponse } from '../src/rest/index.ts';
import { type People, pick, required, step } from './context.ts';
import type { Session } from './session.ts';
import type { SpaceSeed } from './structure.ts';
import type { WorkSeed } from './work.ts';

type Part = string | Mention;

const at = (person: Session): Mention => ({ kind: 'user', ref: person.userId, label: person.name, workspace_id: null });
const task = (item: TaskResponse): Mention => ({
  kind: 'task',
  ref: item.id,
  label: `${item.key} ${item.title}`.slice(0, 200),
  workspace_id: item.workspace_id,
});
const link = (url: string): Mention => ({
  kind: url.startsWith('https://github.com/') ? 'github' : 'link',
  ref: url,
  label: url,
  workspace_id: null,
});
const found = (result: MentionResultResponse): Mention => ({
  kind: result.kind,
  ref: result.ref,
  label: result.label.slice(0, 200),
  workspace_id: result.workspace_id ?? null,
});

/** Joins text and mentions the way the composer writes them (`@label`, bare URLs). */
function compose(parts: readonly Part[]): { body: string; mentions: Mention[] } {
  const mentions: Mention[] = [];
  const body = parts
    .map((part) => {
      if (typeof part === 'string') {
        return part;
      }
      mentions.push(part);
      return part.kind === 'link' || part.kind === 'github' ? part.label : `@${part.label}`;
    })
    .join('');
  return { body, mentions };
}

async function say(author: Session, channel: ChannelResponse, parts: readonly Part[], parentId?: string): Promise<string> {
  const { body, mentions } = compose(parts);
  const message = await author.api.chat.post(channel.id, { body, mentions, parent_id: parentId ?? null });
  return message.id;
}

/** Channels for everyone, per space and private, DMs, threads, and mentions of every kind. */
export async function seedChat(people: People, spaces: readonly SpaceSeed[], works: readonly WorkSeed[]): Promise<void> {
  step('chat: channels, direct messages, threads and mentions');
  const { admin, owner, managers, developers, everyone } = people;
  const manager = required(managers[0], 'project manager');
  const dev = (index: number) => required(developers[index], `developer ${String(index + 1)}`);
  const [dev1, dev2, dev3] = [dev(0), dev(1), dev(2)];
  const web = required(works[0], 'first group');
  const api = works.find((work) => work.group.key === 'API') ?? web;
  const ids = (sessions: readonly Session[]) => sessions.map((session) => session.userId);

  const general = await admin.api.chat.create({
    name: 'general',
    topic: 'Company-wide announcements and anything that does not fit elsewhere',
    member_ids: ids(everyone),
  });
  const random = await admin.api.chat.create({ name: 'random', topic: 'Coffee, music and memes', member_ids: ids(everyone) });
  const releases = await manager.api.chat.create({
    name: 'release-train',
    topic: 'What ships this week and what is blocking it',
    workspace_id: web.space.id,
    member_ids: ids(web.space.members),
  });
  const leadership = await admin.api.chat.create({
    name: 'leadership',
    topic: 'Planning, hiring and budget',
    is_private: true,
    member_ids: ids([...managers, owner]),
  });
  // Every space gets a channel (named after it) when it is created; the seed talks in those.
  const channels = await admin.api.chat.channels();
  const spaceChannels: ChannelResponse[] = spaces.map((space) =>
    required(
      channels.find((channel) => channel.workspace_id === space.id && channel.name === space.name.trim()),
      `channel of ${space.name}`,
    ),
  );

  const docs = (await admin.api.chat.mentions({ q: '' })).filter((result) => result.kind === 'doc');
  const lists = (await admin.api.chat.mentions({ q: '' })).filter((result) => result.kind === 'list');
  const sprint: Mention = {
    kind: 'sprint',
    ref: web.sprints.active.id,
    label: web.sprints.active.name,
    workspace_id: web.space.id,
  };
  const webTask = (index: number) => required(web.tasks[index], 'web task');
  const [first, second, third] = [webTask(0), webTask(1), webTask(2)];
  const apiTask = required(api.tasks[0], 'api task');

  await say(admin, general, ['Welcome to Lava Up chat! 🎉 Use ', '@', ' to mention people, tasks, sprints, docs and lists.']);
  await say(owner, general, ['Quarterly planning starts Monday. ', at(manager), ' will share the agenda.']);
  const handbook = docs[0];
  await say(manager, general, [
    'Agenda is in ',
    ...(handbook === undefined ? ['the team docs'] : [found(handbook)]),
    '. Please add your topics before Friday.',
  ]);
  await say(dev2, random, ['Anyone up for lunch at the new ramen place? 🍜']);
  await say(dev3, random, ['Count me in. Also: https://example.com/lavaup-playlist for focus music']);

  const kickoff = await say(manager, releases, [
    'Release checklist for ',
    sprint,
    ': we are aiming for Thursday. Remaining blockers below 👇',
  ]);
  await say(dev1, releases, [task(first), ' is in review: https://github.com/acme/web/pull/1284'], kickoff);
  await say(dev2, releases, ['I am finishing ', task(second), ', branch https://github.com/acme/web/tree/feature/web-checkout'], kickoff);
  await say(manager, releases, ['Thanks! ', at(dev3), ' can you pair on ', task(third), '?'], kickoff);
  await say(dev3, releases, ['Yes, after standup.'], kickoff);
  await say(owner, releases, ['Reminder: anything moved to Acceptance needs a work note so QA knows what changed.']);
  const board = lists.find((result) => result.workspace_id === web.space.id) ?? lists[0];
  await say(dev1, releases, [
    'Moved my tickets on ',
    ...(board === undefined ? ['the board'] : [found(board)]),
    '. Release notes draft: https://docs.google.com/document/d/release-notes',
  ]);

  const [productChannel] = spaceChannels;
  if (productChannel !== undefined) {
    await say(manager, productChannel, ['Platform API heads-up: ', task(apiTask), ' changes the auth flow.']);
    await say(dev2, productChannel, ['Got it, I will update the mobile client this sprint.']);
  }
  await say(owner, leadership, ['Budget for Q1 contractors is approved. ', at(manager), ' can start interviews.']);
  await say(manager, leadership, ['Great, I will post the role in the hiring list.']);

  const dm = await admin.api.chat.direct({ user_id: dev1.userId });
  await say(admin, dm, ['Hey ', at(dev1), ', could you take a look at ', task(pick(web.tasks)), ' today?']);
  await say(dev1, dm, ['Sure, I will pick it up after lunch.']);
  const dmManager = await manager.api.chat.direct({ user_id: dev2.userId });
  await say(manager, dmManager, ['Nice work on the release, thank you! 🙌']);
  await say(dev2, dmManager, ['Thanks! The work notes made the QA handover much easier.']);
  console.log(`  ${String(4 + spaceChannels.length)} channels, 2 direct messages`);
}
