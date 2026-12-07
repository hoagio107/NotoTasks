import React, { useEffect, useMemo, useState } from 'react';
import {
  listAvailableAlarmRingtones,
  startNativeAlarmSound,
  stopNativeAlarmSound,
  type NativeAlarmRingtone,
} from '@/api/alarmManager';
import {
  BottomSheetModal,
  Divider,
  EmptyState,
  IconButton,
  ListItem,
  Stack,
} from '@/components/ui';
import { useAppStrings } from '@/i18n';

export interface MobileRingtonePickerModalProps {
  isVisible: boolean;
  selectedUri?: string;
  onSelect: (uri: string, title: string) => void;
  onClose: () => void;
}

export const MobileRingtonePickerModal: React.FC<MobileRingtonePickerModalProps> = ({
  isVisible,
  selectedUri = '',
  onSelect,
  onClose,
}) => {
  const t = useAppStrings();
  const [ringtones, setRingtones] = useState<NativeAlarmRingtone[]>([]);
  const [previewUri, setPreviewUri] = useState<string | null>(null);

  useEffect(() => {
    if (!isVisible) {
      stopNativeAlarmSound();
      setPreviewUri(null);
      return;
    }
    setRingtones(listAvailableAlarmRingtones());
    return () => {
      stopNativeAlarmSound();
    };
  }, [isVisible]);

  const allItems = useMemo(
    () => [{ uri: '', title: t.reminders.ringtoneDefault }, ...ringtones],
    [ringtones, t.reminders.ringtoneDefault],
  );

  const handleTogglePreview = (uri: string) => {
    const targetKey = uri || '__default__';
    if (previewUri === targetKey) {
      stopNativeAlarmSound();
      setPreviewUri(null);
      return;
    }
    startNativeAlarmSound(uri, false);
    setPreviewUri(targetKey);
  };

  const handlePick = (uri: string, title: string) => {
    stopNativeAlarmSound();
    setPreviewUri(null);
    onSelect(uri, title);
    onClose();
  };

  return (
    <BottomSheetModal
      isVisible={isVisible}
      onClose={() => {
        stopNativeAlarmSound();
        setPreviewUri(null);
        onClose();
      }}
      title={t.reminders.ringtonePickerTitle}
      isScrollable
      heightPreset="tall"
    >
      <Stack className="py-1">
        {allItems.length === 0 ? (
          <EmptyState icon="music" title={t.reminders.ringtoneEmpty} />
        ) : (
          allItems.map((item, idx) => {
            const key = item.uri || '__default__';
            const isPlaying = previewUri === key;
            const isSelected = (selectedUri || '') === item.uri;
            return (
              <React.Fragment key={key}>
                {idx > 0 ? <Divider inset="md" /> : null}
                <ListItem
                  title={item.title}
                  leftIcon="music"
                  leftIconTone={isSelected ? 'primary' : 'muted'}
                  isSelected={isSelected}
                  rightNode={
                    <IconButton
                      icon={isPlaying ? 'volume-x' : 'volume-2'}
                      size="sm"
                      iconSize="sm"
                      variant={isPlaying ? 'softPrimary' : 'ghost'}
                      tone={isPlaying ? 'primary' : 'muted'}
                      onPress={() => handleTogglePreview(item.uri)}
                    />
                  }
                  onPress={() => handlePick(item.uri, item.title)}
                />
              </React.Fragment>
            );
          })
        )}
      </Stack>
    </BottomSheetModal>
  );
};
