import React, { useState } from 'react';
import type { SemanticTone } from '@/constants/theme';
import { IconButton, type ButtonSize } from './Actions';
import type { AppIconName, AppIconSize } from './AppIcon';
import { Divider, Stack } from './Layout';
import { ListItem } from './ListPrimitives';
import { BottomSheetModal } from './Overlays';

export interface ActionMenuOption {
  id: string;
  label: string;
  subtitle?: string;
  icon: AppIconName;
  tone?: SemanticTone;
  isDestructive?: boolean;
  onPress: () => void;
}

export interface MoreMenuButtonProps {
  options: ReadonlyArray<ActionMenuOption>;
  menuTitle?: string;
  accessibilityLabel: string;
  size?: ButtonSize;
  iconSize?: Extract<AppIconSize, '2xs' | 'xs' | 'sm' | 'md' | 'lg'>;
  variant?: 'ghost' | 'secondary' | 'outline' | 'softPrimary';
  icon?: 'more-vertical' | 'more-horizontal';
}

export const MoreMenuButton: React.FC<MoreMenuButtonProps> = ({
  options,
  menuTitle,
  accessibilityLabel,
  size = 'md',
  iconSize = 'sm',
  variant = 'secondary',
  icon = 'more-vertical',
}) => {
  const [isOpen, setIsOpen] = useState(false);

  if (options.length === 0) return null;

  return (
    <>
      <IconButton
        icon={icon}
        size={size}
        iconSize={iconSize}
        variant={variant}
        accessibilityLabel={accessibilityLabel}
        onPress={() => setIsOpen(true)}
      />

      <BottomSheetModal
        isVisible={isOpen}
        title={menuTitle}
        onClose={() => setIsOpen(false)}
      >
        <Stack className="py-2">
          {options.map((opt, idx) => (
            <React.Fragment key={opt.id}>
              {idx > 0 ? <Divider inset="md" /> : null}
              <ListItem
                title={opt.label}
                subtitle={opt.subtitle}
                leftIcon={opt.icon}
                leftIconTone={opt.tone ?? 'default'}
                isDestructive={opt.isDestructive}
                onPress={() => {
                  setIsOpen(false);
                  opt.onPress();
                }}
              />
            </React.Fragment>
          ))}
        </Stack>
      </BottomSheetModal>
    </>
  );
};
