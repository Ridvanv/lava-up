<script lang="ts">
	import ClipboardCheckIcon from '@lucide/svelte/icons/clipboard-check';
	import type { WorkNoteResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';

	// Work notes: what people did when they moved the task into a status that asks for one
	// (e.g. Acceptance), plus notes added here. Newest first.
	type Props = {
		taskId: string;
		/** Changes when the task moves, so a note just written shows up. */
		version: string;
		onCount?: (count: number) => void;
	};
	let { taskId, version, onCount }: Props = $props();

	const api = getAppProvider().api;
	let notes = $state<WorkNoteResponse[] | null>(null);
	let draft = $state('');
	let saving = $state(false);

	$effect(() => {
		if (version === '') return; // re-read whenever the task moves
		const id = taskId;

		api.tasks
			.listTasksWorkNotes(id)
			.then((found) => {
				if (id !== taskId) return;
				notes = found;
				onCount?.(found.length);
			})
			.catch(() => (notes = []));
	});

	async function add(): Promise<void> {
		const body = draft.trim();

		if (body === '') return;
		saving = true;
		try {
			const all = await api.tasks.createTasksWorkNotes(taskId, { body });

			notes = all;
			onCount?.(all.length);
			draft = '';
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not save the work note.'));
		} finally {
			saving = false;
		}
	}

	const when = (iso: string) =>
		new Date(iso).toLocaleString(undefined, {
			month: 'short',
			day: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		});
</script>

<div class="flex h-full min-h-0 flex-col">
	<div class="min-h-0 flex-1 overflow-y-auto px-5 py-4">
		{#if notes === null}
			<div class="grid gap-4">
				{#each [0, 1] as index (index)}
					<div class="grid gap-2 rounded-xl border border-line2 p-4">
						<Skeleton class="h-3 w-40" /><Skeleton class="h-3 w-full" /><Skeleton
							class="h-3 w-2/3"
						/>
					</div>
				{/each}
			</div>
		{:else if notes.length === 0}
			<div class="grid justify-items-center gap-2 py-12 text-center">
				<span class="flex size-10 items-center justify-center rounded-xl bg-lava/12 text-lava2">
					<ClipboardCheckIcon class="size-5" />
				</span>
				<p class="text-[13px] font-medium text-ink">No work notes yet</p>
				<p class="max-w-64 text-[12.5px] text-ink3">
					Moving the task into a status that needs a note asks what was done. Notes land here.
				</p>
			</div>
		{:else}
			<ol class="relative grid gap-4 border-l border-line2 pl-5">
				{#each notes as note (note.id)}
					<li class="relative">
						<span
							class="absolute top-4 -left-[25px] size-2.5 rounded-full ring-4 ring-panel"
							style:background={note.status_color ?? 'var(--color-ink3, #6b7280)'}
						></span>
						<article class="grid gap-2.5 rounded-xl border border-line2 bg-card/60 p-4">
							<header class="flex flex-wrap items-center gap-x-2 gap-y-1">
								<UserAvatar
									userId={note.author_id ?? note.id}
									name={note.author_name ?? 'Former member'}
									size="xs"
								/>
								<span class="text-[13px] font-medium text-ink">
									{note.author_name ?? 'Former member'}
								</span>
								<span class="text-[12px] text-ink3">moved to</span>
								<span
									class="inline-flex items-center gap-1.5 rounded-md bg-card2 px-1.5 py-0.5 text-[11.5px] font-medium text-ink uppercase"
								>
									<span
										class="size-1.5 rounded-full"
										style:background={note.status_color ?? 'currentColor'}
									></span>
									{note.status_name}
								</span>
								<span class="ml-auto text-[11.5px] text-ink3 tnum">{when(note.created_at)}</span>
							</header>
							<p class="text-[13.5px] leading-relaxed whitespace-pre-wrap text-ink2">{note.body}</p>
						</article>
					</li>
				{/each}
			</ol>
		{/if}
	</div>
	<form
		class="grid gap-2 border-t border-line2 p-3"
		onsubmit={(event: SubmitEvent) => {
			event.preventDefault();
			void add();
		}}
	>
		<Textarea
			rows={2}
			maxlength={5000}
			placeholder="Add a work note: what you did, how you tested it…"
			class="min-h-16 resize-none text-[13px]"
			bind:value={draft}
			onkeydown={(event: KeyboardEvent) => {
				if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
					event.preventDefault();
					void add();
				}
			}}
		/>
		<div class="flex items-center justify-between">
			<span class="text-[11px] text-ink3">Saved under the task's current status</span>
			<Button type="submit" size="sm" disabled={saving || draft.trim() === ''}>Add note</Button>
		</div>
	</form>
</div>
