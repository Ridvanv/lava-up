<script lang="ts">
	import type { Attributes, Editor } from '@tiptap/core';
	import AtSignIcon from '@lucide/svelte/icons/at-sign';
	import CheckIcon from '@lucide/svelte/icons/check';
	import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
	import CircleDashedIcon from '@lucide/svelte/icons/circle-dashed';
	import FileTextIcon from '@lucide/svelte/icons/file-text';
	import GitBranchIcon from '@lucide/svelte/icons/git-branch';
	import LinkIcon from '@lucide/svelte/icons/link';
	import ListChecksIcon from '@lucide/svelte/icons/list-checks';
	import LoaderIcon from '@lucide/svelte/icons/loader-circle';
	import SearchIcon from '@lucide/svelte/icons/search';
	import SquareCheckIcon from '@lucide/svelte/icons/square-check';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import type { MentionKind, MentionResultResponse } from '@lavaup/sdk/rest';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as ContextMenu from '#lib/components/ui/context-menu/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { MENTION_LABEL } from '#lib/features/chat/chat-text.js';
	import { mentionHref } from '#lib/features/chat/mention-href.js';
	import { isSafeHref } from '#lib/features/tasks/markdown.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import {
		BLOCKS,
		currentBlock,
		INSERTS,
		MARKS,
		TABLE_EDITS,
		type DocCommand
	} from './doc-commands';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { getPresence } from '#lib/features/people/presence.svelte.js';
	import { DocMention, docMentionQuery } from './doc-mention';
	import { docRefKind, docRefPath } from './doc-ref';
	import { DOC_PROSE } from './doc-prose';
	import type { ConnectYjsProvider, LiveIdentity } from '../connect-yjs-provider';
	import { DOC_FIELD } from '../connect-yjs-provider';

	// A doc page's body (ClickUp's doc editor): always rendered, Markdown shortcuts as you type, a
	// toolbar over selected text, and a right-click menu to turn blocks into headings, lists,
	// checklists, quotes or code, insert tables and dividers, and edit tables. Saved as Markdown, or
	// co-edited live: with `live`, the body is the shared Yjs document and others' carets show.
	type Props = {
		body: string;
		editable?: boolean;
		/** Live co-editing: the synced document, and who we are to the others. */
		live?: { provider: ConnectYjsProvider; user: LiveIdentity } | null;
		/** Every change, as Markdown (the page debounces the save; unused when live). */
		onChange?: (markdown: string) => void;
	};
	let { body, editable = true, live = null, onChange }: Props = $props();

	let element = $state<HTMLElement | null>(null);
	let wrapper = $state<HTMLElement | null>(null);
	let editor = $state<Editor | null>(null);
	/** Bumped on every transaction: the toolbar and menu read the editor's state through it. */
	let revision = $state(0);
	let focused = $state(false);
	/** A toolbar menu or the link field is open: keep the toolbar while the editor is not focused. */
	let holding = $state(false);
	let linking = $state(false);
	let linkValue = $state('');
	let toolbar = $state<{ left: number; top: number } | null>(null);

	// "@" mentions, as in chat: people, tasks, sprints, docs, lists and GitHub refs matching what
	// follows the "@" before the caret, or what's typed in the menu's own search field.
	const api = getAppProvider().api;
	const presence = getPresence();
	const MENU_WIDTH = 360;
	const ICON = {
		user: AtSignIcon,
		task: SquareCheckIcon,
		sprint: CircleDashedIcon,
		doc: FileTextIcon,
		list: ListChecksIcon,
		github: GitBranchIcon,
		link: LinkIcon
	} satisfies Record<MentionKind, unknown>;
	let mention = $state<{
		from: number;
		to: number;
		query: string;
		left: number;
		top: number;
	} | null>(null);
	let mentionIndex = $state(0);
	/** What's typed in the menu's search field; `null` follows the "@query" in the text. */
	let searchText = $state<string | null>(null);
	let kindFilter = $state<MentionKind | 'all'>('all');
	let results = $state<MentionResultResponse[]>([]);
	let searching = $state(false);
	const menuOpen = $derived(mention !== null);
	const term = $derived(searchText ?? mention?.query ?? '');
	const kinds = $derived([...new Set(results.map((result) => result.kind))]);
	const filtered = $derived(
		kindFilter === 'all' ? results : results.filter((result) => result.kind === kindFilter)
	);
	const groups = $derived(
		[...new Set(filtered.map((result) => result.kind))].map(
			(kind) => [kind, filtered.filter((result) => result.kind === kind)] as const
		)
	);
	const flat = $derived(groups.flatMap(([, items]) => items));

	// Search as the query changes (debounced); a reply to an older query is dropped.
	$effect(() => {
		if (!menuOpen) return;
		const query = term;

		searching = true;
		const timer = setTimeout(() => {
			api.chat
				.mentions({ q: query })
				.then((found) => {
					if (query !== term) return;
					results = found;
					mentionIndex = 0;
				})
				.catch(() => (results = []))
				.finally(() => {
					if (query === term) searching = false;
				});
		}, 120);

		return () => clearTimeout(timer);
	});

	// A fresh menu starts unfiltered, from the text's query.
	$effect(() => {
		if (menuOpen) return;
		searchText = null;
		kindFilter = 'all';
		results = [];
	});

	onMount(() => {
		let alive = true;

		void Promise.all([
			import('@tiptap/core'),
			import('@tiptap/starter-kit'),
			import('@tiptap/markdown'),
			import('@tiptap/extensions'),
			import('@tiptap/extension-list'),
			import('@tiptap/extension-table'),
			import('@tiptap/extension-link'),
			import('@tiptap/extension-collaboration'),
			import('@tiptap/extension-collaboration-caret'),
			import('@tiptap/extension-image')
		]).then(
			([
				{ Editor: TiptapEditor, mergeAttributes },
				{ StarterKit },
				{ Markdown },
				{ Placeholder },
				{ TaskList, TaskItem },
				{ TableKit },
				{ Link },
				{ Collaboration },
				{ CollaborationCaret },
				{ Image }
			]) => {
				if (!alive || element === null) return;
				// The co-editing server allows only `href` and `title` on a link (target and rel are
				// added when rendering, not stored).
				const SafeLink = Link.extend({
					addAttributes() {
						const parent: Attributes = this.parent?.() ?? {};

						return { href: parent.href, title: parent.title };
					},
					// A link into the app (a mentioned task, sprint, doc or list) is drawn as a chip.
					renderHTML({ HTMLAttributes }) {
						const raw: unknown = HTMLAttributes['href'];
						const href = typeof raw === 'string' && isSafeHref(raw) ? raw : '';
						const kind = docRefKind(href, window.location.origin);

						return [
							'a',
							mergeAttributes(
								this.options.HTMLAttributes,
								HTMLAttributes,
								kind === null ? { href } : { href, 'data-ref': kind, target: null, rel: null }
							),
							0
						];
					}
				});

				editor = new TiptapEditor({
					element,
					editable,
					...(live === null ? { content: body, contentType: 'markdown' as const } : {}),
					extensions: [
						StarterKit.configure({
							underline: false,
							link: false,
							heading: { levels: [1, 2, 3, 4] },
							// Live: Yjs undo, which only takes back your own changes.
							...(live === null ? {} : { undoRedo: false as const })
						}),
						SafeLink.configure({
							openOnClick: false,
							autolink: true,
							isAllowedUri: (url) => isSafeHref(url),
							HTMLAttributes: { target: '_blank', rel: 'noopener noreferrer' }
						}),
						...(live === null
							? []
							: [
									Collaboration.configure({ document: live.provider.doc, field: DOC_FIELD }),
									CollaborationCaret.configure({
										provider: live.provider,
										user: { name: live.user.name, color: live.user.color }
									})
								]),
						// Inline, as the stored page has them (inside a paragraph); without the node the
						// co-editing sync would drop seeded images.
						Image.configure({ inline: true }),
						DocMention,
						Markdown,
						TaskList,
						TaskItem.configure({ nested: true }),
						TableKit.configure({ table: { resizable: false } }),
						Placeholder.configure({
							placeholder: 'Write, or right-click to add headings, lists, checklists, tables…'
						})
					],
					editorProps: {
						attributes: { class: DOC_PROSE, 'aria-label': 'Page content' },
						handleKeyDown: (_view, event) => mentionKey(event)
					},
					onTransaction: () => {
						revision += 1;
						place();
						findMention();
					},
					onUpdate: ({ editor: current }) => onChange?.(current.getMarkdown()),
					onFocus: () => (focused = true),
					onBlur: () => {
						focused = false;
					}
				});
			}
		);

		return () => {
			alive = false;
			editor?.destroy();
		};
	});

	// Read-only when the page closes to us mid-edit (access lost, archived).
	$effect(() => {
		const next = editable;

		if (editor !== null && editor.isEditable !== next) editor.setEditable(next);
	});

	/** Puts the toolbar above the selection, or hides it when nothing is selected. */
	function place(): void {
		if (editor === null || wrapper === null) return;
		const { from, to, empty } = editor.state.selection;

		if (empty || !editor.isEditable) {
			if (!holding) toolbar = null;

			return;
		}
		const start = editor.view.coordsAtPos(from);
		const box = wrapper.getBoundingClientRect();

		toolbar = {
			left: Math.max(0, Math.min(start.left - box.left, box.width - 420)),
			top: start.top - box.top - 46
		};
		if (!editor.view.state.doc.textBetween(from, to).trim() && !holding) toolbar = null;
	}

	const shown = $derived(toolbar !== null && (focused || holding));
	// Read `revision` so these follow every change of the editor's state.
	const block = $derived(revision >= 0 && editor !== null ? currentBlock(editor) : null);
	const active = (check: (current: Editor) => boolean): boolean =>
		revision >= 0 && editor !== null && check(editor);

	/**
	 * "Insert": a heading, list or checklist takes the line the cursor is on (with or without
	 * text); tables and dividers go at the cursor.
	 */
	function insert(command: DocCommand): void {
		if (editor !== null) command.run(editor);
	}

	/**
	 * A right-click puts the cursor on the clicked line (unless text is selected), so the menu's
	 * "Insert" and "Turn into" act on that line, not on wherever the cursor was before.
	 */
	function placeCursor(event: MouseEvent): void {
		if (editor === null || !editor.state.selection.empty) return;
		const found = editor.view.posAtCoords({ left: event.clientX, top: event.clientY });

		if (found !== null) editor.chain().focus().setTextSelection(found.pos).run();
	}

	/** Opens, updates or closes the "@" menu from the text right before the caret. */
	function findMention(): void {
		if (editor === null || wrapper === null || !editor.isEditable) {
			mention = null;

			return;
		}
		const { selection } = editor.state;
		const { $from: cursor, empty } = selection;

		if (!empty || !cursor.parent.isTextblock) {
			mention = null;

			return;
		}
		const before = cursor.parent.textBetween(0, cursor.parentOffset, undefined, '\ufffc');
		const found = docMentionQuery(before);

		if (found === null) {
			mention = null;

			return;
		}
		const from = cursor.pos - (before.length - found.start);
		const coords = editor.view.coordsAtPos(from);
		const box = wrapper.getBoundingClientRect();

		if (mention?.query !== found.query) mentionIndex = 0;
		mention = {
			from,
			to: cursor.pos,
			query: found.query,
			left: Math.max(0, Math.min(coords.left - box.left, box.width - MENU_WIDTH)),
			top: coords.bottom - box.top + 6
		};
	}

	/** Puts the picked item where the "@query" was: a person chip, or a link chip to the item. */
	function pickMention(result: MentionResultResponse): void {
		if (editor === null || mention === null) return;
		const label = result.label.slice(0, 200);
		const path = mentionHref(result);
		const href =
			result.kind === 'github' || result.kind === 'link'
				? result.ref
				: path === null
					? null
					: `${window.location.origin}${path}`;
		const content =
			result.kind === 'user'
				? { type: 'mention', attrs: { id: result.ref, label } }
				: href !== null && isSafeHref(href)
					? { type: 'text', text: label, marks: [{ type: 'link', attrs: { href } }] }
					: { type: 'text', text: label };

		editor
			.chain()
			.focus()
			.insertContentAt({ from: mention.from, to: mention.to }, [
				content,
				{ type: 'text', text: ' ' }
			])
			.unsetMark('link')
			.run();
		mention = null;
	}

	/** Arrow keys, Enter/Tab and Escape drive the "@" menu, from the text or its search field. */
	function mentionKey(event: KeyboardEvent): boolean {
		if (mention === null) return false;
		if (event.key === 'Escape') {
			mention = null;
			editor?.commands.focus();

			return true;
		}
		if (flat.length === 0) return false;
		if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
			const step = event.key === 'ArrowDown' ? 1 : -1;

			mentionIndex = (mentionIndex + step + flat.length) % flat.length;
			document
				.getElementById(`doc-mention-${String(mentionIndex)}`)
				?.scrollIntoView({ block: 'nearest' });

			return true;
		}
		if (event.key === 'Enter' || event.key === 'Tab') {
			const picked = flat[mentionIndex];

			if (picked !== undefined) pickMention(picked);

			return true;
		}

		return false;
	}

	/** "Mention" in the right-click menu: types an "@" at the cursor, which opens the menu. */
	function startMention(): void {
		if (editor === null) return;
		const { $from: cursor } = editor.state.selection;
		const before = cursor.parent.textBetween(
			Math.max(0, cursor.parentOffset - 1),
			cursor.parentOffset,
			undefined,
			'￼'
		);

		editor
			.chain()
			.focus()
			.insertContent(before === '' || /\s/.test(before) ? '@' : ' @')
			.run();
	}

	/** A click on a link chip opens the item in the app (Cmd/Ctrl-click: a new tab). */
	function openRef(event: MouseEvent): void {
		const link = event.target instanceof Element ? event.target.closest('a[data-ref]') : null;

		if (!(link instanceof HTMLAnchorElement) || link.href === '') return;
		event.preventDefault();
		if (event.metaKey || event.ctrlKey) {
			window.open(link.href, '_blank', 'noopener');

			return;
		}
		void goto(docRefPath(link.href));
	}

	/** Runs a menu or toolbar command on the editor. */
	function run(command: { readonly run: (current: Editor) => void }): void {
		if (editor !== null) command.run(editor);
	}
	const inTable = $derived(active((current) => current.isActive('table')));
	const hasSelection = $derived(active((current) => !current.state.selection.empty));

	function openLink(): void {
		if (editor === null) return;
		linkValue = String(editor.getAttributes('link').href ?? '');
		linking = true;
		holding = true;
	}

	function applyLink(): void {
		if (editor === null) return;
		const href = linkValue.trim();

		if (href === '') editor.chain().focus().extendMarkRange('link').unsetLink().run();
		else if (isSafeHref(href))
			editor.chain().focus().extendMarkRange('link').setLink({ href }).run();
		closeLink();
	}

	function closeLink(): void {
		linking = false;
		holding = false;
	}

	const tool =
		'h-7 min-w-7 rounded-md px-1.5 text-ink2 hover:bg-hover hover:text-ink aria-pressed:bg-lava/15 aria-pressed:text-lava2 [&_svg]:size-4';
