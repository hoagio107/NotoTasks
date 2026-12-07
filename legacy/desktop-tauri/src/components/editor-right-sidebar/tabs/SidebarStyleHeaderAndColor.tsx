import { IconPlus, IconLayoutGrid } from '@tabler/icons-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Surface } from '@/components/ui/surface/Surface';
import { Button } from '@/components/ui/button';
import { Popover, PopoverTrigger, PopoverContent } from '@/components/ui/popover';
import { Input } from '@/components/ui/input';
import { ColorPicker } from '@/components/ui/color-picker';
import type { NoteMetadata } from '@/api/db';
import type { useNotesStore } from '@/stores/useNotesStore';
import { StylePreview } from './StylePreview';

type CustomStyleItem = ReturnType<typeof useNotesStore.getState>['customStyles'][number];

export function findMatchingCustomStyle(
  customStyles: CustomStyleItem[],
  activeNote: NoteMetadata | null | undefined,
): CustomStyleItem | undefined {
  return customStyles.find(
    (style) =>
      style.documentColor === activeNote?.documentColor &&
      style.textColor === activeNote?.textColor &&
      style.fontStyle === activeNote?.fontStyle &&
      style.coverImage === activeNote?.coverImage &&
      style.isWidePage === activeNote?.isWidePage &&
      style.separatorStyle === activeNote?.separatorStyle &&
      style.coverHeight === activeNote?.coverHeight,
  );
}

export function SidebarStylePreviewCard({
  activeNote,
  matchingStyle,
  onSaveStyle,
  onOpenAllStyles,
}: {
  activeNote: NoteMetadata | null | undefined;
  matchingStyle: CustomStyleItem | undefined;
  onSaveStyle: (name: string) => Promise<void>;
  onOpenAllStyles: () => void;
}) {
  const [isSaving, setIsSaving] = useState(false);
  const [newStyleName, setNewStyleName] = useState('');

  const handleSaveCurrent = async () => {
    const trimmed = newStyleName.trim();
    if (!trimmed) {
      toast.error('Please enter a name for the style');
      return;
    }
    await onSaveStyle(trimmed);
    setIsSaving(false);
    setNewStyleName('');
    toast.success('Style saved successfully');
  };

  return (
    <Surface className="bg-muted p-6" radius="xl" border="default" direction="col" align="center" justify="center">
      <StylePreview
        documentColor={activeNote?.documentColor}
        textColor={activeNote?.textColor}
        fontStyle={activeNote?.fontStyle}
        separatorStyle={activeNote?.separatorStyle}
        isWidePage={activeNote?.isWidePage}
        coverImage={activeNote?.coverImage}
        coverHeight={activeNote?.coverHeight}
      />
      <Flex gap="sm" direction="col" className="mt-4 px-4 items-center">
        {matchingStyle ? (
          <Button
            variant="outline"
            className="px-4 py-2 rounded-full text-xs font-medium flex items-center justify-center space-x-2 bg-background border border-border pointer-events-none hover:bg-muted active:scale-95"
          >
            <Text as="span" className="text-primary truncate max-w-24">
              {matchingStyle.name}
            </Text>
          </Button>
        ) : (
          <Popover open={isSaving} onOpenChange={setIsSaving}>
            <PopoverTrigger asChild>
              <Button
                variant="outline"
                className="px-4 py-2 rounded-full text-xs font-medium flex items-center justify-center space-x-2 bg-background border border-border hover:bg-muted active:scale-95"
              >
                <IconPlus className="w-4 h-4" />
                <Text as="span">Save As New Style</Text>
              </Button>
            </PopoverTrigger>
            <PopoverContent className="w-64 p-3" align="center">
              <Flex gap="sm" direction="col">
                <Text size="sm" className="font-medium">
                  Save Style
                </Text>
                <Flex gap="sm">
                  <Input
                    value={newStyleName}
                    onChange={(e) => setNewStyleName(e.target.value)}
                    placeholder="Style name..."
                    className="flex-1 h-8 text-sm"
                    autoFocus
                    onKeyDown={(e) => {
                      if (e.key === 'Enter') void handleSaveCurrent();
                    }}
                  />
                  <Button
                    size="sm"
                    onClick={() => void handleSaveCurrent()}
                    className="h-8 hover:bg-primary/90 active:scale-95"
                  >
                    Save
                  </Button>
                </Flex>
              </Flex>
            </PopoverContent>
          </Popover>
        )}

        <Button
          onClick={onOpenAllStyles}
          className="px-4 py-2 rounded-full text-xs font-medium text-muted-foreground flex items-center justify-center space-x-2 bg-background border border-border hover:bg-muted active:scale-95"
        >
          <IconLayoutGrid className="w-4 h-4" />
          <Text as="span">All Styles</Text>
        </Button>
      </Flex>
    </Surface>
  );
}

export function SidebarColorSection({
  documentColor,
  textColor,
  onDocumentColorChange,
  onTextColorChange,
}: {
  documentColor?: string;
  textColor?: string;
  onDocumentColorChange: (color: string) => void;
  onTextColorChange: (color: string) => void;
}) {
  return (
    <Box className="space-y-2">
      <Text
        as="h3"
        className="flex h-8 shrink-0 items-center rounded-md pr-2 text-xs font-semibold text-foreground/90 mb-0.5"
      >
        Color
      </Text>
      <Box>
        <Flex className="pr-2 py-1 items-center justify-between text-muted-foreground">
          <Text size="sm" className="font-medium">
            Document Color
          </Text>
          <ColorPicker
            value={documentColor || ''}
            defaultColor=""
            onChange={onDocumentColorChange}
            trigger={
              <button
                className="w-6 h-6 rounded-md border border-border/50 shadow-sm cursor-pointer hover:border-foreground/50 active:scale-95 transition-all outline-none focus-visible:ring-2 focus-visible:ring-ring"
                style={{ backgroundColor: documentColor || 'hsl(var(--background))' }}
              />
            }
          />
        </Flex>
        <Flex className="pr-2 py-1 items-center justify-between text-muted-foreground">
          <Text size="sm" className="font-medium">
            Text Color
          </Text>
          <ColorPicker
            value={textColor || ''}
            defaultColor=""
            onChange={onTextColorChange}
            trigger={
              <button
                className="w-6 h-6 rounded-md border border-border/50 shadow-sm cursor-pointer hover:border-foreground/50 active:scale-95 transition-all outline-none focus-visible:ring-2 focus-visible:ring-ring"
                style={{ backgroundColor: textColor || 'hsl(var(--foreground))' }}
              />
            }
          />
        </Flex>
      </Box>
    </Box>
  );
}
