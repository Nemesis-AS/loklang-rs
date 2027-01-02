import { describe, expect, it } from 'vitest';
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
	type Playback
} from './playback.js';

function track(id: string): TrackRes {
	return {
		id,
		title: id,
		artists: [],
		artist_ids: [],
		album: '',
		duration: 30,
		filepath: id,
		checksum: id,
		isrc: null,
		rating: null,
		album_id: null,
		picture_id: null,
		instrumental: false,
		track_number: null,
		disc_number: null
	};
}
const [a, b, c, x, y] = ['A', 'B', 'C', 'X', 'Y'].map(track);
const context = selectContext(initialPlayback, [a, b, c], 1);
const items = [
	{ id: '1', track: x },
	{ id: '2', track: y }
];
const pending = enqueue(context, items, 'end');

function next(state: Playback) {
	const result = advance(state, 'next');
	if (!result) throw new Error('Expected a next track');
	return result;
}

describe('context playback', () => {
	it('snapshots each selection and uses the exact duplicate position', () => {
		const list = [a, b, a, c];
		const state = selectContext(pending, list, 2);
		list.pop();
		expect(state.tracks).toEqual([a, b, a, c]);
		expect(state.queue).toEqual(items);
		expect(contextIndex(state)).toBe(2);
		expect(currentTrack(next(next(next(state))))).toBe(c);
	});
	it('ignores invalid selections', () => {
		expect(selectContext(context, [], 0)).toBe(context);
		expect(selectContext(context, [a], 1)).toBe(context);
	});
	it('returns to B from either queue item even after five seconds', () => {
		const first = next(pending);
		const second = next(first);
		expect(currentTrack(first)).toBe(x);
		expect(currentTrack(second)).toBe(y);
		expect(contextIndex(second)).toBe(1);
		expect(currentTrack(next(previous(first, 10)!))).toBe(y);
		const back = previous(second, 10)!;
		expect(currentTrack(back)).toBe(b);
		expect(currentTrack(next(back))).toBe(c);
		expect(currentTrack(next(second))).toBe(c);
		expect(previous(context, 6)).toBe(context);
		expect(currentTrack(previous(context, 5)!)).toBe(a);
	});
	it('preserves batch order and independently moves and removes duplicates', () => {
		const batch = enqueue(
			pending,
			[
				{ id: '3', track: x },
				{ id: '4', track: y }
			],
			'front'
		);
		const moved = moveItem(batch, '3', 3);
		expect(moved.queue.map((item) => item.id)).toEqual(['4', '1', '2', '3']);
		expect(removeItem(moved, '1').queue.map((item) => item.id)).toEqual(['4', '2', '3']);
		expect(moveItem(moved, 'missing', 0)).toBe(moved);
		expect(moveItem(moved, '1', -1)).toBe(moved);
	});
	it('supports queue-only playback without history or wrapping', () => {
		const state = next(enqueue({ ...initialPlayback, playMode: 'repeat-all' }, items, 'end'));
		expect(previous(state, 1)).toBeNull();
		expect(contextIndex(state)).toBe(-1);
		expect(advance(next(state), 'ended')).toBeNull();
	});
});

describe('shuffle and repeat', () => {
	it('anchors shuffle, plays the queue in order and never rearranges tracks', () => {
		const state = toggleOrder(pending);
		expect(state.shuffleOrder?.[0]).toBe(1);
		expect(state.shuffleOrder?.toSorted()).toEqual([0, 1, 2]);
		const first = next(state);
		expect(currentTrack(first)).toBe(x);
		expect(currentTrack(next(first))).toBe(y);
		const resumed = next(next(first));
		expect(contextIndex(resumed)).toBe(state.shuffleOrder?.[1]);
		expect(currentTrack(previous(resumed, 0)!)).toBe(b);
		expect(resumed.tracks).toBe(pending.tracks);
		expect(toggleOrder(resumed).position).toBe(contextIndex(resumed));
		expect(currentTrack(next(next(toggleOrder(first))))).toBe(c);
	});
	it('starts a fresh shuffle for a collection and wraps the same order', () => {
		const state = selectContext({ ...context, playMode: 'repeat-all' }, [a, b, c], 0, true);
		expect(state.shuffleOrder?.toSorted()).toEqual([0, 1, 2]);
		expect(next(next(next(state)))).toEqual(state);
		expect(previous(state, 0)).toEqual(next(next(state)));
	});
	it('drains the queue at the end before stopping or looping', () => {
		const last = selectContext(pending, [c], 0);
		expect(advance(next(next(last)), 'ended')).toBeNull();
		const wrapped = next(next(next({ ...last, playMode: 'repeat-all' })));
		expect(currentTrack(wrapped)).toBe(c);
		expect(wrapped.queue).toEqual([]);
	});
	it('repeat-one holds a context or queued track only on natural completion', () => {
		const state: Playback = { ...pending, playMode: 'repeat-one' };
		expect(advance(state, 'ended')).toBe(state);
		const queued = next(state);
		expect(advance(queued, 'ended')).toBe(queued);
		expect(currentTrack(next(queued))).toBe(y);
		expect(currentTrack(previous(queued, 15)!)).toBe(b);
	});
});
