#!/bin/sh
# Regenerate the Breeze application-icon rasters from the SVG master.
#
# The master draws the tile alone, filling its canvas, because platforms frame
# app icons differently. macOS gives app icons a clear margin — the 1024 px
# rasters keep the tile at 900 px, slightly larger than Apple's 824 px grid so
# the Dock icon sits at the same visual size as neighbouring third-party apps —
# while Windows and Linux draw icon files without a framing margin, so their
# rasters are full-bleed. The master therefore holds the tile alone and this
# script adds whichever canvas each consumer expects.
#
# The system SVG renderer — the one QuickLook uses — draws the file, because it is
# the only renderer available here that reproduces the tile's rounded corners as
# curves: ImageMagick's own SVG renderer flattens each corner into straight
# segments, which deviates by up to 3.8 px on a 1024 px arc and leaves the tile
# looking cut off. ImageMagick is therefore used for channel arithmetic and the ICO
# container only, never to draw the artwork.
#
# QuickLook composites onto an opaque background, so the transparent frame survives
# only as the difference between two renders of the same size:
# `alpha = 255 - (over white - over black)` and `colour = over black / alpha`,
# which recovers the authored colours exactly and leaves every transparent pixel at
# zero. The two renders also have to come from one graphical session, so this
# script needs a logged-in Mac and cannot run over a plain SSH connection.
#
# Requirements: macOS with QuickLook (`qlmanage`, `iconutil`) and ImageMagick 7.
set -eu
cd "$(dirname "$0")/.."

BRAND=assets/brand
MASTER=$BRAND/breeze-icon.svg
WORK=target/brand-icons
# The master canvas is 1024 px and its tile fills it; artwork shares below are
# expressed in 1024ths of the output canvas.
CANVAS_PX=1024
# Apple's grid keeps 824 px of the 1024 px canvas for the tile. Many Dock
# neighbours fill about 90 percent, so Breeze settles between the two at 900 px
# instead of reading smaller than the apps beside it.
MACOS_ARTWORK_PX=900
# Windows target-size icons and Linux hicolor icons are drawn without padding.
FULL_ARTWORK_PX=$CANVAS_PX
# macOS representations as "pixels:iconset file name".
ICNS_ENTRIES="16:icon_16x16 32:icon_16x16@2x 32:icon_32x32 64:icon_32x32@2x \
128:icon_128x128 256:icon_128x128@2x 256:icon_256x256 512:icon_256x256@2x \
512:icon_512x512 1024:icon_512x512@2x"
# Every macOS pixels size that appears in the iconset.
MACOS_SIZES="16 32 64 128 256 512 1024"
# Windows representations, largest first: the ICO container order follows this
# list. These cover every titlebar, taskbar and Start size Windows requests at
# the scale factors listed in Microsoft's Win32 icon guidance.
ICO_SIZES="256 128 96 80 72 64 60 48 40 36 32 30 24 20 16"

for tool in magick iconutil qlmanage awk sed; do
	if ! command -v "$tool" >/dev/null 2>&1; then
		echo "brand-icons: $tool is required" >&2
		exit 1
	fi
done

rm -rf "$WORK"
mkdir -p "$WORK/Breeze.iconset" "$WORK/svg" "$WORK/png"

# Centering the tile on a canvas that keeps `artwork` of `canvas` pixels for it
# widens the master viewBox by (canvas / artwork - 1) around the tile's center.
macos_geometry=$(awk -v artwork="$MACOS_ARTWORK_PX" -v canvas="$CANVAS_PX" 'BEGIN {
	side = canvas * canvas / artwork
	margin = (side - canvas) / 2
	printf "%.5f %.5f %.5f %.5f %.5f %.5f", -margin, -margin, side, side, -margin, -margin
}')
set -- $macos_geometry
macos_viewbox="$1 $2 $3 $4"
macos_rect="x=\"$5\" y=\"$6\" width=\"$3\" height=\"$4\""
full_viewbox="0 0 $CANVAS_PX $CANVAS_PX"
full_rect="x=\"0\" y=\"0\" width=\"$CANVAS_PX\" height=\"$CANVAS_PX\""

