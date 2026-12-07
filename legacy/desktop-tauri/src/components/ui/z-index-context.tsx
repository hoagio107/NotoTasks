import * as React from 'react';

const ZIndexContext = React.createContext<number | undefined>(undefined);

let globalZIndex = 1000;

interface ZIndexProviderProps {
  open: boolean;
  type?: 'modal' | 'popover';
  children: React.ReactNode;
}

export function ZIndexProvider({ open, type: _type = 'popover', children }: ZIndexProviderProps) {
  const prevOpen = React.useRef(false);
  const zIndexRef = React.useRef<number | undefined>(undefined);

  if (open && !prevOpen.current) {
    globalZIndex += 1;
    zIndexRef.current = globalZIndex;
  }
  prevOpen.current = open;

  return (
    <ZIndexContext.Provider value={zIndexRef.current}>
      {children}
    </ZIndexContext.Provider>
  );
}

export function useZIndex(): number | undefined {
  return React.useContext(ZIndexContext);
}

export function useMountedZIndex(_type: 'modal' | 'popover' = 'popover'): number {
  const [zIndex] = React.useState(() => {
    globalZIndex += 1;
    return globalZIndex;
  });
  return zIndex;
}
