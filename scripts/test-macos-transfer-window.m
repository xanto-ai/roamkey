// 离屏验证传输小窗，不启动 RoamKey，不在屏幕上显示窗口，也不改动系统剪贴板。
// clang -fobjc-arc -fblocks -framework AppKit -framework CoreText -framework QuartzCore \
//   scripts/test-macos-transfer-window.m -o target/test-transfer-window
// target/test-transfer-window              检查
// target/test-transfer-window <目录>       检查，并把浅色与深色各渲染成 PNG 存入该目录（底色是近似的，不含真实的毛玻璃）
// target/test-transfer-window --window [dark]
//                                          显示真正的小窗，从标准输入读消息，用于人工查看
#undef NDEBUG
#include <assert.h>
#import "../roamkey/src/file_transfer/window.m"

static NSDictionary *set(int number, NSString *state, NSString *title, NSString *detail, id fraction, NSArray *actions, id ttl, BOOL rtl) {
    NSMutableArray *list = [NSMutableArray array];
    for (NSArray *action in actions) [list addObject:@{@"key":action[0], @"label":action[1]}];
    NSDictionary *raw = @{@"op":@"set", @"id":@(number), @"state":state, @"title":title, @"detail":detail,
        @"fraction":fraction ?: NSNull.null, @"actions":list, @"ttl":ttl ?: NSNull.null, @"rtl":@(rtl)};
    NSDictionary *message = parseMessage([NSJSONSerialization dataWithJSONObject:raw options:0 error:nil]);
    assert(message);
    return message;
}

static NSArray *feed(MHLines *lines, NSString *text) {
    return [lines feed:[text dataUsingEncoding:NSUTF8StringEncoding]];
}

static void spin(double seconds) {
    NSDate *until = [NSDate dateWithTimeIntervalSinceNow:seconds];
    while (until.timeIntervalSinceNow > 0) [NSRunLoop.mainRunLoop runMode:NSDefaultRunLoopMode beforeDate:until];
}

static NSArray *numbers(NSArray<MHRow *> *rows) { return [rows valueForKeyPath:@"message.id"]; }

static MHTransfers *transfers(NSMutableArray *sent) {
    MHTransfers *made = [MHTransfers new];
    made.emit = ^(NSDictionary *action) { [sent addObject:action]; };
    return made;
}

static void testLines(void) {
    MHLines *lines = [MHLines new];
    NSString *line = @"{\"op\":\"set\",\"id\":1,\"state\":\"running\",\"title\":\"正在接收“照片”\",\"detail\":\"\",\"fraction\":null,\"actions\":[],\"ttl\":null,\"rtl\":false}\n";
    // 逐字节到达，汉字会被拆开。
    NSData *bytes = [line dataUsingEncoding:NSUTF8StringEncoding];
    NSUInteger received = 0;
    for (NSUInteger i = 0; i < bytes.length; ++i) {
        NSArray *some = [lines feed:[bytes subdataWithRange:NSMakeRange(i, 1)]];
        received += some.count;
        assert(some.count == (i + 1 == bytes.length));
        if (some.count) assert([some[0][@"title"] isEqual:@"正在接收“照片”"]);
    }
    assert(received == 1);
    // 一次到达两行半。
    NSArray *two = feed(lines, [NSString stringWithFormat:@"%@{\"op\":\"remove\",\"id\":7}\n{\"op\":\"rem", line]);
    assert(two.count == 2 && [two[1][@"id"] isEqual:@7]);
    assert(feed(lines, @"ove\",\"id\":8}\n").count == 1);
    // 坏行忽略，不影响后面的行。
    NSString *bad = @"\n不是 JSON\n[]\n3\n{}\n{\"op\":\"set\",\"id\":1}\n{\"op\":\"set\",\"id\":\"1\",\"state\":\"done\",\"title\":\"a\"}\n"
        "{\"op\":\"set\",\"id\":1,\"state\":\"other\",\"title\":\"a\"}\n{\"op\":\"set\",\"id\":1,\"state\":3,\"title\":\"a\"}\n"
        "{\"op\":\"remove\",\"id\":true}\n{\"op\":\"other\",\"id\":1}\n";
    assert(feed(lines, bad).count == 0);
    assert([lines feed:[NSData dataWithBytes:"{\"op\":\"\xff\xfe\"}\n" length:12]].count == 0);
    assert(feed(lines, line).count == 1);
    // 可选内容缺少或类型不对时按没有处理。
    NSDictionary *plain = feed(lines, @"{\"op\":\"set\",\"id\":2,\"state\":\"failed\",\"title\":\"a\\nb\",\"actions\":[1,{\"key\":\"format\",\"label\":\"x\"},{\"key\":\"close\"},{\"key\":\"close\",\"label\":\"关闭\"}],\"ttl\":-1,\"fraction\":9}\n")[0];
    assert([plain[@"title"] isEqual:@"a b"] && [plain[@"actions"] count] == 1 && plain[@"ttl"] == NSNull.null && [plain[@"fraction"] isEqual:@1]);
    // 很长的一行正常解析，超过上限的整行丢弃。
    NSString *(^sized)(NSUInteger) = ^(NSUInteger size) {
        return [NSString stringWithFormat:@"{\"op\":\"set\",\"id\":3,\"state\":\"done\",\"title\":\"%@\"}\n", [@"" stringByPaddingToLength:size withString:@"x" startingAtIndex:0]];
    };
    assert(feed(lines, sized(200000)).count == 1);
    assert(feed(lines, sized(MAX_LINE)).count == 0);
    assert(feed(lines, line).count == 1);
}

