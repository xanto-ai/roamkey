// 原型：松手时立刻把“文件承诺”交给访达，由访达告知目的地，内容之后再慢慢写。
#import <AppKit/AppKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
static double t0;static double T(){return NSProcessInfo.processInfo.systemUptime-t0;}
@interface S:NSView<NSDraggingSource,NSFilePromiseProviderDelegate>
@property BOOL ended;@property NSDragOperation op;@property int pending;@property double hold;@property NSString*mode;@property BOOL folder;@end
@implementation S
-(NSDragOperation)draggingSession:(NSDraggingSession*)s sourceOperationMaskForDraggingContext:(NSDraggingContext)c{return NSDragOperationCopy;}
-(void)draggingSession:(NSDraggingSession*)s endedAtPoint:(NSPoint)p operation:(NSDragOperation)o{self.ended=YES;self.op=o;printf("%.2fs 拖放结束 op=%lu\n",T(),(unsigned long)o);fflush(stdout);}
-(NSString*)filePromiseProvider:(NSFilePromiseProvider*)p fileNameForType:(NSString*)t{return p.userInfo;}
-(NSOperationQueue*)operationQueueForFilePromiseProvider:(NSFilePromiseProvider*)p{static NSOperationQueue*q;if(!q)q=[NSOperationQueue new];return q;}
-(void)filePromiseProvider:(NSFilePromiseProvider*)p writePromiseToURL:(NSURL*)u completionHandler:(void(^)(NSError*))done{
 printf("%.2fs 访达给出目的地: %s\n",T(),u.path.UTF8String);fflush(stdout);
 if([self.mode isEqual:@"now"])done(nil);           // 只取目的地，立即答复
 [NSThread sleepForTimeInterval:self.hold];           // 模拟传输
 NSError*e=nil; if(self.folder){[NSFileManager.defaultManager createDirectoryAtURL:u withIntermediateDirectories:NO attributes:nil error:&e];[@"x" writeToURL:[u URLByAppendingPathComponent:@"in.txt"] atomically:NO encoding:4 error:nil];}else [@"hello" writeToURL:u atomically:NO encoding:4 error:&e];
 printf("%.2fs 写入完成 %s\n",T(),e.description.UTF8String?:"");fflush(stdout);
 if(![self.mode isEqual:@"now"])done(e);
 dispatch_async(dispatch_get_main_queue(),^{self.pending--;});}
@end
int main(int c,char**v){@autoreleasepool{t0=NSProcessInfo.processInfo.systemUptime;double x=atof(v[1]),y=atof(v[2]);
 [NSApplication sharedApplication];[NSApp setActivationPolicy:NSApplicationActivationPolicyProhibited];[NSApp finishLaunching];
 S*s=[[S alloc]initWithFrame:NSMakeRect(0,0,32,32)];s.mode=@(v[3]);s.hold=atof(v[4]);s.folder=atoi(v[5]);
 NSMutableArray*items=[NSMutableArray new];for(int i=6;i<c;i++){NSFilePromiseProvider*p=[[NSFilePromiseProvider alloc]initWithFileType:s.folder?UTTypeFolder.identifier:UTTypeData.identifier delegate:s];p.userInfo=@(v[i]);NSDraggingItem*d=[[NSDraggingItem alloc]initWithPasteboardWriter:p];[d setDraggingFrame:NSMakeRect(0,0,32,32) contents:[NSImage imageNamed:NSImageNameFolder]];[items addObject:d];s.pending++;}
 NSPoint pt=NSMakePoint(x,CGDisplayBounds(CGMainDisplayID()).size.height-y);
 NSWindow*w=[[NSWindow alloc]initWithContentRect:NSMakeRect(pt.x-16,pt.y-16,32,32) styleMask:0 backing:NSBackingStoreBuffered defer:NO];w.opaque=NO;w.backgroundColor=NSColor.clearColor;w.ignoresMouseEvents=YES;w.contentView=s;[w orderFrontRegardless];
 NSEvent*(^m)(NSEventType)=^(NSEventType t){return [NSEvent mouseEventWithType:t location:NSMakePoint(16,16) modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:w.windowNumber context:nil eventNumber:1 clickCount:1 pressure:t==NSEventTypeLeftMouseUp?0:1];};
 [s beginDraggingSessionWithItems:items event:m(NSEventTypeLeftMouseDown) source:s];
 for(int i=0;i<8;i++)[NSApp postEvent:m(NSEventTypeLeftMouseDragged) atStart:NO];[NSApp postEvent:m(NSEventTypeLeftMouseUp) atStart:NO];
 NSDate*dl=[NSDate dateWithTimeIntervalSinceNow:s.hold+12];
 while((!s.ended||(s.op&&s.pending>0))&&dl.timeIntervalSinceNow>0){NSEvent*e=[NSApp nextEventMatchingMask:NSEventMaskAny untilDate:[NSDate dateWithTimeIntervalSinceNow:.05] inMode:NSDefaultRunLoopMode dequeue:YES];if(e)[NSApp sendEvent:e];if(s.ended)[w orderOut:nil];}
 printf("%.2fs 退出 剩余=%d\n",T(),s.pending);return s.op?0:3;}}
