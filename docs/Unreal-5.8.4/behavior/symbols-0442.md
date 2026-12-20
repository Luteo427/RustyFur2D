# Записи 441001–442000

[По модулям](README.md) · [Предыдущий том](symbols-0441.md) · [Следующий том](symbols-0443.md)

<a id="sym-441001"></a>

## Electra::FVideoDecoderImpl::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 146 · prototype

```
bool Electra::FVideoDecoderImpl::PostError(int32 ApiReturnValue,const FString & Message,uint16 Code,UEMediaError Error=UEMEDIA_ERROR_OK)
```

[Разбор связанной реализации](symbols-0442.md#sym-441035)

<a id="sym-441002"></a>

## Electra::FVideoDecoderImpl::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 147 · prototype

```
bool Electra::FVideoDecoderImpl::PostError(const IElectraDecoder::FError & InDecoderError)
```

[Разбор связанной реализации](symbols-0442.md#sym-441036)

<a id="sym-441003"></a>

## Electra::FVideoDecoderImpl::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 148 · prototype

```
void Electra::FVideoDecoderImpl::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

[Разбор связанной реализации](symbols-0442.md#sym-441037)

<a id="sym-441004"></a>

## Electra::FVideoDecoderImpl::HandleOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 150 · prototype

```
IElectraDecoder::EOutputStatus Electra::FVideoDecoderImpl::HandleOutput()
```

[Разбор связанной реализации](symbols-0442.md#sym-441048)

<a id="sym-441005"></a>

## Electra::FVideoDecoderImpl::HandleDecoding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 151 · prototype

```
ENextDecodingState Electra::FVideoDecoderImpl::HandleDecoding()
```

[Разбор связанной реализации](symbols-0442.md#sym-441049)

<a id="sym-441006"></a>

## Electra::FVideoDecoderImpl::HandleReplaying

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 152 · prototype

```
ENextDecodingState Electra::FVideoDecoderImpl::HandleReplaying()
```

[Разбор связанной реализации](symbols-0442.md#sym-441051)

<a id="sym-441007"></a>

## Electra::FVideoDecoderImpl::HandleDummyDecoding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 153 · prototype

```
bool Electra::FVideoDecoderImpl::HandleDummyDecoding()
```

[Разбор связанной реализации](symbols-0442.md#sym-441052)

<a id="sym-441008"></a>

## Electra::FVideoDecoderImpl::StartDraining

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 154 · prototype

```
void Electra::FVideoDecoderImpl::StartDraining(EDecodingState InNextStateAfterDraining)
```

[Разбор связанной реализации](symbols-0442.md#sym-441053)

<a id="sym-441009"></a>

## Electra::FVideoDecoderImpl::CheckForFlush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 155 · prototype

```
bool Electra::FVideoDecoderImpl::CheckForFlush()
```

[Разбор связанной реализации](symbols-0442.md#sym-441054)

<a id="sym-441010"></a>

## Electra::FVideoDecoderImpl::CheckBackgrounding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 156 · prototype

```
bool Electra::FVideoDecoderImpl::CheckBackgrounding()
```

[Разбор связанной реализации](symbols-0442.md#sym-441055)

<a id="sym-441011"></a>

## Electra::ENUM_CLASS_FLAGS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 233 · prototype

```
Electra::ENUM_CLASS_FLAGS(FVideoDecoderImpl::EAUChangeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-441012"></a>

## Electra::IVideoDecoder::CanDecodeStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 240 · function

```
bool Electra::IVideoDecoder::CanDecodeStream(const FStreamCodecInformation & InCodecInfo)
```

AST · строки 240–245

```
242 Объявляет — Electra::FCodecTypeFormat ctf = InCodecInfo.ToCodecTypeFormat();
243 Объявляет — TMap<FString, FVariant> AddtlCfg;
244 Возвращает FVideoDecoderImpl::GetDecoderFactory(AddtlCfg, ctf).IsValid()
```

<a id="sym-441013"></a>

## Electra::IVideoDecoder::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 247 · function

```
IVideoDecoder * Electra::IVideoDecoder::Create()
```

AST · строки 247–250

```
249 Возвращает new FVideoDecoderImpl
```

<a id="sym-441014"></a>

## Electra::FVideoDecoderImpl::GetDecoderFactory

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 256 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> Electra::FVideoDecoderImpl::GetDecoderFactory(TMap<FString,FVariant> & OutAddtlCfg,const FCodecTypeFormat & InCodecTypeFormat)
```

AST · строки 256–265

```
258 Объявляет — IElectraCodecFactoryModule* FactoryModule = static_cast<IElectraCodecFactoryModule*>(FModuleManager::Get().GetModule(TEXT("ElectraCodecFactory")));
259 Если (!FactoryModule || !InCodecTypeFormat.Properties.IsType<FCodecTypeFormat::FVideo>())
261   Возвращает nullptr
263 Объявляет — TMap<FString, FVariant> NoAdditionalOptions;
264 Возвращает FactoryModule->GetBestDecoderFactoryForFormat(OutAddtlCfg, InCodecTypeFormat, NoAdditionalOptions)
```

<a id="sym-441015"></a>

## Electra::FVideoDecoderImpl::FVideoDecoderImpl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 268 · function

```
Electra::FVideoDecoderImpl::FVideoDecoderImpl()
```

AST · строки 268–271

```
269 Инициализирует — : FMediaThread("ElectraPlayer::Video decoder")
270 Пустое тело функции.
```

<a id="sym-441016"></a>

## Electra::FVideoDecoderImpl::~FVideoDecoderImpl

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 273 · function

```
Electra::FVideoDecoderImpl::~FVideoDecoderImpl()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает Close()
```

<a id="sym-441017"></a>

## Electra::FVideoDecoderImpl::SetPlayerSessionServices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 278 · function

```
void Electra::FVideoDecoderImpl::SetPlayerSessionServices(IPlayerSessionServices * InSessionServices)
```

Выполняет присваивание SessionServices из InSessionServices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–281

```
280 Записывает в SessionServices значение InSessionServices
```

<a id="sym-441018"></a>

## Electra::FVideoDecoderImpl::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 283 · function

```
void Electra::FVideoDecoderImpl::Open(TSharedPtrTS<FAccessUnit::CodecData> InCodecData,FParamDict && InAdditionalOptions,const FStreamCodecInformation * InMaxStreamConfiguration)
```

AST · строки 283–292

```
285 Записывает в InitialCodecSpecificData значение InCodecData
286 Записывает в InitialAdditionalOptions значение MoveTemp(InAdditionalOptions)
287 Если (InMaxStreamConfiguration)
289   Записывает в InitialMaxStreamProperties значение *InMaxStreamConfiguration
291 Вызывает StartThread()
```

<a id="sym-441019"></a>

## Electra::FVideoDecoderImpl::Reopen

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 294 · function

```
bool Electra::FVideoDecoderImpl::Reopen(TSharedPtrTS<FAccessUnit::CodecData> InCodecData,const FParamDict & InAdditionalOptions,const FStreamCodecInformation * InMaxStreamConfiguration)
```

AST · строки 294–327

```
298 Если (!InCodecData.IsValid() || !InMaxStreamConfiguration)
300   Возвращает false
303 Если (InitialMaxStreamProperties.IsSet() && InMaxStreamConfiguration)
306   Если (InitialMaxStreamProperties.GetValue().GetCodec() != InMaxStreamConfiguration->GetCodec())
308     Возвращает false
311   Если (InMaxStreamConfiguration->GetCodec() == FStreamCodecInformation::ECodec::H265 && InMaxStreamConfiguration->GetProfile() != InitialMaxStreamProperties.GetValue().GetProfile())
314     Возвращает false
317   Если (InitialMaxStreamProperties.GetValue().GetResolution().Width < InMaxStreamConfiguration->GetResolution().Width || InitialMaxStreamProperties.GetValue().GetResolution().Height < InMaxStreamConfiguration->GetResolution().Height)
320     Возвращает false
323   Возвращает true
326 Возвращает false
```

<a id="sym-441020"></a>

## Electra::FVideoDecoderImpl::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 329 · function

```
void Electra::FVideoDecoderImpl::Close()
```

Передаёт управление StopThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает StopThread()
```

<a id="sym-441021"></a>

## Electra::FVideoDecoderImpl::DrainForCodecChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 334 · function

```
void Electra::FVideoDecoderImpl::DrainForCodecChange()
```

Выполняет присваивание bDrainForCodecChange из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 334–337

```
336 Записывает в bDrainForCodecChange значение true
```

<a id="sym-441022"></a>

## Electra::FVideoDecoderImpl::SetOutputHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 339 · function

```
void Electra::FVideoDecoderImpl::SetOutputHandler(TSharedPtr<FOutputHandlerVideo,ESPMode::ThreadSafe> InOutputHandler)
```

AST · строки 339–342

```
341 Записывает в OutputHandler значение MoveTemp(InOutputHandler)
```

<a id="sym-441023"></a>

## Electra::FVideoDecoderImpl::SuspendOrResumeDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 344 · function

```
void Electra::FVideoDecoderImpl::SuspendOrResumeDecoder(bool bSuspend,const FParamDict & InOptions)
```

Передаёт управление check с аргументами !"This has not yet been implemented. Time to do so now.". Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает check(!"This has not yet been implemented. Time to do so now.")
```

<a id="sym-441024"></a>

## Electra::FVideoDecoderImpl::AUdataPushAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 349 · function

```
void Electra::FVideoDecoderImpl::AUdataPushAU(FAccessUnit * InAccessUnit)
```

AST · строки 349–356

```
351 Вызывает InAccessUnit->AddRef()
353 Объявляет — TSharedPtrTS<FDecoderInput> NextAU = MakeSharedTS<FDecoderInput>();
354 Записывает в NextAU->AccessUnit значение InAccessUnit
355 Вызывает NextAccessUnits.Enqueue(MoveTemp(NextAU))
```

<a id="sym-441025"></a>

## Electra::FVideoDecoderImpl::AUdataPushEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 358 · function

```
void Electra::FVideoDecoderImpl::AUdataPushEOD()
```

Передаёт управление NextAccessUnits.SetEOD без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает NextAccessUnits.SetEOD()
```

<a id="sym-441026"></a>

## Electra::FVideoDecoderImpl::AUdataClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 363 · function

```
void Electra::FVideoDecoderImpl::AUdataClearEOD()
```

Передаёт управление NextAccessUnits.ClearEOD без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 363–366

```
365 Вызывает NextAccessUnits.ClearEOD()
```

<a id="sym-441027"></a>

## Electra::FVideoDecoderImpl::AUdataFlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 368 · function

```
void Electra::FVideoDecoderImpl::AUdataFlushEverything()
```

AST · строки 368–372

```
370 Вызывает FlushDecoderSignal.Signal()
371 Вызывает DecoderFlushedSignal.WaitAndReset()
```

<a id="sym-441028"></a>

## Electra::FVideoDecoderImpl::SetAUInputBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 374 · function

```
void Electra::FVideoDecoderImpl::SetAUInputBufferListener(IAccessUnitBufferListener * InListener)
```

AST · строки 374–378

```
376 Объявляет — FScopeLock lock(&ListenerMutex);
377 Записывает в InputBufferListener значение InListener
```

<a id="sym-441029"></a>

## Electra::FVideoDecoderImpl::SetReadyBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 380 · function

```
void Electra::FVideoDecoderImpl::SetReadyBufferListener(IDecoderOutputBufferListener * InListener)
```

AST · строки 380–384

```
382 Объявляет — FScopeLock lock(&ListenerMutex);
383 Записывает в ReadyBufferListener значение InListener
```

<a id="sym-441030"></a>

## Electra::FVideoDecoderImpl::StartThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 386 · function

```
void Electra::FVideoDecoderImpl::StartThread()
```

AST · строки 386–390

```
388 Вызывает ThreadStart(FMediaRunnable::FStartDelegate::CreateRaw(this, &FVideoDecoderImpl::WorkerThread))
389 Записывает в bThreadStarted значение true
```

<a id="sym-441031"></a>

## Electra::FVideoDecoderImpl::StopThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 392 · function

```
void Electra::FVideoDecoderImpl::StopThread()
```

AST · строки 392–400

```
394 Если (bThreadStarted)
396   Вызывает TerminateThreadSignal.Signal()
397   Вызывает ThreadWaitDone()
398   Записывает в bThreadStarted значение false
```

<a id="sym-441032"></a>

## Electra::FVideoDecoderImpl::CreateDecoderOutputPool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 402 · function

```
void Electra::FVideoDecoderImpl::CreateDecoderOutputPool()
```

AST · строки 402–418

```
404 Если (OutputHandler)
406   Объявляет — FParamDict poolOpts;
408   Объявляет — int64 NumOutputFrames = ElectraDecodersUtil::GetVariantValueSafeI64(DecoderConfigOptions, IElectraDecoderFeature::MinimumNumberOfOutputFrames, 8);
409   Вызывает poolOpts.Set(OutputHandlerOptionKeys::NumBuffers, FVariantValue(NumOutputFrames))
410   Если (OutputHandler->PreparePool(poolOpts))
412     Записывает в MaxOutputBuffers значение (int32) OutputHandler->GetPoolProperties().GetValue(OutputHandlerOptionKeys::NumBuffers).GetInt64()
413     Вызывает DecoderFactoryAddtlCfg.Add(TEXT("max_output_buffers"), FVariant((uint32)MaxOutputBuffers))
414     Завершает вызов без значения
417 Вызывает PostError(0, TEXT("Failed to create sample pool"), ERRCODE_VIDEO_INTERNAL_COULD_NOT_CREATE_SAMPLE_POOL)
```

<a id="sym-441033"></a>

## Electra::FVideoDecoderImpl::DestroyDecoderOutputPool

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 420 · function

```
void Electra::FVideoDecoderImpl::DestroyDecoderOutputPool()
```

AST · строки 420–426

```
422 Если (OutputHandler)
424   Вызывает OutputHandler->ClosePool()
```

<a id="sym-441034"></a>

## Electra::FVideoDecoderImpl::NotifyReadyBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 428 · function

```
void Electra::FVideoDecoderImpl::NotifyReadyBufferListener(bool bHaveOutput)
```

AST · строки 428–454

```
430 Если (ReadyBufferListener)
432   Объявляет — IDecoderOutputBufferListener::FDecodeReadyStats stats;
433   Записывает в stats.OutputBufferPoolSize значение MaxOutputBuffers
434   Если ((stats.NumElementsInDecoder = InDecoderInput.Num()) != 0)
436     Записывает в stats.InDecoderTimeRangePTS.Start значение InDecoderInput[0]->AccessUnit->PTS
437     Записывает в stats.InDecoderTimeRangePTS.End значение InDecoderInput.Last()->AccessUnit->PTS + InDecoderInput.Last()->AccessUnit->Duration
439   Если (CurrentAccessUnit)
441     Записывает в stats.InDecoderTimeRangePTS.Start значение Utils::Min(CurrentAccessUnit->AccessUnit->PTS, stats.InDecoderTimeRangePTS.Start.IsValid() ? stats.InDecoderTimeRangePTS.Start : FTimeValue::GetPositiveInfinity())
442     Записывает в stats.InDecoderTimeRangePTS.End значение Utils::Max(CurrentAccessUnit->AccessUnit->PTS + CurrentAccessUnit->AccessUnit->Duration, stats.InDecoderTimeRangePTS.End.IsValid() ? stats.InDecoderTimeRangePTS.End : FTimeValue::GetNegativeInfinity())
444   Вызывает stats.InDecoderTimeRangePTS.End.SetSequenceIndex(stats.InDecoderTimeRangePTS.Start.GetSequenceIndex())
445   Записывает в stats.bOutputStalled значение !bHaveOutput
446   Записывает в stats.bEODreached значение NextAccessUnits.ReachedEOD() && !CurrentOutputBuffer
447   Вызывает ListenerMutex.Lock()
448   Если (ReadyBufferListener)
450     Вызывает ReadyBufferListener->DecoderOutputReady(stats)
452   Вызывает ListenerMutex.Unlock()
```

<a id="sym-441035"></a>

## Electra::FVideoDecoderImpl::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 456 · function

```
bool Electra::FVideoDecoderImpl::PostError(int32 ApiReturnValue,const FString & Message,uint16 Code,UEMediaError Error)
```

AST · строки 456–470

```
458 Записывает в bError значение true
459 Если (SessionServices)
461   Объявляет — FErrorDetail err;
462   Вызывает err.SetError(Error != UEMEDIA_ERROR_OK ? Error : UEMEDIA_ERROR_DETAIL)
463   Вызывает err.SetFacility(Facility::EFacility::VideoDecoder)
464   Вызывает err.SetCode(Code)
465   Вызывает err.SetMessage(Message)
466   Вызывает err.SetPlatformMessage(FString::Printf(TEXT("%d (0x%08x)"), (int32) ApiReturnValue, (int32) ApiReturnValue))
467   Вызывает SessionServices->PostError(err)
469 Возвращает false
```

<a id="sym-441036"></a>

## Electra::FVideoDecoderImpl::PostError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 472 · function

```
bool Electra::FVideoDecoderImpl::PostError(const IElectraDecoder::FError & InDecoderError)
```

AST · строки 472–486

```
474 Записывает в bError значение true
475 Если (SessionServices)
477   Объявляет — FErrorDetail err;
478   Вызывает err.SetError(UEMEDIA_ERROR_DETAIL)
479   Вызывает err.SetFacility(Facility::EFacility::VideoDecoder)
480   Вызывает err.SetCode(InDecoderError.GetCode())
481   Вызывает err.SetMessage(InDecoderError.GetMessage())
482   Вызывает err.SetPlatformMessage(FString::Printf(TEXT("%d (0x%08x)"), (int32) InDecoderError.GetSdkCode(), InDecoderError.GetSdkCode()))
483   Вызывает SessionServices->PostError(err)
485 Возвращает false
```

<a id="sym-441037"></a>

## Electra::FVideoDecoderImpl::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 488 · function

```
void Electra::FVideoDecoderImpl::LogMessage(IInfoLog::ELevel Level,const FString & Message)
```

AST · строки 488–494

```
490 Если (SessionServices)
492   Вызывает SessionServices->PostLog(Facility::EFacility::VideoDecoder, Level, Message)
```

<a id="sym-441038"></a>

## Electra::FVideoDecoderImpl::HandleApplicationHasEnteredForeground

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 496 · function

```
void Electra::FVideoDecoderImpl::HandleApplicationHasEnteredForeground()
```

AST · строки 496–503

```
498 Объявляет — int32 Count = FPlatformAtomics::InterlockedDecrement(&ApplicationSuspendCount);
499 Если (Count == 0)
501   Вызывает ApplicationRunningSignal.Signal()
```

<a id="sym-441039"></a>

## Electra::FVideoDecoderImpl::HandleApplicationWillEnterBackground

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 505 · function

```
void Electra::FVideoDecoderImpl::HandleApplicationWillEnterBackground()
```

AST · строки 505–512

```
507 Объявляет — int32 Count = FPlatformAtomics::InterlockedIncrement(&ApplicationSuspendCount);
508 Если (Count == 1)
510   Вызывает ApplicationRunningSignal.Reset()
```

<a id="sym-441040"></a>

## Electra::FVideoDecoderImpl::InternalDecoderCreate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 514 · function

```
bool Electra::FVideoDecoderImpl::InternalDecoderCreate()
```

AST · строки 514–569

```
516 Вызывает InternalDecoderDestroy()
518 Если (!DecoderFactory.IsValid())
520   Возвращает PostError(-2, TEXT("No decoder factory found to create an video decoder"), ERRCODE_VIDEO_INTERNAL_COULD_NOT_CREATE_DECODER)
524 Объявляет — TMap<FString, FVariant> PlatformSpecificCfg(DecoderFactoryAddtlCfg);
525 Записывает в DecoderPlatformResource значение FElectraDecodersPlatformResources::CreatePlatformVideoResource(this, PlatformSpecificCfg)
528 Объявляет — TMap<FString, FVariant> DecoderCreateCfg(DecoderFactoryAddtlCfg);
529 Вызывает InitialAdditionalOptions.ConvertKeysStartingWithTo(DecoderCreateCfg, TEXT("output_texturepool_id"), FString())
531 Записывает в DecoderInstance значение DecoderFactory->CreateDecoder(InitialCodecTypeFormat, DecoderCreateCfg)
532 Если (!DecoderInstance.IsValid() || DecoderInstance->GetError().IsSet())
534   Вызывает InternalDecoderDestroy()
535   Возвращает PostError(-2, TEXT("Failed to create video decoder"), ERRCODE_VIDEO_INTERNAL_COULD_NOT_CREATE_DECODER)
537 Если (DecoderInstance->GetType() != IElectraDecoder::EType::Video)
539   Вызывает InternalDecoderDestroy()
540   Возвращает PostError(-2, TEXT("Created decoder is not a video decoder!"), ERRCODE_VIDEO_INTERNAL_COULD_NOT_CREATE_DECODER)
543 Объявляет — TMap<FString, FVariant> Features;
544 Вызывает DecoderInstance->GetFeatures(Features)
545 Записывает в bIsAdaptiveDecoder значение ElectraDecodersUtil::GetVariantValueSafeI64(Features, IElectraDecoderFeature::IsAdaptive, 0) != 0
546 Записывает в bSupportsDroppingOutput значение ElectraDecodersUtil::GetVariantValueSafeI64(Features, IElectraDecoderFeature::SupportsDroppingOutput, 0) != 0
547 Записывает в bNeedsReplayData значение ElectraDecodersUtil::GetVariantValueSafeI64(Features, IElectraDecoderFeature::NeedReplayDataOnDecoderLoss, 0) != 0
549 Если (!bNeedsReplayData)
551   Вызывает ReplayAccessUnits.Empty()
552   Вызывает ReplayingAccessUnits.Empty()
554 Записывает в bMustBeSuspendedInBackground значение MustSuspendDecodersInBackground(ElectraDecodersUtil::GetVariantValueSafeI64(Features, IElectraDecoderFeature::MustBeSuspendedInBackground, 0) != 0)
555 Если (bMustBeSuspendedInBackground)
557   Записывает в FGBGHandlers значение MakeSharedTS<FFGBGNotificationHandlers>()
558   Записывает в FGBGHandlers->WillEnterBackground значение [this]() { HandleApplicationWillEnterBackground(); }
559   Записывает в FGBGHandlers->HasEnteredForeground значение [this]() { HandleApplicationHasEnteredForeground(); }
560   Если (AddBGFGNotificationHandler(FGBGHandlers))
562     Вызывает HandleApplicationWillEnterBackground()
567 Записывает в DecoderBitstreamProcessor значение DecoderInstance->CreateBitstreamProcessor()
568 Возвращает true
```

<a id="sym-441041"></a>

## Electra::FVideoDecoderImpl::InternalDecoderCreate::__anon1734b6810102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 558 · function

```
Electra::FVideoDecoderImpl::InternalDecoderCreate::__anon1734b6810102()
```

Лямбда AST · строки 558–558

```
558 Захват лямбды — [this]
558 Вызывает HandleApplicationWillEnterBackground()
```

<a id="sym-441042"></a>

## Electra::FVideoDecoderImpl::InternalDecoderCreate::__anon1734b6810202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 559 · function

```
Electra::FVideoDecoderImpl::InternalDecoderCreate::__anon1734b6810202()
```

Лямбда AST · строки 559–559

```
559 Захват лямбды — [this]
559 Вызывает HandleApplicationHasEnteredForeground()
```

<a id="sym-441043"></a>

## Electra::FVideoDecoderImpl::InternalDecoderDestroy

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 571 · function

```
void Electra::FVideoDecoderImpl::InternalDecoderDestroy()
```

AST · строки 571–599

```
573 Если (FGBGHandlers.IsValid())
575   Вызывает RemoveBGFGNotificationHandler(FGBGHandlers)
576   Вызывает FGBGHandlers.Reset()
578 Если (DecoderBitstreamProcessor.IsValid())
580   Вызывает DecoderBitstreamProcessor->Clear()
581   Вызывает DecoderBitstreamProcessor.Reset()
583 Если (DecoderInstance.IsValid())
585   Вызывает DecoderInstance->Close()
586   Вызывает DecoderInstance.Reset()
588 Если (DecoderPlatformResource)
590   Вызывает FElectraDecodersPlatformResources::ReleasePlatformVideoResource(this, DecoderPlatformResource)
591   Записывает в DecoderPlatformResource значение nullptr
593 Записывает в bIsAdaptiveDecoder значение false
594 Записывает в bSupportsDroppingOutput значение false
595 Записывает в bNeedsReplayData значение true
596 Вызывает CurrentActiveCSD.Empty()
597 Вызывает CurrentColorimetry.Reset()
598 Вызывает CurrentHDR.Reset()
```

<a id="sym-441044"></a>

## Electra::FVideoDecoderImpl::ReturnUnusedOutputBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 601 · function

```
void Electra::FVideoDecoderImpl::ReturnUnusedOutputBuffer()
```

AST · строки 601–608

```
603 Если (CurrentOutputBuffer && OutputHandler)
605   Вызывает OutputHandler->ReturnOutputSample(CurrentOutputBuffer, FOutputHandlerVideo::EReturnSampleType::DontSendToQueue)
606   Вызывает CurrentOutputBuffer.Reset()
```

<a id="sym-441045"></a>

## Electra::FVideoDecoderImpl::PrepareAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 610 · function

```
FVideoDecoderImpl::EAUChangeFlags Electra::FVideoDecoderImpl::PrepareAU(TSharedPtrTS<FDecoderInput> AU)
```

AST · строки 610–708

```
612 Объявляет — EAUChangeFlags NewAUFlags = EAUChangeFlags::None;
613 Если (!AU->bHasBeenPrepared)
615   Записывает в AU->bHasBeenPrepared значение true
618   Объявляет — FTimeValue StartTime = AU->AccessUnit->PTS;
619   Объявляет — FTimeValue EndTime = AU->AccessUnit->PTS + AU->AccessUnit->Duration;
620   Записывает в AU->PTS значение StartTime.GetAsHNS()
621   Если (AU->AccessUnit->EarliestPTS.IsValid())
624     Если (EndTime <= AU->AccessUnit->EarliestPTS)
626       Вызывает StartTime.SetToInvalid()
627       Записывает в AU->bMaySkipDecoding значение true
629     Иначе
629       Если (StartTime < AU->AccessUnit->EarliestPTS)
631         Записывает в StartTime значение AU->AccessUnit->EarliestPTS
634   Если (StartTime.IsValid() && AU->AccessUnit->LatestPTS.IsValid())
637     Если (StartTime >= AU->AccessUnit->LatestPTS)
639       Вызывает StartTime.SetToInvalid()
641       Если (AU->AccessUnit->DTS.IsValid() && AU->AccessUnit->DTS >= AU->AccessUnit->LatestPTS)
643         Записывает в AU->bMaySkipDecoding значение true
646     Иначе
646       Если (EndTime >= AU->AccessUnit->LatestPTS)
648         Записывает в EndTime значение AU->AccessUnit->LatestPTS
651   Записывает в AU->AdjustedPTS значение StartTime
652   Записывает в AU->AdjustedDuration значение EndTime - StartTime
653   Если (AU->AdjustedDuration <= FTimeValue::GetZero())
655     Вызывает AU->AdjustedPTS.SetToInvalid()
659   Если (AU->AccessUnit->AUCodecData.IsValid())
661     Вызывает AU->CSDOptions.Emplace(TEXT("csd"), FVariant(CurrentAccessUnit->AccessUnit->AUCodecData->CodecSpecificData))
662     Вызывает AU->CSDOptions.Emplace(TEXT("dcr"), FVariant(CurrentAccessUnit->AccessUnit->AUCodecData->RawCSD))
664   Иначе
666     Записывает в AU->CSDOptions значение CurrentActiveCSD
669   Если (AU->AccessUnit->DynamicSidebandData.IsValid())
671     Перебор — for(auto& dynsbIt : *AU->AccessUnit->DynamicSidebandData)
673       Вызывает AU->CSDOptions.Emplace(dynsbIt.Key.ToString(), FVariant(dynsbIt.Value))
678   Записывает в AU->DecAU.DTS значение AU->AccessUnit->DTS.GetAsTimespan()
679   Записывает в AU->DecAU.PTS значение AU->AccessUnit->PTS.GetAsTimespan()
680   Записывает в AU->DecAU.Duration значение AU->AccessUnit->Duration.GetAsTimespan()
681   Записывает в AU->DecAU.UserValue значение AU->PTS
682   Обновляет AU->DecAU.Flags операцией |= с AU->AccessUnit->bIsSyncSample ? EElectraDecoderFlags::IsSyncSample : EElectraDecoderFlags::None
685   Записывает в AU->DecAU.Data значение AU->AccessUnit->AUData
686   Записывает в AU->DecAU.DataSize значение AU->AccessUnit->AUSize
688   Объявляет — IElectraDecoderBitstreamProcessor::EProcessResult BSResult = DecoderBitstreamProcessor->ProcessInputForDecoding(AU->BSI, AU->DecAU, AU->CSDOptions);
689   Если (BSResult == IElectraDecoderBitstreamProcessor::EProcessResult::Error)
691     Вызывает PostError(-2, DecoderBitstreamProcessor->GetLastError(), ERRCODE_VIDEO_INTERNAL_FAILED_TO_PARSE_BITSTREAM)
692     Возвращает NewAUFlags
694   Иначе
694     Если (BSResult == IElectraDecoderBitstreamProcessor::EProcessResult::CSDChanged)
696       Записывает в CurrentActiveCSD значение AU->CSDOptions
697       Обновляет NewAUFlags операцией |= с EAUChangeFlags::CSDChanged
700   Если (bSupportsDroppingOutput && !AU->AdjustedPTS.IsValid())
702     Обновляет NumInitialSkippedFrames операцией += с bIsStartOfSequence ? 1 : 0
703     Обновляет NumInitialSkippedDecodingFrames операцией += с (AU->DecAU.Flags & EElectraDecoderFlags::IsDiscardable) == EElectraDecoderFlags::IsDiscardable ? 1 : 0
704     Обновляет AU->DecAU.Flags операцией |= с EElectraDecoderFlags::DoNotOutput
707 Возвращает NewAUFlags
```

<a id="sym-441046"></a>

## Electra::FVideoDecoderImpl::GetAndPrepareInputAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 710 · function

```
FVideoDecoderImpl::EAUChangeFlags Electra::FVideoDecoderImpl::GetAndPrepareInputAU()
```

AST · строки 710–799

```
712 Объявляет — EAUChangeFlags NewAUFlags = EAUChangeFlags::None;
715 Если (bDrainForCodecChange)
717   Возвращает EAUChangeFlags::CodecChange
721 Если (CurrentDecodingState == EDecodingState::Draining)
723   Возвращает NewAUFlags
727 Если (!CurrentAccessUnit.IsValid())
730   Если (InputBufferListener && NextAccessUnits.IsEmpty())
732     Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_VideoDecode)
733     Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, VideoDecode)
734     Объявляет — IAccessUnitBufferListener::FBufferStats stats;
735     Записывает в stats.bEODSignaled значение NextAccessUnits.GetEOD()
736     Записывает в stats.bEODReached значение NextAccessUnits.ReachedEOD()
737     Вызывает ListenerMutex.Lock()
738     Если (InputBufferListener)
740       Вызывает InputBufferListener->DecoderInputNeeded(stats)
742     Вызывает ListenerMutex.Unlock()
746   Если (NextAccessUnits.Wait(500))
748     Вызывает NextAccessUnits.Dequeue(CurrentAccessUnit)
749     Если (CurrentAccessUnit.IsValid())
751       Записывает в NewAUFlags значение PrepareAU(CurrentAccessUnit)
753       Если (CurrentAccessUnit->AccessUnit->bTrackChangeDiscontinuity || (!bInDummyDecodeMode && CurrentAccessUnit->AccessUnit->bIsDummyData) || (CurrentSequenceIndex.IsSet() && CurrentSequenceIndex.GetValue() != CurrentAccessUnit->AccessUnit->PTS.GetSequenceIndex()))
757         Обновляет NewAUFlags операцией |= с EAUChangeFlags::Discontinuity
759       Иначе
759         Если (DecoderConfig::bCheckForDTSTimejump && NextExpectedDTSHNS.IsSet() && NextExpectedDTSHNS.GetValue() > CurrentAccessUnit->AccessUnit->DTS.GetAsHNS() + DecoderConfig::BackwardsTimejumpThresholdHNS)
761           Если (DecoderConfig::bDrainDecoderOnDetectedBackwardsTimejump)
763             Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Video timestamp jumped back unexpectedly by %.4fs. Draining the decoder before continuing."), (NextExpectedDTSHNS.GetValue() - CurrentAccessUnit->AccessUnit->DTS.GetAsHNS()) / 10000000.0))
764             Обновляет NewAUFlags операцией |= с EAUChangeFlags::Discontinuity
766           Иначе
768             Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Video timestamp jumped back unexpectedly by %.4fs."), (NextExpectedDTSHNS.GetValue() - CurrentAccessUnit->AccessUnit->DTS.GetAsHNS()) / 10000000.0))
771         Иначе
771           Если (DecoderConfig::bCheckForDTSTimejump && NextExpectedDTSHNS.IsSet() && NextExpectedDTSHNS.GetValue() < CurrentAccessUnit->AccessUnit->DTS.GetAsHNS() - DecoderConfig::ForwardTimejumpThresholdHNS)
773             Вызывает LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Video timestamp jumped forward unexpectedly by %.4fs."), (CurrentAccessUnit->AccessUnit->DTS.GetAsHNS() - NextExpectedDTSHNS.GetValue()) / 10000000.0))
775       Записывает в CurrentSequenceIndex значение CurrentAccessUnit->AccessUnit->PTS.GetSequenceIndex()
776       Записывает в NextExpectedDTSHNS значение (CurrentAccessUnit->AccessUnit->DTS + CurrentAccessUnit->AccessUnit->Duration).GetAsHNS()
779       Если (bIsFirstAccessUnit)
781         Записывает в bIsFirstAccessUnit значение false
782         Записывает в NewAUFlags значение EAUChangeFlags::None
786       Если ((CurrentAccessUnit->DecAU.Flags & EElectraDecoderFlags::IsSyncSample) != EElectraDecoderFlags::None)
788         Вызывает ReplayAccessUnits.Empty()
791       Если (bNeedsReplayData && !CurrentAccessUnit->AccessUnit->bIsDummyData && (CurrentAccessUnit->DecAU.Flags & EElectraDecoderFlags::IsDiscardable) == EElectraDecoderFlags::None)
793         Вызывает ReplayAccessUnits.Enqueue(CurrentAccessUnit)
798 Возвращает NewAUFlags
```

<a id="sym-441047"></a>

## Electra::FVideoDecoderImpl::IsCompatibleWith

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 801 · function

```
IElectraDecoder::ECSDCompatibility Electra::FVideoDecoderImpl::IsCompatibleWith()
```

AST · строки 801–815

```
803 Объявляет — IElectraDecoder::ECSDCompatibility Compatibility = IElectraDecoder::ECSDCompatibility::Compatible;
804 Если (DecoderInstance.IsValid() && CurrentAccessUnit.IsValid())
806   Объявляет — TMap<FString, FVariant> CSDOptions;
807   Если (CurrentAccessUnit->AccessUnit->AUCodecData.IsValid())
809     Вызывает CSDOptions.Emplace(TEXT("csd"), FVariant(CurrentAccessUnit->AccessUnit->AUCodecData->CodecSpecificData))
810     Вызывает CSDOptions.Emplace(TEXT("dcr"), FVariant(CurrentAccessUnit->AccessUnit->AUCodecData->RawCSD))
811     Записывает в Compatibility значение DecoderInstance->IsCompatibleWith(CSDOptions)
814 Возвращает Compatibility
```

<a id="sym-441048"></a>

## Electra::FVideoDecoderImpl::HandleOutput

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 817 · function

```
IElectraDecoder::EOutputStatus Electra::FVideoDecoderImpl::HandleOutput()
```

AST с фрагментами · строки 817–1047

```
819 Объявляет — IElectraDecoder::EOutputStatus OutputStatus = IElectraDecoder::EOutputStatus::Available;
820 Если (DecoderInstance.IsValid())
823   Цикл с условием — while(!TerminateThreadSignal.IsSignaled() && !FlushDecoderSignal.IsSignaled() && (CurrentDecoderOutput.IsValid() || ((OutputStatus = DecoderInstance->HaveOutput()) == IElectraDecoder::EOutputStatus::Available)))
826     Если (CheckBackgrounding())
828       Переходит к следующей итерации — continue;
832     Если (!CanReceiveOutputFrame())
834       Вызывает NotifyReadyBufferListener(false)
835       Возвращает IElectraDecoder::EOutputStatus::TryAgainLater
839     Если (!CurrentDecoderOutput.IsValid())
841       Записывает в CurrentDecoderOutput значение StaticCastSharedPtr<IElectraDecoderVideoOutput>(DecoderInstance->GetOutput())
844     Если (!CurrentDecoderOutput.IsValid())
846       Выходит из ближайшего цикла или switch — break;
849     Если (CurrentDecoderOutput->GetType() != IElectraDecoderOutput::EType::Video)
851       Вызывает PostError(0, TEXT("Could not get decoded output due to decoded format being unsupported"), ERRCODE_VIDEO_INTERNAL_UNSUPPORTED_OUTPUT_FORMAT)
852       Возвращает IElectraDecoder::EOutputStatus::Error
856     Если (!CurrentOutputBuffer && OutputHandler)
858       Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_VideoConvertOutput)
859       Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, VideoConvertOutput)
860       Объявляет — IOutputHandlerBase::EBufferResult bufResult = OutputHandler->ObtainOutputSample(CurrentOutputBuffer);
861       Если (bufResult != IOutputHandlerBase::EBufferResult::Ok && bufResult != IOutputHandlerBase::EBufferResult::NoBuffer)
863         Вызывает PostError(0, TEXT("Failed to acquire sample buffer"), ERRCODE_VIDEO_INTERNAL_COULD_NOT_GET_SAMPLE_BUFFER)
864         Возвращает IElectraDecoder::EOutputStatus::Error
868     Если (!CurrentOutputBuffer)
870       Вызывает NotifyReadyBufferListener(false)
871       Возвращает IElectraDecoder::EOutputStatus::TryAgainLater
875     Объявляет — bool bUseOutput = CurrentDecoderOutput->GetOutputType() == IElectraDecoderVideoOutput::EOutputType::Output;
876     Если (bUseOutput)
878       Вызывает NotifyReadyBufferListener(true)
880     Если (1)
882       Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_VideoConvertOutput)
883       Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, VideoConvertOutput)
886       Объявляет — TSharedPtrTS<FDecoderInput> MatchingInput;
887       Если (InDecoderInput.Num())
890         Если (InDecoderInput[0]->PTS == CurrentDecoderOutput->GetUserValue())
892           Записывает в MatchingInput значение InDecoderInput[0]
893           Вызывает InDecoderInput.RemoveAt(0)
895         Иначе
909           Цикл — for(int32 i=0; i<InDecoderInput.Num(); ++i)
911             Если (InDecoderInput[i]->PTS == CurrentDecoderOutput->GetUserValue())
913               Записывает в MatchingInput значение InDecoderInput[i]
914               Вызывает InDecoderInput.RemoveAt(i)
915               Выходит из ближайшего цикла или switch — break;
917             Иначе
917               Если (InDecoderInput[i]->PTS + DecoderConfig::RemovalOfOldDecoderInputThresholdHNS < (int64)CurrentDecoderOutput->GetUserValue())
919                 Вызывает InDecoderInput.RemoveAt(i)
920                 Операция — --i
925       Если (!MatchingInput.IsValid())
927         Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_VIDEO_INTERNAL_FAILED_TO_CONVERT_OUTPUT)
928         Возвращает IElectraDecoder::EOutputStatus::Error
931       Записывает в bUseOutput значение bUseOutput ? MatchingInput->AdjustedPTS.IsValid() : false
932       Если (bUseOutput)
935         Объявляет — TSharedPtr<FParamDict, ESPMode::ThreadSafe> BufferProperties(new FParamDict);
936         Вызывает BufferProperties->Set(OutputHandlerOptionKeys::PTS, FVariantValue(MatchingInput->AdjustedPTS))
937         Вызывает BufferProperties->Set(OutputHandlerOptionKeys::Duration, FVariantValue(MatchingInput->AdjustedDuration))
940         Если (DecoderBitstreamProcessor.IsValid())
942           Объявляет — TMap<FString, FVariant> BSIProperties;
943           Вызывает DecoderBitstreamProcessor->SetPropertiesOnOutput(BSIProperties, MatchingInput->BSI)
944           Если (BSIProperties.Num())
947             Объявляет — TArray<uint8> CommonColorimetry(ElectraDecodersUtil::GetVariantValueUInt8Array(BSIProperties, IElectraDecoderBitstreamProcessorInfo::CommonColorimetry));
948             Если (CommonColorimetry.Num() == sizeof(ElectraDecodersUtil::MPEG::FCommonColorimetry))
950               Объявляет — const ElectraDecodersUtil::MPEG::FCommonColorimetry& Colorimetry(*reinterpret_cast<const ElectraDecodersUtil::MPEG::FCommonColorimetry*>(CommonColorimetry.GetData()));
951               Если (!CurrentColorimetry.IsSet())
953                 Записывает в CurrentColorimetry значение Electra::MPEG::FColorimetryHelper()
955               Вызывает CurrentColorimetry.GetValue().Update(Colorimetry.colour_primaries, Colorimetry.transfer_characteristics, Colorimetry.matrix_coeffs, Colorimetry.video_full_range_flag, Colorimetry.video_format)
959             Объявляет — TArray<uint8> Mdcv(ElectraDecodersUtil::GetVariantValueUInt8Array(BSIProperties, IElectraDecoderBitstreamProcessorInfo::SeiMasteringDisplayColorVolume));
960             Если (Mdcv.Num() == sizeof(ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume))
962               Если (!CurrentHDR.IsSet())
964                 Записывает в CurrentHDR значение Electra::MPEG::FHDRHelper()
966               Вызывает CurrentHDR.GetValue().UpdateWith(*reinterpret_cast<const ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume*>(Mdcv.GetData()))
968             Объявляет — TArray<uint8> Clli(ElectraDecodersUtil::GetVariantValueUInt8Array(BSIProperties, IElectraDecoderBitstreamProcessorInfo::SeiContentLightLeveInfo));
969             Если (Clli.Num() == sizeof(ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info))
971               Если (!CurrentHDR.IsSet())
973                 Записывает в CurrentHDR значение Electra::MPEG::FHDRHelper()
975               Вызывает CurrentHDR.GetValue().UpdateWith(*reinterpret_cast<const ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info*>(Clli.GetData()))
977             Объявляет — TArray<uint8> Altc(ElectraDecodersUtil::GetVariantValueUInt8Array(BSIProperties, IElectraDecoderBitstreamProcessorInfo::SeiAlternateTransferCharacteristics));
978             Если (Altc.Num() == sizeof(ElectraDecodersUtil::MPEG::FSEIalternative_transfer_characteristics))
980               Если (!CurrentHDR.IsSet())
982                 Записывает в CurrentHDR значение Electra::MPEG::FHDRHelper()
984               Вызывает CurrentHDR.GetValue().UpdateWith(*reinterpret_cast<const ElectraDecodersUtil::MPEG::FSEIalternative_transfer_characteristics*>(Altc.GetData()))
988             Объявляет — TArray<uint8> PicTiming(ElectraDecodersUtil::GetVariantValueUInt8Array(BSIProperties, IElectraDecoderBitstreamProcessorInfo::CommonPictureTiming));
989             Если (PicTiming.Num() == sizeof(ElectraDecodersUtil::MPEG::FCommonPictureTiming))
991               Объявляет — TSharedPtr<MPEG::FVideoDecoderTimecode, ESPMode::ThreadSafe> NewTimecode = MakeShared<MPEG::FVideoDecoderTimecode, ESPMode::ThreadSafe>();
992               Вызывает NewTimecode->UpdateWith(*reinterpret_cast<const ElectraDecodersUtil::MPEG::FCommonPictureTiming*>(PicTiming.GetData()))
993               Вызывает BufferProperties->Set(IDecoderOutputOptionNames::Timecode, FVariantValue(NewTimecode))
998           Если (CurrentColorimetry.IsSet())
1000             Вызывает CurrentColorimetry.GetValue().UpdateParamDict(*BufferProperties)
1002             Если (CurrentHDR.IsSet())
1004               Вызывает CurrentHDR.GetValue().SetHDRType(CurrentDecoderOutput->GetNumberOfBits(), CurrentColorimetry.GetValue())
1005               Вызывает CurrentHDR.GetValue().UpdateParamDict(*BufferProperties)
1010         Объявляет — FString DecoderOutputErrorMsg;
1011         Если (!FElectraDecodersPlatformResources::SetupOutputTextureSample(DecoderOutputErrorMsg, CurrentOutputBuffer, CurrentDecoderOutput, BufferProperties, DecoderPlatformResource))
1013           Если (DecoderOutputErrorMsg.IsEmpty())
1015             Вызывает PostError(0, TEXT("Failed to set up the decoder output!"), ERRCODE_VIDEO_INTERNAL_FAILED_TO_CONVERT_OUTPUT)
1017           Иначе
1019             Вызывает PostError(0, FString::Printf(TEXT("Failed to set up the decoder output (%s)!"), *DecoderOutputErrorMsg), ERRCODE_VIDEO_INTERNAL_FAILED_TO_CONVERT_OUTPUT)
1021           Возвращает IElectraDecoder::EOutputStatus::Error
1024         Вызывает OutputHandler->ReturnOutputSample(CurrentOutputBuffer, bUseOutput ? FOutputHandlerVideo::EReturnSampleType::SendToQueue : FOutputHandlerVideo::EReturnSampleType::DontSendToQueue)
1025         Вызывает CurrentOutputBuffer.Reset()
1027         Если (bIsStartOfSequence && NumInitialSkippedFrames)
1029           Вызывает UE_LOGF(LogElectraPlayer, Verbose, "Frame accurate seek skipped %d leading frames of which %d had to be decoded", NumInitialSkippedFrames, NumInitialSkippedFrames-NumInitialSkippedDecodingFrames)
1030           Записывает в bIsStartOfSequence значение false
1033       Вызывает CurrentDecoderOutput.Reset()
1037 Иначе
1037   Если (CurrentDecodingState == EDecodingState::Draining)
1039     Записывает в OutputStatus значение IElectraDecoder::EOutputStatus::EndOfData
1042 Если (OutputStatus == IElectraDecoder::EOutputStatus::Error)
1044   Вызывает PostError(DecoderInstance->GetError())
1046 Возвращает OutputStatus
```

<a id="sym-441049"></a>

## Electra::FVideoDecoderImpl::HandleDecoding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 1049 · function

```
FVideoDecoderImpl::ENextDecodingState Electra::FVideoDecoderImpl::HandleDecoding()
```

AST · строки 1049–1164

```
1051 Записывает в bDrainAfterDecode значение false
1052 Если (CurrentAccessUnit.IsValid())
1056   Если ((CurrentAccessUnit->DecAU.Flags & EElectraDecoderFlags::IsDiscardable) != EElectraDecoderFlags::None && CurrentAccessUnit->bMaySkipDecoding)
1060     Записывает в bDrainAfterDecode значение CurrentAccessUnit->AccessUnit->bIsLastInPeriod && !bInDummyDecodeMode
1061     Вызывает CurrentAccessUnit.Reset()
1062     Обновляет NumInitialSkippedFrames операцией += с bIsStartOfSequence ? 1 : 0
1063     Обновляет NumInitialSkippedDecodingFrames операцией += с bIsStartOfSequence ? 1 : 0
1064     Возвращает ENextDecodingState::NormalDecoding
1067   Если ((bInDummyDecodeMode = CurrentAccessUnit->AccessUnit->bIsDummyData) == true)
1069     Вызывает ReplayAccessUnits.Empty()
1070     Вызывает ReplayingAccessUnits.Empty()
1071     Вызывает ReplayAccessUnit.Reset()
1072     Объявляет — bool bOk = HandleDummyDecoding();
1073     Вызывает CurrentAccessUnit.Reset()
1074     Возвращает bOk ? ENextDecodingState::NormalDecoding : ENextDecodingState::Error
1077   Если (DecoderInstance.IsValid())
1079     Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_VideoDecode)
1080     Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, VideoDecode)
1083     Если (bWaitForSyncSample && (CurrentAccessUnit->DecAU.Flags & EElectraDecoderFlags::IsSyncSample) == EElectraDecoderFlags::None)
1085       Если (!bWarnedMissingSyncSample)
1087         Записывает в bWarnedMissingSyncSample значение true
1088         Вызывает UE_LOGF(LogElectraPlayer, Warning, "Expected a video sync sample at PTS %lld, but did not get one. The stream may be packaged incorrectly. Dropping frames until one arrives, which may take a while. Please wait!", (long long int)CurrentAccessUnit->DecAU.PTS.GetTicks())
1090       Записывает в bDrainAfterDecode значение CurrentAccessUnit->AccessUnit->bIsLastInPeriod
1091       Вызывает CurrentAccessUnit.Reset()
1095       Вызывает NotifyReadyBufferListener(false)
1096       Возвращает ENextDecodingState::NormalDecoding
1099     Объявляет — IElectraDecoder::EDecoderError DecErr = DecoderInstance->DecodeAccessUnit(CurrentAccessUnit->DecAU, CurrentAccessUnit->CSDOptions);
1100     Если (DecErr == IElectraDecoder::EDecoderError::None)
1102       Если ((CurrentAccessUnit->DecAU.Flags & EElectraDecoderFlags::DoNotOutput) == EElectraDecoderFlags::None)
1104         Вызывает InDecoderInput.Emplace(CurrentAccessUnit)
1105         Вызывает InDecoderInput.StableSort([](const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& a, const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& b) { return a->PTS < b->PTS; })
1110       Иначе
1112         Записывает в MinLoopSleepTimeMsec значение 0
1117       Записывает в bDrainAfterDecode значение CurrentAccessUnit->AccessUnit->bIsLastInPeriod
1118       Вызывает CurrentAccessUnit.Reset()
1120       Записывает в bIsDecoderClean значение false
1122       Записывает в bWaitForSyncSample значение false
1124     Иначе
1124       Если (DecErr == IElectraDecoder::EDecoderError::NoBuffer || DecErr == IElectraDecoder::EDecoderError::EndOfData)
1127         Возвращает ENextDecodingState::NormalDecoding
1129       Иначе
1129         Если (DecErr == IElectraDecoder::EDecoderError::LostDecoder)
1138           Вызывает ReplayingAccessUnits.Empty()
1140           Объявляет — int32 NumReplayAUs = ReplayAccessUnits.Num();
1141           Цикл — for(int32 i=0; i<NumReplayAUs; ++i)
1144             Объявляет — TSharedPtrTS<FDecoderInput> AU;
1145             Вызывает ReplayAccessUnits.Dequeue(AU)
1147             Вызывает ReplayAccessUnits.Enqueue(AU)
1149             Если (AU != CurrentAccessUnit)
1151               Вызывает ReplayingAccessUnits.Enqueue(AU)
1154           Возвращает ReplayingAccessUnits.Num() ? ENextDecodingState::ReplayDecoding : ENextDecodingState::NormalDecoding
1156         Иначе
1158           Вызывает PostError(DecoderInstance->GetError())
1159           Возвращает ENextDecodingState::Error
1163 Возвращает ENextDecodingState::NormalDecoding
```

<a id="sym-441050"></a>

## Electra::FVideoDecoderImpl::HandleDecoding::__anon1734b6810302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 1106 · function

```
Electra::FVideoDecoderImpl::HandleDecoding::__anon1734b6810302(const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& a, const TSharedPtr<FDecoderInput, ESPMode::ThreadSafe>& b)
```

Лямбда AST · строки 1106–1108

```
1105 Захват лямбды — []
1107 Возвращает a->PTS < b->PTS
```

<a id="sym-441051"></a>

## Electra::FVideoDecoderImpl::HandleReplaying

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 1167 · function

```
FVideoDecoderImpl::ENextDecodingState Electra::FVideoDecoderImpl::HandleReplaying()
```

AST · строки 1167–1233

```
1169 Объявляет — ENextDecodingState NextState = ENextDecodingState::ReplayDecoding;
1171 Если (!ReplayAccessUnit.IsValid())
1173   Если (!ReplayingAccessUnits.Dequeue(ReplayAccessUnit))
1175     Возвращает ENextDecodingState::NormalDecoding
1178 Объявляет — bool bIsLastReplayAU = ReplayingAccessUnits.IsEmpty();
1180 Если (DecoderInstance.IsValid())
1183   Обновляет ReplayAccessUnit->DecAU.Flags операцией |= с EElectraDecoderFlags::IsReplaySample | (bIsLastReplayAU ? EElectraDecoderFlags::IsLastReplaySample : EElectraDecoderFlags::None)
1184   Объявляет — IElectraDecoder::EDecoderError DecErr = DecoderInstance->DecodeAccessUnit(ReplayAccessUnit->DecAU, ReplayAccessUnit->CSDOptions);
1186   Обновляет ReplayAccessUnit->DecAU.Flags операцией &= с ~(EElectraDecoderFlags::IsReplaySample | EElectraDecoderFlags::IsLastReplaySample)
1188   Если (DecErr == IElectraDecoder::EDecoderError::None)
1191     Вызывает ReplayAccessUnit.Reset()
1192     Если (bIsLastReplayAU)
1194       Записывает в NextState значение ENextDecodingState::NormalDecoding
1197     Записывает в bIsDecoderClean значение false
1199   Иначе
1199     Если (DecErr == IElectraDecoder::EDecoderError::NoBuffer)
1202       Возвращает NextState
1204     Иначе
1204       Если (DecErr == IElectraDecoder::EDecoderError::LostDecoder)
1207         Вызывает ReplayAccessUnit.Reset()
1208         Вызывает ReplayingAccessUnits.Empty()
1210         Объявляет — int32 NumReplayAUs = ReplayAccessUnits.Num();
1211         Цикл — for(int32 i=0; i<NumReplayAUs; ++i)
1214           Объявляет — TSharedPtrTS<FDecoderInput> AU;
1215           Вызывает ReplayAccessUnits.Dequeue(AU)
1217           Вызывает ReplayAccessUnits.Enqueue(AU)
1219           Если (AU != CurrentAccessUnit)
1221             Вызывает ReplayingAccessUnits.Enqueue(AU)
1224         Возвращает NextState
1226       Иначе
1228         Вызывает PostError(DecoderInstance->GetError())
1229         Возвращает ENextDecodingState::Error
1232 Возвращает NextState
```

<a id="sym-441052"></a>

## Electra::FVideoDecoderImpl::HandleDummyDecoding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 1236 · function

```
bool Electra::FVideoDecoderImpl::HandleDummyDecoding()
```

AST · строки 1236–1292

```
1238 Вызывает check(CurrentAccessUnit.IsValid())
1241 Цикл с условием — while(!TerminateThreadSignal.IsSignaled() && !FlushDecoderSignal.IsSignaled())
1244   Если (!CanReceiveOutputFrame())
1246     Вызывает NotifyReadyBufferListener(false)
1247     Вызывает FMediaRunnable::SleepMilliseconds(5)
1248     Переходит к следующей итерации — continue;
1252   Если (!CurrentOutputBuffer && OutputHandler)
1254     Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_VideoConvertOutput)
1255     Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, VideoConvertOutput)
1256     Объявляет — IOutputHandlerBase::EBufferResult bufResult = OutputHandler->ObtainOutputSample(CurrentOutputBuffer);
1257     Если (bufResult != IOutputHandlerBase::EBufferResult::Ok && bufResult != IOutputHandlerBase::EBufferResult::NoBuffer)
1259       Возвращает PostError(0, TEXT("Failed to acquire sample buffer"), ERRCODE_VIDEO_INTERNAL_COULD_NOT_GET_SAMPLE_BUFFER)
1263   Если (!CurrentOutputBuffer)
1265     Вызывает NotifyReadyBufferListener(false)
1266     Вызывает FMediaRunnable::SleepMilliseconds(5)
1267     Переходит к следующей итерации — continue;
1270   Вызывает NotifyReadyBufferListener(true)
1272   Вызывает CurrentOutputBuffer->SetTime(FMediaTimeStamp(CurrentAccessUnit->AdjustedPTS.GetAsTimespan(), CurrentAccessUnit->AdjustedPTS.GetSequenceIndex()))
1273   Вызывает CurrentOutputBuffer->SetDuration(CurrentAccessUnit->AdjustedDuration.GetAsTimespan())
1274   Вызывает OutputHandler->ReturnOutputSample(CurrentOutputBuffer, FOutputHandlerVideo::EReturnSampleType::DummySample)
1275   Вызывает CurrentOutputBuffer.Reset()
1288   Записывает в MinLoopSleepTimeMsec значение CurrentAccessUnit->AdjustedDuration.GetAsMilliseconds() - 1
1289   Возвращает true
1291 Возвращает true
```

<a id="sym-441053"></a>

## Electra::FVideoDecoderImpl::StartDraining

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 1295 · function

```
void Electra::FVideoDecoderImpl::StartDraining(EDecodingState InNextStateAfterDraining)
```

AST · строки 1295–1315

```
1297 Если (CurrentDecodingState == EDecodingState::NormalDecoding)
1301   Если (!bIsDecoderClean && DecoderInstance.IsValid())
1303     Объявляет — IElectraDecoder::EDecoderError DecErr = DecoderInstance->SendEndOfData();
1304     Если (DecErr != IElectraDecoder::EDecoderError::None)
1306       Вызывает PostError(DecoderInstance->GetError())
1311   Записывает в CurrentDecodingState значение EDecodingState::Draining
1312   Записывает в NextDecodingStateAfterDrain значение InNextStateAfterDraining
1313   Записывает в bIsDecoderClean значение true
```

<a id="sym-441054"></a>

## Electra::FVideoDecoderImpl::CheckForFlush

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 1318 · function

```
bool Electra::FVideoDecoderImpl::CheckForFlush()
```

AST · строки 1318–1359

```
1321 Если (FlushDecoderSignal.IsSignaled())
1323   Вызывает SCOPE_CYCLE_COUNTER(STAT_ElectraPlayer_VideoDecode)
1324   Вызывает CSV_SCOPED_TIMING_STAT(ElectraPlayer, VideoDecode)
1325   Если (DecoderInstance.IsValid())
1327     Вызывает DecoderInstance->Flush()
1329   Вызывает ReturnUnusedOutputBuffer()
1330   Вызывает CurrentDecoderOutput.Reset()
1331   Вызывает NextAccessUnits.Empty()
1332   Вызывает ReplayAccessUnits.Empty()
1333   Вызывает ReplayingAccessUnits.Empty()
1334   Вызывает ReplayAccessUnit.Reset()
1335   Вызывает InDecoderInput.Empty()
1336   Вызывает CurrentSequenceIndex.Reset()
1337   Вызывает NextExpectedDTSHNS.Reset()
1338   Вызывает CurrentAccessUnit.Reset()
1339   Вызывает CurrentActiveCSD.Empty()
1340   Вызывает CurrentColorimetry.Reset()
1341   Вызывает CurrentHDR.Reset()
1342   Записывает в bIsDecoderClean значение true
1343   Записывает в bInDummyDecodeMode значение false
1344   Записывает в bWaitForSyncSample значение true
1345   Записывает в bWarnedMissingSyncSample значение false
1346   Записывает в CurrentDecodingState значение EDecodingState::NormalDecoding
1347   Записывает в NumInitialSkippedFrames значение 0
1348   Записывает в NumInitialSkippedDecodingFrames значение 0
1349   Записывает в bIsStartOfSequence значение true
1350   Если (DecoderBitstreamProcessor.IsValid())
1352     Вызывает DecoderBitstreamProcessor->Clear()
1354   Вызывает FlushDecoderSignal.Reset()
1355   Вызывает DecoderFlushedSignal.Signal()
1356   Возвращает true
1358 Возвращает false
```

<a id="sym-441055"></a>

## Electra::FVideoDecoderImpl::CheckBackgrounding

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 1361 · function

```
bool Electra::FVideoDecoderImpl::CheckBackgrounding()
```

AST · строки 1361–1383

```
1364 Если (!ApplicationRunningSignal.IsSignaled())
1366   Вызывает UE_LOGF(LogElectraPlayer, Log, "FVideoDecoderImpl(%p): OnSuspending", this)
1367   Если (DecoderInstance.IsValid())
1369     Вызывает DecoderInstance->Suspend()
1371   Вызывает ApplicationSuspendConfirmedSignal.Signal()
1372   Цикл с условием — while(!ApplicationRunningSignal.WaitTimeout(100 * 1000) && !TerminateThreadSignal.IsSignaled())
1375   Вызывает UE_LOGF(LogElectraPlayer, Log, "FVideoDecoderImpl(%p): OnResuming", this)
1376   Если (DecoderInstance.IsValid())
1378     Вызывает DecoderInstance->Resume()
1380   Возвращает true
1382 Возвращает false
```

<a id="sym-441056"></a>

## Electra::FVideoDecoderImpl::WorkerThread

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.cpp, строка 1386 · function

```
void Electra::FVideoDecoderImpl::WorkerThread()
```

AST · строки 1386–1656

```
1388 Вызывает LLM_SCOPE(ELLMTag::ElectraPlayer)
1390 Вызывает ApplicationRunningSignal.Signal()
1391 Вызывает ApplicationSuspendConfirmedSignal.Reset()
1393 Записывает в bError значение false
1394 Записывает в bIsFirstAccessUnit значение true
1395 Записывает в bInDummyDecodeMode значение false
1396 Записывает в bIsAdaptiveDecoder значение false
1397 Записывает в bSupportsDroppingOutput значение false
1399 Записывает в bNeedsReplayData значение true
1400 Записывает в bDrainAfterDecode значение false
1401 Записывает в bIsDecoderClean значение true
1402 Записывает в bWaitForSyncSample значение true
1403 Записывает в bWarnedMissingSyncSample значение false
1404 Записывает в CurrentDecodingState значение EDecodingState::NormalDecoding
1407 Записывает в NumInitialSkippedFrames значение 0
1408 Записывает в NumInitialSkippedDecodingFrames значение 0
1409 Записывает в bIsStartOfSequence значение true
1411 Вызывает check(InitialCodecSpecificData.IsValid())
1412 Если (InitialCodecSpecificData.IsValid())
1414   Записывает в InitialCodecTypeFormat значение InitialCodecSpecificData->ParsedInfo.ToCodecTypeFormat()
1415   Если (InitialCodecTypeFormat.DCR.IsEmpty() && InitialCodecSpecificData->RawCSD.Num())
1417     Записывает в InitialCodecTypeFormat.DCR значение InitialCodecSpecificData->RawCSD
1419   Если (InitialCodecTypeFormat.CSD.IsEmpty() && InitialCodecSpecificData->CodecSpecificData.Num())
1421     Записывает в InitialCodecTypeFormat.CSD значение InitialCodecSpecificData->CodecSpecificData
1423   Записывает в DecoderFactory значение GetDecoderFactory(DecoderFactoryAddtlCfg, InitialCodecTypeFormat)
1424   Если (InitialMaxStreamProperties.IsSet())
1426     Вызывает DecoderFactoryAddtlCfg.Add(TEXT("max_width"), FVariant((uint32)InitialMaxStreamProperties.GetValue().GetResolution().Width))
1427     Вызывает DecoderFactoryAddtlCfg.Add(TEXT("max_height"), FVariant((uint32)InitialMaxStreamProperties.GetValue().GetResolution().Height))
1428     Вызывает DecoderFactoryAddtlCfg.Add(TEXT("max_bitrate"), FVariant((int64)InitialMaxStreamProperties.GetValue().GetBitrate()))
1429     Если (InitialMaxStreamProperties.GetValue().GetFrameRate().IsValid())
1431       Вызывает DecoderFactoryAddtlCfg.Add(TEXT("max_fps"), FVariant((double)InitialMaxStreamProperties.GetValue().GetFrameRate().GetAsDouble()))
1432       Вызывает DecoderFactoryAddtlCfg.Add(TEXT("max_fps_n"), FVariant((int64)InitialMaxStreamProperties.GetValue().GetFrameRate().GetNumerator()))
1433       Вызывает DecoderFactoryAddtlCfg.Add(TEXT("max_fps_d"), FVariant((uint32)InitialMaxStreamProperties.GetValue().GetFrameRate().GetDenominator()))
1435     Иначе
1437       Вызывает DecoderFactoryAddtlCfg.Add(TEXT("max_fps"), FVariant((double)0.0))
1438       Вызывает DecoderFactoryAddtlCfg.Add(TEXT("max_fps_n"), FVariant((int64)0))
1439       Вызывает DecoderFactoryAddtlCfg.Add(TEXT("max_fps_d"), FVariant((uint32)0))
1441     Вызывает DecoderFactoryAddtlCfg.Add(TEXT("max_codecprofile"), FVariant(InitialMaxStreamProperties.GetValue().GetCodecSpecifierRFC6381()))
1443   Если (DecoderFactory.IsValid())
1445     Вызывает DecoderFactory->GetConfigurationOptions(DecoderConfigOptions)
1446     Если (SessionServices)
1448       Вызывает SessionServices->GetMediaInfoDictionary().Set(MediaInfoVideoDecoderProvider, FVariantValue(DecoderFactory->GetProviderInformation().GetName()))
1453 Вызывает CreateDecoderOutputPool()
1455 Объявляет — int64 TimeLast = MEDIAutcTime::CurrentMSec();
1456 Объявляет — const int32 kDefaultMinLoopSleepTimeMS = 5;
1457 Цикл с условием — while(!TerminateThreadSignal.IsSignaled())
1459   Если (CheckBackgrounding())
1461     Переходит к следующей итерации — continue;
1465   Если (CheckForFlush())
1467     Переходит к следующей итерации — continue;
1472   Объявляет — int64 TimeNow = MEDIAutcTime::CurrentMSec();
1473   Объявляет — int64 elapsedMS = TimeNow - TimeLast;
1474   Если (elapsedMS < MinLoopSleepTimeMsec)
1476     Вызывает FMediaRunnable::SleepMilliseconds(MinLoopSleepTimeMsec - elapsedMS)
1478   Иначе
1480     Вызывает FPlatformProcess::YieldThread()
1482   Записывает в TimeLast значение TimeNow
1483   Записывает в MinLoopSleepTimeMsec значение kDefaultMinLoopSleepTimeMS
1486   Если (!DecoderInstance.IsValid())
1488     Если (!InternalDecoderCreate())
1490       Записывает в bError значение true
1494   Если (!bError)
1497     Объявляет — EAUChangeFlags NewAUFlags = GetAndPrepareInputAU();
1500     Если ((NewAUFlags & EAUChangeFlags::CSDChanged) != EAUChangeFlags::None)
1503       Если (!bIsAdaptiveDecoder)
1505         Объявляет — IElectraDecoder::ECSDCompatibility Compatibility = IsCompatibleWith();
1506         Если (Compatibility == IElectraDecoder::ECSDCompatibility::Drain || Compatibility == IElectraDecoder::ECSDCompatibility::DrainAndReset)
1508           Вызывает StartDraining(Compatibility == IElectraDecoder::ECSDCompatibility::Drain ? EDecodingState::NormalDecoding : EDecodingState::NeedsReset)
1513     Иначе
1513       Если ((NewAUFlags & EAUChangeFlags::Discontinuity) != EAUChangeFlags::None)
1515         Вызывает StartDraining(EDecodingState::NormalDecoding)
1518       Иначе
1518         Если ((NewAUFlags & EAUChangeFlags::CodecChange) != EAUChangeFlags::None)
1520           Вызывает StartDraining(EDecodingState::CodecChange)
1524     Если (CurrentDecodingState == EDecodingState::Draining)
1526       Объявляет — IElectraDecoder::EOutputStatus OS = HandleOutput();
1527       Если (OS == IElectraDecoder::EOutputStatus::Error)
1529         Записывает в bError значение true
1531       Иначе
1531         Если (OS == IElectraDecoder::EOutputStatus::TryAgainLater)
1534         Иначе
1534           Если (OS == IElectraDecoder::EOutputStatus::EndOfData || OS == IElectraDecoder::EOutputStatus::NeedInput)
1538             Вызывает InDecoderInput.Empty()
1540             Записывает в CurrentDecodingState значение NextDecodingStateAfterDrain
1545     Если (CurrentDecodingState == EDecodingState::CodecChange)
1548       Выходит из ближайшего цикла или switch — break;
1552     Если (CurrentDecodingState == EDecodingState::NeedsReset)
1554       Если (DecoderInstance.IsValid())
1556         Если (!DecoderInstance->ResetToCleanStart())
1558           Вызывает InternalDecoderDestroy()
1561       Записывает в CurrentDecodingState значение EDecodingState::NormalDecoding
1565     Если (CurrentDecodingState == EDecodingState::ReplayDecoding)
1567       Вызывает HandleOutput()
1568       Объявляет — ENextDecodingState NextState = HandleReplaying();
1569       Если (NextState != ENextDecodingState::ReplayDecoding)
1571         Записывает в CurrentDecodingState значение EDecodingState::NormalDecoding
1575     Если (CurrentDecodingState == EDecodingState::NormalDecoding)
1577       Вызывает HandleOutput()
1578       Объявляет — ENextDecodingState NextState = HandleDecoding();
1579       Если (NextState == ENextDecodingState::ReplayDecoding)
1582         Записывает в CurrentDecodingState значение EDecodingState::ReplayDecoding
1584       Иначе
1587         Если (bDrainAfterDecode)
1589           Вызывает StartDraining(EDecodingState::NormalDecoding)
1593         Если (NextAccessUnits.ReachedEOD())
1595           Если (!bIsDecoderClean)
1597             Вызывает StartDraining(EDecodingState::NormalDecoding)
1599           Иначе
1601             Вызывает NotifyReadyBufferListener(true)
1607   Иначе
1610     Если (CurrentAccessUnit.IsValid() && CurrentAccessUnit->AccessUnit->Duration.IsValid())
1612       Вызывает FMediaRunnable::SleepMicroseconds(CurrentAccessUnit->AccessUnit->Duration.GetAsMicroseconds())
1614     Иначе
1616       Вызывает FMediaRunnable::SleepMilliseconds(10)
1618     Вызывает CurrentAccessUnit.Reset()
1622 Вызывает ReturnUnusedOutputBuffer()
1624 Вызывает InternalDecoderDestroy()
1625 Вызывает DestroyDecoderOutputPool()
1627 Вызывает DecoderFactory.Reset()
1628 Вызывает DecoderFactoryAddtlCfg.Empty()
1631 Вызывает NextAccessUnits.Empty()
1632 Вызывает InDecoderInput.Empty()
1633 Вызывает CurrentSequenceIndex.Reset()
1634 Вызывает NextExpectedDTSHNS.Reset()
1635 Вызывает CurrentActiveCSD.Empty()
1636 Вызывает CurrentColorimetry.Reset()
1637 Вызывает CurrentHDR.Reset()
1638 Вызывает ReplayAccessUnit.Reset()
1639 Вызывает ReplayAccessUnits.Empty()
1640 Вызывает ReplayingAccessUnits.Empty()
1643 Если (bDrainForCodecChange)
1646   Вызывает SessionServices->SendMessageToPlayer(FDecoderMessage::Create(FDecoderMessage::EReason::DrainingFinished, this, EStreamType::Video))
1648   Цикл с условием — while(!TerminateThreadSignal.IsSignaled())
1650     Если (FlushDecoderSignal.WaitTimeoutAndReset(1000 * 10))
1652       Вызывает DecoderFlushedSignal.Signal()
```

<a id="sym-441057"></a>

## Electra::IVideoDecoder::CanDecodeStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 20 · prototype

```
bool Electra::IVideoDecoder::CanDecodeStream(const FStreamCodecInformation & InCodecInfo)
```

[Разбор связанной реализации](symbols-0442.md#sym-441012)

<a id="sym-441058"></a>

## Electra::IVideoDecoder::Create

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 22 · prototype

```
IVideoDecoder * Electra::IVideoDecoder::Create()
```

[Разбор связанной реализации](symbols-0442.md#sym-441013)

<a id="sym-441059"></a>

## Electra::IVideoDecoder::~IVideoDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 24 · prototype

```
Electra::IVideoDecoder::~IVideoDecoder()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441060"></a>

## Electra::IVideoDecoder::SetOutputHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 26 · prototype

```
void Electra::IVideoDecoder::SetOutputHandler(TSharedPtr<FOutputHandlerVideo,ESPMode::ThreadSafe> InOutputHandler)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441061"></a>

## Electra::IVideoDecoder::SetPlayerSessionServices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 28 · prototype

```
void Electra::IVideoDecoder::SetPlayerSessionServices(IPlayerSessionServices * SessionServices)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441062"></a>

## Electra::IVideoDecoder::Open

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 30 · prototype

```
void Electra::IVideoDecoder::Open(TSharedPtrTS<FAccessUnit::CodecData> InCodecData,FParamDict && InAdditionalOptions,const FStreamCodecInformation * InMaxStreamConfiguration)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441063"></a>

## Electra::IVideoDecoder::Reopen

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 31 · prototype

```
bool Electra::IVideoDecoder::Reopen(TSharedPtrTS<FAccessUnit::CodecData> InCodecData,const FParamDict & InAdditionalOptions,const FStreamCodecInformation * InMaxStreamConfiguration)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441064"></a>

## Electra::IVideoDecoder::Close

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 32 · prototype

```
void Electra::IVideoDecoder::Close()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441065"></a>

## Electra::IVideoDecoder::DrainForCodecChange

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 33 · prototype

```
void Electra::IVideoDecoder::DrainForCodecChange()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441066"></a>

## Electra::IVideoDecoder::SuspendOrResumeDecoder

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 38 · prototype

```
void Electra::IVideoDecoder::SuspendOrResumeDecoder(bool bSuspend,const FParamDict & InOptions)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441067"></a>

## Electra::IVideoDecoder::AUdataPushAU

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 44 · prototype

```
void Electra::IVideoDecoder::AUdataPushAU(FAccessUnit * AccessUnit)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441068"></a>

## Electra::IVideoDecoder::AUdataPushEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 46 · prototype

```
void Electra::IVideoDecoder::AUdataPushEOD()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441069"></a>

## Electra::IVideoDecoder::AUdataClearEOD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 48 · prototype

```
void Electra::IVideoDecoder::AUdataClearEOD()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441070"></a>

## Electra::IVideoDecoder::AUdataFlushEverything

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 50 · prototype

```
void Electra::IVideoDecoder::AUdataFlushEverything()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441071"></a>

## Electra::IVideoDecoder::SetAUInputBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 56 · prototype

```
void Electra::IVideoDecoder::SetAUInputBufferListener(IAccessUnitBufferListener * Listener)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441072"></a>

## Electra::IVideoDecoder::SetReadyBufferListener

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Decoder/VideoDecoder.h, строка 61 · prototype

```
void Electra::IVideoDecoder::SetReadyBufferListener(IDecoderOutputBufferListener * Listener)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441073"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraMPEGTSParser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-441074"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraMPEGTSParser)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-441075"></a>

## Electra::FParserISO13818_1::FParserISO13818_1

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 20 · prototype

```
Electra::FParserISO13818_1::FParserISO13818_1()
```

[Разбор связанной реализации](symbols-0442.md#sym-441111)

<a id="sym-441076"></a>

## Electra::FParserISO13818_1::~FParserISO13818_1

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 21 · prototype

```
Electra::FParserISO13818_1::~FParserISO13818_1()
```

[Разбор связанной реализации](symbols-0442.md#sym-441112)

<a id="sym-441077"></a>

## Electra::FParserISO13818_1::BeginParsing

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 23 · prototype

```
EParseState Electra::FParserISO13818_1::BeginParsing(IPlayerSessionServices * InPlayerSession,IGenericDataReader * InDataReader,EParserFlags InParseFlags,const FSourceInfo & InSourceInfo)
```

[Разбор связанной реализации](symbols-0442.md#sym-441113)

<a id="sym-441078"></a>

## Electra::FParserISO13818_1::Parse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 24 · prototype

```
EParseState Electra::FParserISO13818_1::Parse(IPlayerSessionServices * InPlayerSession,IGenericDataReader * InDataReader)
```

[Разбор связанной реализации](symbols-0442.md#sym-441115)

<a id="sym-441079"></a>

## Electra::FParserISO13818_1::GetCurrentProgramTable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 25 · function

```
TSharedPtrTS<const FProgramTable> Electra::FParserISO13818_1::GetCurrentProgramTable()
```

AST · строки 25–26

```
26 Возвращает CurrentProgramTable
```

<a id="sym-441080"></a>

## Electra::FParserISO13818_1::SelectProgramStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 27 · prototype

```
void Electra::FParserISO13818_1::SelectProgramStreams(int32 InProgramNumber,const TArray<int32> & InProgramStreamPIDsToEnable)
```

[Разбор связанной реализации](symbols-0442.md#sym-441118)

<a id="sym-441081"></a>

## Electra::FParserISO13818_1::GetPESPacket

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 28 · prototype

```
TSharedPtrTS<FPESData> Electra::FParserISO13818_1::GetPESPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-441082"></a>

## Electra::FParserISO13818_1::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 29 · function

```
FErrorDetail Electra::FParserISO13818_1::GetLastError() const
```

AST · строки 29–30

```
30 Возвращает ErrorDetail
```

<a id="sym-441083"></a>

## Electra::FParserISO13818_1::ParsePESPacket

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 32 · prototype

```
EPESPacketResult Electra::FParserISO13818_1::ParsePESPacket(TArray<FESPacket> & OutPackets,TSharedPtrTS<FPESData> InPESPacket)
```

Реализация для этой записи пока не установлена.

<a id="sym-441084"></a>

## Electra::FParserISO13818_1::ParseCSD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 33 · prototype

```
bool Electra::FParserISO13818_1::ParseCSD(FStreamCodecInformation & OutParsedCSD,const FESPacket & InFromPESPacket)
```

[Разбор связанной реализации](symbols-0442.md#sym-441136)

<a id="sym-441085"></a>

## Electra::FParserISO13818_1::FStaticInitSegReader::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 40 · function

```
int64 Electra::FParserISO13818_1::FStaticInitSegReader::ReadData(void * InDestinationBuffer,int64 InNumBytesToRead,int64 InFromOffset)
```

AST · строки 40–50

```
42 Вызывает check(InFromOffset == -1 || InFromOffset == Offset)
43 Объявляет — int64 nb = Utils::Min(InNumBytesToRead, Buffer->Num() - Offset);
44 Если (InDestinationBuffer && nb > 0)
46   Вызывает FMemory::Memcpy(InDestinationBuffer, Buffer->GetData() + Offset, nb)
48 Обновляет Offset операцией += с nb
49 Возвращает nb
```

<a id="sym-441086"></a>

## Electra::FParserISO13818_1::FStaticInitSegReader::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 51 · function

```
int64 Electra::FParserISO13818_1::FStaticInitSegReader::GetCurrentOffset() const
```

AST · строки 51–52

```
52 Возвращает Offset
```

<a id="sym-441087"></a>

## Electra::FParserISO13818_1::FStaticInitSegReader::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 53 · function

```
int64 Electra::FParserISO13818_1::FStaticInitSegReader::GetTotalSize() const
```

Возвращает результат Buffer->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–54

```
54 Возвращает Buffer->Num()
```

<a id="sym-441088"></a>

## Electra::FParserISO13818_1::FStaticInitSegReader::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 55 · function

```
bool Electra::FParserISO13818_1::FStaticInitSegReader::HasReadBeenAborted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–56

```
56 Возвращает false
```

<a id="sym-441089"></a>

## Electra::FParserISO13818_1::FStaticInitSegReader::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 57 · function

```
bool Electra::FParserISO13818_1::FStaticInitSegReader::HasReachedEOF() const
```

AST · строки 57–58

```
58 Возвращает Offset >= Buffer->Num()
```

<a id="sym-441090"></a>

## Electra::FParserISO13818_1::FCurrent::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 68 · function

```
void Electra::FParserISO13818_1::FCurrent::Reset()
```

AST · строки 68–82

```
70 Записывает в AdaptationFieldSize значение -1
71 Записывает в AdaptationFieldFirstByte значение -1
72 Записывает в BytesSkippedUntilPayload значение 0
73 Записывает в PID значение -1
74 Записывает в ContinuityCounter значение -1
75 Записывает в bIsStart значение false
76 Записывает в bErrorIndicator значение false
77 Записывает в bRandomAccessIndicator значение false
78 Вызывает PCR.Reset()
79 Записывает в CurrentPIDCC значение -1
80 Записывает в ExpectedCC значение -1
81 Записывает в FileOffset значение -1
```

<a id="sym-441091"></a>

## Electra::FParserISO13818_1::FPSITable::FPSITable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 114 · function

```
Electra::FParserISO13818_1::FPSITable::FPSITable(int32 InPID)
```

AST · строки 114–115

```
114 Инициализирует — : PID(InPID)
115 Пустое тело функции.
```

<a id="sym-441092"></a>

## Electra::FParserISO13818_1::FPIDStream::FSectionGathering::Reset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 134 · function

```
void Electra::FParserISO13818_1::FPIDStream::FSectionGathering::Reset()
```

AST · строки 134–140

```
136 Записывает в TotalSize значение -1
137 Записывает в bIsOpen значение false
138 Записывает в bRandomAccessIndicator значение false
139 Вызывает PCR.Reset()
```

<a id="sym-441093"></a>

## Electra::FParserISO13818_1::FPIDStream::FPIDStream

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 160 · function

```
Electra::FParserISO13818_1::FPIDStream::FPIDStream()
```

AST · строки 160–163

```
162 Записывает в PacketDataBuffer значение MakeSharedTS<TArray<uint8>>()
```

<a id="sym-441094"></a>

## Electra::FParserISO13818_1::FPIDStream::ProcessPayload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 164 · prototype

```
bool Electra::FParserISO13818_1::FPIDStream::ProcessPayload(TArray<FPayload> & OutPayloadResults,FBitstreamReader & InOutBR,const FCurrent & InCurrent)
```

[Разбор связанной реализации](symbols-0442.md#sym-441122)

<a id="sym-441095"></a>

## Electra::FParserISO13818_1::FPIDStream::FinishCurrentPESPacket

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 165 · prototype

```
void Electra::FParserISO13818_1::FPIDStream::FinishCurrentPESPacket(TSharedPtrTS<FPESData> & OutPESPacket)
```

[Разбор связанной реализации](symbols-0442.md#sym-441123)

<a id="sym-441096"></a>

## Electra::FParserISO13818_1::FPIDStream::ExtractValidSections

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 167 · prototype

```
void Electra::FParserISO13818_1::FPIDStream::ExtractValidSections(TArray<TSharedPtrTS<TArray<uint8>>> & OutDataSections)
```

[Разбор связанной реализации](symbols-0442.md#sym-441120)

<a id="sym-441097"></a>

## Electra::FParserISO13818_1::FPIDStream::ExtractValidPESPackets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 168 · prototype

```
void Electra::FParserISO13818_1::FPIDStream::ExtractValidPESPackets(TArray<TSharedPtrTS<FPESData>> & OutPESSections,const FCurrent & InCurrent,int32 InNumBytesAddedNow)
```

[Разбор связанной реализации](symbols-0442.md#sym-441121)

<a id="sym-441098"></a>

## Electra::FParserISO13818_1::SetError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 221 · function

```
bool Electra::FParserISO13818_1::SetError(FString Message)
```

AST · строки 221–226

```
223 Вызывает ErrorDetail.SetError(UEMEDIA_ERROR_DETAIL).SetFacility(Facility::EFacility::MPEGTSParser).SetCode(1).SetMessage(Message)
224 Записывает в ParseState значение EParseState::Failed
225 Возвращает false
```

<a id="sym-441099"></a>

## Electra::FParserISO13818_1::ParseNextPacket

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 228 · prototype

```
EParseState Electra::FParserISO13818_1::ParseNextPacket(IPlayerSessionServices * InPlayerSession,IGenericDataReader * InDataReader)
```

[Разбор связанной реализации](symbols-0442.md#sym-441114)

<a id="sym-441100"></a>

## Electra::FParserISO13818_1::HandlePSITable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 230 · prototype

```
ETableResult Electra::FParserISO13818_1::HandlePSITable(const FPayload & InTablePayload)
```

[Разбор связанной реализации](symbols-0442.md#sym-441124)

<a id="sym-441101"></a>

## Electra::FParserISO13818_1::ProcessPAT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 231 · prototype

```
bool Electra::FParserISO13818_1::ProcessPAT(const FPSITable & InTableInfo,FBitstreamReader & InOutBR)
```

[Разбор связанной реализации](symbols-0442.md#sym-441126)

<a id="sym-441102"></a>

## Electra::FParserISO13818_1::ProcessPMT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 232 · prototype

```
bool Electra::FParserISO13818_1::ProcessPMT(const FPSITable & InTableInfo,FBitstreamReader & InOutBR)
```

[Разбор связанной реализации](symbols-0442.md#sym-441127)

<a id="sym-441103"></a>

## Electra::FParserISO13818_1::ProcessSDT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 233 · prototype

```
void Electra::FParserISO13818_1::ProcessSDT(const FPSITable & InTableInfo,FBitstreamReader & InOutBR)
```

[Разбор связанной реализации](symbols-0442.md#sym-441128)

<a id="sym-441104"></a>

## Electra::FParserISO13818_1::ProcessDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 234 · prototype

```
void Electra::FParserISO13818_1::ProcessDescriptor(FBitstreamReader & InOutBR,int32 InStreamType,FStreamCodecInformation & OutCodecInfo)
```

[Разбор связанной реализации](symbols-0442.md#sym-441129)

<a id="sym-441105"></a>

## Electra::FParserISO13818_1::DeselectAllPESStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 236 · prototype

```
void Electra::FParserISO13818_1::DeselectAllPESStreams()
```

[Разбор связанной реализации](symbols-0442.md#sym-441116)

<a id="sym-441106"></a>

## Electra::FParserISO13818_1::ActivateUserStreamSelection

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 237 · prototype

```
void Electra::FParserISO13818_1::ActivateUserStreamSelection()
```

[Разбор связанной реализации](symbols-0442.md#sym-441117)

<a id="sym-441107"></a>

## Electra::FParserISO13818_1::ParseADTSAAC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 239 · prototype

```
EPESPacketResult Electra::FParserISO13818_1::ParseADTSAAC(TArray<FESPacket> & OutPackets,FBitstreamReader & InOutBR,const FDTSPTS & InDTSPTS,FResidualPESData * InResidualData,bool bFlushResiduals)
```

[Разбор связанной реализации](symbols-0442.md#sym-441131)

<a id="sym-441108"></a>

## Electra::FParserISO13818_1::ParseMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 240 · prototype

```
EPESPacketResult Electra::FParserISO13818_1::ParseMPEGAudio(TArray<FESPacket> & OutPackets,FBitstreamReader & InOutBR,const FDTSPTS & InDTSPTS,FResidualPESData * InResidualData,bool bFlushResiduals)
```

[Разбор связанной реализации](symbols-0442.md#sym-441132)

<a id="sym-441109"></a>

## Electra::FParserISO13818_1::ParseAVC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 241 · prototype

```
EPESPacketResult Electra::FParserISO13818_1::ParseAVC(TArray<FESPacket> & OutPackets,FBitstreamReader & InOutBR,const FDTSPTS & InDTSPTS,FResidualPESData * InResidualData,bool bFlushResiduals)
```

[Разбор связанной реализации](symbols-0442.md#sym-441134)

<a id="sym-441110"></a>

## Electra::FParserISO13818_1::ParseHEVC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 242 · prototype

```
EPESPacketResult Electra::FParserISO13818_1::ParseHEVC(TArray<FESPacket> & OutPackets,FBitstreamReader & InOutBR,const FDTSPTS & InDTSPTS,FResidualPESData * InResidualData,bool bFlushResiduals)
```

[Разбор связанной реализации](symbols-0442.md#sym-441135)

<a id="sym-441111"></a>

## Electra::FParserISO13818_1::FParserISO13818_1

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 306 · function

```
Electra::FParserISO13818_1::FParserISO13818_1()
```

AST · строки 306–308

```
307 Пустое тело функции.
```

<a id="sym-441112"></a>

## Electra::FParserISO13818_1::~FParserISO13818_1

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 310 · function

```
Electra::FParserISO13818_1::~FParserISO13818_1()
```

AST · строки 310–312

```
311 Пустое тело функции.
```

<a id="sym-441113"></a>

## Electra::FParserISO13818_1::BeginParsing

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 314 · function

```
IParserISO13818_1::EParseState Electra::FParserISO13818_1::BeginParsing(IPlayerSessionServices * InPlayerSession,IGenericDataReader * InDataReader,EParserFlags InParseFlags,const FSourceInfo & InSourceInfo)
```

AST с фрагментами · строки 314–353

```
316 Записывает в ParseFlags значение InParseFlags
317 Вызывает CurrentProgramAssociation.Reset()
318 Вызывает CurrentProgramMap.Reset()
319 Вызывает ProgramMap.Empty()
320 Вызывает PIDStreamData.Empty()
321 Вызывает CurrentProgramTable.Reset()
322 Вызывает PendingUserProgramSelection.Reset()
323 Вызывает AvailablePESPackets.Empty()
324 Вызывает Current.Reset()
325 Вызывает ErrorDetail.Clear()
326 Записывает в ParseState значение EParseState::Continue
327 Записывает в FileOffset значение 0
328 Записывает в TimestampOffset значение InSourceInfo.TimestampOffset
330 Если (InSourceInfo.InitSegmentData.IsValid() && InSourceInfo.InitSegmentData->Num())
333   Если ((InSourceInfo.InitSegmentData->Num() % 188) == 0)
335     Если (InSourceInfo.InitSegmentData->operator[](0) == 0x47)
337       Записывает в InitSegReader значение MakeUnique<FStaticInitSegReader>()
338       Записывает в InitSegReader->Buffer значение InSourceInfo.InitSegmentData
340     Иначе
342       Вызывает SetError(TEXT("MPEG TS sync_byte not found in init data."))
343       Записывает в ParseState значение EParseState::Failed
346   Иначе
348     Вызывает SetError(TEXT("Init data is not a multiple of TS packet size."))
349     Записывает в ParseState значение EParseState::Failed
352 Возвращает ParseState
```

<a id="sym-441114"></a>

## Electra::FParserISO13818_1::ParseNextPacket

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 355 · function

```
IParserISO13818_1::EParseState Electra::FParserISO13818_1::ParseNextPacket(IPlayerSessionServices * InPlayerSession,IGenericDataReader * InDataReader)
```

AST · строки 355–644

```
357 Объявляет — EParseState NextParseState = EParseState::Continue;
360 Объявляет — int64 NumBytesRead = (InitSegReader.IsValid() ? InitSegReader.Get() : InDataReader)->ReadData(Current.DataBlock, 188, FileOffset);
361 Если (NumBytesRead == 188)
363   Записывает в Current.FileOffset значение FileOffset
364   Обновляет FileOffset операцией += с 188
366   Если (Current.DataBlock[0] != 0x47)
368     Вызывает SetError(TEXT("MPEG TS sync_byte not found. Invalid packet."))
369     Записывает в NextParseState значение EParseState::Failed
370     Возвращает NextParseState
372   Объявляет — FBitstreamReader br(Current.DataBlock, 188, 1);
373   Объявляет — const uint32 transport_error_indicator = br.GetBits(1);
374   Объявляет — const uint32 payload_unit_start_indicator = br.GetBits(1);
375   Объявляет — const uint32 transport_priority = br.GetBits(1);
376   Объявляет — const uint32 PID = br.GetBits(13);
377   Объявляет — const uint32 transport_scrambling_control = br.GetBits(2);
378   Объявляет — const uint32 adaptation_field_control = br.GetBits(2);
379   Объявляет — const uint32 continuity_counter = br.GetBits(4);
382   Если (adaptation_field_control == 0)
384     Возвращает NextParseState
387   Если (transport_scrambling_control != 0)
389     Вызывает SetError(TEXT("Scrambled packets are not supported."))
390     Возвращает NextParseState
394   Объявляет — bool bIsDiscontinuity = false;
396   Объявляет — int32 BytesSkippedUntilPayload = 0;
397   Записывает в Current.AdaptationFieldSize значение -1
398   Записывает в Current.AdaptationFieldFirstByte значение -1
399   Вызывает Current.PCR.Reset()
400   Записывает в Current.bRandomAccessIndicator значение false
403   Если (adaptation_field_control == 2 || adaptation_field_control == 3)
405     Объявляет — const uint32 adaptation_field_length = br.GetBits(8);
406     Записывает в Current.AdaptationFieldSize значение (int32) adaptation_field_length
407     Если (adaptation_field_control == 3)
411       Вызывает check(adaptation_field_length <= 183)
413     Иначе
413       Если (adaptation_field_control == 2)
415         Вызывает check(adaptation_field_length == 183)
417     Объявляет — int32 adaptation_field_length_remaining = (int32) adaptation_field_length;
418     Если (adaptation_field_length)
420       Объявляет — FBitstreamReader abr1(br);
422       Записывает в Current.AdaptationFieldFirstByte значение (int32) abr1.PeekBits(8)
424       Объявляет — const uint32 discontinuity_indicator = abr1.GetBits(1);
425       Объявляет — const uint32 random_access_indicator = abr1.GetBits(1);
426       Объявляет — const uint32 elementary_stream_priority_indicator = abr1.GetBits(1);
427       Объявляет — const uint32 PCR_flag = abr1.GetBits(1);
428       Объявляет — const uint32 OPCR_flag = abr1.GetBits(1);
429       Объявляет — const uint32 splicing_point_flag = abr1.GetBits(1);
430       Объявляет — const uint32 transport_private_data_flag = abr1.GetBits(1);
431       Объявляет — const uint32 adaptation_field_extension_flag = abr1.GetBits(1);
432       Обновляет adaptation_field_length_remaining операцией -= с 1
433       Если (PCR_flag)
435         Объявляет — uint64 program_clock_reference_base = abr1.GetBits64(33);
436         Вызывает abr1.SkipBits(6)
437         Объявляет — const uint32 program_clock_reference_extension = abr1.GetBits(9);
438         Обновляет adaptation_field_length_remaining операцией -= с 6
440         Записывает в Current.PCR значение program_clock_reference_base * 300 + program_clock_reference_extension
442       Если (OPCR_flag)
444         Объявляет — const uint64 original_program_clock_reference_base = abr1.GetBits64(33);
445         Вызывает abr1.SkipBits(6)
446         Объявляет — const uint32 original_program_clock_reference_extension = abr1.GetBits(9);
447         Обновляет adaptation_field_length_remaining операцией -= с 6
449       Если (splicing_point_flag)
451         Объявляет — const uint32 splice_countdown = abr1.GetBits(8);
452         Обновляет adaptation_field_length_remaining операцией -= с 1
454       Если (transport_private_data_flag)
456         Объявляет — const uint32 transport_private_data_length = abr1.GetBits(8);
457         Цикл — for(uint32 i=0; i<transport_private_data_length; ++i)
459           Объявляет — const uint32 private_data_byte = abr1.GetBits(8);
461         Обновляет adaptation_field_length_remaining операцией -= с transport_private_data_length
463       Если (adaptation_field_extension_flag)
465         Объявляет — const uint32 adaptation_field_extension_length = abr1.GetBits(8);
466         Обновляет adaptation_field_length_remaining операцией -= с 1
467         Обновляет adaptation_field_length_remaining операцией -= с adaptation_field_extension_length
468         Ветка препроцессора — #if 0
469           Объявляет — uint32 ltw_flag = abr1.GetBits(1);
470           Объявляет — uint32 piecewise_rate_flag = abr1.GetBits(1);
471           Объявляет — uint32 seamless_splice_flag = abr1.GetBits(1);
472           Объявляет — uint32 af_descriptor_not_present_flag = abr1.GetBits(1);
473           Вызывает abr1.SkipBits(4)
474           Если (ltw_flag)
476             Объявляет — uint32 ltw_valid_flag = abr1.GetBits(1);
477             Объявляет — uint32 ltw_offset = abr1.GetBits(15);
479           Если (piecewise_rate_flag)
481             Вызывает abr1.SkipBits(2)
482             Объявляет — uint32 piecewise_rate = abr1.GetBits(22);
484           Если (seamless_splice_flag)
486             Объявляет — uint32 Splice_type = abr1.GetBits(4);
487             Объявляет — uint32 DTS_next_AU_32_30 = abr1.GetBits(3);
488             Объявляет — uint32 marker_bit = abr1.GetBits(1);
489             Объявляет — uint32 DTS_next_AU_29_15 = abr1.GetBits(15);
490             Записывает в marker_bit значение abr1.GetBits(1)
491             Объявляет — uint32 DTS_next_AU_14_0 = abr1.GetBits(15);
492             Записывает в marker_bit значение abr1.GetBits(1)
494           Если (af_descriptor_not_present_flag == 0)
496             Объявляет — uint32 N1 = 0;
497             Цикл — for(uint32 i=0; i<N1; ++i)
499               Вызывает check(!"TODO")
503           Иначе
505             Вызывает check(!"TODO")
506             Объявляет — uint32 N2 = 0;
507             Цикл — for(uint32 i=0; i<N2; ++i)
509               Вызывает abr1.SkipBits(8)
516       Записывает в bIsDiscontinuity значение !!discontinuity_indicator
519       Записывает в BytesSkippedUntilPayload значение adaptation_field_length_remaining
521       Записывает в Current.bRandomAccessIndicator значение !!random_access_indicator
523     Иначе
525       Записывает в BytesSkippedUntilPayload значение 1
529     Вызывает br.SkipBytes(adaptation_field_length)
533   Записывает в Current.PID значение (int32) PID
534   Записывает в Current.ContinuityCounter значение (int32) continuity_counter
535   Записывает в Current.bIsStart значение !!payload_unit_start_indicator
538   Записывает в Current.bErrorIndicator значение !!transport_error_indicator
539   Записывает в Current.CurrentPIDCC значение -1
540   Записывает в Current.ExpectedCC значение -1
541   Записывает в Current.BytesSkippedUntilPayload значение BytesSkippedUntilPayload
544   Если (!((PID >= 5 && PID <= 15) || (PID == 0x1fff)))
546     Объявляет — const bool bHasPayload = adaptation_field_control == 1 || adaptation_field_control == 3;
548     Объявляет — TSharedPtrTS<FPIDStream>* PIDStreamPtr = PIDStreamData.Find(PID);
549     Объявляет — TSharedPtrTS<FPIDStream> PIDStream = PIDStreamPtr ? *PIDStreamPtr : nullptr;
550     Записывает в Current.CurrentPIDCC значение PIDStream.IsValid() ? PIDStream->ContinuityCounter : -1
551     Записывает в Current.ExpectedCC значение Current.CurrentPIDCC >= 0 ? (bHasPayload ? ((Current.CurrentPIDCC + 1) & 15) : Current.CurrentPIDCC) : -1
553     Если (bHasPayload && Current.ExpectedCC >= 0 && Current.CurrentPIDCC >= 0 && Current.CurrentPIDCC == Current.ContinuityCounter)
555       Вызывает UE_LOGF(LogElectraMPEGTSParser, VeryVerbose, "Dropping duplicate packet with `continuity_counter` %d in PID %u", Current.ContinuityCounter, PID)
557     Иначе
560       Если (bHasPayload)
562         Вызывает check(br.IsByteAligned())
563         Объявляет — uint32 PayloadSize = br.GetRemainingByteLength();
564         Если (PayloadSize)
567           Если (PID <= 4 || (PID >= 16 && PID <= 31))
569             Если (!PIDStream.IsValid())
571               Записывает в PIDStream значение PIDStreamData.Emplace(PID, MakeSharedTS<FPIDStream>())
572               Записывает в PIDStream->PID значение (int32) PID
575           Иначе
575             Если (!PIDStream.IsValid())
577               Вызывает UE_LOGF(LogElectraMPEGTSParser, VeryVerbose, "Dropping packet for PID %u", PID)
579           Если (PIDStream.IsValid())
581             Объявляет — TArray<FPayload> Payloads;
582             Если (!PIDStream->ProcessPayload(Payloads, br, Current))
584               Вызывает ResidualPESDataMap.Remove((int32) PID)
586             Цикл — for(int32 i=0; i<Payloads.Num(); ++i)
588               Выбор ветви — switch(Payloads[i].Type)
590                 Ветка EPayloadType::PSI
592                   Объявляет — ETableResult TableResult = HandlePSITable(Payloads[i]);
593                   Если (TableResult == ETableResult::NewProgram)
595                     Записывает в NextParseState значение EParseState::NewProgram
597                   Выходит из ближайшего цикла или switch — break;
599                 Ветка EPayloadType::PES
601                   Вызывает AvailablePESPackets.Emplace(MoveTemp(Payloads[i].PESData))
602                   Записывает в NextParseState значение EParseState::HavePESPacket
603                   Выходит из ближайшего цикла или switch — break;
605                 Ветка default
607                   Выходит из ближайшего цикла или switch — break;
616     Если (PIDStream.IsValid())
618       Записывает в PIDStream->ContinuityCounter значение Current.ContinuityCounter
622 Иначе
624   Если (NumBytesRead == 0)
627     Если (InitSegReader.IsValid())
629       Вызывает InitSegReader.Reset()
630       Записывает в FileOffset значение 0
632     Иначе
634       Записывает в NextParseState значение EParseState::EOS
637   Иначе
639     Записывает в NextParseState значение EParseState::ReadError
643 Возвращает NextParseState
```

<a id="sym-441115"></a>

## Electra::FParserISO13818_1::Parse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 646 · function

```
IParserISO13818_1::EParseState Electra::FParserISO13818_1::Parse(IPlayerSessionServices * InPlayerSession,IGenericDataReader * InDataReader)
```

AST · строки 646–732

```
648 Выбор ветви — switch(ParseState)
651   Ветка EParseState::Continue
653     Объявляет — EParseState NewState;
654     Тело цикла — do
656       Записывает в NewState значение ParseNextPacket(InPlayerSession, InDataReader)
654     Условие продолжения — (NewState == EParseState::Continue)
659     Записывает в ParseState значение NewState
662     Если (NewState == EParseState::EOS)
664       Возвращает EParseState::Continue
666     Выходит из ближайшего цикла или switch — break;
668   Ветка EParseState::NewProgram
670     Если (PendingUserProgramSelection.IsSet())
672       Вызывает DeselectAllPESStreams()
673       Вызывает ActivateUserStreamSelection()
675     Иначе
677       Вызывает UE_LOGF(LogElectraMPEGTSParser, Log, "Received new program, but user did not handle it.")
679     Записывает в ParseState значение EParseState::Continue
680     Выходит из ближайшего цикла или switch — break;
682   Ветка EParseState::HavePESPacket
684     Если (AvailablePESPackets.IsEmpty())
686       Записывает в ParseState значение EParseState::Continue
688     Выходит из ближайшего цикла или switch — break;
690   Ветка EParseState::Failed
692     Выходит из ближайшего цикла или switch — break;
694   Ветка EParseState::EOS
697     Перебор — for(auto& pesIt : PIDStreamData)
699       Объявляет — TSharedPtrTS<FPIDStream> pidPes = pesIt.Value;
700       Объявляет — TSharedPtrTS<FPESData> PESPacket;
701       Вызывает pidPes->FinishCurrentPESPacket(PESPacket)
702       Если (PESPacket.IsValid())
704         Вызывает AvailablePESPackets.Emplace(MoveTemp(PESPacket))
705         Возвращает EParseState::HavePESPacket
707       Иначе
712         Если (ResidualPESDataMap.Contains(pesIt.Key))
714           Записывает в PESPacket значение MakeShared<FPESData, ESPMode::ThreadSafe>()
715           Записывает в PESPacket->PID значение pesIt.Key
716           Записывает в PESPacket->StreamType значение pidPes->StreamInfo.StreamType
717           Вызывает AvailablePESPackets.Emplace(MoveTemp(PESPacket))
718           Возвращает EParseState::HavePESPacket
723     Вызывает ResidualPESDataMap.Empty()
724     Выходит из ближайшего цикла или switch — break;
726   Ветка default
728     Выходит из ближайшего цикла или switch — break;
731 Возвращает ParseState
```

<a id="sym-441116"></a>

## Electra::FParserISO13818_1::DeselectAllPESStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 734 · function

```
void Electra::FParserISO13818_1::DeselectAllPESStreams()
```

AST · строки 734–748

```
736 Перебор — for(auto& pid : PIDStreamData)
738   Объявляет — const TSharedPtrTS<FPIDStream>& ps = pid.Value;
739   Вызывает check(ps.IsValid())
740   Если (ps->Type == FPIDStream::EType::PES)
742     Записывает в ps->PacketDataBuffer значение MakeSharedTS<TArray<uint8>>()
743     Вызывает ps->GatheringSection.Reset()
744     Записывает в ps->bIsEnabled значение false
747 Вызывает ResidualPESDataMap.Empty()
```

<a id="sym-441117"></a>

## Electra::FParserISO13818_1::ActivateUserStreamSelection

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 750 · function

```
void Electra::FParserISO13818_1::ActivateUserStreamSelection()
```

AST с фрагментами · строки 750–797

```
752 Если (PendingUserProgramSelection.IsSet())
754   Объявляет — const FUserProgramSelection& sel(PendingUserProgramSelection.GetValue());
755   Если (sel.ProgramNumber >= 0)
757     Если (ProgramMap.Contains(sel.ProgramNumber))
759       Объявляет — TSharedPtrTS<FProgramMap> pm = ProgramMap[sel.ProgramNumber];
760       Цикл — for(int32 i=0; i<sel.SelectedStreamPIDs.Num(); ++i)
762         Если (sel.SelectedStreamPIDs[i] >= 32)
764           Если (pm->PESPIDStream.Contains(sel.SelectedStreamPIDs[i]))
766             Если (PIDStreamData.Contains((uint32)sel.SelectedStreamPIDs[i]))
768               Записывает в PIDStreamData[(uint32)sel.SelectedStreamPIDs[i]]->bIsEnabled значение true
770             Иначе
772               Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "PID %d not present in stream map.", sel.SelectedStreamPIDs[i])
775           Иначе
777             Вызывает UE_LOGF(LogElectraMPEGTSParser, Log, "User selected PES PID %d which does not exist in the selected program.", sel.SelectedStreamPIDs[i])
780         Иначе
782           Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "Invalid PID %d specified in program stream selection.", sel.SelectedStreamPIDs[i])
786     Иначе
788       Вызывает UE_LOGF(LogElectraMPEGTSParser, Log, "User selected program %d which does not exist in the PAT.", sel.ProgramNumber)
791   Иначе
793     Вызывает UE_LOGF(LogElectraMPEGTSParser, Log, "Not enabling any PES stream since user requested no program.")
795   Вызывает PendingUserProgramSelection.Reset()
```

<a id="sym-441118"></a>

## Electra::FParserISO13818_1::SelectProgramStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 800 · function

```
void Electra::FParserISO13818_1::SelectProgramStreams(int32 InProgramNumber,const TArray<int32> & InProgramStreamPIDsToEnable)
```

AST · строки 800–806

```
802 Объявляет — FUserProgramSelection sel;
803 Записывает в sel.ProgramNumber значение InProgramNumber
804 Записывает в sel.SelectedStreamPIDs значение InProgramStreamPIDsToEnable
805 Записывает в PendingUserProgramSelection значение sel
```

<a id="sym-441119"></a>

## Electra::FParserISO13818_1::GetPESPacket

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 808 · function

```
TSharedPtrTS<FParserISO13818_1::FPESData> Electra::FParserISO13818_1::GetPESPacket()
```

AST · строки 808–814

```
810 Вызывает check(AvailablePESPackets.Num())
811 Объявляет — TSharedPtrTS<FParserISO13818_1::FPESData> Next(AvailablePESPackets[0]);
812 Вызывает AvailablePESPackets.RemoveAt(0)
813 Возвращает MoveTemp(Next)
```

<a id="sym-441120"></a>

## Electra::FParserISO13818_1::FPIDStream::ExtractValidSections

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 817 · function

```
void Electra::FParserISO13818_1::FPIDStream::ExtractValidSections(TArray<TSharedPtrTS<TArray<uint8>>> & OutDataSections)
```

Границы Ctags · строки 817–884

```
819 Вызывает check(PacketDataBuffer.IsValid())
820 Если (!PacketDataBuffer.IsValid())
822   Завершает вызов без значения
824 Объявляет — TArray<uint8>& AccumulationBuffer = *PacketDataBuffer;
826 Цикл с условием — while(GatheringSection.bIsOpen)
829   Если (GatheringSection.TotalSize < 0 && AccumulationBuffer.Num() >= 3)
831     Записывает в GatheringSection.TotalSize значение (int32) (((uint32)(AccumulationBuffer[1] & 3) << 8U) | AccumulationBuffer[2]) + 3
834   Если (GatheringSection.TotalSize < 0 || AccumulationBuffer.Num() < GatheringSection.TotalSize)
836     Завершает вызов без значения
841   Объявляет — bool bCheckCRC = false;
843   Если (AccumulationBuffer[0] <= 3)
845     Записывает в bCheckCRC значение true
848   Иначе
848     Если (PID == 17 && AccumulationBuffer[0] == 0x42)
850       Записывает в bCheckCRC значение true
852   Объявляет — bool bIsGood = true;
853   Если (bCheckCRC)
855     Объявляет — uint32 crc = 0xffffffffU;
856     Объявляет — const uint8* SectionData = AccumulationBuffer.GetData();
857     Цикл — for(int32 i=0; i<GatheringSection.TotalSize; ++i)
859       Записывает в crc значение (crc << 8) ^ FParserISO13818_1::CRCTable[(crc >> 24) ^ (*SectionData++)]
862     Если (crc)
864       Вызывает UE_LOGF(LogElectraMPEGTSParser, VeryVerbose, "Mismatching `CRC_32` in section, ignoring section!")
865       Записывает в bIsGood значение false
868   Если (bIsGood)
870     Объявляет — TSharedPtrTS<TArray<uint8>> NewSection = MakeSharedTS<TArray<uint8>>();
871     Вызывает NewSection->Append(AccumulationBuffer.GetData(), GatheringSection.TotalSize)
872     Вызывает OutDataSections.Emplace(MoveTemp(NewSection))
875   Вызывает AccumulationBuffer.RemoveAt(0, GatheringSection.TotalSize, EAllowShrinking::No)
877   Если (AccumulationBuffer.Num() == 0 || AccumulationBuffer[0] == 0xff)
880     Вызывает GatheringSection.Reset()
881     Вызывает AccumulationBuffer.Empty()
```

<a id="sym-441121"></a>

## Electra::FParserISO13818_1::FPIDStream::ExtractValidPESPackets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 886 · function

```
void Electra::FParserISO13818_1::FPIDStream::ExtractValidPESPackets(TArray<TSharedPtrTS<FPESData>> & OutPESSections,const FCurrent & InCurrent,int32 InNumBytesAddedNow)
```

Границы Ctags · строки 886–972

```
888 Вызывает check(PacketDataBuffer.IsValid())
889 Если (!PacketDataBuffer.IsValid())
891   Завершает вызов без значения
893 Объявляет — TArray<uint8>& AccumulationBuffer = *PacketDataBuffer;
894 Цикл с условием — while(GatheringSection.bIsOpen)
897   Если (GatheringSection.TotalSize < 0 && AccumulationBuffer.Num() >= 6)
900     Если (AccumulationBuffer[0] != 0 || AccumulationBuffer[1] != 0 || AccumulationBuffer[2] != 1)
902       Вызывает UE_LOGF(LogElectraMPEGTSParser, VeryVerbose, "Supposed PES packet does not start with 0x00 0x00 0x01, ignoring!")
903       Вызывает GatheringSection.Reset()
904       Вызывает AccumulationBuffer.Empty()
905       Завершает вызов без значения
907     Записывает в GatheringSection.TotalSize значение (int32) (((uint32)AccumulationBuffer[4] << 8U) | AccumulationBuffer[5])
909     Обновляет GatheringSection.TotalSize операцией += с GatheringSection.TotalSize ? 6 : 0
911     Если (GatheringSection.TotalSize == 0 && ((AccumulationBuffer[3] & 0xf0) != 0xe0))
913       Вызывает UE_LOGF(LogElectraMPEGTSParser, VeryVerbose, "PES packet size given as 0 for a non-video stream type 0x(%02x), ignoring!", AccumulationBuffer[3])
914       Вызывает GatheringSection.Reset()
915       Вызывает AccumulationBuffer.Empty()
916       Завершает вызов без значения
920   Если ((GatheringSection.TotalSize < 0) || (GatheringSection.TotalSize > 0 && AccumulationBuffer.Num() < GatheringSection.TotalSize))
922     Если (InNumBytesAddedNow < 0)
924       Вызывает UE_LOGF(LogElectraMPEGTSParser, Verbose, "PES packet with given size of %d on PID %d is incomplete at end of stream, ignoring!", GatheringSection.TotalSize, PID)
926     Завершает вызов без значения
929   Если (GatheringSection.TotalSize > 0)
932     Объявляет — TSharedPtrTS<FPESData> NewPES = MakeSharedTS<FPESData>();
933     Записывает в NewPES->PID значение PID
934     Записывает в NewPES->StreamType значение StreamInfo.StreamType
935     Записывает в NewPES->PacketData значение MoveTemp(PacketDataBuffer)
936     Записывает в NewPES->bRandomAccessIndicator значение GatheringSection.bRandomAccessIndicator
937     Записывает в NewPES->PCR значение GatheringSection.PCR
938     Вызывает OutPESSections.Emplace(MoveTemp(NewPES))
939     Вызывает GatheringSection.Reset()
940     Записывает в PacketDataBuffer значение MakeSharedTS<TArray<uint8>>()
942   Иначе
945     Если (InNumBytesAddedNow < 0)
947       Записывает в InNumBytesAddedNow значение 0
951     Если (InCurrent.bIsStart && AccumulationBuffer.Num() > InNumBytesAddedNow)
953       Записывает в GatheringSection.TotalSize значение AccumulationBuffer.Num() - InNumBytesAddedNow
954       Объявляет — TSharedPtrTS<FPESData> NewPES = MakeSharedTS<FPESData>();
955       Записывает в NewPES->PID значение PID
956       Записывает в NewPES->StreamType значение StreamInfo.StreamType
957       Записывает в NewPES->PacketData значение MakeSharedTS<TArray<uint8>>()
958       Вызывает NewPES->PacketData->Append(AccumulationBuffer.GetData(), GatheringSection.TotalSize)
959       Записывает в NewPES->bRandomAccessIndicator значение GatheringSection.bRandomAccessIndicator
960       Записывает в NewPES->PCR значение GatheringSection.PCR
961       Вызывает OutPESSections.Emplace(MoveTemp(NewPES))
962       Вызывает AccumulationBuffer.RemoveAt(0, GatheringSection.TotalSize)
963       Записывает в GatheringSection.TotalSize значение -1
965       Записывает в GatheringSection.bRandomAccessIndicator значение InCurrent.bRandomAccessIndicator
966       Записывает в GatheringSection.PCR значение InCurrent.PCR
967       Переходит к следующей итерации — continue;
969     Завершает вызов без значения
```

<a id="sym-441122"></a>

## Electra::FParserISO13818_1::FPIDStream::ProcessPayload

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 975 · function

```
bool Electra::FParserISO13818_1::FPIDStream::ProcessPayload(TArray<FPayload> & OutPayloadResults,FBitstreamReader & InOutBR,const FCurrent & InCurrent)
```

Границы Ctags · строки 975–1093

```
977 Вызывает check(PacketDataBuffer.IsValid())
978 Если (!PacketDataBuffer.IsValid())
980   Возвращает false
982 Объявляет — TArray<uint8>& AccumulationBuffer = *PacketDataBuffer;
984 Если (Type == EType::Section)
987   Если (InCurrent.ExpectedCC >= 0 && InCurrent.ExpectedCC != InCurrent.ContinuityCounter)
989     Вызывает UE_LOGF(LogElectraMPEGTSParser, Verbose, "Mismatching `continuity_counter` in packet, dropping.")
990     Вызывает GatheringSection.Reset()
991     Возвращает false
993   Если (InCurrent.bErrorIndicator)
995     Вызывает UE_LOGF(LogElectraMPEGTSParser, Verbose, "`transport_error_indicator` set in PSI packet, dropping.")
996     Вызывает GatheringSection.Reset()
997     Возвращает false
1004   Если (InCurrent.bIsStart)
1007     Объявляет — uint32 pointer_field = InOutBR.GetBits(8);
1008     Если (pointer_field > InOutBR.GetRemainingByteLength())
1010       Вызывает UE_LOGF(LogElectraMPEGTSParser, VeryVerbose, "Section `pointer_field` points outside the packet, ignoring section!")
1011       Вызывает GatheringSection.Reset()
1012       Возвращает false
1016     Если (pointer_field && !GatheringSection.bIsOpen)
1018       Вызывает InOutBR.SkipBytes(pointer_field)
1021     Записывает в GatheringSection.bIsOpen значение true
1022     Вызывает AccumulationBuffer.Append(reinterpret_cast<const uint8*>(InOutBR.GetRemainingData()), InOutBR.GetRemainingByteLength())
1024   Иначе
1027     Если (GatheringSection.bIsOpen)
1029       Вызывает AccumulationBuffer.Append(reinterpret_cast<const uint8*>(InOutBR.GetRemainingData()), InOutBR.GetRemainingByteLength())
1032   Объявляет — TArray<TSharedPtrTS<TArray<uint8>>> DataSections;
1033   Вызывает ExtractValidSections(DataSections)
1034   Цикл — for(int32 i=0; i<DataSections.Num(); ++i)
1036     Объявляет — FPayload& Payload = OutPayloadResults.Emplace_GetRef();
1037     Записывает в Payload.Type значение EPayloadType::PSI
1038     Записывает в Payload.Data значение MoveTemp(DataSections[i])
1041 Иначе
1044   Если (!bIsEnabled)
1046     Возвращает false
1050   Если (InCurrent.ExpectedCC >= 0 && InCurrent.ExpectedCC != InCurrent.ContinuityCounter)
1052     Вызывает UE_LOGF(LogElectraMPEGTSParser, Verbose, "Mismatching `continuity_counter` in packet, dropping.")
1053     Вызывает GatheringSection.Reset()
1054     Вызывает AccumulationBuffer.Empty()
1055     Возвращает false
1057   Если (InCurrent.bErrorIndicator)
1059     Вызывает UE_LOGF(LogElectraMPEGTSParser, Verbose, "`transport_error_indicator` set in PES packet, dropping.")
1060     Вызывает GatheringSection.Reset()
1061     Вызывает AccumulationBuffer.Empty()
1062     Возвращает false
1065   Объявляет — int32 BytesAddedNow = 0;
1066   Если (InCurrent.bIsStart)
1071     Если (!GatheringSection.bIsOpen)
1073       Записывает в GatheringSection.bRandomAccessIndicator значение InCurrent.bRandomAccessIndicator
1074       Записывает в GatheringSection.PCR значение InCurrent.PCR
1076     Записывает в GatheringSection.bIsOpen значение true
1078   Если (GatheringSection.bIsOpen)
1080     Записывает в BytesAddedNow значение InOutBR.GetRemainingByteLength()
1081     Вызывает AccumulationBuffer.Append(reinterpret_cast<const uint8*>(InOutBR.GetRemainingData()), BytesAddedNow)
1083   Объявляет — TArray<TSharedPtrTS<FPESData>> PESPackets;
1084   Вызывает ExtractValidPESPackets(PESPackets, InCurrent, BytesAddedNow)
1085   Цикл — for(int32 i=0; i<PESPackets.Num(); ++i)
1087     Объявляет — FPayload& Payload = OutPayloadResults.Emplace_GetRef();
1088     Записывает в Payload.Type значение EPayloadType::PES
1089     Записывает в Payload.PESData значение MoveTemp(PESPackets[i])
1092 Возвращает true
```

<a id="sym-441123"></a>

## Electra::FParserISO13818_1::FPIDStream::FinishCurrentPESPacket

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 1095 · function

```
void Electra::FParserISO13818_1::FPIDStream::FinishCurrentPESPacket(TSharedPtrTS<FPESData> & OutPESPacket)
```

Границы Ctags · строки 1095–1109

```
1097 Если (Type == EType::PES)
1099   Объявляет — FCurrent Final;
1100   Записывает в Final.BytesSkippedUntilPayload значение 188
1101   Объявляет — TArray<TSharedPtrTS<FPESData>> PESPackets;
1102   Вызывает ExtractValidPESPackets(PESPackets, Final, -1)
1103   Вызывает check(PESPackets.Num() <= 1)
1104   Если (PESPackets.Num())
1106     Записывает в OutPESPacket значение MoveTemp(PESPackets[0])
```

<a id="sym-441124"></a>

## Electra::FParserISO13818_1::HandlePSITable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 1112 · function

```
FParserISO13818_1::ETableResult Electra::FParserISO13818_1::HandlePSITable(const FPayload & InTablePayload)
```

AST · строки 1112–1230

```
1114 Вызывает check(InTablePayload.Type == EPayloadType::PSI)
1115 Вызывает check(InTablePayload.Data.IsValid())
1117 Объявляет — FBitstreamReader br(InTablePayload.Data->GetData(), InTablePayload.Data->Num());
1119 Объявляет — uint8 table_id = (uint8) br.GetBits(8);
1120 Если (table_id == 0xff)
1122   Вызывает UE_LOGF(LogElectraMPEGTSParser, VeryVerbose, "Section `table_id` is set to fobidden value, ignoring section!")
1123   Возвращает ETableResult::Continue
1126 Объявляет — const uint32 SectionMaxSize = table_id <= 3 ? 1021 : 4093;
1127 Объявляет — const bool bCheckSSI = table_id <= 2;
1128 Объявляет — uint32 section_syntax_indicator = br.GetBits(1);
1129 Если (bCheckSSI && section_syntax_indicator == 0)
1131   Вызывает UE_LOGF(LogElectraMPEGTSParser, VeryVerbose, "Section has `section_syntax_indicator` set to 0 for table_id %u, ignoring section!", table_id)
1132   Возвращает ETableResult::Continue
1134 Объявляет — uint32 Zero = br.GetBits(1);
1135 Если ((table_id == 0 || table_id == 1 || table_id == 2 || table_id == 3) && Zero != 0)
1137   Вызывает UE_LOGF(LogElectraMPEGTSParser, VeryVerbose, "Section has `0` set to 1 for table_id %u, ignoring section!", table_id)
1138   Возвращает ETableResult::Continue
1141 Вызывает br.SkipBits(2)
1142 Объявляет — uint32 section_length = br.GetBits(12);
1143 Если (section_length > SectionMaxSize)
1145   Вызывает UE_LOGF(LogElectraMPEGTSParser, VeryVerbose, "Section has `section_length` %u exceeding %u, ignoring section!", section_length, SectionMaxSize)
1146   Возвращает ETableResult::Continue
1149 Объявляет — auto GetStandardTable = [](FPSITable& InOutTable, FBitstreamReader& InOutBR) { InOutTable.TransportOrProgramStreamId = (int32) InOutBR.GetBits(16); InOutBR.SkipBits(2); // reserved InOutTable.VersionNumber = (int16) InOutBR.GetBits(5); InOutTable.CurrentNext = (int16) InOutBR.GetBits(1); InOutTable.SectionNumber = (int32) InOutBR.GetBits(8); InOutTable.LastSectionNumber = (int32) InOutBR.GetBits(8); };
1160 Если (table_id <= 3)
1163   Если ((ParseFlags & EParserFlags::ParseFlag_IgnoreProgramStream) == EParserFlags::ParseFlag_IgnoreProgramStream && !InitSegReader.IsValid() && CurrentProgramAssociation.IsValid())
1165     Возвращает ETableResult::Continue
1168   Объявляет — FPSITable Table(Current.PID);
1169   Вызывает GetStandardTable(Table, br)
1170   Если (table_id == 0)
1172     Вызывает ProcessPAT(Table, br)
1174   Иначе
1174     Если (table_id == 2)
1176       Если (ProcessPMT(Table, br))
1178         Возвращает ETableResult::NewProgram
1181   Возвращает ETableResult::Continue
1184 Иначе
1184   Если (table_id >= 0x0c && table_id <= 0x37)
1186     Возвращает ETableResult::Continue
1189   Иначе
1189     Если (table_id >= 0x38 && table_id <= 0x3f)
1191       Возвращает ETableResult::Continue
1194     Иначе
1194       Если (table_id >= 0x40 && table_id <= 0xfe)
1199         Если (Current.PID == 17 && table_id == 0x42)
1201           Объявляет — FPSITable Table(Current.PID);
1202           Вызывает GetStandardTable(Table, br)
1203           Вызывает ProcessSDT(Table, br)
1205         Возвращает ETableResult::Continue
1215       Иначе
1228         Возвращает ETableResult::Continue
```

<a id="sym-441125"></a>

## Electra::FParserISO13818_1::HandlePSITable::__anon030a66b30102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 1150 · function

```
Electra::FParserISO13818_1::HandlePSITable::__anon030a66b30102(FPSITable& InOutTable, FBitstreamReader& InOutBR)
```

Лямбда AST · строки 1150–1157

```
1149 Захват лямбды — []
1151 Записывает в InOutTable.TransportOrProgramStreamId значение (int32) InOutBR.GetBits(16)
1152 Вызывает InOutBR.SkipBits(2)
1153 Записывает в InOutTable.VersionNumber значение (int16) InOutBR.GetBits(5)
1154 Записывает в InOutTable.CurrentNext значение (int16) InOutBR.GetBits(1)
1155 Записывает в InOutTable.SectionNumber значение (int32) InOutBR.GetBits(8)
1156 Записывает в InOutTable.LastSectionNumber значение (int32) InOutBR.GetBits(8)
```

<a id="sym-441126"></a>

## Electra::FParserISO13818_1::ProcessPAT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 1233 · function

```
bool Electra::FParserISO13818_1::ProcessPAT(const FPSITable & InTableInfo,FBitstreamReader & InOutBR)
```

AST · строки 1233–1280

```
1235 Объявляет — const uint32 kCRC32_ByteSize = 4;
1236 Объявляет — const uint32 kTableEntryByteSize = 4;
1237 Объявляет — const uint32 NumPrograms = (InOutBR.GetRemainingByteLength() - kCRC32_ByteSize) / kTableEntryByteSize;
1239 Объявляет — TSharedPtrTS<FProgramAssociation> NewProgramAssociation = MakeSharedTS<FProgramAssociation>();
1240 Записывает в NewProgramAssociation->VersionNumber значение InTableInfo.VersionNumber
1242 Цикл — for(uint32 i=0; i<NumPrograms; ++i)
1244   Объявляет — uint16 program_number = (uint16) InOutBR.GetBits(16);
1245   Вызывает InOutBR.SkipBits(3)
1246   Если (program_number == 0)
1248     Записывает в NewProgramAssociation->NetworkPID значение (int32) InOutBR.GetBits(13)
1250   Иначе
1252     Вызывает NewProgramAssociation->ProgramPIDMap.Emplace(program_number, (int32) InOutBR.GetBits(13))
1257 Если (!CurrentProgramAssociation.IsValid() || (CurrentProgramAssociation->VersionNumber != NewProgramAssociation->VersionNumber && InTableInfo.CurrentNext))
1259   Если (CurrentProgramAssociation.IsValid())
1261     Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "PAT change detected. This is not supported at the moment. Ignoring new PAT.")
1263     Возвращает false
1267   Перебор — for(auto& it : NewProgramAssociation->ProgramPIDMap)
1269     Объявляет — TSharedPtrTS<FPIDStream> ProgramPIDStream = MakeSharedTS<FPIDStream>();
1270     Записывает в ProgramPIDStream->Type значение FPIDStream::EType::Section
1271     Записывает в ProgramPIDStream->PID значение it.Value
1272     Записывает в ProgramPIDStream->ProgramID значение it.Key
1273     Вызывает PIDStreamData.Emplace(ProgramPIDStream->PID, ProgramPIDStream)
1276   Записывает в CurrentProgramAssociation значение NewProgramAssociation
1277   Возвращает true
1279 Возвращает false
```

<a id="sym-441127"></a>

## Electra::FParserISO13818_1::ProcessPMT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 1282 · function

```
bool Electra::FParserISO13818_1::ProcessPMT(const FPSITable & InTableInfo,FBitstreamReader & InOutBR)
```

AST · строки 1282–1432

```
1284 Объявляет — TSharedPtrTS<FProgramMap> NewProgramMap = MakeSharedTS<FProgramMap>();
1285 Записывает в NewProgramMap->VersionNumber значение InTableInfo.VersionNumber
1286 Записывает в NewProgramMap->Program значение InTableInfo.TransportOrProgramStreamId
1287 Записывает в NewProgramMap->ProgramStreamPID значение InTableInfo.PID
1289 Вызывает InOutBR.SkipBits(3)
1290 Записывает в NewProgramMap->PCRPid значение (int32) InOutBR.GetBits(13)
1291 Вызывает InOutBR.SkipBits(4)
1292 Объявляет — uint32 program_info_length = InOutBR.GetBits(12) & 0x3ff;
1293 Если (program_info_length)
1295   Объявляет — FBitstreamReader br(InOutBR.GetRemainingData(), program_info_length);
1296   Вызывает InOutBR.SkipBytes(program_info_length)
1297   Цикл с условием — while(br.GetRemainingByteLength())
1299     Объявляет — uint32 descriptor_tag = br.GetBits(8);
1300     Объявляет — uint32 descriptor_length = br.GetBits(8);
1302     Вызывает br.SkipBytes(descriptor_length)
1306 Цикл с условием — while(InOutBR.GetRemainingByteLength() > 4)
1308   Объявляет — FStreamCodecInformation CodecInfo;
1309   Объявляет — uint32 stream_type = InOutBR.GetBits(8);
1310   Вызывает InOutBR.SkipBits(3)
1311   Объявляет — uint32 elementary_PID = InOutBR.GetBits(13);
1312   Вызывает InOutBR.SkipBits(4)
1313   Объявляет — uint32 ES_info_length = InOutBR.GetBits(12) & 0x3ff;
1315   Если (ES_info_length)
1317     Объявляет — FBitstreamReader br(InOutBR.GetRemainingData(), ES_info_length);
1318     Вызывает InOutBR.SkipBytes(ES_info_length)
1319     Цикл с условием — while(br.GetRemainingByteLength())
1321       Вызывает ProcessDescriptor(br, stream_type, CodecInfo)
1326   Выбор ветви — switch(stream_type)
1329     Ветка 0x1b
1331       Вызывает CodecInfo.SetStreamType(EStreamType::Video)
1332       Вызывает CodecInfo.SetCodec(FStreamCodecInformation::ECodec::H264)
1333       Выходит из ближайшего цикла или switch — break;
1336     Ветка 0x24
1338       Вызывает CodecInfo.SetStreamType(EStreamType::Video)
1339       Вызывает CodecInfo.SetCodec(FStreamCodecInformation::ECodec::H265)
1340       Выходит из ближайшего цикла или switch — break;
1343     Ветка 0x03
1345       Вызывает CodecInfo.SetStreamType(EStreamType::Audio)
1346       Вызывает CodecInfo.SetCodec(FStreamCodecInformation::ECodec::Audio4CC)
1347       Вызывает CodecInfo.SetMimeType(TEXT("audio/mpeg"))
1348       Вызывает CodecInfo.SetCodec4CC(Utils::Make4CC('m','p','g','a'))
1349       Вызывает CodecInfo.SetProfile(1)
1350       Вызывает CodecInfo.SetCodecSpecifierRFC6381(TEXT("mp4a.6b"))
1351       Выходит из ближайшего цикла или switch — break;
1354     Ветка 0x0f
1356       Вызывает CodecInfo.SetStreamType(EStreamType::Audio)
1357       Вызывает CodecInfo.SetCodec(FStreamCodecInformation::ECodec::AAC)
1358       Выходит из ближайшего цикла или switch — break;
1362   Объявляет — FPESStream& PES = NewProgramMap->PESPIDStream.Emplace((int32) elementary_PID);
1363   Записывает в PES.ProgramMapPID значение InTableInfo.PID
1364   Записывает в PES.ProgramNumber значение InTableInfo.TransportOrProgramStreamId
1365   Записывает в PES.PESPID значение (int32) elementary_PID
1366   Записывает в PES.StreamInfo.CodecInfo значение CodecInfo
1367   Записывает в PES.StreamInfo.StreamType значение stream_type
1371 Если (!CurrentProgramMap.IsValid() || (CurrentProgramMap->VersionNumber != NewProgramMap->VersionNumber && InTableInfo.CurrentNext))
1373   Если (CurrentProgramMap.IsValid())
1375     Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "PMT change detected. This is not supported at the moment. Ignoring new PMT.")
1377     Возвращает false
1381   Если (CurrentProgramAssociation.IsValid())
1383     Если (CurrentProgramAssociation->ProgramPIDMap.Contains(InTableInfo.TransportOrProgramStreamId))
1385       Если (CurrentProgramAssociation->ProgramPIDMap[InTableInfo.TransportOrProgramStreamId] != InTableInfo.PID)
1387         Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "New PMT encountered for program %d on PID %d that was using PID %d until now.", InTableInfo.TransportOrProgramStreamId, InTableInfo.PID, CurrentProgramAssociation->ProgramPIDMap[InTableInfo.TransportOrProgramStreamId])
1390     Иначе
1392       Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "New PMT encountered for program %d on PID %d that is not listed in the current PAT.", InTableInfo.TransportOrProgramStreamId, InTableInfo.PID)
1395   Иначе
1397     Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "New PMT encountered for program %d on PID %d without having an established PAT yet.", InTableInfo.TransportOrProgramStreamId, InTableInfo.PID)
1401   Перебор — for(auto& it : NewProgramMap->PESPIDStream)
1403     Объявляет — TSharedPtrTS<FPIDStream> ProgramPIDStream = MakeSharedTS<FPIDStream>();
1404     Записывает в ProgramPIDStream->Type значение FPIDStream::EType::PES
1405     Записывает в ProgramPIDStream->PID значение it.Value.PESPID
1406     Записывает в ProgramPIDStream->ProgramID значение it.Value.ProgramNumber
1407     Записывает в ProgramPIDStream->StreamInfo значение it.Value.StreamInfo
1408     Вызывает PIDStreamData.Emplace(ProgramPIDStream->PID, ProgramPIDStream)
1412   Записывает в CurrentProgramMap значение NewProgramMap
1414   Вызывает ProgramMap.Emplace(InTableInfo.TransportOrProgramStreamId, NewProgramMap)
1417   Объявляет — TSharedPtrTS<FProgramTable> NewProgramTable = MakeSharedTS<FProgramTable>();
1418   Перебор — for(auto &patIt : CurrentProgramAssociation->ProgramPIDMap)
1420     Объявляет — FProgramStream ps;
1421     Объявляет — int32 pmtPid = patIt.Value;
1422     Перебор — for(auto &esIt : CurrentProgramMap->PESPIDStream)
1424       Вызывает ps.StreamTable.Emplace(esIt.Key, esIt.Value.StreamInfo)
1426     Вызывает NewProgramTable->ProgramTable.Emplace(patIt.Key, MoveTemp(ps))
1428   Записывает в CurrentProgramTable значение NewProgramTable
1429   Возвращает true
1431 Возвращает false
```

<a id="sym-441128"></a>

## Electra::FParserISO13818_1::ProcessSDT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 1435 · function

```
void Electra::FParserISO13818_1::ProcessSDT(const FPSITable & InTableInfo,FBitstreamReader & InOutBR)
```

AST · строки 1435–1476

```
1437 Объявляет — uint32 original_network_id = InOutBR.GetBits(16);
1438 Вызывает InOutBR.SkipBits(8)
1440 Цикл с условием — while(InOutBR.GetRemainingByteLength() > 4)
1442   Объявляет — uint32 service_id = InOutBR.GetBits(16);
1443   Вызывает InOutBR.SkipBits(6)
1444   Объявляет — uint32 EIT_schedule_flag = InOutBR.GetBits(1);
1445   Объявляет — uint32 EIT_present_following_flag = InOutBR.GetBits(1);
1446   Объявляет — uint32 running_status = InOutBR.GetBits(3);
1447   Объявляет — uint32 free_CA_mode = InOutBR.GetBits(1);
1448   Объявляет — uint32 descriptors_length = InOutBR.GetBits(12);
1450   Если (descriptors_length)
1452     Объявляет — FBitstreamReader br(InOutBR.GetRemainingData(), descriptors_length);
1453     Вызывает InOutBR.SkipBytes(descriptors_length)
1454     Цикл с условием — while(br.GetRemainingByteLength())
1456       Объявляет — uint32 descriptor_tag = br.GetBits(8);
1457       Объявляет — uint32 descriptor_length = br.GetBits(8);
1459       Если (descriptor_tag == 0x48)
1461         Объявляет — FBitstreamReader dr(br.GetRemainingData(), descriptor_length);
1462         Объявляет — uint32 service_type = dr.GetBits(8);
1464         Операция — (void)service_type
1465         Объявляет — uint32 service_provider_name_length = dr.GetBits(8);
1467         Вызывает dr.SkipBytes(service_provider_name_length)
1469         Объявляет — uint32 service_name_length = dr.GetBits(8);
1470         Вызывает dr.SkipBytes(service_name_length)
1472       Вызывает br.SkipBytes(descriptor_length)
```

<a id="sym-441129"></a>

## Electra::FParserISO13818_1::ProcessDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 1478 · function

```
void Electra::FParserISO13818_1::ProcessDescriptor(FBitstreamReader & InOutBR,int32 InStreamType,FStreamCodecInformation & OutCodecInfo)
```

AST · строки 1478–1585

```
1480 Объявляет — uint32 descriptor_tag = InOutBR.GetBits(8);
1481 Объявляет — uint32 descriptor_length = InOutBR.GetBits(8);
1482 Объявляет — FBitstreamReader br(InOutBR.GetRemainingData(), descriptor_length);
1483 Вызывает InOutBR.SkipBytes(descriptor_length)
1484 Выбор ветви — switch(descriptor_tag)
1487   Ветка 10
1489     Цикл с условием — while(br.GetRemainingByteLength() >= 4)
1491       Объявляет — uint8 Lang[4];
1492       Записывает в Lang[0] значение (uint8) br.GetBits(8)
1493       Записывает в Lang[1] значение (uint8) br.GetBits(8)
1494       Записывает в Lang[2] значение (uint8) br.GetBits(8)
1495       Записывает в Lang[3] значение 0
1496       Объявляет — uint8 audio_type = (uint8) br.GetBits(8);
1510       Объявляет — FString Language = StringHelpers::ISO_8859_1_ToFString(Lang, 3);
1511       Объявляет — BCP47::FLanguageTag LanguageTag;
1512       Вызывает BCP47::ParseRFC5646Tag(LanguageTag, Language)
1513       Вызывает OutCodecInfo.SetStreamLanguageTag(LanguageTag)
1514       Если (audio_type == 0 || audio_type == 0x80)
1516         Выходит из ближайшего цикла или switch — break;
1519     Выходит из ближайшего цикла или switch — break;
1522   Ветка 56
1524     Объявляет — ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet sps;
1525     Записывает в sps.profile_tier_level.general_profile_space значение (uint8) br.GetBits(2)
1526     Записывает в sps.profile_tier_level.general_tier_flag значение (uint8) br.GetBits(1)
1527     Записывает в sps.profile_tier_level.general_profile_idc значение (uint8) br.GetBits(5)
1528     Записывает в sps.profile_tier_level.general_profile_compatibility_flags значение br.GetBits(32)
1529     Записывает в sps.profile_tier_level.general_progressive_source_flag значение (uint8) br.GetBits(1)
1530     Записывает в sps.profile_tier_level.general_interlaced_source_flag значение (uint8) br.GetBits(1)
1531     Записывает в sps.profile_tier_level.general_non_packed_constraint_flag значение (uint8) br.GetBits(1)
1532     Записывает в sps.profile_tier_level.general_frame_only_constraint_flag значение (uint8) br.GetBits(1)
1533     Записывает в sps.profile_tier_level.general_constraint_indicator_flags значение br.GetBits64(44)
1534     Записывает в sps.profile_tier_level.general_level_idc значение (uint8) br.GetBits(8)
1535     Объявляет — const uint32 temporal_layer_subset_flag = br.GetBits(1);
1536     Объявляет — const uint32 HEVC_still_present_flag = br.GetBits(1);
1537     Объявляет — const uint32 HEVC_24hr_picture_present_flag = br.GetBits(1);
1538     Объявляет — const uint32 sub_pic_hrd_params_not_present_flag = br.GetBits(1);
1539     Вызывает br.SkipBits(2)
1540     Объявляет — const uint32 HDR_WCG_idc = br.GetBits(2);
1541     Если (temporal_layer_subset_flag)
1543       Объявляет — const uint32 temporal_id_min = br.GetBits(3);
1544       Вызывает br.SkipBits(5)
1545       Объявляет — const uint32 temporal_id_max = br.GetBits(3);
1546       Вызывает br.SkipBits(5)
1548     Вызывает OutCodecInfo.SetStreamType(EStreamType::Video)
1549     Вызывает OutCodecInfo.SetCodec(FStreamCodecInformation::ECodec::H265)
1550     Вызывает OutCodecInfo.SetProfileSpace(sps.profile_tier_level.general_profile_space)
1551     Вызывает OutCodecInfo.SetProfileTier(sps.profile_tier_level.general_tier_flag)
1552     Вызывает OutCodecInfo.SetProfile(sps.profile_tier_level.general_profile_idc)
1553     Вызывает OutCodecInfo.SetProfileLevel(sps.profile_tier_level.general_level_idc)
1554     Вызывает OutCodecInfo.SetProfileConstraints(sps.GetConstraintFlags())
1555     Вызывает OutCodecInfo.SetProfileCompatibilityFlags(sps.profile_tier_level.general_profile_compatibility_flags)
1556     Вызывает OutCodecInfo.SetCodecSpecifierRFC6381(sps.GetRFC6381(TEXT("hvc1")))
1557     Выходит из ближайшего цикла или switch — break;
1560   Ветка 124
1562     Объявляет — uint32 profile_and_level = br.GetBits(8);
1563     Если (descriptor_length > 1)
1565       Объявляет — uint32 AAC_type_flag = br.GetBits(1);
1566       Объявляет — uint32 SAOC_DE_flag = br.GetBits(1);
1567       Вызывает br.SkipBits(6)
1568       Если (AAC_type_flag == 1)
1570         Объявляет — uint32 AAC_type = br.GetBits(8);
1572       Цикл с условием — while(br.GetRemainingByteLength())
1575         Вызывает br.SkipBits(8)
1578     Выходит из ближайшего цикла или switch — break;
1580   Ветка default
1582     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-441130"></a>

## Electra::FParserISO13818_1::ParsePESPacket

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 1591 · function

```
IParserISO13818_1::EPESPacketResult Electra::FParserISO13818_1::ParsePESPacket(TArray<IParserISO13818_1::FESPacket> & OutPackets,TSharedPtrTS<IParserISO13818_1::FPESData> InPESPacket)
```

AST · строки 1591–1824

```
1593 Если (!InPESPacket.IsValid() || (InPESPacket->PacketData.IsValid() && InPESPacket->PacketData->Num() < 6))
1595   Возвращает EPESPacketResult::Invalid
1597 Если (!InPESPacket->PacketData.IsValid() && ParseState != EParseState::EOS)
1599   Возвращает EPESPacketResult::Invalid
1602 Объявляет — FDTSPTS DTSPTS;
1603 Объявляет — FBitstreamReader br;
1604 Объявляет — uint8 stream_id = 0xbe;
1605 Объявляет — bool bHandleStreamId = false;
1606 Если (InPESPacket->PacketData.IsValid())
1609   Объявляет — const TArray<uint8>& PESData = *(InPESPacket->PacketData);
1610   Объявляет — const uint8* Data = PESData.GetData();
1611   Если (Data[0] != 0 || Data[1] != 0 || Data[2] != 1)
1613     Возвращает EPESPacketResult::Invalid
1615   Записывает в stream_id значение Data[3]
1616   Объявляет — const int32 PES_packet_length = (int32) (((uint32)Data[4] << 8) | Data[5]);
1617   Если (PES_packet_length && PES_packet_length+6 != PESData.Num())
1620     Возвращает PES_packet_length+6 > PESData.Num() ? EPESPacketResult::Truncated : EPESPacketResult::Invalid
1622   Если (stream_id != 0xbc /* program_stream_map */ && stream_id != 0xbe /* padding_stream */ && stream_id != 0xbf /* private_stream_2 */ && stream_id != 0xf0 /* ECM */ && stream_id != 0xf1 /* EMM */ && stream_id != 0xff /* program_stream_directory */ && stream_id != 0xf2 /* Rec. ITU-T H.222.0 | ISO/IEC 13818-1 Annex A or ISO/IEC 13818-6_DSMCC_stream */ && stream_id != 0xf8 /* Rec. ITU-T H.222.1 type E */)
1631     Вызывает br.SetData(Data, PESData.NumBytes(), 6)
1632     Объявляет — const uint32 OneZero = br.GetBits(2);
1633     Объявляет — const uint32 PES_scrambling_control = br.GetBits(2);
1634     Объявляет — const uint32 PES_priority = br.GetBits(1);
1635     Объявляет — const uint32 data_alignment_indicator = br.GetBits(1);
1636     Объявляет — const uint32 copyright = br.GetBits(1);
1637     Объявляет — const uint32 original_or_copy = br.GetBits(1);
1638     Объявляет — const uint32 PTS_DTS_flags = br.GetBits(2);
1639     Объявляет — const uint32 ESCR_flag = br.GetBits(1);
1640     Объявляет — const uint32 ES_rate_flag = br.GetBits(1);
1641     Объявляет — const uint32 DSM_trick_mode_flag = br.GetBits(1);
1642     Объявляет — const uint32 additional_copy_info_flag = br.GetBits(1);
1643     Объявляет — const uint32 PES_CRC_flag = br.GetBits(1);
1644     Объявляет — const uint32 PES_extension_flag = br.GetBits(1);
1645     Объявляет — const uint32 PES_header_data_length = br.GetBits(8);
1646     Объявляет — FBitstreamReader opt(br);
1647     Вызывает br.SkipBytes(PES_header_data_length)
1648     Если (PTS_DTS_flags == 2)
1650       Объявляет — const uint32 ZeroZeroOneZero = opt.GetBits(4);
1651       Объявляет — const uint32 PTS_32_30 = opt.GetBits(3);
1652       Вызывает opt.SkipBits(1)
1653       Объявляет — const uint32 PTS_29_15 = opt.GetBits(15);
1654       Вызывает opt.SkipBits(1)
1655       Объявляет — const uint32 PTS_14_0 = opt.GetBits(15);
1656       Вызывает opt.SkipBits(1)
1657       Записывает в DTSPTS.PTS значение ((((uint64)PTS_32_30 << 30U) | ((uint64)PTS_29_15 << 15U) | (uint64)PTS_14_0) + TimestampOffset) & 0x1ffffffffULL
1659     Иначе
1659       Если (PTS_DTS_flags == 3)
1661         Объявляет — const uint32 ZeroZeroOneOne = opt.GetBits(4);
1662         Объявляет — const uint32 PTS_32_30 = opt.GetBits(3);
1663         Вызывает opt.SkipBits(1)
1664         Объявляет — const uint32 PTS_29_15 = opt.GetBits(15);
1665         Вызывает opt.SkipBits(1)
1666         Объявляет — const uint32 PTS_14_0 = opt.GetBits(15);
1667         Вызывает opt.SkipBits(1)
1668         Объявляет — const uint32 ZeroZeroZeroOne = opt.GetBits(4);
1669         Объявляет — const uint32 DTS_32_30 = opt.GetBits(3);
1670         Вызывает opt.SkipBits(1)
1671         Объявляет — const uint32 DTS_29_15 = opt.GetBits(15);
1672         Вызывает opt.SkipBits(1)
1673         Объявляет — const uint32 DTS_14_0 = opt.GetBits(15);
1674         Вызывает opt.SkipBits(1)
1675         Записывает в DTSPTS.PTS значение ((((uint64)PTS_32_30 << 30U) | ((uint64)PTS_29_15 << 15U) | (uint64)PTS_14_0) + TimestampOffset) & 0x1ffffffffULL
1676         Записывает в DTSPTS.DTS значение ((((uint64)DTS_32_30 << 30U) | ((uint64)DTS_29_15 << 15U) | (uint64)DTS_14_0) + TimestampOffset) & 0x1ffffffffULL
1678     Если (ESCR_flag)
1680       Вызывает opt.SkipBits(2)
1681       Объявляет — const uint32 ESCR_base_32_30 = opt.GetBits(3);
1682       Вызывает opt.SkipBits(1)
1683       Объявляет — const uint32 ESCR_base_29_15 = opt.GetBits(15);
1684       Вызывает opt.SkipBits(1)
1685       Объявляет — const uint32 ESCR_base_14_0 = opt.GetBits(15);
1686       Вызывает opt.SkipBits(1)
1687       Объявляет — const uint32 ESCR_extension = opt.GetBits(9);
1688       Вызывает opt.SkipBits(1)
1690     Если (ES_rate_flag)
1692       Вызывает opt.SkipBits(1)
1693       Объявляет — const uint32 ES_rate = opt.GetBits(22);
1694       Вызывает opt.SkipBits(1)
1696     Если (DSM_trick_mode_flag)
1698       Объявляет — const uint32 trick_mode_control = opt.GetBits(3);
1700       Вызывает opt.SkipBits(5)
1702     Если (additional_copy_info_flag)
1704       Вызывает opt.SkipBits(1)
1705       Объявляет — const uint32 additional_copy_info = opt.GetBits(7);
1707     Если (PES_CRC_flag)
1709       Объявляет — const uint32 previous_PES_packet_CRC = opt.GetBits(16);
1712     Записывает в bHandleStreamId значение true
1715 Иначе
1718   Записывает в bHandleStreamId значение true
1721 Если (bHandleStreamId)
1723   Объявляет — TArray<FESPacket> NewPackets;
1724   Объявляет — EPESPacketResult PESResult = EPESPacketResult::NotSupported;
1725   Объявляет — bool bSuccess = false;
1726   Объявляет — bool bFlushResiduals = ParseState == EParseState::EOS;
1727   Вызывает check(br.IsByteAligned())
1728   Выбор ветви — switch(InPESPacket->StreamType)
1731     Ветка 0x03
1733     Ветка 0x0f
1735     Ветка 0x1b
1737     Ветка 0x24
1739       Объявляет — FResidualPESData* Residuals = ResidualPESDataMap.Find(InPESPacket->PID);
1740       Если (InPESPacket->StreamType == 0x0f)
1742         Записывает в PESResult значение ParseADTSAAC(NewPackets, br, DTSPTS, Residuals, bFlushResiduals)
1744       Иначе
1744         Если (InPESPacket->StreamType == 0x03)
1746           Записывает в PESResult значение ParseMPEGAudio(NewPackets, br, DTSPTS, Residuals, bFlushResiduals)
1748         Иначе
1748           Если (InPESPacket->StreamType == 0x1b)
1750             Записывает в PESResult значение ParseAVC(NewPackets, br, DTSPTS, Residuals, bFlushResiduals)
1752           Иначе
1754             Записывает в PESResult значение ParseHEVC(NewPackets, br, DTSPTS, Residuals, bFlushResiduals)
1757       Если (PESResult == EPESPacketResult::Ok)
1759         Вызывает ResidualPESDataMap.Remove(InPESPacket->PID)
1761       Иначе
1761         Если (PESResult == EPESPacketResult::Truncated && br.GetRemainingByteLength())
1763           Если (!Residuals)
1765             Записывает в Residuals значение &ResidualPESDataMap.FindOrAdd(InPESPacket->PID)
1766             Записывает в Residuals->PID значение InPESPacket->PID
1767             Записывает в Residuals->PreviousDTSPTS значение DTSPTS
1768             Вызывает Residuals->RemainingData.Append(reinterpret_cast<const uint8*>(br.GetRemainingData()), (int32) br.GetRemainingByteLength())
1770           Иначе
1775             Объявляет — uint32 AtNow = br.GetBytePosition();
1776             Если (AtNow)
1778               Вызывает Residuals->RemainingData.RemoveAt(0, AtNow)
1781             Если (Residuals->RemainingData.IsEmpty())
1783               Вызывает ResidualPESDataMap.Remove(InPESPacket->PID)
1786           Записывает в PESResult значение EPESPacketResult::Ok
1788       Если (bFlushResiduals)
1790         Вызывает ResidualPESDataMap.Remove(InPESPacket->PID)
1792       Выходит из ближайшего цикла или switch — break;
1795     Ветка 0x87
1797       Выходит из ближайшего цикла или switch — break;
1799     Ветка default
1801       Выходит из ближайшего цикла или switch — break;
1805   Если (PESResult == EPESPacketResult::Ok)
1808     Перебор — for(auto& npit : NewPackets)
1810       Записывает в npit.StreamType значение InPESPacket->StreamType
1812     Вызывает OutPackets.Append(MoveTemp(NewPackets))
1814   Возвращает PESResult
1816 Иначе
1816   Если (stream_id == 0xbe /* padding_stream */)
1818     Возвращает EPESPacketResult::NotSupported
1820   Иначе
1822     Возвращает EPESPacketResult::NotSupported
```

<a id="sym-441131"></a>

## Electra::FParserISO13818_1::ParseADTSAAC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 1826 · function

```
FParserISO13818_1::EPESPacketResult Electra::FParserISO13818_1::ParseADTSAAC(TArray<FESPacket> & OutPackets,FBitstreamReader & InOutBR,const FDTSPTS & InDTSPTS,FResidualPESData * InResidualData,bool bFlushResiduals)
```

AST с фрагментами · строки 1826–1925

```
1828 Объявляет — FBitstreamReader br(InOutBR);
1829 Объявляет — FDTSPTS DTSPTS(InDTSPTS);
1832 Если (InResidualData && InResidualData->RemainingData.Num())
1834   Вызывает InResidualData->RemainingData.Append(reinterpret_cast<const uint8*>(InOutBR.GetRemainingData()), (int32)InOutBR.GetRemainingByteLength())
1835   Вызывает br.SetData(InResidualData->RemainingData.GetData(), InResidualData->RemainingData.Num())
1836   Записывает в DTSPTS значение InResidualData->PreviousDTSPTS
1839 Цикл — for(int32 npkt=0; ; ++npkt)
1841   Если (br.GetRemainingByteLength() < 7)
1843     Если (!InResidualData)
1845       Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "Remaining PES packet data too small to contain an ADTS header. Incorrect multiplex?")
1847     Возвращает EPESPacketResult::Truncated
1849   Если (br.GetBits(12) != 0xfff)
1851     Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "Incorrect sync value in ADTS header. Incorrect multiplex?")
1852     Возвращает EPESPacketResult::Invalid
1854   Объявляет — const uint32 mpeg_version = br.GetBits(1);
1855   Объявляет — const uint32 layer = br.GetBits(2);
1856   Объявляет — const uint32 prot_absent = br.GetBits(1);
1857   Объявляет — const uint32 profile = br.GetBits(2);
1858   Объявляет — const uint32 sampling_frequency_index = br.GetBits(4);
1859   Объявляет — const uint32 private_bit = br.GetBits(1);
1860   Объявляет — const uint32 channel_configuration = br.GetBits(3);
1861   Объявляет — const uint32 originalty = br.GetBits(1);
1862   Объявляет — const uint32 home = br.GetBits(1);
1863   Объявляет — const uint32 copyright_id = br.GetBits(1);
1864   Объявляет — const uint32 copyright_id_start = br.GetBits(1);
1865   Объявляет — const uint32 frame_length = br.GetBits(13);
1866   Объявляет — const uint32 buffer_fullness = br.GetBits(11);
1867   Объявляет — const uint32 num_frames = br.GetBits(2);
1868   Объявляет — const uint32 crc = prot_absent ? 0 : br.GetBits(16);
1869   Объявляет — const int32 FrameSize = frame_length - (prot_absent ? 7 : 9);
1870   Если (FrameSize < 0 || br.GetRemainingByteLength() < FrameSize)
1872     Возвращает EPESPacketResult::Truncated
1874   Если (num_frames > 0)
1876     Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "Multiple RDBs in ADTS frame is not supported!")
1877     Возвращает EPESPacketResult::Invalid
1879   Если (channel_configuration == 0)
1881     Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "Channel configuration 0 is not supported!")
1882     Возвращает EPESPacketResult::Invalid
1884   Объявляет — FESPacket& pkt = OutPackets.Emplace_GetRef();
1885   Записывает в pkt.bIsSyncFrame значение true
1886   Записывает в pkt.SubPacketNum значение npkt
1887   Записывает в pkt.DTS значение InDTSPTS.DTS
1888   Записывает в pkt.PTS значение InDTSPTS.PTS
1890   Записывает в pkt.CSD значение MakeSharedTS<TArray<uint8>>()
1891   Ветка препроцессора — #if 1
1892     Вызывает pkt.CSD->SetNumUninitialized(2)
1893     Объявляет — uint32 csd = (profile + 1) << 11;
1894     Обновляет csd операцией |= с sampling_frequency_index << 7
1895     Обновляет csd операцией |= с channel_configuration << 3
1896     Записывает в pkt.CSD->operator[](0) значение (uint8)(csd >> 8)
1897     Записывает в pkt.CSD->operator[](1) значение (uint8)(csd & 255)
1898     Ветка препроцессора — #else
1899       Объявляет — ElectraDecodersUtil::FElectraBitstreamWriter bw;
1900       Вызывает bw.PutBits(profile+1, 5)
1901       Вызывает bw.PutBits(sampling_frequency_index, 4)
1902       Вызывает bw.PutBits(channel_configuration, 4)
1903       Вызывает bw.PutBits(0, 3)
1904       Вызывает check(bw.IsByteAligned())
1905       Вызывает bw.AlignToBytes(0)
1906       Вызывает bw.GetArray(*pkt.CSD)
1908   Записывает в pkt.Data значение MakeSharedTS<TArray<uint8>>()
1909   Вызывает pkt.Data->Append(reinterpret_cast<const uint8*>(br.GetRemainingData()), FrameSize)
1910   Вызывает br.SkipBytes(FrameSize)
1911   Записывает в InOutBR значение br
1912   Записывает в DTSPTS значение InDTSPTS
1914   Если (InResidualData)
1916     Записывает в InResidualData->PreviousDTSPTS значение InDTSPTS
1919   Если (br.GetRemainingByteLength() == 0)
1921     Выходит из ближайшего цикла или switch — break;
1924 Возвращает EPESPacketResult::Ok
```

<a id="sym-441132"></a>

## Electra::FParserISO13818_1::ParseMPEGAudio

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 1927 · function

```
FParserISO13818_1::EPESPacketResult Electra::FParserISO13818_1::ParseMPEGAudio(TArray<FESPacket> & OutPackets,FBitstreamReader & InOutBR,const FDTSPTS & InDTSPTS,FResidualPESData * InResidualData,bool bFlushResiduals)
```

AST · строки 1927–2023

```
1929 Объявляет — FBitstreamReader br(InOutBR);
1930 Объявляет — FDTSPTS DTSPTS(InDTSPTS);
1933 Если (InResidualData && InResidualData->RemainingData.Num())
1935   Вызывает InResidualData->RemainingData.Append(reinterpret_cast<const uint8*>(InOutBR.GetRemainingData()), (int32)InOutBR.GetRemainingByteLength())
1936   Вызывает br.SetData(InResidualData->RemainingData.GetData(), InResidualData->RemainingData.Num())
1937   Записывает в DTSPTS значение InResidualData->PreviousDTSPTS
1940 Объявляет — uint32 MPEGHeaderMask = 0xfffe0c00;
1941 Объявляет — uint32 MPEGHeaderExpectedValue = 0;
1943 Объявляет — const uint8* InData = reinterpret_cast<const uint8*>(br.GetRemainingData());
1944 Объявляет — uint64 InDataLength = br.GetRemainingByteLength();
1945 Объявляет — int32 NumBytesRemaining = (int32) InDataLength;
1946 Объявляет — auto GetUINT32BE = [](const uint8* InData) -> uint32 { return (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3]); };
1950 Цикл — for(int32 npkt=0; ; ++npkt)
1952   Если (NumBytesRemaining < 4)
1954     Если (!InResidualData)
1956       Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "Remaining PES packet data too small to contain an MPEG audio frame header. Incorrect multiplex?")
1958     Возвращает EPESPacketResult::Truncated
1961   Если (NumBytesRemaining >= 3 && InData[0] == 0xff && (InData[1] & 0xe0) == 0xe0 && // sync marker (11 1-bits) ((InData[1] >> 3) & 3) >= 2 && // audio version 1 or 2 (2.5 not supported) ((InData[1] >> 1) & 3) != 0 && // layer index 1, 2 or 3 (InData[2] >> 4) != 15 && // bitrate index not 15 (InData[2] & 0x0c) != 0x0c)
1968     Объявляет — const uint32 HeaderValue = GetUINT32BE(InData);
1969     Если (MPEGHeaderExpectedValue == 0)
1971       Записывает в MPEGHeaderExpectedValue значение HeaderValue & MPEGHeaderMask
1973     Если ((HeaderValue & MPEGHeaderMask) != MPEGHeaderExpectedValue)
1976       Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "Mismatching frame header between consecutive audio frames. Incorrect multiplex?")
1977       Возвращает EPESPacketResult::Invalid
1979     Объявляет — const uint32 FrameSize = ElectraDecodersUtil::MPEG::UtilsMPEG123::GetFrameSize(HeaderValue);
1980     Если (NumBytesRemaining < (int32)FrameSize)
1982       Если (!InResidualData)
1984         Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "Remaining PES packet data too small for a complete MPEG audio frame. Incorrect multiplex?")
1986       Возвращает EPESPacketResult::Truncated
1989     Объявляет — FESPacket& pkt = OutPackets.Emplace_GetRef();
1990     Записывает в pkt.bIsSyncFrame значение true
1991     Записывает в pkt.SubPacketNum значение npkt
1992     Записывает в pkt.DTS значение InDTSPTS.DTS
1993     Записывает в pkt.PTS значение InDTSPTS.PTS
1995     Записывает в pkt.CSD значение MakeSharedTS<TArray<uint8>>()
1996     Вызывает pkt.CSD->SetNumUninitialized(4)
1997     Записывает в *reinterpret_cast<uint32*>(pkt.CSD->GetData()) значение MEDIA_TO_BIG_ENDIAN(MPEGHeaderExpectedValue)
1998     Записывает в pkt.Data значение MakeSharedTS<TArray<uint8>>()
1999     Вызывает pkt.Data->Append(InData, FrameSize)
2000     Вызывает br.SkipBytes(FrameSize)
2001     Записывает в InOutBR значение br
2002     Записывает в DTSPTS значение InDTSPTS
2004     Если (InResidualData)
2006       Записывает в InResidualData->PreviousDTSPTS значение InDTSPTS
2008     Обновляет InData операцией += с FrameSize
2009     Обновляет NumBytesRemaining операцией -= с FrameSize
2010     Если (NumBytesRemaining <= 0)
2012       Выходит из ближайшего цикла или switch — break;
2015   Иначе
2018     Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "Incorrect sync value in MPEG audio frame header. Incorrect multiplex?")
2019     Возвращает EPESPacketResult::Invalid
2022 Возвращает EPESPacketResult::Ok
```

<a id="sym-441133"></a>

## Electra::FParserISO13818_1::ParseMPEGAudio::__anon030a66b30202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 1947 · function

```
uint32 Electra::FParserISO13818_1::ParseMPEGAudio::__anon030a66b30202(const uint8* InData)
```

Лямбда AST · строки 1947–1949

```
1946 Захват лямбды — []
1948 Возвращает (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3])
```

<a id="sym-441134"></a>

## Electra::FParserISO13818_1::ParseAVC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 2025 · function

```
FParserISO13818_1::EPESPacketResult Electra::FParserISO13818_1::ParseAVC(TArray<FESPacket> & OutPackets,FBitstreamReader & InOutBR,const FDTSPTS & InDTSPTS,FResidualPESData * InResidualData,bool bFlushResiduals)
```

AST · строки 2025–2168

```
2027 Объявляет — FBitstreamReader br(InOutBR);
2028 Объявляет — FDTSPTS DTSPTS(InDTSPTS);
2031 Если (InResidualData && InResidualData->RemainingData.Num())
2033   Если (!bFlushResiduals)
2035     Вызывает InResidualData->RemainingData.Append(reinterpret_cast<const uint8*>(InOutBR.GetRemainingData()), (int32)InOutBR.GetRemainingByteLength())
2037   Вызывает br.SetData(InResidualData->RemainingData.GetData(), InResidualData->RemainingData.Num())
2038   Записывает в DTSPTS значение InResidualData->PreviousDTSPTS
2042 Цикл — for(int32 npkt=0; ; ++npkt)
2044   Объявляет — TArray<ElectraDecodersUtil::MPEG::H264::FNaluInfo> NALUs;
2045   Объявляет — const uint8* InData = reinterpret_cast<const uint8*>(br.GetRemainingData());
2046   Объявляет — uint64 InDataLength = br.GetRemainingByteLength();
2047   Если (InDataLength == 0)
2049     Выходит из ближайшего цикла или switch — break;
2052   Если (ElectraDecodersUtil::MPEG::H264::ParseBitstreamForNALUs(NALUs, InData, InDataLength))
2058     Объявляет — int32 NumAUDNalus = 0;
2059     Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
2061       Обновляет NumAUDNalus операцией += с NALUs[i].Type == 9 ? 1 : 0
2063     Если (NumAUDNalus >= (bFlushResiduals ? 1 : 2))
2065       Объявляет — int32 FirstNALUIndex = -1;
2066       Объявляет — int32 LastNALUIndex = -1;
2067       Объявляет — const int32 kSizeOfSizeField = 4;
2068       Объявляет — int32 SizeCSD = 0;
2069       Объявляет — int32 SizeData = 0;
2070       Объявляет — bool bIsIDR = false;
2072       Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
2075         Если (FirstNALUIndex < 0 && NALUs[i].Type != 9)
2077           Переходит к следующей итерации — continue;
2080         Если (NALUs[i].Type == 9)
2082           Записывает в FirstNALUIndex значение FirstNALUIndex < 0 ? i : FirstNALUIndex
2083           Записывает в LastNALUIndex значение LastNALUIndex < 0 && i > FirstNALUIndex ? i : LastNALUIndex
2084           Если (LastNALUIndex > 0)
2086             Выходит из ближайшего цикла или switch — break;
2088           Переходит к следующей итерации — continue;
2091         Если (NALUs[i].Type == 7 || NALUs[i].Type == 8)
2094           Обновляет SizeCSD операцией += с NALUs[i].Size + kSizeOfSizeField
2096         Иначе
2096           Если (NALUs[i].Type == 12)
2100           Иначе
2103             Обновляет SizeData операцией += с NALUs[i].Size + kSizeOfSizeField
2104             Если (NALUs[i].Type == 5)
2106               Записывает в bIsIDR значение true
2110       Если (FirstNALUIndex != 0)
2112         Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "First NALU in AVC packet is not an AUD")
2115       Объявляет — FESPacket& pkt = OutPackets.Emplace_GetRef();
2116       Записывает в pkt.bIsSyncFrame значение bIsIDR
2117       Записывает в pkt.SubPacketNum значение npkt
2118       Записывает в pkt.DTS значение DTSPTS.DTS
2119       Записывает в pkt.PTS значение DTSPTS.PTS
2120       Записывает в pkt.CSD значение MakeSharedTS<TArray<uint8>>()
2121       Вызывает pkt.CSD->SetNumUninitialized(SizeCSD)
2122       Записывает в pkt.Data значение MakeSharedTS<TArray<uint8>>()
2123       Вызывает pkt.Data->SetNumUninitialized(SizeData)
2124       Объявляет — uint8* CSDPtr = pkt.CSD->GetData();
2125       Объявляет — uint8* DataPtr = pkt.Data->GetData();
2128       Цикл — for(int32 i=FirstNALUIndex, iMax=bFlushResiduals?NALUs.Num():LastNALUIndex; i<iMax; ++i)
2130         Если (NALUs[i].Type == 9 || NALUs[i].Type == 12)
2133           Переходит к следующей итерации — continue;
2135         Объявляет — const bool bCSD = NALUs[i].Type == 7 || NALUs[i].Type == 8;
2136         Объявляет — uint8** DstPtr = bCSD ? &CSDPtr : &DataPtr;
2137         Объявляет — uint32 Size = (uint32)NALUs[i].Size;
2138         Записывает в *((uint32*)(*DstPtr)) значение bCSD ? MEDIA_TO_BIG_ENDIAN((uint32)1) : MEDIA_TO_BIG_ENDIAN(Size)
2139         Обновляет (*DstPtr) операцией += с 4
2140         Объявляет — uint32 Pos = NALUs[i].Offset + NALUs[i].UnitLength;
2141         Вызывает FMemory::Memcpy((*DstPtr), InData + Pos, Size)
2142         Обновляет (*DstPtr) операцией += с Size
2145       Объявляет — int32 ConsumedSize = bFlushResiduals ? (int32) br.GetRemainingByteLength() : (int32) NALUs[LastNALUIndex].Offset;
2146       Вызывает br.SkipBytes(ConsumedSize)
2147       Записывает в InOutBR значение br
2149       Если (InResidualData)
2151         Записывает в InResidualData->PreviousDTSPTS значение InDTSPTS
2154     Иначе
2157       Записывает в InOutBR значение br
2158       Возвращает EPESPacketResult::Truncated
2161   Иначе
2163     Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "Failed to parse the AVC packet for NALUs")
2164     Возвращает EPESPacketResult::Invalid
2167 Возвращает EPESPacketResult::Ok
```

<a id="sym-441135"></a>

## Electra::FParserISO13818_1::ParseHEVC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 2170 · function

```
FParserISO13818_1::EPESPacketResult Electra::FParserISO13818_1::ParseHEVC(TArray<FESPacket> & OutPackets,FBitstreamReader & InOutBR,const FDTSPTS & InDTSPTS,FResidualPESData * InResidualData,bool bFlushResiduals)
```

AST · строки 2170–2314

```
2172 Объявляет — FBitstreamReader br(InOutBR);
2173 Объявляет — FDTSPTS DTSPTS(InDTSPTS);
2176 Если (InResidualData && InResidualData->RemainingData.Num())
2178   Если (!bFlushResiduals)
2180     Вызывает InResidualData->RemainingData.Append(reinterpret_cast<const uint8*>(InOutBR.GetRemainingData()), (int32)InOutBR.GetRemainingByteLength())
2182   Вызывает br.SetData(InResidualData->RemainingData.GetData(), InResidualData->RemainingData.Num())
2183   Записывает в DTSPTS значение InResidualData->PreviousDTSPTS
2187 Цикл — for(int32 npkt=0; ; ++npkt)
2189   Объявляет — TArray<ElectraDecodersUtil::MPEG::H265::FNaluInfo> NALUs;
2190   Объявляет — const uint8* InData = reinterpret_cast<const uint8*>(br.GetRemainingData());
2191   Объявляет — uint64 InDataLength = br.GetRemainingByteLength();
2192   Если (InDataLength == 0)
2194     Выходит из ближайшего цикла или switch — break;
2197   Если (ElectraDecodersUtil::MPEG::H265::ParseBitstreamForNALUs(NALUs, InData, InDataLength))
2203     Объявляет — int32 NumAUDNalus = 0;
2204     Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
2206       Обновляет NumAUDNalus операцией += с NALUs[i].Type == 35 ? 1 : 0
2208     Если (NumAUDNalus >= (bFlushResiduals ? 1 : 2))
2210       Объявляет — int32 FirstNALUIndex = -1;
2211       Объявляет — int32 LastNALUIndex = -1;
2212       Объявляет — const int32 kSizeOfSizeField = 4;
2213       Объявляет — int32 SizeCSD = 0;
2214       Объявляет — int32 SizeData = 0;
2215       Объявляет — bool bIsSync = false;
2217       Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
2220         Если (FirstNALUIndex < 0 && NALUs[i].Type != 35)
2222           Переходит к следующей итерации — continue;
2225         Если (NALUs[i].Type == 35)
2227           Записывает в FirstNALUIndex значение FirstNALUIndex < 0 ? i : FirstNALUIndex
2228           Записывает в LastNALUIndex значение LastNALUIndex < 0 && i > FirstNALUIndex ? i : LastNALUIndex
2229           Если (LastNALUIndex > 0)
2231             Выходит из ближайшего цикла или switch — break;
2233           Переходит к следующей итерации — continue;
2236         Если (NALUs[i].Type == 32 || NALUs[i].Type == 33 || NALUs[i].Type == 34)
2239           Обновляет SizeCSD операцией += с NALUs[i].Size + kSizeOfSizeField
2241         Иначе
2241           Если (NALUs[i].Type == 38)
2245           Иначе
2248             Обновляет SizeData операцией += с NALUs[i].Size + kSizeOfSizeField
2250             Если (NALUs[i].Type >= 16 && NALUs[i].Type <= 21)
2252               Записывает в bIsSync значение true
2256       Если (FirstNALUIndex != 0)
2258         Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "First NUT in HEVC packet is not an AUD")
2261       Объявляет — FESPacket& pkt = OutPackets.Emplace_GetRef();
2262       Записывает в pkt.bIsSyncFrame значение bIsSync
2263       Записывает в pkt.SubPacketNum значение npkt
2264       Записывает в pkt.DTS значение DTSPTS.DTS
2265       Записывает в pkt.PTS значение DTSPTS.PTS
2266       Записывает в pkt.CSD значение MakeSharedTS<TArray<uint8>>()
2267       Вызывает pkt.CSD->SetNumUninitialized(SizeCSD)
2268       Записывает в pkt.Data значение MakeSharedTS<TArray<uint8>>()
2269       Вызывает pkt.Data->SetNumUninitialized(SizeData)
2270       Объявляет — uint8* CSDPtr = pkt.CSD->GetData();
2271       Объявляет — uint8* DataPtr = pkt.Data->GetData();
2274       Цикл — for(int32 i=FirstNALUIndex, iMax=bFlushResiduals?NALUs.Num():LastNALUIndex; i<iMax; ++i)
2276         Если (NALUs[i].Type == 35 || NALUs[i].Type == 38)
2279           Переходит к следующей итерации — continue;
2281         Объявляет — const bool bCSD = NALUs[i].Type == 32 || NALUs[i].Type == 33 || NALUs[i].Type == 34;
2282         Объявляет — uint8** DstPtr = bCSD ? &CSDPtr : &DataPtr;
2283         Объявляет — uint32 Size = (uint32)NALUs[i].Size;
2284         Записывает в *((uint32*)(*DstPtr)) значение bCSD ? MEDIA_TO_BIG_ENDIAN((uint32)1) : MEDIA_TO_BIG_ENDIAN(Size)
2285         Обновляет (*DstPtr) операцией += с 4
2286         Объявляет — uint32 Pos = NALUs[i].Offset + NALUs[i].UnitLength;
2287         Вызывает FMemory::Memcpy((*DstPtr), InData + Pos, Size)
2288         Обновляет (*DstPtr) операцией += с Size
2291       Объявляет — int32 ConsumedSize = bFlushResiduals ? (int32) br.GetRemainingByteLength() : (int32) NALUs[LastNALUIndex].Offset;
2292       Вызывает br.SkipBytes(ConsumedSize)
2293       Записывает в InOutBR значение br
2295       Если (InResidualData)
2297         Записывает в InResidualData->PreviousDTSPTS значение InDTSPTS
2300     Иначе
2303       Записывает в InOutBR значение br
2304       Возвращает EPESPacketResult::Truncated
2307   Иначе
2309     Вызывает UE_LOGF(LogElectraMPEGTSParser, Warning, "Failed to parse the HEVC packet for NUTs")
2310     Возвращает EPESPacketResult::Invalid
2313 Возвращает EPESPacketResult::Ok
```

<a id="sym-441136"></a>

## Electra::FParserISO13818_1::ParseCSD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 2318 · function

```
bool Electra::FParserISO13818_1::ParseCSD(FStreamCodecInformation & OutParsedCSD,const FESPacket & InFromPESPacket)
```

AST · строки 2318–2465

```
2320 Объявляет — auto GetUINT32BE = [](const uint8* InData) -> uint32 { return (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3]); };
2325 Выбор ветви — switch(InFromPESPacket.StreamType)
2328   Ветка 0x03
2330     Если (InFromPESPacket.CSD.IsValid() && InFromPESPacket.CSD->Num() == 4)
2332       Объявляет — const uint32 HeaderValue = GetUINT32BE(InFromPESPacket.CSD->GetData());
2333       Вызывает OutParsedCSD.SetStreamType(EStreamType::Audio)
2334       Вызывает OutParsedCSD.SetMimeType(TEXT("audio/mpeg"))
2335       Вызывает OutParsedCSD.SetCodec(FStreamCodecInformation::ECodec::Audio4CC)
2336       Вызывает OutParsedCSD.SetCodec4CC(Utils::Make4CC('m','p','g','a'))
2337       Вызывает OutParsedCSD.SetProfile(ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersion(HeaderValue))
2338       Вызывает OutParsedCSD.SetProfileLevel(ElectraDecodersUtil::MPEG::UtilsMPEG123::GetLayer(HeaderValue))
2339       Вызывает OutParsedCSD.SetCodecSpecifierRFC6381(TEXT("mp4a.6b"))
2340       Вызывает OutParsedCSD.SetSamplingRate(ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRate(HeaderValue))
2341       Вызывает OutParsedCSD.SetNumberOfChannels(ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelCount(HeaderValue))
2342       Вызывает OutParsedCSD.GetExtras().Set(StreamCodecInformationOptions::SamplesPerBlock, FVariantValue((int64)ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplesPerFrame(HeaderValue)))
2343       Возвращает true
2345     Выходит из ближайшего цикла или switch — break;
2348   Ветка 0x0f
2350     Если (InFromPESPacket.CSD.IsValid() && InFromPESPacket.CSD->Num())
2352       Объявляет — ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord AudioSpecificConfig;
2353       Если (AudioSpecificConfig.ParseFrom(InFromPESPacket.CSD->GetData(), InFromPESPacket.CSD->Num()))
2355         Вызывает OutParsedCSD.SetStreamType(EStreamType::Audio)
2356         Вызывает OutParsedCSD.SetMimeType(TEXT("audio/mp4"))
2357         Вызывает OutParsedCSD.SetCodec(FStreamCodecInformation::ECodec::AAC)
2358         Вызывает OutParsedCSD.SetCodecSpecificData(AudioSpecificConfig.GetCodecSpecificData())
2359         Вызывает OutParsedCSD.SetCodecSpecifierRFC6381(FString::Printf(TEXT("mp4a.40.%d"), AudioSpecificConfig.ExtAOT ? AudioSpecificConfig.ExtAOT : AudioSpecificConfig.AOT))
2360         Вызывает OutParsedCSD.SetSamplingRate(AudioSpecificConfig.ExtSamplingFrequency ? AudioSpecificConfig.ExtSamplingFrequency : AudioSpecificConfig.SamplingRate)
2361         Вызывает OutParsedCSD.SetChannelConfiguration(AudioSpecificConfig.ChannelConfiguration)
2362         Вызывает OutParsedCSD.SetNumberOfChannels(ElectraDecodersUtil::MPEG::AACUtils::GetNumberOfChannelsFromChannelConfiguration(AudioSpecificConfig.ChannelConfiguration))
2365         Если (AudioSpecificConfig.ChannelConfiguration == 1 && AudioSpecificConfig.PSSignal > 0)
2367           Вызывает OutParsedCSD.SetNumberOfChannels(2)
2369         Объявляет — const int32 NumDecodedSamplesPerBlock = AudioSpecificConfig.SBRSignal > 0 ? 2048 : 1024;
2370         Вызывает OutParsedCSD.GetExtras().Set(StreamCodecInformationOptions::SamplesPerBlock, FVariantValue((int64)NumDecodedSamplesPerBlock))
2371         Возвращает true
2374     Выходит из ближайшего цикла или switch — break;
2377   Ветка 0x1b
2379     Если (InFromPESPacket.CSD.IsValid() && InFromPESPacket.CSD->Num())
2381       Объявляет — TArray<ElectraDecodersUtil::MPEG::H264::FNaluInfo> NALUs;
2382       Если (ElectraDecodersUtil::MPEG::H264::ParseBitstreamForNALUs(NALUs, InFromPESPacket.CSD->GetData(), InFromPESPacket.CSD->Num()))
2385         Цикл — for(int32 nn=0; nn<NALUs.Num(); ++nn)
2387           Объявляет — TMap<uint32, ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet> spsmap;
2388           Если (NALUs[nn].Type == 7 && ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(spsmap, InFromPESPacket.CSD->GetData() + NALUs[nn].Offset + NALUs[nn].UnitLength, NALUs[nn].Size))
2390             Вызывает OutParsedCSD.SetStreamType(EStreamType::Video)
2391             Вызывает OutParsedCSD.SetMimeType(TEXT("video/mp4"))
2392             Вызывает OutParsedCSD.SetCodec(FStreamCodecInformation::ECodec::H264)
2393             Вызывает OutParsedCSD.SetCodecSpecificData(*InFromPESPacket.CSD)
2395             Объявляет — int32 CropL, CropR, CropT, CropB;
2396             Объявляет — int32 arW, arH;
2397             Объявляет — const ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet& sps = spsmap[spsmap.CreateConstIterator()->Key];
2398             Вызывает sps.GetCrop(CropL, CropR, CropT, CropB)
2399             Вызывает OutParsedCSD.SetResolution(FStreamCodecInformation::FResolution(sps.GetWidth() - CropL - CropR, sps.GetHeight() - CropT - CropB))
2400             Вызывает OutParsedCSD.SetCrop(FStreamCodecInformation::FCrop(CropL, CropT, CropR, CropB))
2401             Вызывает sps.GetAspect(arW, arH)
2402             Вызывает OutParsedCSD.SetAspectRatio(FStreamCodecInformation::FAspectRatio(arW, arH))
2403             Вызывает OutParsedCSD.SetFrameRate(sps.GetTiming().Denom ? FTimeFraction(sps.GetTiming().Num, sps.GetTiming().Denom) : FTimeFraction())
2404             Вызывает OutParsedCSD.SetProfile(sps.profile_idc)
2405             Вызывает OutParsedCSD.SetProfileLevel(sps.level_idc)
2406             Объявляет — uint8 Constraints = (sps.constraint_set0_flag << 7) | (sps.constraint_set1_flag << 6) | (sps.constraint_set2_flag << 5) | (sps.constraint_set3_flag << 4) | (sps.constraint_set4_flag << 3) | (sps.constraint_set5_flag << 2);
2407             Вызывает OutParsedCSD.SetProfileConstraints(Constraints)
2408             Вызывает OutParsedCSD.SetCodecSpecifierRFC6381(FString::Printf(TEXT("avc1.%02x%02x%02x"), sps.profile_idc, Constraints, sps.level_idc))
2409             Возвращает true
2414     Выходит из ближайшего цикла или switch — break;
2417   Ветка 0x24
2419     Если (InFromPESPacket.CSD.IsValid() && InFromPESPacket.CSD->Num())
2421       Объявляет — TArray<ElectraDecodersUtil::MPEG::H265::FNaluInfo> NALUs;
2422       Если (ElectraDecodersUtil::MPEG::H265::ParseBitstreamForNALUs(NALUs, InFromPESPacket.CSD->GetData(), InFromPESPacket.CSD->Num()))
2425         Цикл — for(int32 nn=0; nn<NALUs.Num(); ++nn)
2427           Объявляет — TMap<uint32, ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet> spsmap;
2428           Если (NALUs[nn].Type == 33 && ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(spsmap, InFromPESPacket.CSD->GetData() + NALUs[nn].Offset + NALUs[nn].UnitLength, NALUs[nn].Size))
2430             Вызывает OutParsedCSD.SetStreamType(EStreamType::Video)
2431             Вызывает OutParsedCSD.SetMimeType(TEXT("video/mp4"))
2432             Вызывает OutParsedCSD.SetCodec(FStreamCodecInformation::ECodec::H265)
2433             Вызывает OutParsedCSD.SetCodecSpecificData(*InFromPESPacket.CSD)
2435             Объявляет — int32 CropL, CropR, CropT, CropB;
2436             Объявляет — int32 arW, arH;
2437             Объявляет — const ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet& sps = spsmap[spsmap.CreateConstIterator()->Key];
2438             Вызывает sps.GetCrop(CropL, CropR, CropT, CropB)
2439             Вызывает OutParsedCSD.SetResolution(FStreamCodecInformation::FResolution(sps.GetWidth() - CropL - CropR, sps.GetHeight() - CropT - CropB))
2440             Вызывает OutParsedCSD.SetCrop(FStreamCodecInformation::FCrop(CropL, CropT, CropR, CropB))
2441             Вызывает sps.GetAspect(arW, arH)
2442             Вызывает OutParsedCSD.SetAspectRatio(FStreamCodecInformation::FAspectRatio(arW, arH))
2443             Вызывает OutParsedCSD.SetFrameRate(sps.GetTiming().Denom ? FTimeFraction(sps.GetTiming().Num, sps.GetTiming().Denom) : FTimeFraction())
2444             Вызывает OutParsedCSD.SetProfileSpace(sps.profile_tier_level.general_profile_space)
2445             Вызывает OutParsedCSD.SetProfileTier(sps.profile_tier_level.general_tier_flag)
2446             Вызывает OutParsedCSD.SetProfile(sps.profile_tier_level.general_profile_idc)
2447             Вызывает OutParsedCSD.SetProfileLevel(sps.profile_tier_level.general_level_idc)
2448             Вызывает OutParsedCSD.SetProfileConstraints(sps.GetConstraintFlags())
2449             Вызывает OutParsedCSD.SetProfileCompatibilityFlags(sps.profile_tier_level.general_profile_compatibility_flags)
2450             Вызывает OutParsedCSD.SetCodecSpecifierRFC6381(sps.GetRFC6381(TEXT("hvc1")))
2452             Возвращает true
2457     Выходит из ближайшего цикла или switch — break;
2459   Ветка default
2461     Выходит из ближайшего цикла или switch — break;
2464 Возвращает false
```

<a id="sym-441137"></a>

## Electra::FParserISO13818_1::ParseCSD::__anon030a66b30302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 2321 · function

```
uint32 Electra::FParserISO13818_1::ParseCSD::__anon030a66b30302(const uint8* InData)
```

Лямбда AST · строки 2321–2323

```
2320 Захват лямбды — []
2322 Возвращает (static_cast<uint32>(InData[0]) << 24) | (static_cast<uint32>(InData[1]) << 16) | (static_cast<uint32>(InData[2]) << 8) | static_cast<uint32>(InData[3])
```

<a id="sym-441138"></a>

## Electra::IParserISO13818_1::CreateParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.cpp, строка 2472 · function

```
TSharedPtrTS<IParserISO13818_1> Electra::IParserISO13818_1::CreateParser()
```

AST · строки 2472–2475

```
2474 Возвращает MakeSharedTS<FParserISO13818_1>()
```

<a id="sym-441139"></a>

## Electra::IParserISO13818_1::~IParserISO13818_1

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.h, строка 28 · prototype

```
Electra::IParserISO13818_1::~IParserISO13818_1()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441140"></a>

## Electra::IParserISO13818_1::CreateParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.h, строка 30 · prototype

```
TSharedPtrTS<IParserISO13818_1> Electra::IParserISO13818_1::CreateParser()
```

[Разбор связанной реализации](symbols-0442.md#sym-441138)

<a id="sym-441141"></a>

## Electra::IParserISO13818_1::BeginParsing

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.h, строка 84 · prototype

```
EParseState Electra::IParserISO13818_1::BeginParsing(IPlayerSessionServices * InPlayerSession,IGenericDataReader * InDataReader,EParserFlags InParseFlags,const FSourceInfo & InSourceInfo)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441142"></a>

## Electra::IParserISO13818_1::Parse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.h, строка 95 · prototype

```
EParseState Electra::IParserISO13818_1::Parse(IPlayerSessionServices * InPlayerSession,IGenericDataReader * InDataReader)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441143"></a>

## Electra::IParserISO13818_1::GetCurrentProgramTable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.h, строка 102 · prototype

```
TSharedPtrTS<const FProgramTable> Electra::IParserISO13818_1::GetCurrentProgramTable()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441144"></a>

## Electra::IParserISO13818_1::SelectProgramStreams

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.h, строка 112 · prototype

```
void Electra::IParserISO13818_1::SelectProgramStreams(int32 InProgramNumber,const TArray<int32> & InProgramStreamPIDsToEnable)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441145"></a>

## Electra::IParserISO13818_1::GetPESPacket

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.h, строка 130 · prototype

```
TSharedPtrTS<FPESData> Electra::IParserISO13818_1::GetPESPacket()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441146"></a>

## Electra::IParserISO13818_1::GetLastError

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.h, строка 135 · prototype

```
FErrorDetail Electra::IParserISO13818_1::GetLastError() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441147"></a>

## Electra::IParserISO13818_1::ParsePESPacket

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.h, строка 156 · prototype

```
EPESPacketResult Electra::IParserISO13818_1::ParsePESPacket(TArray<FESPacket> & OutPackets,TSharedPtrTS<FPESData> InPESPacket)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441148"></a>

## Electra::IParserISO13818_1::ParseCSD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.h, строка 158 · prototype

```
bool Electra::IParserISO13818_1::ParseCSD(FStreamCodecInformation & OutParsedCSD,const FESPacket & InFromPESPacket)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441149"></a>

## Electra::ENUM_CLASS_FLAGS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO13818-1.h, строка 160 · prototype

```
Electra::ENUM_CLASS_FLAGS(IParserISO13818_1::EParserFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-441150"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 40 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraMP4Parser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-441151"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraMP4Parser)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-441152"></a>

## Electra::Utils::ValueFromBigEndian

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 49 · function

```
T Electra::Utils::ValueFromBigEndian(const T value)
```

Возвращает результат MEDIA_FROM_BIG_ENDIAN с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает MEDIA_FROM_BIG_ENDIAN(value)
```

<a id="sym-441153"></a>

## Electra::Utils::ValueToBigEndian

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 55 · function

```
T Electra::Utils::ValueToBigEndian(const T value)
```

Возвращает результат MEDIA_TO_BIG_ENDIAN с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает MEDIA_TO_BIG_ENDIAN(value)
```

<a id="sym-441154"></a>

## Electra::Utils::Printable4CC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 60 · function

```
FString Electra::Utils::Printable4CC(const uint32 In4CC)
```

AST · строки 60–78

```
62 Объявляет — FString Out;
64 Цикл — for(uint32 i=0, Atom=In4CC; i<4; ++i, Atom<<=8)
66   Объявляет — int32 v = Atom >> 24;
67   Если ((v >= 'A' && v <= 'Z') || (v >= 'a' && v <= 'z') || (v >= '0' && v <= '9') || v == '_' || v == '.')
69     Вызывает Out.AppendChar(v)
71   Иначе
74     Возвращает FString::Printf(TEXT("%08x"), In4CC)
77 Возвращает Out
```

<a id="sym-441155"></a>

## Electra::FMP4BoxReader::FMP4BoxReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 90 · function

```
Electra::FMP4BoxReader::FMP4BoxReader(IGenericDataReader * InDataReader,IParserISO14496_12::IBoxCallback * InBoxParseCallback)
```

AST · строки 90–96

```
91 Инициализирует — : DataReader(InDataReader) , BoxParseCallback(InBoxParseCallback) , DataDuplicationBuffer(nullptr)
95 Вызывает check(DataReader)
```

<a id="sym-441156"></a>

## Electra::FMP4BoxReader::~FMP4BoxReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 98 · function

```
Electra::FMP4BoxReader::~FMP4BoxReader()
```

AST · строки 98–100

```
99 Пустое тело функции.
```

<a id="sym-441157"></a>

## Electra::FMP4BoxReader::IsAtEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 102 · function

```
bool Electra::FMP4BoxReader::IsAtEOF() const
```

Возвращает результат DataReader->HasReachedEOF без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает DataReader->HasReachedEOF()
```

<a id="sym-441158"></a>

## Electra::FMP4BoxReader::GetCurrentReadOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 107 · function

```
int64 Electra::FMP4BoxReader::GetCurrentReadOffset() const
```

Возвращает результат DataReader->GetCurrentOffset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает DataReader->GetCurrentOffset()
```

<a id="sym-441159"></a>

## Electra::FMP4BoxReader::Read

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 113 · function

```
UEMediaError Electra::FMP4BoxReader::Read(T & value)
```

AST · строки 113–136

```
115 Объявляет — T Temp = 0;
116 Объявляет — int64 NumToRead = sizeof(T);
117 Объявляет — int64 NumRead = DataReader->ReadData(&Temp, NumToRead, -1);
118 Если (NumRead == NumToRead)
120   Если (DataDuplicationBuffer)
122     Вызывает DataDuplicationBuffer->Append((const uint8*)&Temp, NumToRead)
124   Записывает в value значение Utils::ValueFromBigEndian(Temp)
125   Возвращает UEMEDIA_ERROR_OK
127 Иначе
127   Если (DataReader->HasReadBeenAborted())
129     Возвращает UEMEDIA_ERROR_ABORTED
131   Иначе
131     Если (NumRead < NumToRead || DataReader->HasReachedEOF())
133       Возвращает UEMEDIA_ERROR_INSUFFICIENT_DATA
135 Возвращает UEMEDIA_ERROR_READ_ERROR
```

<a id="sym-441160"></a>

## Electra::FMP4BoxReader::ReadString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 138 · function

```
UEMediaError Electra::FMP4BoxReader::ReadString(FString & OutString,uint32 MaxBytes,bool bIsUTF8=true)
```

AST · строки 138–191

```
140 Объявляет — TArray<uint8> Buf;
141 Вызывает Buf.Reserve(MaxBytes)
143 Объявляет — auto ConvFromBuf = [](const TArray<uint8>& SrcBuf, bool bIsUTF8) -> FString { if (bIsUTF8) { FUTF8ToTCHAR cnv((const ANSICHAR*)SrcBuf.GetData(), SrcBuf.Num()); return FString::ConstructFromPtrSize(cnv.Get(), cnv.Length()); } else { return FString::ConstructFromPtrSize((const char*)SrcBuf.GetData(), SrcBuf.Num()); } };
156 Вызывает OutString.Empty()
157 Если (MaxBytes == 0)
159   Возвращает UEMEDIA_ERROR_OK
161 Объявляет — uint8 FirstByte = 0;
162 Цикл — for(uint32 i = 0; i < MaxBytes; ++i)
164   Объявляет — uint8 NextChar;
165   Объявляет — UEMediaError Error = Read(NextChar);
166   Если (Error != UEMEDIA_ERROR_OK)
168     Возвращает Error
170   Если (NextChar == 0)
172     Записывает в OutString значение ConvFromBuf(Buf, bIsUTF8)
173     Возвращает UEMEDIA_ERROR_OK
175   Если (i == 0)
177     Записывает в FirstByte значение NextChar
179   Вызывает Buf.Add(NextChar)
184 Если (FirstByte + 1 == MaxBytes)
186   Вызывает Buf.RemoveAt(0)
187   Записывает в OutString значение ConvFromBuf(Buf, bIsUTF8)
188   Возвращает UEMEDIA_ERROR_OK
190 Возвращает UEMEDIA_ERROR_INSUFFICIENT_DATA
```

<a id="sym-441161"></a>

## Electra::FMP4BoxReader::ReadString::__anona514a7280102

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 144 · function

```
FString Electra::FMP4BoxReader::ReadString::__anona514a7280102(const TArray<uint8>& SrcBuf, bool bIsUTF8)
```

Лямбда AST · строки 144–154

```
143 Захват лямбды — []
145 Если (bIsUTF8)
147   Объявляет — FUTF8ToTCHAR cnv((const ANSICHAR*)SrcBuf.GetData(), SrcBuf.Num());
148   Возвращает FString::ConstructFromPtrSize(cnv.Get(), cnv.Length())
150 Иначе
152   Возвращает FString::ConstructFromPtrSize((const char*)SrcBuf.GetData(), SrcBuf.Num())
```

<a id="sym-441162"></a>

## Electra::FMP4BoxReader::ReadBytes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 193 · function

```
UEMediaError Electra::FMP4BoxReader::ReadBytes(void * Buffer,int64 NumBytes)
```

AST · строки 193–228

```
195 Если (NumBytes == 0)
197   Возвращает UEMEDIA_ERROR_OK
200 Объявляет — int64 NumRead = 0;
201 Если (!Buffer && DataDuplicationBuffer)
203   Объявляет — int32 BufferSizeNow = DataDuplicationBuffer->Num();
204   Вызывает DataDuplicationBuffer->AddUninitialized((int32)NumBytes)
205   Записывает в NumRead значение DataReader->ReadData(DataDuplicationBuffer->GetData() + BufferSizeNow, NumBytes, -1)
207 Иначе
209   Записывает в NumRead значение DataReader->ReadData(Buffer, NumBytes, -1)
210   Если (NumRead == NumBytes && DataDuplicationBuffer)
212     Вызывает DataDuplicationBuffer->Append((const uint8*)Buffer, (int32)NumBytes)
215 Если (NumRead == NumBytes)
217   Возвращает UEMEDIA_ERROR_OK
219 Иначе
219   Если (DataReader->HasReadBeenAborted())
221     Возвращает UEMEDIA_ERROR_ABORTED
223   Иначе
223     Если (DataReader->HasReachedEOF())
225       Возвращает UEMEDIA_ERROR_INSUFFICIENT_DATA
227 Возвращает UEMEDIA_ERROR_READ_ERROR
```

<a id="sym-441163"></a>

## Electra::FMP4BoxReader::NotifyStartOfBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 230 · function

```
IParserISO14496_12::IBoxCallback::EParseContinuation Electra::FMP4BoxReader::NotifyStartOfBox(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset)
```

AST · строки 230–237

```
232 Если (BoxParseCallback)
234   Возвращает BoxParseCallback->OnFoundBox(InBoxType, InBoxSize, InStartOffset, InDataOffset)
236 Возвращает IParserISO14496_12::IBoxCallback::EParseContinuation::Stop
```

<a id="sym-441164"></a>

## Electra::FMP4BoxReader::NotifyEndOfBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 239 · function

```
IParserISO14496_12::IBoxCallback::EParseContinuation Electra::FMP4BoxReader::NotifyEndOfBox(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset)
```

AST · строки 239–246

```
241 Если (BoxParseCallback)
243   Возвращает BoxParseCallback->OnEndOfBox(InBoxType, InBoxSize, InStartOffset, InDataOffset)
245 Возвращает IParserISO14496_12::IBoxCallback::EParseContinuation::Stop
```

<a id="sym-441165"></a>

## Electra::FMP4BoxReader::SetDataDuplicationBuffer

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 249 · function

```
void Electra::FMP4BoxReader::SetDataDuplicationBuffer(TArray<uint8> * InDataDuplicationBuffer)
```

Выполняет присваивание DataDuplicationBuffer из InDataDuplicationBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–252

```
251 Записывает в DataDuplicationBuffer значение InDataDuplicationBuffer
```

<a id="sym-441166"></a>

## Electra::FMP4BoxReader::ScopedDataDuplication::ScopedDataDuplication

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 257 · function

```
Electra::FMP4BoxReader::ScopedDataDuplication::ScopedDataDuplication(FMP4BoxReader * InBoxReader,TArray<uint8> & DuplicationBuffer)
```

AST · строки 257–261

```
258 Инициализирует — : BoxReader(InBoxReader)
260 Вызывает BoxReader->SetDataDuplicationBuffer(&DuplicationBuffer)
```

<a id="sym-441167"></a>

## Electra::FMP4BoxReader::ScopedDataDuplication::~ScopedDataDuplication

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 262 · function

```
Electra::FMP4BoxReader::ScopedDataDuplication::~ScopedDataDuplication()
```

Передаёт управление BoxReader->SetDataDuplicationBuffer с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает BoxReader->SetDataDuplicationBuffer(nullptr)
```

<a id="sym-441168"></a>

## Electra::FMP4BoxReader::ScopedDataDuplication::ScopedDataDuplication

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 267 · prototype

```
Electra::FMP4BoxReader::ScopedDataDuplication::ScopedDataDuplication()
```

Реализация для этой записи пока не установлена.

<a id="sym-441169"></a>

## Electra::FMP4BoxReader::FMP4BoxReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 272 · prototype

```
Electra::FMP4BoxReader::FMP4BoxReader()
```

Явное объявление · строки 272–272

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441170"></a>

## Electra::FMP4BoxReader::FMP4BoxReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 273 · prototype

```
Electra::FMP4BoxReader::FMP4BoxReader(const FMP4BoxReader &)
```

Явное объявление · строки 273–273

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441171"></a>

## Electra::FDataBufferReader::FDataBufferReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 285 · function

```
Electra::FDataBufferReader::FDataBufferReader(const TArray<uint8> & InDataBufferToReadFrom,int64 InBaseOffset=0)
```

AST · строки 285–286

```
285 Инициализирует — : DataBufferRef(InDataBufferToReadFrom), BaseOffset(InBaseOffset)
286 Пустое тело функции.
```

<a id="sym-441172"></a>

## Electra::FDataBufferReader::~FDataBufferReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 287 · prototype

```
Electra::FDataBufferReader::~FDataBufferReader()
```

Явное объявление · строки 287–287

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441173"></a>

## Electra::FDataBufferReader::ReadData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 288 · function

```
int64 Electra::FDataBufferReader::ReadData(void * IntoBuffer,int64 NumBytesToRead,int64 InFromOffset)
```

AST · строки 288–301

```
290 Объявляет — int64 NumAvail = DataBufferRef.Num() - CurrentOffset;
291 Если (NumAvail >= NumBytesToRead)
293   Если (IntoBuffer)
295     Вызывает FMemory::Memcpy(IntoBuffer, DataBufferRef.GetData() + CurrentOffset, NumBytesToRead)
297   Обновляет CurrentOffset операцией += с NumBytesToRead
298   Возвращает NumBytesToRead
300 Возвращает -1
```

<a id="sym-441174"></a>

## Electra::FDataBufferReader::HasReachedEOF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 302 · function

```
bool Electra::FDataBufferReader::HasReachedEOF() const
```

AST · строки 302–303

```
303 Возвращает CurrentOffset >= DataBufferRef.Num()
```

<a id="sym-441175"></a>

## Electra::FDataBufferReader::HasReadBeenAborted

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 304 · function

```
bool Electra::FDataBufferReader::HasReadBeenAborted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 304–305

```
305 Возвращает false
```

<a id="sym-441176"></a>

## Electra::FDataBufferReader::GetCurrentOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 306 · function

```
int64 Electra::FDataBufferReader::GetCurrentOffset() const
```

AST · строки 306–307

```
307 Возвращает CurrentOffset + BaseOffset
```

<a id="sym-441177"></a>

## Electra::FDataBufferReader::GetTotalSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 308 · function

```
int64 Electra::FDataBufferReader::GetTotalSize() const
```

AST · строки 308–309

```
309 Вызывает check(!"this should not be called")
309 Возвращает -1
```

<a id="sym-441178"></a>

## Electra::FMP4ParseInfo::FMP4ParseInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 330 · function

```
Electra::FMP4ParseInfo::FMP4ParseInfo()
```

AST · строки 330–331

```
331 Пустое тело функции.
```

<a id="sym-441179"></a>

## Electra::FMP4ParseInfo::~FMP4ParseInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 333 · prototype

```
Electra::FMP4ParseInfo::~FMP4ParseInfo()
```

[Разбор связанной реализации](symbols-0442.md#sym-441740)

<a id="sym-441180"></a>

## Electra::FMP4ParseInfo::Parse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 335 · prototype

```
UEMediaError Electra::FMP4ParseInfo::Parse(FMP4BoxReader * Reader,IPlayerSessionServices * PlayerSession,const FMP4ParseInfo * InOptionalMoovParseInfo)
```

[Разбор связанной реализации](symbols-0442.md#sym-441742)

<a id="sym-441181"></a>

## Electra::FMP4ParseInfo::ReadBoxTypeAndSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 344 · prototype

```
UEMediaError Electra::FMP4ParseInfo::ReadBoxTypeAndSize(IParserISO14496_12::FBoxType & OutBoxType,int64 & OutBoxSize,uint8 * InOutUUID)
```

[Разбор связанной реализации](symbols-0442.md#sym-441741)

Комментарий исходника

```
Reads the type and size of the next box. If the box is an uuid box the 16 byte uuid is stored in the provided buffer.

@param OutBoxType - Receives the type of the next box
@param OutBoxSize - Receives the size of the next box
@param InOutUUID - A 16 byte buffer to put the UUID into if the box is of type 'uuid'
```

<a id="sym-441182"></a>

## Electra::FMP4ParseInfo::Reader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 346 · function

```
FMP4BoxReader * Electra::FMP4ParseInfo::Reader()
```

AST · строки 346–349

```
348 Возвращает BoxReader
```

<a id="sym-441183"></a>

## Electra::FMP4ParseInfo::PushReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 351 · function

```
void Electra::FMP4ParseInfo::PushReader(FMP4BoxReader * InNewReader)
```

AST · строки 351–355

```
353 Вызывает BoxReaders.Push(BoxReader)
354 Записывает в BoxReader значение InNewReader
```

<a id="sym-441184"></a>

## Electra::FMP4ParseInfo::PopReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 357 · function

```
void Electra::FMP4ParseInfo::PopReader()
```

AST · строки 357–360

```
359 Записывает в BoxReader значение BoxReaders.Pop()
```

<a id="sym-441185"></a>

## Electra::FMP4ParseInfo::GetCurrentFtypBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 362 · function

```
FMP4Box * Electra::FMP4ParseInfo::GetCurrentFtypBox() const
```

AST · строки 362–365

```
364 Возвращает CurrentFtypBox
```

<a id="sym-441186"></a>

## Electra::FMP4ParseInfo::GetCurrentStypBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 367 · function

```
FMP4Box * Electra::FMP4ParseInfo::GetCurrentStypBox() const
```

AST · строки 367–370

```
369 Возвращает CurrentStypBox
```

<a id="sym-441187"></a>

## Electra::FMP4ParseInfo::GetCurrentMoovBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 372 · function

```
FMP4Box * Electra::FMP4ParseInfo::GetCurrentMoovBox() const
```

AST · строки 372–375

```
374 Возвращает CurrentMoovBox
```

<a id="sym-441188"></a>

## Electra::FMP4ParseInfo::GetCurrentMoofBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 377 · function

```
FMP4Box * Electra::FMP4ParseInfo::GetCurrentMoofBox() const
```

AST · строки 377–380

```
379 Возвращает CurrentMoofBox
```

<a id="sym-441189"></a>

## Electra::FMP4ParseInfo::GetCurrentSidxBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 382 · function

```
FMP4Box * Electra::FMP4ParseInfo::GetCurrentSidxBox() const
```

AST · строки 382–385

```
384 Возвращает CurrentSidxBox
```

<a id="sym-441190"></a>

## Electra::FMP4ParseInfo::GetNumberOfEMSGBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 387 · function

```
int32 Electra::FMP4ParseInfo::GetNumberOfEMSGBoxes() const
```

Возвращает результат EMSGBoxes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает EMSGBoxes.Num()
```

<a id="sym-441191"></a>

## Electra::FMP4ParseInfo::GetEMSGBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 391 · function

```
FMP4Box * Electra::FMP4ParseInfo::GetEMSGBox(int32 Index) const
```

AST · строки 391–394

```
393 Возвращает Index < EMSGBoxes.Num() ? EMSGBoxes[Index] : nullptr
```

<a id="sym-441192"></a>

## Electra::FMP4ParseInfo::GetCurrentTrackBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 396 · function

```
FMP4Box * Electra::FMP4ParseInfo::GetCurrentTrackBox() const
```

AST · строки 396–399

```
398 Возвращает CurrentTrackBox
```

<a id="sym-441193"></a>

## Electra::FMP4ParseInfo::GetCurrentHandlerBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 401 · function

```
FMP4Box * Electra::FMP4ParseInfo::GetCurrentHandlerBox() const
```

AST · строки 401–404

```
403 Возвращает CurrentHandlerBox
```

<a id="sym-441194"></a>

## Electra::FMP4ParseInfo::GetCurrentMediaHandlerBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 406 · function

```
FMP4Box * Electra::FMP4ParseInfo::GetCurrentMediaHandlerBox() const
```

AST · строки 406–409

```
408 Возвращает CurrentMediaHandlerBox
```

<a id="sym-441195"></a>

## Electra::FMP4ParseInfo::ReadAndParseNextBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 411 · prototype

```
UEMediaError Electra::FMP4ParseInfo::ReadAndParseNextBox(FMP4Box * ParentBox,int64 BoxEndByteOffset=-1)
```

[Разбор связанной реализации](symbols-0442.md#sym-441743)

<a id="sym-441196"></a>

## Electra::FMP4ParseInfo::GetRootBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 413 · function

```
const FMP4Box * Electra::FMP4ParseInfo::GetRootBox() const
```

AST · строки 413–416

```
415 Возвращает RootBox
```

<a id="sym-441197"></a>

## Electra::FMP4ParseInfo::LogMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 418 · function

```
void Electra::FMP4ParseInfo::LogMessage(IInfoLog::ELevel InLevel,const FString & InMessage)
```

AST · строки 418–424

```
420 Если (PlayerSession)
422   Вызывает PlayerSession->PostLog(Facility::EFacility::MP4Parser, InLevel, InMessage)
```

<a id="sym-441198"></a>

## Electra::FMP4ParseInfo::ShouldParseTimecodeInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 426 · function

```
bool Electra::FMP4ParseInfo::ShouldParseTimecodeInfo() const
```

AST · строки 426–429

```
428 Возвращает bShouldParseTimecodeInfo
```

<a id="sym-441199"></a>

## Electra::FMP4ParseInfo::FMP4ParseInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 431 · prototype

```
Electra::FMP4ParseInfo::FMP4ParseInfo(const FMP4ParseInfo &)
```

Явное объявление · строки 431–431

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441200"></a>

## Electra::FMP4ParseInfo::SetCurrentFtypBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 433 · function

```
void Electra::FMP4ParseInfo::SetCurrentFtypBox(FMP4Box * FtypBox)
```

Выполняет присваивание CurrentFtypBox из FtypBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 433–436

```
435 Записывает в CurrentFtypBox значение FtypBox
```

<a id="sym-441201"></a>

## Electra::FMP4ParseInfo::SetCurrentStypBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 438 · function

```
void Electra::FMP4ParseInfo::SetCurrentStypBox(FMP4Box * StypBox)
```

Выполняет присваивание CurrentStypBox из StypBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 438–441

```
440 Записывает в CurrentStypBox значение StypBox
```

<a id="sym-441202"></a>

## Electra::FMP4ParseInfo::SetCurrentMoovBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 443 · function

```
void Electra::FMP4ParseInfo::SetCurrentMoovBox(FMP4Box * MoovBox)
```

Выполняет присваивание CurrentMoovBox из MoovBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 443–446

```
445 Записывает в CurrentMoovBox значение MoovBox
```

<a id="sym-441203"></a>

## Electra::FMP4ParseInfo::SetCurrentMoofBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 448 · function

```
void Electra::FMP4ParseInfo::SetCurrentMoofBox(FMP4Box * MoofBox)
```

Выполняет присваивание CurrentMoofBox из MoofBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 448–451

```
450 Записывает в CurrentMoofBox значение MoofBox
```

<a id="sym-441204"></a>

## Electra::FMP4ParseInfo::SetCurrentSidxBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 453 · function

```
void Electra::FMP4ParseInfo::SetCurrentSidxBox(FMP4Box * SidxBox)
```

Выполняет присваивание CurrentSidxBox из SidxBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 453–456

```
455 Записывает в CurrentSidxBox значение SidxBox
```

<a id="sym-441205"></a>

## Electra::FMP4ParseInfo::AddEMSGBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 458 · function

```
void Electra::FMP4ParseInfo::AddEMSGBox(FMP4Box * EmsgBox)
```

Передаёт управление EMSGBoxes.Emplace с аргументами EmsgBox. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает EMSGBoxes.Emplace(EmsgBox)
```

<a id="sym-441206"></a>

## Electra::FMP4ParseInfo::SetCurrentTrackBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 463 · function

```
void Electra::FMP4ParseInfo::SetCurrentTrackBox(FMP4Box * TrackBox)
```

Выполняет присваивание CurrentTrackBox из TrackBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 463–466

```
465 Записывает в CurrentTrackBox значение TrackBox
```

<a id="sym-441207"></a>

## Electra::FMP4ParseInfo::SetCurrentHandlerBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 468 · function

```
void Electra::FMP4ParseInfo::SetCurrentHandlerBox(FMP4Box * HandlerBox)
```

Выполняет присваивание CurrentHandlerBox из HandlerBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 468–471

```
470 Записывает в CurrentHandlerBox значение HandlerBox
```

<a id="sym-441208"></a>

## Electra::FMP4ParseInfo::SetCurrentMediaHandlerBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 473 · function

```
void Electra::FMP4ParseInfo::SetCurrentMediaHandlerBox(FMP4Box * MediaHandlerBox)
```

Выполняет присваивание CurrentMediaHandlerBox из MediaHandlerBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 473–476

```
475 Записывает в CurrentMediaHandlerBox значение MediaHandlerBox
```

<a id="sym-441209"></a>

## Electra::FMP4ParseInfo::IncreaseNestingLevel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 478 · function

```
void Electra::FMP4ParseInfo::IncreaseNestingLevel()
```

AST · строки 478–481

```
480 Операция — ++BoxNestingLevel
```

<a id="sym-441210"></a>

## Electra::FMP4ParseInfo::DecreaseNestingLevel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 482 · function

```
void Electra::FMP4ParseInfo::DecreaseNestingLevel()
```

AST · строки 482–485

```
484 Операция — --BoxNestingLevel
```

<a id="sym-441211"></a>

## Electra::FMP4ParseInfo::GetNestingLevel

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 486 · function

```
int32 Electra::FMP4ParseInfo::GetNestingLevel() const
```

AST · строки 486–489

```
488 Возвращает BoxNestingLevel
```

<a id="sym-441212"></a>

## Electra::FMP4Box::FMP4Box

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 522 · function

```
Electra::FMP4Box::FMP4Box(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 522–534

```
523 Инициализирует — : ParentBox(nullptr) , BoxType(InBoxType) , BoxSize(InBoxSize) , StartOffset(InStartOffset) , DataOffset(InDataOffset) , bIsLeafBox(bInIsLeafBox) , FillerData(nullptr)
531 Ветка препроцессора — #if MEDIA_DEBUG_HAS_BOX_NAMES
532   Записывает в * ((uint32*)DbgBoxName) значение MEDIA_TO_BIG_ENDIAN(BoxType)
```

<a id="sym-441213"></a>

## Electra::FMP4Box::~FMP4Box

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 536 · function

```
Electra::FMP4Box::~FMP4Box()
```

AST · строки 536–544

```
538 Цикл — for(int32 i = 0, iMax = ChildBoxes.Num(); i < iMax; ++i)
540   Операция — delete ChildBoxes[i]
542 Вызывает ChildBoxes.Empty()
543 Операция — delete FillerData
```

<a id="sym-441214"></a>

## Electra::FMP4Box::GetType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 546 · function

```
IParserISO14496_12::FBoxType Electra::FMP4Box::GetType() const
```

AST · строки 546–549

```
548 Возвращает BoxType
```

<a id="sym-441215"></a>

## Electra::FMP4Box::GetBoxNameString

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 552 · function

```
FString Electra::FMP4Box::GetBoxNameString(const char InBoxName[4])
```

AST · строки 552–555

```
554 Возвращает FString::Printf(TEXT("%c%c%c%c"), TCHAR(InBoxName[0]?InBoxName[0]:'?'), TCHAR(InBoxName[1]?InBoxName[1]:'?'), TCHAR(InBoxName[2]?InBoxName[2]:'?'), TCHAR(InBoxName[3]?InBoxName[3]:'?'))
```

<a id="sym-441216"></a>

## Electra::FMP4Box::GetBoxName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 557 · function

```
FString Electra::FMP4Box::GetBoxName() const
```

Возвращает результат GetBoxNameString с аргументами DbgBoxName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает GetBoxNameString(DbgBoxName)
```

<a id="sym-441217"></a>

## Electra::FMP4Box::IsLeafBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 563 · function

```
bool Electra::FMP4Box::IsLeafBox() const
```

AST · строки 563–566

```
565 Возвращает bIsLeafBox
```

<a id="sym-441218"></a>

## Electra::FMP4Box::GetDataSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 568 · function

```
int64 Electra::FMP4Box::GetDataSize() const
```

AST · строки 568–571

```
570 Возвращает BoxSize - (DataOffset - StartOffset)
```

<a id="sym-441219"></a>

## Electra::FMP4Box::GetStartOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 573 · function

```
int64 Electra::FMP4Box::GetStartOffset() const
```

AST · строки 573–576

```
575 Возвращает StartOffset
```

<a id="sym-441220"></a>

## Electra::FMP4Box::GetDataOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 578 · function

```
int64 Electra::FMP4Box::GetDataOffset() const
```

AST · строки 578–581

```
580 Возвращает DataOffset
```

<a id="sym-441221"></a>

## Electra::FMP4Box::GetSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 583 · function

```
int64 Electra::FMP4Box::GetSize() const
```

AST · строки 583–586

```
585 Возвращает BoxSize
```

<a id="sym-441222"></a>

## Electra::FMP4Box::GetParentBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 588 · function

```
const FMP4Box * Electra::FMP4Box::GetParentBox() const
```

AST · строки 588–591

```
590 Возвращает ParentBox
```

<a id="sym-441223"></a>

## Electra::FMP4Box::AddChildBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 593 · function

```
void Electra::FMP4Box::AddChildBox(FMP4Box * Child)
```

AST · строки 593–597

```
595 Записывает в Child->ParentBox значение this
596 Вызывает ChildBoxes.Push(Child)
```

<a id="sym-441224"></a>

## Electra::FMP4Box::GetNumberOfChildren

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 599 · function

```
int32 Electra::FMP4Box::GetNumberOfChildren() const
```

Возвращает результат ChildBoxes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает ChildBoxes.Num()
```

<a id="sym-441225"></a>

## Electra::FMP4Box::GetChildBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 603 · function

```
const FMP4Box * Electra::FMP4Box::GetChildBox(int32 Index) const
```

AST · строки 603–606

```
605 Возвращает Index >= 0 && Index < ChildBoxes.Num() ? ChildBoxes[Index] : nullptr
```

<a id="sym-441226"></a>

## Electra::FMP4Box::FindBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 608 · function

```
const FMP4Box * Electra::FMP4Box::FindBox(IParserISO14496_12::FBoxType BoxTypeIn,int32 MaxDepth=32) const
```

AST · строки 608–631

```
611 Цикл — for(int32 i=0, iMax=ChildBoxes.Num(); i<iMax; ++i)
613   Если (ChildBoxes[i]->GetType() == BoxTypeIn)
615     Возвращает ChildBoxes[i]
619 Если (MaxDepth > 0)
621   Цикл — for(int32 i=0, iMax=ChildBoxes.Num(); i<iMax; ++i)
623     Объявляет — const FMP4Box* Box = ChildBoxes[i]->FindBox(BoxTypeIn, MaxDepth - 1);
624     Если (Box)
626       Возвращает Box
630 Возвращает nullptr
```

<a id="sym-441227"></a>

## Electra::FMP4Box::GetAllBoxInstances

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 633 · function

```
void Electra::FMP4Box::GetAllBoxInstances(TArray<const FMP4Box * > & OutAllBoxes,IParserISO14496_12::FBoxType BoxTypeIn) const
```

AST · строки 633–643

```
636 Цикл — for(int32 i = 0, iMax = ChildBoxes.Num(); i < iMax; ++i)
638   Если (ChildBoxes[i]->GetType() == BoxTypeIn)
640     Вызывает OutAllBoxes.Add(ChildBoxes[i])
```

<a id="sym-441228"></a>

## Electra::FMP4Box::GetBoxPath

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 645 · function

```
const FMP4Box * Electra::FMP4Box::GetBoxPath(IParserISO14496_12::FBoxType P1) const
```

Возвращает результат FindBox с аргументами P1, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–648

```
647 Возвращает FindBox(P1, 0)
```

<a id="sym-441229"></a>

## Electra::FMP4Box::GetBoxPath

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 649 · function

```
const FMP4Box * Electra::FMP4Box::GetBoxPath(IParserISO14496_12::FBoxType P1,IParserISO14496_12::FBoxType P2) const
```

AST · строки 649–653

```
651 Объявляет — const FMP4Box* Box = GetBoxPath(P1);
652 Возвращает Box ? Box->GetBoxPath(P2) : nullptr
```

<a id="sym-441230"></a>

## Electra::FMP4Box::GetBoxPath

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 654 · function

```
const FMP4Box * Electra::FMP4Box::GetBoxPath(IParserISO14496_12::FBoxType P1,IParserISO14496_12::FBoxType P2,IParserISO14496_12::FBoxType P3) const
```

AST · строки 654–658

```
656 Объявляет — const FMP4Box* Box = GetBoxPath(P1, P2);
657 Возвращает Box ? Box->GetBoxPath(P3) : nullptr
```

<a id="sym-441231"></a>

## Electra::FMP4Box::GetBoxPath

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 659 · function

```
const FMP4Box * Electra::FMP4Box::GetBoxPath(IParserISO14496_12::FBoxType P1,IParserISO14496_12::FBoxType P2,IParserISO14496_12::FBoxType P3,IParserISO14496_12::FBoxType P4) const
```

AST · строки 659–663

```
661 Объявляет — const FMP4Box* Box = GetBoxPath(P1, P2, P3);
662 Возвращает Box ? Box->GetBoxPath(P4) : nullptr
```

<a id="sym-441232"></a>

## Electra::FMP4Box::GetBoxPath

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 664 · function

```
const FMP4Box * Electra::FMP4Box::GetBoxPath(IParserISO14496_12::FBoxType P1,IParserISO14496_12::FBoxType P2,IParserISO14496_12::FBoxType P3,IParserISO14496_12::FBoxType P4,IParserISO14496_12::FBoxType P5) const
```

AST · строки 664–668

```
666 Объявляет — const FMP4Box* Box = GetBoxPath(P1, P2, P3, P4);
667 Возвращает Box ? Box->GetBoxPath(P5) : nullptr
```

<a id="sym-441233"></a>

## Electra::FMP4Box::FFillerData::~FFillerData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 674 · function

```
Electra::FMP4Box::FFillerData::~FFillerData()
```

Передаёт управление FMemory::Free с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 674–677

```
676 Вызывает FMemory::Free(Data)
```

<a id="sym-441234"></a>

## Electra::FMP4Box::ReadFillerData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 683 · function

```
UEMediaError Electra::FMP4Box::ReadFillerData(FMP4ParseInfo * ParseInfo,int64 Size)
```

AST · строки 683–706

```
685 Если (Size == 0)
687   Возвращает UEMEDIA_ERROR_OK
689 Иначе
689   Если (Size < 0 || Size > BoxSize || Size > 8 * 1024 * 1024)
691     Вызывает ParseInfo->LogMessage(IInfoLog::ELevel::Error, FString::Printf(TEXT("Invalid filler data size of 0x%llx to read at offset 0x%llx in box 0x%08x (size 0x%llx, offset 0x%llx, dataoffset 0x%llx)"), (long long int)Size, (long long int)ParseInfo->Reader()->GetCurrentReadOffset(), BoxType, (long long int)BoxSize, (long long int)StartOffset, (long long int)DataOffset))
692     Возвращает UEMEDIA_ERROR_FORMAT_ERROR
694 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
695 Если (FillerData)
697   Операция — delete FillerData
698   Записывает в FillerData значение nullptr
699   Вызывает ParseInfo->LogMessage(IInfoLog::ELevel::Warning, FString::Printf(TEXT("Encountered addition filler data size of 0x%llx to read at offset 0x%llx in box 0x%08x (size 0x%llx, offset 0x%llx, dataoffset 0x%llx)"), (long long int)Size, (long long int)ParseInfo->Reader()->GetCurrentReadOffset(), BoxType, (long long int)BoxSize, (long long int)StartOffset, (long long int)DataOffset))
701 Записывает в FillerData значение new FFillerData
702 Записывает в FillerData->Data значение FMemory::Malloc(Size)
703 Записывает в FillerData->Size значение Size
704 Записывает в FillerData->StartOffset значение ParseInfo->Reader()->GetCurrentReadOffset()
705 Возвращает ParseInfo->Reader()->ReadBytes(FillerData->Data, FillerData->Size)
```

<a id="sym-441235"></a>

## Electra::FMP4Box::GetFillerData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 708 · function

```
const FFillerData * Electra::FMP4Box::GetFillerData() const
```

AST · строки 708–711

```
710 Возвращает FillerData
```

<a id="sym-441236"></a>

## Electra::FMP4Box::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 713 · prototype

```
UEMediaError Electra::FMP4Box::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

Явное объявление · строки 713–713

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441237"></a>

## Electra::FMP4Box::FMP4Box

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 869 · prototype

```
Electra::FMP4Box::FMP4Box()
```

Явное объявление · строки 869–869

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441238"></a>

## Electra::FMP4Box::FMP4Box

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 870 · prototype

```
Electra::FMP4Box::FMP4Box(const FMP4Box &)
```

Явное объявление · строки 870–870

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441239"></a>

## Electra::FMP4BoxBasic::FMP4BoxBasic

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 899 · function

```
Electra::FMP4BoxBasic::FMP4BoxBasic(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 899–902

```
900 Инициализирует — : FMP4Box(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
901 Пустое тело функции.
```

<a id="sym-441240"></a>

## Electra::FMP4BoxBasic::~FMP4BoxBasic

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 904 · function

```
Electra::FMP4BoxBasic::~FMP4BoxBasic()
```

AST · строки 904–906

```
905 Пустое тело функции.
```

<a id="sym-441241"></a>

## Electra::FMP4BoxBasic::FMP4BoxBasic

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 909 · prototype

```
Electra::FMP4BoxBasic::FMP4BoxBasic()
```

Явное объявление · строки 909–909

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441242"></a>

## Electra::FMP4BoxBasic::FMP4BoxBasic

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 910 · prototype

```
Electra::FMP4BoxBasic::FMP4BoxBasic(const FMP4BoxBasic &)
```

Явное объявление · строки 910–910

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441243"></a>

## Electra::FMP4BoxBasic::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 913 · function

```
UEMediaError Electra::FMP4BoxBasic::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 913–917

```
916 Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-441244"></a>

## Electra::FMP4BoxFull::FMP4BoxFull

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 927 · function

```
Electra::FMP4BoxFull::FMP4BoxFull(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 927–931

```
928 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , Flags(0), Version(0)
930 Пустое тело функции.
```

<a id="sym-441245"></a>

## Electra::FMP4BoxFull::GetBoxVersion

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 933 · function

```
uint8 Electra::FMP4BoxFull::GetBoxVersion() const
```

AST · строки 933–936

```
935 Возвращает Version
```

<a id="sym-441246"></a>

## Electra::FMP4BoxFull::GetFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 938 · function

```
uint32 Electra::FMP4BoxFull::GetFlags() const
```

AST · строки 938–941

```
940 Возвращает Flags
```

<a id="sym-441247"></a>

## Electra::FMP4BoxFull::~FMP4BoxFull

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 943 · function

```
Electra::FMP4BoxFull::~FMP4BoxFull()
```

AST · строки 943–945

```
944 Пустое тело функции.
```

<a id="sym-441248"></a>

## Electra::FMP4BoxFull::FMP4BoxFull

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 948 · prototype

```
Electra::FMP4BoxFull::FMP4BoxFull()
```

Явное объявление · строки 948–948

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441249"></a>

## Electra::FMP4BoxFull::FMP4BoxFull

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 949 · prototype

```
Electra::FMP4BoxFull::FMP4BoxFull(const FMP4BoxFull &)
```

Явное объявление · строки 949–949

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441250"></a>

## Electra::FMP4BoxFull::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 952 · function

```
UEMediaError Electra::FMP4BoxFull::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 952–960

```
954 Объявляет — uint32 VersionAndFlags = 0;
955 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
956 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(VersionAndFlags))
957 Записывает в Version значение VersionAndFlags >> 24
958 Записывает в Flags значение VersionAndFlags & 0x00ffffff
959 Возвращает Error
```

<a id="sym-441251"></a>

## Electra::FMP4BoxFull::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 962 · function

```
UEMediaError Electra::FMP4BoxFull::ReadAndParseAttributes(FMP4BoxReader & Reader)
```

AST · строки 962–970

```
964 Объявляет — uint32 VersionAndFlags = 0;
965 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
966 Вызывает RETURN_IF_ERROR(Reader.Read(VersionAndFlags))
967 Записывает в Version значение VersionAndFlags >> 24
968 Записывает в Flags значение VersionAndFlags & 0x00ffffff
969 Возвращает Error
```

<a id="sym-441252"></a>

## Electra::FMP4BoxIgnored::FMP4BoxIgnored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 983 · function

```
Electra::FMP4BoxIgnored::FMP4BoxIgnored(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 983–986

```
984 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
985 Пустое тело функции.
```

<a id="sym-441253"></a>

## Electra::FMP4BoxIgnored::~FMP4BoxIgnored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 988 · function

```
Electra::FMP4BoxIgnored::~FMP4BoxIgnored()
```

AST · строки 988–990

```
989 Пустое тело функции.
```

<a id="sym-441254"></a>

## Electra::FMP4BoxIgnored::FMP4BoxIgnored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 993 · prototype

```
Electra::FMP4BoxIgnored::FMP4BoxIgnored()
```

Явное объявление · строки 993–993

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441255"></a>

## Electra::FMP4BoxIgnored::FMP4BoxIgnored

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 994 · prototype

```
Electra::FMP4BoxIgnored::FMP4BoxIgnored(const FMP4BoxIgnored &)
```

Явное объявление · строки 994–994

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441256"></a>

## Electra::FMP4BoxIgnored::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 997 · function

```
UEMediaError Electra::FMP4BoxIgnored::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 997–1001

```
1000 Возвращает ReadFillerData(ParseInfo, BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
```

<a id="sym-441257"></a>

## Electra::FMP4BoxMDAT::FMP4BoxMDAT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1013 · function

```
Electra::FMP4BoxMDAT::FMP4BoxMDAT(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1013–1016

```
1014 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
1015 Пустое тело функции.
```

<a id="sym-441258"></a>

## Electra::FMP4BoxMDAT::~FMP4BoxMDAT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1018 · function

```
Electra::FMP4BoxMDAT::~FMP4BoxMDAT()
```

AST · строки 1018–1020

```
1019 Пустое тело функции.
```

<a id="sym-441259"></a>

## Electra::FMP4BoxMDAT::FMP4BoxMDAT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1023 · prototype

```
Electra::FMP4BoxMDAT::FMP4BoxMDAT()
```

Явное объявление · строки 1023–1023

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441260"></a>

## Electra::FMP4BoxMDAT::FMP4BoxMDAT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1024 · prototype

```
Electra::FMP4BoxMDAT::FMP4BoxMDAT(const FMP4BoxMDAT &)
```

Явное объявление · строки 1024–1024

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441261"></a>

## Electra::FMP4BoxMDAT::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1027 · function

```
UEMediaError Electra::FMP4BoxMDAT::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1027–1031

```
1030 Возвращает ParseInfo->Reader()->ReadBytes(nullptr, BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
```

<a id="sym-441262"></a>

## Electra::FMP4BoxFTYP::FMP4BoxFTYP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1042 · function

```
Electra::FMP4BoxFTYP::FMP4BoxFTYP(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1042–1046

```
1043 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , MajorBrand(0), MinorVersion(0)
1045 Пустое тело функции.
```

<a id="sym-441263"></a>

## Electra::FMP4BoxFTYP::~FMP4BoxFTYP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1048 · function

```
Electra::FMP4BoxFTYP::~FMP4BoxFTYP()
```

AST · строки 1048–1050

```
1049 Пустое тело функции.
```

<a id="sym-441264"></a>

## Electra::FMP4BoxFTYP::GetNumberOfBrands

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1052 · function

```
int32 Electra::FMP4BoxFTYP::GetNumberOfBrands() const
```

AST · строки 1052–1055

```
1054 Возвращает 1 + CompatibleBrands.Num()
```

<a id="sym-441265"></a>

## Electra::FMP4BoxFTYP::GetBrand

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1057 · function

```
IParserISO14496_12::FBrandType Electra::FMP4BoxFTYP::GetBrand(int32 Index) const
```

AST · строки 1057–1064

```
1059 Если (Index > 0 && Index <= CompatibleBrands.Num())
1061   Возвращает CompatibleBrands[Index - 1]
1063 Возвращает MajorBrand
```

<a id="sym-441266"></a>

## Electra::FMP4BoxFTYP::FMP4BoxFTYP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1066 · prototype

```
Electra::FMP4BoxFTYP::FMP4BoxFTYP()
```

Явное объявление · строки 1066–1066

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441267"></a>

## Electra::FMP4BoxFTYP::FMP4BoxFTYP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1067 · prototype

```
Electra::FMP4BoxFTYP::FMP4BoxFTYP(const FMP4BoxFTYP &)
```

Явное объявление · строки 1067–1067

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441268"></a>

## Electra::FMP4BoxFTYP::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1070 · function

```
UEMediaError Electra::FMP4BoxFTYP::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1070–1093

```
1072 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1073 Объявляет — uint32 Major;
1074 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Major))
1075 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(MinorVersion))
1076 Записывает в MajorBrand значение (IParserISO14496_12::FBrandType) Major
1077 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
1078 Если (BytesRemaining)
1080   Объявляет — uint32 NumCompatibleBrands = BytesRemaining / sizeof(uint32);
1081   Если (NumCompatibleBrands)
1083     Вызывает CompatibleBrands.Reserve(NumCompatibleBrands)
1084     Цикл — for(uint32 i = 0; i < NumCompatibleBrands; ++i)
1086       Объявляет — uint32 CompatibleBrand = 0;
1087       Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(CompatibleBrand))
1088       Вызывает CompatibleBrands.Push((IParserISO14496_12::FBrandType) CompatibleBrand)
1092 Возвращает Error
```

<a id="sym-441269"></a>

## Electra::FMP4BoxSTYP::FMP4BoxSTYP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1112 · function

```
Electra::FMP4BoxSTYP::FMP4BoxSTYP(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1112–1115

```
1113 Инициализирует — : FMP4BoxFTYP(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
1114 Пустое тело функции.
```

<a id="sym-441270"></a>

## Electra::FMP4BoxSTYP::~FMP4BoxSTYP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1117 · function

```
Electra::FMP4BoxSTYP::~FMP4BoxSTYP()
```

AST · строки 1117–1119

```
1118 Пустое тело функции.
```

<a id="sym-441271"></a>

## Electra::FMP4BoxSTYP::FMP4BoxSTYP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1122 · prototype

```
Electra::FMP4BoxSTYP::FMP4BoxSTYP()
```

Явное объявление · строки 1122–1122

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441272"></a>

## Electra::FMP4BoxSTYP::FMP4BoxSTYP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1123 · prototype

```
Electra::FMP4BoxSTYP::FMP4BoxSTYP(const FMP4BoxSTYP &)
```

Явное объявление · строки 1123–1123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441273"></a>

## Electra::FMP4BoxMVHD::FMP4BoxMVHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1139 · function

```
Electra::FMP4BoxMVHD::FMP4BoxMVHD(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1139–1143

```
1140 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , Duration(0), Timescale(0)
1142 Пустое тело функции.
```

<a id="sym-441274"></a>

## Electra::FMP4BoxMVHD::~FMP4BoxMVHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1145 · function

```
Electra::FMP4BoxMVHD::~FMP4BoxMVHD()
```

AST · строки 1145–1147

```
1146 Пустое тело функции.
```

<a id="sym-441275"></a>

## Electra::FMP4BoxMVHD::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1149 · function

```
FTimeFraction Electra::FMP4BoxMVHD::GetDuration() const
```

AST · строки 1149–1158

```
1153 Если (Duration <= 0x7fffffffffffffffLL)
1155   Возвращает FTimeFraction((int64)Duration, Timescale)
1157 Возвращает FTimeFraction::GetInvalid()
```

<a id="sym-441276"></a>

## Electra::FMP4BoxMVHD::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1160 · function

```
uint32 Electra::FMP4BoxMVHD::GetTimescale() const
```

AST · строки 1160–1163

```
1162 Возвращает Timescale
```

<a id="sym-441277"></a>

## Electra::FMP4BoxMVHD::FMP4BoxMVHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1166 · prototype

```
Electra::FMP4BoxMVHD::FMP4BoxMVHD()
```

Явное объявление · строки 1166–1166

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441278"></a>

## Electra::FMP4BoxMVHD::FMP4BoxMVHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1167 · prototype

```
Electra::FMP4BoxMVHD::FMP4BoxMVHD(const FMP4BoxMVHD &)
```

Явное объявление · строки 1167–1167

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441279"></a>

## Electra::FMP4BoxMVHD::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1170 · function

```
UEMediaError Electra::FMP4BoxMVHD::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1170–1200

```
1172 Объявляет — uint64 Value64 = 0;
1173 Объявляет — uint32 Value32 = 0;
1174 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1176 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1178 Если (Version == 1)
1180   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value64))
1181   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value64))
1182   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Timescale))
1183   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Duration))
1185 Иначе
1187   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1188   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1189   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Timescale))
1190   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1191   Записывает в Duration значение (Value32 == kAllOnes32) ? kAllOnes64 : Value32
1194 Цикл — for(int32 i = 0; i < 20; ++i)
1196   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1199 Возвращает Error
```

<a id="sym-441280"></a>

## Electra::FMP4BoxMEHD::FMP4BoxMEHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1215 · function

```
Electra::FMP4BoxMEHD::FMP4BoxMEHD(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1215–1219

```
1216 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , Duration(0)
1218 Пустое тело функции.
```

<a id="sym-441281"></a>

## Electra::FMP4BoxMEHD::~FMP4BoxMEHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1221 · function

```
Electra::FMP4BoxMEHD::~FMP4BoxMEHD()
```

AST · строки 1221–1223

```
1222 Пустое тело функции.
```

<a id="sym-441282"></a>

## Electra::FMP4BoxMEHD::FMP4BoxMEHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1226 · prototype

```
Electra::FMP4BoxMEHD::FMP4BoxMEHD()
```

Явное объявление · строки 1226–1226

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441283"></a>

## Electra::FMP4BoxMEHD::FMP4BoxMEHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1227 · prototype

```
Electra::FMP4BoxMEHD::FMP4BoxMEHD(const FMP4BoxMEHD &)
```

Явное объявление · строки 1227–1227

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441284"></a>

## Electra::FMP4BoxMEHD::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1230 · function

```
UEMediaError Electra::FMP4BoxMEHD::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1230–1247

```
1232 Объявляет — uint32 Value32 = 0;
1233 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1235 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1237 Если (Version == 1)
1239   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Duration))
1241 Иначе
1243   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1244   Записывает в Duration значение (Value32 == kAllOnes32) ? kAllOnes64 : Value32
1246 Возвращает Error
```

<a id="sym-441285"></a>

## Electra::FMP4BoxTKHD::FMP4BoxTKHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1261 · function

```
Electra::FMP4BoxTKHD::FMP4BoxTKHD(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1261–1265

```
1262 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , Duration(0), TrackID(0), Width(0), Height(0), Layer(0), AlternateGroup(0)
1264 Пустое тело функции.
```

<a id="sym-441286"></a>

## Electra::FMP4BoxTKHD::~FMP4BoxTKHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1267 · function

```
Electra::FMP4BoxTKHD::~FMP4BoxTKHD()
```

AST · строки 1267–1269

```
1268 Пустое тело функции.
```

<a id="sym-441287"></a>

## Electra::FMP4BoxTKHD::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1271 · function

```
int64 Electra::FMP4BoxTKHD::GetDuration() const
```

AST · строки 1271–1274

```
1273 Возвращает (int64)Duration
```

<a id="sym-441288"></a>

## Electra::FMP4BoxTKHD::GetTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1276 · function

```
uint32 Electra::FMP4BoxTKHD::GetTrackID() const
```

AST · строки 1276–1279

```
1278 Возвращает TrackID
```

<a id="sym-441289"></a>

## Electra::FMP4BoxTKHD::GetMatrix

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1281 · function

```
const double * Electra::FMP4BoxTKHD::GetMatrix() const
```

AST · строки 1281–1284

```
1283 Возвращает Matrix
```

<a id="sym-441290"></a>

## Electra::FMP4BoxTKHD::GetMatrixValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1286 · function

```
double Electra::FMP4BoxTKHD::GetMatrixValue(int32 Index) const
```

AST · строки 1286–1289

```
1288 Возвращает (Index >= 0 && Index < 9) ? Matrix[Index] : 0.0
```

<a id="sym-441291"></a>

## Electra::FMP4BoxTKHD::GetWidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1291 · function

```
uint16 Electra::FMP4BoxTKHD::GetWidth() const
```

AST · строки 1291–1294

```
1293 Возвращает Width >> 16
```

<a id="sym-441292"></a>

## Electra::FMP4BoxTKHD::GetHeight

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1296 · function

```
uint16 Electra::FMP4BoxTKHD::GetHeight() const
```

AST · строки 1296–1299

```
1298 Возвращает Height >> 16
```

<a id="sym-441293"></a>

## Electra::FMP4BoxTKHD::FMP4BoxTKHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1303 · prototype

```
Electra::FMP4BoxTKHD::FMP4BoxTKHD()
```

Явное объявление · строки 1303–1303

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441294"></a>

## Electra::FMP4BoxTKHD::FMP4BoxTKHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1304 · prototype

```
Electra::FMP4BoxTKHD::FMP4BoxTKHD(const FMP4BoxTKHD &)
```

Явное объявление · строки 1304–1304

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441295"></a>

## Electra::FMP4BoxTKHD::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1307 · function

```
UEMediaError Electra::FMP4BoxTKHD::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1307–1365

```
1309 Объявляет — uint64 Value64 = 0;
1310 Объявляет — uint32 Value32 = 0;
1311 Объявляет — uint16 Value16 = 0;
1312 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1314 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1316 Если (Version == 1)
1318   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value64))
1319   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value64))
1320   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(TrackID))
1321   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1322   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Duration))
1324 Иначе
1326   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1327   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1328   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(TrackID))
1329   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1330   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1331   Записывает в Duration значение (Value32 == kAllOnes32) ? kAllOnes64 : Value32
1333 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1334 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1335 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Layer))
1336 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(AlternateGroup))
1337 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
1338 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
1340 Цикл — for(int32 i=0; i<9; ++i)
1346   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1347   Если (i == 2 || i ==5 || i == 8)
1349     Записывает в Matrix[i] значение (int32)Value32 / 1073741824.0
1351   Иначе
1353     Записывает в Matrix[i] значение (int32)Value32 / 65536.0
1356 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Width))
1357 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Height))
1360 Если (TrackID == 0)
1362   Возвращает UEMEDIA_ERROR_FORMAT_ERROR
1364 Возвращает Error
```

<a id="sym-441296"></a>

## Electra::FMP4BoxTREX::FMP4BoxTREX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1385 · function

```
Electra::FMP4BoxTREX::FMP4BoxTREX(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1385–1389

```
1386 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , TrackID(0), DefaultSampleDescriptionIndex(0), DefaultSampleDuration(0), DefaultSampleSize(0), DefaultSampleFlags(0)
1388 Пустое тело функции.
```

<a id="sym-441297"></a>

## Electra::FMP4BoxTREX::~FMP4BoxTREX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1391 · function

```
Electra::FMP4BoxTREX::~FMP4BoxTREX()
```

AST · строки 1391–1393

```
1392 Пустое тело функции.
```

<a id="sym-441298"></a>

## Electra::FMP4BoxTREX::GetTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1395 · function

```
uint32 Electra::FMP4BoxTREX::GetTrackID() const
```

AST · строки 1395–1398

```
1397 Возвращает TrackID
```

<a id="sym-441299"></a>

## Electra::FMP4BoxTREX::GetDefaultSampleDescriptionIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1400 · function

```
uint32 Electra::FMP4BoxTREX::GetDefaultSampleDescriptionIndex() const
```

AST · строки 1400–1403

```
1402 Возвращает DefaultSampleDescriptionIndex
```

<a id="sym-441300"></a>

## Electra::FMP4BoxTREX::GetDefaultSampleDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1405 · function

```
uint32 Electra::FMP4BoxTREX::GetDefaultSampleDuration() const
```

AST · строки 1405–1408

```
1407 Возвращает DefaultSampleDuration
```

<a id="sym-441301"></a>

## Electra::FMP4BoxTREX::GetDefaultSampleSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1410 · function

```
uint32 Electra::FMP4BoxTREX::GetDefaultSampleSize() const
```

AST · строки 1410–1413

```
1412 Возвращает DefaultSampleSize
```

<a id="sym-441302"></a>

## Electra::FMP4BoxTREX::GetDefaultSampleFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1415 · function

```
uint32 Electra::FMP4BoxTREX::GetDefaultSampleFlags() const
```

AST · строки 1415–1418

```
1417 Возвращает DefaultSampleFlags
```

<a id="sym-441303"></a>

## Electra::FMP4BoxTREX::FMP4BoxTREX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1422 · prototype

```
Electra::FMP4BoxTREX::FMP4BoxTREX()
```

Явное объявление · строки 1422–1422

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441304"></a>

## Electra::FMP4BoxTREX::FMP4BoxTREX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1423 · prototype

```
Electra::FMP4BoxTREX::FMP4BoxTREX(const FMP4BoxTREX &)
```

Явное объявление · строки 1423–1423

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441305"></a>

## Electra::FMP4BoxTREX::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1426 · function

```
UEMediaError Electra::FMP4BoxTREX::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1426–1443

```
1428 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1430 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1431 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(TrackID))
1432 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DefaultSampleDescriptionIndex))
1433 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DefaultSampleDuration))
1434 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DefaultSampleSize))
1435 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DefaultSampleFlags))
1438 Если (TrackID == 0)
1440   Возвращает UEMEDIA_ERROR_FORMAT_ERROR
1442 Возвращает Error
```

<a id="sym-441306"></a>

## Electra::FMP4BoxMVEX::FMP4BoxMVEX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1461 · function

```
Electra::FMP4BoxMVEX::FMP4BoxMVEX(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1461–1464

```
1462 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
1463 Пустое тело функции.
```

<a id="sym-441307"></a>

## Electra::FMP4BoxMVEX::~FMP4BoxMVEX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1466 · function

```
Electra::FMP4BoxMVEX::~FMP4BoxMVEX()
```

AST · строки 1466–1468

```
1467 Пустое тело функции.
```

<a id="sym-441308"></a>

## Electra::FMP4BoxMVEX::FindTREXForTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1470 · function

```
const FMP4BoxTREX * Electra::FMP4BoxMVEX::FindTREXForTrackID(uint32 TrackID) const
```

AST · строки 1470–1485

```
1472 Цикл — for(int32 i = 0, iMax = GetNumberOfChildren(); i < iMax; ++i)
1474   Объявляет — const FMP4Box* Box = GetChildBox(i);
1475   Если (Box->GetType() == FMP4Box::kBox_trex)
1477     Объявляет — const FMP4BoxTREX* TREXBox = static_cast<const FMP4BoxTREX*>(Box);
1478     Если (TREXBox->GetTrackID() == TrackID)
1480       Возвращает TREXBox
1484 Возвращает nullptr
```

<a id="sym-441309"></a>

## Electra::FMP4BoxMVEX::FMP4BoxMVEX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1488 · prototype

```
Electra::FMP4BoxMVEX::FMP4BoxMVEX()
```

Явное объявление · строки 1488–1488

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441310"></a>

## Electra::FMP4BoxMVEX::FMP4BoxMVEX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1489 · prototype

```
Electra::FMP4BoxMVEX::FMP4BoxMVEX(const FMP4BoxMVEX &)
```

Явное объявление · строки 1489–1489

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441311"></a>

## Electra::FMP4BoxMVEX::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1492 · function

```
UEMediaError Electra::FMP4BoxMVEX::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1492–1496

```
1495 Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-441312"></a>

## Electra::FMP4BoxMDHD::FMP4BoxMDHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1509 · function

```
Electra::FMP4BoxMDHD::FMP4BoxMDHD(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1509–1514

```
1510 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , Duration(0), Timescale(0)
1513 Записывает в Language[0] значение Language[1] = Language[2] = 0
```

<a id="sym-441313"></a>

## Electra::FMP4BoxMDHD::~FMP4BoxMDHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1516 · function

```
Electra::FMP4BoxMDHD::~FMP4BoxMDHD()
```

AST · строки 1516–1518

```
1517 Пустое тело функции.
```

<a id="sym-441314"></a>

## Electra::FMP4BoxMDHD::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1520 · function

```
uint64 Electra::FMP4BoxMDHD::GetDuration() const
```

AST · строки 1520–1523

```
1522 Возвращает Duration
```

<a id="sym-441315"></a>

## Electra::FMP4BoxMDHD::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1525 · function

```
uint32 Electra::FMP4BoxMDHD::GetTimescale() const
```

AST · строки 1525–1528

```
1527 Возвращает Timescale
```

<a id="sym-441316"></a>

## Electra::FMP4BoxMDHD::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1530 · function

```
const BCP47::FLanguageTag & Electra::FMP4BoxMDHD::GetLanguageTag() const
```

Границы Ctags · строки 1530–1533

```
1532 Возвращает LanguageTag
```

<a id="sym-441317"></a>

## Electra::FMP4BoxMDHD::FMP4BoxMDHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1536 · prototype

```
Electra::FMP4BoxMDHD::FMP4BoxMDHD()
```

Явное объявление · строки 1536–1536

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441318"></a>

## Electra::FMP4BoxMDHD::FMP4BoxMDHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1537 · prototype

```
Electra::FMP4BoxMDHD::FMP4BoxMDHD(const FMP4BoxMDHD &)
```

Явное объявление · строки 1537–1537

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441319"></a>

## Electra::FMP4BoxMDHD::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1540 · function

```
UEMediaError Electra::FMP4BoxMDHD::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1540–1572

```
1542 Объявляет — uint64 Value64 = 0;
1543 Объявляет — uint32 Value32 = 0;
1544 Объявляет — uint16 Value16 = 0;
1545 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1547 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1549 Если (Version == 1)
1551   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value64))
1552   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value64))
1553   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Timescale))
1554   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Duration))
1556 Иначе
1558   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1559   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1560   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Timescale))
1561   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1562   Записывает в Duration значение (Value32 == kAllOnes32) ? kAllOnes64 : Value32
1564 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
1565 Записывает в Language[0] значение (char)(0x60 + ((Value16 & 0x7c00) >> 10))
1566 Записывает в Language[1] значение (char)(0x60 + ((Value16 & 0x03e0) >> 5))
1567 Записывает в Language[2] значение (char)(0x60 + (Value16 & 0x001f))
1569 Вызывает BCP47::ParseRFC5646Tag(LanguageTag, FString::ConstructFromPtrSize(Language, FMEDIA_STATIC_ARRAY_COUNT(Language)))
1570 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
1571 Возвращает Error
```

<a id="sym-441320"></a>

## Electra::FMP4BoxHDLR::FMP4BoxHDLR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1589 · function

```
Electra::FMP4BoxHDLR::FMP4BoxHDLR(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1589–1593

```
1590 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , HandlerType(0)
1592 Пустое тело функции.
```

<a id="sym-441321"></a>

## Electra::FMP4BoxHDLR::~FMP4BoxHDLR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1595 · function

```
Electra::FMP4BoxHDLR::~FMP4BoxHDLR()
```

AST · строки 1595–1597

```
1596 Пустое тело функции.
```

<a id="sym-441322"></a>

## Electra::FMP4BoxHDLR::GetHandlerType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1599 · function

```
uint32 Electra::FMP4BoxHDLR::GetHandlerType() const
```

AST · строки 1599–1602

```
1601 Возвращает HandlerType
```

<a id="sym-441323"></a>

## Electra::FMP4BoxHDLR::GetReservedValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1604 · function

```
uint32 Electra::FMP4BoxHDLR::GetReservedValue(int32 Index) const
```

AST · строки 1604–1607

```
1606 Возвращает Index >=0 && Index <= 2 ? Reserved[Index] : 0
```

<a id="sym-441324"></a>

## Electra::FMP4BoxHDLR::GetHandlerName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1609 · function

```
FString Electra::FMP4BoxHDLR::GetHandlerName() const
```

AST · строки 1609–1612

```
1611 Возвращает NameUTF8
```

<a id="sym-441325"></a>

## Electra::FMP4BoxHDLR::FMP4BoxHDLR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1615 · prototype

```
Electra::FMP4BoxHDLR::FMP4BoxHDLR()
```

Явное объявление · строки 1615–1615

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441326"></a>

## Electra::FMP4BoxHDLR::FMP4BoxHDLR

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1616 · prototype

```
Electra::FMP4BoxHDLR::FMP4BoxHDLR(const FMP4BoxHDLR &)
```

Явное объявление · строки 1616–1616

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441327"></a>

## Electra::FMP4BoxHDLR::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1619 · function

```
UEMediaError Electra::FMP4BoxHDLR::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1619–1642

```
1621 Объявляет — uint32 Value32 = 0;
1622 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1624 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1625 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
1626 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(HandlerType))
1627 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Reserved[0]))
1628 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Reserved[1]))
1629 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Reserved[2]))
1631 Объявляет — int32 BytesRemaining = (int32)(BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset));
1632 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadString(NameUTF8, BytesRemaining))
1635 Записывает в BytesRemaining значение (int32)(BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
1636 Вызывает check(BytesRemaining >= 0)
1637 Если (BytesRemaining > 0)
1639   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(nullptr, BytesRemaining))
1641 Возвращает Error
```

<a id="sym-441328"></a>

## Electra::FMP4BoxELST::FMP4BoxELST

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1659 · function

```
Electra::FMP4BoxELST::FMP4BoxELST(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1659–1662

```
1660 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
1661 Пустое тело функции.
```

<a id="sym-441329"></a>

## Electra::FMP4BoxELST::~FMP4BoxELST

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1664 · function

```
Electra::FMP4BoxELST::~FMP4BoxELST()
```

AST · строки 1664–1666

```
1665 Пустое тело функции.
```

<a id="sym-441330"></a>

## Electra::FMP4BoxELST::GetNumberOfEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1676 · function

```
int32 Electra::FMP4BoxELST::GetNumberOfEntries() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1676–1679

```
1678 Возвращает Entries.Num()
```

<a id="sym-441331"></a>

## Electra::FMP4BoxELST::GetEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1681 · function

```
const FEntry & Electra::FMP4BoxELST::GetEntry(int32 EntryIndex) const
```

Возвращает результат индексирования Entries значением EntryIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

Границы Ctags · строки 1681–1684

```
1683 Возвращает Entries[EntryIndex]
```

<a id="sym-441332"></a>

## Electra::FMP4BoxELST::FMP4BoxELST

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1688 · prototype

```
Electra::FMP4BoxELST::FMP4BoxELST()
```

Явное объявление · строки 1688–1688

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441333"></a>

## Electra::FMP4BoxELST::FMP4BoxELST

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1689 · prototype

```
Electra::FMP4BoxELST::FMP4BoxELST(const FMP4BoxELST &)
```

Явное объявление · строки 1689–1689

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441334"></a>

## Electra::FMP4BoxELST::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1692 · function

```
UEMediaError Electra::FMP4BoxELST::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1692–1739

```
1694 Объявляет — uint32 NumEntries = 0;
1695 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1696 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1697 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(NumEntries))
1698 Вызывает Entries.Reserve(NumEntries)
1700 Если (Version == 1)
1702   Объявляет — uint64 SegmentDuration = 0;
1703   Объявляет — int64 MediaTime = 0;
1704   Объявляет — int16 MediaRateInteger = 0;
1705   Объявляет — int16 MediaRateFraction = 0;
1706   Цикл — for(uint32 i = 0; i < NumEntries; ++i)
1708     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SegmentDuration))
1709     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(MediaTime))
1710     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(MediaRateInteger))
1711     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(MediaRateFraction))
1712     Объявляет — FEntry& e = Entries.AddDefaulted_GetRef();
1713     Записывает в e.SegmentDuration значение SegmentDuration
1714     Записывает в e.MediaTime значение MediaTime
1715     Записывает в e.MediaRateInteger значение MediaRateInteger
1716     Записывает в e.MediaRateFraction значение MediaRateFraction
1719 Иначе
1721   Объявляет — uint32 SegmentDuration = 0;
1722   Объявляет — int32 MediaTime = 0;
1723   Объявляет — int16 MediaRateInteger = 0;
1724   Объявляет — int16 MediaRateFraction = 0;
1725   Цикл — for(uint32 i = 0; i < NumEntries; ++i)
1727     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SegmentDuration))
1728     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(MediaTime))
1729     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(MediaRateInteger))
1730     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(MediaRateFraction))
1731     Объявляет — FEntry& e = Entries.AddDefaulted_GetRef();
1732     Записывает в e.SegmentDuration значение SegmentDuration
1733     Записывает в e.MediaTime значение MediaTime
1734     Записывает в e.MediaRateInteger значение MediaRateInteger
1735     Записывает в e.MediaRateFraction значение MediaRateFraction
1738 Возвращает Error
```

<a id="sym-441335"></a>

## Electra::FMP4BoxNMHD::FMP4BoxNMHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1753 · function

```
Electra::FMP4BoxNMHD::FMP4BoxNMHD(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1753–1756

```
1754 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
1755 Пустое тело функции.
```

<a id="sym-441336"></a>

## Electra::FMP4BoxNMHD::~FMP4BoxNMHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1758 · function

```
Electra::FMP4BoxNMHD::~FMP4BoxNMHD()
```

AST · строки 1758–1760

```
1759 Пустое тело функции.
```

<a id="sym-441337"></a>

## Electra::FMP4BoxNMHD::FMP4BoxNMHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1763 · prototype

```
Electra::FMP4BoxNMHD::FMP4BoxNMHD()
```

Явное объявление · строки 1763–1763

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441338"></a>

## Electra::FMP4BoxNMHD::FMP4BoxNMHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1764 · prototype

```
Electra::FMP4BoxNMHD::FMP4BoxNMHD(const FMP4BoxNMHD &)
```

Явное объявление · строки 1764–1764

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441339"></a>

## Electra::FMP4BoxNMHD::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1767 · function

```
UEMediaError Electra::FMP4BoxNMHD::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1767–1772

```
1769 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1770 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1771 Возвращает Error
```

<a id="sym-441340"></a>

## Electra::FMP4BoxVMHD::FMP4BoxVMHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1785 · function

```
Electra::FMP4BoxVMHD::FMP4BoxVMHD(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1785–1788

```
1786 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
1787 Пустое тело функции.
```

<a id="sym-441341"></a>

## Electra::FMP4BoxVMHD::~FMP4BoxVMHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1790 · function

```
Electra::FMP4BoxVMHD::~FMP4BoxVMHD()
```

AST · строки 1790–1792

```
1791 Пустое тело функции.
```

<a id="sym-441342"></a>

## Electra::FMP4BoxVMHD::FMP4BoxVMHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1795 · prototype

```
Electra::FMP4BoxVMHD::FMP4BoxVMHD()
```

Явное объявление · строки 1795–1795

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441343"></a>

## Electra::FMP4BoxVMHD::FMP4BoxVMHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1796 · prototype

```
Electra::FMP4BoxVMHD::FMP4BoxVMHD(const FMP4BoxVMHD &)
```

Явное объявление · строки 1796–1796

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441344"></a>

## Electra::FMP4BoxVMHD::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1799 · function

```
UEMediaError Electra::FMP4BoxVMHD::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1799–1811

```
1801 Объявляет — uint16 Value16 = 0;
1802 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1804 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1805 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
1806 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
1807 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
1808 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
1810 Возвращает Error
```

<a id="sym-441345"></a>

## Electra::FMP4BoxSMHD::FMP4BoxSMHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1824 · function

```
Electra::FMP4BoxSMHD::FMP4BoxSMHD(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1824–1827

```
1825 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
1826 Пустое тело функции.
```

<a id="sym-441346"></a>

## Electra::FMP4BoxSMHD::~FMP4BoxSMHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1829 · function

```
Electra::FMP4BoxSMHD::~FMP4BoxSMHD()
```

AST · строки 1829–1831

```
1830 Пустое тело функции.
```

<a id="sym-441347"></a>

## Electra::FMP4BoxSMHD::FMP4BoxSMHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1834 · prototype

```
Electra::FMP4BoxSMHD::FMP4BoxSMHD()
```

Явное объявление · строки 1834–1834

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441348"></a>

## Electra::FMP4BoxSMHD::FMP4BoxSMHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1835 · prototype

```
Electra::FMP4BoxSMHD::FMP4BoxSMHD(const FMP4BoxSMHD &)
```

Явное объявление · строки 1835–1835

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441349"></a>

## Electra::FMP4BoxSMHD::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1838 · function

```
UEMediaError Electra::FMP4BoxSMHD::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1838–1848

```
1840 Объявляет — uint16 Value16 = 0;
1841 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1843 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1844 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
1845 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
1847 Возвращает Error
```

<a id="sym-441350"></a>

## Electra::FMP4BoxSTHD::FMP4BoxSTHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1861 · function

```
Electra::FMP4BoxSTHD::FMP4BoxSTHD(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1861–1864

```
1862 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
1863 Пустое тело функции.
```

<a id="sym-441351"></a>

## Electra::FMP4BoxSTHD::~FMP4BoxSTHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1866 · function

```
Electra::FMP4BoxSTHD::~FMP4BoxSTHD()
```

AST · строки 1866–1868

```
1867 Пустое тело функции.
```

<a id="sym-441352"></a>

## Electra::FMP4BoxSTHD::FMP4BoxSTHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1871 · prototype

```
Electra::FMP4BoxSTHD::FMP4BoxSTHD()
```

Явное объявление · строки 1871–1871

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441353"></a>

## Electra::FMP4BoxSTHD::FMP4BoxSTHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1872 · prototype

```
Electra::FMP4BoxSTHD::FMP4BoxSTHD(const FMP4BoxSTHD &)
```

Явное объявление · строки 1872–1872

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441354"></a>

## Electra::FMP4BoxSTHD::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1875 · function

```
UEMediaError Electra::FMP4BoxSTHD::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1875–1880

```
1877 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1878 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1879 Возвращает Error
```

<a id="sym-441355"></a>

## Electra::FMP4BoxDREF::FMP4BoxDREF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1893 · function

```
Electra::FMP4BoxDREF::FMP4BoxDREF(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1893–1897

```
1894 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , NumEntries(0)
1896 Пустое тело функции.
```

<a id="sym-441356"></a>

## Electra::FMP4BoxDREF::~FMP4BoxDREF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1899 · function

```
Electra::FMP4BoxDREF::~FMP4BoxDREF()
```

AST · строки 1899–1901

```
1900 Пустое тело функции.
```

<a id="sym-441357"></a>

## Electra::FMP4BoxDREF::FMP4BoxDREF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1904 · prototype

```
Electra::FMP4BoxDREF::FMP4BoxDREF()
```

Явное объявление · строки 1904–1904

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441358"></a>

## Electra::FMP4BoxDREF::FMP4BoxDREF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1905 · prototype

```
Electra::FMP4BoxDREF::FMP4BoxDREF(const FMP4BoxDREF &)
```

Явное объявление · строки 1905–1905

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441359"></a>

## Electra::FMP4BoxDREF::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1908 · function

```
UEMediaError Electra::FMP4BoxDREF::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1908–1921

```
1912 Записывает в bIsLeafBox значение false
1913 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1914 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1915 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(NumEntries))
1916 Цикл — for(uint32 i = 0; i < NumEntries; ++i)
1918   Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(this))
1920 Возвращает Error
```

<a id="sym-441360"></a>

## Electra::FMP4BoxURL::FMP4BoxURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1935 · function

```
Electra::FMP4BoxURL::FMP4BoxURL(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1935–1938

```
1936 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
1937 Пустое тело функции.
```

<a id="sym-441361"></a>

## Electra::FMP4BoxURL::~FMP4BoxURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1940 · function

```
Electra::FMP4BoxURL::~FMP4BoxURL()
```

AST · строки 1940–1942

```
1941 Пустое тело функции.
```

<a id="sym-441362"></a>

## Electra::FMP4BoxURL::FMP4BoxURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1945 · prototype

```
Electra::FMP4BoxURL::FMP4BoxURL()
```

Явное объявление · строки 1945–1945

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441363"></a>

## Electra::FMP4BoxURL::FMP4BoxURL

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1946 · prototype

```
Electra::FMP4BoxURL::FMP4BoxURL(const FMP4BoxURL &)
```

Явное объявление · строки 1946–1946

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441364"></a>

## Electra::FMP4BoxURL::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1949 · function

```
UEMediaError Electra::FMP4BoxURL::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 1949–1972

```
1951 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
1952 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
1953 Если ((Flags & 1) == 0)
1955   Объявляет — uint32 LocationLen = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
1956   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadString(LocationUTF8, LocationLen))
1966 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
1967 Если (BytesRemaining)
1969   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(nullptr, BytesRemaining))
1971 Возвращает Error
```

<a id="sym-441365"></a>

## Electra::FMP4BoxURN::FMP4BoxURN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1986 · function

```
Electra::FMP4BoxURN::FMP4BoxURN(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 1986–1989

```
1987 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
1988 Пустое тело функции.
```

<a id="sym-441366"></a>

## Electra::FMP4BoxURN::~FMP4BoxURN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1991 · function

```
Electra::FMP4BoxURN::~FMP4BoxURN()
```

AST · строки 1991–1993

```
1992 Пустое тело функции.
```

<a id="sym-441367"></a>

## Electra::FMP4BoxURN::FMP4BoxURN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1996 · prototype

```
Electra::FMP4BoxURN::FMP4BoxURN()
```

Явное объявление · строки 1996–1996

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441368"></a>

## Electra::FMP4BoxURN::FMP4BoxURN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 1997 · prototype

```
Electra::FMP4BoxURN::FMP4BoxURN(const FMP4BoxURN &)
```

Явное объявление · строки 1997–1997

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441369"></a>

## Electra::FMP4BoxURN::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2000 · function

```
UEMediaError Electra::FMP4BoxURN::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 2000–2013

```
2002 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
2003 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
2004 Если ((Flags & 1) == 0)
2006   Вызывает check(!"TODO")
2011 Вызывает check(0 == BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
2012 Возвращает Error
```

<a id="sym-441370"></a>

## Electra::FMP4BoxSampleEntry::FMP4BoxSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2027 · function

```
Electra::FMP4BoxSampleEntry::FMP4BoxSampleEntry(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 2027–2031

```
2028 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , DataReferenceIndex(0)
2030 Пустое тело функции.
```

<a id="sym-441371"></a>

## Electra::FMP4BoxSampleEntry::~FMP4BoxSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2033 · function

```
Electra::FMP4BoxSampleEntry::~FMP4BoxSampleEntry()
```

AST · строки 2033–2035

```
2034 Пустое тело функции.
```

<a id="sym-441372"></a>

## Electra::FMP4BoxSampleEntry::FMP4BoxSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2038 · prototype

```
Electra::FMP4BoxSampleEntry::FMP4BoxSampleEntry()
```

Явное объявление · строки 2038–2038

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441373"></a>

## Electra::FMP4BoxSampleEntry::FMP4BoxSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2039 · prototype

```
Electra::FMP4BoxSampleEntry::FMP4BoxSampleEntry(const FMP4BoxSampleEntry &)
```

Явное объявление · строки 2039–2039

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441374"></a>

## Electra::FMP4BoxSampleEntry::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2042 · function

```
UEMediaError Electra::FMP4BoxSampleEntry::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 2042–2048

```
2044 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
2045 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(nullptr, 6))
2046 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DataReferenceIndex))
2047 Возвращает Error
```

<a id="sym-441375"></a>

## Electra::FMP4BoxVisualSampleEntry::FMP4BoxVisualSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2059 · function

```
Electra::FMP4BoxVisualSampleEntry::FMP4BoxVisualSampleEntry(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 2059–2064

```
2060 Инициализирует — : FMP4BoxSampleEntry(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , HorizontalResolutionDPI(0), VerticalResolutionDPI(0), Width(0), Height(0), FrameCount(0), Depth(0)
2063 Вызывает FMemory::Memzero(CompressorName)
```

<a id="sym-441376"></a>

## Electra::FMP4BoxVisualSampleEntry::~FMP4BoxVisualSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2066 · function

```
Electra::FMP4BoxVisualSampleEntry::~FMP4BoxVisualSampleEntry()
```

AST · строки 2066–2068

```
2067 Пустое тело функции.
```

<a id="sym-441377"></a>

## Electra::FMP4BoxVisualSampleEntry::GetWidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2070 · function

```
int32 Electra::FMP4BoxVisualSampleEntry::GetWidth() const
```

AST · строки 2070–2073

```
2072 Возвращает Width
```

<a id="sym-441378"></a>

## Electra::FMP4BoxVisualSampleEntry::GetHeight

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2075 · function

```
int32 Electra::FMP4BoxVisualSampleEntry::GetHeight() const
```

AST · строки 2075–2078

```
2077 Возвращает Height
```

<a id="sym-441379"></a>

## Electra::FMP4BoxVisualSampleEntry::FMP4BoxVisualSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2081 · prototype

```
Electra::FMP4BoxVisualSampleEntry::FMP4BoxVisualSampleEntry()
```

Явное объявление · строки 2081–2081

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441380"></a>

## Electra::FMP4BoxVisualSampleEntry::FMP4BoxVisualSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2082 · prototype

```
Electra::FMP4BoxVisualSampleEntry::FMP4BoxVisualSampleEntry(const FMP4BoxVisualSampleEntry &)
```

Явное объявление · строки 2082–2082

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441381"></a>

## Electra::FMP4BoxVisualSampleEntry::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2085 · function

```
UEMediaError Electra::FMP4BoxVisualSampleEntry::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 2085–2128

```
2087 Объявляет — uint32 Value32 = 0;
2088 Объявляет — uint16 Value16 = 0;
2089 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
2090 Вызывает RETURN_IF_ERROR(FMP4BoxSampleEntry::ReadAndParseAttributes(ParseInfo))
2092 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
2093 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
2094 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
2095 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
2096 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
2098 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Width))
2099 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Height))
2100 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(HorizontalResolutionDPI))
2101 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(VerticalResolutionDPI))
2103 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
2104 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(FrameCount))
2105 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(CompressorName, 32))
2106 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Depth))
2107 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
2109 Если (Value16 != kAllOnes16)
2111   Возвращает UEMEDIA_ERROR_FORMAT_ERROR
2114 Объявляет — int64 NowAt = ParseInfo->Reader()->GetCurrentReadOffset();
2115 Объявляет — int32 BytesRemaining = (int32)(BoxSize - (NowAt - StartOffset));
2116 Если (BytesRemaining > 0)
2118   Записывает в bIsLeafBox значение false
2119   Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(this, NowAt + BytesRemaining))
2120   Записывает в BytesRemaining значение (int32)(BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
2121   Вызывает check(BytesRemaining >= 0)
2122   Если (BytesRemaining > 0)
2124     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(nullptr, BytesRemaining))
2127 Возвращает Error
```

<a id="sym-441382"></a>

## Electra::FMP4BoxAudioSampleEntry::FMP4BoxAudioSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2146 · function

```
Electra::FMP4BoxAudioSampleEntry::FMP4BoxAudioSampleEntry(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox,int32 InSTSDBoxVersion)
```

AST · строки 2146–2150

```
2147 Инициализирует — : FMP4BoxSampleEntry(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , STSDBoxVersion(InSTSDBoxVersion)
2149 Пустое тело функции.
```

<a id="sym-441383"></a>

## Electra::FMP4BoxAudioSampleEntry::~FMP4BoxAudioSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2152 · function

```
Electra::FMP4BoxAudioSampleEntry::~FMP4BoxAudioSampleEntry()
```

AST · строки 2152–2154

```
2153 Пустое тело функции.
```

<a id="sym-441384"></a>

## Electra::FMP4BoxAudioSampleEntry::GetSampleRate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2156 · function

```
uint32 Electra::FMP4BoxAudioSampleEntry::GetSampleRate() const
```

AST · строки 2156–2159

```
2158 Возвращает SampleRate
```

<a id="sym-441385"></a>

## Electra::FMP4BoxAudioSampleEntry::GetChannelCount

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2160 · function

```
int32 Electra::FMP4BoxAudioSampleEntry::GetChannelCount() const
```

AST · строки 2160–2163

```
2162 Возвращает ChannelCount
```

<a id="sym-441386"></a>

## Electra::FMP4BoxAudioSampleEntry::GetSampleSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2164 · function

```
int32 Electra::FMP4BoxAudioSampleEntry::GetSampleSize() const
```

AST · строки 2164–2167

```
2166 Возвращает SampleSize
```

<a id="sym-441387"></a>

## Electra::FMP4BoxAudioSampleEntry::HaveFormatSpecificFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2169 · function

```
bool Electra::FMP4BoxAudioSampleEntry::HaveFormatSpecificFlags() const
```

Результат определяет оператор == для левого операнда Version и правого операнда 2.

AST · строки 2169–2172

```
2171 Возвращает Version == 2
```

<a id="sym-441388"></a>

## Electra::FMP4BoxAudioSampleEntry::GetFormatSpecificFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2173 · function

```
int32 Electra::FMP4BoxAudioSampleEntry::GetFormatSpecificFlags() const
```

AST · строки 2173–2176

```
2175 Возвращает FormatSpecificFlags
```

<a id="sym-441389"></a>

## Electra::FMP4BoxAudioSampleEntry::GetConstBytesPerAudioPacket

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2177 · function

```
uint32 Electra::FMP4BoxAudioSampleEntry::GetConstBytesPerAudioPacket() const
```

AST · строки 2177–2180

```
2179 Возвращает ConstBytesPerAudioPacket
```

<a id="sym-441390"></a>

## Electra::FMP4BoxAudioSampleEntry::GetConstLPCMFramesPerAudioPacket

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2181 · function

```
uint32 Electra::FMP4BoxAudioSampleEntry::GetConstLPCMFramesPerAudioPacket() const
```

AST · строки 2181–2184

```
2183 Возвращает ConstLPCMFramesPerAudioPacket
```

<a id="sym-441391"></a>

## Electra::FMP4BoxAudioSampleEntry::FMP4BoxAudioSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2187 · prototype

```
Electra::FMP4BoxAudioSampleEntry::FMP4BoxAudioSampleEntry()
```

Явное объявление · строки 2187–2187

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441392"></a>

## Electra::FMP4BoxAudioSampleEntry::FMP4BoxAudioSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2188 · prototype

```
Electra::FMP4BoxAudioSampleEntry::FMP4BoxAudioSampleEntry(const FMP4BoxAudioSampleEntry &)
```

Явное объявление · строки 2188–2188

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441393"></a>

## Electra::FMP4BoxAudioSampleEntry::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2191 · function

```
UEMediaError Electra::FMP4BoxAudioSampleEntry::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 2191–2278

```
2197 Объявляет — uint32 Value32 = 0;
2198 Объявляет — uint16 Value16 = 0;
2199 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
2200 Вызывает RETURN_IF_ERROR(FMP4BoxSampleEntry::ReadAndParseAttributes(ParseInfo))
2201 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Version))
2203 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
2204 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
2207 Если (Version == 0 || Version == 1)
2209   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(ChannelCount))
2210   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SampleSize))
2211   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
2212   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
2213   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SampleRate))
2217   Если (STSDBoxVersion == 0 && Version == 1 && SampleRate != (1 << 16))
2220     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
2221     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
2222     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
2223     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
2225   Обновляет SampleRate операцией >>= с 16
2228 Иначе
2228   Если (Version == 2)
2230     Объявляет — int32 SizeOfStructOnly = 0;
2231     Объявляет — int32 NumChannels = 0;
2232     Объявляет — int32 ConstBitsPerChannel = 0;
2233     Операция — union Int64toDouble { uint64 ui64; double dbl64; }
2238     Объявляет — Int64toDouble SampleRateCnv;
2239     Записывает в SampleRateCnv.ui64 значение 0
2240     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
2241     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
2242     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
2243     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
2244     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
2245     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SizeOfStructOnly))
2246     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SampleRateCnv.ui64))
2247     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(NumChannels))
2248     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
2249     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(ConstBitsPerChannel))
2250     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(FormatSpecificFlags))
2251     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(ConstBytesPerAudioPacket))
2252     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(ConstLPCMFramesPerAudioPacket))
2254     Записывает в SampleRate значение (uint32) SampleRateCnv.dbl64
2255     Записывает в ChannelCount значение (uint16) NumChannels
2256     Записывает в SampleSize значение (uint16) ConstBitsPerChannel
2258   Иначе
2260     Возвращает UEMEDIA_ERROR_FORMAT_ERROR
2264 Объявляет — int64 NowAt = ParseInfo->Reader()->GetCurrentReadOffset();
2265 Объявляет — int32 BytesRemaining = (int32)(BoxSize - (NowAt - StartOffset));
2266 Если (BytesRemaining > 0)
2268   Записывает в bIsLeafBox значение false
2269   Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(this, NowAt + BytesRemaining))
2270   Записывает в BytesRemaining значение (int32)(BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
2271   Вызывает check(BytesRemaining >= 0)
2272   Если (BytesRemaining > 0)
2274     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(nullptr, BytesRemaining))
2277 Возвращает Error
```

<a id="sym-441394"></a>

## Electra::FMP4BoxTimecodeSampleEntry::FMP4BoxTimecodeSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2297 · function

```
Electra::FMP4BoxTimecodeSampleEntry::FMP4BoxTimecodeSampleEntry(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 2297–2300

```
2298 Инициализирует — : FMP4BoxSampleEntry(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
2299 Пустое тело функции.
```

<a id="sym-441395"></a>

## Electra::FMP4BoxTimecodeSampleEntry::~FMP4BoxTimecodeSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2302 · prototype

```
Electra::FMP4BoxTimecodeSampleEntry::~FMP4BoxTimecodeSampleEntry()
```

Явное объявление · строки 2302–2302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441396"></a>

## Electra::FMP4BoxTimecodeSampleEntry::GetFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2316 · function

```
uint32 Electra::FMP4BoxTimecodeSampleEntry::GetFlags() const
```

AST · строки 2316–2316

```
2316 Возвращает Flags
```

<a id="sym-441397"></a>

## Electra::FMP4BoxTimecodeSampleEntry::GetTimeScale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2317 · function

```
uint32 Electra::FMP4BoxTimecodeSampleEntry::GetTimeScale() const
```

AST · строки 2317–2317

```
2317 Возвращает TimeScale
```

<a id="sym-441398"></a>

## Electra::FMP4BoxTimecodeSampleEntry::GetFrameDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2318 · function

```
uint32 Electra::FMP4BoxTimecodeSampleEntry::GetFrameDuration() const
```

AST · строки 2318–2318

```
2318 Возвращает FrameDuration
```

<a id="sym-441399"></a>

## Electra::FMP4BoxTimecodeSampleEntry::GetNumberOfFrames

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2319 · function

```
uint32 Electra::FMP4BoxTimecodeSampleEntry::GetNumberOfFrames() const
```

AST · строки 2319–2319

```
2319 Возвращает NumberOfFrames
```

<a id="sym-441400"></a>

## Electra::FMP4BoxTimecodeSampleEntry::FMP4BoxTimecodeSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2322 · prototype

```
Electra::FMP4BoxTimecodeSampleEntry::FMP4BoxTimecodeSampleEntry()
```

Явное объявление · строки 2322–2322

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441401"></a>

## Electra::FMP4BoxTimecodeSampleEntry::FMP4BoxTimecodeSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2323 · prototype

```
Electra::FMP4BoxTimecodeSampleEntry::FMP4BoxTimecodeSampleEntry(const FMP4BoxTimecodeSampleEntry &)
```

Явное объявление · строки 2323–2323

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441402"></a>

## Electra::FMP4BoxTimecodeSampleEntry::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2326 · function

```
UEMediaError Electra::FMP4BoxTimecodeSampleEntry::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 2326–2356

```
2328 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
2329 Вызывает RETURN_IF_ERROR(FMP4BoxSampleEntry::ReadAndParseAttributes(ParseInfo))
2331 Объявляет — uint32 Reserved32 = 0;
2332 Объявляет — uint8 Reserved8 = 0;
2334 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Reserved32))
2335 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Flags))
2336 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(TimeScale))
2337 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(FrameDuration))
2338 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(NumberOfFrames))
2339 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Reserved8))
2342 Объявляет — const int64 NowAt = ParseInfo->Reader()->GetCurrentReadOffset();
2343 Объявляет — int32 BytesRemaining = static_cast<int32>(BoxSize - (NowAt - StartOffset));
2344 Если (BytesRemaining > 0)
2346   Записывает в bIsLeafBox значение false
2347   Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(this, NowAt + BytesRemaining))
2348   Записывает в BytesRemaining значение static_cast<int32>(BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
2349   Вызывает check(BytesRemaining >= 0)
2350   Если (BytesRemaining > 0)
2352     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(nullptr, BytesRemaining))
2355 Возвращает Error
```

<a id="sym-441403"></a>

## Electra::FMP4BoxPlainTextSampleEntry::FMP4BoxPlainTextSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2370 · function

```
Electra::FMP4BoxPlainTextSampleEntry::FMP4BoxPlainTextSampleEntry(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox,int32 InSTSDBoxVersion)
```

AST · строки 2370–2374

```
2371 Инициализирует — : FMP4BoxSampleEntry(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , STSDBoxVersion(InSTSDBoxVersion)
2373 Пустое тело функции.
```

<a id="sym-441404"></a>

## Electra::FMP4BoxPlainTextSampleEntry::~FMP4BoxPlainTextSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2376 · function

```
Electra::FMP4BoxPlainTextSampleEntry::~FMP4BoxPlainTextSampleEntry()
```

AST · строки 2376–2378

```
2377 Пустое тело функции.
```

<a id="sym-441405"></a>

## Electra::FMP4BoxPlainTextSampleEntry::FMP4BoxPlainTextSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2381 · prototype

```
Electra::FMP4BoxPlainTextSampleEntry::FMP4BoxPlainTextSampleEntry()
```

Явное объявление · строки 2381–2381

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441406"></a>

## Electra::FMP4BoxPlainTextSampleEntry::FMP4BoxPlainTextSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2382 · prototype

```
Electra::FMP4BoxPlainTextSampleEntry::FMP4BoxPlainTextSampleEntry(const FMP4BoxPlainTextSampleEntry &)
```

Явное объявление · строки 2382–2382

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441407"></a>

## Electra::FMP4BoxPlainTextSampleEntry::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2385 · function

```
UEMediaError Electra::FMP4BoxPlainTextSampleEntry::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 2385–2401

```
2387 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
2388 Вызывает RETURN_IF_ERROR(FMP4BoxSampleEntry::ReadAndParseAttributes(ParseInfo))
2391 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
2392 Если (BytesRemaining)
2395   Записывает в bIsLeafBox значение false
2397   Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(this))
2400 Возвращает Error
```

<a id="sym-441408"></a>

## Electra::FMP4BoxTX3GSampleEntry::FMP4BoxTX3GSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2413 · function

```
Electra::FMP4BoxTX3GSampleEntry::FMP4BoxTX3GSampleEntry(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox,int32 InSTSDBoxVersion)
```

AST · строки 2413–2417

```
2414 Инициализирует — : FMP4BoxSampleEntry(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , STSDBoxVersion(InSTSDBoxVersion)
2416 Пустое тело функции.
```

<a id="sym-441409"></a>

## Electra::FMP4BoxTX3GSampleEntry::~FMP4BoxTX3GSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2419 · function

```
Electra::FMP4BoxTX3GSampleEntry::~FMP4BoxTX3GSampleEntry()
```

AST · строки 2419–2421

```
2420 Пустое тело функции.
```

<a id="sym-441410"></a>

## Electra::FMP4BoxTX3GSampleEntry::GetRawBoxData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2447 · function

```
const TArray<uint8> Electra::FMP4BoxTX3GSampleEntry::GetRawBoxData() const
```

AST · строки 2447–2450

```
2449 Возвращает BoxData
```

<a id="sym-441411"></a>

## Electra::FMP4BoxTX3GSampleEntry::GetTranslationX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2452 · function

```
int32 Electra::FMP4BoxTX3GSampleEntry::GetTranslationX() const
```

AST · строки 2452–2455

```
2454 Возвращает TranslationX
```

<a id="sym-441412"></a>

## Electra::FMP4BoxTX3GSampleEntry::GetTranslationY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2457 · function

```
int32 Electra::FMP4BoxTX3GSampleEntry::GetTranslationY() const
```

AST · строки 2457–2460

```
2459 Возвращает TranslationY
```

<a id="sym-441413"></a>

## Electra::FMP4BoxTX3GSampleEntry::GetWidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2462 · function

```
uint16 Electra::FMP4BoxTX3GSampleEntry::GetWidth() const
```

AST · строки 2462–2465

```
2464 Возвращает Width
```

<a id="sym-441414"></a>

## Electra::FMP4BoxTX3GSampleEntry::GetHeight

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2467 · function

```
uint16 Electra::FMP4BoxTX3GSampleEntry::GetHeight() const
```

AST · строки 2467–2470

```
2469 Возвращает Height
```

<a id="sym-441415"></a>

## Electra::FMP4BoxTX3GSampleEntry::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2472 · function

```
uint32 Electra::FMP4BoxTX3GSampleEntry::GetTimescale() const
```

AST · строки 2472–2475

```
2474 Возвращает Timescale
```

<a id="sym-441416"></a>

## Electra::FMP4BoxTX3GSampleEntry::FMP4BoxTX3GSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2478 · prototype

```
Electra::FMP4BoxTX3GSampleEntry::FMP4BoxTX3GSampleEntry()
```

Явное объявление · строки 2478–2478

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441417"></a>

## Electra::FMP4BoxTX3GSampleEntry::FMP4BoxTX3GSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2479 · prototype

```
Electra::FMP4BoxTX3GSampleEntry::FMP4BoxTX3GSampleEntry(const FMP4BoxTX3GSampleEntry &)
```

Явное объявление · строки 2479–2479

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441418"></a>

## Electra::FMP4BoxTX3GSampleEntry::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2482 · function

```
UEMediaError Electra::FMP4BoxTX3GSampleEntry::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 2482–2571

```
2484 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
2487 Объявляет — FMP4BoxReader::ScopedDataDuplication DuplicateBoxData(ParseInfo->Reader(), BoxData);
2489 Вызывает RETURN_IF_ERROR(FMP4BoxSampleEntry::ReadAndParseAttributes(ParseInfo))
2491 Объявляет — const FMP4BoxTKHD* TKHD = ParseInfo->GetCurrentTrackBox() ? static_cast<const FMP4BoxTKHD*>(ParseInfo->GetCurrentTrackBox()->GetBoxPath(FMP4Box::kBox_tkhd)) : nullptr;
2492 Если (TKHD)
2494   Записывает в Width значение TKHD->GetWidth()
2495   Записывает в Height значение TKHD->GetHeight()
2497   Записывает в TranslationX значение (int32) TKHD->GetMatrixValue(6)
2498   Записывает в TranslationY значение (int32) TKHD->GetMatrixValue(7)
2501 Объявляет — const FMP4BoxMDHD* MDHD = ParseInfo->GetCurrentTrackBox() ? static_cast<const FMP4BoxMDHD*>(ParseInfo->GetCurrentTrackBox()->FindBox(FMP4Box::kBox_mdhd)) : nullptr;
2502 Если (MDHD)
2504   Записывает в Timescale значение MDHD->GetTimescale()
2507 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DisplayFlags))
2508 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(HorizontalJustification))
2509 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(VerticalJustification))
2510 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(BackgroundColorRGBA, 4))
2513 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(BoxRecord.Top))
2514 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(BoxRecord.Left))
2515 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(BoxRecord.Bottom))
2516 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(BoxRecord.Right))
2519 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(StyleRecord.StartChar))
2520 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(StyleRecord.EndChar))
2521 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(StyleRecord.FontID))
2522 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(StyleRecord.FaceStyleFlags))
2523 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(StyleRecord.FontSize))
2524 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(StyleRecord.TextColorRGBA, 4))
2526 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
2529 Если (BytesRemaining < 10)
2531   Вызывает UE_LOGF(LogElectraMP4Parser, Error, "ERROR: ElectraPlayer/FMP4BoxTX3GSampleEntry::ReadAndParseAttributes(): Not enough data for the 'ftab' box")
2532   Возвращает UEMEDIA_ERROR_FORMAT_ERROR
2534 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(nullptr, 8))
2537 Объявляет — uint16 EntryCount;
2538 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(EntryCount))
2539 Вызывает FontRecords.Reserve(EntryCount)
2540 Цикл — for(int32 nEntry=0; nEntry<EntryCount; ++nEntry)
2542   Объявляет — FFontRecord& fr = FontRecords.AddDefaulted_GetRef();
2543   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(fr.FontID))
2544   Объявляет — uint8 FontNameLength;
2545   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(FontNameLength))
2546   Если (FontNameLength)
2548     Объявляет — uint8 FontName[256] {0};
2549     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(FontName, FontNameLength))
2550     Если (FontNameLength >= 2 && ((FontName[0] == 0xff && FontName[1] == 0xfe) || (FontName[0] == 0xfe && FontName[1] == 0xff)))
2552       Вызывает UE_LOGF(LogElectraMP4Parser, Error, "ERROR: ElectraPlayer/FMP4BoxTX3GSampleEntry::ReadAndParseAttributes(): Font name uses UTF16 which is not supported")
2553       Возвращает UEMEDIA_ERROR_FORMAT_ERROR
2555     Объявляет — FUTF8ToTCHAR cnv((const ANSICHAR*)FontName, FontNameLength);
2556     Записывает в fr.FontName значение FString::ConstructFromPtrSize(cnv.Get(), cnv.Length())
2561 Записывает в BytesRemaining значение BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset)
2562 Если (BytesRemaining)
2565   Записывает в bIsLeafBox значение false
2567   Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(this))
2570 Возвращает Error
```

<a id="sym-441419"></a>

## Electra::FMP4BoxWVTTSampleEntry::FMP4BoxWVTTSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2597 · function

```
Electra::FMP4BoxWVTTSampleEntry::FMP4BoxWVTTSampleEntry(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox,int32 InSTSDBoxVersion)
```

AST · строки 2597–2601

```
2598 Инициализирует — : FMP4BoxSampleEntry(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , STSDBoxVersion(InSTSDBoxVersion)
2600 Пустое тело функции.
```

<a id="sym-441420"></a>

## Electra::FMP4BoxWVTTSampleEntry::~FMP4BoxWVTTSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2603 · function

```
Electra::FMP4BoxWVTTSampleEntry::~FMP4BoxWVTTSampleEntry()
```

AST · строки 2603–2605

```
2604 Пустое тело функции.
```

<a id="sym-441421"></a>

## Electra::FMP4BoxWVTTSampleEntry::GetRawBoxData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2607 · function

```
const TArray<uint8> Electra::FMP4BoxWVTTSampleEntry::GetRawBoxData() const
```

AST · строки 2607–2610

```
2609 Возвращает BoxData
```

<a id="sym-441422"></a>

## Electra::FMP4BoxWVTTSampleEntry::GetTranslationX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2612 · function

```
int32 Electra::FMP4BoxWVTTSampleEntry::GetTranslationX() const
```

AST · строки 2612–2615

```
2614 Возвращает TranslationX
```

<a id="sym-441423"></a>

## Electra::FMP4BoxWVTTSampleEntry::GetTranslationY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2617 · function

```
int32 Electra::FMP4BoxWVTTSampleEntry::GetTranslationY() const
```

AST · строки 2617–2620

```
2619 Возвращает TranslationY
```

<a id="sym-441424"></a>

## Electra::FMP4BoxWVTTSampleEntry::GetWidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2622 · function

```
uint16 Electra::FMP4BoxWVTTSampleEntry::GetWidth() const
```

AST · строки 2622–2625

```
2624 Возвращает Width
```

<a id="sym-441425"></a>

## Electra::FMP4BoxWVTTSampleEntry::GetHeight

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2627 · function

```
uint16 Electra::FMP4BoxWVTTSampleEntry::GetHeight() const
```

AST · строки 2627–2630

```
2629 Возвращает Height
```

<a id="sym-441426"></a>

## Electra::FMP4BoxWVTTSampleEntry::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2632 · function

```
uint32 Electra::FMP4BoxWVTTSampleEntry::GetTimescale() const
```

AST · строки 2632–2635

```
2634 Возвращает Timescale
```

<a id="sym-441427"></a>

## Electra::FMP4BoxWVTTSampleEntry::FMP4BoxWVTTSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2638 · prototype

```
Electra::FMP4BoxWVTTSampleEntry::FMP4BoxWVTTSampleEntry()
```

Явное объявление · строки 2638–2638

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441428"></a>

## Electra::FMP4BoxWVTTSampleEntry::FMP4BoxWVTTSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2639 · prototype

```
Electra::FMP4BoxWVTTSampleEntry::FMP4BoxWVTTSampleEntry(const FMP4BoxWVTTSampleEntry &)
```

Явное объявление · строки 2639–2639

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441429"></a>

## Electra::FMP4BoxWVTTSampleEntry::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2642 · function

```
UEMediaError Electra::FMP4BoxWVTTSampleEntry::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 2642–2701

```
2644 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
2647 Объявляет — FMP4BoxReader::ScopedDataDuplication DuplicateBoxData(ParseInfo->Reader(), BoxData);
2649 Вызывает RETURN_IF_ERROR(FMP4BoxSampleEntry::ReadAndParseAttributes(ParseInfo))
2651 Объявляет — const FMP4BoxTKHD* TKHD = ParseInfo->GetCurrentTrackBox() ? static_cast<const FMP4BoxTKHD*>(ParseInfo->GetCurrentTrackBox()->GetBoxPath(FMP4Box::kBox_tkhd)) : nullptr;
2652 Если (TKHD)
2654   Записывает в Width значение TKHD->GetWidth()
2655   Записывает в Height значение TKHD->GetHeight()
2657   Записывает в TranslationX значение (int32) TKHD->GetMatrixValue(6)
2658   Записывает в TranslationY значение (int32) TKHD->GetMatrixValue(7)
2661 Объявляет — const FMP4BoxMDHD* MDHD = ParseInfo->GetCurrentTrackBox() ? static_cast<const FMP4BoxMDHD*>(ParseInfo->GetCurrentTrackBox()->FindBox(FMP4Box::kBox_mdhd)) : nullptr;
2662 Если (MDHD)
2664   Записывает в Timescale значение MDHD->GetTimescale()
2668 Объявляет — int32 BytesRemaining = (int32) (BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset));
2669 Если (BytesRemaining > 0)
2672   Записывает в bIsLeafBox значение false
2674   Цикл — for(; BytesRemaining>0; BytesRemaining = (int32) (BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset)))
2676     Объявляет — IParserISO14496_12::FBoxType ChildBoxType;
2677     Объявляет — int64 ChildBoxSize;
2678     Объявляет — uint8 ChildBoxUUID[16];
2680     Объявляет — int64 BoxStartOffset = ParseInfo->Reader()->GetCurrentReadOffset();
2681     Вызывает RETURN_IF_ERROR(ParseInfo->ReadBoxTypeAndSize(ChildBoxType, ChildBoxSize, ChildBoxUUID))
2682     Ветка препроцессора — #if MEDIA_DEBUG_HAS_BOX_NAMES
2683       Объявляет — char boxName[4];
2684       Записывает в *((uint32*)&boxName) значение MEDIA_TO_BIG_ENDIAN(ChildBoxType)
2686     Объявляет — int64 BoxDataOffset = ParseInfo->Reader()->GetCurrentReadOffset();
2687     Объявляет — FMP4Box* NextBox = new FMP4BoxIgnored(ChildBoxType, ChildBoxSize, BoxStartOffset, BoxDataOffset, true);
2689     Вызывает AddChildBox(NextBox)
2690     Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(NextBox))
2694 Объявляет — static const IParserISO14496_12::FBoxType kWebVTT_vttC = MAKE_BOX_ATOM('v', 't', 't', 'C');
2695 Если (!FindBox(kWebVTT_vttC, 1))
2697   Вызывает UE_LOGF(LogElectraMP4Parser, Error, "ERROR: ElectraPlayer/FMP4BoxWVTTSampleEntry::ReadAndParseAttributes(): Required 'vttC' box not found!")
2698   Возвращает UEMEDIA_ERROR_FORMAT_ERROR
2700 Возвращает Error
```

<a id="sym-441430"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::FMP4BoxXMLSubtitleSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2719 · function

```
Electra::FMP4BoxXMLSubtitleSampleEntry::FMP4BoxXMLSubtitleSampleEntry(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox,int32 InSTSDBoxVersion)
```

AST · строки 2719–2723

```
2720 Инициализирует — : FMP4BoxSampleEntry(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , STSDBoxVersion(InSTSDBoxVersion)
2722 Пустое тело функции.
```

<a id="sym-441431"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::~FMP4BoxXMLSubtitleSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2725 · function

```
Electra::FMP4BoxXMLSubtitleSampleEntry::~FMP4BoxXMLSubtitleSampleEntry()
```

AST · строки 2725–2727

```
2726 Пустое тело функции.
```

<a id="sym-441432"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::GetRawBoxData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2729 · function

```
const TArray<uint8> Electra::FMP4BoxXMLSubtitleSampleEntry::GetRawBoxData() const
```

AST · строки 2729–2732

```
2731 Возвращает BoxData
```

<a id="sym-441433"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::GetTranslationX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2734 · function

```
int32 Electra::FMP4BoxXMLSubtitleSampleEntry::GetTranslationX() const
```

AST · строки 2734–2737

```
2736 Возвращает TranslationX
```

<a id="sym-441434"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::GetTranslationY

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2739 · function

```
int32 Electra::FMP4BoxXMLSubtitleSampleEntry::GetTranslationY() const
```

AST · строки 2739–2742

```
2741 Возвращает TranslationY
```

<a id="sym-441435"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::GetWidth

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2744 · function

```
uint16 Electra::FMP4BoxXMLSubtitleSampleEntry::GetWidth() const
```

AST · строки 2744–2747

```
2746 Возвращает Width
```

<a id="sym-441436"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::GetHeight

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2749 · function

```
uint16 Electra::FMP4BoxXMLSubtitleSampleEntry::GetHeight() const
```

AST · строки 2749–2752

```
2751 Возвращает Height
```

<a id="sym-441437"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2754 · function

```
uint32 Electra::FMP4BoxXMLSubtitleSampleEntry::GetTimescale() const
```

AST · строки 2754–2757

```
2756 Возвращает Timescale
```

<a id="sym-441438"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::GetNamespace

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2759 · function

```
const FString & Electra::FMP4BoxXMLSubtitleSampleEntry::GetNamespace() const
```

Границы Ctags · строки 2759–2762

```
2761 Возвращает Namespace
```

<a id="sym-441439"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::GetSchemaLocation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2763 · function

```
const FString & Electra::FMP4BoxXMLSubtitleSampleEntry::GetSchemaLocation() const
```

Границы Ctags · строки 2763–2766

```
2765 Возвращает SchemaLocation
```

<a id="sym-441440"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::GetAuxiliaryMimeTypes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2767 · function

```
const TArray<FString> & Electra::FMP4BoxXMLSubtitleSampleEntry::GetAuxiliaryMimeTypes() const
```

Границы Ctags · строки 2767–2770

```
2769 Возвращает AuxiliaryMimeTypes
```

<a id="sym-441441"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::FMP4BoxXMLSubtitleSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2773 · prototype

```
Electra::FMP4BoxXMLSubtitleSampleEntry::FMP4BoxXMLSubtitleSampleEntry()
```

Явное объявление · строки 2773–2773

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441442"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::FMP4BoxXMLSubtitleSampleEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2774 · prototype

```
Electra::FMP4BoxXMLSubtitleSampleEntry::FMP4BoxXMLSubtitleSampleEntry(const FMP4BoxXMLSubtitleSampleEntry &)
```

Явное объявление · строки 2774–2774

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441443"></a>

## Electra::FMP4BoxXMLSubtitleSampleEntry::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2777 · function

```
UEMediaError Electra::FMP4BoxXMLSubtitleSampleEntry::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 2777–2838

```
2779 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
2782 Объявляет — FMP4BoxReader::ScopedDataDuplication DuplicateBoxData(ParseInfo->Reader(), BoxData);
2784 Вызывает RETURN_IF_ERROR(FMP4BoxSampleEntry::ReadAndParseAttributes(ParseInfo))
2786 Объявляет — const FMP4BoxTKHD* TKHD = ParseInfo->GetCurrentTrackBox() ? static_cast<const FMP4BoxTKHD*>(ParseInfo->GetCurrentTrackBox()->GetBoxPath(FMP4Box::kBox_tkhd)) : nullptr;
2787 Если (TKHD)
2789   Записывает в Width значение TKHD->GetWidth()
2790   Записывает в Height значение TKHD->GetHeight()
2792   Записывает в TranslationX значение (int32) TKHD->GetMatrixValue(6)
2793   Записывает в TranslationY значение (int32) TKHD->GetMatrixValue(7)
2796 Объявляет — const FMP4BoxMDHD* MDHD = ParseInfo->GetCurrentTrackBox() ? static_cast<const FMP4BoxMDHD*>(ParseInfo->GetCurrentTrackBox()->FindBox(FMP4Box::kBox_mdhd)) : nullptr;
2797 Если (MDHD)
2799   Записывает в Timescale значение MDHD->GetTimescale()
2802 Объявляет — int32 BytesRemaining = (int32) (BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset));
2803 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadString(Namespace, BytesRemaining))
2804 Записывает в BytesRemaining значение (int32) (BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
2805 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadString(SchemaLocation, BytesRemaining))
2806 Объявляет — FString AuxMimes;
2807 Записывает в BytesRemaining значение (int32) (BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
2808 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadString(AuxMimes, BytesRemaining))
2809 Вызывает AuxMimes.ParseIntoArrayWS(AuxiliaryMimeTypes)
2810 Записывает в BytesRemaining значение (int32) (BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
2813 Если (BytesRemaining > 0)
2816   Записывает в bIsLeafBox значение false
2818   Цикл — for(; BytesRemaining>0; BytesRemaining = (int32) (BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset)))
2820     Объявляет — IParserISO14496_12::FBoxType ChildBoxType;
2821     Объявляет — int64 ChildBoxSize;
2822     Объявляет — uint8 ChildBoxUUID[16];
2824     Объявляет — int64 BoxStartOffset = ParseInfo->Reader()->GetCurrentReadOffset();
2825     Вызывает RETURN_IF_ERROR(ParseInfo->ReadBoxTypeAndSize(ChildBoxType, ChildBoxSize, ChildBoxUUID))
2826     Ветка препроцессора — #if MEDIA_DEBUG_HAS_BOX_NAMES
2827       Объявляет — char boxName[4];
2828       Записывает в *((uint32*)&boxName) значение MEDIA_TO_BIG_ENDIAN(ChildBoxType)
2830     Объявляет — int64 BoxDataOffset = ParseInfo->Reader()->GetCurrentReadOffset();
2831     Объявляет — FMP4Box* NextBox = new FMP4BoxIgnored(ChildBoxType, ChildBoxSize, BoxStartOffset, BoxDataOffset, true);
2833     Вызывает AddChildBox(NextBox)
2834     Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(NextBox))
2837 Возвращает Error
```

<a id="sym-441444"></a>

## Electra::FMP4BoxAVCC::FMP4BoxAVCC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2859 · function

```
Electra::FMP4BoxAVCC::FMP4BoxAVCC(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 2859–2862

```
2860 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
2861 Пустое тело функции.
```

<a id="sym-441445"></a>

## Electra::FMP4BoxAVCC::~FMP4BoxAVCC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2864 · function

```
Electra::FMP4BoxAVCC::~FMP4BoxAVCC()
```

AST · строки 2864–2866

```
2865 Пустое тело функции.
```

<a id="sym-441446"></a>

## Electra::FMP4BoxAVCC::GetDecoderConfigurationRecord

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2868 · function

```
const TOptional<ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord> & Electra::FMP4BoxAVCC::GetDecoderConfigurationRecord() const
```

Границы Ctags · строки 2868–2871

```
2870 Возвращает ConfigurationRecord
```

<a id="sym-441447"></a>

## Electra::FMP4BoxAVCC::FMP4BoxAVCC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2874 · prototype

```
Electra::FMP4BoxAVCC::FMP4BoxAVCC()
```

Явное объявление · строки 2874–2874

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441448"></a>

## Electra::FMP4BoxAVCC::FMP4BoxAVCC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2875 · prototype

```
Electra::FMP4BoxAVCC::FMP4BoxAVCC(const FMP4BoxAVCC &)
```

Явное объявление · строки 2875–2875

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441449"></a>

## Electra::FMP4BoxAVCC::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2878 · function

```
UEMediaError Electra::FMP4BoxAVCC::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 2878–2901

```
2880 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
2881 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
2882 Если (BytesRemaining)
2884   Объявляет — uint8* TempBuffer = (uint8*)FMemory::Malloc(BytesRemaining);
2885   Если (!TempBuffer)
2887     Возвращает UEMEDIA_ERROR_OOM
2889   Записывает в Error значение ParseInfo->Reader()->ReadBytes(TempBuffer, BytesRemaining)
2890   Если (Error == UEMEDIA_ERROR_OK)
2892     Объявляет — ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord dcr;
2893     Если (dcr.Parse(MakeConstArrayView(TempBuffer, BytesRemaining)))
2895       Записывает в ConfigurationRecord значение MoveTemp(dcr)
2898   Вызывает FMemory::Free(TempBuffer)
2900 Возвращает Error
```

<a id="sym-441450"></a>

## Electra::FMP4BoxHVCC::FMP4BoxHVCC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2912 · function

```
Electra::FMP4BoxHVCC::FMP4BoxHVCC(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 2912–2915

```
2913 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
2914 Пустое тело функции.
```

<a id="sym-441451"></a>

## Electra::FMP4BoxHVCC::~FMP4BoxHVCC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2917 · function

```
Electra::FMP4BoxHVCC::~FMP4BoxHVCC()
```

AST · строки 2917–2919

```
2918 Пустое тело функции.
```

<a id="sym-441452"></a>

## Electra::FMP4BoxHVCC::GetDecoderConfigurationRecord

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2921 · function

```
const TOptional<ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord> & Electra::FMP4BoxHVCC::GetDecoderConfigurationRecord() const
```

Границы Ctags · строки 2921–2924

```
2923 Возвращает ConfigurationRecord
```

<a id="sym-441453"></a>

## Electra::FMP4BoxHVCC::FMP4BoxHVCC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2927 · prototype

```
Electra::FMP4BoxHVCC::FMP4BoxHVCC()
```

Явное объявление · строки 2927–2927

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441454"></a>

## Electra::FMP4BoxHVCC::FMP4BoxHVCC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2928 · prototype

```
Electra::FMP4BoxHVCC::FMP4BoxHVCC(const FMP4BoxHVCC &)
```

Явное объявление · строки 2928–2928

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441455"></a>

## Electra::FMP4BoxHVCC::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2931 · function

```
UEMediaError Electra::FMP4BoxHVCC::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 2931–2954

```
2933 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
2934 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
2935 Если (BytesRemaining)
2937   Объявляет — uint8* TempBuffer = (uint8*)FMemory::Malloc(BytesRemaining);
2938   Если (!TempBuffer)
2940     Возвращает UEMEDIA_ERROR_OOM
2942   Записывает в Error значение ParseInfo->Reader()->ReadBytes(TempBuffer, BytesRemaining)
2943   Если (Error == UEMEDIA_ERROR_OK)
2945     Объявляет — ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord dcr;
2946     Если (dcr.Parse(MakeConstArrayView(TempBuffer, BytesRemaining)))
2948       Записывает в ConfigurationRecord значение MoveTemp(dcr)
2951   Вызывает FMemory::Free(TempBuffer)
2953 Возвращает Error
```

<a id="sym-441456"></a>

## Electra::FMP4BoxESDS::FMP4BoxESDS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2966 · function

```
Electra::FMP4BoxESDS::FMP4BoxESDS(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 2966–2969

```
2967 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
2968 Пустое тело функции.
```

<a id="sym-441457"></a>

## Electra::FMP4BoxESDS::~FMP4BoxESDS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2971 · function

```
Electra::FMP4BoxESDS::~FMP4BoxESDS()
```

AST · строки 2971–2973

```
2972 Пустое тело функции.
```

<a id="sym-441458"></a>

## Electra::FMP4BoxESDS::GetESDescriptor

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2975 · function

```
const MPEG::FESDescriptor & Electra::FMP4BoxESDS::GetESDescriptor() const
```

Границы Ctags · строки 2975–2978

```
2977 Возвращает ESDescriptor
```

<a id="sym-441459"></a>

## Electra::FMP4BoxESDS::FMP4BoxESDS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2982 · prototype

```
Electra::FMP4BoxESDS::FMP4BoxESDS()
```

Явное объявление · строки 2982–2982

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441460"></a>

## Electra::FMP4BoxESDS::FMP4BoxESDS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2983 · prototype

```
Electra::FMP4BoxESDS::FMP4BoxESDS(const FMP4BoxESDS &)
```

Явное объявление · строки 2983–2983

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441461"></a>

## Electra::FMP4BoxESDS::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 2986 · function

```
UEMediaError Electra::FMP4BoxESDS::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 2986–3007

```
2988 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
2989 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
2991 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
2992 Если (BytesRemaining)
2994   Объявляет — void* TempBuffer = FMemory::Malloc(BytesRemaining);
2995   Если (!TempBuffer)
2997     Возвращает UEMEDIA_ERROR_OOM
2999   Записывает в Error значение ParseInfo->Reader()->ReadBytes(TempBuffer, BytesRemaining)
3000   Если (Error == UEMEDIA_ERROR_OK)
3002     Вызывает ESDescriptor.SetRawData(TempBuffer, BytesRemaining)
3004   Вызывает FMemory::Free(TempBuffer)
3006 Возвращает Error
```

<a id="sym-441462"></a>

## Electra::FMP4BoxDAC3::FMP4BoxDAC3

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3019 · function

```
Electra::FMP4BoxDAC3::FMP4BoxDAC3(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3019–3022

```
3020 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
3021 Пустое тело функции.
```

<a id="sym-441463"></a>

## Electra::FMP4BoxDAC3::~FMP4BoxDAC3

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3024 · function

```
Electra::FMP4BoxDAC3::~FMP4BoxDAC3()
```

AST · строки 3024–3026

```
3025 Пустое тело функции.
```

<a id="sym-441464"></a>

## Electra::FMP4BoxDAC3::FMP4BoxDAC3

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3029 · prototype

```
Electra::FMP4BoxDAC3::FMP4BoxDAC3()
```

Явное объявление · строки 3029–3029

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441465"></a>

## Electra::FMP4BoxDAC3::FMP4BoxDAC3

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3030 · prototype

```
Electra::FMP4BoxDAC3::FMP4BoxDAC3(const FMP4BoxDAC3 &)
```

Явное объявление · строки 3030–3030

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441466"></a>

## Electra::FMP4BoxDAC3::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3033 · function

```
UEMediaError Electra::FMP4BoxDAC3::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3033–3044

```
3035 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3037 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
3038 Если (BytesRemaining)
3040   Вызывает AC3SpecificBox.SetNumUninitialized(BytesRemaining)
3041   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(&AC3SpecificBox[0], BytesRemaining))
3043 Возвращает Error
```

<a id="sym-441467"></a>

## Electra::FMP4BoxDEC3::FMP4BoxDEC3

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3056 · function

```
Electra::FMP4BoxDEC3::FMP4BoxDEC3(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3056–3059

```
3057 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
3058 Пустое тело функции.
```

<a id="sym-441468"></a>

## Electra::FMP4BoxDEC3::~FMP4BoxDEC3

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3061 · function

```
Electra::FMP4BoxDEC3::~FMP4BoxDEC3()
```

AST · строки 3061–3063

```
3062 Пустое тело функции.
```

<a id="sym-441469"></a>

## Electra::FMP4BoxDEC3::FMP4BoxDEC3

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3066 · prototype

```
Electra::FMP4BoxDEC3::FMP4BoxDEC3()
```

Явное объявление · строки 3066–3066

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441470"></a>

## Electra::FMP4BoxDEC3::FMP4BoxDEC3

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3067 · prototype

```
Electra::FMP4BoxDEC3::FMP4BoxDEC3(const FMP4BoxDEC3 &)
```

Явное объявление · строки 3067–3067

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441471"></a>

## Electra::FMP4BoxDEC3::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3070 · function

```
UEMediaError Electra::FMP4BoxDEC3::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3070–3081

```
3072 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3074 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
3075 Если (BytesRemaining)
3077   Вызывает EC3SpecificBox.SetNumUninitialized(BytesRemaining)
3078   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(&EC3SpecificBox[0], BytesRemaining))
3080 Возвращает Error
```

<a id="sym-441472"></a>

## Electra::FMP4BoxBTRT::FMP4BoxBTRT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3094 · function

```
Electra::FMP4BoxBTRT::FMP4BoxBTRT(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3094–3098

```
3095 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , BufferSizeDB(0), MaxBitrate(0), AverageBitrate(0)
3097 Пустое тело функции.
```

<a id="sym-441473"></a>

## Electra::FMP4BoxBTRT::~FMP4BoxBTRT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3100 · function

```
Electra::FMP4BoxBTRT::~FMP4BoxBTRT()
```

AST · строки 3100–3102

```
3101 Пустое тело функции.
```

<a id="sym-441474"></a>

## Electra::FMP4BoxBTRT::GetBufferSizeDB

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3104 · function

```
uint32 Electra::FMP4BoxBTRT::GetBufferSizeDB() const
```

AST · строки 3104–3107

```
3106 Возвращает BufferSizeDB
```

<a id="sym-441475"></a>

## Electra::FMP4BoxBTRT::GetMaxBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3108 · function

```
uint32 Electra::FMP4BoxBTRT::GetMaxBitrate() const
```

AST · строки 3108–3111

```
3110 Возвращает MaxBitrate
```

<a id="sym-441476"></a>

## Electra::FMP4BoxBTRT::GetAverageBitrate

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3112 · function

```
uint32 Electra::FMP4BoxBTRT::GetAverageBitrate() const
```

AST · строки 3112–3115

```
3114 Возвращает AverageBitrate
```

<a id="sym-441477"></a>

## Electra::FMP4BoxBTRT::FMP4BoxBTRT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3118 · prototype

```
Electra::FMP4BoxBTRT::FMP4BoxBTRT()
```

Явное объявление · строки 3118–3118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441478"></a>

## Electra::FMP4BoxBTRT::FMP4BoxBTRT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3119 · prototype

```
Electra::FMP4BoxBTRT::FMP4BoxBTRT(const FMP4BoxBTRT &)
```

Явное объявление · строки 3119–3119

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441479"></a>

## Electra::FMP4BoxBTRT::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3122 · function

```
UEMediaError Electra::FMP4BoxBTRT::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3122–3129

```
3124 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3125 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(BufferSizeDB))
3126 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(MaxBitrate))
3127 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(AverageBitrate))
3128 Возвращает Error
```

<a id="sym-441480"></a>

## Electra::FMP4BoxPASP::FMP4BoxPASP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3145 · function

```
Electra::FMP4BoxPASP::FMP4BoxPASP(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3145–3149

```
3146 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , HSpacing(0), VSpacing(0)
3148 Пустое тело функции.
```

<a id="sym-441481"></a>

## Electra::FMP4BoxPASP::~FMP4BoxPASP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3151 · function

```
Electra::FMP4BoxPASP::~FMP4BoxPASP()
```

AST · строки 3151–3153

```
3152 Пустое тело функции.
```

<a id="sym-441482"></a>

## Electra::FMP4BoxPASP::GetHSpacing

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3154 · function

```
uint32 Electra::FMP4BoxPASP::GetHSpacing() const
```

AST · строки 3154–3157

```
3156 Возвращает HSpacing
```

<a id="sym-441483"></a>

## Electra::FMP4BoxPASP::GetVSpacing

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3158 · function

```
uint32 Electra::FMP4BoxPASP::GetVSpacing() const
```

AST · строки 3158–3161

```
3160 Возвращает VSpacing
```

<a id="sym-441484"></a>

## Electra::FMP4BoxPASP::FMP4BoxPASP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3164 · prototype

```
Electra::FMP4BoxPASP::FMP4BoxPASP()
```

Явное объявление · строки 3164–3164

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441485"></a>

## Electra::FMP4BoxPASP::FMP4BoxPASP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3165 · prototype

```
Electra::FMP4BoxPASP::FMP4BoxPASP(const FMP4BoxPASP &)
```

Явное объявление · строки 3165–3165

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441486"></a>

## Electra::FMP4BoxPASP::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3168 · function

```
UEMediaError Electra::FMP4BoxPASP::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3168–3174

```
3170 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3171 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(HSpacing))
3172 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(VSpacing))
3173 Возвращает Error
```

<a id="sym-441487"></a>

## Electra::FMP4BoxELNG::FMP4BoxELNG

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3189 · function

```
Electra::FMP4BoxELNG::FMP4BoxELNG(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3189–3192

```
3190 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
3191 Пустое тело функции.
```

<a id="sym-441488"></a>

## Electra::FMP4BoxELNG::~FMP4BoxELNG

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3194 · function

```
Electra::FMP4BoxELNG::~FMP4BoxELNG()
```

AST · строки 3194–3196

```
3195 Пустое тело функции.
```

<a id="sym-441489"></a>

## Electra::FMP4BoxELNG::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3198 · function

```
const BCP47::FLanguageTag & Electra::FMP4BoxELNG::GetLanguageTag() const
```

Границы Ctags · строки 3198–3201

```
3200 Возвращает LanguageTag
```

<a id="sym-441490"></a>

## Electra::FMP4BoxELNG::FMP4BoxELNG

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3204 · prototype

```
Electra::FMP4BoxELNG::FMP4BoxELNG()
```

Явное объявление · строки 3204–3204

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441491"></a>

## Electra::FMP4BoxELNG::FMP4BoxELNG

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3205 · prototype

```
Electra::FMP4BoxELNG::FMP4BoxELNG(const FMP4BoxELNG &)
```

Явное объявление · строки 3205–3205

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441492"></a>

## Electra::FMP4BoxELNG::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3208 · function

```
UEMediaError Electra::FMP4BoxELNG::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3208–3216

```
3210 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3211 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
3212 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
3213 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadString(ExtendedLanguage, BytesRemaining, true))
3214 Вызывает BCP47::ParseRFC5646Tag(LanguageTag, ExtendedLanguage)
3215 Возвращает Error
```

<a id="sym-441493"></a>

## Electra::FMP4BoxPRFT::FMP4BoxPRFT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3231 · function

```
Electra::FMP4BoxPRFT::FMP4BoxPRFT(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3231–3235

```
3232 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , ReferenceTrackID(0), MediaTime(0)
3234 Пустое тело функции.
```

<a id="sym-441494"></a>

## Electra::FMP4BoxPRFT::~FMP4BoxPRFT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3237 · function

```
Electra::FMP4BoxPRFT::~FMP4BoxPRFT()
```

AST · строки 3237–3239

```
3238 Пустое тело функции.
```

<a id="sym-441495"></a>

## Electra::FMP4BoxPRFT::GetReferenceTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3241 · function

```
uint32 Electra::FMP4BoxPRFT::GetReferenceTrackID() const
```

AST · строки 3241–3244

```
3243 Возвращает ReferenceTrackID
```

<a id="sym-441496"></a>

## Electra::FMP4BoxPRFT::GetNtpTimestamp

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3246 · function

```
uint64 Electra::FMP4BoxPRFT::GetNtpTimestamp() const
```

AST · строки 3246–3249

```
3248 Возвращает NtpTimestamp
```

<a id="sym-441497"></a>

## Electra::FMP4BoxPRFT::GetMediaTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3251 · function

```
uint64 Electra::FMP4BoxPRFT::GetMediaTime() const
```

AST · строки 3251–3254

```
3253 Возвращает MediaTime
```

<a id="sym-441498"></a>

## Electra::FMP4BoxPRFT::FMP4BoxPRFT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3257 · prototype

```
Electra::FMP4BoxPRFT::FMP4BoxPRFT()
```

Явное объявление · строки 3257–3257

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441499"></a>

## Electra::FMP4BoxPRFT::FMP4BoxPRFT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3258 · prototype

```
Electra::FMP4BoxPRFT::FMP4BoxPRFT(const FMP4BoxPRFT &)
```

Явное объявление · строки 3258–3258

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441500"></a>

## Electra::FMP4BoxPRFT::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3261 · function

```
UEMediaError Electra::FMP4BoxPRFT::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3261–3279

```
3263 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3264 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
3265 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(ReferenceTrackID))
3266 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(NtpTimestamp))
3268 Если (Version == 0)
3270   Объявляет — uint32 Value32 = 0;
3271   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
3272   Записывает в MediaTime значение Value32
3274 Иначе
3276   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(MediaTime))
3278 Возвращает Error
```

<a id="sym-441501"></a>

## Electra::FMP4BoxEMSG::FMP4BoxEMSG

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3295 · function

```
Electra::FMP4BoxEMSG::FMP4BoxEMSG(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3295–3299

```
3296 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , Timescale(0), PresentationTimeDelta(0), PresentationTime(0), EventDuration(0), ID(0)
3298 Пустое тело функции.
```

<a id="sym-441502"></a>

## Electra::FMP4BoxEMSG::~FMP4BoxEMSG

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3301 · function

```
Electra::FMP4BoxEMSG::~FMP4BoxEMSG()
```

AST · строки 3301–3303

```
3302 Пустое тело функции.
```

<a id="sym-441503"></a>

## Electra::FMP4BoxEMSG::GetVersion

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3305 · function

```
int32 Electra::FMP4BoxEMSG::GetVersion() const
```

AST · строки 3305–3308

```
3307 Возвращает Version
```

<a id="sym-441504"></a>

## Electra::FMP4BoxEMSG::GetSchemeIdUri

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3309 · function

```
const FString & Electra::FMP4BoxEMSG::GetSchemeIdUri() const
```

Границы Ctags · строки 3309–3312

```
3311 Возвращает SchemeIdUri
```

<a id="sym-441505"></a>

## Electra::FMP4BoxEMSG::GetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3313 · function

```
const FString & Electra::FMP4BoxEMSG::GetValue() const
```

Границы Ctags · строки 3313–3316

```
3315 Возвращает Value
```

<a id="sym-441506"></a>

## Electra::FMP4BoxEMSG::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3317 · function

```
uint32 Electra::FMP4BoxEMSG::GetTimescale() const
```

AST · строки 3317–3320

```
3319 Возвращает Timescale
```

<a id="sym-441507"></a>

## Electra::FMP4BoxEMSG::GetPresentationTimeDelta

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3321 · function

```
uint32 Electra::FMP4BoxEMSG::GetPresentationTimeDelta() const
```

AST · строки 3321–3324

```
3323 Возвращает PresentationTimeDelta
```

<a id="sym-441508"></a>

## Electra::FMP4BoxEMSG::GetPresentationTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3325 · function

```
uint64 Electra::FMP4BoxEMSG::GetPresentationTime() const
```

AST · строки 3325–3328

```
3327 Возвращает PresentationTime
```

<a id="sym-441509"></a>

## Electra::FMP4BoxEMSG::GetEventDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3329 · function

```
uint32 Electra::FMP4BoxEMSG::GetEventDuration() const
```

AST · строки 3329–3332

```
3331 Возвращает EventDuration
```

<a id="sym-441510"></a>

## Electra::FMP4BoxEMSG::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3333 · function

```
uint32 Electra::FMP4BoxEMSG::GetID() const
```

AST · строки 3333–3336

```
3335 Возвращает ID
```

<a id="sym-441511"></a>

## Electra::FMP4BoxEMSG::GetMessageData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3337 · function

```
const TArray<uint8> & Electra::FMP4BoxEMSG::GetMessageData() const
```

Границы Ctags · строки 3337–3340

```
3339 Возвращает MessageData
```

<a id="sym-441512"></a>

## Electra::FMP4BoxEMSG::FMP4BoxEMSG

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3343 · prototype

```
Electra::FMP4BoxEMSG::FMP4BoxEMSG()
```

Явное объявление · строки 3343–3343

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441513"></a>

## Electra::FMP4BoxEMSG::FMP4BoxEMSG

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3344 · prototype

```
Electra::FMP4BoxEMSG::FMP4BoxEMSG(const FMP4BoxEMSG &)
```

Явное объявление · строки 3344–3344

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441514"></a>

## Electra::FMP4BoxEMSG::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3347 · function

```
UEMediaError Electra::FMP4BoxEMSG::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3347–3385

```
3349 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3350 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
3352 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
3353 Если (Version == 0)
3355   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadString(SchemeIdUri, BytesRemaining))
3356   Записывает в BytesRemaining значение BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset)
3357   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadString(Value, BytesRemaining))
3358   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Timescale))
3359   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(PresentationTimeDelta))
3360   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(EventDuration))
3361   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(ID))
3363 Иначе
3363   Если (Version == 1)
3365     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Timescale))
3366     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(PresentationTime))
3367     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(EventDuration))
3368     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(ID))
3369     Записывает в BytesRemaining значение BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset)
3370     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadString(SchemeIdUri, BytesRemaining))
3371     Записывает в BytesRemaining значение BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset)
3372     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadString(Value, BytesRemaining))
3374   Иначе
3376     Возвращает UEMEDIA_ERROR_FORMAT_ERROR
3378 Записывает в BytesRemaining значение BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset)
3379 Если (BytesRemaining)
3381   Вызывает MessageData.AddUninitialized(BytesRemaining)
3382   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(MessageData.GetData(), BytesRemaining))
3384 Возвращает Error
```

<a id="sym-441515"></a>

## Electra::FMP4BoxSTSD::FMP4BoxSTSD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3405 · function

```
Electra::FMP4BoxSTSD::FMP4BoxSTSD(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3405–3408

```
3406 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
3407 Пустое тело функции.
```

<a id="sym-441516"></a>

## Electra::FMP4BoxSTSD::~FMP4BoxSTSD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3410 · function

```
Electra::FMP4BoxSTSD::~FMP4BoxSTSD()
```

AST · строки 3410–3412

```
3411 Пустое тело функции.
```

<a id="sym-441517"></a>

## Electra::FMP4BoxSTSD::GetSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3423 · function

```
ESampleType Electra::FMP4BoxSTSD::GetSampleType() const
```

AST · строки 3423–3426

```
3425 Возвращает SampleType
```

<a id="sym-441518"></a>

## Electra::FMP4BoxSTSD::IsSupportedFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3428 · function

```
bool Electra::FMP4BoxSTSD::IsSupportedFormat() const
```

Результат определяет оператор != для левого операнда SampleType и правого операнда ESampleType::Ignored.

AST · строки 3428–3431

```
3430 Возвращает SampleType != ESampleType::Ignored
```

<a id="sym-441519"></a>

## Electra::FMP4BoxSTSD::FMP4BoxSTSD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3434 · prototype

```
Electra::FMP4BoxSTSD::FMP4BoxSTSD()
```

Явное объявление · строки 3434–3434

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441520"></a>

## Electra::FMP4BoxSTSD::FMP4BoxSTSD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3435 · prototype

```
Electra::FMP4BoxSTSD::FMP4BoxSTSD(const FMP4BoxSTSD &)
```

Явное объявление · строки 3435–3435

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441521"></a>

## Electra::FMP4BoxSTSD::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3438 · function

```
UEMediaError Electra::FMP4BoxSTSD::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3438–3600

```
3442 Записывает в bIsLeafBox значение false
3443 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3444 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
3447 Если (ParseInfo->GetCurrentHandlerBox() == nullptr && ParseInfo->GetCurrentMediaHandlerBox() == nullptr)
3449   Возвращает UEMEDIA_ERROR_FORMAT_ERROR
3451 Объявляет — uint32 EntryCount;
3452 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(EntryCount))
3454 Записывает в SampleType значение ESampleType::Ignored
3456 Если (ParseInfo->GetCurrentMediaHandlerBox())
3458   Выбор ветви — switch(ParseInfo->GetCurrentMediaHandlerBox()->GetType())
3460     Ветка FMP4Box::kBox_vmhd
3461       Записывает в SampleType значение ESampleType::Video
3462       Выходит из ближайшего цикла или switch — break;
3463     Ветка FMP4Box::kBox_smhd
3464       Записывает в SampleType значение ESampleType::Audio
3465       Выходит из ближайшего цикла или switch — break;
3466     Ветка FMP4Box::kBox_nmhd
3467     Ветка FMP4Box::kBox_sthd
3468       Записывает в SampleType значение ESampleType::Subtitles
3469       Выходит из ближайшего цикла или switch — break;
3470     Ветка FMP4Box::kBox_gmhd
3473       Записывает в SampleType значение ParseInfo->ShouldParseTimecodeInfo() ? ESampleType::Timecode : ESampleType::Ignored
3474       Выходит из ближайшего цикла или switch — break;
3475     Ветка default
3476       Записывает в SampleType значение ESampleType::Ignored
3477       Выходит из ближайшего цикла или switch — break;
3480 Иначе
3482   Объявляет — const FMP4BoxHDLR* CurrentHandler = static_cast<FMP4BoxHDLR*>(ParseInfo->GetCurrentHandlerBox());
3483   Выбор ветви — switch(CurrentHandler->GetHandlerType())
3485     Ветка FMP4Box::kTrack_vide
3486       Записывает в SampleType значение ESampleType::Video
3487       Выходит из ближайшего цикла или switch — break;
3488     Ветка FMP4Box::kTrack_soun
3489       Записывает в SampleType значение ESampleType::Audio
3490       Выходит из ближайшего цикла или switch — break;
3491     Ветка default
3492       Записывает в SampleType значение ESampleType::Ignored
3493       Выходит из ближайшего цикла или switch — break;
3497 Цикл — for(uint32 i=0; i<EntryCount; ++i)
3499   Объявляет — IParserISO14496_12::FBoxType ChildBoxType;
3500   Объявляет — int64 ChildBoxSize;
3501   Объявляет — uint8 ChildBoxUUID[16];
3503   Объявляет — int64 BoxStartOffset = ParseInfo->Reader()->GetCurrentReadOffset();
3504   Вызывает RETURN_IF_ERROR(ParseInfo->ReadBoxTypeAndSize(ChildBoxType, ChildBoxSize, ChildBoxUUID))
3505   Ветка препроцессора — #if MEDIA_DEBUG_HAS_BOX_NAMES
3506     Объявляет — char boxName[4];
3507     Записывает в *((uint32*)&boxName) значение MEDIA_TO_BIG_ENDIAN(ChildBoxType)
3509   Объявляет — int64 BoxDataOffset = ParseInfo->Reader()->GetCurrentReadOffset();
3510   Объявляет — FMP4Box* NextBox = nullptr;
3511   Выбор ветви — switch(SampleType)
3513     Ветка ESampleType::Video
3515       Записывает в NextBox значение new FMP4BoxVisualSampleEntry(ChildBoxType, ChildBoxSize, BoxStartOffset, BoxDataOffset, true)
3516       Выходит из ближайшего цикла или switch — break;
3518     Ветка ESampleType::Audio
3520       Записывает в NextBox значение new FMP4BoxAudioSampleEntry(ChildBoxType, ChildBoxSize, BoxStartOffset, BoxDataOffset, true, Version)
3521       Выходит из ближайшего цикла или switch — break;
3523     Ветка ESampleType::Subtitles
3525       Если (ChildBoxType == FMP4Box::kSample_tx3g)
3527         Записывает в NextBox значение new FMP4BoxTX3GSampleEntry(ChildBoxType, ChildBoxSize, BoxStartOffset, BoxDataOffset, true, Version)
3529       Иначе
3529         Если (ChildBoxType == FMP4Box::kSample_wvtt)
3531           Записывает в NextBox значение new FMP4BoxWVTTSampleEntry(ChildBoxType, ChildBoxSize, BoxStartOffset, BoxDataOffset, true, Version)
3533         Иначе
3533           Если (ChildBoxType == FMP4Box::kSample_stpp)
3535             Записывает в NextBox значение new FMP4BoxXMLSubtitleSampleEntry(ChildBoxType, ChildBoxSize, BoxStartOffset, BoxDataOffset, true, Version)
3537           Иначе
3539             Записывает в NextBox значение new FMP4BoxIgnored(ChildBoxType, ChildBoxSize, BoxStartOffset, BoxDataOffset, true)
3541       Выходит из ближайшего цикла или switch — break;
3557     Ветка ESampleType::Timecode
3559       Если (ChildBoxType == FMP4Box::kSample_tmcd)
3561         Записывает в NextBox значение new FMP4BoxTimecodeSampleEntry(ChildBoxType, ChildBoxSize, BoxStartOffset, BoxDataOffset, true)
3563       Иначе
3565         Записывает в SampleType значение ESampleType::Ignored
3566         Записывает в NextBox значение new FMP4BoxIgnored(ChildBoxType, ChildBoxSize, BoxStartOffset, BoxDataOffset, true)
3568       Выходит из ближайшего цикла или switch — break;
3570     Ветка default
3572       Записывает в NextBox значение new FMP4BoxIgnored(ChildBoxType, ChildBoxSize, BoxStartOffset, BoxDataOffset, true)
3573       Выходит из ближайшего цикла или switch — break;
3576   Вызывает AddChildBox(NextBox)
3577   Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(NextBox))
3579   Объявляет — int64 BoxOffsetAfterParse = ParseInfo->Reader()->GetCurrentReadOffset();
3580   Объявляет — int64 BoxBytesParsed = BoxOffsetAfterParse - BoxStartOffset;
3581   Объявляет — int64 BoxBytesNotParsed = ChildBoxSize - BoxBytesParsed;
3582   Если (BoxBytesNotParsed > 0)
3584     Вызывает RETURN_IF_ERROR(ReadFillerData(ParseInfo, BoxBytesNotParsed))
3586   Иначе
3586     Если (BoxBytesNotParsed < 0)
3589       Вызывает check(!"How did this happen?")
3590       Возвращает UEMEDIA_ERROR_FORMAT_ERROR
3593   Если (BoxOffsetAfterParse >= GetStartOffset() + GetSize())
3595     Возвращает Error
3599 Возвращает Error
```

<a id="sym-441522"></a>

## Electra::FMP4BoxSTTS::FMP4BoxSTTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3614 · function

```
Electra::FMP4BoxSTTS::FMP4BoxSTTS(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3614–3618

```
3615 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , NumTotalSamples(0), TotalDuration(0)
3617 Пустое тело функции.
```

<a id="sym-441523"></a>

## Electra::FMP4BoxSTTS::~FMP4BoxSTTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3620 · function

```
Electra::FMP4BoxSTTS::~FMP4BoxSTTS()
```

AST · строки 3620–3622

```
3621 Пустое тело функции.
```

<a id="sym-441524"></a>

## Electra::FMP4BoxSTTS::GetNumTotalSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3630 · function

```
int64 Electra::FMP4BoxSTTS::GetNumTotalSamples() const
```

AST · строки 3630–3633

```
3632 Возвращает NumTotalSamples
```

<a id="sym-441525"></a>

## Electra::FMP4BoxSTTS::GetNumberOfEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3635 · function

```
int32 Electra::FMP4BoxSTTS::GetNumberOfEntries() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3635–3638

```
3637 Возвращает Entries.Num()
```

<a id="sym-441526"></a>

## Electra::FMP4BoxSTTS::GetEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3640 · function

```
const FEntry & Electra::FMP4BoxSTTS::GetEntry(int32 EntryIndex) const
```

Возвращает результат индексирования Entries значением EntryIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

Границы Ctags · строки 3640–3643

```
3642 Возвращает Entries[EntryIndex]
```

<a id="sym-441527"></a>

## Electra::FMP4BoxSTTS::FMP4BoxSTTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3646 · prototype

```
Electra::FMP4BoxSTTS::FMP4BoxSTTS()
```

Явное объявление · строки 3646–3646

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441528"></a>

## Electra::FMP4BoxSTTS::FMP4BoxSTTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3647 · prototype

```
Electra::FMP4BoxSTTS::FMP4BoxSTTS(const FMP4BoxSTTS &)
```

Явное объявление · строки 3647–3647

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441529"></a>

## Electra::FMP4BoxSTTS::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3650 · function

```
UEMediaError Electra::FMP4BoxSTTS::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3650–3676

```
3652 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3653 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
3654 Объявляет — uint32 NumEntries = 0;
3655 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(NumEntries))
3656 Если (NumEntries)
3661   Вызывает Entries.Reserve(NumEntries)
3662   Объявляет — uint32 c = 0, d = 0;
3663   Цикл — for(uint32 i = 0; i < NumEntries; ++i)
3665     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(c))
3666     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(d))
3667     Объявляет — FEntry& e = Entries.AddDefaulted_GetRef();
3668     Записывает в e.SampleCount значение c
3669     Записывает в e.SampleDelta значение d
3671     Обновляет NumTotalSamples операцией += с c
3672     Обновляет TotalDuration операцией += с d * c
3675 Возвращает Error
```

<a id="sym-441530"></a>

## Electra::FMP4BoxCTTS::FMP4BoxCTTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3692 · function

```
Electra::FMP4BoxCTTS::FMP4BoxCTTS(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3692–3696

```
3693 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , NumTotalSamples(0)
3695 Пустое тело функции.
```

<a id="sym-441531"></a>

## Electra::FMP4BoxCTTS::~FMP4BoxCTTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3698 · function

```
Electra::FMP4BoxCTTS::~FMP4BoxCTTS()
```

AST · строки 3698–3700

```
3699 Пустое тело функции.
```

<a id="sym-441532"></a>

## Electra::FMP4BoxCTTS::GetNumberOfEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3708 · function

```
int32 Electra::FMP4BoxCTTS::GetNumberOfEntries() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3708–3711

```
3710 Возвращает Entries.Num()
```

<a id="sym-441533"></a>

## Electra::FMP4BoxCTTS::GetEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3713 · function

```
const FEntry Electra::FMP4BoxCTTS::GetEntry(int32 EntryIndex) const
```

AST · строки 3713–3728

```
3715 Объявляет — FEntry e;
3716 Записывает в e.SampleCount значение Entries[EntryIndex].SampleCount
3726 Записывает в e.SampleOffset значение (int64)((int32)Entries[EntryIndex].SampleOffset)
3727 Возвращает e
```

<a id="sym-441534"></a>

## Electra::FMP4BoxCTTS::FMP4BoxCTTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3731 · prototype

```
Electra::FMP4BoxCTTS::FMP4BoxCTTS()
```

Явное объявление · строки 3731–3731

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441535"></a>

## Electra::FMP4BoxCTTS::FMP4BoxCTTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3732 · prototype

```
Electra::FMP4BoxCTTS::FMP4BoxCTTS(const FMP4BoxCTTS &)
```

Явное объявление · строки 3732–3732

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441536"></a>

## Electra::FMP4BoxCTTS::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3740 · function

```
UEMediaError Electra::FMP4BoxCTTS::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3740–3769

```
3742 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3743 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
3744 Объявляет — uint32 NumEntries = 0;
3745 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(NumEntries))
3746 Если (NumEntries)
3753   Вызывает Entries.Reserve(NumEntries)
3754   Объявляет — uint32 c = 0;
3755   Объявляет — uint32 o = 0;
3756   Цикл — for(uint32 i = 0; i < NumEntries; ++i)
3759     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(c))
3760     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(o))
3761     Объявляет — InternalEntry& e = Entries.AddDefaulted_GetRef();
3762     Записывает в e.SampleCount значение c
3763     Записывает в e.SampleOffset значение o
3765     Обновляет NumTotalSamples операцией += с c
3768 Возвращает Error
```

<a id="sym-441537"></a>

## Electra::FMP4BoxSTSS::FMP4BoxSTSS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3784 · function

```
Electra::FMP4BoxSTSS::FMP4BoxSTSS(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3784–3787

```
3785 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
3786 Пустое тело функции.
```

<a id="sym-441538"></a>

## Electra::FMP4BoxSTSS::~FMP4BoxSTSS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3789 · function

```
Electra::FMP4BoxSTSS::~FMP4BoxSTSS()
```

AST · строки 3789–3791

```
3790 Пустое тело функции.
```

<a id="sym-441539"></a>

## Electra::FMP4BoxSTSS::GetNumberOfEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3793 · function

```
int32 Electra::FMP4BoxSTSS::GetNumberOfEntries() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3793–3796

```
3795 Возвращает Entries.Num()
```

<a id="sym-441540"></a>

## Electra::FMP4BoxSTSS::GetEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3798 · function

```
uint32 Electra::FMP4BoxSTSS::GetEntry(int32 EntryIndex) const
```

Возвращает результат индексирования Entries значением EntryIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

AST · строки 3798–3801

```
3800 Возвращает Entries[EntryIndex]
```

<a id="sym-441541"></a>

## Electra::FMP4BoxSTSS::FMP4BoxSTSS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3803 · prototype

```
Electra::FMP4BoxSTSS::FMP4BoxSTSS()
```

Явное объявление · строки 3803–3803

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441542"></a>

## Electra::FMP4BoxSTSS::FMP4BoxSTSS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3804 · prototype

```
Electra::FMP4BoxSTSS::FMP4BoxSTSS(const FMP4BoxSTSS &)
```

Явное объявление · строки 3804–3804

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441543"></a>

## Electra::FMP4BoxSTSS::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3807 · function

```
UEMediaError Electra::FMP4BoxSTSS::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3807–3824

```
3809 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3810 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
3811 Объявляет — uint32 NumEntries = 0;
3812 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(NumEntries))
3813 Если (NumEntries)
3815   Вызывает Entries.Reserve(NumEntries)
3816   Объявляет — uint32 n = 0;
3817   Цикл — for(uint32 i = 0; i < NumEntries; ++i)
3819     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(n))
3820     Вызывает Entries.Push(n)
3823 Возвращает Error
```

<a id="sym-441544"></a>

## Electra::FMP4BoxSTSC::FMP4BoxSTSC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3838 · function

```
Electra::FMP4BoxSTSC::FMP4BoxSTSC(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3838–3841

```
3839 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
3840 Пустое тело функции.
```

<a id="sym-441545"></a>

## Electra::FMP4BoxSTSC::~FMP4BoxSTSC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3843 · function

```
Electra::FMP4BoxSTSC::~FMP4BoxSTSC()
```

AST · строки 3843–3845

```
3844 Пустое тело функции.
```

<a id="sym-441546"></a>

## Electra::FMP4BoxSTSC::GetNumberOfEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3854 · function

```
int32 Electra::FMP4BoxSTSC::GetNumberOfEntries() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3854–3857

```
3856 Возвращает Entries.Num()
```

<a id="sym-441547"></a>

## Electra::FMP4BoxSTSC::GetEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3859 · function

```
const FEntry & Electra::FMP4BoxSTSC::GetEntry(int32 EntryIndex) const
```

Возвращает результат индексирования Entries значением EntryIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

Границы Ctags · строки 3859–3862

```
3861 Возвращает Entries[EntryIndex]
```

<a id="sym-441548"></a>

## Electra::FMP4BoxSTSC::FMP4BoxSTSC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3865 · prototype

```
Electra::FMP4BoxSTSC::FMP4BoxSTSC()
```

Явное объявление · строки 3865–3865

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441549"></a>

## Electra::FMP4BoxSTSC::FMP4BoxSTSC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3866 · prototype

```
Electra::FMP4BoxSTSC::FMP4BoxSTSC(const FMP4BoxSTSC &)
```

Явное объявление · строки 3866–3866

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441550"></a>

## Electra::FMP4BoxSTSC::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3869 · function

```
UEMediaError Electra::FMP4BoxSTSC::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3869–3898

```
3871 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3872 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
3873 Объявляет — uint32 NumEntries = 0;
3874 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(NumEntries))
3875 Если (NumEntries)
3884   Вызывает Entries.Reserve(NumEntries)
3885   Объявляет — uint32 FirstChunk = 0, SamplesPerChunk = 0, DescriptionIndex = 0;
3886   Цикл — for(uint32 i = 0; i < NumEntries; ++i)
3888     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(FirstChunk))
3889     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SamplesPerChunk))
3890     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DescriptionIndex))
3891     Объявляет — FEntry& e = Entries.AddDefaulted_GetRef();
3892     Записывает в e.FirstChunk значение FirstChunk
3893     Записывает в e.SamplesPerChunk значение SamplesPerChunk
3894     Записывает в e.SampleDescriptionIndex значение DescriptionIndex
3897 Возвращает Error
```

<a id="sym-441551"></a>

## Electra::FMP4BoxSTSZ::FMP4BoxSTSZ

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3912 · function

```
Electra::FMP4BoxSTSZ::FMP4BoxSTSZ(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3912–3916

```
3913 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , NumEntries(0), SampleSize(0)
3915 Пустое тело функции.
```

<a id="sym-441552"></a>

## Electra::FMP4BoxSTSZ::~FMP4BoxSTSZ

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3918 · function

```
Electra::FMP4BoxSTSZ::~FMP4BoxSTSZ()
```

AST · строки 3918–3920

```
3919 Пустое тело функции.
```

<a id="sym-441553"></a>

## Electra::FMP4BoxSTSZ::GetNumTotalSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3922 · function

```
int32 Electra::FMP4BoxSTSZ::GetNumTotalSamples() const
```

AST · строки 3922–3927

```
3925 Вызывает check(NumEntries <= 0x7fffffff)
3926 Возвращает (int32)NumEntries
```

<a id="sym-441554"></a>

## Electra::FMP4BoxSTSZ::GetSampleSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3929 · function

```
uint32 Electra::FMP4BoxSTSZ::GetSampleSize(int32 SampleIndex) const
```

AST · строки 3929–3932

```
3931 Возвращает SampleSize == 0 ? Entries[SampleIndex] : SampleSize
```

<a id="sym-441555"></a>

## Electra::FMP4BoxSTSZ::FMP4BoxSTSZ

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3935 · prototype

```
Electra::FMP4BoxSTSZ::FMP4BoxSTSZ()
```

Явное объявление · строки 3935–3935

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441556"></a>

## Electra::FMP4BoxSTSZ::FMP4BoxSTSZ

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3936 · prototype

```
Electra::FMP4BoxSTSZ::FMP4BoxSTSZ(const FMP4BoxSTSZ &)
```

Явное объявление · строки 3936–3936

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441557"></a>

## Electra::FMP4BoxSTSZ::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3939 · function

```
UEMediaError Electra::FMP4BoxSTSZ::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3939–3956

```
3941 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
3942 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
3943 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SampleSize))
3944 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(NumEntries))
3945 Если (SampleSize == 0 && NumEntries != 0)
3947   Вызывает Entries.Reserve(NumEntries)
3948   Объявляет — uint32 n = 0;
3949   Цикл — for(uint32 i = 0; i < NumEntries; ++i)
3951     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(n))
3952     Вызывает Entries.Push(n)
3955 Возвращает Error
```

<a id="sym-441558"></a>

## Electra::FMP4BoxSTCO::FMP4BoxSTCO

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3972 · function

```
Electra::FMP4BoxSTCO::FMP4BoxSTCO(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 3972–3976

```
3973 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , NumEntries(0)
3975 Пустое тело функции.
```

<a id="sym-441559"></a>

## Electra::FMP4BoxSTCO::~FMP4BoxSTCO

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3978 · function

```
Electra::FMP4BoxSTCO::~FMP4BoxSTCO()
```

AST · строки 3978–3980

```
3979 Пустое тело функции.
```

<a id="sym-441560"></a>

## Electra::FMP4BoxSTCO::GetNumberOfEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3982 · function

```
int32 Electra::FMP4BoxSTCO::GetNumberOfEntries() const
```

AST · строки 3982–3985

```
3984 Возвращает (int32)NumEntries
```

<a id="sym-441561"></a>

## Electra::FMP4BoxSTCO::GetEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3987 · function

```
int64 Electra::FMP4BoxSTCO::GetEntry(int32 EntryIndex) const
```

AST · строки 3987–3990

```
3989 Возвращает Entries32.Num() ? (int64)Entries32[EntryIndex] : (int64)Entries64[EntryIndex]
```

<a id="sym-441562"></a>

## Electra::FMP4BoxSTCO::FMP4BoxSTCO

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3993 · prototype

```
Electra::FMP4BoxSTCO::FMP4BoxSTCO()
```

Явное объявление · строки 3993–3993

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441563"></a>

## Electra::FMP4BoxSTCO::FMP4BoxSTCO

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3994 · prototype

```
Electra::FMP4BoxSTCO::FMP4BoxSTCO(const FMP4BoxSTCO &)
```

Явное объявление · строки 3994–3994

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441564"></a>

## Electra::FMP4BoxSTCO::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 3997 · function

```
UEMediaError Electra::FMP4BoxSTCO::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 3997–4030

```
3999 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4000 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
4001 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(NumEntries))
4002 Если (NumEntries != 0)
4004   Если (GetType() == FMP4Box::kBox_stco)
4006     Вызывает Entries32.Reserve(NumEntries)
4007     Объявляет — uint32 n = 0;
4008     Цикл — for(uint32 i = 0; i < NumEntries; ++i)
4010       Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(n))
4011       Вызывает Entries32.Push(n)
4014   Иначе
4014     Если (GetType() == FMP4Box::kBox_co64)
4016       Вызывает Entries64.Reserve(NumEntries)
4017       Объявляет — uint64 n = 0;
4018       Цикл — for(uint32 i = 0; i < NumEntries; ++i)
4020         Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(n))
4021         Вызывает Entries64.Push(n)
4024     Иначе
4026       Возвращает UEMEDIA_ERROR_FORMAT_ERROR
4029 Возвращает Error
```

<a id="sym-441565"></a>

## Electra::FMP4BoxSIDX::FMP4BoxSIDX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4046 · function

```
Electra::FMP4BoxSIDX::FMP4BoxSIDX(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4046–4050

```
4047 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , EarliestPresentationTime(0), FirstOffset(0), ReferenceID(0), Timescale(0)
4049 Пустое тело функции.
```

<a id="sym-441566"></a>

## Electra::FMP4BoxSIDX::~FMP4BoxSIDX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4052 · function

```
Electra::FMP4BoxSIDX::~FMP4BoxSIDX()
```

AST · строки 4052–4054

```
4053 Пустое тело функции.
```

<a id="sym-441567"></a>

## Electra::FMP4BoxSIDX::GetEarliestPresentationTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4059 · function

```
uint64 Electra::FMP4BoxSIDX::GetEarliestPresentationTime() const
```

AST · строки 4059–4060

```
4060 Возвращает EarliestPresentationTime
```

<a id="sym-441568"></a>

## Electra::FMP4BoxSIDX::GetFirstOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4061 · function

```
uint64 Electra::FMP4BoxSIDX::GetFirstOffset() const
```

AST · строки 4061–4062

```
4062 Возвращает FirstOffset
```

<a id="sym-441569"></a>

## Electra::FMP4BoxSIDX::GetReferenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4063 · function

```
uint32 Electra::FMP4BoxSIDX::GetReferenceID() const
```

AST · строки 4063–4064

```
4064 Возвращает ReferenceID
```

<a id="sym-441570"></a>

## Electra::FMP4BoxSIDX::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4065 · function

```
uint32 Electra::FMP4BoxSIDX::GetTimescale() const
```

AST · строки 4065–4066

```
4066 Возвращает Timescale
```

<a id="sym-441571"></a>

## Electra::FMP4BoxSIDX::GetNumEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4067 · function

```
int32 Electra::FMP4BoxSIDX::GetNumEntries() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4067–4068

```
4068 Возвращает Entries.Num()
```

<a id="sym-441572"></a>

## Electra::FMP4BoxSIDX::GetEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4069 · function

```
const FEntry & Electra::FMP4BoxSIDX::GetEntry(int32 Index) const
```

Границы Ctags · строки 4069–4073

```
4071 Объявляет — static FEntry EmptyEntry = {0};
4072 Возвращает Index < Entries.Num() ? Entries[Index] : EmptyEntry
```

<a id="sym-441573"></a>

## Electra::FMP4BoxSIDX::FMP4BoxSIDX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4076 · prototype

```
Electra::FMP4BoxSIDX::FMP4BoxSIDX()
```

Явное объявление · строки 4076–4076

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441574"></a>

## Electra::FMP4BoxSIDX::FMP4BoxSIDX

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4077 · prototype

```
Electra::FMP4BoxSIDX::FMP4BoxSIDX(const FMP4BoxSIDX &)
```

Явное объявление · строки 4077–4077

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441575"></a>

## Electra::FMP4BoxSIDX::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4080 · function

```
UEMediaError Electra::FMP4BoxSIDX::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4080–4128

```
4082 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4083 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
4085 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(ReferenceID))
4086 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Timescale))
4087 Если (Version == 0)
4089   Объявляет — uint32 ept = 0, fo = 0;
4090   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(ept))
4091   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(fo))
4092   Записывает в EarliestPresentationTime значение ept
4093   Записывает в FirstOffset значение fo
4095 Иначе
4097   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(EarliestPresentationTime))
4098   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(FirstOffset))
4101 Объявляет — uint16 Value16 = 0, ReferenceCount = 0;
4102 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value16))
4103 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(ReferenceCount))
4105 Если (ReferenceCount)
4107   Вызывает Entries.Reserve(ReferenceCount)
4108   Цикл — for(uint32 i = 0; i < ReferenceCount; ++i)
4110     Объявляет — uint32 ReferenceTypeAndSize;
4111     Объявляет — uint32 SubSegmentDuration;
4112     Объявляет — uint32 SAPStartAndTypeAndDeltaTime;
4113     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(ReferenceTypeAndSize))
4114     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SubSegmentDuration))
4115     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SAPStartAndTypeAndDeltaTime))
4117     Объявляет — IParserISO14496_12::ISegmentIndex::FEntry e;
4118     Записывает в e.SubSegmentDuration значение SubSegmentDuration
4119     Записывает в e.IsReferenceType значение ReferenceTypeAndSize >> 31
4120     Записывает в e.Size значение ReferenceTypeAndSize & 0x7fffffff
4121     Записывает в e.StartsWithSAP значение SAPStartAndTypeAndDeltaTime >> 31
4122     Записывает в e.SAPType значение (SAPStartAndTypeAndDeltaTime >> 28) & 7
4123     Записывает в e.SAPDeltaTime значение SAPStartAndTypeAndDeltaTime & 0x0fffffffU
4124     Вызывает Entries.AddElement(MoveTemp(e))
4127 Возвращает Error
```

<a id="sym-441576"></a>

## Electra::FMP4BoxMFHD::FMP4BoxMFHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4146 · function

```
Electra::FMP4BoxMFHD::FMP4BoxMFHD(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4146–4150

```
4147 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , SequenceNumber(0)
4149 Пустое тело функции.
```

<a id="sym-441577"></a>

## Electra::FMP4BoxMFHD::~FMP4BoxMFHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4152 · function

```
Electra::FMP4BoxMFHD::~FMP4BoxMFHD()
```

AST · строки 4152–4154

```
4153 Пустое тело функции.
```

<a id="sym-441578"></a>

## Electra::FMP4BoxMFHD::FMP4BoxMFHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4157 · prototype

```
Electra::FMP4BoxMFHD::FMP4BoxMFHD()
```

Явное объявление · строки 4157–4157

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441579"></a>

## Electra::FMP4BoxMFHD::FMP4BoxMFHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4158 · prototype

```
Electra::FMP4BoxMFHD::FMP4BoxMFHD(const FMP4BoxMFHD &)
```

Явное объявление · строки 4158–4158

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441580"></a>

## Electra::FMP4BoxMFHD::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4161 · function

```
UEMediaError Electra::FMP4BoxMFHD::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4161–4167

```
4163 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4164 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
4165 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SequenceNumber))
4166 Возвращает Error
```

<a id="sym-441581"></a>

## Electra::FMP4BoxTFHD::FMP4BoxTFHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4180 · function

```
Electra::FMP4BoxTFHD::FMP4BoxTFHD(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4180–4184

```
4181 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , BaseDataOffset(0), TrackID(0), SampleDescriptionIndex(0), DefaultSampleDuration(0), DefaultSampleSize(0), DefaultSampleFlags(0)
4183 Пустое тело функции.
```

<a id="sym-441582"></a>

## Electra::FMP4BoxTFHD::~FMP4BoxTFHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4186 · function

```
Electra::FMP4BoxTFHD::~FMP4BoxTFHD()
```

AST · строки 4186–4188

```
4187 Пустое тело функции.
```

<a id="sym-441583"></a>

## Electra::FMP4BoxTFHD::GetTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4190 · function

```
uint32 Electra::FMP4BoxTFHD::GetTrackID() const
```

AST · строки 4190–4193

```
4192 Возвращает TrackID
```

<a id="sym-441584"></a>

## Electra::FMP4BoxTFHD::HasBaseDataOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4195 · function

```
bool Electra::FMP4BoxTFHD::HasBaseDataOffset() const
```

AST · строки 4195–4198

```
4197 Возвращает (Flags & 0x000001) != 0
```

<a id="sym-441585"></a>

## Electra::FMP4BoxTFHD::GetBaseDataOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4199 · function

```
uint64 Electra::FMP4BoxTFHD::GetBaseDataOffset() const
```

AST · строки 4199–4202

```
4201 Возвращает BaseDataOffset
```

<a id="sym-441586"></a>

## Electra::FMP4BoxTFHD::HasSampleDescriptionIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4204 · function

```
bool Electra::FMP4BoxTFHD::HasSampleDescriptionIndex() const
```

AST · строки 4204–4207

```
4206 Возвращает (Flags & 0x000002) != 0
```

<a id="sym-441587"></a>

## Electra::FMP4BoxTFHD::GetSampleDescriptionIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4208 · function

```
uint32 Electra::FMP4BoxTFHD::GetSampleDescriptionIndex() const
```

AST · строки 4208–4211

```
4210 Возвращает SampleDescriptionIndex
```

<a id="sym-441588"></a>

## Electra::FMP4BoxTFHD::HasDefaultSampleDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4213 · function

```
bool Electra::FMP4BoxTFHD::HasDefaultSampleDuration() const
```

AST · строки 4213–4216

```
4215 Возвращает (Flags & 0x000008) != 0
```

<a id="sym-441589"></a>

## Electra::FMP4BoxTFHD::GetDefaultSampleDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4217 · function

```
uint32 Electra::FMP4BoxTFHD::GetDefaultSampleDuration() const
```

AST · строки 4217–4220

```
4219 Возвращает DefaultSampleDuration
```

<a id="sym-441590"></a>

## Electra::FMP4BoxTFHD::HasDefaultSampleSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4222 · function

```
bool Electra::FMP4BoxTFHD::HasDefaultSampleSize() const
```

AST · строки 4222–4225

```
4224 Возвращает (Flags & 0x000010) != 0
```

<a id="sym-441591"></a>

## Electra::FMP4BoxTFHD::GetDefaultSampleSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4226 · function

```
uint32 Electra::FMP4BoxTFHD::GetDefaultSampleSize() const
```

AST · строки 4226–4229

```
4228 Возвращает DefaultSampleSize
```

<a id="sym-441592"></a>

## Electra::FMP4BoxTFHD::HasDefaultSampleFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4231 · function

```
bool Electra::FMP4BoxTFHD::HasDefaultSampleFlags() const
```

AST · строки 4231–4234

```
4233 Возвращает (Flags & 0x000020) != 0
```

<a id="sym-441593"></a>

## Electra::FMP4BoxTFHD::GetDefaultSampleFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4235 · function

```
uint32 Electra::FMP4BoxTFHD::GetDefaultSampleFlags() const
```

AST · строки 4235–4238

```
4237 Возвращает DefaultSampleFlags
```

<a id="sym-441594"></a>

## Electra::FMP4BoxTFHD::IsDurationEmpty

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4240 · function

```
bool Electra::FMP4BoxTFHD::IsDurationEmpty() const
```

AST · строки 4240–4243

```
4242 Возвращает (Flags & 0x010000) != 0
```

<a id="sym-441595"></a>

## Electra::FMP4BoxTFHD::IsMoofDefaultBase

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4245 · function

```
bool Electra::FMP4BoxTFHD::IsMoofDefaultBase() const
```

AST · строки 4245–4248

```
4247 Возвращает (Flags & 0x020000) != 0
```

<a id="sym-441596"></a>

## Electra::FMP4BoxTFHD::FMP4BoxTFHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4251 · prototype

```
Electra::FMP4BoxTFHD::FMP4BoxTFHD()
```

Явное объявление · строки 4251–4251

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441597"></a>

## Electra::FMP4BoxTFHD::FMP4BoxTFHD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4252 · prototype

```
Electra::FMP4BoxTFHD::FMP4BoxTFHD(const FMP4BoxTFHD &)
```

Явное объявление · строки 4252–4252

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441598"></a>

## Electra::FMP4BoxTFHD::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4255 · function

```
UEMediaError Electra::FMP4BoxTFHD::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4255–4281

```
4257 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4258 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
4259 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(TrackID))
4260 Если ((Flags & 1) != 0)
4262   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(BaseDataOffset))
4264 Если ((Flags & 2) != 0)
4266   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SampleDescriptionIndex))
4268 Если ((Flags & 8) != 0)
4270   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DefaultSampleDuration))
4272 Если ((Flags & 16) != 0)
4274   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DefaultSampleSize))
4276 Если ((Flags & 32) != 0)
4278   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DefaultSampleFlags))
4280 Возвращает Error
```

<a id="sym-441599"></a>

## Electra::FMP4BoxTFDT::FMP4BoxTFDT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4299 · function

```
Electra::FMP4BoxTFDT::FMP4BoxTFDT(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4299–4303

```
4300 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , BaseMediaDecodeTime(0)
4302 Пустое тело функции.
```

<a id="sym-441600"></a>

## Electra::FMP4BoxTFDT::~FMP4BoxTFDT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4305 · function

```
Electra::FMP4BoxTFDT::~FMP4BoxTFDT()
```

AST · строки 4305–4307

```
4306 Пустое тело функции.
```

<a id="sym-441601"></a>

## Electra::FMP4BoxTFDT::GetBaseMediaDecodeTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4309 · function

```
uint64 Electra::FMP4BoxTFDT::GetBaseMediaDecodeTime() const
```

AST · строки 4309–4312

```
4311 Возвращает BaseMediaDecodeTime
```

<a id="sym-441602"></a>

## Electra::FMP4BoxTFDT::FMP4BoxTFDT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4315 · prototype

```
Electra::FMP4BoxTFDT::FMP4BoxTFDT()
```

Явное объявление · строки 4315–4315

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441603"></a>

## Electra::FMP4BoxTFDT::FMP4BoxTFDT

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4316 · prototype

```
Electra::FMP4BoxTFDT::FMP4BoxTFDT(const FMP4BoxTFDT &)
```

Явное объявление · строки 4316–4316

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441604"></a>

## Electra::FMP4BoxTFDT::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4319 · function

```
UEMediaError Electra::FMP4BoxTFDT::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4319–4334

```
4321 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4322 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
4323 Если (Version == 1)
4325   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(BaseMediaDecodeTime))
4327 Иначе
4329   Объявляет — uint32 Value32 = 0;
4330   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
4331   Записывает в BaseMediaDecodeTime значение Value32
4333 Возвращает Error
```

<a id="sym-441605"></a>

## Electra::FMP4BoxTRUN::FMP4BoxTRUN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4347 · function

```
Electra::FMP4BoxTRUN::FMP4BoxTRUN(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4347–4351

```
4348 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , SampleCount(0), DataOffset(0), FirstSampleFlags(0)
4350 Пустое тело функции.
```

<a id="sym-441606"></a>

## Electra::FMP4BoxTRUN::~FMP4BoxTRUN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4353 · function

```
Electra::FMP4BoxTRUN::~FMP4BoxTRUN()
```

AST · строки 4353–4355

```
4354 Пустое тело функции.
```

<a id="sym-441607"></a>

## Electra::FMP4BoxTRUN::GetNumberOfSamples

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4357 · function

```
uint32 Electra::FMP4BoxTRUN::GetNumberOfSamples() const
```

AST · строки 4357–4360

```
4359 Возвращает SampleCount
```

<a id="sym-441608"></a>

## Electra::FMP4BoxTRUN::HasSampleOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4362 · function

```
bool Electra::FMP4BoxTRUN::HasSampleOffset() const
```

AST · строки 4362–4365

```
4364 Возвращает (Flags & 0x000001) != 0
```

<a id="sym-441609"></a>

## Electra::FMP4BoxTRUN::GetSampleOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4366 · function

```
int32 Electra::FMP4BoxTRUN::GetSampleOffset() const
```

AST · строки 4366–4369

```
4368 Возвращает DataOffset
```

<a id="sym-441610"></a>

## Electra::FMP4BoxTRUN::HasFirstSampleFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4371 · function

```
bool Electra::FMP4BoxTRUN::HasFirstSampleFlags() const
```

AST · строки 4371–4374

```
4373 Возвращает (Flags & 0x000004) != 0
```

<a id="sym-441611"></a>

## Electra::FMP4BoxTRUN::GetFirstSampleFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4375 · function

```
uint32 Electra::FMP4BoxTRUN::GetFirstSampleFlags() const
```

AST · строки 4375–4378

```
4377 Возвращает FirstSampleFlags
```

<a id="sym-441612"></a>

## Electra::FMP4BoxTRUN::HasSampleDurations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4380 · function

```
bool Electra::FMP4BoxTRUN::HasSampleDurations() const
```

AST · строки 4380–4383

```
4382 Возвращает (Flags & 0x000100) != 0
```

<a id="sym-441613"></a>

## Electra::FMP4BoxTRUN::GetSampleDurations

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4384 · function

```
const TArray<uint32> & Electra::FMP4BoxTRUN::GetSampleDurations() const
```

Границы Ctags · строки 4384–4387

```
4386 Возвращает SampleDurations
```

<a id="sym-441614"></a>

## Electra::FMP4BoxTRUN::HasSampleSizes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4389 · function

```
bool Electra::FMP4BoxTRUN::HasSampleSizes() const
```

AST · строки 4389–4392

```
4391 Возвращает (Flags & 0x000200) != 0
```

<a id="sym-441615"></a>

## Electra::FMP4BoxTRUN::GetSampleSizes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4393 · function

```
const TArray<uint32> & Electra::FMP4BoxTRUN::GetSampleSizes() const
```

Границы Ctags · строки 4393–4396

```
4395 Возвращает SampleSizes
```

<a id="sym-441616"></a>

## Electra::FMP4BoxTRUN::HasSampleFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4398 · function

```
bool Electra::FMP4BoxTRUN::HasSampleFlags() const
```

AST · строки 4398–4401

```
4400 Возвращает (Flags & 0x000400) != 0
```

<a id="sym-441617"></a>

## Electra::FMP4BoxTRUN::GetSampleFlags

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4402 · function

```
const TArray<uint32> & Electra::FMP4BoxTRUN::GetSampleFlags() const
```

Границы Ctags · строки 4402–4405

```
4404 Возвращает SampleFlags
```

<a id="sym-441618"></a>

## Electra::FMP4BoxTRUN::HasSampleCompositionTimeOffsets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4407 · function

```
bool Electra::FMP4BoxTRUN::HasSampleCompositionTimeOffsets() const
```

AST · строки 4407–4410

```
4409 Возвращает (Flags & 0x000800) != 0
```

<a id="sym-441619"></a>

## Electra::FMP4BoxTRUN::GetSampleCompositionTimeOffsets

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4411 · function

```
const TArray<int32> & Electra::FMP4BoxTRUN::GetSampleCompositionTimeOffsets() const
```

Границы Ctags · строки 4411–4414

```
4413 Возвращает SampleCompositionTimeOffsets
```

<a id="sym-441620"></a>

## Electra::FMP4BoxTRUN::FMP4BoxTRUN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4417 · prototype

```
Electra::FMP4BoxTRUN::FMP4BoxTRUN()
```

Явное объявление · строки 4417–4417

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441621"></a>

## Electra::FMP4BoxTRUN::FMP4BoxTRUN

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4418 · prototype

```
Electra::FMP4BoxTRUN::FMP4BoxTRUN(const FMP4BoxTRUN &)
```

Явное объявление · строки 4418–4418

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441622"></a>

## Electra::FMP4BoxTRUN::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4421 · function

```
UEMediaError Electra::FMP4BoxTRUN::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4421–4492

```
4423 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4424 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
4425 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SampleCount))
4426 Если ((Flags & 1) != 0)
4428   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DataOffset))
4430 Если ((Flags & 4) != 0)
4432   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(FirstSampleFlags))
4434 Если (SampleCount)
4436   Если (Flags & 0x100)
4438     Вызывает SampleDurations.SetNumUninitialized(SampleCount)
4440   Если (Flags & 0x200)
4442     Вызывает SampleSizes.SetNumUninitialized(SampleCount)
4444   Если (Flags & 0x400)
4446     Вызывает SampleFlags.SetNumUninitialized(SampleCount)
4448   Если (Flags & 0x800)
4450     Вызывает SampleCompositionTimeOffsets.SetNumUninitialized(SampleCount)
4453   Цикл — for(uint32 i = 0; i < SampleCount; ++i)
4455     Если (Flags & 0x100)
4457       Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SampleDurations[i]))
4459     Если (Flags & 0x200)
4461       Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SampleSizes[i]))
4463     Если (Flags & 0x400)
4465       Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SampleFlags[i]))
4467     Если (Flags & 0x800)
4469       Если (Version == 0)
4471         Объявляет — uint32 Value32 = 0;
4472         Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
4477         Если (Value32 > 0x7fffffffU)
4479           Вызывает UE_LOGF(LogElectraMP4Parser, Error, "WARNING: ElectraPlayer/FMP4BoxTRUN::ReadAndParseAttributes(): Version 0 time value cannot be represented as a signed value")
4480           Возвращает UEMEDIA_ERROR_FORMAT_ERROR
4482         Записывает в SampleCompositionTimeOffsets[i] значение (int32)Value32
4484       Иначе
4486         Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SampleCompositionTimeOffsets[i]))
4491 Возвращает Error
```

<a id="sym-441623"></a>

## Electra::FMP4BoxPSSH::FMP4BoxPSSH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4513 · function

```
Electra::FMP4BoxPSSH::FMP4BoxPSSH(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4513–4516

```
4514 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
4515 Пустое тело функции.
```

<a id="sym-441624"></a>

## Electra::FMP4BoxPSSH::~FMP4BoxPSSH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4518 · function

```
Electra::FMP4BoxPSSH::~FMP4BoxPSSH()
```

AST · строки 4518–4520

```
4519 Пустое тело функции.
```

<a id="sym-441625"></a>

## Electra::FMP4BoxPSSH::GetBoxData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4522 · function

```
const TArray<uint8> & Electra::FMP4BoxPSSH::GetBoxData() const
```

Границы Ctags · строки 4522–4525

```
4524 Возвращает BoxData
```

<a id="sym-441626"></a>

## Electra::FMP4BoxPSSH::GetSystemID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4526 · function

```
const TArray<uint8> & Electra::FMP4BoxPSSH::GetSystemID() const
```

Границы Ctags · строки 4526–4529

```
4528 Возвращает SystemID
```

<a id="sym-441627"></a>

## Electra::FMP4BoxPSSH::GetKIDs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4530 · function

```
const TArray<TArray<uint8>> & Electra::FMP4BoxPSSH::GetKIDs() const
```

Границы Ctags · строки 4530–4533

```
4532 Возвращает KIDs
```

<a id="sym-441628"></a>

## Electra::FMP4BoxPSSH::GetData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4534 · function

```
const TArray<uint8> & Electra::FMP4BoxPSSH::GetData() const
```

Границы Ctags · строки 4534–4537

```
4536 Возвращает Data
```

<a id="sym-441629"></a>

## Electra::FMP4BoxPSSH::FMP4BoxPSSH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4539 · prototype

```
Electra::FMP4BoxPSSH::FMP4BoxPSSH()
```

Явное объявление · строки 4539–4539

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441630"></a>

## Electra::FMP4BoxPSSH::FMP4BoxPSSH

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4540 · prototype

```
Electra::FMP4BoxPSSH::FMP4BoxPSSH(const FMP4BoxPSSH &)
```

Явное объявление · строки 4540–4540

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441631"></a>

## Electra::FMP4BoxPSSH::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4543 · function

```
UEMediaError Electra::FMP4BoxPSSH::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4543–4583

```
4545 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4549 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
4550 Вызывает BoxData.AddUninitialized(8 + BytesRemaining)
4551 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(BoxData.GetData() + 8, BytesRemaining))
4552 Объявляет — uint32* RawBox = (uint32*)BoxData.GetData();
4553 Записывает в RawBox[0] значение Utils::ValueToBigEndian((uint32)(BytesRemaining+8))
4554 Записывает в RawBox[1] значение Utils::ValueToBigEndian(kBox_pssh)
4556 Объявляет — FDataBufferReader BufferReader(BoxData);
4557 Объявляет — FMP4BoxReader Reader(&BufferReader, nullptr);
4558 Вызывает Reader.ReadBytes(nullptr, 8)
4560 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(Reader))
4562 Вызывает SystemID.AddUninitialized(16)
4563 Вызывает RETURN_IF_ERROR(Reader.ReadBytes(SystemID.GetData(), 16))
4564 Если (Version > 0)
4566   Объявляет — uint32 KID_count = 0;
4567   Вызывает RETURN_IF_ERROR(Reader.Read(KID_count))
4568   Цикл — for(uint32 i=0; i<KID_count; ++i)
4570     Объявляет — TArray<uint8>& kid = KIDs.AddDefaulted_GetRef();
4571     Вызывает kid.AddUninitialized(16)
4572     Вызывает RETURN_IF_ERROR(Reader.ReadBytes(kid.GetData(), 16))
4575 Объявляет — uint32 DataSize = 0;
4576 Вызывает RETURN_IF_ERROR(Reader.Read(DataSize))
4577 Если (DataSize)
4579   Вызывает Data.AddUninitialized(DataSize)
4580   Вызывает RETURN_IF_ERROR(Reader.ReadBytes(Data.GetData(), DataSize))
4582 Возвращает Error
```

<a id="sym-441632"></a>

## Electra::FMP4BoxSINF::FMP4BoxSINF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4598 · function

```
Electra::FMP4BoxSINF::FMP4BoxSINF(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4598–4601

```
4599 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
4600 Пустое тело функции.
```

<a id="sym-441633"></a>

## Electra::FMP4BoxSINF::~FMP4BoxSINF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4603 · function

```
Electra::FMP4BoxSINF::~FMP4BoxSINF()
```

AST · строки 4603–4605

```
4604 Пустое тело функции.
```

<a id="sym-441634"></a>

## Electra::FMP4BoxSINF::FMP4BoxSINF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4608 · prototype

```
Electra::FMP4BoxSINF::FMP4BoxSINF()
```

Явное объявление · строки 4608–4608

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441635"></a>

## Electra::FMP4BoxSINF::FMP4BoxSINF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4609 · prototype

```
Electra::FMP4BoxSINF::FMP4BoxSINF(const FMP4BoxSINF &)
```

Явное объявление · строки 4609–4609

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441636"></a>

## Electra::FMP4BoxSINF::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4612 · function

```
UEMediaError Electra::FMP4BoxSINF::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4612–4620

```
4616 Записывает в bIsLeafBox значение false
4617 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4618 Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(this))
4619 Возвращает Error
```

<a id="sym-441637"></a>

## Electra::FMP4BoxFRMA::FMP4BoxFRMA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4630 · function

```
Electra::FMP4BoxFRMA::FMP4BoxFRMA(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4630–4634

```
4631 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , DataFormat(0)
4633 Пустое тело функции.
```

<a id="sym-441638"></a>

## Electra::FMP4BoxFRMA::~FMP4BoxFRMA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4636 · function

```
Electra::FMP4BoxFRMA::~FMP4BoxFRMA()
```

AST · строки 4636–4638

```
4637 Пустое тело функции.
```

<a id="sym-441639"></a>

## Electra::FMP4BoxFRMA::GetDataFormat

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4640 · function

```
uint32 Electra::FMP4BoxFRMA::GetDataFormat() const
```

AST · строки 4640–4643

```
4642 Возвращает DataFormat
```

<a id="sym-441640"></a>

## Electra::FMP4BoxFRMA::FMP4BoxFRMA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4646 · prototype

```
Electra::FMP4BoxFRMA::FMP4BoxFRMA()
```

Явное объявление · строки 4646–4646

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441641"></a>

## Electra::FMP4BoxFRMA::FMP4BoxFRMA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4647 · prototype

```
Electra::FMP4BoxFRMA::FMP4BoxFRMA(const FMP4BoxFRMA &)
```

Явное объявление · строки 4647–4647

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441642"></a>

## Electra::FMP4BoxFRMA::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4650 · function

```
UEMediaError Electra::FMP4BoxFRMA::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4650–4655

```
4652 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4653 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DataFormat))
4654 Возвращает Error
```

<a id="sym-441643"></a>

## Electra::FMP4BoxSCHM::FMP4BoxSCHM

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4668 · function

```
Electra::FMP4BoxSCHM::FMP4BoxSCHM(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4668–4672

```
4669 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , SchemeType(0), SchemeVersion(0)
4671 Пустое тело функции.
```

<a id="sym-441644"></a>

## Electra::FMP4BoxSCHM::~FMP4BoxSCHM

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4674 · function

```
Electra::FMP4BoxSCHM::~FMP4BoxSCHM()
```

AST · строки 4674–4676

```
4675 Пустое тело функции.
```

<a id="sym-441645"></a>

## Electra::FMP4BoxSCHM::GetSchemeType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4678 · function

```
uint32 Electra::FMP4BoxSCHM::GetSchemeType() const
```

AST · строки 4678–4681

```
4680 Возвращает SchemeType
```

<a id="sym-441646"></a>

## Electra::FMP4BoxSCHM::FMP4BoxSCHM

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4684 · prototype

```
Electra::FMP4BoxSCHM::FMP4BoxSCHM()
```

Явное объявление · строки 4684–4684

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441647"></a>

## Electra::FMP4BoxSCHM::FMP4BoxSCHM

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4685 · prototype

```
Electra::FMP4BoxSCHM::FMP4BoxSCHM(const FMP4BoxSCHM &)
```

Явное объявление · строки 4685–4685

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441648"></a>

## Electra::FMP4BoxSCHM::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4688 · function

```
UEMediaError Electra::FMP4BoxSCHM::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4688–4704

```
4690 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4691 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
4693 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SchemeType))
4694 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SchemeVersion))
4695 Если ((Flags & 1) != 0)
4697   Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
4698   Если (BytesRemaining)
4700     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadString(SchemeURI, BytesRemaining))
4703 Возвращает Error
```

<a id="sym-441649"></a>

## Electra::FMP4BoxTENC::FMP4BoxTENC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4719 · function

```
Electra::FMP4BoxTENC::FMP4BoxTENC(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4719–4723

```
4720 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , DefaultCryptByteBlock(0), DefaultSkipByteBlock(0), DefaultIsProtected(0), DefaultPerSampleIVSize(0)
4722 Пустое тело функции.
```

<a id="sym-441650"></a>

## Electra::FMP4BoxTENC::~FMP4BoxTENC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4725 · function

```
Electra::FMP4BoxTENC::~FMP4BoxTENC()
```

AST · строки 4725–4727

```
4726 Пустое тело функции.
```

<a id="sym-441651"></a>

## Electra::FMP4BoxTENC::HasDefaultCryptBlockValues

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4729 · function

```
bool Electra::FMP4BoxTENC::HasDefaultCryptBlockValues() const
```

Результат определяет оператор != для левого операнда Version и правого операнда 0.

AST · строки 4729–4732

```
4731 Возвращает Version != 0
```

<a id="sym-441652"></a>

## Electra::FMP4BoxTENC::GetDefaultCryptByteBlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4733 · function

```
uint8 Electra::FMP4BoxTENC::GetDefaultCryptByteBlock() const
```

AST · строки 4733–4736

```
4735 Возвращает DefaultCryptByteBlock
```

<a id="sym-441653"></a>

## Electra::FMP4BoxTENC::GetDefaultSkipByteBlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4737 · function

```
uint8 Electra::FMP4BoxTENC::GetDefaultSkipByteBlock() const
```

AST · строки 4737–4740

```
4739 Возвращает DefaultSkipByteBlock
```

<a id="sym-441654"></a>

## Electra::FMP4BoxTENC::GetDefaultIsProtected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4741 · function

```
uint8 Electra::FMP4BoxTENC::GetDefaultIsProtected() const
```

AST · строки 4741–4744

```
4743 Возвращает DefaultIsProtected
```

<a id="sym-441655"></a>

## Electra::FMP4BoxTENC::GetDefaultPerSampleIVSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4745 · function

```
uint8 Electra::FMP4BoxTENC::GetDefaultPerSampleIVSize() const
```

AST · строки 4745–4748

```
4747 Возвращает DefaultPerSampleIVSize
```

<a id="sym-441656"></a>

## Electra::FMP4BoxTENC::GetDefaultKID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4749 · function

```
const TArray<uint8> & Electra::FMP4BoxTENC::GetDefaultKID() const
```

Границы Ctags · строки 4749–4752

```
4751 Возвращает DefaultKID
```

<a id="sym-441657"></a>

## Electra::FMP4BoxTENC::GetDefaultConstantIV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4753 · function

```
const TArray<uint8> & Electra::FMP4BoxTENC::GetDefaultConstantIV() const
```

Границы Ctags · строки 4753–4756

```
4755 Возвращает DefaultConstantIV
```

<a id="sym-441658"></a>

## Electra::FMP4BoxTENC::FMP4BoxTENC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4759 · prototype

```
Electra::FMP4BoxTENC::FMP4BoxTENC()
```

Явное объявление · строки 4759–4759

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441659"></a>

## Electra::FMP4BoxTENC::FMP4BoxTENC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4760 · prototype

```
Electra::FMP4BoxTENC::FMP4BoxTENC(const FMP4BoxTENC &)
```

Явное объявление · строки 4760–4760

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441660"></a>

## Electra::FMP4BoxTENC::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4763 · function

```
UEMediaError Electra::FMP4BoxTENC::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4763–4791

```
4765 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4766 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
4768 Объявляет — uint8 Value8 = 0;
4769 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value8))
4770 Если (Version == 0)
4772   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value8))
4774 Иначе
4776   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value8))
4777   Записывает в DefaultCryptByteBlock значение Value8 >> 4
4778   Записывает в DefaultSkipByteBlock значение Value8 & 0x0f
4780 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DefaultIsProtected))
4781 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DefaultPerSampleIVSize))
4782 Вызывает DefaultKID.AddUninitialized(16)
4783 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(DefaultKID.GetData(), 16))
4784 Если (DefaultIsProtected == 1 && DefaultPerSampleIVSize == 0)
4786   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value8))
4787   Вызывает DefaultConstantIV.AddUninitialized(Value8)
4788   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(DefaultConstantIV.GetData(), Value8))
4790 Возвращает Error
```

<a id="sym-441661"></a>

## Electra::FMP4BoxSAIZ::FMP4BoxSAIZ

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4809 · function

```
Electra::FMP4BoxSAIZ::FMP4BoxSAIZ(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4809–4813

```
4810 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , AuxInfoType(0), AuxInfoTypeParameter(0), DefaultSampleInfoSize(0)
4812 Пустое тело функции.
```

<a id="sym-441662"></a>

## Electra::FMP4BoxSAIZ::~FMP4BoxSAIZ

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4815 · function

```
Electra::FMP4BoxSAIZ::~FMP4BoxSAIZ()
```

AST · строки 4815–4817

```
4816 Пустое тело функции.
```

<a id="sym-441663"></a>

## Electra::FMP4BoxSAIZ::FMP4BoxSAIZ

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4820 · prototype

```
Electra::FMP4BoxSAIZ::FMP4BoxSAIZ()
```

Явное объявление · строки 4820–4820

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441664"></a>

## Electra::FMP4BoxSAIZ::FMP4BoxSAIZ

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4821 · prototype

```
Electra::FMP4BoxSAIZ::FMP4BoxSAIZ(const FMP4BoxSAIZ &)
```

Явное объявление · строки 4821–4821

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441665"></a>

## Electra::FMP4BoxSAIZ::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4824 · function

```
UEMediaError Electra::FMP4BoxSAIZ::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4824–4844

```
4826 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4827 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
4829 Если ((Flags & 1) != 0)
4831   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(AuxInfoType))
4832   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(AuxInfoTypeParameter))
4835 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DefaultSampleInfoSize))
4836 Объявляет — uint32 SampleCount = 0;
4837 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SampleCount))
4838 Если (DefaultSampleInfoSize == 0 && SampleCount != 0)
4840   Вызывает SampleInfoSize.AddUninitialized(SampleCount)
4841   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(SampleInfoSize.GetData(), SampleCount))
4843 Возвращает Error
```

<a id="sym-441666"></a>

## Electra::FMP4BoxSAIO::FMP4BoxSAIO

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4860 · function

```
Electra::FMP4BoxSAIO::FMP4BoxSAIO(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4860–4864

```
4861 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , AuxInfoType(0), AuxInfoTypeParameter(0), DefaultSampleInfoSize(0)
4863 Пустое тело функции.
```

<a id="sym-441667"></a>

## Electra::FMP4BoxSAIO::~FMP4BoxSAIO

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4866 · function

```
Electra::FMP4BoxSAIO::~FMP4BoxSAIO()
```

AST · строки 4866–4868

```
4867 Пустое тело функции.
```

<a id="sym-441668"></a>

## Electra::FMP4BoxSAIO::FMP4BoxSAIO

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4871 · prototype

```
Electra::FMP4BoxSAIO::FMP4BoxSAIO()
```

Явное объявление · строки 4871–4871

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441669"></a>

## Electra::FMP4BoxSAIO::FMP4BoxSAIO

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4872 · prototype

```
Electra::FMP4BoxSAIO::FMP4BoxSAIO(const FMP4BoxSAIO &)
```

Явное объявление · строки 4872–4872

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441670"></a>

## Electra::FMP4BoxSAIO::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4875 · function

```
UEMediaError Electra::FMP4BoxSAIO::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4875–4911

```
4877 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4878 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
4880 Если ((Flags & 1) != 0)
4882   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(AuxInfoType))
4883   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(AuxInfoTypeParameter))
4885 Объявляет — uint32 EntryCount = 0;
4886 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(EntryCount))
4887 Если (EntryCount)
4889   Вызывает Offsets.AddUninitialized(EntryCount)
4890   Объявляет — uint64* Offs = Offsets.GetData();
4891   Если (Version == 0)
4893     Объявляет — uint32 Value32 = 0;
4894     Цикл — for(uint32 i=0; i<EntryCount; ++i)
4896       Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value32))
4897       Записывает в *Offs++ значение Value32
4900   Иначе
4902     Объявляет — uint64 Value64 = 0;
4903     Цикл — for(uint32 i=0; i<EntryCount; ++i)
4905       Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Value64))
4906       Записывает в *Offs++ значение Value64
4910 Возвращает Error
```

<a id="sym-441671"></a>

## Electra::FMP4BoxSENC::FMP4BoxSENC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4927 · function

```
Electra::FMP4BoxSENC::FMP4BoxSENC(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 4927–4930

```
4928 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
4929 Пустое тело функции.
```

<a id="sym-441672"></a>

## Electra::FMP4BoxSENC::~FMP4BoxSENC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4932 · function

```
Electra::FMP4BoxSENC::~FMP4BoxSENC()
```

AST · строки 4932–4934

```
4933 Пустое тело функции.
```

<a id="sym-441673"></a>

## Electra::FMP4BoxSENC::GetEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4942 · function

```
const TArray<FEntry> & Electra::FMP4BoxSENC::GetEntries() const
```

Границы Ctags · строки 4942–4945

```
4944 Возвращает Entries
```

<a id="sym-441674"></a>

## Electra::FMP4BoxSENC::Parse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4947 · function

```
UEMediaError Electra::FMP4BoxSENC::Parse(const FMP4BoxTENC * TENCBox,const FMP4BoxSAIZ * SAIZBox,const FMP4BoxSAIO * SAIOBox)
```

AST · строки 4947–4987

```
4949 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4951 Если (!TENCBox)
4953   Возвращает UEMEDIA_ERROR_FORMAT_ERROR
4956 Объявляет — int32 PerSampleIVSize = TENCBox->GetDefaultPerSampleIVSize();
4958 Объявляет — FDataBufferReader BufferReader(BoxData);
4959 Объявляет — FMP4BoxReader Reader(&BufferReader, nullptr);
4961 Если (SampleCount)
4963   Вызывает Entries.Empty()
4964   Вызывает Entries.Reserve(SampleCount)
4965   Цикл — for(uint32 i=0; i<SampleCount; ++i)
4967     Объявляет — FEntry& Entry = Entries.AddDefaulted_GetRef();
4968     Если (PerSampleIVSize)
4970       Вызывает Entry.IV.AddUninitialized(PerSampleIVSize)
4971       Вызывает RETURN_IF_ERROR(Reader.ReadBytes(Entry.IV.GetData(), PerSampleIVSize))
4973     Если ((Flags & 2) != 0)
4975       Объявляет — uint16 SubSampleCount = 0;
4976       Вызывает RETURN_IF_ERROR(Reader.Read(SubSampleCount))
4977       Цикл — for(int32 j=0; j<SubSampleCount; ++j)
4979         Объявляет — ElectraCDM::FMediaCDMSampleInfo::FSubSample& SubSample = Entry.SubSamples.AddDefaulted_GetRef();
4980         Вызывает RETURN_IF_ERROR(Reader.Read(SubSample.NumClearBytes))
4981         Вызывает RETURN_IF_ERROR(Reader.Read(SubSample.NumEncryptedBytes))
4986 Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-441675"></a>

## Electra::FMP4BoxSENC::FMP4BoxSENC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4990 · prototype

```
Electra::FMP4BoxSENC::FMP4BoxSENC()
```

Явное объявление · строки 4990–4990

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441676"></a>

## Electra::FMP4BoxSENC::FMP4BoxSENC

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4991 · prototype

```
Electra::FMP4BoxSENC::FMP4BoxSENC(const FMP4BoxSENC &)
```

Явное объявление · строки 4991–4991

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441677"></a>

## Electra::FMP4BoxSENC::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 4994 · function

```
UEMediaError Electra::FMP4BoxSENC::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 4994–5016

```
4996 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
4997 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
5000 Если ((Flags & 1) != 0)
5002   Возвращает UEMEDIA_ERROR_FORMAT_ERROR
5005 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(SampleCount))
5009 Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
5010 Если (BytesRemaining)
5012   Вызывает BoxData.AddUninitialized(BytesRemaining)
5013   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(BoxData.GetData(), BytesRemaining))
5015 Возвращает Error
```

<a id="sym-441678"></a>

## Electra::FMP4BoxSBGP::FMP4BoxSBGP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5031 · function

```
Electra::FMP4BoxSBGP::FMP4BoxSBGP(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 5031–5035

```
5032 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , GroupingType(0), GroupingTypeParameter(0)
5034 Пустое тело функции.
```

<a id="sym-441679"></a>

## Electra::FMP4BoxSBGP::~FMP4BoxSBGP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5037 · function

```
Electra::FMP4BoxSBGP::~FMP4BoxSBGP()
```

AST · строки 5037–5039

```
5038 Пустое тело функции.
```

<a id="sym-441680"></a>

## Electra::FMP4BoxSBGP::GetGroupingType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5047 · function

```
uint32 Electra::FMP4BoxSBGP::GetGroupingType() const
```

AST · строки 5047–5048

```
5048 Возвращает GroupingType
```

<a id="sym-441681"></a>

## Electra::FMP4BoxSBGP::GetGroupingTypeParameter

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5050 · function

```
uint32 Electra::FMP4BoxSBGP::GetGroupingTypeParameter() const
```

AST · строки 5050–5051

```
5051 Возвращает GroupingTypeParameter
```

<a id="sym-441682"></a>

## Electra::FMP4BoxSBGP::GetNumberOfEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5053 · function

```
int32 Electra::FMP4BoxSBGP::GetNumberOfEntries() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5053–5054

```
5054 Возвращает Entries.Num()
```

<a id="sym-441683"></a>

## Electra::FMP4BoxSBGP::GetEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5056 · function

```
const FEntry & Electra::FMP4BoxSBGP::GetEntry(int32 Index) const
```

Возвращает результат индексирования Entries значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

Границы Ctags · строки 5056–5057

```
5057 Возвращает Entries[Index]
```

<a id="sym-441684"></a>

## Electra::FMP4BoxSBGP::FMP4BoxSBGP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5060 · prototype

```
Electra::FMP4BoxSBGP::FMP4BoxSBGP()
```

Явное объявление · строки 5060–5060

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441685"></a>

## Electra::FMP4BoxSBGP::FMP4BoxSBGP

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5061 · prototype

```
Electra::FMP4BoxSBGP::FMP4BoxSBGP(const FMP4BoxSBGP &)
```

Явное объявление · строки 5061–5061

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441686"></a>

## Electra::FMP4BoxSBGP::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5064 · function

```
UEMediaError Electra::FMP4BoxSBGP::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 5064–5083

```
5066 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
5067 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
5069 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(GroupingType))
5070 Если (Version == 1)
5072   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(GroupingTypeParameter))
5074 Объявляет — uint32 EntryCount = 0;
5075 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(EntryCount))
5076 Цикл — for(uint32 i=0; i<EntryCount; ++i)
5078   Объявляет — FEntry& Entry = Entries.AddDefaulted_GetRef();
5079   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Entry.SampleCount))
5080   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(Entry.GroupDescriptionIndex))
5082 Возвращает Error
```

<a id="sym-441687"></a>

## Electra::FCencSampleEncryptionInformationGroupEntry::GetCryptByteBlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5106 · function

```
uint8 Electra::FCencSampleEncryptionInformationGroupEntry::GetCryptByteBlock() const
```

AST · строки 5106–5106

```
5106 Возвращает Data[1] >> 4
```

<a id="sym-441688"></a>

## Electra::FCencSampleEncryptionInformationGroupEntry::GetSkipByteBlock

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5107 · function

```
uint8 Electra::FCencSampleEncryptionInformationGroupEntry::GetSkipByteBlock() const
```

AST · строки 5107–5107

```
5107 Возвращает Data[1] & 0x0f
```

<a id="sym-441689"></a>

## Electra::FCencSampleEncryptionInformationGroupEntry::GetIsProtected

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5108 · function

```
uint8 Electra::FCencSampleEncryptionInformationGroupEntry::GetIsProtected() const
```

Возвращает результат индексирования Data значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

AST · строки 5108–5108

```
5108 Возвращает Data[2]
```

<a id="sym-441690"></a>

## Electra::FCencSampleEncryptionInformationGroupEntry::GetPerSampleIVSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5109 · function

```
uint8 Electra::FCencSampleEncryptionInformationGroupEntry::GetPerSampleIVSize() const
```

Возвращает результат индексирования Data значением 3. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

AST · строки 5109–5109

```
5109 Возвращает Data[3]
```

<a id="sym-441691"></a>

## Electra::FCencSampleEncryptionInformationGroupEntry::GetKID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5110 · function

```
TArray<uint8> Electra::FCencSampleEncryptionInformationGroupEntry::GetKID() const
```

AST · строки 5110–5110

```
5110 Возвращает TArray<uint8>(Data.GetData() + 4, 16)
```

<a id="sym-441692"></a>

## Electra::FCencSampleEncryptionInformationGroupEntry::GetConstantIVSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5111 · function

```
uint8 Electra::FCencSampleEncryptionInformationGroupEntry::GetConstantIVSize() const
```

AST · строки 5111–5111

```
5111 Возвращает GetIsProtected() && GetPerSampleIVSize() == 0 ? Data[20] : 0
```

<a id="sym-441693"></a>

## Electra::FCencSampleEncryptionInformationGroupEntry::GetConstantIV

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5112 · function

```
TArray<uint8> Electra::FCencSampleEncryptionInformationGroupEntry::GetConstantIV() const
```

AST · строки 5112–5112

```
5112 Объявляет — uint8 civSize = GetConstantIVSize();
5112 Возвращает civSize == 0 ? TArray<uint8>() : TArray<uint8>(Data.GetData() + 21, civSize)
```

<a id="sym-441694"></a>

## Electra::FMP4BoxSGPD::FMP4BoxSGPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5121 · function

```
Electra::FMP4BoxSGPD::FMP4BoxSGPD(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 5121–5125

```
5122 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox) , GroupingType(0), DefaultLength(0), DefaultSampleDescriptionIndex(0)
5124 Пустое тело функции.
```

<a id="sym-441695"></a>

## Electra::FMP4BoxSGPD::~FMP4BoxSGPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5127 · function

```
Electra::FMP4BoxSGPD::~FMP4BoxSGPD()
```

AST · строки 5127–5129

```
5128 Пустое тело функции.
```

<a id="sym-441696"></a>

## Electra::FMP4BoxSGPD::GetGroupingType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5131 · function

```
uint32 Electra::FMP4BoxSGPD::GetGroupingType() const
```

AST · строки 5131–5132

```
5132 Возвращает GroupingType
```

<a id="sym-441697"></a>

## Electra::FMP4BoxSGPD::GetDefaultSampleDescriptionIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5134 · function

```
uint32 Electra::FMP4BoxSGPD::GetDefaultSampleDescriptionIndex() const
```

AST · строки 5134–5135

```
5135 Возвращает DefaultSampleDescriptionIndex
```

<a id="sym-441698"></a>

## Electra::FMP4BoxSGPD::GetNumberOfEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5137 · function

```
int32 Electra::FMP4BoxSGPD::GetNumberOfEntries() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5137–5138

```
5138 Возвращает Entries.Num()
```

<a id="sym-441699"></a>

## Electra::FMP4BoxSGPD::GetEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5140 · function

```
const FSampleGroupDescriptionEntry & Electra::FMP4BoxSGPD::GetEntry(int32 Index) const
```

Возвращает результат индексирования Entries значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Entries.

Границы Ctags · строки 5140–5141

```
5141 Возвращает Entries[Index]
```

<a id="sym-441700"></a>

## Electra::FMP4BoxSGPD::FMP4BoxSGPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5144 · prototype

```
Electra::FMP4BoxSGPD::FMP4BoxSGPD()
```

Явное объявление · строки 5144–5144

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441701"></a>

## Electra::FMP4BoxSGPD::FMP4BoxSGPD

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5145 · prototype

```
Electra::FMP4BoxSGPD::FMP4BoxSGPD(const FMP4BoxSGPD &)
```

Явное объявление · строки 5145–5145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441702"></a>

## Electra::FMP4BoxSGPD::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5148 · function

```
UEMediaError Electra::FMP4BoxSGPD::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 5148–5201

```
5150 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
5151 Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
5163 Если (Version == 0)
5166   Объявляет — uint32 BytesRemaining = BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset);
5167   Если (BytesRemaining)
5169     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(nullptr, BytesRemaining))
5171   Возвращает Error
5174 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(GroupingType))
5176 Если (Version >= 1)
5178   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DefaultLength))
5180 Если (Version >= 2)
5182   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(DefaultSampleDescriptionIndex))
5185 Объявляет — uint32 EntryCount = 0;
5186 Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(EntryCount))
5187 Цикл — for(uint32 i=0; i<EntryCount; ++i)
5189   Объявляет — uint32 EntrySize = DefaultLength;
5190   Если (Version == 1 && DefaultLength == 0)
5192     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(EntrySize))
5196   Объявляет — FSampleGroupDescriptionEntry& Entry = Entries.AddDefaulted_GetRef();
5197   Вызывает Entry.Data.AddUninitialized(EntrySize)
5198   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(Entry.Data.GetData(), EntrySize))
5200 Возвращает Error
```

<a id="sym-441703"></a>

## Electra::FMP4BoxTrackReferenceEntry::FMP4BoxTrackReferenceEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5218 · function

```
Electra::FMP4BoxTrackReferenceEntry::FMP4BoxTrackReferenceEntry(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 5218–5221

```
5219 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
5220 Пустое тело функции.
```

<a id="sym-441704"></a>

## Electra::FMP4BoxTrackReferenceEntry::~FMP4BoxTrackReferenceEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5223 · prototype

```
Electra::FMP4BoxTrackReferenceEntry::~FMP4BoxTrackReferenceEntry()
```

Явное объявление · строки 5223–5223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441705"></a>

## Electra::FMP4BoxTrackReferenceEntry::GetTrackIds

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5225 · function

```
const TArray<int32> & Electra::FMP4BoxTrackReferenceEntry::GetTrackIds() const
```

Границы Ctags · строки 5225–5228

```
5227 Возвращает TrackIds
```

<a id="sym-441706"></a>

## Electra::FMP4BoxTrackReferenceEntry::FMP4BoxTrackReferenceEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5231 · prototype

```
Electra::FMP4BoxTrackReferenceEntry::FMP4BoxTrackReferenceEntry()
```

Явное объявление · строки 5231–5231

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441707"></a>

## Electra::FMP4BoxTrackReferenceEntry::FMP4BoxTrackReferenceEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5232 · prototype

```
Electra::FMP4BoxTrackReferenceEntry::FMP4BoxTrackReferenceEntry(const FMP4BoxTrackReferenceEntry &)
```

Явное объявление · строки 5232–5232

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441708"></a>

## Electra::FMP4BoxTrackReferenceEntry::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5235 · function

```
UEMediaError Electra::FMP4BoxTrackReferenceEntry::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 5235–5247

```
5237 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
5238 Объявляет — const int64 NowAt = ParseInfo->Reader()->GetCurrentReadOffset();
5239 Объявляет — const int32 BytesRemaining = static_cast<int32>(BoxSize - (NowAt - StartOffset));
5240 Объявляет — const int32 NumTrackIds = BytesRemaining/sizeof(int32);
5241 Вызывает TrackIds.AddZeroed(NumTrackIds)
5242 Цикл — for(int32 i=0; i<NumTrackIds; ++i)
5244   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->Read(TrackIds[i]))
5246 Возвращает Error
```

<a id="sym-441709"></a>

## Electra::FMP4BoxTREF::FMP4BoxTREF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5261 · function

```
Electra::FMP4BoxTREF::FMP4BoxTREF(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 5261–5264

```
5262 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
5263 Пустое тело функции.
```

<a id="sym-441710"></a>

## Electra::FMP4BoxTREF::~FMP4BoxTREF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5266 · prototype

```
Electra::FMP4BoxTREF::~FMP4BoxTREF()
```

Явное объявление · строки 5266–5266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441711"></a>

## Electra::FMP4BoxTREF::GetTrackIdsForType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5268 · function

```
const TArray<int32> & Electra::FMP4BoxTREF::GetTrackIdsForType(IParserISO14496_12::FBoxType InReferenceType) const
```

Границы Ctags · строки 5268–5279

```
5270 Перебор — for(const FMP4Box* ChildBox : ChildBoxes)
5272   Если (ChildBox->GetType() == InReferenceType)
5274     Возвращает static_cast<const FMP4BoxTrackReferenceEntry*>(ChildBox)->GetTrackIds()
5277 Объявляет — static const TArray<int32> Empty;
5278 Возвращает Empty
```

<a id="sym-441712"></a>

## Electra::FMP4BoxTREF::FMP4BoxTREF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5282 · prototype

```
Electra::FMP4BoxTREF::FMP4BoxTREF()
```

Явное объявление · строки 5282–5282

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441713"></a>

## Electra::FMP4BoxTREF::FMP4BoxTREF

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5283 · prototype

```
Electra::FMP4BoxTREF::FMP4BoxTREF(const FMP4BoxTREF &)
```

Явное объявление · строки 5283–5283

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441714"></a>

## Electra::FMP4BoxTREF::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5286 · function

```
UEMediaError Electra::FMP4BoxTREF::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 5286–5311

```
5288 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
5291 Объявляет — int32 BytesRemaining = static_cast<int32>(BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset));
5292 Цикл с условием — while (BytesRemaining > 0)
5294   Записывает в bIsLeafBox значение false
5296   Объявляет — IParserISO14496_12::FBoxType ChildBoxType;
5297   Объявляет — int64 ChildBoxSize;
5298   Объявляет — uint8 ChildBoxUUID[16];
5300   Объявляет — const int64 BoxStartOffset = ParseInfo->Reader()->GetCurrentReadOffset();
5301   Вызывает RETURN_IF_ERROR(ParseInfo->ReadBoxTypeAndSize(ChildBoxType, ChildBoxSize, ChildBoxUUID))
5302   Объявляет — const int64 BoxDataOffset = ParseInfo->Reader()->GetCurrentReadOffset();
5303   Объявляет — FMP4Box* NextBox = new FMP4BoxTrackReferenceEntry(ChildBoxType, ChildBoxSize, BoxStartOffset, BoxDataOffset, true);
5304   Вызывает AddChildBox(NextBox)
5305   Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(NextBox))
5308   Записывает в BytesRemaining значение static_cast<int32>(BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
5310 Возвращает Error
```

<a id="sym-441715"></a>

## Electra::FMP4BoxUDTA::FMP4BoxUDTA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5320 · function

```
Electra::FMP4BoxUDTA::FMP4BoxUDTA(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 5320–5323

```
5321 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
5322 Пустое тело функции.
```

<a id="sym-441716"></a>

## Electra::FMP4BoxUDTA::~FMP4BoxUDTA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5325 · prototype

```
Electra::FMP4BoxUDTA::~FMP4BoxUDTA()
```

Явное объявление · строки 5325–5325

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441717"></a>

## Electra::FMP4BoxUDTA::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5328 · function

```
TMediaOptionalValue<FString> Electra::FMP4BoxUDTA::GetName() const
```

AST · строки 5328–5339

```
5330 Объявляет — static const IParserISO14496_12::FBoxType kUDTA_name = MAKE_BOX_ATOM('n', 'a', 'm', 'e');
5331 Объявляет — const FMP4BoxIgnored* NameBox = static_cast<const FMP4BoxIgnored*>(FindBox(kUDTA_name, 1));
5332 Объявляет — const FFillerData* Filler = NameBox ? NameBox->GetFillerData() : nullptr;
5333 Если (Filler)
5335   Объявляет — FString name = FString::ConstructFromPtrSize(static_cast<const ANSICHAR*>(Filler->Data), Filler->Size);
5336   Возвращает TMediaOptionalValue<FString>(name)
5338 Возвращает TMediaOptionalValue<FString>()
```

<a id="sym-441718"></a>

## Electra::FMP4BoxUDTA::FMP4BoxUDTA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5342 · prototype

```
Electra::FMP4BoxUDTA::FMP4BoxUDTA()
```

Явное объявление · строки 5342–5342

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441719"></a>

## Electra::FMP4BoxUDTA::FMP4BoxUDTA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5343 · prototype

```
Electra::FMP4BoxUDTA::FMP4BoxUDTA(const FMP4BoxUDTA &)
```

Явное объявление · строки 5343–5343

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441720"></a>

## Electra::FMP4BoxUDTA::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5346 · function

```
UEMediaError Electra::FMP4BoxUDTA::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 5346–5363

```
5348 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
5349 Объявляет — int64 NowAt = ParseInfo->Reader()->GetCurrentReadOffset();
5350 Объявляет — int32 BytesRemaining = (int32)(BoxSize - (NowAt - StartOffset));
5351 Если (BytesRemaining > 0)
5353   Записывает в bIsLeafBox значение false
5354   Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(this, NowAt + BytesRemaining))
5355   Записывает в BytesRemaining значение (int32)(BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
5356   Вызывает check(BytesRemaining >= 0)
5357   Если (BytesRemaining > 0)
5359     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(nullptr, BytesRemaining))
5362 Возвращает Error
```

<a id="sym-441721"></a>

## Electra::FMP4BoxMETA::FMP4BoxMETA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5373 · function

```
Electra::FMP4BoxMETA::FMP4BoxMETA(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 5373–5376

```
5374 Инициализирует — : FMP4BoxFull(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
5375 Пустое тело функции.
```

<a id="sym-441722"></a>

## Electra::FMP4BoxMETA::~FMP4BoxMETA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5378 · prototype

```
Electra::FMP4BoxMETA::~FMP4BoxMETA()
```

Явное объявление · строки 5378–5378

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441723"></a>

## Electra::FMP4BoxMETA::FMP4BoxMETA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5381 · prototype

```
Electra::FMP4BoxMETA::FMP4BoxMETA()
```

Явное объявление · строки 5381–5381

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441724"></a>

## Electra::FMP4BoxMETA::FMP4BoxMETA

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5382 · prototype

```
Electra::FMP4BoxMETA::FMP4BoxMETA(const FMP4BoxMETA &)
```

Явное объявление · строки 5382–5382

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441725"></a>

## Electra::FMP4BoxMETA::GetHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5385 · function

```
uint32 Electra::FMP4BoxMETA::GetHandler() const
```

AST · строки 5385–5388

```
5387 Возвращает Handler ? Handler->GetHandlerType() : 0
```

<a id="sym-441726"></a>

## Electra::FMP4BoxMETA::GetReserved

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5389 · function

```
uint32 Electra::FMP4BoxMETA::GetReserved(int32 InIndex0to2) const
```

AST · строки 5389–5392

```
5391 Возвращает Handler ? Handler->GetReservedValue(InIndex0to2) : 0
```

<a id="sym-441727"></a>

## Electra::FMP4BoxMETA::GetNumChildBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5393 · function

```
int32 Electra::FMP4BoxMETA::GetNumChildBoxes() const
```

Возвращает результат GetNumberOfChildren без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5393–5396

```
5395 Возвращает GetNumberOfChildren()
```

<a id="sym-441728"></a>

## Electra::FMP4BoxMETA::GetChildBoxType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5397 · function

```
uint32 Electra::FMP4BoxMETA::GetChildBoxType(int32 InChildIndex) const
```

AST · строки 5397–5401

```
5399 Объявляет — const FMP4Box* Child = GetChildBox(InChildIndex);
5400 Возвращает Child ? (uint32)Child->GetType() : 0
```

<a id="sym-441729"></a>

## Electra::FMP4BoxMETA::GetChildBoxDataSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5402 · function

```
uint32 Electra::FMP4BoxMETA::GetChildBoxDataSize(int32 InChildIndex) const
```

AST · строки 5402–5406

```
5404 Объявляет — const FMP4Box* Child = GetChildBox(InChildIndex);
5405 Возвращает Child ? (uint32)Child->GetDataSize() : 0
```

<a id="sym-441730"></a>

## Electra::FMP4BoxMETA::GetChildBoxData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5407 · function

```
const void * Electra::FMP4BoxMETA::GetChildBoxData(int32 InChildIndex) const
```

AST · строки 5407–5411

```
5409 Объявляет — const FMP4Box* Child = GetChildBox(InChildIndex);
5410 Возвращает Child ? Child->GetFillerData() ? Child->GetFillerData()->Data : nullptr : nullptr
```

<a id="sym-441731"></a>

## Electra::FMP4BoxMETA::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5414 · function

```
UEMediaError Electra::FMP4BoxMETA::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 5414–5471

```
5416 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
5422 Объявляет — TArray<uint8> BoxData;
5423 Объявляет — uint32 BytesRemaining = (uint32)(BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset));
5424 Если (BytesRemaining)
5426   Вызывает BoxData.AddUninitialized(BytesRemaining)
5427   Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(BoxData.GetData(), BytesRemaining))
5430 Объявляет — bool bIsFullBox = false;
5431 Если (BytesRemaining >= 12)
5433   Записывает в bIsFullBox значение BoxData[8]=='h' && BoxData[9]=='d' && BoxData[10]=='l' && BoxData[11]=='r'
5436 Объявляет — FDataBufferReader BufferReader(BoxData, StartOffset);
5437 Объявляет — FMP4BoxReader Reader(&BufferReader, nullptr);
5438 Операция — struct FAutoPopReader { FAutoPopReader(FMP4ParseInfo* InParseInfo, FMP4BoxReader* InReader) : PInfo(InParseInfo) { PInfo->PushReader(InReader); } ~FAutoPopReader() { Detach(); } void Detach() { if (PInfo) { PInfo->PopReader(); PInfo = nullptr; } } FMP4ParseInfo* PInfo; }
5454 Объявляет — FAutoPopReader BoxReader(ParseInfo, &Reader);
5455 Если (bIsFullBox)
5457   Вызывает RETURN_IF_ERROR(FMP4BoxFull::ReadAndParseAttributes(ParseInfo))
5458   Обновляет BytesRemaining операцией -= с 4
5460 Если (BytesRemaining > 0)
5462   Записывает в bIsLeafBox значение false
5463   Объявляет — UEMediaError Err = ParseInfo->ReadAndParseNextBox(this, ParseInfo->Reader()->GetCurrentReadOffset() + BytesRemaining);
5464   Если (Err != UEMEDIA_ERROR_OK && Err != UEMEDIA_ERROR_END_OF_STREAM)
5466     Возвращает Err
5469 Записывает в Handler значение static_cast<const FMP4BoxHDLR*>(FindBox(kBox_hdlr, 0))
5470 Возвращает Error
```

<a id="sym-441732"></a>

## Electra::FMP4BoxMETA::ReadAndParseAttributes::FAutoPopReader::FAutoPopReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5440 · function

```
Electra::FMP4BoxMETA::ReadAndParseAttributes::FAutoPopReader::FAutoPopReader(FMP4ParseInfo * InParseInfo,FMP4BoxReader * InReader)
```

AST · строки 5440–5441

```
5440 Инициализирует — : PInfo(InParseInfo)
5441 Вызывает PInfo->PushReader(InReader)
```

<a id="sym-441733"></a>

## Electra::FMP4BoxMETA::ReadAndParseAttributes::FAutoPopReader::~FAutoPopReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5442 · function

```
Electra::FMP4BoxMETA::ReadAndParseAttributes::FAutoPopReader::~FAutoPopReader()
```

Передаёт управление Detach без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5442–5443

```
5443 Вызывает Detach()
```

<a id="sym-441734"></a>

## Electra::FMP4BoxMETA::ReadAndParseAttributes::FAutoPopReader::Detach

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5444 · function

```
void Electra::FMP4BoxMETA::ReadAndParseAttributes::FAutoPopReader::Detach()
```

AST · строки 5444–5451

```
5446 Если (PInfo)
5448   Вызывает PInfo->PopReader()
5449   Записывает в PInfo значение nullptr
```

<a id="sym-441735"></a>

## Electra::FMP4BoxWAVE::FMP4BoxWAVE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5486 · function

```
Electra::FMP4BoxWAVE::FMP4BoxWAVE(IParserISO14496_12::FBoxType InBoxType,int64 InBoxSize,int64 InStartOffset,int64 InDataOffset,bool bInIsLeafBox)
```

AST · строки 5486–5489

```
5487 Инициализирует — : FMP4BoxBasic(InBoxType, InBoxSize, InStartOffset, InDataOffset, bInIsLeafBox)
5488 Пустое тело функции.
```

<a id="sym-441736"></a>

## Electra::FMP4BoxWAVE::~FMP4BoxWAVE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5491 · prototype

```
Electra::FMP4BoxWAVE::~FMP4BoxWAVE()
```

Явное объявление · строки 5491–5491

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441737"></a>

## Electra::FMP4BoxWAVE::FMP4BoxWAVE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5494 · prototype

```
Electra::FMP4BoxWAVE::FMP4BoxWAVE()
```

Явное объявление · строки 5494–5494

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441738"></a>

## Electra::FMP4BoxWAVE::FMP4BoxWAVE

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5495 · prototype

```
Electra::FMP4BoxWAVE::FMP4BoxWAVE(const FMP4BoxWAVE &)
```

Явное объявление · строки 5495–5495

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-441739"></a>

## Electra::FMP4BoxWAVE::ReadAndParseAttributes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5498 · function

```
UEMediaError Electra::FMP4BoxWAVE::ReadAndParseAttributes(FMP4ParseInfo * ParseInfo)
```

AST · строки 5498–5515

```
5500 Объявляет — UEMediaError Error = UEMEDIA_ERROR_OK;
5501 Объявляет — int64 NowAt = ParseInfo->Reader()->GetCurrentReadOffset();
5502 Объявляет — int32 BytesRemaining = (int32)(BoxSize - (NowAt - StartOffset));
5503 Если (BytesRemaining > 0)
5505   Записывает в bIsLeafBox значение false
5506   Вызывает RETURN_IF_ERROR(ParseInfo->ReadAndParseNextBox(this, NowAt + BytesRemaining))
5507   Записывает в BytesRemaining значение (int32)(BoxSize - (ParseInfo->Reader()->GetCurrentReadOffset() - StartOffset))
5508   Вызывает check(BytesRemaining >= 0)
5509   Если (BytesRemaining > 0)
5511     Вызывает RETURN_IF_ERROR(ParseInfo->Reader()->ReadBytes(nullptr, BytesRemaining))
5514 Возвращает Error
```

<a id="sym-441740"></a>

## Electra::FMP4ParseInfo::~FMP4ParseInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5519 · function

```
Electra::FMP4ParseInfo::~FMP4ParseInfo()
```

AST · строки 5519–5522

```
5521 Операция — delete RootBox
```

<a id="sym-441741"></a>

## Electra::FMP4ParseInfo::ReadBoxTypeAndSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5524 · function

```
UEMediaError Electra::FMP4ParseInfo::ReadBoxTypeAndSize(IParserISO14496_12::FBoxType & OutBoxType,int64 & OutBoxSize,uint8 * InOutUUID)
```

AST · строки 5524–5559

```
5526 Объявляет — UEMediaError Error;
5528 Объявляет — uint32 Size32 = 0;
5529 Вызывает RETURN_IF_ERROR(BoxReader->Read(Size32))
5532 Объявляет — uint32 Type = 0;
5533 Вызывает RETURN_IF_ERROR(BoxReader->Read(Type))
5534 Записывает в OutBoxType значение Type
5538 Если (Size32 != 1)
5540   Записывает в OutBoxSize значение Size32
5542 Иначе
5544   Объявляет — uint64 Size64 = 0;
5545   Если ((Error = BoxReader->Read(Size64)) != UEMEDIA_ERROR_OK)
5547     Возвращает Error
5549   Записывает в OutBoxSize значение (int64)Size64
5553 Если (OutBoxType == FMP4Box::kBox_uuid)
5555   Вызывает RETURN_IF_ERROR(BoxReader->ReadBytes(InOutUUID, 16))
5558 Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-441742"></a>

## Electra::FMP4ParseInfo::Parse

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5562 · function

```
UEMediaError Electra::FMP4ParseInfo::Parse(FMP4BoxReader * Reader,IPlayerSessionServices * InPlayerSession,const FMP4ParseInfo * InOptionalMoovParseInfo)
```

AST · строки 5562–5585

```
5564 Записывает в PlayerSession значение InPlayerSession
5565 Записывает в OptionalMoovParseInfo значение InOptionalMoovParseInfo
5566 Записывает в bShouldParseTimecodeInfo значение InPlayerSession ? InPlayerSession->HaveOptionValue(Electra::OptionKeyParseTimecodeInfo) : false
5569 Если (RootBox == nullptr)
5571   Записывает в RootBox значение new FMP4BoxBasic(MAKE_BOX_ATOM('*', '*', '*', '*'), 0, 0, 0, false)
5572   Если (!RootBox)
5574     Возвращает UEMEDIA_ERROR_OOM
5581 Записывает в BoxReader значение Reader
5582 Объявляет — UEMediaError Error = ReadAndParseNextBox(RootBox);
5583 Записывает в BoxReader значение nullptr
5584 Возвращает Error
```

<a id="sym-441743"></a>

## Electra::FMP4ParseInfo::ReadAndParseNextBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 5588 · function

```
UEMediaError Electra::FMP4ParseInfo::ReadAndParseNextBox(FMP4Box * ParentBox,int64 BoxEndByteOffset)
```

AST · строки 5588–6019

```
5590 Объявляет — IParserISO14496_12::FBoxType BoxType;
5591 Объявляет — int64 BoxSize;
5592 Объявляет — uint8 BoxUUID[16];
5593 Объявляет — UEMediaError Error = UEMEDIA_ERROR_FORMAT_ERROR;
5595 Если (ParentBox->IsLeafBox())
5597   Возвращает ParentBox->ReadAndParseAttributes(this)
5599 Иначе
5601   Цикл с условием — while(1)
5604     Если (BoxReader->IsAtEOF())
5606       Возвращает UEMEDIA_ERROR_END_OF_STREAM
5609     Объявляет — int64 BoxStartOffset = BoxReader->GetCurrentReadOffset();
5613     Если (BoxEndByteOffset >= 0 && BoxStartOffset+8 > BoxEndByteOffset)
5615       Возвращает UEMEDIA_ERROR_OK
5619     Записывает в Error значение ReadBoxTypeAndSize(BoxType, BoxSize, BoxUUID)
5620     Если (Error != UEMEDIA_ERROR_OK)
5623       Возвращает Error == UEMEDIA_ERROR_INSUFFICIENT_DATA ? UEMEDIA_ERROR_END_OF_STREAM : Error
5626     Ветка препроцессора — #if MEDIA_DEBUG_HAS_BOX_NAMES
5627       Объявляет — char boxName[4];
5628       Записывает в *((uint32*)&boxName) значение MEDIA_TO_BIG_ENDIAN(BoxType)
5632     Объявляет — int64 BoxDataOffset = BoxReader->GetCurrentReadOffset();
5635     Если (BoxSize == 0)
5639       Если (GetNestingLevel() > 1)
5642         Объявляет — int64 ParentBoxEndOffset = ParentBox->GetStartOffset() + ParentBox->GetSize();
5644         Объявляет — int64 ParentBoxDataSizeRemaining = ParentBoxEndOffset - BoxDataOffset;
5646         Если (ParentBoxDataSizeRemaining >= 0)
5648           Записывает в BoxType значение FMP4Box::kBox_VOID
5649           Записывает в BoxSize значение ParentBoxDataSizeRemaining + (BoxDataOffset - BoxStartOffset)
5651         Иначе
5654           Возвращает UEMEDIA_ERROR_FORMAT_ERROR
5657       Иначе
5660         Возвращает UEMEDIA_ERROR_FORMAT_ERROR
5666     Объявляет — IParserISO14496_12::IBoxCallback::EParseContinuation ParseContinuation = GetNestingLevel() == 0 ? BoxReader->NotifyStartOfBox(BoxType, BoxSize, BoxStartOffset, BoxDataOffset) : IParserISO14496_12::IBoxCallback::EParseContinuation::Continue;
5667     Если (ParseContinuation == IParserISO14496_12::IBoxCallback::EParseContinuation::Continue)
5670       Объявляет — FMP4Box* NextBox = nullptr;
5671       Выбор ветви — switch(BoxType)
5673         Ветка FMP4Box::kBox_mdat
5674           Записывает в NextBox значение new FMP4BoxMDAT(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5675           Выходит из ближайшего цикла или switch — break;
5677         Ветка FMP4Box::kBox_moov
5678           Вызывает check(GetCurrentMoovBox() == nullptr)
5679           Записывает в NextBox значение new FMP4BoxBasic(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, false)
5680           Вызывает SetCurrentMoovBox(NextBox)
5681           Выходит из ближайшего цикла или switch — break;
5682         Ветка FMP4Box::kBox_moof
5683           Записывает в NextBox значение new FMP4BoxBasic(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, false)
5684           Вызывает SetCurrentMoofBox(NextBox)
5685           Выходит из ближайшего цикла или switch — break;
5686         Ветка FMP4Box::kBox_edts
5687         Ветка FMP4Box::kBox_mdia
5688         Ветка FMP4Box::kBox_minf
5689         Ветка FMP4Box::kBox_dinf
5690         Ветка FMP4Box::kBox_stbl
5691         Ветка FMP4Box::kBox_mvex
5692         Ветка FMP4Box::kBox_schi
5693           Записывает в NextBox значение new FMP4BoxBasic(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, false)
5694           Выходит из ближайшего цикла или switch — break;
5695         Ветка FMP4Box::kBox_trak
5696         Ветка FMP4Box::kBox_traf
5697           Записывает в NextBox значение new FMP4BoxBasic(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, false)
5698           Вызывает SetCurrentTrackBox(NextBox)
5699           Выходит из ближайшего цикла или switch — break;
5700         Ветка FMP4Box::kBox_ftyp
5701           Вызывает check(GetCurrentFtypBox() == nullptr)
5702           Записывает в NextBox значение new FMP4BoxFTYP(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5703           Вызывает SetCurrentFtypBox(NextBox)
5704           Выходит из ближайшего цикла или switch — break;
5705         Ветка FMP4Box::kBox_styp
5706           Записывает в NextBox значение new FMP4BoxSTYP(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5707           Вызывает SetCurrentStypBox(NextBox)
5708           Выходит из ближайшего цикла или switch — break;
5709         Ветка FMP4Box::kBox_sidx
5710           Записывает в NextBox значение new FMP4BoxSIDX(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5711           Вызывает SetCurrentSidxBox(NextBox)
5712           Выходит из ближайшего цикла или switch — break;
5713         Ветка FMP4Box::kBox_mvhd
5714           Записывает в NextBox значение new FMP4BoxMVHD(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5715           Выходит из ближайшего цикла или switch — break;
5716         Ветка FMP4Box::kBox_mehd
5717           Записывает в NextBox значение new FMP4BoxMEHD(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5718           Выходит из ближайшего цикла или switch — break;
5719         Ветка FMP4Box::kBox_tkhd
5720           Записывает в NextBox значение new FMP4BoxTKHD(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5721           Выходит из ближайшего цикла или switch — break;
5722         Ветка FMP4Box::kBox_trex
5723           Записывает в NextBox значение new FMP4BoxTREX(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5724           Выходит из ближайшего цикла или switch — break;
5725         Ветка FMP4Box::kBox_elst
5726           Записывает в NextBox значение new FMP4BoxELST(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5727           Выходит из ближайшего цикла или switch — break;
5728         Ветка FMP4Box::kBox_mdhd
5729           Записывает в NextBox значение new FMP4BoxMDHD(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5730           Выходит из ближайшего цикла или switch — break;
5731         Ветка FMP4Box::kBox_hdlr
5732           Записывает в NextBox значение new FMP4BoxHDLR(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5733           Выходит из ближайшего цикла или switch — break;
5734         Ветка FMP4Box::kBox_nmhd
5735           Записывает в NextBox значение new FMP4BoxNMHD(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5736           Выходит из ближайшего цикла или switch — break;
5737         Ветка FMP4Box::kBox_vmhd
5738           Записывает в NextBox значение new FMP4BoxVMHD(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5739           Выходит из ближайшего цикла или switch — break;
5740         Ветка FMP4Box::kBox_smhd
5741           Записывает в NextBox значение new FMP4BoxSMHD(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5742           Выходит из ближайшего цикла или switch — break;
5743         Ветка FMP4Box::kBox_sthd
5744           Записывает в NextBox значение new FMP4BoxSTHD(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5745           Выходит из ближайшего цикла или switch — break;
5746         Ветка FMP4Box::kBox_dref
5747           Записывает в NextBox значение new FMP4BoxDREF(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5748           Выходит из ближайшего цикла или switch — break;
5749         Ветка FMP4Box::kBox_url
5750           Записывает в NextBox значение new FMP4BoxURL(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5751           Выходит из ближайшего цикла или switch — break;
5752         Ветка FMP4Box::kBox_urn
5753           Записывает в NextBox значение new FMP4BoxURN(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5754           Выходит из ближайшего цикла или switch — break;
5755         Ветка FMP4Box::kBox_stsd
5756           Записывает в NextBox значение new FMP4BoxSTSD(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5757           Выходит из ближайшего цикла или switch — break;
5758         Ветка FMP4Box::kBox_avcC
5759           Записывает в NextBox значение new FMP4BoxAVCC(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5760           Выходит из ближайшего цикла или switch — break;
5761         Ветка FMP4Box::kBox_hvcC
5762           Записывает в NextBox значение new FMP4BoxHVCC(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5763           Выходит из ближайшего цикла или switch — break;
5764         Ветка FMP4Box::kBox_wave
5765           Записывает в NextBox значение new FMP4BoxWAVE(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5766           Выходит из ближайшего цикла или switch — break;
5767         Ветка FMP4Box::kBox_btrt
5768           Записывает в NextBox значение new FMP4BoxBTRT(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5769           Выходит из ближайшего цикла или switch — break;
5770         Ветка FMP4Box::kBox_pasp
5771           Записывает в NextBox значение new FMP4BoxPASP(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5772           Выходит из ближайшего цикла или switch — break;
5773         Ветка FMP4Box::kBox_elng
5774           Записывает в NextBox значение new FMP4BoxELNG(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5775           Выходит из ближайшего цикла или switch — break;
5776         Ветка FMP4Box::kBox_prft
5777           Записывает в NextBox значение new FMP4BoxPRFT(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5778           Выходит из ближайшего цикла или switch — break;
5779         Ветка FMP4Box::kBox_emsg
5780           Записывает в NextBox значение new FMP4BoxEMSG(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5781           Вызывает AddEMSGBox(NextBox)
5782           Выходит из ближайшего цикла или switch — break;
5783         Ветка FMP4Box::kBox_iods
5784         Ветка FMP4Box::kBox_esds
5785           Записывает в NextBox значение new FMP4BoxESDS(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5786           Выходит из ближайшего цикла или switch — break;
5787         Ветка FMP4Box::kBox_dac3
5788           Записывает в NextBox значение new FMP4BoxDAC3(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5789           Выходит из ближайшего цикла или switch — break;
5790         Ветка FMP4Box::kBox_dec3
5791           Записывает в NextBox значение new FMP4BoxDEC3(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5792           Выходит из ближайшего цикла или switch — break;
5793         Ветка FMP4Box::kBox_stts
5794           Записывает в NextBox значение new FMP4BoxSTTS(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5795           Выходит из ближайшего цикла или switch — break;
5796         Ветка FMP4Box::kBox_ctts
5797           Записывает в NextBox значение new FMP4BoxCTTS(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5798           Выходит из ближайшего цикла или switch — break;
5799         Ветка FMP4Box::kBox_stss
5800           Записывает в NextBox значение new FMP4BoxSTSS(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5801           Выходит из ближайшего цикла или switch — break;
5802         Ветка FMP4Box::kBox_stsc
5803           Записывает в NextBox значение new FMP4BoxSTSC(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5804           Выходит из ближайшего цикла или switch — break;
5805         Ветка FMP4Box::kBox_stsz
5806           Записывает в NextBox значение new FMP4BoxSTSZ(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5807           Выходит из ближайшего цикла или switch — break;
5808         Ветка FMP4Box::kBox_stco
5809         Ветка FMP4Box::kBox_co64
5810           Записывает в NextBox значение new FMP4BoxSTCO(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5811           Выходит из ближайшего цикла или switch — break;
5812         Ветка FMP4Box::kBox_mfhd
5813           Записывает в NextBox значение new FMP4BoxMFHD(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5814           Выходит из ближайшего цикла или switch — break;
5815         Ветка FMP4Box::kBox_tfhd
5816           Записывает в NextBox значение new FMP4BoxTFHD(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5817           Выходит из ближайшего цикла или switch — break;
5818         Ветка FMP4Box::kBox_tfdt
5819           Записывает в NextBox значение new FMP4BoxTFDT(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5820           Выходит из ближайшего цикла или switch — break;
5821         Ветка FMP4Box::kBox_trun
5822           Записывает в NextBox значение new FMP4BoxTRUN(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5823           Выходит из ближайшего цикла или switch — break;
5824         Ветка FMP4Box::kBox_saiz
5825           Записывает в NextBox значение new FMP4BoxSAIZ(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5826           Выходит из ближайшего цикла или switch — break;
5827         Ветка FMP4Box::kBox_saio
5828           Записывает в NextBox значение new FMP4BoxSAIO(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5829           Выходит из ближайшего цикла или switch — break;
5830         Ветка FMP4Box::kBox_sbgp
5831           Записывает в NextBox значение new FMP4BoxSBGP(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5832           Выходит из ближайшего цикла или switch — break;
5833         Ветка FMP4Box::kBox_sgpd
5834           Записывает в NextBox значение new FMP4BoxSGPD(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5835           Выходит из ближайшего цикла или switch — break;
5836         Ветка FMP4Box::kBox_tref
5837           Записывает в NextBox значение new FMP4BoxTREF(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5838           Выходит из ближайшего цикла или switch — break;
5840         Ветка FMP4Box::kBox_colr
5841         Ветка FMP4Box::kBox_fiel
5842         Ветка FMP4Box::kBox_trep
5843         Ветка FMP4Box::kBox_sdtp
5844         Ветка FMP4Box::kBox_gmhd
5845         Ветка FMP4Box::kBox_tapt
5846         Ветка FMP4Box::kBox_chan
5847         Ветка FMP4Box::kBox_enda
5848         Ветка FMP4Box::kBox_mdcv
5849         Ветка FMP4Box::kBox_clli
5850         Ветка FMP4Box::kBox_coll
5851           Записывает в NextBox значение new FMP4BoxIgnored(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5852           Выходит из ближайшего цикла или switch — break;
5853         Ветка FMP4Box::kBox_udta
5854           Записывает в NextBox значение new FMP4BoxUDTA(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5855           Выходит из ближайшего цикла или switch — break;
5856         Ветка FMP4Box::kBox_meta
5857           Записывает в NextBox значение new FMP4BoxMETA(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5858           Выходит из ближайшего цикла или switch — break;
5859         Ветка FMP4Box::kBox_skip
5860         Ветка FMP4Box::kBox_wide
5861         Ветка FMP4Box::kBox_VOID
5862           Записывает в NextBox значение new FMP4BoxIgnored(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5863           Выходит из ближайшего цикла или switch — break;
5865         Ветка FMP4Box::kBox_free
5866           Записывает в NextBox значение new FMP4BoxIgnored(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5867           Выходит из ближайшего цикла или switch — break;
5869         Ветка FMP4Box::kBox_uuid
5871           Если (FMemory::Memcmp(BoxUUID+4, FMP4Box::UUID_atom+4, 12) == 0)
5874             Возвращает UEMEDIA_ERROR_FORMAT_ERROR
5877           Иначе
5877             Если (FMemory::Memcmp(BoxUUID, FMP4Box::UUID_pssh, 16) == 0)
5879               Записывает в NextBox значение new FMP4BoxPSSH(FMP4Box::kBox_pssh, BoxSize, BoxStartOffset, BoxDataOffset, true)
5881             Иначе
5881               Если (FMemory::Memcmp(BoxUUID, FMP4Box::UUID_tenc, 16) == 0)
5883                 Записывает в NextBox значение new FMP4BoxTENC(FMP4Box::kBox_tenc, BoxSize, BoxStartOffset, BoxDataOffset, true)
5885               Иначе
5885                 Если (FMemory::Memcmp(BoxUUID, FMP4Box::UUID_senc, 16) == 0)
5887                   Записывает в NextBox значение new FMP4BoxSENC(FMP4Box::kBox_senc, BoxSize, BoxStartOffset, BoxDataOffset, true)
5889                 Иначе
5891                   Записывает в NextBox значение new FMP4BoxIgnored(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5893           Выходит из ближайшего цикла или switch — break;
5896         Ветка FMP4Box::kBox_pssh
5897           Записывает в NextBox значение new FMP4BoxPSSH(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5898           Выходит из ближайшего цикла или switch — break;
5899         Ветка FMP4Box::kBox_sinf
5900           Записывает в NextBox значение new FMP4BoxSINF(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5901           Выходит из ближайшего цикла или switch — break;
5902         Ветка FMP4Box::kBox_frma
5903           Записывает в NextBox значение new FMP4BoxFRMA(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5904           Выходит из ближайшего цикла или switch — break;
5905         Ветка FMP4Box::kBox_schm
5906           Записывает в NextBox значение new FMP4BoxSCHM(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5907           Выходит из ближайшего цикла или switch — break;
5908         Ветка FMP4Box::kBox_tenc
5909           Записывает в NextBox значение new FMP4BoxTENC(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5910           Выходит из ближайшего цикла или switch — break;
5911         Ветка FMP4Box::kBox_senc
5912           Записывает в NextBox значение new FMP4BoxSENC(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5913           Выходит из ближайшего цикла или switch — break;
5915         Ветка default
5916         Ветка препроцессора — #if MEDIA_DEBUG_HAS_BOX_NAMES
5919         Записывает в NextBox значение new FMP4BoxIgnored(BoxType, BoxSize, BoxStartOffset, BoxDataOffset, true)
5920         Выходит из ближайшего цикла или switch — break;
5922       Если (NextBox)
5924         Операция — ++NumTotalBoxesParsed
5925         Вызывает ParentBox->AddChildBox(NextBox)
5926         Вызывает IncreaseNestingLevel()
5927         Записывает в Error значение ReadAndParseNextBox(NextBox, BoxEndByteOffset)
5928         Вызывает DecreaseNestingLevel()
5929         Если (Error == UEMEDIA_ERROR_OK)
5932           Объявляет — int64 BoxOffsetAfterParse = BoxReader->GetCurrentReadOffset();
5933           Объявляет — int64 BoxBytesParsed = BoxOffsetAfterParse - BoxStartOffset;
5934           Объявляет — int64 BoxBytesNotParsed = BoxSize - BoxBytesParsed;
5935           Если (BoxBytesNotParsed > 0)
5940             Вызывает check(!TEXT("Verify this"))
5941             Вызывает RETURN_IF_ERROR(NextBox->ReadFillerData(this, BoxBytesNotParsed))
5943           Иначе
5943             Если (BoxBytesNotParsed < 0)
5946               Вызывает check(!TEXT("How did this happen?"))
5947               Возвращает UEMEDIA_ERROR_FORMAT_ERROR
5950           Если (NextBox->GetType() == FMP4Box::kBox_trak || NextBox->GetType() == FMP4Box::kBox_traf)
5952             Вызывает SetCurrentTrackBox(nullptr)
5955           Иначе
5955             Если (NextBox->GetType() == FMP4Box::kBox_hdlr)
5959               Объявляет — FMP4BoxHDLR* HdlrBox = static_cast<FMP4BoxHDLR*>(NextBox);
5960               Выбор ветви — switch(HdlrBox->GetHandlerType())
5962                 Ветка FMP4Box::kTrack_vide
5963                 Ветка FMP4Box::kTrack_soun
5964                 Ветка FMP4Box::kTrack_subt
5965                 Ветка FMP4Box::kTrack_sbtl
5966                 Ветка FMP4Box::kTrack_subp
5967                 Ветка FMP4Box::kTrack_hint
5968                 Ветка FMP4Box::kTrack_meta
5969                 Ветка FMP4Box::kTrack_text
5970                   Вызывает SetCurrentHandlerBox(NextBox)
5971                   Выходит из ближайшего цикла или switch — break;
5972                 Ветка default
5973                   Выходит из ближайшего цикла или switch — break;
5977             Иначе
5977               Если (NextBox->GetType() == FMP4Box::kBox_vmhd || NextBox->GetType() == FMP4Box::kBox_smhd || NextBox->GetType() == FMP4Box::kBox_nmhd || NextBox->GetType() == FMP4Box::kBox_sthd || NextBox->GetType() == FMP4Box::kBox_gmhd)
5983                 Вызывает SetCurrentMediaHandlerBox(NextBox)
5986               Иначе
5986                 Если (NextBox->GetType() == FMP4Box::kBox_mdia || NextBox->GetType() == FMP4Box::kBox_meta)
5988                   Вызывает SetCurrentHandlerBox(nullptr)
5989                   Вызывает SetCurrentMediaHandlerBox(nullptr)
5992           Если (BoxOffsetAfterParse >= ParentBox->GetStartOffset() + ParentBox->GetSize() && GetNestingLevel())
5994             Возвращает Error
5997         Иначе
5999           Возвращает Error
6002       Записывает в ParseContinuation значение GetNestingLevel() == 0 ? BoxReader->NotifyEndOfBox(BoxType, BoxSize, BoxStartOffset, BoxDataOffset) : IParserISO14496_12::IBoxCallback::EParseContinuation::Continue
6003       Если (ParseContinuation == IParserISO14496_12::IBoxCallback::EParseContinuation::Stop)
6006         Возвращает UEMEDIA_ERROR_OK
6009     Иначе
6012       Возвращает UEMEDIA_ERROR_OK
6017 Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-441744"></a>

## Electra::FParserISO14496_12::FParserISO14496_12

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6035 · prototype

```
Electra::FParserISO14496_12::FParserISO14496_12()
```

[Разбор связанной реализации](symbols-0442.md#sym-441874)

<a id="sym-441745"></a>

## Electra::FParserISO14496_12::~FParserISO14496_12

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6036 · prototype

```
Electra::FParserISO14496_12::~FParserISO14496_12()
```

[Разбор связанной реализации](symbols-0442.md#sym-441875)

<a id="sym-441746"></a>

## Electra::FParserISO14496_12::ParseHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6037 · prototype

```
UEMediaError Electra::FParserISO14496_12::ParseHeader(IGenericDataReader * DataReader,IBoxCallback * BoxParseCallback,IPlayerSessionServices * PlayerSession,const IParserISO14496_12 * OptionalInitSegment)
```

[Разбор связанной реализации](symbols-0442.md#sym-441876)

<a id="sym-441747"></a>

## Electra::FParserISO14496_12::PrepareTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6039 · prototype

```
UEMediaError Electra::FParserISO14496_12::PrepareTracks(IPlayerSessionServices * PlayerSession,TSharedPtrTS<const IParserISO14496_12> OptionalMP4InitSegment)
```

[Разбор связанной реализации](symbols-0442.md#sym-441888)

<a id="sym-441748"></a>

## Electra::FParserISO14496_12::ResolveTimecodeTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6041 · prototype

```
UEMediaError Electra::FParserISO14496_12::ResolveTimecodeTracks(IPlayerSessionServices * InPlayerSession,FCancellationCheckDelegate InCancellationCheckDelegate)
```

[Разбор связанной реализации](symbols-0442.md#sym-441889)

<a id="sym-441749"></a>

## Electra::FParserISO14496_12::GetMovieDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6043 · prototype

```
TMediaOptionalValue<FTimeFraction> Electra::FParserISO14496_12::GetMovieDuration() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441891)

<a id="sym-441750"></a>

## Electra::FParserISO14496_12::GetNumberOfTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6044 · prototype

```
int32 Electra::FParserISO14496_12::GetNumberOfTracks() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441892)

<a id="sym-441751"></a>

## Electra::FParserISO14496_12::GetNumberOfSegmentIndices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6045 · prototype

```
int32 Electra::FParserISO14496_12::GetNumberOfSegmentIndices() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441893)

<a id="sym-441752"></a>

## Electra::FParserISO14496_12::GetNumberOfEventMessages

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6046 · prototype

```
int32 Electra::FParserISO14496_12::GetNumberOfEventMessages() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441894)

<a id="sym-441753"></a>

## Electra::FParserISO14496_12::GetNumberOfBrands

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6047 · prototype

```
int32 Electra::FParserISO14496_12::GetNumberOfBrands() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441900)

<a id="sym-441754"></a>

## Electra::FParserISO14496_12::GetBrandByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6048 · prototype

```
FBrandType Electra::FParserISO14496_12::GetBrandByIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-0442.md#sym-441901)

<a id="sym-441755"></a>

## Electra::FParserISO14496_12::HasBrand

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6049 · prototype

```
bool Electra::FParserISO14496_12::HasBrand(const FBrandType InBrand) const
```

Реализация для этой записи пока не установлена.

<a id="sym-441756"></a>

## Electra::FParserISO14496_12::GetTrackByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6050 · prototype

```
const ITrack * Electra::FParserISO14496_12::GetTrackByIndex(int32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-441757"></a>

## Electra::FParserISO14496_12::GetTrackByTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6051 · prototype

```
const ITrack * Electra::FParserISO14496_12::GetTrackByTrackID(int32 TrackID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-441758"></a>

## Electra::FParserISO14496_12::GetSegmentIndexByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6052 · prototype

```
const ISegmentIndex * Electra::FParserISO14496_12::GetSegmentIndexByIndex(int32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-441759"></a>

## Electra::FParserISO14496_12::GetEventMessageByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6053 · prototype

```
const IEventMessage * Electra::FParserISO14496_12::GetEventMessageByIndex(int32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-441760"></a>

## Electra::FParserISO14496_12::GetMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6054 · prototype

```
const IMetadata * Electra::FParserISO14496_12::GetMetadata(EBaseBoxType InFromBox) const
```

Реализация для этой записи пока не установлена.

<a id="sym-441761"></a>

## Electra::FParserISO14496_12::CreateAllTrackIteratorByFilePos

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6056 · prototype

```
TSharedPtrTS<IAllTrackIterator> Electra::FParserISO14496_12::CreateAllTrackIteratorByFilePos(int64 InFromFilePos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-441762"></a>

## Electra::FParserISO14496_12::CreateAllTrackIteratorForTrackIDs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6057 · prototype

```
TSharedPtrTS<IAllTrackIterator> Electra::FParserISO14496_12::CreateAllTrackIteratorForTrackIDs(const TArray<uint32> & InTrackIDs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-441763"></a>

## Electra::FParserISO14496_12::FTrackIterator::FTrackIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6065 · prototype

```
Electra::FParserISO14496_12::FTrackIterator::FTrackIterator()
```

[Разбор связанной реализации](symbols-0442.md#sym-441849)

<a id="sym-441764"></a>

## Electra::FParserISO14496_12::FTrackIterator::~FTrackIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6066 · prototype

```
Electra::FParserISO14496_12::FTrackIterator::~FTrackIterator()
```

[Разбор связанной реализации](symbols-0442.md#sym-441850)

<a id="sym-441765"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6068 · prototype

```
const ITrack * Electra::FParserISO14496_12::FTrackIterator::GetTrack() const
```

Реализация для этой записи пока не установлена.

<a id="sym-441766"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetBaseMediaDecodeTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6069 · prototype

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetBaseMediaDecodeTime() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441853)

<a id="sym-441767"></a>

## Electra::FParserISO14496_12::FTrackIterator::IsAtEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6070 · prototype

```
bool Electra::FParserISO14496_12::FTrackIterator::IsAtEOS() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441854)

<a id="sym-441768"></a>

## Electra::FParserISO14496_12::FTrackIterator::StartAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6072 · prototype

```
UEMediaError Electra::FParserISO14496_12::FTrackIterator::StartAtTime(const FTimeValue & AtTime,ESearchMode SearchMode,bool bNeedSyncSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-441769"></a>

## Electra::FParserISO14496_12::FTrackIterator::StartAtFirst

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6073 · prototype

```
UEMediaError Electra::FParserISO14496_12::FTrackIterator::StartAtFirst(bool bNeedSyncSample)
```

[Разбор связанной реализации](symbols-0442.md#sym-441859)

<a id="sym-441770"></a>

## Electra::FParserISO14496_12::FTrackIterator::Next

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6074 · prototype

```
UEMediaError Electra::FParserISO14496_12::FTrackIterator::Next()
```

[Разбор связанной реализации](symbols-0442.md#sym-441858)

<a id="sym-441771"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetSampleNumber

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6076 · prototype

```
uint32 Electra::FParserISO14496_12::FTrackIterator::GetSampleNumber() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441861)

<a id="sym-441772"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetDTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6077 · prototype

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetDTS() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441862)

<a id="sym-441773"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6078 · prototype

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetPTS() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441863)

<a id="sym-441774"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6079 · prototype

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetDuration() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441864)

<a id="sym-441775"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6080 · prototype

```
uint32 Electra::FParserISO14496_12::FTrackIterator::GetTimescale() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441865)

<a id="sym-441776"></a>

## Electra::FParserISO14496_12::FTrackIterator::IsSyncSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6081 · prototype

```
bool Electra::FParserISO14496_12::FTrackIterator::IsSyncSample() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441866)

<a id="sym-441777"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetSampleSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6082 · prototype

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetSampleSize() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441867)

<a id="sym-441778"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetSampleFileOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6083 · prototype

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetSampleFileOffset() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441868)

<a id="sym-441779"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetRawDTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6084 · prototype

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetRawDTS() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441869)

<a id="sym-441780"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetRawPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6085 · prototype

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetRawPTS() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441870)

<a id="sym-441781"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetCompositionTimeEdit

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6086 · prototype

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetCompositionTimeEdit() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441871)

<a id="sym-441782"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetEmptyEditOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6087 · prototype

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetEmptyEditOffset() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441872)

<a id="sym-441783"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetEncryptionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6088 · prototype

```
bool Electra::FParserISO14496_12::FTrackIterator::GetEncryptionInfo(ElectraCDM::FMediaCDMSampleInfo & OutSampleEncryptionInfo) const
```

[Разбор связанной реализации](symbols-0442.md#sym-441873)

<a id="sym-441784"></a>

## Electra::FParserISO14496_12::FTrackIterator::StartAtFirstInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6090 · prototype

```
UEMediaError Electra::FParserISO14496_12::FTrackIterator::StartAtFirstInternal()
```

[Разбор связанной реализации](symbols-0442.md#sym-441855)

<a id="sym-441785"></a>

## Electra::FParserISO14496_12::FTrackIterator::SetTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6091 · prototype

```
void Electra::FParserISO14496_12::FTrackIterator::SetTrack(const FTrack * InTrack)
```

[Разбор связанной реализации](symbols-0442.md#sym-441851)

<a id="sym-441786"></a>

## Electra::FParserISO14496_12::FTrackIterator::IsValid

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6092 · function

```
bool Electra::FParserISO14496_12::FTrackIterator::IsValid() const
```

Результат определяет оператор != для левого операнда Track и правого операнда nullptr.

AST · строки 6092–6095

```
6094 Возвращает Track != nullptr
```

<a id="sym-441787"></a>

## Electra::FParserISO14496_12::FTrackIterator::AssignFrom

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6105 · function

```
FTrackIterator & Electra::FParserISO14496_12::FTrackIterator::AssignFrom(const FTrackIterator & Other)
```

Границы Ctags · строки 6105–6144

```
6107 Если (this != &Other)
6109   Записывает в Track значение Other.Track
6110   Записывает в bIsFragmented значение Other.bIsFragmented
6111   Записывает в CurrentSampleNumber значение Other.CurrentSampleNumber
6112   Записывает в Timescale значение Other.Timescale
6113   Записывает в InTRUNIndex значение Other.InTRUNIndex
6114   Записывает в SampleNumberInTRUN значение Other.SampleNumberInTRUN
6115   Записывает в RemainingSamplesInTRUN значение Other.RemainingSamplesInTRUN
6116   Записывает в NumSamplesTotal значение Other.NumSamplesTotal
6117   Записывает в NumSamplesInChunk значение Other.NumSamplesInChunk
6118   Записывает в ChunkNumOfNextSampleChange значение Other.ChunkNumOfNextSampleChange
6119   Записывает в CurrentSampleInChunk значение Other.CurrentSampleInChunk
6120   Записывает в CurrentChunkIndex значение Other.CurrentChunkIndex
6121   Записывает в STSCIndex значение Other.STSCIndex
6122   Записывает в STTSCount значение Other.STTSCount
6123   Записывает в STTSDelta значение Other.STTSDelta
6124   Записывает в STTSIndex значение Other.STTSIndex
6125   Записывает в CTTSCount значение Other.CTTSCount
6126   Записывает в CTTSOffset значение Other.CTTSOffset
6127   Записывает в CTTSIndex значение Other.CTTSIndex
6128   Записывает в STSSNextSyncSampleNum значение Other.STSSNextSyncSampleNum
6129   Записывает в STSSIndex значение Other.STSSIndex
6130   Записывает в EmptyEditDurationInMediaTimeUnits значение Other.EmptyEditDurationInMediaTimeUnits
6131   Записывает в CompositionTimeEditOffset значение Other.CompositionTimeEditOffset
6132   Записывает в DataOffset значение Other.DataOffset
6133   Записывает в SampleDTS значение Other.SampleDTS
6134   Записывает в SamplePTS значение Other.SamplePTS
6135   Записывает в SampleFlag значение Other.SampleFlag
6136   Записывает в SampleSize значение Other.SampleSize
6137   Записывает в SampleDuration значение Other.SampleDuration
6138   Записывает в SampleDescriptionIndex значение Other.SampleDescriptionIndex
6139   Записывает в bEOS значение Other.bEOS
6140   Записывает в GroupIterators значение Other.GroupIterators
6141   Записывает в bHaveRAPGroup значение Other.bHaveRAPGroup
6143 Возвращает *this
```

<a id="sym-441788"></a>

## Electra::FParserISO14496_12::FTrackIterator::FSampleGroupIterator::GetCurrentGroupDescriptionIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6194 · function

```
uint32 Electra::FParserISO14496_12::FTrackIterator::FSampleGroupIterator::GetCurrentGroupDescriptionIndex() const
```

AST · строки 6194–6197

```
6196 Возвращает CurrentGroupDescriptionIndex
```

<a id="sym-441789"></a>

## Electra::FParserISO14496_12::FTrackIterator::FSampleGroupIterator::SetFirst

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6198 · function

```
void Electra::FParserISO14496_12::FTrackIterator::FSampleGroupIterator::SetFirst()
```

AST · строки 6198–6204

```
6200 Вызывает check(SBGPBox)
6201 Записывает в CurrentSampleIdxInEntry значение 0
6202 Записывает в CurrentEntryIndex значение 0
6203 Записывает в CurrentGroupDescriptionIndex значение SBGPBox->GetNumberOfEntries() ? SBGPBox->GetEntry(CurrentEntryIndex).GroupDescriptionIndex : DefaultDescriptionIndex
```

<a id="sym-441790"></a>

## Electra::FParserISO14496_12::FTrackIterator::FSampleGroupIterator::Advance

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6205 · function

```
void Electra::FParserISO14496_12::FTrackIterator::FSampleGroupIterator::Advance()
```

AST · строки 6205–6227

```
6207 Если (CurrentEntryIndex < SBGPBox->GetNumberOfEntries())
6210   Если (++CurrentSampleIdxInEntry >= SBGPBox->GetEntry(CurrentEntryIndex).SampleCount)
6212     Записывает в CurrentSampleIdxInEntry значение 0
6213     Если (++CurrentEntryIndex < SBGPBox->GetNumberOfEntries())
6215       Записывает в CurrentGroupDescriptionIndex значение SBGPBox->GetEntry(CurrentEntryIndex).GroupDescriptionIndex
6217     Иначе
6219       Записывает в CurrentGroupDescriptionIndex значение DefaultDescriptionIndex
6223 Иначе
6225   Записывает в CurrentGroupDescriptionIndex значение DefaultDescriptionIndex
```

<a id="sym-441791"></a>

## Electra::FParserISO14496_12::FTrack::FTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6237 · prototype

```
Electra::FParserISO14496_12::FTrack::FTrack()
```

[Разбор связанной реализации](symbols-0442.md#sym-441835)

<a id="sym-441792"></a>

## Electra::FParserISO14496_12::FTrack::~FTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6238 · function

```
Electra::FParserISO14496_12::FTrack::~FTrack()
```

AST · строки 6238–6240

```
6239 Пустое тело функции.
```

<a id="sym-441793"></a>

## Electra::FParserISO14496_12::FTrack::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6241 · prototype

```
uint32 Electra::FParserISO14496_12::FTrack::GetID() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441836)

<a id="sym-441794"></a>

## Electra::FParserISO14496_12::FTrack::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6242 · prototype

```
FString Electra::FParserISO14496_12::FTrack::GetName() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441837)

<a id="sym-441795"></a>

## Electra::FParserISO14496_12::FTrack::GetNameFromHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6243 · prototype

```
FString Electra::FParserISO14496_12::FTrack::GetNameFromHandler() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441838)

<a id="sym-441796"></a>

## Electra::FParserISO14496_12::FTrack::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6244 · prototype

```
FTimeFraction Electra::FParserISO14496_12::FTrack::GetDuration() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441839)

<a id="sym-441797"></a>

## Electra::FParserISO14496_12::FTrack::CreateIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6245 · prototype

```
ITrackIterator * Electra::FParserISO14496_12::FTrack::CreateIterator() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441840)

<a id="sym-441798"></a>

## Electra::FParserISO14496_12::FTrack::GetCodecSpecificData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6246 · prototype

```
const TArray<uint8> Electra::FParserISO14496_12::FTrack::GetCodecSpecificData() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441841)

<a id="sym-441799"></a>

## Electra::FParserISO14496_12::FTrack::GetCodecSpecificDataRAW

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6247 · prototype

```
const TArray<uint8> Electra::FParserISO14496_12::FTrack::GetCodecSpecificDataRAW() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441842)

<a id="sym-441800"></a>

## Electra::FParserISO14496_12::FTrack::GetCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6248 · prototype

```
const FStreamCodecInformation Electra::FParserISO14496_12::FTrack::GetCodecInformation() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441843)

<a id="sym-441801"></a>

## Electra::FParserISO14496_12::FTrack::GetBitrateInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6249 · prototype

```
const FBitrateInfo Electra::FParserISO14496_12::FTrack::GetBitrateInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-441802"></a>

## Electra::FParserISO14496_12::FTrack::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6250 · prototype

```
const BCP47::FLanguageTag & Electra::FParserISO14496_12::FTrack::GetLanguageTag() const
```

[Разбор связанной реализации](symbols-0442.md#sym-441845)

<a id="sym-441803"></a>

## Electra::FParserISO14496_12::FTrack::GetEncryptionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6251 · prototype

```
bool Electra::FParserISO14496_12::FTrack::GetEncryptionInfo(FEncryptionInfo & OutEncryptionInfo) const
```

[Разбор связанной реализации](symbols-0442.md#sym-441846)

<a id="sym-441804"></a>

## Electra::FParserISO14496_12::FTrack::GetPSSHBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6252 · prototype

```
void Electra::FParserISO14496_12::FTrack::GetPSSHBoxes(TArray<TArray<uint8>> & OutBoxes,bool bFromMOOV,bool bFromMOOF) const
```

[Разбор связанной реализации](symbols-0442.md#sym-441847)

<a id="sym-441805"></a>

## Electra::FParserISO14496_12::FTrack::GetPRFTBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6253 · prototype

```
void Electra::FParserISO14496_12::FTrack::GetPRFTBoxes(TArray<ITrack::FProducerReferenceTime> & OutBoxes) const
```

[Разбор связанной реализации](symbols-0442.md#sym-441848)

<a id="sym-441806"></a>

## Electra::FParserISO14496_12::FAllTrackIterator::~FAllTrackIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6310 · prototype

```
Electra::FParserISO14496_12::FAllTrackIterator::~FAllTrackIterator()
```

[Разбор связанной реализации](symbols-0442.md#sym-441903)

<a id="sym-441807"></a>

## Electra::FParserISO14496_12::FAllTrackIterator::Current

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6312 · prototype

```
const ITrackIterator * Electra::FParserISO14496_12::FAllTrackIterator::Current() const
```

Комментарий исходника

```
! Returns the iterator at the current file position.
```

<a id="sym-441808"></a>

## Electra::FParserISO14496_12::FAllTrackIterator::Next

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6314 · prototype

```
bool Electra::FParserISO14496_12::FAllTrackIterator::Next()
```

[Разбор связанной реализации](symbols-0442.md#sym-441905)

Комментарий исходника

```
! Advance iterator to point to the next sample in sequence. Returns false if there are no more samples.
```

<a id="sym-441809"></a>

## Electra::FParserISO14496_12::FAllTrackIterator::GetNewEOSTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6316 · prototype

```
void Electra::FParserISO14496_12::FAllTrackIterator::GetNewEOSTracks(TArray<const ITrackIterator * > & OutTracksThatNewlyReachedEOS) const
```

[Разбор связанной реализации](symbols-0442.md#sym-441906)

Комментарий исходника

```
! Returns a list of all tracks iterators that reached EOS while iterating since the most recent call to ClearNewEOSTracks().
```

<a id="sym-441810"></a>

## Electra::FParserISO14496_12::FAllTrackIterator::ClearNewEOSTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6318 · prototype

```
void Electra::FParserISO14496_12::FAllTrackIterator::ClearNewEOSTracks()
```

[Разбор связанной реализации](symbols-0442.md#sym-441907)

Комментарий исходника

```
! Clears the list of track iterators that have reached EOS.
```

<a id="sym-441811"></a>

## Electra::FParserISO14496_12::FAllTrackIterator::GetAllIterators

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6320 · prototype

```
void Electra::FParserISO14496_12::FAllTrackIterator::GetAllIterators(TArray<const ITrackIterator * > & OutIterators) const
```

[Разбор связанной реализации](symbols-0442.md#sym-441908)

Комментарий исходника

```
! Returns list of all iterators.
```

<a id="sym-441812"></a>

## Electra::FParserISO14496_12::FTrackInfo::~FTrackInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6333 · prototype

```
Electra::FParserISO14496_12::FTrackInfo::~FTrackInfo()
```

[Разбор связанной реализации](symbols-0442.md#sym-441832)

<a id="sym-441813"></a>

## Electra::FParserISO14496_12::FTrackInfo::DeleteTrackList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6334 · prototype

```
void Electra::FParserISO14496_12::FTrackInfo::DeleteTrackList()
```

[Разбор связанной реализации](symbols-0442.md#sym-441834)

<a id="sym-441814"></a>

## Electra::FParserISO14496_12::FTrackInfo::AddTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6335 · prototype

```
void Electra::FParserISO14496_12::FTrackInfo::AddTrack(FTrack * Track)
```

[Разбор связанной реализации](symbols-0442.md#sym-441833)

<a id="sym-441815"></a>

## Electra::FParserISO14496_12::FTrackInfo::GetNumberOfTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6336 · function

```
int32 Electra::FParserISO14496_12::FTrackInfo::GetNumberOfTracks() const
```

Возвращает результат TrackList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6336–6339

```
6338 Возвращает TrackList.Num()
```

<a id="sym-441816"></a>

## Electra::FParserISO14496_12::FTrackInfo::GetTrackByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6340 · function

```
const FTrack * Electra::FParserISO14496_12::FTrackInfo::GetTrackByIndex(int32 Index) const
```

AST · строки 6340–6343

```
6342 Возвращает Index >= 0 && Index < GetNumberOfTracks() ? TrackList[Index] : nullptr
```

<a id="sym-441817"></a>

## Electra::FParserISO14496_12::FTrackInfo::GetTrackByIndexMutable

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6345 · function

```
FTrack * Electra::FParserISO14496_12::FTrackInfo::GetTrackByIndexMutable(int32 Index) const
```

AST · строки 6345–6348

```
6347 Возвращает Index >= 0 && Index < GetNumberOfTracks() ? TrackList[Index] : nullptr
```

<a id="sym-441818"></a>

## Electra::FParserISO14496_12::FTrackInfo::GetTrackByID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6350 · function

```
FTrack * Electra::FParserISO14496_12::FTrackInfo::GetTrackByID(uint32 TrackID) const
```

AST · строки 6350–6360

```
6352 Цикл — for(int32 i = 0; i < TrackList.Num(); ++i)
6354   Если (TrackList[i]->GetID() == TrackID)
6356     Возвращает TrackList[i]
6359 Возвращает nullptr
```

<a id="sym-441819"></a>

## Electra::FParserISO14496_12::FTrackInfo::SetMovieDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6362 · function

```
void Electra::FParserISO14496_12::FTrackInfo::SetMovieDuration(const FTimeFraction & Duration)
```

Передаёт управление MovieDuration.Set с аргументами Duration. Сам вызов записан как отдельная инструкция.

AST · строки 6362–6365

```
6364 Вызывает MovieDuration.Set(Duration)
```

<a id="sym-441820"></a>

## Electra::FParserISO14496_12::FTrackInfo::GetMovieDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6366 · function

```
const TMediaOptionalValue<FTimeFraction> & Electra::FParserISO14496_12::FTrackInfo::GetMovieDuration() const
```

Границы Ctags · строки 6366–6369

```
6368 Возвращает MovieDuration
```

<a id="sym-441821"></a>

## Electra::FParserISO14496_12::AddExtraBoxToCodecInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6377 · function

```
void Electra::FParserISO14496_12::AddExtraBoxToCodecInfo(FStreamCodecInformation & InOutCodecInformation,const FMP4Box * InBox,IParserISO14496_12::FBoxType InBoxType,const FName & InAs)
```

AST · строки 6377–6385

```
6379 Объявляет — const FMP4BoxIgnored* Box = static_cast<const FMP4BoxIgnored*>(InBox->FindBox(InBoxType, 3));
6380 Если (Box && Box->GetFillerData())
6382   Объявляет — TArray<uint8> Data((const uint8*)Box->GetFillerData()->Data, Box->GetFillerData()->Size);
6383   Вызывает InOutCodecInformation.GetExtras().Set(InAs, FVariantValue(Data))
```

<a id="sym-441822"></a>

## Electra::FParserISO14496_12::AddExtraBoxToCodecInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6386 · function

```
void Electra::FParserISO14496_12::AddExtraBoxToCodecInfo(FStreamCodecInformation & InOutCodecInformation,const FMP4Box * InBox,const FName & InAs)
```

AST · строки 6386–6394

```
6388 Объявляет — const FMP4BoxIgnored* Box = static_cast<const FMP4BoxIgnored*>(InBox);
6389 Если (Box && Box->GetFillerData())
6391   Объявляет — TArray<uint8> Data((const uint8*)Box->GetFillerData()->Data, Box->GetFillerData()->Size);
6392   Вызывает InOutCodecInformation.GetExtras().Set(InAs, FVariantValue(Data))
```

<a id="sym-441823"></a>

## Electra::FParserISO14496_12::ParseAVCxSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6396 · prototype

```
UEMediaError Electra::FParserISO14496_12::ParseAVCxSampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4Box * SampleBox,int32 InAvcType)
```

[Разбор связанной реализации](symbols-0442.md#sym-441877)

<a id="sym-441824"></a>

## Electra::FParserISO14496_12::ParseHVC1SampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6397 · prototype

```
UEMediaError Electra::FParserISO14496_12::ParseHVC1SampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4Box * SampleBox)
```

[Разбор связанной реализации](symbols-0442.md#sym-441878)

<a id="sym-441825"></a>

## Electra::FParserISO14496_12::ParseMP4ASampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6398 · prototype

```
UEMediaError Electra::FParserISO14496_12::ParseMP4ASampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4Box * SampleBox)
```

[Разбор связанной реализации](symbols-0442.md#sym-441879)

<a id="sym-441826"></a>

## Electra::FParserISO14496_12::ParseTX3GSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6399 · prototype

```
UEMediaError Electra::FParserISO14496_12::ParseTX3GSampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4Box * SampleBox)
```

[Разбор связанной реализации](symbols-0442.md#sym-441881)

<a id="sym-441827"></a>

## Electra::FParserISO14496_12::ParseWVTTSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6400 · prototype

```
UEMediaError Electra::FParserISO14496_12::ParseWVTTSampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4Box * SampleBox)
```

[Разбор связанной реализации](symbols-0442.md#sym-441882)

<a id="sym-441828"></a>

## Electra::FParserISO14496_12::ParseSTPPSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6401 · prototype

```
UEMediaError Electra::FParserISO14496_12::ParseSTPPSampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4Box * SampleBox)
```

[Разбор связанной реализации](symbols-0442.md#sym-441883)

<a id="sym-441829"></a>

## Electra::FParserISO14496_12::ParseTMCDSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6402 · prototype

```
UEMediaError Electra::FParserISO14496_12::ParseTMCDSampleType(IPlayerSessionServices * InPlayerSession,FTrack * InTrack,const FMP4Box * InSampleBox)
```

[Разбор связанной реализации](symbols-0442.md#sym-441884)

<a id="sym-441830"></a>

## Electra::FParserISO14496_12::ReadTMCDSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6403 · prototype

```
UEMediaError Electra::FParserISO14496_12::ReadTMCDSample(IPlayerSessionServices * InPlayerSession,FTrack * InTrack,const FMP4Box * InSampleBox,FCancellationCheckDelegate InCheckCancellationDelegate)
```

[Разбор связанной реализации](symbols-0442.md#sym-441885)

<a id="sym-441831"></a>

## Electra::FParserISO14496_12::ParseGenericSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6404 · prototype

```
UEMediaError Electra::FParserISO14496_12::ParseGenericSampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4BoxSTSD * STSDBox,const FMP4BoxFRMA * FRMABox)
```

[Разбор связанной реализации](symbols-0442.md#sym-441887)

<a id="sym-441832"></a>

## Electra::FParserISO14496_12::FTrackInfo::~FTrackInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6420 · function

```
Electra::FParserISO14496_12::FTrackInfo::~FTrackInfo()
```

Передаёт управление DeleteTrackList без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 6420–6423

```
6422 Вызывает DeleteTrackList()
```

<a id="sym-441833"></a>

## Electra::FParserISO14496_12::FTrackInfo::AddTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6425 · function

```
void Electra::FParserISO14496_12::FTrackInfo::AddTrack(FTrack * Track)
```

Передаёт управление TrackList.Push с аргументами Track. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 6425–6428

```
6427 Вызывает TrackList.Push(Track)
```

<a id="sym-441834"></a>

## Electra::FParserISO14496_12::FTrackInfo::DeleteTrackList

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6430 · function

```
void Electra::FParserISO14496_12::FTrackInfo::DeleteTrackList()
```

Границы Ctags · строки 6430–6437

```
6432 Цикл — for(int32 i = 0, iMax = TrackList.Num(); i < iMax; ++i)
6434   Операция — delete TrackList[i]
6436 Вызывает TrackList.Empty()
```

<a id="sym-441835"></a>

## Electra::FParserISO14496_12::FTrack::FTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6446 · function

```
Electra::FParserISO14496_12::FTrack::FTrack()
```

Границы Ctags · строки 6446–6448

```
6447 Пустое тело функции.
```

<a id="sym-441836"></a>

## Electra::FParserISO14496_12::FTrack::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6450 · function

```
uint32 Electra::FParserISO14496_12::FTrack::GetID() const
```

Границы Ctags · строки 6450–6453

```
6452 Возвращает TKHDBox ? TKHDBox->GetTrackID() : 0
```

<a id="sym-441837"></a>

## Electra::FParserISO14496_12::FTrack::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6455 · function

```
FString Electra::FParserISO14496_12::FTrack::GetName() const
```

Границы Ctags · строки 6455–6466

```
6457 Если (UDTABox)
6459   Объявляет — TMediaOptionalValue<FString> Name = UDTABox->GetName();
6460   Если (Name.IsSet())
6462     Возвращает Name.Value()
6465 Возвращает FString()
```

<a id="sym-441838"></a>

## Electra::FParserISO14496_12::FTrack::GetNameFromHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6468 · function

```
FString Electra::FParserISO14496_12::FTrack::GetNameFromHandler() const
```

Границы Ctags · строки 6468–6471

```
6470 Возвращает HDLRBox ? HDLRBox->GetHandlerName() : FString()
```

<a id="sym-441839"></a>

## Electra::FParserISO14496_12::FTrack::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6473 · function

```
FTimeFraction Electra::FParserISO14496_12::FTrack::GetDuration() const
```

Границы Ctags · строки 6473–6489

```
6476 Если (TFHDBox == nullptr)
6479   Если (TKHDBox && MVHDBox)
6481     Возвращает FTimeFraction(TKHDBox->GetDuration(), MVHDBox->GetTimescale())
6483   Иначе
6483     Если (MDHDBox)
6485       Возвращает FTimeFraction((int64)MDHDBox->GetDuration(), MDHDBox->GetTimescale())
6488 Возвращает FTimeFraction()
```

<a id="sym-441840"></a>

## Electra::FParserISO14496_12::FTrack::CreateIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6491 · function

```
IParserISO14496_12::ITrackIterator * Electra::FParserISO14496_12::FTrack::CreateIterator() const
```

Границы Ctags · строки 6491–6499

```
6493 Объявляет — FTrackIterator* TrackIterator = new FTrackIterator;
6494 Если (TrackIterator)
6496   Вызывает TrackIterator->SetTrack(this)
6498 Возвращает TrackIterator
```

<a id="sym-441841"></a>

## Electra::FParserISO14496_12::FTrack::GetCodecSpecificData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6501 · function

```
const TArray<uint8> Electra::FParserISO14496_12::FTrack::GetCodecSpecificData() const
```

Границы Ctags · строки 6501–6541

```
6503 Объявляет — static TArray<uint8> EmptyCSD;
6504 Выбор ветви — switch(CodecInformation.GetCodec())
6506   Ветка FStreamCodecInformation::ECodec::H264
6508     Возвращает CodecSpecificDataAVC.GetCodecSpecificData()
6510   Ветка FStreamCodecInformation::ECodec::H265
6512     Возвращает CodecSpecificDataHEVC.GetCodecSpecificData()
6514   Ветка FStreamCodecInformation::ECodec::AAC
6516     Возвращает CodecSpecificDataMP4A.GetCodecSpecificData()
6518   Ветка FStreamCodecInformation::ECodec::TX3G
6519   Ветка FStreamCodecInformation::ECodec::WebVTT
6521     Возвращает CodecSpecificDataRAW
6523   Ветка FStreamCodecInformation::ECodec::Audio4CC
6525     Если (CodecInformation.GetCodec4CC() == Utils::Make4CC('O','p','u','s'))
6527       Объявляет — FVariantValue dOps = CodecInformation.GetExtras().GetValue(StreamCodecInformationOptions::DOpsBox);
6528       Если (dOps.IsType(FVariantValue::EDataType::TypeU8Array))
6530         Возвращает dOps.GetArray()
6533     Выходит из ближайшего цикла или switch — break;
6535   Ветка default
6537     Выходит из ближайшего цикла или switch — break;
6540 Возвращает EmptyCSD
```

<a id="sym-441842"></a>

## Electra::FParserISO14496_12::FTrack::GetCodecSpecificDataRAW

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6543 · function

```
const TArray<uint8> Electra::FParserISO14496_12::FTrack::GetCodecSpecificDataRAW() const
```

Границы Ctags · строки 6543–6571

```
6545 Объявляет — static TArray<uint8> EmptyCSD;
6546 Выбор ветви — switch(CodecInformation.GetCodec())
6548   Ветка FStreamCodecInformation::ECodec::H264
6550     Возвращает CodecSpecificDataAVC.GetRawData()
6552   Ветка FStreamCodecInformation::ECodec::H265
6554     Возвращает CodecSpecificDataHEVC.GetRawData()
6556   Ветка FStreamCodecInformation::ECodec::AAC
6558     Возвращает CodecSpecificDataMP4A.GetRawData()
6560   Ветка FStreamCodecInformation::ECodec::TX3G
6561   Ветка FStreamCodecInformation::ECodec::WebVTT
6563     Возвращает CodecSpecificDataRAW
6565   Ветка default
6567     Выходит из ближайшего цикла или switch — break;
6570 Возвращает EmptyCSD
```

<a id="sym-441843"></a>

## Electra::FParserISO14496_12::FTrack::GetCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6574 · function

```
const FStreamCodecInformation Electra::FParserISO14496_12::FTrack::GetCodecInformation() const
```

Границы Ctags · строки 6574–6577

```
6576 Возвращает CodecInformation
```

<a id="sym-441844"></a>

## Electra::FParserISO14496_12::FTrack::GetBitrateInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6579 · function

```
const FParserISO14496_12::ITrack::FBitrateInfo Electra::FParserISO14496_12::FTrack::GetBitrateInfo() const
```

Границы Ctags · строки 6579–6582

```
6581 Возвращает BitrateInfo
```

<a id="sym-441845"></a>

## Electra::FParserISO14496_12::FTrack::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6584 · function

```
const BCP47::FLanguageTag & Electra::FParserISO14496_12::FTrack::GetLanguageTag() const
```

Границы Ctags · строки 6584–6588

```
6586 Объявляет — static BCP47::FLanguageTag Undefined { .FullLanguage=FString(TEXT("und")), .PrimaryLanguage=FString(TEXT("und"))};
6587 Возвращает ELNGBox ? ELNGBox->GetLanguageTag() : MDHDBox ? MDHDBox->GetLanguageTag() : Undefined
```

<a id="sym-441846"></a>

## Electra::FParserISO14496_12::FTrack::GetEncryptionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6590 · function

```
bool Electra::FParserISO14496_12::FTrack::GetEncryptionInfo(FEncryptionInfo & OutEncryptionInfo) const
```

Границы Ctags · строки 6590–6611

```
6592 Если (TENCBox)
6594   Записывает в OutEncryptionInfo.DefaultKID значение TENCBox->GetDefaultKID()
6595   Записывает в OutEncryptionInfo.DefaultIVSize значение TENCBox->GetDefaultPerSampleIVSize()
6596   Записывает в OutEncryptionInfo.DefaultIV значение TENCBox->GetDefaultConstantIV()
6597   Если (SCHMBox)
6599     Записывает в OutEncryptionInfo.Scheme значение SCHMBox->GetSchemeType()
6601   Цикл — for(int32 i=0; i<PSSHBoxesFromInit.Num(); ++i)
6603     Объявляет — FEncryptionInfo::FCDMInfo& cdm = OutEncryptionInfo.CDMInfos.AddDefaulted_GetRef();
6604     Записывает в cdm.SystemID значение PSSHBoxesFromInit[i]->GetSystemID()
6605     Записывает в cdm.KIDs значение PSSHBoxesFromInit[i]->GetKIDs()
6606     Записывает в cdm.Data значение PSSHBoxesFromInit[i]->GetData()
6608   Возвращает true
6610 Возвращает false
```

<a id="sym-441847"></a>

## Electra::FParserISO14496_12::FTrack::GetPSSHBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6613 · function

```
void Electra::FParserISO14496_12::FTrack::GetPSSHBoxes(TArray<TArray<uint8>> & OutBoxes,bool bFromMOOV,bool bFromMOOF) const
```

Границы Ctags · строки 6613–6629

```
6615 Если (bFromMOOV)
6617   Цикл — for(int32 i=0; i<PSSHBoxesFromInit.Num(); ++i)
6619     Вызывает OutBoxes.Add(PSSHBoxesFromInit[i]->GetBoxData())
6622 Если (bFromMOOF)
6624   Цикл — for(int32 i=0; i<PSSHBoxes.Num(); ++i)
6626     Вызывает OutBoxes.Add(PSSHBoxes[i]->GetBoxData())
```

<a id="sym-441848"></a>

## Electra::FParserISO14496_12::FTrack::GetPRFTBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6631 · function

```
void Electra::FParserISO14496_12::FTrack::GetPRFTBoxes(TArray<ITrack::FProducerReferenceTime> & OutBoxes) const
```

Выполняет присваивание OutBoxes из PRFTBoxes. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 6631–6634

```
6633 Записывает в OutBoxes значение PRFTBoxes
```

<a id="sym-441849"></a>

## Electra::FParserISO14496_12::FTrackIterator::FTrackIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6643 · function

```
Electra::FParserISO14496_12::FTrackIterator::FTrackIterator()
```

Границы Ctags · строки 6643–6645

```
6644 Пустое тело функции.
```

<a id="sym-441850"></a>

## Electra::FParserISO14496_12::FTrackIterator::~FTrackIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6647 · function

```
Electra::FParserISO14496_12::FTrackIterator::~FTrackIterator()
```

Границы Ctags · строки 6647–6649

```
6648 Пустое тело функции.
```

<a id="sym-441851"></a>

## Electra::FParserISO14496_12::FTrackIterator::SetTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6651 · function

```
void Electra::FParserISO14496_12::FTrackIterator::SetTrack(const FTrack * InTrack)
```

Выполняет присваивание Track из InTrack. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 6651–6654

```
6653 Записывает в Track значение InTrack
```

<a id="sym-441852"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6656 · function

```
const FParserISO14496_12::ITrack * Electra::FParserISO14496_12::FTrackIterator::GetTrack() const
```

Границы Ctags · строки 6656–6659

```
6658 Возвращает Track
```

<a id="sym-441853"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetBaseMediaDecodeTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6661 · function

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetBaseMediaDecodeTime() const
```

Границы Ctags · строки 6661–6672

```
6663 Вызывает check(Track)
6664 Если (Track)
6666   Если (Track->TFDTBox)
6668     Возвращает (int64)Track->TFDTBox->GetBaseMediaDecodeTime()
6671 Возвращает 0
```

<a id="sym-441854"></a>

## Electra::FParserISO14496_12::FTrackIterator::IsAtEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6674 · function

```
bool Electra::FParserISO14496_12::FTrackIterator::IsAtEOS() const
```

Границы Ctags · строки 6674–6677

```
6676 Возвращает bEOS
```

<a id="sym-441855"></a>

## Electra::FParserISO14496_12::FTrackIterator::StartAtFirstInternal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6680 · function

```
UEMediaError Electra::FParserISO14496_12::FTrackIterator::StartAtFirstInternal()
```

Границы Ctags · строки 6680–6955

```
6684 Объявляет — auto SetupRAPGroup = [&]() -> void { // Sample groups for(int32 i=0; i<Track->SBGPBoxes.Num(); ++i) { switch(Track->SBGPBoxes[i]->GetGroupingType()) { // Random access case EGroupType::Grouping_rap: { // ISO/IEC 14496-15 disallows `rap ` boxes greater than version 0. if (Track->SBGPBoxes[i]->GetBoxVersion() == 0) { // There needs to be a matching entry const FMP4BoxSGPD* const* SGPDBox = Track->SGPDBoxes.FindByPredicate([](const FMP4BoxSGPD* In) { return In->GetGroupingType() == EGroupType::Grouping_rap; }); if (SGPDBox && (*SGPDBox)->GetNumberOfEntries() > 0) { // We do not care about the actual `VisualRandomAccessEntry` for now, only the fact that there is one. FSampleGroupIterator& sgit = GroupIterators.Add(EGroupType::Grouping_rap); sgit.GroupingType = EGroupType::Grouping_rap; sgit.SBGPBox = Track->SBGPBoxes[i]; sgit.DefaultDescriptionIndex = (*SGPDBox)->GetDefaultSampleDescriptionIndex(); sgit.SetFirst(); // If the sample group says this sample is a RAP then clear the `sample_is_non_sync_sample` flag. if (sgit.GetCurrentGroupDescriptionIndex() != 0) { SampleFlag &= ~0x10000U; } bHaveRAPGroup = true; } } break; } default: { break; } } } };
6725 Вызывает check(Track)
6726 Если (!Track)
6728   Возвращает UEMEDIA_ERROR_INTERNAL
6731 Записывает в bEOS значение false
6732 Записывает в bIsFragmented значение Track->TFHDBox != nullptr
6735 Записывает в CompositionTimeEditOffset значение Track->CompositionTimeEditOffset
6736 Записывает в EmptyEditDurationInMediaTimeUnits значение Track->EmptyEditDurationInMediaTimeUnits
6738 Если (bIsFragmented)
6740   Записывает в CurrentSampleNumber значение 0
6741   Записывает в SampleNumberInTRUN значение 0
6742   Записывает в RemainingSamplesInTRUN значение 0
6743   Записывает в InTRUNIndex значение 0
6745   Если (Track->TFHDBox->IsDurationEmpty() || !Track->TRUNBoxes.Num())
6747     Записывает в bEOS значение true
6748     Возвращает UEMEDIA_ERROR_END_OF_STREAM
6750   Объявляет — const FMP4BoxTRUN* TRUNBox = Track->TRUNBoxes[0];
6753   Записывает в Timescale значение Track->MDHDBox->GetTimescale()
6756   Записывает в DataOffset значение 0
6758   Если (Track->TFHDBox->HasBaseDataOffset())
6760     Записывает в DataOffset значение (int64)Track->TFHDBox->GetBaseDataOffset()
6763   Иначе
6763     Если (Track->TFHDBox->IsMoofDefaultBase())
6765       Записывает в DataOffset значение Track->MOOFBox->GetStartOffset()
6768     Иначе
6770       Записывает в DataOffset значение Track->MOOFBox->GetStartOffset()
6772   Если (TRUNBox->HasSampleOffset())
6774     Обновляет DataOffset операцией += с TRUNBox->GetSampleOffset()
6778   Записывает в SampleFlag значение TRUNBox->HasFirstSampleFlags() ? TRUNBox->GetFirstSampleFlags() : TRUNBox->HasSampleFlags() && TRUNBox->GetNumberOfSamples() ? (TRUNBox->GetSampleFlags().GetData())[0] : Track->TFHDBox->HasDefaultSampleFlags() ? Track->TFHDBox->GetDefaultSampleFlags() : Track->TREXBox->GetDefaultSampleFlags()
6784   Записывает в SampleSize значение TRUNBox->HasSampleSizes() && TRUNBox->GetSampleSizes().Num() ? (TRUNBox->GetSampleSizes().GetData())[0] : Track->TFHDBox->HasDefaultSampleSize() ? Track->TFHDBox->GetDefaultSampleSize() : Track->TREXBox->GetDefaultSampleSize()
6789   Записывает в SampleDuration значение TRUNBox->HasSampleDurations() && TRUNBox->GetSampleDurations().Num() ? (TRUNBox->GetSampleDurations().GetData())[0] : Track->TFHDBox->HasDefaultSampleDuration() ? Track->TFHDBox->GetDefaultSampleDuration() : Track->TREXBox->GetDefaultSampleDuration()
6795   Вызывает check(Track->TFDTBox)
6796   Записывает в SampleDTS значение Track->TFDTBox ? (int64)Track->TFDTBox->GetBaseMediaDecodeTime() : 0
6797   Записывает в SamplePTS значение SampleDTS
6799   Если (TRUNBox->HasSampleCompositionTimeOffsets() && TRUNBox->GetSampleCompositionTimeOffsets().Num())
6801     Обновляет SamplePTS операцией += с (TRUNBox->GetSampleCompositionTimeOffsets().GetData())[0]
6805   Записывает в SampleDescriptionIndex значение Track->TFHDBox->HasSampleDescriptionIndex() ? Track->TFHDBox->GetSampleDescriptionIndex() : Track->TREXBox->GetDefaultSampleDescriptionIndex()
6809   Вызывает SetupRAPGroup()
6811   Записывает в RemainingSamplesInTRUN значение TRUNBox->GetNumberOfSamples()
6812   Вызывает check(RemainingSamplesInTRUN != 0)
6814   Если (RemainingSamplesInTRUN)
6816     Операция — --RemainingSamplesInTRUN
6817     Возвращает UEMEDIA_ERROR_OK
6819   Иначе
6822     Возвращает Next()
6825 Иначе
6827   Записывает в CurrentSampleNumber значение 0
6830   Записывает в Timescale значение Track->MDHDBox->GetTimescale()
6832   Записывает в NumSamplesTotal значение Track->STSZBox->GetNumTotalSamples()
6834   Если (NumSamplesTotal != Track->STTSBox->GetNumTotalSamples())
6836     Возвращает UEMEDIA_ERROR_FORMAT_ERROR
6841   Если (Track->STTSBox->GetNumTotalSamples() == 0 || Track->STCOBox->GetNumberOfEntries() == 0 || Track->STSCBox->GetNumberOfEntries() == 0)
6843     Записывает в bEOS значение true
6844     Возвращает UEMEDIA_ERROR_END_OF_STREAM
6850   Записывает в STSCIndex значение 0
6851   Объявляет — const FMP4BoxSTSC::FEntry& stsc0 = Track->STSCBox->GetEntry(0);
6853   Записывает в CurrentChunkIndex значение stsc0.FirstChunk
6854   Записывает в DataOffset значение Track->STCOBox->GetEntry(CurrentChunkIndex - 1)
6855   Записывает в NumSamplesInChunk значение stsc0.SamplesPerChunk
6858   Если (Track->STSCBox->GetNumberOfEntries() > 1)
6860     Записывает в ChunkNumOfNextSampleChange значение Track->STSCBox->GetEntry(1).FirstChunk
6862   Иначе
6864     Записывает в ChunkNumOfNextSampleChange значение kAllOnes32
6866   Записывает в CurrentSampleInChunk значение 0
6869   Записывает в STTSIndex значение 0
6870   Записывает в STTSCount значение Track->STTSBox->GetEntry(0).SampleCount
6871   Записывает в STTSDelta значение Track->STTSBox->GetEntry(0).SampleDelta
6875   Записывает в CTTSIndex значение 0
6876   Записывает в CTTSOffset значение 0
6877   Если (Track->CTTSBox)
6879     Записывает в CTTSCount значение Track->CTTSBox->GetEntry(0).SampleCount
6880     Записывает в CTTSOffset значение Track->CTTSBox->GetEntry(0).SampleOffset
6882   Иначе
6884     Записывает в CTTSCount значение kAllOnes32
6888   Записывает в SampleSize значение Track->STSZBox->GetSampleSize(0)
6889   Записывает в SampleDuration значение STTSDelta
6890   Записывает в SampleDescriptionIndex значение stsc0.SampleDescriptionIndex
6893   Объявляет — int64 BaseMediaDecodeTime = 0;
6894   Записывает в SampleDTS значение 0
6895   Записывает в SamplePTS значение SampleDTS + CTTSOffset
6910   Если (Track->STSSBox)
6912     Записывает в STSSIndex значение 0
6914     Если (Track->STSSBox->GetNumberOfEntries())
6917       Записывает в STSSNextSyncSampleNum значение Track->STSSBox->GetEntry(STSSIndex) - 1
6918       Если (STSSNextSyncSampleNum == 0)
6920         Записывает в SampleFlag значение 0
6922         Если (Track->STSSBox->GetNumberOfEntries() > STSSIndex + 1)
6924           Операция — ++STSSIndex
6925           Записывает в STSSNextSyncSampleNum значение Track->STSSBox->GetEntry(STSSIndex) - 1
6927         Иначе
6930           Записывает в STSSNextSyncSampleNum значение kAllOnes32
6933       Иначе
6935         Записывает в SampleFlag значение 0x10000
6938     Иначе
6940       Записывает в SampleFlag значение 0x10000
6941       Записывает в STSSNextSyncSampleNum значение kAllOnes32
6944   Иначе
6946     Записывает в STSSIndex значение -1
6947     Записывает в SampleFlag значение 0
6951   Вызывает SetupRAPGroup()
6953   Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-441856"></a>

## Electra::FParserISO14496_12::FTrackIterator::StartAtFirstInternal::__anona514a7280202

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6685 · function

```
void Electra::FParserISO14496_12::FTrackIterator::StartAtFirstInternal::__anona514a7280202()
```

Лямбда AST · строки 6685–6723

```
6684 Захват лямбды — [&]
6687 Цикл — for(int32 i=0; i<Track->SBGPBoxes.Num(); ++i)
6689   Выбор ветви — switch(Track->SBGPBoxes[i]->GetGroupingType())
6692     Ветка EGroupType::Grouping_rap
6695       Если (Track->SBGPBoxes[i]->GetBoxVersion() == 0)
6698         Объявляет — const FMP4BoxSGPD* const* SGPDBox = Track->SGPDBoxes.FindByPredicate([](const FMP4BoxSGPD* In) { return In->GetGroupingType() == EGroupType::Grouping_rap; });
6699         Если (SGPDBox && (*SGPDBox)->GetNumberOfEntries() > 0)
6702           Объявляет — FSampleGroupIterator& sgit = GroupIterators.Add(EGroupType::Grouping_rap);
6703           Записывает в sgit.GroupingType значение EGroupType::Grouping_rap
6704           Записывает в sgit.SBGPBox значение Track->SBGPBoxes[i]
6705           Записывает в sgit.DefaultDescriptionIndex значение (*SGPDBox)->GetDefaultSampleDescriptionIndex()
6706           Вызывает sgit.SetFirst()
6708           Если (sgit.GetCurrentGroupDescriptionIndex() != 0)
6710             Обновляет SampleFlag операцией &= с ~0x10000U
6712           Записывает в bHaveRAPGroup значение true
6715       Выходит из ближайшего цикла или switch — break;
6717     Ветка default
6719       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-441857"></a>

## Electra::FParserISO14496_12::FTrackIterator::StartAtFirstInternal::__anona514a7280202::__anona514a7280302

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6698 · function

```
Electra::FParserISO14496_12::FTrackIterator::StartAtFirstInternal::__anona514a7280202::__anona514a7280302(const FMP4BoxSGPD* In)
```

Лямбда AST · строки 6698–6698

```
6698 Захват лямбды — []
6698 Возвращает In->GetGroupingType() == EGroupType::Grouping_rap
```

<a id="sym-441858"></a>

## Electra::FParserISO14496_12::FTrackIterator::Next

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 6957 · function

```
UEMediaError Electra::FParserISO14496_12::FTrackIterator::Next()
```

Границы Ctags · строки 6957–7188

```
6959 Вызывает check(Track)
6960 Если (!Track)
6962   Возвращает UEMEDIA_ERROR_INTERNAL
6965 Если (bIsFragmented)
6967   Если (Track->TFHDBox->IsDurationEmpty() || !Track->TRUNBoxes.Num())
6969     Записывает в bEOS значение true
6970     Возвращает UEMEDIA_ERROR_END_OF_STREAM
6972   Объявляет — const FMP4BoxTRUN* TRUNBox = Track->TRUNBoxes[InTRUNIndex];
6975   Если (RemainingSamplesInTRUN == 0)
6978     Цикл с условием — while(1)
6981       Если (InTRUNIndex + 1 >= (uint32)Track->TRUNBoxes.Num())
6983         Записывает в bEOS значение true
6984         Возвращает UEMEDIA_ERROR_END_OF_STREAM
6987       Записывает в TRUNBox значение Track->TRUNBoxes[++InTRUNIndex]
6989       Если (TRUNBox->HasSampleOffset())
6992         Записывает в DataOffset значение 0
6993         Если (Track->TFHDBox->IsMoofDefaultBase())
6995           Записывает в DataOffset значение Track->MOOFBox->GetStartOffset()
6997         Иначе
6997           Если (Track->TFHDBox->HasBaseDataOffset())
6999             Записывает в DataOffset значение (int64)Track->TFHDBox->GetBaseDataOffset()
7001         Обновляет DataOffset операцией += с TRUNBox->GetSampleOffset()
7003       Иначе
7006         Обновляет DataOffset операцией += с SampleSize
7007         Записывает в SampleSize значение 0
7009       Записывает в SampleNumberInTRUN значение 0
7010       Записывает в RemainingSamplesInTRUN значение TRUNBox->GetNumberOfSamples()
7012       Если (RemainingSamplesInTRUN)
7014         Операция — --RemainingSamplesInTRUN
7015         Выходит из ближайшего цикла или switch — break;
7019   Иначе
7021     Операция — --RemainingSamplesInTRUN
7022     Операция — ++SampleNumberInTRUN
7024     Обновляет DataOffset операцией += с SampleSize
7026   Операция — ++CurrentSampleNumber
7029   Обновляет SampleDTS операцией += с SampleDuration
7032   Записывает в SampleFlag значение SampleNumberInTRUN == 0 && TRUNBox->HasFirstSampleFlags() ? TRUNBox->GetFirstSampleFlags() : TRUNBox->HasSampleFlags() && TRUNBox->GetNumberOfSamples() ? (TRUNBox->GetSampleFlags().GetData())[SampleNumberInTRUN] : Track->TFHDBox->HasDefaultSampleFlags() ? Track->TFHDBox->GetDefaultSampleFlags() : Track->TREXBox->GetDefaultSampleFlags()
7038   Записывает в SampleSize значение TRUNBox->HasSampleSizes() && TRUNBox->GetSampleSizes().Num() ? (TRUNBox->GetSampleSizes().GetData())[SampleNumberInTRUN] : Track->TFHDBox->HasDefaultSampleSize() ? Track->TFHDBox->GetDefaultSampleSize() : Track->TREXBox->GetDefaultSampleSize()
7043   Записывает в SampleDuration значение TRUNBox->HasSampleDurations() && TRUNBox->GetSampleDurations().Num() ? (TRUNBox->GetSampleDurations().GetData())[SampleNumberInTRUN] : Track->TFHDBox->HasDefaultSampleDuration() ? Track->TFHDBox->GetDefaultSampleDuration() : Track->TREXBox->GetDefaultSampleDuration()
7048   Записывает в SamplePTS значение SampleDTS
7050   Если (TRUNBox->HasSampleCompositionTimeOffsets() && TRUNBox->GetSampleCompositionTimeOffsets().Num())
7052     Обновляет SamplePTS операцией += с (TRUNBox->GetSampleCompositionTimeOffsets().GetData())[SampleNumberInTRUN]
7056   Перебор — for(auto &grpit : GroupIterators)
7058     Вызывает grpit.Value.Advance()
7061   Если (bHaveRAPGroup)
7064     Если (GroupIterators[EGroupType::Grouping_rap].GetCurrentGroupDescriptionIndex() != 0)
7066       Обновляет SampleFlag операцией &= с ~0x10000U
7070   Возвращает UEMEDIA_ERROR_OK
7072 Иначе
7074   Если (CurrentSampleNumber + 1 >= NumSamplesTotal)
7076     Записывает в bEOS значение true
7077     Возвращает UEMEDIA_ERROR_END_OF_STREAM
7079   Операция — ++CurrentSampleNumber
7082   Обновляет DataOffset операцией += с SampleSize
7085   Если (++CurrentSampleInChunk == NumSamplesInChunk)
7088     Записывает в CurrentSampleInChunk значение 0
7091     Если (++CurrentChunkIndex == ChunkNumOfNextSampleChange)
7094       Операция — ++STSCIndex
7096       Объявляет — const FMP4BoxSTSC::FEntry& stsc = Track->STSCBox->GetEntry(STSCIndex);
7097       Вызывает check(CurrentChunkIndex == stsc.FirstChunk)
7098       Записывает в DataOffset значение Track->STCOBox->GetEntry(CurrentChunkIndex - 1)
7099       Записывает в NumSamplesInChunk значение stsc.SamplesPerChunk
7100       Записывает в SampleDescriptionIndex значение stsc.SampleDescriptionIndex
7101       Если (Track->STSCBox->GetNumberOfEntries() > STSCIndex + 1)
7103         Записывает в ChunkNumOfNextSampleChange значение Track->STSCBox->GetEntry(STSCIndex + 1).FirstChunk
7105       Иначе
7107         Записывает в ChunkNumOfNextSampleChange значение kAllOnes32
7110     Иначе
7113       Вызывает check(Track->STCOBox->GetNumberOfEntries() >= (int32)CurrentChunkIndex)
7114       Записывает в DataOffset значение Track->STCOBox->GetEntry(CurrentChunkIndex - 1)
7119   Записывает в SampleSize значение Track->STSZBox->GetSampleSize(CurrentSampleNumber)
7122   Обновляет SampleDTS операцией += с SampleDuration
7125   Вызывает check(STTSCount != 0)
7126   Если (--STTSCount == 0)
7129     Операция — ++STTSIndex
7130     Вызывает check(STTSIndex < Track->STTSBox->GetNumberOfEntries())
7131     Если (STTSIndex < Track->STTSBox->GetNumberOfEntries())
7133       Записывает в STTSCount значение Track->STTSBox->GetEntry(STTSIndex).SampleCount
7134       Записывает в STTSDelta значение Track->STTSBox->GetEntry(STTSIndex).SampleDelta
7137   Записывает в SampleDuration значение STTSDelta
7140   Вызывает check(CTTSCount != 0)
7141   Если (--CTTSCount == 0)
7143     Вызывает check(Track->CTTSBox)
7145     Операция — ++CTTSIndex
7146     Вызывает check(CTTSIndex < Track->CTTSBox->GetNumberOfEntries())
7147     Если (CTTSIndex < Track->CTTSBox->GetNumberOfEntries())
7149       Записывает в CTTSCount значение Track->CTTSBox->GetEntry(CTTSIndex).SampleCount
7150       Записывает в CTTSOffset значение Track->CTTSBox->GetEntry(CTTSIndex).SampleOffset
7154   Записывает в SamplePTS значение SampleDTS + CTTSOffset
7157   Если (STSSIndex >= 0)
7160     Если (CurrentSampleNumber == STSSNextSyncSampleNum)
7162       Записывает в SampleFlag значение 0
7163       Записывает в STSSNextSyncSampleNum значение Track->STSSBox->GetNumberOfEntries() > STSSIndex + 1 ? Track->STSSBox->GetEntry(++STSSIndex) - 1 : kAllOnes32
7165     Иначе
7167       Записывает в SampleFlag значение 0x10000
7172   Перебор — for(auto &grpit : GroupIterators)
7174     Вызывает grpit.Value.Advance()
7177   Если (bHaveRAPGroup)
7180     Если (GroupIterators[EGroupType::Grouping_rap].GetCurrentGroupDescriptionIndex() != 0)
7182       Обновляет SampleFlag операцией &= с ~0x10000U
7186   Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-441859"></a>

## Electra::FParserISO14496_12::FTrackIterator::StartAtFirst

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7190 · function

```
UEMediaError Electra::FParserISO14496_12::FTrackIterator::StartAtFirst(bool bNeedSyncSample)
```

Границы Ctags · строки 7190–7205

```
7192 Объявляет — UEMediaError err = StartAtFirstInternal();
7193 Если (err == UEMEDIA_ERROR_OK)
7195   Цикл — for(; err == UEMEDIA_ERROR_OK; err = Next())
7197     Если (!bNeedSyncSample || (bNeedSyncSample && IsSyncSample()))
7199       Возвращает UEMEDIA_ERROR_OK
7202   Записывает в err значение UEMEDIA_ERROR_INSUFFICIENT_DATA
7204 Возвращает err
```

<a id="sym-441860"></a>

## Electra::FParserISO14496_12::FTrackIterator::StartAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7207 · function

```
UEMediaError Electra::FParserISO14496_12::FTrackIterator::StartAtTime(const FTimeValue & AtTime,FParserISO14496_12::ITrackIterator::ESearchMode SearchMode,bool bNeedSyncSample)
```

Границы Ctags · строки 7207–7288

```
7215 Объявляет — UEMediaError err = StartAtFirstInternal();
7216 Если (err == UEMEDIA_ERROR_OK)
7218   Объявляет — FTrackIterator Best;
7221   Объявляет — int64 localTime = AtTime.GetAsTimebase(GetTimescale());
7223   Цикл — for(; err == UEMEDIA_ERROR_OK; err = Next())
7225     Если (!bNeedSyncSample || (bNeedSyncSample && IsSyncSample()))
7227       Если (!Best.IsValid())
7229         Вызывает Best.AssignFrom(*this)
7233       Объявляет — int64 thisTime = GetPTS();
7234       Если (thisTime < localTime)
7236         Вызывает Best.AssignFrom(*this)
7238       Иначе
7241         Если (thisTime == localTime || SearchMode == FParserISO14496_12::ITrackIterator::ESearchMode::After)
7243           Возвращает UEMEDIA_ERROR_OK
7245         Иначе
7245           Если (SearchMode == FParserISO14496_12::ITrackIterator::ESearchMode::Before)
7248             Если (Best.GetPTS() <= localTime)
7251               Вызывает AssignFrom(Best)
7252               Возвращает UEMEDIA_ERROR_OK
7255             Если (Best.GetDTS() <= localTime)
7258               Вызывает AssignFrom(Best)
7259               Возвращает UEMEDIA_ERROR_OK
7262             Возвращает UEMEDIA_ERROR_INSUFFICIENT_DATA
7264           Иначе
7267             Если (localTime - Best.GetPTS() < GetPTS() - localTime)
7269               Вызывает AssignFrom(Best)
7271             Возвращает UEMEDIA_ERROR_OK
7277   Если (Best.IsValid())
7279     Если (SearchMode == FParserISO14496_12::ITrackIterator::ESearchMode::Before && Best.GetPTS() > localTime)
7281       Возвращает UEMEDIA_ERROR_INSUFFICIENT_DATA
7283     Вызывает AssignFrom(Best)
7284     Возвращает UEMEDIA_ERROR_OK
7287 Возвращает err
```

<a id="sym-441861"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetSampleNumber

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7291 · function

```
uint32 Electra::FParserISO14496_12::FTrackIterator::GetSampleNumber() const
```

Границы Ctags · строки 7291–7294

```
7293 Возвращает CurrentSampleNumber
```

<a id="sym-441862"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetDTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7296 · function

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetDTS() const
```

Границы Ctags · строки 7296–7299

```
7298 Возвращает SampleDTS + EmptyEditDurationInMediaTimeUnits
```

<a id="sym-441863"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7301 · function

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetPTS() const
```

Границы Ctags · строки 7301–7304

```
7303 Возвращает SamplePTS + EmptyEditDurationInMediaTimeUnits - CompositionTimeEditOffset
```

<a id="sym-441864"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7306 · function

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetDuration() const
```

Границы Ctags · строки 7306–7309

```
7308 Возвращает SampleDuration
```

<a id="sym-441865"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7311 · function

```
uint32 Electra::FParserISO14496_12::FTrackIterator::GetTimescale() const
```

Границы Ctags · строки 7311–7314

```
7313 Возвращает Timescale ? Timescale : Track ? Track->MDHDBox->GetTimescale() : 0
```

<a id="sym-441866"></a>

## Electra::FParserISO14496_12::FTrackIterator::IsSyncSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7316 · function

```
bool Electra::FParserISO14496_12::FTrackIterator::IsSyncSample() const
```

Границы Ctags · строки 7316–7321

```
7320 Возвращает (SampleFlag & 0x10000) == 0
```

<a id="sym-441867"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetSampleSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7323 · function

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetSampleSize() const
```

Границы Ctags · строки 7323–7326

```
7325 Возвращает SampleSize
```

<a id="sym-441868"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetSampleFileOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7328 · function

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetSampleFileOffset() const
```

Границы Ctags · строки 7328–7331

```
7330 Возвращает DataOffset
```

<a id="sym-441869"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetRawDTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7333 · function

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetRawDTS() const
```

Границы Ctags · строки 7333–7336

```
7335 Возвращает SampleDTS
```

<a id="sym-441870"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetRawPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7338 · function

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetRawPTS() const
```

Границы Ctags · строки 7338–7341

```
7340 Возвращает SamplePTS
```

<a id="sym-441871"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetCompositionTimeEdit

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7343 · function

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetCompositionTimeEdit() const
```

Границы Ctags · строки 7343–7346

```
7345 Возвращает CompositionTimeEditOffset
```

<a id="sym-441872"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetEmptyEditOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7348 · function

```
int64 Electra::FParserISO14496_12::FTrackIterator::GetEmptyEditOffset() const
```

Границы Ctags · строки 7348–7351

```
7350 Возвращает EmptyEditDurationInMediaTimeUnits
```

<a id="sym-441873"></a>

## Electra::FParserISO14496_12::FTrackIterator::GetEncryptionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7353 · function

```
bool Electra::FParserISO14496_12::FTrackIterator::GetEncryptionInfo(ElectraCDM::FMediaCDMSampleInfo & OutSampleEncryptionInfo) const
```

Границы Ctags · строки 7353–7387

```
7355 Если (!Track || (!Track->SENCBox && !Track->TENCBox))
7357   Возвращает false
7359 Если (Track->TENCBox)
7361   Записывает в OutSampleEncryptionInfo.DefaultKID значение Track->TENCBox->GetDefaultKID()
7362   Записывает в OutSampleEncryptionInfo.IV значение Track->TENCBox->GetDefaultConstantIV()
7363   Если (Track->TENCBox->HasDefaultCryptBlockValues())
7365     Записывает в OutSampleEncryptionInfo.Pattern.PatternType значение 1
7366     Записывает в OutSampleEncryptionInfo.Pattern.CryptByteBlock значение Track->TENCBox->GetDefaultCryptByteBlock()
7367     Записывает в OutSampleEncryptionInfo.Pattern.SkipByteBlock значение Track->TENCBox->GetDefaultSkipByteBlock()
7370 Если (Track->SENCBox)
7372   Объявляет — const TArray<FMP4BoxSENC::FEntry>& SencEntries = Track->SENCBox->GetEntries();
7373   Объявляет — int32 Index = bIsFragmented ? SampleNumberInTRUN : CurrentSampleNumber;
7374   Вызывает check((int32) Index < SencEntries.Num())
7375   Если ((int32) Index >= SencEntries.Num())
7377     Возвращает false
7379   Если (SencEntries[Index].IV.Num())
7381     Записывает в OutSampleEncryptionInfo.IV значение SencEntries[Index].IV
7383   Записывает в OutSampleEncryptionInfo.SubSamples значение SencEntries[Index].SubSamples
7385 Записывает в OutSampleEncryptionInfo.Scheme4CC значение Track->SCHMBox ? Track->SCHMBox->GetSchemeType() : 0
7386 Возвращает true
```

<a id="sym-441874"></a>

## Electra::FParserISO14496_12::FParserISO14496_12

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7397 · function

```
Electra::FParserISO14496_12::FParserISO14496_12()
```

AST · строки 7397–7402

```
7398 Инициализирует — : ParsedData(nullptr) , ParsedTrackInfo(nullptr)
7401 Записывает в DecoderFactoryModule значение static_cast<IElectraCodecFactoryModule*>(FModuleManager::Get().GetModule(TEXT("ElectraCodecFactory")))
```

<a id="sym-441875"></a>

## Electra::FParserISO14496_12::~FParserISO14496_12

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7404 · function

```
Electra::FParserISO14496_12::~FParserISO14496_12()
```

AST · строки 7404–7408

```
7406 Операция — delete ParsedTrackInfo
7407 Операция — delete ParsedData
```

<a id="sym-441876"></a>

## Electra::FParserISO14496_12::ParseHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7410 · function

```
UEMediaError Electra::FParserISO14496_12::ParseHeader(IGenericDataReader * InDataReader,IBoxCallback * InBoxParseCallback,IPlayerSessionServices * PlayerSession,const IParserISO14496_12 * InOptionalInitSegment)
```

AST · строки 7410–7431

```
7412 Если (!InDataReader || !InBoxParseCallback)
7414   Возвращает UEMEDIA_ERROR_BAD_ARGUMENTS
7418 Если (ParsedData == nullptr)
7420   Записывает в ParsedData значение new FMP4ParseInfo
7421   Если (!ParsedData)
7423     Возвращает UEMEDIA_ERROR_OOM
7427 Объявляет — const FParserISO14496_12* OptionalInitSegment = static_cast<const FParserISO14496_12*>(InOptionalInitSegment);
7428 Объявляет — FMP4BoxReader Reader(InDataReader, InBoxParseCallback);
7429 Объявляет — UEMediaError ParseError = ParsedData->Parse(&Reader, PlayerSession, OptionalInitSegment ? OptionalInitSegment->ParsedData : nullptr);
7430 Возвращает ParseError
```

<a id="sym-441877"></a>

## Electra::FParserISO14496_12::ParseAVCxSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7433 · function

```
UEMediaError Electra::FParserISO14496_12::ParseAVCxSampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4Box * SampleBox,int32 InAvcType)
```

AST · строки 7433–7556

```
7435 Вызывает check(InAvcType == 1 || InAvcType == 3)
7436 Объявляет — const FMP4BoxVisualSampleEntry* VisualSampleEntry = static_cast<const FMP4BoxVisualSampleEntry*>(SampleBox);
7437 Вызывает check(VisualSampleEntry->GetNumberOfChildren() > 0)
7438 Если (VisualSampleEntry->GetNumberOfChildren() > 0)
7441   Объявляет — bool bGotVideoFormat = false;
7442   Цикл — for(int32 j = 0, jMax = VisualSampleEntry->GetNumberOfChildren(); j < jMax; ++j)
7444     Объявляет — const FMP4Box* SampleEntry = VisualSampleEntry->GetChildBox(j);
7445     Выбор ветви — switch(SampleEntry->GetType())
7447       Ветка FMP4Box::kBox_avcC
7449         Объявляет — const FMP4BoxAVCC* AVCCBox = static_cast<const FMP4BoxAVCC*>(SampleEntry);
7450         Если (AVCCBox->GetDecoderConfigurationRecord().IsSet())
7452           Записывает в Track->CodecSpecificDataAVC значение AVCCBox->GetDecoderConfigurationRecord().GetValue()
7453           Вызывает Track->CodecInformation.SetStreamType(EStreamType::Video)
7454           Вызывает Track->CodecInformation.SetCodec(FStreamCodecInformation::ECodec::H264)
7455           Вызывает Track->CodecInformation.SetCodec4CC(InAvcType == 1 ? Utils::Make4CC('a','v','c','1') : Utils::Make4CC('a','v','c','3'))
7456           Вызывает Track->CodecInformation.SetStreamLanguageTag(Track->GetLanguageTag())
7457           Вызывает Track->CodecInformation.SetDecoderConfigRecord(Track->CodecSpecificDataAVC.GetRawData())
7458           Вызывает Track->CodecInformation.SetCodecSpecificData(Track->CodecSpecificDataAVC.GetCodecSpecificData())
7459           Если (Track->CodecSpecificDataAVC.GetSequenceParameterSets().IsEmpty())
7461             Если (InAvcType == 3)
7463               Вызывает Track->CodecInformation.SetProfile(Track->CodecSpecificDataAVC.GetAVCProfileIndication())
7464               Вызывает Track->CodecInformation.SetProfileLevel(Track->CodecSpecificDataAVC.GetAVCLevelIndication())
7465               Вызывает Track->CodecInformation.SetProfileConstraints(Track->CodecSpecificDataAVC.GetProfileCompatibility())
7466               Вызывает Track->CodecInformation.SetCodecSpecifierRFC6381(Track->CodecSpecificDataAVC.GetCodecSpecifierRFC6381(TEXT("avc3")))
7467               Если (Track->TKHDBox)
7469                 Вызывает Track->CodecInformation.SetResolution(FStreamCodecInformation::FResolution(Track->TKHDBox->GetWidth(), Track->TKHDBox->GetHeight()))
7470                 Вызывает Track->CodecInformation.SetCrop(FStreamCodecInformation::FCrop(0, 0, Track->TKHDBox->GetWidth() % 16, Track->TKHDBox->GetHeight() % 16))
7471                 Вызывает Track->CodecInformation.SetAspectRatio(FStreamCodecInformation::FAspectRatio(1, 1))
7474               Записывает в bGotVideoFormat значение true
7476             Иначе
7478               Возвращает UEMEDIA_ERROR_FORMAT_ERROR
7481           Иначе
7483             Объявляет — ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet sps;
7484             Если (ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(sps, Track->CodecSpecificDataAVC.GetSequenceParameterSets()[0]))
7486               Объявляет — int32 CropL, CropR, CropT, CropB;
7487               Вызывает sps.GetCrop(CropL, CropR, CropT, CropB)
7488               Вызывает Track->CodecInformation.SetResolution(FStreamCodecInformation::FResolution(sps.GetWidth() - CropL - CropR, sps.GetHeight() - CropT - CropB))
7489               Вызывает Track->CodecInformation.SetCrop(FStreamCodecInformation::FCrop(CropL, CropT, CropR, CropB))
7490               Объявляет — FStreamCodecInformation::FAspectRatio ar;
7491               Вызывает sps.GetAspect(ar.Width, ar.Height)
7492               Вызывает Track->CodecInformation.SetAspectRatio(ar)
7494               Если (sps.GetTiming().Denom)
7496                 Вызывает Track->CodecInformation.SetFrameRate(FTimeFraction(sps.GetTiming().Num, sps.GetTiming().Denom))
7498               Иначе
7498                 Если (Track->MDHDBox && Track->STTSBox && Track->MDHDBox->GetTimescale() && Track->STTSBox->GetNumberOfEntries())
7501                   Вызывает Track->CodecInformation.SetFrameRate(FTimeFraction(Track->MDHDBox->GetTimescale(), Track->STTSBox->GetEntry(0).SampleDelta))
7503                 Иначе
7503                   Если (Track->MDHDBox && Track->STSZBox && Track->STSZBox->GetNumTotalSamples() && Track->MDHDBox->GetDuration() && Track->MDHDBox->GetTimescale())
7507                     Объявляет — TBigInt<128> n((int64)Track->STSZBox->GetNumTotalSamples() * (int32)Track->MDHDBox->GetTimescale() * 1000);
7508                     Объявляет — TBigInt<128> d((int64)Track->MDHDBox->GetDuration());
7509                     Обновляет n операцией /= с d
7510                     Вызывает Track->CodecInformation.SetFrameRate(FTimeFraction(n.ToInt(), 1000))
7512               Вызывает Track->CodecInformation.SetProfile(sps.profile_idc)
7513               Вызывает Track->CodecInformation.SetProfileLevel(sps.level_idc)
7514               Объявляет — uint8 Constraints = (sps.constraint_set0_flag << 7) | (sps.constraint_set1_flag << 6) | (sps.constraint_set2_flag << 5) | (sps.constraint_set3_flag << 4) | (sps.constraint_set4_flag << 3) | (sps.constraint_set5_flag << 2);
7515               Вызывает Track->CodecInformation.SetProfileConstraints(Constraints)
7516               Вызывает Track->CodecInformation.SetCodecSpecifierRFC6381(FString::Printf(TEXT("avc%d.%02x%02x%02x"), InAvcType, sps.profile_idc, Constraints, sps.level_idc))
7517               Записывает в bGotVideoFormat значение true
7519             Иначе
7521               Возвращает UEMEDIA_ERROR_FORMAT_ERROR
7525         Иначе
7527           Возвращает UEMEDIA_ERROR_FORMAT_ERROR
7529         Выходит из ближайшего цикла или switch — break;
7531       Ветка FMP4Box::kBox_btrt
7533         Объявляет — const FMP4BoxBTRT* BTRTBox = static_cast<const FMP4BoxBTRT*>(SampleEntry);
7534         Записывает в Track->BitrateInfo.BufferSizeDB значение BTRTBox->GetBufferSizeDB()
7535         Записывает в Track->BitrateInfo.MaxBitrate значение BTRTBox->GetMaxBitrate()
7536         Записывает в Track->BitrateInfo.AvgBitrate значение BTRTBox->GetAverageBitrate()
7537         Выходит из ближайшего цикла или switch — break;
7539       Ветка FMP4Box::kBox_pasp
7541         Выходит из ближайшего цикла или switch — break;
7543       Ветка default
7545         Выходит из ближайшего цикла или switch — break;
7550   Если (bGotVideoFormat)
7552     Возвращает UEMEDIA_ERROR_OK
7555 Возвращает UEMEDIA_ERROR_FORMAT_ERROR
```

<a id="sym-441878"></a>

## Electra::FParserISO14496_12::ParseHVC1SampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7558 · function

```
UEMediaError Electra::FParserISO14496_12::ParseHVC1SampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4Box * SampleBox)
```

AST · строки 7558–7657

```
7560 Объявляет — const FMP4BoxVisualSampleEntry* VisualSampleEntry = static_cast<const FMP4BoxVisualSampleEntry*>(SampleBox);
7561 Вызывает check(VisualSampleEntry->GetNumberOfChildren() > 0)
7562 Если (VisualSampleEntry->GetNumberOfChildren() > 0)
7565   Объявляет — bool bGotVideoFormat = false;
7566   Цикл — for(int32 j = 0, jMax = VisualSampleEntry->GetNumberOfChildren(); j < jMax; ++j)
7568     Объявляет — const FMP4Box* SampleEntry = VisualSampleEntry->GetChildBox(j);
7569     Выбор ветви — switch(SampleEntry->GetType())
7571       Ветка FMP4Box::kBox_hvcC
7573         Объявляет — const FMP4BoxHVCC* HVCCBox = static_cast<const FMP4BoxHVCC*>(SampleEntry);
7574         Если (HVCCBox->GetDecoderConfigurationRecord().IsSet())
7576           Записывает в Track->CodecSpecificDataHEVC значение HVCCBox->GetDecoderConfigurationRecord().GetValue()
7577           Вызывает Track->CodecInformation.SetStreamType(EStreamType::Video)
7578           Вызывает Track->CodecInformation.SetCodec(FStreamCodecInformation::ECodec::H265)
7579           Вызывает Track->CodecInformation.SetCodec4CC(Utils::Make4CC('h','e','v','1'))
7580           Вызывает Track->CodecInformation.SetStreamLanguageTag(Track->GetLanguageTag())
7581           Вызывает Track->CodecInformation.SetProfileSpace(Track->CodecSpecificDataHEVC.GetGeneralProfileSpace())
7582           Вызывает Track->CodecInformation.SetProfileTier(Track->CodecSpecificDataHEVC.GetGeneralTierFlag())
7583           Вызывает Track->CodecInformation.SetProfile(Track->CodecSpecificDataHEVC.GetGeneralProfileIDC())
7584           Вызывает Track->CodecInformation.SetProfileLevel(Track->CodecSpecificDataHEVC.GetGeneralLevelIDC())
7585           Вызывает Track->CodecInformation.SetProfileConstraints(Track->CodecSpecificDataHEVC.GetGeneralConstraintIndicatorFlags())
7586           Вызывает Track->CodecInformation.SetProfileCompatibilityFlags(Track->CodecSpecificDataHEVC.GetGeneralProfileCompatibilityFlags())
7587           Вызывает Track->CodecInformation.SetDecoderConfigRecord(Track->CodecSpecificDataHEVC.GetRawData())
7588           Вызывает Track->CodecInformation.SetCodecSpecificData(Track->CodecSpecificDataHEVC.GetCodecSpecificData())
7589           Если (Track->CodecSpecificDataHEVC.GetSequenceParameterSets().IsEmpty())
7591             Если (Track->TKHDBox)
7593               Вызывает Track->CodecInformation.SetResolution(FStreamCodecInformation::FResolution(Track->TKHDBox->GetWidth(), Track->TKHDBox->GetHeight()))
7594               Вызывает Track->CodecInformation.SetAspectRatio(FStreamCodecInformation::FAspectRatio(1, 1))
7598               Вызывает Track->CodecInformation.SetCodecSpecifierRFC6381(Track->CodecSpecificDataHEVC.GetCodecSpecifierRFC6381(TEXT("hev1")))
7599               Записывает в bGotVideoFormat значение true
7601             Иначе
7603               Возвращает UEMEDIA_ERROR_FORMAT_ERROR
7606           Иначе
7606             Если (!Track->CodecSpecificDataHEVC.GetParsedSequenceParameterSets().IsEmpty())
7608               Объявляет — const ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet& sps = Track->CodecSpecificDataHEVC.GetParsedSequenceParameterSets()[0];
7609               Объявляет — int32 CropL, CropR, CropT, CropB;
7610               Вызывает sps.GetCrop(CropL, CropR, CropT, CropB)
7611               Вызывает Track->CodecInformation.SetResolution(FStreamCodecInformation::FResolution(sps.GetWidth() - CropL - CropR, sps.GetHeight() - CropT - CropB))
7612               Вызывает Track->CodecInformation.SetCrop(FStreamCodecInformation::FCrop(CropL, CropT, CropR, CropB))
7613               Объявляет — FStreamCodecInformation::FAspectRatio ar;
7614               Вызывает sps.GetAspect(ar.Width, ar.Height)
7615               Вызывает Track->CodecInformation.SetAspectRatio(ar)
7616               Вызывает Track->CodecInformation.SetFrameRate(sps.GetTiming().Denom ? FTimeFraction(sps.GetTiming().Num, sps.GetTiming().Denom) : FTimeFraction())
7617               Вызывает Track->CodecInformation.SetCodecSpecifierRFC6381(sps.GetRFC6381(TEXT("hvc1")))
7618               Вызывает Track->CodecInformation.SetCodec4CC(Utils::Make4CC('h','v','c','1'))
7619               Записывает в bGotVideoFormat значение true
7621             Иначе
7623               Возвращает UEMEDIA_ERROR_FORMAT_ERROR
7626         Иначе
7628           Возвращает UEMEDIA_ERROR_FORMAT_ERROR
7630         Выходит из ближайшего цикла или switch — break;
7632       Ветка FMP4Box::kBox_btrt
7634         Объявляет — const FMP4BoxBTRT* BTRTBox = static_cast<const FMP4BoxBTRT*>(SampleEntry);
7635         Записывает в Track->BitrateInfo.BufferSizeDB значение BTRTBox->GetBufferSizeDB()
7636         Записывает в Track->BitrateInfo.MaxBitrate значение BTRTBox->GetMaxBitrate()
7637         Записывает в Track->BitrateInfo.AvgBitrate значение BTRTBox->GetAverageBitrate()
7638         Выходит из ближайшего цикла или switch — break;
7640       Ветка FMP4Box::kBox_pasp
7642         Выходит из ближайшего цикла или switch — break;
7644       Ветка default
7646         Выходит из ближайшего цикла или switch — break;
7651   Если (bGotVideoFormat)
7653     Возвращает UEMEDIA_ERROR_OK
7656 Возвращает UEMEDIA_ERROR_FORMAT_ERROR
```

<a id="sym-441879"></a>

## Electra::FParserISO14496_12::ParseMP4ASampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7659 · function

```
UEMediaError Electra::FParserISO14496_12::ParseMP4ASampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4Box * SampleBox)
```

AST · строки 7659–7819

```
7661 Объявляет — auto HandleESDS = [PlayerSession, Track](const FMP4BoxAudioSampleEntry* AudioSampleEntry, const FMP4BoxESDS* ESDSBox, bool& bGotAudioFormat, bool& bIsSupported) -> bool { if (!ESDSBox) { bIsSupported = false; return false; } Track->CodecSpecificDataMP4A = ESDSBox->GetESDescriptor(); bool bOk = Track->CodecSpecificDataMP4A.Parse(); if (bOk) { // Is this AAC audio? if (Track->CodecSpecificDataMP4A.GetObjectTypeID() == MPEG::FESDescriptor::FObjectTypeID::MPEG4_Audio && Track->CodecSpecificDataMP4A.GetStreamType() == MPEG::FESDescriptor::FStreamType::AudioStream) { Track->CodecInformation.SetStreamType(EStreamType::Audio); Track->CodecInformation.SetCodec(FStreamCodecInformation::ECodec::AAC); Track->CodecInformation.SetCodec4CC(Utils::Make4CC('m','p','4','a')); Track->CodecInformation.SetStreamLanguageTag(Track->GetLanguageTag()); ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord ConfigRecord; if (ConfigRecord.ParseFrom(Track->CodecSpecificDataMP4A.GetCodecSpecificData().GetData(), Track->CodecSpecificDataMP4A.GetCodecSpecificData().Num())) { Track->CodecInformation.SetCodecSpecifierRFC6381(FString::Printf(TEXT("mp4a.40.%d"), ConfigRecord.ExtAOT ? ConfigRecord.ExtAOT : ConfigRecord.AOT)); Track->CodecInformation.SetSamplingRate(ConfigRecord.ExtSamplingFrequency ? ConfigRecord.ExtSamplingFrequency : ConfigRecord.SamplingRate); Track->CodecInformation.SetChannelConfiguration(ConfigRecord.ChannelConfiguration); Track->CodecInformation.SetNumberOfChannels(ElectraDecodersUtil::MPEG::AACUtils::GetNumberOfChannelsFromChannelConfiguration(ConfigRecord.ChannelConfiguration)); // We assume that all platforms can decode PS (parametric stereo). As such we change the channel count from mono to stereo // to convey the _decoded_ format, not the source format. if (ConfigRecord.ChannelConfiguration == 1 && ConfigRecord.PSSignal > 0) { Track->CodecInformation.SetNumberOfChannels(2); } Track->CodecInformation.GetExtras().Set(StreamCodecInformationOptions::SamplesPerBlock, FVariantValue(ConfigRecord.SBRSignal > 0 ? (int64)2048 : (int64)1024)); } // Typically an mp4a track will not have a 'btrt' box because the bitrate is stored in the DecoderConfigDescriptor. Track->BitrateInfo.BufferSizeDB = Track->CodecSpecificDataMP4A.GetBufferSize(); Track->BitrateInfo.MaxBitrate = Track->CodecSpecificDataMP4A.GetMaxBitrate(); Track->BitrateInfo.AvgBitrate = Track->CodecSpecificDataMP4A.GetAvgBitrate(); Track->CodecInformation.SetBitrate(Track->BitrateInfo.MaxBitrate); bGotAudioFormat = true; if (PlayerSession) { IPlayerStreamFilter* StreamFilter = PlayerSession->GetStreamFilter(); if (StreamFilter && !StreamFilter->CanDecodeStream(Track->CodecInformation)) { bIsSupported = false; } } } // Is this MPEG-1 audio? else if (Track->CodecSpecificDataMP4A.GetObjectTypeID() == MPEG::FESDescriptor::FObjectTypeID::MPEG1_Audio && Track->CodecSpecificDataMP4A.GetStreamType() == MPEG::FESDescriptor::FStreamType::AudioStream) { Track->CodecInformation.SetStreamType(EStreamType::Audio); Track->CodecInformation.SetCodec(FStreamCodecInformation::ECodec::Audio4CC); Track->CodecInformation.SetCodec4CC(Utils::Make4CC('m','p','g','a')); Track->CodecInformation.SetProfile(1); Track->CodecInformation.SetStreamLanguageTag(Track->GetLanguageTag()); Track->CodecInformation.SetCodecSpecifierRFC6381(FString::Printf(TEXT("mp4a.6b"))); Track->CodecInformation.SetSamplingRate((int32) AudioSampleEntry->GetSampleRate()); Track->CodecInformation.SetNumberOfChannels(AudioSampleEntry->GetChannelCount()); // Typically an mp4a track will not have a 'btrt' box because the bitrate is stored in the DecoderConfigDescriptor. Track->BitrateInfo.BufferSizeDB = Track->CodecSpecificDataMP4A.GetBufferSize(); Track->BitrateInfo.MaxBitrate = Track->CodecSpecificDataMP4A.GetMaxBitrate(); Track->BitrateInfo.AvgBitrate = Track->CodecSpecificDataMP4A.GetAvgBitrate(); Track->CodecInformation.SetBitrate(Track->BitrateInfo.MaxBitrate); bGotAudioFormat = true; if (PlayerSession) { IPlayerStreamFilter* StreamFilter = PlayerSession->GetStreamFilter(); if (StreamFilter && !StreamFilter->CanDecodeStream(Track->CodecInformation)) { bIsSupported = false; } } } else { // Not expected format. Ignore this track. bIsSupported = false; // Got the info, just not the format we want. bGotAudioFormat = true; } } return bOk; };
7756 Объявляет — const FMP4BoxAudioSampleEntry* AudioSampleEntry = static_cast<const FMP4BoxAudioSampleEntry*>(Track->STSDBox->GetChildBox(0));
7757 Вызывает check(AudioSampleEntry->GetNumberOfChildren() > 0)
7758 Если (AudioSampleEntry->GetNumberOfChildren() > 0)
7761   Объявляет — bool bGotAudioFormat = false;
7762   Объявляет — bool bIsSupported = true;
7764   Если (SampleBox && SampleBox->GetParentBox())
7766     Если (AudioSampleEntry->HaveFormatSpecificFlags())
7768       Вызывает Track->CodecInformation.GetExtras().Set(StreamCodecInformationOptions::FormatSpecificFlags, FVariantValue((int64) AudioSampleEntry->GetFormatSpecificFlags()))
7770     Вызывает AddExtraBoxToCodecInfo(Track->CodecInformation, SampleBox->GetParentBox(), FMP4Box::kBox_chan, StreamCodecInformationOptions::ChanBox)
7773   Цикл — for(int32 j=0, jMax=AudioSampleEntry->GetNumberOfChildren(); j<jMax; ++j)
7775     Объявляет — const FMP4Box* SampleEntry = AudioSampleEntry->GetChildBox(j);
7776     Выбор ветви — switch(SampleEntry->GetType())
7778       Ветка FMP4Box::kBox_esds
7780         Объявляет — const FMP4BoxESDS* ESDSBox = static_cast<const FMP4BoxESDS*>(AudioSampleEntry->GetChildBox(0));
7781         Объявляет — bool bOk = HandleESDS(AudioSampleEntry, ESDSBox, bGotAudioFormat, bIsSupported);
7782         Если (!bOk)
7784           Возвращает UEMEDIA_ERROR_FORMAT_ERROR
7786         Выходит из ближайшего цикла или switch — break;
7788       Ветка FMP4Box::kBox_wave
7790         Объявляет — const FMP4BoxESDS* ESDSBox = static_cast<const FMP4BoxESDS*>(AudioSampleEntry->FindBox(FMP4Box::kBox_esds, 1));
7791         Объявляет — bool bOk = HandleESDS(AudioSampleEntry, ESDSBox, bGotAudioFormat, bIsSupported);
7792         Если (!bOk)
7794           Возвращает UEMEDIA_ERROR_FORMAT_ERROR
7796         Выходит из ближайшего цикла или switch — break;
7798       Ветка FMP4Box::kBox_btrt
7800         Объявляет — const FMP4BoxBTRT* BTRTBox = static_cast<const FMP4BoxBTRT*>(SampleEntry);
7801         Записывает в Track->BitrateInfo.BufferSizeDB значение BTRTBox->GetBufferSizeDB()
7802         Записывает в Track->BitrateInfo.MaxBitrate значение BTRTBox->GetMaxBitrate()
7803         Записывает в Track->BitrateInfo.AvgBitrate значение BTRTBox->GetAverageBitrate()
7804         Выходит из ближайшего цикла или switch — break;
7806       Ветка default
7808         Выходит из ближайшего цикла или switch — break;
7813   Если (bGotAudioFormat)
7815     Возвращает bIsSupported ? UEMEDIA_ERROR_OK : UEMEDIA_ERROR_NOT_SUPPORTED
7818 Возвращает UEMEDIA_ERROR_FORMAT_ERROR
```

<a id="sym-441880"></a>

## Electra::FParserISO14496_12::ParseMP4ASampleType::__anona514a7280402

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7662 · function

```
bool Electra::FParserISO14496_12::ParseMP4ASampleType::__anona514a7280402(const FMP4BoxAudioSampleEntry* AudioSampleEntry, const FMP4BoxESDS* ESDSBox, bool& bGotAudioFormat, bool& bIsSupported)
```

Лямбда AST · строки 7662–7753

```
7661 Захват лямбды — [PlayerSession, Track]
7663 Если (!ESDSBox)
7665   Записывает в bIsSupported значение false
7666   Возвращает false
7668 Записывает в Track->CodecSpecificDataMP4A значение ESDSBox->GetESDescriptor()
7669 Объявляет — bool bOk = Track->CodecSpecificDataMP4A.Parse();
7670 Если (bOk)
7673   Если (Track->CodecSpecificDataMP4A.GetObjectTypeID() == MPEG::FESDescriptor::FObjectTypeID::MPEG4_Audio && Track->CodecSpecificDataMP4A.GetStreamType() == MPEG::FESDescriptor::FStreamType::AudioStream)
7676     Вызывает Track->CodecInformation.SetStreamType(EStreamType::Audio)
7677     Вызывает Track->CodecInformation.SetCodec(FStreamCodecInformation::ECodec::AAC)
7678     Вызывает Track->CodecInformation.SetCodec4CC(Utils::Make4CC('m','p','4','a'))
7679     Вызывает Track->CodecInformation.SetStreamLanguageTag(Track->GetLanguageTag())
7681     Объявляет — ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord ConfigRecord;
7682     Если (ConfigRecord.ParseFrom(Track->CodecSpecificDataMP4A.GetCodecSpecificData().GetData(), Track->CodecSpecificDataMP4A.GetCodecSpecificData().Num()))
7684       Вызывает Track->CodecInformation.SetCodecSpecifierRFC6381(FString::Printf(TEXT("mp4a.40.%d"), ConfigRecord.ExtAOT ? ConfigRecord.ExtAOT : ConfigRecord.AOT))
7685       Вызывает Track->CodecInformation.SetSamplingRate(ConfigRecord.ExtSamplingFrequency ? ConfigRecord.ExtSamplingFrequency : ConfigRecord.SamplingRate)
7686       Вызывает Track->CodecInformation.SetChannelConfiguration(ConfigRecord.ChannelConfiguration)
7687       Вызывает Track->CodecInformation.SetNumberOfChannels(ElectraDecodersUtil::MPEG::AACUtils::GetNumberOfChannelsFromChannelConfiguration(ConfigRecord.ChannelConfiguration))
7690       Если (ConfigRecord.ChannelConfiguration == 1 && ConfigRecord.PSSignal > 0)
7692         Вызывает Track->CodecInformation.SetNumberOfChannels(2)
7694       Вызывает Track->CodecInformation.GetExtras().Set(StreamCodecInformationOptions::SamplesPerBlock, FVariantValue(ConfigRecord.SBRSignal > 0 ? (int64)2048 : (int64)1024))
7698     Записывает в Track->BitrateInfo.BufferSizeDB значение Track->CodecSpecificDataMP4A.GetBufferSize()
7699     Записывает в Track->BitrateInfo.MaxBitrate значение Track->CodecSpecificDataMP4A.GetMaxBitrate()
7700     Записывает в Track->BitrateInfo.AvgBitrate значение Track->CodecSpecificDataMP4A.GetAvgBitrate()
7701     Вызывает Track->CodecInformation.SetBitrate(Track->BitrateInfo.MaxBitrate)
7703     Записывает в bGotAudioFormat значение true
7705     Если (PlayerSession)
7707       Объявляет — IPlayerStreamFilter* StreamFilter = PlayerSession->GetStreamFilter();
7708       Если (StreamFilter && !StreamFilter->CanDecodeStream(Track->CodecInformation))
7710         Записывает в bIsSupported значение false
7715   Иначе
7715     Если (Track->CodecSpecificDataMP4A.GetObjectTypeID() == MPEG::FESDescriptor::FObjectTypeID::MPEG1_Audio && Track->CodecSpecificDataMP4A.GetStreamType() == MPEG::FESDescriptor::FStreamType::AudioStream)
7718       Вызывает Track->CodecInformation.SetStreamType(EStreamType::Audio)
7719       Вызывает Track->CodecInformation.SetCodec(FStreamCodecInformation::ECodec::Audio4CC)
7720       Вызывает Track->CodecInformation.SetCodec4CC(Utils::Make4CC('m','p','g','a'))
7721       Вызывает Track->CodecInformation.SetProfile(1)
7722       Вызывает Track->CodecInformation.SetStreamLanguageTag(Track->GetLanguageTag())
7723       Вызывает Track->CodecInformation.SetCodecSpecifierRFC6381(FString::Printf(TEXT("mp4a.6b")))
7724       Вызывает Track->CodecInformation.SetSamplingRate((int32) AudioSampleEntry->GetSampleRate())
7725       Вызывает Track->CodecInformation.SetNumberOfChannels(AudioSampleEntry->GetChannelCount())
7728       Записывает в Track->BitrateInfo.BufferSizeDB значение Track->CodecSpecificDataMP4A.GetBufferSize()
7729       Записывает в Track->BitrateInfo.MaxBitrate значение Track->CodecSpecificDataMP4A.GetMaxBitrate()
7730       Записывает в Track->BitrateInfo.AvgBitrate значение Track->CodecSpecificDataMP4A.GetAvgBitrate()
7731       Вызывает Track->CodecInformation.SetBitrate(Track->BitrateInfo.MaxBitrate)
7733       Записывает в bGotAudioFormat значение true
7735       Если (PlayerSession)
7737         Объявляет — IPlayerStreamFilter* StreamFilter = PlayerSession->GetStreamFilter();
7738         Если (StreamFilter && !StreamFilter->CanDecodeStream(Track->CodecInformation))
7740           Записывает в bIsSupported значение false
7744     Иначе
7747       Записывает в bIsSupported значение false
7749       Записывает в bGotAudioFormat значение true
7752 Возвращает bOk
```

<a id="sym-441881"></a>

## Electra::FParserISO14496_12::ParseTX3GSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7821 · function

```
UEMediaError Electra::FParserISO14496_12::ParseTX3GSampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4Box * SampleBox)
```

AST · строки 7821–7841

```
7824 Если (ISubtitleDecoder::IsSupported(TEXT(""), TEXT("tx3g")))
7826   Объявляет — const FMP4BoxTX3GSampleEntry* SubtitleSampleEntry = static_cast<const FMP4BoxTX3GSampleEntry*>(Track->STSDBox->GetChildBox(0));
7828   Записывает в Track->CodecSpecificDataRAW значение SubtitleSampleEntry->GetRawBoxData()
7829   Вызывает Track->CodecInformation.SetStreamType(EStreamType::Subtitle)
7830   Вызывает Track->CodecInformation.SetCodec(FStreamCodecInformation::ECodec::TX3G)
7831   Вызывает Track->CodecInformation.SetCodec4CC(Utils::Make4CC('t','x','3','g'))
7832   Вызывает Track->CodecInformation.SetCodecSpecificData(Track->CodecSpecificDataRAW)
7833   Вызывает Track->CodecInformation.SetStreamLanguageTag(Track->GetLanguageTag())
7834   Вызывает Track->CodecInformation.SetCodecSpecifierRFC6381(TEXT("tx3g"))
7835   Вызывает Track->CodecInformation.SetResolution(FStreamCodecInformation::FResolution(SubtitleSampleEntry->GetWidth(), SubtitleSampleEntry->GetHeight()))
7836   Вызывает Track->CodecInformation.SetTranslation(FStreamCodecInformation::FTranslation(SubtitleSampleEntry->GetTranslationX(), SubtitleSampleEntry->GetTranslationY()))
7837   Вызывает Track->CodecInformation.SetFrameRate(FTimeFraction(1, SubtitleSampleEntry->GetTimescale()))
7838   Возвращает UEMEDIA_ERROR_OK
7840 Возвращает UEMEDIA_ERROR_NOT_SUPPORTED
```

<a id="sym-441882"></a>

## Electra::FParserISO14496_12::ParseWVTTSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7843 · function

```
UEMediaError Electra::FParserISO14496_12::ParseWVTTSampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4Box * SampleBox)
```

AST · строки 7843–7863

```
7846 Если (ISubtitleDecoder::IsSupported(TEXT(""), TEXT("wvtt")))
7848   Объявляет — const FMP4BoxWVTTSampleEntry* SubtitleSampleEntry = static_cast<const FMP4BoxWVTTSampleEntry*>(Track->STSDBox->GetChildBox(0));
7850   Записывает в Track->CodecSpecificDataRAW значение SubtitleSampleEntry->GetRawBoxData()
7851   Вызывает Track->CodecInformation.SetStreamType(EStreamType::Subtitle)
7852   Вызывает Track->CodecInformation.SetCodec(FStreamCodecInformation::ECodec::WebVTT)
7853   Вызывает Track->CodecInformation.SetCodec4CC(Utils::Make4CC('w','v','t','t'))
7854   Вызывает Track->CodecInformation.SetCodecSpecificData(Track->CodecSpecificDataRAW)
7855   Вызывает Track->CodecInformation.SetStreamLanguageTag(Track->GetLanguageTag())
7856   Вызывает Track->CodecInformation.SetCodecSpecifierRFC6381(TEXT("wvtt"))
7857   Вызывает Track->CodecInformation.SetResolution(FStreamCodecInformation::FResolution(SubtitleSampleEntry->GetWidth(), SubtitleSampleEntry->GetHeight()))
7858   Вызывает Track->CodecInformation.SetTranslation(FStreamCodecInformation::FTranslation(SubtitleSampleEntry->GetTranslationX(), SubtitleSampleEntry->GetTranslationY()))
7859   Вызывает Track->CodecInformation.SetFrameRate(FTimeFraction(1, SubtitleSampleEntry->GetTimescale()))
7860   Возвращает UEMEDIA_ERROR_OK
7862 Возвращает UEMEDIA_ERROR_NOT_SUPPORTED
```

<a id="sym-441883"></a>

## Electra::FParserISO14496_12::ParseSTPPSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7865 · function

```
UEMediaError Electra::FParserISO14496_12::ParseSTPPSampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4Box * SampleBox)
```

AST · строки 7865–7885

```
7868 Если (ISubtitleDecoder::IsSupported(TEXT(""), TEXT("stpp")))
7870   Объявляет — const FMP4BoxXMLSubtitleSampleEntry* SubtitleSampleEntry = static_cast<const FMP4BoxXMLSubtitleSampleEntry*>(Track->STSDBox->GetChildBox(0));
7872   Записывает в Track->CodecSpecificDataRAW значение SubtitleSampleEntry->GetRawBoxData()
7873   Вызывает Track->CodecInformation.SetStreamType(EStreamType::Subtitle)
7874   Вызывает Track->CodecInformation.SetCodec(FStreamCodecInformation::ECodec::TTML)
7875   Вызывает Track->CodecInformation.SetCodec4CC(Utils::Make4CC('s','t','p','p'))
7876   Вызывает Track->CodecInformation.SetCodecSpecificData(Track->CodecSpecificDataRAW)
7877   Вызывает Track->CodecInformation.SetStreamLanguageTag(Track->GetLanguageTag())
7878   Вызывает Track->CodecInformation.SetCodecSpecifierRFC6381(TEXT("stpp"))
7879   Вызывает Track->CodecInformation.SetResolution(FStreamCodecInformation::FResolution(SubtitleSampleEntry->GetWidth(), SubtitleSampleEntry->GetHeight()))
7880   Вызывает Track->CodecInformation.SetTranslation(FStreamCodecInformation::FTranslation(SubtitleSampleEntry->GetTranslationX(), SubtitleSampleEntry->GetTranslationY()))
7881   Вызывает Track->CodecInformation.SetFrameRate(FTimeFraction(1, SubtitleSampleEntry->GetTimescale()))
7882   Возвращает UEMEDIA_ERROR_OK
7884 Возвращает UEMEDIA_ERROR_NOT_SUPPORTED
```

<a id="sym-441884"></a>

## Electra::FParserISO14496_12::ParseTMCDSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7887 · function

```
UEMediaError Electra::FParserISO14496_12::ParseTMCDSampleType(IPlayerSessionServices * InPlayerSession,FTrack * InTrack,const FMP4Box * InSampleBox)
```

AST · строки 7887–7898

```
7889 Вызывает check(InSampleBox->GetType() == FMP4Box::kSample_tmcd)
7890 Объявляет — const FMP4BoxTimecodeSampleEntry* TMCDBox = static_cast<const FMP4BoxTimecodeSampleEntry*>(InSampleBox);
7892 Объявляет — const bool bDropFrame = TMCDBox->GetFlags() & FMP4BoxTimecodeSampleEntry::FFlags::DropFrame ? true : false;
7893 Объявляет — const FFrameRate FrameRate = bDropFrame ? FFrameRate(TMCDBox->GetTimeScale(), TMCDBox->GetFrameDuration()) : FFrameRate(TMCDBox->GetNumberOfFrames(), 1);
7895 Вызывает InTrack->CodecInformation.SetFrameRate(FTimeFraction(FrameRate.Numerator, FrameRate.Denominator))
7896 Вызывает InTrack->CodecInformation.SetCodec4CC(TMCDBox->GetType())
7897 Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-441885"></a>

## Electra::FParserISO14496_12::ReadTMCDSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7900 · function

```
UEMediaError Electra::FParserISO14496_12::ReadTMCDSample(IPlayerSessionServices * InPlayerSession,FTrack * InTrack,const FMP4Box * InSampleBox,FCancellationCheckDelegate InCheckCancellationDelegate)
```

AST · строки 7900–7967

```
7902 Если (!InPlayerSession || !InPlayerSession->GetManifestReader() || !InSampleBox)
7904   Возвращает UEMEDIA_ERROR_NOT_SUPPORTED
7908 Если (!InTrack || !InTrack->STCOBox || InTrack->STCOBox->GetNumberOfEntries() == 0 || !InTrack->STSCBox || InTrack->STSCBox->GetNumberOfEntries() == 0 || !InTrack->STSZBox)
7912   Возвращает UEMEDIA_ERROR_NOT_SUPPORTED
7915 Вызывает check(InSampleBox->GetType() == FMP4Box::kSample_tmcd)
7916 Объявляет — const FMP4BoxTimecodeSampleEntry* TMCDBox = static_cast<const FMP4BoxTimecodeSampleEntry*>(InSampleBox);
7920 Объявляет — const int64 ChunkOffset = InTrack->STCOBox->GetEntry(0);
7922 Объявляет — const uint32 SampleSizeInBytes = InTrack->STSZBox->GetSampleSize(0);
7924 Объявляет — const uint32 ChunkSize = SampleSizeInBytes;
7926 Объявляет — const FString ManifestURL = InPlayerSession->GetManifestReader()->GetURL();
7928 Объявляет — UtilsMP4::FMP4ChunkLoader ChunkLoader;
7931 Объявляет — const UtilsMP4::FMP4ChunkLoader::FCancellationCheckDelegate CancellationCheckDelegate = UtilsMP4::FMP4ChunkLoader::FCancellationCheckDelegate::CreateLambda([InCheckCancellationDelegate]() { return InCheckCancellationDelegate.Execute(); });
7937 Если (const TSharedPtrTS<FWaitableBuffer> ChunkData = ChunkLoader.LoadChunk(ChunkOffset, ChunkSize, InPlayerSession->GetHTTPManager(), InPlayerSession->GetHTTPResponseCache(), ManifestURL, CancellationCheckDelegate))
7939   Если (ChunkData.IsValid() && ChunkData->Num() >= SampleSizeInBytes)
7941     Объявляет — const uint32* Data = reinterpret_cast<const uint32*>(ChunkData->GetLinearReadData());
7945     Объявляет — const FFrameNumber FrameNumber(static_cast<int32>(MEDIA_FROM_BIG_ENDIAN(Data[0])));
7947     Объявляет — const bool bDropFrame = TMCDBox->GetFlags() & FMP4BoxTimecodeSampleEntry::FFlags::DropFrame ? true : false;
7948     Объявляет — const bool bRollover = TMCDBox->GetFlags() & FMP4BoxTimecodeSampleEntry::FFlags::Max24Hour ? true : false;
7950     Объявляет — const FFrameRate FrameRate = bDropFrame ? FFrameRate(TMCDBox->GetTimeScale(), TMCDBox->GetFrameDuration()) : FFrameRate(TMCDBox->GetNumberOfFrames(), 1);
7953     Объявляет — const double TimecodeInSeconds = FrameRate.AsSeconds(FFrameTime(FrameNumber));
7956     Записывает в InTrack->StartTimecode значение FTimecode(TimecodeInSeconds, FrameRate, bDropFrame, bRollover)
7959     Объявляет — const FVariantValue StartTimecodeValue(InTrack->StartTimecode->ToString());
7960     Объявляет — const FVariantValue StartTimecodeFrameRate(FrameRate.ToPrettyText().ToString());
7961     Вызывает InTrack->CodecInformation.GetExtras().Set(MediaInfoStartTimecodeValue, StartTimecodeValue)
7962     Вызывает InTrack->CodecInformation.GetExtras().Set(MediaInfoStartTimecodeFrameRate, StartTimecodeFrameRate)
7963     Возвращает UEMEDIA_ERROR_OK
7966 Возвращает UEMEDIA_ERROR_NOT_SUPPORTED
```

<a id="sym-441886"></a>

## Electra::FParserISO14496_12::ReadTMCDSample::__anona514a7280502

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7933 · function

```
Electra::FParserISO14496_12::ReadTMCDSample::__anona514a7280502()
```

Лямбда AST · строки 7933–7935

```
7932 Захват лямбды — [InCheckCancellationDelegate]
7934 Возвращает InCheckCancellationDelegate.Execute()
```

<a id="sym-441887"></a>

## Electra::FParserISO14496_12::ParseGenericSampleType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 7969 · function

```
UEMediaError Electra::FParserISO14496_12::ParseGenericSampleType(IPlayerSessionServices * PlayerSession,FTrack * Track,const FMP4BoxSTSD * STSDBox,const FMP4BoxFRMA * FRMABox)
```

AST · строки 7969–8112

```
7971 Если (Track && STSDBox)
7973   Объявляет — FStreamCodecInformation CodecInformation;
7974   Объявляет — TMap<FString, FVariant> Options;
7975   Выбор ветви — switch(STSDBox->GetSampleType())
7977     Ветка FMP4BoxSTSD::ESampleType::Video
7979       Объявляет — const FMP4BoxVisualSampleEntry* VisualSampleEntry = static_cast<const FMP4BoxVisualSampleEntry*>(STSDBox->GetChildBox(0));
7980       Если (!VisualSampleEntry)
7982         Возвращает UEMEDIA_ERROR_NOT_SUPPORTED
7984       Вызывает CodecInformation.SetStreamType(EStreamType::Video)
7985       Вызывает CodecInformation.SetCodec(FStreamCodecInformation::ECodec::Video4CC)
7986       Вызывает CodecInformation.SetCodec4CC(FRMABox ? FRMABox->GetDataFormat() : VisualSampleEntry->GetType())
7987       Вызывает CodecInformation.SetStreamLanguageTag(Track->GetLanguageTag())
7988       Вызывает CodecInformation.SetResolution(FStreamCodecInformation::FResolution(VisualSampleEntry->GetWidth(), VisualSampleEntry->GetHeight()))
7989       Вызывает CodecInformation.SetCodecSpecifierRFC6381(Utils::Printable4CC(CodecInformation.GetCodec4CC()))
7991       Если (Track->MDHDBox && Track->STTSBox && Track->STTSBox->GetNumTotalSamples())
7993         Объявляет — FTimeFraction Rate(Track->MDHDBox->GetTimescale(), Track->STTSBox->GetEntry(0).SampleDelta);
7994         Вызывает CodecInformation.SetFrameRate(Rate)
7997       Цикл — for(int32 i=0,iMax=VisualSampleEntry->GetNumberOfChildren(); i<iMax; ++i)
7999         Объявляет — const FMP4Box* SampleEntry = VisualSampleEntry->GetChildBox(i);
8000         Выбор ветви — switch(SampleEntry->GetType())
8002           Ветка FMP4Box::kBox_pasp
8004             Объявляет — const FMP4BoxPASP* PASP = static_cast<const FMP4BoxPASP*>(SampleEntry);
8005             Вызывает CodecInformation.SetAspectRatio(FStreamCodecInformation::FAspectRatio((int32)PASP->GetHSpacing(), (int32)PASP->GetVSpacing()))
8006             Выходит из ближайшего цикла или switch — break;
8008           Ветка FMP4Box::kBox_btrt
8010             Объявляет — const FMP4BoxBTRT* BTRTBox = static_cast<const FMP4BoxBTRT*>(SampleEntry);
8011             Записывает в Track->BitrateInfo.BufferSizeDB значение BTRTBox->GetBufferSizeDB()
8012             Записывает в Track->BitrateInfo.MaxBitrate значение BTRTBox->GetMaxBitrate()
8013             Записывает в Track->BitrateInfo.AvgBitrate значение BTRTBox->GetAverageBitrate()
8014             Выходит из ближайшего цикла или switch — break;
8016           Ветка default
8019             Объявляет — FString BoxName = Utils::Printable4CC(SampleEntry->GetType());
8020             Вызывает BoxName.Append(TEXT("_box"))
8021             Вызывает AddExtraBoxToCodecInfo(CodecInformation, SampleEntry, FName(*BoxName))
8022             Выходит из ближайшего цикла или switch — break;
8026       Вызывает CodecInformation.UpdateFromExtraBoxes()
8028       Если (PlayerSession)
8030         Объявляет — IPlayerStreamFilter* StreamFilter = PlayerSession->GetStreamFilter();
8031         Если (StreamFilter && StreamFilter->CanDecodeStream(CodecInformation))
8033           Записывает в Track->CodecInformation значение CodecInformation
8034           Возвращает UEMEDIA_ERROR_OK
8037       Выходит из ближайшего цикла или switch — break;
8039     Ветка FMP4BoxSTSD::ESampleType::Audio
8041       Объявляет — const FMP4BoxAudioSampleEntry* AudioSampleEntry = static_cast<const FMP4BoxAudioSampleEntry*>(STSDBox->GetChildBox(0));
8042       Если (!AudioSampleEntry)
8044         Возвращает UEMEDIA_ERROR_NOT_SUPPORTED
8047       Вызывает CodecInformation.SetStreamType(EStreamType::Audio)
8048       Вызывает CodecInformation.SetCodec(FStreamCodecInformation::ECodec::Audio4CC)
8049       Вызывает CodecInformation.SetCodec4CC(FRMABox ? FRMABox->GetDataFormat() : AudioSampleEntry->GetType())
8050       Вызывает CodecInformation.SetStreamLanguageTag(Track->GetLanguageTag())
8051       Вызывает CodecInformation.SetSamplingRate((int32) AudioSampleEntry->GetSampleRate())
8052       Вызывает CodecInformation.SetNumberOfChannels(AudioSampleEntry->GetChannelCount())
8053       Вызывает CodecInformation.SetCodecSpecifierRFC6381(Utils::Printable4CC(CodecInformation.GetCodec4CC()))
8055       Вызывает CodecInformation.GetExtras().Set(StreamCodecInformationOptions::SampleSize, FVariantValue((int64)AudioSampleEntry->GetSampleSize()))
8056       Если (AudioSampleEntry->HaveFormatSpecificFlags())
8058         Вызывает CodecInformation.GetExtras().Set(StreamCodecInformationOptions::FormatSpecificFlags, FVariantValue((int64) AudioSampleEntry->GetFormatSpecificFlags()))
8059         Вызывает CodecInformation.GetExtras().Set(StreamCodecInformationOptions::ConstBytesPerAudioPacket, FVariantValue((int64)AudioSampleEntry->GetConstBytesPerAudioPacket()))
8060         Вызывает CodecInformation.GetExtras().Set(StreamCodecInformationOptions::ConstLPCMFramesPerAudioPacket, FVariantValue((int64)AudioSampleEntry->GetConstLPCMFramesPerAudioPacket()))
8064       Цикл — for(int32 i=0,iMax=AudioSampleEntry->GetNumberOfChildren(); i<iMax; ++i)
8066         Объявляет — const FMP4Box* SampleEntry = AudioSampleEntry->GetChildBox(i);
8067         Выбор ветви — switch (SampleEntry->GetType())
8069           Ветка FMP4Box::kBox_btrt
8071             Объявляет — const FMP4BoxBTRT* BTRTBox = static_cast<const FMP4BoxBTRT*>(SampleEntry);
8072             Записывает в Track->BitrateInfo.BufferSizeDB значение BTRTBox->GetBufferSizeDB()
8073             Записывает в Track->BitrateInfo.MaxBitrate значение BTRTBox->GetMaxBitrate()
8074             Записывает в Track->BitrateInfo.AvgBitrate значение BTRTBox->GetAverageBitrate()
8075             Выходит из ближайшего цикла или switch — break;
8077           Ветка default
8080             Объявляет — FString BoxName = Utils::Printable4CC(SampleEntry->GetType());
8081             Вызывает BoxName.Append(TEXT("_box"))
8082             Вызывает AddExtraBoxToCodecInfo(CodecInformation, SampleEntry, FName(*BoxName))
8083             Выходит из ближайшего цикла или switch — break;
8087       Вызывает CodecInformation.UpdateFromExtraBoxes()
8089       Если (PlayerSession)
8091         Объявляет — IPlayerStreamFilter* StreamFilter = PlayerSession->GetStreamFilter();
8092         Если (StreamFilter && StreamFilter->CanDecodeStream(CodecInformation))
8094           Записывает в Track->CodecInformation значение CodecInformation
8095           Возвращает UEMEDIA_ERROR_OK
8098       Выходит из ближайшего цикла или switch — break;
8100     Ветка FMP4BoxSTSD::ESampleType::Subtitles
8102       Выходит из ближайшего цикла или switch — break;
8104     Ветка default
8106       Выходит из ближайшего цикла или switch — break;
8111 Возвращает UEMEDIA_ERROR_NOT_SUPPORTED
```

<a id="sym-441888"></a>

## Electra::FParserISO14496_12::PrepareTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8114 · function

```
UEMediaError Electra::FParserISO14496_12::PrepareTracks(IPlayerSessionServices * PlayerSession,TSharedPtrTS<const IParserISO14496_12> OptionalMP4InitSegment)
```

AST · строки 8114–8718

```
8116 Операция — delete ParsedTrackInfo
8117 Записывает в ParsedTrackInfo значение nullptr
8119 Если (!ParsedData || !ParsedData->GetRootBox())
8121   Возвращает UEMEDIA_ERROR_INSUFFICIENT_DATA
8124 Объявляет — TUniquePtr<FTrackInfo> NewParsedTrackInfo(new FTrackInfo);
8125 Если (!NewParsedTrackInfo)
8127   Возвращает UEMEDIA_ERROR_OOM
8130 Объявляет — const FMP4Box* MOOVBox = nullptr;
8131 Если (OptionalMP4InitSegment.IsValid())
8133   Объявляет — const FParserISO14496_12* InitSegParser = static_cast<const FParserISO14496_12*>(OptionalMP4InitSegment.Get());
8134   Вызывает check(InitSegParser->ParsedData)
8135   Если (InitSegParser->ParsedData && InitSegParser->ParsedData->GetCurrentMoovBox())
8137     Записывает в MOOVBox значение InitSegParser->ParsedData->GetCurrentMoovBox()
8139   Иначе
8144 Если (!MOOVBox)
8146   Записывает в MOOVBox значение ParsedData->GetCurrentMoovBox()
8148 Если (MOOVBox)
8152   Объявляет — const FMP4BoxMVHD* MVHDBox = static_cast<const FMP4BoxMVHD*>(MOOVBox->FindBox(FMP4Box::kBox_mvhd, 0));
8153   Объявляет — uint32 Timescale = 0;
8154   Если (MVHDBox)
8156     Вызывает NewParsedTrackInfo->SetMovieDuration(MVHDBox->GetDuration())
8157     Записывает в Timescale значение MVHDBox->GetTimescale()
8161   Объявляет — const FMP4BoxMVEX* MVEXBox = static_cast<const FMP4BoxMVEX*>(MOOVBox->FindBox(FMP4Box::kBox_mvex, 0));
8163   Цикл — for(int32 i=0, iMax=MOOVBox->GetNumberOfChildren(); i<iMax; ++i)
8165     Объявляет — const FMP4Box* Box = MOOVBox->GetChildBox(i);
8166     Выбор ветви — switch(Box->GetType())
8168       Ветка FMP4Box::kBox_trak
8170         Объявляет — TUniquePtr<FTrack> Track(new FTrack);
8171         Если (!Track)
8173           Возвращает UEMEDIA_ERROR_OOM
8176         Записывает в Track->MVHDBox значение MVHDBox
8177         Записывает в Track->ELSTBox значение static_cast<const FMP4BoxELST*>(Box->GetBoxPath(FMP4Box::kBox_edts, FMP4Box::kBox_elst))
8178         Записывает в Track->TKHDBox значение static_cast<const FMP4BoxTKHD*>(Box->GetBoxPath(FMP4Box::kBox_tkhd))
8179         Записывает в Track->MDIABox значение static_cast<const FMP4Box*> (Box->GetBoxPath(FMP4Box::kBox_mdia))
8180         Если (!Track->TKHDBox || !Track->MDIABox)
8182           Возвращает UEMEDIA_ERROR_FORMAT_ERROR
8184         Записывает в Track->MDHDBox значение static_cast<const FMP4BoxMDHD*>(Track->MDIABox->GetBoxPath(FMP4Box::kBox_mdhd))
8185         Записывает в Track->HDLRBox значение static_cast<const FMP4BoxHDLR*>(Track->MDIABox->GetBoxPath(FMP4Box::kBox_hdlr))
8186         Записывает в Track->STBLBox значение static_cast<const FMP4Box*> (Track->MDIABox->GetBoxPath(FMP4Box::kBox_minf, FMP4Box::kBox_stbl))
8187         Если (!Track->MDHDBox || !Track->HDLRBox || !Track->STBLBox)
8189           Возвращает UEMEDIA_ERROR_FORMAT_ERROR
8191         Записывает в Track->ELNGBox значение static_cast<const FMP4BoxELNG*>(Track->MDIABox->GetBoxPath(FMP4Box::kBox_elng))
8192         Записывает в Track->UDTABox значение static_cast<const FMP4BoxUDTA*>(Box->GetBoxPath(FMP4Box::kBox_udta))
8193         Записывает в Track->TREFBox значение static_cast<const FMP4BoxTREF*>(Box->GetBoxPath(FMP4Box::kBox_tref))
8198         Если (Track->ELSTBox)
8200           Объявляет — bool bHaveEmptyEdit = false;
8201           Объявляет — bool bHaveEmptyEditWarned = false;
8202           Объявляет — bool bHaveOffsetEdit = false;
8203           Объявляет — bool bHaveOffsetEditWarned = false;
8204           Цикл — for(int32 nEntry=0; nEntry<Track->ELSTBox->GetNumberOfEntries(); ++nEntry)
8206             Объявляет — const FMP4BoxELST::FEntry& ee = Track->ELSTBox->GetEntry(nEntry);
8208             Если (ee.MediaRateInteger == 1 && ee.MediaRateFraction == 0)
8211               Если (ee.MediaTime == -1)
8214                 Если (!bHaveEmptyEdit)
8217                   Записывает в bHaveEmptyEdit значение true
8222                 Иначе
8222                   Если (!bHaveEmptyEditWarned)
8225                     Записывает в bHaveEmptyEditWarned значение true
8226                     Вызывает UE_LOGF(LogElectraMP4Parser, Warning, "Found another empty edit in 'elst' box, ignoring")
8229               Иначе
8229                 Если (ee.MediaTime >= 0)
8233                   Если (!bHaveOffsetEdit)
8235                     Записывает в bHaveOffsetEdit значение true
8236                     Записывает в Track->CompositionTimeEditOffset значение ee.MediaTime
8238                   Иначе
8238                     Если (!bHaveOffsetEditWarned)
8240                       Записывает в bHaveOffsetEditWarned значение true
8241                       Вызывает UE_LOGF(LogElectraMP4Parser, Warning, "Found another media edit in 'elst' box, ignoring")
8250         Если (MVEXBox)
8252           Записывает в Track->TREXBox значение MVEXBox->FindTREXForTrackID(Track->TKHDBox->GetTrackID())
8257         Записывает в Track->STSDBox значение static_cast<const FMP4BoxSTSD*>(Track->STBLBox->GetBoxPath(FMP4Box::kBox_stsd))
8258         Если (!Track->STSDBox)
8260           Возвращает UEMEDIA_ERROR_FORMAT_ERROR
8264         Если (!Track->STSDBox->IsSupportedFormat())
8266           Переходит к следующей итерации — continue;
8270         Цикл — for(int32 j=0, jMax=Track->STBLBox->GetNumberOfChildren(); j<jMax; ++j)
8272           Объявляет — const FMP4Box* SampleInfoBox = Track->STBLBox->GetChildBox(j);
8273           Выбор ветви — switch(SampleInfoBox->GetType())
8275             Ветка FMP4Box::kBox_stts
8276               Записывает в Track->STTSBox значение static_cast<const FMP4BoxSTTS*>(SampleInfoBox)
8277               Выходит из ближайшего цикла или switch — break;
8278             Ветка FMP4Box::kBox_ctts
8279               Записывает в Track->CTTSBox значение static_cast<const FMP4BoxCTTS*>(SampleInfoBox)
8280               Выходит из ближайшего цикла или switch — break;
8281             Ветка FMP4Box::kBox_stsc
8282               Записывает в Track->STSCBox значение static_cast<const FMP4BoxSTSC*>(SampleInfoBox)
8283               Выходит из ближайшего цикла или switch — break;
8284             Ветка FMP4Box::kBox_stsz
8285               Записывает в Track->STSZBox значение static_cast<const FMP4BoxSTSZ*>(SampleInfoBox)
8286               Выходит из ближайшего цикла или switch — break;
8287             Ветка FMP4Box::kBox_stco
8288             Ветка FMP4Box::kBox_co64
8289               Записывает в Track->STCOBox значение static_cast<const FMP4BoxSTCO*>(SampleInfoBox)
8290               Выходит из ближайшего цикла или switch — break;
8291             Ветка FMP4Box::kBox_stss
8292               Записывает в Track->STSSBox значение static_cast<const FMP4BoxSTSS*>(SampleInfoBox)
8293               Выходит из ближайшего цикла или switch — break;
8294             Ветка default
8295               Выходит из ближайшего цикла или switch — break;
8299         Если (!Track->STTSBox || !Track->STSCBox || !Track->STSZBox || !Track->STCOBox)
8301           Возвращает UEMEDIA_ERROR_FORMAT_ERROR
8305         Если (Track->STSDBox->GetNumberOfChildren() != 1)
8307           Возвращает UEMEDIA_ERROR_FORMAT_ERROR
8310         Объявляет — bool bIsSupported = true;
8311         Объявляет — const FMP4Box* STSDFirstChildBox = Track->STSDBox->GetChildBox(0);
8312         Выбор ветви — switch(STSDFirstChildBox->GetType())
8314           Ветка FMP4Box::kSample_encv
8316             Объявляет — const FMP4BoxFRMA* FRMABox = static_cast<const FMP4BoxFRMA*>(STSDFirstChildBox->GetBoxPath(FMP4Box::kBox_sinf, FMP4Box::kBox_frma));
8317             Объявляет — const FMP4BoxSCHM* SCHMBox = static_cast<const FMP4BoxSCHM*>(STSDFirstChildBox->GetBoxPath(FMP4Box::kBox_sinf, FMP4Box::kBox_schm));
8318             Если (!FRMABox || !SCHMBox)
8320               Возвращает UEMEDIA_ERROR_FORMAT_ERROR
8323             Если (SCHMBox->GetSchemeType() != FMP4Box::kEncryptionScheme_cenc && SCHMBox->GetSchemeType() != FMP4Box::kEncryptionScheme_cbcs)
8325               Возвращает UEMEDIA_ERROR_FORMAT_ERROR
8328             Объявляет — UEMediaError Error = UEMEDIA_ERROR_FORMAT_ERROR;
8329             Если (FRMABox->GetDataFormat() == FMP4Box::kSample_avc1)
8331               Записывает в Error значение ParseAVCxSampleType(PlayerSession, Track.Get(), STSDFirstChildBox, 1)
8333             Иначе
8333               Если (FRMABox->GetDataFormat() == FMP4Box::kSample_avc3)
8335                 Записывает в Error значение ParseAVCxSampleType(PlayerSession, Track.Get(), STSDFirstChildBox, 3)
8337               Иначе
8337                 Если (FRMABox->GetDataFormat() == FMP4Box::kSample_hvc1 || FRMABox->GetDataFormat() == FMP4Box::kSample_hev1)
8339                   Записывает в Error значение ParseHVC1SampleType(PlayerSession, Track.Get(), STSDFirstChildBox)
8341                 Иначе
8343                   Возвращает UEMEDIA_ERROR_FORMAT_ERROR
8349             Если (Error != UEMEDIA_ERROR_OK)
8351               Возвращает Error
8354             Записывает в Track->SCHMBox значение SCHMBox
8355             Записывает в Track->TENCBox значение static_cast<const FMP4BoxTENC*>(STSDFirstChildBox->GetBoxPath(FMP4Box::kBox_sinf, FMP4Box::kBox_schi, FMP4Box::kBox_tenc))
8356             Записывает в Track->SAIZBox значение static_cast<const FMP4BoxSAIZ*>(Box->FindBox(FMP4Box::kBox_saiz, 4))
8357             Записывает в Track->SAIOBox значение static_cast<const FMP4BoxSAIO*>(Box->FindBox(FMP4Box::kBox_saio, 4))
8358             Записывает в Track->SENCBox значение static_cast<const FMP4BoxSENC*>(Box->FindBox(FMP4Box::kBox_senc, 4))
8359             Если (Track->SENCBox)
8361               Записывает в Error значение const_cast<FMP4BoxSENC*>(Track->SENCBox)->Parse(Track->TENCBox, Track->SAIZBox, Track->SAIOBox)
8362               Если (Error != UEMEDIA_ERROR_OK)
8364                 Возвращает Error
8367             Объявляет — TArray<const FMP4Box*> AllPSSHBoxes;
8368             Вызывает MOOVBox->GetAllBoxInstances(AllPSSHBoxes, FMP4Box::kBox_pssh)
8369             Цикл — for(int32 nPSSHs=0; nPSSHs<AllPSSHBoxes.Num(); ++nPSSHs)
8371               Вызывает Track->PSSHBoxesFromInit.Add(static_cast<const FMP4BoxPSSH*>(AllPSSHBoxes[nPSSHs]))
8373             Выходит из ближайшего цикла или switch — break;
8375           Ветка FMP4Box::kSample_enca
8377             Объявляет — const FMP4BoxFRMA* FRMABox = static_cast<const FMP4BoxFRMA*>(STSDFirstChildBox->GetBoxPath(FMP4Box::kBox_sinf, FMP4Box::kBox_frma));
8378             Объявляет — const FMP4BoxSCHM* SCHMBox = static_cast<const FMP4BoxSCHM*>(STSDFirstChildBox->GetBoxPath(FMP4Box::kBox_sinf, FMP4Box::kBox_schm));
8379             Если (!FRMABox || !SCHMBox)
8381               Возвращает UEMEDIA_ERROR_FORMAT_ERROR
8384             Если (SCHMBox->GetSchemeType() != FMP4Box::kEncryptionScheme_cenc && SCHMBox->GetSchemeType() != FMP4Box::kEncryptionScheme_cbcs)
8386               Возвращает UEMEDIA_ERROR_FORMAT_ERROR
8388             Объявляет — UEMediaError Error = UEMEDIA_ERROR_FORMAT_ERROR;
8389             Если (FRMABox->GetDataFormat() == FMP4Box::kSample_mp4a)
8392               Записывает в Error значение ParseMP4ASampleType(PlayerSession, Track.Get(), STSDFirstChildBox)
8393               Если (Error == UEMEDIA_ERROR_NOT_SUPPORTED)
8395                 Записывает в bIsSupported значение false
8397               Иначе
8397                 Если (Error != UEMEDIA_ERROR_OK)
8399                   Возвращает Error
8402             Иначе
8404               Записывает в Error значение ParseGenericSampleType(PlayerSession, Track.Get(), Track->STSDBox, FRMABox)
8405               Если (Error == UEMEDIA_ERROR_NOT_SUPPORTED)
8407                 Записывает в bIsSupported значение false
8409               Иначе
8409                 Если (Error != UEMEDIA_ERROR_OK)
8411                   Возвращает Error
8415             Записывает в Track->SCHMBox значение SCHMBox
8416             Записывает в Track->TENCBox значение static_cast<const FMP4BoxTENC*>(STSDFirstChildBox->GetBoxPath(FMP4Box::kBox_sinf, FMP4Box::kBox_schi, FMP4Box::kBox_tenc))
8417             Записывает в Track->SAIZBox значение static_cast<const FMP4BoxSAIZ*>(Box->FindBox(FMP4Box::kBox_saiz, 4))
8418             Записывает в Track->SAIOBox значение static_cast<const FMP4BoxSAIO*>(Box->FindBox(FMP4Box::kBox_saio, 4))
8419             Записывает в Track->SENCBox значение static_cast<const FMP4BoxSENC*>(Box->FindBox(FMP4Box::kBox_senc, 4))
8420             Если (Track->SENCBox)
8422               Записывает в Error значение const_cast<FMP4BoxSENC*>(Track->SENCBox)->Parse(Track->TENCBox, Track->SAIZBox, Track->SAIOBox)
8423               Если (Error != UEMEDIA_ERROR_OK)
8425                 Возвращает Error
8428             Объявляет — TArray<const FMP4Box*> AllPSSHBoxes;
8429             Вызывает MOOVBox->GetAllBoxInstances(AllPSSHBoxes, FMP4Box::kBox_pssh)
8430             Цикл — for(int32 nPSSHs=0; nPSSHs<AllPSSHBoxes.Num(); ++nPSSHs)
8432               Вызывает Track->PSSHBoxesFromInit.Add(static_cast<const FMP4BoxPSSH*>(AllPSSHBoxes[nPSSHs]))
8434             Выходит из ближайшего цикла или switch — break;
8436           Ветка FMP4Box::kSample_avc1
8437           Ветка FMP4Box::kSample_avc3
8439             Объявляет — UEMediaError Error = ParseAVCxSampleType(PlayerSession, Track.Get(), STSDFirstChildBox, STSDFirstChildBox->GetType() == FMP4Box::kSample_avc1 ? 1 : 3);
8445             Если (Error != UEMEDIA_ERROR_OK)
8447               Возвращает Error
8449             Выходит из ближайшего цикла или switch — break;
8451           Ветка FMP4Box::kSample_hvc1
8452           Ветка FMP4Box::kSample_hev1
8454             Объявляет — UEMediaError Error = ParseHVC1SampleType(PlayerSession, Track.Get(), STSDFirstChildBox);
8460             Если (Error != UEMEDIA_ERROR_OK)
8462               Возвращает Error
8464             Выходит из ближайшего цикла или switch — break;
8466           Ветка FMP4Box::kSample_mp4a
8468             Объявляет — UEMediaError Error = ParseMP4ASampleType(PlayerSession, Track.Get(), STSDFirstChildBox);
8469             Если (Error == UEMEDIA_ERROR_NOT_SUPPORTED)
8471               Записывает в bIsSupported значение false
8473             Иначе
8473               Если (Error != UEMEDIA_ERROR_OK)
8475                 Возвращает Error
8477             Выходит из ближайшего цикла или switch — break;
8479           Ветка FMP4Box::kSample_stpp
8481             Объявляет — UEMediaError Error = ParseSTPPSampleType(PlayerSession, Track.Get(), STSDFirstChildBox);
8482             Если (Error == UEMEDIA_ERROR_NOT_SUPPORTED)
8484               Записывает в bIsSupported значение false
8486             Иначе
8486               Если (Error != UEMEDIA_ERROR_OK)
8488                 Возвращает Error
8490             Выходит из ближайшего цикла или switch — break;
8492           Ветка FMP4Box::kSample_tx3g
8494             Объявляет — UEMediaError Error = ParseTX3GSampleType(PlayerSession, Track.Get(), STSDFirstChildBox);
8495             Если (Error == UEMEDIA_ERROR_NOT_SUPPORTED)
8497               Записывает в bIsSupported значение false
8499             Иначе
8499               Если (Error != UEMEDIA_ERROR_OK)
8501                 Возвращает Error
8503             Выходит из ближайшего цикла или switch — break;
8505           Ветка FMP4Box::kSample_wvtt
8507             Объявляет — UEMediaError Error = ParseWVTTSampleType(PlayerSession, Track.Get(), STSDFirstChildBox);
8508             Если (Error == UEMEDIA_ERROR_NOT_SUPPORTED)
8510               Записывает в bIsSupported значение false
8512             Иначе
8512               Если (Error != UEMEDIA_ERROR_OK)
8514                 Возвращает Error
8516             Выходит из ближайшего цикла или switch — break;
8518           Ветка FMP4Box::kSample_tmcd
8520             Объявляет — UEMediaError Error = ParseTMCDSampleType(PlayerSession, Track.Get(), STSDFirstChildBox);
8521             Если (Error == UEMEDIA_ERROR_NOT_SUPPORTED)
8523               Записывает в bIsSupported значение false
8525             Иначе
8525               Если (Error != UEMEDIA_ERROR_OK)
8527                 Возвращает Error
8529             Выходит из ближайшего цикла или switch — break;
8531           Ветка default
8533             Объявляет — UEMediaError Error = ParseGenericSampleType(PlayerSession, Track.Get(), Track->STSDBox, nullptr);
8534             Если (Error == UEMEDIA_ERROR_NOT_SUPPORTED)
8536               Записывает в bIsSupported значение false
8538             Иначе
8538               Если (Error != UEMEDIA_ERROR_OK)
8540                 Возвращает Error
8542             Выходит из ближайшего цикла или switch — break;
8547         Объявляет — TArray<const FMP4Box*> ListOfBoxes;
8548         Вызывает Track->STBLBox->GetAllBoxInstances(ListOfBoxes, FMP4Box::kBox_sgpd)
8549         Цикл — for(int32 nBox=0; nBox<ListOfBoxes.Num(); ++nBox)
8551           Вызывает Track->SGPDBoxes.Add(static_cast<const FMP4BoxSGPD*>(ListOfBoxes[nBox]))
8553         Вызывает ListOfBoxes.Empty()
8554         Вызывает Track->STBLBox->GetAllBoxInstances(ListOfBoxes, FMP4Box::kBox_sbgp)
8555         Цикл — for(int32 nBox=0; nBox<ListOfBoxes.Num(); ++nBox)
8557           Вызывает Track->SBGPBoxes.Add(static_cast<const FMP4BoxSBGP*>(ListOfBoxes[nBox]))
8561         Если (bIsSupported)
8563           Вызывает NewParsedTrackInfo->AddTrack(Track.Release())
8565         Выходит из ближайшего цикла или switch — break;
8567       Ветка default
8568         Выходит из ближайшего цикла или switch — break;
8574 Объявляет — const FMP4Box* MOOFBox = ParsedData->GetCurrentMoofBox();
8575 Если (MOOFBox)
8577   Цикл — for(int32 i = 0, iMax = MOOFBox->GetNumberOfChildren(); i < iMax; ++i)
8579     Объявляет — const FMP4Box* Box = MOOFBox->GetChildBox(i);
8580     Выбор ветви — switch(Box->GetType())
8582       Ветка FMP4Box::kBox_traf
8587         Объявляет — const FMP4BoxTFHD* TFHDBox = static_cast<const FMP4BoxTFHD*>(Box->FindBox(FMP4Box::kBox_tfhd, 0));
8588         Вызывает check(TFHDBox)
8589         Если (TFHDBox)
8591           Объявляет — FTrack* Track = NewParsedTrackInfo->GetTrackByID(TFHDBox->GetTrackID());
8593           Если (Track)
8596             Вызывает check(Track->TREXBox)
8597             Если (Track->TREXBox)
8599               Записывает в Track->MOOFBox значение MOOFBox
8600               Записывает в Track->TFHDBox значение TFHDBox
8601               Записывает в Track->TFDTBox значение static_cast<const FMP4BoxTFDT*>(Box->FindBox(FMP4Box::kBox_tfdt, 0))
8602               Объявляет — TArray<const FMP4Box*> ListOfBoxes;
8604               Вызывает Box->GetAllBoxInstances(ListOfBoxes, FMP4Box::kBox_trun)
8605               Цикл — for(int32 nBox=0; nBox<ListOfBoxes.Num(); ++nBox)
8607                 Вызывает Track->TRUNBoxes.Add(static_cast<const FMP4BoxTRUN*>(ListOfBoxes[nBox]))
8610               Вызывает ListOfBoxes.Empty()
8611               Вызывает Box->GetAllBoxInstances(ListOfBoxes, FMP4Box::kBox_sgpd)
8612               Цикл — for(int32 nBox=0; nBox<ListOfBoxes.Num(); ++nBox)
8614                 Вызывает Track->SGPDBoxes.Add(static_cast<const FMP4BoxSGPD*>(ListOfBoxes[nBox]))
8616               Вызывает ListOfBoxes.Empty()
8617               Вызывает Box->GetAllBoxInstances(ListOfBoxes, FMP4Box::kBox_sbgp)
8618               Цикл — for(int32 nBox=0; nBox<ListOfBoxes.Num(); ++nBox)
8620                 Вызывает Track->SBGPBoxes.Add(static_cast<const FMP4BoxSBGP*>(ListOfBoxes[nBox]))
8624               Записывает в Track->SAIZBox значение static_cast<const FMP4BoxSAIZ*>(Box->FindBox(FMP4Box::kBox_saiz, 0))
8625               Записывает в Track->SAIOBox значение static_cast<const FMP4BoxSAIO*>(Box->FindBox(FMP4Box::kBox_saio, 0))
8626               Записывает в Track->SENCBox значение static_cast<const FMP4BoxSENC*>(Box->FindBox(FMP4Box::kBox_senc, 0))
8629               Объявляет — TArray<const FMP4Box*> AllPSSHBoxes;
8630               Вызывает Track->PSSHBoxesFromInit.Empty()
8631               Если (MOOVBox)
8633                 Вызывает MOOVBox->GetAllBoxInstances(AllPSSHBoxes, FMP4Box::kBox_pssh)
8634                 Цикл — for(int32 nPSSHs=0; nPSSHs<AllPSSHBoxes.Num(); ++nPSSHs)
8636                   Вызывает Track->PSSHBoxesFromInit.Add(static_cast<const FMP4BoxPSSH*>(AllPSSHBoxes[nPSSHs]))
8638                 Вызывает AllPSSHBoxes.Empty()
8642               Вызывает MOOFBox->GetAllBoxInstances(AllPSSHBoxes, FMP4Box::kBox_pssh)
8643               Цикл — for(int32 nPSSHs=0; nPSSHs<AllPSSHBoxes.Num(); ++nPSSHs)
8645                 Вызывает Track->PSSHBoxes.Add(static_cast<const FMP4BoxPSSH*>(AllPSSHBoxes[nPSSHs]))
8648               Если (Track->SENCBox)
8650                 Объявляет — UEMediaError Error = const_cast<FMP4BoxSENC*>(Track->SENCBox)->Parse(Track->TENCBox, Track->SAIZBox, Track->SAIOBox);
8651                 Если (Error != UEMEDIA_ERROR_OK)
8653                   Возвращает Error
8658               Объявляет — TArray<const FMP4Box*> AllPRFTBoxes;
8659               Вызывает MOOFBox->GetParentBox()->GetAllBoxInstances(AllPRFTBoxes, FMP4Box::kBox_prft)
8660               Цикл — for(int32 nPRFTs=0; nPRFTs<AllPRFTBoxes.Num(); ++nPRFTs)
8662                 Объявляет — const FMP4BoxPRFT* PRFTBox = static_cast<const FMP4BoxPRFT*>(AllPRFTBoxes[nPRFTs]);
8663                 Если (PRFTBox->GetReferenceTrackID() == Track->GetID())
8665                   Объявляет — ITrack::FProducerReferenceTime prft;
8666                   Записывает в prft.NtpTimestamp значение PRFTBox->GetNtpTimestamp()
8667                   Записывает в prft.MediaTime значение PRFTBox->GetMediaTime()
8668                   Выбор ветви — switch(PRFTBox->GetFlags() & (8 | 16))
8670                     Ветка 0
8671                       Записывает в prft.Reference значение ITrack::FProducerReferenceTime::EReferenceType::Encoder
8672                       Выходит из ближайшего цикла или switch — break;
8673                     Ветка 8|16
8674                       Записывает в prft.Reference значение ITrack::FProducerReferenceTime::EReferenceType::Captured
8675                       Выходит из ближайшего цикла или switch — break;
8676                     Ветка 16
8677                       Записывает в prft.Reference значение ITrack::FProducerReferenceTime::EReferenceType::Application
8678                       Выходит из ближайшего цикла или switch — break;
8679                     Ветка default
8680                       Записывает в prft.Reference значение ITrack::FProducerReferenceTime::EReferenceType::Undefined
8681                       Выходит из ближайшего цикла или switch — break;
8683                   Вызывает Track->PRFTBoxes.Emplace(MoveTemp(prft))
8687             Иначе
8690               Возвращает UEMEDIA_ERROR_FORMAT_ERROR
8693           Иначе
8700         Иначе
8703           Возвращает UEMEDIA_ERROR_FORMAT_ERROR
8705         Выходит из ближайшего цикла или switch — break;
8707       Ветка default
8708         Выходит из ближайшего цикла или switch — break;
8714 Записывает в ParsedTrackInfo значение NewParsedTrackInfo.Release()
8717 Возвращает MOOVBox || MOOFBox || ParsedData->GetCurrentSidxBox() ? UEMEDIA_ERROR_OK : UEMEDIA_ERROR_FORMAT_ERROR
```

<a id="sym-441889"></a>

## Electra::FParserISO14496_12::ResolveTimecodeTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8720 · function

```
UEMediaError Electra::FParserISO14496_12::ResolveTimecodeTracks(IPlayerSessionServices * InPlayerSession,FCancellationCheckDelegate InCancellationCheckDelegate)
```

AST · строки 8720–8792

```
8722 Если (!ParsedData->ShouldParseTimecodeInfo())
8724   Возвращает UEMEDIA_ERROR_OK
8728 Цикл — for(int32 TrackIndex = 0; TrackIndex < ParsedTrackInfo->GetNumberOfTracks(); ++TrackIndex)
8730   Объявляет — FTrack* Track = ParsedTrackInfo->GetTrackByIndexMutable(TrackIndex);
8731   Если (Track && Track->CodecInformation.GetCodec4CC() == FMP4Box::kSample_tmcd)
8733     Вызывает ReadTMCDSample(InPlayerSession, Track, Track->STSDBox->FindBox(FMP4Box::kSample_tmcd), InCancellationCheckDelegate)
8738 Цикл — for(int32 TrackIndex = 0; TrackIndex < ParsedTrackInfo->GetNumberOfTracks(); ++TrackIndex)
8740   Объявляет — FTrack* Track = ParsedTrackInfo->GetTrackByIndexMutable(TrackIndex);
8741   Если (Track && Track->CodecInformation.IsVideoCodec() && Track->TREFBox)
8743     Объявляет — const TArray<int32>& TimecodeTrackIds = Track->TREFBox->GetTrackIdsForType(FMP4Box::kTrackRef_tmcd);
8744     Если (!TimecodeTrackIds.IsEmpty())
8746       Если (const FTrack* TimecodeTrack = ParsedTrackInfo->GetTrackByID(TimecodeTrackIds[0]))
8748         Если (TimecodeTrack->StartTimecode.IsSet())
8750           Записывает в Track->StartTimecode значение TimecodeTrack->StartTimecode
8751           Объявляет — FParamDict& TrackExtras = Track->CodecInformation.GetExtras();
8752           Вызывает TrackExtras.SetValueFrom(MediaInfoStartTimecodeValue, TimecodeTrack->CodecInformation.GetExtras())
8753           Вызывает TrackExtras.SetValueFrom(MediaInfoStartTimecodeFrameRate, TimecodeTrack->CodecInformation.GetExtras())
8761 Цикл — for(int32 TrackIndex = 0; TrackIndex < ParsedTrackInfo->GetNumberOfTracks(); ++TrackIndex)
8763   Объявляет — const FTrack* Track = ParsedTrackInfo->GetTrackByIndex(TrackIndex);
8764   Если (Track && Track->CodecInformation.GetCodec4CC() == FMP4Box::kSample_tmcd && Track->StartTimecode.IsSet())
8766     Объявляет — auto IsTimecodeTrackReferenced = [](const FTrackInfo* InTrackInfo, int32 InTimecodeTrackId) { for(int32 TrackIndex = 0; TrackIndex < InTrackInfo->GetNumberOfTracks(); ++TrackIndex) { const FTrack* Track = InTrackInfo->GetTrackByIndex(TrackIndex); if (Track && Track->CodecInformation.IsVideoCodec() && Track->TREFBox) { const TArray<int32>& TimecodeTrackIds = Track->TREFBox->GetTrackIdsForType(FMP4Box::kTrackRef_tmcd); if (TimecodeTrackIds.Contains(InTimecodeTrackId)) { return true; } } } return false; };
8783     Если (!IsTimecodeTrackReferenced(ParsedTrackInfo, Track->GetID()))
8785       Вызывает InPlayerSession->GetMediaInfoDictionary().SetValueFrom(MediaInfoStartTimecodeValue, Track->CodecInformation.GetExtras())
8786       Вызывает InPlayerSession->GetMediaInfoDictionary().SetValueFrom(MediaInfoStartTimecodeFrameRate, Track->CodecInformation.GetExtras())
8787       Выходит из ближайшего цикла или switch — break;
8791 Возвращает UEMEDIA_ERROR_OK
```

<a id="sym-441890"></a>

## Electra::FParserISO14496_12::ResolveTimecodeTracks::__anona514a7280602

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8767 · function

```
Electra::FParserISO14496_12::ResolveTimecodeTracks::__anona514a7280602(const FTrackInfo* InTrackInfo, int32 InTimecodeTrackId)
```

Лямбда AST · строки 8767–8781

```
8766 Захват лямбды — []
8768 Цикл — for(int32 TrackIndex = 0; TrackIndex < InTrackInfo->GetNumberOfTracks(); ++TrackIndex)
8770   Объявляет — const FTrack* Track = InTrackInfo->GetTrackByIndex(TrackIndex);
8771   Если (Track && Track->CodecInformation.IsVideoCodec() && Track->TREFBox)
8773     Объявляет — const TArray<int32>& TimecodeTrackIds = Track->TREFBox->GetTrackIdsForType(FMP4Box::kTrackRef_tmcd);
8774     Если (TimecodeTrackIds.Contains(InTimecodeTrackId))
8776       Возвращает true
8780 Возвращает false
```

<a id="sym-441891"></a>

## Electra::FParserISO14496_12::GetMovieDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8794 · function

```
TMediaOptionalValue<FTimeFraction> Electra::FParserISO14496_12::GetMovieDuration() const
```

AST · строки 8794–8797

```
8796 Возвращает ParsedTrackInfo ? ParsedTrackInfo->GetMovieDuration() : TMediaOptionalValue<FTimeFraction>()
```

<a id="sym-441892"></a>

## Electra::FParserISO14496_12::GetNumberOfTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8800 · function

```
int32 Electra::FParserISO14496_12::GetNumberOfTracks() const
```

AST · строки 8800–8803

```
8802 Возвращает ParsedTrackInfo ? ParsedTrackInfo->GetNumberOfTracks() : 0
```

<a id="sym-441893"></a>

## Electra::FParserISO14496_12::GetNumberOfSegmentIndices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8805 · function

```
int32 Electra::FParserISO14496_12::GetNumberOfSegmentIndices() const
```

AST · строки 8805–8810

```
8809 Возвращает ParsedData ? (ParsedData->GetCurrentSidxBox() ? 1 : 0) : 0
```

<a id="sym-441894"></a>

## Electra::FParserISO14496_12::GetNumberOfEventMessages

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8812 · function

```
int32 Electra::FParserISO14496_12::GetNumberOfEventMessages() const
```

AST · строки 8812–8815

```
8814 Возвращает ParsedData ? ParsedData->GetNumberOfEMSGBoxes() : 0
```

<a id="sym-441895"></a>

## Electra::FParserISO14496_12::GetTrackByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8818 · function

```
const FParserISO14496_12::ITrack * Electra::FParserISO14496_12::GetTrackByIndex(int32 Index) const
```

AST · строки 8818–8821

```
8820 Возвращает ParsedTrackInfo ? ParsedTrackInfo->GetTrackByIndex(Index) : nullptr
```

<a id="sym-441896"></a>

## Electra::FParserISO14496_12::GetTrackByTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8823 · function

```
const FParserISO14496_12::ITrack * Electra::FParserISO14496_12::GetTrackByTrackID(int32 TrackID) const
```

AST · строки 8823–8826

```
8825 Возвращает ParsedTrackInfo ? ParsedTrackInfo->GetTrackByID(TrackID) : nullptr
```

<a id="sym-441897"></a>

## Electra::FParserISO14496_12::GetSegmentIndexByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8828 · function

```
const FParserISO14496_12::ISegmentIndex * Electra::FParserISO14496_12::GetSegmentIndexByIndex(int32 Index) const
```

AST · строки 8828–8833

```
8832 Возвращает Index < GetNumberOfSegmentIndices() ? static_cast<FMP4BoxSIDX*>(ParsedData->GetCurrentSidxBox()) : nullptr
```

<a id="sym-441898"></a>

## Electra::FParserISO14496_12::GetEventMessageByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8835 · function

```
const FParserISO14496_12::IEventMessage * Electra::FParserISO14496_12::GetEventMessageByIndex(int32 Index) const
```

AST · строки 8835–8838

```
8837 Возвращает ParsedData ? static_cast<FMP4BoxEMSG*>(ParsedData->GetEMSGBox(Index)) : nullptr
```

<a id="sym-441899"></a>

## Electra::FParserISO14496_12::GetMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8840 · function

```
const IParserISO14496_12::IMetadata * Electra::FParserISO14496_12::GetMetadata(IParserISO14496_12::EBaseBoxType InFromBox) const
```

AST · строки 8840–8855

```
8843 Если (!ParsedData || (InFromBox == EBaseBoxType::Moov && !ParsedData->GetCurrentMoovBox()) || (InFromBox == EBaseBoxType::Moof && !ParsedData->GetCurrentMoofBox()))
8845   Возвращает nullptr
8848 Объявляет — const FMP4Box* Box = InFromBox == EBaseBoxType::Moov ? ParsedData->GetCurrentMoovBox() : ParsedData->GetCurrentMoofBox();
8849 Объявляет — const FMP4BoxMETA* Meta = Box ? static_cast<const FMP4BoxMETA*>(Box->GetBoxPath(FMP4Box::kBox_udta, FMP4Box::kBox_meta)) : nullptr;
8850 Если (!Meta)
8852   Записывает в Meta значение Box ? static_cast<const FMP4BoxMETA*>(Box->GetBoxPath(FMP4Box::kBox_meta)) : nullptr
8854 Возвращает Meta
```

<a id="sym-441900"></a>

## Electra::FParserISO14496_12::GetNumberOfBrands

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8857 · function

```
int32 Electra::FParserISO14496_12::GetNumberOfBrands() const
```

AST · строки 8857–8865

```
8859 Объявляет — const FMP4BoxFTYP* Box = static_cast<const FMP4BoxFTYP*>(ParsedData->GetCurrentStypBox() ? ParsedData->GetCurrentStypBox() : ParsedData->GetCurrentFtypBox());
8860 Если (Box)
8862   Возвращает Box->GetNumberOfBrands()
8864 Возвращает 0
```

<a id="sym-441901"></a>

## Electra::FParserISO14496_12::GetBrandByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8867 · function

```
IParserISO14496_12::FBrandType Electra::FParserISO14496_12::GetBrandByIndex(int32 Index) const
```

AST · строки 8867–8875

```
8869 Объявляет — const FMP4BoxFTYP* Box = static_cast<const FMP4BoxFTYP*>(ParsedData->GetCurrentStypBox() ? ParsedData->GetCurrentStypBox() : ParsedData->GetCurrentFtypBox());
8870 Если (Box)
8872   Возвращает Box->GetBrand(Index)
8874 Возвращает MAKE_MP4_BRAND(0,0,0,0)
```

<a id="sym-441902"></a>

## Electra::FParserISO14496_12::HasBrand

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8877 · function

```
bool Electra::FParserISO14496_12::HasBrand(const IParserISO14496_12::FBrandType InBrand) const
```

AST · строки 8877–8887

```
8879 Цикл — for(int32 i=0,iMax=GetNumberOfBrands(); i<iMax; ++i)
8881   Если (GetBrandByIndex(i) == InBrand)
8883     Возвращает true
8886 Возвращает false
```

<a id="sym-441903"></a>

## Electra::FParserISO14496_12::FAllTrackIterator::~FAllTrackIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8893 · function

```
Electra::FParserISO14496_12::FAllTrackIterator::~FAllTrackIterator()
```

Границы Ctags · строки 8893–8895

```
8894 Пустое тело функции.
```

<a id="sym-441904"></a>

## Electra::FParserISO14496_12::FAllTrackIterator::Current

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8897 · function

```
const IParserISO14496_12::ITrackIterator * Electra::FParserISO14496_12::FAllTrackIterator::Current() const
```

Возвращает результат CurrentIterator.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8897–8900

```
8899 Возвращает CurrentIterator.Get()
```

<a id="sym-441905"></a>

## Electra::FParserISO14496_12::FAllTrackIterator::Next

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8903 · function

```
bool Electra::FParserISO14496_12::FAllTrackIterator::Next()
```

Границы Ctags · строки 8903–8924

```
8905 Если (CurrentIterator.IsValid())
8907   Объявляет — UEMediaError err = CurrentIterator->Next();
8908   Если (err == UEMEDIA_ERROR_END_OF_STREAM)
8910     Вызывает NewlyReachedEOS.Add(CurrentIterator.Get())
8912   Вызывает CurrentIterator.Reset()
8913   Объявляет — int64 LowestFilePos = TNumericLimits<int64>::Max();
8914   Цикл — for(int32 nTrk = 0; nTrk < TrackIterators.Num(); ++nTrk)
8916     Если (!TrackIterators[nTrk]->IsAtEOS() && TrackIterators[nTrk]->GetSampleFileOffset() < LowestFilePos)
8918       Записывает в CurrentIterator значение TrackIterators[nTrk]
8919       Записывает в LowestFilePos значение CurrentIterator->GetSampleFileOffset()
8923 Возвращает CurrentIterator.IsValid()
```

<a id="sym-441906"></a>

## Electra::FParserISO14496_12::FAllTrackIterator::GetNewEOSTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8928 · function

```
void Electra::FParserISO14496_12::FAllTrackIterator::GetNewEOSTracks(TArray<const ITrackIterator * > & OutTracksThatNewlyReachedEOS) const
```

Выполняет присваивание OutTracksThatNewlyReachedEOS из NewlyReachedEOS. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 8928–8931

```
8930 Записывает в OutTracksThatNewlyReachedEOS значение NewlyReachedEOS
```

<a id="sym-441907"></a>

## Electra::FParserISO14496_12::FAllTrackIterator::ClearNewEOSTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8934 · function

```
void Electra::FParserISO14496_12::FAllTrackIterator::ClearNewEOSTracks()
```

Передаёт управление NewlyReachedEOS.Empty без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 8934–8937

```
8936 Вызывает NewlyReachedEOS.Empty()
```

<a id="sym-441908"></a>

## Electra::FParserISO14496_12::FAllTrackIterator::GetAllIterators

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8940 · function

```
void Electra::FParserISO14496_12::FAllTrackIterator::GetAllIterators(TArray<const ITrackIterator * > & OutIterators) const
```

Границы Ctags · строки 8940–8947

```
8942 Вызывает OutIterators.Empty()
8943 Цикл — for(int32 nTrk = 0; nTrk < TrackIterators.Num(); ++nTrk)
8945   Вызывает OutIterators.Add(TrackIterators[nTrk].Get())
```

<a id="sym-441909"></a>

## Electra::FParserISO14496_12::CreateAllTrackIteratorByFilePos

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8950 · function

```
TSharedPtrTS<IParserISO14496_12::IAllTrackIterator> Electra::FParserISO14496_12::CreateAllTrackIteratorByFilePos(int64 InFromFilePos) const
```

AST · строки 8950–8989

```
8952 Объявляет — TSharedPtrTS<FParserISO14496_12::FAllTrackIterator> ti = MakeShared<FParserISO14496_12::FAllTrackIterator, ESPMode::ThreadSafe>();
8954 Объявляет — int64 LowestFilePos = TNumericLimits<int64>::Max();
8955 Цикл — for(int32 nTrk = 0, nTrkMax = GetNumberOfTracks(); nTrk < nTrkMax; ++nTrk)
8957   Объявляет — const FTrack* Track = ParsedTrackInfo->GetTrackByIndex(nTrk);
8958   Вызывает check(Track)
8959   Объявляет — FTrackIterator* TrkIt = static_cast<FTrackIterator*>(Track->CreateIterator());
8960   Объявляет — TSharedPtrTS<ITrackIterator> SafeTrkIt(TrkIt);
8961   Вызывает ti->TrackIterators.Add(SafeTrkIt)
8962   Объявляет — UEMediaError err = TrkIt->StartAtFirstInternal();
8963   Если (err == UEMEDIA_ERROR_OK)
8965     Цикл с условием — while(TrkIt->GetSampleFileOffset() < InFromFilePos)
8967       Записывает в err значение TrkIt->Next()
8968       Если (err != UEMEDIA_ERROR_OK)
8970         Если (err == UEMEDIA_ERROR_END_OF_STREAM)
8972           Вызывает ti->NewlyReachedEOS.Add(TrkIt)
8974         Выходит из ближайшего цикла или switch — break;
8977     Если (err == UEMEDIA_ERROR_OK && (!ti->CurrentIterator.IsValid() || TrkIt->GetSampleFileOffset() < LowestFilePos))
8979       Записывает в LowestFilePos значение TrkIt->GetSampleFileOffset()
8980       Записывает в ti->CurrentIterator значение SafeTrkIt
8983   Иначе
8983     Если (err == UEMEDIA_ERROR_END_OF_STREAM)
8985       Вызывает ti->NewlyReachedEOS.Add(TrkIt)
8988 Возвращает ti
```

<a id="sym-441910"></a>

## Electra::FParserISO14496_12::CreateAllTrackIteratorForTrackIDs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 8991 · function

```
TSharedPtrTS<IParserISO14496_12::IAllTrackIterator> Electra::FParserISO14496_12::CreateAllTrackIteratorForTrackIDs(const TArray<uint32> & InTrackIDs) const
```

AST · строки 8991–9021

```
8993 Объявляет — TSharedPtrTS<FParserISO14496_12::FAllTrackIterator> ti = MakeShared<FParserISO14496_12::FAllTrackIterator, ESPMode::ThreadSafe>();
8995 Объявляет — int64 LowestFilePos = TNumericLimits<int64>::Max();
8996 Цикл — for(int32 nTrk=0, nTrkMax=InTrackIDs.Num(); nTrk<nTrkMax; ++nTrk)
8998   Объявляет — const FTrack* Track = ParsedTrackInfo->GetTrackByID(InTrackIDs[nTrk]);
8999   Если (!Track)
9001     Переходит к следующей итерации — continue;
9003   Объявляет — FTrackIterator* TrkIt = static_cast<FTrackIterator*>(Track->CreateIterator());
9004   Объявляет — TSharedPtrTS<ITrackIterator> SafeTrkIt(TrkIt);
9005   Вызывает ti->TrackIterators.Add(SafeTrkIt)
9006   Объявляет — UEMediaError err = TrkIt->StartAtFirstInternal();
9007   Если (err == UEMEDIA_ERROR_OK)
9009     Если (TrkIt->GetSampleFileOffset() < LowestFilePos)
9011       Записывает в LowestFilePos значение TrkIt->GetSampleFileOffset()
9012       Записывает в ti->CurrentIterator значение SafeTrkIt
9015   Иначе
9015     Если (err == UEMEDIA_ERROR_END_OF_STREAM)
9017       Вызывает ti->NewlyReachedEOS.Add(TrkIt)
9020 Возвращает ti
```

<a id="sym-441911"></a>

## Electra::IParserISO14496_12::CreateParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.cpp, строка 9026 · function

```
TSharedPtrTS<IParserISO14496_12> Electra::IParserISO14496_12::CreateParser()
```

AST · строки 9026–9029

```
9028 Возвращает MakeSharedTS<FParserISO14496_12>()
```

<a id="sym-441912"></a>

## Electra::IParserISO14496_12::~IParserISO14496_12

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 31 · prototype

```
Electra::IParserISO14496_12::~IParserISO14496_12()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441913"></a>

## Electra::IParserISO14496_12::IBoxCallback::~IBoxCallback

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 64 · prototype

```
Electra::IParserISO14496_12::IBoxCallback::~IBoxCallback()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441914"></a>

## Electra::IParserISO14496_12::IBoxCallback::OnFoundBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 88 · prototype

```
EParseContinuation Electra::IParserISO14496_12::IBoxCallback::OnFoundBox(FBoxType Box,int64 BoxSizeInBytes,int64 FileDataOffset,int64 BoxDataOffset)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441915"></a>

## Electra::IParserISO14496_12::IBoxCallback::OnEndOfBox

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 89 · prototype

```
EParseContinuation Electra::IParserISO14496_12::IBoxCallback::OnEndOfBox(FBoxType Box,int64 BoxSizeInBytes,int64 FileDataOffset,int64 BoxDataOffset)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441916"></a>

## Electra::IParserISO14496_12::CreateParser

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 93 · prototype

```
TSharedPtrTS<IParserISO14496_12> Electra::IParserISO14496_12::CreateParser()
```

[Разбор связанной реализации](symbols-0442.md#sym-441911)

<a id="sym-441917"></a>

## Electra::IParserISO14496_12::ParseHeader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 98 · prototype

```
UEMediaError Electra::IParserISO14496_12::ParseHeader(IGenericDataReader * DataReader,IBoxCallback * BoxParseCallback,IPlayerSessionServices * PlayerSession,const IParserISO14496_12 * OptionalInitSegment)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441918"></a>

## Electra::IParserISO14496_12::GetNumberOfBrands

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 107 · prototype

```
int32 Electra::IParserISO14496_12::GetNumberOfBrands() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441919"></a>

## Electra::IParserISO14496_12::GetBrandByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 108 · prototype

```
FBrandType Electra::IParserISO14496_12::GetBrandByIndex(int32 Index) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441920"></a>

## Electra::IParserISO14496_12::HasBrand

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 109 · prototype

```
bool Electra::IParserISO14496_12::HasBrand(const FBrandType InBrand) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441921"></a>

## Electra::IParserISO14496_12::PrepareTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 116 · prototype

```
UEMediaError Electra::IParserISO14496_12::PrepareTracks(IPlayerSessionServices * PlayerSession,TSharedPtrTS<const IParserISO14496_12> OptionalMP4InitSegment)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441922"></a>

## Electra::IParserISO14496_12::DECLARE_DELEGATE_RetVal

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 119 · prototype

```
Electra::IParserISO14496_12::DECLARE_DELEGATE_RetVal(bool,FCancellationCheckDelegate)
```

Явное объявление · строки 119–119

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCancellationCheckDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-441923"></a>

## Electra::IParserISO14496_12::ResolveTimecodeTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 120 · prototype

```
UEMediaError Electra::IParserISO14496_12::ResolveTimecodeTracks(IPlayerSessionServices * InPlayerSession,FCancellationCheckDelegate InCancellationCheckDelegate)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441924"></a>

## Electra::IParserISO14496_12::GetMovieDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 122 · prototype

```
TMediaOptionalValue<FTimeFraction> Electra::IParserISO14496_12::GetMovieDuration() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441925"></a>

## Electra::IParserISO14496_12::GetNumberOfTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 124 · prototype

```
int32 Electra::IParserISO14496_12::GetNumberOfTracks() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441926"></a>

## Electra::IParserISO14496_12::GetNumberOfSegmentIndices

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 126 · prototype

```
int32 Electra::IParserISO14496_12::GetNumberOfSegmentIndices() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441927"></a>

## Electra::IParserISO14496_12::GetNumberOfEventMessages

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 128 · prototype

```
int32 Electra::IParserISO14496_12::GetNumberOfEventMessages() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441928"></a>

## Electra::IParserISO14496_12::IMetadata::GetHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 133 · prototype

```
uint32 Electra::IParserISO14496_12::IMetadata::GetHandler() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441929"></a>

## Electra::IParserISO14496_12::IMetadata::GetReserved

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 134 · prototype

```
uint32 Electra::IParserISO14496_12::IMetadata::GetReserved(int32 InIndex0to2) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441930"></a>

## Electra::IParserISO14496_12::IMetadata::GetNumChildBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 135 · prototype

```
int32 Electra::IParserISO14496_12::IMetadata::GetNumChildBoxes() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441931"></a>

## Electra::IParserISO14496_12::IMetadata::GetChildBoxType

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 136 · prototype

```
uint32 Electra::IParserISO14496_12::IMetadata::GetChildBoxType(int32 InChildIndex) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441932"></a>

## Electra::IParserISO14496_12::IMetadata::GetChildBoxDataSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 137 · prototype

```
uint32 Electra::IParserISO14496_12::IMetadata::GetChildBoxDataSize(int32 InChildIndex) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441933"></a>

## Electra::IParserISO14496_12::IMetadata::GetChildBoxData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 138 · prototype

```
const void * Electra::IParserISO14496_12::IMetadata::GetChildBoxData(int32 InChildIndex) const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441934"></a>

## Electra::IParserISO14496_12::ITrackIterator::~ITrackIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 144 · prototype

```
Electra::IParserISO14496_12::ITrackIterator::~ITrackIterator()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441935"></a>

## Electra::IParserISO14496_12::ITrackIterator::StartAtTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 153 · prototype

```
UEMediaError Electra::IParserISO14496_12::ITrackIterator::StartAtTime(const FTimeValue & AtTime,ESearchMode SearchMode,bool bNeedSyncSample)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441936"></a>

## Electra::IParserISO14496_12::ITrackIterator::StartAtFirst

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 154 · prototype

```
UEMediaError Electra::IParserISO14496_12::ITrackIterator::StartAtFirst(bool bNeedSyncSample)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441937"></a>

## Electra::IParserISO14496_12::ITrackIterator::Next

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 155 · prototype

```
UEMediaError Electra::IParserISO14496_12::ITrackIterator::Next()
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441938"></a>

## Electra::IParserISO14496_12::ITrackIterator::IsAtEOS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 157 · prototype

```
bool Electra::IParserISO14496_12::ITrackIterator::IsAtEOS() const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441939"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetTrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 158 · prototype

```
const ITrack * Electra::IParserISO14496_12::ITrackIterator::GetTrack() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441940"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetBaseMediaDecodeTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 159 · prototype

```
int64 Electra::IParserISO14496_12::ITrackIterator::GetBaseMediaDecodeTime() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441941"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetSampleNumber

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 160 · prototype

```
uint32 Electra::IParserISO14496_12::ITrackIterator::GetSampleNumber() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441942"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetDTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 161 · prototype

```
int64 Electra::IParserISO14496_12::ITrackIterator::GetDTS() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441943"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 162 · prototype

```
int64 Electra::IParserISO14496_12::ITrackIterator::GetPTS() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441944"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 163 · prototype

```
int64 Electra::IParserISO14496_12::ITrackIterator::GetDuration() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441945"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 164 · prototype

```
uint32 Electra::IParserISO14496_12::ITrackIterator::GetTimescale() const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441946"></a>

## Electra::IParserISO14496_12::ITrackIterator::IsSyncSample

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 165 · prototype

```
bool Electra::IParserISO14496_12::ITrackIterator::IsSyncSample() const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441947"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetSampleSize

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 166 · prototype

```
int64 Electra::IParserISO14496_12::ITrackIterator::GetSampleSize() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441948"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetSampleFileOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 167 · prototype

```
int64 Electra::IParserISO14496_12::ITrackIterator::GetSampleFileOffset() const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441949"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetRawDTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 168 · prototype

```
int64 Electra::IParserISO14496_12::ITrackIterator::GetRawDTS() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441950"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetRawPTS

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 169 · prototype

```
int64 Electra::IParserISO14496_12::ITrackIterator::GetRawPTS() const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441951"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetCompositionTimeEdit

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 170 · prototype

```
int64 Electra::IParserISO14496_12::ITrackIterator::GetCompositionTimeEdit() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441952"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetEmptyEditOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 171 · prototype

```
int64 Electra::IParserISO14496_12::ITrackIterator::GetEmptyEditOffset() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441953"></a>

## Electra::IParserISO14496_12::ITrackIterator::GetEncryptionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 173 · prototype

```
bool Electra::IParserISO14496_12::ITrackIterator::GetEncryptionInfo(ElectraCDM::FMediaCDMSampleInfo & OutSampleEncryptionInfo) const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441954"></a>

## Electra::IParserISO14496_12::ITrack::~ITrack

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 217 · prototype

```
Electra::IParserISO14496_12::ITrack::~ITrack()
```

Явное объявление · строки 217–217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441955"></a>

## Electra::IParserISO14496_12::ITrack::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 219 · prototype

```
uint32 Electra::IParserISO14496_12::ITrack::GetID() const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441956"></a>

## Electra::IParserISO14496_12::ITrack::GetName

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 220 · prototype

```
FString Electra::IParserISO14496_12::ITrack::GetName() const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441957"></a>

## Electra::IParserISO14496_12::ITrack::GetNameFromHandler

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 221 · prototype

```
FString Electra::IParserISO14496_12::ITrack::GetNameFromHandler() const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441958"></a>

## Electra::IParserISO14496_12::ITrack::GetDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 222 · prototype

```
FTimeFraction Electra::IParserISO14496_12::ITrack::GetDuration() const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441959"></a>

## Electra::IParserISO14496_12::ITrack::CreateIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 224 · prototype

```
ITrackIterator * Electra::IParserISO14496_12::ITrack::CreateIterator() const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441960"></a>

## Electra::IParserISO14496_12::ITrack::GetCodecSpecificData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 226 · prototype

```
const TArray<uint8> Electra::IParserISO14496_12::ITrack::GetCodecSpecificData() const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441961"></a>

## Electra::IParserISO14496_12::ITrack::GetCodecSpecificDataRAW

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 227 · prototype

```
const TArray<uint8> Electra::IParserISO14496_12::ITrack::GetCodecSpecificDataRAW() const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441962"></a>

## Electra::IParserISO14496_12::ITrack::GetCodecInformation

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 228 · prototype

```
const FStreamCodecInformation Electra::IParserISO14496_12::ITrack::GetCodecInformation() const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441963"></a>

## Electra::IParserISO14496_12::ITrack::GetBitrateInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 229 · prototype

```
const FBitrateInfo Electra::IParserISO14496_12::ITrack::GetBitrateInfo() const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441964"></a>

## Electra::IParserISO14496_12::ITrack::GetLanguageTag

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 230 · prototype

```
const BCP47::FLanguageTag & Electra::IParserISO14496_12::ITrack::GetLanguageTag() const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441965"></a>

## Electra::IParserISO14496_12::ITrack::GetEncryptionInfo

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 231 · prototype

```
bool Electra::IParserISO14496_12::ITrack::GetEncryptionInfo(FEncryptionInfo & OutEncryptionInfo) const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441966"></a>

## Electra::IParserISO14496_12::ITrack::GetPSSHBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 232 · prototype

```
void Electra::IParserISO14496_12::ITrack::GetPSSHBoxes(TArray<TArray<uint8>> & OutBoxes,bool bFromMOOV,bool bFromMOOF) const
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441967"></a>

## Electra::IParserISO14496_12::ITrack::GetPRFTBoxes

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 233 · prototype

```
void Electra::IParserISO14496_12::ITrack::GetPRFTBoxes(TArray<FProducerReferenceTime> & OutBoxes) const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441968"></a>

## Electra::IParserISO14496_12::IAllTrackIterator::~IAllTrackIterator

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 240 · prototype

```
Electra::IParserISO14496_12::IAllTrackIterator::~IAllTrackIterator()
```

Явное объявление · строки 240–240

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441969"></a>

## Electra::IParserISO14496_12::IAllTrackIterator::Current

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 242 · prototype

```
const ITrackIterator * Electra::IParserISO14496_12::IAllTrackIterator::Current() const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441970"></a>

## Electra::IParserISO14496_12::IAllTrackIterator::Next

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 244 · prototype

```
bool Electra::IParserISO14496_12::IAllTrackIterator::Next()
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441971"></a>

## Electra::IParserISO14496_12::IAllTrackIterator::GetNewEOSTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 246 · prototype

```
void Electra::IParserISO14496_12::IAllTrackIterator::GetNewEOSTracks(TArray<const ITrackIterator * > & OutTracksThatNewlyReachedEOS) const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441972"></a>

## Electra::IParserISO14496_12::IAllTrackIterator::ClearNewEOSTracks

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 248 · prototype

```
void Electra::IParserISO14496_12::IAllTrackIterator::ClearNewEOSTracks()
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441973"></a>

## Electra::IParserISO14496_12::IAllTrackIterator::GetAllIterators

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 250 · prototype

```
void Electra::IParserISO14496_12::IAllTrackIterator::GetAllIterators(TArray<const ITrackIterator * > & OutIterators) const
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441974"></a>

## Electra::IParserISO14496_12::ISegmentIndex::~ISegmentIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 267 · prototype

```
Electra::IParserISO14496_12::ISegmentIndex::~ISegmentIndex()
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441975"></a>

## Electra::IParserISO14496_12::ISegmentIndex::GetEarliestPresentationTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 268 · prototype

```
uint64 Electra::IParserISO14496_12::ISegmentIndex::GetEarliestPresentationTime() const
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441976"></a>

## Electra::IParserISO14496_12::ISegmentIndex::GetFirstOffset

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 269 · prototype

```
uint64 Electra::IParserISO14496_12::ISegmentIndex::GetFirstOffset() const
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441977"></a>

## Electra::IParserISO14496_12::ISegmentIndex::GetReferenceID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 270 · prototype

```
uint32 Electra::IParserISO14496_12::ISegmentIndex::GetReferenceID() const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441978"></a>

## Electra::IParserISO14496_12::ISegmentIndex::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 271 · prototype

```
uint32 Electra::IParserISO14496_12::ISegmentIndex::GetTimescale() const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441979"></a>

## Electra::IParserISO14496_12::ISegmentIndex::GetNumEntries

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 272 · prototype

```
int32 Electra::IParserISO14496_12::ISegmentIndex::GetNumEntries() const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441980"></a>

## Electra::IParserISO14496_12::ISegmentIndex::GetEntry

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 273 · prototype

```
const FEntry & Electra::IParserISO14496_12::ISegmentIndex::GetEntry(int32 Index) const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441981"></a>

## Electra::IParserISO14496_12::IEventMessage::~IEventMessage

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 279 · prototype

```
Electra::IParserISO14496_12::IEventMessage::~IEventMessage()
```

Явное объявление · строки 279–279

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441982"></a>

## Electra::IParserISO14496_12::IEventMessage::GetVersion

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 280 · prototype

```
int32 Electra::IParserISO14496_12::IEventMessage::GetVersion() const
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441983"></a>

## Electra::IParserISO14496_12::IEventMessage::GetSchemeIdUri

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 281 · prototype

```
const FString & Electra::IParserISO14496_12::IEventMessage::GetSchemeIdUri() const
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441984"></a>

## Electra::IParserISO14496_12::IEventMessage::GetValue

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 282 · prototype

```
const FString & Electra::IParserISO14496_12::IEventMessage::GetValue() const
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441985"></a>

## Electra::IParserISO14496_12::IEventMessage::GetTimescale

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 283 · prototype

```
uint32 Electra::IParserISO14496_12::IEventMessage::GetTimescale() const
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441986"></a>

## Electra::IParserISO14496_12::IEventMessage::GetPresentationTimeDelta

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 284 · prototype

```
uint32 Electra::IParserISO14496_12::IEventMessage::GetPresentationTimeDelta() const
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441987"></a>

## Electra::IParserISO14496_12::IEventMessage::GetPresentationTime

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 285 · prototype

```
uint64 Electra::IParserISO14496_12::IEventMessage::GetPresentationTime() const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441988"></a>

## Electra::IParserISO14496_12::IEventMessage::GetEventDuration

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 286 · prototype

```
uint32 Electra::IParserISO14496_12::IEventMessage::GetEventDuration() const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441989"></a>

## Electra::IParserISO14496_12::IEventMessage::GetID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 287 · prototype

```
uint32 Electra::IParserISO14496_12::IEventMessage::GetID() const
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441990"></a>

## Electra::IParserISO14496_12::IEventMessage::GetMessageData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 288 · prototype

```
const TArray<uint8> & Electra::IParserISO14496_12::IEventMessage::GetMessageData() const
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441991"></a>

## Electra::IParserISO14496_12::GetMetadata

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 297 · prototype

```
const IMetadata * Electra::IParserISO14496_12::GetMetadata(EBaseBoxType InFromBox) const
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441992"></a>

## Electra::IParserISO14496_12::CreateAllTrackIteratorByFilePos

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 299 · prototype

```
TSharedPtrTS<IAllTrackIterator> Electra::IParserISO14496_12::CreateAllTrackIteratorByFilePos(int64 InFromFilePos) const
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441993"></a>

## Electra::IParserISO14496_12::CreateAllTrackIteratorForTrackIDs

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 301 · prototype

```
TSharedPtrTS<IAllTrackIterator> Electra::IParserISO14496_12::CreateAllTrackIteratorForTrackIDs(const TArray<uint32> & InTrackIDs) const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441994"></a>

## Electra::IParserISO14496_12::GetTrackByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 303 · prototype

```
const ITrack * Electra::IParserISO14496_12::GetTrackByIndex(int32 Index) const
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441995"></a>

## Electra::IParserISO14496_12::GetTrackByTrackID

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 304 · prototype

```
const ITrack * Electra::IParserISO14496_12::GetTrackByTrackID(int32 TrackID) const
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441996"></a>

## Electra::IParserISO14496_12::GetSegmentIndexByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 306 · prototype

```
const ISegmentIndex * Electra::IParserISO14496_12::GetSegmentIndexByIndex(int32 Index) const
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441997"></a>

## Electra::IParserISO14496_12::GetEventMessageByIndex

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12.h, строка 308 · prototype

```
const IEventMessage * Electra::IParserISO14496_12::GetEventMessageByIndex(int32 Index) const
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-441998"></a>

## Electra::FMP4StaticDataReader::FMP4StaticDataReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12_Utils.h, строка 16 · prototype

```
Electra::FMP4StaticDataReader::FMP4StaticDataReader()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-441999"></a>

## Electra::FMP4StaticDataReader::~FMP4StaticDataReader

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12_Utils.h, строка 17 · prototype

```
Electra::FMP4StaticDataReader::~FMP4StaticDataReader()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-442000"></a>

## Electra::FMP4StaticDataReader::SetParseData

Plugins/Media/ElectraPlayer/Source/ElectraPlayerRuntime/Private/Runtime/Demuxer/ParserISO14496-12_Utils.h, строка 18 · function

```
void Electra::FMP4StaticDataReader::SetParseData(TSharedPtrTS<FWaitableBuffer> InResponseBuffer)
```

AST · строки 18–24

```
20 Записывает в ResponseBuffer значение InResponseBuffer
21 Записывает в DataSize значение ResponseBuffer->Num()
22 Записывает в Data значение (const uint8*)ResponseBuffer->GetLinearReadData()
23 Записывает в CurrentOffset значение 0
```

