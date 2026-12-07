import React, { useState } from 'react';
import { Popover, PopoverContent, PopoverTrigger } from './popover';
import { Button } from './button';
import { ImageUploadContent } from './ImageUploadContent';

export interface ImagePickerProps {
  onSelect: (imageUrl: string) => void;
  trigger?: React.ReactElement;
}

export function ImagePicker({ onSelect, trigger }: ImagePickerProps) {
  const [isOpen, setIsOpen] = useState(false);

  return (
    <Popover open={isOpen} onOpenChange={setIsOpen}>
      <PopoverTrigger asChild>
        {trigger ?? <Button variant="outline">Select Image</Button>}
      </PopoverTrigger>
      <PopoverContent className="w-[420px] p-4" align="start" sideOffset={8}>
        <ImageUploadContent 
          onSelect={(url) => {
            onSelect(url);
            setIsOpen(false);
          }}
          onCancel={() => setIsOpen(false)}
          isOpen={isOpen}
        />
      </PopoverContent>
    </Popover>
  );
}
