/** "Alex Mercer" → "AM"; falls back to the first letter of the email. */
export function initials(name: string, email = ''): string {
	const parts = name
		.trim()
		.split(/\s+/)
		.filter((part) => part !== '');
	const letters =
		parts.length > 1
			? `${parts[0]?.[0] ?? ''}${parts.at(-1)?.[0] ?? ''}`
			: (parts[0]?.slice(0, 2) ?? '');

	return (letters === '' ? email.slice(0, 1) : letters).toUpperCase();
}
