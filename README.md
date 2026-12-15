# Tractor Parade

A night-time dash to the front of the Christmas tractor parade, for the desktop
and the browser. Drive, jump and climb your way past before it reaches the farm,
raising all you can for charity.

**[Play it in your browser](https://kevincolyer.github.io/tractor-parade/)**

| Key | Does |
|---|---|
| ← → | Drive |
| Space | Jump |
| ↓ | Sound a stolen horn |
| P / M | Pause / mute |
| Esc | Back to the title |

## On the desktop

    cargo run --release

## In a browser

`web/` is the whole site, ready to upload. To try it, then open
http://localhost:8000:

    python3 -m http.server -d web

To rebuild it after changing the game:

    rustup target add wasm32-unknown-unknown   # once
    ./build-web.sh

Pushing a changed `web/` to GitHub publishes it.

## Licence

GNU General Public License, version 3 or later: see [LICENSE](LICENSE). The sound
comes from [resid-rs](https://github.com/binaryfields/resid-rs), a port of Dag
Lem's reSID, under the same licence.
