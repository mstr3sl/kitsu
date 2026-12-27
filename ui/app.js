'use strict';
const $ = (selector, root = document) => root.querySelector(selector);
const $$ = (selector, root = document) => [...root.querySelectorAll(selector)];
const send = (op, values = {}) => window.ipc.postMessage(JSON.stringify({ op, ...values }));
window.addEventListener('error', (e) => send('error', { message: e.lineno + ' ' + e.message }));
window.addEventListener('unhandledrejection', (e) => send('error', { message: String(e.reason) }));
const icons = {
  plus: 'M5 12h14M12 5v14',
  x: 'M6 6l12 12M6 18L18 6',
  split: 'M5 4h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V6q0-2 2-2ZM12 4v16',
  find: 'M18 10.5a7.5 7.5 0 1 1-15 0a7.5 7.5 0 1 1 15 0M16 16l5 5',
  tune: 'M3 7h4m5 0h9M3 17h9m5 0h4M12 7a2.5 2.5 0 1 1-5 0a2.5 2.5 0 1 1 5 0M17 17a2.5 2.5 0 1 1-5 0a2.5 2.5 0 1 1 5 0',
  terminal: 'M4 5l7 7-7 7M13 19h7',
  folder: 'M2 7q0-2 2-2h5l2 2h9q2 0 2 2v9q0 2-2 2H4q-2 0-2-2ZM3 10h18',
  grid: 'M8 3H3v5M16 3h5v5M3 16v5h5M21 16v5h-5M9 12h6M12 9v6',
  palette: 'M12 2a10 10 0 1 0 0 20q3 0 2-3.5T17 15q5 0 5-4 0-8-10-9ZM7 11h.5M10 7h.5M15 7h.5M17 11h.5',
  up: 'M6 15l6-6 6 6',
  down: 'M6 9l6 6 6-6',
  chip: 'M5 5h14v14H5zM9 9h6v6H9zM9 2v3M15 2v3M9 19v3M15 19v3M2 9h3M2 15h3M19 9h3M19 15h3',
  mac: 'M6 4h12q1 0 1 1v11H5V5q0-1 1-1ZM2 19h20',
};
const svg = (name) =>
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true"><path d="' +
  icons[name] +
  '"/></svg>';
for (const el of $$('[data-i]')) el.innerHTML = svg(el.dataset.i);
const themes = {
  Sundown: [
    '#11111f',
    '#191927',
    '#ff818e',
    '#92e1be',
    '#ffa66d',
    '#ff84ae',
    '#c3a3ff',
    '#80dafe',
    'sundown',
  ],
  Glacier: [
    '#0c1723',
    '#132331',
    '#ff94ac',
    '#80e9d1',
    '#84d9ff',
    '#75aaff',
    '#b1b1ff',
    '#78e7df',
    'glacier',
  ],
  Orchid: [
    '#181125',
    '#211931',
    '#ff8ba7',
    '#8ae6ba',
    '#f89ad9',
    '#e78ffc',
    '#b4a3ff',
    '#80dafe',
    'orchid',
  ],
  Canopy: [
    '#0c1a1d',
    '#152426',
    '#ff937e',
    '#b1dc8a',
    '#83e9ba',
    '#f3c578',
    '#90c9fa',
    '#8ce5d5',
    'canopy',
  ],
};
const defaults = {
  theme: 'Sundown',
  background: 'scene',
  intensity: 92,
  adaptive: true,
  logo: 'fox',
  welcome: true,
  bar: true,
  font: 'JetBrains Mono',
  size: 16,
  spacing: 119,
  cursor: 'block',
  blink: false,
  meta: false,
  scrollback: 10000,
  custom: true,
  icon: 'fox',
  layout: 'two',
  host: true,
  git: true,
  shortPath: false,
};
let prefs = { ...defaults },
  system,
  colors,
  tab,
  sequence = 0,
  page = 'appearance',
  timer,
  uploads = {};
const tabs = [],
  panes = new Map();
