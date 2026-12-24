import json,math,re,random
s=open('dirs.py').read(); exec(s[:s.index("# ---------- B: cartoon")])
D0="class Component extends DCLogic {\nrenderVals() { return {}; }\n}"
CSS=f'''.opt:has(input:checked){{outline:3px solid {ICE};background:#16325A !important}}
a.nav:hover,a.lk:hover{{color:{ICE}}}
.cta:hover{{filter:brightness(1.12)}}'''
def pg(name,title,body,js=D0):
    page(name,title,'family=Saira+Condensed:ital,wght@0,500;0,600;0,700;0,800;0,900;1,900',(f'background: {N}; color: {W}',body),"'Saira Condensed', sans-serif",CSS)
    f='project/'+name; t=open(f).read(); assert D0 in t; open(f,'w').write(t.replace(D0,js))
GOLD='#FFC94A'
def crown(z=24): return f'<svg width="{z}" height="{z}" viewBox="0 0 24 24" aria-hidden="true" style="flex: none"><path d="M2 6l5 5 5-8 5 8 5-5-2 14H4z" fill="{GOLD}"/><path d="M4 20h16v3H4z" fill="#D9962B"/></svg>'
def lnk(t,h,on=False): return f'<a class="nav" href="{h}" style="height: 72px; display: flex; align-items: center; text-decoration: none; color: {W if on else "#B4AECF"}; font-size: 21px; font-weight: 700; letter-spacing: .04em; padding: 0 4px; box-shadow: {"inset 0 -4px 0 "+RED if on else "none"}">{t}</a>'
def bar(on,bal='650'): return win('#B4AECF','#080612')+f'''<div style="position: absolute; left: 0; top: 36px; width: 1280px; height: 72px; box-sizing: border-box; padding: 0 28px; background: {N}; display: flex; align-items: center; gap: 30px">
<span style="font-size: 30px; font-weight: 900; letter-spacing: .01em; margin-right: 20px">BETTER CHESS</span>
{lnk('HOME','Home.dc.html',on=='h')}{lnk('STORE','Store.dc.html',on=='s')}{lnk('COLLECTION','Collection.dc.html',on=='c')}{lnk('MATCHES','Matches.dc.html',on=='m')}
<a class="lk" href="Crowns.dc.html" aria-label="{bal} crowns, get more" style="margin-left: auto; height: 44px; box-sizing: border-box; padding: 0 14px; background: #1D1935; text-decoration: none; display: flex; align-items: center; gap: 8px; font-size: 21px; font-weight: 700">{crown()}{bal}<svg width="14" height="14" aria-hidden="true"><path d="M7 1v12M1 7h12" stroke="currentColor" stroke-width="2"/></svg></a>
<a class="lk" href="Settings.dc.html" aria-label="Settings" style="display: flex; align-items: center; justify-content: center; width: 44px; height: 44px; border: 0; background: transparent; color: #B4AECF"><svg width="22" height="22" viewBox="0 0 22 22" aria-hidden="true"><path d="M2 5h18M2 11h18M2 17h18" stroke="currentColor" stroke-width="2"/><path d="M7 2v6M15 8v6M9 14v6" stroke="currentColor" stroke-width="3"/></svg></a></div>'''
# Home: chosen screen with working links
a=A; i=a.index('<div style="position: absolute; left: 0; top: 36px; width: 1280px; height: 72px'); j=a.index('<h1')
hm=a[a.index('<svg width="1040"'):i]+a[j:]
import re as _r
hs=[('COMPUTER','Computer'),('FRIEND','Friend'),('ONLINE','Online'),('PLAY','Online')]; q=[0]
def tolink(m):
    h=hs[q[0]][1]; q[0]+=1
    return f'<a class="cta" href="{h}.dc.html" style="box-sizing: border-box; text-decoration: none; '+('justify-content: center; display: flex; align-items: center; ' if q[0]==4 else '')+_r.sub(r'^(?: aria-pressed="[a-z]+")? style="','',m.group(1))+'>'+m.group(2)+'</a>'
