<script lang="ts">
	import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
	import type { FieldResponse, PlainFieldValue, TaskResponse } from '@lavaup/sdk/rest';
	import * as Collapsible from '#lib/components/ui/collapsible/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { saveThenRefresh } from '../save-then-refresh';
	import AddField from './AddField.svelte';
	import FieldEditor from './FieldEditor.svelte';

	// The list's custom fields on this task (ClickUp's "Fields"), open by default, each editable in place.
	// People who manage the list's statuses and fields can add a field here.
	type Props = {
		task: TaskResponse;
		fields: readonly FieldResponse[];
		today: string;
		canEdit: boolean;
	};
	let { task, fields, today, canEdit }: Props = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	const canAdd = $derived(user.can('statuses.manage'));
	let open = $state(true);
	const filled = $derived(task.fields.length);

	function save(field: FieldResponse, value: PlainFieldValue | null): void {
		void saveThenRefresh(
			() =>
				value === null
					? app.api.fields.clear(task.id, field.id)
					: app.api.fields.set(task.id, field.id, { value }),
			`Could not save ${field.name}.`
		);
	}
</script>

{#if fields.length > 0 || canAdd}
	<Collapsible.Root bind:open>
		<div class="flex items-center justify-between">
			<Collapsible.Trigger
				class="flex h-8 items-center gap-1.5 rounded-md pr-2 text-[14px] font-semibold text-ink hover:text-ink2"
			>
				<ChevronRightIcon
					class={open ? 'size-4 rotate-90 transition-transform' : 'size-4 transition-transform'}
				/>
				Fields <span class="text-[12px] font-normal text-ink3 tnum">{filled}/{fields.length}</span>
			</Collapsible.Trigger>
			{#if canAdd}<AddField groupId={task.group_id} />{/if}
		</div>
		<Collapsible.Content>
			{#if fields.length === 0}
				<p class="mt-1 text-[12px] text-ink3">This list has no custom fields yet.</p>
			{:else}
				<div class="mt-1 overflow-hidden rounded-lg border border-line2">
					{#each fields as field (field.id)}
						<div
							class="grid min-h-10 grid-cols-[11rem_minmax(0,1fr)] items-center border-b border-line2 last:border-b-0"
						>
							<span
								class="truncate border-r border-line2 px-3 text-[13px] text-ink3"
								title={field.name}
							>
								{field.name}
							</span>
							<div class="min-w-0 px-1">
								<FieldEditor
									{field}
									{task}
									{today}
									disabled={!canEdit}
									onSave={(value: PlainFieldValue | null) => save(field, value)}
								/>
							</div>
						</div>
					{/each}
				</div>
			{/if}
		</Collapsible.Content>
	</Collapsible.Root>
{/if}
