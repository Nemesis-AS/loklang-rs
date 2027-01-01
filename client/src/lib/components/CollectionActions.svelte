<script lang="ts">
	import Icon from '@iconify/svelte';
	import type { TrackRes } from '#lib';
	import {
		playTracksWithContext,
		addToUpNext,
		addToEndOfUpNext
	} from '#lib/playback/playerState.svelte.js';
	let { tracks }: { tracks: readonly TrackRes[] } = $props();
</script>

<button
	type="button"
	aria-label="Play collection"
	disabled={!tracks.length}
	onclick={() => playTracksWithContext(tracks, 0)}
	class="rounded-full px-4 py-2 text-2xl hover:bg-gray-200"
>
	<Icon icon="lucide:play" />
</button>
<button
	type="button"
	disabled={!tracks.length}
	onclick={() => playTracksWithContext(tracks, 0, { shufflePlay: true })}
	class="flex items-center gap-2 rounded-md px-3 py-2 hover:bg-gray-200"
>
	<Icon icon="lucide:shuffle" /> Shuffle Play
</button>
<button
	type="button"
	disabled={!tracks.length}
	onclick={() => addToUpNext(tracks)}
	class="flex items-center gap-2 rounded-md px-3 py-2 hover:bg-gray-200"
>
	<Icon icon="lucide:list-start" /> Add to Up Next
</button>
<button
	type="button"
	disabled={!tracks.length}
	onclick={() => addToEndOfUpNext(tracks)}
	class="flex items-center gap-2 rounded-md px-3 py-2 hover:bg-gray-200"
>
	<Icon icon="lucide:list-end" /> Add to End of Up Next
</button>