# render <slug> <pixels> <viewbox> <rect>
#
# Draw the master at exactly that size, once over white and once over black, and
# recover the straight-alpha raster into $WORK/png. The size comes from QuickLook's
# own thumbnail size rather than from the master's width and height: declaring a
# size that matches the request makes QuickLook render the artwork smaller than
# the canvas, so the master is always rendered exactly as authored.
render() {
	slug=$1
	pixels=$2
	viewbox=$3
	rect=$4
	# `$rect` covers the selected viewBox, so the transparent frame shows up as
	# pure compositing background.
	sed -e "s|viewBox=\"[^\"]*\"|viewBox=\"$viewbox\"|" \
		-e "s|<g transform|<rect $rect fill=\"#FFFFFF\"/>\n  <g transform|" \
		"$MASTER" >"$WORK/svg/white-$slug-$pixels.svg"
	sed -e "s|viewBox=\"[^\"]*\"|viewBox=\"$viewbox\"|" \
		-e "s|<g transform|<rect $rect fill=\"#000000\"/>\n  <g transform|" \
		"$MASTER" >"$WORK/svg/black-$slug-$pixels.svg"
	qlmanage -t -s "$pixels" -o "$WORK/svg" \
		"$WORK/svg/white-$slug-$pixels.svg" "$WORK/svg/black-$slug-$pixels.svg" >/dev/null 2>&1
	for background in white black; do
		thumbnail="$WORK/svg/$background-$slug-$pixels.svg.png"
		if [ ! -f "$thumbnail" ]; then
			echo "brand-icons: QuickLook produced no $pixels px $background render" >&2
			exit 1
		fi
	done
	# The two composites differ only by the tile's coverage, because the black
	# render is the premultiplied colour: white - black = 255 - alpha.
	magick "$WORK/svg/white-$slug-$pixels.svg.png" -alpha off \
		"$WORK/svg/black-$slug-$pixels.svg.png" -alpha off \
		-compose MinusSrc -composite -colorspace Gray -negate "$WORK/svg/alpha-$slug-$pixels.png"
	# Dividing the premultiplied colour by that alpha un-premultiplies it, which is
	# what keeps charcoal and ivory at their authored values on antialiased edges.
	magick "$WORK/svg/black-$slug-$pixels.svg.png" -alpha off "$WORK/svg/alpha-$slug-$pixels.png" \
		-compose DivideSrc -composite -alpha off "$WORK/svg/color-$slug-$pixels.png"
	# `-strip` drops the date and profile chunks ImageMagick would otherwise write,
	# so the same master produces byte-identical rasters on every run and no local
	# timestamp reaches a release asset.
	magick "$WORK/svg/color-$slug-$pixels.png" "$WORK/svg/alpha-$slug-$pixels.png" -alpha off \
		-compose CopyOpacity -composite -strip "png32:$WORK/png/$slug-$pixels.png"
}

for pixels in $MACOS_SIZES; do
	render macos "$pixels" "$macos_viewbox" "$macos_rect"
done
for pixels in $ICO_SIZES; do
	render windows "$pixels" "$full_viewbox" "$full_rect"
done

# macOS app icon. `bundle-macos.sh` and `release.py` ship this container.
for entry in $ICNS_ENTRIES; do
	cp "$WORK/png/macos-${entry%%:*}.png" "$WORK/Breeze.iconset/${entry#*:}.png"
done
iconutil -c icns "$WORK/Breeze.iconset" -o "$BRAND/Breeze.icns"

# Windows installer artwork and the executable resource.
ico_inputs=""
for pixels in $ICO_SIZES; do
	ico_inputs="$ico_inputs $WORK/png/windows-$pixels.png"
done
# shellcheck disable=SC2086
magick $ico_inputs "$BRAND/breeze.ico"

# Shipped rasters: the 1024 px macOS canvas (also what the About page decodes)
# and the full-bleed 256 px Linux desktop icon.
cp "$WORK/png/macos-$CANVAS_PX.png" "$BRAND/breeze-icon.png"
cp "$WORK/png/windows-256.png" "$BRAND/breeze-icon-256.png"

# Report what each raster actually contains, and fail when the artwork no longer
# covers the share its platform expects. A 50% alpha threshold measures the tile's
# rounded square; the two-pixel tolerance covers threshold rounding at small sizes.
failed=0
check() {
	file=$1
	artwork_px=$2
	canvas=$(magick "$file" -format '%w' info:)
	bbox=$(magick "$file" -alpha extract -threshold 50% -trim -format '%wx%h' info:)
	corner=$(magick "$file" -alpha extract -format '%[fx:int(255*u.p{0,0})]' info:)
	want=$(((canvas * artwork_px + CANVAS_PX / 2) / CANVAS_PX))
	printf '%-36s %5s px canvas  %-9s artwork  %4s px expected  corner alpha %s\n' \
		"$file" "$canvas" "$bbox" "$want" "$corner"
	if [ "$corner" != 0 ]; then
		echo "brand-icons: $file: canvas corner is not transparent" >&2
		failed=1
	fi
	for edge in "${bbox%x*}" "${bbox#*x}"; do
		if [ "$edge" -lt $((want - 2)) ] || [ "$edge" -gt $((want + 2)) ]; then
			echo "brand-icons: $file: artwork $bbox is not $want px" >&2
			failed=1
			break
		fi
	done
}

for pixels in $MACOS_SIZES; do
	check "$WORK/png/macos-$pixels.png" "$MACOS_ARTWORK_PX"
done
for pixels in $ICO_SIZES; do
	check "$WORK/png/windows-$pixels.png" "$FULL_ARTWORK_PX"
done
check "$BRAND/breeze-icon.png" "$MACOS_ARTWORK_PX"
check "$BRAND/breeze-icon-256.png" "$FULL_ARTWORK_PX"

for entry in $ICNS_ENTRIES; do
	[ -f "$WORK/Breeze.iconset/${entry#*:}.png" ] || {
		echo "brand-icons: iconset entry ${entry#*:} is missing" >&2
		failed=1
	}
done
ico_count=$(printf '%s\n' $ICO_SIZES | wc -l | tr -d ' ')
[ "$(magick identify "$BRAND/breeze.ico" | wc -l | tr -d ' ')" = "$ico_count" ] || {
	echo "brand-icons: the ICO container does not hold $ico_count images" >&2
	failed=1
}

if [ "$failed" != 0 ]; then
	exit 1
fi
printf 'brand-icons: regenerated %s, %s, %s and %s\n' \
	"$BRAND/breeze-icon.png" "$BRAND/Breeze.icns" "$BRAND/breeze.ico" "$BRAND/breeze-icon-256.png"
