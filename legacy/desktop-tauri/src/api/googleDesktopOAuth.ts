import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { openUrl } from '@tauri-apps/plugin-opener';
import { generateId, GOOGLE_TASKS_OAUTH_SCOPE } from '@notoplus/core';

const CLIENT_ID_STORAGE_KEY = 'notoplus-google-oauth-client-id';
const CLIENT_SECRET_STORAGE_KEY = 'notoplus-google-oauth-client-secret';
const OAUTH_CALLBACK_TIMEOUT_MS = 185_000;
const GOOGLE_OAUTH_SCOPES = `openid email profile https://www.googleapis.com/auth/drive.file ${GOOGLE_TASKS_OAUTH_SCOPE}`;

interface OAuthCallbackPayload {
  query?: string | null;
  code?: string | null;
  state?: string | null;
  error?: string | null;
}

function parseOAuthCallbackPayload(payload: OAuthCallbackPayload | null | undefined): {
  code: string;
  state: string;
  error: string;
} {
  if (!payload) return { code: '', state: '', error: '' };
  const rawQuery = typeof payload.query === 'string' ? payload.query.replace(/^\?/, '') : '';
  const params = new URLSearchParams(rawQuery);
  return {
    code: (params.get('code') ?? payload.code ?? '').trim(),
    state: (params.get('state') ?? payload.state ?? '').trim(),
    error: (params.get('error') ?? payload.error ?? '').trim(),
  };
}

export interface DesktopGoogleTokens {
  accessToken: string;
  refreshToken?: string;
  expiresAt: number;
  email?: string;
}

function readEnvGoogleOAuthClientConfig(): { clientId: string; clientSecret: string } {
  const envMeta = (import.meta as unknown as { env?: Record<string, string | undefined> }).env;
  return {
    clientId: envMeta?.VITE_GOOGLE_DESKTOP_CLIENT_ID?.trim() ?? '',
    clientSecret: envMeta?.VITE_GOOGLE_DESKTOP_CLIENT_SECRET?.trim() ?? '',
  };
}

export function hasEnvGoogleOAuthClientConfig(): boolean {
  return Boolean(readEnvGoogleOAuthClientConfig().clientId);
}

export function getStoredGoogleOAuthClientConfig(): { clientId: string; clientSecret: string } {
  const envCfg = readEnvGoogleOAuthClientConfig();
  if (envCfg.clientId) {
    return envCfg;
  }
  const storedId =
    typeof window !== 'undefined' ? (window.localStorage.getItem(CLIENT_ID_STORAGE_KEY) ?? '') : '';
  const storedSecret =
    typeof window !== 'undefined'
      ? (window.localStorage.getItem(CLIENT_SECRET_STORAGE_KEY) ?? '')
      : '';
  return {
    clientId: storedId.trim(),
    clientSecret: storedSecret.trim(),
  };
}

export function clearStoredGoogleOAuthClientConfig(): void {
  if (typeof window === 'undefined') return;
  window.localStorage.removeItem(CLIENT_ID_STORAGE_KEY);
  window.localStorage.removeItem(CLIENT_SECRET_STORAGE_KEY);
}

export function saveGoogleOAuthClientConfig(clientId: string, clientSecret: string): void {
  if (typeof window === 'undefined') return;
  window.localStorage.setItem(CLIENT_ID_STORAGE_KEY, clientId.trim());
  window.localStorage.setItem(CLIENT_SECRET_STORAGE_KEY, clientSecret.trim());
}

function toBase64Url(bytes: Uint8Array): string {
  let binary = '';
  for (let i = 0; i < bytes.length; i++) {
    binary += String.fromCharCode(bytes[i]);
  }
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

async function createPkcePair(): Promise<{ verifier: string; challenge: string }> {
  const randomBytes = new Uint8Array(32);
  crypto.getRandomValues(randomBytes);
  const verifier = toBase64Url(randomBytes);
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(verifier));
  const challenge = toBase64Url(new Uint8Array(digest));
  return { verifier, challenge };
}

async function fetchGoogleUserEmail(accessToken: string): Promise<string | undefined> {
  try {
    const res = await fetch('https://www.googleapis.com/oauth2/v3/userinfo', {
      headers: { Authorization: `Bearer ${accessToken}` },
    });
    if (!res.ok) return undefined;
    const data = (await res.json()) as Record<string, unknown>;
    return typeof data.email === 'string' ? data.email : undefined;
  } catch (err) {
    console.warn('[googleDesktopOAuth] Failed to fetch user email:', err);
    return undefined;
  }
}