static void testRows(void) {
    NSMutableArray *sent = [NSMutableArray array];
    MHTransfers *list = transfers(sent);
    for (int i = 1; i <= 7; ++i) [list handle:set(i, @"running", @"正在接收", @"", nil, @[@[@"cancel", @"取消"]], nil, NO)];
    // 最多显示 5 行，其余排队。
    assert(list.content.subviews.count == 5);
    assert([numbers(list.rows) isEqual:(@[@1, @2, @3, @4, @5, @6, @7])]);
    MHRow *second = list.rows[1];
    MHButton *cancel = second.buttons.firstObject;
    CGFloat height = NSHeight(list.content.frame);
    // 更新不改变顺序，也不重建这一行和正在按的按钮。
    [list handle:set(2, @"running", @"正在接收", @"", @0.5, @[@[@"cancel", @"取消"]], nil, NO)];
    assert(list.rows[1] == second && second.buttons.firstObject == cancel && second.superview == list.content);
    assert([second.bar.fraction isEqual:@0.5] && !second.bar.hidden && NSHeight(list.content.frame) == height);
    for (NSUInteger i = 1; i < 5; ++i) assert(NSMinY(list.rows[i].frame) == NSMaxY(list.rows[i-1].frame));
    [cancel performClick:nil];
    assert([sent.lastObject isEqual:(@{@"id":@2, @"action":@"cancel"})] && list.rows.count == 7);
    // 前面空出位置后，排队的行按顺序补上。
    [list handle:@{@"op":@"remove", @"id":@1}];
    [list handle:@{@"op":@"remove", @"id":@99}];
    assert(list.content.subviews.count == 5 && list.rows[4].superview && [list.rows[4].message[@"id"] isEqual:@6] && !list.rows[5].superview);
    // 有结果后没有进度条；点“关闭”由小窗移除并回报。
    [list handle:set(2, @"done", @"已放到“照片”", @"", nil, @[@[@"reveal", @"在访达中显示"], @[@"close", @"关闭"]], nil, NO)];
    assert(second.bar.hidden && second.buttons.count == 1 && second.close);
    [second.buttons.firstObject performClick:nil];
    assert([sent.lastObject isEqual:(@{@"id":@2, @"action":@"reveal"})] && [list.rows containsObject:second]);
    [second.close performClick:nil];
    assert([sent.lastObject isEqual:(@{@"id":@2, @"action":@"close"})] && ![list.rows containsObject:second] && sent.count == 3);
    for (NSNumber *left in numbers(list.rows)) [list handle:@{@"op":@"remove", @"id":left}];
    assert(!list.rows.count && !list.content.subviews.count && !NSHeight(list.content.frame));
}

