<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import { cn } from '#lib/utils.js';

	// A value that turns into an input on click (ClickUp's editable cells). Enter or leaving the
	// field saves, Esc cancels. `parse` returns undefined for input it cannot read (kept open).
	type Props = {
		display: string;
		placeholder: string;
		label: string;
		initial: string;
		parse: (raw: string) => number | null | undefined;
		onSave: (value: number | null) => Promise<void> | void;
		class?: string;
		disabled?: boolean;
	};
	let {
		display,
		placeholder,
		label,
		initial,
		parse,
		onSave,
		class: className = '',
		disabled = false
	}: Props = $props();

	let editing = $state(false);
	let draft = $state('');
	let invalid = $state(false);
	let input = $state<HTMLInputElement | null>(null);

	$effect(() => {
		if (editing) input?.select();
	});

	function open(): void {
		if (disabled) return;
		draft = initial;
		invalid = false;
		editing = true;
	}

	async function commit(): Promise<void> {
		if (!editing) return;
		const value = parse(draft);

		if (value === undefined) {
			invalid = true;

			return;
		}
		editing = false;
		await onSave(value);
	}
</script>

{#if editing}
	<input
		bind:this={input}
		bind:value={draft}
		aria-label={label}
		aria-invalid={invalid}
		class={cn(
			'mx-1 h-8 w-[calc(100%-0.5rem)] rounded-md border border-lava2 bg-app px-1.5 text-[13px] text-ink tnum outline-none aria-invalid:border-bad',
			className
		)}
		onblur={() => void commit()}
		onkeydown={(event) => {
			if (event.key === 'Enter') void commit();
			if (event.key === 'Escape') editing = false;
		}}
	/>
{:else}
	<Button
		variant="ghost"
		aria-label={label}
		{disabled}
		class={cn(
			'mx-1 flex h-8 w-[calc(100%-0.5rem)] min-w-0 cursor-pointer items-center justify-start gap-1.5 rounded-md border border-transparent px-1.5 text-left text-[13px] font-normal text-ink tnum outline-none hover:border-line hover:bg-transparent focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-default disabled:hover:border-transparent',
			className
		)}
		onclick={open}
	>
		{#if display === ''}
			<span class="truncate text-ink3">{placeholder}</span>
		{:else}
			<span class="truncate">{display}</span>
		{/if}
	</Button>
{/if}
