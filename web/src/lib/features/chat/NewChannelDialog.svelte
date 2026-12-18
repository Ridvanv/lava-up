<script lang="ts">
	import HashIcon from '@lucide/svelte/icons/hash';
	import LockIcon from '@lucide/svelte/icons/lock';
	import type { ChannelResponse, ChatPersonResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { UserAvatar } from '#lib/components/custom/user-avatar/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';

	type Props = {
		open: boolean;
		spaces: readonly { id: string; name: string }[];
		people: readonly ChatPersonResponse[];
		meId: string | null;
		onCreated: (channel: ChannelResponse) => void;
	};
	let { open = $bindable(false), spaces, people, meId, onCreated }: Props = $props();

	const api = getAppProvider().api;
	const EVERYONE = 'everyone';
	let name = $state('');
	let topic = $state('');
	let space = $state(EVERYONE);
	let isPrivate = $state(false);
	let members = $state<string[]>([]);
	let filter = $state('');
	let saving = $state(false);

	const slug = $derived(name.trim().replace(/^#/, '').toLowerCase().replace(/\s+/g, '-'));
	const others = $derived(
		people.filter(
			(person) =>
				person.user_id !== meId &&
				person.display_name.toLowerCase().includes(filter.trim().toLowerCase())
		)
	);
	const spaceName = $derived(
		space === EVERYONE ? 'Everyone' : (spaces.find((item) => item.id === space)?.name ?? 'Everyone')
	);

	$effect(() => {
		if (!open) return;
		name = '';
		topic = '';
		space = EVERYONE;
		isPrivate = false;
		members = [];
		filter = '';
	});

	async function create(): Promise<void> {
		if (slug === '') return;
		saving = true;
		try {
			const channel = await api.chat.create({
				name: slug,
				topic: topic.trim() === '' ? null : topic.trim(),
				workspace_id: space === EVERYONE ? null : space,
				is_private: isPrivate,
				member_ids: members
			});

			open = false;
			onCreated(channel);
		} catch (error: unknown) {
			toast.error(describeApiError(error, 'Could not create the channel.'));
		} finally {
			saving = false;
		}
	}

	function toggle(userId: string, checked: boolean): void {
		members = checked ? [...members, userId] : members.filter((id) => id !== userId);
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="gap-0 p-0 sm:max-w-[520px]">
		<Dialog.Header class="border-b border-line px-6 py-5">
			<Dialog.Title>New channel</Dialog.Title>
			<Dialog.Description>
				Channels are where a team talks about a topic. Mention tasks, sprints, docs and branches
				with @.
			</Dialog.Description>
		</Dialog.Header>
		<form
			class="grid gap-4 px-6 py-5"
			onsubmit={(event: SubmitEvent) => {
				event.preventDefault();
				void create();
			}}
		>
			<div class="grid gap-1.5">
				<Label for="channel-name">Name</Label>
				<div class="relative">
					<span class="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-ink3">
						{#if isPrivate}<LockIcon class="size-4" />{:else}<HashIcon class="size-4" />{/if}
					</span>
					<Input
						id="channel-name"
						class="pl-8"
						maxlength={80}
						placeholder="release-train"
						bind:value={name}
					/>
				</div>
			</div>
			<div class="grid gap-1.5">
				<Label for="channel-topic">
					Topic <span class="font-normal text-ink3">(optional)</span>
				</Label>
				<Input
					id="channel-topic"
					maxlength={250}
					placeholder="What is this channel about?"
					bind:value={topic}
				/>
			</div>
			<div class="grid gap-1.5">
				<Label>Visible to</Label>
				<Select.Root type="single" bind:value={space}>
					<Select.Trigger class="w-full">{spaceName}</Select.Trigger>
					<Select.Content>
						<Select.Item value={EVERYONE}>Everyone in the workspace</Select.Item>
						{#each spaces as item (item.id)}
							<Select.Item value={item.id}>Members of {item.name}</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>
			<Label
				class="flex cursor-pointer items-center justify-between gap-4 rounded-lg border border-line px-3 py-2.5 font-normal"
			>
				<span class="grid gap-0.5">
					<span class="text-[13px] text-ink">Private</span>
					<span class="text-[12px] text-ink3">Only people you add can find and read it.</span>
				</span>
				<Switch bind:checked={isPrivate} />
			</Label>
			<div class="grid gap-2">
				<Label for="channel-people">Add people</Label>
				<Input id="channel-people" placeholder="Search people" bind:value={filter} />
				<ul class="max-h-44 overflow-y-auto rounded-lg border border-line">
					{#each others as person (person.user_id)}
						<li>
							<Label
								class="flex cursor-pointer items-center gap-2.5 px-3 py-2 font-normal hover:bg-hover"
							>
								<Checkbox
									checked={members.includes(person.user_id)}
									onCheckedChange={(checked: boolean) => toggle(person.user_id, checked)}
								/>
								<UserAvatar userId={person.user_id} name={person.display_name} size="sm" />
								<span class="text-[13px] text-ink">{person.display_name}</span>
							</Label>
						</li>
					{:else}
						<li class="px-3 py-3 text-[12.5px] text-ink3">Nobody matches.</li>
					{/each}
				</ul>
			</div>
			<Dialog.Footer class="-mx-6 mt-1 -mb-5 rounded-b-xl px-6 py-3">
				<Button variant="ghost" type="button" onclick={() => (open = false)}>Cancel</Button>
				<Button type="submit" disabled={slug === '' || saving}>
					{saving ? 'Creating…' : 'Create channel'}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
