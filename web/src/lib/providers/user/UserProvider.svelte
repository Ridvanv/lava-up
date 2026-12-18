<script lang="ts">
	import { onDestroy, setContext, untrack, type Snippet } from 'svelte';
	import type { MeResponse } from '@lavaup/sdk/rest';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { USER_CONTEXT, UserProviderClass } from './user-provider.svelte.js';

	type Props = { children?: Snippet; provider?: UserProviderClass; initial?: MeResponse | null };
	let { children, provider = $bindable(), initial = null }: Props = $props();

	const app = getAppProvider();
	const owned = provider === undefined;
	const instance =
		provider ??
		new UserProviderClass(
			app,
			untrack(() => initial)
		);
	provider = instance;
	setContext(USER_CONTEXT, instance);

	// Re-hydrate when layout data changes (client navigation, invalidateAll). Browser only.
	$effect(() => {
		const next = initial;

		untrack(() => instance.hydrate(next));
	});

	onDestroy(() => {
		if (owned) instance.dispose();
	});
</script>

{@render children?.()}
