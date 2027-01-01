<script lang="ts">
	import TrackList from '#lib/components/TrackList.svelte';

	import type { PageData } from './$types';

	let { data }: { data: PageData } = $props();

	const tracks = $derived(data.success ? (data.tracks ?? []) : []);
	const message = $derived(
		data.success ? '' : (data.message ?? 'An error occurred while loading tracks...')
	);
</script>

<div>
	<h1 class="mb-4 text-2xl font-bold">Tracks</h1>

	{#if !data.success}
		<p>{message}</p>
	{:else if tracks.length > 0}
		<TrackList {tracks} />
	{:else}
		<p>No tracks to display</p>
	{/if}
</div>
