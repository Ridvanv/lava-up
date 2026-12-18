<script lang="ts">
	import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
	import EyeIcon from '@lucide/svelte/icons/eye';
	import EyeOffIcon from '@lucide/svelte/icons/eye-off';
	import LockIcon from '@lucide/svelte/icons/lock';
	import { ApiError } from '@lavaup/sdk';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Field from '#lib/components/ui/field/index.js';
	import * as InputGroup from '#lib/components/ui/input-group/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { cn } from '#lib/utils.js';
	import { MIN_PASSWORD, passwordError, passwordStrength } from '../password-token';

	type Props = {
		submitLabel: string;
		/** Throws on failure; an `invalid_token`-style 400 is shown as an expired link. */
		onSubmit: (password: string) => Promise<void>;
		onExpired: () => void;
	};
	let { submitLabel, onSubmit, onExpired }: Props = $props();

	let password = $state('');
	let confirm = $state('');
	let show = $state(false);
	let pending = $state(false);
	let error = $state<string | null>(null);

	const strength = $derived(passwordStrength(password));
	const strengthLabel = $derived(['', 'Too short', 'Okay', 'Good', 'Strong'][strength]);

	async function submit(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (pending) return;
		error = passwordError(password, confirm);
		if (error !== null) return;
		pending = true;
		try {
			await onSubmit(password);
		} catch (failure) {
			if (failure instanceof ApiError && failure.status === 400 && failure.fields === null) {
				onExpired();

				return;
			}
			error =
				failure instanceof ApiError && failure.fields?.['password'] !== undefined
					? `Password ${failure.fields['password']}.`
					: describeApiError(failure, 'Something went wrong. Try again.');
		} finally {
			pending = false;
		}
	}
</script>

<form novalidate onsubmit={submit} aria-describedby={error === null ? undefined : 'set-error'}>
	<Field.Group class="gap-3.5">
		<Field.Field class="gap-2">
			<Field.Label for="new-password" class="text-[12.5px] font-medium text-ink">
				New password
			</Field.Label>
			<InputGroup.Root class="h-10 rounded-lg border-line bg-card2/45 dark:bg-card2/45">
				<InputGroup.Addon class="pl-3 text-ink3"><LockIcon /></InputGroup.Addon>
				<InputGroup.Input
					id="new-password"
					type={show ? 'text' : 'password'}
					autocomplete="new-password"
					placeholder="At least {MIN_PASSWORD} characters"
					class="text-[13.5px] placeholder:text-ink3"
					autofocus
					bind:value={password}
				/>
				<InputGroup.Addon align="inline-end" class="pr-2">
					<InputGroup.Button
						size="icon-xs"
						class="text-ink3 hover:text-ink"
						aria-label={show ? 'Hide password' : 'Show password'}
						aria-pressed={show}
						onclick={() => (show = !show)}
					>
						{#if show}<EyeOffIcon />{:else}<EyeIcon />{/if}
					</InputGroup.Button>
				</InputGroup.Addon>
			</InputGroup.Root>
			<div class="flex items-center gap-2" aria-live="polite">
				<div class="grid flex-1 grid-cols-4 gap-1">
					{#each [1, 2, 3, 4] as step (step)}
						<span
							class={cn(
								'h-1 rounded-full bg-line transition-colors',
								strength >= step && strength === 1 && 'bg-red-500',
								strength >= step && strength === 2 && 'bg-amber-500',
								strength >= step && strength >= 3 && 'bg-emerald-500'
							)}
						></span>
					{/each}
				</div>
				<span class="w-16 text-right text-[11.5px] text-ink3">{strengthLabel}</span>
			</div>
		</Field.Field>

		<Field.Field class="gap-2">
			<Field.Label for="confirm-password" class="text-[12.5px] font-medium text-ink">
				Confirm password
			</Field.Label>
			<InputGroup.Root class="h-10 rounded-lg border-line bg-card2/45 dark:bg-card2/45">
				<InputGroup.Addon class="pl-3 text-ink3"><LockIcon /></InputGroup.Addon>
				<InputGroup.Input
					id="confirm-password"
					type={show ? 'text' : 'password'}
					autocomplete="new-password"
					placeholder="Type it again"
					class="text-[13.5px] placeholder:text-ink3"
					bind:value={confirm}
				/>
			</InputGroup.Root>
		</Field.Field>

		{#if error !== null}
			<p id="set-error" role="alert" class="text-[12.5px] text-red-600 dark:text-red-400">
				{error}
			</p>
		{/if}

		<Button type="submit" class="mt-2 h-10 w-full rounded-lg text-[13.5px]" disabled={pending}>
			{#if pending}<Spinner />{/if}
			{submitLabel}
			{#if !pending}<ArrowRightIcon />{/if}
		</Button>
	</Field.Group>
</form>
