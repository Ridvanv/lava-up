<script lang="ts">
	import type { GitHubRefType, TaskGitHubLinkResponse } from '@lavaup/sdk/rest';
	import ExternalLinkIcon from '@lucide/svelte/icons/external-link';
	import GitBranchIcon from '@lucide/svelte/icons/git-branch';
	import GitCommitIcon from '@lucide/svelte/icons/git-commit-horizontal';
	import GitPullRequestIcon from '@lucide/svelte/icons/git-pull-request';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import Trash2Icon from '@lucide/svelte/icons/trash-2';
	import { refreshAll } from '$app/navigation';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { parseGitHubLink } from '../../github-link';

	// The GitHub integration: create a branch named from the task, or link an existing branch, pull request
	// or commit by pasting its link. The backend checks the link and the GitHub configuration.
	type Props = { taskId: string; links: readonly TaskGitHubLinkResponse[]; canEdit: boolean };
	let { taskId, links, canEdit }: Props = $props();

	const app = getAppProvider();
	let linkDraft = $state('');
	let linkError = $state<string | null>(null);
	let creating = $state(false);

	const icon = (type: GitHubRefType) => {
		if (type === 'pull_request') return GitPullRequestIcon;
		if (type === 'commit') return GitCommitIcon;

		return GitBranchIcon;
	};

	async function createBranch(): Promise<void> {
		creating = true;
		try {
			const created = await app.api.github.createBranch(taskId, {});

			toast.success(`Branch ${created.ref_name} created`);
			await refreshAll();
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not create the branch.'));
		} finally {
			creating = false;
		}
	}

	async function link(): Promise<void> {
		const parsed = parseGitHubLink(linkDraft);

		if (parsed === null) {
			linkError = 'Paste a GitHub link to a branch, pull request or commit.';

			return;
		}
		linkError = null;
		try {
			await app.api.github.createTaskLink(taskId, {
				repo_owner: parsed.repoOwner,
				repo_name: parsed.repoName,
				ref_type: parsed.refType,
				ref_name: parsed.refName,
				ref_url: parsed.refUrl
			});
			linkDraft = '';
			await refreshAll();
		} catch (problem) {
			linkError = describeApiError(problem, 'Could not link that.');
		}
	}

	async function unlink(linkId: string): Promise<void> {
		try {
			await app.api.github.deleteTaskLink(taskId, linkId);
			await refreshAll();
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not remove the link.'));
		}
	}
</script>

<section aria-label="GitHub" class="grid gap-2">
	<div class="flex items-center justify-between">
		<h2 class="text-[11px] tracking-[0.04em] text-ink3 uppercase">GitHub · {links.length}</h2>
		<Button
			variant="outline"
			size="sm"
			disabled={!canEdit || creating}
			onclick={() => void createBranch()}
		>
			<GitBranchIcon /> Create branch
		</Button>
	</div>

	{#each links as item (item.id)}
		{@const Icon = icon(item.ref_type)}
		<div class="flex items-center gap-2 rounded-md border border-line2 px-2.5 py-1.5 text-[13px]">
			<Icon class="size-3.5 text-ink2" />
			<span class="min-w-0 flex-1 truncate text-ink">
				{item.repo_owner}/{item.repo_name} · {item.ref_name}
			</span>
			{#if item.ref_url !== null}
				<a
					href={item.ref_url}
					target="_blank"
					rel="noopener noreferrer"
					class="text-ink2 hover:text-ink"
					aria-label="Open on GitHub"
				>
					<ExternalLinkIcon class="size-3.5" />
				</a>
			{/if}
			{#if canEdit}
				<Button
					variant="ghost"
					size="icon-sm"
					class="text-ink3 hover:text-ink"
					aria-label={`Remove link ${item.ref_name}`}
					onclick={() => void unlink(item.id)}
				>
					<Trash2Icon />
				</Button>
			{/if}
		</div>
	{/each}

	{#if canEdit}
		<form
			class="grid gap-1"
			onsubmit={(event) => {
				event.preventDefault();
				void link();
			}}
		>
			<div class="flex items-center gap-2">
				<Input
					bind:value={linkDraft}
					placeholder="Paste a GitHub branch, pull request or commit link"
					aria-label="GitHub link"
					aria-invalid={linkError !== null}
					class="h-8 flex-1 text-[13px] text-ink placeholder:text-ink3"
				/>
				<Button type="submit" variant="secondary" size="sm" disabled={linkDraft.trim() === ''}>
					<PlusIcon /> Link
				</Button>
			</div>
			{#if linkError !== null}
				<p class="text-[12px] text-bad" role="alert">{linkError}</p>
			{/if}
		</form>
	{/if}
</section>
