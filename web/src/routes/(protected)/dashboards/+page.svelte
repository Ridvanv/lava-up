<script lang="ts">
	import EyeIcon from '@lucide/svelte/icons/eye';
	import LayoutDashboardIcon from '@lucide/svelte/icons/layout-dashboard';
	import LockIcon from '@lucide/svelte/icons/lock';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import SearchIcon from '@lucide/svelte/icons/search';
	import UsersIcon from '@lucide/svelte/icons/users';
	import type { DashboardVisibility } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as InputGroup from '#lib/components/ui/input-group/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import * as RadioGroup from '#lib/components/ui/radio-group/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const api = getAppProvider().api;
	let filter = $state('');
	let creating = $state(false);
	let name = $state('');
	let spaceId = $derived(data.spaces[0]?.id ?? '');
	let visibility = $state<DashboardVisibility>('workspace');
	let groupId = $state('');
	let saving = $state(false);

	const space = $derived(data.spaces.find((item) => item.id === spaceId) ?? null);
	const shown = $derived(
		data.dashboards.filter((dashboard) =>
			`${dashboard.name} ${dashboard.spaceName}`.toLowerCase().includes(filter.trim().toLowerCase())
		)
	);
	const VISIBILITY = {
		private: { label: 'Only me', icon: LockIcon },
		workspace: { label: 'Everyone in the space', icon: EyeIcon },
		group: { label: 'Members of one list', icon: UsersIcon }
	} as const;

	async function create(): Promise<void> {
		if (name.trim() === '' || spaceId === '') return;
		if (visibility === 'group' && groupId === '') return;
		saving = true;
		try {
			const dashboard = await api.dashboards.createWorkspacesDashboards(spaceId, {
				name: name.trim(),
				visibility,
				group_id: visibility === 'group' ? groupId : null
			});

			creating = false;
			await goto(resolve('/(protected)/dashboards/[dashboardId]', { dashboardId: dashboard.id }));
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not create the dashboard.'));
		} finally {
			saving = false;
		}
	}

	function openCreate(): void {
		name = '';
		visibility = 'workspace';
		groupId = '';
		creating = true;
	}

	const updated = (iso: string) =>
		new Date(iso).toLocaleDateString(undefined, {
			month: 'short',
			day: 'numeric',
			year: 'numeric'
		});
</script>

<svelte:head><title>Dashboards · Lava Up</title></svelte:head>

