import React, { useState } from 'react';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '../ui/tabs';
import { Flex } from '../ui/Flex';
import { Box } from '../ui/Box';
import { SidebarInsertTab } from './tabs/SidebarInsertTab';
import { SidebarStyleTab } from './tabs/SidebarStyleTab';
import { SidebarInfoTab } from './tabs/SidebarInfoTab';
import { SidebarAiChatTab } from './tabs/SidebarAiChatTab';
import { SidebarModals } from './SidebarModals';

export function EditorRightSidebar() {
  const [activeTab, setActiveTab] = useState('Insert');

  return (
    <Flex direction="col" className="w-72 bg-muted shrink-0 mb-2 mr-2">
      <Tabs value={activeTab} onValueChange={setActiveTab} className="flex-1 flex flex-col min-h-0">
        {/* Header Tabs */}
        <Box className="px-4 pt-4 pb-2">
          <TabsList className="w-full h-9 bg-black/5 dark:bg-white/10 grid grid-cols-4 p-1 rounded-lg">
            <TabsTrigger value="Insert" className="rounded-md text-xs data-[state=active]:bg-background data-[state=active]:shadow-sm data-[state=active]:text-foreground data-[state=open]:bg-accent text-muted-foreground hover:bg-accent active:scale-95 transition-all">Insert</TabsTrigger>
            <TabsTrigger value="Style" className="rounded-md text-xs data-[state=active]:bg-background data-[state=active]:shadow-sm data-[state=active]:text-foreground data-[state=open]:bg-accent text-muted-foreground hover:bg-accent active:scale-95 transition-all">Style</TabsTrigger>
            <TabsTrigger value="Info" className="rounded-md text-xs data-[state=active]:bg-background data-[state=active]:shadow-sm data-[state=active]:text-foreground data-[state=open]:bg-accent text-muted-foreground hover:bg-accent active:scale-95 transition-all">Info</TabsTrigger>
            <TabsTrigger value="AI Chat" className="rounded-md text-xs data-[state=active]:bg-background data-[state=active]:shadow-sm data-[state=active]:text-foreground data-[state=open]:bg-accent text-muted-foreground hover:bg-accent active:scale-95 transition-all">AI</TabsTrigger>
          </TabsList>
        </Box>

        {/* Scrollable Content */}
        <Box className="flex-1 overflow-y-auto px-4 py-2">
          <TabsContent value="Insert" className="m-0 h-full">
            <SidebarInsertTab />
          </TabsContent>
          <TabsContent value="Style" className="m-0 h-full">
            <SidebarStyleTab />
          </TabsContent>
          <TabsContent value="Info" className="m-0 h-full flex flex-col">
            <SidebarInfoTab />
          </TabsContent>
          <TabsContent value="AI Chat" className="m-0 h-full flex flex-col">
            <SidebarAiChatTab />
          </TabsContent>
        </Box>
      </Tabs>
      <SidebarModals />
    </Flex>
  );
}
