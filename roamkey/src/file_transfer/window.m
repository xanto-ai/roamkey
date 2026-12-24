#import <AppKit/AppKit.h>
#import <CoreText/CoreText.h>
#import <QuartzCore/QuartzCore.h>
#include <signal.h>

// 接收文件的进度与结果。独立的辅助进程，内容全部来自标准输入，文字由后台翻译好再传。
// 用同一个面板显示全部行，每行的位置自己计算，便于离屏检查和从右到左排列。

static const CGFloat WIDTH = 344, MARGIN = 12, RADIUS = 16;
static const CGFloat EDGE = 14, ICON = 26, TEXT_LEFT = EDGE + ICON + 11, CLOSE = 16;
static const NSUInteger MAX_ROWS = 5, MAX_LINE = 1 << 20;

// MARK: 消息

static BOOL isNumber(id value) {
    return [value isKindOfClass:NSNumber.class] && CFGetTypeID((__bridge CFTypeRef)value) != CFBooleanGetTypeID();
}

static NSString *joinLines(id value, NSString *separator) {
    if (![value isKindOfClass:NSString.class]) return @"";
    return [[value componentsSeparatedByCharactersInSet:NSCharacterSet.newlineCharacterSet] componentsJoinedByString:separator];
}

// 文件名里允许出现换行，标题和按钮不换行。说明里的换行保留，附加说明各占一行。
static NSString *oneLine(id value) { return joinLines(value, @" "); }

// 解析一行。格式不对时返回 nil，由调用者忽略。
static NSDictionary *parseMessage(NSData *line) {
    if (!line.length) return nil;
    NSDictionary *raw = [NSJSONSerialization JSONObjectWithData:line options:0 error:nil];
    if (![raw isKindOfClass:NSDictionary.class] || !isNumber(raw[@"id"])) return nil;
    if ([raw[@"op"] isEqual:@"remove"]) return @{@"op":@"remove", @"id":raw[@"id"]};
    if (![raw[@"op"] isEqual:@"set"] || ![raw[@"title"] isKindOfClass:NSString.class] ||
        ![raw[@"state"] isKindOfClass:NSString.class] ||
        ![@[@"running", @"done", @"info", @"failed"] containsObject:raw[@"state"]]) return nil;
    NSMutableArray *actions = [NSMutableArray array];
    if ([raw[@"actions"] isKindOfClass:NSArray.class]) {
        for (NSDictionary *action in raw[@"actions"]) {
            if (![action isKindOfClass:NSDictionary.class] || ![action[@"label"] isKindOfClass:NSString.class] ||
                ![action[@"key"] isKindOfClass:NSString.class] ||
                ![@[@"cancel", @"reveal", @"close"] containsObject:action[@"key"]]) continue;
            [actions addObject:@{@"key":action[@"key"], @"label":oneLine(action[@"label"])}];
        }
    }
    id fraction = isNumber(raw[@"fraction"]) ? @(MIN(1, MAX(0, [raw[@"fraction"] doubleValue]))) : NSNull.null;
    id ttl = isNumber(raw[@"ttl"]) && [raw[@"ttl"] doubleValue] >= 0 ? raw[@"ttl"] : NSNull.null;
    return @{
        @"op":@"set", @"id":raw[@"id"], @"state":raw[@"state"], @"title":oneLine(raw[@"title"]),
        @"detail":joinLines(raw[@"detail"], @"\n"), @"fraction":fraction, @"actions":actions, @"ttl":ttl,
        @"rtl":@([raw[@"rtl"] isEqual:@YES]),
    };
}

// 一次读到的可能是半行或许多行。超长的行整行丢弃，不无限占用内存。
@interface MHLines : NSObject
- (NSArray<NSDictionary *> *)feed:(NSData *)data;
@end

@implementation MHLines {
    NSMutableData *_line;
    BOOL _skipping;
}
- (NSArray<NSDictionary *> *)feed:(NSData *)data {
    if (!_line) _line = [NSMutableData data];
    NSMutableArray *messages = [NSMutableArray array];
    const char *at = data.bytes, *end = at + data.length;
    while (at < end) {
        const char *newline = memchr(at, '\n', end - at);
        size_t length = (newline ?: end) - at;
        if (_line.length + length > MAX_LINE) {
            _skipping = YES;
            _line.length = 0;
        }
        if (!_skipping) [_line appendBytes:at length:length];
        if (!newline) break;
        NSDictionary *message = _skipping ? nil : parseMessage(_line);
        if (message) [messages addObject:message];
        _line.length = 0;
        _skipping = NO;
        at = newline + 1;
    }
    return messages;
}
@end

