import { describe, expect, it } from 'vitest';
import {
  SUPPORTED_LOCALES,
  getDictionaryKeys,
  getLocale,
  resolveLocale,
  setLocale,
  t,
} from './i18n';

describe('i18n localization completeness and formatting', () => {
  it('keeps identical non-empty translation keys across all supported locales', () => {
    const baseKeys = getDictionaryKeys('en').slice().sort();
    expect(baseKeys.length).toBeGreaterThan(50);

    for (const locale of SUPPORTED_LOCALES) {
      const keys = getDictionaryKeys(locale).slice().sort();
      expect(keys).toEqual(baseKeys);

      setLocale(locale);
      for (const key of baseKeys) {
        const val = t(key);
        expect(typeof val).toBe('string');
        expect(val.trim().length).toBeGreaterThan(0);
      }
    }
  });

  it('interpolates parameters cleanly and handles unknown language settings', () => {
    setLocale('en');
    expect(t('toast.reloading', { name: 'Discord' })).toBe('Reloading Discord...');

    setLocale('ro');
    expect(getLocale()).toBe('ro');
    expect(t('toast.reloading', { name: 'Discord' })).toBe('Se reîncarcă Discord...');

    expect(resolveLocale('en')).toBe('en');
    expect(resolveLocale('RO')).toBe('ro');
    expect(['en', 'ro']).toContain(resolveLocale('auto'));
    expect(['en', 'ro']).toContain(resolveLocale('de'));
  });
});
