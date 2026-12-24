import sys; sys.path.insert(0,'/home/user/istemci'); from kit import *
X='''.opt:has(input:focus-visible){outline:3px solid #F4F2FF}
.opt:hover{background:#221D40}
.hid{position:absolute;opacity:0;width:1px;height:1px;margin:0}
.sw{appearance:none;-webkit-appearance:none;flex:none;box-sizing:border-box;width:60px;height:32px;margin:0;background:#2A2545;border:2px solid #857FA8;cursor:pointer;position:relative}
.sw::after{content:"";position:absolute;left:4px;top:4px;width:20px;height:20px;background:#B4AECF}
.sw:checked{background:#6FD8FF;border-color:#6FD8FF}
.sw:checked::after{left:32px;background:#0D0B1A}
.sw:focus-visible,.rg:focus-visible{outline:3px solid #F4F2FF;outline-offset:3px}
.rg{appearance:none;-webkit-appearance:none;height:44px;margin:0;background-color:transparent;cursor:pointer}
.rg::-webkit-slider-thumb{-webkit-appearance:none;width:16px;height:30px;background:#F4F2FF;border:0;border-radius:0}
.rg::-moz-range-thumb{width:16px;height:30px;background:#F4F2FF;border:0;border-radius:0}
@keyframes shakeA{0%,100%{transform:none}20%{transform:translate(-7px,3px)}40%{transform:translate(6px,-4px)}60%{transform:translate(-4px,-2px)}80%{transform:translate(3px,2px)}}
@keyframes shakeB{0%,100%{transform:none}20%{transform:translate(-7px,3px)}40%{transform:translate(6px,-4px)}60%{transform:translate(-4px,-2px)}80%{transform:translate(3px,2px)}}
@media (prefers-reduced-motion:reduce){.shk{animation:none !important}}
'''
def out(f,t,b,js):
    pg(f,t,b,js); p='project/'+f; h=open(p).read(); open(p,'w').write(h.replace('</style>',X+'</style>',1))
def seg(name,opts,on,w,z=20,h=52,gap=8):
    """Radio row. opts: (label, handler path)"""
    return f'<div role="radiogroup" aria-label="{name}" style="display: flex; gap: {gap}px">'+''.join(
     f'<label class="opt" style="position: relative; width: {w}px; height: {h}px; background: #1D1935; cursor: pointer; display: flex; align-items: center; justify-content: center; font-size: {z}px; font-weight: 700; white-space: nowrap"><input class="hid" type="radio" name="{name}" onChange="{{{{{p}}}}}"{" defaultChecked=" + chr(34) + "{{ true }}" + chr(34) if i==on else ""}>{t}</label>' for i,(t,p) in enumerate(opts))+'</div>'
H2="margin: 0; font-size: 21px; font-weight: 700; letter-spacing: .02em; color: #C9C4E0; line-height: 28px"

# ---------- Computer
LV=['p','n','r','q','k']; NM=['PAWN','KNIGHT','ROOK','QUEEN','KING']
R=''.join(f'<path d="M330 235L{330+900*math.cos(t):.0f} {235+900*math.sin(t):.0f}L{330+900*math.cos(t+.07):.0f} {235+900*math.sin(t+.07):.0f}z" fill="{W}" opacity=".07"/>' for t in [i*math.pi/11 for i in range(22)])
def world(bg,gf,gr,f,rim,cut):
    return f'<rect width="780" height="452" fill="{bg}"/>{R}'+''.join(f'<sc-if value="{{{{is.{c}}}}}" hint-placeholder-val="{{{{ {"true" if c=="n" else "false"} }}}}"><g>{big(c,365,80,4.3,gf,gr,bg)}{big(c,60,10,5.2,f,rim,cut)}</g></sc-if>' for c in LV)