// MARK: 文字

static NSAttributedString *styled(NSString *text, NSFont *font, NSColor *color, BOOL rtl) {
    NSMutableParagraphStyle *style = [NSMutableParagraphStyle new];
    style.lineBreakMode = NSLineBreakByWordWrapping;
    style.alignment = rtl ? NSTextAlignmentRight : NSTextAlignmentLeft;
    style.baseWritingDirection = rtl ? NSWritingDirectionRightToLeft : NSWritingDirectionLeftToRight;
    return [[NSAttributedString alloc] initWithString:text attributes:@{
        NSFontAttributeName:font, NSForegroundColorAttributeName:color, NSParagraphStyleAttributeName:style }];
}

static NSUInteger lineCount(NSAttributedString *text, CGFloat width) {
    CTTypesetterRef setter = CTTypesetterCreateWithAttributedString((__bridge CFAttributedStringRef)text);
    NSUInteger lines = 0;
    for (CFIndex at = 0; at < (CFIndex)text.length; ++lines)
        at += MAX(1, CTTypesetterSuggestLineBreak(setter, at, width));
    CFRelease(setter);
    return lines;
}

// 系统的“中间省略”只对单行有效。多行时自己找出放得下的最长内容，保留开头与结尾（扩展名）。
static NSAttributedString *fitted(NSString *text, NSFont *font, NSColor *color, BOOL rtl, CGFloat width, NSUInteger lines) {
    NSUInteger low = 0, high = MIN(text.length, 600u);
    if (text.length == high) {
        NSAttributedString *whole = styled(text, font, color, rtl);
        if (lineCount(whole, width) <= lines) return whole;
    }
    NSAttributedString *best = styled(@"…", font, color, rtl);
    while (low < high) {
        NSUInteger keep = (low + high + 1) / 2;
        // 不拆开表情和带附加符号的字。
        NSUInteger head = [text rangeOfComposedCharacterSequenceAtIndex:keep - keep / 2].location;
        NSUInteger tail = text.length - keep / 2;
        if (tail < text.length) {
            NSRange edge = [text rangeOfComposedCharacterSequenceAtIndex:tail];
            if (edge.location < tail) tail = NSMaxRange(edge);
        }
        NSAttributedString *candidate = styled([NSString stringWithFormat:@"%@…%@",
            [text substringToIndex:head], [text substringFromIndex:tail]], font, color, rtl);
        if (lineCount(candidate, width) <= lines) {
            best = candidate;
            low = keep;
        } else high = keep - 1;
    }
    return best;
}

// MARK: 控件

// 系统的分隔线等颜色在毛玻璃上按叠加方式设计，直接画会发白。这里按深浅色自己给。
static NSColor *tone(NSColor *light, NSColor *dark) {
    return [NSColor colorWithName:nil dynamicProvider:^(NSAppearance *appearance) {
        NSAppearanceName name = [appearance bestMatchFromAppearancesWithNames:
            @[NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSAppearanceNameVibrantLight, NSAppearanceNameVibrantDark]];
        return [@[NSAppearanceNameDarkAqua, NSAppearanceNameVibrantDark] containsObject:name] ? dark : light;
    }];
}

static NSColor *shade(CGFloat light, CGFloat dark) {
    return tone([NSColor colorWithWhite:0 alpha:light], [NSColor colorWithWhite:1 alpha:dark]);
}

// 面板从不取得焦点，系统进度条在那里是灰色的，所以自己画。
@interface MHBar : NSView
@property (nonatomic, strong) NSNumber *fraction; // nil 是不定进度
@property (nonatomic) BOOL rtl;
@end

