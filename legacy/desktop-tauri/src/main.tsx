/// <reference types="vite/client" />
import React from 'react';
import ReactDOM from 'react-dom/client';
import { HashRouter } from 'react-router-dom';
import { ErrorBoundary, type FallbackProps } from 'react-error-boundary';
import App from './App';
import '@fontsource-variable/inter';
import '@fontsource/lora';
import '@fontsource/jetbrains-mono';
import './index.css';

// Suppress Base UI dev warning about nativeButton and nested menus
if (import.meta.env.DEV) {
  const _origError = console.error.bind(console);
  console.error = (...args: unknown[]) => {
    if (
      typeof args[0] === 'string' &&
      args[0].includes('nativeButton')
    ) return;
    _origError(...args);
  };
  
  const _origWarn = console.warn.bind(console);
  console.warn = (...args: unknown[]) => {
    if (
      typeof args[0] === 'string' &&
      args[0].includes('The `modal` prop is not supported on nested menus')
    ) return;
    _origWarn(...args);
  };
}

function ErrorFallback({ error }: FallbackProps) {
  const err = error instanceof Error ? error : new Error(String(error));
  return (
    <div style={{ padding: 20, color: 'red' }}>
      <h1>App Crashed!</h1>
      <pre>{err.message}</pre>
      <pre style={{ fontSize: '12px' }}>{err.stack}</pre>
    </div>
  );
}

ReactDOM.createRoot(document.getElementById('root') as HTMLElement).render(
  <ErrorBoundary FallbackComponent={ErrorFallback}>
    <HashRouter future={{ v7_startTransition: true, v7_relativeSplatPath: true }}>
      <App />
    </HashRouter>
  </ErrorBoundary>
);
