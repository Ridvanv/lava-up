<script lang="ts">
	import LockIcon from '@lucide/svelte/icons/lock';
	import LockOpenIcon from '@lucide/svelte/icons/lock-open';
	import { toast } from 'svelte-sonner';
	import { refreshAll } from '$app/navigation';
	import type { GroupMemberResponse } from '@lavaup/sdk/rest';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { describeApiError } from '../describe-error';
	import type { SprintViewState } from '../sprint-view-state.svelte';

	// Lock next to the "Sprint points" header: hide the sprint's points from chosen people. The column
	// stays for them, its values do not. Only whoever set the lock can change or remove it.
	let { view }: { view: SprintViewState } = $props();

	const app = getAppProvider();
	const user = getUserProvider();

	const target = $derived(view.pointLockTarget);
	const lock = $derived(view.pointLock);
	const mine = $derived(lock !== null && lock.locked_by === view.viewerId);
	/** Anyone with sprints.manage may set a lock; only its owner may change it. */
	const editable = $derived(lock === null ? user.can('sprints.manage') : mine);

	let open = $state(false);
	let members = $state<GroupMemberResponse[]>([]);
	let picked = $state<string[]>([]);
	let loading = $state(false);
	let busy = $state(false);

	async function onOpenChange(next: boolean): Promise<void> {
		open = next;
		if (!next || target === null || !editable) return;
		picked = [...(lock?.hidden_from ?? [])];
		loading = true;
		try {
			const page = await app.api.groups.listGroupsMembers(target.groupId, { limit: 100 });

			members = page.items
				.filter((member) => member.status === 'active' && member.user_id !== view.viewerId)
				.sort((left, right) => left.display_name.localeCompare(right.display_name));
		} catch (error) {
			toast.error(describeApiError(error, 'Could not load the people of this list.'));
		} finally {
			loading = false;
		}
	}

	function toggle(userId: string, checked: boolean): void {
		const others = picked.filter((id) => id !== userId);

		picked = checked ? [...others, userId] : others;
	}

	async function run(work: () => Promise<unknown>, done: string): Promise<void> {
		busy = true;
		try {
			await work();
			toast.success(done);
			open = false;
			await refreshAll();
		} catch (error) {
			toast.error(describeApiError(error, 'Could not change who sees the points.'));
		} finally {
			busy = false;
		}
	}

	function save(): void {
		if (target === null) return;
		const { sprintId } = target;

		void run(
			() => app.api.sprints.lockPoints(sprintId, { hidden_from: picked }),
			`Points hidden from ${String(picked.length)} ${picked.length === 1 ? 'person' : 'people'}`
		);
	}

	function unlock(): void {
		if (target === null) return;
		const { sprintId } = target;

		void run(() => app.api.sprints.unlockPoints(sprintId), 'Points visible to everyone');
	}

	const label = $derived(
		lock === null
			? 'Hide sprint points from people'
			: view.pointsHidden
				? `Sprint points hidden from you by ${lock.locked_by_name}`
				: mine
					? `Points hidden from ${String(lock.hidden_from.length)} people: change or unlock`
					: `Points locked by ${lock.locked_by_name}`
	);
</script>

{#if target !== null && (lock !== null || editable)}
	<Popover.Root {open} onOpenChange={(next: boolean) => void onOpenChange(next)}>
		<Popover.Trigger
			class={cn(
				'flex size-6 shrink-0 items-center justify-center rounded-md text-ink3 outline-none hover:bg-hover hover:text-ink focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-hover',
				lock === null && 'opacity-0 group-hover/header:opacity-100 focus-visible:opacity-100',
				lock !== null && 'text-lava2'
			)}
			aria-label={label}
			title={label}
		>
			{#if lock === null}<LockOpenIcon class="size-3.5" />{:else}<LockIcon class="size-3.5" />{/if}
		</Popover.Trigger>
		<Popover.Content align="start" class="grid w-72 gap-3 p-3">
			{#if !editable}
				<p class="text-[12.5px] text-ink2">
					{#if view.pointsHidden}
						{lock?.locked_by_name} hid this sprint's points from you.
					{:else}
						{lock?.locked_by_name} hid this sprint's points from
						{lock?.hidden_from.length} people. Only they can unlock them.
					{/if}
				</p>
			{:else}
				<div>
					<h3 class="text-[13px] font-semibold text-ink">Hide sprint points</h3>
					<p class="text-[12px] text-ink3">
						The people you pick still see the column, but not its values. Only you can unlock it.
					</p>
				</div>
				<div class="-mx-1 grid max-h-64 gap-0.5 overflow-y-auto">
					{#if loading}
						<p class="px-1 py-2 text-[12.5px] text-ink3">Loading people…</p>
					{:else}
						{#each members as member (member.user_id)}
							<label
								class="flex cursor-pointer items-center gap-2 rounded-md px-1 py-1 text-[13px] hover:bg-hover"
							>
								<Checkbox
									checked={picked.includes(member.user_id)}
									onCheckedChange={(checked: boolean) => toggle(member.user_id, checked)}
								/>
								<UserAvatar userId={member.user_id} name={member.display_name} size="sm" />
								<span class="truncate text-ink">{member.display_name}</span>
							</label>
						{:else}
							<p class="px-1 py-2 text-[12.5px] text-ink3">No one else is in this list.</p>
						{/each}
					{/if}
				</div>
				<div class="flex items-center justify-end gap-2">
					{#if lock !== null}
						<Button variant="ghost" size="sm" disabled={busy} onclick={unlock}>
							<LockOpenIcon /> Unlock
						</Button>
					{/if}
					<Button size="sm" disabled={busy || picked.length === 0} onclick={save}>
						<LockIcon />
						{lock === null ? 'Hide points' : 'Save'}
					</Button>
				</div>
			{/if}
		</Popover.Content>
	</Popover.Root>
{/if}
