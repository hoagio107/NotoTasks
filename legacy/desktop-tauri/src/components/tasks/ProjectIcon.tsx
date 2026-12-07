import React, { useEffect, useState } from 'react';
import {
  IconBook,
  IconBriefcase,
  IconCalendar,
  IconCheckbox,
  IconFolder,
  IconHeart,
  IconHome,
  IconInbox,
  IconList,
  IconShoppingCart,
  IconStar,
  IconTag,
} from '@tabler/icons-react';
import type { IconProps } from '@tabler/icons-react';
import { Box } from '@/components/ui/Box';
import { ColorBox } from '@/components/ui/ColorBox';
import { Text } from '@/components/ui/Text';
import { DEFAULT_PROJECT_ICON } from '@/constants/constants';
import { cn } from '@/lib/utils';

type TablerIconComponent = React.ComponentType<IconProps>;

const NAMED_ICON_MAP: Record<string, TablerIconComponent> = {
  folder: IconFolder,
  briefcase: IconBriefcase,
  work: IconBriefcase,
  home: IconHome,
  inbox: IconInbox,
  list: IconList,
  'list-todo': IconCheckbox,
  'check-square': IconCheckbox,
  star: IconStar,
  heart: IconHeart,
  book: IconBook,
  calendar: IconCalendar,
  'shopping-cart': IconShoppingCart,
  tag: IconTag,
};

const ASCII_ICON_NAME_RE = /^[a-z0-9_-]+$/i;
const IMAGE_URL_RE = /^(https?:\/\/|data:image\/|blob:|asset:|tauri:\/\/)/i;
const RELATIVE_IMAGE_PATH_RE = /^(\/|\.\.?\/).+\.(png|jpe?g|svg|webp|gif|ico)(\?.*)?$/i;
const CENTER_FLEX_CLASS = 'flex items-center justify-center shrink-0';

function isImageUrl(icon: string): boolean {
  return IMAGE_URL_RE.test(icon) || RELATIVE_IMAGE_PATH_RE.test(icon);
}

function getEmojiTextSize(sizeClass: string): string {
  if (sizeClass.includes('w-8') || sizeClass.includes('h-8')) return 'text-xl leading-none';
  if (sizeClass.includes('w-6') || sizeClass.includes('h-6')) return 'text-lg leading-none';
  if (sizeClass.includes('w-5') || sizeClass.includes('h-5')) return 'text-base leading-none';
  return 'text-sm leading-none';
}

export interface ProjectIconProps {
  icon?: string;
  colorClass?: string;
  sizeClass?: string;
  className?: string;
}

export function ProjectIcon({
  icon,
  colorClass,
  sizeClass = 'w-5 h-5',
  className,
}: ProjectIconProps) {
  const [hasImageError, setHasImageError] = useState(false);
  const trimmed = icon?.trim() ?? '';

  useEffect(() => {
    setHasImageError(false);
  }, [trimmed]);

  if (!trimmed) {
    return (
      <ColorBox
        className={cn(sizeClass, CENTER_FLEX_CLASS, className)}
        textColor={colorClass}
        dangerouslySetInnerHTML={{ __html: DEFAULT_PROJECT_ICON }}
      />
    );
  }

  if (trimmed.startsWith('<svg')) {
    return (
      <ColorBox
        className={cn(sizeClass, CENTER_FLEX_CLASS, className)}
        textColor={colorClass}
        dangerouslySetInnerHTML={{ __html: trimmed }}
      />
    );
  }

  if (isImageUrl(trimmed) && !hasImageError) {
    return (
      <img
        src={trimmed}
        alt=""
        className={cn(sizeClass, 'object-contain shrink-0', className)}
        onError={() => setHasImageError(true)}
      />
    );
  }

  if (ASCII_ICON_NAME_RE.test(trimmed) || hasImageError) {
    const NamedIcon = NAMED_ICON_MAP[trimmed.toLowerCase()];
    if (NamedIcon) {
      return (
        <ColorBox
          className={cn(sizeClass, CENTER_FLEX_CLASS, className)}
          textColor={colorClass}
        >
          <NamedIcon strokeWidth={1.6} className="w-full h-full" />
        </ColorBox>
      );
    }
    return (
      <ColorBox
        className={cn(sizeClass, CENTER_FLEX_CLASS, className)}
        textColor={colorClass}
        dangerouslySetInnerHTML={{ __html: DEFAULT_PROJECT_ICON }}
      />
    );
  }

  return (
    <Box className={cn(sizeClass, CENTER_FLEX_CLASS, className)}>
      <Text as="span" className={getEmojiTextSize(sizeClass)}>
        {trimmed}
      </Text>
    </Box>
  );
}
