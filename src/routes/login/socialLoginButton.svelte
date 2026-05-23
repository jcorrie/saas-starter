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
	class="flex w-full items-center justify-center gap-3 rounded-lg border border-gray-200 bg-neutral-100 dark:bg-slate-700 px-6 py-3 font-medium transition-all duration-200 hover:bg-neutral-200 dark:hover:bg-slate-500 hover:border-gray-300 hover:shadow-md active:scale-95"
>
	<img src={icon} alt={title} class="h-5 w-5 object-contain" />
	<span class="whitespace-nowrap">{title}</span>
</button>
