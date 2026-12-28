const byId = id => document.getElementById(id)
const desktop = byId('desktop')
const dock = byId('dock')
const notch = byId('toggle')
const live = byId('live')
const reduced = matchMedia('(prefers-reduced-motion: reduce)')
let english = false
const t = (vi, en) => english ? en : vi
const translated = [...document.querySelectorAll('[data-en]')].map(el => [el, el.textContent])

function choices(id, values, select) {
  const group = byId(id)
  for (const value of values) {
    const button = document.createElement('button')
    button.textContent = value
    if (id === 'colors') button.title = value
    button.onclick = () => {
      for (const item of group.children) item.setAttribute('aria-pressed', item === button)
      select(value)
    }
    group.append(button)
  }
  group.firstChild.click()
}

const playback = byId('playback')
let remaining = 768
let timerInterval
function renderTimer() {
  const time = Math.floor(remaining / 60) + ':' + String(remaining % 60).padStart(2, '0')
  byId('summary').textContent = '◷  ' + time
  byId('detail').textContent = t('Hẹn giờ · còn ', 'Timer · remaining ') + time
}

let elapsed = 80
let playing = false
function renderMusic() {
  const seconds = String(elapsed % 60).padStart(2, '0')
  byId('detail').textContent = `Daylight · Aurora   0${Math.floor(elapsed / 60)}:${seconds} / 03:45`
  playback.textContent = playing ? t('Tạm dừng', 'Pause') : t('Phát thử (mô phỏng)', 'Play (simulation)')
}
let musicInterval
playback.onclick = () => {
  playing = !playing
  clearInterval(musicInterval)
  if (playing) musicInterval = setInterval(() => {
    elapsed = (elapsed + 1) % 225
    renderMusic()
  }, 1000)
  renderMusic()
}

function activity(expanded) {
  const index = live.selectedIndex
  byId('summary').textContent = ['●  SmoothX', '', '♫  Daylight'][index]
  const detail = byId('activity')
  playback.hidden = index !== 2
  if (index === 2) renderMusic()
  else if (index === 1) renderTimer()
  else byId('detail').textContent = t('Không có hoạt động', 'No activity')
  detail.hidden = !expanded
  notch.setAttribute('aria-expanded', expanded)
}
notch.onclick = () => activity(byId('activity').hidden)
live.onchange = () => {
  if (playing) playback.click()
  clearInterval(timerInterval)
  if (live.selectedIndex === 1) {
    remaining = 768
    timerInterval = setInterval(() => {
      remaining--
      renderTimer()
      if (!remaining) clearInterval(timerInterval)
    }, 1000)
  }
  activity(true)
}
document.addEventListener('keydown', event => {
  if (event.key === 'Escape') {
    if (event.target === playback) notch.focus()
    activity(false)
  }
  const group = event.target.closest('[role=group], #language')
  if (!group || !event.key.startsWith('Arrow')) return
  event.preventDefault()
  const buttons = [...group.querySelectorAll('button')]
  const step = ['ArrowLeft', 'ArrowUp'].includes(event.key) ? -1 : 1
  buttons[(buttons.indexOf(event.target) + step + buttons.length) % buttons.length].focus()
})

function settings() {
  const preset = desktop.dataset.preset
  const custom = preset === 'Custom'
  const minimal = preset === 'Minimal'
  byId('layouts').hidden = byId('compact').hidden = !custom
  byId('hide').hidden = !(custom || minimal)
  byId('dual').hidden = preset !== 'SmoothX'
  desktop.dataset.layout = custom ? ['corners', 'full', 'center'][byId('layout').selectedIndex] : ''
  desktop.classList.toggle('dual', byId('dual').querySelector('input').checked)
  dock.classList.toggle('compact', minimal || (custom && byId('compact').querySelector('input').checked))
  dock.classList.toggle('hide', (minimal || custom) && byId('hide').querySelector('input').checked)
}
document.querySelector('.settings').onchange = settings
choices('presets', ['MacBook Pro', 'Liquid Glass', 'Custom', 'Classic', 'Minimal', 'SmoothX'], value => {
  desktop.dataset.preset = value
  settings()
})
choices('colors', ['Aurora', 'Glacier', 'Rose', 'Onyx'], value => desktop.dataset.theme = value)

