import { IconPlus } from '@tabler/icons-react';
import React, { useState, useEffect } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { Box } from '@/components/ui';
import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/utils';

import { TaskAddContent } from './TaskAddContent';
import { useTasksStore } from '@notoplus/tasks';

export function TaskFloatingAddButton() {
  const [isAddPopoverOpen, setIsAddPopoverOpen] = useState(false);
  const { selectedTaskId, activeTasksTab } = useTasksStore(
    useShallow((s) => ({
      selectedTaskId: s.selectedTaskId,
      activeTasksTab: s.activeTasksTab,
    })),
  );

  const hasDetailPanel = Boolean(
    selectedTaskId && (activeTasksTab === 'timeline' || activeTasksTab === 'board'),
  );

  useEffect(() => {
    const handleOpen = () => setIsAddPopoverOpen(true);
    window.addEventListener('open-task-floating-add', handleOpen);
    return () => window.removeEventListener('open-task-floating-add', handleOpen);
  }, []);

  return (
    <Box
      className={cn(
        'absolute bottom-4 right-4 md:bottom-6 z-40 transition-all duration-300 ease-in-out',
        hasDetailPanel ? 'hidden md:block md:right-[calc(40%+1.5rem)]' : 'md:right-6',
      )}
    >
      <Popover open={isAddPopoverOpen} onOpenChange={setIsAddPopoverOpen}>
        <PopoverTrigger asChild>
          <Button
            variant="default"
            className="data-[state=open]:bg-background/90 w-12 h-12 rounded-2xl shadow-xl p-0 flex items-center justify-center bg-primary text-primary-foreground hover:bg-primary/90 hover:opacity-90 active:scale-95"
            title="New Task"
          >
            <IconPlus strokeWidth={2.5} className="w-6 h-6" />
          </Button>
        </PopoverTrigger>
        <PopoverContent
          align="end"
          side="top"
          sideOffset={16}
          className="w-[calc(100vw-1.5rem)] max-w-2xl"
        >
          <TaskAddContent onClose={() => setIsAddPopoverOpen(false)} />
        </PopoverContent>
      </Popover>
    </Box>
  );
}

