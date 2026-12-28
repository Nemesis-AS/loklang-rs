<script lang="ts">
	import Icon from '@iconify/svelte';

	import IconButton from '#lib/components/ui/IconButton.svelte';
	import { formatArtists, formatDuration } from '#lib/utils/format.js';
	import { playTrack } from '#lib/playback/playerState.svelte.js';

	import type { PageData } from './$types';

	let { data }: { data: PageData } = $props();

	const tracks = $derived(data.success ? (data.tracks ?? []) : []);
	const message = $derived(
		data.success ? '' : (data.message ?? 'An error occurred while loading tracks...')
	);
</script>

<div>
	<h1 class="mb-4 text-2xl font-bold">Tracks</h1>
	<div class="space-y-2 divide-y divide-gray-200">
		{#if !data.success}
			<p>{message}</p>
		{:else if tracks.length > 0}
			{#each tracks as track (track.id)}
				<div class="flex items-center justify-between rounded p-2">
					<div class="flex items-center gap-4">
						<IconButton onclick={() => playTrack(track)}>
							<Icon icon="lucide:play" class="size-5" />
						</IconButton>

						<div>
							<h3 class="font-semibold">{track.title}</h3>
							<p class="text-sm text-gray-600">
								{formatArtists(track.artists)} - {track.album}
							</p>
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
