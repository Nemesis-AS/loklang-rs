<script lang="ts">
	import { resolve } from '$app/paths';

	import type { PageData } from './$types';

	const DEFAULT_ARTIST_PICTURE = '/artist-default.svg';

	let { data }: { data: PageData } = $props();

	const artists = $derived(data.success ? (data.artists ?? []) : []);
	const message = $derived(
		data.success ? '' : (data.message ?? 'An error occurred while loading artists...')
	);
</script>

<div>
	<h1 class="mb-4 text-2xl font-bold">Artists</h1>
	{#if !data.success}
		<p>{message}</p>
	{:else if artists.length > 0}
		<div class="grid grid-cols-2 gap-5 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5">
			{#each artists as artist (artist.id)}
				<a
					href={resolve('/(library)/artists/[artistId]', { artistId: artist.id })}
					class="flex flex-col gap-2 rounded-md p-2 transition-colors hover:bg-gray-100"
				>
					<img
						src={DEFAULT_ARTIST_PICTURE}
						alt="{artist.name} picture"
						class="aspect-square w-full rounded-md object-cover"
					/>
					<span class="truncate font-semibold">{artist.name}</span>
				</a>
			{/each}
		</div>
	{:else}
		<p>No artists to display</p>
	{/if}
</div>
