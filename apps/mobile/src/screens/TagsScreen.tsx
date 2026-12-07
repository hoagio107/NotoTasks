import React, { useMemo, useState } from 'react';
import { useTasksStore, type GlobalTag } from '@notoplus/tasks';
import {
  ConfirmDialog,
  EmptyState,
  Fab,
  IconButton,
  MoreMenuButton,
  Screen,
  TopSearchDrawer,
} from '@/components/ui';
import { WorkspaceSubHeader } from '@/components/navigation/WorkspaceSubHeader';
import { MobileTagFormModal } from '@/components/tags/MobileTagFormModal';
import {
  computeTagTaskCounts,
  filterAndSortGlobalTags,
  TagListSection,
  type TagSortMode,
} from '@/components/tags/TagListSection';
import { useMobileLocale } from '@/i18n';

export interface TagsScreenProps {
  onBack?: () => void;
}

export const TagsScreen: React.FC<TagsScreenProps> = ({ onBack }) => {
  const { intlLocale, t } = useMobileLocale();
  const globalTags = useTasksStore((s) => s.globalTags);
  const tasks = useTasksStore((s) => s.tasks);
  const upsertGlobalTag = useTasksStore((s) => s.upsertGlobalTag);
  const updateGlobalTag = useTasksStore((s) => s.updateGlobalTag);
  const removeTagFromAllTasks = useTasksStore((s) => s.removeTagFromAllTasks);

  const [searchTerm, setSearchTerm] = useState('');
  const [isSearchOpen, setIsSearchOpen] = useState(false);
  const [sortMode, setSortMode] = useState<TagSortMode>('name');
  const [isFormVisible, setIsFormVisible] = useState(false);
  const [editingTag, setEditingTag] = useState<GlobalTag | null>(null);
  const [deletingTag, setDeletingTag] = useState<GlobalTag | null>(null);

  const countByTagName = useMemo(() => computeTagTaskCounts(tasks), [tasks]);
  const sortedTags = useMemo(
    () => filterAndSortGlobalTags(globalTags, searchTerm, sortMode, countByTagName, intlLocale),
    [globalTags, searchTerm, sortMode, countByTagName, intlLocale],
  );

  const openCreateTag = () => {
    setEditingTag(null);
    setIsFormVisible(true);
  };

  const handleSaveTag = async (payload: { name: string; color: string }) => {
    if (editingTag) await updateGlobalTag(editingTag.id, payload);
    else await upsertGlobalTag(payload.name, payload.color);
  };

  const hasSearchQuery = Boolean(searchTerm.trim());

  return (
    <Screen>
      <WorkspaceSubHeader
        title={t.tagsWorkspace.title}
        subtitle={t.tagsWorkspace.tagCountLabel(globalTags.length)}
        onBack={onBack}
        rightNode={
          <>
            <IconButton
              icon="search"
              size="sm"
              iconSize="sm"
              variant={hasSearchQuery ? 'softPrimary' : 'ghost'}
              hasDot={hasSearchQuery}
              accessibilityLabel={t.common.searchPlaceholder}
              onPress={() => setIsSearchOpen(true)}
            />
            <MoreMenuButton
              menuTitle={t.toolbar.sortTitle}
              accessibilityLabel={t.toolbar.sortTitle}
              size="sm"
              iconSize="sm"
              variant="ghost"
              options={[
                {
                  id: 'sort-name',
                  label: t.tagsWorkspace.sortByName,
                  icon: sortMode === 'name' ? 'check' : 'tag',
                  tone: sortMode === 'name' ? 'primary' : 'default',
                  onPress: () => setSortMode('name'),
                },
                {
                  id: 'sort-count',
                  label: t.tagsWorkspace.sortByCount,
                  icon: sortMode === 'count' ? 'check' : 'bar-chart',
                  tone: sortMode === 'count' ? 'primary' : 'default',
                  onPress: () => setSortMode('count'),
                },
              ]}
            />
          </>
        }
      />

      <TopSearchDrawer
        isVisible={isSearchOpen}
        value={searchTerm}
        placeholder={t.common.searchPlaceholder}
        closeAccessibilityLabel={t.common.close}
        onChangeText={setSearchTerm}
        onClose={() => setIsSearchOpen(false)}
      />

      {sortedTags.length === 0 ? (
        <EmptyState
          icon="tag"
          title={t.tagsWorkspace.emptyTitle}
          subtitle={t.tagsWorkspace.emptySubtitle}
          actionLabel={t.tagsWorkspace.newTag}
          onAction={openCreateTag}
        />
      ) : (
        <TagListSection
          tags={sortedTags}
          countByTagName={countByTagName}
          onEditTag={(tag) => {
            setEditingTag(tag);
            setIsFormVisible(true);
          }}
          onDeleteTag={setDeletingTag}
        />
      )}

      <Fab accessibilityLabel={t.tagsWorkspace.newTag} onPress={openCreateTag} />
      <MobileTagFormModal
        isVisible={isFormVisible}
        editingTag={editingTag}
        onClose={() => setIsFormVisible(false)}
        onSubmit={handleSaveTag}
      />
      <ConfirmDialog
        isVisible={Boolean(deletingTag)}
        title={t.tagsWorkspace.deleteConfirmTitle}
        message={deletingTag ? t.tagsWorkspace.deleteConfirmMessage(deletingTag.name) : ''}
        confirmLabel={t.common.delete}
        cancelLabel={t.common.cancel}
        isDestructive
        onCancel={() => setDeletingTag(null)}
        onConfirm={() => {
          if (deletingTag) void removeTagFromAllTasks(deletingTag.id);
          setDeletingTag(null);
        }}
      />
    </Screen>
  );
};
