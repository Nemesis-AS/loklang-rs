<script lang="ts">
	import '../app.css';

	import LyricsPanel from '#lib/components/layout/LyricsPanel.svelte';
	import UpNextPanel from '#lib/components/layout/UpNextPanel.svelte';
	import Player from '#lib/components/layout/Player.svelte';
	import Sidebar from '#lib/components/layout/Sidebar.svelte';
	import TrackInfoPanel from '#lib/components/layout/TrackInfoPanel.svelte';

	let { children, data } = $props();

	// console.log(data);
	const playlists = $derived(data.success ? (data.playlists ?? []) : []);
	// const playlistsMessage = $derived(
	// 	data.success ? '' : (data.message ?? 'An error occurred while loading playlists...')
	// );
</script>

<svelte:head>
	<title>Loklang</title>

	<link rel="preconnect" href="https://fonts.googleapis.com" />
	<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="" />
	<link
		href="https://fonts.googleapis.com/css2?family=Doto:wght@100..900&family=Inter:ital,opsz,wght@0,14..32,100..900;1,14..32,100..900&display=swap"
		rel="stylesheet"
	/>
</svelte:head>

<div class="flex h-screen flex-col">
	<div class="flex flex-1 overflow-hidden">
		<Sidebar {playlists} />
		<main class="flex-1 overflow-y-auto p-6">{@render children()}</main>
		<TrackInfoPanel />
		<LyricsPanel />
		<UpNextPanel />
	</div>
	<Player />
</div>
