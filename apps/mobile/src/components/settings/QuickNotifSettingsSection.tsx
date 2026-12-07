import React, { useState } from 'react';
import { AppSwitch, AppText, Chip, ListItem, Row, Stack } from '@/components/ui';
import { configureQuickNotification, getQuickNotificationConfig } from '@/api/widgetBridge';
import { useAppStrings } from '@/i18n';

const RESURFACE_MINUTE_OPTIONS = [5, 15, 30, 60, 0] as const;

export const QuickNotifSettingsSection: React.FC = () => {
  const t = useAppStrings();
  const [config, setConfig] = useState(() => getQuickNotificationConfig());

  const handleToggle = (nextEnabled: boolean) => {
    setConfig((prev) => ({ ...prev, isEnabled: nextEnabled }));
    void configureQuickNotification(nextEnabled, config.resurfaceMinutes);
  };

  const handleSelectMinutes = (mins: number) => {
    setConfig((prev) => ({ ...prev, resurfaceMinutes: mins }));
    void configureQuickNotification(config.isEnabled, mins);
  };

  return (
    <Stack>
      <ListItem
        title={t.settings.quickNotifTitle}
        subtitle={t.settings.quickNotifSubtitle}
        leftIcon="bell"
        leftIconTone="primary"
        rightNode={
          <AppSwitch value={config.isEnabled} onValueChange={handleToggle} />
        }
      />

      {config.isEnabled ? (
        <Stack gap="xs" className="px-4 pb-3">
          <AppText variant="caption" tone="muted">
            {t.settings.quickNotifResurfaceLabel}
          </AppText>
          <Row isWrap gap="xs">
            {RESURFACE_MINUTE_OPTIONS.map((mins) => (
              <Chip
                key={mins}
                label={mins === 0 ? t.settings.quickNotifOffOption : t.settings.quickNotifMinutesOption(mins)}
                isSelected={config.resurfaceMinutes === mins}
                onPress={() => handleSelectMinutes(mins)}
              />
            ))}
          </Row>
        </Stack>
      ) : null}
    </Stack>
  );
};
