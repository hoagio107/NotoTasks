import { IconCheck} from '@tabler/icons-react';




import React from 'react';
import { Box } from '@/components/ui/Box';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';

import { cn } from '@/lib/utils';


interface SettingsThemePreviewProps {
  themeType: 'system' | 'light' | 'dark';
  active: boolean;
  onSelect: (type: 'system' | 'light' | 'dark') => void;
}

const PreviewWindow = ({ isDark, isSystem, alignRight }: { isDark?: boolean, isSystem?: boolean, alignRight?: boolean }) => {
  const outerBg = isDark ? "bg-neutral-900" : "bg-neutral-100";
  const windowBg = isDark ? "bg-neutral-950" : "bg-white";
  const borderColor = isDark ? "border-neutral-800" : "border-neutral-200";
  const sidebarBg = isDark ? "bg-neutral-900" : "bg-neutral-50";
  const innerBg = isDark ? "bg-neutral-800" : "bg-neutral-50";
  const textColor = isDark ? "text-neutral-100" : "text-neutral-900";
  const dots = isDark 
    ? { r: "bg-red-500", y: "bg-yellow-500", g: "bg-green-500" } 
    : { r: "bg-red-400", y: "bg-yellow-400", g: "bg-green-400" };

  return (
    <Box 
      className={cn(
        "h-full flex flex-col p-2 gap-2",
        isSystem ? "absolute top-0" : "w-full",
        isSystem && alignRight ? "right-0" : "left-0",
        outerBg
      )}
      style={isSystem ? { width: '200%' } : undefined}
    >
      <Box className={cn("w-full h-full flex flex-col p-2 gap-2 border shadow-sm rounded-md", windowBg, borderColor)}>
        <Flex gap="xs">
          <Box className={cn("w-2 h-2 rounded-full", dots.r)} />
          <Box className={cn("w-2 h-2 rounded-full", dots.y)} />
          <Box className={cn("w-2 h-2 rounded-full", dots.g)} />
        </Flex>
        <Flex className="items-center justify-center pt-1">
          <Text className={cn("text-xs font-medium", textColor)}>My dashboard</Text>
        </Flex>
        <Flex gap="xs" className="h-full">
          <Box className={cn("w-1/3 rounded h-full border", sidebarBg, borderColor)} />
          <Box className={cn("flex-1 h-full flex flex-col gap-1 rounded-md", windowBg)}>
            <Box className={cn("h-1/2 rounded w-full border", innerBg, borderColor)} />
            <Flex gap="xs" className="h-1/2">
              <Box className={cn("h-full flex-1 rounded border", innerBg, borderColor)} />
              <Box className={cn("h-full flex-1 rounded border", innerBg, borderColor)} />
            </Flex>
          </Box>
        </Flex>
      </Box>
    </Box>
  );
};

export function SettingsThemePreview({ themeType, active, onSelect }: SettingsThemePreviewProps) {
  return (
    <Box 
      className="flex flex-col gap-3 group items-center text-center relative cursor-pointer" 
      onClick={() => onSelect(themeType)}
    >
      <Box 
        className={cn(
          "relative w-full aspect-video rounded-lg border-2 overflow-hidden transition-colors",
          active ? "border-ring" : "border-border hover:border-border"
        )}
      >
        {/* System Theme */}
        {themeType === 'system' && (
          <Box className="relative w-full h-full">
            <Box className="absolute inset-y-0 left-0 w-1/2 overflow-hidden z-10">
              <PreviewWindow isSystem />
            </Box>
            <Box className="absolute inset-y-0 right-0 w-1/2 overflow-hidden">
              <PreviewWindow isDark isSystem alignRight />
            </Box>
            <Box className="absolute inset-y-0 left-1/2 w-px bg-muted-solid z-20" />
          </Box>
        )}

        {/* Light Theme */}
        {themeType === 'light' && <PreviewWindow />}

        {/* Dark Theme */}
        {themeType === 'dark' && <PreviewWindow isDark />}
      </Box>
      
      <Flex className="items-center justify-center gap-1.5">
        <Text className={cn("text-sm font-medium capitalize", active ? "text-foreground" : "text-muted-foreground")}>{themeType}</Text>
        {active && (
          <Box className="w-4 h-4 flex items-center justify-center rounded-full bg-primary text-primary-foreground shadow-sm">
            <IconCheck strokeWidth={3} size="10" />
          </Box>
        )}
      </Flex>
    </Box>
  );
}
