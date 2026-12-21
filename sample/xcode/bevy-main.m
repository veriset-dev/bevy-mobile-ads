// Bevy örneğinin iOS kabuğu: uygulamayı winit sürer (AdsPlugin her karede çalışır).
//
// iOS 27, UIScene yaşam döngüsü olmayan uygulamayı açmaz; winit 0.30 ise sahne kullanmaz ve penceresini
// sahnesiz (UIKit'in ekran tabanlı yedek sahnesinde) oluşturur. Bu kabuk bir sahne temsilcisi tanımlar ve winit'in penceresini görünür olurken o sahneye bağlar.
#import <UIKit/UIKit.h>
#import <objc/runtime.h>

extern void main_rs(void);

static UIWindowScene *sahne;
static NSMutableArray<UIWindow *> *bekleyen;

@interface BevyScene : UIResponder <UIWindowSceneDelegate>
@end
@implementation BevyScene
- (void)scene:(UIScene *)scene willConnectToSession:(UISceneSession *)session options:(UISceneConnectionOptions *)opts {
    sahne = (UIWindowScene *)scene;
    for (UIWindow *w in bekleyen) { w.windowScene = sahne; [w makeKeyAndVisible]; }
    [bekleyen removeAllObjects];
}
@end

@implementation UIWindow (BevySahne)
- (void)bevy_makeKeyAndVisible {
    // winit'in penceresi sahnesiz ya da UIKit'in eski ekran tabanlı yedek sahnesinde: uygulamanın sahnesine taşı.
    if (!sahne) { if (!bekleyen) bekleyen = [NSMutableArray array]; [bekleyen addObject:self]; return; }
    if (self.windowScene != sahne) self.windowScene = sahne;
    [self bevy_makeKeyAndVisible];
}
@end

int main(int argc, char *argv[]) {
    method_exchangeImplementations(class_getInstanceMethod(UIWindow.class, @selector(makeKeyAndVisible)),
                                   class_getInstanceMethod(UIWindow.class, @selector(bevy_makeKeyAndVisible)));
    main_rs();
    return 0;
}
