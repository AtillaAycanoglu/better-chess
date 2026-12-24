import sys; sys.path.insert(0,'/home/user/istemci'); from kit import *
MUT='#C9C4E0'; DK='#14060F'; RB='#5E1030'; BB='#123A6B'
def H(n): return '{{'+n+'}}'
def when(f,x,ph='false'): return f'<sc-if value="{H(f)}" hint-placeholder-val="{{{{ {ph} }}}}">{x}</sc-if>'
def ghost(c,x,y,k,fill,rim,flip=1):
    s=sh(c,'none')
    return f'<g transform="translate({x} {y}) scale({k*flip} {k})"><g fill="{fill}" stroke="{rim}" stroke-width="2.2" stroke-dasharray="4.5 2.6">{s}</g><g fill="{fill}">{s}</g></g>'
def rays(cx,cy,n=22): return ''.join(f'<path d="M{cx} {cy}L{cx+1400*math.cos(t):.0f} {cy+1400*math.sin(t):.0f}L{cx+1400*math.cos(t+.07):.0f} {cy+1400*math.sin(t+.07):.0f}z" fill="{W}" opacity=".07"/>' for t in [i*2*math.pi/n for i in range(n)])
def shards(seed,n,top,h,spread,r0=4,r1=20):
    random.seed(seed); o=''
    for _ in range(n):
        y=random.random()*h; cx=top-y*.3+random.gauss(0,spread); r=random.uniform(r0,r1); t=random.uniform(0,6.28)
        o+='<polygon points="'+' '.join(f'{cx+r*k*math.cos(t+d):.0f},{y+r*k*math.sin(t+d):.0f}' for d,k in((0,1.5),(2.2,.6),(3.9,.8)))+f'" fill="{random.choice([W,W,ICE,RED])}"/>'
    return o
OUT=f'border: 2px solid #5A5480; background: transparent; color: {W}; font-weight: 700'
def prev(t,attr,tag='button'): return f'<{tag} {attr} class="lk" style="height: 44px; padding: 0 8px; border: 0; background: transparent; color: {MUT}; font-size: 17px; font-weight: 500; text-decoration: underline; display: flex; align-items: center; white-space: nowrap">{t}</{tag}>'
def times(w,h,z,gap): return f'''<div role="group" aria-label="Minutes each" style="display: flex; flex-wrap: wrap; gap: {gap}px"><sc-for list="{H('times')}" as="t" hint-placeholder-count="4"><button onClick="{H('t.pick')}" aria-pressed="{H('t.on')}" style="width: {w}px; height: {h}px; padding: 0 {22 if h>100 else 16}px; border: 0; background: {H('t.bg')}; color: {W}; outline: {H('t.ring')}; display: flex; align-items: baseline; gap: 10px; text-align: left"><span style="font-size: {z}px; line-height: {h}px; font-weight: 900; font-style: italic">{H('t.n')}</span><span style="font-size: {24 if h>100 else 20}px; font-weight: 600; color: {MUT}">min</span></button></sc-for></div>'''
TJS="times: [3, 5, 10, 30].map((n) => ({ n: n, on: n === S.time, bg: n === S.time ? '#16325A' : '#17142B', ring: n === S.time ? '3px solid #6FD8FF' : 'none', pick: () => this.setState({ time: n }) }))"
lab=f'margin: 0; font-size: 24px; line-height: 29px; font-weight: 700; color: {MUT}'

