"""Collection and Matches. Run from /home/user/istemci: python3 screens/collection.py"""
import sys; sys.path.insert(0,'/home/user/istemci'); from kit import *
MUTE='#C9C4E0'; H1='margin: 0; font-size: 76px; font-weight: 900; font-style: italic; line-height: .95'
CTB=CT.replace('text-decoration: none; ','')
def If(k,body,hint='false'): return f'<sc-if value="{{{{{k}}}}}" hint-placeholder-val="{{{{ {hint} }}}}">{body}</sc-if>'

# ---------------------------------------------------------------- Collection
# The board preview and the effect drawings are the store's own (arena.py), only read here.
src=open('arena.py').read(); exec(src[src.index('Q=66\n'):src.index("thumb=f'''")].replace('Q=66','Q=63',1))
LOCK='<g transform="translate(28 34)"><path d="M6 14V9a8 8 0 0 1 16 0v5" fill="none" stroke="#F4F2FF" stroke-width="4"/><path d="M0 14h28v22H0z" fill="#F4F2FF"/><path d="M12 21h4v8h-4z" fill="#0D0B1A"/></g>'
def thumb(kind,locked):
    o='opacity=".5"' if locked else ''
    c1,c2='{{i.c1}}','{{i.c2}}'
    if kind=='effect':
        art=''.join(If('i.'+k,f'<g transform="translate(-20 5.5) scale(.62)" fill="{c1}">{d}</g>',h) for k,d,h in
            [('k0','<circle cx="100" cy="75" r="22"/>'+burst,'true'),('k1',icT,'false'),('k2',ikT,'false')])
    elif kind=='piece':
        # one king in two flat halves, one per colour
        cut=f'<path d="M42 3V82H10V73H20C18 60 9 52 9 42 9 32 18 27 29 27h8v-9h-7v-8h7V3z"/>'
        art=f'<path d="M42 0H84V104H42z" fill="{c1}"/><g transform="translate(0 9)"><g fill="{c1}">{cut}</g><g fill="{c2}" transform="matrix(-1 0 0 1 84 0)">{cut}</g></g>'
    else:
        art=f'<path fill="{c1}" d="'+''.join(f'M{x*28} {y*26}h28v26h-28z' for x in range(3) for y in range(4) if (x+y)%2==0)+'"/>'
    return f'<svg width="84" height="104" viewBox="0 0 84 104" aria-hidden="true" style="display: block; flex: none"><rect width="84" height="104" fill="{c2 if not locked else "#0D0B1A"}"/><g {o}>'+(f'<rect width="84" height="104" fill="{c2}"/>' if locked else '')+f'{art}</g>{LOCK if locked else ""}</svg>'
