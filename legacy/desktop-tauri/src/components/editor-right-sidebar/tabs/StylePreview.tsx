import React from 'react';
import { Surface } from '@/components/ui/surface/Surface';

export interface StylePreviewProps {
  documentColor?: string | null;
  textColor?: string | null;
  fontStyle?: 'default' | 'serif' | 'mono' | null;
  separatorStyle?: 'line' | 'dots' | 'wave' | null;
  isWidePage?: boolean | null;
  // Cover properties are optional since we won't save them in styles, 
  // but they are needed for the live preview in the sidebar
  coverImage?: string | null;
  coverHeight?: 'small' | 'medium' | 'large' | null;
}

export function StylePreview({
  documentColor,
  textColor,
  fontStyle,
  separatorStyle,
  isWidePage,
  coverImage,
  coverHeight
}: StylePreviewProps) {
  return (
    <Surface 
      className="relative w-40 h-48 overflow-hidden transition-all duration-300 shadow-sm ring-1 ring-border/50 shrink-0" 
      radius="lg"
      style={{ 
        backgroundColor: documentColor || 'var(--background)',
        color: textColor || 'var(--foreground)'
      }}
    >
      <div className={`w-full h-full flex flex-col ${
        fontStyle === 'serif' ? 'font-serif' : 
        fontStyle === 'mono' ? 'font-mono' : 'font-sans'
      }`}>
        
        {/* Cover Image */}
        {coverImage ? (
          <div 
            className={`w-full bg-muted overflow-hidden shrink-0 ${
              coverHeight === 'large' ? 'h-16' : 
              coverHeight === 'small' ? 'h-8' : 'h-12'
            }`}
          >
            <img src={coverImage} alt="" className="w-full h-full object-cover" />
          </div>
        ) : (
          <div className="h-6 shrink-0" />
        )}

        {/* Content Area */}
        <div className={`flex flex-col flex-1 ${isWidePage ? 'px-1' : 'px-4'} mt-2`}>
          
          {/* Fake Title */}
          <div className="text-[11px] font-bold mb-1 opacity-90 leading-none">Title</div>
          
          {/* Separator */}
          {separatorStyle === 'dots' ? (
            <div className="text-[10px] tracking-[2px] leading-none text-center opacity-40 font-bold w-full mb-2">...</div>
          ) : separatorStyle === 'wave' ? (
            <div 
              className="h-2 w-full mb-2 opacity-50" 
              style={{ background: "transparent url(\"data:image/svg+xml,%3Csvg width='40' height='12' xmlns='http://www.w3.org/2000/svg'%3E%3Cpath d='M0,6 C10,-2 10,14 20,6 C30,-2 30,14 40,6' fill='none' stroke='rgba(156,163,175,0.7)' stroke-width='3' stroke-linecap='round'/%3E%3C/svg%3E\") repeat-x center", backgroundSize: '16px' }}
            ></div>
          ) : (
            <div className="border-b-[1.5px] border-solid border-current opacity-30 w-full mb-2"></div>
          )}

          {/* Fake Text */}
          <div className="space-y-1.5 opacity-70">
            <div className="h-1 bg-current w-full rounded-full opacity-50"></div>
            <div className="h-1 bg-current w-11/12 rounded-full opacity-50"></div>
            <div className="h-1 bg-current w-4/5 rounded-full opacity-50"></div>
            <div className="h-1 bg-current w-full rounded-full opacity-50 mt-2"></div>
            <div className="h-1 bg-current w-3/4 rounded-full opacity-50"></div>
          </div>
        </div>
      </div>
    </Surface>
  );
}
