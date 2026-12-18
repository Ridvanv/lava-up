<script lang="ts">
	import BellIcon from '@lucide/svelte/icons/bell';
	import BellOffIcon from '@lucide/svelte/icons/bell-off';
	import type { WatcherResponse } from '@lavaup/sdk/rest';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { getTaskActions } from '../../../task-actions.svelte';
	import { saveThenRefresh } from '../save-then-refresh';

	// Watchers (ClickUp's bell with a count): who gets notified about this task; watch or stop watching.
	type Props = { taskId: string; groupId: string; watchers: readonly WatcherResponse[] };
	let { taskId, groupId, watchers }: Props = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	const watching = $derived(watchers.some((watcher) => watcher.user_id === user.me?.id));
	let busy = $state(false);
	const actions = getTaskActions();
	/** Only people in the task's list can watch it (backend rule); unknown until the members load. */
	const outsider = $derived(
		actions.members[groupId] !== undefined &&
			!(actions.members[groupId] ?? []).some((member) => member.user_id === user.me?.id)
	);

	async function toggle(): Promise<void> {
		busy = true;
		await saveThenRefresh(
			() => (watching ? app.api.tasks.unwatch(taskId) : app.api.tasks.watch(taskId)),
			watching ? 'Could not stop watching.' : 'Could not watch the task.'
		);
		busy = false;
	}
</script>

<Popover.Root>
	<Popover.Trigger
		class={cn(
			'flex h-7 items-center gap-1 rounded-md px-1.5 text-[12px] text-ink3 tnum hover:bg-hover hover:text-ink data-[state=open]:bg-hover',
			watching && 'text-lava2'
		)}
		aria-label={`${String(watchers.length)} watchers`}
	>
		<BellIcon class="size-3.5" />{watchers.length}
	</Popover.Trigger>
	<Popover.Content align="end" class="w-60 p-2">
		<p class="px-1 pb-1.5 text-[11.5px] tracking-[0.04em] text-ink3 uppercase">Watchers</p>
		<ul class="grid max-h-56 gap-0.5 overflow-y-auto">
			{#each watchers as watcher (watcher.user_id)}
				<li class="flex h-8 items-center gap-2 px-1 text-[13px] text-ink">
					<UserAvatar userId={watcher.user_id} name={watcher.display_name} />
					<span class="truncate">{watcher.display_name}</span>
				</li>
			{:else}
				<li class="px-1 py-2 text-[12.5px] text-ink3">Nobody is watching yet.</li>
			{/each}
		</ul>
		<Button
			variant={watching ? 'secondary' : 'default'}
			size="sm"
			class="mt-2 w-full"
			disabled={busy || (outsider && !watching)}
			onclick={() => void toggle()}
		>
			{#if watching}<BellOffIcon /> Stop watching{:else}<BellIcon /> Watch{/if}
		</Button>
		{#if outsider && !watching}
			<p class="mt-1.5 px-1 text-[11.5px] text-ink3">Only people in this list can watch it.</p>
		{/if}
	</Popover.Content>
</Popover.Root>
