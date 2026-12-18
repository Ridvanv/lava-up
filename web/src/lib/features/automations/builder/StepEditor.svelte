<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import XIcon from '@lucide/svelte/icons/x';
	import type { GroupMemberResponse, StatusResponse, TaskPriority } from '@lavaup/sdk/rest';
	import { PriorityIcon, PRIORITY_LABELS } from '#lib/components/custom/priority-icon/index.js';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import {
		DRAFT_ACTIONS,
		mentionedIn,
		type DraftAction,
		type DraftStep
	} from '#lib/features/tasks/automation-draft.js';
	import MentionTextarea from '#lib/features/tasks/components/mention/MentionTextarea.svelte';
	import type { Mentionable } from '#lib/features/tasks/mention-text.js';
	import StatusChips from './StatusChips.svelte';
	import { chipClass } from './chip';

	// One "Then" card: what to do, and what that action needs (status, priority, comment, people…).
	type Props = {
		step: DraftStep;
		first: boolean;
		statuses: readonly StatusResponse[];
		members: readonly GroupMemberResponse[];
		/** A change to this step; the builder applies it to the latest draft, so two quick changes
		 * (picking a person sets the text, then the tagged people) never overwrite each other. */
		onChange: (patch: Partial<DraftStep>) => void;
		/** Null when it is the only step (an automation needs one). */
		onRemove: (() => void) | null;
	};
	let { step, first, statuses, members, onChange, onRemove }: Props = $props();

	const PRIORITIES: readonly TaskPriority[] = ['urgent', 'high', 'normal', 'low'];
	const TEXT_LABELS: Partial<Record<DraftAction, string>> = {
		create_subtask: 'Subtask title',
		add_checklist: 'Checklist name'
	};
	const label = $derived(DRAFT_ACTIONS.find((option) => option.kind === step.action)?.label);
	const textLabel = $derived(TEXT_LABELS[step.action]);
	const tagged = $derived(mentionedIn(step));
	const update = (patch: Partial<DraftStep>) => onChange(patch);

	function isAction(value: string): value is DraftAction {
		return DRAFT_ACTIONS.some((option) => option.kind === value);
	}

	function togglePerson(person: Mentionable): void {
		const has = step.people.some((item) => item.user_id === person.user_id);

		update({
			people: has
				? step.people.filter((item) => item.user_id !== person.user_id)
				: [...step.people, { user_id: person.user_id, display_name: person.display_name }]
		});
	}
</script>

<Card.Root class="gap-0 bg-panel py-0 ring-line" aria-label={`Action: ${label ?? ''}`}>
	<header class="flex items-center gap-2 border-b border-line2 px-4 py-2.5">
		<span class="text-[11px] font-semibold tracking-[0.06em] text-ink3 uppercase">
			{first ? 'Then' : 'And'}
		</span>
		<Select.Root
			type="single"
			value={step.action}
			onValueChange={(value: string) => {
				if (isAction(value)) update({ action: value });
			}}
		>
			<Select.Trigger size="sm" class="h-7 min-w-40 text-[13px] font-medium" aria-label="Action">
				{label}
			</Select.Trigger>
			<Select.Content>
				{#each DRAFT_ACTIONS as option (option.kind)}
					<Select.Item value={option.kind} label={option.label}>{option.label}</Select.Item>
				{/each}
			</Select.Content>
		</Select.Root>
		{#if onRemove !== null}
			<Button
				variant="ghost"
				size="icon-sm"
				class="ml-auto text-ink3"
				aria-label="Remove this action"
				onclick={onRemove}
			>
				<XIcon />
			</Button>
		{/if}
	</header>
	<div class="grid gap-3 px-4 py-3.5">
		{#if step.action === 'set_status'}
			<StatusChips
				{statuses}
				selected={step.statusId}
				onPick={(id: string | null) => update({ statusId: id })}
			/>
		{:else if step.action === 'set_priority'}
			<div class="flex flex-wrap gap-1.5" role="group" aria-label="Priority">
				{#each PRIORITIES as option (option)}
					<Button
						variant="ghost"
						aria-pressed={step.priority === option}
						class={chipClass(step.priority === option)}
						onclick={() => update({ priority: option })}
					>
						<PriorityIcon priority={option} showLabel={false} />{PRIORITY_LABELS[option]}
					</Button>
				{/each}
			</div>
		{:else if step.action === 'post_comment'}
			<MentionTextarea
				{members}
				rows={4}
				bind:value={() => step.text, (text: string) => update({ text })}
				bind:picked={() => [...step.people], (people: Mentionable[]) => update({ people })}
				label="Comment"
				placeholder="Write the comment… type @ to tag someone, e.g. “Ready for review, @Ana please take a look”"
			/>
			<div class="flex flex-wrap items-center gap-x-4 gap-y-2">
				<span class="text-[12px] text-ink3">
					{#if tagged.length === 0}
						Nobody tagged yet: type <span class="font-mono text-ink2">@</span> to tag a reviewer.
					{:else}
						Tags {tagged.map((person) => `@${person.display_name}`).join(', ')}
					{/if}
				</span>
				<label class="flex items-center gap-2 text-[12.5px] text-ink2">
					<Checkbox
						checked={step.assignMentioned}
						onCheckedChange={(next: boolean) => update({ assignMentioned: next })}
					/>
					Also assign the people it tags
				</label>
			</div>
		{:else if step.action === 'add_assignee'}
			<div class="flex flex-wrap gap-1.5" role="group" aria-label="People to assign">
				{#each members as member (member.user_id)}
					{@const on = step.people.some((person) => person.user_id === member.user_id)}
					<Button
						variant="ghost"
						aria-pressed={on}
						class={chipClass(on)}
						onclick={() => togglePerson(member)}
					>
						<UserAvatar userId={member.user_id} name={member.display_name} size="xs" />
						{member.display_name}
					</Button>
				{:else}
					<p class="text-[12.5px] text-ink3">This list has no active members to assign.</p>
				{/each}
			</div>
		{:else if textLabel !== undefined}
			<Input
				bind:value={() => step.text, (text: string) => update({ text })}
				maxlength={500}
				placeholder={textLabel}
				aria-label={textLabel}
				class="h-8 text-[13px]"
			/>
		{:else if step.action === 'notify'}
			<p class="text-[12.5px] text-ink3">Everyone watching the task gets a notification.</p>
		{:else if step.action === 'move_to_backlog'}
			<p class="text-[12.5px] text-ink3">
				The task leaves its sprint and goes back to the backlog.
			</p>
		{/if}
	</div>
</Card.Root>
