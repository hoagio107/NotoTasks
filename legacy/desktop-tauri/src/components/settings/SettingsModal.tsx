import {
  IconSettings,
  IconBell,
  IconPalette,
  IconRotate2,
  IconCloud,
  IconLock,
} from '@tabler/icons-react';
import { useEffect } from 'react';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogDescription,
  DialogFooter,
} from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { Tabs, TabsList, TabsTrigger, TabsContent } from '@/components/ui/tabs';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Flex } from '@/components/ui/Flex';
import { useDialogStore } from '@/stores/useDialogStore';
import { useSettings } from '@/hooks/useSettings';
import { useTranslation } from '@/i18n';
import { SettingsAppearanceTab } from './SettingsAppearanceTab';
import { SettingsGeneralTab } from './SettingsGeneralTab';
import { SettingsSyncTab } from './SettingsSyncTab';
import { SettingsSecurityTab } from './SettingsSecurityTab';
import { SettingsNotificationTab } from './SettingsNotificationTab';

interface SettingsModalProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

const TAB_TRIGGER_CLASS =
  'active:scale-95 w-full justify-start gap-2 bg-transparent data-active:bg-secondary data-active:text-secondary-foreground font-medium data-active:!shadow-none hover:bg-accent/50 rounded-md py-2 px-3 data-[state=open]:bg-accent data-[state=open]:text-accent-foreground';

export function SettingsModal({ open, onOpenChange }: SettingsModalProps) {
  const { t } = useTranslation();
  const confirmDialog = useDialogStore((s) => s.confirm);

  const {
    dataDir,
    setDataDir,
    dateFormat,
    setDateFormat,
    language,
    setLanguage,
    appTheme,
    setAppTheme,
    brandColor,
    setBrandColor,
    transparentSidebar,
    setTransparentSidebar,
    diaryPassword,
    setDiaryPassword,
    diarySecurityQuestion,
    setDiarySecurityQuestion,
    diarySecurityAnswer,
    setDiarySecurityAnswer,
    notificationSettings,
    setNotificationSettings,
    loadSettings,
    resetToDefaults,
    discardChanges,
    saveSettings,
    selectDataDir,
  } = useSettings();

  useEffect(() => {
    if (open) {
      void loadSettings();
    }
  }, [open, loadSettings]);

  const close = () => {
    onOpenChange(false);
    discardChanges();
  };

  const save = async () => {
    const needsReload = saveSettings();
    onOpenChange(false);
    if (needsReload) {
      const confirmed = await confirmDialog(t.settings.restartRequiredMessage, {
        title: t.settings.restartRequiredTitle,
        confirmText: t.settings.reloadNow,
        cancelText: t.settings.later,
      });
      if (confirmed) {
        window.location.reload();
      }
    }
  };

  return (
    <Dialog
      open={open}
      onOpenChange={(val) => {
        if (!val) close();
        else onOpenChange(val);
      }}
    >
      <DialogContent className="sm:max-w-4xl flex flex-col">
        <DialogHeader>
          <DialogTitle>{t.settings.title}</DialogTitle>
          <DialogDescription>{t.settings.description}</DialogDescription>
        </DialogHeader>

        <Tabs defaultValue="general" orientation="vertical" className="flex-1 flex overflow-hidden mt-4 gap-6">
          <TabsList className="w-48 flex-col items-start justify-start bg-transparent h-auto p-0 gap-2">
            <TabsTrigger value="general" className={TAB_TRIGGER_CLASS}>
              <IconSettings strokeWidth={1.5} size="16" />
              <span className="text-sm">{t.settings.tabs.general}</span>
            </TabsTrigger>
            <TabsTrigger value="appearance" className={TAB_TRIGGER_CLASS}>
              <IconPalette strokeWidth={1.5} size="16" />
              <span className="text-sm">{t.settings.tabs.appearance}</span>
            </TabsTrigger>
            <TabsTrigger value="sync" className={TAB_TRIGGER_CLASS}>
              <IconCloud strokeWidth={1.5} size="16" />
              <span className="text-sm">{t.settings.tabs.sync}</span>
            </TabsTrigger>
            <TabsTrigger value="security" className={TAB_TRIGGER_CLASS}>
              <IconLock strokeWidth={1.5} size="16" />
              <span className="text-sm">{t.settings.tabs.security}</span>
            </TabsTrigger>
            <TabsTrigger value="notifications" className={TAB_TRIGGER_CLASS}>
              <IconBell strokeWidth={1.5} size="16" />
              <span className="text-sm">{t.settings.tabs.notifications}</span>
            </TabsTrigger>
          </TabsList>

          <ScrollArea className="flex-1">
            <TabsContent value="general" className="m-0 outline-none">
              <SettingsGeneralTab
                dataDir={dataDir}
                onUpdateDataDir={setDataDir}
                dateFormat={dateFormat}
                onUpdateDateFormat={setDateFormat}
                onSelectDir={selectDataDir}
              />
            </TabsContent>

            <TabsContent value="security" className="m-0 outline-none">
              <SettingsSecurityTab
                diaryPassword={diaryPassword}
                onUpdateDiaryPassword={setDiaryPassword}
                diarySecurityQuestion={diarySecurityQuestion}
                onUpdateDiarySecurityQuestion={setDiarySecurityQuestion}
                diarySecurityAnswer={diarySecurityAnswer}
                onUpdateDiarySecurityAnswer={setDiarySecurityAnswer}
              />
            </TabsContent>

            <TabsContent value="appearance" className="m-0 outline-none">
              <SettingsAppearanceTab
                language={language}
                onUpdateLanguage={setLanguage}
                appTheme={appTheme}
                onUpdateAppTheme={setAppTheme}
                brandColor={brandColor}
                onUpdateBrandColor={setBrandColor}
                transparentSidebar={transparentSidebar}
                onUpdateTransparentSidebar={setTransparentSidebar}
              />
            </TabsContent>

            <TabsContent value="sync" className="m-0 outline-none">
              <SettingsSyncTab />
            </TabsContent>

            <TabsContent value="notifications" className="m-0 outline-none">
              <SettingsNotificationTab
                settings={notificationSettings}
                onUpdate={setNotificationSettings}
              />
            </TabsContent>
          </ScrollArea>
        </Tabs>

        <DialogFooter className="sm:justify-between">
          <Button
            variant="ghost"
            type="button"
            className="text-muted-foreground hover:text-foreground active:scale-95"
            onClick={resetToDefaults}
          >
            <IconRotate2 strokeWidth={1.5} size="16" className="mr-2" />
            {t.common.resetToDefaults}
          </Button>
          <Flex gap="sm">
            <Button variant="outline" onClick={close}>
              {t.common.cancel}
            </Button>
            <Button onClick={() => void save()}>{t.common.savePreferences}</Button>
          </Flex>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
