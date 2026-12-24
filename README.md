# better-chess

Steam için efektli, özgün 2D satranç oyunu. Rust ve [macroquad](https://macroquad.rs) ile yazılıyor.

## Çalıştırma

[Rust](https://rustup.rs) kurulu olmalı.

```
cargo run --release                 # oyunu açar
cargo test                          # kuralları, yapay zekâyı ve istemciyi test eder
```

Linux'tan Windows sürümü almak için `mingw-w64` ve `rustup target add x86_64-pc-windows-gnu` gerekir:

```
cargo build --release --target x86_64-pc-windows-gnu
```

Geliştirme sırasında bir ekranı doğrudan açmak için (yalnızca `--release` olmadan):
`BC_SCREEN=match cargo run`. Değerler: `computer`, `collection`, `match`, `victory`, `defeat`, `draw`.

## Nereden başlamalı

- [CLAUDE.md](CLAUDE.md): kod yapısı, komutlar ve uyulacak kurallar. Claude ile çalışanlar da buradan başlar.
- [docs/status.md](docs/status.md): ne çalışıyor, ne eksik, sırada ne var
- [docs/decisions.md](docs/decisions.md): alınan kararlar ve onay bekleyen öneriler
- [design/](design/README.md): 14 ekranın tasarımı

![Maç ekranı](docs/screenshots/match.png)

Yazı tipi Saira Condensed, SIL Open Font License ile kullanılıyor (`crates/client/assets/fonts/OFL.txt`).
