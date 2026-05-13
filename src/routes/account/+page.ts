import type { PageLoad } from './$types';
import { Subscription, SubscriptionList } from '$lib/entities/subscription.svelte';

export const load: PageLoad = async ({ depends }) => {
	depends('subscriber:general');
	const subscriptions = await SubscriptionList.load();
	return { subscriptions };
};
