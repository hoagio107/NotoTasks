import { useEffect, useRef, useState } from 'react';
import { Animated, Easing } from 'react-native';

const DRAWER_ENTER_MS = 240;
const DRAWER_EXIT_MS = 180;

export type DrawerSlideDirection = 'up' | 'down' | 'fade';

export interface DrawerSlideState {
  isRendered: boolean;
  backdropOpacity: Animated.Value;
  translateY: Animated.Value;
}

export function useDrawerSlideAnimation(
  isVisible: boolean,
  direction: DrawerSlideDirection,
  offsetDistance = 320,
): DrawerSlideState {
  const initialOffset = direction === 'down' ? -offsetDistance : direction === 'up' ? offsetDistance : 0;
  const [isRendered, setIsRendered] = useState(isVisible);
  const backdropOpacity = useRef(new Animated.Value(isVisible ? 1 : 0)).current;
  const translateY = useRef(new Animated.Value(isVisible ? 0 : initialOffset)).current;

  useEffect(() => {
    const hiddenOffset = direction === 'down' ? -offsetDistance : direction === 'up' ? offsetDistance : 0;
    if (isVisible) {
      setIsRendered(true);
      translateY.setValue(hiddenOffset);
      Animated.parallel([
        Animated.timing(backdropOpacity, {
          toValue: 1,
          duration: DRAWER_ENTER_MS,
          easing: Easing.out(Easing.cubic),
          useNativeDriver: true,
        }),
        Animated.timing(translateY, {
          toValue: 0,
          duration: DRAWER_ENTER_MS,
          easing: Easing.out(Easing.cubic),
          useNativeDriver: true,
        }),
      ]).start();
      return;
    }

    Animated.parallel([
      Animated.timing(backdropOpacity, {
        toValue: 0,
        duration: DRAWER_EXIT_MS,
        easing: Easing.in(Easing.cubic),
        useNativeDriver: true,
      }),
      Animated.timing(translateY, {
        toValue: hiddenOffset,
        duration: DRAWER_EXIT_MS,
        easing: Easing.in(Easing.cubic),
        useNativeDriver: true,
      }),
    ]).start(({ finished }) => {
      if (finished) setIsRendered(false);
    });
  }, [backdropOpacity, direction, isVisible, offsetDistance, translateY]);

  return { isRendered, backdropOpacity, translateY };
}
