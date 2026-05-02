import supertokens from 'supertokens-node';
import Session from 'supertokens-node/recipe/session';
import EmailPassword from 'supertokens-node/recipe/emailpassword';
import { ST_CORE_URL } from '$env/static/private';
import { PUBLIC_NODE_SERVER_URL } from '$env/static/public';

export function initSuperTokens() {
	supertokens.init({
		framework: 'custom', // not "express"
		supertokens: {
			connectionURI: ST_CORE_URL
		},
		appInfo: {
			appName: 'spek',
			apiDomain: PUBLIC_NODE_SERVER_URL,
			websiteDomain: PUBLIC_NODE_SERVER_URL,
			apiBasePath: '/api/auth',
			websiteBasePath: '/'
		},
		recipeList: [EmailPassword.init(), Session.init()]
	});
}
