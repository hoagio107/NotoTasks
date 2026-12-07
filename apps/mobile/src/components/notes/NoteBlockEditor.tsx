import React, { useMemo, useState } from 'react';
import {
  createEmptyMobileBlock,
  useNotesStore,
  type MobileBlockItem,
  type MobileBlockKind,
} from '@notoplus/notes';
import { pickImageForVault } from '@/api/vaultStorageAdapter';
import {
  AppIcon,
  AppInput,
  AppText,
  Box,
  Checkbox,
  Divider,
  EditorToolbar,
  IconButton,
  Row,
  Stack,
  Surface,
  type EditorToolbarAction,
} from '@/components/ui';
import { useAppStrings, type AppStrings } from '@/i18n';
import { WikiLinkPickerModal } from './NotePickersModal';

export interface NoteBlockEditorProps {
  noteId?: string;
  blocks: ReadonlyArray<MobileBlockItem>;
  onChangeBlocks: (next: MobileBlockItem[]) => void;
}

const INDENT_CLASS: Record<number, string> = {
  0: '',
  1: 'pl-4',
  2: 'pl-8',
  3: 'pl-12',
  4: 'pl-16',
};

function getBlockPrefixMarker(item: MobileBlockItem, numberIndex: number): string | null {
  if (item.kind === 'bulletListItem') return '•';
  if (item.kind === 'numberedListItem') return `${numberIndex}.`;
  if (item.kind === 'heading') return `H${item.headingLevel ?? 1}`;
  if (item.kind === 'quote') return '┃';
  return null;
}

interface EditableBlockRowProps {
  item: MobileBlockItem;
  numberIndex: number;
  isFocused: boolean;
  onFocus: () => void;
  onUpdate: (patch: Partial<MobileBlockItem>) => void;
  onInsertBelow: () => void;
  onDelete: () => void;
}

const EditableBlockRow: React.FC<EditableBlockRowProps> = ({
  item,
  numberIndex,
  isFocused,
  onFocus,
  onUpdate,
  onInsertBelow,
  onDelete,
}) => {
  const t = useAppStrings();
  const indentClass = INDENT_CLASS[Math.min(4, Math.max(0, item.indentLevel))] ?? '';

  if (item.kind === 'divider') {
    return (
      <Row gap="sm" className={indentClass}>
        <Box isFlex>
          <Divider />
        </Box>
        <IconButton icon="trash" size="xs" iconSize="xs" tone="muted" onPress={onDelete} />
      </Row>
    );
  }

  if (item.kind === 'preserved') {
    return (
      <Surface variant="muted" radius="md" padding="sm" className={indentClass}>
        <Row justify="between" gap="sm">
          <Row gap="xs" isFlex>
            <AppIcon name="sparkles" size="xs" tone="primary" />
            <AppText variant="caption" tone="primary" weight="semibold" isFlex numberOfLines={1}>
              {t.notes.preservedDesktopBlock(item.preservedType ?? 'desktop')}
            </AppText>
          </Row>
          <IconButton icon="trash" size="xs" iconSize="xs" tone="muted" onPress={onDelete} />
        </Row>
      </Surface>
    );
  }

  if (item.kind === 'image') {
    return (
      <Surface variant="muted" radius="md" padding="sm" className={indentClass}>
        <Row justify="between" gap="sm">
          <Row gap="xs" isFlex>
            <AppIcon name="image" size="sm" tone="info" />
            <AppText variant="caption" tone="muted" isFlex numberOfLines={1}>
              {item.imageUrl || item.caption || 'image'}
            </AppText>
          </Row>
          <IconButton icon="trash" size="xs" iconSize="xs" tone="muted" onPress={onDelete} />
        </Row>
      </Surface>
    );
  }

  const marker = getBlockPrefixMarker(item, numberIndex);
  const inputVariant = item.kind === 'codeBlock' ? 'filled' : 'plain';
  const inputSize = item.kind === 'heading' ? 'lg' : 'md';

  return (
    <Row align="start" gap="xs" className={indentClass}>
      {item.kind === 'checkListItem' ? (
        <Checkbox
          isChecked={Boolean(item.isChecked)}
          size="sm"
          onToggle={() => onUpdate({ isChecked: !item.isChecked, isDirty: true })}
          className="mt-2.5"
        />
      ) : marker ? (
        <AppText variant="caption" weight="bold" tone="primary" className="pt-2.5 pr-1">
          {marker}
        </AppText>
      ) : null}

      <Box isFlex>
        <AppInput
          value={item.text}
          onChangeText={(text) => onUpdate({ text, isDirty: true })}
          placeholder={item.kind === 'codeBlock' ? t.notes.codePlaceholder : t.notes.blockPlaceholder}
          variant={inputVariant}
          size={inputSize}
          isMultiline
          isCompactMultiline
          onFocus={onFocus}
          onSubmitEditing={item.kind !== 'codeBlock' ? onInsertBelow : undefined}
        />
      </Box>

      {isFocused ? (
        <IconButton icon="x" size="xs" iconSize="xs" tone="muted" onPress={onDelete} className="mt-1.5" />
      ) : null}
    </Row>
  );
};

