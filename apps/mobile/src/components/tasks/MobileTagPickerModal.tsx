import React, { useEffect, useMemo, useState } from 'react';
import { useTasksStore } from '@notoplus/tasks';
import {
  AppInput,
  AppText,
  BottomSheetModal,
  Box,
  Chip,
  ColorPalettePicker,
  ColorSwatch,
  Divider,
  EmptyState,
  ListItem,
  ModalActionFooter,
  Row,
  Stack,
} from '@/components/ui';
import { COLOR_SWATCH_PALETTE } from '@/constants/theme';
import { useMobileLocale } from '@/i18n';

export interface MobileTagPickerModalProps {
  isVisible: boolean;
  onClose: () => void;
  selectedTags: string[];
  onSelect: (tags: string[]) => void;
}

interface TagListViewProps {
  searchTerm: string;
  normalizedQuery: string;
  canCreateTag: boolean;
  localTags: string[];
  filteredTags: string[];
  colorMap: Map<string, string>;
  onSearchChange: (val: string) => void;
  onToggleTag: (tag: string) => void;
  onInitCreate: () => void;
}

const TagListView: React.FC<TagListViewProps> = ({
  searchTerm,
  normalizedQuery,
  canCreateTag,
  localTags,
  filteredTags,
  colorMap,
  onSearchChange,
  onToggleTag,
  onInitCreate,
}) => {
  const { t } = useMobileLocale();
  return (
    <Stack>
      <Box className="px-4 py-3">
        <AppInput
          value={searchTerm}
          onChangeText={onSearchChange}
          placeholder={t.tagPicker.searchPlaceholder}
          variant="filled"
          leadingIcon="search"
          autoCapitalize="none"
          onClear={() => onSearchChange('')}
          onSubmitEditing={canCreateTag ? onInitCreate : undefined}
        />
        {localTags.length > 0 ? (
          <Row isWrap gap="xs" className="mt-2.5">
            {localTags.map((tag) => (
              <Chip
                key={tag}
                label={`#${tag}`}
                dotColor={colorMap.get(tag.toLowerCase())}
                isSelected
                onRemove={() => onToggleTag(tag)}
              />
            ))}
          </Row>
        ) : null}
      </Box>
      <Divider />
      {canCreateTag ? (
        <>
          <ListItem
            title={t.tagPicker.createAction(normalizedQuery)}
            leftIcon="plus"
            leftIconTone="primary"
            onPress={onInitCreate}
          />
          <Divider inset="md" />
        </>
      ) : null}
      {filteredTags.length === 0 ? (
        <EmptyState
          icon="tag"
          title={t.tagPicker.emptyTitle}
          subtitle={t.tagPicker.emptySubtitle}
        />
      ) : (
        filteredTags.map((tag, idx) => (
          <React.Fragment key={tag}>
            {idx > 0 ? <Divider inset="md" /> : null}
            <ListItem
              title={`#${tag}`}
              leftNode={
                colorMap.has(tag.toLowerCase()) ? (
                  <ColorSwatch
                    customColor={colorMap.get(tag.toLowerCase()) ?? COLOR_SWATCH_PALETTE[0]}
                    size="sm"
                  />
                ) : undefined
              }
              leftIcon={colorMap.has(tag.toLowerCase()) ? undefined : 'tag'}
              isSelected={localTags.includes(tag)}
              onPress={() => onToggleTag(tag)}
            />
          </React.Fragment>
        ))
      )}
    </Stack>
  );
};

interface TagCreateViewProps {
  draftName: string;
  draftColor: string;
  onNameChange: (val: string) => void;
  onColorChange: (val: string) => void;
  onSubmit: () => void;
}

const TagCreateView: React.FC<TagCreateViewProps> = ({
  draftName,
  draftColor,
  onNameChange,
  onColorChange,
  onSubmit,
}) => {
  const { t } = useMobileLocale();
  return (
    <Stack gap="md" className="p-4">
      <AppInput
        value={draftName}
        onChangeText={onNameChange}
        placeholder={t.tagPicker.namePlaceholder}
        variant="filled"
        isAutoFocus
        autoCapitalize="none"
        onSubmitEditing={onSubmit}
      />
      <Stack gap="xs">
        <AppText variant="label" tone="muted">
          {t.tagPicker.colorLabel}
        </AppText>
        <ColorPalettePicker
          colors={COLOR_SWATCH_PALETTE}
          selectedColor={draftColor}
          onSelectColor={onColorChange}
        />
      </Stack>
    </Stack>
  );
};

