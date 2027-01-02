<script lang="ts">
	import type { Snippet } from 'svelte';

	import IconButton from './IconButton.svelte';
	let {
		label,
		open = $bindable(false),
		children
	}: { label: string; open?: boolean; children: Snippet } = $props();
	let root = $state<HTMLDivElement>();

	function attachMenu(menu: HTMLDivElement) {
		let visibleBottom = document.documentElement.clientHeight;
		for (let ancestor = menu.parentElement; ancestor; ancestor = ancestor.parentElement) {
			if (getComputedStyle(ancestor).overflowY !== 'visible') {
				const bottom =
					ancestor.getBoundingClientRect().top + ancestor.clientTop + ancestor.clientHeight;
				visibleBottom = Math.min(visibleBottom, bottom);
			}
		}
		if (menu.getBoundingClientRect().bottom > visibleBottom) {
			menu.dataset.side = 'above';
		}

		function handlePointerDown(event: PointerEvent) {
			if (root && !root.contains(event.target as Node)) {
				open = false;
			}
		}

		function handleKeydown(event: KeyboardEvent) {
			if (event.key === 'Escape') {
				root?.querySelector('button')?.focus();
				open = false;
			}
		}

		menu.querySelector<HTMLButtonElement>('button:enabled')?.focus({ preventScroll: true });
		document.addEventListener('pointerdown', handlePointerDown);
		document.addEventListener('keydown', handleKeydown);

		return () => {
			document.removeEventListener('pointerdown', handlePointerDown);
			document.removeEventListener('keydown', handleKeydown);
		};
	}
</script>

<div bind:this={root} class="relative">
	<IconButton
		onclick={() => (open = !open)}
		aria-label={label}
		aria-haspopup="menu"
		aria-expanded={open}
	>
		<svg aria-hidden="true" viewBox="0 0 20 20" class="size-5" fill="currentColor">
			<circle cx="4" cy="10" r="1.5" /><circle cx="10" cy="10" r="1.5" /><circle
				cx="16"
				cy="10"
				r="1.5"
			/>
		</svg>
	</IconButton>

	{#if open}
		<div
			{@attach attachMenu}
			role="menu"
			class="absolute right-0 top-full z-30 mt-1 w-max min-w-48 rounded-lg border border-gray-200 bg-white p-1 shadow-lg data-[side=above]:bottom-full data-[side=above]:top-auto data-[side=above]:mb-1 data-[side=above]:mt-0"
		>
			{@render children()}
		</div>
	{/if}
</div>
