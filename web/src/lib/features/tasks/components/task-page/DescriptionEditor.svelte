<script lang="ts">
	import type { Editor } from '@tiptap/core';
	import { onMount } from 'svelte';
	import { cn } from '#lib/utils.js';
	import { isSafeHref } from '../../markdown';
	import { PROSE } from './prose-classes';

	// The description, edited in place like ClickUp (plan 18.2: Tiptap + @tiptap/markdown): it always looks
	// rendered, Markdown shortcuts format as you type (`# `, `- `, `1. `, `> `, **bold**, `code`, ```),
	// and leaving the editor saves it back as Markdown. The editor loads as its own chunk.
	type Props = { value: string | null; disabled?: boolean; onSave: (next: string | null) => void };
	let { value, disabled = false, onSave }: Props = $props();

	let element = $state<HTMLElement | null>(null);
	let editor = $state<Editor | null>(null);
	let focused = $state(false);
	/** The editor's own Markdown for the last saved or received text, so a blur without edits saves nothing
	 * (parsing and printing can normalise Markdown, e.g. `*` bullets become `-`). */
	let saved = '';
	/** The last description received from the server. */
	let received = '';

	onMount(() => {
		let alive = true;

		void Promise.all([
			import('@tiptap/core'),
			import('@tiptap/starter-kit'),
			import('@tiptap/markdown'),
			import('@tiptap/extensions')
		]).then(([{ Editor: TiptapEditor }, { StarterKit }, { Markdown }, { Placeholder }]) => {
			if (!alive || element === null) return;
			received = (value ?? '').trim();
			editor = new TiptapEditor({
				element,
				editable: !disabled,
				content: received,
				contentType: 'markdown',
				extensions: [
					StarterKit.configure({
						underline: false,
						link: {
							openOnClick: false,
							autolink: true,
							isAllowedUri: (url) => isSafeHref(url),
							HTMLAttributes: { target: '_blank', rel: 'noopener noreferrer' }
						}
					}),
					Markdown,
					Placeholder.configure({ placeholder: 'Add a description… Markdown works as you type' })
				],
				editorProps: {
					attributes: { class: 'outline-none min-h-16', 'aria-label': 'Description' }
				},
				onCreate: ({ editor: created }) => {
					saved = created.getMarkdown().trim();
				},
				onFocus: () => (focused = true),
				onBlur: ({ editor: current }) => {
					focused = false;
					const next = current.getMarkdown().trim();

					if (next === saved) return;
					saved = next;
					received = next;
					onSave(next === '' ? null : next);
				}
			});
		});

		return () => {
			alive = false;
			editor?.destroy();
		};
	});

	// A newer copy from the server (another edit, a reload) replaces the text unless you are typing.
	$effect(() => {
		const next = (value ?? '').trim();

		if (editor === null || focused || next === received) return;
		received = next;
		editor.commands.setContent(next, { contentType: 'markdown', emitUpdate: false });
		saved = editor.getMarkdown().trim();
	});

	$effect(() => {
		editor?.setEditable(!disabled);
	});
</script>

<div
	bind:this={element}
	class={cn(
		'rounded-md px-2 py-2 transition-colors',
		!disabled && 'focus-within:bg-transparent hover:bg-hover/50',
		PROSE,
		'[&_.is-editor-empty:first-child]:before:pointer-events-none [&_.is-editor-empty:first-child]:before:float-left [&_.is-editor-empty:first-child]:before:h-0 [&_.is-editor-empty:first-child]:before:text-ink3 [&_.is-editor-empty:first-child]:before:content-[attr(data-placeholder)]'
	)}
></div>
