import React from 'react';
import { cn } from '@/lib/utils';

interface PreviewInlineItem {
  type?: string;
  text?: string;
  styles?: {
    bold?: boolean;
    italic?: boolean;
    underline?: boolean;
    strike?: boolean;
    code?: boolean;
  };
  props?: {
    title?: string;
    tag?: string;
  };
  content?: PreviewInlineItem[];
}

interface PreviewBlockItem {
  id?: string;
  type?: string;
  props?: {
    level?: number;
    checked?: boolean;
  };
  content?: PreviewInlineItem[] | { rows?: Array<{ cells?: unknown[] }> };
  children?: PreviewBlockItem[];
}

const HEADING_SIZE_CLASSES: Record<number, string> = {
  1: 'text-xs font-bold',
  2: 'text-[11px] font-semibold',
};

const QUOTE_BLOCK_TYPES = new Set(['quote', 'callout', 'alert']);
const LIST_ITEM_ROW_CLASS = 'flex items-start gap-1.5 text-[11px] text-muted-foreground leading-snug';

function getInlineStyleClasses(styles?: PreviewInlineItem['styles']): string {
  if (!styles) return '';
  return cn(
    styles.bold && 'font-semibold text-foreground',
    styles.italic && 'italic',
    styles.underline && 'underline',
    styles.strike && 'line-through opacity-70',
  );
}

function renderSpecialInlineNode(item: PreviewInlineItem, idx: number): React.ReactNode | undefined {
  if (item.type === 'mention') {
    return (
      <span key={idx} className="px-1 rounded bg-primary/10 text-primary font-medium">
        @{item.props?.title || 'Untitled'}
      </span>
    );
  }
  if (item.type === 'hashtag') {
    return (
      <span key={idx} className="px-1 rounded bg-secondary text-secondary-foreground font-medium">
        #{item.props?.tag || ''}
      </span>
    );
  }
  if (item.type === 'link' && Array.isArray(item.content)) {
    return (
      <span key={idx} className="text-primary underline">
        {renderInlineNodes(item.content)}
      </span>
    );
  }
  return undefined;
}

function renderSingleInlineNode(item: PreviewInlineItem, idx: number): React.ReactNode {
  if (!item || typeof item !== 'object') return null;
  const special = renderSpecialInlineNode(item, idx);
  if (special !== undefined) return special;

  if (!item.text) return null;
  if (item.styles?.code) {
    return (
      <code key={idx} className="px-1 py-0.5 rounded bg-muted font-mono text-[10px]">
        {item.text}
      </code>
    );
  }
  return (
    <span key={idx} className={getInlineStyleClasses(item.styles)}>
      {item.text}
    </span>
  );
}

function renderInlineNodes(items: unknown): React.ReactNode {
  if (!Array.isArray(items) || items.length === 0) return null;
  return (items as PreviewInlineItem[]).map(renderSingleInlineNode);
}

function renderListItemBlock(
  block: PreviewBlockItem,
  key: string,
  inline: React.ReactNode,
  numberedIdx: number,
): React.ReactNode | undefined {
  if (block.type === 'bulletListItem') {
    return (
      <div key={key} className={LIST_ITEM_ROW_CLASS}>
        <span className="text-foreground/70 select-none">•</span>
        <span className="line-clamp-2 flex-1">{inline}</span>
      </div>
    );
  }
  if (block.type === 'numberedListItem') {
    return (
      <div key={key} className={LIST_ITEM_ROW_CLASS}>
        <span className="text-foreground/70 tabular-nums select-none">{numberedIdx}.</span>
        <span className="line-clamp-2 flex-1">{inline}</span>
      </div>
    );
  }
  if (block.type === 'checkListItem') {
    const isChecked = Boolean(block.props?.checked);
    return (
      <div key={key} className={LIST_ITEM_ROW_CLASS}>
        <span
          className={cn(
            'mt-0.5 inline-flex h-3 w-3 shrink-0 items-center justify-center rounded-[3px] border text-[8px]',
            isChecked ? 'bg-primary border-primary text-primary-foreground' : 'border-border',
          )}
        >
          {isChecked ? '✓' : ''}
        </span>
        <span className={cn('line-clamp-2 flex-1', isChecked && 'line-through opacity-60')}>
          {inline}
        </span>
      </div>
    );
  }
  return undefined;
}

function renderBlockRow(block: PreviewBlockItem, index: number, numberedIdx: number): React.ReactNode {
  const key = block.id || `b-${index}`;
  const inline = renderInlineNodes(block.content);

  if (block.type === 'heading') {
    const sizeCls = HEADING_SIZE_CLASSES[block.props?.level ?? 1] ?? 'text-[11px] font-medium';
    return (
      <div key={key} className={cn('text-foreground truncate mt-1 first:mt-0', sizeCls)}>
        {inline}
      </div>
    );
  }

  const listNode = renderListItemBlock(block, key, inline, numberedIdx);
  if (listNode !== undefined) return listNode;

  if (block.type === 'codeBlock') {
    return (
      <pre
        key={key}
        className="rounded bg-muted/70 px-2 py-1 font-mono text-[10px] text-foreground/85 overflow-hidden line-clamp-3"
      >
        {inline}
      </pre>
    );
  }
  if (QUOTE_BLOCK_TYPES.has(block.type ?? '')) {
    return (
      <div
        key={key}
        className="border-l-2 border-primary/50 bg-muted/30 pl-2 py-0.5 text-[11px] italic text-muted-foreground line-clamp-2 rounded-r"
      >
        {inline}
      </div>
    );
  }
  if (!inline) return null;
  return (
    <p key={key} className="text-[11px] text-muted-foreground leading-relaxed line-clamp-2">
      {inline}
    </p>
  );
}

export function StaticNotePreview({ blocks, className }: { blocks: unknown[]; className?: string }) {
  let numberedCounter = 0;
  return (
    <div className={cn('flex flex-col gap-1.5 p-2.5 overflow-hidden select-none', className)}>
      {(blocks as PreviewBlockItem[]).slice(0, 8).map((block, index) => {
        if (!block || typeof block !== 'object') return null;
        numberedCounter = block.type === 'numberedListItem' ? numberedCounter + 1 : 0;
        return renderBlockRow(block, index, numberedCounter);
      })}
    </div>
  );
}
