import { IconTypography, IconDotsVertical, IconCode, IconMathFunction, IconAdjustmentsHorizontal, IconPhoto, IconBarcode, IconPaperclip, IconCreditCard, IconFile, IconTable, IconBrush, IconLayoutGrid, IconChartBar, IconVectorTriangle } from '@tabler/icons-react';

import React from 'react';
import { toast } from 'sonner';
import { Flex } from '@/components/ui/Flex';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';
const DraggableItem = ({ id, label, icon: Icon, onClick, draggable = true }: { id: string; label: string; icon: React.ElementType; onClick?: () => void; draggable?: boolean }) => {
  const insertAtCursor = (type: string) => {
    window.dispatchEvent(new CustomEvent('noto:insert', { detail: { type } }));
  };

  const handleDragStart = (e: React.DragEvent) => {
    if (!draggable) {
      e.preventDefault();
      return;
    }
    let html = '';
    switch (id) {
      case 'text':
        // Wrap in a div to force ProseMirror to drop as a block rather than unwrapping inline
        html = '<div data-node-type="blockContainer"><p>&#8203;</p></div>';
        break;
      case 'pageBreak':
      case 'hr:single':
        html = '<hr>';
        break;
      case 'code':
        html = '<pre><code></code></pre>';
        break;
      case 'table:3:3':
        html = '<table><tbody><tr><td><p></p></td><td><p></p></td><td><p></p></td></tr><tr><td><p></p></td><td><p></p></td><td><p></p></td></tr><tr><td><p></p></td><td><p></p></td><td><p></p></td></tr></tbody></table>';
        break;
      default:
        html = `<p>[${label}]</p>`;
        break;
    }
    if (html) {
      const bnHtml = `<div data-node-type="blockContainer"><div data-node-type="blockGroup" data-list-type="none"><p>&#8203;</p></div></div>`;
      e.dataTransfer.setData('text/html', html);
      e.dataTransfer.setData('blocknote/html', bnHtml);
      e.dataTransfer.setData('text/plain', html); // fallback
      e.dataTransfer.setData('application/noto-insert', id);
      e.dataTransfer.effectAllowed = 'copy';
    }
  };

  return (
    <Flex 
      draggable={draggable} 
      onDragStart={handleDragStart}
      onDragEnd={() => window.dispatchEvent(new Event('noto:refocus'))}
      className={`px-2 py-2 rounded-lg border border-border bg-background shadow-sm hover:bg-accent transition-colors touch-none active:scale-95 items-center justify-between text-muted-foreground hover:text-foreground ${draggable ? 'cursor-grab' : 'cursor-pointer'}`}
      onClick={onClick ?? (() => insertAtCursor(id))}
    >
      <Flex className="gap-2" align="center">
        <Icon className="w-4 h-4" />
        <Text size="sm" className="font-medium">{label}</Text>
      </Flex>
      <IconDotsVertical strokeWidth={1.5} className="w-4 h-4 opacity-50" />
    </Flex>
  );
};

export function SidebarInsertTab() {
  return (
    <Box className="space-y-4">
      <Box className="space-y-4">
        <Text as="h3" className="flex h-8 shrink-0 items-center rounded-md pr-2 text-xs font-semibold text-foreground/90 mb-1">
          Drag and drop
        </Text>

        <Box className="space-y-1 select-none">
          <DraggableItem id="text" label="Text" icon={IconTypography} />
          <DraggableItem id="pageBreak" label="Page Break" icon={IconFile} />
          <DraggableItem id="cardBlock" label="Card" icon={IconCreditCard} />
          <DraggableItem id="file" label="File Attachment" icon={IconPaperclip} />
          <DraggableItem id="image" label="Image" icon={IconPhoto} />
          <DraggableItem id="code" label="Code Block" icon={IconCode} />
          <DraggableItem id="math" label="Math Formula" icon={IconMathFunction} />
          <DraggableItem id="whiteboardBlock" label="Whiteboard" icon={IconBrush} />
          <DraggableItem id="mermaid" label="Mermaid Diagram" icon={IconVectorTriangle} />
          <DraggableItem id="qr" label="QR Code" icon={QrCodeIcon} />
          <DraggableItem id="barcode" label="Barcode" icon={IconBarcode} />
          <DraggableItem id="chart" label="Chart" icon={IconChartBar} />
        </Box>
      </Box>

      {/* Collections */}
      <Box className="space-y-4 pt-4">
        <Text as="h3" className="flex h-8 shrink-0 items-center rounded-md pr-2 text-xs font-semibold text-foreground/90 mb-1">Collections</Text>
        <Box className="space-y-1">
          <DraggableItem id="table:3:3" label="Table" icon={IconTable} />
          <DraggableItem id="gallery" label="Gallery" icon={IconLayoutGrid} draggable={false} onClick={() => toast.info('Tính năng đang được phát triển!')} />
          <DraggableItem id="kanban" label="Kanban" icon={IconAdjustmentsHorizontal} draggable={false} onClick={() => toast.info('Tính năng đang được phát triển!')} />
        </Box>
      </Box>
    </Box>
  );
}

function QrCodeIcon(props: React.SVGProps<SVGSVGElement>) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      width="24"
      height="24"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
      {...props}
    >
      <rect width="5" height="5" x="3" y="3" rx="1" />
      <rect width="5" height="5" x="16" y="3" rx="1" />
      <rect width="5" height="5" x="3" y="16" rx="1" />
      <path d="M21 16h-3a2 2 0 0 0-2 2v3" />
      <path d="M21 21v.01" />
      <path d="M12 7v3a2 2 0 0 1-2 2H7" />
      <path d="M3 12h.01" />
      <path d="M12 3h.01" />
      <path d="M12 16v.01" />
      <path d="M16 12h1" />
      <path d="M21 12v.01" />
      <path d="M12 21v-1" />
    </svg>
  );
}
