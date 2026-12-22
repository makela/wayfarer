# Makes the photos of the directory $1 ready to serve, into the directory $2:
# at most 1200 px (twice the content column), converted to sRGB and without
# metadata such as GPS locations. The names stay the same, so pages keep
# referring to them as before. Only JPEG and PNG, as a test in src/assets.rs
# and prepare-content make sure. A photo already made since its original
# changed is kept, and one whose original is gone is removed.
set -euo pipefail
in=$1
mkdir -p "$2"
out=$(realpath "$2")

shopt -s nullglob nocaseglob
for image in "$in"/*.jpg "$in"/*.jpeg "$in"/*.png; do
  name=$(basename "$image")
  if [ "$out/$name" -nt "$image" ]; then
    continue
  fi
  case "$name" in
    *.[pP][nN][gG])
      options="keep=none,compression=9"
      # Keep icons drawn with few colours small: save them with a palette again.
      if [ "$(vipsheader -f palette "$image" 2>/dev/null)" = 1 ]; then
        options="$options,palette,Q=100"
      fi
      ;;
    *) options="Q=80,keep=none,optimize_coding,interlace" ;;
  esac
  # The output path is absolute: vipsthumbnail would otherwise write next to
  # the input file.
  vipsthumbnail "$image" --size '1200x1200>' --export-profile srgb \
    -o "$out/$name[$options]"
done
for made in "$out"/*; do
  if [ ! -e "$in/$(basename "$made")" ]; then
    rm "$made"
  fi
done
