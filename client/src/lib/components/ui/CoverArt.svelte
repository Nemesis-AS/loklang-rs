<script lang="ts">
	import { FALLBACK_PICTURE, loadPicture } from '#lib/utils/pictures.js';

	interface Props {
		pictureId?: string | null;
		alt: string;
		class?: string;
		width?: number;
		height?: number;
	}

	let { pictureId, alt, class: className = '', width, height }: Props = $props();

	let src = $state(FALLBACK_PICTURE);

	$effect(() => {
		const id = pictureId;

		if (!id) {
			src = FALLBACK_PICTURE;
			return;
		}

		let cancelled = false;
		src = FALLBACK_PICTURE;

		void loadPicture(id).then((dataUrl) => {
			if (!cancelled) src = dataUrl;
		});

		return () => {
			cancelled = true;
		};
	});
</script>

<img {src} {alt} class={className} {width} {height} />
