<script lang="ts">
	import PlusIcon from '@lucide/svelte/icons/plus';
	import type { FieldKind } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { saveThenRefresh } from '../save-then-refresh';

	// "+ Add field" (ClickUp's "Create new field"): a new custom field on the task's list, so every task of
	// the list gets it. Dropdown and labels fields take their options here (comma separated).
	type Props = { groupId: string };
	let { groupId }: Props = $props();

	const app = getAppProvider();
	const KINDS: readonly { kind: FieldKind; label: string }[] = [
		{ kind: 'text', label: 'Text' },
		{ kind: 'number', label: 'Number' },
		{ kind: 'date', label: 'Date' },
		{ kind: 'dropdown', label: 'Dropdown' },
		{ kind: 'labels', label: 'Labels' },
		{ kind: 'user', label: 'People' },
		{ kind: 'checkbox', label: 'Checkbox' },
		{ kind: 'url', label: 'Website' },
		{ kind: 'email', label: 'Email' }
	];
	let open = $state(false);
	let name = $state('');
	let kind = $state<FieldKind>('text');
	let options = $state('');
	let saving = $state(false);
	const withOptions = $derived(kind === 'dropdown' || kind === 'labels');
	const parsed = $derived(
		[...new Set(options.split(',').map((option) => option.trim()))].filter(
			(option) => option !== ''
		)
	);
	const ready = $derived(name.trim() !== '' && (!withOptions || parsed.length > 0) && !saving);

	async function create(): Promise<void> {
		if (!ready) return;
		saving = true;
		const saved = await saveThenRefresh(
			() =>
				app.api.fields.createGroupsFields(groupId, {
					name: name.trim(),
					kind,
					...(withOptions ? { options: parsed.map((option) => ({ name: option })) } : {})
				}),
			'Could not create the field.'
		);

		saving = false;
		if (saved) {
			open = false;
			name = '';
			options = '';
			kind = 'text';
		}
	}
</script>

<Popover.Root bind:open>
	<Popover.Trigger>
		{#snippet child({ props })}
			<Button variant="ghost" size="sm" {...props}><PlusIcon /> Add field</Button>
		{/snippet}
	</Popover.Trigger>
	<Popover.Content align="end" class="w-80 p-3">
		<form
			class="grid gap-3"
			onsubmit={(event) => {
				event.preventDefault();
				void create();
			}}
		>
			<Input
				bind:value={name}
				maxlength={100}
				placeholder="Field name"
				aria-label="Field name"
				class="h-8 text-[13px]"
			/>
			<div class="grid grid-cols-3 gap-1" role="radiogroup" aria-label="Field type">
				{#each KINDS as option (option.kind)}
					<Button
						variant="ghost"
						role="radio"
						aria-checked={kind === option.kind}
						class={cn(
							'h-7 px-2 text-[12px] font-normal',
							kind === option.kind && 'bg-lava/15 text-lava2'
						)}
						onclick={() => (kind = option.kind)}
					>
						{option.label}
					</Button>
				{/each}
			</div>
			{#if withOptions}
				<Input
					bind:value={options}
					placeholder="Options, comma separated"
					aria-label="Options"
					class="h-8 text-[13px]"
				/>
			{/if}
			<p class="text-[12px] text-ink3">Every task in this list gets the field.</p>
			<Button type="submit" size="sm" disabled={!ready}>Create field</Button>
		</form>
	</Popover.Content>
</Popover.Root>
