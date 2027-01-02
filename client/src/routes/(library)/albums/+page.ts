import { createApi } from '#lib/api/client.js';

import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent, depends }) => {
	await parent();
	depends('loklang:library');
	try {
		const albums = await createApi(fetch).getAlbums();

		return {
			success: true,
			albums
		};
	} catch (err) {
		console.error('An error occurred while fetching albums!\n', err);
		return {
			success: false,
			message: 'An error occurred while loading albums...'
		};
	}
};
