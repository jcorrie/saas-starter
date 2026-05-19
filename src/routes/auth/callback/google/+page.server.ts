// +page.server.ts

// +page.server.ts
import type { Actions } from './$types';
import supertokens from 'supertokens-node';
export const actions = {
	rollbackUser: async ({ request }) => {
		const data = await request.formData();
		const userId = data.get('userId') as string;
		await supertokens.deleteUser(userId);
		return { ok: true };
	}
} satisfies Actions;
