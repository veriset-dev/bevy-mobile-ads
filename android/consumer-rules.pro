# Rust, köprüyü adıyla (JNI) çağırır: R8 sınıfı ve yöntemleri silmesin / yeniden adlandırmasın.
-keep class org.veriset.ads.VerisetAds { *; }

# play-services-ads → WorkManager 2.7 → Room 2.2.5. Eski Room kuralı R8 tam modunda (AGP 8+ varsayılanı) veritabanı
# sınıfının yapıcısını korumuyor; küçültülmüş yayın derlemesi açılışta "Failed to create an instance of
# androidx.work.impl.WorkDatabase" ile çöküyordu (2026-12-19, AGP 9.1).
-keep class * extends androidx.room.RoomDatabase { <init>(); }
