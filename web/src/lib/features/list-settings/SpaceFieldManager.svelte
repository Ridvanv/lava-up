<script lang="ts">
	import PlusIcon from '@lucide/svelte/icons/plus';
	import type { FieldKind, SpaceFieldResponse, SpaceFieldsResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { PRESET_COLORS } from '#lib/components/custom/color-picker/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { FIELD_KIND_LABEL, hasOptions, nameProblem } from './list-settings.js';

	// The space's custom fields: every field its lists use, merged by name. New fields and
	// renames go to every list; options, order and visibility stay per list.
	type Props = {
		spaceId: string;
		space: SpaceFieldsResponse;
		canEdit: boolean;
		onChanged: () => Promise<void>;
	};
	let { spaceId, space, canEdit, onChanged }: Props = $props();

	const api = getAppProvider().api;
	const KINDS: readonly FieldKind[] = [
		'text',
		'number',
		'date',
		'checkbox',
		'url',
		'email',
		'dropdown',
		'labels',
		'user'
	];

	let newName = $state('');
	let newKind = $state<FieldKind>('dropdown');
	let newOptions = $state('');
	let busy = $state(false);

	const names = $derived(space.fields.map((field) => field.name));

	async function run(work: () => Promise<unknown>, failure: string): Promise<boolean> {
		busy = true;
		try {
			await work();
			await onChanged();

			return true;
		} catch (error) {
			toast.error(describeApiError(error, failure));

			return false;
		} finally {
			busy = false;
		}
	}

	/** "Low, Medium, High" → options with preset colours. */
	function parseOptions(text: string) {
		return text
			.split(',')
			.map((name) => name.trim())
			.filter((name) => name !== '')
			.map((name, index) => ({ name, color: PRESET_COLORS[index % PRESET_COLORS.length] ?? null }));
	}

	async function create(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (nameProblem(newName, names) !== null) return;
		const ok = await run(
			() =>
				api.fields.spaceAdd(spaceId, {
					name: newName.trim(),
					kind: newKind,
					options: hasOptions(newKind) ? parseOptions(newOptions) : []
				}),
			'Could not add the field.'
		);

		if (ok) {
			newName = '';
			newOptions = '';
		}
	}

	function rename(field: SpaceFieldResponse, name: string): void {
		const trimmed = name.trim();

		if (trimmed === field.name) return;
		const problem = nameProblem(
			trimmed,
			names.filter((other) => other !== field.name)
		);

		if (problem !== null) {
			toast.error(problem);

			return;
		}
		void run(
			() => api.fields.spaceRename(spaceId, { name: field.name, new_name: trimmed }),
			'Could not rename.'
		);
	}

	function addToAll(field: SpaceFieldResponse): void {
		void run(
			() =>
				api.fields.spaceAdd(spaceId, {
					name: field.name,
					kind: field.kind,
					options: field.options.map((option) => ({ name: option.name, color: option.color }))
				}),
			'Could not add it to every list.'
		);
	}
</script>

<SettingsCard
	title="Custom fields"
	description="Extra columns for tasks in this space. A new field is added to every list with its options; options, order and visibility can then be tuned per list."
>
	<ul class="flex flex-col divide-y divide-line2 rounded-lg border border-line">
		{#each space.fields as field (field.name)}
			{@const partial = field.lists < space.total_lists}
			<li class="flex flex-col gap-1.5 px-2.5 py-2">
				<div class="flex items-center gap-2.5">
					<Input
						value={field.name}
						disabled={!canEdit}
						aria-label="Field name"
						class="h-7 flex-1 border-transparent bg-transparent px-1.5 text-[13px] font-medium hover:border-line focus-visible:border-line dark:bg-transparent"
						onchange={(event: Event & { currentTarget: HTMLInputElement }) =>
							rename(field, event.currentTarget.value)}
						onkeydown={(event: KeyboardEvent & { currentTarget: HTMLInputElement }) => {
							if (event.key === 'Enter') event.currentTarget.blur();
						}}
					/>
					<Badge variant="secondary">{FIELD_KIND_LABEL[field.kind]}</Badge>
					<span
						class={cn('shrink-0 text-[11.5px] tnum', partial ? 'text-warn' : 'text-ink3')}
						title={partial
							? `Only in ${String(field.lists)} of ${String(space.total_lists)} lists`
							: 'In every list'}
					>
						{field.lists}/{space.total_lists} lists
					</span>
					{#if canEdit && partial}
						<Button
							variant="outline"
							size="sm"
							class="h-7"
							disabled={busy}
							onclick={() => addToAll(field)}
						>
							<PlusIcon /> Add to every list
						</Button>
					{/if}
				</div>
				{#if field.options.length > 0}
					<div class="flex flex-wrap gap-1 pl-1.5">
						{#each field.options as option (option.name)}
							<span
								class="inline-flex h-5 items-center rounded px-1.5 text-[11.5px] font-medium text-white"
								style:background-color={option.color}
							>
								{option.name}
							</span>
						{/each}
					</div>
				{/if}
			</li>
		{:else}
			<li class="px-3 py-6 text-center text-[12.5px] text-ink3">No custom fields yet.</li>
		{/each}
	</ul>
	{#if canEdit}
		<form class="mt-3 flex flex-wrap items-center gap-2" onsubmit={create}>
			<Input
				placeholder="New field name"
				class="h-8 min-w-[180px] flex-1 text-[13px]"
				bind:value={newName}
			/>
			<Select.Root type="single" bind:value={newKind}>
				<Select.Trigger class="h-8 w-[140px]" aria-label="Field type">
					{FIELD_KIND_LABEL[newKind]}
				</Select.Trigger>
				<Select.Content>
					{#each KINDS as kind (kind)}
						<Select.Item value={kind}>{FIELD_KIND_LABEL[kind]}</Select.Item>
					{/each}
				</Select.Content>
			</Select.Root>
			{#if hasOptions(newKind)}
				<Input
					placeholder="Options, comma separated"
					class="h-8 min-w-[200px] flex-1 text-[13px]"
					bind:value={newOptions}
				/>
			{/if}
			<Button
				type="submit"
				size="sm"
				disabled={busy || space.total_lists === 0 || nameProblem(newName, names) !== null}
			>
				<PlusIcon /> Add to all lists
			</Button>
		</form>
	{/if}
</SettingsCard>
