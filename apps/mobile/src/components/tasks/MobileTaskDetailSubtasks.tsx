import React, { useMemo, useState } from 'react';
import {
  AppInput,
  AppText,
  Checkbox,
  Divider,
  IconButton,
  PressableRow,
  ProgressBar,
  Row,
  Stack,
} from '@/components/ui';
import type { DraftSubtaskItem } from '@/hooks/useTaskEditForm';
import { useAppStrings } from '@/i18n';

export interface MobileTaskDetailSubtasksProps {
  draftSubtasks?: DraftSubtaskItem[];
  onAddDraftSubtask?: (title: string, parentDraftId?: string) => void;
  onToggleDraftSubtask?: (id: string) => void;
  onDeleteDraftSubtask?: (id: string) => void;
}

interface SubtaskNode {
  id: string;
  title: string;
  completed: boolean;
  children: Array<{ id: string; title: string; completed: boolean }>;
}

function buildSubtaskTree(draftSubtasks: DraftSubtaskItem[]): SubtaskNode[] {
  return draftSubtasks
    .filter((s) => !s.parentId)
    .map((r) => ({
      id: r.id,
      title: r.title,
      completed: r.completed,
      children: draftSubtasks
        .filter((c) => c.parentId === r.id)
        .map((c) => ({ id: c.id, title: c.title, completed: c.completed })),
    }));
}

interface SubtaskRowItemProps {
  id: string;
  title: string;
  isCompleted: boolean;
  isNested?: boolean;
  addNestedLabel: string;
  onToggle: (id: string) => void;
  onDelete: (id: string) => void;
  onStartAddChild?: () => void;
}

const SubtaskRowItem: React.FC<SubtaskRowItemProps> = ({
  id,
  title,
  isCompleted,
  isNested = false,
  addNestedLabel,
  onToggle,
  onDelete,
  onStartAddChild,
}) => (
  <Row justify="between" className={isNested ? 'py-1.5 pl-6' : 'py-2'}>
    <PressableRow
      onPress={() => onToggle(id)}
      className="flex-row items-center gap-2.5 flex-1 pr-2"
    >
      <Checkbox isChecked={isCompleted} shape="square" size="sm" onToggle={() => onToggle(id)} />
      <AppText
        variant={isNested ? 'caption' : 'body'}
        tone={isCompleted ? 'muted' : 'default'}
        isStrikethrough={isCompleted}
        isFlex
        numberOfLines={1}
      >
        {title}
      </AppText>
    </PressableRow>
    <Row gap="sm">
      {!isNested && onStartAddChild ? (
        <IconButton
          icon="plus"
          size="sm"
          iconSize="sm"
          accessibilityLabel={addNestedLabel}
          onPress={onStartAddChild}
        />
      ) : null}
      <IconButton icon="trash" size="sm" iconSize="sm" tone="muted" onPress={() => onDelete(id)} />
    </Row>
  </Row>
);

export const MobileTaskDetailSubtasks: React.FC<MobileTaskDetailSubtasksProps> = ({
  draftSubtasks = [],
  onAddDraftSubtask,
  onToggleDraftSubtask,
  onDeleteDraftSubtask,
}) => {
  const t = useAppStrings();
  const [addingParentId, setAddingParentId] = useState<string | 'root' | null>(null);
  const [newTitle, setNewTitle] = useState('');

  const tree = useMemo(() => buildSubtaskTree(draftSubtasks), [draftSubtasks]);
  const flatItems = tree.flatMap((n) => [n, ...n.children]);
  const completedCount = flatItems.filter((n) => n.completed).length;
  const progress = flatItems.length > 0 ? completedCount / flatItems.length : 0;

  const handleToggle = (id: string) => {
    onToggleDraftSubtask?.(id);
  };

  const handleDelete = (id: string) => {
    onDeleteDraftSubtask?.(id);
  };

  const handleCommitAdd = () => {
    const trimmed = newTitle.trim();
    const target = addingParentId;
    setNewTitle('');
    setAddingParentId(null);
    if (!trimmed || !target) return;
    onAddDraftSubtask?.(trimmed, target === 'root' ? undefined : target);
  };

  return (
    <Stack gap="sm">
      <Row justify="between">
        <AppText variant="label" weight="semibold" tone="muted">{t.subtasks.heading}</AppText>
        {flatItems.length > 0 ? (
          <AppText variant="caption" weight="medium" tone="muted">{`${completedCount}/${flatItems.length}`}</AppText>
        ) : null}
      </Row>
      {flatItems.length > 0 ? <ProgressBar progress={progress} /> : null}
      <Stack>
        {tree.map((node) => (
          <React.Fragment key={node.id}>
            <SubtaskRowItem
              id={node.id}
              title={node.title}
              isCompleted={node.completed}
              addNestedLabel={t.subtasks.addNestedA11y}
              onToggle={handleToggle}
              onDelete={handleDelete}
              onStartAddChild={() => { setNewTitle(''); setAddingParentId(node.id); }}
            />
            {node.children.map((child) => (
              <SubtaskRowItem
                key={child.id}
                id={child.id}
                title={child.title}
                isCompleted={child.completed}
                isNested
                addNestedLabel={t.subtasks.addNestedA11y}
                onToggle={handleToggle}
                onDelete={handleDelete}
              />
            ))}
            {addingParentId === node.id ? (
              <Row gap="sm" className="pl-6 py-1">
                <AppInput
                  value={newTitle}
                  onChangeText={setNewTitle}
                  placeholder={t.subtasks.addNestedPlaceholder}
                  variant="underline"
                  isAutoFocus
                  onSubmitEditing={handleCommitAdd}
                  onBlur={() => { if (!newTitle.trim()) setAddingParentId(null); }}
                  className="flex-1"
                />
                <IconButton icon="check" size="xs" iconSize="sm" tone="primary" onPress={handleCommitAdd} />
              </Row>
            ) : null}
            <Divider />
          </React.Fragment>
        ))}
      </Stack>
      {addingParentId === 'root' ? (
        <Row gap="sm" className="pl-2 pt-1">
          <AppInput
            value={newTitle}
            onChangeText={setNewTitle}
            placeholder={t.subtasks.addPlaceholder}
            variant="underline"
            isAutoFocus
            onSubmitEditing={handleCommitAdd}
            onBlur={() => { if (!newTitle.trim()) setAddingParentId(null); }}
            className="flex-1"
          />
          <IconButton icon="check" size="xs" iconSize="sm" tone="primary" onPress={handleCommitAdd} />
        </Row>
      ) : (
        <Row justify="end">
          <IconButton
            icon="plus"
            variant="softPrimary"
            size="sm"
            iconSize="sm"
            shape="rounded"
            accessibilityLabel={t.subtasks.addButton}
            onPress={() => { setNewTitle(''); setAddingParentId('root'); }}
          />
        </Row>
      )}
    </Stack>
  );
};
