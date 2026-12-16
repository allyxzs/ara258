"""Gera assets/print.png e assets/demo.gif (PIL), espelhando a UI real:
preto com vermelho/branco pontual, mural da torcida e código de respeito."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parents[1]
BG, CARTAO, VERMELHO, TEXTO, MUTED = (7, 7, 7), (26, 26, 26), (225, 29, 46), (247, 247, 247), (184, 184, 184)


def fonte(tamanho, negrito=False):
    caminho = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
               else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    try:
        return ImageFont.truetype(caminho, tamanho)
    except OSError:
        return ImageFont.load_default()


RECADOS = [
    ("FESTA", "Vamos cantar juntos no sábado,\nbandeira nova na festa!", "Marta · 42 curtidas", VERMELHO),
    ("RESPEITO", "Famílias e crianças bem-vindos,\ncom respeito sempre.", "Paulo · 35 curtidas", TEXTO),
    ("FESTA", "Alegria e apoio do primeiro\nao último minuto.", "Lia · 28 curtidas", VERMELHO),
    ("RESPEITO", "Paz no estádio e festa na rua\ndepois do jogo.", "Marta · 31 curtidas", TEXTO),
]


def quadro(passo=4):
    img = Image.new("RGB", (1200, 760), BG)
    d = ImageDraw.Draw(img)
    for i, cor in enumerate([VERMELHO, TEXTO, (17, 17, 17)] * 5):
        d.rectangle([48 + i * 74, 28, 48 + (i + 1) * 74, 38], fill=cor)
    d.text((48, 58), "ARA 258 · Torcedores Conectados", font=fonte(38, True), fill=TEXTO)
    d.text((48, 108), "Torcida do Bairro Unido (fictícia) — respeito e festa",
           font=fonte(20), fill=MUTED)
    for i, (valor, rotulo) in enumerate([("83%", "índice de respeito"), ("6", "recados no mural"),
                                         ("3", "eventos na agenda")]):
        x = 48 + i * 220
        d.rounded_rectangle([x, 150, x + 200, 252], 24, fill=CARTAO, outline=(44, 44, 44))
        d.text((x + 22, 166), valor, font=fonte(46, True), fill=TEXTO)
        d.text((x + 22, 222), rotulo, font=fonte(16), fill=MUTED)
    d.text((48, 282), "Mural da torcida", font=fonte(26, True), fill=TEXTO)
    for i, (selo, texto, meta, cor) in enumerate(RECADOS[:passo]):
        x, y = 48 + (i % 2) * 350, 330 + (i // 2) * 190
        d.rounded_rectangle([x, y, x + 330, y + 170], 18, fill=CARTAO, outline=(51, 51, 51))
        d.rectangle([x, y, x + 330, y + 8], fill=cor)
        d.rounded_rectangle([x + 18, y + 22, x + 18 + 12 + len(selo) * 11, y + 52], 15, fill=cor)
        d.text((x + 30, y + 28), selo, font=fonte(15, True),
               fill=TEXTO if cor == VERMELHO else (17, 17, 17))
        d.multiline_text((x + 18, y + 66), texto, font=fonte(18), fill=TEXTO, spacing=6)
        d.text((x + 18, y + 134), meta, font=fonte(15), fill=MUTED)
    x = 768
    d.rounded_rectangle([x, 282, 1152, 710], 24, fill=CARTAO, outline=VERMELHO, width=2)
    d.text((x + 26, 306), "Código de respeito", font=fonte(26, True), fill=TEXTO)
    regras = ["1. Torcer pelo nosso time,\n    nunca contra a pessoa",
              "2. Famílias e crianças são\n    bem-vindas: linguagem limpa",
              "3. Rivalidade fica no placar;\n    fora dele, respeito",
              "4. Nada de dados pessoais\n    de ninguém no mural",
              "5. Festa boa é festa em que\n    todos voltam em paz"]
    for i, regra in enumerate(regras):
        d.multiline_text((x + 26, 356 + i * 70), regra, font=fonte(18), fill=TEXTO, spacing=5)
    return img


def main():
    (RAIZ / "assets").mkdir(exist_ok=True)
    quadro().save(RAIZ / "assets" / "print.png")
    quadros = [quadro(p) for p in (1, 2, 3, 4, 4)]
    quadros[0].save(RAIZ / "assets" / "demo.gif", save_all=True,
                    append_images=quadros[1:], duration=700, loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
