import type { TextSpan } from './voiceTaskDateParser';

export interface KnownProjectRef {
  id: string;
  name: string;
}

export interface ParsedVoiceProject {
  projectId?: string;
  projectName?: string;
  isNewProject: boolean;
  spans: TextSpan[];
}

const PROJECT_TRIGGER_REGEX =
  /(?<=^|[\s,.;:!?])(?:(?:(?:và|rồi)\s+)?(?:(?:cho|đưa|lưu|thêm|xếp|gắn|bỏ)\s+)?(?:vào|trong|thuộc|ở)\s+dự\s+án|(?:(?:and|then)\s+)?(?:(?:add|move|put|save)\s+)?(?:into|to|in)\s+project)\s+/gi;

const CLAUSE_STOP_REGEX = /[,.;:!?#]/;
const TRAILING_CONNECTOR_REGEX = /(?:\s+(?:và|với|rồi|kèm|nhé|nha|đi|and|with))+$/i;

function normalizeKey(value: string): string {
  return value.trim().replace(/\s+/g, ' ').toLowerCase();
}

function isWordBoundaryAt(text: string, index: number): boolean {
  if (index >= text.length) return true;
  return /[\s,.;:!?#)\]]/.test(text.charAt(index));
}

function findMatchingKnownProjectPrefix(
  rawText: string,
  valueStart: number,
  maxEnd: number,
  knownProjects: ReadonlyArray<KnownProjectRef>,
): { project: KnownProjectRef; endIndex: number } | null {
  if (knownProjects.length === 0) return null;
  const slice = rawText.slice(valueStart, maxEnd);
  const sliceLower = slice.toLowerCase();
  const sorted = [...knownProjects]
    .filter((p) => p.name.trim().length > 0)
    .sort((a, b) => b.name.trim().length - a.name.trim().length);

  for (const proj of sorted) {
    const cleanName = proj.name.trim();
    const targetLower = cleanName.toLowerCase();
    if (!sliceLower.startsWith(targetLower)) continue;
    const endIndex = valueStart + cleanName.length;
    if (isWordBoundaryAt(rawText, endIndex)) {
      return { project: proj, endIndex };
    }
  }
  return null;
}

function findCaptureEnd(
  rawText: string,
  valueStart: number,
  boundarySpans: ReadonlyArray<TextSpan>,
): number {
  let limit = rawText.length;
  for (const span of boundarySpans) {
    if (span.start >= valueStart && span.start < limit) {
      limit = span.start;
    }
  }
  const rest = rawText.slice(valueStart, limit);
  const stopMatch = CLAUSE_STOP_REGEX.exec(rest);
  if (stopMatch && stopMatch.index !== undefined) {
    limit = Math.min(limit, valueStart + stopMatch.index);
  }
  return limit;
}

function cleanCapturedProjectName(rawCapture: string): string {
  const cleaned = rawCapture
    .replace(/\s+/g, ' ')
    .replace(/^[\s,.:;-]+|[\s,.:;-]+$/g, '')
    .replace(TRAILING_CONNECTOR_REGEX, '')
    .replace(/^[\s,.:;-]+|[\s,.:;-]+$/g, '')
    .trim();
  if (!cleaned) return '';
  return cleaned.charAt(0).toUpperCase() + cleaned.slice(1);
}

export function extractProjectFromText(
  rawText: string,
  boundarySpans: ReadonlyArray<TextSpan>,
  knownProjects: ReadonlyArray<KnownProjectRef> = [],
): ParsedVoiceProject {
  const regex = new RegExp(PROJECT_TRIGGER_REGEX.source, PROJECT_TRIGGER_REGEX.flags);
  const match = regex.exec(rawText);
  if (!match || match.index === undefined) {
    return { isNewProject: false, spans: [] };
  }

  const triggerStart = match.index;
  const valueStart = match.index + match[0].length;
  const captureLimit = findCaptureEnd(rawText, valueStart, boundarySpans);
  if (captureLimit <= valueStart) {
    return { isNewProject: false, spans: [] };
  }

  const knownPrefix = findMatchingKnownProjectPrefix(
    rawText,
    valueStart,
    captureLimit,
    knownProjects,
  );
  if (knownPrefix) {
    return {
      projectId: knownPrefix.project.id,
      projectName: knownPrefix.project.name,
      isNewProject: false,
      spans: [{ start: triggerStart, end: knownPrefix.endIndex }],
    };
  }

  const rawSegment = rawText.slice(valueStart, captureLimit);
  const cleanedName = cleanCapturedProjectName(rawSegment);
  if (!cleanedName) {
    return { isNewProject: false, spans: [] };
  }

  const exactMatch = knownProjects.find((p) => normalizeKey(p.name) === normalizeKey(cleanedName));
  if (exactMatch) {
    return {
      projectId: exactMatch.id,
      projectName: exactMatch.name,
      isNewProject: false,
      spans: [{ start: triggerStart, end: captureLimit }],
    };
  }

  return {
    projectName: cleanedName,
    isNewProject: true,
    spans: [{ start: triggerStart, end: captureLimit }],
  };
}
