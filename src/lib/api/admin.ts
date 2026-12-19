import { apiRequest } from './client';
import type { ApiRequest, ApiResponse } from './types';

export type GroupCreation = ApiResponse<'GroupCreation'>;
export type TwoFactorRequirement = ApiResponse<'TwoFactorRequirement'>;
export type RegistrationMode = ApiResponse<'RegistrationMode'>;

export type ServerSettings = ApiResponse<'ServerSettings'>;

export type MediaQuality = ApiResponse<'MediaQuality'>;

export type PreviewTypes = ApiResponse<'PreviewTypes'>;

export type OfficeStatus = ApiResponse<'OfficeStatus'>;
export type OfficeTestResult = ApiResponse<'OfficeTestResult'>;

export function fetchOfficeStatus(): Promise<OfficeStatus> {
	return apiRequest<OfficeStatus>('/admin/office');
}

export function testOfficeServer(serverUrl: string): Promise<OfficeTestResult> {
	return apiRequest<OfficeTestResult>('/admin/office/test', { method: 'POST', body: { server_url: serverUrl } });
}

export type MediaToolsStatus = ApiResponse<'MediaToolsStatus'>;

export function fetchMediaToolsStatus(): Promise<MediaToolsStatus> {
	return apiRequest<MediaToolsStatus>('/admin/media-tools');
}

export type VirusScanScope = ApiResponse<'VirusScanScope'>;

export type VirusScannerStatus = ApiResponse<'ScannerStatus'>;

export function fetchVirusScannerStatus(): Promise<VirusScannerStatus> {
	return apiRequest<VirusScannerStatus>('/admin/virus-scanner');
}

export type Overview = ApiResponse<'Overview'>;

export type AdminUser = ApiResponse<'AdminUserView'>;

export type CreateUserInput = ApiRequest<'CreateUserRequest'>;

export type UpdateUserInput = ApiRequest<'UpdateUserRequest'>;

export type AdminGroup = ApiResponse<'AdminGroupView'>;

export type AuditEntry = ApiResponse<'AuditEntryView'>;

export type AuditPage = ApiResponse<'AuditPage'>;

export type AuditFilter = {
	action?: string;
	actor?: string;
	before?: number;
};

export function resetUserPassword(userId: string): Promise<{ temporary_password: string }> {
	return apiRequest<{ temporary_password: string }>(`/admin/users/${encodeURIComponent(userId)}/temporary-password`, {
		method: 'POST'
	});
}

export function signOutUser(userId: string): Promise<void> {
	return apiRequest<void>(`/admin/users/${encodeURIComponent(userId)}/sessions`, { method: 'DELETE' });
}

export function clearPreviews(): Promise<void> {
	return apiRequest<void>('/admin/previews/clear', { method: 'POST' });
}

export function fetchOverview(): Promise<Overview> {
	return apiRequest<Overview>('/admin/overview');
}

export function fetchAdminUsers(query = ''): Promise<AdminUser[]> {
	const search = query.trim() ? `?${new URLSearchParams({ q: query.trim() })}` : '';
	return apiRequest<AdminUser[]>(`/admin/users${search}`);
}

export function createAdminUser(input: CreateUserInput): Promise<AdminUser> {
	return apiRequest<AdminUser>('/admin/users', { method: 'POST', body: input });
}

export function updateAdminUser(userId: string, input: UpdateUserInput): Promise<AdminUser> {
	return apiRequest<AdminUser>(`/admin/users/${encodeURIComponent(userId)}`, { method: 'PATCH', body: input });
}

export function setAdminUserPassword(userId: string, password: string): Promise<void> {
	return apiRequest<void>(`/admin/users/${encodeURIComponent(userId)}/password`, {
		method: 'PUT',
		body: { password }
	});
}

export function deleteAdminUser(userId: string, transferTo: string | null): Promise<void> {
	const query = transferTo ? `?${new URLSearchParams({ transfer_to: transferTo })}` : '';
	return apiRequest<void>(`/admin/users/${encodeURIComponent(userId)}${query}`, { method: 'DELETE' });
}

export function fetchAdminGroups(): Promise<AdminGroup[]> {
	return apiRequest<AdminGroup[]>('/admin/groups');
}

export function deleteAdminGroup(groupId: string): Promise<void> {
	return apiRequest<void>(`/admin/groups/${encodeURIComponent(groupId)}`, { method: 'DELETE' });
}

export function setGroupQuota(groupId: string, quotaBytes: number | null): Promise<void> {
	return apiRequest<void>(`/admin/groups/${encodeURIComponent(groupId)}/quota`, {
		method: 'PUT',
		body: { quota_bytes: quotaBytes }
	});
}

