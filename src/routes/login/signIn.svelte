<script lang="ts">
	import { signIn } from 'supertokens-web-js/recipe/emailpassword';
	let email: string = $state('');
	let password: string = $state('');

	async function signInClicked() {
		try {
			let response = await signIn({
				formFields: [
					{
						id: 'email',
						value: email
					},
					{
						id: 'password',
						value: password
					}
				]
			});

			if (response.status === 'FIELD_ERROR') {
				response.formFields.forEach((formField) => {
					if (formField.id === 'email') {
						// Email validation failed (for example incorrect email syntax).
						window.alert(formField.error);
					}
				});
			} else if (response.status === 'WRONG_CREDENTIALS_ERROR') {
				window.alert('Email password combination is incorrect.');
			} else if (response.status === 'SIGN_IN_NOT_ALLOWED') {
				// the reason string is a user friendly message
				// about what went wrong. It can also contain a support code which users
				// can tell you so you know why their sign in was not allowed.
				window.alert(response.reason);
			} else {
				// sign in successful. The session tokens are automatically handled by
				// the frontend SDK.
				window.location.href = '/';
			}
		} catch (err: unknown) {
			if ((err as { isSuperTokensGeneralError?: boolean }).isSuperTokensGeneralError === true) {
				// this may be a custom error message sent from the API by you.
				window.alert((err as Error).message);
			} else {
				window.alert('Oops! Something went wrong.');
			}
		}
	}
</script>

<button onclick={signInClicked}>Login</button>

<input class="dark:bg-neutral-700" bind:value={email} />
<input class="dark:bg-neutral-700" bind:value={password} type="password" />
