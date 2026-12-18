<script lang="ts">
	import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
	import PencilIcon from '@lucide/svelte/icons/pencil';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import { goto } from '$app/navigation';
	import type { AutomationResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import type { AutomationLookup } from '#lib/features/tasks/automation-text.js';
	import { describeAutomation } from '#lib/features/tasks/automation-text.js';
	import { cn } from '#lib/utils.js';
	import { automationHref } from './automation-links';
	import { AUTOMATION_GRID } from './grid';

	// One row of the manager: on/off, name and what it does (opens its page), last change, ⋯ menu.
	type Props = {
		spaceId: string;
		automation: AutomationResponse;
		lookup: AutomationLookup;
		canManage: boolean;
		onToggle: (enabled: boolean) => void;
		onDelete: () => void;
	};
	let { spaceId, automation, lookup, canManage, onToggle, onDelete }: Props = $props();

	const href = $derived(automationHref(spaceId, automation.id));
	const date = new Intl.DateTimeFormat('en-US', { month: 'short', day: 'numeric' });
</script>

<div
	class={cn(
		AUTOMATION_GRID,
		'group/row min-h-[52px] border-b border-line2 py-2 text-[13px] last:border-b-0 hover:bg-hover/40'
	)}
>
	<Switch
		checked={automation.enabled}
		disabled={!canManage}
		aria-label={`${automation.name} ${automation.enabled ? 'on' : 'off'}`}
		onCheckedChange={onToggle}
	/>
	<a {href} class="grid min-w-0 gap-0.5">
		<span class={cn('truncate font-medium text-ink', !automation.enabled && 'text-ink2')}>
			{automation.name}
		</span>
		<span class="truncate text-[12px] text-ink3">{describeAutomation(automation, lookup)}</span>
	</a>
	<span class={cn('text-[12px]', automation.enabled ? 'text-ok' : 'text-ink3')}>
		{automation.enabled ? 'On' : 'Off'}
	</span>
	<span class="text-[12px] text-ink3 tnum">{date.format(new Date(automation.updated_at))}</span>
	<DropdownMenu.Root>
		<DropdownMenu.Trigger>
			{#snippet child({ props })}
				<Button
					variant="ghost"
					size="icon-sm"
					class="text-ink3 opacity-0 group-hover/row:opacity-100 focus-visible:opacity-100 aria-expanded:opacity-100"
					aria-label={`More for ${automation.name}`}
					{...props}
				>
					<EllipsisIcon />
				</Button>
			{/snippet}
		</DropdownMenu.Trigger>
		<DropdownMenu.Content align="end" class="w-44">
			<DropdownMenu.Item onSelect={() => void goto(href)}>
				<PencilIcon />{canManage ? 'Edit' : 'Open'}
			</DropdownMenu.Item>
			{#if canManage}
				<DropdownMenu.Separator />
				<DropdownMenu.Item variant="destructive" onSelect={onDelete}>
					<Trash2Icon /> Delete
				</DropdownMenu.Item>
			{/if}
		</DropdownMenu.Content>
	</DropdownMenu.Root>
</div>
