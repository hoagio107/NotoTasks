import React from 'react';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

interface FontWeight {
  label: string;
  value: number;
}

interface FontWeightPopoverProps {
  currentWeight: number;
  fontWeights: FontWeight[];
  onSelect: (weight: number) => void;
  trigger?: React.ReactNode;
}

export function FontWeightPopover({ currentWeight, fontWeights, onSelect, trigger }: FontWeightPopoverProps) {
  return (
    <Select 
      value={currentWeight.toString()} 
      onValueChange={(val) => onSelect(parseInt(val, 10))}
    >
      {trigger ? (
        trigger
      ) : (
        <SelectTrigger className="w-32 justify-between px-3 h-8">
          <SelectValue placeholder="Weight" />
        </SelectTrigger>
      )}
      <SelectContent className="w-48 max-h-72" align="start">
        {fontWeights.map((weight) => (
          <SelectItem key={weight.value} value={weight.value.toString()}>
            {weight.label}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}
