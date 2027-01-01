<script lang="ts">
	import Icon from '@iconify/svelte';

	import CoverArt from '#lib/components/ui/CoverArt.svelte';
	import IconButton from '#lib/components/ui/IconButton.svelte';
	import Slider from '#lib/components/ui/Slider.svelte';

	import { formatArtists, formatDuration } from '#lib/utils/format.js';

	import { layoutState } from '#lib/playback/layoutState.svelte.js';
	import {
		handlePrevious,
		handleNext,
		toggleShuffle,
		cyclePlayMode,
		setVolume,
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

	const canPlay = $derived(
		!!currentTrack || playerState.queue.length > 0 || playerState.tracks.length > 0
	);
</script>

<div class="flex h-20 items-center border-t bg-gray-100 px-4">
	<div class="flex flex-1 items-center">
		<button
			type="button"
			class="flex cursor-pointer items-center rounded p-2 hover:bg-gray-200"
			onclick={() => (layoutState.activePanel = 'trackInfo')}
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
		<div class="flex items-center gap-2">
			<IconButton
				aria-label="Shuffle"
				aria-pressed={!!playerState.shuffleOrder}
				class="aria-pressed:bg-gray-300"
				onclick={toggleShuffle}
			>
				<Icon icon="lucide:shuffle" class="size-5" />
			</IconButton>
			<IconButton
				aria-label="Previous"
				disabled={playerState.currentTrackIdx < 0}
				onclick={handlePrevious}
			>
				<Icon icon="lucide:skip-back" class="size-5" />
			</IconButton>

			<IconButton
				aria-label={playerState.paused ? 'Play' : 'Pause'}
				disabled={!canPlay}
				onclick={togglePause}
			>
				{#if playerState.paused || isTrackEmpty}
					<Icon icon="lucide:play" class="size-5" />
				{:else}
					<Icon icon="lucide:pause" class="size-5" />
				{/if}
			</IconButton>

			<IconButton aria-label="Next" disabled={!canPlay} onclick={handleNext}>
				<Icon icon="lucide:skip-forward" class="size-5" />
			</IconButton>
			<IconButton
				aria-label={playerState.playMode.replace('-', ' ')}
				title={playerState.playMode.replace('-', ' ')}
				aria-pressed={playerState.playMode !== 'repeat-off'}
				class="aria-pressed:bg-gray-300"
				onclick={cyclePlayMode}
			>
				<Icon
					icon={playerState.playMode === 'repeat-one' ? 'lucide:repeat-1' : 'lucide:repeat'}
					class="size-5"
				/>
			</IconButton>
		</div>

		<div class="flex w-full items-center gap-2">
			<span class="tabular-nums">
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
							setCurrTime((value / 100) * currentDuration);
						}
					}
				}
				class="w-full max-w-screen-sm"
				max={100}
				step={1}
			/>
			<span class="tabular-nums">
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
			<Slider bind:value={() => playerState.volume, setVolume} class="w-24" />
		</div>
		<IconButton
			aria-label="Up Next"
			aria-expanded={layoutState.activePanel === 'queue'}
			class="aria-expanded:bg-gray-300"
			onclick={() =>
				(layoutState.activePanel = layoutState.activePanel === 'queue' ? null : 'queue')}
		>
			<Icon icon="lucide:list-music" class="size-5" />
		</IconButton>
		<IconButton aria-label="Lyrics" onclick={() => (layoutState.activePanel = 'lyrics')}>
			<Icon icon="lucide:mic-vocal" class="size-5" />
		</IconButton>
		<IconButton>
			<Icon icon="lucide:maximize" class="size-5" />
		</IconButton>
	</div>
</div>
