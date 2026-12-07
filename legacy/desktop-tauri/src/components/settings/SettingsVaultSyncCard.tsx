import { IconAlertCircle, IconFolder, IconLoader2 } from '@tabler/icons-react';
import { useState } from 'react';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import {
  migrateWorkspaceToVaultDirectory,
  pickVaultDirectory,
} from '@/api/vaultAdapter';
import { invalidateDbDirsCache } from '@/api/db/helpers';
import { useActiveAccount, useAuthStore } from '@/stores/useAuthStore';
import { useDialogStore } from '@/stores/useDialogStore';
import { useTranslation } from '@/i18n';

const VAULT_RELOAD_DELAY_MS = 1200;

export function SettingsVaultSyncCard() {
  const { t } = useTranslation();
  const activeAccount = useActiveAccount();
  const updateActiveAccount = useAuthStore((s) => s.updateActiveAccount);

  const [isMigrating, setIsMigrating] = useState(false);
  const [statusMessage, setStatusMessage] = useState('');
  const [errorMsg, setErrorMsg] = useState('');

  const syncDir = activeAccount?.syncDir;

  const handleSelectFolder = async () => {
    setErrorMsg('');
    try {
      const selected = await pickVaultDirectory(t.settings.sync.vaultTitle);
      if (!selected) return;

      setIsMigrating(true);
      setStatusMessage(t.settings.sync.movingVault);

      await migrateWorkspaceToVaultDirectory(selected);
      updateActiveAccount({ syncDir: selected });
      invalidateDbDirsCache();

      setStatusMessage(t.settings.sync.vaultMovedReloading);
      setTimeout(() => {
        setIsMigrating(false);
        window.location.reload();
      }, VAULT_RELOAD_DELAY_MS);
    } catch (err) {
      console.error('[SettingsVaultSyncCard] Vault migration failed:', err);
      setErrorMsg(err instanceof Error ? err.message : 'Failed to migrate workspace vault');
      setIsMigrating(false);
    }
  };

  const handleDisconnect = async () => {
    const confirmed = await useDialogStore.getState().confirm(t.settings.sync.confirmDisconnectVault, {
      title: t.settings.sync.disconnectVault,
      confirmText: t.common.confirm,
      cancelText: t.common.cancel,
    });
    if (confirmed) {
      updateActiveAccount({ syncDir: undefined });
      invalidateDbDirsCache();
      window.location.reload();
    }
  };

  return (
    <Box className="border border-border rounded-xl divide-y divide-border bg-background shadow-sm text-sm">
      <Box className="p-4 rounded-t-xl bg-muted/10">
        <Text as="h2" className="font-semibold text-base">
          {t.settings.sync.vaultTitle}
        </Text>
        <Text as="p" className="text-muted-foreground mt-1">
          {t.settings.sync.vaultSubtitle}
        </Text>
      </Box>

      <Box className="p-4 flex flex-col gap-4">
        <Flex align="center" justify="between" className="gap-4 flex-wrap">
          <Flex align="center" gap="md" className="min-w-0 flex-1">
            <Box className="min-w-9 min-h-9 w-9 h-9 bg-primary/10 text-primary rounded-full flex items-center justify-center border border-primary/20 shrink-0">
              <IconFolder className="w-5 h-5" />
            </Box>
            <Box className="flex flex-col gap-0.5 min-w-0">
              <Text className="font-medium text-foreground">
                {t.settings.sync.vaultLocatedAt}
              </Text>
              <Text
                className="text-muted-foreground truncate"
                title={syncDir ?? t.settings.sync.usingLocalAppData}
              >
                {syncDir ?? t.settings.sync.usingLocalAppData}
              </Text>
            </Box>
          </Flex>

          <Flex align="center" gap="sm">
            <Button
              variant={syncDir ? 'outline' : 'default'}
              onClick={() => void handleSelectFolder()}
              disabled={isMigrating}
            >
              {syncDir ? t.settings.sync.moveVault : t.settings.sync.selectFolder}
            </Button>
            {syncDir && (
              <Button
                variant="ghost"
                onClick={() => void handleDisconnect()}
                disabled={isMigrating}
                className="text-destructive hover:bg-destructive/10 hover:text-destructive"
              >
                {t.settings.sync.disconnectVault}
              </Button>
            )}
          </Flex>
        </Flex>

        {isMigrating && (
          <Text className="text-muted-foreground flex items-center gap-2">
            <IconLoader2 className="w-4 h-4 animate-spin" /> {statusMessage}
          </Text>
        )}
        {errorMsg && (
          <Text className="text-destructive flex items-center gap-2">
            <IconAlertCircle className="w-4 h-4 shrink-0" /> {errorMsg}
          </Text>
        )}
      </Box>
    </Box>
  );
}
