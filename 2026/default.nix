{ pkgs ? import <nixpkgs> {} } :
pkgs.mkShell {
    buildInputs = with pkgs; [
        ghc
        haskell-language-server
    ];
}

