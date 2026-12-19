import type { ClientInit } from '@sveltejs/kit';
import { guardAgainstPageTranslation } from '$lib/dom/translation-guard';

export const init: ClientInit = () => {
	guardAgainstPageTranslation();
};
