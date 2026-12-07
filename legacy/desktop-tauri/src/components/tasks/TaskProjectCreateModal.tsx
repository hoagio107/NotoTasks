import React, { useState, useEffect } from 'react';
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogFooter } from '@/components/ui/dialog';

import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { ColorBox } from '@/components/ui/ColorBox';
import { Input } from '@/components/ui/input';
import { Button } from '@/components/ui/button';
import { ColorPicker } from '@/components/ui/color-picker';
import { IconPicker } from '@/components/ui/icon-picker';

import { DEFAULT_PROJECT_ICON } from '@/constants/constants';
import type { Project } from '@notoplus/tasks';

const DEFAULT_BRAND_COLOR = 'var(--color-brand-500)';

interface TaskProjectCreateModalProps {
  isOpen: boolean;
  project?: Project | null;
  onSave: (payload: { id?: string; name: string; colorClass: string; icon?: string }) => void;
  onClose: () => void;
}

export function TaskProjectCreateModal({ isOpen, project, onSave, onClose }: TaskProjectCreateModalProps) {
  const [projectName, setProjectName] = useState('');
  const [selectedColor, setSelectedColor] = useState(DEFAULT_BRAND_COLOR);
  const [selectedIcon, setSelectedIcon] = useState('');

  // We could store custom icons globally or locally. For now, local state.
  const [customIcons, setCustomIcons] = useState<string[]>([]);

  useEffect(() => {
    if (isOpen) {
      if (project) {
        setProjectName(project.name);
        setSelectedColor(project.colorClass || DEFAULT_BRAND_COLOR);
        setSelectedIcon(project.icon || '');
      } else {
        setProjectName('');
        setSelectedColor(DEFAULT_BRAND_COLOR);
        setSelectedIcon('');
      }
    }
  }, [isOpen, project]);

  const handleSave = () => {
    if (!projectName.trim()) return;

    onSave({
      id: project?.id,
      name: projectName.trim(),
      colorClass: selectedColor,
      icon: selectedIcon || DEFAULT_PROJECT_ICON,
    });

    onClose();
  };

  const handleAddCustomIcon = (svg: string) => {
    setCustomIcons((prev) => [...prev, svg]);
    setSelectedIcon(svg);
  };

  const handleRemoveCustomIcon = (svg: string) => {
    setCustomIcons((prev) => prev.filter((i) => i !== svg));
    if (selectedIcon === svg) {
      setSelectedIcon('');
    }
  };

  return (
    <Dialog open={isOpen} onOpenChange={(v) => !v && onClose()}>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>
            {project ? 'Edit project' : 'Add new project'}
          </DialogTitle>
        </DialogHeader>

        <Flex className="py-4" direction="col" gap="lg">
          {/* Project Name Input */}
          <Flex direction="col" gap="sm">
            <Text as="label" className="text-sm font-medium text-muted-foreground">Project name</Text>
            <Input
              value={projectName}
              onChange={(e) => setProjectName(e.target.value)}
              placeholder="E.g. Website Redesign"
              className="w-full"
              autoFocus
            />
          </Flex>

          <Flex align="center" gap="xl">
            {/* Icon Picker */}
            <Flex align="center" gap="md">
              <Text as="label" className="text-sm font-medium text-muted-foreground">Icon</Text>
              <IconPicker
                customIcons={customIcons}
                onAddCustomIcon={handleAddCustomIcon}
                onRemoveCustomIcon={handleRemoveCustomIcon}
                onSelect={(svg) => setSelectedIcon(svg)}
                trigger={
                  <Button variant="secondary" className="rounded-lg p-1.5 h-auto w-auto">
                    {selectedIcon ? (
                      selectedIcon.startsWith('<svg') ? (
                        <ColorBox
                          className="w-8 h-8 flex items-center justify-center transition-colors"
                          textColor={selectedColor || DEFAULT_BRAND_COLOR}
                          dangerouslySetInnerHTML={{ __html: selectedIcon }}
                        />
                      ) : (
                        <Box as="img" src={selectedIcon} className="w-8 h-8 object-contain" alt="" />
                      )
                    ) : (
                      <ColorBox
                        className="w-8 h-8 flex items-center justify-center transition-colors"
                        textColor={selectedColor || DEFAULT_BRAND_COLOR}
                        dangerouslySetInnerHTML={{ __html: DEFAULT_PROJECT_ICON }}
                      />
                    )}
                  </Button>
                }
              />
            </Flex>

            {/* Color Picker */}
            <Flex align="center" gap="md">
              <Text as="label" className="text-sm font-medium text-muted-foreground">Color</Text>
              <ColorPicker
                value={selectedColor}
                onChange={setSelectedColor}
                trigger={
                  <Button variant="secondary" className="rounded-lg p-1.5 h-auto w-auto">
                    <ColorBox
                      className="w-8 h-8 rounded-sm border border-border shadow-sm"
                      bgColor={selectedColor || 'var(--background)'}
                    />
                  </Button>
                }
              />
            </Flex>
          </Flex>
        </Flex>

        <DialogFooter>
          <Button variant="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button disabled={!projectName.trim()} onClick={handleSave}>
            Save
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