@implementation MHBar {
    CALayer *_fill;
}
- (instancetype)initWithFrame:(NSRect)frame {
    if (!(self = [super initWithFrame:frame])) return nil;
    self.wantsLayer = YES;
    self.layer.masksToBounds = YES;
    _fill = [CALayer layer];
    [self.layer addSublayer:_fill];
    self.accessibilityElement = YES;
    self.accessibilityRole = NSAccessibilityProgressIndicatorRole;
    self.accessibilityMinValue = @0;
    self.accessibilityMaxValue = @1;
    return self;
}
- (BOOL)wantsUpdateLayer { return YES; }
- (void)updateLayer {
    self.layer.backgroundColor = shade(0.12, 0.18).CGColor;
    _fill.backgroundColor = NSColor.controlAccentColor.CGColor;
}
- (void)setFraction:(NSNumber *)fraction {
    BOOL animate = _fraction && fraction && self.window;
    _fraction = fraction;
    self.accessibilityValue = fraction;
    [self place:animate];
}
- (void)setFrame:(NSRect)frame {
    if (NSEqualRects(frame, self.frame)) return;
    super.frame = frame;
    [self place:NO];
}
// 移出窗口时动画会被清除，回来时重新开始。
- (void)viewDidMoveToWindow {
    [super viewDidMoveToWindow];
    [self place:NO];
}
- (void)place:(BOOL)animate {
    CGFloat width = NSWidth(self.bounds), height = NSHeight(self.bounds);
    if (!width) return;
    [CATransaction begin];
    CATransaction.disableActions = !animate;
    self.layer.cornerRadius = _fill.cornerRadius = height / 2;
    CGFloat filled = _fraction ? MAX(height, width * _fraction.doubleValue) : width * 0.3;
    if (_fraction && !_fraction.doubleValue) filled = 0;
    _fill.frame = CGRectMake(_rtl ? width - filled : 0, 0, filled, height);
    [CATransaction commit];
    if (_fraction) {
        [_fill removeAllAnimations];
    } else if (![_fill animationForKey:@"busy"]) {
        // 动画由系统的窗口服务播放，本进程不需要定时醒来。
        BOOL still = NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion;
        CABasicAnimation *busy = [CABasicAnimation animationWithKeyPath:still ? @"opacity" : @"position.x"];
        busy.fromValue = still ? @1 : @(_rtl ? width + filled / 2 : -filled / 2);
        busy.toValue = still ? @0.4 : @(_rtl ? -filled / 2 : width + filled / 2);
        busy.duration = still ? 1.2 : 1.4;
        busy.autoreverses = still;
        busy.repeatCount = HUGE_VALF;
        busy.timingFunction = [CAMediaTimingFunction functionWithName:kCAMediaTimingFunctionEaseInEaseOut];
        [_fill addAnimation:busy forKey:@"busy"];
    }
}
@end

@interface MHButton : NSButton
@property (copy) NSString *key;
@end

@implementation MHButton
// 面板不是当前窗口，第一次点击就要生效。
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }
- (BOOL)canBecomeKeyView { return NO; }
@end

// MARK: 一行

@interface MHRow : NSView
@property (strong) NSDictionary *message;
@property (strong) NSImageView *icon;
@property (strong) NSTextField *title;
@property (strong) NSTextField *detail;
@property (strong) MHBar *bar;
@property (strong) NSArray<MHButton *> *buttons; // 除“关闭”以外的操作
@property (strong) MHButton *close;
@property (nonatomic) BOOL first;
@property NSTimeInterval remaining; // 负数表示一直显示
@property (strong) NSDate *deadline;
@property (strong) NSTimer *timer;
@end

@implementation MHRow
- (instancetype)init {
    if (!(self = [super initWithFrame:NSMakeRect(0, 0, WIDTH, 0)])) return nil;
    self.icon = [NSImageView new];
    self.icon.imageScaling = NSImageScaleNone;
    self.icon.cell.accessibilityElement = NO;
    self.title = [NSTextField wrappingLabelWithString:@""];
    self.detail = [NSTextField wrappingLabelWithString:@""];
    self.title.selectable = self.detail.selectable = NO;
    self.bar = [MHBar new];
    self.buttons = @[];
    for (NSView *view in @[self.icon, self.title, self.detail, self.bar]) [self addSubview:view];
    self.accessibilityElement = YES;
    self.accessibilityRole = NSAccessibilityGroupRole;
    self.remaining = -1;
    return self;
}
- (BOOL)isFlipped { return YES; }
- (void)setFirst:(BOOL)first {
    if (_first != first) self.needsDisplay = YES;
    _first = first;
}
- (void)drawRect:(NSRect)dirty {
    if (self.first) return;
    BOOL rtl = [self.message[@"rtl"] boolValue];
    [shade(0.1, 0.12) setFill];
    NSRectFillUsingOperation(NSMakeRect(rtl ? EDGE : TEXT_LEFT, 0, WIDTH - TEXT_LEFT - EDGE, 1), NSCompositingOperationSourceOver);
}

