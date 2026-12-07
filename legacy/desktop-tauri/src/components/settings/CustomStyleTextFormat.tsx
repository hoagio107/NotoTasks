import React from 'react';
import {
  IconBold,
  IconItalic,
  IconStrikethrough,
  IconUnderline,
} from '@tabler/icons-react';
import { useCustomStyleModalStore } from '@/stores/useCustomStyleModalStore';
import { AppTooltip } from '../ui/AppTooltip';
import { Button } from '../ui/button';
import { Flex } from '../ui/Flex';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '../ui/select';

const FONT_FAMILIES = [
  { label: 'Default Font', value: '' },
  { label: 'Arial', value: 'Arial' },
  { label: 'Courier New', value: 'Courier New' },
  { label: 'Georgia', value: 'Georgia' },
  { label: 'Times New Roman', value: 'Times New Roman' },
];

const FONT_SIZES = [10, 11, 12, 13, 14, 15, 16, 18, 20, 24, 28, 32, 36, 48, 64];

const FONT_WEIGHTS = [
  { label: 'Thin', value: 100 },
  { label: 'Extra Light', value: 200 },
  { label: 'Light', value: 300 },
  { label: 'Regular', value: 400 },
  { label: 'Medium', value: 500 },
  { label: 'Semi Bold', value: 600 },
  { label: 'Bold', value: 700 },
  { label: 'Extra Bold', value: 800 },
  { label: 'Black', value: 900 },
];

export function CustomStyleTextFormat() {
  const form = useCustomStyleModalStore((s) => s.form);
  const updateForm = useCustomStyleModalStore((s) => s.updateForm);

  return (
    <Flex direction="col" gap="sm" className="w-full">
      <Flex className="w-full flex-wrap" align="center" gap="sm">
        <Flex className="flex-2 min-w-0 flex-shrink-0">
          <AppTooltip content="Font Family">
            <Select
              value={form.fontFamily || ''}
              onValueChange={(val) => updateForm({ fontFamily: val })}
            >
              <SelectTrigger className="w-full h-10 border border-border rounded-sm bg-transparent hover:bg-accent data-open:bg-accent data-popup-open:bg-accent data-open:text-accent-foreground data-popup-open:text-accent-foreground active:scale-95 data-[state=open]:bg-accent data-[state=open]:text-accent-foreground">
                <SelectValue placeholder="Font Family" />
              </SelectTrigger>
              <SelectContent>
                {FONT_FAMILIES.map((f) => (
                  <SelectItem
                    key={f.value}
                    value={f.value || 'default'}
                    style={{ fontFamily: f.value || 'inherit' }}
                  >
                    {f.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </AppTooltip>
        </Flex>

        <Flex className="flex-1 min-w-0 flex-shrink-0">
          <AppTooltip content="Font Size">
            <Select
              value={form.fontSize || ''}
              onValueChange={(val) => updateForm({ fontSize: val })}
            >
              <SelectTrigger className="w-full h-10 border border-border rounded-sm bg-transparent hover:bg-accent data-open:bg-accent data-popup-open:bg-accent data-open:text-accent-foreground data-popup-open:text-accent-foreground active:scale-95 data-[state=open]:bg-accent data-[state=open]:text-accent-foreground">
                <SelectValue placeholder="Size" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="default">Default</SelectItem>
                {FONT_SIZES.map((s) => (
                  <SelectItem key={s} value={s.toString()}>
                    {s}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </AppTooltip>
        </Flex>

        <Flex className="flex-1 min-w-0 flex-shrink-0">
          <AppTooltip content="Font Weight">
            <Select
              value={form.fontWeight || ''}
              onValueChange={(val) => updateForm({ fontWeight: val })}
            >
              <SelectTrigger className="w-full h-10 border border-border rounded-sm bg-transparent hover:bg-accent data-open:bg-accent data-popup-open:bg-accent data-open:text-accent-foreground data-popup-open:text-accent-foreground active:scale-95 data-[state=open]:bg-accent data-[state=open]:text-accent-foreground">
                <SelectValue placeholder="Weight" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="default">Default</SelectItem>
                {FONT_WEIGHTS.map((w) => (
                  <SelectItem key={w.value} value={w.value.toString()}>
                    {w.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </AppTooltip>
        </Flex>
      </Flex>

      <Flex className="w-full mt-2" align="center" gap="sm">
        <Flex align="center" gap="xs">
          <AppTooltip content="Bold">
            <Button
              variant="ghost"
              size="icon"
              className={`h-8 w-8 ${form.bold ? 'bg-muted' : ''}`}
              onClick={() => updateForm({ bold: !form.bold })}
            >
              <IconBold strokeWidth={1.5} className="h-4 w-4" />
            </Button>
          </AppTooltip>
          <AppTooltip content="Italic">
            <Button
              variant="ghost"
              size="icon"
              className={`h-8 w-8 ${form.italic ? 'bg-muted' : ''}`}
              onClick={() => updateForm({ italic: !form.italic })}
            >
              <IconItalic strokeWidth={1.5} className="h-4 w-4" />
            </Button>
          </AppTooltip>
          <AppTooltip content="Underline">
            <Button
              variant="ghost"
              size="icon"
              className={`h-8 w-8 ${form.underline ? 'bg-muted' : ''}`}
              onClick={() => updateForm({ underline: !form.underline })}
            >
              <IconUnderline strokeWidth={1.5} className="h-4 w-4" />
            </Button>
          </AppTooltip>
          <AppTooltip content="Strikethrough">
            <Button
              variant="ghost"
              size="icon"
              className={`h-8 w-8 ${form.strikethrough ? 'bg-muted' : ''}`}
              onClick={() => updateForm({ strikethrough: !form.strikethrough })}
            >
              <IconStrikethrough strokeWidth={1.5} className="h-4 w-4" />
            </Button>
          </AppTooltip>
        </Flex>
      </Flex>
    </Flex>
  );
}
