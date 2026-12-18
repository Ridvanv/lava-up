<script lang="ts">
	import ClockIcon from '@lucide/svelte/icons/clock';
	import FlagIcon from '@lucide/svelte/icons/flag';
	import HandIcon from '@lucide/svelte/icons/hand';
	import HeartIcon from '@lucide/svelte/icons/heart';
	import LightbulbIcon from '@lucide/svelte/icons/lightbulb';
	import PawPrintIcon from '@lucide/svelte/icons/paw-print';
	import PizzaIcon from '@lucide/svelte/icons/pizza';
	import PlaneIcon from '@lucide/svelte/icons/plane';
	import SearchIcon from '@lucide/svelte/icons/search';
	import SmileIcon from '@lucide/svelte/icons/smile';
	import SmilePlusIcon from '@lucide/svelte/icons/smile-plus';
	import VolleyballIcon from '@lucide/svelte/icons/volleyball';
	import type { EmojiResponse } from '@lavaup/sdk/rest';
	import type { Component, Snippet } from 'svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as InputGroup from '#lib/components/ui/input-group/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { cn } from '#lib/utils.js';
	import { useEmojiCatalog } from './emoji-catalog.svelte';
	import { searchEmoji } from './emoji-text';
	import FluentEmoji from './FluentEmoji.svelte';

	type Props = {
		onPick: (emoji: EmojiResponse) => void;
		compact?: boolean;
		/** What the trigger button shows instead of the smiley icon. */
		trigger?: Snippet;
		/** Classes for the trigger button (with a custom `trigger`, it is an outline button). */
		triggerClass?: string;
		triggerLabel?: string;
		align?: 'start' | 'center' | 'end';
		side?: 'top' | 'bottom';
	};
	let {
		onPick,
		compact = false,
		trigger,
		triggerClass,
		triggerLabel = 'Add emoji',
		align = 'end',
		side = 'top'
	}: Props = $props();

	const catalog = useEmojiCatalog();
	const RECENT = 'Frequently used';
	const ICONS: Record<string, Component> = {
		[RECENT]: ClockIcon,
		'Smileys & Emotion': SmileIcon,
		'People & Body': HandIcon,
		'Animals & Nature': PawPrintIcon,
		'Food & Drink': PizzaIcon,
		Activities: VolleyballIcon,
		'Travel & Places': PlaneIcon,
		Objects: LightbulbIcon,
		Symbols: HeartIcon,
		Flags: FlagIcon
	};
	let open = $state(false);
	let query = $state('');
	let hovered = $state<EmojiResponse | null>(null);
	let active = $state<string | null>(null);
	let scroller = $state<HTMLDivElement | null>(null);

	const sections = $derived.by(() => {
		const recent = catalog.recent
			.map((id) => catalog.byId.get(id))
			.filter((emoji): emoji is EmojiResponse => emoji !== undefined);
		const groups = catalog.groups.map(
			(group) => [group, catalog.emojis.filter((emoji) => emoji.group === group)] as const
		);

		return [...(recent.length > 0 ? [[RECENT, recent] as const] : []), ...groups].filter(
			([, items]) => items.length > 0
		);
	});
	const found = $derived(query.trim() === '' ? null : searchEmoji(catalog.emojis, query, 160));

	function pick(emoji: EmojiResponse): void {
		catalog.remember(emoji.id);
		onPick(emoji);
		open = false;
		query = '';
	}

	function jump(group: string): void {
		const header = scroller?.querySelector<HTMLElement>(`[data-group="${CSS.escape(group)}"]`);

		if (header !== null && header !== undefined && scroller !== null) {
			scroller.scrollTo({ top: header.offsetTop });
		}
		active = group;
	}

	/** The tab of the section at the top of the list follows scrolling. */
	function spy(): void {
		if (scroller === null) return;
		const top = scroller.scrollTop + 8;
		let current: string | null = sections[0]?.[0] ?? null;

		for (const header of scroller.querySelectorAll<HTMLElement>('[data-group]')) {
			if (header.offsetTop <= top) current = header.dataset['group'] ?? current;
		}
		active = current;
	}
</script>

