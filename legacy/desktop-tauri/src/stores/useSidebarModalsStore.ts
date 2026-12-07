import { create } from 'zustand';

interface SidebarModalsState {
  isMoveModalOpen: boolean;
  selectedNotebookId: string;
  noteToMoveId: string | null;

  isLinkModalOpen: boolean;

  isQrModalOpen: boolean;
  qrInput: string;

  isBarcodeModalOpen: boolean;
  barcodeInput: string;
  barcodeFormat: string;

  isChangeCaseModalOpen: boolean;

  isBackupsModalOpen: boolean;

  isTemplateModalOpen: boolean;

  // Actions
  openMoveModal: (noteId: string) => void;
  closeMoveModal: () => void;
  setSelectedNotebookId: (id: string) => void;

  openLinkModal: () => void;
  closeLinkModal: () => void;

  openQrModal: () => void;
  closeQrModal: () => void;
  setQrInput: (val: string) => void;

  openBarcodeModal: () => void;
  closeBarcodeModal: () => void;
  setBarcodeInput: (val: string) => void;
  setBarcodeFormat: (val: string) => void;

  openChangeCaseModal: () => void;
  closeChangeCaseModal: () => void;

  openBackupsModal: () => void;
  closeBackupsModal: () => void;

  openTemplateModal: () => void;
  closeTemplateModal: () => void;
}

export const useSidebarModalsStore = create<SidebarModalsState>((set) => ({
  isMoveModalOpen: false,
  selectedNotebookId: '',
  noteToMoveId: null,

  isLinkModalOpen: false,

  isQrModalOpen: false,
  qrInput: '',

  isBarcodeModalOpen: false,
  barcodeInput: '',
  barcodeFormat: 'CODE128',

  isChangeCaseModalOpen: false,

  isBackupsModalOpen: false,
  
  isTemplateModalOpen: false,

  openMoveModal: (noteId) => set({ isMoveModalOpen: true, noteToMoveId: noteId }),
  closeMoveModal: () => set({ isMoveModalOpen: false, noteToMoveId: null }),
  setSelectedNotebookId: (id) => set({ selectedNotebookId: id }),

  openLinkModal: () => set({ isLinkModalOpen: true }),
  closeLinkModal: () => set({ isLinkModalOpen: false }),

  openQrModal: () => set({ isQrModalOpen: true }),
  closeQrModal: () => set({ isQrModalOpen: false, qrInput: '' }),
  setQrInput: (val) => set({ qrInput: val }),

  openBarcodeModal: () => set({ isBarcodeModalOpen: true }),
  closeBarcodeModal: () => set({ isBarcodeModalOpen: false, barcodeInput: '' }),
  setBarcodeInput: (val) => set({ barcodeInput: val }),
  setBarcodeFormat: (val) => set({ barcodeFormat: val }),

  openChangeCaseModal: () => set({ isChangeCaseModalOpen: true }),
  closeChangeCaseModal: () => set({ isChangeCaseModalOpen: false }),

  openBackupsModal: () => set({ isBackupsModalOpen: true }),
  closeBackupsModal: () => set({ isBackupsModalOpen: false }),

  openTemplateModal: () => set({ isTemplateModalOpen: true }),
  closeTemplateModal: () => set({ isTemplateModalOpen: false }),
}));
