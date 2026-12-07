import React, { useMemo, useState } from 'react';
import { countActiveTaskFilters } from '@notoplus/tasks';
import {
  IconButton,
  MoreMenuButton,
  Row,
  TopSearchDrawer,
  type ActionMenuOption,
} from '@/components/ui';
import {
  useScopedTaskFilterControls,
  type TaskFilterScope,
} from '@/hooks/useTaskFilterSort';
import { useAppStrings } from '@/i18n';
import { TaskSortFilterModal } from './TaskSortFilterModal';
import { TaskViewOptionsSheet } from './TaskViewOptionsSheet';

export interface MobileTaskToolbarProps {
  scope?: TaskFilterScope;
  hideProjectFilter?: boolean;
  hideOverdueFilter?: boolean;
  onEnterSelectMode?: () => void;
  pageActions?: ReadonlyArray<ActionMenuOption>;
  showTimeBlockOption?: boolean;
  showLunarOption?: boolean;
}

export const MobileTaskToolbar: React.FC<MobileTaskToolbarProps> = ({
  scope = 'today',
  hideProjectFilter = false,
  hideOverdueFilter = false,
  onEnterSelectMode,
  pageActions,
  showTimeBlockOption = true,
  showLunarOption = true,
}) => {
  const t = useAppStrings();
  const controls = useScopedTaskFilterControls(scope);

  const [isSearchOpen, setIsSearchOpen] = useState(false);
  const [isFilterOpen, setIsFilterOpen] = useState(false);
  const [isViewOptionsOpen, setIsViewOptionsOpen] = useState(false);

  const activeFilters = countActiveTaskFilters({
    filterOverdue: controls.filterOverdue,
    filterPriority: controls.filterPriority,
    filterProjectIds: controls.filterProjectIds,
    filterTags: controls.filterTags,
  });
  const isFilterOrSortActive = activeFilters > 0 || controls.sortBy !== 'default';
  const hasSearchQuery = Boolean(controls.searchQuery.trim());

  const menuOptions = useMemo<ActionMenuOption[]>(() => {
    const options: ActionMenuOption[] = [];
    if (onEnterSelectMode) {
      options.push({
        id: 'select-mode',
        label: t.toolbar.selectModeButton,
        icon: 'check-square',
        tone: 'primary',
        onPress: onEnterSelectMode,
      });
    }
    if (pageActions) {
      options.push(...pageActions);
    }
    if (activeFilters > 0 || hasSearchQuery) {
      options.push({
        id: 'clear-filters',
        label: t.toolbar.clearFilters,
        icon: 'rotate-ccw',
        isDestructive: true,
        onPress: controls.clearTaskFilters,
      });
    }
    return options;
  }, [
    activeFilters,
    controls.clearTaskFilters,
    hasSearchQuery,
    onEnterSelectMode,
    pageActions,
    t.toolbar.clearFilters,
    t.toolbar.selectModeButton,
  ]);

  return (
    <>
      <Row gap="xs">
        <IconButton
          icon="search"
          size="sm"
          iconSize="sm"
          variant={hasSearchQuery ? 'softPrimary' : 'ghost'}
          tone={hasSearchQuery ? 'primary' : 'default'}
          hasDot={hasSearchQuery}
          accessibilityLabel={t.toolbar.searchButton}
          onPress={() => setIsSearchOpen(true)}
        />
        <IconButton
          icon="sliders"
          size="sm"
          iconSize="sm"
          variant={isFilterOrSortActive ? 'softPrimary' : 'ghost'}
          tone={isFilterOrSortActive ? 'primary' : 'default'}
          badgeCount={activeFilters > 0 ? activeFilters : undefined}
          hasDot={activeFilters === 0 && controls.sortBy !== 'default'}
          accessibilityLabel={t.toolbar.filterButton}
          onPress={() => setIsFilterOpen(true)}
        />
        <IconButton
          icon="eye"
          size="sm"
          iconSize="sm"
          variant="ghost"
          accessibilityLabel={t.toolbar.viewOptionsButton}
          onPress={() => setIsViewOptionsOpen(true)}
        />
        <MoreMenuButton
          options={menuOptions}
          menuTitle={t.common.actionsTitle}
          accessibilityLabel={t.common.moreOptionsA11y}
          size="sm"
          iconSize="sm"
          variant="ghost"
        />
      </Row>

      <TopSearchDrawer
        isVisible={isSearchOpen}
        value={controls.searchQuery}
        placeholder={t.toolbar.searchPlaceholder}
        closeAccessibilityLabel={t.common.close}
        onChangeText={controls.setSearchQuery}
        onClose={() => setIsSearchOpen(false)}
      />

      <TaskSortFilterModal
        isVisible={isFilterOpen}
        onClose={() => setIsFilterOpen(false)}
        scope={scope}
        hideProjectFilter={hideProjectFilter}
        hideOverdueFilter={hideOverdueFilter}
      />
      <TaskViewOptionsSheet
        isVisible={isViewOptionsOpen}
        onClose={() => setIsViewOptionsOpen(false)}
        showTimeBlockOption={showTimeBlockOption}
        showLunarOption={showLunarOption}
      />
    </>
  );
};
