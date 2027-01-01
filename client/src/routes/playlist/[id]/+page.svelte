<script lang="ts">
	import TrackList from '#lib/components/TrackList.svelte';
	import CoverArt from '#lib/components/ui/CoverArt.svelte';
	import { formatDuration } from '#lib/utils/format.ts';
	import Icon from '@iconify/svelte';

	import type { PageData } from './$types';

	let { data }: { data: PageData } = $props();

	const playlist = $derived(data.success ? (data.playlist ?? null) : null);
	const message = $derived(
		data.success ? '' : (data.message ?? 'An error occurred while loading playlist...')
	);
	const tracks = $derived(playlist?.tracks ?? []);

	const aggregateLength = $derived(tracks.reduce((length, track) => track.duration + length, 0));
</script>

{#if !playlist}
	<div>
		<h1 class="mb-4 text-2xl font-bold">Playlist</h1>
		<p>{message}</p>
	</div>
{:else}
	<div>
		<div class="flex w-full items-center gap-4 px-8">
			<CoverArt pictureId={null} alt="Playlist Cover" class="w-full max-w-56 grow rounded-md" />
			<div class="flex flex-col gap-4">
				<h1 class="text-2xl font-bold">{playlist.title}</h1>

				<div class="flex gap-4">
					<span>{tracks.length} {tracks.length === 1 ? 'Song' : 'Songs'}</span>
					<span>{formatDuration(aggregateLength)}</span>
				</div>

				<div class="flex items-center gap-4">
					<button
						type="button"
						class="aspect-square rounded-full px-4 py-2 text-2xl text-gray-800 transition-colors duration-300 hover:bg-gray-200 hover:text-gray-900"
					>
						<Icon icon="lucide:play" />
					</button>
					<button
						type="button"
						class="flex items-center gap-2 rounded-md px-4 py-2 text-base text-gray-800 transition-colors duration-300 hover:bg-gray-200 hover:text-gray-900"
					>
						<Icon icon="lucide:shuffle" class="text-lg" /> Shuffle Play
					</button>

					<button
						type="button"
						class="flex items-center gap-2 rounded-md px-4 py-2 text-base text-gray-800 transition-colors duration-300 hover:bg-gray-200 hover:text-gray-900"
					>
						<Icon icon="lucide:list-plus" class="text-lg" /> Add to (Queue)
					</button>

					<button
						type="button"
						class="flex items-center gap-2 rounded-md px-4 py-2 text-base text-gray-800 transition-colors duration-300 hover:bg-gray-200 hover:text-gray-900"
					>
						<Icon icon="lucide:pencil-line" class="text-lg" /> Edit
					</button>
				</div>
			</div>
		</div>

		<div class="px-6 pt-4">
			<h2 class="px-2 py-2 text-xl font-semibold">Tracks</h2>

			{#if tracks.length > 0}
				<TrackList {tracks} playlistId={playlist.id} />
			{:else}
				<p>No tracks to display</p>
			{/if}
		</div>
	</div>
{/if}
