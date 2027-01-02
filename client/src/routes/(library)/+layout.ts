import { accountApi } from '#lib/api/account.js';
import { createApi } from '#lib';
import type { LayoutLoad } from './$types';

export const load: LayoutLoad = async ({ fetch, parent, depends }) => {
	await parent();
	depends('loklang:library');

	const initialStatus = await accountApi(fetch)
		.libraryStatus()
		.catch(() => undefined);
	try {
		const playlists = await createApi(fetch).getPlaylists();
		return { playlists, initialStatus };
	} catch {
		return { playlists: [], initialStatus };
	}
};
