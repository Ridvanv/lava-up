<script lang="ts">
	import LockIcon from '@lucide/svelte/icons/lock';
	import { onDestroy, onMount, untrack } from 'svelte';
	import { beforeNavigate } from '$app/navigation';
	import type { PageResponse } from '@lavaup/sdk/rest';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { initials } from '#lib/components/layout/initials.js';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import {
		colorOf,
		ConnectYjsProvider,
		type LiveIdentity,
		type LivePeer,
		type LiveState,
		sdkTransport
	} from './connect-yjs-provider';
	import DocEditor from './editor/DocEditor.svelte';
	import { PageSaver, type SaveStatus } from './page-saver.svelte';
	import { presentPeople, type PresentPerson } from './presence';

	// One open page (ClickUp's doc page): a large title, who edited it last and when, and the body.
	// The body is co-edited live with everyone who has the page open (their carets show, and the
	// header shows who is here); where live editing is not available it saves as you type instead.
	// The title always saves through REST.
	type Props = {
		page: PageResponse;
		lastEditor: string | null;
		/** Who created and who edited the page (creator first, then most recent editors). */
		contributors?: readonly Contributor[];
		onSaved: (page: PageResponse) => void;
		onStatus: (status: SaveStatus, savedAt: string) => void;
		onPresence?: (people: readonly PresentPerson[]) => void;
	};
	type Contributor = { readonly id: string; readonly name: string; readonly creator: boolean };
	let { page, lastEditor, contributors = [], onSaved, onStatus, onPresence }: Props = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	const saver = new PageSaver(
		app,
		untrack(() => page),
		(saved) => {
			const me = user.me;

			if (me !== null)
				lastEdit = { userId: me.id, name: me.display_name, at: Date.parse(saved.updated_at) };
			if (me !== null) worked(me.id, me.display_name);
			onSaved(saved);
		}
	);
	let team = $state<readonly Contributor[]>(untrack(() => contributors));

	/** Someone's change was stored: they move to the front of the editors (after the creator). */
	function worked(id: string, name: string): void {
		const known = team.find((person) => person.id === id);

		if (known?.creator === true) return;
		const rest = team.filter((person) => person.id !== id);
		const creators = rest.filter((person) => person.creator);

		team = [...creators, { id, name, creator: false }, ...rest.filter((person) => !person.creator)];
	}

	/** Who changed the page last and when: from the server, then live with every stored change. */
	let lastEdit = $state<{ userId: string | null; name: string | null; at: number }>(
		untrack(() => ({
			userId: page.updated_by ?? page.created_by,
			name: lastEditor,
			at: Date.parse(page.updated_at)
		}))
	);
	let title = $state(untrack(() => page.title));
	/** `loading` until we know whether the body is co-edited (`live`) or saved by REST. */
	let mode = $state<'loading' | 'live' | 'rest'>('loading');
	let provider = $state<ConnectYjsProvider | null>(null);
	let identity = $state<LiveIdentity | null>(null);
	let live = $state<LiveState | null>(null);
	let peers = $state<readonly LivePeer[]>([]);
	/** Ticks so "editing" turns back into "viewing" and silent tabs drop off without new events. */
	let now = $state(Date.now());
	const updated = new Intl.DateTimeFormat('en-US', {
		month: 'numeric',
		day: 'numeric',
		year: '2-digit',
		hour: 'numeric',
		minute: '2-digit'
	});

	const ended = $derived(live?.status === 'ended');
	const status = $derived.by((): SaveStatus => {
		if (mode === 'loading') return 'connecting';
		if (mode === 'rest' || live === null) return saver.status;
		if (live.status === 'ended') return 'read_only';
		if (live.status === 'offline') return 'offline';
		if (saver.status === 'failed' || saver.status === 'conflict') return saver.status;
		if (live.pending || saver.status === 'saving') return 'saving';

		return saver.status === 'unsaved' ? 'unsaved' : 'saved';
	});
	const people = $derived(user.me === null ? [] : presentPeople(peers, user.me.id, now));

	let destroyed = false;
	let cleanup: (() => void) | null = null;

	$effect(() => onStatus(status, saver.savedAt));
	const editors = $derived(people.filter((person) => person.editing));

	$effect(() => onPresence?.(people));

	onMount(() => {
		const me = user.me;
		const ticker = setInterval(() => (now = Date.now()), 5000);
		const leave = (): void => provider?.leave();

		window.addEventListener('pagehide', leave);
		if (me === null) {
			mode = 'rest';
		} else {
			const self = { userId: me.id, name: me.display_name, color: colorOf(me.id) };
			const next = new ConnectYjsProvider(
				sdkTransport(app.client.live),
				untrack(() => page.id),
				self
			);
			const offs = [
				next.onState((state) => (live = state)),
				next.onPeers((list) => (peers = list)),
				next.onEdited((edit) => {
					// A change from someone whose presence has not arrived yet keeps the known name.
					lastEdit =
						edit.userId === null
							? { ...lastEdit, at: edit.at }
							: { userId: edit.userId, name: edit.name, at: edit.at };
					if (edit.userId !== null && edit.name !== null) worked(edit.userId, edit.name);
				})
			];

			next
				.start()
				.then(() => {
					if (destroyed) return;
					identity = self;
					provider = next;
					saver.live = true;
					mode = 'live';
				})
				.catch(() => {
					// Co-editing is off for this workspace, or the stream is unreachable: save by REST.
					for (const off of offs) off();
					live = null;
					void next.destroy();
					if (!destroyed) mode = 'rest';
				});
			cleanup = () => {
				for (const off of offs) off();
				void next.destroy();
			};
		}

		return () => {
			clearInterval(ticker);
			window.removeEventListener('pagehide', leave);
		};
	});

	beforeNavigate(() => void saver.flush());
	onDestroy(() => {
		destroyed = true;
		void saver.flush();
		cleanup?.();
		onPresence?.([]);
	});

	const ENDED: Record<string, string> = {
		page_archived: 'This page was archived, so it can no longer be edited.',
		access_revoked: 'You no longer have access to edit this page.',
		rejected: 'Your latest change could not be saved. Reload the page to keep editing.'
	};
