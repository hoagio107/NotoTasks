import React from 'react';
import {
  BottomSheetModal,
  IconButton,
  ModalActionFooter,
  NativeTimePicker,
} from '@/components/ui';
import { useAppStrings, type AppStrings } from '@/i18n';
import { CustomReminderSubView, ReminderSubView } from './DateTimeSubViews';
import { DurationSubView } from './DurationSubView';
import { MainDateTimeContent } from './MainDateTimeContent';
import { RepeatSubView } from './RepeatDurationSubViews';
import { MobileCustomRepeatModal } from './repeat/MobileCustomRepeatModal';
import {
  useDateTimeDraft,
  type DateTimeDraftInputProps,
  type DateTimePickerSavePayload,
  type PickerView,
} from './useDateTimeDraft';

export type { DateTimePickerSavePayload };
export type MobileDateTimePickerModalProps = DateTimeDraftInputProps;

function getPickerViewTitle(view: PickerView, t: AppStrings): string {
  switch (view) {
    case 'reminder':
      return t.reminders.modalTitle;
    case 'custom_reminder':
      return t.reminders.customTitle;
    case 'repeat':
      return t.repeat.modalTitle;
    case 'duration':
      return t.duration.modalTitle;
    case 'main':
    default:
      return t.datePicker.dateHeader;
  }
}

function shouldShowPickerFooter(view: PickerView, initialView: PickerView): boolean {
  return (
    view === 'main' ||
    view === 'reminder' ||
    view === 'duration' ||
    (initialView === 'repeat' && view === 'repeat')
  );
}

const DateTimePickerBody: React.FC<{
  draft: ReturnType<typeof useDateTimeDraft>;
  initialView: PickerView;
}> = ({ draft, initialView }) => {
  const anchorForReminders = draft.draftEnd ?? draft.draftStart;
  if (draft.view === 'main') {
    return (
      <MainDateTimeContent
        draftStart={draft.draftStart}
        draftEnd={draft.draftEnd}
        isMultiDay={draft.isMultiDay}
        isLunar={draft.isLunar}
        onToggleMultiDay={(enabled) => {
          draft.setIsMultiDay(enabled);
          if (!enabled && draft.draftStart !== undefined) {
            draft.handlePickCalendarDate(draft.draftStart);
          }
        }}
        onSelectShortcut={draft.handleSelectShortcut}
        onPickCalendarDate={draft.handlePickCalendarDate}
      />
    );
  }
  if (draft.view === 'reminder') {
    return (
      <ReminderSubView
        reminders={draft.draftReminders}
        dueDate={anchorForReminders}
        hasTime={draft.draftHasTime}
        onChangeReminders={draft.setDraftReminders}
        onOpenCustom={() => draft.setView('custom_reminder')}
      />
    );
  }
  if (draft.view === 'custom_reminder') {
    return (
      <CustomReminderSubView
        dueDate={anchorForReminders}
        hasTime={draft.draftHasTime}
        existingReminders={draft.draftReminders}
        onConfirm={draft.handleAddCustomReminder}
        onCancel={() => draft.setView('reminder')}
      />
    );
  }
  if (draft.view === 'repeat') {
    return (
      <RepeatSubView
        repeatConfig={draft.draftRepeat}
        scheduledDate={draft.draftStart}
        onSelect={(cfg) => {
          draft.setDraftRepeat(cfg);
          if (initialView === 'main') draft.setView('main');
        }}
        onOpenCustomRepeat={() => draft.setIsCustomRepeatVisible(true)}
      />
    );
  }
  return (
    <DurationSubView
      duration={draft.draftDuration}
      onChangeDuration={draft.setDraftDuration}
      onSelectQuick={(dur) => {
        if (initialView === 'duration') {
          draft.handleSave({ duration: dur });
          return;
        }
        draft.setDraftDuration(dur);
        draft.setView('main');
      }}
    />
  );
};

