import json
INK,PANEL,BONE,MUTE,SAF="#10282B","#17363A","#F1EBDD","#A9BDBB","#F5AE3D"
LS,DS="#7FA6A0","#2C5A5C"
P={'p':'<circle cx="50" cy="35" r="14"/><path d="M42 48h16l7 28H35z"/>',
'r':'<path d="M29 20h11v9h5v-9h10v9h5v-9h11v20l-7 7v29H36V47l-7-7z"/>',
'b':'<path d="M50 13c17 15 19 31 9 43l6 20H35l6-20c-10-12-8-28 9-43z"/><path d="M52 40l9-13" stroke="CUT" stroke-width="4" fill="none"/>',
'n':'<path d="M34 76c0-17 14-20 15-31l-14 8-10-9 14-21 3-10 9 8c20 4 25 27 19 55z"/><circle cx="46" cy="32" r="3" fill="CUT"/>',
'q':'<path d="M22 28l15 18 13-28 13 28 15-18-11 48H33z"/><circle cx="22" cy="25" r="5"/><circle cx="50" cy="16" r="5"/><circle cx="78" cy="25" r="5"/>',
'k':'<path d="M46 9h8v8h8v8h-8v8c10 0 18 5 18 14 0 10-6 16-8 29H36c-2-13-8-19-8-29 0-9 8-14 18-14v-8h-8v-8h8z"/>'}
def piece(c,x,y,extra=''):
    w=c.isupper(); f,cut,st=(BONE,INK,INK) if w else ("#0B1A1C",BONE,"#C9D8D4")
    return f'<g transform="translate({x*72-2} {y*72-2}) scale(.76){extra}" fill="{f}" stroke="{st}" stroke-width="2.5" stroke-linejoin="round">{P[c.lower()].replace("CUT",cut)}<rect x="26" y="76" width="48" height="11" rx="2"/></g>'
def board(fen,label,lit=64,hero=False):
    s=f'<svg width="576" height="576" viewBox="0 0 576 576" role="img" aria-label="{label}" style="display: block; flex: none; overflow: visible">'
    order=sorted(((x,y) for x in range(8) for y in range(8)),key=lambda t:(t[0]+7-t[1],t[0]))
    on=set(order[:lit])
    for y in range(8):
        for x in range(8):
            if (x,y) in on: s+=f'<rect x="{x*72}" y="{y*72}" width="72" height="72" fill="{DS if (x+y)%2 else LS}"/>'
            else: s+=f'<rect x="{x*72+33}" y="{y*72+33}" width="6" height="6" fill="#3C6063"/>'
    if hero:
        # Nc3-d5 trail, shock rays on d5, checked king e7
        s+=f'<rect x="144" y="360" width="72" height="72" fill="{SAF}" opacity=".45"/><rect x="216" y="216" width="72" height="72" fill="{SAF}"/>'
        s+=f'<path d="M180 396L238 262L270 276z" fill="{SAF}" opacity=".6"/>'
        s+=f'<rect x="288" y="72" width="72" height="72" fill="#D9482B"/>'
        import math
        for i in range(16):
            a=i*math.pi/8+.2; r1,r2=(47,72) if i%2 else (47,60)
            s+=f'<path d="M{252+r1*math.cos(a-.05):.0f} {252+r1*math.sin(a-.05):.0f}L{252+r2*math.cos(a):.0f} {252+r2*math.sin(a):.0f}L{252+r1*math.cos(a+.05):.0f} {252+r1*math.sin(a+.05):.0f}z" fill="{SAF}"/>'
    for y,row in enumerate(fen.split('/') if fen else []):
        x=0
        for c in row:
            if c.isdigit(): x+=int(c)
            else:
                s+=piece(c,x,y,' rotate(24 50 60)' if hero and c=='k' else ''); x+=1
    return s+'</svg>'
