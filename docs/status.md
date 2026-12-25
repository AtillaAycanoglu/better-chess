# Durum

Son güncelleme: 24 Aralık 2026, sürüm 0.2.0.

| Ana ekran | Maç | Koleksiyon |
| --- | --- | --- |
| ![Ana ekran](screenshots/home.png) | ![Maç](screenshots/match.png) | ![Koleksiyon](screenshots/collection.png) |

| Rank | Profil özelleştirme |
| --- | --- |
| ![Rank](screenshots/profile-rank.png) | ![Profil özelleştirme](screenshots/profile-customize.png) |

## Çalışanlar

- Bütün satranç kuralları: rok, geçerken alma, terfi, mat, pat, üç tekrar, elli hamle, yetersiz taş, süre bitmesi.
- Beş seviyeli bilgisayar rakibi.
- Ekranlar: Home, Play the computer, Match, Victory / Defeat / Draw, Collection, Settings, Profile.
- Maçta tıklayarak ya da sürükleyerek oynama, saatler, hamle listesi, alınan taşlar, beraberlik teklifi, terk.
- Windows'ta kendi pencere şeridimiz: sürükleme, küçültme, kapatma. Pencere ekranın ölçeğine göre büyüyor.
- Üç hamle efekti (Spark, Ice Shatter, Ink Splash), üç taş takımı, üç tahta.
- Rank sistemi: 5 yerleştirme maçı, yedi kademe (Squire, Duelist, Vanguard, Warden, Champion, Warlord, Sovereign),
  üç aylık sezonlar. Şu an yalnızca bilgisayara karşı maçlar sayılıyor. Kurallar `crates/ranking` içinde, sunucu da kullanacak.
  Profilin RANK sayfası çevrimiçi rank varsa ONLINE ve COMPUTER arasında geçiş gösterir (`Player::online`, sunucudan gelir).
- Profil: ad, 12 avatar, 8 renk, 10 çerçeve, 17 unvan, 6 afiş; istatistikler, puan grafiği, 16 başarım.
  Kilitli olanlar rank ya da başarımla açılıyor. Kimlik `identity.txt` dosyasında; rank, istatistik ve başarımlar
  her açılışta maç kaydından yeniden hesaplanıyor.
- Sonuç ekranında puan değişimi, yükselme ve düşme, yeni başarımlar; ana ekranda oyuncu kartı.
- Bilgisayara karşı maçın ortasında oyunu kapatmak yenilgi sayılıyor, kapatırken bir kez uyarıyor.
- Her biten maç `matches.txt` dosyasına kaydediliyor.
- 13 ses ve 80 saniyelik müzik. Hepsini açılışta `crates/sounds` hesaplıyor, hazır kayıt yok.
- Ayarlar, seçilen görünüm ve son maç seçimi diske kaydediliyor. Windows'ta
  `%APPDATA%\Better Chess\settings.txt`, Linux'ta `~/.config/Better Chess/settings.txt`.

## Tasarımı hazır, kodu yok

| Ekran | Tasarım | Not |
| --- | --- | --- |
| Loading, Welcome | [Loading](../design/png/Loading.png), [Welcome](../design/png/Welcome.png) | Welcome başlangıç seviyesini seçtiriyor |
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

- Bilgisayar seviyelerinin puanları (650, 850, 1200, 1700, 2100) seviyelerin kendi arasındaki 1040 maça dayanıyor,
  insanlara karşı ölçülmedi. Aradaki farkları ne kadar küçülttüğümüz tahmin (`player.rs`).
- `identity.txt` ve `matches.txt` elle değiştirilebilir. Bilgisayara karşı rank bu yüzden yalnızca oyuncunun kendisi için.
- 1. sezon 1 Ocak 2027'de başlar (`crates/ranking/src/season.rs`). O gün herkes yeniden yerleştirme oynar.
- Sesler ölçülerek yapıldı, henüz kimse dinleyip beğendiğini söylemedi. Ses düzeyleri `crates/sounds/src/effects.rs`
  ve `music.rs` başındaki sabitlerde.
- Oyun açıkken kulaklık takılıp çıkarılırsa ses yeni aygıta geçmeyebilir, oyunu yeniden açmak gerekir (quad-snd'nin sınırı).
- Ekrana sığmayan pencere boyutu ekranın %90'ına küçülür: 1920x1080 ekranda en büyük seçenek 1728x972 olur.
- Windows'un kendi çubuğu açılışta çok kısa bir an görünebilir.
- Zayıf seviyeler oyun sonunu bitiremiyor: Knight kale ve şahla, Pawn vezir ve şahla mat edemiyor.
- Linux'ta kenarlar tırtıklı, macroquad orada kenar yumuşatmayı açmıyor gibi görünüyor.
- Windows sürümü imzasız, Windows açılışta uyarabilir.

## Denenenler

- Hamle üretimi yayımlanmış perft sayılarıyla aynı.
- Profil ekranları boş ve 35 maçlık örnek oyuncuyla ekran görüntüsünde incelendi (`BC_SAMPLE=1`). Ad değiştirme ve maçı
  yarıda kapatma Wine altında da denendi.
- Linux sürümünde gerçek fare tıklamalarıyla beyaz ve siyah tarafta mata kadar maçlar oynandı.
- Windows sürümü Wine altında açıldı, hamle yapıldı, pencere sürüklendi, küçültüldü ve kapatıldı. Gerçek bir Windows bilgisayarda henüz denenmedi.
- Efektlerin hızı ve seviyelerin zorluğu gerçek oyuncularla denenmedi.
- Seviyeler birbirine karşı: Knight-Pawn 357,5/400, Rook-Knight 388/400, Queen-Rook 199,5/200, King-Queen 39,5/40.

## Sırada ne var

Önerilen sıra, oyunun sahibi onaylamadı:

1. Oynayanların yorumuna göre efekt sürelerini (`effects.rs` başındaki sabitler) ve seviyeleri ayarla.
2. Oyunun sahibinin yorumuna göre sesleri ve müziği düzelt.
3. Welcome ekranını yap.
4. Maçları kaydet, Matches ekranını yap.
5. Steam bağlantısı, ardından arkadaşla oyun.
6. Sunucu: çevrimiçi eşleşme, puan, bakiye. `chess-core` sunucuda da hamleleri doğrulamak için hazır.
7. Mağaza ve Steam ödemesi.

## Geliştirme ortamı notları

- Linux'tan Windows sürümü: `mingw-w64` kur, `rustup target add x86_64-pc-windows-gnu`, sonra
  `cargo build --release --target x86_64-pc-windows-gnu`.
- Wine bulut ortamında "free(): invalid pointer" ile kapanırsa temiz ortamla çalıştır:
  `env -i PATH="$PATH" HOME=/tmp/wine WINEPREFIX=/tmp/wine/prefix wine better-chess.exe`.
- Linux'ta derlemek için `libasound2-dev` gerekir. Ses kartı olmayan makinede oyun sessiz çalışır, günlükte
  "Can't open PCM device" görünür. Sesi denemek için `pulseaudio` ve `module-null-sink` ile kaydedilebilir.
