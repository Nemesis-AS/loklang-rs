<script lang="ts">
	import Icon from '@iconify/svelte';

	import CoverArt from '#lib/components/ui/CoverArt.svelte';
	import IconButton from '#lib/components/ui/IconButton.svelte';

	import { formatArtists, formatDuration } from '#lib/utils/format.js';

	import { layoutState } from '#lib/playback/layoutState.svelte.js';
	import { playerState } from '#lib/playback/playerState.svelte.js';

	const currentTrack = $derived(playerState.currentTrack);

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
				<p class="text-gray-600">{formatArtists(currentTrack.artists)}</p>
				<p class="text-gray-500">{currentTrack.album}</p>
				<p class="text-gray-500">
					{formatDuration(currentTrack.duration)}
				</p>
			</div>
		{/if}
	</div>
{/if}
