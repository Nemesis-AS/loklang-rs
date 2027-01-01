<script lang="ts">
	import { tick } from 'svelte';
	import { invalidateAll } from '$app/navigation';

	import Icon from '@iconify/svelte';
	import { ApiError, createApi } from '#lib';
	import IconButton from './ui/IconButton.svelte';
	import Modal from './ui/Modal.svelte';
	import Button from './ui/Button.svelte';

	let showModal = $state(false);
	let title = $state('');
	let submitting = $state(false);
	let errorMessage = $state('');
	let titleInput = $state<HTMLInputElement>();

	const trimmedTitle = $derived(title.trim());
	const canSubmit = $derived(trimmedTitle.length > 0 && !submitting);

	function openModal() {
		title = '';
		errorMessage = '';
		showModal = true;
	}

	function closeModal() {
		showModal = false;
		title = '';
		errorMessage = '';
	}

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();

		if (!canSubmit) return;

		submitting = true;
		errorMessage = '';

		try {
			await createApi().createPlaylist(trimmedTitle);
			await invalidateAll();
			closeModal();
		} catch (error) {
			errorMessage =
				error instanceof ApiError
					? `Could not create playlist: ${error.message}`
					: 'Could not create playlist. Please try again.';
		} finally {
			submitting = false;
		}
	}

	$effect(() => {
		if (!showModal) {
			title = '';
			errorMessage = '';
			return;
		}

		void tick().then(() => titleInput?.focus());
	});
</script>

<IconButton onclick={openModal} aria-label="Create playlist">
	<Icon icon="lucide:plus" class="size-5" />
</IconButton>

<Modal bind:open={showModal}>
	{#snippet header()}
		<h2 class="text-lg font-semibold text-gray-900">Create Playlist</h2>
	{/snippet}

	<form class="flex flex-col gap-5" onsubmit={handleSubmit}>
		<div class="flex flex-col gap-2">
			<label for="playlist-title" class="text-sm font-medium text-gray-700"> Playlist Title </label>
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
				aria-invalid={errorMessage ? 'true' : undefined}
				aria-describedby={errorMessage ? 'playlist-title-error' : undefined}
				oninput={() => (errorMessage = '')}
				class="w-full rounded-md border border-gray-300 bg-white px-3 py-2 text-sm text-gray-900 transition-colors placeholder:text-gray-400 focus:border-gray-400 focus:outline-none focus:ring-2 focus:ring-gray-200"
			/>
			{#if errorMessage}
				<p id="playlist-title-error" role="alert" class="text-sm text-red-600">
					{errorMessage}
				</p>
			{/if}
		</div>

		<div class="flex justify-end gap-2">
			<Button onclick={closeModal} disabled={submitting}>Cancel</Button>
			<Button type="submit" variant="primary" disabled={!canSubmit}>
				{submitting ? 'Creating...' : 'Create'}
			</Button>
		</div>
	</form>
</Modal>
