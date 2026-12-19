<script lang="ts">
	import IconFileArchive from '~icons/ph/file-zip-duotone';
	import IconFileAudio from '~icons/ph/file-audio-duotone';
	import IconFileCode from '~icons/ph/file-code-duotone';
	import IconFileDocument from '~icons/ph/file-doc-duotone';
	import IconFileGeneric from '~icons/ph/file-duotone';
	import IconFileImage from '~icons/ph/file-image-duotone';
	import IconFilePdf from '~icons/ph/file-pdf-duotone';
	import IconFilePresentation from '~icons/ph/file-ppt-duotone';
	import IconFileDrawing from '~icons/ph/pencil-circle-duotone';
	import IconFileSpreadsheet from '~icons/ph/file-xls-duotone';
	import IconFileText from '~icons/ph/file-text-duotone';
	import IconFileVideo from '~icons/ph/file-video-duotone';
	import IconFolder from '~icons/ph/folder-fill';
	import type { IconComponent } from '$lib/files/menu';
	import { swatch } from '$lib/groups/appearance';
	import { CATEGORY_STYLES } from '$lib/files/categories';

	type Props = {
		category: string;
		color?: string | null;
		class?: string;
	};

	let { category, color = null, class: className = 'size-4' }: Props = $props();

	const iconsByCategory: Record<string, IconComponent> = {
		folder: IconFolder,
		image: IconFileImage,
		video: IconFileVideo,
		audio: IconFileAudio,
		pdf: IconFilePdf,
		document: IconFileDocument,
		spreadsheet: IconFileSpreadsheet,
		presentation: IconFilePresentation,
		drawing: IconFileDrawing,
		archive: IconFileArchive,
		code: IconFileCode,
		text: IconFileText
	};


	const Icon = $derived(iconsByCategory[category] ?? IconFileGeneric);
	const customColor = $derived(category === 'folder' && color ? swatch(color) : null);
	const colorClass = $derived(customColor ? '' : (CATEGORY_STYLES[category]?.textColor ?? 'text-ink-faint'));
</script>

<Icon class="{className} shrink-0 {colorClass}" style={customColor ? `color: ${customColor}` : undefined} />
