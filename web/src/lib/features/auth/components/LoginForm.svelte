<script lang="ts">
	import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
	import EyeIcon from '@lucide/svelte/icons/eye';
	import EyeOffIcon from '@lucide/svelte/icons/eye-off';
	import LockIcon from '@lucide/svelte/icons/lock';
	import MailIcon from '@lucide/svelte/icons/mail';
	import { onDestroy } from 'svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Field from '#lib/components/ui/field/index.js';
	import * as InputGroup from '#lib/components/ui/input-group/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import type { LoginOutcome } from '#lib/providers/user/user-provider.svelte.js';
	import { cn } from '#lib/utils.js';
	import { describeLoginError, validateLogin, type LoginFieldErrors } from '../login-errors';

	type Props = {
		email: string;
		password: string;
		onLogin: (email: string, password: string) => Promise<LoginOutcome>;
		onAuthenticated: () => Promise<void>;
		/** The account uses two-factor sign-in: the page shows the code step. */
		onChallenge: () => void;
	};
	let {
		email = $bindable(),
		password = $bindable(),
		onLogin,
		onAuthenticated,
		onChallenge
	}: Props = $props();

	let fieldErrors = $state<LoginFieldErrors>({});
	let formError = $state<string | null>(null);
	let pending = $state(false);
	let showPassword = $state(false);
	let retryIn = $state(0);
	let passwordInput = $state<HTMLInputElement | null>(null);
	let timer: ReturnType<typeof setInterval> | undefined;

	const ready = $derived(email.trim() !== '' && password !== '');
	const blocked = $derived(pending || retryIn > 0);
	const forgotHref = $derived(
		email.trim() === ''
			? '/forgot-password'
			: `/forgot-password?email=${encodeURIComponent(email.trim())}`
	);

	// shadcn Field.Error renders only when there is a message.
	const asErrors = (message: string | undefined) =>
		message === undefined ? undefined : [{ message }];

	function startCountdown(seconds: number): void {
		clearInterval(timer);
		retryIn = seconds;
		timer = setInterval(() => {
			retryIn = Math.max(0, retryIn - 1);
			if (retryIn === 0) clearInterval(timer);
		}, 1000);
	}

	async function submit(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (blocked) return;
		formError = null;
		fieldErrors = validateLogin(email, password);
		if (fieldErrors.email !== undefined || fieldErrors.password !== undefined) return;

		pending = true;
		try {
			const outcome = await onLogin(email.trim(), password);

			if (outcome.status === 'two_factor_required') {
				password = '';
				onChallenge();

				return;
			}
			await onAuthenticated();
		} catch (error) {
			const failure = describeLoginError(error);

			formError = failure.message;
			if (failure.kind === 'fields') fieldErrors = failure.fields;
			if (failure.kind === 'rate_limited') startCountdown(failure.retryAfterSeconds);
			if (failure.kind === 'credentials') {
				password = '';
				passwordInput?.focus();
			}
		} finally {
			pending = false;
		}
	}

	onDestroy(() => clearInterval(timer));
</script>

<form
	novalidate
	onsubmit={submit}
	aria-describedby={formError === null ? undefined : 'login-error'}
>
	<Field.Group class="gap-3.5">
		<Field.Field data-invalid={fieldErrors.email !== undefined} class="gap-2">
			<Field.Label for="login-email" class="text-[12.5px] font-medium text-ink">
				Work email
			</Field.Label>
			<InputGroup.Root class="h-10 rounded-lg border-line bg-card2/45 dark:bg-card2/45">
				<InputGroup.Addon class="pl-3 text-ink3"><MailIcon /></InputGroup.Addon>
				<InputGroup.Input
					id="login-email"
					type="email"
					autocomplete="username"
					placeholder="you@company.com"
					class="text-[13.5px] placeholder:text-ink3"
					autofocus
					bind:value={email}
					aria-invalid={fieldErrors.email !== undefined}
					aria-describedby={fieldErrors.email === undefined ? undefined : 'login-email-error'}
				/>
			</InputGroup.Root>
			<Field.Error
				id="login-email-error"
				class="text-[12px]"
				errors={asErrors(fieldErrors.email)}
			/>
		</Field.Field>

		<Field.Field data-invalid={fieldErrors.password !== undefined} class="gap-2">
			<div class="flex items-center justify-between">
				<Field.Label for="login-password" class="text-[12.5px] font-medium text-ink">
					Password
				</Field.Label>
				<a href={forgotHref} class="text-[13px] text-lava2 hover:underline">Forgot password?</a>
			</div>
			<InputGroup.Root class="h-10 rounded-lg border-line bg-card2/45 dark:bg-card2/45">
				<InputGroup.Addon class="pl-3 text-ink3"><LockIcon /></InputGroup.Addon>
				<InputGroup.Input
					id="login-password"
					type={showPassword ? 'text' : 'password'}
					autocomplete="current-password"
					placeholder="••••••••"
					class="text-[13.5px] placeholder:text-ink3"
					bind:ref={passwordInput}
					bind:value={password}
					aria-invalid={fieldErrors.password !== undefined}
					aria-describedby={fieldErrors.password === undefined ? undefined : 'login-password-error'}
				/>
				<InputGroup.Addon align="inline-end" class="pr-2">
					<InputGroup.Button
						size="icon-xs"
						class="text-ink3 hover:text-ink"
						aria-label={showPassword ? 'Hide password' : 'Show password'}
						aria-pressed={showPassword}
						onclick={() => (showPassword = !showPassword)}
					>
						{#if showPassword}<EyeOffIcon />{:else}<EyeIcon />{/if}
					</InputGroup.Button>
				</InputGroup.Addon>
			</InputGroup.Root>
			<Field.Error
				id="login-password-error"
				class="text-[12px]"
				errors={asErrors(fieldErrors.password)}
			/>
		</Field.Field>
	</Field.Group>

	<Button
		type="submit"
		disabled={blocked}
		data-ready={ready}
		class={cn(
			'mt-3.5 h-10 w-full rounded-lg text-[14px] font-semibold hover:bg-lava/90',
			!ready && 'bg-lava/55 text-white/55 hover:bg-lava/60'
		)}
	>
		{#if pending}
			<Spinner /> Signing in…
		{:else if retryIn > 0}
			Try again in {retryIn}s
		{:else}
			Sign in <ArrowRightIcon />
		{/if}
	</Button>

	{#if formError !== null}
		<p id="login-error" role="alert" class="mt-3 text-[12px] text-destructive">{formError}</p>
	{/if}
</form>
