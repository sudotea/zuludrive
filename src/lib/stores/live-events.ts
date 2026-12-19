import { ANY_FOLDER, notifyFolderChanged } from './file-events';
import { notifications } from './notifications.svelte';

const EVENTS_URL = '/api/v1/events';

type LiveEvent =
	| { type: 'folder_changed'; folder_id: string }
	| { type: 'notifications_changed' }
	| { type: 'resync' };

let source: EventSource | null = null;

function handle(event: LiveEvent) {
	if (event.type === 'folder_changed') {
		notifyFolderChanged(event.folder_id);
	} else if (event.type === 'notifications_changed') {
		notifications.refresh();
	} else {
		notifyFolderChanged(ANY_FOLDER);
		notifications.refresh();
	}
}

export function connectLiveEvents() {
	if (source) return;
	source = new EventSource(EVENTS_URL, { withCredentials: true });
	source.onmessage = (message) => {
		try {
			handle(JSON.parse(message.data) as LiveEvent);
		} catch {
			return;
		}
	};
	source.onopen = () => notifications.refresh();
}

export function disconnectLiveEvents() {
	source?.close();
	source = null;
}
