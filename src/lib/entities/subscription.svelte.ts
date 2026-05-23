import { PUBLIC_BACKEND_URL } from '$env/static/public';
import type { SubmissionResult } from '$lib/validation';
import { browser } from '$app/environment';

export class SubscriptionList {
	subscriptions: Subscription[];

	constructor(subscriptions: Subscription[]) {
		this.subscriptions = subscriptions;
	}

	static async load(): Promise<Subscription[]> {
		if (!browser) return [];
		try {
			const Session = await import('supertokens-web-js/recipe/session');
			const token = await Session.getAccessToken();
			const response = await fetch(`${PUBLIC_BACKEND_URL}/api/subscriptions`, {
				headers: { Authorization: `Bearer ${token}` },
				credentials: 'omit'
			});
			if (!response.ok) throw new Error(`Failed to fetch: ${response.statusText}`);
			const json = await response.json();
			return json.map((item: SubscriptionInput) => Subscription.fromJson(item));
		} catch (error) {
			console.error('Error fetching subscriptions:', error);
			return [];
		}
	}
}

export interface SubscriptionInput {
	subscription_type: string;
	expiry_date: string | null;
	has_been_cancelled: boolean;
	user_id: number | null;
	id: number | null;
	created_at: string | null;
	updated_at: string | null;
}

export class Subscription {
	created_at: string | null;
	updated_at: string | null;
	id: number | null;
	subscription_type: string;
	expiry_date: string | null;
	has_been_cancelled: boolean;
	user_id: number | null;

	constructor(
		subscription_type: string = '',
		expiry_date: string | null = null,
		has_been_cancelled: boolean = false,
		user_id: number | null = null,
		id: number | null = null,
		created_at: string | null = null,
		updated_at: string | null = null
	) {
		this.id = id;
		this.created_at = created_at;
		this.updated_at = updated_at;
		this.subscription_type = subscription_type;
		this.expiry_date = expiry_date;
		this.has_been_cancelled = has_been_cancelled;
		this.user_id = user_id;
	}

	static fromJson(item: SubscriptionInput): Subscription {
		return new Subscription(
			item.subscription_type,
			item.expiry_date,
			item.has_been_cancelled,
			item.user_id,
			item.id,
			item.created_at,
			item.updated_at
		);
	}

	async save(): Promise<SubmissionResult> {
		return this.id ? this.update() : this.create();
	}

	async create(): Promise<SubmissionResult> {
		try {
			const response = await fetch(`${PUBLIC_BACKEND_URL}/api/subscriptions`, {
				method: 'POST',
				credentials: 'omit',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					subscription_type: this.subscription_type,
					expiry_date: this.expiry_date,
					user_id: this.user_id
				})
			});
			if (!response.ok) throw new Error(`Failed to create subscription: ${response.statusText}`);
			const data = await response.json();
			this.id = data.id;
			this.created_at = data.created_at;
			this.updated_at = data.updated_at;
			return { ok: true, data };
		} catch (error) {
			console.error('Error creating subscription:', error);
			return { ok: false, error: error instanceof Error ? error.message : 'Unknown error' };
		}
	}

	async update(): Promise<SubmissionResult> {
		try {
			const response = await fetch(`${PUBLIC_BACKEND_URL}/api/subscriptions/${this.id}`, {
				method: 'PUT',
				credentials: 'omit',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					subscription_type: this.subscription_type,
					expiry_date: this.expiry_date
				})
			});
			if (!response.ok) throw new Error(`Failed to update subscription: ${response.statusText}`);
			const data = await response.json();
			this.updated_at = data.updated_at;
			return { ok: true, data };
		} catch (error) {
			console.error('Error updating subscription:', error);
			return { ok: false, error: error instanceof Error ? error.message : 'Unknown error' };
		}
	}

	async delete(): Promise<SubmissionResult> {
		try {
			const response = await fetch(`${PUBLIC_BACKEND_URL}/api/subscriptions/${this.id}`, {
				method: 'DELETE'
			});
			if (!response.ok) throw new Error(`Failed to delete subscription: ${response.statusText}`);
			return { ok: true, data: null };
		} catch (error) {
			console.error('Error deleting subscription:', error);
			return { ok: false, error: error instanceof Error ? error.message : 'Unknown error' };
		}
	}
}
