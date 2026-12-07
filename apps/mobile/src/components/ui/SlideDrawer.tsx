import React, { useEffect, useRef, useState } from 'react';
import {
  Animated,
  Modal,
  Pressable,
  StyleSheet,
  View,
  useWindowDimensions,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { IconButton } from './Actions';
import { AppText } from './AppText';
import { Divider, Row } from './Layout';
import { cn } from './utils';

const DRAWER_ANIM_MS = 220;
const DRAWER_WIDTH_RATIO = 0.84;
const DRAWER_MAX_WIDTH = 360;

const styles = StyleSheet.create({
  backdrop: {
    backgroundColor: 'rgba(15, 23, 42, 0.5)',
  },
});

export interface SlideDrawerProps {
  isVisible: boolean;
  side: 'left' | 'right';
  title?: string;
  headerRight?: React.ReactNode;
  onClose: () => void;
  children: React.ReactNode;
}

/**
 * Obsidian-style full-height animated slide drawer (left Vault Explorer / right Inspector).
 */
export const SlideDrawer: React.FC<SlideDrawerProps> = ({
  isVisible,
  side,
  title,
  headerRight,
  onClose,
  children,
}) => {
  const insets = useSafeAreaInsets();
  const { width: screenWidth } = useWindowDimensions();
  const drawerWidth = Math.min(Math.round(screenWidth * DRAWER_WIDTH_RATIO), DRAWER_MAX_WIDTH);
  const closedOffset = side === 'left' ? -drawerWidth : drawerWidth;

  const [isRendered, setIsRendered] = useState(isVisible);
  const translateX = useRef(new Animated.Value(closedOffset)).current;
  const backdropOpacity = useRef(new Animated.Value(0)).current;

  useEffect(() => {
    if (isVisible) {
      setIsRendered(true);
      translateX.setValue(closedOffset);
      Animated.parallel([
        Animated.timing(translateX, {
          toValue: 0,
          duration: DRAWER_ANIM_MS,
          useNativeDriver: true,
        }),
        Animated.timing(backdropOpacity, {
          toValue: 1,
          duration: DRAWER_ANIM_MS,
          useNativeDriver: true,
        }),
      ]).start();
      return;
    }
    Animated.parallel([
      Animated.timing(translateX, {
        toValue: closedOffset,
        duration: DRAWER_ANIM_MS,
        useNativeDriver: true,
      }),
      Animated.timing(backdropOpacity, {
        toValue: 0,
        duration: DRAWER_ANIM_MS,
        useNativeDriver: true,
      }),
    ]).start(({ finished }) => {
      if (finished) setIsRendered(false);
    });
  }, [isVisible, closedOffset, translateX, backdropOpacity]);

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
      <View className={cn('flex-1 flex-row', side === 'right' ? 'justify-end' : 'justify-start')}>
        <Animated.View
          style={[styles.backdrop, { opacity: backdropOpacity }]}
          className="absolute inset-0"
        >
          <Pressable className="flex-1" onPress={onClose} />
        </Animated.View>

        <Animated.View
          style={{
            width: drawerWidth,
            paddingTop: Math.max(insets.top, 24),
            paddingBottom: Math.max(insets.bottom, 12),
            transform: [{ translateX }],
          }}
          className={cn(
            'h-full bg-card',
            side === 'left' ? 'border-r border-border/70' : 'border-l border-border/70',
          )}
        >
          {title || headerRight ? (
            <>
              <Row justify="between" className="px-4 py-3">
                {title ? (
                  <AppText variant="subheading" weight="bold" isFlex numberOfLines={1}>
                    {title}
                  </AppText>
                ) : (
                  <View className="flex-1" />
                )}
                <Row gap="xs">
                  {headerRight}
                  <IconButton icon="x" size="sm" iconSize="sm" variant="ghost" onPress={onClose} />
                </Row>
              </Row>
              <Divider />
            </>
          ) : null}
          <View className="flex-1">{children}</View>
        </Animated.View>
      </View>
    </Modal>
  );
};
