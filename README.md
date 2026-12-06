# mosaic-greeter

A touch login screen for [greetd](https://sr.ht/~kennylevinsen/greetd/) in the Windows Phone 10 Mobile style, where **you choose which session to start**: Mosaic, Phosh, Plasma Mobile, GNOME, anything in `/usr/share/wayland-sessions`. Mobile shells usually log you straight into one interface; this puts the choice back.

| Lock screen | PIN | Choose the session |
|---|---|---|
| ![Lock](docs/screenshots/lock.png) | ![PIN](docs/screenshots/signin.png) | ![Session](docs/screenshots/picker.png) |

- Lock screen with the large clock; tap and it hops, swipe up to sign in.
- PIN pad of its own, so no on-screen keyboard is needed.
- Session picker in the full-screen list picker style; remembers the last user and session.
- Runs straight on DRM/KMS (`eglfs`), no compositor underneath.
- Qt Quick UI, Rust backend ([cxx-qt](https://github.com/KDAB/cxx-qt)) speaking greetd's IPC.

Part of **Mosaic** — see [mosaic-shell](https://github.com/mateusseiboth/mosaic-shell) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls).

## Building

Needs Rust, Qt 6 (Base, Declarative) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) checked out next to this repository:

```sh
git clone https://github.com/mateusseiboth/mosaic-controls
git clone https://github.com/mateusseiboth/mosaic-greeter
cd mosaic-greeter
cargo run
```

Without greetd (`GREETD_SOCK` unset) it runs in test mode in a window and accepts the PIN `1234`.

## Installing with greetd

```sh
cargo build --release
sudo install -Dm755 target/release/mosaic-greeter /usr/local/bin/mosaic-greeter
sudo install -Dm755 dist/mosaic-greeter-launch /usr/local/bin/mosaic-greeter-launch
sudo install -Dm644 dist/mosaic-greeter.tmpfiles /usr/lib/tmpfiles.d/mosaic-greeter.conf
sudo systemd-tmpfiles --create
sudo install -Dm644 dist/greetd-config.toml /etc/greetd/config.toml
sudo install -d /usr/share/mosaic/qml && sudo cp -r ../mosaic-controls/qml/Mosaic /usr/share/mosaic/qml/
```

Then disable your current display manager and enable `greetd.service`. Keep SSH or a TTY at hand the first time. `dist/mosaic-greeter-launch` sets the scale for a 1080×2400 panel (`MOSAIC_SCALE`, default 2.5).

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
