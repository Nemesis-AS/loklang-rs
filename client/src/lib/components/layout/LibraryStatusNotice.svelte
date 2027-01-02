<script lang="ts">
	import type { LibraryStatus } from '#lib/api/account.js';

	let { status }: { status: LibraryStatus | undefined } = $props();
</script>

{#if status?.status === 'scanning' || status?.status === 'pending'}
	<p
		class="mb-4 rounded-md border border-gray-200 bg-gray-50 px-4 py-3 text-sm text-gray-700"
		role="status"
	>
		{status.status === 'scanning' ? 'Scanning the music folder…' : 'Waiting for the library scan…'}
	</p>
{:else if status?.status === 'failed'}
	<p
		class="mb-4 rounded-md border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-800"
		role="status"
	>
		{status.message ?? 'Could not scan the music folder.'}
	</p>
{/if}