hero=f'''<svg width="780" height="452" viewBox="0 0 780 452" role="img" aria-label="Your rival, a giant chess piece" style="position: absolute; left: 0; top: 108px"><defs><clipPath id="bl"><path d="{{{{blue}}}}"/></clipPath></defs>
<g>{world('#5E1030','#3A0A22','#8C1A40','#14060F',RED,RED)}</g><g clip-path="url(#bl)">{world('#123A6B','#0C2A52','#22609E',W,ICE,'#123A6B')}</g>
<path d="{{{{cut}}}}" fill="{W}"/><path d="M740 0H780V452H618z" fill="{N}"/><path d="M752 0H728L598 452H638z" fill="{W}"/></svg>'''
tiles='<div role="radiogroup" aria-label="Rival" style="display: flex; gap: 10px">'+''.join(f'''<label class="opt" style="position: relative; width: 84px; height: 100px; background: #1D1935; cursor: pointer; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px; font-size: 18px; font-weight: 700"><input class="hid" type="radio" name="Rival" onChange="{{{{pick.{c}}}}}"{' defaultChecked="{{ true }}"' if c=='n' else ''}>{ic(c,W,'#1D1935',48)}{NM[i].title()}</label>''' for i,c in enumerate(LV))+'</div>'
body=bar('h')+hero+f'''<div aria-live="polite" style="position: absolute; left: 40px; top: 574px; width: 690px; height: 116px"><h2 style="margin: 0; font-size: 80px; font-weight: 900; font-style: italic; line-height: .95">{{{{name}}}}</h2><p style="margin: 6px 0 0; font-size: 25px; font-weight: 600; line-height: 1.2; color: #C9C4E0">{{{{desc}}}}</p></div>
<div style="position: absolute; left: 780px; top: 132px; width: 460px; height: 552px; display: flex; flex-direction: column; justify-content: space-between">
<h1 style="margin: 0; font-size: 50px; font-weight: 900; font-style: italic; line-height: 1; white-space: nowrap">PLAY THE COMPUTER</h1>
<div style="display: flex; flex-direction: column; gap: 8px"><h2 style="{H2}">RIVAL</h2>{tiles}<div style="display: flex; justify-content: space-between; font-size: 18px; font-weight: 600; line-height: 22px; color: #C9C4E0"><span>Easiest</span><span>Hardest</span></div></div>
<div style="display: flex; flex-direction: column; gap: 8px"><h2 style="{H2}">YOU PLAY</h2>{seg('You play',[('White','side.w'),('Black','side.b'),('Random','side.r')],0,146.66,22,gap=10)}</div>
<div style="display: flex; flex-direction: column; gap: 8px"><h2 style="{H2}">TIME EACH</h2>{seg('Time each',[('No clock','time.a'),('5 min','time.b'),('10 min','time.c'),('30 min','time.d')],2,107.5,22,gap=10)}</div>
<a class="cta" href="Match.dc.html" style="{CT}; width: 460px; height: 84px; font-size: 52px">PLAY</a></div>'''
out('Computer.dc.html','Play the computer',body,r"""class Component extends DCLogic {
state = { rival: 'n', side: 'w', time: '10' };
renderVals() {
  const S = this.state;
  const D = {
    p: ['PAWN', 'Makes plenty of mistakes and lets yours go.'],
    n: ['KNIGHT', 'Loves quick tricks, but forgets to guard its king.'],
    r: ['ROOK', 'Solid and patient. Waits for you to slip.'],
    q: ['QUEEN', 'Attacks from every side and rarely lets go.'],
    k: ['KING', 'Plans far ahead and makes you earn every square.']
  };
  const is = {}, pick = {}, side = {}, time = {};
  Object.keys(D).forEach((c) => { is[c] = c === S.rival; pick[c] = () => this.setState({ rival: c }); });
  ['w', 'b', 'r'].forEach((c) => { side[c] = () => this.setState({ side: c }); });
  [['a', '0'], ['b', '5'], ['c', '10'], ['d', '30']].forEach((t) => { time[t[0]] = () => this.setState({ time: t[1] }); });
  return {
    is, pick, side, time, name: D[S.rival][0], desc: D[S.rival][1],
    blue: S.side === 'b' ? 'M0 0H780V452H0z' : S.side === 'r' ? 'M381 0H780V452H259z' : 'M0 0z',
    cut: S.side === 'r' ? 'M386 0H376L252 452H266z' : 'M0 0z'
  };
}
}""")

