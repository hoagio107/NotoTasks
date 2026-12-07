import { IconExternalLink, IconLayoutGrid } from '@tabler/icons-react';
import React from 'react';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { ViewToolbar } from '@/components/ui/view-toolbar';
import { Card, CardHeader, CardTitle, CardDescription, CardContent, CardFooter } from '@/components/ui/card';

import { invoke } from '@tauri-apps/api/core';
import { toast } from 'sonner';
import { syncActiveWorkspaceManifest } from '@/api/workspaceManifest';

import { Asset4Illustration } from '@/components/illustrations/Asset4Illustration';
import { Asset1Illustration } from '@/components/illustrations/Asset1Illustration';

export function WidgetView() {
  const spawnWidget = async () => {
    try {
      await syncActiveWorkspaceManifest();
      await invoke('launch_native_widget', { mode: 'default' });
    } catch (err) {
      console.error('Failed to spawn widget:', err);
      toast.error(`Could not launch widget: ${err instanceof Error ? err.message : String(err)}`);
    }
  };

  return (
    <Box className="flex-1 flex flex-col h-full overflow-hidden bg-background relative">
      <ViewToolbar 
        className="border-none px-8"
        title={
          <Flex align="center" gap="md">
            <IconLayoutGrid className="w-5 h-5" />
            <Text variant="h3" weight="bold">Widgets</Text>
          </Flex>
        }
      />
      <Box className="w-full h-px bg-border shrink-0" />
      
      <Box className="flex-1 overflow-y-auto px-8 py-6">
        <Flex className="gap-8 max-w-6xl mx-auto w-full flex-col md:flex-row items-stretch justify-center">
          {/* Desktop Widget */}
          <Card className="flex-1 flex flex-col bg-card">
            <CardHeader className="flex flex-col items-center text-center pb-2">
              <Asset4Illustration className="w-64 h-auto mb-6" />
              <CardTitle className="text-2xl">
                Tasks View Widget
              </CardTitle>
              <CardDescription className="text-base">
                Stay on top of your tasks, right from your desktop.
              </CardDescription>
            </CardHeader>
            <CardContent className="w-full flex-1 pt-6 px-8">
              <Flex direction="col" gap="lg" className="w-full">
                <Flex gap="md" align="start">
                  <Box className="p-2 bg-primary/10 text-primary rounded-full shrink-0">
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
                  </Box>
                  <Flex direction="col">
                    <Text className="text-sm font-bold">Desktop integration</Text>
                    <Text className="text-xs text-muted-foreground mt-1">Keep track of your tasks directly on your desktop wallpaper.</Text>
                  </Flex>
                </Flex>
                <Flex gap="md" align="start">
                  <Box className="p-2 bg-primary/10 text-primary rounded-full shrink-0">
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M21.44 11.05l-9.19 9.19a6 6 0 01-8.49-8.49l9.19-9.19a4 4 0 015.66 5.66l-9.2 9.19a2 2 0 01-2.83-2.83l8.49-8.48"/></svg>
                  </Box>
                  <Flex direction="col">
                    <Text className="text-sm font-bold">Always accessible</Text>
                    <Text className="text-xs text-muted-foreground mt-1">The widget is immune to the &quot;Show Desktop&quot; (Win+D) command!</Text>
                  </Flex>
                </Flex>
                <Flex gap="md" align="start">
                  <Box className="p-2 bg-primary/10 text-primary rounded-full shrink-0">
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M13 2L3 14h9l-1 8 10-12h-9l1-8z"/></svg>
                  </Box>
                  <Flex direction="col">
                    <Text className="text-sm font-bold">Full control</Text>
                    <Text className="text-xs text-muted-foreground mt-1">Manage and organize your tasks seamlessly without opening the app.</Text>
                  </Flex>
                </Flex>
              </Flex>
            </CardContent>
            <CardFooter className="w-full flex-col pt-6 pb-8 px-8">
              <Button onClick={spawnWidget} size="lg" variant="default" className="w-full font-semibold gap-2">
                <IconExternalLink className="w-5 h-5" />
                Spawn Desktop Widget
              </Button>
              <Flex align="center" justify="center" gap="sm" className="mt-4 text-muted-foreground text-sm w-full">
                <kbd className="px-2 py-1 bg-muted rounded border border-border font-sans text-xs text-foreground font-medium shadow-sm">Win</kbd>
                <Text as="span" className="text-xs">+</Text>
                <kbd className="px-2 py-1 bg-muted rounded border border-border font-sans text-xs text-foreground font-medium shadow-sm">D</kbd>
                <Text as="span" className="ml-1 text-xs">to show desktop</Text>
              </Flex>
            </CardFooter>
          </Card>

          {/* Add New Task Widget */}
          <Card className="flex-1 flex flex-col bg-card">
            <CardHeader className="flex flex-col items-center text-center pb-2">
              <Asset1Illustration className="w-64 h-auto mb-6" />
              <CardTitle className="text-2xl">
                Add New Task Widget
              </CardTitle>
              <CardDescription className="text-base">
                Quickly add tasks from your desktop with one click.
              </CardDescription>
            </CardHeader>
            <CardContent className="w-full flex-1 pt-6 px-8">
              <Flex direction="col" gap="lg" className="w-full">
                <Flex gap="md" align="start">
                  <Box className="p-2 bg-primary/10 text-primary rounded-full shrink-0">
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M13 2L3 14h9l-1 8 10-12h-9l1-8z"/></svg>
                  </Box>
                  <Flex direction="col">
                    <Text className="text-sm font-bold">One-click task creation</Text>
                    <Text className="text-xs text-muted-foreground mt-1">Add new tasks instantly from your desktop.</Text>
                  </Flex>
                </Flex>
                <Flex gap="md" align="start">
                  <Box className="p-2 bg-primary/10 text-primary rounded-full shrink-0">
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M21.44 11.05l-9.19 9.19a6 6 0 01-8.49-8.49l9.19-9.19a4 4 0 015.66 5.66l-9.2 9.19a2 2 0 01-2.83-2.83l8.49-8.48"/></svg>
                  </Box>
                  <Flex direction="col">
                    <Text className="text-sm font-bold">Always on top</Text>
                    <Text className="text-xs text-muted-foreground mt-1">Keep your tasks within reach without switching apps.</Text>
                  </Flex>
                </Flex>
                <Flex gap="md" align="start">
                  <Box className="p-2 bg-primary/10 text-primary rounded-full shrink-0">
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
                  </Box>
                  <Flex direction="col">
                    <Text className="text-sm font-bold">Private & secure</Text>
                    <Text className="text-xs text-muted-foreground mt-1">Your tasks are safe and synced across all your devices.</Text>
                  </Flex>
                </Flex>
              </Flex>
            </CardContent>
            <CardFooter className="w-full flex-col pt-6 pb-8 px-8">
              <Button 
                onClick={async () => {
                  try {
                    await syncActiveWorkspaceManifest();
                    await invoke('launch_native_widget', { mode: 'quick-add' });
                  } catch (err) {
                    console.error('Failed to spawn add task widget:', err);
                    toast.error(
                      `Could not launch Quick Add widget: ${err instanceof Error ? err.message : String(err)}`,
                    );
                  }
                }} 
                size="lg" 
                variant="default" 
                className="w-full font-semibold gap-2"
              >
                <IconExternalLink className="w-5 h-5" />
                Spawn Add New Task Widget
              </Button>
              <Flex align="center" justify="center" gap="sm" className="mt-4 text-muted-foreground text-sm w-full">
                <kbd className="px-2 py-1 bg-muted rounded border border-border font-sans text-xs text-foreground font-medium shadow-sm">Win</kbd>
                <Text as="span" className="text-xs">+</Text>
                <kbd className="px-2 py-1 bg-muted rounded border border-border font-sans text-xs text-foreground font-medium shadow-sm">Shift</kbd>
                <Text as="span" className="text-xs">+</Text>
                <kbd className="px-2 py-1 bg-muted rounded border border-border font-sans text-xs text-foreground font-medium shadow-sm">T</kbd>
                <Text as="span" className="ml-1 text-xs">to spawn</Text>
              </Flex>
            </CardFooter>
          </Card>
        </Flex>
      </Box>
    </Box>
  );
}
