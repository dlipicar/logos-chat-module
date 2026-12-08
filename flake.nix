{
  description = "Logos Chat Module (native logos-core-nim Rust SDK cdylib)";

  nixConfig = {
    extra-substituters = [ "https://cache.nix.logos.co/public" ];
    extra-trusted-public-keys = [ "public:zaDAOkd+E3cQyFm9J7qejQYd9HoLJc1SJvnk68hNWeI=" ];
  };

  inputs = {
    logos-sdk-common.url = "github:logos-co/logos-sdk-common/e701e580de3b497ed4d1d22a11bc7292c000124c";
    logos-sdk-rust = {
      url = "github:logos-co/logos-sdk-rust/d2d9560e07e66a01df5603074b41fe67db8ba013";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    nixpkgs.follows = "logos-sdk-common/nixpkgs";
    rust-overlay.follows = "logos-sdk-rust/rust-overlay";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      logos-sdk-common,
      logos-sdk-rust,
    }:
    let
      inherit (nixpkgs) lib;
      systems = [
        "aarch64-darwin"
        "x86_64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      forAllSystems = f: lib.genAttrs systems f;

      perSystem =
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ rust-overlay.overlays.default ];
          };
          isDarwin = pkgs.stdenv.hostPlatform.isDarwin;
          ext = if isDarwin then "dylib" else "so";
          libName = "libchat_module.${ext}";

          toolchain = pkgs.rust-bin.stable."1.100.0".minimal;
          rustPlatform = pkgs.makeRustPlatform {
            cargo = toolchain;
            rustc = toolchain;
          };

          lcnCommon = lib.getExe logos-sdk-common.packages.${system}.lcn-common;
          lcnConform = lib.getExe logos-sdk-common.packages.${system}.lcn-conform;
          logosSdkGen = lib.getExe' logos-sdk-rust.packages.${system}.logos-sdk-gen "logos-sdk-gen";
          logosModuleCheck = lib.getExe' logos-sdk-rust.packages.${system}.logos-module-check "logos-module-check";
          logosRustLint = lib.getExe' logos-sdk-rust.packages.${system}.logos-rust-lint "logos-rust-lint";
          descTools = lib.getExe' logos-sdk-rust.packages.${system}.desc-tools "desc_tools";
          metricsSourceCddl = "${logos-sdk-common}/logos_sdk_common/contracts/lcn_metrics_source.cddl";

          # Strip rustc's auto-generated cdylib export list (`*/list`) so the canonical
          # `.exports`/`.map` passed by `build.rs` is the sole export list (prevents
          # transitive `#[no_mangle]` C symbols from SQLCipher/OpenSSL from leaking).
          cdylibLinker = pkgs.writeShellScript "logos-cdylib-cc" ''
            args=()
            prev=
            for a in "$@"; do
              case "$a" in
                -Wl,--version-script=*/list|-Wl,-exported_symbols_list,*/list) ;;
                *)
                  if [[ $prev == -Wl,-exported_symbols_list && $a == -Wl,*/list ]]; then
                    unset 'args[-1]'
                  else
                    args+=("$a")
                  fi
                  ;;
              esac
              prev=$a
            done
            exec ${pkgs.stdenv.cc}/bin/cc "''${args[@]}"
          '';

          # Stage `rust-lib` beside the pinned `logos-sdk-rust` source tree so
          # `logos-sdk = { path = "../logos-sdk-rust/crates/logos-sdk" }` resolves offline.
          crateSrc = pkgs.runCommand "chat-module-crate-src" { } ''
            mkdir -p $out
            cp -r ${./rust-lib} $out/rust-lib
            cp -r ${logos-sdk-rust} $out/logos-sdk-rust
            chmod -R u+w $out
          '';

          crate = rustPlatform.buildRustPackage {
            pname = "chat-module-crate";
            version = "0.4.0";
            src = crateSrc;
            cargoRoot = "rust-lib";
            buildAndTestSubdir = "rust-lib";
            cargoLock = {
              lockFile = ./rust-lib/Cargo.lock;
              outputHashes = {
                "account-0.1.0" = "sha256-Jib4BvKDf53ExY7dBFQ5b3wmOFqWa3sFbUECoEZB3Qs=";
                "chat-proto-0.1.0" = "sha256-us6pALoS4w3vPMMH8l1/Yk7M3MxR2z3KbSEFtDsPEOw=";
                "de-mls-4.0.0" = "sha256-lguItArORC12PM/wRApkDQjLaaF5y+pyYOv6zJS1eBE=";
                "sds-0.1.0" = "sha256-GyguZBTRWqnLQ7LK8DmSVrTtgetGxwvkBi28qFtRSz0=";
              };
            };
            cargoBuildFlags = [ "--lib" ];
            nativeBuildInputs = with pkgs; [
              pkg-config
              perl
              protobuf
              cmake
              python3
              clang
            ];
            dontUseCmakeConfigure = true;
            RUSTFLAGS = "-C linker=${cdylibLinker}";
            checkType = "debug";
            doCheck = true;
            preCheck = ''
              export HOME=$(mktemp -d)
            '';
            installPhase = ''
              runHook preInstall
              mkdir -p $out/lib
              find . -path '*/release/${libName}' -exec cp {} $out/lib/${libName} \;
              test -f $out/lib/${libName}
              runHook postInstall
            '';
          };

          # Verify committed `rust-lib/src/generated/` matches `lcn-common describe` +
          # `logos-sdk-gen render` + `desc_tools schema`, and generate canonical
          # `configuration-declaration.cbor` and empty-map `{}` `conform-config-input.hex`.
          generatedAndConfig = pkgs.runCommand "chat-module-generated-and-config"
            {
              nativeBuildInputs = [ pkgs.python3 ];
            }
            ''
              set -euo pipefail
              mkdir -p $TMPDIR/chat $TMPDIR/delivery $out

              ${lcnCommon} describe \
                --configuration:${./contracts/chat_module_configuration.cddl} \
                --configuration-root:chat.configuration \
                --out:$TMPDIR/chat \
                ${./contracts/chat_module.cddl}
              ${logosSdkGen} render --out $TMPDIR/chat $TMPDIR/chat/chat_module.lcnbd

              for f in chat_module_types.rs chat_module_provider.rs chat_module_client.rs \
                       chat_module_module.rs chat_module.exports chat_module.map; do
                if ! diff -u "$TMPDIR/chat/$f" "${./rust-lib/src/generated}/$f"; then
                  echo "rust-lib/src/generated/$f is out of date" >&2
                  exit 1
                fi
              done
              cmp "$TMPDIR/chat/chat_module.lcnbd" "${./rust-lib/src/generated/chat_module.lcnbd}"

              ${lcnCommon} describe \
                --interface:${metricsSourceCddl} \
                --out:$TMPDIR/delivery \
                ${./contracts/external/delivery_module.cddl}
              ${logosSdkGen} render --out $TMPDIR/delivery $TMPDIR/delivery/delivery_module.lcnbd

              for f in delivery_module_types.rs delivery_module_client.rs; do
                if ! diff -u "$TMPDIR/delivery/$f" "${./rust-lib/src/generated}/$f"; then
                  echo "rust-lib/src/generated/$f is out of date" >&2
                  exit 1
                fi
              done
              cmp "$TMPDIR/delivery/delivery_module.lcnbd" "${./rust-lib/src/generated/delivery_module.lcnbd}"

              ${descTools} schema "$TMPDIR/delivery/delivery_module.lcnbd" \
                | python3 -c 'import sys; sys.stdout.buffer.write(bytes.fromhex(sys.stdin.read().strip()))' \
                > $TMPDIR/delivery/delivery_module_schema.cbor
              cmp "$TMPDIR/delivery/delivery_module_schema.cbor" "${./rust-lib/src/generated/delivery_module_schema.cbor}"

              # Emit canonical deterministic CBOR `configuration-declaration.cbor` and
              # `conform-config-input.hex` (empty map `{}` config value) using the
              # exact schema_root and subtree_root rendered into `chat_module_types.rs`.
              python3 - "$TMPDIR/chat/chat_module_types.rs" \
                        "${./contracts/chat_module_configuration.cddl}" \
                        "$out/configuration-declaration.cbor" \
                        "$out/conform-config-input.hex" <<'PY'
              import re, struct, sys

              types_rs = open(sys.argv[1], "r", encoding="utf-8").read()
              cfg_doc = open(sys.argv[2], "r", encoding="utf-8").read()

              m = re.search(
                  r"schema_root:\s*\[([^\]]+)\],\s*subtree_root:\s*\[([^\]]+)\]",
                  types_rs,
              )
              if not m:
                  raise SystemExit("could not locate configuration ROOTS in chat_module_types.rs")
              schema_root = bytes(int(x.strip(), 16) for x in m.group(1).split(","))
              subtree_root = bytes(int(x.strip(), 16) for x in m.group(2).split(","))
              assert len(schema_root) == 32 and len(subtree_root) == 32

              def cbor_head(major: int, n: int) -> bytes:
                  if n < 24:
                      return bytes([(major << 5) | n])
                  if n < 0x100:
                      return bytes([(major << 5) | 24, n])
                  if n < 0x10000:
                      return bytes([(major << 5) | 25]) + struct.pack(">H", n)
                  if n < 0x100000000:
                      return bytes([(major << 5) | 26]) + struct.pack(">I", n)
                  return bytes([(major << 5) | 27]) + struct.pack(">Q", n)

              def cbor_uint(n: int) -> bytes:
                  return cbor_head(0, n)

              def cbor_bytes(b: bytes) -> bytes:
                  return cbor_head(2, len(b)) + b

              def cbor_text(s: str) -> bytes:
                  raw = s.encode("utf-8")
                  return cbor_head(3, len(raw)) + raw

              def cbor_map(entries: list[tuple[str, bytes]]) -> bytes:
                  # RFC 8949 / Logos deterministic CBOR key order: encoded key length then lex.
                  ordered = sorted(entries, key=lambda kv: (len(cbor_text(kv[0])), cbor_text(kv[0])))
                  out = bytearray(cbor_head(5, len(ordered)))
                  for k, v in ordered:
                      out.extend(cbor_text(k))
                      out.extend(v)
                  return bytes(out)

              commitment = cbor_map([
                  ("hash_suite", cbor_text("logos.hash-suite.blake3-256")),
                  ("schema_root", cbor_bytes(schema_root)),
                  ("hash_profile", cbor_text("logos.hash-profile.2026-08.choice-index")),
                  ("commitment_model", cbor_text("logos.commitment-model.2026-10")),
                  ("schema_subtree_root", cbor_bytes(subtree_root)),
              ])

              decl = cbor_map([
                  ("schema", cbor_map([
                      ("root", cbor_text("chat.configuration")),
                      ("document", cbor_text(cfg_doc)),
                      ("schema_commitment", commitment),
                  ])),
              ])
              open(sys.argv[3], "wb").write(decl)

              # Empty CBOR map `{}` (`0xa0`) is a valid `chat.configuration`.
              cfg_input = cbor_map([
                  ("value", cbor_bytes(b"\xa0")),
                  ("value_revision", cbor_uint(1)),
                  ("schema_commitment", commitment),
              ])
              open(sys.argv[4], "w", encoding="utf-8").write(cfg_input.hex())
              PY

              test -s $out/configuration-declaration.cbor
              test -s $out/conform-config-input.hex
            '';

          chat_module = pkgs.stdenv.mkDerivation {
            pname = "chat-module";
            version = "0.4.0";
            dontUnpack = true;
            installPhase = ''
              runHook preInstall
              install -Dm755 ${crate}/lib/${libName} $out/lib/${libName}
            ''
            + lib.optionalString isDarwin ''
              install_name_tool -id $out/lib/${libName} $out/lib/${libName}
            ''
            + ''
              install -Dm644 ${./contracts/chat_module.cddl} $out/chat_module.cddl
              install -Dm644 ${./contracts/chat_module_configuration.cddl} $out/chat_module_configuration.cddl
              install -Dm644 ${./rust-lib/src/generated/chat_module.lcnbd} $out/chat_module.lcnbd
              install -Dm644 ${generatedAndConfig}/configuration-declaration.cbor $out/configuration-declaration.cbor
              install -Dm644 ${./rust-lib/src/generated/chat_module.exports} $out/chat_module.exports
              install -Dm644 ${./rust-lib/src/generated/chat_module.map} $out/chat_module.map
              runHook postInstall
            '';
            meta.description = "chat_module: end-to-end encrypted chat as a native Logos Core Rust SDK cdylib";
          };

          glibcFloor = if pkgs.stdenv.hostPlatform.isLinux then pkgs.glibc.version else null;
          floorFlag = lib.optionalString (glibcFloor != null) "--glibc-floor ${glibcFloor}";

          moduleCheck = pkgs.runCommand "chat-module-binary-check"
            {
              nativeBuildInputs = [ pkgs.python3 ] ++ lib.optional pkgs.stdenv.hostPlatform.isLinux pkgs.binutils;
            }
            ''
              set -euo pipefail
              ${logosModuleCheck} ${chat_module}/lib/${libName} \
                --exports ${chat_module}/chat_module.${if isDarwin then "exports" else "map"} \
                --lang rust --placement process ${floorFlag} 2>&1 | tee $out
            '';

          conformCheck = pkgs.runCommand "chat-module-conform" { } ''
            set -euo pipefail
            STATE_DIR=$TMPDIR/state
            mkdir -m 0700 "$STATE_DIR"
            ${lcnConform} check ${chat_module}/lib/${libName} \
              --module:chat_module \
              --desc:${chat_module}/chat_module.lcnbd \
              --config:"$(cat ${generatedAndConfig}/conform-config-input.hex)" \
              --state-dir:"$STATE_DIR" 2>&1 | tee $out
          '';

          rustLintCheck = pkgs.runCommand "chat-module-rust-lint" { } ''
            set -euo pipefail
            ${logosRustLint} ${./rust-lib/src} 2>&1 | tee $out
          '';
        in
        {
          packages = {
            inherit chat_module crate;
            default = chat_module;
          };

          checks = {
            chat-module-generated = generatedAndConfig;
            chat-module-binary-check = moduleCheck;
            chat-module-conform = conformCheck;
            chat-module-rust-lint = rustLintCheck;
          };

          devShells.default = pkgs.mkShell {
            packages = [
              toolchain
              pkgs.pkg-config
              pkgs.perl
              pkgs.protobuf
              pkgs.cmake
              pkgs.python3
              pkgs.clang
            ];
          };
        };

      bySystem = forAllSystems perSystem;
    in
    {
      packages = forAllSystems (s: bySystem.${s}.packages);
      checks = forAllSystems (s: bySystem.${s}.checks);
      devShells = forAllSystems (s: bySystem.${s}.devShells);
    };
}
