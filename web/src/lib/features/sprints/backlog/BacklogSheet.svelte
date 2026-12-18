<script lang="ts">
	import { SkeletonRows } from '#lib/components/custom/skeleton-rows/index.js';
	import HexagonIcon from '@lucide/svelte/icons/hexagon';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import SearchIcon from '@lucide/svelte/icons/search';
	import { resolve } from '$app/paths';
	import { toast } from 'svelte-sonner';
	import type { SprintResponse } from '@lavaup/sdk/rest';
	import { PriorityIcon } from '#lib/components/custom/priority-icon/index.js';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { AvatarStack } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import * as Sheet from '#lib/components/ui/sheet/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { describeApiError } from '../describe-error';
	import { sumPoints } from '../sprint-list';
	import type { SprintTasksState } from '../sprint-tasks.svelte';
	import { BacklogState } from './backlog-state.svelte';

	// ClickUp's Backlog card: the list's backlog beside the sprint, "Add to sprint" per task or in bulk.
	type Props = {
		open: boolean;
		sprint: SprintResponse;
		sprintTasks: SprintTasksState;
		spaceId: string | null;
	};
	let { open = $bindable(), sprint, sprintTasks, spaceId }: Props = $props();

	const app = getAppProvider();
	const backlog = new BacklogState(app, []);
	let selected = $state<string[]>([]);
	let query = $state('');
	let saving = $state(false);

	$effect(() => {
		if (!open) return;
		selected = [];
		backlog
			.load(sprint.group_id)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not load the backlog.'))
			);
	});

	const rows = $derived(
		backlog.tasks.filter((task) => {
			const needle = query.trim().toLowerCase();

			return (
				needle === '' ||
				task.title.toLowerCase().includes(needle) ||
				task.key.toLowerCase().includes(needle)
			);
		})
	);

	async function add(ids: readonly string[]): Promise<void> {
		saving = true;
		try {
			await app.api.sprints.addTasks(sprint.id, { task_ids: [...ids] });
			const added = backlog.tasks
				.filter((task) => ids.includes(task.id))
				.map((task) => ({ ...task, sprint_id: sprint.id }));

			backlog.tasks = backlog.tasks.filter((task) => !ids.includes(task.id));
			sprintTasks.tasks = [...sprintTasks.tasks, ...added];
			selected = selected.filter((id) => !ids.includes(id));
			toast.success(`${String(ids.length)} added to ${sprint.name}`);
		} catch (error) {
			toast.error(describeApiError(error, 'Could not add the tasks.'));
		} finally {
			saving = false;
		}
	}
</script>

<Sheet.Root bind:open>
	<Sheet.Content
		side="right"
		class="flex w-[min(640px,100vw)] flex-col gap-0 border-line bg-panel p-0 data-[side=right]:w-[min(640px,100vw)] data-[side=right]:sm:max-w-[640px]"
	>
		<Sheet.Header class="border-b border-line2 px-5 py-4">
			<Sheet.Title class="text-[16px]">Backlog</Sheet.Title>
			<Sheet.Description>
				{backlog.tasks.length} tasks · {sumPoints(backlog.tasks)} pts not in a sprint. Add them to {sprint.name}.
			</Sheet.Description>
			<div class="mt-3 flex items-center gap-2">
				<label
					class="flex h-8 flex-1 items-center gap-2 rounded-lg border border-line bg-app px-2.5 text-ink3"
				>
					<SearchIcon class="size-3.5" />
					<span class="sr-only">Search the backlog</span>
					<input
						bind:value={query}
						placeholder="Search backlog…"
						class="w-full bg-transparent text-[13px] text-ink outline-none placeholder:text-ink3"
					/>
				</label>
				<Button
					size="sm"
					disabled={selected.length === 0 || saving}
					onclick={() => void add(selected)}
				>
					<PlusIcon /> Add {selected.length || ''} to sprint
				</Button>
			</div>
		</Sheet.Header>
		<div class="min-h-0 flex-1 overflow-y-auto">
			{#if backlog.isLoading}
				<SkeletonRows rows={8} cells={[48, 64, 32, 96]} />
			{:else}
				{#each rows as task (task.id)}
					<div
						class="group/row grid h-[42px] grid-cols-[32px_minmax(0,1fr)_64px_80px_48px_116px] items-center border-b border-line2 px-3 text-[13px] hover:bg-hover/40 data-[selected=true]:bg-lava/10"
						data-selected={selected.includes(task.id)}
					>
						<Checkbox
							checked={selected.includes(task.id)}
							aria-label={`Select ${task.key}`}
							onCheckedChange={(checked: boolean) =>
								(selected = checked
									? [...selected, task.id]
									: selected.filter((id) => id !== task.id))}
						/>
						<span class="flex min-w-0 items-center gap-2">
							<StatusIcon category={task.status.category} color={task.status.color} />
							<span class="font-mono text-[11px] text-ink3">{task.key}</span>
							<span class="truncate font-medium text-ink">{task.title}</span>
						</span>
						<AvatarStack people={task.assignees} max={2} />
						<PriorityIcon priority={task.priority} />
						<span class="flex items-center gap-1 text-ink2 tnum">
							<HexagonIcon class="size-3" />{task.story_points ?? '–'}
						</span>
						<Button
							variant="ghost"
							size="sm"
							class="justify-self-end text-lava2"
							disabled={saving}
							onclick={() => void add([task.id])}
						>
							<PlusIcon /> Add to sprint
						</Button>
					</div>
				{:else}
					<p class="py-10 text-center text-[13px] text-ink3">
						{backlog.tasks.length === 0 ? "This list's backlog is empty." : 'No task matches.'}
					</p>
				{/each}
			{/if}
		</div>
		{#if spaceId !== null}
			<Sheet.Footer class="border-t border-line2 px-5 py-3">
				<a
					href={resolve('/(protected)/spaces/[spaceId]/backlog', { spaceId })}
					class="text-[12.5px] text-lava2 hover:underline"
				>
					Open the full backlog →
				</a>
			</Sheet.Footer>
		{/if}
	</Sheet.Content>
</Sheet.Root>
