import { useState, useEffect } from 'react';
import { useTasksStore } from '@notoplus/tasks';
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogFooter } from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Text } from '@/components/ui/Text';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { ActionArea } from '@/components/ui/ActionArea';
import { ColorPicker } from '@/components/ui/color-picker';

interface EditGlobalTagModalProps {
  isOpen: boolean;
  tagName: string;
  tagColor: string;
  tagId?: string;
  onClose: () => void;
  onSave?: (newName: string) => void;
}

export function EditGlobalTagModal({
  isOpen,
  tagName,
  tagColor,
  tagId,
  onClose,
  onSave,
}: EditGlobalTagModalProps) {
  const [editName, setEditName] = useState('');
  const [editColor, setEditColor] = useState('');

  const updateGlobalTag = useTasksStore((s) => s.updateGlobalTag);
  const upsertGlobalTag = useTasksStore((s) => s.upsertGlobalTag);
  const renameTagInAllTasks = useTasksStore((s) => s.renameTagInAllTasks);

  useEffect(() => {
    if (isOpen) {
      setEditName(tagName);
      setEditColor(tagColor || '#3b82f6');
    }
  }, [isOpen, tagName, tagColor]);

  const handleSave = async () => {
    const newName = editName.trim();
    if (!newName) return;

    if (tagId) {
      await updateGlobalTag(tagId, { name: newName, color: editColor });
    } else {
      await upsertGlobalTag(newName, editColor);
      if (tagName && newName !== tagName) {
        await renameTagInAllTasks(tagName, newName);
      }
    }

    onClose();
    onSave?.(newName);
  };

  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>{tagId ? 'Edit Tag' : 'Create Tag'}</DialogTitle>
        </DialogHeader>

        <Flex direction="col" gap="md" className="py-4">
          <Box className="space-y-2">
            <Text size="sm" weight="medium">
              Name
            </Text>
            <Flex align="center" gap="sm">
              <ColorPicker
                value={editColor}
                onChange={setEditColor}
                trigger={
                  <ActionArea
                    type="button"
                    className="w-9 h-9 rounded-md border border-border shrink-0 hover:opacity-90 transition-opacity focus:outline-none focus:ring-2 focus:ring-primary/50 active:scale-95"
                    style={{ backgroundColor: editColor }}
                  />
                }
              />
              <Input
                value={editName}
                onChange={(e) => setEditName(e.target.value)}
                placeholder="Enter tag name..."
                autoFocus
                className="flex-1"
              />
            </Flex>
          </Box>
        </Flex>

        <DialogFooter>
          <Button variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button onClick={handleSave} disabled={!editName.trim()}>
            {tagId ? 'Save Changes' : 'Create'}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
