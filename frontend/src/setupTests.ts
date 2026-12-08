import '@testing-library/jest-dom';
import { expect, afterEach, vi } from 'vitest';
import { cleanup } from '@testing-library/react';

// Cleanup after each test
afterEach(() => {
  cleanup();
});

// The app detects its language from localStorage ('skillshub-locale') then
// the navigator. jsdom's navigator is en-US, so without this every page
// test renders English while the tests assert the Chinese copy. Pin the
// default to zh-CN here (before i18n.config is imported); tests that need
// English switch explicitly with i18n.changeLanguage('en-US').
window.localStorage.setItem('skillshub-locale', 'zh-CN');

// jsdom has no window.matchMedia; ThemeProvider (theme.tsx) calls it to
// resolve the system theme, so stub it or every renderWithProviders call
// throws "window.matchMedia is not a function".
Object.defineProperty(window, 'matchMedia', {
  writable: true,
  value: vi.fn().mockImplementation((query: string) => ({
    matches: false,
    media: query,
    onchange: null,
    addListener: () => {},
    removeListener: () => {},
    addEventListener: () => {},
    removeEventListener: () => {},
    dispatchEvent: () => false,
  })),
});

// The app defaults to zh-CN; Button's loading label reads
// document.documentElement.lang, so keep the test default in sync.
document.documentElement.lang = 'zh-CN';
