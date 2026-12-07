/**
 * db/media.ts
 *
 * Database operations for Media files and Attachments.
 */
import { join } from '@tauri-apps/api/path';
import { convertFileSrc, isTauri } from '@tauri-apps/api/core';
import { writeFile, mkdir, readDir, stat, remove, rename, copyFile } from '@tauri-apps/plugin-fs';
import { ensureDbDirs, exists, idb } from './helpers';
import { attachmentsMethods, convertImageFileToWebp } from './mediaAttachments';
import type { MediaFile } from './types';

function resolveMediaMimeType(fileName: string, isDir: boolean): string {
  if (isDir) return 'folder';
  const ext = fileName.split('.').pop()?.toLowerCase() ?? '';
  if (['png', 'jpg', 'jpeg', 'gif', 'webp', 'svg', 'bmp', 'ico', 'avif'].includes(ext)) {
    return `image/${ext}`;
  }
  if (['mp4', 'webm', 'ogg', 'mov', 'avi', 'mkv'].includes(ext)) {
    return `video/${ext}`;
  }
  if (['mp3', 'wav', 'm4a', 'flac', 'aac'].includes(ext)) {
    return `audio/${ext}`;
  }
  if (['pdf', 'doc', 'docx', 'xls', 'xlsx', 'txt', 'json', 'md', 'csv'].includes(ext)) {
    return `document/${ext}`;
  }
  return `application/${ext}`;
}

function inferExtensionFromContentType(contentType: string | null): string {
  if (!contentType) return 'png';
  if (contentType.includes('jpeg') || contentType.includes('jpg')) return 'jpg';
  if (contentType.includes('png')) return 'png';
  if (contentType.includes('gif')) return 'gif';
  if (contentType.includes('webp')) return 'webp';
  if (contentType.includes('svg')) return 'svg';
  return 'png';
}

