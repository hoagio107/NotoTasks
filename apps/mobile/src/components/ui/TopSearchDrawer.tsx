import React, { useEffect, useRef } from 'react';
import { Animated, Modal, Pressable, StyleSheet, View } from 'react-native';
import type { TextInput } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { IconButton } from './Actions';
import { AppInput } from './AppInput';
import { Row } from './Layout';
import { useDrawerSlideAnimation } from './useDrawerSlideAnimation';

const SEARCH_DRAWER_OFFSET_PX = 200;
const FOCUS_DELAY_MS = 120;

const drawerStyles = StyleSheet.create({
  backdrop: {
    backgroundColor: 'rgba(15, 23, 42, 0.42)',
  },
});

export interface TopSearchDrawerProps {
  isVisible: boolean;
  value: string;
  placeholder: string;
  closeAccessibilityLabel: string;
  onChangeText: (text: string) => void;
  onClose: () => void;
}

export const TopSearchDrawer: React.FC<TopSearchDrawerProps> = ({
  isVisible,
  value,
  placeholder,
  closeAccessibilityLabel,
  onChangeText,
  onClose,
}) => {
  const insets = useSafeAreaInsets();
  const safeTop = Math.max(insets.top, 24);
  const inputRef = useRef<TextInput>(null);
  const { isRendered, backdropOpacity, translateY } = useDrawerSlideAnimation(
    isVisible,
    'down',
    SEARCH_DRAWER_OFFSET_PX,
  );

  useEffect(() => {
    if (!isVisible) return undefined;
    const timer = setTimeout(() => {
      inputRef.current?.focus();
    }, FOCUS_DELAY_MS);
    return () => clearTimeout(timer);
  }, [isVisible]);

  if (!isRendered) return null;

  return (
    <Modal
      visible={isRendered}
      transparent
      statusBarTranslucent
      navigationBarTranslucent
      animationType="none"
      onRequestClose={onClose}
    >
      <View className="flex-1">
        <Animated.View
          style={[drawerStyles.backdrop, { opacity: backdropOpacity }]}
          className="absolute inset-0"
        >
          <Pressable className="flex-1" onPress={onClose} />
        </Animated.View>

        <Animated.View
          style={{ paddingTop: safeTop + 8, transform: [{ translateY }] }}
          className="w-full bg-card rounded-b-3xl border-b border-border/70 px-4 pb-3.5"
        >
          <Row gap="xs">
            <AppInput
              inputRef={inputRef}
              value={value}
              onChangeText={onChangeText}
              placeholder={placeholder}
              variant="filled"
              leadingIcon="search"
              onClear={() => onChangeText('')}
              returnKeyType="search"
              onSubmitEditing={onClose}
              className="flex-1"
            />
            <IconButton
              icon="x"
              size="sm"
              iconSize="sm"
              variant="secondary"
              accessibilityLabel={closeAccessibilityLabel}
              onPress={onClose}
            />
          </Row>
        </Animated.View>
      </View>
    </Modal>
  );
};
