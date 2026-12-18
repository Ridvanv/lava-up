<script lang="ts">
	import type { Component } from 'svelte';
	import XIcon from '@lucide/svelte/icons/x';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { CHIP } from '#lib/features/tasks/create/chip-classes.js';
	import { cn } from '#lib/utils.js';

	// A property chip holding a typed value (ClickUp's "Time estimate" chip): the label until a value
	// is entered, then the value with a × to clear it. Typing happens in a small popover.
	type Props = {
		label: string;
		value: string;
		icon: Component<{ class?: string }>;
		placeholder?: string;
		hint?: string;
		/** How the value shows on the chip, e.g. "€ 10.000". */
		format?: (value: string) => string;
		invalid?: boolean;
		inputmode?: 'text' | 'decimal';
	};
	let {
		label,
		value = $bindable(''),
		icon: Icon,
		placeholder = '',
		hint,
		format = (text: string) => text,
		invalid = false,
		inputmode = 'text'
	}: Props = $props();

	let open = $state(false);
	const filled = $derived(value.trim() !== '');
</script>

<span
	class={cn(
		'inline-flex items-center rounded-md',
		filled && 'border border-line',
		invalid && 'border border-bad'
	)}
>
	<Popover.Root bind:open>
		<Popover.Trigger
			class={cn(CHIP, filled && 'border-0 text-ink', invalid && 'border-0 text-bad')}
			aria-label={filled ? `${label}: ${value}` : label}
		>
			<Icon class="size-3.5" />
			{filled ? format(value.trim()) : label}
		</Popover.Trigger>
		<Popover.Content align="start" class="grid w-60 gap-2 p-3">
			<span class="text-[11px] font-medium tracking-[0.04em] text-ink3 uppercase">{label}</span>
			<input
				bind:value
				{placeholder}
				{inputmode}
				aria-label={label}
				class="h-8 w-full rounded-md border border-line bg-card2/45 px-2.5 text-[13px] text-ink tnum outline-none placeholder:text-ink3 focus-visible:border-lava"
				onkeydown={(event: KeyboardEvent) => {
					if (event.key === 'Enter') {
						event.preventDefault();
						open = false;
					}
				}}
			/>
			{#if hint !== undefined}<p class="text-[11.5px] text-ink3">{hint}</p>{/if}
		</Popover.Content>
	</Popover.Root>
	{#if filled}
		<Button
			variant="ghost"
			size="icon-xs"
			class="mr-1 size-5 rounded text-ink3 hover:text-ink"
			aria-label={`Clear ${label.toLowerCase()}`}
			onclick={() => (value = '')}
		>
			<XIcon class="size-3" />
		</Button>
	{/if}
</span>
