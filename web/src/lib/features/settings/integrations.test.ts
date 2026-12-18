import { describe, expect, it } from 'vitest';
import {
	describeSecret,
	formatBytes,
	intervalLabel,
	isBackupKey,
	parseRepo,
	randomBase64,
	randomHex
} from './integrations';

describe('integration helpers', () => {
	it('generates keys of the right size', () => {
		expect(isBackupKey(randomBase64(32))).toBe(true);
		expect(isBackupKey(randomBase64(16))).toBe(false);
		expect(isBackupKey('not base64!')).toBe(false);
		expect(randomHex()).toMatch(/^[0-9a-f]{40}$/);
	});

	it('parses owner/repo, also from a GitHub URL', () => {
		expect(parseRepo('acme/web')).toEqual({ owner: 'acme', repo: 'web' });
		expect(parseRepo('https://github.com/acme/web.git')).toEqual({ owner: 'acme', repo: 'web' });
		expect(parseRepo('acme')).toBeNull();
		expect(parseRepo('acme/bad name')).toBeNull();
		expect(parseRepo('acme/..')).toBeNull();
	});

	it('describes secrets without revealing them', () => {
		expect(describeSecret({ set: false, hint: null, source: null })).toBe('Not set');
		expect(describeSecret({ set: true, hint: '1234', source: 'workspace' })).toBe(
			'Saved · ends in 1234'
		);
		expect(describeSecret({ set: true, hint: null, source: 'environment' })).toMatch(/environment/);
	});

	it('formats sizes and schedules', () => {
		expect(formatBytes(null)).toBe('—');
		expect(formatBytes(512)).toBe('512 B');
		expect(formatBytes(1536)).toBe('1.5 KB');
		expect(formatBytes(5 * 1024 * 1024)).toBe('5.0 MB');
		expect(intervalLabel(24)).toBe('Daily');
		expect(intervalLabel(36)).toBe('Every 36 hours');
	});
});