BTN="min-width: 44px; height: 44px; border: 0; background: transparent; color: "+BONE+"; display: flex; align-items: center; justify-content: center"
def page(name,title,left,brd,css='',js='renderVals() { return {}; }'):
    h=f'''<!doctype html>
<html lang="tr">
<head>
<meta charset="utf-8">
<title>{title}</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Barlow+Condensed:wght@600;700;800&family=Barlow:wght@400;500;600&display=swap">
<style>
body{{margin:0}}
a{{color:{BONE}}}a:hover{{color:{SAF}}}
button,a,input{{font-family:inherit}}
{css}
</style>
</helmet>
<div style="width: 1280px; height: 720px; box-sizing: border-box; background: {INK}; color: {BONE}; font-family: Barlow, sans-serif; display: flex; flex-direction: column; overflow: hidden">
<div style="height: 44px; flex: none; display: flex; align-items: center; justify-content: space-between; padding-left: 24px; background: #0B1F21">
<span style="font-size: 15px; font-weight: 500; color: {MUTE}">Better Chess</span>
<div style="display: flex">
<button aria-label="Simge durumuna küçült" style="{BTN}"><svg width="14" height="14" aria-hidden="true"><path d="M1 7h12" stroke="currentColor" stroke-width="1.6"/></svg></button>
<button aria-label="Kapat" style="{BTN}"><svg width="14" height="14" aria-hidden="true"><path d="M2 2l10 10M12 2L2 12" stroke="currentColor" stroke-width="1.6"/></svg></button>
</div>
</div>
<div style="height: 676px; box-sizing: border-box; display: flex; justify-content: space-between; padding: 50px 50px 50px 64px">
<div style="width: 500px; display: flex; flex-direction: column; justify-content: space-between">
{left}
</div>
{brd}
</div>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{{"$preview":{{"width":1280,"height":720}}}}'>
class Component extends DCLogic {{
{js}
}}
</script>
</body>
</html>'''
    open(f'project/{name}','w').write(h)
