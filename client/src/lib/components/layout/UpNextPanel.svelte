<script lang="ts">
	import Icon from '@iconify/svelte';
	import IconButton from '#lib/components/ui/IconButton.svelte';
	import { layoutState } from '#lib/playback/layoutState.svelte.js';
	import { moveQueueItem, playerState, removeFromQueue } from '#lib/playback/playerState.svelte.js';
	import { formatArtists, formatDuration } from '#lib/utils/format.js';

	const tabs = ['Up Next', 'Playlist'] as const;
	let activeTab = $state<(typeof tabs)[number]>('Up Next');
	const tracks = $derived(playerState.tracks);
	const order = $derived(playerState.shuffleOrder ?? tracks.map((_, i) => i));
	const currentTrack = $derived(playerState.currentTrack);
	const queue = $derived(playerState.queue);
	let draggedId = $state<string | null>(null);
	let targetId = $state<string | null>(null);

	function navigateTabs(event: KeyboardEvent) {
		if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
		event.preventDefault();
		const index =
			event.key === 'Home' ? 0 : event.key === 'End' ? 1 : activeTab === tabs[0] ? 1 : 0;
		activeTab = tabs[index];
		document.getElementById(`playback-tab-${index}`)?.focus();
	}

	function startDrag(event: DragEvent, id: string) {
		if (!event.dataTransfer) return;
		event.dataTransfer.effectAllowed = 'move';
		event.dataTransfer.setData('text/plain', id);
		draggedId = id;
	}

	function dragOver(event: DragEvent, id: string) {
		if (!draggedId) return;
		event.preventDefault();
		targetId = id;
	}

	function endDrag() {
		draggedId = null;
		targetId = null;
	}

	function drop(event: DragEvent, index: number) {
		if (!draggedId) return;
		event.preventDefault();
		moveQueueItem(draggedId, index);
		endDrag();
	}
</script>

{#if layoutState.activePanel === 'queue'}
	<aside
		aria-label="Playback"
		class="flex h-full w-80 shrink-0 flex-col border-l border-gray-200 bg-gray-100/95"
	>
		<div class="flex items-center justify-between border-b border-gray-200 px-4 py-3">
			<div role="tablist" aria-label="Playback lists" class="flex gap-4">
				{#each tabs as tab, index (tab)}
					<button
						type="button"
						role="tab"
						id={`playback-tab-${index}`}
						aria-controls={`playback-list-${index}`}
						aria-selected={activeTab === tab}
						tabindex={activeTab === tab ? 0 : -1}
						class="cursor-pointer border-b-2 border-transparent py-2 text-base font-semibold text-gray-500 hover:text-gray-900 aria-selected:border-gray-900 aria-selected:text-gray-900"
						onclick={() => (activeTab = tab)}
						onkeydown={navigateTabs}
					>
						{tab}
					</button>
				{/each}
			</div>
			<IconButton
				aria-label="Close playback panel"
				onclick={() => (layoutState.activePanel = null)}
			>
				<Icon icon="lucide:x" class="size-5" />
			</IconButton>
		</div>
		{#if currentTrack}
			<div class="border-b border-gray-200 p-4">
				<h3 class="mb-2 text-sm font-medium text-gray-600">Now playing</h3>
				<p class="truncate font-semibold">{currentTrack.title}</p>
				<p class="truncate text-sm text-gray-600">{formatArtists(currentTrack.artists)}</p>
			</div>
		{/if}
		<div
			role="tabpanel"
			id="playback-list-0"
			aria-labelledby="playback-tab-0"
			hidden={activeTab !== 'Up Next'}
			class="min-h-0 flex-1 overflow-y-auto"
			tabindex="0"
		>
			<h3 class="px-4 pb-2 pt-4 text-sm font-medium text-gray-600" aria-live="polite">
				Up Next · {queue.length}
			</h3>
			<ol class="px-2 pb-4">
				{#each queue as item, index (item.id)}
					<li
						class={[
							'flex items-center gap-1 rounded-md px-1 py-2',
							{
								'bg-gray-200': targetId === item.id && draggedId !== item.id,
								'opacity-50': draggedId === item.id
							}
						]}
						ondragover={(event) => dragOver(event, item.id)}
						ondrop={(event) => drop(event, index)}
					>
						<span
							role="img"
							aria-label="Drag to reorder"
							draggable="true"
							class="cursor-grab py-2 text-gray-500 active:cursor-grabbing"
							title="Drag to reorder"
							ondragstart={(event) => startDrag(event, item.id)}
							ondragend={endDrag}
						>
							<Icon icon="lucide:grip-vertical" class="size-4" />
						</span>
						<div class="min-w-0 flex-1">
							<p class="truncate font-medium" title={item.track.title}>{item.track.title}</p>
							<p class="truncate text-sm text-gray-600">{formatArtists(item.track.artists)}</p>
						</div>
						<IconButton
							class="size-8!"
							aria-label={`Move ${item.track.title} up`}
							disabled={index === 0}
							onclick={() => moveQueueItem(item.id, index - 1)}
						>
							<Icon icon="lucide:arrow-up" class="size-4" />
						</IconButton>
						<IconButton
							class="size-8!"
							aria-label={`Move ${item.track.title} down`}
							disabled={index === queue.length - 1}
							onclick={() => moveQueueItem(item.id, index + 1)}
						>
							<Icon icon="lucide:arrow-down" class="size-4" />
						</IconButton>
						<IconButton
							class="size-8!"
							aria-label={`Remove ${item.track.title} from Up Next`}
							onclick={() => removeFromQueue(item.id)}
						>
							<Icon icon="lucide:x" class="size-4" />
						</IconButton>
					</li>
				{:else}
					<li class="px-2 py-4 text-sm text-gray-600">No tracks queued</li>
				{/each}
			</ol>
		</div>
		<div
			role="tabpanel"
			id="playback-list-1"
			aria-labelledby="playback-tab-1"
			hidden={activeTab !== 'Playlist'}
			class="min-h-0 flex-1 overflow-y-auto"
			tabindex="0"
		>
			{#if activeTab === 'Playlist'}
				<h3 class="px-4 pb-2 pt-4 text-sm font-medium text-gray-600">
					{tracks.length}
					{tracks.length === 1 ? 'track' : 'tracks'}
				</h3>
				<ol class="px-2 pb-4">
					{#each order as index, position (index)}
						{const track = $derived(tracks[index])}
						<li
							class="flex items-center gap-3 rounded-md px-2 py-2 aria-[current=true]:bg-gray-200"
							aria-current={playerState.currentTrackIdx === index ? 'true' : undefined}
						>
							<span class="text-sm tabular-nums text-gray-600">{position + 1}</span>
							<div class="min-w-0 flex-1">
								<p class="truncate font-medium" title={track.title}>{track.title}</p>
								<p class="truncate text-sm text-gray-600">{formatArtists(track.artists)}</p>
								{#if playerState.currentTrackIdx === index && playerState.source === 'queue'}
									<p class="text-xs text-gray-600">Last played in playlist</p>
								{/if}
							</div>
							<span class="text-sm tabular-nums text-gray-600">
								{formatDuration(track.duration)}
							</span>
						</li>
					{:else}
						<li class="px-2 py-4 text-sm text-gray-600">No playlist tracks</li>
					{/each}
				</ol>
			{/if}
		</div>
	</aside>
{/if}
