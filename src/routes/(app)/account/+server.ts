import { json, error } from '@sveltejs/kit';
import { deleteUser } from 'supertokens-node';
import { PUBLIC_BACKEND_URL } from '$env/static/public';
import type { RequestHandler } from './$types';

function subFromBearer(authHeader: string | null): string | null {
	if (!authHeader?.startsWith('Bearer ')) return null;
	try {
		const payload = JSON.parse(
			Buffer.from(authHeader.slice(7).split('.')[1], 'base64url').toString()
		);
		return payload.sub ?? null;
	} catch {
		return null;
	}
}

export const DELETE: RequestHandler = async ({ request }) => {
	const authHeader = request.headers.get('Authorization');
	const userId = subFromBearer(authHeader);
	if (!userId) error(401, 'Unauthorized');

	const backendRes = await fetch(`${PUBLIC_BACKEND_URL}/api/auth`, {
		method: 'DELETE',
		headers: {
			'Content-Type': 'application/json',
			Authorization: authHeader!
		}
	});

	if (!backendRes.ok) error(502, 'Failed to delete user from database');

	await deleteUser(userId);

	return json({ ok: true });
};

export const POST: RequestHandler = async ({ request }) => {
	const authHeader = request.headers.get('Authorization');
	if (!authHeader) error(401, 'Unauthorized');

	const body = await request.json();

	if (body.action === 'checkout') {
		const backendRes = await fetch(`${PUBLIC_BACKEND_URL}/api/subscriptions/checkout`, {
			method: 'POST',
			headers: { Authorization: authHeader }
		});
		if (!backendRes.ok) error(502, 'Failed to create checkout session');
		return json(await backendRes.json());
	}

	if (body.action === 'cancel') {
		const backendRes = await fetch(`${PUBLIC_BACKEND_URL}/api/subscriptions/cancel`, {
			method: 'POST',
			headers: { Authorization: authHeader }
		});
		if (!backendRes.ok) error(502, 'Failed to cancel subscription');
		return json({ ok: true });
	}

	if (body.action === 'reactivate') {
		const backendRes = await fetch(`${PUBLIC_BACKEND_URL}/api/subscriptions/reactivate`, {
			method: 'POST',
			headers: { Authorization: authHeader }
		});
		if (!backendRes.ok) error(502, 'Failed to reactivate subscription');
		return json({ ok: true });
	}

	error(400, 'Unknown action');
};
