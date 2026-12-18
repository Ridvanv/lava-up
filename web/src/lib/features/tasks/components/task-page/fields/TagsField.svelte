<script lang="ts">
	import PlusIcon from '@lucide/svelte/icons/plus';
	import XIcon from '@lucide/svelte/icons/x';
	import { toast } from 'svelte-sonner';
	import type { TagLabelResponse, TaskResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Carousel from '#lib/components/ui/carousel/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { cn } from '#lib/utils.js';
	import { getTaskActions } from '../../../task-actions.svelte';
	import TagOptions from '../../TagOptions.svelte';
	import { FIELD_EMPTY, FIELD_TRIGGER, tint } from './field-classes';

	// Every tag of the task as a chip (× on hover removes it) in a carousel: each at its own width (about two and a half fit),
	// the arrows (or a drag) scroll to the rest. "+" opens the same picker as the row's tag button.
	type Props = { task: TaskResponse; disabled?: boolean };
	let { task, disabled = false }: Props = $props();

	const actions = getTaskActions();
	/** Arrows only once there is more than fits. */
	const scrolls = $derived(task.tags.length > 2);
	const ARROW =
		'static size-6 shrink-0 translate-y-0 rounded-md border-line bg-card2 text-ink2 shadow-none hover:bg-hover hover:text-ink disabled:opacity-30 dark:border-line dark:bg-card2 dark:hover:bg-hover [&_svg]:size-3.5';

	function remove(tag: TagLabelResponse): void {
		actions
			.toggleTag(task, tag)
			.catch((error: unknown) => toast.error(describeApiError(error, 'Could not remove the tag.')));
	}
</script>

<div class="group/field flex min-w-0 items-center gap-1 py-1">
	{#if task.tags.length > 0}
		<Carousel.Root
			opts={{ align: 'start', dragFree: true, containScroll: 'trimSnaps' }}
			class="flex min-w-0 flex-1 items-center gap-1 [&>[data-slot=carousel-content]]:min-w-0 [&>[data-slot=carousel-content]]:flex-1"
			aria-label="Tags"
		>
			{#if scrolls}
				<Carousel.Previous class={ARROW} />
			{/if}
			<Carousel.Content class="-ms-1" aria-live="polite">
				{#each task.tags as tag (tag.id)}
					<Carousel.Item class="max-w-36 basis-auto ps-1">
						<span
							class="group/tag flex h-6 min-w-0 items-center rounded px-2 text-[12px] focus-within:pr-1 hover:pr-1"
							style={tint(tag.color)}
							title={tag.name}
						>
							<span class="min-w-0 flex-1 truncate">{tag.name}</span>
							{#if !disabled}
								<Button
									variant="ghost"
									class="h-4 w-0 min-w-0 shrink-0 overflow-hidden rounded p-0 text-current opacity-0 group-hover/tag:ms-1 group-hover/tag:w-4 group-hover/tag:opacity-100 hover:bg-black/20 hover:text-current focus-visible:ms-1 focus-visible:w-4 focus-visible:opacity-100 active:translate-y-0 dark:hover:bg-black/20"
									aria-label={`Remove tag ${tag.name}`}
									onclick={() => remove(tag)}
								>
									<XIcon class="size-3" />
								</Button>
							{/if}
						</span>
					</Carousel.Item>
				{/each}
			</Carousel.Content>
			{#if scrolls}
				<Carousel.Next class={ARROW} />
			{/if}
		</Carousel.Root>
	{/if}
	<Popover.Root>
		<Popover.Trigger
			class={cn(
				FIELD_TRIGGER,
				task.tags.length > 0 &&
					'size-6 shrink-0 justify-center px-0 text-ink3 opacity-0 group-hover/field:opacity-100 focus-visible:opacity-100 data-[state=open]:opacity-100'
			)}
			aria-label="Add tags"
			{disabled}
		>
			{#if task.tags.length === 0}
				<span class={FIELD_EMPTY}>Empty</span>
			{:else}
				<PlusIcon class="size-3.5" />
			{/if}
		</Popover.Trigger>
		<Popover.Content align="start" class="w-64 p-0">
			<TagOptions {task} />
		</Popover.Content>
	</Popover.Root>
</div>
