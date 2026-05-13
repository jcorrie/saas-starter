<script lang="ts">
	import type { PageProps } from './$types';
	let { data }: PageProps = $props();
	import { Subscription } from '$lib/entities/subscription.svelte';

	// React to data changes from invalidation
	let subscriptions: Subscription[] = $derived(data.subscriptions);
</script>

<!-- Dropdown toggle button -->

<div class="flex w-full items-center justify-center">
	<div class="flex w-full max-w-[90%] flex-col items-center md:max-w-[80%]">
		{#each subscriptions as subscription, i (i)}
			{#key subscription.id}
				subscription.user_id
			{/key}
		{/each}
	</div>
</div>