CELL='width: 196px; height: 104px; padding: 0; border: 0; background: #17142B; text-align: left; display: flex; text-decoration: none'
NAME='font-size: 21px; font-weight: 800; line-height: 1.1; white-space: nowrap'
TXT='flex: 1; display: flex; flex-direction: column; justify-content: center; gap: 6px; padding-left: 13px'
def row(kind,title):
    own=f'<button onClick="{{{{i.go}}}}" aria-pressed="{{{{i.on}}}}" style="{CELL}; color: {W}; outline: {{{{i.ring}}}}">{thumb(kind,0)}<span style="{TXT}"><span style="{NAME}">{{{{i.name}}}}</span><span style="font-size: 18px; font-weight: 700; color: {{{{i.tone}}}}">{{{{i.tag}}}}</span></span></button>'
    lock=f'<a class="lk" href="Store.dc.html" aria-label="{{{{i.label}}}}" style="{CELL}; color: {W}">{thumb(kind,1)}<span style="{TXT}"><span style="{NAME}">{{{{i.name}}}}</span><span style="display: flex; align-items: center; gap: 6px; font-size: 18px; font-weight: 700; color: {GOLD}">{crown(18)}{{{{i.price}}}}</span></span></a>'
    return f'''<section style="display: flex; flex-direction: column; gap: 10px"><h2 style="margin: 0; font-size: 22px; font-weight: 700; line-height: 1.2; letter-spacing: .04em; color: {MUTE}">{title}</h2>
<div style="display: flex; gap: 20px"><sc-for list="{{{{{kind}s}}}}" as="i" hint-placeholder-count="3">{If('i.own',own,'true')}{If('i.locked',lock)}</sc-for></div></section>'''
pv=sboard().replace('Preview of the selected item on the board','Preview of your loadout on the board').replace('width="528" height="528" viewBox="0 0 528 528"','width="504" height="504" viewBox="0 0 504 504"')
pv=pv.replace('scale(.68)','scale(.65)')
pg('Collection.dc.html','Collection',bar('c')+f'''<div style="position: absolute; left: 40px; top: 132px; width: 628px; height: 552px; display: flex; flex-direction: column; justify-content: space-between">
<h1 style="{H1}">COLLECTION</h1>
{row('effect','MOVE EFFECT')}{row('piece','PIECE SET')}{row('board','BOARD')}</div>
<div style="position: absolute; left: 736px; top: 132px; width: 504px; height: 552px; display: flex; flex-direction: column; justify-content: space-between"><p role="status" style="margin: 0; height: 36px; display: flex; align-items: center; justify-content: space-between; font-size: 21px; font-weight: 800"><span style="font-weight: 700; font-size: 22px; letter-spacing: .04em; color: {MUTE}">YOUR LOADOUT</span><span>{{{{loadout}}}}</span></p>{pv}</div>''',
"""class Component extends DCLogic {
state = { effect: 0, piece: 0, board: 0 };
renderVals() {
  const S = this.state;
  const D = {
    effect: [['Spark', 0, '#FFC94A', '#5E1030', 1], ['Ice Shatter', 400, '#BFEFFF', '#123A6B', 0], ['Ink Splash', 900, '#A45CFF', '#22103D', 0]],
    piece: [['Classic', 0, '#F4F2FF', '#14060F', 1], ['Copper', 500, '#F5A67A', '#4A1F14', 0], ['Jade', 800, '#B9EBB0', '#0F3B2A', 0]],
    board: [['Midnight', 0, '#7C8CC4', '#2B3768', 1], ['Walnut', 300, '#D0A878', '#7A4B2C', 1], ['Crimson', 700, '#D98A9A', '#6B1A34', 0]]
  };
  const row = (t) => D[t].map((x, i) => ({
    name: x[0], price: x[1], c1: x[2], c2: x[3], own: !!x[4], locked: !x[4], k0: i === 0, k1: i === 1, k2: i === 2,
    on: S[t] === i, ring: S[t] === i ? '3px solid #6FD8FF' : 'none',
    tag: S[t] === i ? 'Equipped' : 'Equip', tone: S[t] === i ? '#6FD8FF' : '#C9C4E0',
    label: x[0] + ', locked, ' + x[1] + ' crowns. See it in the store',
    go: () => this.setState({ [t]: i })
  }));
  const e = D.effect[S.effect], p = D.piece[S.piece], b = D.board[S.board];
  return {
    effects: row('effect'), pieces: row('piece'), boards: row('board'),
    loadout: e[0] + ', ' + p[0] + ', ' + b[0],
    fx: e[2], isRay: S.effect === 0, isIce: S.effect === 1, isInk: S.effect === 2,
    wp: p[2], bp: p[3], ls: b[2], ds: b[3]
  };
}
}""")

