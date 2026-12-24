#import <AppKit/AppKit.h>
#import <CoreText/CoreText.h>
#import <ApplicationServices/ApplicationServices.h>
#import <QuartzCore/QuartzCore.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#import <libproc.h>

// 使用 Quartz 全局坐标，不假设主屏位于整个桌面的左上角。
static NSPoint cocoaPoint(CGPoint p) {
    return NSMakePoint(p.x, CGDisplayBounds(CGMainDisplayID()).size.height - p.y);
}

static id attribute(AXUIElementRef element, CFStringRef name) {
    CFTypeRef value = NULL;
    if (AXUIElementCopyAttributeValue(element, name, &value) != kAXErrorSuccess)
        return nil;
    return CFBridgingRelease(value);
}

static NSString *directory(id value) {
    NSURL *url = [value isKindOfClass:NSURL.class] ? value :
        ([value isKindOfClass:NSString.class] ? [NSURL URLWithString:value] : nil);
    if (!url.isFileURL) return nil;
    BOOL isDir = NO;
    if (![NSFileManager.defaultManager fileExistsAtPath:url.path isDirectory:&isDir] || !isDir)
        return nil;
    if ([NSWorkspace.sharedWorkspace isFilePackageAtPath:url.path]) return nil;
    return url.path;
}

// 后台、图形界面和各个辅助进程是同一个程序文件。
static BOOL sameProgram(pid_t pid) {
    char own[PROC_PIDPATHINFO_MAXSIZE], other[PROC_PIDPATHINFO_MAXSIZE];
    return proc_pidpath(getpid(), own, sizeof own) > 0 &&
           proc_pidpath(pid, other, sizeof other) > 0 && !strcmp(own, other);
}

// 落点处接收鼠标的窗口。传输小窗可能正好盖住落点：请它在本进程结束前不接鼠标（见 window.m），
// 最多等半秒。wanted 是预期的窗口号，命中它就不必再查。
NSInteger mh_window_at(NSPoint point, int64_t wanted) {
    NSInteger hit = [NSWindow windowNumberAtPoint:point belowWindowWithWindowNumber:0];
    for (int i = 0; i < 25 && hit > 0 && hit != wanted; ++i) {
        NSArray *info = CFBridgingRelease(CGWindowListCopyWindowInfo(
            kCGWindowListOptionIncludingWindow, (CGWindowID)hit));
        NSDictionary *found = info.firstObject;
        if (!sameProgram([found[(__bridge NSString *)kCGWindowOwnerPID] intValue]) ||
            [found[(__bridge NSString *)kCGWindowLayer] integerValue] <= NSFloatingWindowLevel) break;
        if (!i) [NSDistributedNotificationCenter.defaultCenter
            postNotificationName:@"RoamKeyFileDropStarting" object:@(getpid()).stringValue
            userInfo:nil deliverImmediately:YES];
        usleep(20000);
        hit = [NSWindow windowNumberAtPoint:point belowWindowWithWindowNumber:0];
    }
    return hit;
}

// 桌面图标所在的窗口属于访达。守护进程里按应用标识查进程可能过时，窗口服务总是准确的。
static pid_t desktopOwner(void) {
    NSArray *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly, kCGNullWindowID));
    for (NSDictionary *info in windows)
        if ([info[(__bridge NSString *)kCGWindowLayer] integerValue] == CGWindowLevelForKey(kCGDesktopIconWindowLevelKey))
            return [info[(__bridge NSString *)kCGWindowOwnerPID] intValue];
    return 0;
}

