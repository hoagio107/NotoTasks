import React, { useState, useCallback, useRef } from 'react';
import { useDictionary, useBlockNoteEditor, type FilePanelProps } from '@blocknote/react';
import { useShadCNComponentsContext } from '@blocknote/shadcn';
import { Upload, Folder } from 'lucide-react';
import { ERROR_TIMEOUT_MS } from '../constants/index.js';

function CustomUploadTab({ blockId, setLoading, onClose }: { blockId: string, setLoading: (loading: boolean) => void, onClose?: () => void }) {
  const [uploadFailed, setUploadFailed] = useState<boolean>(false);
  const dict = useDictionary();
  const editor = useBlockNoteEditor();
  const fileInputRef = useRef<HTMLInputElement>(null);

  const handleFileChange = useCallback(
    (e: React.ChangeEvent<HTMLInputElement> | React.DragEvent<HTMLDivElement>) => {
      let file: File | null = null;
      if ('dataTransfer' in e) {
        file = e.dataTransfer.files?.[0] ?? null;
      } else {
        file = (e.target as HTMLInputElement).files?.[0] ?? null;
      }
      if (file === null) return;

      async function upload(file: File) {
        setLoading(true);
        if (editor.uploadFile !== undefined) {
          try {
            let updateData: Record<string, unknown> | string = await editor.uploadFile(file, blockId);
            if (typeof updateData === "string") {
              updateData = { props: { name: file.name, url: updateData } };
            }
            editor.updateBlock(blockId, updateData);
            onClose?.();
          } catch {
            setUploadFailed(true);
            setTimeout(() => setUploadFailed(false), ERROR_TIMEOUT_MS);
          } finally {
            setLoading(false);
          }
        }
      }
      void upload(file);
    },
    [editor, blockId, setLoading, onClose],
  );

  const block = editor.getBlock(blockId);
  if (!block) return null;
  const spec = editor.schema.blockSpecs[block.type];
  const accept = spec.implementation.meta?.fileBlockAccept?.length
    ? spec.implementation.meta.fileBlockAccept.join(",")
    : "*/*";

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
          accept={accept}
        />
      </div>
      {uploadFailed && (
        <div className="text-xs text-destructive text-center mt-2">
          {dict.file_panel.upload.upload_error}
        </div>
      )}
    </div>
  );
}

function CustomLinkTab({ blockId, uploadURL, setLoading, onClose }: { blockId: string, uploadURL?: (url: string) => Promise<string>, setLoading: (loading: boolean) => void, onClose?: () => void }) {
  const [url, setUrl] = useState('');
  const editor = useBlockNoteEditor();
  const ShadCNComponents = useShadCNComponentsContext();

  const handleEmbed = async (e?: React.FormEvent) => {
    e?.preventDefault();
    if (!url) return;

    setLoading(true);
    try {
      let finalUrl = url;
      if (uploadURL) {
        finalUrl = await uploadURL(url);
      }
      editor.updateBlock(blockId, { props: { url: finalUrl } });
      onClose?.();
    } catch (err) {
      console.error("Failed to embed URL", err);
      editor.updateBlock(blockId, { props: { url } });
      onClose?.();
    } finally {
      setLoading(false);
    }
  };

  if (!ShadCNComponents) return null;

  const block = editor.getBlock(blockId);
  const blockType = block?.type || 'image';

  let titleText = "Enter Image URL";
  let btnText = "Embed Image";
  let placeholder = "https://example.com/image.png";

  if (blockType === 'video') {
    titleText = "Enter Video URL";
    btnText = "Embed Video";
    placeholder = "https://example.com/video.mp4";
  } else if (blockType === 'audio') {
    titleText = "Enter Audio URL";
    btnText = "Embed Audio";
    placeholder = "https://example.com/audio.mp3";
  } else if (blockType === 'file') {
    titleText = "Enter File URL";
    btnText = "Embed File";
    placeholder = "https://example.com/document.pdf";
  }

  return (
    <div className="flex flex-col justify-center">
      <form onSubmit={handleEmbed} className="flex flex-col gap-3">
        <ShadCNComponents.Label.Label htmlFor="embed-url">{titleText}</ShadCNComponents.Label.Label>
        <ShadCNComponents.Input.Input
          id="embed-url"
          type="url"
          value={url}
          onChange={(e) => setUrl(e.target.value)}
          placeholder={placeholder}
          autoFocus
        />
        <ShadCNComponents.Button.Button type="submit">{btnText}</ShadCNComponents.Button.Button>
      </form>
    </div>
  );
}

function CustomLibraryTab() {
  return (
    <div className="flex flex-col items-center justify-center p-8 border border-dashed border-border/60 rounded-xl bg-transparent">
      <Folder className="w-8 h-8 text-foreground mb-4" strokeWidth={1.5} />
      <p className="text-sm font-medium">Asset Library coming soon...</p>
    </div>
  );
}

export function CustomFilePanel(props: FilePanelProps & { uploadURL?: (url: string) => Promise<string>, onClose?: () => void }) {
  const [activeTab, setActiveTab] = useState("Upload");
  const [_loading, setLoading] = useState(false);

  return (
    <div 
      className="bg-popover text-popover-foreground border shadow-md rounded-lg p-2 flex flex-col gap-2 w-full max-w-full"
      style={{ minWidth: '320px' }}
      onMouseDown={(e) => {
        // Prevent clicking anywhere in the panel (except inputs) from stealing focus from editor
        if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) {
          return;
        }
        e.preventDefault();
      }}
    >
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
        {activeTab === "Upload" && <CustomUploadTab blockId={props.blockId} setLoading={setLoading} onClose={props.onClose} />}
        {activeTab === "Link" && <CustomLinkTab blockId={props.blockId} uploadURL={props.uploadURL} setLoading={setLoading} onClose={props.onClose} />}
        {activeTab === "Library" && <CustomLibraryTab />}
      </div>
    </div>
  );
}