# ---------- Settings
q=42; cx,cy=3.5*q,3.5*q   # 1.e4 e5 2.Nf3 Nc6 3.Bc4 Nf6 4.Ng5 d5 5.exd5 Nxd5: White picks up the g5 knight
FEN='r1bqkb1r/ppp2ppp/2n5/3np1N1/2B5/8/PPPP1PPP/RNBQK2R'
sq=lambda s:((ord(s[0])-97)*q,(8-int(s[1]))*q)
def r_(s,f,o=1): return f'<rect x="{sq(s)[0]}" y="{sq(s)[1]}" width="{q}" height="{q}" fill="{f}" opacity="{o}"/>'
sif=lambda n,v,m: f'<sc-if value="{{{{{n}}}}}" hint-placeholder-val="{{{{ {v} }}}}"><g>{m}</g></sc-if>'
burst=''.join(f'<path d="M{cx+24*math.cos(t-.1):.1f} {cy+24*math.sin(t-.1):.1f}L{cx+l*math.cos(t):.1f} {cy+l*math.sin(t):.1f}L{cx+24*math.cos(t+.1):.1f} {cy+24*math.sin(t+.1):.1f}z"/>' for i in range(16) for t,l in [(i*math.pi/8+.2,56 if i%2 else 42)])
trail=f'<path d="M{5.5*q-7} {2.5*q-9}L{5.5*q+7} {2.5*q+9}L{cx} {cy}z" opacity=".75"/>'
dots=''.join(f'<circle cx="{sq(s)[0]+q/2}" cy="{sq(s)[1]+q/2}" r="7" fill="{ICE}" stroke="{N}" stroke-width="2"/>' for s in ('e6','e4','f3','h3'))
caps=''.join(f'<rect x="{sq(s)[0]+2}" y="{sq(s)[1]+2}" width="{q-4}" height="{q-4}" fill="none" stroke="{ICE}" stroke-width="4"/>' for s in ('f7','h7'))
under=sif('light','true',r_('f6',GOLD,.45)+r_('d5',GOLD))+sif('full','true',f'<g fill="{GOLD}">{trail}{burst}</g>')+sif('legal','true',r_('g5',ICE,.6)+caps)
bd=board(FEN,q,under=under,over=sif('legal','true',dots),label='Preview: Black has just captured on d5 and White has picked up the knight on g5')
co=lambda t,s: f'<span style="{s}; display: flex; align-items: center; justify-content: center">{t}</span>'
coords=f'''<div aria-hidden="true" style="position: absolute; left: 0; top: 0; width: 24px; height: 336px; visibility: {{{{coordVis}}}}; font-size: 17px; font-weight: 700; color: #C9C4E0">{''.join(co(8-i,'height: 42px; width: 20px') for i in range(8))}</div><div aria-hidden="true" style="position: absolute; left: 24px; top: 340px; width: 336px; height: 24px; display: flex; visibility: {{{{coordVis}}}}; font-size: 17px; font-weight: 700; color: #C9C4E0">{''.join(co(c,'width: 42px') for c in 'abcdefgh')}</div>'''
def grp(t,b): return f'<section style="display: flex; flex-direction: column; gap: 8px"><h2 style="{H2}">{t}</h2>{b}</section>'
def tog(t,p,last=False): return f'<label style="height: 52px; display: flex; align-items: center; justify-content: space-between; cursor: pointer; font-size: 22px; font-weight: 600; border-bottom: 2px solid {"transparent" if last else "#2A2545"}">{t}<input class="sw" type="checkbox" role="switch" defaultChecked="{{{{ true }}}}" onChange="{{{{{p}}}}}"></label>'
def sl(t,k,v): return f'<div style="height: 48px; display: flex; align-items: center; font-size: 22px; font-weight: 600"><label for="{k}" style="width: 90px">{t}</label><input class="rg" id="{k}" type="range" min="0" max="100" defaultValue="{v}" onChange="{{{{{k}.set}}}}" style="width: 236px; background: linear-gradient({ICE}, {ICE}) 0 50% / {{{{{k}.pct}}}} 8px no-repeat, linear-gradient(#3A3558, #3A3558) 0 50% / 100% 8px no-repeat"><span style="width: 54px; text-align: right; font-weight: 700">{{{{{k}.v}}}}</span></div>'
note=lambda t: f'<p style="margin: 0; font-size: 18px; font-weight: 500; line-height: 24px; color: #C9C4E0">{t}</p>'
col='position: absolute; top: 216px; width: 380px; height: 468px; display: flex; flex-direction: column; justify-content: space-between'
W3=121.33
body=bar('')+f'''<h1 style="position: absolute; left: 40px; top: 128px; margin: 0; font-size: 72px; font-weight: 900; font-style: italic; line-height: .95">SETTINGS</h1><p style="position: absolute; right: 40px; top: 156px; margin: 0; font-size: 18px; font-weight: 500; line-height: 24px; color: #C9C4E0">Changes are saved right away.</p>
<div style="{col}; left: 40px">{grp('WINDOW SIZE',seg('Window size',[('1280 x 720','size.a'),('1600 x 900','size.b'),('1920 x 1080','size.c')],0,W3))}
{grp('SOUND','<div>'+sl('Music','music',60)+sl('Effects','sfx',80)+'</div>')}
{grp('HOW WELL DO YOU PLAY?',seg('How well do you play?',[('New','skill.a'),('Know the rules','skill.b'),('Play often','skill.c')],1,W3)+note('{{skillNote}}'))}</div>
<div style="{col}; left: 456px">{grp('MOVE EFFECTS',seg('Move effects',[('Full','fx.full'),('Reduced','fx.reduced'),('Off','fx.off')],0,W3)+tog('Screen shake','flip.shake',True))}
{grp('BOARD','<div>'+tog('Show legal moves','flip.legal')+tog('Board coordinates','flip.coords',True)+'</div>')}
{grp('RESIGNING',tog('Ask before I resign','flip.resign',True))}</div>
<div style="position: absolute; left: 880px; top: 216px; width: 360px; height: 468px"><h2 style="{H2}; padding-left: 24px">PREVIEW</h2><div class="shk" style="position: absolute; left: 0; top: 36px; width: 360px; height: 364px; animation: {{{{anim}}}}">{coords}<div style="position: absolute; left: 24px; top: 0">{bd}</div></div><div aria-live="polite" style="position: absolute; left: 24px; top: 412px; width: 336px">{note('{{fxNote}}')}</div></div>'''
out('Settings.dc.html','Settings',body,r"""class Component extends DCLogic {
state = { size: '1280x720', music: 60, sfx: 80, skill: 'rules', fx: 'full', shake: true, legal: true, coords: true, resign: true, n: 0 };
renderVals() {
  const S = this.state;
  const set = (k, v) => () => this.setState({ [k]: v });
  const vol = (k) => ({ v: S[k], pct: S[k] + '%', set: (e) => this.setState({ [k]: Number(e.target.value) }) });
  const fx = (v) => () => this.setState({ fx: v, n: S.n + 1 });
  return {
    size: { a: set('size', '1280x720'), b: set('size', '1600x900'), c: set('size', '1920x1080') },
    skill: { a: set('skill', 'new'), b: set('skill', 'rules'), c: set('skill', 'often') },
    skillNote: { new: 'You start against the Pawn, with help.', rules: 'You start against the Knight, an easy rival.', often: 'You start against the Queen, a tough rival.' }[S.skill],
    music: vol('music'), sfx: vol('sfx'),
    fx: { full: fx('full'), reduced: fx('reduced'), off: fx('off') },
    flip: { shake: () => this.setState({ shake: !S.shake, n: S.n + 1 }), legal: set('legal', !S.legal), coords: set('coords', !S.coords), resign: set('resign', !S.resign) },
    full: S.fx === 'full', light: S.fx !== 'off', legal: S.legal, coordVis: S.coords ? 'visible' : 'hidden',
    anim: S.shake && S.n > 0 ? (S.n % 2 ? 'shakeA' : 'shakeB') + ' .35s linear 1' : 'none',
    fxNote: { full: 'Captures burst and leave a trail', reduced: 'Moves only light up their squares', off: 'Pieces move with no effects' }[S.fx] + (S.shake ? '. The board shakes on captures.' : '. The board stays still.')
  };
}
}""")
