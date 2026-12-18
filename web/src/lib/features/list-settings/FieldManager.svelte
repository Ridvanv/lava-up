<script lang="ts">
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import ArchiveRestoreIcon from '@lucide/svelte/icons/archive-restore';
	import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
	import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import EyeOffIcon from '@lucide/svelte/icons/eye-off';
	import EyeIcon from '@lucide/svelte/icons/eye';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import XIcon from '@lucide/svelte/icons/x';
	import type { FieldKind, FieldResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { ColorPicker, PRESET_COLORS } from '#lib/components/custom/color-picker/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { FIELD_KIND_LABEL, hasOptions, moveId, nameProblem } from './list-settings.js';

	type Props = {
		listId: string;
		spaceId: string;
		fields: readonly FieldResponse[];
		archived: readonly FieldResponse[];
		canEdit: boolean;
		/** Only workspace managers can hide a field from members. */
		canSetVisibility: boolean;
		onChanged: () => Promise<void>;
	};
	let { listId, spaceId, fields, archived, canEdit, canSetVisibility, onChanged }: Props = $props();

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

	let open = $state<string | null>(null);
	let busy = $state(false);
	let newName = $state('');
	let newKind = $state<FieldKind>('dropdown');
	let optionDraft = $state('');
	let confirmDelete = $state<string | null>(null);

	const names = $derived(fields.map((field) => field.name));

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

	async function create(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (nameProblem(newName, names) !== null) return;
		const ok = await run(
			() => api.fields.createGroupsFields(listId, { name: newName.trim(), kind: newKind }),
			'Could not add the field.'
		);

		if (ok) newName = '';
	}

	function renameField(field: FieldResponse, name: string): void {
		const trimmed = name.trim();
		const others = names.filter((other) => other !== field.name);

		if (trimmed === field.name) return;
		const problem = nameProblem(trimmed, others);

		if (problem !== null) {
			toast.error(problem);

			return;
		}
		void run(() => api.fields.rename(field.id, { name: trimmed }), 'Could not rename.');
	}

	function moveField(field: FieldResponse, by: -1 | 1): void {
		const ids = moveId(
			fields.map((item) => item.id),
			field.id,
			by
		);

		void run(
			() => api.fields.reorderGroupsFieldsOrder(listId, { field_ids: ids }),
			'Could not reorder.'
		);
	}

	function moveOption(field: FieldResponse, optionId: string, by: -1 | 1): void {
		const ids = moveId(
			field.options.map((option) => option.id),
			optionId,
			by
		);

		void run(
			() => api.fields.reorderFieldsOptionsOrder(field.id, { option_ids: ids }),
			'Could not reorder.'
		);
	}

	async function addOption(field: FieldResponse): Promise<void> {
		const name = optionDraft.trim();

		if (name === '') return;
		const color = PRESET_COLORS[field.options.length % PRESET_COLORS.length] ?? null;
		const ok = await run(
			() => api.fields.createFieldsOptions(field.id, { name, color }),
			'Could not add the option.'
		);

		if (ok) optionDraft = '';
	}

	function setVisibility(field: FieldResponse): void {
		const visibility = field.visibility === 'all' ? 'manager' : 'all';

		void run(
			() => api.workspaces.putField(spaceId, { field_id: field.id, visibility }),
			'Could not change who sees the field.'
		);
	}
</script>

<SettingsCard
	title="Custom fields"
	description="Extra columns for tasks in this list. Dropdown and Labels fields have their own options."
>
	<ul class="flex flex-col divide-y divide-line2 rounded-lg border border-line">
		{#each fields as field, index (field.id)}
			{@const expanded = open === field.id}
			<li class="flex flex-col">
				<div class="group/row flex items-center gap-2 px-2.5 py-1.5">
					<Button
						variant="ghost"
						size="icon-xs"
						aria-label={expanded ? 'Collapse' : 'Expand'}
						aria-expanded={expanded}
						onclick={() => (open = expanded ? null : field.id)}
					>
						<ChevronRightIcon class={cn('transition-transform', expanded && 'rotate-90')} />
					</Button>
					<Input
						value={field.name}
						disabled={!canEdit}
						aria-label="Field name"
						class="h-7 flex-1 border-transparent bg-transparent px-1.5 text-[13px] font-medium hover:border-line focus-visible:border-line dark:bg-transparent"
						onchange={(event: Event & { currentTarget: HTMLInputElement }) =>
							renameField(field, event.currentTarget.value)}
						onkeydown={(event: KeyboardEvent & { currentTarget: HTMLInputElement }) => {
							if (event.key === 'Enter') event.currentTarget.blur();
						}}
					/>
					<Badge variant="secondary">{FIELD_KIND_LABEL[field.kind]}</Badge>
					{#if field.visibility === 'manager'}
						<Badge variant="outline" class="gap-1"><EyeOffIcon /> Managers</Badge>
					{/if}
					{#if canEdit}
						<div class="flex opacity-0 group-hover/row:opacity-100 focus-within:opacity-100">
							<Button
								variant="ghost"
								size="icon-xs"
								aria-label="Move up"
								disabled={index === 0 || busy}
								onclick={() => moveField(field, -1)}
							>
								<ArrowUpIcon />
							</Button>
							<Button
								variant="ghost"
								size="icon-xs"
								aria-label="Move down"
								disabled={index === fields.length - 1 || busy}
								onclick={() => moveField(field, 1)}
							>
								<ArrowDownIcon />
							</Button>
						</div>
					{/if}
				</div>

				{#if expanded}
					<div class="flex flex-col gap-3 border-t border-line2 bg-card2/30 px-4 py-3">
						{#if hasOptions(field.kind)}
							<div class="flex flex-col gap-1">
								<p class="text-[11.5px] font-medium text-ink3">Options</p>
								{#each field.options as option, optionIndex (option.id)}
									<div class="group/opt flex items-center gap-2">
										<ColorPicker
											value={option.color}
											disabled={!canEdit || busy}
											label={`Colour of ${option.name}`}
											onChange={(color: string) =>
												void run(
													() => api.fields.update(option.id, { color }),
													'Could not change the colour.'
												)}
										/>
										<Input
											value={option.name}
											disabled={!canEdit}
											aria-label="Option name"
											class="h-7 flex-1 text-[13px]"
											onchange={(event: Event & { currentTarget: HTMLInputElement }) => {
												const name = event.currentTarget.value.trim();

												if (name !== '' && name !== option.name)
													void run(
														() => api.fields.update(option.id, { name }),
														'Could not rename the option.'
													);
											}}
										/>
										{#if canEdit}
											<div
												class="flex opacity-0 group-hover/opt:opacity-100 focus-within:opacity-100"
											>
												<Button
													variant="ghost"
													size="icon-xs"
													aria-label="Move up"
													disabled={optionIndex === 0 || busy}
													onclick={() => moveOption(field, option.id, -1)}
												>
													<ArrowUpIcon />
												</Button>
												<Button
													variant="ghost"
													size="icon-xs"
													aria-label="Move down"
													disabled={optionIndex === field.options.length - 1 || busy}
													onclick={() => moveOption(field, option.id, 1)}
												>
													<ArrowDownIcon />
												</Button>
												<Button
													variant="ghost"
													size="icon-xs"
													aria-label={`Remove ${option.name}`}
													disabled={busy}
													onclick={() =>
														void run(
															() => api.fields.deleteFieldOptions(option.id),
															'Could not remove the option.'
														)}
												>
													<XIcon />
												</Button>
											</div>
										{/if}
									</div>
								{/each}
								{#if canEdit}
									<form
										class="mt-1 flex items-center gap-2"
										onsubmit={(event) => {
											event.preventDefault();
											void addOption(field);
										}}
									>
										<Input
											placeholder="New option"
											class="h-7 flex-1 text-[13px]"
											bind:value={optionDraft}
										/>
										<Button type="submit" variant="outline" size="sm" disabled={busy}>
											<PlusIcon /> Add
										</Button>
									</form>
								{/if}
							</div>
						{/if}

						{#if canEdit}
							<div class="flex flex-wrap items-center gap-2">
								{#if canSetVisibility}
									<Button
										variant="outline"
										size="sm"
										disabled={busy}
										onclick={() => setVisibility(field)}
									>
										{#if field.visibility === 'all'}<EyeOffIcon /> Only managers see it{:else}<EyeIcon
											/>
											Everyone sees it{/if}
									</Button>
								{/if}
								<Button
									variant="outline"
									size="sm"
									disabled={busy}
									onclick={() => void run(() => api.fields.archive(field.id), 'Could not archive.')}
								>
									<ArchiveIcon /> Archive
								</Button>
								{#if confirmDelete === field.id}
									<span class="text-[12px] text-ink2">Delete it and every value?</span>
									<Button
										variant="destructive"
										size="sm"
										disabled={busy}
										onclick={() =>
											void run(() => api.fields.deleteFields(field.id), 'Could not delete.')}
									>
										Delete
									</Button>
									<Button variant="ghost" size="sm" onclick={() => (confirmDelete = null)}>
										Cancel
									</Button>
								{:else}
									<Button
										variant="ghost"
										size="sm"
										class="text-destructive"
										onclick={() => (confirmDelete = field.id)}
									>
										<Trash2Icon /> Delete
									</Button>
								{/if}
							</div>
						{/if}
					</div>
				{/if}
			</li>
		{:else}
			<li class="px-3 py-6 text-center text-[13px] text-ink3">No custom fields yet.</li>
		{/each}
	</ul>

	{#if canEdit}
		<form class="mt-3 flex flex-wrap items-center gap-2" onsubmit={create}>
			<Input
				placeholder="New field name"
				class="h-8 min-w-[200px] flex-1 text-[13px]"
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
			<Button type="submit" size="sm" disabled={busy || nameProblem(newName, names) !== null}>
				<PlusIcon /> Add field
			</Button>
		</form>
	{/if}

	{#if archived.length > 0}
		<p class="mt-5 mb-1.5 text-[11px] font-semibold tracking-wide text-ink3 uppercase">Archived</p>
		<ul class="flex flex-col divide-y divide-line2 rounded-lg border border-dashed border-line">
			{#each archived as field (field.id)}
				<li class="flex items-center gap-2.5 px-3 py-1.5 text-[13px] text-ink3">
					<span class="flex-1">{field.name}</span>
					<Badge variant="secondary">{FIELD_KIND_LABEL[field.kind]}</Badge>
					{#if canEdit}
						<Button
							variant="ghost"
							size="sm"
							disabled={busy}
							onclick={() => void run(() => api.fields.restore(field.id), 'Could not restore.')}
						>
							<ArchiveRestoreIcon /> Restore
						</Button>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
</SettingsCard>
