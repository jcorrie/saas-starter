<script lang="ts">
	import { page } from '$app/state';
	import LogOut from './logOut.svelte';
	console.log(page.data);
	async function gotoLogin() {
		window.location.href = '/login';
	}
</script>

<div class="w-24 border-neutral-300 border rounded-sm px-4 justify-center items-center flex mx-2">
	{#if page.data.isLoggedIn}
		<LogOut />
	{:else}
		<button onclick={gotoLogin}>Log in</button>
	{/if}
</div>
