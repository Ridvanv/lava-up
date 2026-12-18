import { getContext, setContext } from 'svelte';
import type { TaskResponse } from '@lavaup/sdk/rest';

export type ProfilePerson = { readonly user_id: string; readonly display_name: string };

/** Work the page on screen can show for a person in the aside (e.g. the open sprint's tasks). */
export type ProfileTaskSource = {
	/** Section title, e.g. "In API Sprint 2". */
	readonly label: string;
	readonly tasks: () => readonly TaskResponse[];
	/** Narrows the page to this person's tasks, if the page can. */
	readonly filter?: {
		readonly active: (userId: string) => boolean;
		readonly toggle: (userId: string) => void;
	};
};

/** The person profile aside (ClickUp's profile panel): one per app shell, opened from any avatar. */
export class ProfileAside {
	person = $state<ProfilePerson | null>(null);
	open = $state(false);
	source = $state<ProfileTaskSource | null>(null);

	show(person: ProfilePerson): void {
		this.person = { user_id: person.user_id, display_name: person.display_name };
		this.open = true;
	}
}

const KEY = Symbol('profileAside');

export function setProfileAside(aside: ProfileAside): ProfileAside {
	return setContext(KEY, aside);
}

/** `null` outside the app shell (e.g. public share pages): avatars there stay plain. */
export function getProfileAside(): ProfileAside | null {
	return getContext<ProfileAside | undefined>(KEY) ?? null;
}
