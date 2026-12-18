<script lang="ts">
	import PlusIcon from '@lucide/svelte/icons/plus';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import type { TagResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { ColorPicker, PRESET_COLORS } from '#lib/components/custom/color-picker/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { nameProblem } from '#lib/features/list-settings/list-settings.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import SettingsCard from '../SettingsCard.svelte';

	const MAX_TAG = 30;

	type Props = { spaceId: string; tags: readonly TagResponse[]; onChanged: () => Promise<void> };
	let { spaceId, tags, onChanged }: Props = $props();

	const api = getAppProvider().api;

	let draft = $state('');
	let busy = $state(false);
	let confirming = $state<string | null>(null);

	const names = $derived(tags.map((tag) => tag.name));
	const sorted = $derived([...tags].sort((left, right) => left.name.localeCompare(right.name)));

	async function run(work: () => Promise<unknown>, failure: string): Promise<boolean> {
		busy = true;
		try {
			await work();
			await onChanged();

			return true;
		} catch (error) {
			toast.error(describeApiError(error, failure));

			return false;
		} finally {
			busy = false;
		}
	}

	async function add(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (nameProblem(draft, names, MAX_TAG) !== null) return;
		const color = PRESET_COLORS[tags.length % PRESET_COLORS.length] ?? null;

		if (await run(() => api.tags.create(spaceId, { name: draft.trim(), color }), 'Could not add.'))
			draft = '';
	}

	function rename(tag: TagResponse, value: string): void {
		const name = value.trim();
		const problem = nameProblem(
			name,
			names.filter((other) => other !== tag.name),
			MAX_TAG
		);

		if (name === tag.name) return;
		if (problem !== null) {
			toast.error(problem);

			return;
		}
		void run(() => api.tags.update(tag.id, { name }), 'Could not rename.');
	}
</script>

<SettingsCard
	title="Tags"
	description="Labels people put on tasks in this space. Deleting a tag removes it from every task."
>
	<ul class="grid gap-1.5 sm:grid-cols-2">
		{#each sorted as tag (tag.id)}
			<li class="group/tag flex items-center gap-2 rounded-lg border border-line px-2 py-1">
				<ColorPicker
					value={tag.color}
					disabled={busy}
					label={`Colour of ${tag.name}`}
					onChange={(color: string) =>
						void run(() => api.tags.update(tag.id, { color }), 'Could not change the colour.')}
				/>
				<Input
					value={tag.name}
					aria-label="Tag name"
					maxlength={MAX_TAG}
					class="h-7 flex-1 border-transparent bg-transparent px-1.5 text-[13px] hover:border-line dark:bg-transparent"
					onchange={(event: Event & { currentTarget: HTMLInputElement }) =>
						rename(tag, event.currentTarget.value)}
					onkeydown={(event: KeyboardEvent & { currentTarget: HTMLInputElement }) => {
						if (event.key === 'Enter') event.currentTarget.blur();
					}}
				/>
				{#if confirming === tag.id}
					<Button
						variant="destructive"
						size="xs"
						disabled={busy}
						onclick={() => void run(() => api.tags.delete(tag.id), 'Could not delete.')}
					>
						Delete
					</Button>
					<Button variant="ghost" size="xs" onclick={() => (confirming = null)}>Keep</Button>
				{:else}
					<Button
						variant="ghost"
						size="icon-xs"
						class="opacity-0 group-hover/tag:opacity-100 focus-visible:opacity-100"
						aria-label={`Delete ${tag.name}`}
						onclick={() => (confirming = tag.id)}
					>
						<Trash2Icon />
					</Button>
				{/if}
			</li>
		{:else}
			<li class="text-[13px] text-ink3">No tags yet.</li>
		{/each}
	</ul>
	<form class="mt-3 flex items-center gap-2" onsubmit={add}>
		<Input
			placeholder="New tag"
			maxlength={MAX_TAG}
			class="h-8 max-w-[260px] text-[13px]"
			bind:value={draft}
		/>
		<Button type="submit" size="sm" disabled={busy || nameProblem(draft, names, MAX_TAG) !== null}>
			<PlusIcon /> Add tag
		</Button>
	</form>
</SettingsCard>