</script>

<ContextMenu.Root>
	<ContextMenu.Trigger>
		{#snippet child({ props })}
			<div
				{...props}
				bind:this={wrapper}
				class="relative"
				data-doc-editor
				oncontextmenucapture={placeCursor}
				onclick={openRef}
			>
				<div bind:this={element} class="min-h-[50vh]"></div>

				{#if mention !== null}
					<div
						role="dialog"
						aria-label="Mention"
						tabindex="-1"
						class="absolute z-30 flex flex-col overflow-hidden rounded-xl border border-line bg-popover shadow-[0_18px_50px_rgba(0,0,0,.45)]"
						style={`left: ${String(mention.left)}px; top: ${String(mention.top)}px; width: ${String(MENU_WIDTH)}px`}
						onmousedown={(event: MouseEvent) => {
							if (!(event.target instanceof HTMLInputElement)) event.preventDefault();
						}}
					>
						<label class="flex items-center gap-2 border-b border-line px-3 py-2">
							<SearchIcon class="size-4 shrink-0 text-ink3" />
							<input
								value={term}
								oninput={(event) => (searchText = event.currentTarget.value)}
								onkeydown={(event: KeyboardEvent) => {
									if (mentionKey(event)) event.preventDefault();
								}}
								placeholder="Search people, tasks, docs, sprints…"
								aria-label="Search what to mention"
								aria-controls="doc-mention-list"
								class="h-6 min-w-0 flex-1 bg-transparent text-[13px] text-ink outline-none placeholder:text-ink3"
							/>
							{#if searching}
								<LoaderIcon class="size-3.5 shrink-0 animate-spin text-ink3" />
							{/if}
						</label>
						{#if kinds.length > 1}
							<div
								class="flex flex-wrap gap-1 border-b border-line px-2 py-1.5"
								role="group"
								aria-label="Show"
							>
								{#each ['all' as const, ...kinds] as kind (kind)}
									<Button
										variant="ghost"
										aria-pressed={kindFilter === kind}
										class={cn(
											'h-auto rounded-md px-2 py-0.5 text-[11.5px] font-medium text-ink3 hover:bg-hover hover:text-ink',
											kindFilter === kind &&
												'bg-lava/15 text-lava2 hover:bg-lava/20 hover:text-lava2'
										)}
										onclick={() => {
											kindFilter = kind;
											mentionIndex = 0;
										}}
									>
										{kind === 'all' ? 'All' : MENTION_LABEL[kind]}
									</Button>
								{/each}
							</div>
						{/if}
						<div id="doc-mention-list" role="listbox" class="max-h-72 overflow-y-auto p-1">
							{#each groups as [kind, items] (kind)}
								<p
									class="px-2 pt-2 pb-1 text-[10.5px] font-semibold tracking-[0.06em] text-ink3 uppercase"
								>
									{MENTION_LABEL[kind]}
								</p>
								{#each items as result (`${result.kind}:${result.ref}`)}
									{@const Icon = ICON[result.kind]}
									{@const index = flat.indexOf(result)}
									{@const online =
										result.kind === 'user' && (presence?.people.get(result.ref)?.online ?? false)}
									<Button
										variant="ghost"
										id={`doc-mention-${String(index)}`}
										role="option"
										aria-selected={index === mentionIndex}
										class={cn(
											'h-auto w-full justify-start gap-2.5 rounded-lg px-2 py-1.5 text-left font-normal',
											index === mentionIndex && 'bg-hover'
										)}
										onmouseenter={() => (mentionIndex = index)}
										onclick={() => pickMention(result)}
									>
										{#if result.kind === 'user'}
											<span class="relative inline-flex shrink-0">
												<UserAvatar
													userId={result.ref}
													name={result.label}
													size="sm"
													class="ring-0"
												/>
												{#if online}
													<span
														class="absolute -right-0.5 -bottom-0.5 size-2 rounded-full bg-ok ring-[1.5px] ring-popover"
													></span>
												{/if}
											</span>
										{:else}
											<span
												class="flex size-6 shrink-0 items-center justify-center rounded-md bg-card2 text-ink2"
											>
												<Icon class="size-3.5" />
											</span>
										{/if}
										<span class="grid min-w-0">
											<span class="truncate text-[13px] text-ink">{result.label}</span>
											{#if result.detail}
												<span class="truncate text-[11.5px] text-ink3">{result.detail}</span>
											{/if}
										</span>
									</Button>
								{/each}
							{:else}
								<p class="px-3 py-6 text-center text-[12.5px] text-ink3">
									{searching
										? 'Searching…'
										: term === ''
											? 'Type to search'
											: `Nothing matches “${term}”`}
								</p>
							{/each}
						</div>
						<p
							class="flex items-center gap-3 border-t border-line px-3 py-1.5 text-[10.5px] text-ink3"
						>
							<span><kbd class="font-sans">↑↓</kbd> to move</span>
							<span><kbd class="font-sans">↵</kbd> to insert</span>
							<span><kbd class="font-sans">esc</kbd> to close</span>
						</p>
					</div>
				{/if}

				{#if shown && toolbar !== null && editor !== null}
					<div
						role="toolbar"
						aria-label="Format"
						tabindex="-1"
						class="absolute z-20 flex items-center gap-0.5 rounded-lg border border-line bg-card2 p-1 shadow-[0_8px_24px_rgba(0,0,0,0.45)]"
						style={`left: ${String(toolbar.left)}px; top: ${String(toolbar.top)}px`}
						onmousedown={(event: MouseEvent) => {
							if (!(event.target instanceof HTMLInputElement)) event.preventDefault();
						}}
					>
						{#if linking}
							<form
								class="flex items-center gap-1"
								onsubmit={(event) => {
									event.preventDefault();
									applyLink();
								}}
							>
								<LinkIcon class="mx-1 size-4 text-ink3" />
								<!-- svelte-ignore a11y_autofocus -->
								<input
									bind:value={linkValue}
									autofocus
									placeholder="Paste a link (https://…)"
									aria-label="Link address"
									class="h-7 w-64 bg-transparent text-[13px] text-ink outline-none placeholder:text-ink3"
									onkeydown={(event: KeyboardEvent) => {
										if (event.key === 'Escape') {
											event.preventDefault();
											closeLink();
											editor?.commands.focus();
										}
									}}
								/>
								<Button type="submit" size="sm" class="h-7">Apply</Button>
							</form>
						{:else}
							<DropdownMenu.Root
								onOpenChange={(open: boolean) => {
									holding = open;
								}}
							>
								<DropdownMenu.Trigger class={cn(tool, 'flex items-center gap-1 text-[13px]')}>
									{block?.label ?? 'Text'}
									<ChevronDownIcon class="size-3.5" />
								</DropdownMenu.Trigger>
								<DropdownMenu.Content align="start" class="w-52">
									<DropdownMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
										Turn into
									</DropdownMenu.Label>
									{#each BLOCKS as command (command.id)}
										<DropdownMenu.Item onSelect={() => run(command)}>
											<command.icon class="size-4 text-ink2" />
											{command.label}
											{#if block?.id === command.id}
												<CheckIcon class="ml-auto size-3.5 text-lava2" />
											{/if}
										</DropdownMenu.Item>
									{/each}
								</DropdownMenu.Content>
							</DropdownMenu.Root>
							<span class="mx-0.5 h-5 w-px bg-line"></span>
							{#each MARKS as command (command.id)}
								<Button
									variant="ghost"
									class={tool}
									aria-label={command.label}
									title={`${command.label} ${command.shortcut ?? ''}`}
									aria-pressed={active(command.isActive)}
									onclick={() => run(command)}
								>
									<command.icon />
								</Button>
							{/each}
							<Button
								variant="ghost"
								class={tool}
								aria-label="Link"
								title="Link"
								aria-pressed={active((current) => current.isActive('link'))}
								onclick={openLink}
							>
								<LinkIcon />
							</Button>
							<span class="mx-0.5 h-5 w-px bg-line"></span>
							{#each BLOCKS.slice(4, 7) as command (command.id)}
								<Button
									variant="ghost"
									class={tool}
									aria-label={command.label}
									title={command.label}
									aria-pressed={active(command.isActive)}
									onclick={() => run(command)}
								>
									<command.icon />
								</Button>
							{/each}
						{/if}
					</div>
				{/if}
			</div>
		{/snippet}
	</ContextMenu.Trigger>
	{#if editor !== null && editable}
		<ContextMenu.Content class="w-60">
			{#if hasSelection}
				{#each MARKS as command (command.id)}
					<ContextMenu.Item onSelect={() => run(command)}>
						<command.icon class="size-4 text-ink2" />
						{command.label}
						{#if command.shortcut !== undefined}
							<ContextMenu.Shortcut>{command.shortcut}</ContextMenu.Shortcut>
						{/if}
					</ContextMenu.Item>
				{/each}
				<ContextMenu.Item onSelect={openLink}>
					<LinkIcon class="size-4 text-ink2" /> Link
				</ContextMenu.Item>
				<ContextMenu.Separator />
			{/if}
			<ContextMenu.Sub>
				<ContextMenu.SubTrigger>
					{#if block !== null}<block.icon class="size-4 text-ink2" />{/if}
					Turn into
				</ContextMenu.SubTrigger>
				<ContextMenu.SubContent class="w-52">
					{#each BLOCKS as command (command.id)}
						<ContextMenu.Item onSelect={() => run(command)}>
							<command.icon class="size-4 text-ink2" />
							{command.label}
							{#if block?.id === command.id}
								<CheckIcon class="ml-auto size-3.5 text-lava2" />
							{:else if command.shortcut !== undefined}
								<ContextMenu.Shortcut>{command.shortcut}</ContextMenu.Shortcut>
							{/if}
						</ContextMenu.Item>
					{/each}
				</ContextMenu.SubContent>
			</ContextMenu.Sub>
			<ContextMenu.Label class="text-[11px] tracking-[0.04em] text-ink3 uppercase">
				Insert
			</ContextMenu.Label>
			<ContextMenu.Item onSelect={startMention}>
				<AtSignIcon class="size-4 text-ink2" />
				Mention
				<ContextMenu.Shortcut>@</ContextMenu.Shortcut>
			</ContextMenu.Item>
			{#each [BLOCKS[1], BLOCKS[2], BLOCKS[4], BLOCKS[6], ...INSERTS] as command (command?.id)}
				{#if command !== undefined}
					<ContextMenu.Item onSelect={() => insert(command)}>
						<command.icon class="size-4 text-ink2" />
						{command.label}
						{#if command.shortcut !== undefined}
							<ContextMenu.Shortcut>{command.shortcut}</ContextMenu.Shortcut>
						{/if}
					</ContextMenu.Item>
				{/if}
			{/each}
			{#if inTable}
				<ContextMenu.Separator />
				<ContextMenu.Sub>
					<ContextMenu.SubTrigger>Table</ContextMenu.SubTrigger>
					<ContextMenu.SubContent class="w-48">
						{#each TABLE_EDITS as edit (edit.id)}
							{#if edit.id === 'table-delete'}<ContextMenu.Separator />{/if}
							<ContextMenu.Item
								variant={edit.id.endsWith('delete') ? 'destructive' : 'default'}
								onSelect={() => run(edit)}
							>
								{#if edit.id === 'table-delete'}<Trash2Icon class="size-4" />{/if}
								{edit.label}
							</ContextMenu.Item>
						{/each}
					</ContextMenu.SubContent>
				</ContextMenu.Sub>
			{/if}
		</ContextMenu.Content>
	{/if}
</ContextMenu.Root>

<style>
	/* A mentioned task, sprint, doc or list: a chip with the item's icon (see `docRefKind`). */
	:global([data-doc-editor] a[data-ref]) {
		padding: 0.05em 0.4em;
		border-radius: 6px;
		background: color-mix(in oklab, var(--color-lava) 14%, transparent);
		color: var(--color-lava2);
		font-weight: 500;
		text-decoration: none;
		cursor: pointer;
		box-decoration-break: clone;
		-webkit-box-decoration-break: clone;
	}
	:global([data-doc-editor] a[data-ref]:hover) {
		background: color-mix(in oklab, var(--color-lava) 24%, transparent);
	}
	:global([data-doc-editor] a[data-ref]::before) {
		content: '';
		display: inline-block;
		width: 0.9em;
		height: 0.9em;
		margin-right: 0.3em;
		vertical-align: -0.1em;
		background: currentColor;
		mask: var(--ref-icon) center / contain no-repeat;
	}
	:global([data-doc-editor] a[data-ref='task']) {
		--ref-icon: url("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><rect x='3' y='3' width='18' height='18' rx='2'/><path d='m9 12 2 2 4-4'/></svg>");
	}
	:global([data-doc-editor] a[data-ref='doc']) {
		--ref-icon: url("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z'/><path d='M14 2v4a2 2 0 0 0 2 2h4'/><path d='M16 13H8'/><path d='M16 17H8'/><path d='M10 9H8'/></svg>");
	}
	:global([data-doc-editor] a[data-ref='sprint']) {
		--ref-icon: url("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' stroke-width='2' stroke-linecap='round'><circle cx='12' cy='12' r='9' stroke-dasharray='4 3'/></svg>");
	}
	:global([data-doc-editor] a[data-ref='list']) {
		--ref-icon: url("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='m3 17 2 2 4-4'/><path d='m3 7 2 2 4-4'/><path d='M13 6h8'/><path d='M13 12h8'/><path d='M13 18h8'/></svg>");
	}
</style>
