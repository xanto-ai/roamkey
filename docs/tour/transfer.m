// Draws the small window a Mac shows while files arrive, without opening it.
// The rows are the real ones: roamkey/src/file_transfer/window.m is compiled
// in, and its own messages say what they show. shots.mjs calls this program;
// the messages come from there, one line of JSON each, on standard input.
//
//   transfer <wallpaper> <out.png> < messages
//
// Only what lies behind the rows is made here. In the application the system
// blurs the desktop for it, which works for windows on the screen only: this
// is a blurred piece of the wallpaper under a veil like the system's.
#import "window.m"
#import <CoreImage/CoreImage.h>

static const CGFloat SCALE = 2, SIDE = 38, ABOVE = 34, BELOW = 44;

static NSImage *blurred(NSImage *image) {
    CIImage *input = [CIImage imageWithData:image.TIFFRepresentation];
    CIImage *soft = [[input.imageByClampingToExtent imageByApplyingGaussianBlurWithSigma:28] imageByCroppingToRect:input.extent];
    NSImage *result = [[NSImage alloc] initWithSize:image.size];
    [result addRepresentation:[NSCIImageRep imageRepWithCIImage:soft]];
    return result;
}

/** The wallpaper, as large as it has to be to cover `size`. */
static void paint(NSImage *image, NSSize size) {
    CGFloat zoom = MAX(size.width / image.size.width, size.height / image.size.height);
    NSSize full = NSMakeSize(image.size.width * zoom, image.size.height * zoom);
    [image drawInRect:NSMakeRect(size.width - full.width, size.height - full.height, full.width, full.height)
             fromRect:NSZeroRect operation:NSCompositingOperationSourceOver fraction:1];
}

int main(int argc, const char *argv[]) {
    @autoreleasepool {
        if (argc < 3) return 2;
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyProhibited];
        NSApp.appearance = [NSAppearance appearanceNamed:NSAppearanceNameAqua];

        MHTransfers *transfers = [MHTransfers new];
        // A window that is never shown: controls draw themselves in full only inside one.
        NSWindow *window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, WIDTH, 60)
            styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:YES];
        window.releasedWhenClosed = NO;
        NSView *holder = [[NSView alloc] initWithFrame:NSMakeRect(0, 0, WIDTH, 600)];
        [window setContentSize:holder.frame.size];
        window.contentView = holder;
        [holder addSubview:transfers.content];
        NSData *input = NSFileHandle.fileHandleWithStandardInput.readDataToEndOfFile;
        NSUInteger shown = 0;
        for (NSDictionary *message in [[MHLines new] feed:input]) {
            [transfers handle:message];
            ++shown;
        }
        if (!shown) return 3;
        MHBorder *border = [[MHBorder alloc] initWithFrame:transfers.content.bounds];
        [transfers.content addSubview:border];
        [holder layoutSubtreeIfNeeded];
        [CATransaction flush];

        NSSize panel = transfers.content.bounds.size;
        NSSize size = NSMakeSize(panel.width + 2 * SIDE, panel.height + ABOVE + BELOW);
        NSBitmapImageRep *(^bitmap)(NSSize) = ^(NSSize points) {
            NSBitmapImageRep *rep = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
                pixelsWide:(NSInteger)(points.width * SCALE) pixelsHigh:(NSInteger)(points.height * SCALE)
                bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES isPlanar:NO
                colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:0 bitsPerPixel:0];
            rep = [rep bitmapImageRepByRetaggingWithColorSpace:NSColorSpace.sRGBColorSpace];
            rep.size = points;
            return rep;
        };
        NSBitmapImageRep *rows = bitmap(panel);
        [transfers.content cacheDisplayInRect:transfers.content.bounds toBitmapImageRep:rows];

        NSImage *wallpaper = [[NSImage alloc] initWithContentsOfFile:@(argv[1])];
        if (!wallpaper) return 4;
        NSBitmapImageRep *picture = bitmap(size);
        [NSGraphicsContext saveGraphicsState];
        NSGraphicsContext.currentContext = [NSGraphicsContext graphicsContextWithBitmapImageRep:picture];
        paint(wallpaper, size);
        NSRect frame = NSMakeRect(SIDE, BELOW, panel.width, panel.height);
        NSBezierPath *shape = [NSBezierPath bezierPathWithRoundedRect:frame xRadius:RADIUS yRadius:RADIUS];
        [NSGraphicsContext saveGraphicsState];
        NSShadow *shadow = [NSShadow new];
        shadow.shadowColor = [NSColor colorWithWhite:0 alpha:0.32];
        shadow.shadowBlurRadius = 24;
        shadow.shadowOffset = NSMakeSize(0, -9);
        [shadow set];
        [NSColor.whiteColor setFill];
        [shape fill];
        [NSGraphicsContext restoreGraphicsState];
        [NSGraphicsContext saveGraphicsState];
        [shape addClip];
        paint(blurred(wallpaper), size);
        [[NSColor colorWithWhite:0.97 alpha:0.62] setFill];
        NSRectFillUsingOperation(frame, NSCompositingOperationSourceOver);
        [NSGraphicsContext restoreGraphicsState];
        [rows drawInRect:frame fromRect:NSZeroRect operation:NSCompositingOperationSourceOver fraction:1 respectFlipped:NO hints:nil];
        [NSGraphicsContext restoreGraphicsState];
        NSData *png = [picture representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
        return [png writeToFile:@(argv[2]) atomically:YES] ? 0 : 5;
    }
}
