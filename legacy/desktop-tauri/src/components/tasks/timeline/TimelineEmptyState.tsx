import React from 'react';
import { Button } from '@/components/ui/button';
import { IconPlus, IconCalendarEvent } from '@tabler/icons-react';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';

export function TimelineEmptyState() {
  return (
    <Empty className="py-20 mt-10 border-none bg-transparent">
      <EmptyHeader>
        <EmptyMedia variant="page">
          <IconCalendarEvent className="opacity-50" />
        </EmptyMedia>
        <EmptyTitle>You&apos;re all caught up! 🎊</EmptyTitle>
        <EmptyDescription>
          No tasks scheduled for today. Take a break or plan your next task.
        </EmptyDescription>
      </EmptyHeader>
      
      <EmptyContent>
        <Button onClick={() => window.dispatchEvent(new CustomEvent('open-task-floating-add'))} className="rounded-xl shadow-sm active:scale-95">
          <IconPlus strokeWidth={2} className="w-4 h-4 mr-2" />
          Add Task
        </Button>
      </EmptyContent>
    </Empty>
  );
}
