import type { TeamResponse } from '@lavaup/sdk/rest';

/** The team colours offered when creating or editing a team (ClickUp's palette, lowercase hex). */
export const TEAM_COLORS = [
	'#7b68ee',
	'#4466ff',
	'#1090e0',
	'#0f9d9f',
	'#3db88b',
	'#2ea52c',
	'#e8a500',
	'#ee5e99',
	'#e04040',
	'#aa8d80',
	'#5f6d7e'
] as const;

/** Up to two initials of a team name: "Frontend" → "F", "Product Design" → "PD". */
export function teamInitials(name: string): string {
	const words = name
		.trim()
		.split(/\s+/u)
		.filter((word) => word !== '');

	return (
		words.length > 1
			? `${words[0]?.[0] ?? ''}${words[1]?.[0] ?? ''}`
			: (words[0]?.slice(0, 1) ?? '?')
	).toUpperCase();
}

/** Teams whose name or people match a search (ignoring case). */
export function filterTeams(teams: readonly TeamResponse[], query: string): TeamResponse[] {
	const search = query.trim().toLowerCase();

	if (search === '') return [...teams];

	return teams.filter(
		(team) =>
			team.name.toLowerCase().includes(search) ||
			team.members.some(
				(member) =>
					member.display_name.toLowerCase().includes(search) ||
					member.email.toLowerCase().includes(search)
			)
	);
}

/** "1 person", "4 people". */
export function peopleCount(count: number): string {
	return count === 1 ? '1 person' : `${String(count)} people`;
}
