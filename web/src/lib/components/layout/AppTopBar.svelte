<script lang="ts">
	import ArrowLeftIcon from '@lucide/svelte/icons/arrow-left';
	import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
	import SearchIcon from '@lucide/svelte/icons/search';
	import PanelLeftOpenIcon from '@lucide/svelte/icons/panel-left-open';
	import SparklesIcon from '@lucide/svelte/icons/sparkles';
	import { resolve } from '$app/paths';
	import { BrandMark } from '#lib/components/custom/brand-mark/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import AiSheet from '#lib/features/ai/AiSheet.svelte';
	import NotificationBell from '#lib/features/notifications/NotificationBell.svelte';
	import UserMenu from './UserMenu.svelte';
	import WorkspaceMenu from './WorkspaceMenu.svelte';
	import { getShellState } from './shell-state.svelte.js';

	let { onSearch }: { onSearch: () => void } = $props();
	const shell = getShellState();
	let aiOpen = $state(false);
</script>

<!-- Top bar, full width, 48 px. Search and quick actions arrive with their features. -->
<header class="flex h-12 shrink-0 items-center gap-2 border-b border-line2 bg-side px-3">
	<a
		href={resolve('/(protected)/dashboard')}
		aria-label="Lava Up home"
		class="mr-1 rounded-md outline-none focus-visible:ring-2 focus-visible:ring-ring"
	>
		<BrandMark size="sm" />
	</a>
	<WorkspaceMenu />
	{#if !shell.sidebarOpen}
		<Button
			variant="ghost"
			size="icon-sm"
			class="text-ink2"
			aria-label="Show sidebar ([)"
			onclick={() => (shell.sidebarOpen = true)}
		>
			<PanelLeftOpenIcon />
		</Button>
	{/if}
	<Button
		variant="ghost"
		size="icon-sm"
		class="ml-4 text-ink2"
		aria-label="Back"
		onclick={() => history.back()}
	>
		<ArrowLeftIcon />
	</Button>
	<Button
		variant="ghost"
		size="icon-sm"
		class="text-ink2"
		aria-label="Forward"
		onclick={() => history.forward()}
	>
		<ArrowRightIcon />
	</Button>
	<Button
		variant="ghost"
		class="mx-auto hidden h-8 w-full max-w-115 items-center justify-start gap-2 rounded-lg border border-line bg-app px-3 text-[13px] font-normal text-ink3 hover:border-ink3/60 hover:text-ink2 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none md:flex"
		aria-label="Search tasks, lists, docs (⌘K)"
		onclick={onSearch}
	>
		<SearchIcon class="size-3.5" /> Search tasks, lists, docs…
		<kbd class="ml-auto rounded border border-line px-1 font-mono text-[10px]">⌘K</kbd>
	</Button>
	<div class="ml-auto flex items-center gap-1 md:ml-0">
		<Button
			variant="ghost"
			size="icon-sm"
			class="text-ink2 hover:text-lava"
			aria-label="AI"
			title="AI"
			onclick={() => (aiOpen = true)}
		>
			<SparklesIcon />
		</Button>
		<NotificationBell />
		<UserMenu />
	</div>
</header>

<AiSheet bind:open={aiOpen} />
