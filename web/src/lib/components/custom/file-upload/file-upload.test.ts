import { describe, expect, it } from 'vitest';
import { accepts, sortFiles } from './file-upload-accept';

const file = (name: string, type: string, size = 10) =>
	new File([new Uint8Array(size)], name, { type });

describe('accepts', () => {
	it('matches wildcards, extensions and exact types', () => {
		expect(accepts(file('a.png', 'image/png'), 'image/*')).toBe(true);
		expect(accepts(file('a.PDF', 'application/pdf'), '.pdf')).toBe(true);
		expect(accepts(file('a.zip', 'application/zip'), 'image/*,.pdf')).toBe(false);
		expect(accepts(file('a.zip', 'application/zip'), undefined)).toBe(true);
	});
});

describe('sortFiles', () => {
	it('rejects too many, wrong type and too large', () => {
		const { accepted, rejected } = sortFiles(
			[
				file('a.png', 'image/png'),
				file('b.txt', 'text/plain'),
				file('c.png', 'image/png', 99),
				file('d.png', 'image/png')
			],
			{ accept: 'image/*', maxSizeBytes: 50, maxFiles: 1 }
		);

		expect(accepted.map((item) => item.name)).toEqual(['a.png']);
		expect(rejected.map((item) => item.reason)).toEqual(['too_many', 'too_many', 'too_many']);
	});

	it('checks type and size while there is room', () => {
		const { rejected } = sortFiles([file('b.txt', 'text/plain'), file('c.png', 'image/png', 99)], {
			accept: 'image/*',
			maxSizeBytes: 50,
			maxFiles: 5
		});

		expect(rejected.map((item) => item.reason)).toEqual(['type_not_allowed', 'too_large']);
	});
});
