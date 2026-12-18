import { getContext, setContext } from 'svelte';
import type { WorkspaceProfileResponse } from '@lavaup/sdk/rest';

const KEY = Symbol('workspaceProfile');

/** The workspace's name and colour, shared by the switcher and the settings page. */
export class WorkspaceProfile {
	name = $state('Lava Up Workspace');
	color = $state('#7655f6');

	constructor(initial: WorkspaceProfileResponse | null) {
		this.set(initial);
	}

	set(profile: WorkspaceProfileResponse | null): void {
		if (profile === null) return;
		this.name = profile.name;
		this.color = profile.color;
	}
}

export function setWorkspaceProfile(profile: WorkspaceProfile): WorkspaceProfile {
	return setContext(KEY, profile);
}

export function getWorkspaceProfile(): WorkspaceProfile {
	const profile = getContext<WorkspaceProfile | undefined>(KEY);

	if (profile === undefined) throw new Error('WorkspaceProfile not found: set it in the layout.');

	return profile;
}
