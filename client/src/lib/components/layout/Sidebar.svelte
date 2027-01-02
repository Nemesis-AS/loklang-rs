<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';

	import Icon from '@iconify/svelte';
	import type { PlaylistRes } from '#lib';
	import PlaylistModal, { type PlaylistAction } from '#lib/components/PlaylistModal.svelte';
	import ContextMenu from '#lib/components/ui/ContextMenu.svelte';
	import IconButton from '#lib/components/ui/IconButton.svelte';
	import SignOut from './SignOut.svelte';

	const links = [
		{ href: '/(library)', label: 'Tracks', icon: 'lucide:music' },
		{ href: '/(library)/albums', label: 'Albums', icon: 'lucide:disc' },
		{ href: '/(library)/artists', label: 'Artists', icon: 'lucide:user' },
		{ href: '/(library)/favorites', label: 'Favorites', icon: 'lucide:heart' }
	] as const;

	const { playlists, admin }: { playlists: PlaylistRes[]; admin: boolean } = $props();
	let openMenuId = $state<string | null>(null);
	let action = $state<PlaylistAction | null>(null);

	function openDialog(next: PlaylistAction) {
		openMenuId = null;
		action = next;
	}
</script>

<div class="hidden w-64 shrink-0 flex-col bg-gray-100 p-4 md:flex">
	<nav class="min-h-0 flex-1 space-y-2 overflow-y-auto">
		<h1 class="py-2 text-center font-Doto text-2xl font-extrabold uppercase">Loklang</h1>

		{#each links as link (link.href)}
			<a
				href={resolve(link.href)}
				class={`flex items-center space-x-2 rounded px-2 py-1 hover:bg-gray-200 ${page.url.pathname === resolve(link.href) ? 'bg-gray-200 font-semibold' : ''}`}
			>
				<Icon icon={link.icon} class="size-5" />
				<span>{link.label}</span>
			</a>
		{/each}

		<div class="space-y-1 pt-4">
			<div class="mb-2 flex items-center justify-between">
				<h3 class="font-semibold">Playlists</h3>
				{#if admin}
					<IconButton onclick={() => openDialog({ kind: 'create' })} aria-label="Create playlist">
						<Icon icon="lucide:plus" class="size-5" />
					</IconButton>
				{/if}
			</div>
			{#each playlists as playlist (playlist.id)}
				{const href = $derived(resolve('/(library)/playlist/[id]', { id: playlist.id }))}
				<div
					class={`flex items-center rounded hover:bg-gray-200 ${page.url.pathname === href ? 'bg-gray-200 font-semibold' : ''}`}
				>
					<a
						href={resolve('/(library)/playlist/[id]', { id: playlist.id })}
						class="flex min-w-0 flex-1 items-center gap-2 px-2 py-1"
						oncontextmenu={(event) => {
							if (!admin) return;
							event.preventDefault();
							openMenuId = playlist.id;
						}}
					>
						<Icon icon="lucide:list-music" class="size-5 shrink-0" />
						<span class="truncate" title={playlist.title}>{playlist.title}</span>
					</a>
					{#if admin}
						<ContextMenu
							label={`More options for ${playlist.title}`}
							bind:open={
								() => openMenuId === playlist.id, (open) => (openMenuId = open ? playlist.id : null)
							}
						>
							<button
								type="button"
								role="menuitem"
								class="flex w-full items-center gap-2 rounded-md px-3 py-2 text-sm font-normal hover:bg-gray-100"
								onclick={() => openDialog({ kind: 'rename', playlist })}
							>
								<Icon icon="lucide:pencil" class="size-4" /> Rename
							</button>
							<button
								type="button"
								role="menuitem"
								class="flex w-full items-center gap-2 rounded-md px-3 py-2 text-sm font-normal text-red-600 hover:bg-red-50"
								onclick={() => openDialog({ kind: 'delete', playlist })}
							>
								<Icon icon="lucide:trash-2" class="size-4" /> Delete
							</button>
						</ContextMenu>
					{/if}
				</div>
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

{#if admin}
	<PlaylistModal bind:action />
{/if}
