"""Shared look for the arena screens. from kit import *"""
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
CT=f"background: {RED}; color: #1A0209; font-weight: 900; font-style: italic; text-decoration: none; display: flex; align-items: center; justify-content: center; border: 0"

def board(fen,q=66,ls='#7C8CC4',ds='#2B3768',wp=W,bp='#14060F',under='',over='',label='Chess board'):
    """Static board SVG, 8*q px square. under/over: extra SVG in px coords, below/above the pieces."""
    o=f'<svg width="{8*q}" height="{8*q}" viewBox="0 0 {8*q} {8*q}" role="img" aria-label="{label}" style="display: block; flex: none">'
    for y in range(8):
        for x in range(8): o+=f'<rect x="{x*q}" y="{y*q}" width="{q}" height="{q}" fill="{ds if (x+y)%2 else ls}"/>'
    o+=under
    for y,row in enumerate(fen.split('/')):
        x=0
        for c in row:
            if c.isdigit(): x+=int(c); continue
            w=c.isupper(); z=q*.0103
            o+=f'<g transform="translate({x*q-q*.015:.1f} {y*q-q*.015:.1f}) scale({z:.4f})" fill="{wp if w else bp}" stroke="{"#10132B" if w else "#D9DDF5"}" stroke-width="2.6" stroke-linejoin="round">{sh(c.lower(),"#10132B" if w else "#D9DDF5")}</g>'; x+=1
    return o+over+'</svg>'
