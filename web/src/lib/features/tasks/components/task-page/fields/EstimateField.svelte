<script lang="ts">
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getTaskPage } from '../../../task-page-state.svelte';
	import { formatMinutes, parseEstimate } from '../../../time-format';
	import { FIELD_EMPTY, FIELD_TRIGGER } from './field-classes';

	// Time estimate (`PUT /tasks/{id}/time-estimate`): typed as "3h 20m", "90m" or "2" (hours).
	let { disabled = false }: { disabled?: boolean } = $props();

	const page = getTaskPage();
	let open = $state(false);
	let draft = $state('');
	let invalid = $state(false);

	const own = $derived(page.time?.estimate_minutes ?? null);
	const total = $derived(page.time?.total_estimate_minutes ?? 0);

	$effect(() => {
		if (!open) return;
		draft = own === null ? '' : formatMinutes(own);
		invalid = false;
	});

	function save(minutes: number | null): void {
		open = false;
		page
			.setEstimate(minutes)
			.catch((error: unknown) =>
				toast.error(describeApiError(error, 'Could not change the time estimate.'))
			);
	}

	function submit(): void {
		if (draft.trim() === '') {
			save(null);

			return;
		}
		const minutes = parseEstimate(draft);

		if (minutes === null) invalid = true;
		else save(minutes);
	}
</script>

<Popover.Root bind:open>
	<Popover.Trigger class={FIELD_TRIGGER} aria-label="Time estimate" {disabled}>
		{#if own === null}
			<span class={FIELD_EMPTY}>Empty</span>
		{:else}
			<span class="tnum">{formatMinutes(own)}</span>
		{/if}
		{#if total > (own ?? 0)}
			<span class="text-[12px] text-ink3 tnum">· {formatMinutes(total)} with subtasks</span>
		{/if}
	</Popover.Trigger>
	<Popover.Content align="start" class="w-64 p-2">
		<form
			class="grid gap-2"
			onsubmit={(event) => {
				event.preventDefault();
				submit();
			}}
		>
			<Input
				bind:value={draft}
				autofocus
				placeholder="e.g. 3h 20m"
				aria-label="Time estimate"
				aria-invalid={invalid}
				class="h-8 text-[13px]"
			/>
			{#if invalid}
				<p class="text-[12px] text-bad">Type hours and minutes, like 3h 20m or 90m.</p>
			{/if}
			<div class="flex items-center gap-1">
				<Button
					variant="ghost"
					size="sm"
					class="text-ink3"
					disabled={own === null}
					onclick={() => save(null)}
				>
					Clear
				</Button>
				<Button size="sm" type="submit" class="ml-auto">Save</Button>
			</div>
		</form>
	</Popover.Content>
</Popover.Root>
