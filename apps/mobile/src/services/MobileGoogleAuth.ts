import { Linking, TurboModuleRegistry } from 'react-native';
import AsyncStorage from '@react-native-async-storage/async-storage';
import type { GoogleSignin } from '@react-native-google-signin/google-signin';
import { GOOGLE_TASKS_OAUTH_SCOPE } from '@notoplus/core';

type GoogleSigninClient = typeof GoogleSignin;

const SCOPES = [
  'https://www.googleapis.com/auth/drive.file',
  GOOGLE_TASKS_OAUTH_SCOPE,
  'email',
  'profile',
];
const ACCESS_TOKEN_KEY = 'google_access_token';
const WEB_CLIENT_ID = (process.env.EXPO_PUBLIC_GOOGLE_WEB_CLIENT_ID ?? '').trim();

let cachedClient: GoogleSigninClient | null = null;
let hasConfiguredClient = false;

async function resolveGoogleSignin(): Promise<GoogleSigninClient | null> {
  if (!TurboModuleRegistry.get('RNGoogleSignin')) {
    return null;
  }
  if (!WEB_CLIENT_ID) {
    console.warn('[MobileGoogleAuth] Missing EXPO_PUBLIC_GOOGLE_WEB_CLIENT_ID in apps/mobile/.env.local');
    return null;
  }
  if (!cachedClient) {
    const mod = await import('@react-native-google-signin/google-signin');
    cachedClient = mod.GoogleSignin;
  }
  if (!hasConfiguredClient) {
    cachedClient.configure({
      scopes: SCOPES,
      webClientId: WEB_CLIENT_ID,
      offlineAccess: false,
      forceCodeForRefreshToken: true,
    });
    hasConfiguredClient = true;
  }
  return cachedClient;
}

export class MobileGoogleAuth {
  async init(): Promise<void> {
    try {
      const client = await resolveGoogleSignin();
      if (!client) return;
      await client.hasPlayServices({ showPlayServicesUpdateDialog: true });
    } catch (err) {
      console.warn('Google Play Services check failed', err);
    }
  }

  async signIn(): Promise<{ accessToken: string | null }> {
    try {
      const client = await resolveGoogleSignin();
      if (!client) return { accessToken: null };
      await client.hasPlayServices();
      const response: unknown = await client.signIn();
      if (
        typeof response === 'object' &&
        response !== null &&
        'type' in response &&
        (response as { type?: unknown }).type === 'cancelled'
      ) {
        return { accessToken: null };
      }
      const tokens = await client.getTokens();
      if (tokens.accessToken) {
        await AsyncStorage.setItem(ACCESS_TOKEN_KEY, tokens.accessToken);
        return { accessToken: tokens.accessToken };
      }
      return { accessToken: null };
    } catch (err) {
      console.warn('Google sign-in failed', err);
      return { accessToken: null };
    }
  }

  async refreshAccessToken(shouldClearCached = false): Promise<string | null> {
    try {
      const client = await resolveGoogleSignin();
      if (!client) return null;
      if (shouldClearCached) {
        const cached = await AsyncStorage.getItem(ACCESS_TOKEN_KEY);
        if (cached) {
          try {
            await client.clearCachedAccessToken(cached);
          } catch (clearErr) {
            console.warn('Failed clearing cached Google access token', clearErr);
          }
        }
      }
      const currentUser = client.getCurrentUser();
      if (!currentUser) {
        await client.signInSilently();
      }
      const tokens = await client.getTokens();
      if (tokens.accessToken) {
        await AsyncStorage.setItem(ACCESS_TOKEN_KEY, tokens.accessToken);
        return tokens.accessToken;
      }
      return null;
    } catch (err) {
      console.warn('Silent token refresh failed', err);
      return null;
    }
  }

  async getAccessToken(forceRefresh = false): Promise<string | null> {
    if (forceRefresh) {
      return this.refreshAccessToken(true);
    }

    const refreshed = await this.refreshAccessToken(false);
    if (refreshed) return refreshed;

    try {
      return await AsyncStorage.getItem(ACCESS_TOKEN_KEY);
    } catch (err) {
      console.warn('Failed reading cached Google access token', err);
      return null;
    }
  }

  async hasStoredConnection(): Promise<boolean> {
    try {
      const client = await resolveGoogleSignin();
      if (client?.getCurrentUser()) return true;
      const stored = await AsyncStorage.getItem(ACCESS_TOKEN_KEY);
      return Boolean(stored);
    } catch (err) {
      console.warn('Failed checking stored Google connection', err);
      return false;
    }
  }

  async requestGoogleTasksScope(): Promise<string | null> {
    try {
      const client = await resolveGoogleSignin();
      if (!client) return null;
      await client.addScopes({ scopes: [GOOGLE_TASKS_OAUTH_SCOPE] });
      return await this.refreshAccessToken(true);
    } catch (err) {
      console.warn('Incremental Google Tasks scope request failed, falling back to signIn', err);
      const signedIn = await this.signIn();
      return signedIn.accessToken;
    }
  }

  async signOut(): Promise<void> {
    try {
      await AsyncStorage.removeItem(ACCESS_TOKEN_KEY);
      const client = await resolveGoogleSignin();
      if (!client) return;
      await client.revokeAccess();
      await client.signOut();
    } catch (err) {
      console.warn('Google sign out encountered an issue', err);
      await AsyncStorage.removeItem(ACCESS_TOKEN_KEY);
    }
  }
}

export async function openExternalUrl(url: string): Promise<void> {
  const canOpen = await Linking.canOpenURL(url);
  if (!canOpen) {
    throw new Error(`Cannot open URL: ${url}`);
  }
  await Linking.openURL(url);
}

export const mobileGoogleAuth = new MobileGoogleAuth();
