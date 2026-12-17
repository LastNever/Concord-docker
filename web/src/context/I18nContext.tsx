import React, { createContext, useContext, useState } from 'react';
import { messages, type Lang } from '../lib/i18n';

interface I18nContextValue {
  lang: Lang;
  setLang: (lang: Lang) => void;
  toggle: () => void;
  t: (typeof messages)['zh'] | (typeof messages)['en'];
}

const I18nContext = createContext<I18nContextValue | null>(null);
const STORAGE_KEY = 'concord_lang';

export function I18nProvider({ children }: { children: React.ReactNode }) {
  const [lang, setLangState] = useState<Lang>(() => {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved === 'zh' || saved === 'en') return saved;
    return navigator.language.toLowerCase().startsWith('zh') ? 'zh' : 'en';
  });

  const setLang = (next: Lang) => {
    setLangState(next);
    localStorage.setItem(STORAGE_KEY, next);
    document.documentElement.lang = next === 'zh' ? 'zh-CN' : 'en';
  };

  const toggle = () => setLang(lang === 'zh' ? 'en' : 'zh');

  return (
    <I18nContext.Provider value={{ lang, setLang, toggle, t: messages[lang] }}>
      {children}
    </I18nContext.Provider>
  );
}

export function useI18n() {
  const ctx = useContext(I18nContext);
  if (!ctx) throw new Error('useI18n must be used inside I18nProvider');
  return ctx;
}
