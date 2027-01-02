const base = '/api/v1';

export type Role = 'admin' | 'member';

export interface ManagedUser {
	id: number;
	username: string;
	role: Role;
	enabled: boolean;
	isCurrent: boolean;
}

export type NewUser = Credentials & { role: Role };
export type UserChanges = Partial<NewUser & { enabled: boolean }>;

export interface Session {
	user: { username: string; role: Role };
	needsLibrarySetup: boolean;
}

export interface Credentials {
	username: string;
	password: string;
}

export interface LibraryDraft {
	root: string;
	rescanHours: number;
	retentionHours: number;
}

export interface LibraryConfig extends LibraryDraft {
	revision: number;
}

type Folder = { name: string; path: string };

export interface FolderListing {
	folders: Folder[];
	parent: string | null;
}

export interface RestartStatus {
	status: 'pending' | 'succeeded' | 'failed';
	message?: string;
}

export interface LibraryStatus {
	status: 'pending' | 'scanning' | 'ready' | 'failed';
	message?: string;
}

export function shouldRefreshLibrary(previous: LibraryStatus | undefined, next: LibraryStatus) {
	return next.status === 'ready' && previous?.status !== 'ready';
}

export class AccountApiError extends Error {
	constructor(
		readonly status: number,
		readonly code: string | undefined,
		message: string
	) {
		super(message);
	}
}

export function accountApi(fetchFn: typeof fetch = fetch) {
	async function request<T>(path: string, init?: RequestInit): Promise<T> {
		const response = await fetchFn(base + path, init);
		if (!response.ok) {
			const body = await response.json().catch(() => null);
			throw new AccountApiError(
				response.status,
				body?.code,
				body?.message ?? `Request failed (${response.status}).`
			);
		}
		return response.status === 204 ? (undefined as T) : await response.json();
	}

	function send<T>(
		path: string,
		method: 'POST' | 'PUT' | 'PATCH' | 'DELETE',
		body?: object
	): Promise<T> {
		return request<T>(
			path,
			body
				? { method, headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) }
				: { method }
		);
	}

	const users = '/admin/users';
	const config = '/admin/library-config';
	return {
		users: () => request<ManagedUser[]>(users),
		createUser: (input: NewUser) => send<ManagedUser>(users, 'POST', input),
		updateUser: (id: number, changes: UserChanges) =>
			send<ManagedUser>(users + '/' + id, 'PATCH', changes),
		removeUser: (id: number) => send<void>(users + '/' + id, 'DELETE'),
		revokeSessions: (id: number) => send<void>(users + '/' + id + '/sessions', 'DELETE'),
		session: () => request<Session>('/auth/session'),
		login: (credentials: Credentials) => send<Session>('/auth/login', 'POST', credentials),
		setup: (credentials: Credentials & { code: string }) =>
			send<Session>('/setup/admin', 'POST', credentials),
		logout: () => send<void>('/auth/logout', 'POST'),
		config: () => request<{ config: LibraryConfig | null }>(config),
		startLibrary: (draft: LibraryDraft) => send<unknown>(config, 'PUT', draft),
		folders: (path?: string) =>
			request<FolderListing>(
				config + '/folders' + (path ? '?' + new URLSearchParams({ path }) : '')
			),
		restart: (draft: LibraryConfig) => send<{ id: string }>(config + '/restart', 'POST', draft),
		restartStatus: (id: string, signal: AbortSignal) =>
			request<RestartStatus>(config + '/restart/' + encodeURIComponent(id), { signal }),
		libraryStatus: (signal?: AbortSignal) => request<LibraryStatus>('/library/status', { signal })
	};
}
