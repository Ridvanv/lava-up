<script lang="ts">
	import CircleCheckBigIcon from '@lucide/svelte/icons/circle-check-big';
	import PlayIcon from '@lucide/svelte/icons/play';
	import { toast } from 'svelte-sonner';
	import { refreshAll } from '$app/navigation';
	import type { Snippet } from 'svelte';
	import type { SprintResponse, TaskResponse } from '@lavaup/sdk/rest';
	import { getShellState } from '#lib/components/layout/shell-state.svelte.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import * as RadioGroup from '#lib/components/ui/radio-group/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { describeApiError } from '../describe-error';
	import { sumPoints } from '../sprint-list';

	// Sprint lifecycle (ClickUp "spillover"): start a planned sprint; complete an active one and send
	// unfinished tasks to the next sprint or back to the backlog (`POST /sprints/{id}/complete`).
	type Props = {
		sprint: SprintResponse;
		tasks: readonly TaskResponse[];
		/** Content of another trigger than the "Manage" button (e.g. the header's status). */
		trigger?: Snippet;
		triggerClass?: string;
		triggerLabel?: string;
	};
	let { sprint, tasks, trigger, triggerClass, triggerLabel }: Props = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	const shell = getShellState();
	let completing = $state(false);
	let target = $state('backlog');
	let busy = $state(false);

	const unfinished = $derived(
		tasks.filter(
			(task) => task.status.category !== 'completed' && task.status.category !== 'cancelled'
		)
	);
	const next = $derived(
		shell
			.sprintsOf(sprint.group_id)
			.filter((item) => item.id !== sprint.id && item.status === 'planned')
	);
	const canManage = $derived(user.can('sprints.manage'));

	$effect(() => {
		if (completing) target = next[0]?.id ?? 'backlog';
	});

	async function run(work: () => Promise<unknown>, done: string): Promise<void> {
		busy = true;
		try {
			await work();
			toast.success(done);
			completing = false;
			await refreshAll(); // sprint state, sidebar counts and tasks change
		} catch (error) {
			toast.error(describeApiError(error, 'Could not update the sprint.'));
		} finally {
			busy = false;
		}
	}

	const start = () => run(() => app.api.sprints.start(sprint.id), `${sprint.name} started`);
	const complete = () =>
		run(
			() =>
				app.api.sprints.complete(sprint.id, {
					move_to_sprint_id: target === 'backlog' ? null : target
				}),
			`${sprint.name} completed`
		);
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger disabled={!canManage}>
		{#snippet child({ props })}
			<Button
				{...props}
				variant="ghost"
				class={triggerClass ??
					'inline-flex h-7 items-center rounded-md border border-line bg-transparent px-2.5 text-[12.5px] font-medium text-ink hover:bg-hover disabled:pointer-events-none disabled:opacity-50 data-[state=open]:bg-hover'}
				aria-label={triggerLabel}
				title={canManage ? undefined : 'You need the sprints.manage permission'}
			>
				{#if trigger !== undefined}{@render trigger()}{:else}Manage{/if}
			</Button>
		{/snippet}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-56">
		<DropdownMenu.Item disabled={sprint.status !== 'planned' || busy} onSelect={() => void start()}>
			<PlayIcon /> Start sprint
		</DropdownMenu.Item>
		<DropdownMenu.Item disabled={sprint.status !== 'active'} onSelect={() => (completing = true)}>
			<CircleCheckBigIcon /> Complete sprint…
		</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>

<Dialog.Root bind:open={completing}>
	<Dialog.Content class="border-line sm:max-w-[480px]">
		<Dialog.Header>
			<Dialog.Title>Complete {sprint.name}</Dialog.Title>
			<Dialog.Description>
				{#if unfinished.length === 0}
					Every task is done. Nice sprint.
				{:else}
					{unfinished.length} unfinished tasks ({sumPoints(unfinished)} pts) spill over. Where should
					they go?
				{/if}
			</Dialog.Description>
		</Dialog.Header>
		{#if unfinished.length > 0}
			<RadioGroup.Root bind:value={target} class="gap-2">
				{#each next as option (option.id)}
					<label
						class="flex items-center gap-3 rounded-lg border border-line px-3 py-2.5 text-[13px] text-ink has-[[data-state=checked]]:border-lava/60 has-[[data-state=checked]]:bg-lava/10"
					>
						<RadioGroup.Item value={option.id} /> Move to {option.name}
						<span class="ml-auto text-[12px] text-ink3">Next sprint</span>
					</label>
				{/each}
				<label
					class="flex items-center gap-3 rounded-lg border border-line px-3 py-2.5 text-[13px] text-ink has-[[data-state=checked]]:border-lava/60 has-[[data-state=checked]]:bg-lava/10"
				>
					<RadioGroup.Item value="backlog" /> Move back to the backlog
				</label>
			</RadioGroup.Root>
		{/if}
		<Dialog.Footer>
			<Button variant="ghost" onclick={() => (completing = false)}>Cancel</Button>
			<Button disabled={busy} onclick={() => void complete()}>Complete sprint</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
