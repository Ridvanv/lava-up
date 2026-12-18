<script lang="ts">
	import type { LayoutProps } from './$types';
	import { resolve } from '$app/paths';
	import { BrandMark } from '#lib/components/custom/brand-mark/index.js';
	import AuthHero from '#lib/features/auth/components/AuthHero.svelte';

	let { children }: LayoutProps = $props();
</script>

<!-- Shared split layout for every auth screen. -->
<div class="flex min-h-dvh bg-app">
	<aside
		class="hidden w-[60px] shrink-0 flex-col items-center bg-linear-to-b from-rail via-rail to-[#2a1466] pt-4 sm:flex"
	>
		<a href={resolve('/(public)/login')} aria-label="Lava Up home"><BrandMark /></a>
	</aside>
	<div class="grid min-w-0 flex-1 lg:grid-cols-[minmax(420px,520px)_1fr]">
		<main
			class="flex items-center justify-center border-line2 bg-panel px-4 py-10 sm:px-16 lg:justify-start lg:border-r"
		>
			<div class="w-full max-w-[391px]">
				<div class="mb-8 sm:hidden"><BrandMark size="sm" /></div>
				{@render children()}
			</div>
		</main>
		<AuthHero />
	</div>
</div>
