import React, { useEffect } from 'react';
import { AppButton, AppIcon, AppSwitch, AppText, ListItem, Row, Stack, Surface } from '@/components/ui';
import { useVoiceCaptureStore } from '@/hooks/useVoiceTaskCapture';
import { useAppStrings } from '@/i18n';

export const VoiceAssistantSettingsCard: React.FC = () => {
  const t = useAppStrings();
  const isAutoSaveEnabled = useVoiceCaptureStore((s) => s.isAutoSaveEnabled);
  const setAutoSaveEnabled = useVoiceCaptureStore((s) => s.setAutoSaveEnabled);
  const openVoiceCapture = useVoiceCaptureStore((s) => s.openVoiceCapture);
  const hydrateAutoSavePref = useVoiceCaptureStore((s) => s.hydrateAutoSavePref);

  useEffect(() => {
    void hydrateAutoSavePref();
  }, [hydrateAutoSavePref]);

  return (
    <Stack className="px-4 py-3 gap-3">
      <Stack gap="xs">
        <Row gap="xs">
          <AppIcon name="mic" size="sm" tone="primary" />
          <AppText variant="subheading" weight="semibold">
            {t.voice.assistantSettingsTitle}
          </AppText>
        </Row>
        <AppText variant="caption" tone="muted">
          {t.voice.assistantSettingsSubtitle}
        </AppText>
      </Stack>

      <ListItem
        title={t.voice.autoSaveToggle}
        rightNode={
          <AppSwitch
            value={isAutoSaveEnabled}
            onValueChange={(next) => void setAutoSaveEnabled(next)}
          />
        }
        className="px-0"
      />

      <AppButton
        label={t.voice.testVoiceButton}
        variant="softPrimary"
        size="sm"
        icon="mic"
        onPress={() => openVoiceCapture()}
      />

      <Surface variant="primarySoft" radius="lg" padding="sm">
        <Stack gap="xs">
          <AppText variant="caption" weight="semibold" tone="primary">
            {t.voice.routineGuideTitle}
          </AppText>
          <AppText variant="caption" tone="default">
            {t.voice.routineGuideSteps}
          </AppText>
        </Stack>
      </Surface>
    </Stack>
  );
};
