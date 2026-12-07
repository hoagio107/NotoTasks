import { refreshDesktopGoogleToken } from '@/api/googleDesktopOAuth';
import { useAuthStore, type LocalProfile } from '@/stores/useAuthStore';

const TOKEN_REFRESH_SKEW_MS = 60_000;

export function getActiveDesktopProfile(): LocalProfile | null {
  const { accounts, activeAccountId } = useAuthStore.getState();
  if (!activeAccountId) return null;
  return accounts.find((a) => a.id === activeAccountId) ?? null;
}

export async function provideFreshDesktopGoogleToken(
  shouldForceRefresh = false,
): Promise<string | null> {
  const profile = getActiveDesktopProfile();
  if (!profile?.googleDriveConnected) return null;

  const isExpiringSoon =
    !profile.googleTokenExpiresAt ||
    Date.now() + TOKEN_REFRESH_SKEW_MS >= profile.googleTokenExpiresAt;

  if (!shouldForceRefresh && !isExpiringSoon && profile.googleAccessToken) {
    return profile.googleAccessToken;
  }

  if (!profile.googleRefreshToken) {
    return shouldForceRefresh ? null : (profile.googleAccessToken ?? null);
  }

  const refreshed = await refreshDesktopGoogleToken(profile.googleRefreshToken);
  if (!refreshed) return null;

  useAuthStore.getState().updateActiveAccount({
    googleAccessToken: refreshed.accessToken,
    googleTokenExpiresAt: refreshed.expiresAt,
  });
  return refreshed.accessToken;
}
