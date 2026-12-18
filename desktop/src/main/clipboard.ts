/** Text the page may copy through the bridge: links and task keys are far shorter than this. */
const MAX_COPY_CHARACTERS = 5_000;

export function isCopyableText(value: unknown): value is string {
	return typeof value === 'string' && value.length <= MAX_COPY_CHARACTERS;
}
