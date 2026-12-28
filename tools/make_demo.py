# SPDX-License-Identifier: GPL-3.0-or-later
# Draws docs/demo.gif and docs/pets.png. Needs Rust, and Python with Pillow.
import os
import re
import struct
import subprocess
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, ImageOps

ROOT = Path(__file__).resolve().parent.parent
os.chdir(ROOT)


def run(package, example, *args):
    subprocess.check_call(["cargo", "run", "-q", "--release", "-p", package, "--example", example, "--", *args])


def make_demo(folder):
    run("petcursor-pets", "demo", f"{folder}/demo")
    data = Path(folder, "demo").read_bytes()
    width, height, side, pets = map(int, struct.unpack_from("<4d", data))
    # Every moment has two numbers for the pointer, six for each pet, and their pictures
    moments = (len(data) - 32) // ((2 + 6 * pets) * 8 + pets * side * side * 4)
    numbers = struct.unpack_from(f"<{moments * (2 + 6 * pets)}d", data, 32)
    pictures = 32 + len(numbers) * 8
    frames = []
    for m in range(moments):
        frame = Image.new("RGBA", (width, height), (236, 240, 245, 255))
        x, y, *rest = numbers[m * (2 + 6 * pets):][:2 + 6 * pets]
        for i in range(pets):
            px, py, size, scale, anchor, mirrored = rest[i * 6:][:6]
            at = pictures + (m * pets + i) * side * side * 4
            image = Image.frombytes("RGBA", (side, side), data[at:at + side * side * 4])
            n = round(size * scale)
            image = (ImageOps.mirror(image) if mirrored else image).resize((n, n), Image.LANCZOS)
            left, top = round(px - n / 2), round(py + size * (anchor - 0.5) - n * anchor)
            layer = Image.new("RGBA", frame.size)
            layer.paste(image, (left, top))
            frame.alpha_composite(layer)
        arrow = [(0, 0), (0, 17), (4, 13), (7, 20), (10, 19), (7, 12), (12, 12)]
        ImageDraw.Draw(frame).polygon([(x + a, y + b) for a, b in arrow], fill="black", outline="white")
        frames.append(frame.convert("RGB").quantize(128, dither=Image.Dither.NONE))
    frames[0].save("docs/demo.gif", save_all=True, append_images=frames[1:], duration=83, loop=0, optimize=True)


def make_pets(folder):
    source = Path("crates/art/src/lib.rs").read_text()
    names = re.findall(r'\("([^"]+)", look\(', source)
    poses = ["jump-0", "groom-0", "right-0", "jump-0", "swipe-2", "jump-0"] * 2
    cell, columns = 192, 6
    sheet = Image.new("RGB", (columns * cell, len(names) // columns * (cell + 6) + 16), (226, 234, 242))
    draw = ImageDraw.Draw(sheet)
    font = ImageFont.load_default(15)
    for k, (name, pose) in enumerate(zip(names, poses)):
        run("petcursor-art", "sheet", name, f"{folder}/pet", pose)
        image = Image.frombytes("RGBA", (cell, cell), Path(folder, "pet").read_bytes())
        image = image.crop(image.getbbox())
        x, y = k % columns * cell, k // columns * (cell + 6)
        sheet.paste(image, (x + (cell - image.width) // 2, y + 168 - image.height), image)
        draw.text((x + cell / 2, y + 184), name, font=font, fill=(50, 60, 75), anchor="mm")
    sheet.save("docs/pets.png")


with tempfile.TemporaryDirectory() as folder:
    make_demo(folder)
    make_pets(folder)
