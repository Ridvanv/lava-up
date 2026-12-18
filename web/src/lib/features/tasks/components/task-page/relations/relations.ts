import type { LinkRelation } from '@lavaup/sdk/rest';

/** ClickUp's names for the three relationships: as a heading, and as the choice when adding one. */
export const RELATIONS: readonly { value: LinkRelation; heading: string; pick: string }[] = [
	{ value: 'blocked_by', heading: 'Waiting on', pick: 'Waiting on' },
	{ value: 'blocks', heading: 'Blocking', pick: 'Blocking' },
	{ value: 'relates_to', heading: 'Linked', pick: 'Linked' }
];
