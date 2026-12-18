<script lang="ts" module>
	import AtSignIcon from '@lucide/svelte/icons/at-sign';
	import CircleCheckBigIcon from '@lucide/svelte/icons/circle-check-big';
	import CircleDotIcon from '@lucide/svelte/icons/circle-dot';
	import ListChecksIcon from '@lucide/svelte/icons/list-checks';
	import MessageSquareIcon from '@lucide/svelte/icons/message-square';
	import RepeatIcon from '@lucide/svelte/icons/repeat';
	import RocketIcon from '@lucide/svelte/icons/rocket';
	import TimerIcon from '@lucide/svelte/icons/timer';
	import UserPlusIcon from '@lucide/svelte/icons/user-plus';
	import ZapIcon from '@lucide/svelte/icons/zap';
	import type { NotificationKind } from '@lavaup/sdk/rest';

	type Icon = typeof AtSignIcon;

	/** Icon and tint per kind, so a glance tells a mention from a status change. */
	const KIND_STYLE: Readonly<Record<NotificationKind, { icon: Icon; tone: string }>> = {
		task_assigned: { icon: UserPlusIcon, tone: 'bg-info text-white' },
		task_status_changed: { icon: CircleDotIcon, tone: 'bg-warn text-black/80' },
		comment_created: { icon: MessageSquareIcon, tone: 'bg-ok text-black/80' },
		mention_created: { icon: AtSignIcon, tone: 'bg-lava text-white' },
		sprint_started: { icon: RocketIcon, tone: 'bg-lava2 text-white' },
		sprint_completed: { icon: CircleCheckBigIcon, tone: 'bg-ok text-black/80' },
		checklist_item_assigned: { icon: ListChecksIcon, tone: 'bg-info text-white' },
		recurring_occurrence_created: { icon: RepeatIcon, tone: 'bg-hover text-ink' },
		timer_reminder: { icon: TimerIcon, tone: 'bg-bad text-white' },
		automation_triggered: { icon: ZapIcon, tone: 'bg-warn text-black/80' }
	};
</script>

<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import type { NotificationResponse } from '@lavaup/sdk/rest';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { mentionParts } from '#lib/features/people/mention-parts.js';
	import { getPresence } from '#lib/features/people/presence.svelte.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import { cn } from '#lib/utils.js';
	import { getNotificationCenter } from './notification-center.svelte';
	import { describeNotification, shortAgo, startsWithActor } from './notification-format';

	type Props = {
		notification: NotificationResponse;
		/** Roomier rows on the notifications page, compact ones in the bell. */
		size?: 'compact' | 'comfortable';
		onOpen?: () => void;
	};
	let { notification, size = 'compact', onOpen }: Props = $props();

	const center = getNotificationCenter();
	const style = $derived(KIND_STYLE[notification.kind]);
	const text = $derived(describeNotification(notification));
	const presence = getPresence();
	const actor = $derived(center.actorName(notification.actor_id ?? null));
	const subject = $derived(
		notification.resource_type === 'sprint'
			? center.sprintName(notification.resource_id) || text.subject
			: text.subject
	);
	const unread = $derived(notification.read_at === null);
	const withActor = $derived(startsWithActor(notification.kind, notification.actor_id ?? null));
	const when = $derived(new Date(notification.created_at));

	function open(): void {
		onOpen?.();
		void center.open(notification);
	}
</script>

<div
	class={cn(
		'group/item relative flex items-start gap-1 rounded-lg transition-colors hover:bg-hover/60',
		unread && 'bg-lava/[0.06]'
	)}
>
	<Button
		variant="ghost"
		class={cn(
			'h-auto min-w-0 flex-1 items-start justify-start gap-3 rounded-lg text-left font-normal whitespace-normal hover:bg-transparent',
			size === 'compact' ? 'px-3 py-2.5' : 'px-4 py-3.5'
		)}
		onclick={open}
	>
		<span class="relative mt-0.5 shrink-0">
			{#if withActor && notification.actor_id}
				<UserAvatar
					userId={notification.actor_id}
					name={actor ?? 'Someone'}
					size="default"
					class="ring-0"
				/>
			{:else}
				<span class={cn('flex size-7 items-center justify-center rounded-full', style.tone)}>
					<style.icon class="size-3.5" />
				</span>
			{/if}
			{#if withActor}
				<span
					class={cn(
						'absolute -right-1 -bottom-1 flex size-4 items-center justify-center rounded-full ring-2 ring-popover',
						style.tone
					)}
				>
					<style.icon class="size-2.5" />
				</span>
			{/if}
		</span>
		<span class="flex min-w-0 flex-1 flex-col gap-1">
			<span class="text-[13px] leading-snug text-ink2">
				{#if withActor && notification.actor_id}<span
						data-mention
						data-user-id={notification.actor_id}
						class="cursor-pointer font-semibold text-ink hover:underline"
					>
						{actor ?? 'Someone'}
					</span>{/if}
				{withActor ? text.action : text.action.charAt(0).toUpperCase() + text.action.slice(1)}
				{#if subject}<span class="font-medium text-ink">{subject}</span>{/if}
			</span>
			{#if notification.body}
				<span class="line-clamp-2 border-l-2 border-line pl-2 text-[12.5px] leading-snug text-ink2">
					{#each mentionParts(notification.body, (id) => center.actorName(id) ?? presence?.get(id)?.display_name ?? null) as part, index (index)}{#if part.kind === 'text'}{part.text}{:else}<span
								data-mention
								data-user-id={part.userId}
								class="cursor-pointer rounded bg-lava/15 px-1 font-medium text-lava2 hover:bg-lava/25"
							>
								@{part.name}
							</span>{/if}{/each}
				</span>
			{/if}
			<time
				class="text-[11.5px] text-ink3 tnum"
				datetime={notification.created_at}
				title={when.toLocaleString()}
			>
				{shortAgo(notification.created_at)}
			</time>
		</span>
	</Button>
	<div class={cn('flex shrink-0 items-center', size === 'compact' ? 'pt-2.5 pr-2' : 'pt-3.5 pr-3')}>
		{#if unread}
			<Tooltip.Root>
				<Tooltip.Trigger>
					{#snippet child({ props })}
						<Button
							{...props}
							variant="ghost"
							size="icon-sm"
							class="relative size-7 text-ink3 hover:text-ink"
							aria-label="Mark read"
							onclick={() => void center.markRead(notification.id)}
						>
							<span
								class="size-2 rounded-full bg-lava2 transition-opacity group-hover/item:opacity-0"
								aria-hidden="true"
							></span>
							<CheckIcon
								class="absolute size-4 opacity-0 transition-opacity group-hover/item:opacity-100"
							/>
						</Button>
					{/snippet}
				</Tooltip.Trigger>
				<Tooltip.Content>Mark read</Tooltip.Content>
			</Tooltip.Root>
		{:else}
			<span class="size-7" aria-hidden="true"></span>
		{/if}
	</div>
</div>
