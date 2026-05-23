import { getAuthorisationURLWithQueryParamsAndSetState } from 'supertokens-web-js/recipe/thirdparty';
import { PUBLIC_FRONTEND_URL } from '$env/static/public';

export async function googleSignInClicked() {
	try {
		const authUrl = await getAuthorisationURLWithQueryParamsAndSetState({
			thirdPartyId: 'google',

			// This is where Google should redirect the user back after login or error.
			// This URL goes on the Google's dashboard as well.
			frontendRedirectURI: `${PUBLIC_FRONTEND_URL}/auth/callback/google`
		});

		// we redirect the user to google for auth.
		window.location.assign(authUrl);
	} catch (err: any) {
		if (err.isSuperTokensGeneralError === true) {
			// this may be a custom error message sent from the API by you.
			window.alert(err.message);
		} else {
			window.alert('Oops! Something went wrong.');
		}
	}
}

export async function githubSignInClicked() {
	try {
		const authUrl = await getAuthorisationURLWithQueryParamsAndSetState({
			thirdPartyId: 'github',

			// This is where Google should redirect the user back after login or error.
			// This URL goes on the Google's dashboard as well.
			frontendRedirectURI: `${PUBLIC_FRONTEND_URL}/auth/callback/github`
		});

		// we redirect the user to google for auth.
		window.location.assign(authUrl);
	} catch (err: any) {
		if (err.isSuperTokensGeneralError === true) {
			// this may be a custom error message sent from the API by you.
			window.alert(err.message);
		} else {
			window.alert('Oops! Something went wrong.');
		}
	}
}
