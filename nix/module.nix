# NixOS module running copies of the blog as hardened systemd services, one
# per instance. Import it in the server's configuration.nix, e.g. from a clone
# of this repository. With a domain, nginx serves the site there with a Let's
# Encrypt certificate:
#
#   imports = [ /srv/wayfarer/nix/module.nix ];
#   services.taichiwayfarer.instances = {
#     www = {
#       domain = "www.taichiwayfarer.com";
#       # The posts, copied there from the content's clone, see the README
#       contentDir = "/srv/taichiwayfarer-content";
#       # Gmail with an app password (needs 2-Step Verification on the account)
#       smtp = {
#         host = "smtp.gmail.com";
#         user = "taichiwayfarer@gmail.com";
#         passwordFile = "/var/lib/secrets/taichiwayfarer/gmail-app-password";
#       };
#     };
#     alt = {
#       package = pkgs.callPackage /srv/wayfarer-alt/nix/package.nix { };
#       port = 3001;
#       domain = "alt.taichiwayfarer.com";
#       contentDir = "/srv/taichiwayfarer-content";
#       noindex = true;
#     };
#   };
#
# Let's Encrypt needs security.acme.acceptTerms and security.acme.defaults.email,
# once per server. Anything else a host needs, such as a password or a redirect,
# goes to its nginx virtual host as usual, next to what the module sets.
# Without a domain, set siteUrl; the module then leaves nginx alone, for a
# virtual host of your own with the instance's nginxLocations.
#
# Each instance runs as the service taichiwayfarer-<name>. Its database,
# e.g. of subscribers to new posts, is
# /var/lib/taichiwayfarer-<name>/taichiwayfarer.db, and
# `sudo taichiwayfarer-<name>-subscribers list | import | remove <email>`
# manages them (see `subscribers_command` in src/main.rs), e.g.
#
#   sudo taichiwayfarer-www-subscribers import < emails.txt
#
# Without smtp.host, as alt above, the instance takes no sign-ups.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  instances = lib.filterAttrs (_: instance: instance.enable) config.services.taichiwayfarer.instances;

  listenAddressOf =
    host: port:
    if lib.hasInfix ":" host then "[${host}]:${toString port}" else "${host}:${toString port}";

  hostName = lib.types.strMatching "[a-zA-Z0-9.-]+" // {
    description = "host name without https:// or a path, such as www.taichiwayfarer.com";
  };

  instanceOptions =
    { name, config, ... }:
    {
      options = {
        enable = lib.mkOption {
          type = lib.types.bool;
          default = true;
          description = "Whether to run this instance.";
        };

        package = lib.mkOption {
          type = lib.types.package;
          default = pkgs.callPackage ./package.nix { };
          defaultText = lib.literalExpression "pkgs.callPackage ./package.nix { }";
          description = "The blog package, including its static files.";
        };

        contentDir = lib.mkOption {
          type = lib.types.strMatching "/.*";
          example = "/srv/taichiwayfarer-content";
          description = ''
            Directory with the posts (CONTENT_DIR): posts.toml, posts/ and img/,
            outside the Nix store and not under /home, readable by the group
            taichiwayfarer. The site reads them when it starts, so restart it
            after copying new ones there.
          '';
        };

        domain = lib.mkOption {
          type = lib.types.nullOr hostName;
          default = null;
          example = "www.taichiwayfarer.com";
          description = ''
            Domain where nginx serves the site, with a Let's Encrypt certificate.
            Leave null to configure the reverse proxy yourself.
          '';
        };

        siteUrl = lib.mkOption {
          type = lib.types.str;
          example = "https://www.taichiwayfarer.com";
          description = "Public address of the site, used for absolute links, the feed and the sitemap. With a domain, https:// and it by default.";
        };

        noindex = lib.mkOption {
          type = lib.types.bool;
          default = false;
          description = "Ask search engines not to index this instance, e.g. for a test copy.";
        };

        host = lib.mkOption {
          type = lib.types.str;
          default = "127.0.0.1";
          description = "Address to listen on. The default only accepts local connections, e.g. from a reverse proxy.";
        };

        port = lib.mkOption {
          type = lib.types.port;
          default = 3000;
          description = "Port to listen on (instance ${name}).";
        };

        nginxLocations = lib.mkOption {
          type = lib.types.attrsOf (lib.types.attrsOf lib.types.str);
          readOnly = true;
          default =
            let
              proxyPass = "http://${listenAddressOf config.host config.port}";
              # Their links' tokens would let anyone reading the log
              # unsubscribe the subscriber
              unlogged = {
                inherit proxyPass;
                extraConfig = "access_log off;";
              };
            in
            {
              "/" = { inherit proxyPass; };
              "= /confirm" = unlogged;
              "= /unsubscribe" = unlogged;
              # A few sign-ups from one address, then one a minute, so a
              # script can't send confirmations to inbox after inbox. The
              # zone is in the http block, see below.
              "= /subscribe" = {
                inherit proxyPass;
                extraConfig = ''
                  limit_req zone=taichiwayfarer_signups burst=5 nodelay;
                  limit_req_status 429;
                '';
              };
            };
          defaultText = lib.literalExpression ''{ "/".proxyPass = "http://127.0.0.1:3000"; ... }'';
          description = ''
            The instance's nginx locations: everything to the site, the static
            files included, with the confirm and unsubscribe links left out of
            the access log and sign-ups limited per address. For an nginx
            virtual host:
            locations = config.services.taichiwayfarer.instances.<name>.nginxLocations;
          '';
        };

        mail = {
          from = lib.mkOption {
            type = lib.types.str;
            default = "Tai Chi Wayfarer <taichiwayfarer@gmail.com>";
            description = ''
              Who the emails to subscribers are from (MAIL_FROM); replies go there too.
              With Gmail, the account's own address.
            '';
          };
          notify = lib.mkOption {
            type = lib.types.nullOr lib.types.str;
            default = null;
            example = "timo@example.com";
            description = "Who hears of new subscribers and their notes (NOTIFY_EMAIL), or null for mail.from.";
          };
        };

        smtp = {
          host = lib.mkOption {
            type = lib.types.nullOr lib.types.str;
            default = null;
            example = "smtp.gmail.com";
            description = "SMTP server the emails are sent through, or null to only log them.";
          };
          port = lib.mkOption {
            type = lib.types.nullOr lib.types.port;
            default = null;
            description = "Port of the SMTP server, or null for 465 with tls and 587 otherwise.";
          };
          encryption = lib.mkOption {
            type = lib.types.enum [
              "tls"
              "starttls"
              "none"
            ];
            default = "tls";
            description = "tls (usually port 465, as Gmail), starttls (usually 587), or none for a local relay.";
          };
          user = lib.mkOption {
            type = lib.types.nullOr lib.types.str;
            default = null;
            description = "SMTP login, or null for a server that needs none.";
          };
          passwordFile = lib.mkOption {
            type = lib.types.nullOr lib.types.str;
            default = null;
            example = "/var/lib/secrets/taichiwayfarer/gmail-app-password";
            description = ''
              File with the SMTP password, e.g. a Gmail app password, outside the Nix
              store. The service reads it through systemd credentials. Needed with a user.
            '';
          };
        };

        memoryMax = lib.mkOption {
          type = lib.types.strMatching "[1-9][0-9]*[KMGT]|infinity";
          default = "256M";
          example = "infinity";
          description = ''
            The most memory the instance may use (MemoryMax).
            One that needs more is killed and started again, so a fault in it can't take
            the memory of the server's other services. The site uses some tens of megabytes. infinity is no limit.
          '';
        };

        logLevel = lib.mkOption {
          type = lib.types.str;
          default = "taichiwayfarer=info,tower_http=info";
          description = "Log filter (RUST_LOG). Logs go to the journal.";
        };
      };
      config = lib.mkIf (config.domain != null) {
        siteUrl = lib.mkDefault "https://${config.domain}";
      };
    };

  service =
    name: instance:
    let
      share = "${instance.package}/share/taichiwayfarer";
      smtpPassword = instance.smtp.host != null && instance.smtp.passwordFile != null;
    in
    lib.nameValuePair "taichiwayfarer-${name}" {
      description = "Tai Chi Wayfarer blog (${name})";
      wantedBy = [ "multi-user.target" ];
      # Online, so that the first emails after a boot don't fail
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];

      environment = {
        HOST = instance.host;
        PORT = toString instance.port;
        SITE_URL = instance.siteUrl;
        NOINDEX = if instance.noindex then "1" else "0";
        CONTENT_DIR = instance.contentDir;
        STATIC_DIR = "${share}/dist";
        RUST_LOG = instance.logLevel;
        DATABASE_URL = databaseUrl name;
        MAIL_FROM = instance.mail.from;
      }
      // lib.optionalAttrs (instance.mail.notify != null) {
        NOTIFY_EMAIL = instance.mail.notify;
      }
      // lib.optionalAttrs (instance.smtp.host != null) {
        SMTP_HOST = instance.smtp.host;
        SMTP_ENCRYPTION = instance.smtp.encryption;
      }
      // lib.optionalAttrs (instance.smtp.host != null && instance.smtp.port != null) {
        SMTP_PORT = toString instance.smtp.port;
      }
      // lib.optionalAttrs (instance.smtp.host != null && instance.smtp.user != null) {
        SMTP_USER = instance.smtp.user;
      }
      // lib.optionalAttrs smtpPassword {
        # %d is the service's credentials directory, see LoadCredential.
        SMTP_PASSWORD_FILE = "%d/smtp-password";
      };

      serviceConfig = {
        ExecStart = lib.getExe instance.package;
        Restart = "on-failure";

        # The server reads from the Nix store and the posts, keeps its
        # subscribers in its state directory, listens on a port and sends
        # emails.
        DynamicUser = true;
        SupplementaryGroups = [ "taichiwayfarer" ];
        # Named, so that the subscribers command runs as the same user.
        User = "taichiwayfarer-${name}";
        StateDirectory = "taichiwayfarer-${name}";
        WorkingDirectory = "/";
        CapabilityBoundingSet = "";
        NoNewPrivileges = true;
        PrivateDevices = true;
        PrivateTmp = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        ProtectClock = true;
        ProtectHostname = true;
        ProtectKernelLogs = true;
        ProtectKernelModules = true;
        ProtectKernelTunables = true;
        ProtectControlGroups = true;
        ProtectProc = "invisible";
        ProcSubset = "pid";
        PrivateUsers = true;
        # Listens on its port only; connecting out, as to SMTP, isn't binding
        SocketBindAllow = "tcp:${toString instance.port}";
        SocketBindDeny = "any";
        # Not the link-local addresses, as a cloud server's metadata service
        IPAddressDeny = [
          "169.254.0.0/16"
          "fe80::/10"
        ];
        RestrictAddressFamilies = [
          "AF_INET"
          "AF_INET6"
          # Looking up the SMTP server's address, e.g. through nscd.
          "AF_UNIX"
        ];
        RestrictNamespaces = true;
        RestrictRealtime = true;
        RestrictSUIDSGID = true;
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        MemoryMax = instance.memoryMax;
        SystemCallArchitectures = "native";
        SystemCallFilter = [
          "@system-service"
          "~@privileged"
        ];
        UMask = "0077";
      }
      // lib.optionalAttrs smtpPassword {
        LoadCredential = "smtp-password:${instance.smtp.passwordFile}";
      };
    };

  databaseUrl = name: "sqlite:///var/lib/taichiwayfarer-${name}/taichiwayfarer.db";

  # taichiwayfarer-<name>-subscribers: the subscribers command, run as the
  # service's user so that the database stays the service's. Run with sudo.
  subscribersCommand =
    name: instance:
    pkgs.writeShellScriptBin "taichiwayfarer-${name}-subscribers" ''
      exec ${config.systemd.package}/bin/systemd-run --quiet --pipe --wait --collect \
        --property=DynamicUser=yes \
        --property=User=taichiwayfarer-${name} \
        --property=StateDirectory=taichiwayfarer-${name} \
        --property=UMask=0077 \
        --setenv=DATABASE_URL=${databaseUrl name} \
        --setenv=RUST_LOG=warn \
        ${lib.getExe instance.package} subscribers "$@"
    '';

  # host:port of each instance, to catch two instances on the same port.
  addresses = lib.mapAttrsToList (
    _: instance: "${instance.host}:${toString instance.port}"
  ) instances;

  # The instances nginx serves, each at its domain
  hosted = lib.filterAttrs (_: instance: instance.domain != null) instances;
