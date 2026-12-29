const byId = id => document.getElementById(id)
const desktop = byId('desktop')
const dock = byId('dock')
const notch = byId('lens')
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

const timer = byId('timer')
const pause = byId('pause')
let seconds, interval
function renderActivity() {
  const music = live.selectedIndex === 2
  const active = live.selectedIndex !== 0
  timer.hidden = !active
  desktop.classList.toggle('busy', active)
  desktop.classList.toggle('playing', !!interval)
  notch.setAttribute('aria-expanded', active)
  notch.setAttribute('aria-label', active ? t('Đóng hoạt động', 'Close activity') : t('Bắt đầu hẹn giờ', 'Start timer'))
  byId('remain').hidden = byId('focusLabel').hidden = music
  timer.querySelector('svg').toggleAttribute('hidden', music)
  byId('quick').lastElementChild.setAttribute('aria-pressed', live.selectedIndex === 1)
  byId('track').hidden = byId('equalizer').hidden = !music
  pause.setAttribute('aria-label', interval ? t('Tạm dừng', 'Pause') : t('Tiếp tục', 'Resume'))
  byId('action').setAttribute('d', interval ? 'M8 6v12m8-12v12' : 'M7 5v14l11-7Z')
  byId('stop').setAttribute('aria-label', t('Kết thúc', 'Stop'))
  tick()
}
function tick() {
  if (live.selectedIndex === 2) byId('track').querySelector('progress').value = seconds
  else byId('remain').textContent = Math.floor(seconds / 60) + ':' + String(seconds % 60).padStart(2,'0')
}
function play(on) {
  clearInterval(interval)
  interval = on && setInterval(() => {
    if (live.selectedIndex === 2) seconds = (seconds + 1) % 225
    else if (--seconds === 0) return activity(0)
    tick()
  }, 1000)
  renderActivity()
}
function activity(index) {
  live.selectedIndex = index
  seconds = index === 2 ? 80 : 1500
  play(index !== 0)
}
pause.onclick = () => play(!interval)
byId('stop').onclick = () => {
  activity(0)
  live.focus({preventScroll:true})
}
byId('startFocus').onclick = () => {
  activity(1)
  pause.focus({preventScroll:true})
}
notch.onclick = () => activity(live.selectedIndex ? 0 : 1)
live.onchange = () => activity(live.selectedIndex)

let opener
function showPanel(id, button) {
  const current = desktop.querySelector('.pop:not([hidden])')
  if (current) current.hidden = true
  if (current?.id === id) id = null
  for (const trigger of desktop.querySelectorAll('[data-pop]')) {
    trigger.setAttribute('aria-expanded', trigger.dataset.pop === id)
  }
  if (id) {
    opener = button
    byId(id).hidden = false
    byId(id).querySelector('.close').focus({preventScroll:true})
  } else if (current) opener.focus({preventScroll:true})
}
for (const button of desktop.querySelectorAll('[data-pop], .close')) {
  button.onclick = () => showPanel(button.dataset.pop, button)
}
for (const [i, button] of [...byId('quick').children].entries()) {
  button.onclick = () => {
    const enabled = button.getAttribute('aria-pressed') !== 'true'
    button.setAttribute('aria-pressed', enabled)
    if (i === 2) activity(enabled ? 1 : 0)
    else byId('status').children[i].classList.toggle('muted', !enabled)
  }
}
desktop.addEventListener('click', event => {
  if (!event.target.closest('button,.pop')) showPanel(null)
})
document.addEventListener('keydown', event => {
  if (event.defaultPrevented) return
  if (!event.ctrlKey && event.altKey && !event.metaKey && !event.shiftKey && event.code === 'Space') {
    const bounds = desktop.getBoundingClientRect()
    if (bounds.bottom > 0 && bounds.top < innerHeight) {
      event.preventDefault()
      if (!event.repeat) byId('through').click()
    }
    return
  }
  if (event.key === 'Escape') {
    if (desktop.querySelector('.pop:not([hidden])')) showPanel(null)
    else if (live.selectedIndex) byId('stop').click()
  }
  if (event.target.closest('#tiles') || event.defaultPrevented) return
  const group = event.target.closest('[role=group], #language')
  if (!group || !event.key.startsWith('Arrow')) return
  event.preventDefault()
  const buttons = [...group.querySelectorAll('button')]
  const step = ['ArrowLeft', 'ArrowUp'].includes(event.key) ? -1 : 1
  buttons[(buttons.indexOf(event.target) + step + buttons.length) % buttons.length].focus()
})

