<script lang="ts">
	import { onDestroy, setContext, type Snippet } from 'svelte';
	import { APP_CONTEXT, createAppProvider, type AppProviderClass } from './app-provider.js';

	let { children, provider = $bindable() }: { children?: Snippet; provider?: AppProviderClass } =
		$props();

	const owned = provider === undefined;
	const instance = provider ?? createAppProvider();
	provider = instance;
	setContext(APP_CONTEXT, instance);

	onDestroy(() => {
		if (owned) instance.dispose();
	});
</script>

{@render children?.()}
