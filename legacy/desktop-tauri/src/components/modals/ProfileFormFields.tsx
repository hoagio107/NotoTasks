import React from 'react';
import { IconCheck } from '@tabler/icons-react';
import { Flex } from '@/components/ui/Flex';
import { Input } from '@/components/ui/input';
import { Text } from '@/components/ui/Text';
import { AVATAR_COLORS } from '@/constants/profileConstants';
import { useTranslation } from '@/i18n';

interface ProfileFormFieldsProps {
  profileName: string;
  selectedColor: string;
  onProfileNameChange: (name: string) => void;
  onColorChange: (color: string) => void;
  onSubmit: () => void;
}

export function ProfileFormFields({
  profileName,
  selectedColor,
  onProfileNameChange,
  onColorChange,
  onSubmit,
}: ProfileFormFieldsProps) {
  const { t } = useTranslation();

  return (
    <Flex direction="col" gap="md" className="w-full">
      <Flex direction="col" gap="xs">
        <Text className="text-sm font-medium text-foreground">{t.setup.profileNameLabel}</Text>
        <Input
          placeholder={t.setup.profileNamePlaceholder}
          value={profileName}
          onChange={(e) => onProfileNameChange(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter') onSubmit();
          }}
          autoFocus
        />
      </Flex>

      <Flex direction="col" gap="xs">
        <Text className="text-sm font-medium text-foreground">{t.setup.avatarColorLabel}</Text>
        <div className="flex flex-wrap gap-2">
          {AVATAR_COLORS.map((color) => (
            <button
              key={color}
              type="button"
              onClick={() => onColorChange(color)}
              className="w-8 h-8 rounded-full flex items-center justify-center border-2 transition-transform hover:scale-110 active:scale-95 cursor-pointer"
              style={{
                backgroundColor: color,
                borderColor: selectedColor === color ? 'var(--foreground)' : 'transparent',
              }}
            >
              {selectedColor === color && <IconCheck size={16} color="white" />}
            </button>
          ))}
        </div>
      </Flex>
    </Flex>
  );
}
