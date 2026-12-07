import { IconPalette, IconTrash, IconX } from '@tabler/icons-react';
import type React from 'react';
import { useMemo } from 'react';
import { generateId } from '@notoplus/core';
import { useShallow } from 'zustand/react/shallow';
import { toast } from 'sonner';
import { Dialog, DialogContent, DialogTitle } from '@/components/ui/dialog';
import { Flex } from '@/components/ui/Flex';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Surface } from '@/components/ui/surface/Surface';
import { Box } from '@/components/ui/Box';
import { useCustomStyleModalStore } from '@/stores/useCustomStyleModalStore';
import { useNotesStore } from '@/stores/useNotesStore';
import { CustomStyleTextFormat } from './CustomStyleTextFormat';
import { CustomStyleParagraphFormat } from './CustomStyleParagraphFormat';
import { CustomStyleColorFormat } from './CustomStyleColorFormat';

type CustomStyleFormState = ReturnType<typeof useCustomStyleModalStore.getState>['form'];

function buildTypographyPreviewStyles(form: CustomStyleFormState): React.CSSProperties {
  const decorations = [form.underline && 'underline', form.strikethrough && 'line-through']
    .filter(Boolean)
    .join(' ');
  return {
    fontFamily: form.fontFamily || undefined,
    fontSize: form.fontSize ? `${form.fontSize}px` : undefined,
    fontWeight: form.bold ? 'bold' : form.fontWeight || undefined,
    fontStyle: form.italic ? 'italic' : undefined,
    textDecoration: decorations || undefined,
    letterSpacing: form.letterSpacing ? `${form.letterSpacing}px` : undefined,
  };
}

function buildBlockPreviewStyles(form: CustomStyleFormState): React.CSSProperties {
  return {
    color: form.color || undefined,
    backgroundColor: form.background || undefined,
    textAlign: (form.textAlign as React.CSSProperties['textAlign']) || undefined,
    lineHeight: form.lineHeight || undefined,
    marginTop: form.marginTop ? `${form.marginTop}px` : undefined,
    marginBottom: form.marginBottom ? `${form.marginBottom}px` : undefined,
  };
}

