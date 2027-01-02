<script lang="ts">
	import { resolve } from '$app/paths';
	import Icon from '@iconify/svelte';
	import { AccountApiError, accountApi } from '#lib/api/account.js';
	import Button from '#lib/components/ui/Button.svelte';

	let busy = $state(false);
	let failure = $state('');

	async function signOut() {
		busy = true;
		failure = '';
		try {
			await accountApi().logout();
		} catch (error) {
			if (!(error instanceof AccountApiError) || error.status !== 401) {
				failure = error instanceof AccountApiError ? error.message : 'Could not sign out.';
				busy = false;
				return;
			}
		}
		window.location.assign(resolve('/login'));
	}
</script>

<Button onclick={signOut} disabled={busy}>
	<Icon icon="lucide:log-out" class="size-4" />
	Sign out
</Button>
{#if failure}
	<p class="text-sm text-red-700" role="alert">{failure}</p>
{/if}