// 失败的行占满时，新来的传输仍然立即显示。
static void testPriority(void) {
    NSMutableArray *sent = [NSMutableArray array];
    MHTransfers *list = transfers(sent);
    NSArray *close = @[@[@"close", @"关闭"]], *cancel = @[@[@"cancel", @"取消"]];
    NSArray *(^shown)(void) = ^{
        NSArray *rows = [list.content.subviews sortedArrayUsingComparator:^(NSView *a, NSView *b) {
            return [@(NSMinY(a.frame)) compare:@(NSMinY(b.frame))];
        }];
        CGFloat y = 0;
        for (MHRow *row in rows) {
            assert(NSMinY(row.frame) == y && row.first == !y);
            y = NSMaxY(row.frame);
        }
        assert(y == NSHeight(list.content.frame));
        return numbers(rows);
    };
    for (int i = 1; i <= 4; ++i) [list handle:set(i, @"failed", @"没有收到", @"", nil, close, nil, NO)];
    [list handle:set(5, @"info", @"已准备好", @"", nil, close, @0.5, NO)];
    MHRow *fifth = list.rows[4];
    assert([shown() isEqual:(@[@1, @2, @3, @4, @5])] && fifth.timer);
    // 失败的让出位置，会自己消失的结果留着。
    [list handle:set(6, @"running", @"正在接收", @"", nil, cancel, nil, NO)];
    assert([shown() isEqual:(@[@1, @2, @3, @5, @6])] && [numbers(list.rows) isEqual:(@[@1, @2, @3, @4, @5, @6])] && fifth.timer);
    [list.rows[5].buttons.firstObject performClick:nil];
    assert([sent isEqual:(@[@{@"id":@6, @"action":@"cancel"}])]);
    // 进行中的占满时，其他行都排队，不计时；鼠标移入移出也不会使它开始。
    for (int i = 7; i <= 11; ++i) [list handle:set(i, @"running", @"正在接收", @"", nil, cancel, nil, NO)];
    assert([shown() isEqual:(@[@6, @7, @8, @9, @10])]);
    list.hovered = YES;
    list.hovered = NO;
    assert(!fifth.timer);
    spin(0.6);
    assert(list.rows.count == 11 && sent.count == 1);
    // 刚完成的一行排在进行中的之后、失败的之前。
    [list handle:set(6, @"done", @"已放到", @"", nil, close, @5, NO)];
    assert([shown() isEqual:(@[@7, @8, @9, @10, @11])] && !list.rows[5].timer);
    for (int i = 9; i <= 11; ++i) [list handle:@{@"op":@"remove", @"id":@(i)}];
    assert([shown() isEqual:(@[@1, @5, @6, @7, @8])] && fifth.timer && list.rows[5].timer);
    for (int i = 5; i <= 8; ++i) [list handle:@{@"op":@"remove", @"id":@(i)}];
    assert([shown() isEqual:(@[@1, @2, @3, @4])]);
}

static void testTimeout(void) {
    NSMutableArray *sent = [NSMutableArray array];
    MHTransfers *list = transfers(sent);
    for (int i = 1; i <= 5; ++i) [list handle:set(i, @"running", @"正在接收", @"", nil, @[], nil, NO)];
    [list handle:set(6, @"done", @"已放到", @"", nil, @[], @0.2, NO)];
    // 排队时不计时，显示以后才开始。
    spin(0.4);
    assert(list.rows.count == 6 && !sent.count);
    [list handle:@{@"op":@"remove", @"id":@3}];
    assert(list.rows.lastObject.timer);
    // 鼠标停在上面时暂停，离开后走完剩余时间。
    list.hovered = YES;
    spin(0.4);
    assert(list.rows.count == 5 && !sent.count);
    list.hovered = NO;
    spin(0.4);
    assert(list.rows.count == 4 && [sent isEqual:(@[@{@"id":@6, @"action":@"close"}])]);
    // 更新成一直显示后不再消失。
    [list handle:set(7, @"done", @"已放到", @"", nil, @[], @0.2, NO)];
    [list handle:set(7, @"failed", @"没有收到", @"", nil, @[], nil, NO)];
    spin(0.4);
    assert(list.rows.count == 5 && sent.count == 1);
}

