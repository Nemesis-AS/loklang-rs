import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
	PUBLIC_DEV_BASE_URL: {
		public: true,
		static: true,
		description: 'Base URL of the Loklang API.',
		schema: (value) => {
			if (!value) {
				throw new Error('PUBLIC_DEV_BASE_URL is required');
			}

			try {
				new URL(value);
			} catch {
				throw new Error('PUBLIC_DEV_BASE_URL must be a valid URL');
			}

			return value.replace(/\/+$/, '');
		}
	}
});
