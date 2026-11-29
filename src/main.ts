import './styles.css';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getMuteIconSvg, getServiceAccent, getServiceIconSvg } from './icons';
import type {
  BackupExportResult,
  BackupImportResult,
  DownloadUpdatedEvent,
  ServiceCategory,
  ServiceConfig,
  ServiceRuntimeSnapshot,
  ShellSnapshot,
  StorageStats,
} from './types';

let snapshot: ShellSnapshot | null = null;
let currentTab: 'general' | 'services' | 'custom' = 'general';
let selectedCustomServiceId = 'messenger';
let toastTimer: number | null = null;
let downloadHideTimer: number | null = null;
let lastDownloadPath: string | null = null;
let suppressNextClick = false;
let backupBusy = false;
let wasOverlayOpen = false;

const elServiceList = document.getElementById('service-list')!;
const elTopbarIcon = document.getElementById('topbar-icon')!;
const elTopbarName = document.getElementById('topbar-name')!;
const elTopbarStatus = document.getElementById('topbar-status')!;
const elTopbarMutedPill = document.getElementById('topbar-muted-pill')!;
const elTopbarDownload = document.getElementById('topbar-download')!;
const elBtnTopbarDownloadOpen = document.getElementById('btn-topbar-download-open') as HTMLButtonElement;
const elTopbarDownloadText = document.getElementById('topbar-download-text')!;
const elBtnTopbarDownloadClose = document.getElementById('btn-topbar-download-close') as HTMLButtonElement;
const elZoomReset = document.getElementById('btn-zoom-reset')!;
const elMuteIconSlot = document.getElementById('mute-icon-slot')!;
const elBtnMute = document.getElementById('btn-mute')!;
const elBtnSleepToggle = document.getElementById('btn-sleep-toggle')!;
const elSleepBtnLabel = document.getElementById('sleep-btn-label')!;
const elBtnSettings = document.getElementById('btn-settings')!;
const elBtnCustomCode = document.getElementById('btn-custom-code')!;

const elLoadingView = document.getElementById('loading-view')!;
const elSleepingView = document.getElementById('sleeping-view')!;
const elSleepingIcon = document.getElementById('sleeping-icon')!;
const elSleepingTitle = document.getElementById('sleeping-title')!;
const elSettingsOverlay = document.getElementById('settings-overlay')!;

const elOptAutostart = document.getElementById('opt-autostart') as HTMLInputElement;
const elOptStartMinimized = document.getElementById('opt-start-minimized') as HTMLInputElement;
const elOptMinimizeTray = document.getElementById('opt-minimize-tray') as HTMLInputElement;
const elOptHibernateMins = document.getElementById('opt-hibernate-mins') as HTMLSelectElement;
const elOptHibernateMailMins = document.getElementById('opt-hibernate-mail-mins') as HTMLSelectElement;
const elDownloadDirDisplay = document.getElementById('download-dir-display')!;
const elBtnPickDownloadDir = document.getElementById('btn-pick-download-dir') as HTMLButtonElement;
const elBtnResetDownloadDir = document.getElementById('btn-reset-download-dir') as HTMLButtonElement;
const elBtnOpenDownloadDirSettings = document.getElementById(
  'btn-open-download-dir-settings',
) as HTMLButtonElement;

const elBackupPassphrase = document.getElementById('backup-passphrase') as HTMLInputElement;
const elBtnExportSettings = document.getElementById('btn-export-settings') as HTMLButtonElement;
const elBtnImportSettings = document.getElementById('btn-import-settings') as HTMLButtonElement;
const elBtnExportFull = document.getElementById('btn-export-full') as HTMLButtonElement;
const elBtnImportFull = document.getElementById('btn-import-full') as HTMLButtonElement;
const elStorageSummary = document.getElementById('storage-summary')!;
const elBtnClearGlobalCache = document.getElementById('btn-clear-global-cache') as HTMLButtonElement;
const elBtnCleanLegacyBackups = document.getElementById('btn-clean-legacy-backups') as HTMLButtonElement;

const elCustomSvcNameInput = document.getElementById('custom-svc-name-input') as HTMLInputElement;
const elCustomSvcUrlInput = document.getElementById('custom-svc-url-input') as HTMLInputElement;
const elCustomSvcCatInput = document.getElementById('custom-svc-cat-input') as HTMLSelectElement;
const elBtnAddCustomService = document.getElementById('btn-add-custom-service') as HTMLButtonElement;

const elServicesCards = document.getElementById('services-cards')!;
const elCustomServicePills = document.getElementById('custom-service-pills')!;
const elCustomSvcName = document.getElementById('custom-svc-name')!;
const elCustomEnabled = document.getElementById('custom-enabled') as HTMLInputElement;
const elCleanupPresetRow = document.getElementById('cleanup-preset-row')!;
const elCleanupPresetTitle = document.getElementById('cleanup-preset-title')!;
const elCleanupPresetDesc = document.getElementById('cleanup-preset-desc')!;
const elCustomCleanupPreset = document.getElementById(
  'custom-cleanup-preset',
) as HTMLInputElement;
const elCustomCssInput = document.getElementById('custom-css-input') as HTMLTextAreaElement;
const elCustomJsInput = document.getElementById('custom-js-input') as HTMLTextAreaElement;
const elToast = document.getElementById('toast')!;

