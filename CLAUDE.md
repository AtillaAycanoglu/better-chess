# Better Chess

Steam için efektli, özgün 2D satranç oyunu. Rust ve macroquad. Bilgisayara karşı
oynanıyor; çevrimiçi oyun ve mağaza kendi sunucusuyla çalışıyor, sunucu henüz yayında değil.

Kod yazmadan önce oku:

1. [docs/status.md](docs/status.md): ne çalışıyor, ne eksik, sırada ne var
2. [docs/decisions.md](docs/decisions.md): neyi oyunun sahibi kararlaştırdı, ne yalnızca öneri
3. [design/README.md](design/README.md): ekranların tasarımı, renkler, ölçüler, efektler

## Komutlar

```
cargo run --release          # oyunu açar
cargo test                   # bütün testler, birkaç saniye sürer
cargo clippy --all-targets   # uyarı vermemeli
cargo fmt                    # ayarlar rustfmt.toml içinde
BC_SCREEN=match cargo run    # bir ekranı doğrudan açar (yalnızca debug derlemesi)
tools/screenshot.sh          # ekransız Linux'ta tıklayıp ekran görüntüsü alır
```

`BC_SCREEN` değerleri: `loading`, `welcome`, `home`, `computer`, `friend`, `online`, `collection`, `matches`,
`review` (son maç), `settings`, `profile`, `store`, `crowns`, `match`, `victory`, `defeat`, `draw`. `BC_SAMPLE=1` profili
uydurma maçlarla doldurur, `BC_SAMPLE_ONLINE=1` buna uydurma bir çevrimiçi rank ekler (yalnızca debug derlemesi).
Çevrimiçi oyun için `BC_SERVER=ws://127.0.0.1:7878` ile sunucunun adresi verilir. İki oyuncuyu aynı makinede denerken
her birine ayrı `XDG_CONFIG_HOME` ver. `BC_NAME` oyuncunun adını değiştirir (yalnızca debug derlemesi).

## Kod yapısı

- `crates/chess-core`: kurallar. `Board` tek bir konum, kopyalanır ve `apply` ile ilerler.
  `Game` bütün maç: hamleler, gösterim (SAN), sonuç. Grafik ve ağ bilmez; ileride sunucu da kullanacak.
- `crates/chess-ai`: bilgisayar rakibi. `choose_move` ayrı bir iş parçacığında çağrılır, `stop` ile durur.
- `crates/ranking`: puan, kademe, sezon, istatistik, başarım ve oyuncu kimliği kuralları. Dosya, grafik ve ağ bilmez;
  istemci ve sunucu aynı kuralları kullanır.
- `crates/protocol`: oyun ile sunucu arasındaki mesajlar, mağazanın ürünleri ve fiyatları, Crowns ödülleri.
- `crates/server`: çevrimiçi oyunun sunucusu. Hamle, saat, sonuç, puan ve bakiyede son söz onun.
  Çalıştırma ve kurulum [README](crates/server/README.md) dosyasında.
- `crates/sounds`: bütün sesleri ve müziği hesaplar, WAV döndürür. Hazır ses dosyası yok.
- `crates/client`: oyun penceresi.
  - `main.rs`: pencere ve ekranlar arası geçiş
  - `screens/`: her ekran bir dosya. `frame()` her karede çizer, girdiyi işler ve açılacak ekranı döndürür
  - `player.rs`: oyuncunun kimliği ve maç kaydından çıkan rank, istatistik, başarımlar. `history.rs`: maç kaydı,
    `matches.txt` dosyasının biçimi başında yazılı
  - `screens/board.rs`: maç ve tekrar ekranlarının ortak çizimi (tahta, kayan taş, oyuncu şeritleri)
  - `emblems.rs`: avatar, çerçeve, afiş ve rank armaları. `text_input.rs`: yazı alanı
  - `net.rs`: sunucu bağlantısı ve sunucunun son söyledikleri. Ekranlar alanlarını okur, `net.send` ile ister
  - `notices.rs`: sunucudan gelen kısa mesajlar, davet ve arama paneli
  - `settings.rs`: ayarlar, görünüm ve son maç seçimi; diske kayıt
  - `audio.rs`: sesleri çalar. Ekranlar `ui.play(Sound::…, gecikme)` ile ister, `ui.click` kendisi tıklar
  - `wardrobe.rs`: hangi görünümlerin takılabileceği ve süren satın alma
  - `preview.rs`: koleksiyon ve mağazadaki örnek tahta
  - `window.rs`: pencere şeridi, sürükleme, boyut. Boyut için `window::set_size` kullan
  - `ui.rs`: yazı, düğme, fare. `art.rs`: SVG'den taş ve resim üretir
  - `theme.rs`: bütün renkler, taş takımları ve tahtalar. `effects.rs`: hamle efektleri

## Uyulacak kurallar

- Oyundaki bütün metinler İngilizce. Oyunun sahibiyle yazışma ve bu belgeler Türkçe.
- Tam ekran yok, her şey tek pencerede.
- Koordinatlar 1280x720 tasarıma göredir. Üstteki 36 birim pencere şeridinin
  yeridir, ekranlar y 36'dan başlar. Şeridi Windows'ta `window.rs`, diğer sistemlerde işletim sistemi çizer.
- Düz renkler ve keskin köşeler: gradyan, parlama ve bulanıklık yok.
- Oyun satılacağı için GPL lisanslı kod veya kütüphane ekleme (örneğin `shakmaty`, Stockfish).
- Çalışmayan bir şeyi çalışıyormuş gibi gösterme: olmayan arkadaş, bakiye ya da ödül çizme.
- Kural değişirse perft testleri (`crates/chess-core/tests/perft.rs`) yine geçmeli.
- Bir karar alınınca `docs/decisions.md`, bir iş bitince `docs/status.md` dosyasını da güncelle.
