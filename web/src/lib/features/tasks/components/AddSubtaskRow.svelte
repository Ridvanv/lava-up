<script lang="ts">
	import CornerDownRightIcon from '@lucide/svelte/icons/corner-down-right';
	import XIcon from '@lucide/svelte/icons/x';
	import { toast } from 'svelte-sonner';
	import type { TaskResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getTaskActions } from '../task-actions.svelte';

	// The inline "new subtask" row under a task's subtasks (opened by the row's +). Enter saves and keeps
	// the row open for the next one; Esc, or leaving it empty, closes it.
	type Props = { parent: TaskResponse; depth: number };
	let { parent, depth }: Props = $props();

	const actions = getTaskActions();
	let title = $state('');
	let saving = $state(false);
	let input = $state<HTMLInputElement | null>(null);

	$effect(() => input?.focus());

	const close = () => (actions.addingSubtaskTo = null);

	async function save(): Promise<void> {
		const value = title.trim();

		if (value === '' || saving) return;
		saving = true;
		try {
			await actions.createSubtask(parent, value);
			title = '';
			input?.focus();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not add the subtask.'));
		} finally {
			saving = false;
		}
	}
</script>

<form
	class="flex h-[42px] items-center gap-2 border-t border-line2 pr-2"
	style={`padding-left: ${String(44 + 26 + depth * 22)}px`}
	onsubmit={(event) => {
		event.preventDefault();
		void save();
	}}
>
	<CornerDownRightIcon class="size-3.5 shrink-0 text-ink3" aria-hidden="true" />
	<input
		bind:this={input}
		bind:value={title}
		maxlength={500}
		aria-label={`New subtask of ${parent.key}`}
		placeholder="Subtask name — Enter to save, Esc to close"
		class="h-8 min-w-0 flex-1 bg-transparent text-[13px] text-ink outline-none placeholder:text-ink3"
		onkeydown={(event) => {
			if (event.key === 'Escape') close();
		}}
		onblur={() => {
			if (title.trim() === '' && !saving) close();
		}}
	/>
	<Button type="submit" size="sm" disabled={saving || title.trim() === ''}>Save</Button>
	<Button variant="ghost" size="icon-sm" aria-label="Close" onclick={close}><XIcon /></Button>
</form>
