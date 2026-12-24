import sys; sys.path.insert(0,'/home/user/istemci'); from kit import *
MU='#C9C4E0'
def P2(cx,cy,r,t): return f'{cx+r*math.cos(t):.1f} {cy+r*math.sin(t):.1f}'
def pc(c,x,y,z,f,st): return f'<g transform="translate({x:.1f} {y:.1f}) scale({z:.3f})" fill="{f}" stroke="{st}" stroke-width="2.6" stroke-linejoin="round">{sh(c,st)}</g>'
# ---------- Match: position after 13.Rxd7 (Morphy's Opera game, public record), White to have just captured
q=78; cx,cy=3.5*q,1.5*q
spark=''.join(f'<path d="M{P2(cx,cy,34,t-.13)}L{P2(cx,cy,r,t)}L{P2(cx,cy,34,t+.13)}z"/>' for i in range(20) for t,r in [(i*math.pi/10+.16,(150,72,106,72)[i%4])])
under=f'''<rect x="{3*q}" y="{7*q}" width="{q}" height="{q}" fill="#C79A45"/>
<path d="M{cx-4} {7.5*q}L{cx-30} {cy}H{cx+30}L{cx+4} {7.5*q}z" fill="{GOLD}" opacity=".8"/><path d="M{cx-1} {7.1*q}L{cx-11} {cy}H{cx+11}L{cx+1} {7.1*q}z" fill="{W}"/>
<g fill="{GOLD}">{spark}</g><rect x="{3*q}" y="{q}" width="{q}" height="{q}" fill="{GOLD}"/>'''
# the captured knight, broken along cracks: (clip polygon in glyph units, dx, dy, rotation)
SH=[('0,0 52,0 46,44 0,52',-84,-70,-24),('0,52 46,44 40,100 0,100',-122,6,-38),('52,0 100,0 100,46 46,44',80,76,30),('46,44 100,46 100,100 70,100',-74,168,40),('46,44 70,100 40,100',-84,88,20)]
defs='<defs>'+''.join(f'<clipPath id="kn{i}"><polygon points="{p}"/></clipPath>' for i,(p,*_) in enumerate(SH))+'</defs>'
def cen(p):
    v=[tuple(map(float,a.split(','))) for a in p.split()]; return sum(a for a,_ in v)/len(v),sum(b for _,b in v)/len(v)
frag=''
for i,(p,dx,dy,r) in enumerate(SH):
    a,b=cen(p); frag+=f'<g transform="translate({cx+dx:.0f} {cy+dy:.0f}) rotate({r}) scale(.92) translate({-a:.0f} {-b:.0f})"><g clip-path="url(#kn{i})" fill="#14060F" stroke="{RED}" stroke-width="3.4" stroke-linejoin="round">{sh("n",RED)}</g></g>'
random.seed(8); chips=''
for i in range(26):
    t=random.uniform(.3,5.2); d=random.uniform(70,175); x,y=cx+d*math.cos(t),cy+d*math.sin(t); r=random.uniform(3,7)
    if y<8 or (y<1.05*q and x>3*q) or (x>4*q and y<2*q) or (4*q<x<5*q and y>2.9*q): continue
    chips+='<polygon points="'+' '.join(P2(x,y,r*k,t+e).replace(' ',',') for e,k in((0,2),(2.2,.7),(3.9,.9)))+f'" fill="{random.choice([W,W,GOLD,RED])}"/>'
