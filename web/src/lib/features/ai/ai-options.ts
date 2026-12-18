import type { AiProvider, StatusResponse } from '@lavaup/sdk/rest';
import type { ListNode, SpaceNode } from '#lib/features/sprints/space-tree.js';

export type ProviderInfo = {
	readonly id: AiProvider;
	readonly name: string;
	readonly company: string;
	readonly keyPlaceholder: string;
	readonly keyUrl: string;
};

/** The providers an admin can pick; there is no default model, the admin chooses one. */
export const PROVIDERS: readonly ProviderInfo[] = [
	{
		id: 'anthropic',
		name: 'Claude',
		company: 'Anthropic',
		keyPlaceholder: 'sk-ant-…',
		keyUrl: 'https://console.anthropic.com/settings/keys'
	},
	{
		id: 'openai',
		name: 'ChatGPT',
		company: 'OpenAI',
		keyPlaceholder: 'sk-…',
		keyUrl: 'https://platform.openai.com/api-keys'
	},
	{
		id: 'groq',
		name: 'Groq',
		company: 'Groq',
		keyPlaceholder: 'gsk_…',
		keyUrl: 'https://console.groq.com/keys'
	}
];

export function providerInfo(id: AiProvider | null | undefined): ProviderInfo | null {
	return PROVIDERS.find((provider) => provider.id === id) ?? null;
}

/** Models matching the search, best matches (prefix) first; at most `limit`. */
export function filterModels(models: readonly string[], query: string, limit = 50): string[] {
	const needle = query.trim().toLowerCase();

	if (needle === '') return models.slice(0, limit);
	const hits = models.filter((model) => model.toLowerCase().includes(needle));
	const starts = hits.filter((model) => model.toLowerCase().startsWith(needle));
	const rest = hits.filter((model) => !model.toLowerCase().startsWith(needle));

	return [...starts, ...rest].slice(0, limit);
}

/** The folders ("projects") of a space, plus lists outside any folder as `null`. */
export type ProjectOption = { readonly id: string | null; readonly name: string };

export function projectsOf(space: SpaceNode | null): ProjectOption[] {
	if (space === null) return [];
	const folders = space.folders.map((folder) => ({ id: folder.id, name: folder.name }));

	return space.lists.length > 0 ? [...folders, { id: null, name: 'No folder' }] : folders;
}

export function listsOf(space: SpaceNode | null, projectId: string | null): readonly ListNode[] {
	if (space === null) return [];
	if (projectId === null) return space.lists;

	return space.folders.find((folder) => folder.id === projectId)?.lists ?? [];
}

/** Statuses picked by default: done, and those that ask for a work note (like Acceptance). */
export function defaultStatusIds(statuses: readonly StatusResponse[]): string[] {
	return statuses
		.filter((status) => status.category === 'completed' || status.requires_note)
		.map((status) => status.id);
}

/** "Sprint 4 + Sprint 5", "Backlog" or "Sprint 4 + backlog". */
export function scopeLabel(sprintNames: readonly string[], backlog: boolean): string {
	const parts = [...sprintNames];

	if (backlog) parts.push(parts.length === 0 ? 'Backlog' : 'backlog');

	return parts.join(' + ');
}

/** "12 s", "1:05". */
export function elapsed(seconds: number): string {
	if (seconds < 60) return `${String(seconds)} s`;

	return `${String(Math.floor(seconds / 60))}:${String(seconds % 60).padStart(2, '0')}`;
}