const sliders = document.querySelectorAll('#sliders input')
function adjust(control) {
  const value = control.value + control.dataset.unit
  desktop.style.setProperty('--' + control.id, value)
  control.previousElementSibling.querySelector('output').value = value
  control.setAttribute('aria-valuetext', value)
}
for (const control of sliders) control.oninput = () => adjust(control)
function limits() {
  const width = desktop.clientWidth
  byId('s').max = Math.min(52,Math.floor(window.innerWidth*.08))
  byId('s').min = Math.min(26,Number(byId('s').max))
  byId('inset').max = Math.min(120, Math.floor(Math.max(width*.02,(width-870)/2)))
  if (desktop.dataset.preset === 'Custom') sliders.forEach(adjust)
}
function settings() {
  const preset = desktop.dataset.preset
  const custom = preset === 'Custom'
  const minimal = preset === 'Minimal'
  byId('layouts').hidden = byId('sliders').hidden = !custom
  byId('hide').hidden = !custom && !minimal
  byId('dual').hidden = preset !== 'SmoothX'
  desktop.dataset.layout = custom ? ['corners','rail','cluster'][byId('layout').selectedIndex] :
    ({'Liquid Glass':'liquid', 'MacBook Pro':'mac', Classic:'rail', Minimal:'minimal', SmoothX:'islands'})[preset]
  rail.classList.toggle('glass', ['rail','liquid','mac'].includes(desktop.dataset.layout))
  desktop.classList.toggle('single', preset === 'SmoothX' && !byId('dual').querySelector('input').checked)
  dock.classList.toggle('hide', (minimal || custom) && byId('hide').querySelector('input').checked)
  for (const control of sliders) {
    if (custom) adjust(control)
    else desktop.style.removeProperty('--' + control.id)
  }
}
byId('layout').onchange = () => {
  const defaults = [[72,18,16,38,40],[88,9,0,34,32],[75,24,16,40,44]]
  sliders.forEach((control,i) => control.value = defaults[byId('layout').selectedIndex][i])
  settings()
}
byId('dual').onchange = byId('hide').onchange = settings
choices('presets', ['Liquid Glass', 'MacBook Pro', 'Custom', 'Classic', 'Minimal', 'SmoothX'], value => {
  showPanel(null)
  desktop.dataset.preset = value
  for (const img of dock.querySelectorAll('img[data-mac]')) {
    img.src = value === 'MacBook Pro' ? img.dataset.mac : img.dataset.default
  }
  if (dock.children.length) labelIcons()
  byId('hide').querySelector('input').checked = value === 'Minimal'
  settings()
  if (value === 'Liquid Glass') refract()
})
new ResizeObserver(limits).observe(desktop)
const palettes = {Aurora:'violet', Glacier:'ice', Rose:'rose', Onyx:'onyx'}
choices('colors', Object.keys(palettes), value => {
  if (desktop.dataset.palette !== palettes[value]) {
    desktop.dataset.palette = palettes[value]
    wallpaper()
  }
})
activity(0)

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
let selected = 3
function labelIcons() {
  icons.forEach(([vi], index) => {
    const name = t(vi, names[index])
    dock.children[index].setAttribute('aria-label', name)
    dock.children[index].setAttribute('aria-pressed', index === selected)
    if (index === selected) {
      byId('title').textContent = name
      byId('appIcon').src = dock.children[index].firstChild.src
    }
  })
}

