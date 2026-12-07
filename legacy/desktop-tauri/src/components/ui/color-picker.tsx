import { IconChevronRight, IconPalette } from '@tabler/icons-react';




import React, { useState, useMemo } from 'react';
import { Popover, PopoverContent, PopoverTrigger } from './popover';
import { Button } from './button';

import { HexColorPicker } from 'react-colorful';
import { cn } from '@/lib/utils';


interface ColorPickerProps {
  value?: string;
  onChange?: (color: string) => void;
  defaultColor?: string;
  title?: string;
  trigger?: React.ReactNode;
}

const baseThemeColors = [
  '#ffffff', '#000000', '#e7e6e6', '#44546a', '#4472c4', 
  '#ed7d31', '#a5a5a5', '#ffc000', '#5b9bd5', '#70ad47'
];

const standardColors = [
  '#C00000', '#FF0000', '#FFC000', '#FFFF00', '#92D050', 
  '#00B050', '#00B0F0', '#0070C0', '#002060', '#7030A0'
];

const hexToRgb = (hex: string) => {
  if (!hex) return { r: 0, g: 0, b: 0 };
  let h = hex.replace('#', '');
  if (h.length === 3) h = h.split('').map(c => c + c).join('');
  const r = parseInt(h.substring(0, 2), 16) || 0;
  const g = parseInt(h.substring(2, 4), 16) || 0;
  const b = parseInt(h.substring(4, 6), 16) || 0;
  return { r, g, b };
};

const rgbToHex = (r: number, g: number, b: number) => {
  const toHex = (n: number) => Math.round(n).toString(16).padStart(2, '0');
  return `#${toHex(r)}${toHex(g)}${toHex(b)}`.toUpperCase();
};

export const shadeColor = (color: string, percent: number) => {
  const { r, g, b } = hexToRgb(color);
  const t = percent < 0 ? 0 : 255;
  const p = percent < 0 ? percent * -1 : percent;
  const R = Math.round((t - r) * p) + r;
  const G = Math.round((t - g) * p) + g;
  const B = Math.round((t - b) * p) + b;
  return rgbToHex(R, G, B);
};

export const isLightColor = (color: string) => {
  if (!color || color === 'transparent') return true;
  const { r, g, b } = hexToRgb(color);
  const brightness = Math.sqrt(0.299 * (r * r) + 0.587 * (g * g) + 0.114 * (b * b));
  return brightness > 220;
};

