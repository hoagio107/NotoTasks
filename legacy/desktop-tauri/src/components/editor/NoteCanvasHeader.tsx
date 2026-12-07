import { IconArrowsVertical } from '@tabler/icons-react';
import React, { useState, useEffect, useLayoutEffect, useRef, useCallback, type MouseEvent as ReactMouseEvent } from 'react';
import { ImagePicker } from '../ui/image-picker';
import { useNotesStore } from '@/stores/useNotesStore';
import { Box } from '../ui/Box';
import { Text } from '../ui/Text';
import { Flex } from '../ui/Flex';
import { TransparentTextarea } from '../ui/TransparentTextarea';
import { Button } from '../ui/button';

const TITLE_LIVE_SYNC_DEBOUNCE_MS = 280;

export function NoteCanvasHeader() {
  const isReadOnly = useNotesStore(state => state.isReadOnly);
  const updateNoteTitle = useNotesStore(state => state.updateNoteTitle);
  const updateNoteMetadata = useNotesStore(state => state.updateNoteMetadata);
  const note = useNotesStore(state => state.activeNote());
  const updateNoteCoverImage = useNotesStore(state => state.updateNoteCoverImage);
  const [title, setTitle] = useState(note?.title || '');
  const titleInputRef = useRef<HTMLTextAreaElement>(null);

  // Reposition States
  const [isRepositioning, setIsRepositioning] = useState(false);
  const [coverPos, setCoverPos] = useState(note?.coverPosition ?? 50);
  const [isDragging, setIsDragging] = useState(false);
  const dragStartY = useRef(0);
  const dragStartPos = useRef(0);
  const containerRef = useRef<HTMLDivElement>(null);



  const handleRemoveCover = () => {
    if (!note) return;
    updateNoteCoverImage(note.id, undefined).catch(console.error);
  };

  useEffect(() => {
    setTitle(note?.title || '');
    if (note?.coverPosition !== undefined) {
      setCoverPos(note.coverPosition);
    }
  }, [note?.title, note?.coverPosition]);

  const handleMouseDown = (e: ReactMouseEvent<HTMLDivElement>) => {
    if (!isRepositioning) return;
    e.preventDefault();
    setIsDragging(true);
    dragStartY.current = e.clientY;
    dragStartPos.current = coverPos;
  };

  const handleMouseMove = useCallback((e: MouseEvent) => {
    if (!isRepositioning || !isDragging || !containerRef.current) return;
    const deltaY = e.clientY - dragStartY.current;
    const containerHeight = containerRef.current.clientHeight;
    // Calculate percentage change (delta / containerHeight * 100)
    // We reverse it because dragging down means image goes down (lower position percentage)
    const deltaPercent = (deltaY / containerHeight) * 100;
    const newPos = Math.min(100, Math.max(0, dragStartPos.current - deltaPercent));
    setCoverPos(newPos);
  }, [isRepositioning, isDragging]);

  const handleMouseUp = useCallback(() => {
    if (!isRepositioning) return;
    setIsDragging(false);
  }, [isRepositioning]);

  useEffect(() => {
    if (isRepositioning && isDragging) {
      window.addEventListener('mousemove', handleMouseMove);
      window.addEventListener('mouseup', handleMouseUp);
      return () => {
        window.removeEventListener('mousemove', handleMouseMove);
        window.removeEventListener('mouseup', handleMouseUp);
      };
    }
  }, [isRepositioning, isDragging, handleMouseMove, handleMouseUp]);

  const handleSavePosition = () => {
    if (note) {
      updateNoteMetadata(note.id, { coverPosition: coverPos }).catch(console.error);
    }
    setIsRepositioning(false);
  };

  const handleCancelPosition = () => {
    setCoverPos(note?.coverPosition ?? 50);
    setIsRepositioning(false);
  };

  const titleSyncTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const syncTextareaHeight = useCallback(() => {
    const el = titleInputRef.current;
    if (!el) return;
    el.style.height = 'auto';
    el.style.height = `${Math.max(el.scrollHeight, 56)}px`;
  }, []);

  useLayoutEffect(() => {
    syncTextareaHeight();
  }, [title, note?.id, syncTextareaHeight]);

  useEffect(() => {
    const wrapper = titleInputRef.current?.parentElement;
    if (!wrapper || typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(() => syncTextareaHeight());
    observer.observe(wrapper);
    return () => observer.disconnect();
  }, [syncTextareaHeight]);

  useEffect(() => {
    return () => {
      if (titleSyncTimerRef.current) {
        clearTimeout(titleSyncTimerRef.current);
      }
    };
  }, []);

  const handleTitleChange = (e: React.ChangeEvent<HTMLTextAreaElement>) => {
    const nextValue = e.target.value;
    setTitle(nextValue);
    if (note) {
      if (titleSyncTimerRef.current) {
        clearTimeout(titleSyncTimerRef.current);
      }
      const targetId = note.id;
      titleSyncTimerRef.current = setTimeout(() => {
        titleSyncTimerRef.current = null;
        updateNoteTitle(targetId, nextValue).catch(console.error);
      }, TITLE_LIVE_SYNC_DEBOUNCE_MS);
    }
  };

  const handleTitleBlur = () => {
    if (titleSyncTimerRef.current) {
      clearTimeout(titleSyncTimerRef.current);
      titleSyncTimerRef.current = null;
    }
    if (note && title !== note.title) {
      updateNoteTitle(note.id, title).catch(console.error);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === 'Enter') {
      e.preventDefault(); // Prevent newlines in title
      titleInputRef.current?.blur();
    }
  };



  if (!note) return null;

  const getCoverHeightClass = () => {
    switch (note.coverHeight) {
      case 'small': return 'h-32 sm:h-48';
      case 'large': return 'h-64 sm:h-96';
      default: return 'h-48 sm:h-64'; // medium
    }
  };

  return (
    <Box className="w-full px-12 pt-4 pb-2">
      {/* Cover Image */}
      {note.coverImage && (
        <Box 
          ref={containerRef}
          className={`relative w-full ${getCoverHeightClass()} mb-8 group rounded-xl overflow-hidden mt-2 ${isRepositioning ? 'cursor-grab active:cursor-grabbing' : ''}`}
          onMouseDown={handleMouseDown}
        >
          <img 
            src={note.coverImage} 
            alt="Cover" 
            className="w-full h-full object-cover pointer-events-none" 
            style={{ objectPosition: `50% ${coverPos}%` }}
          />
          
          {/* Controls while repositioning */}
          {isRepositioning && (
            <Flex className="absolute top-4 right-4 gap-2 z-10">
              <Button variant="secondary" size="sm" className="active:scale-95 shadow-md hover:bg-secondary/80" onClick={handleSavePosition}>Save Position</Button>
              <Button variant="outline" size="sm" className="active:scale-95 shadow-md bg-background/80 backdrop-blur hover:bg-background" onClick={handleCancelPosition}>Cancel</Button>
            </Flex>
          )}
          
          {isRepositioning && (
            <Box className="absolute inset-0 flex items-center justify-center pointer-events-none">
              <Flex className="bg-background/80 backdrop-blur px-4 py-2 rounded-full shadow-lg" align="center" gap="sm">
                <IconArrowsVertical size="16" className="" />
                <Text size="sm" className="font-medium text-foreground/80">Drag image to reposition</Text>
              </Flex>
            </Box>
          )}

          {/* Normal controls */}
          {!isRepositioning && (
            <Flex className="absolute bottom-4 right-4 opacity-0 group-hover:opacity-100 transition-opacity gap-2 z-10">
              <ImagePicker 
                onSelect={async (url) => {
                  if (note?.id) await updateNoteCoverImage(note.id, url);
                }}
                trigger={
                  <Button variant="secondary" size="sm" className="active:scale-95 shadow-sm hover:bg-secondary/80">Change Cover</Button>
                }
              />
              <Button variant="secondary" size="sm" className="active:scale-95 shadow-sm hover:bg-secondary/80" onClick={() => setIsRepositioning(true)}>Reposition</Button>
              <Button variant="destructive" size="sm" className="active:scale-95 bg-destructive text-destructive-foreground hover:bg-destructive/90 shadow-sm" onClick={handleRemoveCover}>Remove</Button>
            </Flex>
          )}
        </Box>
      )}

      {/* Title Input — Tuned line-height & vertical padding for Vietnamese stacked diacritics */}
      <TransparentTextarea
        ref={titleInputRef}
        value={title}
        onChange={handleTitleChange}
        onBlur={handleTitleBlur}
        onKeyDown={handleKeyDown}
        readOnly={isReadOnly}
        placeholder="Tiêu đề..."
        className="w-full !bg-transparent !text-4xl font-bold !leading-[1.42] tracking-tight resize-none focus:outline-none placeholder:opacity-30 border-none !px-0 !py-1.5 !min-h-[56px] !block overflow-hidden mb-2"
        rows={1}
      />
      
      {/* Separator */}
      <Box className="w-full border-b border-border" />
    </Box>
  );
}
