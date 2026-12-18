import type { StatusResponse, TagResponse, WorkspaceRole } from '../src/rest/index.ts';
import { faker, type People, required, SEED_WORKSPACE, some, step } from './context.ts';
import type { Session } from './session.ts';

export interface Statuses {
  readonly todo: StatusResponse;
  readonly doing: StatusResponse;
  readonly review: StatusResponse;
  readonly blocked: StatusResponse;
  /** Asks the developer what they did (a work note) when a task moves here. */
  readonly acceptance: StatusResponse;
  readonly done: StatusResponse;
  readonly cancelled: StatusResponse;
}

export interface GroupSeed {
  readonly id: string;
  readonly key: string;
  readonly name: string;
  readonly members: readonly Session[];
  readonly statuses: Statuses;
}

export interface SpaceSeed {
  readonly id: string;
  readonly name: string;
  readonly groups: readonly GroupSeed[];
  readonly tags: readonly TagResponse[];
  readonly members: readonly Session[];
  readonly lead: Session;
}

interface GroupPlan {
  readonly key: string;
  readonly name: string;
  readonly folder: string | null;
}

interface SpacePlan {
  readonly name: string;
  readonly timeZone: string;
  readonly folders: readonly string[];
  readonly groups: readonly GroupPlan[];
  readonly tags: readonly string[];
}

const PLANS: readonly SpacePlan[] = [
  {
    name: SEED_WORKSPACE,
    timeZone: 'Europe/Amsterdam',
    folders: ['Engineering', 'Go to market'],
    groups: [
      { key: 'WEB', name: 'Web app', folder: 'Engineering' },
      { key: 'API', name: 'Platform API', folder: 'Engineering' },
      { key: 'MOB', name: 'Mobile', folder: 'Engineering' },
      { key: 'MKT', name: 'Launch marketing', folder: 'Go to market' },
    ],
    tags: ['frontend', 'backend', 'customer', 'tech-debt', 'security'],
  },
  {
    name: 'Internal Operations',
    timeZone: 'Europe/London',
    folders: ['People'],
    groups: [
      { key: 'OPS', name: 'IT operations', folder: null },
      { key: 'HR', name: 'Hiring', folder: 'People' },
    ],
    tags: ['laptop', 'onboarding', 'vendor'],
  },
];

async function groupStatuses(admin: Session, groupId: string): Promise<Statuses> {
  // A new list starts with its space's statuses, so only add the ones it lacks.
  const extra = [
    { name: 'Blocked', category: 'active', color: '#EF4444' },
    { name: 'Acceptance', category: 'active', color: '#14B8A6', requires_note: true },
    { name: 'Cancelled', category: 'cancelled', color: '#9CA3AF' },
  ] as const;
  const existing = new Set((await admin.api.statuses.list(groupId)).items.map((status) => status.name));
  for (const status of extra) {
    if (!existing.has(status.name)) await admin.api.statuses.create(groupId, status);
  }
  const all = (await admin.api.statuses.list(groupId)).items;
  const named = (name: string) => required(all.find((status) => status.name === name), `status ${name}`);
  return {
    todo: named('To Do'),
    doing: named('In Progress'),
    review: named('In Review'),
    blocked: named('Blocked'),
    acceptance: named('Acceptance'),
    done: named('Done'),
    cancelled: named('Cancelled'),
  };
}

async function seedSpace(people: People, plan: SpacePlan, members: readonly Session[]): Promise<SpaceSeed> {
  const { admin } = people;
  const workspace = await admin.api.workspaces.createWorkspaces({
    name: plan.name,
    description: faker.company.catchPhrase(),
  });
  await admin.api.workspaces.setWorkspacesTimeZone(workspace.id, { time_zone: plan.timeZone });
  await admin.api.workspaces.setWorkspacesPointScale(workspace.id, { values: [1, 2, 3, 5, 8, 13] });
  await admin.api.workspaces.putFeatures(workspace.id, {
    features: (['docs', 'dashboards', 'automations', 'reporting', 'sharing', 'coediting'] as const).map((feature) => ({
      feature,
      enabled: true,
    })),
  });
  for (const [index, member] of members.entries()) {
    await admin.api.workspaces.add(workspace.id, member.userId);
    const planner = people.managers.includes(member) || member === people.owner;
    const role: WorkspaceRole = planner ? 'manage' : index === members.length - 1 ? 'view' : 'edit';
    await admin.api.workspaces.putRole(workspace.id, member.userId, { workspace_role: role });
  }
  const folders = new Map<string, string>();
  for (const [position, name] of plan.folders.entries()) {
    folders.set(name, (await admin.api.workspaces.createWorkspacesFolders(workspace.id, { name, position })).id);
  }
  const tags: TagResponse[] = [];
  for (const name of plan.tags) {
    tags.push(
      await admin.api.tags.create(workspace.id, { name, color: faker.color.rgb({ format: 'hex' }).toUpperCase() }),
    );
  }
  for (const tag of tags.slice(0, 2)) {
    await admin.api.tags.addWorkspacesAppliedTags(workspace.id, tag.id);
  }
  const groups: GroupSeed[] = [];
  for (const groupPlan of plan.groups) {
    const folderId = groupPlan.folder === null ? null : (folders.get(groupPlan.folder) ?? null);
    const group = await admin.api.groups.create(workspace.id, {
      key: groupPlan.key,
      name: groupPlan.name,
      description: faker.company.buzzPhrase(),
      folder_id: folderId,
    });
    const lead = required(members[0], 'workspace lead');
    const groupMembers = [lead, ...some(members.slice(1), 2, 5)];
    for (const member of groupMembers) {
      await admin.api.groups.add(group.id, member.userId);
    }
    for (const tag of some(tags, 1, 2)) {
      await admin.api.tags.addGroupsTags(group.id, tag.id);
    }
    groups.push({
      id: group.id,
      key: group.key,
      name: group.name,
      members: groupMembers,
      statuses: await groupStatuses(admin, group.id),
    });
  }
  return { id: workspace.id, name: workspace.name, groups, tags, members, lead: required(members[0], 'workspace lead') };
}

export async function seedStructure(people: People): Promise<SpaceSeed[]> {
  step('workspaces, folders, members, groups, statuses, tags');
  const existing = await people.admin.api.workspaces.listWorkspaces({ limit: 100 });
  if (existing.items.some((workspace) => workspace.name === SEED_WORKSPACE)) {
    throw new Error(
      `"${SEED_WORKSPACE}" already exists: this database is already seeded (reset with \`docker compose down -v\`)`,
    );
  }
  const [product, operations] = PLANS;
  const everyoneButAdmin = people.everyone.filter((session) => session !== people.admin);
  return [
    await seedSpace(people, required(product, 'product plan'), everyoneButAdmin),
    await seedSpace(people, required(operations, 'operations plan'), [
      required(people.managers[1], 'manager'),
      people.owner,
      ...people.developers.slice(2),
    ]),
  ];
}
