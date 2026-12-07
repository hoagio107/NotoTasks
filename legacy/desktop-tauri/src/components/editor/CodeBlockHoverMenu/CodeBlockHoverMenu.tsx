import React, { useEffect, useState, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Copy, MoreHorizontal, Type, Hash } from 'lucide-react';
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { Button } from '@/components/ui/button';
import { useMountedZIndex } from '@/components/ui/z-index-context';

interface CodeBlockEditorLike {
  getBlock: (id: string) => {
    type?: string;
    props: Record<string, unknown>;
    content?: Array<{ type?: string; text?: string }>;
  } | undefined;
  updateBlock: (id: string, update: { props?: Record<string, unknown>; content?: unknown }) => void;
}

export function CodeBlockHoverMenu({ editor }: { editor: unknown }) {
  const typedEditor = editor as CodeBlockEditorLike | null;
  const [hoveredBlockId, setHoveredBlockId] = useState<string | null>(null);
  const [position, setPosition] = useState({ top: 0, left: 0, right: 0 });
  const [isMenuOpen, setIsMenuOpen] = useState(false);
  const [isMounted, setIsMounted] = useState(false);
  const zIndex = useMountedZIndex('popover');
  
  useEffect(() => {
    setIsMounted(true);
  }, []);
  
  // Track if mouse is over the menu itself to prevent closing
  const menuRef = useRef<HTMLDivElement>(null);
  
  useEffect(() => {
    if (!editor) return;
    
    const handleMouseMove = (e: MouseEvent) => {
      // If we are currently interacting with the menu, don't close it
      if (isMenuOpen) return;
      
      const target = e.target as HTMLElement;
      
      // Check if hovering over the menu
      if (menuRef.current?.contains(target)) {
        return;
      }
      
      const codeBlock = target.closest('.bn-block-content[data-content-type="codeBlock"]');
      
      if (codeBlock) {
        // Find the block ID
        // In BlockNote, the parent .bn-block has data-id
        const bnBlock = codeBlock.closest('.bn-block') as HTMLElement;
        const blockId = bnBlock?.getAttribute('data-id');
        
        if (blockId) {
          const rect = codeBlock.getBoundingClientRect();
          setHoveredBlockId(blockId);
          // Position it at the top right of the code block
          // Editor might be scrollable, so we use fixed positioning relative to viewport
          setPosition({
            top: rect.top + 8,
            left: 0,
            right: window.innerWidth - rect.right + 8
          });
        }
      } else {
        setHoveredBlockId(null);
      }
    };
    
    document.addEventListener('mousemove', handleMouseMove);
    return () => {
      document.removeEventListener('mousemove', handleMouseMove);
    };
  }, [editor, isMenuOpen, isMounted]);

  if (!isMounted || !hoveredBlockId || !typedEditor) return null;
  
  const block = typedEditor.getBlock(hoveredBlockId);
  if (block?.type !== 'codeBlock') return null;
  
  const language = (block.props.language as string) || 'text';
  const showLineNumbers = (block.props.showLineNumbers as string) || 'false';
  
  const handleLanguageChange = (newLang: string) => {
    typedEditor.updateBlock(hoveredBlockId, { props: { language: newLang } });
  };
  
  const handleCopy = () => {
    let text = "";
    if (Array.isArray(block.content)) {
      text = block.content.map((c) => c.type === "text" ? (c.text ?? "") : "").join("");
    }
    navigator.clipboard.writeText(text);
  };
  
  const handleFormat = async () => {
    let text = "";
    if (Array.isArray(block.content)) {
      text = block.content.map((c) => c.type === "text" ? (c.text ?? "") : "").join("");
    }
    
    if (!text.trim()) return;
    
    try {
      const prettier = await import('prettier/standalone');
      const parserBabel = await import('prettier/plugins/babel');
      const parserHtml = await import('prettier/plugins/html');
      const parserCss = await import('prettier/plugins/postcss');
      const parserMarkdown = await import('prettier/plugins/markdown');
      const parserEstree = await import('prettier/plugins/estree');
      
      let parser = "babel";
      const plugins = [parserBabel, parserHtml, parserCss, parserMarkdown, parserEstree];
      
      if (['html', 'xml'].includes(language)) parser = "html";
      else if (['css', 'scss', 'less'].includes(language)) parser = "css";
      else if (['markdown', 'md'].includes(language)) parser = "markdown";
      else if (['json'].includes(language)) parser = "babel";
      else if (['typescript', 'ts', 'tsx'].includes(language)) parser = "typescript";
      
      const formatted = await prettier.format(text, {
        parser,
        plugins,
      });
      
      typedEditor.updateBlock(hoveredBlockId, {
        content: formatted
      });
    } catch (e) {
      console.error("Format failed:", e);
    }
  };
  
  const toggleLineNumbers = () => {
    typedEditor.updateBlock(hoveredBlockId, {
      props: { showLineNumbers: showLineNumbers === 'true' ? 'false' : 'true' }
    });
  };

  const menuContent = (
    <div 
      ref={menuRef}
      className="fixed flex items-center gap-1 p-1 bg-popover text-popover-foreground border rounded-md shadow-sm transition-opacity"
      style={{
        top: `${position.top}px`,
        right: `${position.right}px`,
        zIndex
      }}
      onMouseEnter={() => setIsMenuOpen(true)}
      onMouseLeave={() => {
        setIsMenuOpen(false);
        setHoveredBlockId(null);
      }}
    >
      <Select value={language} onValueChange={handleLanguageChange}>
        <SelectTrigger className="h-7 px-2 text-xs border-0 bg-transparent shadow-none focus:ring-0 hover:bg-accent hover:text-accent-foreground active:bg-accent/90 data-[state=open]:bg-accent/50">
          <SelectValue placeholder="Language" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="text">Plain Text</SelectItem>
          <SelectItem value="javascript">JavaScript</SelectItem>
          <SelectItem value="typescript">TypeScript</SelectItem>
          <SelectItem value="html">HTML</SelectItem>
          <SelectItem value="css">CSS</SelectItem>
          <SelectItem value="json">JSON</SelectItem>
          <SelectItem value="markdown">Markdown</SelectItem>
          <SelectItem value="python">Python</SelectItem>
          <SelectItem value="gherkin">Gherkin</SelectItem>
        </SelectContent>
      </Select>
      
      <div className="w-px h-4 bg-border mx-1" />
      
      <Button variant="ghost" size="icon" className="h-7 w-7 hover:bg-accent hover:text-accent-foreground active:bg-accent/90 data-[state=open]:bg-accent/50" onClick={handleCopy} title="Copy Code">
        <Copy className="h-3.5 w-3.5" />
      </Button>
      
      <DropdownMenu onOpenChange={setIsMenuOpen}>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" size="icon" className="h-7 w-7 hover:bg-accent hover:text-accent-foreground active:bg-accent/90 data-[state=open]:bg-accent/50">
            <MoreHorizontal className="h-3.5 w-3.5" />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="w-52">
          <DropdownMenuItem onClick={handleFormat}>
            <Type className="mr-2 h-4 w-4" />
            <span>Format Code</span>
          </DropdownMenuItem>
          <DropdownMenuItem onClick={toggleLineNumbers}>
            <Hash className="mr-2 h-4 w-4" />
            <span>{showLineNumbers === 'true' ? 'Hide' : 'Show'} Line Numbers</span>
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
  
  return createPortal(menuContent, document.body);
}
