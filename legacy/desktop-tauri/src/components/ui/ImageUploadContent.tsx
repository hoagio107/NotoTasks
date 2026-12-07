import { Upload, Folder } from 'lucide-react';
import React, { useState, useRef, useEffect } from 'react';
import { Button } from './button';
import { Input } from './input';
import { Label } from './label';

export interface ImageUploadContentProps {
  onSelect: (url: string, name?: string, size?: number) => void;
  onCancel?: () => void;
  isOpen?: boolean;
}

export function ImageUploadContent({ onSelect, onCancel: _onCancel, isOpen = true }: ImageUploadContentProps) {
  const [activeTab, setActiveTab] = useState("Upload");

  // Reset state when opened
  useEffect(() => {
    if (isOpen) {
      setActiveTab("Upload");
    }
  }, [isOpen]);

  return (
    <div className="flex flex-col gap-2 w-full max-w-full">
      <div className="bg-muted text-muted-foreground inline-flex h-9 w-full items-center justify-center rounded-lg" style={{ padding: '3px' }}>
        {["Upload", "Link", "Library"].map(tab => (
          <button
            key={tab}
            type="button"
            onClick={() => setActiveTab(tab)}
            className={`inline-flex flex-1 items-center justify-center whitespace-nowrap rounded-md px-3 py-1 text-sm font-medium transition-all ${
              activeTab === tab
                ? 'bg-background text-foreground shadow-sm'
                : 'hover:bg-background/50 hover:text-foreground'
            }`}
            style={{ height: 'calc(100% - 1px)' }}
          >
            {tab}
          </button>
        ))}
      </div>

      <div className="pt-2 px-1 pb-1">
        {activeTab === "Upload" && <UploadTab onSelect={onSelect} />}
        {activeTab === "Link" && <LinkTab onSelect={onSelect} />}
        {activeTab === "Library" && <LibraryTab />}
      </div>
    </div>
  );
}

function UploadTab({ onSelect }: { onSelect: (url: string, name?: string, size?: number) => void }) {
  const fileInputRef = useRef<HTMLInputElement>(null);

  const handleFileChange = (e: React.ChangeEvent<HTMLInputElement> | React.DragEvent<HTMLDivElement>) => {
    let file: File | null = null;
    if ('dataTransfer' in e) {
      file = e.dataTransfer.files?.[0] ?? null;
    } else {
      file = (e.target as HTMLInputElement).files?.[0] ?? null;
    }
    if (file === null) return;

    const reader = new FileReader();
    reader.onload = (evt) => {
      if (evt.target?.result) {
        onSelect(evt.target.result as string, file?.name, file?.size);
      }
    };
    reader.readAsDataURL(file);
  };

  return (
    <div className="flex flex-col gap-2">
      <div 
        className="relative group flex flex-col items-center justify-center p-8 border border-dashed border-border/60 rounded-xl bg-transparent hover:bg-muted/50 transition-colors cursor-pointer"
        onDragOver={(e) => { e.preventDefault(); e.stopPropagation(); }}
        onDrop={(e) => {
          e.preventDefault();
          e.stopPropagation();
          handleFileChange(e);
        }}
        onClick={() => fileInputRef.current?.click()}
      >
        <Upload className="w-8 h-8 text-foreground mb-4" strokeWidth={1.5} />
        <p className="text-sm font-medium mb-1">Drag & Drop or Choose file</p>
        <input 
          type="file" 
          ref={fileInputRef}
          className="hidden" 
          onChange={handleFileChange}
          accept="image/*"
        />
      </div>
    </div>
  );
}

function LinkTab({ onSelect }: { onSelect: (url: string, name?: string, size?: number) => void }) {
  const [url, setUrl] = useState('');

  const handleEmbed = (e?: React.FormEvent) => {
    e?.preventDefault();
    if (!url.trim()) return;
    
    let fileName = url.trim().split('/').pop();
    if (!fileName?.includes('.')) fileName = 'Link';
    onSelect(url.trim(), fileName, 0);
  };

  return (
    <div className="flex flex-col justify-center">
      <form onSubmit={handleEmbed} className="flex flex-col gap-3">
        <Label htmlFor="embed-url">Enter Image URL</Label>
        <Input
          id="embed-url"
          type="url"
          value={url}
          onChange={(e) => setUrl(e.target.value)}
          placeholder="https://example.com/image.png"
          autoFocus
        />
        <Button type="submit">Embed Image</Button>
      </form>
    </div>
  );
}

function LibraryTab() {
  return (
    <div className="flex flex-col items-center justify-center p-8 border border-dashed border-border/60 rounded-xl bg-transparent">
      <Folder className="w-8 h-8 text-foreground mb-4" strokeWidth={1.5} />
      <p className="text-sm font-medium">Asset Library coming soon...</p>
    </div>
  );
}
