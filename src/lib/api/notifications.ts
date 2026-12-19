import { apiRequest } from './client';
import type { ApiResponse } from './types';

export type NotificationItem = ApiResponse<'NotificationView'>;

export type NotificationList = ApiResponse<'NotificationList'>;

export type ActivityEntry = ApiResponse<'ActivityView'>;

export function fetchNotifications(): Promise<NotificationList> {
	return apiRequest<NotificationList>('/notifications');
}

export function markNotificationRead(notificationId: string): Promise<void> {
	return apiRequest<void>(`/notifications/${encodeURIComponent(notificationId)}/read`, { method: 'POST' });
}

export function markAllNotificationsRead(): Promise<void> {
	return apiRequest<void>('/notifications/read', { method: 'POST' });
}

export function fetchActivity(nodeId: string): Promise<ActivityEntry[]> {
	return apiRequest<ActivityEntry[]>(`/nodes/${encodeURIComponent(nodeId)}/activity`);
}
