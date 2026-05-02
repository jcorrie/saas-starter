<script lang="ts">
	import { page } from '$app/state';
	console.log(page.data);
</script>

{page.data.userId}
{page.data.isLoggedIn}

<button>Log in</button>
