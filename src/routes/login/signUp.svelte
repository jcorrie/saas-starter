<script lang="ts">
	import { signUp } from 'supertokens-web-js/recipe/emailpassword';
	let email: string = $state('');
	let password: string = $state('');
	async function signUpClicked() {
		try {
			let response = await signUp({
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
				// one of the input formFields failed validation
				response.formFields.forEach((formField) => {
					if (formField.id === 'email') {
						// Email validation failed (for example incorrect email syntax),
						// or the email is not unique.
						window.alert(formField.error);
					} else if (formField.id === 'password') {
						// Password validation failed.
						// Maybe it didn't match the password strength
						window.alert(formField.error);
					}
				});
			} else if (response.status === 'SIGN_UP_NOT_ALLOWED') {
				// the reason string is a user friendly message
				// about what went wrong. It can also contain a support code which users
				// can tell you so you know why their sign up was not allowed.
				window.alert(response.reason);
			} else {
				// sign up successful. The session tokens are automatically handled by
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

<button onclick={signUpClicked}> Sign up </button>

<input class="dark:bg-neutral-800" bind:value={email} />
<input class="dark:bg-neutral-800" bind:value={password} type="password" />
