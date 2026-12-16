#!/usr/bin/env python3
"""
Generate the original Linear-inspired minimal geometric robot 8x7 sprite sheet
for SitReminder v3.0.0.

Output: src/assets/default-pet-sprite.png (1024x896 RGBA, 8 cols x 7 rows, 128x128/cell)
Rows (Confirmo-compatible 8x7 layout):
  0: idle       (gentle hover + blink, lavender orb)
  1: happy      (standing: upbeat bounce, ^ ^ eyes, waving paws)
  2: excited    (goal reached: celebratory hop, gleaming eyes, minimal geometric sparks)
  3: sleepy     (away/paused/DND: low resting hover, - - eyes, floating z/Z)
  4: working    (sitting: attentive lean, green orb, mini console, typing paws)
  5: alert      (prompted: energetic bounce, beckoning paws, pulsing ^ cue)
  6: dragging   (dragged: pendulum dangle tilt, surprised o o eyes, no ground shadow)
"""

import math
import os
from PIL import Image, ImageDraw, ImageFilter

COLS = 8
ROWS = 7
CELL = 128
SS = 3  # 3x supersampling -> 384x384 per cell
SCELL = CELL * SS


def rounded_rect_poly(cx: float, cy: float, w: float, h: float, r: float):
    """Not needed directly when using ImageDraw.rounded_rectangle on rotated canvas."""
    return [cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2]


def draw_glow_circle(canvas: Image.Image, cx: float, cy: float, radius: float, color, alpha: int):
    layer = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    d.ellipse([cx - radius, cy - radius, cx + radius, cy + radius], fill=(*color[:3], alpha))
    layer = layer.filter(ImageFilter.GaussianBlur(radius * 0.45))
    canvas.alpha_composite(layer)


def draw_spark_diamond(d: ImageDraw.ImageDraw, cx: float, cy: float, r: float, fill):
    pts = [(cx, cy - r), (cx + r * 0.72, cy), (cx, cy + r), (cx - r * 0.72, cy)]
    d.polygon(pts, fill=fill)


def draw_z_glyph(d: ImageDraw.ImageDraw, x: float, y: float, size: float, width: float, fill):
    d.line([(x, y), (x + size, y), (x, y + size), (x + size, y + size)], fill=fill, width=int(round(width)), joint="curve")


def draw_chevron_up(d: ImageDraw.ImageDraw, cx: float, cy: float, w: float, h: float, width: float, fill):
    d.line(
        [(cx - w / 2, cy + h / 2), (cx, cy - h / 2), (cx + w / 2, cy + h / 2)],
        fill=fill,
        width=int(round(width)),
        joint="curve",
    )


