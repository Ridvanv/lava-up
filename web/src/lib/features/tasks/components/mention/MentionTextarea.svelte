<script lang="ts">
	import { tick } from 'svelte';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { cn } from '#lib/utils.js';
	import { insertMention, mentionQuery, type Mentionable } from '../../mention-text';
	import MentionMenu from '../task-page/feed/MentionMenu.svelte';

	// A plain text box where "@" opens the given people (the list's members), like the comment box.
	// It shows "@Name"; the caller encodes it with `encodeMentions(value, picked)` into `<@user-id>`.
	type Props = {
		members: readonly Mentionable[];
		rows?: number;
		value: string;
		picked: Mentionable[];
		label: string;
		placeholder?: string;
		class?: string;
	};
	let {
		members,
		rows = 2,
		value = $bindable(),
		picked = $bindable(),
		label,
		placeholder,
		class: className
	}: Props = $props();

	let box = $state<HTMLTextAreaElement | null>(null);
	let mention = $state<{ start: number; query: string } | null>(null);
	let active = $state(0);

	const people = $derived(
		mention === null
			? []
			: members
					.filter((member) =>
						member.display_name.toLowerCase().includes((mention?.query ?? '').toLowerCase())
					)
					.slice(0, 8)
	);

	function track(): void {
		mention = box === null ? null : mentionQuery(value, box.selectionStart);
		active = 0;
	}

	async function pick(person: Mentionable): Promise<void> {
		if (mention === null || box === null) return;
		const next = insertMention(value, mention.start, box.selectionStart, person);

		value = next.text;
		picked = [...picked.filter((item) => item.user_id !== person.user_id), person];
		mention = null;
		await tick();
		box.setSelectionRange(next.caret, next.caret);
		box.focus();
	}

	function onKeydown(event: KeyboardEvent): void {
		if (event.key === 'Escape' && mention !== null) {
			event.preventDefault();
			event.stopPropagation();
			mention = null;

			return;
		}
		if (mention === null || people.length === 0) return;
		if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
			event.preventDefault();
			active = (active + (event.key === 'ArrowDown' ? 1 : people.length - 1)) % people.length;
		} else if (event.key === 'Enter' || event.key === 'Tab') {
			event.preventDefault();
			const person = people[active];

			if (person !== undefined) void pick(person);
		}
	}
</script>

<div class="relative">
	{#if mention !== null}
		<MentionMenu {people} {active} onPick={(person: Mentionable) => void pick(person)} />
	{/if}
	<Textarea
		bind:ref={box}
		bind:value
		{rows}
		{placeholder}
		aria-label={label}
		class={cn('min-h-14 resize-none text-[13px]', className)}
		oninput={track}
		onclick={track}
		onkeydown={onKeydown}
		onblur={() => (mention = null)}
	/>
</div>
