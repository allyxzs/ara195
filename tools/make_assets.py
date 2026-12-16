#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) do ARA 195.

Cena: protoboard escura com furos e trilhas verde-placa neon,
componentes da demo (fonte 9 V, 220 Ω, 330 Ω, paralelo, LED) e
cartões de números. O GIF faz a corrente percorrer a trilha e o
LED acender.
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
LARG, ALT = 820, 460
FUNDO = (4, 21, 10)
PLACA = (6, 40, 22)
BORDA = (74, 222, 128)
TEXTO = (236, 253, 245)
MUTED = (134, 239, 172)
VERDE = (34, 197, 94)
LIMA = (163, 230, 53)
AMBAR = (250, 204, 21)
ESCURO = (4, 21, 10)


def fonte(tamanho, negrito=False):
    candidatos = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ]
    for c in candidatos:
        if os.path.exists(c):
            return ImageFont.truetype(c, tamanho)
    return ImageFont.load_default()


def componente(d, x, y, titulo, subtitulo, faixas=None):
    d.rounded_rectangle([x, y, x + 132, y + 74], 14, fill=(4, 21, 10), outline=VERDE, width=2)
    d.text((x + 66, y + 22), titulo, font=fonte(19, True), fill=TEXTO, anchor="mm")
    d.text((x + 66, y + 46), subtitulo, font=fonte(13), fill=MUTED, anchor="mm")
    if faixas:
        fx = x + 66 - len(faixas) * 8
        for cor in faixas:
            d.rounded_rectangle([fx, y + 56, fx + 10, y + 70], 3, fill=cor)
            fx += 16


def cena(progresso=1.0):
    img = Image.new("RGB", (LARG, ALT), FUNDO)
    d = ImageDraw.Draw(img, "RGBA")
    d.ellipse([560, -260, 1060, 220], fill=(20, 83, 45, 150))
    x = 36
    for i, rotulo in enumerate(["Protoboard", "Lei de Ohm", "LED", "127.0.0.1:1950"]):
        larg = 26 + len(rotulo) * 8
        cor = VERDE if i == 0 else PLACA
        d.rounded_rectangle([x, 24, x + larg, 54], 15, fill=cor, outline=BORDA)
        d.text((x + larg / 2, 39), rotulo, font=fonte(14, i == 0),
               fill=ESCURO if i == 0 else TEXTO, anchor="mm")
        x += larg + 10
    d.text((36, 72), "ARA 195 · Eletrônica do Zero", font=fonte(32, True), fill=TEXTO)
    d.text((36, 112), "Componentes, circuitos e prototipagem em baixa tensão",
           font=fonte(16), fill=MUTED)
    # protoboard
    bx, by, bl, ba = 36, 152, 500, 252
    d.rounded_rectangle([bx, by, bx + bl, by + ba], 20, fill=PLACA, outline=BORDA, width=2)
    for fy in range(by + 22, by + ba - 10, 26):
        for fx in range(bx + 22, bx + bl - 10, 26):
            d.ellipse([fx - 3, fy - 3, fx + 3, fy + 3], fill=(74, 222, 128, 130))
    # trilhas
    for ty in (by + 62, by + 178):
        d.rounded_rectangle([bx + 24, ty, bx + bl - 24, ty + 6], 3, fill=VERDE)
    # corrente percorrendo a trilha de cima
    cx = bx + 24 + (bl - 48) * progresso
    d.ellipse([cx - 9, by + 56, cx + 9, by + 74], fill=LIMA)
    d.ellipse([cx - 4, by + 61, cx + 4, by + 69], fill=(255, 255, 255))
    componente(d, bx + 24, by + 22, "9 V", "fonte")
    componente(d, bx + 186, by + 22, "220 Ω", "queda 3,6 V",
               [(220, 38, 38), (220, 38, 38), (146, 64, 14), (234, 179, 8)])
    componente(d, bx + 344, by + 22, "330 Ω", "queda 5,4 V",
               [(249, 115, 22), (249, 115, 22), (146, 64, 14), (234, 179, 8)])
    componente(d, bx + 110, by + 140, "1 kΩ ∥ 1 kΩ", "equivale a 500 Ω")
    # LED acende no fim
    led_x, led_y = bx + 330, by + 140
    componente(d, led_x, led_y, "LED", "150 Ω · 20 mA")
    if progresso > 0.75:
        d.ellipse([led_x + 44, led_y - 26, led_x + 88, led_y + 18], fill=(250, 204, 21, 90))
        d.ellipse([led_x + 56, led_y - 14, led_x + 76, led_y + 6], fill=AMBAR)
    # cartões à direita
    numeros = [("16,4 mA", "corrente da série"), ("4,50 V", "saída do divisor"),
               ("150 Ω", "resistor do LED")]
    ny = 152
    for valor, rotulo in numeros:
        d.rounded_rectangle([560, ny, 784, ny + 66], 16, fill=PLACA, outline=BORDA)
        d.text((580, ny + 10), valor, font=fonte(27, True), fill=VERDE)
        d.text((580, ny + 44), rotulo, font=fonte(13), fill=MUTED)
        ny += 78
    d.rounded_rectangle([560, ny, 784, ny + 52], 14, fill=(66, 48, 4), outline=AMBAR)
    d.text((576, ny + 10), "⚠ só baixa tensão", font=fonte(16, True), fill=(254, 249, 195))
    d.text((576, ny + 32), "nunca direto na tomada", font=fonte(13), fill=(254, 249, 195))
    d.text((36, 428), "série de 550 Ω · lei de Ohm I = V/R · código de cores ida e volta",
           font=fonte(14), fill=MUTED)
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena().save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(p) for p in (0.05, 0.3, 0.55, 0.8, 1.0, 1.0)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
