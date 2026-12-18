<script lang="ts">
	import TokenPasswordPage from '#lib/features/auth/components/TokenPasswordPage.svelte';
	import { getAppProvider } from '#lib/providers/app/app-provider.js';

	const api = getAppProvider().api;
</script>

<svelte:head><title>Lava Up — Choose a new password</title></svelte:head>

<!-- The password reset email links here with `#token=`. -->
<TokenPasswordPage
	crumb="Reset password"
	title="Choose a new password"
	lead="You'll be signed out on every device, then you can log in with the new password."
	submitLabel="Change password"
	done="/login?reason=password_reset"
	expiredText="Reset links work once and expire quickly. Request a new one from the sign-in page."
	submit={(token: string, password: string) => api.auth.resetPassword({ token, password })}
/>
