<script lang="ts">
	import type { WidgetKind } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { cn } from '#lib/utils.js';
	import { WIDGETS, metaOf } from './widgets';

	export type WidgetList = {
		readonly id: string;
		readonly name: string;
		readonly sprints: readonly { readonly id: string; readonly name: string }[];
	};
	type Props = {
		open: boolean;
		spaceId: string;
		spaceName: string;
		lists: readonly WidgetList[];
		onAdd: (
			kind: WidgetKind,
			title: string,
			configuration: Record<string, unknown>
		) => Promise<void>;
	};
	let { open = $bindable(false), spaceId, spaceName, lists, onAdd }: Props = $props();

	const CHOICES = WIDGETS.filter((meta) => meta.kind !== 'custom_field_summary');
	const SPACE = $derived(`space:${spaceId}`);
	let kind = $state<WidgetKind>('status_breakdown');
	let title = $state('');
	let scope = $state('');
	let groupBy = $state('category');
	let sprintId = $state('');
	let listId = $state('');
	let sort = $state('due_date');
	let limit = $state(10);
	let note = $state('');
	let saving = $state(false);

	const sprints = $derived(
		lists.flatMap((list) => list.sprints.map((sprint) => ({ ...sprint, list: list.name })))
	);
	const scopes = $derived([
		{ value: `space:${spaceId}`, label: `All of ${spaceName}` },
		...lists.map((list) => ({ value: `group:${list.id}`, label: `List · ${list.name}` })),
		...sprints.map((sprint) => ({ value: `sprint:${sprint.id}`, label: `Sprint · ${sprint.name}` }))
	]);
	const ready = $derived.by(() => {
		if (title.trim() === '') return false;
		if (kind === 'sprint_burndown') return sprintId !== '';
		if (kind === 'task_list') return listId !== '';
		if (kind === 'note') return note.trim() !== '';

		return true;
	});

	$effect(() => {
		if (!open) return;
		kind = 'status_breakdown';
		title = metaOf('status_breakdown').label;
		scope = SPACE;
		groupBy = 'category';
		sprintId = sprints[0]?.id ?? '';
		listId = lists[0]?.id ?? '';
		sort = 'due_date';
		limit = 10;
		note = '';
	});

	function pick(next: WidgetKind): void {
		const wasDefault = WIDGETS.some((meta) => meta.label === title) || title.trim() === '';

		kind = next;
		if (wasDefault) title = metaOf(next).label;
		groupBy = next === 'time_tracked' ? 'user' : 'category';
	}

	function scopeConfig(): { kind: string; id: string } {
		const [type, id] = scope.split(':');

		return { kind: type === 'space' ? 'workspace' : (type ?? 'workspace'), id: id ?? spaceId };
	}

	function configuration(): Record<string, unknown> {
		switch (kind) {
			case 'status_breakdown':
				return { scope: scopeConfig(), filters: {}, group_by: groupBy };
			case 'workload':
				return { scope: scopeConfig(), filters: {} };
			case 'time_tracked':
				return { scope: scopeConfig(), filters: {}, group_by: groupBy };
			case 'sprint_burndown':
				return { sprint_id: sprintId };
			case 'task_list':
				return {
					group_id: listId,
					filter: {},
					sort: { kind: sort },
					limit: Math.min(50, Math.max(1, Math.round(limit || 10)))
				};
			default:
				return { markdown: note.trim() };
		}
	}

	async function add(): Promise<void> {
		if (!ready) return;
		saving = true;
		try {
			await onAdd(kind, title.trim(), configuration());
			open = false;
		} finally {
			saving = false;
		}
	}

	const labelOf = (
		items: readonly { value: string; label: string }[],
		value: string,
		fallback: string
	) => items.find((item) => item.value === value)?.label ?? fallback;
	const SORTS = [
		{ value: 'due_date', label: 'Due date' },
		{ value: 'priority', label: 'Priority' },
		{ value: 'start_date', label: 'Start date' },
		{ value: 'created', label: 'Oldest first' },
		{ value: 'position', label: 'List order' }
	];
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="gap-0 p-0 sm:max-w-[760px]">
		<Dialog.Header class="border-b border-line px-6 py-5">
			<Dialog.Title>Add widget</Dialog.Title>
			<Dialog.Description>Pick what to show, then where the numbers come from.</Dialog.Description>
		</Dialog.Header>
		<div class="grid min-h-[380px] grid-cols-[240px_1fr]">
			<div
				class="grid content-start gap-1 border-r border-line p-3"
				role="radiogroup"
				aria-label="Widget type"
			>
				{#each CHOICES as meta (meta.kind)}
					<Button
						variant="ghost"
						role="radio"
						aria-checked={kind === meta.kind}
						class={cn(
							'h-auto w-full flex-col items-start gap-0.5 rounded-lg px-3 py-2 text-left font-normal whitespace-normal',
							kind === meta.kind && 'bg-lava/10 ring-1 ring-lava/40'
						)}
						onclick={() => pick(meta.kind)}
					>
						<span class="text-[13px] font-medium text-ink">{meta.label}</span>
						<span class="text-[11.5px] leading-snug text-ink3">{meta.description}</span>
					</Button>
				{/each}
			</div>
			<form
				class="grid content-start gap-4 p-6"
				onsubmit={(event: SubmitEvent) => {
					event.preventDefault();
					void add();
				}}
			>
				<div class="grid gap-1.5">
					<Label for="widget-title">Title</Label>
					<Input id="widget-title" maxlength={100} bind:value={title} />
				</div>
				{#if kind === 'status_breakdown' || kind === 'workload' || kind === 'time_tracked'}
					<div class="grid gap-1.5">
						<Label>Tasks from</Label>
						<Select.Root type="single" bind:value={scope}>
							<Select.Trigger class="w-full">{labelOf(scopes, scope, 'Choose')}</Select.Trigger>
							<Select.Content class="max-h-72">
								{#each scopes as item (item.value)}
									<Select.Item value={item.value}>{item.label}</Select.Item>
								{/each}
							</Select.Content>
						</Select.Root>
					</div>
				{/if}
				{#if kind === 'status_breakdown'}
					<div class="grid gap-1.5">
						<Label>Group by</Label>
						<Tabs.Root bind:value={groupBy}>
							<Tabs.List>
								<Tabs.Trigger value="category">Stage</Tabs.Trigger>
								<Tabs.Trigger value="status">Status</Tabs.Trigger>
							</Tabs.List>
						</Tabs.Root>
					</div>
				{:else if kind === 'time_tracked'}
					<div class="grid gap-1.5">
						<Label>Group by</Label>
						<Tabs.Root bind:value={groupBy}>
							<Tabs.List>
								<Tabs.Trigger value="user">Person</Tabs.Trigger>
								<Tabs.Trigger value="epic">Epic</Tabs.Trigger>
							</Tabs.List>
						</Tabs.Root>
					</div>
				{:else if kind === 'sprint_burndown'}
					<div class="grid gap-1.5">
						<Label>Sprint</Label>
						<Select.Root type="single" bind:value={sprintId}>
							<Select.Trigger class="w-full">
								{sprints.find((sprint) => sprint.id === sprintId)?.name ?? 'Choose a sprint'}
							</Select.Trigger>
							<Select.Content class="max-h-72">
								{#each sprints as sprint (sprint.id)}
									<Select.Item value={sprint.id} label={sprint.name}>
										{sprint.name} <span class="ml-auto text-[11.5px] text-ink3">{sprint.list}</span>
									</Select.Item>
								{/each}
							</Select.Content>
						</Select.Root>
						{#if sprints.length === 0}<p class="text-[12px] text-ink3">
								This space has no sprints yet.
							</p>{/if}
					</div>
				{:else if kind === 'task_list'}
					<div class="grid gap-1.5">
						<Label>List</Label>
						<Select.Root type="single" bind:value={listId}>
							<Select.Trigger class="w-full">
								{lists.find((list) => list.id === listId)?.name ?? 'Choose a list'}
							</Select.Trigger>
							<Select.Content class="max-h-72">
								{#each lists as list (list.id)}
									<Select.Item value={list.id}>{list.name}</Select.Item>
								{/each}
							</Select.Content>
						</Select.Root>
					</div>
					<div class="grid grid-cols-2 gap-3">
						<div class="grid gap-1.5">
							<Label>Sort by</Label>
							<Select.Root type="single" bind:value={sort}>
								<Select.Trigger class="w-full">{labelOf(SORTS, sort, 'Due date')}</Select.Trigger>
								<Select.Content>
									{#each SORTS as item (item.value)}
										<Select.Item value={item.value}>{item.label}</Select.Item>
									{/each}
								</Select.Content>
							</Select.Root>
						</div>
						<div class="grid gap-1.5">
							<Label for="widget-limit">Show</Label>
							<Input id="widget-limit" type="number" min={1} max={50} bind:value={limit} />
						</div>
					</div>
				{:else if kind === 'note'}
					<div class="grid gap-1.5">
						<Label for="widget-note">Text</Label>
						<Textarea
							id="widget-note"
							rows={6}
							maxlength={10000}
							placeholder="Goals, context or links for this dashboard"
							bind:value={note}
						/>
					</div>
				{/if}
				<div class="mt-auto flex justify-end gap-2 pt-4">
					<Button variant="ghost" type="button" onclick={() => (open = false)}>Cancel</Button>
					<Button type="submit" disabled={!ready || saving}>
						{saving ? 'Adding…' : 'Add widget'}
					</Button>
				</div>
			</form>
		</div>
	</Dialog.Content>
</Dialog.Root>
