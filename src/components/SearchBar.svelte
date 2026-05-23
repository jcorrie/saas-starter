<script lang="ts">
	let {
		placeholderText,
		searchFunction,
		isLoading,
		searchText = $bindable()
	}: {
		placeholderText: string;
		searchFunction: () => Promise<any>;
		isLoading: boolean;
		searchText: string;
	} = $props();

</script>

<input
	type="search"
	placeholder={placeholderText}
	class="border border-neutral-600 focus:ring-neutral-800 focus:ring-1 text-neutral-700 transition duration-300 py-2 px-4 w-full w-full rounded-sm"
	onkeydown={(e) => e.key === 'Enter' && searchFunction()}
	bind:value={searchText}
/>