<div class="@container mx-auto grid w-full max-w-6xl gap-6 px-8 py-8">
	<header class="flex flex-wrap items-end justify-between gap-4">
		<div class="grid gap-1">
			<h1 class="text-[22px] font-semibold tracking-tight text-ink">Dashboards</h1>
			<p class="text-[13.5px] text-ink2">
				Status, workload, burndown and time at a glance, built from widgets.
			</p>
		</div>
		<div class="flex items-center gap-2">
			<InputGroup.Root class="h-9 w-64">
				<InputGroup.Addon><SearchIcon /></InputGroup.Addon>
				<InputGroup.Input placeholder="Search dashboards" bind:value={filter} />
			</InputGroup.Root>
			<Button onclick={openCreate} disabled={data.spaces.length === 0}>
				<PlusIcon /> New dashboard
			</Button>
		</div>
	</header>

	{#if shown.length === 0}
		<div
			class="grid justify-items-center gap-3 rounded-2xl border border-dashed border-line px-6 py-16 text-center"
		>
			<span class="flex size-12 items-center justify-center rounded-2xl bg-lava/15 text-lava2">
				<LayoutDashboardIcon class="size-6" />
			</span>
			<h2 class="text-[16px] font-semibold text-ink">
				{data.dashboards.length === 0 ? 'No dashboards yet' : 'Nothing matches'}
			</h2>
			<p class="max-w-sm text-[13px] text-ink2">
				Create a dashboard for a space and add widgets for progress, workload, sprint burndown and
				tracked time.
			</p>
			{#if data.dashboards.length === 0}
				<Button onclick={openCreate} disabled={data.spaces.length === 0}>
					<PlusIcon /> New dashboard
				</Button>
			{/if}
		</div>
	{:else}
		<ul class="grid gap-4 @xl:grid-cols-2 @4xl:grid-cols-3">
			{#each shown as dashboard (dashboard.id)}
				{@const Visible = VISIBILITY[dashboard.visibility].icon}
				<li>
					<a
						href={resolve('/(protected)/dashboards/[dashboardId]', { dashboardId: dashboard.id })}
						class="group grid h-full gap-4 rounded-xl border border-line bg-card p-5 transition-colors hover:border-lava/50 hover:bg-card2/60"
					>
						<div class="flex items-start gap-3">
							<span
								class="flex size-10 shrink-0 items-center justify-center rounded-lg bg-lava/12 text-lava2"
							>
								<LayoutDashboardIcon class="size-5" />
							</span>
							<div class="grid min-w-0 gap-0.5">
								<h2 class="truncate text-[14.5px] font-semibold text-ink group-hover:text-lava2">
									{dashboard.name}
								</h2>
								<p class="truncate text-[12.5px] text-ink3">{dashboard.spaceName}</p>
							</div>
						</div>
						<div class="mt-auto flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
							<Badge variant="outline" class="gap-1 font-normal text-ink2">
								<Visible class="size-3" />
								{VISIBILITY[dashboard.visibility].label}
							</Badge>
							<span class="text-[11.5px] text-ink3">Updated {updated(dashboard.updated_at)}</span>
						</div>
					</a>
				</li>
			{/each}
		</ul>
	{/if}
</div>

<Dialog.Root bind:open={creating}>
	<Dialog.Content class="sm:max-w-[480px]">
		<Dialog.Header>
			<Dialog.Title>New dashboard</Dialog.Title>
			<Dialog.Description>Pick the space it reports on and who can see it.</Dialog.Description>
		</Dialog.Header>
		<form
			class="grid gap-4"
			onsubmit={(event: SubmitEvent) => {
				event.preventDefault();
				void create();
			}}
		>
			<div class="grid gap-1.5">
				<Label for="dashboard-name">Name</Label>
				<Input id="dashboard-name" maxlength={100} placeholder="Sprint health" bind:value={name} />
			</div>
			<div class="grid gap-1.5">
				<Label>Space</Label>
				<Select.Root type="single" bind:value={spaceId} onValueChange={() => (groupId = '')}>
					<Select.Trigger class="w-full">{space?.name ?? 'Choose a space'}</Select.Trigger>
					<Select.Content>
						{#each data.spaces as item (item.id)}
							<Select.Item value={item.id}>{item.name}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			<div class="grid gap-2">
				<Label>Visible to</Label>
				<RadioGroup.Root bind:value={visibility} class="gap-1.5">
					{#each Object.entries(VISIBILITY) as [value, option] (value)}
						<Label
							class="flex cursor-pointer items-center gap-3 rounded-lg border border-line px-3 py-2.5 font-normal has-[[data-state=checked]]:border-lava/60 has-[[data-state=checked]]:bg-lava/5"
						>
							<RadioGroup.Item {value} />
							<option.icon class="size-4 text-ink2" />
							<span class="text-[13px] text-ink">{option.label}</span>
						</Label>
					{/each}
				</RadioGroup.Root>
			</div>
			{#if visibility === 'group'}
				<div class="grid gap-1.5">
					<Label>List</Label>
					<Select.Root type="single" bind:value={groupId}>
						<Select.Trigger class="w-full">
							{space?.lists.find((list) => list.id === groupId)?.name ?? 'Choose a list'}
						</Select.Trigger>
						<Select.Content>
							{#each space?.lists ?? [] as list (list.id)}
								<Select.Item value={list.id}>{list.name}</Select.Item>
							{/each}
						</Select.Content>
					</Select.Root>
				</div>
			{/if}
			<Dialog.Footer class="pt-2">
				<Button variant="ghost" type="button" onclick={() => (creating = false)}>Cancel</Button>
				<Button
					type="submit"
					disabled={saving || name.trim() === '' || (visibility === 'group' && groupId === '')}
				>
					{saving ? 'Creating…' : 'Create dashboard'}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