export function fetchServerSettings(): Promise<ServerSettings> {
	return apiRequest<ServerSettings>('/admin/settings');
}

export function saveServerSettings(settings: ServerSettings): Promise<ServerSettings> {
	return apiRequest<ServerSettings>('/admin/settings', { method: 'PUT', body: settings });
}

export type QuotaTarget = ApiResponse<'QuotaTarget'>;

export function applyDefaultQuota(
	target: QuotaTarget,
	includeExistingLimits: boolean
): Promise<{ updated: number; quota_bytes: number }> {
	return apiRequest('/admin/quotas/apply-default', {
		method: 'POST',
		body: { target, include_existing_limits: includeExistingLimits }
	});
}

export function fetchAuditLog(filter: AuditFilter): Promise<AuditPage> {
	const query = new URLSearchParams();
	if (filter.action) query.set('action', filter.action);
	if (filter.actor) query.set('actor', filter.actor);
	if (filter.before) query.set('before', String(filter.before));
	return apiRequest<AuditPage>(`/admin/audit?${query}`);
}

export type PerformanceRange = ApiResponse<'PerformanceRange'>;

export type PerformancePoint = ApiResponse<'SeriesPoint'>;

export type CurrentUsage = ApiResponse<'CurrentUsage'>;

export type Performance = ApiResponse<'Performance'>;

export type AboutServer = ApiResponse<'About'>;

export type VariableStatus = ApiResponse<'VariableStatus'>;

export type EnvironmentVariable = ApiResponse<'EnvironmentVariable'>;

export type MailDeliveryStatus = ApiResponse<'MailDeliveryStatus'>;

export type MailLogEntry = ApiResponse<'MailLogEntry'>;

export function fetchPerformance(range: PerformanceRange): Promise<Performance> {
	return apiRequest<Performance>(`/admin/performance?range=${range}`);
}

export function fetchAbout(): Promise<AboutServer> {
	return apiRequest<AboutServer>('/admin/about');
}

export function fetchMailLog(status: MailDeliveryStatus | null, before: number | null): Promise<MailLogEntry[]> {
	const query = new URLSearchParams();
	if (status) query.set('status', status);
	if (before !== null) query.set('before', String(before));
	const suffix = query.size > 0 ? `?${query}` : '';
	return apiRequest<MailLogEntry[]>(`/admin/mail-log${suffix}`);
}

export type MailSecurity = ApiResponse<'MailSecurity'>;

export type MailStatus = ApiResponse<'MailStatus'>;

export function fetchMailStatus(): Promise<MailStatus> {
	return apiRequest<MailStatus>('/admin/mail');
}

export type MailPreview = ApiResponse<'MailPreview'>;

export function fetchMailPreviews(): Promise<MailPreview[]> {
	return apiRequest<MailPreview[]>('/admin/mail/previews');
}

export function sendTestMail(to: string): Promise<void> {
	return apiRequest<void>('/admin/mail/test', { method: 'POST', body: { to } });
}

export type Invite = ApiResponse<'InviteView'>;

export type InviteRequest = ApiRequest<'InviteRequest'>;

export type CreatedInvite = ApiResponse<'CreatedInvite'>;

export function fetchInvites(): Promise<Invite[]> {
	return apiRequest<Invite[]>('/admin/invites');
}

export function createInvite(request: InviteRequest): Promise<CreatedInvite> {
	return apiRequest<CreatedInvite>('/admin/invites', { method: 'POST', body: request });
}

export function revokeInvite(inviteId: string): Promise<void> {
	return apiRequest<void>(`/admin/invites/${encodeURIComponent(inviteId)}`, { method: 'DELETE' });
}

export type FsckSummary = ApiResponse<'FsckSummary'>;

export type BackupEntry = ApiResponse<'BackupEntry'>;

export type BackupResult = ApiResponse<'BackupResult'>;

export type SiteStorageUsage = ApiResponse<'SiteStorageUsage'>;

export function fetchSiteStorageUsage(): Promise<SiteStorageUsage> {
	return apiRequest<SiteStorageUsage>('/admin/storage/usage');
}

export function checkStorage(repair: boolean): Promise<FsckSummary> {
	return apiRequest<FsckSummary>('/admin/maintenance/fsck', { method: 'POST', body: { repair } });
}

export function rebuildSearchIndex(): Promise<void> {
	return apiRequest<void>('/admin/maintenance/search-index', { method: 'POST' });
}

export function fetchBackups(): Promise<BackupEntry[]> {
	return apiRequest<BackupEntry[]>('/admin/maintenance/backups');
}

export function createBackup(): Promise<BackupResult> {
	return apiRequest<BackupResult>('/admin/maintenance/backups', { method: 'POST' });
}