function buildEditorToolbarActions(params: {
  activeBlock?: MobileBlockItem;
  t: AppStrings;
  onToggleKind: (kind: MobileBlockKind, headingLevel?: 1 | 2 | 3) => void;
  onAppendSnippet: (snippet: string) => void;
  onOpenWikiPicker: () => void;
  onPickImage: () => void;
  onInsertDivider: () => void;
  onAddParagraph: () => void;
}): EditorToolbarAction[] {
  const { activeBlock, t, onToggleKind, onAppendSnippet, onOpenWikiPicker, onPickImage, onInsertDivider, onAddParagraph } = params;
  return [
    { key: 'h1', icon: 'heading-1', accessibilityLabel: t.notes.toolbar.h1, isActive: activeBlock?.kind === 'heading' && activeBlock.headingLevel === 1, onPress: () => onToggleKind('heading', 1) },
    { key: 'h2', icon: 'heading-2', accessibilityLabel: t.notes.toolbar.h2, isActive: activeBlock?.kind === 'heading' && activeBlock.headingLevel === 2, onPress: () => onToggleKind('heading', 2) },
    { key: 'bullet', icon: 'list', accessibilityLabel: t.notes.toolbar.bullet, isActive: activeBlock?.kind === 'bulletListItem', onPress: () => onToggleKind('bulletListItem') },
    { key: 'numbered', icon: 'list-ordered', accessibilityLabel: t.notes.toolbar.numbered, isActive: activeBlock?.kind === 'numberedListItem', onPress: () => onToggleKind('numberedListItem') },
    { key: 'check', icon: 'check-square', accessibilityLabel: t.notes.toolbar.checklist, isActive: activeBlock?.kind === 'checkListItem', onPress: () => onToggleKind('checkListItem') },
    { key: 'quote', icon: 'quote', accessibilityLabel: t.notes.toolbar.quote, isActive: activeBlock?.kind === 'quote', onPress: () => onToggleKind('quote') },
    { key: 'code', icon: 'code', accessibilityLabel: t.notes.toolbar.code, isActive: activeBlock?.kind === 'codeBlock', onPress: () => onToggleKind('codeBlock') },
    { key: 'bold', icon: 'bold', accessibilityLabel: t.notes.toolbar.bold, onPress: () => onAppendSnippet('**text**') },
    { key: 'italic', icon: 'italic', accessibilityLabel: t.notes.toolbar.italic, onPress: () => onAppendSnippet('*text*') },
    { key: 'wiki', icon: 'link', accessibilityLabel: t.notes.toolbar.wikiLink, onPress: onOpenWikiPicker },
    { key: 'tag', icon: 'hash', accessibilityLabel: t.notes.toolbar.tag, onPress: () => onAppendSnippet(' #tag') },
    { key: 'image', icon: 'image', accessibilityLabel: t.notes.toolbar.image, onPress: onPickImage },
    { key: 'divider', icon: 'minus', accessibilityLabel: t.notes.toolbar.divider, onPress: onInsertDivider },
    { key: 'add', icon: 'plus', accessibilityLabel: t.notes.toolbar.addBlock, onPress: onAddParagraph },
  ];
}

