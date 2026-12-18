<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { cn } from '#lib/utils.js';
	import { isHexColor, PRESET_COLORS } from './colors';

	type Props = {
		value: string;
		onChange: (color: string) => void;
		label?: string;
		disabled?: boolean;
		class?: string;
	};
	let { value, onChange, label = 'Colour', disabled = false, class: className }: Props = $props();

	let open = $state(false);
	let draft = $state('');

	$effect.pre(() => {
		if (open) draft = value;
	});

	function pick(color: string): void {
		open = false;
		if (color.toLowerCase() !== value.toLowerCase()) onChange(color.toLowerCase());
	}
</script>

<Popover.Root bind:open>
	<Popover.Trigger
		data-slot="color-picker"
		{disabled}
		aria-label={label}
		class={cn(
			'size-5 shrink-0 rounded-full ring-1 ring-white/15 outline-none ring-inset hover:ring-2 focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-60',
			className
		)}
		style={`background: ${value}`}
	/>
	<Popover.Content class="w-[204px] p-2.5" align="start">
		<div class="grid grid-cols-6 gap-1.5">
			{#each PRESET_COLORS as color (color)}
				<Button
					variant="ghost"
					size="icon-xs"
					aria-label={color}
					class="rounded-full hover:opacity-85"
					style={`background: ${color}`}
					onclick={() => pick(color)}
				>
					{#if color.toLowerCase() === value.toLowerCase()}<CheckIcon
							class="size-3.5 text-white"
						/>{/if}
				</Button>
			{/each}
		</div>
		<form
			class="mt-2.5"
			onsubmit={(event) => {
				event.preventDefault();
				if (isHexColor(draft)) pick(draft.trim());
			}}
		>
			<Input
				aria-label="Hex colour"
				class="h-7 font-mono text-[12px]"
				aria-invalid={!isHexColor(draft)}
				bind:value={draft}
			/>
		</form>
	</Popover.Content>
</Popover.Root>
