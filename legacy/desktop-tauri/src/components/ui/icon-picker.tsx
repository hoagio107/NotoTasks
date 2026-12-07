import type React from 'react';
import { useEffect, useMemo, useRef, useState } from 'react';
import { ChevronDown } from 'lucide-react';
import { Button } from './button';
import { Input } from './input';
import { Popover, PopoverContent, PopoverTrigger } from './popover';
import { sanitizeSvgMarkup } from './svgSanitizer';
import {
  loadTablerCatalog,
  renderTablerEntryToSvg,
  type TablerIconEntry,
} from './tablerIconLoader';
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from './tooltip';

const PAGE_SIZE = 100;

export interface IconPickerProps {
  onSelect: (svg: string) => void;
  trigger?: React.ReactNode;
  iconType?: 'all' | 'filled' | 'outline';
  customIcons?: string[];
  onAddCustomIcon?: (svg: string) => void;
  onRemoveCustomIcon?: (svg: string) => void;
}

function CustomSvgFooter({
  onAddCustomIcon,
}: {
  onAddCustomIcon?: (svg: string) => void;
}) {
  const [isAddingCustom, setIsAddingCustom] = useState(false);
  const [customSvgCode, setCustomSvgCode] = useState('');

  const sanitizedSvg = useMemo(() => sanitizeSvgMarkup(customSvgCode), [customSvgCode]);
  const isValidSvg = sanitizedSvg.length > 0;

  const handleSaveCustom = () => {
    if (isValidSvg && onAddCustomIcon) {
      onAddCustomIcon(sanitizedSvg);
      setIsAddingCustom(false);
      setCustomSvgCode('');
    }
  };

  if (!isAddingCustom) {
    return (
      <div className="mt-4 pt-4 border-t flex-shrink-0">
        <Button
          variant="default"
          className="w-full h-8 text-sm"
          onClick={() => setIsAddingCustom(true)}
        >
          Add custom icon
        </Button>
      </div>
    );
  }

  return (
    <div className="mt-4 pt-4 border-t flex-shrink-0 flex flex-col gap-2">
      <textarea
        value={customSvgCode}
        onChange={(e) => setCustomSvgCode(e.target.value)}
        placeholder="Paste raw <svg> here..."
        className="w-full h-24 p-2 bg-muted border border-border rounded-md text-xs text-foreground focus:outline-none focus:ring-1 focus:ring-ring/50 resize-none font-mono"
      />
      <div className="flex items-center justify-end gap-2">
        <Button
          variant="ghost"
          size="sm"
          onClick={() => {
            setIsAddingCustom(false);
            setCustomSvgCode('');
          }}
        >
          Cancel
        </Button>
        <Button variant="default" size="sm" disabled={!isValidSvg} onClick={handleSaveCustom}>
          Save
        </Button>
      </div>
    </div>
  );
}

