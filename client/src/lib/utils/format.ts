export function formatArtists(artists: readonly string[] | null | undefined): string {
	if (!artists) return '';

	return artists.join(', ');
}

export function formatDuration(duration: number): string {
	const safeDuration = Number.isFinite(duration) && duration > 0 ? Math.floor(duration) : 0;
	const minutes = Math.floor(safeDuration / 60);
	const seconds = safeDuration % 60;

	return `${minutes}:${seconds.toString().padStart(2, '0')}`;
}
