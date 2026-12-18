<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { cn } from '#lib/utils.js';

	// Click to edit, like ClickUp: Enter or leaving the field saves, Escape cancels.
	type Props = {
		value: string;
		label: string;
		placeholder?: string;
		disabled?: boolean;
		/** Clearing the value saves it as empty (sprint points) instead of cancelling. */
		allowEmpty?: boolean;
		class?: string;
		onSave: (next: string) => void;
	};
	let {
		value,
		label,
		placeholder = 'Empty',
		disabled = false,
		allowEmpty = false,
		class: className,
		onSave
	}: Props = $props();

	let editing = $state(false);
	let draft = $state('');

	function start(): void {
		if (disabled) return;
		draft = value;
		editing = true;
	}

	function finish(save: boolean): void {
		if (!editing) return;
		editing = false;
		const next = draft.trim();

		if (save && (next !== '' || allowEmpty) && next !== value) onSave(next);
	}
</script>

{#if editing}
	<Input
		bind:value={draft}
		autofocus
		aria-label={label}
		maxlength={500}
		class={cn('h-auto border-line bg-app px-2 py-1 text-[inherit] text-ink', className)}
		onkeydown={(event: KeyboardEvent) => {
			if (event.key === 'Enter') finish(true);
			if (event.key === 'Escape') finish(false);
		}}
		onblur={() => finish(true)}
	/>
{:else}
	<Button
		variant="ghost"
		{disabled}
		aria-label={label}
		class={cn(
			'h-auto max-w-full justify-start rounded-md px-2 py-1 font-normal text-ink hover:bg-hover',
			value === '' && 'text-ink3',
			className
		)}
		onclick={start}
	>
		<span class="truncate">{value === '' ? placeholder : value}</span>
	</Button>
{/if}
