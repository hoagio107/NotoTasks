import React from 'react';
import DateTimePicker, { type DateTimePickerEvent } from '@react-native-community/datetimepicker';

export interface NativeTimePickerProps {
  isVisible: boolean;
  value: Date;
  onConfirmTime: (date: Date) => void;
  onCancel: () => void;
}

export const NativeTimePicker: React.FC<NativeTimePickerProps> = ({
  isVisible,
  value,
  onConfirmTime,
  onCancel,
}) => {
  if (!isVisible) return null;

  const handleChange = (event: DateTimePickerEvent, selected?: Date) => {
    if (event.type === 'set' && selected) {
      onConfirmTime(selected);
      return;
    }
    onCancel();
  };

  return (
    <DateTimePicker
      value={value}
      mode="time"
      is24Hour
      display="default"
      onChange={handleChange}
    />
  );
};

