import { error } from '@sveltejs/kit';
import type { TemplateResponse } from '@lavaup/sdk/rest';
import type { PageServerLoad } from './$types';

/** Every space's templates, active and archived (tasks.manage). */
export const load: PageServerLoad = async ({ locals, parent, depends }) => {
	depends('settings:templates');
	if (!(locals.me?.permissions.includes('tasks.manage') ?? false))
		error(403, 'Templates are managed by people who manage tasks.');
	const api = locals.api.api;
	const { spaces } = await parent();
	const perSpace = await Promise.all(
		spaces.map(async (space) => {
			const [active, archived] = await Promise.all([
				api.templates.list(space.id).catch((): TemplateResponse[] => []),
				api.templates.list(space.id, { archived: true }).catch((): TemplateResponse[] => [])
			]);

			return {
				space: { id: space.id, name: space.name },
				templates: active.filter((template) => template.archived_at === null),
				archived: archived.filter((template) => template.archived_at !== null)
			};
		})
	);

	return { perSpace };
};