- (MHButton *)buttonFor:(NSDictionary *)action target:(id)target {
    NSString *label = action[@"label"];
    MHButton *button;
    if ([action[@"key"] isEqual:@"close"]) {
        NSImage *image = [[NSImage imageWithSystemSymbolName:@"xmark" accessibilityDescription:label]
            imageWithSymbolConfiguration:[NSImageSymbolConfiguration configurationWithPointSize:10 weight:NSFontWeightSemibold]];
        button = [MHButton buttonWithImage:image target:target action:@selector(pressed:)];
        button.bordered = NO;
        button.contentTintColor = NSColor.secondaryLabelColor;
        button.toolTip = label;
    } else {
        button = [MHButton buttonWithTitle:label target:target action:@selector(pressed:)];
        button.controlSize = NSControlSizeSmall;
        button.font = [NSFont systemFontOfSize:NSFont.smallSystemFontSize];
        ((NSButtonCell *)button.cell).lineBreakMode = NSLineBreakByTruncatingTail;
    }
    button.key = action[@"key"];
    button.accessibilityLabel = label;
    [self addSubview:button];
    return button;
}

// 更新内容。按钮只在操作变化时重建，正在按下的按钮不会被进度更新打断。
- (void)apply:(NSDictionary *)message target:(id)target {
    NSDictionary *old = self.message;
    self.message = message;
    BOOL rtl = [message[@"rtl"] boolValue];
    if (![old[@"state"] isEqual:message[@"state"]]) {
        NSArray *look = @{
            @"running": @[@"arrow.down.circle.fill", NSColor.controlAccentColor],
            @"done": @[@"checkmark.circle.fill", NSColor.systemGreenColor],
            @"info": @[@"info.circle.fill", NSColor.controlAccentColor],
            @"failed": @[@"exclamationmark.triangle.fill", NSColor.systemOrangeColor],
        }[message[@"state"]];
        NSImageSymbolConfiguration *size = [NSImageSymbolConfiguration configurationWithPointSize:21 weight:NSFontWeightRegular];
        NSImageSymbolConfiguration *colors = [NSImageSymbolConfiguration configurationWithPaletteColors:@[NSColor.whiteColor, look[1]]];
        self.icon.image = [[NSImage imageWithSystemSymbolName:look[0] accessibilityDescription:nil]
            imageWithSymbolConfiguration:[size configurationByApplyingConfiguration:colors]];
    }
    if (![old[@"actions"] isEqual:message[@"actions"]]) {
        [self.buttons makeObjectsPerformSelector:@selector(removeFromSuperview)];
        [self.close removeFromSuperview];
        self.close = nil;
        NSMutableArray *buttons = [NSMutableArray array];
        for (NSDictionary *action in message[@"actions"]) {
            BOOL isClose = [action[@"key"] isEqual:@"close"];
            if (isClose && self.close) continue;
            MHButton *button = [self buttonFor:action target:target];
            if (isClose) self.close = button; else [buttons addObject:button];
        }
        self.buttons = buttons;
    }
    self.userInterfaceLayoutDirection = self.bar.userInterfaceLayoutDirection =
        rtl ? NSUserInterfaceLayoutDirectionRightToLeft : NSUserInterfaceLayoutDirectionLeftToRight;
    self.bar.hidden = ![message[@"state"] isEqual:@"running"];
    self.bar.rtl = rtl;
    self.bar.fraction = self.bar.hidden ? @0 : (isNumber(message[@"fraction"]) ? message[@"fraction"] : nil);
    self.bar.accessibilityLabel = message[@"title"];
    self.accessibilityLabel = self.spoken;
    if (!old || ![old[@"rtl"] isEqual:message[@"rtl"]]) self.needsDisplay = YES;
}

- (NSString *)spoken {
    NSString *title = self.message[@"title"], *detail = self.message[@"detail"];
    return detail.length ? [NSString stringWithFormat:@"%@\n%@", title, detail] : title;
}

// 坐标按从左到右计算，从右到左时整行镜像。
- (void)place:(NSView *)view x:(CGFloat)x y:(CGFloat)y width:(CGFloat)width height:(CGFloat)height {
    if ([self.message[@"rtl"] boolValue]) x = WIDTH - x - width;
    view.frame = NSMakeRect(x, y, width, height);
}

- (CGFloat)placeText:(NSTextField *)field text:(NSString *)text font:(NSFont *)font color:(NSColor *)color
               lines:(NSUInteger)lines y:(CGFloat)y width:(CGFloat)width {
    field.hidden = !text.length;
    if (field.hidden) return y;
    // 文本框左右各有 2 点内边距，向外扩出使文字与其他元素对齐。
    NSAttributedString *value = fitted(text, font, color, [self.message[@"rtl"] boolValue], width, lines);
    if (![field.attributedStringValue isEqualToAttributedString:value]) field.attributedStringValue = value;
    field.maximumNumberOfLines = (NSInteger)lines;
    field.toolTip = [value.string isEqualToString:text] ? nil : text;
    field.accessibilityLabel = text;
    CGFloat height = ceil([field.cell cellSizeForBounds:NSMakeRect(0, 0, width + 4, 1000)].height);
    [self place:field x:TEXT_LEFT - 2 y:y width:width + 4 height:height];
    return y + height;
}

