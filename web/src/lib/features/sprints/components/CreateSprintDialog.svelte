<script lang="ts">
	import { parseDate, type DateValue } from '@internationalized/date';
	import { toast } from 'svelte-sonner';
	import { refreshAll } from '$app/navigation';
	import type { GroupMemberResponse } from '@lavaup/sdk/rest';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Calendar } from '#lib/components/ui/calendar/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as Field from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import {
		defaultSprintDates,
		validateSprintDraft,
		type SprintDraft,
		type SprintDraftErrors
	} from '../create-sprint';
	import { describeApiError } from '../describe-error';
	import { formatDay, todayIso } from '../sprint-list';

	// Plans a sprint in a list (`POST /groups/{id}/sprints`). The lead must be an active member of the list.
	type Props = { open: boolean; groupId: string; listName: string };
	let { open = $bindable(false), groupId, listName }: Props = $props();

	const app = getAppProvider();
	const user = getUserProvider();
	const field =
		'h-9 w-full rounded-lg border border-line bg-card2/45 px-2.5 text-[13.5px] text-ink outline-none placeholder:text-ink3 focus-visible:border-lava aria-invalid:border-bad';
	const blank: SprintDraft = { name: '', goal: '', startDate: '', endDate: '', leadId: '' };

	let draft = $state<SprintDraft>({ ...blank });
	let errors = $state<SprintDraftErrors>({});
	let members = $state<GroupMemberResponse[]>([]);
	let busy = $state(false);
	let startOpen = $state(false);
	let endOpen = $state(false);

	const leadLabel = $derived(
		members.find((member) => member.user_id === draft.leadId)?.display_name ?? 'Pick a lead'
	);
	const toDate = (value: string): DateValue | undefined =>
		value === '' ? undefined : parseDate(value);
	const dayLabel = (value: string): string => (value === '' ? 'Pick a date' : formatDay(value));

	// Every opening starts from fresh fields: two-week dates from today, the caller as the default lead.
	$effect(() => {
		if (!open) return;

		draft = { ...blank, ...defaultSprintDates(todayIso()) };
		errors = {};
		members = [];
		void loadMembers(groupId);
	});

	async function loadMembers(id: string): Promise<void> {
		try {
			const page = await app.api.groups.listGroupsMembers(id, { limit: 100 });
			const active = page.items
				.filter((member) => member.status === 'active')
				.sort((left, right) => left.display_name.localeCompare(right.display_name));
			const self = active.find((member) => member.user_id === user.me?.id) ?? active[0];

			members = active;
			draft.leadId = self?.user_id ?? '';
		} catch (error) {
			toast.error(describeApiError(error, 'Could not load the people of this list.'));
		}
	}

	function pickStart(value: DateValue | undefined): void {
		if (value === undefined) return;
		draft.startDate = value.toString();
		startOpen = false;
	}

	function pickEnd(value: DateValue | undefined): void {
		if (value === undefined) return;
		draft.endDate = value.toString();
		endOpen = false;
	}

	async function create(): Promise<void> {
		errors = validateSprintDraft(draft);
		if (Object.keys(errors).length > 0) return;

		const name = draft.name.trim();
		const goal = draft.goal.trim();

		busy = true;
		try {
			await app.api.sprints.create(groupId, {
				name,
				goal: goal === '' ? null : goal,
				start_date: draft.startDate,
				end_date: draft.endDate,
				lead_id: draft.leadId
			});
			toast.success(`${name} created`);
			open = false;
			await refreshAll(); // the sidebar lists the new sprint
		} catch (error) {
			toast.error(describeApiError(error, 'Could not create the sprint.'));
		} finally {
			busy = false;
		}
	}

	const messages = (message: string | undefined) => (message === undefined ? [] : [{ message }]);
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="border-line sm:max-w-[480px]">
		<Dialog.Header>
			<Dialog.Title>New sprint in {listName}</Dialog.Title>
			<Dialog.Description>
				Plan a sprint, then add tasks to it from the List view.
			</Dialog.Description>
		</Dialog.Header>
		<form
			class="grid gap-3.5"
			onsubmit={(event) => {
				event.preventDefault();
				void create();
			}}
		>
			<Field.Field data-invalid={errors.name !== undefined} class="gap-2">
				<Field.Label for="sprint-name" class="text-[12.5px] font-medium text-ink">Name</Field.Label>
				<Input
					id="sprint-name"
					bind:value={draft.name}
					placeholder="Sprint 12"
					autofocus
					aria-invalid={errors.name !== undefined}
					class={field}
				/>
				<Field.Error errors={messages(errors.name)} />
			</Field.Field>

			<Field.Field data-invalid={errors.goal !== undefined} class="gap-2">
				<Field.Label for="sprint-goal" class="text-[12.5px] font-medium text-ink">
					Goal <span class="font-normal text-ink3">(optional)</span>
				</Field.Label>
				<Textarea
					id="sprint-goal"
					bind:value={draft.goal}
					placeholder="What should this sprint achieve?"
					rows={3}
					aria-invalid={errors.goal !== undefined}
					class="text-[13.5px] text-ink placeholder:text-ink3"
				/>
				<Field.Error errors={messages(errors.goal)} />
			</Field.Field>

			<div class="grid grid-cols-2 gap-3">
				<Field.Field data-invalid={errors.startDate !== undefined} class="gap-2">
					<Field.Label for="sprint-start" class="text-[12.5px] font-medium text-ink">
						Start
					</Field.Label>
					<Popover.Root bind:open={startOpen}>
						<Popover.Trigger
							id="sprint-start"
							aria-invalid={errors.startDate !== undefined}
							class={cn(field, 'text-left font-normal tnum')}
						>
							{dayLabel(draft.startDate)}
						</Popover.Trigger>
						<Popover.Content align="start" class="w-auto p-2">
							<Calendar value={toDate(draft.startDate)} onValueChange={pickStart} class="p-0" />
						</Popover.Content>
					</Popover.Root>
					<Field.Error errors={messages(errors.startDate)} />
				</Field.Field>
				<Field.Field data-invalid={errors.endDate !== undefined} class="gap-2">
					<Field.Label for="sprint-end" class="text-[12.5px] font-medium text-ink">End</Field.Label>
					<Popover.Root bind:open={endOpen}>
						<Popover.Trigger
							id="sprint-end"
							aria-invalid={errors.endDate !== undefined}
							class={cn(field, 'text-left font-normal tnum')}
						>
							{dayLabel(draft.endDate)}
						</Popover.Trigger>
						<Popover.Content align="start" class="w-auto p-2">
							<Calendar value={toDate(draft.endDate)} onValueChange={pickEnd} class="p-0" />
						</Popover.Content>
					</Popover.Root>
					<Field.Error errors={messages(errors.endDate)} />
				</Field.Field>
			</div>

			<Field.Field data-invalid={errors.leadId !== undefined} class="gap-2">
				<Field.Label for="sprint-lead" class="text-[12.5px] font-medium text-ink">Lead</Field.Label>
				<Select.Root type="single" bind:value={draft.leadId} disabled={members.length === 0}>
					<Select.Trigger
						id="sprint-lead"
						aria-invalid={errors.leadId !== undefined}
						class={cn(field, 'justify-between font-normal')}
					>
						{members.length === 0 ? 'No active members in this list' : leadLabel}
					</Select.Trigger>
					<Select.Content>
						{#each members as member (member.user_id)}
							<Select.Item value={member.user_id} label={member.display_name}>
								{member.display_name}
							</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
				<Field.Error errors={messages(errors.leadId)} />
			</Field.Field>

			<Dialog.Footer>
				<Button variant="ghost" onclick={() => (open = false)}>Cancel</Button>
				<Button type="submit" disabled={busy}>
					{#if busy}<Spinner /> Creating…{:else}Create sprint{/if}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