H="margin: 0; font-family: 'Barlow Condensed', sans-serif; font-weight: 800; line-height: .92"
START='rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR'
page('Main.dc.html','Yükleniyor',f'''<h1 style="{H}; font-size: 148px">Better<br>Chess</h1>
<p style="margin: 0; font-size: 20px; color: {MUTE}">Tahta kuruluyor</p>''',board('','Kareleri dolmakta olan satranç tahtası',38))
def opt(i,t,d,ch=''):
    return f'''<label class="opt" style="display: flex; align-items: center; gap: 18px; padding: 16px 20px; background: {PANEL}; border-radius: 4px; cursor: pointer">
<input type="radio" name="seviye" {ch} style="width: 22px; height: 22px; margin: 0; accent-color: {SAF}">
<span style="display: flex; flex-direction: column; gap: 2px"><span style="font-size: 21px; font-weight: 600">{t}</span><span style="font-size: 16px; color: {MUTE}">{d}</span></span>
</label>'''
CTA=f"display: flex; align-items: center; background: {SAF}; color: {INK}; text-decoration: none; border-radius: 4px; font-family: 'Barlow Condensed', sans-serif; font-weight: 700"
page('Karsilama.dc.html','İlk açılış',f'''<div style="display: flex; flex-direction: column; gap: 14px">
<p style="margin: 0; font-size: 20px; color: {MUTE}">Hoş geldin, [STEAM ADI]</p>
<h1 style="{H}; font-size: 68px">Satrançla aran nasıl?</h1>
</div>
<div style="display: flex; flex-direction: column; gap: 10px">
{opt(1,'Yeni başlıyorum','Taşları oynayarak öğrenirsin')}
{opt(2,'Kuralları biliyorum','Kolay bir rakiple başlarsın','defaultChecked="{{ true }}"')}
{opt(3,'Sık oynuyorum','Dişli bir rakiple başlarsın')}
</div>
<a href="AnaEkran.dc.html" class="cta" style="{CTA}; justify-content: center; height: 68px; font-size: 30px">Devam et</a>''',board(START,'Başlangıç dizilişindeki satranç tahtası'),f'.opt:has(input:checked){{box-shadow:inset 0 0 0 2px {SAF}}}.cta:hover{{color:{INK};filter:brightness(1.08)}}')
COIN=f'<svg width="22" height="22" viewBox="0 0 22 22" aria-hidden="true" style="flex: none"><circle cx="11" cy="11" r="10" fill="{SAF}"/><path d="M11 5l6 6-6 6-6-6z" fill="{INK}"/></svg>'
PLUS='<svg width="14" height="14" aria-hidden="true"><path d="M7 1v12M1 7h12" stroke="currentColor" stroke-width="2"/></svg>'
def bal(n): return f'<a href="Akce.dc.html" aria-label="Bakiye {n} akçe, akçe al" class="row" style="height: 44px; box-sizing: border-box; padding: 0 14px; border-radius: 4px; background: {PANEL}; display: flex; align-items: center; gap: 8px; font-size: 20px; font-weight: 600; text-decoration: none">{COIN}<span>{n}</span>{PLUS}</a>'
def row(t,d): return f'''<button class="row" style="display: flex; align-items: baseline; justify-content: space-between; width: 100%; padding: 15px 4px; border: 0; border-bottom: 1px solid #35585B; background: transparent; color: {BONE}; text-align: left"><span style="font-size: 23px; font-weight: 600">{t}</span><span style="font-size: 16px; color: {MUTE}">{d}</span></button>'''
def sm(t): return f'<button class="row" style="height: 44px; padding: 0; border: 0; background: transparent; color: {BONE}; font-size: 18px; font-weight: 500">{t}</button>'
page('AnaEkran.dc.html','Ana ekran',f'''<div style="display: flex; flex-direction: column; gap: 8px">
<div style="display: flex; justify-content: space-between; align-items: center"><span style="font-size: 20px; color: {MUTE}">[STEAM ADI]</span>{bal(650)}</div>
<h1 style="{H}; font-size: 60px">Son maçın: At d5, mat</h1>
</div>
<div style="display: flex; flex-direction: column; gap: 14px">
<a href="#" class="cta" style="{CTA}; justify-content: space-between; height: 124px; box-sizing: border-box; padding: 0 28px"><span style="font-size: 72px; line-height: 1">Oyna</span><span style="font-family: Barlow, sans-serif; font-size: 18px; font-weight: 600; text-align: right; line-height: 1.35">Bilgisayara karşı<br>10 dakika</span></a>
<div>
{row('Bilgisayara karşı','Seviye seç')}
{row('Arkadaşınla','Steam’den davet et')}
{row('Çevrimiçi','Rakip bul')}
</div>
</div>
<div style="display: flex; gap: 32px"><a href="Magaza.dc.html" class="row" style="height: 44px; display: flex; align-items: center; text-decoration: none; font-size: 18px; font-weight: 500">Mağaza</a>{sm('Maçlarım')}{sm('Ayarlar')}</div>''',board('rn1q1bnr/ppp1kB1p/3p2p1/3NN3/4P3/8/PPPP1PPP/R1BbK2R','Son maçın bitiş konumu: d5’teki beyaz at siyah şahı mat ediyor',hero=True),f'.row:hover{{color:{SAF} !important}}.cta:hover{{color:{INK};filter:brightness(1.08)}}')

