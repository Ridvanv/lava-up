<script lang="ts">
	import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
	import MailCheckIcon from '@lucide/svelte/icons/mail-check';
	import MailIcon from '@lucide/svelte/icons/mail';
	import { untrack } from 'svelte';
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Field from '#lib/components/ui/field/index.js';
	import * as InputGroup from '#lib/components/ui/input-group/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { isEmail } from '#lib/features/settings/members.js';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';

	const api = getAppProvider().api;

	let email = $state(untrack(() => page.url.searchParams.get('email') ?? ''));
	let pending = $state(false);
	let sent = $state(false);
	let error = $state<string | null>(null);

	async function submit(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (pending) return;
		if (!isEmail(email)) {
			error = 'Enter a valid email address.';

			return;
		}
		error = null;
		pending = true;
		try {
			await api.auth.forgotPassword({ email: email.trim() });
			sent = true;
		} catch (failure) {
			error = describeApiError(failure, 'Something went wrong. Try again.');
		} finally {
			pending = false;
		}
	}
</script>

<svelte:head><title>Lava Up — Forgot password</title></svelte:head>

<nav aria-label="Breadcrumb" class="flex items-center gap-2 text-[13px]">
	<span class="font-semibold text-ink">Lava Up</span>
	<span class="text-ink3" aria-hidden="true">/</span>
	<span class="text-ink3" aria-current="page">Forgot password</span>
</nav>

{#if sent}
	<span class="mt-[34px] flex size-11 items-center justify-center rounded-xl bg-lava/10 text-lava2">
		<MailCheckIcon class="size-5" />
	</span>
	<h1 class="mt-5 text-[28px] leading-tight font-semibold tracking-[-0.025em] text-ink">
		Check your inbox
	</h1>
	<p class="mt-2 text-[13.5px] text-ink2">
		If an account exists for <span class="font-medium text-ink">{email.trim()}</span>, we sent a
		link to choose a new password.
	</p>
	<a href="/login" class="mt-8 inline-block text-[13px] text-lava2 hover:underline">
		Back to sign in
	</a>
{:else}
	<h1 class="mt-[34px] text-[28px] leading-tight font-semibold tracking-[-0.025em] text-ink">
		Forgot your password?
	</h1>
	<p class="mt-2 text-[13.5px] text-ink2">Enter your work email and we'll send you a reset link.</p>

	<form novalidate onsubmit={submit} class="mt-8">
		<Field.Group class="gap-3.5">
			<Field.Field data-invalid={error !== null} class="gap-2">
				<Field.Label for="forgot-email" class="text-[12.5px] font-medium text-ink">
					Work email
				</Field.Label>
				<InputGroup.Root class="h-10 rounded-lg border-line bg-card2/45 dark:bg-card2/45">
					<InputGroup.Addon class="pl-3 text-ink3"><MailIcon /></InputGroup.Addon>
					<InputGroup.Input
						id="forgot-email"
						type="email"
						autocomplete="username"
						placeholder="you@company.com"
						class="text-[13.5px] placeholder:text-ink3"
						autofocus
						bind:value={email}
					/>
				</InputGroup.Root>
				{#if error !== null}
					<p role="alert" class="text-[12px] text-red-600 dark:text-red-400">{error}</p>
				{/if}
			</Field.Field>
			<Button type="submit" class="mt-2 h-10 w-full rounded-lg text-[13.5px]" disabled={pending}>
				{#if pending}<Spinner />{/if}
				Send reset link
				{#if !pending}<ArrowRightIcon />{/if}
			</Button>
		</Field.Group>
	</form>
	<a href="/login" class="mt-6 inline-block text-[13px] text-ink3 hover:text-ink">
		Back to sign in
	</a>
{/if}
