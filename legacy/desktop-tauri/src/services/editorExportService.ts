/**
 * editorExportService.ts
 *
 * Handles exporting the active BlockNote document to various formats:
 * - Plain text (.txt)
 * - Markdown (.md)
 * - PDF (via html2pdf.js)
 * - HTML copy to clipboard
 *
 * Requires a BlockNote editor instance (obtained via onEditorReady callback).
 */
import { save } from '@tauri-apps/plugin-dialog';
import { writeFile } from '@tauri-apps/plugin-fs';

type BlockNoteEditorLike = {
  blocksToMarkdownLossy: (blocks?: unknown[]) => Promise<string>;
  blocksToHTMLLossy: (blocks?: unknown[]) => Promise<string>;
  document: unknown[];
  getTextCursorPosition: () => { block: unknown };
};

async function saveTextFile(content: string, defaultName: string, filters: { name: string; extensions: string[] }[]) {
  const filePath = await save({
    defaultPath: defaultName,
    filters,
  });
  if (!filePath) return; // user cancelled

  const encoder = new TextEncoder();
  await writeFile(filePath, encoder.encode(content));
}

/**
 * Export note content as plain text (.txt)
 */
export async function exportAsTxt(editor: BlockNoteEditorLike, noteTitle: string) {
  const markdown = await editor.blocksToMarkdownLossy(editor.document as never[]);
  // Strip markdown syntax for plain text export
  const plainText = markdown
    .replace(/#{1,6}\s+/g, '')       // headings
    .replace(/\*\*(.+?)\*\*/g, '$1') // bold
    .replace(/\*(.+?)\*/g, '$1')     // italic
    .replace(/`(.+?)`/g, '$1')       // inline code
    .replace(/```[\s\S]*?```/g, '')  // code blocks
    .replace(/\[(.+?)\]\(.+?\)/g, '$1') // links
    .trim();

  const safeTitle = noteTitle.replace(/[^a-zA-Z0-9\-_\s]/g, '').trim() || 'note';
  await saveTextFile(plainText, `${safeTitle}.txt`, [{ name: 'Text Files', extensions: ['txt'] }]);
}

/**
 * Export note content as Markdown (.md)
 */
export async function exportAsMarkdown(editor: BlockNoteEditorLike, noteTitle: string) {
  const markdown = await editor.blocksToMarkdownLossy(editor.document as never[]);
  const safeTitle = noteTitle.replace(/[^a-zA-Z0-9\-_\s]/g, '').trim() || 'note';
  await saveTextFile(markdown, `${safeTitle}.md`, [{ name: 'Markdown Files', extensions: ['md'] }]);
}

/**
 * Export note content as PDF using html2pdf.js
 */
export async function exportAsPDF(editor: BlockNoteEditorLike, noteTitle: string) {
  const html = await editor.blocksToHTMLLossy(editor.document as never[]);

  // Wrap with minimal print CSS
  const styledHtml = `
    <!DOCTYPE html>
    <html>
    <head>
      <meta charset="UTF-8" />
      <style>
        * { box-sizing: border-box; }
        body { font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; font-size: 14px; line-height: 1.7; padding: 40px; max-width: 800px; margin: 0 auto; }
        h1 { font-size: 2em; margin-bottom: 0.5em; }
        h2 { font-size: 1.5em; }
        h3 { font-size: 1.25em; }
        code { background: #f4f4f4; padding: 2px 6px; border-radius: 3px; font-family: monospace; font-size: 0.9em; }
        pre { background: #f4f4f4; padding: 16px; border-radius: 6px; overflow-x: auto; }
        blockquote { border-left: 4px solid #ddd; margin: 0; padding-left: 16px; color: #666; }
        table { border-collapse: collapse; width: 100%; margin: 16px 0; }
        td, th { border: 1px solid #ddd; padding: 8px 12px; }
        th { background: #f8f8f8; font-weight: 600; }
        img { max-width: 100%; }
        .mention-badge { color: #6366f1; font-weight: 500; }
        .hashtag-badge { color: #64748b; }
      </style>
    </head>
    <body>
      <h1>${noteTitle}</h1>
      ${html}
    </body>
    </html>
  `;

  // Dynamically import html2pdf to avoid it loading on every startup
  const html2pdf = (await import('html2pdf.js')).default;
  const safeTitle = noteTitle.replace(/[^a-zA-Z0-9\-_\s]/g, '').trim() || 'note';

  const options = {
    margin: [10, 15] as [number, number],
    filename: `${safeTitle}.pdf`,
    image: { type: 'jpeg' as const, quality: 0.98 },
    html2canvas: { scale: 2, useCORS: true, letterRendering: true },
    jsPDF: { unit: 'mm' as const, format: 'a4' as const, orientation: 'portrait' as const },
  };

  // Create a hidden container, render HTML, generate PDF
  const container = document.createElement('div');
  container.style.position = 'fixed';
  container.style.left = '-99999px';
  container.style.top = '-99999px';
  container.innerHTML = styledHtml;
  document.body.appendChild(container);

  try {
    const pdfBlob: Blob = await html2pdf().set(options).from(container).outputPdf('blob');
    const arrayBuffer = await pdfBlob.arrayBuffer();
    const uint8 = new Uint8Array(arrayBuffer);

    const filePath = await save({
      defaultPath: `${safeTitle}.pdf`,
      filters: [{ name: 'PDF Files', extensions: ['pdf'] }],
    });
    if (filePath) {
      await writeFile(filePath, uint8);
    }
  } finally {
    document.body.removeChild(container);
  }
}

/**
 * Copy the note's HTML content to clipboard
 */
export async function copyAsText(editor: BlockNoteEditorLike) {
  const markdown = await editor.blocksToMarkdownLossy(editor.document as never[]);
  await navigator.clipboard.writeText(markdown);
}
