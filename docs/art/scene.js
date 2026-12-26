// Draws one tactical scene from code: hexes, mechs, monsters, fungus, light. No DOM, so it also runs in node.
// P: mood 0 = undercity, 1 = overgrown ruins; moss, light, depth, fog, motion 0..1; outline 0|1; res 1|2; ui 0|1|2
const Scene = (() => {
  const W = 384, H = 216
  const clamp = (v, a = 0, b = 1) => (v < a ? a : v > b ? b : v), mix = (a, b, t) => a + (b - a) * t
  const hash = (x, y) => {
    let n = (Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263)) | 0
    n = Math.imul(n ^ (n >>> 13), 1274126177)
    return ((n ^ (n >>> 16)) >>> 0) / 4294967296
  }
  const noise = (x, y) => {
    const i = Math.floor(x), j = Math.floor(y), u = x - i, v = y - j, s = u * u * (3 - 2 * u), t = v * v * (3 - 2 * v)
    return mix(mix(hash(i, j), hash(i + 1, j), s), mix(hash(i, j + 1), hash(i + 1, j + 1), s), t)
  }
  const fbm = (x, y) => noise(x, y) * 0.55 + noise(x * 2.1 + 7, y * 2.1 + 3) * 0.3 + noise(x * 4.3 + 1, y * 4.3 + 9) * 0.15
  const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5].map(v => (v + 0.5) / 16)

  // [undercity, overgrown, shine]
  const MATS = {
    plate: ['4a4a60', '6d6554', 0.25], stone: ['565068', '857a68', 0], mud: ['3c3444', '5f5138', 0], wall: ['2c2838', '463c30', 0],
    brass: ['c08a3c', 'b8924e', 0.9], copper: ['a8553a', '9c6242', 0.7], iron: ['4c5064', '5c5c58', 0.5], steel: ['8f98b4', 'a3a496', 0.8],
    dark: ['221e2c', '2c2822', 0.1], glass: ['3fd8d0', '7fd4c0', 1.2], flesh: ['7a3f86', '80586a', 0.35], bone: ['d8c8b8', 'dccfa8', 0.2],
    moss: ['2f7a5c', '6f8f34', 0], fern: ['3fa878', '9ab84a', 0], cap: ['c2458f', 'd9853a', 0.3], water: ['0f4a40', '3c5a3a', 0.6], panel: ['17131f', '1c1a14', 0],
  }
  const rgb = h => [0, 2, 4].map(i => parseInt(h.slice(i, i + 2), 16) / 255)
  const RAW = Object.fromEntries(Object.entries(MATS).map(([k, [a, b, s]]) => [k, [rgb(a), rgb(b), s]]))
  const two = (a, b) => m => rgb(a).map((v, i) => mix(v, rgb(b)[i], m))
  const TOXIC = two('2dff9c', 'a8c04a'), NEON = two('ff3fa4', 'ffb35c'), SPORE = two('57f0ff', 'ffe08a'), FIRE = two('ff7a2a', 'ff9a3c')
  const CORE = two('4ff5e6', '9ff0d0'), EYE = two('ff4a5e', 'ff6a3a'), MOVE = two('4ff5e6', 'f2e6b0')

  const TW = 36, PITCH = 26, HEXR = TW / Math.sqrt(3), SQ = (HEXR * 1.5) / PITCH
  const COLS = 13, ROWS = 11
  const centre = (c, r) => [c * TW + (r & 1 ? TW / 2 : 0) - 10, r * PITCH - 8]
  // Height steps and ground kinds of the map. w = water.
  const MAP = ['2210000w01122', '221000ww01122', '110p00w000112', '1ppp0ww0ppp01', '0pppp0w0pppp0', '00pp00ww0ppp0', '0000p00w00p01', '1100pp0ww0112', '22100000w0122', '222110000w012', '2221110000w01']
  const REACH = new Set(['2,4', '3,4', '4,4', '2,5', '3,5', '4,5', '2,3', '3,3', '4,6', '3,6'])

  function make(P) {
    const S = P.res, w = W * S, h = H * S, n = w * h, m = P.mood
    const M = Object.fromEntries(Object.entries(RAW).map(([k, [a, b, s]]) => [k, [...a.map((v, i) => mix(v, b[i], m)), s]]))
    const L = { c: new Float32Array(n * 3), v: new Float32Array(n * 3), e: new Float32Array(n * 3), sh: new Float32Array(n).fill(1), sp: new Float32Array(n), id: new Uint8Array(n) }
    let B = L, grp = 1
    const lights = []
    const add = (x, y, z, R, col, i, flick = 0) => lights.push({ x, y, z, R, col, i, flick })

    function plot(px, py, mat, nx, ny, nz, o = {}) {
      if (px < 0 || py < 0 || px >= w || py >= h) return
      const x = (px + 0.5) / S, y = (py + 0.5) / S, i = py * w + px, k = i * 3
      let [r, g, b, s] = M[mat], sh = o.shade ?? 1
      const wear = 0.82 + 0.3 * noise(x * 0.45, y * 0.45)
      if (s > 0.6 && mat !== 'glass' && fbm(x * 0.16 + 40, y * 0.16) > 0.6) [r, g, b] = [r * 0.72, g * 0.55, b * 0.5]
      const grow = o.grow ?? 1
      if (grow > 0) {
        const f = fbm(x * 0.09 + (o.seed ?? 0), y * 0.09 + 5) + clamp(-ny, -0.4, 0.8) * 0.22 * grow + (o.edge ?? 0)
        if (f > 1.02 - P.moss * 0.6 * grow) {
          const a = M.moss, t = 0.62 + 0.75 * noise(x * 0.95, y * 0.95)
          ;[r, g, b, s] = [a[0] * t, a[1] * t, a[2] * t, 0]
          nx += (noise(x * 0.8 + 9, y * 0.8) - 0.5) * 1.1; ny += (noise(x * 0.8, y * 0.8 + 9) - 0.5) * 1.1
        }
      }
      sh *= wear
      B.c[k] = r * sh; B.c[k + 1] = g * sh; B.c[k + 2] = b * sh
      const q = Math.hypot(nx, ny, nz) || 1
      B.v[k] = nx / q; B.v[k + 1] = ny / q; B.v[k + 2] = nz / q
      const e = o.em
      if (e && e[3] > 0.8) { B.c[k] *= 0.25; B.c[k + 1] *= 0.25; B.c[k + 2] *= 0.25 }
      B.e[k] = e ? e[0] * e[3] : 0; B.e[k + 1] = e ? e[1] * e[3] : 0; B.e[k + 2] = e ? e[2] * e[3] : 0
      B.sh[i] = 1; B.sp[i] = s; B.id[i] = o.id ?? grp
    }
    // A rounded form: pow 2 = ellipse, 4 = box with round corners. top = only the upper part (a dome).
    function blob(cx, cy, rx, ry, mat, o = {}) {
      const p = o.pow ?? 2, y1 = o.top != null ? cy + ry * o.top : cy + ry
      for (let py = Math.floor((cy - ry) * S); py <= y1 * S; py++) for (let px = Math.floor((cx - rx) * S); px <= (cx + rx) * S; px++) {
        const u = ((px + 0.5) / S - cx) / rx, v = ((py + 0.5) / S - cy) / ry, d = Math.abs(u) ** p + Math.abs(v) ** p
        if (d > 1 || (py + 0.5) / S > y1) continue
        const f = p > 2 ? 0.9 : 1
        plot(px, py, mat, u * Math.abs(u) ** (p - 2) * f, v * Math.abs(v) ** (p - 2) * f, Math.sqrt(1 - d) + 0.12, { ...o, shade: (o.shade ?? 1) * (d > 0.8 ? 0.66 : 1) })
      }
    }
    function rod(x1, y1, x2, y2, r, mat, o = {}) {
      const dx = x2 - x1, dy = y2 - y1, l2 = dx * dx + dy * dy || 1
      for (let py = Math.floor((Math.min(y1, y2) - r) * S); py <= (Math.max(y1, y2) + r) * S; py++) for (let px = Math.floor((Math.min(x1, x2) - r) * S); px <= (Math.max(x1, x2) + r) * S; px++) {
        const x = (px + 0.5) / S, y = (py + 0.5) / S, t = clamp(((x - x1) * dx + (y - y1) * dy) / l2)
        const u = (x - x1 - dx * t) / r, v = (y - y1 - dy * t) / r, d = u * u + v * v
        if (d <= 1) plot(px, py, mat, u, v, Math.sqrt(1 - d) + 0.1, { ...o, shade: (o.shade ?? 1) * (d > 0.75 ? 0.75 : 1) })
      }
    }
    function shadow(cx, cy, rx, ry, a = 0.6) {
      for (let py = Math.max(0, Math.floor((cy - ry) * S)); py <= (cy + ry) * S && py < h; py++) for (let px = Math.max(0, Math.floor((cx - rx) * S)); px <= (cx + rx) * S && px < w; px++) {
        const d = (((px + 0.5) / S - cx) / rx) ** 2 + (((py + 0.5) / S - cy) / ry) ** 2
        if (d < 1) B.sh[py * w + px] *= 1 - a * (1 - d * d)
      }
    }

    // ---- ground
    const step = 1 + P.depth * 11
    const waterPix = []
    function hex(c, r) {
      const kind = MAP[r]?.[c] ?? '0', [cx, cy0] = centre(c, r)
      const lvl = kind === 'w' ? -0.7 : kind === 'p' ? 0 : +kind, lift = Math.round(lvl * step), cy = cy0 - lift
      const mat = kind === 'w' ? 'water' : kind === 'p' ? 'plate' : hash(c * 7, r * 13) > 0.45 ? 'stone' : 'mud', reach = REACH.has(`${c},${r}`)
      const half = TW / 2, hh = (PITCH * 4) / 3 / 2
      const inside = (dx, dy) => Math.min(half - Math.abs(dx), (hh - Math.abs(dy) - (Math.abs(dx) * hh) / 2 / half) * 0.87)
      // The side walls, then the top face.
      const down = Math.max(0, Math.round((lvl + 0.7) * step))
      if (kind !== 'w') for (let d = down * S; d > 0; d--) for (let px = Math.floor((cx - half) * S); px < (cx + half) * S; px++) {
        const dx = (px + 0.5) / S - cx, edge = hh - (Math.abs(dx) * hh) / 2 / half
        const py = Math.floor((cy + edge) * S) + d - 1
        const brick = (Math.floor(py / S / 4) + Math.floor((px / S + (Math.floor(py / S / 4) & 1) * 4) / 8)) & 1
        plot(px, py, 'wall', dx > 0 ? 0.5 : -0.5, 0.75, 0.35, { id: 0, shade: (brick ? 1 : 0.86) * (py / S % 4 < 1 ? 0.7 : 1), grow: 0.95, seed: 20, edge: 0.16 * (1 - d / (down * S + 1)) })
      }
      for (let py = Math.floor((cy - hh) * S); py <= (cy + hh) * S; py++) for (let px = Math.floor((cx - half) * S); px < (cx + half) * S; px++) {
        const x = (px + 0.5) / S, y = (py + 0.5) / S, dx = x - cx, dy = y - cy, e = inside(dx, dy)
        if (e < (kind === 'w' ? -0.5 : 0) || px < 0 || py < 0 || px >= w || py >= h) continue
        const rim = e < 1.1
        if (kind === 'w') {
          const t = fbm(x * 0.12, y * 0.2), tox = TOXIC(m), a = clamp(t * 1.9 - 0.62) * mix(0.5, 0.18, m)
          plot(px, py, 'water', 0, 0, 1, { id: 0, grow: 0, em: [...tox, a] })
          waterPix.push(py * w + px)
          continue
        }
        let nx = (noise(x * 0.5 + 3, y * 0.5) - noise(x * 0.5 + 3.6, y * 0.5)) * 1.3, ny = (noise(x * 0.5, y * 0.5 + 3) - noise(x * 0.5, y * 0.5 + 3.6)) * 1.3, shade = rim ? 0.45 : 1
        if (mat === 'plate') {
          nx *= 0.25; ny *= 0.25
          const gx = ((dx + 40) % 12) - 6, gy = ((dy + 40) % 9) - 4.5
          if (Math.abs(gx) < 0.55 || Math.abs(gy) < 0.55) shade *= 0.6
          if (Math.abs(Math.abs(gx) - 4.6) < 0.6 && Math.abs(Math.abs(gy) - 3.2) < 0.6) shade *= 1.5
        } else if (mat === 'stone') { if (Math.abs(noise(x * 0.22 + 50, y * 0.22) - 0.5) < 0.028) shade *= 0.55 }
        if (!rim && e < 2.4) { nx += dx / 20; ny += dy / 14 }
        const o = { id: 0, shade, grow: 0.92, edge: e < 5 ? 0.05 : 0 }
        if (reach && e < 2.3 && e > 0.8) { o.em = [...MOVE(m), 0.6]; o.grow = 0 }
        plot(px, py, mat, nx, ny, 1, o)
      }
      return lift
    }
    const lifts = {}
    for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) lifts[`${c},${r}`] = hex(c, r)
    const at = (c, r, dx = 0, dy = 0) => { const [x, y] = centre(c, r); return [x + dx, y - lifts[`${c},${r}`] + dy] }

    // ---- plants and things that do not move
    const next = () => (grp = (grp % 250) + 1)
    function shroom(x, y, tall, r, glow = 1) {
      next(); shadow(x, y, r * 1.1, r * 0.4)
      const lean = (hash(x, y) - 0.5) * 3
      rod(x, y, x + lean, y - tall, r * 0.24 + 0.4, 'bone', { grow: 0.5 })
      const s = SPORE(m)
      blob(x + lean, y - tall + r * 0.1, r * 0.86, r * 0.3, 'bone', { grow: 0, em: [...s, 0.55 * glow] })
      blob(x + lean, y - tall, r, r * 0.72, 'cap', { grow: 0, top: 0.12 })
      for (const [u, v] of [[-0.45, -0.25], [0.2, -0.45], [0.55, -0.12], [-0.05, -0.1]]) blob(x + lean + u * r, y - tall + v * r, r * 0.13 + 0.25, r * 0.1 + 0.25, 'bone', { grow: 0, em: [...s, 0.35] })
      if (r > 4) add(x + lean, y - tall + 4, 9, 26 + r * 4, s, 0.55 * glow, 0.12)
    }
    function fern(x, y, k, seed = 1) {
      const old = grp
      grp = 0
      for (let i = 0; i < 9; i++) {
        const a = -Math.PI * (0.1 + (0.8 * i) / 8), l = k * (0.7 + 0.5 * hash(i, seed)), ex = x + Math.cos(a) * l, ey = y + Math.sin(a) * l * 0.8
        rod(x, y, (x + ex) / 2, (y + ey) / 2 - k * 0.15, 0.7, 'fern', { grow: 0, shade: 0.7 }); rod((x + ex) / 2, (y + ey) / 2 - k * 0.15, ex, ey + k * 0.12, 0.6, 'fern', { grow: 0, shade: 1.25 })
      }
      grp = old
    }
    // Shelf fungus: flat half discs on a wall.
    function shelf(x, y, r, count) {
      for (let i = 0; i < Math.round(count * (0.4 + P.moss)); i++) {
        next()
        const u = x + (hash(i, x) - 0.5) * r * 1.6, v = y + i * r * 0.62 - r * 0.4, q = r * (1 - i * 0.12)
        blob(u, v + q * 0.2, q * 0.9, q * 0.3, 'bone', { grow: 0, em: [...SPORE(m), 0.4] }); blob(u, v, q, q * 0.5, 'cap', { grow: 0, top: 0.2 }); blob(u, v - q * 0.1, q * 0.6, q * 0.22, 'bone', { grow: 0, shade: 0.8, top: 0 })
      }
    }
    // Pale threads of the fungus on the ground.
    function threads(x, y, R, seed) {
      for (let i = 0; i < 4 + 7 * P.moss; i++) {
        let a = hash(i, seed) * 6.283, u = x, v = y
        for (let d = 0; d < R * (0.5 + 0.6 * hash(i, seed + 1)); d += 3) {
          const p = u, q = v
          a += (hash(i * 9 + d, seed) - 0.5) * 1.3; u += Math.cos(a) * 3; v += Math.sin(a) * 2.1
          rod(p, q, u, v, 0.75 - d / R * 0.35, 'bone', { grow: 0, id: 0, shade: 0.85, em: [...SPORE(m), 0.1 + 0.12 * P.light] })
        }
      }
    }
    function pipe(x1, y1, x2, y2, r) {
      next(); shadow((x1 + x2) / 2, (y1 + y2) / 2 + r + 2, Math.abs(x2 - x1) / 2, r * 0.8, 0.5)
      rod(x1, y1, x2, y2, r, 'copper', { grow: 1.05 })
      const len = Math.hypot(x2 - x1, y2 - y1), ux = (x2 - x1) / len, uy = (y2 - y1) / len
      for (let d = 14; d < len; d += 30) { rod(x1 + ux * d, y1 + uy * d - r, x1 + ux * d, y1 + uy * d + r, 2, 'brass', { grow: 0.9 }) ; for (const v of [-0.6, 0, 0.6]) blob(x1 + ux * d, y1 + uy * d + v * r, 1, 1, 'steel', { grow: 0 }) }
      for (let i = 0; i < 9 * P.moss + 1; i++) { const d = hash(i, 77) * len, vx = x1 + ux * d, vy = y1 + uy * d + r * 0.7, l = 6 + 15 * hash(i, 78); rod(vx, vy, vx + 1.5, vy + l, 0.8, 'moss', { grow: 0, id: 0, shade: 1.2 }); for (let j = 3; j < l; j += 4) blob(vx + (j % 8 < 4 ? -0.8 : 2.2), vy + j, 1.3, 1, 'fern', { grow: 0, id: 0 }) }
      shelf(x1 + ux * len * 0.36, y1 + uy * len * 0.36 + r * 0.5, r * 0.62, 3); shelf(x1 + ux * len * 0.8, y1 + uy * len * 0.8 + r * 0.4, r * 0.5, 2)
    }
    function pillar(x, y, r, tall) {
      next(); shadow(x + 5, y, r * 1.7, r * 0.7)
      blob(x, y - tall / 2, r, tall / 2 + 2, 'stone', { pow: 6, grow: 1.05 })
      for (const v of [0.12, 0.5, 0.88]) blob(x, y - tall * v, r + 1.4, 1.8, 'brass', { pow: 5, grow: 0.9 })
      blob(x, y - tall, r + 0.5, r * 0.42, 'wall', { grow: 1 })
      shelf(x - r * 0.7, y - tall * 0.42, r * 0.7, 3)
    }
    function lamp(x, y) {
      next(); shadow(x, y, 6, 2.5)
      rod(x, y, x, y - 30, 1.2, 'iron', { grow: 0.7 }); rod(x, y - 30, x + 7, y - 33, 1, 'iron', { grow: 0 })
      blob(x + 8, y - 28, 3.6, 4.6, 'glass', { grow: 0, em: [...NEON(m), 0.95] }); blob(x + 8, y - 28, 1.5, 2.2, 'bone', { grow: 0, em: [1, 0.9, 0.8, 0.7] }); blob(x + 8, y - 33, 4, 1.6, 'brass', { grow: 0 })
      add(x + 8, y - 20, 14, 92, NEON(m), 1.1, 0.08)
    }
    pipe(-6, 34, 128, 22, 8); pillar(152, 48, 8, 36); pipe(300, 208, 396, 190, 7); pillar(362, 62, 10, 44); pillar(20, 206, 9, 32)
    lamp(...at(4, 3, 8, 4)); lamp(...at(10, 7, 0, 2))
    threads(...at(1, 4, -8, 4), 26, 3); threads(...at(9, 1, 2, 4), 22, 4); threads(...at(5, 7, 0, 7), 24, 5); threads(...at(11, 5, 2, 5), 24, 6); threads(...at(8, 6, 4, 0), 20, 7)
    shroom(...at(1, 4, -9, 1), 20, 10.5); shroom(...at(1, 4, 5, 7), 9, 5.5); shroom(...at(1, 4, -19, 9), 7, 4.5)
    shroom(...at(9, 1, 2, 2), 14, 8); shroom(...at(9, 1, 13, 6), 7, 4.5)
    shroom(...at(5, 7, 0, 5), 12, 7.5); shroom(...at(5, 7, -10, 8), 6, 4); shroom(...at(5, 7, 11, 9), 5, 3.4)
    shroom(...at(11, 5, 6, 3), 17, 9); shroom(...at(11, 5, -6, 7), 8, 5)
    if (P.moss > 0.2) for (const [c, r, dx, dy, k] of [[1, 2, 5, 4, 9], [3, 7, 2, 5, 10], [7, 2, 8, 6, 8], [9, 7, -8, 4, 9], [6, 8, 0, 0, 9], [4, 2, 4, 6, 7], [10, 3, 14, 6, 8], [1, 7, 4, 2, 9], [8, 4, -12, 8, 7]]) if (hash(c, r) < P.moss + 0.25) fern(...at(c, r, dx, dy), k, c)
    for (const [c, r] of [[7, 1], [6, 3], [6, 5], [7, 6], [8, 7]]) { const [x, y] = at(c, r); add(x, y, 7, 50, TOXIC(m), mix(0.6, 0.2, m), 0.1) }

    // ---- units: foot point x, y; b = the idle movement
    const rivets = (x, y, list) => list.forEach(([u, v]) => blob(x + u, y + v, 0.8, 0.8, 'steel', { grow: 0 }))
    const G = 0.55 // the units have less moss than the ground
    const units = {
      strider(x, y, b) {
        shadow(x, y, 14, 5.5)
        for (const s of [-1, 1]) { rod(x + s * 5, y - 13 + b, x + s * 8.5, y - 7 + b / 2, 1.9, 'iron', { grow: G }); rod(x + s * 8.5, y - 7 + b / 2, x + s * 6.5, y - 1.5, 1.6, 'steel', { grow: 0 }); blob(x + s * 6.5, y - 0.6, 3.6, 1.8, 'dark', { grow: 0 }) }
        rod(x - 6, y - 24 + b, x - 7.5, y - 32 + b, 1.7, 'copper', { grow: G }); blob(x - 7.6, y - 32.5 + b, 2.6, 1.2, 'dark', { grow: 0 })
        blob(x - 9, y - 18 + b, 3.4, 5.4, 'copper', { grow: G }); blob(x, y - 13 + b, 7.5, 4.4, 'iron', { grow: 0 })
        blob(x, y - 19 + b, 9.4, 8, 'brass', { pow: 2.6, grow: G }); rod(x - 8.6, y - 15.4 + b, x + 8.6, y - 15.4 + b, 1, 'copper', { grow: 0 })
        rivets(x, y - 15.4 + b, [[-6, 0], [-2, 0], [2, 0], [6, 0]])
        blob(x + 3, y - 21 + b, 4.6, 4, 'glass', { grow: 0, em: [...CORE(m), 0.45] })
        rod(x + 6, y - 14 + b, x + 21, y - 15.5 + b, 2, 'steel', { grow: 0 }); rod(x + 18, y - 15.2 + b, x + 21.5, y - 15.5 + b, 2.3, 'iron', { grow: 0 }); blob(x + 7, y - 13.6 + b, 3.4, 3, 'copper', { grow: 0 })
      },
      bulwark(x, y, b) {
        shadow(x, y, 18, 6.5)
        for (const s of [-1, 1]) { rod(x + s * 6, y - 11 + b, x + s * 6.8, y - 3, 3.3, 'iron', { grow: G }); blob(x + s * 7, y - 1, 5, 2.5, 'dark', { pow: 3, grow: 0 }); rod(x + s * 5, y - 27 + b, x + s * 5.6, y - 34 + b, 1.8, 'copper', { grow: G }); blob(x + s * 5.6, y - 34.5 + b, 2.6, 1.2, 'dark', { grow: 0 }) }
        blob(x, y - 18 + b, 11, 9.5, 'brass', { pow: 4, grow: G })
        blob(x, y - 15 + b, 5.6, 4, 'dark', { pow: 4, grow: 0 }); for (const u of [-3, 0, 3]) rod(x + u, y - 17 + b, x + u, y - 13 + b, 0.8, 'copper', { grow: 0, em: [...FIRE(m), 1] })
        blob(x, y - 27 + b, 6, 4.4, 'brass', { pow: 3, grow: G }); rod(x - 3.4, y - 26.4 + b, x + 3.4, y - 26.4 + b, 1.1, 'glass', { grow: 0, em: [...CORE(m), 0.7] })
        for (const s of [-1, 1]) { rod(x + s * 14.5, y - 19 + b, x + s * 16, y - 9 + b, 2.6, 'iron', { grow: 0 }); blob(x + s * 14, y - 21 + b, 6, 5.6, 'copper', { grow: 0.8 }); blob(x + s * 16.4, y - 7 + b, 5, 4.6, 'brass', { pow: 3, grow: 0.3 }) }
        rivets(x, y - 18 + b, [[-8.6, -7], [8.6, -7], [-8.6, 6.4], [8.6, 6.4], [-14, -4], [14, -4]])
      },
      tinker(x, y, b) {
        shadow(x, y, 15, 5.5)
        for (const [s, k] of [[-1, 12], [1, 12], [-1, 6], [1, 6]]) { rod(x + s * 5, y - 11 + b, x + s * k, y - 11 + b / 2, 1.5, 'iron', { grow: 0 }); rod(x + s * k, y - 11 + b / 2, x + s * (k + 1.6), y - 1, 1.3, 'steel', { grow: 0 }) }
        for (let i = 0; i < 10; i++) { const a = (i / 10) * Math.PI * 2 + b * 0.2; blob(x + Math.cos(a) * 11, y - 18 + b + Math.sin(a) * 11, 2.2, 2.2, 'copper', { pow: 3, grow: 0 }) }
        blob(x, y - 18 + b, 10.6, 10.6, 'brass', { grow: G }); blob(x, y - 18 + b, 6.6, 6.6, 'iron', { grow: 0 }); blob(x, y - 18 + b, 5, 5, 'glass', { grow: 0, em: [...CORE(m), 0.6] }); blob(x - 1.6, y - 20 + b, 1.3, 1.1, 'bone', { grow: 0, em: [1, 1, 1, 0.6] })
        rod(x + 6, y - 27 + b, x + 8, y - 34 + b, 0.7, 'steel', { grow: 0 }); blob(x + 8, y - 35 + b, 1.6, 1.6, 'glass', { grow: 0, em: [...NEON(m), 1] })
      },
      blightling(x, y, b) {
        shadow(x, y, 11, 4)
        for (const s of [-1, 1]) for (const k of [5, 9]) { rod(x + s * 3, y - 6 + b, x + s * k, y - 8 + b, 1.1, 'flesh', { grow: 0 }); rod(x + s * k, y - 8 + b, x + s * (k + 1.5), y - 0.5, 0.8, 'bone', { grow: 0 }) }
        blob(x, y - 8 + b, 7.4, 5.8, 'flesh', { grow: 0.6 }); blob(x + 1, y - 12 + b, 5.6, 3, 'brass', { grow: 0.7 }); blob(x + 3, y - 15 + b, 3, 2, 'cap', { grow: 0, top: 0.2 }); blob(x - 2, y - 14.6 + b, 2, 1.6, 'cap', { grow: 0, top: 0.2 })
        for (const u of [-4.4, -1.6]) blob(x + u, y - 7.4 + b, 1.2, 1.2, 'glass', { grow: 0, em: [...EYE(m), 1] })
      },
      apex(x, y, b) {
        shadow(x, y - 1, 42, 13, 0.7)
        rod(x + 26, y - 20 + b, x + 41, y - 11 + b, 4.4, 'flesh', { grow: 0.6 }); rod(x + 41, y - 11 + b, x + 47, y - 17 + b, 2.4, 'brass', { grow: 0 })
        for (const [u, k] of [[-13, 0.75], [23, 0.75], [-20, 1], [14, 1]]) { rod(x + u, y - 19 + b, x + u - 3, y - 6, 6, 'flesh', { grow: 0.5, shade: k }); blob(x + u - 4, y - 3, 7.4, 4, 'dark', { grow: 0.3, shade: k }); for (const t of [-5, -1, 3]) rod(x + u - 4 + t, y - 2, x + u - 5.4 + t, y + 1, 0.9, 'bone', { grow: 0 }) }
        blob(x, y - 25 + b, 29, 15.5, 'flesh', { grow: 0.5 })
        for (const [u, v, rx, ry] of [[21, -32, 11, 10], [-15, -33, 11, 10.5], [11, -38, 12.5, 11.5], [-2, -40, 13, 12]]) { blob(x + u, y + v + b, rx, ry, 'brass', { pow: 2.5, grow: 0.95, seed: u }); rivets(x + u, y + v + b, [[-rx * 0.6, ry * 0.5], [0, ry * 0.7], [rx * 0.6, ry * 0.5]]) }
        const s = SPORE(m)
        for (const [u, v, r] of [[8, -51, 6.6], [18, -44, 4.6], [-9, -51, 4.4], [1, -55, 3.4]]) { rod(x + u, y + v + 6 + b, x + u, y + v + b, 1.2, 'bone', { grow: 0 }); blob(x + u, y + v + 0.6 + b, r * 0.85, r * 0.3, 'bone', { grow: 0, em: [...s, 0.6] }); blob(x + u, y + v + b, r, r * 0.7, 'cap', { grow: 0, top: 0.1 }) }
        blob(x - 30, y - 21 + b * 1.5, 12, 10.5, 'flesh', { pow: 2.4, grow: 0.4 }); blob(x - 28, y - 28 + b * 1.5, 10, 6, 'brass', { pow: 2.6, grow: 0.9 })
        blob(x - 34, y - 13.5 + b * 1.5, 8, 4.4, 'dark', { grow: 0 }); for (const u of [-39, -35, -31, -28]) rod(x + u, y - 15.6 + b * 1.5, x + u + 0.4, y - 12.4 + b * 1.5, 0.8, 'bone', { grow: 0 })
        rod(x - 37, y - 12 + b * 1.5, x - 45, y - 21 + b * 1.5, 1.8, 'bone', { grow: 0 }); rod(x - 24, y - 12 + b * 1.5, x - 27, y - 19 + b * 1.5, 1.5, 'bone', { grow: 0 })
        for (const [u, v, r] of [[-37, -22, 2], [-32, -23, 2.3], [-27, -21.6, 1.5]]) blob(x + u, y + v + b * 1.5, r, r, 'glass', { grow: 0, em: [...EYE(m), 1.1] })
        for (let i = 0; i < 7; i++) blob(x - 16 + i * 6, y - 17 + b + Math.sin(i * 2) * 2, 1.7, 1.2, 'glass', { grow: 0, em: [...s, 0.7] })
      },
    }
    const cast = [['blightling', at(7, 4, 6, 4), 1.7, 0], ['strider', at(3, 4, 0, 5), 1.2, 1], ['bulwark', at(4, 5, 0, 5), 0.9, 2], ['tinker', at(2, 5, 0, 5), 1.4, 3], ['apex', at(9, 5, 0, 12), 0.7, 4], ['blightling', at(6, 7, 0, 0), 1.9, 5]]
    const bodyLights = [[cast[1][1], 3, -20, 30, CORE(m), 0.35], [cast[2][1], 0, -12, 38, FIRE(m), 0.7], [cast[3][1], 0, -17, 34, CORE(m), 0.45], [cast[4][1], -32, -20, 40, EYE(m), 0.6], [cast[4][1], 6, -44, 50, SPORE(m), 0.55]]
    for (const [[x, y], dx, dy, R, col, i] of bodyLights) add(x + dx, y + dy, 9, R, col, i, 0.15)

    // ---- the level-up window: 1 = machine, 2 = thin curved lines
    function windowFrame() {
      grp = 251
      const [x0, y0, x1, y1] = [62, 22, 322, 196], flat = (a, b, c, d, mat, shade, em) => { for (let py = a[1] * S; py < b[1] * S; py++) for (let px = a[0] * S; px < b[0] * S; px++) plot(px, py, mat, c, d, 1, { grow: 0, shade, em }) }
      for (let py = 0; py < h; py++) for (let px = 0; px < w; px++) B.sh[py * w + px] *= 0.55
      flat([x0, y0], [x1, y1], 0, 0, 'panel', 1)
      const cards = [0, 1, 2].map(i => [x0 + 14 + i * 79, y0 + 34, x0 + 14 + i * 79 + 74, y0 + 138])
      const line = (list, r, mat, o) => list.slice(1).forEach((p, i) => rod(...list[i], ...p, r, mat, o))
      if (P.ui === 1) {
        for (const a of cards) { flat(a.slice(0, 2), a.slice(2), 0, 0, 'plate', 0.62); line([[a[0], a[1]], [a[2], a[1]], [a[2], a[3]], [a[0], a[3]], [a[0], a[1]]], 1.6, 'copper', { grow: 0.4 }); for (const [u, v] of [[a[0], a[1]], [a[2], a[1]], [a[0], a[3]], [a[2], a[3]]]) blob(u, v, 2.6, 2.6, 'brass', { grow: 0 }) }
        for (const [a, b, c, d] of [[x0, y0, x1, y0], [x0, y1, x1, y1], [x0, y0, x0, y1], [x1, y0, x1, y1]]) { rod(a, b, c, d, 5, 'brass', { grow: 0.85 }); const len = Math.hypot(c - a, d - b); for (let t = 16; t < len - 8; t += 20) blob(a + ((c - a) * t) / len, b + ((d - b) * t) / len, 1.7, 1.7, 'steel', { grow: 0 }) }
        for (const [u, v] of [[x0, y0], [x1, y0], [x0, y1], [x1, y1]]) { for (let i = 0; i < 8; i++) { const a = (i / 8) * 6.283; blob(u + Math.cos(a) * 9, v + Math.sin(a) * 9, 2.4, 2.4, 'copper', { pow: 3, grow: 0 }) } blob(u, v, 9, 9, 'brass', { grow: 0.8 }); blob(u, v, 4, 4, 'iron', { grow: 0 }) }
        rod(x0 - 9, y0 + 26, x0 - 9, y1 - 26, 3, 'copper', { grow: 0.9 }); rod(x1 + 9, y0 + 26, x1 + 9, y1 - 26, 3, 'copper', { grow: 0.9 })
      } else {
        const arc = (cx, cy, r, a0, a1) => Array.from({ length: 9 }, (_, i) => { const a = mix(a0, a1, i / 8) * Math.PI; return [cx + Math.cos(a) * r, cy + Math.sin(a) * r] })
        const curved = (a, r) => { const [p, q, u, v] = a; return [...arc(p, q, r, 0.5, 0), ...arc(u, q, r, 1, 0.5), ...arc(u, v, r, 1.5, 1), ...arc(p, v, r, 0, -0.5), [p, q + r]] }
        line(curved([x0, y0, x1, y1], 13), 1.7, 'brass', { grow: 0.8 }); line(curved([x0 + 5, y0 + 5, x1 - 5, y1 - 5], 13), 0.7, 'steel', { grow: 0, em: [...CORE(m), 0.35] })
        for (const a of cards) { flat([a[0] + 2, a[1] + 2], [a[2] - 2, a[3] - 2], 0, 0, 'dark', 1.05); line(curved(a, 8), 0.9, 'brass', { grow: 0.4 }) }
        const c = (x0 + x1) / 2
        for (const s of [-1, 1]) { line(arc(c + s * 26, y0 - 9, 9, s > 0 ? 1 : 0, 0.5), 1.4, 'brass', { grow: 0.4 }); line(arc(c + s * 12, y0 - 4, 8, s > 0 ? 1.1 : -0.1, s > 0 ? 1.9 : -0.9), 1, 'brass', { grow: 0 }); for (const y of [y0 + 60, y1 - 60]) line(arc((s > 0 ? x1 : x0) + s * 1, y, 12, s > 0 ? -0.5 : 0.5, s > 0 ? 0.5 : 1.5), 0.9, 'brass', { grow: 0.6 }) }
        blob(c, y0 - 2, 6, 7.5, 'glass', { grow: 0, em: [...CORE(m), 0.7] }); add(c, y0, 10, 70, CORE(m), 0.8)
      }
      // The pictures of the three bonuses: armour, claw, eye.
      const mid = cards.map(a => (a[0] + a[2]) / 2), cy = y0 + 60, s = SPORE(m)
      for (const [u, v, r] of [[0, 9, 13], [0, 0, 12], [0, -8, 10]]) blob(mid[0] + u, cy + v, r, r * 0.62, 'brass', { pow: 2.6, grow: 0.7 })
      for (const u of [-8, 0, 8]) { rod(mid[1] + u, cy + 12, mid[1] + u * 1.1 + 2, cy, 2.6, 'brass', { grow: 0.4 }); rod(mid[1] + u * 1.1 + 2, cy, mid[1] + u - 3, cy - 13, 1.5, 'bone', { grow: 0 }) }
      blob(mid[2], cy, 15, 11, 'flesh', { grow: 0.3 }); blob(mid[2], cy, 9, 9, 'brass', { grow: 0 }); blob(mid[2], cy, 6.4, 6.4, 'glass', { grow: 0, em: [...CORE(m), 0.6] }); blob(mid[2], cy, 2.4, 4.4, 'dark', { grow: 0 })
      if (P.moss > 0.3) { for (const [u, v, t, r] of [[x0 + 8, y1 + 4, 9, 6], [x0 + 19, y1 + 5, 5, 3.6], [x1 - 9, y0 - 2, 8, 5.4], [x1 - 20, y0 - 2, 4, 3.2]]) { shroom(u, v, t, r); lights.pop() } fern(x1 - 10, y1 + 2, 9, 3); fern(x0 + 14, y0 - 1, 8, 5) }
      add(mid[0], cy + 40, 60, 150, [1, 0.95, 0.85], 0.5); add(mid[2], cy + 40, 60, 150, [1, 0.95, 0.85], 0.5)
    }

    // ---- one picture
    const F = Object.fromEntries(Object.entries(L).map(([k, a]) => [k, a.slice()]))
    const px8 = new Uint8ClampedArray(n * 4), acc = new Float32Array(n * 3)
    const amb = two('6470a8', 'a8b090')(m), sun = two('7a6cc8', 'ffe2a4')(m), haze = two('1f5a58', 'b9c08a')(m)
    const ambient = mix(1.5, 0.4, P.light) * mix(1, 0.92, m), sunK = mix(0.75, 0.55, P.light) * mix(0.5, 1.25, m), ptK = mix(0.3, 1.9, P.light)
    const sd = [-0.5, -0.62, 0.6], fixed = lights.length

    function frame(t) {
      for (const k in L) F[k].set(L[k])
      B = F; lights.length = fixed
      const mo = P.motion
      for (const [name, [x, y], speed, i] of cast) { grp = 240 + i; units[name](x, y, mo ? Math.round(Math.sin(t * speed * (1 + mo) + i * 2) * (0.6 + mo) * S * 0.8) / S : 0) }
      if (P.ui) windowFrame()
      const shine = t * (0.3 + mo)
      for (let y = 0, i = 0; y < h; y++) for (let x = 0; x < w; x++, i++) {
        const k = i * 3, nx = F.v[k], ny = F.v[k + 1], nz = F.v[k + 2], sh = F.sh[i]
        const d = Math.max(0, nx * sd[0] + ny * sd[1] + nz * sd[2]), s = sunK * d * sh, a = ambient * (0.72 - ny * 0.28) * (0.45 + 0.55 * sh)
        const g = F.sp[i] ? d ** 12 * F.sp[i] * sunK * 0.8 : 0
        acc[k] = amb[0] * a + sun[0] * (s + g); acc[k + 1] = amb[1] * a + sun[1] * (s + g); acc[k + 2] = amb[2] * a + sun[2] * (s + g)
      }
      for (const l of lights) {
        const R = l.R * S, I = l.i * ptK * (1 + l.flick * (0.3 + mo) * (Math.sin(t * 7 + l.x) + Math.sin(t * 11.3 + l.y)) * 0.6), z = l.z * S, lx = l.x * S, ly = l.y * S
        for (let y = Math.max(0, Math.floor(ly - R)); y < Math.min(h, ly + R); y++) for (let x = Math.max(0, Math.floor(lx - R)); x < Math.min(w, lx + R); x++) {
          const dx = lx - x, dy = (ly - y) * 1.25, q = dx * dx + dy * dy
          if (q > R * R) continue
          const i = y * w + x, k = i * 3, len = Math.sqrt(q + z * z), dot = (F.v[k] * dx + F.v[k + 1] * dy + F.v[k + 2] * z) / len, f = (1 - Math.sqrt(q) / R) ** 2
          const v = I * f * (Math.max(0, dot) * 0.95 + 0.18 + Math.max(0, dot) ** 14 * F.sp[i] * 0.9) * (0.5 + 0.5 * F.sh[i])
          acc[k] += l.col[0] * v; acc[k + 1] += l.col[1] * v; acc[k + 2] += l.col[2] * v
        }
      }
      if (!P.ui) for (const i of waterPix) if (F.id[i] === 0) { const x = (i % w) / S, y = Math.floor(i / w) / S, v = 0.75 + 0.6 * noise(x * 0.16 + shine * 0.7, y * 0.3 - shine); F.e[i * 3] *= v; F.e[i * 3 + 1] *= v; F.e[i * 3 + 2] *= v }
      const bands = P.res === 2 ? 11 : 7, fogK = P.fog
      for (let y = 0, i = 0; y < h; y++) for (let x = 0; x < w; x++, i++) {
        const k = i * 3, X = x / S, Y = y / S, lum = acc[k] * 0.3 + acc[k + 1] * 0.55 + acc[k + 2] * 0.15 + 1e-4
        const q = (Math.floor(lum * bands + BAYER[(y & 3) * 4 + (x & 3)] * 0.7 + 0.15) + 0.35) / bands / lum
        let r = F.c[k] * acc[k] * q * 1.5 + F.e[k], g = F.c[k + 1] * acc[k + 1] * q * 1.5 + F.e[k + 1], b = F.c[k + 2] * acc[k + 2] * q * 1.5 + F.e[k + 2]
        const id = F.id[i], ui = id === 251
        if (P.outline && id && (F.id[i - 1] !== id || F.id[i + 1] !== id || F.id[i - w] !== id || F.id[i + w] !== id)) { r *= 0.16; g *= 0.13; b *= 0.2 }
        if (!P.ui) {
          const f = fogK * clamp((fbm(X * 0.013 + shine * 0.05, Y * 0.03) - 0.32) * 1.5 + (1 - id / 260) * 0.1) * mix(0.62, 0.5, m) * (F.sh[i] * 0.4 + 0.6)
          r = mix(r, haze[0], f * 0.8); g = mix(g, haze[1], f * 0.8); b = mix(b, haze[2], f * 0.8)
          const ray = clamp(Math.sin((X + Y * 0.75) * 0.045 + 0.6) * 1.6 - 0.75 + noise((X + Y * 0.75) * 0.11, 3) * 0.5) * clamp(1.15 - Y / 190) * m * (0.1 + 0.28 * fogK)
          r += sun[0] * ray; g += sun[1] * ray * 0.95; b += sun[2] * ray * 0.7
        }
        const vx = X / W - 0.5, vy = Y / H - 0.5, vig = ui ? 1 : 1 - (vx * vx + vy * vy) * mix(0.5, 1.25, P.light)
        const j = i * 4, tone = c => 255 * (c < 0.7 ? c : 0.7 + (1 - Math.exp(-(c - 0.7) * 2)) * 0.32)
        px8[j] = tone(r * vig); px8[j + 1] = tone(g * vig); px8[j + 2] = tone(b * vig); px8[j + 3] = 255
      }
      const dot = (X, Y, R, col, a) => { for (let y = Math.max(0, Math.floor((Y - R) * S)); y < Math.min(h, (Y + R) * S); y++) for (let x = Math.max(0, Math.floor((X - R) * S)); x < Math.min(w, (X + R) * S); x++) { const q = (((x + 0.5) / S - X) ** 2 + ((y + 0.5) / S - Y) ** 2) / (R * R); if (q < 1) { const j = (y * w + x) * 4, v = 255 * a * (1 - q); px8[j] += col[0] * v; px8[j + 1] += col[1] * v; px8[j + 2] += col[2] * v } } }
      if (P.ui) return px8
      const spore = SPORE(m), steam = two('8f94b8', 'e6e2cc')(m)
      for (let i = 0; i < 26 + 70 * fogK; i++) { const u = hash(i, 5), v = hash(i, 6), sp = 0.3 + hash(i, 7), y = (((v * H - t * sp * (1.5 + 7 * mo)) % H) + H) % H; dot(u * W + Math.sin(t * sp + i) * 5, y, 0.8 + hash(i, 8) * 0.9, spore, 0.35 + 0.5 * hash(i, 9)) }
      for (const [i, dx] of [[1, -7.6], [2, -5.6], [2, 5.6]]) { const [x, y] = cast[i][1]; for (let p = 0; p < 5; p++) { const a = (t * (0.25 + 0.35 * mo) + p / 5 + dx) % 1, q = a < 0 ? a + 1 : a; dot(x + dx + q * 6 + Math.sin(q * 6 + p) * 1.5, y - 34 - q * 20, 1.8 + q * 5, steam, 0.32 * (1 - q)) } }
      return px8
    }
    return { w, h, frame }
  }
  return { W, H, make }
})()
if (typeof module !== 'undefined') module.exports = Scene