static void testText(void) {
    MHTransfers *list = transfers([NSMutableArray array]);
    NSString *name = [@"" stringByPaddingToLength:300 withString:@"季度归档资料" startingAtIndex:0];
    NSString *title = [NSString stringWithFormat:@"正在从“办公室电脑”接收“%@.zip”", name];
    [list handle:set(1, @"failed", title, [title stringByAppendingString:title], nil, @[@[@"close", @"关闭"]], nil, NO)];
    MHRow *row = list.rows[0];
    NSString *shown = row.title.stringValue;
    assert(shown.length < title.length && [shown containsString:@"…"] && [shown hasPrefix:@"正在从"] && [shown hasSuffix:@".zip”"]);
    assert([row.title.toolTip isEqual:title] && [row.accessibilityLabel hasPrefix:title]);
    CGFloat width = NSWidth(row.title.frame) - 4;
    assert(lineCount(row.title.attributedStringValue, width) == 2 && lineCount(row.detail.attributedStringValue, width) == 6);
    assert(NSMaxY(row.detail.frame) <= NSHeight(row.frame) && NSHeight(row.frame) < 170);
    // 附加说明另起一行，仍受行数限制。
    [list handle:set(2, @"failed", @"a\nb", @"没有收到\n已改名：\na → b", nil, @[], nil, NO)];
    row = list.rows[1];
    assert([row.title.stringValue isEqual:@"a b"] && [row.detail.stringValue isEqual:@"没有收到\n已改名：\na → b"]);
    assert(lineCount(row.detail.attributedStringValue, width) == 3);
    // 没有空格的长文件名、表情、极长的内容。
    for (NSString *text in @[[@"" stringByPaddingToLength:500 withString:@"abcdefghij" startingAtIndex:0],
                             [@"" stringByPaddingToLength:550 withString:@"👨‍👩‍👧‍👦" startingAtIndex:0],
                             [@"" stringByPaddingToLength:900000 withString:@"长 name " startingAtIndex:0]]) {
        NSAttributedString *cut = fitted(text, [NSFont systemFontOfSize:13], NSColor.labelColor, NO, 250, 2);
        assert(lineCount(cut, 250) <= 2 && cut.length > 10);
        assert([cut.string dataUsingEncoding:NSUTF8StringEncoding]);
    }
    assert([fitted(@"短", [NSFont systemFontOfSize:13], NSColor.labelColor, NO, 250, 2).string isEqual:@"短"]);
}

// 从右到左的一行是从左到右的镜像。
static void testDirection(void) {
    MHTransfers *left = transfers([NSMutableArray array]), *right = transfers([NSMutableArray array]);
    for (int i = 0; i < 2; ++i) {
        MHTransfers *list = i ? right : left;
        [list handle:set(1, @"running", @"جارٍ الاستلام", @"120 MB", @0.25, @[@[@"cancel", @"إلغاء"]], nil, i)];
        [list handle:set(2, @"failed", @"تعذر الاستلام", @"", nil, @[@[@"reveal", @"إظهار"], @[@"close", @"إغلاق"]], nil, i)];
    }
    for (NSUInteger i = 0; i < 2; ++i) {
        NSArray<NSView *> *a = left.rows[i].subviews, *b = right.rows[i].subviews;
        assert(a.count == b.count);
        for (NSUInteger k = 0; k < a.count; ++k) if (!a[k].hidden) {
            assert(NSMinX(a[k].frame) >= 0 && NSMaxX(a[k].frame) <= WIDTH);
            assert(fabs(NSMinX(a[k].frame) - (WIDTH - NSMaxX(b[k].frame))) < 0.01 && NSMinY(a[k].frame) == NSMinY(b[k].frame));
        }
    }
    CALayer *fill = right.rows[0].bar.layer.sublayers.firstObject;
    assert(fabs(CGRectGetMaxX(fill.frame) - NSWidth(right.rows[0].bar.bounds)) < 0.01);
}

// 后台已经退出时写入不能使小窗崩溃。
static void testBrokenPipe(void) {
    int ends[2], saved = dup(STDOUT_FILENO);
    assert(!pipe(ends));
    signal(SIGPIPE, SIG_IGN);
    dup2(ends[1], STDOUT_FILENO);
    writeAction(@{@"id":@1, @"action":@"cancel"});
    char text[64] = {0};
    assert(read(ends[0], text, sizeof text - 1) > 0 && !strcmp(text, "{\"action\":\"cancel\",\"id\":1}\n"));
    close(ends[0]);
    writeAction(@{@"id":@1, @"action":@"cancel"});
    dup2(saved, STDOUT_FILENO);
    close(ends[1]);
    close(saved);
}

static void testPanel(void) {
    MHTransfers *list = transfers([NSMutableArray array]);
    NSPanel *panel = transferPanel(list.content);
    assert(!panel.canBecomeKeyWindow && !panel.canBecomeMainWindow && !panel.visible);
    assert(panel.styleMask & NSWindowStyleMaskNonactivatingPanel);
    assert(panel.level > NSFloatingWindowLevel);
}

