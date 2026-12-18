<script lang="ts">
	import PlusIcon from '@lucide/svelte/icons/plus';
	import type { LinkRelation } from '@lavaup/sdk/rest';
	import { Command as CommandPrimitive } from 'bits-ui';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Command from '#lib/components/ui/command/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { RELATIONS } from './relations';

	// "Add relationship": pick how the tasks relate, then search the workspace for the other task.
	type Hit = { id: string; key: string; title: string };
	type Props = {
		workspaceId: string;
		/** Tasks that cannot be picked: this one and those already related. */
		exclude: readonly string[];
		onAdd: (relation: LinkRelation, taskId: string) => Promise<boolean>;
	};
	let { workspaceId, exclude, onAdd }: Props = $props();

	const app = getAppProvider();
	let open = $state(false);
	let relation = $state<LinkRelation>('relates_to');
	let query = $state('');
	let hits = $state<Hit[]>([]);
	let searching = $state(false);
	let latest = 0;

	$effect(() => {
		const text = query.trim();
		const ticket = ++latest;

		if (!open || text.length < 2) {
			hits = [];

			return;
		}
		searching = true;
		const timer = setTimeout(() => {
			app.api.search
				.search(workspaceId, { q: text, limit: 10 })
				.then((page) => {
					if (ticket !== latest) return;
					hits = page.items
						.filter((hit) => hit.kind === 'task' && !exclude.includes(hit.id))
						.map((hit) => ({ id: hit.id, key: hit.key ?? '', title: hit.title }));
				})
				.catch(() => (hits = []))
				.finally(() => {
					if (ticket === latest) searching = false;
				});
		}, 250);

		return () => clearTimeout(timer);
	});

	async function pick(hit: Hit): Promise<void> {
		if (await onAdd(relation, hit.id)) {
			open = false;
			query = '';
		}
	}
</script>

<Popover.Root bind:open>
	<Popover.Trigger>
		{#snippet child({ props })}
			<Button variant="ghost" size="sm" {...props}><PlusIcon /> Add relationship</Button>
		{/snippet}
	</Popover.Trigger>
	<Popover.Content align="end" class="w-80 p-0">
		<div class="flex gap-1 border-b border-line2 p-1.5" role="radiogroup" aria-label="Relationship">
			{#each RELATIONS as option (option.value)}
				<Button
					variant="ghost"
					size="sm"
					role="radio"
					aria-checked={relation === option.value}
					class={cn('flex-1 text-[12px]', relation === option.value && 'bg-lava/15 text-lava2')}
					onclick={() => (relation = option.value)}
				>
					{option.pick}
				</Button>
			{/each}
		</div>
		<Command.Root shouldFilter={false} class="bg-transparent">
			<div class="p-1.5">
				<CommandPrimitive.Input
					bind:value={query}
					placeholder="Search tasks by name or key…"
					class="h-8 w-full rounded-md border border-lava bg-app px-2.5 text-[13px] text-ink outline-none placeholder:text-ink3"
				/>
			</div>
			<Command.List class="max-h-64 px-1.5 pb-1.5">
				{#each hits as hit (hit.id)}
					<Command.Item value={hit.id} class="h-8 rounded-md px-2" onSelect={() => void pick(hit)}>
						<span class="shrink-0 text-[12px] text-ink3 tnum">{hit.key}</span>
						<span class="truncate text-[13px]">{hit.title}</span>
					</Command.Item>
				{:else}
					<p class="px-2 py-3 text-[12px] text-ink3">
						{query.trim().length < 2
							? 'Type at least 2 characters.'
							: searching
								? 'Searching…'
								: 'No tasks found.'}
					</p>
				{/each}
			</Command.List>
		</Command.Root>
	</Popover.Content>
</Popover.Root>
