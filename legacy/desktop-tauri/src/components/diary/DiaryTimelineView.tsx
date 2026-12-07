import React, { useEffect } from 'react';
import { Button } from '../ui/button';
import { Text } from '../ui/Text';
import { Flex } from '../ui/Flex';
import { Box } from '../ui/Box';
import { useDiaryStore } from '@/stores/useDiaryStore';
import { useShallow } from 'zustand/react/shallow';
import { IconPlus, IconTrash, IconEdit, IconMapPin, IconCloud, IconTag, IconDots, IconBook } from '@tabler/icons-react';
import { format } from 'date-fns';

import { Card, CardHeader, CardTitle, CardDescription, CardContent } from '../ui/card';
import { Avatar, AvatarFallback } from '../ui/avatar';
import { Badge } from '../ui/badge';
import { ScrollArea } from '../ui/scroll-area';
import { Empty, EmptyHeader, EmptyTitle, EmptyDescription, EmptyContent, EmptyMedia } from '@/components/ui/empty';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '../ui/dropdown-menu';

export function DiaryTimelineView() {
  const { diaries, loadDiaries, openModal, deleteDiary } = useDiaryStore(
    useShallow((s) => ({
      diaries: s.diaries,
      loadDiaries: s.loadDiaries,
      openModal: s.openModal,
      deleteDiary: s.deleteDiary,
    })),
  );

  useEffect(() => {
    loadDiaries();
  }, [loadDiaries]);

  return (
    <Box className="flex-1 h-full flex flex-col bg-muted/30">
      <Flex className="px-6 py-4 border-b shrink-0 items-center justify-between bg-background">
        <Text variant="h2" className="text-xl font-semibold">My Diary</Text>
        <Button onClick={() => openModal()} className="gap-2">
          <IconPlus size="16" />
          New Diary
        </Button>
      </Flex>
      
      <ScrollArea className="flex-1">
        <Flex direction="col" align="center" className="p-6">
          <Box className="w-full max-w-2xl space-y-6">
            {diaries.length === 0 ? (
              <Empty className="py-20 mt-10 border-none bg-transparent">
                <EmptyHeader>
                  <EmptyMedia variant="page">
                    <IconBook strokeWidth={1.5} />
                  </EmptyMedia>
                  <EmptyTitle>No diary entries yet</EmptyTitle>
                  <EmptyDescription>
                    Start writing your first one!
                  </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                  <Button onClick={() => openModal()} variant="default">New Diary</Button>
                </EmptyContent>
              </Empty>
            ) : (
              diaries.map(diary => (
                <Card key={diary.id} className="w-full overflow-hidden transition-all hover:shadow-md">
                  <CardHeader className="pb-3 flex flex-row items-start gap-4 space-y-0">
                    <Avatar className="w-10 h-10 border bg-muted shrink-0">
                      <AvatarFallback className="bg-transparent text-lg">{diary.emotion || '📝'}</AvatarFallback>
                    </Avatar>
                    
                    <Box className="flex-1 min-w-0">
                      <Flex justify="between" align="start" className="w-full">
                        <Box className="cursor-pointer" onClick={() => openModal(diary.id)}>
                          <CardTitle className="text-lg leading-none mb-1">{diary.title || 'Untitled'}</CardTitle>
                          <CardDescription className="flex items-center gap-2 flex-wrap text-xs mt-1.5">
                            <span>{format(diary.createdAt, 'MMM d, yyyy h:mm a')}</span>
                            
                            {diary.location && (
                              <>
                                <span>•</span>
                                <Flex align="center" gap="xs">
                                  <IconMapPin size="12" />
                                  <span className="truncate max-w-48">{(diary.location as { address?: string }).address || String(diary.location)}</span>
                                </Flex>
                              </>
                            )}
                            
                            {diary.weather && (
                              <>
                                <span>•</span>
                                <Flex align="center" gap="xs">
                                  <IconCloud size="12" />
                                  <span>{diary.weather}</span>
                                </Flex>
                              </>
                            )}
                          </CardDescription>
                        </Box>
                        
                        <DropdownMenu>
                          <DropdownMenuTrigger render={
                            <Button variant="ghost" size="icon" className="h-8 w-8 shrink-0 text-muted-foreground -mt-1 -mr-2">
                              <IconDots size="18" />
                            </Button>
                          } />
                          <DropdownMenuContent align="end">
                            <DropdownMenuItem onClick={() => openModal(diary.id)}>
                              <IconEdit size="16" className="mr-2" />
                              Edit
                            </DropdownMenuItem>
                            <DropdownMenuItem 
                              className="text-destructive focus:text-destructive focus:bg-destructive/10 hover:bg-destructive/10 active:bg-destructive/20 data-[state=open]:bg-destructive/10"
                              onClick={() => {
                                if (confirm('Are you sure you want to delete this diary entry?')) {
                                  deleteDiary(diary.id);
                                }
                              }}
                            >
                              <IconTrash size="16" className="mr-2" />
                              Delete
                            </DropdownMenuItem>
                          </DropdownMenuContent>
                        </DropdownMenu>
                      </Flex>
                    </Box>
                  </CardHeader>

                  {(diary.tags && diary.tags.length > 0) && (
                    <CardContent className="pt-0">
                      <Flex wrap="wrap" gap="sm">
                        {diary.tags.map(tag => (
                          <Badge key={tag} variant="secondary" className="font-normal gap-1 hover:bg-secondary">
                            <IconTag size="12" />
                            {tag}
                          </Badge>
                        ))}
                      </Flex>
                    </CardContent>
                  )}
                </Card>
              ))
            )}
          </Box>
        </Flex>
      </ScrollArea>
    </Box>
  );
}
