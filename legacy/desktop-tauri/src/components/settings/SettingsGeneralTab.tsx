import React from 'react';
import { IconBug } from '@tabler/icons-react';
import { openUrl } from '@tauri-apps/plugin-opener';

import { Text } from '@/components/ui/Text';
import { Input } from '@/components/ui/input';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

interface SettingsGeneralTabProps {
  dataDir: string;
  dateFormat: string;
  onUpdateDataDir: (val: string) => void;
  onUpdateDateFormat: (val: string) => void;
  onSelectDir: () => void;
}

export function SettingsGeneralTab({
  dataDir,
  dateFormat,
  onUpdateDataDir,
  onUpdateDateFormat,
  onSelectDir
}: SettingsGeneralTabProps) {
  const handleReportBug = async () => {
    try {
      await openUrl('https://github.com/hoagio107/NotoPlus/issues');
    } catch (e) {
      console.error('Failed to open link', e);
    }
  };

  return (
    <div className="border border-border rounded-xl divide-y divide-border bg-background shadow-sm text-sm">
      <div className="p-4 rounded-t-xl bg-muted/10">
        <h2 className="font-semibold text-base">General</h2>
        <p className="text-muted-foreground mt-1">Manage your general application preferences.</p>
      </div>

      {/* Data Directory */}
      <div className="p-4 flex flex-col md:flex-row items-start md:items-center gap-4">
        <div className="flex flex-col gap-1 w-full md:w-1/3 shrink-0">
          <Text className="font-medium leading-none text-foreground">Data Directory</Text>
          <Text className="text-muted-foreground leading-snug">Where all your application data is stored locally.</Text>
        </div>
        <div className="flex-1 w-full flex justify-end gap-2 items-center">
          <Input 
            value={dataDir}
            onChange={(e) => onUpdateDataDir(e.target.value)}
            className="w-full md:max-w-[280px] bg-transparent"
          />
          <Button variant="outline" onClick={onSelectDir}>
            Change
          </Button>
        </div>
      </div>

      {/* Date Format */}
      <div className="p-4 flex flex-col md:flex-row items-start md:items-center gap-4">
        <div className="flex flex-col gap-1 w-full md:w-1/3 shrink-0">
          <Text className="font-medium leading-none text-foreground">Date Format</Text>
          <Text className="text-muted-foreground leading-snug">Choose how dates are displayed across the app.</Text>
        </div>
        <div className="flex-1 w-full flex justify-end">
          <Select value={dateFormat} onValueChange={onUpdateDateFormat}>
            <SelectTrigger className="active:scale-95 w-full md:w-64 bg-transparent hover:bg-accent data-[state=open]:bg-accent data-[state=open]:text-accent-foreground">
              <SelectValue placeholder="Choose a date format" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="MM/DD/YYYY">MM/DD/YYYY</SelectItem>
              <SelectItem value="DD/MM/YYYY">DD/MM/YYYY</SelectItem>
            </SelectContent>
          </Select>
        </div>
      </div>

      {/* Support */}
      <div className="p-4 flex flex-col md:flex-row items-start md:items-center gap-4">
        <div className="flex flex-col gap-1 w-full md:w-1/3 shrink-0">
          <Text className="font-medium leading-none text-foreground">Support & Feedback</Text>
          <Text className="text-muted-foreground leading-snug">Found an issue? Let us know on GitHub.</Text>
        </div>
        <div className="flex-1 w-full flex justify-end">
          <Button variant="outline" onClick={handleReportBug} className="w-full md:w-auto gap-2">
            <IconBug size="16" />
            Report a Bug
          </Button>
        </div>
      </div>

    </div>
  );
}