export const MobileDateTimePickerModal: React.FC<MobileDateTimePickerModalProps> = (props) => {
  const { isVisible, initialView = 'main', onClose } = props;
  const t = useAppStrings();
  const draft = useDateTimeDraft(props);
  const showBackChevron = draft.view !== initialView;
  const showSaveFooter = shouldShowPickerFooter(draft.view, initialView);

  const renderHeaderRight = () => {
    if (showBackChevron) {
      return (
        <IconButton
          icon="chevron-left"
          size="sm"
          iconSize="sm"
          onPress={() => draft.setView(draft.view === 'custom_reminder' ? 'reminder' : initialView)}
        />
      );
    }
    if (draft.view === 'main') {
      return (
        <IconButton
          icon={draft.isLunar ? 'moon' : 'sun'}
          size="sm"
          iconSize="sm"
          variant={draft.isLunar ? 'softPrimary' : 'ghost'}
          tone={draft.isLunar ? 'primary' : 'muted'}
          accessibilityLabel={draft.isLunar ? t.datePicker.lunarMode : t.datePicker.solarMode}
          onPress={() => draft.setIsLunar((prev) => !prev)}
        />
      );
    }
    return undefined;
  };

  const renderFooterLeft = () => {
    if (draft.view === 'main' && draft.draftStart !== undefined) {
      return (
        <IconButton
          icon="rotate-ccw"
          variant="softDestructive"
          tone="destructive"
          size="lg"
          iconSize="md"
          shape="rounded"
          accessibilityLabel={t.common.clear}
          onPress={() => draft.handlePickCalendarDate(undefined)}
        />
      );
    }
    if (draft.view === 'duration' && draft.draftDuration !== undefined) {
      return (
        <IconButton
          icon="rotate-ccw"
          variant="softDestructive"
          tone="destructive"
          size="lg"
          iconSize="md"
          shape="rounded"
          accessibilityLabel={t.common.clear}
          onPress={() => {
            if (initialView === 'duration') {
              draft.handleSave({ duration: undefined });
              return;
            }
            draft.setDraftDuration(undefined);
          }}
        />
      );
    }
    return undefined;
  };

  const handleFooterConfirm = () => {
    if (draft.view !== initialView && initialView === 'main') {
      draft.setView('main');
      return;
    }
    draft.handleSave();
  };

  const handleFooterCancel = () => {
    if (draft.view !== initialView && initialView === 'main') {
      draft.setView('main');
      return;
    }
    onClose();
  };

  return (
    <>
      <BottomSheetModal
        isVisible={isVisible && !draft.isCustomRepeatVisible}
        onClose={onClose}
        title={getPickerViewTitle(draft.view, t)}
        isScrollable
        heightPreset="auto"
        headerRight={renderHeaderRight()}
        footer={
          showSaveFooter ? (
            <ModalActionFooter
              cancelLabel={t.common.cancel}
              confirmLabel={t.common.save}
              leftNode={renderFooterLeft()}
              onCancel={handleFooterCancel}
              onConfirm={handleFooterConfirm}
            />
          ) : undefined
        }
      >
        <DateTimePickerBody draft={draft} initialView={initialView} />
      </BottomSheetModal>

      <MobileCustomRepeatModal
        isVisible={draft.isCustomRepeatVisible}
        initialConfig={draft.draftRepeat}
        anchorDate={draft.draftStart}
        onClose={() => draft.setIsCustomRepeatVisible(false)}
        onSave={(cfg) => {
          draft.setIsCustomRepeatVisible(false);
          if (initialView === 'repeat') {
            draft.handleSave({ repeatConfig: cfg });
            return;
          }
          draft.setDraftRepeat(cfg);
          draft.setView('main');
        }}
      />

      <NativeTimePicker
        isVisible={draft.isTimePickerVisible}
        value={draft.draftStart ? new Date(draft.draftStart) : new Date()}
        onConfirmTime={draft.handleConfirmTime}
        onCancel={() => draft.setIsTimePickerVisible(false)}
      />
    </>
  );
};