icons.forEach(([, start, end, art], index) => {
  const button = document.createElement('button')
  const img = new Image()
  img.alt = ''
  img.src = 'data:image/svg+xml,' + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48">
    <defs><linearGradient id="f" x2="0" y2="1"><stop stop-color="${start}"/><stop offset="1" stop-color="${end}"/></linearGradient></defs>
    <g fill="url(#f)">${art}</g></svg>`)
  if (index < 2) {
    const glyph = index === 0
      ? '<rect width="48" height="48" rx="12" fill="url(#blue)"/>' + Array.from({length:9},(_,i)=>`<rect x="${9+i%3*11}" y="${9+Math.floor(i/3)*11}" width="8" height="8" rx="2" fill="white"/>`).join('')
      : '<path fill="#248de9" d="M0 10Q0 5 5 5H19L23 9H43Q48 9 48 14V39Q48 44 43 44H5Q0 44 0 39Z"/><rect x="3" y="12" width="42" height="14" rx="3" fill="white"/><rect y="15" width="48" height="30" rx="5" fill="url(#blue)"/>'
    img.dataset.default = img.src
    img.dataset.mac = 'data:image/svg+xml,' + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48"><defs><linearGradient id="blue" x2="0" y2="1"><stop stop-color="${index ? '#89dcff':'#7ba8ff'}"/><stop offset="1" stop-color="${index ? '#269bf5':'#2452ce'}"/></linearGradient></defs>${glyph}</svg>`)
  }
  button.className = index > 0 && index < 5 ? 'app live' : 'app'
  button.append(img)
  dock.append(button)
  button.onclick = () => {
    showPanel(index === 6 ? 'memos' : index === 7 ? 'inspector' : null, button)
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
const products = [
  ['SmoothX 1.0.0', ['6 bố cục', '6 layouts'], ['Bố cục, Dock, màu', 'Layout, Dock, colors'], 'Rust · Windows compositor'],
  ['Smooth (upstream)', 'Islands', ['Sắp xếp widget', 'Widget order'], 'Rust · Windows compositor'],
  ['Windhawk', 'Mac Island & Dock', ['Theo cấu hình mod', 'Mod settings'], ['Mod trong tiến trình host', 'In-process mod']]
]

// Per PID. Each metric is [mean, minimum, maximum]. A missing GPU counter is not a zero.
const measurements = [
  ["0.6.0 · Desktop", [23.18138, 23.12891, 23.19141], [72.01458, 71.86719, 72.03125], [0.04208, 0.0, 0.235], [0.00014, 0.0, 0.00831]],
  ["0.6.0 · --watch", [0.46094, 0.46094, 0.46094], [2.20703, 2.20703, 2.20703], [0.0, 0.0, 0.0], null],
  ["1.0.0 · SmoothX Dual", [12.8873, 12.79297, 12.92969], [21.3707, 21.10938, 21.45312], [0.0, 0.0, 0.0], [0.0005, 0.0, 0.03024]],
  ["1.0.0 · MacBook Pro", [13.92135, 13.83594, 13.96094], [22.5252, 22.26953, 22.60547], [0.0, 0.0, 0.0], [0.00039, 0.0, 0.02363]],
  ["1.0.0 · Liquid Glass Live", [13.2334, 12.99609, 14.08594], [21.69622, 21.15234, 23.39844], [0.0, 0.0, 0.0], [0.00061, 0.0, 0.03641]],
  ["1.0.0 · Liquid Glass Wallpaper", [14.42754, 14.33203, 14.46875], [25.19076, 24.92188, 25.26172], [0.0, 0.0, 0.0], [0.00051, 0.0, 0.0303]],
  ["1.0.0 · Liquid Glass Solid", [13.52428, 13.06641, 13.76172], [22.82174, 21.14844, 23.66406], [0.0, 0.0, 0.0], [0.0007, 0.0, 0.04198]],
  [["1.0.0 · Tương tác", "1.0.0 · Active"], [28.77949, 14.69141, 37.14453], [40.91602, 25.14844, 56.67188], [0.18783, 0.0, 4.515], [0.22346, 0.0, 5.72961]]
]

function compare() {
  const charts = byId('charts')
  charts.replaceChildren()
  const runs = measurements.slice(2,7)
  for (const [index,unit] of ['Private Working Set · MiB','Private Bytes · MiB','CPU · %','GPU · %'].entries()) {
    const group = document.createElement('section')
    const heading = document.createElement('h4')
    heading.textContent = unit
    group.append(heading)
    const peak = Math.max(...runs.map(row => row[index+1][0]))
    if (!peak) {
      group.append(t('Cả 5 cấu hình đều ghi nhận 0% khi rảnh.', 'All five idle runs measured 0%.'))
      charts.append(group)
      continue
    }
    for (const row of runs) {
      const entry = document.createElement('div')
      const bar = document.createElement('i')
      const value = row[index+1][0]
      bar.style.width = 100*value/peak + '%'
      entry.append(row[0].replace('1.0.0 · ','').replace('Liquid Glass ','Glass '),bar,value.toFixed(index<2?2:5))
      group.append(entry)
    }
    charts.append(group)
  }
  const productsBody = byId('results')
  productsBody.replaceChildren()
  for (const row of products) {
    const tr = productsBody.insertRow()
    for (const cell of row) tr.insertCell().textContent = Array.isArray(cell) ? t(...cell) : cell
  }
  const metrics = byId('metrics')
  metrics.replaceChildren()
  for (const [label, ...stats] of measurements) {
    const tr = metrics.insertRow()
    tr.insertCell().textContent = Array.isArray(label) ? t(...label) : label
    stats.forEach((stat, i) => {
      const cell = tr.insertCell()
      if (!stat) {
        cell.textContent = '—'
        return
      }
      const [mean, min, max] = stat.map(n => n.toFixed([2, 2, 3, 4][i]))
      cell.textContent = mean
      const range = document.createElement('small')
      range.textContent = min + '–' + max
      cell.append(range)
    })
  }
  byId('reference').textContent = t(
    'Windows 11 Pro 26300 · i5-13600K · RTX 3060 + UHD 770 · Balanced, nguồn AC · một màn hình 1920×1080, 96 DPI (100%). Bản 1.0.0 chạy --try, chỉ đo tiến trình chính với 5 ghi chú mẫu, đồng hồ, trạng thái và Dock. Tắt AI và ẩn lời chào. Các dòng mặc định đo khi rảnh với Live. Lượt tương tác gồm rê Dock, nảy icon, mở bảng và đổi bố cục.',
    'Windows 11 Pro 26300 · i5-13600K · RTX 3060 + UHD 770 · Balanced on AC · one 1920×1080 screen at 96 DPI (100%). Version 1.0.0 ran with --try, main process only, five sample notes, clock, status and Dock. AI off, greeting hidden. Idle with Live unless indicated. The active run includes Dock sweeps, icon bounce, panels and layout changes.'
  )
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
  byId('expand').title = document.fullscreenElement ? t('Thoát toàn màn hình','Exit fullscreen') : t('Toàn màn hình','Fullscreen')
  byId('expand').setAttribute('aria-label',byId('expand').title)
  desktop.querySelector('.forecast').setAttribute('aria-label',t('Thời tiết Đà Lạt, 21 độ','Da Lat weather, 21 degrees'))
  desktop.querySelector('.agenda').setAttribute('aria-label',t('Lịch, duyệt thiết kế lúc 9 giờ 30','Calendar, design review at 9:30'))
  labelIcons()
  renderActivity()
  byId('status').setAttribute('aria-label', t('Hệ thống', 'Control Center'))
  byId('notesBtn').setAttribute('aria-label', t('Ghi chú', 'Notes'))
  for (const close of desktop.querySelectorAll('.close')) close.setAttribute('aria-label', t('Đóng', 'Close'))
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


// Positions are local to this demo, never read from the Windows desktop.
const tiles = byId('tiles')
const cards = [...tiles.children]
const zones = [...rail.querySelectorAll('.cluster')]
const items = [...rail.querySelectorAll('#notesBtn,.stats,.memory,.clock,#status')]
const homes = items.map(el => [el.parentNode,el.nextSibling])
const clamp = (value,max) => Math.max(0,Math.min(max,value))
function moveCard(el,x,y) {
  el.style.left = clamp(Math.round(x/8)*8,tiles.clientWidth-el.offsetWidth)+'px'
  el.style.top = clamp(Math.round(y/8)*8,tiles.clientHeight-el.offsetHeight)+'px'
}
function arrangeCards(active) {
  if (tiles.hidden || !tiles.clientWidth) return
  for (const item of cards) if (item.style.left) moveCard(item,item.offsetLeft,item.offsetTop)
  const other = cards.find(el => el !== active)
  const overlap = (a,b) => a.offsetLeft < b.offsetLeft+b.offsetWidth+5 && b.offsetLeft < a.offsetLeft+a.offsetWidth+5 &&
    a.offsetTop < b.offsetTop+b.offsetHeight+5 && b.offsetTop < a.offsetTop+a.offsetHeight+5
  if (!overlap(active,other)) return
  for (const [x,y] of [[0,0],[tiles.clientWidth,0],[0,tiles.clientHeight],[tiles.clientWidth,tiles.clientHeight]]) {
    moveCard(other,x,y)
    if (!overlap(active,other)) return
  }
  if (tiles.clientHeight >= active.offsetHeight+other.offsetHeight+5) {
    moveCard(active,active.offsetLeft,0)
    moveCard(other,other.offsetLeft,tiles.clientHeight)
  } else {
    if (active.offsetWidth+other.offsetWidth+5>tiles.clientWidth) {
      active.classList.remove('wide')
      other.classList.remove('wide')
    }
    moveCard(active,0,active.offsetTop)
    moveCard(other,tiles.clientWidth,other.offsetTop)
  }
}
function resizeCard(card) {
  card.classList.toggle('wide')
  arrangeCards(card)
}
new ResizeObserver(()=>arrangeCards(cards[0])).observe(tiles)
byId('through').onchange = event => {
  finish(false)
  for (const el of [rail, dock, tiles]) el.inert = event.target.checked
}
byId('widgetToggle').onclick = event => {
  tiles.hidden = !tiles.hidden
  event.currentTarget.setAttribute('aria-pressed',!tiles.hidden)
}
function restoreBar() {
  items.forEach((item,i)=>homes[i][0].insertBefore(item,homes[i][1]))
}
function zoneIndex(x) {
  return clamp(Math.floor((x-rail.getBoundingClientRect().left)*3/rail.clientWidth),2)
}
function drop(item,n) {
  const zone = zones[n]
  if (zone===item.parentNode) return
  const old = item.parentNode, next = item.nextSibling
  zone.append(item)
  const rect = rail.getBoundingClientRect()
  if (rail.scrollWidth>rail.clientWidth+1 || zones.some(el=>el.getBoundingClientRect().right>rect.right+1 || el.scrollWidth>el.clientWidth+1)) old.insertBefore(item,next)
  item.focus({preventScroll:true})
}
let drag
function finish(commit) {
  if (!drag) return
  const {item,id,moved,card,startX,startY,target} = drag
  drag = null
  item.releasePointerCapture(id)
  item.classList.remove('moving')
  delete rail.dataset.drop
  if (!moved) return
  if (card) {
    if (commit) arrangeCards(item)
    else moveCard(item,startX,startY)
  } else if (commit && target!=null) drop(item,target)
}
for (const item of [...cards,...items]) {
  const card=cards.includes(item)
  const enabled=()=>card || desktop.dataset.preset==='Custom'
  let suppress=false
  item.addEventListener('pointerdown', event=>{
    if (!enabled() || drag || event.button!==0) return
    suppress=false
    item.setPointerCapture(event.pointerId)
    drag={item,card,id:event.pointerId,x:event.clientX,y:event.clientY,startX:item.offsetLeft,startY:item.offsetTop}
  })
  item.addEventListener('pointermove',event=>{
    if (drag?.id!==event.pointerId || drag.item!==item) return
    const dx=event.clientX-drag.x,dy=event.clientY-drag.y
    if (!drag.moved && Math.hypot(dx,dy)<5) return
    drag.moved=suppress=true
    item.classList.add('moving')
    if (card) moveCard(item,drag.startX+dx,drag.startY+dy)
    else {
      const r=rail.getBoundingClientRect()
      drag.target=event.clientY<r.top-16 || event.clientY>r.bottom+48 ? null : zoneIndex(event.clientX)
      rail.dataset.drop=drag.target
    }
  })
  item.onpointerup=event=>{if(drag?.id===event.pointerId) finish(true)}
  item.onlostpointercapture=event=>{if(drag?.id===event.pointerId) finish(false)}
  item.addEventListener('click',event=>{
    if (suppress && event.detail) {
      event.stopImmediatePropagation()
      suppress=false
    } else if (card) resizeCard(item)
  },true)
  item.addEventListener('keydown',event=>{
    if (!enabled()) return
    const [dx,dy]=({ArrowUp:[0,-1],ArrowDown:[0,1],ArrowLeft:[-1,0],ArrowRight:[1,0]})[event.key] || []
    if (dx==null) return
    event.preventDefault()
    if (card) {
      moveCard(item,item.offsetLeft+dx*16,item.offsetTop+dy*16)
      arrangeCards(item)
    } else if (dx) drop(item,clamp(zones.indexOf(item.parentNode)+dx,2))
  })
}
document.addEventListener('keydown',event=>{
  if (event.key==='Escape' && drag) {event.preventDefault();finish(false)}
},true)
byId('presets').addEventListener('click',()=>{
  rail.querySelector('.clock').tabIndex=desktop.dataset.preset==='Custom' ? 0 : -1
  if (desktop.dataset.preset!=='Custom') restoreBar()
})
byId('resetDemo').onclick=()=>{
  for (const el of cards) {el.removeAttribute('style');el.classList.remove('wide')}
  arrangeCards(cards[0])
  if (tiles.hidden) byId('widgetToggle').click()
  if (tiles.inert) byId('through').click()
  restoreBar()
  byId('layout').selectedIndex=0
  byId('layout').onchange()
  byId('dual').querySelector('input').checked=true
  byId('hide').querySelector('input').checked=desktop.dataset.preset==='Minimal'
  byId('colors').firstChild.click()
  showPanel(null)
  activity(0)
  settings()
}
const expand=byId('expand')
expand.hidden=!document.fullscreenEnabled
expand.onclick=async()=>{
  try {
    if(document.fullscreenElement) await document.exitFullscreen()
    else await byId('demo').requestFullscreen()
  } catch { byId('demo').scrollIntoView() }
}
document.addEventListener('fullscreenchange',()=>{
  expand.setAttribute('aria-pressed',!!document.fullscreenElement)
  translate()
})
