import { goto, invalidateAll } from '$app/navigation';
import { signInAndUp } from 'supertokens-web-js/recipe/thirdparty';
import Session from 'supertokens-web-js/recipe/session';
import { User } from '$lib/entities/user.svelte';
import type { UserType } from '$lib/entities/user.svelte';

export async function handleOAuthCallback(userType: UserType) {
	try {
		console.log('🔵 signInAndUp starting...');
		const result = await signInAndUp();
		console.log('🔵 signInAndUp result:', result);

		if (result.status === 'OK') {
			console.log('✅ OAuth status OK');
			console.log('🔵 createdNewRecipeUser:', result.createdNewRecipeUser);
			console.log('🔵 user.id:', result.user.id);
			console.log('🔵 user.emails:', result.user.emails);

			if (result.createdNewRecipeUser) {
				console.log('📝 New user detected, checking if user exists in DB...');
				const oauth_id = result.user.id;
				const userExists = await User.userExists(oauth_id);
				console.log('🔵 User exists in DB:', userExists);

				if (userExists) {
					console.log('👤 User already exists in DB, redirecting to /');
					await invalidateAll();
					goto('/');
				} else {
					const user_email = result.user.emails[0];
					const registerNewUserResult = await User.register(user_email, userType);
					console.log('🔵 User.register result:', registerNewUserResult);

					if (registerNewUserResult.ok) {
						console.log('✅ Registration OK, redirecting to /');
						await invalidateAll();
						goto('/');
					} else {
						console.log('❌ Registration failed:', registerNewUserResult.error);
						await Session.signOut();
						await fetch('?/rollbackUser', {
							method: 'POST',
							body: new URLSearchParams({ userId: result.user.id })
						});
						goto('/login');
					}
				}
			} else {
				console.log('👤 Existing user, redirecting to /');
				await invalidateAll();
				goto('/');
			}
		} else {
			console.error('❌ OAuth status not OK:', result);
		}
	} catch (err) {
		console.error('❌ Error in OAuth callback:', err);
	}
}
