<script lang="ts">
	import SendHorizontalIcon from '@lucide/svelte/icons/send-horizontal';
	import { tick } from 'svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { formatNumber } from '#lib/format.js';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale } from '#lib/paraglide/runtime.js';
	import { REACTIONS, continues } from '#lib/together/chat.js';
	import {
		MAX_CHAT_LENGTH,
		type RoomChatMessage,
		type RoomReaction
	} from '#lib/together/connection.svelte.js';
	import { cn } from '#lib/utils.js';
	import PartyComposer from './party-composer.svelte';

	/** Within this distance of the bottom, new messages keep the chat scrolled down. */
	const STICK_PX = 80;
	/** The character count shows this close to the limit. */
	const COUNT_FROM = 50;

	let {
		messages,
		disabled = false,
		onsend,
		onreact,
		class: className
	}: {
		/** Oldest first. */
		messages: RoomChatMessage[];
		/** E.g. while not connected. */
		disabled?: boolean;
		onsend: (text: string) => void;
		onreact: (reaction: RoomReaction) => void;
		class?: string;
	} = $props();

	const locale = getLocale();
	const clock = new Intl.DateTimeFormat(locale, { hour: 'numeric', minute: '2-digit' });
	let root = $state<HTMLDivElement>();
	let text = $state('');
	let stick = true;
	const remaining = $derived(MAX_CHAT_LENGTH - [...text].length);

	/** The element that scrolls the chat: the panel body. */
	function scroller(): HTMLElement | null {
		let node = root?.parentElement ?? null;
		while (node) {
			if (/(auto|scroll)/.test(getComputedStyle(node).overflowY)) return node;
			node = node.parentElement;
		}
		return null;
	}

	$effect.pre(() => {
		void messages.length;
		const area = scroller();
		const own = messages.at(-1)?.own ?? false;
		stick = own || !area || area.scrollHeight - area.scrollTop - area.clientHeight < STICK_PX;
	});

	$effect(() => {
		void messages.length;
		if (!stick) return;
		void tick().then(() => {
			const area = scroller();
			if (area) area.scrollTop = area.scrollHeight;
		});
	});

	function submit(event: SubmitEvent) {
		event.preventDefault();
		const message = text.trim();
		if (!message || disabled) return;
		onsend(message);
		text = '';
	}
</script>

<div bind:this={root} class={cn('flex flex-col', className)} data-testid="party-chat">
	{#if messages.length === 0}
		<p class="py-2 text-sm text-muted-foreground">{m.party_chat_empty()}</p>
	{:else}
		<ol class="flex flex-col pb-3" aria-live="polite" aria-relevant="additions">
			{#each messages as message, index (message.id)}
				{@const joined = continues(messages[index - 1], message)}
				{@const next = messages[index + 1]}
				{@const joinedNext = next !== undefined && continues(message, next)}
				<li
					class={cn(
						'flex min-w-0 flex-col',
						message.own ? 'items-end' : 'items-start',
						joined ? 'mt-0.5' : index > 0 && 'mt-3'
					)}
					data-testid="party-chat-message"
					data-own={message.own ? '' : undefined}
				>
					{#if !joined}
						{#if message.own}
							<span class="sr-only">{message.name}</span>
						{:else}
							<p class="mb-1 flex max-w-full min-w-0 items-baseline gap-1.5 px-3 text-xs leading-4">
								<span class="truncate font-medium text-foreground">{message.name}</span>
								{#if message.is_owner}
									<span class="shrink-0 font-medium text-primary">{m.party_host()}</span>
								{/if}
							</p>
						{/if}
					{/if}
					<p
						class={cn(
							'max-w-[85%] rounded-2xl px-3 py-1.5 text-sm leading-5 text-pretty [overflow-wrap:anywhere]',
							message.own
								? 'bg-primary/15 text-foreground dark:bg-primary/25'
								: 'bg-sidebar-accent text-sidebar-accent-foreground',
							message.own
								? [joined && 'rounded-se-md', joinedNext && 'rounded-ee-md']
								: [joined && 'rounded-ss-md', joinedNext && 'rounded-es-md']
						)}
					>
						{message.text}
					</p>
					<!-- Once per group, under its last message. -->
					{#if !joinedNext}
						<time
							class="mt-1 px-3 text-[0.6875rem] leading-4 text-muted-foreground tabular-nums"
							datetime={new Date(message.sent_at).toISOString()}
						>
							{clock.format(message.sent_at)}
						</time>
					{/if}
				</li>
			{/each}
		</ol>
	{/if}
	<form class="sticky bottom-0 z-10 mt-auto bg-sidebar pt-2" onsubmit={submit}>
		<PartyComposer>
			<input
				bind:value={text}
				class="h-10 w-full min-w-0 rounded-lg bg-transparent px-3 text-base outline-none placeholder:text-muted-foreground md:text-sm"
				maxlength={MAX_CHAT_LENGTH}
				placeholder={m.party_chat_placeholder()}
				aria-label={m.party_chat_label()}
				autocomplete="off"
				enterkeyhint="send"
				data-testid="party-chat-input"
			/>
			{#snippet toolbar()}
				<div class="flex min-w-0 items-center" role="group" aria-label={m.party_reactions()}>
					{#each REACTIONS as reaction (reaction.id)}
						<Button
							variant="ghost"
							size="icon-sm"
							class="text-base"
							aria-label={reaction.label()}
							title={reaction.label()}
							{disabled}
							onclick={() => onreact(reaction.id)}
							data-testid="party-react-{reaction.id}"
						>
							<span aria-hidden="true">{reaction.emoji}</span>
						</Button>
					{/each}
				</div>
				{#if remaining <= COUNT_FROM}
					<span class="ms-auto text-xs text-muted-foreground tabular-nums" aria-live="polite">
						{formatNumber(remaining, locale)}
					</span>
				{/if}
				<Button
					type="submit"
					size="icon-sm"
					class={cn('shrink-0 rounded-lg', remaining > COUNT_FROM && 'ms-auto')}
					disabled={disabled || !text.trim()}
					aria-label={m.party_chat_send()}
					title={m.party_chat_send()}
					data-testid="party-chat-send"
				>
					<SendHorizontalIcon />
				</Button>
			{/snippet}
		</PartyComposer>
	</form>
</div>