k=hm.index('<div style="position: absolute; left: 32px; top: 576px'); e=hm.index('</div>',k)
hm=hm[:k]+_r.sub(r'<button([^>]*)>(.*?)</button>',tolink,hm[k:e],flags=_r.S)+hm[e:]
hm=_r.sub(r'<button (style="margin-top: auto)([^>]*)>INVITE FRIEND</button>',r'<a class="lk" href="Friend.dc.html" \1; display: flex; align-items: center; justify-content: center; text-decoration: none\2>INVITE FRIEND</a>',hm)
pg('Home.dc.html','Home',bar('h')+hm)
# Loading
random.seed(11); sh2=''
for n in range(70):
    y=random.random()*600; cx=760-y*.27+random.gauss(0,80); r=random.uniform(4,24); t=random.uniform(0,6.28)
    sh2+='<polygon points="'+' '.join(f'{cx+r*k*math.cos(t+d):.0f},{y+r*k*math.sin(t+d):.0f}' for d,k in((0,1.5),(2.2,.6),(3.9,.8)))+f'" fill="{random.choice([W,W,ICE,RED])}"/>'
ry=''.join(f'<path d="M680 280L{680+1300*math.cos(t):.0f} {280+1300*math.sin(t):.0f}L{680+1300*math.cos(t+.07):.0f} {280+1300*math.sin(t+.07):.0f}z" fill="{W}" opacity=".07"/>' for t in [i*math.pi/11 for i in range(22)])
pg('Loading.dc.html','Loading',win('#B4AECF','#080612')+f'''<svg width="1280" height="560" viewBox="0 0 1280 560" role="img" aria-label="A black king and a white knight clash" style="position: absolute; left: 0; top: 36px"><rect width="1280" height="560" fill="#5E1030"/><path d="M760 0H1280V560H609z" fill="#123A6B"/>{ry}{big('q',-50,20,5,'#3A0A22','#8C1A40','#5E1030')}{big('r',900,40,5,'#0C2A52','#22609E','#123A6B')}{big('k',150,-20,6.4,'#14060F',RED,RED)}{big('n',650,0,6.4,W,ICE,'#123A6B')}<path d="M774 0H748L597 560H650z" fill="{W}"/>{sh2}</svg>
<div style="position: absolute; left: 0; top: 596px; width: 1280px; height: 124px; box-sizing: border-box; padding: 0 40px; background: {N}; display: flex; align-items: center; gap: 48px"><h1 style="margin: 0; font-size: 76px; font-weight: 900; font-style: italic; line-height: 1; white-space: nowrap">BETTER CHESS</h1>
<div style="flex: 1; display: flex; flex-direction: column; gap: 10px"><span style="font-size: 20px; font-weight: 600; color: #C9C4E0">Setting up the board</span><div role="progressbar" aria-label="Loading" aria-valuenow="62" aria-valuemin="0" aria-valuemax="100" style="height: 14px; background: #2A2545"><div style="width: 62%; height: 14px; background: {RED}"></div></div></div></div>''')
# Welcome
def lv(c,t,d,bg,f,rim,ch=''): return f'''<label class="opt" style="width: 384px; height: 372px; background: #17142B; cursor: pointer; display: flex; flex-direction: column"><svg width="384" height="248" viewBox="0 0 384 248" aria-hidden="true"><rect width="384" height="248" fill="{bg}"/><path d="M250 0H384V248H190z" fill="{W}" opacity=".07"/>{big(c,42,2,3,f,rim,bg)}</svg>
<span style="flex: 1; display: flex; align-items: center; gap: 16px; padding: 0 22px"><input type="radio" name="level" {ch} style="width: 24px; height: 24px; margin: 0; accent-color: {ICE}"><span style="display: flex; flex-direction: column"><span style="font-size: 29px; font-weight: 800; line-height: 1.15">{t}</span><span style="font-size: 18px; font-weight: 500; color: #C9C4E0">{d}</span></span></span></label>'''
CT=f"background: {RED}; color: #1A0209; font-weight: 900; font-style: italic; text-decoration: none; display: flex; align-items: center; justify-content: center; border: 0"
pg('Welcome.dc.html','Welcome',win('#B4AECF','#080612')+f'''<div style="position: absolute; left: 40px; top: 36px; width: 1200px; height: 684px; box-sizing: border-box; padding: 34px 0 36px; display: flex; flex-direction: column; justify-content: space-between">
<div><p style="margin: 0; font-size: 21px; font-weight: 600; color: #C9C4E0">Welcome, [STEAM NAME]</p><h1 style="margin: 0; font-size: 68px; font-weight: 900; font-style: italic; line-height: 1.05">HOW WELL DO YOU PLAY?</h1></div>
<div style="display: flex; gap: 24px">{lv('p',"I'M NEW",'Learn the pieces as you play','#5E1030','#14060F',RED)}{lv('n','I KNOW THE RULES','Start against an easy rival','#123A6B',W,ICE,'defaultChecked="{{ true }}"')}{lv('q','I PLAY OFTEN','Start against a tough rival','#5E1030','#14060F',RED)}</div>
<div style="display: flex; justify-content: space-between; align-items: center"><span style="font-size: 18px; font-weight: 500; color: #C9C4E0">You can change this later in Settings.</span><a class="cta" href="Home.dc.html" style="{CT}; width: 300px; height: 76px; font-size: 40px">CONTINUE</a></div></div>''')
# Store
Q=66
def sboard():
    o=f'<svg width="528" height="528" viewBox="0 0 528 528" role="img" aria-label="Preview of the selected item on the board" style="display: block; flex: none">'
    for y in range(8):
        for x in range(8): o+=f'<rect x="{x*Q}" y="{y*Q}" width="{Q}" height="{Q}" fill="{{{{{"ds" if (x+y)%2 else "ls"}}}}}"/>'
    k=Q/72; ray=''.join(f'<path d="M{252+47*math.cos(t-.05):.0f} {252+47*math.sin(t-.05):.0f}L{252+r*math.cos(t):.0f} {252+r*math.sin(t):.0f}L{252+47*math.cos(t+.05):.0f} {252+47*math.sin(t+.05):.0f}z"/>' for i in range(16) for t,r in [(i*math.pi/8+.2,84 if i%2 else 64)])+'<path d="M180 396L238 262L270 276z" opacity=".7"/>'
    ice=''.join(f'<path transform="translate({x} {y}) rotate({r}) scale({z})" d="M0-22L9 0L0 22L-9 0z"/>' for x,y,r,z in [(202,206,-45,1),(252,192,0,.8),(304,204,45,1.1),(314,256,90,.8),(300,306,-45,.9),(236,312,10,.8),(198,268,90,.7),(214,336,25,.8),(192,372,25,.55)])
    ink=''.join(f'<circle cx="{x}" cy="{y}" r="{r}"/>' for x,y,r in [(252,252,50),(206,214,13),(300,206,9),(316,262,12),(286,306,15),(226,306,17),(212,336,11),(198,364,8),(188,384,5),(190,250,6),(258,190,7)])
    o+=f'<g transform="scale({k:.4f})" fill="{{{{fx}}}}"><rect x="144" y="360" width="72" height="72" opacity=".45"/><rect x="216" y="216" width="72" height="72"/>'+''.join(f'<sc-if value="{{{{{n}}}}}" hint-placeholder-val="{{{{ {v} }}}}"><g>{m}</g></sc-if>' for n,v,m in [('isRay','false',ray),('isIce','true',ice),('isInk','false',ink)])+f'<rect x="288" y="72" width="72" height="72" fill="{RED}"/></g>'
    for y,row in enumerate('rn1q1bnr/ppp1kB1p/3p2p1/3NN3/4P3/8/PPPP1PPP/R1BbK2R'.split('/')):
        x=0
        for c in row:
            if c.isdigit(): x+=int(c); continue
            w=c.isupper(); o+=f'<g transform="translate({x*Q-1} {y*Q-1}) scale(.68)" fill="{{{{{"wp" if w else "bp"}}}}}" stroke="{"#10132B" if w else "#D9DDF5"}" stroke-width="2.6" stroke-linejoin="round">{sh(c.lower(),"#10132B" if w else "#D9DDF5")}</g>'; x+=1
    return o+'</svg>'