const CLEANUP_PRESET_META: Record<string, { title: string; desc: string }> = {
  messenger: {
    title: 'Curățare automată UI Facebook (ascunde header-ul Facebook)',
    desc: 'Se aplică strict pe rutele /messages; nu afectează login-ul sau 2FA.',
  },
  yahoo: {
    title: 'Curățare automată reclame Yahoo Mail',
    desc: 'Ascunde coloana laterală de reclame și sloturile promoționale.',
  },
  outlook: {
    title: 'Curățare automată reclame Outlook.com',
    desc: 'Ascunde panoul de reclame și bannerele Microsoft 365.',
  },
};

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function formatMb(bytes: number): string {
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function showToast(msg: string, action?: { label: string; onClick: () => void }) {
  elToast.innerHTML = '';
  const text = document.createElement('span');
  text.textContent = msg;
  elToast.appendChild(text);

  if (action) {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'toast-action-btn';
    btn.textContent = action.label;
    btn.addEventListener('click', () => {
      action.onClick();
      elToast.classList.add('hidden');
    });
    elToast.appendChild(btn);
  }

  elToast.classList.remove('hidden');
  if (toastTimer !== null) {
    window.clearTimeout(toastTimer);
  }
  toastTimer = window.setTimeout(() => {
    elToast.classList.add('hidden');
  }, action ? 4800 : 2800);
}

function renderStorageStats(stats: StorageStats) {
  elStorageSummary.textContent =
    `Profil partajat: ${formatMb(stats.shared_profile_bytes)} • Cache recuperabil: ${formatMb(stats.cache_bytes)}`;
  const legacyTotal = stats.legacy_rustbox_bytes + stats.legacy_empty_bak_bytes;
  if (legacyTotal > 0) {
    elBtnCleanLegacyBackups.classList.remove('hidden');
    elBtnCleanLegacyBackups.textContent = `Șterge backup vechi (${formatMb(legacyTotal)})`;
  } else {
    elBtnCleanLegacyBackups.classList.add('hidden');
  }
}

async function refreshStorageStats() {
  try {
    const stats = await invoke<StorageStats>('get_storage_stats');
    renderStorageStats(stats);
  } catch {
    elStorageSummary.textContent = 'Nu s-au putut calcula dimensiunile de pe disc.';
  }
}

function activeService(): ServiceConfig | undefined {
  if (!snapshot) return undefined;
  return snapshot.config.services.find((s) => s.id === snapshot!.config.active_service);
}

function runtimeFor(id: string): ServiceRuntimeSnapshot {
  return (
    snapshot?.runtime.find((r) => r.id === id) ?? {
      id,
      status: 'sleeping',
      unread_count: 0,
      unread_dot: false,
    }
  );
}

function moveServiceByDelta(serviceId: string, delta: -1 | 1) {
  if (!snapshot) return;
  const ids = snapshot.config.services.map((s) => s.id);
  const idx = ids.indexOf(serviceId);
  const targetIdx = idx + delta;
  if (idx === -1 || targetIdx < 0 || targetIdx >= ids.length) return;
  const [moved] = ids.splice(idx, 1);
  ids.splice(targetIdx, 0, moved);
  void invoke('reorder_services', { orderedIds: ids });
}

function clearDropIndicators() {
  elServiceList
    .querySelectorAll<HTMLElement>('.svc-btn')
    .forEach((el) => el.classList.remove('dragging', 'drop-before', 'drop-after'));
}

function renderSidebar() {
  if (!snapshot) return;
  elServiceList.innerHTML = '';

  const visibleServices = snapshot.config.services.filter((s) => s.enabled);

  visibleServices.forEach((svc, idx) => {
    if (idx > 0 && svc.category !== visibleServices[idx - 1].category) {
      const divider = document.createElement('div');
      divider.className = 'sidebar-divider';
      divider.setAttribute('aria-hidden', 'true');
      elServiceList.appendChild(divider);
    }

    const rt = runtimeFor(svc.id);
    const isActive = svc.id === snapshot!.config.active_service;
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.dataset.serviceId = svc.id;
    btn.className = `svc-btn${isActive ? ' active' : ''}${rt.status === 'sleeping' ? ' sleeping' : ''}`;
    btn.style.setProperty('--svc-accent', getServiceAccent(svc.id));
    const shortcutHint = idx < 9 ? ` (Ctrl+${idx + 1})` : '';
    btn.title = `${svc.name}${shortcutHint}${rt.status === 'sleeping' ? ' — Sleep' : ''} • Trage pentru reordonare`;
    btn.innerHTML = getServiceIconSvg(svc.id, 24, svc.name);

    if (rt.unread_count > 0) {
      const badge = document.createElement('span');
      badge.className = 'svc-badge';
      badge.textContent = rt.unread_count > 99 ? '99+' : String(rt.unread_count);
      btn.appendChild(badge);
    } else if (rt.unread_dot) {
      const dot = document.createElement('span');
      dot.className = 'svc-dot';
      btn.appendChild(dot);
    }

    if (rt.status === 'sleeping') {
      const sleepTag = document.createElement('span');
      sleepTag.className = 'svc-sleep-tag';
      sleepTag.textContent = 'zZ';
      btn.appendChild(sleepTag);
    }

    if (svc.muted) {
      const muteTag = document.createElement('span');
      muteTag.className = 'svc-mute-tag';
      muteTag.textContent = '×';
      muteTag.title = 'Mut';
      btn.appendChild(muteTag);
    }

    let startY = 0;
    let isDragging = false;
    let dropTargetIndex: number | null = null;

    btn.addEventListener('pointerdown', (e) => {
      if (e.button !== 0) return;
      startY = e.clientY;
      isDragging = false;
      dropTargetIndex = null;
      btn.setPointerCapture(e.pointerId);
    });

    btn.addEventListener('pointermove', (e) => {
      if (!btn.hasPointerCapture(e.pointerId)) return;
      const dy = Math.abs(e.clientY - startY);
      if (!isDragging && dy < 6) return;

      if (!isDragging) {
        isDragging = true;
        btn.classList.add('dragging');
      }

      const buttons = Array.from(elServiceList.querySelectorAll<HTMLButtonElement>('.svc-btn'));
      buttons.forEach((b) => b.classList.remove('drop-before', 'drop-after'));

      let insertIdx = buttons.length;
      for (let i = 0; i < buttons.length; i++) {
        const rect = buttons[i].getBoundingClientRect();
        const midY = rect.top + rect.height / 2;
        if (e.clientY < midY) {
          insertIdx = i;
          buttons[i].classList.add('drop-before');
          break;
        }
      }
      if (insertIdx === buttons.length && buttons.length > 0) {
        buttons[buttons.length - 1].classList.add('drop-after');
      }
      dropTargetIndex = insertIdx;
    });

    const finishDrag = (e: PointerEvent, canceled: boolean) => {
      if (btn.hasPointerCapture(e.pointerId)) {
        btn.releasePointerCapture(e.pointerId);
      }
      if (!isDragging) return;

      isDragging = false;
      suppressNextClick = true;
      window.setTimeout(() => {
        suppressNextClick = false;
      }, 60);

      const finalInsertIdx = dropTargetIndex;
      dropTargetIndex = null;
      clearDropIndicators();

      if (canceled || finalInsertIdx === null || !snapshot) return;

      const visibleIds = snapshot.config.services.filter((s) => s.enabled).map((s) => s.id);
      const disabledIds = snapshot.config.services.filter((s) => !s.enabled).map((s) => s.id);
      const fromIdx = visibleIds.indexOf(svc.id);
      if (fromIdx === -1) return;

      let toIdx = finalInsertIdx;
      if (toIdx > fromIdx) {
        toIdx -= 1;
      }
      if (toIdx === fromIdx) return;

      const [moved] = visibleIds.splice(fromIdx, 1);
      visibleIds.splice(toIdx, 0, moved);
      void invoke('reorder_services', { orderedIds: [...visibleIds, ...disabledIds] });
    };

    btn.addEventListener('pointerup', (e) => finishDrag(e, false));
    btn.addEventListener('pointercancel', (e) => finishDrag(e, true));

    btn.addEventListener('click', () => {
      if (suppressNextClick) return;
      void invoke('switch_service', { serviceId: svc.id });
    });

    btn.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      void invoke('show_service_context_menu', { serviceId: svc.id });
    });

    elServiceList.appendChild(btn);
  });

  elBtnSettings.classList.toggle('active', snapshot.overlay_open);
}

