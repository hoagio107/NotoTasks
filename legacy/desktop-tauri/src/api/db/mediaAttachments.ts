import { join } from '@tauri-apps/api/path';
import { convertFileSrc, isTauri } from '@tauri-apps/api/core';
import { writeFile } from '@tauri-apps/plugin-fs';
import { ensureDbDirs, exists, generateThumbnail, idb } from './helpers';

export async function convertImageFileToWebp(file: File): Promise<File> {
  return new Promise((resolve) => {
    const img = new Image();
    const url = URL.createObjectURL(file);
    img.onload = () => {
      URL.revokeObjectURL(url);
      const canvas = document.createElement('canvas');
      canvas.width = img.width;
      canvas.height = img.height;
      const ctx = canvas.getContext('2d');
      if (!ctx) {
        resolve(file);
        return;
      }
      ctx.drawImage(img, 0, 0);
      canvas.toBlob(
        (blob) => {
          if (blob) {
            const newName = `${file.name.replace(/\.[^/.]+$/, '')}.webp`;
            resolve(new File([blob], newName, { type: 'image/webp' }));
          } else {
            resolve(file);
          }
        },
        'image/webp',
        0.85,
      );
    };
    img.onerror = () => {
      URL.revokeObjectURL(url);
      resolve(file);
    };
    img.src = url;
  });
}

export const attachmentsMethods = {
  async saveAttachment(file: File): Promise<{
    url: string;
    id: string;
    name: string;
    size: number;
    type: string;
    thumbnailId?: string;
    thumbnailUrl?: string;
  }> {
    const timestamp = Date.now();
    const fileName = `attachment-${timestamp}-${file.name}`;

    let thumbDataUrl: string | undefined;
    let thumbData: Uint8Array | undefined;
    let thumbnailId: string | undefined;

    if (file.type.startsWith('image/')) {
      const thumbBlob = await generateThumbnail(file);
      if (thumbBlob) {
        thumbnailId = `thumb-${timestamp}-${file.name}.webp`;
        if (!isTauri()) {
          thumbDataUrl = await new Promise((res) => {
            const reader = new FileReader();
            reader.onload = () => res(reader.result as string);
            reader.readAsDataURL(thumbBlob);
          });
        } else {
          const ab = await thumbBlob.arrayBuffer();
          thumbData = new Uint8Array(ab);
        }
      }
    }

    if (!isTauri()) {
      return new Promise((resolve) => {
        const reader = new FileReader();
        reader.onload = async () => {
          const dataUrl = reader.result as string;
          await idb.set(fileName, {
            data: dataUrl,
            name: file.name,
            size: file.size,
            type: file.type,
          });
          if (thumbnailId && thumbDataUrl) {
            await idb.set(thumbnailId, {
              data: thumbDataUrl,
              name: `thumb-${file.name}.webp`,
              size: 0,
              type: 'image/webp',
            });
          }
          resolve({
            url: dataUrl,
            id: fileName,
            name: file.name,
            size: file.size,
            type: file.type,
            thumbnailId,
            thumbnailUrl: thumbDataUrl,
          });
        };
        reader.readAsDataURL(file);
      });
    }

    const { attachmentsDir } = await ensureDbDirs();
    const filePath = await join(attachmentsDir, fileName);
    const arrayBuffer = await file.arrayBuffer();
    await writeFile(filePath, new Uint8Array(arrayBuffer));
    const assetUrl = convertFileSrc(filePath);

    let finalThumbnailUrl: string | undefined;
    if (thumbnailId && thumbData) {
      const thumbPath = await join(attachmentsDir, thumbnailId);
      await writeFile(thumbPath, thumbData);
      finalThumbnailUrl = convertFileSrc(thumbPath);
    }

    return {
      url: assetUrl,
      id: fileName,
      name: file.name,
      size: file.size,
      type: file.type,
      thumbnailId,
      thumbnailUrl: finalThumbnailUrl,
    };
  },

  async getAttachmentUrl(id: string): Promise<string | null> {
    if (!id) return null;
    if (id.startsWith('data:') || id.startsWith('http://') || id.startsWith('https://')) {
      return id;
    }

    if (!isTauri()) {
      const stored: unknown = await idb.get(id);
      if (typeof stored === 'object' && stored !== null && 'data' in stored) {
        const val = (stored as { data?: unknown }).data;
        return typeof val === 'string' ? val : null;
      }
      return typeof stored === 'string' ? stored : null;
    }

    if (id.startsWith('attachment-') || id.startsWith('thumb-')) {
      const { attachmentsDir } = await ensureDbDirs();
      const filePath = await join(attachmentsDir, id);
      if (await exists(filePath)) {
        return convertFileSrc(filePath);
      }
    }
    return null;
  },
};
