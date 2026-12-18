<script lang="ts">
	import UserPlusIcon from '@lucide/svelte/icons/user-plus';
	import XIcon from '@lucide/svelte/icons/x';
	import type { UserResponse, WorkspaceMemberResponse, WorkspaceRole } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Command from '#lib/components/ui/command/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import SettingsCard from '../SettingsCard.svelte';
	import { ROLE_LABELS } from '../members';
	import { roleLabel, SPACE_ROLES } from './space-settings';

	type Props = {
		id: string;
		members: readonly WorkspaceMemberResponse[];
		candidates: readonly UserResponse[];
		myId: string | null;
		onSaved: () => Promise<void>;
	};
	let { id, members, candidates, myId, onSaved }: Props = $props();

	const api = getAppProvider().api;
	let adding = $state(false);
	let busy = $state<string | null>(null);

	async function act(userId: string, work: () => Promise<unknown>, done: string): Promise<void> {
		busy = userId;
		try {
			await work();
			await onSaved();
			toast.success(done);
		} catch (error) {
			toast.error(describeApiError(error, 'That did not work. Try again.'));
		} finally {
			busy = null;
		}
	}

	function setRole(member: WorkspaceMemberResponse, value: string): void {
		const role = SPACE_ROLES.find((item) => item.role === value)?.role;

		if (role === undefined || role === member.workspace_role) return;
		void act(
			member.user_id,
			() =>
				api.workspaces.putRole(id, member.user_id, {
					workspace_role: role satisfies WorkspaceRole
				}),
			`${member.display_name}: ${roleLabel(role).toLowerCase()}`
		);
	}

	function add(user: UserResponse): void {
		adding = false;
		void act(user.id, () => api.workspaces.add(id, user.id), `${user.display_name} added`);
	}
</script>

<SettingsCard
	title="Members"
	description="Who can open this space. A space role can only narrow what someone's workspace role allows; admins can open every space."
>
	{#snippet aside()}
		{#if candidates.length > 0}
			<Popover.Root bind:open={adding}>
				<Popover.Trigger>
					{#snippet child({ props })}
						<Button {...props} size="sm" variant="outline" class="gap-1.5">
							<UserPlusIcon class="size-3.5" /> Add member
						</Button>
					{/snippet}
				</Popover.Trigger>
				<Popover.Content align="end" class="w-72 p-0">
					<Command.Root>
						<Command.Input placeholder="Search people" />
						<Command.List>
							<Command.Empty>No one left to add.</Command.Empty>
							{#each candidates as user (user.id)}
								<Command.Item value="{user.display_name} {user.email}" onSelect={() => add(user)}>
									<UserAvatar userId={user.id} name={user.display_name} size="xs" />
									<span class="truncate">{user.display_name}</span>
									<span class="ml-auto truncate text-[11.5px] text-ink3">{user.email}</span>
								</Command.Item>
							{/each}
						</Command.List>
					</Command.Root>
				</Popover.Content>
			</Popover.Root>
		{/if}
	{/snippet}

	{#if members.length === 0}
		<p class="py-4 text-center text-[13px] text-ink3">No members yet.</p>
	{:else}
		<ul class="flex flex-col divide-y divide-line2">
			{#each members as member (member.user_id)}
				<li class="flex items-center gap-3 py-2.5 first:pt-0 last:pb-0">
					<UserAvatar userId={member.user_id} name={member.display_name} size="default" />
					<div class="min-w-0 flex-1">
						<p class="truncate text-[13px] font-medium text-ink">{member.display_name}</p>
						<p class="truncate text-[12px] text-ink3">
							{ROLE_LABELS[member.role]} · {member.email}
						</p>
					</div>
					<Select.Root
						type="single"
						value={member.workspace_role}
						onValueChange={(value: string) => setRole(member, value)}
						disabled={busy !== null}
					>
						<Select.Trigger size="sm" class="h-8 w-32 text-[12.5px]" aria-label="Space role">
							{roleLabel(member.workspace_role)}
						</Select.Trigger>
						<Select.Content align="end">
							{#each SPACE_ROLES as option (option.role)}
								<Select.Item value={option.role} label={option.label}>
									<div class="flex flex-col">
										<span>{option.label}</span>
										<span class="text-[11.5px] text-ink3">{option.hint}</span>
									</div>
								</Select.Item>
							{/each}
						</Select.Content>
					</Select.Root>
					<Button
						variant="ghost"
						size="icon-sm"
						aria-label="Remove {member.display_name}"
						disabled={busy !== null || member.user_id === myId}
						onclick={() =>
							act(
								member.user_id,
								() => api.workspaces.remove(id, member.user_id),
								`${member.display_name} removed`
							)}
					>
						<XIcon />
					</Button>
				</li>
			{/each}
		</ul>
	{/if}
</SettingsCard>
