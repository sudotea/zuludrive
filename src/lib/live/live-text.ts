import { Prec, type Extension } from '@codemirror/state';
import { keymap } from '@codemirror/view';
import { yCollab, yUndoManagerKeymap } from 'y-codemirror.next';
import {
	Awareness,
	applyAwarenessUpdate,
	encodeAwarenessUpdate,
	removeAwarenessStates
} from 'y-protocols/awareness';
import * as Y from 'yjs';
import { LiveConnection, type LiveMember, type LiveMessage } from './connection';

export type LiveTextEvents = {
	onpeers: (peers: LiveMember[]) => void;
	onsaved: (versionId: string, text: string) => void;
};

const TEXT_NAME = 'content';
const SYNC_WAIT_MS = 4000;
const CONNECT_WAIT_MS = 5000;
const REMOTE_ORIGIN = 'remote';
const SEED_ORIGIN = 'seed';
const LOCAL_ORIGIN = 'local';
const CURSOR_COLORS = ['#4f46e5', '#db2777', '#059669', '#d97706', '#0284c7', '#7c3aed', '#dc2626', '#0d9488'];

function toBase64(bytes: Uint8Array): string {
	let binary = '';
	for (let index = 0; index < bytes.length; index += 0x8000) {
		binary += String.fromCharCode(...bytes.subarray(index, index + 0x8000));
	}
	return btoa(binary);
}

function fromBase64(text: string): Uint8Array {
	const binary = atob(text);
	const bytes = new Uint8Array(binary.length);
	for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
	return bytes;
}

function hashOf(text: string): number {
	let hash = 2166136261;
	for (let index = 0; index < text.length; index += 1) {
		hash ^= text.charCodeAt(index);
		hash = Math.imul(hash, 16777619);
	}
	return hash >>> 0;
}

function seedClientId(versionId: string | null): number {
	return (hashOf(versionId ?? 'empty') % 0x7ffffffe) + 1;
}

function colorFor(userId: string): string {
	return CURSOR_COLORS[hashOf(userId) % CURSOR_COLORS.length];
}

export class LiveText {
	private readonly doc = new Y.Doc();
	private readonly text = this.doc.getText(TEXT_NAME);
	private readonly awareness = new Awareness(this.doc);
	private readonly undoManager = new Y.UndoManager(this.text);
	private readonly connection: LiveConnection;
	private readonly clientsByConnection = new Map<number, Set<number>>();
	private me: LiveMember | null = null;
	private peers: LiveMember[] = [];
	private isReady = false;
	private markReady: () => void = () => undefined;
	private syncTimer: ReturnType<typeof setTimeout> | undefined;

	private constructor(
		fileId: string,
		private readonly savedText: string,
		private readonly versionId: string | null,
		private readonly events: LiveTextEvents
	) {
		this.doc.on('update', (update: Uint8Array, origin: unknown) => {
			if (origin !== REMOTE_ORIGIN && origin !== SEED_ORIGIN) this.send('text-update', { update: toBase64(update) });
		});
		this.awareness.on('update', (changes: { added: number[]; updated: number[]; removed: number[] }, origin: unknown) => {
			const changed = [...changes.added, ...changes.updated, ...changes.removed];
			if (typeof origin === 'number') {
				const known = this.clientsByConnection.get(origin) ?? new Set<number>();
				changed.forEach((clientId) => known.add(clientId));
				this.clientsByConnection.set(origin, known);
			} else if (origin === LOCAL_ORIGIN) {
				this.send('text-awareness', { update: toBase64(encodeAwarenessUpdate(this.awareness, changed)) });
			}
		});
		this.connection = new LiveConnection(fileId, (message) => this.handle(message), () => undefined);
	}

	static start(fileId: string, savedText: string, versionId: string | null, events: LiveTextEvents): Promise<LiveText> {
		const live = new LiveText(fileId, savedText, versionId, events);
		return new Promise((resolve) => {
			live.markReady = () => resolve(live);
			live.syncTimer = setTimeout(() => live.seedAndStart(), CONNECT_WAIT_MS);
		});
	}

	get currentText(): string {
		return this.text.toString();
	}

