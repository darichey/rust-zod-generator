{ pkgs, ... }:

{
  languages.rust.enable = true;
  languages.typescript.enable = true;

  packages = [
    pkgs.nodejs_20
    pkgs.nodePackages.npm
  ];

  enterShell = ''
    echo "Rust Zod Generator dev environment"
    echo "Rust: $(rustc --version)"
    echo "Node: $(node --version)"
  '';
}
