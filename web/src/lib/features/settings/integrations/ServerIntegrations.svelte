<script lang="ts">
	import MailIcon from '@lucide/svelte/icons/mail';
	import type { EmailIntegrationResponse } from '@lavaup/sdk/rest';
	import SettingsCard from '../SettingsCard.svelte';
	import IntegrationHeader from './IntegrationHeader.svelte';

	type Props = { email: EmailIntegrationResponse };
	let { email }: Props = $props();
</script>

<!-- Server-level: SMTP credentials live in the server's environment, so this is read-only here. -->
<div class="grid gap-4">
	<SettingsCard>
		<IntegrationHeader
			icon={MailIcon}
			tone="bg-[#ea580c]"
			name="Email"
			description="Invitations, password resets and notifications."
			connected={true}
			readonly
		/>
		<dl class="mt-4 grid grid-cols-[80px_1fr] gap-y-1.5 text-[12.5px]">
			<dt class="text-ink3">Sender</dt>
			<dd class="truncate text-ink2">{email.from}</dd>
			<dt class="text-ink3">Server</dt>
			<dd class="truncate font-mono text-ink2">{email.host}:{email.port}</dd>
			<dt class="text-ink3">Security</dt>
			<dd class="text-ink2">
				{email.tls === 'none' ? 'None (development)' : email.tls === 'tls' ? 'TLS' : 'STARTTLS'}
			</dd>
		</dl>
	</SettingsCard>
</div>
