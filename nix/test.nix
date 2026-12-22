# Runs nix/module.nix in a NixOS virtual machine with the sample posts of
# tests/content, readable by the group taichiwayfarer only, as on a server:
# the site starts, shows a post with its extra content and serves a post's
# photo from the content. Run with `nix flake check` or
# `nix build .#checks.x86_64-linux.module -L`.
{ pkgs, self }:
pkgs.testers.runNixOSTest {
  name = "taichiwayfarer";
  nodes.machine = {
    imports = [ self.nixosModules.default ];
    services.taichiwayfarer.instances.www = {
      package = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
      contentDir = "/srv/content";
      siteUrl = "https://www.example.test";
    };
    environment.systemPackages = [ pkgs.curl ];
    systemd.tmpfiles.rules = [
      "C+ /srv/content - - - - ${../tests/content}"
      "Z /srv/content 0750 root taichiwayfarer"
    ];
  };
  testScript = ''
    machine.wait_for_unit("taichiwayfarer-www.service")
    machine.wait_for_open_port(3000)
    machine.succeed("journalctl -u taichiwayfarer-www | grep 'Loaded the posts'")

    # Only the group can read the posts.
    machine.succeed("[ \"$(stat -c '%a %G' /srv/content/posts.toml)\" = '750 taichiwayfarer' ]")
    post = machine.succeed("curl -sf http://127.0.0.1:3000/post/the-slow-set")
    assert "Movements of the Slow Set" in post, post
    assert 'data-video-id="mha0hp_cLHE"' in post, post
    machine.succeed("curl -sf http://127.0.0.1:3000/static/img/canyon.jpg | cmp - /srv/content/img/canyon.jpg")
    machine.succeed("curl -sf -o /dev/null http://127.0.0.1:3000/static/img/rss.png")
    machine.fail("curl -sf -o /dev/null http://127.0.0.1:3000/static/posts.toml")
  '';
}
