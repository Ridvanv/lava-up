<script lang="ts">
	import XIcon from '@lucide/svelte/icons/x';
	import type { LinkRelation, TaskLinkResponse } from '@lavaup/sdk/rest';
	import { resolve } from '$app/paths';
	import { StatusIcon } from '#lib/components/custom/status-icon/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { saveThenRefresh } from '../save-then-refresh';
	import AddRelation from './AddRelation.svelte';
	import { RELATIONS } from './relations';

	// Relationships (ClickUp): tasks this one waits on, blocks, or is linked to, each opening its task page.
	type Props = {
		taskId: string;
		workspaceId: string;
		relations: readonly TaskLinkResponse[];
		canEdit: boolean;
	};
	let { taskId, workspaceId, relations, canEdit }: Props = $props();

	const app = getAppProvider();
	const groups = $derived(
		RELATIONS.map((kind) => ({
			...kind,
			links: relations.filter((link) => link.relation === kind.value)
		})).filter((group) => group.links.length > 0)
	);

	function add(relation: LinkRelation, otherId: string): Promise<boolean> {
		return saveThenRefresh(
			() => app.api.tasks.createTasksDependencyLinks(taskId, { relation, task_id: otherId }),
			'Could not add the relationship.'
		);
	}
</script>

<section aria-label="Relationships" class="grid gap-2">
	<div class="flex items-center justify-between">
		<h2 class="flex items-center gap-2 text-[14px] font-semibold text-ink">
			Relationships <span class="text-[12px] font-normal text-ink3 tnum">{relations.length}</span>
		</h2>
		{#if canEdit}
			<AddRelation
				{workspaceId}
				exclude={[taskId, ...relations.map((link) => link.task.id)]}
				onAdd={add}
			/>
		{/if}
	</div>
	{#each groups as group (group.value)}
		<div class="grid gap-1">
			<h3 class="text-[11.5px] tracking-[0.04em] text-ink3 uppercase">{group.heading}</h3>
			{#each group.links as link (link.id)}
				<div
					class={cn(
						'group/link flex h-9 items-center gap-2 rounded-md border border-line2 px-2.5 text-[13px]',
						group.value === 'blocked_by' &&
							link.task.status.category !== 'completed' &&
							'border-bad/40'
					)}
				>
					<StatusIcon category={link.task.status.category} color={link.task.status.color} />
					<span class="shrink-0 text-[12px] text-ink3 tnum">{link.task.key}</span>
					<a
						href={resolve('/(protected)/tasks/[taskId]', { taskId: link.task.id })}
						class={cn(
							'min-w-0 flex-1 truncate text-ink hover:underline',
							link.task.status.category === 'completed' && 'text-ink3 line-through'
						)}
					>
						{link.task.title}
					</a>
					<span class="shrink-0 text-[11.5px] text-ink3">{link.task.status.name}</span>
					{#if canEdit}
						<Button
							variant="ghost"
							size="icon-sm"
							class="text-ink3 opacity-0 group-hover/link:opacity-100 focus-visible:opacity-100"
							aria-label={`Remove relationship with ${link.task.key}`}
							onclick={() =>
								void saveThenRefresh(
									() => app.api.tasks.deleteTaskLinks(link.id),
									'Could not remove the relationship.'
								)}
						>
							<XIcon />
						</Button>
					{/if}
				</div>
			{/each}
		</div>
	{:else}
		<p class="text-[12.5px] text-ink3">No relationships yet.</p>
	{/each}
</section>
