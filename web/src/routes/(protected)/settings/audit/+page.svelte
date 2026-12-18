<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import ScrollTextIcon from '@lucide/svelte/icons/scroll-text';
	import type { AuditEventResponse } from '@lavaup/sdk/rest';
	import { untrack } from 'svelte';
	import { toast } from 'svelte-sonner';
	import type { PageProps } from './$types';
	import { goto } from '$app/navigation';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import SettingsPage from '#lib/features/settings/SettingsPage.svelte';
	import {
		actionLabel,
		categoryOf,
		CATEGORY_LABELS,
		detailSummary,
		groupedActions
	} from '#lib/features/settings/audit.js';
	import { shortDateTime } from '#lib/features/settings/integrations.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';

	let { data }: PageProps = $props();

	const api = getAppProvider().api;
	let events = $state<AuditEventResponse[]>(untrack(() => data.events));
	let next = $state<string | null>(untrack(() => data.next));
	let loading = $state(false);

	$effect(() => {
		const [items, cursor] = [data.events, data.next];

		untrack(() => {
			events = items;
			next = cursor;
		});
	});

	const names = $derived(new Map(data.users.map((user) => [user.id, user.name])));
	const groups = $derived(groupedActions(data.actions));
	const action = $derived(data.filters.action ?? 'all');
	const person = $derived(data.filters.user_id ?? 'all');
	const tones: Record<string, string> = {
		people: 'bg-sky-500',
		security: 'bg-red-500',
		spaces: 'bg-violet-500',
		sharing: 'bg-amber-500',
		integrations: 'bg-emerald-500',
		other: 'bg-ink3'
	};

	function filter(key: 'action' | 'user', value: string): void {
		const current = {
			action: data.filters.action ?? 'all',
			user: data.filters.user_id ?? 'all',
			[key]: value
		};
		const query = Object.entries(current)
			.filter(([, item]) => item !== 'all' && item !== '')
			.map(([name, item]) => `${name}=${encodeURIComponent(item)}`)
			.join('&');

		void goto(`?${query}`, { replace: true });
	}

	async function more(): Promise<void> {
		if (next === null) return;
		loading = true;
		try {
			const page = await api.audit.list({ limit: 50, cursor: next, ...data.filters });

			events = [...events, ...page.items];
			next = page.next_cursor;
		} catch (error) {
			toast.error(describeApiError(error, 'Could not load more events.'));
		} finally {
			loading = false;
		}
	}

	const who = (id: string | null | undefined) =>
		id === null || id === undefined ? null : (names.get(id) ?? 'Someone');
</script>

<SettingsPage
	title="Audit log"
	description="Every security-relevant change in the workspace: who did it, when and from where."
>
	<div class="flex flex-col gap-2 sm:flex-row">
		<Select.Root
			type="single"
			value={action}
			onValueChange={(value: string) => filter('action', value)}
		>
			<Select.Trigger class="h-9 sm:w-72">
				{action === 'all' ? 'All actions' : actionLabel(action)}
			</Select.Trigger>
			<Select.Content class="max-h-80">
				<Select.Item value="all" label="All actions">All actions</Select.Item>
				{#each groups as group (group.category)}
					<Select.Group>
						<Select.GroupHeading>{CATEGORY_LABELS[group.category]}</Select.GroupHeading>
						{#each group.actions as option (option)}
							<Select.Item value={option} label={actionLabel(option)}>
								{actionLabel(option)}
							</Select.Item>
						{/each}
					</Select.Group>
				{/each}
			</Select.Content>
		</Select.Root>
		{#if data.users.length > 0}
			<Select.Root
				type="single"
				value={person}
				onValueChange={(value: string) => filter('user', value)}
			>
				<Select.Trigger class="h-9 sm:w-60">
					{person === 'all' ? 'Everyone' : (names.get(person) ?? 'Someone')}
				</Select.Trigger>
				<Select.Content class="max-h-80">
					<Select.Item value="all" label="Everyone">Everyone</Select.Item>
					{#each data.users as user (user.id)}
						<Select.Item value={user.id} label={user.name}>{user.name}</Select.Item>
					{/each}
				</Select.Content>
			</Select.Root>
		{/if}
	</div>

	<Card.Root class="gap-0 overflow-hidden bg-panel py-0 ring-line">
		{#each events as event (event.id)}
			{@const actor = who(event.actor_id)}
			{@const target = who(event.target_user_id)}
			{@const details = detailSummary(event.details)}
			<div class="flex gap-3 border-b border-line2 px-4 py-3 last:border-b-0">
				{#if event.actor_id !== null && event.actor_id !== undefined}
					<UserAvatar userId={event.actor_id} name={actor ?? 'Someone'} size="default" />
				{:else}
					<span
						class="flex size-7 shrink-0 items-center justify-center rounded-full bg-card2 text-[10px] font-semibold text-ink3"
					>
						SYS
					</span>
				{/if}
				<div class="min-w-0 flex-1">
					<p class="text-[13px] text-ink">
						<span class="font-medium">{actor ?? 'System'}</span>
						<span class="text-ink2"> · {actionLabel(event.action)}</span>
						{#if target !== null && event.target_user_id !== event.actor_id}
							<span class="text-ink2"> · {target}</span>
						{/if}
					</p>
					{#if details !== ''}
						<p class="mt-0.5 truncate text-[12px] text-ink3" title={details}>{details}</p>
					{/if}
				</div>
				<div class="flex shrink-0 flex-col items-end gap-1 text-[11.5px] text-ink3">
					<span class="tnum">{shortDateTime(event.occurred_at)}</span>
					<span class="flex items-center gap-1.5">
						<span class={cn('size-1.5 rounded-full', tones[categoryOf(event.action)])}></span>
						{CATEGORY_LABELS[categoryOf(event.action)]}
					</span>
					{#if event.ip_address !== null && event.ip_address !== undefined}
						<span class="hidden font-mono sm:inline">{event.ip_address}</span>
					{/if}
				</div>
			</div>
		{:else}
			<div class="flex flex-col items-center gap-2 px-6 py-14 text-center">
				<ScrollTextIcon class="size-6 text-ink3" />
				<p class="text-[13.5px] font-medium text-ink">No events</p>
				<p class="text-[12.5px] text-ink3">Nothing matches these filters yet.</p>
			</div>
		{/each}
	</Card.Root>

	{#if next !== null}
		<Button variant="outline" class="self-center" disabled={loading} onclick={more}>
			{#if loading}<Spinner />{/if} Load older events
		</Button>
	{/if}
</SettingsPage>
