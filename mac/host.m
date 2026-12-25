#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>
#import <WebKit/WebKit.h>

static void onMain(dispatch_block_t work) {
    if (NSThread.isMainThread) work();
    else dispatch_sync(dispatch_get_main_queue(), work);
}

static UInt32 flags(UInt32 mods) {
    return ((mods & 8) ? cmdKey : 0) | ((mods & 4) ? shiftKey : 0)
         | ((mods & 2) ? controlKey : 0) | ((mods & 1) ? optionKey : 0);
}

int ks_check(UInt32 code, UInt32 mods, int *status) {
    __block int result = -1;
    onMain(^{
        @autoreleasepool {
            EventHotKeyRef ref = NULL;
            EventHotKeyID identifier = { 0x4b536370, 1 };
            OSStatus err = RegisterEventHotKey(code, flags(mods), identifier,
                GetApplicationEventTarget(), kEventHotKeyExclusive, &ref);
            if (err == noErr) {
                err = UnregisterEventHotKey(ref);
                if (err == noErr) result = 0;
            } else if (err == eventHotKeyExistsErr) {
                result = 1;
            }
            *status = err;
        }
    });
    return result;
}

int ks_system(UInt32 *buffer, size_t capacity) {
    __block int count = -1;
    onMain(^{
        @autoreleasepool {
            CFArrayRef raw = NULL;
            if (CopySymbolicHotKeys(&raw) != noErr || !raw) return;
            NSArray *items = CFBridgingRelease(raw);
            count = 0;
            for (NSDictionary *entry in items) {
                if (![entry[(__bridge NSString *)kHISymbolicHotKeyEnabled] boolValue]) continue;
                NSNumber *code = entry[(__bridge NSString *)kHISymbolicHotKeyCode];
                NSNumber *mods = entry[(__bridge NSString *)kHISymbolicHotKeyModifiers];
                if (!code || !mods || code.unsignedIntValue > 127) continue;
                UInt32 mask = mods.unsignedIntValue;
                if (mask & ~flags(15)) continue;
                UInt32 bits = ((mask & cmdKey) ? 8 : 0) | ((mask & shiftKey) ? 4 : 0)
                            | ((mask & controlKey) ? 2 : 0) | ((mask & optionKey) ? 1 : 0);
                if ((size_t)count == capacity) { count = -1; break; }
                buffer[count++] = (bits << 16) | code.unsignedIntValue;
            }
        }
    });
    return count;
}

bool ks_running(const char *name) {
    __block bool seen = false;
    onMain(^{
        @autoreleasepool {
            NSString *wanted = [NSString stringWithUTF8String:name];
            for (NSRunningApplication *item in NSWorkspace.sharedWorkspace.runningApplications) {
                if ([item.executableURL.lastPathComponent isEqualToString:wanted]) {
                    seen = true;
                    break;
                }
            }
        }
    });
    return seen;
}

@interface KSHost : NSObject <NSWindowDelegate, WKNavigationDelegate, WKScriptMessageHandler>
@property(nonatomic,strong) NSWindow *window;
@property(nonatomic,strong) WKWebView *view;
@property(nonatomic,strong) NSURL *home;
@end