export function ColorPicker({ 
  value = '#000000', 
  onChange, 
  defaultColor = '#000000', 
  title = 'Default Color',
  trigger
}: ColorPickerProps) {
  const [isOpen, setIsOpen] = useState(false);
  const [isAdvanced, setIsAdvanced] = useState(false);
  const [internalValue, setInternalValue] = useState(value);

  const paletteColumns = useMemo(() => {
    return baseThemeColors.map(base => {
      if (base === '#ffffff') {
        return [base, shadeColor(base, -0.05), shadeColor(base, -0.15), shadeColor(base, -0.25), shadeColor(base, -0.35), shadeColor(base, -0.5), shadeColor(base, -0.75)];
      }
      if (base === '#000000') {
        return [base, shadeColor(base, 0.8), shadeColor(base, 0.6), shadeColor(base, 0.4), shadeColor(base, 0.25), shadeColor(base, 0.15), shadeColor(base, 0.05)];
      }
      return [base, shadeColor(base, 0.8), shadeColor(base, 0.6), shadeColor(base, 0.4), shadeColor(base, -0.25), shadeColor(base, -0.5), shadeColor(base, -0.75)];
    });
  }, []);

  const handleSelect = (color: string) => {
    setInternalValue(color);
    onChange?.(color);
    setIsOpen(false);
    setIsAdvanced(false);
  };

  const currentColor = value || internalValue;

  return (
    <Popover open={isOpen} onOpenChange={(open) => {
      setIsOpen(open);
      if (!open) setIsAdvanced(false);
    }}>
      <PopoverTrigger asChild>
        {trigger || (
          <Button variant="outline" className="w-[200px] justify-start gap-2">
            <div 
              className="w-4 h-4 rounded-sm border shadow-sm" 
              style={{ backgroundColor: currentColor }} 
            />
            {currentColor}
          </Button>
        )}
      </PopoverTrigger>
      
      <PopoverContent className="w-auto p-3" align="start" sideOffset={8}>
        {!isAdvanced ? (
          <div className="flex flex-col">
            <Button 
              variant="secondary" 
              className="w-full justify-center mb-3" 
              onClick={() => handleSelect(defaultColor)}
            >
              {title}
            </Button>
            
            <div className="flex justify-between gap-1 mb-3">
              {paletteColumns.map((col) => (
                <div key={col[0]} className="flex flex-col gap-1">
                  {col.map((color) => (
                    <div
                      key={color}
                      className={cn(
                        "w-6 h-6 cursor-pointer border rounded-sm transition-transform hover:scale-110",
                        currentColor.toLowerCase() === color.toLowerCase() 
                          ? "border-ring ring-1 ring-primary" 
                          : isLightColor(color) 
                            ? "border-border" 
                            : "border-transparent"
                      )}
                      style={{ backgroundColor: color }}
                      onClick={() => handleSelect(color)}
                      onKeyDown={(e) => {
                        if (e.key === 'Enter' || e.key === ' ') {
                          e.preventDefault()
                          handleSelect(color)
                        }
                      }}
                      tabIndex={0}
                      role="button"
                    />
                  ))}
                </div>
              ))}
            </div>

            <div className="text-xs text-muted-foreground mb-1 font-medium">Standard Colors</div>
            <div className="flex justify-between gap-1 mb-3">
              {standardColors.map((color) => (
                <div
                  key={color}
                  className={cn(
                    "w-6 h-6 cursor-pointer border rounded-sm transition-transform hover:scale-110",
                    currentColor.toLowerCase() === color.toLowerCase() 
                      ? "border-ring ring-1 ring-primary" 
                      : isLightColor(color) 
                        ? "border-border" 
                        : "border-transparent"
                  )}
                  style={{ backgroundColor: color }}
                  onClick={() => handleSelect(color)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' || e.key === ' ') {
                      e.preventDefault()
                      handleSelect(color)
                    }
                  }}
                  tabIndex={0}
                  role="button"
                />
              ))}
            </div>

            <Button 
              variant="ghost" 
              className="w-full justify-start text-sm h-8 mt-1" 
              onClick={() => setIsAdvanced(true)}
            >
              <IconPalette strokeWidth={1.5} className="w-4 h-4 mr-2" />
              More Colors
              <IconChevronRight strokeWidth={1.5} className="w-4 h-4 ml-auto" />
            </Button>
          </div>
        ) : (
          <div className="flex flex-col w-[200px]">
            <div className="flex items-center justify-between mb-3">
              <span className="text-sm font-medium">Advanced Color</span>
              <Button variant="ghost" size="icon" className="h-6 w-6" onClick={() => setIsAdvanced(false)}>
                <IconChevronRight strokeWidth={1.5} className="w-4 h-4 rotate-180" />
              </Button>
            </div>
            
            <div className="mb-3">
              <HexColorPicker color={currentColor} onChange={(c) => {
                setInternalValue(c);
                onChange?.(c);
              }} />
            </div>

            <div className="flex items-center gap-2">
              <span className="text-xs text-muted-foreground uppercase font-medium">Hex</span>
              <input 
                type="text" 
                value={currentColor} 
                onChange={(e) => {
                  const val = e.target.value;
                  setInternalValue(val);
                  onChange?.(val);
                }}
                className="flex-1 h-8 px-2 text-sm border rounded-md bg-transparent"
              />
            </div>
          </div>
        )}
      </PopoverContent>
    </Popover>
  );
}
