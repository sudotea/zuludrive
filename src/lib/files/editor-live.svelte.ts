import type { Collaboration } from '$lib/live/collaboration';
import type { LiveMember } from '$lib/live/connection';
import type { LiveText } from '$lib/live/live-text';

type EditorLiveEvents = {
	onsaved: (versionId: string, text: string) => void;
	onpeerschange: () => void;
};

export class EditorLive {
	people = $state<LiveMember[]>([]);
	collaboration = $state.raw<Collaboration | null>(null);
	private live: LiveText | null = null;

	constructor(private readonly events: EditorLiveEvents) {}

	async start(fileId: string, savedText: string, versionId: string | null): Promise<string> {
		this.stop();
		const { LiveText } = await import('$lib/live/live-text');
		const live = await LiveText.start(fileId, savedText, versionId, {
			onpeers: (peers) => {
				this.people = peers;
				this.events.onpeerschange();
			},
			onsaved: (savedVersionId, text) => this.events.onsaved(savedVersionId, text)
		});
		this.live = live;
		this.collaboration = { extension: live.extension(), text: () => live.currentText };
		return live.currentText;
	}

	mayAutosave(): boolean {
		return this.live === null || this.live.isSaver();
	}

	announceSaved(versionId: string, text: string) {
		this.live?.announceSaved(versionId, text);
	}

	stop() {
		this.live?.close();
		this.live = null;
		this.collaboration = null;
		this.people = [];
	}
}
