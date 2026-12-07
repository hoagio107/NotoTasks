import React from 'react';
import { AppButton, AppIcon, AppText, Divider, Row, Stack } from '@/components/ui';
import { useAppStrings } from '@/i18n';

export interface WidgetPinCardsProps {
  onPin: (kind: 'list' | 'quick_add') => void;
}

export const WidgetPinCards: React.FC<WidgetPinCardsProps> = ({ onPin }) => {
  const t = useAppStrings();

  return (
    <Stack>
      <Stack className="py-3 gap-3">
        <Row gap="sm">
          <AppIcon name="layout-grid" size="lg" tone="info" />
          <Stack isFlex className="gap-0.5">
            <AppText variant="subheading" weight="semibold">
              {t.widgets.listWidgetTitle}
            </AppText>
            <AppText variant="caption" tone="muted">
              {t.widgets.listWidgetDesc}
            </AppText>
          </Stack>
        </Row>
        <AppButton
          label={t.widgets.pinButton}
          variant="primary"
          size="sm"
          icon="pin"
          onPress={() => onPin('list')}
        />
      </Stack>

      <Divider />

      <Stack className="py-3 gap-3">
        <Row gap="sm">
          <AppIcon name="smartphone" size="lg" tone="accent" />
          <Stack isFlex className="gap-0.5">
            <AppText variant="subheading" weight="semibold">
              {t.widgets.quickAddWidgetTitle}
            </AppText>
            <AppText variant="caption" tone="muted">
              {t.widgets.quickAddWidgetDesc}
            </AppText>
          </Stack>
        </Row>
        <AppButton
          label={t.widgets.pinButton}
          variant="secondary"
          size="sm"
          icon="pin"
          onPress={() => onPin('quick_add')}
        />
      </Stack>
    </Stack>
  );
};