export const mediaSlice = {
  async downloadAndSaveMedia(url: string, subPath?: string): Promise<{ url: string; id: string }> {
    let blob: Blob;
    let ext = 'png';

    if (isTauri()) {
      const { fetch: tauriFetch } = await import('@tauri-apps/plugin-http');
      const res = await tauriFetch(url);
      if (!res.ok) throw new Error(`Failed to fetch ${url}`);
      blob = await res.blob();
      ext = inferExtensionFromContentType(res.headers.get('content-type'));
    } else {
      const res = await window.fetch(url);
      if (!res.ok) throw new Error(`Failed to fetch ${url}`);
      blob = await res.blob();
      ext = inferExtensionFromContentType(res.headers.get('content-type'));
    }

    const lastPart = url.split('/').pop();
    let fileName = `downloaded.${ext}`;
    if (lastPart?.includes('.')) {
      const match = lastPart.match(/([a-zA-Z0-9_-]+)\.([a-zA-Z0-9]+)/);
      if (match) {
        fileName = `${match[1]}.${match[2]}`;
      }
    }

    const file = new File([blob], fileName, { type: blob.type });
    return this.saveMedia(file, subPath);
  },

  async saveMedia(file: File, subPath?: string): Promise<{ url: string; id: string }> {
    if (file.size > 5 * 1024 * 1024) {
      throw new Error('Kích thước file vượt quá giới hạn 5MB');
    }

    let fileToSave = file;
    if (
      fileToSave.type.startsWith('image/') &&
      !fileToSave.type.includes('svg') &&
      !fileToSave.type.includes('webp')
    ) {
      fileToSave = await convertImageFileToWebp(fileToSave);
    }

    const timestamp = Date.now();
    const ext = fileToSave.name.split('.').pop() || 'png';
    const fileName = `media-${timestamp}.${ext}`;

    if (!isTauri()) {
      return new Promise((resolve) => {
        const reader = new FileReader();
        reader.onload = async () => {
          const dataUrl = reader.result as string;
          await idb.set(fileName, dataUrl);
          resolve({ url: dataUrl, id: fileName });
        };
        reader.readAsDataURL(fileToSave);
      });
    }

    const { mediaDir } = await ensureDbDirs();
    let targetDir = mediaDir;
    let fileId = fileName;

    if (subPath) {
      targetDir = await join(mediaDir, subPath);
      fileId = `${subPath}/${fileName}`;
      if (!(await exists(targetDir))) {
        await mkdir(targetDir, { recursive: true });
      }
    }

    const filePath = await join(targetDir, fileName);
    const arrayBuffer = await fileToSave.arrayBuffer();
    await writeFile(filePath, new Uint8Array(arrayBuffer));
    return { url: convertFileSrc(filePath), id: fileId };
  },

  async getMediaFiles(subPath?: string): Promise<MediaFile[]> {
    if (!isTauri()) return [];

    const { mediaDir } = await ensureDbDirs();
    const targetDir = subPath ? await join(mediaDir, subPath) : mediaDir;
    if (!(await exists(targetDir))) return [];

    try {
      const entries = await readDir(targetDir);
      const mediaFiles: MediaFile[] = [];
      for (const entry of entries) {
        if (!entry.name) continue;
        const filePath = await join(targetDir, entry.name);
        const fileStat = await stat(filePath);
        const isDir = entry.isDirectory;
        mediaFiles.push({
          url: isDir ? '' : convertFileSrc(filePath),
          id: subPath ? `${subPath}/${entry.name}` : entry.name,
          name: entry.name,
          isDir,
          size: fileStat.size ?? 0,
          createdAt: fileStat.birthtime?.getTime() ?? fileStat.mtime?.getTime() ?? 0,
          type: resolveMediaMimeType(entry.name, isDir),
        });
      }

      mediaFiles.sort((a, b) => {
        if (a.isDir && !b.isDir) return -1;
        if (!a.isDir && b.isDir) return 1;
        return b.createdAt - a.createdAt;
      });
      return mediaFiles;
    } catch (err) {
      console.warn('[db/media] Failed to list media files:', err);
      return [];
    }
  },

  async createMediaFolder(name: string, subPath?: string): Promise<void> {
    if (!isTauri()) return;
    const { mediaDir } = await ensureDbDirs();
    const targetDir = subPath ? await join(mediaDir, subPath) : mediaDir;
    const folderPath = await join(targetDir, name);
    if (!(await exists(folderPath))) {
      await mkdir(folderPath, { recursive: true });
    }
  },

  async deleteMedia(id: string, isDir: boolean = false): Promise<void> {
    if (!isTauri()) {
      await idb.del(id);
      return;
    }
    if (!id) return;

    const { mediaDir } = await ensureDbDirs();
    try {
      const filePath = await join(mediaDir, id);
      if (await exists(filePath)) {
        await remove(filePath, { recursive: isDir });
      }
    } catch (err) {
      console.warn(`[db/media] Failed to delete media ${id}:`, err);
    }
  },

  async moveMedia(id: string, newId: string): Promise<void> {
    if (!isTauri()) return;
    const { mediaDir } = await ensureDbDirs();
    const sourcePath = await join(mediaDir, id);
    const destPath = await join(mediaDir, newId);
    if (await exists(sourcePath)) {
      await rename(sourcePath, destPath);
    }
  },

  async renameMedia(id: string, newName: string): Promise<void> {
    if (!isTauri()) return;
    const { mediaDir } = await ensureDbDirs();
    const sourcePath = await join(mediaDir, id);
    if (!(await exists(sourcePath))) return;

    const parts = id.split('/');
    parts.pop();
    parts.push(newName);
    const destPath = await join(mediaDir, parts.join('/'));

    if (await exists(destPath)) {
      throw new Error('Destination name already exists');
    }
    await rename(sourcePath, destPath);
  },

  async duplicateMedia(id: string, isDir: boolean = false): Promise<void> {
    if (!isTauri()) return;
    const { mediaDir } = await ensureDbDirs();
    const sourcePath = await join(mediaDir, id);
    if (!(await exists(sourcePath))) return;

    if (isDir) {
      let destPath = await join(mediaDir, `${id}-copy`);
      let counter = 1;
      while (await exists(destPath)) {
        destPath = await join(mediaDir, `${id}-copy-${counter}`);
        counter += 1;
      }

      const copyRecursive = async (src: string, dest: string) => {
        await mkdir(dest, { recursive: true });
        const entries = await readDir(src);
        for (const entry of entries) {
          if (!entry.name) continue;
          const sPath = await join(src, entry.name);
          const dPath = await join(dest, entry.name);
          if (entry.isDirectory) {
            await copyRecursive(sPath, dPath);
          } else {
            await copyFile(sPath, dPath);
          }
        }
      };

      await copyRecursive(sourcePath, destPath);
      return;
    }

    const parts = id.split('.');
    const ext = parts.length > 1 ? `.${parts.pop()}` : '';
    const base = parts.join('.');
    let destPath = await join(mediaDir, `${base}-copy${ext}`);
    let counter = 1;
    while (await exists(destPath)) {
      destPath = await join(mediaDir, `${base}-copy-${counter}${ext}`);
      counter += 1;
    }
    await copyFile(sourcePath, destPath);
  },

  async getAllMediaFolders(subPath: string = ''): Promise<string[]> {
    if (!isTauri()) return [];
    const { mediaDir } = await ensureDbDirs();
    const targetDir = subPath ? await join(mediaDir, subPath) : mediaDir;
    if (!(await exists(targetDir))) return [];

    let folders: string[] = [];
    try {
      const entries = await readDir(targetDir);
      for (const entry of entries) {
        if (entry.isDirectory && entry.name) {
          const folderPath = subPath ? `${subPath}/${entry.name}` : entry.name;
          folders.push(folderPath);
          const subFolders = await this.getAllMediaFolders(folderPath);
          folders = folders.concat(subFolders);
        }
      }
    } catch (err) {
      console.warn('[db/media] Failed to enumerate media folders:', err);
    }
    return folders;
  },

  async getMediaUrl(id: string): Promise<string | null> {
    if (!id) return null;
    if (
      id.startsWith('data:') ||
      id.startsWith('http://') ||
      id.startsWith('https://') ||
      id.startsWith('asset:')
    ) {
      return id;
    }

    if (!isTauri()) {
      const dataUrl = await idb.get(id);
      return (dataUrl as string) || null;
    }

    if (id.startsWith('media-') || id.includes('/media-')) {
      const { mediaDir } = await ensureDbDirs();
      const filePath = await join(mediaDir, id);
      if (await exists(filePath)) {
        return convertFileSrc(filePath);
      }
    }
    return null;
  },

  ...attachmentsMethods,
};
