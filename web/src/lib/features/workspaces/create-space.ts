/** Mirrors the backend (workspaces/values.rs): names up to 100 characters. */
export const MAX_SPACE_NAME = 100;

export function spaceNameError(name: string): string | null {
	if (name.trim() === '') return 'Give the space a name.';
	if (name.trim().length > MAX_SPACE_NAME)
		return `Keep the name under ${String(MAX_SPACE_NAME + 1)} characters.`;

	return null;
}
