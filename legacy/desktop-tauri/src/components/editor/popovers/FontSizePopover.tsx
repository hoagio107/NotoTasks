import React from 'react';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

interface FontSizePopoverProps {
  currentSize: number | string;
  fontSizes: (number | string)[];
  onSelect: (size: number | string) => void;
  trigger?: React.ReactNode;
}

export function FontSizePopover({ currentSize, fontSizes, onSelect, trigger }: FontSizePopoverProps) {
  return (
    <Select 
      value={currentSize.toString()} 
      onValueChange={(val) => {
        const num = parseFloat(val);
        onSelect(isNaN(num) ? val : num);
      }}
    >
      {trigger ? (
        // If a custom trigger is provided, we still need to wrap it appropriately, 
        // but typically Shadcn Select trigger expects specific props.
        // Assuming trigger is compatible or we just wrap it.
        trigger
      ) : (
        <SelectTrigger className="w-20 justify-between px-3 h-8">
          <SelectValue placeholder="Size" />
        </SelectTrigger>
      )}
      <SelectContent className="w-24 max-h-72" align="start">
        {fontSizes.map((size) => (
          <SelectItem key={size.toString()} value={size.toString()}>
            {size}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
