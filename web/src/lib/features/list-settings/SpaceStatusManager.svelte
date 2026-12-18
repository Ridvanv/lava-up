<script lang="ts">
	import ClipboardCheckIcon from '@lucide/svelte/icons/clipboard-check';
	import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import type {
		SpaceStatusResponse,
		SpaceWorkflowResponse,
		StatusCategory
	} from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { ColorPicker, PRESET_COLORS } from '#lib/components/custom/color-picker/index.js';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { CATEGORY_LABEL, CATEGORY_ORDER, nameProblem } from './list-settings.js';

	// The space's workflow: every status its lists use, merged by name. Changes go to every list.
	type Props = {
		spaceId: string;
		workflow: SpaceWorkflowResponse;
		canEdit: boolean;
		onChanged: () => Promise<void>;
	};
	let { spaceId, workflow, canEdit, onChanged }: Props = $props();

	const api = getAppProvider().api;

	let adding = $state<StatusCategory | null>(null);
	let draft = $state('');
	let draftNote = $state(false);
	let busy = $state(false);

	const names = $derived(workflow.statuses.map((status) => status.name));
	const byCategory = $derived(
		CATEGORY_ORDER.map((category) => ({
			category,
			items: workflow.statuses.filter((status) => status.category === category)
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
			PRESET_COLORS[(names.length * 5) % PRESET_COLORS.length] ?? PRESET_COLORS[0] ?? '#7655f6';
		const ok = await run(
			() =>
				api.statuses.spaceAdd(spaceId, {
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

	function change(
		status: SpaceStatusResponse,
		patch: {
			new_name?: string;
			color?: string;
			category?: StatusCategory;
			requires_note?: boolean;
		},
		failure: string
	): void {
		void run(() => api.statuses.spaceUpdate(spaceId, { name: status.name, ...patch }), failure);
	}

	function rename(status: SpaceStatusResponse, name: string): void {
		const trimmed = name.trim();

		if (trimmed === status.name) return;
		const problem = nameProblem(
			trimmed,
			names.filter((other) => other !== status.name)
		);

		if (problem !== null) {
			toast.error(problem);

			return;
		}
		change(status, { new_name: trimmed }, 'Could not rename.');
	}

	/** Adds a status the space has, to the lists that lack it. */
	function addToAll(status: SpaceStatusResponse): void {
		void run(
			() =>
				api.statuses.spaceAdd(spaceId, {
					name: status.name,
					category: status.category,
					color: status.color,
					requires_note: status.requires_note
				}),
			'Could not add it to every list.'
		);
	}
</script>

<SettingsCard
	title="Statuses"
	description="The steps tasks move through in this space, grouped by stage. Each change applies to every list."
>
	<div class="flex flex-col gap-5">
		{#each byCategory as group (group.category)}
			<section class="flex flex-col gap-1.5">
				<h3 class="text-[11px] font-semibold tracking-wide text-ink3 uppercase">
					{CATEGORY_LABEL[group.category]}
				</h3>
				<ul class="flex flex-col divide-y divide-line2 rounded-lg border border-line">
					{#each group.items as status (status.name)}
						{@const partial = status.lists < workflow.total_lists}
						<li class="flex items-center gap-2.5 px-2.5 py-1.5">
							<ColorPicker
								value={status.color}
								disabled={!canEdit || busy}
								label={`Colour of ${status.name}`}
								onChange={(color: string) =>
									change(status, { color }, 'Could not change the colour.')}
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
								<Badge variant="outline" class="gap-1 border-lava/40 text-lava2">
									<ClipboardCheckIcon class="size-3" /> Work note
								</Badge>
							{/if}
							<span
								class={cn('shrink-0 text-[11.5px] tnum', partial ? 'text-warn' : 'text-ink3')}
								title={partial
									? `Only in ${String(status.lists)} of ${String(workflow.total_lists)} lists`
									: 'In every list'}
							>
								{status.lists}/{workflow.total_lists} lists
							</span>
							{#if canEdit}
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
									<DropdownMenu.Content align="end" class="w-56">
										{#if partial}
											<DropdownMenu.Item onSelect={() => addToAll(status)}>
												<PlusIcon /> Add to every list
											</DropdownMenu.Item>
											<DropdownMenu.Separator />
										{/if}
										<DropdownMenu.Sub>
											<DropdownMenu.SubTrigger>Stage</DropdownMenu.SubTrigger>
											<DropdownMenu.SubContent>
												{#each CATEGORY_ORDER as category (category)}
													<DropdownMenu.Item
														disabled={category === status.category}
														onSelect={() =>
															change(status, { category }, 'Could not change the stage.')}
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
												change(
													status,
													{ requires_note: !status.requires_note },
													'Could not change the work note setting.'
												)}
										>
											Require a work note
										</DropdownMenu.CheckboxItem>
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
									onkeydown={(event: KeyboardEvent) => {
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
									Add to all lists
								</Button>
							</form>
						</li>
					{:else if canEdit}
						<li>
							<Button
								variant="ghost"
								size="sm"
								class="w-full justify-start rounded-none text-ink3"
								disabled={workflow.total_lists === 0}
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
	</div>
</SettingsCard>
