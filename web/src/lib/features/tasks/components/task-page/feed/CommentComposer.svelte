<script lang="ts">
	import SendIcon from '@lucide/svelte/icons/send-horizontal';
	import { refreshAll } from '$app/navigation';
	import { tick } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import {
		encodeMentions,
		insertMention,
		mentionQuery,
		type Mentionable
	} from '../../../mention-text';
	import { getTaskActions } from '../../../task-actions.svelte';
	import MentionMenu from './MentionMenu.svelte';

	// The comment box at the bottom of the feed. Markdown; Enter sends, Shift+Enter adds a line, "@" mentions
	// someone of this list (shown as @Name, sent as the backend's `<@user-id>`).
	type Props = { taskId: string; groupId: string };
	let { taskId, groupId }: Props = $props();

	const app = getAppProvider();
	const actions = getTaskActions();
	let body = $state('');
	let posting = $state(false);
	let box = $state<HTMLTextAreaElement | null>(null);
	let mention = $state<{ start: number; query: string } | null>(null);
	let active = $state(0);
	/** People picked with "@", to encode when sending. */
	let picked: Mentionable[] = [];

	const people = $derived(
		mention === null
			? []
			: (actions.members[groupId] ?? [])
					.filter((member) =>
						member.display_name.toLowerCase().includes((mention?.query ?? '').toLowerCase())
					)
					.slice(0, 8)
	);

	function track(): void {
		mention = box === null ? null : mentionQuery(body, box.selectionStart);
		active = 0;
	}

	async function pick(person: Mentionable): Promise<void> {
		if (mention === null || box === null) return;
		const next = insertMention(body, mention.start, box.selectionStart, person);

		body = next.text;
		picked = [...picked.filter((item) => item.user_id !== person.user_id), person];
		mention = null;
		await tick();
		box.setSelectionRange(next.caret, next.caret);
		box.focus();
	}

	function onKeydown(event: KeyboardEvent): void {
		if (mention !== null && people.length > 0) {
			if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
				event.preventDefault();
				active = (active + (event.key === 'ArrowDown' ? 1 : people.length - 1)) % people.length;

				return;
			}
			if (event.key === 'Enter' || event.key === 'Tab') {
				event.preventDefault();
				const person = people[active];

				if (person !== undefined) void pick(person);

				return;
			}
		}
		if (event.key === 'Escape') mention = null;
		if (event.key === 'Enter' && !event.shiftKey) {
			event.preventDefault();
			void post();
		}
	}

	async function post(): Promise<void> {
		const text = encodeMentions(body.trim(), picked);

		if (text === '' || posting) return;
		posting = true;
		try {
			await app.api.comments.create(taskId, { body: text });
			body = '';
			picked = [];
			await refreshAll();
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not post the comment.'));
		} finally {
			posting = false;
		}
	}
</script>

<form
	class="relative rounded-lg border border-line bg-card2/45 focus-within:border-lava/60"
	onsubmit={(event) => {
		event.preventDefault();
		void post();
	}}
>
	{#if mention !== null}
		<MentionMenu {people} {active} onPick={(person: Mentionable) => void pick(person)} />
	{/if}
	<Textarea
		bind:ref={box}
		bind:value={body}
		rows={2}
		placeholder="Write a comment… type @ to mention someone"
		aria-label="Write a comment"
		class="max-h-48 min-h-12 resize-none border-0 bg-transparent px-3 pt-2.5 text-[13.5px] text-ink shadow-none placeholder:text-ink3 focus-visible:ring-0 dark:bg-transparent"
		oninput={track}
		onclick={track}
		onkeydown={onKeydown}
		onblur={() => (mention = null)}
	/>
	<div class="flex items-center justify-between px-2 pb-2">
		<span class="pl-1 text-[11.5px] text-ink3">
			Markdown · @ to mention · Shift+Enter for a new line
		</span>
		<Button
			size="icon"
			type="submit"
			aria-label="Send comment"
			disabled={posting || body.trim() === ''}
		>
			<SendIcon class="size-3.5" />
		</Button>
	</div>
</form>
