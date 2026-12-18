import { type Faker, faker } from '@faker-js/faker';

import type { Session } from './session.ts';

export const SEED_WORKSPACE = 'Acme Product';
export const REFERENCE = new Date();

faker.seed(20261128);
faker.setDefaultRefDate(REFERENCE);

export { faker, type Faker };

export interface People {
  readonly admin: Session;
  readonly managers: readonly Session[];
  readonly owner: Session;
  readonly developers: readonly Session[];
  readonly everyone: readonly Session[];
}

export function day(offset: number): string {
  const date = new Date(REFERENCE);
  date.setUTCDate(date.getUTCDate() + offset);
  return date.toISOString().slice(0, 10);
}

export function moment(offsetDays: number, hour = 9): string {
  const date = new Date(`${day(offsetDays)}T00:00:00Z`);
  date.setUTCHours(hour);
  return date.toISOString();
}

export function pick<T>(items: readonly T[]): T {
  return faker.helpers.arrayElement(items);
}

export function some<T>(items: readonly T[], min: number, max: number): T[] {
  return faker.helpers.arrayElements(items, { min: Math.min(min, items.length), max: Math.min(max, items.length) });
}

export function required<T>(value: T | undefined, what: string): T {
  if (value === undefined) {
    throw new Error(`seed: ${what} is missing`);
  }
  return value;
}

export function step(title: string): void {
  console.log(`• ${title}`);
}