export function CustomStyleModal() {
  const { isOpen, closeModal, isEditing, editingStyleId, form, updateForm, resetForm } = useCustomStyleModalStore(
    useShallow((s) => ({
      isOpen: s.isOpen,
      closeModal: s.closeModal,
      isEditing: s.isEditing,
      editingStyleId: s.editingStyleId,
      form: s.form,
      updateForm: s.updateForm,
      resetForm: s.resetForm,
    })),
  );
  const addCustomStyle = useNotesStore((s) => s.addCustomStyle);
  const updateCustomStyle = useNotesStore((s) => s.updateCustomStyle);
  const removeCustomStyle = useNotesStore((s) => s.removeCustomStyle);
  const activeNote = useNotesStore((s) => s.activeNote);

  const previewStyles = useMemo(
    () => ({
      ...buildTypographyPreviewStyles(form),
      ...buildBlockPreviewStyles(form),
    }),
    [form],
  );

  const previewClass = useMemo(() => {
    const classes: string[] = [];
    if (form.code) classes.push('bg-muted font-mono p-4 rounded-md border border-border');
    if (form.quote) classes.push('border-l-4 border-border pl-4 py-2 italic bg-muted/50');
    return classes.join(' ');
  }, [form]);

  const handleSave = () => {
    if (!form.name.trim()) {
      toast.error('Style name is required');
      return;
    }

    const note = activeNote();
    const styleData = {
      ...form,
      id: isEditing && editingStyleId ? editingStyleId : `style-${generateId()}`,
      documentId: form.scope === 'document' && note ? note.id : undefined,
    };

    if (isEditing && editingStyleId) {
      updateCustomStyle(editingStyleId, styleData);
      toast.success('Style updated');
    } else {
      addCustomStyle(styleData);
      toast.success('Style created');
    }

    closeModal();
    resetForm();
  };

  const handleDelete = () => {
    if (isEditing && editingStyleId) {
      removeCustomStyle(editingStyleId);
      toast.success('Style deleted');
      closeModal();
      resetForm();
    }
  };

  return (
    <Dialog
      open={isOpen}
      onOpenChange={(nextOpen) => {
        if (!nextOpen) {
          closeModal();
          resetForm();
        }
      }}
    >
      <DialogContent className="max-w-3xl border overflow-hidden max-h-full flex flex-col">
        {/* Header */}
        <Surface className="p-4 border-border/80 flex-shrink-0" border="default" borderPosition="bottom">
          <Flex align="center" justify="between">
            <Flex align="center" gap="md">
              <IconPalette strokeWidth={1.5} className="w-5 h-5 -primary" />
              <DialogTitle className="text-md font-semibold m-0">
                {isEditing ? 'Edit Custom Style' : 'Create Custom Style'}
              </DialogTitle>
            </Flex>
            <Button variant="ghost" size="icon" className="text-muted-foreground/60" onClick={closeModal}>
              <IconX strokeWidth={1.5} className="w-5 h-5" />
            </Button>
          </Flex>
        </Surface>

        {/* Content */}
        <Box className="flex-1 overflow-y-auto p-6 space-y-8">
          <Flex className="w-full" gap="lg">
            <Flex direction="col" gap="xs" className="flex-1">
              <Label className="text-xs text-muted-foreground">Style Name</Label>
              <Input
                value={form.name}
                onChange={(e) => updateForm({ name: e.target.value })}
                placeholder="e.g. Highlight, Warning Box"
              />
            </Flex>
            <Flex direction="col" gap="xs" className="flex-1">
              <Label className="text-xs text-muted-foreground">Scope</Label>
              <Select value={form.scope} onValueChange={(val) => updateForm({ scope: val })}>
                <SelectTrigger className="w-full">
                  <SelectValue placeholder="Scope" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="global">Global (All Documents)</SelectItem>
                  <SelectItem value="document">This Document Only</SelectItem>
                </SelectContent>
              </Select>
            </Flex>
          </Flex>

          <Flex direction="col" gap="lg" className="w-full">
            <Surface variant="muted" className="p-4 w-full" radius="lg">
              <Text className="text-xs font-semibold uppercase tracking-wider mb-4 text-muted-foreground">
                Text Formatting
              </Text>
              <CustomStyleTextFormat />
            </Surface>

            <Surface variant="muted" className="p-4 w-full" radius="lg">
              <Text className="text-xs font-semibold uppercase tracking-wider mb-4 text-muted-foreground">
                Paragraph & Layout
              </Text>
              <CustomStyleParagraphFormat />
            </Surface>

            <Surface variant="muted" className="p-4 w-full" radius="lg">
              <Text className="text-xs font-semibold uppercase tracking-wider mb-4 text-muted-foreground">Colors</Text>
              <CustomStyleColorFormat />
            </Surface>

            <Surface variant="muted" className="p-4 w-full" radius="lg">
              <Flex align="center" justify="between" className="w-full">
                <Flex direction="col" gap="xs">
                  <Text className="text-sm font-medium">Quick Access</Text>
                  <Text className="text-xs text-muted-foreground">Add to the top toolbar for quick formatting</Text>
                </Flex>
                <Switch
                  checked={form.addQuickAccess}
                  onCheckedChange={(val) => updateForm({ addQuickAccess: val })}
                />
              </Flex>
            </Surface>
          </Flex>

          <Box className="space-y-2 mt-4">
            <Label className="text-xs text-muted-foreground">Preview</Label>
            <Surface
              className="p-8 min-h-32 flex items-center justify-center border-dashed"
              radius="lg"
              border="default"
            >
              <Box style={previewStyles} className={previewClass}>
                {form.quote ? (
                  <Text as="p">The quick brown fox jumps over the lazy dog.</Text>
                ) : form.code ? (
                  <code>console.log('Hello World');</code>
                ) : (
                  'The quick brown fox jumps over the lazy dog.'
                )}
              </Box>
            </Surface>
          </Box>
        </Box>

        {/* Footer */}
        <Surface className="p-4 border-border/80 flex-shrink-0" border="default" borderPosition="top">
          <Flex align="center" justify="between">
            {isEditing ? (
              <Button
                variant="ghost"
                className="text-destructive hover:text-destructive hover:bg-destructive/10 active:scale-95"
                onClick={handleDelete}
              >
                <IconTrash strokeWidth={1.5} className="w-4 h-4 mr-2" />
                Delete Style
              </Button>
            ) : (
              <Box />
            )}
            <Flex gap="sm">
              <Button variant="outline" onClick={closeModal}>
                Cancel
              </Button>
              <Button className="bg-background text-white hover:bg-background/90 active:scale-95" onClick={handleSave}>
                {isEditing ? 'Save Changes' : 'Create Style'}
              </Button>
            </Flex>
          </Flex>
        </Surface>
      </DialogContent>
    </Dialog>
  );
}