export const NoteBlockEditor: React.FC<NoteBlockEditorProps> = ({
  noteId,
  blocks,
  onChangeBlocks,
}) => {
  const t = useAppStrings();
  const importAttachment = useNotesStore((s) => s.importAttachment);
  const [focusedId, setFocusedId] = useState<string | null>(blocks[0]?.id ?? null);
  const [isWikiPickerVisible, setIsWikiPickerVisible] = useState(false);

  const activeIdx = useMemo(() => {
    const idx = blocks.findIndex((b) => b.id === focusedId);
    return idx >= 0 ? idx : Math.max(0, blocks.length - 1);
  }, [blocks, focusedId]);
  const activeBlock = blocks[activeIdx];

  const updateBlockAt = (index: number, patch: Partial<MobileBlockItem>) => {
    const next = blocks.map((b, i) => (i === index ? { ...b, ...patch } : b));
    onChangeBlocks(next);
  };

  const insertBlockAfter = (index: number, nextBlock: MobileBlockItem) => {
    const next = [...blocks.slice(0, index + 1), nextBlock, ...blocks.slice(index + 1)];
    onChangeBlocks(next);
    setFocusedId(nextBlock.id);
  };

  const deleteBlockAt = (index: number) => {
    if (blocks.length <= 1) {
      const fresh = createEmptyMobileBlock('paragraph');
      onChangeBlocks([fresh]);
      setFocusedId(fresh.id);
      return;
    }
    const next = blocks.filter((_, i) => i !== index);
    onChangeBlocks(next);
    setFocusedId(next[Math.max(0, index - 1)]?.id ?? null);
  };

  const handleToggleKind = (kind: MobileBlockKind, headingLevel?: 1 | 2 | 3) => {
    if (!activeBlock || activeBlock.kind === 'preserved') return;
    const isSame = activeBlock.kind === kind && (!headingLevel || activeBlock.headingLevel === headingLevel);
    updateBlockAt(activeIdx, {
      kind: isSame ? 'paragraph' : kind,
      headingLevel: !isSame && kind === 'heading' ? headingLevel ?? 1 : undefined,
      isChecked: !isSame && kind === 'checkListItem' ? false : undefined,
      isDirty: true,
    });
  };

  const handleAppendSnippet = (snippet: string) => {
    if (!activeBlock || activeBlock.kind === 'preserved') return;
    const separator = activeBlock.text && !activeBlock.text.endsWith(' ') && !snippet.startsWith(' ') ? ' ' : '';
    updateBlockAt(activeIdx, { text: `${activeBlock.text}${separator}${snippet}`, isDirty: true });
  };

  const handlePickImage = async () => {
    const picked = await pickImageForVault();
    if (!picked) return;
    const savedRel = await importAttachment(picked.uri, picked.name);
    if (!savedRel) return;
    insertBlockAfter(activeIdx, {
      ...createEmptyMobileBlock('image'),
      imageUrl: savedRel,
      caption: picked.name,
    });
  };

  const toolbarActions = buildEditorToolbarActions({
    activeBlock,
    t,
    onToggleKind: handleToggleKind,
    onAppendSnippet: handleAppendSnippet,
    onOpenWikiPicker: () => setIsWikiPickerVisible(true),
    onPickImage: () => void handlePickImage(),
    onInsertDivider: () => insertBlockAfter(activeIdx, createEmptyMobileBlock('divider')),
    onAddParagraph: () => insertBlockAfter(activeIdx, createEmptyMobileBlock('paragraph')),
  });

  let numberedCounter = 0;

  return (
    <Stack isFlex>
      <Stack gap="xs" className="pb-6">
        {blocks.map((item, idx) => {
          if (item.kind === 'numberedListItem') numberedCounter += 1;
          else numberedCounter = 0;
          return (
            <EditableBlockRow
              key={item.id}
              item={item}
              numberIndex={numberedCounter}
              isFocused={item.id === activeBlock?.id}
              onFocus={() => setFocusedId(item.id)}
              onUpdate={(patch) => updateBlockAt(idx, patch)}
              onInsertBelow={() => insertBlockAfter(idx, createEmptyMobileBlock('paragraph', item.indentLevel))}
              onDelete={() => deleteBlockAt(idx)}
            />
          );
        })}
      </Stack>

      <EditorToolbar actions={toolbarActions} />

      <WikiLinkPickerModal
        isVisible={isWikiPickerVisible}
        excludeNoteId={noteId}
        onSelectNote={(targetId, title) => handleAppendSnippet(`[[${title}|${targetId}]]`)}
        onClose={() => setIsWikiPickerVisible(false)}
      />
    </Stack>
  );
};
