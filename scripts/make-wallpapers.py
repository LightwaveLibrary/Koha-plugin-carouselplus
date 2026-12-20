#!/usr/bin/env python3
"""Draws CarouselPlus's sample wallpapers: small animated SVGs, original art.

    python3 scripts/make-wallpapers.py      (writes frontend/public/wallpapers/*.svg)

Each picture is 1600x500 and fills any carousel ("slice"). The motion is CSS
inside the SVG, so it runs as a background image with no script, and it stops
for visitors who ask their system for reduced motion. A fixed seed keeps the
output the same from run to run.
"""
import os
import random

OUT = os.path.join(os.path.dirname(__file__), "..", "frontend", "public", "wallpapers")
W, H = 1600, 500


def svg(body, style, defs=""):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" preserveAspectRatio="xMidYMid slice">'
        f"<defs>{defs}</defs>"
        "<style>"
        ".a{transform-box:fill-box}"
        + style
        + "@media (prefers-reduced-motion:reduce){*{animation:none!important}}"
        "</style>"
        + body
        + "</svg>\n"
    )


def f(x):
    return f"{x:.1f}".rstrip("0").rstrip(".")


def aquarium(r):
    defs = (
        '<linearGradient id="w" x1="0" y1="0" x2="0" y2="1">'
        '<stop offset="0" stop-color="#1b7fa6"/><stop offset=".55" stop-color="#0b4766"/><stop offset="1" stop-color="#04203a"/></linearGradient>'
        '<linearGradient id="ray" x1="0" y1="0" x2="0" y2="1">'
        '<stop offset="0" stop-color="#fff" stop-opacity=".35"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>'
    )
    style = (
        "@keyframes sway{0%,100%{transform:rotate(-4deg)}50%{transform:rotate(4deg)}}"
        "@keyframes glow{0%,100%{opacity:.5}50%{opacity:1}}"
        ".ray{transform-origin:50% 0;animation:sway 9s ease-in-out infinite,glow 6s ease-in-out infinite}"
        "@keyframes weed{0%,100%{transform:skewX(-6deg)}50%{transform:skewX(6deg)}}"
        ".weed{transform-origin:50% 100%;animation:weed 5s ease-in-out infinite}"
        "@keyframes rise{0%{transform:translateY(0);opacity:0}10%{opacity:.8}100%{transform:translateY(-560px);opacity:0}}"
        ".bub{animation:rise linear infinite}"
        "@keyframes swimR{0%{transform:translateX(-200px)}100%{transform:translateX(1800px)}}"
        "@keyframes swimL{0%{transform:translateX(1800px) scaleX(-1)}100%{transform:translateX(-200px) scaleX(-1)}}"
        "@keyframes bob{0%,100%{transform:translateY(0)}50%{transform:translateY(10px)}}"
        ".fish{animation:bob 3s ease-in-out infinite}"
    )
    b = [f'<rect width="{W}" height="{H}" fill="url(#w)"/>']
    for i, x in enumerate([180, 520, 860, 1180, 1440]):
        w = r.randint(70, 140)
        b.append(
            f'<polygon class="a ray" style="animation-delay:-{i * 1.7:.1f}s,-{i * 1.1:.1f}s" '
            f'points="{x},0 {x + w},0 {x + w * 2.6},{H} {x - w * 1.4},{H}" fill="url(#ray)"/>'
        )
    # Fish: a body, a tail and an eye, swimming across at different depths and speeds.
    for i, (y, color, size, speed, left) in enumerate(
        [(150, "#ff9f43", 1.0, 26, False), (260, "#feca57", 0.7, 34, True), (340, "#ff6b6b", 0.85, 22, False), (200, "#48dbfb", 0.6, 40, True)]
    ):
        anim = "swimL" if left else "swimR"
        b.append(
            f'<g style="animation:{anim} {speed}s linear infinite;animation-delay:-{r.uniform(0, speed):.1f}s">'
            f'<g transform="translate(0 {y}) scale({size})"><g class="a fish" style="animation-delay:-{i}s">'
            f'<ellipse cx="0" cy="0" rx="34" ry="16" fill="{color}"/>'
            f'<path d="M-30 0 L-58 -16 L-52 0 L-58 16 Z" fill="{color}"/>'
            '<circle cx="18" cy="-4" r="3.5" fill="#123"/></g></g></g>'
        )
    # Sand and seaweed.
    b.append(f'<path d="M0 455 Q200 430 400 452 T800 448 T1200 455 T1600 445 V{H} H0Z" fill="#c9a96e" opacity=".55"/>')
    for i in range(10):
        cx = r.randint(20, W - 20)
        for k in range(3):  # a clump of three blades
            x = cx + (k - 1) * 14
            h = r.randint(90, 200)
            g = r.choice(["#1e8449", "#239b56", "#117a65", "#27ae60"])
            b.append(
                f'<path class="a weed" style="animation-delay:-{r.uniform(0, 5):.1f}s" '
                f'd="M{x - 9} {H} C{x - 40} {H - h * .35} {x + 30} {H - h * .65} {x} {H - h} '
                f'C{x + 40} {H - h * .6} {x - 20} {H - h * .3} {x + 9} {H}Z" fill="{g}" opacity=".9"/>'
            )
    for i in range(22):
        x = r.randint(30, W - 30)
        rad = r.uniform(3, 9)
        dur = r.uniform(7, 14)
        b.append(
            f'<circle class="bub" style="animation-duration:{dur:.1f}s;animation-delay:-{r.uniform(0, dur):.1f}s" '
            f'cx="{x}" cy="{H + 10}" r="{f(rad)}" fill="#fff" fill-opacity=".12" stroke="#fff" stroke-opacity=".6" stroke-width="1.5"/>'
        )
    return svg("".join(b), style, defs)


