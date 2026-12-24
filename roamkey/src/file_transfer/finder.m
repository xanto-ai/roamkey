#import <AppKit/AppKit.h>
#import <ApplicationServices/ApplicationServices.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

// 向访达询问目的地：拖拽时松手在哪个文件夹，粘贴时会放到哪个文件夹。
// 两个函数都在辅助进程里运行，不写任何文件。

NSInteger mh_window_at(NSPoint point, int64_t wanted); // drop.m

// 只接受磁盘上现存的文件夹。应用等文件包在访达里是一个文件，不能往里放。
static char *folderPath(NSURL *url) {
    BOOL isDir = NO;
    if (!url.isFileURL ||
        ![NSFileManager.defaultManager fileExistsAtPath:url.path isDirectory:&isDir] || !isDir ||
        [NSWorkspace.sharedWorkspace isFilePackageAtPath:url.path]) return NULL;
    return strdup(url.path.fileSystemRepresentation);
}

static BOOL isFinder(pid_t pid) {
    return [[NSRunningApplication runningApplicationWithProcessIdentifier:pid].bundleIdentifier
        isEqualToString:@"com.apple.finder"];
}

// 落点处仍是松手时的那个访达窗口。window 为 0 时必须是访达的桌面，桌面没有固定的窗口号。
static BOOL sameFinderWindow(NSPoint point, pid_t pid, int64_t window) {
    NSInteger hit = mh_window_at(point, window);
    if (hit <= 0 || (window && hit != window)) return NO;
    NSArray *windows = CFBridgingRelease(CGWindowListCopyWindowInfo(
        kCGWindowListOptionIncludingWindow, (CGWindowID)hit));
    NSDictionary *info = windows.firstObject;
    if ([info[(__bridge NSString *)kCGWindowOwnerPID] intValue] != pid) return NO;
    return window || [info[(__bridge NSString *)kCGWindowLayer] integerValue] ==
        CGWindowLevelForKey(kCGDesktopIconWindowLevelKey);
}

@interface MHPromiseSource : NSView <NSDraggingSource, NSFilePromiseProviderDelegate>
@property BOOL finished;
@property BOOL accepted;
@property (strong) NSURL *folder;
@property (strong) NSOperationQueue *queue;
@end

@implementation MHPromiseSource
- (NSDragOperation)draggingSession:(NSDraggingSession *)session sourceOperationMaskForDraggingContext:(NSDraggingContext)context {
    return NSDragOperationCopy;
}
- (BOOL)ignoreModifierKeysForDraggingSession:(NSDraggingSession *)session { return YES; }
- (void)draggingSession:(NSDraggingSession *)session endedAtPoint:(NSPoint)point operation:(NSDragOperation)operation {
    self.accepted = operation != NSDragOperationNone;
    self.finished = YES;
}
- (NSString *)filePromiseProvider:(NSFilePromiseProvider *)provider fileNameForType:(NSString *)type {
    return provider.userInfo;
}
- (NSOperationQueue *)operationQueueForFilePromiseProvider:(NSFilePromiseProvider *)provider {
    return self.queue;
}
// 在后台队列里调用。只取所在的文件夹，答复“用户取消”，访达便不会留下任何东西。
- (void)filePromiseProvider:(NSFilePromiseProvider *)provider writePromiseToURL:(NSURL *)url
          completionHandler:(void (^)(NSError *))done {
    NSURL *folder = url.URLByDeletingLastPathComponent;
    done([NSError errorWithDomain:NSCocoaErrorDomain code:NSUserCancelledError userInfo:nil]);
    // 状态只在主线程读写，同时唤醒等在那里的事件循环。
    dispatch_async(dispatch_get_main_queue(), ^{ self.folder = folder; });
}
@end

