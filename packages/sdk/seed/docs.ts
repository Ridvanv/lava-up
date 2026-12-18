import type { Block, PageResponse } from '../src/rest/index.ts';
import { faker, type People, pick, some, step } from './context.ts';
import type { Session } from './session.ts';
import type { WorkSeed } from './work.ts';

function statusBlocks(): Block[] {
  const text = (content: string) => [{ text: content }];
  return [
    { id: faker.string.uuid(), type: 'heading', attrs: { level: 2 }, rich_text: text('Weekly status') },
    {
      id: faker.string.uuid(),
      type: 'task_list',
      children: ['Update the roadmap', 'Review open bugs', 'Share release notes'].map((item, index) => ({
        id: faker.string.uuid(),
        type: 'task_item',
        attrs: { checked: index === 0 },
        children: [{ id: faker.string.uuid(), type: 'paragraph', rich_text: text(item) }],
      })),
    },
  ];
}

function pageBody(work: WorkSeed, mention: Session, links: readonly PageResponse[]): string {
  const tasks = some(work.tasks, 2, 3);
  return [
    `## ${faker.company.catchPhrase()}`,
    '',
    faker.lorem.paragraph(),
    '',
    `Owner: [@${mention.name}](user:${mention.userId})`,
    '',
    '> [!NOTE]',
    `> ${faker.lorem.sentence()}`,
    '',
    '### Related work',
    '',
    ...tasks.map((task) => `- [ ] [${task.key}](task:${task.key}) ${task.title}`),
    ...links.map((page) => `- See [${page.title}](page:${page.id})`),
    '',
    '| Area | Status | Owner |',
    '| --- | --- | --- |',
    ...Array.from(
      { length: 3 },
      () => `| ${faker.hacker.noun()} | ${pick(['On track', 'At risk', 'Done'])} | ${pick(work.group.members).name} |`,
    ),
    '',
    '```ts',
    `export const ${faker.hacker.noun().replaceAll(/[^a-z]/gu, '')}Limit = ${String(faker.number.int({ max: 500 }))};`,
    '```',
    '',
  ].join('\n');
}

/** A sprint's own docs (sprint docs): the plan of the active sprint and the retro of the past one. */
async function seedSprintDocs(work: WorkSeed): Promise<void> {
  const author = work.space.lead;
  const plans = [
    {
      sprint: work.sprints.active,
      name: `${work.sprints.active.name} plan`,
      pages: [
        {
          title: 'Goals',
          body: [
            '## Sprint goals',
            '',
            ...some(work.tasks, 2, 3).map((task) => `- [ ] [${task.key}](task:${task.key}) ${task.title}`),
            '',
            '## Risks',
            '',
            `- ${faker.lorem.sentence()}`,
            `- ${faker.lorem.sentence()}`,
            '',
          ].join('\n'),
        },
        { title: 'Daily notes', body: faker.lorem.paragraphs(2) },
      ],
    },
    {
      sprint: work.sprints.past,
      name: `${work.sprints.past.name} retro`,
      pages: [
        {
          title: 'Retrospective',
          body: [
            '## What went well',
            '',
            `- ${faker.lorem.sentence()}`,
            `- ${faker.lorem.sentence()}`,
            '',
            '## What to improve',
            '',
            `- ${faker.lorem.sentence()}`,
            '',
            '## Actions',
            '',
            `- [x] ${faker.hacker.verb()} the ${faker.hacker.noun()}`,
            `- [ ] ${faker.hacker.verb()} the ${faker.hacker.noun()}`,
            '',
          ].join('\n'),
        },
      ],
    },
  ];
  for (const plan of plans) {
    const doc = await author.api.docs.createWorkspacesDocs(work.space.id, {
      name: plan.name,
      group_id: work.group.id,
      sprint_id: plan.sprint.id,
    });
    for (const page of plan.pages) {
      await author.api.docs.createDocsPages(doc.id, page);
    }
  }
}

export async function seedDocs(people: People, works: readonly WorkSeed[]): Promise<void> {
  const first = works[0];
  if (first === undefined) {
    return;
  }
  step(`${first.space.name}: docs, pages, revisions, page files`);
  const local = works.filter((work) => work.space.id === first.space.id);
  const author = first.space.lead;
  const plans = [
    {
      name: 'Engineering handbook',
      groupId: first.group.id,
      pages: ['Onboarding', 'Architecture', 'Release process', 'On-call'],
    },
    { name: 'Team wiki', groupId: null, pages: ['Meeting notes', 'Roadmap', 'Customer feedback'] },
  ];
  for (const plan of plans) {
    const doc = await author.api.docs.createWorkspacesDocs(first.space.id, { name: plan.name, group_id: plan.groupId });
    const created: PageResponse[] = [];
    for (const title of plan.pages) {
      const work = pick(local);
      const page = await author.api.docs.createDocsPages(doc.id, {
        title,
        body: pageBody(work, pick(work.group.members), created.slice(-1)),
      });
      created.push(page);
      for (const child of ['Overview', 'Decisions'].slice(0, faker.number.int({ min: 0, max: 2 }))) {
        await author.api.docs.createDocsPages(doc.id, {
          title: `${title}: ${child}`,
          parent_page_id: page.id,
          body: faker.lorem.paragraphs(2),
        });
      }
    }
    const structured = created[0];
    if (structured !== undefined) {
      const blocks = await author.api.docs.getPagesBlocks(structured.id);
      await author.api.docs.replace(structured.id, {
        version: blocks.version,
        blocks: [...blocks.blocks, ...statusBlocks()],
      });
    }
    for (const page of some(created.slice(1), 1, 2)) {
      const file = await author.api.docs.upload(
        page.id,
        new TextEncoder().encode(faker.lorem.paragraphs(3)),
        'text/plain',
        {
          filename: 'meeting-notes.txt',
        },
      );
      const editor = author;
      await editor.api.docs.edit(page.id, {
        version: page.version,
        body: `${page.body}\n### Attachments\n\n- [meeting-notes.txt](attachment:${file.id})\n`,
      });
    }
  }
  step(`${first.space.name}: sprint docs`);
  for (const work of local) {
    await seedSprintDocs(work);
  }
}
