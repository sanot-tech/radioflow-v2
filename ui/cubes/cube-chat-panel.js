/* 🧊 CUBE: chat-panel | 📅 2026-12-21 | 🎯 floating helper button and chat panel shell with 13 quick topics */
import { CHAT_CHIPS } from './cube-chat-chips.js';
import { icon } from './cube-icons.js';

export function createChatDom(root, handlers) {
  const robot = document.createElement('button');
  robot.type = 'button'; robot.className = 'rf-robot'; robot.setAttribute('aria-label', 'Open AI Chat'); robot.title = 'AI Chat';
  robot.append(icon('bot', 24), Object.assign(document.createElement('span'), { className: 'rf-robot-dot' }));
  robot.addEventListener('click', handlers.onRobot);
  const panel = document.createElement('section');
  panel.className = 'rf-chat-panel'; panel.hidden = true; panel.setAttribute('aria-label', 'RadioFlow AI chat');
  panel.innerHTML = `<div class="rf-chat-head"><div><div class="rf-chat-title">RadioFlow AI</div><div class="rf-chat-sub">Ask me to find a station or change the sound</div></div><div><button type="button" class="rf-modal-close" data-chat-min aria-label="Minimize chat">—</button> <button type="button" class="rf-modal-close" data-chat-close aria-label="Close chat">×</button></div></div><div class="rf-chat-messages" data-chat-messages aria-live="polite"></div><div class="rf-chat-chips" data-chat-chips></div><form class="rf-chat-form" data-chat-form><textarea class="rf-chat-input" rows="1" placeholder="Ask me to find a station or change the sound…" aria-label="Message AI assistant" data-chat-input></textarea><button class="rf-chat-send" type="submit" aria-label="Send message">➤</button></form>`;
  const messagesEl = panel.querySelector('[data-chat-messages]'); const inputEl = panel.querySelector('[data-chat-input]'); const chips = panel.querySelector('[data-chat-chips]');
  for (const chip of CHAT_CHIPS) {
    const b = document.createElement('button'); b.type = 'button'; b.className = 'rf-chat-chip'; b.textContent = chip.label; b.title = chip.prompt;
    b.addEventListener('click', () => handlers.onChip(chip)); chips.appendChild(b);
  }
  panel.querySelector('[data-chat-min]').addEventListener('click', handlers.onMinimize);
  panel.querySelector('[data-chat-close]').addEventListener('click', handlers.onClose);
  const form = panel.querySelector('[data-chat-form]');
  form.addEventListener('submit', (event) => { event.preventDefault(); handlers.onSend(inputEl.value); });
  inputEl.addEventListener('keydown', (event) => { if (event.key === 'Enter' && !event.shiftKey) { event.preventDefault(); handlers.onSend(inputEl.value); } });
  inputEl.addEventListener('input', () => handlers.onDraft(inputEl.value));
  root.append(robot, panel);
  return { robot, panel, messagesEl, inputEl };
}
