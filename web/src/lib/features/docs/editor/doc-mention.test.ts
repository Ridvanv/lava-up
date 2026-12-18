import { describe, expect, it } from 'vitest';
import { docMentionQuery, mentionMarkdown } from './doc-mention';

describe('doc mentions', () => {
	it('writes the backend link syntax and escapes brackets', () => {
		expect(mentionMarkdown('01a2-x', 'Dario Dooley')).toBe('[@Dario Dooley](user:01a2-x)');
		expect(mentionMarkdown('id', 'A]B')).toBe('[@A\\]B](user:id)');
	});

	it('finds the @query being typed', () => {
		expect(docMentionQuery('Ask @da')).toEqual({ start: 4, query: 'da' });
		expect(docMentionQuery('@')).toEqual({ start: 0, query: '' });
		expect(docMentionQuery('Dario Dooley')).toBeNull();
		expect(docMentionQuery('mail me at a@b')).toBeNull();
	});
});
