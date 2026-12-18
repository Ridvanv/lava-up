<script lang="ts">
	import EyeIcon from '@lucide/svelte/icons/eye';
	import EyeOffIcon from '@lucide/svelte/icons/eye-off';
	import KeyRoundIcon from '@lucide/svelte/icons/key-round';
	import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';
	import type { SecretState } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as InputGroup from '#lib/components/ui/input-group/index.js';
	import { cn } from '#lib/utils.js';
	import { describeSecret } from '../integrations';
	import CopyField from './CopyField.svelte';

	type Props = {
		id: string;
		secret: SecretState;
		/** The new value to save ('' keeps the stored one). */
		value: string;
		/** Remove the stored value on save. */
		clear?: boolean;
		placeholder: string;
		disabled?: boolean;
		/** Offers "Generate": the value is shown once so it can be copied elsewhere. */
		generate?: () => string;
		generatedNote?: string;
		removable?: boolean;
	};
	let {
		id,
		secret,
		value = $bindable(),
		clear = $bindable(false),
		placeholder,
		disabled = false,
		generate,
		generatedNote,
		removable = true
	}: Props = $props();

	let editing = $state(false);
	let show = $state(false);
	let generated = $state(false);

	function cancel(): void {
		editing = false;
		generated = false;
		value = '';
	}

	function makeOne(): void {
		if (generate === undefined) return;
		value = generate();
		generated = true;
		editing = true;
	}
</script>

{#if editing}
	<div class="flex flex-col gap-2">
		{#if generated}
			<CopyField {value} label="generated value" />
			{#if generatedNote !== undefined}
				<p class="flex gap-1.5 text-[12px] text-amber-700 dark:text-amber-400">
					<TriangleAlertIcon class="mt-px size-3.5 shrink-0" />
					{generatedNote}
				</p>
			{/if}
		{:else}
			<InputGroup.Root class="h-9 rounded-lg">
				<InputGroup.Addon class="pl-3 text-ink3"><KeyRoundIcon /></InputGroup.Addon>
				<InputGroup.Input
					{id}
					type={show ? 'text' : 'password'}
					autocomplete="off"
					spellcheck={false}
					{placeholder}
					bind:value
					class="font-mono text-[12.5px]"
					autofocus
				/>
				<InputGroup.Addon align="inline-end" class="pr-1.5">
					<InputGroup.Button
						size="icon-xs"
						aria-label={show ? 'Hide' : 'Show'}
						onclick={() => (show = !show)}
					>
						{#if show}<EyeOffIcon />{:else}<EyeIcon />{/if}
					</InputGroup.Button>
				</InputGroup.Addon>
			</InputGroup.Root>
		{/if}
		<div class="flex gap-1">
			<Button variant="ghost" size="sm" onclick={cancel}>Cancel</Button>
			{#if generate !== undefined && !generated}
				<Button variant="ghost" size="sm" onclick={makeOne}>Generate instead</Button>
			{/if}
		</div>
	</div>
{:else}
	<div class="flex flex-wrap items-center gap-2">
		<span
			class={cn(
				'inline-flex h-9 items-center gap-2 rounded-lg border border-dashed border-line px-3 text-[12.5px]',
				secret.set && !clear ? 'text-ink2' : 'text-ink3',
				clear && 'line-through'
			)}
		>
			<KeyRoundIcon class="size-3.5" />
			{secret.set && secret.source === 'workspace' ? '••••••••' : ''}
			{describeSecret(secret)}
		</span>
		{#if !disabled}
			<Button variant="outline" size="sm" onclick={() => (editing = true)}>
				{secret.set ? 'Replace' : 'Set'}
			</Button>
			{#if generate !== undefined && !secret.set}
				<Button variant="ghost" size="sm" onclick={makeOne}>Generate</Button>
			{/if}
			{#if removable && secret.source === 'workspace'}
				<Button variant="ghost" size="sm" onclick={() => (clear = !clear)}>
					{clear ? 'Keep' : 'Remove'}
				</Button>
			{/if}
		{/if}
	</div>
{/if}
