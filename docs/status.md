# Durum

Son güncelleme: 24 Aralık 2026, sürüm 0.1.1.

| Ana ekran | Maç | Koleksiyon |
| --- | --- | --- |
| ![Ana ekran](screenshots/home.png) | ![Maç](screenshots/match.png) | ![Koleksiyon](screenshots/collection.png) |

## Çalışanlar

- Bütün satranç kuralları: rok, geçerken alma, terfi, mat, pat, üç tekrar, elli hamle, yetersiz taş, süre bitmesi.
- Beş seviyeli bilgisayar rakibi.
- Ekranlar: Home, Play the computer, Match, Victory / Defeat / Draw, Collection.
- Maçta tıklayarak ya da sürükleyerek oynama, saatler, hamle listesi, alınan taşlar, beraberlik teklifi, terk.
- Windows'ta kendi pencere şeridimiz: sürükleme, küçültme, kapatma. Pencere ekranın ölçeğine göre büyüyor.
- Üç hamle efekti (Spark, Ice Shatter, Ink Splash), üç taş takımı, üç tahta.

## Tasarımı hazır, kodu yok

| Ekran | Tasarım | Not |
| --- | --- | --- |
| Loading, Welcome | [Loading](../design/png/Loading.png), [Welcome](../design/png/Welcome.png) | Welcome başlangıç seviyesini seçtiriyor |
| Settings | [Settings](../design/png/Settings.png) | Pencere boyutu, ses, efekt düzeyi |
| Matches | [Matches](../design/png/Matches.png) | Maç geçmişi ve tekrar izleme |
| Friend, Online | [Friend](../design/png/Friend.png), [Online](../design/png/Online.png) | Steam ve sunucu ister |
| Store, Crowns | [Store](../design/png/Store.png), [Crowns](../design/png/Crowns.png) | Sunucu ve Steam ödemesi ister |

Menüde STORE ve MATCHES, ana ekranda FRIEND ve ONLINE şimdilik "Coming later" diyor.

## Tasarımdan bilerek ayrılan yerler

- Pencere şeridinin solunda, tasarımda olmayan at simgesi ve kırmızı-mavi kesik var.
- Linux ve macOS'ta pencere çubuğunu hâlâ işletim sistemi çiziyor. macroquad kenarlıksız pencere desteklemiyor,
  Windows'ta çubuğu açılıştan hemen sonra `window.rs` kaldırıyor.
- Koleksiyonda her şey açık, kilit ve fiyat yok.
- Sonuç ekranında Crowns yerine maçın sayıları, REVIEW MATCH yerine CHANGE RIVAL var.
- Ana ekranda sahte arkadaş listesi yerine Steam bağlanınca dolacağını söyleyen kısa bir yazı var.

## Bilinen eksikler

- Hiçbir şey diske kaydedilmiyor: seçilen görünüm ve ayarlar oyun kapanınca sıfırlanıyor.
- Ses yok.
- Windows'un kendi çubuğu açılışta çok kısa bir an görünebilir.
- Zayıf seviyeler oyun sonunu bitiremiyor: Knight kale ve şahla, Pawn vezir ve şahla mat edemiyor.
- Linux'ta kenarlar tırtıklı, macroquad orada kenar yumuşatmayı açmıyor gibi görünüyor.
- Windows sürümü imzasız, Windows açılışta uyarabilir.

## Denenenler

- Hamle üretimi yayımlanmış perft sayılarıyla aynı.
- Linux sürümünde gerçek fare tıklamalarıyla beyaz ve siyah tarafta mata kadar maçlar oynandı.
- Windows sürümü Wine altında açıldı, hamle yapıldı, pencere sürüklendi, küçültüldü ve kapatıldı. Gerçek bir Windows bilgisayarda henüz denenmedi.
- Efektlerin hızı ve seviyelerin zorluğu gerçek oyuncularla denenmedi.
- Seviyeler birbirine karşı: Knight-Pawn 36/40, Rook-Knight 19/20, Queen-Rook 10/10, King-Queen 6/6.

## Sırada ne var

Önerilen sıra, oyunun sahibi onaylamadı:

1. Oynayanların yorumuna göre efekt sürelerini (`effects.rs` başındaki sabitler) ve seviyeleri ayarla.
2. Ayarları ve seçilen görünümü diske kaydet, Settings ve Welcome ekranlarını yap.
3. Ses ekle.
4. Maçları kaydet, Matches ekranını yap.
5. Steam bağlantısı, ardından arkadaşla oyun.
6. Sunucu: çevrimiçi eşleşme, puan, bakiye. `chess-core` sunucuda da hamleleri doğrulamak için hazır.
7. Mağaza ve Steam ödemesi.

## Geliştirme ortamı notları

- Linux'tan Windows sürümü: `mingw-w64` kur, `rustup target add x86_64-pc-windows-gnu`, sonra
  `cargo build --release --target x86_64-pc-windows-gnu`.
- Wine bulut ortamında "free(): invalid pointer" ile kapanırsa temiz ortamla çalıştır:
  `env -i PATH="$PATH" HOME=/tmp/wine WINEPREFIX=/tmp/wine/prefix wine better-chess.exe`.
