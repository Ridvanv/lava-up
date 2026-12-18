<script lang="ts">
	import CopyIcon from '@lucide/svelte/icons/copy';
	import DownloadIcon from '@lucide/svelte/icons/download';
	import ExternalLinkIcon from '@lucide/svelte/icons/external-link';
	import ShieldCheckIcon from '@lucide/svelte/icons/shield-check';
	import ShieldIcon from '@lucide/svelte/icons/shield';
	import type { TwoFactorSetupResponse } from '@lavaup/sdk/rest';
	import { toast } from 'svelte-sonner';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import SettingsCard from '#lib/features/settings/SettingsCard.svelte';
	import { describeApiError } from '#lib/features/sprints/describe-error.js';
	import { groupSecret, normalizeOtp } from '#lib/features/auth/two-factor.js';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';
	import { getUserProvider } from '#lib/providers/user/user-provider.svelte.js';
	import { recoveryCodesFile } from './account.js';

	type Mode = 'enable' | 'disable' | 'codes';

	const api = getAppProvider().api;
	const user = getUserProvider();
	const enabled = $derived(user.me?.two_factor_enabled ?? false);

	let mode = $state<Mode | null>(null);
	let setup = $state<TwoFactorSetupResponse | null>(null);
	let password = $state('');
	let code = $state('');
	let pending = $state(false);
	let codes = $state<readonly string[] | null>(null);

	const otp = $derived(normalizeOtp(code));
	const ready = $derived(password !== '' && otp.length === 6);

	function close(): void {
		mode = null;
		setup = null;
		password = '';
		code = '';
		codes = null;
	}

	async function begin(next: Mode): Promise<void> {
		close();
		if (next === 'enable') {
			pending = true;
			try {
				setup = await api.twoFactor.setup();
			} catch (error) {
				toast.error(describeApiError(error, 'Could not start the setup.'));
				pending = false;

				return;
			}
			pending = false;
		}
		mode = next;
	}

	async function confirm(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (!ready || pending || mode === null) return;
		pending = true;
		try {
			if (mode === 'enable') {
				codes = (await api.twoFactor.enable({ password, code: otp })).recovery_codes;
				await user.refresh();
			} else if (mode === 'codes') {
				codes = (await api.twoFactor.regenerateRecoveryCodes({ password, code: otp }))
					.recovery_codes;
			} else {
				await api.twoFactor.disable({ password, code: otp });
				await user.refresh();
				toast.success('Two-factor sign-in is off.');
				close();
			}
		} catch (error) {
			toast.error(describeApiError(error, 'That did not work. Check the code and password.'));
		} finally {
			pending = false;
		}
	}

	async function copy(text: string, what: string): Promise<void> {
		await navigator.clipboard.writeText(text);
		toast.success(`${what} copied`);
	}

	function download(list: readonly string[]): void {
		const blob = new Blob([recoveryCodesFile(list, user.me?.email ?? '')], { type: 'text/plain' });
		const link = document.createElement('a');

		link.href = URL.createObjectURL(blob);
		link.download = 'lava-up-recovery-codes.txt';
		link.click();
		URL.revokeObjectURL(link.href);
	}

	const titles: Record<Mode, string> = {
		enable: 'Turn on two-factor sign-in',
		disable: 'Turn off two-factor sign-in',
		codes: 'New recovery codes'
	};
</script>

<SettingsCard
	title="Two-factor sign-in"
	description="Ask for a code from an authenticator app after the password."
