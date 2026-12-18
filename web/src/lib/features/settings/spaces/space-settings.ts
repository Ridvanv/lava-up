import type { Feature, FeatureState, WorkspaceRole } from '@lavaup/sdk/rest';

export const FEATURES: readonly { feature: Feature; label: string; hint: string }[] = [
	{ feature: 'docs', label: 'Docs', hint: 'Pages and wikis inside the space.' },
	{ feature: 'coediting', label: 'Live co-editing', hint: 'Edit docs together in real time.' },
	{ feature: 'dashboards', label: 'Dashboards', hint: 'Charts and widgets over the space’s work.' },
	{ feature: 'reporting', label: 'Reporting', hint: 'Burndown, velocity and time reports.' },
	{ feature: 'automations', label: 'Automations', hint: 'Rules that act when tasks change.' },
	{ feature: 'sharing', label: 'Public sharing', hint: 'Share sprints and docs by link.' }
];

export const SPACE_ROLES: readonly { role: WorkspaceRole; label: string; hint: string }[] = [
	{ role: 'view', label: 'View only', hint: 'Reads the space, changes nothing.' },
	{ role: 'edit', label: 'Can edit', hint: 'Their role, without managing the space.' },
	{ role: 'manage', label: 'Full role', hint: 'Everything their workspace role allows.' }
];

export function roleLabel(role: WorkspaceRole): string {
	return SPACE_ROLES.find((item) => item.role === role)?.label ?? role;
}

export function isEnabled(features: readonly FeatureState[], feature: Feature): boolean {
	return features.find((item) => item.feature === feature)?.enabled ?? false;
}

/** The full set the API wants, with one feature switched. */
export function toggled(
	features: readonly FeatureState[],
	feature: Feature,
	enabled: boolean
): FeatureState[] {
	return FEATURES.map((item) => ({
		feature: item.feature,
		enabled: item.feature === feature ? enabled : isEnabled(features, item.feature)
	}));
}

/** "0, 1, 2, 3, 5, 8" → sorted distinct numbers, or an error the form shows. */
export function parseScale(text: string): { values: number[] } | { error: string } {
	const parts = text
		.split(/[\s,]+/)
		.map((part) => part.trim())
		.filter((part) => part !== '');
	const values = parts.map(Number);

	if (values.length === 0) return { error: 'Add at least one value.' };
	if (values.some((value) => !Number.isInteger(value) || value < 0 || value > 100))
		return { error: 'Use whole numbers from 0 to 100.' };
	const distinct = values.filter((value, index) => values.indexOf(value) === index);

	if (distinct.length > 20) return { error: 'At most 20 values.' };

	return { values: distinct.sort((left, right) => left - right) };
}

export const SCALE_PRESETS: readonly { label: string; values: readonly number[] }[] = [
	{ label: 'Fibonacci', values: [0, 1, 2, 3, 5, 8, 13, 21] },
	{ label: 'Linear', values: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] },
	{ label: 'T-shirt (1–5)', values: [1, 2, 3, 4, 5] },
	{ label: 'Powers of 2', values: [1, 2, 4, 8, 16, 32] }
];

/** Every IANA zone the browser knows, UTC first. */
export function timeZones(): string[] {
	const zones = Intl.supportedValuesOf('timeZone');

	return ['UTC', ...zones.filter((zone) => zone !== 'UTC')];
}
