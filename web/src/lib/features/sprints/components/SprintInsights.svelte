<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
	import HexagonIcon from '@lucide/svelte/icons/hexagon';
	import UserXIcon from '@lucide/svelte/icons/user-x';
	import type { SprintViewState } from '../sprint-view-state.svelte';

	type Props = {
		total: number;
		unassigned: number;
		unestimated: number;
		view: SprintViewState;
		onOpenBacklog: () => void;
	};
	let { total, unassigned, unestimated, view, onOpenBacklog }: Props = $props();

	const card =
		'flex h-auto items-center justify-start gap-3 whitespace-normal font-normal rounded-lg border border-line bg-card2/60 px-4 py-3 text-left transition hover:-translate-y-px hover:shadow-[0_8px_20px_rgba(0,0,0,.35)] aria-pressed:border-lava/60 aria-pressed:bg-lava/10';
</script>

<!-- Insight cards: clicking one applies the matching filter. -->
<div class="grid gap-3 px-6 pt-4 md:grid-cols-3">
	<!-- ClickUp's Backlog card: opens this list's backlog to add tasks to the sprint. -->
	<Button variant="ghost" class={card} onclick={onOpenBacklog} aria-haspopup="dialog">
		<CircleCheckIcon class="size-5 text-ok" />
		<div>
			<div class="text-[13.5px] font-semibold text-ink tnum">{total} tasks added</div>
			<div class="text-[12px] text-ink2">
				in this sprint · <span class="text-lava2">Backlog</span>
			</div>
		</div>
	</Button>
	<Button
		variant="ghost"
		class={card}
		aria-pressed={view.filter === 'unassigned'}
		onclick={() => view.toggleFilter('unassigned')}
	>
		<UserXIcon class="size-5 text-warn" />
		<div>
			<div class="text-[13.5px] font-semibold text-ink tnum">{unassigned} tasks unassigned</div>
			<div class="text-[12px] text-ink2">
				{view.filter === 'unassigned' ? 'Filtered — click to clear' : 'Click to filter'}
			</div>
		</div>
	</Button>
	<Button
		variant="ghost"
		class={card}
		aria-pressed={view.filter === 'unestimated'}
		onclick={() => view.toggleFilter('unestimated')}
	>
		<HexagonIcon class="size-5 text-warn" />
		<div>
			<div class="text-[13.5px] font-semibold text-ink tnum">{unestimated} tasks need effort</div>
			<div class="text-[12px] text-ink2">
				{view.filter === 'unestimated' ? 'Filtered — click to clear' : 'Missing sprint points'}
			</div>
		</div>
	</Button>
</div>
