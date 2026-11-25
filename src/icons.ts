export const SERVICE_ACCENTS: Record<string, string> = {
  messages: '#1a73e8',
  messenger: '#0084ff',
  discord: '#5865f2',
  telegram: '#29a9eb',
  whatsapp: '#25d366',
  gmail: '#ea4335',
  yahoo: '#7e1fff',
  outlook: '#0078d4',
};

const CUSTOM_PALETTE = [
  '#f97316',
  '#10b981',
  '#06b6d4',
  '#8b5cf6',
  '#ec4899',
  '#eab308',
  '#3b82f6',
];

export function getServiceAccent(serviceId: string): string {
  if (SERVICE_ACCENTS[serviceId]) {
    return SERVICE_ACCENTS[serviceId];
  }
  let hash = 0;
  for (let i = 0; i < serviceId.length; i++) {
    hash = (hash * 31 + serviceId.charCodeAt(i)) >>> 0;
  }
  return CUSTOM_PALETTE[hash % CUSTOM_PALETTE.length];
}

function escapeXml(str: string): string {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function monogramFromName(name: string): string {
  const words = name
    .trim()
    .split(/[\s\-_]+/)
    .filter((w) => w.length > 0);
  if (words.length >= 2) {
    return `${words[0][0]}${words[1][0]}`.toUpperCase();
  }
  if (words.length === 1) {
    return words[0].slice(0, 2).toUpperCase();
  }
  return 'APP';
}

export function getServiceIconSvg(serviceId: string, size = 22, fallbackName?: string): string {
  switch (serviceId) {
    case 'messages':
      return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" aria-hidden="true">
        <path d="M20 4H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h4l4 4 4-4h4a2 2 0 0 0 2-2V6a2 2 0 0 0-2-2Z" fill="#1a73e8"/>
        <path d="M7 9h10M7 13h6" stroke="#fff" stroke-width="2" stroke-linecap="round"/>
      </svg>`;
    case 'messenger':
      return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" aria-hidden="true">
        <path d="M12 2C6.48 2 2 6.15 2 11.27c0 2.91 1.45 5.5 3.72 7.2V22l3.42-1.88c.91.25 1.87.39 2.86.39 5.52 0 10-4.15 10-9.27C22 6.15 17.52 2 12 2Z" fill="#0084ff"/>
        <path d="M7 13.7 10.6 9.9l2.3 2.3L17 9.9l-3.6 3.8-2.3-2.3L7 13.7Z" fill="#fff"/>
      </svg>`;
    case 'discord':
      return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" aria-hidden="true">
        <path d="M19.54 5.33A16.5 16.5 0 0 0 15.44 4c-.18.32-.39.76-.53 1.1a15.3 15.3 0 0 0-5.82 0C8.95 4.76 8.74 4.32 8.56 4a16.5 16.5 0 0 0-4.1 1.33C1.88 9.2 1.18 12.97 1.53 16.69A16.7 16.7 0 0 0 6.57 19.2c.41-.56.77-1.15 1.08-1.78a10.8 10.8 0 0 1-1.7-.82c.14-.1.28-.21.41-.32 3.28 1.53 6.84 1.53 10.08 0 .14.11.27.22.41.32-.55.33-1.12.61-1.71.82.31.63.67 1.22 1.08 1.78a16.7 16.7 0 0 0 5.05-2.51c.41-4.31-.7-8.05-2.93-11.36ZM8.68 14.37c-.98 0-1.79-.91-1.79-2.02s.79-2.02 1.79-2.02 1.8.91 1.79 2.02c0 1.11-.79 2.02-1.79 2.02Zm6.64 0c-.98 0-1.79-.91-1.79-2.02s.79-2.02 1.79-2.02 1.8.91 1.79 2.02c0 1.11-.79 2.02-1.79 2.02Z" fill="#5865f2"/>
      </svg>`;
    case 'telegram':
      return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" aria-hidden="true">
        <circle cx="12" cy="12" r="10" fill="#29a9eb"/>
        <path d="M17.2 7.5 15.1 17c-.15.68-.56.85-1.13.53l-3.13-2.3-1.51 1.45c-.17.17-.31.31-.63.31l.22-3.18 5.79-5.23c.25-.22-.05-.35-.39-.13l-7.16 4.5-3.09-.96c-.67-.21-.68-.67.14-.99l12.06-4.65c.56-.2 1.05.14.93 1.05Z" fill="#fff"/>
      </svg>`;
    case 'whatsapp':
      return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" aria-hidden="true">
        <path d="M12 2a9.9 9.9 0 0 0-8.57 14.86L2 22l5.28-1.38A9.9 9.9 0 1 0 12 2Z" fill="#25d366"/>
        <path d="M16.4 14.35c-.23-.12-1.37-.68-1.58-.75-.21-.08-.36-.12-.52.12-.15.23-.59.75-.73.9-.13.15-.27.17-.5.06a6.3 6.3 0 0 1-1.86-1.15 6.95 6.95 0 0 1-1.29-1.6c-.13-.23-.01-.36.1-.47.11-.11.23-.27.35-.41.12-.13.16-.23.23-.39.08-.15.04-.29-.02-.41-.06-.12-.52-1.25-.71-1.71-.19-.45-.38-.39-.52-.4h-.44a.85.85 0 0 0-.62.29 2.6 2.6 0 0 0-.81 1.94 4.53 4.53 0 0 0 .95 2.4 10.35 10.35 0 0 0 3.96 3.5c.55.24.98.38 1.32.49.55.17 1.06.15 1.46.09.44-.07 1.37-.56 1.56-1.1.19-.54.19-1 .13-1.1-.06-.1-.21-.15-.44-.27Z" fill="#fff"/>
      </svg>`;
    case 'gmail':
      return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" aria-hidden="true">
        <rect x="2" y="4" width="20" height="16" rx="3" fill="#ffffff"/>
        <path d="M3.5 18.5V8.7L12 14.6l8.5-5.9v9.8a1.5 1.5 0 0 1-1.5 1.5h-2.5v-6.9L12 16.3 7.5 13.1V20H5a1.5 1.5 0 0 1-1.5-1.5Z" fill="#ea4335"/>
        <path d="M2 7.5A3.5 3.5 0 0 1 5.5 4h.2L12 8.7 18.3 4h.2A3.5 3.5 0 0 1 22 7.5v1.2l-3.5 2.5V8.6L12 13.3 5.5 8.6v2.6L2 8.7V7.5Z" fill="#c5221f"/>
        <path d="M18.5 8.6 22 6.2V18.5a1.5 1.5 0 0 1-1.5 1.5h-2V8.6Z" fill="#34a853"/>
        <path d="M2 6.2 5.5 8.6V20h-2A1.5 1.5 0 0 1 2 18.5V6.2Z" fill="#4285f4"/>
      </svg>`;
    case 'yahoo':
      return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" aria-hidden="true">
        <rect x="2" y="2" width="20" height="20" rx="5" fill="#7e1fff"/>
        <path d="M6.4 7.5h2.7l2.5 5.1 2.5-5.1h2.7l-3.9 7.6V18h-2.6v-2.9L6.4 7.5Z" fill="#ffffff"/>
        <circle cx="17.8" cy="16.4" r="1.4" fill="#ffffff"/>
      </svg>`;
    case 'outlook':
      return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" aria-hidden="true">
        <rect x="9" y="4" width="13" height="16" rx="2" fill="#28a8ea"/>
        <path d="M9 9.2 15.5 13.4 22 9.2V18a2 2 0 0 1-2 2H9V9.2Z" fill="#0078d4"/>
        <rect x="2" y="6" width="11.5" height="12" rx="2.2" fill="#0364b8"/>
        <path d="M7.75 8.9c-1.8 0-3.05 1.35-3.05 3.1s1.25 3.1 3.05 3.1 3.05-1.35 3.05-3.1-1.25-3.1-3.05-3.1Zm0 4.85c-.92 0-1.55-.72-1.55-1.75s.63-1.75 1.55-1.75 1.55.72 1.55 1.75-.63 1.75-1.55 1.75Z" fill="#ffffff"/>
      </svg>`;
    default: {
      const color = getServiceAccent(serviceId);
      const label = escapeXml(monogramFromName(fallbackName || serviceId.replace(/^custom-/, '')));
      const fontSize = label.length >= 2 ? 9.5 : 12;
      return `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" aria-hidden="true">
        <rect x="2" y="2" width="20" height="20" rx="5.5" fill="${color}"/>
        <text x="12" y="15.8" text-anchor="middle" fill="#ffffff" font-family="Segoe UI, system-ui, sans-serif" font-size="${fontSize}" font-weight="700">${label}</text>
      </svg>`;
    }
  }
}

export function getMuteIconSvg(muted: boolean): string {
  if (muted) {
    return `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
      <polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5" />
      <line x1="23" y1="9" x2="17" y2="15" />
      <line x1="17" y1="9" x2="23" y2="15" />
    </svg>`;
  }
  return `<svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
    <polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5" />
    <path d="M15.54 8.46a5 5 0 0 1 0 7.07" />
    <path d="M19.07 4.93a10 10 0 0 1 0 14.14" />
  </svg>`;
}
