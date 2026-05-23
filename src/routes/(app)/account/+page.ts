import type { PageLoad } from './$types';
import { Subscription, SubscriptionList } from '$lib/entities/subscription.svelte';
import { User } from '$lib/entities/user.svelte';

export const ssr = false;

export const load: PageLoad = async ({ depends }) => {
	depends('subscriber:general');
	const subscriptions = await SubscriptionList.load();
	const currentUser = await User.getCurrent();
  console.log(currentUser);
	return { subscriptions, currentUser };
};
