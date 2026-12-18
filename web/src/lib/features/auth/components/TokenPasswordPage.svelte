<script lang="ts">
	import CircleAlertIcon from '@lucide/svelte/icons/circle-alert';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { tokenFromHash } from '../password-token';
	import SetPasswordForm from './SetPasswordForm.svelte';

	type Props = {
		crumb: string;
		title: string;
		lead: string;
		submitLabel: string;
		/** Where to go after success (a login notice). */
		done: string;
		expiredText: string;
		submit: (token: string, password: string) => Promise<void>;
	};
	let { crumb, title, lead, submitLabel, done, expiredText, submit }: Props = $props();

	let token = $state<string | null>(null);
	let ready = $state(false);
	let expired = $state(false);

	onMount(() => {
		token = tokenFromHash(window.location.hash);
		// Keep the one-time token out of history and the address bar.
		if (token !== null) history.replaceState(history.state, '', window.location.pathname);
		ready = true;
	});

	async function setPassword(password: string): Promise<void> {
		if (token === null) return;
		await submit(token, password);
		await goto(done, { replace: true });
	}
</script>

<nav aria-label="Breadcrumb" class="flex items-center gap-2 text-[13px]">
	<span class="font-semibold text-ink">Lava Up</span>
	<span class="text-ink3" aria-hidden="true">/</span>
	<span class="text-ink3" aria-current="page">{crumb}</span>
</nav>

<h1 class="mt-[34px] text-[28px] leading-tight font-semibold tracking-[-0.025em] text-ink">
	{title}
</h1>
<p class="mt-2 text-[13.5px] text-ink2">{lead}</p>

<div class="mt-8">
	{#if !ready}
		<div class="flex flex-col gap-3" aria-label="Loading">
			<Skeleton class="h-10 w-full rounded-lg" />
			<Skeleton class="h-10 w-full rounded-lg" />
		</div>
	{:else if token === null || expired}
		<div
			role="alert"
			class="flex gap-3 rounded-lg border border-amber-500/30 bg-amber-500/10 px-4 py-3 text-[13px] text-ink2"
		>
			<CircleAlertIcon class="mt-0.5 size-4 shrink-0 text-amber-600" />
			<div class="flex flex-col gap-1">
				<p class="font-medium text-ink">
					{token === null
						? 'This link is incomplete.'
						: 'This link has expired or was already used.'}
				</p>
				<p>{expiredText}</p>
			</div>
		</div>
		<a href="/login" class="mt-6 inline-block text-[13px] text-lava2 hover:underline">
			Back to sign in
		</a>
	{:else}
		<SetPasswordForm {submitLabel} onSubmit={setPassword} onExpired={() => (expired = true)} />
	{/if}
</div>
