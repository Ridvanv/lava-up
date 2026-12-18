/** Why a file was not taken before upload (the backend still has the last word, e.g. 413). */
export type FileRejection = { file: File; reason: 'too_large' | 'type_not_allowed' | 'too_many' };

/** Whether `file` matches an `accept` list like "image/*,.pdf,application/zip"; none = anything. */
export function accepts(file: File, accept: string | undefined): boolean {
	if (accept === undefined) return true;

	return accept
		.split(',')
		.map((rule) => rule.trim().toLowerCase())
		.some((rule) => {
			if (rule.endsWith('/*')) return file.type.startsWith(rule.slice(0, -1));
			if (rule.startsWith('.')) return file.name.toLowerCase().endsWith(rule);

			return file.type === rule;
		});
}

/** Splits picked files into those to upload and those rejected up front. */
export function sortFiles(
	files: Iterable<File>,
	rules: { accept?: string; maxSizeBytes: number | null; maxFiles: number }
): { accepted: File[]; rejected: FileRejection[] } {
	const accepted: File[] = [];
	const rejected: FileRejection[] = [];

	for (const file of files) {
		if (accepted.length >= rules.maxFiles) rejected.push({ file, reason: 'too_many' });
		else if (!accepts(file, rules.accept)) rejected.push({ file, reason: 'type_not_allowed' });
		else if (rules.maxSizeBytes !== null && file.size > rules.maxSizeBytes)
			rejected.push({ file, reason: 'too_large' });
		else accepted.push(file);
	}

	return { accepted, rejected };
}
