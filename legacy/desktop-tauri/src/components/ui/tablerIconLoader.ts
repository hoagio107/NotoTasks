import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { sanitizeSvgMarkup } from './svgSanitizer';

export type TablerIconComponent = React.ComponentType<{
  size?: number | string;
  stroke?: number | string;
  className?: string;
  color?: string;
}>;

export interface TablerIconEntry {
  exportKey: string;
  name: string;
  searchKey: string;
  isFilled: boolean;
  Component: TablerIconComponent;
}

interface LoadedTablerCatalog {
  filled: TablerIconEntry[];
  outline: TablerIconEntry[];
  byLookupKey: Map<string, TablerIconEntry>;
}

let catalogPromise: Promise<LoadedTablerCatalog> | null = null;

function isValidReactComponent(candidate: unknown): candidate is TablerIconComponent {
  return (
    typeof candidate === 'function' ||
    (typeof candidate === 'object' && candidate !== null && '$$typeof' in candidate)
  );
}

function toDisplayName(exportKey: string, isFilled: boolean): string {
  const withoutPrefix = exportKey.slice(4);
  return isFilled && withoutPrefix.endsWith('Filled')
    ? withoutPrefix.slice(0, -6)
    : withoutPrefix;
}

function toKebabName(displayName: string): string {
  return displayName.replace(/([a-z0-9])([A-Z])/g, '$1-$2').toLowerCase();
}

function toKebabSearchKey(exportKey: string, displayName: string): string {
  const kebab = toKebabName(displayName);
  const spaced = kebab.replace(/-/g, ' ');
  return `${exportKey.toLowerCase()} ${displayName.toLowerCase()} ${kebab} ${spaced}`;
}

function createIconEntry(exportKey: string, exportedVal: unknown): TablerIconEntry | null {
  if (!exportKey.startsWith('Icon') || exportKey.length <= 4) return null;
  if (exportKey === 'IconBase' || exportKey === 'IconContext') return null;
  if (!isValidReactComponent(exportedVal)) return null;

  const isFilled = exportKey.endsWith('Filled');
  const name = toDisplayName(exportKey, isFilled);
  if (!name) return null;

  return {
    exportKey,
    name,
    searchKey: toKebabSearchKey(exportKey, name),
    isFilled,
    Component: exportedVal,
  };
}

function registerIconLookupKeys(byLookupKey: Map<string, TablerIconEntry>, entry: TablerIconEntry): void {
  byLookupKey.set(entry.exportKey.toLowerCase(), entry);
  const kebab = toKebabName(entry.name);
  const lowerName = entry.name.toLowerCase();
  if (!entry.isFilled || !byLookupKey.has(lowerName)) {
    byLookupKey.set(lowerName, entry);
    byLookupKey.set(kebab, entry);
  }
  if (entry.isFilled) {
    byLookupKey.set(`${kebab}-filled`, entry);
  }
}

export function loadTablerCatalog(): Promise<LoadedTablerCatalog> {
  if (!catalogPromise) {
    catalogPromise = import('@tabler/icons-react').then((mod) => {
      const filled: TablerIconEntry[] = [];
      const outline: TablerIconEntry[] = [];
      const byLookupKey = new Map<string, TablerIconEntry>();

      for (const [exportKey, exportedVal] of Object.entries(mod)) {
        const entry = createIconEntry(exportKey, exportedVal);
        if (!entry) continue;

        if (entry.isFilled) {
          filled.push(entry);
        } else {
          outline.push(entry);
        }
        registerIconLookupKeys(byLookupKey, entry);
      }

      return { filled, outline, byLookupKey };
    });
  }
  return catalogPromise;
}

export async function resolveTablerIconEntry(rawName: string): Promise<TablerIconEntry | null> {
  const normalized = rawName.trim().toLowerCase();
  if (!normalized) return null;
  const catalog = await loadTablerCatalog();
  return (
    catalog.byLookupKey.get(normalized) ??
    catalog.byLookupKey.get(`icon${normalized.replace(/[^a-z0-9]/g, '')}`) ??
    null
  );
}

export function renderTablerEntryToSvg(entry: TablerIconEntry): string {
  const element = React.createElement(
    entry.Component,
    entry.isFilled ? { size: 24 } : { size: 24, stroke: 2 },
  );
  const rawMarkup = renderToStaticMarkup(element);
  return sanitizeSvgMarkup(rawMarkup) || rawMarkup;
}
