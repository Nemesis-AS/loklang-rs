import { error, redirect } from '@sveltejs/kit';
import { AccountApiError, accountApi } from '#lib/api/account.js';
import type { LayoutLoad } from './$types';

export const ssr = false;

export const load: LayoutLoad = async ({ fetch, route }) => {
	const authPage = route.id === '/login' || route.id === '/setup';
	let session;
	try {
		session = await accountApi(fetch).session();
	} catch (failure) {
		if (!(failure instanceof AccountApiError) || failure.status !== 401) {
			error(503, 'Could not reach Loklang. Try refreshing in a moment.');
		}

		const destination = failure.code === 'setup_required' ? '/setup' : '/login';
		if (route.id !== destination) redirect(303, destination);
		return { session: null };
	}

	const settingsPage = route.id === '/admin/settings';
	if (authPage || (session.needsLibrarySetup && !settingsPage)) {
		redirect(303, session.needsLibrarySetup ? '/admin/settings' : '/');
	}
	if ((settingsPage || route.id === '/admin/settings/users') && session.user.role !== 'admin') {
		error(403, 'Only an admin can manage settings.');
	}
	return { session };
};
