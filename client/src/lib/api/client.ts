import { createApiWithBase, type Api } from './client-core.js';

export { ApiError, createApiWithBase, type Api } from './client-core.js';

export function createApi(fetchFn: typeof fetch = fetch): Api {
	return createApiWithBase('/api/v1', fetchFn);
}
