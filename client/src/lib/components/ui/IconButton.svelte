<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLButtonAttributes } from 'svelte/elements';

	interface Props extends Omit<HTMLButtonAttributes, 'class' | 'children' | 'onclick'> {
		class?: string;
		onclick?: (event: MouseEvent & { currentTarget: EventTarget & HTMLButtonElement }) => void;
		children: Snippet;
	}

	let { class: className = '', children, onclick, ...rest }: Props = $props();
</script>

<button
	type="button"
	class={'flex h-10 w-10 items-center justify-center rounded-md border border-transparent bg-transparent text-sm font-medium text-gray-800 transition-colors hover:bg-gray-200 hover:text-gray-900 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-gray-300 disabled:pointer-events-none disabled:opacity-50 ' +
		className}
	aria-label="Icon button"
	{onclick}
	{...rest}
>
	{@render children()}
</button>
