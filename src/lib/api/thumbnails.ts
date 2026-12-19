import { getCsrfToken } from './client';

export async function uploadThumbnail(fileId: string, image: Blob): Promise<boolean> {
	const headers: Record<string, string> = { 'Content-Type': 'application/octet-stream' };
	const csrfToken = getCsrfToken();
	if (csrfToken) headers['X-CSRF-Token'] = csrfToken;
	const response = await fetch(`/api/v1/files/${encodeURIComponent(fileId)}/thumbnail`, {
		method: 'PUT',
		headers,
		body: image,
		credentials: 'same-origin'
	});
	return response.ok;
}
