<script lang="ts">
	import ClipboardCheckIcon from '@lucide/svelte/icons/clipboard-check';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { workNotePrompt } from './work-note-prompt.svelte';

	const pending = $derived(workNotePrompt.pending);
	let note = $state('');
	const MAX = 5000;

	$effect(() => {
		if (pending !== null) note = '';
	});

	function submit(): void {
		if (note.trim() === '') return;
		workNotePrompt.answer(note);
	}
</script>

<Dialog.Root
	open={pending !== null}
	onOpenChange={(open: boolean) => {
		if (!open) workNotePrompt.answer(null);
	}}
>
	<Dialog.Content class="gap-0 p-0 sm:max-w-[540px]">
		{#if pending !== null}
			<Dialog.Header class="gap-3 border-b border-line px-6 py-5">
				<div class="flex items-center gap-3">
					<span class="flex size-9 items-center justify-center rounded-lg bg-lava/12 text-lava2">
						<ClipboardCheckIcon class="size-[18px]" />
					</span>
					<div class="grid gap-0.5">
						<Dialog.Title>What did you do?</Dialog.Title>
						<Dialog.Description>
							Moving to
							<span class="inline-flex items-center gap-1.5 font-medium text-ink">
								<span class="size-2 rounded-full" style:background={pending.statusColor}></span>
								{pending.statusName}
							</span>
							needs a work note.
						</Dialog.Description>
					</div>
				</div>
			</Dialog.Header>
			<form
				class="grid gap-4 px-6 py-5"
				onsubmit={(event: SubmitEvent) => {
					event.preventDefault();
					submit();
				}}
			>
				<p class="truncate rounded-lg bg-card2/60 px-3 py-2 text-[13px] text-ink2">
					<span class="font-mono text-[12px] text-ink3">{pending.taskKey}</span>
					{pending.taskTitle}
				</p>
				<div class="grid gap-1.5">
					<Label for="work-note">Work note</Label>
					<Textarea
						id="work-note"
						rows={6}
						maxlength={MAX}
						placeholder="What changed, how you tested it, and anything the reviewer should know."
						bind:value={note}
						onkeydown={(event: KeyboardEvent) => {
							if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
								event.preventDefault();
								submit();
							}
						}}
					/>
					<p class="flex justify-between text-[11.5px] text-ink3">
						<span>It shows in the task's Work log tab.</span>
						<span class="tnum">{note.length} / {MAX}</span>
					</p>
				</div>
				<Dialog.Footer class="-mx-6 -mb-5 rounded-b-xl px-6 py-3">
					<Button variant="ghost" type="button" onclick={() => workNotePrompt.answer(null)}>
						Cancel
					</Button>
					<Button type="submit" disabled={note.trim() === ''}>Save and move</Button>
				</Dialog.Footer>
			</form>
		{/if}
	</Dialog.Content>
</Dialog.Root>
