import React from 'react';
import { Dialog, DialogContent } from '@/components/ui/dialog';
import { TaskAddContent } from './TaskAddContent';
import { Box } from '@/components/ui/Box';


export interface TaskQuickAddPopoverProps {
  isOpen: boolean;
  taskId?: string | null;
  onClose: () => void;
}

export function TaskQuickAddPopover({ isOpen, taskId, onClose }: TaskQuickAddPopoverProps) {
  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && onClose()}>
      <DialogContent style={{ width: '90vw' }} className="max-w-3xl overflow-hidden">
        <Box className="w-full">
          <TaskAddContent 
            onClose={onClose} 
            taskId={taskId || undefined} 
          />
        </Box>
      </DialogContent>
    </Dialog>
  );
}
