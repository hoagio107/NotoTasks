import React from 'react';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Input } from '@/components/ui/input';
import { Button } from '@/components/ui/button';
import { ColorBox } from '@/components/ui/ColorBox';
import { ColorPicker } from '@/components/ui/color-picker';
import { IconPicker } from '@/components/ui/icon-picker';
import { AppImage } from '@/components/ui/AppImage';
import { DEFAULT_PROJECT_ICON } from '@/constants/constants';

interface TaskProjectCreateInlineFormProps {
  createInputRef: React.RefObject<HTMLInputElement | null>;
  draftName: string;
  onDraftNameChange: (name: string) => void;
  draftColor: string;
  onDraftColorChange: (color: string) => void;
  draftIcon: string;
  onDraftIconChange: (icon: string) => void;
  customIcons: string[];
  onAddCustomIcon: (svg: string) => void;
  onRemoveCustomIcon: (svg: string) => void;
  onCancel: () => void;
  onSave: () => void;
}

export function TaskProjectCreateInlineForm({
  createInputRef,
  draftName,
  onDraftNameChange,
  draftColor,
  onDraftColorChange,
  draftIcon,
  onDraftIconChange,
  customIcons,
  onAddCustomIcon,
  onRemoveCustomIcon,
  onCancel,
  onSave,
}: TaskProjectCreateInlineFormProps) {
  const renderIconPreview = () => {
    if (draftIcon && !draftIcon.startsWith('<svg')) {
      return <AppImage src={draftIcon} className="w-5 h-5 object-contain" alt="" />;
    }
    return (
      <Box
        className="w-5 h-5 flex items-center justify-center transition-colors"
        style={{ color: draftColor }}
        dangerouslySetInnerHTML={{ __html: draftIcon || DEFAULT_PROJECT_ICON }}
      />
    );
  };

  return (
    <Flex direction="col" className="p-3">
      <Text className="text-sm font-semibold text-foreground mb-3">Create Project</Text>

      <Flex align="center" gap="xs" className="mb-4">
        <IconPicker
          customIcons={customIcons}
          onAddCustomIcon={onAddCustomIcon}
          onRemoveCustomIcon={onRemoveCustomIcon}
          onSelect={onDraftIconChange}
          trigger={
            <Button variant="ghost" size="icon" className="shrink-0 h-9 w-9">
              {renderIconPreview()}
            </Button>
          }
        />

        <ColorPicker
          value={draftColor}
          onChange={onDraftColorChange}
          trigger={
            <Button variant="ghost" size="icon" className="shrink-0 h-9 w-9">
              <ColorBox className="w-5 h-5 rounded-sm shadow-sm" bgColor={draftColor} />
            </Button>
          }
        />

        <Input
          ref={createInputRef}
          value={draftName}
          onChange={(e) => onDraftNameChange(e.target.value)}
          placeholder="Project name"
          className="flex-1"
          onKeyDown={(e) => {
            if (e.key === 'Enter') {
              onSave();
            }
          }}
        />
      </Flex>

      <Flex align="center" gap="sm" className="pt-2 border-t border-border mt-2">
        <Button variant="outline" size="sm" className="flex-1" onClick={onCancel}>
          Cancel
        </Button>
        <Button size="sm" className="flex-1" onClick={onSave} disabled={!draftName.trim()}>
          Create
        </Button>
      </Flex>
    </Flex>
  );
}
