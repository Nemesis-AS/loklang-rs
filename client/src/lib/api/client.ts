import { PUBLIC_DEV_BASE_URL } from '$app/env/public';

import { createApiWithBase, type Api } from './client-core.js';

export { ApiError, createApiWithBase, type Api } from './client-core.js';

export function createApi(fetchFn: typeof fetch = fetch): Api {
	return createApiWithBase(PUBLIC_DEV_BASE_URL, fetchFn);
}
