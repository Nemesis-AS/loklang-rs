import { error } from '@sveltejs/kit';
import { AccountApiError, accountApi } from '#lib/api/account.js';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent }) => {
	await parent();
	try {
		return await accountApi(fetch).config();
	} catch (failure) {
		if (failure instanceof AccountApiError && failure.status === 403) {
			error(403, 'Only an admin can manage library settings.');
		}
		error(503, 'Could not load library settings. Try refreshing in a moment.');
	}
};
