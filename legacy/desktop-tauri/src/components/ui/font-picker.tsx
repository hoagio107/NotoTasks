import React from 'react';
import { IconCheck, IconChevronDown } from '@tabler/icons-react';
import { Popover, PopoverContent, PopoverTrigger } from './popover';
import { Button } from './button';
import { cn } from '@/lib/utils';

const DEFAULT_FONT_LABEL = 'Default Font';
const FONT_OPTION_CLASS =
  'flex items-center px-2 py-1.5 text-sm rounded-sm cursor-pointer hover:bg-accent hover:text-foreground';

interface FontPickerProps {
  currentFont: string;
  fontFamilies: string[];
  onSelect: (font: string) => void;
  trigger?: React.ReactNode;
}

export function FontPicker({ currentFont, fontFamilies, onSelect, trigger }: FontPickerProps) {
  const [isOpen, setIsOpen] = React.useState(false);

  const handleSelect = (font: string) => {
    onSelect(font);
    setIsOpen(false);
  };

  return (
    <Popover open={isOpen} onOpenChange={setIsOpen}>
      <PopoverTrigger asChild>
        {trigger || (
          <Button variant="outline" className="w-[150px] justify-between px-3">
            <span
              className="truncate"
              style={{ fontFamily: currentFont !== DEFAULT_FONT_LABEL ? currentFont : 'inherit' }}
            >
              {currentFont}
            </span>
            <IconChevronDown strokeWidth={1.5} className="h-4 w-4 opacity-50" />
          </Button>
        )}
      </PopoverTrigger>
      <PopoverContent className="w-56 p-1 max-h-72 overflow-y-auto" align="start">
        <div className="flex flex-col">
          <div
            className={cn(FONT_OPTION_CLASS, currentFont === DEFAULT_FONT_LABEL && 'bg-accent text-foreground')}
            onClick={() => handleSelect(DEFAULT_FONT_LABEL)}
            onKeyDown={(e) => {
              if (e.key === 'Enter' || e.key === ' ') {
                e.preventDefault();
                handleSelect(DEFAULT_FONT_LABEL);
              }
            }}
            tabIndex={0}
            role="button"
          >
            {currentFont === DEFAULT_FONT_LABEL ? (
              <IconCheck strokeWidth={1.5} className="h-4 w-4 mr-2 shrink-0" />
            ) : (
              <span className="w-4 h-4 mr-2 shrink-0" />
            )}
            <span className="truncate flex-1">{DEFAULT_FONT_LABEL}</span>
          </div>

          {fontFamilies.map((font) => (
            <div
              key={font}
              className={cn(FONT_OPTION_CLASS, currentFont === font && 'bg-accent text-foreground')}
              style={{ fontFamily: font }}
              onClick={() => handleSelect(font)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' || e.key === ' ') {
                  e.preventDefault();
                  handleSelect(font);
                }
              }}
              tabIndex={0}
              role="button"
            >
              {currentFont === font ? (
                <IconCheck strokeWidth={1.5} className="h-4 w-4 mr-2 shrink-0" />
              ) : (
                <span className="w-4 h-4 mr-2 shrink-0" />
              )}
              <span className="truncate flex-1" title={font}>
                {font}
              </span>
            </div>
          ))}
        </div>
      </PopoverContent>
    </Popover>
  );
}
