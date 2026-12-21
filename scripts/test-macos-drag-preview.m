// 离屏验证拖影，不启动 Mousehop 或改动系统剪贴板。
// clang -fobjc-arc -fblocks -framework AppKit -framework CoreText -framework ApplicationServices \
//   -framework QuartzCore -framework UniformTypeIdentifiers scripts/test-macos-drag-preview.m -o target/test-drag-preview
#import "../mousehop/src/file_transfer/drop.m"

int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyProhibited];
        [NSApp finishLaunching];
        NSView *single = dragImage(@"项目归档.zip", NO, 1);
        assert(single.subviews.count == 2);
        NSImageView *icon = single.subviews.firstObject;
        NSView *selection = single.subviews.lastObject;
        NSTextField *label = selection.subviews.firstObject;
        assert(icon.image && NSEqualSizes(icon.frame.size, NSMakeSize(16, 16)));
        assert(NSMinX(selection.frame) - NSMaxX(icon.frame) == 1);
        assert(NSMidY(selection.frame) == NSMidY(icon.frame));
        assert(NSHeight(selection.frame) == 16 && selection.layer.cornerRadius == 8);
        assert([label.stringValue isEqualToString:@"项目归档.zip"] && label.font.pointSize == 13);
        assert(label.fittingSize.width <= NSWidth(label.frame));

        NSString *longName = [@"长文件名" stringByPaddingToLength:100 withString:@"长文件名" startingAtIndex:0];
        NSView *multiple = dragImage([longName stringByAppendingString:@".pdf"], NO, 12345);
        NSView *badge = multiple.subviews.lastObject;
        NSTextField *number = badge.subviews.firstObject;
        NSView *title = multiple.subviews[multiple.subviews.count - 2];
        NSTextField *longLabel = title.subviews.firstObject;
        assert([number.stringValue isEqualToString:@"12345"]);
        assert(NSMaxX(badge.frame) < NSMinX(title.frame));
        assert(NSWidth(title.frame) <= 300 && longLabel.lineBreakMode == NSLineBreakByTruncatingMiddle);

        for (NSView *image in @[single, multiple, dragImage(@"资料", YES, 2)]) {
            NSRect screen = NSMakeRect(-960, -24, 960, 1080);
            for (int y = -24; y < 1056; y += 83) {
                CGFloat last = NSMinX(screen);
                for (int x = -960; x < 0; ++x) {
                    NSPoint origin = dragOrigin(NSMakePoint(x, y), image.frame.size, screen);
                    NSRect frame = {origin, image.frame.size};
                    assert(NSContainsRect(screen, frame));
                    assert(origin.x >= last && origin.x - last <= 1);
                    last = origin.x;
                }
            }
        }
        puts("单文件样式、多选角标、长文件名、屏幕边缘和负坐标检查通过");
    }
}
