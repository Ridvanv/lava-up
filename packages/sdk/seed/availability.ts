import { day, type People, required, step } from './context.ts';

const MONDAY_TO_THURSDAY = 0b01111;
const MONDAY_TO_FRIDAY = 0b11111;

/** Planner: working days, hours and time off, so the workload grid shows real gaps. */
export async function seedAvailability(people: People): Promise<void> {
  step('planner: working days, capacity and time off');
  const { admin, developers, managers } = people;
  const dev = (index: number) => required(developers[index], `developer ${String(index + 1)}`);
  const [dev1, dev2, dev3, dev4] = [dev(0), dev(1), dev(2), dev(3)];
  const manager = required(managers[0], 'project manager');

  await admin.api.planner.setCapacity(dev3.userId, { weekly_capacity_minutes: 32 * 60, work_days: MONDAY_TO_THURSDAY });
  await admin.api.planner.setCapacity(dev4.userId, { weekly_capacity_minutes: 36 * 60, work_days: MONDAY_TO_FRIDAY });

  await admin.api.planner.createTimeOff({ user_id: dev1.userId, start_date: day(3), end_date: day(7), kind: 'vacation', note: 'Skiing in Austria' });
  await admin.api.planner.createTimeOff({ user_id: dev2.userId, start_date: day(1), end_date: day(1), kind: 'sick', note: null });
  await admin.api.planner.createTimeOff({ user_id: manager.userId, start_date: day(10), end_date: day(11), kind: 'other', note: 'Conference' });
  await dev4.api.planner.createTimeOff({ start_date: day(14), end_date: day(14), kind: 'holiday', note: 'Public holiday' });
}