// 排好各元素并返回这一行的高度。
- (CGFloat)arrange {
    BOOL running = !self.bar.hidden;
    CGFloat right = WIDTH - EDGE, y = 12;
    CGFloat width = right - TEXT_LEFT - (self.close ? CLOSE + 6 : 0);
    [self place:self.icon x:EDGE y:y - 1 width:ICON height:ICON];
    if (self.close) [self place:self.close x:right - CLOSE + 3 y:y width:CLOSE height:CLOSE];
    y = [self placeText:self.title text:self.message[@"title"] font:[NSFont systemFontOfSize:13 weight:NSFontWeightSemibold]
                  color:NSColor.labelColor lines:2 y:y width:width];
    // 数字等宽，进度更新时文字不左右抖动。
    y = [self placeText:self.detail text:self.message[@"detail"] font:[NSFont monospacedDigitSystemFontOfSize:11 weight:NSFontWeightRegular]
                  color:NSColor.secondaryLabelColor lines:6 y:y + 2 width:width];
    CGFloat height = 0;
    for (MHButton *button in self.buttons) height = MAX(height, ceil(button.fittingSize.height));
    if (running) {
        // 进度条在左，“取消”在同一行的末尾。
        y += 6;
        CGFloat x = right;
        for (MHButton *button in self.buttons.reverseObjectEnumerator) {
            CGFloat size = MIN(120, ceil(button.fittingSize.width));
            [self place:button x:x - size y:y width:size height:height];
            x -= size + 8;
        }
        height = MAX(height, 5);
        [self place:self.bar x:TEXT_LEFT y:y + floor((height - 5) / 2) width:x - (self.buttons.count ? 2 : 0) - TEXT_LEFT height:5];
        y += height;
    } else if (self.buttons.count) {
        y += 7;
        CGFloat x = TEXT_LEFT;
        for (MHButton *button in self.buttons) {
            CGFloat size = MIN(right - x, ceil(button.fittingSize.width));
            if (size < 30) { x = TEXT_LEFT; y += height + 6; size = MIN(right - x, ceil(button.fittingSize.width)); }
            [self place:button x:x y:y width:size height:height];
            x += size + 8;
        }
        y += height;
    }
    return MAX(y, 12 + ICON) + 12;
}
@end

// MARK: 全部行

// 圆角与毛玻璃用系统推荐的遮罩，阴影才会贴合圆角。
static NSImage *cornerMask(void) {
    NSImage *mask = [NSImage imageWithSize:NSMakeSize(RADIUS * 2 + 1, RADIUS * 2 + 1) flipped:NO drawingHandler:^(NSRect rect) {
        [NSColor.blackColor setFill];
        [[NSBezierPath bezierPathWithRoundedRect:rect xRadius:RADIUS yRadius:RADIUS] fill];
        return YES;
    }];
    mask.capInsets = NSEdgeInsetsMake(RADIUS, RADIUS, RADIUS, RADIUS);
    mask.resizingMode = NSImageResizingModeStretch;
    return mask;
}

// 边缘的细线，在与底色接近的壁纸上也能看出轮廓。增强对比度时加深。
@interface MHBorder : NSView
@end

@implementation MHBorder
- (NSView *)hitTest:(NSPoint)point { return nil; }
- (void)drawRect:(NSRect)dirty {
    BOOL strong = NSWorkspace.sharedWorkspace.accessibilityDisplayShouldIncreaseContrast;
    [strong ? shade(0.6, 0.7) : shade(0.14, 0.2) setStroke];
    [[NSBezierPath bezierPathWithRoundedRect:NSInsetRect(self.bounds, 0.5, 0.5) xRadius:RADIUS - 0.5 yRadius:RADIUS - 0.5] stroke];
}
@end

@interface MHContent : NSView
@property (copy) void (^hover)(BOOL inside);
@end