@implementation KSHost
- (void)windowWillClose:(NSNotification *)note { [NSApp terminate:nil]; }
- (void)webView:(WKWebView *)view decidePolicyForNavigationAction:(WKNavigationAction *)action
        decisionHandler:(void (^)(WKNavigationActionPolicy))handler {
    BOOL ok = action.targetFrame.isMainFrame && [action.request.URL isEqual:self.home];
    handler(ok ? WKNavigationActionPolicyAllow : WKNavigationActionPolicyCancel);
}
- (void)userContentController:(WKUserContentController *)controller didReceiveScriptMessage:(WKScriptMessage *)message {
    if (!message.frameInfo.isMainFrame || ![self.view.URL isEqual:self.home]
            || ![message.body isKindOfClass:NSString.class]) return;
    NSData *data = [message.body dataUsingEncoding:NSUTF8StringEncoding];
    NSSavePanel *panel = [NSSavePanel savePanel];
    panel.nameFieldStringValue = @"KeyScope.json";
    [panel beginSheetModalForWindow:self.window completionHandler:^(NSModalResponse result) {
        if (result != NSModalResponseOK) return;
        NSError *error = nil;
        if (![data writeToURL:panel.URL options:NSDataWritingAtomic error:&error])
            [NSApp presentError:error];
    }];
}
- (void)webView:(WKWebView *)view didFinishNavigation:(WKNavigation *)navigation {
    if (!getenv("KEYSCOPE_UI_TEST")) return;
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 3*NSEC_PER_SEC), dispatch_get_main_queue(), ^{
        [view evaluateJavaScript:@"[document.querySelectorAll('.slot:not(:disabled)').length,document.querySelector('#combo').value,document.querySelector('#alts').childElementCount,document.querySelector('#local').className]"
             completionHandler:^(id result, NSError *error) {
                if (error) NSLog(@"%@", error);
                NSArray *ui = result;
                NSLog(@"UI check (keys, combo, suggestions, connection): %@", ui);
                BOOL ok = ui.count == 4 && [ui[0] intValue] == 48 &&
                    [ui[1] isEqual:@"Cmd+Shift+A"] && [ui[2] intValue] > 0 && [ui[3] isEqual:@"local"];
                exit(ok ? 0 : 1);
             }];
    });
}
@end

static void installMenus(void) {
    NSMenu *bar = [NSMenu new];
    NSMenuItem *main = [bar addItemWithTitle:@"KeyScope" action:nil keyEquivalent:@""];
    main.submenu = [[NSMenu alloc] initWithTitle:@"KeyScope"];
    [main.submenu addItemWithTitle:@"Quit KeyScope" action:@selector(terminate:) keyEquivalent:@"q"];
    NSMenuItem *edit = [bar addItemWithTitle:@"Edit" action:nil keyEquivalent:@""];
    edit.submenu = [[NSMenu alloc] initWithTitle:@"Edit"];
    [edit.submenu addItemWithTitle:@"Cut" action:@selector(cut:) keyEquivalent:@"x"];
    [edit.submenu addItemWithTitle:@"Copy" action:@selector(copy:) keyEquivalent:@"c"];
    [edit.submenu addItemWithTitle:@"Paste" action:@selector(paste:) keyEquivalent:@"v"];
    [edit.submenu addItemWithTitle:@"Select All" action:@selector(selectAll:) keyEquivalent:@"a"];
    NSApp.mainMenu = bar;
}

int ks_window(const char *url) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        installMenus();
        KSHost *host = [KSHost new];
        host.home = [NSURL URLWithString:[NSString stringWithUTF8String:url]];
        NSRect screen = NSScreen.mainScreen.visibleFrame;
        NSRect frame = NSMakeRect(0,0,MIN(1160,screen.size.width),MIN(880,screen.size.height-40));
        host.window = [[NSWindow alloc] initWithContentRect:frame
           styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskMiniaturizable | NSWindowStyleMaskResizable
           backing:NSBackingStoreBuffered defer:NO];
        host.window.title = @"KeyScope";
        host.window.releasedWhenClosed = NO;
        host.window.contentMinSize = NSMakeSize(540, 480);
        host.window.delegate = host;
        WKWebViewConfiguration *config = [WKWebViewConfiguration new];
        config.websiteDataStore = WKWebsiteDataStore.nonPersistentDataStore;
        [config.userContentController addScriptMessageHandler:host name:@"saveBindings"];
        host.view = [[WKWebView alloc] initWithFrame:frame configuration:config];
        if (!host.view) return 1;
        host.view.navigationDelegate = host;
        host.window.contentView = host.view;
        [host.window center];
        [host.window makeKeyAndOrderFront:nil];
        [host.view loadRequest:[NSURLRequest requestWithURL:host.home]];
        [NSApp activateIgnoringOtherApps:YES];
        [NSApp run];
        return 0;
    }
}
