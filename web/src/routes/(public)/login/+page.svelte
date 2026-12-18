<script lang="ts">
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import DemoCredentials from '#lib/features/auth/components/DemoCredentials.svelte';
	import LoginForm from '#lib/features/auth/components/LoginForm.svelte';
	import TwoFactorForm from '#lib/features/auth/components/TwoFactorForm.svelte';
	import { LOGIN_NOTICES } from '#lib/features/auth/login-errors.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { safeRedirectTarget } from '#lib/navigation/safe-redirect.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const user = getUserProvider();
	let email = $state('');
	let password = $state('');
	let step = $state<'password' | 'code'>('password');

	const notice = $derived(LOGIN_NOTICES[page.url.searchParams.get('reason') ?? ''] ?? null);

	async function enterApp(): Promise<void> {
		await goto(safeRedirectTarget(page.url.searchParams.get('to')), {
			refreshAll: true,
			replace: true
		});
	}
</script>

<svelte:head><title>Lava Up — Log in</title></svelte:head>

<nav aria-label="Breadcrumb" class="flex items-center gap-2 text-[13px]">
	<span class="font-semibold text-ink">Lava Up</span>
	<span class="text-ink3" aria-hidden="true">/</span>
	<span class="text-ink3" aria-current="page">Sign in</span>
</nav>

<h1 class="mt-[34px] text-[28px] leading-tight font-semibold tracking-[-0.025em] text-ink">
	{step === 'code' ? 'Two-factor sign-in' : 'Sign in to your workspace'}
</h1>
<p class="mt-2 text-[13.5px] text-ink2">
	{step === 'code'
		? `One more step for ${email.trim()}.`
		: 'Pick up your sprint right where you left it.'}
</p>

{#if notice !== null}
	<Alert.Root role="status" class="mt-6 border-line bg-card2/60 px-3 py-2 text-[12.5px] text-ink2">
		{notice}
	</Alert.Root>
{/if}

<div class="mt-8">
	{#if step === 'code'}
		<TwoFactorForm
			onVerify={(secret: { code: string } | { recoveryCode: string }) =>
				user.verifyTwoFactor(secret)}
			onAuthenticated={enterApp}
			onBack={() => {
				user.cancelChallenge();
				step = 'password';
			}}
		/>
	{:else}
		<LoginForm
			bind:email
			bind:password
			onLogin={(loginEmail: string, loginPassword: string) => user.login(loginEmail, loginPassword)}
			onAuthenticated={enterApp}
			onChallenge={() => (step = 'code')}
		/>
	{/if}
</div>

{#if data.demo !== null && step === 'password'}
	<div class="mt-6">
		<DemoCredentials
			email={data.demo.email}
			password={data.demo.password}
			onFill={(demoEmail: string, demoPassword: string) => {
				email = demoEmail;
				password = demoPassword;
			}}
		/>
	</div>
{/if}
