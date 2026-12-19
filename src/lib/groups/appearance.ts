import IconBookOpen from '~icons/ph/book-open';
import IconBriefcase from '~icons/ph/briefcase';
import IconCamera from '~icons/ph/camera';
import IconCode from '~icons/ph/code';
import IconFlask from '~icons/ph/flask';
import IconGameController from '~icons/ph/game-controller';
import IconGlobe from '~icons/ph/globe';
import IconGraduationCap from '~icons/ph/graduation-cap';
import IconHeart from '~icons/ph/heart';
import IconHouse from '~icons/ph/house';
import IconLeaf from '~icons/ph/leaf';
import IconMusicNotes from '~icons/ph/music-notes';
import IconPalette from '~icons/ph/palette';
import IconRocket from '~icons/ph/rocket';
import IconStar from '~icons/ph/star';
import IconUsersThree from '~icons/ph/users-three';
import type { IconComponent } from '$lib/files/menu';

export const GROUP_ICONS: Record<string, IconComponent> = {
	'users-three': IconUsersThree,
	briefcase: IconBriefcase,
	house: IconHouse,
	'graduation-cap': IconGraduationCap,
	flask: IconFlask,
	code: IconCode,
	palette: IconPalette,
	camera: IconCamera,
	'music-notes': IconMusicNotes,
	heart: IconHeart,
	star: IconStar,
	rocket: IconRocket,
	'book-open': IconBookOpen,
	globe: IconGlobe,
	leaf: IconLeaf,
	'game-controller': IconGameController
};

export const COLOR_SWATCHES: Record<string, string> = {
	indigo: '#6366f1',
	blue: '#3b82f6',
	violet: '#8b5cf6',
	teal: '#14b8a6',
	green: '#22c55e',
	orange: '#f97316',
	rose: '#f43f5e',
	slate: '#64748b'
};

export function groupIcon(key: string): IconComponent {
	return GROUP_ICONS[key] ?? IconUsersThree;
}

export function swatch(color: string): string {
	return COLOR_SWATCHES[color] ?? COLOR_SWATCHES.indigo;
}
