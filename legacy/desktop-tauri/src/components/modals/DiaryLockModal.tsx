import React, { useEffect, useState } from 'react';
import { IconCheck, IconLock } from '@tabler/icons-react';
import { useShallow } from 'zustand/react/shallow';
import { getDbKey } from '@/api/db/helpers';
import { useDiaryStore } from '@/stores/useDiaryStore';
import { useNotesStore } from '@/stores/useNotesStore';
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
import { Input } from '../ui/input';
import { Text } from '../ui/Text';

export function DiaryLockModal() {
  const { pendingAction, setPendingAction, unlock } = useDiaryStore(
    useShallow((s) => ({
      pendingAction: s.pendingAction,
      setPendingAction: s.setPendingAction,
      unlock: s.unlock,
    })),
  );
  const [password, setPassword] = useState('');
  const [hasError, setHasError] = useState(false);
  const [mode, setMode] = useState<'enter' | 'setup'>('enter');
  const [confirmPassword, setConfirmPassword] = useState('');

  const isOpen = pendingAction !== null;

  useEffect(() => {
    if (isOpen) {
      setPassword('');
      setConfirmPassword('');
      setHasError(false);
      const currentStoredPassword = localStorage.getItem(getDbKey('localnote-diary-password')) || '';
      setMode(currentStoredPassword ? 'enter' : 'setup');
    }
  }, [isOpen]);

  const handleClose = () => {
    setPendingAction(null);
  };

  const handleProceed = () => {
    if (pendingAction === 'open') {
      useNotesStore.getState().setCurrentView('diary');
    } else if (pendingAction === 'new') {
      useDiaryStore.getState().openModal();
    }
    unlock();
    handleClose();
  };

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const passwordStorageKey = getDbKey('localnote-diary-password');
    if (mode === 'enter') {
      const storedPassword = localStorage.getItem(passwordStorageKey) || '';
      if (password === storedPassword) {
        handleProceed();
      } else {
        setHasError(true);
      }
    } else if (password === confirmPassword && password.length > 0) {
      localStorage.setItem(passwordStorageKey, password);
      handleProceed();
    } else {
      setHasError(true);
    }
  };

  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && handleClose()}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <IconLock className="w-5 h-5" />
            {mode === 'setup' ? 'Set Diary Password' : 'Diary Locked'}
          </DialogTitle>
          <DialogDescription>
            {mode === 'setup'
              ? 'Enter a password to protect your diary entries. You can change this later in Settings.'
              : 'Please enter your password to access the diary.'}
          </DialogDescription>
        </DialogHeader>

        <form onSubmit={handleSubmit} className="flex flex-col gap-4 py-4">
          <Flex direction="col" gap="sm">
            <Input
              type="password"
              value={password}
              onChange={(e) => {
                setPassword(e.target.value);
                setHasError(false);
              }}
              placeholder="Password"
              className="w-full"
              autoFocus
            />
            {mode === 'setup' && (
              <Input
                type="password"
                value={confirmPassword}
                onChange={(e) => {
                  setConfirmPassword(e.target.value);
                  setHasError(false);
                }}
                placeholder="Confirm Password"
                className="w-full"
              />
            )}
            {hasError && (
              <Text size="sm" className="text-destructive font-medium">
                {mode === 'setup' ? 'Passwords do not match or are empty.' : 'Incorrect password.'}
              </Text>
            )}
          </Flex>

          <DialogFooter className="sm:justify-end">
            <Button type="button" variant="outline" onClick={handleClose}>
              Cancel
            </Button>
            <Button type="submit" variant="default" className="gap-2">
              <IconCheck className="w-4 h-4" />
              {mode === 'setup' ? 'Save & Continue' : 'Unlock'}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