const current = () => tab?.focused;
const find = $('#find'),
  query = $('#find input'),
  panel = $('#settings'),
  dialog = $('#confirm'),
  form = $('#form');
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
function toast(message) {
  const e = $('#message');
  e.textContent = message;
  e.hidden = false;
  clearTimeout(timer);
  timer = setTimeout(() => (e.hidden = true), 2800);
}
function updateTheme() {
  colors = themes[prefs.theme] || themes.Sundown;
  const root = document.documentElement.style,
    art = $('#art');
  root.setProperty('--accent', colors[4]);
  root.setProperty('--bar', colors[1]);
  root.setProperty('--base', colors[0]);
  const photo = prefs.background === 'photo' && uploads.wall;
  art.classList.toggle('photo', !!photo);
  document.body.classList.toggle('photoMode', !!photo);
  art.style.backgroundImage = photo ? 'url("' + uploads.wall + '")' : 'url(art/' + colors[8] + '.png)';
  $('#theme span').textContent = prefs.theme;
  $('footer').hidden = !prefs.bar;
  dim();
}
function dim() {
  if (!tab) return;
  let factor = 1;
  for (const p of tab.panes) {
    const t = p.t,
      b = t.buffer.active;
    if (b.type === 'alternate') factor = Math.min(factor, 0.12);
    else if (prefs.adaptive) {
      let used = (b.baseY + b.cursorY - b.viewportY + 1) / t.rows;
      if (b.viewportY < b.baseY) used = 1;
      factor = Math.min(factor, 1 - clamp((used - 0.49) / 0.46, 0, 1) * 0.82);
    }
  }
  $('#art').style.opacity = prefs.background === 'plain' ? 0 : prefs.intensity * 0.01 * factor;
}
const promptFields = {
  userColor: ['User', 4],
  hostColor: ['Host', 6],
  pathColor: ['Folder', 7],
  gitColor: ['Branch', 3],
};
function tint(key) {
  return /^#[a-fA-F0-9]{6}$/.test(prefs[key]) ? prefs[key] : colors[promptFields[key][1]];
}
function termOptions() {
  const [base, bar, red, green, yellow, blue, magenta, cyan] = colors;
  const family = prefs.font === 'JetBrains Mono' ? 'Jet' : prefs.font;
  return {
    fontFamily: family + ', Symbols, Menlo, monospace',
    fontSize: prefs.size,
    lineHeight: prefs.spacing / 100,
    cursorStyle: prefs.cursor,
    cursorBlink: prefs.blink,
    cursorWidth: 2,
    scrollback: prefs.scrollback,
    macOptionIsMeta: prefs.meta,
    drawBoldTextInBrightColors: false,
    theme: {
      background: base + '00',
      foreground: '#f2efff',
      cursor: yellow,
      cursorAccent: base,
      overviewRulerBorder: '#00000000',
      selectionBackground: magenta + '66',
      selectionInactiveBackground: magenta + '40',
      black: '#303045',
      red,
      green,
      yellow,
      blue,
      magenta,
      cyan,
      white: '#dfdfee',
      brightBlack: '#767695',
      brightRed: '#ff9eae',
      brightGreen: tint('gitColor'),
      brightYellow: tint('userColor'),
      brightBlue: '#97baff',
      brightMagenta: tint('hostColor'),
      brightCyan: tint('pathColor'),
      brightWhite: '#ffffff',
      scrollbarSliderBackground: '#acadd82b',
      scrollbarSliderHoverBackground: '#acadd845',
    },
  };
}
// A hand-lettered 7-row pixel wordmark.
function wordmark() {
  const columns = [
    '1111111',
    '1111111',
    '0011100',
    '0110110',
    '1100011',
    '1000001',
    '0000000',
    '1011111',
    '1011111',
    '0000000',
    '0010000',
    '1111110',
    '1111111',
    '0010001',
    '0000000',
    '0011011',
    '0011101',
    '0010101',
    '0010111',
    '0010010',
    '0000000',
    '0011110',
    '0011111',
    '0000001',
    '0011111',
    '0011111',
  ];
  let path = '';
  columns.forEach((bits, x) =>
    [...bits].forEach((bit, y) => {
      if (bit === '1') path += 'M' + x + ' ' + y + 'h1v1h-1z';
    }),
  );
  return (
    '<svg class="wordmark" viewBox="0 0 26 7" preserveAspectRatio="none" shape-rendering="crispEdges" aria-label="Kitsu"><path fill="' +
    colors[4] +
    '" d="' +
    path +
    '"/></svg>'
  );
}
function drawWelcome(p) {
  const w = p.welcome;
  if (!w) return;
  const photo = prefs.logo === 'photo' && uploads.logo;
  w.innerHTML =
    '<img class="mascot' +
    (photo ? ' photo' : '') +
    '" alt=""><div class="system">' +
    wordmark() +
    '</div>';
  $('img', w).src = photo || 'art/fox.png';
  const info = $('.system', w);
  const specs = [
    ['mac', 'OS', 'macOS ' + system.os, 5],
    ['chip', 'Chip', system.chip + '  ·  ' + system.ram + ' GB', 6],
    ['terminal', 'Shell', system.shell, 7],
  ];
  for (const [icon, label, value, c] of specs) {
    const line = document.createElement('div');
    line.className = 'spec';
    line.style.color = colors[c];
    line.innerHTML = svg(icon) + '<b>' + label + '</b><span></span>';
    $('span', line).textContent = value;
    info.append(line);
  }
  const swatches = document.createElement('div');
  swatches.className = 'palette';
  swatches.innerHTML = [
    colors[2],
    colors[4],
    '#ffcf7d',
    colors[3],
    colors[7],
    '#859fff',
    colors[6],
    colors[5],
  ]
    .map((c) => '<i style="background:' + c + '"></i>')
    .join('');
  info.append(swatches);
  positionWelcome(p);
}
function positionWelcome(p) {
  if (!p.welcome || p.group !== tab) return;
  const t = p.t,
    b = t.buffer.active,
    cell = $('.xterm-screen', p.host).getBoundingClientRect().height / t.rows;
  const top = p.marker.line - b.viewportY;
  p.welcome.hidden = b.type === 'alternate' || p.marker.isDisposed || top + p.rows <= 0;
  p.welcome.style.top = top * cell + 'px';
  p.welcome.style.height = (p.rows - 0.7) * cell + 'px';
  p.welcome.style.fontSize =
    Math.min(((p.rows - 1.25) * cell) / 9.4, p.host.clientWidth / 30, 20) + 'px';
}
function dismiss(p) {
  p.welcome?.remove();
  p.welcome = null;
  p.marker?.dispose();
}
function fit(p) {
  if (p.group !== tab || !p.host.clientWidth) return;
  p.fit.fit();
  positionWelcome(p);
  status();
}
function status() {
  const p = current();
  if (!p) return;
  const name = p.path === system.home ? '~' : p.path.split('/').pop() || '/';
  $('.tab.active span').textContent = 'zsh  ·  ' + name;
  $('#path span').textContent = p.path;
  $('#grid span').textContent = p.t.cols + ' × ' + p.t.rows;
  dim();
}
function focus() {
  if (current() && dialog.open === false && find.hidden) current().t.focus();
}
function setActive(group, p = group.focused) {
  if (!find.hidden) hide();
  tab = group;
  if (p) group.focused = p;
  for (const g of tabs) {
    g.node.hidden = g !== group;
    g.btn.classList.toggle('active', g === group);
  }
  for (const part of group.panes) {
    part.node.classList.toggle('active', part === p);
    fit(part);
  }
  group.btn.scrollIntoView({ inline: 'nearest', block: 'nearest' });
  status();
  focus();
}
function newTab() {
  const from = current()?.id;
  const group = { panes: [], node: document.createElement('div'), btn: document.createElement('div') };
  group.node.className = 'workspace';
  $('#space').append(group.node);
  group.btn.className = 'tab';
  group.btn.role = 'tab';
  group.btn.innerHTML =
    svg('terminal') + '<span>zsh</span><button title="Close tab">' + svg('x') + '</button>';
  group.btn.onclick = (e) => {
    if (e.target.closest('button')) check(group.panes);
    else setActive(group);
  };
  $('#tabs').append(group.btn);
  tabs.push(group);
  setActive(group);
  addPane(group, from, true);
}
function addPane(group, from, first = false) {
  const id = ++sequence;
  const node = document.createElement('div');
  node.className = 'pane';
  const host = document.createElement('div');
  host.className = 'surface';
  node.append(host);
  group.node.append(node);
  const t = new Terminal({
    ...termOptions(),
    allowTransparency: true,
    allowProposedApi: true,
    minimumContrastRatio: 1,
    rightClickSelectsWord: true,
    linkHandler: { activate: () => {} },
  });
  const fitAddon = new FitAddon.FitAddon(),
    search = new SearchAddon.SearchAddon();
  for (const addon of [fitAddon, search, new Unicode11Addon.Unicode11Addon()]) t.loadAddon(addon);
  t.unicode.activeVersion = '11';
  const p = { id, t, group, node, host, fit: fitAddon, search, path: system.home, custom: prefs.custom };
  group.panes.push(p);
  panes.set(id, p);
  t.open(host);
  setActive(group, p);
  p.observer = new ResizeObserver(() => fit(p));
  p.observer.observe(host);
  node.addEventListener(
    'mousedown',
    () => {
      if (!panel.hidden) hide();
      if (current() !== p) setActive(group, p);
      else focus();
    },
    true,
  );
  t.onData((data) => send('write', { id, data }));
  t.onResize(({ cols, rows }) => {
    send('resize', { id, cols, rows });
    status();
  });
  t.onScroll(() => {
    positionWelcome(p);
    dim();
  });
  t.onWriteParsed(() => {
    positionWelcome(p);
    dim();
  });
  t.parser.registerOscHandler(133, (data) => {
    if (data.startsWith('A')) send('directory', { id });
    return true;
  });
  t.parser.registerCsiHandler({ final: 'J' }, (args) => {
    if (t.buffer.active.type === 'normal' && (args[0] === 2 || args[0] === 3)) dismiss(p);
    return false;
  });
  t.onBell(() =>
    group.btn.animate([{ background: '#ffac785c' }, { background: '' }], { duration: 280 }),
  );
  search.onDidChangeResults(({ resultIndex, resultCount }) => {
    if (current() === p)
      $('#matches').textContent = query.value
        ? (resultIndex >= 0 ? resultIndex + 1 : 0) + ' / ' + resultCount
        : '';
  });
  t.attachCustomKeyEventHandler((e) => {
    if (e.metaKey) return false;
    if (e.type === 'keydown' && e.altKey && ['ArrowLeft', 'ArrowRight', 'Backspace'].includes(e.key)) {
      send('write', {
        id,
        data: '\x1b' + { ArrowLeft: 'b', ArrowRight: 'f', Backspace: '\x7f' }[e.key],
      });
      e.preventDefault();
      return false;
    }
    return true;
  });
  if (first && prefs.welcome && t.rows >= 14 && t.cols >= 46) {
    p.rows = 8;
    p.marker = t.registerMarker(0);
    p.welcome = document.createElement('div');
    p.welcome.className = 'welcome';
    host.append(p.welcome);
    drawWelcome(p);
    t.write('\r\n'.repeat(p.rows));
  }
  send('start', { id, from, cols: t.cols, rows: t.rows, custom: prefs.custom });
}
function split(down) {
  if (tab.panes.length >= 4) return toast('Open a new tab for more panes.');
  const n = tab.panes.length + 1;
  if ((down ? tab.node.clientHeight / 130 : tab.node.clientWidth / 235) < n)
    return toast('Enlarge the window to add a pane.');
  tab.node.classList.toggle('down', down);
  addPane(tab, current().id);
}
function check(items, quit = false) {
  send('check', { ids: items.map((p) => p.id), quit });
}
function closePanes(ids, quit = false) {
  if (quit || ids.length === panes.size) {
    send('quit');
    return;
  }
  for (const id of ids) {
    const p = panes.get(id);
    if (!p) continue;
    const g = p.group;
    p.observer.disconnect();
    p.t.dispose();
    p.node.remove();
    panes.delete(id);
    send('close', { id });
    g.panes.splice(g.panes.indexOf(p), 1);
    if (!g.panes.length) {
      const index = tabs.indexOf(g);
      tabs.splice(index, 1);
      g.node.remove();
      g.btn.remove();
      if (tab === g) tab = tabs[Math.min(index, tabs.length - 1)];
    } else if (g.focused === p) g.focused = g.panes[0];
  }
  setActive(tab);
}
window.receive = (id, encoded) => {
  const p = panes.get(id);
  if (!p) return;
  const bytes = Uint8Array.from(atob(encoded), (c) => c.charCodeAt(0));
  p.t.write(bytes, () => send('ack', { id, n: bytes.length }));
};
function ask(title, detail, sample, verb, fn) {
  if (dialog.open) return;
  $('#question').textContent = title;
  $('#reason').textContent = detail;
  $('#sample').textContent = sample;
  $('#sample').hidden = !sample;
  $('#cancel').onclick = () => dialog.close();
  $('#proceed').textContent = verb;
  $('#proceed').onclick = () => {
    dialog.close();
    fn();
  };
  dialog.onclose = focus;
  dialog.showModal();
}
function hide() {
  if (!find.hidden) {
    current()?.search.clearDecorations();
    current()?.t.clearSelection();
  }
  panel.hidden = find.hidden = true;
  for (const b of $$('header button')) b.classList.remove('selected');
  focus();
}
function lookup(previous = false, incremental = false) {
  const p = current(),
    search = p.search;
  if (!query.value) {
    search.clearDecorations();
    p.t.clearSelection();
    $('#matches').textContent = '';
    return;
  }
  const decorations = {
    matchBackground: '#57466a',
    matchOverviewRuler: colors[6],
    activeMatchBackground: '#ac5c47',
    activeMatchColorOverviewRuler: colors[4],
  };
  const hit = search[previous ? 'findPrevious' : 'findNext'](query.value, { decorations, incremental });
  if (!hit) $('#matches').textContent = '0 / 0';
}
query.oninput = () => lookup(false, true);
query.onkeydown = (e) => {
  if (e.key === 'Enter') {
    e.preventDefault();
    lookup(e.shiftKey);
  }
};
function action(name) {
  const p = current();
  if (!p) return;
  if (dialog.open) return;
  if (name === 'focus') {
    if (panel.hidden) focus();
    return;
  }
  if (name === 'close' && (!panel.hidden || !find.hidden)) return hide();
  if (name === 'quit') return check([...panes.values()], true);
  if (name === 'hide') return hide();
  if (name === 'copy') {
    const data =
      document.activeElement === query
        ? query.value.substring(query.selectionStart, query.selectionEnd)
        : p.t.getSelection();
    if (data) send('copy', { data });
    return;
  }
  if (name === 'paste') return send('paste');
  if (name === 'all') return document.activeElement === query ? query.select() : p.t.selectAll();
  if (name === 'find') {
    const selected = p.t.getSelection();
    hide();
    find.hidden = false;
    $('header [data-action="find"]').classList.add('selected');
    if (selected && !selected.includes('\n')) query.value = selected;
    query.focus();
    query.select();
    lookup(false, true);
    return;
  }
  if (name === 'previousResult' || name === 'nextResult') return lookup(name === 'previousResult');
  if (name === 'settings' || name === 'appearance') {
    if (name === 'settings' && !panel.hidden) return hide();
    hide();
    if (name === 'appearance') page = 'appearance';
    panel.hidden = false;
    $('header [data-action="settings"]').classList.add('selected');
    renderForm();
    return;
  }
  if (name === 'path') {
    send('copy', { data: p.path });
    toast('Path copied');
    focus();
    return;
  }
  if (name === 'bigger' || name === 'smaller' || name === 'resetZoom') {
    change(
      'size',
      name === 'resetZoom' ? defaults.size : clamp(prefs.size + (name === 'bigger' ? 1 : -1), 10, 28),
    );
    if (!panel.hidden) renderForm();
    focus();
    return;
  }
  if (name === 'wall' || name === 'status') {
    if (name === 'wall')
      change('background', prefs.background === 'plain' ? (uploads.wall ? 'photo' : 'scene') : 'plain');
    else change('bar', !prefs.bar);
    if (!panel.hidden) renderForm();
    focus();
    return;
  }
  hide();
  switch (name) {
    case 'close':
      check([p]);
      break;
    case 'tab':
      newTab();
      break;
    case 'down':
    case 'split':
      split(name === 'down');
      break;
    case 'clear':
      dismiss(p);
      p.t.clear();
      dim();
      break;
    case 'next':
    case 'prev':
      setActive(tabs[(tabs.indexOf(tab) + (name === 'next' ? 1 : -1) + tabs.length) % tabs.length]);
      break;
    case 'nextPane':
    case 'prevPane': {
      const a = tab.panes;
      setActive(tab, a[(a.indexOf(p) + (name === 'nextPane' ? 1 : -1) + a.length) % a.length]);
      break;
    }
  }
}
document.addEventListener('click', (e) => {
  const b = e.target.closest('[data-action]');
  if (b) action(b.dataset.action === 'split' && e.shiftKey ? 'down' : b.dataset.action);
});
$('header').addEventListener('mousedown', (e) => {
  if (e.button === 0 && (['HEADER', 'NAV'].includes(e.target.tagName) || e.target.id === 'drag')) {
    send(e.detail === 2 ? 'zoom' : 'drag');
  }
});
document.addEventListener(
  'keydown',
  (e) => {
    if (dialog.open) return;
    if (e.key === 'Escape' && (!panel.hidden || !find.hidden)) {
      e.stopImmediatePropagation();
      e.preventDefault();
      hide();
      return;
    }
    if (e.metaKey && /^[1-9]$/.test(e.key)) {
      e.preventDefault();
      if (tabs[e.key - 1]) setActive(tabs[e.key - 1]);
    }
    if (e.ctrlKey && e.key === 'Tab') {
      e.preventDefault();
      action(e.shiftKey ? 'prev' : 'next');
    }
    if (e.metaKey && e.key === '+') {
      e.preventDefault();
      action('bigger');
    }
    if (e.metaKey && ['ArrowLeft', 'ArrowRight'].includes(e.key) && document.activeElement !== query) {
      e.preventDefault();
      send('write', { id: current().id, data: e.key === 'ArrowLeft' ? '\x01' : '\x05' });
    }
  },
  true,
);
window.kitsu = async (msg) => {
  const p = panes.get(msg.id);
  switch (msg.event) {
    case 'ready':
      system = msg.system;
      Object.assign(prefs, system.prefs);
      uploads = { logo: system.logo, wall: system.wall };
      updateTheme();
      await Promise.all([
        document.fonts.load('16px Jet'),
        document.fonts.load('bold 16px Jet'),
        document.fonts.load('16px Symbols'),
      ]).catch(() => {});
      newTab();
      break;
    case 'action':
      action(msg.name);
      break;
    case 'checked': {
      const close = () => closePanes(msg.ids, msg.quit);
      if (msg.busy)
        ask(
          'Close running session?',
          'A command is still running. Closing this session will interrupt it.',
          '',
          'Close',
          close,
        );
      else close();
      break;
    }
    case 'exit':
      if (p) {
        if (msg.status === 0) closePanes([p.id]);
        else p.t.writeln('\r\n[Shell exited with status ' + msg.status + '. Press ⌘T for a new shell.]');
      }
      break;
    case 'failed':
      p?.t.writeln('Could not start zsh. ' + msg.message);
      break;
    case 'cwd':
      if (p) {
        p.path = msg.path;
        status();
      }
      break;
    case 'paste': {
      const text = msg.text,
        target = current();
      if (document.activeElement === query) {
        query.setRangeText(text, query.selectionStart, query.selectionEnd, 'end');
        lookup(false, true);
        return;
      }
      if (/[\r\n\x1b]/.test(text))
        ask(
          'Paste into terminal?',
          'This text includes line breaks or escape characters. It could run commands.',
          text.slice(0, 800),
          'Paste',
          () => target.t.paste(text),
        );
      else target.t.paste(text);
      break;
    }
    case 'error':
      toast(msg.message);
  }
};
// Without prompt hooks, poll the visible shell so the directory stays accurate.
setInterval(() => {
  const p = current();
  if (p && !p.custom) send('directory', { id: p.id });
}, 1500);
send('ready');

