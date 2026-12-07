import React, { useState } from 'react';
import { 
  Dialog, 
  DialogContent, 
  DialogHeader, 
  DialogTitle, 
  DialogDescription,
  DialogFooter
} from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
import { useNotesStore } from '@/stores/useNotesStore';
import { IconTrash, IconLayoutGrid, IconList, IconCheck } from '@tabler/icons-react';
import { toast } from 'sonner';
import { StylePreview } from './StylePreview';
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuTrigger,
} from '@/components/ui/context-menu';
import { HoverCard, HoverCardTrigger, HoverCardContent } from '@/components/ui/hover-card';

interface AllStylesDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

export function AllStylesDialog({ open, onOpenChange }: AllStylesDialogProps) {
  const customStyles = useNotesStore(state => state.customStyles);
  const removeCustomStyle = useNotesStore(state => state.removeCustomStyle);
  const applyCustomStyle = useNotesStore(state => state.applyCustomStyle);
  
  const [viewMode, setViewMode] = useState<'grid' | 'table'>('grid');
  const [selectedStyleId, setSelectedStyleId] = useState<string | null>(null);

  const handleApply = async () => {
    if (!selectedStyleId) return;
    const style = customStyles.find(s => s.id === selectedStyleId);
    if (!style) return;

    await applyCustomStyle(style);
    toast.success(`Applied style: ${style.name}`);
    onOpenChange(false);
    setSelectedStyleId(null);
  };

  const handleClose = () => {
    onOpenChange(false);
    setSelectedStyleId(null);
  };

  const handleDelete = async (e: React.MouseEvent, id: string) => {
    e.stopPropagation();
    await removeCustomStyle(id);
    if (selectedStyleId === id) setSelectedStyleId(null);
    toast.success('Style deleted');
  };

  return (
    <Dialog open={open} onOpenChange={handleClose}>
      <DialogContent className="sm:max-w-2xl h-5/6 p-6 pb-4">
        <DialogHeader>
          <Box className="pr-6">
            <DialogTitle>All Styles</DialogTitle>
            <DialogDescription>
              Manage and apply your saved styles.
            </DialogDescription>
          </Box>
        </DialogHeader>

        <Box className="mt-2">
          <Flex gap="1" className="bg-muted p-1 rounded-lg w-full">
            <Button 
              variant="ghost" 
              size="sm" 
              className={`flex-1 h-8 px-2 transition-all ${viewMode === 'grid' ? 'bg-background shadow-sm text-foreground hover:bg-background' : 'hover:bg-muted/80 active:scale-95 text-muted-foreground'}`}
              onClick={() => setViewMode('grid')}
            >
              <IconLayoutGrid size="16" className="mr-2" />
              Grid
            </Button>
            <Button 
              variant="ghost" 
              size="sm" 
              className={`flex-1 h-8 px-2 transition-all ${viewMode === 'table' ? 'bg-background shadow-sm text-foreground hover:bg-background' : 'hover:bg-muted/80 active:scale-95 text-muted-foreground'}`}
              onClick={() => setViewMode('table')}
            >
              <IconList size="16" className="mr-2" />
              List
            </Button>
          </Flex>
        </Box>

        <Box 
          className="max-h-96 overflow-y-auto custom-scrollbar"
          onClick={() => setSelectedStyleId(null)}
        >
          {customStyles.length === 0 ? (
            <Flex direction="col" align="center" justify="center" className="py-8 text-muted-foreground">
              <IconLayoutGrid className="w-12 h-12 mb-2 opacity-20" />
              <Text size="sm">No saved styles yet.</Text>
              <Text size="xs" className="opacity-70 text-center mt-1">
                Customize your document and save it as a style preset.
              </Text>
            </Flex>
          ) : viewMode === 'grid' ? (
            <div className="flex flex-wrap justify-center gap-3 p-1 pb-4">
              {customStyles.map(style => (
                <ContextMenu key={style.id}>
                  <ContextMenuTrigger asChild>
                    <div 
                      className={`relative group rounded-xl p-2 cursor-pointer transition-all flex flex-col items-center w-32 shrink-0
                        ${selectedStyleId === style.id ? 'bg-primary/5 ring-2 ring-border/50 ring-offset-1 ring-offset-primary/20' : 'hover:bg-accent'}
                      `}
                      onClick={(e) => {
                        e.stopPropagation();
                        setSelectedStyleId(style.id);
                      }}
                    >
                      <div className="w-32 h-36 relative pointer-events-none shrink-0 overflow-hidden rounded-lg">
                        <div className="absolute top-0 left-0 origin-top-left scale-75">
                          <StylePreview 
                            documentColor={style.documentColor}
                            textColor={style.textColor}
                            fontStyle={style.fontStyle}
                            separatorStyle={style.separatorStyle}
                            isWidePage={style.isWidePage}
                          />
                        </div>
                      </div>
                      <Text className="font-medium truncate w-full text-center text-sm mt-2">{style.name}</Text>
                    </div>
                  </ContextMenuTrigger>
                  <ContextMenuContent>
                    <ContextMenuItem onClick={(e) => handleDelete(e, style.id)} className="text-destructive focus:text-destructive cursor-pointer">
                      <IconTrash size="16" className="mr-2" />
                      Delete Style
                    </ContextMenuItem>
                  </ContextMenuContent>
                </ContextMenu>
              ))}
            </div>
          ) : (
            <Flex direction="col" gap="2" className="p-1 pb-4">
              {customStyles.map(style => (
                <ContextMenu key={style.id}>
                  <ContextMenuTrigger asChild>
                    <Flex 
                      align="center"
                      justify="between"
                      className={`relative group border rounded-lg p-3 cursor-pointer transition-all
                        ${selectedStyleId === style.id ? 'border-primary/20 bg-primary/5 ring-2 ring-border/50' : 'border-transparent hover:bg-accent'}
                      `}
                      onClick={(e) => {
                        e.stopPropagation();
                        setSelectedStyleId(style.id);
                      }}
                    >
                      <Flex align="center" className="flex-1 min-w-0 gap-3">
                        <HoverCard openDelay={Number("1000")} closeDelay={Number("200")}>
                          <HoverCardTrigger asChild>
                            <div 
                              className="w-8 h-8 rounded shrink-0 flex items-center justify-center font-bold text-sm ring-1 ring-border/50"
                              style={{ 
                                backgroundColor: style.documentColor || 'var(--background)',
                                color: style.textColor || 'var(--foreground)'
                              }}
                            >
                              Aa
                            </div>
                          </HoverCardTrigger>
                          <HoverCardContent side="left" align="start" sideOffset={16} className="w-auto p-3 shadow-xl">
                            <StylePreview 
                              documentColor={style.documentColor}
                              textColor={style.textColor}
                              fontStyle={style.fontStyle}
                              separatorStyle={style.separatorStyle}
                              isWidePage={style.isWidePage}
                            />
                          </HoverCardContent>
                        </HoverCard>
                        <Text className="font-medium truncate flex-1">{style.name}</Text>
                      </Flex>
                      {selectedStyleId === style.id && (
                        <div className="text-primary shrink-0 mr-2 flex items-center">
                          <IconCheck size="18" />
                        </div>
                      )}
                    </Flex>
                  </ContextMenuTrigger>
                  <ContextMenuContent>
                    <ContextMenuItem onClick={(e) => handleDelete(e, style.id)} className="text-destructive focus:text-destructive cursor-pointer">
                      <IconTrash size="16" className="mr-2" />
                      Delete Style
                    </ContextMenuItem>
                  </ContextMenuContent>
                </ContextMenu>
              ))}
            </Flex>
          )}
        </Box>
        <DialogFooter className="mt-4">
          <Button variant="outline" onClick={handleClose}>
            Cancel
          </Button>
          <Button onClick={handleApply} disabled={!selectedStyleId}>
            Apply Style
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