# ---------------------------------------------------------------- Matches
# every game: SAN:UCI, checked with python-chess (legal, and the end fits the result)
B='e4:e2e4 e5:e7e5 Nf3:g1f3 '
GAMES=[
 dict(who='COMPUTER',kind='computer',res='WIN',how='Checkmate, Knight level',time='10 min',day='Today',black=0,m=B+'d6:d7d6 Bc4:f1c4 Bg4:c8g4 Nc3:b1c3 g6:g7g6 Nxe5:f3e5 Bxd1:g4d1 Bxf7+:c4f7 Ke7:e8e7 Nd5#:c3d5'),
 dict(who='[OPPONENT]',kind='online',res='LOSS',how='Checkmate',time='5 min',day='Today',black=0,m=B+'Nc6:b8c6 Bc4:f1c4 Nd4:c6d4 Nxe5:f3e5 Qg5:d8g5 Nxf7:e5f7 Qxg2:g5g2 Rf1:h1f1 Qxe4+:g2e4 Be2:c4e2 Nf3#:d4f3'),
 dict(who='[FRIEND]',kind='friend',res='DRAW',how='Threefold repetition',time='10 min',day='Yesterday',black=1,m=B+'Nc6:b8c6 Bb5:f1b5 Nf6:g8f6 O-O:e1g1 Nxe4:f6e4 d4:d2d4 Nd6:e4d6 dxe5:d4e5 Nxb5:d6b5 a4:a2a4 Nbd4:b5d4 Nxd4:f3d4 Nxd4:c6d4 Qxd4:d1d4 d5:d7d5 exd6:e5d6 Qxd6:d8d6 Qe4+:d4e4 Qe6:d6e6 Qd4:e4d4 Qd6:e6d6 Qe4+:d4e4 Qe6:d6e6 Qd4:e4d4 Qd6:e6d6'),
 dict(who='[OPPONENT]',kind='online',res='WIN',how='[OPPONENT] resigned',time='5 min',day='Yesterday',black=1,m='d4:d2d4 Nf6:g8f6 Nd2:b1d2 e5:e7e5 dxe5:d4e5 Ng4:f6g4 h3:h2h3 Ne3:g4e3'),
 dict(who='[FRIEND]',kind='friend',res='LOSS',how='Out of time',time='5 min',day='2 days ago',black=0,m=B+'Nc6:b8c6 Bc4:f1c4 Bc5:f8c5 c3:c2c3 Nf6:g8f6 d4:d2d4 exd4:e5d4 cxd4:c3d4 Bb4+:c5b4 Nc3:b1c3 Nxe4:f6e4 O-O:e1g1 Bxc3:b4c3 d5:d4d5 Bf6:c3f6 Re1:f1e1 Ne7:c6e7 Rxe4:e1e4 d6:d7d6 Bg5:c1g5 Bxg5:f6g5 Nxg5:f3g5 h6:h7h6'),
 dict(who='COMPUTER',kind='computer',res='WIN',how='Checkmate, Rook level',time='10 min',day='3 days ago',black=0,m='e4:e2e4 c6:c7c6 d4:d2d4 d5:d7d5 Nc3:b1c3 dxe4:d5e4 Nxe4:c3e4 Nd7:b8d7 Qe2:d1e2 Ngf6:g8f6 Nd6#:e4d6')]
