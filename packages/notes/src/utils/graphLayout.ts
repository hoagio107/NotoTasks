import type { LinksIndex, NoteMetadata } from '../types';

export interface GraphNode {
  id: string;
  title: string;
  notebookId: string;
  isFavorite: boolean;
  isFocused: boolean;
  degree: number;
  x: number;
  y: number;
  radius: number;
}

export interface GraphEdge {
  id: string;
  sourceId: string;
  targetId: string;
}

export interface KnowledgeGraphData {
  nodes: GraphNode[];
  edges: GraphEdge[];
  width: number;
  height: number;
}

export interface GraphBuildOptions {
  width: number;
  height: number;
  focusNoteId?: string;
  includeOrphans?: boolean;
  filterTag?: string;
}

const FORCE_ITERATIONS = 42;
const REPULSION_STRENGTH = 4200;
const SPRING_STRENGTH = 0.045;
const SPRING_REST_LENGTH = 86;
const CENTER_GRAVITY = 0.025;
const BASE_NODE_RADIUS = 7;
const MAX_NODE_RADIUS = 16;

function collectNeighborSet(focusNoteId: string, linksIndex: LinksIndex): Set<string> {
  const allowed = new Set<string>([focusNoteId]);
  const entry = linksIndex[focusNoteId];
  if (entry) {
    for (const id of entry.outgoing) allowed.add(id);
    for (const id of entry.incoming) allowed.add(id);
  }
  return allowed;
}

function buildFilteredEdges(
  validIds: Set<string>,
  linksIndex: LinksIndex,
): { edges: GraphEdge[]; degreeMap: Map<string, number> } {
  const edgeKeys = new Set<string>();
  const edges: GraphEdge[] = [];
  const degreeMap = new Map<string, number>();

  for (const [sourceId, entry] of Object.entries(linksIndex)) {
    if (!validIds.has(sourceId)) continue;
    for (const targetId of entry.outgoing) {
      if (!validIds.has(targetId) || sourceId === targetId) continue;
      const key = `${sourceId}->${targetId}`;
      if (edgeKeys.has(key)) continue;
      edgeKeys.add(key);
      edges.push({ id: key, sourceId, targetId });
      degreeMap.set(sourceId, (degreeMap.get(sourceId) ?? 0) + 1);
      degreeMap.set(targetId, (degreeMap.get(targetId) ?? 0) + 1);
    }
  }
  return { edges, degreeMap };
}

function applyRepulsionForces(
  nodes: GraphNode[],
  dispX: number[],
  dispY: number[],
): void {
  for (let i = 0; i < nodes.length; i++) {
    for (let j = i + 1; j < nodes.length; j++) {
      const dx = nodes[i].x - nodes[j].x || 0.5;
      const dy = nodes[i].y - nodes[j].y || 0.5;
      const distSq = Math.max(dx * dx + dy * dy, 64);
      const dist = Math.sqrt(distSq);
      const force = REPULSION_STRENGTH / distSq;
      const fx = (dx / dist) * force;
      const fy = (dy / dist) * force;
      dispX[i] += fx;
      dispY[i] += fy;
      dispX[j] -= fx;
      dispY[j] -= fy;
    }
  }
}

function applyEdgeForces(
  nodes: GraphNode[],
  nodeIndex: Map<string, number>,
  edges: GraphEdge[],
  dispX: number[],
  dispY: number[],
): void {
  for (const edge of edges) {
    const i = nodeIndex.get(edge.sourceId);
    const j = nodeIndex.get(edge.targetId);
    if (i === undefined || j === undefined) continue;
    const dx = nodes[j].x - nodes[i].x;
    const dy = nodes[j].y - nodes[i].y;
    const dist = Math.max(Math.sqrt(dx * dx + dy * dy), 1);
    const delta = (dist - SPRING_REST_LENGTH) * SPRING_STRENGTH;
    const fx = (dx / dist) * delta;
    const fy = (dy / dist) * delta;
    dispX[i] += fx;
    dispY[i] += fy;
    dispX[j] -= fx;
    dispY[j] -= fy;
  }
}