def skyline(r, base, min_h, max_h, color, windows=None, win_colors=("#ffd66b",), lit=0.35):
    """Buildings along the bottom; with `windows`, some windows lit and twinkling."""
    parts, wins = [], []
    x = -20
    while x < W + 20:
        bw = r.randint(50, 120)
        bh = r.randint(min_h, max_h)
        top = base - bh
        parts.append(f'<rect x="{x}" y="{top}" width="{bw}" height="{bh + H - base}" fill="{color}"/>')
        if r.random() < 0.25:
            parts.append(f'<rect x="{x + bw // 2 - 2}" y="{top - 30}" width="4" height="30" fill="{color}"/>')
        if windows:
            for wy in range(top + 12, base - 10, windows[1]):
                for wx in range(x + 8, x + bw - 12, windows[0]):
                    if r.random() < lit:
                        c = r.choice(win_colors)
                        if r.random() < 0.3:
                            wins.append(
                                f'<rect class="tw" style="animation-duration:{r.uniform(3, 9):.1f}s;animation-delay:-{r.uniform(0, 9):.1f}s" '
                                f'x="{wx}" y="{wy}" width="7" height="9" fill="{c}"/>'
                            )
                        else:
                            wins.append(f'<rect x="{wx}" y="{wy}" width="7" height="9" fill="{c}" opacity=".85"/>')
        x += bw + r.randint(0, 6)
    return "".join(parts) + "".join(wins)


def stars(r, n, max_y, twinkle=True):
    out = []
    for _ in range(n):
        x, y = r.randint(0, W), r.randint(0, max_y)
        rad = r.choice([0.8, 1, 1.2, 1.6])
        if twinkle and r.random() < 0.5:
            out.append(
                f'<circle class="star" style="animation-duration:{r.uniform(2, 6):.1f}s;animation-delay:-{r.uniform(0, 6):.1f}s" cx="{x}" cy="{y}" r="{rad}" fill="#fff"/>'
            )
        else:
            out.append(f'<circle cx="{x}" cy="{y}" r="{rad}" fill="#fff" opacity=".7"/>')
    return "".join(out)


def cloud(x, y, s, color, opacity):
    return (
        f'<g transform="translate({x} {y}) scale({s})" fill="{color}" opacity="{opacity}">'
        '<ellipse cx="0" cy="0" rx="90" ry="26"/><ellipse cx="-40" cy="-14" rx="45" ry="26"/>'
        '<ellipse cx="30" cy="-20" rx="55" ry="32"/></g>'
    )


