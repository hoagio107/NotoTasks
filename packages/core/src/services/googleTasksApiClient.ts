import type { AccessTokenProvider } from './driveSyncManager';
import {
  GOOGLE_TASKS_SCOPE_REQUIRED_ERROR,
  type GoogleListTasksOptions,
  type GoogleTaskListResource,
  type GoogleTaskMutationPayload,
  type GoogleTaskResource,
  type IGoogleTasksApiClient,
} from './googleTasksTypes';

const GOOGLE_TASKS_BASE_URL = 'https://tasks.googleapis.com/tasks/v1';
const MAX_PAGE_GUARD = 50;

function isRecord(val: unknown): val is Record<string, unknown> {
  return typeof val === 'object' && val !== null;
}

function parseTaskListResource(raw: unknown): GoogleTaskListResource | null {
  if (!isRecord(raw) || typeof raw.id !== 'string' || !raw.id) return null;
  return {
    id: raw.id,
    title: typeof raw.title === 'string' ? raw.title : 'Untitled List',
    updated: typeof raw.updated === 'string' ? raw.updated : undefined,
    etag: typeof raw.etag === 'string' ? raw.etag : undefined,
  };
}

function parseTaskResource(raw: unknown): GoogleTaskResource | null {
  if (!isRecord(raw) || typeof raw.id !== 'string' || !raw.id) return null;
  const status = raw.status === 'completed' ? 'completed' : 'needsAction';
  return {
    id: raw.id,
    title: typeof raw.title === 'string' ? raw.title : '',
    notes: typeof raw.notes === 'string' ? raw.notes : undefined,
    status,
    due: typeof raw.due === 'string' ? raw.due : undefined,
    completed: typeof raw.completed === 'string' ? raw.completed : undefined,
    deleted: typeof raw.deleted === 'boolean' ? raw.deleted : undefined,
    hidden: typeof raw.hidden === 'boolean' ? raw.hidden : undefined,
    parent: typeof raw.parent === 'string' ? raw.parent : undefined,
    position: typeof raw.position === 'string' ? raw.position : undefined,
    updated: typeof raw.updated === 'string' ? raw.updated : undefined,
    etag: typeof raw.etag === 'string' ? raw.etag : undefined,
  };
}

async function isInsufficientScopeResponse(res: Response): Promise<boolean> {
  if (res.status !== 403) return false;
  try {
    const text = await res.text();
    const lower = text.toLowerCase();
    return (
      lower.includes('insufficient') ||
      lower.includes('access_token_scope_insufficient') ||
      lower.includes('scope')
    );
  } catch (err) {
    console.warn('[GoogleTasksApiClient] Failed reading 403 error body:', err);
    return false;
  }
}

export class GoogleTasksApiClient implements IGoogleTasksApiClient {
  private accessToken: string | null = null;
  private tokenProvider: AccessTokenProvider | null = null;

  public setAccessToken(token: string | null): void {
    this.accessToken = token;
  }

  public setTokenProvider(provider: AccessTokenProvider | null): void {
    this.tokenProvider = provider;
  }

  private async ensureAccessToken(shouldForceRefresh = false): Promise<string> {
    if (shouldForceRefresh && this.tokenProvider) {
      const refreshed = await this.tokenProvider(true);
      if (refreshed) {
        this.accessToken = refreshed;
        return refreshed;
      }
    }
    if (this.accessToken) return this.accessToken;
    if (this.tokenProvider) {
      const resolved = await this.tokenProvider(false);
      if (resolved) {
        this.accessToken = resolved;
        return resolved;
      }
    }
    throw new Error('NO_TOKEN');
  }

  private async fetchTasksApi(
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
    if (res.ok) return res;

    if (res.status === 401) {
      if (!hasRetriedAuth && this.tokenProvider) {
        this.accessToken = null;
        const refreshed = await this.tokenProvider(true);
        if (refreshed) {
          this.accessToken = refreshed;
          return this.fetchTasksApi(url, options, true);
        }
      }
      throw new Error('UNAUTHORIZED');
    }

    if (await isInsufficientScopeResponse(res)) {
      throw new Error(GOOGLE_TASKS_SCOPE_REQUIRED_ERROR);
    }

    throw new Error(`Google Tasks API Error: ${res.status} ${res.statusText}`);
  }

  private async fetchPaginatedItems<T>(
    buildUrl: (pageToken?: string) => string,
    parseItem: (raw: unknown) => T | null,
  ): Promise<T[]> {
    const results: T[] = [];
    let pageToken: string | undefined;

    for (let page = 0; page < MAX_PAGE_GUARD; page += 1) {
      const res = await this.fetchTasksApi(buildUrl(pageToken));
      const data: unknown = await res.json();
      if (!isRecord(data)) break;

      const rawItems = Array.isArray(data.items) ? data.items : [];
      for (const item of rawItems) {
        const parsed = parseItem(item);
        if (parsed) results.push(parsed);
      }

      pageToken =
        typeof data.nextPageToken === 'string' && data.nextPageToken
          ? data.nextPageToken
          : undefined;
      if (!pageToken) break;
    }

    return results;
  }

