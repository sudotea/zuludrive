import type { Component } from 'svelte';
import type { SVGAttributes } from 'svelte/elements';

export type IconComponent = Component<SVGAttributes<SVGSVGElement>>;

export type MenuAction = {
	label: string;
	icon: IconComponent;
	onselect: () => void;
	danger?: boolean;
	disabled?: boolean;
	checked?: boolean;
};

export const MENU_SEPARATOR = 'separator';

export type MenuEntry = MenuAction | typeof MENU_SEPARATOR;
