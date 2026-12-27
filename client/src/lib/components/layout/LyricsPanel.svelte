<script>
	import Icon from '@iconify/svelte';

	import IconButton from '../ui/IconButton.svelte';

	import { formatArtists } from '$lib/utils';
	import { layoutData } from '$lib/stores/LayoutData.svelte';
	import { playerState, setCurrTime } from '$lib/stores/playerState.svelte';

	const demoTrack = {
		title: 'Track 1',
		artist: 'Artist 1',
		album: 'Album 1',
		duration: 180,
		image: '/404.png'
	};

	const lyricsLines = [
		{ time: 0, text: 'When the room goes quiet and the lights come low' },
		{ time: 12, text: 'We start with a whisper, then we let it grow' },
		{ time: 24, text: 'Every word is measured, every breath on beat' },
		{ time: 36, text: 'Falling into motion with the drumline heat' },
		{ time: 49, text: 'Hold the line, keep the cadence steady' },
		{ time: 63, text: 'Tip of the tongue, heart is almost ready' },
		{ time: 77, text: 'Now the chorus opens like a painted sky' },
		{ time: 92, text: 'And the whole room answers when the voices rise' },
		{ time: 108, text: 'Fade it into silence, let the echo stay' }
	];

	const currentTrack = $derived(playerState.currentTrack ?? demoTrack);
	const currentArtist = $derived.by(() => {
		if ('artist' in currentTrack) return currentTrack.artist;
		if ('artists' in currentTrack && currentTrack.artists) return formatArtists(currentTrack.artists);

		return 'Unknown artist';
	});
	const currentTime = $derived(playerState.currTime);
	const activeLineIndex = $derived.by(() => {
		let activeIndex = 0;

		for (let index = 0; index < lyricsLines.length; index += 1) {
			if (currentTime >= lyricsLines[index].time) {
				activeIndex = index;
			} else {
				break;
			}
		}

		return activeIndex;
	});

	/** @type {(HTMLButtonElement | null)[]} */
	let lineRefs = [];

	function closeLyricsPanel() {
		layoutData.lyricsPanel = false;
	}

	/**
	 * @param {number} time
	 */
	function handleLineClick(time) {
		setCurrTime(time);
	}

	$effect(() => {
		const activeLine = lineRefs[activeLineIndex];

		if (!activeLine) return;

		activeLine.scrollIntoView({ behavior: 'smooth', block: 'center' });
	});
</script>

{#if layoutData.lyricsPanel}
	<div class="relative flex h-full w-80 flex-col border-l border-gray-200 bg-gray-100/95 shadow-lg">
		<div class="flex items-center justify-between border-b border-gray-200 px-4 py-3">
			<div>
				<h2 class="text-lg font-semibold text-gray-900">Lyrics</h2>
				<p class="text-xs uppercase tracking-[0.2em] text-gray-500">Synced with playback</p>
			</div>

			<IconButton onclick={closeLyricsPanel}>
				<Icon icon="lucide:x" class="size-5" />
			</IconButton>
		</div>

		<div class="flex-1 min-h-0 overflow-hidden px-3 pb-3 pt-4">
			<div class="mb-4 rounded-2xl border border-gray-200 bg-white/90 p-4 shadow-sm">
				<h3 class="text-base font-semibold text-gray-900">{currentTrack.title}</h3>
				<p class="mt-1 text-sm text-gray-600">by {currentArtist}</p>
				<p class="mt-3 text-xs uppercase tracking-[0.16em] text-gray-500">
					Tap a line to jump playback
				</p>
			</div>

			<div class="h-full max-h-[calc(100vh-11rem)] overflow-y-auto rounded-2xl border border-gray-200 bg-white/70 p-2">
				<ul class="space-y-1 p-1">
					{#each lyricsLines as line, index}
						<li>
							<button
								bind:this={lineRefs[index]}
								type="button"
								onclick={() => handleLineClick(line.time)}
								aria-current={activeLineIndex === index ? 'true' : 'false'}
								class={`w-full rounded-xl px-4 py-3 text-left transition-colors duration-150 hover:bg-gray-200/80 ${
									activeLineIndex === index
										? 'bg-gray-200/90 text-gray-950 shadow-sm'
										: 'text-gray-700'
								}`}
							>
								<span
									class={`block leading-6 ${
										activeLineIndex === index ? 'text-lg font-semibold' : 'text-sm font-medium'
									}`}
								>
									{line.text}
								</span>
							</button>
						</li>
					{/each}
				</ul>
			</div>
		</div>
	</div>
{/if}
