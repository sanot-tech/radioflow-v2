/* 🧊 CUBE: notifications | 📅 2026-12-21 | 🎯 event toasts; dismissal via CSS animationend, no timers */
import { on } from './cube-events.js';
import { safeText } from './cube-format.js';

function removeToast(el) { if (el && el.parentNode) el.parentNode.removeChild(el); }

export function showToast(message, kind = 'info') {
  const root = document.getElementById('rf-toast-root');
  if (!root) return;
  const el = document.createElement('div');
  el.className = 'rf-toast';
  el.dataset.kind = kind;
  el.setAttribute('role', kind === 'error' ? 'alert' : 'status');
  const text = document.createElement('span');
  text.textContent = safeText(message, 240);
  const close = document.createElement('button');
  close.type = 'button';
  close.setAttribute('aria-label', 'Dismiss notification');
  close.textContent = '×';
  close.addEventListener('click', () => removeToast(el));
  el.append(text, close);
  el.addEventListener('animationend', (event) => { if (event.animationName === 'rf-toast-out') removeToast(el); });
  root.appendChild(el);
}

export function initNotifications() {
  on('rf:toast', (event) => {
    const detail = event.detail || {};
    showToast(detail.message || '', detail.kind || 'info');
  });
}
