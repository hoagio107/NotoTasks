import type { NoteMetadata } from '../types';

export interface NoteSearchHit {
  note: NoteMetadata;
  score: number;
  snippet: string;
}

/**
 * Strip Vietnamese/Latin diacritics and lowercase for resilient mobile search.
 */
export function normalizeSearchText(input: string): string {
  return input
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/đ/g, 'd')
    .replace(/Đ/g, 'd')
    .toLowerCase()
    .trim();
}

function buildSnippet(plainText: string, queryNorm: string): string {
  if (!plainText) return '';
  const textNorm = normalizeSearchText(plainText);
  const idx = textNorm.indexOf(queryNorm);
  if (idx < 0) return plainText.slice(0, 110);
  const start = Math.max(0, idx - 32);
  const end = Math.min(plainText.length, idx + queryNorm.length + 72);
  const prefix = start > 0 ? '…' : '';
  const suffix = end < plainText.length ? '…' : '';
  return `${prefix}${plainText.slice(start, end).trim()}${suffix}`;
}

function scoreSingleNote(
  note: NoteMetadata,
  plainText: string,
  tokens: string[],
  fullNorm: string,
): number {
  const titleNorm = normalizeSearchText(note.title || '');
  const tagsNorm = normalizeSearchText([...(note.tags ?? []), ...(note.inlineTags ?? [])].join(' '));
  const bodyNorm = normalizeSearchText(plainText);

  let score = 0;
  if (titleNorm === fullNorm) score += 120;
  else if (titleNorm.startsWith(fullNorm)) score += 75;
  else if (titleNorm.includes(fullNorm)) score += 50;

  for (const token of tokens) {
    let isMatched = false;
    if (titleNorm.includes(token)) {
      score += 30;
      isMatched = true;
    }
    if (tagsNorm.includes(token)) {
      score += 20;
      isMatched = true;
    }
    if (bodyNorm.includes(token)) {
      score += 10;
      isMatched = true;
    }
    if (!isMatched) return 0;
  }

  return score;
}

export function searchVaultNotes(
  notes: NoteMetadata[],
  plainTextById: Record<string, string>,
  rawQuery: string,
  limit = 40,
): NoteSearchHit[] {
  const liveNotes = notes.filter((n) => !n.isTrashed && !n.isTemplate);
  const queryNorm = normalizeSearchText(rawQuery);
  if (!queryNorm) {
    return liveNotes
      .slice()
      .sort((a, b) => b.updatedAt - a.updatedAt)
      .slice(0, limit)
      .map((note) => ({
        note,
        score: 1,
        snippet: (plainTextById[note.id] ?? '').slice(0, 110),
      }));
  }

  const tokens = queryNorm.split(/\s+/).filter(Boolean);
  const hits: NoteSearchHit[] = [];

  for (const note of liveNotes) {
    const plainText = plainTextById[note.id] ?? '';
    const score = scoreSingleNote(note, plainText, tokens, queryNorm);
    if (score > 0) {
      hits.push({
        note,
        score,
        snippet: buildSnippet(plainText, queryNorm),
      });
    }
  }

  hits.sort((a, b) => b.score - a.score || b.note.updatedAt - a.note.updatedAt);
  return hits.slice(0, limit);
}
