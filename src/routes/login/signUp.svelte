<script lang="ts">
    // Module not used - will be signing up with socials only.
	import { signUp } from 'supertokens-web-js/recipe/emailpassword';
	import { User } from '$lib/entities/user.svelte';
	let email: string = $state('');
	let password: string = $state('');
	async function signUpClicked() {
		try {
			let userExists = await User.userExists(email);
			console.log(userExists);
			if (userExists) {
				return;
			}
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
						console.log(formField.error);
					} else if (formField.id === 'password') {
						// Password validation failed.
						// Maybe it didn't match the password strength
						console.log(formField.error);
					}
				});
			} else if (response.status === 'SIGN_UP_NOT_ALLOWED') {
				// the reason string is a user friendly message
				// about what went wrong. It can also contain a support code which users
				// can tell you so you know why their sign up was not allowed.
				console.log(response.reason);
			} else {
				await User.register(email);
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
