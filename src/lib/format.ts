import { region } from '$lib/stores/region.svelte';

const BYTE_UNITS = ['B', 'KB', 'MB', 'GB', 'TB'];
const BYTES_PER_UNIT = 1024;

export function formatBytes(bytes: number): string {
	if (bytes < BYTES_PER_UNIT) {
		return `${bytes} B`;
	}

	let value = bytes;
	let unitIndex = 0;
	while (value >= BYTES_PER_UNIT && unitIndex < BYTE_UNITS.length - 1) {
		value /= BYTES_PER_UNIT;
		unitIndex += 1;
	}

	return `${value.toFixed(value < 10 ? 1 : 0)} ${BYTE_UNITS[unitIndex]}`;
}

export function formatTimestamp(unixSeconds: number): string {
	const date = new Date(unixSeconds * 1000);
	const isToday = region.isSameDay(date, new Date());
	return isToday ? region.formatTime(date) : region.formatDate(date);
}

export function formatDateTime(unixSeconds: number): string {
	const date = new Date(unixSeconds * 1000);
	return `${region.formatDate(date)}, ${region.formatTime(date)}`;
}

export function pluralizeItems(count: number): string {
	return `${count} item${count === 1 ? '' : 's'}`;
}

const SECONDS_PER_MINUTE = 60;
const SECONDS_PER_HOUR = 3600;
const SECONDS_PER_DAY = 86_400;

export function formatDuration(seconds: number): string {
	const days = Math.floor(seconds / SECONDS_PER_DAY);
	const hours = Math.floor((seconds % SECONDS_PER_DAY) / SECONDS_PER_HOUR);
	const minutes = Math.floor((seconds % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE);
	if (days > 0) return `${days}d ${hours}h`;
	if (hours > 0) return `${hours}h ${minutes}m`;
	return `${minutes}m`;
}

export function formatClockTime(unixSeconds: number): string {
	return region.formatClock(new Date(unixSeconds * 1000));
}
