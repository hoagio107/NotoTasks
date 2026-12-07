import React from 'react';
import { Flex } from './Flex';
import { Text } from './Text';
import { Button } from './button';
import { IconX, IconTrash, IconFolderSymlink } from '@tabler/icons-react';
import { cn } from '@/lib/utils';
import { AnimatePresence, motion } from 'framer-motion';

export interface BulkActionBarProps {
  selectedCount: number;
  isSelectingMode?: boolean;
  onClearSelection: () => void;
  onSelectAll?: () => void;
  onMove?: () => void;
  onDelete?: () => void;
  className?: string;
}

export function BulkActionBar({
  selectedCount,
  isSelectingMode,
  onClearSelection,
  onSelectAll,
  onMove,
  onDelete,
  className,
}: BulkActionBarProps) {
  return (
    <AnimatePresence>
      {(selectedCount > 0 || isSelectingMode) && (
        <motion.div
          initial={{ y: 100, opacity: 0 }}
          animate={{ y: 0, opacity: 1 }}
          exit={{ y: 100, opacity: 0 }}
          transition={{ type: 'spring', stiffness: 300, damping: 25 }}
          className={cn(
            "absolute bottom-8 left-1/2 -translate-x-1/2 z-50",
            className
          )}
        >
          <Flex 
            align="center" 
            className="bg-background border border-border text-foreground px-4 py-2 rounded-lg shadow-xl gap-4 min-w-[300px]"
          >
            <Flex align="center" className="gap-3 flex-1 border-r border-border pr-4">
              <Button 
                variant="ghost" 
                size="icon" 
                className="h-6 w-6 rounded-md hover:bg-muted text-muted-foreground shrink-0"
                onClick={onClearSelection}
              >
                <IconX size="14" />
              </Button>
              <Text className="text-sm font-medium whitespace-nowrap">
                {selectedCount} selected
              </Text>
            </Flex>
            
            <Flex align="center" className="gap-2 shrink-0">
              {onSelectAll && (
                <Button 
                  variant="ghost" 
                  className="hover:bg-muted px-3"
                  onClick={onSelectAll}
                >
                  Select All
                </Button>
              )}
              {onMove && (
                <Button 
                  variant="ghost" 
                  className="hover:bg-muted px-3"
                  onClick={onMove}
                >
                  <IconFolderSymlink size="16" className="mr-2" />
                  Move
                </Button>
              )}
              {onDelete && (
                <Button 
                  variant="ghost" 
                  className="text-destructive hover:bg-destructive/10 hover:text-destructive dark:hover:bg-destructive/20 dark:hover:text-destructive px-3"
                  onClick={onDelete}
                >
                  <IconTrash size="16" className="mr-2" />
                  Delete
                </Button>
              )}
            </Flex>
          </Flex>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
