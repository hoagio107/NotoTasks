import React from 'react';
import {
  Animated,
  Modal,
  Pressable,
  ScrollView,
  StyleSheet,
  View,
  useWindowDimensions,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { IconButton, AppButton } from './Actions';
import { AppText } from './AppText';
import { Divider, Row } from './Layout';
import { useDrawerSlideAnimation } from './useDrawerSlideAnimation';
import { useKeyboardInset } from './useKeyboardInset';
import { cn } from './utils';

const overlayStyles = StyleSheet.create({
  backdrop: {
    backgroundColor: 'rgba(15, 23, 42, 0.48)',
  },
  sheetHandle: {
    width: 40,
    height: 4,
    borderRadius: 999,
    alignSelf: 'center',
    marginTop: 10,
    marginBottom: 2,
  },
  fixedRegion: {
    flexShrink: 0,
  },
  bodyContainer: {
    flexShrink: 1,
    minHeight: 0,
  },
});

export interface BottomSheetModalProps {
  isVisible: boolean;
  onClose: () => void;
  title?: string;
  headerRight?: React.ReactNode;
  showCloseButton?: boolean;
  footer?: React.ReactNode;
  overlays?: React.ReactNode;
  variant?: 'sheet' | 'dialog';
  heightPreset?: 'auto' | 'half' | 'tall';
  isScrollable?: boolean;
  isKeyboardAvoiding?: boolean;
  children: React.ReactNode;
}

const PRESET_HEIGHT_RATIO: Record<NonNullable<BottomSheetModalProps['heightPreset']>, number> = {
  auto: 0.9,
  half: 0.68,
  tall: 0.88,
};

interface SheetHeaderProps {
  title?: string;
  headerRight?: React.ReactNode;
  showCloseButton: boolean;
  showHandle: boolean;
  onClose: () => void;
}

const SheetHeader: React.FC<SheetHeaderProps> = ({
  title,
  headerRight,
  showCloseButton,
  showHandle,
  onClose,
}) => {
  const hasTrailing = Boolean(headerRight) || showCloseButton;
  if (!title && !hasTrailing && !showHandle) return null;
  return (
    <View style={overlayStyles.fixedRegion}>
      {showHandle ? <View style={overlayStyles.sheetHandle} className="bg-border" /> : null}
      {title || hasTrailing ? (
        <>
          <Row justify="between" className="px-5 py-3.5">
            {title ? (
              <AppText variant="subheading" weight="bold" isFlex numberOfLines={1}>
                {title}
              </AppText>
            ) : (
              <View className="flex-1" />
            )}
            {hasTrailing ? (
              <Row gap="xs">
                {headerRight}
                {showCloseButton ? (
                  <IconButton icon="x" size="sm" iconSize="sm" variant="secondary" onPress={onClose} />
                ) : null}
              </Row>
            ) : null}
          </Row>
          <Divider />
        </>
      ) : null}
    </View>
  );
};

const SheetBodyContent: React.FC<{ isScrollable: boolean; children: React.ReactNode }> = ({
  isScrollable,
  children,
}) =>
  isScrollable ? (
    <ScrollView
      style={overlayStyles.bodyContainer}
      showsVerticalScrollIndicator={false}
      keyboardShouldPersistTaps="handled"
      bounces={false}
    >
      {children}
    </ScrollView>
  ) : (
    <View style={overlayStyles.bodyContainer}>{children}</View>
  );

const SheetFooterBlock: React.FC<{ footer: React.ReactNode; bottomPadding: number }> = ({
  footer,
  bottomPadding,
}) => (
  <View
    collapsable={false}
    style={[overlayStyles.fixedRegion, { paddingBottom: bottomPadding }]}
    className="bg-card"
  >
    <Divider />
    <View className="px-5 pt-3.5">{footer}</View>
  </View>
);

function computeSheetMetrics(params: {
  isSheet: boolean;
  heightPreset: NonNullable<BottomSheetModalProps['heightPreset']>;
  windowHeight: number;
  insetTop: number;
  insetBottom: number;
  keyboardHeight: number;
  isKeyboardVisible: boolean;
}) {
  const safeTop = Math.max(params.insetTop, 24);
  const safeBottom = Math.max(params.insetBottom, 18);
  const effectiveBottom = params.isKeyboardVisible ? 10 : safeBottom;
  const ratio = params.isSheet ? PRESET_HEIGHT_RATIO[params.heightPreset] : 0.84;
  const availableHeight = Math.max(220, params.windowHeight - safeTop - params.keyboardHeight);
  const maxCardHeight = Math.round(availableHeight * (params.isKeyboardVisible ? 0.96 : ratio));
  return {
    maxCardHeight,
    footerBottomPadding: params.isSheet ? effectiveBottom : 14,
    cardBottomPadding: params.isSheet ? effectiveBottom : undefined,
  };
}

export const BottomSheetModal: React.FC<BottomSheetModalProps> = ({
  isVisible,
  onClose,
  title,
  headerRight,
  showCloseButton = true,
  footer,
  overlays,
  variant = 'sheet',
  heightPreset = 'auto',
  isScrollable = false,
  isKeyboardAvoiding = true,
  children,
}) => {
  const insets = useSafeAreaInsets();
  const { height: windowHeight } = useWindowDimensions();
  const { keyboardHeight, isKeyboardVisible } = useKeyboardInset(
    isKeyboardAvoiding && isVisible,
    true,
  );
  const isSheet = variant === 'sheet';
  const metrics = computeSheetMetrics({
    isSheet,
    heightPreset,
    windowHeight,
    insetTop: insets.top,
    insetBottom: insets.bottom,
    keyboardHeight,
    isKeyboardVisible,
  });
  const slideAnim = useDrawerSlideAnimation(isVisible, isSheet ? 'up' : 'fade', metrics.maxCardHeight);

  if (!slideAnim.isRendered) return null;

  const cardBottomStyle =
    !footer && metrics.cardBottomPadding ? { paddingBottom: metrics.cardBottomPadding } : undefined;

  return (
    <Modal
      visible={slideAnim.isRendered}
      transparent
      statusBarTranslucent
      navigationBarTranslucent
      animationType="none"
      onRequestClose={onClose}
    >
      <View
        collapsable={false}
        style={keyboardHeight > 0 ? { paddingBottom: keyboardHeight } : undefined}
        className={cn(
          'flex-1',
          isSheet ? 'justify-end' : 'justify-center items-center px-5',
        )}
      >
        <Animated.View
          style={[overlayStyles.backdrop, { opacity: slideAnim.backdropOpacity }]}
          className="absolute inset-0"
        >
          <Pressable className="flex-1" onPress={onClose} />
        </Animated.View>
        <Animated.View
          collapsable={false}
          style={[
            { maxHeight: metrics.maxCardHeight, transform: [{ translateY: slideAnim.translateY }] },
            cardBottomStyle,
          ]}
          className={cn(
            'bg-card overflow-hidden',
            isSheet
              ? 'w-full rounded-t-3xl border-t border-border/70'
              : 'w-full max-w-md rounded-3xl border border-border/70',
          )}
        >
          <SheetHeader
            title={title}
            headerRight={headerRight}
            showCloseButton={showCloseButton}
            showHandle={isSheet}
            onClose={onClose}
          />
          <SheetBodyContent isScrollable={isScrollable}>{children}</SheetBodyContent>
          {footer ? (
            <SheetFooterBlock footer={footer} bottomPadding={metrics.footerBottomPadding} />
          ) : null}
        </Animated.View>
      </View>
      {overlays}
    </Modal>
  );
};

export interface ConfirmDialogProps {
  isVisible: boolean;
  title: string;
  message?: string;
  confirmLabel: string;
  cancelLabel: string;
  isDestructive?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export const ConfirmDialog: React.FC<ConfirmDialogProps> = ({
  isVisible,
  title,
  message,
  confirmLabel,
  cancelLabel,
  isDestructive = false,
  onConfirm,
  onCancel,
}) => (
  <BottomSheetModal isVisible={isVisible} onClose={onCancel} variant="dialog" isKeyboardAvoiding={false}>
    <View className="p-5 gap-3">
      <AppText variant="heading" weight="semibold">
        {title}
      </AppText>
      {message ? (
        <AppText variant="body" tone="muted" className="leading-5">
          {message}
        </AppText>
      ) : null}
      <Row gap="sm" className="mt-2">
        <AppButton label={cancelLabel} variant="secondary" size="md" onPress={onCancel} className="flex-1" />
        <AppButton
          label={confirmLabel}
          variant={isDestructive ? 'destructive' : 'primary'}
          size="md"
          onPress={onConfirm}
          className="flex-1"
        />
      </Row>
    </View>
  </BottomSheetModal>
);
