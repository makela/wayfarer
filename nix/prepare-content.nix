# prepare-content <content directory> <output directory>: checks that the
# posts load with this version of the site, and copies them into the output
# with their photos made ready to serve, see resize-images.sh. The output is
# what the server's contentDir gets; made again, only what changed is
# redone, so rsync copies only that. From the content's clone:
#
#   nix run github:makela/wayfarer#prepare-content -- . .build
{
  lib,
  writeShellApplication,
  coreutils,
  rsync,
  vips,
  site,
}:
writeShellApplication {
  name = "prepare-content";
  runtimeInputs = [
    coreutils
    rsync
    vips
  ];
  text = ''
    if [ $# -ne 2 ]; then
      echo "usage: prepare-content <content directory> <output directory>" >&2
      exit 2
    fi
    content=$(realpath "$1")
    out=$2

    # The photos are served as they are, so only the formats made smaller.
    others=$(find "$content/img" -mindepth 1 -not -iname '*.jpg' -not -iname '*.jpeg' -not -iname '*.png')
    if [ -n "$others" ]; then
      echo "Only JPEG and PNG photos, directly in img/; convert or move these:" >&2
      echo "$others" >&2
      exit 1
    fi

    # Fails, and tells why, if the site wouldn't start with these posts.
    CONTENT_DIR="$content" STATIC_DIR=${site}/share/taichiwayfarer/dist RUST_LOG=taichiwayfarer=info \
      ${lib.getExe site} check

    mkdir -p "$out"
    rsync -rt --delete "$content/posts/" "$out/posts/"
    cp -p "$content/posts.toml" "$out/posts.toml"
    bash ${./resize-images.sh} "$content/img" "$out/img"
    echo "Ready in $out"
  '';
}
