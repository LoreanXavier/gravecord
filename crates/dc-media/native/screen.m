#import "apple_media.h"
#import <AudioToolbox/AudioToolbox.h>
#import <CoreGraphics/CoreGraphics.h>
#import <ScreenCaptureKit/ScreenCaptureKit.h>
#import <unistd.h>

static dispatch_time_t gc_deadline(void) {
    return dispatch_time(DISPATCH_TIME_NOW, 5 * NSEC_PER_SEC);
}

static void gc_permission_error(bool *permission_denied, NSError *error) {
    if (permission_denied && [error.domain isEqualToString:SCStreamErrorDomain] &&
        error.code == SCStreamErrorUserDeclined) {
        *permission_denied = true;
    }
}

static SCShareableContent *gc_content(char *error, size_t capacity, bool *permission_denied) {
    if (!CGPreflightScreenCaptureAccess() && !CGRequestScreenCaptureAccess()) {
        if (permission_denied) {
            *permission_denied = true;
        }
        gc_error(error, capacity,
                 @"Allow Gravecord in System Settings > Privacy & Security > Screen & System Audio Recording");
        return nil;
    }
    dispatch_semaphore_t done = dispatch_semaphore_create(0);
    __block SCShareableContent *content = nil;
    __block NSError *failure = nil;
    [SCShareableContent getShareableContentExcludingDesktopWindows:YES
                                              onScreenWindowsOnly:YES
                                                completionHandler:^(SCShareableContent *result, NSError *err) {
        content = result;
        failure = err;
        dispatch_semaphore_signal(done);
    }];
    if (dispatch_semaphore_wait(done, gc_deadline()) != 0) {
        gc_error(error, capacity, @"Could not list shareable screens in time");
        return nil;
    }
    if (!content) {
        gc_permission_error(permission_denied, failure);
        gc_error(error, capacity, failure.localizedDescription ?: @"Could not list shareable screens");
    }
    return content;
}

static SCContentFilter *gc_window_filter(SCWindow *window) {
    return [[SCContentFilter alloc] initWithDesktopIndependentWindow:window];
}

static SCContentFilter *gc_filter(SCShareableContent *content, uint32_t id, bool window) {
    if (window) {
        for (SCWindow *item in content.windows) {
            if (item.windowID == id && item.owningApplication.processID != getpid()) {
                return gc_window_filter(item);
            }
        }
    } else {
        for (SCDisplay *item in content.displays) {
            if (item.displayID == id) {
                return [[SCContentFilter alloc] initWithDisplay:item excludingWindows:@[]];
            }
        }
    }
    return nil;
}

static CGSize gc_pixel_size(SCContentFilter *filter) {
    CGSize size = filter.contentRect.size;
    return CGSizeMake(round(size.width * filter.pointPixelScale),
                      round(size.height * filter.pointPixelScale));
}

bool gc_screen_sources(GCScreenSource emit, void *context, char *error, size_t error_len, bool *permission_denied) {
    @autoreleasepool {
        SCShareableContent *content = gc_content(error, error_len, permission_denied);
        if (!content) {
            return false;
        }
        NSUInteger index = 0;
        for (SCDisplay *display in content.displays) {
            NSString *name = content.displays.count == 1 ?
                @"Entire screen" : [NSString stringWithFormat:@"Screen %lu", (unsigned long)++index];
            CGDisplayModeRef mode = CGDisplayCopyDisplayMode(display.displayID);
            SCContentFilter *filter = [[SCContentFilter alloc] initWithDisplay:display excludingWindows:@[]];
            CGSize size = gc_pixel_size(filter);
            double refresh = mode ? CGDisplayModeGetRefreshRate(mode) : 0;
            if (mode) {
                CGDisplayModeRelease(mode);
            }
            emit(context, display.displayID, false, name.UTF8String,
                 (uint32_t)size.width, (uint32_t)size.height, (uint32_t)round(refresh), 0);
        }
        for (SCWindow *window in content.windows) {
            pid_t pid = window.owningApplication.processID;
            if (window.windowLayer != 0 || pid <= 0 || pid == getpid() || !window.isOnScreen) {
                continue;
            }
            NSString *name = window.title.length > 0 ? window.title : window.owningApplication.applicationName;
            if (name.length == 0) {
                continue;
            }
            CGSize size = gc_pixel_size(gc_window_filter(window));
            emit(context, window.windowID, true, name.UTF8String,
                 (uint32_t)size.width, (uint32_t)size.height, 0, (uint32_t)pid);
        }
        return true;
    }
}

