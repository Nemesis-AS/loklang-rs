<script module lang="ts">
	import type { PlaylistRes } from '#lib';

	export type PlaylistAction =
		{ kind: 'create' } | { kind: 'rename' | 'delete'; playlist: PlaylistRes };
</script>

<script lang="ts">
	import { tick } from 'svelte';
	import { goto, invalidateAll } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';

	import { ApiError, createApi } from '#lib';
	import Modal from './ui/Modal.svelte';
	import Button from './ui/Button.svelte';

	let { action = $bindable() }: { action: PlaylistAction | null } = $props();
	let title = $state('');
	let submitting = $state(false);
	let errorMessage = $state('');
	let titleInput = $state<HTMLInputElement>();

	const trimmedTitle = $derived(title.trim());
	const canSubmit = $derived(
		!submitting &&
			(action?.kind === 'delete' || (trimmedTitle.length > 0 && trimmedTitle.length <= 100))
	);

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (!action || !canSubmit) return;

		const current = action;
		submitting = true;
		errorMessage = '';

		try {
			const api = createApi();
			if (current.kind === 'create') {
				await api.createPlaylist(trimmedTitle);
			} else if (current.kind === 'rename') {
				await api.renamePlaylist(current.playlist.id, trimmedTitle);
			} else {
				await api.deletePlaylist(current.playlist.id);
			}

			if (
				current.kind === 'delete' &&
				page.url.pathname === resolve('/(library)/playlist/[id]', { id: current.playlist.id })
			) {
				await goto(resolve('/(library)'), { invalidateAll: true });
			} else {
				await invalidateAll();
			}
			action = null;
		} catch (error) {
			errorMessage =
				error instanceof ApiError
					? `Could not ${current.kind} playlist: ${error.message}`
					: `Could not ${current.kind} playlist. Please try again.`;
		} finally {
			submitting = false;
		}
	}

	$effect(() => {
		if (!action) return;
		errorMessage = '';
		title = action.kind === 'rename' ? action.playlist.title : '';
		if (action.kind !== 'delete') {
			void tick().then(() => {
				titleInput?.focus();
				titleInput?.select();
			});
		}
	});
</script>

<Modal
	bind:open={
		() => action !== null,
		(open) => {
			if (!open) action = null;
		}
	}
	locked={submitting}
>
	{#snippet header()}
		<h2 class="text-lg font-semibold text-gray-900">
			{action?.kind === 'delete'
				? 'Delete Playlist?'
				: action?.kind === 'rename'
					? 'Rename Playlist'
					: 'Create Playlist'}
		</h2>
	{/snippet}

	<form class="flex flex-col gap-5" onsubmit={handleSubmit}>
		{#if action?.kind === 'delete'}
			<p class="text-sm text-gray-700">
				Delete <strong class="break-words">{action.playlist.title}</strong>? The songs will stay in
				your library.
			</p>
		{:else}
			<div class="flex flex-col gap-2">
				<label for="playlist-title" class="text-sm font-medium text-gray-700">
					Playlist Title
				</label>
				<input
					bind:this={titleInput}
					bind:value={title}
					id="playlist-title"
					name="title"
					type="text"
					required
					maxlength="100"
					autocomplete="off"
					placeholder="My playlist"
					disabled={submitting}
					aria-invalid={errorMessage ? 'true' : undefined}
					aria-describedby={errorMessage ? 'playlist-title-error' : undefined}
					oninput={() => (errorMessage = '')}
					class="w-full rounded-md border border-gray-300 bg-white px-3 py-2 text-sm text-gray-900 transition-colors placeholder:text-gray-400 focus:border-gray-400 focus:outline-none focus:ring-2 focus:ring-gray-200"
				/>
			</div>
		{/if}
		{#if errorMessage}
			<p id="playlist-title-error" role="alert" class="text-sm text-red-600">
				{errorMessage}
			</p>
		{/if}

		<div class="flex justify-end gap-2">
			<Button onclick={() => (action = null)} disabled={submitting}>Cancel</Button>
			{#if action?.kind === 'delete'}
				<button
					type="submit"
					disabled={submitting}
					class="h-10 rounded-md bg-red-600 px-4 text-sm font-medium text-white hover:bg-red-700 disabled:opacity-50"
				>
					{submitting ? 'Deleting...' : 'Delete'}
				</button>
			{:else}
				<Button type="submit" variant="primary" disabled={!canSubmit}>
					{#if action?.kind === 'rename'}
						{submitting ? 'Renaming...' : 'Rename'}
					{:else}
						{submitting ? 'Creating...' : 'Create'}
					{/if}
				</Button>
			{/if}
		</div>
	</form>
</Modal>
