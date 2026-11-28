<script lang="ts">
	import CheckIcon from '@lucide/svelte/icons/check';
	import CopyIcon from '@lucide/svelte/icons/copy';
	import LinkIcon from '@lucide/svelte/icons/link';
	import QrCodeIcon from '@lucide/svelte/icons/qr-code';
	import ShareIcon from '@lucide/svelte/icons/share';
	import { onMount } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { m } from '#lib/paraglide/messages.js';
	import { cn } from '#lib/utils.js';
	import QrCode from './qr-code.svelte';

	let { url, class: className }: { url: string; class?: string } = $props();

	let copied = $state(false);
	let qrOpen = $state(false);
	let linkOpen = $state(false);
	let canShare = $state(false);
	let timer: ReturnType<typeof setTimeout> | undefined;

	onMount(() => {
		canShare = typeof navigator.share === 'function';
		return () => clearTimeout(timer);
	});

	// Without a secure context (plain-HTTP LAN) there is no Clipboard API.
	function copyLegacy(): boolean {
		const area = document.createElement('textarea');
		area.value = url;
		area.setAttribute('readonly', '');
		area.style.position = 'fixed';
		area.style.opacity = '0';
		document.body.append(area);
		area.select();
		try {
			return document.execCommand('copy');
		} catch {
			return false;
		} finally {
			area.remove();
		}
	}

	async function copy() {
		let done: boolean;
		if (navigator.clipboard?.writeText) {
			try {
				await navigator.clipboard.writeText(url);
				done = true;
			} catch {
				done = copyLegacy();
			}
		} else {
			done = copyLegacy();
		}
		if (!done) {
			linkOpen = true;
			return;
		}
		copied = true;
		toast.success(m.party_copied());
		clearTimeout(timer);
		timer = setTimeout(() => (copied = false), 2000);
	}

	async function share() {
		try {
			await navigator.share({ title: m.party_title(), url });
		} catch {
			// Dismissing the share sheet rejects as well.
		}
	}

	const label = $derived(copied ? m.party_copied() : m.party_invite());
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger>
		{#snippet child({ props })}
			<Button
				{...props}
				variant="ghost"
				size="icon-sm"
				class={cn(
					copied && 'text-emerald-600 hover:text-emerald-600 dark:text-emerald-400',
					className
				)}
				aria-label={label}
				title={label}
				data-url={url}
				data-copied={copied || undefined}
				data-testid="party-invite"
			>
				{#if copied}<CheckIcon />{:else}<LinkIcon />{/if}
			</Button>
		{/snippet}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-auto min-w-40 whitespace-nowrap">
		<DropdownMenu.Item onSelect={copy} data-testid="party-invite-copy">
			<CopyIcon />
			{m.party_copy()}
		</DropdownMenu.Item>
		<DropdownMenu.Item onSelect={() => (qrOpen = true)} data-testid="party-invite-qr">
			<QrCodeIcon />
			{m.party_qr()}
		</DropdownMenu.Item>
		{#if canShare}
			<DropdownMenu.Item onSelect={share} data-testid="party-invite-share">
				<ShareIcon />
				{m.party_share()}
			</DropdownMenu.Item>
		{/if}
	</DropdownMenu.Content>
</DropdownMenu.Root>

<Dialog.Root bind:open={qrOpen}>
	<Dialog.Content class="gap-4 sm:max-w-xs">
		<Dialog.Header>
			<Dialog.Title>{m.party_qr_title()}</Dialog.Title>
		</Dialog.Header>
		<QrCode value={url} label={m.party_qr()} class="mx-auto max-w-72" />
		<p class="truncate text-center font-mono text-xs text-muted-foreground" title={url}>
			{url}
		</p>
	</Dialog.Content>
</Dialog.Root>

<Dialog.Root bind:open={linkOpen}>
	<Dialog.Content class="gap-4 sm:max-w-md">
		<Dialog.Header>
			<Dialog.Title>{m.party_copy()}</Dialog.Title>
			<Dialog.Description>{m.party_share_prompt()}</Dialog.Description>
		</Dialog.Header>
		<Input
			readonly
			value={url}
			class="font-mono text-xs"
			aria-label={m.party_copy()}
			onfocus={(event) => event.currentTarget.select()}
			data-testid="party-invite-link"
		/>
	</Dialog.Content>
</Dialog.Root>
