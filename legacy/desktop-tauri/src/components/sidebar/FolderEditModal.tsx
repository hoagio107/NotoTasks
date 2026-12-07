




import { useState, useEffect } from 'react';
import { Flex } from '../ui/Flex';
import { Text } from '../ui/Text';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogFooter,
} from '../ui/dialog';
import { Input } from '../ui/input';
import { Button } from '../ui/button';





import { type FileNode } from '@/api/db';

export interface FolderUpdateData {
  mode: 'create' | 'edit';
  title?: string;
  meta?: Record<string, unknown>;
}

interface FolderEditModalProps {
  isOpen: boolean;
  onOpenChange: (open: boolean) => void;
  node: FileNode | null;
  mode: 'create' | 'edit';
  onUpdate: (data: FolderUpdateData) => void;
}

export function FolderEditModal({ isOpen, onOpenChange, node, mode, onUpdate }: FolderEditModalProps) {
  const [title, setTitle] = useState('');
  const [description, setDescription] = useState('');

  useEffect(() => {
    if (isOpen) {
      if (mode === 'create') {
        setTitle('');
        setDescription('');
      } else if (node) {
        setTitle(node.name);
        setDescription(node.meta?.description || '');
      }
    }
  }, [isOpen, mode, node]);

  const handleUpdate = () => {
    onUpdate({
      title,
      mode,
      meta: {
        description,
      }
    });
    onOpenChange(false);
  };

  return (
    <Dialog open={isOpen} onOpenChange={onOpenChange}>
      <DialogContent  className="max-w-md">
        <DialogHeader>
          <DialogTitle>{mode === 'create' ? 'New Folder' : 'Edit Folder'}</DialogTitle>
        </DialogHeader>
        
        <Flex className="py-4" direction="col" gap="md">
          <Flex direction="col" gap="sm">
            <Text as="label" className="text-sm font-semibold text-foreground">Title</Text>
            <Input 
              value={title} 
              onChange={e => setTitle(e.target.value)} 
              placeholder="Folder title" 
              className="w-full" 
              onKeyDown={e => { if (e.key === 'Enter') handleUpdate(); }} 
            />
          </Flex>
          
          <Flex direction="col" gap="sm">
            <Text as="label" className="text-sm font-semibold text-foreground">Description</Text>
            <Input 
              value={description} 
              onChange={e => setDescription(e.target.value)} 
              placeholder="Optional description..." 
              className="w-full" 
            />
          </Flex>
          
        </Flex>
        
        <DialogFooter>
          <Button variant="default" className="w-full" disabled={!title?.trim()} onClick={handleUpdate}>
            {mode === 'create' ? 'Create' : 'Save changes'}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