	extension(): Extension {
		return [yCollab(this.text, this.awareness, { undoManager: this.undoManager }), Prec.high(keymap.of(yUndoManagerKeymap))];
	}

	isSaver(): boolean {
		if (!this.me?.can_edit) return false;
		const editorIds = [this.me, ...this.peers].filter((member) => member.can_edit).map((member) => member.connection_id);
		return this.me.connection_id === Math.min(...editorIds);
	}

	announceSaved(versionId: string, text: string) {
		this.send('text-saved', { version_id: versionId, text });
	}

	close() {
		clearTimeout(this.syncTimer);
		removeAwarenessStates(this.awareness, [this.doc.clientID], LOCAL_ORIGIN);
		this.connection.close();
		this.awareness.destroy();
		this.doc.destroy();
	}

	private send(type: string, data: unknown) {
		this.connection.send(type, data);
	}

	private seedAndStart() {
		if (this.isReady) return;
		clearTimeout(this.syncTimer);
		const seed = new Y.Doc();
		seed.clientID = seedClientId(this.versionId);
		seed.getText(TEXT_NAME).insert(0, this.savedText);
		Y.applyUpdate(this.doc, Y.encodeStateAsUpdate(seed), SEED_ORIGIN);
		seed.destroy();
		this.becomeReady();
	}

	private becomeReady() {
		if (this.isReady) return;
		this.isReady = true;
		clearTimeout(this.syncTimer);
		this.markReady();
	}

	private requestSync() {
		this.send('text-sync-request', { state_vector: toBase64(Y.encodeStateVector(this.doc)) });
	}

	private shareLocalPresence() {
		if (!this.me) return;
		this.awareness.setLocalStateField('user', { name: this.me.name, color: colorFor(this.me.user_id), colorLight: `${colorFor(this.me.user_id)}33` });
	}

	private forgetConnection(connectionId: number) {
		const clients = this.clientsByConnection.get(connectionId);
		if (clients) removeAwarenessStates(this.awareness, [...clients], REMOTE_ORIGIN);
		this.clientsByConnection.delete(connectionId);
	}

	private handleWelcome(you: LiveMember, peers: LiveMember[]) {
		this.me = you;
		this.peers = peers;
		this.events.onpeers(peers);
		this.shareLocalPresence();
		if (this.isReady) {
			this.send('text-update', { update: toBase64(Y.encodeStateAsUpdate(this.doc)) });
			this.requestSync();
			return;
		}
		clearTimeout(this.syncTimer);
		if (!peers.some((peer) => peer.can_edit)) {
			this.seedAndStart();
			return;
		}
		this.requestSync();
		this.syncTimer = setTimeout(() => this.seedAndStart(), SYNC_WAIT_MS);
	}

	private handle(message: LiveMessage) {
		switch (message.type) {
			case 'welcome':
				this.handleWelcome(message.you, message.peers);
				break;
			case 'joined':
				this.peers = [...this.peers.filter((peer) => peer.connection_id !== message.member.connection_id), message.member];
				this.events.onpeers(this.peers);
				break;
			case 'left':
				this.peers = this.peers.filter((peer) => peer.connection_id !== message.from);
				this.forgetConnection(message.from);
				this.events.onpeers(this.peers);
				break;
			case 'resync':
				if (this.isReady) this.requestSync();
				break;
			case 'text-sync-request':
				if (!this.isReady) break;
				this.send('text-sync', {
					to: message.from,
					update: toBase64(Y.encodeStateAsUpdate(this.doc, fromBase64(message.data.state_vector)))
				});
				this.send('text-awareness', { update: toBase64(encodeAwarenessUpdate(this.awareness, [this.doc.clientID])) });
				break;
			case 'text-sync':
				if (message.data.to !== this.me?.connection_id) break;
				Y.applyUpdate(this.doc, fromBase64(message.data.update), REMOTE_ORIGIN);
				this.becomeReady();
				break;
			case 'text-update':
				Y.applyUpdate(this.doc, fromBase64(message.data.update), REMOTE_ORIGIN);
				break;
			case 'text-awareness':
				applyAwarenessUpdate(this.awareness, fromBase64(message.data.update), message.from);
				break;
			case 'text-saved':
				this.events.onsaved(message.data.version_id, message.data.text);
				break;
		}
	}
}