async function listenForOAuthAuthorizationCode(
  stateToken: string,
  authUrl: string,
): Promise<string> {
  let resolveCode!: (code: string) => void;
  let rejectCode!: (err: Error) => void;
  const codePromise = new Promise<string>((resolve, reject) => {
    resolveCode = resolve;
    rejectCode = reject;
  });

  let unlistenFn: (() => void) | null = null;
  const timeoutId = setTimeout(() => {
    unlistenFn?.();
    rejectCode(new Error('Google sign-in timed out.'));
  }, OAUTH_CALLBACK_TIMEOUT_MS);

  unlistenFn = await listen<OAuthCallbackPayload>('google-oauth-callback', (event) => {
    const parsed = parseOAuthCallbackPayload(event.payload);
    if (parsed.state && parsed.state !== stateToken) {
      return;
    }
    clearTimeout(timeoutId);
    unlistenFn?.();
    if (parsed.error) {
      rejectCode(new Error(`Google OAuth error: ${parsed.error}`));
      return;
    }
    if (parsed.state !== stateToken || !parsed.code) {
      rejectCode(new Error('Invalid OAuth callback state or missing authorization code.'));
      return;
    }
    resolveCode(parsed.code);
  });

  try {
    await openUrl(authUrl);
  } catch (err) {
    clearTimeout(timeoutId);
    unlistenFn();
    throw err;
  }

  return codePromise;
}

export async function signInDesktopGooglePKCE(): Promise<DesktopGoogleTokens> {
  if (!isTauri()) {
    throw new Error('Google Desktop OAuth requires the Tauri runtime.');
  }
  const { clientId, clientSecret } = getStoredGoogleOAuthClientConfig();
  if (!clientId) {
    throw new Error('Missing Google Desktop OAuth Client ID.');
  }

  const port = await invoke<number>('prepare_google_oauth_loopback');
  const redirectUri = `http://127.0.0.1:${port}/oauth2callback`;
  const stateToken = generateId();
  const { verifier, challenge } = await createPkcePair();

  const authParams = new URLSearchParams({
    client_id: clientId,
    redirect_uri: redirectUri,
    response_type: 'code',
    scope: GOOGLE_OAUTH_SCOPES,
    code_challenge: challenge,
    code_challenge_method: 'S256',
    access_type: 'offline',
    prompt: 'consent',
    state: stateToken,
  });

  const authCode = await listenForOAuthAuthorizationCode(
    stateToken,
    `https://accounts.google.com/o/oauth2/v2/auth?${authParams.toString()}`,
  );

  const tokenParams = new URLSearchParams({
    client_id: clientId,
    code: authCode,
    code_verifier: verifier,
    grant_type: 'authorization_code',
    redirect_uri: redirectUri,
  });
  if (clientSecret) {
    tokenParams.set('client_secret', clientSecret);
  }

  const tokenRes = await fetch('https://oauth2.googleapis.com/token', {
    method: 'POST',
    headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
    body: tokenParams.toString(),
  });
  if (!tokenRes.ok) {
    const errText = await tokenRes.text();
    throw new Error(`Token exchange failed (${tokenRes.status}): ${errText}`);
  }

  const tokenJson = (await tokenRes.json()) as Record<string, unknown>;
  const accessToken = typeof tokenJson.access_token === 'string' ? tokenJson.access_token : '';
  if (!accessToken) {
    throw new Error('Google token response did not include access_token.');
  }
  const expiresInSec = typeof tokenJson.expires_in === 'number' ? tokenJson.expires_in : 3600;
  const refreshToken =
    typeof tokenJson.refresh_token === 'string' ? tokenJson.refresh_token : undefined;
  const email = await fetchGoogleUserEmail(accessToken);

  return {
    accessToken,
    refreshToken,
    expiresAt: Date.now() + expiresInSec * 1000,
    email,
  };
}

export async function refreshDesktopGoogleToken(refreshToken: string): Promise<{
  accessToken: string;
  expiresAt: number;
} | null> {
  const { clientId, clientSecret } = getStoredGoogleOAuthClientConfig();
  if (!clientId || !refreshToken) return null;

  const body = new URLSearchParams({
    client_id: clientId,
    refresh_token: refreshToken,
    grant_type: 'refresh_token',
  });
  if (clientSecret) {
    body.set('client_secret', clientSecret);
  }

  try {
    const res = await fetch('https://oauth2.googleapis.com/token', {
      method: 'POST',
      headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
      body: body.toString(),
    });
    if (!res.ok) return null;
    const json = (await res.json()) as Record<string, unknown>;
    if (typeof json.access_token !== 'string' || !json.access_token) return null;
    const expiresInSec = typeof json.expires_in === 'number' ? json.expires_in : 3600;
    return {
      accessToken: json.access_token,
      expiresAt: Date.now() + expiresInSec * 1000,
    };
  } catch (err) {
    console.warn('[googleDesktopOAuth] Token refresh failed:', err);
    return null;
  }
}

