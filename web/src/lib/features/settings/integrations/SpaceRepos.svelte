<script lang="ts">
	import FolderGitIcon from '@lucide/svelte/icons/folder-git';
	import type { SpaceRepoResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { SvelteMap } from 'svelte/reactivity';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import SettingsCard from '../SettingsCard.svelte';
	import { parseRepo } from '../integrations';

	type Props = {
		spaces: readonly { id: string; name: string }[];
		repos: readonly SpaceRepoResponse[];
		fallback: string | null;
		onSaved: () => Promise<void>;
	};
	let { spaces, repos, fallback, onSaved }: Props = $props();

	const api = getAppProvider().api;
	const drafts = new SvelteMap<string, string>();
	let busy = $state<string | null>(null);

	const current = (id: string) => {
		const repo = repos.find((item) => item.workspace_id === id);

		return repo === undefined ? '' : `${repo.repo_owner}/${repo.repo_name}`;
	};
	const draft = (id: string) => drafts.get(id) ?? current(id);

	async function save(id: string, name: string): Promise<void> {
		const value = draft(id).trim();
		const parsed = parseRepo(value);

		if (value !== '' && parsed === null) {
			toast.error('Use owner/repository, e.g. acme/web.');

			return;
		}
		busy = id;
		try {
			if (parsed === null) await api.settings.clearSpaceRepo(id);
			else
				await api.settings.setSpaceRepo(id, { repo_owner: parsed.owner, repo_name: parsed.repo });
			await onSaved();
			drafts.delete(id);
			toast.success(
				parsed === null
					? `${name} uses the default repository`
					: `${name} → ${parsed.owner}/${parsed.repo}`
			);
		} catch (error) {
			toast.error(describeApiError(error, 'Could not save the repository.'));
		} finally {
			busy = null;
		}
	}
</script>

<SettingsCard
	title="Repository per space"
	description="Spaces that live in their own repository. Branches created from their tasks go there."
>
	{#if spaces.length === 0}
		<p class="text-[13px] text-ink3">No spaces yet.</p>
	{:else}
		<ul class="flex flex-col divide-y divide-line2">
			{#each spaces as space (space.id)}
				{@const changed = draft(space.id).trim() !== current(space.id)}
				<li class="flex flex-col gap-2 py-3 first:pt-0 last:pb-0 sm:flex-row sm:items-center">
					<span class="flex min-w-0 items-center gap-2 text-[13px] font-medium text-ink sm:w-48">
						<FolderGitIcon class="size-4 shrink-0 text-ink3" />
						<span class="truncate">{space.name}</span>
					</span>
					<Input
						value={draft(space.id)}
						oninput={(event: Event & { currentTarget: HTMLInputElement }) =>
							drafts.set(space.id, event.currentTarget.value)}
						placeholder={fallback === null ? 'owner/repository' : `Default: ${fallback}`}
						aria-label="Repository for {space.name}"
						class="h-8 flex-1 font-mono text-[12.5px]"
					/>
					<Button
						size="sm"
						variant={changed ? 'default' : 'ghost'}
						disabled={!changed || busy !== null}
						onclick={() => save(space.id, space.name)}
					>
						Save
					</Button>
				</li>
			{/each}
		</ul>
	{/if}
</SettingsCard>
