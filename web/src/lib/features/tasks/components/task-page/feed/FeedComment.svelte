<script lang="ts">
	import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
	import type { CommentResponse } from '@lavaup/sdk/rest';
	import { refreshAll } from '$app/navigation';
	import { tick } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import PresenceAvatar from '#lib/features/people/PresenceAvatar.svelte';
	import UserProfileTrigger from '#lib/features/people/UserProfileTrigger.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { markdownHtml } from '../../../markdown-html';
	import { decodeMentions, encodeMentions } from '../../../mention-text';
	import { PROSE } from '../prose-classes';

	// One comment in the feed: avatar, name, time, Markdown body. The author can edit or delete it from ⋯.
	type Props = { comment: CommentResponse; mine: boolean };
	let { comment, mine }: Props = $props();

	const app = getAppProvider();
	let editing = $state(false);
	let confirming = $state(false);
	let draft = $state('');
	let busy = $state(false);
	let card = $state<HTMLElement | null>(null);

	// The edit box and the delete question open below the text: keep them in view in the feed.
	$effect(() => {
		if (editing || confirming) void tick().then(() => card?.scrollIntoView({ block: 'nearest' }));
	});
	const name = $derived(comment.author?.display_name ?? 'Automation');
	const time = (iso: string) =>
		new Intl.DateTimeFormat('en-US', { hour: 'numeric', minute: '2-digit' }).format(new Date(iso));

	async function run(work: () => Promise<unknown>, failure: string): Promise<void> {
		busy = true;
		try {
			await work();
			editing = false;
			confirming = false;
			await refreshAll();
		} catch (problem) {
			toast.error(describeApiError(problem, failure));
		} finally {
			busy = false;
		}
	}

	function save(): void {
		const body = encodeMentions(draft.trim(), comment.mentions);

		if (body === '' || body === comment.body) {
			editing = false;

			return;
		}
		void run(() => app.api.comments.update(comment.id, { body }), 'Could not edit the comment.');
	}
</script>

<article bind:this={card} class="group/comment flex gap-2.5">
	{#if comment.author}
		<PresenceAvatar userId={comment.author.user_id} {name} size="default" />
	{:else}
		<UserAvatar userId={comment.id} {name} size="default" />
	{/if}
	<div class="min-w-0 flex-1">
		<header class="flex h-6 items-center gap-2 text-[13px]">
			{#if comment.author}
				<UserProfileTrigger person={comment.author} class="rounded-sm">
					<span class="font-semibold text-ink hover:underline">{name}</span>
				</UserProfileTrigger>
			{:else}
				<span class="font-semibold text-ink">{name}</span>
			{/if}
			<time class="text-[12px] text-ink3 tnum" datetime={comment.created_at}>
				{time(comment.created_at)}
			</time>
			{#if comment.edited_at !== null}<span class="text-[12px] text-ink3">(edited)</span>{/if}
			{#if mine && !editing}
				<DropdownMenu.Root>
					<DropdownMenu.Trigger
						class="ml-auto flex size-6 items-center justify-center rounded-md text-ink3 opacity-0 group-hover/comment:opacity-100 hover:bg-hover focus-visible:opacity-100 data-[state=open]:opacity-100"
						aria-label="Comment actions"
					>
						<EllipsisIcon class="size-4" />
					</DropdownMenu.Trigger>
					<DropdownMenu.Content align="end" class="w-36">
						<DropdownMenu.Item
							onSelect={() => (
								(draft = decodeMentions(comment.body, comment.mentions)),
								(editing = true)
							)}
						>
							Edit
						</DropdownMenu.Item>
						<DropdownMenu.Item class="text-bad" onSelect={() => (confirming = true)}>
							Delete
						</DropdownMenu.Item>
					</DropdownMenu.Content>
				</DropdownMenu.Root>
			{/if}
		</header>
		{#if editing}
			<div class="mt-1 grid gap-2">
				<Textarea
					bind:value={draft}
					autofocus
					rows={3}
					aria-label="Edit comment"
					class="text-[13.5px]"
					onkeydown={(event: KeyboardEvent) => {
						if (event.key === 'Escape') editing = false;
						if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) save();
					}}
				/>
				<div class="flex justify-end gap-1">
					<Button variant="ghost" size="sm" onclick={() => (editing = false)}>Cancel</Button>
					<Button size="sm" disabled={busy} onclick={save}>Save</Button>
				</div>
			</div>
		{:else}
			<div
				class={cn(PROSE, 'text-[13.5px] [&_p]:my-1')}
				use:markdownHtml={{ source: comment.body, mentions: comment.mentions }}
			></div>
		{/if}
		{#if confirming}
			<div
				class="mt-2 flex items-center gap-2 rounded-md border border-line2 bg-card2/50 px-2.5 py-2 text-[12.5px]"
			>
				<span class="text-ink2">Delete this comment?</span>
				<Button variant="ghost" size="sm" class="ml-auto" onclick={() => (confirming = false)}>
					Cancel
				</Button>
				<Button
					variant="destructive"
					size="sm"
					disabled={busy}
					onclick={() =>
						void run(() => app.api.comments.delete(comment.id), 'Could not delete the comment.')}
				>
					Delete
				</Button>
			</div>
		{/if}
	</div>
</article>
