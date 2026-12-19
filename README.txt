# KAAS
### Short for Kairos' Awesome Automated System

Created using Rust and compiled to an executable that can be run on servers.
If I want to modify the app, I would need to install rust but otherwise I won't, hopefully.

git submodule add https://github.com/The-Goat-Kairos/nvim-config.git env/.config/nvim

Capabilities:
    - Installation Script that will (kaas init):
        - Download curl, wget, build-essential, jq, fzf, libx11-dev, bat, firefox, discord, tmux, spotify, clangd, cmake, mpv, gdb
        - Flag to:
            - Create ~/projects, ~/opt, ~/testing, ~/.local/bin and ~/.config
            - git submodule update --init --recursive
        - ln -s /usr/bin/batcat ~/.local/bin/bat
        - clone nakst/gf.git and build it in ~/opt
        - install lua5.1, neovim
        - Install zsh and change the shell

        kaas init
        kaas init --installs(=true|false)   # Installs the applications
        kaas init --package-manager=...     # Defines package manager, default being apt

    - Update script that will (kaas update):
        - Sync all of my configuration files, practically mapping ~/kaas/env to ~ and ~/kaas/env/.config to ~/.config et cetera.
        - This should depend on whether I actually made those folders
        - Use a toml-like file specifying source, target and mode="copy" or "symlink"

        - kaas env apply         # Propagates my env to their correct locations defined in yaml file
        - kaas env status        # show missing or broken links or files

    - kaas commit        # commits changes

    - Command to manage my LaTeX files:
        - kaas latex list
        - kaas latex styles
        - kaas latex groups
        - kaas latex templates
        - kaas latex get
        - kaas latex template
        - kaas latex init
        - kaas latex edit

    - Music player as in ~/Music that lets me play music, loop music, play a random song, play random songs on loop until I exit

    - Network
        - kaas net status
        - kaas net routes
        - kaas net check HOST

    - Later I want to check the history of what kaas has done
        - kaas history

    - Later I want to be able to roll back versions
        - kaas get-update
        - kaas git diff
        - kaas git apply
        - kaas git rollback

    - Later I might want to be able to control and operate virtual machines from here but that's too far
        - kaas host list
        - kaas host status NAME
