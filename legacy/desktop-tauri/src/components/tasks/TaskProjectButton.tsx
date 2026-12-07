import { IconInbox } from '@tabler/icons-react';
import { Box, Text } from '@/components/ui';
import React from 'react';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';
import type { Project } from '@notoplus/tasks';
import { ProjectIcon } from './ProjectIcon';


interface TaskProjectButtonProps {
  project?: Project;
  onClick?: () => void;
  className?: string;
}

export function TaskProjectButton({ project, onClick, className }: TaskProjectButtonProps) {
  const getProjectStyle = () => {
    if (!project?.colorClass) return {};
    
    // Support Tailwind base color parsing (e.g. bg-red-500 -> red-500)
    const match = project.colorClass.match(/^bg-(.+)$/);
    if (match) return {}; // We'll handle this via class names below

    // Assume it's a hex color or css variable
    const style: React.CSSProperties & Record<string, string> = {
      '--btn-color': project.colorClass,
      backgroundColor: `color-mix(in srgb, var(--btn-color) 15%, transparent)`,
      color: `color-mix(in srgb, var(--btn-color) 70%, var(--foreground))`,
    };
    return style;
  };

  const getButtonClasses = () => {
    if (!project?.colorClass) return 'text-muted-foreground bg-muted hover:bg-accent';
    const match = project.colorClass.match(/^bg-(.+)$/);
    if (match) {
      const base = match[1];
      return `text-${base} bg-${base}/10 hover:bg-${base}/20`;
    }
    // For hex colors, we rely on inline style and add generic hover
    return 'hover:brightness-95 dark:hover:brightness-110';
  };

  return (
    <Button 
      size="sm" 
      variant="ghost"
      className={cn("text-sm font-medium", getButtonClasses(), className)}
      style={getProjectStyle()}
      onClick={onClick}
    >
      {project ? (
        <Box className="flex items-center gap-2">
          <ProjectIcon
            icon={project.icon}
            colorClass={project.colorClass}
            sizeClass="w-5 h-5"
          />
          <Text as="span">{project.name}</Text>
        </Box>
      ) : (
        <Box className="text-muted-foreground flex items-center gap-2">
          <IconInbox  className="w-5 h-5" />
          <Text as="span">No project</Text>
        </Box>
      )}
    </Button>
  );
}
