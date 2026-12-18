<script lang="ts">
	import DatabaseBackupIcon from '@lucide/svelte/icons/database-backup';
	import type { BackupRun } from '@lavaup/sdk/rest';
	import { cn } from '#lib/utils.js';
	import SettingsCard from '../SettingsCard.svelte';
	import { formatBytes, shortDateTime } from '../integrations';

	let { runs }: { runs: readonly BackupRun[] } = $props();

	const tone: Record<string, string> = {
		succeeded: 'bg-emerald-500/10 text-emerald-700 dark:text-emerald-400',
		running: 'bg-sky-500/10 text-sky-700 dark:text-sky-400',
		failed: 'bg-red-500/10 text-red-700 dark:text-red-400'
	};
</script>

<SettingsCard title="Backup history" description="The latest runs, scheduled or started by hand.">
	{#if runs.length === 0}
		<div class="flex flex-col items-center gap-1.5 py-6 text-center">
			<DatabaseBackupIcon class="size-5 text-ink3" />
			<p class="text-[13px] text-ink2">No backups yet</p>
			<p class="text-[12px] text-ink3">Connect OneDrive, then click “Back up now”.</p>
		</div>
	{:else}
		<ul class="flex flex-col divide-y divide-line2">
			{#each runs as run (run.id)}
				<li
					class="flex flex-wrap items-center gap-x-3 gap-y-1 py-2.5 text-[12.5px] first:pt-0 last:pb-0"
				>
					<span
						class={cn(
							'rounded-full px-2 py-0.5 text-[11px] font-medium capitalize',
							tone[run.status] ?? 'bg-card2 text-ink3'
						)}
					>
						{run.status}
					</span>
					<span class="text-ink2 tnum">{shortDateTime(run.started_at)}</span>
					<span
						class="min-w-0 flex-1 truncate text-ink3"
						title={run.error ?? run.object_name ?? ''}
					>
						{run.error ?? run.object_name ?? ''}
					</span>
					<span class="text-ink3 tnum">{formatBytes(run.bytes)}</span>
				</li>
			{/each}
		</ul>
	{/if}
</SettingsCard>
