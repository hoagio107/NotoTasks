import { Box } from "@/components/ui";
import React from 'react';
import { TransparentTextarea } from '@/components/ui/TransparentTextarea';

interface TaskDescriptionEditorProps {
  value: string;
  readOnly?: boolean;
  onChange: (value: string) => void;
}

function parseDescriptionDisplayValue(value: string): string {
  if (!value?.startsWith('[')) {
    return value;
  }
  try {
    const parsed: unknown = JSON.parse(value);
    if (!Array.isArray(parsed)) {
      return value;
    }
    return parsed
      .map((block: unknown) => {
        if (block && typeof block === 'object' && 'content' in block && Array.isArray(block.content)) {
          return block.content
            .map((c: unknown) => (c && typeof c === 'object' && 'text' in c && typeof c.text === 'string' ? c.text : ''))
            .join('');
        }
        return '';
      })
      .join('\n');
  } catch {
    return value;
  }
}

export function TaskDescriptionEditor({ value, readOnly = false, onChange }: TaskDescriptionEditorProps) {
  const displayValue = parseDescriptionDisplayValue(value);

  return (
    <Box className="task-description-editor relative -mx-2 p-2 rounded-lg hover:bg-muted/50 transition-colors">
      <TransparentTextarea
        value={displayValue}
        readOnly={readOnly}
        onChange={(e) => onChange(e.target.value)}
        className="w-full text-sm md:text-sm text-foreground placeholder:text-muted-foreground min-h-0 leading-relaxed"
        placeholder="Add description..."
      />
    </Box>
  );
}
