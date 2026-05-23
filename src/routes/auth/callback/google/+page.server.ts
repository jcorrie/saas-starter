import type { Actions } from './$types';
import { rollbackUserAction } from '$lib/oauth/rollbackUser';

export const actions = {
	rollbackUser: rollbackUserAction
} satisfies Actions;
