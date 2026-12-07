import React from 'react';
import { ColorPicker } from '@/components/ui/color-picker';

interface ColorPickerPopoverProps {
  value?: string;
  onChange?: (color: string) => void;
  defaultColor?: string;
  title?: string;
  trigger?: React.ReactNode;
}

export function ColorPickerPopover(props: ColorPickerPopoverProps) {
  return <ColorPicker {...props} />;
}
