<script module lang="ts">
	import { defineMeta } from '@storybook/addon-svelte-csf';
	import {
		mockChat,
		mockFloating,
		mockParticipants,
		mockRoomCurrent,
		mockRoomQueue
	} from '#lib/mocks/together.js';
	import { mockVideos } from '#lib/mocks/videos.js';
	import ShuffleIcon from '@lucide/svelte/icons/shuffle';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import { m } from '#lib/paraglide/messages.js';
	import JoinForm from './join-form.svelte';
	import PartyAdd from './party-add.svelte';
	import PartyLibrary from './party-library.svelte';
	import PartyChat from './party-chat.svelte';
	import PartyElsewhere from './party-elsewhere.svelte';
	import PartyHistory from './party-history.svelte';
	import PartyMembers from './party-members.svelte';
	import PartyNowPlaying from './party-now-playing.svelte';
	import PartyPick from './party-pick.svelte';
	import PartyQueue from './party-queue.svelte';
	import PartyReactions from './party-reactions.svelte';
	import PartyStatus from './party-status.svelte';
	import PartyUpNext from './party-up-next.svelte';
	import ShareButton from './share-button.svelte';
	import SyncReadout from './sync-readout.svelte';

	const { Story } = defineMeta({
		title: 'Together/PartyQueue',
		component: PartyQueue,
		args: { queue: mockRoomQueue }
	});
</script>

<script lang="ts">
	let queue = $state(mockRoomQueue);
	let queued = $state<'added' | null>(null);
	let autoplay = $state(true);
</script>

<Story name="Queue" asChild>
	<div class="max-w-sm bg-sidebar px-4 py-2">
		<PartyQueue
			{queue}
			onremove={(entry) => (queue = queue.filter((e) => e.id !== entry.id))}
			onmove={(entry, to) => {
				const rest = queue.filter((e) => e.id !== entry.id);
				queue = [...rest.slice(0, to), entry, ...rest.slice(to)];
			}}
		/>
	</div>
</Story>

{#snippet composerTools()}
	<PartyLibrary queued={new Set()} onadd={() => {}} onaddmany={() => {}} />
	<Button
		variant="ghost"
		size="icon-sm"
		class="ms-auto text-muted-foreground"
		aria-label={m.party_shuffle()}
	>
		<ShuffleIcon />
	</Button>
	<label class="flex h-8 items-center gap-2 ps-2 text-sm font-medium text-muted-foreground">
		{m.party_autoplay()}
		<Switch size="sm" bind:checked={autoplay} />
	</label>
{/snippet}

<Story name="Queue composer" asChild>
	<div class="max-w-sm bg-sidebar p-4">
		<PartyAdd queued={new Set()} onadd={() => {}} toolbar={composerTools} />
	</div>
</Story>

<Story name="Queue composer without controls" asChild>
	<div class="max-w-sm bg-sidebar p-4">
		<PartyAdd queued={new Set()} onadd={() => {}} />
	</div>
</Story>

<Story name="Queue as member" asChild>
	<div class="max-w-sm bg-sidebar px-4 py-2">
		<PartyQueue queue={mockRoomQueue} onremove={() => {}} canRemove={(entry) => entry.own} />
	</div>
</Story>

<Story name="Chat" asChild>
	<div class="max-w-sm bg-sidebar p-4">
		<PartyChat messages={mockChat} onsend={() => {}} onreact={() => {}} />
	</div>
</Story>

<Story name="Chat empty" asChild>
	<div class="max-w-sm bg-sidebar p-4">
		<PartyChat messages={[]} onsend={() => {}} onreact={() => {}} />
	</div>
</Story>

<Story name="Reactions" asChild>
	<div class="relative aspect-video max-w-xl rounded-xl bg-zinc-800">
		<PartyReactions reactions={mockFloating} class="rounded-xl" />
	</div>
</Story>

<Story name="Queue empty" asChild>
	<div class="max-w-sm bg-sidebar px-4 py-2">
		<PartyQueue queue={[]} />
	</div>
</Story>

<Story name="History" asChild>
	<div class="max-w-sm bg-sidebar px-4 py-2">
		<PartyHistory
			history={mockRoomQueue}
			queued={new Set([mockRoomQueue[0].video.id])}
			onplay={() => {}}
			onqueue={() => {}}
		/>
	</div>
</Story>

<Story name="Pick to queue" asChild>
	<div class="flex max-w-xs flex-col">
		{#each mockVideos.slice(0, 3) as video, i (video.id)}
			<PartyPick {video} queued={i === 1} onpick={() => {}} />
		{/each}
	</div>
</Story>

<Story name="Now playing" asChild>
	<div class="max-w-sm bg-sidebar p-4">
		<PartyNowPlaying current={mockRoomCurrent} />
	</div>
</Story>

<Story name="Now playing with progress" asChild>
	<div class="max-w-sm bg-sidebar p-4">
		<PartyNowPlaying
			current={mockRoomCurrent}
			playback={{ playing: false, position: 83, positionAt: 0 }}
		/>
	</div>
</Story>

<Story name="Up next" asChild>
	<div class="max-w-sm bg-sidebar p-4">
		<PartyUpNext video={mockRoomQueue[0].video} />
	</div>
</Story>

<Story name="Nothing playing" asChild>
	<div class="max-w-sm bg-sidebar p-4">
		<PartyNowPlaying current={null} />
	</div>
</Story>

<Story name="Viewers as host" asChild>
	<div class="max-w-sm bg-sidebar px-4 py-2">
		<PartyMembers participants={mockParticipants} meId="p-mara" canKick onkick={() => {}} />
	</div>
</Story>

<Story name="Viewers as guest" asChild>
	<div class="max-w-sm bg-sidebar px-4 py-2">
		<PartyMembers participants={mockParticipants} meId="p-grace" />
	</div>
</Story>

<Story name="Connection status" asChild>
	<div class="flex flex-wrap gap-2">
		<PartyStatus status="connecting" />
		<PartyStatus status="open" />
		<PartyStatus status="reconnecting" />
	</div>
</Story>

<Story name="Join form" asChild>
	<JoinForm owner="mara" name="Grace" onjoin={() => {}} />
</Story>

<Story name="Share button" asChild>
	<ShareButton url="https://tube.example/party/Qm9vbS1vbmUtMTIzNDU2Nw" />
</Story>

<Story name="Party plays another video" asChild>
	<div class="max-w-2xl">
		<PartyElsewhere
			poster={mockVideos[1].thumbnailUrl}
			playing={mockVideos[0].title}
			{queued}
			onplaynow={() => {}}
			onqueue={() => (queued = 'added')}
		/>
	</div>
</Story>

<Story name="Party video already queued" asChild>
	<div class="max-w-2xl">
		<PartyElsewhere
			poster={mockVideos[1].thumbnailUrl}
			playing={mockVideos[0].title}
			queued="already"
			onplaynow={() => {}}
			onqueue={() => {}}
		/>
	</div>
</Story>

<Story name="Party plays nothing yet" asChild>
	<div class="max-w-2xl">
		<PartyElsewhere poster={mockVideos[1].thumbnailUrl} />
	</div>
</Story>

<Story name="Sync readout" asChild>
	<div class="relative aspect-video max-w-xl rounded-xl bg-zinc-800">
		<SyncReadout
			stats={{
				offset: -12.4,
				rtt: 3.1,
				drift: 6.8,
				rate: 1,
				lead: 0.42,
				rateCost: 0.02,
				state: 'locked'
			}}
			class="absolute start-2 top-2"
		/>
	</div>
</Story>
