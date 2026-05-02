import { initSuperTokens } from '$lib/server/supertokens';
import { handleAuthAPIRequest, getSessionForSSR } from 'supertokens-node/custom';
import type { Handle } from '@sveltejs/kit';

initSuperTokens();
const handleAuth = handleAuthAPIRequest();

export const handle: Handle = async ({ event, resolve }) => {
	if (event.url.pathname.startsWith('/api/auth')) {
		return handleAuth(event.request);
	}

	const { accessTokenPayload, hasToken, error } = await getSessionForSSR(event.request);

	console.log('cookie header:', event.request.headers.get('cookie'));
	console.log('hasToken:', hasToken, 'error:', error?.message);
	console.log('payload:', accessTokenPayload);

	event.locals.userId = hasToken && accessTokenPayload ? (accessTokenPayload.sub ?? null) : null;
	event.locals.session = null;

	return resolve(event);
};
