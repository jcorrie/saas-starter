import { initSuperTokens } from '$lib/server/supertokens';
import { handleAuthAPIRequest, getSessionForSSR } from 'supertokens-node/custom';
import type { Handle } from '@sveltejs/kit';

initSuperTokens();
const handleAuth = handleAuthAPIRequest();

export const handle: Handle = async ({ event, resolve }) => {
	if (event.url.pathname.startsWith('/api/auth')) {
		return handleAuth(event.request);
	}

	const { hasToken, accessTokenPayload } = await getSessionForSSR(event.request);
	event.locals.userId = hasToken && accessTokenPayload ? (accessTokenPayload.sub ?? null) : null;

	return resolve(event);
};
