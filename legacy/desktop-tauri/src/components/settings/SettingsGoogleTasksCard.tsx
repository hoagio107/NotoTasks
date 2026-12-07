import { useEffect } from 'react';
import { IconAlertCircle, IconRefresh } from '@tabler/icons-react';
import type { GoogleTaskListMapping } from '@notoplus/core';
import { useTasksStore, type Project } from '@notoplus/tasks';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { cn } from '@/lib/utils';
import { useTranslation } from '@/i18n';
import { connectDesktopGoogleDrive } from '@/services/desktopSyncOrchestrator';
import {
  createProjectForDesktopGoogleList,
  hydrateDesktopGoogleTasksState,
  refreshDesktopGoogleTaskLists,
  syncDesktopGoogleTasksNow,
  updateDesktopGoogleTaskListMapping,
  useDesktopGoogleTasksStore,
} from '@/services/googleTasksDesktopService';
import { useActiveAccount } from '@/stores/useAuthStore';
import { GoogleAccountBanner } from './SettingsGoogleSyncCard';

const INBOX_VALUE = '__inbox__';
const AUTO_CREATE_VALUE = '__auto_create__';
const PROJECT_PREFIX = 'project:';

function resolveSelectValue(mapping: GoogleTaskListMapping, projects: Project[]): string {
  if (
    mapping.targetType === 'project' &&
    mapping.projectId &&
    projects.some((p) => p.id === mapping.projectId)
  ) {
    return `${PROJECT_PREFIX}${mapping.projectId}`;
  }
  return INBOX_VALUE;
}

interface GoogleTaskListRowProps {
  mapping: GoogleTaskListMapping;
  projects: Project[];
  isBusy: boolean;
}

function GoogleTaskListRow({ mapping, projects, isBusy }: GoogleTaskListRowProps) {
  const { t } = useTranslation();
  const selectedVal = resolveSelectValue(mapping, projects);
  const selectedProjectName =
    mapping.targetType === 'project'
      ? projects.find((p) => p.id === mapping.projectId)?.name
      : undefined;

  const handleDestinationChange = (nextVal: string) => {
    if (nextVal === AUTO_CREATE_VALUE) {
      void createProjectForDesktopGoogleList(
        mapping.googleTaskListId,
        mapping.googleTaskListTitle,
      );
      return;
    }
    if (nextVal === INBOX_VALUE) {
      updateDesktopGoogleTaskListMapping(mapping.googleTaskListId, {
        targetType: 'inbox',
        projectId: undefined,
      });
      return;
    }
    if (nextVal.startsWith(PROJECT_PREFIX)) {
      updateDesktopGoogleTaskListMapping(mapping.googleTaskListId, {
        targetType: 'project',
        projectId: nextVal.slice(PROJECT_PREFIX.length),
      });
    }
  };

  return (
    <Flex align="center" justify="between" className="p-4 gap-4 flex-wrap">
      <Flex align="center" gap="md" className="min-w-0 flex-1">
        <Switch
          checked={mapping.isEnabled}
          disabled={isBusy}
          onCheckedChange={(isChecked) =>
            updateDesktopGoogleTaskListMapping(mapping.googleTaskListId, {
              isEnabled: Boolean(isChecked),
            })
          }
        />
        <Text
          className={cn(
            'truncate',
            mapping.isEnabled ? 'font-medium text-foreground' : 'text-muted-foreground',
          )}
        >
          {mapping.googleTaskListTitle}
        </Text>
      </Flex>

      {mapping.isEnabled && (
        <Select value={selectedVal} onValueChange={handleDestinationChange}>
          <SelectTrigger className="active:scale-95 w-56 bg-transparent hover:bg-accent data-[state=open]:bg-accent data-[state=open]:text-accent-foreground shrink-0">
            <SelectValue>
              {selectedProjectName ?? t.settings.sync.googleTasksTargetInbox}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={INBOX_VALUE}>{t.settings.sync.googleTasksTargetInbox}</SelectItem>
            {projects.map((proj) => (
              <SelectItem key={proj.id} value={`${PROJECT_PREFIX}${proj.id}`}>
                {proj.name}
              </SelectItem>
            ))}
            <SelectItem value={AUTO_CREATE_VALUE} className="text-primary font-medium">
              {`${t.settings.sync.googleTasksAutoCreateProject} "${mapping.googleTaskListTitle}"`}
            </SelectItem>
          </SelectContent>
        </Select>
      )}
    </Flex>
  );
}

