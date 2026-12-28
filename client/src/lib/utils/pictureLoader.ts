export const FALLBACK_PICTURE = '/404.png';

export type PictureLoader = (pictureId: string) => Promise<string>;
export type PictureFetcher = (pictureId: string) => Promise<string>;

export function createPictureLoader(fetchPicture: PictureFetcher): PictureLoader {
	const cache = new Map<string, Promise<string>>();

	return (pictureId) => {
		let pending = cache.get(pictureId);

		if (!pending) {
			pending = fetchPicture(pictureId)
				.then((dataUrl) => dataUrl.trim() || FALLBACK_PICTURE)
				.catch(() => FALLBACK_PICTURE);
			cache.set(pictureId, pending);
		}

		return pending;
	};
}