const icons = [
 ['Bắt đầu','#59d9ff','#1e6edb','<path d="M6 6H22V22H6zm20 0H42V22H26zM6 26H22V42H6zm20 0H42V42H26z"/>'],
 ['File Explorer','#ffe697','#ee9a14','<path d="M3 11Q3 7 7 7H20L25 12H41Q45 12 45 16V36Q45 40 41 40H7Q3 40 3 36Z"/><path fill="#ef9c19" d="M3 15h42v12H3z"/><path fill="#eaf3ff" d="M6 17h36v8H6z"/><rect x="3" y="20" width="42" height="20" rx="4"/><path d="M17 40v-4q0-3 3-3h8q3 0 3 3v4" fill="#1689dd"/>'],
 ['Trình duyệt','#55f0d3','#178be1','<circle cx="24" cy="24" r="21"/><path d="M45 23C39 4 9 15 13 27c1 3 3 5 7 6C2 34 1 17 13 8c14-10 31-1 32 15" fill="#28d4bb"/><path d="M42 34C31 50 6 47 5 27c0-10 12-15 20-10-10 0-11 14 4 15 8 1 13-2 13 2" fill="#1062c8"/><path d="M45 24q0 7-13 6c6-10-4-16-12-15 12-6 24 0 25 9" fill="#58f1cc"/>'],
 ['VS Code','#42c7ff','#1477e0','<path d="M3 14l6-4 25 18v15Z" fill="#177fc1"/><path d="M3 34l6 4 25-18V5Z"/><path d="M33 5l11 5v28l-11 5Z" fill="#1496dc"/>'],
 ['Terminal','#414758','#181c24','<rect x="2.5" y="5" width="43" height="38" rx="7" stroke="#babfc9" stroke-width="1.3"/><path d="m12 16 8 8-8 8m12 0h11" stroke="#f3f5fb" stroke-width="3.2" stroke-linecap="round" fill="none"/>'],
 ['Ảnh','#e1f1ff','#5798f5','<rect x="3" y="3" width="42" height="42" rx="10"/><path fill="#2b5acf" d="M3 29 14 17q2-2 4 0l20 26-25 2Q3 45 3 35Z"/><path fill="#1a98aa" d="M6 42 30 21q2-2 4 0l11 9v5q0 10-9 10H13Z"/><circle cx="32" cy="13" r="5" fill="#ffefb1"/>'],
 ['Ghi chú','#ffe37c','#f9a64a','<rect x="5" y="3" width="38" height="42" rx="8"/><path d="M5 14h38v22q0 9-8 9H13q-8 0-8-9" fill="#fff9eb"/><path d="M12 22h24m-24 6h24m-24 6h15" stroke="#beafa0" stroke-width="1.8" stroke-linecap="round"/>'],
 ['Hệ thống','#d3dae5','#596778','<g transform="translate(24 24)"><circle r="17"/><path stroke="url(#f)" stroke-width="7" d="M0-21v42M-21 0h42M-15-15l30 30M15-15l-30 30"/><circle r="11" fill="#344052"/><circle r="7" fill="#76cfff"/></g>']
]

const names = ['Start', 'File Explorer', 'Browser', 'VS Code', 'Terminal', 'Photos', 'Notes', 'Settings']
let selected = 1
function labelIcons() {
  icons.forEach(([vi], index) => {
    const name = t(vi, names[index])
    dock.children[index].title = name
    dock.children[index].setAttribute('aria-label', name)
    dock.children[index].setAttribute('aria-pressed', index === selected)
    if (index === selected) byId('title').textContent = name
  })
}

