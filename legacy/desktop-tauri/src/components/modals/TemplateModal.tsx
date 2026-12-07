import React, { useMemo } from 'react';
import { IconDeviceLaptop, IconFileText, IconPlus } from '@tabler/icons-react';
import { format } from 'date-fns';
import { useShallow } from 'zustand/react/shallow';
import type { NoteMetadata } from '@/api/db';
import { useNotesStore } from '@/stores/useNotesStore';
import { useSidebarModalsStore } from '@/stores/useSidebarModalsStore';
import { Box } from '../ui/Box';
import { Button } from '../ui/button';
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from '../ui/dialog';
import { Flex } from '../ui/Flex';
import { ScrollArea } from '../ui/scroll-area';
import { Text } from '../ui/Text';

export function TemplateModal() {
  const isTemplateModalOpen = useSidebarModalsStore((s) => s.isTemplateModalOpen);
  const closeTemplateModal = useSidebarModalsStore((s) => s.closeTemplateModal);
  const { index, createNoteFromTemplate, createTemplate, openNote } = useNotesStore(
    useShallow((s) => ({
      index: s.index,
      createNoteFromTemplate: s.createNoteFromTemplate,
      createTemplate: s.createTemplate,
      openNote: s.openNote,
    })),
  );

  const templates = useMemo(() => {
    const merged: NoteMetadata[] = [];
    const seenIds = new Set<string>();
    for (const tmpl of [...(index?.notes?.filter((n) => n.isTemplate && !n.isTrashed) ?? []), ...(index?.templates ?? [])]) {
      if (!seenIds.has(tmpl.id)) {
        seenIds.add(tmpl.id);
        merged.push(tmpl);
      }
    }
    return merged;
  }, [index]);

  const handleCreateFromTemplate = async (templateId: string) => {
    try {
      const template = templates.find((t) => t.id === templateId);
      const newNoteId = await createNoteFromTemplate(
        'default',
        templateId,
        template?.title ? `${template.title} (New)` : 'New from Template',
      );
      if (newNoteId) {
        await openNote(newNoteId);
        closeTemplateModal();
      }
    } catch (error) {
      console.error('Failed to create note from template:', error);
    }
  };

  const handleCreateNewTemplate = async () => {
    try {
      const newTemplateId = await createTemplate('Untitled Template');
      if (newTemplateId) {
        await openNote(newTemplateId);
        closeTemplateModal();
      }
    } catch (error) {
      console.error('Failed to create template:', error);
    }
  };

  return (
    <Dialog open={isTemplateModalOpen} onOpenChange={closeTemplateModal}>
      <DialogContent className="sm:max-w-xl flex flex-col">
        <DialogHeader className="flex flex-col gap-1 text-left">
          <DialogTitle>New from Template</DialogTitle>
          <Text size="sm" className="text-muted-foreground">
            Select a template to quickly generate a new note.
          </Text>
        </DialogHeader>

        <ScrollArea className="flex-1 py-2">
          {templates.length === 0 ? (
            <Flex direction="col" align="center" justify="center" className="py-12 text-center">
              <Box className="size-12 rounded-full bg-background flex items-center justify-center mb-6">
                <IconDeviceLaptop strokeWidth={1.5} className="size-6" />
              </Box>
              <Text size="lg" weight="medium" className="mb-3">
                No templates yet
              </Text>
              <Text size="sm" className="text-muted-foreground mb-8 max-w-xs">
                Create a template to quickly generate new notes with pre-defined structures.
              </Text>
              <Button onClick={() => void handleCreateNewTemplate()} variant="default">
                <IconPlus strokeWidth={1.5} className="w-4 h-4 mr-2" />
                Create First Template
              </Button>
            </Flex>
          ) : (
            <Box className="grid grid-cols-2 gap-6">
              {templates.map((template) => (
                <Box
                  key={template.id}
                  onClick={() => void handleCreateFromTemplate(template.id)}
                  className="p-6 border border-border rounded-lg hover:border-ring hover:shadow-md hover:-translate-y-0.5 cursor-pointer transition-all bg-background group active:scale-95"
                >
                  <Flex align="center" gap="md" className="mb-3">
                    <Box className="size-8 rounded-md bg-background text-foreground-primary flex items-center justify-center shrink-0">
                      <IconFileText strokeWidth={1.5} size="16" />
                    </Box>
                    <Text
                      weight="medium"
                      className="truncate flex-1 group-hover:text-foreground-primary transition-colors"
                    >
                      {template.title || 'Untitled Template'}
                    </Text>
                  </Flex>
                  <Text size="xs" className="text-muted-foreground">
                    {template.updatedAt
                      ? `Updated ${format(template.updatedAt, 'MMM d, yyyy')}`
                      : 'No date'}
                  </Text>
                </Box>
              ))}
            </Box>
          )}
        </ScrollArea>

        {templates.length > 0 && (
          <DialogFooter className="border-t border-border pt-4 mt-2">
            <Button
              onClick={() => void handleCreateNewTemplate()}
              variant="default"
              className="w-full"
            >
              <IconPlus strokeWidth={1.5} className="size-4 mr-3" />
              Create New Template
            </Button>
          </DialogFooter>
        )}
      </DialogContent>
    </Dialog>
  );
}
