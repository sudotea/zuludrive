import { apiRequest } from './client';
import type { ApiRequest, ApiResponse } from './types';

export type GrantRole = ApiResponse<'GrantRole'>;
export type GroupRole = ApiResponse<'MemberRole'>;

export type Person = ApiResponse<'PersonView'>;

export type GrantPrincipal =
	ApiResponse<'Principal'>;

export type Grant = ApiResponse<'GrantView'>;

export type Group = ApiResponse<'GroupView'>;

export type GroupChanges = ApiRequest<'GroupChanges'>;

export type GroupMember = ApiResponse<'MemberView'>;

export const GRANT_ROLES: GrantRole[] = ['viewer', 'commenter', 'editor'];

export const GRANT_ROLE_LABELS: Record<GrantRole, string> = {
	viewer: 'Viewer',
	commenter: 'Commenter',
	editor: 'Editor'
};

export const GRANT_ROLE_HINTS: Record<GrantRole, string> = {
	viewer: 'Can open and download',
	commenter: 'Can also comment and suggest changes',
	editor: 'Can also change, upload, move and share'
};

export function searchPeople(query: string): Promise<Person[]> {
	return apiRequest<Person[]>(`/people?${new URLSearchParams({ q: query })}`);
}

export function fetchOwner(nodeId: string): Promise<GrantPrincipal> {
	return apiRequest<GrantPrincipal>(`/nodes/${encodeURIComponent(nodeId)}/owner`);
}

export function fetchGrants(nodeId: string): Promise<Grant[]> {
	return apiRequest<Grant[]>(`/nodes/${encodeURIComponent(nodeId)}/grants`);
}

export function addGrant(
	nodeId: string,
	target: { email: string } | { group_id: string },
	role: GrantRole
): Promise<Grant> {
	return apiRequest<Grant>(`/nodes/${encodeURIComponent(nodeId)}/grants`, {
		method: 'POST',
		body: { ...target, role }
	});
}

export function changeGrantRole(grantId: string, role: GrantRole): Promise<Grant> {
	return apiRequest<Grant>(`/grants/${encodeURIComponent(grantId)}`, { method: 'PATCH', body: { role } });
}

export function removeGrant(grantId: string): Promise<void> {
	return apiRequest<void>(`/grants/${encodeURIComponent(grantId)}`, { method: 'DELETE' });
}

export function fetchGroups(): Promise<Group[]> {
	return apiRequest<Group[]>('/groups');
}

export function createGroup(name: string): Promise<Group> {
	return apiRequest<Group>('/groups', { method: 'POST', body: { name } });
}

export function updateGroup(groupId: string, changes: GroupChanges): Promise<Group> {
	return apiRequest<Group>(`/groups/${encodeURIComponent(groupId)}`, { method: 'PATCH', body: changes });
}

export function deleteGroup(groupId: string): Promise<void> {
	return apiRequest<void>(`/groups/${encodeURIComponent(groupId)}`, { method: 'DELETE' });
}

export function emptyGroupTrash(groupId: string): Promise<{ deleted: number }> {
	return apiRequest<{ deleted: number }>(`/groups/${encodeURIComponent(groupId)}/trash`, { method: 'DELETE' });
}

export function saveGroupTrashRetention(groupId: string, retentionDays: number | null): Promise<Group> {
	return apiRequest<Group>(`/groups/${encodeURIComponent(groupId)}/trash/settings`, {
		method: 'PUT',
		body: { retention_days: retentionDays }
	});
}

export function fetchGroupMembers(groupId: string): Promise<GroupMember[]> {
	return apiRequest<GroupMember[]>(`/groups/${encodeURIComponent(groupId)}/members`);
}

export function addGroupMember(groupId: string, email: string, role: GroupRole): Promise<GroupMember[]> {
	return apiRequest<GroupMember[]>(`/groups/${encodeURIComponent(groupId)}/members`, {
		method: 'POST',
		body: { email, role }
	});
}

export function setGroupMemberRole(groupId: string, userId: string, role: GroupRole): Promise<GroupMember[]> {
	return apiRequest<GroupMember[]>(
		`/groups/${encodeURIComponent(groupId)}/members/${encodeURIComponent(userId)}`,
		{ method: 'PATCH', body: { role } }
	);
}

export function removeGroupMember(groupId: string, userId: string): Promise<void> {
	return apiRequest<void>(
		`/groups/${encodeURIComponent(groupId)}/members/${encodeURIComponent(userId)}`,
		{ method: 'DELETE' }
	);
}
