<script lang="ts">
	import { resolve } from '$app/paths';

	import CoverArt from '#lib/components/ui/CoverArt.svelte';

	import type { PageData } from './$types';

	let { data }: { data: PageData } = $props();

	const albums = $derived(data.success ? (data.albums ?? []) : []);
	const message = $derived(
		data.success ? '' : (data.message ?? 'An error occurred while loading albums...')
	);
</script>

<div>
	<h1 class="mb-4 text-2xl font-bold">Albums</h1>

	{#if !data.success}
		<p>{message}</p>
	{:else if albums.length > 0}
		<div class="grid grid-cols-2 gap-5 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5">
			{#each albums as album (album.id)}
				<a
					href={resolve('/(library)/albums/[albumId]', { albumId: album.id })}
					class="flex flex-col gap-2 rounded-md p-2 transition-colors hover:bg-gray-100"
				>
					<CoverArt
						pictureId={album.picture_id}
						alt="{album.title} cover"
						class="aspect-square w-full rounded-md object-cover"
					/>
					<div class="min-w-0">
						<p class="truncate font-semibold">{album.title}</p>
						{#if album.artists.length > 0}
							<p class="truncate text-sm text-gray-500">{album.artists[0]}</p>
						{/if}
					</div>
				</a>
			{/each}
		</div>
	{:else}
		<p>No albums to display</p>
	{/if}
</div>
