<script lang="ts">
	import type { LayoutProps } from './$types';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import AppShell from '#lib/components/layout/AppShell.svelte';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { loginUrl } from '#lib/navigation/safe-redirect.js';
	import {
		setWorkspaceProfile,
		WorkspaceProfile
	} from '#lib/features/settings/workspace-profile.svelte.js';
	import { untrack } from 'svelte';

	let { data, children }: LayoutProps = $props();
	const user = getUserProvider();
	const profile = setWorkspaceProfile(new WorkspaceProfile(untrack(() => data.profile)));

	$effect(() => profile.set(data.profile));

	// A 401 that survives the SDK refresh resets the user: leave the signed-in area.
	$effect(() => {
		if (!user.isAuthenticated && user.endedBy !== 'logout')
			void goto(loginUrl(page.url, 'session_ended'), { refreshAll: true });
	});
</script>

{#if user.me !== null}
	<AppShell spaces={data.spaces}>{@render children()}</AppShell>
{/if}
