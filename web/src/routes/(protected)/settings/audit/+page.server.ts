import { error } from '@sveltejs/kit';
import { paginate } from '@lavaup/sdk';
import { schemas, type AuditAction, type UserResponse } from '@lavaup/sdk/rest';
import type { PageServerLoad } from './$types';

/** The first page of the audit log, filtered by `?action=` and `?user=` (audit.view). */
export const load: PageServerLoad = async ({ locals, url }) => {
	if (!(locals.me?.permissions.includes('audit.view') ?? false))
		error(403, 'The audit log is for admins.');
	const api = locals.api.api;
	const parsed = schemas.zAuditAction.safeParse(url.searchParams.get('action'));
	const action: AuditAction | null = parsed.success ? parsed.data : null;
	const userId = url.searchParams.get('user');
	const filters = {
		...(action === null ? {} : { action }),
		...(userId === null || userId === '' ? {} : { user_id: userId })
	};
	const users: UserResponse[] = [];
	const [page] = await Promise.all([
		api.audit.list({ limit: 50, ...filters }),
		(async () => {
			if (!locals.me?.permissions.includes('users.view')) return;
			for await (const user of paginate((cursor) =>
				api.users.list({ limit: 100, ...(cursor === undefined ? {} : { cursor }) })
			))
				users.push(user);
		})()
	]);

	return {
		events: page.items,
		next: page.next_cursor,
		filters,
		actions: schemas.zAuditAction.options,
		users: users.map((user) => ({ id: user.id, name: user.display_name, email: user.email }))
	};
};
