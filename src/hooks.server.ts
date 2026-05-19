import { initSuperTokens } from '$lib/server/supertokens';
import { handleAuthAPIRequest, getSessionForSSR } from 'supertokens-node/custom';
import { redirect, type Handle } from '@sveltejs/kit';

initSuperTokens();
const handleAuth = handleAuthAPIRequest();

const PUBLIC_PATHS = ['/login', '/auth/callback'];

export const handle: Handle = async ({ event, resolve }) => {
	if (event.url.pathname.startsWith('/api/auth')) {
		return handleAuth(event.request);
	}

	const isPublic = PUBLIC_PATHS.some((path) => event.url.pathname.startsWith(path));

	const { hasToken, accessTokenPayload } = await getSessionForSSR(event.request).catch(() => ({
		hasToken: false,
		accessTokenPayload: null
	}));

	event.locals.userId = hasToken && accessTokenPayload ? (accessTokenPayload.sub ?? null) : null;

	return resolve(event);
};
