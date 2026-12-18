<script lang="ts">
	import AtSignIcon from '@lucide/svelte/icons/at-sign';
	import CircleDashedIcon from '@lucide/svelte/icons/circle-dashed';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import GitBranchIcon from '@lucide/svelte/icons/git-branch';
	import LinkIcon from '@lucide/svelte/icons/link';
	import ListChecksIcon from '@lucide/svelte/icons/list-checks';
	import SendHorizontalIcon from '@lucide/svelte/icons/send-horizontal';
	import SquareCheckIcon from '@lucide/svelte/icons/square-check';
	import type {
		EmojiResponse,
		Mention,
		MentionKind,
		MentionResultResponse
	} from '@lavaup/sdk/rest';
	import { onDestroy } from 'svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import {
		activeQuery,
		finalMentions,
		fromResult,
		insertMention,
		MENTION_LABEL
	} from './chat-text';
	import { useEmojiCatalog } from './emoji-catalog.svelte';
	import { activeShortcode, insertAt, searchEmoji } from './emoji-text';
	import EmojiPicker from './EmojiPicker.svelte';
	import FluentEmoji from './FluentEmoji.svelte';

	type Props = {
		placeholder: string;
		/** Sends the message; resolves when stored. */
		onSend: (body: string, mentions: Mention[]) => Promise<void>;
		/** Called while typing, at most every few seconds. */
		onTyping?: () => void;
		initial?: string;
		initialMentions?: readonly Mention[];
		compact?: boolean;
		onCancel?: () => void;
		autofocus?: boolean;
	};
	let {
		placeholder,
		onSend,
		onTyping,
		initial = '',
		initialMentions = [],
		compact = false,
		onCancel,
		autofocus = false
	}: Props = $props();

	const api = getAppProvider().api;
	const ICON = {
		user: AtSignIcon,
		task: SquareCheckIcon,
		sprint: CircleDashedIcon,
		doc: FileTextIcon,
		list: ListChecksIcon,
		github: GitBranchIcon,
		link: LinkIcon
	} satisfies Record<MentionKind, unknown>;
	let text = $derived(initial);
	let picked = $derived<Mention[]>([...initialMentions]);
	let sending = $state(false);
	let focused = $state(false);
	let area = $state<HTMLTextAreaElement | null>(null);
	let at = $state<{ start: number; query: string } | null>(null);
	let results = $state<MentionResultResponse[]>([]);
	let highlighted = $state(0);
	let timer: ReturnType<typeof setTimeout> | undefined;
	const emoji = useEmojiCatalog();
	/** The `:shortcode` being typed, for emoji suggestions. */
	let colon = $state<{ start: number; query: string } | null>(null);
	let emojiIndex = $state(0);
	const emojiHits = $derived(colon === null ? [] : searchEmoji(emoji.emojis, colon.query, 8));
	let lastTyping = 0;

	const groups = $derived(
		[...new Set(results.map((result) => result.kind))].map(
			(kind) => [kind, results.filter((result) => result.kind === kind)] as const
		)
	);

	$effect(() => {
		if (autofocus) area?.focus();
	});
	onDestroy(() => clearTimeout(timer));

	function search(query: string): void {
		clearTimeout(timer);
		timer = setTimeout(() => {
			api.chat
				.mentions({ q: query })
				.then((found) => {
					results = found;
					highlighted = 0;
				})
				.catch(() => (results = []));
		}, 120);
	}

	function onInput(): void {
		if (area === null) return;
		at = activeQuery(text, area.selectionStart);
		if (at !== null) search(at.query);
		else results = [];
		const nextColon = at === null ? activeShortcode(text, area.selectionStart) : null;

		if (nextColon?.query !== colon?.query) emojiIndex = 0;
		colon = nextColon;
		autosize();
		const now = Date.now();

		if (onTyping !== undefined && text.trim() !== '' && now - lastTyping > 3000) {
			lastTyping = now;
			onTyping();
		}
	}

	function autosize(): void {
		if (area === null) return;
		area.style.height = 'auto';
		area.style.height = `${Math.min(area.scrollHeight, 220)}px`;
	}

	function choose(result: MentionResultResponse): void {
		if (at === null) return;
		const mention = fromResult(result);
		const next = insertMention(text, at, mention);

		text = next.text;
		picked = [...picked, mention];
		at = null;
		results = [];
		queueMicrotask(() => {
			area?.focus();
			area?.setSelectionRange(next.caret, next.caret);
		});
	}

	/** Puts the emoji at the caret, or in place of the `:shortcode` being typed. */
	function insertEmoji(
		picked: EmojiResponse,
		replace: { start: number; end: number } | null
	): void {
		const from = replace?.start ?? area?.selectionStart ?? text.length;
		const to = replace?.end ?? area?.selectionEnd ?? text.length;
		const next = insertAt(text, from, to, replace === null ? picked.glyph : `${picked.glyph} `);

		emoji.remember(picked.id);
		text = next.text;
		colon = null;
		queueMicrotask(() => {
			area?.focus();
			area?.setSelectionRange(next.caret, next.caret);
			autosize();
		});
	}

	function chooseEmoji(picked: EmojiResponse): void {
		if (colon === null) return;
		insertEmoji(picked, { start: colon.start, end: colon.start + 1 + colon.query.length });
	}

	async function send(): Promise<void> {
		const body = text.trim();

		if (body === '' || sending) return;
		sending = true;
		try {
			await onSend(body, finalMentions(body, picked));
			text = '';
			picked = [];
			queueMicrotask(autosize);
		} finally {
			sending = false;
			area?.focus();
		}
	}

	function onKeydown(event: KeyboardEvent): void {
		if (emojiHits.length > 0 && colon !== null) {
			if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
				event.preventDefault();
				const step = event.key === 'ArrowDown' ? 1 : -1;

				emojiIndex = (emojiIndex + step + emojiHits.length) % emojiHits.length;

				return;
			}
			if (event.key === 'Enter' || event.key === 'Tab') {
				event.preventDefault();
				const picked = emojiHits[emojiIndex];

				if (picked !== undefined) chooseEmoji(picked);

				return;
			}
			if (event.key === 'Escape') {
				event.preventDefault();
				colon = null;

				return;
			}
		}
		if (results.length > 0 && at !== null) {
			if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
				event.preventDefault();
				const step = event.key === 'ArrowDown' ? 1 : -1;

				highlighted = (highlighted + step + flat.length) % flat.length;

				return;
			}
			if (event.key === 'Enter' || event.key === 'Tab') {
				event.preventDefault();
				const result = flat[highlighted];

				if (result !== undefined) choose(result);

				return;
			}
			if (event.key === 'Escape') {
				event.preventDefault();
				results = [];
				at = null;

				return;
			}
		}
		if (event.key === 'Escape' && onCancel !== undefined) {
			event.preventDefault();
			onCancel();

			return;
		}
		if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) {
			event.preventDefault();
			void send();
		}
	}

	const flat = $derived(groups.flatMap(([, items]) => items));
