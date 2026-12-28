export interface LayoutState {
	lyricsPanel: boolean;
	trackInfoPanel: boolean;
}

export const layoutState = $state<LayoutState>({
	lyricsPanel: false,
	trackInfoPanel: true
});
