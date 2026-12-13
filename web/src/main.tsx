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
import './globals.css';
import './styles.css';

installLogCapture();
startConnectivity();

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
