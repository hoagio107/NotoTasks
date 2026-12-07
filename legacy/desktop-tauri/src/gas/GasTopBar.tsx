import React from 'react';
import {
  IconCloud,
  IconCloudOff,
  IconLanguage,
  IconMoon,
  IconRefresh,
  IconSun,
} from '@tabler/icons-react';
import { useShallow } from 'zustand/react/shallow';
import { Button } from '@/components/ui/button';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { useTranslation } from '@/i18n';
import { cn } from '@/lib/utils';
import { syncWithGoogleDriveNow, useGasSyncStore } from './gasStorageAdapter';

interface GasTopBarProps {
  isDarkMode: boolean;
  onToggleDarkMode: () => void;
}

function getSyncLabel(status: string, locale: string): string {
  const isVi = locale === 'vi';
  if (status === 'loading' || status === 'syncing') {
    return isVi ? 'Đang đồng bộ...' : 'Syncing...';
  }
  if (status === 'error') {
    return isVi ? 'Lỗi đồng bộ' : 'Sync error';
  }
  return isVi ? 'Đồng bộ Drive' : 'Sync Drive';
}

export function GasTopBar({ isDarkMode, onToggleDarkMode }: GasTopBarProps) {
  const { locale, setLocale } = useTranslation();
  const { status, isGasRuntime, userEmail, errorMessage } = useGasSyncStore(
    useShallow((s) => ({
      status: s.status,
      isGasRuntime: s.isGasRuntime,
      userEmail: s.userEmail,
      errorMessage: s.errorMessage,
    })),
  );

  const isBusy = status === 'loading' || status === 'syncing';
  const syncLabel = getSyncLabel(status, locale);

  return (
    <Flex
      align="center"
      justify="between"
      className="h-10 px-3 shrink-0 border-b border-border bg-secondary/70"
    >
      <Flex align="center" gap="sm" className="min-w-0">
        <span className="w-6 h-6 rounded-md bg-primary text-primary-foreground text-xs font-bold inline-flex items-center justify-center shrink-0">
          N
        </span>
        <Text size="sm" weight="semibold" className="tracking-tight shrink-0">
          NotoPlus Tasks
        </Text>
        <Flex align="center" gap="xs" className="text-muted-foreground hidden sm:flex min-w-0">
          {isGasRuntime ? (
            <IconCloud className="w-3.5 h-3.5 text-emerald-500 shrink-0" />
          ) : (
            <IconCloudOff className="w-3.5 h-3.5 text-amber-500 shrink-0" />
          )}
          <Text size="xs" variant="muted" className="truncate max-w-60">
            {isGasRuntime
              ? userEmail || 'Google Drive (notoplus_data.json)'
              : 'Local Preview Mode'}
          </Text>
        </Flex>
      </Flex>

      <Flex align="center" gap="xs" className="shrink-0">
        <Button
          variant={status === 'error' ? 'destructive' : 'outline'}
          size="sm"
          className="h-7 px-2 sm:px-2.5 text-xs gap-1.5"
          disabled={isBusy}
          title={errorMessage || syncLabel}
          onClick={() => {
            void syncWithGoogleDriveNow();
          }}
        >
          <IconRefresh className={cn('w-3.5 h-3.5', isBusy && 'animate-spin')} />
          <span className="hidden sm:inline">{syncLabel}</span>
        </Button>

        <Button
          variant="ghost"
          size="sm"
          className="h-7 px-2 text-xs gap-1"
          onClick={() => setLocale(locale === 'vi' ? 'en' : 'vi')}
          title="Switch Language / Đổi ngôn ngữ"
        >
          <IconLanguage className="w-3.5 h-3.5" />
          <span>{locale.toUpperCase()}</span>
        </Button>

        <Button
          variant="ghost"
          size="icon"
          className="h-7 w-7"
          onClick={onToggleDarkMode}
          title="Toggle Dark / Light Theme"
        >
          {isDarkMode ? <IconSun className="w-4 h-4" /> : <IconMoon className="w-4 h-4" />}
        </Button>
      </Flex>
    </Flex>
  );
}
