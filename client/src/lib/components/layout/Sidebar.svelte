<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';

	import Icon from '@iconify/svelte';
	import type { PlaylistRes } from '#lib';
	import CreatePlaylistModal from '#lib/components/CreatePlaylistModal.svelte';
	import SignOut from './SignOut.svelte';

	const links = [
		{ href: resolve('/(library)'), label: 'Tracks', icon: 'lucide:music' },
		{ href: resolve('/(library)/albums'), label: 'Albums', icon: 'lucide:disc' },
		{ href: resolve('/(library)/artists'), label: 'Artists', icon: 'lucide:user' },
		{ href: resolve('/(library)/favorites'), label: 'Favorites', icon: 'lucide:heart' }
	] as const;

	const { playlists, admin }: { playlists: PlaylistRes[]; admin: boolean } = $props();
</script>

<div class="hidden w-64 shrink-0 flex-col bg-gray-100 p-4 md:flex">
	<nav class="min-h-0 flex-1 space-y-2 overflow-y-auto">
		<h1 class="py-2 text-center font-Doto text-2xl font-extrabold uppercase">Loklang</h1>

		{#each links as link (link.href)}
			<a
				href={link.href}
				class={`flex items-center space-x-2 rounded px-2 py-1 hover:bg-gray-200 ${page.url.pathname === link.href ? 'bg-gray-200 font-semibold' : ''}`}
			>
				<Icon icon={link.icon} class="size-5" />
				<span>{link.label}</span>
			</a>
		{/each}

		<div class="space-y-1 pt-4">
			<div class="mb-2 flex items-center justify-between">
				<h3 class="font-semibold">Playlists</h3>
				{#if admin}
					<CreatePlaylistModal />
				{/if}
			</div>
			{#each playlists as playlist (playlist.id)}
				<a
					href={resolve('/(library)/playlist/[id]', { id: String(playlist.id) })}
					class={`flex items-center space-x-2 rounded px-2 py-1 hover:bg-gray-200 ${page.url.pathname === resolve('/(library)/playlist/[id]', { id: String(playlist.id) }) ? 'bg-gray-200 font-semibold' : ''}`}
				>
					<Icon icon="lucide:list-music" class="size-5" />
					<span>{playlist.title}</span>
				</a>
			{/each}
		</div>
	</nav>
	<div class="mt-6 shrink-0 space-y-1 border-t border-gray-200 pt-4">
		{#if admin}
			<a
				href={resolve('/admin/settings')}
				class="flex items-center space-x-2 rounded px-2 py-1 hover:bg-gray-200"
			>
				<Icon icon="lucide:settings" class="size-5" />
				<span>Settings</span>
			</a>
		{/if}
		<SignOut />
	</div>
</div>