// 与 mh_native_drop 相同的投递方法，内容换成一个文件承诺。访达在写入之前会给出完整的目标路径。
int mh_finder_drop(double x, double y, int pid, int64_t window, char **dir) {
    @autoreleasepool {
        *dir = NULL;
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyProhibited];
        [NSApp finishLaunching];
        if (CGEventSourceButtonState(kCGEventSourceStateHIDSystemState, kCGMouseButtonLeft))
            return 2;
        NSPoint point = NSMakePoint(x, CGDisplayBounds(CGMainDisplayID()).size.height - y);
        if (pid <= 0 || window < 0 || !isFinder(pid) || !sameFinderWindow(point, pid, window)) return 4;

        MHPromiseSource *source = [[MHPromiseSource alloc] initWithFrame:NSMakeRect(0,0,32,32)];
        source.queue = [NSOperationQueue new];
        NSFilePromiseProvider *promise = [[NSFilePromiseProvider alloc]
            initWithFileType:UTTypeFolder.identifier delegate:source];
        // 随机名不会与那里的任何内容重名，访达也就不会询问是否替换。
        promise.userInfo = [@"RoamKey-" stringByAppendingString:NSUUID.UUID.UUIDString];
        NSDraggingItem *item = [[NSDraggingItem alloc] initWithPasteboardWriter:promise];
        // 文件已经“放下”，不再显示第二个拖影。
        [item setDraggingFrame:NSMakeRect(0,0,32,32) contents:[[NSImage alloc] initWithSize:NSMakeSize(32,32)]];

        NSWindow *panel = [[NSWindow alloc] initWithContentRect:NSMakeRect(point.x-16,point.y-16,32,32)
            styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
        panel.opaque = NO;
        panel.backgroundColor = NSColor.clearColor;
        panel.ignoresMouseEvents = YES;
        panel.contentView = source;
        [panel orderFrontRegardless];
        NSEvent *(^mouse)(NSEventType) = ^(NSEventType type) {
            return [NSEvent mouseEventWithType:type location:NSMakePoint(16,16) modifierFlags:0
                timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:panel.windowNumber
                context:nil eventNumber:1 clickCount:1 pressure:type==NSEventTypeLeftMouseUp?0:1];
        };
        NSDraggingSession *drag = [source beginDraggingSessionWithItems:@[item]
            event:mouse(NSEventTypeLeftMouseDown) source:source];
        drag.animatesToStartingPositionsOnCancelOrFail = NO;
        for (int i = 0; i < 8; i++)
            [NSApp postEvent:mouse(NSEventTypeLeftMouseDragged) atStart:NO];
        [NSApp postEvent:mouse(NSEventTypeLeftMouseUp) atStart:NO];
        // 访达接受之后才来要内容，可能晚于拖放结束。
        NSDate *deadline = [NSDate dateWithTimeIntervalSinceNow:4];
        while (!(source.finished && (source.folder || !source.accepted)) && deadline.timeIntervalSinceNow > 0) {
            NSEvent *event = [NSApp nextEventMatchingMask:NSEventMaskAny
                untilDate:[NSDate dateWithTimeIntervalSinceNow:0.05] inMode:NSDefaultRunLoopMode dequeue:YES];
            if (event) [NSApp sendEvent:event];
        }
        [panel orderOut:nil];
        if (!source.folder) return source.finished && !source.accepted ? 3 : 5;
        *dir = folderPath(source.folder);
        return *dir ? 0 : 3;
    }
}

static id axValue(AXUIElementRef element, CFStringRef name, AXError *error) {
    CFTypeRef value = NULL;
    *error = AXUIElementCopyAttributeValue(element, name, &value);
    return *error == kAXErrorSuccess ? CFBridgingRelease(value) : nil;
}

// 键盘输入的去向。0 是访达的文件区域，其余同 mh_finder_paste_folder。
static int keyboardFocus(pid_t finder) {
    AXError error;
    pid_t owner = 0;
    id app = CFBridgingRelease(AXUIElementCreateSystemWide());
    AXUIElementSetMessagingTimeout((__bridge AXUIElementRef)app, 0.5);
    id focus = axValue((__bridge AXUIElementRef)app, kAXFocusedUIElementAttribute, &error);
    if (!focus) {
        id active = axValue((__bridge AXUIElementRef)app, kAXFocusedApplicationAttribute, &error);
        if (active && AXUIElementGetPid((__bridge AXUIElementRef)active, &owner) == kAXErrorSuccess &&
            owner != finder) return 1;
        app = CFBridgingRelease(AXUIElementCreateApplication(finder));
        AXUIElementSetMessagingTimeout((__bridge AXUIElementRef)app, 0.5);
        focus = axValue((__bridge AXUIElementRef)app, kAXFocusedUIElementAttribute, &error);
        // 没有任何东西取得焦点时不可能在输入文字。读不到则不能断定，按错误处理。
        if (!focus) return error == kAXErrorNoValue ? 0 : 5;
    }
    AXUIElementRef element = (__bridge AXUIElementRef)focus;
    AXUIElementGetPid(element, &owner);
    // 聚焦搜索这类浮窗不会改变最前面的程序，但按键归它。
    if (owner != finder) return 1;
    NSString *role = axValue(element, kAXRoleAttribute, &error);
    if (!role) return 5;
    return [@[@"AXTextField", @"AXTextArea", @"AXComboBox"] containsObject:role] ? 2 : 0;
}

