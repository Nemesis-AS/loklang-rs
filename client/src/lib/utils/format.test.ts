import { describe, expect, it } from 'vitest';

import { formatArtists, formatDuration } from './format.js';

describe('formatArtists', () => {
	it('joins artist names like the UI did before', () => {
		expect(formatArtists(['Artist One', 'Artist Two'])).toBe('Artist One, Artist Two');
	});

	it('handles empty and missing artist lists', () => {
		expect(formatArtists([])).toBe('');
		expect(formatArtists(null)).toBe('');
		expect(formatArtists(undefined)).toBe('');
	});
});

describe('formatDuration', () => {
	it('formats whole seconds', () => {
		expect(formatDuration(0)).toBe('0:00');
		expect(formatDuration(59)).toBe('0:59');
		expect(formatDuration(60)).toBe('1:00');
		expect(formatDuration(3_723)).toBe('62:03');
	});

	it('truncates fractions and handles invalid values like before', () => {
		expect(formatDuration(59.9)).toBe('0:59');
		expect(formatDuration(-4)).toBe('0:00');
		expect(formatDuration(Number.NaN)).toBe('0:00');
	});
});
