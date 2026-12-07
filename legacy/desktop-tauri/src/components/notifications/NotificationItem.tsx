import { IconBellRinging } from '@tabler/icons-react';
import React from 'react';

import { Flex } from '../ui/Flex';
import { Text } from '../ui/Text';
import { Box } from '../ui/Box';
import { type AppNotification } from '@/stores/useNotificationsStore';
import { cn } from '@/lib/utils';

interface NotificationItemProps {
  notification: AppNotification;
  onSelect: (id: string, taskId?: string) => void;
}

const formatTimeDistance = (ts: number): string => {
  const diff = Date.now() - ts;
  const mins = Math.floor(diff / 60_000);
  if (mins < 1) return 'Just now';
  if (mins < 60) return `${mins} min ago`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `${hours} hour${hours > 1 ? 's' : ''} ago`;
  const days = Math.floor(hours / 24);
  return `${days} day${days > 1 ? 's' : ''} ago`;
};

const getAvatarColorClass = (title: string): string => {
  let hash = 0;
  for (let i = 0; i < title.length; i++) {
    hash = title.charCodeAt(i) + ((hash << 5) - hash);
  }
  const index = Math.abs(hash) % 3;

  if (index === 0) return 'bg-muted text-foreground';
  if (index === 1) return 'bg-destructive/10 text-destructive';
  return 'bg-primary/10 text-primary';
};

export function NotificationItem({ notification, onSelect }: NotificationItemProps) {
  return (
    <Box
      className={cn(
        'p-4 border-b border-border flex items-start gap-3.5 cursor-pointer transition-colors relative text-left w-full hover:bg-accent',
        notification.read ? 'opacity-65 bg-background' : 'bg-background',
      )}
      onClick={() => onSelect(notification.id, notification.taskId)}
    >
      <Box className="relative shrink-0 mt-0.5">
        <Flex
          align="center"
          justify="center"
          className={cn(
            'w-9 h-9 rounded-full font-semibold text-xs',
            getAvatarColorClass(notification.title),
          )}
        >
          <IconBellRinging strokeWidth={1.75} className="w-4 h-4" />
        </Flex>

        {!notification.read && (
          <Box className="absolute -top-0.5 -right-0.5 w-2.5 h-2.5 rounded-full bg-destructive z-10 border-2 border-background" />
        )}
      </Box>

      <Flex direction="col" className="flex-1 min-w-0 gap-1">
        <Text className="text-sm font-medium text-foreground leading-snug">
          {notification.title}
        </Text>
        <Text variant="muted" className="text-sm leading-snug break-words">
          {notification.body}
        </Text>
        <Box className="text-xs text-muted-foreground mt-0.5">
          {formatTimeDistance(notification.timestamp)}
        </Box>
      </Flex>
    </Box>
  );
}
