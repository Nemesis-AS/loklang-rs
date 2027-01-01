import type { TrackRes } from '#lib/api/types.js';

export type PlayMode = 'repeat-off' | 'repeat-all' | 'repeat-one';

export interface QueueItem {
	readonly id: string;
	readonly track: TrackRes;
}

export interface Playback {
	readonly tracks: readonly TrackRes[];
	readonly queue: readonly QueueItem[];
	readonly queuedTrack: TrackRes | null;
	readonly shuffleOrder: readonly number[] | null;
	readonly position: number;
	readonly playMode: PlayMode;
}

export const initialPlayback: Playback = {
	tracks: [],
	queue: [],
	queuedTrack: null,
	shuffleOrder: null,
	position: -1,
	playMode: 'repeat-off'
};

export function contextIndex(state: Playback) {
	return state.shuffleOrder?.[state.position] ?? state.position;
}

export function currentTrack(state: Playback) {
	return state.queuedTrack ?? state.tracks[contextIndex(state)] ?? null;
}

function shuffledIndices(length: number, first: number) {
	const order = Array.from({ length }, (_, i) => i);
	if (first >= 0) [order[0], order[first]] = [first, 0];
	const start = first >= 0 ? 1 : 0;
	for (let i = length - 1; i > start; i--) {
		const j = start + Math.floor(Math.random() * (i - start + 1));
		[order[i], order[j]] = [order[j], order[i]];
	}
	return order;
}

export function selectContext(
	state: Playback,
	tracks: readonly TrackRes[],
	index: number,
	shufflePlay = false
): Playback {
	if (!tracks[index]) return state;
	const shuffleOrder =
		shufflePlay || state.shuffleOrder
			? shuffledIndices(tracks.length, shufflePlay ? -1 : index)
			: null;
	return {
		...state,
		tracks: tracks.slice(),
		queuedTrack: null,
		shuffleOrder,
		position: shuffleOrder ? 0 : index
	};
}

export function toggleOrder(state: Playback): Playback {
	const index = contextIndex(state);
	if (state.shuffleOrder) return { ...state, shuffleOrder: null, position: index };
	return {
		...state,
		shuffleOrder: shuffledIndices(state.tracks.length, index),
		position: index < 0 ? -1 : 0
	};
}

export function advance(state: Playback, reason: 'ended' | 'next'): Playback | null {
	if (reason === 'ended' && state.playMode === 'repeat-one' && currentTrack(state)) return state;
	const [item, ...queue] = state.queue;
	if (item) return { ...state, queuedTrack: item.track, queue };
	const position = state.position + 1;
	if (position < state.tracks.length) return { ...state, queuedTrack: null, position };
	if (state.playMode === 'repeat-all' && state.tracks.length)
		return { ...state, queuedTrack: null, position: 0 };
	return null;
}

export function previous(state: Playback, elapsed: number): Playback | null {
	if (state.position < 0) return null;
	if (state.queuedTrack) return { ...state, queuedTrack: null };
	if (elapsed > 5) return state;
	const first = state.playMode === 'repeat-all' ? state.tracks.length - 1 : 0;
	return { ...state, position: state.position === 0 ? first : state.position - 1 };
}

export function enqueue(
	state: Playback,
	items: readonly QueueItem[],
	at: 'front' | 'end'
): Playback {
	return {
		...state,
		queue: at === 'front' ? [...items, ...state.queue] : [...state.queue, ...items]
	};
}

export function removeItem(state: Playback, id: string): Playback {
	return { ...state, queue: state.queue.filter((item) => item.id !== id) };
}

export function moveItem(state: Playback, id: string, target: number): Playback {
	const from = state.queue.findIndex((item) => item.id === id);
	if (from < 0 || !state.queue[target] || from === target) return state;
	const queue = state.queue.slice();
	const [item] = queue.splice(from, 1);
	queue.splice(target, 0, item);
	return { ...state, queue };
}