import re,math
def sboard():
    b=board('rn1q1bnr/ppp1kB1p/3p2p1/3NN3/4P3/8/PPPP1PPP/R1BbK2R','Seçilen ürünün tahtadaki görünümü')
    b=b.replace(f'fill="{LS}"','fill="{{ls}}"').replace(f'fill="{DS}"','fill="{{ds}}"')
    b=re.sub(rf'<g (transform="[^"]*") fill="{BONE}"',r'<g \1 fill="{{wp}}"',b)
    b=re.sub(r'<g (transform="[^"]*") fill="#0B1A1C"',r'<g \1 fill="{{bp}}"',b)
    base='<rect x="144" y="360" width="72" height="72" fill="{{fx}}" opacity=".45"/><rect x="216" y="216" width="72" height="72" fill="{{fx}}"/><rect x="288" y="72" width="72" height="72" fill="#D9482B"/>'
    ray=''.join(f'<path d="M{252+47*math.cos(a-.05):.0f} {252+47*math.sin(a-.05):.0f}L{252+r*math.cos(a):.0f} {252+r*math.sin(a):.0f}L{252+47*math.cos(a+.05):.0f} {252+47*math.sin(a+.05):.0f}z" fill="{{{{fx}}}}"/>' for i in range(16) for a,r in [(i*math.pi/8+.2,72 if i%2 else 60)])
    ray='<path d="M180 396L238 262L270 276z" fill="{{fx}}" opacity=".6"/>'+ray
    ice=''.join(f'<path transform="translate({x} {y}) rotate({r}) scale({k})" d="M0-22L9 0L0 22L-9 0z" fill="{{{{fx}}}}"/>' for x,y,r,k in [(202,206,-45,1),(252,192,0,.8),(304,204,45,1.1),(314,256,90,.8),(300,306,-45,.9),(236,312,10,.8),(198,268,90,.7),(214,336,25,.8),(192,372,25,.55)])
    ink=''.join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="{{{{fx}}}}"/>' for x,y,r in [(252,252,50),(206,214,13),(300,206,9),(316,262,12),(286,306,15),(226,306,17),(212,336,11),(198,364,8),(188,384,5),(190,250,6),(258,190,7)])
    fx=base+''.join(f'<sc-if value="{{{{{n}}}}}" hint-placeholder-val="{{{{ {v} }}}}"><g>{m}</g></sc-if>' for n,v,m in [('isRay','false',ray),('isIce','true',ice),('isInk','false',ink)])
    k=b.index('<g transform'); return b[:k]+fx+b[k:]
