<script lang="ts">
	import ArrowLeftIcon from '@lucide/svelte/icons/arrow-left';
	import type { LayoutProps } from './$types';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import WorkspaceTile from '#lib/features/settings/WorkspaceTile.svelte';
	import { visibleSections } from '#lib/features/settings/settings-nav.js';
	import { getWorkspaceProfile } from '#lib/features/settings/workspace-profile.svelte.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';

	let { children }: LayoutProps = $props();

	const user = getUserProvider();
	const profile = getWorkspaceProfile();
	const sections = $derived(visibleSections((permission) => user.can(permission)));
	const groups = $derived(
		(['Account', 'Workspace', 'Admin'] as const)
			.map((group) => ({ group, items: sections.filter((section) => section.group === group) }))
			.filter((entry) => entry.items.length > 0)
	);
	const active = (href: string) => page.url.pathname.startsWith(href);
</script>

<!-- ClickUp-style settings: a section list on the left, the page on the right. -->
<div class="flex h-full min-h-0 flex-col md:flex-row">
	<aside
		class="shrink-0 border-line2 bg-panel/60 md:w-[232px] md:overflow-y-auto md:border-r"
		aria-label="Settings"
	>
		<div class="flex items-center gap-2.5 px-4 pt-5 pb-3">
			<WorkspaceTile name={profile.name} color={profile.color} />
			<div class="min-w-0">
				<p class="truncate text-[13.5px] font-semibold text-ink">{profile.name}</p>
				<p class="text-[11.5px] text-ink3">Settings</p>
			</div>
		</div>
		<nav class="flex gap-1 overflow-x-auto px-3 pb-3 md:flex-col md:gap-4 md:overflow-visible">
			{#each groups as entry (entry.group)}
				<div class="flex gap-0.5 md:flex-col">
					<p
						class="hidden px-2 pb-1 text-[11px] font-semibold tracking-wide text-ink3 uppercase md:block"
					>
						{entry.group}
					</p>
					{#each entry.items as section (section.id)}
						<a
							href={section.href}
							aria-current={active(section.href) ? 'page' : undefined}
							class={cn(
								'rounded-md px-2 py-1.5 text-[13px] whitespace-nowrap text-ink2 transition-colors hover:bg-hover hover:text-ink',
								active(section.href) && 'bg-lava/10 font-medium text-lava2 hover:bg-lava/15'
							)}
						>
							{section.label}
						</a>
					{/each}
				</div>
			{/each}
			<a
				href={resolve('/(protected)/dashboard')}
				class="hidden items-center gap-1.5 rounded-md px-2 py-1.5 text-[12.5px] text-ink3 hover:bg-hover hover:text-ink md:flex"
			>
				<ArrowLeftIcon class="size-3.5" /> Back to work
			</a>
		</nav>
	</aside>
	<div class="min-h-0 min-w-0 flex-1 overflow-y-auto">
		{@render children()}
	</div>
</div>
