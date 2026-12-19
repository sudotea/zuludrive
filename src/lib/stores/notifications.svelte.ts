import {
	fetchNotifications,
	markAllNotificationsRead,
	markNotificationRead,
	type NotificationItem
} from '$lib/api/notifications';

class NotificationStore {
	items = $state<NotificationItem[]>([]);
	unreadCount = $state(0);
	hasLoaded = $state(false);

	async refresh() {
		try {
			const list = await fetchNotifications();
			this.items = list.items;
			this.unreadCount = list.unread_count;
		} finally {
			this.hasLoaded = true;
		}
	}

	async markRead(notification: NotificationItem) {
		if (notification.is_read) return;
		this.items = this.items.map((item) => (item.id === notification.id ? { ...item, is_read: true } : item));
		this.unreadCount = Math.max(0, this.unreadCount - 1);
		await markNotificationRead(notification.id);
	}

	async markAllRead() {
		this.items = this.items.map((item) => ({ ...item, is_read: true }));
		this.unreadCount = 0;
		await markAllNotificationsRead();
	}
}

export const notifications = new NotificationStore();
