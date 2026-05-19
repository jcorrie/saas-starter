<script lang="ts">
	import { googleSignInClicked } from './socials';
	import SocialLoginButton from './socialLoginButton.svelte';
</script>

<h1>Login to app.</h1>
<div>
	<SocialLoginButton
		title="Google"
		onClick={googleSignInClicked}
		icon="/assets/social/google-color.svg"
	/>
</div>
