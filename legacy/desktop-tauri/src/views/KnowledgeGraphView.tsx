import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  IconFilter,
  IconMaximize,
  IconShare,
  IconZoomIn,
  IconZoomOut,
} from '@tabler/icons-react';
import ForceGraph2D, {
  type ForceGraphMethods,
  type LinkObject,
  type NodeObject,
} from 'react-force-graph-2d';
import { useShallow } from 'zustand/react/shallow';
import type { LinksIndex } from '@/api/db';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@/components/ui/empty';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { linksIndexService } from '@/services/linksIndexService';
import { useNotesStore } from '@/stores/useNotesStore';
import { KnowledgeGraphFilterPanel } from './KnowledgeGraphFilterPanel';
import {
  buildKnowledgeGraphData,
  paintKnowledgeGraphNode,
  TooltipBox,
  type FilterState,
  type GraphData,
  type GraphNode,
  type TooltipState,
} from './knowledgeGraphHelpers';

const GRAPH_ARROW_LENGTH = 4 as const;
const GRAPH_ARROW_REL_POS = 1 as const;
const GRAPH_COOLDOWN_TICKS = 100 as const;
const GRAPH_ALPHA_DECAY = 0.02 as const;
const GRAPH_VELOCITY_DECAY = 0.3 as const;

