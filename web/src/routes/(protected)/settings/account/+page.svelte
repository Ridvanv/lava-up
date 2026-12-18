<script lang="ts">
	import type { PageProps } from './$types';
	import PasswordCard from '#lib/features/account/PasswordCard.svelte';
	import SessionsCard from '#lib/features/account/SessionsCard.svelte';
	import TwoFactorCard from '#lib/features/account/TwoFactorCard.svelte';
	import SettingRow from '#lib/features/settings/SettingRow.svelte';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import SettingsPage from '#lib/features/settings/SettingsPage.svelte';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';

	let { data }: PageProps = $props();

	const user = getUserProvider();
</script>

<SettingsPage title="My account" description="Your sign-in, security and notification settings.">
	{#if user.me !== null}
		<SettingsCard title="Profile">
			<SettingRow label="Name and email" hint="An admin changes these in Members.">
				<div class="flex items-center gap-3">
					<UserAvatar userId={user.me.id} name={user.me.display_name} size="default" />
					<div class="min-w-0">
						<p class="truncate text-[13.5px] font-medium text-ink">{user.me.display_name}</p>
						<p class="truncate text-[12.5px] text-ink3">{user.me.email}</p>
					</div>
				</div>
			</SettingRow>
			<SettingRow label="Role">
				<span class="text-[13px] text-ink2 capitalize">{user.me.role.replaceAll('_', ' ')}</span>
			</SettingRow>
		</SettingsCard>
	{/if}
	<PasswordCard />
	<TwoFactorCard />
	<SessionsCard preference={data.preference} devices={data.devices} />
</SettingsPage>
