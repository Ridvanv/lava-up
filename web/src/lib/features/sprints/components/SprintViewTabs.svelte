<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { cn } from '#lib/utils.js';
	import { SPRINT_VIEWS, viewFromRouteId, viewHref } from '../views';

	let { sprintId }: { sprintId: string } = $props();

	const current = $derived(viewFromRouteId(page.route.id));
	const base = $derived(resolve('/(protected)/sprints/[sprintId]', { sprintId }));
	const tab = 'flex h-10 shrink-0 items-center gap-1.5 px-2.5 text-[13.5px]';
</script>

<nav aria-label="Views" class="flex items-center gap-1 overflow-x-auto border-b border-line2 px-6">
	{#each SPRINT_VIEWS as view (view.id)}
		{@const active = view.id === current}
		<a
			href={viewHref(base, view)}
			aria-current={active ? 'page' : undefined}
			class={cn(
				tab,
				active
					? 'font-medium text-ink shadow-[inset_0_-2px_0_var(--color-lava2)]'
					: 'text-ink2 hover:text-ink'
			)}
		>
			<span class={cn('flex items-center gap-1.5 rounded-md px-1.5 py-1', active && 'bg-lava/15')}>
				<view.icon class={cn('size-4', view.tone)} />
				{view.label}
			</span>
		</a>
	{/each}
</nav>
