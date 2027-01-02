<script lang="ts">
	import { resolve } from '$app/paths';
	import { AccountApiError, accountApi } from '#lib/api/account.js';
	import Button from '#lib/components/ui/Button.svelte';

	let { setup = false }: { setup?: boolean } = $props();
	let code = $state('');
	let username = $state('');
	let password = $state('');
	let busy = $state(false);
	let failure = $state('');
	const title = $derived(setup ? 'Create your admin account' : 'Sign in');
	const field =
		'mt-1.5 w-full rounded-md border border-gray-300 bg-white px-3 py-2 text-base text-gray-950 focus:border-gray-500 focus:outline-none focus:ring-2 focus:ring-gray-200';

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		failure = '';
		try {
			const api = accountApi();
			const credentials = { username, password };
			const session = await (setup ? api.setup({ ...credentials, code }) : api.login(credentials));
			window.location.assign(
				session.needsLibrarySetup ? resolve('/admin/settings') : resolve('/(library)')
			);
		} catch (error) {
			failure =
				error instanceof AccountApiError ? error.message : 'Could not reach Loklang. Try again.';
			busy = false;
		}
	}
</script>

<main class="grid min-h-screen place-items-center bg-gray-100 p-4 text-gray-900">
	<div class="w-full max-w-md rounded-2xl border border-gray-200 bg-white p-6 shadow-sm sm:p-8">
		<p class="mb-5 font-Doto text-xl font-bold uppercase">Loklang</p>
		<h1 class="mb-5 text-2xl font-semibold tracking-tight">{title}</h1>
		<form method="post" onsubmit={submit} class="space-y-4">
			{#if setup}
				<label class="block text-sm font-medium">
					Setup code
					<input
						class={field}
						bind:value={code}
						type="text"
						autocomplete="one-time-code"
						spellcheck="false"
						required
					/>
					<span class="mt-1.5 block text-sm font-normal text-gray-600">
						Find the code in the Loklang server console.
					</span>
				</label>
			{/if}
			<label class="block text-sm font-medium">
				Username
				<input
					class={field}
					bind:value={username}
					type="text"
					autocomplete="username"
					autocapitalize="none"
					spellcheck="false"
					required
					minlength={setup ? 3 : undefined}
					maxlength={setup ? 32 : undefined}
					pattern={setup ? '[A-Za-z0-9._\\-]+' : undefined}
				/>
				{#if setup}
					<span class="mt-1.5 block text-sm font-normal text-gray-600">
						Use 3 to 32 letters, numbers, periods, underscores, or hyphens.
					</span>
				{/if}
			</label>
			<label class="block text-sm font-medium">
				Password
				<input
					class={field}
					bind:value={password}
					type="password"
					autocomplete={setup ? 'new-password' : 'current-password'}
					required
				/>
				{#if setup}
					<span class="mt-1.5 block text-sm font-normal text-gray-600">
						Use 15 to 128 characters.
					</span>
				{/if}
			</label>
			{#if failure}
				<p class="text-sm text-red-700" role="alert">{failure}</p>
			{/if}
			<Button type="submit" variant="primary" class="w-full" disabled={busy}>
				{setup ? 'Create admin' : 'Sign in'}
			</Button>
		</form>
	</div>
</main>
