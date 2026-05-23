<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/stores';
	import { invalidate } from '$app/navigation';
	import type { PageProps } from './$types';
	import { Subscription } from '$lib/entities/subscription.svelte';

	let { data }: PageProps = $props();

	let subscriptions: Subscription[] = $derived(data.subscriptions);
	let user = $derived(data.currentUser);
	let subscription = $derived(subscriptions[0] ?? null);

	// Optimistically treat as premium while the success banner is showing
	// (webhook may not have fired yet when Stripe redirects back)
	let showBanner = $state(false);
	let bannerFading = $state(false);
	let isPremium = $derived(subscription?.subscription_type === 'Premium' || showBanner);
	let isCancelled = $derived(isPremium && (subscription?.has_been_cancelled ?? false) && !showBanner);

	let expiryLabel = $derived(
		subscription?.expiry_date
			? new Date(subscription.expiry_date).toLocaleDateString('en-US', {
					year: 'numeric',
					month: 'long',
					day: 'numeric'
				})
			: null
	);

	onMount(() => {
		if ($page.url.searchParams.get('checkout') === 'success') {
			showBanner = true;
			setTimeout(() => {
				bannerFading = true;
				setTimeout(async () => {
					showBanner = false;
					bannerFading = false;
					const url = new URL(window.location.href);
					url.searchParams.delete('checkout');
					history.replaceState({}, '', url.toString());
					await invalidate('subscriber:general');
				}, 500);
			}, 4000);
		}
	});

	let memberSince = $derived(
		user.created_at
			? new Date(user.created_at).toLocaleDateString('en-US', {
					year: 'numeric',
					month: 'long',
					day: 'numeric'
				})
			: '—'
	);

	let initials = $derived(
		user.name
			? user.name
					.split(' ')
					.map((n: string) => n[0])
					.join('')
					.toUpperCase()
					.slice(0, 2)
			: (user.email?.[0]?.toUpperCase() ?? '?')
	);

	let confirmDelete = $state(false);
	let confirmCancel = $state(false);
	let upgrading = $state(false);
	let cancelling = $state(false);
	let reactivating = $state(false);
	let deleting = $state(false);

	async function getToken() {
		const Session = await import('supertokens-web-js/recipe/session');
		return Session.getAccessToken();
	}

	async function upgradeToPremium() {
		upgrading = true;
		try {
			const token = await getToken();
			const res = await fetch('/account', {
				method: 'POST',
				headers: {
					'Content-Type': 'application/json',
					Authorization: `Bearer ${token}`
				},
				body: JSON.stringify({ action: 'checkout' })
			});
			if (!res.ok) throw new Error('Failed to create checkout session');
			const { url } = await res.json();
			window.location.href = url;
		} catch (e) {
			console.error(e);
			upgrading = false;
		}
	}

	async function cancelSubscription() {
		cancelling = true;
		try {
			const token = await getToken();
			const res = await fetch('/account', {
				method: 'POST',
				headers: {
					'Content-Type': 'application/json',
					Authorization: `Bearer ${token}`
				},
				body: JSON.stringify({ action: 'cancel' })
			});
			if (!res.ok) throw new Error('Failed to cancel subscription');
			window.location.reload();
		} catch (e) {
			console.error(e);
		} finally {
			cancelling = false;
			confirmCancel = false;
		}
	}

	async function reactivateSubscription() {
		reactivating = true;
		try {
			const token = await getToken();
			const res = await fetch('/account', {
				method: 'POST',
				headers: {
					'Content-Type': 'application/json',
					Authorization: `Bearer ${token}`
				},
				body: JSON.stringify({ action: 'reactivate' })
			});
			if (!res.ok) throw new Error('Failed to reactivate');
			window.location.reload();
		} catch (e) {
			console.error(e);
		} finally {
			reactivating = false;
		}
	}

	async function deleteAccount() {
		deleting = true;
		try {
			await user.delete();
			window.location.href = '/login';
		} catch (e) {
			console.error(e);
			deleting = false;
		}
	}
</script>

