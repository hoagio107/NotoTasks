import React, { useCallback, useEffect, useState } from 'react';
import { NotoEditor } from '@notoplus/editor';
import { IconArrowLeft, IconClock, IconEye, IconFileText, IconTrash } from '@tabler/icons-react';
import { format, formatDistanceToNow } from 'date-fns';
import { toast } from 'sonner';
import { db } from '@/api/db';
import { useDialogStore } from '@/stores/useDialogStore';
import { useNotesStore } from '@/stores/useNotesStore';
import { useSidebarModalsStore } from '@/stores/useSidebarModalsStore';
import { appCustomBlocks } from '../editor/blocks';
import { Box } from '../ui/Box';
import { Button } from '../ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '../ui/dialog';
import { Flex } from '../ui/Flex';
import { ScrollArea } from '../ui/scroll-area';
import { Text } from '../ui/Text';

interface BackupEntry {
  fileName: string;
  timestamp: number;
}

const MAX_BACKUPS_SHOWN = 20;

export function BackupsModal() {
  const isBackupsModalOpen = useSidebarModalsStore((s) => s.isBackupsModalOpen);
  const closeBackupsModal = useSidebarModalsStore((s) => s.closeBackupsModal);
  const activeNote = useNotesStore((s) => s.activeNote());
  const isDarkMode = useNotesStore((s) => s.isDarkMode);
  const confirm = useDialogStore((s) => s.confirm);

  const [backups, setBackups] = useState<BackupEntry[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [selectedBackup, setSelectedBackup] = useState<BackupEntry | null>(null);
  const [restoringId, setRestoringId] = useState<string | null>(null);

  const [isPreviewing, setIsPreviewing] = useState(false);
  const [previewContent, setPreviewContent] = useState<unknown>(null);
  const [isLoadingPreview, setIsLoadingPreview] = useState(false);

  const loadBackups = useCallback(async () => {
    if (!activeNote) return;
    setIsLoading(true);
    try {
      const list = await db.getBackups(activeNote.id);
      setBackups(list.slice(0, MAX_BACKUPS_SHOWN));
    } catch (err) {
      console.warn('[BackupsModal] Failed to load backups:', err);
      toast.error('Failed to load backups');
    } finally {
      setIsLoading(false);
    }
  }, [activeNote]);

  useEffect(() => {
    if (isBackupsModalOpen && activeNote) {
      void loadBackups();
      setSelectedBackup(null);
      setIsPreviewing(false);
      setPreviewContent(null);
    }
  }, [isBackupsModalOpen, activeNote, loadBackups]);

  const handlePreview = async (backup: BackupEntry) => {
    setSelectedBackup(backup);
    setIsLoadingPreview(true);
    setIsPreviewing(true);
    setPreviewContent(null);
    try {
      const content = await db.getBackupContent(backup.fileName);
      setPreviewContent(content);
    } catch (err) {
      console.warn('[BackupsModal] Failed to load backup preview:', err);
      toast.error('Failed to load backup preview');
      setIsPreviewing(false);
    } finally {
      setIsLoadingPreview(false);
    }
  };

  const handleRestore = async (backup: BackupEntry) => {
    if (!activeNote) return;
    const isConfirmed = await confirm(
      `Restore this backup from ${format(backup.timestamp, 'MMM d, yyyy HH:mm')}? The current content will be overwritten.`,
    );
    if (!isConfirmed) return;

    setRestoringId(backup.fileName);
    try {
      const isRestored = await db.restoreBackup(
        activeNote.id,
        backup.fileName,
        activeNote.notebookId,
      );
      if (isRestored) {
        await useNotesStore.getState().reloadNoteFromDisk(activeNote.id);
        toast.success('Backup restored');
        closeBackupsModal();
      } else {
        toast.error('Failed to restore backup');
      }
    } catch (err) {
      console.warn('[BackupsModal] Restore failed:', err);
      toast.error('Restore failed');
    } finally {
      setRestoringId(null);
    }
  };

  const handleDelete = async (backup: BackupEntry) => {
    const isConfirmed = await confirm('Delete this backup? This cannot be undone.');
    if (!isConfirmed) return;
    try {
      await db.deleteBackup(backup.fileName);
      toast.success('Backup deleted');
      setBackups((prev) => prev.filter((b) => b.fileName !== backup.fileName));
    } catch (err) {
      console.warn('[BackupsModal] Failed to delete backup:', err);
      toast.error('Failed to delete backup');
    }
  };

  return (
    <Dialog open={isBackupsModalOpen} onOpenChange={closeBackupsModal}>
      <DialogContent
        className={`flex flex-col ${
          isPreviewing ? 'sm:max-w-4xl h-5/6 max-h-[85vh]' : 'sm:max-w-lg max-h-screen-inner'
        }`}
      >
        {!isPreviewing ? (
          <>
            <DialogHeader>
              <DialogTitle className="flex items-center gap-2">
                <IconClock strokeWidth={1.5} className="w-5 h-5" />
                Backup History
              </DialogTitle>
              <DialogDescription>
                {activeNote?.title || 'Current note'} — snapshots saved manually
              </DialogDescription>
            </DialogHeader>

            <ScrollArea
              className="flex-1 min-h-0 max-h-96"
              onClick={() => setSelectedBackup(null)}
            >
              {isLoading ? (
                <Flex className="h-32" align="center" justify="center">
                  <Text size="sm" className="text-muted-foreground">
                    Loading backups…
                  </Text>
                </Flex>
              ) : backups.length === 0 ? (
                <Flex className="h-32 gap-3" direction="col" align="center" justify="center">
                  <IconFileText strokeWidth={1} className="w-10 h-10 opacity-30" />
                  <Text size="sm" className="text-muted-foreground">
                    No backups yet
                  </Text>
                </Flex>
              ) : (
                <Box className="space-y-2 pr-1">
                  {backups.map((backup) => (
                    <Flex
                      key={backup.fileName}
                      align="center"
                      onClick={(e) => {
                        e.stopPropagation();
                        setSelectedBackup(backup);
                      }}
                      className={`gap-3 p-3 rounded-lg border cursor-pointer transition-colors ${
                        selectedBackup?.fileName === backup.fileName
                          ? 'border-border bg-accent'
                          : 'border-border bg-background hover:bg-muted/50'
                      }`}
                    >
                      <IconClock strokeWidth={1.5} className="w-4 h-4 shrink-0" />
                      <Box className="flex flex-col flex-1 min-w-0">
                        <Text size="sm" weight="medium" className="text-foreground">
                          {format(backup.timestamp, 'MMM d, yyyy · HH:mm:ss')}
                        </Text>
                        <Text size="xs" className="text-muted-foreground">
                          {formatDistanceToNow(backup.timestamp, { addSuffix: true })}
                        </Text>
                      </Box>
                      <Flex align="center" className="gap-1 shrink-0">
                        <Button
                          size="icon"
                          variant="ghost"
                          className="h-7 w-7 text-muted-foreground hover:text-foreground hover:bg-muted active:scale-95"
                          onClick={(e) => {
                            e.stopPropagation();
                            void handlePreview(backup);
                          }}
                          title="Preview backup"
                        >
                          <IconEye strokeWidth={1.5} className="w-4 h-4" />
                        </Button>
                        <Button
                          size="icon"
                          variant="ghost"
                          className="h-7 w-7 text-muted-foreground hover:text-destructive hover:bg-destructive/10 active:scale-95"
                          onClick={(e) => {
                            e.stopPropagation();
                            void handleDelete(backup);
                          }}
                          title="Delete backup"
                        >
                          <IconTrash strokeWidth={1.5} className="w-4 h-4" />
                        </Button>
                      </Flex>
                    </Flex>
                  ))}
                </Box>
              )}
            </ScrollArea>

            {backups.length >= MAX_BACKUPS_SHOWN && (
              <Text size="xs" className="text-muted-foreground text-center shrink-0 mb-4">
                Showing latest {MAX_BACKUPS_SHOWN} backups
              </Text>
            )}

            <DialogFooter className="flex space-x-2 mt-4">
              <Button variant="outline" className="flex-1" onClick={closeBackupsModal}>
                Cancel
              </Button>
              <Button
                className="flex-1 active:scale-95"
                onClick={() => selectedBackup && void handleRestore(selectedBackup)}
                disabled={!selectedBackup || restoringId !== null}
              >
                {restoringId ? 'Restoring...' : 'Restore'}
              </Button>
            </DialogFooter>
          </>
        ) : (
          <>
            <DialogHeader className="flex flex-row items-center gap-2 border-b pb-4 shrink-0">
              <Button
                variant="ghost"
                size="icon"
                onClick={() => setIsPreviewing(false)}
                className="h-8 w-8"
              >
                <IconArrowLeft strokeWidth={1.5} className="w-5 h-5" />
              </Button>
              <div className="flex flex-col gap-1 text-left">
                <DialogTitle className="flex items-center gap-2 m-0 text-lg">
                  Preview Backup
                </DialogTitle>
                <Text size="xs" className="text-muted-foreground m-0">
                  {selectedBackup ? format(selectedBackup.timestamp, 'MMM d, yyyy · HH:mm:ss') : ''}
                </Text>
              </div>
            </DialogHeader>

            <div className="flex-1 overflow-hidden relative min-h-0 bg-background/50 rounded-md border mt-2">
              {isLoadingPreview ? (
                <Flex className="h-full" align="center" justify="center">
                  <Text size="sm" className="text-muted-foreground">
                    Loading preview...
                  </Text>
                </Flex>
              ) : (
                <div className="absolute inset-0 overflow-y-auto px-6 py-4 prose prose-neutral dark:prose-invert max-w-full">
                  <Box className="relative">
                    <NotoEditor
                      id="backup-preview"
                      initialContent={previewContent}
                      isDarkMode={isDarkMode}
                      isReadOnly
                      customBlocks={appCustomBlocks}
                    />
                    <div className="absolute inset-0 z-10" />
                  </Box>
                </div>
              )}
            </div>

            <DialogFooter className="flex space-x-2 mt-4 pt-4 border-t shrink-0">
              <Button variant="outline" className="flex-1" onClick={() => setIsPreviewing(false)}>
                Back
              </Button>
              <Button
                className="flex-1 active:scale-95"
                onClick={() => selectedBackup && void handleRestore(selectedBackup)}
                disabled={!selectedBackup || restoringId !== null}
              >
                {restoringId ? 'Restoring...' : 'Restore This Backup'}
              </Button>
            </DialogFooter>
          </>
        )}
      </DialogContent>
    </Dialog>
  );
}
