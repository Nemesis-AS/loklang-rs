<script lang="ts">
	import { untrack } from 'svelte';
	import { invalidate } from '$app/navigation';
	import { resolve } from '$app/paths';
	import {
		AccountApiError,
		accountApi,
		shouldRefreshLibrary,
		type LibraryStatus
	} from '#lib/api/account.js';
	import LibraryStatusNotice from '#lib/components/layout/LibraryStatusNotice.svelte';
	import LyricsPanel from '#lib/components/layout/LyricsPanel.svelte';
	import Player from '#lib/components/layout/Player.svelte';
	import Sidebar from '#lib/components/layout/Sidebar.svelte';
	import SignOut from '#lib/components/layout/SignOut.svelte';
	import TrackInfoPanel from '#lib/components/layout/TrackInfoPanel.svelte';
	import UpNextPanel from '#lib/components/layout/UpNextPanel.svelte';

	let { children, data } = $props();
	const admin = $derived(data.session?.user.role === 'admin');
	let status = $state<LibraryStatus | undefined>(untrack(() => data.initialStatus));
	const api = accountApi();

	$effect(() => {
		const controller = new AbortController();
		let timer: ReturnType<typeof setTimeout>;
		async function refreshStatus() {
			try {
				const next = await api.libraryStatus(controller.signal);
				if (controller.signal.aborted) return;
				if (shouldRefreshLibrary(status, next)) {
					void invalidate('loklang:library');
				}
				status = next;
			} catch (failure) {
				if (controller.signal.aborted) return;
				if (failure instanceof AccountApiError && failure.status === 401) {
					window.location.assign(resolve('/login'));
					return;
				}
			}
			timer = setTimeout(refreshStatus, 2500);
		}
		void refreshStatus();
		return () => {
			controller.abort();
			clearTimeout(timer);
		};
	});
</script>

<div class="flex h-screen flex-col">
	<div class="flex items-center justify-between border-b border-gray-200 px-4 py-2 md:hidden">
		<a href={resolve('/(library)')} class="font-Doto font-bold uppercase">Loklang</a>
		<div class="flex items-center gap-2">
			{#if admin}
				<a href={resolve('/admin/settings')} class="rounded px-3 py-2 hover:bg-gray-100">
					Settings
				</a>
			{/if}
			<SignOut />
		</div>
	</div>
	<div class="flex min-h-0 flex-1 overflow-hidden">
		<Sidebar playlists={data.playlists} {admin} />
		<main class="min-w-0 flex-1 overflow-y-auto p-6">
			<LibraryStatusNotice {status} />
			{@render children()}
		</main>
		<TrackInfoPanel />
		<LyricsPanel />
		<UpNextPanel />
	</div>
	<Player />
</div>
