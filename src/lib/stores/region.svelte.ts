import type {
	DateFormatChoice,
	LocaleChoice,
	TimeFormatChoice,
	TimeZoneSourceChoice,
	UserPreferences
} from '$lib/api/me';

type HourCycle = 'h12' | 'h23' | undefined;

type RegionChoices = {
	locale: LocaleChoice;
	dateFormat: DateFormatChoice;
	timeFormat: TimeFormatChoice;
	timeZoneSource: TimeZoneSourceChoice;
};

const HOUR_CYCLES: Record<TimeFormatChoice, HourCycle> = {
	auto: undefined,
	twelve_hour: 'h12',
	twenty_four_hour: 'h23'
};

const DATE_OPTIONS: Record<DateFormatChoice, Intl.DateTimeFormatOptions> = {
	medium: { dateStyle: 'medium' },
	numeric: { year: 'numeric', month: '2-digit', day: '2-digit' },
	iso: { year: 'numeric', month: '2-digit', day: '2-digit' }
};

function browserLanguage(): string {
	return typeof navigator === 'undefined' ? 'en-US' : navigator.language || 'en-US';
}

function createFormatter(languageTag: string, options: Intl.DateTimeFormatOptions): Intl.DateTimeFormat {
	try {
		return new Intl.DateTimeFormat(languageTag, options);
	} catch {
		return new Intl.DateTimeFormat(languageTag, { ...options, timeZone: undefined });
	}
}

class RegionStore {
	languageTag = $state(browserLanguage());
	instanceTimeZone = $state('');
	private choices = $state.raw<RegionChoices>({
		locale: 'auto',
		dateFormat: 'medium',
		timeFormat: 'auto',
		timeZoneSource: 'instance'
	});
	private dateFormat = $state<DateFormatChoice>('medium');
	private dateFormatter = $state.raw(new Intl.DateTimeFormat(undefined, DATE_OPTIONS.medium));
	private dayKeyFormatter = $state.raw(new Intl.DateTimeFormat('en-CA', DATE_OPTIONS.iso));
	private timeFormatter = $state.raw(new Intl.DateTimeFormat(undefined, { timeStyle: 'short' }));
	private clockFormatter = $state.raw(new Intl.DateTimeFormat(undefined, { hour: '2-digit', minute: '2-digit' }));

	get activeTimeZone(): string | undefined {
		return this.choices.timeZoneSource === 'instance' && this.instanceTimeZone ? this.instanceTimeZone : undefined;
	}

	apply(preferences: UserPreferences) {
		this.choices = {
			locale: preferences.locale,
			dateFormat: preferences.date_format,
			timeFormat: preferences.time_format,
			timeZoneSource: preferences.time_zone_source
		};
		this.rebuild();
	}

	setInstanceTimeZone(timeZone: string) {
		this.instanceTimeZone = timeZone;
		this.rebuild();
	}

	formatDate(date: Date): string {
		return this.dateFormat === 'iso' ? this.dayKey(date) : this.dateFormatter.format(date);
	}

	formatTime(date: Date): string {
		return this.timeFormatter.format(date);
	}

	formatClock(date: Date): string {
		return this.clockFormatter.format(date);
	}

	isSameDay(first: Date, second: Date): boolean {
		return this.dayKey(first) === this.dayKey(second);
	}

	private dayKey(date: Date): string {
		const parts = Object.fromEntries(this.dayKeyFormatter.formatToParts(date).map((part) => [part.type, part.value]));
		return `${parts.year}-${parts.month}-${parts.day}`;
	}

	private rebuild() {
		const languageTag = this.choices.locale === 'auto' ? browserLanguage() : this.choices.locale;
		const hourCycle = HOUR_CYCLES[this.choices.timeFormat];
		const timeZone = this.activeTimeZone;
		this.languageTag = languageTag;
		this.dateFormat = this.choices.dateFormat;
		this.dateFormatter = createFormatter(languageTag, { ...DATE_OPTIONS[this.choices.dateFormat], timeZone });
		this.dayKeyFormatter = createFormatter('en-CA', { ...DATE_OPTIONS.iso, timeZone });
		this.timeFormatter = createFormatter(languageTag, { hour: 'numeric', minute: '2-digit', hourCycle, timeZone });
		this.clockFormatter = createFormatter(languageTag, { hour: '2-digit', minute: '2-digit', hourCycle, timeZone });
	}
}

export const region = new RegionStore();
