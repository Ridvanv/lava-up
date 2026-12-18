<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import type { FieldResponse, PlainFieldValue, TaskResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { cn } from '#lib/utils.js';
	import { getTaskActions } from '../../../task-actions.svelte';
	import DateField from '../fields/DateField.svelte';
	import { FIELD_EMPTY, FIELD_TRIGGER, tint } from '../fields/field-classes';
	import InlineText from '../InlineText.svelte';
	import { asList, asText, fieldValue, parseNumber } from './field-value';

	// One custom field's value, edited the way its kind needs (text, number, date, checkbox, URL, email,
	// dropdown, labels, person). `null` clears the value.
	type Props = {
		field: FieldResponse;
		task: TaskResponse;
		today: string;
		disabled: boolean;
		onSave: (value: PlainFieldValue | null) => void;
	};
	let { field, task, today, disabled, onSave }: Props = $props();

	const actions = getTaskActions();
	const value = $derived(fieldValue(task.fields, field.id));
	const text = $derived(asText(value));
	const picked = $derived(asList(value));
	const option = $derived(field.options.find((item) => item.id === value));
	const members = $derived(actions.members[task.group_id] ?? []);
	const person = $derived(members.find((member) => member.user_id === value));

	$effect(() => {
		if (field.kind === 'user') void actions.loadMembers(task.group_id).catch(() => undefined);
	});

	function saveText(next: string): void {
		if (field.kind !== 'number') {
			onSave(next === '' ? null : next);

			return;
		}
		const number = parseNumber(next);

		if (number === undefined) toast.error(`${field.name} takes a number.`);
		else onSave(number);
	}

	function toggleLabel(id: string): void {
		const next = picked.includes(id) ? picked.filter((item) => item !== id) : [...picked, id];

		onSave(next.length === 0 ? null : next);
	}
</script>

{#if field.kind === 'checkbox'}
	<div class="flex h-8 items-center px-2">
		<Checkbox
			checked={value === true}
			{disabled}
			aria-label={field.name}
			onCheckedChange={(checked: boolean) => onSave(checked)}
		/>
	</div>
{:else if field.kind === 'date'}
	<DateField
		value={text === '' ? null : text}
		label="Empty"
		{today}
		{disabled}
		onSave={(next: string | null) => onSave(next)}
	/>
{:else if field.kind === 'dropdown' || field.kind === 'labels' || field.kind === 'user'}
	<DropdownMenu.Root>
		<DropdownMenu.Trigger
			class={cn(FIELD_TRIGGER, 'h-auto min-h-8 flex-wrap py-1')}
			aria-label={field.name}
			{disabled}
		>
			{#if field.kind === 'dropdown' && option !== undefined}
				<span class="rounded px-1.5 py-px text-[12px]" style={tint(option.color)}>
					{option.name}
				</span>
			{:else if field.kind === 'labels' && picked.length > 0}
				{#each field.options.filter((item) => picked.includes(item.id)) as label (label.id)}
					<span class="rounded px-1.5 py-px text-[12px]" style={tint(label.color)}>
						{label.name}
					</span>
				{/each}
			{:else if field.kind === 'user' && person !== undefined}
				<UserAvatar userId={person.user_id} name={person.display_name} />{person.display_name}
			{:else}
				<span class={FIELD_EMPTY}>Empty</span>
			{/if}
		</DropdownMenu.Trigger>
		<DropdownMenu.Content align="start" class="max-h-72 w-56 overflow-y-auto">
			{#if field.kind === 'user'}
				{#each members as member (member.user_id)}
					<DropdownMenu.Item onSelect={() => onSave(member.user_id)}>
						<UserAvatar userId={member.user_id} name={member.display_name} />{member.display_name}
						{#if member.user_id === value}<CheckIcon class="ml-auto size-3.5 text-lava2" />{/if}
					</DropdownMenu.Item>
				{/each}
			{:else}
				{#each field.options as item (item.id)}
					<DropdownMenu.Item
						closeOnSelect={field.kind === 'dropdown'}
						onSelect={() => (field.kind === 'labels' ? toggleLabel(item.id) : onSave(item.id))}
					>
						<span class="rounded px-1.5 py-px text-[12px]" style={tint(item.color)}>
							{item.name}
						</span>
						{#if item.id === value || picked.includes(item.id)}<CheckIcon
								class="ml-auto size-3.5 text-lava2"
							/>{/if}
					</DropdownMenu.Item>
				{/each}
			{/if}
			<DropdownMenu.Separator />
			<DropdownMenu.Item disabled={value === undefined} onSelect={() => onSave(null)}>
				Clear
			</DropdownMenu.Item>
		</DropdownMenu.Content>
	</DropdownMenu.Root>
{:else}
	<div class={cn('text-[13px]', field.kind === 'number' && 'tnum')}>
		<InlineText
			value={text}
			label={field.name}
			placeholder="Empty"
			{disabled}
			allowEmpty
			onSave={saveText}
		/>
	</div>
{/if}