// Settings are written by the Rust host. Only an enumerated set of prompt flags
// reaches the shell, and the shell reads them at its next natural prompt.
function change(key, value) {
  prefs[key] = value;
  send('save', { prefs });
  updateTheme();
  for (const p of panes.values()) {
    if (
      key.endsWith('Color') ||
      ['theme', 'font', 'size', 'spacing', 'cursor', 'blink', 'meta', 'scrollback', 'reset'].includes(
        key,
      )
    ) {
      p.t.options = termOptions();
      fit(p);
    }
    if (p.welcome && ['theme', 'font', 'size', 'spacing', 'logo', 'reset'].includes(key)) drawWelcome(p);
  }
}
const toggle = (key, text) =>
  '<label><span>' +
  text +
  '</span><input type="checkbox" data-pref="' +
  key +
  '" ' +
  (prefs[key] ? 'checked' : '') +
  '></label>';
const range = (key, text, lo, hi, unit) =>
  '<label><span>' +
  text +
  '</span><input type="range" data-pref="' +
  key +
  '" min="' +
  lo +
  '" max="' +
  hi +
  '" value="' +
  prefs[key] +
  '"><output data-unit="' +
  unit +
  '">' +
  prefs[key] +
  unit +
  '</output></label>';
function select(key, text, items) {
  return (
    '<label><span>' +
    text +
    '</span><select data-pref="' +
    key +
    '">' +
    Object.entries(items)
      .map(
        ([v, label]) =>
          '<option value="' +
          v +
          '" ' +
          (String(prefs[key]) === v ? 'selected' : '') +
          '>' +
          label +
          '</option>',
      )
      .join('') +
    '</select></label>'
  );
}
function segment(key, items) {
  return (
    '<div class="segmented">' +
    Object.entries(items)
      .map(
        ([v, txt]) =>
          '<button data-key="' +
          key +
          '" data-value="' +
          v +
          '" class="' +
          (prefs[key] === v ? 'selected' : '') +
          '">' +
          txt +
          '</button>',
      )
      .join('') +
    '</div>'
  );
}
function images(kind, label) {
  return (
    '<div class="options"><button class="soft" data-upload="' +
    kind +
    '">' +
    label +
    '…</button>' +
    (uploads[kind] ? '<button class="soft" data-remove="' + kind + '">Remove image</button>' : '') +
    '</div>'
  );
}
function colorWells() {
  const fields = Object.entries(promptFields)
    .map(
      ([key, [label]]) =>
        '<label>' +
        label +
        '<input type="color" title="Change ' +
        label.toLowerCase() +
        ' color" data-pref="' +
        key +
        '" value="' +
        tint(key) +
        '"></label>',
    )
    .join('');
  return (
    '<div id="wells">' + fields + '</div><button class="reset" data-palette>Use theme colors</button>'
  );
}
function renderForm(keep = false) {
  const scroll = keep ? form.scrollTop : 0;
  for (const b of $$('[data-page]')) b.classList.toggle('selected', b.dataset.page === page);
  if (page === 'appearance') {
    const themeButtons = Object.entries(themes)
      .map(
        ([name, t]) =>
          '<button data-key="theme" data-value="' +
          name +
          '" class="' +
          (prefs.theme === name ? 'selected' : '') +
          '"><img src="art/' +
          t[8] +
          '.png" alt="">' +
          name +
          '</button>',
      )
      .join('');
    form.innerHTML =
      '<h3>Color theme</h3><div id="themes">' +
      themeButtons +
      '</div><h3>Background</h3>' +
      segment('background', { scene: 'Landscape', plain: 'Solid', photo: 'Image' }) +
      (prefs.background === 'plain'
        ? ''
        : range('intensity', 'Brightness', 5, 100, '%') + toggle('adaptive', 'Dim behind output')) +
      (prefs.background === 'photo' ? images('wall', 'Choose wallpaper') : '') +
      '<hr>' +
      toggle('welcome', 'Show welcome in new tabs') +
      (prefs.welcome ? images('logo', uploads.logo ? 'Replace logo' : 'Use my own logo') : '') +
      (prefs.welcome && uploads.logo
        ? select('logo', 'Welcome logo', { fox: 'Kitsu', photo: 'My image' })
        : '') +
      toggle('bar', 'Show status bar');
  } else if (page === 'prompt') {
    form.innerHTML =
      '<h3>Shell integration</h3>' +
      toggle('custom', 'Use Kitsu’s zsh prompt') +
      (prefs.custom
        ? '<div id="example"></div>' +
          segment('layout', { two: 'Two lines', single: 'One line' }) +
          select('icon', 'Prompt icon', {
            fox: 'Fox',
            mac: 'Apple',
            user: 'Person',
            bolt: 'Lightning',
            none: 'No icons',
          }) +
          toggle('host', 'Show hostname') +
          toggle('git', 'Show Git branch') +
          toggle('shortPath', 'Shorten directory path') +
          colorWells() +
          '<p>Press Return at an empty prompt to see changes. Open a new tab to switch shell integration.</p>'
        : '<p>New tabs will use your own zsh prompt and startup files.</p>');
    if (prefs.custom) preview();
  } else {
    form.innerHTML =
      '<h3>Type</h3>' +
      select('font', 'Font', {
        'JetBrains Mono': 'JetBrains Mono',
        Menlo: 'Menlo',
        Monaco: 'Monaco',
        Courier: 'Courier',
      }) +
      range('size', 'Font size', 10, 28, 'px') +
      range('spacing', 'Line height', 100, 155, '%') +
      '<hr><h3>Cursor</h3>' +
      segment('cursor', { block: 'Block', bar: 'Bar', underline: 'Underline' }) +
      toggle('blink', 'Blink cursor') +
      '<hr>' +
      select('scrollback', 'Scrollback lines', {
        2000: '2,000',
        10000: '10,000',
        25000: '25,000',
        50000: '50,000',
      }) +
      toggle('meta', 'Use Option as Meta');
  }
  form.insertAdjacentHTML('beforeend', '<button class="reset" data-reset>Restore defaults…</button>');
  form.scrollTop = scroll;
}
function preview() {
  const marks = { fox: '\ue830', mac: '', user: '\ue833', bolt: '\ue834', none: '' },
    mark = marks[prefs.icon];
  const w = $('#example');
  w.replaceChildren();
  const add = (text, c) => {
    const span = document.createElement('span');
    span.style.color = c || '#9291ac';
    span.textContent = text;
    w.append(span);
  };
  const two = prefs.layout === 'two';
  if (two) add('╭─ ');
  if (mark) add(mark + '  ', tint('userColor'));
  add(system.home.split('/').pop(), tint('userColor'));
  if (prefs.host) add('@' + system.host, tint('hostColor'));
  add('  ' + (mark ? '\ue831  ' : '') + (prefs.shortPath ? 'src' : '~/src'), tint('pathColor'));
  if (prefs.git && two && system.host.length + system.home.split('/').pop().length < 18)
    add('  ' + (mark ? '\ue832  ' : '') + 'main', tint('gitColor'));
  if (two) add('\n╰─ ');
  add(two ? '❯' : ' ❯', colors[5]);
}
for (const b of $$('[data-page]'))
  b.onclick = () => {
    page = b.dataset.page;
    renderForm();
  };
