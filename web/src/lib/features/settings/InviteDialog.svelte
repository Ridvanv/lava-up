<script lang="ts">
	import CheckCircleIcon from '@lucide/svelte/icons/circle-check';
	import MailIcon from '@lucide/svelte/icons/mail';
	import PlusIcon from '@lucide/svelte/icons/plus';
	import XIcon from '@lucide/svelte/icons/x';
	import type { Role, UserResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { cn } from '#lib/utils.js';
	import { isEmail, nameFromEmail, parseEmails, ROLE_HINTS, ROLE_LABELS, ROLES } from './members';

	type Props = {
		open: boolean;
		spaces: readonly { id: string; name: string }[];
		/** Addresses that already have an account (invites to them are refused). */
		taken: readonly string[];
		onInvited: (users: UserResponse[]) => void;
	};
	let { open = $bindable(), spaces, taken, onInvited }: Props = $props();

	type Row = { key: number; email: string; name: string; named: boolean; error: string | null };

	const api = getAppProvider().api;
	let next = 0;
	const blank = (email = ''): Row => ({
		key: next++,
		email,
		name: nameFromEmail(email),
		named: false,
		error: null
	});

	let rows = $state<Row[]>([blank()]);
	let role = $state<Role>('developer');
	let chosenSpaces = $state<string[]>([]);
	let sending = $state(false);

	$effect(() => {
		if (!open) return;
		rows = [blank()];
		role = 'developer';
		chosenSpaces = [];
	});

	const filled = $derived(rows.filter((row) => row.email.trim() !== ''));

	function setEmail(row: Row, value: string): void {
		const emails = parseEmails(value);

		// A pasted list becomes one row per address.
		if (emails.length > 1) {
			const index = rows.indexOf(row);
			const added = emails.map((email) => blank(email));

			rows = [...rows.slice(0, index), ...added, ...rows.slice(index + 1)];

			return;
		}
		row.email = value;
		row.error = null;
		if (!row.named) row.name = nameFromEmail(value);
	}

	function validate(): boolean {
		const seen: string[] = [];

		for (const row of filled) {
			const email = row.email.trim().toLowerCase();

			row.error = !isEmail(email)
				? 'Enter a valid email address.'
				: taken.includes(email)
					? 'Already a member.'
					: seen.includes(email)
						? 'Listed twice.'
						: row.name.trim() === ''
							? 'Add a name.'
							: null;
			seen.push(email);
		}

		return filled.length > 0 && filled.every((row) => row.error === null);
	}

	async function send(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (sending || !validate()) return;
		sending = true;
		const invited: UserResponse[] = [];
		const failed: Row[] = [];

		for (const row of filled) {
			try {
				const user = await api.users.invite({
					email: row.email.trim(),
					display_name: row.name.trim(),
					role
				});

				invited.push(user);
				await Promise.all(chosenSpaces.map((space) => api.workspaces.add(space, user.id)));
			} catch (error) {
				row.error = describeApiError(error, 'Could not invite.');
				failed.push(row);
			}
		}
		sending = false;
		if (invited.length > 0) {
			onInvited(invited);
			toast.success(
				invited.length === 1
					? `Invitation sent to ${invited[0]?.email ?? ''}`
					: `${String(invited.length)} invitations sent`,
				{ description: 'They get an email with a link to set their password.' }
			);
		}
		if (failed.length === 0) open = false;
		else rows = failed;
	}

	function toggleSpace(id: string, checked: boolean): void {
		chosenSpaces = checked ? [...chosenSpaces, id] : chosenSpaces.filter((space) => space !== id);
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="sm:max-w-[560px]">
		<Dialog.Header>
			<Dialog.Title>Invite people</Dialog.Title>
			<Dialog.Description>
				Each person gets an email with a link to set their password and join. The link is valid for
				3 days; you can resend it.
			</Dialog.Description>
		</Dialog.Header>

		<form onsubmit={send} novalidate class="flex flex-col gap-5">
			<div class="flex flex-col gap-2">
				<div class="grid grid-cols-[1fr_1fr_28px] gap-2 text-[12px] font-medium text-ink2">
					<span>Email</span><span>Name</span><span></span>
				</div>
				{#each rows as row (row.key)}
					<div class="flex flex-col gap-1">
						<div class="grid grid-cols-[1fr_1fr_28px] items-center gap-2">
							<Input
								type="email"
								placeholder="name@company.com"
								aria-label="Email"
								value={row.email}
								oninput={(event: Event & { currentTarget: HTMLInputElement }) =>
									setEmail(row, event.currentTarget.value)}
								aria-invalid={row.error !== null}
								autocomplete="off"
								class="h-9 text-[13px]"
							/>
							<Input
								placeholder="Full name"
								aria-label="Name"
								bind:value={row.name}
								oninput={() => (row.named = true)}
								class="h-9 text-[13px]"
							/>
							<Button
								variant="ghost"
								size="icon-sm"
								aria-label="Remove"
								disabled={rows.length === 1}
								onclick={() => (rows = rows.filter((item) => item !== row))}
							>
								<XIcon />
							</Button>
						</div>
						{#if row.error !== null}
							<p class="text-[12px] text-red-600 dark:text-red-400">{row.error}</p>
						{/if}
					</div>
				{/each}
				<Button
					variant="ghost"
					size="sm"
					class="w-fit gap-1.5 text-ink2"
					onclick={() => (rows = [...rows, blank()])}
				>
					<PlusIcon class="size-4" /> Add another
				</Button>
				<p class="text-[11.5px] text-ink3">Tip: paste a list of addresses into an email field.</p>
			</div>

			<div class="flex flex-col gap-2">
				<span class="text-[12.5px] font-medium text-ink" id="invite-role">Role</span>
				<Select.Root type="single" bind:value={role}>
					<Select.Trigger aria-labelledby="invite-role" class="h-9 w-full">
						{ROLE_LABELS[role]}
					</Select.Trigger>
					<Select.Content>
						{#each ROLES as option (option)}
							<Select.Item value={option} label={ROLE_LABELS[option]}>
								<div class="flex flex-col">
									<span>{ROLE_LABELS[option]}</span>
									<span class="text-[11.5px] text-ink3">{ROLE_HINTS[option]}</span>
								</div>
							</Select.Item>
						{/each}
					</Select.Content>
				</Select.Root>
			</div>

			{#if spaces.length > 0}
				<fieldset class="flex flex-col gap-2">
					<legend class="mb-2 text-[12.5px] font-medium text-ink">
						Add to spaces <span class="font-normal text-ink3">(optional)</span>
					</legend>
					<div class="grid max-h-36 gap-1 overflow-y-auto sm:grid-cols-2">
						{#each spaces as space (space.id)}
							{@const checked = chosenSpaces.includes(space.id)}
							<label
								class={cn(
									'flex cursor-pointer items-center gap-2 rounded-md border border-line2 px-2.5 py-2 text-[13px] text-ink2 hover:bg-hover',
									checked && 'border-lava/40 bg-lava/5 text-ink'
								)}
							>
								<Checkbox
									{checked}
									onCheckedChange={(value: boolean) => toggleSpace(space.id, value)}
								/>
								<span class="truncate">{space.name}</span>
							</label>
						{/each}
					</div>
				</fieldset>
			{/if}

			<Dialog.Footer class="items-center">
				<span class="mr-auto hidden items-center gap-1.5 text-[12px] text-ink3 sm:flex">
					{#if filled.length > 0}
						<CheckCircleIcon class="size-3.5" />
						{filled.length}
						{filled.length === 1 ? 'person' : 'people'}
					{/if}
				</span>
				<Button variant="ghost" onclick={() => (open = false)}>Cancel</Button>
				<Button type="submit" disabled={sending || filled.length === 0} class="gap-1.5">
					{#if sending}<Spinner />{:else}<MailIcon class="size-4" />{/if}
					Send {filled.length > 1 ? `${String(filled.length)} invites` : 'invite'}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
