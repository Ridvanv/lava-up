<script lang="ts">
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import SettingRow from '#lib/features/settings/SettingRow.svelte';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { passwordProblem } from './account.js';

	const api = getAppProvider().api;

	let current = $state('');
	let next = $state('');
	let confirm = $state('');
	let saving = $state(false);

	const problem = $derived(passwordProblem(current, next, confirm));

	async function save(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (problem !== null || saving) return;
		saving = true;
		try {
			await api.auth.changePassword({ current_password: current, new_password: next });
			current = '';
			next = '';
			confirm = '';
			toast.success('Password changed. Other devices were signed out.');
		} catch (error) {
			toast.error(describeApiError(error, 'Could not change the password.'));
		} finally {
			saving = false;
		}
	}
</script>

<form onsubmit={save} novalidate>
	<SettingsCard title="Password" description="Changing it signs you out on every other device.">
		<SettingRow label="Current password" for="pw-current">
			<Input
				id="pw-current"
				type="password"
				autocomplete="current-password"
				class="h-9 max-w-[320px]"
				bind:value={current}
			/>
		</SettingRow>
		<SettingRow label="New password" hint="At least 12 characters." for="pw-new">
			<Input
				id="pw-new"
				type="password"
				autocomplete="new-password"
				class="h-9 max-w-[320px]"
				bind:value={next}
			/>
		</SettingRow>
		<SettingRow label="Repeat new password" for="pw-confirm">
			<Input
				id="pw-confirm"
				type="password"
				autocomplete="new-password"
				class="h-9 max-w-[320px]"
				bind:value={confirm}
			/>
			{#if problem !== null && next !== '' && confirm !== ''}
				<p class="mt-1.5 text-[12px] text-destructive">{problem}</p>
			{/if}
		</SettingRow>
		{#snippet footer()}
			<Button type="submit" size="sm" disabled={problem !== null || saving}>
				{#if saving}<Spinner />{/if} Change password
			</Button>
		{/snippet}
	</SettingsCard>
</form>
