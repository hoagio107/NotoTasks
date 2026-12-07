import React, { useEffect, useMemo, useState } from 'react';
import type { AppLocale } from '@notoplus/core';
import {
  AppButton,
  AppSpinner,
  AppSwitch,
  AppText,
  BottomSheetModal,
  Divider,
  ListItem,
  SegmentedControl,
  Stack,
  Surface,
  type SegmentedOption,
} from '@/components/ui';
import { GITHUB_ISSUES_URL } from '@/constants/tasks';
import { useMobileLocale } from '@/i18n';
import { mobileGoogleAuth, openExternalUrl } from '@/services/MobileGoogleAuth';
import { mobileSyncOrchestrator } from '@/services/MobileSyncOrchestrator';
import { useSyncStatusStore } from '@/services/syncStatusStore';
import { GoogleTasksSettingsSection } from './GoogleTasksSettingsSection';

const LanguageSettingsCard: React.FC = () => {
  const { locale, setLocale, t } = useMobileLocale();
  const languageOptions: ReadonlyArray<SegmentedOption<AppLocale>> = useMemo(
    () => [
      { id: 'vi', label: t.settings.languageVi },
      { id: 'en', label: t.settings.languageEn },
    ],
    [t.settings.languageEn, t.settings.languageVi],
  );

  return (
    <Stack gap="sm" className="px-4 py-2">
      <AppText variant="label" tone="muted" isUppercase>
        {t.settings.languageSection}
      </AppText>
      <SegmentedControl
        options={languageOptions}
        value={locale}
        onChange={(next) => void setLocale(next)}
      />
    </Stack>
  );
};

export interface MobileSettingsModalProps {
  isVisible: boolean;
  onClose: () => void;
}

export const MobileSettingsModal: React.FC<MobileSettingsModalProps> = ({ isVisible, onClose }) => {
  const { intlLocale, t } = useMobileLocale();
  const isSyncing = useSyncStatusStore((s) => s.isSyncing);
  const lastSyncedAt = useSyncStatusStore((s) => s.lastSyncedAt);
  const syncError = useSyncStatusStore((s) => s.syncError);

  const [isConnected, setIsConnected] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);

  useEffect(() => {
    if (!isVisible) return;
    setActionError(null);
    void mobileGoogleAuth
      .hasStoredConnection()
      .then(setIsConnected)
      .catch(() => setIsConnected(false));
  }, [isVisible]);

  const handleToggleDrive = async (shouldConnect: boolean) => {
    setActionError(null);
    if (!shouldConnect) {
      await mobileGoogleAuth.signOut();
      setIsConnected(false);
      return;
    }
    const result = await mobileGoogleAuth.signIn();
    if (!result.accessToken) {
      setActionError(t.settings.connectError);
      return;
    }
    setIsConnected(true);
    await mobileSyncOrchestrator.syncNow();
  };

  const handleManualSync = async () => {
    setActionError(null);
    await mobileSyncOrchestrator.syncNow();
  };

  const displayError = actionError ?? syncError;
  const lastSyncStr = lastSyncedAt
    ? t.settings.lastSyncedLabel(new Date(lastSyncedAt).toLocaleTimeString(intlLocale))
    : undefined;

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={t.settings.modalTitle}
      isScrollable
      heightPreset="tall"
    >
      <Stack gap="md" className="py-2">
        <LanguageSettingsCard />

        <Divider inset="md" />

        <Stack gap="xs">
          <AppText variant="label" tone="muted" className="px-4 pt-1" isUppercase>
            {t.settings.cloudSection}
          </AppText>
          <ListItem
            title={t.settings.driveTitle}
            subtitle={
              isConnected
                ? (lastSyncStr ?? t.settings.connectedStatus)
                : t.settings.disconnectedStatus
            }
            leftIcon="cloud"
            leftIconTone={isConnected ? 'primary' : 'muted'}
            rightNode={
              isSyncing ? (
                <AppSpinner />
              ) : (
                <AppSwitch value={isConnected} onValueChange={handleToggleDrive} />
              )
            }
          />
          {isConnected ? (
            <Stack className="px-4 pb-1">
              <AppButton
                label={t.settings.forceSyncNow}
                icon="refresh-cw"
                variant="softPrimary"
                size="sm"
                isFullWidth
                isLoading={isSyncing}
                onPress={handleManualSync}
              />
            </Stack>
          ) : null}
          {displayError ? (
            <Stack className="px-4">
              <Surface variant="destructiveSoft" radius="md" padding="sm">
                <AppText variant="caption" tone="destructive">
                  {displayError}
                </AppText>
              </Surface>
            </Stack>
          ) : null}
          <AppText variant="caption" tone="muted" className="px-4">
            {t.settings.cloudDescription}
          </AppText>
        </Stack>

        {isConnected ? (
          <>
            <Divider inset="md" />
            <GoogleTasksSettingsSection />
          </>
        ) : null}

        <Divider inset="md" />

        <Stack gap="xs">
          <AppText variant="label" tone="muted" className="px-4 pt-1" isUppercase>
            {t.settings.supportSection}
          </AppText>
          <ListItem
            title={t.settings.reportBugTitle}
            subtitle={t.settings.reportBugSubtitle}
            leftIcon="bug"
            leftIconTone="warning"
            hasChevron
            onPress={() => void openExternalUrl(GITHUB_ISSUES_URL)}
          />
        </Stack>
      </Stack>
    </BottomSheetModal>
  );
};