function renderTopbarAndStage() {
  if (!snapshot) return;
  const svc = activeService();
  if (!svc) return;
  const rt = runtimeFor(svc.id);

  elTopbarIcon.innerHTML = getServiceIconSvg(svc.id, 18, svc.name);
  elTopbarName.textContent = svc.name;

  if (rt.status === 'sleeping') {
    elTopbarStatus.textContent = 'Sleep';
    elTopbarStatus.className = 'status-pill status-sleeping';
    elSleepBtnLabel.textContent = 'Trezește';
  } else {
    elTopbarStatus.textContent = 'Activ';
    elTopbarStatus.className = 'status-pill status-active';
    elSleepBtnLabel.textContent = 'Sleep';
  }

  elTopbarMutedPill.classList.toggle('hidden', !svc.muted);
  elMuteIconSlot.innerHTML = getMuteIconSvg(svc.muted);
  elBtnMute.classList.toggle('is-on', svc.muted);
  elZoomReset.textContent = `${Math.round(svc.zoom * 100)}%`;

  if (snapshot.overlay_open) {
    elSettingsOverlay.classList.remove('hidden');
    elSleepingView.classList.add('hidden');
    elLoadingView.classList.add('hidden');
  } else if (rt.status === 'sleeping') {
    elSettingsOverlay.classList.add('hidden');
    elLoadingView.classList.add('hidden');
    elSleepingView.classList.remove('hidden');
    elSleepingIcon.innerHTML = getServiceIconSvg(svc.id, 30, svc.name);
    elSleepingTitle.textContent = `${svc.name} este în modul Sleep`;
  } else {
    elSettingsOverlay.classList.add('hidden');
    elSleepingView.classList.add('hidden');
    elLoadingView.classList.remove('hidden');
  }
}

function renderGeneralSettings() {
  if (!snapshot) return;
  const cfg = snapshot.config;
  elOptAutostart.checked = cfg.autostart_enabled;
  elOptStartMinimized.checked = cfg.start_minimized_to_tray;
  elOptMinimizeTray.checked = cfg.minimize_to_tray;
  elOptHibernateMins.value = String(cfg.auto_hibernate_minutes);
  elOptHibernateMailMins.value = String(cfg.auto_hibernate_mail_minutes ?? 0);
}