@implementation MHContent
- (BOOL)isFlipped { return YES; }
// 毛玻璃上再铺一层半透明底色，背后是深色网页或照片时文字仍然清楚。
- (void)drawRect:(NSRect)dirty {
    [tone([NSColor colorWithWhite:0.98 alpha:0.5], [NSColor colorWithWhite:0.14 alpha:0.45]) setFill];
    [[NSBezierPath bezierPathWithRoundedRect:self.bounds xRadius:RADIUS yRadius:RADIUS] fill];
}
- (void)updateTrackingAreas {
    [super updateTrackingAreas];
    if (self.trackingAreas.count) return;
    [self addTrackingArea:[[NSTrackingArea alloc] initWithRect:NSZeroRect
        options:NSTrackingMouseEnteredAndExited | NSTrackingActiveAlways | NSTrackingInVisibleRect owner:self userInfo:nil]];
}
- (void)mouseEntered:(NSEvent *)event { self.hover(YES); }
- (void)mouseExited:(NSEvent *)event { self.hover(NO); }
@end

@interface MHPanel : NSPanel
@end

@implementation MHPanel
- (BOOL)canBecomeKeyWindow { return NO; }
- (BOOL)canBecomeMainWindow { return NO; }
@end

@interface MHTransfers : NSObject
@property (strong) NSMutableArray<MHRow *> *rows; // 按出现的顺序，显示哪些见 visible
@property (strong) MHContent *content;
@property (strong) NSPanel *panel;                // 离屏检查时为空
@property (copy) void (^emit)(NSDictionary *action);
@property (nonatomic) BOOL hovered;
@property (strong) NSTimer *hoverCheck;
@end

@implementation MHTransfers
- (instancetype)init {
    if (!(self = [super init])) return nil;
    self.rows = [NSMutableArray array];
    self.content = [[MHContent alloc] initWithFrame:NSMakeRect(0, 0, WIDTH, 0)];
    __weak MHTransfers *weak = self;
    self.content.hover = ^(BOOL inside) { weak.hovered = inside; };
    return self;
}

- (MHRow *)rowFor:(NSNumber *)number {
    for (MHRow *row in self.rows) if ([row.message[@"id"] isEqual:number]) return row;
    return nil;
}

// 显示的行，按出现的顺序，最多 MAX_ROWS 行，其余排队。先选进行中的，再选会自己消失的结果，最后才是一直留着的失败：
// 不关闭以前的失败，也能看到新传输的进度与结果。
- (NSArray<MHRow *> *)visible {
    NSMutableIndexSet *chosen = [NSMutableIndexSet indexSet];
    for (NSArray *states in @[@[@"running"], @[@"done", @"info"], @[@"failed"]])
        for (NSUInteger i = 0; i < self.rows.count && chosen.count < MAX_ROWS; ++i)
            if ([states containsObject:self.rows[i].message[@"state"]]) [chosen addIndex:i];
    return [self.rows objectsAtIndexes:chosen];
}

- (void)handle:(NSDictionary *)message {
    MHRow *row = [self rowFor:message[@"id"]];
    if ([message[@"op"] isEqual:@"remove"]) {
        if (row) [self remove:row];
        return;
    }
    BOOL changed = ![row.message[@"state"] isEqual:message[@"state"]];
    if (!row) {
        row = [MHRow new];
        [self.rows addObject:row];
    }
    [row apply:message target:self];
    [self stop:row];
    row.remaining = isNumber(message[@"ttl"]) ? [message[@"ttl"] doubleValue] : -1;
    [self layout];
    // 面板不取得焦点，旁白不会自己读到它。只在出现和有结果时说一次，进度不反复打断。
    if (changed && self.panel) NSAccessibilityPostNotificationWithUserInfo(self.panel,
        NSAccessibilityAnnouncementRequestedNotification, @{
            NSAccessibilityAnnouncementKey:row.spoken,
            NSAccessibilityPriorityKey:@([message[@"state"] isEqual:@"failed"] ? NSAccessibilityPriorityHigh : NSAccessibilityPriorityMedium) });
}

- (void)remove:(MHRow *)row {
    [self stop:row];
    [self.rows removeObject:row];
    if (self.rows.count || !self.panel.visible) {
        [row removeFromSuperview];
        [self layout];
        return;
    }
    // 最后一行淡出后再收起窗口。淡出时又来了新的一行就恢复显示。
    self.hovered = NO;
    [NSAnimationContext runAnimationGroup:^(NSAnimationContext *context) {
        context.duration = 0.2;
        self.panel.animator.alphaValue = 0;
    } completionHandler:^{
        [row removeFromSuperview];
        if (self.rows.count) return;
        [self.panel orderOut:nil];
        [self layout];
    }];
}

