#!/usr/bin/env bash
shopt -s nullglob

loop=false
DIR="."

while (($#)); do
    case "$1" in
        -l|--loop)
            loop=true
            ;;
        -h|--help)
            echo "Usage: $0 [-l|--loop] [directory]"
            exit 0
            ;;
        -*)
            echo "Unknown option: $1" >&2
            echo "Usage: $0 [-l|--loop] [directory]" >&2
            exit 2
            ;;
        *)
            if [[ "$DIR" != "." ]]; then
                echo "Only one directory may be supplied." >&2
                exit 2
            fi
            DIR="$1"
            ;;
    esac
    shift
done

if [[ ! -d "$DIR" ]]; then
    echo "Directory not found: $DIR" >&2
    exit 1
fi

cd -- "$DIR" || exit 1

trap 'exit 0' INT

while :; do
    files=( *.mp3 )
    if (( ${#files[@]} == 0 )); then
        echo "No .mp3 files found in $(pwd)." >&2
        exit 1
    fi

    file="${files[RANDOM % ${#files[@]}]}"

    echo "==========================================================="
    echo "Playing: $DIR/$file"
    echo "==========================================================="
    echo ""

    mpv --no-audio-display --no-video -- "$file" || exit $?

    [[ "$loop" == true ]] || break
done
