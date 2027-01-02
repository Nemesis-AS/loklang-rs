<script lang="ts">
	import { onDestroy } from 'svelte';
	import { resolve } from '$app/paths';
	import Icon from '@iconify/svelte';
	import { AccountApiError, accountApi, type FolderListing } from '#lib/api/account.js';
	import SignOut from '#lib/components/layout/SignOut.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import Modal from '#lib/components/ui/Modal.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const api = accountApi();
	const firstSetup = $derived(data.config === null);
	const field =
		'mt-1.5 w-full rounded-md border border-gray-300 bg-white px-3 py-2 text-base text-gray-950 focus:border-gray-500 focus:outline-none focus:ring-2 focus:ring-gray-200';
	const request = new AbortController();

	let root = $state('');
	let rescanHours = $state<number | undefined>(24);
	let retentionHours = $state<number | undefined>(24);
	let busy = $state(false);
	let failure = $state('');
	let restarting = $state(false);
	let confirmOpen = $state(false);
	let pickerOpen = $state(false);
	let folders = $state<FolderListing>();
	let folderPath = $state<string>();
	let folderFailure = $state('');
	let folderLoading = $state(false);
	const unchanged = $derived(
		!!data.config &&
			displayPath(root) === displayPath(data.config.root) &&
			rescanHours === data.config.rescanHours &&
			retentionHours === data.config.retentionHours
	);

	$effect(() => {
		root = data.config?.root ?? '';
		rescanHours = data.config?.rescanHours ?? 24;
		retentionHours = data.config?.retentionHours ?? 24;
	});

	onDestroy(() => request.abort());

	function displayPath(path: string) {
		return path.replace(/^\\\\\?\\UNC\\/i, '\\\\').replace(/^\\\\\?\\(?=[a-z]:\\)/i, '');
	}

	async function browse(path?: string) {
		folderLoading = true;
		folderFailure = '';
		try {
			folders = await api.folders(path);
			folderPath = path;
		} catch (error) {
			folderFailure =
				error instanceof AccountApiError ? error.message : 'Could not open this folder.';
		} finally {
			folderLoading = false;
		}
	}

	async function openPicker() {
		pickerOpen = true;
		await browse();
	}

	function submit(event: SubmitEvent) {
		event.preventDefault();
		failure = '';
		if (firstSetup) void save();
		else confirmOpen = true;
	}

	async function waitForRestart(id: string) {
		while (!request.signal.aborted) {
			try {
				const result = await api.restartStatus(id, request.signal);
				if (result.status !== 'pending') return result;
			} catch (error) {
				if (error instanceof AccountApiError && ![502, 503, 504].includes(error.status)) {
					throw error;
				}
				if (request.signal.aborted) return;
			}
			await new Promise((resolve) => setTimeout(resolve, 1000));
		}
	}

	async function save() {
		if (busy || rescanHours === undefined || retentionHours === undefined) return;
		busy = true;
		confirmOpen = false;
		failure = '';
		const draft = { root, rescanHours, retentionHours };
		try {
			if (data.config === null) {
				await api.startLibrary(draft);
				window.location.assign(resolve('/(library)'));
				return;
			}
			const { id } = await api.restart({ ...draft, revision: data.config.revision });
			restarting = true;
			const result = await waitForRestart(id);
			if (result?.status === 'succeeded') {
				window.location.reload();
				return;
			}
			if (result?.status === 'failed') {
				failure = result.message ?? 'Loklang could not restart. The settings were not saved.';
			}
		} catch (error) {
			if (error instanceof AccountApiError && error.status === 401) {
				window.location.assign(resolve('/login'));
				return;
			}
			failure =
				error instanceof AccountApiError ? error.message : 'Could not reach Loklang. Try again.';
		} finally {
			busy = false;
			restarting = false;
		}
	}
</script>

