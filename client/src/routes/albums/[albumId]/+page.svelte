<script lang="ts">
	import Icon from '@iconify/svelte';

	import CoverArt from '#lib/components/ui/CoverArt.svelte';
	import IconButton from '#lib/components/ui/IconButton.svelte';

	import { playTrack } from '#lib/playback/playerState.svelte.js';
	import { formatArtists, formatDuration } from '#lib/utils/format.js';

	import type { PageData } from './$types';

	let { data }: { data: PageData } = $props();

	const album = $derived(data.success ? (data.album ?? null) : null);
	const message = $derived(
		data.success ? '' : (data.message ?? 'An error occurred while loading album...')
	);
	const tracks = $derived(album?.tracks ?? []);
	const aggregateLength = $derived(tracks.reduce((length, track) => track.duration + length, 0));
</script>

{#if !album}
	<div>
		<h1 class="mb-4 text-2xl font-bold">Album</h1>
		<p>{message}</p>
	</div>
{:else}
	<div>
		<div class="flex w-full items-center gap-4 px-8">
			<CoverArt
				pictureId={album.picture_id}
				alt="Album Cover"
				class="w-full max-w-56 grow rounded-md"
			/>
			<div class="flex flex-col gap-4">
				<h1 class="text-2xl font-bold">{album.title}</h1>
				<h4 class="text-xl font-semibold text-gray-700">
					{formatArtists(album.artists) || 'Unknown Artist'}
				</h4>

				<div class="flex gap-4">
					<span>{album.release_year ?? 'Unknown Year'}</span>
					<span>Progressive House</span>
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

			<div class="space-y-2 divide-y divide-gray-200">
				{#if tracks.length > 0}
					{#each tracks as track (track.id)}
						<div class="flex items-center justify-between rounded p-2">
							<div class="flex items-center gap-4">
								<IconButton onclick={() => playTrack(track)}>
									<Icon icon="lucide:play" class="size-5" />
								</IconButton>

								<div>
									<h3 class="font-semibold">{track.title}</h3>
									<p class="text-sm text-gray-600">{formatArtists(track.artists)}</p>
								</div>
							</div>
							<p class="text-sm text-gray-500">
								{formatDuration(track.duration)}
							</p>
						</div>
					{/each}
				{:else}
					<p>No tracks to display</p>
				{/if}
			</div>
		</div>
	</div>
{/if}
