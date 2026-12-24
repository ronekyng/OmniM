import React from 'react';
import { createRoot } from 'react-dom/client';
import { BrowserRouter } from 'react-router-dom';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { App } from './app/App';
import { ToastProvider } from './shared/toast';
import { ConfirmProvider } from './app/components/ConfirmDialog';
import { ErrorBoundary } from './app/components/ErrorBoundary';
import { installLogCapture } from './shared/diagnostics';
import { startConnectivity } from './shared/connectivity';
import { recordEvent } from './shared/telemetry';
import './globals.css';
import './styles.css';
import './ui.css';

installLogCapture();
startConnectivity();
recordEvent('omnim.app.start', {
  app_version: (globalThis as { __omnimVersion?: string }).__omnimVersion ?? 'dev',
  locale: document.documentElement.lang || 'en',
  theme: document.documentElement.dataset.theme || 'dark',
});

const queryClient = new QueryClient({
  defaultOptions: {
    queries: { retry: 1, refetchOnWindowFocus: false },
  },
});

createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <QueryClientProvider client={queryClient}>
      <BrowserRouter>
        <ToastProvider>
          <ConfirmProvider>
            <ErrorBoundary scope="Application">
              <App />
            </ErrorBoundary>
          </ConfirmProvider>
        </ToastProvider>
      </BrowserRouter>
    </QueryClientProvider>
  </React.StrictMode>,
);
