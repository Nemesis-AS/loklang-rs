<script lang="ts">
	import { invalidateAll } from '$app/navigation';
	import { page } from '$app/state';

	import Icon from '@iconify/svelte';
	import { ApiError, createApi, type TrackRes } from '#lib';
	import IconButton from './ui/IconButton.svelte';
	import TrackContextMenu from './TrackContextMenu.svelte';
	import AddToPlaylistModal from './AddToPlaylistModal.svelte';
	import { playTracksWithContext } from '#lib/playback/playerState.svelte.js';
	import { formatArtists, formatDuration } from '#lib/utils/format.js';

	type TrackListItem = TrackRes & { position?: number };

	interface Props {
		tracks: TrackListItem[];
		showAlbum?: boolean;
		playlistId?: string;
	}

	let { tracks, showAlbum = true, playlistId }: Props = $props();
	const admin = $derived(page.data.session?.user.role === 'admin');

	let openMenuKey = $state<string | null>(null);
	let addToPlaylistOpen = $state(false);
	let selectedTrack = $state<TrackRes | null>(null);
	let removingPosition = $state<number | null>(null);
	let errorMessage = $state('');

	function openAddToPlaylist(track: TrackRes) {
		selectedTrack = track;
		addToPlaylistOpen = true;
	}

	async function removeFromPlaylist(track: TrackListItem) {
		if (!playlistId || track.position === undefined || removingPosition !== null) return;

		removingPosition = track.position;
		errorMessage = '';

		try {
			await createApi().removeTrackFromPlaylist(playlistId, track.id, track.position);
			await invalidateAll();
		} catch (error) {
			errorMessage =
				error instanceof ApiError
					? `Could not remove track: ${error.message}`
					: 'Could not remove track. Please try again.';
		} finally {
			removingPosition = null;
		}
	}
</script>

{#if errorMessage}
	<p role="alert" class="mb-2 text-sm text-red-600">{errorMessage}</p>
{/if}

<div role="list" class="space-y-2 divide-y divide-gray-200">
	{#each tracks as track, index (`${track.id}-${index}`)}
		{const rowKey = $derived(`${track.id}-${index}`)}
		<div
			role="listitem"
			class="flex items-center justify-between gap-4 rounded p-2"
			oncontextmenu={(event) => {
				event.preventDefault();
				openMenuKey = rowKey;
			}}
		>
			<div class="flex min-w-0 items-center gap-4">
				<IconButton
					onclick={() => playTracksWithContext(tracks, index)}
					aria-label={`Play ${track.title}`}
				>
					<Icon icon="lucide:play" class="size-5" />
				</IconButton>

				<div class="min-w-0">
					<h3 class="truncate font-semibold">{track.title}</h3>
					<p class="truncate text-sm text-gray-600">
						{formatArtists(track.artists)}{showAlbum && track.album ? ` - ${track.album}` : ''}
					</p>
				</div>
			</div>

			<div class="flex shrink-0 items-center gap-2">
				<p class="text-sm text-gray-500">{formatDuration(track.duration)}</p>
				<TrackContextMenu
					{track}
					bind:open={() => openMenuKey === rowKey, (open) => (openMenuKey = open ? rowKey : null)}
					onaddtoplaylist={admin ? () => openAddToPlaylist(track) : undefined}
					onremovefromplaylist={admin && playlistId && track.position !== undefined
						? () => removeFromPlaylist(track)
						: undefined}
				/>
			</div>
		</div>
	{/each}
</div>

{#if admin}
	<AddToPlaylistModal bind:open={addToPlaylistOpen} track={selectedTrack} />
{/if}
