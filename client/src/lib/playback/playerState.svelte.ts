import { PUBLIC_DEV_BASE_URL } from '$app/env/public';

import type { TrackRes } from '#lib/api/types.js';

export type PlayMode = 'repeat-off';

export interface PlayerState {
	volume: number;
	muted: boolean;
	paused: boolean;
	currTime: number;
	currentTrack: TrackRes | null;
	tracks: TrackRes[];
	queue: TrackRes[];
	history: TrackRes[];
	playMode: PlayMode;
}

export const playerState = $state<PlayerState>({
	volume: 50,
	muted: false,
	paused: false,
	currTime: 0,
	currentTrack: null,
	tracks: [],
	queue: [],
	history: [],
	playMode: 'repeat-off'
});

// The audio element is an imperative browser resource, so it deliberately lives
// outside the reactive state. Components interact with it through these functions.
let audioPlayer: HTMLAudioElement | null = null;

export function applyVolume(volume = playerState.volume, muted = playerState.muted): void {
	if (!audioPlayer) return;

	audioPlayer.volume = muted ? 0 : volume / 100;
}

export function setVolume(value: number): void {
	const volume = Math.min(100, Math.max(0, value));
	playerState.volume = volume;
	applyVolume(volume, playerState.muted);
}

export function setPaused(value: boolean): void {
	playerState.paused = value;
}

export async function playTrack(track: TrackRes): Promise<void> {
	if (!audioPlayer) return;

	playerState.currentTrack = track;
	playerState.paused = false;
	audioPlayer.src = `${PUBLIC_DEV_BASE_URL}/stream/${encodeURIComponent(track.id)}`;
	audioPlayer.load();

	try {
		await audioPlayer.play();
	} catch (error) {
		console.error('Unable to start playback', error);
	}
}

export function setCurrTime(value: number): void {
	if (!playerState.currentTrack || !audioPlayer) return;

	const duration = Math.max(0, playerState.currentTrack.duration);
	const time = Math.min(Math.max(0, value), duration);

	audioPlayer.currentTime = time;
	playerState.currTime = time;
}

export function togglePause(): void {
	if (!audioPlayer) return;

	playerState.paused = !playerState.paused;

	if (playerState.paused) {
		audioPlayer.pause();
	} else {
		void audioPlayer.play().catch((error) => {
			console.error('Unable to resume playback', error);
		});
	}
}

export function toggleMute(): void {
	playerState.muted = !playerState.muted;
	applyVolume();
}

export function playTracksWithContext(_context: unknown, track: TrackRes): void {
	void playTrack(track);
}

export function handlePrevious(): void {
	if (!audioPlayer) return;

	if (audioPlayer.currentTime > 5) {
		audioPlayer.currentTime = 0;
	} else {
		if (playerState.history.length === 0 && playerState.currentTrack) {
			void playTrack(playerState.currentTrack);
		}

		const prevTrack = playerState.history.shift();
		const currTrack = playerState.currentTrack;
		if (currTrack) playerState.tracks.unshift(currTrack);
		if (prevTrack) void playTrack(prevTrack);
	}
}

export function handleNext(): void {
	if (!audioPlayer) return;

	if (playerState.queue.length > 0) {
		const currTrack = playerState.currentTrack;
		if (currTrack) playerState.history.unshift(currTrack);

		const nextTrack = playerState.queue.shift();
		if (nextTrack) void playTrack(nextTrack);
	} else if (playerState.tracks.length > 0) {
		const currTrack = playerState.currentTrack;
		if (currTrack) playerState.history.unshift(currTrack);

		const nextTrack = playerState.tracks.shift();
		if (nextTrack) void playTrack(nextTrack);
	}
}

export function initializeAudioPlayer(): void {
	if (audioPlayer) return;

	const audio = new Audio();
	audioPlayer = audio;
	applyVolume();

	audio.addEventListener('timeupdate', () => {
		playerState.currTime = audioPlayer ? audioPlayer.currentTime : 0;
	});
	audio.addEventListener('ended', () => {
		playerState.currTime = 0;
	});
}