bool gc_screen_window_dimensions(uint32_t source_id, uint32_t *width, uint32_t *height) {
    @autoreleasepool {
        NSArray<NSDictionary *> *windows = CFBridgingRelease(
            CGWindowListCopyWindowInfo(kCGWindowListOptionIncludingWindow, source_id));
        NSDictionary *info = windows.firstObject;
        NSDictionary *value = info[(__bridge NSString *)kCGWindowBounds];
        CGRect bounds;
        if (!value || !CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)value, &bounds) ||
            CGRectIsEmpty(bounds)) {
            return false;
        }
        // Quartz window bounds are in points. Use the backing scale of the display showing the
        // largest piece of the window, matching ScreenCaptureKit's physical-pixel dimensions.
        CGDirectDisplayID displays[16];
        uint32_t count = 0;
        if (CGGetDisplaysWithRect(bounds, 16, displays, &count) != kCGErrorSuccess || count == 0) {
            return false;
        }
        CGDirectDisplayID best = displays[0];
        double area = 0;
        for (uint32_t i = 0; i < MIN(count, 16); ++i) {
            CGRect hit = CGRectIntersection(bounds, CGDisplayBounds(displays[i]));
            double overlap = CGRectGetWidth(hit) * CGRectGetHeight(hit);
            if (overlap > area) {
                area = overlap;
                best = displays[i];
            }
        }
        CGDisplayModeRef mode = CGDisplayCopyDisplayMode(best);
        double scale = 1;
        if (mode) {
            size_t points = CGDisplayModeGetWidth(mode);
            if (points > 0) {
                scale = (double)CGDisplayModeGetPixelWidth(mode) / points;
            }
            CGDisplayModeRelease(mode);
        }
        *width = (uint32_t)round(bounds.size.width * scale);
        *height = (uint32_t)round(bounds.size.height * scale);
        return *width > 0 && *height > 0;
    }
}

static SCStreamConfiguration *gc_configuration(
    SCContentFilter *filter, uint32_t width, uint32_t height, bool cursor, bool audio
) {
    CGSize size = gc_pixel_size(filter);
    double scale = fmin(1, fmin(width / fmax(size.width, 1), height / fmax(size.height, 1)));
    SCStreamConfiguration *config = [SCStreamConfiguration new];
    config.width = MAX(2, (size_t)round(size.width * scale));
    config.height = MAX(2, (size_t)round(size.height * scale));
    config.pixelFormat = kCVPixelFormatType_32BGRA;
    config.showsCursor = cursor;
    config.scalesToFit = NO;
    config.preservesAspectRatio = YES;
    config.ignoreShadowsSingleWindow = YES;
    config.ignoreGlobalClipSingleWindow = YES;
    config.shouldBeOpaque = YES;
    config.capturesAudio = audio;
    config.excludesCurrentProcessAudio = YES;
    config.sampleRate = 48000;
    config.channelCount = 2;
    return config;
}

bool gc_screen_thumbnail(uint32_t source_id, bool window, uint32_t width, uint32_t height,
                         GCVideoFrame frame, void *context, char *error, size_t error_len) {
    @autoreleasepool {
        SCShareableContent *content = gc_content(error, error_len, NULL);
        if (!content) {
            return false;
        }
        SCContentFilter *filter = gc_filter(content, source_id, window);
        if (!filter) {
            gc_error(error, error_len, @"The selected screen or window is no longer available");
            return false;
        }
        dispatch_semaphore_t done = dispatch_semaphore_create(0);
        __block NSError *failure = nil;
        // The completion block owns any sample even if it runs after the wait has timed out.
        __block id retainedSample = nil;
        [SCScreenshotManager captureSampleBufferWithFilter:filter
                                            configuration:gc_configuration(filter, width, height, false, false)
                                          completionHandler:^(CMSampleBufferRef result, NSError *err) {
            if (result) {
                retainedSample = CFBridgingRelease(CFRetain(result));
            }
            failure = err;
            dispatch_semaphore_signal(done);
        }];
        if (dispatch_semaphore_wait(done, gc_deadline()) != 0) {
            gc_error(error, error_len, @"The source produced no screenshot in time");
            return false;
        }
        if (!retainedSample || !gc_video((__bridge CMSampleBufferRef)retainedSample, frame, context)) {
            gc_error(error, error_len, failure.localizedDescription ?: @"The source produced no screenshot");
            return false;
        }
        return true;
    }
}