TAB="flex: 1; height: 44px; border: 0; background: transparent; font-size: 19px; font-weight: 600; cursor: pointer; padding: 0"
page('Magaza.dc.html','Mağaza',f"""<div style="display: flex; flex-direction: column; gap: 10px">
<div style="display: flex; justify-content: space-between; align-items: center"><a href="AnaEkran.dc.html" style="height: 44px; display: flex; align-items: center; gap: 10px; color: {BONE}; text-decoration: none; font-size: 18px; font-weight: 500"><svg width="10" height="16" aria-hidden="true"><path d="M8 2L2 8l6 6" stroke="currentColor" stroke-width="2" fill="none"/></svg>Ana ekran</a>
{bal("{{bal}}")}</div>
<h1 style="{H}; font-size: 60px">Mağaza</h1>
</div>
<div style="display: flex; flex-direction: column; gap: 14px">
<div style="display: flex; border-bottom: 1px solid #35585B">
<sc-for list="{{{{tabs}}}}" as="t" hint-placeholder-count="3"><button onClick="{{{{t.go}}}}" aria-pressed="{{{{t.on}}}}" style="{TAB}; color: {{{{t.color}}}}; box-shadow: {{{{t.line}}}}">{{{{t.name}}}}</button></sc-for>
</div>
<div style="display: flex; flex-direction: column; gap: 10px">
<sc-for list="{{{{items}}}}" as="i" hint-placeholder-count="3"><button onClick="{{{{i.pick}}}}" aria-pressed="{{{{i.on}}}}" style="display: flex; align-items: center; gap: 18px; width: 100%; height: 76px; padding: 0 20px; border: 0; border-radius: 4px; background: {PANEL}; color: {BONE}; text-align: left; cursor: pointer; box-shadow: {{{{i.ring}}}}">
<svg width="40" height="40" aria-hidden="true" style="flex: none"><rect width="40" height="40" fill="{{{{i.c1}}}}"/><path d="M40 0v40H0z" fill="{{{{i.c2}}}}"/></svg>
<span style="flex: 1; font-size: 21px; font-weight: 600">{{{{i.name}}}}</span><span style="font-size: 18px; color: {{{{i.tone}}}}">{{{{i.tag}}}}</span></button></sc-for>
</div>
</div>
<sc-if value="{{{{isShort}}}}" hint-placeholder-val="{{{{ false }}}}"><a href="Akce.dc.html" style="{CTA}; justify-content: center; height: 68px; font-size: 30px">{{{{cta}}}}</a></sc-if>
<sc-if value="{{{{canAct}}}}" hint-placeholder-val="{{{{ true }}}}"><button onClick="{{{{act}}}}" disabled="{{{{off}}}}" style="height: 68px; border: 0; border-radius: 4px; background: {{{{ctaBg}}}}; color: {{{{ctaFg}}}}; font-family: 'Barlow Condensed', sans-serif; font-weight: 700; font-size: 30px; cursor: pointer">{{{{cta}}}}</button></sc-if>""",
sboard(),js=r"""state = { tab: 'efekt', bal: 650, sel: { efekt: 1, tas: 0, tahta: 0 }, use: { efekt: 0, tas: 0, tahta: 0 }, own: { efekt0: true, tas0: true, tahta0: true } };
renderVals() {
  const S = this.state;
  const D = {
    efekt: [['Kıvılcım', 0, '#F5AE3D', '#8A5A12'], ['Buz kırığı', 400, '#D6F3FF', '#5FA9C9'], ['Mürekkep', 900, '#4B2A6B', '#24123A']],
    tas: [['Fildişi', 0, '#F1EBDD', '#0B1A1C'], ['Bakır', 500, '#F0A277', '#4A1F14'], ['Yeşim', 800, '#C5E8B0', '#123A2A']],
    tahta: [['Derin su', 0, '#7FA6A0', '#2C5A5C'], ['Ceviz', 300, '#D0A878', '#7A4B2C'], ['Gece', 700, '#8C93B8', '#3A4070']]
  };
  const names = { efekt: 'Efektler', tas: 'Taşlar', tahta: 'Tahtalar' };
  const k = S.sel[S.tab], it = D[S.tab][k], owned = !!S.own[S.tab + k], used = S.use[S.tab] === k;
  const short = it[1] - S.bal, off = used || (!owned && short > 0);
  const show = (t) => D[t][t === S.tab ? k : S.use[t]];
  const e = S.tab === 'efekt' ? k : S.use.efekt;
  return {
    bal: S.bal,
    tabs: Object.keys(D).map((t) => ({ name: names[t], on: t === S.tab, color: t === S.tab ? '#F5AE3D' : '#A9BDBB', line: t === S.tab ? 'inset 0 -3px 0 #F5AE3D' : 'none', go: () => this.setState({ tab: t }) })),
    items: D[S.tab].map((x, i) => ({ name: x[0], c1: x[2], c2: x[3], on: i === k, ring: i === k ? 'inset 0 0 0 2px #F5AE3D' : 'none',
      tag: S.use[S.tab] === i ? 'Kullanılıyor' : S.own[S.tab + i] ? 'Sende var' : x[1] + ' akçe', tone: S.own[S.tab + i] ? '#A9BDBB' : '#F5AE3D',
      pick: () => this.setState({ sel: { ...S.sel, [S.tab]: i } }) })),
    cta: used ? 'Kullanılıyor' : owned ? 'Kullan' : short > 0 ? short + ' akçe eksik, akçe al' : it[1] + ' akçeye al',
    isShort: !owned && short > 0, canAct: owned || short <= 0,
    off, ctaBg: off ? '#17363A' : '#F5AE3D', ctaFg: off ? '#A9BDBB' : '#10282B',
    act: () => { if (off) return; if (owned) this.setState({ use: { ...S.use, [S.tab]: k } }); else this.setState({ bal: S.bal - it[1], own: { ...S.own, [S.tab + k]: true } }); },
    fx: show('efekt')[2], isRay: e === 0, isIce: e === 1, isInk: e === 2,
    wp: show('tas')[2], bp: show('tas')[3], ls: show('tahta')[2], ds: show('tahta')[3]
  };
}""")

