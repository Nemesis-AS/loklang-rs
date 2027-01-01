<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLButtonAttributes } from 'svelte/elements';

	interface Props extends Omit<HTMLButtonAttributes, 'class' | 'children' | 'onclick'> {
		class?: string;
		variant?: 'primary' | 'secondary' | 'ghost';
		onclick?: (event: MouseEvent & { currentTarget: EventTarget & HTMLButtonElement }) => void;
		children: Snippet;
	}

	let {
		class: className = '',
		variant = 'ghost',
		type = 'button',
		children,
		onclick,
		...rest
	}: Props = $props();

	const base =
		'inline-flex h-10 items-center justify-center gap-2 rounded-md px-4 text-sm font-medium transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-gray-300 disabled:pointer-events-none disabled:opacity-50';

	const variants = {
		primary: 'bg-gray-900 text-white hover:bg-gray-700',
		secondary:
			'border border-gray-200 bg-white text-gray-800 hover:bg-gray-100 hover:text-gray-900',
		ghost:
			'border border-transparent bg-transparent text-gray-800 hover:bg-gray-200 hover:text-gray-900'
	};
</script>

<button {type} class={`${base} ${variants[variant]} ${className}`} {onclick} {...rest}>
	{@render children()}
</button>