@interface GCScreen : NSObject <SCStreamOutput, SCStreamDelegate>
@property(nonatomic, strong) SCStream *stream;
@property(nonatomic, strong) dispatch_queue_t queue;
@property(nonatomic) GCWantFrame wantFrame;
@property(nonatomic) GCVideoFrame frame;
@property(nonatomic) GCAudioFrame audio;
@property(nonatomic) GCScreenConcealed concealed;
@property(nonatomic) GCScreenClosed closed;
@property(nonatomic) void *context;
@end

static void gc_audio(CMSampleBufferRef sample, GCAudioFrame callback, void *context) {
    CMFormatDescriptionRef format = CMSampleBufferGetFormatDescription(sample);
    const AudioStreamBasicDescription *description = format ?
        CMAudioFormatDescriptionGetStreamBasicDescription(format) : NULL;
    CMItemCount frames = CMSampleBufferGetNumSamples(sample);
    if (!description || description->mFormatID != kAudioFormatLinearPCM ||
        (description->mFormatFlags & kAudioFormatFlagIsFloat) == 0 ||
        (description->mFormatFlags & kAudioFormatFlagIsBigEndian) != 0 ||
        description->mBitsPerChannel != 32 || description->mSampleRate != 48000 ||
        description->mChannelsPerFrame != 2 || frames <= 0) {
        return;
    }
    struct {
        UInt32 count;
        AudioBuffer buffers[2];
    } storage = {0};
    AudioBufferList *buffers = (AudioBufferList *)&storage;
    CMBlockBufferRef block = NULL;
    if (CMSampleBufferGetAudioBufferListWithRetainedBlockBuffer(
            sample, NULL, buffers, sizeof(storage), NULL, NULL,
            kCMSampleBufferFlag_AudioBufferList_Assure16ByteAlignment, &block) != noErr) {
        return;
    }
    AudioBuffer first = buffers->mBuffers[0];
    if (first.mData && buffers->mNumberBuffers == 1 && first.mNumberChannels == 2 &&
        first.mDataByteSize >= (size_t)frames * 2 * sizeof(float)) {
        callback(context, first.mData, NULL, frames);
    } else if (first.mData && first.mNumberChannels == 1 && buffers->mNumberBuffers == 2) {
        AudioBuffer second = storage.buffers[1];
        if (second.mData && second.mNumberChannels == 1 &&
            first.mDataByteSize >= (size_t)frames * sizeof(float) &&
            second.mDataByteSize >= (size_t)frames * sizeof(float)) {
            callback(context, first.mData, second.mData, frames);
        }
    }
    if (block) {
        CFRelease(block);
    }
}

@implementation GCScreen
- (void)stream:(SCStream *)stream didOutputSampleBuffer:(CMSampleBufferRef)sample
        ofType:(SCStreamOutputType)type {
    (void)stream;
    if (!CMSampleBufferIsValid(sample)) {
        return;
    }
    if (type == SCStreamOutputTypeAudio && self.audio) {
        gc_audio(sample, self.audio, self.context);
        return;
    }
    if (type != SCStreamOutputTypeScreen || !self.frame) {
        return;
    }
    NSArray *attachments = (__bridge NSArray *)CMSampleBufferGetSampleAttachmentsArray(sample, false);
    NSDictionary *metadata = attachments.firstObject;
    NSNumber *status = metadata[SCStreamFrameInfoStatus];
    if (!status) {
        return;
    }
    switch (status.integerValue) {
        case SCFrameStatusBlank:
        case SCFrameStatusSuspended:
        case SCFrameStatusStopped:
            self.concealed(self.context);
            return;
        case SCFrameStatusComplete:
        case SCFrameStatusStarted:
            break;
        default:
            return;
    }
    if (self.wantFrame(self.context)) {
        gc_video(sample, self.frame, self.context);
    }
}

- (void)stream:(SCStream *)stream didStopWithError:(NSError *)error {
    (void)stream;
    dispatch_async(self.queue, ^{
        if (self.closed) {
            self.concealed(self.context);
            NSString *message = error.localizedDescription ?: @"The shared window or display was closed";
            self.closed(self.context, message.UTF8String);
        }
    });
}
@end

static void gc_disable_callbacks(GCScreen *capture) {
    dispatch_sync(capture.queue, ^{
        capture.frame = NULL;
        capture.audio = NULL;
        capture.concealed = NULL;
        capture.closed = NULL;
        capture.context = NULL;
    });
}

