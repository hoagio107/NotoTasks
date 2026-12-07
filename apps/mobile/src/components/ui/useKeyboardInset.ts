import { useEffect, useRef, useState } from 'react';
import { Dimensions, Keyboard, Platform, type KeyboardEvent } from 'react-native';

export interface KeyboardInsetState {
  keyboardHeight: number;
  isKeyboardVisible: boolean;
}

function readCurrentKeyboardMetricsHeight(): number {
  const metrics = Keyboard.metrics?.();
  return metrics && typeof metrics.height === 'number' && metrics.height > 0
    ? Math.round(metrics.height)
    : 0;
}

function resolveKeyboardState(
  rawHeight: number,
  isInsideModal: boolean,
  maxWindowHeightRef: React.MutableRefObject<number>,
): KeyboardInsetState {
  if (rawHeight <= 0) {
    return { keyboardHeight: 0, isKeyboardVisible: false };
  }
  if (Platform.OS === 'ios' || isInsideModal) {
    return { keyboardHeight: rawHeight, isKeyboardVisible: true };
  }
  const currentWindowHeight = Dimensions.get('window').height;
  if (currentWindowHeight > maxWindowHeightRef.current) {
    maxWindowHeightRef.current = currentWindowHeight;
  }
  const windowShrink = Math.max(0, Math.round(maxWindowHeightRef.current - currentWindowHeight));
  return {
    keyboardHeight: Math.max(0, rawHeight - windowShrink),
    isKeyboardVisible: true,
  };
}

/**
 * Tracks live soft keyboard height reliably across Android edge-to-edge (SDK 35/36),
 * Android <Modal> Dialog windows, and iOS — avoiding RN Fabric KeyboardAvoidingView bugs
 * while automatically compensating if the host window already resized.
 */
export function useKeyboardInset(
  isEnabled: boolean = true,
  isInsideModal: boolean = false,
): KeyboardInsetState {
  const maxWindowHeightRef = useRef(Dimensions.get('window').height);
  const [state, setState] = useState<KeyboardInsetState>(() =>
    isEnabled
      ? resolveKeyboardState(readCurrentKeyboardMetricsHeight(), isInsideModal, maxWindowHeightRef)
      : { keyboardHeight: 0, isKeyboardVisible: false },
  );

  useEffect(() => {
    if (!isEnabled) {
      setState({ keyboardHeight: 0, isKeyboardVisible: false });
      return undefined;
    }

    const initial = resolveKeyboardState(
      readCurrentKeyboardMetricsHeight(),
      isInsideModal,
      maxWindowHeightRef,
    );
    if (initial.isKeyboardVisible) {
      setState(initial);
    }

    const handleShow = (event: KeyboardEvent) => {
      const rawHeight = Math.round(event.endCoordinates?.height ?? 0);
      setState(resolveKeyboardState(rawHeight, isInsideModal, maxWindowHeightRef));
    };

    const handleHide = () => {
      const currentWindowHeight = Dimensions.get('window').height;
      if (currentWindowHeight > maxWindowHeightRef.current) {
        maxWindowHeightRef.current = currentWindowHeight;
      }
      setState({ keyboardHeight: 0, isKeyboardVisible: false });
    };

    const showEvent = Platform.OS === 'ios' ? 'keyboardWillShow' : 'keyboardDidShow';
    const hideEvent = Platform.OS === 'ios' ? 'keyboardWillHide' : 'keyboardDidHide';
    const showSub = Keyboard.addListener(showEvent, handleShow);
    const hideSub = Keyboard.addListener(hideEvent, handleHide);
    const frameSub =
      Platform.OS === 'ios' ? Keyboard.addListener('keyboardWillChangeFrame', handleShow) : null;

    return () => {
      showSub.remove();
      hideSub.remove();
      frameSub?.remove();
    };
  }, [isEnabled, isInsideModal]);

  return state;
}
