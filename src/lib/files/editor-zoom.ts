export const ZOOM_STEPS = [0.75, 0.85, 1, 1.15, 1.3, 1.5, 1.75, 2];
export const DEFAULT_ZOOM = 1;

export function nextZoom(zoom: number, direction: 1 | -1): number {
	const index = ZOOM_STEPS.findIndex((step) => step >= zoom);
	const current = index === -1 ? ZOOM_STEPS.length - 1 : index;
	const next = Math.min(ZOOM_STEPS.length - 1, Math.max(0, current + direction));
	return ZOOM_STEPS[next];
}

export function canZoom(zoom: number, direction: 1 | -1): boolean {
	return direction === 1 ? zoom < ZOOM_STEPS[ZOOM_STEPS.length - 1] : zoom > ZOOM_STEPS[0];
}
