import type React from 'react';

declare global {
  interface Window {
    mathVirtualKeyboard: {
      show: () => void;
      hide: () => void;
      container: HTMLElement | null;
    };
  }
  namespace JSX {
    interface IntrinsicElements {
      'math-field': React.DetailedHTMLProps<React.HTMLAttributes<HTMLElement>, HTMLElement> & {
        'read-only'?: string | boolean;
        'math-virtual-keyboard-policy'?: string;
        value?: string;
      };
    }
  }
}
