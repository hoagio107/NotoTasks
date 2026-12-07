import { IconX, IconTrash } from '@tabler/icons-react';
import React from 'react';

import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Box } from '@/components/ui/Box';
import { Slider } from '@/components/ui/slider';
import { Switch } from '@/components/ui/switch';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { Card, CardHeader, CardTitle, CardContent, CardFooter, CardAction } from '@/components/ui/card';
import { useWidgetStore, DEFAULT_WIDGET_CONFIG } from '@notoplus/core';
import { getCurrentWindow, LogicalSize } from '@tauri-apps/api/window';
import { invoke } from '@tauri-apps/api/core';

interface WidgetConfigModalProps {
  widgetId: string;
  onClose?: () => void;
  isStandalone?: boolean;
}

export const WidgetConfigModal: React.FC<WidgetConfigModalProps> = ({ 
  widgetId, 
  onClose,
  isStandalone = true 
}) => {
  const store = useWidgetStore((s) => s.widgets[widgetId]) || DEFAULT_WIDGET_CONFIG;
  const updateWidgetConfig = useWidgetStore((s) => s.updateWidgetConfig);
  const removeWidgetConfig = useWidgetStore((s) => s.removeWidgetConfig);

  const [localOpacity, setLocalOpacity] = React.useState(store.opacity);

  React.useEffect(() => {
    if (!isStandalone) return;

    document.documentElement.classList.add('widget-mode');
    
    const applyTheme = () => {
      const isSystemDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
      const isDark = store.theme === 'dark' || (store.theme === 'system' && isSystemDark);
      
      if (isDark) {
        document.documentElement.classList.add('dark');
      } else {
        document.documentElement.classList.remove('dark');
      }
    };
    
    applyTheme();

    if (store.theme === 'system') {
      const handleChange = () => applyTheme();
      window.addEventListener('focus', handleChange);
      return () => {
        window.removeEventListener('focus', handleChange);
      };
    }
  }, [store.theme, isStandalone]);

  const handleCloseWidget = async () => {
    removeWidgetConfig(widgetId);
    try {
      await invoke('close_widget', { widgetId });
    } catch (e) {
      console.error('Failed to close widget', e);
    }
  };

  // Dynamically resize window to fit content height
  const containerRef = React.useRef<HTMLDivElement>(null);
  React.useEffect(() => {
    if (!isStandalone || !containerRef.current) return;
    
    const win = getCurrentWindow();
    let isResizing = false;

    const observer = new ResizeObserver(async () => {
      if (isResizing || !containerRef.current) return;
      isResizing = true;
      
      try {
        const rect = containerRef.current.getBoundingClientRect();
        const newHeight = Math.ceil(rect.height);
        const newWidth = Math.ceil(rect.width);

        const factor = await win.scaleFactor();
        const currentSize = await win.innerSize();
        const currentLogicalSize = currentSize.toLogical(factor);

        if (Math.abs(currentLogicalSize.height - newHeight) > 2 || Math.abs(currentLogicalSize.width - newWidth) > 2) {
          await win.setSize(new LogicalSize(newWidth, newHeight));
        }
      } catch (err) {
        console.error('Failed to resize config window', err);
      } finally {
        isResizing = false;
      }
    });

    observer.observe(containerRef.current);
    return () => observer.disconnect();
  }, [isStandalone]);

  const content = (
    <Card className="w-80 border-border bg-background text-foreground shadow-xl" size="sm">
      <CardHeader 
        className="cursor-default hover:bg-accent/50 active:bg-accent active:scale-[0.98] transition-all"
        onMouseDown={(e) => {
          if (isStandalone && e.button === 0 && e.target === e.currentTarget) {
            getCurrentWindow().startDragging();
          }
        }}
      >
        <CardTitle 
          className="pointer-events-none select-none"
          onMouseDown={(e) => {
            if (isStandalone && e.button === 0) {
              getCurrentWindow().startDragging();
            }
          }}
        >
          Config Widget
        </CardTitle>
        {onClose && (
          <CardAction>
            <Button 
              type="button"
              variant="ghost"
              size="icon"
              data-tauri-drag-region="false"
              onClick={(e) => {
                e.stopPropagation();
                onClose();
              }}
              onMouseDown={(e) => {
                e.stopPropagation();
              }}
              className="w-6 h-6 rounded-md text-muted-foreground hover:text-foreground hover:bg-muted transition-colors active:scale-95"
            >
              <IconX className="w-4 h-4 pointer-events-none" />
            </Button>
          </CardAction>
        )}
      </CardHeader>

      <CardContent className="space-y-4">
        <Box className="space-y-1">
          <Text weight="bold" size="xs" className="mb-3 text-muted-foreground uppercase tracking-wider pl-2">Theme & Style</Text>
          
          <Flex align="center" justify="between" className="px-2 py-1">
            <Text size="sm" className="text-muted-foreground">Theme</Text>
            <ToggleGroup 
              value={[store.theme]} 
              onValueChange={(v: string | string[]) => {
                if (v && typeof v === 'string') updateWidgetConfig(widgetId, { theme: v as 'light' | 'dark' | 'system' })
                else if (Array.isArray(v) && v.length > 0) updateWidgetConfig(widgetId, { theme: v[0] as 'light' | 'dark' | 'system' })
              }} 
              variant="outline"
              size="sm"
            >
              <ToggleGroupItem value="light">Light</ToggleGroupItem>
              <ToggleGroupItem value="dark">Dark</ToggleGroupItem>
              <ToggleGroupItem value="system">System</ToggleGroupItem>
            </ToggleGroup>
          </Flex>

          <Flex align="center" justify="between" className="px-2 py-1">
            <Text size="sm" className="text-muted-foreground">Opacity</Text>
            <Box className="w-32 flex">
              <Slider 
                value={[localOpacity ?? 80]} 
                onValueChange={(v: number | readonly number[]) => {
                  const val = Array.isArray(v) ? v[0] : v;
                  if (typeof val === 'number') {
                    setLocalOpacity(val);
                    updateWidgetConfig(widgetId, { opacity: val });
                  }
                }} 
                min={10} 
                max={100} 
                step={1} 
                className="w-full"
              />
            </Box>
          </Flex>
          
          <Flex align="center" justify="between" className="px-2 py-1 mt-2">
            <Text size="sm" className="text-muted-foreground">Always on Top</Text>
            <Switch 
              checked={store.alwaysOnTop} 
              onCheckedChange={(v) => {
                updateWidgetConfig(widgetId, { alwaysOnTop: v });
                if (isStandalone) {
                  getCurrentWindow().setAlwaysOnTop(v);
                }
              }} 
            />
          </Flex>
        </Box>
      </CardContent>

      <CardFooter className="pb-4">
        <Button 
          variant="destructive" 
          className="w-full !bg-red-500 hover:!bg-red-600 active:!bg-red-700 data-[state=open]:!bg-red-600 !text-white border-none"
          onClick={handleCloseWidget}
        >
          <IconTrash className="w-4 h-4" />
          Close Widget
        </Button>
      </CardFooter>
    </Card>
  );

  if (isStandalone) {
    return (
      <Box ref={containerRef} className="flex w-fit h-fit bg-transparent">
        {content}
      </Box>
    );
  }

  return content;
};

