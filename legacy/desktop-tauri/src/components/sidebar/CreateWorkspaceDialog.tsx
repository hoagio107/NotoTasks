import { useState, useEffect } from 'react';
import { generateId } from '@notoplus/core';
import { appLocalDataDir, join } from '@tauri-apps/api/path';
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogFooter, DialogDescription } from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ColorPicker } from '@/components/ui/color-picker';

export interface Workspace {
  id: string;
  name: string;
  path: string;
  color?: string;
  icon?: string;
}

interface CreateWorkspaceDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onSuccess: (workspace: Workspace) => void;
  initialData?: Workspace;
}

export function CreateWorkspaceDialog({ open: isOpen, onOpenChange, onSuccess, initialData }: CreateWorkspaceDialogProps) {
  const [name, setName] = useState('');
  const [color, setColor] = useState('#4472c4');

  useEffect(() => {
    if (isOpen) {
      setName(initialData?.name || '');
      setColor(initialData?.color || '#4472c4');
    }
  }, [isOpen, initialData]);

  const handleSave = async () => {
    if (!name) return;
    try {
      let finalPath = initialData?.path || '';
      const finalId = initialData?.id || generateId();

      if (!initialData) {
        const baseDir = await appLocalDataDir();
        const safeFolderName = name.replace(/[^a-zA-Z0-9-_]/g, '_');
        finalPath = await join(baseDir, 'Workspaces', safeFolderName);
      }

      onSuccess({
        id: finalId,
        name,
        path: finalPath,
        color,
      });
      onOpenChange(false);
    } catch (err) {
      console.error('Failed to save workspace:', err);
    }
  };

  const isEditing = !!initialData;

  return (
    <Dialog open={isOpen} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>{isEditing ? 'Edit Workspace' : 'Create Workspace'}</DialogTitle>
          <DialogDescription>
            {isEditing
              ? 'Update the name and color of your workspace.'
              : 'Give your new workspace a name and pick a color.'}
          </DialogDescription>
        </DialogHeader>

        <div className="grid gap-4 py-4">
          <div className="grid gap-2">
            <label
              htmlFor="name"
              className="text-sm font-medium leading-none peer-disabled:cursor-not-allowed peer-disabled:opacity-70 text-foreground"
            >
              Workspace Name
            </label>
            <div className="flex items-center gap-2">
              <ColorPicker
                value={color}
                onChange={setColor}
                trigger={
                  <button
                    type="button"
                    className="w-9 h-9 flex-shrink-0 rounded-md cursor-pointer outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 transition-transform active:scale-95"
                    style={{ backgroundColor: color }}
                    aria-label="Pick a color"
                  />
                }
              />
              <Input
                id="name"
                placeholder="E.g. Personal Notes"
                value={name}
                onChange={(e) => setName(e.target.value)}
                autoFocus
              />
            </div>
          </div>
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button
            className="bg-primary text-primary-foreground hover:bg-primary/90 active:scale-95"
            onClick={handleSave}
            disabled={!name}
          >
            {isEditing ? 'Save Changes' : 'Create Workspace'}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
