import supertokens from 'supertokens-node';
import Dashboard from 'supertokens-node/recipe/dashboard';
import Session from 'supertokens-node/recipe/session';
import EmailPassword from 'supertokens-node/recipe/emailpassword';
import ThirdParty from 'supertokens-node/recipe/thirdparty';
import Passwordless from 'supertokens-node/recipe/passwordless';
import { ST_CORE_URL, ST_API_KEY } from '$env/static/private';
import { PUBLIC_NODE_SERVER_URL } from '$env/static/public';

export function initSuperTokens() {
	supertokens.init({
		framework: 'custom',
		supertokens: { connectionURI: ST_CORE_URL, apiKey: ST_API_KEY },
		appInfo: {
			appName: 'spek',
			apiDomain: PUBLIC_NODE_SERVER_URL,
			websiteDomain: PUBLIC_NODE_SERVER_URL,
			apiBasePath: '/api/auth',
			websiteBasePath: '/'
		},
		recipeList: [
			Dashboard.init(),
			EmailPassword.init(),
			ThirdParty.init(),
			Passwordless.init({
				contactMethod: 'EMAIL',
				flowType: 'MAGIC_LINK'
			}),
			Session.init()
		]
	});
}