form.oninput = (e) => {
  const el = e.target,
    key = el.dataset.pref;
  if (!key) return;
  const value =
    el.type === 'checkbox'
      ? el.checked
      : typeof defaults[key] === 'number'
        ? Number(el.value)
        : el.value;
  change(key, value);
  if (el.type === 'range') {
    const out = el.nextElementSibling;
    out.value = value + out.dataset.unit;
  } else if (['custom', 'welcome'].includes(key)) renderForm(true);
  else if (page === 'prompt' && prefs.custom) preview();
};
let picking;
function choose(kind) {
  picking = kind;
  $('#choose').value = '';
  $('#choose').click();
}
form.onclick = (e) => {
  const b = e.target.closest('button');
  if (!b) return;
  const { key, value, upload, remove } = b.dataset;
  if (key) {
    if (key === 'background' && value === 'photo' && !uploads.wall) return choose('wall');
    change(key, value);
    renderForm(true);
  } else if (b.hasAttribute('data-palette')) {
    for (const name of Object.keys(promptFields)) delete prefs[name];
    change('theme', prefs.theme);
    renderForm(true);
  } else if (upload) choose(upload);
  else if (remove) {
    uploads[remove] = '';
    send('image', { kind: remove, data: '' });
    change(remove === 'wall' ? 'background' : 'logo', remove === 'wall' ? 'scene' : 'fox');
    renderForm(true);
  } else if (b.hasAttribute('data-reset')) {
    ask(
      'Restore default settings?',
      'Kitsu will reset all three panels. Your imported images will remain available.',
      '',
      'Restore',
      () => {
        prefs = { ...defaults };
        change('theme', defaults.theme);
        renderForm();
      },
    );
  }
};
$('#choose').onchange = async (e) => {
  const file = e.target.files[0],
    kind = picking;
  if (!file) return;
  if (!/^image\/(png|jpe?g|webp|heic|gif)$/i.test(file.type))
    return toast('Choose a PNG, JPEG, WebP, HEIC or GIF file.');
  if (file.size > 50 * 1024 * 1024) return toast('Choose an image smaller than 50 MB.');
  const url = URL.createObjectURL(file);
  try {
    const img = new Image();
    img.src = url;
    await img.decode();
    const scale = Math.min(1, (kind === 'logo' ? 640 : 2880) / Math.max(img.width, img.height));
    const canvas = document.createElement('canvas');
    canvas.width = Math.max(1, Math.round(img.width * scale));
    canvas.height = Math.max(1, Math.round(img.height * scale));
    canvas.getContext('2d').drawImage(img, 0, 0, canvas.width, canvas.height);
    const data = canvas.toDataURL(kind === 'logo' ? 'image/png' : 'image/jpeg', 0.91);
    if (data.length > 20000000 || data === 'data:,') return toast('Choose a smaller image.');
    uploads[kind] = data;
    send('image', { kind, data });
    change(kind === 'logo' ? 'logo' : 'background', 'photo');
    renderForm(true);
  } catch {
    toast('Unable to load this image. Try PNG or JPEG.');
  } finally {
    URL.revokeObjectURL(url);
  }
};
