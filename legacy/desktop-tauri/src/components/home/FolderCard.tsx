import { IconFolder} from '@tabler/icons-react';

import React from 'react';
import { Card, CardContent } from '../ui/card';
import { Box } from '../ui/Box';
import { Text } from '../ui/Text';

import { cn } from '@/lib/utils';

export interface NodeMeta {
  description?: string;
  icon?: string;
  color?: string;
}

interface FolderCardProps extends React.ComponentProps<"div"> {
  node: {
    id: string;
    name: string;
    meta?: NodeMeta;
  };
  selected?: boolean;
}

export const FolderCard = React.forwardRef<HTMLDivElement, FolderCardProps>(({ node, selected, className, onClick, onDoubleClick, ...props }, ref) => {
  return (
    <Card
      ref={ref}
      onClick={onClick}
      onDoubleClick={onDoubleClick}
      {...props}
      className={cn(
        "w-full rounded-xl transition-all duration-200 overflow-hidden group aspect-[3/4] cursor-pointer select-none",
        selected ? "bg-muted border-ring ring-2 ring-ring/50" : "bg-background border-border hover:border-border shadow-sm hover:shadow-md",
        "[--card-spacing:--spacing(5)] p-0",
        className
      )}
    >
      <CardContent className="h-full flex flex-col items-center justify-center gap-4 p-[var(--card-spacing)]">
        {node.meta?.icon?.startsWith('<svg') ? (
          <Box as="img" src={`data:image/svg+xml;utf8,${encodeURIComponent(node.meta.icon)}`} className="h-5xl w-5xl object-contain flex-shrink-0 transition-transform group-hover:scale-110" alt="icon" />
        ) : node.meta?.icon ? (
          <Box as="img" src={node.meta.icon} className="h-5xl w-5xl object-contain flex-shrink-0 transition-transform group-hover:scale-110" alt="icon" />
        ) : (
          <IconFolder strokeWidth={1.5} 
            className="h-5xl w-5xl flex-shrink-0 transition-transform group-hover:scale-110" 
          />
        )}

        <Box className="text-center w-full">
          <Text className="font-semibold text-lg">
            {node.name}
          </Text>
          {node.meta?.description ? (
            <Text size="xs" className="text-muted-foreground line-clamp-1 mt-2 px-2">
              {node.meta.description}
            </Text>
          ) : (
            <Text size="xs" className="text-muted-foreground line-clamp-1 mt-2 italic">
              Folder
            </Text>
          )}
        </Box>
      </CardContent>
    </Card>
  );
});

FolderCard.displayName = "FolderCard";