icons.forEach(([, start, end, art], index) => {
  const button = document.createElement('button')
  const img = new Image()
  img.alt = ''
  img.src = 'data:image/svg+xml,' + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48">
    <defs><linearGradient id="f" x2="0" y2="1"><stop stop-color="${start}"/><stop offset="1" stop-color="${end}"/></linearGradient></defs>
    <g fill="url(#f)">${art}</g></svg>`)
  button.append(img)
  dock.append(button)
  button.onclick = () => {
    selected = index
    labelIcons()
    if (reduced.matches) return
    img.getAnimations().forEach(animation => animation.cancel())
    img.animate([
      'none', 'scale(1.12,.82)', 'translateY(-62%) scale(.94,1.08)', 'translateY(-82%)',
      'translateY(-60%)', 'scale(1.08,.9)', 'translateY(-24%)', 'none'
    ].map(transform => ({transform})), {duration: 720, easing: 'ease-in-out'})
  }
})
function wave(x) {
  for (const button of dock.children) {
    const rect = button.getBoundingClientRect()
    const distance = (x - rect.left) / rect.width - .5
    button.style.setProperty('--scale', 1 + .48 * Math.exp(-distance * distance))
  }
}
dock.onpointermove = event => wave(event.clientX)
dock.onpointerleave = () => wave(Infinity)
dock.onfocusin = event => {
  const rect = event.target.getBoundingClientRect()
  wave(rect.x + rect.width / 2)
}
dock.onfocusout = () => wave(Infinity)

const measurements = {
  pending: ['Đang cập nhật từ phép đo bản 1.0.0', 'Awaiting 1.0.0 measurements'],
  rows: [
    ['SmoothX 1.0.0', ['6 mẫu demo', '6 demo presets'], ['Bố cục, Dock, màu', 'Layout, Dock, colors'], 'Rust · Windows compositor', null],
    ['Smooth (upstream)', 'Islands', ['Sắp xếp widget', 'Widget order'], 'Rust · Windows compositor', null],
    ['Windhawk', 'Mac Island & Dock', ['Theo cấu hình mod', 'Mod settings'], ['Mod trong tiến trình host', 'In-process mod'], null]
  ],
  reference: ['Tham khảo riêng · SmoothX 0.6.0, thanh kép, 5 ghi chú mẫu, AI tắt', 'Historical only · SmoothX 0.6.0, dual bar, 5 mock notes, AI off'],
  values: '14.97 MiB Private Working Set / 23.24 MiB Private Bytes'
}
function compare() {
  const results = byId('results')
  results.replaceChildren()
  for (const row of measurements.rows) {
    const tr = results.insertRow()
    for (const cell of row) {
      const value = cell ?? measurements.pending
      tr.insertCell().textContent = Array.isArray(value) ? t(...value) : value
    }
  }
  byId('reference').textContent = t(...measurements.reference) + ' · ' + measurements.values
}

const repo = 'phanhuynh2606/SmoothX'
const releases = 'https://github.com/' + repo + '/releases'
let release
function showRelease() {
  const card = byId('release')
  const badge = document.createElement('p')
  card.replaceChildren(badge)
  if (!release) {
    badge.textContent = t('Đang kiểm tra phiên bản…', 'Checking latest release…')
    return
  }
  if (release.error) {
    badge.textContent = t(...release.error)
    return
  }
  const {tag_name: tag, published_at, assets} = release
  const date = new Date(published_at).toLocaleDateString(english ? 'en' : 'vi')
  badge.textContent = tag + ' · ' + date
  const prefix = releases + '/download/' + encodeURIComponent(tag) + '/'
  const files = ['smoothx.exe', 'SHA256SUMS.txt']
  const missing = files.filter(file => !assets.some(asset =>
    asset.name === file && asset.browser_download_url === prefix + file))
  function link(url, text) {
    const a = document.createElement('a')
    a.href = url
    a.textContent = text
    a.className = 'cta'
    card.append(a)
  }
  if (missing.length) {
    badge.textContent += t(' · Thiếu hoặc sai tag ', ' · Missing or mismatched ') + missing.join(', ')
    link(releases + '/tag/' + encodeURIComponent(tag), t('Xem bản phát hành', 'View release'))
  } else {
    files.forEach(file => link(prefix + file, file))
  }
}
async function latest() {
  const empty = {error: ['Chưa có bản stable', 'No stable release yet']}
  try {
    const response = await fetch('https://api.github.com/repos/' + repo + '/releases/latest',
      {signal: AbortSignal.timeout(10000)})
    if (response.status === 404) return empty
    if ([403, 429].includes(response.status)) return {error: ['GitHub giới hạn truy cập API', 'GitHub API access limited']}
    if (!response.ok) throw Error()
    const data = await response.json()
    if (data.draft || data.prerelease) return empty
    if (typeof data.tag_name !== 'string' || !data.tag_name || !Array.isArray(data.assets)
        || !Date.parse(data.published_at)) throw Error()
    return data
  } catch {
    return {error: ['Không kết nối được GitHub API. Xem Releases bên dưới.', 'GitHub API unavailable. See Releases below.']}
  }
}

function translate() {
  document.documentElement.lang = english ? 'en' : 'vi'
  for (const [el, vi] of translated) el.textContent = t(vi, el.dataset.en)
  labelIcons()
  activity(!byId('activity').hidden)
  compare()
  showRelease()
}
for (const button of byId('language').children) {
  button.onclick = () => {
    english = button.lang === 'en'
    for (const item of byId('language').children) item.setAttribute('aria-pressed', item === button)
    translate()
  }
}
translate()
latest().then(data => {
  release = data
  showRelease()
})
