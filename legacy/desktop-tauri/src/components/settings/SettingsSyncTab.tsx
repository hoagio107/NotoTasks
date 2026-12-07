import { IconCloud, IconFolder, IconListCheck } from '@tabler/icons-react';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useTranslation } from '@/i18n';
import { SettingsGoogleSyncCard } from './SettingsGoogleSyncCard';
import { SettingsGoogleTasksCard } from './SettingsGoogleTasksCard';
import { SettingsVaultSyncCard } from './SettingsVaultSyncCard';

export function SettingsSyncTab() {
  const { t } = useTranslation();

  return (
    <Tabs defaultValue="google-tasks" className="w-full gap-4">
      <TabsList className="w-full grid grid-cols-3 h-10 p-1">
        <TabsTrigger value="google-tasks" className="gap-2 text-sm">
          <IconListCheck className="w-4 h-4" />
          <span>{t.settings.sync.subTabGoogleTasks}</span>
        </TabsTrigger>
        <TabsTrigger value="google-drive" className="gap-2 text-sm">
          <IconCloud className="w-4 h-4" />
          <span>{t.settings.sync.subTabGoogleDrive}</span>
        </TabsTrigger>
        <TabsTrigger value="vault" className="gap-2 text-sm">
          <IconFolder className="w-4 h-4" />
          <span>{t.settings.sync.subTabVault}</span>
        </TabsTrigger>
      </TabsList>

      <TabsContent value="google-tasks" className="m-0">
        <SettingsGoogleTasksCard />
      </TabsContent>

      <TabsContent value="google-drive" className="m-0">
        <SettingsGoogleSyncCard />
      </TabsContent>

      <TabsContent value="vault" className="m-0">
        <SettingsVaultSyncCard />
      </TabsContent>
    </Tabs>
  );
}
