import { create } from 'zustand';
import { persist } from 'zustand/middleware';

export interface LocalProfile {
  id: string;
  name: string;
  color: string;
  email?: string;
  picture?: string;
  syncDir?: string;
  googleDriveConnected?: boolean;
  googleEmail?: string;
  googleAccessToken?: string;
  googleRefreshToken?: string;
  googleTokenExpiresAt?: number;
  lastDriveSyncAt?: number;
}

interface AuthState {
  accounts: LocalProfile[];
  activeAccountId: string | null;
  isAuthModalOpen: boolean;
  authModalTab: 'login' | 'switch';

  addOrUpdateAccount: (account: LocalProfile) => void;
  updateActiveAccount: (updates: Partial<LocalProfile>) => void;
  switchAccount: (accountId: string) => void;
  removeAccount: (accountId: string) => void;
  setAuthModalOpen: (isOpen: boolean, tab?: 'login' | 'switch') => void;
}

const DEFAULT_LOCAL_ACCOUNT: LocalProfile = {
  id: 'local',
  name: 'Local Workspace',
  color: '#3b82f6',
};

export const useAuthStore = create<AuthState>()(
  persist(
    (set, get) => ({
      accounts: [],
      activeAccountId: null,
      isAuthModalOpen: false,
      authModalTab: 'login',

      addOrUpdateAccount: (account) =>
        set((state) => {
          const existingIndex = state.accounts.findIndex((a) => a.id === account.id);
          const nextAccounts = [...state.accounts];
          if (existingIndex >= 0) {
            nextAccounts[existingIndex] = { ...nextAccounts[existingIndex], ...account };
          } else {
            nextAccounts.push(account);
          }
          return {
            accounts: nextAccounts,
            activeAccountId: account.id,
            isAuthModalOpen: false,
          };
        }),

      updateActiveAccount: (updates) =>
        set((state) => {
          if (!state.activeAccountId || !state.accounts.some((a) => a.id === state.activeAccountId)) {
            const initializedAccount: LocalProfile = { ...DEFAULT_LOCAL_ACCOUNT, ...updates };
            return {
              accounts: [...state.accounts, initializedAccount],
              activeAccountId: initializedAccount.id,
            };
          }
          return {
            accounts: state.accounts.map((a) =>
              a.id === state.activeAccountId ? { ...a, ...updates } : a,
            ),
          };
        }),

      switchAccount: (accountId) => {
        const account = get().accounts.find((a) => a.id === accountId);
        if (account) {
          set({ activeAccountId: accountId, isAuthModalOpen: false });
        }
      },

      removeAccount: (accountId) =>
        set((state) => {
          const nextAccounts = state.accounts.filter((a) => a.id !== accountId);
          const nextActiveId =
            state.activeAccountId === accountId
              ? (nextAccounts[0]?.id ?? null)
              : state.activeAccountId;
          return {
            accounts: nextAccounts,
            activeAccountId: nextActiveId,
          };
        }),

      setAuthModalOpen: (isOpen, tab = 'login') =>
        set({ isAuthModalOpen: isOpen, authModalTab: tab }),
    }),
    {
      name: 'notoplus-auth-storage',
      partialize: (state) => ({
        accounts: state.accounts,
        activeAccountId: state.activeAccountId,
      }),
    },
  ),
);

export const useActiveAccount = (): LocalProfile | null => {
  const accounts = useAuthStore((state) => state.accounts);
  const activeAccountId = useAuthStore((state) => state.activeAccountId);
  if (!activeAccountId) return null;
  return accounts.find((a) => a.id === activeAccountId) ?? null;
};
