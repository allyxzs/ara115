#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 115 (PIL, determinístico).
Cena: preto, vidro, neon ciano; requisição à esquerda, resposta à direita.
No GIF a resposta chega: status 201 acende e o JSON aparece."""
import os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
W, H = 1080, 620
SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
def f(t, b=False): return ImageFont.truetype(SANS_B if b else SANS, t)
def m(t): return ImageFont.truetype(MONO, t)
BG=(5,5,5); VIDRO=(16,24,28); BORDA=(30,90,105); TEXTO=(241,245,249)
SUAVE=(148,163,184); CIANO=(34,211,238); CLARO=(165,243,252)

def cena(respondido):
    img=Image.new("RGB",(W,H),BG); d=ImageDraw.Draw(img,"RGBA")
    for i in range(80):
        d.ellipse([800-i*3,-300-i*2,1280+i*3,180+i*2],fill=(34,211,238,3))
    d.text((48,40),"115 · APIs Explicadas",font=f(36,True),fill=TEXTO)
    d.text((48,88),"monte a requisição, envie, inspecione a resposta",font=f(17),fill=SUAVE)
    # cartão requisição
    d.rounded_rectangle([48,128,524,540],24,fill=VIDRO,outline=BORDA,width=2)
    d.text((76,150),"1 · MÉTODO",font=f(12,True),fill=CIANO)
    for i,t in enumerate(["GET","POST","DELETE"]):
        x=76+i*118; ativo=t=="POST"
        d.rounded_rectangle([x,174,x+106,208],17,fill=CIANO if ativo else (10,30,38),outline=CIANO)
        d.text((x+53,191),t,font=m(16),fill=(4,32,43) if ativo else CLARO,anchor="mm")
    d.text((76,232),"2 · CAMINHO",font=f(12,True),fill=CIANO)
    for i,t in enumerate(["/usuarios","/usuarios/2","/pedidos"]):
        x=76+i*142; ativo=t=="/pedidos"
        d.rounded_rectangle([x,256,x+132,290],17,fill=CIANO if ativo else (10,30,38),outline=CIANO)
        d.text((x+66,273),t,font=m(14),fill=(4,32,43) if ativo else CLARO,anchor="mm")
    d.rounded_rectangle([76,312,496,360],16,fill=(0,0,0),outline=BORDA)
    d.text((94,336),"POST",font=m(17),fill=CIANO,anchor="lm")
    d.text((160,336),"/pedidos",font=m(17),fill=TEXTO,anchor="lm")
    d.text((76,382),"3 · CORPO EM JSON",font=f(12,True),fill=CIANO)
    d.rounded_rectangle([76,406,496,462],16,fill=(0,0,0),outline=BORDA)
    d.text((94,434),'{ "produto_id": 2, "quantidade": 3 }',font=m(15),fill=(224,250,255),anchor="lm")
    d.rounded_rectangle([76,480,496,522],21,fill=CIANO)
    d.text((286,501),"Enviar requisição simulada →",font=f(16,True),fill=(4,32,43),anchor="mm")
    # cartão resposta
    d.rounded_rectangle([556,128,1032,540],24,fill=VIDRO,outline=BORDA,width=2)
    d.text((584,150),"RESPOSTA DO SERVIDOR",font=f(12,True),fill=CIANO)
    if respondido:
        d.text((584,176),"201",font=f(72,True),fill=CIANO)
        d.text((748,222),"Created",font=f(22),fill=TEXTO)
        d.text((1004,222),"61 ms",font=m(15),fill=CIANO,anchor="ra")
        d.rounded_rectangle([584,272,1004,470],16,fill=(0,0,0),outline=BORDA)
        linhas=["Content-Type: application/json","Location: /pedidos/101","",
                '{','  "pedido_id": 101,','  "produto": "Tinta acrílica 250 ml",',
                '  "quantidade": 3,','  "total": 83.7,','  "status": "criado"','}']
        for i,l in enumerate(linhas):
            d.text((604,288+i*18),l,font=m(14),fill=SUAVE if i<2 else TEXTO)
        d.text((584,492),"2xx = deu certo · Location aponta o novo recurso",font=f(14),fill=SUAVE)
    else:
        d.text((584,176),"—",font=f(72,True),fill=SUAVE)
        d.text((748,222),"aguardando envio",font=f(20),fill=SUAVE)
        d.rounded_rectangle([584,272,1004,470],16,fill=(0,0,0),outline=BORDA)
        d.text((604,300),"Aperte “Enviar” e veja a conversa",font=f(15),fill=SUAVE)
        d.text((604,326),"acontecer: status, cabeçalhos e JSON.",font=f(15),fill=SUAVE)
    return img

os.makedirs(ASSETS,exist_ok=True)
cena(True).save(os.path.join(ASSETS,"print.png"))
quadros=[cena(False)]*3+[cena(True)]*5
quadros[0].save(os.path.join(ASSETS,"demo.gif"),save_all=True,append_images=quadros[1:],duration=700,loop=0)
print("print.png e demo.gif gerados")