export function IconPicker({
  onSelect,
  trigger,
  iconType = 'all',
  customIcons = [],
  onAddCustomIcon,
  onRemoveCustomIcon,
}: IconPickerProps) {
  const [isOpen, setIsOpen] = useState(false);
  const [search, setSearch] = useState('');
  const [tablerEntries, setTablerEntries] = useState<TablerIconEntry[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [visibleCount, setVisibleCount] = useState(PAGE_SIZE);
  const [isAtBottom, setIsAtBottom] = useState(false);
  const scrollRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!isOpen) return;
    let isMounted = true;
    setIsLoading(true);
    loadTablerCatalog()
      .then((catalog) => {
        if (!isMounted) return;
        let combined: TablerIconEntry[] = [];
        if (iconType === 'all' || iconType === 'filled') {
          combined = combined.concat(catalog.filled);
        }
        if (iconType === 'all' || iconType === 'outline') {
          combined = combined.concat(catalog.outline);
        }
        setTablerEntries(combined);
        setIsLoading(false);
      })
      .catch((err) => {
        console.error('[IconPicker] Failed to load Tabler icons:', err);
        if (isMounted) setIsLoading(false);
      });
    return () => {
      isMounted = false;
    };
  }, [isOpen, iconType]);

  useEffect(() => {
    setVisibleCount(PAGE_SIZE);
    setIsAtBottom(false);
    if (scrollRef.current) {
      scrollRef.current.scrollTop = 0;
    }
  }, [search]);

  const handleSelectSvg = (svg: string) => {
    const safeSvg = sanitizeSvgMarkup(svg);
    if (!safeSvg) return;
    onSelect(safeSvg);
    setIsOpen(false);
  };

  const matchedIcons = useMemo(() => {
    const query = search.trim().toLowerCase();
    if (!query) return tablerEntries;
    return tablerEntries.filter((entry) => entry.searchKey.includes(query));
  }, [tablerEntries, search]);

  const visibleIcons = useMemo(
    () => matchedIcons.slice(0, visibleCount),
    [matchedIcons, visibleCount],
  );

  const sanitizedCustomIcons = useMemo(
    () =>
      customIcons
        .map((raw) => ({ raw, safe: sanitizeSvgMarkup(raw) }))
        .filter((item) => item.safe.length > 0),
    [customIcons],
  );

  const handleScroll = (e: React.UIEvent<HTMLDivElement>) => {
    const target = e.currentTarget;
    const isBottomNow = target.scrollHeight - target.scrollTop <= target.clientHeight + 20;
    if (isBottomNow) {
      setIsAtBottom(true);
      if (visibleCount < matchedIcons.length) {
        setVisibleCount((prev) => prev + PAGE_SIZE);
      }
    } else {
      setIsAtBottom(false);
    }
  };

  const hasMore = visibleCount < matchedIcons.length;
  const shouldShowIndicator = !isAtBottom && hasMore;

  return (
    <Popover open={isOpen} onOpenChange={setIsOpen}>
      <PopoverTrigger asChild>
        {trigger || <Button variant="outline">Pick Icon</Button>}
      </PopoverTrigger>
      <PopoverContent className="w-[320px] max-h-[400px] flex flex-col p-4" align="start">
        <Input
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Search icons..."
          className="mb-4 flex-shrink-0"
        />

        <div className="relative flex-1 min-h-0 flex flex-col">
          <div
            ref={scrollRef}
            onScroll={handleScroll}
            className="flex-1 min-h-0 overflow-y-auto [&::-webkit-scrollbar]:hidden [-ms-overflow-style:none] [scrollbar-width:none] pb-8"
          >
            <TooltipProvider>
              {isLoading && tablerEntries.length === 0 && (
                <div className="text-sm text-muted-foreground p-4 text-center">
                  Loading icons...
                </div>
              )}

              {visibleIcons.length > 0 && (
                <div className="mb-4">
                  <span className="text-xs text-muted-foreground mb-2 block select-none">
                    Icons ({matchedIcons.length})
                  </span>
                  <div className="flex flex-wrap gap-1">
                    {visibleIcons.map((entry) => {
                      const IconComp = entry.Component;
                      return (
                        <Tooltip key={entry.exportKey}>
                          <TooltipTrigger asChild>
                            <Button
                              variant="ghost"
                              className="h-8 w-8 p-0"
                              onClick={() => handleSelectSvg(renderTablerEntryToSvg(entry))}
                            >
                              <IconComp size={18} stroke={entry.isFilled ? undefined : 1.75} />
                            </Button>
                          </TooltipTrigger>
                          <TooltipContent>{entry.name}</TooltipContent>
                        </Tooltip>
                      );
                    })}
                  </div>
                </div>
              )}

              {sanitizedCustomIcons.length > 0 && (
                <div className="mb-4">
                  <span className="text-xs text-muted-foreground mb-2 block select-none">
                    Custom
                  </span>
                  <div className="flex flex-wrap gap-1">
                    {sanitizedCustomIcons.map(({ raw, safe }) => (
                      <Tooltip key={raw}>
                        <TooltipTrigger asChild>
                          <Button
                            variant="ghost"
                            className="h-8 w-8 p-0"
                            onClick={() => handleSelectSvg(safe)}
                            onContextMenu={(e) => {
                              e.preventDefault();
                              onRemoveCustomIcon?.(raw);
                            }}
                            dangerouslySetInnerHTML={{ __html: safe }}
                          />
                        </TooltipTrigger>
                        <TooltipContent>Right-click to remove</TooltipContent>
                      </Tooltip>
                    ))}
                  </div>
                </div>
              )}
            </TooltipProvider>
          </div>

          {shouldShowIndicator && (
            <div className="absolute bottom-0 left-0 right-0 h-12 bg-gradient-to-t from-popover to-transparent flex items-end justify-center pointer-events-none pb-1">
              <ChevronDown className="w-4 h-4 text-muted-foreground animate-bounce opacity-70" />
            </div>
          )}
        </div>

        <CustomSvgFooter onAddCustomIcon={onAddCustomIcon} />
      </PopoverContent>
    </Popover>
  );
}
