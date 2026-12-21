// Yalnız simülatör denemesi için (dokunma aracı yok); oyununuza kopyalamayın.
// VERISET_SAMPLE_AUTOCLOSE=N verilirse açılan tam ekran reklamın kendi kapatma düğmesine N sn sonra kodla basar.
#import <UIKit/UIKit.h>

static UIControl *findClose(UIView *v) {
    if ([v isKindOfClass:UIControl.class]) {
        NSString *l = v.accessibilityLabel.lowercaseString ?: @"";
        if ([l containsString:@"close"] || [l containsString:@"dismiss"] || [l containsString:@"continue"]) return (UIControl *)v;
    }
    for (UIView *s in v.subviews) { UIControl *c = findClose(s); if (c) return c; }
    return nil;
}

static void otomatikKapat(UIWindowScene *sc) {
    double n = [NSProcessInfo.processInfo.environment[@"VERISET_SAMPLE_AUTOCLOSE"] doubleValue];
    if (n <= 0) return;
    __block UIViewController *shown = nil;
    __block NSDate *since = nil;
    [NSTimer scheduledTimerWithTimeInterval:0.25 repeats:YES block:^(NSTimer *t) {
        UIViewController *top = sc.keyWindow.rootViewController;
        while (top.presentedViewController) top = top.presentedViewController;
        if (!top.presentingViewController || top.isBeingPresented || top.isBeingDismissed) { shown = nil; return; }
        // İzin ve gizlilik formları kullanıcı tarafından yanıtlanır, kapatılmaz.
        if ([NSStringFromClass(top.class) hasPrefix:@"UMP"]) return;
        if (top != shown) { shown = top; since = NSDate.date; NSLog(@"BevyScene sunulan ekran: %@", NSStringFromClass(top.class)); return; }
        if (-since.timeIntervalSinceNow < n) return;
        shown = nil;
        UIControl *c = findClose(top.view);
        NSLog(@"BevyScene otomatik kapatma: %@", c.accessibilityLabel);
        [c sendActionsForControlEvents:UIControlEventTouchUpInside];
    }];
}

__attribute__((constructor)) static void kur(void) {
    [NSNotificationCenter.defaultCenter addObserverForName:UISceneWillConnectNotification object:nil queue:NSOperationQueue.mainQueue
                                                usingBlock:^(NSNotification *n) { otomatikKapat((UIWindowScene *)n.object); }];
}