// 访达最前面的窗口及其标题，用来判断等待用户回答期间换没换地方。
static NSArray *finderFront(pid_t finder) {
    AXError error;
    id app = CFBridgingRelease(AXUIElementCreateApplication(finder));
    AXUIElementSetMessagingTimeout((__bridge AXUIElementRef)app, 0.5);
    id window = axValue((__bridge AXUIElementRef)app, kAXFocusedWindowAttribute, &error);
    if (!window) return @[];
    return @[window, axValue((__bridge AXUIElementRef)window, kAXTitleAttribute, &error) ?: @""];
}

// 访达脚本里“container 的某个属性”。container 为空时是访达自己的属性。
static NSAppleEventDescriptor *specifier(DescType class, OSType form, NSAppleEventDescriptor *key, NSAppleEventDescriptor *container) {
    NSAppleEventDescriptor *made = [NSAppleEventDescriptor recordDescriptor];
    [made setDescriptor:[NSAppleEventDescriptor descriptorWithTypeCode:class] forKeyword:keyAEDesiredClass];
    [made setDescriptor:container ?: [NSAppleEventDescriptor nullDescriptor] forKeyword:keyAEContainer];
    [made setDescriptor:[NSAppleEventDescriptor descriptorWithEnumCode:form] forKeyword:keyAEKeyForm];
    [made setDescriptor:key forKeyword:keyAEKeyData];
    return [made coerceToDescriptorType:typeObjectSpecifier];
}

static NSAppleEventDescriptor *property(OSType name, NSAppleEventDescriptor *container) {
    return specifier(cProperty, formPropertyID, [NSAppleEventDescriptor descriptorWithTypeCode:name], container);
}

// 等同于 tell application "Finder" to get …，不需要加载脚本组件。
static NSAppleEventDescriptor *ask(NSAppleEventDescriptor *finder, NSAppleEventDescriptor *what, BOOL alias, OSStatus *status) {
    NSAppleEventDescriptor *event = [NSAppleEventDescriptor appleEventWithEventClass:kAECoreSuite
        eventID:kAEGetData targetDescriptor:finder returnID:kAutoGenerateReturnID transactionID:kAnyTransactionID];
    [event setParamDescriptor:what forKeyword:keyDirectObject];
    if (alias) [event setParamDescriptor:[NSAppleEventDescriptor descriptorWithTypeCode:typeAlias] forKeyword:keyAERequestedType];
    NSError *error = nil;
    NSAppleEventDescriptor *reply = [event sendEventWithOptions:NSAppleEventSendWaitForReply | NSAppleEventSendNeverInteract
                                                        timeout:3 error:&error];
    *status = reply ? [reply paramDescriptorForKeyword:keyErrorNumber].int32Value : (OSStatus)error.code;
    return *status == noErr ? [reply paramDescriptorForKeyword:keyDirectObject] : nil;
}

static NSURL *fileURL(NSAppleEventDescriptor *alias) {
    return [alias coerceToDescriptorType:typeFileURL].fileURLValue;
}

static NSURL *inside(NSURL *folder, NSArray<NSString *> *names) {
    for (NSString *name in names) folder = [folder URLByAppendingPathComponent:name isDirectory:YES];
    return folder;
}

