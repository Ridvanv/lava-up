<script lang="ts">
	import SlidersIcon from '@lucide/svelte/icons/sliders-horizontal';
	import { buttonVariants } from '#lib/components/ui/button/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { Separator } from '#lib/components/ui/separator/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import { cn } from '#lib/utils.js';
	import { getShellState, type SidebarSections } from './shell-state.svelte.js';

	const shell = getShellState();
	const options: readonly { key: keyof SidebarSections; label: string; hint: string }[] = [
		{ key: 'inbox', label: 'Inbox', hint: 'Notifications about your work' },
		{ key: 'myWork', label: 'My Work', hint: 'Your tasks, time and to-dos' },
		{ key: 'favorites', label: 'Favorites', hint: 'Sprints you starred' },
		{ key: 'team', label: 'Team space', hint: 'Planning and team docs' }
	];
</script>

<Popover.Root>
	<Popover.Trigger
		class={cn(
			buttonVariants({ variant: 'ghost' }),
			'h-9 w-full gap-2 rounded-lg bg-card2/60 text-[13px] font-normal text-ink2 hover:bg-hover hover:text-ink'
		)}
	>
		<SlidersIcon class="size-4" /> Customize Sidebar
	</Popover.Trigger>
	<Popover.Content side="top" align="start" class="w-72 p-0">
		<div class="px-4 pt-3.5 pb-2">
			<p class="text-[13px] font-semibold text-ink">Customize sidebar</p>
			<p class="mt-0.5 text-[12px] text-ink3">Choose what shows. Saved in this browser.</p>
		</div>
		<div class="grid gap-0.5 px-2 pb-2">
			{#each options as option (option.key)}
				<Label
					class="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 font-normal hover:bg-hover"
				>
					<span class="grid flex-1 gap-0.5">
						<span class="text-[13px] text-ink">{option.label}</span>
						<span class="text-[11.5px] text-ink3">{option.hint}</span>
					</span>
					<Switch
						checked={shell.sidebarSections[option.key]}
						onCheckedChange={(checked: boolean) => shell.setSection(option.key, checked)}
					/>
				</Label>
			{/each}
		</div>
		<Separator />
		<div class="px-2 py-2">
			<Label
				class="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 font-normal hover:bg-hover"
			>
				<span class="flex-1 text-[13px] text-ink">Unread counts</span>
				<Switch
					checked={shell.sidebarSections.counts}
					onCheckedChange={(checked: boolean) => shell.setSection('counts', checked)}
				/>
			</Label>
		</div>
	</Popover.Content>
</Popover.Root>
