<script lang="ts">
	import { onMount } from 'svelte';
	import { handleOAuthCallback } from '$lib/oauth/handleOAuthCallback';
	import { UserType } from '$lib/entities/user.svelte';

	onMount(() => {
		handleOAuthCallback(UserType.GitHub);
	});
</script>

<div class="h-full w-full items-center justify-center">
	<p>Signing you in...</p>
</div>
