<script lang="ts">
	import { invalidateAll } from '$app/navigation';
	import { resolve } from '$app/paths';
	import Icon from '@iconify/svelte';
	import {
		accountApi,
		AccountApiError,
		type ManagedUser,
		type Role,
		type UserChanges
	} from '#lib/api/account.js';
	import Button from '#lib/components/ui/Button.svelte';
	import IconButton from '#lib/components/ui/IconButton.svelte';
	import Modal from '#lib/components/ui/Modal.svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const api = accountApi();
	const field =
		'mt-1.5 block w-full rounded-md border border-gray-300 bg-white px-3 py-2 text-base font-normal focus:ring-2 focus:ring-gray-300';
	const labels = {
		add: 'Add user',
		edit: 'Save changes',
		disable: 'Disable user',
		enable: 'Re-enable user',
		revoke: 'Sign out everywhere',
		remove: 'Remove user'
	};
	type Action =
		| { kind: 'add'; user?: never }
		| { kind: Exclude<keyof typeof labels, 'add'>; user: ManagedUser };
	let action = $state<Action>();
	let expanded = $state<number>();
	let username = $state('');
	let password = $state('');
	let role = $state<Role>('member');
	let busy = $state(false);
	let failure = $state('');
	let notice = $state('');

	function open(next: Action) {
		expanded = undefined;
		notice = failure = password = '';
		username = next.user?.username ?? '';
		role = next.user?.role ?? 'member';
		action = next;
	}

	function close() {
		failure = '';
		action = undefined;
		password = '';
	}

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		if (!action || busy) return;
		failure = '';
		if (password && (Array.from(password).length < 15 || Array.from(password).length > 128)) {
			failure = 'Use a password with 15 to 128 characters.';
			return;
		}
		const { kind, user } = action;
		busy = true;
		try {
			switch (kind) {
				case 'add':
					await api.createUser({ username, password, role });
					notice = 'Added ' + username + '.';
					break;
				case 'edit': {
					const changes: UserChanges = {};
					if (username !== user.username) changes.username = username;
					if (role !== user.role) changes.role = role;
					if (password) changes.password = password;
					await api.updateUser(user.id, changes);
					notice = 'Updated ' + username + '.';
					break;
				}
				case 'disable':
				case 'enable':
					await api.updateUser(user.id, { enabled: kind === 'enable' });
					notice = (kind === 'enable' ? 'Re-enabled ' : 'Disabled ') + username + '.';
					break;
				case 'revoke':
					await api.revokeSessions(user.id);
					notice = 'Signed ' + username + ' out everywhere.';
					break;
				case 'remove':
					await api.removeUser(user.id);
					notice = 'Removed ' + username + '.';
			}
			if (user?.isCurrent && (kind === 'revoke' || password)) {
				window.location.assign(resolve('/login'));
				return;
			}
			close();
			await invalidateAll();
		} catch (error) {
			if (error instanceof AccountApiError && error.status === 401) {
				window.location.assign(resolve('/login'));
				return;
			}
			failure =
				error instanceof AccountApiError ? error.message : 'Could not reach Loklang. Try again.';
		} finally {
			busy = false;
		}
	}
</script>

<div class="mb-5 flex flex-wrap items-center justify-between gap-3">
	<h1 class="text-2xl font-semibold tracking-tight">User Management</h1>
	<Button variant="primary" disabled={busy} onclick={() => open({ kind: 'add' })}>
		<Icon icon="lucide:user-plus" class="size-4" />Add user
	</Button>
