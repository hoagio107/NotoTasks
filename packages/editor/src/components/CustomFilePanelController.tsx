/**
 * CustomFilePanelController
 *
 * Drop-in replacement for BlockNote's built-in FilePanelController.
 *
 * Problem: The vendor FilePanelExtension calls closeMenu() on every editor
 * transaction (onChange, onSelectionChange). This means any UI interaction
 * that triggers a meta-transaction (hover, SideMenu updates, etc.) immediately
 * closes the file panel.
 *
 * Solution: We "pin" the blockId in local state. The pinned ID is only set when
 * the extension opens the panel, and only cleared when the user explicitly
 * dismisses (Escape key or outside-click). All automatic closeMenu() calls from
 * the extension are ignored.
 */
import { useEffect, useState } from 'react';
import { FilePanelExtension } from '@blocknote/core/extensions';
import { flip, offset } from '@floating-ui/react';
import { useBlockNoteEditor, useExtension, useExtensionState } from '@blocknote/react';
import { BlockPopover } from '@blocknote/react/components/Popovers/BlockPopover.js';
import { CustomFilePanel } from './CustomFilePanel.js';

interface CustomFilePanelControllerProps {
  uploadURL?: (url: string) => Promise<string>;
}

export function CustomFilePanelController({ uploadURL }: CustomFilePanelControllerProps) {
  const editor = useBlockNoteEditor(); // Using default generic types
  const filePanelExt = useExtension(FilePanelExtension);

  // rawBlockId: the "truth" from the extension (can be killed anytime)
  const rawBlockId = useExtensionState(FilePanelExtension);

  // pinnedBlockId: our local locked version — only we decide when it clears
  const [pinnedBlockId, setPinnedBlockId] = useState<string | undefined>(undefined);
  // When the extension *opens* the panel (rawBlockId becomes a real string),
  // latch it into our pinned state. Ignore when it goes undefined.
  useEffect(() => {
    if (rawBlockId !== undefined) {
      setPinnedBlockId(rawBlockId);
    }
    // We intentionally ignore rawBlockId === undefined here.
    // Clearing is only done via our own dismiss handler below.
  }, [rawBlockId]);

  const handleClose = () => {
    setPinnedBlockId(undefined);
    filePanelExt.closeMenu();
  };

  const floatingUIOptions = {
    useFloatingOptions: {
      open: !!pinnedBlockId,
      onOpenChange: (open: boolean, _event: Event | undefined, reason: string | undefined) => {
        if (!open) {
          handleClose();
        }
        if (reason === 'escape-key') {
          editor.focus();
        }
      },
      middleware: [offset(10), flip()],
    },
    focusManagerProps: {
      disabled: true as const,
    },
    useDismissProps: {
      escapeKey: true,
      outsidePress: true,
    },
    elementProps: {
      style: { zIndex: 90 },
    },
  };

  return (
    <BlockPopover
      blockId={pinnedBlockId}
      {...floatingUIOptions}
    >
      {pinnedBlockId && <CustomFilePanel blockId={pinnedBlockId} uploadURL={uploadURL} onClose={handleClose} />}
    </BlockPopover>
  );
}