  public async listTaskLists(): Promise<GoogleTaskListResource[]> {
    return this.fetchPaginatedItems((pageToken) => {
      const params = new URLSearchParams({ maxResults: '100' });
      if (pageToken) params.set('pageToken', pageToken);
      return `${GOOGLE_TASKS_BASE_URL}/users/@me/lists?${params.toString()}`;
    }, parseTaskListResource);
  }

  public async listTasks(
    taskListId: string,
    options: GoogleListTasksOptions = {},
  ): Promise<GoogleTaskResource[]> {
    const encodedListId = encodeURIComponent(taskListId);
    return this.fetchPaginatedItems((pageToken) => {
      const params = new URLSearchParams({
        maxResults: '100',
        showCompleted: String(options.showCompleted ?? true),
        showHidden: String(options.showHidden ?? true),
        showDeleted: String(options.showDeleted ?? true),
      });
      if (options.updatedMin) params.set('updatedMin', options.updatedMin);
      if (pageToken) params.set('pageToken', pageToken);
      return `${GOOGLE_TASKS_BASE_URL}/lists/${encodedListId}/tasks?${params.toString()}`;
    }, parseTaskResource);
  }

  public async insertTask(
    taskListId: string,
    payload: GoogleTaskMutationPayload,
    parentGoogleTaskId?: string,
  ): Promise<GoogleTaskResource> {
    const encodedListId = encodeURIComponent(taskListId);
    const params = new URLSearchParams();
    if (parentGoogleTaskId) params.set('parent', parentGoogleTaskId);
    const querySuffix = params.toString() ? `?${params.toString()}` : '';

    const res = await this.fetchTasksApi(
      `${GOOGLE_TASKS_BASE_URL}/lists/${encodedListId}/tasks${querySuffix}`,
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json; charset=UTF-8' },
        body: JSON.stringify(payload),
      },
    );
    const data: unknown = await res.json();
    const parsed = parseTaskResource(data);
    if (!parsed) throw new Error('Invalid Google Tasks insert response');
    return parsed;
  }

  public async patchTask(
    taskListId: string,
    googleTaskId: string,
    payload: GoogleTaskMutationPayload,
  ): Promise<GoogleTaskResource> {
    const url = `${GOOGLE_TASKS_BASE_URL}/lists/${encodeURIComponent(taskListId)}/tasks/${encodeURIComponent(googleTaskId)}`;
    const res = await this.fetchTasksApi(url, {
      method: 'PATCH',
      headers: { 'Content-Type': 'application/json; charset=UTF-8' },
      body: JSON.stringify(payload),
    });
    const data: unknown = await res.json();
    const parsed = parseTaskResource(data);
    if (!parsed) throw new Error('Invalid Google Tasks patch response');
    return parsed;
  }

  public async moveTask(
    taskListId: string,
    googleTaskId: string,
    parentGoogleTaskId?: string,
  ): Promise<GoogleTaskResource> {
    const params = new URLSearchParams();
    if (parentGoogleTaskId) params.set('parent', parentGoogleTaskId);
    const suffix = params.toString() ? `?${params.toString()}` : '';
    const url = `${GOOGLE_TASKS_BASE_URL}/lists/${encodeURIComponent(taskListId)}/tasks/${encodeURIComponent(googleTaskId)}/move${suffix}`;
    const res = await this.fetchTasksApi(url, { method: 'POST' });
    const data: unknown = await res.json();
    const parsed = parseTaskResource(data);
    if (!parsed) throw new Error('Invalid Google Tasks move response');
    return parsed;
  }

  public async deleteTask(taskListId: string, googleTaskId: string): Promise<void> {
    const token = await this.ensureAccessToken(false);
    const url = `${GOOGLE_TASKS_BASE_URL}/lists/${encodeURIComponent(taskListId)}/tasks/${encodeURIComponent(googleTaskId)}`;
    const res = await fetch(url, {
      method: 'DELETE',
      headers: { Authorization: `Bearer ${token}` },
    });
    if (res.ok || res.status === 404 || res.status === 410) return;

    if (res.status === 401 && this.tokenProvider) {
      this.accessToken = null;
      const refreshed = await this.tokenProvider(true);
      if (refreshed) {
        this.accessToken = refreshed;
        const retryRes = await fetch(url, {
          method: 'DELETE',
          headers: { Authorization: `Bearer ${refreshed}` },
        });
        if (retryRes.ok || retryRes.status === 404 || retryRes.status === 410) return;
      }
      throw new Error('UNAUTHORIZED');
    }

    if (await isInsufficientScopeResponse(res)) {
      throw new Error(GOOGLE_TASKS_SCOPE_REQUIRED_ERROR);
    }

    throw new Error(`Google Tasks delete error: ${res.status} ${res.statusText}`);
  }
}

export const googleTasksApiClient = new GoogleTasksApiClient();
