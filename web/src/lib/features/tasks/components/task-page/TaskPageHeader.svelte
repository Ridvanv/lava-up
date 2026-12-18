<script lang="ts">
	import LinkIcon from '@lucide/svelte/icons/link';
	import XIcon from '@lucide/svelte/icons/x';
	import type { StatusResponse, TaskResponse } from '@lavaup/sdk/rest';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import AutomatePopover from '../automate/AutomatePopover.svelte';
	import TaskShare from './share/TaskShare.svelte';
	import TaskPageMenu from './TaskPageMenu.svelte';

	// The task window's top bar (ClickUp): Space / List / KEY, then Automate, Share (or Copy link for people
	// who cannot share), the ⋯ menu and × to close.
	type Props = {
		task: TaskResponse;
		statuses: readonly StatusResponse[];
		location: { space: { name: string }; list: { name: string } } | null;
		backlogHref: string | null;
	};
	let { task, statuses, location, backlogHref }: Props = $props();

	const user = getUserProvider();

	const leave = () => void goto(backlogHref ?? resolve('/'));

	function copyLink(): void {
		void navigator.clipboard
			.writeText(window.location.href)
			.then(() => toast.success('Link copied'))
			.catch(() => toast.error('Could not copy the link.'));
	}

	function close(): void {
		if (history.length > 1) history.back();
		else leave();
	}
</script>

<header class="flex h-12 items-center gap-3 border-b border-line2 px-4">
	<nav aria-label="Breadcrumb" class="flex min-w-0 items-center gap-1.5 text-[13px] text-ink3">
		{#if location !== null && backlogHref !== null}
			<span
				class="flex size-5 items-center justify-center rounded bg-lava text-[11px] font-semibold text-white"
			>
				{location.space.name.slice(0, 1).toUpperCase()}
			</span>
			<a href={backlogHref} class="truncate hover:text-ink">{location.space.name}</a>
			<span>/</span>
			<span class="truncate text-ink2">{location.list.name}</span>
			<span>/</span>
		{/if}
		<span class="font-medium text-ink2 tnum">{task.key}</span>
	</nav>
	<div class="ml-auto flex items-center gap-1">
		<AutomatePopover
			groupId={task.group_id}
			{statuses}
			taskId={task.id}
			sprintId={task.sprint_id}
			taskKey={task.key}
		/>
		{#if user.can('shares.manage') && task.archived_at === null}
			<TaskShare {task} />
		{:else}
			<Button variant="ghost" size="sm" onclick={copyLink}>
				<LinkIcon class="size-3.5" /> Copy link
			</Button>
		{/if}
		<TaskPageMenu {task} onDeleted={leave} />
		<Button variant="ghost" size="icon" aria-label="Close task" onclick={close}>
			<XIcon class="size-4" />
		</Button>
	</div>
</header>
