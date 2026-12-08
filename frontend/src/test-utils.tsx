import type { ReactElement } from 'react';
import { render, type RenderOptions } from '@testing-library/react';
import { BrowserRouter } from 'react-router-dom';
import { I18nProvider } from './i18n';
import { ThemeProvider } from './theme';

/**
 * Test render helper: pages render <Navbar />, which needs ThemeProvider,
 * and use useI18n(), which needs I18nProvider. Rendering a page bare
 * throws "useTheme/useI18n must be used within ...Provider", so every
 * page test goes through here instead of plain render().
 */
export function renderWithProviders(ui: ReactElement, options?: RenderOptions) {
  return render(
    <I18nProvider>
      <ThemeProvider>
        <BrowserRouter>{ui}</BrowserRouter>
      </ThemeProvider>
    </I18nProvider>,
    options,
  );
}
