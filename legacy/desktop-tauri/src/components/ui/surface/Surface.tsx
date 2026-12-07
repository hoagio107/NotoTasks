import { Flex, type FlexProps } from '@/components/ui/Flex';
import { cn } from '@/lib/utils';

export interface SurfaceProps extends FlexProps {
  variant?: 'default' | 'muted' | 'transparent';
  border?: 'none' | 'default';
  borderPosition?: 'top' | 'bottom' | 'all';
  radius?: 'none' | 'md' | 'lg' | 'xl';
}

const variantClassMap: Record<NonNullable<SurfaceProps['variant']>, string> = {
  default: 'bg-background',
  muted: 'bg-muted',
  transparent: 'bg-transparent',
};

const borderPositionClassMap: Record<NonNullable<SurfaceProps['borderPosition']>, string> = {
  top: 'border-t border-border',
  bottom: 'border-b border-border',
  all: 'border border-border',
};

const radiusClassMap: Record<NonNullable<SurfaceProps['radius']>, string> = {
  none: '',
  md: 'rounded-md',
  lg: 'rounded-lg',
  xl: 'rounded-xl',
};

export function Surface({
  className,
  variant = 'default',
  border = 'none',
  borderPosition = 'all',
  radius = 'none',
  ...props
}: SurfaceProps) {
  return (
    <Flex
      className={cn(
        variantClassMap[variant],
        border === 'default' && borderPositionClassMap[borderPosition],
        radiusClassMap[radius],
        className,
      )}
      {...props}
    />
  );
}
