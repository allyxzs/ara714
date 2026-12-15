#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) — torre de vigia costeira."""
import math
import os
from PIL import Image, ImageDraw, ImageFont
RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
def fonte(tam, negrito=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
              "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p, tam)
    return ImageFont.load_default()
def cena(quadro=0):
    img = Image.new("RGB", (820, 460), (11, 18, 32)); d = ImageDraw.Draw(img)
    for i in range(60):  # estrelas fixas
        x, y = (i * 137) % 820, (i * 71) % 240
        d.ellipse([x, y, x + 3, y + 3], fill=(200, 208, 220))
    ang = math.radians(-16 + quadro * 3)
    x2, y2 = 410 + 380 * math.cos(ang), 120 + 380 * math.sin(ang)
    d.polygon([(410, 120), (x2, y2 - 46), (x2, y2 + 46)], fill=(255, 233, 168))
    d.polygon([(410, 120), (30, 74), (30, 166)], fill=(120, 110, 80))
    d.rectangle([388, 96, 432, 128], fill=(217, 164, 65))
    d.polygon([(384, 128), (436, 128), (452, 360), (368, 360)], fill=(232, 228, 216))
    d.polygon([(380, 196), (440, 196), (445, 244), (375, 244)], fill=(192, 69, 58))
    d.rectangle([0, 360, 820, 460], fill=(14, 42, 51))
    for i in range(16):
        x = (i * 61 + quadro * 7) % 820
        d.arc([x, 384 + (i % 3) * 22, x + 54, 404 + (i % 3) * 22], 180, 360, fill=(120, 180, 190), width=3)
    d.text((410, 30), "MONITOR DE UPTIME", font=fonte(34, True), fill=(232, 228, 216), anchor="ma")
    d.text((120, 300), "api 99,31%", font=fonte(24, True), fill=(95, 174, 110), anchor="ma")
    d.text((700, 300), "site 98,26%", font=fonte(24, True), fill=(220, 110, 95), anchor="ma")
    d.text((410, 424), "ARA 714 · 288 checks/alvo · p95 api 222 ms · site 369 ms", font=fonte(17), fill=(200, 208, 220), anchor="ma")
    return img
os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
cena(6).save(os.path.join(RAIZ, "assets", "print.png"))
quadros = [cena(i) for i in range(12)]
quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True, append_images=quadros[1:], duration=140, loop=0)
print("print.png e demo.gif gerados")
