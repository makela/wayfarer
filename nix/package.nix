# The blog server with its static files, ready to run with the posts of a
# content directory (CONTENT_DIR, see the README):
#   STATIC_DIR=$out/share/taichiwayfarer/dist
#
# Crane builds the cargo dependencies in their own derivation, so changing the
# blog's code or assets only rebuilds the blog itself.
{
  lib,
  pkgs,
  # The flake passes its crane input; elsewhere use the version in flake.lock.
  craneLib ? import ./crane.nix { inherit pkgs; },
  tailwindcss_4,
  vips,
}:
let
  fs = lib.fileset;

  commonArgs = {
    pname = "taichiwayfarer";
    version = (lib.importTOML ../Cargo.toml).package.version;
    inherit src;
    strictDeps = true;
  };

  # Only what the build needs, so e.g. target/ or README edits don't
  # cause rebuilds when this is used straight from a clone.
  src = fs.toSource {
    root = ../.;
    fileset = fs.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../migrations
      ../src
      ../tests
      ../input.css
      (fs.difference ../dist (fs.maybeMissing ../dist/styles.css))
    ];
  };

  # Release dependencies only; rebuilt when Cargo.toml or Cargo.lock change.
  cargoArtifacts = craneLib.buildDepsOnly commonArgs;
in
craneLib.buildPackage (commonArgs // {
  inherit cargoArtifacts;

  nativeBuildInputs = [
    tailwindcss_4
    vips
  ];

  postInstall = ''
    share=$out/share/taichiwayfarer
    mkdir -p $share
    cp -r dist $share/
    rm -r $share/dist/img
    tailwindcss -i ./input.css -o $share/dist/styles.css --minify
    bash ${./resize-images.sh} dist/img $share/dist/img
  '';

  meta = {
    description = "Tai Chi Wayfarer blog";
    mainProgram = "taichiwayfarer";
  };
})
