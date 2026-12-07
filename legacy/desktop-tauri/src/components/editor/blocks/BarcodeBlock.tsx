import React, { useEffect, useRef, useState } from 'react';
import { createReactBlockSpec } from '@blocknote/react';
import { defaultProps } from '@blocknote/core';
import JsBarcode from 'jsbarcode';

// ─── Barcode formats ──────────────────────────────────────────────────────────

interface BarcodeFormat {
  value: string;
  label: string;
  placeholder: string;
  hint: string;
}

const BARCODE_FORMATS: BarcodeFormat[] = [
  { value: 'CODE128', label: 'Code 128', placeholder: 'Hello World 123', hint: 'Any text' },
  { value: 'EAN13', label: 'EAN-13', placeholder: '5901234123457', hint: '13 digits (last is check digit)' },
  { value: 'EAN8', label: 'EAN-8', placeholder: '96385074', hint: '8 digits' },
  { value: 'UPC', label: 'UPC-A', placeholder: '036000291452', hint: '12 digits' },
  { value: 'CODE39', label: 'Code 39', placeholder: 'HELLO-123', hint: 'Uppercase letters, digits, - . $ / + %' },
  { value: 'ITF14', label: 'ITF-14', placeholder: '10614141000415', hint: '14 digits' },
  { value: 'MSI', label: 'MSI', placeholder: '12345678', hint: 'Digits only' },
  { value: 'pharmacode', label: 'Pharmacode', placeholder: '1234', hint: '3–131070' },
];

// ─── Barcode Renderer ─────────────────────────────────────────────────────────

function BarcodeRenderer({
  value,
  format,
  displayValue,
  lineColor,
  background,
  width,
  height,
}: {
  value: string;
  format: string;
  displayValue: boolean;
  lineColor: string;
  background: string;
  width: number;
  height: number;
}) {
  const svgRef = useRef<SVGSVGElement>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!value.trim() || !svgRef.current) return;
    try {
      JsBarcode(svgRef.current, value, {
        format,
        displayValue,
        lineColor,
        background,
        width: Math.max(1, Math.min(width, 4)),
        height: Math.max(40, Math.min(height, 200)),
        margin: 10,
        fontOptions: 'normal',
        fontSize: 14,
        textMargin: 4,
      });
      setError(null);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : 'Invalid value for this format');
    }
  }, [value, format, displayValue, lineColor, background, width, height]);

  if (!value.trim()) {
    return <div className="text-sm text-muted-foreground p-4">Enter a value to generate barcode</div>;
  }

  if (error) {
    return <div className="text-xs text-destructive bg-destructive/10 border border-destructive/30 rounded p-3">{error}</div>;
  }

  return <svg ref={svgRef} className="max-w-full" />;
}

// ─── BarcodeBlock ─────────────────────────────────────────────────────────────

