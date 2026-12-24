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

## Yapı

| Klasör | İçerik |
| --- | --- |
| `crates/chess-core` | Satranç kuralları. Grafik ve ağdan bağımsız, ileride sunucu da kullanabilir. |
| `crates/chess-ai` | Bilgisayar rakibi, beş seviye. |
| `crates/client` | Oyun penceresi, ekranlar ve efektler. |

İstemcide sık değişecek yerler:

- Renkler, taş takımları ve tahtalar: `crates/client/src/theme.rs`
- Hamle efektleri ve süreleri: `crates/client/src/effects.rs`
- Ekranlar: `crates/client/src/screens/`

## Kararlar

- Oyun yalnızca kendi penceresinde oynanır, tam ekran yoktur.
- Oyun içindeki bütün metinler İngilizcedir.
- Koordinatlar 1280x720 tasarıma göredir; üstteki 36 birim işletim sisteminin pencere çubuğudur.
- Oyun ticari çıkacağı için GPL lisanslı kütüphane (örneğin `shakmaty`, Stockfish) eklenmez.

Yazı tipi Saira Condensed, SIL Open Font License ile kullanılıyor (`crates/client/assets/fonts/OFL.txt`).
