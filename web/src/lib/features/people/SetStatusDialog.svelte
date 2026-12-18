<script lang="ts">
	import CornerDownLeftIcon from '@lucide/svelte/icons/corner-down-left';
	import SmilePlusIcon from '@lucide/svelte/icons/smile-plus';
	import XIcon from '@lucide/svelte/icons/x';
	import type { EmojiResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import Emoji from '#lib/features/chat/Emoji.svelte';
	import EmojiPicker from '#lib/features/chat/EmojiPicker.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { getPresence } from './presence.svelte';
	import {
		asClearAfter,
		CLEAR_AFTER_LABEL,
		clearAt,
		nextMonday,
		type ClearAfter
	} from './profile-text';

	let { open = $bindable(false) }: { open?: boolean } = $props();

	const presence = getPresence();
	const user = getUserProvider();
	const mine = $derived(user.me === null ? null : (presence?.get(user.me.id) ?? null));

	type Preset = {
		emoji: string;
		text: string;
		hint: string;
		until: () => Date | null;
		choice: ClearAfter | null;
	};
	const PRESETS: readonly Preset[] = [
		{
			emoji: '📆',
			text: 'In a meeting',
			hint: 'for an hour',
			until: () => clearAt('1h'),
			choice: '1h'
		},
		{
			emoji: '📚',
			text: 'Focusing',
			hint: 'for 4 hours',
			until: () => clearAt('4h'),
			choice: '4h'
		},
		{
			emoji: '🤒',
			text: 'Sick',
			hint: 'OOO for today',
			until: () => clearAt('today'),
			choice: 'today'
		},
		{
			emoji: '🏝️',
			text: 'Vacation',
			hint: 'OOO until Monday',
			until: () => nextMonday(),
			choice: null
		}
	];

	let emoji = $state<string | null>(null);
	let text = $state('');
	let clearChoice = $state<ClearAfter>('today');
	/** A preset's own end time ("until Monday") until the person picks another. */
	let presetUntil = $state<Date | null>(null);
	let saving = $state(false);

	$effect(() => {
		if (!open) return;
		emoji = mine?.status?.emoji ?? null;
		text = mine?.status?.text ?? '';
		const expires = mine?.status?.expires_at ?? null;

		clearChoice = mine?.status && expires === null ? 'never' : 'today';
		presetUntil = expires === null ? null : new Date(expires);
	});

	function usePreset(preset: Preset): void {
		emoji = preset.emoji;
		text = preset.text;
		presetUntil = preset.until();
		if (preset.choice !== null) clearChoice = preset.choice;
	}

	const empty = $derived(emoji === null && text.trim() === '');

	async function save(): Promise<void> {
		if (presence === null || empty || saving) return;
		saving = true;
		try {
			const until = presetUntil ?? clearAt(clearChoice);

			await presence.setStatus({
				emoji,
				text: text.trim() === '' ? null : text.trim(),
				expires_at: until === null ? null : until.toISOString()
			});
			open = false;
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not set your status.'));
		} finally {
			saving = false;
		}
	}

	async function clear(): Promise<void> {
		if (presence === null || user.me === null) return;
		await presence.clearStatus(user.me.id).catch(() => undefined);
		open = false;
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="gap-0 p-0 sm:max-w-[460px]" showCloseButton={false}>
		<Dialog.Header class="flex-row items-center justify-between px-5 pt-5 pb-3">
			<Dialog.Title>Set status</Dialog.Title>
			<Dialog.Close>
				{#snippet child({ props })}
					<Button {...props} variant="ghost" size="icon-sm" class="rounded-full" aria-label="Close">
						<XIcon />
					</Button>
				{/snippet}
			</Dialog.Close>
		</Dialog.Header>
		<form
			class="grid gap-4 px-5 pb-4"
			onsubmit={(event: SubmitEvent) => {
				event.preventDefault();
				void save();
			}}
		>
			<div class="flex items-center gap-2">
				<EmojiPicker
					triggerClass="size-9 shrink-0"
					triggerLabel={emoji === null ? 'Add emoji' : 'Change emoji'}
					align="start"
					side="bottom"
					onPick={(picked: EmojiResponse) => (emoji = picked.glyph)}
				>
					{#snippet trigger()}
						{#if emoji !== null}<Emoji glyph={emoji} class="size-5" />{:else}<SmilePlusIcon
								class="text-ink3"
							/>{/if}
					{/snippet}
				</EmojiPicker>
				<Input
					bind:value={text}
					placeholder="What's on your mind?"
					maxlength={100}
					class="h-9"
					aria-label="Status"
				/>
			</div>

			<div class="grid gap-0.5">
				<p class="pb-1 text-[12px] text-ink3">For your team</p>
				{#each PRESETS as preset (preset.text)}
					<Button
						variant="ghost"
						class="h-8 justify-start gap-2.5 px-2 font-normal"
						onclick={() => usePreset(preset)}
					>
						<Emoji glyph={preset.emoji} class="size-[18px]" />
						<span class="text-ink">{preset.text}</span>
						<span class="text-ink3">— {preset.hint}</span>
					</Button>
				{/each}
			</div>

			<div class="flex items-center gap-3">
				<span id="status-clear" class="text-[12.5px] text-ink2">Clear after</span>
				<Select.Root
					type="single"
					value={clearChoice}
					onValueChange={(value: string) => {
						clearChoice = asClearAfter(value);
						presetUntil = null;
					}}
				>
					<Select.Trigger aria-labelledby="status-clear" class="h-8 w-40">
						{presetUntil === null
							? CLEAR_AFTER_LABEL[clearChoice]
							: presetUntil.toLocaleDateString(undefined, {
									weekday: 'short',
									hour: 'numeric',
									minute: '2-digit'
								})}
					</Select.Trigger>
					<Select.Content>
						{#each Object.entries(CLEAR_AFTER_LABEL) as [value, label] (value)}
							<Select.Item {value} {label}>{label}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
		</form>
		<Dialog.Footer class="m-0 flex-row items-center border-t border-line px-5 py-3">
			{#if mine?.status}
				<Button variant="ghost" class="mr-auto text-ink2" onclick={() => void clear()}>
					Clear status
				</Button>
			{/if}
			<Button variant="ghost" onclick={() => (open = false)}>Cancel</Button>
			<Button class={cn('gap-1.5')} disabled={empty || saving} onclick={() => void save()}>
				Save <CornerDownLeftIcon class="size-3.5" />
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
