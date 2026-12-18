<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import { Command as CommandPrimitive } from 'bits-ui';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import * as Command from '#lib/components/ui/command/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getTaskActions } from '../task-actions.svelte';

	// The tag picker's body ("Search or create tag…", workspace tags, ✓ on applied ones), shared by the row's
	// tag button and the task page. Rendered inside a Popover.Content, so it mounts when the picker opens.
	let { task }: { task: TaskResponse } = $props();

	const actions = getTaskActions();
	let query = $state('');

	const all = $derived(actions.tags[task.workspace_id] ?? []);
	const shown = $derived(
		all.filter((tag) => tag.name.toLowerCase().includes(query.trim().toLowerCase()))
	);
	const exact = $derived(all.some((tag) => tag.name.toLowerCase() === query.trim().toLowerCase()));
	const applied = (id: string) => task.tags.some((tag) => tag.id === id);
	const tint = (color: string) =>
		`color: ${color}; background: color-mix(in oklch, ${color} 18%, transparent)`;

	$effect(() => {
		actions
			.loadTags(task.workspace_id)
			.catch((error: unknown) => toast.error(describeApiError(error, 'Could not load tags.')));
	});

	const run = (work: Promise<void>, failure: string) =>
		work.catch((error: unknown) => toast.error(describeApiError(error, failure)));
</script>

<Command.Root shouldFilter={false} class="bg-transparent">
	<div class="p-1.5">
		<CommandPrimitive.Input
			bind:value={query}
			placeholder="Search or create tag…"
			class="h-8 w-full rounded-md border border-lava bg-app px-2.5 text-[13px] text-ink shadow-[0_0_0_3px_rgba(118,85,246,.2)] outline-none placeholder:text-ink3"
		/>
	</div>
	<Command.List class="max-h-64 px-1.5 pb-1.5">
		{#each shown as tag (tag.id)}
			<Command.Item
				value={tag.id}
				class="h-8 rounded-md px-2"
				onSelect={() => void run(actions.toggleTag(task, tag), 'Could not change the tags.')}
			>
				<span class="rounded px-1.5 py-px text-[12px]" style={tint(tag.color)}>{tag.name}</span>
				{#if applied(tag.id)}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
			</Command.Item>
		{/each}
		{#if query.trim() !== '' && !exact}
			<Command.Item
				value="create"
				class="h-8 rounded-md px-2 text-[13px]"
				onSelect={() =>
					void run(actions.createTag(task, query), 'Could not create the tag.').then(
						() => (query = '')
					)}
			>
				<PlusIcon class="size-3.5" /> Create tag “{query.trim()}”
			</Command.Item>
		{:else if shown.length === 0}
			<p class="px-2 py-3 text-[12px] text-ink3">No tags yet. Type a name to create one.</p>
		{/if}
	</Command.List>
</Command.Root>