function renderServicesTab() {
  if (!snapshot) return;
  elServicesCards.innerHTML = '';

  const enabledServices = snapshot.config.services.filter((s) => s.enabled);
  const enabledCount = enabledServices.length;

  snapshot.config.services.forEach((svc, idx) => {
    const rt = runtimeFor(svc.id);
    const total = snapshot!.config.services.length;
    const enabledIdx = svc.enabled ? enabledServices.findIndex((s) => s.id === svc.id) : -1;
    const shortcutBadge =
      enabledIdx >= 0 && enabledIdx < 9 ? `<span class="hint">Ctrl+${enabledIdx + 1}</span>` : '';
    const catLabel = svc.category === 'mail' ? 'Mail' : 'Chat';

    const card = document.createElement('div');
    card.className = `svc-config-card${svc.enabled ? '' : ' is-disabled'}`;

    const statusBadge = !svc.enabled
      ? '<span class="status-pill status-sleeping">Ascuns</span>'
      : rt.status === 'sleeping'
        ? '<span class="status-pill status-sleeping">Sleep</span>'
        : '<span class="status-pill status-active">Încărcat</span>';

    const customBadge = svc.is_custom ? '<span class="svc-cat-pill">Custom</span>' : '';
    const removeBtnHtml = svc.is_custom
      ? '<button type="button" class="btn-danger btn-sm svc-remove-btn">Șterge</button>'
      : '';
    const tgVariant = svc.url.includes('/a') ? 'a' : 'k';
    const tgVariantRowHtml =
      svc.id === 'telegram'
        ? `
        <div class="svc-card-inline">
          <span>Versiune Telegram Web</span>
          <select class="select-input svc-tg-variant">
            <option value="k" ${tgVariant === 'k' ? 'selected' : ''}>Web K (clasic)</option>
            <option value="a" ${tgVariant === 'a' ? 'selected' : ''}>Web A (React — stabil la video/sleep)</option>
          </select>
        </div>`
        : '';

    card.innerHTML = `
      <div class="svc-card-head">
        <div>
          <div class="svc-card-title">${getServiceIconSvg(svc.id, 20, svc.name)} <span>${escapeHtml(svc.name)}</span> <span class="svc-cat-pill">${catLabel}</span> ${customBadge} ${shortcutBadge}</div>
          <div class="svc-card-url">${escapeHtml(svc.url)}</div>
        </div>
        <div class="svc-head-right">
          <div class="svc-order-btns">
            <button type="button" class="btn-ghost btn-xs svc-move-up" title="Mută mai sus" ${idx === 0 ? 'disabled' : ''}>↑</button>
            <button type="button" class="btn-ghost btn-xs svc-move-down" title="Mută mai jos" ${idx === total - 1 ? 'disabled' : ''}>↓</button>
          </div>
          ${statusBadge}
        </div>
      </div>
      <div class="svc-card-controls">
        <label class="svc-card-inline">
          <span>Activ în sidebar</span>
          <input type="checkbox" class="toggle svc-enabled" ${svc.enabled ? 'checked' : ''} ${svc.enabled && enabledCount <= 1 ? 'disabled title="Trebuie să rămână cel puțin un serviciu activ"' : ''} />
        </label>
        <label class="svc-card-inline">
          <span>Încarcă automat la pornire (pt. notificări)</span>
          <input type="checkbox" class="toggle svc-auto-load" ${svc.auto_load_on_start ? 'checked' : ''} />
        </label>
        <label class="svc-card-inline">
          <span>Nu hiberna automat</span>
          <input type="checkbox" class="toggle svc-prevent-hib" ${svc.prevent_hibernate ? 'checked' : ''} />
        </label>
        <label class="svc-card-inline">
          <span>Mut (fără sunet și notificări)</span>
          <input type="checkbox" class="toggle svc-muted" ${svc.muted ? 'checked' : ''} />
        </label>
        <div class="svc-card-inline">
          <span>Zoom (<strong class="svc-zoom-val">${Math.round(svc.zoom * 100)}%</strong>)</span>
          <input type="range" class="svc-zoom-range" min="50" max="200" step="10" value="${Math.round(svc.zoom * 100)}" />
        </div>
        ${tgVariantRowHtml}
      </div>
      <div class="svc-card-actions">
        <button type="button" class="btn-secondary btn-sm svc-sleep-btn" ${!svc.enabled ? 'disabled' : ''}>${rt.status === 'sleeping' ? 'Trezește' : 'Sleep'}</button>
        <button type="button" class="btn-secondary btn-sm svc-reload-btn" ${!svc.enabled ? 'disabled' : ''}>Reîncarcă</button>
        <button type="button" class="btn-secondary btn-sm svc-clear-cache-btn">Curăță cache</button>
        <button type="button" class="btn-ghost btn-sm svc-reset-session-btn" title="Șterge toate datele și cookie-urile acestui serviciu">Reset sesiune</button>
        <button type="button" class="btn-ghost btn-sm svc-custom-btn">CSS / JS</button>
        ${removeBtnHtml}
      </div>
    `;

    card.querySelector('.svc-move-up')!.addEventListener('click', () => {
      moveServiceByDelta(svc.id, -1);
    });
    card.querySelector('.svc-move-down')!.addEventListener('click', () => {
      moveServiceByDelta(svc.id, 1);
    });

    const enabledInput = card.querySelector('.svc-enabled') as HTMLInputElement;
    const autoLoadInput = card.querySelector('.svc-auto-load') as HTMLInputElement;
    const preventHibInput = card.querySelector('.svc-prevent-hib') as HTMLInputElement;
    const mutedInput = card.querySelector('.svc-muted') as HTMLInputElement;
    const zoomRange = card.querySelector('.svc-zoom-range') as HTMLInputElement;
    const zoomVal = card.querySelector('.svc-zoom-val')!;

    const pushServiceSettings = async () => {
      try {
        await invoke('save_service_settings', {
          serviceId: svc.id,
          enabled: enabledInput.checked,
          preventHibernate: preventHibInput.checked,
          autoLoadOnStart: autoLoadInput.checked,
          muted: mutedInput.checked,
          zoom: Number(zoomRange.value) / 100,
        });
      } catch (err) {
        enabledInput.checked = svc.enabled;
        showToast(`Eroare: ${String(err)}`);
      }
    };

    enabledInput.addEventListener('change', () => void pushServiceSettings());
    autoLoadInput.addEventListener('change', () => void pushServiceSettings());
    preventHibInput.addEventListener('change', () => void pushServiceSettings());
    mutedInput.addEventListener('change', () => void pushServiceSettings());
    zoomRange.addEventListener('input', () => {
      zoomVal.textContent = `${zoomRange.value}%`;
    });
    zoomRange.addEventListener('change', () => void pushServiceSettings());

    const tgSelect = card.querySelector('.svc-tg-variant') as HTMLSelectElement | null;
    if (tgSelect) {
      tgSelect.addEventListener('change', async () => {
        const nextVariant = tgSelect.value;
        try {
          await invoke<string>('set_telegram_variant', { variant: nextVariant });
          showToast(
            `Telegram a fost comutat pe Web ${nextVariant.toUpperCase()} (dacă cere login, scanează codul QR o singură dată).`,
          );
        } catch (err) {
          tgSelect.value = tgVariant;
          showToast(`Eroare: ${String(err)}`);
        }
      });
    }

    card.querySelector('.svc-sleep-btn')!.addEventListener('click', () => {
      if (rt.status === 'sleeping') {
        void invoke('switch_service', { serviceId: svc.id });
      } else {
        void invoke('hibernate_service', { serviceId: svc.id });
      }
    });

    card.querySelector('.svc-reload-btn')!.addEventListener('click', () => {
      void invoke('reload_service', { serviceId: svc.id });
      showToast(`Se reîncarcă ${svc.name}...`);
    });

    card.querySelector('.svc-clear-cache-btn')!.addEventListener('click', async () => {
      try {
        await invoke('clear_service_cache', { serviceId: svc.id, fullReset: false });
        showToast(`Cache-ul pentru ${svc.name} a fost curățat (sesiunea păstrată).`);
      } catch (err) {
        showToast(`Eroare: ${String(err)}`);
      }
    });

    card.querySelector('.svc-reset-session-btn')!.addEventListener('click', async () => {
      const confirmed = window.confirm(
        `Sigur dorești să resetezi complet sesiunea pentru ${svc.name}? Va trebui să te autentifici din nou.`,
      );
      if (!confirmed) return;
      try {
        await invoke('clear_service_cache', { serviceId: svc.id, fullReset: true });
        showToast(`Sesiunea pentru ${svc.name} a fost resetată complet.`);
      } catch (err) {
        showToast(`Eroare: ${String(err)}`);
      }
    });

    card.querySelector('.svc-custom-btn')!.addEventListener('click', () => {
      selectedCustomServiceId = svc.id;
      selectTab('custom');
    });

    const removeBtn = card.querySelector('.svc-remove-btn');
    if (removeBtn) {
      removeBtn.addEventListener('click', async () => {
        const confirmed = window.confirm(
          `Ștergi serviciul custom „${svc.name}” din CrisBox?`,
        );
        if (!confirmed) return;
        try {
          await invoke('remove_custom_service', { serviceId: svc.id });
          showToast(`Serviciul ${svc.name} a fost șters.`);
        } catch (err) {
          showToast(`Eroare: ${String(err)}`);
        }
      });
    }

    elServicesCards.appendChild(card);
  });
}

