<script lang="ts">
	interface Props {
		title: string;
		onClick: () => void;
		icon: string;
	}

	let { title, onClick, icon }: Props = $props();
</script>

<button
	onclick={onClick}
	class="flex w-full items-center justify-center gap-3 rounded-lg border border-gray-200 bg-white px-6 py-3 font-medium text-gray-700 transition-all duration-200 hover:bg-gray-50 hover:border-gray-300 hover:shadow-md active:scale-95"
>
	<img src={icon} alt={title} class="h-5 w-5 object-contain" />
	<span class="whitespace-nowrap">{title}</span>
</button>
