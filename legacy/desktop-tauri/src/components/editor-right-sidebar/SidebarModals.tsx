import { IconBarcode, IconFolder, IconLanguage, IconQrcode } from '@tabler/icons-react';
import { useShallow } from 'zustand/react/shallow';
import { toast } from 'sonner';
import { useNotesStore } from '@/stores/useNotesStore';
import { useSidebarModalsStore } from '@/stores/useSidebarModalsStore';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogFooter, DialogTitle } from '@/components/ui/dialog';
import { Flex } from '@/components/ui/Flex';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Text } from '@/components/ui/Text';

interface LegacyEditorChain {
  focus: () => {
    insertContent: (html: string) => { run: () => void };
    insertContentAt: (range: { from: number; to: number }, text: string) => { run: () => void };
  };
}

interface LegacyEditorInstance {
  chain: () => LegacyEditorChain;
  state: {
    selection: { from: number; to: number };
    doc: { textBetween: (from: number, to: number, separator: string) => string };
  };
}

const CASE_TRANSFORMS = [
  { label: 'UPPERCASE', desc: 'Convert to uppercase', fn: 'uppercase' },
  { label: 'lowercase', desc: 'Convert to lowercase', fn: 'lowercase' },
  { label: 'Title Case', desc: 'Capitalize each word', fn: 'titlecase' },
] as const;

