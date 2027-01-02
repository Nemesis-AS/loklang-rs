import { error, redirect } from '@sveltejs/kit';
import { accountApi, AccountApiError } from '#lib/api/account.js';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch, parent }) => {
	await parent();
	try {
		return { users: await accountApi(fetch).users() };
	} catch (failure) {
		if (failure instanceof AccountApiError) {
			if (failure.status === 401) redirect(303, '/login');
			if (failure.status === 403) error(403, failure.message);
		}
		error(503, 'Could not load users. Try refreshing in a moment.');
	}
};