def render_frame(row: int, col: int) -> Image.Image:
    t = col / COLS  # 0.0 .. 0.875
    tau = 2.0 * math.pi * t
    sin1 = math.sin(tau)
    cos1 = math.cos(tau)
    sin2 = math.sin(2.0 * tau)

    # Outer cell canvas
    cell_img = Image.new("RGBA", (SCELL, SCELL), (0, 0, 0, 0))

    # Ground shadow (suppressed during dragging)
    if row != 6:
        shadow_scale = 1.0
        shadow_alpha = 62
        if row == 1:
            hop = abs(sin1)
            shadow_scale = 1.0 - 0.14 * hop
            shadow_alpha = int(60 - 16 * hop)
        elif row == 2:
            hop = max(0.0, sin2)
            shadow_scale = 1.0 - 0.18 * hop
            shadow_alpha = int(60 - 20 * hop)
        elif row == 3:
            shadow_scale = 1.06 + 0.03 * sin1
            shadow_alpha = 72
        elif row == 5:
            hop = max(0.0, sin2)
            shadow_scale = 1.0 - 0.14 * hop
            shadow_alpha = int(60 - 16 * hop)

        sh_layer = Image.new("RGBA", (SCELL, SCELL), (0, 0, 0, 0))
        sd = ImageDraw.Draw(sh_layer)
        sw = 134 * shadow_scale
        sh = 22 * shadow_scale
        sx = SCELL / 2
        sy = 338
        sd.ellipse([sx - sw / 2, sy - sh / 2, sx + sw / 2, sy + sh / 2], fill=(5, 6, 10, shadow_alpha))
        sh_layer = sh_layer.filter(ImageFilter.GaussianBlur(7))
        cell_img.alpha_composite(sh_layer)

    # Robot local sprite layer (rotated around center for tilt/dangle)
    bot = Image.new("RGBA", (SCELL, SCELL), (0, 0, 0, 0))
    d = ImageDraw.Draw(bot)

    cx = SCELL / 2
    cy = 206.0
    tilt_deg = 0.0

    # Motion offsets per row
    if row == 0:  # idle
        cy += -5.5 * sin1
        tilt_deg = 1.2 * sin1
    elif row == 1:  # happy (standing)
        hop = abs(sin1)
        cy += -16.0 * hop + 3.0
        tilt_deg = 4.2 * cos1
    elif row == 2:  # excited (goal reached)
        hop = max(0.0, sin2)
        cy += -22.0 * hop + 4.0
        tilt_deg = 5.8 * sin1
    elif row == 3:  # sleepy
        cy += 16.0 + 3.0 * sin1
        tilt_deg = -3.0 + 1.4 * cos1
    elif row == 4:  # working (sitting)
        cy += 4.0 - 2.0 * abs(sin2)
        tilt_deg = 1.8
    elif row == 5:  # alert (prompted)
        hop = abs(sin2)
        cy += -18.0 * hop + 2.0
        tilt_deg = 3.5 * sin1
    elif row == 6:  # dragging
        cy += -12.0 + 5.0 * cos1
        tilt_deg = 9.5 * sin1

    # Status orb color
    if row == 4:
        orb_color = (39, 166, 68, 255)  # semantic success green
        orb_glow = (39, 166, 68)
    elif row in (1, 2, 5):
        orb_color = (130, 143, 255, 255)  # primary hover lavender
        orb_glow = (130, 143, 255)
    elif row == 3:
        orb_color = (122, 127, 173, 220)  # muted sleepy lavender
        orb_glow = (122, 127, 173)
    else:
        orb_color = (94, 106, 210, 255)  # Linear primary lavender
        orb_glow = (94, 106, 210)

    # Antenna (slight secondary lag)
    ant_sway = 0.0
    if row == 6:
        ant_sway = -11.0 * sin1
    elif row in (1, 2, 5):
        ant_sway = -4.0 * cos1

    head_w = 178.0
    head_h = 136.0
    head_y = cy - 10.0
    head_top = head_y - head_h / 2
    head_bot = head_y + head_h / 2

    # Antenna stem
    stem_x0 = cx
    stem_y0 = head_top + 4
    stem_x1 = cx + ant_sway
    stem_y1 = head_top - 32
    d.line([(stem_x0, stem_y0), (stem_x1, stem_y1)], fill=(12, 13, 17, 220), width=11)
    d.line([(stem_x0, stem_y0), (stem_x1, stem_y1)], fill=(155, 162, 178, 255), width=6)

    # Antenna orb glow + core
    glow_alpha = 115 if row in (2, 5) else (55 if row == 3 else 85)
    draw_glow_circle(bot, stem_x1, stem_y1 - 4, 24, orb_glow, glow_alpha)
    d = ImageDraw.Draw(bot)
    orb_r = 12.5 if row != 5 else 12.5 + 1.5 * abs(sin2)
    d.ellipse(
        [stem_x1 - orb_r - 2.5, stem_y1 - 4 - orb_r - 2.5, stem_x1 + orb_r + 2.5, stem_y1 - 4 + orb_r + 2.5],
        fill=(12, 13, 18, 220),
    )
    d.ellipse(
        [stem_x1 - orb_r, stem_y1 - 4 - orb_r, stem_x1 + orb_r, stem_y1 - 4 + orb_r],
        fill=orb_color,
    )
    d.ellipse(
        [stem_x1 - orb_r * 0.48, stem_y1 - 4 - orb_r * 0.55, stem_x1 + orb_r * 0.12, stem_y1 - 4 + orb_r * 0.05],
        fill=(255, 255, 255, 145),
    )

    # Compact lower torso / base pod
    torso_w = 104.0
    torso_h = 48.0
    torso_y = head_bot + 16.0
    if row == 6:
        torso_y += 4.0

    # Outer dark halo + body chassis for torso
    d.rounded_rectangle(
        [cx - torso_w / 2 - 3, torso_y - torso_h / 2 - 3, cx + torso_w / 2 + 3, torso_y + torso_h / 2 + 3],
        radius=26,
        fill=(8, 9, 12, 110),
    )
    d.rounded_rectangle(
        [cx - torso_w / 2, torso_y - torso_h / 2, cx + torso_w / 2, torso_y + torso_h / 2],
        radius=23,
        fill=(30, 33, 41, 255),
        outline=(118, 124, 142, 130),
        width=3,
    )
    # Subtle chest indicator bar on torso
    chest_color = orb_color if row != 3 else (122, 127, 173, 130)
    d.rounded_rectangle(
        [cx - 18, torso_y + 1, cx + 18, torso_y + 7],
        radius=3,
        fill=chest_color,
    )

    # Side ear/pod accents on head
    for side in (-1, 1):
        ex = cx + side * (head_w / 2 + 3)
        ey = head_y + 2
        d.rounded_rectangle(
            [ex - 9, ey - 22, ex + 9, ey + 22],
            radius=9,
            fill=(10, 11, 15, 140),
        )
        d.rounded_rectangle(
            [ex - 7, ey - 19, ex + 7, ey + 19],
            radius=7,
            fill=(36, 39, 48, 255),
            outline=(132, 138, 156, 130),
            width=2,
        )

    # Head chassis (outer halo -> matte charcoal squircle -> crisp rim -> top inner sheen)
    d.rounded_rectangle(
        [cx - head_w / 2 - 3.5, head_top - 3.5, cx + head_w / 2 + 3.5, head_bot + 3.5],
        radius=50,
        fill=(8, 9, 13, 115),
    )
    d.rounded_rectangle(
        [cx - head_w / 2, head_top, cx + head_w / 2, head_bot],
        radius=47,
        fill=(30, 33, 41, 255),
        outline=(128, 134, 152, 138),
        width=3,
    )
    # Subtle top inner highlight rim
    d.arc(
        [cx - head_w / 2 + 10, head_top + 6, cx + head_w / 2 - 10, head_top + 56],
        start=196,
        end=344,
        fill=(255, 255, 255, 48),
        width=3,
    )

    # Recessed obsidian visor
    vw = 136.0
    vh = 84.0
    vy = head_y + 3.0
    d.rounded_rectangle(
        [cx - vw / 2, vy - vh / 2, cx + vw / 2, vy + vh / 2],
        radius=31,
        fill=(10, 11, 15, 255),
        outline=(255, 255, 255, 26),
        width=2,
    )

    # Visor subtle ambient reflection
    d.line(
        [(cx - vw / 2 + 24, vy - vh / 2 + 12), (cx + vw / 2 - 34, vy - vh / 2 + 12)],
        fill=(255, 255, 255, 24),
        width=3,
    )

    # Expressive eyes inside visor
    eye_dx = 30.0
    eye_y = vy - 1.0
    if row == 0:  # idle
        is_blink = col in (5,)
        half_blink = col == 6
        ew = 18.0
        eh = 4.0 if is_blink else (12.0 if half_blink else 26.0)
        for s in (-1, 1):
            ex = cx + s * eye_dx
            d.rounded_rectangle([ex - ew / 2, eye_y - eh / 2, ex + ew / 2, eye_y + eh / 2], radius=eh / 2, fill=(242, 244, 248, 255))
    elif row == 1:  # happy (^ ^ eyes + small smile)
        eye_col = (138, 150, 255, 255)
        for s in (-1, 1):
            ex = cx + s * eye_dx
            d.arc([ex - 14, eye_y - 11, ex + 14, eye_y + 15], start=200, end=340, fill=eye_col, width=7)
        d.arc([cx - 12, eye_y + 8, cx + 12, eye_y + 24], start=18, end=162, fill=(240, 242, 247, 210), width=5)
    elif row == 2:  # excited (gleaming large eyes + joyful smile)
        eye_col = (146, 158, 255, 255)
        for s in (-1, 1):
            ex = cx + s * eye_dx
            d.ellipse([ex - 13, eye_y - 14, ex + 13, eye_y + 12], fill=eye_col)
            d.ellipse([ex - 6, eye_y - 9, ex + 2, eye_y - 1], fill=(255, 255, 255, 235))
        d.arc([cx - 16, eye_y + 7, cx + 16, eye_y + 27], start=15, end=165, fill=(244, 246, 250, 235), width=5)
    elif row == 3:  # sleepy (- - resting eyes)
        for s in (-1, 1):
            ex = cx + s * eye_dx
            d.rounded_rectangle([ex - 13, eye_y + 2, ex + 13, eye_y + 8], radius=3, fill=(142, 148, 168, 230))
    elif row == 4:  # working (focused scanning eyes + subtle green pupil glow)
        scan = 4.5 * sin1
        for s in (-1, 1):
            ex = cx + s * eye_dx + scan
            d.rounded_rectangle([ex - 10, eye_y - 11, ex + 10, eye_y + 11], radius=9, fill=(235, 245, 239, 255))
            d.ellipse([ex - 4, eye_y - 4, ex + 4, eye_y + 4], fill=(39, 166, 68, 220))
    elif row == 5:  # alert (bright wide eyes + alert mouth)
        eye_col = (142, 155, 255, 255)
        for s in (-1, 1):
            ex = cx + s * eye_dx
            d.rounded_rectangle([ex - 11, eye_y - 15, ex + 11, eye_y + 13], radius=11, fill=eye_col)
            d.ellipse([ex - 5, eye_y - 9, ex + 2, eye_y - 2], fill=(255, 255, 255, 220))
        d.rounded_rectangle([cx - 8, eye_y + 15, cx + 8, eye_y + 22], radius=3.5, fill=(240, 242, 247, 220))
    elif row == 6:  # dragging (cute surprised o o eyes)
        for s in (-1, 1):
            ex = cx + s * eye_dx
            d.ellipse([ex - 12, eye_y - 12, ex + 12, eye_y + 12], outline=(240, 242, 248, 255), width=6)
        d.ellipse([cx - 6, eye_y + 13, cx + 6, eye_y + 23], outline=(208, 214, 224, 210), width=4)

    # Articulated floating pill-paws (left & right)
    def draw_paw(px: float, py: float, pw: float = 28.0, ph: float = 20.0):
        d.rounded_rectangle(
            [px - pw / 2 - 2.5, py - ph / 2 - 2.5, px + pw / 2 + 2.5, py + ph / 2 + 2.5],
            radius=ph / 2 + 2,
            fill=(8, 9, 12, 115),
        )
        d.rounded_rectangle(
            [px - pw / 2, py - ph / 2, px + pw / 2, py + ph / 2],
            radius=ph / 2,
            fill=(38, 41, 50, 255),
            outline=(146, 152, 170, 155),
            width=3,
        )

    paw_dx = 84.0
    paw_y_base = torso_y - 4.0
    if row == 0:  # idle
        draw_paw(cx - paw_dx, paw_y_base + 3.0 * cos1)
        draw_paw(cx + paw_dx, paw_y_base - 3.0 * cos1)
    elif row == 1:  # happy wave
        draw_paw(cx - paw_dx - 16, head_y + 20.0 - 20.0 * sin1)
        draw_paw(cx + paw_dx + 16, head_y + 20.0 + 20.0 * sin1)
    elif row == 2:  # excited both raised
        draw_paw(cx - paw_dx - 18, head_y - 4.0 - 14.0 * cos1)
        draw_paw(cx + paw_dx + 18, head_y - 4.0 - 14.0 * cos1)
    elif row == 3:  # sleepy resting low
        draw_paw(cx - paw_dx + 14, torso_y + 12.0)
        draw_paw(cx + paw_dx - 14, torso_y + 12.0)
    elif row == 4:  # working typing on holographic console
        # Subtle console bar in front of torso
        console_y = torso_y + 22.0
        d.rounded_rectangle(
            [cx - 64, console_y - 8, cx + 64, console_y + 8],
            radius=7,
            fill=(16, 20, 28, 225),
            outline=(39, 166, 68, 175),
            width=2,
        )
        d.rounded_rectangle([cx - 42, console_y - 2, cx + 10, console_y + 2], radius=2, fill=(39, 166, 68, 180))
        d.ellipse([cx + 34, console_y - 3, cx + 40, console_y + 3], fill=(130, 143, 255, 220))
        tap_l = -7.0 if sin2 > 0 else 2.0
        tap_r = 2.0 if sin2 > 0 else -7.0
        draw_paw(cx - 42, torso_y + 2.0 + tap_l, pw=26, ph=18)
        draw_paw(cx + 42, torso_y + 2.0 + tap_r, pw=26, ph=18)
    elif row == 5:  # alert beckoning up
        beck = abs(sin2)
        draw_paw(cx - paw_dx - 16, head_y + 6.0 - 24.0 * beck)
        draw_paw(cx + paw_dx + 16, head_y + 6.0 - 24.0 * beck)
    elif row == 6:  # dragging dangling paws
        draw_paw(cx - 32, torso_y + 30.0 + 9.0 * sin1, pw=24, ph=22)
        draw_paw(cx + 32, torso_y + 30.0 - 9.0 * sin1, pw=24, ph=22)

    # Rotate robot layer gently around center
    if abs(tilt_deg) > 0.05:
        bot = bot.rotate(tilt_deg, resample=Image.Resampling.BICUBIC, center=(cx, cy))

    cell_img.alpha_composite(bot)

    # Unrotated subtle floating cues (sparkles, Zzz, alert chevron)
    ov = Image.new("RGBA", (SCELL, SCELL), (0, 0, 0, 0))
    od = ImageDraw.Draw(ov)
    if row == 1:  # subtle minimal sparkle
        sp_a = int(130 + 95 * abs(sin1))
        draw_spark_diamond(od, cx + 96, 86 - 6 * sin1, 9, (130, 143, 255, sp_a))
    elif row == 2:  # celebratory geometric sparks
        a1 = int(170 + 75 * sin1)
        a2 = int(170 - 75 * sin1)
        draw_spark_diamond(od, cx - 106, 76 - 12 * abs(cos1), 10, (130, 143, 255, a1))
        draw_spark_diamond(od, cx + 108, 72 - 12 * abs(sin1), 10, (39, 166, 68, a2))
        od.ellipse([cx - 88, 126, cx - 78, 136], fill=(247, 248, 248, a2))
        od.ellipse([cx + 82, 122, cx + 92, 132], fill=(130, 143, 255, a1))
    elif row == 3:  # sleepy z / Z glyphs drifting upward
        drift = t * 34.0
        alpha_z1 = int(max(40, min(220, 220 - drift * 3.5)))
        draw_z_glyph(od, cx + 76, 126 - drift, 18, 4.5, (122, 127, 173, alpha_z1))
        drift2 = ((t + 0.5) % 1.0) * 34.0
        alpha_z2 = int(max(40, min(210, 210 - drift2 * 3.5)))
        draw_z_glyph(od, cx + 102, 98 - drift2, 24, 5.0, (138, 143, 152, alpha_z2))
    elif row == 5:  # alert pulsing upward chevron cue
        pulse = abs(sin2)
        chevy = 50.0 - 10.0 * pulse
        alpha_c = int(160 + 95 * pulse)
        draw_chevron_up(od, cx, chevy, 30, 13, 6.5, (130, 143, 255, alpha_c))

    cell_img.alpha_composite(ov)
    return cell_img.resize((CELL, CELL), Image.Resampling.LANCZOS)


def main():
    sheet = Image.new("RGBA", (COLS * CELL, ROWS * CELL), (0, 0, 0, 0))
    for r in range(ROWS):
        for c in range(COLS):
            frame = render_frame(r, c)
            sheet.paste(frame, (c * CELL, r * CELL))

    out_path = os.path.join(
        os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
        "src",
        "assets",
        "default-pet-sprite.png",
    )
    os.makedirs(os.path.dirname(out_path), exist_ok=True)
    sheet.save(out_path, "PNG", optimize=True)
    print(f"Generated {out_path} ({sheet.width}x{sheet.height})")


if __name__ == "__main__":
    main()
