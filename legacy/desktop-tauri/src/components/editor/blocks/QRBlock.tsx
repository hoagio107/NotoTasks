import React, { useEffect, useRef, useState } from 'react';
import { createReactBlockSpec } from '@blocknote/react';
import { defaultProps } from '@blocknote/core';
import QRCode from 'qrcode';

// ─── Error correction levels ──────────────────────────────────────────────────
type ECLevel = 'L' | 'M' | 'Q' | 'H';

const EC_OPTIONS: { value: ECLevel; label: string; desc: string }[] = [
  { value: 'L', label: 'L', desc: 'Low (7%)' },
  { value: 'M', label: 'M', desc: 'Medium (15%)' },
  { value: 'Q', label: 'Q', desc: 'Quartile (25%)' },
  { value: 'H', label: 'H', desc: 'High (30%)' },
];

// ─── QR Renderer ─────────────────────────────────────────────────────────────

function QRRenderer({
  value,
  size,
  ecLevel,
  fgColor,
  bgColor,
}: {
  value: string;
  size: number;
  ecLevel: ECLevel;
  fgColor: string;
  bgColor: string;
}) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!value.trim()) { setError(null); return; }
    const canvas = canvasRef.current;
    if (!canvas) return;

    QRCode.toCanvas(canvas, value, {
      width: size,
      margin: 2,
      errorCorrectionLevel: ecLevel,
      color: { dark: fgColor, light: bgColor },
    }).then(() => setError(null)).catch((e: unknown) => setError(e instanceof Error ? e.message : 'Error'));
  }, [value, size, ecLevel, fgColor, bgColor]);

  if (!value.trim()) {
    return (
      <div className="flex items-center justify-center text-muted-foreground text-sm" style={{ width: size, height: size }}>
        Enter text to generate QR
      </div>
    );
  }

  return (
    <div className="relative">
      <canvas ref={canvasRef} style={{ borderRadius: 8 }} />
      {error && (
        <div className="absolute inset-0 flex items-center justify-center bg-destructive/10 rounded-lg text-destructive text-xs p-2 text-center">
          {error}
        </div>
      )}
    </div>
  );
}

// ─── QRBlock ──────────────────────────────────────────────────────────────────

