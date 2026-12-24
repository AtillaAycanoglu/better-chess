import json,math,re,random,subprocess,os
src=open('gen.py').read(); exec(src[src.index("P={"):src.index("def piece")])
BASE='<rect x="26" y="76" width="48" height="11" rx="2"/>'
def sh(c,cut): return P[c].replace('CUT',cut)+BASE
def page(name,title,fonts,body,font,css):
    open(f'project/{name}','w').write(f'''<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title}</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?{fonts}&display=swap">
<style>
body{{margin:0}}
a{{color:inherit}}a:hover{{color:inherit}}
button{{font-family:inherit;cursor:pointer}}
button:hover{{filter:brightness(1.12)}}
{css}
</style>
</helmet>
<div style="position: relative; width: 1280px; height: 720px; overflow: hidden; font-family: {font}; {body[0]}">
{body[1]}
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{{"$preview":{{"width":1280,"height":720}}}}'>
class Component extends DCLogic {{
renderVals() {{ return {{}}; }}
}}
</script>
</body>
</html>''')
def win(col,bg):
    b=f"width: 46px; height: 36px; border: 0; background: transparent; color: {col}; display: flex; align-items: center; justify-content: center"
    return f'''<div style="position: absolute; left: 0; top: 0; width: 1280px; height: 36px; background: {bg}; color: {col}; display: flex; justify-content: flex-end">
<button aria-label="Minimize" style="{b}"><svg width="14" height="14" aria-hidden="true"><path d="M1 7h12" stroke="currentColor" stroke-width="2"/></svg></button><button aria-label="Close" style="{b}"><svg width="14" height="14" aria-hidden="true"><path d="M2 2l10 10M12 2L2 12" stroke="currentColor" stroke-width="2"/></svg></button></div>'''
def coin(a,b,s=24): return f'<svg width="{s}" height="{s}" viewBox="0 0 22 22" aria-hidden="true" style="flex: none"><circle cx="11" cy="11" r="10" fill="{a}"/><path d="M11 5l6 6-6 6-6-6z" fill="{b}"/></svg>'

# ---------- A: dark arena
random.seed(4)
N,ICE,RED,W="#0D0B1A","#6FD8FF","#FF3B57","#F4F2FF"
shards=''
for i in range(46):
    t=random.random(); y=t*600; cx=640-y*.27+random.gauss(0,60); r=random.uniform(4,20); a=random.uniform(0,6.28)
    pts=' '.join(f'{cx+r*k*math.cos(a+d):.0f},{y+r*k*math.sin(a+d):.0f}' for d,k in((0,1.5),(2.2,.6),(3.9,.8)))
    shards+=f'<polygon points="{pts}" fill="{random.choice([W,W,ICE,RED])}"/>'
def big(c,x,y,k,fill,rim,cut,flip=1):
    s=sh(c,cut)
    return f'<g transform="translate({x} {y}) scale({k*flip} {k})"><g fill="{rim}" transform="translate(-1.8 -1)">{s}</g><g fill="{fill}">{s}</g></g>'
