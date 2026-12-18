<script lang="ts">
	import HeroPreview from './HeroPreview.svelte';
</script>

<!-- Login hero: decorative, ≥1024 px only, never calls the API. -->
<section
	class="relative hidden overflow-hidden bg-app lg:flex lg:items-center"
	aria-label="About Lava Up"
>
	<div
		aria-hidden="true"
		class="pointer-events-none absolute inset-0 bg-[radial-gradient(ellipse_45%_40%_at_100%_0%,rgba(118,85,246,0.28),transparent_70%),radial-gradient(ellipse_35%_25%_at_20%_100%,rgba(241,109,121,0.07),transparent_70%)]"
	></div>
	<div class="relative px-20">
		<p class="text-[12.5px] font-bold tracking-[0.165em] text-lava2 uppercase">
			Sprint 3 · In progress
		</p>
		<h2
			class="mt-2.5 max-w-122.5 text-[30px] leading-[1.2] font-semibold tracking-[-0.02em] text-ink"
		>
			Plan, ship and report every sprint from one dark, dense workspace.
		</h2>
		<HeroPreview class="mt-9" />
	</div>
</section>
