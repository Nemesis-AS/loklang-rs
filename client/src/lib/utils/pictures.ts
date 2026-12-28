import { createApi } from '#lib/api/client.js';
import { createPictureLoader } from './pictureLoader.js';

export { FALLBACK_PICTURE } from './pictureLoader.js';

/** Shared across the player and panels so each picture is fetched at most once. */
export const loadPicture = createPictureLoader((pictureId) => createApi().getPicture(pictureId));