<div class="min-h-screen bg-gray-100 text-gray-900">
	<header class="border-b border-gray-200 bg-white">
		<div class="mx-auto flex max-w-3xl items-center justify-between gap-3 px-4 py-3 sm:px-8">
			{#if firstSetup}
				<span class="font-Doto text-xl font-bold uppercase">Loklang</span>
			{:else}
				<a
					href={resolve('/(library)')}
					class="flex items-center gap-2 rounded px-2 py-1 hover:bg-gray-100"
				>
					<Icon icon="lucide:arrow-left" class="size-4" />
					Library
				</a>
			{/if}
			<SignOut />
		</div>
	</header>

	<main class="mx-auto max-w-3xl px-4 py-8 sm:px-8 sm:py-12">
		<h1 class="mb-5 text-2xl font-semibold tracking-tight">
			{firstSetup ? 'Set up your library' : 'Library settings'}
		</h1>
		<form
			method="post"
			onsubmit={submit}
			class="rounded-xl border border-gray-200 bg-white p-5 shadow-sm sm:p-8"
		>
			<fieldset disabled={busy} class="space-y-5">
				<div>
					<label for="music-folder" class="block text-sm font-medium">Music folder</label>
					<div class="mt-1.5 flex flex-wrap items-center gap-2 sm:flex-nowrap">
						<input
							id="music-folder"
							class={field + ' mt-0 min-w-0 sm:flex-1'}
							bind:value={() => displayPath(root), (value) => (root = value)}
							type="text"
							autocomplete="off"
							spellcheck="false"
							required
							aria-describedby="music-folder-help"
						/>
						<Button class="shrink-0 whitespace-nowrap" variant="secondary" onclick={openPicker}>
							<Icon icon="lucide:folder-open" class="size-4" />
							Browse folders
						</Button>
					</div>
					<p id="music-folder-help" class="mt-2 text-sm text-gray-600">
						Enter the full path to a folder on the Loklang server.
					</p>
				</div>
				<div class="grid gap-5 sm:grid-cols-2">
					<label class="block text-sm font-medium">
						Rescan frequency (hours)
						<input
							class={field}
							bind:value={rescanHours}
							type="number"
							min="1"
							max="8760"
							step="1"
							required
						/>
					</label>
					<label class="block text-sm font-medium">
						Deleted-track retention (hours)
						<input
							class={field}
							bind:value={retentionHours}
							type="number"
							min="1"
							max="8760"
							step="1"
							required
						/>
					</label>
				</div>
				{#if failure}
					<p class="text-sm text-red-700" role="alert">{failure}</p>
				{/if}
				{#if restarting}
					<p class="text-sm text-gray-700" role="status">Restarting Loklang. Reconnecting…</p>
				{/if}
				<div class="border-t border-gray-200 pt-5">
					<Button type="submit" variant="primary" disabled={busy || unchanged}>
						{firstSetup ? 'Start scan' : 'Save and restart'}
					</Button>
				</div>
			</fieldset>
		</form>
	</main>
</div>

<Modal bind:open={confirmOpen}>
	{#snippet header()}
		<h2 class="text-lg font-semibold">Restart Loklang?</h2>
	{/snippet}
	<p class="mb-5 text-sm text-gray-700">
		Playback and library access will pause during the restart.
	</p>
	<div class="flex justify-end gap-2">
		<Button variant="secondary" onclick={() => (confirmOpen = false)}>Cancel</Button>
		<Button variant="primary" onclick={save}>Save and restart</Button>
	</div>
</Modal>

<Modal bind:open={pickerOpen}>
	{#snippet header()}
		<h2 class="text-lg font-semibold">Browse server folders</h2>
	{/snippet}
	{#if folderPath}
		<p class="mb-3 break-all text-sm text-gray-600">{displayPath(folderPath)}</p>
		<Button
			variant="secondary"
			disabled={folderLoading}
			onclick={() => browse(folders?.parent ?? undefined)}
		>
			<Icon icon="lucide:arrow-up" class="size-4" />
			Up
		</Button>
	{/if}
	{#if folderFailure}
		<p class="my-3 text-sm text-red-700" role="alert">{folderFailure}</p>
	{/if}
	{#if folderLoading}
		<p class="my-3 text-sm text-gray-600" role="status">Loading folders…</p>
	{:else if folders?.folders.length}
		<ul class="my-3 max-h-64 divide-y divide-gray-100 overflow-auto">
			{#each folders.folders as folder (folder.path)}
				<li>
					<button
						type="button"
						class="flex w-full items-center gap-2 rounded px-2 py-2 text-left text-sm hover:bg-gray-100"
						onclick={() => browse(folder.path)}
					>
						<Icon icon="lucide:folder" class="size-4 shrink-0" />
						<span class="grow break-all">{folder.name}</span>
						<Icon icon="lucide:chevron-right" class="size-4 shrink-0" />
					</button>
				</li>
			{/each}
		</ul>
	{:else if folders && !folderFailure}
		<p class="my-3 text-sm text-gray-600">
			{folderPath
				? 'No subfolders.'
				: 'Folder browsing is unavailable. Enter the full path instead.'}
		</p>
	{/if}
	{#if folderPath}
		<div class="flex justify-end border-t border-gray-200 pt-4">
			<Button
				variant="primary"
				disabled={folderLoading}
				onclick={() => {
					if (folderPath) root = folderPath;
					pickerOpen = false;
				}}
			>
				Use this folder
			</Button>
		</div>
	{/if}
</Modal>
