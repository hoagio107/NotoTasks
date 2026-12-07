import { useState, useEffect } from 'react';
import { IconShieldCheck, IconAlertCircle } from '@tabler/icons-react';
import { Text } from '@/components/ui/Text';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import {
  PRESET_QUESTIONS,
  PasswordConfigSection,
  SecurityLockedCard,
  SecurityQuestionSection,
  SecurityRecoveryCard,
} from './SettingsSecuritySections';

const SAVE_FEEDBACK_MS = 3000;

interface SettingsSecurityTabProps {
  diaryPassword?: string;
  onUpdateDiaryPassword: (val: string) => void;
  diarySecurityQuestion?: string;
  onUpdateDiarySecurityQuestion: (val: string) => void;
  diarySecurityAnswer?: string;
  onUpdateDiarySecurityAnswer: (val: string) => void;
}

function checkCanSaveSecurity(params: {
  enablePassword: boolean;
  isSettingNewPassword: boolean;
  newPassword: string;
  confirmPassword: string;
  isCustomQuestion: boolean;
  question: string;
  selectQuestionValue: string;
  answer: string;
}): boolean {
  const {
    enablePassword,
    isSettingNewPassword,
    newPassword,
    confirmPassword,
    isCustomQuestion,
    question,
    selectQuestionValue,
    answer,
  } = params;

  if (!enablePassword) return true;
  const hasValidPassword = !isSettingNewPassword || (newPassword.length > 0 && newPassword === confirmPassword);
  const hasValidQuestion = isCustomQuestion
    ? question.trim().length > 0
    : selectQuestionValue !== '' && selectQuestionValue !== 'custom';
  return hasValidPassword && hasValidQuestion && answer.trim().length > 0;
}

