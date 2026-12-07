import React, { useState } from 'react';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogDescription,
  DialogFooter,
} from '../ui/dialog';
import { Button } from '../ui/button';
import { Flex } from '../ui/Flex';
import { Text } from '../ui/Text';
import { Box } from '../ui/Box';
import { IconFolder, IconInbox, IconSearch } from '@tabler/icons-react';
import { useTasksStore } from '@notoplus/tasks';
import { Input } from '../ui/input';

interface MoveTasksToProjectModalProps {
  isOpen: boolean;
  onOpenChange: (open: boolean) => void;
  onMove: (projectId: string | null) => void;
  taskCount: number;
}

export function MoveTasksToProjectModal({ isOpen, onOpenChange, onMove, taskCount }: MoveTasksToProjectModalProps) {
  const projects = useTasksStore((s) => s.projects);
  const [selectedProjectId, setSelectedProjectId] = useState<string | null>('none');
  const [searchQuery, setSearchQuery] = useState('');

  const filteredProjects = projects.filter(p => p.name.toLowerCase().includes(searchQuery.toLowerCase()));

  const handleMove = () => {
    onMove(selectedProjectId === 'none' ? null : selectedProjectId);
    onOpenChange(false);
  };

  return (
    <Dialog open={isOpen} onOpenChange={onOpenChange}>
      <DialogContent className="overflow-hidden sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>Move to Project</DialogTitle>
          <DialogDescription>
            Select a project to move {taskCount} task{taskCount > 1 ? 's' : ''} to.
          </DialogDescription>
        </DialogHeader>

        <Flex direction="col" gap="md" className="py-2">
          <Flex align="center" className="relative w-full">
            <IconSearch className="absolute left-3 w-4 h-4" />
            <Input
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Search projects..."
              className="pl-9 bg-background h-9"
            />
          </Flex>

          <Box className="max-h-80 overflow-y-auto space-y-1 mt-2 p-1">
            <Button
              variant={selectedProjectId === 'none' ? "secondary" : "ghost"}
              className="w-full justify-start font-normal h-10 px-3"
              onClick={() => setSelectedProjectId('none')}
            >
              <IconInbox className="w-4 h-4 mr-3" />
              <Text>No Project</Text>
            </Button>
            
            {filteredProjects.map(project => (
              <Button
                key={project.id}
                variant={selectedProjectId === project.id ? "secondary" : "ghost"}
                className="w-full justify-start font-normal h-10 px-3"
                onClick={() => setSelectedProjectId(project.id)}
              >
                <Box className="w-4 h-4 mr-3 flex-shrink-0 flex items-center justify-center">
                  {project.icon ? (
                    project.icon.startsWith('<svg') ? (
                      <Box className="w-4 h-4" style={{ color: project.colorClass }} dangerouslySetInnerHTML={{ __html: project.icon }} />
                    ) : (
                      <IconFolder className="w-4 h-4" />
                    )
                  ) : (
                    <Box className={`w-3 h-3 rounded-full bg-${project.colorClass || 'primary'}`} />
                  )}
                </Box>
                <Text className="truncate">{project.name}</Text>
              </Button>
            ))}
            
            {filteredProjects.length === 0 && (
              <Box className="py-8 text-center text-muted-foreground text-sm">
                No projects found.
              </Box>
            )}
          </Box>
        </Flex>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button onClick={handleMove}>
            Move Here
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
