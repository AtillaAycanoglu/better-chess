# Durum

Son güncelleme: 24 Aralık 2026, sürüm 0.2.0.

| Ana ekran | Maç | Koleksiyon |
| --- | --- | --- |
| ![Ana ekran](screenshots/home.png) | ![Maç](screenshots/match.png) | ![Koleksiyon](screenshots/collection.png) |

| Rank | Profil özelleştirme |
| --- | --- |
| ![Rank](screenshots/profile-rank.png) | ![Profil özelleştirme](screenshots/profile-customize.png) |

| Maç geçmişi | Maç tekrarı | İlk açılış |
| --- | --- | --- |
| ![Maç geçmişi](screenshots/matches.png) | ![Maç tekrarı](screenshots/review.png) | ![İlk açılış](screenshots/welcome.png) |

## Çalışanlar

- Bütün satranç kuralları: rok, geçerken alma, terfi, mat, pat, üç tekrar, elli hamle, yetersiz taş, süre bitmesi.
- Beş seviyeli bilgisayar rakibi.
- Ekranlar: Loading, Welcome, Home, Play the computer, Match, Victory / Defeat / Draw, Collection, Settings, Profile, Matches, maç tekrarı.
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
- Her biten maç `matches.txt` dosyasına kaydediliyor, eskiler silinmiyor.
- Matches: bütün maçlar, sekmeyle süzme, küçük tahtada adım adım bakma. REVIEW maçı büyük tahtada efekt ve sesle
  yeniden oynatır; hamleye tıklama, otomatik oynatma, tahtayı çevirme ve ok tuşları var.
- Loading gerçek ilerlemeyi gösteriyor: resimler ve kısa sesler hazır olunca kapanır, müziği beklemez.
- Welcome yalnızca ilk açılışta çıkıyor. Cevap Settings'teki seviyeyi ve ilk rakibi belirliyor.
- 13 ses ve 80 saniyelik müzik. Hepsini açılışta `crates/sounds` hesaplıyor, hazır kayıt yok.
- Ayarlar, seçilen görünüm ve son maç seçimi diske kaydediliyor. Windows'ta
  `%APPDATA%\Better Chess\settings.txt`, Linux'ta `~/.config/Better Chess/settings.txt`.

## Tasarımı hazır, kodu yok

| Ekran | Tasarım | Not |
| --- | --- | --- |
| Friend, Online | [Friend](../design/png/Friend.png), [Online](../design/png/Online.png) | Steam ve sunucu ister |
| Store, Crowns | [Store](../design/png/Store.png), [Crowns](../design/png/Crowns.png) | Sunucu ve Steam ödemesi ister |

Menüde STORE, ana ekranda FRIEND ve ONLINE şimdilik "Coming later" diyor.

## Tasarımdan bilerek ayrılan yerler

- Pencere şeridinin solunda, tasarımda olmayan at simgesi ve kırmızı-mavi kesik var.
- Linux ve macOS'ta pencere çubuğunu hâlâ işletim sistemi çiziyor. macroquad kenarlıksız pencere desteklemiyor,
  Windows'ta çubuğu pencere görünmeden önce `window.rs` kaldırıyor. Pencere, ilk kareler çizilene kadar ekranın üstünde bekliyor.
- Koleksiyonda her şey açık, kilit ve fiyat yok.
- Sonuç ekranında Crowns yerine maçın sayıları var, düğmelere CHANGE RIVAL eklendi.
- Welcome'da "Learn the pieces as you play" yerine "Start against the easiest rival" yazıyor, çünkü öğreten bir bölüm yok.
- Maç tekrarının ayrı tasarımı yoktu, Match ekranının düzeninde yapıldı. Saatler kaydedilmediği için yerinde sonuç yazıyor.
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
- Açılıştaki beyaz çubuğun gittiği yalnızca Wine'da görüldü. Gerçek Windows'ta siyah bir parlama olursa
  `window.rs` içindeki `HIDDEN_FRAMES` artırılmalı.
- Pawn ve Knight, rakipte şahtan başka taş (örneğin bir piyon) varken kazanılmış oyunu hâlâ kaçırabiliyor. Düzeltmek bu
  seviyeleri oyunun genelinde güçlendireceği için bırakıldı.
- Linux'ta kenarlar tırtıklı, macroquad orada kenar yumuşatmayı açmıyor gibi görünüyor.
- Windows sürümü imzasız, Windows açılışta uyarabilir.

## Denenenler

- Hamle üretimi yayımlanmış perft sayılarıyla aynı.
- Profil ekranları boş ve 35 maçlık örnek oyuncuyla ekran görüntüsünde incelendi (`BC_SAMPLE=1`). Ad değiştirme ve maçı
  yarıda kapatma Wine altında da denendi.
- Linux sürümünde gerçek fare tıklamalarıyla beyaz ve siyah tarafta mata kadar maçlar oynandı.
- Windows sürümü Wine altında açıldı, hamle yapıldı, pencere sürüklendi, küçültüldü ve kapatıldı. Gerçek bir Windows bilgisayarda henüz denenmedi.
- Pawn ve Knight tek kalan şaha karşı 100'er konumda denendi: vezirle 100, kaleyle 99, tek piyonla 97 galibiyet.
- Efektlerin hızı ve seviyelerin zorluğu gerçek oyuncularla denenmedi.
- Seviyeler birbirine karşı: Knight-Pawn 357,5/400, Rook-Knight 388/400, Queen-Rook 199,5/200, King-Queen 39,5/40.

## Sırada ne var

Önerilen sıra, oyunun sahibi onaylamadı:

1. Oynayanların yorumuna göre efekt sürelerini (`effects.rs` başındaki sabitler) ve seviyeleri ayarla.
2. Oyunun sahibinin yorumuna göre sesleri ve müziği düzelt.
3. Steam bağlantısı, ardından arkadaşla oyun.
4. Sunucu: çevrimiçi eşleşme, puan, bakiye. `chess-core` sunucuda da hamleleri doğrulamak için hazır.
5. Mağaza ve Steam ödemesi.

## Geliştirme ortamı notları

- Linux'tan Windows sürümü: `mingw-w64` kur, `rustup target add x86_64-pc-windows-gnu`, sonra
  `cargo build --release --target x86_64-pc-windows-gnu`.
- Wine bulut ortamında "free(): invalid pointer" ile kapanırsa temiz ortamla çalıştır:
  `env -i PATH="$PATH" HOME=/tmp/wine WINEPREFIX=/tmp/wine/prefix wine better-chess.exe`.
- Linux'ta derlemek için `libasound2-dev` gerekir. Ses kartı olmayan makinede oyun sessiz çalışır, günlükte
  "Can't open PCM device" görünür. Sesi denemek için `pulseaudio` ve `module-null-sink` ile kaydedilebilir.