def city_night(r):
    defs = (
        '<linearGradient id="s" x1="0" y1="0" x2="0" y2="1">'
        '<stop offset="0" stop-color="#070b22"/><stop offset=".7" stop-color="#22184a"/><stop offset="1" stop-color="#3d2463"/></linearGradient>'
        '<radialGradient id="m"><stop offset=".55" stop-color="#fff8dc"/><stop offset=".6" stop-color="#fff8dc" stop-opacity=".25"/><stop offset="1" stop-color="#fff8dc" stop-opacity="0"/></radialGradient>'
    )
    style = (
        "@keyframes tw{0%,100%{opacity:.2}50%{opacity:1}}"
        ".star,.tw{animation:tw ease-in-out infinite}"
        "@keyframes drift{0%{transform:translateX(-400px)}100%{transform:translateX(2000px)}}"
        ".cl{animation:drift linear infinite}"
        "@keyframes blink{0%,80%,100%{opacity:.15}85%,95%{opacity:1}}"
        ".bl{animation:blink 2.4s infinite}"
    )
    b = [f'<rect width="{W}" height="{H}" fill="url(#s)"/>', stars(r, 90, 260)]
    b.append('<circle cx="1260" cy="95" r="90" fill="url(#m)"/>')
    for i, (y, s, d) in enumerate([(80, 1.2, 90), (150, 0.9, 120), (60, 0.7, 150)]):
        b.append(f'<g class="cl" style="animation-duration:{d}s;animation-delay:-{d * i / 3 + 20:.0f}s">{cloud(0, y, s, "#4a3f78", 0.45)}</g>')
    b.append(skyline(r, 470, 120, 230, "#1d1840"))
    b.append(skyline(r, 500, 70, 190, "#0c0a1f", windows=(14, 18), win_colors=("#ffd66b", "#ffe9a8", "#9fd3ff"), lit=0.3))
    for x in (300, 870, 1390):
        b.append(f'<circle class="bl" cx="{x}" cy="{r.randint(230, 290)}" r="3.5" fill="#ff4d4d" style="animation-delay:-{r.uniform(0, 2):.1f}s"/>')
    return svg("".join(b), style, defs)


def city_sunset(r):
    defs = (
        '<linearGradient id="s" x1="0" y1="0" x2="0" y2="1">'
        '<stop offset="0" stop-color="#2c2a6b"/><stop offset=".45" stop-color="#c2477a"/><stop offset=".75" stop-color="#f7915b"/><stop offset="1" stop-color="#ffd28a"/></linearGradient>'
        '<radialGradient id="sun"><stop offset=".45" stop-color="#ffe8a3"/><stop offset=".5" stop-color="#ffd27a" stop-opacity=".6"/><stop offset="1" stop-color="#ffb36b" stop-opacity="0"/></radialGradient>'
    )
    style = (
        "@keyframes pulse{0%,100%{transform:scale(1)}50%{transform:scale(1.06)}}"
        ".sun{transform-origin:center;animation:pulse 8s ease-in-out infinite}"
        "@keyframes drift{0%{transform:translateX(-400px)}100%{transform:translateX(2000px)}}"
        ".cl{animation:drift linear infinite}"
        "@keyframes fly{0%{transform:translate(-120px,0)}50%{transform:translate(800px,-40px)}100%{transform:translate(1750px,10px)}}"
        "@keyframes flap{0%,100%{transform:scaleY(1)}50%{transform:scaleY(-.6)}}"
        ".fl{animation:fly linear infinite}.w{animation:flap .7s ease-in-out infinite}"
        ".tw{animation:tw ease-in-out infinite}@keyframes tw{0%,100%{opacity:.3}50%{opacity:1}}"
    )
    b = [f'<rect width="{W}" height="{H}" fill="url(#s)"/>']
    b.append('<circle class="a sun" cx="800" cy="390" r="170" fill="url(#sun)"/>')
    for i, (y, s, d) in enumerate([(110, 1.3, 110), (190, 1.0, 85), (70, 0.8, 140)]):
        b.append(f'<g class="cl" style="animation-duration:{d}s;animation-delay:-{d * (i + 1) / 4:.0f}s">{cloud(0, y, s, "#ffd1dc", 0.35)}</g>')
    for i in range(7):
        d = r.uniform(24, 34)
        y = r.randint(120, 230)
        s = r.uniform(0.6, 1.1)
        b.append(
            f'<g class="fl" style="animation-duration:{d:.0f}s;animation-delay:-{r.uniform(0, d):.1f}s"><g transform="translate(0 {y}) scale({s:.2f})">'
            f'<path class="a w" style="animation-delay:-{r.uniform(0, .7):.2f}s" d="M-14 0 Q-7 -8 0 0 Q7 -8 14 0" stroke="#2a1838" stroke-width="2.5" fill="none"/></g></g>'
        )
    b.append(skyline(r, 470, 110, 220, "#6b2f5f"))
    b.append(skyline(r, 500, 60, 170, "#2a1235", windows=(14, 18), win_colors=("#ffcf7a",), lit=0.18))
    return svg("".join(b), style, defs)


