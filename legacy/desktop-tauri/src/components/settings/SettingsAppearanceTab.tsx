import { Text } from '@/components/ui/Text';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useTranslation } from '@/i18n';
import { SettingsThemePreview } from './SettingsThemePreview';

interface SettingsAppearanceTabProps {
  language: string;
  appTheme: string;
  brandColor: string;
  transparentSidebar?: boolean;
  onUpdateLanguage: (val: string) => void;
  onUpdateAppTheme: (val: 'system' | 'light' | 'dark') => void;
  onUpdateBrandColor: (val: string) => void;
  onUpdateTransparentSidebar?: (val: boolean) => void;
}

export function SettingsAppearanceTab({
  language,
  appTheme,
  onUpdateLanguage,
  onUpdateAppTheme,
}: SettingsAppearanceTabProps) {
  const { t, setLocale } = useTranslation();

  const handleLanguageChange = (val: string) => {
    onUpdateLanguage(val);
    setLocale(val);
  };

  return (
    <div className="border border-border rounded-xl divide-y divide-border bg-background shadow-sm text-sm">
      <div className="p-4 rounded-t-xl bg-muted/10">
        <h2 className="font-semibold text-base">{t.settings.appearance.title}</h2>
        <p className="text-muted-foreground mt-1">{t.settings.appearance.subtitle}</p>
      </div>

      <div className="p-4 flex flex-col md:flex-row items-start md:items-center gap-4">
        <div className="flex flex-col gap-1 flex-1 shrink-0">
          <Text className="font-medium leading-none text-foreground">
            {t.settings.appearance.languageLabel}
          </Text>
          <Text className="text-muted-foreground leading-snug">
            {t.settings.appearance.languageDescription}
          </Text>
        </div>
        <div className="flex-1 w-full flex justify-end">
          <Select value={language} onValueChange={handleLanguageChange}>
            <SelectTrigger className="active:scale-95 w-full md:w-[150px] bg-transparent hover:bg-accent data-[state=open]:bg-accent data-[state=open]:text-accent-foreground">
              <SelectValue>{language === 'vi' ? 'Tiếng Việt' : 'English'}</SelectValue>
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="vi">Tiếng Việt</SelectItem>
              <SelectItem value="en">English</SelectItem>
            </SelectContent>
          </Select>
        </div>
      </div>

      <div className="p-4 flex flex-col items-start gap-4">
        <div className="flex flex-col gap-1 w-full">
          <Text className="font-medium leading-none text-foreground">
            {t.settings.appearance.themeLabel}
          </Text>
          <Text className="text-muted-foreground leading-snug">
            {t.settings.appearance.themeDescription}
          </Text>
        </div>
        <div className="w-full grid grid-cols-3 gap-4 mt-1">
          <SettingsThemePreview
            themeType="system"
            active={appTheme === 'system'}
            onSelect={onUpdateAppTheme}
          />
          <SettingsThemePreview
            themeType="light"
            active={appTheme === 'light'}
            onSelect={onUpdateAppTheme}
          />
          <SettingsThemePreview
            themeType="dark"
            active={appTheme === 'dark'}
            onSelect={onUpdateAppTheme}
          />
        </div>
      </div>
    </div>
  );
}