def earn(t,n): return f'<div style="display: flex; justify-content: space-between; align-items: center; height: 42px; border-bottom: 1px solid #35585B"><span style="font-size: 19px">{t}</span><span style="display: flex; align-items: center; gap: 8px; font-size: 19px; font-weight: 600">{COIN}+{n}</span></div>'
def pack(n,p,ch=''): return f"""<label class="opt" style="flex: 1; box-sizing: border-box; height: 132px; padding: 14px 16px; background: {PANEL}; border-radius: 4px; display: flex; flex-direction: column; justify-content: space-between; cursor: pointer">
<span style="display: flex; justify-content: space-between; align-items: center">{COIN}<input type="radio" name="paket" {ch} aria-label="{n} akçe" style="width: 20px; height: 20px; margin: 0; accent-color: {SAF}"></span>
<span style="display: flex; flex-direction: column"><span style="font-family: 'Barlow Condensed', sans-serif; font-size: 36px; font-weight: 700; line-height: 1.1">{n}</span><span style="font-size: 16px; color: {MUTE}">{p}</span></span></label>"""
H2='margin: 0 0 8px; font-size: 20px; font-weight: 600'
page('Akce.dc.html','Akçe al',f"""<div style="display: flex; flex-direction: column; gap: 10px">
<div style="display: flex; justify-content: space-between; align-items: center"><a href="Magaza.dc.html" class="row" style="height: 44px; display: flex; align-items: center; gap: 10px; text-decoration: none; font-size: 18px; font-weight: 500"><svg width="10" height="16" aria-hidden="true"><path d="M8 2L2 8l6 6" stroke="currentColor" stroke-width="2" fill="none"/></svg>Mağaza</a>
<span style="display: flex; align-items: center; gap: 8px; font-size: 20px; font-weight: 600">{COIN}<span>650</span></span></div>
<h1 style="{H}; font-size: 60px">Akçe</h1>
</div>
<div><h2 style="{H2}; margin-bottom: 0">Oynayarak kazan</h2>
{earn('Maçı bitir',10)}{earn('Maçı kazan',25)}{earn('Günün ilk galibiyeti',50)}</div>
<div><h2 style="{H2}">Satın al</h2><div style="display: flex; gap: 10px">{pack('500','[FİYAT]')}{pack('1.200','[FİYAT]','defaultChecked="{{ true }}"')}{pack('2.600','[FİYAT]')}</div></div>
<button class="cta" style="{CTA}; justify-content: center; height: 64px; border: 0; font-size: 30px; cursor: pointer">Steam ile satın al</button>""",
board('rn1q1bnr/ppp1kB1p/3p2p1/3NN3/4P3/8/PPPP1PPP/R1BbK2R','Son maçın bitiş konumu',hero=True),f'.opt:has(input:checked){{box-shadow:inset 0 0 0 2px {SAF}}}.row:hover{{color:{SAF}}}.cta:hover{{filter:brightness(1.08)}}')
fs=[('Main.dc.html','1. Yükleniyor'),('Karsilama.dc.html','2. İlk açılış (yalnızca bir kez)'),('AnaEkran.dc.html','3. Ana ekran'),('Magaza.dc.html','4. Mağaza'),('Akce.dc.html','5. Akçe al')]
b={f:dict(x=i*1360,y=0,w=1280,h=720,title=t) for i,(f,t) in enumerate(fs)}
for n in ('Karsilama','AnaEkran','Magaza','Akce'): b[n+'.dc.html']['is_interactive']=True
json.dump({"v":3,"createdOnFiles":{"v":1,"at":"2026-12-24T19:55:00Z"},"title":"Satranç istemcisi açılış ekranları","launch":{"view":"canvas"},"pages":[],"boards":b,"order":[f for f,_ in fs],"notes":{},"designSystems":[]},open('project/canvas.json','w'),ensure_ascii=False)
