<script lang="ts">
	import '../app.css';
	import { fly } from 'svelte/transition';
	import { sineInOut } from 'svelte/easing';
	import DarkThemeButton from '../components/DarkThemeButton.svelte';
	import LoginButton from './login/loginButton.svelte';

	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import Session from 'supertokens-web-js/recipe/session';
	let { children, data } = $props();

	let isOpen = $state(false);

	function toggleMenu() {
		isOpen = !isOpen;
	}
	const pages = [
		{ name: 'Home', path: '/' },
		{ name: 'Powerpoint', path: '/powerpoint_example' },
		{ name: 'Word', path: '/word_example' },
		{ name: 'Excel', path: '/excel_example' }
	];
	onMount(async () => {
		if (await Session.doesSessionExist()) {
			await goto('/');
		}
	});
</script>

{@render children()}
