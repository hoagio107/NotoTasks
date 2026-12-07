import React from 'react';
import {
  Modal,
  ScrollView,
  StyleSheet,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';
import { IconButton } from './Actions';
import { AppText } from './AppText';
import { Divider, Row } from './Layout';
import { useKeyboardInset } from './useKeyboardInset';

const pageStyles = StyleSheet.create({
  fixedRegion: {
    flexShrink: 0,
  },
  scrollBody: {
    flex: 1,
    minHeight: 0,
  },
  scrollContent: {
    paddingBottom: 28,
  },
});

export interface PageModalProps {
  isVisible: boolean;
  onClose: () => void;
  title: string;
  headerRight?: React.ReactNode;
  footer?: React.ReactNode;
  overlays?: React.ReactNode;
  isKeyboardAvoiding?: boolean;
  children: React.ReactNode;
}

export const PageModal: React.FC<PageModalProps> = ({
  isVisible,
  onClose,
  title,
  headerRight,
  footer,
  overlays,
  isKeyboardAvoiding = true,
  children,
}) => {
  const insets = useSafeAreaInsets();
  const { keyboardHeight, isKeyboardVisible } = useKeyboardInset(
    isKeyboardAvoiding && isVisible,
    true,
  );
  const safeTop = insets.top;
  const safeBottom = isKeyboardVisible ? 10 : Math.max(insets.bottom, 14);

  return (
    <Modal
      visible={isVisible}
      transparent={false}
      statusBarTranslucent
      navigationBarTranslucent
      animationType="slide"
      onRequestClose={onClose}
    >
      <View
        collapsable={false}
        style={{
          paddingLeft: insets.left,
          paddingRight: insets.right,
          paddingBottom: keyboardHeight,
        }}
        className="flex-1 bg-background"
      >
        <View
          collapsable={false}
          style={[pageStyles.fixedRegion, { paddingTop: safeTop }]}
          className="bg-card"
        >
          <Row justify="between" gap="sm" className="px-4 py-3">
            <Row gap="sm" isFlex>
              <IconButton
                icon="chevron-left"
                size="md"
                iconSize="md"
                variant="secondary"
                onPress={onClose}
              />
              <AppText variant="heading" weight="bold" isFlex numberOfLines={1}>
                {title}
              </AppText>
            </Row>
            {headerRight ? <Row gap="xs">{headerRight}</Row> : null}
          </Row>
          <Divider />
        </View>

        <ScrollView
          style={pageStyles.scrollBody}
          contentContainerStyle={pageStyles.scrollContent}
          showsVerticalScrollIndicator={false}
          keyboardShouldPersistTaps="handled"
        >
          {children}
        </ScrollView>

        {footer ? (
          <View
            collapsable={false}
            style={[pageStyles.fixedRegion, { paddingBottom: safeBottom }]}
            className="bg-card"
          >
            <Divider />
            <View className="px-4 pt-3">{footer}</View>
          </View>
        ) : null}
      </View>
      {overlays}
    </Modal>
  );
};
