// See https://svelte.dev/docs/kit/types#app.d.ts
// for information about these interfaces
declare global {
	namespace App {
		// interface Error {}
		interface PageData {
			userId: string | null;
			isLoggedIn: boolean;
		}
		// interface PageState {}
		// interface Platform {}
		interface Locals {
			session: import('supertokens-node/recipe/session').SessionContainer | null;
			userId: string | null;
		}
	}
}

export {};
