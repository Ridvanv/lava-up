import { type People, step } from './context.ts';
import type { Session } from './session.ts';
import type { SpaceSeed } from './structure.ts';

interface TeamPlan {
  readonly name: string;
  readonly color: string;
  readonly description: string;
  readonly members: readonly Session[];
}

/**
 * Teams (Frontend, Backend, Product, Leadership) and a team on the first list of each space, so
 * Manage people shows people who are in through a team next to people added one by one.
 */
export async function seedTeams(people: People, spaces: readonly SpaceSeed[]): Promise<void> {
  const { admin, managers, owner, developers } = people;
  step('Teams: Frontend, Backend, Product and Leadership, linked to lists');
  const half = Math.ceil(developers.length / 2);
  const plans: TeamPlan[] = [
    {
      name: 'Frontend',
      color: '#7b68ee',
      description: 'Web and desktop app: components, design system and accessibility.',
      members: developers.slice(0, half),
    },
    {
      name: 'Backend',
      color: '#1090e0',
      description: 'API, database, jobs and integrations.',
      members: developers.slice(half),
    },
    {
      name: 'Product',
      color: '#ee5e99',
      description: 'Roadmap, discovery and sprint goals.',
      members: [owner, ...managers.slice(0, 1)],
    },
    {
      name: 'Leadership',
      color: '#e8a500',
      description: 'Planning, capacity and priorities across all spaces.',
      members: [admin, ...managers],
    },
  ];
  const teams = [];
  for (const plan of plans) {
    teams.push(
      await admin.api.teams.create({
        name: plan.name,
        color: plan.color,
        description: plan.description,
        member_ids: [...new Set(plan.members.map((member) => member.userId))],
      }),
    );
  }
  // A team per space's first list, and Leadership on every space's first list.
  for (const [index, space] of spaces.entries()) {
    const list = space.groups[0];
    if (list === undefined) {
      continue;
    }
    const team = teams[index % 2];
    if (team !== undefined) {
      await admin.api.groups.addTeam(list.id, team.id);
    }
    const leadership = teams[3];
    if (leadership !== undefined) {
      await admin.api.groups.addTeam(list.id, leadership.id);
    }
  }
}
