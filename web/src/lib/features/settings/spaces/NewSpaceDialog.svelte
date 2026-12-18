<script lang="ts">
	import type { UserResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import * as RadioGroup from '#lib/components/ui/radio-group/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { spaceNameError } from '#lib/features/workspaces/create-space.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { BLUEPRINTS, firstSprintDates, planLists, type BlueprintId } from './space-blueprints.js';

	type Props = {
		open: boolean;
		people: readonly UserResponse[];
		takenKeys: readonly string[];
		onCreated: (spaceId: string) => Promise<void>;
	};
	let { open = $bindable(), people, takenKeys, onCreated }: Props = $props();

	const api = getAppProvider().api;
	const user = getUserProvider();

	let name = $state('');
	let description = $state('');
	let blueprintId = $state<BlueprintId>('software');
	let members = $state<string[]>([]);
	let filter = $state('');
	let busy = $state(false);
	let progress = $state('');
	let touched = $state(false);

	$effect.pre(() => {
		if (open) {
			name = '';
			description = '';
			blueprintId = 'software';
			members = user.me === null ? [] : [user.me.id];
			filter = '';
			touched = false;
		}
	});

	const blueprint = $derived(BLUEPRINTS.find((item) => item.id === blueprintId) ?? BLUEPRINTS[0]);
	const nameError = $derived(spaceNameError(name));
	const plan = $derived(
		blueprint === undefined ? [] : planLists(name.trim() || 'Space', blueprint, takenKeys)
	);
	const shownPeople = $derived(
		people.filter(
			(person) =>
				person.status !== 'deactivated' &&
				`${person.display_name} ${person.email}`.toLowerCase().includes(filter.toLowerCase())
		)
	);

	function toggle(id: string): void {
		members = members.includes(id) ? members.filter((item) => item !== id) : [...members, id];
	}

	async function create(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		touched = true;
		if (nameError !== null || busy || blueprint === undefined) return;
		busy = true;
		try {
			progress = 'Creating the space…';
			const space = await api.workspaces.createWorkspaces({
				name: name.trim(),
				description: description.trim() === '' ? null : description.trim()
			});

			progress = 'Adding people…';
			await Promise.all(members.map((id) => api.workspaces.add(space.id, id)));
			const lists = [];

			for (const list of plan) {
				progress = `Creating ${list.name}…`;
				const group = await api.groups.create(space.id, { name: list.name, key: list.key });

				await Promise.all(members.map((id) => api.groups.add(group.id, id)));
				lists.push(group);
			}
			const first = lists[0];
			const lead = user.me?.id;

			if (blueprint.sprint && first !== undefined && lead !== undefined && members.includes(lead)) {
				progress = 'Planning the first sprint…';
				const dates = firstSprintDates(new Date().toISOString().slice(0, 10));

				await api.sprints.create(first.id, {
					name: `${first.key} Sprint 1`,
					start_date: dates.start,
					end_date: dates.end,
					lead_id: lead
				});
			}
			toast.success(`${space.name} is ready`);
			open = false;
			await onCreated(space.id);
		} catch (error) {
			toast.error(describeApiError(error, 'Could not finish setting up the space.'));
		} finally {
			busy = false;
			progress = '';
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="max-h-[90vh] overflow-y-auto sm:max-w-[640px]">
		<Dialog.Header>
			<Dialog.Title>New space</Dialog.Title>
			<Dialog.Description>
				A space holds a department's or product's lists, sprints and docs. Pick a starting point;
				everything can be changed later.
			</Dialog.Description>
		</Dialog.Header>

		<form class="flex flex-col gap-5" onsubmit={create} novalidate>
			<div class="grid gap-3">
				<label class="flex flex-col gap-1.5 text-[12.5px] font-medium text-ink">
					Name
					<Input
						autofocus
						placeholder="e.g. Mobile app, Marketing, Customer success"
						class="h-9"
						bind:value={name}
						aria-invalid={touched && nameError !== null}
					/>
					{#if touched && nameError !== null}
						<span class="text-[12px] font-normal text-destructive">{nameError}</span>
					{/if}
				</label>
				<label class="flex flex-col gap-1.5 text-[12.5px] font-medium text-ink">
					Description <span class="sr-only">(optional)</span>
					<Textarea
						rows={2}
						placeholder="What the space is for (optional)"
						bind:value={description}
					/>
				</label>
			</div>

			<fieldset class="flex flex-col gap-2">
				<legend class="mb-2 text-[12.5px] font-medium text-ink">Start with</legend>
				<RadioGroup.Root
					value={blueprintId}
					onValueChange={(value: string) => {
						const next = BLUEPRINTS.find((item) => item.id === value);

						if (next !== undefined) blueprintId = next.id;
					}}
					class="grid gap-2 sm:grid-cols-2"
				>
					{#each BLUEPRINTS as item (item.id)}
						<Label
							for={`blueprint-${item.id}`}
							class={cn(
								'flex cursor-pointer items-start gap-2.5 rounded-lg border border-line px-3 py-2.5 hover:bg-hover/40',
								item.id === blueprintId && 'border-lava bg-lava/10 hover:bg-lava/15'
							)}
						>
							<RadioGroup.Item value={item.id} id={`blueprint-${item.id}`} class="mt-0.5" />
							<span class="flex flex-col gap-0.5">
								<span class="text-[13px] font-semibold text-ink">{item.label}</span>
								<span class="text-[12px] font-normal text-ink3">{item.description}</span>
							</span>
						</Label>
					{/each}
				</RadioGroup.Root>
				{#if plan.length > 0}
					<p class="text-[12px] text-ink3">
						Creates {plan.map((list) => `${list.name} (${list.key})`).join(', ')}{blueprint?.sprint
							? ', and a first two-week sprint starting next Monday led by you'
							: ''}.
					</p>
				{/if}
			</fieldset>

			<fieldset class="flex flex-col gap-2">
				<legend
					class="mb-2 flex w-full items-center justify-between text-[12.5px] font-medium text-ink"
				>
					<span>People <span class="font-normal text-ink3">· {members.length} selected</span></span>
				</legend>
				<Input placeholder="Filter people" class="h-8 text-[13px]" bind:value={filter} />
				<ul class="max-h-[200px] overflow-y-auto rounded-lg border border-line">
					{#each shownPeople as person (person.id)}
						<li>
							<label
								class="flex cursor-pointer items-center gap-2.5 px-3 py-1.5 text-[13px] hover:bg-hover/60"
							>
								<Checkbox
									checked={members.includes(person.id)}
									onCheckedChange={() => toggle(person.id)}
								/>
								<UserAvatar userId={person.id} name={person.display_name} size="sm" />
								<span class="truncate text-ink">{person.display_name}</span>
								<span class="ml-auto truncate text-[12px] text-ink3">{person.email}</span>
							</label>
						</li>
					{:else}
						<li class="px-3 py-4 text-center text-[12.5px] text-ink3">Nobody matches.</li>
					{/each}
				</ul>
			</fieldset>

			<Dialog.Footer class="items-center">
				{#if progress !== ''}<span class="mr-auto text-[12px] text-ink3">{progress}</span>{/if}
				<Button variant="ghost" onclick={() => (open = false)} disabled={busy}>Cancel</Button>
				<Button type="submit" disabled={busy}>
					{#if busy}<Spinner />{/if} Create space
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
