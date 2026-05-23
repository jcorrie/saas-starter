<script lang="ts">
	import Session from 'supertokens-web-js/recipe/session';

	async function logout() {
		await Session.signOut();
		window.location.href = '/login'; // or to wherever your logic page is
	}
</script>

<button onclick={logout}>Logout</button>