burst=''.join(f'<path d="M{100+30*math.cos(t-.12):.0f} {75+30*math.sin(t-.12):.0f}L{100+(66 if i%2 else 48)*math.cos(t):.0f} {75+(66 if i%2 else 48)*math.sin(t):.0f}L{100+30*math.cos(t+.12):.0f} {75+30*math.sin(t+.12):.0f}z"/>' for i in range(14) for t in [i*math.pi/7])
icT=''.join(f'<path transform="translate({98+d*math.cos(t):.0f} {75+d*math.sin(t):.0f}) rotate({math.degrees(t)+90:.0f}) scale({z})" d="M0-26L10 0L0 26L-10 0z"/>' for i in range(8) for t in [i*math.pi/4+.2] for d,z in [(46,1) if i%2 else (34,.75)])
ikT=''.join(f'<circle cx="{x}" cy="{y}" r="{q}"/>' for x,y,q in [(98,75,34),(66,54,14),(134,58,17),(126,102,19),(72,104,15),(152,84,7),(48,78,8),(98,32,8),(150,38,5),(50,118,6),(108,126,6)])
thumb=f'''<svg width="196" height="150" viewBox="0 0 196 150" aria-hidden="true" style="display: block"><rect width="196" height="150" fill="{{{{i.c2}}}}"/>
<sc-if value="{{{{i.fx}}}}" hint-placeholder-val="{{{{ true }}}}"><g fill="{{{{i.c1}}}}"><circle cx="100" cy="75" r="22"/>{burst}</g></sc-if>
<sc-if value="{{{{i.ic}}}}" hint-placeholder-val="{{{{ false }}}}"><g fill="{{{{i.c1}}}}">{icT}</g></sc-if>
<sc-if value="{{{{i.ik}}}}" hint-placeholder-val="{{{{ false }}}}"><g fill="{{{{i.c1}}}}">{ikT}</g></sc-if>
<sc-if value="{{{{i.pc}}}}" hint-placeholder-val="{{{{ false }}}}"><g><path d="M98 0h98v150H98z" fill="{{{{i.c1}}}}"/><g transform="translate(-2 26)" fill="{{{{i.c1}}}}">{sh('k','none')}</g><g transform="translate(98 26)" fill="{{{{i.c2}}}}">{sh('q','none')}</g></g></sc-if>
<sc-if value="{{{{i.bd}}}}" hint-placeholder-val="{{{{ false }}}}"><path fill="{{{{i.c1}}}}" d="{''.join(f'M{x*49} {y*50}h49v50h-49z' for x in range(4) for y in range(3) if (x+y)%2==0)}"/></sc-if></svg>'''
store=bar('s','{{bal}}')+f'''<div style="position: absolute; left: 40px; top: 132px; width: 628px; height: 552px; display: flex; flex-direction: column; justify-content: space-between">
<h1 style="margin: 0; font-size: 76px; font-weight: 900; font-style: italic; line-height: .95">STORE</h1>
<div style="display: flex; gap: 28px; border-bottom: 2px solid #2A2545"><sc-for list="{{{{tabs}}}}" as="t" hint-placeholder-count="3"><button onClick="{{{{t.go}}}}" aria-pressed="{{{{t.on}}}}" style="height: 48px; padding: 0 4px; border: 0; background: transparent; font-size: 23px; font-weight: 700; color: {{{{t.color}}}}; box-shadow: {{{{t.line}}}}">{{{{t.name}}}}</button></sc-for></div>
<div style="display: flex; gap: 20px"><sc-for list="{{{{items}}}}" as="i" hint-placeholder-count="3"><button onClick="{{{{i.pick}}}}" aria-pressed="{{{{i.on}}}}" style="width: 196px; height: 244px; padding: 0; border: 0; background: #17142B; color: {W}; text-align: left; outline: {{{{i.ring}}}}">{thumb}<span style="display: flex; flex-direction: column; gap: 4px; height: 94px; box-sizing: border-box; padding: 14px 16px"><span style="font-size: 25px; font-weight: 800; line-height: 1.1">{{{{i.name}}}}</span><span style="display: flex; align-items: center; gap: 7px; font-size: 19px; font-weight: 600; color: {{{{i.tone}}}}"><sc-if value="{{{{i.sale}}}}" hint-placeholder-val="{{{{ true }}}}">{crown(18)}</sc-if>{{{{i.tag}}}}</span></span></button></sc-for></div>
<sc-if value="{{{{isShort}}}}" hint-placeholder-val="{{{{ false }}}}"><a class="cta" href="Crowns.dc.html" style="{CT}; background: {GOLD}; height: 80px; font-size: 36px">{{{{cta}}}}</a></sc-if>
<sc-if value="{{{{canAct}}}}" hint-placeholder-val="{{{{ true }}}}"><button onClick="{{{{act}}}}" disabled="{{{{off}}}}" style="width: 100%; height: 80px; border: 0; background: {{{{ctaBg}}}}; color: {{{{ctaFg}}}}; font-size: 40px; font-weight: 900; font-style: italic">{{{{cta}}}}</button></sc-if></div>
<div style="position: absolute; left: 712px; top: 144px">{sboard()}</div>'''
g=open('gen.py').read(); k=g.index('js=r"""')+7; js=g[k:g.index('""")',k)]
for x,y in [("['Kıvılcım', 0, '#F5AE3D', '#8A5A12'], ['Buz kırığı', 400, '#D6F3FF', '#5FA9C9'], ['Mürekkep', 900, '#4B2A6B', '#24123A']","['Spark', 0, '#FFC94A', '#5E1030'], ['Ice Shatter', 400, '#BFEFFF', '#123A6B'], ['Ink Splash', 900, '#A45CFF', '#22103D']"),
("['Fildişi', 0, '#F1EBDD', '#0B1A1C'], ['Bakır', 500, '#F0A277', '#4A1F14'], ['Yeşim', 800, '#C5E8B0', '#123A2A']","['Classic', 0, '#F4F2FF', '#14060F'], ['Copper', 500, '#F5A67A', '#4A1F14'], ['Jade', 800, '#B9EBB0', '#0F3B2A']"),
("['Derin su', 0, '#7FA6A0', '#2C5A5C'], ['Ceviz', 300, '#D0A878', '#7A4B2C'], ['Gece', 700, '#8C93B8', '#3A4070']","['Midnight', 0, '#7C8CC4', '#2B3768'], ['Walnut', 300, '#D0A878', '#7A4B2C'], ['Crimson', 700, '#D98A9A', '#6B1A34']"),
("'Efektler'","'EFFECTS'"),("'Taşlar'","'PIECES'"),("'Tahtalar'","'BOARDS'"),
("x[1] + ' akçe'","String(x[1])"),("'Sende var'","'Owned'"),("cta: used ? 'Kullanılıyor' : owned ? 'Kullan' : short > 0 ? short + ' akçe eksik, akçe al' : it[1] + ' akçeye al'","cta: used ? 'EQUIPPED' : owned ? 'EQUIP' : short > 0 ? 'GET ' + short + ' MORE CROWNS' : 'BUY FOR ' + it[1] + ' CROWNS'"),("'Kullanılıyor'","'Equipped'"),
("i === k ? 'inset 0 0 0 2px #F5AE3D' : 'none'","i === k ? '3px solid #6FD8FF' : 'none', fx: S.tab === 'efekt' && i === 0, ic: S.tab === 'efekt' && i === 1, ik: S.tab === 'efekt' && i === 2, pc: S.tab === 'tas', bd: S.tab === 'tahta', sale: !S.own[S.tab + i]"),
("t === S.tab ? '#F5AE3D' : '#A9BDBB'","t === S.tab ? '#F4F2FF' : '#B4AECF'"),("inset 0 -3px 0 #F5AE3D","inset 0 -4px 0 #FF3B57"),("? '#A9BDBB' : '#F5AE3D',\n      pick","? '#B4AECF' : '#FFC94A',\n      pick"),
("off ? '#17363A' : '#F5AE3D', ctaFg: off ? '#A9BDBB' : '#10282B'","off ? '#1D1935' : '#FF3B57', ctaFg: off ? '#B4AECF' : '#1A0209'")]:
    assert x in js,x; js=js.replace(x,y)
