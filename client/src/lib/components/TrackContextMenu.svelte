<script lang="ts">
	import Icon from '@iconify/svelte';
	import type { TrackRes } from '#lib';
	import IconButton from './ui/IconButton.svelte';
	import { addToUpNext, addToEndOfUpNext } from '#lib/playback/playerState.svelte.js';

	interface Props {
		track: TrackRes;
		open?: boolean;
		onaddtoplaylist?: () => void;
		onremovefromplaylist?: () => void;
	}

	let { track, open = $bindable(false), onaddtoplaylist, onremovefromplaylist }: Props = $props();

	let root = $state<HTMLDivElement>();

	function attachMenu(menu: HTMLDivElement) {
		let visibleBottom = document.documentElement.clientHeight;
		for (let ancestor = menu.parentElement; ancestor; ancestor = ancestor.parentElement) {
			if (getComputedStyle(ancestor).overflowY !== 'visible') {
				const bottom =
					ancestor.getBoundingClientRect().top + ancestor.clientTop + ancestor.clientHeight;
				visibleBottom = Math.min(visibleBottom, bottom);
			}
		}
		if (menu.getBoundingClientRect().bottom > visibleBottom) {
			menu.dataset.side = 'above';
		}

		function handlePointerDown(event: PointerEvent) {
			if (root && !root.contains(event.target as Node)) {
				open = false;
			}
		}

		function handleKeydown(event: KeyboardEvent) {
			if (event.key === 'Escape') {
				open = false;
			}
		}

		document.addEventListener('pointerdown', handlePointerDown);
		document.addEventListener('keydown', handleKeydown);

		return () => {
			document.removeEventListener('pointerdown', handlePointerDown);
			document.removeEventListener('keydown', handleKeydown);
		};
	}

	function handleAddToPlaylist() {
		open = false;
		onaddtoplaylist?.();
	}

	function handleRemoveFromPlaylist() {
		open = false;
		onremovefromplaylist?.();
	}
</script>

<div bind:this={root} class="relative">
	<IconButton
		onclick={() => (open = !open)}
		aria-label={`More options for ${track.title}`}
		aria-haspopup="menu"
		aria-expanded={open}
	>
		<Icon icon="lucide:ellipsis" class="size-5" />
	</IconButton>

	{#if open}
		<div
			{@attach attachMenu}
			role="menu"
			class="absolute right-0 top-full z-30 mt-1 w-max min-w-48 rounded-lg border border-gray-200 bg-white p-1 shadow-lg data-[side=above]:bottom-full data-[side=above]:top-auto data-[side=above]:mb-1 data-[side=above]:mt-0"
		>
			<button
				type="button"
				role="menuitem"
				class="flex w-full items-center gap-2 rounded-md px-3 py-2 text-sm hover:bg-gray-100"
				onclick={() => {
					addToUpNext([track]);
					open = false;
				}}
			>
				<Icon icon="lucide:list-start" class="size-4" /> Add to Up Next
			</button>
			<button
				type="button"
				role="menuitem"
				class="flex w-full items-center gap-2 rounded-md px-3 py-2 text-sm hover:bg-gray-100"
				onclick={() => {
					addToEndOfUpNext([track]);
					open = false;
				}}
			>
				<Icon icon="lucide:list-end" class="size-4" /> Add to End of Up Next
			</button>
			{#if onaddtoplaylist}
				<button
					type="button"
					role="menuitem"
					class="flex w-full items-center gap-2 whitespace-nowrap rounded-md px-3 py-2 text-left text-sm text-gray-700 transition-colors hover:bg-gray-100 hover:text-gray-900 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-gray-300"
					onclick={handleAddToPlaylist}
				>
					<Icon icon="lucide:list-plus" class="size-4" />
					<span>Add to playlist</span>
				</button>
			{/if}
			{#if onremovefromplaylist}
				<button
					type="button"
					role="menuitem"
					class="flex w-full items-center gap-2 whitespace-nowrap rounded-md px-3 py-2 text-left text-sm text-red-600 transition-colors hover:bg-red-50 hover:text-red-700 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-red-200"
					onclick={handleRemoveFromPlaylist}
				>
					<Icon icon="lucide:list-minus" class="size-4" />
					<span>Remove from playlist</span>
				</button>
			{/if}
		</div>
	{/if}
</div>
