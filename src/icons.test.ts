import { describe, expect, it } from 'vitest';
import { getMuteIconSvg, getServiceAccent, getServiceIconSvg } from './icons';

describe('service icons and SVG safety', () => {
  const builtinIds = [
    'whatsapp',
    'discord',
    'telegram',
    'messenger',
    'messages',
    'gmail',
    'yahoo',
    'outlook',
  ];

  it('renders valid SVG icons and non-empty accent colors for built-in services', () => {
    for (const id of builtinIds) {
      const svg = getServiceIconSvg(id, 24, id);
      expect(svg).toContain('<svg');
      expect(svg).toContain('</svg>');
      expect(getServiceAccent(id)).toMatch(/^#[0-9a-f]{6}$/i);
    }
    expect(getMuteIconSvg(true)).toContain('<svg');
    expect(getMuteIconSvg(false)).toContain('<svg');
  });

  it('escapes custom service names safely in fallback SVG monograms', () => {
    const svg = getServiceIconSvg('custom-xss', 24, '<script>alert(1)</script>');
    expect(svg).not.toContain('<script>');
    expect(svg).toContain('&lt;');
    expect(getServiceIconSvg('custom-slack', 20, 'Team Slack')).toContain('>TS</text>');
  });
});
