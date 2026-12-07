import { create } from 'zustand';

export interface CustomStyleForm {
  name: string;
  scope: string;
  styleType: string;
  fontFamily: string;
  fontWeight: string;
  fontSize: string;
  color: string;
  background: string;
  quoteBackgroundColor: string;
  quoteIconColor: string;
  addQuickAccess: boolean;
  bold: boolean;
  italic: boolean;
  underline: boolean;
  strikethrough: boolean;
  textAlign: string;
  code: boolean;
  quote: boolean;
  deleteScope: string;
  lineHeight: string;
  marginTop: string;
  marginBottom: string;
  bulletListStyle: string;
  orderedListStyle: string;
  orderedListStart: number;
  letterSpacing: number;
  taskList: boolean;
  indent: number;
}

const defaultForm: CustomStyleForm = {
  name: '',
  scope: 'document',
  styleType: 'block',
  fontFamily: '',
  fontWeight: '',
  fontSize: '',
  color: '',
  background: '',
  quoteBackgroundColor: '',
  quoteIconColor: '',
  addQuickAccess: false,
  bold: false,
  italic: false,
  underline: false,
  strikethrough: false,
  textAlign: '',
  code: false,
  quote: false,
  deleteScope: 'document',
  lineHeight: '',
  marginTop: '',
  marginBottom: '',
  bulletListStyle: '',
  orderedListStyle: '',
  orderedListStart: 1,
  letterSpacing: 0,
  taskList: false,
  indent: 0,
};

interface CustomStyleModalState {
  isOpen: boolean;
  isEditing: boolean;
  editingStyleId: string | null;
  form: CustomStyleForm;

  openModal: (style?: Partial<CustomStyleForm> & { id?: string }) => void;
  closeModal: () => void;
  updateForm: (updates: Partial<CustomStyleForm>) => void;
  resetForm: () => void;
  
  toggleCodeBlock: () => void;
  toggleQuoteBlock: () => void;
  toggleTaskList: () => void;
}

export const useCustomStyleModalStore = create<CustomStyleModalState>((set, _get) => ({
  isOpen: false,
  isEditing: false,
  editingStyleId: null,
  form: { ...defaultForm },

  openModal: (style?: Partial<CustomStyleForm> & { id?: string }) => {
    if (style) {
      set({ 
        isOpen: true, 
        isEditing: true, 
        editingStyleId: style.id,
        form: { ...defaultForm, ...style } 
      });
    } else {
      set({ 
        isOpen: true, 
        isEditing: false, 
        editingStyleId: null,
        form: { ...defaultForm } 
      });
    }
  },

  closeModal: () => set({ isOpen: false }),

  updateForm: (updates: Partial<CustomStyleForm>) => set((state: CustomStyleModalState) => ({ form: { ...state.form, ...updates } })),

  resetForm: () => set({ form: { ...defaultForm } }),

  toggleCodeBlock: () => set((state: CustomStyleModalState) => {
    const code = !state.form.code;
    if (code) {
      return { form: { ...state.form, code, quote: false, bulletListStyle: '', orderedListStyle: '', taskList: false } };
    }
    return { form: { ...state.form, code } };
  }),

  toggleQuoteBlock: () => set((state) => {
    const quote = !state.form.quote;
    if (quote) {
      return { form: { ...state.form, quote, code: false, bulletListStyle: '', orderedListStyle: '', taskList: false } };
    }
    return { form: { ...state.form, quote } };
  }),

  toggleTaskList: () => set((state) => {
    const taskList = !state.form.taskList;
    if (taskList) {
      return { form: { ...state.form, taskList, code: false, quote: false, bulletListStyle: '', orderedListStyle: '' } };
    }
    return { form: { ...state.form, taskList } };
  }),
}));
