import React, { useState } from 'react';
import {
  IconArrowLeft,
  IconArrowRight,
  IconCheck,
  IconFolder,
  IconLoader2,
} from '@tabler/icons-react';
import { toast } from 'sonner';
import { useShallow } from 'zustand/react/shallow';
import { invalidateDbDirsCache } from '@/api/db/helpers';
import { registerVaultDirectoryScope } from '@/api/vaultAdapter';
import { AppImage } from '@/components/ui/AppImage';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { AVATAR_COLORS, SWITCH_ACCOUNT_DELAY_MS } from '@/constants/profileConstants';
import { useTranslation } from '@/i18n';
import { cn } from '@/lib/utils';
import { useAuthStore } from '@/stores/useAuthStore';
import type { LocalProfile } from '@/stores/useAuthStore';
import logoUrl from '/logo.svg?url';
import { ProfileFormFields } from './ProfileFormFields';
import { StorageLocationSelector } from './StorageLocationSelector';
import type { StorageMode } from './StorageLocationSelector';

type SetupStep = 'storage' | 'profile';

interface StepIndicatorProps {
  step: SetupStep;
  storageLabel: string;
  profileLabel: string;
}

function StepIndicator({ step, storageLabel, profileLabel }: StepIndicatorProps) {
  const isStorage = step === 'storage';
  const isProfile = step === 'profile';

  return (
    <Flex align="center" justify="center" gap="sm" className="w-full">
      <Box
        className={cn(
          'rounded-full px-3 py-1 text-xs font-medium transition-colors',
          isStorage
            ? 'bg-primary text-primary-foreground'
            : 'bg-primary/15 text-primary',
        )}
      >
        {storageLabel}
      </Box>
      <Box className="h-px w-6 bg-border" />
      <Box
        className={cn(
          'rounded-full px-3 py-1 text-xs font-medium transition-colors',
          isProfile
            ? 'bg-primary text-primary-foreground'
            : 'bg-muted text-muted-foreground',
        )}
      >
        {profileLabel}
      </Box>
    </Flex>
  );
}

interface ExistingProfilesSectionProps {
  accounts: LocalProfile[];
  heading: string;
  defaultStorageShort: string;
  onSelect: (accountId: string) => void;
}

function ExistingProfilesSection({
  accounts,
  heading,
  defaultStorageShort,
  onSelect,
}: ExistingProfilesSectionProps) {
  if (accounts.length === 0) return null;

  return (
    <Flex direction="col" gap="xs" className="w-full pt-4 border-t border-border">
      <Text className="text-xs font-medium text-muted-foreground">{heading}</Text>
      <Flex direction="col" gap="xs">
        {accounts.map((account) => (
          <button
            key={account.id}
            type="button"
            onClick={() => onSelect(account.id)}
            className="w-full flex items-center gap-3 p-2.5 rounded-lg border border-border bg-card hover:bg-muted/50 transition-colors cursor-pointer text-left"
          >
            <div
              className="w-8 h-8 rounded-full flex items-center justify-center text-white font-semibold text-sm shrink-0"
              style={{ backgroundColor: account.color || '#3b82f6' }}
            >
              {account.name.charAt(0).toUpperCase()}
            </div>
            <Flex direction="col" className="min-w-0 flex-1">
              <Text className="text-sm font-medium text-foreground truncate">{account.name}</Text>
              <Text className="text-[11px] text-muted-foreground truncate">
                {account.syncDir || defaultStorageShort}
              </Text>
            </Flex>
          </button>
        ))}
      </Flex>
    </Flex>
  );
}

