import type { AppTab, useNotesStore } from '@/stores/useNotesStore';

type StoreIndex = ReturnType<typeof useNotesStore.getState>['index'];

const GROUP_COLOR_MAP: Record<string, { text: string; border: string }> = {
  'bg-destructive': { text: 'text-destructive', border: 'border-destructive' },
  'bg-warning-solid': { text: 'text-warning-solid', border: 'border-warning-solid' },
  'bg-success-solid': { text: 'text-success-solid', border: 'border-success-solid' },
  'bg-background': { text: 'text-foreground', border: 'border-border' },
  'bg-muted-solid': { text: 'text-muted-foreground-solid', border: 'border-border-solid' },
  'bg-neutral-500': { text: 'text-neutral-500', border: 'border-neutral-500' },
  'bg-[#FF1E56]': { text: 'text-[#FF1E56]', border: 'border-[#FF1E56]' },
  'bg-[#FF7300]': { text: 'text-[#FF7300]', border: 'border-[#FF7300]' },
  'bg-[#FFD600]': { text: 'text-[#FFD600]', border: 'border-[#FFD600]' },
  'bg-[#00CC44]': { text: 'text-[#00CC44]', border: 'border-[#00CC44]' },
  'bg-[#00E5FF]': { text: 'text-[#00E5FF]', border: 'border-[#00E5FF]' },
  'bg-[#9E00FF]': { text: 'text-[#9E00FF]', border: 'border-[#9E00FF]' },
  'bg-[#FF00E5]': { text: 'text-[#FF00E5]', border: 'border-[#FF00E5]' },
  'bg-muted0': { text: 'text-blue-500', border: 'border-blue-500' },
  'bg-red-500': { text: 'text-red-500', border: 'border-red-500' },
  'bg-yellow-500': { text: 'text-yellow-500', border: 'border-yellow-500' },
  'bg-green-500': { text: 'text-green-500', border: 'border-green-500' },
  'bg-pink-500': { text: 'text-pink-500', border: 'border-pink-500' },
  'bg-purple-500': { text: 'text-purple-500', border: 'border-purple-500' },
  'bg-teal-500': { text: 'text-teal-500', border: 'border-teal-500' },
  'bg-orange-500': { text: 'text-orange-500', border: 'border-orange-500' },
};

export function getGroupColorClasses(color: string): { text: string; border: string } {
  return (
    GROUP_COLOR_MAP[color] ?? {
      text: color.replace('bg-', 'text-'),
      border: color.replace('bg-', 'border-'),
    }
  );
}

export function getFlareTextColor(color?: string): string {
  if (!color) return 'text-transparent';
  if (color.startsWith('#')) return '';
  return color.replace('bg-', 'text-');
}

export function getTabTitle(tab: AppTab, index: StoreIndex): string {
  if (tab.type === 'all-docs') return 'Home';
  if (tab.type === 'tasks') return 'Tasks';
  if (!tab.noteId || !index) return 'Note';

  const note = index.notes.find((n) => n.id === tab.noteId);
  if (note) return note.title || 'Untitled Note';

  const template = index.templates?.find((n) => n.id === tab.noteId);
  if (template) return template.title || 'Untitled Template';

  return 'Note';
}

export interface GroupedTabsEntry {
  groupId?: string;
  tabs: AppTab[];
}

export function groupConsecutiveTabs(tabs: AppTab[]): GroupedTabsEntry[] {
  const grouped: GroupedTabsEntry[] = [];
  for (const tab of tabs) {
    const last = grouped[grouped.length - 1];
    if (last && last.groupId === tab.groupId) {
      last.tabs.push(tab);
    } else {
      grouped.push({ groupId: tab.groupId, tabs: [tab] });
    }
  }
  return grouped;
}

export function buildRootSortableIds(tabs: AppTab[]): string[] {
  const ids: string[] = [];
  for (const tab of tabs) {
    if (tab.groupId) {
      const gid = `group-${tab.groupId}`;
      if (!ids.includes(gid)) ids.push(gid);
    } else {
      ids.push(tab.id);
    }
  }
  return ids;
}
