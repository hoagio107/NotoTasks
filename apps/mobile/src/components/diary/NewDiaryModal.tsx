import React, { useEffect, useState } from 'react';
import {
  AppInput,
  AppText,
  BottomSheetModal,
  Chip,
  ModalActionFooter,
  Row,
  Stack,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';

const EMOTION_KEYS = ['happy', 'calm', 'excited', 'neutral', 'tired', 'sad'] as const;

export interface NewDiaryModalProps {
  isVisible: boolean;
  onCreate: (payload: { title: string; emotion: string }) => void;
  onClose: () => void;
}

export const NewDiaryModal: React.FC<NewDiaryModalProps> = ({
  isVisible,
  onCreate,
  onClose,
}) => {
  const t = useAppStrings();
  const [title, setTitle] = useState('');
  const [emotion, setEmotion] = useState<string>('happy');

  useEffect(() => {
    if (isVisible) {
      setTitle('');
      setEmotion('happy');
    }
  }, [isVisible]);

  const handleSave = () => {
    onCreate({ title: title.trim() || t.notes.diary.titlePlaceholder, emotion });
    onClose();
  };

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={onClose}
      title={t.notes.diary.newEntry}
      showCloseButton={false}
      footer={
        <ModalActionFooter
          cancelLabel={t.common.cancel}
          confirmLabel={t.common.save}
          onCancel={onClose}
          onConfirm={handleSave}
        />
      }
    >
      <Stack gap="md" className="p-4">
        <AppInput
          value={title}
          onChangeText={setTitle}
          placeholder={t.notes.diary.titlePlaceholder}
          size="lg"
          isAutoFocus
        />
        <Stack gap="xs">
          <AppText variant="label" tone="muted">
            {t.notes.diary.emotionLabel}
          </AppText>
          <Row isWrap gap="xs">
            {EMOTION_KEYS.map((key) => (
              <Chip
                key={key}
                label={t.notes.diary.emotions[key] ?? key}
                isSelected={emotion === key}
                onPress={() => setEmotion(key)}
              />
            ))}
          </Row>
        </Stack>
      </Stack>
    </BottomSheetModal>
  );
};
