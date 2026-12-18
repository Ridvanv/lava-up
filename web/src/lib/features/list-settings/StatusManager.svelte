<script lang="ts">
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import ArchiveRestoreIcon from '@lucide/svelte/icons/archive-restore';
	import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
	import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
	import ClipboardCheckIcon from '@lucide/svelte/icons/clipboard-check';
	import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import StarIcon from '@lucide/svelte/icons/star';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import type { StatusCategory, StatusResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { ColorPicker, PRESET_COLORS } from '#lib/components/custom/color-picker/index.js';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { CATEGORY_LABEL, CATEGORY_ORDER, moveId, nameProblem } from './list-settings.js';

	type Props = {
		listId: string;
		statuses: readonly StatusResponse[];
		archived: readonly StatusResponse[];
		canEdit: boolean;
		onChanged: () => Promise<void>;
	};
	let { listId, statuses, archived, canEdit, onChanged }: Props = $props();

	const api = getAppProvider().api;

	let order = $derived<StatusResponse[]>([...statuses]);
	let adding = $state<StatusCategory | null>(null);
	let draft = $state('');
	let draftNote = $state(false);
	let busy = $state(false);

	const names = $derived(order.map((status) => status.name));
	const byCategory = $derived(
		CATEGORY_ORDER.map((category) => ({
			category,
			items: order.filter((status) => status.category === category)
		}))
	);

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

	async function add(category: StatusCategory): Promise<void> {
		if (nameProblem(draft, names) !== null) return;
		const color =
			PRESET_COLORS[(order.length * 5) % PRESET_COLORS.length] ?? PRESET_COLORS[0] ?? '#7655f6';
		const ok = await run(
			() =>
				api.statuses.create(listId, {
					name: draft.trim(),
					category,
					color,
					requires_note: draftNote
				}),
			'Could not add the status.'
		);

		if (ok) {
			draft = '';
			adding = null;
		}
	}

	function rename(status: StatusResponse, name: string): void {
		const trimmed = name.trim();

		if (trimmed === status.name) return;
		if (
			nameProblem(
				trimmed,
				names.filter((other) => other !== status.name)
			) !== null
		) {
			toast.error(
				nameProblem(
					trimmed,
					names.filter((other) => other !== status.name)
				) ?? ''
			);

			return;
		}
		void run(() => api.statuses.update(status.id, { name: trimmed }), 'Could not rename.');
	}

	function move(status: StatusResponse, by: -1 | 1): void {
		const ids = moveId(
			order.map((item) => item.id),
			status.id,
			by
		);
		const before = order;

		order = ids.flatMap((id) => order.filter((item) => item.id === id));
		void run(() => api.statuses.reorder(listId, { status_ids: ids }), 'Could not reorder.').then(
			(ok) => {
				if (!ok) order = before;
			}
		);
	}
</script>

<SettingsCard
	title="Statuses"
	description="The steps a task moves through in this list, grouped by stage. Done and Closed count as finished."
>
	<div class="flex flex-col gap-5">
		{#each byCategory as group (group.category)}
			<section class="flex flex-col gap-1.5">
				<h3 class="text-[11px] font-semibold tracking-wide text-ink3 uppercase">
					{CATEGORY_LABEL[group.category]}
				</h3>
				<ul class="flex flex-col divide-y divide-line2 rounded-lg border border-line">
					{#each group.items as status (status.id)}
						{@const index = order.indexOf(status)}
						<li class="group/row flex items-center gap-2.5 px-2.5 py-1.5">
							<ColorPicker
								value={status.color}
								disabled={!canEdit || busy}
								label={`Colour of ${status.name}`}
								onChange={(color: string) =>
									void run(
										() => api.statuses.update(status.id, { color }),
										'Could not change the colour.'
									)}
							/>
							<StatusIcon category={status.category} color={status.color} />
							<Input
								value={status.name}
								disabled={!canEdit}
								aria-label="Status name"
								class="h-7 flex-1 border-transparent bg-transparent px-1.5 text-[13px] font-medium uppercase hover:border-line focus-visible:border-line dark:bg-transparent"
								onchange={(event: Event & { currentTarget: HTMLInputElement }) =>
									rename(status, event.currentTarget.value)}
								onkeydown={(event: KeyboardEvent & { currentTarget: HTMLInputElement }) => {
									if (event.key === 'Enter') event.currentTarget.blur();
								}}
							/>
							{#if status.requires_note}
								<Tooltip.Root>
									<Tooltip.Trigger>
										{#snippet child({ props })}
											<Badge {...props} variant="outline" class="gap-1 border-lava/40 text-lava2">
												<ClipboardCheckIcon class="size-3" /> Work note
											</Badge>
										{/snippet}
									</Tooltip.Trigger>
									<Tooltip.Content>Moving a task here asks what was done</Tooltip.Content>
								</Tooltip.Root>
							{/if}
							{#if status.is_default}<Badge variant="secondary">Default</Badge>{/if}
							{#if canEdit}
								<div class="flex opacity-0 group-hover/row:opacity-100 focus-within:opacity-100">
									<Button
										variant="ghost"
										size="icon-xs"
										aria-label="Move up"
										disabled={index <= 0 || busy}
										onclick={() => move(status, -1)}
									>
										<ArrowUpIcon />
									</Button>
									<Button
										variant="ghost"
										size="icon-xs"
										aria-label="Move down"
										disabled={index >= order.length - 1 || busy}
										onclick={() => move(status, 1)}
									>
										<ArrowDownIcon />
									</Button>
								</div>
								<DropdownMenu.Root>
									<DropdownMenu.Trigger>
										{#snippet child({ props })}
											<Button
												{...props}
												variant="ghost"
												size="icon-xs"
												aria-label={`More for ${status.name}`}
											>
												<EllipsisIcon />
											</Button>
										{/snippet}
									</DropdownMenu.Trigger>
									<DropdownMenu.Content align="end" class="w-52">
										<DropdownMenu.Sub>
											<DropdownMenu.SubTrigger>Stage</DropdownMenu.SubTrigger>
											<DropdownMenu.SubContent>
												{#each CATEGORY_ORDER as category (category)}
													<DropdownMenu.Item
														disabled={category === status.category}
														onSelect={() =>
															void run(
																() => api.statuses.update(status.id, { category }),
																'Could not change the stage.'
															)}
													>
														<StatusIcon {category} />
														{CATEGORY_LABEL[category]}
													</DropdownMenu.Item>
												{/each}
											</DropdownMenu.SubContent>
										</DropdownMenu.Sub>
										<DropdownMenu.CheckboxItem
											checked={status.requires_note}
											onSelect={() =>
												void run(
													() =>
														api.statuses.update(status.id, {
															requires_note: !status.requires_note
														}),
													'Could not change the work note setting.'
												)}
										>
											Require a work note
										</DropdownMenu.CheckboxItem>
										<DropdownMenu.Item
											disabled={status.is_default}
											onSelect={() =>
												void run(
													() => api.statuses.update(status.id, { is_default: true }),
													'Could not make it the default.'
												)}
										>
											<StarIcon /> Make default for new tasks
										</DropdownMenu.Item>
										<DropdownMenu.Separator />
										<DropdownMenu.Item
											disabled={status.is_default}
											onSelect={() =>
												void run(() => api.statuses.archive(status.id), 'Could not archive.')}
										>
											<ArchiveIcon /> Archive
										</DropdownMenu.Item>
										<DropdownMenu.Item
											variant="destructive"
											disabled={status.is_default}
											onSelect={() =>
												void run(() => api.statuses.delete(status.id), 'Could not delete.')}
										>
											<Trash2Icon /> Delete
										</DropdownMenu.Item>
									</DropdownMenu.Content>
								</DropdownMenu.Root>
							{/if}
						</li>
					{/each}
					{#if adding === group.category}
						<li class="px-2.5 py-1.5">
							<form
								class="flex items-center gap-2"
								onsubmit={(event) => {
									event.preventDefault();
									void add(group.category);
								}}
							>
								<StatusIcon category={group.category} />
								<Input
									autofocus
									placeholder="Status name"
									class="h-7 flex-1 text-[13px]"
									bind:value={draft}
									onkeydown={(event: KeyboardEvent & { currentTarget: HTMLInputElement }) => {
										if (event.key === 'Escape') adding = null;
									}}
								/>
								<Label
									class="flex shrink-0 cursor-pointer items-center gap-1.5 text-[12px] font-normal text-ink2"
								>
									<Checkbox bind:checked={draftNote} />
									Needs a work note
								</Label>
								<Button
									type="submit"
									size="sm"
									disabled={busy || nameProblem(draft, names) !== null}
								>
									Add
								</Button>
							</form>
						</li>
					{:else if canEdit}
						<li>
							<Button
								variant="ghost"
								size="sm"
								class="w-full justify-start rounded-none text-ink3"
								onclick={() => {
									adding = group.category;
									draft = '';
									draftNote = false;
								}}
							>
								<PlusIcon /> Add status
							</Button>
						</li>
					{/if}
				</ul>
			</section>
		{/each}

		{#if archived.length > 0}
			<section class="flex flex-col gap-1.5">
				<h3 class="text-[11px] font-semibold tracking-wide text-ink3 uppercase">Archived</h3>
				<ul class="flex flex-col divide-y divide-line2 rounded-lg border border-dashed border-line">
					{#each archived as status (status.id)}
						<li class="flex items-center gap-2.5 px-2.5 py-1.5 text-[13px] text-ink3">
							<StatusIcon category={status.category} color={status.color} />
							<span class="flex-1 uppercase">{status.name}</span>
							{#if canEdit}
								<Button
									variant="ghost"
									size="sm"
									disabled={busy}
									onclick={() =>
										void run(() => api.statuses.restore(status.id), 'Could not restore.')}
								>
									<ArchiveRestoreIcon /> Restore
								</Button>
							{/if}
						</li>
					{/each}
				</ul>
			</section>
		{/if}
	</div>
</SettingsCard>