rays=''.join(f'<path d="M560 250L{560+1100*math.cos(a):.0f} {250+1100*math.sin(a):.0f}L{560+1100*math.cos(a+.07):.0f} {250+1100*math.sin(a+.07):.0f}z" fill="{W}" opacity=".07"/>' for a in [i*math.pi/11 for i in range(22)])
art=f'''<svg width="1040" height="612" viewBox="0 0 1040 612" role="img" aria-label="A black king and a white knight clash" style="position: absolute; left: 0; top: 108px">
<rect width="1040" height="612" fill="#5E1030"/><path d="M640 0H1040V612H475z" fill="#123A6B"/>{rays}
{big('q',-60,40,4.6,'#3A0A22','#8C1A40','#5E1030')}{big('r',700,60,4.4,'#0C2A52','#22609E','#123A6B')}
{big('k',120,-10,5.6,'#14060F',RED,RED)}{big('n',500,20,5.4,W,ICE,'#123A6B')}
<path d="M652 0L632 0L455 612L500 612z" fill="{W}"/><g>{shards}</g>
<path d="M0 450H1040V612H0z" fill="{N}"/></svg>'''
def ic(c,f,cut,s=52): return f'<svg width="{s}" height="{s}" viewBox="14 6 72 84" aria-hidden="true" style="flex: none" fill="{f}">{sh(c,cut)}</svg>'
def nav(t,on=False): return f'<button style="height: 72px; border: 0; background: transparent; color: {W if on else "#B4AECF"}; font-size: 21px; font-weight: 700; letter-spacing: .04em; padding: 0 4px; box-shadow: {"inset 0 -4px 0 "+RED if on else "none"}">{t}</button>'
def cardA(c,t,d,on=False): return f'<button aria-pressed="{str(on).lower()}" style="flex: 1; height: 104px; display: flex; align-items: center; gap: 14px; padding: 0 18px; text-align: left; border: 2px solid {ICE if on else "#3A3558"}; background: {"#16325A" if on else "#17142B"}; color: {W}">{ic(c,ICE if on else "#B4AECF","#17142B")}<span style="display: flex; flex-direction: column"><span style="font-size: 26px; font-weight: 800; line-height: 1.1">{t}</span><span style="font-size: 16px; font-weight: 500; color: #C9C4E0">{d}</span></span></button>'
def fr(s,c): return f'<div style="display: flex; align-items: center; gap: 12px; height: 56px"><span style="width: 36px; height: 36px; background: #2A2545; display: flex; align-items: center; justify-content: center">{ic("p","#B4AECF","#000",26)}</span><span style="display: flex; flex-direction: column; font-size: 17px; font-weight: 600; line-height: 1.25">[FRIEND]<span style="font-size: 15px; font-weight: 500; color: {c}">{s}</span></span></div>'
A=win('#B4AECF','#080612')+art+f'''<div style="position: absolute; left: 0; top: 36px; width: 1280px; height: 72px; box-sizing: border-box; padding: 0 28px; background: {N}; display: flex; align-items: center; gap: 30px">
<span style="font-size: 30px; font-weight: 900; letter-spacing: .01em; margin-right: 20px">BETTER CHESS</span>
{nav('HOME',True)}{nav('STORE')}{nav('COLLECTION')}{nav('MATCHES')}
<span style="margin-left: auto; display: flex; align-items: center; gap: 8px; font-size: 21px; font-weight: 700">{coin('#FFC94A',N)}650</span>
<button aria-label="Settings" style="width: 44px; height: 44px; border: 0; background: transparent; color: #B4AECF"><svg width="22" height="22" viewBox="0 0 22 22" aria-hidden="true"><path d="M2 5h18M2 11h18M2 17h18" stroke="currentColor" stroke-width="2"/><path d="M7 2v6M15 8v6M9 14v6" stroke="currentColor" stroke-width="3"/></svg></button></div>
<h1 style="position: absolute; left: 32px; top: 462px; margin: 0; font-size: 84px; font-weight: 900; line-height: .9; font-style: italic">YOUR MOVE</h1>
<div style="position: absolute; left: 32px; top: 576px; width: 976px; display: flex; gap: 12px">{cardA('r','COMPUTER','Pick a level')}{cardA('b','FRIEND','Invite on Steam')}{cardA('n','ONLINE','Find an opponent',True)}
<button style="width: 220px; height: 104px; border: 0; background: {RED}; color: #1A0209; font-size: 52px; font-weight: 900; font-style: italic">PLAY</button></div>
<div style="position: absolute; left: 1040px; top: 108px; width: 240px; height: 612px; box-sizing: border-box; padding: 22px 20px; background: #110E20; display: flex; flex-direction: column; gap: 6px">
<span style="font-size: 20px; font-weight: 700; color: {W}">[STEAM NAME]</span><span style="font-size: 16px; color: #B4AECF; margin-bottom: 14px">Online</span>
<span style="font-size: 17px; font-weight: 700; color: #B4AECF">FRIENDS</span>{fr('In a match',ICE)}{fr('Online','#8EE6A8')}{fr('Online','#8EE6A8')}{fr('Offline','#9A94B8')}
<button style="margin-top: auto; height: 48px; border: 2px solid #3A3558; background: transparent; color: {W}; font-size: 18px; font-weight: 700">INVITE FRIEND</button></div>'''
page('YonA.dc.html','Direction A, dark arena','family=Saira+Condensed:ital,wght@0,500;0,600;0,700;0,800;0,900;1,900',(f'background: {N}; color: {W}',A),"'Saira Condensed', sans-serif",'')

