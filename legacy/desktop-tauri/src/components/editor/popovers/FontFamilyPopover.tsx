import React from 'react';
import { FontPicker } from '@/components/ui/font-picker';

interface FontFamilyPopoverProps {
  currentFont: string;
  fontFamilies: string[];
  onSelect: (font: string) => void;
  trigger?: React.ReactNode;
}

export function FontFamilyPopover(props: FontFamilyPopoverProps) {
  return <FontPicker {...props} />;
}
