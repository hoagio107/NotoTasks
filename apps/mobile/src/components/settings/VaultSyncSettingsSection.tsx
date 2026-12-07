import React, { useMemo } from 'react';
import { useDiaryStore, useNotesStore } from '@notoplus/notes';
import {
  AppButton,
  AppIcon,
  AppText,
  Badge,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';
import { collectAllFolderPaths } from '@/components/notes/noteInlineMapper';

export const VaultSyncSettingsSection: React.FC = () => {
  const t = useAppStrings();
  const vaultInfo = useNotesStore((s) => s.vaultInfo);
  const notes = useNotesStore((s) => s.notes);
  const folderTree = useNotesStore((s) => s.folderTree);
  const isScanning = useNotesStore((s) => s.isScanning);
  const vaultError = useNotesStore((s) => s.vaultError);
  const pickExternalVault = useNotesStore((s) => s.pickExternalVault);
  const rescanVault = useNotesStore((s) => s.rescanVault);
  const resetToInternalVault = useNotesStore((s) => s.resetToInternalVault);
  const loadDiaries = useDiaryStore((s) => s.loadDiaries);

  const liveNotesCount = useMemo(
    () => notes.filter((n) => !n.isTrashed && !n.isTemplate).length,
    [notes],
  );
  const foldersCount = useMemo(() => collectAllFolderPaths(folderTree).length, [folderTree]);

  const handlePickFolder = async () => {
    const picked = await pickExternalVault();
    if (picked) await loadDiaries();
  };

  const handleRescan = async () => {
    await rescanVault();
    await loadDiaries();
  };

  const handleResetInternal = async () => {
    await resetToInternalVault();
    await loadDiaries();
  };

  return (
    <Stack gap="sm" className="px-4 py-3">
      <Row justify="between" gap="sm">
        <Row gap="xs" isFlex>
          <AppIcon name="hard-drive" size="sm" tone="primary" />
          <AppText variant="body" weight="semibold" isFlex>
            {t.notes.vaultSettings.sectionTitle}
          </AppText>
        </Row>
        <Badge
          label={t.notes.vaultSettings.statsSummary(liveNotesCount, foldersCount)}
          tone="primary"
          size="xs"
        />
      </Row>

      <Surface variant="muted" radius="lg" padding="sm">
        <Stack gap="xs">
          <AppText variant="caption" tone="muted">
            {t.notes.vaultSettings.currentFolder}
          </AppText>
          <AppText variant="body" weight="semibold" numberOfLines={1}>
            {vaultInfo?.displayName || 'NotoVault'}
          </AppText>
          <AppText variant="caption" tone={vaultInfo?.isExternalSaf ? 'success' : 'muted'}>
            {vaultInfo?.isExternalSaf
              ? t.notes.vaultSettings.externalSafMode
              : t.notes.vaultSettings.internalMode}
          </AppText>
        </Stack>
      </Surface>

      {vaultError ? (
        <AppText variant="caption" tone="destructive">
          {vaultError}
        </AppText>
      ) : null}

      <AppText variant="caption" tone="muted">
        {t.notes.vaultSettings.folderSyncHint}
      </AppText>

      <Row gap="sm">
        <AppButton
          label={t.notes.vaultSettings.pickFolderAction}
          icon="folder-open"
          variant="primary"
          size="sm"
          onPress={() => void handlePickFolder()}
          className="flex-1"
        />
        <AppButton
          label={t.notes.vaultSettings.rescanAction}
          icon="refresh-cw"
          variant="secondary"
          size="sm"
          isLoading={isScanning}
          onPress={() => void handleRescan()}
        />
      </Row>

      {vaultInfo?.isExternalSaf ? (
        <AppButton
          label={t.notes.vaultSettings.resetInternalAction}
          icon="rotate-ccw"
          variant="ghost"
          size="xs"
          onPress={() => void handleResetInternal()}
        />
      ) : null}
    </Stack>
  );
};
