import { browser } from '$app/environment';
import SuperTokens from 'supertokens-web-js';
import Session from 'supertokens-web-js/recipe/session';
import EmailPassword from 'supertokens-web-js/recipe/emailpassword';
import ThirdParty from 'supertokens-web-js/recipe/thirdparty';

import { PUBLIC_NODE_SERVER_URL } from '$env/static/public';
export const load = async () => {
	if (!browser) return { isLoggedIn: false };
	if (browser) {
		SuperTokens.init({
			appInfo: {
				apiDomain: PUBLIC_NODE_SERVER_URL,
				apiBasePath: '/api/auth',
				appName: 'spek'
			},
			recipeList: [
				ThirdParty.init({}),
				Session.init({
					tokenTransferMethod: 'header'
				}),
				EmailPassword.init()
			]
		});
	}
	const isLoggedIn: boolean = await Session.doesSessionExist();
	let userId: string | null = null;
	if (isLoggedIn) {
		userId = await Session.getUserId();
	}
	return {
		isLoggedIn: isLoggedIn,
		userId: userId
	};
};