export function SidebarModals({ editor }: { editor?: LegacyEditorInstance | null }) {
  const {
    isMoveModalOpen,
    closeMoveModal,
    selectedNotebookId,
    setSelectedNotebookId,
    noteToMoveId,
    isQrModalOpen,
    closeQrModal,
    qrInput,
    setQrInput,
    isBarcodeModalOpen,
    closeBarcodeModal,
    barcodeInput,
    setBarcodeInput,
    barcodeFormat,
    setBarcodeFormat,
    isChangeCaseModalOpen,
    closeChangeCaseModal,
  } = useSidebarModalsStore(
    useShallow((s) => ({
      isMoveModalOpen: s.isMoveModalOpen,
      closeMoveModal: s.closeMoveModal,
      selectedNotebookId: s.selectedNotebookId,
      setSelectedNotebookId: s.setSelectedNotebookId,
      noteToMoveId: s.noteToMoveId,
      isQrModalOpen: s.isQrModalOpen,
      closeQrModal: s.closeQrModal,
      qrInput: s.qrInput,
      setQrInput: s.setQrInput,
      isBarcodeModalOpen: s.isBarcodeModalOpen,
      closeBarcodeModal: s.closeBarcodeModal,
      barcodeInput: s.barcodeInput,
      setBarcodeInput: s.setBarcodeInput,
      barcodeFormat: s.barcodeFormat,
      setBarcodeFormat: s.setBarcodeFormat,
      isChangeCaseModalOpen: s.isChangeCaseModalOpen,
      closeChangeCaseModal: s.closeChangeCaseModal,
    })),
  );

  const index = useNotesStore((s) => s.index);
  const moveNoteToFolder = useNotesStore((s) => s.moveNoteToFolder);
  const loadFolderTree = useNotesStore((s) => s.loadFolderTree);

  const confirmMove = async () => {
    if (noteToMoveId && selectedNotebookId) {
      await moveNoteToFolder(noteToMoveId, selectedNotebookId);
      await loadFolderTree();
      toast.success('Document moved');
      closeMoveModal();
    }
  };

  const confirmQr = () => {
    if (qrInput && editor) {
      editor.chain().focus().insertContent(`<Box data-type="qrcode" data-value="${qrInput}"></Box>`).run();
      closeQrModal();
    }
  };

  const confirmBarcode = () => {
    if (barcodeInput && editor) {
      editor
        .chain()
        .focus()
        .insertContent(`<Box data-type="barcode" data-value="${barcodeInput}" data-format="${barcodeFormat}"></Box>`)
        .run();
      closeBarcodeModal();
    }
  };

  const applyCaseTransform = (fn: (typeof CASE_TRANSFORMS)[number]['fn']) => {
    if (!editor) return;
    const { from, to } = editor.state.selection;
    if (from === to) return;
    const text = editor.state.doc.textBetween(from, to, ' ');
    let newText = text;
    if (fn === 'uppercase') newText = text.toUpperCase();
    if (fn === 'lowercase') newText = text.toLowerCase();
    if (fn === 'titlecase') {
      newText = text.replace(/\w\S*/g, (txt: string) => txt.charAt(0).toUpperCase() + txt.slice(1).toLowerCase());
    }

    editor.chain().focus().insertContentAt({ from, to }, newText).run();
    closeChangeCaseModal();
  };

  return (
    <>
      <Dialog
        open={isMoveModalOpen}
        onOpenChange={(nextOpen) => {
          if (!nextOpen) closeMoveModal();
        }}
      >
        <DialogContent className="max-w-md border">
          <Flex align="center" justify="between" className="mb-4">
            <Flex align="center" gap="md">
              <IconFolder strokeWidth={1.5} className="w-6 h-6" />
              <DialogTitle className="text-lg font-semibold m-0">Move to Notebook</DialogTitle>
            </Flex>
          </Flex>
          <Flex direction="col" gap="md" className="mb-6">
            <Text size="xs" variant="muted" weight="medium">
              Select Notebook
            </Text>
            <Select value={selectedNotebookId} onValueChange={setSelectedNotebookId}>
              <SelectTrigger className="w-full">
                <SelectValue placeholder="Select Notebook" />
              </SelectTrigger>
              <SelectContent>
                {index?.notebooks?.map((nb) => (
                  <SelectItem key={nb.id} value={nb.id}>
                    {nb.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </Flex>
          <DialogFooter className="flex space-x-2">
            <Button variant="outline" className="flex-1" onClick={closeMoveModal}>
              Cancel
            </Button>
            <Button
              className="flex-1 bg-background text-white hover:bg-background/90 active:scale-95"
              onClick={() => void confirmMove()}
            >
              Move
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <Dialog
        open={isQrModalOpen}
        onOpenChange={(nextOpen) => {
          if (!nextOpen) closeQrModal();
        }}
      >
        <DialogContent className="max-w-md border">
          <Flex align="center" justify="between" className="mb-4">
            <Flex align="center" gap="md">
              <IconQrcode strokeWidth={1.5} className="w-6 h-6" />
              <DialogTitle className="text-lg font-semibold m-0">Insert QR Code</DialogTitle>
            </Flex>
          </Flex>
          <Flex direction="col" gap="md" className="mb-6">
            <Text size="xs" variant="muted" weight="medium">
              URL or Text
            </Text>
            <Input
              type="text"
              placeholder="https://example.com"
              value={qrInput}
              onChange={(e) => setQrInput(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') confirmQr();
              }}
            />
          </Flex>
          <DialogFooter className="flex space-x-2">
            <Button variant="outline" className="flex-1" onClick={closeQrModal}>
              Cancel
            </Button>
            <Button
              className="flex-1 bg-background text-white hover:bg-background/90 active:scale-95"
              onClick={confirmQr}
            >
              Insert
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <Dialog
        open={isBarcodeModalOpen}
        onOpenChange={(nextOpen) => {
          if (!nextOpen) closeBarcodeModal();
        }}
      >
        <DialogContent className="max-w-md border">
          <Flex align="center" justify="between" className="mb-4">
            <Flex align="center" gap="md">
              <IconBarcode strokeWidth={1.5} className="w-6 h-6 text-warning-primary" />
              <DialogTitle className="text-lg font-semibold m-0">Insert Barcode</DialogTitle>
            </Flex>
          </Flex>
          <Flex direction="col" gap="md" className="mb-4">
            <Text size="xs" variant="muted" weight="medium">
              Barcode Value
            </Text>
            <Input
              type="text"
              placeholder="123456789012"
              value={barcodeInput}
              onChange={(e) => setBarcodeInput(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') confirmBarcode();
              }}
            />
          </Flex>
          <Flex direction="col" gap="md" className="mb-6">
            <Text size="xs" variant="muted" weight="medium">
              Format
            </Text>
            <Select value={barcodeFormat} onValueChange={setBarcodeFormat}>
              <SelectTrigger className="w-full">
                <SelectValue placeholder="Format" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="CODE128">CODE128 (general)</SelectItem>
                <SelectItem value="EAN13">EAN-13 (product)</SelectItem>
                <SelectItem value="EAN8">EAN-8</SelectItem>
                <SelectItem value="UPC">UPC-A</SelectItem>
                <SelectItem value="ITF14">ITF-14</SelectItem>
              </SelectContent>
            </Select>
          </Flex>
          <DialogFooter className="flex space-x-2">
            <Button variant="outline" className="flex-1" onClick={closeBarcodeModal}>
              Cancel
            </Button>
            <Button
              className="flex-1 bg-warning-solid text-white hover:bg-warning-solid/90 active:scale-95"
              onClick={confirmBarcode}
            >
              Insert
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <Dialog
        open={isChangeCaseModalOpen}
        onOpenChange={(nextOpen) => {
          if (!nextOpen) closeChangeCaseModal();
        }}
      >
        <DialogContent className="max-w-md border">
          <Flex align="center" justify="between" className="mb-4">
            <Flex align="center" gap="md">
              <IconLanguage className="w-6 h-6" />
              <DialogTitle className="text-lg font-semibold m-0">Change Case</DialogTitle>
            </Flex>
          </Flex>
          <Text size="xs" variant="muted" className="mb-4">
            Transform selected text case:
          </Text>
          <Flex direction="col" gap="xs">
            {CASE_TRANSFORMS.map((c) => (
              <Button
                key={c.fn}
                variant="ghost"
                className="w-full flex items-center justify-between px-4 py-3 rounded-lg text-left border border-transparent hover:bg-muted h-auto active:scale-95"
                onClick={() => applyCaseTransform(c.fn)}
              >
                <Text size="sm" variant="muted" weight="medium">
                  {c.label}
                </Text>
                <Text size="xs" variant="muted" className="opacity-60">
                  {c.desc}
                </Text>
              </Button>
            ))}
          </Flex>
        </DialogContent>
      </Dialog>
    </>
  );
}
