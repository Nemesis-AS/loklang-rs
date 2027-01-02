<script lang="ts">
	import { resolve } from '$app/paths';
	import Icon from '@iconify/svelte';

	import CoverArt from '#lib/components/ui/CoverArt.svelte';
	import IconButton from '#lib/components/ui/IconButton.svelte';

	import { layoutState } from '#lib/playback/layoutState.svelte.js';
	import { playerState } from '#lib/playback/playerState.svelte.js';

	const currentTrack = $derived(playerState.currentTrack);
	const artistLinks = $derived(
		currentTrack
			? currentTrack.artists.map((name, index) => ({
					id: currentTrack.artist_ids[index] ?? null,
					name
				}))
			: []
	);

	function hidePanel() {
		layoutState.activePanel = null;
	}
</script>

{#if layoutState.activePanel === 'trackInfo'}
	<div class="relative w-80 bg-gray-100 p-4">
		<div class="flex justify-end px-2 py-2">
			<IconButton onclick={hidePanel}>
				<Icon icon="lucide:x" class="size-5" />
			</IconButton>
		</div>

		{#if !currentTrack}
			<p class="text-center text-gray-500">No track selected</p>
		{:else}
			<div class="text-center">
				<CoverArt
					pictureId={currentTrack.picture_id}
					alt={currentTrack.title}
					class="mx-auto mb-4 w-full rounded"
				/>
				<h2 class="text-xl font-semibold">{currentTrack.title}</h2>
				<p class="text-gray-600">
					{#each artistLinks as artist, index (index)}{index > 0 ? ', ' : ''}{#if artist.id}<a
								href={resolve('/(library)/artists/[artistId]', { artistId: artist.id })}
								class="hover:text-gray-900 hover:underline"
							>
								{artist.name}
							</a>{:else}{artist.name}{/if}{/each}
				</p>
				<p class="text-gray-500">
					{#if currentTrack.album_id && currentTrack.album}
						<a
							href={resolve('/(library)/albums/[albumId]', {
								albumId: currentTrack.album_id
							})}
							class="hover:text-gray-700 hover:underline"
						>
							{currentTrack.album}
						</a>
					{:else if currentTrack.album}
						{currentTrack.album}
					{/if}
				</p>
			</div>
		{/if}
	</div>
{/if}
