<script lang="ts">
	import type { Snippet } from 'svelte';
	import { cn } from '#lib/utils.js';

	let {
		children,
		toolbar,
		class: className
	}: {
		/** The main field, borderless. */
		children?: Snippet;
		/** A row of controls at the bottom of the card. */
		toolbar?: Snippet;
		class?: string;
	} = $props();
</script>

<div
	class={cn(
		'flex flex-col rounded-lg border border-input bg-background shadow-xs transition-[color,box-shadow] has-[input:focus-visible]:border-ring has-[input:focus-visible]:ring-3 has-[input:focus-visible]:ring-ring/25 has-[input[aria-invalid=true]]:border-destructive dark:bg-input/30',
		className
	)}
	data-slot="party-composer"
>
	{@render children?.()}
	{#if toolbar}
		<div class="flex min-w-0 items-center gap-1 ps-1 pe-1.5 pb-1.5">
			{@render toolbar()}
		</div>
	{/if}
</div>
