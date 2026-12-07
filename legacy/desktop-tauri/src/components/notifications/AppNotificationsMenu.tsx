"use client"

import { IconBell, IconChecks, IconTrash } from '@tabler/icons-react';
import React, { useMemo, useState } from 'react';
import { useShallow } from 'zustand/react/shallow';

import { Button } from '../ui/button';
import { Flex } from '../ui/Flex';
import { Box } from '../ui/Box';
import { Text } from '../ui/Text';
import { Popover, PopoverContent, PopoverTrigger } from '../ui/popover';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '../ui/tabs';
import { Badge } from '../ui/badge';
import { useNotificationsStore } from '@/stores/useNotificationsStore';
import { readNotificationPreferences } from '@/utils/notificationSettings';
import { NotificationItem } from './NotificationItem';

export function AppNotificationsMenu() {
  const [isOpen, setIsOpen] = useState(false);
  const {
    notifications,
    unreadCount,
    markAllAsRead,
    clearAll,
    openTaskFromNotification,
  } = useNotificationsStore(
    useShallow((s) => ({
      notifications: s.notifications,
      unreadCount: s.unreadCount,
      markAllAsRead: s.markAllAsRead,
      clearAll: s.clearAll,
      openTaskFromNotification: s.openTaskFromNotification,
    })),
  );

  const shouldShowBadge = unreadCount > 0 && readNotificationPreferences().inAppEnabled;
  const unreadNotifications = useMemo(
    () => notifications.filter((n) => !n.read),
    [notifications],
  );

  const notificationTabs = useMemo(
    () => [
      { label: 'All', value: 'all', badge: unreadCount > 0 ? unreadCount : undefined },
      { label: 'Unread', value: 'unread', badge: unreadNotifications.length > 0 ? unreadNotifications.length : undefined },
    ],
    [unreadCount, unreadNotifications.length],
  );

  const handleSelectNotification = (id: string, taskId?: string) => {
    openTaskFromNotification(id, taskId);
    if (taskId) {
      setIsOpen(false);
    }
  };

  return (
    <Popover open={isOpen} onOpenChange={setIsOpen}>
      <PopoverTrigger
        render={
          <Button
            size="icon"
            variant="ghost"
            className="data-open:bg-accent data-popup-open:bg-accent relative h-9 w-9 hover:bg-accent active:scale-95"
          >
            <Flex className="relative" align="center" justify="center">
              <IconBell strokeWidth={1.5} className="h-5 w-5" />
              {shouldShowBadge && (
                <Box as="span" className="absolute -top-1 -right-1 flex h-3 w-3">
                  <Box
                    as="span"
                    className="relative inline-flex rounded-full h-3 w-3 bg-destructive border-2 border-border"
                  />
                </Box>
              )}
            </Flex>
          </Button>
        }
      />

      <PopoverContent className="w-96 p-0 overflow-hidden" align="end" sideOffset={8}>
        {/* Header */}
        <Flex className="px-4 py-3 border-b border-border" align="center" justify="between">
          <Text className="font-semibold text-sm">Notifications</Text>
          {notifications.length > 0 && (
            <Flex align="center" gap="xs">
              <Button
                size="icon"
                variant="ghost"
                onClick={markAllAsRead}
                className="h-8 w-8 text-muted-foreground hover:text-foreground active:scale-95"
                title="Mark all as read"
              >
                <IconChecks className="h-4 w-4" />
              </Button>
              <Button
                size="icon"
                variant="ghost"
                onClick={clearAll}
                className="h-8 w-8 text-muted-foreground hover:text-destructive active:scale-95"
                title="Clear all notifications"
              >
                <IconTrash className="h-4 w-4" />
              </Button>
            </Flex>
          )}
        </Flex>

        {/* Tabs */}
        <Tabs defaultValue="all" className="w-full flex flex-col flex-1 overflow-hidden">
          <TabsList
            variant="line"
            className="w-full justify-start rounded-none border-b border-border bg-transparent px-2 h-10"
          >
            {notificationTabs.map((tab) => (
              <TabsTrigger
                key={tab.value}
                value={tab.value}
                className="relative rounded-none px-4"
              >
                {tab.label}
                {tab.badge !== undefined && (
                  <Badge variant="secondary" className="ml-2 h-5 px-1.5 text-xs">
                    {tab.badge}
                  </Badge>
                )}
              </TabsTrigger>
            ))}
          </TabsList>

          <TabsContent value="all" className="flex-1 overflow-y-auto m-0 p-0 outline-none max-h-96">
            {notifications.length === 0 ? (
              <Box className="p-8 text-center text-muted-foreground text-sm">
                No notifications yet
              </Box>
            ) : (
              notifications.map((noti) => (
                <NotificationItem
                  key={noti.id}
                  notification={noti}
                  onSelect={handleSelectNotification}
                />
              ))
            )}
          </TabsContent>

          <TabsContent value="unread" className="flex-1 overflow-y-auto m-0 p-0 outline-none max-h-96">
            {unreadNotifications.length === 0 ? (
              <Box className="p-8 text-center text-muted-foreground text-sm">
                All caught up!
              </Box>
            ) : (
              unreadNotifications.map((noti) => (
                <NotificationItem
                  key={noti.id}
                  notification={noti}
                  onSelect={handleSelectNotification}
                />
              ))
            )}
          </TabsContent>
        </Tabs>
      </PopoverContent>
    </Popover>
  );
}
