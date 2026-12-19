export type LiveMember = {
	connection_id: number;
	user_id: string;
	name: string;
	avatar_url: string | null;
	can_edit: boolean;
};

export type LiveMessage =
	| { type: 'welcome'; you: LiveMember; peers: LiveMember[] }
	| { type: 'joined'; member: LiveMember }
	| { type: 'left'; from: number }
	| { type: 'resync' }
	| { type: 'scene'; from: number; data: { elements?: unknown[]; files?: Record<string, unknown> } }
	| { type: 'pointer'; from: number; data: { x: number; y: number; button?: string; selected?: Record<string, boolean> } }
	| { type: 'saved'; from: number; data: unknown }
	| { type: 'text-update'; from: number; data: { update: string } }
	| { type: 'text-sync-request'; from: number; data: { state_vector: string } }
	| { type: 'text-sync'; from: number; data: { to: number; update: string } }
	| { type: 'text-awareness'; from: number; data: { update: string } }
	| { type: 'text-saved'; from: number; data: { version_id: string; text: string } };

const RECONNECT_DELAYS_MS = [1000, 2000, 5000, 10000];

export class LiveConnection {
	private socket: WebSocket | null = null;
	private attempt = 0;
	private isClosed = false;
	private reconnectTimer: ReturnType<typeof setTimeout> | undefined;

	constructor(
		private readonly fileId: string,
		private readonly onmessage: (message: LiveMessage) => void,
		private readonly onstatus: (isConnected: boolean) => void
	) {
		this.open();
	}

	private address(): string {
		const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
		return `${protocol}//${window.location.host}/api/v1/files/${encodeURIComponent(this.fileId)}/live`;
	}

	private open() {
		const socket = new WebSocket(this.address());
		this.socket = socket;
		socket.onopen = () => {
			this.attempt = 0;
			this.onstatus(true);
		};
		socket.onmessage = (event) => {
			try {
				this.onmessage(JSON.parse(String(event.data)) as LiveMessage);
			} catch {
				return;
			}
		};
		socket.onclose = () => {
			this.onstatus(false);
			if (this.isClosed) return;
			const delay = RECONNECT_DELAYS_MS[Math.min(this.attempt, RECONNECT_DELAYS_MS.length - 1)];
			this.attempt += 1;
			this.reconnectTimer = setTimeout(() => this.open(), delay);
		};
	}

	send(type: string, data: unknown) {
		if (this.socket?.readyState === WebSocket.OPEN) {
			this.socket.send(JSON.stringify({ type, data }));
		}
	}

	close() {
		this.isClosed = true;
		clearTimeout(this.reconnectTimer);
		this.socket?.close();
	}
}