// 访达用“磁盘名、文件夹名……”表示插入位置。外接硬盘可以和别的磁盘重名（系统自己就有一个隐藏的 Data），
// 再交给访达解析会落到另一块盘上。最前面窗口的位置能直接取得真实路径，插入位置就在它里面时以它为准。
static NSURL *insertionFolder(NSAppleEventDescriptor *finder, OSStatus *status) {
    NSAppleEventDescriptor *place = ask(finder, property('pins', nil), NO, status);
    if (!place) return nil;
    OSStatus ignored;
    NSAppleEventDescriptor *shown = property('fvtg', specifier('brow', formAbsolutePosition,
        [NSAppleEventDescriptor descriptorWithInt32:1], nil));
    NSData *base = ask(finder, shown, NO, &ignored).data;
    NSMutableArray<NSString *> *names = [NSMutableArray array];
    NSAppleEventDescriptor *at = place;
    while (at.descriptorType == typeObjectSpecifier) {
        if ([at.data isEqual:base]) {
            return inside(fileURL(ask(finder, shown, YES, &ignored)), names);
        }
        NSAppleEventDescriptor *key = [at descriptorForKeyword:keyAEKeyData];
        if ([at descriptorForKeyword:keyAEDesiredClass].typeCodeValue == 'cdis') {
            // 不在最前面窗口里的位置，例如桌面。磁盘名必须唯一。
            NSMutableArray<NSURL *> *disks = [NSMutableArray array];
            for (NSURL *volume in [NSFileManager.defaultManager mountedVolumeURLsIncludingResourceValuesForKeys:@[NSURLVolumeNameKey] options:0]) {
                NSString *name = nil;
                [volume getResourceValue:&name forKey:NSURLVolumeNameKey error:nil];
                if ([name isEqual:key.stringValue]) [disks addObject:volume];
            }
            if (disks.count != 1) {
                NSLog(@"cannot tell which disk the folder is on, %lu have the same name", (unsigned long)disks.count);
                return nil;
            }
            return inside(disks[0], names);
        }
        // 访达里的“/”在磁盘上是“:”。
        if (key.stringValue) [names insertObject:[key.stringValue stringByReplacingOccurrencesOfString:@"/" withString:@":"] atIndex:0];
        at = [at descriptorForKeyword:keyAEContainer];
    }
    // 启动磁盘不靠名字表示，访达解析它不会弄错。
    return fileURL(ask(finder, place, YES, status));
}

int mh_finder_paste_folder(void (*asking)(void), char **dir) {
    @autoreleasepool {
        *dir = NULL;
        // 没有应用对象就没有连接窗口服务，系统不会告诉我们键盘焦点在哪里。
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyProhibited];
        // 长期运行的后台进程里这个值会过时或为空（见 input-capture 的 frontmost_app.rs）。
        // 辅助进程每次新启动，第一次读取时直接向系统查询。
        NSRunningApplication *front = NSWorkspace.sharedWorkspace.frontmostApplication;
        if (![front.bundleIdentifier isEqualToString:@"com.apple.finder"]) return 1;
        pid_t pid = front.processIdentifier;
        int focus = keyboardFocus(pid);
        if (focus) return focus;

        NSAppleEventDescriptor *finder = [NSAppleEventDescriptor descriptorWithProcessIdentifier:pid];
        OSStatus status = AEDeterminePermissionToAutomateTarget(finder.aeDesc, typeWildCard, typeWildCard, false);
        if (status == errAEEventWouldRequireUserConsent) {
            NSArray *before = finderFront(pid);
            if (asking) asking();
            // 一直等到用户回答。
            status = AEDeterminePermissionToAutomateTarget(finder.aeDesc, typeWildCard, typeWildCard, true);
            // 目的地以按键时为准。回答之前换了窗口或文件夹，就不能再按现在的位置放。
            if (status == noErr && ![finderFront(pid) isEqual:before]) return 5;
        }
        if (status == errAEEventNotPermitted || status == errAEEventWouldRequireUserConsent) return 3;
        if (status != noErr) {
            NSLog(@"cannot check whether Finder may be asked, error %d", (int)status);
            return 5;
        }
        NSURL *folder = insertionFolder(finder, &status);
        if (status == errAEEventNotPermitted) return 3;
        if (status == errAETimeout || status == connectionInvalid || status == procNotFound) {
            NSLog(@"Finder did not answer, error %d", (int)status);
            return 5;
        }
        // “最近使用”、标签和搜索结果不是磁盘上的文件夹，访达答复错误或不能转换。
        *dir = folderPath(folder);
        return *dir ? 0 : 4;
    }
}
