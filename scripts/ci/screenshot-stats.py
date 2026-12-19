"""CI helper: says whether a screenshot shows Smithbox's home screen, by counting its colours.

The home screen has a "Welcome to Smithbox" heading in yellow and a dark grey background (about #262626). A
screenshot with neither shows that nothing was drawn, or that something else covers the window.
Usage: python3 screenshot-stats.py screenshot.png
"""
import sys

from PIL import Image


def main(path):
    image = Image.open(path).convert("RGB")
    width, height = image.size
    total = width * height
    yellow = grey = 0
    # One entry per distinct colour, so a Retina screenshot is still quick
    for count, (r, g, b) in image.getcolors(total):
        if r > 160 and g > 160 and b < 100:
            yellow += count
        elif 28 <= r <= 48 and 28 <= g <= 48 and 28 <= b <= 48:
            grey += count
    grey_share = 100.0 * grey / total
    verdict = "looks like the Smithbox UI" if yellow > 50 and grey_share > 3 else "doesn't look like the Smithbox UI"
    print(f"{verdict}: {yellow} yellow text pixels, {grey_share:.0f}% dark grey ({width}x{height})")


if __name__ == "__main__":
    main(sys.argv[1])
