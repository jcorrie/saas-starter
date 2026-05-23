import { PUBLIC_BACKEND_URL } from '$env/static/public';
import type { SubmissionResult } from '$lib/validation';
import { browser } from '$app/environment';

export enum UserType {
	Google = 'Google',
	GitHub = 'GitHub'
}
// User entity - corresponds to the backend User model
export class User {
	id: number | null;
	email: string;
	name: string | null;
	email_verified: boolean;
	oauth_id: string | null;
	pid: string | null;
	api_key: string | null;
	created_at: string | null;
	updated_at: string | null;
	email_verification_token: string | null;
	magic_link_token: string | null;
	reset_token: string | null;
	email_verification_expires_at: string | null;
	magic_link_expires_at: string | null;
	reset_token_expires_at: string | null;

	constructor(
		email: string = '',
		name: string | null = null,
		oauth_id: string | null = null,
		pid: string | null = null,
		api_key: string | null = null,
		id: number | null = null,
		created_at: string | null = null,
		updated_at: string | null = null,
		email_verified: boolean = false
	) {
		this.email = email;
		this.name = name;
		this.oauth_id = oauth_id;
		this.pid = pid;
		this.api_key = api_key;
		this.id = id;
		this.created_at = created_at;
		this.updated_at = updated_at;
		this.email_verified = email_verified;
	}

	// In user.svelte.ts
	static async getCurrent(): Promise<User> {
		try {
			const Session = await import('supertokens-web-js/recipe/session');
			const sessionExists: boolean = await Session.doesSessionExist();
			if (!sessionExists) {
				throw new Error('No session data exists.');
			}
			const token = await Session.getAccessToken();

			const response = await fetch(`${PUBLIC_BACKEND_URL}/api/auth/current`, {
				headers: {
					Authorization: `Bearer ${token}`
				},
				credentials: 'omit'
			});
			if (!response.ok) throw new Error(`Failed to fetch current user: ${response.statusText}`);
			const data = await response.json();
			return data;
		} catch (error) {
			throw new Error(error instanceof Error ? error.message : 'Error fetching current user.');
		}
	}

	static async userExists(oauth_id: string): Promise<boolean> {
		try {
			const response = await fetch(
				`${PUBLIC_BACKEND_URL}/api/auth/user_exists?oauth_id=${oauth_id}`,
				{
					credentials: 'omit'
				}
			);
			const data = await response.json();
			return data;
		} catch (error) {
			throw new Error(
				error instanceof Error ? error.message : 'Error checking whether user exists.'
			);
		}
	}

	static async register(email: string, userType: UserType): Promise<SubmissionResult> {
		const session = await import('supertokens-web-js/recipe/session');
		const userExists = await User.userExists(email);
		if (userExists) {
			return { ok: false, error: 'User already exists.' };
		}
		const token = await session.getAccessToken();
		try {
			const response = await fetch(`${PUBLIC_BACKEND_URL}/api/auth/register`, {
				method: 'POST',
				credentials: 'omit',
				headers: {
					'Content-Type': 'application/json',
					Authorization: `Bearer ${token}`
				},
				body: JSON.stringify({
					email,
					name: email,
					user_type: userType.toString()
				})
			});

			if (!response.ok) throw new Error(`Failed to register user: ${response.statusText}`);
			const data = await response.json();
			return { ok: true, data };
		} catch (error) {
			return { ok: false, error: error instanceof Error ? error.message : 'Unknown error' };
		}
	}

	// Load user by ID
	static async loadById(id: number): Promise<User | null> {
		if (!browser) return null;
		try {
			const response = await fetch(`${PUBLIC_BACKEND_URL}/api/auth/users/${id}`);
			if (!response.ok) throw new Error(`Failed to fetch user: ${response.statusText}`);
			const data = await response.json();
			if (data.user) {
				return new User(
					data.user.email,
					data.user.name,
					data.user.oauth_id,
					data.user.pid,
					data.user.api_key,
					data.user.id,
					data.user.created_at,
					data.user.updated_at,
					data.user.email_verified
				);
			}
			return null;
		} catch (error) {
			console.error('Error fetching user by ID:', error);
			return null;
		}
	}

	// Load user by OAuth ID
	static async loadByOAuthId(oauthId: string): Promise<User | null> {
		if (!browser) return null;
		try {
			const response = await fetch(
				`${PUBLIC_BACKEND_URL}/api/auth/users?oauth_id=${encodeURIComponent(oauthId)}`
			);
			if (!response.ok) throw new Error(`Failed to fetch user: ${response.statusText}`);
			const data = await response.json();
			if (data.user) {
				return new User(
					data.user.email,
					data.user.name,
					data.user.oauth_id,
					data.user.pid,
					data.user.api_key,
					data.user.id,
					data.user.created_at,
					data.user.updated_at,
					data.user.email_verified
				);
			}
			return null;
		} catch (error) {
			console.error('Error fetching user by OAuth ID:', error);
			return null;
		}
	}
}