function renderCustomTab() {
  if (!snapshot) return;
  if (!snapshot.config.services.some((s) => s.id === selectedCustomServiceId)) {
    selectedCustomServiceId = snapshot.config.active_service;
  }

  elCustomServicePills.innerHTML = '';
  snapshot.config.services.forEach((svc) => {
    const pill = document.createElement('button');
    pill.type = 'button';
    pill.className = `pill-btn${svc.id === selectedCustomServiceId ? ' active' : ''}`;
    pill.innerHTML = `${getServiceIconSvg(svc.id, 16, svc.name)} <span>${escapeHtml(svc.name)}</span>`;
    pill.addEventListener('click', () => {
      selectedCustomServiceId = svc.id;
      renderCustomTab();
    });
    elCustomServicePills.appendChild(pill);
  });

  const svc = snapshot.config.services.find((s) => s.id === selectedCustomServiceId);
  if (!svc) return;

  elCustomSvcName.textContent = svc.name;
  elCustomEnabled.checked = svc.custom_code_enabled;
  const presetMeta = CLEANUP_PRESET_META[svc.id];
  if (presetMeta) {
    elCleanupPresetRow.classList.remove('hidden');
    elCleanupPresetTitle.textContent = presetMeta.title;
    elCleanupPresetDesc.textContent = presetMeta.desc;
  } else {
    elCleanupPresetRow.classList.add('hidden');
  }
  elCustomCleanupPreset.checked = svc.cleanup_preset_enabled;
  elCustomCssInput.value = svc.custom_css;
  elCustomJsInput.value = svc.custom_js;
}

function renderDownloadDirDisplay(custom: string | null, effective: string) {
  if (custom) {
    elDownloadDirDisplay.textContent = custom;
    elBtnResetDownloadDir.disabled = false;
  } else {
    elDownloadDirDisplay.textContent = effective
      ? `Implicit Windows (${effective})`
      : 'Implicit Windows';
    elBtnResetDownloadDir.disabled = true;
  }
}

async function refreshDownloadDir() {
  try {
    const [custom, effective] = await invoke<[string | null, string]>('get_download_dir');
    renderDownloadDirDisplay(custom, effective);
  } catch {
    elDownloadDirDisplay.textContent = 'Implicit Windows';
  }
}

