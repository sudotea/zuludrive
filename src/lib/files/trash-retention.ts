const RETENTION_CHOICES = [1, 7, 14, 30, 60, 90];

export function daysLabel(days: number): string {
	return `${days} ${days === 1 ? 'day' : 'days'}`;
}

export function retentionChoices(serverDays: number | null): number[] {
	return RETENTION_CHOICES.filter((days) => serverDays === null || days <= serverDays);
}

export function retentionHint(serverDays: number | null): string {
	const hint = 'Items in the trash are deleted forever after this long.';
	return serverDays === null ? hint : `${hint} This server keeps them at most ${daysLabel(serverDays)}.`;
}
