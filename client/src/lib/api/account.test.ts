import { expect, test } from 'vitest';
import { shouldRefreshLibrary, type LibraryStatus } from './account.js';

test('refreshes once when a scan completes before the first poll', () => {
	const ready: LibraryStatus = { status: 'ready' };
	expect(shouldRefreshLibrary({ status: 'scanning' }, ready)).toBe(true);
	expect(shouldRefreshLibrary(undefined, ready)).toBe(true);
	expect(shouldRefreshLibrary(ready, ready)).toBe(false);
	expect(shouldRefreshLibrary(ready, { status: 'scanning' })).toBe(false);
});