static MHTransfers *sample(BOOL rtl) {
    MHTransfers *list = transfers([NSMutableArray array]);
    if (rtl) {
        [list handle:set(1, @"running", @"جارٍ استلام “الصور” من “MacBook Pro”", @"تم استلام 120 MB من أصل 707 MB", @0.17, @[@[@"cancel", @"إلغاء"]], nil, YES)];
        [list handle:set(2, @"done", @"تم وضع “العقد.pdf” في “المستندات”", @"", nil, @[@[@"reveal", @"إظهار في Finder"], @[@"close", @"إغلاق"]], nil, YES)];
        return list;
    }
    [list handle:set(1, @"running", @"正在从“MacBook Pro”接收“产品照片”", @"已收到 120 MB，共 707 MB", @0.4, @[@[@"cancel", @"取消"]], nil, NO)];
    [list handle:set(2, @"running", @"正在从“MacBook Pro”接收 12 个项目", @"正在等待对方发送…", nil, @[@[@"cancel", @"取消"]], nil, NO)];
    [list handle:set(3, @"done", @"“合同.pdf”已放到“客户资料”", @"", nil, @[@[@"reveal", @"在访达中显示"], @[@"close", @"关闭"]], nil, NO)];
    [list handle:set(4, @"info", @"“产品照片”已收到", @"再按一次 ⌘V 即可粘贴", nil, @[@[@"close", @"关闭"]], nil, NO)];
    [list handle:set(5, @"failed", @"没能放好“2026 年第三季度客户资料与合同扫描件归档（最终确认版）以及补充协议附件.zip”",
        @"原来的文件夹不在了，没有放进去。文件已保存到接收文件夹", nil, @[@[@"reveal", @"在访达中显示"], @[@"close", @"关闭"]], nil, NO)];
    return list;
}

static void render(NSString *path, BOOL dark, BOOL rtl) {
    NSApp.appearance = [NSAppearance appearanceNamed:dark ? NSAppearanceNameDarkAqua : NSAppearanceNameAqua];
    MHTransfers *list = sample(rtl);
    NSSize size = list.content.frame.size, whole = NSMakeSize(size.width + 60, size.height + 60);
    // 面板不显示到屏幕上，只用来提供外观与图层环境。
    NSWindow *window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, whole.width, whole.height)
        styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
    NSView *root = window.contentView;
    root.wantsLayer = YES;
    MHBorder *border = [[MHBorder alloc] initWithFrame:NSMakeRect(30, 30, size.width, size.height)];
    list.content.frame = border.frame;
    [root addSubview:list.content];
    [root addSubview:border];
    [root layoutSubtreeIfNeeded];
    [root displayIfNeeded];
    [CATransaction flush];
    NSBitmapImageRep *image = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
        pixelsWide:(NSInteger)whole.width * 2 pixelsHigh:(NSInteger)whole.height * 2 bitsPerSample:8 samplesPerPixel:4
        hasAlpha:YES isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:0 bitsPerPixel:0];
    image.size = whole;
    NSGraphicsContext *context = [NSGraphicsContext graphicsContextWithBitmapImageRep:image];
    NSGraphicsContext.currentContext = context;
    [[[NSGradient alloc] initWithStartingColor:NSColor.systemIndigoColor endingColor:NSColor.systemTealColor]
        drawInRect:NSMakeRect(0, 0, whole.width, whole.height) angle:60];
    [[NSColor colorWithWhite:dark ? 0.16 : 0.96 alpha:0.75] setFill];
    [[NSBezierPath bezierPathWithRoundedRect:border.frame xRadius:RADIUS yRadius:RADIUS] fill];
    [root cacheDisplayInRect:root.bounds toBitmapImageRep:image];
    NSGraphicsContext.currentContext = nil;
    assert([[image representationUsingType:NSBitmapImageFileTypePNG properties:@{}] writeToFile:path atomically:YES]);
    printf("%s\n", path.UTF8String);
}

int main(int argc, char **argv) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        if (argc > 1 && !strcmp(argv[1], "--window")) {
            if (argc > 2) NSApp.appearance = [NSAppearance appearanceNamed:NSAppearanceNameDarkAqua];
            return mh_transfer_window();
        }
        [NSApp setActivationPolicy:NSApplicationActivationPolicyProhibited];
        [NSApp finishLaunching];
        testLines();
        testRows();
        testPriority();
        testTimeout();
        testText();
        testDirection();
        testBrokenPipe();
        testPanel();
        puts("逐行解析、顺序、排队、进行中优先、自动消失、长文字、从右到左、管道断开检查通过");
        if (argc > 1) {
            NSString *dir = @(argv[1]);
            [NSFileManager.defaultManager createDirectoryAtPath:dir withIntermediateDirectories:YES attributes:nil error:nil];
            for (int i = 0; i < 4; ++i)
                render([dir stringByAppendingPathComponent:[NSString stringWithFormat:@"transfer-%s%s.png", i & 1 ? "dark" : "light", i & 2 ? "-rtl" : ""]], i & 1, i & 2);
        }
    }
}
