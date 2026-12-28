import { describe, expect, it, vi } from 'vitest';

import { createPictureLoader, FALLBACK_PICTURE } from './pictureLoader.js';

describe('createPictureLoader', () => {
	it('caches pictures by id across components', async () => {
		const fetchPicture = vi.fn(async (id: string) => `data:image/png;base64,${id}`);
		const loadPicture = createPictureLoader(fetchPicture);

		const first = loadPicture('picture-1');
		const second = loadPicture('picture-1');

		expect(second).toBe(first);
		await expect(first).resolves.toBe('data:image/png;base64,picture-1');
		await expect(loadPicture('picture-2')).resolves.toBe('data:image/png;base64,picture-2');
		expect(fetchPicture).toHaveBeenCalledTimes(2);
	});

	it('uses the fallback for empty and failed responses', async () => {
		const fetchPicture = vi.fn(async (id: string) => {
			if (id === 'empty') return '  ';
			throw new Error('request failed');
		});
		const loadPicture = createPictureLoader(fetchPicture);

		await expect(loadPicture('empty')).resolves.toBe(FALLBACK_PICTURE);
		await expect(loadPicture('broken')).resolves.toBe(FALLBACK_PICTURE);
		await expect(loadPicture('broken')).resolves.toBe(FALLBACK_PICTURE);
		expect(fetchPicture).toHaveBeenCalledTimes(2);
	});
});
