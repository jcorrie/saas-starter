import type { RequestEvent } from '@sveltejs/kit';
import supertokens from 'supertokens-node';

export async function rollbackUserAction({ request }: RequestEvent) {
	const data = await request.formData();
	const userId = data.get('userId') as string;
	await supertokens.deleteUser(userId);
	return { ok: true };
}
