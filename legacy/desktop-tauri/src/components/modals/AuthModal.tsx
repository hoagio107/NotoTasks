import React, { useState } from 'react';
import { IconLoader2, IconPlus, IconTrash, IconUsers } from '@tabler/icons-react';
import { toast } from 'sonner';
import { useShallow } from 'zustand/react/shallow';
import { invalidateDbDirsCache } from '@/api/db/helpers';
import { registerVaultDirectoryScope } from '@/api/vaultAdapter';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Flex } from '@/components/ui/Flex';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Text } from '@/components/ui/Text';
import { AVATAR_COLORS, SWITCH_ACCOUNT_DELAY_MS } from '@/constants/profileConstants';
import { useTranslation } from '@/i18n';
import { cn } from '@/lib/utils';
import { useAuthStore } from '@/stores/useAuthStore';
import type { LocalProfile } from '@/stores/useAuthStore';
import { ProfileFormFields } from './ProfileFormFields';
import { StorageLocationSelector } from './StorageLocationSelector';
import type { StorageMode } from './StorageLocationSelector';

interface SwitchProfileListProps {
  accounts: LocalProfile[];
  activeAccountId: string | null;
  onSelect: (accountId: string) => void;
  onRemove: (accountId: string) => void;
  onCreateClick: () => void;
}

function SwitchProfileList({
  accounts,
  activeAccountId,
  onSelect,
  onRemove,
  onCreateClick,
}: SwitchProfileListProps) {
  const { t } = useTranslation();

  if (accounts.length === 0) {
    return (
      <Flex direction="col" align="center" className="py-8 text-muted-foreground">
        <IconUsers size={48} className="mb-4 opacity-20" />
        <Text>{t.setup.noProfilesYet}</Text>
        <Button variant="link" onClick={onCreateClick} className="active:scale-95">
          {t.setup.createOneAction}
        </Button>
      </Flex>
    );
  }

  return (
    <ScrollArea className="h-64 pr-4">
      <Flex direction="col" gap="sm">
        {accounts.map((account) => {
          const isCurrent = activeAccountId === account.id;
          return (
            <Flex
              key={account.id}
              align="center"
              justify="between"
              className={cn(
                'p-3 rounded-lg border cursor-pointer transition-colors',
                isCurrent ? 'border-primary bg-primary/5' : 'border-border hover:bg-muted/50',
              )}
              onClick={() => onSelect(account.id)}
            >
              <Flex align="center" gap="md" className="min-w-0 flex-1">
                <div
                  className="w-10 h-10 rounded-full flex items-center justify-center text-white font-bold text-lg shrink-0"
                  style={{ backgroundColor: account.color || '#3b82f6' }}
                >
                  {account.name.charAt(0).toUpperCase()}
                </div>
                <Flex direction="col" className="min-w-0 flex-1">
                  <Flex align="center" gap="xs">
                    <Text className="font-medium truncate">{account.name}</Text>
                    {isCurrent && (
                      <Text className="text-xs text-primary font-medium shrink-0">
                        {t.setup.activeBadge}
                      </Text>
                    )}
                  </Flex>
                  <Text className="text-[11px] text-muted-foreground truncate">
                    {account.syncDir || t.setup.defaultStorageShort}
                  </Text>
                </Flex>
              </Flex>

              {!isCurrent && (
                <Button
                  variant="ghost"
                  size="icon"
                  className="text-muted-foreground hover:text-destructive active:scale-95 shrink-0"
                  onClick={(e) => {
                    e.stopPropagation();
                    if (confirm(t.setup.confirmDeleteProfile)) {
                      onRemove(account.id);
                    }
                  }}
                >
                  <IconTrash size={18} />
                </Button>
              )}
            </Flex>
          );
        })}
      </Flex>
    </ScrollArea>
  );
}