export const BarcodeBlock = createReactBlockSpec(
  {
    type: 'barcode',
    propSchema: {
      textAlignment: defaultProps.textAlignment,
      textColor: defaultProps.textColor,
      backgroundColor: defaultProps.backgroundColor,
      value: { default: 'Hello World' },
      format: { default: 'CODE128' },
      displayValue: { default: 'true' },
      lineColor: { default: '#000000' },
      background: { default: '#ffffff' },
      barWidth: { default: '2' },
      barHeight: { default: '80' },
      caption: { default: '' },
    },
    content: 'none',
  },
  {
    render: function BlockRender(props) {
      const [isEditing, setIsEditing] = useState(false);
      const [localValue, setLocalValue] = useState(props.block.props.value);
      const [localFormat, setLocalFormat] = useState(props.block.props.format);
      const [localDisplayValue, setLocalDisplayValue] = useState(props.block.props.displayValue === 'true');
      const [localLineColor, setLocalLineColor] = useState(props.block.props.lineColor);
      const [localBg, setLocalBg] = useState(props.block.props.background);
      const [localBarWidth, setLocalBarWidth] = useState(props.block.props.barWidth);
      const [localBarHeight, setLocalBarHeight] = useState(props.block.props.barHeight);
      const [localCaption, setLocalCaption] = useState(props.block.props.caption);

      const currentFormat = BARCODE_FORMATS.find(f => f.value === localFormat) ?? BARCODE_FORMATS[0];

      const handleSave = () => {
        props.editor.updateBlock(props.block, {
          type: 'barcode',
          props: {
            value: localValue,
            format: localFormat,
            displayValue: String(localDisplayValue),
            lineColor: localLineColor,
            background: localBg,
            barWidth: localBarWidth,
            barHeight: localBarHeight,
            caption: localCaption,
          },
        });
        setIsEditing(false);
      };

      const handleCancel = () => {
        setLocalValue(props.block.props.value);
        setLocalFormat(props.block.props.format);
        setLocalDisplayValue(props.block.props.displayValue === 'true');
        setLocalLineColor(props.block.props.lineColor);
        setLocalBg(props.block.props.background);
        setLocalBarWidth(props.block.props.barWidth);
        setLocalBarHeight(props.block.props.barHeight);
        setLocalCaption(props.block.props.caption);
        setIsEditing(false);
      };

      if (isEditing) {
        return (
          <div className="relative w-full my-2 rounded-lg border border-border bg-card overflow-hidden" contentEditable={false}>
            <div className="flex flex-col gap-4 p-4">
              {/* Live preview */}
              <div className="p-4 bg-white rounded-lg border border-border flex items-center justify-center min-h-30">
                <BarcodeRenderer
                  value={localValue}
                  format={localFormat}
                  displayValue={localDisplayValue}
                  lineColor={localLineColor}
                  background={localBg}
                  width={parseInt(localBarWidth, 10) || 2}
                  height={parseInt(localBarHeight, 10) || 80}
                />
              </div>

              <div className="grid grid-cols-2 gap-4">
                {/* Format */}
                <div className="flex flex-col gap-1 col-span-2">
                  <label className="text-xs font-semibold text-muted-foreground">Format</label>
                  <div className="flex flex-wrap gap-1">
                    {BARCODE_FORMATS.map(f => (
                      <button
                        key={f.value}
                        onClick={() => { setLocalFormat(f.value); setLocalValue(''); }}
                        className={`px-2.5 py-1 rounded-md text-xs font-medium border transition-colors ${
                          localFormat === f.value
                            ? 'bg-primary text-primary-foreground border-primary'
                            : 'bg-background border-border text-muted-foreground hover:bg-muted'
                        }`}
                      >
                        {f.label}
                      </button>
                    ))}
                  </div>
                </div>

                {/* Value */}
                <div className="flex flex-col gap-1 col-span-2">
                  <label className="text-xs font-semibold text-muted-foreground">
                    Value <span className="font-normal text-muted-foreground/70">— {currentFormat.hint}</span>
                  </label>
                  <input
                    value={localValue}
                    onChange={e => setLocalValue(e.target.value)}
                    placeholder={currentFormat.placeholder}
                    className="px-3 py-2 text-sm border border-border rounded-lg bg-background text-foreground outline-none focus:ring-1 focus:ring-ring font-mono"
                  />
                </div>

                {/* Bar size */}
                <div className="flex flex-col gap-1">
                  <label className="text-xs font-semibold text-muted-foreground">Bar Width: {localBarWidth}x</label>
                  <input type="range" min="1" max="4" step="1" value={localBarWidth} onChange={e => setLocalBarWidth(e.target.value)} className="accent-primary" />
                </div>
                <div className="flex flex-col gap-1">
                  <label className="text-xs font-semibold text-muted-foreground">Height: {localBarHeight}px</label>
                  <input type="range" min="40" max="200" step="10" value={localBarHeight} onChange={e => setLocalBarHeight(e.target.value)} className="accent-primary" />
                </div>

                {/* Colors */}
                <div className="flex flex-col gap-1">
                  <label className="text-xs font-semibold text-muted-foreground">Bar Color</label>
                  <div className="flex items-center gap-2">
                    <input type="color" value={localLineColor} onChange={e => setLocalLineColor(e.target.value)} className="w-8 h-8 rounded border border-border cursor-pointer bg-transparent" />
                    <span className="text-xs font-mono text-muted-foreground">{localLineColor}</span>
                  </div>
                </div>
                <div className="flex flex-col gap-1">
                  <label className="text-xs font-semibold text-muted-foreground">Background</label>
                  <div className="flex items-center gap-2">
                    <input type="color" value={localBg} onChange={e => setLocalBg(e.target.value)} className="w-8 h-8 rounded border border-border cursor-pointer bg-transparent" />
                    <span className="text-xs font-mono text-muted-foreground">{localBg}</span>
                  </div>
                </div>

                {/* Options */}
                <div className="flex items-center gap-2">
                  <input type="checkbox" id="displayValue" checked={localDisplayValue} onChange={e => setLocalDisplayValue(e.target.checked)} className="accent-primary w-4 h-4" />
                  <label htmlFor="displayValue" className="text-xs text-foreground cursor-pointer">Show text below barcode</label>
                </div>

                {/* Caption */}
                <div className="flex flex-col gap-1 col-span-2">
                  <label className="text-xs font-semibold text-muted-foreground">Caption (optional)</label>
                  <input
                    value={localCaption}
                    onChange={e => setLocalCaption(e.target.value)}
                    placeholder="Product barcode..."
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
      return (
        <div
          className="relative group my-2 inline-flex flex-col items-center gap-2"
          contentEditable={false}
          onDoubleClick={() => { if (props.editor.isEditable) setIsEditing(true); }}
        >
          <div className="p-4 bg-white rounded-lg shadow-sm border border-border">
            <BarcodeRenderer
              value={props.block.props.value}
              format={props.block.props.format}
              displayValue={props.block.props.displayValue === 'true'}
              lineColor={props.block.props.lineColor}
              background={props.block.props.background}
              width={parseInt(props.block.props.barWidth, 10) || 2}
              height={parseInt(props.block.props.barHeight, 10) || 80}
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