function updateTopbarDownload(ev: DownloadUpdatedEvent) {
  lastDownloadPath = ev.path;
  elTopbarDownload.classList.remove('hidden', 'is-started', 'is-completed', 'is-interrupted');
  elTopbarDownload.classList.add(`is-${ev.state}`);

  if (ev.state === 'started') {
    elTopbarDownloadText.textContent = `Se descarcă: ${ev.filename}`;
  } else if (ev.state === 'completed') {
    elTopbarDownloadText.textContent = `Salvat: ${ev.filename}`;
  } else {
    elTopbarDownloadText.textContent = `Întrerupt: ${ev.filename}`;
  }
  elBtnTopbarDownloadOpen.title = `${ev.path} • Click pentru a deschide în folder`;

  if (downloadHideTimer !== null) {
    window.clearTimeout(downloadHideTimer);
    downloadHideTimer = null;
  }
  if (ev.state !== 'started') {
    downloadHideTimer = window.setTimeout(() => {
      elTopbarDownload.classList.add('hidden');
    }, 25000);
  }
}

function selectTab(tab: 'general' | 'services' | 'custom') {
  currentTab = tab;
  document.querySelectorAll<HTMLButtonElement>('.tab-btn').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.tab === tab);
  });
  document.getElementById('tab-general')!.classList.toggle('active', tab === 'general');
  document.getElementById('tab-services')!.classList.toggle('active', tab === 'services');
  document.getElementById('tab-custom')!.classList.toggle('active', tab === 'custom');

  if (tab === 'custom') {
    renderCustomTab();
  } else if (tab === 'services') {
    renderServicesTab();
  } else {
    renderGeneralSettings();
    void refreshStorageStats();
    void refreshDownloadDir();
  }
}

function renderAll(next: ShellSnapshot) {
  snapshot = next;
  renderSidebar();
  renderTopbarAndStage();
  if (snapshot.overlay_open) {
    renderGeneralSettings();
    renderServicesTab();
    if (document.activeElement !== elCustomCssInput && document.activeElement !== elCustomJsInput) {
      renderCustomTab();
    }
    if (!wasOverlayOpen && currentTab === 'general') {
      void refreshStorageStats();
      void refreshDownloadDir();
    }
  }
  wasOverlayOpen = snapshot.overlay_open;
}

async function openSettings(tab: 'general' | 'services' | 'custom') {
  if (snapshot) {
    selectedCustomServiceId = snapshot.config.active_service;
  }
  selectTab(tab);
  await invoke('set_overlay_open', { open: true });
}

