import { faker, moment, type People, pick, some, step } from './context.ts';
import type { Session } from './session.ts';
import type { WorkSeed } from './work.ts';

const PIXEL = Uint8Array.from(
  atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgYPj/HwADBwIAMCbHYQAAAABJRU5ErkJggg=='),
  (character) => character.charCodeAt(0),
);

const text = (value: string): Uint8Array<ArrayBuffer> => new TextEncoder().encode(value);

function commentBody(people: readonly Session[]): string {
  const mentioned = pick(people);
  return `${faker.lorem.sentences({ min: 1, max: 3 })}\n\n<@${mentioned.userId}> ${pick(['can you take a look?', 'FYI', 'thoughts?', 'this unblocks you'])}`;
}

export async function seedCollaboration(people: People, work: WorkSeed, startTimer: boolean): Promise<void> {
  step(`${work.group.key}: comments, mentions, files, time, timers, recurrence`);
  const members = work.group.members;
  const writers = members.filter((member) => work.space.members.at(-1) !== member);
  const manager = work.space.lead;
  for (const task of some(work.tasks, 8, 12)) {
    for (let index = 0; index < faker.number.int({ min: 1, max: 4 }); index += 1) {
      const author = pick(writers);
      const comment = await author.api.comments.create(task.id, { body: commentBody(members) });
      if (faker.datatype.boolean({ probability: 0.2 })) {
        await author.api.attachments.uploadToComment(comment.id, PIXEL, 'image/png', { filename: 'screenshot.png' });
      }
    }
  }
  for (const task of some(work.tasks, 3, 5)) {
    await manager.api.attachments.uploadToTask(
      task.id,
      text(`# ${task.title}\n\n${faker.lorem.paragraphs(2)}\n`),
      'text/markdown',
      {
        filename: faker.system.commonFileName('md'),
      },
    );
  }
  for (const task of some(work.tasks, 5, 8)) {
    await manager.api.time.setEstimate(task.id, { minutes: pick([60, 120, 240, 480, 960]) });
  }
  for (const member of writers) {
    const assigned = work.tasks.filter((task) => work.assignments.get(task.id)?.includes(member) === true);
    for (const task of some(assigned, 1, 4)) {
      for (let entry = 0; entry < faker.number.int({ min: 1, max: 3 }); entry += 1) {
        await member.api.time.createManual(task.id, {
          started_at: moment(-faker.number.int({ min: 1, max: 20 }), faker.number.int({ min: 8, max: 16 })),
          duration_seconds: faker.number.int({ min: 2, max: 16 }) * 15 * 60,
          note: faker.hacker.ingverb(),
        });
      }
    }
  }
  const [timerTask, timerOwners] = [...work.assignments.entries()].find(([, owners]) => owners.length > 0) ?? [];
  if (startTimer && timerTask !== undefined && timerOwners !== undefined) {
    await pick(timerOwners).api.time.start(timerTask, { note: 'Pairing session' });
  }
  const [weekly, monthly] = work.tasks.filter((task) => task.kind === 'task').slice(-3);
  if (weekly !== undefined) {
    await manager.api.recurrence.set(weekly.id, {
      mode: 'on_schedule',
      unit: 'week',
      every: 1,
      weekdays: [1],
      copy_subtasks: true,
    });
  }
  if (monthly !== undefined) {
    await manager.api.recurrence.set(monthly.id, { mode: 'on_complete', unit: 'month', every: 1, month_day: 1 });
  }
}
