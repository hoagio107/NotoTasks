import * as React from 'react';
import { cn } from '@/lib/utils';
import { Flex } from './Flex';
import { Box } from './Box';
import { Text } from './Text';
import { ScrollArea } from './scroll-area';

export const SecondarySidebar = React.forwardRef<HTMLDivElement, React.ComponentPropsWithoutRef<typeof Box> & { collapsed?: boolean }>(
  ({ className, collapsed = false, ...props }, ref) => (
    <Box
      as="aside"
      ref={ref}
      className={cn(
        'border-r border-border bg-background flex flex-col h-full overflow-hidden shrink-0 transition-all duration-300',
        collapsed ? 'w-14' : 'w-64',
        className
      )}
      {...props}
    />
  )
);
SecondarySidebar.displayName = 'SecondarySidebar';

export const SecondarySidebarContent = React.forwardRef<React.ElementRef<typeof ScrollArea>, React.ComponentPropsWithoutRef<typeof ScrollArea> & { collapsed?: boolean }>(
  ({ className, collapsed = false, children, ...props }, ref) => (
    <ScrollArea
      ref={ref}
      className="flex-1"
      {...props}
    >
      <Box className={cn('space-y-1', collapsed ? 'p-2' : 'p-4', className)}>
        {children}
      </Box>
    </ScrollArea>
  )
);
SecondarySidebarContent.displayName = 'SecondarySidebarContent';

export const SecondarySidebarHeader = React.forwardRef<React.ElementRef<typeof Flex>, React.ComponentPropsWithoutRef<typeof Flex>>(
  ({ className, ...props }, ref) => (
    <Flex
      ref={ref}
      align="center"
      justify="between"
      className={cn('mb-8 px-2 relative', className)}
      {...props}
    />
  )
);
SecondarySidebarHeader.displayName = 'SecondarySidebarHeader';

export const SecondarySidebarTitle = React.forwardRef<React.ElementRef<typeof Text>, React.ComponentPropsWithoutRef<typeof Text>>(
  ({ className, ...props }, ref) => (
    <Text
      as="h2"
      ref={ref}
      className={cn('text-display-xs font-bold text-foreground tracking-tight', className)}
      {...props}
    />
  )
);
SecondarySidebarTitle.displayName = 'SecondarySidebarTitle';