function runForceSimulation(
  nodes: GraphNode[],
  edges: GraphEdge[],
  width: number,
  height: number,
): void {
  if (nodes.length <= 1) return;
  const cx = width / 2;
  const cy = height / 2;
  const padding = 28;
  const nodeIndex = new Map<string, number>();
  nodes.forEach((n, idx) => nodeIndex.set(n.id, idx));

  for (let step = 0; step < FORCE_ITERATIONS; step++) {
    const dispX = new Array<number>(nodes.length).fill(0);
    const dispY = new Array<number>(nodes.length).fill(0);

    applyRepulsionForces(nodes, dispX, dispY);
    applyEdgeForces(nodes, nodeIndex, edges, dispX, dispY);

    for (let i = 0; i < nodes.length; i++) {
      if (nodes[i].isFocused) {
        nodes[i].x = cx;
        nodes[i].y = cy;
        continue;
      }
      dispX[i] += (cx - nodes[i].x) * CENTER_GRAVITY;
      dispY[i] += (cy - nodes[i].y) * CENTER_GRAVITY;
      const moveX = Math.max(-24, Math.min(24, dispX[i] * 0.4));
      const moveY = Math.max(-24, Math.min(24, dispY[i] * 0.4));
      nodes[i].x = Math.max(padding, Math.min(width - padding, nodes[i].x + moveX));
      nodes[i].y = Math.max(padding, Math.min(height - padding, nodes[i].y + moveY));
    }
  }
}

/**
 * Compute deterministic 2D node/edge positions for Obsidian-style Local & Global Knowledge Graphs.
 */
export function computeKnowledgeGraph(
  notes: NoteMetadata[],
  linksIndex: LinksIndex,
  options: GraphBuildOptions,
): KnowledgeGraphData {
  const { width, height, focusNoteId, includeOrphans = true, filterTag } = options;
  const normalizedTag = filterTag?.replace(/^#+/, '').toLowerCase();
  const focusNeighbors = focusNoteId ? collectNeighborSet(focusNoteId, linksIndex) : null;

  const candidateNotes = notes.filter((n) => {
    if (n.isTrashed || n.isTemplate) return false;
    if (focusNeighbors && !focusNeighbors.has(n.id)) return false;
    if (normalizedTag) {
      const allTags = [...(n.tags ?? []), ...(n.inlineTags ?? [])].map((t) => t.toLowerCase());
      if (!allTags.includes(normalizedTag)) return false;
    }
    return true;
  });

  const validIds = new Set(candidateNotes.map((n) => n.id));
  const { edges, degreeMap } = buildFilteredEdges(validIds, linksIndex);

  const filteredNotes = includeOrphans
    ? candidateNotes
    : candidateNotes.filter((n) => (degreeMap.get(n.id) ?? 0) > 0 || n.id === focusNoteId);

  const cx = width / 2;
  const cy = height / 2;
  const ringRadius = Math.min(width, height) * 0.34;
  const total = Math.max(filteredNotes.length, 1);

  const nodes: GraphNode[] = filteredNotes.map((note, idx) => {
    const isFocused = Boolean(focusNoteId && note.id === focusNoteId);
    const angle = (2 * Math.PI * idx) / total;
    const degree = degreeMap.get(note.id) ?? 0;
    return {
      id: note.id,
      title: note.title || 'Untitled',
      notebookId: note.notebookId,
      isFavorite: Boolean(note.isFavorite),
      isFocused,
      degree,
      x: isFocused ? cx : cx + Math.cos(angle) * ringRadius,
      y: isFocused ? cy : cy + Math.sin(angle) * ringRadius,
      radius: Math.min(MAX_NODE_RADIUS, BASE_NODE_RADIUS + degree * 1.6 + (isFocused ? 3 : 0)),
    };
  });

  runForceSimulation(nodes, edges, width, height);

  const finalIds = new Set(nodes.map((n) => n.id));
  const finalEdges = edges.filter((e) => finalIds.has(e.sourceId) && finalIds.has(e.targetId));

  return { nodes, edges: finalEdges, width, height };
}