</div>
{#if notice}<p role="status" class="mb-4 break-all text-sm text-emerald-800">{notice}</p>{/if}
{#if failure && !action}<p role="alert" class="mb-4 text-sm text-red-700">{failure}</p>{/if}
<div class="divide-y divide-gray-200 rounded-xl border border-gray-200 bg-white shadow-sm">
	<div
		class="hidden grid-cols-[1fr_20%_20%_3rem] items-center gap-2 px-5 py-3 text-sm font-medium text-gray-600 sm:grid"
	>
		<span>Username</span><span>Role</span><span>Status</span><span class="sr-only">Actions</span>
	</div>
	{#each data.users as user (user.id)}
		<section aria-label={user.username} class="px-4 py-3 sm:px-5">
			<div
				class="grid grid-cols-[1fr_auto_3rem] items-center gap-x-2 sm:grid-cols-[1fr_20%_20%_3rem]"
			>
				<div class="min-w-0 break-all font-medium">
					{user.username}
					{#if user.isCurrent}<span class="text-sm font-normal text-gray-500">(You)</span>{/if}
				</div>
				<span
					class="col-start-1 row-start-2 text-sm capitalize text-gray-600 sm:col-auto sm:row-auto"
				>
					{user.role}
				</span>
				<span
					class="row-span-2 inline-flex items-center gap-2 justify-self-start rounded-full px-2.5 py-1 text-xs font-medium sm:row-span-1 {user.enabled
						? 'bg-emerald-50 text-emerald-800'
						: 'bg-gray-100 text-gray-600'}"
				>
					<span class="size-1.5 rounded-full bg-current"></span>{user.enabled
						? 'Active'
						: 'Disabled'}
				</span>
				<IconButton
					class="row-span-2 justify-self-end sm:row-span-1"
					aria-label={'Actions for ' + user.username}
					aria-expanded={expanded === user.id}
					disabled={busy}
					onclick={() => (expanded = expanded === user.id ? undefined : user.id)}
				>
					<span aria-hidden="true" class="font-bold tracking-widest">•••</span>
				</IconButton>
			</div>
			{#if expanded === user.id}
				<div class="mt-3 flex flex-wrap justify-end gap-1 border-t border-gray-100 pt-2">
					<Button onclick={() => open({ kind: 'edit', user })}>Edit user</Button>
					{#if user.enabled}<Button onclick={() => open({ kind: 'revoke', user })}>
							Sign out everywhere
						</Button>{/if}
					{#if !user.isCurrent}
						<Button onclick={() => open({ kind: user.enabled ? 'disable' : 'enable', user })}>
							{user.enabled ? 'Disable' : 'Re-enable'}
						</Button>
						<Button
							class="text-red-700 hover:bg-red-50"
							onclick={() => open({ kind: 'remove', user })}
						>
							Remove
						</Button>
					{/if}
				</div>
			{/if}
		</section>
	{/each}
</div>

<Modal
	bind:open={
		() => !!action,
		(value) => {
			if (!value && !busy) close();
		}
	}
	locked={busy}
>
	{#snippet header()}
		<h2 class="text-lg font-semibold">
			{#if action}{action.kind === 'edit' ? 'Edit user' : labels[action.kind]}{/if}
		</h2>
	{/snippet}
	{#if action}
		<form method="post" onsubmit={submit}>
			<fieldset class="space-y-4 text-sm" disabled={busy}>
				{#if action.kind === 'edit' || action.kind === 'add'}
					<label class="block font-medium">
						Username
						<input
							class={field}
							bind:value={username}
							required
							minlength="3"
							maxlength="32"
							pattern="[A-Za-z0-9._\-]+"
							autocomplete="off"
							spellcheck="false"
							autocapitalize="none"
						/>
						<span class="mt-1 block font-normal text-gray-600">
							Use 3 to 32 letters, numbers, periods, underscores, or hyphens.
						</span>
					</label>
					<label class="block font-medium">
						Role
						<select class={field} bind:value={role} disabled={action.user?.isCurrent}>
							<option value="member">Member</option><option value="admin">Admin</option>
						</select>
					</label>
					<label class="block font-medium">
						{action.kind === 'add' ? 'Password' : 'New password (optional)'}
						<input
							class={field}
							type="password"
							bind:value={password}
							required={action.kind === 'add'}
							autocomplete="new-password"
						/>
						<span class="mt-1 block font-normal text-gray-600">Use 15 to 128 characters.</span>
					</label>
					{#if action.user && (password || action.user.role !== role)}
						<p class="text-amber-800">
							{action.user.isCurrent
								? 'Saving will sign you out on all devices.'
								: 'Saving will sign this user out on all devices.'}
						</p>
					{/if}
				{:else}
					<p class="break-words text-gray-700">
						{#if action.kind === 'remove'}Permanently remove <strong>{username}</strong>? This signs
							them out everywhere and cannot be undone.
						{:else if action.kind === 'disable'}Disable <strong>{username}</strong>? They will be
							signed out everywhere and cannot sign in until you re-enable them.
						{:else if action.kind === 'enable'}Allow <strong>{username}</strong> to sign in again?
						{:else if action.user.isCurrent}Sign out of all devices, including this one?
						{:else}Sign <strong>{username}</strong> out of all devices? They can sign in again with their
							password.
						{/if}
					</p>
				{/if}
				{#if failure}<p role="alert" class="text-red-700">{failure}</p>{/if}
				<div class="flex flex-wrap justify-end gap-2 pt-2">
					<Button variant="secondary" onclick={close}>Cancel</Button>
					<Button
						type="submit"
						variant="primary"
						class={action.kind === 'remove' || action.kind === 'disable'
							? 'bg-red-700 hover:bg-red-800'
							: ''}
						disabled={action.kind === 'edit' &&
							username === action.user.username &&
							role === action.user.role &&
							!password}
					>
						{busy ? 'Working…' : labels[action.kind]}
					</Button>
				</div>
			</fieldset>
		</form>
	{/if}
</Modal>
