import React from 'react';
import { useSortable } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { Card, CardHeader, CardTitle, CardContent } from './card';
import { ScrollArea } from './scroll-area';
import { Flex } from './Flex';
import { Box } from './Box';
import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';

function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export interface KanbanBoardProps extends React.ComponentPropsWithoutRef<typeof Box> {
  children: React.ReactNode;
  className?: string;
}

export const KanbanBoard = React.forwardRef<HTMLDivElement, KanbanBoardProps>(
  ({ children, className, ...props }, ref) => {
    return (
      <Box ref={ref} className={cn("flex flex-1 overflow-x-auto overflow-y-hidden gap-6 p-6 items-start h-full", className)} {...props}>
        {children}
      </Box>
    );
  }
);
KanbanBoard.displayName = 'KanbanBoard';

export interface KanbanColumnProps {
  id: string;
  title: React.ReactNode;
  children: React.ReactNode;
  className?: string;
  count?: React.ReactNode;
}

export function KanbanColumn({ id, title, children, className, count }: KanbanColumnProps) {
  const { setNodeRef, transform, transition, isDragging } = useSortable({
    id,
    data: { type: 'Column' }
  });

  const style = {
    transition,
    transform: CSS.Translate.toString(transform),
  };

  if (isDragging) {
    return (
      <Card
        ref={setNodeRef}
        style={style}
        className="w-80 shrink-0 h-full max-h-full flex flex-col bg-muted border-2 border-dashed border-border opacity-50 rounded-2xl"
      />
    );
  }

  return (
    <Card
      ref={setNodeRef}
      style={style}
      className={cn("w-80 shrink-0 flex flex-col max-h-full h-full bg-muted/50 border border-border shadow-none rounded-2xl py-3 gap-3", className)}
    >
      <CardHeader className="px-4 py-0 flex flex-row items-center justify-between bg-transparent">
        <CardTitle className="text-sm font-semibold flex items-center gap-2">
          {title}
        </CardTitle>
        {count !== undefined && (
          <Box className="w-6 h-6 flex items-center justify-center rounded-md bg-background border border-border shadow-sm text-xs font-medium text-foreground">
            {count}
          </Box>
        )}
      </CardHeader>
      <CardContent className="flex-1 p-0 overflow-hidden flex flex-col">
        <ScrollArea className="flex-1 px-3 pb-3 h-full">
          <Flex direction="col" className="min-h-[100px] gap-3">
            {children}
          </Flex>
        </ScrollArea>
      </CardContent>
    </Card>
  );
}

export interface KanbanCardProps {
  id: string;
  children: React.ReactNode;
  className?: string;
}

export function KanbanCard({ id, children, className }: KanbanCardProps) {
  const { setNodeRef, attributes, listeners, transform, transition, isDragging } = useSortable({
    id,
    data: { type: 'Task' }
  });

  const style = {
    transition,
    transform: CSS.Transform.toString(transform),
  };

  if (isDragging) {
    return (
      <Card
        ref={setNodeRef}
        style={style}
        className="w-full bg-muted border-2 border-dashed border-primary/50 opacity-50 h-24"
      />
    );
  }

  return (
    <Card
      ref={setNodeRef}
      style={style}
      {...attributes}
      {...listeners}
      className={cn(
        "cursor-grab active:cursor-grabbing hover:border-primary/50 transition-colors bg-card border-border shadow-sm",
        className
      )}
    >
      <CardContent className="p-3">
        {children}
      </CardContent>
    </Card>
  );
}
