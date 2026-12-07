import React from 'react';
import type { KnowledgeGraphData, NoteHeadingOutline, NoteMetadata } from '@notoplus/notes';
import {
  AppButton,
  AppText,
  Badge,
  Box,
  Chip,
  Divider,
  GraphCanvas,
  ListItem,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';

export const InspectorOutlineTab: React.FC<{ outline: ReadonlyArray<NoteHeadingOutline> }> = ({
  outline,
}) => {
  const t = useAppStrings();
  return (
    <Stack gap="xs">
      {outline.length === 0 ? (
        <AppText variant="caption" tone="muted">
          {t.notes.inspector.noOutline}
        </AppText>
      ) : (
        outline.map((h) => (
          <Box
            key={h.id}
            className={h.level === 2 ? 'pl-3 py-1' : h.level === 3 ? 'pl-6 py-1' : 'py-1'}
          >
            <AppText
              variant={h.level === 1 ? 'body' : 'caption'}
              weight={h.level === 1 ? 'semibold' : 'medium'}
              numberOfLines={2}
            >
              {h.text}
            </AppText>
          </Box>
        ))
      )}
    </Stack>
  );
};

export interface InspectorLinksTabProps {
  noteId: string;
  backlinks: ReadonlyArray<NoteMetadata>;
  outgoing: ReadonlyArray<NoteMetadata>;
  localGraph: KnowledgeGraphData | null;
  onSelectNote: (noteId: string) => void;
  onOpenFullGraph: () => void;
}

export const InspectorLinksTab: React.FC<InspectorLinksTabProps> = ({
  noteId,
  backlinks,
  outgoing,
  localGraph,
  onSelectNote,
  onOpenFullGraph,
}) => {
  const t = useAppStrings();
  return (
    <Stack gap="md">
      <Stack gap="xs">
        <Row justify="between">
          <AppText variant="label" tone="muted" isUppercase>
            {t.notes.inspector.backlinksHeading}
          </AppText>
          <Badge label={String(backlinks.length)} size="xs" />
        </Row>
        {backlinks.length === 0 ? (
          <AppText variant="caption" tone="muted">
            {t.notes.inspector.noBacklinks}
          </AppText>
        ) : (
          backlinks.map((item) => (
            <ListItem
              key={item.id}
              title={item.title || t.notes.untitled}
              leftIcon="file-text"
              leftIconTone="primary"
              className="px-0"
              onPress={() => onSelectNote(item.id)}
            />
          ))
        )}
      </Stack>

      <Divider />

      <Stack gap="xs">
        <Row justify="between">
          <AppText variant="label" tone="muted" isUppercase>
            {t.notes.inspector.outgoingHeading}
          </AppText>
          <Badge label={String(outgoing.length)} size="xs" />
        </Row>
        {outgoing.length === 0 ? (
          <AppText variant="caption" tone="muted">
            {t.notes.inspector.noOutgoing}
          </AppText>
        ) : (
          outgoing.map((item) => (
            <ListItem
              key={item.id}
              title={item.title || t.notes.untitled}
              leftIcon="link"
              leftIconTone="info"
              className="px-0"
              onPress={() => onSelectNote(item.id)}
            />
          ))
        )}
      </Stack>

      {localGraph && localGraph.nodes.length > 0 ? (
        <>
          <Divider />
          <Stack gap="sm">
            <AppText variant="label" tone="muted" isUppercase>
              {t.notes.inspector.localGraphHeading}
            </AppText>
            <GraphCanvas
              width={localGraph.width}
              height={localGraph.height}
              nodes={localGraph.nodes.map((n) => ({
                id: n.id,
                label: n.title,
                x: n.x,
                y: n.y,
                radius: n.radius,
                isFocused: n.isFocused,
                isHighlighted: n.isFavorite,
              }))}
              edges={localGraph.edges}
              showControls={false}
              onPressNode={(id) => {
                if (id !== noteId) onSelectNote(id);
              }}
            />
            <AppButton
              label={t.notes.inspector.openFullGraph}
              icon="git-branch"
              variant="softPrimary"
              size="sm"
              onPress={onOpenFullGraph}
            />
          </Stack>
        </>
      ) : null}
    </Stack>
  );
};

export interface InspectorInfoTabProps {
  note: NoteMetadata;
  words: number;
  chars: number;
  updatedStr: string;
  onOpenFolderPicker: () => void;
  onToggleFavorite: () => void;
  onToggleLock: () => void;
  onDuplicate: () => void;
  onTrash: () => void;
}

export const InspectorInfoTab: React.FC<InspectorInfoTabProps> = ({
  note,
  words,
  chars,
  updatedStr,
  onOpenFolderPicker,
  onToggleFavorite,
  onToggleLock,
  onDuplicate,
  onTrash,
}) => {
  const t = useAppStrings();
  const noteTags = Array.from(new Set([...(note.tags ?? []), ...(note.inlineTags ?? [])]));
  return (
    <Stack gap="md">
      <Surface variant="muted" radius="md" padding="sm">
        <Row justify="around">
          <AppText variant="caption" weight="semibold">
            {t.notes.inspector.statsWords(words)}
          </AppText>
          <AppText variant="caption" tone="muted">
            {t.notes.inspector.statsChars(chars)}
          </AppText>
        </Row>
      </Surface>

      {noteTags.length > 0 ? (
        <Stack gap="xs">
          <AppText variant="label" tone="muted">
            {t.notes.inspector.tagsLabel}
          </AppText>
          <Row isWrap gap="xs">
            {noteTags.map((tg) => (
              <Chip key={tg} label={`#${tg}`} isSelected />
            ))}
          </Row>
        </Stack>
      ) : null}

      <Stack>
        <ListItem
          title={t.notes.inspector.folderLabel}
          rightText={note.notebookId === 'default' ? t.notes.rootFolder : note.notebookId}
          leftIcon="folder"
          hasChevron
          className="px-0"
          onPress={onOpenFolderPicker}
        />
        <Divider />
        <ListItem
          title={t.notes.inspector.updatedLabel}
          rightText={updatedStr}
          leftIcon="clock"
          className="px-0"
        />
        <Divider />
        <ListItem
          title={note.isFavorite ? t.notes.noteActions.unfavorite : t.notes.noteActions.favorite}
          leftIcon="star"
          leftIconTone={note.isFavorite ? 'warning' : 'muted'}
          className="px-0"
          onPress={onToggleFavorite}
        />
        <Divider />
        <ListItem
          title={note.isLocked ? t.notes.noteActions.unlock : t.notes.noteActions.lock}
          leftIcon={note.isLocked ? 'unlock' : 'lock'}
          leftIconTone="muted"
          className="px-0"
          onPress={onToggleLock}
        />
        <Divider />
        <ListItem
          title={t.notes.noteActions.duplicate}
          leftIcon="copy"
          leftIconTone="primary"
          className="px-0"
          onPress={onDuplicate}
        />
        <Divider />
        <ListItem
          title={t.notes.noteActions.trash}
          leftIcon="trash"
          isDestructive
          className="px-0"
          onPress={onTrash}
        />
      </Stack>
    </Stack>
  );
};
