import { apiRequest } from './client';
import type { NodeView } from './nodes';

function lockPath(nodeId: string): string {
	return `/nodes/${encodeURIComponent(nodeId)}`;
}

export function setLockPassword(nodeId: string, password: string, currentPassword: string | null): Promise<NodeView> {
	return apiRequest<NodeView>(`${lockPath(nodeId)}/lock`, {
		method: 'PUT',
		body: { password, current_password: currentPassword }
	});
}

export function removeLockPassword(nodeId: string, password: string): Promise<NodeView> {
	return apiRequest<NodeView>(`${lockPath(nodeId)}/lock/remove`, { method: 'POST', body: { password } });
}

export function unlockNode(nodeId: string, password: string): Promise<void> {
	return apiRequest<void>(`${lockPath(nodeId)}/unlock`, { method: 'POST', body: { password } });
}

export function relockNode(nodeId: string): Promise<void> {
	return apiRequest<void>(`${lockPath(nodeId)}/relock`, { method: 'POST' });
}
