// Ekrana dokunmayı gerektiren akışlar: izin formu (web görünümü), takip izni (ATT, sistem penceresi),
// ödüllü geçiş, uygulama açılış reklamı, gizlilik seçenekleri formu ve afiş varken oyuna dokunma.
// Çalıştır: xcodebuild test -project VerisetSampleXcode.xcodeproj -scheme VerisetSampleXcode -destination 'platform=iOS Simulator,name=…'
// Uygulamanın logları (VerisetSample / VerisetAds) cihaz günlüğüne yazılır; TEST_RUNNER_SHOTS=klasör verilirse ekran görüntüleri oraya kaydedilir.
import XCTest

final class AkisTesti: XCTestCase {
    let app = XCUIApplication()
    let springboard = XCUIApplication(bundleIdentifier: "com.apple.springboard")

    func testIzinTakipIzniVeReklamlar() {
        app.launchEnvironment["VERISET_SAMPLE_EXTRA"] = "1"
        // Reklam ekranları erişilebilirlik ağacında yok: onları örneğin kendi kapatma düğmesi kapatır (20 sn sonra).
        app.launchEnvironment["VERISET_SAMPLE_AUTOCLOSE"] = "20"
        app.launchArguments += ["-AppleLanguages", "(en)", "-AppleLocale", "en_US"]
        app.launch()

        // Web görünümü düğmesi yüklenirken dokunma boşa gidebilir: takip izni penceresi gelene dek yinele.
        XCTAssertTrue(dugme(app, "Consent").waitForExistence(timeout: 90), "izin formu gelmedi")
        tekrarla(dugme(app, "Consent"), "izin formu") { self.springboard.alerts.firstMatch.exists }
        shot("ios_takip_izni")
        dokun(springboard.alerts.buttons.element(boundBy: 1), "takip izni (Allow)", 30)

        // Ödüllü geçiş → uygulama açılış reklamı → gizlilik seçenekleri formu (örnek akışı sırayla açar).
        bekle("Shown { slot: \"odul_ara\" }"); sleep(6); shot("ios_odullu_gecis")
        bekle("Shown { slot: \"acilis\" }"); sleep(4); shot("ios_acilis")
        bekle("GIZLILIK FORMU ACILIYOR"); sleep(3); shot("ios_gizlilik_secenekleri")
        // İlk izin formunun web görünümü ağaçta kalabiliyor; düğmeler aynı yerde olduğu için firstMatch'e dokunmak yeterli.
        tekrarla(dugme(app, "Consent"), "gizlilik seçenekleri formu") { self.durumu().contains("GIZLILIK FORMU KAPANDI") }

        // Afiş altta görünürken ekranın üst yarısına dokun: dokunma oyun görünümüne ulaşmalı.
        sleep(3)
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4)).tap()
        bekle("DOKUNMA")
        shot("ios_afis_dokunma")
    }

    private func durumu() -> String { app.staticTexts["durum"].label }

    /// Uygulamanın son log satırı (görünmez "durum" etiketi) beklenen metni içerene dek bekle.
    private func bekle(_ metin: String, _ sure: TimeInterval = 150) {
        let son = Date().addingTimeInterval(sure)
        while !durumu().contains(metin) && Date() < son { usleep(300_000) }
        XCTAssertTrue(durumu().contains(metin), "gelmedi: \(metin) (son: \(durumu()))")
    }

    /// Düğmeye, koşul sağlanana dek 2 sn arayla dokun (en çok 2 dk).
    private func tekrarla(_ e: XCUIElement, _ ad: String, _ bitti: () -> Bool) {
        let son = Date().addingTimeInterval(120)
        while !bitti() && Date() < son {
            if e.exists && e.isHittable { e.tap(); NSLog("AkisTesti dokunuldu: \(ad)") }
            sleep(2)
        }
        XCTAssertTrue(bitti(), "tamamlanmadı: \(ad)")
    }

    private func dugme(_ a: XCUIApplication, _ etiket: String) -> XCUIElement {
        a.descendants(matching: .any).matching(NSPredicate(format: "label ==[c] %@ AND elementType IN %@", etiket,
            [XCUIElement.ElementType.button.rawValue, XCUIElement.ElementType.link.rawValue, XCUIElement.ElementType.staticText.rawValue])).firstMatch
    }

    private func dokun(_ e: XCUIElement, _ ad: String, _ sure: TimeInterval) {
        XCTAssertTrue(e.waitForExistence(timeout: sure), "bulunamadı: \(ad)")
        // Düğme görünür ama henüz dokunulamaz olabilir (geri sayım): dokunulabilir olana dek bekle.
        let son = Date().addingTimeInterval(sure)
        while !e.isHittable && Date() < son { sleep(1) }
        e.tap()
        NSLog("AkisTesti dokunuldu: \(ad)")
    }

    private func shot(_ ad: String, bekle: XCUIElement? = nil, sure: TimeInterval = 30) {
        if let b = bekle { _ = b.waitForExistence(timeout: sure); sleep(2) }
        guard let dir = ProcessInfo.processInfo.environment["SHOTS"] else { return }
        try? XCUIScreen.main.screenshot().pngRepresentation.write(to: URL(fileURLWithPath: "\(dir)/\(ad).png"))
    }
}
