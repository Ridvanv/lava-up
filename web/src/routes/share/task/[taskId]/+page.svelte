<script lang="ts">
	import CalendarIcon from '@lucide/svelte/icons/calendar';
	import EyeIcon from '@lucide/svelte/icons/eye';
	import { BrandMark } from '#lib/components/custom/brand-mark/index.js';
	import { PriorityIcon } from '#lib/components/custom/priority-icon/index.js';
	import { formatDay } from '#lib/features/sprints/sprint-list.js';
	import { tint } from '#lib/features/tasks/components/task-page/fields/field-classes.js';
	import { PROSE } from '#lib/features/tasks/components/task-page/prose-classes.js';
	import { markdownHtml } from '#lib/features/tasks/markdown-html.js';
	import type { PageProps } from './$types';

	// A shared task, read-only (ClickUp's public task page): title, the main properties and the description.
	let { data }: PageProps = $props();

	const task = $derived(data.task);
	const initials = (name: string) =>
		name
			.split(/\s+/)
			.map((part) => part.slice(0, 1))
			.join('')
			.slice(0, 2)
			.toUpperCase();
</script>

<svelte:head><title>{task.key} · {task.title} — Lava Up</title></svelte:head>

<div class="min-h-dvh bg-app">
	<header class="flex h-12 items-center gap-3 border-b border-line2 px-5">
		<BrandMark size="sm" />
		<span class="text-[13px] text-ink3 tnum">{task.key}</span>
		<span class="ml-auto inline-flex items-center gap-1.5 text-[12px] text-ink3">
			<EyeIcon class="size-3.5" /> Shared with you · view only
		</span>
	</header>

	<main class="mx-auto grid max-w-[760px] gap-6 px-6 py-10">
		<h1 class="text-[26px] leading-tight font-semibold text-ink">{task.title}</h1>

		<dl class="grid grid-cols-[8rem_minmax(0,1fr)] items-center gap-x-4 gap-y-3 text-[13px]">
			<dt class="text-ink3">Status</dt>
			<dd>
				<span
					class="rounded px-2 py-0.5 text-[12px] font-semibold uppercase"
					style={tint(task.status.color)}
				>
					{task.status.name}
				</span>
			</dd>
			<dt class="text-ink3">Assignees</dt>
			<dd class="flex flex-wrap gap-2">
				{#each task.assignees as person (person.user_id)}
					<span class="inline-flex items-center gap-1.5 text-ink">
						<span
							class="flex size-6 items-center justify-center rounded-full bg-lava/20 text-[10px] font-semibold text-lava2"
						>
							{initials(person.display_name)}
						</span>
						{person.display_name}
					</span>
				{:else}<span class="text-ink3">Nobody</span>{/each}
			</dd>
			<dt class="text-ink3">Dates</dt>
			<dd class="inline-flex items-center gap-1.5 text-ink">
				<CalendarIcon class="size-3.5 text-ink3" />
				{task.start_date === null ? 'No start' : formatDay(task.start_date)} →
				{task.due_date === null ? 'No due date' : formatDay(task.due_date)}
			</dd>
			<dt class="text-ink3">Priority</dt>
			<dd>
				{#if task.priority === null}<span class="text-ink3">None</span>{:else}<PriorityIcon
						priority={task.priority}
					/>{/if}
			</dd>
			{#if task.tags.length > 0}
				<dt class="text-ink3">Tags</dt>
				<dd class="flex flex-wrap gap-1">
					{#each task.tags as tag (tag.id)}
						<span class="rounded px-1.5 py-0.5 text-[12px]" style={tint(tag.color)}>
							{tag.name}
						</span>
					{/each}
				</dd>
			{/if}
		</dl>

		{#if task.description !== null}
			<section aria-label="Description" class="border-t border-line2 pt-5">
				<div class={PROSE} use:markdownHtml={task.description}></div>
			</section>
		{/if}
	</main>
</div>
