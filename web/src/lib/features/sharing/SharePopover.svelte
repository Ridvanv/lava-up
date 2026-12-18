<script lang="ts">
	import CopyIcon from '@lucide/svelte/icons/copy';
	import GlobeIcon from '@lucide/svelte/icons/globe';
	import MailIcon from '@lucide/svelte/icons/mail';
	import Share2Icon from '@lucide/svelte/icons/share-2';
	import type { ShareResourceType, ShareResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { copyText } from '#lib/clipboard.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import ShareRow from './ShareRow.svelte';

	// ClickUp's "Share" for a task or a doc: a view-only public link (shown once: only its hash is kept),
	// people invited by email (they read it signed in), and the active shares with Revoke.
	type Props = {
		resourceType: ShareResourceType;
		resourceId: string;
		/** Where the shared copy is read, e.g. `/share/doc/<id>`; a public link adds `?token=`. */
		sharePath: string;
		/** Where workspace members open it. */
		memberPath: string;
		/** "task" or "doc", for the texts. */
		noun: string;
	};
	let { resourceType, resourceId, sharePath, memberPath, noun }: Props = $props();

	const app = getAppProvider();
	const resource = $derived({ resource_type: resourceType, resource_id: resourceId });
	let open = $state(false);
	let shares = $state<ShareResponse[]>([]);
	let fresh = $state<string | null>(null);
	let email = $state('');
	let busy = $state(false);
	const active = $derived(shares.filter((share) => share.revoked_at === null));

	const fail = (problem: unknown, message: string) =>
		toast.error(describeApiError(problem, message));

	async function load(): Promise<void> {
		try {
			shares = await app.api.sharing.list(resource);
		} catch (problem) {
			fail(problem, 'Could not load the shares.');
		}
	}

	async function run(work: () => Promise<unknown>, failure: string): Promise<boolean> {
		busy = true;
		try {
			await work();
			await load();

			return true;
		} catch (problem) {
			fail(problem, failure);

			return false;
		} finally {
			busy = false;
		}
	}

	const copy = (text: string, what: string) =>
		void copyText(text).then(
			() => toast.success(`${what} copied`),
			() => toast.error('Could not copy it.')
		);

	const createLink = () =>
		run(async () => {
			const link = await app.api.sharing.createLink(resource);

			fresh = `${window.location.origin}${sharePath}?token=${encodeURIComponent(link.token)}`;
			copy(fresh, 'Public link');
		}, 'Could not create the link.');

	async function invite(): Promise<void> {
		const address = email.trim();

		if (address === '') return;
		const done = await run(
			() => app.api.sharing.createGrant({ ...resource, grantee_email: address }),
			'Could not share with that person.'
		);

		if (done) {
			email = '';
			toast.success(`Shared with ${address}`);
		}
	}

	const revoke = (share: ShareResponse) =>
		void run(() => app.api.sharing.revoke(share.id), 'Could not revoke the share.');
</script>

<Popover.Root
	bind:open
	onOpenChange={(next: boolean) => {
		if (next) void load();
		else fresh = null;
	}}
>
	<Popover.Trigger>
		{#snippet child({ props })}
			<Button variant="ghost" size="sm" {...props}><Share2Icon class="size-3.5" /> Share</Button>
		{/snippet}
	</Popover.Trigger>
	<Popover.Content align="end" class="grid w-96 gap-4 p-4">
		<section class="grid gap-2">
			<h3 class="flex items-center gap-1.5 text-[13px] font-semibold text-ink">
				<GlobeIcon class="size-3.5" /> Public link
			</h3>
			{#if fresh === null}
				<p class="text-[12px] text-ink3">Anyone with the link can view this {noun}, read-only.</p>
				<Button size="sm" variant="secondary" disabled={busy} onclick={() => void createLink()}>
					Create public link
				</Button>
			{:else}
				<div class="flex gap-1.5">
					<Input readonly value={fresh} aria-label="Public link" class="h-8 text-[12px]" />
					<Button size="sm" onclick={() => fresh !== null && copy(fresh, 'Public link')}>
						<CopyIcon class="size-3.5" /> Copy
					</Button>
				</div>
				<p class="text-[12px] text-warn">Copy it now: the link is shown only once.</p>
			{/if}
		</section>

		<form
			class="grid gap-2"
			onsubmit={(event) => {
				event.preventDefault();
				void invite();
			}}
		>
			<h3 class="flex items-center gap-1.5 text-[13px] font-semibold text-ink">
				<MailIcon class="size-3.5" /> Invite by email
			</h3>
			<div class="flex gap-1.5">
				<Input
					type="email"
					bind:value={email}
					placeholder="name@company.com"
					aria-label="Email address"
					class="h-8 text-[13px]"
				/>
				<Button type="submit" size="sm" disabled={busy || email.trim() === ''}>Invite</Button>
			</div>
		</form>

		{#if active.length > 0}
			<section class="grid gap-1 border-t border-line2 pt-3" aria-label="Shared with">
				{#each active as share (share.id)}
					<ShareRow {share} disabled={busy} onRevoke={() => revoke(share)} />
				{/each}
			</section>
		{/if}

		<Button
			variant="ghost"
			size="sm"
			class="justify-start text-ink2"
			onclick={() => copy(`${window.location.origin}${memberPath}`, 'Member link')}
		>
			<CopyIcon class="size-3.5" /> Copy link for workspace members
		</Button>
	</Popover.Content>
</Popover.Root>