function bindEvents() {
  document.getElementById('btn-sleep-inactive')!.addEventListener('click', () => {
    void invoke('hibernate_inactive');
    showToast('Serviciile inactive au fost puse în modul Sleep.');
  });

  elBtnSettings.addEventListener('click', () => {
    const isOpen = snapshot?.overlay_open ?? false;
    if (isOpen) {
      void invoke('set_overlay_open', { open: false });
    } else {
      void openSettings('general');
    }
  });

  document.getElementById('btn-quit-app')!.addEventListener('click', () => {
    void invoke('quit_app');
  });

  document.getElementById('btn-quit-general')!.addEventListener('click', () => {
    void invoke('quit_app');
  });

  elBtnCustomCode.addEventListener('click', () => {
    void openSettings('custom');
  });

  document.getElementById('btn-close-settings')!.addEventListener('click', () => {
    void invoke('set_overlay_open', { open: false });
  });

  document.querySelectorAll<HTMLButtonElement>('.tab-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      const tab = btn.dataset.tab as 'general' | 'services' | 'custom';
      selectTab(tab);
    });
  });

  document.getElementById('btn-nav-back')!.addEventListener('click', () => {
    const svc = activeService();
    if (svc) void invoke('navigate_back', { serviceId: svc.id });
  });

  document.getElementById('btn-nav-forward')!.addEventListener('click', () => {
    const svc = activeService();
    if (svc) void invoke('navigate_forward', { serviceId: svc.id });
  });

  document.getElementById('btn-nav-home')!.addEventListener('click', () => {
    const svc = activeService();
    if (svc) void invoke('navigate_home', { serviceId: svc.id });
  });

  document.getElementById('btn-reload')!.addEventListener('click', () => {
    const svc = activeService();
    if (svc) void invoke('reload_service', { serviceId: svc.id });
  });

  document.getElementById('btn-zoom-out')!.addEventListener('click', () => {
    const svc = activeService();
    if (svc) {
      const next = Math.max(0.5, Math.round((svc.zoom - 0.1) * 10) / 10);
      void invoke('set_service_zoom', { serviceId: svc.id, zoom: next });
    }
  });

  document.getElementById('btn-zoom-in')!.addEventListener('click', () => {
    const svc = activeService();
    if (svc) {
      const next = Math.min(2.0, Math.round((svc.zoom + 0.1) * 10) / 10);
      void invoke('set_service_zoom', { serviceId: svc.id, zoom: next });
    }
  });

  elZoomReset.addEventListener('click', () => {
    const svc = activeService();
    if (svc) void invoke('set_service_zoom', { serviceId: svc.id, zoom: 1.0 });
  });

  elBtnMute.addEventListener('click', () => {
    const svc = activeService();
    if (svc) void invoke('set_service_muted', { serviceId: svc.id, muted: !svc.muted });
  });

  elBtnSleepToggle.addEventListener('click', () => {
    const svc = activeService();
    if (!svc) return;
    const rt = runtimeFor(svc.id);
    if (rt.status === 'sleeping') {
      void invoke('switch_service', { serviceId: svc.id });
    } else {
      void invoke('hibernate_service', { serviceId: svc.id });
    }
  });

  document.getElementById('btn-wake-now')!.addEventListener('click', () => {
    const svc = activeService();
    if (svc) void invoke('switch_service', { serviceId: svc.id });
  });

  document.getElementById('btn-open-external')!.addEventListener('click', () => {
    const svc = activeService();
    if (svc) void invoke('open_service_external', { serviceId: svc.id });
  });

  document.getElementById('btn-open-downloads')!.addEventListener('click', () => {
    void invoke('open_download_dir');
  });

  elBtnTopbarDownloadOpen.addEventListener('click', () => {
    if (lastDownloadPath) {
      void invoke('reveal_path', { path: lastDownloadPath });
    } else {
      void invoke('open_download_dir');
    }
  });

  elBtnTopbarDownloadClose.addEventListener('click', () => {
    elTopbarDownload.classList.add('hidden');
    if (downloadHideTimer !== null) {
      window.clearTimeout(downloadHideTimer);
      downloadHideTimer = null;
    }
  });

  elBtnPickDownloadDir.addEventListener('click', async () => {
    try {
      const picked = await invoke<string | null>('pick_download_dir');
      if (picked) {
        renderDownloadDirDisplay(picked, picked);
        showToast(`Folderul de descărcări a fost setat: ${picked}`);
      }
    } catch (err) {
      showToast(`Eroare: ${String(err)}`);
    }
  });

  elBtnResetDownloadDir.addEventListener('click', async () => {
    try {
      const effective = await invoke<string>('reset_download_dir');
      renderDownloadDirDisplay(null, effective);
      showToast(`Folderul de descărcări a revenit la implicit (${effective}).`);
    } catch (err) {
      showToast(`Eroare: ${String(err)}`);
    }
  });

  elBtnOpenDownloadDirSettings.addEventListener('click', () => {
    void invoke('open_download_dir');
  });

  document.getElementById('btn-save-general')!.addEventListener('click', async () => {
    try {
      await invoke('save_general_settings', {
        autoHibernateMinutes: Number(elOptHibernateMins.value),
        autoHibernateMailMinutes: Number(elOptHibernateMailMins.value),
        minimizeToTray: elOptMinimizeTray.checked,
        startMinimizedToTray: elOptStartMinimized.checked,
        autostartEnabled: elOptAutostart.checked,
      });
      showToast('Setările generale au fost salvate.');
    } catch (err) {
      showToast(`Eroare: ${String(err)}`);
    }
  });

  const setBackupButtonsDisabled = (disabled: boolean) => {
    backupBusy = disabled;
    elBtnExportSettings.disabled = disabled;
    elBtnImportSettings.disabled = disabled;
    elBtnExportFull.disabled = disabled;
    elBtnImportFull.disabled = disabled;
  };

  elBtnExportSettings.addEventListener('click', async () => {
    if (backupBusy) return;
    setBackupButtonsDisabled(true);
    try {
      const savedPath = await invoke<string | null>('export_settings_json');
      if (savedPath) {
        showToast('Setările au fost exportate în .json.');
      }
    } catch (err) {
      showToast(`Eroare export setări: ${String(err)}`);
    } finally {
      setBackupButtonsDisabled(false);
    }
  });

  elBtnImportSettings.addEventListener('click', async () => {
    if (backupBusy) return;
    setBackupButtonsDisabled(true);
    try {
      const count = await invoke<number | null>('import_settings_json');
      if (count !== null) {
        showToast(`Setările au fost importate (${count} servicii configurate).`);
      }
    } catch (err) {
      showToast(`Eroare import setări: ${String(err)}`);
    } finally {
      setBackupButtonsDisabled(false);
    }
  });

  elBtnExportFull.addEventListener('click', async () => {
    if (backupBusy) return;
    const passphrase = elBackupPassphrase.value;
    if (passphrase.length < 8) {
      showToast('Introdu o parolă de minim 8 caractere pentru criptare.');
      elBackupPassphrase.focus();
      return;
    }
    setBackupButtonsDisabled(true);
    showToast('Se pregătește exportul criptat (serviciile trec temporar pe Sleep)...');
    try {
      const res = await invoke<BackupExportResult | null>('export_full_backup', { passphrase });
      if (res) {
        elBackupPassphrase.value = '';
        showToast(
          `Backup criptat salvat (${res.cookie_count} cookie-uri, ${formatMb(res.size_bytes)}).`,
        );
      }
    } catch (err) {
      showToast(`Eroare export complet: ${String(err)}`);
    } finally {
      setBackupButtonsDisabled(false);
    }
  });

  elBtnImportFull.addEventListener('click', async () => {
    if (backupBusy) return;
    const passphrase = elBackupPassphrase.value;
    if (!passphrase) {
      showToast('Introdu parola fișierului .crisbox pentru import.');
      elBackupPassphrase.focus();
      return;
    }
    const confirmed = window.confirm(
      'Importul complet va înlocui setările și sesiunile locale cu cele din arhiva .crisbox și va reporni CrisBox. Continui?',
    );
    if (!confirmed) return;

    setBackupButtonsDisabled(true);
    try {
      const res = await invoke<BackupImportResult | null>('import_full_backup', { passphrase });
      if (res) {
        elBackupPassphrase.value = '';
        showToast(
          `Import pregătit (${res.cookie_count} cookie-uri, ${res.service_count} servicii). CrisBox repornește...`,
        );
      }
    } catch (err) {
      showToast(`Eroare import complet: ${String(err)}`);
      setBackupButtonsDisabled(false);
    }
  });

  elBtnClearGlobalCache.addEventListener('click', async () => {
    elBtnClearGlobalCache.disabled = true;
    try {
      const [freed, stats] = await invoke<[number, StorageStats]>('clear_global_cache');
      renderStorageStats(stats);
      showToast(`Cache curățat (${formatMb(freed)} eliberați; login-urile au fost păstrate).`);
    } catch (err) {
      showToast(`Eroare curățare cache: ${String(err)}`);
    } finally {
      elBtnClearGlobalCache.disabled = false;
    }
  });

  elBtnCleanLegacyBackups.addEventListener('click', async () => {
    const confirmed = window.confirm(
      'Ștergi definitiv vechiul backup RustBox și folderul temporar vechi? Sesiunile active CrisBox NU sunt afectate.',
    );
    if (!confirmed) return;
    elBtnCleanLegacyBackups.disabled = true;
    try {
      const [freed, stats] = await invoke<[number, StorageStats]>('cleanup_legacy_backups');
      renderStorageStats(stats);
      showToast(`Backup vechi șters (${formatMb(freed)} eliberați).`);
    } catch (err) {
      showToast(`Eroare la ștergerea backup-ului: ${String(err)}`);
    } finally {
      elBtnCleanLegacyBackups.disabled = false;
    }
  });

  elBtnAddCustomService.addEventListener('click', async () => {
    const name = elCustomSvcNameInput.value.trim();
    const url = elCustomSvcUrlInput.value.trim();
    const category = elCustomSvcCatInput.value as ServiceCategory;
    if (!name || !url) {
      showToast('Completează atât numele cât și URL-ul serviciului.');
      return;
    }
    elBtnAddCustomService.disabled = true;
    try {
      await invoke<string>('add_custom_service', { name, url, category });
      elCustomSvcNameInput.value = '';
      elCustomSvcUrlInput.value = '';
      showToast(`Serviciul „${name}” a fost adăugat!`);
    } catch (err) {
      showToast(`Eroare: ${String(err)}`);
    } finally {
      elBtnAddCustomService.disabled = false;
    }
  });

  document.getElementById('btn-view-preset')!.addEventListener('click', async () => {
    const preset = await invoke<string>('get_service_cleanup_preset', {
      serviceId: selectedCustomServiceId,
    });
    if (!preset) return;
    elCustomCssInput.value = elCustomCssInput.value.trim()
      ? `${elCustomCssInput.value.trim()}\n\n${preset}`
      : preset;
    showToast('Presetul de curățare a fost copiat în editor.');
  });

  const saveCustom = async (reloadServiceNow: boolean) => {
    try {
      await invoke('save_custom_code', {
        serviceId: selectedCustomServiceId,
        customCodeEnabled: elCustomEnabled.checked,
        cleanupPresetEnabled: elCustomCleanupPreset.checked,
        customCss: elCustomCssInput.value,
        customJs: elCustomJsInput.value,
        reloadServiceNow,
      });
      showToast(
        reloadServiceNow
          ? 'Codul custom a fost salvat și serviciul reîncărcat.'
          : 'CSS-ul a fost aplicat live!',
      );
    } catch (err) {
      showToast(`Eroare: ${String(err)}`);
    }
  };

  document.getElementById('btn-apply-css-live')!.addEventListener('click', () => {
    void saveCustom(false);
  });

  document.getElementById('btn-save-custom-reload')!.addEventListener('click', () => {
    void saveCustom(true);
  });

  // Global keyboard shortcuts when focus is in the shell webview
  window.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && snapshot?.overlay_open) {
      e.preventDefault();
      void invoke('set_overlay_open', { open: false });
      return;
    }

    if (e.ctrlKey && !e.altKey && !e.shiftKey) {
      if (e.key >= '1' && e.key <= '9' && snapshot) {
        e.preventDefault();
        const visible = snapshot.config.services.filter((s) => s.enabled);
        const target = visible[Number(e.key) - 1];
        if (target) void invoke('switch_service', { serviceId: target.id });
        return;
      }
      const k = e.key.toLowerCase();
      if (k === 'r') {
        e.preventDefault();
        const svc = activeService();
        if (svc) void invoke('reload_service', { serviceId: svc.id });
        return;
      }
      if (e.key === '=' || e.key === '+') {
        e.preventDefault();
        const svc = activeService();
        if (svc) {
          void invoke('set_service_zoom', {
            serviceId: svc.id,
            zoom: Math.min(2.0, Math.round((svc.zoom + 0.1) * 10) / 10),
          });
        }
        return;
      }
      if (e.key === '-') {
        e.preventDefault();
        const svc = activeService();
        if (svc) {
          void invoke('set_service_zoom', {
            serviceId: svc.id,
            zoom: Math.max(0.5, Math.round((svc.zoom - 0.1) * 10) / 10),
          });
        }
        return;
      }
      if (e.key === '0') {
        e.preventDefault();
        const svc = activeService();
        if (svc) void invoke('set_service_zoom', { serviceId: svc.id, zoom: 1.0 });
        return;
      }
      if (e.key === ',') {
        e.preventDefault();
        void invoke('set_overlay_open', { open: !(snapshot?.overlay_open ?? false) });
      }
    } else if (e.key === 'F5') {
      e.preventDefault();
      const svc = activeService();
      if (svc) void invoke('reload_service', { serviceId: svc.id });
    }
  });
}

async function init() {
  bindEvents();
  await listen<ShellSnapshot>('crisbox://state-changed', (event) => {
    renderAll(event.payload);
  });
  await listen<string>('crisbox://open-custom-code', (event) => {
    selectedCustomServiceId = event.payload;
    selectTab('custom');
  });
  await listen<DownloadUpdatedEvent>('crisbox://download-updated', (event) => {
    updateTopbarDownload(event.payload);
  });
  await listen<number>('crisbox://import-applied', (event) => {
    showToast(`Sesiunile și setările au fost restaurate (${event.payload} cookie-uri).`);
  });
  const initial = await invoke<ShellSnapshot>('get_state');
  renderAll(initial);
  selectTab(currentTab);
}

void init();