js=js.replace('efekt','effect').replace("tahta","board").replace("'tas'","'piece'").replace("tas:","piece:").replace("tas0","piece0").replace(".tas",".piece")
assert js.count('board0: true')==1; js=js.replace('board0: true','board0: true, board1: true')
pg('Store.dc.html','Store',store,"class Component extends DCLogic {\n"+js+"\n}")
# Crowns
def er(t,n): return f'<div style="display: flex; justify-content: space-between; align-items: center; height: 72px; border-bottom: 2px solid #2A2545; font-size: 24px; font-weight: 600"><span>{t}</span><span style="display: flex; align-items: center; gap: 8px; font-weight: 800; color: {GOLD}">{crown()}+{n}</span></div>'
def pk(n,cs,bg,ch=''):
    pics=''.join(f'<g transform="translate({x} {y}) scale({z})" fill="{GOLD}"><path d="M2 6l5 5 5-8 5 8 5-5-2 14H4z"/><path d="M4 20h16v3H4z" fill="#D9962B"/></g>' for x,y,z in cs)
    return f'''<label class="opt" style="width: 226px; height: 296px; background: #17142B; cursor: pointer; display: flex; flex-direction: column"><svg width="226" height="184" viewBox="0 6 226 184" aria-hidden="true"><rect width="226" height="210" fill="{bg}"/><path d="M150 0H226V210H94z" fill="{W}" opacity=".07"/>{pics}</svg><span style="flex: 1; display: flex; align-items: center; justify-content: space-between; padding: 0 20px"><span style="display: flex; flex-direction: column"><span style="font-size: 42px; font-weight: 900; line-height: 1">{n}</span><span style="font-size: 20px; font-weight: 600; color: #C9C4E0">[PRICE]</span></span><input type="radio" name="pack" aria-label="{n} crowns" {ch} style="width: 24px; height: 24px; margin: 0; accent-color: {ICE}"></span></label>'''