over=defs+frag+chips+pc('r',cx-50*.98,cy-56*.98,.98,W,'#10132B')
bd=board('3rkb1r/p3qppp/5n2/1B2p1B1/4P3/1Q6/PPP2PPP/2K4R',q,under=under,over=over,label='Chess board. Your rook has just captured the knight on d7.')
cz=f'position: absolute; font-size: 16px; font-weight: 700; color: {MU}; text-align: center; line-height: 20px'
co=''.join(f'<span style="{cz}; left: 14px; width: 24px; top: {48+i*q+29}px">{8-i}</span><span style="{cz}; left: {42+i*q}px; width: {q}px; top: 675px">{"abcdefgh"[i]}</span>' for i in range(8))
mv="e4 e5 Nf3 d6 d4 Bg4 dxe5 Bxf3 Qxf3 dxe5 Bc4 Nf6 Qb3 Qe7 Nc3 c6 Bg5 b5 Nxb5 cxb5 Bxb5+ Nbd7 O-O-O Rd8 Rxd7".split()
def cell(m,last=False): return f'<span style="width: 92px; height: 32px; box-sizing: border-box; padding: 0 10px; display: flex; align-items: center; font-weight: 700; {"background: "+GOLD+"; color: #1A0209" if last else ""}">{m}</span>'
def rw(n):
    a=mv[2*n-2:2*n]; return f'<li style="display: flex; align-items: center; height: 36px"><span style="width: 36px; color: #B4AECF; font-weight: 600">{n}.</span>{cell(a[0],n==13)}{cell(a[1]) if len(a)>1 else ""}</li>'
ul='margin: 0; padding: 0; list-style: none; font-size: 21px'
def cap(cs,f,st): return ''.join(f'<svg width="{w}" height="28" viewBox="{vx} 4 {w*88/28:.0f} 88" aria-hidden="true" style="flex: none">{f"<g fill={chr(34)}{f}{chr(34)} stroke={chr(34)}{st}{chr(34)} stroke-width={chr(34)}4{chr(34)} stroke-linejoin={chr(34)}round{chr(34)}>{sh(c,st)}</g>"}</svg>' for c in cs for w,vx in [(23,14)])
def side(top,h,bg,art,name,sub,caps,extra,lab,clock): return f'''<section aria-label="{lab}" style="position: absolute; left: 704px; top: {top}px; width: 576px; height: {h}px; background: {bg}; overflow: hidden">{art}
<div style="position: absolute; left: 150px; top: 0; height: {h}px; display: flex; flex-direction: column; justify-content: center; gap: 4px"><span style="font-size: 28px; font-weight: 800; line-height: 1.1">{name}</span><span style="font-size: 18px; font-weight: 600; color: {W}">{sub}</span><span role="img" aria-label="{extra[0]}" style="display: flex; align-items: center; height: 32px; margin-top: 4px">{caps}{extra[1]}</span></div>{clock}</section>'''
def sil(c,f,rim,bg,x,y): return f'<svg width="576" height="148" viewBox="0 0 576 148" aria-hidden="true" style="position: absolute; left: 0; top: 0"><path d="M416 0H576V148H374z" fill="{W}" opacity=".07"/>{big(c,x,y,2.05,f,rim,bg)}</svg>'
opp=side(36,148,'#5E1030',sil('k','#14060F',RED,RED,-32,-3),'[OPPONENT]','Black, thinking',cap('pnn',W,'#14060F'),('Captured from you: a pawn and two knights',''),'Opponent',
 f'<div role="timer" aria-label="Opponent clock, running: 7 minutes 12 seconds" style="position: absolute; right: 24px; top: 26px; width: 188px; height: 96px; background: {W}; color: {N}; display: flex; align-items: center; justify-content: center; font-size: 80px; font-weight: 900; font-style: italic; font-variant-numeric: tabular-nums; line-height: 1; box-shadow: inset 0 -8px 0 {RED}">7:12</div>')
me=side(476,148,'#123A6B',sil('k',W,ICE,'#123A6B',-32,-3),'[STEAM NAME]','White',cap('pppnb','#14060F','#D9DDF5'),('Captured by you: three pawns, a knight and a bishop. Two points ahead',f'<span style="margin-left: 8px; font-size: 20px; font-weight: 800; color: {W}">+2</span>'),'You',
 f'<div role="timer" aria-label="Your clock, paused: 8 minutes 45 seconds" style="position: absolute; right: 24px; top: 44px; width: 128px; height: 60px; background: #0C2A52; color: {MU}; display: flex; align-items: center; justify-content: center; font-size: 44px; font-weight: 700; font-variant-numeric: tabular-nums; line-height: 1">8:45</div>')
