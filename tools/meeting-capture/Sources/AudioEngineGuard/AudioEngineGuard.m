#import "AudioEngineGuard.h"

#if !__has_feature(objc_arc)
#error "AudioEngineGuard needs ARC"
#endif

NSErrorDomain const DhruboNoteAudioEngineErrorDomain = @"DhruboNoteAudioEngine";

static BOOL DhruboNoteFail(NSException *exception, NSError **error) {
  if (error) {
    NSString *reason = exception.reason ?: exception.name;
    *error = [NSError errorWithDomain:DhruboNoteAudioEngineErrorDomain
                                 code:1
                             userInfo:@{
                               NSLocalizedDescriptionKey : reason,
                               @"exceptionName" : exception.name,
                             }];
  }
  return NO;
}

@implementation AVAudioEngine (DhruboNoteGuarded)

- (AVAudioInputNode *)dhrn_inputNodeWithError:(NSError **)error {
  @try {
    return self.inputNode;
  } @catch (NSException *exception) {
    DhruboNoteFail(exception, error);
    return nil;
  }
}

- (BOOL)dhrn_attachNode:(AVAudioNode *)node error:(NSError **)error {
  @try {
    [self attachNode:node];
    return YES;
  } @catch (NSException *exception) {
    return DhruboNoteFail(exception, error);
  }
}

- (BOOL)dhrn_detachNode:(AVAudioNode *)node error:(NSError **)error {
  @try {
    [self detachNode:node];
    return YES;
  } @catch (NSException *exception) {
    return DhruboNoteFail(exception, error);
  }
}

- (BOOL)dhrn_connect:(AVAudioNode *)node
                  to:(AVAudioNode *)target
              format:(AVAudioFormat *)format
               error:(NSError **)error {
  @try {
    [self connect:node to:target format:format];
    return YES;
  } @catch (NSException *exception) {
    return DhruboNoteFail(exception, error);
  }
}

- (BOOL)dhrn_startWithError:(NSError **)error {
  @try {
    return [self startAndReturnError:error];
  } @catch (NSException *exception) {
    return DhruboNoteFail(exception, error);
  }
}

- (BOOL)dhrn_stopWithError:(NSError **)error {
  @try {
    [self stop];
    return YES;
  } @catch (NSException *exception) {
    return DhruboNoteFail(exception, error);
  }
}

@end

@implementation AVAudioNode (DhruboNoteGuarded)

- (AVAudioFormat *)dhrn_outputFormatForBus:(AVAudioNodeBus)bus error:(NSError **)error {
  @try {
    return [self outputFormatForBus:bus];
  } @catch (NSException *exception) {
    DhruboNoteFail(exception, error);
    return nil;
  }
}

- (AVAudioFormat *)dhrn_inputFormatForBus:(AVAudioNodeBus)bus error:(NSError **)error {
  @try {
    return [self inputFormatForBus:bus];
  } @catch (NSException *exception) {
    DhruboNoteFail(exception, error);
    return nil;
  }
}

- (BOOL)dhrn_installTapOnBus:(AVAudioNodeBus)bus
                  bufferSize:(AVAudioFrameCount)bufferSize
                      format:(AVAudioFormat *)format
                       block:(AVAudioNodeTapBlock)block
                       error:(NSError **)error {
  @try {
    [self installTapOnBus:bus bufferSize:bufferSize format:format block:block];
    return YES;
  } @catch (NSException *exception) {
    return DhruboNoteFail(exception, error);
  }
}

- (BOOL)dhrn_removeTapOnBus:(AVAudioNodeBus)bus error:(NSError **)error {
  @try {
    [self removeTapOnBus:bus];
    return YES;
  } @catch (NSException *exception) {
    return DhruboNoteFail(exception, error);
  }
}

@end

@implementation AVAudioInputNode (DhruboNoteGuarded)

- (BOOL)dhrn_setVoiceProcessing:(BOOL)enabled
                advancedDucking:(BOOL)advancedDucking
                          error:(NSError **)error {
  @try {
    if (![self setVoiceProcessingEnabled:enabled error:error]) return NO;
    if (enabled) {
      self.voiceProcessingAGCEnabled = NO;
      AVAudioVoiceProcessingOtherAudioDuckingConfiguration ducking = {
          .enableAdvancedDucking = advancedDucking,
          .duckingLevel = AVAudioVoiceProcessingOtherAudioDuckingLevelMin,
      };
      self.voiceProcessingOtherAudioDuckingConfiguration = ducking;
    }
    return YES;
  } @catch (NSException *exception) {
    return DhruboNoteFail(exception, error);
  }
}

- (BOOL)dhrn_readVoiceProcessingDucking:
            (AVAudioVoiceProcessingOtherAudioDuckingConfiguration *)ducking
                                    agc:(BOOL *)agc
                                  error:(NSError **)error {
  @try {
    *ducking = self.voiceProcessingOtherAudioDuckingConfiguration;
    *agc = self.voiceProcessingAGCEnabled;
    return YES;
  } @catch (NSException *exception) {
    return DhruboNoteFail(exception, error);
  }
}

@end
