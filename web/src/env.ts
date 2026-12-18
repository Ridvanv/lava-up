import { defineEnvVars } from '@sveltejs/kit/env';
import { z } from 'zod';

/** Unset or empty → undefined. */
const optionalText = z
	.string()
	.optional()
	.transform((value) => (value === undefined || value === '' ? undefined : value));

/** Every environment variable the web app reads, validated at startup (SvelteKit 3: `$app/env/*`). */
export const variables = defineEnvVars({
	API_INTERNAL_URL: {
		description: 'Backend base URL for server-side (SSR) calls, without /api/v1.',
		schema: z
			.string()
			.optional()
			.transform((value) => (value === undefined || value === '' ? 'http://localhost:8080' : value))
			.pipe(z.url().refine((url) => !url.endsWith('/'), 'must not end with "/"'))
	},
	PUBLIC_DEMO_LOGIN: {
		public: true,
		description: 'Development only: show the demo-credentials panel on the login screen.',
		schema: z
			.string()
			.optional()
			.transform((value) => value === 'true')
	},
	DEMO_LOGIN_EMAIL: {
		description: 'Development seed account shown in the demo panel (DEV_ADMIN_EMAIL).',
		schema: optionalText
	},
	DEMO_LOGIN_PASSWORD: {
		description: 'Development seed password shown in the demo panel (DEV_ADMIN_PASSWORD).',
		schema: optionalText
	}
});
