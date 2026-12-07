import type React from 'react';
import { useEffect, useRef, useState } from 'react';
import { Check } from 'lucide-react';
import 'mathlive';
import { Box } from '@/components/ui/Box';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { MATHLIVE_MODAL_CSS } from './mathLiveStyles';

interface MathFieldElement extends HTMLElement {
  value: string;
  mathVirtualKeyboardPolicy: string;
}

const MATH_KEYBOARD_DELAY_MS = 100;
const CHECK_INTERVAL_MS = 50;
const MODAL_BODY_CLASS = 'math-modal-open';

export interface MathBlockRenderProps {
  block: {
    id: string;
    props: {
      formula: string;
      backgroundColor?: string;
      textColor?: string;
      textAlignment?: string;
    };
  };
  editor: {
    isEditable: boolean;
    updateBlock: (...args: never[]) => unknown;
  };
}

function MathFormulaDialog({
  isOpen,
  initialFormula,
  onFormulaChange,
  onSave,
  onCancel,
}: {
  isOpen: boolean;
  initialFormula: string;
  onFormulaChange: (formula: string) => void;
  onSave: () => void;
  onCancel: () => void;
}) {
  const editorMathRef = useRef<MathFieldElement>(null);
  const keyboardContainerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!isOpen) {
      document.body.classList.remove(MODAL_BODY_CLASS);
      if (window.mathVirtualKeyboard) {
        window.mathVirtualKeyboard.hide();
        window.mathVirtualKeyboard.container = document.body;
      }
      return;
    }

    document.body.classList.add(MODAL_BODY_CLASS);
    document.getSelection()?.removeAllRanges();

    let timeoutId: ReturnType<typeof setTimeout> | undefined;
    let cleanupInput: (() => void) | undefined;

    const checkInterval = setInterval(() => {
      const mathField = editorMathRef.current;
      const kbdContainer = keyboardContainerRef.current;
      if (!mathField || !kbdContainer) return;

      clearInterval(checkInterval);
      mathField.mathVirtualKeyboardPolicy = 'manual';
      mathField.value = initialFormula;

      const handleInput = (e: Event) => {
        onFormulaChange((e.target as MathFieldElement).value);
      };
      mathField.addEventListener('input', handleInput);
      cleanupInput = () => mathField.removeEventListener('input', handleInput);

      timeoutId = setTimeout(() => {
        if (window.mathVirtualKeyboard) {
          window.mathVirtualKeyboard.container = kbdContainer;
          window.mathVirtualKeyboard.show();
        }
      }, MATH_KEYBOARD_DELAY_MS);
    }, CHECK_INTERVAL_MS);

    return () => {
      clearInterval(checkInterval);
      if (timeoutId) clearTimeout(timeoutId);
      cleanupInput?.();
      document.body.classList.remove(MODAL_BODY_CLASS);
    };
  }, [isOpen, initialFormula, onFormulaChange]);

  return (
    <Dialog open={isOpen} onOpenChange={(nextOpen) => !nextOpen && onCancel()}>
      <DialogContent
        style={{ width: '90vw', height: '80vh' }}
        className="sm:max-w-4xl lg:max-w-6xl flex flex-col gap-0 p-0 overflow-hidden"
      >
        <DialogHeader className="p-4 border-b shrink-0">
          <DialogTitle>Edit Math Formula</DialogTitle>
          <DialogDescription className="sr-only">
            Edit mathematical formula using the virtual keyboard.
          </DialogDescription>
        </DialogHeader>

        <Box className="p-4 bg-muted/30 shrink-0">
          {/* @ts-expect-error - math-field is a custom web component registered by mathlive */}
          <math-field
            ref={editorMathRef}
            math-virtual-keyboard-policy="manual"
            style={
              {
                width: '100%',
                fontSize: '1.5em',
                background: 'hsl(var(--background))',
                border: '1px solid hsl(var(--border))',
                borderRadius: 'var(--radius)',
                outline: 'none',
                padding: '1rem',
                display: 'block',
                '--primary-color': 'hsl(var(--primary))',
              } as React.CSSProperties
            }
          >
            {/* @ts-expect-error - closing custom math-field element */}
          </math-field>
        </Box>

        <Box
          ref={keyboardContainerRef}
          className="w-full relative flex-grow overflow-hidden rounded-md"
          style={{ minHeight: '280px', transform: 'translateY(0)' } as React.CSSProperties}
        >
          <style>{MATHLIVE_MODAL_CSS}</style>
        </Box>

        <DialogFooter className="m-0 p-4 border-t bg-muted/20 shrink-0 flex items-center justify-end gap-2">
          <Button variant="outline" onClick={onCancel}>
            Cancel
          </Button>
          <Button onClick={onSave} className="flex items-center gap-2">
            <Check className="w-4 h-4" />
            Save Formula
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

export default function MathBlockRenderer({ block, editor }: MathBlockRenderProps) {
  const displayMathRef = useRef<MathFieldElement>(null);
  const [isModalOpen, setIsModalOpen] = useState(false);
  const [tempFormula, setTempFormula] = useState(block.props.formula);

  useEffect(() => {
    const mathField = displayMathRef.current;
    if (mathField && mathField.value !== block.props.formula) {
      mathField.value = block.props.formula;
    }
  }, [block.props.formula]);

  const handleSave = () => {
    const updater = editor as unknown as {
      updateBlock: (target: unknown, update: unknown) => void;
    };
    updater.updateBlock(block, {
      type: 'math',
      props: { formula: tempFormula },
    });
    setIsModalOpen(false);
  };

  const handleCancel = () => {
    setTempFormula(block.props.formula);
    setIsModalOpen(false);
  };

  const alignItems =
    block.props.textAlignment === 'left'
      ? 'flex-start'
      : block.props.textAlignment === 'right'
        ? 'flex-end'
        : 'center';

  const hasDefaultBackground =
    !block.props.backgroundColor || block.props.backgroundColor === 'default';

  return (
    <>
      <Box
        className={`relative group w-full p-1 rounded-md border border-transparent hover:border-border transition-colors flex flex-col cursor-pointer select-none ${hasDefaultBackground ? 'bg-muted/30' : 'bg-transparent'}`}
        style={{ alignItems }}
        contentEditable={false}
        onDoubleClick={() => {
          if (editor.isEditable) {
            setTempFormula(block.props.formula);
            setIsModalOpen(true);
          }
        }}
      >
        {/* @ts-expect-error - math-field is a custom web component registered by mathlive */}
        <math-field
          ref={displayMathRef}
          read-only
          style={
            {
              fontSize: '1.5em',
              background: 'transparent',
              border: 'none',
              outline: 'none',
              padding: '0.25rem 0.5rem',
              display: 'block',
              pointerEvents: 'none',
              textAlign:
                (block.props.textAlignment as React.CSSProperties['textAlign']) || 'center',
              color: 'inherit',
              '--text-color': 'currentcolor',
              '--latex-color': 'currentcolor',
            } as React.CSSProperties
          }
        >
          {/* @ts-expect-error - closing custom math-field element */}
        </math-field>
      </Box>

      <MathFormulaDialog
        isOpen={isModalOpen}
        initialFormula={block.props.formula}
        onFormulaChange={setTempFormula}
        onSave={handleSave}
        onCancel={handleCancel}
      />
    </>
  );
}