export const QRBlock = createReactBlockSpec(
  {
    type: 'qr',
    propSchema: {
      textAlignment: defaultProps.textAlignment,
      textColor: defaultProps.textColor,
      backgroundColor: defaultProps.backgroundColor,
      value: { default: 'https://example.com' },
      size: { default: '200' },
      ecLevel: { default: 'M' as ECLevel },
      fgColor: { default: '#000000' },
      bgColor: { default: '#ffffff' },
      caption: { default: '' },
    },
    content: 'none',
  },
  {
    render: function BlockRender(props) {
      const [isEditing, setIsEditing] = useState(false);
      const [localValue, setLocalValue] = useState(props.block.props.value);
      const [localSize, setLocalSize] = useState(props.block.props.size);
      const [localEC, setLocalEC] = useState<ECLevel>(props.block.props.ecLevel as ECLevel);
      const [localFg, setLocalFg] = useState(props.block.props.fgColor);
      const [localBg, setLocalBg] = useState(props.block.props.bgColor);
      const [localCaption, setLocalCaption] = useState(props.block.props.caption);

      const handleSave = () => {
        props.editor.updateBlock(props.block, {
          type: 'qr',
          props: {
            value: localValue,
            size: localSize,
            ecLevel: localEC,
            fgColor: localFg,
            bgColor: localBg,
            caption: localCaption,
          },
        });
        setIsEditing(false);
      };

      const handleCancel = () => {
        setLocalValue(props.block.props.value);
        setLocalSize(props.block.props.size);
        setLocalEC(props.block.props.ecLevel as ECLevel);
        setLocalFg(props.block.props.fgColor);
        setLocalBg(props.block.props.bgColor);
        setLocalCaption(props.block.props.caption);
        setIsEditing(false);
      };

      const size = parseInt(localSize, 10) || 200;

      if (isEditing) {
        return (
          <div className="relative w-full my-2 rounded-lg border border-border bg-card overflow-hidden" contentEditable={false}>
            <div className="flex gap-4 p-4">
              {/* Left: Live preview */}
              <div className="flex flex-col items-center gap-2 shrink-0">
                <div className="p-3 bg-white rounded-lg shadow-sm border border-border">
                  <QRRenderer value={localValue} size={size} ecLevel={localEC} fgColor={localFg} bgColor={localBg} />
                </div>
              </div>

              {/* Right: Settings */}
              <div className="flex-1 flex flex-col gap-3">
                {/* Content */}
                <div className="flex flex-col gap-1">
                  <label className="text-xs font-semibold text-muted-foreground">Content / URL</label>
                  <textarea
                    value={localValue}
                    onChange={e => setLocalValue(e.target.value)}
                    rows={3}
                    placeholder="https://example.com or any text..."
                    className="w-full px-3 py-2 text-sm border border-border rounded-lg bg-background text-foreground outline-none focus:ring-1 focus:ring-ring resize-none"
                  />
                </div>

                {/* Size */}
                <div className="flex flex-col gap-1">
                  <label className="text-xs font-semibold text-muted-foreground">Size: {size}px</label>
                  <input
                    type="range" min="100" max="400" step="20"
                    value={localSize}
                    onChange={e => setLocalSize(e.target.value)}
                    className="w-full accent-primary"
                  />
                </div>

                {/* Error correction */}
                <div className="flex flex-col gap-1">
                  <label className="text-xs font-semibold text-muted-foreground">Error Correction</label>
                  <div className="flex gap-1">
                    {EC_OPTIONS.map(opt => (
                      <button
                        key={opt.value}
                        onClick={() => setLocalEC(opt.value)}
                        title={opt.desc}
                        className={`flex-1 py-1 rounded-md text-xs font-medium border transition-colors ${
                          localEC === opt.value
                            ? 'bg-primary text-primary-foreground border-primary'
                            : 'bg-background border-border text-muted-foreground hover:bg-muted'
                        }`}
                      >
                        {opt.label}
                      </button>
                    ))}
                  </div>
                </div>

                {/* Colors */}
                <div className="flex gap-4">
                  <div className="flex flex-col gap-1">
                    <label className="text-xs font-semibold text-muted-foreground">Foreground</label>
                    <div className="flex items-center gap-2">
                      <input type="color" value={localFg} onChange={e => setLocalFg(e.target.value)} className="w-8 h-8 rounded border border-border cursor-pointer bg-transparent" />
                      <span className="text-xs font-mono text-muted-foreground">{localFg}</span>
                    </div>
                  </div>
                  <div className="flex flex-col gap-1">
                    <label className="text-xs font-semibold text-muted-foreground">Background</label>
                    <div className="flex items-center gap-2">
                      <input type="color" value={localBg} onChange={e => setLocalBg(e.target.value)} className="w-8 h-8 rounded border border-border cursor-pointer bg-transparent" />
                      <span className="text-xs font-mono text-muted-foreground">{localBg}</span>
                    </div>
                  </div>
                </div>

                {/* Caption */}
                <div className="flex flex-col gap-1">
                  <label className="text-xs font-semibold text-muted-foreground">Caption (optional)</label>
                  <input
                    value={localCaption}
                    onChange={e => setLocalCaption(e.target.value)}
                    placeholder="Scan to visit..."
                    className="px-3 py-1.5 text-sm border border-border rounded-lg bg-background text-foreground outline-none focus:ring-1 focus:ring-ring"
                  />
                </div>
              </div>
            </div>

            {/* Actions */}
            <div className="flex gap-2 justify-end px-4 py-2 border-t border-border bg-muted/20">
              <button onClick={handleCancel} className="px-4 py-1.5 text-sm rounded-lg border border-border bg-background hover:bg-muted text-foreground transition-colors active:scale-95">Cancel</button>
              <button onClick={handleSave} className="px-4 py-1.5 text-sm rounded-lg bg-primary text-primary-foreground hover:bg-primary/90 font-medium transition-colors active:scale-95">Save</button>
            </div>
          </div>
        );
      }

      // Display mode
      const displaySize = parseInt(props.block.props.size, 10) || 200;
      return (
        <div
          className="relative group my-2 inline-flex flex-col items-center gap-2"
          contentEditable={false}
          onDoubleClick={() => { if (props.editor.isEditable) setIsEditing(true); }}
        >
          <div className="p-3 bg-white rounded-lg shadow-sm border border-border">
            <QRRenderer
              value={props.block.props.value}
              size={displaySize}
              ecLevel={props.block.props.ecLevel as ECLevel}
              fgColor={props.block.props.fgColor}
              bgColor={props.block.props.bgColor}
            />
          </div>
          {props.block.props.caption && (
            <span className="text-xs text-muted-foreground">{props.block.props.caption}</span>
          )}
          {props.editor.isEditable && (
            <button
              onClick={e => { e.stopPropagation(); setIsEditing(true); }}
              className="absolute top-1 right-1 opacity-0 group-hover:opacity-100 transition-opacity bg-background/90 backdrop-blur border border-border rounded px-2 py-0.5 text-xs shadow-sm hover:bg-muted active:scale-95"
            >Edit</button>
          )}
        </div>
      );
    },
  }
);
