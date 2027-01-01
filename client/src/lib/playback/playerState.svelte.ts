import { PUBLIC_DEV_BASE_URL } from '$app/env/public';
import type { TrackRes } from '#lib/api/types.js';
import {
	advance,
	contextIndex,
	currentTrack,
	enqueue,
	initialPlayback,
	moveItem,
	previous,
	removeItem,
	selectContext,
	toggleOrder,
	type Playback,
	type PlayMode
} from './playback.js';

export type { PlayMode, QueueItem } from './playback.js';

let playback = $state.raw<Playback>(initialPlayback);
let volume = $state(100);
let muted = $state(false);
let paused = $state(true);
let currTime = $state(0);

export const playerState = {
	get tracks() {
		return playback.tracks;
	},
	get queue() {
		return playback.queue;
	},
	get currentTrack() {
		return currentTrack(playback);
	},
	get currentTrackIdx() {
		return contextIndex(playback);
	},
	get source() {
		return playback.queuedTrack ? 'queue' : playback.position >= 0 ? 'context' : null;
	},
	get shuffleOrder() {
		return playback.shuffleOrder;
	},
	get shufflePosition() {
		return playback.shuffleOrder ? playback.position : -1;
	},
	get playMode() {
		return playback.playMode;
	},
	get volume() {
		return volume;
	},
	get muted() {
		return muted;
	},
	get paused() {
		return paused;
	},
	get currTime() {
		return currTime;
	}
};

export type PlayerState = typeof playerState;

let audio: HTMLAudioElement | null = null;
let request = 0;
let entryId = 0;

export function initializeAudioPlayer() {
	if (audio) return;
	const player = new Audio();
	audio = player;
	player.volume = volume / 100;
	player.muted = muted;
	player.addEventListener('timeupdate', () => {
		if (playerState.currentTrack) currTime = player.currentTime;
	});
	player.addEventListener('ended', () => {
		if (player.ended) start(advance(playback, 'ended'));
	});
	player.addEventListener('error', () => {
		if (player.error) paused = true;
	});
}

function resume(player: HTMLAudioElement) {
	const token = ++request;
	paused = false;
	void player.play().catch((error) => {
		if (token !== request) return;
		paused = true;
		console.error('Unable to start playback', error);
	});
}

function start(next: Playback | null) {
	if (!audio) return;
	currTime = 0;
	if (!next) {
		request++;
		audio.pause();
		playback = { ...playback, queuedTrack: null, position: -1 };
		paused = true;
		return;
	}
	const track = currentTrack(next);
	if (!track) return;
	playback = next;
	audio.src = PUBLIC_DEV_BASE_URL.replace(/\/$/, '') + '/stream/' + encodeURIComponent(track.id);
	resume(audio);
}

export function playTracksWithContext(
	tracks: readonly TrackRes[],
	index: number,
	options?: { shufflePlay: boolean }
) {
	const next = selectContext(playback, tracks, index, options?.shufflePlay);
	if (next !== playback) start(next);
}

function queueItems(tracks: readonly TrackRes[]) {
	return tracks.map((track) => ({ id: String(++entryId), track }));
}

export function addToUpNext(tracks: readonly TrackRes[]) {
	playback = enqueue(playback, queueItems(tracks), 'front');
}

export function addToEndOfUpNext(tracks: readonly TrackRes[]) {
	playback = enqueue(playback, queueItems(tracks), 'end');
}

export function removeFromQueue(id: string) {
	playback = removeItem(playback, id);
}

export function moveQueueItem(id: string, targetIndex: number) {
	playback = moveItem(playback, id, targetIndex);
}

export function toggleShuffle() {
	playback = toggleOrder(playback);
}

const nextMode: Record<PlayMode, PlayMode> = {
	'repeat-off': 'repeat-all',
	'repeat-all': 'repeat-one',
	'repeat-one': 'repeat-off'
};

export function cyclePlayMode() {
	playback = { ...playback, playMode: nextMode[playback.playMode] };
}

export function handlePrevious() {
	const next = previous(playback, audio?.currentTime ?? 0);
	if (next) start(next);
}

export function handleNext() {
	start(advance(playback, 'next'));
}

export function setVolume(value: number) {
	volume = Math.min(100, Math.max(0, value));
	if (audio) audio.volume = volume / 100;
}

export function toggleMute() {
	muted = !muted;
	if (audio) audio.muted = muted;
}

export function setCurrTime(value: number) {
	if (!playerState.currentTrack || !audio) return;
	currTime = Math.max(0, Math.min(value, playerState.currentTrack.duration));
	audio.currentTime = currTime;
}

export function togglePause() {
	if (!audio) return;
	if (!playerState.currentTrack) return handleNext();
	if (paused) return resume(audio);
	request++;
	audio.pause();
	paused = true;
}