// Finder 的落点在松开时固定。只解析本机辅助功能树，不接受网络指定的目录。
// 访达窗口可能不提供文件夹。返回访达的进程号和窗口号（桌面是 0），由 mh_finder_drop 去问。
char *mh_drop_target(double x, double y, int *pid, int64_t *window) {
    @autoreleasepool {
        // 网页渲染视图不一定实现辅助功能命中测试。用窗口服务固定实际接收者。
        // 守护进程没有 NSApplication，不能依赖 NSWindow 的窗口编号查询。
        NSArray *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(
            kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements, kCGNullWindowID));
        pid_t owner = 0;
        NSInteger number = 0;
        for (NSDictionary *info in windows) {
            CGRect bounds;
            if ([info[(__bridge NSString *)kCGWindowLayer] integerValue] > NSFloatingWindowLevel ||
                [info[(__bridge NSString *)kCGWindowAlpha] doubleValue] <= 0 ||
                !CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)info[(__bridge NSString *)kCGWindowBounds], &bounds) ||
                !CGRectContainsPoint(bounds, CGPointMake(x,y))) continue;
            number = [info[(__bridge NSString *)kCGWindowNumber] integerValue];
            owner = [info[(__bridge NSString *)kCGWindowOwnerPID] intValue];
            break;
        }
        if (owner == getpid()) return NULL;
        NSRunningApplication *app = [NSRunningApplication runningApplicationWithProcessIdentifier:owner];
        if (owner > 0 && app && ![app.bundleIdentifier isEqualToString:@"com.apple.finder"]) {
            *pid = owner;
            *window = number;
            return NULL;
        }
        // 走到这里时，窗口服务说落点属于访达，或者那里没有窗口（桌面）。
        pid_t front = app ? owner : 0;
        AXUIElementRef system = AXUIElementCreateSystemWide();
        AXUIElementSetMessagingTimeout(system, 0.4);
        AXUIElementRef hit = NULL;
        AXError err = AXUIElementCopyElementAtPosition(system, x, y, &hit);
        CFRelease(system);
        if (err != kAXErrorSuccess || !hit) {
            NSLog(@"cannot read the drop position, accessibility error %d", err);
            *pid = number ? front : desktopOwner();
            *window = number;
            return NULL;
        }
        id item = CFBridgingRelease(hit);
        AXUIElementGetPid((__bridge AXUIElementRef)item, &owner);
        // 挡在上面的传输小窗不是落点。
        if (owner != getpid() && sameProgram(owner)) {
            *pid = number ? front : desktopOwner();
            *window = number;
            return NULL;
        }
        app = [NSRunningApplication runningApplicationWithProcessIdentifier:owner];
        if (!app || owner == getpid()) return NULL;
        if ([app.bundleIdentifier isEqualToString:@"com.apple.finder"]) {
            id win = attribute((__bridge AXUIElementRef)item, kAXWindowAttribute);
            BOOL desktop = NO, unknown = NO;
            for (int i = 0; item && i < 12; ++i) {
                AXUIElementRef ref = (__bridge AXUIElementRef)item;
                NSString *role = attribute(ref, kAXRoleAttribute);
                if ([role isEqualToString:@"AXWindow"]) { win = item; break; }
                if ([role isEqualToString:@"AXScrollArea"] || [role isEqualToString:@"AXList"])
                    desktop = YES;
                id url = attribute(ref, kAXURLAttribute);
                NSString *path = directory(url);
                if (path) return strdup(path.fileSystemRepresentation);
                // 桌面上的磁盘和叠放没有网址，不能当作松手在桌面空白处。
                if (!url && [role isEqualToString:@"AXImage"]) unknown = YES;
                item = attribute(ref, kAXParentAttribute);
            }
            NSString *path = win ? directory(attribute((__bridge AXUIElementRef)win, kAXDocumentAttribute)) : nil;
            if (number == 0 && desktop && !unknown && !path)
                path = [NSFileManager.defaultManager URLsForDirectory:NSDesktopDirectory inDomains:NSUserDomainMask].firstObject.path;
            if (path) return strdup(path.fileSystemRepresentation);
        }
        *pid = owner;
        *window = number;
        return NULL;
    }
}

@interface MHDragSource : NSView <NSDraggingSource>
@property BOOL finished;
@property BOOL accepted;
@end

@implementation MHDragSource
- (NSDragOperation)draggingSession:(NSDraggingSession *)session sourceOperationMaskForDraggingContext:(NSDraggingContext)context {
    return NSDragOperationCopy;
}
- (BOOL)ignoreModifierKeysForDraggingSession:(NSDraggingSession *)session { return YES; }
- (void)draggingSession:(NSDraggingSession *)session endedAtPoint:(NSPoint)point operation:(NSDragOperation)operation {
    self.accepted = operation != NSDragOperationNone;
    self.finished = YES;
}
@end

// 松手后可以继续移动指针。新点击、键入和滚动可能已改变同一窗口内的对话。
uint32_t mh_input_epoch(void) {
    CGEventSourceStateID state = kCGEventSourceStateCombinedSessionState;
    return CGEventSourceCounterForEventType(state, kCGEventLeftMouseDown)
         + CGEventSourceCounterForEventType(state, kCGEventRightMouseDown)
         + CGEventSourceCounterForEventType(state, kCGEventKeyDown)
         + CGEventSourceCounterForEventType(state, kCGEventScrollWheel);
}

