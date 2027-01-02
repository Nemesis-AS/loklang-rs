import { createApi } from '#lib/api/client.js';

import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent, depends, params }) => {
	await parent();
	depends('loklang:library');
	try {
		const artist = await createApi(fetch).getArtist(params.artistId);

		if (!artist) {
			return {
				success: false,
				message: 'Artist not found'
			};
		}

		return {
			success: true,
			artist
		};
	} catch (err) {
		console.error('An error occurred while fetching artist!\n', err);
		return {
			success: false,
			message: 'An error occurred while loading artist...'
		};
	}
};
