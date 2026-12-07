import React, { useMemo, useState } from 'react';
import type { AppLocale } from '@notoplus/core';
import type { MobileAppFlavor } from '@/api/appFlavor';
import {
  AppScrollView,
  AppText,
  Divider,
  ListItem,
  Screen,
  SegmentedControl,
  Stack,
  type SegmentedOption,
} from '@/components/ui';
import { WorkspaceSubHeader } from '@/components/navigation/WorkspaceSubHeader';
import { AlarmSettingsSection } from '@/components/settings/AlarmSettingsSection';
import { MobileSettingsModal } from '@/components/settings/MobileSettingsModal';
import { QuickNotifSettingsSection } from '@/components/settings/QuickNotifSettingsSection';
import { VaultSyncSettingsSection } from '@/components/settings/VaultSyncSettingsSection';
import { VoiceAssistantSettingsCard } from '@/components/settings/VoiceAssistantSettingsCard';
import { useMobileLocale } from '@/i18n';

export interface SettingsScreenProps {
  flavor?: MobileAppFlavor;
  onBack?: () => void;
}

export const SettingsScreen: React.FC<SettingsScreenProps> = ({
  flavor = 'nototasks',
  onBack,
}) => {
  const { locale, setLocale, t } = useMobileLocale();
  const [isSyncModalVisible, setIsSyncModalVisible] = useState(false);

  const languageOptions: ReadonlyArray<SegmentedOption<AppLocale>> = useMemo(
    () => [
      { id: 'vi', label: t.settings.languageVi },
      { id: 'en', label: t.settings.languageEn },
    ],
    [t.settings.languageEn, t.settings.languageVi],
  );
  const appTitle = flavor === 'notoplus' ? t.notes.appTitle : t.settings.appTitle;

  return (
    <Screen>
      <WorkspaceSubHeader
        title={t.settings.title}
        subtitle={t.workspace.settingsDesc}
        onBack={onBack}
      />

      <AppScrollView className="pt-2" contentContainerClassName="pb-20">
        <Stack>
          <Stack gap="sm" className="px-4 py-3">
            <AppText variant="body" weight="semibold">
              {t.settings.languageLabel}
            </AppText>
            <SegmentedControl
              options={languageOptions}
              value={locale}
              onChange={(next) => void setLocale(next)}
            />
          </Stack>

          {flavor === 'notoplus' ? (
            <>
              <Divider inset="md" />
              <VaultSyncSettingsSection />
            </>
          ) : (
            <>
              <Divider inset="md" />
              <AlarmSettingsSection />
              <Divider inset="md" />
              <QuickNotifSettingsSection />
              <Divider inset="md" />
              <VoiceAssistantSettingsCard />
              <Divider inset="md" />
              <ListItem
                title={t.settings.driveTitle}
                subtitle={t.settings.driveSubtitle}
                leftIcon="cloud"
                leftIconTone="info"
                hasChevron
                onPress={() => setIsSyncModalVisible(true)}
              />
            </>
          )}

          <Divider inset="md" />
          <ListItem
            title={appTitle}
            subtitle={t.settings.appVersion}
            leftIcon="info"
            leftIconTone="muted"
          />
        </Stack>
      </AppScrollView>

      {flavor === 'nototasks' ? (
        <MobileSettingsModal
          isVisible={isSyncModalVisible}
          onClose={() => setIsSyncModalVisible(false)}
        />
      ) : null}
    </Screen>
  );
};
