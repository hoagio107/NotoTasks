import React from 'react';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useNotificationsStore } from '@/stores/useNotificationsStore';
import { playNotificationAudio } from '@/utils/notificationAudio';

interface NotificationSettings {
  pushEnabled: boolean;
  inAppEnabled: boolean;
  soundsEnabled: boolean;
  soundType: string;
  taskReminders: boolean;
  dailyDigest: boolean;
  systemSync: boolean;
  dndEnabled: boolean;
  dndStart: string;
  dndEnd: string;
}

interface SettingsNotificationTabProps {
  settings: NotificationSettings;
  onUpdate: (settings: NotificationSettings) => void;
}

export function SettingsNotificationTab({ settings, onUpdate }: SettingsNotificationTabProps) {
  const update = (key: keyof NotificationSettings, value: string | boolean) => {
    onUpdate({ ...settings, [key]: value });
  };

  return (
    <div className="border border-border rounded-xl divide-y divide-border bg-background shadow-sm text-sm">
      <div className="p-4 rounded-t-xl bg-muted/10 flex items-center justify-between gap-4">
        <div>
          <h2 className="font-semibold text-base">Notifications</h2>
          <p className="text-muted-foreground mt-1">Manage how you receive alerts and reminders.</p>
        </div>
        <Button
          type="button"
          variant="outline"
          size="sm"
          onClick={() => {
            localStorage.setItem('localnote-notifications', JSON.stringify(settings));
            void useNotificationsStore.getState().sendTestNotification();
          }}
        >
          Send Test Alert
        </Button>
      </div>

      {/* Delivery Channels */}
      <div className="p-4 flex flex-col gap-6">
        <h3 className="font-medium text-foreground text-sm uppercase tracking-wider opacity-80">Delivery Channels</h3>
        
        <div className="flex flex-col md:flex-row items-start md:items-center justify-between gap-4">
          <div className="flex flex-col gap-1 w-full md:w-2/3 shrink-0">
            <Text className="font-medium leading-none text-foreground">Desktop Push Notifications</Text>
            <Text className="text-muted-foreground leading-snug">Receive native OS notifications when the app is minimized.</Text>
          </div>
          <Switch checked={settings.pushEnabled} onCheckedChange={(val) => update('pushEnabled', val)} />
        </div>

        <div className="flex flex-col md:flex-row items-start md:items-center justify-between gap-4">
          <div className="flex flex-col gap-1 w-full md:w-2/3 shrink-0">
            <Text className="font-medium leading-none text-foreground">In-App Badges</Text>
            <Text className="text-muted-foreground leading-snug">Show a red dot on the bell icon for unread notifications.</Text>
          </div>
          <Switch checked={settings.inAppEnabled} onCheckedChange={(val) => update('inAppEnabled', val)} />
        </div>

        <div className="flex flex-col md:flex-row items-start md:items-center justify-between gap-4">
          <div className="flex flex-col gap-1 w-full md:w-1/2 shrink-0">
            <Text className="font-medium leading-none text-foreground">Notification Sounds</Text>
            <Text className="text-muted-foreground leading-snug">Play a sound for new notifications.</Text>
          </div>
          <div className="flex-1 w-full flex justify-end items-center gap-3">
            <Switch checked={settings.soundsEnabled} onCheckedChange={(val) => update('soundsEnabled', val)} />
            <Select
              value={settings.soundType}
              onValueChange={(val) => {
                update('soundType', val);
                void playNotificationAudio(val);
              }}
              disabled={!settings.soundsEnabled}
            >
              <SelectTrigger className="w-32 active:scale-95 bg-transparent hover:bg-accent data-[state=open]:bg-accent data-[state=open]:text-accent-foreground">
                <SelectValue placeholder="Sound" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="chime">Chime</SelectItem>
                <SelectItem value="pop">Pop</SelectItem>
                <SelectItem value="subtle">Subtle</SelectItem>
              </SelectContent>
            </Select>
          </div>
        </div>
      </div>

      {/* Notification Types */}
      <div className="p-4 flex flex-col gap-6">
        <h3 className="font-medium text-foreground text-sm uppercase tracking-wider opacity-80">Events</h3>
        
        <div className="flex flex-col md:flex-row items-start md:items-center justify-between gap-4">
          <div className="flex flex-col gap-1 w-full md:w-2/3 shrink-0">
            <Text className="font-medium leading-none text-foreground">Task Reminders</Text>
            <Text className="text-muted-foreground leading-snug">Notify me when a task is due or a reminder time is reached.</Text>
          </div>
          <Switch checked={settings.taskReminders} onCheckedChange={(val) => update('taskReminders', val)} />
        </div>

        <div className="flex flex-col md:flex-row items-start md:items-center justify-between gap-4">
          <div className="flex flex-col gap-1 w-full md:w-2/3 shrink-0">
            <Text className="font-medium leading-none text-foreground">Daily Digest</Text>
            <Text className="text-muted-foreground leading-snug">Receive a summary of today's tasks every morning at 8:00 AM.</Text>
          </div>
          <Switch checked={settings.dailyDigest} onCheckedChange={(val) => update('dailyDigest', val)} />
        </div>

        <div className="flex flex-col md:flex-row items-start md:items-center justify-between gap-4">
          <div className="flex flex-col gap-1 w-full md:w-2/3 shrink-0">
            <Text className="font-medium leading-none text-foreground">System & Sync Alerts</Text>
            <Text className="text-muted-foreground leading-snug">Notify about app updates and sync failures/successes.</Text>
          </div>
          <Switch checked={settings.systemSync} onCheckedChange={(val) => update('systemSync', val)} />
        </div>
      </div>

      {/* Do Not Disturb */}
      <div className="p-4 flex flex-col gap-6">
        <h3 className="font-medium text-foreground text-sm uppercase tracking-wider opacity-80">Do Not Disturb</h3>
        
        <div className="flex flex-col md:flex-row items-start md:items-center justify-between gap-4">
          <div className="flex flex-col gap-1 w-full md:w-1/2 shrink-0">
            <Text className="font-medium leading-none text-foreground">Schedule DND</Text>
            <Text className="text-muted-foreground leading-snug">Automatically mute all notifications during these hours.</Text>
          </div>
          <div className="flex-1 w-full flex justify-end items-center gap-3">
            <Switch checked={settings.dndEnabled} onCheckedChange={(val) => update('dndEnabled', val)} />
            <div className={`flex items-center gap-2 transition-opacity ${!settings.dndEnabled ? 'opacity-50 pointer-events-none' : ''}`}>
              <Select value={settings.dndStart} onValueChange={(val) => update('dndStart', val)}>
                <SelectTrigger className="w-24 active:scale-95 bg-transparent hover:bg-accent data-[state=open]:bg-accent data-[state=open]:text-accent-foreground">
                  <SelectValue placeholder="From" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="21:00">21:00</SelectItem>
                  <SelectItem value="22:00">22:00</SelectItem>
                  <SelectItem value="23:00">23:00</SelectItem>
                  <SelectItem value="00:00">00:00</SelectItem>
                </SelectContent>
              </Select>
              <span className="text-muted-foreground">to</span>
              <Select value={settings.dndEnd} onValueChange={(val) => update('dndEnd', val)}>
                <SelectTrigger className="w-24 active:scale-95 bg-transparent hover:bg-accent data-[state=open]:bg-accent data-[state=open]:text-accent-foreground">
                  <SelectValue placeholder="To" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="06:00">06:00</SelectItem>
                  <SelectItem value="07:00">07:00</SelectItem>
                  <SelectItem value="08:00">08:00</SelectItem>
                  <SelectItem value="09:00">09:00</SelectItem>
                </SelectContent>
              </Select>
            </div>
          </div>
        </div>
      </div>
      
    </div>
  );
}
