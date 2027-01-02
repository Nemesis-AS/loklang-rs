<script lang="ts">
	import Icon from '@iconify/svelte';
	import type { TrackRes } from '#lib';
	import ContextMenu from './ui/ContextMenu.svelte';
	import { addToUpNext, addToEndOfUpNext } from '#lib/playback/playerState.svelte.js';

	interface Props {
		track: TrackRes;
		open?: boolean;
		onaddtoplaylist?: () => void;
		onmove?: (offset: -1 | 1) => void;
		first?: boolean;
		last?: boolean;
		busy?: boolean;
		onremovefromplaylist?: () => void;
	}

	let {
		track,
		open = $bindable(false),
		onaddtoplaylist,
		onremovefromplaylist,
		onmove,
		first,
		last,
		busy
	}: Props = $props();

	const directions = [-1, 1] as const;
</script>

<ContextMenu bind:open label={`More options for ${track.title}`}>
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
			onclick={() => {
				open = false;
				onaddtoplaylist?.();
			}}
		>
			<Icon icon="lucide:list-plus" class="size-4" />
			<span>Add to playlist</span>
		</button>
	{/if}
	{#if onmove}
		{#each directions as offset (offset)}
			<button
				type="button"
				role="menuitem"
				disabled={busy || (offset === -1 ? first : last)}
				class="flex w-full items-center gap-2 rounded-md px-3 py-2 text-sm hover:bg-gray-100 disabled:opacity-40"
				onclick={() => {
					open = false;
					onmove?.(offset);
				}}
			>
				<Icon
					icon={offset === -1 ? 'lucide:arrow-up' : 'lucide:arrow-down'}
					class="size-4"
				/>{offset === -1 ? 'Move up' : 'Move down'}
			</button>
		{/each}
	{/if}
	{#if onremovefromplaylist}
		<button
			type="button"
			role="menuitem"
			class="flex w-full items-center gap-2 whitespace-nowrap rounded-md px-3 py-2 text-left text-sm text-red-600 transition-colors hover:bg-red-50 hover:text-red-700 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-red-200"
			disabled={busy}
			onclick={() => {
				open = false;
				onremovefromplaylist?.();
			}}
		>
			<Icon icon="lucide:list-minus" class="size-4" />
			<span>Remove from playlist</span>
		</button>
	{/if}
</ContextMenu>
