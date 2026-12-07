import React from 'react';
import { useColorScheme } from 'react-native';
import { getToneHexColors, type SemanticTone } from '@/constants/theme';
import { ICON_REGISTRY, type AppIconName } from './AppIconRegistry';

export type { AppIconName };

export type AppIconSize = '2xs' | 'xs' | 'sm' | 'md' | 'lg' | 'xl';

const ICON_SIZES: Record<AppIconSize, number> = {
  '2xs': 12,
  xs: 15,
  sm: 18,
  md: 21,
  lg: 24,
  xl: 34,
};

export interface AppIconProps {
  name: AppIconName;
  size?: AppIconSize;
  tone?: SemanticTone;
  customColor?: string;
  isFilled?: boolean;
}

export const AppIcon: React.FC<AppIconProps> = ({
  name,
  size = 'md',
  tone = 'muted',
  customColor,
  isFilled = false,
}) => {
  const isDark = useColorScheme() === 'dark';
  const IconComponent = ICON_REGISTRY[name];
  const resolvedColor = customColor ?? getToneHexColors(isDark)[tone];
  const pixelSize = ICON_SIZES[size];

  return (
    <IconComponent
      size={pixelSize}
      color={resolvedColor}
      fill={isFilled ? resolvedColor : 'none'}
    />
  );
};
