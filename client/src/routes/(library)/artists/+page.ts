import { createApi } from '#lib/api/client.js';

import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent, depends }) => {
	await parent();
	depends('loklang:library');
	try {
		const artists = await createApi(fetch).getArtists();

		return {
			success: true,
			artists
		};
	} catch (err) {
		console.error('An error occurred while fetching artists!\n', err);
		return {
			success: false,
			message: 'An error occurred while loading artists...'
		};
	}
};