export function KnowledgeGraphView() {
  const { index, openNote, setCurrentView, isDarkMode } = useNotesStore(
    useShallow((s) => ({
      index: s.index,
      openNote: s.openNote,
      setCurrentView: s.setCurrentView,
      isDarkMode: s.isDarkMode,
    })),
  );
  const graphRef = useRef<ForceGraphMethods | undefined>(undefined);
  const containerRef = useRef<HTMLDivElement>(null);
  const [dimensions, setDimensions] = useState({ width: 800, height: 600 });
  const [linksIndex, setLinksIndex] = useState<LinksIndex>({});
  const [tooltip, setTooltip] = useState<TooltipState | null>(null);
  const [selectedNode, setSelectedNode] = useState<string | null>(null);
  const [showFilters, setShowFilters] = useState(false);
  const [filter, setFilter] = useState<FilterState>({ notebooks: [], tags: [], minLinks: 0 });

  useEffect(() => {
    setCurrentView('graph');
  }, [setCurrentView]);

  useEffect(() => {
    linksIndexService
      .getFullIndex()
      .then(setLinksIndex)
      .catch((err) => console.warn('[KnowledgeGraphView] Failed loading links index:', err));
  }, []);

  useEffect(() => {
    if (!containerRef.current) return;
    const ro = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const { width, height } = entry.contentRect;
        setDimensions({ width, height });
      }
    });
    ro.observe(containerRef.current);
    return () => ro.disconnect();
  }, []);

  const notes = useMemo(() => (index?.notes ?? []).filter((n) => !n.isTrashed), [index]);
  const notebooks = useMemo(() => {
    const baseNotebooks = index?.notebooks ?? [];
    const knownIds = new Set(baseNotebooks.map((nb) => nb.id));
    const extraNotebooks: Array<{ id: string; name: string }> = [];

    for (const note of notes) {
      if (note.notebookId && !knownIds.has(note.notebookId)) {
        knownIds.add(note.notebookId);
        let name = note.notebookId;
        if (name === 'default') name = 'Default Notebook';
        else if (name.includes('/')) name = name.split('/').filter(Boolean).pop() || name;
        extraNotebooks.push({ id: note.notebookId, name });
      }
    }
    return [...baseNotebooks, ...extraNotebooks];
  }, [index, notes]);

  const notebookIds = useMemo(() => notebooks.map((nb) => nb.id), [notebooks]);
  const allTags = useMemo(() => {
    const set = new Set<string>();
    for (const n of notes) {
      for (const t of n.tags ?? []) set.add(t);
    }
    return Array.from(set).sort();
  }, [notes]);

  const graphData = useMemo<GraphData>(
    () => buildKnowledgeGraphData(notes, linksIndex, notebookIds, filter),
    [notes, linksIndex, notebookIds, filter],
  );

  const paintNode = useCallback(
    (node: NodeObject, ctx: CanvasRenderingContext2D, globalScale: number) => {
      paintKnowledgeGraphNode(node, ctx, globalScale, selectedNode, isDarkMode);
    },
    [selectedNode, isDarkMode],
  );

  const linkColor = useCallback(
    (_link: LinkObject) => (isDarkMode ? 'rgba(150,150,180,0.3)' : 'rgba(100,100,120,0.2)'),
    [isDarkMode],
  );
  const linkWidth = useCallback((_link: LinkObject) => 1.5, []);

  const handleNodeHover = useCallback((node: NodeObject | null) => {
    if (!node) {
      setTooltip(null);
      return;
    }
    const gn = node as GraphNode;
    setTooltip({ x: gn.x ?? 0, y: gn.y ?? 0, node: gn });
  }, []);

  const handleNodeClick = useCallback(
    (node: NodeObject) => {
      const gn = node as GraphNode;
      setSelectedNode(gn.id);
      openNote(gn.id).catch((err) => console.warn('[KnowledgeGraphView] Open note error:', err));
    },
    [openNote],
  );

  const notebookName = useCallback(
    (nbId: string) => notebooks.find((nb) => nb.id === nbId)?.name ?? nbId,
    [notebooks],
  );

  const activeFilterCount =
    filter.notebooks.length + filter.tags.length + (filter.minLinks > 0 ? 1 : 0);

  return (
    <Flex className="h-full w-full bg-background" direction="col">
      <Flex
        className="h-14 border-b border-border bg-background px-6 shrink-0"
        align="center"
        justify="between"
      >
        <Flex align="center" className="gap-2">
          <IconShare strokeWidth={1.5} className="w-5 h-5" />
          <Text variant="h4">Knowledge Graph</Text>
          <Text size="sm" className="text-muted-foreground ml-2">
            {graphData.nodes.length} notes · {graphData.links.length} links
          </Text>
        </Flex>

        <Flex align="center" className="gap-2">
          <Button
            size="icon"
            variant="ghost"
            className="h-8 w-8"
            onClick={() => graphRef.current?.zoom(0.67, 300)}
          >
            <IconZoomOut strokeWidth={1.5} className="w-4 h-4" />
          </Button>
          <Button
            size="icon"
            variant="ghost"
            className="h-8 w-8"
            onClick={() => graphRef.current?.zoom(1.5, 300)}
          >
            <IconZoomIn strokeWidth={1.5} className="w-4 h-4" />
          </Button>
          <Button
            size="icon"
            variant="ghost"
            className="h-8 w-8"
            onClick={() => graphRef.current?.zoomToFit(400, 40)}
          >
            <IconMaximize strokeWidth={1.5} className="w-4 h-4" />
          </Button>

          <Button
            size="sm"
            variant={showFilters ? 'secondary' : 'ghost'}
            className="gap-2"
            onClick={() => setShowFilters((v) => !v)}
          >
            <IconFilter strokeWidth={1.5} className="w-4 h-4" />
            Filter
            {activeFilterCount > 0 && (
              <Box className="bg-background text-white text-xs rounded-full w-5 h-5 flex items-center justify-center font-bold">
                {activeFilterCount}
              </Box>
            )}
          </Button>
        </Flex>
      </Flex>

      <Flex className="flex-1 min-h-0" direction="row">
        <Box ref={containerRef} className="flex-1 relative bg-background overflow-hidden">
          {graphData.nodes.length === 0 ? (
            <Empty className="h-full border-none bg-transparent">
              <EmptyHeader>
                <EmptyMedia variant="page">
                  <IconShare strokeWidth={1.5} />
                </EmptyMedia>
                <EmptyTitle>No linked notes yet</EmptyTitle>
                <EmptyDescription>
                  Create wiki links using{' '}
                  <Text as="span" className="font-mono bg-muted px-1 rounded text-foreground">
                    [[
                  </Text>{' '}
                  in the editor to build your knowledge graph.
                </EmptyDescription>
              </EmptyHeader>
            </Empty>
          ) : (
            <ForceGraph2D
              ref={graphRef}
              width={dimensions.width}
              height={dimensions.height}
              graphData={graphData}
              nodeId="id"
              nodeCanvasObject={paintNode}
              nodeCanvasObjectMode={() => 'replace'}
              linkColor={linkColor}
              linkWidth={linkWidth}
              linkDirectionalArrowLength={GRAPH_ARROW_LENGTH}
              linkDirectionalArrowRelPos={GRAPH_ARROW_REL_POS}
              onNodeHover={handleNodeHover}
              onNodeClick={handleNodeClick}
              backgroundColor="transparent"
              cooldownTicks={GRAPH_COOLDOWN_TICKS}
              d3AlphaDecay={GRAPH_ALPHA_DECAY}
              d3VelocityDecay={GRAPH_VELOCITY_DECAY}
            />
          )}

          {tooltip && (
            <TooltipBox
              x={Math.min(dimensions.width - 200, Math.max(8, tooltip.x + 20))}
              y={Math.min(dimensions.height - 120, Math.max(8, tooltip.y - 40))}
              node={tooltip.node}
              notebookName={notebookName}
            />
          )}
        </Box>

        {showFilters && (
          <KnowledgeGraphFilterPanel
            notebooks={notebooks}
            notebookIds={notebookIds}
            allTags={allTags}
            filter={filter}
            onReset={() => setFilter({ notebooks: [], tags: [], minLinks: 0 })}
            onToggleNotebook={(nbId) =>
              setFilter((f) => ({
                ...f,
                notebooks: f.notebooks.includes(nbId)
                  ? f.notebooks.filter((x) => x !== nbId)
                  : [...f.notebooks, nbId],
              }))
            }
            onToggleTag={(tag) =>
              setFilter((f) => ({
                ...f,
                tags: f.tags.includes(tag) ? f.tags.filter((x) => x !== tag) : [...f.tags, tag],
              }))
            }
            onChangeMinLinks={(minLinks) => setFilter((f) => ({ ...f, minLinks }))}
          />
        )}
      </Flex>
    </Flex>
  );
}