# ---------- B: cartoon
SKY,OUT,CR,TOM,SUN="#4DB5EE","#1E2347","#FFF6E0","#F2503B","#FFC933"
def toon(c,x,y,k,fill,ex,ey,look=2,flip=1,mouth=True):
    s=sh(c,'none')
    if c=='n': s=re.sub(r'<circle[^>]*fill="none"/>','',s)
    if c=='b': s=s.replace('stroke="none"',f'stroke="{OUT}"')
    e=''.join(f'<circle cx="{ex+d}" cy="{ey}" r="5" fill="#fff" stroke="{OUT}" stroke-width="1.6"/><circle cx="{ex+d+look}" cy="{ey+.5}" r="2.3" fill="{OUT}" stroke="none"/>' for d in ((-6,6) if c!='n' else (0,)))
    m=f'<path d="M{ex-4} {ey+9}q4 4 8 0" fill="none" stroke="{OUT}" stroke-width="2" stroke-linecap="round"/>' if mouth else ''
    return f'<g transform="translate({x+(100*k if flip<0 else 0)} {y}) scale({k*flip} {k})" fill="{fill}" stroke="{OUT}" stroke-width="3.4" stroke-linejoin="round">{s}{e}{m}</g>'
fl=''
for r in range(2):
    ys=(300+r*50,350+r*50)
    for i in range(-2,18):
        x0,x1=[640+(i*96-640+0)*(1+.16*(r+q)) for q in (0,1)]; w0,w1=[96*(1+.16*(r+q)) for q in (0,1)]
        fl+=f'<path d="M{x0:.0f} {ys[0]}h{w0:.0f}L{x1+w1:.0f} {ys[1]}h{-w1:.0f}z" fill="{CR if (i+r)%2 else "#F59A3E"}"/>'
cl=lambda x,y,k:f'<g transform="translate({x} {y}) scale({k})" fill="#fff"><circle cx="30" cy="30" r="24"/><circle cx="64" cy="20" r="30"/><circle cx="100" cy="32" r="22"/><rect x="10" y="30" width="108" height="24" rx="12"/></g>'
scene=f'''<svg width="1280" height="420" viewBox="0 0 1280 400" preserveAspectRatio="none" role="img" aria-label="Cartoon chess pieces on a board" style="position: absolute; left: 0; top: 36px"><rect width="1280" height="400" fill="{SKY}"/>{cl(350,190,.7)}{cl(1090,110,1.1)}{cl(600,70,.6)}{fl}
{toon('r',500,150,1.9,'#8B6BE8',50,48)}{toon('q',640,70,2.7,TOM,50,58,-2)}{toon('b',1090,125,2.1,'#3CC48A',50,44,-2)}{toon('k',870,55,2.9,CR,50,46,-2)}{toon('p',800,205,1.55,SUN,50,34,2)}{toon('n',400,190,1.8,SUN,54,33,2,-1,False)}{toon('p',1040,222,1.4,'#FF9FC0',50,34,-2)}</svg>'''
def tile(c,t,d,bg,k=None): return f'<button style="flex: 1; height: 150px; border: 4px solid {OUT}; border-radius: 22px; background: {bg}; color: {OUT}; box-shadow: 0 7px 0 {OUT}; display: flex; align-items: center; gap: 14px; padding: 0 18px; text-align: left"><svg width="86" height="96" viewBox="14 4 72 88" aria-hidden="true" style="flex: none">{toon(c,0,0,1,CR,54 if c=="n" else 50,{"r":48,"p":34,"n":33}[c],2,-1 if c=="n" else 1,c!="n")}</svg><span style="display: flex; flex-direction: column; gap: 2px"><span style="font-family: \'Lilita One\', sans-serif; font-size: 30px; line-height: 1">{t}</span><span style="font-size: 17px; font-weight: 800">{d}</span></span></button>'
pill=f"height: 48px; border: 3px solid {OUT}; border-radius: 24px; background: {CR}; color: {OUT}; font-size: 18px; font-weight: 800; padding: 0 20px; display: flex; align-items: center; gap: 8px"
B=scene+win(CR,OUT)+f'''<div style="position: absolute; left: 32px; top: 56px; width: 1216px; display: flex; gap: 12px"><button style="{pill}">Store</button><button style="{pill}">Collection</button><button style="{pill}">Matches</button><button style="{pill}">Settings</button><span style="{pill}; box-sizing: border-box; margin-left: auto">{coin(SUN,OUT)}650</span><span style="{pill}; box-sizing: border-box">[STEAM NAME]</span></div>
<h1 style="position: absolute; left: 32px; top: 134px; margin: 0; font-family: 'Lilita One', sans-serif; font-weight: 400; font-size: 100px; line-height: .9; color: {OUT}">Better<br>Chess</h1>
<div style="position: absolute; left: 0; top: 440px; width: 1280px; height: 280px; box-sizing: border-box; border-top: 5px solid {OUT}; background: {CR}; padding: 0 32px; display: flex; align-items: center; gap: 18px">
<button style="width: 300px; height: 190px; border: 4px solid {OUT}; border-radius: 28px; background: {TOM}; color: {OUT}; box-shadow: 0 9px 0 {OUT}; font-family: 'Lilita One', sans-serif; font-size: 84px">Play!</button>
{tile('r','Computer','Pick a level','#B9A5F5')}{tile('p','Friend','Invite on Steam','#FFD75E')}{tile('n','Online','Find a rival','#7FDDB0')}</div>'''
page('YonB.dc.html','Direction B, cartoon','family=Lilita+One&family=Nunito:wght@700;800',(f'background: {CR}; color: {OUT}',B),"Nunito, sans-serif",'')