export function AuthModal() {
  const { t } = useTranslation();
  const {
    isAuthModalOpen,
    authModalTab,
    setAuthModalOpen,
    accounts,
    activeAccountId,
    switchAccount: baseSwitchAccount,
    removeAccount,
    addOrUpdateAccount,
  } = useAuthStore(
    useShallow((s) => ({
      isAuthModalOpen: s.isAuthModalOpen,
      authModalTab: s.authModalTab,
      setAuthModalOpen: s.setAuthModalOpen,
      accounts: s.accounts,
      activeAccountId: s.activeAccountId,
      switchAccount: s.switchAccount,
      removeAccount: s.removeAccount,
      addOrUpdateAccount: s.addOrUpdateAccount,
    })),
  );

  const [newProfileName, setNewProfileName] = useState('');
  const [selectedColor, setSelectedColor] = useState<string>(AVATAR_COLORS[0]);
  const [storageMode, setStorageMode] = useState<StorageMode>('default');
  const [customDir, setCustomDir] = useState('');
  const [isCreating, setIsCreating] = useState(false);

  const canCreate =
    newProfileName.trim().length > 0 &&
    (storageMode === 'default' || customDir.trim().length > 0) &&
    !isCreating;

  const switchAccount = (accountId: string) => {
    baseSwitchAccount(accountId);
    invalidateDbDirsCache();
    setAuthModalOpen(false, 'switch');
    window.location.reload();
  };

  const handleCreateProfile = async () => {
    if (!canCreate) return;

    const resolvedSyncDir = storageMode === 'custom' ? customDir.trim() : undefined;
    setIsCreating(true);
    try {
      if (resolvedSyncDir) {
        await registerVaultDirectoryScope(resolvedSyncDir);
      }
      const newId = crypto.randomUUID();
      addOrUpdateAccount({
        id: newId,
        name: newProfileName.trim(),
        color: selectedColor,
        syncDir: resolvedSyncDir,
      });
      invalidateDbDirsCache();
      setNewProfileName('');
      setCustomDir('');
      setStorageMode('default');
      setAuthModalOpen(false);

      setTimeout(() => {
        switchAccount(newId);
      }, SWITCH_ACCOUNT_DELAY_MS);
    } catch (err) {
      console.error('[AuthModal] Failed to create profile:', err);
      toast.error(t.setup.scopeRegisterError);
      setIsCreating(false);
    }
  };

  return (
    <Dialog
      open={isAuthModalOpen}
      onOpenChange={(open) => {
        setAuthModalOpen(open, authModalTab);
      }}
    >
      <DialogContent className="sm:max-w-[460px]">
        <DialogHeader>
          <DialogTitle>{t.setup.manageProfilesTitle}</DialogTitle>
          <DialogDescription>{t.setup.manageProfilesDesc}</DialogDescription>
        </DialogHeader>

        <Tabs
          value={authModalTab}
          onValueChange={(v) => setAuthModalOpen(true, v as 'login' | 'switch')}
          className="w-full"
        >
          <TabsList className="grid w-full grid-cols-2">
            <TabsTrigger value="login">{t.setup.newProfileTab}</TabsTrigger>
            <TabsTrigger value="switch">{t.setup.switchProfileTab}</TabsTrigger>
          </TabsList>

          <TabsContent value="login" className="space-y-4 py-4">
            <Flex direction="col" gap="md" className="py-1">
              <Flex direction="col" gap="xs">
                <Text className="text-sm font-medium text-foreground">{t.setup.storageLabel}</Text>
                <StorageLocationSelector
                  mode={storageMode}
                  customDir={customDir}
                  onModeChange={setStorageMode}
                  onCustomDirChange={setCustomDir}
                  isCompact
                />
              </Flex>

              <ProfileFormFields
                profileName={newProfileName}
                selectedColor={selectedColor}
                onProfileNameChange={setNewProfileName}
                onColorChange={setSelectedColor}
                onSubmit={() => {
                  void handleCreateProfile();
                }}
              />

              <Button
                onClick={() => {
                  void handleCreateProfile();
                }}
                disabled={!canCreate}
                className="w-full h-11 mt-2"
              >
                {isCreating ? (
                  <>
                    <IconLoader2 className="mr-2 animate-spin" size={18} />
                    {t.setup.creatingProfile}
                  </>
                ) : (
                  <>
                    <IconPlus className="mr-2" size={18} />
                    {t.setup.createProfileAction}
                  </>
                )}
              </Button>
            </Flex>
          </TabsContent>

          <TabsContent value="switch" className="space-y-4 py-4">
            <SwitchProfileList
              accounts={accounts}
              activeAccountId={activeAccountId}
              onSelect={switchAccount}
              onRemove={removeAccount}
              onCreateClick={() => setAuthModalOpen(true, 'login')}
            />
          </TabsContent>
        </Tabs>
      </DialogContent>
    </Dialog>
  );
}