def snowfall(r):
    defs = (
        '<linearGradient id="s" x1="0" y1="0" x2="0" y2="1">'
        '<stop offset="0" stop-color="#0f2447"/><stop offset="1" stop-color="#3f6e9e"/></linearGradient>'
    )
    style = (
        "@keyframes fall{0%{transform:translate(0,-40px)}100%{transform:translate(var(--dx),560px)}}"
        ".fl{animation:fall linear infinite}"
        ".star{animation:tw ease-in-out infinite}@keyframes tw{0%,100%{opacity:.2}50%{opacity:.9}}"
    )
    b = [f'<rect width="{W}" height="{H}" fill="url(#s)"/>', stars(r, 40, 200)]
    b.append('<path d="M0 420 Q300 360 650 410 T1250 395 T1600 380 V500 H0Z" fill="#d9e7f5"/>')
    b.append('<path d="M0 460 Q400 420 800 455 T1600 440 V500 H0Z" fill="#f4f9ff"/>')
    for _ in range(16):
        x = r.randint(0, W)
        base = r.randint(420, 470)
        h = r.randint(60, 130)
        w = h * 0.45
        b.append(f'<path d="M{x} {base - h} L{f(x - w / 2)} {base} L{f(x + w / 2)} {base}Z" fill="#163a35"/>')
        b.append(f'<path d="M{x} {base - h} L{f(x - w / 5)} {f(base - h * .55)} L{f(x + w / 5)} {f(base - h * .55)}Z" fill="#fff" opacity=".75"/>')
    for _ in range(70):
        x = r.randint(-50, W)
        rad = r.choice([1.5, 2, 2.5, 3, 4])
        d = r.uniform(9, 18) * (3 / rad) ** 0.3
        dx = r.randint(-80, 120)
        b.append(
            f'<circle class="fl" style="--dx:{dx}px;animation-duration:{d:.1f}s;animation-delay:-{r.uniform(0, d):.1f}s" '
            f'cx="{x}" cy="0" r="{rad}" fill="#fff" opacity="{r.uniform(.6, 1):.2f}"/>'
        )
    return svg("".join(b), style, defs)


def aurora(r):
    defs = (
        '<linearGradient id="s" x1="0" y1="0" x2="0" y2="1">'
        '<stop offset="0" stop-color="#020617"/><stop offset="1" stop-color="#0b2a3c"/></linearGradient>'
        '<linearGradient id="g1" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3cff9e" stop-opacity="0"/><stop offset=".6" stop-color="#3cff9e" stop-opacity=".55"/><stop offset="1" stop-color="#3cff9e" stop-opacity="0"/></linearGradient>'
        '<linearGradient id="g2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#9b5cff" stop-opacity="0"/><stop offset=".6" stop-color="#9b5cff" stop-opacity=".45"/><stop offset="1" stop-color="#46d6ff" stop-opacity="0"/></linearGradient>'
        '<filter id="b"><feGaussianBlur stdDeviation="14"/></filter>'
    )
    style = (
        "@keyframes wave{0%,100%{transform:translateX(-60px) skewX(-8deg)}50%{transform:translateX(60px) skewX(8deg)}}"
        "@keyframes fade{0%,100%{opacity:.55}50%{opacity:1}}"
        ".au{animation:wave 14s ease-in-out infinite,fade 7s ease-in-out infinite}"
        ".star{animation:tw ease-in-out infinite}@keyframes tw{0%,100%{opacity:.2}50%{opacity:1}}"
        "@keyframes shoot{0%,88%{transform:translate(0,0);opacity:0}90%{opacity:1}100%{transform:translate(-500px,220px);opacity:0}}"
        ".sh{animation:shoot 11s linear infinite}"
    )
    b = [f'<rect width="{W}" height="{H}" fill="url(#s)"/>', stars(r, 120, 420)]
    b.append(
        '<g filter="url(#b)">'
        '<path class="a au" d="M-100 260 C200 120 400 300 700 170 S1200 80 1700 200 L1700 330 C1300 220 1000 380 700 300 S200 360 -100 380Z" fill="url(#g1)"/>'
        '<path class="a au" style="animation-delay:-5s,-3s" d="M-100 200 C250 90 500 220 800 110 S1300 60 1700 140 L1700 230 C1300 170 1000 260 800 210 S300 260 -100 290Z" fill="url(#g2)"/>'
        "</g>"
    )
    b.append('<g class="sh"><line x1="1300" y1="60" x2="1360" y2="34" stroke="#fff" stroke-width="2" stroke-linecap="round"/></g>')
    b.append('<path d="M0 440 L120 380 L230 430 L380 350 L520 420 L700 370 L860 430 L1020 360 L1180 425 L1340 375 L1480 420 L1600 390 V500 H0Z" fill="#06121c"/>')
    return svg("".join(b), style, defs)


def main():
    os.makedirs(OUT, exist_ok=True)
    for name, fn in [("aquarium", aquarium), ("city-night", city_night), ("city-sunset", city_sunset), ("snowfall", snowfall), ("northern-lights", aurora)]:
        data = fn(random.Random(name))
        with open(os.path.join(OUT, f"{name}.svg"), "w") as fh:
            fh.write(data)
        print(f"{name}.svg {len(data) / 1024:.1f} KB")


if __name__ == "__main__":
    main()