</script>

<div class="relative">
	{#if emojiHits.length > 0 && colon !== null}
		<div
			class="absolute bottom-full left-0 z-20 mb-2 w-full max-w-xs rounded-xl border border-line bg-popover p-1.5 shadow-[0_18px_50px_rgba(0,0,0,.45)]"
			role="listbox"
			aria-label="Emoji"
		>
			<p class="px-2 pt-1 pb-1 text-[10.5px] font-semibold tracking-[0.06em] text-ink3 uppercase">
				Emoji matching :{colon.query}
			</p>
			{#each emojiHits as hit, index (hit.id)}
				<Button
					variant="ghost"
					role="option"
					aria-selected={index === emojiIndex}
					class={cn(
						'h-8 w-full justify-start gap-2.5 rounded-lg px-2 text-left font-normal',
						index === emojiIndex && 'bg-hover'
					)}
					onmouseenter={() => (emojiIndex = index)}
					onmousedown={(event: MouseEvent) => {
						event.preventDefault();
						chooseEmoji(hit);
					}}
				>
					<FluentEmoji id={hit.id} glyph={hit.glyph} class="size-5" />
					<span class="truncate text-[13px] text-ink">:{hit.shortcode}:</span>
				</Button>
			{/each}
		</div>
	{/if}
	{#if results.length > 0 && at !== null}
		<div
			class="absolute bottom-full left-0 z-20 mb-2 max-h-80 w-full max-w-md overflow-y-auto rounded-xl border border-line bg-popover p-1.5 shadow-[0_18px_50px_rgba(0,0,0,.45)]"
			role="listbox"
			aria-label="Mention"
		>
			{#each groups as [kind, items] (kind)}
				<p class="px-2 pt-2 pb-1 text-[10.5px] font-semibold tracking-[0.06em] text-ink3 uppercase">
					{MENTION_LABEL[kind]}
				</p>
				{#each items as result (`${result.kind}:${result.ref}`)}
					{@const Icon = ICON[result.kind]}
					{@const index = flat.indexOf(result)}
					<Button
						variant="ghost"
						role="option"
						aria-selected={index === highlighted}
						class={cn(
							'h-auto w-full justify-start gap-2.5 rounded-lg px-2 py-1.5 text-left font-normal',
							index === highlighted && 'bg-hover'
						)}
						onmouseenter={() => (highlighted = index)}
						onmousedown={(event: MouseEvent) => {
							event.preventDefault();
							choose(result);
						}}
					>
						<Icon class="size-4 shrink-0 text-ink2" />
						<span class="grid min-w-0">
							<span class="truncate text-[13px] text-ink">{result.label}</span>
							{#if result.detail}<span class="truncate text-[11.5px] text-ink3">
									{result.detail}
								</span>{/if}
						</span>
					</Button>
				{/each}
			{/each}
		</div>
	{/if}
	<div
		class={cn(
			'flex items-end gap-1 rounded-xl border border-line bg-card2/40 px-3 py-2 transition-colors focus-within:border-lava/50 focus-within:bg-card2/70',
			compact && 'rounded-lg px-2.5 py-1.5'
		)}
	>
		<textarea
			bind:this={area}
			bind:value={text}
			rows={1}
			{placeholder}
			aria-label={placeholder}
			class="max-h-[220px] min-h-6 flex-1 resize-none bg-transparent py-1 text-[14px] leading-relaxed text-ink outline-none placeholder:text-ink3"
			oninput={onInput}
			onkeydown={onKeydown}
			onclick={onInput}
			onfocus={() => (focused = true)}
			onblur={() => (focused = false)}></textarea>
		<EmojiPicker {compact} onPick={(picked: EmojiResponse) => insertEmoji(picked, null)} />
		{#if onCancel !== undefined}
			<Button variant="ghost" size="sm" onclick={onCancel}>Cancel</Button>
		{/if}
		<Button
			size="icon-sm"
			aria-label="Send"
			disabled={text.trim() === '' || sending}
			onclick={() => void send()}
		>
			<SendHorizontalIcon />
		</Button>
	</div>
	{#if !compact}
		<p
			class={cn(
				'mt-1.5 h-4 px-1 text-[11px] text-ink3 transition-opacity',
				focused ? 'opacity-100' : 'opacity-0'
			)}
		>
			<kbd class="font-sans">Enter</kbd> to send · <kbd class="font-sans">Shift + Enter</kbd> for a
			new line · <kbd class="font-sans">@</kbd> to mention people, tasks, sprints, docs, lists and
			branches ·
			<kbd class="font-sans">:</kbd> for emoji
		</p>
	{/if}
</div>
