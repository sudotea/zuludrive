const BYTES_PER_GIGABYTE = 1024 ** 3;
const BYTES_PER_MEGABYTE = 1024 ** 2;

export function bytesToGigabyteText(bytes: number | null): string {
	if (bytes === null) {
		return '';
	}
	const gigabytes = bytes / BYTES_PER_GIGABYTE;
	return Number.isInteger(gigabytes) ? String(gigabytes) : gigabytes.toFixed(2);
}

export function gigabyteTextToBytes(text: string): number | null | undefined {
	const trimmed = text.trim();
	if (!trimmed) {
		return null;
	}
	const gigabytes = Number(trimmed);
	if (!Number.isFinite(gigabytes) || gigabytes < 0) {
		return undefined;
	}
	return Math.round(gigabytes * BYTES_PER_GIGABYTE);
}

export function bytesToMegabyteText(bytes: number | null): string {
	if (bytes === null) {
		return '';
	}
	const megabytes = bytes / BYTES_PER_MEGABYTE;
	return Number.isInteger(megabytes) ? String(megabytes) : megabytes.toFixed(1);
}

export function megabyteTextToBytes(text: string): number | null | undefined {
	const trimmed = text.trim();
	if (!trimmed) {
		return null;
	}
	const megabytes = Number(trimmed);
	if (!Number.isFinite(megabytes) || megabytes <= 0) {
		return undefined;
	}
	return Math.round(megabytes * BYTES_PER_MEGABYTE);
}

export function wholeNumberText(value: number | null): string {
	return value === null ? '' : String(value);
}

export function textToWholeNumber(text: string): number | null | undefined {
	const trimmed = text.trim();
	if (!trimmed) {
		return null;
	}
	const parsed = Number(trimmed);
	return Number.isInteger(parsed) && parsed >= 1 ? parsed : undefined;
}
