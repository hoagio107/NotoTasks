import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import {
  IconAlarm,
  IconAward,
  IconBell,
  IconBook,
  IconBookmark,
  IconBriefcase,
  IconBulb,
  IconCalendar,
  IconCamera,
  IconCar,
  IconChartBar,
  IconChecklist,
  IconClock,
  IconCloud,
  IconCode,
  IconCoffee,
  IconCompass,
  IconCpu,
  IconCreditCard,
  IconDatabase,
  IconDeviceLaptop,
  IconFileText,
  IconFlag,
  IconFlame,
  IconFolder,
  IconFolderFilled,
  IconGift,
  IconGlobe,
  IconHeart,
  IconHeartFilled,
  IconHome,
  IconInbox,
  IconListCheck,
  IconMail,
  IconMapPin,
  IconMusic,
  IconNotes,
  IconPalette,
  IconPlane,
  IconRocket,
  IconSchool,
  IconSettings,
  IconShield,
  IconShoppingCart,
  IconStar,
  IconStarFilled,
  IconTag,
  IconTarget,
  IconTools,
  IconTrophy,
  IconUsers,
  IconWallet,
} from '@tabler/icons-react';
import { sanitizeSvgMarkup } from '@/components/ui/svgSanitizer';
import type { TablerIconComponent, TablerIconEntry } from '@/components/ui/tablerIconLoader';

const CURATED_ICONS: Record<string, TablerIconComponent> = {
  IconFolder,
  IconFolderFilled,
  IconBriefcase,
  IconHome,
  IconInbox,
  IconChecklist,
  IconListCheck,
  IconCalendar,
  IconClock,
  IconAlarm,
  IconBell,
  IconStar,
  IconStarFilled,
  IconHeart,
  IconHeartFilled,
  IconFlag,
  IconFlame,
  IconTarget,
  IconRocket,
  IconBulb,
  IconBook,
  IconBookmark,
  IconNotes,
  IconFileText,
  IconSchool,
  IconCode,
  IconCpu,
  IconDatabase,
  IconDeviceLaptop,
  IconChartBar,
  IconShoppingCart,
  IconWallet,
  IconCreditCard,
  IconUsers,
  IconMail,
  IconGlobe,
  IconCompass,
  IconMapPin,
  IconPlane,
  IconCar,
  IconCoffee,
  IconMusic,
  IconCamera,
  IconPalette,
  IconGift,
  IconAward,
  IconTrophy,
  IconShield,
  IconCloud,
  IconTag,
  IconTools,
  IconSettings,
};

interface LoadedTablerCatalog {
  filled: TablerIconEntry[];
  outline: TablerIconEntry[];
  byLookupKey: Map<string, TablerIconEntry>;
}

let cachedCatalog: LoadedTablerCatalog | null = null;

function toKebabName(name: string): string {
  return name.replace(/([a-z0-9])([A-Z])/g, '$1-$2').toLowerCase();
}

function buildCatalog(): LoadedTablerCatalog {
  const filled: TablerIconEntry[] = [];
  const outline: TablerIconEntry[] = [];
  const byLookupKey = new Map<string, TablerIconEntry>();

  for (const [exportKey, Component] of Object.entries(CURATED_ICONS)) {
    const isFilled = exportKey.endsWith('Filled');
    const rawName = exportKey.slice(4);
    const name = isFilled ? rawName.slice(0, -6) : rawName;
    const kebab = toKebabName(name);
    const entry: TablerIconEntry = {
      exportKey,
      name,
      searchKey: `${exportKey.toLowerCase()} ${name.toLowerCase()} ${kebab} ${kebab.replace(/-/g, ' ')}`,
      isFilled,
      Component,
    };
    if (isFilled) filled.push(entry);
    else outline.push(entry);
    byLookupKey.set(exportKey.toLowerCase(), entry);
    byLookupKey.set(name.toLowerCase(), entry);
    byLookupKey.set(kebab, entry);
  }

  return { filled, outline, byLookupKey };
}

export function loadTablerCatalog(): Promise<LoadedTablerCatalog> {
  if (!cachedCatalog) {
    cachedCatalog = buildCatalog();
  }
  return Promise.resolve(cachedCatalog);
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
