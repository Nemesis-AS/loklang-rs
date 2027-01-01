<script lang="ts">
	import { tick } from 'svelte';
	import { invalidateAll } from '$app/navigation';

	import Icon from '@iconify/svelte';
	import { ApiError, createApi, type PlaylistRes, type TrackRes } from '#lib';
	import Button from './ui/Button.svelte';
	import Modal from './ui/Modal.svelte';

	interface Props {
		open?: boolean;
		track: TrackRes | null;
	}

	let { open = $bindable(false), track }: Props = $props();

	let playlists = $state<PlaylistRes[]>([]);
	let loading = $state(false);
	let loadError = $state('');
	let errorMessage = $state('');
	let saving = $state<string | null>(null);
	let title = $state<string | null>(null);
	let titleInput = $state<HTMLInputElement>();
	let session = 0;

	async function loadPlaylists(request: number) {
		loading = true;
		loadError = '';
		playlists = [];

		try {
			const result = await createApi().getPlaylists();
			if (request === session) playlists = result;
		} catch (error) {
			if (request !== session) return;
			loadError =
				error instanceof ApiError
					? `Could not load playlists: ${error.message}`
					: 'Could not load playlists. Please try again.';
		} finally {
			if (request === session) loading = false;
		}
	}

	async function newPlaylist() {
		title = '';
		errorMessage = '';
		await tick();
		titleInput?.focus();
	}

	async function addTrack(playlistId?: string) {
		const name = title?.trim() ?? '';
		if (!track || saving || (!playlistId && !name)) return;

		const request = session;
		const trackId = track.id;
		const api = createApi();
		saving = playlistId ?? 'new';
		errorMessage = '';

		let id = playlistId;
		let added = false;
		try {
			id ??= (await api.createPlaylist(name)).id;
			await api.addTrackToPlaylist(id, trackId);
			added = true;
			if (request === session) open = false;
		} catch (error) {
			if (request !== session) return;
			if (!playlistId && id) {
				title = null;
				loadError = '';
				playlists = [{ id, title: name, track_count: 0 }, ...playlists];
				errorMessage = `Created “${name}”, but could not add the track. Select it to try again.`;
			} else {
				const action = id ? 'add track' : 'create playlist';
				errorMessage =
					error instanceof ApiError
						? `Could not ${action}: ${error.message}`
						: `Could not ${action}. Please try again.`;
			}
		} finally {
			if (request === session) saving = null;
			if (added || (!playlistId && id)) await invalidateAll();
		}
	}
	$effect(() => {
		session++;
		title = null;
		errorMessage = '';
		saving = null;
		if (open) void loadPlaylists(session);
	});
</script>

<Modal bind:open>
	{#snippet header()}
		<h2 class="text-lg font-semibold text-gray-900">Add to playlist</h2>
	{/snippet}

	<div class="flex flex-col gap-4">
		{#if track}
			<p class="truncate text-sm font-medium text-gray-900" title={track.title}>{track.title}</p>
		{/if}

		{#if title !== null}
			<form
				class="flex flex-col gap-4"
				onsubmit={(event) => {
					event.preventDefault();
					void addTrack();
				}}
			>
				<div class="flex flex-col gap-2">
					<label for="new-playlist-title" class="text-sm font-medium text-gray-700">
						Playlist title
					</label>
					<input
						bind:this={titleInput}
						bind:value={title}
						id="new-playlist-title"
						name="title"
						required
						maxlength="100"
						autocomplete="off"
						placeholder="My playlist"
						disabled={!!saving}
						oninput={() => (errorMessage = '')}
						class="w-full rounded-md border border-gray-300 bg-white px-3 py-2 text-sm text-gray-900 placeholder:text-gray-400 focus:border-gray-400 focus:outline-none focus:ring-2 focus:ring-gray-200"
					/>
				</div>
				<div class="flex justify-end gap-2">
					<Button
						onclick={() => {
							title = null;
							errorMessage = '';
						}}
						disabled={!!saving}
					>
						Back
					</Button>
					<Button type="submit" variant="primary" disabled={!title.trim() || !!saving || !track}>
						{saving ? 'Creating...' : 'Create and add'}
					</Button>
				</div>
			</form>
		{:else}
			<Button variant="secondary" onclick={newPlaylist} disabled={!!saving || loading}>
				<Icon icon="lucide:plus" class="size-5" />
				New playlist
			</Button>
			{#if loading}
				<p class="py-4 text-center text-sm text-gray-500">Loading playlists...</p>
			{:else if loadError}
				<p role="alert" class="text-sm text-red-600">{loadError}</p>
			{:else if playlists.length === 0}
				<p class="py-4 text-center text-sm text-gray-500">No playlists yet.</p>
			{:else}
				<div class="flex max-h-72 flex-col gap-1 overflow-y-auto">
					{#each playlists as playlist (playlist.id)}
						<button
							type="button"
							class="flex w-full items-center gap-3 rounded-md px-3 py-2 text-left transition-colors hover:bg-gray-100 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-gray-300 disabled:pointer-events-none disabled:opacity-50"
							disabled={!!saving}
							onclick={() => addTrack(playlist.id)}
						>
							<Icon icon="lucide:list-music" class="size-5 shrink-0 text-gray-600" />
							<span class="min-w-0 flex-1">
								<span class="block truncate text-sm font-medium text-gray-900">
									{playlist.title}
								</span>
								<span class="block text-xs text-gray-500">
									{playlist.track_count}
									{playlist.track_count === 1 ? 'track' : 'tracks'}
								</span>
							</span>
							{#if saving === playlist.id}
								<Icon icon="lucide:loader-circle" class="size-4 animate-spin text-gray-500" />
							{/if}
						</button>
					{/each}
				</div>
			{/if}
			<div class="flex justify-end">
				<Button onclick={() => (open = false)} disabled={!!saving}>Cancel</Button>
			</div>
		{/if}
		{#if errorMessage}
			<p role="alert" class="text-sm text-red-600">{errorMessage}</p>
		{/if}
	</div>
</Modal>