# ---------- Online
def scene(label,body): return f'<svg width="1280" height="472" viewBox="0 0 1280 472" role="img" aria-label="{label}" style="position: absolute; left: 0; top: 108px">{body}</svg>'
split=f'<rect width="1280" height="472" fill="{BB}"/><path d="M735 0H1280V472H593z" fill="{RB}"/>{rays(664,236)}'
slash=f'<path d="M752 0H716L560 472H624z" fill="{W}"/>'
me=big('n',610,-6,5.6,W,ICE,BB,-1)
crowd=big('q',560,30,4.5,'#3A0A22','#8C1A40',RB)+big('b',1010,20,4.6,'#3A0A22','#8C1A40',RB)
strip='position: absolute; left: 0; top: 580px; width: 1280px; height: 140px; box-sizing: border-box; padding: 0 40px; display: flex; align-items: center'
tm=f'<div style="display: flex; align-items: baseline; gap: 12px"><span style="font-size: 64px; line-height: 1; font-weight: 900; font-style: italic">{H("time")}</span><span style="font-size: 24px; font-weight: 600; color: {MUT}">minutes each</span></div>'
pick=f'''<div><svg width="600" height="612" viewBox="0 0 600 612" role="img" aria-label="A black king waits across the board" style="position: absolute; left: 680px; top: 108px; overflow: visible"><path d="M190 0H600V612H7z" fill="{RB}"/>{big('r',290,70,5.6,'#3A0A22','#8C1A40',RB)}{big('k',60,28,6.6,DK,RED,RB)}<path d="M206 0H172L-14 612H52z" fill="{W}"/>{shards(5,26,190,612,42)}</svg>
<div style="position: absolute; left: 40px; top: 132px; width: 580px; height: 552px; display: flex; flex-direction: column; justify-content: space-between">
<h1 style="margin: 0; font-size: 76px; font-weight: 900; font-style: italic; line-height: .95">PLAY ONLINE</h1>
<div style="display: flex; flex-direction: column; gap: 14px"><h2 style="{lab}">TIME FOR EACH PLAYER</h2>{times(280,128,84,20)}</div>
<button class="cta" onClick="{H('find')}" style="{CT}; width: 580px; height: 80px; font-size: 40px">FIND OPPONENT</button></div></div>'''
q=f'<text x="985" y="320" text-anchor="middle" font-size="190" font-weight="900" font-style="italic" fill="{RED}">?</text>'
search=f'''<div>{scene('Your white knight faces an unknown opponent',split+crowd+ghost('k',705,-8,5.6,'#2A0718',RED)+q+me+slash+shards(9,34,734,472,50))}
<div role="status" style="{strip}"><div style="display: flex; flex-direction: column"><h1 style="margin: 0; font-size: 56px; line-height: 1; font-weight: 900; font-style: italic">SEARCHING</h1><span style="font-size: 22px; font-weight: 600; color: {MUT}">{H('time')} minutes each</span></div>
<div style="margin-left: auto; display: flex; align-items: center; gap: 24px">{prev('Preview: opponent found',f'onClick="{H("found")}"')}<button onClick="{H('back')}" style="{OUT}; width: 240px; height: 76px; font-size: 28px; font-weight: 800">CANCEL</button></div></div></div>'''
def who(n,s,side): return f'<div style="position: absolute; {side}: 40px; top: 462px; width: 330px; box-sizing: border-box; padding: 12px 20px; background: {N}; text-align: {side}"><span style="display: block; font-size: 38px; line-height: 1.1; font-weight: 900; font-style: italic; white-space: nowrap">{n}</span><span style="display: block; font-size: 22px; font-weight: 700; color: {ICE if side=="left" else "#FF8093"}">{s}</span></div>'
vs=f'<g font-size="230" font-weight="900" font-style="italic" text-anchor="middle"><text x="652" y="312" fill="{N}" stroke="{N}" stroke-width="34" stroke-linejoin="miter">VS</text><text x="652" y="312" fill="{W}">VS</text></g>'
found=f'''<div>{scene('Your white knight against a black king',split+crowd+big('k',735,-8,5.6,DK,RED,RB)+me.replace('translate(610','translate(545')+slash+shards(3,60,734,472,95,5,26)+vs)}
{who('[STEAM NAME]','Plays White','left')}{who('[OPPONENT]','Plays Black','right')}
<div style="{strip}; justify-content: space-between"><h1 style="margin: 0; font-size: 56px; line-height: 1; font-weight: 900; font-style: italic">OPPONENT FOUND</h1><div style="display: flex; align-items: center; gap: 36px">{tm}<a class="cta" href="Match.dc.html" style="{CT}; width: 340px; height: 80px; font-size: 40px">START MATCH</a></div></div></div>'''
pg('Online.dc.html','Play online',when('isPick',pick,'true')+when('isSearch',search)+when('isFound',found)+bar('h'),
f'''class Component extends DCLogic {{
state = {{ step: 'pick', time: 10 }};
renderVals() {{
  const S = this.state;
  return {{
    time: S.time, isPick: S.step === 'pick', isSearch: S.step === 'search', isFound: S.step === 'found',
    find: () => this.setState({{ step: 'search' }}), back: () => this.setState({{ step: 'pick' }}), found: () => this.setState({{ step: 'found' }}),
    {TJS}
  }};
}}
}}''')

