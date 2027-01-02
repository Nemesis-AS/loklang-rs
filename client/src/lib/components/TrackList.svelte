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
	let busy = $state(false);
	let drag = $state<{ source: TrackListItem; target: number | null } | null>(null);
	const editable = $derived(admin && !!playlistId);
	let errorMessage = $state('');

	function openAddToPlaylist(track: TrackRes) {
		selectedTrack = track;
		addToPlaylistOpen = true;
	}

	async function editPlaylist(source: TrackListItem, target: TrackListItem | null) {
		if (!admin || !playlistId || busy || source.position === undefined) return;
		if (target && (target.position === undefined || target.position === source.position)) return;
		busy = true;
		errorMessage = '';
		openMenuKey = null;
		try {
			const api = createApi();
			if (target && target.position !== undefined) {
				await api.movePlaylistTrack(
					playlistId,
					{ id: source.id, position: source.position },
					{ id: target.id, position: target.position }
				);
			} else {
				await api.removeTrackFromPlaylist(playlistId, source.id, source.position);
			}
			await invalidateAll();
		} catch (error) {
			if (error instanceof ApiError && error.status === 409) {
				await invalidateAll();
				errorMessage = 'The playlist changed. Check the new order and try again.';
			} else {
				errorMessage = `Could not ${target ? 'move' : 'remove'} track. Please try again.`;
			}
		} finally {
			busy = false;
		}
	}

	function startDrag(event: DragEvent, track: TrackListItem) {
		if (!event.dataTransfer || busy) return;
		event.dataTransfer.effectAllowed = 'move';
		event.dataTransfer.setData('text/plain', track.id);
		drag = { source: track, target: null };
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
			class={[
				'flex items-center justify-between gap-4 rounded p-2',
				drag && {
					'opacity-50': drag.source.position === track.position,
					'bg-gray-200': drag.target === track.position && drag.source.position !== track.position
				}
			]}
			ondragover={(event) => {
				if (drag && track.position !== undefined) {
					event.preventDefault();
					drag.target = track.position;
				}
			}}
			ondrop={(event) => {
				if (!drag) return;
				event.preventDefault();
				const { source } = drag;
				drag = null;
				void editPlaylist(source, track);
			}}
			oncontextmenu={(event) => {
				event.preventDefault();
				openMenuKey = rowKey;
			}}
		>
			<div class="flex min-w-0 items-center gap-4">
				{#if editable && tracks.length > 1 && track.position !== undefined}
					<span
						role="img"
						aria-label="Drag to reorder"
						draggable={!busy}
						class="flex h-10 w-6 shrink-0 cursor-grab items-center justify-center text-gray-500 active:cursor-grabbing"
						title="Drag to reorder"
						ondragstart={(event) => startDrag(event, track)}
						ondragend={() => (drag = null)}
					>
						<svg aria-hidden="true" viewBox="0 0 20 20" class="size-5" fill="currentColor">
							<circle cx="7" cy="4" r="1.5" /><circle cx="13" cy="4" r="1.5" /><circle
								cx="7"
								cy="10"
								r="1.5"
							/><circle cx="13" cy="10" r="1.5" /><circle cx="7" cy="16" r="1.5" /><circle
								cx="13"
								cy="16"
								r="1.5"
							/>
						</svg>
					</span>
				{/if}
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
					{busy}
					first={index === 0}
					last={index === tracks.length - 1}
					onmove={editable && track.position !== undefined
						? (offset) => {
								const target = tracks[index + offset];
								if (target) void editPlaylist(track, target);
							}
						: undefined}
					onremovefromplaylist={editable && track.position !== undefined
						? () => editPlaylist(track, null)
						: undefined}
				/>
			</div>
		</div>
	{/each}
</div>

{#if admin}
	<AddToPlaylistModal bind:open={addToPlaylistOpen} track={selectedTrack} />
{/if}