export function SettingsSecurityTab({
  diaryPassword = '',
  onUpdateDiaryPassword,
  diarySecurityQuestion = '',
  onUpdateDiarySecurityQuestion,
  diarySecurityAnswer = '',
  onUpdateDiarySecurityAnswer,
}: SettingsSecurityTabProps) {
  const [isUnlocked, setIsUnlocked] = useState(!diaryPassword);
  const [isRecovering, setIsRecovering] = useState(false);
  const [inputOldPassword, setInputOldPassword] = useState('');
  const [unlockError, setUnlockError] = useState('');
  const [inputRecoveryAnswer, setInputRecoveryAnswer] = useState('');
  const [recoveryError, setRecoveryError] = useState('');

  const isInitialCustom = diarySecurityQuestion ? !PRESET_QUESTIONS.includes(diarySecurityQuestion) : false;

  const [enablePassword, setEnablePassword] = useState(Boolean(diaryPassword));
  const [isChangingPassword, setIsChangingPassword] = useState(false);
  const [isCustomQuestion, setIsCustomQuestion] = useState(isInitialCustom);
  const [selectQuestionValue, setSelectQuestionValue] = useState(
    isInitialCustom ? 'custom' : diarySecurityQuestion || '',
  );
  const [newPassword, setNewPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');
  const [question, setQuestion] = useState(isInitialCustom ? diarySecurityQuestion : '');
  const [answer, setAnswer] = useState(diarySecurityAnswer);
  const [isSaved, setIsSaved] = useState(false);

  useEffect(() => {
    if (!diaryPassword) {
      setIsUnlocked(true);
      setEnablePassword(false);
      setIsChangingPassword(false);
      setNewPassword('');
      setConfirmPassword('');
    } else {
      setEnablePassword(true);
    }
  }, [diaryPassword]);

  const showSavedFeedback = () => {
    setIsSaved(true);
    setTimeout(() => setIsSaved(false), SAVE_FEEDBACK_MS);
  };

  const handleUnlock = () => {
    if (inputOldPassword === diaryPassword) {
      setIsUnlocked(true);
      setUnlockError('');
    } else {
      setUnlockError('Incorrect password');
    }
  };

  const handleRecovery = () => {
    if (inputRecoveryAnswer.trim().toLowerCase() === diarySecurityAnswer.trim().toLowerCase()) {
      setIsUnlocked(true);
      setIsRecovering(false);
      setRecoveryError('');
      setNewPassword('');
      setConfirmPassword('');
      setEnablePassword(false);
      onUpdateDiaryPassword('');
    } else {
      setRecoveryError('Incorrect answer');
    }
  };

  const handleApplySecurity = () => {
    if (!enablePassword) {
      onUpdateDiaryPassword('');
      onUpdateDiarySecurityQuestion('');
      onUpdateDiarySecurityAnswer('');
      setNewPassword('');
      setConfirmPassword('');
      setIsChangingPassword(false);
      showSavedFeedback();
      return;
    }

    if (isChangingPassword || !diaryPassword) {
      if (!newPassword || newPassword !== confirmPassword) return;
      onUpdateDiaryPassword(newPassword);
    }

    onUpdateDiarySecurityQuestion(isCustomQuestion ? question : selectQuestionValue);
    onUpdateDiarySecurityAnswer(answer);
    showSavedFeedback();
    setIsChangingPassword(false);
  };

  if (!isUnlocked) {
    return isRecovering ? (
      <SecurityRecoveryCard
        diarySecurityQuestion={diarySecurityQuestion}
        inputRecoveryAnswer={inputRecoveryAnswer}
        onInputChange={setInputRecoveryAnswer}
        recoveryError={recoveryError}
        onCancel={() => {
          setIsRecovering(false);
          setRecoveryError('');
        }}
        onVerify={handleRecovery}
      />
    ) : (
      <SecurityLockedCard
        inputOldPassword={inputOldPassword}
        onInputChange={setInputOldPassword}
        unlockError={unlockError}
        onForgotPassword={() => setIsRecovering(true)}
        onUnlock={handleUnlock}
      />
    );
  }

  const isSettingNewPassword = !diaryPassword || isChangingPassword;
  const canSave = checkCanSaveSecurity({
    enablePassword,
    isSettingNewPassword,
    newPassword,
    confirmPassword,
    isCustomQuestion,
    question,
    selectQuestionValue,
    answer,
  });

  return (
    <div className="border border-border rounded-xl divide-y divide-border bg-background shadow-sm text-sm flex flex-col">
      <div className="p-4 rounded-t-xl bg-muted/10">
        <h2 className="font-semibold text-base flex items-center gap-2 text-green-500">
          <IconShieldCheck className="w-4 h-4" /> <span className="text-foreground">Diary Security</span>
        </h2>
        <p className="text-muted-foreground mt-1">Protect your diary with a password and set up a recovery method.</p>
      </div>

      <div className="p-4 flex flex-col gap-6">
        <div className="flex items-center justify-between">
          <div>
            <Text className="font-medium text-foreground text-base">Enable Password Protection</Text>
            <Text className="text-muted-foreground text-xs mt-1">Require a password to open this application.</Text>
          </div>
          <Switch checked={enablePassword} onCheckedChange={setEnablePassword} />
        </div>

        {enablePassword && (
          <>
            <PasswordConfigSection
              isSettingNewPassword={isSettingNewPassword}
              isPasswordMismatch={newPassword !== confirmPassword}
              newPassword={newPassword}
              confirmPassword={confirmPassword}
              onStartChangePassword={() => setIsChangingPassword(true)}
              onNewPasswordChange={setNewPassword}
              onConfirmPasswordChange={setConfirmPassword}
            />

            <SecurityQuestionSection
              selectQuestionValue={selectQuestionValue}
              isCustomQuestion={isCustomQuestion}
              question={question}
              answer={answer}
              onSelectQuestionChange={(val) => {
                setSelectQuestionValue(val);
                if (val === 'custom') {
                  setIsCustomQuestion(true);
                } else {
                  setIsCustomQuestion(false);
                  setQuestion('');
                }
              }}
              onCustomQuestionChange={setQuestion}
              onAnswerChange={setAnswer}
            />
          </>
        )}

        {!enablePassword && diaryPassword && (
          <div className="p-3 bg-warning-secondary/10 border border-warning-secondary/20 rounded-lg mt-2">
            <Text className="text-warning-primary text-sm font-medium flex items-center gap-2">
              <IconAlertCircle className="w-4 h-4" />
              Warning: Saving will remove your password and security question.
            </Text>
          </div>
        )}

        <div className="flex justify-end items-center gap-4 mt-2">
          {isSaved && <Text className="text-green-500 font-medium">Applied successfully</Text>}
          <Button onClick={handleApplySecurity} disabled={!canSave}>
            Apply Security Settings
          </Button>
        </div>
      </div>
    </div>
  );
}
