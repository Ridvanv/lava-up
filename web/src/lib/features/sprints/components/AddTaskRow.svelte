<script lang="ts">
	import XIcon from '@lucide/svelte/icons/x';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { describeApiError } from '../describe-error';

	type Props = {
		onCreate: (title: string) => Promise<unknown>;
		onClose: () => void;
		saving: boolean;
	};
	let { onCreate, onClose, saving }: Props = $props();

	let title = $state('');
	let input = $state<HTMLInputElement | null>(null);

	$effect(() => input?.focus());

	async function save(): Promise<void> {
		const value = title.trim();

		if (value === '' || saving) return;
		try {
			await onCreate(value);
			title = ''; // keep the row open for the next task
			input?.focus();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not create the task.'));
		}
	}
</script>

<form
	class="flex h-[42px] items-center gap-2 border-t border-line2 pr-2 pl-9"
	onsubmit={(event) => {
		event.preventDefault();
		void save();
	}}
>
	<label class="sr-only" for="new-task-title">Task name</label>
	<input
		id="new-task-title"
		bind:this={input}
		bind:value={title}
		maxlength={500}
		placeholder="Task name — press Enter to save, Esc to close"
		class="h-8 min-w-0 flex-1 bg-transparent text-[13px] text-ink outline-none placeholder:text-ink3"
		onkeydown={(event) => {
			if (event.key === 'Escape') onClose();
		}}
	/>
	<Button type="submit" size="sm" disabled={saving || title.trim() === ''}>Save</Button>
	<Button variant="ghost" size="icon-sm" aria-label="Close" onclick={onClose}><XIcon /></Button>
</form>
