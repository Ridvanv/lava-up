/**
 * A doc page's body in the editor (ClickUp's doc typography on Lava Up's dark theme): larger than a
 * task description, with checklists, tables and the placeholder of an empty line.
 */
export const DOC_PROSE = [
	'text-[15px] leading-[1.7] text-ink outline-none',
	'[&_p]:my-1.5',
	'[&_h1]:mt-8 [&_h1]:mb-2 [&_h1]:text-[28px] [&_h1]:leading-tight [&_h1]:font-semibold',
	'[&_h2]:mt-7 [&_h2]:mb-1.5 [&_h2]:text-[22px] [&_h2]:leading-tight [&_h2]:font-semibold',
	'[&_h3]:mt-5 [&_h3]:mb-1 [&_h3]:text-[18px] [&_h3]:font-semibold',
	'[&_a]:text-lava2 [&_a]:underline [&_a]:underline-offset-2',
	'[&_strong]:font-semibold',
	// "@Name" mentions: a chip that opens the person's profile.
	'[&_[data-mention]]:cursor-pointer [&_[data-mention]]:rounded [&_[data-mention]]:bg-lava/15 [&_[data-mention]]:px-1 [&_[data-mention]]:py-px [&_[data-mention]]:font-medium [&_[data-mention]]:text-lava2 [&_[data-mention]:hover]:bg-lava/25',
	// A task referenced by key (`task:WEB-12`, e.g. in a generated delivery document): a chip, like a mention.
	'[&_[data-ref=task]]:rounded [&_[data-ref=task]]:bg-lava/15 [&_[data-ref=task]]:px-1 [&_[data-ref=task]]:py-px [&_[data-ref=task]]:font-medium [&_[data-ref=task]]:text-lava2',
	'[&_code]:rounded [&_code]:bg-hover [&_code]:px-1 [&_code]:py-0.5 [&_code]:font-mono [&_code]:text-[13px]',
	'[&_pre]:my-3 [&_pre]:overflow-x-auto [&_pre]:rounded-lg [&_pre]:border [&_pre]:border-line2 [&_pre]:bg-app [&_pre]:p-4',
	'[&_pre_code]:bg-transparent [&_pre_code]:p-0',
	'[&_blockquote]:my-3 [&_blockquote]:border-l-[3px] [&_blockquote]:border-lava/60 [&_blockquote]:pl-4 [&_blockquote]:text-ink2',
	'[&_hr]:my-6 [&_hr]:border-line',
	'[&_ul]:my-1.5 [&_ul]:list-disc [&_ul]:pl-6 [&_ol]:my-1.5 [&_ol]:list-decimal [&_ol]:pl-6 [&_li]:my-0.5 [&_li_p]:my-0',
	// Checklists: a checkbox per item, done items struck through.
	'[&_ul[data-type=taskList]]:list-none [&_ul[data-type=taskList]]:pl-0.5',
	'[&_ul[data-type=taskList]>li]:flex [&_ul[data-type=taskList]>li]:items-start [&_ul[data-type=taskList]>li]:gap-2',
	'[&_ul[data-type=taskList]>li>label]:mt-[5px] [&_ul[data-type=taskList]>li>div]:flex-1',
	'[&_ul[data-type=taskList]_input]:size-4 [&_ul[data-type=taskList]_input]:accent-[var(--color-lava)]',
	'[&_li[data-checked=true]>div]:text-ink3 [&_li[data-checked=true]>div]:line-through',
	// Tables.
	'[&_table]:my-3 [&_table]:w-full [&_table]:border-collapse [&_table]:text-[14px]',
	'[&_td]:border [&_td]:border-line [&_td]:px-3 [&_td]:py-1.5 [&_td]:align-top',
	'[&_th]:border [&_th]:border-line [&_th]:bg-card2 [&_th]:px-3 [&_th]:py-1.5 [&_th]:text-left [&_th]:font-semibold',
	'[&_.selectedCell]:bg-lava/15',
	// Placeholder of the empty line the cursor is on.
	'[&_.is-empty]:before:pointer-events-none [&_.is-empty]:before:float-left [&_.is-empty]:before:h-0 [&_.is-empty]:before:text-ink3 [&_.is-empty]:before:content-[attr(data-placeholder)]'
].join(' ');

/**
 * A page body rendered from Markdown (a shared doc, read-only): the editor's typography, with GFM's task
 * list items (`<li><input type=checkbox>`) laid out like the editor's checklist.
 */
export const SHARED_DOC_PROSE = [
	DOC_PROSE,
	'[&_li:has(>input)]:-ml-6 [&_li:has(>input)]:list-none',
	'[&_li>input]:mr-2 [&_li>input]:size-4 [&_li>input]:translate-y-[3px] [&_li>input]:accent-[var(--color-lava)]'
].join(' ');