export const MobileTagPickerModal: React.FC<MobileTagPickerModalProps> = ({
  isVisible,
  onClose,
  selectedTags,
  onSelect,
}) => {
  const { intlLocale, t } = useMobileLocale();
  const tasks = useTasksStore((s) => s.tasks);
  const globalTags = useTasksStore((s) => s.globalTags);
  const upsertGlobalTag = useTasksStore((s) => s.upsertGlobalTag);
  const [view, setView] = useState<'list' | 'create'>('list');
  const [searchTerm, setSearchTerm] = useState('');
  const [localTags, setLocalTags] = useState<string[]>([]);
  const [draftName, setDraftName] = useState('');
  const [draftColor, setDraftColor] = useState<string>(COLOR_SWATCH_PALETTE[0]);

  useEffect(() => {
    if (!isVisible) return;
    setView('list');
    setLocalTags([...selectedTags]);
    setSearchTerm('');
    setDraftName('');
    setDraftColor(COLOR_SWATCH_PALETTE[0]);
  }, [isVisible, selectedTags]);

  const colorMap = useMemo(() => {
    const map = new Map<string, string>();
    for (const gt of globalTags) map.set(gt.name.toLowerCase(), gt.color);
    return map;
  }, [globalTags]);

  const allAvailableTags = useMemo(() => {
    const tagSet = new Set<string>(localTags);
    globalTags.forEach((gt) => tagSet.add(gt.name));
    tasks.forEach((task) => task.tags?.forEach((tag) => tagSet.add(tag)));
    return Array.from(tagSet).sort((a, b) => a.localeCompare(b, intlLocale));
  }, [tasks, globalTags, localTags, intlLocale]);

  const normalizedQuery = searchTerm.replace(/^#+/, '').trim().toLowerCase();
  const filteredTags = useMemo(
    () => allAvailableTags.filter((tag) => tag.toLowerCase().includes(normalizedQuery)),
    [allAvailableTags, normalizedQuery],
  );
  const canCreateTag =
    Boolean(normalizedQuery) &&
    !allAvailableTags.some((tag) => tag.toLowerCase() === normalizedQuery);

  const handleToggleTag = (tag: string) => {
    setLocalTags((prev) =>
      prev.includes(tag) ? prev.filter((item) => item !== tag) : [...prev, tag],
    );
  };

  const handleInitCreate = () => {
    if (!normalizedQuery) return;
    setDraftName(searchTerm.replace(/^#+/, '').trim());
    setDraftColor(COLOR_SWATCH_PALETTE[0]);
    setView('create');
  };

  const handleConfirmCreate = async () => {
    const cleaned = draftName.replace(/^#+/, '').trim();
    if (!cleaned) return;
    const created = await upsertGlobalTag(cleaned, draftColor);
    const resolvedName = created?.name ?? cleaned;
    setLocalTags((prev) => (prev.includes(resolvedName) ? prev : [...prev, resolvedName]));
    setSearchTerm('');
    setView('list');
  };

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={view === 'create' ? t.tagPicker.createTitle : t.tagPicker.title}
      isScrollable
      heightPreset={view === 'create' ? 'auto' : 'tall'}
      footer={
        view === 'create' ? (
          <ModalActionFooter
            cancelLabel={t.common.cancel}
            confirmLabel={t.common.create}
            isConfirmDisabled={!draftName.trim()}
            onCancel={() => setView('list')}
            onConfirm={() => void handleConfirmCreate()}
          />
        ) : (
          <ModalActionFooter
            cancelLabel={t.common.cancel}
            confirmLabel={t.common.done}
            onCancel={onClose}
            onConfirm={() => {
              onSelect(localTags);
              onClose();
            }}
          />
        )
      }
    >
      {view === 'list' ? (
        <TagListView
          searchTerm={searchTerm}
          normalizedQuery={normalizedQuery}
          canCreateTag={canCreateTag}
          localTags={localTags}
          filteredTags={filteredTags}
          colorMap={colorMap}
          onSearchChange={setSearchTerm}
          onToggleTag={handleToggleTag}
          onInitCreate={handleInitCreate}
        />
      ) : (
        <TagCreateView
          draftName={draftName}
          draftColor={draftColor}
          onNameChange={setDraftName}
          onColorChange={setDraftColor}
          onSubmit={() => void handleConfirmCreate()}
        />
      )}
    </BottomSheetModal>
  );
};
