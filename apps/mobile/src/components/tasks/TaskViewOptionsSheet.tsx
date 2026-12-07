import React from 'react';
import { useTasksStore } from '@notoplus/tasks';
import {
  AppButton,
  AppSwitch,
  BottomSheetModal,
  Divider,
  ListItem,
  Row,
  Stack,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';

export interface TaskViewOptionsSheetProps {
  isVisible: boolean;
  onClose: () => void;
  showTimeBlockOption?: boolean;
  showLunarOption?: boolean;
}

export const TaskViewOptionsSheet: React.FC<TaskViewOptionsSheetProps> = ({
  isVisible,
  onClose,
  showTimeBlockOption = true,
  showLunarOption = true,
}) => {
  const t = useAppStrings();
  const showCompleted = useTasksStore((s) => s.showCompleted);
  const setShowCompleted = useTasksStore((s) => s.setShowCompleted);
  const showSubtasksInList = useTasksStore((s) => s.showSubtasksInList);
  const setShowSubtasksInList = useTasksStore((s) => s.setShowSubtasksInList);
  const showDescriptionsInList = useTasksStore((s) => s.showDescriptionsInList);
  const setShowDescriptionsInList = useTasksStore((s) => s.setShowDescriptionsInList);
  const showTagsInList = useTasksStore((s) => s.showTagsInList);
  const setShowTagsInList = useTasksStore((s) => s.setShowTagsInList);
  const showProjectsInList = useTasksStore((s) => s.showProjectsInList);
  const setShowProjectsInList = useTasksStore((s) => s.setShowProjectsInList);
  const showLunarCalendar = useTasksStore((s) => s.showLunarCalendar);
  const setShowLunarCalendar = useTasksStore((s) => s.setShowLunarCalendar);
  const groupByTimeBlock = useTasksStore((s) => s.groupByTimeBlock);
  const setGroupByTimeBlock = useTasksStore((s) => s.setGroupByTimeBlock);

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={t.toolbar.viewTitle}
      isScrollable
      footer={
        <Row justify="end">
          <AppButton label={t.common.done} variant="primary" size="sm" onPress={onClose} />
        </Row>
      }
    >
      <Stack className="py-1">
          <ListItem
            title={t.toolbar.showCompleted}
            leftIcon="check-circle"
            rightNode={<AppSwitch value={showCompleted} onValueChange={setShowCompleted} />}
          />
          <Divider inset="md" />
          <ListItem
            title={t.toolbar.showSubtasks}
            leftIcon="list-todo"
            rightNode={
              <AppSwitch value={showSubtasksInList} onValueChange={setShowSubtasksInList} />
            }
          />
          <Divider inset="md" />
          <ListItem
            title={t.toolbar.showDescriptions}
            leftIcon="list"
            rightNode={
              <AppSwitch value={showDescriptionsInList} onValueChange={setShowDescriptionsInList} />
            }
          />
          <Divider inset="md" />
          <ListItem
            title={t.toolbar.showTags}
            leftIcon="tag"
            rightNode={<AppSwitch value={showTagsInList} onValueChange={setShowTagsInList} />}
          />
          <Divider inset="md" />
          <ListItem
            title={t.toolbar.showProjects}
            leftIcon="folder"
            rightNode={
              <AppSwitch value={showProjectsInList} onValueChange={setShowProjectsInList} />
            }
          />
          {showLunarOption ? (
            <>
              <Divider inset="md" />
              <ListItem
                title={t.toolbar.showLunar}
                leftIcon="moon"
                rightNode={
                  <AppSwitch value={showLunarCalendar} onValueChange={setShowLunarCalendar} />
                }
              />
            </>
          ) : null}
          {showTimeBlockOption ? (
            <>
              <Divider inset="md" />
              <ListItem
                title={t.toolbar.groupByTimeBlock}
                leftIcon="clock"
                rightNode={
                  <AppSwitch value={groupByTimeBlock} onValueChange={setGroupByTimeBlock} />
                }
              />
            </>
          ) : null}
      </Stack>
    </BottomSheetModal>
  );
};

