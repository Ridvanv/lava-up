<script lang="ts">
	import ListChecksIcon from '@lucide/svelte/icons/list-checks';
	import type { ChecklistResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { saveThenRefresh } from '../save-then-refresh';
	import ChecklistBlock from './ChecklistBlock.svelte';

	// The task's checklists, in order, and "Create checklist" (ClickUp).
	type Props = { taskId: string; checklists: readonly ChecklistResponse[]; canEdit: boolean };
	let { taskId, checklists, canEdit }: Props = $props();

	const app = getAppProvider();
	let creating = $state(false);
	let name = $state('');

	async function create(): Promise<void> {
		const next = name.trim() === '' ? 'Checklist' : name.trim();
		const saved = await saveThenRefresh(
			() => app.api.checklists.createTasksChecklists(taskId, { name: next }),
			'Could not create the checklist.'
		);

		if (saved) {
			creating = false;
			name = '';
		}
	}
</script>

<section aria-label="Checklists" class="grid gap-2">
	<div class="flex items-center justify-between">
		<h2 class="text-[14px] font-semibold text-ink">Checklists</h2>
		{#if canEdit && !creating}
			<Button variant="ghost" size="sm" onclick={() => (creating = true)}>
				<ListChecksIcon /> Create checklist
			</Button>
		{/if}
	</div>
	{#each checklists as checklist (checklist.id)}
		<ChecklistBlock {checklist} {canEdit} />
	{/each}
	{#if creating}
		<form
			class="flex items-center gap-2"
			onsubmit={(event) => {
				event.preventDefault();
				void create();
			}}
		>
			<Input
				bind:value={name}
				autofocus
				maxlength={200}
				placeholder="Checklist name"
				aria-label="Checklist name"
				class="h-8 flex-1 text-[13px]"
				onkeydown={(event: KeyboardEvent) => {
					if (event.key === 'Escape') creating = false;
				}}
			/>
			<Button variant="ghost" size="sm" onclick={() => (creating = false)}>Cancel</Button>
			<Button size="sm" type="submit">Create</Button>
		</form>
	{:else if checklists.length === 0}
		<p class="text-[12.5px] text-ink3">No checklists yet.</p>
	{/if}
</section>
