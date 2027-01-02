import { expect, test } from 'vitest';
import {
	accountApi,
	AccountApiError,
	shouldRefreshLibrary,
	type LibraryStatus
} from './account.js';

test('refreshes once when a scan completes before the first poll', () => {
	const ready: LibraryStatus = { status: 'ready' };
	expect(shouldRefreshLibrary({ status: 'scanning' }, ready)).toBe(true);
	expect(shouldRefreshLibrary(undefined, ready)).toBe(true);
	expect(shouldRefreshLibrary(ready, ready)).toBe(false);
	expect(shouldRefreshLibrary(ready, { status: 'scanning' })).toBe(false);
});

test('manages users with partial updates and separate session removal', async () => {
	const calls: [string, string, unknown][] = [];
	const api = accountApi(async (input, init) => {
		calls.push([
			String(input),
			init?.method ?? 'GET',
			init?.body ? JSON.parse(String(init.body)) : undefined
		]);
		return init?.method === 'DELETE' ? new Response(null, { status: 204 }) : Response.json([]);
	});
	const credentials = {
		username: 'listener',
		password: 'a test passphrase',
		role: 'member'
	} as const;
	await api.users();
	await api.createUser(credentials);
	await api.updateUser(7, { username: 'updated' });
	await api.updateUser(7, { enabled: false });
	await api.revokeSessions(7);
	await api.removeUser(7);
	const path = '/api/v1/admin/users';
	expect(calls).toEqual([
		[path, 'GET', undefined],
		[path, 'POST', credentials],
		[path + '/7', 'PATCH', { username: 'updated' }],
		[path + '/7', 'PATCH', { enabled: false }],
		[path + '/7/sessions', 'DELETE', undefined],
		[path + '/7', 'DELETE', undefined]
	]);
});

test('passes account conflicts through to the user form', async () => {
	const api = accountApi(async () =>
		Response.json({ code: 'conflict', message: 'Username already taken.' }, { status: 409 })
	);
	await expect(api.updateUser(8, { username: 'taken' })).rejects.toEqual(
		new AccountApiError(409, 'conflict', 'Username already taken.')
	);
});
