import { apiRequest } from './client';
import type { ApiResponse } from './types';

export type BrandingVersions = ApiResponse<'AssetVersions'>;

export type SiteInfo = ApiResponse<'SiteInfo'>;

export type BrandingAsset = 'logo' | 'favicon';

export function fetchSiteInfo(): Promise<SiteInfo> {
	return apiRequest<SiteInfo>('/site');
}

export function brandingAssetUrl(asset: BrandingAsset, version: number): string {
	return `/api/v1/branding/${asset}?v=${version}`;
}
