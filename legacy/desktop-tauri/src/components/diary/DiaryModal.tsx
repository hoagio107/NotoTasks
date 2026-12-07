import React, { useEffect, useRef, useState } from 'react';
import { NotoEditor, type EditorReadyInstance } from '@notoplus/editor';
import { IconX } from '@tabler/icons-react';
import { useShallow } from 'zustand/react/shallow';
import { db, type DiaryMetadata, type DiaryLocation } from '@/api/db';
import { useDesktopLocaleStore } from '@/i18n';
import { useDiaryStore } from '@/stores/useDiaryStore';
import { useNotesStore } from '@/stores/useNotesStore';
import { appCustomBlocks } from '../editor/blocks';
import { Button } from '../ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '../ui/dialog';
import { Input } from '../ui/input';
import { DiaryMetadataToolbar } from './DiaryMetadataToolbar';

type JSONContent = unknown[];

interface DiaryFormValues {
  title: string;
  emotion: string;
  weather: string;
  location: string | DiaryLocation | undefined;
  tags: string[];
  date: Date;
}

function toDiaryFormValues(diary?: DiaryMetadata): DiaryFormValues {
  if (!diary) {
    return {
      title: '',
      emotion: '',
      weather: '',
      location: undefined,
      tags: [],
      date: new Date(),
    };
  }
  return {
    title: diary.title || '',
    emotion: diary.emotion || '',
    weather: diary.weather || '',
    location: diary.location,
    tags: diary.tags ?? [],
    date: diary.createdAt ? new Date(diary.createdAt) : new Date(),
  };
}

async function fetchDiaryRecord(diaryId: string) {
  const cached = useDiaryStore.getState().diaries.find((d) => d.id === diaryId);
  const diary = cached ?? (await db.getDiaryIndex()).diaries.find((d) => d.id === diaryId);
  const dbContent = await db.getDiaryContent(diaryId);
  return {
    values: toDiaryFormValues(diary),
    normalizedContent: Array.isArray(dbContent) ? (dbContent as JSONContent) : undefined,
  };
}

