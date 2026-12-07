import { create } from 'zustand';

interface DialogOptions {
  title?: string;
  confirmText?: string;
  cancelText?: string;
}

interface DialogState {
  isOpen: boolean;
  message: string;
  title: string;
  confirmText: string;
  cancelText: string;
  resolvePromise: ((value: boolean) => void) | null;
  
  confirm: (msg: string, options?: DialogOptions) => Promise<boolean>;
  handleConfirm: () => void;
  handleCancel: () => void;
}

export const useDialogStore = create<DialogState>((set, get) => ({
  isOpen: false,
  message: '',
  title: 'Confirm',
  confirmText: 'Confirm',
  cancelText: 'Cancel',
  resolvePromise: null,

  confirm: (msg: string, options?: DialogOptions): Promise<boolean> => {
    set({
      message: msg,
      title: options?.title || 'Confirm',
      confirmText: options?.confirmText || 'OK',
      cancelText: options?.cancelText || 'Cancel',
      isOpen: true,
    });
    
    return new Promise((resolve) => {
      set({ resolvePromise: resolve });
    });
  },

  handleConfirm: () => {
    const { resolvePromise } = get();
    set({ isOpen: false });
    if (resolvePromise) {
      resolvePromise(true);
      set({ resolvePromise: null });
    }
  },

  handleCancel: () => {
    const { resolvePromise } = get();
    set({ isOpen: false });
    if (resolvePromise) {
      resolvePromise(false);
      set({ resolvePromise: null });
    }
  }
}));