in
{
  options.services.taichiwayfarer.instances = lib.mkOption {
    type = lib.types.attrsOf (lib.types.submodule instanceOptions);
    default = { };
    description = "Copies of the blog to run, by name.";
  };

  config = lib.mkIf (instances != { }) {
    assertions = [
      {
        assertion = lib.length addresses == lib.length (lib.unique addresses);
        message = "services.taichiwayfarer.instances: each instance needs its own port (${lib.concatStringsSep ", " addresses}).";
      }
    ]
    ++ lib.mapAttrsToList (name: instance: {
      assertion = instance.smtp.user == null || instance.smtp.passwordFile != null;
      message = "services.taichiwayfarer.instances.${name}.smtp: a user needs a passwordFile.";
    }) instances;

    services.nginx = lib.mkMerge [
      {
        # The sign-ups' limit in nginxLocations, per client address; only
        # posting the form counts, not showing it. For a virtual host of
        # your own too, so whenever there are instances.
        appendHttpConfig = ''
          map $request_method $taichiwayfarer_signup_client {
            POST $binary_remote_addr;
            default "";
          }
          limit_req_zone $taichiwayfarer_signup_client zone=taichiwayfarer_signups:1m rate=1r/m;
        '';
      }
      # Defaults, so that a host can have e.g. a certificate of its own
      (lib.mkIf (hosted != { }) {
        enable = true;
        virtualHosts = lib.mkMerge (
          lib.mapAttrsToList (_: instance: {
            ${instance.domain} = {
              enableACME = lib.mkDefault true;
              forceSSL = lib.mkDefault true;
              locations = instance.nginxLocations;
            };
          }) hosted
        );
      })
    ];
    networking.firewall.allowedTCPPorts = lib.mkIf (hosted != { }) [
      80
      443
    ];

    # Reads the posts.
    users.groups.taichiwayfarer = { };

    systemd.services = lib.mapAttrs' service instances;
    environment.systemPackages = lib.mapAttrsToList subscribersCommand instances;
  };
}