bt=f'height: 56px; border: 2px solid #4A4470; background: #17142B; color: {W}; font-size: 22px; font-weight: 800'
act=f'position: absolute; left: 728px; top: 624px; width: 528px; height: 96px; display: flex; align-items: center; gap: 16px'
IF=lambda n,v,b: f'<sc-if value="{{{{{n}}}}}" hint-placeholder-val="{{{{ {v} }}}}">{b}</sc-if>'
js='''class Component extends DCLogic {
state = { asking: false, offered: false };
renderVals() {
  const S = this.state;
  return {
    asking: S.asking, idle: !S.asking, canOffer: !S.offered, offered: S.offered,
    ask: () => this.setState({ asking: true }),
    keep: () => this.setState({ asking: false }),
    offer: () => this.setState({ offered: true })
  };
}
}'''
pg('Match.dc.html','Match',win('#B4AECF','#080612')+f'''<div style="position: absolute; left: 42px; top: 48px">{bd}</div>{co}
{opp}
<section aria-label="Moves" style="position: absolute; left: 704px; top: 184px; width: 576px; height: 292px; box-sizing: border-box; padding: 20px 24px; background: #110E20; display: flex; gap: 48px"><ol style="{ul}; width: 240px">{''.join(rw(n) for n in range(1,8))}</ol><ol start="8" style="{ul}; width: 240px">{''.join(rw(n) for n in range(8,14))}</ol></section>
{me}
{IF('idle','true',f'<div style="{act}">'+IF('canOffer','true',f'<button onClick="{{{{offer}}}}" style="{bt}; flex: 1">OFFER DRAW</button>')+IF('offered','false',f'<span role="status" style="flex: 1; height: 56px; display: flex; align-items: center; justify-content: center; font-size: 22px; font-weight: 700; color: {ICE}">DRAW OFFERED</span>')+f'<button onClick="{{{{ask}}}}" style="{bt}; flex: 1">RESIGN</button></div>')}
{IF('asking','false',f'<div role="alertdialog" aria-label="Resign this match?" style="{act}"><span style="flex: 1; font-size: 26px; font-weight: 800; line-height: 1.1">Resign this match?</span><button onClick="{{{{keep}}}}" style="{bt}; width: 160px">KEEP PLAYING</button><a class="cta" href="Defeat.dc.html" style="{CT}; width: 160px; height: 56px; font-size: 24px">YES, RESIGN</a></div>')}''',js)
# ---------- Result: the same game, finished with 17.Rd8#
random.seed(21); chip=''
for n in range(60):
    y=random.random()*400; x=770-y*.27+random.gauss(0,70); r=random.uniform(4,20); t=random.uniform(0,6.28)
    chip+='<polygon points="'+' '.join(P2(x,y,r*k,t+d).replace(' ',',') for d,k in((0,1.5),(2.2,.6),(3.9,.8)))+f'" fill="{random.choice([W,W,ICE,GOLD])}"/>'