- (void)layout {
    CGFloat y = 0;
    BOOL still = NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion;
    NSArray<MHRow *> *visible = self.visible;
    // 让出位置的行回去排队，停止计时。正在淡出的最后一行也可能还在。
    for (MHRow *row in self.content.subviews.copy) if (![visible containsObject:row]) {
        [self stop:row];
        [row removeFromSuperview];
    }
    for (MHRow *row in visible) {
        row.first = row == visible.firstObject;
        CGFloat height = [row arrange];
        row.frame = NSMakeRect(0, y, WIDTH, height);
        y += height;
        if (!row.superview) {
            [self.content addSubview:row];
            if (self.panel.visible && !still) {
                row.alphaValue = 0;
                [NSAnimationContext runAnimationGroup:^(NSAnimationContext *context) {
                    context.duration = 0.2;
                    row.animator.alphaValue = 1;
                } completionHandler:nil];
            }
        }
        // 排队的行从真正显示时开始计时。
        [self start:row];
    }
    if (!self.panel) {
        [self.content setFrameSize:NSMakeSize(WIDTH, y)];
        return;
    }
    if (!self.rows.count) return;
    [self reposition:y];
    if (self.panel.visible && self.panel.alphaValue == 1) return;
    if (!self.panel.visible) self.panel.alphaValue = 0;
    [self.panel orderFrontRegardless];
    [NSAnimationContext runAnimationGroup:^(NSAnimationContext *context) {
        context.duration = still ? 0 : 0.2;
        self.panel.animator.alphaValue = 1;
    } completionHandler:nil];
}

// 第一块屏幕是有菜单栏的主屏幕。上边缘固定，行数变化时向下伸缩。
- (void)reposition:(CGFloat)height {
    NSRect area = NSScreen.screens.firstObject.visibleFrame;
    NSRect frame = NSMakeRect(NSMaxX(area) - WIDTH - MARGIN, NSMaxY(area) - MARGIN - height, WIDTH, height);
    if (NSEqualRects(frame, self.panel.frame)) return;
    [self.panel setFrame:frame display:YES];
    [self.panel invalidateShadow];
}

- (void)screensChanged:(NSNotification *)note {
    [self reposition:NSHeight(self.panel.frame)];
}

// MARK: 自动消失

- (void)start:(MHRow *)row {
    if (row.remaining < 0 || row.timer || self.hovered) return;
    row.deadline = [NSDate dateWithTimeIntervalSinceNow:row.remaining];
    row.timer = [NSTimer scheduledTimerWithTimeInterval:row.remaining target:self
        selector:@selector(expired:) userInfo:row repeats:NO];
}

- (void)stop:(MHRow *)row {
    if (!row.timer) return;
    row.remaining = MAX(0, row.deadline.timeIntervalSinceNow);
    [row.timer invalidate];
    row.timer = nil;
}

- (void)expired:(NSTimer *)timer {
    [self finish:timer.userInfo action:@"close"];
}

// 鼠标停在面板上时全部暂停：上面的行消失会让下面的行移到指针下，容易点错。
- (void)setHovered:(BOOL)hovered {
    if (_hovered == hovered) return;
    _hovered = hovered;
    [self.hoverCheck invalidate];
    self.hoverCheck = nil;
    for (MHRow *row in self.visible) hovered ? [self stop:row] : [self start:row];
    // 指针被直接移走或面板变小时可能收不到“离开”。只在停留期间核对。
    if (hovered && self.panel) self.hoverCheck = [NSTimer scheduledTimerWithTimeInterval:1 target:self
        selector:@selector(checkHover) userInfo:nil repeats:YES];
}

- (void)checkHover {
    if (!NSPointInRect(NSEvent.mouseLocation, self.panel.frame)) self.hovered = NO;
}

// MARK: 用户操作

- (void)pressed:(MHButton *)button {
    [self finish:(MHRow *)button.superview action:button.key];
}

- (void)finish:(MHRow *)row action:(NSString *)action {
    if (![self.rows containsObject:row]) return;
    self.emit(@{@"id":row.message[@"id"], @"action":action});
    if ([action isEqualToString:@"close"]) [self remove:row];
}

// 投递文件的辅助进程发现本窗口盖住了落点（drop.m 的 mh_window_at）。它结束之前不接鼠标。
- (void)makeWay:(NSNotification *)note {
    pid_t pid = [note.object intValue];
    if (pid <= 1) return;
    static NSUInteger waiting;
    self.panel.ignoresMouseEvents = YES;
    self.hovered = NO;
    ++waiting;
    dispatch_source_t gone = dispatch_source_create(DISPATCH_SOURCE_TYPE_PROC, (uintptr_t)pid,
        DISPATCH_PROC_EXIT, dispatch_get_main_queue());
    // 进程已经不在时也会立即收到一次。处理函数持有 gone，取消时释放。
    dispatch_source_set_event_handler(gone, ^{
        dispatch_source_cancel(gone);
        if (!--waiting) self.panel.ignoresMouseEvents = NO;
    });
    dispatch_resume(gone);
}
@end

