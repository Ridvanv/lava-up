import { describe, expect, it } from 'vitest';
import { mentionParts } from './mention-parts';

const ID = '01a26f86-ca8e-7171-a8b5-49fc8b6befc7';

describe('mentionParts', () => {
	it('names mentions and keeps the text around them', () => {
		expect(mentionParts(`Hi <@${ID}>, look`, () => 'Dario')).toEqual([
			{ kind: 'text', text: 'Hi ' },
			{ kind: 'mention', userId: ID, name: 'Dario' },
			{ kind: 'text', text: ', look' }
		]);
	});

	it('leaves text without mentions alone and names unknown people "Someone"', () => {
		expect(mentionParts('plain', () => null)).toEqual([{ kind: 'text', text: 'plain' }]);
		expect(mentionParts(`<@${ID}>`, () => null)).toEqual([
			{ kind: 'mention', userId: ID, name: 'Someone' }
		]);
	});
});
