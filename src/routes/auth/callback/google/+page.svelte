<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { signInAndUp } from 'supertokens-web-js/recipe/thirdparty';
	import Session from 'supertokens-web-js/recipe/session';
	import { User } from '$lib/entities/user.svelte';
	import { UserType } from '$lib/entities/user.svelte';

	onMount(async () => {
		try {
			const result = await signInAndUp();
			if (result.status === 'OK') {
				const isLoggedIn = await Session.doesSessionExist();
				if (isLoggedIn) {
					const registerNewUserResult = await User.register(
						result.user.emails?.[0],
						UserType.Google
					);
					if (registerNewUserResult.ok) {
						goto('/');
					} else {
						await Session.signOut();
						await fetch('?/rollbackUser', {
							method: 'POST',
							body: new URLSearchParams({ userId: result.user.id })
						});
						goto('/login');
					}
				}
				return;
			}
			console.error(result);
		} catch (err) {
			console.error(err);
		}
	});
</script>

<p>Signing you in...</p>
