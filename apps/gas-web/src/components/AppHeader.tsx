import { Menu, Moon, RefreshCw, Search, Sun } from 'lucide-react';
import type { GasSyncStatus } from '@/types/gas';

interface AppHeaderProps {
  title: string;
  searchQuery: string;
  syncStatus: GasSyncStatus;
  errorMessage: string | null;
  isDarkMode: boolean;
  onOpenMobileSidebar: () => void;
  onSearchChange: (value: string) => void;
  onSyncNow: () => void;
  onToggleDarkMode: () => void;
}

function getSyncButtonLabel(syncStatus: GasSyncStatus): string {
  if (syncStatus === 'syncing' || syncStatus === 'loading') return 'Đang đồng bộ...';
  if (syncStatus === 'error') return 'Lỗi đồng bộ';
  return 'Đồng bộ';
}

export function AppHeader({
  title,
  searchQuery,
  syncStatus,
  errorMessage,
  isDarkMode,
  onOpenMobileSidebar,
  onSearchChange,
  onSyncNow,
  onToggleDarkMode,
}: AppHeaderProps) {
  const isBusy = syncStatus === 'syncing' || syncStatus === 'loading';

  return (
    <header className="h-14 px-4 border-b border-slate-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 flex items-center justify-between gap-3 shrink-0">
      <div className="flex items-center gap-2.5 min-w-0">
        <button
          type="button"
          onClick={onOpenMobileSidebar}
          className="p-1.5 rounded-lg text-slate-500 hover:bg-slate-100 dark:hover:bg-zinc-800 md:hidden cursor-pointer"
        >
          <Menu className="w-5 h-5" />
        </button>
        <h1 className="font-bold text-base truncate">{title}</h1>
      </div>

      <div className="flex items-center gap-2 shrink-0">
        <div className="relative hidden sm:block">
          <Search className="w-3.5 h-3.5 text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2" />
          <input
            type="text"
            value={searchQuery}
            onChange={(e) => onSearchChange(e.target.value)}
            placeholder="Tìm kiếm..."
            className="w-44 lg:w-56 pl-8 pr-3 py-1.5 text-xs rounded-lg border border-slate-200 dark:border-zinc-700 bg-slate-50 dark:bg-zinc-800/60 focus:outline-none focus:ring-2 focus:ring-blue-500"
          />
        </div>

        <button
          type="button"
          onClick={onSyncNow}
          disabled={isBusy}
          title={errorMessage || 'Đồng bộ với Google Drive'}
          className={`inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium border transition-colors cursor-pointer ${
            syncStatus === 'error'
              ? 'border-rose-300 text-rose-600 bg-rose-50 dark:border-rose-500/40 dark:bg-rose-500/10 dark:text-rose-400'
              : 'border-slate-200 dark:border-zinc-700 text-slate-600 dark:text-zinc-300 hover:bg-slate-100 dark:hover:bg-zinc-800'
          }`}
        >
          <RefreshCw className={`w-3.5 h-3.5 ${isBusy ? 'animate-spin' : ''}`} />
          <span className="hidden md:inline">{getSyncButtonLabel(syncStatus)}</span>
        </button>

        <button
          type="button"
          onClick={onToggleDarkMode}
          className="p-2 rounded-lg text-slate-500 hover:bg-slate-100 dark:hover:bg-zinc-800 cursor-pointer"
          title="Đổi giao diện Sáng / Tối"
        >
          {isDarkMode ? <Sun className="w-4 h-4" /> : <Moon className="w-4 h-4" />}
        </button>
      </div>
    </header>
  );
}
