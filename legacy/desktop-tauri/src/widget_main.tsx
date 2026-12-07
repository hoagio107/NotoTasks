/// <reference types="vite/client" />
import React from 'react';
import ReactDOM from 'react-dom/client';
import { BrowserRouter } from 'react-router-dom';
import { getCurrentWindow } from '@tauri-apps/api/window';
import '@fontsource-variable/inter';
import { ErrorBoundary } from './components/ErrorBoundary';
import { TooltipProvider } from './components/ui/tooltip';
import { TaskWidgetApp } from './components/tasks/widgets/TaskWidgetApp';
import { StandaloneAddTaskApp } from './components/tasks/widgets/StandaloneAddTaskApp';
import { WidgetConfigModal } from './components/tasks/widgets/WidgetConfigModal';
import { WidgetPopupWindow } from './components/tasks/widgets/WidgetPopupWindow';

import './index.css';

const params = new URLSearchParams(window.location.search);
const isWidgetConfig = params.get('widget_config') === 'true';
const isWidgetPopup = params.get('widget_popup') === 'true';
const isAddTaskWidget = params.get('add_task_widget') === 'true';
const widgetId = params.get('id') || params.get('widget_id') || 'default';

document.body.classList.remove('bg-white');
document.body.style.background = 'transparent';

// Suppress Base UI dev warning about nativeButton
if (import.meta.env.DEV) {
  const _origError = console.error.bind(console);
  console.error = (...args: unknown[]) => {
    if (typeof args[0] === 'string' && args[0].includes('nativeButton')) return;
    _origError(...args);
  };
}

ReactDOM.createRoot(document.getElementById('root') as HTMLElement).render(
  <React.StrictMode>
    <ErrorBoundary>
      <TooltipProvider>
        <BrowserRouter future={{ v7_startTransition: true, v7_relativeSplatPath: true }}>
          {isWidgetPopup ? (
            <WidgetPopupWindow />
          ) : isAddTaskWidget ? (
            <StandaloneAddTaskApp widgetId={widgetId} />
          ) : isWidgetConfig ? (
            <WidgetConfigModal widgetId={widgetId} onClose={() => void getCurrentWindow().close()} />
          ) : (
            <TaskWidgetApp widgetId={widgetId} />
          )}
        </BrowserRouter>
      </TooltipProvider>
    </ErrorBoundary>
  </React.StrictMode>,
);
