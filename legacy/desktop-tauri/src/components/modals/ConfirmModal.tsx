import { IconInfoCircle} from '@tabler/icons-react';

import React from 'react';

import { Flex } from '../ui/Flex';
import { Text } from '../ui/Text';
import { Button } from '../ui/button';
import { Dialog, DialogContent, DialogTitle, DialogHeader, DialogFooter } from '../ui/dialog';
import { useShallow } from 'zustand/react/shallow';
import { useDialogStore } from '@/stores/useDialogStore';

export function ConfirmModal() {
  const { isOpen, title, message, confirmText, cancelText, handleConfirm, handleCancel } = useDialogStore(
    useShallow((s) => ({
      isOpen: s.isOpen,
      title: s.title,
      message: s.message,
      confirmText: s.confirmText,
      cancelText: s.cancelText,
      handleConfirm: s.handleConfirm,
      handleCancel: s.handleCancel,
    })),
  );

  return (
    <Dialog open={isOpen} onOpenChange={(v) => { if (!v) handleCancel(); }}>
      <DialogContent  className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <IconInfoCircle strokeWidth={1.5} className="h-5 w-5" />
            {title}
          </DialogTitle>
        </DialogHeader>

        <Flex direction="col" gap="lg" className="py-2">
          <Text size="sm" variant="muted">
            {message}
          </Text>
        </Flex>

        <DialogFooter>
          <Button variant="outline" onClick={handleCancel}>
            {cancelText}
          </Button>
          <Button variant="default" onClick={handleConfirm}>
            {confirmText}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
