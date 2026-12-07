import React from 'react';
import type { ErrorInfo } from 'react';
import { Box } from '@/components/ui/Box';
import { Text } from '@/components/ui/Text';

export class ErrorBoundary extends React.Component<{children: React.ReactNode}, {hasError: boolean, error: Error | null}> {
  constructor(props: {children: React.ReactNode}) {
    super(props);
    this.state = { hasError: false, error: null };
  }

  static getDerivedStateFromError(error: Error) {
    return { hasError: true, error };
  }

  componentDidCatch(error: Error, errorInfo: ErrorInfo) {
    console.error("ErrorBoundary caught an error", error, errorInfo);
  }

  render() {
    if (this.state.hasError) {
      return (
        <Box className="p-5 bg-destructive/10 text-white w-screen h-screen overflow-auto">
          <Text as="h3" size="lg" weight="bold" className="mb-2">Widget Error</Text>
          <Box as="pre" className="whitespace-pre-wrap">{String(this.state.error?.stack || this.state.error)}</Box>
        </Box>
      );
    }
    return this.props.children;
  }
}