# ---------- C: pixel
INK,PLUM,CLAY,SAND,MOSS,PALE="#1B1628","#4A2B55","#C2543A","#F0B94F","#3F7A66","#F6E9C6"
js='''const {chromium}=require('playwright');(async()=>{const b=await chromium.launch();const p=await b.newPage();const S=JSON.parse(process.argv[2]);const o={};
for(const k in S){o[k]=await p.evaluate(async([s])=>{const i=new Image();i.src='data:image/svg+xml,'+encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="2 0 96 96">'+s+'</svg>');await i.decode();const c=document.createElement('canvas');c.width=c.height=24;const x=c.getContext('2d');x.drawImage(i,0,0);const d=x.getImageData(0,0,24,24).data;const g=[];for(let y=0;y<24;y++){let r='';for(let q=0;q<24;q++)r+=d[(y*24+q)*4+3]>120?(d[(y*24+q)*4]>200?'E':'X'):'.';g.push(r)}return g},[S[k]])}
console.log(JSON.stringify(o));await b.close()})()'''
open('/tmp/r.js','w').write(js)
G=json.loads(subprocess.check_output(['node','/tmp/r.js',json.dumps({c:sh(c,'#fff') for c in P})]))
G['n'][8]=G['n'][8][:9]+'EE'+G['n'][8][11:]; G['n'][9]=G['n'][9][:9]+'EE'+G['n'][9][11:]
def spr(c,x,y,k,pal,flip=False):
    base,hi,lo,out=pal; g=[r[::-1] if flip else r for r in G[c]]
    at=lambda i,j:0<=i<24 and 0<=j<24 and g[i][j]!='.'
    rows={}
    for i in range(-1,25):
        for j in range(-1,25):
            if at(i,j): col=out if g[i][j]=='E' else hi if not at(i,j-1) or not at(i-1,j) else lo if not at(i,j+1) or not at(i,j+2) else base
            elif any(at(i+a,j+b) for a,b in((0,1),(1,0),(0,-1),(-1,0))): col=out
            else: continue
            rows.setdefault(col,[]).append((i,j))
    o=''
    for col,cs in rows.items():
        d='';cs=sorted(cs);n=0
        while n<len(cs):
            i,j=cs[n];m=1
            while n+m<len(cs) and cs[n+m]==(i,j+m): m+=1
            d+=f'M{x+j*k} {y+i*k}h{m*k}v{k}h{-m*k}z'; n+=m
        o+=f'<path d="{d}" fill="{col}"/>'
    return o
