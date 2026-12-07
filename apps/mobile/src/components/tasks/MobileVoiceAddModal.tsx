import React from 'react';
import type { VoiceRecognitionStatus } from '@modules/noto-voice/src/NotoVoiceModule';
import {
  AppIcon,
  AppInput,
  AppText,
  BottomSheetModal,
  IconButton,
  ProgressBar,
  Row,
  Stack,
  Surface,
} from '@/components/ui';
import { useVoiceCaptureStore, useVoiceTaskCapture } from '@/hooks/useVoiceTaskCapture';
import { useAppStrings } from '@/i18n';
import { VoiceParsedPreviewCard } from './VoiceParsedPreviewCard';

export interface MobileVoiceAddModalProps {
  onOpenTaskEditor: (taskId: string) => void;
}

function resolveVoiceStatusText(
  voiceStatus: VoiceRecognitionStatus,
  errorMessage: string | null,
  t: ReturnType<typeof useAppStrings>,
): string {
  if (errorMessage) return errorMessage;
  if (voiceStatus === 'listening') return t.voice.listeningPrompt;
  if (voiceStatus === 'processing') return t.voice.processingPrompt;
  return t.voice.idlePrompt;
}

function resolveStatusTone(
  isListening: boolean,
  errorMessage: string | null,
): 'destructive' | 'primary' | 'muted' {
  if (errorMessage) return 'destructive';
  return isListening ? 'primary' : 'muted';
}

const VoiceSavedBanner: React.FC<{
  savedTitle: string;
  onUndo: () => void;
}> = ({ savedTitle, onUndo }) => {
  const t = useAppStrings();
  return (
    <Surface variant="successSoft" radius="lg" padding="sm">
      <Row justify="between" gap="sm">
        <Row isFlex gap="xs">
          <AppIcon name="check-circle" size="sm" tone="success" />
          <AppText variant="caption" tone="success" weight="semibold" isFlex numberOfLines={1}>
            {t.voice.savedToast(savedTitle)}
          </AppText>
        </Row>
        <IconButton
          icon="rotate-ccw"
          variant="outline"
          size="sm"
          iconSize="xs"
          shape="rounded"
          accessibilityLabel={t.voice.undoAction}
          onPress={onUndo}
        />
      </Row>
    </Surface>
  );
};

const VoiceStatusRow: React.FC<{
  isListening: boolean;
  statusText: string;
  statusTone: 'destructive' | 'primary' | 'muted';
  isAutoSaveCounting: boolean;
  autoSaveProgress: number;
  listenLabel: string;
  onToggleListening: () => void;
}> = ({
  isListening,
  statusText,
  statusTone,
  isAutoSaveCounting,
  autoSaveProgress,
  listenLabel,
  onToggleListening,
}) => {
  const t = useAppStrings();
  return (
    <Row justify="between" gap="sm">
      <IconButton
        icon={isListening ? 'mic' : 'mic-off'}
        size="lg"
        iconSize="lg"
        variant={isListening ? 'primary' : 'softPrimary'}
        tone={isListening ? 'onPrimary' : 'primary'}
        accessibilityLabel={listenLabel}
        onPress={onToggleListening}
      />
      <Stack isFlex gap="xs">
        <AppText variant="body" weight="medium" tone={statusTone}>
          {statusText}
        </AppText>
        {isAutoSaveCounting ? (
          <Stack gap="xs">
            <AppText variant="caption" tone="primary">
              {t.voice.autoSavingHint}
            </AppText>
            <ProgressBar progress={autoSaveProgress} tone="primary" />
          </Stack>
        ) : null}
      </Stack>
    </Row>
  );
};

export const MobileVoiceAddModal: React.FC<MobileVoiceAddModalProps> = ({ onOpenTaskEditor }) => {
  const t = useAppStrings();
  const isOpen = useVoiceCaptureStore((s) => s.isOpen);
  const closeVoiceCapture = useVoiceCaptureStore((s) => s.closeVoiceCapture);
  const voice = useVoiceTaskCapture(closeVoiceCapture);

  const isListening = voice.voiceStatus === 'listening';
  const statusText = resolveVoiceStatusText(voice.voiceStatus, voice.errorMessage, t);
  const statusTone = resolveStatusTone(isListening, voice.errorMessage);
  const hasTranscript = voice.transcript.trim().length > 0;
  const listenLabel = isListening ? t.voice.stopListening : t.voice.tapToSpeak;
  const toggleListening = isListening ? voice.stopListening : () => void voice.startListening();

  const handleEditSavedOrDraft = async () => {
    const targetId = voice.savedTaskId ?? (await voice.saveNow());
    closeVoiceCapture();
    if (targetId) onOpenTaskEditor(targetId);
  };

  const handleSaveAndClose = () => {
    void voice.saveNow().then((id) => {
      if (id) closeVoiceCapture();
    });
  };

  return (
    <BottomSheetModal
      isVisible={isOpen}
      title={t.voice.modalTitle}
      isScrollable
      onClose={closeVoiceCapture}
      footer={
        <Row justify="end" gap="sm">
          <IconButton
            icon={isListening ? 'mic-off' : 'mic'}
            variant="secondary"
            size="lg"
            iconSize="md"
            shape="rounded"
            accessibilityLabel={listenLabel}
            onPress={toggleListening}
          />
          <IconButton
            icon="edit"
            variant="outline"
            size="lg"
            iconSize="md"
            shape="rounded"
            isDisabled={!hasTranscript}
            accessibilityLabel={t.voice.editTask}
            onPress={() => void handleEditSavedOrDraft()}
          />
          <IconButton
            icon="check"
            variant="primary"
            size="lg"
            iconSize="md"
            shape="rounded"
            isDisabled={!hasTranscript || Boolean(voice.savedTaskId)}
            accessibilityLabel={t.voice.saveNow}
            onPress={handleSaveAndClose}
          />
        </Row>
      }
    >
      <Stack gap="md" className="p-4">
        <VoiceStatusRow
          isListening={isListening}
          statusText={statusText}
          statusTone={statusTone}
          isAutoSaveCounting={voice.isAutoSaveCounting}
          autoSaveProgress={voice.autoSaveProgress}
          listenLabel={listenLabel}
          onToggleListening={toggleListening}
        />

        <AppInput
          value={voice.transcript}
          onChangeText={voice.onChangeTranscript}
          placeholder={t.voice.transcriptPlaceholder}
          variant="filled"
          isMultiline
        />

        {hasTranscript ? <VoiceParsedPreviewCard parsedTask={voice.parsedTask} /> : null}
        {voice.savedTitle ? (
          <VoiceSavedBanner savedTitle={voice.savedTitle} onUndo={() => void voice.undoSaved()} />
        ) : null}
      </Stack>
    </BottomSheetModal>
  );
};
