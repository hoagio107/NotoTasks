import { IconLock, IconAlertCircle } from '@tabler/icons-react';
import { Text } from '@/components/ui/Text';
import { Input } from '@/components/ui/input';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

export const PRESET_QUESTIONS = [
  'What was the name of your first pet?',
  'In what city were you born?',
  'What was your childhood nickname?',
  'What is the name of your favorite book?',
];

export function SecurityRecoveryCard({
  diarySecurityQuestion,
  inputRecoveryAnswer,
  onInputChange,
  recoveryError,
  onCancel,
  onVerify,
}: {
  diarySecurityQuestion: string;
  inputRecoveryAnswer: string;
  onInputChange: (val: string) => void;
  recoveryError: string;
  onCancel: () => void;
  onVerify: () => void;
}) {
  return (
    <div className="border border-border rounded-xl divide-y divide-border bg-background shadow-sm text-sm">
      <div className="p-4 rounded-t-xl bg-muted/10">
        <h2 className="font-semibold text-base text-error-solid flex items-center gap-2">
          <IconAlertCircle className="w-4 h-4" /> Password Recovery
        </h2>
        <p className="text-muted-foreground mt-1">Answer your security question to reset your password.</p>
      </div>
      <div className="p-4 flex flex-col gap-4">
        {diarySecurityQuestion ? (
          <>
            <div className="flex flex-col gap-2">
              <Text className="font-medium">Security Question</Text>
              <Text className="text-muted-foreground bg-muted/30 p-3 rounded-lg border border-border">
                {diarySecurityQuestion}
              </Text>
            </div>
            <div className="flex flex-col gap-2">
              <Text className="font-medium">Your Answer</Text>
              <Input
                type="text"
                value={inputRecoveryAnswer}
                onChange={(e) => onInputChange(e.target.value)}
                placeholder="Enter your answer"
                onKeyDown={(e) => e.key === 'Enter' && onVerify()}
              />
              {recoveryError && <Text className="text-error-solid text-xs mt-1">{recoveryError}</Text>}
            </div>
            <div className="flex justify-end gap-2 mt-2">
              <Button variant="outline" onClick={onCancel}>
                Cancel
              </Button>
              <Button onClick={onVerify}>Verify Answer</Button>
            </div>
          </>
        ) : (
          <div className="text-center py-4">
            <Text className="text-muted-foreground">You did not set up a security question.</Text>
            <Button variant="outline" className="mt-4" onClick={onCancel}>
              Go Back
            </Button>
          </div>
        )}
      </div>
    </div>
  );
}

export function SecurityLockedCard({
  inputOldPassword,
  onInputChange,
  unlockError,
  onForgotPassword,
  onUnlock,
}: {
  inputOldPassword: string;
  onInputChange: (val: string) => void;
  unlockError: string;
  onForgotPassword: () => void;
  onUnlock: () => void;
}) {
  return (
    <div className="border border-border rounded-xl divide-y divide-border bg-background shadow-sm text-sm">
      <div className="p-4 rounded-t-xl bg-muted/10">
        <h2 className="font-semibold text-base flex items-center gap-2">
          <IconLock className="w-4 h-4" /> Security Locked
        </h2>
        <p className="text-muted-foreground mt-1">
          Please enter your current password to view or change security settings.
        </p>
      </div>
      <div className="p-4 flex flex-col gap-4">
        <div className="flex flex-col gap-2">
          <Text className="font-medium">Current Password</Text>
          <Input
            type="password"
            value={inputOldPassword}
            onChange={(e) => onInputChange(e.target.value)}
            placeholder="Enter current password"
            onKeyDown={(e) => e.key === 'Enter' && onUnlock()}
          />
          {unlockError && <Text className="text-error-solid text-xs mt-1">{unlockError}</Text>}
        </div>
        <div className="flex justify-between items-center mt-2">
          <Button variant="link" className="px-0" onClick={onForgotPassword}>
            Forgot Password?
          </Button>
          <Button onClick={onUnlock}>Unlock</Button>
        </div>
      </div>
    </div>
  );
}

