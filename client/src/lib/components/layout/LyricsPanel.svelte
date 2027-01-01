<script lang="ts">
	import Icon from '@iconify/svelte';

	import IconButton from '#lib/components/ui/IconButton.svelte';

	import { formatArtists } from '#lib/utils/format.js';
	import { layoutState } from '#lib/playback/layoutState.svelte.js';
	import { playerState, setCurrTime } from '#lib/playback/playerState.svelte.js';

	const demoTrack = {
		title: 'Track 1',
		artist: 'Artist 1'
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

	const currentTrack = $derived.by(() => {
		const track = playerState.currentTrack;

		if (!track) return demoTrack;

		return {
			title: track.title,
			artist: formatArtists(track.artists)
		};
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

	let lineRefs = $state<(HTMLButtonElement | null)[]>([]);

	function closeLyricsPanel() {
		layoutState.activePanel = null;
	}

	function handleLineClick(time: number) {
		setCurrTime(time);
	}

	$effect(() => {
		const activeLine = lineRefs[activeLineIndex];

		if (!activeLine) return;

		activeLine.scrollIntoView({ behavior: 'smooth', block: 'center' });
	});
</script>

{#if layoutState.activePanel === 'lyrics'}
	<div class="relative flex h-full w-80 flex-col border-l border-gray-200 bg-gray-100/95 shadow-lg">
		<div class="flex items-center justify-between border-b border-gray-200 px-4 py-3">
			<div>
				<h2 class="text-lg font-semibold text-gray-900">Lyrics</h2>
			</div>

			<IconButton onclick={closeLyricsPanel}>
				<Icon icon="lucide:x" class="size-5" />
			</IconButton>
		</div>

		<div class="min-h-0 flex-1 overflow-hidden px-3 pb-3 pt-4">
			<div class="mb-4 rounded-2xl border border-gray-200 bg-white/90 p-4 shadow-sm">
				<h3 class="text-base font-semibold text-gray-900">{currentTrack.title}</h3>
				<p class="mt-1 text-sm text-gray-600">by {currentTrack.artist}</p>
			</div>

			<div
				class="h-full max-h-[calc(100vh-11rem)] overflow-y-auto rounded-2xl border border-gray-200 bg-white/70 p-2"
			>
				<ul class="space-y-1 p-1">
					{#each lyricsLines as line, index (line.time)}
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
