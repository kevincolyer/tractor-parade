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

Copyright © 2026 Kevin Colyer

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU General Public License as published by the Free Software
Foundation, either version 3 of the License, or (at your option) any later
version. It comes with no warranty. See [LICENSE](LICENSE).

The sound comes from [resid-rs](https://github.com/binaryfields/resid-rs) by
Sebastian Jastrzebski, a port of Dag Lem's reSID, under the same licence. The
notices for everything in the browser game are in
[web/licences.html](web/licences.html).
