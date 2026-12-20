# Записи 560001–561000

[По модулям](README.md) · [Предыдущий том](symbols-0560.md) · [Следующий том](symbols-0562.md)

<a id="sym-560001"></a>

## FVoiceEngineImpl::VoiceCaptureUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 219 · function

```
void FVoiceEngineImpl::VoiceCaptureUpdate() const
```

AST · строки 219–245

```
221 Если (bPendingFinalCapture && VoiceCapture.IsValid())
223   Объявляет — uint32 CompressedSize;
224   Объявляет — const EVoiceCaptureState::Type RecordingState = VoiceCapture->GetCaptureState(CompressedSize);
227   Если (RecordingState == EVoiceCaptureState::NotCapturing)
229     Вызывает UE_LOG_ONLINE_VOICEENGINE(Log, TEXT("Internal voice capture complete."))
231     Записывает в bPendingFinalCapture значение false
234     Если (bIsCapturing)
236       Вызывает StartRecording()
238     Иначе
241       Вызывает StoppedRecording()
```

<a id="sym-560002"></a>

## FVoiceEngineImpl::StartRecording

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 247 · function

```
void FVoiceEngineImpl::StartRecording() const
```

AST · строки 247–257

```
249 Вызывает UE_LOG_ONLINE_VOICEENGINE(VeryVerbose, TEXT("VOIP StartRecording"))
250 Если (VoiceCapture.IsValid())
252   Если (!VoiceCapture->Start())
254     Вызывает UE_LOG_ONLINE_VOICEENGINE(Warning, TEXT("Failed to start voice recording"))
```

<a id="sym-560003"></a>

## FVoiceEngineImpl::StopRecording

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 259 · function

```
void FVoiceEngineImpl::StopRecording() const
```

AST · строки 259–266

```
261 Вызывает UE_LOG_ONLINE_VOICEENGINE(VeryVerbose, TEXT("VOIP StopRecording"))
262 Если (VoiceCapture.IsValid())
264   Вызывает VoiceCapture->Stop()
```

<a id="sym-560004"></a>

## FVoiceEngineImpl::StoppedRecording

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 268 · function

```
void FVoiceEngineImpl::StoppedRecording() const
```

AST · строки 268–271

```
270 Вызывает UE_LOG_ONLINE_VOICEENGINE(VeryVerbose, TEXT("VOIP StoppedRecording"))
```

<a id="sym-560005"></a>

## FVoiceEngineImpl::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 273 · function

```
bool FVoiceEngineImpl::Init(int32 MaxLocalTalkers,int32 MaxRemoteTalkers)
```

AST · строки 273–310

```
275 Объявляет — bool bSuccess = false;
277 Объявляет — IOnlineSubsystem* OnlineSub = GetOnlineSubSystem();
279 Если (OnlineSub && !OnlineSub->IsDedicated())
281   Объявляет — FVoiceModule& VoiceModule = FVoiceModule::Get();
282   Если (VoiceModule.IsVoiceEnabled())
284     Записывает в VoiceEncoder значение VoiceModule.CreateVoiceEncoder()
286     Записывает в bSuccess значение VoiceEncoder.IsValid()
287     Если (bSuccess)
289       Вызывает CompressedVoiceBuffer.Empty(UVOIPStatics::GetMaxCompressedVoiceDataSize())
290       Вызывает DecompressedVoiceBuffer.Empty(UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel())
292       Цикл — for (int32 TalkerIdx = 0; TalkerIdx < MaxLocalTalkers; TalkerIdx++)
294         Записывает в PlayerVoiceData[TalkerIdx].VoiceRemainderSize значение 0
295         Вызывает PlayerVoiceData[TalkerIdx].VoiceRemainder.Empty(MAX_VOICE_REMAINDER_SIZE)
298     Иначе
300       Вызывает UE_LOGF(LogVoice, Warning, "Voice capture initialization failed!")
303   Иначе
305     Вызывает UE_LOGF(LogVoice, Log, "Voice module disabled by config [Voice].bEnabled")
309 Возвращает bSuccess
```

<a id="sym-560006"></a>

## FVoiceEngineImpl::StartLocalVoiceProcessing

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 312 · function

```
uint32 FVoiceEngineImpl::StartLocalVoiceProcessing(uint32 LocalUserNum)
```

AST · строки 312–334

```
314 Объявляет — uint32 Return = ONLINE_FAIL;
315 Если (IsOwningUser(LocalUserNum))
317   Если (!bIsCapturing)
320     Вызывает VoiceCaptureUpdate()
322     Если (!IsRecording())
324       Вызывает StartRecording()
327     Записывает в bIsCapturing значение true
330   Записывает в Return значение ONLINE_SUCCESS
333 Возвращает Return
```

<a id="sym-560007"></a>

## FVoiceEngineImpl::StopLocalVoiceProcessing

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 336 · function

```
uint32 FVoiceEngineImpl::StopLocalVoiceProcessing(uint32 LocalUserNum)
```

AST · строки 336–357

```
338 Объявляет — uint32 Return = ONLINE_FAIL;
339 Если (IsOwningUser(LocalUserNum))
341   Если (bIsCapturing)
343     Записывает в bIsCapturing значение false
344     Записывает в bPendingFinalCapture значение true
347     Вызывает StopRecording()
350     Вызывает VoiceCaptureUpdate()
353   Записывает в Return значение ONLINE_SUCCESS
356 Возвращает Return
```

<a id="sym-560008"></a>

## FVoiceEngineImpl::RegisterLocalTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 359 · function

```
uint32 FVoiceEngineImpl::RegisterLocalTalker(uint32 LocalUserNum)
```

AST · строки 359–379

```
361 Если (!VoiceCapture.IsValid())
363   Записывает в VoiceCapture значение FVoiceModule::Get().CreateVoiceCapture("")
365   Если (!VoiceCapture.IsValid())
367     Вызывает UE_LOG_ONLINE_VOICEENGINE(Error, TEXT("RegisterLocalTalker: Failed to create a Voice Capture Device"))
368     Возвращает ONLINE_FAIL
372 Если (OwningUserIndex == INVALID_INDEX)
374   Записывает в OwningUserIndex значение LocalUserNum
375   Возвращает ONLINE_SUCCESS
378 Возвращает ONLINE_FAIL
```

<a id="sym-560009"></a>

## FVoiceEngineImpl::UnregisterLocalTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 381 · function

```
uint32 FVoiceEngineImpl::UnregisterLocalTalker(uint32 LocalUserNum)
```

AST · строки 381–390

```
383 Если (IsOwningUser(LocalUserNum))
385   Записывает в OwningUserIndex значение INVALID_INDEX
386   Возвращает ONLINE_SUCCESS
389 Возвращает ONLINE_FAIL
```

<a id="sym-560010"></a>

## FVoiceEngineImpl::UnregisterRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 392 · function

```
uint32 FVoiceEngineImpl::UnregisterRemoteTalker(const FUniqueNetId & UniqueId)
```

AST · строки 392–404

```
394 Объявляет — FRemoteTalkerDataImpl* RemoteData = RemoteTalkerBuffers.Find(FUniqueNetIdWrapper(UniqueId.AsShared()));
395 Если (RemoteData != nullptr)
398   Вызывает RemoteData->Cleanup()
399   Вызывает RemoteTalkerBuffers.Remove(FUniqueNetIdWrapper(UniqueId.AsShared()))
400   Вызывает VoiceAmplitudes.Remove(FUniqueNetIdWrapper(UniqueId.AsShared()))
403 Возвращает ONLINE_SUCCESS
```

<a id="sym-560011"></a>

## FVoiceEngineImpl::GetVoiceDataReadyFlags

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 406 · function

```
uint32 FVoiceEngineImpl::GetVoiceDataReadyFlags() const
```

AST · строки 406–420

```
409 Вызывает VoiceCaptureUpdate()
410 Если (OwningUserIndex != INVALID_INDEX && IsRecording())
413   Если (AvailableVoiceResult == EVoiceCaptureState::Ok && UncompressedBytesAvailable > 0)
415     Возвращает 1 << OwningUserIndex
419 Возвращает 0
```

<a id="sym-560012"></a>

## FVoiceEngineImpl::ReadLocalVoiceData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 422 · function

```
uint32 FVoiceEngineImpl::ReadLocalVoiceData(uint32 LocalUserNum,uint8 * Data,uint32 * Size,uint64 * OutSampleCount)
```

AST с фрагментами · строки 422–536

```
424 Вызывает check(*Size > 0)
427 Вызывает VoiceCaptureUpdate()
430 Если (IsOwningUser(LocalUserNum) && IsRecording())
432   Вызывает DecompressedVoiceBuffer.Empty(UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel())
433   Вызывает CompressedVoiceBuffer.Empty(UVOIPStatics::GetMaxCompressedVoiceDataSize())
435   Объявляет — uint32 NewVoiceDataBytes = 0;
436   Объявляет — EVoiceCaptureState::Type VoiceResult = VoiceCapture->GetCaptureState(NewVoiceDataBytes);
437   Если (VoiceResult != EVoiceCaptureState::Ok && VoiceResult != EVoiceCaptureState::NoData)
439     Вызывает UE_LOG_ONLINE_VOICEENGINE(Warning, TEXT("ReadLocalVoiceData: GetAvailableVoice failure: VoiceResult: %s"), EVoiceCaptureState::ToString(VoiceResult))
440     Возвращает ONLINE_FAIL
443   Если (NewVoiceDataBytes == 0)
445     Вызывает UE_LOG_ONLINE_VOICEENGINE(VeryVerbose, TEXT("ReadLocalVoiceData: No Data: VoiceResult: %s"), EVoiceCaptureState::ToString(VoiceResult))
446     Записывает в *Size значение 0
447     Возвращает ONLINE_SUCCESS
454   Объявляет — uint32 TotalVoiceBytes = NewVoiceDataBytes + PlayerVoiceData[LocalUserNum].VoiceRemainderSize;
457   Если (TotalVoiceBytes > UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel())
459     Вызывает UE_LOG_ONLINE_VOICEENGINE(Warning, TEXT("Exceeded uncompressed voice buffer size, clamping"))
460     Записывает в TotalVoiceBytes значение UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel()
463   Вызывает DecompressedVoiceBuffer.AddUninitialized(TotalVoiceBytes)
466   Если (PlayerVoiceData[LocalUserNum].VoiceRemainderSize > 0)
468     Вызывает FMemory::Memcpy(DecompressedVoiceBuffer.GetData(), PlayerVoiceData[LocalUserNum].VoiceRemainder.GetData(), PlayerVoiceData[LocalUserNum].VoiceRemainderSize)
472   Объявляет — uint8* const RemainingDecompressedBufferPtr = DecompressedVoiceBuffer.GetData() + PlayerVoiceData[LocalUserNum].VoiceRemainderSize;
473   Объявляет — const uint32 RemainingDecompressedBufferSize = DecompressedVoiceBuffer.Num() - PlayerVoiceData[LocalUserNum].VoiceRemainderSize;
474   Объявляет — uint32 ByteWritten = 0;
475   Объявляет — uint64 NewSampleCount = 0;
476   Записывает в VoiceResult значение VoiceCapture->GetVoiceData(RemainingDecompressedBufferPtr, RemainingDecompressedBufferSize, ByteWritten, NewSampleCount)
478   Записывает в TotalVoiceBytes значение ByteWritten + PlayerVoiceData[LocalUserNum].VoiceRemainderSize
480   Если ((VoiceResult == EVoiceCaptureState::Ok || VoiceResult == EVoiceCaptureState::NoData) && TotalVoiceBytes > 0)
482     Если (OutSampleCount != nullptr)
484       Записывает в *OutSampleCount значение NewSampleCount
488     Записывает в CompressedBytesAvailable значение UVOIPStatics::GetMaxCompressedVoiceDataSize()
489     Вызывает CompressedVoiceBuffer.AddUninitialized(UVOIPStatics::GetMaxCompressedVoiceDataSize())
491     Вызывает check(((uint32) CompressedVoiceBuffer.Num()) <= UVOIPStatics::GetMaxCompressedVoiceDataSize())
494     Записывает в PlayerVoiceData[LocalUserNum].VoiceRemainderSize значение VoiceEncoder->Encode(DecompressedVoiceBuffer.GetData(), TotalVoiceBytes, CompressedVoiceBuffer.GetData(), CompressedBytesAvailable)
498     Если (PlayerVoiceData[LocalUserNum].VoiceRemainderSize > 0)
500       Если (PlayerVoiceData[LocalUserNum].VoiceRemainderSize > MAX_VOICE_REMAINDER_SIZE)
502         Вызывает UE_LOG_ONLINE_VOICEENGINE(Warning, TEXT("Exceeded voice remainder buffer size, clamping"))
503         Записывает в PlayerVoiceData[LocalUserNum].VoiceRemainderSize значение MAX_VOICE_REMAINDER_SIZE
506       Вызывает PlayerVoiceData[LocalUserNum].VoiceRemainder.AddUninitialized(MAX_VOICE_REMAINDER_SIZE)
507       Вызывает FMemory::Memcpy(PlayerVoiceData[LocalUserNum].VoiceRemainder.GetData(), DecompressedVoiceBuffer.GetData() + (TotalVoiceBytes - PlayerVoiceData[LocalUserNum].VoiceRemainderSize), PlayerVoiceData[LocalUserNum].VoiceRemainderSize)
510     Объявляет — static double LastGetVoiceCallTime = 0.0;
511     Объявляет — double CurTime = FPlatformTime::Seconds();
512     Объявляет — double TimeSinceLastCall = (LastGetVoiceCallTime > 0) ? (CurTime - LastGetVoiceCallTime) : 0.0;
513     Записывает в LastGetVoiceCallTime значение CurTime
515     Вызывает UE_LOG_ONLINE_VOICEENGINE(Log, TEXT("ReadLocalVoiceData: GetVoice: Result: %s, Available: %i, LastCall: %0.3f ms"), EVoiceCaptureState::ToString(VoiceResult), CompressedBytesAvailable, TimeSinceLastCall * 1000.0)
516     Если (CompressedBytesAvailable > 0)
518       Записывает в *Size значение FMath::Min<int32>(*Size, CompressedBytesAvailable)
519       Вызывает FMemory::Memcpy(Data, CompressedVoiceBuffer.GetData(), *Size)
521       Вызывает UE_LOG_ONLINE_VOICEENGINE(VeryVerbose, TEXT("ReadLocalVoiceData: Size: %d"), *Size)
522       Возвращает ONLINE_SUCCESS
524     Иначе
526       Записывает в *Size значение 0
527       Вызывает CompressedVoiceBuffer.Empty(UVOIPStatics::GetMaxCompressedVoiceDataSize())
529       Вызывает UE_LOG_ONLINE_VOICEENGINE(Warning, TEXT("ReadLocalVoiceData: GetVoice failure: VoiceResult: %s"), EVoiceCaptureState::ToString(VoiceResult))
530       Возвращает ONLINE_FAIL
535 Возвращает ONLINE_FAIL
```

<a id="sym-560013"></a>

## FVoiceEngineImpl::SubmitRemoteVoiceData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 538 · function

```
uint32 FVoiceEngineImpl::SubmitRemoteVoiceData(const FUniqueNetIdWrapper & RemoteTalkerId,uint8 * Data,uint32 * Size,uint64 & InSampleCount)
```

AST · строки 538–630

```
540 Вызывает UE_LOG_ONLINE_VOICEENGINE(VeryVerbose, TEXT("SubmitRemoteVoiceData(%s) Size: %d received!"), *RemoteTalkerId.ToDebugString(), *Size)
542 Объявляет — FRemoteTalkerDataImpl& QueuedData = RemoteTalkerBuffers.FindOrAdd(RemoteTalkerId);
545 Записывает в QueuedData.LastSeen значение FPlatformTime::Seconds()
547 Объявляет — uint32 BytesWritten = UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel();
549 Вызывает DecompressedVoiceBuffer.Empty(UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel())
550 Вызывает DecompressedVoiceBuffer.AddUninitialized(UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel())
551 Вызывает QueuedData.VoiceDecoder->Decode(Data, *Size, DecompressedVoiceBuffer.GetData(), BytesWritten)
554 Если (BytesWritten <= 0)
556   Записывает в *Size значение 0
557   Возвращает ONLINE_SUCCESS
560 Объявляет — bool bAudioComponentCreated = false;
562 Если (!QueuedData.VoipSynthComponent.IsValid())
564   Вызывает CreateSerializeHelper()
566   Если (QueuedData.VoipSynthComponent.IsValid())
568     Вызывает QueuedData.VoipSynthComponent->Stop()
569     Вызывает QueuedData.VoipSynthComponent->ClosePacketStream()
572   Если (GetOnlineSubSystem())
574     Если (UWorld* World = GetWorldForOnline(GetOnlineSubSystem()->GetInstanceName()))
576       Записывает в QueuedData.VoipSynthComponent значение CreateVoiceSynthComponent(World, UVOIPStatics::GetVoiceSampleRate())
580   Если (QueuedData.VoipSynthComponent.IsValid())
583     Записывает в QueuedData.bIsActive значение false
584     Вызывает QueuedData.VoipSynthComponent->OpenPacketStream(InSampleCount, UVOIPStatics::GetNumBufferedPackets(), UVOIPStatics::GetBufferingDelay())
585     Записывает в QueuedData.bIsEnvelopeBound значение false
586     Вызывает QueuedData.VoipSynthComponent->ConnectToSplitter(AllRemoteTalkerAudio)
590 Если (QueuedData.VoipSynthComponent.IsValid())
592   Если (!QueuedData.bIsActive)
594     Записывает в QueuedData.bIsActive значение true
595     Объявляет — FVoiceSettings InSettings;
596     Объявляет — UVOIPTalker* OwningTalker = nullptr;
598     Записывает в OwningTalker значение UVOIPStatics::GetVOIPTalkerForPlayer(RemoteTalkerId, InSettings)
600     Вызывает GetVoiceSettingsOverride(RemoteTalkerId, InSettings)
602     Вызывает ApplyVoiceSettings(QueuedData.VoipSynthComponent.Get(), InSettings)
604     Вызывает QueuedData.VoipSynthComponent->ResetBuffer(int32(InSampleCount), UVOIPStatics::GetBufferingDelay())
605     Вызывает QueuedData.VoipSynthComponent->Start()
606     Записывает в QueuedData.CachedTalkerPtr значение OwningTalker
608     Если (OwningTalker)
610       Если (!QueuedData.bIsEnvelopeBound)
612         Вызывает QueuedData.VoipSynthComponent->OnAudioEnvelopeValueNative.AddUObject(OwningTalker, &UVOIPTalker::OnAudioComponentEnvelopeValue)
613         Записывает в QueuedData.bIsEnvelopeBound значение true
616       Вызывает OwningTalker->OnTalkingBegin(QueuedData.VoipSynthComponent->GetAudioComponent())
620   Вызывает QueuedData.VoipSynthComponent->SubmitPacket((float*)DecompressedVoiceBuffer.GetData(), BytesWritten, InSampleCount, EVoipStreamDataFormat::Int16)
623   Если (!QueuedData.VoipSynthComponent->IsPlaying())
625     Вызывает QueuedData.VoipSynthComponent->Start()
629 Возвращает ONLINE_SUCCESS
```

<a id="sym-560014"></a>

## FVoiceEngineImpl::TickTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 632 · function

```
void FVoiceEngineImpl::TickTalkers(float DeltaTime)
```

AST · строки 632–651

```
635 Объявляет — const double CurTime = FPlatformTime::Seconds();
636 Цикл — for (FRemoteTalkerData::TIterator It(RemoteTalkerBuffers); It; ++It)
638   Объявляет — FRemoteTalkerDataImpl& RemoteData = It.Value();
639   Объявляет — double TimeSince = CurTime - RemoteData.LastSeen;
641   Если (RemoteData.VoipSynthComponent.IsValid() && RemoteData.VoipSynthComponent->IsIdling() && RemoteData.bIsActive)
643     Вызывает RemoteData.Reset()
645   Иначе
645     Если (TimeSince >= UVOIPStatics::GetRemoteTalkerTimeoutDuration())
648       Вызывает RemoteData.Reset()
```

<a id="sym-560015"></a>

## FVoiceEngineImpl::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 653 · function

```
void FVoiceEngineImpl::Tick(float DeltaTime)
```

AST · строки 653–665

```
656 Если (VoiceCapture.IsValid())
658   Записывает в AvailableVoiceResult значение VoiceCapture->GetCaptureState(UncompressedBytesAvailable)
661 Вызывает TickTalkers(DeltaTime)
664 Вызывает AllRemoteTalkerAudio.ProcessAudio()
```

<a id="sym-560016"></a>

## FVoiceEngineImpl::GenerateVoiceData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 667 · function

```
void FVoiceEngineImpl::GenerateVoiceData(USoundWaveProcedural * InProceduralWave,int32 SamplesRequired,const FUniqueNetId & TalkerId)
```

AST · строки 667–692

```
669 Объявляет — FRemoteTalkerDataImpl* QueuedData = RemoteTalkerBuffers.Find(FUniqueNetIdWrapper(TalkerId.AsShared()));
670 Если (QueuedData)
672   Объявляет — const int32 SampleSize = sizeof(uint16) * UVOIPStatics::GetVoiceNumChannels();
675   Объявляет — FScopeLock ScopeLock(&QueuedData->QueueLock);
676   Записывает в QueuedData->CurrentUncompressedDataQueueSize значение QueuedData->UncompressedDataQueue.Num()
677   Объявляет — const int32 AvailableSamples = QueuedData->CurrentUncompressedDataQueueSize / SampleSize;
678   Если (AvailableSamples >= SamplesRequired)
680     Вызывает UE_LOG_ONLINE_VOICEENGINE(Verbose, TEXT("GenerateVoiceData %d / %d"), AvailableSamples, SamplesRequired)
681     Объявляет — const int32 SamplesBytesTaken = AvailableSamples * SampleSize;
682     Вызывает InProceduralWave->QueueAudio(QueuedData->UncompressedDataQueue.GetData(), SamplesBytesTaken)
683     Вызывает QueuedData->UncompressedDataQueue.RemoveAt(0, SamplesBytesTaken, EAllowShrinking::No)
684     Обновляет QueuedData->CurrentUncompressedDataQueueSize операцией -= с (SamplesBytesTaken)
686   Иначе
688     Вызывает UE_LOG_ONLINE_VOICEENGINE(Verbose, TEXT("Voice underflow"))
```

<a id="sym-560017"></a>

## FVoiceEngineImpl::OnAudioFinished

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 694 · function

```
void FVoiceEngineImpl::OnAudioFinished()
```

AST · строки 694–708

```
696 Цикл — for (FRemoteTalkerData::TIterator It(RemoteTalkerBuffers); It; ++It)
698   Объявляет — FRemoteTalkerDataImpl& RemoteData = It.Value();
699   Если (RemoteData.VoipSynthComponent.IsValid() && RemoteData.VoipSynthComponent->IsIdling())
701     Вызывает UE_LOG_ONLINE_VOICEENGINE(Log, TEXT("Removing VOIP AudioComponent for Id: %s"), *It.Key().ToDebugString())
702     Вызывает RemoteData.VoipSynthComponent->Stop()
703     Записывает в RemoteData.bIsActive значение false
704     Выходит из ближайшего цикла или switch — break;
707 Вызывает UE_LOG_ONLINE_VOICEENGINE(Verbose, TEXT("Audio Finished"))
```

<a id="sym-560018"></a>

## FVoiceEngineImpl::OnPostLoadMap

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 710 · function

```
void FVoiceEngineImpl::OnPostLoadMap(UWorld *)
```

AST · строки 710–717

```
712 Цикл — for (FRemoteTalkerData::TIterator It(RemoteTalkerBuffers); It; ++It)
714   Объявляет — FRemoteTalkerDataImpl& RemoteData = It.Value();
715   Вызывает RemoteData.Reset()
```

<a id="sym-560019"></a>

## FVoiceEngineImpl::GetVoiceDebugState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 719 · function

```
FString FVoiceEngineImpl::GetVoiceDebugState() const
```

AST · строки 719–737

```
721 Объявляет — FString Output;
722 Записывает в Output значение FString::Printf(TEXT("IsRecording: %d\n DataReady: 0x%08x State:%s\n UncompressedBytes: %d\n CompressedBytes: %d\n"), IsRecording(), GetVoiceDataReadyFlags(), EVoiceCaptureState::ToString(AvailableVoiceResult), UncompressedBytesAvailable, CompressedBytesAvailable )
731 Цикл — for (int32 Idx=0; Idx < MAX_SPLITSCREEN_TALKERS; Idx++)
733   Обновляет Output операцией += с FString::Printf(TEXT("Remainder[%d] %d\n"), Idx, PlayerVoiceData[Idx].VoiceRemainderSize)
736 Возвращает Output
```

<a id="sym-560020"></a>

## FVoiceEngineImpl::Exec_Runtime

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 739 · function

```
bool FVoiceEngineImpl::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 739–814

```
741 Объявляет — bool bWasHandled = false;
743 Если (FParse::Command(&Cmd, TEXT("vcvbr")))
746   Объявляет — FString VBRStr = FParse::Token(Cmd, false);
747   Объявляет — int32 ShouldVBR = FPlatformString::Atoi(*VBRStr);
748   Объявляет — bool bVBR = ShouldVBR != 0;
749   Если (VoiceEncoder.IsValid())
751     Если (!VoiceEncoder->SetVBR(bVBR))
753       Вызывает UE_LOGF(LogVoice, Warning, "Failed to set VBR %d", bVBR)
757   Записывает в bWasHandled значение true
759 Иначе
759   Если (FParse::Command(&Cmd, TEXT("vcbitrate")))
762     Объявляет — FString BitrateStr = FParse::Token(Cmd, false);
763     Объявляет — int32 NewBitrate = !BitrateStr.IsEmpty() ? FPlatformString::Atoi(*BitrateStr) : 0;
764     Если (VoiceEncoder.IsValid() && NewBitrate > 0)
766       Если (!VoiceEncoder->SetBitrate(NewBitrate))
768         Вызывает UE_LOGF(LogVoice, Warning, "Failed to set bitrate %d", NewBitrate)
772     Записывает в bWasHandled значение true
774   Иначе
774     Если (FParse::Command(&Cmd, TEXT("vccomplexity")))
777       Объявляет — FString ComplexityStr = FParse::Token(Cmd, false);
778       Объявляет — int32 NewComplexity = !ComplexityStr.IsEmpty() ? FPlatformString::Atoi(*ComplexityStr) : -1;
779       Если (VoiceEncoder.IsValid() && NewComplexity >= 0)
781         Если (!VoiceEncoder->SetComplexity(NewComplexity))
783           Вызывает UE_LOGF(LogVoice, Warning, "Failed to set complexity %d", NewComplexity)
787       Записывает в bWasHandled значение true
789     Иначе
789       Если (FParse::Command(&Cmd, TEXT("vcdump")))
791         Если (VoiceCapture.IsValid())
793           Вызывает VoiceCapture->DumpState()
796         Если (VoiceEncoder.IsValid())
798           Вызывает VoiceEncoder->DumpState()
801         Цикл — for (FRemoteTalkerData::TIterator It(RemoteTalkerBuffers); It; ++It)
803           Объявляет — FRemoteTalkerDataImpl& RemoteData = It.Value();
804           Если (RemoteData.VoiceDecoder.IsValid())
806             Вызывает RemoteData.VoiceDecoder->DumpState()
810         Записывает в bWasHandled значение true
813 Возвращает bWasHandled
```

<a id="sym-560021"></a>

## FVoiceEngineImpl::GetMicrophoneOutput

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 816 · function

```
Audio::FPatchOutputStrongPtr FVoiceEngineImpl::GetMicrophoneOutput()
```

AST · строки 816–827

```
819 Если (VoiceCapture.IsValid())
821   Возвращает VoiceCapture->GetMicrophoneAudio(4096 * 2, 1.0f)
823 Иначе
825   Возвращает nullptr
```

<a id="sym-560022"></a>

## FVoiceEngineImpl::GetRemoteTalkerOutput

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 829 · function

```
Audio::FPatchOutputStrongPtr FVoiceEngineImpl::GetRemoteTalkerOutput()
```

Возвращает результат AllRemoteTalkerAudio.AddNewOutput с аргументами 4096 * 2, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 829–832

```
831 Возвращает AllRemoteTalkerAudio.AddNewOutput(4096 * 2, 1.0f)
```

<a id="sym-560023"></a>

## FVoiceEngineImpl::GetMicrophoneAmplitude

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 834 · function

```
float FVoiceEngineImpl::GetMicrophoneAmplitude(int32 LocalUserNum)
```

AST · строки 834–844

```
836 Если (VoiceCapture.IsValid())
838   Возвращает VoiceCapture->GetCurrentAmplitude()
840 Иначе
842   Возвращает 0.0f
```

<a id="sym-560024"></a>

## FVoiceEngineImpl::GetIncomingAudioAmplitude

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 846 · function

```
float FVoiceEngineImpl::GetIncomingAudioAmplitude(const FUniqueNetIdWrapper & RemoteUserId)
```

AST · строки 846–865

```
848 Объявляет — FVoiceAmplitudeData* VoiceAmplitude = VoiceAmplitudes.Find(RemoteUserId);
850 Если (VoiceAmplitude != nullptr)
853   Объявляет — double CurrentTime = FPlatformTime::Seconds();
854   Если (CurrentTime - VoiceAmplitude->LastSeen > UVOIPStatics::GetRemoteTalkerTimeoutDuration())
856     Возвращает 0.0f
859   Возвращает VoiceAmplitude->Amplitude
861 Иначе
863   Возвращает -1.0f
```

<a id="sym-560025"></a>

## FVoiceEngineImpl::SetRemoteVoiceAmplitude

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 867 · function

```
uint32 FVoiceEngineImpl::SetRemoteVoiceAmplitude(const FUniqueNetIdWrapper & RemoteTalkerId,float InAmplitude)
```

AST · строки 867–875

```
869 Объявляет — FVoiceAmplitudeData& VoiceAmplitude = VoiceAmplitudes.FindOrAdd(RemoteTalkerId);
871 Записывает в VoiceAmplitude.Amplitude значение InAmplitude
872 Записывает в VoiceAmplitude.LastSeen значение FPlatformTime::Seconds()
874 Возвращает 0
```

<a id="sym-560026"></a>

## FVoiceEngineImpl::PatchRemoteTalkerOutputToEndpoint

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 877 · function

```
bool FVoiceEngineImpl::PatchRemoteTalkerOutputToEndpoint(const FString & InDeviceName,bool bMuteInGameOutput)
```

AST · строки 877–890

```
879 Если (bMuteInGameOutput)
881   Объявляет — static IConsoleVariable* MuteAudioEngineOutputCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("voice.MuteAudioEngineOutput"));
882   Вызывает check(MuteAudioEngineOutputCVar)
883   Вызывает MuteAudioEngineOutputCVar->Set(1, ECVF_SetByGameSetting)
886 Объявляет — TUniquePtr<FVoiceEndpoint>& Endpoint = ExternalEndpoints.Emplace_GetRef(new FVoiceEndpoint(InDeviceName, float(UVOIPStatics::GetVoiceSampleRate()), UVOIPStatics::GetVoiceNumChannels()));
887 Объявляет — Audio::FPatchOutputStrongPtr OutputPatch = AllRemoteTalkerAudio.AddNewOutput(4096 * 2, 1.0f);
888 Вызывает Endpoint->PatchInOutput(OutputPatch)
889 Возвращает true
```

<a id="sym-560027"></a>

## FVoiceEngineImpl::PatchLocalTalkerOutputToEndpoint

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 892 · function

```
bool FVoiceEngineImpl::PatchLocalTalkerOutputToEndpoint(const FString & InDeviceName)
```

AST · строки 892–899

```
895 Объявляет — TUniquePtr<FVoiceEndpoint>& Endpoint = ExternalEndpoints.Emplace_GetRef(new FVoiceEndpoint(InDeviceName, float(UVOIPStatics::GetVoiceSampleRate()), 1));
896 Объявляет — Audio::FPatchOutputStrongPtr OutputPatch = VoiceCapture->GetMicrophoneAudio(4096 * 2, 1.0f);
897 Вызывает Endpoint->PatchInOutput(OutputPatch)
898 Возвращает true
```

<a id="sym-560028"></a>

## FVoiceEngineImpl::DisconnectAllEndpoints

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 901 · function

```
void FVoiceEngineImpl::DisconnectAllEndpoints()
```

AST · строки 901–908

```
903 Объявляет — static IConsoleVariable* MuteAudioEngineOutputCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("voice.MuteAudioEngineOutput"));
904 Вызывает check(MuteAudioEngineOutputCVar)
905 Вызывает MuteAudioEngineOutputCVar->Set(0, ECVF_SetByGameSetting)
907 Вызывает ExternalEndpoints.Reset()
```

<a id="sym-560029"></a>

## FVoiceEngineImpl::GetMaxVoiceRemainderSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 910 · function

```
int32 FVoiceEngineImpl::GetMaxVoiceRemainderSize()
```

AST · строки 910–913

```
912 Возвращает MAX_VOICE_REMAINDER_SIZE
```

<a id="sym-560030"></a>

## FVoiceEngineImpl::CreateSerializeHelper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 915 · function

```
void FVoiceEngineImpl::CreateSerializeHelper()
```

AST · строки 915–921

```
917 Если (SerializeHelper == nullptr)
919   Записывает в SerializeHelper значение new FVoiceSerializeHelper(this)
```

<a id="sym-560031"></a>

## FVoiceEngineImpl::GetOnlineSubSystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 923 · function

```
IOnlineSubsystem * FVoiceEngineImpl::GetOnlineSubSystem()
```

AST · строки 923–931

```
925 Если (UWorld* World = GetWorldForOnline(OnlineInstanceName))
927   Возвращает Online::GetSubsystem(World)
930 Возвращает nullptr
```

<a id="sym-560032"></a>

## FVoiceEndpoint::FVoiceEndpoint

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 933 · function

```
FVoiceEndpoint::FVoiceEndpoint(const FString & InEndpointName,float InSampleRate,int32 InNumChannels)
```

AST · строки 933–977

```
934 Инициализирует — : NumChannelsComingIn(InNumChannels)
936 Вызывает check(GEngine && GEngine->GetAudioDeviceManager())
938 Объявляет — IAudioDeviceModule* AudioModule = GEngine->GetAudioDeviceManager()->GetAudioDeviceModule();
939 Вызывает check(AudioModule)
941 Вызывает PlatformEndpoint.Reset(AudioModule->CreateAudioMixerPlatformInterface())
943 Если (PlatformEndpoint.IsValid())
945   Объявляет — bool Result = PlatformEndpoint->InitializeHardware();
947   Вызывает check(Result)
949   Объявляет — int32 DeviceIndex = PlatformEndpoint->GetIndexForDevice(InEndpointName);
951   Если (DeviceIndex == INDEX_NONE)
953     Вызывает UE_LOGF(LogVoice, Warning, "Failed to find device %ls, using default output device.", *InEndpointName)
954     Записывает в DeviceIndex значение AUDIO_MIXER_DEFAULT_DEVICE_INDEX
957   Объявляет — int32 NumFrames = PlatformEndpoint->GetNumFrames(1024);
959   Записывает в OpenParams.NumBuffers значение 3
960   Записывает в OpenParams.NumFrames значение NumFrames
961   Записывает в OpenParams.OutputDeviceIndex значение DeviceIndex
962   Записывает в OpenParams.SampleRate значение uint32(InSampleRate)
963   Записывает в OpenParams.AudioMixer значение this
964   Записывает в OpenParams.MaxSources значение 0
966   Записывает в Result значение PlatformEndpoint->OpenAudioStream(OpenParams)
968   Вызывает check(Result)
970   Вызывает PlatformEndpoint->PostInitializeHardware()
972   Записывает в PlatformDeviceInfo значение PlatformEndpoint->GetPlatformDeviceInfo()
974   Вызывает PlatformEndpoint->StartAudioStream()
975   Вызывает PlatformEndpoint->FadeIn()
```

<a id="sym-560033"></a>

## FVoiceEndpoint::~FVoiceEndpoint

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 979 · function

```
FVoiceEndpoint::~FVoiceEndpoint()
```

AST · строки 979–986

```
981 Если (PlatformEndpoint.IsValid())
983   Вызывает PlatformEndpoint->StopAudioStream()
984   Вызывает PlatformEndpoint->CloseAudioStream()
```

<a id="sym-560034"></a>

## FVoiceEndpoint::PatchInOutput

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 988 · function

```
void FVoiceEndpoint::PatchInOutput(Audio::FPatchOutputStrongPtr & InOutput)
```

AST · строки 988–992

```
990 Объявляет — FScopeLock ScopeLock(&OutputPatchCriticalSection);
991 Записывает в OutputPatch значение InOutput
```

<a id="sym-560035"></a>

## FVoiceEndpoint::OnProcessAudioStream

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 994 · function

```
bool FVoiceEndpoint::OnProcessAudioStream(Audio::FAlignedFloatBuffer & OutputBuffer)
```

AST · строки 994–1022

```
996 Объявляет — FScopeLock ScopeLock(&OutputPatchCriticalSection);
998 Объявляет — int32 NumFrames = OutputBuffer.Num() / PlatformDeviceInfo.NumChannels;
1000 Если (OutputPatch.IsValid() && OutputPatch->GetNumSamplesAvailable() >= NumFrames * NumChannelsComingIn)
1002   Если (PlatformDeviceInfo.NumChannels != NumChannelsComingIn)
1004     Вызывает DownmixBuffer.Reset()
1005     Вызывает DownmixBuffer.AddZeroed(NumFrames * NumChannelsComingIn)
1007     Вызывает OutputPatch->PopAudio(DownmixBuffer.GetData(), NumFrames * NumChannelsComingIn, false)
1009     Вызывает VoiceEngineUtilities::DownmixBuffer(DownmixBuffer.GetData(), OutputBuffer.GetData(), NumFrames, NumChannelsComingIn, PlatformDeviceInfo.NumChannels)
1011   Иначе
1013     Вызывает OutputPatch->PopAudio(OutputBuffer.GetData(), OutputBuffer.Num(), false)
1016 Иначе
1018   Вызывает FMemory::Memzero(OutputBuffer.GetData(), OutputBuffer.Num() * sizeof(float))
1021 Возвращает true
```

<a id="sym-560036"></a>

## FVoiceEndpoint::OnAudioStreamShutdown

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceEngineImpl.cpp, строка 1024 · function

```
void FVoiceEndpoint::OnAudioStreamShutdown()
```

AST · строки 1024–1027

```
1025 Пустое тело функции.
```

<a id="sym-560037"></a>

## FOnlineVoiceImpl::FOnlineVoiceImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 12 · function

```
FOnlineVoiceImpl::FOnlineVoiceImpl(IOnlineSubsystem * InOnlineSubsystem)
```

AST · строки 12–16

```
12 Инициализирует — : OnlineSubsystem(InOnlineSubsystem), VoiceEngine(NULL)
15 Пустое тело функции.
```

<a id="sym-560038"></a>

## FOnlineVoiceImpl::~FOnlineVoiceImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 18 · function

```
FOnlineVoiceImpl::~FOnlineVoiceImpl()
```

AST · строки 18–23

```
20 Вызывает LocalTalkers.Empty()
21 Вызывает RemoteTalkers.Empty()
22 Записывает в VoiceEngine значение NULL
```

<a id="sym-560039"></a>

## FOnlineVoiceImpl::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 25 · function

```
bool FOnlineVoiceImpl::Init()
```

AST · строки 25–89

```
27 Объявляет — bool bSuccess = false;
29 Если (!GConfig->GetInt(TEXT("OnlineSubsystem"),TEXT("MaxLocalTalkers"), MaxLocalTalkers, GEngineIni))
31   Записывает в MaxLocalTalkers значение MAX_SPLITSCREEN_TALKERS
32   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Missing MaxLocalTalkers key in OnlineSubsystem of DefaultEngine.ini"))
34 Если (!GConfig->GetInt(TEXT("OnlineSubsystem"),TEXT("MaxRemoteTalkers"), MaxRemoteTalkers, GEngineIni))
36   Записывает в MaxRemoteTalkers значение MAX_REMOTE_TALKERS
37   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Missing MaxRemoteTalkers key in OnlineSubsystem of DefaultEngine.ini"))
39 Если (!GConfig->GetFloat(TEXT("OnlineSubsystem"),TEXT("VoiceNotificationDelta"), VoiceNotificationDelta, GEngineIni))
41   Записывает в VoiceNotificationDelta значение 0.2f
42   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Missing VoiceNotificationDelta key in OnlineSubsystem of DefaultEngine.ini"))
45 Объявляет — bool bHasVoiceEnabled = false;
46 Если (GConfig->GetBool(TEXT("OnlineSubsystem"), TEXT("bHasVoiceEnabled"), bHasVoiceEnabled, GEngineIni) && bHasVoiceEnabled)
48   Если (OnlineSubsystem)
50     Записывает в SessionInt значение OnlineSubsystem->GetSessionInterface().Get()
51     Записывает в IdentityInt значение OnlineSubsystem->GetIdentityInterface().Get()
52     Записывает в bSuccess значение SessionInt && IdentityInt
55   Если (bSuccess)
57     Объявляет — const bool bVoiceEngineForceDisable = OnlineSubsystem->IsDedicated() || GIsBuildMachine;
58     Если (!bVoiceEngineForceDisable)
60       Записывает в VoiceEngine значение CreateVoiceEngine()
61       Записывает в bSuccess значение VoiceEngine->Init(MaxLocalTalkers, MaxRemoteTalkers)
63     Иначе
65       Записывает в MaxLocalTalkers значение 0
66       Записывает в MaxRemoteTalkers значение 0
70   Вызывает LocalTalkers.Init(FLocalTalker(), MaxLocalTalkers)
71   Вызывает RemoteTalkers.Empty(MaxRemoteTalkers)
73   Если (!bSuccess)
78     Вызывает LocalTalkers.Empty()
79     Вызывает RemoteTalkers.Empty()
80     Записывает в VoiceEngine значение nullptr
83 Иначе
85   Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Voice interface disabled by config [OnlineSubsystem].bHasVoiceEnabled"))
88 Возвращает bSuccess
```

<a id="sym-560040"></a>

## FOnlineVoiceImpl::Shutdown

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 91 · function

```
void FOnlineVoiceImpl::Shutdown()
```

AST · строки 91–101

```
93 Вызывает VoiceData.RemotePackets.Empty()
95 Вызывает LocalTalkers.Empty()
96 Вызывает RemoteTalkers.Empty()
98 Записывает в VoiceEngine значение nullptr
99 Записывает в SessionInt значение nullptr
100 Записывает в IdentityInt значение nullptr
```

<a id="sym-560041"></a>

## FOnlineVoiceImpl::ClearVoicePackets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 103 · function

```
void FOnlineVoiceImpl::ClearVoicePackets()
```

AST · строки 103–110

```
105 Цикл — for (uint32 Index = 0; Index < MAX_SPLITSCREEN_TALKERS; Index++)
108   Вызывает VoiceData.LocalPackets[Index].ResetData()
```

<a id="sym-560042"></a>

## FOnlineVoiceImpl::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 112 · function

```
void FOnlineVoiceImpl::Tick(float DeltaTime)
```

AST · строки 112–135

```
114 Если (!OnlineSubsystem->IsDedicated())
117   Если (SessionInt && SessionInt->GetNumSessions() > 0)
120     Если (VoiceEngine.IsValid())
122       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineVoiceImpl_Tick)
124       Вызывает VoiceEngine->Tick(DeltaTime)
127       Вызывает ProcessLocalVoicePackets()
129       Вызывает ProcessRemoteVoicePackets()
131       Вызывает ProcessTalkingDelegates(DeltaTime)
```

<a id="sym-560043"></a>

## FOnlineVoiceImpl::StartNetworkedVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 137 · function

```
void FOnlineVoiceImpl::StartNetworkedVoice(uint8 LocalUserNum)
```

AST · строки 137–155

```
140 Если (LocalUserNum >= 0 && LocalUserNum < MaxLocalTalkers)
142   Записывает в LocalTalkers[LocalUserNum].bHasNetworkedVoice значение true
143   Если (VoiceEngine.IsValid())
145     Объявляет — uint32 Return = VoiceEngine->StartLocalVoiceProcessing(LocalUserNum);
146     Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("StartLocalProcessing(%d) returned 0x%08X"), LocalUserNum, Return)
148   Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Starting networked voice for user: %d"), LocalUserNum)
150 Иначе
152   Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Invalid user specified in StartNetworkedVoice(%d)"), (uint32)LocalUserNum)
```

<a id="sym-560044"></a>

## FOnlineVoiceImpl::StopNetworkedVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 157 · function

```
void FOnlineVoiceImpl::StopNetworkedVoice(uint8 LocalUserNum)
```

AST · строки 157–175

```
160 Если (LocalUserNum >= 0 && LocalUserNum < MaxLocalTalkers)
162   Если (VoiceEngine.IsValid())
164     Объявляет — uint32 Return = VoiceEngine->StopLocalVoiceProcessing(LocalUserNum);
165     Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("StopLocalVoiceProcessing(%d) returned 0x%08X"), LocalUserNum, Return)
167   Записывает в LocalTalkers[LocalUserNum].bHasNetworkedVoice значение false
168   Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Stopping networked voice for user: %d"), LocalUserNum)
170 Иначе
172   Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Invalid user specified in StopNetworkedVoice(%d)"), (uint32)LocalUserNum)
```

<a id="sym-560045"></a>

## FOnlineVoiceImpl::RegisterLocalTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 177 · function

```
bool FOnlineVoiceImpl::RegisterLocalTalker(uint32 LocalUserNum)
```

AST · строки 177–226

```
179 Объявляет — uint32 Return = ONLINE_FAIL;
180 Если (LocalUserNum >= 0 && LocalUserNum < (uint32)MaxLocalTalkers)
183   Объявляет — FLocalTalker& Talker = LocalTalkers[LocalUserNum];
185   Вызывает StartNetworkedVoice(uint8(LocalUserNum))
187   Если (VoiceEngine.IsValid())
189     Если (Talker.bIsRegistered == false)
192       Записывает в Return значение VoiceEngine->RegisterLocalTalker(LocalUserNum)
193       Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("RegisterLocalTalker(%d) returned 0x%08X"), LocalUserNum, Return)
194       Если (Return == ONLINE_SUCCESS)
196         Записывает в Talker.bIsRegistered значение true
197         Ветка препроцессора — #if (0)
201           Записывает в Return значение VoiceEngine->StartLocalVoiceProcessing(LocalUserNum)
202           Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("StartLocalProcessing(%d) returned 0x%08X"), LocalUserNum, Return)
207     Иначе
210       Записывает в Return значение ONLINE_SUCCESS
215   Иначе
218     Записывает в Talker.bIsRegistered значение false
221 Иначе
223   Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Invalid user specified in RegisterLocalTalker(%d)"), LocalUserNum)
225 Возвращает Return == ONLINE_SUCCESS
```

<a id="sym-560046"></a>

## FOnlineVoiceImpl::RegisterLocalTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 228 · function

```
void FOnlineVoiceImpl::RegisterLocalTalkers()
```

AST · строки 228–237

```
230 Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Registering all local talkers"))
232 Цикл — for (uint32 Index = 0; Index < (uint32)MaxLocalTalkers ; Index++)
235   Вызывает RegisterLocalTalker(Index)
```

<a id="sym-560047"></a>

## FOnlineVoiceImpl::UnregisterLocalTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 239 · function

```
bool FOnlineVoiceImpl::UnregisterLocalTalker(uint32 LocalUserNum)
```

AST · строки 239–279

```
241 Объявляет — uint32 Return = ONLINE_SUCCESS;
242 Если (LocalUserNum >= 0 && LocalUserNum < (uint32)MaxLocalTalkers)
245   Объявляет — FLocalTalker& Talker = LocalTalkers[LocalUserNum];
247   Если (Talker.bIsRegistered == true && // Or when voice is disabled VoiceEngine.IsValid())
251     Если (OnPlayerTalkingStateChangedDelegates.IsBound() && (Talker.bIsTalking || Talker.bWasTalking))
253       Объявляет — FUniqueNetIdPtr UniqueId = IdentityInt->GetUniquePlayerId(LocalUserNum);
254       Если (UniqueId.IsValid())
256         Вызывает OnPlayerTalkingStateChangedDelegates.Broadcast(UniqueId.ToSharedRef(), false)
258       Иначе
260         Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Invalid UserId for local player %d in UnregisterLocalTalker"), LocalUserNum)
265     Записывает в Return значение VoiceEngine->StopLocalVoiceProcessing(LocalUserNum)
266     Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("StopLocalVoiceProcessing(%d) returned 0x%08X"), LocalUserNum, Return)
267     Записывает в Return значение VoiceEngine->UnregisterLocalTalker(LocalUserNum)
268     Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("UnregisterLocalTalker(%d) returned 0x%08X"), LocalUserNum, Return)
269     Записывает в Talker.bIsTalking значение false
270     Записывает в Talker.bWasTalking значение false
271     Записывает в Talker.bIsRegistered значение false
274 Иначе
276   Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Invalid user specified in UnregisterLocalTalker(%d)"), LocalUserNum)
278 Возвращает Return == ONLINE_SUCCESS
```

<a id="sym-560048"></a>

## FOnlineVoiceImpl::UnregisterLocalTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 281 · function

```
void FOnlineVoiceImpl::UnregisterLocalTalkers()
```

AST · строки 281–290

```
283 Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Unregistering all local talkers"))
285 Цикл — for (uint32 Index = 0; Index < (uint32)MaxLocalTalkers; Index++)
288   Вызывает UnregisterLocalTalker(Index)
```

<a id="sym-560049"></a>

## FOnlineVoiceImpl::RegisterRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 292 · function

```
bool FOnlineVoiceImpl::RegisterRemoteTalker(const FUniqueNetId & UniqueId)
```

AST · строки 292–331

```
294 Объявляет — uint32 Return = ONLINE_FAIL;
295 Если (OnlineSubsystem)
298   Если (SessionInt && SessionInt->GetNumSessions() > 0 && // Or when voice is disabled VoiceEngine.IsValid())
303     Объявляет — FRemoteTalker* Talker = FindRemoteTalker(UniqueId);
304     Если (Talker == NULL)
307       Объявляет — int32 AddIndex = RemoteTalkers.AddZeroed();
308       Записывает в Talker значение &RemoteTalkers[AddIndex]
310       Записывает в Talker->TalkerId значение UniqueId.AsShared()
313       Записывает в Return значение VoiceEngine->RegisterRemoteTalker(UniqueId)
314       Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("RegisterRemoteTalker(%s) returned 0x%08X"), *UniqueId.ToDebugString(), Return)
317     Иначе
319       Вызывает UE_LOG_ONLINE_VOICE(Verbose, TEXT("Remote talker %s is being re-registered"), *UniqueId.ToDebugString())
320       Записывает в Return значение ONLINE_SUCCESS
324     Вызывает ProcessMuteChangeNotification()
326     Записывает в Return значение VoiceEngine->StartRemoteVoiceProcessing(UniqueId)
327     Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("StartRemoteVoiceProcessing(%s) returned 0x%08X"), *UniqueId.ToDebugString(), Return)
330 Возвращает Return == ONLINE_SUCCESS
```

<a id="sym-560050"></a>

## FOnlineVoiceImpl::UnregisterRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 333 · function

```
bool FOnlineVoiceImpl::UnregisterRemoteTalker(const FUniqueNetId & UniqueId)
```

AST · строки 333–374

```
335 Объявляет — uint32 Return = ONLINE_FAIL;
336 Если (OnlineSubsystem)
339   Если (SessionInt && SessionInt->GetNumSessions() > 0 && // Or when voice is disabled VoiceEngine.IsValid())
344     Если (FindRemoteTalker(UniqueId) != NULL)
347       Цикл — for (int32 Index = 0; Index < RemoteTalkers.Num(); Index++)
349         Объявляет — const FRemoteTalker& Talker = RemoteTalkers[Index];
351         Если (*Talker.TalkerId == UniqueId)
354           Если (OnPlayerTalkingStateChangedDelegates.IsBound() && (Talker.bIsTalking || Talker.bWasTalking))
356             Вызывает OnPlayerTalkingStateChangedDelegates.Broadcast(Talker.TalkerId.ToSharedRef(), false)
359           Вызывает RemoteTalkers.RemoveAtSwap(Index)
360           Выходит из ближайшего цикла или switch — break;
364       Записывает в Return значение VoiceEngine->UnregisterRemoteTalker(UniqueId)
365       Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("UnregisterRemoteTalker(%s) returned 0x%08X"), *UniqueId.ToDebugString(), Return)
367     Иначе
369       Вызывает UE_LOG_ONLINE_VOICE(Verbose, TEXT("Unknown remote talker (%s) specified to UnregisterRemoteTalker()"), *UniqueId.ToDebugString())
373 Возвращает Return == ONLINE_SUCCESS
```

<a id="sym-560051"></a>

## FOnlineVoiceImpl::RemoveAllRemoteTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 376 · function

```
void FOnlineVoiceImpl::RemoveAllRemoteTalkers()
```

AST · строки 376–398

```
378 Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Removing all remote talkers"))
379 Если (VoiceEngine.IsValid())
382   Цикл — for (int32 Index = RemoteTalkers.Num() - 1; Index >= 0; Index--)
384     Объявляет — const FRemoteTalker& Talker = RemoteTalkers[Index];
386     Если (OnPlayerTalkingStateChangedDelegates.IsBound() && (Talker.bIsTalking || Talker.bWasTalking))
388       Вызывает OnPlayerTalkingStateChangedDelegates.Broadcast(Talker.TalkerId.ToSharedRef(), false)
391     Объявляет — uint32 Return = VoiceEngine->UnregisterRemoteTalker(*Talker.TalkerId);
392     Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("UnregisterRemoteTalker(%s) returned 0x%08X"), *Talker.TalkerId->ToDebugString(), Return)
397 Вызывает RemoteTalkers.Empty(MaxRemoteTalkers)
```

<a id="sym-560052"></a>

## FOnlineVoiceImpl::FindRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 400 · function

```
FRemoteTalker * FOnlineVoiceImpl::FindRemoteTalker(const FUniqueNetId & UniqueId)
```

AST · строки 400–412

```
402 Цикл — for (int32 Index = 0; Index < RemoteTalkers.Num(); Index++)
404   Объявляет — FRemoteTalker& Talker = RemoteTalkers[Index];
406   Если (*Talker.TalkerId == UniqueId)
408     Возвращает &RemoteTalkers[Index]
411 Возвращает NULL
```

<a id="sym-560053"></a>

## FOnlineVoiceImpl::IsHeadsetPresent

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 414 · function

```
bool FOnlineVoiceImpl::IsHeadsetPresent(uint32 LocalUserNum)
```

AST · строки 414–417

```
416 Возвращает VoiceEngine.IsValid() && VoiceEngine->IsHeadsetPresent(LocalUserNum)
```

<a id="sym-560054"></a>

## FOnlineVoiceImpl::IsLocalPlayerTalking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 419 · function

```
bool FOnlineVoiceImpl::IsLocalPlayerTalking(uint32 LocalUserNum)
```

AST · строки 419–422

```
421 Возвращает VoiceEngine.IsValid() && VoiceEngine->IsLocalPlayerTalking(LocalUserNum)
```

<a id="sym-560055"></a>

## FOnlineVoiceImpl::IsRemotePlayerTalking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 424 · function

```
bool FOnlineVoiceImpl::IsRemotePlayerTalking(const FUniqueNetId & UniqueId)
```

AST · строки 424–427

```
426 Возвращает VoiceEngine.IsValid() && VoiceEngine->IsRemotePlayerTalking(UniqueId)
```

<a id="sym-560056"></a>

## FOnlineVoiceImpl::IsMuted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 429 · function

```
bool FOnlineVoiceImpl::IsMuted(uint32 LocalUserNum,const FUniqueNetId & UniqueId) const
```

AST · строки 429–437

```
431 Если (LocalUserNum >= 0 && LocalUserNum < (uint32)MaxLocalTalkers)
433   Возвращает IsLocallyMuted(UniqueId)
436 Возвращает false
```

<a id="sym-560057"></a>

## FOnlineVoiceImpl::IsLocallyMuted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 439 · function

```
bool FOnlineVoiceImpl::IsLocallyMuted(const FUniqueNetId & UniqueId) const
```

AST · строки 439–443

```
441 Объявляет — int32 Index = MuteList.Find(FUniqueNetIdWrapper(UniqueId.AsShared()));
442 Возвращает Index != INDEX_NONE
```

<a id="sym-560058"></a>

## FOnlineVoiceImpl::IsSystemWideMuted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 445 · function

```
bool FOnlineVoiceImpl::IsSystemWideMuted(const FUniqueNetId & UniqueId) const
```

AST · строки 445–449

```
447 Объявляет — int32 Index = SystemMuteList.Find(FUniqueNetIdWrapper(UniqueId.AsShared()));
448 Возвращает Index != INDEX_NONE
```

<a id="sym-560059"></a>

## FOnlineVoiceImpl::MuteRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 451 · function

```
bool FOnlineVoiceImpl::MuteRemoteTalker(uint8 LocalUserNum,const FUniqueNetId & PlayerId,bool bIsSystemWide)
```

AST · строки 451–491

```
453 Объявляет — uint32 Return = ONLINE_FAIL;
454 Если (LocalUserNum >= 0 && LocalUserNum < MaxLocalTalkers )
456   Если (bIsSystemWide)
459     Вызывает SystemMuteList.AddUnique(FUniqueNetIdWrapper(PlayerId.AsShared()))
461     Вызывает ProcessMuteChangeNotification()
463   Иначе
466     Если (SessionInt && SessionInt->GetNumSessions() > 0 && // Or if voice is disabled VoiceEngine.IsValid())
471       Объявляет — FRemoteTalker* Talker = FindRemoteTalker(PlayerId);
472       Если (Talker != NULL)
474         Вызывает MuteList.AddUnique(FUniqueNetIdWrapper(PlayerId.AsShared()))
475         Записывает в Return значение ONLINE_SUCCESS
476         Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Muting remote talker (%s)"), *PlayerId.ToDebugString())
478       Иначе
480         Вызывает UE_LOG_ONLINE_VOICE(Verbose, TEXT("Unknown remote talker (%s) specified to MuteRemoteTalker()"), *PlayerId.ToDebugString())
485 Иначе
487   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Invalid user specified in MuteRemoteTalker(%d)"), LocalUserNum)
490 Возвращает Return == ONLINE_SUCCESS
```

<a id="sym-560060"></a>

## FOnlineVoiceImpl::UnmuteRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 493 · function

```
bool FOnlineVoiceImpl::UnmuteRemoteTalker(uint8 LocalUserNum,const FUniqueNetId & PlayerId,bool bIsSystemWide)
```

AST · строки 493–538

```
495 Объявляет — uint32 Return = ONLINE_FAIL;
496 Если (LocalUserNum >= 0 && LocalUserNum < MaxLocalTalkers )
498   Если (bIsSystemWide)
501     Вызывает SystemMuteList.RemoveSingleSwap(FUniqueNetIdWrapper(PlayerId.AsShared()))
503     Вызывает ProcessMuteChangeNotification()
505   Иначе
508     Если (SessionInt && SessionInt->GetNumSessions() > 0 && // Or if voice is disabled VoiceEngine.IsValid())
513       Объявляет — FRemoteTalker* Talker = FindRemoteTalker(PlayerId);
514       Если (Talker != NULL)
517         Объявляет — bool bIsSystemMuted = IsSystemWideMuted(PlayerId);
518         Если (!bIsSystemMuted)
521           Вызывает MuteList.RemoveSingleSwap(FUniqueNetIdWrapper(PlayerId.AsShared()))
522           Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Unmuting remote talker (%s)"), *PlayerId.ToDebugString())
525       Иначе
527         Вызывает UE_LOG_ONLINE_VOICE(Verbose, TEXT("Unknown remote talker (%s) specified to UnmuteRemoteTalker()"), *PlayerId.ToDebugString())
532 Иначе
534   Вызывает UE_LOG_ONLINE_VOICE(Warning, TEXT("Invalid user specified in UnmuteRemoteTalker(%d)"), LocalUserNum)
537 Возвращает Return == ONLINE_SUCCESS
```

<a id="sym-560061"></a>

## FOnlineVoiceImpl::ProcessMuteChangeNotification

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 540 · function

```
void FOnlineVoiceImpl::ProcessMuteChangeNotification()
```

AST · строки 540–555

```
543 Если (VoiceEngine.IsValid())
545   Если (SessionInt && SessionInt->GetNumSessions() > 0)
548     Цикл — for (int32 Index = 0; Index < MaxLocalTalkers; Index++)
551       Вызывает UpdateMuteListForLocalTalker(Index)
```

<a id="sym-560062"></a>

## FOnlineVoiceImpl::CreateVoiceEngine

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 557 · function

```
IVoiceEnginePtr FOnlineVoiceImpl::CreateVoiceEngine()
```

AST · строки 557–560

```
559 Возвращает MakeShareable(new FVoiceEngineImpl(OnlineSubsystem))
```

<a id="sym-560063"></a>

## FOnlineVoiceImpl::UpdateMuteListForLocalTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 562 · function

```
void FOnlineVoiceImpl::UpdateMuteListForLocalTalker(int32 TalkerIndex)
```

AST · строки 562–594

```
567 Объявляет — ULocalPlayer* LP = GEngine->FindFirstLocalPlayerFromControllerId(TalkerIndex);
568 Объявляет — APlayerController* PC = LP ? LP->PlayerController.Get() : nullptr;
569 Если (PC)
572   Цикл — for (int32 RemoteIndex = 0; RemoteIndex < RemoteTalkers.Num(); RemoteIndex++)
574     Объявляет — const FRemoteTalker& Talker = RemoteTalkers[RemoteIndex];
576     Объявляет — FUniqueNetIdRepl UniqueIdRepl(Talker.TalkerId);
579     Если (SystemMuteList.Find(FUniqueNetIdWrapper(Talker.TalkerId->AsShared())) == INDEX_NONE)
582       Вызывает PC->ServerUnmutePlayer(UniqueIdRepl)
584     Иначе
587       Вызывает PC->ServerMutePlayer(UniqueIdRepl)
```

<a id="sym-560064"></a>

## FOnlineVoiceImpl::SerializeRemotePacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 596 · function

```
TSharedPtr<FVoicePacket> FOnlineVoiceImpl::SerializeRemotePacket(FArchive & Ar)
```

AST · строки 596–613

```
598 Объявляет — TSharedPtr<FVoicePacketImpl> NewPacket = MakeShareable(new FVoicePacketImpl());
599 Вызывает NewPacket->Serialize(Ar)
600 Если (Ar.IsError() == false && NewPacket->GetBufferSize() > 0)
602   Если (!OnlineSubsystem->IsDedicated())
604     Если (MuteList.Find(FUniqueNetIdWrapper( NewPacket->GetSender())) == INDEX_NONE)
606       Вызывает VoiceData.RemotePackets.Add(NewPacket)
609   Возвращает NewPacket
612 Возвращает NULL
```

<a id="sym-560065"></a>

## FOnlineVoiceImpl::GetLocalPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 615 · function

```
TSharedPtr<FVoicePacket> FOnlineVoiceImpl::GetLocalPacket(uint32 LocalUserNum)
```

AST · строки 615–628

```
618 Если (LocalUserNum >= 0 && LocalUserNum < MAX_SPLITSCREEN_TALKERS)
620   Объявляет — FVoicePacketImpl& VoicePacket = VoiceData.LocalPackets[LocalUserNum];
621   Если (VoicePacket.GetBufferSize() > 0)
623     Возвращает MakeShareable(new FVoicePacketImpl(VoicePacket))
627 Возвращает NULL
```

<a id="sym-560066"></a>

## FOnlineVoiceImpl::ProcessTalkingDelegates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 630 · function

```
void FOnlineVoiceImpl::ProcessTalkingDelegates(float DeltaTime)
```

AST · строки 630–701

```
633 Цикл — for (int32 LocalUserNum = 0; LocalUserNum < LocalTalkers.Num(); LocalUserNum++)
635   Объявляет — FLocalTalker& Talker = LocalTalkers[LocalUserNum];
638   Если (Talker.bIsRegistered)
641     Объявляет — bool bShouldNotify = !Talker.bWasTalking && Talker.bIsTalking;
643     Если (!bShouldNotify && Talker.bWasTalking)
645       Обновляет Talker.LastNotificationTime операцией -= с DeltaTime
646       Если (Talker.LastNotificationTime <= 0.f)
649         Записывает в Talker.bIsTalking значение false
650         Записывает в Talker.LastNotificationTime значение VoiceNotificationDelta
651         Записывает в bShouldNotify значение true
655     Если (bShouldNotify)
658       Если (OnPlayerTalkingStateChangedDelegates.IsBound())
660         Объявляет — FUniqueNetIdPtr UniqueId = IdentityInt->GetUniquePlayerId(LocalUserNum);
661         Вызывает OnPlayerTalkingStateChangedDelegates.Broadcast(UniqueId.ToSharedRef(), Talker.bIsTalking)
664       Записывает в Talker.bWasTalking значение Talker.bIsTalking
665       Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Trigger Local %d %sTALKING"), LocalUserNum, Talker.bIsTalking ? TEXT("") : TEXT("NOT"))
670 Цикл — for (int32 Index = 0; Index < RemoteTalkers.Num(); Index++)
672   Объявляет — FRemoteTalker& Talker = RemoteTalkers[Index];
675   Объявляет — bool bShouldNotify = !Talker.bWasTalking && Talker.bIsTalking;
677   Если (!bShouldNotify && Talker.bWasTalking && !Talker.bIsTalking)
679     Обновляет Talker.LastNotificationTime операцией -= с DeltaTime
680     Если (Talker.LastNotificationTime <= 0.f)
682       Записывает в bShouldNotify значение true
686   Если (bShouldNotify)
689     Если (OnPlayerTalkingStateChangedDelegates.IsBound())
691       Вызывает OnPlayerTalkingStateChangedDelegates.Broadcast(Talker.TalkerId.ToSharedRef(), Talker.bIsTalking)
694     Вызывает UE_LOG_ONLINE_VOICE(Log, TEXT("Trigger Remote %s %sTALKING"), *Talker.TalkerId->ToString(), Talker.bIsTalking ? TEXT("") : TEXT("NOT"))
697     Записывает в Talker.bWasTalking значение Talker.bIsTalking
698     Записывает в Talker.LastNotificationTime значение VoiceNotificationDelta
```

<a id="sym-560067"></a>

## FOnlineVoiceImpl::ProcessLocalVoicePackets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 703 · function

```
void FOnlineVoiceImpl::ProcessLocalVoicePackets()
```

AST · строки 703–782

```
705 Если (VoiceEngine.IsValid())
708   Объявляет — uint32 DataReadyFlags = VoiceEngine->GetVoiceDataReadyFlags();
710   Если (DataReadyFlags)
713     Цикл — for (uint32 Index = 0; DataReadyFlags; Index++, DataReadyFlags >>= 1)
716       Если (DataReadyFlags & 1)
718         Объявляет — uint32 SpaceAvail = UVOIPStatics::GetMaxVoiceDataSize() - VoiceData.LocalPackets[Index].Length;
720         Если (SpaceAvail > 0)
723           Объявляет — uint8* BufferStart = VoiceData.LocalPackets[Index].Buffer.GetData();
724           Обновляет BufferStart операцией += с VoiceData.LocalPackets[Index].Length
726           Записывает в VoiceData.LocalPackets[Index].Sender значение IdentityInt->GetUniquePlayerId(Index)
728           Объявляет — uint64 SampleCount = VoiceData.LocalPackets[Index].SampleCount;
731           Объявляет — uint32 Result = VoiceEngine->ReadLocalVoiceData(Index, BufferStart, &SpaceAvail, &SampleCount);
733           Объявляет — float Amplitude = VoiceEngine->GetMicrophoneAmplitude(Index);
734           Записывает в Amplitude значение Amplitude < 0.0f ? 1.0f : Amplitude
735           Если (!ensure(Amplitude >= 0.0f && Amplitude <= 1.0f))
737             Записывает в Amplitude значение 1.0f
740           Записывает в VoiceData.LocalPackets[Index].MicrophoneAmplitude значение (int16)(Amplitude * 32767.0f)
742           Если (Result == ONLINE_SUCCESS)
744             Если (LocalTalkers[Index].bHasNetworkedVoice)
747               Записывает в LocalTalkers[Index].bIsTalking значение true
748               Записывает в LocalTalkers[Index].LastNotificationTime значение VoiceNotificationDelta
751               Обновляет VoiceData.LocalPackets[Index].Length операцией += с uint16(SpaceAvail)
752               Записывает в VoiceData.LocalPackets[Index].SampleCount значение SampleCount
754               Ветка препроцессора — #if VOICE_LOOPBACK
755                 Если (OSSConsoleVariables::CVarVoiceLoopback.GetValueOnGameThread() && SpaceAvail > 0)
757                   Вызывает VoiceData.RemotePackets.Add(MakeShareable(new FVoicePacketImpl(VoiceData.LocalPackets[Index])))
761             Иначе
764               Записывает в VoiceData.LocalPackets[Index].Length значение 0
767           Иначе
769             Вызывает UE_LOG_ONLINE_VOICEENGINE(Warning, TEXT("Voice data error in ReadLocalVoiceData"))
772         Иначе
774           Вызывает UE_LOG_ONLINE_VOICEENGINE(Warning, TEXT("Dropping voice data due to network layer not processing fast enough"))
776           Записывает в VoiceData.LocalPackets[Index].Length значение 0
```

<a id="sym-560068"></a>

## FOnlineVoiceImpl::ProcessRemoteVoicePackets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 784 · function

```
void FOnlineVoiceImpl::ProcessRemoteVoicePackets()
```

AST · строки 784–844

```
787 Цикл — for (int32 Index = 0; Index < RemoteTalkers.Num(); Index++)
789   Записывает в RemoteTalkers[Index].bIsTalking значение false
793 Цикл — for (int32 Index = 0; Index < VoiceData.RemotePackets.Num(); Index++)
795   Объявляет — TSharedPtr<FVoicePacketImpl> VoicePacket = StaticCastSharedPtr<FVoicePacketImpl>(VoiceData.RemotePackets[Index]);
796   Если (VoicePacket.IsValid())
799     Если (VoiceEngine.IsValid())
802       Объявляет — uint32 VoiceBufferSize = VoicePacket->GetBufferSize();
803       Объявляет — uint64 VoiceSampleCounter = VoicePacket->GetSampleCounter();
805       Объявляет — uint32 Result = VoiceEngine->SubmitRemoteVoiceData(VoicePacket->Sender, VoicePacket->Buffer.GetData(), &VoiceBufferSize, VoiceSampleCounter);
806       Если (Result != ONLINE_SUCCESS)
808         Вызывает UE_LOG_ONLINE_VOICEENGINE(Warning, TEXT("SubmitRemoteVoiceData(%s) failed with 0x%08X"), *VoicePacket->Sender->ToDebugString(), Result)
815       Объявляет — const float Amplitude = ((float)VoicePacket->MicrophoneAmplitude) / 32767.0f;
816       Вызывает ensureAlways(Amplitude >= 0.0f && Amplitude <= 1.0f)
817       Записывает в Result значение VoiceEngine->SetRemoteVoiceAmplitude(FUniqueNetIdWrapper(VoicePacket->Sender), Amplitude)
819       Если (Result != ONLINE_SUCCESS)
821         Вызывает UE_LOG_ONLINE_VOICEENGINE(Warning, TEXT("SubmitRemoteVoiceData(%s) failed with 0x%08X"), *VoicePacket->Sender->ToDebugString(), Result)
829     Цикл — for (int32 Index2 = 0; Index2 < RemoteTalkers.Num(); Index2++)
831       Объявляет — FRemoteTalker& Talker = RemoteTalkers[Index2];
833       Если (*Talker.TalkerId == *VoicePacket->Sender)
836         Записывает в Talker.bIsTalking значение !IsLocallyMuted(*Talker.TalkerId)
837         Записывает в Talker.LastNotificationTime значение VoiceNotificationDelta
843 Вызывает VoiceData.RemotePackets.Reset()
```

<a id="sym-560069"></a>

## FOnlineVoiceImpl::GetVoiceDebugState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 846 · function

```
FString FOnlineVoiceImpl::GetVoiceDebugState() const
```

AST · строки 846–900

```
848 Объявляет — FUniqueNetIdPtr UniqueId;
850 Объявляет — FString Output = TEXT("Voice state\n");
851 Обновляет Output операцией += с VoiceEngine.IsValid() ? VoiceEngine->GetVoiceDebugState() : TEXT("No Voice Engine!")
853 Обновляет Output операцией += с TEXT("\nLocal Talkers:\n")
854 Цикл — for (int32 idx=0; idx < LocalTalkers.Num(); idx++)
856   Записывает в UniqueId значение IdentityInt->GetUniquePlayerId(idx)
858   Объявляет — const FLocalTalker& Talker = LocalTalkers[idx];
859   Обновляет Output операцией += с FString::Printf(TEXT("[%d]: %s\n Registered: %d\n Networked: %d\n Talking: %d\n WasTalking: %d\n Last:%0.2f\n"), idx, UniqueId.IsValid() ? *UniqueId->ToDebugString() : TEXT("NULL"), Talker.bIsRegistered, Talker.bHasNetworkedVoice, Talker.bIsTalking, Talker.bWasTalking, Talker.LastNotificationTime)
869 Обновляет Output операцией += с TEXT("\nRemote Talkers:\n")
870 Цикл — for (int32 idx=0; idx < RemoteTalkers.Num(); idx++)
872   Объявляет — const FRemoteTalker& Talker = RemoteTalkers[idx];
873   Обновляет Output операцией += с FString::Printf(TEXT("[%d]: %s\n Talking: %d\n WasTalking: %d\n Muted: %s\n Last:%0.2f\n"), idx, *Talker.TalkerId->ToDebugString(), Talker.bIsTalking, Talker.bWasTalking, IsLocallyMuted(*Talker.TalkerId) ? TEXT("1") : TEXT("0"), Talker.LastNotificationTime)
883 Обновляет Output операцией += с TEXT("\nRaw SystemMutelist:\n")
884 Цикл — for (int32 idx=0; idx < SystemMuteList.Num(); idx++)
886   Обновляет Output операцией += с FString::Printf(TEXT("[%d]=%s\n"), idx, *SystemMuteList[idx].ToString())
891 Обновляет Output операцией += с TEXT("\nRaw Mutelist:\n")
892 Цикл — for (int32 idx=0; idx < MuteList.Num(); idx++)
894   Обновляет Output операцией += с FString::Printf(TEXT("[%d]=%s\n"), idx, *MuteList[idx].ToString())
899 Возвращает Output
```

<a id="sym-560070"></a>

## FOnlineVoiceImpl::GetMicrophoneOutput

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 902 · function

```
Audio::FPatchOutputStrongPtr FOnlineVoiceImpl::GetMicrophoneOutput()
```

AST · строки 902–912

```
904 Если (VoiceEngine.IsValid())
906   Возвращает VoiceEngine->GetMicrophoneOutput()
908 Иначе
910   Возвращает nullptr
```

<a id="sym-560071"></a>

## FOnlineVoiceImpl::GetRemoteTalkerOutput

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 914 · function

```
Audio::FPatchOutputStrongPtr FOnlineVoiceImpl::GetRemoteTalkerOutput()
```

AST · строки 914–924

```
916 Если (VoiceEngine.IsValid())
918   Возвращает VoiceEngine->GetRemoteTalkerOutput()
920 Иначе
922   Возвращает nullptr
```

<a id="sym-560072"></a>

## FOnlineVoiceImpl::GetAmplitudeOfRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 926 · function

```
float FOnlineVoiceImpl::GetAmplitudeOfRemoteTalker(const FUniqueNetId & PlayerId)
```

AST · строки 926–936

```
928 Если (VoiceEngine.IsValid())
930   Возвращает VoiceEngine->GetIncomingAudioAmplitude(FUniqueNetIdWrapper(PlayerId.AsShared()))
932 Иначе
934   Возвращает 0.0f
```

<a id="sym-560073"></a>

## FOnlineVoiceImpl::PatchRemoteTalkerOutputToEndpoint

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 938 · function

```
bool FOnlineVoiceImpl::PatchRemoteTalkerOutputToEndpoint(const FString & InDeviceName,bool bMuteInGameOutput)
```

AST · строки 938–948

```
940 Если (VoiceEngine.IsValid())
942   Возвращает VoiceEngine->PatchRemoteTalkerOutputToEndpoint(InDeviceName, bMuteInGameOutput)
944 Иначе
946   Возвращает false
```

<a id="sym-560074"></a>

## FOnlineVoiceImpl::PatchLocalTalkerOutputToEndpoint

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 950 · function

```
bool FOnlineVoiceImpl::PatchLocalTalkerOutputToEndpoint(const FString & InDeviceName)
```

AST · строки 950–960

```
952 Если (VoiceEngine.IsValid())
954   Возвращает VoiceEngine->PatchLocalTalkerOutputToEndpoint(InDeviceName)
956 Иначе
958   Возвращает false
```

<a id="sym-560075"></a>

## FOnlineVoiceImpl::DisconnectAllEndpoints

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoiceInterfaceImpl.cpp, строка 962 · function

```
void FOnlineVoiceImpl::DisconnectAllEndpoints()
```

AST · строки 962–968

```
964 Если (VoiceEngine.IsValid())
966   Возвращает VoiceEngine->DisconnectAllEndpoints()
```

<a id="sym-560076"></a>

## FVoicePacketBuffer::FVoicePacketBuffer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoicePacketBuffer.cpp, строка 11 · function

```
FVoicePacketBuffer::FVoicePacketBuffer(int32 BufferSize,int32 InNumSamplesUntilIdling,uint64 InStartSample)
```

AST · строки 11–23

```
12 Инициализирует — : ListHead(nullptr) , SampleCounter(InStartSample) , IdleSampleCounter(0) , NumSamplesUntilIdling(InNumSamplesUntilIdling)
17 Вызывает PacketBuffer.AddDefaulted(BufferSize)
18 Цикл — for (int32 Index = 0; Index < BufferSize; Index++)
20   Записывает в PacketBuffer[Index].IndexInPacketBuffer значение Index
21   Вызывает FreedIndicesQueue.Enqueue(Index)
```

<a id="sym-560077"></a>

## FVoicePacketBuffer::PopAudio

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoicePacketBuffer.cpp, строка 25 · function

```
int32 FVoicePacketBuffer::PopAudio(float * DestBuffer,uint32 RequestedSamples)
```

AST · строки 25–133

```
27 Ветка препроцессора — #if DEBUG_POPPING
28   Вызывает UE_LOGF(LogAudio, Log, "Beginning to pop %d samples...", RequestedSamples)
31 Ветка препроцессора — #if SCOPELOCK_VOICE_PACKET_BUFFER
32   Объявляет — FScopeLock ScopeLock(&ListHeadCriticalSection);
35 Объявляет — uint32 DestBufferSampleIndex = 0;
37 Цикл с условием — while (DestBufferSampleIndex < RequestedSamples)
39   Ветка препроцессора — #if DEBUG_POPPING
40     Вызывает UE_LOGF(LogAudio, Log, "  Loop start, index %d ", DestBufferSampleIndex)
43   Если (ListHead == nullptr)
45     Вызывает FMemory::Memset(&(DestBuffer[DestBufferSampleIndex]), 0, (RequestedSamples - DestBufferSampleIndex) * sizeof(float))
46     Обновляет IdleSampleCounter операцией += с RequestedSamples
47     Обновляет DestBufferSampleIndex операцией += с RequestedSamples
48     Если (IdleSampleCounter > NumSamplesUntilIdling)
50       Ветка препроцессора — #if DEBUG_POPPING
51         Вызывает UE_LOGF(LogAudio, Warning, "Voip listener now idle.")
53       Записывает в bIsIdle значение true
56     Возвращает 0
60   Иначе
60     Если (ListHead->StartSample > SampleCounter)
62       Ветка препроцессора — #if DEBUG_SKIPSILENCE
63         Записывает в SampleCounter значение ListHead->StartSample
64         Ветка препроцессора — #else
65           Объявляет — const int32 SampleOffset = ListHead->StartSample - SampleCounter;
66           Объявляет — const int32 NumSilentSamples = FMath::Min(SampleOffset, (int32) (RequestedSamples - DestBufferSampleIndex));
67           Ветка препроцессора — #if DEBUG_POPPING
68             Вызывает UE_LOGF(LogAudio, Log, "    Sample counter %d behind next packet. Injecting %d samples of silence.", SampleOffset, NumSilentSamples)
70           Вызывает FMemory::Memset(&(DestBuffer[DestBufferSampleIndex]), 0, NumSilentSamples * sizeof(float))
71           Обновляет DestBufferSampleIndex операцией += с NumSilentSamples
72           Обновляет SampleCounter операцией += с NumSilentSamples
73           Обновляет IdleSampleCounter операцией += с NumSilentSamples
74           Если (IdleSampleCounter > NumSamplesUntilIdling)
76             Вызывает UE_LOGF(LogAudio, Warning, "Voip listener now idle.")
77             Записывает в bIsIdle значение true
83     Иначе
83       Если (ListHead->SamplesLeft <= (int32) (RequestedSamples - DestBufferSampleIndex))
85         Записывает в bIsIdle значение false
86         Объявляет — const uint32 NumSamplesLeftInPacketBuffer = ListHead->SamplesLeft;
87         Объявляет — const int32 PacketSampleIndex = ListHead->BufferNumSamples - NumSamplesLeftInPacketBuffer;
88         Объявляет — const float* AudioBuffer = ListHead->AudioBufferMem.GetData();
89         Объявляет — const float* PacketBufferPtr = &(AudioBuffer[PacketSampleIndex]);
90         Вызывает FMemory::Memcpy(&(DestBuffer[DestBufferSampleIndex]), PacketBufferPtr, NumSamplesLeftInPacketBuffer * sizeof(float))
91         Обновляет SampleCounter операцией += с NumSamplesLeftInPacketBuffer
92         Обновляет DestBufferSampleIndex операцией += с NumSamplesLeftInPacketBuffer
93         Ветка препроцессора — #if DEBUG_POPPING
94           Вызывает check((ListHead->SamplesLeft - NumSamplesLeftInPacketBuffer) == 0)
95           Вызывает UE_LOGF(LogAudio, Log, "    Copied %d samples from packet and reached end of packet.", NumSamplesLeftInPacketBuffer)
98         Вызывает FreedIndicesQueue.Enqueue(ListHead->IndexInPacketBuffer)
99         Записывает в ListHead значение ListHead->NextPacket
103       Иначе
105         Объявляет — int32 SamplesLeft = RequestedSamples - DestBufferSampleIndex;
106         Объявляет — const int32 PacketSampleIndex = ListHead->BufferNumSamples - ListHead->SamplesLeft;
107         Объявляет — const float* AudioBuffer = ListHead->AudioBufferMem.GetData();
108         Объявляет — const float* PacketBufferPtr = &(AudioBuffer[PacketSampleIndex]);
109         Вызывает FMemory::Memcpy(&(DestBuffer[DestBufferSampleIndex]), PacketBufferPtr, SamplesLeft * sizeof(float))
110         Ветка препроцессора — #if DEBUG_POPPING
111           Вызывает check(DestBufferSampleIndex + SamplesLeft == RequestedSamples)
112           Вызывает UE_LOGF(LogAudio, Log, "    Copied %d samples from packet and reached end of buffer.", SamplesLeft)
114         Обновляет ListHead->SamplesLeft операцией -= с SamplesLeft
115         Обновляет SampleCounter операцией += с SamplesLeft
116         Обновляет DestBufferSampleIndex операцией += с SamplesLeft
117         Записывает в IdleSampleCounter значение 0
118         Записывает в bIsIdle значение false
120   Ветка препроцессора — #if DEBUG_POPPING
121     Вызывает UE_LOGF(LogAudio, Log, "  Ended loop with %d samples popped to buffer.", DestBufferSampleIndex)
124 Ветка препроцессора — #if DEBUG_POPPING
125   Вызывает check(DestBufferSampleIndex == RequestedSamples)
126   Вызывает UE_LOGF(LogAudio, Log, "Finished PopAudio.")
129 Объявляет — const int32 SamplesPopped = RequestedSamples - IdleSampleCounter;
130 Вызывает NumBufferedSamples.Subtract(SamplesPopped)
132 Возвращает SamplesPopped
```

<a id="sym-560078"></a>

## FVoicePacketBuffer::GetNumBufferedSamples

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoicePacketBuffer.cpp, строка 135 · function

```
int32 FVoicePacketBuffer::GetNumBufferedSamples()
```

Возвращает результат NumBufferedSamples.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает NumBufferedSamples.GetValue()
```

<a id="sym-560079"></a>

## FVoicePacketBuffer::DropOldestAudio

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoicePacketBuffer.cpp, строка 140 · function

```
uint32 FVoicePacketBuffer::DropOldestAudio(uint32 InNumSamples)
```

AST · строки 140–224

```
142 Ветка препроцессора — #if DEBUG_POPPING
143   Вызывает UE_LOGF(LogAudio, Log, "Beginning to seek forward %d samples...", InNumSamples)
146 Ветка препроцессора — #if SCOPELOCK_VOICE_PACKET_BUFFER
147   Объявляет — FScopeLock ScopeLock(&ListHeadCriticalSection);
150 Объявляет — uint32 NumSamplesSeeked = 0;
153 Цикл с условием — while (NumSamplesSeeked < InNumSamples)
155   Ветка препроцессора — #if DEBUG_POPPING
156     Вызывает UE_LOGF(LogAudio, Log, "  Loop start, index %d ", NumSamplesSeeked)
159   Если (ListHead == nullptr)
161     Возвращает NumSamplesSeeked
166   Иначе
166     Если (ListHead->StartSample > SampleCounter)
168       Ветка препроцессора — #if DEBUG_SKIPSILENCE
169         Записывает в SampleCounter значение ListHead->StartSample
170         Ветка препроцессора — #else
172           Ветка препроцессора — #if DEBUG_POPPING
173             Объявляет — const int32 SampleOffset = ListHead->StartSample - SampleCounter;
174             Объявляет — const int32 NumSilentSamples = FMath::Min(SampleOffset, (int32)(RequestedSamples - DestBufferSampleIndex));
175             Вызывает UE_LOGF(LogAudio, Log, "    Sample counter %d behind next packet. Injecting %d samples of silence.", SampleOffset, NumSilentSamples)
181     Иначе
181       Если (ListHead->SamplesLeft <= (int32)(InNumSamples - NumSamplesSeeked))
183         Записывает в bIsIdle значение false
184         Объявляет — const uint32 NumSamplesLeftInPacketBuffer = ListHead->SamplesLeft;
185         Обновляет SampleCounter операцией += с NumSamplesLeftInPacketBuffer
186         Обновляет NumSamplesSeeked операцией += с NumSamplesLeftInPacketBuffer
187         Ветка препроцессора — #if DEBUG_POPPING
188           Вызывает check((ListHead->SamplesLeft - NumSamplesLeftInPacketBuffer) == 0)
189           Вызывает UE_LOGF(LogAudio, Log, "    Copied %d samples from packet and reached end of packet.", NumSamplesLeftInPacketBuffer)
192         Вызывает FreedIndicesQueue.Enqueue(ListHead->IndexInPacketBuffer)
193         Записывает в ListHead значение ListHead->NextPacket
197       Иначе
199         Объявляет — int32 SamplesLeft = InNumSamples - NumSamplesSeeked;
200         Ветка препроцессора — #if DEBUG_POPPING
201           Вызывает check(NumSamplesSeeked + SamplesLeft == InNumSamples)
202           Вызывает UE_LOGF(LogAudio, Log, "    Copied %d samples from packet and reached end of buffer.", SamplesLeft)
204         Обновляет ListHead->SamplesLeft операцией -= с SamplesLeft
205         Обновляет SampleCounter операцией += с SamplesLeft
206         Обновляет NumSamplesSeeked операцией += с SamplesLeft
207         Записывает в IdleSampleCounter значение 0
208         Записывает в bIsIdle значение false
210   Ветка препроцессора — #if DEBUG_POPPING
211     Вызывает UE_LOGF(LogAudio, Log, "  Ended loop with %d samples popped to buffer.", DestBufferSampleIndex)
215 Ветка препроцессора — #if DEBUG_POPPING
216   Вызывает check(NumSamplesSeeked == InNumSamples)
217   Вызывает UE_LOGF(LogAudio, Log, "Finished PopAudio.")
220 Объявляет — const int32 SamplesPopped = InNumSamples - IdleSampleCounter;
221 Вызывает NumBufferedSamples.Subtract(SamplesPopped)
223 Возвращает SamplesPopped
```

<a id="sym-560080"></a>

## FVoicePacketBuffer::Reset

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoicePacketBuffer.cpp, строка 226 · function

```
void FVoicePacketBuffer::Reset(int32 InStartSample)
```

AST · строки 226–239

```
228 Вызывает FreedIndicesQueue.Empty()
229 Цикл — for (int32 Index = 0; Index < PacketBuffer.Num(); Index++)
231   Записывает в PacketBuffer[Index].NextPacket значение nullptr
232   Вызывает FreedIndicesQueue.Enqueue(Index)
234 Записывает в ListHead значение nullptr
235 Записывает в IdleSampleCounter значение 0
236 Записывает в bIsIdle значение false
237 Записывает в SampleCounter значение InStartSample
```

<a id="sym-560081"></a>

## FVoicePacketBuffer::PushPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoicePacketBuffer.cpp, строка 241 · function

```
void FVoicePacketBuffer::PushPacket(const void * InBuffer,int32 NumBytes,uint64 InStartSample,EVoipStreamDataFormat Format)
```

AST · строки 241–348

```
243 Если (SampleCounter > InStartSample + NumBytes)
245   Записывает в SampleCounter значение InStartSample
248 Объявляет — int32 Index = INDEX_NONE;
252 Если (FreedIndicesQueue.Dequeue(Index))
254   Вызывает PacketBuffer[Index].Initialize(InBuffer, NumBytes, InStartSample, Format)
256 Иначе
259   Объявляет — static const int32 NumPacketsDroppedPerLog = 128;
260   Объявляет — static int32 PacketDropCounter = 0;
262   Если (PacketDropCounter == 0)
264     Вызывает UE_LOGF(LogAudio, Warning, "Voice packet buffer filled to capacity of %d packets; packet dropped.", PacketBuffer.Num())
267   Записывает в PacketDropCounter значение (PacketDropCounter + 1) % NumPacketsDroppedPerLog
269   Завершает вызов без значения
272 Вызывает check(Index != INDEX_NONE)
276 Записывает в PacketBuffer[Index].IndexInPacketBuffer значение Index
277 Объявляет — FSortedVoicePacketNode* PacketNodePtr = &(PacketBuffer[Index]);
279 Ветка препроцессора — #if SCOPELOCK_VOICE_PACKET_BUFFER
280   Объявляет — FScopeLock ScopeLock(&ListHeadCriticalSection);
286 Если (ListHead == nullptr)
288   Записывает в ListHead значение PacketNodePtr
289   Записывает в SampleCounter значение InStartSample
293 Иначе
293   Если (InStartSample < ListHead->StartSample)
295     Записывает в PacketNodePtr->NextPacket значение ListHead
296     Записывает в ListHead значение PacketNodePtr
299   Иначе
301     Объявляет — FSortedVoicePacketNode* CurrentPacket = ListHead;
302     Объявляет — FSortedVoicePacketNode* NextPacket = CurrentPacket->NextPacket;
305     Цикл с условием — while (NextPacket != nullptr)
307       Если (NextPacket->StartSample > InStartSample)
310         Записывает в CurrentPacket->NextPacket значение PacketNodePtr
311         Записывает в CurrentPacket->NextPacket->NextPacket значение NextPacket
312         Завершает вызов без значения
314       Иначе
317         Записывает в CurrentPacket значение NextPacket
318         Записывает в NextPacket значение NextPacket->NextPacket
324     Записывает в CurrentPacket->NextPacket значение PacketNodePtr
327 Вызывает NumBufferedSamples.Add(NumBytes / SizeOfSample(Format))
329 Ветка препроцессора — #if DEBUG_SORTING
330   Вызывает UE_LOGF(LogAudio, Log, "Packet sort order: ")
331   Объявляет — FSortedVoicePacketNode* PacketPtr = ListHead;
332   Объявляет — int32 LoggedPatcketIndex = 0;
333   Объявляет — uint64 CachedSampleStart = 0;
334   Цикл с условием — while (PacketPtr != nullptr)
336     Вызывает UE_LOGF(LogAudio, Log, "    Packet %d: Sample Start %d", ++LoggedPatcketIndex, PacketPtr->StartSample)
337     Вызывает check(PacketPtr->StartSample > CachedSampleStart)
338     Записывает в CachedSampleStart значение PacketPtr->StartSample
339     Записывает в PacketPtr значение PacketPtr->NextPacket
341   Если (LoggedPatcketIndex > 6)
344     Вызывает UE_LOGF(LogAudio, Log, "Several Packets buffered.")
346   Вызывает UE_LOGF(LogAudio, Log, "End of packet list.")
```

<a id="sym-560082"></a>

## FVoicePacketImpl::FVoicePacketImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoicePacketImpl.cpp, строка 7 · function

```
FVoicePacketImpl::FVoicePacketImpl(const FVoicePacketImpl & Other)
```

AST · строки 7–19

```
7 Инициализирует — : FVoicePacket(Other)
10 Записывает в Sender значение Other.Sender
11 Записывает в Length значение Other.Length
12 Записывает в SampleCount значение Other.SampleCount
13 Записывает в MicrophoneAmplitude значение Other.MicrophoneAmplitude
16 Вызывает Buffer.Empty(Other.Length)
17 Вызывает Buffer.AddUninitialized(Other.Length)
18 Вызывает FMemory::Memcpy(Buffer.GetData(), Other.Buffer.GetData(), Other.Length)
```

<a id="sym-560083"></a>

## FVoicePacketImpl::GetTotalPacketSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoicePacketImpl.cpp, строка 21 · function

```
uint16 FVoicePacketImpl::GetTotalPacketSize()
```

AST · строки 21–28

```
23 Ветка препроцессора — #if DEBUG_VOICE_PACKET_ENCODING
24   Возвращает Sender->GetSize() + sizeof(Length) + Length + sizeof(uint32)
25   Ветка препроцессора — #else
26     Возвращает Sender->GetSize() + sizeof(Length) + Length
```

<a id="sym-560084"></a>

## FVoicePacketImpl::GetBufferSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoicePacketImpl.cpp, строка 30 · function

```
uint16 FVoicePacketImpl::GetBufferSize()
```

AST · строки 30–33

```
32 Возвращает Length
```

<a id="sym-560085"></a>

## FVoicePacketImpl::GetSender

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoicePacketImpl.cpp, строка 35 · function

```
FUniqueNetIdPtr FVoicePacketImpl::GetSender()
```

AST · строки 35–38

```
37 Возвращает Sender
```

<a id="sym-560086"></a>

## FVoicePacketImpl::Serialize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoicePacketImpl.cpp, строка 40 · function

```
void FVoicePacketImpl::Serialize(class FArchive & Ar)
```

AST · строки 40–103

```
43 Если (Ar.IsLoading())
45   Объявляет — FString SenderStr;
46   Операция — Ar << SenderStr
48   Операция — Ar << MicrophoneAmplitude
51   Объявляет — IOnlineSubsystem* OnlineSub = IOnlineSubsystem::Get();
52   Объявляет — IOnlineIdentityPtr IdentityInt = OnlineSub->GetIdentityInterface();
53   Если (IdentityInt.IsValid())
55     Записывает в Sender значение IdentityInt->CreateUniquePlayerId(SenderStr)
58   Операция — Ar << Length
59   Операция — Ar << SampleCount
63   Если (Length <= UVOIPStatics::GetMaxVoiceDataSize())
65     Вызывает Buffer.Empty(Length)
66     Вызывает Buffer.AddUninitialized(Length)
67     Вызывает Ar.Serialize(Buffer.GetData(), Length)
69     Ветка препроцессора — #if DEBUG_VOICE_PACKET_ENCODING
70       Объявляет — uint32 CRC = 0;
71       Операция — Ar << CRC
72       Если (CRC != FCrc::MemCrc32(Buffer.GetData(), Length))
74         Вызывает UE_LOGF(LogVoice, Warning, "CRC Mismatch in voice packet")
75         Записывает в Length значение 0
79   Иначе
81     Записывает в Length значение 0
84 Иначе
86   Вызывает check(Sender.IsValid())
87   Объявляет — FString SenderStr = Sender->ToString();
88   Операция — Ar << SenderStr
90   Операция — Ar << MicrophoneAmplitude
92   Операция — Ar << Length
93   Операция — Ar << SampleCount
96   Вызывает Ar.Serialize(Buffer.GetData(), Length)
98   Ветка препроцессора — #if DEBUG_VOICE_PACKET_ENCODING
99     Объявляет — uint32 CRC = FCrc::MemCrc32(Buffer.GetData(), Length);
100     Операция — Ar << CRC
```

<a id="sym-560087"></a>

## FVoicePacketImpl::ResetData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoicePacketImpl.cpp, строка 105 · function

```
void FVoicePacketImpl::ResetData()
```

AST · строки 105–109

```
107 Записывает в Length значение 0
108 Записывает в MicrophoneAmplitude значение 0
```

<a id="sym-560088"></a>

## UVoipListenerSynthComponent::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 53 · function

```
bool UVoipListenerSynthComponent::Init(int32 & SampleRate)
```

AST · строки 53–64

```
55 Записывает в NumChannels значение UVOIPStatics::GetVoiceNumChannels()
56 Записывает в SampleRate значение UVOIPStatics::GetVoiceSampleRate()
57 Записывает в MySampleRate значение float(SampleRate)
59 Ветка препроцессора — #if DEBUG_BUFFERING
60   Записывает в FMToneGenerator значение FDebugFMTone(MySampleRate, 660.0, 0.2, 0.8, 4.0)
63 Возвращает true
```

<a id="sym-560089"></a>

## UVoipListenerSynthComponent::OnGenerateAudio

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 66 · function

```
int32 UVoipListenerSynthComponent::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 66–104

```
68 Если (PreDelaySampleCounter > 0)
71   Обновляет PreDelaySampleCounter операцией -= с NumSamples
73 Иначе
73   Если (PacketBuffer.IsValid())
75     Объявляет — FScopeLock ScopeLock(&PacketBufferCriticalSection);
77     Если (ShouldResyncCVar)
79       Вызывает ForceResync()
82     Вызывает PacketBuffer->PopAudio(OutAudio, NumSamples)
85 Ветка препроцессора — #if DEBUG_NOISE
86   Цикл — for (int32 Index = 0; Index < NumSamples; Index++)
88     Записывает в OutAudio[Index] значение 0.5 * OutAudio[Index] + 0.5 * FMath::FRand()
93 Если (ExternalSend.IsOutputStillActive())
95   Вызывает ExternalSend.PushAudio(OutAudio, NumSamples)
98 Если (MuteAudioEngineOutputCVar)
100   Вызывает FMemory::Memzero(OutAudio, NumSamples * sizeof(float))
103 Возвращает NumSamples
```

<a id="sym-560090"></a>

## UVoipListenerSynthComponent::~UVoipListenerSynthComponent

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 106 · function

```
UVoipListenerSynthComponent::~UVoipListenerSynthComponent()
```

Передаёт управление ClosePacketStream без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает ClosePacketStream()
```

<a id="sym-560091"></a>

## UVoipListenerSynthComponent::OpenPacketStream

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 111 · function

```
void UVoipListenerSynthComponent::OpenPacketStream(uint64 BeginningSampleCount,int32 BufferSize,float JitterDelay)
```

AST · строки 111–118

```
113 Вызывает ClosePacketStream()
114 Вызывает PacketBuffer.Reset(new FVoicePacketBuffer(BufferSize, int32(NumSecondsUntilIdling * MySampleRate), BeginningSampleCount))
116 Записывает в JitterDelayInSeconds значение JitterDelay
117 Записывает в PreDelaySampleCounter значение int32(JitterDelay * MySampleRate)
```

<a id="sym-560092"></a>

## UVoipListenerSynthComponent::ClosePacketStream

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 120 · function

```
void UVoipListenerSynthComponent::ClosePacketStream()
```

AST · строки 120–124

```
122 Объявляет — FScopeLock ScopeLock(&PacketBufferCriticalSection);
123 Вызывает PacketBuffer.Reset()
```

<a id="sym-560093"></a>

## UVoipListenerSynthComponent::ResetBuffer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 126 · function

```
void UVoipListenerSynthComponent::ResetBuffer(int32 InStartSample,float JitterDelay)
```

AST · строки 126–133

```
128 Если (PacketBuffer.IsValid())
130   Вызывает PacketBuffer->Reset(InStartSample)
131   Записывает в PreDelaySampleCounter значение int32(JitterDelay * MySampleRate)
```

<a id="sym-560094"></a>

## UVoipListenerSynthComponent::SubmitPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 135 · function

```
void UVoipListenerSynthComponent::SubmitPacket(void * InBuffer,int32 NumBytes,int64 InStartSample,EVoipStreamDataFormat DataFormat)
```

AST · строки 135–153

```
137 Если (PacketBuffer.IsValid())
139   Ветка препроцессора — #if DEBUG_BUFFERING
140     Вызывает FMToneGenerator.Generate(DebugBuffer, NumBytes / sizeof(int16))
141     Обновляет StartingSample операцией += с NumBytes / sizeof(int16)
142     Вызывает PacketBuffer->PushPacket(DebugBuffer, NumBytes, StartingSample, DataFormat)
143     Ветка препроцессора — #else
144       Объявляет — static int64 StartSample = 0;
145       Обновляет StartSample операцией += с NumBytes / sizeof(int16)
146       Вызывает PacketBuffer->PushPacket(InBuffer, NumBytes, StartSample, DataFormat)
149 Иначе
151   Вызывает UE_LOGF(LogTemp, Error, "SubmitPacket called before OpenPacketStream was.")
```

<a id="sym-560095"></a>

## UVoipListenerSynthComponent::ConnectToSplitter

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 155 · function

```
void UVoipListenerSynthComponent::ConnectToSplitter(Audio::FPatchMixerSplitter & InSplitter)
```

AST · строки 155–158

```
157 Записывает в ExternalSend значение InSplitter.AddNewInput(DefaultPatchBufferSizeCVar, DefaultPatchGainCVar)
```

<a id="sym-560096"></a>

## UVoipListenerSynthComponent::IsIdling

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 160 · function

```
bool UVoipListenerSynthComponent::IsIdling()
```

AST · строки 160–170

```
162 Если (PacketBuffer.IsValid())
164   Возвращает PacketBuffer->IsIdle()
166 Иначе
168   Возвращает true
```

<a id="sym-560097"></a>

## UVoipListenerSynthComponent::GetSampleCounter

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 172 · function

```
uint64 UVoipListenerSynthComponent::GetSampleCounter()
```

AST · строки 172–182

```
174 Если (PacketBuffer.IsValid())
176   Возвращает PacketBuffer->GetCurrentSample()
178 Иначе
180   Возвращает 0
```

<a id="sym-560098"></a>

## UVoipListenerSynthComponent::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 185 · function

```
void UVoipListenerSynthComponent::BeginDestroy()
```

AST · строки 185–190

```
187 Вызывает Super::BeginDestroy()
189 Вызывает ClosePacketStream()
```

<a id="sym-560099"></a>

## UVoipListenerSynthComponent::ForceResync

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 192 · function

```
void UVoipListenerSynthComponent::ForceResync()
```

AST · строки 192–206

```
194 Вызывает check(PacketBuffer.IsValid())
196 Объявляет — const int32 TargetLatencyInSamples = FMath::FloorToInt(JitterDelayInSeconds * NumChannels * MySampleRate);
197 Объявляет — const int32 CurrentLatencyInSamples = PacketBuffer->GetNumBufferedSamples();
198 Объявляет — const int32 ResyncThresholdInSamples = FMath::FloorToInt(ResyncThresholdCVar * NumChannels * MySampleRate);
200 Объявляет — int32 AmountToSkip = CurrentLatencyInSamples - TargetLatencyInSamples;
202 Если (AmountToSkip > ResyncThresholdInSamples)
204   Вызывает PacketBuffer->DropOldestAudio(AmountToSkip)
```

<a id="sym-560100"></a>

## FDebugFMTone::FDebugFMTone

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 209 · function

```
FDebugFMTone::FDebugFMTone(float InSampleRate,float InCarrierFreq,float InModFreq,float InCarrierAmp,float InModAmp)
```

AST · строки 209–216

```
210 Инициализирует — : SampleRate(InSampleRate) , CarrierFreq(InCarrierFreq) , CarrierAmp(InCarrierAmp) , ModFreq(InModFreq) , ModAmp(InModAmp)
215 Пустое тело функции.
```

<a id="sym-560101"></a>

## FDebugFMTone::Generate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Private/VoipListenerSynthComponent.cpp, строка 218 · function

```
void FDebugFMTone::Generate(int16 * BufferPtr,int32 NumSamples)
```

AST · строки 218–226

```
220 Цикл — for (int32 Index = 0; Index < NumSamples; Index++)
222   Объявляет — float OutSample = CarrierAmp * FMath::Sin(2 * PI * (CarrierFreq + ModAmp * FMath::Sin(2 * PI * ModFreq * n / SampleRate)) * n / SampleRate);
223   Записывает в BufferPtr[Index] значение (int16)(OutSample * 32767.0f)
224   Операция — n++
```

<a id="sym-560102"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnExternalUIChange,bool)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExternalUIChange,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-560103"></a>

## UE::Online::IOnlineServicesEngineUtils::IOnlineServicesEngineUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 24 · function

```
UE::Online::IOnlineServicesEngineUtils::IOnlineServicesEngineUtils()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-560104"></a>

## UE::Online::IOnlineServicesEngineUtils::~IOnlineServicesEngineUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 27 · prototype

```
UE::Online::IOnlineServicesEngineUtils::~IOnlineServicesEngineUtils()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-560105"></a>

## UE::Online::IOnlineServicesEngineUtils::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 35 · prototype

```
FName UE::Online::IOnlineServicesEngineUtils::GetOnlineIdentifier(const FWorldContext & WorldContext) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560106"></a>

## UE::Online::IOnlineServicesEngineUtils::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 43 · prototype

```
FName UE::Online::IOnlineServicesEngineUtils::GetOnlineIdentifier(const UWorld * World) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560107"></a>

## UE::Online::IOnlineServicesEngineUtils::SetEngineExternalUIBinding

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 51 · prototype

```
void UE::Online::IOnlineServicesEngineUtils::SetEngineExternalUIBinding(const FOnExternalUIChangeDelegate & OnExternalUIChangeDelegate)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560108"></a>

## UE::Online::IOnlineServicesEngineUtils::SupportsOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 59 · prototype

```
bool UE::Online::IOnlineServicesEngineUtils::SupportsOnlinePIE() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560109"></a>

## UE::Online::IOnlineServicesEngineUtils::SetShouldTryOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 61 · prototype

```
void UE::Online::IOnlineServicesEngineUtils::SetShouldTryOnlinePIE(bool bShouldTry)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560110"></a>

## UE::Online::IOnlineServicesEngineUtils::IsOnlinePIEEnabled

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 63 · prototype

```
bool UE::Online::IOnlineServicesEngineUtils::IsOnlinePIEEnabled() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560111"></a>

## UE::Online::IOnlineServicesEngineUtils::GetNumPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 65 · prototype

```
int32 UE::Online::IOnlineServicesEngineUtils::GetNumPIELogins() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560112"></a>

## UE::Online::IOnlineServicesEngineUtils::GetPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 67 · prototype

```
void UE::Online::IOnlineServicesEngineUtils::GetPIELogins(TArray<FAuthLogin::Params> & Logins) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560113"></a>

## UE::Online::GetServicesEngineUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 72 · prototype

```
IOnlineServicesEngineUtils * UE::Online::GetServicesEngineUtils()
```

[Разбор связанной реализации](symbols-0559.md#sym-558942)

Комментарий исходника

```
@return the single instance of the online services utils interface
```

<a id="sym-560114"></a>

## UE::Online::GetServicesInstanceName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 74 · function

```
FName UE::Online::GetServicesInstanceName(const UWorld * World)
```

AST · строки 74–86

```
76 Объявляет — FName Identifier;
77 Ветка препроцессора — #if UE_EDITOR // at present, multiple worlds are only possible in the editor
78   Если (World != nullptr)
80     Объявляет — IOnlineServicesEngineUtils* Utils = GetServicesEngineUtils();
81     Вызывает check(Utils)
82     Записывает в Identifier значение Utils->GetOnlineIdentifier(World)
85 Возвращает Identifier
```

<a id="sym-560115"></a>

## UE::Online::GetServices

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Online/OnlineServicesEngineUtils.h, строка 88 · function

```
IOnlineServicesPtr UE::Online::GetServices(const UWorld * World,EOnlineServices OnlineServices=EOnlineServices::Default)
```

AST · строки 88–91

```
90 Возвращает GetServices(OnlineServices, GetServicesInstanceName(World))
```

<a id="sym-560116"></a>

## FOnlineAccountStoredCredentials::IsValid

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineAccountStoredCredentials.h, строка 34 · function

```
bool FOnlineAccountStoredCredentials::IsValid() const
```

AST · строки 34–37

```
36 Возвращает !Id.IsEmpty() && !Token.IsEmpty() && !Type.IsEmpty()
```

<a id="sym-560117"></a>

## FOnlineAccountStoredCredentials::Encrypt

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineAccountStoredCredentials.h, строка 42 · prototype

```
void FOnlineAccountStoredCredentials::Encrypt()
```

[Разбор связанной реализации](symbols-0559.md#sym-558834)

Комментарий исходника

```
Encrypt the Token field into the TokenBytes field
```

<a id="sym-560118"></a>

## FOnlineAccountStoredCredentials::Decrypt

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineAccountStoredCredentials.h, строка 47 · prototype

```
void FOnlineAccountStoredCredentials::Decrypt()
```

[Разбор связанной реализации](symbols-0559.md#sym-558835)

Комментарий исходника

```
Decrypt the TokenBytes field into the Token field
```

<a id="sym-560119"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBeacon,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-560120"></a>

## LexToString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 40 · function

```
const TCHAR * LexToString(EBeaconFailureReason Value)
```

AST · строки 40–61

```
42 Выбор ветви — switch (Value)
44   Ветка EBeaconFailureReason::Unknown
45     Возвращает TEXT("Unknown")
46   Ветка EBeaconFailureReason::TransportError
47     Возвращает TEXT("TransportError")
48   Ветка EBeaconFailureReason::VersionMismatch
49     Возвращает TEXT("VersionMismatch")
50   Ветка EBeaconFailureReason::InitFailure
51     Возвращает TEXT("FailedToInitBeacon")
52   Ветка EBeaconFailureReason::EncryptionFailure
53     Возвращает TEXT("EncryptionFailure")
54   Ветка EBeaconFailureReason::ApplicationError
55     Возвращает TEXT("ApplicationError")
56   Ветка EBeaconFailureReason::TimeOut
57     Возвращает TEXT("TimeOut")
58   Ветка default
59     Возвращает TEXT("Unknown")
```

<a id="sym-560121"></a>

## AOnlineBeacon::OnActorChannelOpen

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 72 · prototype

```
void AOnlineBeacon::OnActorChannelOpen(FInBunch & InBunch,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558647)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-560122"></a>

## AOnlineBeacon::IsRelevancyOwnerFor

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 73 · prototype

```
bool AOnlineBeacon::IsRelevancyOwnerFor(const AActor * ReplicatedActor,const AActor * ActorOwner,const AActor * ConnectionActor) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558648)

<a id="sym-560123"></a>

## AOnlineBeacon::IsNetRelevantFor

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 74 · prototype

```
bool AOnlineBeacon::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

[Разбор связанной реализации](symbols-0559.md#sym-558649)

<a id="sym-560124"></a>

## AOnlineBeacon::GetNetOwner

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 75 · function

```
const AActor * AOnlineBeacon::GetNetOwner() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 75–75

```
75 Возвращает nullptr
```

<a id="sym-560125"></a>

## AOnlineBeacon::GetNetConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 76 · function

```
UNetConnection * AOnlineBeacon::GetNetConnection() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 76–76

```
76 Возвращает nullptr
```

<a id="sym-560126"></a>

## AOnlineBeacon::IsLevelBoundsRelevant

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 77 · function

```
bool AOnlineBeacon::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-560127"></a>

## AOnlineBeacon::EndPlay

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 78 · prototype

```
void AOnlineBeacon::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0559.md#sym-558640)

<a id="sym-560128"></a>

## AOnlineBeacon::NotifyAcceptingConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 82 · prototype

```
EAcceptConnection::Type AOnlineBeacon::NotifyAcceptingConnection()
```

[Разбор связанной реализации](symbols-0559.md#sym-558650)

Комментарий исходника

```
~ Begin FNetworkNotify Interface
```

<a id="sym-560129"></a>

## AOnlineBeacon::NotifyAcceptedConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 83 · prototype

```
void AOnlineBeacon::NotifyAcceptedConnection(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558651)

<a id="sym-560130"></a>

## AOnlineBeacon::NotifyAcceptingChannel

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 84 · prototype

```
bool AOnlineBeacon::NotifyAcceptingChannel(UChannel * Channel)
```

[Разбор связанной реализации](symbols-0559.md#sym-558652)

<a id="sym-560131"></a>

## AOnlineBeacon::NotifyControlMessage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 85 · prototype

```
void AOnlineBeacon::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-0559.md#sym-558653)

<a id="sym-560132"></a>

## AOnlineBeacon::GetBeaconState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 93 · function

```
EBeaconState::Type AOnlineBeacon::GetBeaconState() const
```

AST · строки 93–93

```
93 Возвращает BeaconState
```

<a id="sym-560133"></a>

## AOnlineBeacon::HandleNetworkFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 103 · prototype

```
void AOnlineBeacon::HandleNetworkFailure(UWorld * World,UNetDriver * NetDriver,ENetworkFailure::Type FailureType,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-0559.md#sym-558644)

Комментарий исходника

```
Notification of network error messages, allows a beacon to handle the failure

@param	World associated with failure
@param	NetDriver associated with failure
@param	FailureType	the type of error
@param	ErrorString	additional string detailing the error
```

<a id="sym-560134"></a>

## AOnlineBeacon::PauseBeaconRequests

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 110 · function

```
void AOnlineBeacon::PauseBeaconRequests(bool bPause)
```

AST · строки 110–131

```
112 Если (!NetDriver)
114   Завершает вызов без значения
117 Если (bPause)
119   Вызывает UE_LOGF(LogBeacon, Verbose, "All Beacon Requests Paused.")
120   Вызывает NetDriver->SetWorld(nullptr)
121   Записывает в NetDriver->Notify значение this
122   Записывает в BeaconState значение EBeaconState::DenyRequests
124 Иначе
126   Вызывает UE_LOGF(LogBeacon, Verbose, "All Beacon Requests Resumed.")
127   Вызывает NetDriver->SetWorld(GetWorld())
128   Записывает в NetDriver->Notify значение this
129   Записывает в BeaconState значение EBeaconState::AllowRequests
```

<a id="sym-560135"></a>

## AOnlineBeacon::DestroyBeacon

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 134 · prototype

```
void AOnlineBeacon::DestroyBeacon()
```

[Разбор связанной реализации](symbols-0559.md#sym-558642)

Комментарий исходника

```
Beacon cleanup and net driver destruction
```

<a id="sym-560136"></a>

## AOnlineBeacon::CleanupNetDriver

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 138 · prototype

```
void AOnlineBeacon::CleanupNetDriver()
```

[Разбор связанной реализации](symbols-0559.md#sym-558643)

<a id="sym-560137"></a>

## AOnlineBeacon::InitBase

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 160 · prototype

```
bool AOnlineBeacon::InitBase()
```

[Разбор связанной реализации](symbols-0559.md#sym-558639)

Комментарий исходника

```
Common initialization for all beacon types
```

<a id="sym-560138"></a>

## AOnlineBeacon::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 164 · prototype

```
void AOnlineBeacon::OnFailure()
```

[Разбор связанной реализации](symbols-0559.md#sym-558645)

Комментарий исходника

```
Notification that failure needs to be handled
```

<a id="sym-560139"></a>

## AOnlineBeacon::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 166 · prototype

```
void AOnlineBeacon::OnFailure(EBeaconFailureReason Reason,FStringView ErrorMessage)
```

[Разбор связанной реализации](symbols-0559.md#sym-558646)

<a id="sym-560140"></a>

## AOnlineBeacon::HasNetOwner

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeacon.h, строка 169 · prototype

```
bool AOnlineBeacon::HasNetOwner() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558641)

Комментарий исходника

```
overridden to return that player controllers are capable of RPCs
```

<a id="sym-560141"></a>

## DECLARE_DELEGATE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 42 · prototype

```
DECLARE_DELEGATE(FOnHostConnectionFailure)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHostConnectionFailure). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-560142"></a>

## AOnlineBeaconClient::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 57 · prototype

```
UE_API void AOnlineBeaconClient::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0559.md#sym-558669)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-560143"></a>

## AOnlineBeaconClient::UseShortConnectTimeout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 58 · prototype

```
UE_API bool AOnlineBeaconClient::UseShortConnectTimeout() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558674)

<a id="sym-560144"></a>

## AOnlineBeaconClient::OnNetCleanup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 59 · prototype

```
UE_API void AOnlineBeaconClient::OnNetCleanup(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558676)

<a id="sym-560145"></a>

## AOnlineBeaconClient::GetNetOwner

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 60 · prototype

```
UE_API const AActor * AOnlineBeaconClient::GetNetOwner() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558658)

<a id="sym-560146"></a>

## AOnlineBeaconClient::GetNetConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 61 · prototype

```
UE_API UNetConnection * AOnlineBeaconClient::GetNetConnection() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558659)

<a id="sym-560147"></a>

## AOnlineBeaconClient::DestroyNetworkActorHandled

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 62 · prototype

```
UE_API bool AOnlineBeaconClient::DestroyNetworkActorHandled()
```

[Разбор связанной реализации](symbols-0559.md#sym-558660)

<a id="sym-560148"></a>

## AOnlineBeaconClient::NotifyControlMessage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 66 · prototype

```
UE_API void AOnlineBeaconClient::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-0559.md#sym-558677)

Комментарий исходника

```
~ Begin FNetworkNotify Interface
```

<a id="sym-560149"></a>

## AOnlineBeaconClient::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 70 · prototype

```
UE_API void AOnlineBeaconClient::OnFailure()
```

[Разбор связанной реализации](symbols-0559.md#sym-558672)

Комментарий исходника

```
~ Begin OnlineBeacon Interface
```

<a id="sym-560150"></a>

## AOnlineBeaconClient::DestroyBeacon

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 71 · prototype

```
UE_API void AOnlineBeaconClient::DestroyBeacon()
```

[Разбор связанной реализации](symbols-0559.md#sym-558675)

<a id="sym-560151"></a>

## AOnlineBeaconClient::InitClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 82 · prototype

```
UE_API bool AOnlineBeaconClient::InitClient(const FOnlineBeaconClientInitParams & Params)
```

[Разбор связанной реализации](symbols-0559.md#sym-558667)

Комментарий исходника

```
Initialize the client beacon with connection endpoint
Creates the net driver and attempts to connect with the destination

@param Params Parameters used for initialization of the client.

@return true if connection is being attempted, false otherwise
```

<a id="sym-560152"></a>

## AOnlineBeaconClient::InitClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 92 · prototype

```
UE_API bool AOnlineBeaconClient::InitClient(FURL & URL)
```

[Разбор связанной реализации](symbols-0559.md#sym-558668)

Комментарий исходника

```
Initialize the client beacon with connection endpoint
Creates the net driver and attempts to connect with the destination

@param URL destination

@return true if connection is being attempted, false otherwise
```

<a id="sym-560153"></a>

## AOnlineBeaconClient::SetEncryptionData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 99 · prototype

```
UE_API void AOnlineBeaconClient::SetEncryptionData(const FEncryptionData & InEncryptionData)
```

[Разбор связанной реализации](symbols-0559.md#sym-558670)

Комментарий исходника

```
Sets the encryption data that will be used for server connections.

@param InEncryptionData the encryption data to use, including key and identifier
```

<a id="sym-560154"></a>

## AOnlineBeaconClient::SendInitialJoin

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 104 · prototype

```
UE_API void AOnlineBeaconClient::SendInitialJoin()
```

[Разбор связанной реализации](symbols-0559.md#sym-558671)

Комментарий исходника

```
Send the packet for triggering the initial join
```

<a id="sym-560155"></a>

## AOnlineBeaconClient::GetBeaconType

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 111 · prototype

```
UE_API FString AOnlineBeaconClient::GetBeaconType() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558655)

Комментарий исходника

```
Each beacon must have a unique type identifier

@return string representing the type of beacon
```

<a id="sym-560156"></a>

## AOnlineBeaconClient::OnConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 116 · function

```
void AOnlineBeaconClient::OnConnected()
```

Границы Ctags · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-560157"></a>

## AOnlineBeaconClient::OnHostConnectionFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 121 · function

```
FOnHostConnectionFailure & AOnlineBeaconClient::OnHostConnectionFailure()
```

Границы Ctags · строки 121–121

```
121 Возвращает HostConnectionFailure
```

<a id="sym-560158"></a>

## AOnlineBeaconClient::SetConnectionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 129 · prototype

```
UE_API void AOnlineBeaconClient::SetConnectionState(EBeaconConnectionState NewConnectionState)
```

[Разбор связанной реализации](symbols-0559.md#sym-558663)

Комментарий исходника

```
Set the connection state
Higher level than the net connection because of the handshaking of the actors

@return connection state of the beacon
```

<a id="sym-560159"></a>

## AOnlineBeaconClient::GetUniqueId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 136 · prototype

```
UE_API const FUniqueNetIdRepl & AOnlineBeaconClient::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558661)

Комментарий исходника

```
Get the unique id of the user on this connection (server side only)

@return unique id of the user on this connection
```

<a id="sym-560160"></a>

## AOnlineBeaconClient::GetLoginOptions

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 145 · prototype

```
UE_API FString AOnlineBeaconClient::GetLoginOptions(const FUniqueNetIdRepl & PlayerId)
```

[Разбор связанной реализации](symbols-0559.md#sym-558664)

Комментарий исходника

```
Get the login options to send the server during login.
Typically this is expected to be in the format that UGameplayStatics::ParseOption can parse, i.e. Key1=Value1?Key2=Value2?Key3=Value3

@param PlayerId unique id of the user on this connection
@return Login options value to send to server
```

<a id="sym-560161"></a>

## AOnlineBeaconClient::GetConnectionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 153 · prototype

```
UE_API EBeaconConnectionState AOnlineBeaconClient::GetConnectionState() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558662)

Комментарий исходника

```
Get the connection state
Higher level than the net connection because of the handshaking of the actors

@return connection state of the beacon
```

<a id="sym-560162"></a>

## AOnlineBeaconClient::GetBeaconOwner

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 161 · prototype

```
UE_API AOnlineBeaconHostObject * AOnlineBeaconClient::GetBeaconOwner() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558656)

Комментарий исходника

```
Get the owner of this beacon actor, some host that is listening for connections
(server side only, clients have no access)

@return owning host of this actor
```

<a id="sym-560163"></a>

## AOnlineBeaconClient::SetBeaconOwner

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 169 · prototype

```
UE_API void AOnlineBeaconClient::SetBeaconOwner(AOnlineBeaconHostObject * InBeaconOwner)
```

[Разбор связанной реализации](symbols-0559.md#sym-558657)

Комментарий исходника

```
Set the owner of this beacon actor, some host that is listening for connections
(server side only, clients have no access)

@return owning host of this actor
```

<a id="sym-560164"></a>

## AOnlineBeaconClient::SetNetConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 176 · function

```
void AOnlineBeaconClient::SetNetConnection(UNetConnection * NetConnection)
```

Выполняет присваивание BeaconConnection из NetConnection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в BeaconConnection значение NetConnection
```

<a id="sym-560165"></a>

## AOnlineBeaconClient::GetAuthTicketInternal

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 204 · prototype

```
UE_API FString AOnlineBeaconClient::GetAuthTicketInternal(const FUniqueNetIdRepl & PlayerId)
```

[Разбор связанной реализации](symbols-0559.md#sym-558679)

Комментарий исходника

```
Get the auth ticket from OnlineSubsystem for the specified player id
```

<a id="sym-560166"></a>

## AOnlineBeaconClient::FinalizeEncryptedConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 216 · prototype

```
UE_API void AOnlineBeaconClient::FinalizeEncryptedConnection(const FEncryptionKeyResponse & Response,TWeakObjectPtr<UNetConnection> WeakConnection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558680)

Комментарий исходника

```
Setup the connection for encryption with a given key
All future packets are expected to be encrypted

@param Response response from the game containing its encryption key or an error message
@param WeakConnection the connection related to the encryption request
```

<a id="sym-560167"></a>

## AOnlineBeaconClient::ClientOnConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 223 · prototype

```
UE_API void AOnlineBeaconClient::ClientOnConnected()
```

Комментарий исходника

```
Called on the server side to open up the actor channel that will allow RPCs to occur
(DO NOT OVERLOAD, implement OnConnected() instead)
```

<a id="sym-560168"></a>

## ToString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconClient.h, строка 229 · function

```
const TCHAR * ToString(EBeaconConnectionState Value)
```

AST · строки 229–251

```
231 Выбор ветви — switch (Value)
233   Ветка EBeaconConnectionState::Invalid
235     Возвращает TEXT("Invalid")
237   Ветка EBeaconConnectionState::Closed
239     Возвращает TEXT("Closed")
241   Ветка EBeaconConnectionState::Pending
243     Возвращает TEXT("Pending")
245   Ветка EBeaconConnectionState::Open
247     Возвращает TEXT("Open")
250 Возвращает TEXT("")
```

<a id="sym-560169"></a>

## AOnlineBeaconHost::OnNetCleanup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 47 · prototype

```
UE_API void AOnlineBeaconHost::OnNetCleanup(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558682)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-560170"></a>

## AOnlineBeaconHost::HandleNetworkFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 51 · prototype

```
UE_API void AOnlineBeaconHost::HandleNetworkFailure(UWorld * World,UNetDriver * NetDriver,ENetworkFailure::Type FailureType,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-0559.md#sym-558686)

Комментарий исходника

```
~ Begin OnlineBeacon Interface
```

<a id="sym-560171"></a>

## AOnlineBeaconHost::NotifyControlMessage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 55 · prototype

```
UE_API void AOnlineBeaconHost::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-0559.md#sym-558687)

Комментарий исходника

```
~ Begin FNetworkNotify Interface
```

<a id="sym-560172"></a>

## AOnlineBeaconHost::InitHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 64 · prototype

```
UE_API bool AOnlineBeaconHost::InitHost()
```

[Разбор связанной реализации](symbols-0559.md#sym-558685)

Комментарий исходника

```
Initialize the host beacon on a specified port
Creates the net driver and begins listening for connections

@return true if host was setup correctly, false otherwise
```

<a id="sym-560173"></a>

## AOnlineBeaconHost::GetListenPort

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 71 · function

```
int32 AOnlineBeaconHost::GetListenPort()
```

AST · строки 71–71

```
71 Возвращает ListenPort
```

<a id="sym-560174"></a>

## AOnlineBeaconHost::RegisterHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 78 · prototype

```
UE_API void AOnlineBeaconHost::RegisterHost(AOnlineBeaconHostObject * NewHostObject)
```

[Разбор связанной реализации](symbols-0559.md#sym-558703)

Комментарий исходника

```
Register a beacon host and its client actor factory

@param NewHostObject new
```

<a id="sym-560175"></a>

## AOnlineBeaconHost::UnregisterHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 85 · prototype

```
UE_API void AOnlineBeaconHost::UnregisterHost(const FString & BeaconType)
```

[Разбор связанной реализации](symbols-0559.md#sym-558704)

Комментарий исходника

```
Unregister a beacon host, making future connections of a given type unresponsive

@param BeaconType type of beacon host to unregister
```

<a id="sym-560176"></a>

## AOnlineBeaconHost::GetHost

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 94 · prototype

```
UE_API AOnlineBeaconHostObject * AOnlineBeaconHost::GetHost(const FString & BeaconType)
```

[Разбор связанной реализации](symbols-0559.md#sym-558705)

Комментарий исходника

```
Get the host responsible for a given beacon type

@param BeaconType type of beacon host 

@return BeaconHost for the given type or NULL if that type is not registered
```

<a id="sym-560177"></a>

## AOnlineBeaconHost::DisconnectClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 101 · prototype

```
UE_API void AOnlineBeaconHost::DisconnectClient(AOnlineBeaconClient * ClientActor)
```

[Разбор связанной реализации](symbols-0559.md#sym-558694)

Комментарий исходника

```
Disconnect a given client from the host

@param ClientActor the beacon client to disconnect
```

<a id="sym-560178"></a>

## AOnlineBeaconHost::GetClientActor

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 110 · prototype

```
UE_API AOnlineBeaconClient * AOnlineBeaconHost::GetClientActor(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558695)

Комментарий исходника

```
Get a client beacon actor for a given connection

@param Connection connection of interest

@return client beacon actor that owns the connection
```

<a id="sym-560179"></a>

## AOnlineBeaconHost::RemoveClientActor

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 117 · prototype

```
UE_API void AOnlineBeaconHost::RemoveClientActor(AOnlineBeaconClient * ClientActor)
```

[Разбор связанной реализации](symbols-0559.md#sym-558696)

Комментарий исходника

```
Remove a client beacon actor from the list of active connections

@param ClientActor client beacon actor to remove
```

<a id="sym-560180"></a>

## AOnlineBeaconHost::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 132 · prototype

```
AOnlineBeaconHost::DECLARE_DELEGATE_OneParam(FOnAuthenticationVerificationCompleteDelegate,const FOnlineError &)
```

Явное объявление · строки 132–132

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAuthenticationVerificationCompleteDelegate,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-560181"></a>

## AOnlineBeaconHost::StartVerifyAuthentication

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 143 · prototype

```
UE_API bool AOnlineBeaconHost::StartVerifyAuthentication(const FUniqueNetId & PlayerId,const FString & LoginOptions,const FString & AuthenticationToken,const FOnAuthenticationVerificationCompleteDelegate & OnComplete)
```

[Разбор связанной реализации](symbols-0559.md#sym-558697)

Комментарий исходника

```
Start verifying an authentication token for a connection.
OnAuthenticationVerificationComplete must be called to complete authentication verification.

@param PlayerId net id of player to authenticate.
@Param LoginOptions all options passed as part of the Login request.
@param AuthenticationToken token to use for verification.
@Param OnComplete delegate to call once the request for authentication has completed
```

<a id="sym-560182"></a>

## AOnlineBeaconHost::VerifyJoinForBeaconType

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 151 · prototype

```
UE_API bool AOnlineBeaconHost::VerifyJoinForBeaconType(const FUniqueNetId & PlayerId,const FString & BeaconType)
```

[Разбор связанной реализации](symbols-0559.md#sym-558698)

Комментарий исходника

```
Verify user authentication once the beacon type is known.

@param PlayerId net id of player to authenticate.
@Param BeaconType type of beacon to verify the authentication for.
```

<a id="sym-560183"></a>

## AOnlineBeaconHost::OnAuthenticationVerificationComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 160 · prototype

```
UE_API void AOnlineBeaconHost::OnAuthenticationVerificationComplete(UNetConnection * Connection,const FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0559.md#sym-558699)

Комментарий исходника

```
Event which must be signaled to complete an authentication verification request.

@param NetConnection network connection associated with the authentication challenge.
@param Error result of the operation.
```

<a id="sym-560184"></a>

## AOnlineBeaconHost::GetDebugName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 163 · prototype

```
UE_API FString AOnlineBeaconHost::GetDebugName(UNetConnection * Connection=nullptr)
```

[Разбор связанной реализации](symbols-0559.md#sym-558700)

<a id="sym-560185"></a>

## AOnlineBeaconHost::FConnectionState::FConnectionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 169 · function

```
AOnlineBeaconHost::FConnectionState::FConnectionState(const AOnlineBeaconHost & InBeaconHost)
```

AST · строки 169–172

```
169 Инициализирует — : BeaconHost(InBeaconHost)
171 Пустое тело функции.
```

<a id="sym-560186"></a>

## AOnlineBeaconHost::FConnectionState::~FConnectionState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 174 · prototype

```
AOnlineBeaconHost::FConnectionState::~FConnectionState()
```

[Разбор связанной реализации](symbols-0559.md#sym-558691)

<a id="sym-560187"></a>

## AOnlineBeaconHost::OnHelloSequenceComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 194 · prototype

```
UE_API void AOnlineBeaconHost::OnHelloSequenceComplete(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558701)

Комментарий исходника

```
Sends the welcome control message to the client. Used as a delegate if encryption is being negotiated.
```

<a id="sym-560188"></a>

## AOnlineBeaconHost::OnEncryptionResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 195 · prototype

```
UE_API void AOnlineBeaconHost::OnEncryptionResponse(const FEncryptionKeyResponse & Response,TWeakObjectPtr<UNetConnection> WeakConnection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558702)

<a id="sym-560189"></a>

## AOnlineBeaconHost::OnConnectionClosed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 196 · prototype

```
UE_API void AOnlineBeaconHost::OnConnectionClosed(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558683)

<a id="sym-560190"></a>

## AOnlineBeaconHost::HandleControlMessage

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 198 · prototype

```
UE_API bool AOnlineBeaconHost::HandleControlMessage(UNetConnection * Connection,uint8 MessageType,FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-0559.md#sym-558688)

<a id="sym-560191"></a>

## AOnlineBeaconHost::FinishHandshake

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 199 · prototype

```
UE_API void AOnlineBeaconHost::FinishHandshake(UNetConnection * Connection,FString BeaconType)
```

[Разбор связанной реализации](symbols-0559.md#sym-558690)

<a id="sym-560192"></a>

## AOnlineBeaconHost::SendFailurePacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 200 · prototype

```
UE_API void AOnlineBeaconHost::SendFailurePacket(UNetConnection * Connection,FNetCloseResult && CloseReason,const FText & ErrorText)
```

[Разбор связанной реализации](symbols-0559.md#sym-558692)

<a id="sym-560193"></a>

## AOnlineBeaconHost::CloseHandshakeConnection

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 202 · prototype

```
UE_API void AOnlineBeaconHost::CloseHandshakeConnection(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558693)

<a id="sym-560194"></a>

## AOnlineBeaconHost::GetConnectionDataForUniqueNetId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 204 · prototype

```
UE_API bool AOnlineBeaconHost::GetConnectionDataForUniqueNetId(const FUniqueNetId & UniqueNetId,UNetConnection * & OutConnection,FConnectionState * & OutConnectionState)
```

[Разбор связанной реализации](symbols-0559.md#sym-558684)

<a id="sym-560195"></a>

## AOnlineBeaconHost::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 207 · prototype

```
AOnlineBeaconHost::DECLARE_DELEGATE_RetVal_OneParam(AOnlineBeaconClient *,FOnBeaconSpawned,UNetConnection *)
```

Явное объявление · строки 207–207

```
Объявляет одноадресный делегат. Аргументы объявления — (AOnlineBeaconClient *,FOnBeaconSpawned,UNetConnection *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-560196"></a>

## AOnlineBeaconHost::OnBeaconSpawned

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 208 · prototype

```
UE_API FOnBeaconSpawned & AOnlineBeaconHost::OnBeaconSpawned(const FString & BeaconType)
```

[Разбор связанной реализации](symbols-0559.md#sym-558706)

<a id="sym-560197"></a>

## AOnlineBeaconHost::DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 214 · prototype

```
AOnlineBeaconHost::DECLARE_DELEGATE_TwoParams(FOnBeaconConnected,AOnlineBeaconClient *,UNetConnection *)
```

Явное объявление · строки 214–214

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBeaconConnected,AOnlineBeaconClient *,UNetConnection *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-560198"></a>

## AOnlineBeaconHost::OnBeaconConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHost.h, строка 215 · prototype

```
UE_API FOnBeaconConnected & AOnlineBeaconHost::OnBeaconConnected(const FString & BeaconType)
```

[Разбор связанной реализации](symbols-0559.md#sym-558707)

<a id="sym-560199"></a>

## AOnlineBeaconHostObject::GetNetDriverName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHostObject.h, строка 25 · prototype

```
UE_API FName AOnlineBeaconHostObject::GetNetDriverName() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558714)

Комментарий исходника

```
@return the name of the net driver associated with this object
```

<a id="sym-560200"></a>

## AOnlineBeaconHostObject::GetBeaconState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHostObject.h, строка 28 · prototype

```
UE_API EBeaconState::Type AOnlineBeaconHostObject::GetBeaconState() const
```

[Разбор связанной реализации](symbols-0559.md#sym-558715)

Комментарий исходника

```
Get the state of the beacon (accepting/rejecting connections)
```

<a id="sym-560201"></a>

## AOnlineBeaconHostObject::GetBeaconType

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHostObject.h, строка 31 · function

```
const FString & AOnlineBeaconHostObject::GetBeaconType() const
```

Границы Ctags · строки 31–31

```
31 Возвращает BeaconTypeName
```

<a id="sym-560202"></a>

## AOnlineBeaconHostObject::GetClientBeaconActorClass

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHostObject.h, строка 34 · function

```
TSubclassOf<AOnlineBeaconClient> AOnlineBeaconHostObject::GetClientBeaconActorClass() const
```

AST · строки 34–34

```
34 Возвращает ClientBeaconActorClass
```

<a id="sym-560203"></a>

## AOnlineBeaconHostObject::SpawnBeaconActor

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHostObject.h, строка 41 · prototype

```
UE_API AOnlineBeaconClient * AOnlineBeaconHostObject::SpawnBeaconActor(UNetConnection * ClientConnection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558709)

Комментарий исходника

```
Each beacon host must be able to spawn the appropriate client beacon actor to communicate with the initiating client

@return new client beacon actor that this beacon host knows how to communicate with
```

<a id="sym-560204"></a>

## AOnlineBeaconHostObject::OnClientConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHostObject.h, строка 49 · prototype

```
UE_API void AOnlineBeaconHostObject::OnClientConnected(AOnlineBeaconClient * NewClientActor,UNetConnection * ClientConnection)
```

[Разбор связанной реализации](symbols-0559.md#sym-558710)

Комментарий исходника

```
Delegate triggered when a new client connection is made

@param NewClientActor new client beacon actor
@param ClientConnection new connection established
```

<a id="sym-560205"></a>

## AOnlineBeaconHostObject::DisconnectClient

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHostObject.h, строка 56 · prototype

```
UE_API void AOnlineBeaconHostObject::DisconnectClient(AOnlineBeaconClient * ClientActor)
```

[Разбор связанной реализации](symbols-0559.md#sym-558711)

Комментарий исходника

```
Disconnect a given client from the host

@param ClientActor the beacon client to disconnect
```

<a id="sym-560206"></a>

## AOnlineBeaconHostObject::NotifyClientDisconnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHostObject.h, строка 63 · prototype

```
UE_API void AOnlineBeaconHostObject::NotifyClientDisconnected(AOnlineBeaconClient * LeavingClientActor)
```

[Разбор связанной реализации](symbols-0559.md#sym-558712)

Комментарий исходника

```
Notification that a client has been disconnected from the host in some way (timeout, client initiated, etc)

@param LeavingClientActor actor that has disconnected
```

<a id="sym-560207"></a>

## AOnlineBeaconHostObject::Unregister

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHostObject.h, строка 69 · prototype

```
UE_API void AOnlineBeaconHostObject::Unregister()
```

[Разбор связанной реализации](symbols-0559.md#sym-558713)

Комментарий исходника

```
Called when this class is unregistered by the beacon host 
Do any necessary cleanup.
```

<a id="sym-560208"></a>

## AOnlineBeaconHostObject::GetNumClientActors

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconHostObject.h, строка 74 · function

```
int32 AOnlineBeaconHostObject::GetNumClientActors() const
```

Возвращает результат ClientActors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает ClientActors.Num()
```

<a id="sym-560209"></a>

## FPlayerReservation::FPlayerReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineBeaconReservation.h, строка 14 · function

```
GENERATED_USTRUCT_BODY () FPlayerReservation::FPlayerReservation()
```

AST · строки 14–17

```
15 Инициализирует — : bAllowCrossplay(false) , ElapsedTime(0.0f)
17 Пустое тело функции.
```

<a id="sym-560210"></a>

## CreateVoiceAudioComponent

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 24 · prototype

```
UAudioComponent * CreateVoiceAudioComponent(uint32 SampleRate,int32 NumChannels)
```

[Разбор связанной реализации](symbols-0559.md#sym-558998)

Комментарий исходника

```
@return an initialized audio component specifically for use with VoIP
```

<a id="sym-560211"></a>

## CreateVoiceSynthComponent

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 27 · prototype

```
UVoipListenerSynthComponent * CreateVoiceSynthComponent(UWorld * World,uint32 SampleRate)
```

[Разбор связанной реализации](symbols-0559.md#sym-558999)

Комментарий исходника

```
@return an initialized Synth component specifically for use with VoIP
```

<a id="sym-560212"></a>

## ApplyVoiceSettings

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 30 · prototype

```
void ApplyVoiceSettings(UVoipListenerSynthComponent * InSynthComponent,const FVoiceSettings & InSettings)
```

[Разбор связанной реализации](symbols-0559.md#sym-559000)

Комментарий исходника

```
Updates InSynthComponent based on InSettings.
```

<a id="sym-560213"></a>

## GetWorldForOnline

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 33 · prototype

```
UWorld * GetWorldForOnline(FName InstanceName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559001)

Комментарий исходника

```
@return the world associated with a named online subsystem instance
```

<a id="sym-560214"></a>

## GetPortFromNetDriver

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 42 · prototype

```
int32 GetPortFromNetDriver(FName InstanceName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559002)

Комментарий исходника

```
Try to retrieve the active listen port for a server session

@param InstanceName online subsystem instance to query

@return the port number currently associated with the GAME net driver
```

<a id="sym-560215"></a>

## GetClientPeerIp

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 44 · prototype

```
int32 GetClientPeerIp(FName InstanceName,const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0560.md#sym-559003)

<a id="sym-560216"></a>

## GetBaseVoiceChatTeamId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 55 · prototype

```
uint64 GetBaseVoiceChatTeamId(const UWorld * World)
```

[Разбор связанной реализации](symbols-0560.md#sym-559004)

Комментарий исходника

```
Get a 64bit bit base id for a chat room 
<32bit IP Addr> | <EmptySpace> | <24bit ProcessId>

@param World world for context

@return 64bit base id for a voice chat room
```

<a id="sym-560217"></a>

## GetVoiceChatTeamId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 65 · prototype

```
uint64 GetVoiceChatTeamId(uint64 VoiceChatIdBase,uint8 TeamIndex)
```

[Разбор связанной реализации](symbols-0560.md#sym-559005)

Комментарий исходника

```
Get a 64bit bit final id for a chat room 
<32bit IP Addr> | <8bit team index> | <24bit ProcessId>

@param VoiceChatIdBase previously retrieved base id
@param TeamIndex index for a given team needing a voice chat id

@return 64bit id for a voice chat room
```

<a id="sym-560218"></a>

## IOnlineSubsystemUtils::IOnlineSubsystemUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 77 · function

```
IOnlineSubsystemUtils::IOnlineSubsystemUtils()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-560219"></a>

## IOnlineSubsystemUtils::~IOnlineSubsystemUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 81 · prototype

```
IOnlineSubsystemUtils::~IOnlineSubsystemUtils()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-560220"></a>

## IOnlineSubsystemUtils::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 90 · prototype

```
FName IOnlineSubsystemUtils::GetOnlineIdentifier(const FWorldContext & WorldContext,const FName Subsystem=NAME_None) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560221"></a>

## IOnlineSubsystemUtils::GetOnlineIdentifier

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 99 · prototype

```
FName IOnlineSubsystemUtils::GetOnlineIdentifier(const UWorld * World,const FName Subsystem=NAME_None) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560222"></a>

## IOnlineSubsystemUtils::CreateForeignUniqueNetId

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 111 · prototype

```
FUniqueNetIdPtr IOnlineSubsystemUtils::CreateForeignUniqueNetId(const FString & Str,FName Type) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560223"></a>

## IOnlineSubsystemUtils::GetReplicationHashForSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 120 · prototype

```
uint8 IOnlineSubsystemUtils::GetReplicationHashForSubsystem(FName SubsystemName) const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560224"></a>

## IOnlineSubsystemUtils::GetSubsystemFromReplicationHash

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 129 · prototype

```
FName IOnlineSubsystemUtils::GetSubsystemFromReplicationHash(uint8 InHash) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560225"></a>

## IOnlineSubsystemUtils::SetEngineExternalUIBinding

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 137 · prototype

```
void IOnlineSubsystemUtils::SetEngineExternalUIBinding(const FOnExternalUIChangeDelegate & OnExternalUIChangeDelegate)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560226"></a>

## IOnlineSubsystemUtils::SupportsOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 145 · prototype

```
bool IOnlineSubsystemUtils::SupportsOnlinePIE() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560227"></a>

## IOnlineSubsystemUtils::SetShouldTryOnlinePIE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 147 · prototype

```
void IOnlineSubsystemUtils::SetShouldTryOnlinePIE(bool bShouldTry)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560228"></a>

## IOnlineSubsystemUtils::IsOnlinePIEEnabled

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 149 · prototype

```
bool IOnlineSubsystemUtils::IsOnlinePIEEnabled() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560229"></a>

## IOnlineSubsystemUtils::GetNumPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 151 · prototype

```
int32 IOnlineSubsystemUtils::GetNumPIELogins() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560230"></a>

## IOnlineSubsystemUtils::GetPIELogins

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 153 · prototype

```
void IOnlineSubsystemUtils::GetPIELogins(TArray<FOnlineAccountCredentials> & Logins)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560231"></a>

## IOnlineSubsystemUtils::IsOnlinePIEEnabledStatic

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 159 · prototype

```
bool IOnlineSubsystemUtils::IsOnlinePIEEnabledStatic()
```

[Разбор связанной реализации](symbols-0560.md#sym-559051)

Комментарий исходника

```
Static check for whether online PIE is enabled. Safe to call at any point during startup —
uses CDO if UObjectInitialized(), falls back to reading INI + command line auth credentials.
```

<a id="sym-560232"></a>

## Online::GetUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 182 · function

```
IOnlineSubsystemUtils * Online::GetUtils()
```

AST · строки 182–192

```
184 Объявляет — static const FName OnlineSubsystemModuleName = TEXT("OnlineSubsystemUtils");
185 Объявляет — FOnlineSubsystemUtilsModule* OSSUtilsModule = FModuleManager::GetModulePtr<FOnlineSubsystemUtilsModule>(OnlineSubsystemModuleName);
186 Если (OSSUtilsModule != nullptr)
188   Возвращает OSSUtilsModule->GetUtils()
191 Возвращает nullptr
```

<a id="sym-560233"></a>

## Online::GetModularFeature

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 200 · function

```
TModularFeature * Online::GetModularFeature(const FName Type)
```

AST · строки 200–208

```
202 Объявляет — TModularFeature* Feature = nullptr;
203 Если (IModularFeatures::Get().IsModularFeatureAvailable(Type))
205   Записывает в Feature значение &IModularFeatures::Get().GetModularFeature<TModularFeature>(Type)
207 Возвращает Feature
```

<a id="sym-560234"></a>

## Online::GetSubsystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 218 · function

```
IOnlineSubsystem * Online::GetSubsystem(const UWorld * World,const FName & SubsystemName=NAME_None)
```

AST · строки 218–232

```
220 Ветка препроцессора — #if UE_EDITOR // at present, multiple worlds are only possible in the editor
221   Объявляет — FName Identifier = SubsystemName;
222   Если (World != NULL)
224     Объявляет — IOnlineSubsystemUtils* Utils = GetUtils();
225     Записывает в Identifier значение Utils->GetOnlineIdentifier(World, SubsystemName)
228   Возвращает IOnlineSubsystem::Get(Identifier)
229   Ветка препроцессора — #else
230     Возвращает IOnlineSubsystem::Get(SubsystemName)
```

<a id="sym-560235"></a>

## Online::IsLoaded

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 242 · function

```
bool Online::IsLoaded(const UWorld * World,const FName & SubsystemName=NAME_None)
```

AST · строки 242–259

```
244 Ветка препроцессора — #if UE_EDITOR // at present, multiple worlds are only possible in the editor
245   Объявляет — FName Identifier = SubsystemName;
246   Если (World != NULL)
248     Объявляет — FWorldContext& CurrentContext = GEngine->GetWorldContextFromWorldChecked(World);
249     Если (CurrentContext.WorldType == EWorldType::PIE)
251       Записывает в Identifier значение FName(*FString::Printf(TEXT("%s:%s"), SubsystemName != NAME_None ? *SubsystemName.ToString() : TEXT(""), *CurrentContext.ContextHandle.ToString()))
255   Возвращает IOnlineSubsystem::IsLoaded(SubsystemName)
256   Ветка препроцессора — #else
257     Возвращает IOnlineSubsystem::IsLoaded(SubsystemName)
```

<a id="sym-560236"></a>

## Online::DoesInstanceExist

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 269 · function

```
bool Online::DoesInstanceExist(const UWorld * World,const FName & SubsystemName=NAME_None)
```

AST · строки 269–286

```
271 Ветка препроцессора — #if UE_EDITOR // at present, multiple worlds are only possible in the editor
272   Объявляет — FName Identifier = SubsystemName;
273   Если (World != NULL)
275     Объявляет — FWorldContext& CurrentContext = GEngine->GetWorldContextFromWorldChecked(World);
276     Если (CurrentContext.WorldType == EWorldType::PIE)
278       Записывает в Identifier значение FName(*FString::Printf(TEXT("%s:%s"), SubsystemName != NAME_None ? *SubsystemName.ToString() : TEXT(""), *CurrentContext.ContextHandle.ToString()))
282   Возвращает IOnlineSubsystem::DoesInstanceExist(SubsystemName)
283   Ветка препроцессора — #else
284     Возвращает IOnlineSubsystem::DoesInstanceExist(SubsystemName)
```

<a id="sym-560237"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 289 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Session)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Reimplement all the interfaces of Online.h with support for UWorld accessors
```

<a id="sym-560238"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 290 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Party)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560239"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 291 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Chat)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560240"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 292 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Friends)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560241"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 293 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(User)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560242"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 294 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(SharedCloud)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560243"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 295 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(UserCloud)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560244"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 296 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Voice)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560245"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 297 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(ExternalUI)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560246"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 298 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Time)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560247"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 299 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Identity)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560248"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 300 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(TitleFile)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560249"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 301 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Entitlements)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560250"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 302 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Leaderboards)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560251"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 303 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Achievements)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560252"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 304 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Presence)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560253"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 305 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Events)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560254"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 306 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Stats)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560255"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtils.h, строка 307 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Purchase)
```

[Одноимённые определения макроса](macros.md#macro-645)

<a id="sym-560256"></a>

## FOnlineSubsystemUtilsModule::FOnlineSubsystemUtilsModule

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtilsModule.h, строка 21 · prototype

```
FOnlineSubsystemUtilsModule::FOnlineSubsystemUtilsModule()
```

[Разбор связанной реализации](symbols-0560.md#sym-559047)

<a id="sym-560257"></a>

## FOnlineSubsystemUtilsModule::~FOnlineSubsystemUtilsModule

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtilsModule.h, строка 22 · prototype

```
FOnlineSubsystemUtilsModule::~FOnlineSubsystemUtilsModule()
```

[Разбор связанной реализации](symbols-0560.md#sym-559048)

<a id="sym-560258"></a>

## FOnlineSubsystemUtilsModule::GetUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtilsModule.h, строка 25 · function

```
IOnlineSubsystemUtils * FOnlineSubsystemUtilsModule::GetUtils() const
```

Возвращает результат SubsystemUtils.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает SubsystemUtils.Get()
```

<a id="sym-560259"></a>

## FOnlineSubsystemUtilsModule::GetServicesUtils

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtilsModule.h, строка 28 · function

```
UE::Online::IOnlineServicesEngineUtils * FOnlineSubsystemUtilsModule::GetServicesUtils() const
```

Возвращает результат OnlineServicesUtils.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает OnlineServicesUtils.Get()
```

<a id="sym-560260"></a>

## FOnlineSubsystemUtilsModule::StartupModule

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtilsModule.h, строка 31 · prototype

```
void FOnlineSubsystemUtilsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0560.md#sym-559049)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-560261"></a>

## FOnlineSubsystemUtilsModule::ShutdownModule

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtilsModule.h, строка 32 · prototype

```
void FOnlineSubsystemUtilsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0560.md#sym-559050)

<a id="sym-560262"></a>

## FOnlineSubsystemUtilsModule::SupportsDynamicReloading

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/OnlineSubsystemUtilsModule.h, строка 34 · function

```
bool FOnlineSubsystemUtilsModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–37

```
36 Возвращает false
```

<a id="sym-560263"></a>

## ToString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 41 · function

```
const TCHAR * ToString(EClientRequestType RequestType)
```

AST · строки 41–71

```
43 Выбор ветви — switch (RequestType)
45   Ветка EClientRequestType::NonePending
47     Возвращает TEXT("No Request Pending")
49   Ветка EClientRequestType::ExistingSessionReservation
51     Возвращает TEXT("Existing Session Reservation")
53   Ветка EClientRequestType::ReservationUpdate
55     Возвращает TEXT("Reservation Update")
57   Ветка EClientRequestType::EmptyServerReservation
59     Возвращает TEXT("Empty Server Reservation")
61   Ветка EClientRequestType::Reconnect
63     Возвращает TEXT("Reconnect Only")
65   Ветка EClientRequestType::ReservationRemoveMembers
67     Возвращает TEXT("Reservation Remove Members")
70 Возвращает TEXT("")
```

<a id="sym-560264"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 78 · prototype

```
DECLARE_DELEGATE_OneParam(FOnReservationRequestComplete,EPartyReservationResult::Type)
```

Явное объявление · строки 78–78

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReservationRequestComplete,EPartyReservationResult::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-560265"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 85 · prototype

```
DECLARE_DELEGATE_OneParam(FOnReservationCountUpdate,int32)
```

Явное объявление · строки 85–85

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReservationCountUpdate,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-560266"></a>

## DECLARE_DELEGATE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 88 · prototype

```
DECLARE_DELEGATE(FOnReservationFull)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReservationFull). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-560267"></a>

## APartyBeaconClient::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 99 · prototype

```
UE_API void APartyBeaconClient::BeginDestroy()
```

[Разбор связанной реализации](symbols-0560.md#sym-559054)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-560268"></a>

## APartyBeaconClient::OnConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 103 · prototype

```
UE_API void APartyBeaconClient::OnConnected()
```

[Разбор связанной реализации](symbols-0560.md#sym-559063)

Комментарий исходника

```
~ Begin AOnlineBeaconClient Interface
```

<a id="sym-560269"></a>

## APartyBeaconClient::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 104 · prototype

```
UE_API void APartyBeaconClient::OnFailure()
```

[Разбор связанной реализации](symbols-0560.md#sym-559066)

<a id="sym-560270"></a>

## APartyBeaconClient::RequestReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 118 · prototype

```
UE_API bool APartyBeaconClient::RequestReservation(const FString & ConnectInfoStr,const FString & InSessionId,const FUniqueNetIdRepl & RequestingPartyLeader,const TArray<FPlayerReservation> & PartyMembers)
```

[Разбор связанной реализации](symbols-0560.md#sym-559056)

Комментарий исходника

```
Sends a request to the remote host to allow the specified members to reserve space
in the host's session. Note this request is async.

@param ConnectInfoStr the URL of the server that the connection will be made to
@param InSessionId Id of the session expected to be found at this destination
@param RequestingPartyLeader the leader of this party that will be joining
@param PartyMembers the list of players that want to reserve space

@return true if the request able to be sent, false if it failed to send
```

<a id="sym-560271"></a>

## APartyBeaconClient::RequestReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 130 · prototype

```
UE_API bool APartyBeaconClient::RequestReservation(const FOnlineSessionSearchResult & DesiredHost,const FUniqueNetIdRepl & RequestingPartyLeader,const TArray<FPlayerReservation> & PartyMembers)
```

[Разбор связанной реализации](symbols-0560.md#sym-559057)

Комментарий исходника

```
Sends a request to the remote host to allow the specified members to reserve space
in the host's session. Note this request is async.

@param DesiredHost a search result describing the server that the connection will be made to
@param RequestingPartyLeader the leader of this party that will be joining
@param PartyMembers the list of players that want to reserve space

@return true if the request able to be sent, false if it failed to send
```

<a id="sym-560272"></a>

## APartyBeaconClient::RequestReservationUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 143 · prototype

```
UE_API bool APartyBeaconClient::RequestReservationUpdate(const FUniqueNetIdRepl & RequestingPartyLeader,const TArray<FPlayerReservation> & PlayersToAdd,bool bRemovePlayers=false)
```

[Разбор связанной реализации](symbols-0560.md#sym-559058)

Комментарий исходника

```
Sends an update request to the remote host to append additional members to an existing party
in the host's session. Note this request is async.

 ** This version is for existing / established connections only, it will not actually attempt a connection **

@param RequestingPartyLeader the leader of the party that will be updated
@param PlayersToAdd the list of players that will be added to the party

@return true if the request able to be sent, false if it failed to send
```

<a id="sym-560273"></a>

## APartyBeaconClient::RequestReservationUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 156 · prototype

```
UE_API bool APartyBeaconClient::RequestReservationUpdate(const FString & ConnectInfoStr,const FString & InSessionId,const FUniqueNetIdRepl & RequestingPartyLeader,const TArray<FPlayerReservation> & PlayersToAdd,bool bRemovePlayers=false)
```

[Разбор связанной реализации](symbols-0560.md#sym-559059)

Комментарий исходника

```
Sends an update request to the remote host to append additional members to an existing party
in the host's session. Note this request is async.

@param ConnectInfoStr the URL of the server that the connection will be made to
@param InSessionId Id of the session expected to be found at this destination
@param RequestingPartyLeader the leader of the party that will be updated
@param PlayersToAdd the list of players that will be added to the party

@return true if the request able to be sent, false if it failed to send
```

<a id="sym-560274"></a>

## APartyBeaconClient::RequestReservationUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 168 · prototype

```
UE_API bool APartyBeaconClient::RequestReservationUpdate(const FOnlineSessionSearchResult & DesiredHost,const FUniqueNetIdRepl & RequestingPartyLeader,const TArray<FPlayerReservation> & PlayersToAdd,bool bRemovePlayers=false)
```

[Разбор связанной реализации](symbols-0560.md#sym-559060)

Комментарий исходника

```
Sends an update request to the remote host to append additional members to an existing party
in the host's session. Note this request is async.

@param DesiredHost a search result describing the server that the connection will be made to
@param RequestingPartyLeader the leader of the party that will be updated
@param PlayersToAdd the list of players that will be added to the party

@return true if the request able to be sent, false if it failed to send
```

<a id="sym-560275"></a>

## APartyBeaconClient::RequestAddOrUpdateReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 183 · prototype

```
UE_API bool APartyBeaconClient::RequestAddOrUpdateReservation(const FString & ConnectInfoStr,const FString & InSessionId,const FUniqueNetIdRepl & RequestingPartyLeader,const TArray<FPlayerReservation> & PartyMembers)
```

[Разбор связанной реализации](symbols-0560.md#sym-559061)

Комментарий исходника

```
Sends a request to the remote host. 
If there is an existing reservation it will update it in the host's session.
Otherwise it will allow the specified members to reserve space in the host's session. 
Note this request is async.

@param ConnectInfoStr the URL of the server that the connection will be made to
@param InSessionId Id of the session expected to be found at this destination
@param RequestingPartyLeader the leader of the party that will be updated
@param PartyMembers the list of players that will be added to the party

@return true if the request able to be sent, false if it failed to send
```

<a id="sym-560276"></a>

## APartyBeaconClient::CancelReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 189 · prototype

```
UE_API void APartyBeaconClient::CancelReservation()
```

[Разбор связанной реализации](symbols-0560.md#sym-559062)

Комментарий исходника

```
Cancel an existing request to the remote host to revoke allocated space on the server.
Note this request is async.
```

<a id="sym-560277"></a>

## APartyBeaconClient::ClientReservationResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 197 · prototype

```
UE_API void APartyBeaconClient::ClientReservationResponse(EPartyReservationResult::Type ReservationResponse)
```

Комментарий исходника

```
Response from the host session after making a reservation request

@param ReservationResponse response from server
```

<a id="sym-560278"></a>

## APartyBeaconClient::ClientCancelReservationResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 205 · prototype

```
UE_API void APartyBeaconClient::ClientCancelReservationResponse(EPartyReservationResult::Type ReservationResponse)
```

Комментарий исходника

```
Response from the host session after making a cancellation request

@param ReservationResponse response from server
```

<a id="sym-560279"></a>

## APartyBeaconClient::ClientSendReservationUpdates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 213 · prototype

```
UE_API void APartyBeaconClient::ClientSendReservationUpdates(int32 NumRemainingReservations)
```

Комментарий исходника

```
Response from the host session that the reservation count has changed

@param NumRemainingReservations number of slots remaining until a full session
```

<a id="sym-560280"></a>

## APartyBeaconClient::ClientSendReservationFull

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 217 · prototype

```
UE_API void APartyBeaconClient::ClientSendReservationFull()
```

Комментарий исходника

```
Response from the host session that the reservation is full
```

<a id="sym-560281"></a>

## APartyBeaconClient::OnReservationRequestComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 224 · function

```
FOnReservationRequestComplete & APartyBeaconClient::OnReservationRequestComplete()
```

Границы Ctags · строки 224–224

```
224 Возвращает ReservationRequestComplete
```

<a id="sym-560282"></a>

## APartyBeaconClient::OnReservationCountUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 231 · function

```
FOnReservationCountUpdate & APartyBeaconClient::OnReservationCountUpdate()
```

Границы Ctags · строки 231–231

```
231 Возвращает ReservationCountUpdate
```

<a id="sym-560283"></a>

## APartyBeaconClient::OnReservationFull

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 234 · function

```
FOnReservationFull & APartyBeaconClient::OnReservationFull()
```

Границы Ctags · строки 234–234

```
234 Возвращает ReservationFull
```

<a id="sym-560284"></a>

## APartyBeaconClient::GetPendingReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 239 · function

```
const FPartyReservation & APartyBeaconClient::GetPendingReservation() const
```

Границы Ctags · строки 239–239

```
239 Возвращает PendingReservation
```

<a id="sym-560285"></a>

## APartyBeaconClient::ClearTimers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 279 · prototype

```
UE_API void APartyBeaconClient::ClearTimers(bool bCallFailSafeIfNeeded)
```

[Разбор связанной реализации](symbols-0560.md#sym-559055)

Комментарий исходника

```
Clear out all the timer handles listed above
```

<a id="sym-560286"></a>

## APartyBeaconClient::OnCancelledFailsafe

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 281 · prototype

```
UE_API void APartyBeaconClient::OnCancelledFailsafe()
```

[Разбор связанной реализации](symbols-0560.md#sym-559064)

Комментарий исходника

```
Delegate triggered if the client doesn't hear from the server in time
```

<a id="sym-560287"></a>

## APartyBeaconClient::OnCancelledComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 283 · prototype

```
UE_API void APartyBeaconClient::OnCancelledComplete()
```

[Разбор связанной реализации](symbols-0560.md#sym-559065)

Комментарий исходника

```
Delegate triggered when a cancel reservation request is complete
```

<a id="sym-560288"></a>

## APartyBeaconClient::ProcessReservationResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 286 · prototype

```
UE_API void APartyBeaconClient::ProcessReservationResponse(EPartyReservationResult::Type ReservationResponse)
```

[Разбор связанной реализации](symbols-0560.md#sym-559079)

Комментарий исходника

```
Process a response to our RequestReservation request to the server
```

<a id="sym-560289"></a>

## APartyBeaconClient::ProcessCancelReservationResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 288 · prototype

```
UE_API void APartyBeaconClient::ProcessCancelReservationResponse(EPartyReservationResult::Type ReservationResponse)
```

[Разбор связанной реализации](symbols-0560.md#sym-559082)

Комментарий исходника

```
Process a response to our CancelReservation request to the server
```

<a id="sym-560290"></a>

## APartyBeaconClient::ProcessReservationUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 290 · prototype

```
UE_API void APartyBeaconClient::ProcessReservationUpdate(int32 NumRemainingReservations)
```

[Разбор связанной реализации](symbols-0560.md#sym-559085)

Комментарий исходника

```
Process a response from the server with an update to the number of consumed reservations
```

<a id="sym-560291"></a>

## APartyBeaconClient::ProcessReservationFull

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 292 · prototype

```
UE_API void APartyBeaconClient::ProcessReservationFull()
```

[Разбор связанной реализации](symbols-0560.md#sym-559088)

Комментарий исходника

```
Process a response from the server that the reservation beacon is full
```

<a id="sym-560292"></a>

## APartyBeaconClient::ServerReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 301 · prototype

```
UE_API void APartyBeaconClient::ServerReservationRequest(const FString & SessionId,const FPartyReservation & Reservation)
```

Комментарий исходника

```
Tell the server about the reservation request being made

@param SessionId expected session id on the other end (must match)
@param Reservation pending reservation request to make with server
```

<a id="sym-560293"></a>

## APartyBeaconClient::ServerUpdateReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 310 · prototype

```
UE_API void APartyBeaconClient::ServerUpdateReservationRequest(const FString & SessionId,const FPartyReservation & ReservationUpdate)
```

Комментарий исходника

```
Tell the server about the reservation update request being made

@param SessionId expected session id on the other end (must match)
@param ReservationUpdate pending reservation request to make with server
```

<a id="sym-560294"></a>

## APartyBeaconClient::ServerAddOrUpdateReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 320 · prototype

```
UE_API void APartyBeaconClient::ServerAddOrUpdateReservationRequest(const FString & SessionId,const FPartyReservation & Reservation)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 349](symbols-0560.md#sym-559063)

<a id="sym-560295"></a>

## APartyBeaconClient::ServerRemoveMemberFromReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 329 · prototype

```
UE_API void APartyBeaconClient::ServerRemoveMemberFromReservationRequest(const FString & SessionId,const FPartyReservation & ReservationUpdate)
```

Комментарий исходника

```
Tell the server that we are removing members from our reservation

@param SessionId expected session id on the other end (must match)
@param ReservationUpdate pending reservation request to make with server
```

<a id="sym-560296"></a>

## APartyBeaconClient::ServerCancelReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 337 · prototype

```
UE_API void APartyBeaconClient::ServerCancelReservationRequest(const FUniqueNetIdRepl & PartyLeader)
```

Комментарий исходника

```
Tell the server to cancel a pending or existing reservation

@param PartyLeader id of the party leader for the reservation to cancel
```

<a id="sym-560297"></a>

## APartyBeaconClient::DelayResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconClient.h, строка 347 · prototype

```
UE_API FTimerHandle APartyBeaconClient::DelayResponse(FTimerDelegate & Delegate,float Delay)
```

[Разбор связанной реализации](symbols-0560.md#sym-559089)

Комментарий исходника

```
Trigger the given delegate at a later time

@param Delegate function to call at a later date
@param Delay time to wait before calling function

@return handle in the timer system for this entry
```

<a id="sym-560298"></a>

## DECLARE_DELEGATE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 19 · prototype

```
DECLARE_DELEGATE(FOnReservationUpdate)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReservationUpdate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-560299"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 26 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCancelationReceived,const FUniqueNetId &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCancelationReceived,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-560300"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 33 · prototype

```
DECLARE_DELEGATE_OneParam(FOnNewPlayerAdded,const FPlayerReservation &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNewPlayerAdded,const FPlayerReservation &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-560301"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 41 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnValidatePlayers,const TArray<FPlayerReservation> &)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnValidatePlayers,const TArray<FPlayerReservation> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-560302"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 48 · prototype

```
DECLARE_DELEGATE_OneParam(FOnDuplicateReservation,const FPartyReservation &)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDuplicateReservation,const FPartyReservation &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-560303"></a>

## APartyBeaconHost::PostInitProperties

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 59 · prototype

```
UE_API void APartyBeaconHost::PostInitProperties()
```

[Разбор связанной реализации](symbols-0560.md#sym-559091)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-560304"></a>

## APartyBeaconHost::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 63 · prototype

```
UE_API void APartyBeaconHost::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0560.md#sym-559098)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-560305"></a>

## APartyBeaconHost::InitHostBeacon

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 81 · prototype

```
UE_API bool APartyBeaconHost::InitHostBeacon(int32 InTeamCount,int32 InTeamSize,int32 InMaxReservations,FName InSessionName,int32 InForceTeamNum=0,bool bInEnableRemovalRequests=true)
```

[Разбор связанной реализации](symbols-0560.md#sym-559092)

Комментарий исходника

```
Initialize the party host beacon

@param InTeamCount number of teams to make room for
@param InTeamSize size of each team
@param InMaxReservation max number of reservations allowed
@param InSessionName name of session related to the beacon
@param InForceTeamNum team to force players on if applicable (usually only 1 team games)
@param bInEnableRemovalRequests allow clients to remove players from beacon.

@return true if successful created, false otherwise
```

<a id="sym-560306"></a>

## APartyBeaconHost::InitFromBeaconState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 89 · prototype

```
UE_API bool APartyBeaconHost::InitFromBeaconState(UPartyBeaconState * PrevState)
```

[Разбор связанной реализации](symbols-0560.md#sym-559093)

Комментарий исходника

```
Initialize the party host beacon from a previous state/configuration
all existing reservations and configuration values are preserved

@return true if successful created, false otherwise
```

<a id="sym-560307"></a>

## APartyBeaconHost::ReconfigureTeamAndPlayerCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 100 · prototype

```
UE_API bool APartyBeaconHost::ReconfigureTeamAndPlayerCount(int32 InNumTeams,int32 InNumPlayersPerTeam,int32 InNumReservations)
```

[Разбор связанной реализации](symbols-0560.md#sym-559094)

Комментарий исходника

```
Reconfigures the beacon for a different team/player count configuration
Allows dedicated server to change beacon parameters after a playlist configuration has been made
Does no real checking against current reservations because we assume the UI wouldn't let 
this party start a gametype if they were too big to fit on a team together
@param InNumTeams the number of teams that are expected to join
@param InNumPlayersPerTeam the number of players that are allowed to be on each team
@param InNumReservations the total number of players to allow to join (if different than team * players)
```

<a id="sym-560308"></a>

## APartyBeaconHost::SetCompetitiveIntegrity

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 107 · prototype

```
UE_API void APartyBeaconHost::SetCompetitiveIntegrity(bool bNewCompetitiveIntegrity)
```

[Разбор связанной реализации](symbols-0560.md#sym-559095)

Комментарий исходника

```
Competitive integrity represents how "fair" we need to keep the game. So no friends on other teams, no cross team chat, etc.

@param bNewCompetitiveIntegrity The new value for Competitive Integrity
```

<a id="sym-560309"></a>

## APartyBeaconHost::SetTeamAssignmentMethod

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 114 · prototype

```
UE_API void APartyBeaconHost::SetTeamAssignmentMethod(FName NewAssignmentMethod)
```

[Разбор связанной реализации](symbols-0560.md#sym-559096)

Комментарий исходника

```
Define the method for assignment new reservations to teams

@param NewAssignmentMethod name of the assignment method to use (@see ETeamAssignmentMethod for descriptions)
```

<a id="sym-560310"></a>

## APartyBeaconHost::GetState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 119 · function

```
UPartyBeaconState * APartyBeaconHost::GetState() const
```

AST · строки 119–119

```
119 Возвращает State
```

<a id="sym-560311"></a>

## APartyBeaconHost::HandlePlayerLogout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 126 · prototype

```
UE_API void APartyBeaconHost::HandlePlayerLogout(const FUniqueNetIdRepl & PlayerId)
```

[Разбор связанной реализации](symbols-0560.md#sym-559107)

Комментарий исходника

```
Notify the beacon of a player logout

@param PlayerId UniqueId of player logging out
```

<a id="sym-560312"></a>

## APartyBeaconHost::GetReservationCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 134 · function

```
int32 APartyBeaconHost::GetReservationCount() const
```

Возвращает результат State->GetReservationCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает State->GetReservationCount()
```

<a id="sym-560313"></a>

## APartyBeaconHost::GetNumConsumedReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 141 · function

```
int32 APartyBeaconHost::GetNumConsumedReservations() const
```

Возвращает результат State->GetNumConsumedReservations без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает State->GetNumConsumedReservations()
```

<a id="sym-560314"></a>

## APartyBeaconHost::GetMaxReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 148 · function

```
int32 APartyBeaconHost::GetMaxReservations() const
```

Возвращает результат State->GetMaxReservations без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает State->GetMaxReservations()
```

<a id="sym-560315"></a>

## APartyBeaconHost::GetNumPlayersOnTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 157 · prototype

```
UE_API int32 APartyBeaconHost::GetNumPlayersOnTeam(int32 TeamIdx) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559099)

Комментарий исходника

```
Get the number of players on a team across all existing reservations

@param TeamIdx team to query

@return number of players on the given team
```

<a id="sym-560316"></a>

## APartyBeaconHost::GetTeamForCurrentPlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 166 · prototype

```
UE_API int32 APartyBeaconHost::GetTeamForCurrentPlayer(const FUniqueNetId & PlayerId) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559100)

Комментарий исходника

```
Finds the current team assignment of the given player net id.
Looks at the reservation entries to find the player.

@param PlayerId net id of player to find
@return index of team assignment for the given player, INDEX_NONE if not found
```

<a id="sym-560317"></a>

## APartyBeaconHost::GetPlayersOnTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 176 · prototype

```
UE_API int32 APartyBeaconHost::GetPlayersOnTeam(int32 TeamIndex,TArray<FUniqueNetIdRepl> & TeamMembers) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559101)

Комментарий исходника

```
Get all the known players on a given team

@param TeamIndex valid team index to query
@param TeamMembers [out] array of unique ids found to be on the given team

@return number of players on team, 0 if invalid
```

<a id="sym-560318"></a>

## APartyBeaconHost::GetNumTeams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 183 · function

```
int32 APartyBeaconHost::GetNumTeams() const
```

Возвращает результат State->GetNumTeams без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает State->GetNumTeams()
```

<a id="sym-560319"></a>

## APartyBeaconHost::GetMaxPlayersPerTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 190 · function

```
int32 APartyBeaconHost::GetMaxPlayersPerTeam() const
```

Возвращает результат State->GetMaxPlayersPerTeam без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает State->GetMaxPlayersPerTeam()
```

<a id="sym-560320"></a>

## APartyBeaconHost::ShouldRespectCompetitiveIntegrity

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 197 · function

```
bool APartyBeaconHost::ShouldRespectCompetitiveIntegrity() const
```

Возвращает результат State->ShouldRespectCompetitiveIntegrity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает State->ShouldRespectCompetitiveIntegrity()
```

<a id="sym-560321"></a>

## APartyBeaconHost::GetMaxAvailableTeamSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 205 · function

```
int32 APartyBeaconHost::GetMaxAvailableTeamSize() const
```

Возвращает результат State->GetMaxAvailableTeamSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает State->GetMaxAvailableTeamSize()
```

<a id="sym-560322"></a>

## APartyBeaconHost::SwapTeams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 215 · prototype

```
UE_API bool APartyBeaconHost::SwapTeams(const FUniqueNetIdRepl & PartyLeader,const FUniqueNetIdRepl & OtherPartyLeader)
```

[Разбор связанной реализации](symbols-0560.md#sym-559108)

Комментарий исходника

```
Swap the parties between teams, parties must be of same size

@param PartyLeader party 1 to swap
@param OtherPartyLeader party 2 to swap

@return true if successful, false otherwise
```

<a id="sym-560323"></a>

## APartyBeaconHost::ChangeTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 225 · prototype

```
UE_API bool APartyBeaconHost::ChangeTeam(const FUniqueNetIdRepl & PartyLeader,int32 NewTeamNum)
```

[Разбор связанной реализации](symbols-0560.md#sym-559109)

Комментарий исходника

```
Place a party on a new team, party must fit and team must exist

@param PartyLeader party to change teams
@param NewTeamNum team to change to

@return true if successful, false otherwise
```

<a id="sym-560324"></a>

## APartyBeaconHost::PlayerHasReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 234 · prototype

```
UE_API bool APartyBeaconHost::PlayerHasReservation(const FUniqueNetId & PlayerId) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559110)

Комментарий исходника

```
Does a given player id have an existing reservation

@param PlayerId uniqueid of the player to check

@return true if a reservation exists, false otherwise
```

<a id="sym-560325"></a>

## APartyBeaconHost::GetPlayerValidation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 245 · prototype

```
UE_API bool APartyBeaconHost::GetPlayerValidation(const FUniqueNetId & PlayerId,FString & OutValidation) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559111)

Комментарий исходника

```
Obtain player validation string from party reservation entry

@param PlayerId unique id of player to find validation in an existing reservation
@param OutValidation [out] validation string used when player requested a reservation

@return true if reservation exists for player
```

<a id="sym-560326"></a>

## APartyBeaconHost::GetSessionTimeoutSecs

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 254 · prototype

```
UE_API float APartyBeaconHost::GetSessionTimeoutSecs(const FUniqueNetIdRepl & PlayerId) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559112)

Комментарий исходника

```
Get the session timeout value to use for the target player

@param PlayerId unique id of player to find session timeout for

@return The value to sue as the session timeout
```

<a id="sym-560327"></a>

## APartyBeaconHost::GetPartyLeader

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 264 · prototype

```
UE_API bool APartyBeaconHost::GetPartyLeader(const FUniqueNetIdRepl & InPartyMemberId,FUniqueNetIdRepl & OutPartyLeaderId) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559113)

Комментарий исходника

```
Get the party leader for a given unique id

@param InPartyMemberId valid party member of some reservation looking for its leader
@param OutPartyLeaderId valid party leader id for the given party member if found, invalid if function returns false

@return true if a party leader was found for a given user id, false otherwise
```

<a id="sym-560328"></a>

## APartyBeaconHost::AddPartyReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 273 · prototype

```
UE_API EPartyReservationResult::Type APartyBeaconHost::AddPartyReservation(const FPartyReservation & ReservationRequest)
```

[Разбор связанной реализации](symbols-0560.md#sym-559114)

Комментарий исходника

```
Attempts to add a party reservation to the beacon

@param ReservationRequest reservation attempt

@return add attempt result
```

<a id="sym-560329"></a>

## APartyBeaconHost::UpdatePartyReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 284 · prototype

```
UE_API EPartyReservationResult::Type APartyBeaconHost::UpdatePartyReservation(const FPartyReservation & ReservationUpdateRequest,bool bIsRemovingMembers)
```

[Разбор связанной реализации](symbols-0560.md#sym-559117)

Комментарий исходника

```
Updates an existing party reservation on the beacon
An existing reservation for this party leader must already exist

@param ReservationUpdateRequest reservation update information (doesn't need existing party members, simply a delta)
@param bIsRemovingMembers set to true if we wish to remove these members from the reservation instead of adding)

@return update attempt result
```

<a id="sym-560330"></a>

## APartyBeaconHost::RemovePartyReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 291 · prototype

```
UE_API EPartyReservationResult::Type APartyBeaconHost::RemovePartyReservation(const FUniqueNetIdRepl & PartyLeader)
```

[Разбор связанной реализации](symbols-0560.md#sym-559120)

Комментарий исходника

```
Attempts to remove a party reservation from the beacon

@param PartyLeader reservation leader
```

<a id="sym-560331"></a>

## APartyBeaconHost::RegisterAuthTicket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 300 · prototype

```
UE_API void APartyBeaconHost::RegisterAuthTicket(const FUniqueNetIdRepl & InPartyMemberId,const FString & InAuthTicket)
```

[Разбор связанной реализации](symbols-0560.md#sym-559121)

Комментарий исходника

```
Register user auth ticket with the reservation system
Must have an existing reservation entry

@param InPartyMemberId id of player logging in 
@param InAuthTicket auth ticket reported by the user
```

<a id="sym-560332"></a>

## APartyBeaconHost::UpdatePartyLeader

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 309 · prototype

```
UE_API void APartyBeaconHost::UpdatePartyLeader(const FUniqueNetIdRepl & InPartyMemberId,const FUniqueNetIdRepl & NewPartyLeaderId)
```

[Разбор связанной реализации](symbols-0560.md#sym-559122)

Комментарий исходника

```
Update party leader for a given player with the reservation beacon
(needed when party leader leaves, reservation beacon is in a temp/bad state until someone updates this)

@param InPartyMemberId party member making the update
@param NewPartyLeaderId id of new leader
```

<a id="sym-560333"></a>

## APartyBeaconHost::ProcessReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 318 · prototype

```
UE_API void APartyBeaconHost::ProcessReservationRequest(APartyBeaconClient * Client,const FString & SessionId,const FPartyReservation & ReservationRequest)
```

[Разбор связанной реализации](symbols-0560.md#sym-559124)

Комментарий исходника

```
Handle a reservation request received from an incoming client

@param Client client beacon making the request
@param SessionId id of the session that is being checked
@param ReservationRequest payload of request
```

<a id="sym-560334"></a>

## APartyBeaconHost::ProcessReservationUpdateRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 328 · prototype

```
UE_API void APartyBeaconHost::ProcessReservationUpdateRequest(APartyBeaconClient * Client,const FString & SessionId,const FPartyReservation & ReservationUpdateRequest,bool bIsRemovingMember)
```

[Разбор связанной реализации](symbols-0560.md#sym-559125)

Комментарий исходника

```
Handle a reservation update request received from an incoming client

@param Client client beacon making the request
@param SessionId id of the session that is being checked
@param ReservationRequest payload of the update request (existing reservation for party leader required)
@param bRemovingMembers true if this update is removing members, false if adding members.
```

<a id="sym-560335"></a>

## APartyBeaconHost::ProcessReservationAddOrUpdateRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 338 · prototype

```
UE_API void APartyBeaconHost::ProcessReservationAddOrUpdateRequest(APartyBeaconClient * Client,const FString & SessionId,const FPartyReservation & ReservationRequest)
```

[Разбор связанной реализации](symbols-0560.md#sym-559126)

Комментарий исходника

```
Handle a reservation add or update request depending on reservation existance received from an incoming client

@param Client client beacon making the request
@param SessionId id of the session that is being checked
@param ReservationRequest payload of the update request (existing reservation for party leader required)
```

<a id="sym-560336"></a>

## APartyBeaconHost::ProcessCancelReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 345 · prototype

```
UE_API void APartyBeaconHost::ProcessCancelReservationRequest(APartyBeaconClient * Client,const FUniqueNetIdRepl & PartyLeader)
```

[Разбор связанной реализации](symbols-0560.md#sym-559129)

Комментарий исходника

```
Handle a reservation cancellation request received from an incoming client

@param Client client beacon making the request
@param PartyLeader reservation leader
```

<a id="sym-560337"></a>

## APartyBeaconHost::HasCrossplayOptOutReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 354 · prototype

```
UE_API bool APartyBeaconHost::HasCrossplayOptOutReservation() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559127)

Комментарий исходника

```
@return true if there are cross play restrictions, false otherwise
```

<a id="sym-560338"></a>

## APartyBeaconHost::GetReservationPlatformCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 364 · prototype

```
UE_API int32 APartyBeaconHost::GetReservationPlatformCount(const FString & InPlatform,bool bIncludeMappedPlatforms=false) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559128)

Комментарий исходника

```
Get a count of all players for a given platform

@param InPlatform platform to get a count for
@param bIncludeMappedPlatforms true if we should include platforms that map to InPlatform (See FPartyBeaconCrossplayPlatformMapping)

@return number of players for a given platform
```

<a id="sym-560339"></a>

## APartyBeaconHost::OnReservationsFull

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 369 · function

```
FOnReservationUpdate & APartyBeaconHost::OnReservationsFull()
```

Границы Ctags · строки 369–369

```
369 Возвращает ReservationsFull
```

<a id="sym-560340"></a>

## APartyBeaconHost::OnReservationChanged

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 374 · function

```
FOnReservationUpdate & APartyBeaconHost::OnReservationChanged()
```

Границы Ctags · строки 374–374

```
374 Возвращает ReservationChanged
```

<a id="sym-560341"></a>

## APartyBeaconHost::OnNewPlayerAdded

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 379 · function

```
FOnNewPlayerAdded & APartyBeaconHost::OnNewPlayerAdded()
```

Границы Ctags · строки 379–379

```
379 Возвращает NewPlayerAddedDelegate
```

<a id="sym-560342"></a>

## APartyBeaconHost::OnCancelationReceived

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 384 · function

```
FOnCancelationReceived & APartyBeaconHost::OnCancelationReceived()
```

Границы Ctags · строки 384–384

```
384 Возвращает CancelationReceived
```

<a id="sym-560343"></a>

## APartyBeaconHost::OnDuplicateReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 389 · function

```
FOnDuplicateReservation & APartyBeaconHost::OnDuplicateReservation()
```

Границы Ctags · строки 389–389

```
389 Возвращает DuplicateReservation
```

<a id="sym-560344"></a>

## APartyBeaconHost::OnValidatePlayers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 394 · function

```
FOnValidatePlayers & APartyBeaconHost::OnValidatePlayers()
```

Границы Ctags · строки 394–394

```
394 Возвращает ValidatePlayers
```

<a id="sym-560345"></a>

## APartyBeaconHost::DumpReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 399 · prototype

```
UE_API void APartyBeaconHost::DumpReservations() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559130)

Комментарий исходника

```
Output current state of reservations to log
```

<a id="sym-560346"></a>

## APartyBeaconHost::IsValidationStrRequired

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 404 · function

```
bool APartyBeaconHost::IsValidationStrRequired() const
```

AST · строки 404–404

```
404 Возвращает bIsValidationStrRequired
```

<a id="sym-560347"></a>

## APartyBeaconHost::IsPlayerActive

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 406 · prototype

```
UE_API bool APartyBeaconHost::IsPlayerActive(const FUniqueNetIdRepl & PlayerId) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559097)

<a id="sym-560348"></a>

## APartyBeaconHost::GetPartyBeaconHostClass

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 443 · function

```
TSubclassOf<UPartyBeaconState> APartyBeaconHost::GetPartyBeaconHostClass() const
```

Возвращает результат UPartyBeaconState::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–443

```
443 Возвращает UPartyBeaconState::StaticClass()
```

<a id="sym-560349"></a>

## APartyBeaconHost::SendReservationUpdates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 448 · prototype

```
UE_API void APartyBeaconHost::SendReservationUpdates()
```

[Разбор связанной реализации](symbols-0560.md#sym-559102)

Комментарий исходника

```
Update clients with current reservation information
```

<a id="sym-560350"></a>

## APartyBeaconHost::NewPlayerAdded

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 455 · prototype

```
UE_API void APartyBeaconHost::NewPlayerAdded(const FPlayerReservation & NewPlayer)
```

[Разбор связанной реализации](symbols-0560.md#sym-559104)

Комментарий исходника

```
Handle a newly added player

@param NewPlayer reservation of newly joining player
```

<a id="sym-560351"></a>

## APartyBeaconHost::PlayerRemoved

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 462 · prototype

```
UE_API void APartyBeaconHost::PlayerRemoved(const FPlayerReservation & RemovedPlayer)
```

[Разбор связанной реализации](symbols-0560.md#sym-559103)

Комментарий исходника

```
Handle a newly removed player

@param NewPlayer reservation of newly removed player
```

<a id="sym-560352"></a>

## APartyBeaconHost::DoesSessionMatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 471 · prototype

```
UE_API bool APartyBeaconHost::DoesSessionMatch(const FString & SessionId) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559123)

Комментарий исходника

```
Does the session match the one associated with this beacon

@param SessionId session to compare

@return true if the session matches, false otherwise
```

<a id="sym-560353"></a>

## APartyBeaconHost::NotifyReservationEventNextFrame

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconHost.h, строка 473 · prototype

```
UE_API void APartyBeaconHost::NotifyReservationEventNextFrame(FOnReservationUpdate & ReservationEvent)
```

[Разбор связанной реализации](symbols-0560.md#sym-559105)

<a id="sym-560354"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPartyBeacon,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-560355"></a>

## EPartyReservationResult::ToString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 58 · function

```
const TCHAR * EPartyReservationResult::ToString(EPartyReservationResult::Type SessionType)
```

AST · строки 58–128

```
60 Выбор ветви — switch (SessionType)
62   Ветка NoResult
64     Возвращает TEXT("No outstanding request")
66   Ветка RequestPending
68     Возвращает TEXT("Pending Request")
70   Ветка GeneralError
72     Возвращает TEXT("General Error")
74   Ветка PartyLimitReached
76     Возвращает TEXT("Party Limit Reached")
78   Ветка IncorrectPlayerCount
80     Возвращает TEXT("Incorrect Player Count")
82   Ветка RequestTimedOut
84     Возвращает TEXT("Request Timed Out")
86   Ветка ReservationDuplicate
88     Возвращает TEXT("Reservation Duplicate")
90   Ветка ReservationNotFound
92     Возвращает TEXT("Reservation Not Found")
94   Ветка ReservationAccepted
96     Возвращает TEXT("Reservation Accepted")
98   Ветка ReservationDenied
100     Возвращает TEXT("Reservation Denied")
102   Ветка ReservationDenied_CrossPlayRestriction
104     Возвращает TEXT("Reservation Denied CrossPlayRestriction")
106   Ветка ReservationDenied_Banned
108     Возвращает TEXT("Reservation Banned")
110   Ветка ReservationRequestCanceled
112     Возвращает TEXT("Request Canceled")
114   Ветка ReservationInvalid
116     Возвращает TEXT("Invalid reservation")
118   Ветка BadSessionId
120     Возвращает TEXT("Bad Session Id")
122   Ветка ReservationDenied_ContainsExistingPlayers
124     Возвращает TEXT("Reservation Contains Existing Players")
127 Возвращает TEXT("")
```

<a id="sym-560356"></a>

## EPartyReservationResult::GetDisplayString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 130 · function

```
FText EPartyReservationResult::GetDisplayString(EPartyReservationResult::Type Response)
```

AST · строки 130–160

```
132 Выбор ветви — switch (Response)
134   Ветка EPartyReservationResult::IncorrectPlayerCount
135   Ветка EPartyReservationResult::PartyLimitReached
136     Возвращает NSLOCTEXT("EPartyReservationResult", "FullGame", "Game full")
137   Ветка EPartyReservationResult::RequestTimedOut
138     Возвращает NSLOCTEXT("EPartyReservationResult", "NoResponse", "No response")
139   Ветка EPartyReservationResult::ReservationDenied
140     Возвращает NSLOCTEXT("EPartyReservationResult", "DeniedResponse", "Not accepting connections")
141   Ветка EPartyReservationResult::ReservationDenied_Banned
142     Возвращает NSLOCTEXT("EPartyReservationResult", "BannedResponse", "Player Banned")
143   Ветка EPartyReservationResult::GeneralError
144     Возвращает NSLOCTEXT("EPartyReservationResult", "GeneralError", "Unknown Error")
145   Ветка EPartyReservationResult::ReservationNotFound
146     Возвращает NSLOCTEXT("EPartyReservationResult", "ReservationNotFound", "No Reservation")
147   Ветка EPartyReservationResult::ReservationAccepted
148     Возвращает NSLOCTEXT("EPartyReservationResult", "Accepted", "Accepted")
149   Ветка EPartyReservationResult::ReservationDuplicate
150     Возвращает NSLOCTEXT("EPartyReservationResult", "DuplicateReservation", "Duplicate reservation detected")
151   Ветка EPartyReservationResult::ReservationInvalid
152     Возвращает NSLOCTEXT("EPartyReservationResult", "InvalidReservation", "Bad reservation request")
153   Ветка EPartyReservationResult::ReservationDenied_ContainsExistingPlayers
154     Возвращает NSLOCTEXT("EPartyReservationResult", "ContainsExistingPlayers", "Party members already in session")
155   Ветка EPartyReservationResult::NoResult
156   Ветка EPartyReservationResult::BadSessionId
157   Ветка default
158     Возвращает FText::GetEmpty()
```

<a id="sym-560357"></a>

## FPartyReservation::FPartyReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 181 · function

```
GENERATED_USTRUCT_BODY () FPartyReservation::FPartyReservation()
```

AST · строки 181–183

```
182 Инициализирует — : TeamNum(INDEX_NONE)
183 Пустое тело функции.
```

<a id="sym-560358"></a>

## FPartyReservation::RemovePartyMemberAtIndex

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 200 · prototype

```
UE_API void FPartyReservation::RemovePartyMemberAtIndex(int32 Idx)
```

[Разбор связанной реализации](symbols-0560.md#sym-559137)

<a id="sym-560359"></a>

## FPartyReservation::RemoveAllPartyMembers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 201 · prototype

```
UE_API int32 FPartyReservation::RemoveAllPartyMembers(const FPlayerReservation & OtherRes)
```

[Разбор связанной реализации](symbols-0560.md#sym-559136)

<a id="sym-560360"></a>

## FPartyReservation::IsValid

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 204 · prototype

```
UE_API bool FPartyReservation::IsValid(bool bIsValidationStrRequired=true) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559132)

Комментарий исходника

```
Is this data well formed
```

<a id="sym-560361"></a>

## FPartyReservation::Dump

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 207 · prototype

```
UE_API void FPartyReservation::Dump() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559133)

Комментарий исходника

```
Dump this reservation to log
```

<a id="sym-560362"></a>

## FPartyReservation::DumpUniqueIdsOnly

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 208 · prototype

```
UE_API void FPartyReservation::DumpUniqueIdsOnly() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559134)

<a id="sym-560363"></a>

## FPartyReservation::CanPlayerMigrateFromReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 217 · prototype

```
UE_API bool FPartyReservation::CanPlayerMigrateFromReservation(const FPartyReservation & Other) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559135)

Комментарий исходника

```
Checks if a player from a different reservation can migrate to this reservation
For example, TeamNum must match

@param Other the other reservation the player is in
@return true if the player can migrate, false if not
```

<a id="sym-560364"></a>

## FPartyBeaconCrossplayPlatformMapping::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 224 · prototype

```
FPartyBeaconCrossplayPlatformMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-560365"></a>

## FPartyBeaconCrossplayPlatformMapping::operator ==

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 233 · function

```
bool FPartyBeaconCrossplayPlatformMapping::operator ==(const FString & InPlatformName)
```

Результат определяет оператор == для левого операнда PlatformName и правого операнда InPlatformName.

AST · строки 233–233

```
233 Возвращает PlatformName == InPlatformName
```

<a id="sym-560366"></a>

## UPartyBeaconState::InitState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 255 · prototype

```
UE_API bool UPartyBeaconState::InitState(int32 InTeamCount,int32 InTeamSize,int32 InMaxReservations,FName InSessionName,int32 InForceTeamNum,bool bEnableRemovalRequests)
```

[Разбор связанной реализации](symbols-0560.md#sym-559139)

Комментарий исходника

```
Initialize this state object 

@param InTeamCount number of teams to make room for
@param InTeamSize size of each team
@param InMaxReservation max number of reservations allowed
@param InSessionName name of session related to the beacon
@param InForceTeamNum team to force players on if applicable (usually only 1 team games)

@return true if successful created, false otherwise
```

<a id="sym-560367"></a>

## UPartyBeaconState::ReconfigureTeamAndPlayerCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 267 · prototype

```
UE_API bool UPartyBeaconState::ReconfigureTeamAndPlayerCount(int32 InNumTeams,int32 InNumPlayersPerTeam,int32 InNumReservations)
```

[Разбор связанной реализации](symbols-0560.md#sym-559141)

Комментарий исходника

```
Reconfigures the beacon for a different team/player count configuration
Allows dedicated server to change beacon parameters after a playlist configuration has been made
Does no real checking against current reservations because we assume the UI wouldn't let
this party start a gametype if they were too big to fit on a team together

@param InNumTeams the number of teams that are expected to join
@param InNumPlayersPerTeam the number of players that are allowed to be on each team
@param InNumReservations the total number of players to allow to join (if different than team * players)
```

<a id="sym-560368"></a>

## UPartyBeaconState::SetCompetitiveIntegrity

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 274 · prototype

```
UE_API void UPartyBeaconState::SetCompetitiveIntegrity(bool bNewCompetitiveIntegrity)
```

[Разбор связанной реализации](symbols-0560.md#sym-559142)

Комментарий исходника

```
Competitive integrity represents how "fair" we need to keep the game. So no friends on other teams, no cross team chat, etc.

@param bNewCompetitiveIntegrity New value for Competitive integrity
```

<a id="sym-560369"></a>

## UPartyBeaconState::SetTeamAssignmentMethod

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 281 · prototype

```
UE_API void UPartyBeaconState::SetTeamAssignmentMethod(FName NewAssignmentMethod)
```

[Разбор связанной реализации](symbols-0560.md#sym-559148)

Комментарий исходника

```
Define the method for assignment new reservations to teams

@param NewAssignmentMethod name of the assignment method to use (@see ETeamAssignmentMethod for descriptions)
```

<a id="sym-560370"></a>

## UPartyBeaconState::AddReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 290 · prototype

```
UE_API bool UPartyBeaconState::AddReservation(const FPartyReservation & ReservationRequest)
```

[Разбор связанной реализации](symbols-0560.md#sym-559160)

Комментарий исходника

```
Add a reservation to the beacon state, tries to assign a team

@param ReservationRequest reservation to possibly add to this state

@return true if successful, false otherwise
```

<a id="sym-560371"></a>

## UPartyBeaconState::RemoveReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 299 · prototype

```
UE_API bool UPartyBeaconState::RemoveReservation(const FUniqueNetIdRepl & PartyLeader)
```

[Разбор связанной реализации](symbols-0560.md#sym-559161)

Комментарий исходника

```
Remove an entire reservation from this state object

@param PartyLeader leader holding the reservation for the party 

@return true if successful, false if reservation not found
```

<a id="sym-560372"></a>

## UPartyBeaconState::RegisterAuthTicket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 308 · prototype

```
UE_API void UPartyBeaconState::RegisterAuthTicket(const FUniqueNetIdRepl & InPartyMemberId,const FString & InAuthTicket)
```

[Разбор связанной реализации](symbols-0560.md#sym-559162)

Комментарий исходника

```
Register user auth ticket with the reservation system
Must have an existing reservation entry

@param InPartyMemberId id of player logging in 
@param InAuthTicket auth ticket reported by the user
```

<a id="sym-560373"></a>

## UPartyBeaconState::UpdatePartyLeader

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 317 · prototype

```
UE_API void UPartyBeaconState::UpdatePartyLeader(const FUniqueNetIdRepl & InPartyMemberId,const FUniqueNetIdRepl & NewPartyLeaderId)
```

[Разбор связанной реализации](symbols-0560.md#sym-559164)

Комментарий исходника

```
Update party leader for a given player with the reservation beacon
(needed when party leader leaves, reservation beacon is in a temp/bad state until someone updates this)

@param InPartyMemberId party member making the update
@param PartyLeaderId id of new leader
```

<a id="sym-560374"></a>

## UPartyBeaconState::SwapTeams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 327 · prototype

```
UE_API bool UPartyBeaconState::SwapTeams(const FUniqueNetIdRepl & PartyLeader,const FUniqueNetIdRepl & OtherPartyLeader)
```

[Разбор связанной реализации](symbols-0560.md#sym-559166)

Комментарий исходника

```
Swap the parties between teams, parties must be able to fit on other team after swap

@param PartyLeader party 1 to swap
@param OtherPartyLeader party 2 to swap

@return true if successful, false otherwise
```

<a id="sym-560375"></a>

## UPartyBeaconState::ChangeTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 337 · prototype

```
UE_API bool UPartyBeaconState::ChangeTeam(const FUniqueNetIdRepl & PartyLeader,int32 NewTeamNum)
```

[Разбор связанной реализации](symbols-0560.md#sym-559167)

Комментарий исходника

```
Place a party on a new team, party must fit and team must exist

@param PartyLeader party to change teams
@param NewTeamNum team to change to

@return true if successful, false otherwise
```

<a id="sym-560376"></a>

## UPartyBeaconState::RemovePlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 346 · prototype

```
UE_API bool UPartyBeaconState::RemovePlayer(const FUniqueNetIdRepl & PlayerId)
```

[Разбор связанной реализации](symbols-0560.md#sym-559168)

Комментарий исходника

```
Remove a single player from their party's reservation

PlayerId player to remove

@return true if player found and removed, false otherwise
```

<a id="sym-560377"></a>

## UPartyBeaconState::GetSessionName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 351 · function

```
FName UPartyBeaconState::GetSessionName() const
```

AST · строки 351–351

```
351 Возвращает SessionName
```

<a id="sym-560378"></a>

## UPartyBeaconState::GetReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 356 · function

```
TArray<FPartyReservation> & UPartyBeaconState::GetReservations()
```

Границы Ctags · строки 356–356

```
356 Возвращает Reservations
```

<a id="sym-560379"></a>

## UPartyBeaconState::GetExistingReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 365 · prototype

```
UE_API int32 UPartyBeaconState::GetExistingReservation(const FUniqueNetIdRepl & PartyLeader) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559169)

Комментарий исходника

```
Get an existing reservation for a given party

@param PartyLeader UniqueId of party leader for a reservation

@return index of reservation, INDEX_NONE otherwise
```

<a id="sym-560380"></a>

## UPartyBeaconState::GetExistingReservationContainingMember

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 374 · prototype

```
UE_API int32 UPartyBeaconState::GetExistingReservationContainingMember(const FUniqueNetIdRepl & PartyMember) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559170)

Комментарий исходника

```
Get an existing reservation containing a given party member

@param PartyMember UniqueId of party member for a reservation

@return index of reservation, INDEX_NONE otherwise
```

<a id="sym-560381"></a>

## UPartyBeaconState::GetReservationCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 382 · function

```
int32 UPartyBeaconState::GetReservationCount() const
```

Возвращает результат Reservations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–382

```
382 Возвращает Reservations.Num()
```

<a id="sym-560382"></a>

## UPartyBeaconState::GetMaxReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 387 · function

```
int32 UPartyBeaconState::GetMaxReservations() const
```

AST · строки 387–387

```
387 Возвращает MaxReservations
```

<a id="sym-560383"></a>

## UPartyBeaconState::GetRemainingReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 392 · function

```
int32 UPartyBeaconState::GetRemainingReservations() const
```

AST · строки 392–392

```
392 Возвращает MaxReservations - NumConsumedReservations
```

<a id="sym-560384"></a>

## UPartyBeaconState::GetNumConsumedReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 397 · function

```
int32 UPartyBeaconState::GetNumConsumedReservations() const
```

AST · строки 397–397

```
397 Возвращает NumConsumedReservations
```

<a id="sym-560385"></a>

## UPartyBeaconState::DoesReservationFit

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 406 · prototype

```
UE_API bool UPartyBeaconState::DoesReservationFit(const FPartyReservation & ReservationRequest) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559158)

Комментарий исходника

```
Determine if this reservation fits all rules for fitting in the game

@param ReservationRequest reservation to test for 

@return true if reservation can be added to this state, false otherwise
```

<a id="sym-560386"></a>

## UPartyBeaconState::DoesModifiedReservationFit

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 416 · prototype

```
UE_API bool UPartyBeaconState::DoesModifiedReservationFit(const FPartyReservation & ExistingReservation,const TArray<FPlayerReservation> & NewPlayers) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559159)

Комментарий исходника

```
Determine if this reservation fits all rules for fitting in the game

@param ExistingReservation reservation to test for
@param NewPlayers players requested to be added

@return true if reservation can be modified to fit this state, false otherwise
```

<a id="sym-560387"></a>

## UPartyBeaconState::IsBeaconFull

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 421 · function

```
bool UPartyBeaconState::IsBeaconFull() const
```

Результат определяет оператор == для левого операнда NumConsumedReservations и правого операнда MaxReservations.

AST · строки 421–421

```
421 Возвращает NumConsumedReservations == MaxReservations
```

<a id="sym-560388"></a>

## UPartyBeaconState::GetNumTeams

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 428 · function

```
int32 UPartyBeaconState::GetNumTeams() const
```

AST · строки 428–428

```
428 Возвращает NumTeams
```

<a id="sym-560389"></a>

## UPartyBeaconState::GetMaxPlayersPerTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 435 · function

```
int32 UPartyBeaconState::GetMaxPlayersPerTeam() const
```

AST · строки 435–435

```
435 Возвращает NumPlayersPerTeam
```

<a id="sym-560390"></a>

## UPartyBeaconState::ShouldRespectCompetitiveIntegrity

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 442 · function

```
bool UPartyBeaconState::ShouldRespectCompetitiveIntegrity() const
```

AST · строки 442–442

```
442 Возвращает bRespectCompetitiveIntegrity
```

<a id="sym-560391"></a>

## UPartyBeaconState::GetMaxAvailableTeamSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 450 · prototype

```
UE_API int32 UPartyBeaconState::GetMaxAvailableTeamSize() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559143)

Комментарий исходника

```
Determine the maximum team size that can be accommodated based
on the current reservation slots occupied.

@return maximum team size that is currently available
```

<a id="sym-560392"></a>

## UPartyBeaconState::GetNumPlayersOnTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 459 · prototype

```
UE_API int32 UPartyBeaconState::GetNumPlayersOnTeam(int32 TeamIdx) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559144)

Комментарий исходника

```
Get the number of current players on a given team.

@param TeamIdx team of interest

@return The number of teams.
```

<a id="sym-560393"></a>

## UPartyBeaconState::GetTeamForCurrentPlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 468 · prototype

```
UE_API int32 UPartyBeaconState::GetTeamForCurrentPlayer(const FUniqueNetId & PlayerId) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559145)

Комментарий исходника

```
Get the team index for a given player

@param PlayerId uniqueid for the player of interest

@return team index for the given player, INDEX_NONE otherwise
```

<a id="sym-560394"></a>

## UPartyBeaconState::GetReservationTeamCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 475 · prototype

```
UE_API int32 UPartyBeaconState::GetReservationTeamCount() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559146)

Комментарий исходника

```
Get the amount of teams used by reservations

@return The number of teams that are used by reservations
```

<a id="sym-560395"></a>

## UPartyBeaconState::GetPlayersOnTeam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 485 · prototype

```
UE_API int32 UPartyBeaconState::GetPlayersOnTeam(int32 TeamIndex,TArray<FUniqueNetIdRepl> & TeamMembers) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559147)

Комментарий исходника

```
Get all the known players on a given team

@param TeamIndex valid team index to query
@param TeamMembers [out] array of unique ids found to be on the given team

@return number of players on team, 0 if invalid
```

<a id="sym-560396"></a>

## UPartyBeaconState::PlayerHasReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 494 · prototype

```
UE_API bool UPartyBeaconState::PlayerHasReservation(const FUniqueNetId & PlayerId) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559172)

Комментарий исходника

```
Does a given player id have an existing reservation

@param PlayerId uniqueid of the player to check

@return true if a reservation exists, false otherwise
```

<a id="sym-560397"></a>

## UPartyBeaconState::UpdateMemberPlatform

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 505 · prototype

```
UE_API bool UPartyBeaconState::UpdateMemberPlatform(const FUniqueNetIdRepl & PartyMember,const FString & PlatformName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559171)

Комментарий исходника

```
Updates the platform on an existing reservation
(Used when MMS does not set a platform when handing out a match assignment)

@param PlayerId uniqueid of the player to update
@param PlatformName platform to set new player as using

@return true if a reservation exists, false otherwise
```

<a id="sym-560398"></a>

## UPartyBeaconState::GetPlayerValidation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 516 · prototype

```
UE_API bool UPartyBeaconState::GetPlayerValidation(const FUniqueNetId & PlayerId,FString & OutValidation) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559173)

Комментарий исходника

```
Obtain player validation string from party reservation entry

@param PlayerId unique id of player to find validation in an existing reservation
@param OutValidation [out] validation string used when player requested a reservation

@return true if reservation exists for player
```

<a id="sym-560399"></a>

## UPartyBeaconState::GetPartyLeader

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 526 · prototype

```
UE_API bool UPartyBeaconState::GetPartyLeader(const FUniqueNetIdRepl & InPartyMemberId,FUniqueNetIdRepl & OutPartyLeaderId) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559174)

Комментарий исходника

```
Get the party leader for a given unique id

@param InPartyMemberId valid party member of some reservation looking for its leader
@param OutPartyLeaderId valid party leader id for the given party member if found, invalid if function returns false

@return true if a party leader was found for a given user id, false otherwise
```

<a id="sym-560400"></a>

## UPartyBeaconState::InitTeamArray

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 531 · prototype

```
UE_API void UPartyBeaconState::InitTeamArray()
```

[Разбор связанной реализации](symbols-0560.md#sym-559140)

Комментарий исходника

```
Randomly assign a team for the reservation configuring the beacon
```

<a id="sym-560401"></a>

## UPartyBeaconState::AreTeamsAvailable

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 539 · prototype

```
UE_API bool UPartyBeaconState::AreTeamsAvailable(const FPartyReservation & ReservationRequest) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559154)

Комментарий исходника

```
Determine if there are any teams that can fit the current party request.

@param ReservationRequest reservation request to fit
@return true if there are teams available, false otherwise
```

<a id="sym-560402"></a>

## UPartyBeaconState::CrossPlayAllowed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 548 · prototype

```
UE_API bool UPartyBeaconState::CrossPlayAllowed(const FPartyReservation & ReservationRequest) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559157)

Комментарий исходника

```
Perform a cross play compatible check for the new reservation against existing reservations

@param ReservationRequest new reservation to compare

@return true if there are no cross play restrictions, false otherwise
```

<a id="sym-560403"></a>

## UPartyBeaconState::HasCrossplayOptOutReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 553 · prototype

```
UE_API bool UPartyBeaconState::HasCrossplayOptOutReservation() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559155)

Комментарий исходника

```
@return true if there are cross play restrictions, false otherwise
```

<a id="sym-560404"></a>

## UPartyBeaconState::GetReservationPlatformCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 563 · prototype

```
UE_API int32 UPartyBeaconState::GetReservationPlatformCount(const FString & InPlatform,bool bIncludeMappedPlatforms) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559156)

Комментарий исходника

```
Get a count of all players for a given platform

@param InPlatform platform to get a count for
@param bIncludeMappedPlatforms true if we should include platforms that map to InPlatform (See FPartyBeaconCrossplayPlatformMapping)

@return number of players for a given platform
```

<a id="sym-560405"></a>

## UPartyBeaconState::GetTeamAssignment

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 572 · prototype

```
UE_API int32 UPartyBeaconState::GetTeamAssignment(const FPartyReservation & Party)
```

[Разбор связанной реализации](symbols-0560.md#sym-559151)

Комментарий исходника

```
Determine the team number for the given party reservation request.
Uses the list of current reservations to determine what teams have open slots.

@param PartyRequest the party reservation request received from the client beacon
@return index of the team to assign to all members of this party
```

<a id="sym-560406"></a>

## UPartyBeaconState::DumpReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 577 · prototype

```
UE_API void UPartyBeaconState::DumpReservations() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559176)

Комментарий исходника

```
Output current state of reservations to log
```

<a id="sym-560407"></a>

## UPartyBeaconState::ValidateNewPartyReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 587 · function

```
bool UPartyBeaconState::ValidateNewPartyReservation(const FPartyReservation & ReservationRequest)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 587–587

```
587 Возвращает true
```

<a id="sym-560408"></a>

## UPartyBeaconState::BestFitTeamAssignmentJiggle

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 641 · prototype

```
UE_API void UPartyBeaconState::BestFitTeamAssignmentJiggle()
```

[Разбор связанной реализации](symbols-0560.md#sym-559152)

Комментарий исходника

```
Arrange reservations to make the most room available on a single team
allowing larger parties to fit into this session
Since teams change, this shouldn't be used after the teams have been set in the game logic
```

<a id="sym-560409"></a>

## UPartyBeaconState::SanityCheckReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/PartyBeaconState.h, строка 647 · prototype

```
UE_API void UPartyBeaconState::SanityCheckReservations(const bool bIgnoreEmptyReservations) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559177)

Комментарий исходника

```
Check that our reservations are in a good state
@param bIgnoreEmptyReservations Whether we want to ignore empty reservations or not (because we intend to clean them up later)
```

<a id="sym-560410"></a>

## ToString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 37 · function

```
const TCHAR * ToString(ESpectatorClientRequestType RequestType)
```

AST · строки 37–63

```
39 Выбор ветви — switch (RequestType)
41   Ветка ESpectatorClientRequestType::NonePending
43     Возвращает TEXT("No Request Pending")
45   Ветка ESpectatorClientRequestType::ExistingSessionReservation
47     Возвращает TEXT("Existing Session Reservation")
49   Ветка ESpectatorClientRequestType::ReservationUpdate
51     Возвращает TEXT("Reservation Update")
53   Ветка ESpectatorClientRequestType::EmptyServerReservation
55     Возвращает TEXT("Empty Server Reservation")
57   Ветка ESpectatorClientRequestType::Reconnect
59     Возвращает TEXT("Reconnect Only")
62 Возвращает TEXT("")
```

<a id="sym-560411"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 70 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSpectatorReservationRequestComplete,ESpectatorReservationResult::Type)
```

Явное объявление · строки 70–70

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSpectatorReservationRequestComplete,ESpectatorReservationResult::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-560412"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 77 · prototype

```
DECLARE_DELEGATE_OneParam(FOnReservationCountUpdate,int32)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReservationCountUpdate,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-560413"></a>

## DECLARE_DELEGATE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 80 · prototype

```
DECLARE_DELEGATE(FOnReservationFull)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReservationFull). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-560414"></a>

## ASpectatorBeaconClient::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 91 · prototype

```
UE_API void ASpectatorBeaconClient::BeginDestroy()
```

[Разбор связанной реализации](symbols-0560.md#sym-559188)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-560415"></a>

## ASpectatorBeaconClient::OnConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 95 · prototype

```
UE_API void ASpectatorBeaconClient::OnConnected()
```

[Разбор связанной реализации](symbols-0560.md#sym-559193)

Комментарий исходника

```
~ Begin AOnlineBeaconClient Interface
```

<a id="sym-560416"></a>

## ASpectatorBeaconClient::OnFailure

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 96 · prototype

```
UE_API void ASpectatorBeaconClient::OnFailure()
```

[Разбор связанной реализации](symbols-0560.md#sym-559196)

<a id="sym-560417"></a>

## ASpectatorBeaconClient::RequestReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 110 · prototype

```
UE_API bool ASpectatorBeaconClient::RequestReservation(const FString & ConnectInfoStr,const FString & InSessionId,const FUniqueNetIdRepl & RequestingSpectator,const FPlayerReservation & Reservation)
```

[Разбор связанной реализации](symbols-0560.md#sym-559190)

Комментарий исходника

```
Sends a request to the remote host to allow the specified members to reserve space
in the host's session. Note this request is async.

@param ConnectInfoStr the URL of the server that the connection will be made to
@param InSessionId Id of the session expected to be found at this destination
@param RequestingSpectator the spectator that will be joining
@param Reservation the reservation for the spectator who wants to reserve space

@return true if the request able to be sent, false if it failed to send
```

<a id="sym-560418"></a>

## ASpectatorBeaconClient::RequestReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 122 · prototype

```
UE_API bool ASpectatorBeaconClient::RequestReservation(const FOnlineSessionSearchResult & DesiredHost,const FUniqueNetIdRepl & RequestingSpectator,const FPlayerReservation & Reservation)
```

[Разбор связанной реализации](symbols-0560.md#sym-559191)

Комментарий исходника

```
Sends a request to the remote host to allow the specified members to reserve space
in the host's session. Note this request is async.

@param DesiredHost a search result describing the server that the connection will be made to
@param RequestingSpectator the spectator that will be joining
@param Reservation the reservation for the spectator who wants to reserve space

@return true if the request able to be sent, false if it failed to send
```

<a id="sym-560419"></a>

## ASpectatorBeaconClient::CancelReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 128 · prototype

```
UE_API void ASpectatorBeaconClient::CancelReservation()
```

[Разбор связанной реализации](symbols-0560.md#sym-559192)

Комментарий исходника

```
Cancel an existing request to the remote host to revoke allocated space on the server.
Note this request is async.
```

<a id="sym-560420"></a>

## ASpectatorBeaconClient::ClientReservationResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 136 · prototype

```
UE_API void ASpectatorBeaconClient::ClientReservationResponse(ESpectatorReservationResult::Type ReservationResponse)
```

Комментарий исходника

```
Response from the host session after making a reservation request

@param ReservationResponse response from server
```

<a id="sym-560421"></a>

## ASpectatorBeaconClient::ClientCancelReservationResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 144 · prototype

```
UE_API void ASpectatorBeaconClient::ClientCancelReservationResponse(ESpectatorReservationResult::Type ReservationResponse)
```

Комментарий исходника

```
Response from the host session after making a cancellation request

@param ReservationResponse response from server
```

<a id="sym-560422"></a>

## ASpectatorBeaconClient::ClientSendReservationUpdates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 152 · prototype

```
UE_API void ASpectatorBeaconClient::ClientSendReservationUpdates(int32 NumRemainingReservations)
```

Комментарий исходника

```
Response from the host session that the reservation count has changed

@param NumRemainingReservations number of slots remaining until a full session
```

<a id="sym-560423"></a>

## ASpectatorBeaconClient::ClientSendReservationFull

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 156 · prototype

```
UE_API void ASpectatorBeaconClient::ClientSendReservationFull()
```

Комментарий исходника

```
Response from the host session that the reservation is full
```

<a id="sym-560424"></a>

## ASpectatorBeaconClient::OnReservationRequestComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 163 · function

```
FOnSpectatorReservationRequestComplete & ASpectatorBeaconClient::OnReservationRequestComplete()
```

Границы Ctags · строки 163–163

```
163 Возвращает ReservationRequestComplete
```

<a id="sym-560425"></a>

## ASpectatorBeaconClient::OnReservationCountUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 170 · function

```
FOnReservationCountUpdate & ASpectatorBeaconClient::OnReservationCountUpdate()
```

Границы Ctags · строки 170–170

```
170 Возвращает ReservationCountUpdate
```

<a id="sym-560426"></a>

## ASpectatorBeaconClient::OnReservationFull

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 173 · function

```
FOnReservationFull & ASpectatorBeaconClient::OnReservationFull()
```

Границы Ctags · строки 173–173

```
173 Возвращает ReservationFull
```

<a id="sym-560427"></a>

## ASpectatorBeaconClient::GetPendingReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 178 · function

```
const FSpectatorReservation & ASpectatorBeaconClient::GetPendingReservation() const
```

Границы Ctags · строки 178–178

```
178 Возвращает PendingReservation
```

<a id="sym-560428"></a>

## ASpectatorBeaconClient::ClearTimers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 218 · prototype

```
UE_API void ASpectatorBeaconClient::ClearTimers(bool bCallFailSafeIfNeeded)
```

[Разбор связанной реализации](symbols-0560.md#sym-559189)

Комментарий исходника

```
Clear out all the timer handles listed above
```

<a id="sym-560429"></a>

## ASpectatorBeaconClient::OnCancelledFailsafe

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 220 · prototype

```
UE_API void ASpectatorBeaconClient::OnCancelledFailsafe()
```

[Разбор связанной реализации](symbols-0560.md#sym-559194)

Комментарий исходника

```
Delegate triggered if the client doesn't hear from the server in time
```

<a id="sym-560430"></a>

## ASpectatorBeaconClient::OnCancelledComplete

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 222 · prototype

```
UE_API void ASpectatorBeaconClient::OnCancelledComplete()
```

[Разбор связанной реализации](symbols-0560.md#sym-559195)

Комментарий исходника

```
Delegate triggered when a cancel reservation request is complete
```

<a id="sym-560431"></a>

## ASpectatorBeaconClient::ProcessReservationResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 225 · prototype

```
UE_API void ASpectatorBeaconClient::ProcessReservationResponse(ESpectatorReservationResult::Type ReservationResponse)
```

[Разбор связанной реализации](symbols-0560.md#sym-559203)

Комментарий исходника

```
Process a response to our RequestReservation request to the server
```

<a id="sym-560432"></a>

## ASpectatorBeaconClient::ProcessCancelReservationResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 227 · prototype

```
UE_API void ASpectatorBeaconClient::ProcessCancelReservationResponse(ESpectatorReservationResult::Type ReservationResponse)
```

[Разбор связанной реализации](symbols-0560.md#sym-559206)

Комментарий исходника

```
Process a response to our CancelReservation request to the server
```

<a id="sym-560433"></a>

## ASpectatorBeaconClient::ProcessReservationUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 229 · prototype

```
UE_API void ASpectatorBeaconClient::ProcessReservationUpdate(int32 NumRemainingReservations)
```

[Разбор связанной реализации](symbols-0560.md#sym-559209)

Комментарий исходника

```
Process a response from the server with an update to the number of consumed reservations
```

<a id="sym-560434"></a>

## ASpectatorBeaconClient::ProcessReservationFull

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 231 · prototype

```
UE_API void ASpectatorBeaconClient::ProcessReservationFull()
```

[Разбор связанной реализации](symbols-0560.md#sym-559212)

Комментарий исходника

```
Process a response from the server that the reservation beacon is full
```

<a id="sym-560435"></a>

## ASpectatorBeaconClient::ServerReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 240 · prototype

```
UE_API void ASpectatorBeaconClient::ServerReservationRequest(const FString & SessionId,const FSpectatorReservation & Reservation)
```

Комментарий исходника

```
Tell the server about the reservation request being made

@param SessionId expected session id on the other end (must match)
@param Reservation pending reservation request to make with server
```

<a id="sym-560436"></a>

## ASpectatorBeaconClient::ServerCancelReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 248 · prototype

```
UE_API void ASpectatorBeaconClient::ServerCancelReservationRequest(const FUniqueNetIdRepl & Spectator)
```

Комментарий исходника

```
Tell the server to cancel a pending or existing reservation

@param Spectator id of the spectator for the reservation to cancel
```

<a id="sym-560437"></a>

## ASpectatorBeaconClient::DelayResponse

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconClient.h, строка 258 · prototype

```
UE_API FTimerHandle ASpectatorBeaconClient::DelayResponse(FTimerDelegate & Delegate,float Delay)
```

[Разбор связанной реализации](symbols-0560.md#sym-559213)

Комментарий исходника

```
Trigger the given delegate at a later time

@param Delegate function to call at a later date
@param Delay time to wait before calling function

@return handle in the timer system for this entry
```

<a id="sym-560438"></a>

## DECLARE_DELEGATE

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 19 · prototype

```
DECLARE_DELEGATE(FOnReservationUpdate)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReservationUpdate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-560439"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 26 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCancelationReceived,const FUniqueNetId &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCancelationReceived,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-560440"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 33 · prototype

```
DECLARE_DELEGATE_OneParam(FOnNewPlayerAdded,const FPlayerReservation &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNewPlayerAdded,const FPlayerReservation &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-560441"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 41 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnSpectatorValidatePlayers,const FPlayerReservation &)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnSpectatorValidatePlayers,const FPlayerReservation &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-560442"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 48 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSpectatorDuplicateReservation,const FSpectatorReservation &)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSpectatorDuplicateReservation,const FSpectatorReservation &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-560443"></a>

## ASpectatorBeaconHost::PostInitProperties

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 59 · prototype

```
UE_API void ASpectatorBeaconHost::PostInitProperties()
```

[Разбор связанной реализации](symbols-0560.md#sym-559215)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-560444"></a>

## ASpectatorBeaconHost::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 63 · prototype

```
UE_API void ASpectatorBeaconHost::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0560.md#sym-559218)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-560445"></a>

## ASpectatorBeaconHost::InitHostBeacon

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 77 · prototype

```
UE_API bool ASpectatorBeaconHost::InitHostBeacon(int32 InMaxReservations,FName InSessionName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559216)

Комментарий исходника

```
Initialize the spectator host beacon

@param InMaxReservation max number of reservations allowed
@param InSessionName name of session related to the beacon

@return true if successful created, false otherwise
```

<a id="sym-560446"></a>

## ASpectatorBeaconHost::InitFromBeaconState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 85 · prototype

```
UE_API bool ASpectatorBeaconHost::InitFromBeaconState(USpectatorBeaconState * PrevState)
```

[Разбор связанной реализации](symbols-0560.md#sym-559217)

Комментарий исходника

```
Initialize the spectator host beacon from a previous state/configuration
all existing reservations and configuration values are preserved

@return true if successful created, false otherwise
```

<a id="sym-560447"></a>

## ASpectatorBeaconHost::GetState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 90 · function

```
USpectatorBeaconState * ASpectatorBeaconHost::GetState() const
```

AST · строки 90–90

```
90 Возвращает State
```

<a id="sym-560448"></a>

## ASpectatorBeaconHost::HandlePlayerLogout

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 97 · prototype

```
UE_API void ASpectatorBeaconHost::HandlePlayerLogout(const FUniqueNetIdRepl & PlayerId)
```

[Разбор связанной реализации](symbols-0560.md#sym-559223)

Комментарий исходника

```
Notify the beacon of a player logout

@param PlayerId UniqueId of player logging out
```

<a id="sym-560449"></a>

## ASpectatorBeaconHost::GetReservationCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 105 · function

```
int32 ASpectatorBeaconHost::GetReservationCount() const
```

Возвращает результат State->GetReservationCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает State->GetReservationCount()
```

<a id="sym-560450"></a>

## ASpectatorBeaconHost::GetNumConsumedReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 112 · function

```
int32 ASpectatorBeaconHost::GetNumConsumedReservations() const
```

Возвращает результат State->GetNumConsumedReservations без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает State->GetNumConsumedReservations()
```

<a id="sym-560451"></a>

## ASpectatorBeaconHost::GetMaxReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 119 · function

```
int32 ASpectatorBeaconHost::GetMaxReservations() const
```

Возвращает результат State->GetMaxReservations без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает State->GetMaxReservations()
```

<a id="sym-560452"></a>

## ASpectatorBeaconHost::PlayerHasReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 128 · prototype

```
UE_API bool ASpectatorBeaconHost::PlayerHasReservation(const FUniqueNetId & PlayerId) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559224)

Комментарий исходника

```
Does a given player id have an existing reservation

@param PlayerId uniqueid of the player to check

@return true if a reservation exists, false otherwise
```

<a id="sym-560453"></a>

## ASpectatorBeaconHost::GetPlayerValidation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 139 · prototype

```
UE_API bool ASpectatorBeaconHost::GetPlayerValidation(const FUniqueNetId & PlayerId,FString & OutValidation) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559225)

Комментарий исходника

```
Obtain player validation string from spectator reservation entry

@param PlayerId unique id of player to find validation in an existing reservation
@param OutValidation [out] validation string used when player requested a reservation

@return true if reservation exists for player
```

<a id="sym-560454"></a>

## ASpectatorBeaconHost::AddSpectatorReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 148 · prototype

```
UE_API ESpectatorReservationResult::Type ASpectatorBeaconHost::AddSpectatorReservation(const FSpectatorReservation & ReservationRequest)
```

[Разбор связанной реализации](symbols-0560.md#sym-559226)

Комментарий исходника

```
Attempts to add a spectator reservation to the beacon

@param ReservationRequest reservation attempt

@return add attempt result
```

<a id="sym-560455"></a>

## ASpectatorBeaconHost::RemoveSpectatorReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 155 · prototype

```
UE_API ESpectatorReservationResult::Type ASpectatorBeaconHost::RemoveSpectatorReservation(const FUniqueNetIdRepl & Spectator)
```

[Разбор связанной реализации](symbols-0560.md#sym-559227)

Комментарий исходника

```
Attempts to remove a spectator reservation from the beacon

@param Spectator reservation owner
```

<a id="sym-560456"></a>

## ASpectatorBeaconHost::RegisterAuthTicket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 164 · prototype

```
UE_API void ASpectatorBeaconHost::RegisterAuthTicket(const FUniqueNetIdRepl & InSpectatorId,const FString & InAuthTicket)
```

[Разбор связанной реализации](symbols-0560.md#sym-559228)

Комментарий исходника

```
Register user auth ticket with the reservation system
Must have an existing reservation entry

@param InSpectatorId id of player logging in
@param InAuthTicket auth ticket reported by the user
```

<a id="sym-560457"></a>

## ASpectatorBeaconHost::ProcessReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 173 · prototype

```
UE_API void ASpectatorBeaconHost::ProcessReservationRequest(ASpectatorBeaconClient * Client,const FString & SessionId,const FSpectatorReservation & ReservationRequest)
```

[Разбор связанной реализации](symbols-0560.md#sym-559230)

Комментарий исходника

```
Handle a reservation request received from an incoming client

@param Client client beacon making the request
@param SessionId id of the session that is being checked
@param ReservationRequest payload of request
```

<a id="sym-560458"></a>

## ASpectatorBeaconHost::ProcessCancelReservationRequest

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 181 · prototype

```
UE_API void ASpectatorBeaconHost::ProcessCancelReservationRequest(ASpectatorBeaconClient * Client,const FUniqueNetIdRepl & Spectator)
```

[Разбор связанной реализации](symbols-0560.md#sym-559231)

Комментарий исходника

```
Handle a reservation cancellation request received from an incoming client

@param Client client beacon making the request
@param Spectator reservation owner
```

<a id="sym-560459"></a>

## ASpectatorBeaconHost::OnReservationsFull

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 191 · function

```
FOnReservationUpdate & ASpectatorBeaconHost::OnReservationsFull()
```

Границы Ctags · строки 191–191

```
191 Возвращает ReservationsFull
```

<a id="sym-560460"></a>

## ASpectatorBeaconHost::OnReservationChanged

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 196 · function

```
FOnReservationUpdate & ASpectatorBeaconHost::OnReservationChanged()
```

Границы Ctags · строки 196–196

```
196 Возвращает ReservationChanged
```

<a id="sym-560461"></a>

## ASpectatorBeaconHost::OnNewPlayerAdded

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 201 · function

```
FOnNewPlayerAdded & ASpectatorBeaconHost::OnNewPlayerAdded()
```

Границы Ctags · строки 201–201

```
201 Возвращает NewPlayerAddedDelegate
```

<a id="sym-560462"></a>

## ASpectatorBeaconHost::OnCancelationReceived

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 206 · function

```
FOnCancelationReceived & ASpectatorBeaconHost::OnCancelationReceived()
```

Границы Ctags · строки 206–206

```
206 Возвращает CancelationReceived
```

<a id="sym-560463"></a>

## ASpectatorBeaconHost::OnDuplicateReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 211 · function

```
FOnSpectatorDuplicateReservation & ASpectatorBeaconHost::OnDuplicateReservation()
```

Границы Ctags · строки 211–211

```
211 Возвращает DuplicateReservation
```

<a id="sym-560464"></a>

## ASpectatorBeaconHost::OnValidatePlayers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 216 · function

```
FOnSpectatorValidatePlayers & ASpectatorBeaconHost::OnValidatePlayers()
```

Границы Ctags · строки 216–216

```
216 Возвращает ValidatePlayers
```

<a id="sym-560465"></a>

## ASpectatorBeaconHost::DumpReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 221 · prototype

```
UE_API void ASpectatorBeaconHost::DumpReservations() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559232)

Комментарий исходника

```
Output current state of reservations to log
```

<a id="sym-560466"></a>

## ASpectatorBeaconHost::GetSpectatorBeaconHostClass

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 258 · function

```
TSubclassOf<USpectatorBeaconState> ASpectatorBeaconHost::GetSpectatorBeaconHostClass() const
```

Возвращает результат USpectatorBeaconState::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает USpectatorBeaconState::StaticClass()
```

<a id="sym-560467"></a>

## ASpectatorBeaconHost::SendReservationUpdates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 263 · prototype

```
UE_API void ASpectatorBeaconHost::SendReservationUpdates()
```

[Разбор связанной реализации](symbols-0560.md#sym-559219)

Комментарий исходника

```
Update clients with current reservation information
```

<a id="sym-560468"></a>

## ASpectatorBeaconHost::NewPlayerAdded

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 270 · prototype

```
UE_API void ASpectatorBeaconHost::NewPlayerAdded(const FPlayerReservation & NewPlayer)
```

[Разбор связанной реализации](symbols-0560.md#sym-559220)

Комментарий исходника

```
Handle a newly added player

@param NewPlayer reservation of newly joining player
```

<a id="sym-560469"></a>

## ASpectatorBeaconHost::DoesSessionMatch

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 279 · prototype

```
UE_API bool ASpectatorBeaconHost::DoesSessionMatch(const FString & SessionId) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559229)

Комментарий исходника

```
Does the session match the one associated with this beacon

@param SessionId session to compare

@return true if the session matches, false otherwise
```

<a id="sym-560470"></a>

## ASpectatorBeaconHost::NotifyReservationEventNextFrame

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconHost.h, строка 281 · prototype

```
UE_API void ASpectatorBeaconHost::NotifyReservationEventNextFrame(FOnReservationUpdate & ReservationEvent)
```

[Разбор связанной реализации](symbols-0560.md#sym-559221)

<a id="sym-560471"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSpectatorBeacon,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-560472"></a>

## ESpectatorReservationResult::ToString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 56 · function

```
const TCHAR * ESpectatorReservationResult::ToString(ESpectatorReservationResult::Type SessionType)
```

AST · строки 56–126

```
58 Выбор ветви — switch (SessionType)
60   Ветка NoResult
62     Возвращает TEXT("No outstanding request")
64   Ветка RequestPending
66     Возвращает TEXT("Pending Request")
68   Ветка GeneralError
70     Возвращает TEXT("General Error")
72   Ветка SpectatorLimitReached
74     Возвращает TEXT("Spectator Limit Reached")
76   Ветка IncorrectPlayerCount
78     Возвращает TEXT("Incorrect Player Count")
80   Ветка RequestTimedOut
82     Возвращает TEXT("Request Timed Out")
84   Ветка ReservationDuplicate
86     Возвращает TEXT("Reservation Duplicate")
88   Ветка ReservationNotFound
90     Возвращает TEXT("Reservation Not Found")
92   Ветка ReservationAccepted
94     Возвращает TEXT("Reservation Accepted")
96   Ветка ReservationDenied
98     Возвращает TEXT("Reservation Denied")
100   Ветка ReservationDenied_CrossPlayRestriction
102     Возвращает TEXT("Reservation Denied CrossPlayRestriction")
104   Ветка ReservationDenied_Banned
106     Возвращает TEXT("Reservation Banned")
108   Ветка ReservationRequestCanceled
110     Возвращает TEXT("Request Canceled")
112   Ветка ReservationInvalid
114     Возвращает TEXT("Invalid reservation")
116   Ветка BadSessionId
118     Возвращает TEXT("Bad Session Id")
120   Ветка ReservationDenied_ContainsExistingPlayers
122     Возвращает TEXT("Reservation Contains Existing Players")
125 Возвращает TEXT("")
```

<a id="sym-560473"></a>

## ESpectatorReservationResult::GetDisplayString

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 128 · function

```
FText ESpectatorReservationResult::GetDisplayString(ESpectatorReservationResult::Type Response)
```

AST · строки 128–158

```
130 Выбор ветви — switch (Response)
132   Ветка ESpectatorReservationResult::IncorrectPlayerCount
133   Ветка ESpectatorReservationResult::SpectatorLimitReached
134     Возвращает NSLOCTEXT("ESpectatorReservationResult", "FullGame", "Game full")
135   Ветка ESpectatorReservationResult::RequestTimedOut
136     Возвращает NSLOCTEXT("ESpectatorReservationResult", "NoResponse", "No response")
137   Ветка ESpectatorReservationResult::ReservationDenied
138     Возвращает NSLOCTEXT("ESpectatorReservationResult", "DeniedResponse", "Not accepting connections")
139   Ветка ESpectatorReservationResult::ReservationDenied_Banned
140     Возвращает NSLOCTEXT("ESpectatorReservationResult", "BannedResponse", "Player Banned")
141   Ветка ESpectatorReservationResult::GeneralError
142     Возвращает NSLOCTEXT("ESpectatorReservationResult", "GeneralError", "Unknown Error")
143   Ветка ESpectatorReservationResult::ReservationNotFound
144     Возвращает NSLOCTEXT("ESpectatorReservationResult", "ReservationNotFound", "No Reservation")
145   Ветка ESpectatorReservationResult::ReservationAccepted
146     Возвращает NSLOCTEXT("ESpectatorReservationResult", "Accepted", "Accepted")
147   Ветка ESpectatorReservationResult::ReservationDuplicate
148     Возвращает NSLOCTEXT("ESpectatorReservationResult", "DuplicateReservation", "Duplicate reservation detected")
149   Ветка ESpectatorReservationResult::ReservationInvalid
150     Возвращает NSLOCTEXT("ESpectatorReservationResult", "InvalidReservation", "Bad reservation request")
151   Ветка ESpectatorReservationResult::ReservationDenied_ContainsExistingPlayers
152     Возвращает NSLOCTEXT("ESpectatorReservationResult", "ContainsExistingPlayers", "Spectator already in session")
153   Ветка ESpectatorReservationResult::NoResult
154   Ветка ESpectatorReservationResult::BadSessionId
155   Ветка default
156     Возвращает FText::GetEmpty()
```

<a id="sym-560474"></a>

## FSpectatorReservation::FSpectatorReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 167 · function

```
GENERATED_USTRUCT_BODY () FSpectatorReservation::FSpectatorReservation()
```

AST · строки 167–168

```
168 Пустое тело функции.
```

<a id="sym-560475"></a>

## FSpectatorReservation::IsValid

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 180 · prototype

```
UE_API bool FSpectatorReservation::IsValid(bool bIsValidationStrRequired=true) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559234)

Комментарий исходника

```
Is this data well formed
```

<a id="sym-560476"></a>

## FSpectatorReservation::Dump

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 183 · prototype

```
UE_API void FSpectatorReservation::Dump() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559235)

Комментарий исходника

```
Dump this reservation to log
```

<a id="sym-560477"></a>

## USpectatorBeaconState::InitState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 205 · prototype

```
UE_API bool USpectatorBeaconState::InitState(int32 InMaxReservations,FName InSessionName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559237)

Комментарий исходника

```
Initialize this state object

@param InTeamCount number of teams to make room for
@param InTeamSize size of each team
@param InMaxReservation max number of reservations allowed
@param InSessionName name of session related to the beacon
@param InForceTeamNum team to force players on if applicable (usually only 1 team games)

@return true if successful created, false otherwise
```

<a id="sym-560478"></a>

## USpectatorBeaconState::AddReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 214 · prototype

```
UE_API bool USpectatorBeaconState::AddReservation(const FSpectatorReservation & ReservationRequest)
```

[Разбор связанной реализации](symbols-0560.md#sym-559242)

Комментарий исходника

```
Add a reservation to the beacon state, tries to assign a team

@param ReservationRequest reservation to possibly add to this state

@return true if successful, false otherwise
```

<a id="sym-560479"></a>

## USpectatorBeaconState::RemoveReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 223 · prototype

```
UE_API bool USpectatorBeaconState::RemoveReservation(const FUniqueNetIdRepl & Spectator)
```

[Разбор связанной реализации](symbols-0560.md#sym-559243)

Комментарий исходника

```
Remove an entire reservation from this state object

@param Spectator player holding reservation

@return true if successful, false if reservation not found
```

<a id="sym-560480"></a>

## USpectatorBeaconState::RegisterAuthTicket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 232 · prototype

```
UE_API void USpectatorBeaconState::RegisterAuthTicket(const FUniqueNetIdRepl & InSpectatorId,const FString & InAuthTicket)
```

[Разбор связанной реализации](symbols-0560.md#sym-559244)

Комментарий исходника

```
Register user auth ticket with the reservation system
Must have an existing reservation entry

@param InSpectatorId id of player logging in
@param InAuthTicket auth ticket reported by the user
```

<a id="sym-560481"></a>

## USpectatorBeaconState::RemovePlayer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 241 · prototype

```
UE_API bool USpectatorBeaconState::RemovePlayer(const FUniqueNetIdRepl & PlayerId)
```

[Разбор связанной реализации](symbols-0560.md#sym-559245)

Комментарий исходника

```
Remove a single player from their reservation

PlayerId player to remove

@return true if player found and removed, false otherwise
```

<a id="sym-560482"></a>

## USpectatorBeaconState::GetSessionName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 246 · function

```
FName USpectatorBeaconState::GetSessionName() const
```

AST · строки 246–246

```
246 Возвращает SessionName
```

<a id="sym-560483"></a>

## USpectatorBeaconState::GetReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 251 · function

```
TArray<FSpectatorReservation> & USpectatorBeaconState::GetReservations()
```

Границы Ctags · строки 251–251

```
251 Возвращает Reservations
```

<a id="sym-560484"></a>

## USpectatorBeaconState::GetExistingReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 260 · prototype

```
UE_API int32 USpectatorBeaconState::GetExistingReservation(const FUniqueNetIdRepl & Spectator) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559246)

Комментарий исходника

```
Get an existing reservation for a given spectator

@param Spectator UniqueId of spectator for a reservation

@return index of reservation, INDEX_NONE otherwise
```

<a id="sym-560485"></a>

## USpectatorBeaconState::GetReservationCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 268 · function

```
int32 USpectatorBeaconState::GetReservationCount() const
```

Возвращает результат Reservations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает Reservations.Num()
```

<a id="sym-560486"></a>

## USpectatorBeaconState::GetMaxReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 273 · function

```
int32 USpectatorBeaconState::GetMaxReservations() const
```

AST · строки 273–273

```
273 Возвращает MaxReservations
```

<a id="sym-560487"></a>

## USpectatorBeaconState::GetRemainingReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 278 · function

```
int32 USpectatorBeaconState::GetRemainingReservations() const
```

AST · строки 278–278

```
278 Возвращает MaxReservations - NumConsumedReservations
```

<a id="sym-560488"></a>

## USpectatorBeaconState::GetNumConsumedReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 283 · function

```
int32 USpectatorBeaconState::GetNumConsumedReservations() const
```

AST · строки 283–283

```
283 Возвращает NumConsumedReservations
```

<a id="sym-560489"></a>

## USpectatorBeaconState::DoesReservationFit

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 292 · prototype

```
UE_API bool USpectatorBeaconState::DoesReservationFit(const FSpectatorReservation & ReservationRequest) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559241)

Комментарий исходника

```
Determine if this reservation fits all rules for fitting in the game

@param ReservationRequest reservation to test for

@return true if reservation can be added to this state, false otherwise
```

<a id="sym-560490"></a>

## USpectatorBeaconState::IsBeaconFull

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 297 · function

```
bool USpectatorBeaconState::IsBeaconFull() const
```

Результат определяет оператор == для левого операнда NumConsumedReservations и правого операнда MaxReservations.

AST · строки 297–297

```
297 Возвращает NumConsumedReservations == MaxReservations
```

<a id="sym-560491"></a>

## USpectatorBeaconState::PlayerHasReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 306 · prototype

```
UE_API bool USpectatorBeaconState::PlayerHasReservation(const FUniqueNetId & PlayerId) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559248)

Комментарий исходника

```
Does a given player id have an existing reservation

@param PlayerId uniqueid of the player to check

@return true if a reservation exists, false otherwise
```

<a id="sym-560492"></a>

## USpectatorBeaconState::UpdateMemberPlatform

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 317 · prototype

```
UE_API bool USpectatorBeaconState::UpdateMemberPlatform(const FUniqueNetIdRepl & Spectator,const FString & PlatformName)
```

[Разбор связанной реализации](symbols-0560.md#sym-559247)

Комментарий исходника

```
Updates the platform on an existing reservation
(Used when MMS does not set a platform when handing out a match assignment)

@param PlayerId uniqueid of the player to update
@param PlatformName platform to set new player as using

@return true if a reservation exists, false otherwise
```

<a id="sym-560493"></a>

## USpectatorBeaconState::GetPlayerValidation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 328 · prototype

```
UE_API bool USpectatorBeaconState::GetPlayerValidation(const FUniqueNetId & PlayerId,FString & OutValidation) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559249)

Комментарий исходника

```
Obtain player validation string from spectator reservation entry

@param PlayerId unique id of player to find validation in an existing reservation
@param OutValidation [out] validation string used when player requested a reservation

@return true if reservation exists for player
```

<a id="sym-560494"></a>

## USpectatorBeaconState::CrossPlayAllowed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 337 · prototype

```
UE_API bool USpectatorBeaconState::CrossPlayAllowed(const FSpectatorReservation & ReservationRequest) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559240)

Комментарий исходника

```
Perform a cross play compatible check for the new reservation against existing reservations

@param ReservationRequest new reservation to compare

@return true if there are no cross play restrictions, false otherwise
```

<a id="sym-560495"></a>

## USpectatorBeaconState::HasCrossplayOptOutReservation

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 342 · prototype

```
UE_API bool USpectatorBeaconState::HasCrossplayOptOutReservation() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559238)

Комментарий исходника

```
@return true if there are cross play restrictions, false otherwise
```

<a id="sym-560496"></a>

## USpectatorBeaconState::GetReservationPlatformCount

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 351 · prototype

```
UE_API int32 USpectatorBeaconState::GetReservationPlatformCount(const FString & InPlatform) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559239)

Комментарий исходника

```
Get a count of all players for a given platform

@param InPlatform platform to get a count for

@return number of players for a given platform
```

<a id="sym-560497"></a>

## USpectatorBeaconState::DumpReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 356 · prototype

```
UE_API void USpectatorBeaconState::DumpReservations() const
```

[Разбор связанной реализации](symbols-0560.md#sym-559250)

Комментарий исходника

```
Output current state of reservations to log
```

<a id="sym-560498"></a>

## USpectatorBeaconState::SanityCheckReservations

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/SpectatorBeaconState.h, строка 383 · prototype

```
UE_API void USpectatorBeaconState::SanityCheckReservations(const bool bIgnoreEmptyReservations) const
```

[Разбор связанной реализации](symbols-0560.md#sym-559251)

Комментарий исходника

```
Check that our reservations are in a good state
@param bIgnoreEmptyReservations Whether we want to ignore empty reservations or not (because we intend to clean them up later)
```

<a id="sym-560499"></a>

## BeaconUnitTest::ENUM_CLASS_FLAGS

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 38 · prototype

```
BeaconUnitTest::ENUM_CLASS_FLAGS(ESocketFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-560500"></a>

## BeaconUnitTest::ENUM_CLASS_FLAGS

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 50 · prototype

```
BeaconUnitTest::ENUM_CLASS_FLAGS(ETickFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-560501"></a>

## BeaconUnitTest::FTestPrerequisites::~FTestPrerequisites

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 215 · prototype

```
BeaconUnitTest::FTestPrerequisites::~FTestPrerequisites()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-560502"></a>

## BeaconUnitTest::FTestPrerequisites::TryCreate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 217 · prototype

```
TSharedPtr<FTestPrerequisites> BeaconUnitTest::FTestPrerequisites::TryCreate()
```

[Разбор связанной реализации](symbols-0560.md#sym-559525)

<a id="sym-560503"></a>

## BeaconUnitTest::FTestPrerequisites::Get

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 218 · prototype

```
TSharedPtr<FTestPrerequisites> BeaconUnitTest::FTestPrerequisites::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-560504"></a>

## BeaconUnitTest::FTestPrerequisites::GetActiveTestStats

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 220 · prototype

```
FTestStats * BeaconUnitTest::FTestPrerequisites::GetActiveTestStats()
```

[Разбор связанной реализации](symbols-0560.md#sym-559523)

<a id="sym-560505"></a>

## BeaconUnitTest::FTestPrerequisites::GetActiveTestConfig

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 221 · prototype

```
const FTestConfig * BeaconUnitTest::FTestPrerequisites::GetActiveTestConfig()
```

[Разбор связанной реализации](symbols-0560.md#sym-559524)

<a id="sym-560506"></a>

## BeaconUnitTest::FTestPrerequisites::BindNetEncryptionDelegates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 223 · prototype

```
void BeaconUnitTest::FTestPrerequisites::BindNetEncryptionDelegates()
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560507"></a>

## BeaconUnitTest::FTestPrerequisites::UnbindNetEncryptionDelegates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 224 · prototype

```
void BeaconUnitTest::FTestPrerequisites::UnbindNetEncryptionDelegates()
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560508"></a>

## BeaconUnitTest::FTestPrerequisites::GetWorld

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 226 · function

```
UWorld * BeaconUnitTest::FTestPrerequisites::GetWorld() const
```

Возвращает результат World.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает World.Get()
```

<a id="sym-560509"></a>

## BeaconUnitTest::FTestPrerequisites::GetStats

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 231 · function

```
FTestStats & BeaconUnitTest::FTestPrerequisites::GetStats()
```

Границы Ctags · строки 231–234

```
233 Возвращает Stats
```

<a id="sym-560510"></a>

## BeaconUnitTest::FTestPrerequisites::GetStats

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 236 · function

```
const FTestStats & BeaconUnitTest::FTestPrerequisites::GetStats() const
```

Границы Ctags · строки 236–239

```
238 Возвращает Stats
```

<a id="sym-560511"></a>

## BeaconUnitTest::FTestPrerequisites::GetConfig

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 241 · function

```
FTestConfig & BeaconUnitTest::FTestPrerequisites::GetConfig()
```

Границы Ctags · строки 241–244

```
243 Возвращает Config
```

<a id="sym-560512"></a>

## BeaconUnitTest::FTestPrerequisites::GetConfig

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 246 · function

```
const FTestConfig & BeaconUnitTest::FTestPrerequisites::GetConfig() const
```

Границы Ctags · строки 246–249

```
248 Возвращает Config
```

<a id="sym-560513"></a>

## BeaconUnitTest::FTestPrerequisites::FTestPrerequisites

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 252 · prototype

```
BeaconUnitTest::FTestPrerequisites::FTestPrerequisites()
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-560514"></a>

## BeaconUnitTest::SetSocketFlags

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 263 · prototype

```
bool BeaconUnitTest::SetSocketFlags(AOnlineBeacon * OnlineBeacon,ESocketFlags Flags)
```

[Разбор связанной реализации](symbols-0560.md#sym-559526)

Комментарий исходника

```
Adjust the socket flags for a beacon unit test socket associated with an online beacon.
When send or receive are disabled pending messages will be queued. The messages will be dispatched on the following tick after re-enabling the channel.
```

<a id="sym-560515"></a>

## BeaconUnitTest::SetTimeoutsEnabled

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 265 · prototype

```
bool BeaconUnitTest::SetTimeoutsEnabled(AOnlineBeacon * OnlineBeacon,bool bEnabled)
```

[Разбор связанной реализации](symbols-0560.md#sym-559527)

<a id="sym-560516"></a>

## BeaconUnitTest::ConfigureBeacon

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 267 · prototype

```
bool BeaconUnitTest::ConfigureBeacon(const FTestPrerequisites & Prerequisites,AOnlineBeacon * OnlineBeacon)
```

[Разбор связанной реализации](symbols-0560.md#sym-559528)

<a id="sym-560517"></a>

## BeaconUnitTest::ConfigureBeaconNetDriver

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 269 · prototype

```
bool BeaconUnitTest::ConfigureBeaconNetDriver(const FTestPrerequisites & Prerequisites,AOnlineBeacon * OnlineBeacon,TSharedPtr<FNetworkStats> * OutStats)
```

[Разбор связанной реализации](symbols-0560.md#sym-559529)

<a id="sym-560518"></a>

## BeaconUnitTest::InitClientForUser

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 274 · prototype

```
bool BeaconUnitTest::InitClientForUser(const FTestPrerequisites & Prerequisites,AOnlineBeaconClient * OnlineBeaconClient,const FUniqueNetIdRef & User)
```

[Разбор связанной реализации](symbols-0560.md#sym-559530)

Комментарий исходника

```
Helper to initialize the connection for a beacon client and overriding the default UserId.
```

<a id="sym-560519"></a>

## BeaconUnitTest::GetBeaconClientForUser

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 279 · prototype

```
AOnlineBeaconClient * BeaconUnitTest::GetBeaconClientForUser(AOnlineBeaconHostObject * HostObject,const FUniqueNetIdRef & User)
```

[Разбор связанной реализации](symbols-0560.md#sym-559531)

Комментарий исходника

```
Helper to get the hosts version of the client beacon actor for the specified user.
```

<a id="sym-560520"></a>

## BeaconUnitTest::TickOnce

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 285 · prototype

```
bool BeaconUnitTest::TickOnce(const FTestPrerequisites & Prerequisites,ETickFlags Flags=ETickFlags::None)
```

[Разбор связанной реализации](symbols-0560.md#sym-559533)

Комментарий исходника

```
Tick the unit test world one time to progress network state.
```

<a id="sym-560521"></a>

## BeaconUnitTest::TickUntilConnectionInitialized

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 290 · prototype

```
bool BeaconUnitTest::TickUntilConnectionInitialized(const FTestPrerequisites & Prerequisites,AOnlineBeaconClient * OnlineBeaconClient,ETickFlags Flags=ETickFlags::None)
```

[Разбор связанной реализации](symbols-0560.md#sym-559534)

Комментарий исходника

```
Tick the unit test world until the beacon client connection has completed the packet handler handshake.
```

<a id="sym-560522"></a>

## BeaconUnitTest::TickUntilControlMessageReceived

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 295 · prototype

```
bool BeaconUnitTest::TickUntilControlMessageReceived(const FTestPrerequisites & Prerequisites,const FNetworkStats & Stats,ETickFlags Flags=ETickFlags::None)
```

[Разбор связанной реализации](symbols-0560.md#sym-559536)

Комментарий исходника

```
Tick the unit test world until the beacon client has changed its status to 'Closed' or 'Invalid'.
```

<a id="sym-560523"></a>

## BeaconUnitTest::TickUntilConnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 300 · prototype

```
bool BeaconUnitTest::TickUntilConnected(const FTestPrerequisites & Prerequisites,AOnlineBeaconClient * OnlineBeaconClient,ETickFlags Flags=ETickFlags::None)
```

[Разбор связанной реализации](symbols-0560.md#sym-559538)

Комментарий исходника

```
Tick the unit test world until the beacon client has changed its status to 'Open'.
```

<a id="sym-560524"></a>

## BeaconUnitTest::TickUntilDisconnected

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 305 · prototype

```
bool BeaconUnitTest::TickUntilDisconnected(const FTestPrerequisites & Prerequisites,AOnlineBeaconClient * OnlineBeaconClient,ETickFlags Flags=ETickFlags::None)
```

[Разбор связанной реализации](symbols-0560.md#sym-559540)

Комментарий исходника

```
Tick the unit test world until the beacon client has changed its status to 'Closed' or 'Invalid'.
```

<a id="sym-560525"></a>

## BeaconUnitTest::TickUntilTimeoutElapsed

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 310 · prototype

```
bool BeaconUnitTest::TickUntilTimeoutElapsed(const FTestPrerequisites & Prerequisite,ETickFlags Flags=ETickFlags::None)
```

[Разбор связанной реализации](symbols-0560.md#sym-559542)

Комментарий исходника

```
Tick the unit test world until the network timeout has elapsed.
```

<a id="sym-560526"></a>

## BeaconUnitTest::TickUntil

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 316 · function

```
bool BeaconUnitTest::TickUntil(const FTestPrerequisites & Prerequisites,FPredicate Predicate,ETickFlags Flags=ETickFlags::None)
```

AST · строки 316–333

```
318 Объявляет — constexpr uint32 MaxIterations = 64;
319 Цикл — for (uint32 i = 0; i < MaxIterations; ++i)
321   Если (Predicate())
323     Возвращает true
326   Если (!TickOnce(Prerequisites, Flags))
328     Возвращает false
332 Возвращает false
```

<a id="sym-560527"></a>

## BeaconUnitTest::SetTimerForNextFrame

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 340 · function

```
bool BeaconUnitTest::SetTimerForNextFrame(UWorld * World,uint64 RequestingFrame,TCallback Callback)
```

AST · строки 340–361

```
342 Если (ensure(World))
344   Вызывает World->GetTimerManager().SetTimerForNextTick([World, RequestingFrame, Callback]() { if (RequestingFrame < GFrameCounter) { Callback(); } else { // callback was signaled too early. SetTimerForNextFrame(World, RequestingFrame, Callback); } })
357   Возвращает true
360 Возвращает false
```

<a id="sym-560528"></a>

## BeaconUnitTest::SetTimerForNextFrame::__anon93c520d60102

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/Tests/OnlineBeaconUnitTestUtils.h, строка 345 · function

```
BeaconUnitTest::SetTimerForNextFrame::__anon93c520d60102()
```

Лямбда AST · строки 345–355

```
344 Захват лямбды — [World, RequestingFrame, Callback]
346 Если (RequestingFrame < GFrameCounter)
348   Вызывает Callback()
350 Иначе
353   Вызывает SetTimerForNextFrame(World, RequestingFrame, Callback)
```

<a id="sym-560529"></a>

## FLocalVoiceData::FLocalVoiceData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 31 · function

```
FLocalVoiceData::FLocalVoiceData()
```

AST · строки 31–34

```
31 Инициализирует — : VoiceRemainderSize(0)
33 Пустое тело функции.
```

<a id="sym-560530"></a>

## FRemoteTalkerDataImpl::FRemoteTalkerDataImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 60 · prototype

```
UE_API FRemoteTalkerDataImpl::FRemoteTalkerDataImpl()
```

[Разбор связанной реализации](symbols-0560.md#sym-559992)

<a id="sym-560531"></a>

## FRemoteTalkerDataImpl::FRemoteTalkerDataImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 62 · prototype

```
UE_API FRemoteTalkerDataImpl::FRemoteTalkerDataImpl(const FRemoteTalkerDataImpl & Other)
```

[Разбор связанной реализации](symbols-0560.md#sym-559993)

Комментарий исходника

```
Required for TMap FindOrAdd()
```

<a id="sym-560532"></a>

## FRemoteTalkerDataImpl::FRemoteTalkerDataImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 63 · prototype

```
UE_API FRemoteTalkerDataImpl::FRemoteTalkerDataImpl(FRemoteTalkerDataImpl && Other)
```

[Разбор связанной реализации](symbols-0560.md#sym-559994)

<a id="sym-560533"></a>

## FRemoteTalkerDataImpl::~FRemoteTalkerDataImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 64 · prototype

```
UE_API FRemoteTalkerDataImpl::~FRemoteTalkerDataImpl()
```

[Разбор связанной реализации](symbols-0560.md#sym-559995)

<a id="sym-560534"></a>

## FRemoteTalkerDataImpl::Reset

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 67 · prototype

```
UE_API void FRemoteTalkerDataImpl::Reset()
```

[Разбор связанной реализации](symbols-0560.md#sym-559996)

Комментарий исходника

```
Reset the talker after long periods of silence
```

<a id="sym-560535"></a>

## FRemoteTalkerDataImpl::Cleanup

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 69 · prototype

```
UE_API void FRemoteTalkerDataImpl::Cleanup()
```

[Разбор связанной реализации](symbols-0560.md#sym-559997)

Комментарий исходника

```
Cleanup the talker before unregistration
```

<a id="sym-560536"></a>

## FVoiceEndpoint::FVoiceEndpoint

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 107 · prototype

```
FVoiceEndpoint::FVoiceEndpoint(const FString & InEndpointName,float InSampleRate,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-0561.md#sym-560032)

<a id="sym-560537"></a>

## FVoiceEndpoint::~FVoiceEndpoint

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 108 · prototype

```
FVoiceEndpoint::~FVoiceEndpoint()
```

[Разбор связанной реализации](symbols-0561.md#sym-560033)

<a id="sym-560538"></a>

## FVoiceEndpoint::PatchInOutput

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 110 · prototype

```
void FVoiceEndpoint::PatchInOutput(Audio::FPatchOutputStrongPtr & InOutput)
```

[Разбор связанной реализации](symbols-0561.md#sym-560034)

<a id="sym-560539"></a>

## FVoiceEndpoint::OnProcessAudioStream

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 114 · prototype

```
bool FVoiceEndpoint::OnProcessAudioStream(Audio::AlignedFloatBuffer & OutputBuffer)
```

Комментарий исходника

```
Begin of IAudioMixer overrides
```

<a id="sym-560540"></a>

## FVoiceEndpoint::OnAudioStreamShutdown

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 115 · prototype

```
void FVoiceEndpoint::OnAudioStreamShutdown()
```

[Разбор связанной реализации](symbols-0561.md#sym-560036)

<a id="sym-560541"></a>

## FVoiceEngineImpl::FVoiceSerializeHelper::FVoiceSerializeHelper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 141 · function

```
FVoiceEngineImpl::FVoiceSerializeHelper::FVoiceSerializeHelper()
```

AST · строки 141–143

```
141 Инициализирует — : VoiceEngine(nullptr)
143 Пустое тело функции.
```

<a id="sym-560542"></a>

## FVoiceEngineImpl::FVoiceSerializeHelper::FVoiceSerializeHelper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 147 · function

```
FVoiceEngineImpl::FVoiceSerializeHelper::FVoiceSerializeHelper(FVoiceEngineImpl * InVoiceEngine)
```

AST · строки 147–149

```
147 Инициализирует — : VoiceEngine(InVoiceEngine)
149 Пустое тело функции.
```

<a id="sym-560543"></a>

## FVoiceEngineImpl::FVoiceSerializeHelper::~FVoiceSerializeHelper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 150 · prototype

```
FVoiceEngineImpl::FVoiceSerializeHelper::~FVoiceSerializeHelper()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-560544"></a>

## FVoiceEngineImpl::FVoiceSerializeHelper::AddReferencedObjects

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 153 · function

```
void FVoiceEngineImpl::FVoiceSerializeHelper::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 153–164

```
156 Цикл — for (FRemoteTalkerData::TIterator It(VoiceEngine->RemoteTalkerBuffers); It; ++It)
158   Объявляет — FRemoteTalkerDataImpl& RemoteData = It.Value();
159   Если (auto& VoipSynthComponent = RemoteData.VoipSynthComponent; VoipSynthComponent.GetEvenIfUnreachable())
161     Вызывает Collector.AddReferencedObject(VoipSynthComponent)
```

<a id="sym-560545"></a>

## FVoiceEngineImpl::FVoiceSerializeHelper::GetReferencerName

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 165 · function

```
FString FVoiceEngineImpl::FVoiceSerializeHelper::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FVoiceEngineImpl::FVoiceSerializeHelper". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает TEXT("FVoiceEngineImpl::FVoiceSerializeHelper")
```

<a id="sym-560546"></a>

## FVoiceEngineImpl::IsOwningUser

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 228 · function

```
bool FVoiceEngineImpl::IsOwningUser(uint32 UserIndex)
```

AST · строки 228–231

```
230 Возвращает UserIndex >= 0 && UserIndex < MAX_SPLITSCREEN_TALKERS && OwningUserIndex == UserIndex
```

<a id="sym-560547"></a>

## FVoiceEngineImpl::StartRecording

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 234 · prototype

```
UE_API void FVoiceEngineImpl::StartRecording() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560002)

Комментарий исходника

```
Start capturing voice data
```

<a id="sym-560548"></a>

## FVoiceEngineImpl::StopRecording

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 237 · prototype

```
UE_API void FVoiceEngineImpl::StopRecording() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560003)

Комментарий исходника

```
Stop capturing voice data
```

<a id="sym-560549"></a>

## FVoiceEngineImpl::StoppedRecording

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 240 · prototype

```
UE_API void FVoiceEngineImpl::StoppedRecording() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560004)

Комментарий исходника

```
Called when "last half second" is over
```

<a id="sym-560550"></a>

## FVoiceEngineImpl::IsRecording

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 243 · function

```
bool FVoiceEngineImpl::IsRecording() const
```

AST · строки 243–243

```
243 Возвращает bIsCapturing || bPendingFinalCapture
```

<a id="sym-560551"></a>

## FVoiceEngineImpl::VoiceCaptureUpdate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 250 · prototype

```
UE_API void FVoiceEngineImpl::VoiceCaptureUpdate() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560001)

Комментарий исходника

```
Update the internal state of the voice capturing state
Handles possible continuation waiting for capture stop event
```

<a id="sym-560552"></a>

## FVoiceEngineImpl::GenerateVoiceData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 259 · prototype

```
UE_API void FVoiceEngineImpl::GenerateVoiceData(USoundWaveProcedural * InProceduralWave,int32 SamplesRequired,const FUniqueNetId & TalkerId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560016)

Комментарий исходника

```
Callback from streaming audio when data is requested for playback

@param InProceduralWave SoundWave requesting more data
@param SamplesRequired number of samples needed for immediate playback
@param TalkerId id of the remote talker to allocate voice data for
```

<a id="sym-560553"></a>

## FVoiceEngineImpl::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 267 · prototype

```
UE_API bool FVoiceEngineImpl::Init(int32 MaxLocalTalkers,int32 MaxRemoteTalkers)
```

[Разбор связанной реализации](symbols-0561.md#sym-560005)

Комментарий исходника

```
IVoiceEngine
```

<a id="sym-560554"></a>

## FVoiceEngineImpl::FVoiceEngineImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 271 · prototype

```
UE_API FVoiceEngineImpl::FVoiceEngineImpl(IOnlineSubsystem * InSubsystem)
```

[Разбор связанной реализации](symbols-0560.md#sym-559999)

<a id="sym-560555"></a>

## FVoiceEngineImpl::~FVoiceEngineImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 272 · prototype

```
UE_API FVoiceEngineImpl::~FVoiceEngineImpl()
```

[Разбор связанной реализации](symbols-0560.md#sym-560000)

<a id="sym-560556"></a>

## FVoiceEngineImpl::StartLocalVoiceProcessing

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 275 · prototype

```
UE_API uint32 FVoiceEngineImpl::StartLocalVoiceProcessing(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0561.md#sym-560006)

Комментарий исходника

```
IVoiceEngine
```

<a id="sym-560557"></a>

## FVoiceEngineImpl::StopLocalVoiceProcessing

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 276 · prototype

```
UE_API uint32 FVoiceEngineImpl::StopLocalVoiceProcessing(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0561.md#sym-560007)

<a id="sym-560558"></a>

## FVoiceEngineImpl::StartRemoteVoiceProcessing

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 278 · function

```
uint32 FVoiceEngineImpl::StartRemoteVoiceProcessing(const FUniqueNetId & UniqueId)
```

AST · строки 278–282

```
281 Возвращает ONLINE_SUCCESS
```

<a id="sym-560559"></a>

## FVoiceEngineImpl::StopRemoteVoiceProcessing

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 284 · function

```
uint32 FVoiceEngineImpl::StopRemoteVoiceProcessing(const FUniqueNetId & UniqueId)
```

AST · строки 284–288

```
287 Возвращает ONLINE_SUCCESS
```

<a id="sym-560560"></a>

## FVoiceEngineImpl::RegisterLocalTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 290 · prototype

```
UE_API uint32 FVoiceEngineImpl::RegisterLocalTalker(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0561.md#sym-560008)

<a id="sym-560561"></a>

## FVoiceEngineImpl::UnregisterLocalTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 291 · prototype

```
UE_API uint32 FVoiceEngineImpl::UnregisterLocalTalker(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0561.md#sym-560009)

<a id="sym-560562"></a>

## FVoiceEngineImpl::RegisterRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 293 · function

```
uint32 FVoiceEngineImpl::RegisterRemoteTalker(const FUniqueNetId & UniqueId)
```

AST · строки 293–297

```
296 Возвращает ONLINE_SUCCESS
```

<a id="sym-560563"></a>

## FVoiceEngineImpl::UnregisterRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 299 · prototype

```
UE_API uint32 FVoiceEngineImpl::UnregisterRemoteTalker(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560010)

<a id="sym-560564"></a>

## FVoiceEngineImpl::IsHeadsetPresent

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 301 · function

```
bool FVoiceEngineImpl::IsHeadsetPresent(uint32 LocalUserNum)
```

AST · строки 301–304

```
303 Возвращает IsOwningUser(LocalUserNum) ? true : false
```

<a id="sym-560565"></a>

## FVoiceEngineImpl::IsLocalPlayerTalking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 306 · function

```
bool FVoiceEngineImpl::IsLocalPlayerTalking(uint32 LocalUserNum)
```

AST · строки 306–309

```
308 Возвращает (GetVoiceDataReadyFlags() & (LocalUserNum << 1)) != 0
```

<a id="sym-560566"></a>

## FVoiceEngineImpl::IsRemotePlayerTalking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 311 · function

```
bool FVoiceEngineImpl::IsRemotePlayerTalking(const FUniqueNetId & UniqueId)
```

AST · строки 311–314

```
313 Возвращает RemoteTalkerBuffers.Find(FUniqueNetIdWrapper(UniqueId.AsShared())) != nullptr
```

<a id="sym-560567"></a>

## FVoiceEngineImpl::GetVoiceDataReadyFlags

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 316 · prototype

```
UE_API uint32 FVoiceEngineImpl::GetVoiceDataReadyFlags() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560011)

<a id="sym-560568"></a>

## FVoiceEngineImpl::SetPlaybackPriority

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 317 · function

```
uint32 FVoiceEngineImpl::SetPlaybackPriority(uint32 LocalUserNum,const FUniqueNetId & RemoteTalkerId,uint32 Priority)
```

AST · строки 317–321

```
320 Возвращает ONLINE_SUCCESS
```

<a id="sym-560569"></a>

## FVoiceEngineImpl::ReadLocalVoiceData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 323 · function

```
uint32 FVoiceEngineImpl::ReadLocalVoiceData(uint32 LocalUserNum,uint8 * Data,uint32 * Size)
```

Возвращает результат ReadLocalVoiceData с аргументами LocalUserNum, Data, Size, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–323

```
323 Возвращает ReadLocalVoiceData(LocalUserNum, Data, Size, nullptr)
```

<a id="sym-560570"></a>

## FVoiceEngineImpl::ReadLocalVoiceData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 324 · prototype

```
UE_API uint32 FVoiceEngineImpl::ReadLocalVoiceData(uint32 LocalUserNum,uint8 * Data,uint32 * Size,uint64 * OutSampleCount)
```

[Разбор связанной реализации](symbols-0561.md#sym-560012)

<a id="sym-560571"></a>

## FVoiceEngineImpl::SubmitRemoteVoiceData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 326 · function

```
uint32 FVoiceEngineImpl::SubmitRemoteVoiceData(const FUniqueNetId & RemoteTalkerId,uint8 * Data,uint32 * Size)
```

AST · строки 326–330

```
328 Вызывает checkf(false, TEXT("Please use the following function signature instead: SubmitRemoteVoiceData(const FUniqueNetIdWrapper& RemoteTalkerId, uint8* Data, uint32* Size, uint64& InSampleCount)"))
329 Возвращает 0
```

<a id="sym-560572"></a>

## FVoiceEngineImpl::SubmitRemoteVoiceData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 331 · prototype

```
UE_API uint32 FVoiceEngineImpl::SubmitRemoteVoiceData(const FUniqueNetIdWrapper & RemoteTalkerId,uint8 * Data,uint32 * Size,uint64 & InSampleCount)
```

[Разбор связанной реализации](symbols-0561.md#sym-560013)

<a id="sym-560573"></a>

## FVoiceEngineImpl::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 333 · prototype

```
UE_API void FVoiceEngineImpl::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0561.md#sym-560015)

<a id="sym-560574"></a>

## FVoiceEngineImpl::GetVoiceDebugState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 334 · prototype

```
UE_API FString FVoiceEngineImpl::GetVoiceDebugState() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560019)

<a id="sym-560575"></a>

## FVoiceEngineImpl::GetVoiceSettingsOverride

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 336 · function

```
void FVoiceEngineImpl::GetVoiceSettingsOverride(const FUniqueNetIdWrapper & RemoteTalkerId,FVoiceSettings & VoiceSettings)
```

AST · строки 336–336

```
336 Пустое тело функции.
```

<a id="sym-560576"></a>

## FVoiceEngineImpl::GetMicrophoneOutput

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 339 · prototype

```
UE_API Audio::FPatchOutputStrongPtr FVoiceEngineImpl::GetMicrophoneOutput()
```

[Разбор связанной реализации](symbols-0561.md#sym-560021)

<a id="sym-560577"></a>

## FVoiceEngineImpl::GetRemoteTalkerOutput

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 340 · prototype

```
UE_API Audio::FPatchOutputStrongPtr FVoiceEngineImpl::GetRemoteTalkerOutput()
```

[Разбор связанной реализации](symbols-0561.md#sym-560022)

<a id="sym-560578"></a>

## FVoiceEngineImpl::GetMicrophoneAmplitude

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 341 · prototype

```
UE_API float FVoiceEngineImpl::GetMicrophoneAmplitude(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0561.md#sym-560023)

<a id="sym-560579"></a>

## FVoiceEngineImpl::GetIncomingAudioAmplitude

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 342 · prototype

```
UE_API float FVoiceEngineImpl::GetIncomingAudioAmplitude(const FUniqueNetIdWrapper & RemoteUserId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560024)

<a id="sym-560580"></a>

## FVoiceEngineImpl::SetRemoteVoiceAmplitude

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 343 · prototype

```
UE_API uint32 FVoiceEngineImpl::SetRemoteVoiceAmplitude(const FUniqueNetIdWrapper & RemoteTalkerId,float InAmplitude)
```

[Разбор связанной реализации](symbols-0561.md#sym-560025)

<a id="sym-560581"></a>

## FVoiceEngineImpl::PatchRemoteTalkerOutputToEndpoint

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 346 · prototype

```
UE_API bool FVoiceEngineImpl::PatchRemoteTalkerOutputToEndpoint(const FString & InDeviceName,bool bMuteInGameOutput=true)
```

[Разбор связанной реализации](symbols-0561.md#sym-560026)

<a id="sym-560582"></a>

## FVoiceEngineImpl::DisconnectAllEndpoints

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 349 · prototype

```
UE_API void FVoiceEngineImpl::DisconnectAllEndpoints()
```

[Разбор связанной реализации](symbols-0561.md#sym-560028)

<a id="sym-560583"></a>

## FVoiceEngineImpl::PatchLocalTalkerOutputToEndpoint

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 352 · prototype

```
UE_API bool FVoiceEngineImpl::PatchLocalTalkerOutputToEndpoint(const FString & InDeviceName)
```

[Разбор связанной реализации](symbols-0561.md#sym-560027)

<a id="sym-560584"></a>

## FVoiceEngineImpl::Exec_Runtime

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 356 · prototype

```
UE_API bool FVoiceEngineImpl::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0561.md#sym-560020)

Комментарий исходника

```
FSelfRegisteringExec
```

<a id="sym-560585"></a>

## FVoiceEngineImpl::TickTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 363 · prototype

```
UE_API void FVoiceEngineImpl::TickTalkers(float DeltaTime)
```

[Разбор связанной реализации](symbols-0561.md#sym-560014)

Комментарий исходника

```
Update the state of all remote talkers, possibly dropping data or the talker entirely
```

<a id="sym-560586"></a>

## FVoiceEngineImpl::OnAudioFinished

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 368 · prototype

```
UE_API void FVoiceEngineImpl::OnAudioFinished()
```

[Разбор связанной реализации](symbols-0561.md#sym-560017)

Комментарий исходника

```
Delegate triggered when an audio component Stop() function is called
```

<a id="sym-560587"></a>

## FVoiceEngineImpl::OnPostLoadMap

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 373 · prototype

```
UE_API void FVoiceEngineImpl::OnPostLoadMap(UWorld *)
```

[Разбор связанной реализации](symbols-0561.md#sym-560018)

Комментарий исходника

```
Delegate that fixes up remote audio components when the level changes
```

<a id="sym-560588"></a>

## FVoiceEngineImpl::GetOnlineSubSystem

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 376 · prototype

```
UE_API IOnlineSubsystem * FVoiceEngineImpl::GetOnlineSubSystem()
```

[Разбор связанной реализации](symbols-0561.md#sym-560031)

<a id="sym-560589"></a>

## FVoiceEngineImpl::GetVoiceCapture

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 377 · function

```
const TSharedPtr<IVoiceCapture> & FVoiceEngineImpl::GetVoiceCapture() const
```

Границы Ctags · строки 377–377

```
377 Возвращает VoiceCapture
```

<a id="sym-560590"></a>

## FVoiceEngineImpl::GetVoiceCapture

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 378 · function

```
TSharedPtr<IVoiceCapture> & FVoiceEngineImpl::GetVoiceCapture()
```

Границы Ctags · строки 378–378

```
378 Возвращает VoiceCapture
```

<a id="sym-560591"></a>

## FVoiceEngineImpl::GetVoiceEncoder

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 379 · function

```
const TSharedPtr<IVoiceEncoder> & FVoiceEngineImpl::GetVoiceEncoder() const
```

Границы Ctags · строки 379–379

```
379 Возвращает VoiceEncoder
```

<a id="sym-560592"></a>

## FVoiceEngineImpl::GetVoiceEncoder

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 380 · function

```
TSharedPtr<IVoiceEncoder> & FVoiceEngineImpl::GetVoiceEncoder()
```

Границы Ctags · строки 380–380

```
380 Возвращает VoiceEncoder
```

<a id="sym-560593"></a>

## FVoiceEngineImpl::GetRemoteTalkerBuffers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 381 · function

```
FRemoteTalkerData & FVoiceEngineImpl::GetRemoteTalkerBuffers()
```

Границы Ctags · строки 381–381

```
381 Возвращает RemoteTalkerBuffers
```

<a id="sym-560594"></a>

## FVoiceEngineImpl::GetCompressedVoiceBuffer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 382 · function

```
TArray<uint8> & FVoiceEngineImpl::GetCompressedVoiceBuffer()
```

Границы Ctags · строки 382–382

```
382 Возвращает CompressedVoiceBuffer
```

<a id="sym-560595"></a>

## FVoiceEngineImpl::GetDecompressedVoiceBuffer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 383 · function

```
TArray<uint8> & FVoiceEngineImpl::GetDecompressedVoiceBuffer()
```

Границы Ctags · строки 383–383

```
383 Возвращает DecompressedVoiceBuffer
```

<a id="sym-560596"></a>

## FVoiceEngineImpl::GetLocalPlayerVoiceData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 384 · function

```
FLocalVoiceData * FVoiceEngineImpl::GetLocalPlayerVoiceData()
```

AST · строки 384–384

```
384 Возвращает PlayerVoiceData
```

<a id="sym-560597"></a>

## FVoiceEngineImpl::GetMaxVoiceRemainderSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 385 · prototype

```
UE_API int32 FVoiceEngineImpl::GetMaxVoiceRemainderSize()
```

[Разбор связанной реализации](symbols-0561.md#sym-560029)

<a id="sym-560598"></a>

## FVoiceEngineImpl::CreateSerializeHelper

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 386 · prototype

```
UE_API void FVoiceEngineImpl::CreateSerializeHelper()
```

[Разбор связанной реализации](symbols-0561.md#sym-560030)

<a id="sym-560599"></a>

## FVoiceEngineImpl::OnDefaultDeviceChanged

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 388 · function

```
void FVoiceEngineImpl::OnDefaultDeviceChanged()
```

AST · строки 388–388

```
388 Пустое тело функции.
```

<a id="sym-560600"></a>

## FVoiceEngineImpl::OnDeviceRemoved

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceEngineImpl.h, строка 389 · function

```
void FVoiceEngineImpl::OnDeviceRemoved(FString DeviceID)
```

AST · строки 389–389

```
389 Пустое тело функции.
```

<a id="sym-560601"></a>

## FOnlineVoiceImpl::FindRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 53 · prototype

```
UE_API struct FRemoteTalker * FOnlineVoiceImpl::FindRemoteTalker(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560052)

Комментарий исходника

```
Finds a remote talker in the cached list

@param UniqueId the net id of the player to search for

@return pointer to the remote talker or NULL if not found
```

<a id="sym-560602"></a>

## FOnlineVoiceImpl::IsLocallyMuted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 62 · prototype

```
UE_API bool FOnlineVoiceImpl::IsLocallyMuted(const FUniqueNetId & UniqueId) const
```

[Разбор связанной реализации](symbols-0561.md#sym-560057)

Комментарий исходника

```
Is a given id presently muted (either by system mute or game server)

@param UniqueId the net id to query

@return true if the net id is muted at all, false otherwise
```

<a id="sym-560603"></a>

## FOnlineVoiceImpl::IsSystemWideMuted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 71 · prototype

```
UE_API bool FOnlineVoiceImpl::IsSystemWideMuted(const FUniqueNetId & UniqueId) const
```

[Разбор связанной реализации](symbols-0561.md#sym-560058)

Комментарий исходника

```
Does a given id exist in the system wide mute list

@param UniqueId the net id to query

@return true if the net id is on the system wide mute list, false otherwise
```

<a id="sym-560604"></a>

## FOnlineVoiceImpl::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 86 · prototype

```
UE_API bool FOnlineVoiceImpl::Init()
```

[Разбор связанной реализации](symbols-0561.md#sym-560039)

Комментарий исходника

```
IOnlineVoice
```

<a id="sym-560605"></a>

## FOnlineVoiceImpl::ProcessMuteChangeNotification

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 87 · prototype

```
UE_API void FOnlineVoiceImpl::ProcessMuteChangeNotification()
```

[Разбор связанной реализации](symbols-0561.md#sym-560061)

<a id="sym-560606"></a>

## FOnlineVoiceImpl::CreateVoiceEngine

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 89 · prototype

```
UE_API IVoiceEnginePtr FOnlineVoiceImpl::CreateVoiceEngine()
```

[Разбор связанной реализации](symbols-0561.md#sym-560062)

<a id="sym-560607"></a>

## FOnlineVoiceImpl::Shutdown

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 94 · prototype

```
UE_API void FOnlineVoiceImpl::Shutdown()
```

[Разбор связанной реализации](symbols-0561.md#sym-560040)

Комментарий исходника

```
Cleanup voice interface
```

<a id="sym-560608"></a>

## FOnlineVoiceImpl::ProcessTalkingDelegates

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 101 · prototype

```
UE_API void FOnlineVoiceImpl::ProcessTalkingDelegates(float DeltaTime)
```

[Разбор связанной реализации](symbols-0561.md#sym-560066)

Комментарий исходника

```
Processes any talking delegates that need to be fired off

@param DeltaTime the amount of time that has elapsed since the last tick
```

<a id="sym-560609"></a>

## FOnlineVoiceImpl::ProcessLocalVoicePackets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 106 · prototype

```
UE_API void FOnlineVoiceImpl::ProcessLocalVoicePackets()
```

[Разбор связанной реализации](symbols-0561.md#sym-560067)

Комментарий исходника

```
Reads any data that is currently queued
```

<a id="sym-560610"></a>

## FOnlineVoiceImpl::ProcessRemoteVoicePackets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 111 · prototype

```
UE_API void FOnlineVoiceImpl::ProcessRemoteVoicePackets()
```

[Разбор связанной реализации](symbols-0561.md#sym-560068)

Комментарий исходника

```
Submits network packets to audio system for playback
```

<a id="sym-560611"></a>

## FOnlineVoiceImpl::UpdateMuteListForLocalTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 119 · prototype

```
UE_API void FOnlineVoiceImpl::UpdateMuteListForLocalTalker(int32 TalkerIndex)
```

[Разбор связанной реализации](symbols-0561.md#sym-560063)

Комментарий исходника

```
Figures out which remote talkers need to be muted for a given local talker

@param TalkerIndex the talker that needs the mute list checked for
@param PlayerController the player controller associated with this talker
```

<a id="sym-560612"></a>

## FOnlineVoiceImpl::FOnlineVoiceImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 124 · prototype

```
UE_API FOnlineVoiceImpl::FOnlineVoiceImpl(class IOnlineSubsystem * InOnlineSubsystem)
```

[Разбор связанной реализации](symbols-0561.md#sym-560037)

Комментарий исходника

```
Constructor
```

<a id="sym-560613"></a>

## FOnlineVoiceImpl::~FOnlineVoiceImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 127 · prototype

```
UE_API FOnlineVoiceImpl::~FOnlineVoiceImpl()
```

[Разбор связанной реализации](symbols-0561.md#sym-560038)

Комментарий исходника

```
Virtual destructor to force proper child cleanup
```

<a id="sym-560614"></a>

## FOnlineVoiceImpl::StartNetworkedVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 130 · prototype

```
UE_API void FOnlineVoiceImpl::StartNetworkedVoice(uint8 LocalUserNum)
```

[Разбор связанной реализации](symbols-0561.md#sym-560043)

Комментарий исходника

```
IOnlineVoice
```

<a id="sym-560615"></a>

## FOnlineVoiceImpl::StopNetworkedVoice

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 131 · prototype

```
UE_API void FOnlineVoiceImpl::StopNetworkedVoice(uint8 LocalUserNum)
```

[Разбор связанной реализации](symbols-0561.md#sym-560044)

<a id="sym-560616"></a>

## FOnlineVoiceImpl::RegisterLocalTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 132 · prototype

```
UE_API bool FOnlineVoiceImpl::RegisterLocalTalker(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0561.md#sym-560045)

<a id="sym-560617"></a>

## FOnlineVoiceImpl::RegisterLocalTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 133 · prototype

```
UE_API void FOnlineVoiceImpl::RegisterLocalTalkers()
```

[Разбор связанной реализации](symbols-0561.md#sym-560046)

<a id="sym-560618"></a>

## FOnlineVoiceImpl::UnregisterLocalTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 134 · prototype

```
UE_API bool FOnlineVoiceImpl::UnregisterLocalTalker(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0561.md#sym-560047)

<a id="sym-560619"></a>

## FOnlineVoiceImpl::UnregisterLocalTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 135 · prototype

```
UE_API void FOnlineVoiceImpl::UnregisterLocalTalkers()
```

[Разбор связанной реализации](symbols-0561.md#sym-560048)

<a id="sym-560620"></a>

## FOnlineVoiceImpl::RegisterRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 136 · prototype

```
UE_API bool FOnlineVoiceImpl::RegisterRemoteTalker(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560049)

<a id="sym-560621"></a>

## FOnlineVoiceImpl::UnregisterRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 137 · prototype

```
UE_API bool FOnlineVoiceImpl::UnregisterRemoteTalker(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560050)

<a id="sym-560622"></a>

## FOnlineVoiceImpl::RemoveAllRemoteTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 138 · prototype

```
UE_API void FOnlineVoiceImpl::RemoveAllRemoteTalkers()
```

[Разбор связанной реализации](symbols-0561.md#sym-560051)

<a id="sym-560623"></a>

## FOnlineVoiceImpl::IsHeadsetPresent

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 139 · prototype

```
UE_API bool FOnlineVoiceImpl::IsHeadsetPresent(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0561.md#sym-560053)

<a id="sym-560624"></a>

## FOnlineVoiceImpl::IsLocalPlayerTalking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 140 · prototype

```
UE_API bool FOnlineVoiceImpl::IsLocalPlayerTalking(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0561.md#sym-560054)

<a id="sym-560625"></a>

## FOnlineVoiceImpl::IsRemotePlayerTalking

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 141 · prototype

```
UE_API bool FOnlineVoiceImpl::IsRemotePlayerTalking(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560055)

<a id="sym-560626"></a>

## FOnlineVoiceImpl::IsMuted

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 142 · prototype

```
UE_API bool FOnlineVoiceImpl::IsMuted(uint32 LocalUserNum,const FUniqueNetId & UniqueId) const
```

[Разбор связанной реализации](symbols-0561.md#sym-560056)

<a id="sym-560627"></a>

## FOnlineVoiceImpl::MuteRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 143 · prototype

```
UE_API bool FOnlineVoiceImpl::MuteRemoteTalker(uint8 LocalUserNum,const FUniqueNetId & PlayerId,bool bIsSystemWide)
```

[Разбор связанной реализации](symbols-0561.md#sym-560059)

<a id="sym-560628"></a>

## FOnlineVoiceImpl::UnmuteRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 144 · prototype

```
UE_API bool FOnlineVoiceImpl::UnmuteRemoteTalker(uint8 LocalUserNum,const FUniqueNetId & PlayerId,bool bIsSystemWide)
```

[Разбор связанной реализации](symbols-0561.md#sym-560060)

<a id="sym-560629"></a>

## FOnlineVoiceImpl::SerializeRemotePacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 145 · prototype

```
UE_API TSharedPtr<class FVoicePacket> FOnlineVoiceImpl::SerializeRemotePacket(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0561.md#sym-560064)

<a id="sym-560630"></a>

## FOnlineVoiceImpl::GetLocalPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 146 · prototype

```
UE_API TSharedPtr<class FVoicePacket> FOnlineVoiceImpl::GetLocalPacket(uint32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0561.md#sym-560065)

<a id="sym-560631"></a>

## FOnlineVoiceImpl::GetNumLocalTalkers

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 147 · function

```
int32 FOnlineVoiceImpl::GetNumLocalTalkers()
```

Возвращает результат LocalTalkers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает LocalTalkers.Num()
```

<a id="sym-560632"></a>

## FOnlineVoiceImpl::ClearVoicePackets

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 148 · prototype

```
UE_API void FOnlineVoiceImpl::ClearVoicePackets()
```

[Разбор связанной реализации](symbols-0561.md#sym-560041)

<a id="sym-560633"></a>

## FOnlineVoiceImpl::Tick

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 149 · prototype

```
UE_API void FOnlineVoiceImpl::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0561.md#sym-560042)

<a id="sym-560634"></a>

## FOnlineVoiceImpl::GetVoiceDebugState

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 150 · prototype

```
UE_API FString FOnlineVoiceImpl::GetVoiceDebugState() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560069)

<a id="sym-560635"></a>

## FOnlineVoiceImpl::GetMicrophoneOutput

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 151 · prototype

```
UE_API Audio::FPatchOutputStrongPtr FOnlineVoiceImpl::GetMicrophoneOutput()
```

[Разбор связанной реализации](symbols-0561.md#sym-560070)

<a id="sym-560636"></a>

## FOnlineVoiceImpl::GetRemoteTalkerOutput

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 152 · prototype

```
UE_API Audio::FPatchOutputStrongPtr FOnlineVoiceImpl::GetRemoteTalkerOutput()
```

[Разбор связанной реализации](symbols-0561.md#sym-560071)

<a id="sym-560637"></a>

## FOnlineVoiceImpl::GetAmplitudeOfRemoteTalker

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 153 · prototype

```
UE_API float FOnlineVoiceImpl::GetAmplitudeOfRemoteTalker(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560072)

<a id="sym-560638"></a>

## FOnlineVoiceImpl::PatchRemoteTalkerOutputToEndpoint

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 154 · prototype

```
UE_API bool FOnlineVoiceImpl::PatchRemoteTalkerOutputToEndpoint(const FString & InDeviceName,bool bMuteInGameOutput=true)
```

[Разбор связанной реализации](symbols-0561.md#sym-560073)

<a id="sym-560639"></a>

## FOnlineVoiceImpl::PatchLocalTalkerOutputToEndpoint

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 155 · prototype

```
UE_API bool FOnlineVoiceImpl::PatchLocalTalkerOutputToEndpoint(const FString & InDeviceName)
```

[Разбор связанной реализации](symbols-0561.md#sym-560074)

<a id="sym-560640"></a>

## FOnlineVoiceImpl::DisconnectAllEndpoints

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoiceInterfaceImpl.h, строка 156 · prototype

```
UE_API void FOnlineVoiceImpl::DisconnectAllEndpoints()
```

[Разбор связанной реализации](symbols-0561.md#sym-560075)

<a id="sym-560641"></a>

## FSortedVoicePacketNode::FSortedVoicePacketNode

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketBuffer.h, строка 51 · function

```
FSortedVoicePacketNode::FSortedVoicePacketNode()
```

AST · строки 51–58

```
52 Инициализирует — : BufferNumSamples(0) , SamplesLeft(0) , NextPacket(nullptr) , IndexInPacketBuffer(INDEX_NONE) , StartSample(0)
57 Пустое тело функции.
```

<a id="sym-560642"></a>

## FSortedVoicePacketNode::Initialize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketBuffer.h, строка 61 · function

```
void FSortedVoicePacketNode::Initialize(const void * InBuffer,uint32 NumBytes,int64 InStartSample,EVoipStreamDataFormat InFormat)
```

AST · строки 61–108

```
63 Вызывает check(NumBytes <= UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel())
64 Записывает в NextPacket значение nullptr
65 Записывает в IndexInPacketBuffer значение INDEX_NONE
66 Записывает в StartSample значение InStartSample
68 Если (InFormat == EVoipStreamDataFormat::Int16)
70   Записывает в BufferNumSamples значение NumBytes / sizeof(int16)
72 Иначе
72   Если (InFormat == EVoipStreamDataFormat::Float)
74     Записывает в BufferNumSamples значение NumBytes / sizeof(float)
78 Вызывает AudioBufferMem.Reset()
79 Вызывает AudioBufferMem.AddUninitialized(BufferNumSamples)
81 Объявляет — float* AudioBuffer = AudioBufferMem.GetData();
84 Выбор ветви — switch (InFormat)
86   Ветка EVoipStreamDataFormat::Float
88     Записывает в SamplesLeft значение BufferNumSamples
89     Вызывает FMemory::Memcpy(AudioBuffer, InBuffer, NumBytes)
90     Выходит из ближайшего цикла или switch — break;
93   Ветка EVoipStreamDataFormat::Int16
95     Записывает в SamplesLeft значение BufferNumSamples
97     Объявляет — int16* BufferPtr = (int16*)InBuffer;
98     Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView(BufferPtr, BufferNumSamples), MakeArrayView(AudioBuffer, BufferNumSamples))
99     Выходит из ближайшего цикла или switch — break;
102   Ветка default
104     Вызывает checkf(false, TEXT("Invalid Format for submitted buffer!"))
105     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-560643"></a>

## FVoicePacketBuffer::FVoicePacketBuffer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketBuffer.h, строка 121 · prototype

```
UE_API FVoicePacketBuffer::FVoicePacketBuffer(int32 BufferSize,int32 InNumSamplesUntilIdling,uint64 InStartSample)
```

[Разбор связанной реализации](symbols-0561.md#sym-560076)

Комментарий исходника

```
This is the only constructor that should be used with FVoicePacketBuffer.
```

<a id="sym-560644"></a>

## FVoicePacketBuffer::PushPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketBuffer.h, строка 125 · prototype

```
UE_API void FVoicePacketBuffer::PushPacket(const void * InBuffer,int32 NumBytes,uint64 InStartSample,EVoipStreamDataFormat Format)
```

[Разбор связанной реализации](symbols-0561.md#sym-560081)

Комментарий исходника

```
Push a new packet of decompressed audio onto the buffer to be consumed. This should be called on
the voice engine thread.
```

<a id="sym-560645"></a>

## FVoicePacketBuffer::PopAudio

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketBuffer.h, строка 130 · prototype

```
UE_API int32 FVoicePacketBuffer::PopAudio(float * DestBuffer,uint32 RequestedSamples)
```

[Разбор связанной реализации](symbols-0561.md#sym-560077)

Комментарий исходника

```
Pop RequestedSamples of float samples into DestBuffer. Returns the number of "non-silent" samples
copied into the buffer- the remainder of the buffer will be filled with silence.
This should be called on the audio render thread.
```

<a id="sym-560646"></a>

## FVoicePacketBuffer::IsIdle

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketBuffer.h, строка 133 · function

```
bool FVoicePacketBuffer::IsIdle()
```

AST · строки 133–133

```
133 Возвращает bIsIdle
```

<a id="sym-560647"></a>

## FVoicePacketBuffer::GetCurrentSample

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketBuffer.h, строка 136 · function

```
uint64 FVoicePacketBuffer::GetCurrentSample()
```

AST · строки 136–136

```
136 Возвращает SampleCounter
```

<a id="sym-560648"></a>

## FVoicePacketBuffer::GetNumBufferedSamples

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketBuffer.h, строка 139 · prototype

```
UE_API int32 FVoicePacketBuffer::GetNumBufferedSamples()
```

[Разбор связанной реализации](symbols-0561.md#sym-560078)

Комментарий исходника

```
This will return the current amount of samples buffered here.
```

<a id="sym-560649"></a>

## FVoicePacketBuffer::DropOldestAudio

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketBuffer.h, строка 143 · prototype

```
UE_API uint32 FVoicePacketBuffer::DropOldestAudio(uint32 InNumSamples)
```

[Разбор связанной реализации](symbols-0561.md#sym-560079)

Комментарий исходника

```
When called, will seek forward in the buffer by the requested number of samples, skipping and removing the audio we seek past.
This will return the number of samples we were able to seek forward by.
```

<a id="sym-560650"></a>

## FVoicePacketBuffer::Reset

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketBuffer.h, строка 146 · prototype

```
UE_API void FVoicePacketBuffer::Reset(int32 InStartSample)
```

[Разбор связанной реализации](symbols-0561.md#sym-560080)

Комментарий исходника

```
Clears the buffer.
```

<a id="sym-560651"></a>

## FVoicePacketBuffer::SizeOfSample

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketBuffer.h, строка 150 · function

```
int32 FVoicePacketBuffer::SizeOfSample(EVoipStreamDataFormat InFormat)
```

AST · строки 150–168

```
152 Выбор ветви — switch (InFormat)
154   Ветка EVoipStreamDataFormat::Float
156     Возвращает sizeof(float)
158   Ветка EVoipStreamDataFormat::Int16
160     Возвращает sizeof(int16)
162   Ветка default
164     Вызывает checkNoEntry()
165     Возвращает 1
```

<a id="sym-560652"></a>

## FVoicePacketBuffer::FVoicePacketBuffer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketBuffer.h, строка 171 · prototype

```
UE_API FVoicePacketBuffer::FVoicePacketBuffer()
```

Комментарий исходника

```
Default constructor. Hidden on purpose.
```

<a id="sym-560653"></a>

## FVoicePacketImpl::FVoicePacketImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketImpl.h, строка 31 · function

```
FVoicePacketImpl::FVoicePacketImpl()
```

AST · строки 31–38

```
31 Инициализирует — : Sender(NULL), Length(0), MicrophoneAmplitude(0)
36 Вызывает Buffer.Empty(UVOIPStatics::GetMaxVoiceDataSize())
37 Вызывает Buffer.AddUninitialized(UVOIPStatics::GetMaxVoiceDataSize())
```

<a id="sym-560654"></a>

## FVoicePacketImpl::~FVoicePacketImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketImpl.h, строка 41 · prototype

```
FVoicePacketImpl::~FVoicePacketImpl()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-560655"></a>

## FVoicePacketImpl::FVoicePacketImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketImpl.h, строка 48 · prototype

```
UE_API FVoicePacketImpl::FVoicePacketImpl(const FVoicePacketImpl & Other)
```

[Разбор связанной реализации](symbols-0561.md#sym-560082)

Комментарий исходника

```
Copies another packet

@param Other packet to copy
```

<a id="sym-560656"></a>

## FVoicePacketImpl::ResetData

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketImpl.h, строка 50 · prototype

```
UE_API void FVoicePacketImpl::ResetData()
```

[Разбор связанной реализации](symbols-0561.md#sym-560087)

<a id="sym-560657"></a>

## FVoicePacketImpl::GetTotalPacketSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketImpl.h, строка 53 · prototype

```
UE_API uint16 FVoicePacketImpl::GetTotalPacketSize()
```

[Разбор связанной реализации](symbols-0561.md#sym-560083)

Комментарий исходника

```
~ Begin FVoicePacket interface
```

<a id="sym-560658"></a>

## FVoicePacketImpl::GetBufferSize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketImpl.h, строка 54 · prototype

```
UE_API uint16 FVoicePacketImpl::GetBufferSize()
```

[Разбор связанной реализации](symbols-0561.md#sym-560084)

<a id="sym-560659"></a>

## FVoicePacketImpl::GetSender

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketImpl.h, строка 55 · prototype

```
UE_API FUniqueNetIdPtr FVoicePacketImpl::GetSender()
```

[Разбор связанной реализации](symbols-0561.md#sym-560085)

<a id="sym-560660"></a>

## FVoicePacketImpl::IsReliable

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketImpl.h, строка 56 · function

```
bool FVoicePacketImpl::IsReliable()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-560661"></a>

## FVoicePacketImpl::Serialize

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketImpl.h, строка 57 · prototype

```
UE_API void FVoicePacketImpl::Serialize(class FArchive & Ar)
```

[Разбор связанной реализации](symbols-0561.md#sym-560086)

<a id="sym-560662"></a>

## FVoicePacketImpl::GetSampleCounter

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketImpl.h, строка 58 · function

```
uint64 FVoicePacketImpl::GetSampleCounter() const
```

AST · строки 58–58

```
58 Возвращает SampleCount
```

<a id="sym-560663"></a>

## FVoiceDataImpl::FVoiceDataImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketImpl.h, строка 70 · function

```
FVoiceDataImpl::FVoiceDataImpl()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-560664"></a>

## FVoiceDataImpl::~FVoiceDataImpl

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoicePacketImpl.h, строка 71 · prototype

```
FVoiceDataImpl::~FVoiceDataImpl()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-560665"></a>

## FDebugFMTone::FDebugFMTone

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 20 · prototype

```
FDebugFMTone::FDebugFMTone()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-560666"></a>

## FDebugFMTone::FDebugFMTone

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 21 · prototype

```
FDebugFMTone::FDebugFMTone(float InSampleRate,float InCarrierFreq,float InModFreq,float InCarrierAmp,float InModAmp)
```

[Разбор связанной реализации](symbols-0561.md#sym-560100)

<a id="sym-560667"></a>

## FDebugFMTone::Generate

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 23 · prototype

```
void FDebugFMTone::Generate(int16 * BufferPtr,int32 NumSamples)
```

[Разбор связанной реализации](symbols-0561.md#sym-560101)

<a id="sym-560668"></a>

## UVoipListenerSynthComponent::Init

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 44 · prototype

```
UE_API bool UVoipListenerSynthComponent::Init(int32 & SampleRate)
```

[Разбор связанной реализации](symbols-0561.md#sym-560088)

Комментарий исходника

```
Called when synth is created
```

<a id="sym-560669"></a>

## UVoipListenerSynthComponent::OnGenerateAudio

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 47 · prototype

```
UE_API int32 UVoipListenerSynthComponent::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

[Разбор связанной реализации](symbols-0561.md#sym-560089)

Комментарий исходника

```
Called to generate more audio
```

<a id="sym-560670"></a>

## UVoipListenerSynthComponent::~UVoipListenerSynthComponent

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 50 · prototype

```
UE_API UVoipListenerSynthComponent::~UVoipListenerSynthComponent()
```

[Разбор связанной реализации](symbols-0561.md#sym-560090)

<a id="sym-560671"></a>

## UVoipListenerSynthComponent::OpenPacketStream

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 59 · prototype

```
UE_API void UVoipListenerSynthComponent::OpenPacketStream(uint64 BeginningSampleCount,int32 BufferSize,float JitterDelay)
```

[Разбор связанной реализации](symbols-0561.md#sym-560091)

Комментарий исходника

```
Start accepting packets with a given delay for buffering.
@param BeginningSampleCount The expected sample count of the first packet buffered.
after this function is called.
@param BufferSize that amount of packets we should reserve memory for.
@param JitterDelay the amount of time we wait before we start playing audio from submitted packets.
```

<a id="sym-560672"></a>

## UVoipListenerSynthComponent::ClosePacketStream

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 64 · prototype

```
UE_API void UVoipListenerSynthComponent::ClosePacketStream()
```

[Разбор связанной реализации](symbols-0561.md#sym-560092)

Комментарий исходника

```
Close an open packet stream and start outputting silence.
```

<a id="sym-560673"></a>

## UVoipListenerSynthComponent::ResetBuffer

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 71 · prototype

```
UE_API void UVoipListenerSynthComponent::ResetBuffer(int32 InStartSample,float JitterDelay)
```

[Разбор связанной реализации](symbols-0561.md#sym-560093)

Комментарий исходника

```
Reset the packet stream buffer if it's already open. Using this call prevents memory churn.
@param InStartSample The expected sample count of the first packet buffered after this function is called.
@param JitterDelay The amount of time we wait before we start playing audio from submitted packets.
```

<a id="sym-560674"></a>

## UVoipListenerSynthComponent::SubmitPacket

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 80 · prototype

```
UE_API void UVoipListenerSynthComponent::SubmitPacket(void * InBuffer,int32 NumBytes,int64 InStartSample,EVoipStreamDataFormat DataFormat)
```

[Разбор связанной реализации](symbols-0561.md#sym-560094)

Комментарий исходника

```
Submit a packet to be enqueued for playback. This should be called AFTER a the stream is opened with OpenPacketStream().
@param InBuffer pointer to a single channel buffer of audio samples.
@param NumBytes the number of bytes referenced by InBuffer.
@param InStartSample the Starting Sample associated with this packet.
@param DataFormat the format of this sample (float, fixed16, etc.)
```

<a id="sym-560675"></a>

## UVoipListenerSynthComponent::ConnectToSplitter

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 85 · prototype

```
UE_API void UVoipListenerSynthComponent::ConnectToSplitter(Audio::FPatchMixerSplitter & InSplitter)
```

[Разбор связанной реализации](symbols-0561.md#sym-560095)

Комментарий исходника

```
Optionally connect this VOIP Synth Component to a splitter.
```

<a id="sym-560676"></a>

## UVoipListenerSynthComponent::IsIdling

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 95 · prototype

```
UE_API bool UVoipListenerSynthComponent::IsIdling()
```

[Разбор связанной реализации](symbols-0561.md#sym-560096)

Комментарий исходника

```
Thread safe way to get whether this synth component still has buffered packets of audio to play back.
This function is used by the Voice Engine to clean up voice sounds when they are not playing back audio
to make space for other sounds to be rendered.

@returns true if this synth component is out of audio to play.
```

<a id="sym-560677"></a>

## UVoipListenerSynthComponent::GetSampleCounter

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 102 · prototype

```
UE_API uint64 UVoipListenerSynthComponent::GetSampleCounter()
```

[Разбор связанной реализации](symbols-0561.md#sym-560097)

Комментарий исходника

```
This function returns the more recent sample counter of the packet currently getting played.
This may prove useful for strongly timing events off of VOIP playback, since VOIP playback has
a highly variable amount of delay.
```

<a id="sym-560678"></a>

## UVoipListenerSynthComponent::BeginDestroy

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 105 · prototype

```
UE_API void UVoipListenerSynthComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0561.md#sym-560098)

<a id="sym-560679"></a>

## UVoipListenerSynthComponent::ForceResync

Plugins/Online/OnlineSubsystemUtils/Source/OnlineSubsystemUtils/Public/VoipListenerSynthComponent.h, строка 111 · prototype

```
void UVoipListenerSynthComponent::ForceResync()
```

[Разбор связанной реализации](symbols-0561.md#sym-560099)

Комментарий исходника

```
This call will check how much audio we have buffered and drop the oldest audio if necessary.
```

<a id="sym-560680"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogSocketSubsystemEOS)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-560681"></a>

## PortToChannel

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 8 · function

```
uint8 PortToChannel(int32 InPort)
```

AST · строки 8–11

```
10 Возвращает InPort > 255 ? InPort % 256 : FMath::Clamp(InPort, 0, 255)
```

<a id="sym-560682"></a>

## FInternetAddrEOS::FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 13 · function

```
FInternetAddrEOS::FInternetAddrEOS()
```

AST · строки 13–17

```
14 Инициализирует — : ProductUserId(nullptr)
15 Пустое тело функции.
```

<a id="sym-560683"></a>

## FInternetAddrEOS::FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 19 · function

```
FInternetAddrEOS::FInternetAddrEOS(const FString & InProductUserId,const FString & InSocketName,const int32 InChannel)
```

AST · строки 19–23

```
20 Инициализирует — : FInternetAddrEOS(InProductUserId)
21 Пустое тело функции.
```

<a id="sym-560684"></a>

## FInternetAddrEOS::FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 25 · function

```
FInternetAddrEOS::FInternetAddrEOS(const FString & InProductUserId)
```

AST · строки 25–31

```
26 Инициализирует — : ProductUserId(nullptr)
28 Ветка препроцессора — #if WITH_EOS_P2P
29   Записывает в ProductUserId значение EOS_ProductUserId_FromString(TCHAR_TO_UTF8(*InProductUserId))
```

<a id="sym-560685"></a>

## FInternetAddrEOS::FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 34 · function

```
FInternetAddrEOS::FInternetAddrEOS(const EOS_ProductUserId InProductUserId,const FString & InSocketName,const int32 InChannel)
```

AST · строки 34–38

```
35 Инициализирует — : FInternetAddrEOS(InProductUserId)
36 Пустое тело функции.
```

<a id="sym-560686"></a>

## FInternetAddrEOS::FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 40 · function

```
FInternetAddrEOS::FInternetAddrEOS(const EOS_ProductUserId InProductUserId)
```

AST · строки 40–43

```
41 Инициализирует — : ProductUserId(InProductUserId)
42 Пустое тело функции.
```

<a id="sym-560687"></a>

## FInternetAddrEOS::FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 45 · function

```
FInternetAddrEOS::FInternetAddrEOS(void * const InProductUserId)
```

AST · строки 45–48

```
46 Инициализирует — : ProductUserId(InProductUserId)
47 Пустое тело функции.
```

<a id="sym-560688"></a>

## FInternetAddrEOS::SetIp

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 51 · function

```
void FInternetAddrEOS::SetIp(uint32)
```

Передаёт управление UE_LOGF с аргументами LogSocketSubsystemEOS, Warning, "Calls to FInternetAddrEOS::SetIp are not valid". Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Calls to FInternetAddrEOS::SetIp are not valid")
```

<a id="sym-560689"></a>

## FInternetAddrEOS::SetIp

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 56 · function

```
void FInternetAddrEOS::SetIp(const TCHAR * InAddr,bool & bIsValid)
```

AST · строки 56–86

```
58 Записывает в bIsValid значение false
60 Если (InAddr == nullptr)
62   Завершает вызов без значения
65 Объявляет — TArray<FString> UrlParts;
66 Объявляет — FString FullAddress = InAddr;
67 Вызывает FullAddress.ParseIntoArray(UrlParts, EOS_URL_SEPARATOR, false)
69 Если (UrlParts.Num() != 2)
71   Завершает вызов без значения
73 Если (UrlParts[0] != EOS_CONNECTION_URL_PREFIX)
75   Завершает вызов без значения
77 Ветка препроцессора — #if WITH_EOS_P2P
78   Записывает в ProductUserId значение EOS_ProductUserId_FromString(TCHAR_TO_UTF8(*UrlParts[1]))
79   Если (EOS_ProductUserId_IsValid(ProductUserId) == EOS_FALSE)
81     Завершает вызов без значения
85 Записывает в bIsValid значение true
```

<a id="sym-560690"></a>

## FInternetAddrEOS::GetIp

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 88 · function

```
void FInternetAddrEOS::GetIp(uint32 & OutAddr) const
```

AST · строки 88–93

```
90 Записывает в OutAddr значение 0u
92 Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Calls to FInternetAddrEOS::GetIp are not valid")
```

<a id="sym-560691"></a>

## FInternetAddrEOS::IsPortValid

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 95 · function

```
bool FInternetAddrEOS::IsPortValid(int32 InPort) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–99

```
98 Возвращает false
```

<a id="sym-560692"></a>

## FInternetAddrEOS::SetPort

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 101 · function

```
void FInternetAddrEOS::SetPort(int32 InPort)
```

Передаёт управление UE_LOGF с аргументами LogSocketSubsystemEOS, Warning, "Calls to FInternetAddrEOS::SetPort are not valid". Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Calls to FInternetAddrEOS::SetPort are not valid")
```

<a id="sym-560693"></a>

## FInternetAddrEOS::GetPort

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 106 · function

```
int32 FInternetAddrEOS::GetPort() const
```

AST · строки 106–111

```
108 Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Calls to FInternetAddrEOS::GetPort are not valid")
110 Возвращает -1
```

<a id="sym-560694"></a>

## FInternetAddrEOS::SetRawIp

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 113 · function

```
void FInternetAddrEOS::SetRawIp(const TArray<uint8> & RawAddr)
```

AST · строки 113–121

```
116 Объявляет — auto ConvertedTCHARData = StringCast<TCHAR>(reinterpret_cast<const ANSICHAR*>(RawAddr.GetData()), RawAddr.Num());
117 Объявляет — const FString IpAsString = FString::ConstructFromPtrSize(ConvertedTCHARData.Get(), ConvertedTCHARData.Length());
119 Объявляет — bool bUnused;
120 Вызывает SetIp(*IpAsString, bUnused)
```

<a id="sym-560695"></a>

## FInternetAddrEOS::GetRawIp

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 123 · function

```
TArray<uint8> FInternetAddrEOS::GetRawIp() const
```

AST · строки 123–138

```
126 Объявляет — const FString StringVersion = ToString(true);
129 Объявляет — auto ConvertedANSIData = StringCast<ANSICHAR>(*StringVersion, StringVersion.Len());
131 Объявляет — TArray<uint8> OutData;
132 Цикл — for (int32 Index = 0; Index < ConvertedANSIData.Length(); ++Index)
134   Вызывает OutData.Add(ConvertedANSIData.Get()[Index])
137 Возвращает OutData
```

<a id="sym-560696"></a>

## FInternetAddrEOS::SetAnyAddress

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 140 · function

```
void FInternetAddrEOS::SetAnyAddress()
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-560697"></a>

## FInternetAddrEOS::SetBroadcastAddress

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 144 · function

```
void FInternetAddrEOS::SetBroadcastAddress()
```

AST · строки 144–146

```
145 Пустое тело функции.
```

<a id="sym-560698"></a>

## FInternetAddrEOS::SetLoopbackAddress

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 148 · function

```
void FInternetAddrEOS::SetLoopbackAddress()
```

AST · строки 148–150

```
149 Пустое тело функции.
```

<a id="sym-560699"></a>

## FInternetAddrEOS::ToString

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 152 · function

```
FString FInternetAddrEOS::ToString(bool bAppendPort) const
```

AST с фрагментами · строки 152–164

```
154 Объявляет — char PuidBuffer[64];
155 Объявляет — int32 BufferLen = 64;
156 Ветка препроцессора — #if WITH_EOS_P2P
157   Если (EOS_ProductUserId_ToString(ProductUserId, PuidBuffer, &BufferLen) != EOS_EResult::EOS_Success)
157     Операция — 
160 Записывает в PuidBuffer[0] значение '\0'
163 Возвращает FString::Printf(TEXT("%s%s%s"), EOS_CONNECTION_URL_PREFIX, EOS_URL_SEPARATOR, UTF8_TO_TCHAR(PuidBuffer))
```

<a id="sym-560700"></a>

## FInternetAddrEOS::GetTypeHash

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 166 · function

```
uint32 FInternetAddrEOS::GetTypeHash() const
```

AST · строки 166–169

```
168 Возвращает GetTypeHashHelper((void*)ProductUserId)
```

<a id="sym-560701"></a>

## FInternetAddrEOS::IsValid

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 171 · function

```
bool FInternetAddrEOS::IsValid() const
```

AST · строки 171–178

```
173 Ветка препроцессора — #if WITH_EOS_P2P
174   Возвращает (EOS_ProductUserId_IsValid(ProductUserId) == EOS_TRUE)
175   Ветка препроцессора — #else
176     Возвращает false
```

<a id="sym-560702"></a>

## FInternetAddrEOS::Clone

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 180 · function

```
TSharedRef<FInternetAddr> FInternetAddrEOS::Clone() const
```

AST · строки 180–183

```
182 Возвращает MakeShared<FInternetAddrEOS>(*this)
```

<a id="sym-560703"></a>

## FInternetAddrEOS::GetProtocolType

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/InternetAddrEOS.cpp, строка 185 · function

```
FName FInternetAddrEOS::GetProtocolType() const
```

AST · строки 185–189

```
187 Объявляет — static FName TypeName = FName(TEXT("EOS"));
188 Возвращает TypeName
```

<a id="sym-560704"></a>

## UNetConnectionEOS::UNetConnectionEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetConnectionEOS.cpp, строка 9 · function

```
UNetConnectionEOS::UNetConnectionEOS(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
10 Инициализирует — : Super(ObjectInitializer) , bIsPassthrough(false) , bHasP2PSession(false)
13 Пустое тело функции.
```

<a id="sym-560705"></a>

## UNetConnectionEOS::InitLocalConnection

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetConnectionEOS.cpp, строка 16 · function

```
void UNetConnectionEOS::InitLocalConnection(UNetDriver * InDriver,FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket,int32 InPacketOverhead)
```

AST · строки 16–27

```
18 Записывает в bIsPassthrough значение !InURL.Host.StartsWith(EOS_CONNECTION_URL_PREFIX, ESearchCase::IgnoreCase)
19 Записывает в bHasP2PSession значение !bIsPassthrough
21 Если (bHasP2PSession)
23   Вызывает DisableAddressResolution()
26 Вызывает Super::InitLocalConnection(InDriver, InSocket, InURL, InState, InMaxPacket, InPacketOverhead)
```

<a id="sym-560706"></a>

## UNetConnectionEOS::InitRemoteConnection

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetConnectionEOS.cpp, строка 29 · function

```
void UNetConnectionEOS::InitRemoteConnection(UNetDriver * InDriver,FSocket * InSocket,const FURL & InURL,const FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket,int32 InPacketOverhead)
```

AST · строки 29–40

```
31 Записывает в bIsPassthrough значение static_cast<UNetDriverEOS*>(InDriver)->bIsPassthrough
32 Записывает в bHasP2PSession значение !bIsPassthrough
34 Если (bHasP2PSession)
36   Вызывает DisableAddressResolution()
39 Вызывает Super::InitRemoteConnection(InDriver, InSocket, InURL, InRemoteAddr, InState, InMaxPacket, InPacketOverhead)
```

<a id="sym-560707"></a>

## UNetConnectionEOS::CleanUp

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetConnectionEOS.cpp, строка 42 · function

```
void UNetConnectionEOS::CleanUp()
```

AST · строки 42–50

```
44 Вызывает Super::CleanUp()
46 Если (bHasP2PSession)
48   Вызывает DestroyEOSConnection()
```

<a id="sym-560708"></a>

## UNetConnectionEOS::DestroyEOSConnection

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetConnectionEOS.cpp, строка 52 · function

```
void UNetConnectionEOS::DestroyEOSConnection()
```

AST · строки 52–67

```
54 Объявляет — FSocket* CurSocket = GetSocket();
56 Если (CurSocket != nullptr && bHasP2PSession)
58   Записывает в bHasP2PSession значение false
60   Объявляет — TSharedPtr<FInternetAddrEOS> RemoteAddrEOS = StaticCastSharedPtr<FInternetAddrEOS>(RemoteAddr);
62   Если (RemoteAddrEOS.IsValid())
64     Вызывает static_cast<FSocketEOS*>(CurSocket)->Close(*RemoteAddrEOS)
```

<a id="sym-560709"></a>

## UNetConnectionEOS::UNetConnectionEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetConnectionEOS.h, строка 17 · prototype

```
UE_API UNetConnectionEOS::UNetConnectionEOS(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0561.md#sym-560704)

<a id="sym-560710"></a>

## UNetConnectionEOS::InitLocalConnection

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetConnectionEOS.h, строка 20 · prototype

```
UE_API void UNetConnectionEOS::InitLocalConnection(UNetDriver * InDriver,FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

[Разбор связанной реализации](symbols-0561.md#sym-560705)

Комментарий исходника

```
~ Begin NetConnection Interface
```

<a id="sym-560711"></a>

## UNetConnectionEOS::InitRemoteConnection

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetConnectionEOS.h, строка 21 · prototype

```
UE_API void UNetConnectionEOS::InitRemoteConnection(UNetDriver * InDriver,FSocket * InSocket,const FURL & InURL,const FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

[Разбор связанной реализации](symbols-0561.md#sym-560706)

<a id="sym-560712"></a>

## UNetConnectionEOS::CleanUp

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetConnectionEOS.h, строка 22 · prototype

```
UE_API void UNetConnectionEOS::CleanUp()
```

[Разбор связанной реализации](symbols-0561.md#sym-560707)

<a id="sym-560713"></a>

## UNetConnectionEOS::DestroyEOSConnection

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetConnectionEOS.h, строка 25 · prototype

```
UE_API void UNetConnectionEOS::DestroyEOSConnection()
```

[Разбор связанной реализации](symbols-0561.md#sym-560708)

<a id="sym-560714"></a>

## UNetDriverEOS::UNetDriverEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetDriverEOS.cpp, строка 13 · function

```
UNetDriverEOS::UNetDriverEOS(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–28

```
14 Инициализирует — :UIpNetDriver(ObjectInitializer)
16 Объявляет — bool bUnused;
19 Если (GConfig->GetBool(TEXT("/Script/OnlineSubsystemEOS.NetDriverEOS"), TEXT("bIsUsingP2PSockets"), bUnused, GEngineIni))
21   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "bIsUsingP2PSockets is deprecated, please remove any related config values")
24 Если (GConfig->GetBool(TEXT("/Script/SocketSubsystemEOS.NetDriverEOSBase"), TEXT("bIsUsingP2PSockets"), bUnused, GEngineIni))
26   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "bIsUsingP2PSockets is deprecated, please remove any related config values")
```

<a id="sym-560715"></a>

## UNetDriverEOS::IsAvailable

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetDriverEOS.cpp, строка 30 · function

```
bool UNetDriverEOS::IsAvailable() const
```

AST · строки 30–44

```
33 Если (IsRunningDedicatedServer())
35   Возвращает false
38 Если (ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(EOS_SOCKETSUBSYSTEM))
40   Возвращает true
43 Возвращает false
```

<a id="sym-560716"></a>

## UNetDriverEOS::InitBase

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetDriverEOS.cpp, строка 46 · function

```
bool UNetDriverEOS::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 46–102

```
48 Если (bIsPassthrough)
50   Вызывает UE_LOGF(LogSocketSubsystemEOS, Verbose, "Running as pass-through")
51   Возвращает Super::InitBase(bInitAsClient, InNotify, URL, bReuseAddressAndPort, Error)
54 Если (!UNetDriver::InitBase(bInitAsClient, InNotify, URL, bReuseAddressAndPort, Error))
56   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Failed to init driver base")
57   Возвращает false
60 Объявляет — FSocketSubsystemEOS* const SocketSubsystem = static_cast<FSocketSubsystemEOS*>(GetSocketSubsystem());
61 Если (!SocketSubsystem)
63   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Could not get socket subsystem")
64   Возвращает false
68 Объявляет — const UWorld* const MyWorld = FindWorld();
71 Объявляет — TSharedRef<FInternetAddr> LocalAddress = SocketSubsystem->GetLocalBindAddr(MyWorld, *GLog);
72 Если (!LocalAddress->IsValid())
75   Записывает в Error значение TEXT("Could not bind local address")
76   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Could not bind local address")
77   Возвращает false
80 Объявляет — FUniqueSocket NewSocket = SocketSubsystem->CreateUniqueSocket(NAME_DGram, TEXT("UE4"), NAME_None);
81 Объявляет — TSharedPtr<FSocket> SharedSocket(NewSocket.Release(), FSocketDeleter(NewSocket.GetDeleter()));
82 Вызывает SetSocketAndLocalAddress(SharedSocket)
84 Если (GetSocket() == nullptr)
86   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Could not create socket")
87   Возвращает false
90 Объявляет — TSharedPtr<FSocketEOS> SharedSocketEOS = StaticCastSharedPtr<FSocketEOS>(SharedSocket);
91 Вызывает check(SharedSocketEOS.IsValid())
93 Вызывает SharedSocketEOS->SetSocketName(GetNetDriverDefinition().ToString())
95 Объявляет — TSharedRef<FInternetAddrEOS> EOSLocalAddress = StaticCastSharedRef<FInternetAddrEOS>(LocalAddress);
97 Вызывает SharedSocketEOS->SetLocalAddress(*EOSLocalAddress)
99 Записывает в LocalAddr значение LocalAddress
101 Возвращает true
```

<a id="sym-560717"></a>

## UNetDriverEOS::InitConnect

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetDriverEOS.cpp, строка 104 · function

```
bool UNetDriverEOS::InitConnect(FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

AST · строки 104–134

```
106 Если (!IsAvailable() || !ConnectURL.Host.StartsWith(EOS_CONNECTION_URL_PREFIX, ESearchCase::IgnoreCase))
108   Вызывает UE_LOGF(LogSocketSubsystemEOS, Verbose, "Connecting using IPNetDriver passthrough. ConnectUrl = (%ls)", *ConnectURL.ToString())
110   Записывает в bIsPassthrough значение true
111   Возвращает Super::InitConnect(InNotify, ConnectURL, Error)
114 Вызывает UE_LOGF(LogSocketSubsystemEOS, Verbose, "Connecting using EOSNetDriver. ConnectUrl = (%ls)", *ConnectURL.ToString())
116 Если (!InitBase(true, InNotify, ConnectURL, false, Error))
118   Возвращает false
121 Объявляет — FSocket* CurSocket = GetSocket();
124 Объявляет — UNetConnectionEOS* Connection = NewObject<UNetConnectionEOS>(NetConnectionClass);
125 Вызывает check(Connection)
128 Записывает в ServerConnection значение Connection
129 Вызывает Connection->InitLocalConnection(this, CurSocket, ConnectURL, USOCK_Pending)
131 Вызывает CreateInitialClientChannels()
133 Возвращает true
```

<a id="sym-560718"></a>

## UNetDriverEOS::InitListen

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetDriverEOS.cpp, строка 136 · function

```
bool UNetDriverEOS::InitListen(FNetworkNotify * InNotify,FURL & LocalURL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 136–166

```
138 Если (!IsAvailable() || LocalURL.HasOption(TEXT("bIsLanMatch")) || LocalURL.HasOption(TEXT("bUseIPSockets")))
140   Вызывает UE_LOGF(LogSocketSubsystemEOS, Verbose, "Init as IPNetDriver listen server. LocalURL = (%ls)", *LocalURL.ToString())
142   Записывает в bIsPassthrough значение true
143   Возвращает Super::InitListen(InNotify, LocalURL, bReuseAddressAndPort, Error)
146 Вызывает UE_LOGF(LogSocketSubsystemEOS, Verbose, "Init as EOSNetDriver listen server. LocalURL = (%ls)", *LocalURL.ToString())
148 Если (!InitBase(false, InNotify, LocalURL, bReuseAddressAndPort, Error))
150   Возвращает false
154 Объявляет — FSocket* CurSocket = GetSocket();
155 Если (!CurSocket->Listen(0))
157   Записывает в Error значение TEXT("Could not listen")
158   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Could not listen on socket")
159   Возвращает false
162 Вызывает InitConnectionlessHandler()
164 Вызывает UE_LOGF(LogSocketSubsystemEOS, Verbose, "Initialized as an EOSP2P listen server")
165 Возвращает true
```

<a id="sym-560719"></a>

## UNetDriverEOS::GetSocketSubsystem

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetDriverEOS.cpp, строка 168 · function

```
ISocketSubsystem * UNetDriverEOS::GetSocketSubsystem()
```

AST · строки 168–180

```
170 Если (bIsPassthrough)
172   Возвращает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)
174 Иначе
176   Объявляет — UWorld* CurrentWorld = FindWorld();
177   Объявляет — FSocketSubsystemEOS* DefaultSocketSubsystem = static_cast<FSocketSubsystemEOS*>(ISocketSubsystem::Get(EOS_SOCKETSUBSYSTEM));
178   Возвращает DefaultSocketSubsystem->GetSocketSubsystemForWorld(CurrentWorld)
```

<a id="sym-560720"></a>

## UNetDriverEOS::Shutdown

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetDriverEOS.cpp, строка 182 · function

```
void UNetDriverEOS::Shutdown()
```

AST · строки 182–203

```
184 Вызывает UE_LOGF(LogSocketSubsystemEOS, Verbose, "Shutting down NetDriver")
186 Вызывает Super::Shutdown()
189 Если (!bIsPassthrough)
191   Если (UNetConnectionEOS* const EOSServerConnection = Cast<UNetConnectionEOS>(ServerConnection))
193     Вызывает EOSServerConnection->DestroyEOSConnection()
195   Перебор — for (UNetConnection* Client : ClientConnections)
197     Если (UNetConnectionEOS* const EOSClient = Cast<UNetConnectionEOS>(Client))
199       Вызывает EOSClient->DestroyEOSConnection()
```

<a id="sym-560721"></a>

## UNetDriverEOS::GetClientPort

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetDriverEOS.cpp, строка 205 · function

```
int UNetDriverEOS::GetClientPort()
```

AST · строки 205–214

```
207 Если (bIsPassthrough)
209   Возвращает Super::GetClientPort()
213 Возвращает 49152
```

<a id="sym-560722"></a>

## UNetDriverEOS::FindWorld

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/NetDriverEOS.cpp, строка 216 · function

```
UWorld * UNetDriverEOS::FindWorld() const
```

AST · строки 216–230

```
218 Объявляет — UWorld* MyWorld = GetWorld();
221 Если (!MyWorld && GEngine)
223   Если (FWorldContext* WorldContext = GEngine->GetWorldContextFromPendingNetGameNetDriver(this))
225     Записывает в MyWorld значение WorldContext->World()
229 Возвращает MyWorld
```

<a id="sym-560723"></a>

## FSocketEOS::FSocketEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 12 · function

```
FSocketEOS::FSocketEOS(FSocketSubsystemEOS & InSocketSubsystem,const FString & InSocketDescription)
```

AST · строки 12–41

```
13 Инициализирует — : FSocket(ESocketType::SOCKTYPE_Datagram, InSocketDescription, NAME_None) , SocketSubsystem(InSocketSubsystem) , bIsListening(false) #if WITH_EOS_P2P , ConnectNotifyCallback(nullptr) , ConnectNotifyId(EOS_INVALID_NOTIFICATIONID) , ClosedNotifyCallback(nullptr) , ClosedNotifyId(EOS_INVALID_NOTIFICATIONID)
23 Записывает в CallbackAliveTracker значение MakeShared<FCallbackBase>()
25 Ветка препроцессора — #if WITH_EOS_P2P
26   Объявляет — FString PacketReliabilityTypeStr;
27   Если (GConfig->GetString(TEXT("SocketSubsystemEOS"), TEXT("PacketReliabilityType"), PacketReliabilityTypeStr, GEngineIni))
29     Объявляет — EOS_EPacketReliability PacketReliabilityType;
30     Если (LexFromString(PacketReliabilityType, *PacketReliabilityTypeStr))
32       Записывает в PacketReliability значение PacketReliabilityType
36   Если (IEOSSDKManager* EOSSDKManager = IEOSSDKManager::Get())
38     Записывает в NetworkStatusChangedDelegateHandle значение EOSSDKManager->OnNetworkStatusChanged.AddRaw(this, &FSocketEOS::OnNetworkStatusChanged)
```

<a id="sym-560724"></a>

## FSocketEOS::~FSocketEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 43 · function

```
FSocketEOS::~FSocketEOS()
```

AST · строки 43–57

```
45 Вызывает Close()
47 Вызывает SocketSubsystem.UnbindSocketName(SocketName)
48 Записывает в LocalAddress значение FInternetAddrEOS()
49 Записывает в CallbackAliveTracker значение nullptr
51 Ветка препроцессора — #if WITH_EOS_P2P
52   Если (IEOSSDKManager* EOSSDKManager = IEOSSDKManager::Get())
54     Вызывает EOSSDKManager->OnNetworkStatusChanged.Remove(NetworkStatusChangedDelegateHandle)
```

<a id="sym-560725"></a>

## FSocketEOS::Shutdown

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 59 · function

```
bool FSocketEOS::Shutdown(ESocketShutdownMode Mode)
```

AST · строки 59–63

```
61 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
62 Возвращает false
```

<a id="sym-560726"></a>

## FSocketEOS::OnNetworkStatusChanged

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 66 · function

```
void FSocketEOS::OnNetworkStatusChanged(EOS_ENetworkStatus OldNetworkStatus,EOS_ENetworkStatus NewNetworkStatus)
```

AST · строки 66–86

```
69 Если (bIsListening)
72   Если (OldNetworkStatus != EOS_ENetworkStatus::EOS_NS_Online && NewNetworkStatus == EOS_ENetworkStatus::EOS_NS_Online)
74     Вызывает Listen(0)
77   Иначе
77     Если (OldNetworkStatus == EOS_ENetworkStatus::EOS_NS_Online && NewNetworkStatus != EOS_ENetworkStatus::EOS_NS_Online)
80       Записывает в ConnectNotifyId значение EOS_INVALID_NOTIFICATIONID
81       Записывает в ClosedNotifyId значение EOS_INVALID_NOTIFICATIONID
82       Записывает в ConnectNotifyCallback значение nullptr
83       Записывает в ClosedNotifyCallback значение nullptr
```

<a id="sym-560727"></a>

## FSocketEOS::Close

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 89 · function

```
bool FSocketEOS::Close()
```

AST · строки 89–125

```
91 Вызывает check(IsInGameThread() && "p2p does not support multithreading")
93 Ветка препроцессора — #if WITH_EOS_P2P
94   Если (ConnectNotifyId != EOS_INVALID_NOTIFICATIONID)
96     Вызывает EOS_P2P_RemoveNotifyPeerConnectionRequest(SocketSubsystem.GetP2PHandle(), ConnectNotifyId)
98   Операция — delete ConnectNotifyCallback
99   Записывает в ConnectNotifyCallback значение nullptr
100   Если (ClosedNotifyId != EOS_INVALID_NOTIFICATIONID)
102     Вызывает EOS_P2P_RemoveNotifyPeerConnectionClosed(SocketSubsystem.GetP2PHandle(), ClosedNotifyId)
104   Операция — delete ClosedNotifyCallback
105   Записывает в ClosedNotifyCallback значение nullptr
107   Объявляет — EOS_P2P_SocketId SocketId = { };
108   Записывает в SocketId.ApiVersion значение 1
109   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_SOCKETID_API_LATEST, 1)
110   Вызывает FCStringAnsi::Strcpy(SocketId.SocketName, TCHAR_TO_UTF8(*SocketName))
112   Объявляет — EOS_P2P_CloseConnectionsOptions Options = { };
113   Записывает в Options.ApiVersion значение 1
114   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_CLOSECONNECTIONS_API_LATEST, 1)
115   Записывает в Options.LocalUserId значение SocketSubsystem.GetLocalUserId()
116   Записывает в Options.SocketId значение &SocketId
118   Объявляет — EOS_EResult Result = EOS_P2P_CloseConnections(SocketSubsystem.GetP2PHandle(), &Options);
120   Вызывает UE_LOGF(LogSocketSubsystemEOS, Log, "Closing socket (%ls) with result (%ls)", *SocketName, *LexToString(Result))
122   Вызывает ClosedRemotes.Empty()
124 Возвращает true
```

<a id="sym-560728"></a>

## FSocketEOS::Bind

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 127 · function

```
bool FSocketEOS::Bind(const FInternetAddr & Addr)
```

AST · строки 127–147

```
129 Вызывает check(IsInGameThread() && "p2p does not support multithreading")
131 Если (!Addr.IsValid())
133   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Attempted to bind to invalid address. Address = (%ls)", *Addr.ToString(true))
134   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EADDRNOTAVAIL)
135   Возвращает false
138 Если (!SocketSubsystem.BindSocketName(SocketName))
140   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Attempted to bind a socket to a port in use. NewAddress = (%ls)", *Addr.ToString(true))
142   Возвращает false
145 Вызывает UE_LOGF(LogSocketSubsystemEOS, Verbose, "Successfully bound socket (%ls) to address (%ls)", *SocketName, *Addr.ToString(true))
146 Возвращает true
```

<a id="sym-560729"></a>

## FSocketEOS::Connect

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 149 · function

```
bool FSocketEOS::Connect(const FInternetAddr & Addr)
```

AST · строки 149–154

```
152 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
153 Возвращает false
```

<a id="sym-560730"></a>

## FSocketEOS::Listen

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 156 · function

```
bool FSocketEOS::Listen(int32)
```

AST · строки 156–220

```
158 Вызывает check(IsInGameThread() && "p2p does not support multithreading")
160 Ветка препроцессора — #if WITH_EOS_P2P
162   Объявляет — EOS_P2P_SocketId SocketId = { };
163   Записывает в SocketId.ApiVersion значение 1
164   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_SOCKETID_API_LATEST, 1)
165   Вызывает FCStringAnsi::Strcpy(SocketId.SocketName, TCHAR_TO_UTF8(*SocketName))
167   Объявляет — EOS_P2P_AddNotifyPeerConnectionRequestOptions Options = { };
168   Записывает в Options.ApiVersion значение 1
169   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_ADDNOTIFYPEERCONNECTIONREQUEST_API_LATEST, 1)
170   Записывает в Options.LocalUserId значение SocketSubsystem.GetLocalUserId()
171   Записывает в Options.SocketId значение &SocketId
173   Записывает в ConnectNotifyCallback значение new FConnectNotifyCallback(CallbackAliveTracker)
174   Записывает в ConnectNotifyCallback->CallbackLambda значение [this](const EOS_P2P_OnIncomingConnectionRequestInfo* Info) { char PuidBuffer[64]; int32 BufferLen = 64; if (EOS_ProductUserId_ToString(Info->RemoteUserId, PuidBuffer, &BufferLen) != EOS_EResult::EOS_Success) { PuidBuffer[0] = '\0'; } FString RemoteUser(PuidBuffer); if (Info->LocalUserId == SocketSubsystem.GetLocalUserId() && FCStringAnsi::Stricmp(Info->SocketId->SocketName, TCHAR_TO_UTF8(*SocketName)) == 0) { // In case they disconnected and then reconnected, remove them from our closed list FInternetAddrEOS RemoteAddress(Info->RemoteUserId); ClosedRemotes.Remove(RemoteAddress); EOS_P2P_SocketId SocketId = { }; SocketId.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_P2P_SOCKETID_API_LATEST, 1); FCStringAnsi::Strcpy(SocketId.SocketName, Info->SocketId->SocketName); EOS_P2P_AcceptConnectionOptions Options = { }; Options.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_P2P_ACCEPTCONNECTION_API_LATEST, 1); Options.LocalUserId = SocketSubsystem.GetLocalUserId(); Options.RemoteUserId = Info->RemoteUserId; Options.SocketId = &SocketId; UE_LOGF(LogSocketSubsystemEOS, VeryVerbose, "Calling EOS_P2P_AcceptConnection SocketId=[%s]", SocketId.SocketName); EOS_EResult AcceptResult = EOS_P2P_AcceptConnection(SocketSubsystem.GetP2PHandle(), &Options); UE_CLOGF(AcceptResult == EOS_EResult::EOS_Success, LogSocketSubsystemEOS, Log, "EOS_P2P_AcceptConnection RemoteUser=[%ls] SocketId=[%s] Result=[%ls]", *RemoteUser, SocketId.SocketName, *LexToString(AcceptResult)); UE_CLOGF(AcceptResult != EOS_EResult::EOS_Success, LogSocketSubsystemEOS, Error, "EOS_P2P_AcceptConnection RemoteUser=[%ls] SocketId=[%s] Result=[%ls]", *RemoteUser, SocketId.SocketName, *LexToString(AcceptResult)); } else { UE_LOGF(LogSocketSubsystemEOS, Warning, "Ignoring connection request from RemoteUser=[%ls] SocketId=[%s]", *RemoteUser, Info->SocketId->SocketName); } }
211   Записывает в ConnectNotifyId значение EOS_P2P_AddNotifyPeerConnectionRequest(SocketSubsystem.GetP2PHandle(), &Options, ConnectNotifyCallback, ConnectNotifyCallback->GetCallbackPtr())
214   Вызывает RegisterClosedNotification()
217 Записывает в bIsListening значение true
219 Возвращает true
```

<a id="sym-560731"></a>

## FSocketEOS::Listen::__anon5b266ad10102

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 175 · function

```
FSocketEOS::Listen::__anon5b266ad10102(const EOS_P2P_OnIncomingConnectionRequestInfo* Info)
```

Лямбда AST · строки 175–210

```
174 Захват лямбды — [this]
176 Объявляет — char PuidBuffer[64];
177 Объявляет — int32 BufferLen = 64;
178 Если (EOS_ProductUserId_ToString(Info->RemoteUserId, PuidBuffer, &BufferLen) != EOS_EResult::EOS_Success)
180   Записывает в PuidBuffer[0] значение '\0'
182 Объявляет — FString RemoteUser(PuidBuffer);
184 Если (Info->LocalUserId == SocketSubsystem.GetLocalUserId() && FCStringAnsi::Stricmp(Info->SocketId->SocketName, TCHAR_TO_UTF8(*SocketName)) == 0)
187   Объявляет — FInternetAddrEOS RemoteAddress(Info->RemoteUserId);
188   Вызывает ClosedRemotes.Remove(RemoteAddress)
190   Объявляет — EOS_P2P_SocketId SocketId = { };
191   Записывает в SocketId.ApiVersion значение 1
192   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_SOCKETID_API_LATEST, 1)
193   Вызывает FCStringAnsi::Strcpy(SocketId.SocketName, Info->SocketId->SocketName)
195   Объявляет — EOS_P2P_AcceptConnectionOptions Options = { };
196   Записывает в Options.ApiVersion значение 1
197   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_ACCEPTCONNECTION_API_LATEST, 1)
198   Записывает в Options.LocalUserId значение SocketSubsystem.GetLocalUserId()
199   Записывает в Options.RemoteUserId значение Info->RemoteUserId
200   Записывает в Options.SocketId значение &SocketId
201   Вызывает UE_LOGF(LogSocketSubsystemEOS, VeryVerbose, "Calling EOS_P2P_AcceptConnection SocketId=[%s]", SocketId.SocketName)
202   Объявляет — EOS_EResult AcceptResult = EOS_P2P_AcceptConnection(SocketSubsystem.GetP2PHandle(), &Options);
203   Вызывает UE_CLOGF(AcceptResult == EOS_EResult::EOS_Success, LogSocketSubsystemEOS, Log, "EOS_P2P_AcceptConnection RemoteUser=[%ls] SocketId=[%s] Result=[%ls]", *RemoteUser, SocketId.SocketName, *LexToString(AcceptResult))
204   Вызывает UE_CLOGF(AcceptResult != EOS_EResult::EOS_Success, LogSocketSubsystemEOS, Error, "EOS_P2P_AcceptConnection RemoteUser=[%ls] SocketId=[%s] Result=[%ls]", *RemoteUser, SocketId.SocketName, *LexToString(AcceptResult))
206 Иначе
208   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Ignoring connection request from RemoteUser=[%ls] SocketId=[%s]", *RemoteUser, Info->SocketId->SocketName)
```

<a id="sym-560732"></a>

## FSocketEOS::WaitForPendingConnection

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 222 · function

```
bool FSocketEOS::WaitForPendingConnection(bool & bHasPendingConnection,const FTimespan & WaitTime)
```

AST · строки 222–227

```
225 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
226 Возвращает false
```

<a id="sym-560733"></a>

## FSocketEOS::HasPendingData

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 229 · function

```
bool FSocketEOS::HasPendingData(uint32 & PendingDataSize)
```

AST · строки 229–261

```
231 Вызывает check(IsInGameThread() && "p2p does not support multithreading")
233 Записывает в PendingDataSize значение 0
235 Ветка препроцессора — #if WITH_EOS_P2P
236   Объявляет — EOS_P2P_GetNextReceivedPacketSizeOptions Options = { };
237   Записывает в Options.ApiVersion значение 2
238   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_GETNEXTRECEIVEDPACKETSIZE_API_LATEST, 2)
239   Записывает в Options.LocalUserId значение SocketSubsystem.GetLocalUserId()
240   Объявляет — uint8 Channel = GetTypeHash(SocketName);
241   Записывает в Options.RequestedChannel значение &Channel
243   Объявляет — EOS_EResult Result = EOS_P2P_GetNextReceivedPacketSize(SocketSubsystem.GetP2PHandle(), &Options, &PendingDataSize);
244   Если (Result == EOS_EResult::EOS_NotFound)
246     Возвращает false
248   Если (Result != EOS_EResult::EOS_Success)
250     Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "EOS_P2P_GetNextReceivedPacketSize for socket [%ls] (Channel [%d]) returned result code = [%ls]", *SocketName, Channel, *LexToString(Result))
253     Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EINVAL)
254     Возвращает false
257   Возвращает true
258   Ветка препроцессора — #else
259     Возвращает false
```

<a id="sym-560734"></a>

## FSocketEOS::Accept

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 263 · function

```
FSocket * FSocketEOS::Accept(const FString & InSocketDescription)
```

AST · строки 263–268

```
266 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
267 Возвращает nullptr
```

<a id="sym-560735"></a>

## FSocketEOS::Accept

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 270 · function

```
FSocket * FSocketEOS::Accept(FInternetAddr & OutAddr,const FString & InSocketDescription)
```

AST · строки 270–275

```
273 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
274 Возвращает nullptr
```

<a id="sym-560736"></a>

## FSocketEOS::SendTo

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 277 · function

```
bool FSocketEOS::SendTo(const uint8 * Data,int32 Count,int32 & OutBytesSent,const FInternetAddr & Destination)
```

AST · строки 277–372

```
279 Вызывает check(IsInGameThread() && "p2p does not support multithreading")
281 Записывает в OutBytesSent значение 0
283 Если (!SocketSubsystem.GetSocketSubsystemEOSUtils()->IsLoggedIn())
285   Вызывает UE_LOGF(LogSocketSubsystemEOS, VeryVerbose, "FSocketEOS::SendTo - Local user is logged out")
287   Возвращает false
290 Если (!Destination.IsValid())
292   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Unable to send data, invalid DestinationAddress=[%ls]", *Destination.ToString(true))
294   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EADDRNOTAVAIL)
295   Возвращает false
298 Ветка препроцессора — #if WITH_EOS_P2P
299   Если (Count > EOS_P2P_MAX_PACKET_SIZE)
301     Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Unable to send data, data over maximum size. Amount=[%d/%d] DestinationAddress=[%ls]", Count, EOS_P2P_MAX_PACKET_SIZE, *Destination.ToString(true))
303     Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EMSGSIZE)
304     Возвращает false
307   Если (Count < 0)
309     Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Unable to send data, data invalid. Amount=[%d/%d] DestinationAddress=[%ls]", Count, EOS_P2P_MAX_PACKET_SIZE, *Destination.ToString(true))
311     Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EINVAL)
312     Возвращает false
316 Если (Data == nullptr && Count != 0)
318   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Unable to send data, data invalid. DestinationAddress=[%ls]", *Destination.ToString(true))
320   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EINVAL)
321   Возвращает false
324 Объявляет — const FInternetAddrEOS& DestinationAddress = static_cast<const FInternetAddrEOS&>(Destination);
327 Если (WasClosed(DestinationAddress))
329   Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "Unable to send data to closed connection. DestinationAddress=[%ls]", *Destination.ToString(true))
331   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_ECONNREFUSED)
332   Возвращает false
335 Ветка препроцессора — #if WITH_EOS_P2P
337   Вызывает RegisterClosedNotification()
339   Объявляет — EOS_P2P_SocketId SocketId = { };
340   Записывает в SocketId.ApiVersion значение 1
341   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_SOCKETID_API_LATEST, 1)
342   Вызывает FCStringAnsi::Strcpy(SocketId.SocketName, TCHAR_TO_UTF8(*SocketName))
344   Объявляет — EOS_P2P_SendPacketOptions Options = { };
345   Записывает в Options.ApiVersion значение 3
346   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_SENDPACKET_API_LATEST, 3)
347   Записывает в Options.LocalUserId значение SocketSubsystem.GetLocalUserId()
348   Записывает в Options.RemoteUserId значение DestinationAddress.GetProductUserId()
349   Записывает в Options.SocketId значение &SocketId
350   Записывает в Options.bAllowDelayedDelivery значение EOS_TRUE
351   Записывает в Options.Reliability значение PacketReliability
352   Записывает в Options.Channel значение GetTypeHash(SocketName)
353   Записывает в Options.DataLengthBytes значение Count
354   Записывает в Options.Data значение Data
356   Вызывает UE_LOGF(LogSocketSubsystemEOS, VeryVerbose, "Calling EOS_P2P_SendPacket DestinationAddress=[%ls] SocketId=[%s]", *DestinationAddress.ToString(true), SocketId.SocketName)
357   Объявляет — EOS_EResult SendResult = EOS_P2P_SendPacket(SocketSubsystem.GetP2PHandle(), &Options);
358   Если (SendResult != EOS_EResult::EOS_Success)
360     Вызывает UE_LOGF(LogSocketSubsystemEOS, Error, "EOS_P2P_SendPacket DestinationAddress=[%ls] SocketId=[%s] Result=[%ls]", *DestinationAddress.ToString(true), SocketId.SocketName, *LexToString(SendResult))
363     Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EINVAL)
364     Возвращает false
366   Вызывает UE_LOGF(LogSocketSubsystemEOS, VeryVerbose, "EOS_P2P_SendPacket DestinationAddress=[%ls] SocketId=[%s] Result=[%ls]", *DestinationAddress.ToString(true), SocketId.SocketName,*LexToString(SendResult))
367   Записывает в OutBytesSent значение Count
368   Возвращает true
369   Ветка препроцессора — #else
370     Возвращает false
```

<a id="sym-560737"></a>

## FSocketEOS::Send

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 374 · function

```
bool FSocketEOS::Send(const uint8 * Data,int32 Count,int32 & BytesSent)
```

AST · строки 374–380

```
377 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
378 Записывает в BytesSent значение 0
379 Возвращает false
```

<a id="sym-560738"></a>

## FSocketEOS::RecvFrom

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 382 · function

```
bool FSocketEOS::RecvFrom(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,ESocketReceiveFlags::Type Flags)
```

AST · строки 382–447

```
384 Вызывает check(IsInGameThread() && "p2p does not support multithreading")
385 Записывает в BytesRead значение 0
387 Если (!SocketSubsystem.GetSocketSubsystemEOSUtils()->IsLoggedIn())
389   Вызывает UE_LOGF(LogSocketSubsystemEOS, VeryVerbose, "FSocketEOS::RecvFrom - Local user is logged out")
391   Возвращает false
394 Если (BufferSize < 0)
396   Вызывает UE_LOGF(LogSocketSubsystemEOS, Error, "Unable to receive data, receiving buffer was invalid. BufferSize=[%d]", BufferSize)
398   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EINVAL)
399   Возвращает false
402 Если (Flags != ESocketReceiveFlags::None)
405   Вызывает UE_LOGF(LogSocketSubsystemEOS, Error, "Socket receive Flags=[%d] are not supported", int32(Flags))
407   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
408   Возвращает false
411 Ветка препроцессора — #if WITH_EOS_P2P
412   Объявляет — EOS_P2P_ReceivePacketOptions Options = { };
413   Записывает в Options.ApiVersion значение 2
414   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_RECEIVEPACKET_API_LATEST, 2)
415   Записывает в Options.LocalUserId значение SocketSubsystem.GetLocalUserId()
416   Записывает в Options.MaxDataSizeBytes значение BufferSize
417   Объявляет — uint8 Channel = GetTypeHash(SocketName);
418   Записывает в Options.RequestedChannel значение &Channel
420   Объявляет — EOS_ProductUserId RemoteUserId = nullptr;
421   Объявляет — EOS_P2P_SocketId SocketId;
423   Вызывает UE_LOGF(LogSocketSubsystemEOS, VeryVerbose, "Calling EOS_P2P_ReceivePacket RequestedChannel=[%lld]", Options.RequestedChannel)
424   Объявляет — EOS_EResult ReceiveResult = EOS_P2P_ReceivePacket(SocketSubsystem.GetP2PHandle(), &Options, &RemoteUserId, &SocketId, &Channel, Data, (uint32*)&BytesRead);
425   Если (ReceiveResult == EOS_EResult::EOS_NotFound)
428     Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EWOULDBLOCK)
429     Возвращает false
431   Иначе
431     Если (ReceiveResult != EOS_EResult::EOS_Success)
433       Вызывает UE_LOGF(LogSocketSubsystemEOS, Error, "EOS_P2P_ReceivePacket RequestedChannel=[%lld] Result=[%ls]", Options.RequestedChannel, *LexToString(ReceiveResult))
436       Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EINVAL)
437       Возвращает false
440   Объявляет — FInternetAddrEOS& SourceAddress = static_cast<FInternetAddrEOS&>(Source);
441   Вызывает SourceAddress.SetProductUserId(RemoteUserId)
443   Возвращает true
444   Ветка препроцессора — #else
445     Возвращает false
```

<a id="sym-560739"></a>

## FSocketEOS::Recv

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 449 · function

```
bool FSocketEOS::Recv(uint8 * Data,int32 BufferSize,int32 & BytesRead,ESocketReceiveFlags::Type Flags)
```

AST · строки 449–454

```
451 Записывает в BytesRead значение 0
452 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
453 Возвращает false
```

<a id="sym-560740"></a>

## FSocketEOS::Wait

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 456 · function

```
bool FSocketEOS::Wait(ESocketWaitConditions::Type Condition,FTimespan WaitTime)
```

AST · строки 456–460

```
458 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
459 Возвращает false
```

<a id="sym-560741"></a>

## FSocketEOS::GetConnectionState

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 462 · function

```
ESocketConnectionState FSocketEOS::GetConnectionState()
```

AST · строки 462–465

```
464 Возвращает ESocketConnectionState::SCS_NotConnected
```

<a id="sym-560742"></a>

## FSocketEOS::GetAddress

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 467 · function

```
void FSocketEOS::GetAddress(FInternetAddr & OutAddr)
```

Выполняет присваивание OutAddr из LocalAddress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 467–470

```
469 Записывает в OutAddr значение LocalAddress
```

<a id="sym-560743"></a>

## FSocketEOS::GetPeerAddress

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 472 · function

```
bool FSocketEOS::GetPeerAddress(FInternetAddr & OutAddr)
```

AST · строки 472–476

```
474 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
475 Возвращает false
```

<a id="sym-560744"></a>

## FSocketEOS::SetNonBlocking

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 478 · function

```
bool FSocketEOS::SetNonBlocking(bool bIsNonBlocking)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 478–481

```
480 Возвращает true
```

<a id="sym-560745"></a>

## FSocketEOS::SetBroadcast

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 483 · function

```
bool FSocketEOS::SetBroadcast(bool bAllowBroadcast)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 483–486

```
485 Возвращает true
```

<a id="sym-560746"></a>

## FSocketEOS::SetNoDelay

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 488 · function

```
bool FSocketEOS::SetNoDelay(bool bIsNoDelay)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 488–491

```
490 Возвращает true
```

<a id="sym-560747"></a>

## FSocketEOS::JoinMulticastGroup

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 493 · function

```
bool FSocketEOS::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

AST · строки 493–497

```
495 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
496 Возвращает false
```

<a id="sym-560748"></a>

## FSocketEOS::LeaveMulticastGroup

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 499 · function

```
bool FSocketEOS::LeaveMulticastGroup(const FInternetAddr & GroupAddress)
```

AST · строки 499–503

```
501 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
502 Возвращает false
```

<a id="sym-560749"></a>

## FSocketEOS::SetMulticastLoopback

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 505 · function

```
bool FSocketEOS::SetMulticastLoopback(bool bLoopback)
```

AST · строки 505–509

```
507 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
508 Возвращает false
```

<a id="sym-560750"></a>

## FSocketEOS::SetMulticastTtl

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 511 · function

```
bool FSocketEOS::SetMulticastTtl(uint8 TimeToLive)
```

AST · строки 511–515

```
513 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
514 Возвращает false
```

<a id="sym-560751"></a>

## FSocketEOS::JoinMulticastGroup

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 517 · function

```
bool FSocketEOS::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

AST · строки 517–521

```
519 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
520 Возвращает false
```

<a id="sym-560752"></a>

## FSocketEOS::LeaveMulticastGroup

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 523 · function

```
bool FSocketEOS::LeaveMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

AST · строки 523–527

```
525 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
526 Возвращает false
```

<a id="sym-560753"></a>

## FSocketEOS::SetMulticastInterface

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 529 · function

```
bool FSocketEOS::SetMulticastInterface(const FInternetAddr & InterfaceAddress)
```

AST · строки 529–533

```
531 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
532 Возвращает false
```

<a id="sym-560754"></a>

## FSocketEOS::SetReuseAddr

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 535 · function

```
bool FSocketEOS::SetReuseAddr(bool bAllowReuse)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 535–538

```
537 Возвращает true
```

<a id="sym-560755"></a>

## FSocketEOS::SetLinger

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 540 · function

```
bool FSocketEOS::SetLinger(bool bShouldLinger,int32 Timeout)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 540–543

```
542 Возвращает true
```

<a id="sym-560756"></a>

## FSocketEOS::SetRecvErr

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 545 · function

```
bool FSocketEOS::SetRecvErr(bool bUseErrorQueue)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 545–548

```
547 Возвращает true
```

<a id="sym-560757"></a>

## FSocketEOS::SetSendBufferSize

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 550 · function

```
bool FSocketEOS::SetSendBufferSize(int32 Size,int32 & NewSize)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 550–553

```
552 Возвращает true
```

<a id="sym-560758"></a>

## FSocketEOS::SetReceiveBufferSize

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 555 · function

```
bool FSocketEOS::SetReceiveBufferSize(int32 Size,int32 & NewSize)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 555–558

```
557 Возвращает true
```

<a id="sym-560759"></a>

## FSocketEOS::GetPortNo

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 560 · function

```
int32 FSocketEOS::GetPortNo()
```

Возвращает результат GetTypeHash с аргументами SocketName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает GetTypeHash(SocketName)
```

<a id="sym-560760"></a>

## FSocketEOS::SetLocalAddress

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 565 · function

```
void FSocketEOS::SetLocalAddress(const FInternetAddrEOS & InLocalAddress)
```

Выполняет присваивание LocalAddress из InLocalAddress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 565–568

```
567 Записывает в LocalAddress значение InLocalAddress
```

<a id="sym-560761"></a>

## FSocketEOS::SetSocketName

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 570 · function

```
void FSocketEOS::SetSocketName(const FString & InSocketName)
```

Выполняет присваивание SocketName из InSocketName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 570–573

```
572 Записывает в SocketName значение InSocketName
```

<a id="sym-560762"></a>

## FSocketEOS::Close

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 575 · function

```
bool FSocketEOS::Close(const FInternetAddrEOS & RemoteAddress)
```

AST · строки 575–618

```
577 Вызывает check(IsInGameThread() && "p2p does not support multithreading")
579 Если (!RemoteAddress.IsValid())
581   Вызывает UE_LOGF(LogSocketSubsystemEOS, Error, "Unable to close socket with RemoteAddress=[%ls] as it is invalid", *RemoteAddress.ToString(true))
582   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EADDRNOTAVAIL)
583   Возвращает false
586 Ветка препроцессора — #if WITH_EOS_P2P
588   Вызывает ClosedRemotes.Add(RemoteAddress)
590   Объявляет — EOS_P2P_SocketId SocketId = { };
591   Записывает в SocketId.ApiVersion значение 1
592   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_SOCKETID_API_LATEST, 1)
593   Вызывает FCStringAnsi::Strcpy(SocketId.SocketName, TCHAR_TO_UTF8(*SocketName))
595   Объявляет — EOS_P2P_CloseConnectionOptions Options = { };
596   Записывает в Options.ApiVersion значение 1
597   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_CLOSECONNECTION_API_LATEST, 1)
598   Записывает в Options.LocalUserId значение SocketSubsystem.GetLocalUserId()
599   Записывает в Options.RemoteUserId значение RemoteAddress.GetProductUserId()
600   Записывает в Options.SocketId значение &SocketId
602   Вызывает UE_LOGF(LogSocketSubsystemEOS, VeryVerbose, "Calling EOS_P2P_CloseConnection RemoteAddress=[%ls] SocketId=[%s])", *RemoteAddress.ToString(true), SocketId.SocketName)
603   Объявляет — EOS_EResult CloseResult = EOS_P2P_CloseConnection(SocketSubsystem.GetP2PHandle(), &Options);
604   Если (CloseResult != EOS_EResult::EOS_Success)
606     Вызывает UE_LOGF(LogSocketSubsystemEOS, Error, "EOS_P2P_CloseConnection RemoteAddress=[%ls] SocketId=[%s] Result=[%ls]", *RemoteAddress.ToString(true), SocketId.SocketName, *LexToString(CloseResult))
609     Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EINVAL)
610     Возвращает false
613   Вызывает UE_LOGF(LogSocketSubsystemEOS, Log, "EOS_P2P_CloseConnection RemoteAddress=[%ls] SocketId=[%s] Result=[%ls]", *RemoteAddress.ToString(true), SocketId.SocketName, *LexToString(CloseResult))
614   Возвращает true
615   Ветка препроцессора — #else
616     Возвращает false
```

<a id="sym-560763"></a>

## FSocketEOS::RegisterClosedNotification

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 620 · function

```
void FSocketEOS::RegisterClosedNotification()
```

AST · строки 620–649

```
622 Ветка препроцессора — #if WITH_EOS_P2P
623   Если (ClosedNotifyId != EOS_INVALID_NOTIFICATIONID)
626     Завершает вызов без значения
629   Объявляет — EOS_P2P_SocketId SocketId = { };
630   Записывает в SocketId.ApiVersion значение 1
631   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_SOCKETID_API_LATEST, 1)
632   Вызывает FCStringAnsi::Strcpy(SocketId.SocketName, TCHAR_TO_UTF8(*SocketName))
634   Объявляет — EOS_P2P_AddNotifyPeerConnectionClosedOptions Options = { };
635   Записывает в Options.ApiVersion значение 1
636   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_ADDNOTIFYPEERCONNECTIONCLOSED_API_LATEST, 1)
637   Записывает в Options.LocalUserId значение SocketSubsystem.GetLocalUserId()
638   Записывает в Options.SocketId значение &SocketId
640   Записывает в ClosedNotifyCallback значение new FClosedNotifyCallback(CallbackAliveTracker)
641   Записывает в ClosedNotifyCallback->CallbackLambda значение [this](const EOS_P2P_OnRemoteConnectionClosedInfo* Info) { // Add this connection to the list of closed ones FInternetAddrEOS RemoteAddress(Info->RemoteUserId); ClosedRemotes.Add(RemoteAddress); }
647   Записывает в ClosedNotifyId значение EOS_P2P_AddNotifyPeerConnectionClosed(SocketSubsystem.GetP2PHandle(), &Options, ClosedNotifyCallback, ClosedNotifyCallback->GetCallbackPtr())
```

<a id="sym-560764"></a>

## FSocketEOS::RegisterClosedNotification::__anon5b266ad10202

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketEOS.cpp, строка 642 · function

```
FSocketEOS::RegisterClosedNotification::__anon5b266ad10202(const EOS_P2P_OnRemoteConnectionClosedInfo* Info)
```

Лямбда AST · строки 642–646

```
641 Захват лямбды — [this]
644 Объявляет — FInternetAddrEOS RemoteAddress(Info->RemoteUserId);
645 Вызывает ClosedRemotes.Add(RemoteAddress)
```

<a id="sym-560765"></a>

## __anon977edfe00111::LexFromString

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 18 · function

```
EOS_ERelayControl __anon977edfe00111::LexFromString(const FString & Value)
```

AST · строки 18–35

```
20 Если (Value == TEXT("NoRelays"))
22   Возвращает EOS_ERelayControl::EOS_RC_NoRelays
24 Если (Value == TEXT("AllowRelays"))
26   Возвращает EOS_ERelayControl::EOS_RC_AllowRelays
28 Если (Value == TEXT("ForceRelays"))
30   Возвращает EOS_ERelayControl::EOS_RC_ForceRelays
33 Вызывает checkNoEntry()
34 Возвращает EOS_ERelayControl::EOS_RC_AllowRelays
```

<a id="sym-560766"></a>

## FSocketSubsystemEOS::FSocketSubsystemEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 43 · function

```
FSocketSubsystemEOS::FSocketSubsystemEOS(IEOSPlatformHandlePtr InPlatformHandle,ISocketSubsystemEOSUtilsPtr InUtils)
```

AST · строки 43–60

```
44 Инициализирует — : Utils(InUtils) , LastSocketError(ESocketErrors::SE_NO_ERROR)
47 Ветка препроцессора — #if WITH_EOS_P2P
48   Объявляет — bool bEnable = true;
49   Вызывает GConfig->GetBool(TEXT("SocketSubsystemEOS"), TEXT("bEnable"), bEnable, GEngineIni)
51   Если (bEnable)
53     Записывает в P2PHandle значение EOS_Platform_GetP2PInterface(*InPlatformHandle)
54     Если (P2PHandle == nullptr)
56       Вызывает UE_LOGF(LogSocketSubsystemEOS, Error, "FOnlineSubsystemEOS: failed to init EOS platform, couldn't get p2p handle")
```

<a id="sym-560767"></a>

## FSocketSubsystemEOS::~FSocketSubsystemEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 62 · function

```
FSocketSubsystemEOS::~FSocketSubsystemEOS()
```

Выполняет присваивание Utils из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в Utils значение nullptr
```

<a id="sym-560768"></a>

## FSocketSubsystemEOS::GetSocketSubsystemForWorld

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 67 · function

```
FSocketSubsystemEOS * FSocketSubsystemEOS::GetSocketSubsystemForWorld(UWorld * InWorld)
```

AST · строки 67–86

```
69 Объявляет — FSocketSubsystemEOS** Result = SocketSubsystemEOSPerWorldMap.Find(InWorld);
71 Если (!Result)
73   Перебор — for (FSocketSubsystemEOS* SocketSubsystem : SocketSubsystemEOSInstances)
75     Объявляет — const UWorld* NewWorld = GetWorldForOnline(SocketSubsystem->Utils->GetSubsystemInstanceName());
77     Если (NewWorld == InWorld)
79       Вызывает SocketSubsystemEOSPerWorldMap.Add(InWorld, SocketSubsystem)
80       Возвращает SocketSubsystem
85 Возвращает Result ? *Result : nullptr
```

<a id="sym-560769"></a>

## FSocketSubsystemEOS::Init

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 88 · function

```
bool FSocketSubsystemEOS::Init(FString & Error)
```

AST · строки 88–118

```
90 Вызывает SocketSubsystemEOSInstances.Add(this)
92 Объявляет — FSocketSubsystemModule& SocketSubsystem = FModuleManager::LoadModuleChecked<FSocketSubsystemModule>("Sockets");
93 Вызывает SocketSubsystem.RegisterSocketSubsystem(EOS_SOCKETSUBSYSTEM, this, false)
95 Ветка препроцессора — #if WITH_EOS_P2P
96   Если (P2PHandle)
98     Объявляет — FString RelayControlStr;
99     Вызывает GConfig->GetString(TEXT("SocketSubsystemEOS"), TEXT("RelayControl"), RelayControlStr, GEngineIni)
100     Если (!RelayControlStr.IsEmpty())
102       Объявляет — EOS_P2P_SetRelayControlOptions Options = {};
103       Записывает в Options.ApiVersion значение 1
104       Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_P2P_SETRELAYCONTROL_API_LATEST, 1)
106       Записывает в Options.RelayControl значение LexFromString(RelayControlStr)
108       Объявляет — EOS_EResult Result = EOS_P2P_SetRelayControl(P2PHandle, &Options);
109       Если (Result != EOS_EResult::EOS_Success && Result != EOS_EResult::EOS_NoChange)
111         Вызывает UE_LOGF(LogSocketSubsystemEOS, Warning, "[FSocketSubsystemEOS::Init] EOS_P2P_SetRelayControl failed with result [%ls]", *LexToString(Result))
117 Возвращает true
```

<a id="sym-560770"></a>

## FSocketSubsystemEOS::Shutdown

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 120 · function

```
void FSocketSubsystemEOS::Shutdown()
```

AST · строки 120–131

```
122 Вызывает RemoveFromStaticContainers()
125 Вызывает TrackedSockets.Reset()
127 Если (FSocketSubsystemModule* SocketSubsystem = FModuleManager::GetModulePtr<FSocketSubsystemModule>("Sockets"))
129   Вызывает SocketSubsystem->UnregisterSocketSubsystem(EOS_SOCKETSUBSYSTEM)
```

<a id="sym-560771"></a>

## FSocketSubsystemEOS::RemoveFromStaticContainers

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 133 · function

```
void FSocketSubsystemEOS::RemoveFromStaticContainers()
```

AST · строки 133–144

```
135 Цикл — for (TMap<UWorld*, FSocketSubsystemEOS*>::TIterator Iter(SocketSubsystemEOSPerWorldMap); Iter; ++Iter)
137   Если (Iter.Value() == this)
139     Вызывает Iter.RemoveCurrent()
143 Вызывает SocketSubsystemEOSInstances.Remove(this)
```

<a id="sym-560772"></a>

## FSocketSubsystemEOS::CreateSocket

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 146 · function

```
FSocket * FSocketSubsystemEOS::CreateSocket(const FName & SocketTypeName,const FString & SocketDescription,const FName &)
```

AST · строки 146–149

```
148 Возвращает TrackedSockets.Emplace_GetRef(MakeUnique<FSocketEOS>(*this, SocketDescription)).Get()
```

<a id="sym-560773"></a>

## FSocketSubsystemEOS::CreateResolveInfoCached

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 151 · function

```
FResolveInfoCached * FSocketSubsystemEOS::CreateResolveInfoCached(TSharedPtr<FInternetAddr> Addr) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 151–154

```
153 Возвращает nullptr
```

<a id="sym-560774"></a>

## FSocketSubsystemEOS::DestroySocket

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 156 · function

```
void FSocketSubsystemEOS::DestroySocket(FSocket * Socket)
```

AST · строки 156–166

```
158 Цикл — for (auto It = TrackedSockets.CreateIterator(); It; ++It)
160   Если (It->IsValid() && It->Get() == Socket)
162     Вызывает It.RemoveCurrent()
163     Завершает вызов без значения
```

<a id="sym-560775"></a>

## FSocketSubsystemEOS::GetAddressInfo

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 168 · function

```
FAddressInfoResult FSocketSubsystemEOS::GetAddressInfo(const TCHAR * HostName,const TCHAR * ServiceName,EAddressInfoFlags,const FName,ESocketType)
```

Возвращает результат FAddressInfoResult с аргументами HostName, ServiceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает FAddressInfoResult(HostName, ServiceName)
```

<a id="sym-560776"></a>

## FSocketSubsystemEOS::RequiresChatDataBeSeparate

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 173 · function

```
bool FSocketSubsystemEOS::RequiresChatDataBeSeparate()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–176

```
175 Возвращает false
```

<a id="sym-560777"></a>

## FSocketSubsystemEOS::RequiresEncryptedPackets

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 178 · function

```
bool FSocketSubsystemEOS::RequiresEncryptedPackets()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 178–181

```
180 Возвращает false
```

<a id="sym-560778"></a>

## FSocketSubsystemEOS::GetHostName

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 183 · function

```
bool FSocketSubsystemEOS::GetHostName(FString & HostName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 183–186

```
185 Возвращает false
```

<a id="sym-560779"></a>

## FSocketSubsystemEOS::CreateInternetAddr

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 188 · function

```
TSharedRef<FInternetAddr> FSocketSubsystemEOS::CreateInternetAddr()
```

AST · строки 188–191

```
190 Возвращает MakeShared<FInternetAddrEOS>()
```

<a id="sym-560780"></a>

## FSocketSubsystemEOS::GetAddressFromString

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 193 · function

```
TSharedPtr<FInternetAddr> FSocketSubsystemEOS::GetAddressFromString(const FString & InString)
```

AST · строки 193–199

```
195 Объявляет — bool bUnused;
196 Объявляет — TSharedPtr<FInternetAddrEOS> NewAddress = StaticCastSharedRef<FInternetAddrEOS>(CreateInternetAddr());
197 Вызывает NewAddress->SetIp(*InString, bUnused)
198 Возвращает NewAddress
```

<a id="sym-560781"></a>

## FSocketSubsystemEOS::HasNetworkDevice

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 201 · function

```
bool FSocketSubsystemEOS::HasNetworkDevice()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 201–204

```
203 Возвращает true
```

<a id="sym-560782"></a>

## FSocketSubsystemEOS::GetSocketAPIName

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 206 · function

```
const TCHAR * FSocketSubsystemEOS::GetSocketAPIName() const
```

Возвращает результат TEXT с аргументами "p2pSocketsEOS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает TEXT("p2pSocketsEOS")
```

<a id="sym-560783"></a>

## FSocketSubsystemEOS::GetLastErrorCode

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 211 · function

```
ESocketErrors FSocketSubsystemEOS::GetLastErrorCode()
```

Возвращает результат TranslateErrorCode с аргументами LastSocketError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает TranslateErrorCode(LastSocketError)
```

<a id="sym-560784"></a>

## FSocketSubsystemEOS::TranslateErrorCode

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 216 · function

```
ESocketErrors FSocketSubsystemEOS::TranslateErrorCode(int32 Code)
```

AST · строки 216–219

```
218 Возвращает static_cast<ESocketErrors>(Code)
```

<a id="sym-560785"></a>

## FSocketSubsystemEOS::GetLocalAdapterAddresses

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 221 · function

```
bool FSocketSubsystemEOS::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

AST · строки 221–226

```
223 Объявляет — TSharedRef<FInternetAddr> AdapterAddress = GetLocalBindAddr(nullptr, *GLog);
224 Вызывает OutAddresses.Add(AdapterAddress)
225 Возвращает true
```

<a id="sym-560786"></a>

## FSocketSubsystemEOS::GetLocalBindAddresses

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 228 · function

```
TArray<TSharedRef<FInternetAddr>> FSocketSubsystemEOS::GetLocalBindAddresses()
```

AST · строки 228–233

```
230 Объявляет — TArray<TSharedRef<FInternetAddr>> OutAddresses;
231 Вызывает OutAddresses.Add(GetLocalBindAddr(nullptr, *GLog))
232 Возвращает OutAddresses
```

<a id="sym-560787"></a>

## FSocketSubsystemEOS::GetLocalBindAddr

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 235 · function

```
TSharedRef<FInternetAddr> FSocketSubsystemEOS::GetLocalBindAddr(FOutputDevice & Out)
```

Возвращает результат GetLocalBindAddr с аргументами nullptr, Out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает GetLocalBindAddr(nullptr, Out)
```

<a id="sym-560788"></a>

## FSocketSubsystemEOS::GetP2PHandle

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 241 · function

```
EOS_HP2P FSocketSubsystemEOS::GetP2PHandle()
```

AST · строки 241–245

```
243 Вызывает check(P2PHandle != nullptr)
244 Возвращает P2PHandle
```

<a id="sym-560789"></a>

## FSocketSubsystemEOS::GetLocalUserId

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 247 · function

```
EOS_ProductUserId FSocketSubsystemEOS::GetLocalUserId()
```

Возвращает результат Utils->GetLocalUserId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает Utils->GetLocalUserId()
```

<a id="sym-560790"></a>

## FSocketSubsystemEOS::GetLocalBindAddr

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 253 · function

```
TSharedRef<FInternetAddr> FSocketSubsystemEOS::GetLocalBindAddr(const UWorld * const OwningWorld,FOutputDevice & Out)
```

AST · строки 253–270

```
255 Объявляет — TSharedRef<FInternetAddrEOS> BoundAddr = MakeShared<FInternetAddrEOS>();
257 Ветка препроцессора — #if WITH_EOS_P2P
258   Объявляет — EOS_ProductUserId LocalUserId = GetLocalUserId();
259   Если (LocalUserId != nullptr)
261     Вызывает BoundAddr->SetProductUserId(LocalUserId)
263   Иначе
265     Вызывает UE_LOGF(LogSocketSubsystemEOS, Error, "No local user set in LocalBindAddr")
269 Возвращает BoundAddr
```

<a id="sym-560791"></a>

## FSocketSubsystemEOS::IsSocketWaitSupported

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 272 · function

```
bool FSocketSubsystemEOS::IsSocketWaitSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 272–275

```
274 Возвращает false
```

<a id="sym-560792"></a>

## FSocketSubsystemEOS::SetLastSocketError

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 277 · function

```
void FSocketSubsystemEOS::SetLastSocketError(const ESocketErrors NewSocketError)
```

Выполняет присваивание LastSocketError из NewSocketError. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в LastSocketError значение NewSocketError
```

<a id="sym-560793"></a>

## FSocketSubsystemEOS::BindSocketName

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 282 · function

```
bool FSocketSubsystemEOS::BindSocketName(const FString & SocketName)
```

AST · строки 282–292

```
284 Если (BoundSocketNames.Contains(SocketName))
286   Вызывает SetLastSocketError(ESocketErrors::SE_EADDRINUSE)
287   Возвращает false
290 Вызывает BoundSocketNames.Add(SocketName)
291 Возвращает true
```

<a id="sym-560794"></a>

## FSocketSubsystemEOS::UnbindSocketName

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOS.cpp, строка 294 · function

```
bool FSocketSubsystemEOS::UnbindSocketName(const FString & SocketName)
```

AST · строки 294–304

```
297 Если (BoundSocketNames.Remove(SocketName) == 0)
299   Вызывает SetLastSocketError(ESocketErrors::SE_ENOTSOCK)
300   Возвращает false
303 Возвращает true
```

<a id="sym-560795"></a>

## IMPLEMENT_MODULE

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOSModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FSocketSubsystemEOSModule,SocketSubsystemEOS)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-560796"></a>

## FSocketSubsystemEOSModule::StartupModule

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOSModule.cpp, строка 9 · function

```
void FSocketSubsystemEOSModule::StartupModule()
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-560797"></a>

## FSocketSubsystemEOSModule::ShutdownModule

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOSModule.cpp, строка 14 · function

```
void FSocketSubsystemEOSModule::ShutdownModule()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-560798"></a>

## FSocketSubsystemEOSModule::FSocketSubsystemEOSModule

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOSModule.h, строка 10 · prototype

```
FSocketSubsystemEOSModule::FSocketSubsystemEOSModule()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-560799"></a>

## FSocketSubsystemEOSModule::~FSocketSubsystemEOSModule

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOSModule.h, строка 11 · prototype

```
FSocketSubsystemEOSModule::~FSocketSubsystemEOSModule()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-560800"></a>

## FSocketSubsystemEOSModule::StartupModule

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOSModule.h, строка 15 · prototype

```
void FSocketSubsystemEOSModule::StartupModule()
```

[Разбор связанной реализации](symbols-0561.md#sym-560796)

Комментарий исходника

```
~Begin IModuleInterface
```

<a id="sym-560801"></a>

## FSocketSubsystemEOSModule::ShutdownModule

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Private/SocketSubsystemEOSModule.h, строка 16 · prototype

```
void FSocketSubsystemEOSModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0561.md#sym-560797)

<a id="sym-560802"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSocketSubsystemEOS,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-560803"></a>

## FInternetAddrEOS::FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 24 · prototype

```
FInternetAddrEOS::FInternetAddrEOS()
```

[Разбор связанной реализации](symbols-0561.md#sym-560682)

<a id="sym-560804"></a>

## FInternetAddrEOS::FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 27 · prototype

```
FInternetAddrEOS::FInternetAddrEOS(const FString & InRemoteUserId,const FString & InSocketName,const int32 InChannel)
```

[Разбор связанной реализации](symbols-0561.md#sym-560683)

<a id="sym-560805"></a>

## FInternetAddrEOS::FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 28 · prototype

```
FInternetAddrEOS::FInternetAddrEOS(const FString & InRemoteUserId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560684)

<a id="sym-560806"></a>

## FInternetAddrEOS::FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 31 · prototype

```
FInternetAddrEOS::FInternetAddrEOS(const EOS_ProductUserId InRemoteUserId,const FString & InSocketName,const int32 InChannel)
```

[Разбор связанной реализации](symbols-0561.md#sym-560685)

<a id="sym-560807"></a>

## FInternetAddrEOS::FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 32 · prototype

```
FInternetAddrEOS::FInternetAddrEOS(const EOS_ProductUserId InRemoteUserId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560686)

<a id="sym-560808"></a>

## FInternetAddrEOS::FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 34 · prototype

```
FInternetAddrEOS::FInternetAddrEOS(void * const InRemoteUserId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560687)

<a id="sym-560809"></a>

## FInternetAddrEOS::~FInternetAddrEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 36 · prototype

```
FInternetAddrEOS::~FInternetAddrEOS()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-560810"></a>

## FInternetAddrEOS::SetIp

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 39 · prototype

```
void FInternetAddrEOS::SetIp(uint32 InAddr)
```

[Разбор связанной реализации](symbols-0561.md#sym-560688)

Комментарий исходника

```
~ Begin FInternetAddr Interface
```

<a id="sym-560811"></a>

## FInternetAddrEOS::SetIp

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 40 · prototype

```
void FInternetAddrEOS::SetIp(const TCHAR * InAddr,bool & bIsValid)
```

[Разбор связанной реализации](symbols-0561.md#sym-560689)

<a id="sym-560812"></a>

## FInternetAddrEOS::GetIp

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 41 · prototype

```
void FInternetAddrEOS::GetIp(uint32 & OutAddr) const
```

[Разбор связанной реализации](symbols-0561.md#sym-560690)

<a id="sym-560813"></a>

## FInternetAddrEOS::IsPortValid

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 42 · prototype

```
bool FInternetAddrEOS::IsPortValid(int32 InPort) const
```

[Разбор связанной реализации](symbols-0561.md#sym-560691)

<a id="sym-560814"></a>

## FInternetAddrEOS::SetPort

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 43 · prototype

```
void FInternetAddrEOS::SetPort(int32 InPort)
```

[Разбор связанной реализации](symbols-0561.md#sym-560692)

<a id="sym-560815"></a>

## FInternetAddrEOS::GetPort

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 44 · prototype

```
int32 FInternetAddrEOS::GetPort() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560693)

<a id="sym-560816"></a>

## FInternetAddrEOS::SetRawIp

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 45 · prototype

```
void FInternetAddrEOS::SetRawIp(const TArray<uint8> & RawAddr)
```

[Разбор связанной реализации](symbols-0561.md#sym-560694)

<a id="sym-560817"></a>

## FInternetAddrEOS::GetRawIp

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 46 · prototype

```
TArray<uint8> FInternetAddrEOS::GetRawIp() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560695)

<a id="sym-560818"></a>

## FInternetAddrEOS::SetAnyAddress

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 47 · prototype

```
void FInternetAddrEOS::SetAnyAddress()
```

[Разбор связанной реализации](symbols-0561.md#sym-560696)

<a id="sym-560819"></a>

## FInternetAddrEOS::SetBroadcastAddress

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 48 · prototype

```
void FInternetAddrEOS::SetBroadcastAddress()
```

[Разбор связанной реализации](symbols-0561.md#sym-560697)

<a id="sym-560820"></a>

## FInternetAddrEOS::SetLoopbackAddress

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 49 · prototype

```
void FInternetAddrEOS::SetLoopbackAddress()
```

[Разбор связанной реализации](symbols-0561.md#sym-560698)

<a id="sym-560821"></a>

## FInternetAddrEOS::ToString

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 50 · prototype

```
FString FInternetAddrEOS::ToString(bool bAppendPort) const
```

[Разбор связанной реализации](symbols-0561.md#sym-560699)

<a id="sym-560822"></a>

## FInternetAddrEOS::GetTypeHash

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 51 · prototype

```
uint32 FInternetAddrEOS::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560700)

<a id="sym-560823"></a>

## FInternetAddrEOS::IsValid

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 52 · prototype

```
bool FInternetAddrEOS::IsValid() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560701)

<a id="sym-560824"></a>

## FInternetAddrEOS::Clone

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 53 · prototype

```
TSharedRef<FInternetAddr> FInternetAddrEOS::Clone() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560702)

<a id="sym-560825"></a>

## FInternetAddrEOS::GetProtocolType

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 54 · prototype

```
FName FInternetAddrEOS::GetProtocolType() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560703)

<a id="sym-560826"></a>

## FInternetAddrEOS::operator =

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 57 · function

```
FInternetAddrEOS & FInternetAddrEOS::operator =(const FInternetAddrEOS & Other)
```

Границы Ctags · строки 57–61

```
59 Записывает в ProductUserId значение Other.ProductUserId
60 Возвращает *this
```

<a id="sym-560827"></a>

## FInternetAddrEOS::operator ==

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 63 · function

```
bool FInternetAddrEOS::operator ==(const FInternetAddr & Other) const
```

AST · строки 63–71

```
65 Если (Other.GetProtocolType() == GetProtocolType())
67   Объявляет — const FInternetAddrEOS& OtherEOS = static_cast<const FInternetAddrEOS&>(Other);
68   Возвращает *this == OtherEOS
70 Возвращает false
```

<a id="sym-560828"></a>

## operator ==

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 73 · function

```
bool operator ==(const FInternetAddrEOS & A,const FInternetAddrEOS & B)
```

Результат определяет оператор == для левого операнда A.ProductUserId и правого операнда B.ProductUserId.

AST · строки 73–76

```
75 Возвращает A.ProductUserId == B.ProductUserId
```

<a id="sym-560829"></a>

## operator !=

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 78 · function

```
bool operator !=(const FInternetAddrEOS & A,const FInternetAddrEOS & B)
```

AST · строки 78–81

```
80 Возвращает !(A == B)
```

<a id="sym-560830"></a>

## GetTypeHash

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 83 · function

```
uint32 GetTypeHash(const FInternetAddrEOS & Address)
```

Возвращает результат Address.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает Address.GetTypeHash()
```

<a id="sym-560831"></a>

## operator <

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 88 · function

```
bool operator <(const FInternetAddrEOS & Left,const FInternetAddrEOS & Right)
```

Результат определяет оператор < для левого операнда Left.ProductUserId и правого операнда Right.ProductUserId.

AST · строки 88–91

```
90 Возвращает Left.ProductUserId < Right.ProductUserId
```

<a id="sym-560832"></a>

## FInternetAddrEOS::SetProductUserId

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 94 · function

```
void FInternetAddrEOS::SetProductUserId(EOS_ProductUserId InProductUserId)
```

Выполняет присваивание ProductUserId из InProductUserId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в ProductUserId значение InProductUserId
```

<a id="sym-560833"></a>

## FInternetAddrEOS::GetProductUserId

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 99 · function

```
EOS_ProductUserId FInternetAddrEOS::GetProductUserId() const
```

AST · строки 99–102

```
101 Возвращает ProductUserId
```

<a id="sym-560834"></a>

## FInternetAddrEOS::SetProductUserId

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 104 · function

```
void FInternetAddrEOS::SetProductUserId(void * InProductUserId)
```

Выполняет присваивание ProductUserId из InProductUserId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в ProductUserId значение InProductUserId
```

<a id="sym-560835"></a>

## FInternetAddrEOS::GetProductUserId

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/InternetAddrEOS.h, строка 109 · function

```
void * FInternetAddrEOS::GetProductUserId() const
```

AST · строки 109–112

```
111 Возвращает ProductUserId
```

<a id="sym-560836"></a>

## UNetDriverEOS::UNetDriverEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/NetDriverEOS.h, строка 20 · prototype

```
UE_API UNetDriverEOS::UNetDriverEOS(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0561.md#sym-560714)

<a id="sym-560837"></a>

## UNetDriverEOS::IsAvailable

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/NetDriverEOS.h, строка 23 · prototype

```
UE_API bool UNetDriverEOS::IsAvailable() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560715)

Комментарий исходника

```
~ Begin UNetDriver Interface
```

<a id="sym-560838"></a>

## UNetDriverEOS::InitBase

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/NetDriverEOS.h, строка 24 · prototype

```
UE_API bool UNetDriverEOS::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-0561.md#sym-560716)

<a id="sym-560839"></a>

## UNetDriverEOS::InitConnect

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/NetDriverEOS.h, строка 25 · prototype

```
UE_API bool UNetDriverEOS::InitConnect(FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

[Разбор связанной реализации](symbols-0561.md#sym-560717)

<a id="sym-560840"></a>

## UNetDriverEOS::InitListen

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/NetDriverEOS.h, строка 26 · prototype

```
UE_API bool UNetDriverEOS::InitListen(FNetworkNotify * InNotify,FURL & LocalURL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-0561.md#sym-560718)

<a id="sym-560841"></a>

## UNetDriverEOS::GetSocketSubsystem

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/NetDriverEOS.h, строка 27 · prototype

```
UE_API ISocketSubsystem * UNetDriverEOS::GetSocketSubsystem()
```

[Разбор связанной реализации](symbols-0561.md#sym-560719)

<a id="sym-560842"></a>

## UNetDriverEOS::Shutdown

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/NetDriverEOS.h, строка 28 · prototype

```
UE_API void UNetDriverEOS::Shutdown()
```

[Разбор связанной реализации](symbols-0561.md#sym-560720)

<a id="sym-560843"></a>

## UNetDriverEOS::GetClientPort

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/NetDriverEOS.h, строка 29 · prototype

```
UE_API int UNetDriverEOS::GetClientPort()
```

[Разбор связанной реализации](symbols-0561.md#sym-560721)

<a id="sym-560844"></a>

## UNetDriverEOS::FindWorld

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/NetDriverEOS.h, строка 32 · prototype

```
UE_API UWorld * UNetDriverEOS::FindWorld() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560722)

<a id="sym-560845"></a>

## FSocketEOS::FSocketEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 22 · prototype

```
FSocketEOS::FSocketEOS(FSocketSubsystemEOS & SocketSubsystem,const FString & InSocketDescription)
```

[Разбор связанной реализации](symbols-0561.md#sym-560723)

<a id="sym-560846"></a>

## FSocketEOS::~FSocketEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 23 · prototype

```
FSocketEOS::~FSocketEOS()
```

[Разбор связанной реализации](symbols-0561.md#sym-560724)

<a id="sym-560847"></a>

## FSocketEOS::Shutdown

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 26 · prototype

```
bool FSocketEOS::Shutdown(ESocketShutdownMode Mode)
```

[Разбор связанной реализации](symbols-0561.md#sym-560725)

Комментарий исходника

```
~ Begin FSocket Interface
```

<a id="sym-560848"></a>

## FSocketEOS::Close

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 27 · prototype

```
bool FSocketEOS::Close()
```

[Разбор связанной реализации](symbols-0561.md#sym-560727)

<a id="sym-560849"></a>

## FSocketEOS::Bind

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 28 · prototype

```
bool FSocketEOS::Bind(const FInternetAddr & Addr)
```

[Разбор связанной реализации](symbols-0561.md#sym-560728)

<a id="sym-560850"></a>

## FSocketEOS::Connect

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 29 · prototype

```
bool FSocketEOS::Connect(const FInternetAddr & Addr)
```

[Разбор связанной реализации](symbols-0561.md#sym-560729)

<a id="sym-560851"></a>

## FSocketEOS::Listen

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 30 · prototype

```
bool FSocketEOS::Listen(int32 MaxBacklog)
```

[Разбор связанной реализации](symbols-0561.md#sym-560730)

<a id="sym-560852"></a>

## FSocketEOS::WaitForPendingConnection

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 31 · prototype

```
bool FSocketEOS::WaitForPendingConnection(bool & bHasPendingConnection,const FTimespan & WaitTime)
```

[Разбор связанной реализации](symbols-0561.md#sym-560732)

<a id="sym-560853"></a>

## FSocketEOS::HasPendingData

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 32 · prototype

```
bool FSocketEOS::HasPendingData(uint32 & PendingDataSize)
```

[Разбор связанной реализации](symbols-0561.md#sym-560733)

<a id="sym-560854"></a>

## FSocketEOS::Accept

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 33 · prototype

```
class:FSocket * FSocketEOS::Accept(const FString & InSocketDescription)
```

[Разбор связанной реализации](symbols-0561.md#sym-560734)

<a id="sym-560855"></a>

## FSocketEOS::Accept

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 34 · prototype

```
class:FSocket * FSocketEOS::Accept(FInternetAddr & OutAddr,const FString & InSocketDescription)
```

[Разбор связанной реализации](symbols-0561.md#sym-560735)

<a id="sym-560856"></a>

## FSocketEOS::SendTo

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 35 · prototype

```
bool FSocketEOS::SendTo(const uint8 * Data,int32 Count,int32 & BytesSent,const FInternetAddr & Destination)
```

[Разбор связанной реализации](symbols-0561.md#sym-560736)

<a id="sym-560857"></a>

## FSocketEOS::Send

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 36 · prototype

```
bool FSocketEOS::Send(const uint8 * Data,int32 Count,int32 & BytesSent)
```

[Разбор связанной реализации](symbols-0561.md#sym-560737)

<a id="sym-560858"></a>

## FSocketEOS::RecvFrom

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 37 · prototype

```
bool FSocketEOS::RecvFrom(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-0561.md#sym-560738)

<a id="sym-560859"></a>

## FSocketEOS::Recv

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 38 · prototype

```
bool FSocketEOS::Recv(uint8 * Data,int32 BufferSize,int32 & BytesRead,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-0561.md#sym-560739)

<a id="sym-560860"></a>

## FSocketEOS::Wait

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 39 · prototype

```
bool FSocketEOS::Wait(ESocketWaitConditions::Type Condition,FTimespan WaitTime)
```

[Разбор связанной реализации](symbols-0561.md#sym-560740)

<a id="sym-560861"></a>

## FSocketEOS::GetConnectionState

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 40 · prototype

```
ESocketConnectionState FSocketEOS::GetConnectionState()
```

[Разбор связанной реализации](symbols-0561.md#sym-560741)

<a id="sym-560862"></a>

## FSocketEOS::GetAddress

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 41 · prototype

```
void FSocketEOS::GetAddress(FInternetAddr & OutAddr)
```

[Разбор связанной реализации](symbols-0561.md#sym-560742)

<a id="sym-560863"></a>

## FSocketEOS::GetPeerAddress

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 42 · prototype

```
bool FSocketEOS::GetPeerAddress(FInternetAddr & OutAddr)
```

[Разбор связанной реализации](symbols-0561.md#sym-560743)

<a id="sym-560864"></a>

## FSocketEOS::SetNonBlocking

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 43 · prototype

```
bool FSocketEOS::SetNonBlocking(bool bIsNonBlocking=true)
```

[Разбор связанной реализации](symbols-0561.md#sym-560744)

<a id="sym-560865"></a>

## FSocketEOS::SetBroadcast

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 44 · prototype

```
bool FSocketEOS::SetBroadcast(bool bAllowBroadcast=true)
```

[Разбор связанной реализации](symbols-0561.md#sym-560745)

<a id="sym-560866"></a>

## FSocketEOS::SetNoDelay

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 45 · prototype

```
bool FSocketEOS::SetNoDelay(bool bIsNoDelay=true)
```

[Разбор связанной реализации](symbols-0561.md#sym-560746)

<a id="sym-560867"></a>

## FSocketEOS::JoinMulticastGroup

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 46 · prototype

```
bool FSocketEOS::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560747)

<a id="sym-560868"></a>

## FSocketEOS::LeaveMulticastGroup

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 47 · prototype

```
bool FSocketEOS::LeaveMulticastGroup(const FInternetAddr & GroupAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560748)

<a id="sym-560869"></a>

## FSocketEOS::SetMulticastLoopback

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 48 · prototype

```
bool FSocketEOS::SetMulticastLoopback(bool bLoopback)
```

[Разбор связанной реализации](symbols-0561.md#sym-560749)

<a id="sym-560870"></a>

## FSocketEOS::SetMulticastTtl

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 49 · prototype

```
bool FSocketEOS::SetMulticastTtl(uint8 TimeToLive)
```

[Разбор связанной реализации](symbols-0561.md#sym-560750)

<a id="sym-560871"></a>

## FSocketEOS::JoinMulticastGroup

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 50 · prototype

```
bool FSocketEOS::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560751)

<a id="sym-560872"></a>

## FSocketEOS::LeaveMulticastGroup

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 51 · prototype

```
bool FSocketEOS::LeaveMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560752)

<a id="sym-560873"></a>

## FSocketEOS::SetMulticastInterface

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 52 · prototype

```
bool FSocketEOS::SetMulticastInterface(const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560753)

<a id="sym-560874"></a>

## FSocketEOS::SetReuseAddr

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 53 · prototype

```
bool FSocketEOS::SetReuseAddr(bool bAllowReuse=true)
```

[Разбор связанной реализации](symbols-0561.md#sym-560754)

<a id="sym-560875"></a>

## FSocketEOS::SetLinger

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 54 · prototype

```
bool FSocketEOS::SetLinger(bool bShouldLinger=true,int32 Timeout=0)
```

[Разбор связанной реализации](symbols-0561.md#sym-560755)

<a id="sym-560876"></a>

## FSocketEOS::SetRecvErr

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 55 · prototype

```
bool FSocketEOS::SetRecvErr(bool bUseErrorQueue=true)
```

[Разбор связанной реализации](symbols-0561.md#sym-560756)

<a id="sym-560877"></a>

## FSocketEOS::SetSendBufferSize

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 56 · prototype

```
bool FSocketEOS::SetSendBufferSize(int32 Size,int32 & NewSize)
```

[Разбор связанной реализации](symbols-0561.md#sym-560757)

<a id="sym-560878"></a>

## FSocketEOS::SetReceiveBufferSize

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 57 · prototype

```
bool FSocketEOS::SetReceiveBufferSize(int32 Size,int32 & NewSize)
```

[Разбор связанной реализации](symbols-0561.md#sym-560758)

<a id="sym-560879"></a>

## FSocketEOS::GetPortNo

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 58 · prototype

```
int32 FSocketEOS::GetPortNo()
```

[Разбор связанной реализации](symbols-0561.md#sym-560759)

<a id="sym-560880"></a>

## FSocketEOS::SetLocalAddress

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 61 · prototype

```
void FSocketEOS::SetLocalAddress(const FInternetAddrEOS & InLocalAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560760)

<a id="sym-560881"></a>

## FSocketEOS::SetSocketName

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 63 · prototype

```
void FSocketEOS::SetSocketName(const FString & InSocketName)
```

[Разбор связанной реализации](symbols-0561.md#sym-560761)

<a id="sym-560882"></a>

## FSocketEOS::Close

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 65 · prototype

```
bool FSocketEOS::Close(const FInternetAddrEOS & RemoteAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560762)

<a id="sym-560883"></a>

## FSocketEOS::WasClosed

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 67 · function

```
bool FSocketEOS::WasClosed(const FInternetAddrEOS & RemoteAddress)
```

AST · строки 67–71

```
69 Объявляет — int32 Index = -1;
70 Возвращает ClosedRemotes.Find(RemoteAddress, Index)
```

<a id="sym-560884"></a>

## FSocketEOS::RegisterClosedNotification

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 73 · prototype

```
void FSocketEOS::RegisterClosedNotification()
```

[Разбор связанной реализации](symbols-0561.md#sym-560763)

<a id="sym-560885"></a>

## FSocketEOS::OnNetworkStatusChanged

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketEOS.h, строка 78 · prototype

```
void FSocketEOS::OnNetworkStatusChanged(EOS_ENetworkStatus OldNetworkStatus,EOS_ENetworkStatus NewNetworkStatus)
```

[Разбор связанной реализации](symbols-0561.md#sym-560726)

Комментарий исходника

```
Rebind connection request handler when network goes from offline to online, and cleanup objects when network goes from online to offline
```

<a id="sym-560886"></a>

## FSocketSubsystemEOS::FSocketSubsystemEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 37 · prototype

```
FSocketSubsystemEOS::FSocketSubsystemEOS(IEOSPlatformHandlePtr InPlatformHandle,ISocketSubsystemEOSUtilsPtr InUtils)
```

[Разбор связанной реализации](symbols-0561.md#sym-560766)

<a id="sym-560887"></a>

## FSocketSubsystemEOS::~FSocketSubsystemEOS

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 38 · prototype

```
FSocketSubsystemEOS::~FSocketSubsystemEOS()
```

[Разбор связанной реализации](symbols-0561.md#sym-560767)

<a id="sym-560888"></a>

## FSocketSubsystemEOS::Init

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 41 · prototype

```
bool FSocketSubsystemEOS::Init(FString & Error)
```

[Разбор связанной реализации](symbols-0561.md#sym-560769)

Комментарий исходника

```
~ Begin ISocketSubsystem Interface
```

<a id="sym-560889"></a>

## FSocketSubsystemEOS::Shutdown

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 42 · prototype

```
void FSocketSubsystemEOS::Shutdown()
```

[Разбор связанной реализации](symbols-0561.md#sym-560770)

<a id="sym-560890"></a>

## FSocketSubsystemEOS::CreateSocket

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 43 · prototype

```
FSocket * FSocketSubsystemEOS::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

[Разбор связанной реализации](symbols-0561.md#sym-560772)

<a id="sym-560891"></a>

## FSocketSubsystemEOS::CreateResolveInfoCached

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 44 · prototype

```
FResolveInfoCached * FSocketSubsystemEOS::CreateResolveInfoCached(TSharedPtr<FInternetAddr> Addr) const
```

[Разбор связанной реализации](symbols-0561.md#sym-560773)

<a id="sym-560892"></a>

## FSocketSubsystemEOS::DestroySocket

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 45 · prototype

```
void FSocketSubsystemEOS::DestroySocket(FSocket * Socket)
```

[Разбор связанной реализации](symbols-0561.md#sym-560774)

<a id="sym-560893"></a>

## FSocketSubsystemEOS::GetAddressInfo

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 46 · prototype

```
FAddressInfoResult FSocketSubsystemEOS::GetAddressInfo(const TCHAR * HostName,const TCHAR * ServiceName=nullptr,EAddressInfoFlags QueryFlags=EAddressInfoFlags::Default,const FName ProtocolTypeName=NAME_None,ESocketType SocketType=ESocketType::SOCKTYPE_Unknown)
```

[Разбор связанной реализации](symbols-0561.md#sym-560775)

<a id="sym-560894"></a>

## FSocketSubsystemEOS::RequiresChatDataBeSeparate

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 47 · prototype

```
bool FSocketSubsystemEOS::RequiresChatDataBeSeparate()
```

[Разбор связанной реализации](symbols-0561.md#sym-560776)

<a id="sym-560895"></a>

## FSocketSubsystemEOS::RequiresEncryptedPackets

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 48 · prototype

```
bool FSocketSubsystemEOS::RequiresEncryptedPackets()
```

[Разбор связанной реализации](symbols-0561.md#sym-560777)

<a id="sym-560896"></a>

## FSocketSubsystemEOS::GetHostName

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 49 · prototype

```
bool FSocketSubsystemEOS::GetHostName(FString & HostName)
```

[Разбор связанной реализации](symbols-0561.md#sym-560778)

<a id="sym-560897"></a>

## FSocketSubsystemEOS::CreateInternetAddr

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 50 · prototype

```
TSharedRef<FInternetAddr> FSocketSubsystemEOS::CreateInternetAddr()
```

[Разбор связанной реализации](symbols-0561.md#sym-560779)

<a id="sym-560898"></a>

## FSocketSubsystemEOS::GetAddressFromString

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 51 · prototype

```
TSharedPtr<FInternetAddr> FSocketSubsystemEOS::GetAddressFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-0561.md#sym-560780)

<a id="sym-560899"></a>

## FSocketSubsystemEOS::HasNetworkDevice

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 52 · prototype

```
bool FSocketSubsystemEOS::HasNetworkDevice()
```

[Разбор связанной реализации](symbols-0561.md#sym-560781)

<a id="sym-560900"></a>

## FSocketSubsystemEOS::GetSocketAPIName

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 53 · prototype

```
const TCHAR * FSocketSubsystemEOS::GetSocketAPIName() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560782)

<a id="sym-560901"></a>

## FSocketSubsystemEOS::GetLastErrorCode

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 54 · prototype

```
ESocketErrors FSocketSubsystemEOS::GetLastErrorCode()
```

[Разбор связанной реализации](symbols-0561.md#sym-560783)

<a id="sym-560902"></a>

## FSocketSubsystemEOS::TranslateErrorCode

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 55 · prototype

```
ESocketErrors FSocketSubsystemEOS::TranslateErrorCode(int32 Code)
```

[Разбор связанной реализации](symbols-0561.md#sym-560784)

<a id="sym-560903"></a>

## FSocketSubsystemEOS::GetLocalAdapterAddresses

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 56 · prototype

```
bool FSocketSubsystemEOS::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAdresses)
```

[Разбор связанной реализации](symbols-0561.md#sym-560785)

<a id="sym-560904"></a>

## FSocketSubsystemEOS::GetLocalBindAddr

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 57 · prototype

```
TSharedRef<FInternetAddr> FSocketSubsystemEOS::GetLocalBindAddr(FOutputDevice & Out)
```

[Разбор связанной реализации](symbols-0561.md#sym-560787)

<a id="sym-560905"></a>

## FSocketSubsystemEOS::GetLocalBindAddresses

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 58 · prototype

```
TArray<TSharedRef<FInternetAddr>> FSocketSubsystemEOS::GetLocalBindAddresses()
```

[Разбор связанной реализации](symbols-0561.md#sym-560786)

<a id="sym-560906"></a>

## FSocketSubsystemEOS::GetLocalBindAddr

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 59 · prototype

```
TSharedRef<FInternetAddr> FSocketSubsystemEOS::GetLocalBindAddr(const UWorld * const OwningWorld,FOutputDevice & Out)
```

[Разбор связанной реализации](symbols-0561.md#sym-560790)

<a id="sym-560907"></a>

## FSocketSubsystemEOS::IsSocketWaitSupported

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 60 · prototype

```
bool FSocketSubsystemEOS::IsSocketWaitSupported() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560791)

<a id="sym-560908"></a>

## FSocketSubsystemEOS::SetLastSocketError

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 63 · prototype

```
void FSocketSubsystemEOS::SetLastSocketError(const ESocketErrors NewSocketError)
```

[Разбор связанной реализации](symbols-0561.md#sym-560792)

<a id="sym-560909"></a>

## FSocketSubsystemEOS::GetP2PHandle

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 66 · prototype

```
EOS_HP2P FSocketSubsystemEOS::GetP2PHandle()
```

[Разбор связанной реализации](symbols-0561.md#sym-560788)

<a id="sym-560910"></a>

## FSocketSubsystemEOS::GetLocalUserId

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 67 · prototype

```
EOS_ProductUserId FSocketSubsystemEOS::GetLocalUserId()
```

[Разбор связанной реализации](symbols-0561.md#sym-560789)

<a id="sym-560911"></a>

## FSocketSubsystemEOS::BindSocketName

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 75 · prototype

```
bool FSocketSubsystemEOS::BindSocketName(const FString & SocketName)
```

[Разбор связанной реализации](symbols-0561.md#sym-560793)

Комментарий исходника

```
Bind our socket name and ensure no other connections are using this combination

@return True if we bound successfully, false if not and LastSocketError will be set with a reason
```

<a id="sym-560912"></a>

## FSocketSubsystemEOS::UnbindSocketName

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 82 · prototype

```
bool FSocketSubsystemEOS::UnbindSocketName(const FString & SocketName)
```

[Разбор связанной реализации](symbols-0561.md#sym-560794)

Комментарий исходника

```
Unbind a previously bound socket name.

@return True if we released the port successfully, false if not and LastSocketError will be set with a reason
```

<a id="sym-560913"></a>

## FSocketSubsystemEOS::GetSocketSubsystemForWorld

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 91 · prototype

```
FSocketSubsystemEOS * FSocketSubsystemEOS::GetSocketSubsystemForWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0561.md#sym-560768)

Комментарий исходника

```
Returns the FSocketSubsytemEOS instance corresponding with the UWorld* parameter.
If no entry exists for the given UWorld*, it will add it if a valid instance is found.

@param InWorld UWorld* to be used in the search
@return The FSocketSubsystemEOS instance associated with InWorld
```

<a id="sym-560914"></a>

## FSocketSubsystemEOS::GetSocketSubsystemEOSUtils

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 98 · function

```
ISocketSubsystemEOSUtilsPtr FSocketSubsystemEOS::GetSocketSubsystemEOSUtils()
```

AST · строки 98–98

```
98 Возвращает Utils
```

<a id="sym-560915"></a>

## FSocketSubsystemEOS::RemoveFromStaticContainers

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOS.h, строка 102 · prototype

```
void FSocketSubsystemEOS::RemoveFromStaticContainers()
```

[Разбор связанной реализации](symbols-0561.md#sym-560771)

Комментарий исходника

```
Removes the FSocketSubsystemEOS instance from SocketSubsystemEOSInstances and all related entries from SocketSubsystemEOSPerWorldMap
```

<a id="sym-560916"></a>

## ISocketSubsystemEOSUtils::~ISocketSubsystemEOSUtils

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOSUtils.h, строка 19 · prototype

```
ISocketSubsystemEOSUtils::~ISocketSubsystemEOSUtils()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-560917"></a>

## ISocketSubsystemEOSUtils::GetLocalUserId

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOSUtils.h, строка 22 · prototype

```
EOS_ProductUserId ISocketSubsystemEOSUtils::GetLocalUserId()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560918"></a>

## ISocketSubsystemEOSUtils::GetSessionId

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOSUtils.h, строка 24 · prototype

```
FString ISocketSubsystemEOSUtils::GetSessionId()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560919"></a>

## ISocketSubsystemEOSUtils::GetSubsystemInstanceName

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOSUtils.h, строка 26 · prototype

```
FName ISocketSubsystemEOSUtils::GetSubsystemInstanceName()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560920"></a>

## ISocketSubsystemEOSUtils::IsLoggedIn

Plugins/Online/SocketSubsystemEOS/Source/SocketSubsystemEOS/Public/SocketSubsystemEOSUtils.h, строка 28 · prototype

```
bool ISocketSubsystemEOSUtils::IsLoggedIn()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-560921"></a>

## FSocketSubsystemSteam::Create

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 19 · function

```
FSocketSubsystemSteam * FSocketSubsystemSteam::Create()
```

AST · строки 19–27

```
21 Если (SocketSingleton == nullptr)
23   Записывает в SocketSingleton значение new FSocketSubsystemSteam()
26 Возвращает SocketSingleton
```

<a id="sym-560922"></a>

## FSocketSubsystemSteam::Destroy

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 32 · function

```
void FSocketSubsystemSteam::Destroy()
```

AST · строки 32–40

```
34 Если (SocketSingleton != nullptr)
36   Вызывает SocketSingleton->Shutdown()
37   Операция — delete SocketSingleton
38   Записывает в SocketSingleton значение nullptr
```

<a id="sym-560923"></a>

## FSocketSubsystemSteam::Init

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 49 · function

```
bool FSocketSubsystemSteam::Init(FString & Error)
```

AST · строки 49–101

```
51 Если (GConfig)
53   Если (!GConfig->GetBool(TEXT("SocketSubsystemSteamIP"), TEXT("bAllowP2PPacketRelay"), bAllowP2PPacketRelay, GEngineIni))
55     Если (GConfig->GetBool(TEXT("OnlineSubsystemSteam"), TEXT("bAllowP2PPacketRelay"), bAllowP2PPacketRelay, GEngineIni))
57       Вызывает UE_LOGF(LogSockets, Warning, "bAllowP2PPacketRelay has moved from OnlineSubsystemSteam to SocketSubsystemSteamIP, previous location is depreceated")
59     Иначе
61       Вызывает UE_LOGF(LogSockets, Warning, "Missing bAllowP2PPacketRelay key in SocketSubsystemSteamIP of DefaultEngine.ini")
65   Если (!GConfig->GetFloat(TEXT("SocketSubsystemSteamIP"), TEXT("P2PConnectionTimeout"), P2PConnectionTimeout, GEngineIni))
67     Если (GConfig->GetFloat(TEXT("OnlineSubsystemSteam"), TEXT("P2PConnectionTimeout"), P2PConnectionTimeout, GEngineIni))
69       Вызывает UE_LOGF(LogSockets, Warning, "P2PConnectionTimeout has moved from OnlineSubsystemSteam to SocketSubsystemSteamIP, previous location is depreceated")
71     Иначе
73       Вызывает UE_LOGF(LogSockets, Warning, "Missing P2PConnectionTimeout key in SocketSubsystemSteamIP of DefaultEngine.ini")
77   Если (!GConfig->GetDouble(TEXT("SocketSubsystemSteamIP"), TEXT("P2PCleanupTimeout"), P2PCleanupTimeout, GEngineIni))
79     Если (GConfig->GetDouble(TEXT("OnlineSubsystemSteam"), TEXT("P2PCleanupTimeout"), P2PCleanupTimeout, GEngineIni))
81       Вызывает UE_LOGF(LogSockets, Warning, "P2PCleanupTimeout has moved from OnlineSubsystemSteam to SocketSubsystemSteamIP, previous location is depreceated")
83     Иначе
85       Вызывает UE_LOGF(LogSockets, Warning, "Missing P2PCleanupTimeout key in SocketSubsystemSteamIP of DefaultEngine.ini")
90 Если (SteamNetworking())
92   Вызывает SteamNetworking()->AllowP2PPacketRelay(bAllowP2PPacketRelay)
95 Если (SteamGameServerNetworking())
97   Вызывает SteamGameServerNetworking()->AllowP2PPacketRelay(bAllowP2PPacketRelay)
100 Возвращает true
```

<a id="sym-560924"></a>

## FSocketSubsystemSteam::Shutdown

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 106 · function

```
void FSocketSubsystemSteam::Shutdown()
```

AST · строки 106–143

```
108 Цикл — for (int32 ConnIdx=SteamConnections.Num()-1; ConnIdx>=0; ConnIdx--)
110   Если (SteamConnections[ConnIdx].IsValid())
112     Объявляет — USteamNetConnection* SteamConn = CastChecked<USteamNetConnection>(SteamConnections[ConnIdx].Get());
113     Вызывает UnregisterConnection(SteamConn)
117 Вызывает UE_LOGF(LogSockets, Verbose, "Shutting down SteamNet connections")
122 Вызывает DeadConnections.Empty()
125 Перебор — for (auto SessionIds : AcceptedConnections)
127   Вызывает P2PRemove(CSteamID(SessionIds.Key), -1)
130 Вызывает CleanupDeadConnections(true)
133 Объявляет — TArray<FSocketSteam*> TempArray = SteamSockets;
134 Цикл — for (int SocketIdx=0; SocketIdx < TempArray.Num(); SocketIdx++)
136   Вызывает DestroySocket(TempArray[SocketIdx])
139 Вызывает SteamSockets.Empty()
140 Вызывает SteamConnections.Empty()
141 Вызывает AcceptedConnections.Empty()
142 Вызывает DeadConnections.Empty()
```

<a id="sym-560925"></a>

## FSocketSubsystemSteam::CreateSocket

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 154 · function

```
FSocket * FSocketSubsystemSteam::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

AST · строки 154–194

```
156 Объявляет — FSocket* NewSocket = nullptr;
157 Если (SocketType == FName("SteamClientSocket"))
159   Объявляет — ISteamUser* SteamUserPtr = SteamUser();
160   Если (SteamUserPtr != nullptr)
162     Записывает в NewSocket значение new FSocketSteam(SteamNetworking(), SteamUserPtr->GetSteamID(), SocketDescription, FNetworkProtocolTypes::SteamSocketsIP)
164     Если (NewSocket)
166       Вызывает AddSocket((FSocketSteam*)NewSocket)
170 Иначе
170   Если (SocketType == FName("SteamServerSocket"))
172     Записывает в NewSocket значение new FSocketSteam(SteamGameServerNetworking(), GameServerCSID, SocketDescription, FNetworkProtocolTypes::SteamSocketsIP)
174     Если (NewSocket)
176       Вызывает AddSocket((FSocketSteam*)NewSocket)
179   Иначе
181     Объявляет — ISocketSubsystem* PlatformSocketSub = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
182     Если (PlatformSocketSub)
184       Записывает в NewSocket значение PlatformSocketSub->CreateSocket(SocketType, SocketDescription, ProtocolType)
188 Если (!NewSocket)
190   Вызывает UE_LOGF(LogSockets, Warning, "Failed to create socket %ls [%ls]", *SocketType.ToString(), *SocketDescription)
193 Возвращает NewSocket
```

<a id="sym-560926"></a>

## FSocketSubsystemSteam::DestroySocket

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 201 · function

```
void FSocketSubsystemSteam::DestroySocket(FSocket * Socket)
```

AST · строки 201–206

```
204 Вызывает RemoveSocket((FSocketSteam*)Socket)
205 Операция — delete Socket
```

<a id="sym-560927"></a>

## FSocketSubsystemSteam::FixupSockets

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 213 · function

```
void FSocketSubsystemSteam::FixupSockets(const CSteamID & GameServerId)
```

AST · строки 213–224

```
216 Цикл — for (int32 SockIdx = 0; SockIdx < SteamSockets.Num(); SockIdx++)
218   Объявляет — FSocketSteam* Socket = SteamSockets[SockIdx];
219   Если (Socket->SteamNetworkingPtr == SteamGameServerNetworking() && Socket->LocalSteamId == CSteamID())
221     Записывает в Socket->LocalSteamId значение GameServerId
```

<a id="sym-560928"></a>

## FSocketSubsystemSteam::RegisterConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 231 · function

```
void FSocketSubsystemSteam::RegisterConnection(USteamNetConnection * Connection)
```

AST · строки 231–252

```
233 Вызывает check(!Connection->bIsPassthrough)
235 Объявляет — FWeakObjectPtr ObjectPtr = Connection;
236 Вызывает SteamConnections.Add(ObjectPtr)
238 Если (FSocket* CurSocket = Connection->GetSocket())
240   Объявляет — TSharedPtr<const FInternetAddr> CurRemoteAddr = Connection->GetRemoteAddr();
242   Если (CurRemoteAddr.IsValid())
244     Объявляет — FSocketSteam* SteamSocket = (FSocketSteam*)CurSocket;
245     Объявляет — TSharedPtr<const FInternetAddrSteam> SteamAddr = StaticCastSharedPtr<const FInternetAddrSteam>(CurRemoteAddr);
247     Вызывает UE_LOGF(LogSockets, Log, "Adding user %ls from RegisterConnection", *SteamAddr->ToString(true))
249     Вызывает P2PTouch(SteamSocket->SteamNetworkingPtr, SteamAddr->GetSteamID(), SteamAddr->GetPort())
```

<a id="sym-560929"></a>

## FSocketSubsystemSteam::UnregisterConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 259 · function

```
void FSocketSubsystemSteam::UnregisterConnection(USteamNetConnection * Connection)
```

AST · строки 259–275

```
261 Вызывает check(!Connection->bIsPassthrough)
263 Объявляет — FWeakObjectPtr ObjectPtr = Connection;
270 Если (SteamConnections.RemoveSingleSwap(ObjectPtr) == 1 && Connection->GetRemoteAddr().IsValid())
272   Объявляет — TSharedPtr<const FInternetAddrSteam> SteamAddr = StaticCastSharedPtr<const FInternetAddrSteam>(Connection->GetRemoteAddr());
273   Вызывает P2PRemove(SteamAddr->GetSteamID(), SteamAddr->GetPort())
```

<a id="sym-560930"></a>

## FSocketSubsystemSteam::ConnectFailure

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 277 · function

```
void FSocketSubsystemSteam::ConnectFailure(const CSteamID & RemoteId)
```

AST · строки 277–304

```
280 Цикл — for (int32 ConnIdx=SteamConnections.Num()-1; ConnIdx>=0; ConnIdx--)
282   Если (!SteamConnections[ConnIdx].IsValid())
284     Вызывает SteamConnections.RemoveAt(ConnIdx)
289 Цикл — for (int32 ConnIdx=0; ConnIdx<SteamConnections.Num(); ConnIdx++)
291   Объявляет — USteamNetConnection* SteamConn = CastChecked<USteamNetConnection>(SteamConnections[ConnIdx].Get());
292   Если (SteamConn)
294     Объявляет — TSharedPtr<const FInternetAddrSteam> RemoteAddrSteam = StaticCastSharedPtr<const FInternetAddrSteam>(SteamConn->GetRemoteAddr());
296     Если (RemoteAddrSteam->GetSteamID() == RemoteId)
298       Вызывает SteamConn->Close()
303 Вызывает P2PRemove(RemoteId, -1)
```

<a id="sym-560931"></a>

## FSocketSubsystemSteam::GetAddressInfo

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 321 · function

```
FAddressInfoResult FSocketSubsystemSteam::GetAddressInfo(const TCHAR * HostName,const TCHAR * ServiceName,EAddressInfoFlags QueryFlags,const FName ProtocolTypeName,ESocketType SocketType)
```

AST · строки 321–359

```
324 Объявляет — FString RawAddress(HostName);
327 Вызывает RawAddress.RemoveFromStart(STEAM_URL_PREFIX)
330 Если (RawAddress.IsNumeric() && HostName != nullptr)
332   Объявляет — FAddressInfoResult SteamResult(HostName, ServiceName);
335   Объявляет — uint64 Id = FCString::Atoi64(*RawAddress);
336   Если (Id != 0)
338     Объявляет — FString PortString(ServiceName);
339     Записывает в SteamResult.ReturnCode значение SE_NO_ERROR
340     Объявляет — TSharedRef<FInternetAddrSteam> SteamIdAddress = StaticCastSharedRef<FInternetAddrSteam>(CreateInternetAddr());
341     Вызывает SteamIdAddress->SetSteamID(CSteamID(Id))
342     Если (PortString.IsNumeric())
344       Вызывает SteamIdAddress->SetPort(FCString::Atoi(*PortString))
347     Вызывает SteamResult.Results.Add(FAddressInfoResultData(SteamIdAddress, 0, FNetworkProtocolTypes::SteamSocketsIP, SOCKTYPE_Unknown))
348     Возвращает SteamResult
350   Иначе
352     Вызывает UE_LOGF(LogSockets, Warning, "GetAddressInfo: Could not serialize %ls into a SteamID, the ID was invalid.", *RawAddress)
353     Записывает в SteamResult.ReturnCode значение SE_HOST_NOT_FOUND
354     Возвращает SteamResult
358 Возвращает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetAddressInfo(HostName, ServiceName, QueryFlags, ProtocolTypeName, SocketType)
```

<a id="sym-560932"></a>

## FSocketSubsystemSteam::GetAddressFromString

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 375 · function

```
TSharedPtr<FInternetAddr> FSocketSubsystemSteam::GetAddressFromString(const FString & InAddress)
```

AST · строки 375–399

```
377 Объявляет — FString RawAddress = InAddress;
379 Вызывает RawAddress.RemoveFromStart(STEAM_URL_PREFIX)
381 Если (RawAddress.IsNumeric())
384   Объявляет — uint64 Id = FCString::Atoi64(*RawAddress);
385   Если (Id != 0)
387     Объявляет — TSharedRef<FInternetAddrSteam> ReturnAddress = StaticCastSharedRef<FInternetAddrSteam>(CreateInternetAddr());
388     Вызывает ReturnAddress->SetSteamID(CSteamID(Id))
389     Возвращает ReturnAddress
391   Иначе
393     Вызывает UE_LOGF(LogSockets, Warning, "Could not serialize %ls into a SteamID, the ID was invalid.", *RawAddress)
394     Возвращает nullptr
398 Возвращает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetAddressFromString(InAddress)
```

<a id="sym-560933"></a>

## FSocketSubsystemSteam::GetHostName

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 408 · function

```
bool FSocketSubsystemSteam::GetHostName(FString & HostName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 408–411

```
410 Возвращает false
```

<a id="sym-560934"></a>

## FSocketSubsystemSteam::CreateInternetAddr

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 416 · function

```
TSharedRef<FInternetAddr> FSocketSubsystemSteam::CreateInternetAddr()
```

AST · строки 416–419

```
418 Возвращает MakeShareable(new FInternetAddrSteam())
```

<a id="sym-560935"></a>

## FSocketSubsystemSteam::HasNetworkDevice

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 424 · function

```
bool FSocketSubsystemSteam::HasNetworkDevice()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 424–427

```
426 Возвращает true
```

<a id="sym-560936"></a>

## FSocketSubsystemSteam::GetSocketAPIName

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 433 · function

```
const TCHAR * FSocketSubsystemSteam::GetSocketAPIName() const
```

Возвращает результат TEXT с аргументами "SteamSockets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает TEXT("SteamSockets")
```

<a id="sym-560937"></a>

## FSocketSubsystemSteam::GetLastErrorCode

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 441 · function

```
ESocketErrors FSocketSubsystemSteam::GetLastErrorCode()
```

Возвращает результат TranslateErrorCode с аргументами LastSocketError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает TranslateErrorCode(LastSocketError)
```

<a id="sym-560938"></a>

## FSocketSubsystemSteam::TranslateErrorCode

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 449 · function

```
ESocketErrors FSocketSubsystemSteam::TranslateErrorCode(int32 Code)
```

AST · строки 449–453

```
452 Возвращает (ESocketErrors)LastSocketError
```

<a id="sym-560939"></a>

## FSocketSubsystemSteam::GetLocalAdapterAddresses

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 455 · function

```
bool FSocketSubsystemSteam::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

AST · строки 455–464

```
457 Объявляет — TArray<TSharedRef<FInternetAddr>> BindArray = GetLocalBindAddresses();
458 Перебор — for (const auto& BindAddr : BindArray)
460   Вызывает OutAddresses.Add(BindAddr)
463 Возвращает true
```

<a id="sym-560940"></a>

## FSocketSubsystemSteam::GetLocalBindAddresses

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 469 · function

```
TArray<TSharedRef<FInternetAddr>> FSocketSubsystemSteam::GetLocalBindAddresses()
```

AST · строки 469–495

```
471 Объявляет — TArray<TSharedRef<FInternetAddr>> OutArray;
473 Объявляет — FInternetAddrSteam* SteamAddr = nullptr;
474 Объявляет — CSteamID SteamId;
475 Если (SteamUser())
478   Записывает в SteamId значение SteamUser()->GetSteamID()
479   Записывает в SteamAddr значение new FInternetAddrSteam(SteamId)
481 Иначе
481   Если (SteamGameServer() && SteamGameServer()->BLoggedOn())
484     Записывает в SteamId значение SteamGameServer()->GetSteamID()
485     Записывает в SteamAddr значение new FInternetAddrSteam(SteamId)
487   Иначе
490     Записывает в SteamAddr значение new FInternetAddrSteam()
493 Вызывает OutArray.Add(MakeShareable(SteamAddr))
494 Возвращает OutArray
```

<a id="sym-560941"></a>

## FSocketSubsystemSteam::AcceptP2PConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 505 · function

```
bool FSocketSubsystemSteam::AcceptP2PConnection(ISteamNetworking * SteamNetworkingPtr,const CSteamID & RemoteId)
```

AST · строки 505–518

```
507 Если (SteamNetworkingPtr && RemoteId.IsValid() && !IsConnectionPendingRemoval(RemoteId, -1))
509   Вызывает UE_LOGF(LogSockets, Log, "Adding P2P connection information with user %llu", RemoteId.ConvertToUint64())
511   Вызывает SteamNetworkingPtr->AcceptP2PSessionWithUser(RemoteId)
512   Вызывает UE_CLOGF(AcceptedConnections.Contains(RemoteId.ConvertToUint64()), LogSockets, Warning, "User %llu already exists in the connections list!!", RemoteId.ConvertToUint64())
513   Вызывает AcceptedConnections.Add(RemoteId.ConvertToUint64(), FSteamP2PConnectionInfo(SteamNetworkingPtr))
514   Возвращает true
517 Возвращает false
```

<a id="sym-560942"></a>

## FSocketSubsystemSteam::P2PTouch

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 529 · function

```
bool FSocketSubsystemSteam::P2PTouch(ISteamNetworking * SteamNetworkingPtr,const CSteamID & SessionId,int32 ChannelId)
```

AST · строки 529–545

```
532 Если (!IsConnectionPendingRemoval(SessionId, ChannelId))
534   Объявляет — FSteamP2PConnectionInfo& ChannelUpdate = AcceptedConnections.FindOrAdd(SessionId.ConvertToUint64());
535   Записывает в ChannelUpdate.SteamNetworkingPtr значение SteamNetworkingPtr
537   Если (ChannelId != -1)
539     Вызывает ChannelUpdate.AddOrUpdateChannel(ChannelId, FPlatformTime::Seconds())
541   Возвращает true
544 Возвращает false
```

<a id="sym-560943"></a>

## FSocketSubsystemSteam::P2PRemove

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 553 · function

```
void FSocketSubsystemSteam::P2PRemove(const CSteamID & SessionId,int32 Channel)
```

AST · строки 553–597

```
555 Объявляет — FSteamP2PConnectionInfo* ConnectionInfo = AcceptedConnections.Find(SessionId.ConvertToUint64());
556 Если (ConnectionInfo)
558   Объявляет — const bool bRemoveAllConnections = (Channel == -1);
561   Если (!IsConnectionPendingRemoval(SessionId, Channel))
563     Если (bRemoveAllConnections)
565       Вызывает UE_LOGF(LogSockets, Verbose, "Replacing all existing removals with global removal for %llu", SessionId.ConvertToUint64())
567       Цикл — for (TMap<FInternetAddrSteam, double>::TIterator It(DeadConnections); It; ++It)
569         Если (It->Key.GetSteamID() == SessionId)
571           Вызывает It.RemoveCurrent()
577     Объявляет — FInternetAddrSteam RemoveConnection(SessionId);
578     Вызывает RemoveConnection.SetPort(Channel)
579     Вызывает DeadConnections.Add(RemoveConnection, FPlatformTime::Seconds())
581     Вызывает UE_LOGF(LogSockets, Log, "Removing P2P Session Id: %llu, Channel: %d, IdleTime: %0.3f", SessionId.ConvertToUint64(), Channel, ConnectionInfo ? (FPlatformTime::Seconds() - ConnectionInfo->LastReceivedTime) : 9999.f)
585   Если (bRemoveAllConnections)
588     Вызывает UE_CLOGF((ConnectionInfo->ConnectedChannels.Num() > 0), LogSockets, Verbose, "Removing all channel connections for %llu", SessionId.ConvertToUint64())
589     Вызывает ConnectionInfo->ConnectedChannels.Empty()
591   Иначе
593     Объявляет — bool bWasRemoved = ConnectionInfo->ConnectedChannels.Remove(Channel) > 0;
594     Вызывает UE_CLOGF(bWasRemoved, LogSockets, Verbose, "Removing channel %d from user %llu", Channel, SessionId.ConvertToUint64())
```

<a id="sym-560944"></a>

## FSocketSubsystemSteam::IsConnectionPendingRemoval

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 608 · function

```
bool FSocketSubsystemSteam::IsConnectionPendingRemoval(const CSteamID & SteamId,int32 Channel)
```

AST · строки 608–628

```
610 Объявляет — FInternetAddrSteam RemovalToFind(SteamId);
611 Вызывает RemovalToFind.SetPort(-1)
614 Если (!DeadConnections.Contains(RemovalToFind))
617   Если (Channel == -1)
619     Возвращает false
623   Вызывает RemovalToFind.SetPort(Channel)
624   Возвращает DeadConnections.Contains(RemovalToFind)
627 Возвращает true
```

<a id="sym-560945"></a>

## FSocketSubsystemSteam::ShouldOverrideDefaultSubsystem

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 642 · function

```
bool FSocketSubsystemSteam::ShouldOverrideDefaultSubsystem() const
```

AST · строки 642–650

```
644 Объявляет — bool bOverrideSetting;
645 Если (GConfig && GConfig->GetBool(TEXT("OnlineSubsystemSteam"), TEXT("bUseSteamNetworking"), bOverrideSetting, GEngineIni))
647   Возвращает bOverrideSetting
649 Возвращает true
```

<a id="sym-560946"></a>

## FSocketSubsystemSteam::Tick

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 657 · function

```
bool FSocketSubsystemSteam::Tick(float DeltaTime)
```

AST · строки 657–707

```
659 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SocketSubsystemSteam_Tick)
661 Объявляет — double CurSeconds = FPlatformTime::Seconds();
664 Объявляет — bool bDumpSessionInfo = false;
665 Если ((CurSeconds - P2PDumpCounter) >= P2PDumpInterval)
667   Записывает в P2PDumpCounter значение CurSeconds
668   Записывает в bDumpSessionInfo значение true
671 Цикл — for (TMap<uint64, FSteamP2PConnectionInfo>::TConstIterator It(AcceptedConnections); It; ++It)
673   Объявляет — CSteamID SessionId = CSteamID(It.Key());
674   Объявляет — const FSteamP2PConnectionInfo& ConnectionInfo = It.Value();
676   Объявляет — bool bExpiredSession = true;
677   Если (CurSeconds - ConnectionInfo.LastReceivedTime < P2PConnectionTimeout)
679     Объявляет — P2PSessionState_t SessionInfo;
680     Если (ConnectionInfo.SteamNetworkingPtr != nullptr && ConnectionInfo.SteamNetworkingPtr->GetP2PSessionState(SessionId, &SessionInfo))
682       Записывает в bExpiredSession значение false
684       Если (bDumpSessionInfo)
686         Вызывает UE_LOGF(LogSockets, Verbose, "Dumping Steam P2P socket details:")
687         Вызывает UE_LOGF(LogSockets, Verbose, "- Id: %llu, Number of Channels: %d, IdleTime: %0.3f", SessionId.ConvertToUint64(), ConnectionInfo.ConnectedChannels.Num(), (CurSeconds - ConnectionInfo.LastReceivedTime))
689         Вызывает DumpSteamP2PSessionInfo(SessionInfo)
692     Иначе
692       Если (ConnectionInfo.ConnectedChannels.Num() > 0)
694         Вызывает UE_LOGF(LogSockets, Verbose, "Failed to get Steam P2P session state for Id: %llu, IdleTime: %0.3f", SessionId.ConvertToUint64(), (CurSeconds - ConnectionInfo.LastReceivedTime))
698   Если (bExpiredSession)
700     Вызывает P2PRemove(SessionId, -1)
704 Вызывает CleanupDeadConnections(false)
706 Возвращает true
```

<a id="sym-560947"></a>

## FSocketSubsystemSteam::Exec_Dev

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 709 · function

```
bool FSocketSubsystemSteam::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 709–720

```
711 Ветка препроцессора — #if !UE_BUILD_SHIPPING
712   Если (FParse::Command(&Cmd, TEXT("dumpsteamsessions")))
714     Вызывает DumpAllOpenSteamSessions()
715     Возвращает true
719 Возвращает false
```

<a id="sym-560948"></a>

## FSocketSubsystemSteam::CleanupDeadConnections

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 728 · function

```
void FSocketSubsystemSteam::CleanupDeadConnections(bool bSkipLinger)
```

AST · строки 728–773

```
730 Объявляет — double CurSeconds = FPlatformTime::Seconds();
731 Цикл — for (TMap<FInternetAddrSteam, double>::TIterator It(DeadConnections); It; ++It)
733   Объявляет — const FInternetAddrSteam& SteamConnection = It.Key();
734   Если (P2PCleanupTimeout == 0.0 || CurSeconds - It.Value() >= P2PCleanupTimeout || bSkipLinger)
737     Если (const FSteamP2PConnectionInfo* ConnectionInfo = AcceptedConnections.Find(SteamConnection.GetSteamID64()))
739       Объявляет — bool bShouldRemoveUser = true;
741       Если (SteamConnection.GetPort() == -1)
743         Вызывает UE_LOGF(LogSockets, Log, "Closing all communications with user %ls", *SteamConnection.ToString(false))
744         Вызывает ConnectionInfo->SteamNetworkingPtr->CloseP2PSessionWithUser(SteamConnection.GetSteamID())
746       Иначе
748         Вызывает UE_LOGF(LogSockets, Log, "Closing channel %d with user %ls", SteamConnection.GetPort(), *SteamConnection.ToString(false))
749         Вызывает ConnectionInfo->SteamNetworkingPtr->CloseP2PChannelWithUser(SteamConnection.GetSteamID(), SteamConnection.GetPort())
751         Если (ConnectionInfo->ConnectedChannels.Num() != 0)
753           Записывает в bShouldRemoveUser значение false
754           Вызывает UE_LOGF(LogSockets, Verbose, "%ls still has %d open connections.", *SteamConnection.ToString(false), ConnectionInfo->ConnectedChannels.Num())
756         Иначе
758           Вызывает UE_LOGF(LogSockets, Verbose, "%ls has no more open connections! Going to remove", *SteamConnection.ToString(false))
762       Если (bShouldRemoveUser)
765         Вызывает UE_LOGF(LogSockets, Log, "%ls has been removed.", *SteamConnection.ToString(false))
766         Вызывает AcceptedConnections.Remove(SteamConnection.GetSteamID64())
770     Вызывает It.RemoveCurrent()
```

<a id="sym-560949"></a>

## FSocketSubsystemSteam::DumpSteamP2PSessionInfo

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 780 · function

```
void FSocketSubsystemSteam::DumpSteamP2PSessionInfo(P2PSessionState_t & SessionInfo)
```

AST · строки 780–792

```
782 Объявляет — TSharedRef<FInternetAddr> IpAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
783 Вызывает IpAddr->SetIp(SessionInfo.m_nRemoteIP)
784 Вызывает IpAddr->SetPort(SessionInfo.m_nRemotePort)
785 Вызывает UE_LOGF(LogSockets, Verbose, "- Detailed P2P session info:")
786 Вызывает UE_LOGF(LogSockets, Verbose, "-- IPAddress: %ls", *IpAddr->ToString(true))
787 Вызывает UE_LOGF(LogSockets, Verbose, "-- ConnectionActive: %i, Connecting: %i, SessionError: %i, UsingRelay: %i", SessionInfo.m_bConnectionActive, SessionInfo.m_bConnecting, SessionInfo.m_eP2PSessionError, SessionInfo.m_bUsingRelay)
790 Вызывает UE_LOGF(LogSockets, Verbose, "-- QueuedBytes: %i, QueuedPackets: %i", SessionInfo.m_nBytesQueuedForSend, SessionInfo.m_nPacketsQueuedForSend)
```

<a id="sym-560950"></a>

## FSocketSubsystemSteam::DumpAllOpenSteamSessions

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteam.cpp, строка 797 · function

```
void FSocketSubsystemSteam::DumpAllOpenSteamSessions()
```

AST · строки 797–811

```
799 Вызывает UE_LOGF(LogSockets, Verbose, "Current Connection Info: ")
800 Цикл — for (TMap<uint64, FSteamP2PConnectionInfo>::TConstIterator It(AcceptedConnections); It; ++It)
802   Вызывает UE_LOGF(LogSockets, Verbose, "- Connection %llu", It->Key)
803   Вызывает UE_LOGF(LogSockets, Verbose, "--  Last Update Time: %f", It->Value.LastReceivedTime)
804   Объявляет — FString ConnectedChannels(TEXT(""));
805   Цикл — for (int32 i = 0; i < It->Value.ConnectedChannels.Num(); ++i)
807     Записывает в ConnectedChannels значение FString::Printf(TEXT("%s %d"), *ConnectedChannels, It->Value.ConnectedChannels[i])
809   Вызывает UE_LOGF(LogSockets, Verbose, "--  Channels:%ls", *ConnectedChannels)
```

<a id="sym-560951"></a>

## FSocketSubsystemSteam::OnSteamServersConnectedGS

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteamCallbacks.cpp, строка 11 · function

```
void FSocketSubsystemSteam::OnSteamServersConnectedGS(SteamServersConnected_t * CallbackData)
```

AST · строки 11–14

```
13 Вызывает FixupSockets(SteamGameServer()->GetSteamID())
```

<a id="sym-560952"></a>

## FSocketSubsystemSteam::OnP2PSessionRequest

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteamCallbacks.cpp, строка 21 · function

```
void FSocketSubsystemSteam::OnP2PSessionRequest(P2PSessionRequest_t * CallbackData)
```

AST · строки 21–27

```
23 Если (!AcceptP2PConnection(SteamNetworking(), CallbackData->m_steamIDRemote))
25   Вызывает UE_LOGF(LogSockets, Log, "Rejected P2P connection request from remote host")
```

<a id="sym-560953"></a>

## FSocketSubsystemSteam::OnP2PSessionConnectFail

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteamCallbacks.cpp, строка 34 · function

```
void FSocketSubsystemSteam::OnP2PSessionConnectFail(P2PSessionConnectFail_t * CallbackData)
```

Передаёт управление ConnectFailure с аргументами CallbackData->m_steamIDRemote. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает ConnectFailure(CallbackData->m_steamIDRemote)
```

<a id="sym-560954"></a>

## FSocketSubsystemSteam::OnP2PSessionRequestGS

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteamCallbacks.cpp, строка 45 · function

```
void FSocketSubsystemSteam::OnP2PSessionRequestGS(P2PSessionRequest_t * CallbackData)
```

AST · строки 45–51

```
47 Если (!AcceptP2PConnection(SteamNetworking(), CallbackData->m_steamIDRemote))
49   Вызывает UE_LOGF(LogSockets, Log, "Rejected P2P connection request from remote host")
```

<a id="sym-560955"></a>

## FSocketSubsystemSteam::OnP2PSessionConnectFailGS

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteamCallbacks.cpp, строка 59 · function

```
void FSocketSubsystemSteam::OnP2PSessionConnectFailGS(P2PSessionConnectFail_t * CallbackData)
```

Передаёт управление ConnectFailure с аргументами CallbackData->m_steamIDRemote. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает ConnectFailure(CallbackData->m_steamIDRemote)
```

<a id="sym-560956"></a>

## IMPLEMENT_MODULE

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteamIPModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FSocketSubsystemSteamIPModule,SocketSubsystemSteamIP)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-560957"></a>

## FSocketSubsystemSteamIPModule::StartupModule

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteamIPModule.cpp, строка 12 · function

```
void FSocketSubsystemSteamIPModule::StartupModule()
```

AST · строки 12–54

```
14 Объявляет — FSteamSharedModule& SharedModule = FSteamSharedModule::Get();
15 Объявляет — const bool bIsNotEditor = (IsRunningDedicatedServer() || IsRunningGame());
18 Если (SharedModule.AreSteamDllsLoaded() && bIsNotEditor)
21   Объявляет — bool bOverrideSocketSubsystem = false;
24   Если (GConfig)
26     Вызывает GConfig->GetBool(TEXT("OnlineSubsystemSteam"), TEXT("bUseSteamNetworking"), bOverrideSocketSubsystem, GEngineIni)
30   Объявляет — FSocketSubsystemSteam* SocketSubsystem = FSocketSubsystemSteam::Create();
31   Объявляет — FString Error;
32   Если (SocketSubsystem->Init(Error))
34     Записывает в bEnabled значение true
37     Объявляет — FSocketSubsystemModule& SSS = FModuleManager::LoadModuleChecked<FSocketSubsystemModule>("Sockets");
38     Вызывает SSS.RegisterSocketSubsystem(STEAMIP_SUBSYSTEMNAME, SocketSubsystem, bOverrideSocketSubsystem)
40   Иначе
42     Вызывает UE_LOGF(LogSockets, Error, "FSocketSubsystemSteamIPModule: Could not initialize SteamSockets, got error: %ls", *Error)
43     Вызывает FSocketSubsystemSteam::Destroy()
46 Иначе
46   Если (bIsNotEditor)
48     Вызывает UE_LOGF(LogSockets, Warning, "FSocketSubsystemSteamIPModule: Steam SDK %ls libraries not present at %ls or failed to load!", STEAM_SDK_VER, *SharedModule.GetSteamModulePath())
50   Иначе
52     Вызывает UE_LOGF(LogSockets, Log, "FSocketSubsystemSteamIPModule: Disabled for editor process.")
```

<a id="sym-560958"></a>

## FSocketSubsystemSteamIPModule::ShutdownModule

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketSubsystemSteamIPModule.cpp, строка 56 · function

```
void FSocketSubsystemSteamIPModule::ShutdownModule()
```

AST · строки 56–66

```
58 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
60 Если (ModuleManager.IsModuleLoaded("Sockets"))
62   Объявляет — FSocketSubsystemModule& SSS = FModuleManager::GetModuleChecked<FSocketSubsystemModule>("Sockets");
63   Вызывает SSS.UnregisterSocketSubsystem(STEAMIP_SUBSYSTEMNAME)
65 Вызывает FSocketSubsystemSteam::Destroy()
```

<a id="sym-560959"></a>

## FSocketSteam::Shutdown

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 6 · function

```
bool FSocketSteam::Shutdown(ESocketShutdownMode Mode)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6–10

```
9 Возвращает false
```

<a id="sym-560960"></a>

## FSocketSteam::Close

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 17 · function

```
bool FSocketSteam::Close()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–20

```
19 Возвращает true
```

<a id="sym-560961"></a>

## FSocketSteam::Bind

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 29 · function

```
bool FSocketSteam::Bind(const FInternetAddr & Addr)
```

AST · строки 29–33

```
31 Записывает в SteamChannel значение Addr.GetPort()
32 Возвращает true
```

<a id="sym-560962"></a>

## FSocketSteam::Connect

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 42 · function

```
bool FSocketSteam::Connect(const FInternetAddr & Addr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–46

```
45 Возвращает false
```

<a id="sym-560963"></a>

## FSocketSteam::Listen

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 55 · function

```
bool FSocketSteam::Listen(int32 MaxBacklog)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–59

```
58 Возвращает false
```

<a id="sym-560964"></a>

## FSocketSteam::WaitForPendingConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 61 · function

```
bool FSocketSteam::WaitForPendingConnection(bool & bHasPendingConnection,const FTimespan & WaitTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–65

```
64 Возвращает false
```

<a id="sym-560965"></a>

## FSocketSteam::HasPendingData

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 67 · function

```
bool FSocketSteam::HasPendingData(uint32 & PendingDataSize)
```

AST · строки 67–75

```
69 Если (SteamNetworkingPtr->IsP2PPacketAvailable(&PendingDataSize, SteamChannel))
71   Возвращает (PendingDataSize > 0)
74 Возвращает false
```

<a id="sym-560966"></a>

## FSocketSteam::Accept

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 83 · function

```
FSocket * FSocketSteam::Accept(const FString & InSocketDescription)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 83–87

```
86 Возвращает nullptr
```

<a id="sym-560967"></a>

## FSocketSteam::Accept

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 97 · function

```
FSocket * FSocketSteam::Accept(FInternetAddr & OutAddr,const FString & InSocketDescription)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 97–101

```
100 Возвращает nullptr
```

<a id="sym-560968"></a>

## FSocketSteam::SendTo

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 111 · function

```
bool FSocketSteam::SendTo(const uint8 * Data,int32 Count,int32 & BytesSent,const FInternetAddr & Destination)
```

AST · строки 111–132

```
113 Объявляет — bool bSuccess = false;
114 Если (SteamNetworkingPtr)
116   Объявляет — const FInternetAddrSteam& SteamDest = (const FInternetAddrSteam&)Destination;
117   Если (SteamDest.GetSteamID() != LocalSteamId)
119     Если (SteamNetworkingPtr->SendP2PPacket(SteamDest.GetSteamID(), Data, Count, SteamSendMode, SteamDest.GetPort()))
121       Записывает в BytesSent значение Count
122       Записывает в bSuccess значение true
125   Иначе
127     Вызывает UE_LOGF(LogSockets, Warning, "Blocked FSocketSteamworks::SendTo call, directed at localhost")
131 Возвращает bSuccess
```

<a id="sym-560969"></a>

## FSocketSteam::Send

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 141 · function

```
bool FSocketSteam::Send(const uint8 * Data,int32 Count,int32 & BytesSent)
```

AST · строки 141–146

```
144 Записывает в BytesSent значение 0
145 Возвращает false
```

<a id="sym-560970"></a>

## FSocketSteam::RecvFrom

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 156 · function

```
bool FSocketSteam::RecvFrom(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,ESocketReceiveFlags::Type Flags)
```

AST · строки 156–201

```
158 Если (Flags != ESocketReceiveFlags::None)
160   Возвращает false
163 Объявляет — bool bSuccess = true;
164 Объявляет — FInternetAddrSteam& SteamAddr = (FInternetAddrSteam&)Source;
166 Объявляет — uint32 MessageSize = 0;
167 Объявляет — CSteamID SteamId;
168 Если (!SteamNetworkingPtr->ReadP2PPacket(Data, BufferSize, &MessageSize, &SteamId, SteamChannel))
170   Записывает в MessageSize значение 0
171   Записывает в SocketSubsystem->LastSocketError значение SE_EWOULDBLOCK
172   Записывает в bSuccess значение false
174 Иначе
176   Вызывает SteamAddr.SetSteamID(SteamId)
177   Если (SocketSubsystem->P2PTouch(SteamNetworkingPtr, SteamAddr.GetSteamID(), SteamChannel))
179     Записывает в SocketSubsystem->LastSocketError значение SE_NO_ERROR
181   Иначе
183     Записывает в MessageSize значение 0
184     Записывает в SocketSubsystem->LastSocketError значение SE_UDP_ERR_PORT_UNREACH
185     Записывает в bSuccess значение false
190 Вызывает SteamAddr.SetPort(SteamChannel)
191 Записывает в BytesRead значение (int32)MessageSize
193 Если (BytesRead > BufferSize)
195   Вызывает UE_LOGF(LogSockets, Error, "FSocketSteam::RecvFrom: Failed to deserialize a packet (length of %d exceeds buffer length of %d), discarding!", BytesRead, BufferSize)
196   Записывает в SocketSubsystem->LastSocketError значение SE_EMSGSIZE
197   Возвращает false
200 Возвращает bSuccess
```

<a id="sym-560971"></a>

## FSocketSteam::Recv

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 210 · function

```
bool FSocketSteam::Recv(uint8 * Data,int32 BufferSize,int32 & BytesRead,ESocketReceiveFlags::Type Flags)
```

AST · строки 210–215

```
213 Записывает в BytesRead значение 0
214 Возвращает false
```

<a id="sym-560972"></a>

## FSocketSteam::Wait

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 217 · function

```
bool FSocketSteam::Wait(ESocketWaitConditions::Type Condition,FTimespan WaitTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 217–221

```
220 Возвращает false
```

<a id="sym-560973"></a>

## FSocketSteam::GetConnectionState

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 226 · function

```
ESocketConnectionState FSocketSteam::GetConnectionState()
```

AST · строки 226–230

```
229 Возвращает SCS_NotConnected
```

<a id="sym-560974"></a>

## FSocketSteam::GetAddress

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 237 · function

```
void FSocketSteam::GetAddress(FInternetAddr & OutAddr)
```

AST · строки 237–242

```
239 Объявляет — FInternetAddrSteam& SteamAddr = (FInternetAddrSteam&)OutAddr;
240 Вызывает SteamAddr.SetSteamID(SteamAddr.GetSteamID())
241 Вызывает SteamAddr.SetPort(SteamAddr.GetPort())
```

<a id="sym-560975"></a>

## FSocketSteam::GetPeerAddress

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 244 · function

```
bool FSocketSteam::GetPeerAddress(FInternetAddr & OutAddr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 244–248

```
247 Возвращает false
```

<a id="sym-560976"></a>

## FSocketSteam::SetNonBlocking

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 257 · function

```
bool FSocketSteam::SetNonBlocking(bool bIsNonBlocking)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 257–261

```
260 Возвращает true
```

<a id="sym-560977"></a>

## FSocketSteam::SetBroadcast

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 270 · function

```
bool FSocketSteam::SetBroadcast(bool bAllowBroadcast)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 270–274

```
273 Возвращает true
```

<a id="sym-560978"></a>

## FSocketSteam::JoinMulticastGroup

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 277 · function

```
bool FSocketSteam::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 277–280

```
279 Возвращает false
```

<a id="sym-560979"></a>

## FSocketSteam::LeaveMulticastGroup

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 283 · function

```
bool FSocketSteam::LeaveMulticastGroup(const FInternetAddr & GroupAddress)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 283–286

```
285 Возвращает false
```

<a id="sym-560980"></a>

## FSocketSteam::JoinMulticastGroup

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 289 · function

```
bool FSocketSteam::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 289–292

```
291 Возвращает false
```

<a id="sym-560981"></a>

## FSocketSteam::LeaveMulticastGroup

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 295 · function

```
bool FSocketSteam::LeaveMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 295–298

```
297 Возвращает false
```

<a id="sym-560982"></a>

## FSocketSteam::SetMulticastLoopback

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 300 · function

```
bool FSocketSteam::SetMulticastLoopback(bool bLoopback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 300–303

```
302 Возвращает false
```

<a id="sym-560983"></a>

## FSocketSteam::SetMulticastTtl

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 306 · function

```
bool FSocketSteam::SetMulticastTtl(uint8 TimeToLive)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 306–309

```
308 Возвращает false
```

<a id="sym-560984"></a>

## FSocketSteam::SetMulticastInterface

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 311 · function

```
bool FSocketSteam::SetMulticastInterface(const FInternetAddr & InterfaceAddress)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 311–314

```
313 Возвращает false
```

<a id="sym-560985"></a>

## FSocketSteam::SetReuseAddr

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 323 · function

```
bool FSocketSteam::SetReuseAddr(bool bAllowReuse)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 323–327

```
326 Возвращает true
```

<a id="sym-560986"></a>

## FSocketSteam::SetLinger

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 337 · function

```
bool FSocketSteam::SetLinger(bool bShouldLinger,int32 Timeout)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 337–341

```
340 Возвращает true
```

<a id="sym-560987"></a>

## FSocketSteam::SetRecvErr

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 350 · function

```
bool FSocketSteam::SetRecvErr(bool bUseErrorQueue)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 350–354

```
353 Возвращает true
```

<a id="sym-560988"></a>

## FSocketSteam::SetSendBufferSize

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 364 · function

```
bool FSocketSteam::SetSendBufferSize(int32 Size,int32 & NewSize)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 364–368

```
367 Возвращает true
```

<a id="sym-560989"></a>

## FSocketSteam::SetReceiveBufferSize

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 378 · function

```
bool FSocketSteam::SetReceiveBufferSize(int32 Size,int32 & NewSize)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 378–382

```
381 Возвращает true
```

<a id="sym-560990"></a>

## FSocketSteam::GetPortNo

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.cpp, строка 387 · function

```
int32 FSocketSteam::GetPortNo()
```

AST · строки 387–390

```
389 Возвращает SteamChannel
```

<a id="sym-560991"></a>

## FSocketSteam::SetSteamSendMode

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 44 · function

```
void FSocketSteam::SetSteamSendMode(EP2PSend NewSendMode)
```

Выполняет присваивание SteamSendMode из NewSendMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в SteamSendMode значение NewSendMode
```

<a id="sym-560992"></a>

## FSocketSteam::FSocketSteam

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 58 · function

```
FSocketSteam::FSocketSteam(ISteamNetworking * InSteamNetworkingPtr,const CSteamID & InLocalSteamId,const FString & InSocketDescription,const FName & InSocketProtocol)
```

AST · строки 58–66

```
58 Инициализирует — : FSocket(SOCKTYPE_Datagram, InSocketDescription, InSocketProtocol), LocalSteamId(InLocalSteamId), SteamChannel(0), SteamSendMode(k_EP2PSendUnreliable), SteamNetworkingPtr(InSteamNetworkingPtr)
65 Записывает в SocketSubsystem значение (FSocketSubsystemSteam*)ISocketSubsystem::Get(STEAMIP_SUBSYSTEMNAME)
```

<a id="sym-560993"></a>

## FSocketSteam::~FSocketSteam

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 69 · function

```
FSocketSteam::~FSocketSteam()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Close()
```

<a id="sym-560994"></a>

## FSocketSteam::Shutdown

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 74 · prototype

```
bool FSocketSteam::Shutdown(ESocketShutdownMode Mode)
```

[Разбор связанной реализации](symbols-0561.md#sym-560959)

<a id="sym-560995"></a>

## FSocketSteam::Close

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 81 · prototype

```
bool FSocketSteam::Close()
```

[Разбор связанной реализации](symbols-0561.md#sym-560960)

Комментарий исходника

```
Closes the socket

@param true if it closes without errors, false otherwise
```

<a id="sym-560996"></a>

## FSocketSteam::Bind

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 90 · prototype

```
bool FSocketSteam::Bind(const FInternetAddr & Addr)
```

[Разбор связанной реализации](symbols-0561.md#sym-560961)

Комментарий исходника

```
Binds a socket to a network byte ordered address

@param Addr the address to bind to

@return true if successful, false otherwise
```

<a id="sym-560997"></a>

## FSocketSteam::Connect

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 99 · prototype

```
bool FSocketSteam::Connect(const FInternetAddr & Addr)
```

[Разбор связанной реализации](symbols-0561.md#sym-560962)

Комментарий исходника

```
Connects a socket to a network byte ordered address

@param Addr the address to connect to

@return true if successful, false otherwise
```

<a id="sym-560998"></a>

## FSocketSteam::Listen

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 108 · prototype

```
bool FSocketSteam::Listen(int32 MaxBacklog)
```

[Разбор связанной реализации](symbols-0561.md#sym-560963)

Комментарий исходника

```
Places the socket into a state to listen for incoming connections

@param MaxBacklog the number of connections to queue before refusing them

@return true if successful, false otherwise
```

<a id="sym-560999"></a>

## FSocketSteam::WaitForPendingConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 110 · prototype

```
bool FSocketSteam::WaitForPendingConnection(bool & bHasPendingConnection,const FTimespan & WaitTime)
```

[Разбор связанной реализации](symbols-0561.md#sym-560964)

<a id="sym-561000"></a>

## FSocketSteam::HasPendingData

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 119 · prototype

```
bool FSocketSteam::HasPendingData(uint32 & PendingDataSize)
```

[Разбор связанной реализации](symbols-0561.md#sym-560965)

Комментарий исходника

```
Queries the socket to determine if there is pending data on the queue

@param PendingDataSize out parameter indicating how much data is on the pipe for a single recv call

@return true if the socket has data, false otherwise
```

