import supertokens from 'supertokens-node';
import Dashboard from 'supertokens-node/recipe/dashboard';
import Session from 'supertokens-node/recipe/session';
import EmailPassword from 'supertokens-node/recipe/emailpassword';
import ThirdParty from 'supertokens-node/recipe/thirdparty';
import Passwordless from 'supertokens-node/recipe/passwordless';
import { ST_CORE_URL, ST_API_KEY } from '$env/static/private';
import { PUBLIC_NODE_SERVER_URL } from '$env/static/public';
import { OAUTH_GCP_ID, OAUTH_GCP_SECRET, OAUTH_GITHUB_SECRET, OAUTH_GITHUB_ID } from '$env/static/private';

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
			ThirdParty.init({
				signInAndUpFeature: {
					// We have provided you with development keys which you can use for testing.
					// IMPORTANT: Please replace them with your own OAuth keys for production use.
					providers: [
						{
							config: {
								thirdPartyId: 'google',
								clients: [
									{
										clientId: OAUTH_GCP_ID,
										clientSecret: OAUTH_GCP_SECRET
									}
								]
							}
						},
						{
							config: {
								thirdPartyId: 'github',
								clients: [
									{
										clientId: OAUTH_GITHUB_ID,
										clientSecret: OAUTH_GITHUB_SECRET
									}
								]
							}
						},
						{
							config: {
								thirdPartyId: 'apple',
								clients: [
									{
										clientId: '4398792-io.supertokens.example.service',
										additionalConfig: {
											keyId: '7M48Y4RYDL',
											privateKey:
												'-----BEGIN PRIVATE KEY-----\nMIGTAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBHkwdwIBAQQgu8gXs+XYkqXD6Ala9Sf/iJXzhbwcoG5dMh1OonpdJUmgCgYIKoZIzj0DAQehRANCAASfrvlFbFCYqn3I2zeknYXLwtH30JuOKestDbSfZYxZNMqhF/OzdZFTV0zc5u5s3eN+oCWbnvl0hM+9IW0UlkdA\n-----END PRIVATE KEY-----',
											teamId: 'YWQCXGJRJL'
										}
									}
								]
							}
						}
					]
				}
			}),
			Passwordless.init({
				contactMethod: 'EMAIL',
				flowType: 'MAGIC_LINK'
			}),
			Session.init()
		]
	});
}
