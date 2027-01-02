<script lang="ts">
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import Icon from '@iconify/svelte';
	import SignOut from '#lib/components/layout/SignOut.svelte';
	import type { LayoutProps } from './$types';

	let { children, data }: LayoutProps = $props();
	const firstSetup = $derived(data.session?.needsLibrarySetup);
	const sections = [
		{ label: 'General Config', path: '/admin/settings', icon: 'lucide:sliders-horizontal' },
		{ label: 'User Management', path: '/admin/settings/users', icon: 'lucide:users' }
	] as const;
</script>

<div class="min-h-screen bg-gray-100 text-gray-900">
	<header class="border-b border-gray-200 bg-white">
		<div
			class="mx-auto flex items-center justify-between gap-3 px-4 py-3 sm:px-8 {firstSetup
				? 'max-w-3xl'
				: 'max-w-6xl'}"
		>
			{#if firstSetup}
				<span class="font-Doto text-xl font-bold uppercase">Loklang</span>
			{:else}
				<a
					href={resolve('/(library)')}
					class="flex items-center gap-2 rounded px-2 py-1 hover:bg-gray-100"
				>
					<Icon icon="lucide:arrow-left" class="size-4" /> Library
				</a>
			{/if}
			<SignOut />
		</div>
	</header>
	<div
		class="mx-auto px-4 py-6 sm:px-8 sm:py-10 {firstSetup
			? 'max-w-3xl'
			: 'max-w-6xl md:grid md:grid-cols-[13rem_1fr] md:gap-8'}"
	>
		{#if !firstSetup}
			<nav aria-label="Settings" class="mb-6">
				<h2 class="mb-5 hidden text-2xl font-semibold tracking-tight md:block">Settings</h2>
				<div class="flex gap-1 md:flex-col">
					{#each sections as section (section.path)}
						<a
							href={resolve(section.path)}
							aria-current={page.route.id === section.path ? 'page' : undefined}
							class="flex flex-1 items-center justify-center gap-2 rounded-lg px-2 py-3 text-center text-sm font-medium hover:bg-gray-200 aria-[current=page]:bg-gray-900 aria-[current=page]:text-white md:justify-start md:px-3"
						>
							<Icon icon={section.icon} class="hidden size-4 sm:block" />{section.label}
						</a>
					{/each}
				</div>
			</nav>
		{/if}
		<main class="min-w-0">{@render children()}</main>
	</div>
</div>
