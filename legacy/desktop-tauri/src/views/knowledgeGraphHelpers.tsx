import { useEffect, useRef } from 'react';
import { IconBook, IconHash } from '@tabler/icons-react';
import type { LinkObject, NodeObject } from 'react-force-graph-2d';
import type { LinksIndex, NoteMetadata } from '@/api/db';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';

export interface GraphNode extends NodeObject {
  id: string;
  title: string;
  notebookId: string;
  tags: string[];
  linkCount: number;
  color: string;
  x?: number;
  y?: number;
}

export interface GraphLink extends LinkObject {
  source: string;
  target: string;
}

export interface GraphData {
  nodes: GraphNode[];
  links: GraphLink[];
}

export interface TooltipState {
  x: number;
  y: number;
  node: GraphNode;
}

export interface FilterState {
  notebooks: string[];
  tags: string[];
  minLinks: number;
}

const PALETTE = [
  '#7C6AF7',
  '#4DA6FF',
  '#34D399',
  '#FB923C',
  '#F472B6',
  '#A78BFA',
  '#38BDF8',
  '#FBBF24',
  '#6EE7B7',
  '#F87171',
];

export function notebookColor(notebookId: string, notebookIds: string[]): string {
  const idx = notebookIds.indexOf(notebookId);
  return PALETTE[Math.abs(idx) % PALETTE.length];
}

export function buildKnowledgeGraphData(
  notes: NoteMetadata[],
  linksIndex: LinksIndex,
  notebookIds: string[],
  filter: FilterState,
): GraphData {
  const noteMap = new Map(notes.map((n) => [n.id, n]));
  const degree = new Map<string, number>();
  for (const [noteId, entry] of Object.entries(linksIndex)) {
    degree.set(noteId, (degree.get(noteId) ?? 0) + entry.outgoing.length + entry.incoming.length);
  }

  const filteredNotes = notes.filter((n) => {
    if (filter.notebooks.length > 0 && !filter.notebooks.includes(n.notebookId)) return false;
    if (filter.tags.length > 0 && !filter.tags.some((t) => (n.tags ?? []).includes(t))) {
      return false;
    }
    return (degree.get(n.id) ?? 0) >= filter.minLinks;
  });
  const filteredIds = new Set(filteredNotes.map((n) => n.id));

  const nodes: GraphNode[] = filteredNotes.map((n) => ({
    id: n.id,
    title: n.title || 'Untitled',
    notebookId: n.notebookId,
    tags: n.tags ?? [],
    linkCount: degree.get(n.id) ?? 0,
    color: notebookColor(n.notebookId, notebookIds),
  }));

  const links: GraphLink[] = [];
  const seen = new Set<string>();
  for (const [sourceId, entry] of Object.entries(linksIndex)) {
    if (!filteredIds.has(sourceId)) continue;
    for (const targetId of entry.outgoing) {
      const key = `${sourceId}->${targetId}`;
      if (filteredIds.has(targetId) && noteMap.has(targetId) && !seen.has(key)) {
        seen.add(key);
        links.push({ source: sourceId, target: targetId });
      }
    }
  }
  return { nodes, links };
}

export function paintKnowledgeGraphNode(
  node: NodeObject,
  ctx: CanvasRenderingContext2D,
  globalScale: number,
  selectedNodeId: string | null,
  isDarkMode: boolean,
): void {
  const gn = node as GraphNode;
  const isSelected = gn.id === selectedNodeId;
  const radius = Math.max(4, Math.min(14, 4 + Math.sqrt(gn.linkCount) * 2));
  const x = gn.x ?? 0;
  const y = gn.y ?? 0;
  const contrastColor = isDarkMode ? '#ffffff' : '#000000';

  if (isSelected) {
    ctx.beginPath();
    ctx.arc(x, y, radius + 4, 0, 2 * Math.PI);
    ctx.fillStyle = `${gn.color}44`;
    ctx.fill();
  }

  ctx.beginPath();
  ctx.arc(x, y, radius, 0, 2 * Math.PI);
  ctx.fillStyle = gn.color;
  ctx.fill();
  ctx.strokeStyle = isSelected ? contrastColor : `${gn.color}88`;
  ctx.lineWidth = (isSelected ? 2 : 1) / globalScale;
  ctx.stroke();

  if (globalScale >= 0.6) {
    const fontSize = Math.max(8, 12 / globalScale);
    ctx.font = `${fontSize}px system-ui, sans-serif`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    const defaultLabelColor = isDarkMode ? 'rgba(200,200,220,0.9)' : 'rgba(50,50,50,0.9)';
    ctx.fillStyle = isSelected ? contrastColor : defaultLabelColor;
    const truncated = gn.title.length > 20 ? `${gn.title.slice(0, 18)}…` : gn.title;
    ctx.fillText(truncated, x, y + radius + fontSize);
  }
}

export function ColorDot({ color }: { color: string }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (ref.current) ref.current.style.backgroundColor = color;
  }, [color]);
  return <Box ref={ref} className="w-3 h-3 rounded-full shrink-0" />;
}

export function TooltipBox({
  x,
  y,
  node,
  notebookName,
}: {
  x: number;
  y: number;
  node: GraphNode;
  notebookName: (id: string) => string;
}) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (ref.current) {
      ref.current.style.left = `${x}px`;
      ref.current.style.top = `${y}px`;
    }
  }, [x, y]);
  return (
    <Box
      ref={ref}
      className="absolute pointer-events-none z-50 bg-background border border-border rounded-lg shadow-xl px-3 py-2 max-w-48"
    >
      <Text size="sm" weight="semibold" className="text-foreground truncate block">
        {node.title}
      </Text>
      <Flex align="center" className="gap-1 mt-1">
        <IconBook strokeWidth={1.5} className="w-3 h-3 shrink-0" />
        <Text size="xs" className="text-muted-foreground truncate">
          {notebookName(node.notebookId)}
        </Text>
      </Flex>
      {node.tags.length > 0 && (
        <Flex className="gap-1 mt-1 flex-wrap">
          {node.tags.slice(0, 3).map((t) => (
            <Box
              key={t}
              className="inline-flex items-center gap-0.5 px-1 py-0.5 rounded bg-muted text-foreground text-xs"
            >
              <IconHash strokeWidth={2} className="w-3 h-3" />
              {t}
            </Box>
          ))}
        </Flex>
      )}
      <Text size="xs" className="text-muted-foreground mt-1">
        {node.linkCount} connection{node.linkCount !== 1 ? 's' : ''}
      </Text>
    </Box>
  );
}
