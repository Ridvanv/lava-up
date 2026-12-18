<script lang="ts">
	import MonitorSmartphoneIcon from '@lucide/svelte/icons/monitor-smartphone';
	import type { PushDeviceResponse, PushPreferenceResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { goto } from '$app/navigation';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import SettingRow from '#lib/features/settings/SettingRow.svelte';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';

	type Props = {
		preference: PushPreferenceResponse | null;
		devices: readonly PushDeviceResponse[];
	};
	let { preference, devices }: Props = $props();

	const api = getAppProvider().api;
	const user = getUserProvider();

	let pushOn = $state(false);
	let list = $state<PushDeviceResponse[]>([]);
	let signingOut = $state(false);

	$effect.pre(() => {
		pushOn = preference?.push_enabled ?? true;
		list = devices.filter((device) => device.invalidated_at === null);
	});

	async function togglePush(next: boolean): Promise<void> {
		const before = pushOn;

		pushOn = next;
		try {
			pushOn = (await api.push.setPreference({ push_enabled: next })).push_enabled;
		} catch (error) {
			pushOn = before;
			toast.error(describeApiError(error, 'Could not save the preference.'));
		}
	}

	async function forget(device: PushDeviceResponse): Promise<void> {
		try {
			await api.push.unregisterDevice(device.id);
			list = list.filter((item) => item.id !== device.id);
		} catch (error) {
			toast.error(describeApiError(error, 'Could not remove the device.'));
		}
	}

	async function signOutEverywhere(): Promise<void> {
		signingOut = true;
		try {
			await api.auth.logoutAll();
			user.reset('logout');
			await goto('/login?reason=logged_out', { replace: true });
		} catch (error) {
			toast.error(describeApiError(error, 'Could not sign out.'));
			signingOut = false;
		}
	}

	const day = (iso: string) =>
		new Date(iso).toLocaleDateString(undefined, {
			day: 'numeric',
			month: 'short',
			year: 'numeric'
		});
</script>

<SettingsCard title="Notifications and devices">
	<SettingRow
		label="Push notifications"
		hint="Mentions, assignments and comments on tasks you watch, on your phone or desktop app."
	>
		<Switch checked={pushOn} onCheckedChange={(next: boolean) => void togglePush(next)} />
	</SettingRow>
	<SettingRow label="Devices" hint="Apps that receive your push notifications.">
		{#if list.length === 0}
			<p class="text-[13px] text-ink3">No devices registered.</p>
		{:else}
			<ul class="flex flex-col divide-y divide-line2 rounded-lg border border-line">
				{#each list as device (device.id)}
					<li class="flex items-center gap-3 px-3 py-2 text-[13px]">
						<MonitorSmartphoneIcon class="size-4 text-ink3" />
						<div class="min-w-0 flex-1">
							<p class="truncate text-ink">{device.device_name ?? device.platform}</p>
							<p class="text-[11.5px] text-ink3">Last seen {day(device.last_seen_at)}</p>
						</div>
						<Button variant="ghost" size="sm" onclick={() => void forget(device)}>Remove</Button>
					</li>
				{/each}
			</ul>
		{/if}
	</SettingRow>
	<SettingRow
		label="Sign out everywhere"
		hint="Ends every session of this account, including this one."
	>
		<Button
			variant="outline"
			size="sm"
			disabled={signingOut}
			onclick={() => void signOutEverywhere()}
		>
			{#if signingOut}<Spinner />{/if} Sign out of all devices
		</Button>
	</SettingRow>
</SettingsCard>
