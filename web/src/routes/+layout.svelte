<script lang="ts">
	import '../app.css';
	import favicon from '#lib/assets/brand-icon.svg';
	import AppProvider from '#lib/providers/app/AppProvider.svelte';
	import UserProvider from '#lib/providers/user/UserProvider.svelte';
	import { Toaster } from '#lib/components/ui/sonner/index.js';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<title>Lava Up</title>
</svelte:head>

<AppProvider>
	<UserProvider initial={data.me}>
		<Toaster position="bottom-right" />
		{@render children()}
	</UserProvider>
</AppProvider>