<Popover.Root
	bind:open
	onOpenChange={(next: boolean) => {
		if (next) active = sections[0]?.[0] ?? null;
	}}
>
	<Popover.Trigger>
		{#snippet child({ props })}
			<Button
				{...props}
				variant={trigger === undefined ? 'ghost' : 'outline'}
				size={trigger === undefined ? (compact ? 'icon-xs' : 'icon-sm') : 'icon'}
				class={cn(trigger === undefined && 'text-ink3 hover:text-ink', triggerClass)}
				aria-label={triggerLabel}
				title={triggerLabel}
			>
				{#if trigger !== undefined}{@render trigger()}{:else}<SmilePlusIcon />{/if}
			</Button>
		{/snippet}
	</Popover.Trigger>
	<Popover.Content
		{align}
		{side}
		class="flex w-[360px] flex-col gap-0 overflow-hidden p-0"
		onOpenAutoFocus={(event: Event) => event.preventDefault()}
	>
		<div class="p-2 pb-1">
			<InputGroup.Root class="h-8">
				<InputGroup.Addon><SearchIcon /></InputGroup.Addon>
				<InputGroup.Input placeholder="Search…" bind:value={query} autofocus />
			</InputGroup.Root>
		</div>
		<div
			bind:this={scroller}
			class="relative h-72 overflow-y-auto px-2 pb-2"
			role="listbox"
			aria-label="Emoji"
			onscroll={spy}
		>
			{#if catalog.emojis.length === 0}
				<p class="px-2 py-6 text-center text-[12.5px] text-ink3">Loading emoji…</p>
			{:else if found !== null}
				{#if found.length === 0}
					<p class="px-2 py-6 text-center text-[12.5px] text-ink3">No emoji match.</p>
				{:else}
					{@render grid(found)}
				{/if}
			{:else}
				{#each sections as [group, items] (group)}
					<!-- One section per group: its sticky header unsticks at the section's end, and the
					     section (never sticky) gives the real offset to scroll to. -->
					<section data-group={group} aria-label={group}>
						<p
							class="sticky top-0 z-10 bg-popover px-1 pt-2 pb-1 text-[12px] font-medium text-ink2"
						>
							{group}
						</p>
						{@render grid(items)}
					</section>
				{/each}
			{/if}
		</div>
		<div class="flex h-7 items-center gap-2 border-t border-line px-3 text-[12px] text-ink2">
			{#if hovered !== null}
				<FluentEmoji id={hovered.id} glyph={hovered.glyph} class="size-4" />
				<span class="truncate">{hovered.name}</span>
				<span class="ml-auto truncate text-ink3">:{hovered.shortcode}:</span>
			{:else}
				<span class="text-ink3">Type : in a message to search emoji</span>
			{/if}
		</div>
		{#if found === null}
			<div
				class="flex justify-between bg-card2/40 px-1.5 py-1"
				role="tablist"
				aria-label="Emoji groups"
			>
				{#each sections as [group] (group)}
					{@const Icon = ICONS[group] ?? SmileIcon}
					<Button
						variant="ghost"
						size="icon-sm"
						role="tab"
						title={group}
						aria-label={group}
						aria-selected={active === group}
						class={cn(
							'text-ink3 hover:text-ink',
							active === group && 'bg-lava/15 text-lava2 hover:text-lava2'
						)}
						onclick={() => jump(group)}
					>
						<Icon />
					</Button>
				{/each}
			</div>
		{/if}
	</Popover.Content>
</Popover.Root>

{#snippet grid(items: readonly EmojiResponse[])}
	<div class="grid grid-cols-9 gap-0.5">
		{#each items as emoji (emoji.id)}
			<Button
				variant="ghost"
				size="icon"
				role="option"
				aria-selected="false"
				aria-label={emoji.name}
				class="size-9 rounded-md transition-transform hover:scale-110"
				onmouseenter={() => (hovered = emoji)}
				onfocus={() => (hovered = emoji)}
				onclick={() => pick(emoji)}
			>
				<FluentEmoji id={emoji.id} glyph={emoji.glyph} class="size-6" />
			</Button>
		{/each}
	</div>
{/snippet}