// 事件只进入辅助进程自己的队列，所有坐标固定在松手点，不移动真实光标。
int mh_native_drop(const char *folder, double x, double y, int pid, int64_t window) {
    @autoreleasepool {
        uint32_t epoch = mh_input_epoch();
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyProhibited];
        [NSApp finishLaunching];
        NSURL *base = [NSURL fileURLWithPath:[NSString stringWithUTF8String:folder] isDirectory:YES];
        NSArray *files = [NSFileManager.defaultManager contentsOfDirectoryAtURL:base
            includingPropertiesForKeys:nil options:0 error:nil];
        if (!files.count) return 1;
        NSMutableArray *items = [NSMutableArray array];
        for (NSURL *url in files) {
            NSDraggingItem *item = [[NSDraggingItem alloc] initWithPasteboardWriter:url];
            [item setDraggingFrame:NSMakeRect(0,0,32,32) contents:[NSWorkspace.sharedWorkspace iconForFile:url.path]];
            [items addObject:item];
        }
        NSPoint point = cocoaPoint(CGPointMake(x,y));
        // 监听器会吞掉与跨机拖放配对的抬起事件，应用层的按键快照可能仍是按下。
        if (CGEventSourceButtonState(kCGEventSourceStateHIDSystemState, kCGMouseButtonLeft))
            return 2;
        int owner = 0;
        int64_t number = 0;
        char *changed = mh_drop_target(x,y,&owner,&number);
        if (changed) { free(changed); return 4; }
        NSInteger hit = mh_window_at(point, window);
        if (owner != pid || number != window || number <= 0 || hit != number)
            return 4;
        NSWindow *panel = [[NSWindow alloc] initWithContentRect:NSMakeRect(point.x-16,point.y-16,32,32)
            styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
        panel.opaque = NO;
        panel.backgroundColor = NSColor.clearColor;
        panel.ignoresMouseEvents = YES;
        MHDragSource *source = [[MHDragSource alloc] initWithFrame:NSMakeRect(0,0,32,32)];
        panel.contentView = source;
        [panel orderFrontRegardless];
        if (mh_input_epoch() != epoch) return 6;
        NSEvent *(^mouse)(NSEventType) = ^(NSEventType type) {
            return [NSEvent mouseEventWithType:type location:NSMakePoint(16,16) modifierFlags:0
                timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:panel.windowNumber
                context:nil eventNumber:1 clickCount:1 pressure:type==NSEventTypeLeftMouseUp?0:1];
        };
        NSDraggingSession *drag = [source beginDraggingSessionWithItems:items
            event:mouse(NSEventTypeLeftMouseDown) source:source];
        drag.animatesToStartingPositionsOnCancelOrFail = NO;
        // 从按下开始，在原落点连续投递拖动和松开，让异步接收区有机会确认复制。
        for (int i = 0; i < 8; i++)
            [NSApp postEvent:mouse(NSEventTypeLeftMouseDragged) atStart:NO];
        [NSApp postEvent:mouse(NSEventTypeLeftMouseUp) atStart:NO];
        NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:4];
        while (!source.finished && deadline.timeIntervalSinceNow>0) {
            NSEvent *event = [NSApp nextEventMatchingMask:NSEventMaskAny
                untilDate:[NSDate dateWithTimeIntervalSinceNow:0.05] inMode:NSDefaultRunLoopMode dequeue:YES];
            if (event) [NSApp sendEvent:event];
        }
        [panel orderOut:nil];
        // 超时或用户已切换落点时不要弹出访达打断操作。
        if (!source.finished) return 5;
        if (source.accepted) return 0;
        NSPoint current = NSEvent.mouseLocation;
        if (hypot(point.x-current.x, point.y-current.y) > 5) return 7;
        if ([NSWindow windowNumberAtPoint:point belowWindowWithWindowNumber:0] != number)
            return 4;
        return 3;
    }
}

