import React, { createContext, useCallback, useContext, useState } from 'react';
import { CheckCircle2, AlertCircle, Info, X } from 'lucide-react';

type ToastTone = 'success' | 'error' | 'info';

interface ToastItem {
  id: number;
  tone: ToastTone;
  message: string;
}

interface ToastContextValue {
  push: (message: string, tone?: ToastTone) => void;
  success: (message: string) => void;
  error: (message: string) => void;
  info: (message: string) => void;
}

const ToastContext = createContext<ToastContextValue | null>(null);

export function ToastProvider({ children }: { children: React.ReactNode }) {
  const [items, setItems] = useState<ToastItem[]>([]);

  const remove = useCallback((id: number) => {
    setItems((prev) => prev.filter((item) => item.id !== id));
  }, []);

  const push = useCallback(
    (message: string, tone: ToastTone = 'info') => {
      const id = Date.now() + Math.random();
      setItems((prev) => [...prev.slice(-3), { id, tone, message }]);
      window.setTimeout(() => remove(id), 3600);
    },
    [remove],
  );

  const value: ToastContextValue = {
    push,
    success: (m) => push(m, 'success'),
    error: (m) => push(m, 'error'),
    info: (m) => push(m, 'info'),
  };

  return (
    <ToastContext.Provider value={value}>
      {children}
      <div className="fixed bottom-5 right-5 z-50 flex flex-col gap-2.5 max-w-sm pointer-events-none">
        {items.map((item) => (
          <div
            key={item.id}
            role="status"
            className="pointer-events-auto fl-card px-4 py-3 flex items-center gap-3 text-sm animate-in fade-in slide-in-from-bottom-2 duration-200"
          >
            {item.tone === 'success' && <CheckCircle2 className="w-4 h-4 text-emerald-500 shrink-0" />}
            {item.tone === 'error' && <AlertCircle className="w-4 h-4 text-rose-500 shrink-0" />}
            {item.tone === 'info' && <Info className="w-4 h-4 text-[var(--accent)] shrink-0" />}
            <span className="flex-1 text-[var(--text-primary)] leading-snug">{item.message}</span>
            <button
              type="button"
              onClick={() => remove(item.id)}
              className="text-[var(--text-muted)] hover:text-[var(--text-primary)] p-0.5 rounded-lg"
              aria-label="Close"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          </div>
        ))}
      </div>
    </ToastContext.Provider>
  );
}

export function useToast() {
  const ctx = useContext(ToastContext);
  if (!ctx) throw new Error('useToast must be used inside ToastProvider');
  return ctx;
}