>
	{#snippet aside()}
		<Badge variant={enabled ? 'default' : 'secondary'} class="gap-1">
			{#if enabled}<ShieldCheckIcon /> On{:else}<ShieldIcon /> Off{/if}
		</Badge>
	{/snippet}
	<p class="text-[13px] text-ink2">
		{enabled
			? 'Your account asks for a code at every sign-in. Keep your recovery codes somewhere safe.'
			: 'Use any authenticator app (1Password, Google Authenticator, Authy…). You get recovery codes for when the phone is not at hand.'}
	</p>
	{#snippet footer()}
		{#if enabled}
			<Button variant="outline" size="sm" onclick={() => void begin('codes')}>
				New recovery codes
			</Button>
			<Button variant="destructive" size="sm" onclick={() => void begin('disable')}>
				Turn off
			</Button>
		{:else}
			<Button size="sm" disabled={pending} onclick={() => void begin('enable')}>
				{#if pending}<Spinner />{/if} Set up
			</Button>
		{/if}
	{/snippet}
</SettingsCard>

<Dialog.Root
	open={mode !== null}
	onOpenChange={(open) => {
		if (!open) close();
	}}
>
	<Dialog.Content class="sm:max-w-[480px]">
		<Dialog.Header>
			<Dialog.Title>{mode === null ? '' : titles[mode]}</Dialog.Title>
			<Dialog.Description>
				{codes !== null
					? 'Save these codes now. They are shown only once, and each works one time.'
					: 'Confirm with your password and a current code from your authenticator app.'}
			</Dialog.Description>
		</Dialog.Header>

		{#if codes !== null}
			<ul
				class="grid grid-cols-2 gap-x-6 gap-y-1.5 rounded-lg border border-line bg-card2/50 px-4 py-3 font-mono text-[13px] text-ink"
			>
				{#each codes as item (item)}<li>{item}</li>{/each}
			</ul>
			<Dialog.Footer>
				<Button
					variant="outline"
					size="sm"
					onclick={() => codes && void copy(codes.join('\n'), 'Codes')}
				>
					<CopyIcon /> Copy
				</Button>
				<Button variant="outline" size="sm" onclick={() => codes && download(codes)}>
					<DownloadIcon /> Download
				</Button>
				<Button size="sm" onclick={close}>Done</Button>
			</Dialog.Footer>
		{:else}
			<form onsubmit={confirm} novalidate class="flex flex-col gap-4">
				{#if mode === 'enable' && setup !== null}
					<ol class="flex list-decimal flex-col gap-3 pl-5 text-[13px] text-ink2">
						<li>
							Add an account in your authenticator app with this key:
							<div class="mt-2 flex items-center gap-2">
								<code
									class="rounded-md border border-line bg-card2/60 px-2.5 py-1.5 font-mono text-[13px] tracking-wider text-ink"
								>
									{groupSecret(setup.secret)}
								</code>
								<Button
									variant="ghost"
									size="icon-sm"
									aria-label="Copy key"
									onclick={() => setup && void copy(setup.secret, 'Key')}
								>
									<CopyIcon />
								</Button>
							</div>
							<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- otpauth: opens the authenticator app -->
							<a
								href={setup.otpauth_uri}
								class="mt-2 inline-flex items-center gap-1 text-[12.5px] text-lava2 hover:underline"
							>
								Open in authenticator app <ExternalLinkIcon class="size-3" />
							</a>
						</li>
						<li>Enter the 6-digit code it shows, and your password.</li>
					</ol>
				{/if}
				<div class="grid gap-3 sm:grid-cols-2">
					<label class="flex flex-col gap-1.5 text-[12.5px] font-medium text-ink">
						Code
						<Input
							autocomplete="one-time-code"
							inputmode="numeric"
							placeholder="123 456"
							class="h-9 font-mono tracking-widest"
							bind:value={code}
						/>
					</label>
					<label class="flex flex-col gap-1.5 text-[12.5px] font-medium text-ink">
						Password
						<Input
							type="password"
							autocomplete="current-password"
							class="h-9"
							bind:value={password}
						/>
					</label>
				</div>
				<Dialog.Footer>
					<Button variant="ghost" size="sm" onclick={close}>Cancel</Button>
					<Button
						type="submit"
						size="sm"
						variant={mode === 'disable' ? 'destructive' : 'default'}
						disabled={!ready || pending}
					>
						{#if pending}<Spinner />{/if}
						{mode === 'disable' ? 'Turn off' : mode === 'codes' ? 'Create new codes' : 'Turn on'}
					</Button>
				</Dialog.Footer>
			</form>
		{/if}
	</Dialog.Content>
</Dialog.Root>
