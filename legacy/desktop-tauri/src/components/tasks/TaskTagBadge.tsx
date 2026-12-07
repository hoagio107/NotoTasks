import React from 'react';
import { useTasksStore } from '@notoplus/tasks';
import { Box } from '@/components/ui';
import { cn } from '@/lib/utils';

interface TaskTagBadgeProps {
  tagName: string;
  className?: string;
  onClick?: (e: React.MouseEvent) => void;
}

export function TaskTagBadge({ tagName, className, onClick }: TaskTagBadgeProps) {
  const tagColor = useTasksStore((s) => {
    const lower = tagName.toLowerCase();
    return s.globalTags.find((t) => t.name.toLowerCase() === lower)?.color;
  });

  const badgeStyle: React.CSSProperties & Record<string, string> = tagColor
    ? {
        '--tag-color': tagColor,
        backgroundColor: 'color-mix(in srgb, var(--tag-color) 20%, transparent)',
        borderColor: 'color-mix(in srgb, var(--tag-color) 30%, transparent)',
        color: 'color-mix(in srgb, var(--tag-color) 50%, var(--foreground))',
      }
    : {
        backgroundColor: 'var(--bg-muted)',
        color: 'var(--foreground)',
        borderColor: 'transparent',
      };

  return (
    <Box
      className={cn(
        'inline-flex items-center justify-center gap-1 rounded-full border px-2.5 py-0.5 text-[11px] font-medium transition-colors cursor-default',
        className,
      )}
      style={badgeStyle}
      onClick={onClick}
    >
      <span>{tagName}</span>
    </Box>
  );
}
