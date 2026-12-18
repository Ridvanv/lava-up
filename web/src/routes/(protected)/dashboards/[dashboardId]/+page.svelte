<script lang="ts">
	import MoveHorizontalIcon from '@lucide/svelte/icons/move-horizontal';
	import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
	import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
	import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
	import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
	import LayoutDashboardIcon from '@lucide/svelte/icons/layout-dashboard';
	import PencilIcon from '@lucide/svelte/icons/pencil';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import RefreshCwIcon from '@lucide/svelte/icons/refresh-cw';
	import RulerIcon from '@lucide/svelte/icons/ruler';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import type { WidgetKind, WidgetLayout, WidgetResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { goto, invalidate } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import AddWidgetDialog from '#lib/features/dashboards/AddWidgetDialog.svelte';
	import WidgetView from '#lib/features/dashboards/WidgetView.svelte';
	import { metaOf, nextLayout, readingOrder, reflow } from '#lib/features/dashboards/widgets.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const api = getAppProvider().api;
	const user = getUserProvider();
	const ROW = 76;
	let adding = $state(false);
	let renaming = $state<{ id: string | null; title: string } | null>(null);
	let refreshing = $state(false);

	const widgets = $derived(readingOrder(data.dashboard.widgets));
	const dataById = $derived(new Map(data.widgetData.map((item) => [item.widget_id, item.data])));
	const canEdit = $derived(
		data.dashboard.owner_id === user.me?.id || user.can('workspaces.manage')
	);
	const rows = $derived(
		Math.max(1, ...widgets.map((widget) => widget.layout.y + widget.layout.height))
	);

	async function run(task: () => Promise<unknown>, failure: string): Promise<void> {
		try {
			await task();
			await invalidate('dashboard');
		} catch (error: unknown) {
			toast.error(describeApiError(error, failure));
		}
	}

	async function add(
		kind: WidgetKind,
		title: string,
		configuration: Record<string, unknown>
	): Promise<void> {
		const meta = metaOf(kind);

		await run(
			() =>
				api.dashboards.createDashboardsWidgets(data.dashboard.id, {
					kind,
					title,
					configuration,
					layout: nextLayout(widgets, meta.width, meta.height)
				}),
			'Could not add the widget.'
		);
	}

	async function saveLayout(placed: { id: string; layout: WidgetLayout }[]): Promise<void> {
		await run(
			() =>
				api.dashboards.layout(data.dashboard.id, {
					widgets: placed.map((item) => ({ id: item.id, ...item.layout }))
				}),
			'Could not move the widget.'
		);
	}

	async function resize(widget: WidgetResponse, height: number): Promise<void> {
		await run(
			() =>
				api.dashboards.updateWidgets(widget.id, {
					configuration: widget.configuration,
					layout: { ...widget.layout, height }
				}),
			'Could not resize the widget.'
		);
	}

	async function remove(widget: WidgetResponse): Promise<void> {
		await run(() => api.dashboards.deleteWidgets(widget.id), 'Could not remove the widget.');
	}

	async function rename(): Promise<void> {
		if (renaming === null || renaming.title.trim() === '') return;
		const { id, title } = renaming;
		const widget = widgets.find((item) => item.id === id);

		renaming = null;
		if (id === null) {
			await run(
				() => api.dashboards.updateDashboards(data.dashboard.id, { name: title.trim() }),
				'Could not rename the dashboard.'
			);
		} else if (widget !== undefined) {
			await run(
				() =>
					api.dashboards.updateWidgets(widget.id, {
						configuration: widget.configuration,
						title: title.trim()
					}),
				'Could not rename the widget.'
			);
		}
	}

	async function archive(): Promise<void> {
		try {
			await api.dashboards.archive(data.dashboard.id);
			toast.success('Dashboard archived');
			await goto(resolve('/(protected)/dashboards'));
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not archive the dashboard.'));
		}
	}

	async function refresh(): Promise<void> {
		refreshing = true;
		await invalidate('dashboard');
		refreshing = false;
	}

	const WIDTHS = [
		{ width: 4, label: 'Third' },
		{ width: 6, label: 'Half' },
		{ width: 8, label: 'Two thirds' },
		{ width: 12, label: 'Full width' }
	];
</script>

<svelte:head><title>{data.dashboard.name} · Dashboards · Lava Up</title></svelte:head>

<div class="grid w-full gap-6 px-8 py-6">
	<header class="flex flex-wrap items-center gap-3">
		<Button
			variant="ghost"
			size="icon-sm"
			aria-label="All dashboards"
			href={resolve('/(protected)/dashboards')}
		>
			<ChevronLeftIcon />
		</Button>
		<span class="flex size-9 items-center justify-center rounded-lg bg-lava/12 text-lava2">
			<LayoutDashboardIcon class="size-[18px]" />
		</span>
		<div class="grid min-w-0 flex-1">
			<h1 class="truncate text-[19px] font-semibold tracking-tight text-ink">
				{data.dashboard.name}
			</h1>
			<p class="text-[12.5px] text-ink3">
				{data.spaceName} · {widgets.length}
				{widgets.length === 1 ? 'widget' : 'widgets'}
			</p>
		</div>
		<Button variant="outline" size="sm" onclick={() => void refresh()} disabled={refreshing}>
			<RefreshCwIcon class={refreshing ? 'animate-spin' : ''} /> Refresh
		</Button>
		{#if canEdit}
			<Button size="sm" onclick={() => (adding = true)}><PlusIcon /> Add widget</Button>
			<DropdownMenu.Root>
				<DropdownMenu.Trigger>
					{#snippet child({ props })}
						<Button {...props} variant="ghost" size="icon-sm" aria-label="Dashboard actions">
							<EllipsisIcon />
						</Button>
					{/snippet}
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align="end" class="w-48">
					<DropdownMenu.Item onSelect={() => (renaming = { id: null, title: data.dashboard.name })}>
						<PencilIcon /> Rename
					</DropdownMenu.Item>
					<DropdownMenu.Separator />
					<DropdownMenu.Item variant="destructive" onSelect={() => void archive()}>
						<Trash2Icon /> Archive dashboard
					</DropdownMenu.Item>
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		{/if}
	</header>

	{#if widgets.length === 0}
		<div
			class="grid justify-items-center gap-3 rounded-2xl border border-dashed border-line px-6 py-20 text-center"
		>
			<span class="flex size-12 items-center justify-center rounded-2xl bg-lava/15 text-lava2">
				<LayoutDashboardIcon class="size-6" />
			</span>
			<h2 class="text-[16px] font-semibold text-ink">This dashboard is empty</h2>
			<p class="max-w-sm text-[13px] text-ink2">
				Add widgets for progress, workload, sprint burndown, tracked time, task lists or notes.
			</p>
			{#if canEdit}<Button onclick={() => (adding = true)}><PlusIcon /> Add widget</Button>{/if}
		</div>
	{:else}
		<div class="grid grid-cols-12 gap-4" style:grid-template-rows="repeat({rows}, {ROW}px)">
			{#each widgets as widget, index (widget.id)}
				{@const widgetData = dataById.get(widget.id)}
				<section
					class="group/widget flex min-h-0 flex-col overflow-hidden rounded-xl border border-line bg-card"
					style:grid-column="{widget.layout.x + 1} / span {widget.layout.width}"
					style:grid-row="{widget.layout.y + 1} / span {widget.layout.height}"
					aria-label={widget.title}
				>
					<header class="flex items-center gap-2 border-b border-line/70 px-4 py-2.5">
						<h2 class="min-w-0 flex-1 truncate text-[13px] font-semibold text-ink">
							{widget.title}
						</h2>
						{#if canEdit}
							<DropdownMenu.Root>
								<DropdownMenu.Trigger>
									{#snippet child({ props })}
										<Button
											{...props}
											variant="ghost"
											size="icon-xs"
											class="opacity-0 group-hover/widget:opacity-100 focus-visible:opacity-100 data-[state=open]:opacity-100"
											aria-label="Widget actions"
										>
											<EllipsisIcon />
										</Button>
									{/snippet}
								</DropdownMenu.Trigger>
								<DropdownMenu.Content align="end" class="w-48">
									<DropdownMenu.Item
										onSelect={() => (renaming = { id: widget.id, title: widget.title })}
									>
										<PencilIcon /> Rename
									</DropdownMenu.Item>
									<DropdownMenu.Item
										disabled={index === 0}
										onSelect={() => void saveLayout(reflow(widgets, { id: widget.id, move: -1 }))}
									>
										<ArrowUpIcon /> Move earlier
									</DropdownMenu.Item>
									<DropdownMenu.Item
										disabled={index === widgets.length - 1}
										onSelect={() => void saveLayout(reflow(widgets, { id: widget.id, move: 1 }))}
									>
										<ArrowDownIcon /> Move later
									</DropdownMenu.Item>
									<DropdownMenu.Sub>
										<DropdownMenu.SubTrigger><MoveHorizontalIcon /> Width</DropdownMenu.SubTrigger>
										<DropdownMenu.SubContent class="w-40">
											{#each WIDTHS as option (option.width)}
												<DropdownMenu.CheckboxItem
													checked={widget.layout.width === option.width}
													onSelect={() =>
														void saveLayout(
															reflow(widgets, { id: widget.id, width: option.width })
														)}
												>
													{option.label}
												</DropdownMenu.CheckboxItem>
											{/each}
										</DropdownMenu.SubContent>
									</DropdownMenu.Sub>
									<DropdownMenu.Sub>
										<DropdownMenu.SubTrigger><RulerIcon /> Height</DropdownMenu.SubTrigger>
										<DropdownMenu.SubContent class="w-40">
											{#each [2, 3, 4, 5, 6, 8] as height (height)}
												<DropdownMenu.CheckboxItem
													checked={widget.layout.height === height}
													onSelect={() => void resize(widget, height)}
												>
													{height} rows
												</DropdownMenu.CheckboxItem>
											{/each}
										</DropdownMenu.SubContent>
									</DropdownMenu.Sub>
									<DropdownMenu.Separator />
									<DropdownMenu.Item variant="destructive" onSelect={() => void remove(widget)}>
										<Trash2Icon /> Remove
									</DropdownMenu.Item>
								</DropdownMenu.Content>
							</DropdownMenu.Root>
						{/if}
					</header>
					<div class="@container min-h-0 flex-1 overflow-y-auto px-4 py-3.5">
						{#if widgetData === undefined}
							<p class="text-[12.5px] text-ink3">
								This widget could not be loaded. Its list or sprint may have been removed.
							</p>
						{:else}
							<WidgetView data={widgetData} />
						{/if}
					</div>
				</section>
			{/each}
		</div>
	{/if}
</div>

<AddWidgetDialog
	bind:open={adding}
	spaceId={data.dashboard.workspace_id}
	spaceName={data.spaceName}
	lists={data.lists}
	onAdd={add}
/>

<Dialog.Root
	open={renaming !== null}
	onOpenChange={(open: boolean) => {
		if (!open) renaming = null;
	}}
>
	<Dialog.Content class="sm:max-w-[420px]">
		<Dialog.Header>
			<Dialog.Title>{renaming?.id === null ? 'Rename dashboard' : 'Rename widget'}</Dialog.Title>
		</Dialog.Header>
		{#if renaming !== null}
			<form
				class="grid gap-4"
				onsubmit={(event: SubmitEvent) => {
					event.preventDefault();
					void rename();
				}}
			>
				<div class="grid gap-1.5">
					<Label for="rename-input">Name</Label>
					<Input id="rename-input" maxlength={100} bind:value={renaming.title} />
				</div>
				<Dialog.Footer>
					<Button variant="ghost" type="button" onclick={() => (renaming = null)}>Cancel</Button>
					<Button type="submit" disabled={renaming.title.trim() === ''}>Save</Button>
				</Dialog.Footer>
			</form>
		{/if}
	</Dialog.Content>
</Dialog.Root>