h2=f"margin: 0; font-size: 24px; font-weight: 700; color: #C9C4E0"
pg('Crowns.dc.html','Get crowns',bar('s')+f'''<div style="position: absolute; left: 40px; top: 132px; width: 1200px; height: 552px; display: flex; flex-direction: column; justify-content: space-between">
<h1 style="margin: 0; font-size: 76px; font-weight: 900; font-style: italic; line-height: .95">GET CROWNS</h1>
<div style="display: flex; justify-content: space-between"><div style="width: 400px"><h2 style="{h2}">EARN BY PLAYING</h2>{er('Finish a match',10)}{er('Win a match',25)}{er('First win of the day',50)}</div>
<div style="width: 726px; display: flex; flex-direction: column; gap: 14px"><h2 style="{h2}">BUY A PACK</h2><div style="display: flex; gap: 24px">{pk('500',[(65,55,4)],'#5E1030')}{pk('1,200',[(24,84,3.4),(116,84,3.4),(64,24,4)],'#123A6B','defaultChecked="{{ true }}"')}{pk('2,600',[(14,112,2.9),(80,112,2.9),(146,112,2.9),(42,58,3),(114,58,3),(72,4,3.4)],'#5E1030')}</div></div></div>
<div style="display: flex; justify-content: space-between; align-items: center"><a class="lk" href="Store.dc.html" style="height: 48px; display: flex; align-items: center; gap: 10px; text-decoration: none; font-size: 21px; font-weight: 700"><svg width="10" height="16" aria-hidden="true"><path d="M8 2L2 8l6 6" stroke="currentColor" stroke-width="2.5" fill="none"/></svg>BACK TO STORE</a><button class="cta" style="{CT}; width: 726px; height: 80px; font-size: 40px">BUY WITH STEAM</button></div></div>''')
j=json.load(open('project/canvas.json'))
j['pages']=[{"id":"arena","name":"Karanlık arena"}]+[p for p in j['pages'] if p['id']!='arena']
for i,(f,t) in enumerate([('Loading','1. Loading'),('Welcome','2. Welcome (yalnızca ilk açılışta)'),('Home','3. Home'),('Store','4. Store'),('Crowns','5. Get crowns'),('Computer','6. Computer'),('Friend','7. Friend'),('Online','8. Online'),('Match','9. Match'),('Result','10. Victory'),('Defeat','11. Defeat'),('Collection','12. Collection'),('Matches','13. Matches'),('Settings','14. Settings')]):
    e=dict(x=i%5*1360,y=i//5*840,w=1280,h=720,title=t,page='arena')
    if f!='Loading': e['is_interactive']=True
    j['boards'][f+'.dc.html']=e
    if f+'.dc.html' not in j['order']: j['order'].append(f+'.dc.html')
j['launch']={"view":"canvas","page":"arena"}
json.dump(j,open('project/canvas.json','w'),ensure_ascii=False)
