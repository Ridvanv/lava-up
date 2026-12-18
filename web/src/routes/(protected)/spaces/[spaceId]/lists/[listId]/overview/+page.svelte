<script lang="ts">
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import FileSpreadsheetIcon from '@lucide/svelte/icons/file-spreadsheet';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import type { CategoryCountsResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import type { PageProps } from './$types';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import { formatSeconds } from '#lib/features/my-work/my-work.js';
	import { saveDownload, share } from '#lib/features/reporting/download.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { formatDay } from '#lib/features/sprints/sprint-list.js';
	import { formatMinutes } from '#lib/features/tasks/time-format.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';

	let { data }: PageProps = $props();

	const api = getAppProvider().api;
	const overview = $derived(data.overview);
	const base = $derived(
		resolve('/(protected)/spaces/[spaceId]/lists/[listId]/overview', {
			spaceId: data.space.id,
			listId: data.list.id
		})
	);
	const query = $derived(data.sprintId === null ? {} : { sprint_id: data.sprintId });
	const sprintLabel = $derived(
		data.sprints.find((sprint) => sprint.id === data.sprintId)?.name ?? 'All sprints and backlog'
	);
	const topSpender = $derived(Math.max(1, ...overview.time.by_user.map((user) => user.seconds)));
	let exporting = $state<'pdf' | 'xlsx' | null>(null);

	const SEGMENTS = [
		{ key: 'completed', label: 'Done', tone: 'bg-emerald-500' },
		{ key: 'active', label: 'In progress', tone: 'bg-lava' },
		{ key: 'not_started', label: 'Not started', tone: 'bg-ink3/40' },
		{ key: 'cancelled', label: 'Cancelled', tone: 'bg-red-400/60' }
	] as const;

	const total = (counts: CategoryCountsResponse) =>
		counts.completed + counts.active + counts.not_started + counts.cancelled;

	async function exportAs(kind: 'pdf' | 'xlsx'): Promise<void> {
		exporting = kind;
		try {
			const file =
				kind === 'pdf'
					? await api.reporting.groupPdf(data.list.id, query)
					: await api.reporting.groupXlsx(data.list.id, query);

			saveDownload(file, `${data.list.key}-overview.${kind}`);
		} catch (error) {
			toast.error(describeApiError(error, 'Could not export the report.'));
		} finally {
			exporting = null;
		}
	}

	function pickSprint(value: string): void {
		void goto(value === 'all' ? base : `${base}?sprint=${value}`);
	}
</script>

<svelte:head><title>{data.list.name} overview · Lava Up</title></svelte:head>

{#snippet progress(title: string, counts: CategoryCountsResponse)}
	{@const all = total(counts)}
	<Card.Root class="border-line bg-card2/60">
		<Card.Header>
			<Card.Description>{title}</Card.Description>
			<Card.Title class="text-[26px] tnum">
				{counts.percent === null ? '—' : `${String(counts.percent)}%`}
			</Card.Title>
			<Card.Action class="text-[12px] text-ink3 tnum">{all} total</Card.Action>
		</Card.Header>
		<Card.Content class="flex flex-col gap-3">
			<div class="flex h-2.5 overflow-hidden rounded-full bg-line2">
				{#each SEGMENTS as segment (segment.key)}
					<div
						class={segment.tone}
						style={`width: ${String(share(counts[segment.key], all))}%`}
					></div>
				{/each}
			</div>
			<ul class="grid grid-cols-2 gap-x-4 gap-y-1 text-[12.5px]">
				{#each SEGMENTS as segment (segment.key)}
					<li class="flex items-center gap-2">
						<span class={`size-2 rounded-full ${segment.tone}`}></span>
						<span class="text-ink2">{segment.label}</span>
						<span class="ml-auto text-ink tnum">{counts[segment.key]}</span>
					</li>
				{/each}
			</ul>
		</Card.Content>
	</Card.Root>
{/snippet}

<div class="mx-auto flex w-full max-w-[1080px] flex-col gap-6 px-4 pt-6 pb-16 sm:px-8">
	<header class="flex flex-wrap items-end justify-between gap-3">
		<div class="flex flex-col gap-1.5">
			<nav aria-label="Breadcrumb" class="flex items-center gap-1 text-[12.5px] text-ink3">
				<a
					class="hover:text-ink"
					href={resolve('/(protected)/spaces/[spaceId]/backlog', { spaceId: data.space.id })}
				>
					{data.space.name}
				</a>
				<ChevronRightIcon class="size-3" />
				<span class="text-ink2">{data.list.name}</span>
			</nav>
			<h1 class="text-[22px] font-semibold text-ink">Overview</h1>
		</div>
		<div class="flex flex-wrap items-center gap-2">
			<Select.Root type="single" value={data.sprintId ?? 'all'} onValueChange={pickSprint}>
				<Select.Trigger class="h-8 w-56">{sprintLabel}</Select.Trigger>
				<Select.Content>
					<Select.Item value="all" label="All sprints and backlog">
						All sprints and backlog
					</Select.Item>
					{#each data.sprints as sprint (sprint.id)}
						<Select.Item value={sprint.id} label={sprint.name}>{sprint.name}</Select.Item>
					{/each}
				</Select.Content>
			</Select.Root>
			<Button
				variant="outline"
				size="sm"
				disabled={exporting !== null}
				onclick={() => void exportAs('pdf')}
			>
				{#if exporting === 'pdf'}<Spinner />{:else}<FileTextIcon />{/if} PDF
			</Button>
			<Button
				variant="outline"
				size="sm"
				disabled={exporting !== null}
				onclick={() => void exportAs('xlsx')}
			>
				{#if exporting === 'xlsx'}<Spinner />{:else}<FileSpreadsheetIcon />{/if} Excel
			</Button>
		</div>
	</header>

	<div class="grid gap-4 md:grid-cols-2">
		{@render progress('Tasks done', overview.progress.tasks)}
		{@render progress('Points done', overview.progress.points)}
	</div>

	<div class="grid gap-4 sm:grid-cols-4">
		{#each [{ label: 'Tasks', value: String(overview.total_tasks) }, { label: 'Unassigned', value: String(overview.unassigned_tasks) }, { label: 'Estimated', value: formatMinutes(overview.time.estimate_minutes) }, { label: 'Tracked', value: formatSeconds(overview.time.spent_seconds) }] as stat (stat.label)}
			<Card.Root size="sm" class="bg-card2/60 px-4 ring-line">
				<div class="text-[12px] text-ink3">{stat.label}</div>
				<div class="text-[20px] font-semibold text-ink tnum">{stat.value}</div>
			</Card.Root>
		{/each}
	</div>

	<div class="grid items-start gap-4 lg:grid-cols-2">
		<Card.Root class="border-line bg-card2/60">
			<Card.Header>
				<Card.Title class="text-[14px]">Time by person</Card.Title>
				<Card.Description>Tracked time on these tasks.</Card.Description>
			</Card.Header>
			<Card.Content>
				{#if overview.time.by_user.length === 0}
					<p class="text-[13px] text-ink3">No time tracked yet.</p>
				{:else}
					<ul class="flex flex-col gap-2.5">
						{#each overview.time.by_user.toSorted((left, right) => right.seconds - left.seconds) as person (person.user_id)}
							<li class="grid grid-cols-[8rem_minmax(0,1fr)_4.5rem] items-center gap-3 text-[13px]">
								<span class="truncate text-ink">{person.user_name}</span>
								<div class="h-2 overflow-hidden rounded-full bg-line2">
									<div
										class="h-full rounded-full bg-lava"
										style={`width: ${String(share(person.seconds, topSpender))}%`}
									></div>
								</div>
								<span class="text-right text-ink2 tnum">{formatSeconds(person.seconds)}</span>
							</li>
						{/each}
					</ul>
				{/if}
			</Card.Content>
		</Card.Root>

		<Card.Root class="border-line bg-card2/60">
			<Card.Header>
				<Card.Title class="text-[14px]">Custom fields</Card.Title>
				<Card.Description>Dropdown counts and number totals.</Card.Description>
			</Card.Header>
			<Card.Content class="flex flex-col gap-3 text-[13px]">
				{#if overview.fields.dropdowns.length === 0 && overview.fields.numbers.length === 0}
					<p class="text-ink3">No dropdown or number fields have values.</p>
				{/if}
				{#each overview.fields.numbers as field (field.field_id)}
					<div class="flex items-center gap-2">
						<span class="text-ink">{field.name}</span>
						<span class="ml-auto text-ink2 tnum">
							Σ {field.sum} · avg {Math.round(field.average * 10) / 10}
						</span>
					</div>
				{/each}
				{#each overview.fields.dropdowns as option (`${option.field_id}:${option.option_id}`)}
					<div class="flex items-center gap-2">
						<span class="text-ink3">{option.field_name}</span>
						<span class="text-ink">{option.option_name}</span>
						<span class="ml-auto text-ink2 tnum">{option.count}</span>
					</div>
				{/each}
			</Card.Content>
		</Card.Root>
	</div>

	<Card.Root class="border-line bg-card2/60">
		<Card.Header>
			<Card.Title class="text-[14px]">Finished sprints</Card.Title>
			<Card.Description>What each closed sprint delivered.</Card.Description>
		</Card.Header>
		<Card.Content>
			{#if overview.sprint_history.length === 0}
				<p class="text-[13px] text-ink3">No sprint has been completed yet.</p>
			{:else}
				<Table.Root>
					<Table.Header>
						<Table.Row>
							<Table.Head>Sprint</Table.Head>
							<Table.Head>Ended</Table.Head>
							<Table.Head class="text-right">Tasks done</Table.Head>
							<Table.Head class="text-right">Points done</Table.Head>
							<Table.Head class="text-right">Moved on</Table.Head>
						</Table.Row>
					</Table.Header>
					<Table.Body>
						{#each overview.sprint_history as sprint (sprint.id)}
							<Table.Row>
								<Table.Cell>
									<a
										class="font-medium text-ink hover:underline"
										href={resolve('/(protected)/sprints/[sprintId]', { sprintId: sprint.id })}
									>
										{sprint.name}
									</a>
								</Table.Cell>
								<Table.Cell class="text-ink2">{formatDay(sprint.end_date)}</Table.Cell>
								<Table.Cell class="text-right tnum">
									{sprint.completion.completed_tasks}/{sprint.completion.total_tasks}
								</Table.Cell>
								<Table.Cell class="text-right tnum">
									{sprint.completion.completed_points}/{sprint.completion.total_points}
								</Table.Cell>
								<Table.Cell class="text-right text-ink3 tnum">
									{sprint.completion.moved_tasks}
								</Table.Cell>
							</Table.Row>
						{/each}
					</Table.Body>
				</Table.Root>
			{/if}
		</Card.Content>
	</Card.Root>
</div>
