<script lang="ts">
	import Icon from '@iconify/svelte';

	import CoverArt from '#lib/components/ui/CoverArt.svelte';
	import IconButton from '#lib/components/ui/IconButton.svelte';
	import Slider from '#lib/components/ui/Slider.svelte';

	import { formatArtists, formatDuration } from '#lib/utils/format.js';

	import { layoutState } from '#lib/playback/layoutState.svelte.js';
	import {
		applyVolume,
		initializeAudioPlayer,
		playerState,
		setCurrTime,
		toggleMute,
		togglePause
	} from '#lib/playback/playerState.svelte.js';

	const currentTrack = $derived(playerState.currentTrack);
	const isTrackEmpty = $derived(currentTrack === null);
	const currentDuration = $derived(currentTrack?.duration ?? 0);

	$effect(() => {
		initializeAudioPlayer();
	});

	$effect(() => {
		applyVolume(playerState.volume, playerState.muted);
	});

	function openTrackInfoPanel() {
		if (layoutState.lyricsPanel) layoutState.lyricsPanel = false;

		layoutState.trackInfoPanel = true;
	}

	function openLyricsPanel() {
		if (layoutState.trackInfoPanel) layoutState.trackInfoPanel = false;

		layoutState.lyricsPanel = true;
	}
</script>

<div class="flex h-20 items-center border-t bg-gray-100 px-4">
	<div class="flex flex-1 items-center">
		<button
			type="button"
			class="flex cursor-pointer items-center rounded p-2 hover:bg-gray-200"
			onclick={openTrackInfoPanel}
		>
			<CoverArt
				pictureId={currentTrack?.picture_id}
				alt={isTrackEmpty ? 'No Track Selected' : (currentTrack?.title ?? 'No Track Selected')}
				width={50}
				height={50}
				class="mr-4 rounded"
			/>
			<div>
				<h3 class="font-semibold">
					{isTrackEmpty ? 'No Track Selected' : currentTrack?.title}
				</h3>
				<p class="text-sm text-gray-600">
					{isTrackEmpty ? 'No Track Selected' : formatArtists(currentTrack?.artists)}
				</p>
			</div>
		</button>
	</div>
	<div class="flex flex-1 flex-col items-center">
		<div class="flex items-center space-x-4">
			<IconButton>
				<Icon icon="lucide:skip-back" class="size-5" />
			</IconButton>

			<IconButton onclick={togglePause}>
				{#if playerState.paused || isTrackEmpty}
					<Icon icon="lucide:play" class="size-5" />
				{:else}
					<Icon icon="lucide:pause" class="size-5" />
				{/if}
			</IconButton>

			<IconButton>
				<Icon icon="lucide:skip-forward" class="size-5" />
			</IconButton>
		</div>

		<div class="flex w-full items-center gap-2">
			<span>
				{isTrackEmpty ? '0:00' : formatDuration(playerState.currTime)}
			</span>
			<Slider
				bind:value={
					() => {
						if (currentDuration > 0) {
							return Math.round((playerState.currTime / currentDuration) * 100);
						}
						return 0;
					},
					(value) => {
						if (currentDuration > 0) {
							playerState.currTime = (value / 100) * currentDuration;
						}
					}
				}
				class="w-full max-w-screen-sm"
				max={100}
				step={1}
				oninput={() => setCurrTime(playerState.currTime)}
			/>
			<span>
				{isTrackEmpty ? '0:00' : formatDuration(currentDuration)}
			</span>
		</div>
	</div>
	<div class="flex flex-1 items-center justify-end space-x-4">
		<div class="flex items-center space-x-2">
			<IconButton onclick={toggleMute}>
				{#if playerState.muted}
					<Icon icon="lucide:volume-off" class="size-5" />
				{:else if playerState.volume === 0}
					<Icon icon="lucide:volume-x" class="size-5" />
				{:else if playerState.volume < 50}
					<Icon icon="lucide:volume-1" class="size-5" />
				{:else}
					<Icon icon="lucide:volume-2" class="size-5" />
				{/if}
			</IconButton>
			<Slider bind:value={playerState.volume} class="w-24" />
		</div>
		<IconButton onclick={openLyricsPanel}>
			<Icon icon="lucide:mic-vocal" class="size-5" />
		</IconButton>
		<IconButton>
			<Icon icon="lucide:maximize" class="size-5" />
		</IconButton>
	</div>
</div>