export function FirstRunSetupView() {
  const { t } = useTranslation();
  const { accounts, addOrUpdateAccount, switchAccount } = useAuthStore(
    useShallow((s) => ({
      accounts: s.accounts,
      addOrUpdateAccount: s.addOrUpdateAccount,
      switchAccount: s.switchAccount,
    })),
  );

  const [step, setStep] = useState<SetupStep>('storage');
  const [storageMode, setStorageMode] = useState<StorageMode>('default');
  const [customDir, setCustomDir] = useState('');
  const [profileName, setProfileName] = useState('');
  const [selectedColor, setSelectedColor] = useState<string>(AVATAR_COLORS[6]);
  const [isSubmitting, setIsSubmitting] = useState(false);

  const canContinueToProfile = storageMode === 'default' || customDir.trim().length > 0;
  const canFinish = profileName.trim().length > 0 && !isSubmitting;

  const handleSelectExistingProfile = (accountId: string) => {
    switchAccount(accountId);
    invalidateDbDirsCache();
    window.location.reload();
  };

  const handleCompleteSetup = async () => {
    const trimmedName = profileName.trim();
    if (!trimmedName || isSubmitting) return;

    const resolvedSyncDir = storageMode === 'custom' ? customDir.trim() : undefined;
    setIsSubmitting(true);
    try {
      if (resolvedSyncDir) {
        await registerVaultDirectoryScope(resolvedSyncDir);
      }
      const newId = crypto.randomUUID();
      addOrUpdateAccount({
        id: newId,
        name: trimmedName,
        color: selectedColor,
        syncDir: resolvedSyncDir,
      });
      invalidateDbDirsCache();
      setTimeout(() => {
        window.location.reload();
      }, SWITCH_ACCOUNT_DELAY_MS);
    } catch (err) {
      console.error('[FirstRunSetupView] Failed to complete setup:', err);
      toast.error(t.setup.scopeRegisterError);
      setIsSubmitting(false);
    }
  };

  return (
    <Flex
      className="flex-1 min-h-0 overflow-y-auto px-4 py-8 bg-background"
      direction="col"
      align="center"
      justify="center"
    >
      <Flex
        direction="col"
        gap="lg"
        className="w-full max-w-lg rounded-2xl border border-border bg-card p-6 sm:p-8 shadow-lg"
      >
        <Flex direction="col" align="center" gap="sm" className="text-center">
          <AppImage
            src={logoUrl}
            alt="NotoPlus Logo"
            className="w-14 h-14 object-contain drop-shadow-sm"
          />
          <Text weight="bold" size="xl" className="tracking-tight text-foreground">
            {t.setup.welcomeTitle}
          </Text>
          <Text className="text-sm text-muted-foreground max-w-sm">
            {t.setup.welcomeSubtitle}
          </Text>
        </Flex>

        <StepIndicator
          step={step}
          storageLabel={t.setup.stepStorage}
          profileLabel={t.setup.stepProfile}
        />

        {step === 'storage' ? (
          <Flex direction="col" gap="md" className="w-full">
            <Text className="text-sm font-semibold text-foreground">
              {t.setup.storageHeading}
            </Text>
            <StorageLocationSelector
              mode={storageMode}
              customDir={customDir}
              onModeChange={setStorageMode}
              onCustomDirChange={setCustomDir}
            />
            <Button
              type="button"
              onClick={() => setStep('profile')}
              disabled={!canContinueToProfile}
              className="w-full h-11 mt-1"
            >
              {t.setup.continueAction}
              <IconArrowRight size={18} className="ml-2" />
            </Button>
          </Flex>
        ) : (
          <Flex direction="col" gap="md" className="w-full">
            <Flex
              align="center"
              justify="between"
              gap="sm"
              className="rounded-lg border border-border bg-muted/40 px-3 py-2"
            >
              <Flex align="center" gap="xs" className="min-w-0 flex-1">
                <IconFolder size={16} className="text-primary shrink-0" />
                <Text className="text-xs text-muted-foreground truncate">
                  {storageMode === 'custom' && customDir
                    ? customDir
                    : t.setup.defaultStorageShort}
                </Text>
              </Flex>
              <Button
                type="button"
                variant="ghost"
                size="sm"
                onClick={() => setStep('storage')}
                className="h-7 px-2 text-xs shrink-0"
              >
                <IconArrowLeft size={14} className="mr-1" />
                {t.setup.backAction}
              </Button>
            </Flex>

            <Text className="text-sm font-semibold text-foreground">
              {t.setup.profileHeading}
            </Text>

            <ProfileFormFields
              profileName={profileName}
              selectedColor={selectedColor}
              onProfileNameChange={setProfileName}
              onColorChange={setSelectedColor}
              onSubmit={() => {
                void handleCompleteSetup();
              }}
            />

            <Button
              type="button"
              onClick={() => {
                void handleCompleteSetup();
              }}
              disabled={!canFinish}
              className="w-full h-11 mt-1"
            >
              {isSubmitting ? (
                <>
                  <IconLoader2 size={18} className="mr-2 animate-spin" />
                  {t.setup.creatingProfile}
                </>
              ) : (
                <>
                  <IconCheck size={18} className="mr-2" />
                  {t.setup.finishAction}
                </>
              )}
            </Button>
          </Flex>
        )}

        <ExistingProfilesSection
          accounts={accounts}
          heading={t.setup.existingProfilesHeading}
          defaultStorageShort={t.setup.defaultStorageShort}
          onSelect={handleSelectExistingProfile}
        />
      </Flex>
    </Flex>
  );
}