<div class="mx-auto mt-12 max-w-xl px-4 pb-16">
	<!-- Success banner (auto-dismisses) -->
	{#if showBanner}
		<div
			class="mb-6 flex items-center gap-3 rounded-lg border border-green-200 bg-green-50 px-4 py-3 text-green-800 transition-opacity duration-500 dark:border-green-800 dark:bg-green-900/30 dark:text-green-300 {bannerFading
				? 'opacity-0'
				: 'opacity-100'}"
		>
			<svg class="h-5 w-5 shrink-0" viewBox="0 0 20 20" fill="currentColor">
				<path
					fill-rule="evenodd"
					d="M16.704 4.153a.75.75 0 0 1 .143 1.052l-8 10.5a.75.75 0 0 1-1.127.075l-4.5-4.5a.75.75 0 0 1 1.06-1.06l3.894 3.893 7.48-9.817a.75.75 0 0 1 1.05-.143Z"
					clip-rule="evenodd"
				/>
			</svg>
			<p class="text-sm font-medium">You're now on Premium! Your subscription is active.</p>
		</div>
	{/if}

	<!-- Header -->
	<div class="mb-8 flex items-center gap-4">
		<div
			class="flex h-16 w-16 shrink-0 items-center justify-center rounded-full bg-primary-600 text-xl font-semibold text-white"
		>
			{initials}
		</div>
		<div>
			<h1 class="text-neutral-900 dark:text-neutral-100">{user.name ?? user.email}</h1>
			<p class="text-sm text-neutral-500">{user.email}</p>
		</div>
	</div>

	<!-- Account details card -->
	<div
		class="mb-4 rounded-lg border border-neutral-200 bg-white dark:border-neutral-700 dark:bg-neutral-800"
	>
		<div class="border-b border-neutral-200 px-5 py-3 dark:border-neutral-700">
			<h2
				class="text-sm font-semibold tracking-wide text-neutral-500 uppercase dark:text-neutral-400"
			>
				Account
			</h2>
		</div>
		<dl class="divide-y divide-neutral-100 dark:divide-neutral-700">
			<div class="flex items-center justify-between px-5 py-3">
				<dt class="text-sm text-neutral-500 dark:text-neutral-400">Email</dt>
				<dd class="text-sm font-medium text-neutral-900 dark:text-neutral-100">{user.email}</dd>
			</div>
			<div class="flex items-center justify-between px-5 py-3">
				<dt class="text-sm text-neutral-500 dark:text-neutral-400">Member since</dt>
				<dd class="text-sm font-medium text-neutral-900 dark:text-neutral-100">{memberSince}</dd>
			</div>
			<div class="flex items-center justify-between px-5 py-3">
				<dt class="text-sm text-neutral-500 dark:text-neutral-400">Account type</dt>
				<dd class="text-sm font-medium text-neutral-900 dark:text-neutral-100">{user.user_type}</dd>
			</div>
		</dl>
	</div>

	<!-- Subscription card -->
	<div
		class="mb-8 rounded-lg border border-neutral-200 bg-white dark:border-neutral-700 dark:bg-neutral-800"
	>
		<div class="border-b border-neutral-200 px-5 py-3 dark:border-neutral-700">
			<h2
				class="text-sm font-semibold tracking-wide text-neutral-500 uppercase dark:text-neutral-400"
			>
				Subscription
			</h2>
		</div>
		<div class="px-5 py-4">
			{#if isPremium}
				<div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
					<div class="flex items-center gap-3 flex-wrap">
						<span
							class="inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-sm font-semibold
							{isCancelled
								? 'bg-neutral-100 text-neutral-600 dark:bg-neutral-700 dark:text-neutral-300'
								: 'bg-primary-100 text-primary-700 dark:bg-primary-900/40 dark:text-primary-300'}"
						>
							<svg class="h-3.5 w-3.5" viewBox="0 0 20 20" fill="currentColor">
								<path
									fill-rule="evenodd"
									d="M16.704 4.153a.75.75 0 0 1 .143 1.052l-8 10.5a.75.75 0 0 1-1.127.075l-4.5-4.5a.75.75 0 0 1 1.06-1.06l3.894 3.893 7.48-9.817a.75.75 0 0 1 1.05-.143Z"
									clip-rule="evenodd"
								/>
							</svg>
							Premium
						</span>
						{#if isCancelled && expiryLabel}
							<span class="text-sm text-neutral-500 dark:text-neutral-400">
								Access until {expiryLabel}
							</span>
						{:else if !isCancelled && expiryLabel}
							<span class="text-sm text-neutral-500 dark:text-neutral-400">
								Next payment {expiryLabel}
							</span>
						{/if}
					</div>

					{#if isCancelled}
						<button
							onclick={reactivateSubscription}
							disabled={reactivating}
							class="inline-flex shrink-0 items-center gap-2 rounded-md bg-primary-600 px-4 py-2 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 disabled:opacity-60"
						>
							{reactivating ? 'Reactivating…' : 'Reactivate'}
						</button>
					{:else if confirmCancel}
						<div class="flex items-center gap-2">
							<span class="text-sm text-neutral-600 dark:text-neutral-400"
								>Cancel subscription?</span
							>
							<button
								onclick={cancelSubscription}
								disabled={cancelling}
								class="rounded-md bg-red-600 px-3 py-1.5 text-sm font-semibold text-white transition hover:bg-red-700 disabled:opacity-60"
							>
								{cancelling ? 'Cancelling…' : 'Yes, cancel'}
							</button>
							<button
								onclick={() => (confirmCancel = false)}
								class="rounded-md border border-neutral-300 px-3 py-1.5 text-sm font-medium text-neutral-700 transition hover:bg-neutral-50 dark:border-neutral-600 dark:text-neutral-300 dark:hover:bg-neutral-700"
							>
								Keep it
							</button>
						</div>
					{:else}
						<button
							onclick={() => (confirmCancel = true)}
							class="shrink-0 text-sm text-neutral-400 underline-offset-2 hover:text-neutral-600 hover:underline dark:hover:text-neutral-300"
						>
							Cancel subscription
						</button>
					{/if}
				</div>
			{:else}
				<div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
					<div>
						<p class="font-medium text-neutral-900 dark:text-neutral-100">Free plan</p>
						<p class="mt-0.5 text-sm text-neutral-500 dark:text-neutral-400">
							$10/month · Cancel anytime.
						</p>
					</div>
					<button
						onclick={upgradeToPremium}
						disabled={upgrading}
						class="inline-flex shrink-0 items-center gap-2 rounded-md bg-primary-600 px-4 py-2 text-sm font-semibold text-white shadow-sm transition hover:bg-primary-700 disabled:opacity-60"
					>
						{#if upgrading}
							<svg class="h-4 w-4 animate-spin" viewBox="0 0 24 24" fill="none">
								<circle
									class="opacity-25"
									cx="12"
									cy="12"
									r="10"
									stroke="currentColor"
									stroke-width="4"
								/>
								<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8z" />
							</svg>
							Redirecting…
						{:else}
							Upgrade to Premium
						{/if}
					</button>
				</div>
			{/if}
		</div>
	</div>

	<!-- Danger zone -->
	<div class="rounded-lg border border-red-200 bg-white dark:border-red-900/50 dark:bg-neutral-800">
		<div class="border-b border-red-200 px-5 py-3 dark:border-red-900/50">
			<h2 class="text-sm font-semibold tracking-wide text-red-600 uppercase dark:text-red-400">
				Danger zone
			</h2>
		</div>
		<div class="px-5 py-4">
			{#if confirmDelete}
				<p class="mb-3 text-sm text-neutral-700 dark:text-neutral-300">
					Are you sure? This action is permanent and cannot be undone.
				</p>
				<div class="flex gap-2">
					<button
						onclick={deleteAccount}
						disabled={deleting}
						class="inline-flex items-center gap-2 rounded-md bg-red-600 px-4 py-2 text-sm font-semibold text-white transition hover:bg-red-700 disabled:opacity-60"
					>
						{#if deleting}
							<svg class="h-4 w-4 animate-spin" viewBox="0 0 24 24" fill="none">
								<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4" />
								<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8z" />
							</svg>
							Deleting…
						{:else}
							Yes, delete my account
						{/if}
					</button>
					{#if !deleting}
						<button
							onclick={() => (confirmDelete = false)}
							class="rounded-md border border-neutral-300 px-4 py-2 text-sm font-medium text-neutral-700 transition hover:bg-neutral-50 dark:border-neutral-600 dark:text-neutral-300 dark:hover:bg-neutral-700"
						>
							Cancel
						</button>
					{/if}
				</div>
			{:else}
				<div class="flex items-center justify-between">
					<div>
						<p class="font-medium text-neutral-900 dark:text-neutral-100">Delete account</p>
						<p class="mt-0.5 text-sm text-neutral-500 dark:text-neutral-400">
							Permanently remove your account and all data.
						</p>
					</div>
					<button
						onclick={() => (confirmDelete = true)}
						class="shrink-0 rounded-md border border-red-300 px-4 py-2 text-sm font-semibold text-red-600 transition hover:bg-red-50 dark:border-red-800 dark:text-red-400 dark:hover:bg-red-900/20"
					>
						Delete account
					</button>
				</div>
			{/if}
		</div>
	</div>
</div>
