import React from 'react';
import { Flex } from './Flex';
import { Text } from './Text';
import { Button } from './button';
import { IconPlus } from '@tabler/icons-react';
import { cn } from '@/lib/utils';

export interface ViewToolbarProps {
  title: React.ReactNode;
  onAdd?: () => void;
  addTitle?: string;
  children?: React.ReactNode;
  className?: string;
}

export function ViewToolbar({ title, onAdd, addTitle = "New Note", children, className }: ViewToolbarProps) {
  return (
    <Flex className={cn("h-14 border-b border-border bg-background px-6 shrink-0", className)} align="center" justify="between">
      <Flex align="center" className="gap-3">
        {onAdd && (
          <Button onClick={onAdd} variant="default" size="icon" className="shrink-0" title={addTitle}>
            <IconPlus strokeWidth={1.5} className="h-5 w-5" />
          </Button>
        )}
        {typeof title === 'string' ? <Text variant="h4">{title}</Text> : title}
      </Flex>
      <Flex align="center" className="gap-1">
        {children}
      </Flex>
    </Flex>
  );
}
