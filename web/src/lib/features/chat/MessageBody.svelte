<script lang="ts">
	import AtSignIcon from '@lucide/svelte/icons/at-sign';
	import CircleDashedIcon from '@lucide/svelte/icons/circle-dashed';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import GitBranchIcon from '@lucide/svelte/icons/git-branch';
	import LinkIcon from '@lucide/svelte/icons/link';
	import ListChecksIcon from '@lucide/svelte/icons/list-checks';
	import SquareCheckIcon from '@lucide/svelte/icons/square-check';
	import type { Mention, MentionKind } from '@lavaup/sdk/rest';
	import { getProfileAside } from '#lib/features/people/profile-aside.svelte.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { segments } from './chat-text';
	import { mentionHref } from './mention-href';
	import { useEmojiCatalog } from './emoji-catalog.svelte';
	import { isJumbo, splitEmoji } from './emoji-text';
	import FluentEmoji from './FluentEmoji.svelte';

	let { body, mentions }: { body: string; mentions: readonly Mention[] } = $props();

	const profile = getProfileAside();
	const emoji = useEmojiCatalog();
	const parts = $derived(segments(body, mentions));
	/** One to three emoji and nothing else: drawn large, like other chat apps. */
	const jumbo = $derived(
		parts.length === 1 && parts[0]?.type === 'text' && isJumbo(splitEmoji(parts[0].text, emoji.ids))
	);
	const ICON = {
		user: AtSignIcon,
		task: SquareCheckIcon,
		sprint: CircleDashedIcon,
		doc: FileTextIcon,
		list: ListChecksIcon,
		github: GitBranchIcon,
		link: LinkIcon
	} satisfies Record<MentionKind, unknown>;
	const chip =
		'mx-0.5 inline-flex max-w-full items-center gap-1 rounded-md bg-lava/12 px-1.5 py-px align-baseline text-[13px] font-medium text-lava2 hover:bg-lava/20 [&_svg]:size-3.5 [&_svg]:shrink-0';
</script>

<p class="text-[14px] leading-relaxed break-words whitespace-pre-wrap text-ink">
	{#each parts as part, index (index)}
		{#if part.type === 'text'}{#each splitEmoji(part.text, emoji.ids) as piece, at (at)}{#if piece.type === 'text'}{piece.text}{:else}<FluentEmoji
						id={piece.id}
						glyph={piece.glyph}
						class={jumbo ? 'mr-0.5 size-10' : 'mx-px size-[1.3em] align-[-0.3em]'}
					/>{/if}{/each}{:else if part.type === 'url'}<a
				href={part.url}
				target="_blank"
				rel="noopener noreferrer"
				class="text-lava2 underline decoration-lava2/40 underline-offset-2 hover:decoration-lava2"
			>
				{part.url}
			</a>{:else}
			{@const mention = part.mention}
			{@const Icon = ICON[mention.kind]}
			{@const href = mentionHref(mention)}
			{#if mention.kind === 'user'}<Button
					variant="ghost"
					class="{chip} h-auto"
					onclick={() => profile?.show({ user_id: mention.ref, display_name: mention.label })}
				>
					<Icon />{mention.label}
				</Button>{:else if mention.kind === 'github' || mention.kind === 'link'}<a
					href={mention.ref}
					target="_blank"
					rel="noopener noreferrer"
					class={chip}
				>
					<Icon /><span class="truncate">{mention.label}</span>
				</a>{:else if href !== null}<a {href} class={chip}>
					<Icon /><span class="truncate">{mention.label}</span>
				</a>{:else}<span class={chip}><Icon />{mention.label}</span>{/if}
		{/if}
	{/each}
</p>
