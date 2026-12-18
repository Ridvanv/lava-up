import type { Editor } from '@tiptap/core';
// The commands below come from these extensions (their types extend the editor's commands).
import type {} from '@tiptap/extension-list';
import type {} from '@tiptap/extension-table';
import type {} from '@tiptap/starter-kit';
import BoldIcon from '@lucide/svelte/icons/bold';
import CodeIcon from '@lucide/svelte/icons/code';
import Heading1Icon from '@lucide/svelte/icons/heading-1';
import Heading2Icon from '@lucide/svelte/icons/heading-2';
import Heading3Icon from '@lucide/svelte/icons/heading-3';
import ItalicIcon from '@lucide/svelte/icons/italic';
import ListIcon from '@lucide/svelte/icons/list';
import ListChecksIcon from '@lucide/svelte/icons/list-checks';
import ListOrderedIcon from '@lucide/svelte/icons/list-ordered';
import MinusIcon from '@lucide/svelte/icons/minus';
import PilcrowIcon from '@lucide/svelte/icons/pilcrow';
import QuoteIcon from '@lucide/svelte/icons/quote';
import SquareCodeIcon from '@lucide/svelte/icons/square-code';
import StrikethroughIcon from '@lucide/svelte/icons/strikethrough';
import TableIcon from '@lucide/svelte/icons/table';
import type { Component } from 'svelte';

/**
 * What a doc page can hold. The backend stores Markdown (GitHub-flavoured, no raw HTML), so only
 * elements Markdown can say are offered: no underline, colours or alignment.
 */
export type DocCommand = {
	readonly id: string;
	readonly label: string;
	readonly icon: Component;
	/** Shown in menus, e.g. "⌘B". */
	readonly shortcut?: string;
	readonly run: (editor: Editor) => void;
	readonly isActive: (editor: Editor) => boolean;
};

const chain = (editor: Editor) => editor.chain().focus();

const TEXT: DocCommand = {
	id: 'paragraph',
	label: 'Text',
	icon: PilcrowIcon,
	run: (editor) => chain(editor).setParagraph().run(),
	isActive: (editor) => editor.isActive('paragraph')
};

/** Block types a paragraph can turn into ("Text" in the toolbar, "Turn into" in the menu). */
export const BLOCKS: readonly DocCommand[] = [
	TEXT,
	{
		id: 'h1',
		label: 'Heading 1',
		icon: Heading1Icon,
		shortcut: '#',
		run: (editor) => chain(editor).toggleHeading({ level: 1 }).run(),
		isActive: (editor) => editor.isActive('heading', { level: 1 })
	},
	{
		id: 'h2',
		label: 'Heading 2',
		icon: Heading2Icon,
		shortcut: '##',
		run: (editor) => chain(editor).toggleHeading({ level: 2 }).run(),
		isActive: (editor) => editor.isActive('heading', { level: 2 })
	},
	{
		id: 'h3',
		label: 'Heading 3',
		icon: Heading3Icon,
		shortcut: '###',
		run: (editor) => chain(editor).toggleHeading({ level: 3 }).run(),
		isActive: (editor) => editor.isActive('heading', { level: 3 })
	},
	{
		id: 'bullets',
		label: 'Bulleted list',
		icon: ListIcon,
		shortcut: '-',
		run: (editor) => chain(editor).toggleBulletList().run(),
		isActive: (editor) => editor.isActive('bulletList')
	},
	{
		id: 'numbers',
		label: 'Numbered list',
		icon: ListOrderedIcon,
		shortcut: '1.',
		run: (editor) => chain(editor).toggleOrderedList().run(),
		isActive: (editor) => editor.isActive('orderedList')
	},
	{
		id: 'checklist',
		label: 'Checklist',
		icon: ListChecksIcon,
		shortcut: '[ ]',
		run: (editor) => chain(editor).toggleTaskList().run(),
		isActive: (editor) => editor.isActive('taskList')
	},
	{
		id: 'quote',
		label: 'Quote',
		icon: QuoteIcon,
		shortcut: '>',
		run: (editor) => chain(editor).toggleBlockquote().run(),
		isActive: (editor) => editor.isActive('blockquote')
	},
	{
		id: 'code-block',
		label: 'Code block',
		icon: SquareCodeIcon,
		shortcut: '```',
		run: (editor) => chain(editor).toggleCodeBlock().run(),
		isActive: (editor) => editor.isActive('codeBlock')
	}
];

/** Elements inserted at the cursor. */
export const INSERTS: readonly DocCommand[] = [
	{
		id: 'table',
		label: 'Table',
		icon: TableIcon,
		run: (editor) => chain(editor).insertTable({ rows: 3, cols: 3, withHeaderRow: true }).run(),
		isActive: () => false
	},
	{
		id: 'divider',
		label: 'Divider',
		icon: MinusIcon,
		shortcut: '---',
		run: (editor) => chain(editor).setHorizontalRule().run(),
		isActive: () => false
	}
];

/** Inline formatting of the selection. */
export const MARKS: readonly DocCommand[] = [
	{
		id: 'bold',
		label: 'Bold',
		icon: BoldIcon,
		shortcut: '⌘B',
		run: (editor) => chain(editor).toggleBold().run(),
		isActive: (editor) => editor.isActive('bold')
	},
	{
		id: 'italic',
		label: 'Italic',
		icon: ItalicIcon,
		shortcut: '⌘I',
		run: (editor) => chain(editor).toggleItalic().run(),
		isActive: (editor) => editor.isActive('italic')
	},
	{
		id: 'strike',
		label: 'Strikethrough',
		icon: StrikethroughIcon,
		shortcut: '⌘⇧S',
		run: (editor) => chain(editor).toggleStrike().run(),
		isActive: (editor) => editor.isActive('strike')
	},
	{
		id: 'code',
		label: 'Inline code',
		icon: CodeIcon,
		shortcut: '⌘E',
		run: (editor) => chain(editor).toggleCode().run(),
		isActive: (editor) => editor.isActive('code')
	}
];

/** Rows and columns of the table the cursor is in. */
export const TABLE_EDITS: readonly { id: string; label: string; run: (editor: Editor) => void }[] =
	[
		{
			id: 'row-above',
			label: 'Add row above',
			run: (editor) => chain(editor).addRowBefore().run()
		},
		{ id: 'row-below', label: 'Add row below', run: (editor) => chain(editor).addRowAfter().run() },
		{
			id: 'col-left',
			label: 'Add column left',
			run: (editor) => chain(editor).addColumnBefore().run()
		},
		{
			id: 'col-right',
			label: 'Add column right',
			run: (editor) => chain(editor).addColumnAfter().run()
		},
		{ id: 'row-delete', label: 'Delete row', run: (editor) => chain(editor).deleteRow().run() },
		{
			id: 'col-delete',
			label: 'Delete column',
			run: (editor) => chain(editor).deleteColumn().run()
		},
		{
			id: 'table-delete',
			label: 'Delete table',
			run: (editor) => chain(editor).deleteTable().run()
		}
	];

/** The block the cursor is in, for the toolbar's "Text" dropdown label. */
export function currentBlock(editor: Editor): DocCommand {
	return BLOCKS.slice(1).find((command) => command.isActive(editor)) ?? TEXT;
}
