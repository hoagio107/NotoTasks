import React, { useMemo, useState } from 'react';
import { computeKnowledgeGraph, useNotesStore } from '@notoplus/notes';
import {
  AppButton,
  AppSwitch,
  AppText,
  Box,
  EmptyState,
  GraphCanvas,
  Row,
  Screen,
  Stack,
  Surface,
} from '@/components/ui';
import { WorkspaceSubHeader } from '@/components/navigation/WorkspaceSubHeader';
import { useAppStrings } from '@/i18n';

export interface KnowledgeGraphScreenProps {
  onBack?: () => void;
  onOpenNote: (noteId: string) => void;
}

const GRAPH_WIDTH = 344;
const GRAPH_HEIGHT = 420;

export const KnowledgeGraphScreen: React.FC<KnowledgeGraphScreenProps> = ({
  onBack,
  onOpenNote,
}) => {
  const t = useAppStrings();
  const notes = useNotesStore((s) => s.notes);
  const linksIndex = useNotesStore((s) => s.linksIndex);

  const [showOrphans, setShowOrphans] = useState(true);
  const [selectedNodeId, setSelectedNodeId] = useState<string | null>(null);

  const graph = useMemo(
    () =>
      computeKnowledgeGraph(notes, linksIndex, {
        width: GRAPH_WIDTH,
        height: GRAPH_HEIGHT,
        includeOrphans: showOrphans,
      }),
    [notes, linksIndex, showOrphans],
  );

  const selectedNote = useMemo(
    () => (selectedNodeId ? notes.find((n) => n.id === selectedNodeId) ?? null : null),
    [notes, selectedNodeId],
  );

  return (
    <Screen>
      <WorkspaceSubHeader
        title={t.notes.graph.title}
        subtitle={t.notes.graph.subtitle(graph.nodes.length, graph.edges.length)}
        onBack={onBack}
      />

      <Stack isFlex gap="md" className="p-4">
        <Row justify="between">
          <AppText variant="body" weight="medium">
            {t.notes.graph.showOrphans}
          </AppText>
          <AppSwitch value={showOrphans} onValueChange={setShowOrphans} />
        </Row>

        {graph.nodes.length === 0 ? (
          <EmptyState
            icon="git-branch"
            title={t.notes.graph.emptyTitle}
            subtitle={t.notes.graph.emptySubtitle}
          />
        ) : (
          <Box className="items-center">
            <GraphCanvas
              width={GRAPH_WIDTH}
              height={GRAPH_HEIGHT}
              nodes={graph.nodes.map((n) => ({
                id: n.id,
                label: n.title,
                x: n.x,
                y: n.y,
                radius: n.radius,
                isFocused: n.id === selectedNodeId,
                isHighlighted: n.isFavorite,
              }))}
              edges={graph.edges}
              onPressNode={(id) => setSelectedNodeId(id)}
            />
          </Box>
        )}

        {selectedNote ? (
          <Surface variant="card" radius="lg" padding="md">
            <Row justify="between" gap="sm">
              <Stack gap="none" isFlex>
                <AppText variant="body" weight="bold" numberOfLines={1}>
                  {selectedNote.title || t.notes.untitled}
                </AppText>
                <AppText variant="caption" tone="muted" numberOfLines={1}>
                  {selectedNote.notebookId === 'default'
                    ? t.notes.rootFolder
                    : selectedNote.notebookId}
                </AppText>
              </Stack>
              <AppButton
                label={t.notes.graph.openNoteAction}
                variant="primary"
                size="sm"
                onPress={() => onOpenNote(selectedNote.id)}
              />
            </Row>
          </Surface>
        ) : null}
      </Stack>
    </Screen>
  );
};