WH=(PALE,"#FFFFFF","#C9A77A",INK); BL=("#7A3F78","#B0669C",PLUM,INK); GD=(SAND,"#FFE39A",CLAY,INK)
px=lambda x,y,w,h,c:f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{c}"/>'
random.seed(9); T=64
sc=px(0,0,1280,684,INK)
for y in range(0,320,40):
    for x in range(-40 if (y//40)%2 else 0,1280,80): sc+=px(x+4,y+4,72,32,'#2A2140' if random.random()<.8 else '#352849')
for r in range(6):
    for i in range(20): sc+=px(i*T,300+r*T,T,T,'#8C5A6B' if (i+r)%2 else '#5B3A5E')
    sc+=px(0,300+r*T,1280,4,'#3B2547')
for tx in (560,1200):
    sc+=px(tx,170,16,56,'#6B4030')+px(tx-8,154,32,16,'#8F5A3C')+px(tx-8,122,32,32,CLAY)+px(tx,106,16,40,SAND)+px(tx+4,126,8,20,PALE)
sc+=''.join(px(560+88+a,240+b,w,h,c) for a,b,w,h,c in [])
# slash effect
for y in range(150,612,8):
    xs=[x for x in range(800,1000,8) if (x-800)**2+(y-380)**2<200**2 and (x-752)**2+(y-380)**2>205**2]
    if xs: sc+=px(xs[0],y,xs[-1]-xs[0]+8,8,SAND)+px(xs[-1]-(8 if len(xs)>2 else 0),y,16 if len(xs)>2 else 8,8,'#FFFFFF')
shadow=lambda x,y,w:px(x,y,w,12,'#2C1B38')
sc+=shadow(690,472,190)+spr('n',660,250,10,WH,True)+shadow(1010,472,190)+spr('k',980,250,10,BL)
for q in range(30):
    a=random.uniform(-.9,.9);d=random.uniform(40,170);s=random.choice([8,8,16]); sc+=px(int((985+d*math.cos(a))//8*8),int((370-d*math.sin(a))//8*8),s,s,random.choice([SAND,PALE,CLAY]))
sc+=spr('p',560,200,5,WH)+spr('r',1150,190,5,BL)
CL='clip-path: polygon(0 8px,8px 8px,8px 0,calc(100% - 8px) 0,calc(100% - 8px) 8px,100% 8px,100% calc(100% - 8px),calc(100% - 8px) calc(100% - 8px),calc(100% - 8px) 100%,8px 100%,8px calc(100% - 8px),0 calc(100% - 8px))'
def m(c,t,d,on=False): return f'<button aria-pressed="{str(on).lower()}" style="width: 440px; height: 76px; border: 0; {CL}; background: {PALE if on else "#33264A"}; color: {INK if on else PALE}; display: flex; align-items: center; gap: 14px; padding: 0 20px; text-align: left"><svg width="52" height="52" viewBox="-1 -1 26 26" shape-rendering="crispEdges" aria-hidden="true" style="flex: none">{spr(c,0,0,1,GD)}</svg><span style="font-size: 28px; font-weight: 600; flex: 1">{t}</span><span style="font-size: 18px; color: {"#5B3A5E" if on else "#D3BFD6"}">{d}</span></button>'
bt=f"height: 48px; border: 0; {CL}; background: #33264A; color: {PALE}; font-size: 20px; padding: 0 20px"
C=f'<svg width="1280" height="684" viewBox="0 0 1280 684" shape-rendering="crispEdges" role="img" aria-label="Pixel art knight strikes a king" style="position: absolute; left: 0; top: 36px">{sc}</svg>'+win(PALE,'#100C1A')+f'''<h1 style="position: absolute; left: 40px; top: 58px; margin: 0; font-size: 92px; font-weight: 700; line-height: .86; color: {SAND}; text-shadow: 0 8px 0 {CLAY}">BETTER<br>CHESS</h1>
<div style="position: absolute; right: 32px; top: 56px; display: flex; gap: 12px; align-items: center"><span style="{bt}; display: flex; align-items: center; gap: 10px"><svg width="24" height="24" viewBox="0 0 8 8" shape-rendering="crispEdges" aria-hidden="true"><path d="M2 0h4v1h1v1h1v4h-1v1h-1v1h-4v-1h-1v-1h-1v-4h1v-1h1z" fill="{SAND}"/><path d="M3 2h2v4h-2z" fill="{CLAY}"/></svg>650</span><span style="{bt}; display: flex; align-items: center">[STEAM NAME]</span></div>
<div style="position: absolute; left: 40px; top: 266px; display: flex; flex-direction: column; gap: 10px">
<button style="width: 440px; height: 108px; border: 0; {CL}; background: {CLAY}; color: #FFFFFF; font-size: 60px; font-weight: 700">PLAY</button>
{m('r','Computer','Pick a level')}{m('p','Friend','Steam invite')}{m('n','Online','Find a rival',True)}</div>
<div style="position: absolute; left: 40px; top: 648px; display: flex; gap: 12px"><button style="{bt}">Store</button><button style="{bt}">Collection</button><button style="{bt}">Matches</button><button style="{bt}">Settings</button></div>'''
page('YonC.dc.html','Direction C, pixel','family=Pixelify+Sans:wght@500;600;700',(f'background: {INK}; color: {PALE}; font-weight: 500',C),"'Pixelify Sans', monospace",'')

j=json.load(open('project/canvas.json'))
j['pages']=[{"id":"yonler","name":"Yeni görünümler"},{"id":"ilk","name":"İlk taslak"}]
for v in j['boards'].values(): v['page']='ilk'
for i,(f,t) in enumerate([('YonA','A. Karanlık arena'),('YonB','B. Renkli çizgi film'),('YonC','C. Piksel')]):
    j['boards'][f+'.dc.html']=dict(x=i*1360,y=0,w=1280,h=720,title=t,page='yonler')
    if f+'.dc.html' not in j['order']: j['order'].append(f+'.dc.html')
j['launch']={"view":"canvas","page":"yonler"}
json.dump(j,open('project/canvas.json','w'),ensure_ascii=False)
