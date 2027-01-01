<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';

	import Icon from '@iconify/svelte';
	import type { PlaylistRes } from '#lib';
	import CreatePlaylistModal from '#lib/components/CreatePlaylistModal.svelte';

	const links = [
		{ href: '/', label: 'Tracks', icon: 'lucide:music' },
		{ href: '/albums', label: 'Albums', icon: 'lucide:disc' },
		{ href: '/artists', label: 'Artists', icon: 'lucide:user' },
		{ href: '/favorites', label: 'Favorites', icon: 'lucide:heart' }
	] as const;

	const { playlists }: { playlists: PlaylistRes[] } = $props();
</script>

<div class="hidden w-64 overflow-y-auto bg-gray-100 p-4 md:block">
	<nav class="space-y-2">
		<h1 class="py-2 text-center font-Doto text-2xl font-extrabold uppercase">Loklang</h1>

		{#each links as link (link.href)}
			<a
				href={resolve(link.href)}
				class={`flex items-center space-x-2 rounded px-2 py-1 hover:bg-gray-200 ${page.url.pathname === link.href ? 'bg-gray-200 font-semibold' : ''}`}
			>
				<Icon icon={link.icon} class="size-5" />
				<span>{link.label}</span>
			</a>
		{/each}

		<div class="pt-4 space-y-1">
			<div class="mb-2 flex items-center justify-between">
				<h3 class="font-semibold">Playlists</h3>
				<CreatePlaylistModal />
			</div>
			{#each playlists as playlist (playlist.id)}
				<a
					href={resolve('/playlist/[id]', { id: String(playlist.id) })}
					class={`flex items-center space-x-2 rounded px-2 py-1 hover:bg-gray-200 ${page.url.pathname === resolve('/playlist/[id]', { id: String(playlist.id) }) ? 'bg-gray-200 font-semibold' : ''}`}
				>
					<Icon icon="lucide:list-music" class="size-5" />
					<span>{playlist.title}</span>
				</a>
			{/each}
		</div>
	</nav>
</div>