ry=''.join(f'<path d="M930 190L{P2(930,190,1300,t)}L{P2(930,190,1300,t+.07)}z" fill="{W}" opacity=".07"/>' for t in [i*math.pi/11 for i in range(22)])
fallen=f'<g transform="translate(430 150) rotate(-68)">{big("k",-225,-215,4.5,"#14060F",RED,RED)}</g>'
hero=f'''<svg width="1280" height="356" viewBox="0 0 1280 356" role="img" aria-label="A white rook stands over a fallen black king" style="position: absolute; left: 0; top: 108px"><rect width="1280" height="372" fill="#5E1030"/><path d="M770 0H1280V372H670z" fill="#123A6B"/>{ry}{big('q',1010,30,4.2,'#0C2A52','#22609E','#123A6B')}{fallen}{big('r',690,-40,4.9,W,ICE,'#123A6B')}<path d="M782 0H756L656 372H708z" fill="{W}"/>{chip}</svg>'''
def eq(n,t,c=GOLD): return f'<div style="display: flex; flex-direction: column; gap: 2px"><span style="display: flex; align-items: center; gap: 10px; font-size: 52px; font-weight: 900; font-style: italic; line-height: 1; color: {c}">{crown(34)}{n}</span><span style="font-size: 19px; font-weight: 600; color: {MU}">{t}</span></div>'
sb=f'height: 76px; box-sizing: border-box; border: 2px solid #4A4470; background: #17142B; color: {W}; text-decoration: none; display: flex; align-items: center; justify-content: center; font-size: 26px; font-weight: 800'
pg('Result.dc.html','Victory',bar('','735')+hero+f'''
<div style="position: absolute; left: 40px; top: 298px"><h1 style="margin: 0; font-size: 168px; font-weight: 900; font-style: italic; line-height: .8; letter-spacing: -.01em">VICTORY</h1></div>
<p style="position: absolute; left: 40px; top: 482px; margin: 0; font-size: 24px; font-weight: 600; line-height: 1.2">Checkmate on move 17 with Rd8#. You beat [OPPONENT] as White.</p>
<div style="position: absolute; left: 40px; top: 522px; width: 1200px; height: 80px; display: flex; align-items: center; justify-content: space-between">{eq('+10','Finish a match')}{eq('+25','Win a match')}{eq('+50','First win of the day')}<div style="width: 2px; height: 64px; background: #4A4470"></div>{eq('+85','Earned this match')}{eq('735','Your crowns, up from 650',W)}</div>
<div style="position: absolute; left: 40px; top: 628px; width: 1200px; display: flex; gap: 16px"><a class="cta" href="Online.dc.html" style="{CT}; flex: 2; height: 76px; font-size: 40px">PLAY AGAIN</a><a class="lk" href="Matches.dc.html" style="{sb}; flex: 1">REVIEW MATCH</a><a class="lk" href="Home.dc.html" style="{sb}; flex: 1">HOME</a></div>''')
# ---------- Defeat: where resigning leads
dh=f'''<svg width="1280" height="396" viewBox="0 0 1280 396" role="img" aria-label="A black king stands over a fallen white king" style="position: absolute; left: 0; top: 108px"><rect width="1280" height="396" fill="#5E1030"/><path d="M0 0H560L440 396H0z" fill="#3A0A22"/><path d="M560 0h40L480 396h-60z" fill="{RED}"/>{big('q',980,40,4.4,'#3A0A22','#8C1A40','#5E1030')}{big('k',700,-20,4.8,'#14060F',RED,RED)}<g transform="translate(700 215) rotate(78)">{big('k',0,0,2,W,ICE,'#123A6B')}</g></svg>'''
pg('Defeat.dc.html','Defeat',bar('','660')+dh+f'''
<div style="position: absolute; left: 40px; top: 298px"><h1 style="margin: 0; font-size: 150px; font-weight: 900; font-style: italic; line-height: .8; letter-spacing: -.01em">DEFEAT</h1></div>
<p style="position: absolute; left: 40px; top: 440px; margin: 0; font-size: 24px; font-weight: 600">You resigned on move 13.</p>
<div style="position: absolute; left: 40px; top: 522px; width: 640px; height: 80px; display: flex; align-items: center; justify-content: space-between">{eq('+10','Finish a match')}<div style="width: 2px; height: 64px; background: #4A4470"></div>{eq('660','Your crowns, up from 650',W)}</div>
<div style="position: absolute; left: 40px; top: 628px; width: 1200px; display: flex; gap: 16px"><a class="cta" href="Online.dc.html" style="{CT}; flex: 2; height: 76px; font-size: 40px">PLAY AGAIN</a><a class="lk" href="Matches.dc.html" style="{sb}; flex: 1">REVIEW MATCH</a><a class="lk" href="Home.dc.html" style="{sb}; flex: 1">HOME</a></div>''')
