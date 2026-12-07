import type { EntityTombstones } from './syncReconciler';

export interface DriveSyncOptions {
  accessToken: string;
}

export type AccessTokenProvider = (shouldForceRefresh?: boolean) => Promise<string | null>;

export interface SyncData {
  schemaVersion?: number;
  tasks: unknown[];
  projects: unknown[];
  tags?: unknown[];
  tombstones?: EntityTombstones;
  updatedAt?: number;
}

export interface DriveFileMeta {
  id: string;
  name?: string;
  modifiedTimeMs?: number;
}

interface DriveFilesApiResponse {
  files?: Array<{
    id?: unknown;
    name?: unknown;
    modifiedTime?: unknown;
  }>;
}

const DRIVE_FILE_NAME = 'notoplus_data.json';

function isRecord(val: unknown): val is Record<string, unknown> {
  return typeof val === 'object' && val !== null;
}

function isDriveFileList(val: unknown): val is DriveFilesApiResponse {
  if (!isRecord(val)) return false;
  return val.files === undefined || Array.isArray(val.files);
}

function isSyncData(val: unknown): val is SyncData {
  if (!isRecord(val)) return false;
  return Array.isArray(val.tasks) && Array.isArray(val.projects);
}

function escapeDriveQueryLiteral(value: string): string {
  return value.replace(/\\/g, '\\\\').replace(/'/g, "\\'");
}

function buildMultipartRelatedPayload(
  metadata: Record<string, unknown>,
  payloadBody: string,
  payloadContentType = 'application/json; charset=UTF-8',
): {
  contentType: string;
  body: string;
} {
  // Raw multipart/related string avoids Web-only Blob/FormData incompatibilities on Android RN.
  const boundary = `notoplus_boundary_${Date.now()}`;
  const body =
    `--${boundary}\r\n` +
    'Content-Type: application/json; charset=UTF-8\r\n\r\n' +
    `${JSON.stringify(metadata)}\r\n` +
    `--${boundary}\r\n` +
    `Content-Type: ${payloadContentType}\r\n\r\n` +
    `${payloadBody}\r\n` +
    `--${boundary}--`;

  return {
    contentType: `multipart/related; boundary=${boundary}`,
    body,
  };
}

export class DriveSyncManager {
  private accessToken: string | null = null;
  private tokenProvider: AccessTokenProvider | null = null;

  public setAccessToken(token: string | null): void {
    this.accessToken = token;
  }

  public setTokenProvider(provider: AccessTokenProvider | null): void {
    this.tokenProvider = provider;
  }

  public hasToken(): boolean {
    return Boolean(this.accessToken) || Boolean(this.tokenProvider);
  }

  private async ensureAccessToken(shouldForceRefresh = false): Promise<string> {
    if (shouldForceRefresh && this.tokenProvider) {
      const refreshed = await this.tokenProvider(true);
      if (refreshed) {
        this.accessToken = refreshed;
        return refreshed;
      }
    }
    if (this.accessToken) {
      return this.accessToken;
    }
    if (this.tokenProvider) {
      const resolved = await this.tokenProvider(false);
      if (resolved) {
        this.accessToken = resolved;
        return resolved;
      }
    }
    throw new Error('No Google Drive access token');
  }

  private async fetchApi(
    url: string,
    options: RequestInit = {},
    hasRetriedAuth = false,
  ): Promise<Response> {
    const token = await this.ensureAccessToken(false);
    const headers: Record<string, string> = {
      ...(options.headers as Record<string, string> | undefined),
      Authorization: `Bearer ${token}`,
    };
    const res = await fetch(url, { ...options, headers });
    if (!res.ok) {
      if (res.status === 401) {
        if (!hasRetriedAuth && this.tokenProvider) {
          this.accessToken = null;
          const refreshed = await this.tokenProvider(true);
          if (refreshed) {
            this.accessToken = refreshed;
            return this.fetchApi(url, options, true);
          }
        }
        throw new Error('UNAUTHORIZED');
      }
      throw new Error(`Google Drive API Error: ${res.status} ${res.statusText}`);
    }
    return res;
  }

  public async findDriveFile(fileName: string): Promise<DriveFileMeta | null> {
    const safeName = escapeDriveQueryLiteral(fileName);
    const q = encodeURIComponent(`name='${safeName}' and trashed=false`);
    const url =
      `https://www.googleapis.com/drive/v3/files?q=${q}` +
      '&spaces=drive&orderBy=modifiedTime%20desc&pageSize=5&fields=files(id,name,modifiedTime)';
    const res = await this.fetchApi(url);
    const data: unknown = await res.json();

    if (!isDriveFileList(data) || !data.files || data.files.length === 0) {
      return null;
    }

    const first = data.files[0];
    if (typeof first.id !== 'string' || !first.id) {
      return null;
    }

    const parsedModified =
      typeof first.modifiedTime === 'string' ? Date.parse(first.modifiedTime) : NaN;

    return {
      id: first.id,
      name: typeof first.name === 'string' ? first.name : undefined,
      modifiedTimeMs: Number.isNaN(parsedModified) ? undefined : parsedModified,
    };
  }

  public async getFileId(): Promise<string | null> {
    const meta = await this.findDriveFile(DRIVE_FILE_NAME);
    return meta ? meta.id : null;
  }

  public async getSyncFileMeta(): Promise<DriveFileMeta | null> {
    return this.findDriveFile(DRIVE_FILE_NAME);
  }

  public async pullFromDrive(): Promise<SyncData | null> {
    const fileId = await this.getFileId();
    if (!fileId) return null;

    const url = `https://www.googleapis.com/drive/v3/files/${fileId}?alt=media`;
    const res = await this.fetchApi(url);
    const data: unknown = await res.json();
    if (!isSyncData(data)) {
      throw new Error('Invalid remote sync payload format');
    }
    return data;
  }

  public async pushToDrive(data: SyncData): Promise<void> {
    const fileId = await this.getFileId();
    const jsonString = JSON.stringify({
      schemaVersion: data.schemaVersion ?? 2,
      ...data,
      updatedAt: data.updatedAt ?? Date.now(),
    });
    const metadata = {
      name: DRIVE_FILE_NAME,
      mimeType: 'application/json',
    };
    const { contentType, body } = buildMultipartRelatedPayload(metadata, jsonString);

    const url = fileId
      ? `https://www.googleapis.com/upload/drive/v3/files/${fileId}?uploadType=multipart`
      : 'https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart';

    await this.fetchApi(url, {
      method: fileId ? 'PATCH' : 'POST',
      headers: { 'Content-Type': contentType },
      body,
    });
  }

  public async pullFileFromDrive(fileName: string): Promise<Blob | null> {
    const meta = await this.findDriveFile(fileName);
    if (!meta) return null;

    const downloadUrl = `https://www.googleapis.com/drive/v3/files/${meta.id}?alt=media`;
    const res = await this.fetchApi(downloadUrl);
    return res.blob();
  }

  public async pushTextFileToDrive(
    fileName: string,
    contents: string,
    mimeType = 'application/json; charset=UTF-8',
  ): Promise<void> {
    const meta = await this.findDriveFile(fileName);
    const metadata = { name: fileName, mimeType };
    const { contentType, body } = buildMultipartRelatedPayload(metadata, contents, mimeType);
    const url = meta
      ? `https://www.googleapis.com/upload/drive/v3/files/${meta.id}?uploadType=multipart`
      : 'https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart';

    await this.fetchApi(url, {
      method: meta ? 'PATCH' : 'POST',
      headers: { 'Content-Type': contentType },
      body,
    });
  }
}

export const driveSyncManager = new DriveSyncManager();
