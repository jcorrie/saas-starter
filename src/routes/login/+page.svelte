<script lang="ts">
	import { googleSignInClicked, githubSignInClicked } from './socials';
	import SocialLoginButton from './socialLoginButton.svelte';
</script>

<div class="flex justify-center items-center min-h-screen">
	<div
		class="dark:bg-slate-800 flex flex-col border-neutral-500 dark:border-neutral-700 border-2 rounded-lg p-8 w-full max-w-sm mx-6 min-h-64"
	>
		<h1 class="justify-center text-center my-2">Login to app.</h1>
		<div class="flex flex-col gap-2 mt-auto">
			<SocialLoginButton
				title="Google"
				onClick={googleSignInClicked}
				icon="/assets/social/google-color.svg"
			/>
			<SocialLoginButton
				title="Github"
				onClick={githubSignInClicked}
				icon="/assets/social/github.svg"
			/>
		</div>
	</div>
</div>
