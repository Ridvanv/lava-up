<script lang="ts">
	import TokenPasswordPage from '#lib/features/auth/components/TokenPasswordPage.svelte';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';

	const api = getAppProvider().api;
</script>

<svelte:head><title>Lava Up — Join your workspace</title></svelte:head>

<!-- The invitation email links here with `#token=` (backend users::invite). -->
<TokenPasswordPage
	crumb="Join"
	title="You're invited"
	lead="Choose a password to activate your account and join the workspace."
	submitLabel="Activate account"
	done="/login?reason=activated"
	expiredText="Invitation links work once and for 3 days. Ask your admin to resend the invitation."
	submit={(token: string, password: string) => api.auth.activate({ token, password })}
/>
