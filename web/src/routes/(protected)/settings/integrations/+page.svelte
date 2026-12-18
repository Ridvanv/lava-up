<script lang="ts">
	import BellRingIcon from '@lucide/svelte/icons/bell-ring';
	import CloudUploadIcon from '@lucide/svelte/icons/cloud-upload';
	import GitBranchIcon from '@lucide/svelte/icons/git-branch';
	import MailIcon from '@lucide/svelte/icons/mail';
	import type { Component } from 'svelte';
	import type { PageProps } from './$types';
	import { goto, invalidate } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import SettingsPage from '#lib/features/settings/SettingsPage.svelte';
	import BackupRuns from '#lib/features/settings/integrations/BackupRuns.svelte';
	import FcmCard from '#lib/features/settings/integrations/FcmCard.svelte';
	import GitHubCard from '#lib/features/settings/integrations/GitHubCard.svelte';
	import OneDriveCard from '#lib/features/settings/integrations/OneDriveCard.svelte';
	import ServerIntegrations from '#lib/features/settings/integrations/ServerIntegrations.svelte';
	import SpaceRepos from '#lib/features/settings/integrations/SpaceRepos.svelte';
	import WebhookDeliveries from '#lib/features/settings/integrations/WebhookDeliveries.svelte';
	import { cn } from '#lib/utils.js';

	let { data }: PageProps = $props();

	type TabId = 'github' | 'backups' | 'push' | 'email';

	const github = $derived(data.integrations.github);
	const fallback = $derived(
		github.default_owner !== null ? `${github.default_owner}/${github.default_repo ?? '*'}` : null
	);
	const tabs = $derived<{ id: TabId; label: string; icon: Component; on: boolean }[]>([
		{ id: 'github', label: 'GitHub', icon: GitBranchIcon, on: github.connected },
		{
			id: 'backups',
			label: 'Backups',
			icon: CloudUploadIcon,
			on: data.integrations.onedrive.connected
		},
		{
			id: 'push',
			label: 'Push notifications',
			icon: BellRingIcon,
			on: data.integrations.push.configured
		},
		{ id: 'email', label: 'Email', icon: MailIcon, on: true }
	]);
	// The open tab lives in `?tab=`, so a reload or a shared link lands on it.
	let current = $derived<string>(
		tabs.find((tab) => tab.id === page.url.searchParams.get('tab'))?.id ?? 'github'
	);
	const reload = () => invalidate('settings:integrations');

	function select(value: string): void {
		current = value;
		void goto(`${resolve('/(protected)/settings/integrations')}?tab=${value}`, {
			state: {},
			shallow: true,
			replace: true
		});
	}
</script>

<SettingsPage
	title="Integrations"
	description="Connect the tools your workspace uses. Secrets are encrypted at rest and never shown again after saving."
>
	<Tabs.Root value={current} onValueChange={select} class="gap-5">
		<Tabs.List class="w-full justify-start overflow-x-auto">
			{#each tabs as tab (tab.id)}
				<Tabs.Trigger value={tab.id} class="gap-1.5 text-[13px]">
					<tab.icon class="size-4" />
					{tab.label}
					<span
						class={cn('size-1.5 rounded-full', tab.on ? 'bg-emerald-500' : 'bg-line')}
						aria-label={tab.on ? 'connected' : 'not connected'}
					></span>
				</Tabs.Trigger>
			{/each}
		</Tabs.List>

		<Tabs.Content value="github" class="flex flex-col gap-4">
			<GitHubCard {github} onSaved={reload} />
			<SpaceRepos spaces={data.spaces} repos={github.space_repos} {fallback} onSaved={reload} />
			<WebhookDeliveries deliveries={github.recent_deliveries} />
		</Tabs.Content>

		<Tabs.Content value="backups" class="flex flex-col gap-4">
			<OneDriveCard onedrive={data.integrations.onedrive} onSaved={reload} />
			<BackupRuns runs={data.integrations.onedrive.recent_runs} />
		</Tabs.Content>

		<Tabs.Content value="push" class="flex flex-col gap-4">
			<FcmCard push={data.integrations.push} onSaved={reload} />
		</Tabs.Content>

		<Tabs.Content value="email" class="flex flex-col gap-4">
			<ServerIntegrations email={data.integrations.email} />
			<p class="text-[12.5px] text-ink3">
				Email is configured on the server (SMTP_* variables), so it is read-only here.
			</p>
		</Tabs.Content>
	</Tabs.Root>
</SettingsPage>
