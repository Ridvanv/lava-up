<script lang="ts">
	import GlobeIcon from '@lucide/svelte/icons/globe';
	import MailIcon from '@lucide/svelte/icons/mail';
	import type { ShareResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { formatDay, todayIso } from '#lib/features/sprints/sprint-list.js';

	// One active share of a task or doc: a public link (when made, last opened) or a person invited by email.
	type Props = { share: ShareResponse; disabled?: boolean; onRevoke: () => void };
	let { share, disabled = false, onRevoke }: Props = $props();

	const day = (at: string) => formatDay(todayIso(new Date(at)));
</script>

<div class="flex items-center gap-2 rounded-md px-1 py-1 text-[12.5px]">
	{#if share.kind === 'link'}
		<GlobeIcon class="size-3.5 shrink-0 text-ink3" />
		<span class="min-w-0 flex-1 truncate text-ink2">
			Public link · {day(share.created_at)}
			{#if share.last_used_at !== null}
				<span class="text-ink3">· opened {day(share.last_used_at)}</span>
			{/if}
		</span>
	{:else}
		<MailIcon class="size-3.5 shrink-0 text-ink3" />
		<span class="min-w-0 flex-1 truncate text-ink2">{share.grantee_email ?? 'A person'}</span>
	{/if}
	<Button
		variant="ghost"
		size="sm"
		class="h-6 px-2 text-[12px] text-bad"
		{disabled}
		onclick={onRevoke}
	>
		Revoke
	</Button>
</div>