static GCScreen *gc_start_stream(SCContentFilter *filter, SCStreamConfiguration *config,
                                 GCWantFrame want, GCVideoFrame frame, GCAudioFrame audio,
                                 GCScreenConcealed concealed,
                                 void *context, char *error, size_t error_len, bool *permission_denied) {
    GCScreen *capture = [GCScreen new];
    capture.queue = dispatch_queue_create("gravecord.media.screen", DISPATCH_QUEUE_SERIAL);
    capture.wantFrame = want;
    capture.frame = frame;
    capture.audio = audio;
    capture.concealed = concealed;
    capture.context = context;
    capture.stream = [[SCStream alloc] initWithFilter:filter configuration:config delegate:capture];
    NSError *nativeError = nil;
    if (![capture.stream addStreamOutput:capture type:SCStreamOutputTypeScreen
                      sampleHandlerQueue:capture.queue error:&nativeError] ||
        (audio && ![capture.stream addStreamOutput:capture type:SCStreamOutputTypeAudio
                              sampleHandlerQueue:capture.queue error:&nativeError])) {
        gc_disable_callbacks(capture);
        gc_permission_error(permission_denied, nativeError);
        gc_error(error, error_len, nativeError.localizedDescription ?: @"The screen stream could not open");
        capture.stream = nil;
        return nil;
    }
    SCStream *stream = capture.stream;
    dispatch_semaphore_t done = dispatch_semaphore_create(0);
    __block NSError *failure = nil;
    [stream startCaptureWithCompletionHandler:^(NSError *err) {
        failure = err;
        dispatch_semaphore_signal(done);
    }];
    bool timedOut = dispatch_semaphore_wait(done, gc_deadline()) != 0;
    if (timedOut || failure) {
        gc_disable_callbacks(capture);
        if (!timedOut) {
            gc_permission_error(permission_denied, failure);
        }
        gc_error(error, error_len, timedOut ? @"The screen stream did not start in time" : failure.localizedDescription);
        [stream stopCaptureWithCompletionHandler:nil];
        capture.stream = nil;
        return nil;
    }
    return capture;
}

void *gc_screen_start(uint32_t id, bool window, uint32_t width, uint32_t height, uint32_t fps,
                      bool cursor, GCWantFrame want, GCVideoFrame frame, GCAudioFrame audio,
                      GCScreenConcealed concealed, GCScreenClosed closed, void *context, bool *audio_failed,
                      char *error, size_t error_len, bool *permission_denied) {
    @autoreleasepool {
        SCShareableContent *content = gc_content(error, error_len, permission_denied);
        if (!content) {
            return NULL;
        }
        SCContentFilter *filter = gc_filter(content, id, window);
        if (!filter) {
            gc_error(error, error_len, @"The selected screen or window is no longer available");
            return NULL;
        }
        SCStreamConfiguration *config = gc_configuration(filter, width, height, cursor, audio != NULL);
        config.queueDepth = 3;
        config.minimumFrameInterval = CMTimeMake(1, fps);
        // Set the delegate's close callback only after startup succeeds. A failed audio attempt must
        // not mark the Rust worker as closed while its video-only fallback is opening.
        GCScreen *capture = gc_start_stream(filter, config, want, frame, audio, concealed, context,
                                             error, error_len, permission_denied);
        if (!capture && audio) {
            *audio_failed = true;
            *permission_denied = false;
            config.capturesAudio = NO;
            capture = gc_start_stream(filter, config, want, frame, NULL, concealed, context,
                                      error, error_len, permission_denied);
        }
        if (!capture) {
            return NULL;
        }
        dispatch_sync(capture.queue, ^{ capture.closed = closed; });
        return (__bridge_retained void *)capture;
    }
}

void gc_screen_stop(void *handle) {
    @autoreleasepool {
        GCScreen *capture = (__bridge_transfer GCScreen *)handle;
        gc_disable_callbacks(capture);
        SCStream *stream = capture.stream;
        capture.stream = nil;
        [stream removeStreamOutput:capture type:SCStreamOutputTypeScreen error:nil];
        [stream removeStreamOutput:capture type:SCStreamOutputTypeAudio error:nil];
        dispatch_semaphore_t done = dispatch_semaphore_create(0);
        [stream stopCaptureWithCompletionHandler:^(NSError *err) {
            (void)err;
            dispatch_semaphore_signal(done);
        }];
        dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, NSEC_PER_SEC));
    }
}
