import React from 'react';
import { AppText, IconButton, Row, Stack, Surface } from '@/components/ui';
import { useAppStrings } from '@/i18n';

export interface WorkspaceSubHeaderProps {
  title: string;
  subtitle?: string;
  onBack?: () => void;
  rightNode?: React.ReactNode;
}

export const WorkspaceSubHeader: React.FC<WorkspaceSubHeaderProps> = ({
  title,
  subtitle,
  onBack,
  rightNode,
}) => {
  const t = useAppStrings();
  return (
    <Surface variant="transparent" radius="none" className="px-4 pt-3 pb-2">
      <Row justify="between">
        <Row gap="sm" className="flex-1">
          {onBack ? (
            <IconButton
              icon="chevron-left"
              size="sm"
              iconSize="md"
              accessibilityLabel={t.common.back}
              onPress={onBack}
            />
          ) : null}
          <Stack isFlex className="gap-0.5">
            <AppText variant="heading" weight="bold" numberOfLines={1}>
              {title}
            </AppText>
            {subtitle ? (
              <AppText variant="caption" tone="muted" numberOfLines={1}>
                {subtitle}
              </AppText>
            ) : null}
          </Stack>
        </Row>
        {rightNode ? <Row gap="xs">{rightNode}</Row> : null}
      </Row>
    </Surface>
  );
};

