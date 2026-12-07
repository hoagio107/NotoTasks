import React from 'react';
import { useTasksStore } from '@notoplus/tasks';
import {
  AppButton,
  AppSwitch,
  AppText,
  BottomSheetModal,
  Chip,
  Divider,
  ListItem,
  Row,
  Stack,
} from '@/components/ui';
import { PRIORITY_OPTIONS, SORT_OPTION_ITEMS } from '@/constants/tasks';
import { resolveProjectColor } from '@/constants/theme';
import {
  useScopedTaskFilterControls,
  type TaskFilterScope,
} from '@/hooks/useTaskFilterSort';
import { useAppStrings } from '@/i18n';

export interface TaskSortFilterModalProps {
  isVisible: boolean;
  onClose: () => void;
  scope?: TaskFilterScope;
  hideProjectFilter?: boolean;
  hideOverdueFilter?: boolean;
}

function toggleArrayValue(list: string[], item: string): string[] {
  return list.includes(item) ? list.filter((x) => x !== item) : [...list, item];
}

interface FilterDimensionsProps {
  scope: TaskFilterScope;
  hideProjectFilter: boolean;
  hideOverdueFilter: boolean;
}

const FilterDimensionsSection: React.FC<FilterDimensionsProps> = ({
  scope,
  hideProjectFilter,
  hideOverdueFilter,
}) => {
  const t = useAppStrings();
  const projects = useTasksStore((s) => s.projects);
  const globalTags = useTasksStore((s) => s.globalTags);
  const controls = useScopedTaskFilterControls(scope);
  const activeProjects = projects.filter((p) => p.status !== 'archived');

  return (
    <Stack gap="md">
      {!hideOverdueFilter ? (
        <ListItem
          title={t.toolbar.filterOverdueOnly}
          leftIcon="alert-circle"
          leftIconTone={controls.filterOverdue ? 'destructive' : 'muted'}
          className="px-0"
          rightNode={
            <AppSwitch
              value={controls.filterOverdue}
              onValueChange={controls.setFilterOverdue}
            />
          }
        />
      ) : null}

      <Stack gap="xs">
        <AppText variant="label" weight="semibold" tone="muted">
          {t.toolbar.filterByPriority}
        </AppText>
        <Row isWrap gap="xs">
          {PRIORITY_OPTIONS.map((opt) => (
            <Chip
              key={opt.id}
              label={opt.label}
              icon="flag"
              tone={opt.tone}
              isSelected={controls.filterPriority.includes(opt.id)}
              onPress={() =>
                controls.setFilterPriority(toggleArrayValue(controls.filterPriority, opt.id))
              }
            />
          ))}
        </Row>
      </Stack>

      {!hideProjectFilter && activeProjects.length > 0 ? (
        <Stack gap="xs">
          <AppText variant="label" weight="semibold" tone="muted">
            {t.toolbar.filterByProject}
          </AppText>
          <Row isWrap gap="xs">
            <Chip
              label={t.projectPicker.inbox}
              icon="inbox"
              isSelected={controls.filterProjectIds.includes('__inbox__')}
              onPress={() =>
                controls.setFilterProjectIds(
                  toggleArrayValue(controls.filterProjectIds, '__inbox__'),
                )
              }
            />
            {activeProjects.map((proj) => (
              <Chip
                key={proj.id}
                label={proj.name}
                dotColor={resolveProjectColor(proj.colorClass)}
                isSelected={controls.filterProjectIds.includes(proj.id)}
                onPress={() =>
                  controls.setFilterProjectIds(
                    toggleArrayValue(controls.filterProjectIds, proj.id),
                  )
                }
              />
            ))}
          </Row>
        </Stack>
      ) : null}

      {globalTags.length > 0 ? (
        <Stack gap="xs">
          <AppText variant="label" weight="semibold" tone="muted">
            {t.toolbar.filterByTag}
          </AppText>
          <Row isWrap gap="xs">
            {globalTags.map((tag) => (
              <Chip
                key={tag.id}
                label={`#${tag.name}`}
                dotColor={tag.color}
                isSelected={controls.filterTags.includes(tag.name)}
                onPress={() =>
                  controls.setFilterTags(toggleArrayValue(controls.filterTags, tag.name))
                }
              />
            ))}
          </Row>
        </Stack>
      ) : null}
    </Stack>
  );
};

export const TaskSortFilterModal: React.FC<TaskSortFilterModalProps> = ({
  isVisible,
  onClose,
  scope = 'today',
  hideProjectFilter = false,
  hideOverdueFilter = false,
}) => {
  const t = useAppStrings();
  const controls = useScopedTaskFilterControls(scope);

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={t.toolbar.filterButton}
      isScrollable
      heightPreset="tall"
      footer={
        <Row gap="sm">
          <AppButton
            label={t.toolbar.clearFilters}
            variant="secondary"
            size="md"
            onPress={() => {
              controls.clearTaskFilters();
              controls.setSortBy('default');
            }}
            className="flex-1"
          />
          <AppButton
            label={t.common.done}
            variant="primary"
            size="md"
            onPress={onClose}
            className="flex-1"
          />
        </Row>
      }
    >
      <Stack gap="md" className="p-4">
        <Stack gap="xs">
          <AppText variant="label" weight="semibold" tone="muted">
            {t.toolbar.sortTitle}
          </AppText>
          <Stack>
            {SORT_OPTION_ITEMS.map((opt, idx) => (
              <React.Fragment key={opt.id}>
                {idx > 0 ? <Divider /> : null}
                <ListItem
                  title={opt.label}
                  isSelected={controls.sortBy === opt.id}
                  className="px-1"
                  onPress={() => controls.setSortBy(opt.id)}
                />
              </React.Fragment>
            ))}
          </Stack>
        </Stack>

        <FilterDimensionsSection
          scope={scope}
          hideProjectFilter={hideProjectFilter}
          hideOverdueFilter={hideOverdueFilter}
        />
      </Stack>
    </BottomSheetModal>
  );
};
