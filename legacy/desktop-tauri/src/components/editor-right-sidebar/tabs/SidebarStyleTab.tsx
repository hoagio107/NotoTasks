import { useState } from 'react';
import { Box } from '@/components/ui/Box';
import { useNotesStore } from '@/stores/useNotesStore';
import type { NoteMetadata } from '@/api/db';
import { AllStylesDialog } from './AllStylesDialog';
import {
  findMatchingCustomStyle,
  SidebarColorSection,
  SidebarStylePreviewCard,
} from './SidebarStyleHeaderAndColor';
import {
  SidebarCoverSection,
  SidebarSeparatorAndFontSection,
} from './SidebarStyleSections';

export function SidebarStyleTab() {
  const [isAllStylesOpen, setIsAllStylesOpen] = useState(false);

  const activeNoteId = useNotesStore((state) => state.activeNoteId);
  const activeNote = useNotesStore((state) => state.activeNote());
  const updateNoteCoverImage = useNotesStore((state) => state.updateNoteCoverImage);
  const updateNoteMetadata = useNotesStore((state) => state.updateNoteMetadata);
  const customStyles = useNotesStore((state) => state.customStyles);
  const addCustomStyle = useNotesStore((state) => state.addCustomStyle);

  const isWidePage = activeNote?.isWidePage ?? false;
  const separatorStyle = activeNote?.separatorStyle ?? 'line';
  const matchingStyle = findMatchingCustomStyle(customStyles, activeNote);

  const patchActiveMetadata = (patch: Partial<NoteMetadata>) => {
    if (activeNoteId) {
      updateNoteMetadata(activeNoteId, patch);
    }
  };

  return (
    <Box className="space-y-4">
      <SidebarStylePreviewCard
        activeNote={activeNote}
        matchingStyle={matchingStyle}
        onSaveStyle={async (name) => {
          await addCustomStyle({
            name,
            documentColor: activeNote?.documentColor,
            textColor: activeNote?.textColor,
            fontStyle: activeNote?.fontStyle,
            isWidePage: activeNote?.isWidePage,
            separatorStyle: activeNote?.separatorStyle,
          });
        }}
        onOpenAllStyles={() => setIsAllStylesOpen(true)}
      />

      <AllStylesDialog open={isAllStylesOpen} onOpenChange={setIsAllStylesOpen} />

      <SidebarColorSection
        documentColor={activeNote?.documentColor}
        textColor={activeNote?.textColor}
        onDocumentColorChange={(color) => patchActiveMetadata({ documentColor: color })}
        onTextColorChange={(color) => patchActiveMetadata({ textColor: color })}
      />

      <SidebarCoverSection
        coverImage={activeNote?.coverImage}
        coverHeight={activeNote?.coverHeight}
        onSelectCover={async (url) => {
          if (activeNoteId) await updateNoteCoverImage(activeNoteId, url);
        }}
        onRemoveCover={() => {
          if (activeNoteId) updateNoteCoverImage(activeNoteId, undefined).catch(console.error);
        }}
        onSelectHeight={(height) => patchActiveMetadata({ coverHeight: height })}
      />

      <SidebarSeparatorAndFontSection
        separatorStyle={separatorStyle}
        fontStyle={activeNote?.fontStyle}
        isWidePage={isWidePage}
        onSelectSeparator={(style) => patchActiveMetadata({ separatorStyle: style })}
        onSelectFont={(style) => patchActiveMetadata({ fontStyle: style })}
        onToggleWidePage={() => patchActiveMetadata({ isWidePage: !isWidePage })}
      />
    </Box>
  );
}
