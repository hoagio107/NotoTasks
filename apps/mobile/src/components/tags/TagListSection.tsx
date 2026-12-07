import React, { useCallback } from 'react';
import type { GlobalTag, Task } from '@notoplus/tasks';
import {
  AppList,
  Badge,
  ColorSwatch,
  Divider,
  ListItem,
  MoreMenuButton,
  Row,
  Stack,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';

export type TagSortMode = 'name' | 'count';

export function computeTagTaskCounts(tasks: Task[]): Map<string, number> {
  const map = new Map<string, number>();
  for (const task of tasks) {
    if (task.cancelled) continue;
    for (const raw of task.tags ?? []) {
      const key = raw.toLowerCase();
      map.set(key, (map.get(key) ?? 0) + 1);
    }
  }
  return map;
}

export function filterAndSortGlobalTags(
  tags: GlobalTag[],
  searchTerm: string,
  sortMode: TagSortMode,
  countByTagName: Map<string, number>,
  intlLocale: string,
): GlobalTag[] {
  const query = searchTerm.trim().toLowerCase();
  const base = query ? tags.filter((tag) => tag.name.toLowerCase().includes(query)) : [...tags];
  return base.sort((a, b) => {
    if (sortMode === 'count') {
      const diff =
        (countByTagName.get(b.name.toLowerCase()) ?? 0) -
        (countByTagName.get(a.name.toLowerCase()) ?? 0);
      if (diff !== 0) return diff;
    }
    return a.name.localeCompare(b.name, intlLocale);
  });
}

export interface TagListSectionProps {
  tags: GlobalTag[];
  countByTagName: Map<string, number>;
  onEditTag: (tag: GlobalTag) => void;
  onDeleteTag: (tag: GlobalTag) => void;
}

export const TagListSection: React.FC<TagListSectionProps> = ({
  tags,
  countByTagName,
  onEditTag,
  onDeleteTag,
}) => {
  const t = useAppStrings();

  const renderItem = useCallback(
    ({ item, index }: { item: GlobalTag; index: number }) => {
      const count = countByTagName.get(item.name.toLowerCase()) ?? 0;

      return (
        <Stack>
          {index > 0 ? <Divider inset="md" /> : null}
          <ListItem
            title={`#${item.name}`}
            subtitle={t.tagsWorkspace.taskCountLabel(count)}
            leftNode={<ColorSwatch customColor={item.color} size="md" />}
            rightNode={
              <Row gap="xs">
                <Badge label={String(count)} tone="muted" size="xs" />
                <MoreMenuButton
                  menuTitle={`#${item.name}`}
                  accessibilityLabel={t.common.moreOptionsA11y}
                  size="sm"
                  iconSize="sm"
                  variant="ghost"
                  options={[
                    {
                      id: 'edit-tag',
                      label: t.common.edit,
                      icon: 'edit',
                      onPress: () => onEditTag(item),
                    },
                    {
                      id: 'delete-tag',
                      label: t.common.delete,
                      icon: 'trash',
                      isDestructive: true,
                      onPress: () => onDeleteTag(item),
                    },
                  ]}
                />
              </Row>
            }
          />
        </Stack>
      );
    },
    [countByTagName, onDeleteTag, onEditTag, t.common.delete, t.common.edit, t.common.moreOptionsA11y, t.tagsWorkspace],
  );

  return (
    <AppList
      data={tags}
      keyExtractor={(item) => item.id}
      renderItem={renderItem}
      className="flex-1 pt-1"
    />
  );
};
