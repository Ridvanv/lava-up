import { describe, expect, it } from 'vitest';
import { fileExtension, formatBytes } from './file-size';

describe('formatBytes', () => {
	it('picks a readable unit', () => {
		expect(formatBytes(532)).toBe('532 B');
		expect(formatBytes(2048)).toBe('2 KB');
		expect(formatBytes(3_500_000)).toBe('3.3 MB');
	});
});

describe('fileExtension', () => {
	it('reads the last extension', () => {
		expect(fileExtension('report.final.pdf')).toBe('PDF');
		expect(fileExtension('README')).toBe('FILE');
		expect(fileExtension('.env')).toBe('FILE');
	});
});