export function SettingsGoogleTasksCard() {
  const { t, intlLocale } = useTranslation();
  const activeAccount = useActiveAccount();
  const projects = useTasksStore((s) => s.projects);
  const mappings = useDesktopGoogleTasksStore((s) => s.mappings);
  const isLoadingLists = useDesktopGoogleTasksStore((s) => s.isLoadingLists);
  const isSyncing = useDesktopGoogleTasksStore((s) => s.isSyncing);
  const lastSyncedAt = useDesktopGoogleTasksStore((s) => s.lastSyncedAt);
  const isScopeRequired = useDesktopGoogleTasksStore((s) => s.isScopeRequired);
  const syncError = useDesktopGoogleTasksStore((s) => s.syncError);

  const isConnected = Boolean(activeAccount?.googleDriveConnected);
  const activeProjects = projects.filter((p) => p.status !== 'archived');
  const isBusy = isLoadingLists || isSyncing;
  const headerDescription = lastSyncedAt
    ? `${t.settings.sync.lastSynced}: ${new Date(lastSyncedAt).toLocaleString(intlLocale)}`
    : t.settings.sync.googleTasksSubtitle;

  useEffect(() => {
    hydrateDesktopGoogleTasksState();
    if (isConnected) {
      void refreshDesktopGoogleTaskLists();
    }
  }, [isConnected]);

  const handleManualSync = async () => {
    await refreshDesktopGoogleTaskLists();
    if (useDesktopGoogleTasksStore.getState().mappings.some((m) => m.isEnabled)) {
      await syncDesktopGoogleTasksNow({ forceFullSync: true });
    }
  };

  return (
    <Box className="flex flex-col gap-4">
      <GoogleAccountBanner />

      <Box className="border border-border rounded-xl divide-y divide-border bg-background shadow-sm text-sm">
        <Flex align="center" justify="between" className="p-4 rounded-t-xl bg-muted/10 gap-4 flex-wrap">
          <Box className="flex-1 min-w-0">
            <Text as="h2" className="font-semibold text-base">
              {t.settings.sync.googleTasksTitle}
            </Text>
            <Text as="p" className="text-muted-foreground mt-1">
              {headerDescription}
            </Text>
          </Box>

          {isConnected && (
            <Button
              variant="outline"
              disabled={isBusy}
              onClick={() => void handleManualSync()}
            >
              <IconRefresh className={cn('w-4 h-4 mr-1.5', isBusy && 'animate-spin')} />
              {isBusy ? t.settings.sync.syncing : t.settings.sync.syncNow}
            </Button>
          )}
        </Flex>

        {!isConnected ? (
          <Box className="p-4">
            <Text className="text-muted-foreground">{t.settings.sync.googleTasksConnectFirst}</Text>
          </Box>
        ) : (
          <>
            {isScopeRequired && (
              <Flex align="center" justify="between" className="p-4 bg-destructive/10 gap-4 flex-wrap">
                <Text className="text-destructive flex-1">
                  {t.settings.sync.googleTasksScopeWarning}
                </Text>
                <Button onClick={() => void connectDesktopGoogleDrive()}>
                  {t.settings.sync.googleTasksGrantAccess}
                </Button>
              </Flex>
            )}

            {mappings.length === 0 && !isLoadingLists && !isScopeRequired ? (
              <Box className="p-4">
                <Text className="text-muted-foreground">
                  {t.settings.sync.googleTasksEmptyLists}
                </Text>
              </Box>
            ) : (
              <Box className="divide-y divide-border">
                {mappings.map((mapping) => (
                  <GoogleTaskListRow
                    key={mapping.googleTaskListId}
                    mapping={mapping}
                    projects={activeProjects}
                    isBusy={isBusy}
                  />
                ))}
              </Box>
            )}

            {syncError && (
              <Box className="p-4">
                <Text className="text-destructive flex items-center gap-2">
                  <IconAlertCircle className="w-4 h-4 shrink-0" /> {syncError}
                </Text>
              </Box>
            )}
          </>
        )}
      </Box>
    </Box>
  );
}