// 拖影只显示图标和文件名，不弹出独立的提示框，也不参与命中测试。
static NSView *dragImage(NSString *name, BOOL folder, uint32_t count) {
    NSWorkspace *workspace = NSWorkspace.sharedWorkspace;
    UTType *type = folder ? UTTypeFolder : [UTType typeWithFilenameExtension:name.pathExtension];
    NSImage *icon = [workspace iconForContentType:type ?: UTTypeData];
    NSTextField *label = [NSTextField labelWithString:name];
    // 与访达列表拖影一致，尺寸用逻辑点表示，由 AppKit 处理各屏幕像素密度。
    const CGFloat row = 16, inset = 8;
    label.font = [NSFont systemFontOfSize:13];
    label.lineBreakMode = NSLineBreakByTruncatingMiddle;
    label.textColor = NSColor.whiteColor;
    // 系统首选语言会改变中西文间距。在不同语言设置下保持同一行的排版。
    if ([name rangeOfString:@"\\p{Han}" options:NSRegularExpressionSearch].location != NSNotFound &&
        [name rangeOfString:@"[\\p{Hiragana}\\p{Katakana}\\p{Hangul}]" options:NSRegularExpressionSearch].location == NSNotFound) {
        NSMutableParagraphStyle *style = [NSMutableParagraphStyle new];
        style.lineBreakMode = NSLineBreakByTruncatingMiddle;
        label.attributedStringValue = [[NSAttributedString alloc] initWithString:name attributes:@{
            NSFontAttributeName:label.font, NSForegroundColorAttributeName:NSColor.whiteColor,
            NSParagraphStyleAttributeName:style, (__bridge NSString *)kCTLanguageAttributeName:@"zh-Hans"
        }];
    }
    CGFloat width = MIN(300, ceil(label.fittingSize.width) + 8);
    int layers = (int)MIN(3u, MAX(1u, count));
    CGFloat labelX = inset + row + 2*(layers-1) + 1;
    NSTextField *badge = nil;
    CGFloat badgeWidth = 0;
    if (count > 1) {
        badge = [NSTextField labelWithString:[NSString stringWithFormat:@"%u", count]];
        badge.font = [NSFont boldSystemFontOfSize:10];
        badge.textColor = NSColor.whiteColor;
        badge.alignment = NSTextAlignmentCenter;
        badgeWidth = MAX(14, ceil(badge.fittingSize.width) + 4);
        labelX = MAX(labelX, badgeWidth + 2);
    }
    NSView *view = [[NSView alloc] initWithFrame:NSMakeRect(0, 0, labelX + width + inset, row + 2 * inset)];
    view.wantsLayer = YES;
    for (int i = layers - 1; i >= 0; --i) {
        NSImageView *item = [NSImageView imageViewWithImage:icon];
        item.imageScaling = NSImageScaleProportionallyUpOrDown;
        item.frame = NSMakeRect(inset + 2*i, inset + 2*i, row, row);
        item.alphaValue = i ? 0.65 : 1;
        item.wantsLayer = YES;
        item.layer.shadowOpacity = 0.16;
        item.layer.shadowOffset = CGSizeMake(0, -2);
        item.layer.shadowRadius = 5;
        [view addSubview:item];
    }
    NSView *selection = [[NSView alloc] initWithFrame:NSMakeRect(labelX, inset, width, row)];
    selection.wantsLayer = YES;
    selection.layer.backgroundColor = [NSColor.selectedContentBackgroundColor colorWithAlphaComponent:0.92].CGColor;
    selection.layer.cornerRadius = row / 2;
    label.frame = NSMakeRect(2, 0, width - 8, row);
    [selection addSubview:label];
    [view addSubview:selection];
    if (badge) {
        NSView *circle = [[NSView alloc] initWithFrame:NSMakeRect(0, 1, badgeWidth, 14)];
        circle.wantsLayer = YES;
        circle.layer.cornerRadius = 7;
        circle.layer.backgroundColor = NSColor.systemRedColor.CGColor;
        circle.layer.borderWidth = 1;
        circle.layer.borderColor = NSColor.whiteColor.CGColor;
        badge.frame = NSMakeRect(0, 1, badgeWidth, 12);
        [circle addSubview:badge];
        [view addSubview:circle];
    }
    return view;
}

static NSPoint dragOrigin(NSPoint mouse, NSSize size, NSRect screen) {
    // 保持图标和标签在同一行，靠近右边缘时平滑贴边，避免整个拖影突然跳到指针左侧。
    return NSMakePoint(MAX(NSMinX(screen), MIN(mouse.x - 2, NSMaxX(screen) - size.width)),
                       MAX(NSMinY(screen), MIN(mouse.y - size.height/2 - 8, NSMaxY(screen) - size.height)));
}

void mh_drag_preview(const char *filename, bool folder, uint32_t count) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyProhibited];
        [NSApp finishLaunching];
        NSView *image = dragImage([NSString stringWithUTF8String:filename],folder,count);
        NSPanel *panel = [[NSPanel alloc] initWithContentRect:image.bounds
            styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
            backing:NSBackingStoreBuffered defer:NO];
        panel.opaque = NO;
        panel.backgroundColor = NSColor.clearColor;
        panel.hasShadow = NO;
        panel.ignoresMouseEvents = YES;
        panel.hidesOnDeactivate = NO;
        panel.level = kCGDraggingWindowLevel;
        panel.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces |
                                   NSWindowCollectionBehaviorFullScreenAuxiliary |
                                   NSWindowCollectionBehaviorIgnoresCycle;
        panel.contentView = image;
        pid_t parent = getppid();
        NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:121];
        while (getppid() == parent && parent > 1 && deadline.timeIntervalSinceNow > 0) {
            @autoreleasepool {
                NSPoint p = NSEvent.mouseLocation;
                for (NSScreen *screen in NSScreen.screens) {
                    if (NSPointInRect(p,screen.frame)) {
                        [panel setFrameOrigin:dragOrigin(p,image.frame.size,screen.frame)];
                        break;
                    }
                }
                if (!panel.visible) [panel orderFrontRegardless];
                NSEvent *event = [NSApp nextEventMatchingMask:NSEventMaskAny
                    untilDate:[NSDate dateWithTimeIntervalSinceNow:1.0/60] inMode:NSDefaultRunLoopMode dequeue:YES];
                if (event) [NSApp sendEvent:event];
            }
        }
    }
}