q=55
cells=''.join(f'<rect x="{x*q}" y="{y*q}" width="{q}" height="{q}" fill="{"#2B3768" if (x+y)%2 else "#7C8CC4"}"/>' for y in range(8) for x in range(8))
men=''.join(If('p.'+c,sh(c,'{{p.s}}'),'true' if c=='p' else 'false') for c in 'kqrbnp')
mb=f'''<svg width="440" height="440" viewBox="0 0 440 440" role="img" aria-label="{{{{boardLabel}}}}" style="display: block; flex: none">{cells}
<sc-for list="{{{{marks}}}}" as="h" hint-placeholder-count="2"><rect x="{{{{h.x}}}}" y="{{{{h.y}}}}" width="{q}" height="{q}" fill="{{{{h.c}}}}"/></sc-for>
<sc-for list="{{{{men}}}}" as="p" hint-placeholder-count="0"><g transform="{{{{p.t}}}}" fill="{{{{p.f}}}}" stroke="{{{{p.s}}}}" stroke-width="2.6" stroke-linejoin="round">{men}</g></sc-for></svg>'''
def step(name,fn,off,d): return f'<button onClick="{{{{{fn}}}}}" aria-label="{name}" disabled="{{{{{off}}}}}" style="width: 48px; height: 60px; padding: 0; border: 0; background: #1D1935; color: {{{{{off}Col}}}}; display: flex; align-items: center; justify-content: center"><svg width="22" height="22" viewBox="0 0 22 22" aria-hidden="true"><path d="{d}" fill="currentColor"/></svg></button>'
steps=step('First position','first','atStart','M2 2h4v18H2zM20 2v18L7 11z')+step('Previous move','prev','atStart','M17 2v18L4 11z')+step('Next move','next','atEnd','M5 2v18l13-9z')+step('Last position','last','atEnd','M16 2h4v18h-4zM2 2v18l13-9z')
rowb=f'''<button onClick="{{{{r.pick}}}}" aria-pressed="{{{{r.on}}}}" style="width: 100%; height: 62px; padding: 0 20px 0 0; border: 0; background: {{{{r.bg}}}}; color: {W}; text-align: left; display: flex; align-items: center; gap: 20px; outline: {{{{r.ring}}}}">
<span style="width: 92px; height: 62px; background: {{{{r.rb}}}}; color: {{{{r.rc}}}}; display: flex; align-items: center; justify-content: center; font-size: 27px; font-weight: 900; font-style: italic">{{{{r.res}}}}</span>
<span style="flex: 1; display: flex; flex-direction: column"><span style="font-size: 23px; font-weight: 800; line-height: 1.15">{{{{r.who}}}}</span><span style="font-size: 18px; font-weight: 500; line-height: 1.2; color: {MUTE}">{{{{r.how}}}}</span></span>
<span style="width: 70px; font-size: 20px; font-weight: 600">{{{{r.time}}}}</span><span style="width: 90px; font-size: 20px; font-weight: 600; color: {MUTE}">{{{{r.day}}}}</span></button>'''
def mv(k): return f'<button onClick="{{{{m.{k}.go}}}}" aria-pressed="{{{{m.{k}.on}}}}" style="width: 130px; height: 44px; padding: 0 14px; border: 0; background: {{{{m.{k}.bg}}}}; color: {{{{m.{k}.fg}}}}; font-size: 22px; font-weight: 700; text-align: left">{{{{m.{k}.san}}}}</button>'
lst=f'''<div style="height: 552px; display: flex; flex-direction: column; justify-content: space-between">
<h1 style="{H1}">MATCHES</h1>
<div role="group" aria-label="Filter matches" style="display: flex; gap: 28px; border-bottom: 2px solid #2A2545"><sc-for list="{{{{tabs}}}}" as="t" hint-placeholder-count="4"><button onClick="{{{{t.go}}}}" aria-pressed="{{{{t.on}}}}" style="height: 48px; padding: 0 4px; border: 0; background: transparent; font-size: 23px; font-weight: 700; color: {{{{t.color}}}}; box-shadow: {{{{t.line}}}}">{{{{t.name}}}}</button></sc-for></div>
<div style="height: 402px; display: flex; flex-direction: column; gap: 6px"><sc-for list="{{{{rows}}}}" as="r" hint-placeholder-count="6">{rowb}</sc-for></div></div>'''
rev=f'''<div style="height: 552px; display: flex; flex-direction: column; gap: 22px">
<h1 style="{H1}">REVIEW</h1>
<div style="display: flex; align-items: center; justify-content: space-between; border-bottom: 2px solid #2A2545; height: 56px; box-sizing: border-box"><span style="font-size: 23px; font-weight: 700">{{{{title}}}}</span><span style="font-size: 20px; font-weight: 600; color: {MUTE}">{{{{sub}}}}</span></div>
<div style="height: 392px; display: flex; flex-direction: column; flex-wrap: wrap; align-content: flex-start; gap: 6px 40px"><sc-for list="{{{{moves}}}}" as="m" hint-placeholder-count="7"><div style="display: flex; align-items: center; gap: 6px; height: 44px"><span style="width: 36px; font-size: 20px; font-weight: 600; color: {MUTE}">{{{{m.n}}}}</span>{mv('w')}{If('m.two',mv('b'),'true')}</div></sc-for></div></div>'''
js='''class Component extends DCLogic {
state = { tab: 'all', sel: 0, ply: 13, review: false };
renderVals() {
  const S = this.state;
  const G = __G__;
  const sq = (s) => [s.charCodeAt(0) - 97, 8 - Number(s[1])];
  const g = G[S.sel], list = g.m.split(' ').map((x) => x.split(':')), end = list.length;
  const show = (n) => this.setState({ ply: Math.max(0, Math.min(end, n)) });
  const B = [];
  'rnbqkbnr/pppppppp/////PPPPPPPP/RNBQKBNR'.split('/').forEach((row, y) => row.split('').forEach((c, x) => { B[y * 8 + x] = c; }));
  for (let i = 0; i < S.ply; i++) {
    const u = list[i][1], a = sq(u.slice(0, 2)), b = sq(u.slice(2, 4)), from = a[1] * 8 + a[0], to = b[1] * 8 + b[0], c = B[from];
    if (c.toLowerCase() === 'p' && a[0] !== b[0] && !B[to]) B[a[1] * 8 + b[0]] = undefined;
    B[to] = c; B[from] = undefined;
    if (c.toLowerCase() === 'k' && Math.abs(a[0] - b[0]) === 2) {
      const right = b[0] > a[0]; B[to + (right ? -1 : 1)] = B[a[1] * 8 + (right ? 7 : 0)]; B[a[1] * 8 + (right ? 7 : 0)] = undefined;
    }
  }
  const px = (v) => (g.black ? 7 - v : v) * 55, marks = [], men = [];
  const cur = S.ply ? list[S.ply - 1] : null, whiteMoved = S.ply % 2 === 1;
  if (cur) [cur[1].slice(0, 2), cur[1].slice(2, 4)].forEach((s, i) => { const p = sq(s); marks.push({ x: px(p[0]), y: px(p[1]), c: i ? '#1E86B8' : '#4C7FB0' }); });
  for (let i = 0; i < 64; i++) {
    const c = B[i]; if (!c) continue;
    const x = px(i % 8), y = px(Math.floor(i / 8)), w = c === c.toUpperCase(), t = c.toLowerCase();
    if (t === 'k' && cur && /[+#]/.test(cur[0]) && w !== whiteMoved) marks.push({ x: x, y: y, c: '#FF3B57' });
    men.push({ t: 'translate(' + (x - 0.8) + ' ' + (y - 0.8) + ') scale(.5665)', f: w ? '#F4F2FF' : '#14060F', s: w ? '#10132B' : '#D9DDF5',
      k: t === 'k', q: t === 'q', r: t === 'r', b: t === 'b', n: t === 'n', p: t === 'p' });
  }
  const name = (n) => Math.ceil(n / 2) + (n % 2 ? '. ' : '... ') + list[n - 1][0];
  const chip = (n) => ({ san: list[n - 1][0], on: n === S.ply, bg: n === S.ply ? '#6FD8FF' : '#17142B', fg: n === S.ply ? '#0D0B1A' : '#F4F2FF', go: () => show(n) });
  const moves = [];
  for (let n = 1; n <= end; n += 2) moves.push({ n: (n + 1) / 2 + '.', w: chip(n), two: n < end, b: n < end ? chip(n + 1) : chip(n) });
  const inTab = (t) => G.map((x, i) => i).filter((i) => t === 'all' || G[i].kind === t);
  const open = (i) => ({ sel: i, ply: G[i].m.split(' ').length });
  const RB = { WIN: ['#6FD8FF', '#0D0B1A'], LOSS: ['#FF3B57', '#1A0209'], DRAW: ['#C9C4E0', '#0D0B1A'] };
  const where = cur ? name(S.ply) : 'Start position';
  return {
    listing: !S.review, reviewing: S.review, moves: moves, marks: marks, men: men,
    tabs: ['all', 'online', 'friend', 'computer'].map((t) => ({ name: t.toUpperCase(), on: t === S.tab, color: t === S.tab ? '#F4F2FF' : '#B4AECF',
      line: t === S.tab ? 'inset 0 -4px 0 #FF3B57' : 'none',
      go: () => { const l = inTab(t); this.setState(Object.assign({ tab: t }, l.indexOf(S.sel) < 0 ? open(l[0]) : {})); } })),
    rows: inTab(S.tab).map((i) => ({ who: G[i].who, how: G[i].how, res: G[i].res, time: G[i].time, day: G[i].day, on: i === S.sel,
      bg: i === S.sel ? '#16325A' : '#17142B', ring: i === S.sel ? '3px solid #6FD8FF' : 'none', rb: RB[G[i].res][0], rc: RB[G[i].res][1],
      pick: () => this.setState(open(i)) })),
    title: 'YOU VS ' + g.who, sub: g.how + ', ' + g.time, side: g.black ? 'You played black' : 'You played white',
    where: where, boardLabel: 'Board, ' + where + (S.ply === end ? ', final position' : '') + ', seen from the ' + (g.black ? 'black' : 'white') + ' side',
    first: () => show(0), prev: () => show(S.ply - 1), next: () => show(S.ply + 1), last: () => show(end),
    atStart: S.ply === 0, atEnd: S.ply === end, atStartCol: S.ply === 0 ? '#5B5480' : '#F4F2FF', atEndCol: S.ply === end ? '#5B5480' : '#F4F2FF',
    cta: S.review ? 'ALL MATCHES' : 'REVIEW',
    toggle: () => this.setState(S.review ? { review: false, ply: end } : { review: true, ply: 0 })
  };
}
}'''.replace('__G__',json.dumps(GAMES))
pg('Matches.dc.html','Matches',bar('m')+f'''<div style="position: absolute; left: 40px; top: 132px; width: 716px; height: 552px">{If('listing',lst,'true')}{If('reviewing',rev)}</div>
<div style="position: absolute; left: 800px; top: 132px; width: 440px; height: 552px; display: flex; flex-direction: column; justify-content: space-between">
<p role="status" style="margin: 0; height: 36px; display: flex; align-items: center; justify-content: space-between"><span style="font-size: 24px; font-weight: 800">{{{{where}}}}</span><span style="font-size: 20px; font-weight: 600; color: {MUTE}">{{{{side}}}}</span></p>
{mb}
<div style="display: flex; gap: 8px">{steps}<button class="cta" onClick="{{{{toggle}}}}" style="{CTB}; flex: 1; height: 60px; padding: 0; font-size: 34px; white-space: nowrap">{{{{cta}}}}</button></div></div>''',js)
