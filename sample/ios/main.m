// Bevy Mobile Ads iOS örnek kabuğu: pencere + 20 Hz zamanlayıcı; reklam akışı Rust'ta (sample/rust).
// Bevy oyununda bu dosya yok: winit pencereyi açar, AdsPlugin her karede çalışır.
#import <UIKit/UIKit.h>

extern void veriset_sample_start(void);
extern void veriset_sample_tick(void);
// Log satırları görünmez bir etikette birikir: UI testi akışın hangi adımda olduğunu buradan okur.
static UILabel *durumEtiketi;
static NSMutableString *gecmis;
static void durum(NSString *s) {
    NSLog(@"VerisetSample %@", s);
    dispatch_async(dispatch_get_main_queue(), ^{
        if (!gecmis) gecmis = [NSMutableString string];
        [gecmis appendFormat:@"%@\n", s];
        durumEtiketi.accessibilityLabel = gecmis;
    });
}
// Rust tarafının logları cihaz günlüğüne (Console, `log stream`) gitsin.
void veriset_sample_log(const char *s) { durum(@(s)); }

@interface SampleApp : UIResponder <UIApplicationDelegate>
@end
@implementation SampleApp
@end

// iOS 27 sahne yaşam döngüsü zorunlu: pencereyi sahne temsilcisi açar.
@interface SampleScene : UIResponder <UIWindowSceneDelegate>
@property(nonatomic, strong) UIWindow *window;
@property(nonatomic, strong) UIWindow *durumPenceresi;
@end

static UIControl *findClose(UIView *v) {
    if ([v isKindOfClass:UIControl.class]) {
        NSString *l = v.accessibilityLabel.lowercaseString ?: @"";
        if ([l containsString:@"close"] || [l containsString:@"kapat"] || [l containsString:@"dismiss"] || [l containsString:@"continue"]) return (UIControl *)v;
    }
    for (UIView *s in v.subviews) { UIControl *c = findClose(s); if (c) return c; }
    return nil;
}

@implementation SampleScene
- (void)tapped:(UITapGestureRecognizer *)g {
    CGPoint p = [g locationInView:g.view];
    durum([NSString stringWithFormat:@"DOKUNMA %.0f,%.0f", p.x, p.y]);
}
- (void)scene:(UIScene *)scene willConnectToSession:(UISceneSession *)session options:(UISceneConnectionOptions *)opts {
    self.window = [[UIWindow alloc] initWithWindowScene:(UIWindowScene *)scene];
    UIViewController *vc = [UIViewController new];
    vc.view.backgroundColor = UIColor.blackColor;
    self.window.rootViewController = vc;
    [self.window makeKeyAndVisible];
    // Afiş katmanı dokunmayı oyuna geçiriyor mu: oyun görünümüne gelen her dokunma loglanır.
    UITapGestureRecognizer *tap = [[UITapGestureRecognizer alloc] initWithTarget:self action:@selector(tapped:)];
    [vc.view addGestureRecognizer:tap];
    // Ayrı, dokunmaya kapalı pencere: tam ekran reklam ya da form açıkken de erişilebilirlik ağacında kalır.
    self.durumPenceresi = [[UIWindow alloc] initWithWindowScene:(UIWindowScene *)scene];
    self.durumPenceresi.frame = CGRectMake(0, 60, 300, 12);
    self.durumPenceresi.windowLevel = UIWindowLevelAlert + 1;
    self.durumPenceresi.userInteractionEnabled = NO;
    self.durumPenceresi.rootViewController = [UIViewController new];
    durumEtiketi = [[UILabel alloc] initWithFrame:CGRectMake(0, 0, 300, 12)];
    durumEtiketi.accessibilityIdentifier = @"durum";
    durumEtiketi.textColor = UIColor.clearColor;
    [self.durumPenceresi.rootViewController.view addSubview:durumEtiketi];
    self.durumPenceresi.hidden = NO;
    veriset_sample_start();
    // Yalnız simülatör denemesi için (dokunma aracı yok): VERISET_SAMPLE_AUTOCLOSE=N, açılan tam ekran reklamı / Ad Inspector'ı
    // N sn sonra kodla kapatır. Gerçek uygulamada kullanıcı kapatır.
    double autoclose = [NSProcessInfo.processInfo.environment[@"VERISET_SAMPLE_AUTOCLOSE"] doubleValue];
    __block UIViewController *shown = nil;
    __block NSDate *since = nil;
    [NSTimer scheduledTimerWithTimeInterval:0.05 repeats:YES block:^(NSTimer *t) {
        veriset_sample_tick();
        if (autoclose <= 0) return;
        UIViewController *top = vc;
        while (top.presentedViewController) top = top.presentedViewController;
        if (top == vc || top.isBeingPresented || top.isBeingDismissed) { shown = nil; return; }
        // İzin ve gizlilik formları kullanıcı (ya da UI testi) tarafından yanıtlanır, kapatılmaz.
        if ([NSStringFromClass(top.class) hasPrefix:@"UMP"]) return;
        if (top != shown) { shown = top; since = NSDate.date; return; }
        if (-since.timeIntervalSinceNow >= autoclose) {
            NSLog(@"VerisetSample otomatik kapatma: %@", NSStringFromClass(top.class));
            shown = nil;
            // Önce ekranın kendi kapatma düğmesine bas (Ad Inspector kapanma geri çağrısını yalnız onda verir).
            UIControl *close = findClose(top.view);
            if (close) { NSLog(@"VerisetSample kapatma düğmesi: %@", close.accessibilityLabel); [close sendActionsForControlEvents:UIControlEventTouchUpInside]; return; }
            [top.presentingViewController dismissViewControllerAnimated:YES completion:nil];
        }
    }];
}
@end

int main(int argc, char *argv[]) {
    @autoreleasepool { return UIApplicationMain(argc, argv, nil, NSStringFromClass(SampleApp.class)); }
}