static NSPanel *transferPanel(NSView *content) {
    NSPanel *panel = [[MHPanel alloc] initWithContentRect:NSMakeRect(0, 0, WIDTH, 60)
        styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
        backing:NSBackingStoreBuffered defer:NO];
    panel.opaque = NO;
    panel.backgroundColor = NSColor.clearColor;
    panel.hasShadow = YES;
    panel.hidesOnDeactivate = NO;
    panel.releasedWhenClosed = NO;
    panel.allowsToolTipsWhenApplicationIsInactive = YES;
    // 在普通窗口和菜单栏之上、弹出菜单之下。落点判断会跳过这一层（见 mh_drop_target）。
    panel.level = NSStatusWindowLevel;
    panel.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces |
                               NSWindowCollectionBehaviorStationary |
                               NSWindowCollectionBehaviorFullScreenAuxiliary |
                               NSWindowCollectionBehaviorIgnoresCycle;
    // 开启“减弱透明度”时由系统换成不透明底色。
    NSVisualEffectView *glass = [[NSVisualEffectView alloc] initWithFrame:NSMakeRect(0, 0, WIDTH, 60)];
    glass.material = NSVisualEffectMaterialPopover;
    glass.blendingMode = NSVisualEffectBlendingModeBehindWindow;
    glass.state = NSVisualEffectStateActive;
    glass.maskImage = cornerMask();
    panel.contentView = glass;
    MHBorder *border = [[MHBorder alloc] initWithFrame:glass.bounds];
    content.frame = glass.bounds;
    content.autoresizingMask = border.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
    [glass addSubview:content];
    [glass addSubview:border];
    return panel;
}

// 后台已经退出时写入会失败，随后标准输入也会关闭，不需要在这里处理。
static void writeAction(NSDictionary *action) {
    NSMutableData *line = [[NSJSONSerialization dataWithJSONObject:action options:NSJSONWritingSortedKeys error:nil] mutableCopy];
    [line appendBytes:"\n" length:1];
    const char *at = line.bytes;
    for (size_t left = line.length; left;) {
        ssize_t written = write(STDOUT_FILENO, at, left);
        if (written < 0 && errno == EINTR) continue;
        if (written <= 0) return;
        at += written;
        left -= (size_t)written;
    }
}

int mh_transfer_window(void) {
    @autoreleasepool {
        signal(SIGPIPE, SIG_IGN);
        [NSApplication sharedApplication];
        // 不出现在程序坞和切换器里，但旁白仍能找到它的窗口。
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        MHTransfers *transfers = [MHTransfers new];
        transfers.panel = transferPanel(transfers.content);
        transfers.emit = ^(NSDictionary *action) { writeAction(action); };
        [NSNotificationCenter.defaultCenter addObserver:transfers selector:@selector(screensChanged:)
            name:NSApplicationDidChangeScreenParametersNotification object:nil];
        // 程序在后台时系统默认会推迟投递。
        [NSDistributedNotificationCenter.defaultCenter addObserver:transfers selector:@selector(makeWay:)
            name:@"RoamKeyFileDropStarting" object:nil suspensionBehavior:NSNotificationSuspensionBehaviorDeliverImmediately];
        dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
            MHLines *lines = [MHLines new];
            char buffer[16384];
            for (;;) {
                @autoreleasepool {
                    ssize_t count = read(STDIN_FILENO, buffer, sizeof buffer);
                    if (count < 0 && errno == EINTR) continue;
                    if (count <= 0) break;
                    NSArray *messages = [lines feed:[NSData dataWithBytes:buffer length:(size_t)count]];
                    if (messages.count) dispatch_async(dispatch_get_main_queue(), ^{
                        for (NSDictionary *message in messages) [transfers handle:message];
                    });
                }
            }
            dispatch_async(dispatch_get_main_queue(), ^{
                [NSApp stop:nil];
                // 停止只在处理完下一个事件后生效。
                [NSApp postEvent:[NSEvent otherEventWithType:NSEventTypeApplicationDefined location:NSZeroPoint
                    modifierFlags:0 timestamp:0 windowNumber:0 context:nil subtype:0 data1:0 data2:0] atStart:YES];
            });
        });
        [NSApp run];
        return 0;
    }
}
