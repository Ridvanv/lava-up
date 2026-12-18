<script lang="ts">
	import ArchiveIcon from '@lucide/svelte/icons/archive';
	import ArchiveRestoreIcon from '@lucide/svelte/icons/archive-restore';
	import CopyIcon from '@lucide/svelte/icons/copy';
	import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
	import LayoutTemplateIcon from '@lucide/svelte/icons/layout-template';
	import ListChecksIcon from '@lucide/svelte/icons/list-checks';
	import ListTodoIcon from '@lucide/svelte/icons/list-todo';
	import PencilIcon from '@lucide/svelte/icons/pencil';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import SearchIcon from '@lucide/svelte/icons/search';
	import type { TemplateKind, TemplateResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import type { PageProps } from './$types';
	import { goto, invalidate } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import * as InputGroup from '#lib/components/ui/input-group/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import SettingsPage from '#lib/features/settings/SettingsPage.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import TemplateBuilder from '#lib/features/templates/TemplateBuilder.svelte';
	import {
		KINDS,
		KIND_LABEL,
		itemsOf,
		matchesTemplate
	} from '#lib/features/templates/templates.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';

	let { data }: PageProps = $props();

	const api = getAppProvider().api;
	const reload = () => invalidate('settings:templates');

	let tab = $state<'all' | TemplateKind | 'archived'>('all');
	let query = $state('');
	let space = $state('all');
	let builderOpen = $state(false);
	let editing = $state<TemplateResponse | null>(null);
	let copyOf = $state<TemplateResponse | null>(null);
	let using = $state<string | null>(null);

	const spaces = $derived(data.perSpace.map((group) => group.space));
	const spaceName = $derived(new Map(spaces.map((item) => [item.id, item.name] as const)));
	const active = $derived(data.perSpace.flatMap((group) => group.templates));
	const archived = $derived(data.perSpace.flatMap((group) => group.archived));
	const kinds = $derived(KINDS.filter((kind) => active.some((template) => template.kind === kind)));
	const shown = $derived(
		(tab === 'archived' ? archived : active)
			.filter((template) => tab === 'all' || tab === 'archived' || template.kind === tab)
			.filter((template) => space === 'all' || template.workspace_id === space)
			.filter((template) => matchesTemplate(template, query))
			.toSorted((left, right) => right.updated_at.localeCompare(left.updated_at))
	);

	/** Templates grouped by their space, in the space order of the sidebar. */
	const groups = $derived(
		spaces
			.map((item) => ({
				id: item.id,
				name: item.name,
				templates: shown.filter((template) => template.workspace_id === item.id)
			}))
			.filter((group) => group.templates.length > 0)
	);
	const PREVIEW = 3;
	const shortDate = (iso: string) =>
		new Date(iso).toLocaleDateString(undefined, { day: 'numeric', month: 'short' });

	function openBuilder(
		template: TemplateResponse | null,
		copy: TemplateResponse | null = null
	): void {
		editing = template;
		copyOf = copy;
		builderOpen = true;
	}

	async function use(template: TemplateResponse): Promise<void> {
		using = template.id;
		try {
			await api.templates.instantiate(template.id, {});
			toast.success(
				`List “${template.name}” created in ${spaceName.get(template.workspace_id) ?? 'the space'}`,
				{
					action: {
						label: 'Open My Work',
						onClick: () => void goto(resolve('/(protected)/dashboard'))
					}
				}
			);
		} catch (error) {
			toast.error(describeApiError(error, 'Could not use the template.'));
		} finally {
			using = null;
		}
	}

	async function archive(template: TemplateResponse): Promise<void> {
		try {
			await api.templates.archive(template.id);
			toast.success(`${template.name} archived`);
			await reload();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not archive the template.'));
		}
	}

	async function restore(template: TemplateResponse): Promise<void> {
		try {
			await api.templates.restore(template.id);
			toast.success(`${template.name} restored`);
			await reload();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not restore the template.'));
		}
	}
</script>

<svelte:head><title>Templates · Settings · Lava Up</title></svelte:head>

<SettingsPage
	title="Template Center"
	description="Reusable starting points for your spaces. Use a template to create a ready-made to-do list in one click."
>
	{#snippet actions()}
		<Button size="sm" disabled={spaces.length === 0} onclick={() => openBuilder(null)}>
			<PlusIcon /> New template
		</Button>
	{/snippet}

	<Tabs.Root bind:value={tab} class="gap-4">
		<div class="flex flex-wrap items-center gap-3">
			<Tabs.List>
				<Tabs.Trigger value="all" class="gap-1.5">
					All <span class="text-ink3 tnum">{active.length}</span>
				</Tabs.Trigger>
				{#each kinds as kind (kind)}
					<Tabs.Trigger value={kind} class="gap-1.5">
						{KIND_LABEL[kind]}
						<span class="text-ink3 tnum">
							{active.filter((template) => template.kind === kind).length}
						</span>
					</Tabs.Trigger>
				{/each}
				{#if archived.length > 0}
					<Tabs.Trigger value="archived" class="gap-1.5">
						Archived <span class="text-ink3 tnum">{archived.length}</span>
					</Tabs.Trigger>
				{/if}
			</Tabs.List>
			<div class="ml-auto flex items-center gap-2">
				<InputGroup.Root class="h-8 w-60">
					<InputGroup.Addon><SearchIcon /></InputGroup.Addon>
					<InputGroup.Input bind:value={query} placeholder="Search templates" />
				</InputGroup.Root>
				<Select.Root type="single" bind:value={space}>
					<Select.Trigger class="h-8 w-44">
						{space === 'all' ? 'All spaces' : (spaceName.get(space) ?? 'Space')}
					</Select.Trigger>
					<Select.Content>
						<Select.Item value="all" label="All spaces">All spaces</Select.Item>
						{#each spaces as item (item.id)}
							<Select.Item value={item.id} label={item.name}>{item.name}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
		</div>

		{#if shown.length === 0}
			<Card.Root
				class="items-center gap-3 border-dashed bg-transparent py-12 text-center ring-line"
			>
				<span class="flex size-11 items-center justify-center rounded-xl bg-lava/15 text-lava2">
					<LayoutTemplateIcon class="size-5" />
				</span>
				{#if active.length === 0 && tab !== 'archived'}
					<div>
						<p class="text-[14px] font-semibold text-ink">No templates yet</p>
						<p class="mt-1 max-w-sm text-[13px] text-ink3">
							Build one here, or save any to-do list as a template from My Work.
						</p>
					</div>
					<Button size="sm" disabled={spaces.length === 0} onclick={() => openBuilder(null)}>
						<PlusIcon /> New template
					</Button>
				{:else}
					<p class="text-[13px] text-ink3">No templates match these filters.</p>
				{/if}
			</Card.Root>
		{:else}
			<div class="flex flex-col gap-8">
				{#each groups as group (group.id)}
					<section class="flex flex-col gap-3" aria-label={group.name}>
						{#if groups.length > 1 || space === 'all'}
							<h2 class="flex items-baseline gap-2 text-[13px] font-semibold text-ink">
								{group.name}
								<span class="text-[12px] font-normal text-ink3 tnum">{group.templates.length}</span>
							</h2>
						{/if}
						<div class="grid grid-cols-[repeat(auto-fill,minmax(260px,1fr))] gap-3">
							{#each group.templates as template (template.id)}
								{@render card(template)}
							{/each}
						</div>
					</section>
				{/each}
			</div>
		{/if}
	</Tabs.Root>
</SettingsPage>

{#snippet card(template: TemplateResponse)}
	{@const items = itemsOf(template.payload)}
	<article
		class="group/card relative flex flex-col rounded-xl border border-line2 bg-card2/40 p-4 transition-colors hover:border-line hover:bg-card2/70"
	>
		<header class="flex items-start gap-3">
			<span
				class="flex size-8 shrink-0 items-center justify-center rounded-lg bg-lava/12 text-lava2"
			>
				{#if template.kind === 'todo_list'}<ListTodoIcon class="size-4" />{:else}<ListChecksIcon
						class="size-4"
					/>{/if}
			</span>
			<div class="min-w-0 flex-1">
				<h3 class="truncate text-[14px] font-semibold text-ink" title={template.name}>
					{template.name}
				</h3>
				<p class="mt-0.5 text-[12px] text-ink3">
					{KIND_LABEL[template.kind]} · {items.length}
					{items.length === 1 ? 'item' : 'items'}
				</p>
			</div>
			<DropdownMenu.Root>
				<DropdownMenu.Trigger>
					{#snippet child({ props })}
						<Button
							{...props}
							variant="ghost"
							size="icon-xs"
							class="-mt-0.5 -mr-1 text-ink3 opacity-0 group-hover/card:opacity-100 focus-visible:opacity-100 data-[state=open]:opacity-100"
							aria-label={`More for ${template.name}`}
						>
							<EllipsisIcon />
						</Button>
					{/snippet}
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align="end">
					{#if tab === 'archived'}
						<DropdownMenu.Item onSelect={() => void restore(template)}>
							<ArchiveRestoreIcon /> Restore
						</DropdownMenu.Item>
					{:else}
						{#if template.kind === 'todo_list'}
							<DropdownMenu.Item onSelect={() => openBuilder(template)}>
								<PencilIcon /> Edit
							</DropdownMenu.Item>
							<DropdownMenu.Item onSelect={() => openBuilder(null, template)}>
								<CopyIcon /> Duplicate
							</DropdownMenu.Item>
							<DropdownMenu.Separator />
						{/if}
						<DropdownMenu.Item onSelect={() => void archive(template)}>
							<ArchiveIcon /> Archive
						</DropdownMenu.Item>
					{/if}
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</header>

		{#if template.description !== null}
			<p class="mt-3 line-clamp-2 text-[13px] leading-snug text-ink2">{template.description}</p>
		{/if}

		<ul class="mt-3 flex flex-col gap-1.5">
			{#each items.slice(0, PREVIEW) as text, index (index)}
				<li class="flex items-center gap-2 text-[12.5px] text-ink3">
					<span class="size-3 shrink-0 rounded-[4px] border border-line" aria-hidden="true"></span>
					<span class="truncate">{text}</span>
				</li>
			{:else}
				<li class="text-[12.5px] text-ink3">No items yet</li>
			{/each}
			{#if items.length > PREVIEW}
				<li class="pl-5 text-[12px] text-ink3">and {items.length - PREVIEW} more</li>
			{/if}
		</ul>

		<footer class="mt-auto flex items-center gap-2 pt-4">
			<span class="truncate text-[11.5px] text-ink3">Updated {shortDate(template.updated_at)}</span>
			{#if tab === 'archived'}
				<Button
					variant="outline"
					size="sm"
					class="ml-auto h-7"
					onclick={() => void restore(template)}
				>
					<ArchiveRestoreIcon /> Restore
				</Button>
			{:else if template.kind === 'todo_list'}
				<Button
					variant="outline"
					size="sm"
					class="ml-auto h-7 group-hover/card:border-lava group-hover/card:bg-lava group-hover/card:text-white"
					disabled={using === template.id}
					onclick={() => void use(template)}
				>
					Use template
				</Button>
			{/if}
		</footer>
	</article>
{/snippet}

<TemplateBuilder
	bind:open={builderOpen}
	{spaces}
	template={editing}
	{copyOf}
	defaultSpaceId={space === 'all' ? (spaces[0]?.id ?? '') : space}
	onSaved={reload}
/>
