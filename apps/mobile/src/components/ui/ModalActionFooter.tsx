import React from 'react';
import { IconButton } from './Actions';
import { Row } from './Layout';

export interface ModalActionFooterProps {
  cancelLabel: string;
  confirmLabel: string;
  isConfirmDisabled?: boolean;
  leftNode?: React.ReactNode;
  onCancel: () => void;
  onConfirm: () => void;
}

/** Compact icon-only modal footer (`leftNode` optional + `x` cancel + `check` confirm). */
export const ModalActionFooter: React.FC<ModalActionFooterProps> = ({
  cancelLabel,
  confirmLabel,
  isConfirmDisabled = false,
  leftNode,
  onCancel,
  onConfirm,
}) => (
  <Row justify={leftNode ? 'between' : 'end'} gap="sm">
    {leftNode ?? null}
    <Row gap="sm">
      <IconButton
        icon="x"
        variant="secondary"
        size="lg"
        iconSize="md"
        shape="rounded"
        accessibilityLabel={cancelLabel}
        onPress={onCancel}
      />
      <IconButton
        icon="check"
        variant="primary"
        size="lg"
        iconSize="md"
        shape="rounded"
        isDisabled={isConfirmDisabled}
        accessibilityLabel={confirmLabel}
        onPress={onConfirm}
      />
    </Row>
  </Row>
);
