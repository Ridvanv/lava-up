<script lang="ts">
	import * as Alert from '#lib/components/ui/alert/index.js';
	import ArrowLeftIcon from '@lucide/svelte/icons/arrow-left';
	import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
	import KeyRoundIcon from '@lucide/svelte/icons/key-round';
	import ShieldCheckIcon from '@lucide/svelte/icons/shield-check';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Field from '#lib/components/ui/field/index.js';
	import * as InputGroup from '#lib/components/ui/input-group/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { describeTwoFactorError, normalizeOtp } from '../two-factor.js';

	type Props = {
		onVerify: (secret: { code: string } | { recoveryCode: string }) => Promise<void>;
		onAuthenticated: () => Promise<void>;
		onBack: () => void;
	};
	let { onVerify, onAuthenticated, onBack }: Props = $props();

	let useRecovery = $state(false);
	let value = $state('');
	let pending = $state(false);
	let error = $state<string | null>(null);

	const code = $derived(normalizeOtp(value));
	const ready = $derived(useRecovery ? value.trim().length >= 6 : code.length === 6);

	async function submit(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (pending || !ready) return;
		error = null;
		pending = true;
		try {
			await onVerify(useRecovery ? { recoveryCode: value.trim() } : { code });
			await onAuthenticated();
		} catch (failure) {
			const outcome = describeTwoFactorError(failure);

			error = outcome.message;
			if (outcome.restart) onBack();
			value = '';
		} finally {
			pending = false;
		}
	}

	function toggleMode(): void {
		useRecovery = !useRecovery;
		value = '';
		error = null;
	}
</script>

<form novalidate onsubmit={submit} aria-describedby={error === null ? undefined : 'otp-error'}>
	<Alert.Root class="mb-5 border-line bg-card2/50 px-3.5 py-3">
		<ShieldCheckIcon class="text-lava2" />
		<Alert.Description class="text-[12.5px] text-ink2">
			{useRecovery
				? 'Enter one of the recovery codes you saved when you turned on two-factor sign-in. Each code works once.'
				: 'Open your authenticator app and enter the 6-digit code for Lava Up.'}
		</Alert.Description>
	</Alert.Root>
	<Field.Field data-invalid={error !== null} class="gap-2">
		<Field.Label for="otp" class="text-[12.5px] font-medium text-ink">
			{useRecovery ? 'Recovery code' : 'Authentication code'}
		</Field.Label>
		<InputGroup.Root class="h-10 rounded-lg border-line bg-card2/45 dark:bg-card2/45">
			<InputGroup.Addon class="pl-3 text-ink3"><KeyRoundIcon /></InputGroup.Addon>
			<InputGroup.Input
				id="otp"
				autocomplete="one-time-code"
				inputmode={useRecovery ? 'text' : 'numeric'}
				placeholder={useRecovery ? 'xxxx-xxxx' : '123 456'}
				maxlength={useRecovery ? 32 : 7}
				class="font-mono text-[14px] tracking-[0.2em] placeholder:text-ink3"
				autofocus
				bind:value
				aria-invalid={error !== null}
			/>
		</InputGroup.Root>
	</Field.Field>

	<Button
		type="submit"
		disabled={pending || !ready}
		class="mt-4 h-10 w-full rounded-lg text-[14px] font-semibold"
	>
		{#if pending}<Spinner /> Verifying…{:else}Verify <ArrowRightIcon />{/if}
	</Button>

	{#if error !== null}
		<p id="otp-error" role="alert" class="mt-3 text-[12px] text-destructive">{error}</p>
	{/if}

	<div class="mt-5 flex items-center justify-between text-[13px]">
		<Button variant="link" class="h-auto p-0 text-ink3" onclick={onBack}>
			<ArrowLeftIcon /> Back
		</Button>
		<Button variant="link" class="h-auto p-0 text-lava2" onclick={toggleMode}>
			{useRecovery ? 'Use authenticator code' : 'Use a recovery code'}
		</Button>
	</div>
</form>
