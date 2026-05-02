export const load = ({ locals }) => {
	return {
		userId: locals.userId,
		isLoggedIn: locals.userId !== null
	};
};
