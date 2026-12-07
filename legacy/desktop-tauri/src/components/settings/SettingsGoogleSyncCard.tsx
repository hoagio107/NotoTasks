import { IconAlertCircle, IconCheck, IconCloud, IconRefresh } from '@tabler/icons-react';
import { useState } from 'react';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/utils';
import {
  clearStoredGoogleOAuthClientConfig,
  getStoredGoogleOAuthClientConfig,
  hasEnvGoogleOAuthClientConfig,
  saveGoogleOAuthClientConfig,
} from '@/api/googleDesktopOAuth';
import {
  connectDesktopGoogleDrive,
  disconnectDesktopGoogleDrive,
  syncDesktopTasksWithDriveNow,
  useDesktopSyncStore,
} from '@/services/desktopSyncOrchestrator';
import { useActiveAccount } from '@/stores/useAuthStore';
import { useTranslation } from '@/i18n';

interface OAuthClientCredentialsFormProps {
  clientId: string;
  clientSecret: string;
  onChangeClientId: (val: string) => void;
  onChangeClientSecret: (val: string) => void;
}

function OAuthClientCredentialsForm({
  clientId,
  clientSecret,
  onChangeClientId,
  onChangeClientSecret,
}: OAuthClientCredentialsFormProps) {
  const { t } = useTranslation();
  return (
    <Box className="flex flex-col gap-2 pt-3 border-t border-border">
      <Flex className="flex-col md:flex-row gap-2">
        <Input
          type="password"
          value={clientId}
          onChange={(e) => onChangeClientId(e.target.value)}
          placeholder={t.settings.sync.clientIdPlaceholder}
          className="flex-1"
        />
        <Input
          type="password"
          value={clientSecret}
          onChange={(e) => onChangeClientSecret(e.target.value)}
          placeholder={t.settings.sync.clientSecretPlaceholder}
          className="md:w-56"
        />
      </Flex>
      <Text className="text-muted-foreground">{t.settings.sync.clientIdHint}</Text>
    </Box>
  );
}

function GoogleAccountActionButton({
  isConnected,
  isSyncing,
  canConnect,
  onConnect,
}: {
  isConnected: boolean;
  isSyncing: boolean;
  canConnect: boolean;
  onConnect: () => void;
}) {
  const { t } = useTranslation();
  if (isConnected) {
    return (
      <Button
        variant="ghost"
        onClick={disconnectDesktopGoogleDrive}
        disabled={isSyncing}
        className="text-destructive hover:bg-destructive/10 hover:text-destructive"
      >
        {t.settings.sync.disconnectGoogle}
      </Button>
    );
  }
  return (
    <Button onClick={onConnect} disabled={isSyncing || !canConnect}>
      {isSyncing ? t.settings.sync.syncing : t.settings.sync.connectGoogle}
    </Button>
  );
}

export function GoogleAccountBanner() {
  const { t } = useTranslation();
  const activeAccount = useActiveAccount();
  const isSyncing = useDesktopSyncStore((s) => s.isSyncing);

  const isEnvConfigured = hasEnvGoogleOAuthClientConfig();
  const initialCfg = getStoredGoogleOAuthClientConfig();
  const [clientId, setClientId] = useState(isEnvConfigured ? '' : initialCfg.clientId);
  const [clientSecret, setClientSecret] = useState(isEnvConfigured ? '' : initialCfg.clientSecret);
  const [localError, setLocalError] = useState('');

  const isConnected = Boolean(activeAccount?.googleDriveConnected);
  const accountLabel = isConnected
    ? (activeAccount?.googleEmail ?? 'Google')
    : t.settings.sync.accountNotConnected;

  const handleConnect = async () => {
    setLocalError('');
    if (isEnvConfigured) {
      clearStoredGoogleOAuthClientConfig();
    } else {
      saveGoogleOAuthClientConfig(clientId, clientSecret);
    }
    try {
      await connectDesktopGoogleDrive();
    } catch (err) {
      setLocalError(err instanceof Error ? err.message : 'Connection failed.');
    }
  };

  return (
    <Box className="border border-border rounded-xl p-4 bg-background shadow-sm flex flex-col gap-3 text-sm">
      <Flex align="center" justify="between" className="gap-4 flex-wrap">
        <Flex align="center" gap="md" className="min-w-0">
          <Box
            className={cn(
              'min-w-9 min-h-9 w-9 h-9 rounded-full flex items-center justify-center border shrink-0',
              isConnected
                ? 'bg-primary/10 text-primary border-primary/20'
                : 'bg-muted text-muted-foreground border-border',
            )}
          >
            {isConnected ? <IconCheck className="w-5 h-5" /> : <IconCloud className="w-5 h-5" />}
          </Box>
          <Text className="font-medium text-foreground truncate">{accountLabel}</Text>
        </Flex>

        <GoogleAccountActionButton
          isConnected={isConnected}
          isSyncing={isSyncing}
          canConnect={isEnvConfigured || Boolean(clientId.trim())}
          onConnect={() => void handleConnect()}
        />
      </Flex>

      {!isConnected && !isEnvConfigured && (
        <OAuthClientCredentialsForm
          clientId={clientId}
          clientSecret={clientSecret}
          onChangeClientId={setClientId}
          onChangeClientSecret={setClientSecret}
        />
      )}

      {localError && (
        <Text className="text-destructive flex items-center gap-2">
          <IconAlertCircle className="w-4 h-4 shrink-0" /> {localError}
        </Text>
      )}
    </Box>
  );
}

export function SettingsGoogleSyncCard() {
  const { t, intlLocale } = useTranslation();
  const activeAccount = useActiveAccount();
  const isSyncing = useDesktopSyncStore((s) => s.isSyncing);
  const lastSyncedAt = useDesktopSyncStore((s) => s.lastSyncedAt);
  const syncError = useDesktopSyncStore((s) => s.syncError);

  const isConnected = Boolean(activeAccount?.googleDriveConnected);
  const displayLastSync = lastSyncedAt ?? activeAccount?.lastDriveSyncAt ?? null;
  const lastSyncText = displayLastSync
    ? `${t.settings.sync.lastSynced}: ${new Date(displayLastSync).toLocaleString(intlLocale)}`
    : t.settings.sync.neverSynced;

  return (
    <Box className="flex flex-col gap-4">
      <GoogleAccountBanner />

      <Box className="border border-border rounded-xl divide-y divide-border bg-background shadow-sm text-sm">
        <Box className="p-4 rounded-t-xl bg-muted/10">
          <Text as="h2" className="font-semibold text-base">
            {t.settings.sync.googleTitle}
          </Text>
          <Text as="p" className="text-muted-foreground mt-1">
            {t.settings.sync.googleSubtitle}
          </Text>
        </Box>

        <Box className="p-4 flex flex-col gap-3">
          <Flex align="center" justify="between" className="gap-4 flex-wrap">
            <Text className="text-muted-foreground">
              {isConnected ? lastSyncText : t.settings.sync.googleTasksConnectFirst}
            </Text>

            {isConnected && (
              <Button
                variant="outline"
                disabled={isSyncing}
                onClick={() => void syncDesktopTasksWithDriveNow()}
              >
                <IconRefresh className={cn('w-4 h-4 mr-1.5', isSyncing && 'animate-spin')} />
                {isSyncing ? t.settings.sync.syncing : t.settings.sync.syncNow}
              </Button>
            )}
          </Flex>

          {syncError && (
            <Text className="text-destructive flex items-center gap-2">
              <IconAlertCircle className="w-4 h-4 shrink-0" /> {syncError}
            </Text>
          )}
        </Box>
      </Box>
    </Box>
  );
}