export function PasswordConfigSection({
  isSettingNewPassword,
  isPasswordMismatch,
  newPassword,
  confirmPassword,
  onStartChangePassword,
  onNewPasswordChange,
  onConfirmPasswordChange,
}: {
  isSettingNewPassword: boolean;
  isPasswordMismatch: boolean;
  newPassword: string;
  confirmPassword: string;
  onStartChangePassword: () => void;
  onNewPasswordChange: (val: string) => void;
  onConfirmPasswordChange: (val: string) => void;
}) {
  const shouldShowMismatch = Boolean(isSettingNewPassword && isPasswordMismatch && newPassword && confirmPassword);

  return (
    <div className="flex flex-col gap-4 border-t border-border pt-4">
      <Text className="font-medium text-foreground text-base pb-2">Password Configuration</Text>

      {!isSettingNewPassword ? (
        <div className="flex flex-col items-start gap-3">
          <Text className="text-muted-foreground">Password protection is active.</Text>
          <Button variant="outline" onClick={onStartChangePassword}>
            Change Password
          </Button>
        </div>
      ) : (
        <div className="flex flex-col md:flex-row gap-4 w-full">
          <div className="flex-1 flex flex-col gap-2">
            <Text className="font-medium text-muted-foreground text-xs uppercase tracking-wider">New Password</Text>
            <Input
              type="password"
              value={newPassword}
              onChange={(e) => onNewPasswordChange(e.target.value)}
              placeholder="Enter new password"
            />
          </div>
          <div className="flex-1 flex flex-col gap-2">
            <Text className="font-medium text-muted-foreground text-xs uppercase tracking-wider">
              Confirm Password
            </Text>
            <Input
              type="password"
              value={confirmPassword}
              onChange={(e) => onConfirmPasswordChange(e.target.value)}
              placeholder="Retype new password"
            />
          </div>
        </div>
      )}
      {shouldShowMismatch && <Text className="text-error-solid text-xs">Passwords do not match.</Text>}
    </div>
  );
}

export function SecurityQuestionSection({
  selectQuestionValue,
  isCustomQuestion,
  question,
  answer,
  onSelectQuestionChange,
  onCustomQuestionChange,
  onAnswerChange,
}: {
  selectQuestionValue: string;
  isCustomQuestion: boolean;
  question: string;
  answer: string;
  onSelectQuestionChange: (val: string) => void;
  onCustomQuestionChange: (val: string) => void;
  onAnswerChange: (val: string) => void;
}) {
  return (
    <div className="flex flex-col gap-4 border-t border-border pt-4">
      <div className="pb-2">
        <Text className="font-medium text-foreground text-base">Password Recovery</Text>
        <Text className="text-muted-foreground mt-1">
          Set a security question to help you recover your diary if you forget your password.
        </Text>
      </div>

      <div className="flex flex-col gap-4 w-full">
        <div className="flex flex-col gap-2 w-full">
          <Text className="font-medium text-muted-foreground text-xs uppercase tracking-wider">Security Question</Text>
          <Select value={selectQuestionValue} onValueChange={onSelectQuestionChange}>
            <SelectTrigger className="w-full h-9">
              <SelectValue placeholder="Select a security question" />
            </SelectTrigger>
            <SelectContent>
              {PRESET_QUESTIONS.map((q) => (
                <SelectItem key={q} value={q}>
                  {q}
                </SelectItem>
              ))}
              <SelectItem value="custom">Custom question...</SelectItem>
            </SelectContent>
          </Select>

          {isCustomQuestion && (
            <Input
              type="text"
              className="mt-2"
              value={question}
              onChange={(e) => onCustomQuestionChange(e.target.value)}
              placeholder="Type your custom question here..."
            />
          )}
        </div>
        <div className="flex flex-col gap-2 w-full">
          <Text className="font-medium text-muted-foreground text-xs uppercase tracking-wider">Answer</Text>
          <Input
            type="text"
            value={answer}
            onChange={(e) => onAnswerChange(e.target.value)}
            placeholder="Your answer"
          />
        </div>
      </div>
    </div>
  );
}
