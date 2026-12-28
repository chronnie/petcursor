# SPDX-License-Identifier: GPL-3.0-or-later
# Draws docs/demo.gif from target/demo.json, and docs/cats.png. Needs Pillow.
# usage: tools/bundle_brain.sh && node tools/make_demo.js && python3 tools/make_demo.py
import json
from pathlib import Path
from PIL import Image, ImageDraw, ImageOps

ROOT = Path(__file__).resolve().parent.parent
SIZE, CATS = 96, ("ginger", "calico")
scales = json.loads((ROOT / "assets/scales.json").read_text())
demo = json.loads((ROOT / "target/demo.json").read_text())


def cat_image(cat, name, mirrored):
    sprite = name.rsplit("-", 1)[0]
    side = round(SIZE * scales.get(sprite, 1))
    image = Image.open(ROOT / f"assets/{cat}/{name}.png").convert("RGBA").resize((side, side), Image.LANCZOS)
    return ImageOps.mirror(image) if mirrored else image


frames = []
for moment in demo["scene"]:
    frame = Image.new("RGBA", (demo["WIDTH"], demo["HEIGHT"]), (236, 240, 245, 255))
    for cat, (index, mirrored, x, y, _) in zip(CATS, moment["cats"]):
        image = cat_image(cat, demo["names"][index], mirrored)
        # Scaling keeps the paws, at 300/384 of the height, on the ground
        top = y + SIZE * (300 / 384 - 0.5) - image.height * 300 / 384
        frame.alpha_composite(image, (max(0, round(x - image.width / 2)), max(0, round(top))))
    x, y = moment["pointer"]
    arrow = [(0, 0), (0, 17), (4, 13), (7, 20), (10, 19), (7, 12), (12, 12)]
    ImageDraw.Draw(frame).polygon([(x + a, y + b) for a, b in arrow], fill="black", outline="white")
    frames.append(frame.convert("RGB").quantize(96, dither=Image.Dither.NONE))
frames[0].save(ROOT / "docs/demo.gif", save_all=True, append_images=frames[1:], duration=demo["delay"], loop=0, optimize=True)

poses = ["right-0", "groom-0", "jump-0", "swipe-2", "sleep-0"]
sheet = Image.new("RGBA", (192 * len(poses), 192 * len(CATS)))
for row, cat in enumerate(CATS):
    for column, pose in enumerate(poses):
        sheet.alpha_composite(Image.open(ROOT / f"assets/{cat}/{pose}.png").convert("RGBA"), (column * 192, row * 192))
sheet.crop(sheet.getbbox()).save(ROOT / "docs/cats.png")
