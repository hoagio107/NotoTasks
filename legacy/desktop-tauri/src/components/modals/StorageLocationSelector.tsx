import React, { useEffect, useState } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import { appLocalDataDir } from '@tauri-apps/api/path';
import { IconCheck, IconDeviceDesktop, IconFolder, IconFolderOpen } from '@tabler/icons-react';
import { toast } from 'sonner';
import { pickVaultDirectory } from '@/api/vaultAdapter';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { useTranslation } from '@/i18n';
import { cn } from '@/lib/utils';

export type StorageMode = 'default' | 'custom';

interface StorageOptionCardProps {
  isSelected: boolean;
  isCompact: boolean;
  title: string;
  description: string;
  icon: React.ReactNode;
  onSelect: () => void;
  children?: React.ReactNode;
}

function StorageOptionCard({
  isSelected,
  isCompact,
  title,
  description,
  icon,
  onSelect,
  children,
}: StorageOptionCardProps) {
  return (
    <Box
      role="button"
      tabIndex={0}
      onClick={onSelect}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          onSelect();
        }
      }}
      className={cn(
        'w-full text-left rounded-xl border transition-all cursor-pointer',
        isCompact ? 'p-3' : 'p-4',
        isSelected
          ? 'border-primary bg-primary/5 ring-1 ring-primary/30'
          : 'border-border bg-card hover:bg-muted/50',
      )}
    >
      <Flex align="start" justify="between" gap="sm">
        <Flex align="start" gap="sm" className="min-w-0 flex-1">
          <Box
            className={cn(
              'mt-0.5 rounded-lg p-2 shrink-0',
              isSelected ? 'bg-primary text-primary-foreground' : 'bg-muted text-muted-foreground',
            )}
          >
            {icon}
          </Box>
          <Flex direction="col" gap="xs" className="min-w-0 flex-1">
            <Text className="text-sm font-semibold text-foreground">{title}</Text>
            <Text className="text-xs text-muted-foreground leading-relaxed">{description}</Text>
          </Flex>
        </Flex>
        {isSelected && <IconCheck size={18} className="text-primary shrink-0 mt-1" />}
      </Flex>
      {children}
    </Box>
  );
}

interface StorageLocationSelectorProps {
  mode: StorageMode;
  customDir: string;
  onModeChange: (mode: StorageMode) => void;
  onCustomDirChange: (dir: string) => void;
  isCompact?: boolean;
}

export function StorageLocationSelector({
  mode,
  customDir,
  onModeChange,
  onCustomDirChange,
  isCompact = false,
}: StorageLocationSelectorProps) {
  const { t } = useTranslation();
  const [defaultDirPath, setDefaultDirPath] = useState<string>('');
  const [isPicking, setIsPicking] = useState(false);

  useEffect(() => {
    if (!isTauri()) return;
    let isCancelled = false;
    appLocalDataDir()
      .then((dir) => {
        if (!isCancelled) setDefaultDirPath(dir);
      })
      .catch((err) => {
        console.warn('[StorageLocationSelector] Could not resolve appLocalDataDir:', err);
      });
    return () => {
      isCancelled = true;
    };
  }, []);

  const handlePickFolder = async () => {
    setIsPicking(true);
    try {
      const selected = await pickVaultDirectory(t.setup.pickFolderDialogTitle);
      if (selected) {
        onCustomDirChange(selected);
        onModeChange('custom');
      }
    } catch (err) {
      console.error('[StorageLocationSelector] Folder pick failed:', err);
      toast.error(t.setup.folderPickError);
    } finally {
      setIsPicking(false);
    }
  };

  const isCustomSelected = mode === 'custom';

  return (
    <Flex direction="col" gap={isCompact ? 'sm' : 'md'} className="w-full">
      <StorageOptionCard
        isSelected={mode === 'default'}
        isCompact={isCompact}
        title={t.setup.defaultStorageTitle}
        description={t.setup.defaultStorageDesc}
        icon={<IconDeviceDesktop size={18} />}
        onSelect={() => onModeChange('default')}
      >
        {defaultDirPath && !isCompact && (
          <Text className="mt-2 rounded-md bg-muted/70 px-2.5 py-1.5 font-mono text-[11px] text-muted-foreground break-all">
            {defaultDirPath}
          </Text>
        )}
      </StorageOptionCard>

      <StorageOptionCard
        isSelected={isCustomSelected}
        isCompact={isCompact}
        title={t.setup.customStorageTitle}
        description={t.setup.customStorageDesc}
        icon={<IconFolder size={18} />}
        onSelect={() => onModeChange('custom')}
      >
        {isCustomSelected && (
          <Flex
            direction="col"
            gap="sm"
            className="mt-3 pt-3 border-t border-border/60"
            onClick={(e) => e.stopPropagation()}
          >
            <Flex align="center" justify="between" gap="sm">
              <Text
                className={cn(
                  'flex-1 min-w-0 rounded-md px-2.5 py-1.5 text-xs break-all',
                  customDir
                    ? 'bg-muted font-mono text-foreground'
                    : 'bg-muted/50 italic text-muted-foreground',
                )}
              >
                {customDir || t.setup.noFolderSelected}
              </Text>
              <Button
                type="button"
                variant="outline"
                size="sm"
                disabled={isPicking}
                onClick={() => {
                  void handlePickFolder();
                }}
                className="shrink-0"
              >
                <IconFolderOpen size={15} className="mr-1.5" />
                {customDir ? t.setup.changeFolder : t.setup.chooseFolder}
              </Button>
            </Flex>
          </Flex>
        )}
      </StorageOptionCard>

      {!isCompact && (
        <Text className="text-xs text-muted-foreground leading-relaxed px-1">
          {t.setup.storageHint}
        </Text>
      )}
    </Flex>
  );
}
