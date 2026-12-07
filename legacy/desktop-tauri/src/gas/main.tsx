/// <reference types="vite/client" />
import React from 'react';
import ReactDOM from 'react-dom/client';
import { ErrorBoundary, type FallbackProps } from 'react-error-boundary';
import { GasTasksApp } from './GasTasksApp';
import './gas.css';

function GasErrorFallback({ error }: FallbackProps) {
  const err = error instanceof Error ? error : new Error(String(error));
  return (
    <div style={{ padding: 24, fontFamily: 'sans-serif', color: '#dc2626' }}>
      <h2 style={{ marginBottom: 8 }}>NotoPlus Tasks Web Error</h2>
      <pre style={{ whiteSpace: 'pre-wrap', fontSize: 13 }}>{err.message}</pre>
      <pre style={{ whiteSpace: 'pre-wrap', fontSize: 11, opacity: 0.75 }}>{err.stack}</pre>
    </div>
  );
}

const rootEl = document.getElementById('root');
if (rootEl) {
  ReactDOM.createRoot(rootEl).render(
    <ErrorBoundary FallbackComponent={GasErrorFallback}>
      <GasTasksApp />
    </ErrorBoundary>,
  );
}