export function DiaryModal() {
  const { isModalOpen, closeModal, editingDiaryId, createDiary, updateDiary } = useDiaryStore(
    useShallow((s) => ({
      isModalOpen: s.isModalOpen,
      closeModal: s.closeModal,
      editingDiaryId: s.editingDiaryId,
      createDiary: s.createDiary,
      updateDiary: s.updateDiary,
    })),
  );
  const isDarkMode = useNotesStore((s) => s.isDarkMode);
  const locale = useDesktopLocaleStore((s) => s.locale);

  const [title, setTitle] = useState('');
  const [emotion, setEmotion] = useState('');
  const [weather, setWeather] = useState('');
  const [location, setLocation] = useState<string | DiaryLocation | undefined>(undefined);
  const [tags, setTags] = useState<string[]>([]);
  const [tagInput, setTagInput] = useState('');
  const [date, setDate] = useState<Date>(() => new Date());
  const [initialContent, setInitialContent] = useState<JSONContent | undefined>(undefined);
  const [content, setContent] = useState<JSONContent | undefined>(undefined);
  const [isLoadingContent, setIsLoadingContent] = useState(false);
  const [isSaving, setIsSaving] = useState(false);
  const editorRef = useRef<EditorReadyInstance | null>(null);

  useEffect(() => {
    if (!isModalOpen) return;

    let isCancelled = false;

    const applyValues = (values: DiaryFormValues, nextContent?: JSONContent) => {
      setTitle(values.title);
      setEmotion(values.emotion);
      setWeather(values.weather);
      setLocation(values.location);
      setTags(values.tags);
      setTagInput('');
      setDate(values.date);
      setInitialContent(nextContent);
      setContent(nextContent);
    };

    if (!editingDiaryId) {
      applyValues(toDiaryFormValues(), undefined);
      setIsLoadingContent(false);
      return;
    }

    setIsLoadingContent(true);
    const loadDiaryEntry = async () => {
      try {
        const { values, normalizedContent } = await fetchDiaryRecord(editingDiaryId);
        if (!isCancelled) {
          applyValues(values, normalizedContent);
        }
      } catch (err) {
        console.warn('[DiaryModal] Failed to load diary entry:', err);
      } finally {
        if (!isCancelled) {
          setIsLoadingContent(false);
        }
      }
    };

    void loadDiaryEntry();
    return () => {
      isCancelled = true;
    };
  }, [isModalOpen, editingDiaryId]);

  const handleSave = async () => {
    setIsSaving(true);
    try {
      editorRef.current?.flushPendingChanges?.();
      const latestDocument = (editorRef.current?.document as JSONContent | undefined) ?? content;
      const finalTags = [...tags];
      const trimmedTag = tagInput.trim().replace(/^#+/, '');
      if (trimmedTag && !finalTags.includes(trimmedTag)) {
        finalTags.push(trimmedTag);
      }

      const metadata = {
        title,
        emotion,
        weather,
        location,
        tags: finalTags,
        createdAt: date.getTime(),
      };
      if (editingDiaryId) {
        await updateDiary(editingDiaryId, metadata, latestDocument);
      } else {
        await createDiary(metadata, latestDocument);
      }
      closeModal();
    } catch (err) {
      console.warn('[DiaryModal] Failed to save diary entry:', err);
    } finally {
      setIsSaving(false);
    }
  };

  const addTag = () => {
    const newTag = tagInput.trim().replace(/^#+/, '');
    if (newTag && !tags.includes(newTag)) {
      setTags([...tags, newTag]);
    }
    setTagInput('');
  };

  const removeTag = (tag: string) => {
    setTags(tags.filter((t) => t !== tag));
  };

  return (
    <Dialog open={isModalOpen} onOpenChange={(open) => !open && closeModal()}>
      <DialogContent className="sm:max-w-[700px] h-full md:h-auto md:max-h-[85vh] flex flex-col overflow-hidden">
        <DialogHeader>
          <DialogTitle>{editingDiaryId ? 'Edit Post' : 'Create Post'}</DialogTitle>
          <DialogDescription className="sr-only">
            {editingDiaryId ? 'Edit your diary entry' : 'Create a new diary entry'}
          </DialogDescription>
        </DialogHeader>

        <div className="flex-1 flex flex-col overflow-y-auto py-2 [&::-webkit-scrollbar]:hidden [-ms-overflow-style:none] [scrollbar-width:none]">
          <div className="flex-1 flex flex-col min-h-52 relative mt-2">
            <Input
              type="text"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              placeholder="Title (optional)"
              className="w-full bg-transparent border-none shadow-none focus-visible:ring-0 !text-[20px] font-bold placeholder:text-muted-foreground/50 pb-4 px-0 rounded-none h-auto"
              maxLength={120}
            />

            <div className="flex-1 min-h-40 mt-2 prose prose-neutral dark:prose-invert max-w-full [&_.bn-editor]:!px-0">
              {isLoadingContent ? (
                <div className="flex items-center justify-center h-full w-full">
                  <span className="text-muted-foreground">Loading content...</span>
                </div>
              ) : (
                <NotoEditor
                  key={editingDiaryId || 'new-diary'}
                  id={editingDiaryId || 'new-diary'}
                  initialContent={initialContent}
                  locale={locale}
                  onChange={setContent}
                  onEditorReady={(editor) => {
                    editorRef.current = editor;
                  }}
                  isDarkMode={isDarkMode}
                  customBlocks={appCustomBlocks}
                />
              )}
            </div>
          </div>

          {tags.length > 0 && (
            <div className="py-2 flex items-center gap-2 flex-wrap shrink-0">
              {tags.map((t) => (
                <span
                  key={t}
                  className="flex items-center gap-1 px-2.5 py-1 bg-primary/10 text-primary rounded-md text-xs font-semibold"
                >
                  #{t}
                  <button
                    type="button"
                    onClick={() => removeTag(t)}
                    className="active:scale-95 hover:text-primary/70"
                  >
                    <IconX size="12" />
                  </button>
                </span>
              ))}
            </div>
          )}

          <DiaryMetadataToolbar
            date={date}
            onDateChange={setDate}
            emotion={emotion}
            onEmotionChange={setEmotion}
            weather={weather}
            onWeatherChange={setWeather}
            location={location}
            onLocationChange={setLocation}
            tagInput={tagInput}
            onTagInputChange={setTagInput}
            onAddTag={addTag}
          />
        </div>

        <DialogFooter>
          <Button
            className="w-full"
            variant="default"
            onClick={() => void handleSave()}
            disabled={isSaving}
          >
            {isSaving ? 'Saving...' : 'Post'}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