</script>

<article class="mx-auto w-full max-w-[860px] px-10 pt-14 pb-32">
	{#if ended}
		<div
			class="mb-6 flex items-center gap-2 rounded-lg border border-warn/40 bg-warn/10 px-3 py-2 text-[13px] text-ink"
			role="status"
		>
			<LockIcon class="size-4 shrink-0 text-warn" />
			{ENDED[live?.endedReason ?? ''] ?? 'Editing this page has ended. Reload to continue.'}
		</div>
	{/if}
	<label class="block">
		<span class="sr-only">Page title</span>
		<textarea
			bind:value={title}
			rows={1}
			maxlength={200}
			placeholder="Untitled"
			readonly={ended}
			class="field-sizing-content w-full resize-none bg-transparent text-[36px] leading-tight font-bold text-ink outline-none placeholder:text-ink3"
			oninput={() => saver.setTitle(title)}
			onkeydown={(event: KeyboardEvent) => {
				if (event.key === 'Enter') event.preventDefault();
			}}></textarea>
	</label>
	<p class="mt-2 mb-6 flex flex-wrap items-center gap-x-2 gap-y-1 text-[13px] text-ink3">
		{#if team.length > 0}
			<!-- Who created and who edited the page: avatars only, the creator first. -->
			<!-- TODO: on hover, show a profile card with a link to the person's profile page (there
			     is no profile page yet); for now the browser tooltip names them. -->
			<span class="flex items-center -space-x-1.5" role="group" aria-label="Created and edited by">
				{#each team.slice(0, 6) as person (person.id)}
					<UserAvatar
						userId={person.id}
						name={person.name}
						size="xs"
						title={`${person.name} · ${person.creator ? 'created this page' : 'edited'}`}
					/>
				{/each}
				{#if team.length > 6}
					<span
						class="inline-flex size-5 items-center justify-center rounded-full bg-hover text-[9px] font-semibold text-ink2 tnum ring-2 ring-panel"
						title={team
							.slice(6)
							.map((person) => person.name)
							.join(', ')}
					>
						+{team.length - 6}
					</span>
				{/if}
			</span>
			<span aria-hidden="true">·</span>
		{:else if lastEdit.name !== null}
			<UserAvatar userId={lastEdit.userId ?? lastEdit.name} name={lastEdit.name} size="xs" />
			<span aria-hidden="true">·</span>
		{/if}
		<span class="whitespace-nowrap">Last updated {updated.format(new Date(lastEdit.at))}</span>
		{#if editors.length > 0}
			<span aria-hidden="true">·</span>
			<!-- Who is typing right now: avatars only, ringed in their caret colour. -->
			<!-- TODO: on hover, show a profile card for the person with a link to their profile page
			     (there is no profile page yet). -->
			<span class="flex items-center -space-x-1" role="group" aria-label="Editing now">
				{#each editors as person (person.userId)}
					<span
						class="relative flex size-5 items-center justify-center rounded-full text-[8.5px] font-semibold text-white ring-2 ring-panel"
						style={`background: color-mix(in srgb, ${person.color} 70%, #1b1b22); box-shadow: 0 0 0 1px ${person.color}`}
						aria-label={`${person.name} is editing`}
						title={`${person.name} · editing now`}
					>
						{initials(person.name)}
						<span
							class="absolute -right-0.5 -bottom-0.5 size-1.5 rounded-full bg-ok ring-1 ring-panel"
						></span>
					</span>
				{/each}
			</span>
		{/if}
	</p>
	{#if mode === 'loading'}
		<div class="grid gap-3 pt-1" aria-busy="true" aria-label="Loading page">
			<Skeleton class="h-4 w-3/4" />
			<Skeleton class="h-4 w-full" />
			<Skeleton class="h-4 w-5/6" />
			<Skeleton class="h-4 w-2/3" />
		</div>
	{:else if mode === 'live' && provider !== null && identity !== null}
		<DocEditor body={page.body} editable={!ended} live={{ provider, user: identity }} />
	{:else}
		<DocEditor body={page.body} onChange={(markdown: string) => saver.setBody(markdown)} />
	{/if}
</article>
