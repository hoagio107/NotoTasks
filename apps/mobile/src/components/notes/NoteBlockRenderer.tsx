import React, { useEffect, useState } from 'react';
import { useNotesStore, type MobileBlockItem } from '@notoplus/notes';
import { openExternalUrl } from '@/api/vaultStorageAdapter';
import {
  AppIcon,
  AppImage,
  AppText,
  Box,
  Checkbox,
  Divider,
  InlineRichText,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';
import { blockItemToRichSegments } from './noteInlineMapper';

export interface NoteBlockRendererProps {
  blocks: ReadonlyArray<MobileBlockItem>;
  onToggleChecklist?: (blockId: string) => void;
  onPressWikiLink?: (noteId: string, title: string) => void;
  onPressTag?: (tag: string) => void;
}

const INDENT_CLASS: Record<number, string> = {
  0: '',
  1: 'pl-4',
  2: 'pl-8',
  3: 'pl-12',
  4: 'pl-16',
};

const ResolvedVaultImage: React.FC<{ relOrUri: string; caption?: string }> = ({
  relOrUri,
  caption,
}) => {
  const resolveAttachmentUri = useNotesStore((s) => s.resolveAttachmentUri);
  const [resolvedUri, setResolvedUri] = useState(relOrUri);

  useEffect(() => {
    let isActive = true;
    void resolveAttachmentUri(relOrUri).then((uri) => {
      if (isActive && uri) setResolvedUri(uri);
    });
    return () => {
      isActive = false;
    };
  }, [relOrUri, resolveAttachmentUri]);

  return <AppImage uri={resolvedUri} caption={caption} />;
};

const PreservedDesktopBlockCard: React.FC<{ blockType: string; summary?: string }> = ({
  blockType,
  summary,
}) => {
  const t = useAppStrings();
  return (
    <Surface variant="muted" radius="md" padding="sm">
      <Row gap="sm" align="start">
        <AppIcon name="sparkles" size="sm" tone="primary" />
        <Stack gap="none" isFlex>
          <AppText variant="caption" weight="semibold" tone="primary">
            {t.notes.preservedDesktopBlock(blockType)}
          </AppText>
          {summary ? (
            <AppText variant="caption" tone="muted" numberOfLines={3}>
              {summary}
            </AppText>
          ) : null}
        </Stack>
      </Row>
    </Surface>
  );
};

interface SingleBlockViewProps {
  item: MobileBlockItem;
  numberIndex: number;
  onToggleChecklist?: (blockId: string) => void;
  onPressWikiLink?: (noteId: string, title: string) => void;
  onPressTag?: (tag: string) => void;
}

const handleExternalLink = (href: string) => {
  void openExternalUrl(href);
};

const TextualBlockView: React.FC<{
  item: MobileBlockItem;
  indentClass: string;
  numberIndex: number;
  onToggleChecklist?: (blockId: string) => void;
  onPressWikiLink?: (noteId: string, title: string) => void;
  onPressTag?: (tag: string) => void;
}> = ({ item, indentClass, numberIndex, onToggleChecklist, onPressWikiLink, onPressTag }) => {
  const segments = blockItemToRichSegments(item);
  if (segments.length === 0) return <Box className="py-1.5" />;

  if (item.kind === 'heading') {
    const variant = item.headingLevel === 2 ? 'h2' : item.headingLevel === 3 ? 'h3' : 'h1';
    return (
      <Box className={indentClass}>
        <InlineRichText
          segments={segments}
          variant={variant}
          onPressWikiLink={onPressWikiLink}
          onPressTag={onPressTag}
          onPressLink={handleExternalLink}
        />
      </Box>
    );
  }
  if (item.kind === 'quote') {
    return (
      <Box className={indentClass}>
        <Surface variant="muted" radius="sm" padding="sm" className="border-l-2 border-primary">
          <InlineRichText
            segments={segments}
            variant="quote"
            onPressWikiLink={onPressWikiLink}
            onPressTag={onPressTag}
            onPressLink={handleExternalLink}
          />
        </Surface>
      </Box>
    );
  }
  if (item.kind === 'checkListItem') {
    return (
      <Row align="start" gap="sm" className={indentClass}>
        <Checkbox
          isChecked={Boolean(item.isChecked)}
          size="sm"
          onToggle={() => onToggleChecklist?.(item.id)}
          className="mt-1"
        />
        <Box isFlex>
          <InlineRichText
            segments={segments}
            isStrikethrough={Boolean(item.isChecked)}
            onPressWikiLink={onPressWikiLink}
            onPressTag={onPressTag}
            onPressLink={handleExternalLink}
          />
        </Box>
      </Row>
    );
  }
  if (item.kind === 'bulletListItem' || item.kind === 'numberedListItem') {
    const marker = item.kind === 'bulletListItem' ? '•' : `${numberIndex}.`;
    return (
      <Row align="start" gap="sm" className={indentClass}>
        <AppText variant="body" tone="muted" weight="semibold">
          {marker}
        </AppText>
        <Box isFlex>
          <InlineRichText
            segments={segments}
            onPressWikiLink={onPressWikiLink}
            onPressTag={onPressTag}
            onPressLink={handleExternalLink}
          />
        </Box>
      </Row>
    );
  }

  return (
    <Box className={indentClass}>
      <InlineRichText
        segments={segments}
        onPressWikiLink={onPressWikiLink}
        onPressTag={onPressTag}
        onPressLink={handleExternalLink}
      />
    </Box>
  );
};

const SingleBlockView: React.FC<SingleBlockViewProps> = ({
  item,
  numberIndex,
  onToggleChecklist,
  onPressWikiLink,
  onPressTag,
}) => {
  const indentClass = INDENT_CLASS[Math.min(4, Math.max(0, item.indentLevel))] ?? '';

  if (item.kind === 'divider') {
    return (
      <Box className="py-2">
        <Divider />
      </Box>
    );
  }
  if (item.kind === 'preserved') {
    return (
      <Box className={indentClass}>
        <PreservedDesktopBlockCard
          blockType={item.preservedType ?? 'desktop'}
          summary={item.preservedSummary}
        />
      </Box>
    );
  }
  if (item.kind === 'image') {
    return (
      <Box className={indentClass}>
        <ResolvedVaultImage relOrUri={item.imageUrl ?? ''} caption={item.caption} />
      </Box>
    );
  }
  if (item.kind === 'codeBlock') {
    return (
      <Box className={indentClass}>
        <Surface variant="muted" radius="md" padding="sm">
          {item.language ? (
            <AppText variant="micro" tone="muted" weight="semibold" className="mb-1">
              {item.language}
            </AppText>
          ) : null}
          <AppText variant="caption" className="font-mono">
            {item.text || ' '}
          </AppText>
        </Surface>
      </Box>
    );
  }
  return (
    <TextualBlockView
      item={item}
      indentClass={indentClass}
      numberIndex={numberIndex}
      onToggleChecklist={onToggleChecklist}
      onPressWikiLink={onPressWikiLink}
      onPressTag={onPressTag}
    />
  );
};

export const NoteBlockRenderer: React.FC<NoteBlockRendererProps> = ({
  blocks,
  onToggleChecklist,
  onPressWikiLink,
  onPressTag,
}) => {
  let numberedCounter = 0;

  return (
    <Stack gap="sm">
      {blocks.map((item) => {
        if (item.kind === 'numberedListItem') numberedCounter += 1;
        else numberedCounter = 0;
        return (
          <SingleBlockView
            key={item.id}
            item={item}
            numberIndex={numberedCounter}
            onToggleChecklist={onToggleChecklist}
            onPressWikiLink={onPressWikiLink}
            onPressTag={onPressTag}
          />
        );
      })}
    </Stack>
  );
};
