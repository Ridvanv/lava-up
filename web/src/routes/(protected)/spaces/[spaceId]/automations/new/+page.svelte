<script lang="ts">
	import { untrack } from 'svelte';
	import { goto, refreshAll } from '$app/navigation';
	import { page } from '$app/state';
	import { toast } from 'svelte-sonner';
	import type { CreateAutomationRequest } from '@lavaup/sdk/rest';
	import AutomationsHeader from '#lib/features/automations/AutomationsHeader.svelte';
	import AutomationEditor from '#lib/features/automations/builder/AutomationEditor.svelte';
	import { automationsHref } from '#lib/features/automations/automation-links.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import {
		draftFromTemplate,
		emptyDraft,
		isTemplateId
	} from '#lib/features/tasks/automation-draft.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import type { PageProps } from './$types';

	// "New automation" as a page (opened from the manager, the popover's "Add" or a template):
	// `?list=` picks the list, `?template=` fills the builder, `?sprint=` limits it to one sprint and `?task=` (`&key=`) to one of its tickets.
	let { data }: PageProps = $props();
	const app = getAppProvider();
	const user = getUserProvider();
	const requested = page.url.searchParams.get('list');
	const template = page.url.searchParams.get('template');
	const sprint = page.url.searchParams.get('sprint');
	const task = page.url.searchParams.get('task');
	const taskKey = page.url.searchParams.get('key');
	const taskKeys = new Map(task !== null && taskKey !== null ? [[task, taskKey]] : []);
	// The builder keeps its own draft: these are read once, when the page opens.
	const { listId, initial } = untrack(() => {
		const first = data.lists.find((list) => list.id === requested)?.id ?? data.lists[0]?.id ?? null;

		const draft =
			isTemplateId(template) && first !== null
				? draftFromTemplate(template, data.statuses[first] ?? [])
				: emptyDraft();
		const sprintName = data.lists
			.find((list) => list.id === first)
			?.sprints.find((item) => item.id === sprint)?.name;

		return {
			listId: first,
			initial:
				sprintName === undefined
					? draft
					: {
							...draft,
							sprintId: sprint,
							taskIds: task === null ? [] : [task],
							name:
								draft.name === ''
									? ''
									: `${draft.name} · ${task !== null && taskKey !== null ? taskKey : sprintName}`
						}
		};
	});
	let saving = $state(false);
	const back = () => goto(automationsHref(data.space.id));

	async function save(target: string, request: CreateAutomationRequest): Promise<void> {
		saving = true;
		try {
			await app.api.automations.create(target, request);
			toast.success(`“${request.name}” created${request.enabled === false ? ' (off)' : ''}`);
			await refreshAll();
			await back();
		} catch (problem) {
			toast.error(describeApiError(problem, 'Could not create the automation.'));
		} finally {
			saving = false;
		}
	}
</script>

<svelte:head><title>New automation · {data.space.name} — Lava Up</title></svelte:head>

<div class="flex h-full min-h-0 flex-col">
	<AutomationsHeader space={data.space} current="New automation" />
	<div class="min-h-0 flex-1 overflow-y-auto">
		{#if !user.can('statuses.manage')}
			<p class="px-6 py-10 text-center text-[13px] text-ink3">
				Only people who manage a list's workflow can create automations.
			</p>
		{:else if listId === null}
			<p class="px-6 py-10 text-center text-[13px] text-ink3">
				This space has no lists yet. Create a list first.
			</p>
		{:else}
			<AutomationEditor
				lists={data.lists}
				statuses={data.statuses}
				members={data.members}
				{listId}
				{initial}
				{taskKeys}
				{saving}
				onSave={(target: string, request: CreateAutomationRequest) => void save(target, request)}
				onCancel={() => void back()}
			/>
		{/if}
	</div>
</div>
