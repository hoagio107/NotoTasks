import React, { useEffect } from 'react';
import { IconAlertCircle, IconCheck, IconCloudUpload } from '@tabler/icons-react';
import { AnimatePresence, motion } from 'framer-motion';
import { NOTIFICATION_DISPLAY_MS } from '@/constants/timeout';
import { useNotesStore } from '@/stores/useNotesStore';
import { Text } from '../ui/Text';

const SLOW_SAVE_INDICATOR_MS = 1400;

export function EditorSaveStatusIndicator() {
  const saveStatus = useNotesStore((state) => state.saveStatus);
  const [visibleMode, setVisibleMode] = React.useState<'hidden' | 'saving' | 'saved' | 'error'>(
    'hidden',
  );

  useEffect(() => {
    if (saveStatus === 'error') {
      setVisibleMode('error');
      return;
    }

    if (saveStatus === 'saving') {
      const slowTimer = setTimeout(() => {
        setVisibleMode('saving');
      }, SLOW_SAVE_INDICATOR_MS);
      return () => clearTimeout(slowTimer);
    }

    if (saveStatus === 'saved') {
      setVisibleMode((prev) => (prev === 'saving' || prev === 'error' ? 'saved' : 'hidden'));
    }
  }, [saveStatus]);

  useEffect(() => {
    if (visibleMode !== 'saved') return;
    const hideTimer = setTimeout(() => setVisibleMode('hidden'), NOTIFICATION_DISPLAY_MS);
    return () => clearTimeout(hideTimer);
  }, [visibleMode]);

  return (
    <AnimatePresence>
      {visibleMode !== 'hidden' && (
        <motion.div
          initial={{ opacity: 0, y: 8 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: 8 }}
          className="absolute bottom-6 left-1/2 -translate-x-1/2 flex items-center gap-2 px-3 py-1.5 bg-background/90 backdrop-blur-sm border border-border rounded-full shadow-sm z-50 pointer-events-none"
        >
          {visibleMode === 'saving' && (
            <>
              <IconCloudUpload size="14" className="animate-pulse" />
              <Text className="text-xs text-muted-foreground font-medium">Saving...</Text>
            </>
          )}
          {visibleMode === 'saved' && (
            <>
              <IconCheck size="14" className="text-success-primary" />
              <Text className="text-xs text-success-primary font-medium">Saved</Text>
            </>
          )}
          {visibleMode === 'error' && (
            <>
              <IconAlertCircle size="14" className="text-destructive" />
              <Text className="text-xs text-destructive font-medium">Save Failed</Text>
            </>
          )}
        </motion.div>
      )}
    </AnimatePresence>
  );
}

export function EditorStyleOverrides({
  textColor,
  fontStyle,
}: {
  textColor?: string;
  fontStyle: 'default' | 'serif' | 'mono';
}) {
  return (
    <>
      {textColor && (
        <style>{`
          .noto-editor-wrapper {
            --bn-colors-editor-text: ${textColor} !important;
            --bn-colors-side-menu: ${textColor} !important;
          }
          .noto-editor-wrapper textarea,
          .noto-editor-wrapper .text-muted-foreground,
          .noto-editor-wrapper .text-foreground {
            color: ${textColor} !important;
          }
          .bn-editor .bn-block-content,
          .bn-editor h1,
          .bn-editor h2,
          .bn-editor h3,
          .bn-editor p,
          .bn-editor div[data-content-type="checkListItem"],
          .bn-editor div:not([data-content-type="codeBlock"]) > .bn-inline-content {
            color: ${textColor} !important;
          }
          .bn-editor input[type="checkbox"] {
            accent-color: ${textColor} !important;
          }
          .bn-side-menu,
          .bn-side-menu div,
          .bn-side-menu svg {
            color: ${textColor} !important;
          }
          .bn-editor .bn-toggle-button,
          .bn-editor .bn-toggle-button svg,
          .bn-editor .bn-toggle-button path {
            color: ${textColor} !important;
            fill: ${textColor} !important;
          }
          .bn-editor .bn-add-file-button {
            background-color: color-mix(in srgb, ${textColor} 8%, transparent) !important;
            border-color: color-mix(in srgb, ${textColor} 20%, transparent) !important;
          }
          .bn-editor .bn-add-file-button-icon {
            color: ${textColor} !important;
            opacity: 0.8;
          }
          .bn-editor table,
          .bn-editor th,
          .bn-editor td {
            border-color: color-mix(in srgb, ${textColor} 25%, transparent) !important;
          }
          .bn-editor hr {
            border-color: color-mix(in srgb, ${textColor} 40%, transparent) !important;
          }
          .noto-editor-wrapper[data-separator-style="dots"] .bn-editor hr::after {
            color: color-mix(in srgb, ${textColor} 40%, transparent) !important;
          }
          .noto-editor-wrapper[data-separator-style="wave"] .bn-editor hr {
            background: none !important;
            background-color: ${textColor} !important;
            opacity: 0.4;
            mask-image: url("data:image/svg+xml,%3Csvg width='40' height='12' xmlns='http://www.w3.org/2000/svg'%3E%3Cpath d='M0,6 C10,-2 10,14 20,6 C30,-2 30,14 40,6' fill='none' stroke='black' stroke-width='1.5' stroke-linecap='round'/%3E%3C/svg%3E") !important;
            mask-repeat: repeat-x !important;
            mask-position: center !important;
            -webkit-mask-image: url("data:image/svg+xml,%3Csvg width='40' height='12' xmlns='http://www.w3.org/2000/svg'%3E%3Cpath d='M0,6 C10,-2 10,14 20,6 C30,-2 30,14 40,6' fill='none' stroke='black' stroke-width='1.5' stroke-linecap='round'/%3E%3C/svg%3E") !important;
            -webkit-mask-repeat: repeat-x !important;
            -webkit-mask-position: center !important;
          }
          .bn-editor [data-content-type="codeBlock"] > div,
          .bn-editor pre {
            background-color: color-mix(in srgb, ${textColor} 5%, transparent) !important;
          }
        `}</style>
      )}
      {fontStyle !== 'default' && (
        <style>{`
          .bn-editor,
          .bn-editor .bn-block-content,
          .bn-editor h1,
          .bn-editor h2,
          .bn-editor h3,
          .bn-editor p,
          .bn-editor span,
          .bn-editor li {
            font-family: ${
              fontStyle === 'serif'
                ? "'Lora', ui-serif, Georgia, serif"
                : "'JetBrains Mono', ui-monospace, SFMono-Regular, monospace"
            } !important;
          }
        `}</style>
      )}
    </>
  );
}