# ---------- Friend
def half(x,y,k,w,h):
    m=x+50*k
    return f'<svg width="{m:.0f}" height="{h}">{big("k",x,y,k,W,ICE,BB)}</svg><svg x="{m:.0f}" width="{w-m:.0f}" height="{h}" viewBox="{m:.0f} 0 {w-m:.0f} {h}">{big("k",x,y,k,DK,RED,RB)}</svg>'
def side(key,name,art): return f'''<button onClick="{H(key+'.pick')}" aria-pressed="{H(key+'.on')}" style="width: 226px; height: 158px; padding: 0; border: 0; background: {H(key+'.bg')}; color: {W}; outline: {H(key+'.ring')}; display: flex; flex-direction: column"><svg width="226" height="112" viewBox="0 0 226 112" aria-hidden="true" style="display: block; flex: none">{art}</svg><span style="width: 226px; height: 46px; display: flex; align-items: center; justify-content: center; font-size: 25px; font-weight: 800">{name}</span></button>'''
bgw=f'<rect width="226" height="112" fill="{BB}"/><path d="M150 0H226V112H116z" fill="{W}" opacity=".07"/>'
bgb=bgw.replace(BB,RB); bgr=f'<rect width="226" height="112" fill="{BB}"/><path d="M113 0H226V112H113z" fill="{RB}"/>'
row=f'''<button onClick="{H('f.pick')}" aria-pressed="{H('f.on')}" disabled="{H('f.off')}" style="width: 440px; height: 76px; padding: 0 18px; border: 0; background: {H('f.bg')}; color: {H('f.fg')}; outline: {H('f.ring')}; cursor: {H('f.cur')}; display: flex; align-items: center; gap: 16px; text-align: left"><span style="width: 48px; height: 48px; background: #2A2545; display: flex; align-items: center; justify-content: center">'''+''.join(when('f.'+c,ic(c,H('f.pc'),'#2A2545',34)) for c in 'nrbqp')+f'''</span><span style="font-size: 25px; font-weight: 700">[FRIEND]</span><span style="margin-left: auto; font-size: 20px; font-weight: 600; color: {H('f.tone')}">{H('f.note')}</span></button>'''
setup=f'''<div style="position: absolute; left: 520px; top: 228px; width: 720px; height: 456px; display: flex; flex-direction: column; justify-content: space-between">
<div style="display: flex; flex-direction: column; gap: 10px"><h2 style="{lab}">TIME FOR EACH PLAYER</h2>{times(165,84,56,20)}</div>
<div style="display: flex; flex-direction: column; gap: 10px"><h2 style="{lab}">YOUR SIDE</h2><div role="group" aria-label="Your side" style="display: flex; gap: 21px">{side('sw','WHITE',bgw+big('k',18,4,1.9,W,ICE,BB))}{side('sb','BLACK',bgb+big('k',18,4,1.9,DK,RED,RB))}{side('sr','RANDOM',bgr+half(18,4,1.9,226,112))}</div></div>
<button class="cta" onClick="{H('send')}" style="{CT}; width: 720px; height: 80px; font-size: 40px">SEND INVITE</button></div>'''
wart=f'''<svg width="720" height="272" viewBox="0 0 720 272" role="img" aria-label="Your king faces an empty place" style="display: block"><rect width="720" height="272" fill="{H('me.bg')}"/><path d="M400 0H720V272H318z" fill="{H('you.bg')}"/>{rays(359,136,18)}
{when('fixed','<g>'+big('k',10,4,3.6,H('me.fill'),H('me.rim'),H('me.bg'))+'</g>','false')}{when('random','<g>'+half(10,4,3.6,720,272)+'</g>','true')}
{ghost('k',366,4,3.6,H('you.fill'),H('you.rim'))}<path d="M412 0H384L300 272H338z" fill="{W}"/>{shards(8,22,398,272,34,3,13)}</svg>'''
wait=f'''<div style="position: absolute; left: 520px; top: 228px; width: 720px; height: 456px; display: flex; flex-direction: column; justify-content: space-between">{wart}
<div role="status"><h2 style="margin: 0; font-size: 52px; line-height: 1; font-weight: 900; font-style: italic">WAITING FOR [FRIEND]</h2><span style="display: block; margin-top: 6px; font-size: 22px; font-weight: 600; color: {MUT}">{H('summary')}</span></div>
<div style="display: flex; align-items: center; justify-content: space-between"><button onClick="{H('cancel')}" style="{OUT}; width: 300px; height: 68px; font-size: 28px; font-weight: 800">CANCEL INVITE</button>{prev('Preview: friend joined','href="Match.dc.html"','a')}</div></div>'''
pg('Friend.dc.html','Play a friend',bar('h')+f'''<h1 style="position: absolute; left: 40px; top: 132px; margin: 0; font-size: 76px; font-weight: 900; font-style: italic; line-height: .95">PLAY A FRIEND</h1>
<div style="position: absolute; left: 40px; top: 228px; width: 440px; height: 456px; display: flex; flex-direction: column; gap: 10px"><h2 style="{lab}">STEAM FRIENDS</h2><div role="group" aria-label="Steam friends" style="flex: 1; display: flex; flex-direction: column; justify-content: space-between"><sc-for list="{H('friends')}" as="f" hint-placeholder-count="5">{row}</sc-for></div></div>'''+when('setup',setup,'true')+when('waiting',wait),
f'''class Component extends DCLogic {{
state = {{ sent: false, friend: 0, time: 10, side: 'random' }};
renderVals() {{
  const S = this.state;
  const tone = {{ 'Online': '#8EE6A8', 'In a match': '#6FD8FF', 'Offline': '#9A94B8' }};
  const list = [['n', 'Online'], ['b', 'Online'], ['r', 'In a match'], ['q', 'Offline'], ['p', 'Offline']];
  const blue = {{ bg: '#123A6B', fill: '#F4F2FF', rim: '#6FD8FF' }}, red = {{ bg: '#5E1030', fill: '#14060F', rim: '#FF3B57' }};
  const side = (k) => ({{ on: S.side === k, bg: S.side === k ? '#16325A' : '#17142B', ring: S.side === k ? '3px solid #6FD8FF' : 'none', pick: () => this.setState({{ side: k }}) }});
  const black = S.side === 'black';
  return {{
    setup: !S.sent, waiting: S.sent, random: S.side === 'random', fixed: S.side !== 'random',
    me: black ? red : blue, you: black ? {{ bg: '#123A6B', fill: '#0C2A52', rim: '#6FD8FF' }} : {{ bg: '#5E1030', fill: '#3A0A22', rim: '#FF3B57' }},
    summary: S.time + ' minutes each, ' + (S.side === 'random' ? 'random sides' : 'you play ' + (black ? 'Black' : 'White')),
    friends: list.map((x, i) => {{
      const on = i === S.friend, gone = x[1] === 'Offline', off = gone || S.sent;
      return {{ on: on, off: off, note: on && S.sent ? 'Invite sent' : x[1], tone: on && S.sent ? '#F4F2FF' : tone[x[1]], bg: on ? '#16325A' : gone ? '#110E20' : '#17142B', fg: gone ? '#9A94B8' : '#F4F2FF', pc: gone ? '#6E678F' : '#B4AECF',
        ring: on ? '3px solid #6FD8FF' : 'none', cur: off ? 'default' : 'pointer', n: x[0] === 'n', b: x[0] === 'b', r: x[0] === 'r', q: x[0] === 'q', p: x[0] === 'p', pick: () => {{ if (!off) this.setState({{ friend: i }}); }} }};
    }}),
    sw: side('white'), sb: side('black'), sr: side('random'),
    send: () => this.setState({{ sent: true }}), cancel: () => this.setState({{ sent: false }}),
    {TJS}
  }};
}}
}}''')
