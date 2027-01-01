<script lang="ts">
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
	let errorMessage = $state('');
	let addingPlaylistId = $state<string | null>(null);

	async function loadPlaylists() {
		loading = true;
		errorMessage = '';
		playlists = [];

		try {
			playlists = await createApi().getPlaylists();
		} catch (error) {
			errorMessage =
				error instanceof ApiError
					? `Could not load playlists: ${error.message}`
					: 'Could not load playlists. Please try again.';
		} finally {
			loading = false;
		}
	}

	async function addTrackToPlaylist(playlist: PlaylistRes) {
		if (!track || addingPlaylistId) return;

		addingPlaylistId = playlist.id;
		errorMessage = '';

		try {
			await createApi().addTrackToPlaylist(playlist.id, track.id);
			await invalidateAll();
			open = false;
		} catch (error) {
			errorMessage =
				error instanceof ApiError
					? `Could not add track: ${error.message}`
					: 'Could not add track. Please try again.';
		} finally {
			addingPlaylistId = null;
		}
	}

	$effect(() => {
		if (!open) {
			errorMessage = '';
			addingPlaylistId = null;
			return;
		}

		void loadPlaylists();
	});
</script>

<Modal bind:open>
	{#snippet header()}
		<h2 class="text-lg font-semibold text-gray-900">Add to playlist</h2>
	{/snippet}

	<div class="flex flex-col gap-4">
		{#if track}
			<p class="text-sm text-gray-600">
				Choose a playlist for
				<span class="font-medium text-gray-900">{track.title}</span>.
			</p>
		{/if}

		{#if loading}
			<p class="py-4 text-center text-sm text-gray-500">Loading playlists...</p>
		{:else if errorMessage && playlists.length === 0}
			<p role="alert" class="text-sm text-red-600">{errorMessage}</p>
		{:else if playlists.length === 0}
			<p class="py-4 text-center text-sm text-gray-500">
				No playlists yet. Create one from the sidebar first.
			</p>
		{:else}
			<div class="flex max-h-72 flex-col gap-1 overflow-y-auto">
				{#each playlists as playlist (playlist.id)}
					<button
						type="button"
						class="flex w-full items-center gap-3 rounded-md px-3 py-2 text-left transition-colors hover:bg-gray-100 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-gray-300 disabled:pointer-events-none disabled:opacity-50"
						disabled={addingPlaylistId !== null}
						onclick={() => addTrackToPlaylist(playlist)}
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
						{#if addingPlaylistId === playlist.id}
							<Icon icon="lucide:loader-circle" class="size-4 animate-spin text-gray-500" />
						{/if}
					</button>
				{/each}
			</div>
		{/if}

		{#if errorMessage && playlists.length > 0}
			<p role="alert" class="text-sm text-red-600">{errorMessage}</p>
		{/if}

		<div class="flex justify-end">
			<Button onclick={() => (open = false)} disabled={addingPlaylistId !== null}>Cancel</Button>
		</div>
	</div>
</Modal>
