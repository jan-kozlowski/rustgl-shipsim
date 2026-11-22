{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};

      runtimeLibs = with pkgs; [
        wayland
        libxkbcommon
        vulkan-loader # needed if you render with wgpu / Vulkan
        libGL # needed if you render with OpenGL (glutin, glow)
        # for the X11 fallback:
        libx11
        libxcursor
        libxi
        libxrandr
        cmake
      ];
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        nativeBuildInputs = [ pkgs.pkg-config ];
        buildInputs = runtimeLibs;
        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;
      };
    };
}
