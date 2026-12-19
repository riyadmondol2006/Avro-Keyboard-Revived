# Keyboard pictures of the settings window

Shown on the "Typing style" page under the chosen fixed keyboard, so people
can see which letter is on which key. One file per built-in layout id.

They are small copies of `assets/layout-images/<id>-normal.png` (repository
root, from the original Avro Keyboard): same size, reduced to 32 colours
without dithering, which keeps the letters sharp at about 65 KB per picture.
The program keeps them compressed and the renderer decodes one only while it
is on screen.

To make them again (ImageMagick 7):

```sh
for id in avro-easy bornona munir-optima national-jatiya probhat; do
  magick assets/layout-images/$id-normal.png -strip -dither None -colors 32 \
    -define png:compression-level=9 -define png:exclude-chunks=all \
    PNG8:crates/avro-app/assets/layouts/$id.png
done
```

`../icon-128.png` (the logo in the window) is `../icon-256.png` scaled down
the same way: `magick icon-256.png -strip -resize 128x128 -depth 8 PNG32:icon-128.png`.
