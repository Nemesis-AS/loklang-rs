<script lang="ts">
	import type { Snippet } from 'svelte';

	import Icon from '@iconify/svelte';
	import IconButton from './IconButton.svelte';

	interface Props {
		open?: boolean;
		locked?: boolean;
		header?: Snippet;
		children?: Snippet;
	}

	let { open = $bindable(false), locked = false, header, children }: Props = $props();

	let dialog = $state<HTMLDialogElement>();

	$effect(() => {
		if (!dialog) return;

		if (open && !dialog.open) {
			dialog.showModal();
		} else if (!open && dialog.open) {
			dialog.close();
		}
	});
</script>

<dialog
	bind:this={dialog}
	class="m-auto w-[90%] max-w-[450px] rounded-2xl border border-gray-200 bg-white p-0 text-gray-900 shadow-xl backdrop:bg-black/50"
	oncancel={(event) => {
		if (locked) event.preventDefault();
	}}
	onclose={() => (open = false)}
	onclick={(e) => {
		if (!locked && e.target === dialog) open = false;
	}}
>
	<div class="max-h-[85vh] overflow-y-auto p-6">
		{#if header}
			<header class="mb-4 flex items-center justify-between gap-4">
				{@render header()}
				<IconButton disabled={locked} onclick={() => (open = false)} aria-label="Close">
					<Icon icon="lucide:x" class="size-5" />
				</IconButton>
			</header>
		{/if}

		<div>
			{@render children?.()}
		</div>
	</div>
</dialog>
