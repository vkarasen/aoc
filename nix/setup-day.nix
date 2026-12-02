{...}: {
  perSystem = {
    pkgs,
    self',
    ...
  }: {
    # `setup_day [--year <year>] <Day>`: scaffold
    # crates/aoc-solutions/src/year<year>/day<NN>/mod.rs from templates/mod.rs (git-added).
    # The committed module tree (`src/days.rs`, `src/year<NNNN>/mod.rs`) is then
    # regenerated with `gen-days`, which is what makes the new day reachable from
    # `lib.rs` (and visible to rust-analyzer).
    # Puzzle inputs are not fetched here: the CLI auto-fetches them into the XDG
    # cache on first use (`aoc fetch`, `aoc run`, `aoc view-input`).
    # Defaults to year 2024; pass `--year 2025 <Day>` for a new season.
    packages.setup-day = pkgs.writeShellApplication {
      name = "setup_day";
      runtimeInputs = with pkgs; [git self'.packages.gen-days];
      text = ''
        usage() {
          echo "Usage: setup_day [--year <year>] <Day>" >&2
        }

        year=2024
        day=""

        while [ $# -gt 0 ]; do
          case "$1" in
            --year)
              if [ $# -lt 2 ]; then
                echo "error: --year requires a value" >&2
                usage
                exit 1
              fi
              year="$2"
              shift 2
              ;;
            --year=*)
              year="''${1#--year=}"
              shift
              ;;
            -h | --help)
              usage
              exit 0
              ;;
            --)
              shift
              for arg in "$@"; do
                if [ -n "$day" ]; then
                  echo "error: unexpected argument $arg" >&2
                  exit 1
                fi
                day="$arg"
              done
              shift $#
              ;;
            -*)
              echo "error: unknown option $1" >&2
              usage
              exit 1
              ;;
            *)
              if [ -n "$day" ]; then
                echo "error: unexpected argument $1" >&2
                exit 1
              fi
              day="$1"
              shift
              ;;
          esac
        done

        if [ -z "$day" ]; then
          usage
          exit 1
        fi

        case "$year" in
          "" | *[!0-9]*)
            echo "error: year '$year' is not a number" >&2
            exit 1
            ;;
        esac
        case "$day" in
          "" | *[!0-9]*)
            echo "error: day '$day' is not a number" >&2
            exit 1
            ;;
        esac

        # Normalise away leading zeros (and the octal ambiguity they cause).
        year=$((10#$year))
        day=$((10#$day))

        if [ "$day" -lt 1 ] || [ "$day" -gt 24 ]; then
          echo "day $day is not a valid aoc day, aborting" >&2
          exit 1
        fi

        echo "setting up day $day (year $year)"

        projdir=$(git rev-parse --show-toplevel)
        daydir="$projdir/crates/aoc-solutions/src/year$year/day$(printf %02d "$day")"
        mkdir -p "$daydir"
        dayfile="$daydir/mod.rs"
        if [ -f "$dayfile" ]; then
          echo "Day file $dayfile exists, not changing"
        else
          echo "Creating file $dayfile"
          cp templates/mod.rs "$dayfile"
          sed -i "s/YEAR/$year/g; s/DAY/$day/g" "$dayfile"
          git add "$dayfile"
        fi

        # Keep the committed module tree in step with the directory scan.
        gen-days "$projdir"
        git add "$projdir/crates/aoc-solutions/src/days.rs"
        git add "$projdir/crates/aoc-solutions/src/year$year/mod.rs"
      '';
    };
  };
}
