# Записи 432001–433000

[По модулям](README.md) · [Предыдущий том](symbols-0432.md) · [Следующий том](symbols-0434.md)

<a id="sym-432001"></a>

## FAvidDNxHDVideoDecoderElectraFactory::GetName

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 355 · function

```
FString FAvidDNxHDVideoDecoderElectraFactory::GetName() const
```

AST · строки 355–356

```
356 Возвращает FString(TEXT("DNxHR"))
```

<a id="sym-432002"></a>

## FAvidDNxHDVideoDecoderElectraFactory::GetVersion

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 357 · function

```
FString FAvidDNxHDVideoDecoderElectraFactory::GetVersion() const
```

AST · строки 357–358

```
358 Возвращает (FString())
```

<a id="sym-432003"></a>

## FAvidDNxHDVideoDecoderElectraFactory::GetImplementation

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 359 · function

```
FString FAvidDNxHDVideoDecoderElectraFactory::GetImplementation() const
```

AST · строки 359–360

```
360 Возвращает (FString())
```

<a id="sym-432004"></a>

## FAvidDNxHDVideoDecoderElectraFactory::GetVendor

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 361 · function

```
FString FAvidDNxHDVideoDecoderElectraFactory::GetVendor() const
```

AST · строки 361–362

```
362 Возвращает (FString(TEXT("Avid")))
```

<a id="sym-432005"></a>

## FElectraMediaAvidDNxHDDecoder::Startup

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 379 · function

```
void FElectraMediaAvidDNxHDDecoder::Startup()
```

AST · строки 379–412

```
382 Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
385 Записывает в FElectraMediaAvidDNxHDDecoder_Windows::LibHandleDNx значение FPlatformProcess::GetDllHandle(TEXT("DNxHR.dll"))
386 Если (!FElectraMediaAvidDNxHDDecoder_Windows::LibHandleDNx)
388   Вызывает UE_LOGF(LogAvidDNxHDElectraDecoder, Error, "Failed to load required library. Plug-in will not be functional.")
389   Завершает вызов без значения
399 Объявляет — int Result = DNX_Initialize();
400 Если (Result != DNX_NO_ERROR)
402   Вызывает UE_LOGF(LogAvidDNxHDElectraDecoder, Error, "DNX_Initialize() returned error %d. Plug-in will not be functional.", Result)
403   Завершает вызов без значения
407 Вызывает check(!FAvidDNxHDVideoDecoderElectraFactory::Self.IsValid())
408 Записывает в FAvidDNxHDVideoDecoderElectraFactory::Self значение MakeShared<FAvidDNxHDVideoDecoderElectraFactory, ESPMode::ThreadSafe>()
410 Вызывает IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FAvidDNxHDVideoDecoderElectraFactory::Self.Get())
411 Записывает в FElectraMediaAvidDNxHDDecoder_Windows::bWasRegistered значение true
```

<a id="sym-432006"></a>

## FElectraMediaAvidDNxHDDecoder::Shutdown

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 414 · function

```
void FElectraMediaAvidDNxHDDecoder::Shutdown()
```

AST · строки 414–434

```
416 Если (FElectraMediaAvidDNxHDDecoder_Windows::bWasRegistered)
418   Вызывает DNX_Finalize()
419   Записывает в FElectraMediaAvidDNxHDDecoder_Windows::bWasRegistered значение false
420   Вызывает IModularFeatures::Get().UnregisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FAvidDNxHDVideoDecoderElectraFactory::Self.Get())
421   Вызывает FAvidDNxHDVideoDecoderElectraFactory::Self.Reset()
424 Если (FElectraMediaAvidDNxHDDecoder_Windows::LibHandleDNx)
426   Вызывает FPlatformProcess::FreeDllHandle(FElectraMediaAvidDNxHDDecoder_Windows::LibHandleDNx)
427   Записывает в FElectraMediaAvidDNxHDDecoder_Windows::LibHandleDNx значение nullptr
429 Если (FElectraMediaAvidDNxHDDecoder_Windows::LibHandleDNxUncompressed)
431   Вызывает FPlatformProcess::FreeDllHandle(FElectraMediaAvidDNxHDDecoder_Windows::LibHandleDNxUncompressed)
432   Записывает в FElectraMediaAvidDNxHDDecoder_Windows::LibHandleDNxUncompressed значение nullptr
```

<a id="sym-432007"></a>

## FVideoDecoderAvidDNxHDElectra::FVideoDecoderAvidDNxHDElectra

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 440 · function

```
FVideoDecoderAvidDNxHDElectra::FVideoDecoderAvidDNxHDElectra(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST с фрагментами · строки 440–458

```
441 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
444 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid(InitialCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>());
445 Записывает в AspectW значение (int32) vid.AspectRatioW
446 Записывает в AspectH значение (int32) vid.AspectRatioH
448 Записывает в DisplayWidth значение (int32) vid.Width
449 Записывает в DisplayHeight значение (int32) vid.Height
450 Записывает в DecodedWidth значение DisplayWidth
451 Записывает в DecodedHeight значение DisplayHeight
454 Записывает в DesiredNumberOfDecoderThreads значение 8
456 Записывает в MaxOutputBuffers значение (uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InitialCreationOptions, TEXT("max_output_buffers"), 5)
457 Обновляет MaxOutputBuffers операцией += с kElectraDecoderPipelineExtraFrames
```

<a id="sym-432008"></a>

## FVideoDecoderAvidDNxHDElectra::~FVideoDecoderAvidDNxHDElectra

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 460 · function

```
FVideoDecoderAvidDNxHDElectra::~FVideoDecoderAvidDNxHDElectra()
```

AST · строки 460–466

```
463 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
465 Вызывает Close()
```

<a id="sym-432009"></a>

## FVideoDecoderAvidDNxHDElectra::GetFeatures

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 468 · function

```
void FVideoDecoderAvidDNxHDElectra::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 468–471

```
470 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-432010"></a>

## FVideoDecoderAvidDNxHDElectra::GetError

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 473 · function

```
IElectraDecoder::FError FVideoDecoderAvidDNxHDElectra::GetError() const
```

AST · строки 473–476

```
475 Возвращает LastError
```

<a id="sym-432011"></a>

## FVideoDecoderAvidDNxHDElectra::PostError

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 478 · function

```
bool FVideoDecoderAvidDNxHDElectra::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 478–487

```
480 Записывает в LastError.Code значение Code
481 Записывает в LastError.SdkCode значение ApiReturnValue
482 Записывает в LastError.Message значение MoveTemp(Message)
483 Ветка препроцессора — #if 0
484   Объявляет — void DNX_GetErrorString(int errorCode, char* errorStrPtr /*Pointer to a buffer which receives an error description string. Buffer should be at least 60 characters long.*/);
486 Возвращает false
```

<a id="sym-432012"></a>

## FVideoDecoderAvidDNxHDElectra::Close

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 489 · function

```
void FVideoDecoderAvidDNxHDElectra::Close()
```

AST · строки 489–494

```
491 Вызывает ResetToCleanStart()
493 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-432013"></a>

## FVideoDecoderAvidDNxHDElectra::IsCompatibleWith

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 496 · function

```
IElectraDecoder::ECSDCompatibility FVideoDecoderAvidDNxHDElectra::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 496–499

```
498 Возвращает IElectraDecoder::ECSDCompatibility::Compatible
```

<a id="sym-432014"></a>

## FVideoDecoderAvidDNxHDElectra::ResetToCleanStart

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 501 · function

```
bool FVideoDecoderAvidDNxHDElectra::ResetToCleanStart()
```

AST · строки 501–507

```
503 Записывает в bFlushPending значение false
504 Вызывает CurrentOutput.Reset()
505 Вызывает Decoder.Reset()
506 Возвращает true
```

<a id="sym-432015"></a>

## CopyData

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 509 · function

```
void CopyData(TRefCountPtr<ID3D12Resource> BufferResource,uint32 BufferPitch,const uint8 * TempBuffer,uint32 TempBufferPitch,uint32 Height)
```

AST · строки 509–519

```
511 Объявляет — uint8* ResourceAddr = nullptr;
512 Объявляет — HRESULT Res = BufferResource->Map(0, nullptr, (void**)&ResourceAddr);
513 Вызывает check(SUCCEEDED(Res))
515 Вызывает FElectraMediaDecoderOutputBufferPool_DX12::CopyWithPitchAdjust(ResourceAddr, BufferPitch, TempBuffer, TempBufferPitch, Height)
518 Вызывает BufferResource->Unmap(0, nullptr)
```

<a id="sym-432016"></a>

## FVideoDecoderAvidDNxHDElectra::DecodeAccessUnit

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 521 · function

```
IElectraDecoder::EDecoderError FVideoDecoderAvidDNxHDElectra::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST с фрагментами · строки 521–821

```
524 Если (LastError.IsSet())
526   Возвращает IElectraDecoder::EDecoderError::Error
530 Если (bFlushPending)
532   Возвращает IElectraDecoder::EDecoderError::EndOfData
537 Если (CurrentOutput.IsValid())
539   Возвращает IElectraDecoder::EDecoderError::NoBuffer
542 Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
544   Если (D3D12ResourcePool.IsValid() && !D3D12ResourcePool->BufferAvailable())
546     Возвращает IElectraDecoder::EDecoderError::NoBuffer
551 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
553   Объявляет — int32 Result;
554   Записывает в Result значение Decoder.PrepareForDecoding(InInputAccessUnit.Data, (unsigned int)InInputAccessUnit.DataSize, DesiredNumberOfDecoderThreads, false)
555   Если (Result)
557     Вызывает PostError(Result, TEXT("PrepareForDecoding() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
558     Возвращает IElectraDecoder::EDecoderError::Error
561   Объявляет — void* PlatformDevice = nullptr;
562   Объявляет — int32 PlatformDeviceVersion = 0;
563   Объявляет — bool bUseGPUBuffers = false;
564   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
565     Вызывает FElectraDecodersPlatformResources::GetD3DDeviceAndVersion(&PlatformDevice, &PlatformDeviceVersion)
566     Записывает в bUseGPUBuffers значение (PlatformDevice && PlatformDeviceVersion >= 12000)
569   Объявляет — TSharedPtr<FVideoDecoderOutputAvidDNxHDElectra, ESPMode::ThreadSafe> NewOutput = MakeShared<FVideoDecoderOutputAvidDNxHDElectra>();
570   Записывает в NewOutput->PTS значение InInputAccessUnit.PTS
571   Записывает в NewOutput->UserValue значение InInputAccessUnit.UserValue
573   Записывает в NewOutput->Width значение DecodedWidth
574   Записывает в NewOutput->Height значение DecodedHeight
575   Записывает в NewOutput->Pitch значение NewOutput->Width
576   Записывает в NewOutput->Crop.Right значение DecodedWidth - DisplayWidth
577   Записывает в NewOutput->Crop.Bottom значение DecodedHeight - DisplayHeight
578   Если (AspectW && AspectH)
580     Записывает в NewOutput->AspectW значение AspectW
581     Записывает в NewOutput->AspectH значение AspectH
583   Записывает в NewOutput->Codec4CC значение InitialCodecFormat.FourCC
584   Записывает в NewOutput->NumBits значение Decoder.GetNumOutputBits()
586   Записывает в NewOutput->ImageWidth значение DecodedWidth - NewOutput->Crop.Left - NewOutput->Crop.Right
587   Записывает в NewOutput->ImageHeight значение DecodedHeight - NewOutput->Crop.Top - NewOutput->Crop.Bottom
589   Записывает в NewOutput->PixelFormat значение (int32) Decoder.CurrentUncompressedParams.compType
591   Объявляет — bool bIsPlanar = false;
592   Выбор ветви — switch(Decoder.CurrentUncompressedParams.compType)
594     Ветка DNX_CT_UCHAR
596       Выбор ветви — switch(Decoder.CurrentUncompressedParams.compOrder)
598         Ветка DNX_CCO_YCbYCr_NoA
599         Ветка DNX_CCO_CbYCrY_NoA
601           Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_B8G8R8A8
602           Записывает в NewOutput->BufferEncoding значение (Decoder.CurrentUncompressedParams.compOrder == DNX_CCO_CbYCrY_NoA) ? EElectraTextureSamplePixelEncoding::CbY0CrY1 : EElectraTextureSamplePixelEncoding::Y0CbY1Cr
603           Обновляет NewOutput->Width операцией /= с 2
604           Обновляет NewOutput->Pitch операцией *= с 2
605           Выходит из ближайшего цикла или switch — break;
607         Ветка DNX_CCO_ARGB_Interleaved
609           Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_A8R8G8B8
610           Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::Native
611           Обновляет NewOutput->Pitch операцией *= с 4
612           Выходит из ближайшего цикла или switch — break;
614         Ветка DNX_CCO_RGBA_Interleaved
616           Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_R8G8B8A8
617           Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::Native
618           Обновляет NewOutput->Pitch операцией *= с 4
619           Выходит из ближайшего цикла или switch — break;
621         Ветка DNX_CCO_CbYCrA_Interleaved
623           Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_B8G8R8A8
624           Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::YCbCr_Alpha
625           Обновляет NewOutput->Pitch операцией *= с 4
626           Выходит из ближайшего цикла или switch — break;
628         Ветка DNX_CCO_YCbCr_Planar
630           Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_NV12
631           Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::Native
632           Если (!bUseGPUBuffers)
634             Записывает в NewOutput->Height значение (NewOutput->Height * 3) / 2
636           Записывает в bIsPlanar значение true
637           Выходит из ближайшего цикла или switch — break;
639         Ветка default
641           Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_Unknown
642           Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::Native
645       Выходит из ближайшего цикла или switch — break;
647     Ветка DNX_CT_SHORT
648     Ветка DNX_CT_USHORT_10_6
649     Ветка DNX_CT_USHORT_12_4
651       Выбор ветви — switch(Decoder.CurrentUncompressedParams.compOrder)
653         Ветка DNX_CCO_YCbYCr_NoA
654         Ветка DNX_CCO_CbYCrY_NoA
656           Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_A16B16G16R16
657           Записывает в NewOutput->BufferEncoding значение (Decoder.CurrentUncompressedParams.compOrder == DNX_CCO_CbYCrY_NoA) ? EElectraTextureSamplePixelEncoding::CbY0CrY1 : EElectraTextureSamplePixelEncoding::Y0CbY1Cr
658           Обновляет NewOutput->Width операцией /= с 2
659           Обновляет NewOutput->Pitch операцией *= с 4
660           Выходит из ближайшего цикла или switch — break;
662         Ветка DNX_CCO_RGBA_Interleaved
664           Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_R16G16B16A16_UNORM
665           Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::Native
666           Обновляет NewOutput->Pitch операцией *= с 8
667           Выходит из ближайшего цикла или switch — break;
669         Ветка DNX_CCO_ABGR_Interleaved
671           Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_A16B16G16R16
672           Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::Native
673           Обновляет NewOutput->Pitch операцией *= с 8
674           Выходит из ближайшего цикла или switch — break;
676         Ветка DNX_CCO_CbYCrA_Interleaved
678           Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_A16B16G16R16
679           Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::YCbCr_Alpha
680           Обновляет NewOutput->Pitch операцией *= с 8
681           Выходит из ближайшего цикла или switch — break;
683         Ветка DNX_CCO_YCbCr_Planar
685           Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_P010
686           Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::Native
687           Если (!bUseGPUBuffers)
689             Записывает в NewOutput->Height значение (NewOutput->Height * 3) / 2
691           Записывает в bIsPlanar значение true
692           Выходит из ближайшего цикла или switch — break;
694         Ветка default
696           Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_Unknown
697           Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::Native
700       Выходит из ближайшего цикла или switch — break;
702     Ветка DNX_CT_V210
704       Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_A2B10G10R10
705       Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::CbY0CrY1
706       Выходит из ближайшего цикла или switch — break;
708     Ветка default
710       Записывает в NewOutput->BufferFormat значение EPixelFormat::PF_Unknown
711       Записывает в NewOutput->BufferEncoding значение EElectraTextureSamplePixelEncoding::Native
715   Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("avid")))
716   Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec_4cc"), FVariant(InitialCodecFormat.FourCC))
718   Вызывает NewOutput->ExtraValues.Emplace(TEXT("avid_color_volume"), FVariant((int32) Decoder.CurrentUncompressedParams.colorVolume))
720   Объявляет — uint32 BPP = NewOutput->Pitch / NewOutput->Width;
722   Объявляет — uint8* OutBufferData = nullptr;
723   Объявляет — uint32 OutBufferSize = 0;
724   Объявляет — TArray<uint8> TempBuffer;
726   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
727     Объявляет — uint32 ResourcePitch = 0;
728     Если (bUseGPUBuffers)
730       Объявляет — TRefCountPtr D3D12Device(static_cast<ID3D12Device*>(PlatformDevice));
731       Объявляет — HRESULT HResult;
732       Объявляет — FString HResultMsg;
734       Объявляет — uint32 AllocHeight = bIsPlanar ? (NewOutput->Height * 3 / 2) : NewOutput->Height;
737       Если (!D3D12ResourcePool || !D3D12ResourcePool->IsCompatibleAsBuffer(MaxOutputBuffers, NewOutput->Width, AllocHeight, BPP))
740         Записывает в D3D12ResourcePool значение MakeShared<FElectraMediaDecoderOutputBufferPool_DX12, ESPMode::ThreadSafe>(D3D12Device, MaxOutputBuffers, NewOutput->Width, AllocHeight, BPP)
744       Если (D3D12ResourcePool->AllocateOutputDataAsBuffer(HResult, HResultMsg, NewOutput->GPUBuffer, ResourcePitch))
746         Записывает в NewOutput->Pitch значение ResourcePitch
748         Объявляет — uint32 OutputPitch = BPP * NewOutput->Width;
751         Если (OutputPitch != ResourcePitch)
754           Вызывает TempBuffer.AddUninitialized(OutputPitch * AllocHeight)
756           Записывает в OutBufferData значение TempBuffer.GetData()
757           Записывает в OutBufferSize значение TempBuffer.Num()
759           Вызывает check(OutBufferSize <= AllocHeight * ResourcePitch)
761         Иначе
764           Записывает в HResult значение NewOutput->GPUBuffer.Resource->Map(0, nullptr, (void**)&OutBufferData)
765           Если (FAILED(HResult))
767             Вызывает PostError((int32)HResult, FString::Printf(TEXT("Failed to map D3D12 buffer")), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
768             Возвращает IElectraDecoder::EDecoderError::Error
770           Записывает в OutBufferSize значение ResourcePitch * AllocHeight
773       Иначе
775         Вызывает PostError((int32)HResult, FString::Printf(TEXT("Failed to allocate D3D12 buffer (%s)"), *HResultMsg), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
776         Возвращает IElectraDecoder::EDecoderError::Error
779     Фрагмент с неоднозначным синтаксисом — else
782   Записывает в NewOutput->Buffer значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
783   Вызывает NewOutput->Buffer->AddUninitialized(BPP * NewOutput->Width * NewOutput->Height)
785   Записывает в OutBufferData значение NewOutput->Buffer->GetData()
786   Записывает в OutBufferSize значение NewOutput->Buffer->Num()
789   Записывает в Result значение Decoder.Decode(OutBufferData, OutBufferSize, InInputAccessUnit.Data, (unsigned int)InInputAccessUnit.DataSize)
791   Ветка препроцессора — #if ELECTRA_MEDIAGPUBUFFER_DX12
792     Если (bUseGPUBuffers)
794       Если (Result == 0)
797         Если (!TempBuffer.IsEmpty())
799           Вызывает CopyData(NewOutput->GPUBuffer.Resource, ResourcePitch, TempBuffer.GetData(), NewOutput->Width * BPP, NewOutput->Height)
800           Вызывает NewOutput->GPUBuffer.Fence->Signal(NewOutput->GPUBuffer.FenceValue)
802         Иначе
805           Вызывает NewOutput->GPUBuffer.Resource->Unmap(0, nullptr)
806           Вызывает NewOutput->GPUBuffer.Fence->Signal(NewOutput->GPUBuffer.FenceValue)
812   Если (Result)
814     Вызывает PostError(Result, TEXT("DNX_DecodeFrame() failed"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
815     Возвращает IElectraDecoder::EDecoderError::Error
818   Записывает в CurrentOutput значение MoveTemp(NewOutput)
820 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-432017"></a>

## FVideoDecoderAvidDNxHDElectra::SendEndOfData

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 823 · function

```
IElectraDecoder::EDecoderError FVideoDecoderAvidDNxHDElectra::SendEndOfData()
```

AST · строки 823–837

```
826 Если (LastError.IsSet())
828   Возвращает IElectraDecoder::EDecoderError::Error
831 Если (bFlushPending)
833   Возвращает IElectraDecoder::EDecoderError::EndOfData
835 Записывает в bFlushPending значение true
836 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-432018"></a>

## FVideoDecoderAvidDNxHDElectra::Flush

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 839 · function

```
IElectraDecoder::EDecoderError FVideoDecoderAvidDNxHDElectra::Flush()
```

AST · строки 839–848

```
842 Если (LastError.IsSet())
844   Возвращает IElectraDecoder::EDecoderError::Error
846 Вызывает ResetToCleanStart()
847 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-432019"></a>

## FVideoDecoderAvidDNxHDElectra::HaveOutput

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 850 · function

```
IElectraDecoder::EOutputStatus FVideoDecoderAvidDNxHDElectra::HaveOutput()
```

AST · строки 850–869

```
853 Если (LastError.IsSet())
855   Возвращает IElectraDecoder::EOutputStatus::Error
858 Если (CurrentOutput.IsValid())
860   Возвращает IElectraDecoder::EOutputStatus::Available
863 Если (bFlushPending)
865   Записывает в bFlushPending значение false
866   Возвращает IElectraDecoder::EOutputStatus::EndOfData
868 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-432020"></a>

## FVideoDecoderAvidDNxHDElectra::GetOutput

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 871 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FVideoDecoderAvidDNxHDElectra::GetOutput()
```

AST · строки 871–876

```
873 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
874 Вызывает CurrentOutput.Reset()
875 Возвращает Out
```

<a id="sym-432021"></a>

## FVideoDecoderAvidDNxHDElectra::FDecoderHandle::PrepareForDecoding

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 881 · function

```
int32 FVideoDecoderAvidDNxHDElectra::FDecoderHandle::PrepareForDecoding(const void * InInput,uint32 InInputSize,int32 InNumDecodeThreads,bool bIgnoreAlpha)
```

Границы Ctags · строки 881–950

```
883 Объявляет — DNX_CompressedParams_t CompressedParams;
884 Объявляет — DNX_SignalStandard_t SignalStandard = DNX_SignalStandard_t::DNX_SS_INVALID;
885 Вызывает FMemory::Memzero(CompressedParams)
886 Записывает в CompressedParams.structSize значение sizeof(CompressedParams)
887 Объявляет — int Result = DNX_GetInfoFromCompressedFrame(InInput, InInputSize, &CompressedParams, &SignalStandard);
888 Если (Result != DNX_NO_ERROR)
890   Вызывает UE_LOGF(LogAvidDNxHDElectraDecoder, Log, "DNX_GetInfoFromCompressedFrame() failed with %d", Result)
891   Возвращает Result
894 Если (Handle)
896   Объявляет — bool bChanged = SignalStandard != CurrentSignalStandard || FMemory::Memcmp(&CompressedParams, &CurrentCompressedParams, sizeof(CompressedParams)) != 0;
897   Если (bChanged)
899     Записывает в CurrentCompressedParams значение CompressedParams
900     Записывает в CurrentSignalStandard значение SignalStandard
901     Записывает в bHasAlpha значение !!CurrentCompressedParams.alphaPresence
902     Записывает в DecodeOperationParams.decodeAlpha значение bIgnoreAlpha ? 0 : (bHasAlpha ? 1 : 0)
903     Если (!SetupDecompressStruct())
905       Возвращает DNX_INVALID_UNCOMPINFO_ERROR
907     Записывает в Result значение DNX_ConfigureDecoder(&CurrentCompressedParams, &CurrentUncompressedParams, &DecodeOperationParams, Handle)
908     Если (Result == DNX_NO_ERROR)
910       Записывает в NumOutputBits значение GetNumberOfOutputColorBitsPerPixel(CurrentUncompressedParams.compType)
912     Иначе
914       Вызывает DNX_DeleteDecoder(Handle)
915       Записывает в Handle значение nullptr
916       Записывает в NumOutputBits значение 0
917       Записывает в bHasAlpha значение false
922 Если (!Handle)
924   Записывает в CurrentCompressedParams значение CompressedParams
925   Записывает в CurrentSignalStandard значение SignalStandard
926   Записывает в bHasAlpha значение !!CurrentCompressedParams.alphaPresence
928   Вызывает FMemory::Memzero(DecodeOperationParams)
929   Записывает в DecodeOperationParams.structSize значение sizeof(DecodeOperationParams)
930   Записывает в DecodeOperationParams.numThreads значение InNumDecodeThreads
931   Записывает в DecodeOperationParams.decodeResolution значение DNX_DecodeResolution_t::DNX_DR_Full
932   Записывает в DecodeOperationParams.verifyCRC значение 0
933   Записывает в DecodeOperationParams.decodeAlpha значение bIgnoreAlpha ? 0 : (bHasAlpha ? 1 : 0)
935   Если (!SetupDecompressStruct())
937     Возвращает DNX_INVALID_UNCOMPINFO_ERROR
939   Записывает в Result значение DNX_CreateDecoder(&CurrentCompressedParams, &CurrentUncompressedParams, &DecodeOperationParams, &Handle)
940   Если (Result != DNX_NO_ERROR)
942     Вызывает UE_LOGF(LogAvidDNxHDElectraDecoder, Log, "DNX_CreateDecoder() failed with %d", Result)
943     Возвращает Result
946   Записывает в NumOutputBits значение GetNumberOfOutputColorBitsPerPixel(CurrentUncompressedParams.compType)
949 Возвращает Result
```

<a id="sym-432022"></a>

## FVideoDecoderAvidDNxHDElectra::FDecoderHandle::SetupDecompressStruct

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 952 · function

```
bool FVideoDecoderAvidDNxHDElectra::FDecoderHandle::SetupDecompressStruct()
```

Границы Ctags · строки 952–1009

```
954 Вызывает FMemory::Memzero(CurrentUncompressedParams)
955 Записывает в CurrentUncompressedParams.structSize значение sizeof(CurrentUncompressedParams)
956 Записывает в CurrentUncompressedParams.colorVolume значение CurrentCompressedParams.colorVolume
957 Записывает в CurrentUncompressedParams.colorFormat значение CurrentCompressedParams.colorFormat
958 Записывает в CurrentUncompressedParams.fieldOrder значение DNX_BufferFieldOrder_t::DNX_BFO_Progressive
959 Записывает в CurrentUncompressedParams.rgt значение DNX_RasterGeometryType_t::DNX_RGT_Display
961 Если (CurrentCompressedParams.colorFormat == DNX_ColorFormat_t::DNX_CF_YCbCr)
963   Выбор ветви — switch(CurrentCompressedParams.depth)
965     Ветка 8
967       Записывает в CurrentUncompressedParams.compType значение DNX_ComponentType_t::DNX_CT_UCHAR
969       Если (DecodeOperationParams.decodeAlpha)
971         Вызывает UE_LOGF(LogAvidDNxHDElectraDecoder, Log, "Compressed alpha with YCbYCr is not currently handled")
972         Возвращает false
974       Записывает в CurrentUncompressedParams.compOrder значение DecodeOperationParams.decodeAlpha ? DNX_ColorComponentOrder_t::DNX_CCO_CbYCrY_A : DNX_ColorComponentOrder_t::DNX_CCO_YCbYCr_NoA
975       Выходит из ближайшего цикла или switch — break;
977     Ветка 12
979       Записывает в CurrentUncompressedParams.compType значение DNX_ComponentType_t::DNX_CT_USHORT_12_4
981       Если (DecodeOperationParams.decodeAlpha)
983         Вызывает UE_LOGF(LogAvidDNxHDElectraDecoder, Log, "Compressed alpha with YCbYCr is not currently handled")
984         Возвращает false
986       Записывает в CurrentUncompressedParams.compOrder значение DecodeOperationParams.decodeAlpha ? DNX_ColorComponentOrder_t::DNX_CCO_CbYCrY_A : DNX_ColorComponentOrder_t::DNX_CCO_YCbYCr_NoA
987       Выходит из ближайшего цикла или switch — break;
989     Ветка default
991       Вызывает UE_LOGF(LogAvidDNxHDElectraDecoder, Log, "Compressed %d bit depth is not currently handled", CurrentCompressedParams.depth)
992       Возвращает false
996 Иначе
998   Вызывает UE_LOGF(LogAvidDNxHDElectraDecoder, Log, "Compressed RGB format is not currently handled")
999   Возвращает false
1008 Возвращает true
```

<a id="sym-432023"></a>

## FVideoDecoderAvidDNxHDElectra::FDecoderHandle::Decode

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 1011 · function

```
int32 FVideoDecoderAvidDNxHDElectra::FDecoderHandle::Decode(uint8 * OutBufferData,uint32 OutBufferSize,const void * InInput,uint32 InInputSize)
```

Границы Ctags · строки 1011–1019

```
1013 Если (!Handle)
1015   Возвращает DNX_NOT_INITIALIZED_ERROR
1017 Объявляет — int32 Result = DNX_DecodeFrame(Handle, InInput, OutBufferData, InInputSize, (unsigned int)OutBufferSize);
1018 Возвращает Result
```

<a id="sym-432024"></a>

## FVideoDecoderAvidDNxHDElectra::FDecoderHandle::Reset

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 1022 · function

```
void FVideoDecoderAvidDNxHDElectra::FDecoderHandle::Reset()
```

Границы Ctags · строки 1022–1030

```
1024 Если (Handle)
1026   Вызывает DNX_DeleteDecoder(Handle)
1027   Записывает в Handle значение nullptr
1029 Записывает в NumOutputBits значение 0
```

<a id="sym-432025"></a>

## FVideoDecoderAvidDNxHDElectra::FDecoderHandle::GetNumberOfOutputColorBitsPerPixel

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.cpp, строка 1032 · function

```
int32 FVideoDecoderAvidDNxHDElectra::FDecoderHandle::GetNumberOfOutputColorBitsPerPixel(DNX_ComponentType_t InOutputComponentType)
```

Границы Ctags · строки 1032–1049

```
1034 Выбор ветви — switch (InOutputComponentType)
1036   Ветка default
1037   Ветка DNX_ComponentType_t::DNX_CT_UCHAR
1038     Возвращает 8
1039   Ветка DNX_ComponentType_t::DNX_CT_USHORT_10_6
1040   Ветка DNX_ComponentType_t::DNX_CT_10Bit_2_8
1041   Ветка DNX_ComponentType_t::DNX_CT_V210
1042     Возвращает 10
1043   Ветка DNX_ComponentType_t::DNX_CT_SHORT_2_14
1044   Ветка DNX_ComponentType_t::DNX_CT_SHORT
1045     Возвращает 16
1046   Ветка DNX_ComponentType_t::DNX_CT_USHORT_12_4
1047     Возвращает 12
```

<a id="sym-432026"></a>

## FElectraMediaAvidDNxHDDecoder::Startup

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.h, строка 9 · prototype

```
void FElectraMediaAvidDNxHDDecoder::Startup()
```

[Разбор связанной реализации](symbols-0433.md#sym-432005)

<a id="sym-432027"></a>

## FElectraMediaAvidDNxHDDecoder::Shutdown

Plugins/Media/AvidDNxHDDecoderElectra/Source/Private/Windows/ElectraMediaAvidDNxHDDecoder.h, строка 10 · prototype

```
void FElectraMediaAvidDNxHDDecoder::Shutdown()
```

[Разбор связанной реализации](symbols-0433.md#sym-432006)

<a id="sym-432028"></a>

## AvidDNx::RBGtoYCbCrRec709

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 29 · function

```
ColorContainer AvidDNx::RBGtoYCbCrRec709(const InputType * InputColor0,const InputType * InputColor1)
```

AST · строки 29–107

```
31 Операция — static_assert(std::is_same_v<ColorComponentType, uint8> || std::is_same_v<ColorComponentType, unsigned short>, "Unsupported color component type");
33 Объявляет — float R0, G0, B0, R1, G1, B1;
35 Если (std::is_same_v<ColorComponentType, uint8>)
37   Записывает в R0 значение FMath::Clamp(InputColor0->R / 255.f, 0.f, 1.f)
38   Записывает в G0 значение FMath::Clamp(InputColor0->G / 255.f, 0.f, 1.f)
39   Записывает в B0 значение FMath::Clamp(InputColor0->B / 255.f, 0.f, 1.f)
41   Записывает в R1 значение FMath::Clamp(InputColor1->R / 255.f, 0.f, 1.f)
42   Записывает в G1 значение FMath::Clamp(InputColor1->G / 255.f, 0.f, 1.f)
43   Записывает в B1 значение FMath::Clamp(InputColor1->B / 255.f, 0.f, 1.f)
45 Иначе
49   Записывает в R0 значение FMath::Clamp(InputColor0->R.GetFloat(), 0.f, 1.f)
50   Записывает в G0 значение FMath::Clamp(InputColor0->G.GetFloat(), 0.f, 1.f)
51   Записывает в B0 значение FMath::Clamp(InputColor0->B.GetFloat(), 0.f, 1.f)
53   Записывает в R1 значение FMath::Clamp(InputColor1->R.GetFloat(), 0.f, 1.f)
54   Записывает в G1 значение FMath::Clamp(InputColor1->G.GetFloat(), 0.f, 1.f)
55   Записывает в B1 значение FMath::Clamp(InputColor1->B.GetFloat(), 0.f, 1.f)
60 Объявляет — const float Yfull0 = R0 * 0.212639f + G0 * 0.7151687f + B0 * 0.0721932f;
61 Объявляет — const float Yfull1 = R1 * 0.212639f + G1 * 0.7151687f + B1 * 0.0721932f;
62 Объявляет — const float CbFull0 = R0 * (-0.1145922f) + G0 * (-0.3854078f) + B0 * 0.5f;
63 Объявляет — const float CbFull1 = R1 * (-0.1145922f) + G1 * (-0.3854078f) + B1 * 0.5f;
64 Объявляет — const float CrFull0 = R0 * 0.5f + G0 * (-0.4541555f) + B0 * (-0.04584448f);
65 Объявляет — const float CrFull1 = R1 * 0.5f + G1 * (-0.4541555f) + B1 * (-0.04584448f);
67 Объявляет — const float CbAvg = (CbFull0 + CbFull1) / 2.0f;
68 Объявляет — const float CrAvg = (CrFull0 + CrFull1) / 2.0f;
72 Объявляет — constexpr uint8 WhitePoint_Y_8bit = 235;
73 Объявляет — constexpr uint8 WhitePoint_CbCr_8bit = 240;
74 Объявляет — constexpr uint8 BlackPoint_8bit = 16;
75 Объявляет — constexpr uint8 Midpoint_8bit = 128;
77 Объявляет — constexpr uint16 WhitePoint_Y_16bit = 60160;
78 Объявляет — constexpr uint16 WhitePoint_CbCr_16bit = 61440;
79 Объявляет — constexpr uint16 BlackPoint_16bit = 4096;
80 Объявляет — constexpr uint16 Midpoint_16bit = 32768;
82 Объявляет — ColorComponentType RangeDifference_Y;
83 Объявляет — ColorComponentType RangeDifference_CbCr;
84 Объявляет — ColorComponentType BlackPoint;
85 Объявляет — ColorComponentType Midpoint;
86 Если (std::is_same_v<ColorComponentType, uint8>)
88   Записывает в RangeDifference_Y значение WhitePoint_Y_8bit - BlackPoint_8bit
89   Записывает в RangeDifference_CbCr значение WhitePoint_CbCr_8bit - BlackPoint_8bit
90   Записывает в BlackPoint значение BlackPoint_8bit
91   Записывает в Midpoint значение Midpoint_8bit
93 Иначе
93   Если (std::is_same_v<ColorComponentType, unsigned short>)
95     Записывает в RangeDifference_Y значение WhitePoint_Y_16bit - BlackPoint_16bit
96     Записывает в RangeDifference_CbCr значение WhitePoint_CbCr_16bit - BlackPoint_16bit
97     Записывает в BlackPoint значение BlackPoint_16bit
98     Записывает в Midpoint значение Midpoint_16bit
101 Объявляет — const ColorComponentType YVideoRange0 = static_cast<ColorComponentType>(FMath::RoundToInt((RangeDifference_Y * Yfull0 + BlackPoint)));
102 Объявляет — const ColorComponentType YVideoRange1 = static_cast<ColorComponentType>(FMath::RoundToInt((RangeDifference_Y * Yfull1 + BlackPoint)));
103 Объявляет — const ColorComponentType CbVideoRange = static_cast<ColorComponentType>(FMath::RoundToInt((RangeDifference_CbCr * CbAvg + Midpoint)));
104 Объявляет — const ColorComponentType CrVideoRange = static_cast<ColorComponentType>(FMath::RoundToInt((RangeDifference_CbCr * CrAvg + Midpoint)));
106 Возвращает ColorContainer(YVideoRange0, CbVideoRange, YVideoRange1, CrVideoRange)
```

<a id="sym-432029"></a>

## AvidDNx::RGBtoRec709

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 110 · function

```
FAvidDNxEncoder::FRGB_16bit AvidDNx::RGBtoRec709(const FFloat16Color * InColor)
```

AST · строки 110–130

```
112 Объявляет — constexpr unsigned short WhitePoint = 60160;
113 Объявляет — constexpr unsigned short BlackPoint = 4096;
114 Объявляет — constexpr unsigned short Difference = WhitePoint - BlackPoint;
115 Объявляет — constexpr float GammaExponent = 1.f / 2.4f;
118 Объявляет — const float R_Clamped = FMath::Clamp(InColor->R, 0.f, 1.f);
119 Объявляет — const float G_Clamped = FMath::Clamp(InColor->G, 0.f, 1.f);
120 Объявляет — const float B_Clamped = FMath::Clamp(InColor->B, 0.f, 1.f);
121 Объявляет — const float R = (R_Clamped <= 0.0031308f) ? R_Clamped * 12.92f : 1.055f * FMath::Pow(R_Clamped, GammaExponent) - 0.055f;
122 Объявляет — const float G = (G_Clamped <= 0.0031308f) ? G_Clamped * 12.92f : 1.055f * FMath::Pow(G_Clamped, GammaExponent) - 0.055f;
123 Объявляет — const float B = (B_Clamped <= 0.0031308f) ? B_Clamped * 12.92f : 1.055f * FMath::Pow(B_Clamped, GammaExponent) - 0.055f;
126 Возвращает FAvidDNxEncoder::FRGB_16bit( static_cast<unsigned short>(R * Difference + BlackPoint), static_cast<unsigned short>(G * Difference + BlackPoint), static_cast<unsigned short>(B * Difference + BlackPoint))
```

<a id="sym-432030"></a>

## AvidDNx::GCD

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 132 · function

```
int32 AvidDNx::GCD(int32 A,int32 B)
```

AST · строки 132–142

```
134 Цикл с условием — while (B != 0)
136   Объявляет — int32 Temp = B;
137   Записывает в B значение A % B
138   Записывает в A значение Temp
141 Возвращает A
```

<a id="sym-432031"></a>

## AvidDNx::AspectRatioFromResolution

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 144 · function

```
DNXMXF_Rational_t AvidDNx::AspectRatioFromResolution(const int32 InWidth,const int32 InHeight)
```

AST · строки 144–148

```
146 Объявляет — const int32 Gcd = GCD(InWidth, InHeight);
147 Возвращает { (unsigned int)(InWidth / Gcd), (unsigned int)(InHeight / Gcd) }
```

<a id="sym-432032"></a>

## AvidDNx::DNxUncompressedErrorHandler

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 150 · function

```
void AvidDNx::DNxUncompressedErrorHandler(const char * Message,void *)
```

Передаёт управление UE_LOGF с аргументами LogAvidDNxMedia, Error, "DNxUncompressed Error: %s", Message. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает UE_LOGF(LogAvidDNxMedia, Error, "DNxUncompressed Error: %s", Message)
```

<a id="sym-432033"></a>

## AvidDNx::MXFerrorHandler

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 155 · function

```
void AvidDNx::MXFerrorHandler(const char * Message,void *)
```

Передаёт управление UE_LOGF с аргументами LogAvidDNxMedia, Error, "Error initializing DNX MXF SDK: %s", Message. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Error initializing DNX MXF SDK: %s", Message)
```

<a id="sym-432034"></a>

## FAvidDNxEncoder::FAvidDNxEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 161 · function

```
FAvidDNxEncoder::FAvidDNxEncoder(const FAvidDNxEncoderOptions & InOptions)
```

AST · строки 161–171

```
162 Инициализирует — : Options(InOptions) , bInitialized(false) , bFinalized(false) , WriteStartTimeSeconds(0) , WriteEndTimeSeconds(0) , DNxHRencoder(nullptr) , DNxUncEncoder(nullptr) , MXFwriter(nullptr)
170 Пустое тело функции.
```

<a id="sym-432035"></a>

## FAvidDNxEncoder::~FAvidDNxEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 174 · function

```
FAvidDNxEncoder::~FAvidDNxEncoder()
```

Передаёт управление Finalize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–178

```
177 Вызывает Finalize()
```

<a id="sym-432036"></a>

## FAvidDNxEncoder::Initialize

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 180 · function

```
bool FAvidDNxEncoder::Initialize()
```

AST · строки 180–215

```
182 Объявляет — const int InitResult = DNX_Initialize();
183 Если (InitResult != DNX_NO_ERROR)
185   Объявляет — char ErrorMessage[256];
186   Вызывает DNX_GetErrorString(InitResult, &ErrorMessage[0])
187   Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Error initializing DNX SDK: %s", ErrorMessage)
188   Возвращает false
191 Объявляет — bool bSuccess = false;
192 Если (Options.bCompress)
194   Записывает в bSuccess значение InitializeCompressedEncoder()
196 Иначе
198   Записывает в bSuccess значение InitializeUncompressedEncoder()
200 Если (!bSuccess)
202   Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Failed to initialize Encoder. Compressed: %d", Options.bCompress)
203   Возвращает false
206 Записывает в bSuccess значение InitializeMXFWriter()
207 Если (!bSuccess)
209   Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Failed to initialize output file. File Path: %ls", *Options.OutputFilename)
210   Возвращает false
213 Записывает в bInitialized значение true
214 Возвращает true
```

<a id="sym-432037"></a>

## FAvidDNxEncoder::InitializeCompressedEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 217 · function

```
bool FAvidDNxEncoder::InitializeCompressedEncoder()
```

AST · строки 217–297

```
219 Объявляет — const bool bIsRGB = (Options.Quality == EAvidDNxEncoderQuality::RGB444_12bit);
221 Объявляет — DNX_ComponentType_t ComponentType = DNX_CT_UCHAR;
222 Если (Options.Quality == EAvidDNxEncoderQuality::HQX_10bit)
224   Записывает в ComponentType значение DNX_CT_USHORT_10_6
226 Иначе
226   Если (Options.Quality == EAvidDNxEncoderQuality::RGB444_12bit)
228     Записывает в ComponentType значение DNX_CT_USHORT_12_4
231 Объявляет — const DNX_UncompressedParams_t UncompressedParamsHR = { sizeof(DNX_UncompressedParams_t), ComponentType, // Component type DNX_CV_709, // Color volume bIsRGB ? DNX_CF_RGB : DNX_CF_YCbCr, // Color format bIsRGB ? DNX_CCO_RGB_NoA : DNX_CCO_YCbYCr_NoA, // Component order DNX_BFO_Progressive, // Field order DNX_RGT_Display, // Raster geometry type 0, // Interfield gap bytes 0, // Row bytes // Used only for DNX_CT_SHORT_2_14 0, // Black point 0, // White point 0, // ChromaExcursion // Used only for planar component orders 0 // Row bytes2 };
250 Объявляет — unsigned int BitDepth = 8;
251 Если (Options.Quality == EAvidDNxEncoderQuality::HQX_10bit)
253   Записывает в BitDepth значение 10
255 Иначе
255   Если (Options.Quality == EAvidDNxEncoderQuality::RGB444_12bit)
257     Записывает в BitDepth значение 12
260 Объявляет — const DNX_CompressedParams_t CompressedParamsHR = { sizeof(DNX_CompressedParams_t), Options.Width, Options.Height, static_cast<DNX_CompressionID_t>(Options.Quality), DNX_CV_709, // Color volume bIsRGB ? DNX_CF_RGB : DNX_CF_YCbCr, // Color format // Parameters below are used for RI only bIsRGB ? DNX_SSC_444 : DNX_SSC_422, // Sub-sampling BitDepth, // bit-depth, is used only for RI compression IDs 1, // PARC 1, // PARN 0, // CRC-presence 0, // VBR 0, // Alpha-presence 0, // Lossless alpha 0 // Premultiplied alpha };
280 Объявляет — const DNX_EncodeOperationParams_t OperationParams = { sizeof(DNX_EncodeOperationParams_t), FMath::Max<unsigned int>(Options.NumberOfEncodingThreads, 1u) };
286 Объявляет — const int CreateResult = DNX_CreateEncoder(&CompressedParamsHR, &UncompressedParamsHR, &OperationParams, &DNxHRencoder);
287 Если (CreateResult != DNX_NO_ERROR)
289   Объявляет — char ErrorMessage[256];
290   Вызывает DNX_GetErrorString(CreateResult, &ErrorMessage[0])
291   Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Error initializing DNX Encoder: %s", ErrorMessage)
292   Возвращает false
295 Записывает в EncodedBufferSize значение DNX_GetCompressedBufferSize(&CompressedParamsHR)
296 Возвращает true
```

<a id="sym-432038"></a>

## FAvidDNxEncoder::InitializeUncompressedEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 299 · function

```
bool FAvidDNxEncoder::InitializeUncompressedEncoder()
```

AST · строки 299–336

```
301 Объявляет — const DNXUncompressed_Options_t UncompressedOptions = { sizeof(DNXUncompressed_Options_t), Options.NumberOfEncodingThreads, nullptr, AvidDNx::DNxUncompressedErrorHandler };
309 Если (DNX_UNCOMPRESSED_ERR_SUCCESS != DNXUncompressed_CreateEncoder(&UncompressedOptions, &DNxUncEncoder))
311   Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Failed to initialize Uncompressed Encoder.")
312   Возвращает false
315 Записывает в DNxUncUncompressedParams значение DNXUncompressed_UncompressedParams_t { sizeof(DNXUncompressed_UncompressedParams_t), DNX_UNCOMPRESSED_CCO_YCbYCr, // color component order DNX_UNCOMPRESSED_CT_UCHAR, // component type (unsigned int)Options.Width, (unsigned int)Options.Height, 0, // row bytes DNX_UNCOMPRESSED_FL_FULL_FRAME, // frame layout 0 // row bytes 2 }
327 Записывает в DNxUncCompressedParams значение DNXUncompressed_CompressedParams_t { sizeof(DNXUncompressed_CompressedParams_t), false, // compress alpha 0 // slice count for RLE if compress alpha is enabled }
334 Записывает в EncodedBufferSize значение DNXUncompressed_GetCompressedBufSize(&DNxUncUncompressedParams, &DNxUncCompressedParams)
335 Возвращает true
```

<a id="sym-432039"></a>

## FAvidDNxEncoder::InitializeMXFWriter

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 338 · function

```
bool FAvidDNxEncoder::InitializeMXFWriter()
```

AST · строки 338–382

```
340 Объявляет — const DNXMXF_Options_t MXFoptions{ sizeof(DNXMXF_Options_t), nullptr, AvidDNx::MXFerrorHandler };
341 Объявляет — const DNXMXF_Rational_t FrameRate { static_cast<unsigned int>(Options.FrameRate.Numerator * 1000), static_cast<unsigned int>(Options.FrameRate.Denominator * 1000) };
346 Объявляет — const DNXMXF_Rational_t AspectRatio = AvidDNx::AspectRatioFromResolution(Options.Width, Options.Height);
348 Объявляет — const FFrameRate TwentyNineNineSeven = FFrameRate(30000, 1001);
349 Объявляет — DNXMXF_TimeCodeComponent_t TimeCodeComponent = DNXMXF_TimeCodeComponent_t( Options.StartTimecode.Hours, Options.StartTimecode.Minutes, Options.StartTimecode.Seconds, Options.StartTimecode.Frames, Options.StartTimecode.bDropFrameFormat && (Options.FrameRate == TwentyNineNineSeven) );
357 Объявляет — const DNXMXF_WriterParams_t MXFwriterParams { sizeof(DNXMXF_WriterParams_t), *Options.OutputFilename, DNXMXF_OP_1a, DNXMXF_WRAP_FRAME, FrameRate, VERSION_TEXT(EPIC_COMPANY_NAME), VERSION_TEXT(EPIC_PRODUCT_NAME), VERSION_STRINGIFY(ENGINE_VERSION_STRING), AvidDNx::ProductUID, nullptr, AspectRatio, 0, 0, Options.bCompress ? DNXMXF_ESSENCE_DNXHR_HD : DNXMXF_ESSENCE_DNXUNCOMPRESSED, &TimeCodeComponent };
375 Если (DNXMXF_CreateWriter(&MXFoptions, &MXFwriterParams, &MXFwriter) != DNXMXF_SUCCESS)
377   Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Could not create MXF writer")
378   Возвращает false
381 Возвращает true
```

<a id="sym-432040"></a>

## FAvidDNxEncoder::WriteFrame_Avid

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 384 · function

```
bool FAvidDNxEncoder::WriteFrame_Avid(const void * InSubSampledBuffer,const int32 InSubSampledBufferSize,void * OutEncodedBuffer,const int32 InEncodedBufferSize)
```

AST · строки 384–449

```
386 Объявляет — unsigned int CompressedFrameSize = 0;
387 Объявляет — bool bEncodingSuccessful = false;
389 Объявляет — const double ConversionTime = FPlatformTime::Seconds();
391 Если (Options.bCompress)
393   Объявляет — const int EncodeStatus = DNX_EncodeFrame( DNxHRencoder, InSubSampledBuffer, OutEncodedBuffer, InSubSampledBufferSize, InEncodedBufferSize, &CompressedFrameSize);
401   Если (EncodeStatus != DNX_NO_ERROR)
403     Объявляет — char ErrorString[256];
404     Вызывает DNX_GetErrorString(EncodeStatus, ErrorString)
407     Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Unable to encode Frame: %s", ErrorString)
410   Записывает в bEncodingSuccessful значение EncodeStatus == DNX_NO_ERROR
412 Иначе
414   Объявляет — const unsigned int UncompressedBufferSize = DNXUncompressed_GetUncompressedBufSize(&DNxUncUncompressedParams);
416   Объявляет — const DNXUncompressed_Err_t EncodeStatus = DNXUncompressed_EncodeFrame( DNxUncEncoder, &DNxUncUncompressedParams, &DNxUncCompressedParams, InSubSampledBuffer, UncompressedBufferSize, OutEncodedBuffer, InEncodedBufferSize, &CompressedFrameSize);
425   Записывает в bEncodingSuccessful значение EncodeStatus == DNX_UNCOMPRESSED_ERR_SUCCESS
428 Если (bEncodingSuccessful)
430   Вызывает DNXMXF_WriteFrame(MXFwriter, OutEncodedBuffer, CompressedFrameSize)
433 Записывает в WriteEndTimeSeconds значение FPlatformTime::Seconds()
435 Объявляет — const double ConversionDeltaTimeMs = (ConversionTime - WriteStartTimeSeconds) * 1000.0;
436 Объявляет — const double CodecDeltaTimeMs = (WriteEndTimeSeconds - ConversionTime) * 1000.0;
437 Объявляет — const double TotalDeltaTimeMs = (WriteEndTimeSeconds - WriteStartTimeSeconds) * 1000.0;
448 Возвращает bEncodingSuccessful
```

<a id="sym-432041"></a>

## FAvidDNxEncoder::WriteFrame

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 451 · function

```
bool FAvidDNxEncoder::WriteFrame(const uint8 * InFrameData)
```

AST · строки 451–486

```
453 Записывает в WriteStartTimeSeconds значение FPlatformTime::Seconds()
455 Объявляет — const int32 NumPixels = Options.Width * Options.Height;
457 Объявляет — TArray<FY0CbY1Cr, TAlignedHeapAllocator<16>> SubSampledBuffer;
458 Вызывает SubSampledBuffer.AddUninitialized(NumPixels / 2)
460 Объявляет — TArray<uint8, TAlignedHeapAllocator<16>> EncodedBuffer;
461 Вызывает EncodedBuffer.AddUninitialized(EncodedBufferSize)
463 Вызывает ensure(NumPixels % 2 == 0)
465 Объявляет — const FColor* ColorData = reinterpret_cast<const FColor*>(InFrameData);
466 Вызывает ParallelFor(NumPixels / 2, [&SubSampledBuffer, &ColorData](const int32 SubSampledPixelIndex) { // The sub-sampled index goes from 0 -> NumPixels/2. // The input index goes from 0 -> NumPixels. const int32 InputIndex = SubSampledPixelIndex * 2; const FColor* PixelA = &ColorData[InputIndex]; const FColor* PixelB = &ColorData[InputIndex + 1]; SubSampledBuffer[SubSampledPixelIndex] = AvidDNx::RBGtoYCbCrRec709<FColor, uint8, FY0CbY1Cr>(PixelA, PixelB); })
479 Объявляет — const char* InBuffer = reinterpret_cast<const char*>(SubSampledBuffer.GetData());
480 Объявляет — const int32 InputBufferSize = SubSampledBuffer.Num() * 4;
482 Объявляет — char* OutBuffer = reinterpret_cast<char*>(EncodedBuffer.GetData());
483 Объявляет — const int32 OutBufferSize = EncodedBuffer.Num();
485 Возвращает WriteFrame_Avid(InBuffer, InputBufferSize, OutBuffer, OutBufferSize)
```

<a id="sym-432042"></a>

## FAvidDNxEncoder::WriteFrame::__anon61b1dda80102

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 467 · function

```
FAvidDNxEncoder::WriteFrame::__anon61b1dda80102(const int32 SubSampledPixelIndex)
```

Лямбда AST · строки 467–477

```
466 Захват лямбды — [&SubSampledBuffer, &ColorData]
471 Объявляет — const int32 InputIndex = SubSampledPixelIndex * 2;
473 Объявляет — const FColor* PixelA = &ColorData[InputIndex];
474 Объявляет — const FColor* PixelB = &ColorData[InputIndex + 1];
476 Записывает в SubSampledBuffer[SubSampledPixelIndex] значение AvidDNx::RBGtoYCbCrRec709<FColor, uint8, FY0CbY1Cr>(PixelA, PixelB)
```

<a id="sym-432043"></a>

## FAvidDNxEncoder::WriteFrame_16bit

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 488 · function

```
bool FAvidDNxEncoder::WriteFrame_16bit(const FFloat16Color * InFrameData)
```

AST · строки 488–498

```
490 Объявляет — const bool bIsRGB = (Options.Quality == EAvidDNxEncoderQuality::RGB444_12bit);
492 Если (bIsRGB)
494   Возвращает WriteFrame_16bit_Impl<FRGB_16bit>(InFrameData)
497 Возвращает WriteFrame_16bit_Impl<FY0CbY1Cr_16bit>(InFrameData)
```

<a id="sym-432044"></a>

## FAvidDNxEncoder::GetOptions

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 500 · function

```
const FAvidDNxEncoderOptions & FAvidDNxEncoder::GetOptions() const
```

Границы Ctags · строки 500–503

```
502 Возвращает Options
```

<a id="sym-432045"></a>

## FAvidDNxEncoder::WriteFrame_16bit_Impl

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 506 · function

```
bool FAvidDNxEncoder::WriteFrame_16bit_Impl(const FFloat16Color * InFrameData)
```

AST · строки 506–559

```
508 Записывает в WriteStartTimeSeconds значение FPlatformTime::Seconds()
510 Объявляет — const int32 NumPixels = Options.Width * Options.Height;
511 Вызывает ensure(NumPixels % 2 == 0)
513 Объявляет — const bool bIs444 = (Options.Quality == EAvidDNxEncoderQuality::RGB444_12bit);
514 Объявляет — const bool bIsRGB = (Options.Quality == EAvidDNxEncoderQuality::RGB444_12bit);
517 Объявляет — TArray<uint8, TAlignedHeapAllocator<16>> EncodedBuffer;
518 Вызывает EncodedBuffer.AddUninitialized(EncodedBufferSize)
521 Объявляет — TArray<EncodedBufferType, TAlignedHeapAllocator<16>> SubSampledBuffer;
522 Вызывает SubSampledBuffer.AddUninitialized(bIs444 ? NumPixels : NumPixels / 2)
525 Если (std::is_same_v<EncodedBufferType, FRGB_16bit>)
527   Вызывает ParallelFor(NumPixels, [&SubSampledBuffer, &InFrameData](const int32 PixelIndex) { SubSampledBuffer[PixelIndex] = AvidDNx::RGBtoRec709(&InFrameData[PixelIndex]); })
534 Иначе
536   Вызывает ParallelFor(NumPixels / 2, [&SubSampledBuffer, &InFrameData](const int32 SubSampledPixelIndex) { // The sub-sampled index goes from 0 -> NumPixels/2. // The input index goes from 0 -> NumPixels. const int32 InputIndex = SubSampledPixelIndex * 2; // Sub-sample the pixel data const FFloat16Color* PixelA = &InFrameData[InputIndex]; const FFloat16Color* PixelB = &InFrameData[InputIndex + 1]; // Convert to video range and Rec 709 SubSampledBuffer[SubSampledPixelIndex] = AvidDNx::RBGtoYCbCrRec709<FFloat16Color, unsigned short, EncodedBufferType>(PixelA, PixelB); })
552 Объявляет — const char* InBuffer = reinterpret_cast<const char*>(SubSampledBuffer.GetData());
553 Объявляет — const int32 InputBufferSize = bIsRGB ? sizeof(FRGB_16bit) * NumPixels : sizeof(FY0CbY1Cr_16bit) * NumPixels;
555 Объявляет — void* OutBuffer = EncodedBuffer.GetData();
556 Объявляет — const int32 OutBufferSize = EncodedBuffer.Num();
558 Возвращает WriteFrame_Avid(InBuffer, InputBufferSize, OutBuffer, OutBufferSize)
```

<a id="sym-432046"></a>

## FAvidDNxEncoder::WriteFrame_16bit_Impl::__anon61b1dda80202

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 528 · function

```
FAvidDNxEncoder::WriteFrame_16bit_Impl::__anon61b1dda80202(const int32 PixelIndex)
```

Лямбда AST · строки 528–530

```
527 Захват лямбды — [&SubSampledBuffer, &InFrameData]
529 Записывает в SubSampledBuffer[PixelIndex] значение AvidDNx::RGBtoRec709(&InFrameData[PixelIndex])
```

<a id="sym-432047"></a>

## FAvidDNxEncoder::WriteFrame_16bit_Impl::__anon61b1dda80302

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 537 · function

```
FAvidDNxEncoder::WriteFrame_16bit_Impl::__anon61b1dda80302(const int32 SubSampledPixelIndex)
```

Лямбда AST · строки 537–549

```
536 Захват лямбды — [&SubSampledBuffer, &InFrameData]
541 Объявляет — const int32 InputIndex = SubSampledPixelIndex * 2;
544 Объявляет — const FFloat16Color* PixelA = &InFrameData[InputIndex];
545 Объявляет — const FFloat16Color* PixelB = &InFrameData[InputIndex + 1];
548 Записывает в SubSampledBuffer[SubSampledPixelIndex] значение AvidDNx::RBGtoYCbCrRec709<FFloat16Color, unsigned short, EncodedBufferType>(PixelA, PixelB)
```

<a id="sym-432048"></a>

## FAvidDNxEncoder::Finalize

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoder/AvidDNxEncoder.cpp, строка 561 · function

```
void FAvidDNxEncoder::Finalize()
```

AST · строки 561–588

```
563 Если (bFinalized || !bInitialized)
565   Завершает вызов без значения
568 Если (MXFwriter)
570   Если (DNXMXF_FinishWrite(MXFwriter) != DNXMXF_SUCCESS)
572     Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Could not finish writing to MXF")
574   Вызывает DNXMXF_DestroyWriter(MXFwriter)
577 Если (Options.bCompress && DNxHRencoder)
579   Вызывает DNX_DeleteEncoder(DNxHRencoder)
581 Иначе
581   Если (DNxUncEncoder)
583     Вызывает DNXUncompressed_DestroyEncoder(DNxUncEncoder)
586 Вызывает DNX_Finalize()
587 Записывает в bFinalized значение true
```

<a id="sym-432049"></a>

## __anon564e8f5d0111::SubSample422

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 25 · function

```
UAvidDNxEncoderProtocol::FY0CbY1Cr __anon564e8f5d0111::SubSample422(const FColor & InBgra0,const FColor & InBgra1)
```

AST · строки 25–59

```
27 Объявляет — const float R0 = InBgra0.R / 255.0f;
28 Объявляет — const float G0 = InBgra0.G / 255.0f;
29 Объявляет — const float B0 = InBgra0.B / 255.0f;
31 Объявляет — const float R1 = InBgra1.R / 255.0f;
32 Объявляет — const float G1 = InBgra1.G / 255.0f;
33 Объявляет — const float B1 = InBgra1.B / 255.0f;
36 Объявляет — const float Yfull0 = R0 * 0.212639f + G0 * 0.7151687f + B0 * 0.0721932f;
37 Объявляет — const float Yfull1 = R1 * 0.212639f + G1 * 0.7151687f + B1 * 0.0721932f;
38 Объявляет — const float CbFull0 = R0 * (-0.1145922f) + G0 * (-0.3854078f) + B0 * 0.5f;
39 Объявляет — const float CbFull1 = R1 * (-0.1145922f) + G1 * (-0.3854078f) + B1 * 0.5f;
40 Объявляет — const float CrFull0 = R0 * 0.5f + G0 * (-0.4541555f) + B0 * (-0.04584448f);
41 Объявляет — const float CrFull1 = R1 * 0.5f + G1 * (-0.4541555f) + B1 * (-0.04584448f);
43 Объявляет — const float CbAvg = (CbFull0 + CbFull1) / 2.0f;
44 Объявляет — const float CrAvg = (CrFull0 + CrFull1) / 2.0f;
47 Объявляет — const uint8 YVideoRange0 = (uint8)FMath::RoundToInt((219 * Yfull0 + 16));
48 Объявляет — const uint8 YVideoRange1 = (uint8)FMath::RoundToInt((219 * Yfull1 + 16));
49 Объявляет — const uint8 CbVideoRange = (uint8)FMath::RoundToInt((224 * CbAvg + 128));
50 Объявляет — const uint8 CrVideoRange = (uint8)FMath::RoundToInt((224 * CrAvg + 128));
52 Возвращает { YVideoRange0, CbVideoRange, YVideoRange1, CrVideoRange }
```

<a id="sym-432050"></a>

## __anon564e8f5d0111::GCD

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 61 · function

```
int32 __anon564e8f5d0111::GCD(int32 A,int32 B)
```

AST · строки 61–71

```
63 Цикл с условием — while (B != 0)
65   Объявляет — int32 Temp = B;
66   Записывает в B значение A % B
67   Записывает в A значение Temp
70 Возвращает A
```

<a id="sym-432051"></a>

## __anon564e8f5d0111::AspectRatioFromResolution

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 73 · function

```
DNXMXF_Rational_t __anon564e8f5d0111::AspectRatioFromResolution(const FCaptureResolution & Resolution)
```

AST · строки 73–77

```
75 Объявляет — const int32 Gcd = GCD(Resolution.ResX, Resolution.ResY);
76 Возвращает { (unsigned int)(Resolution.ResX / Gcd), (unsigned int)(Resolution.ResY / Gcd) }
```

<a id="sym-432052"></a>

## __anon564e8f5d0111::DNxUncompressedErrorHandler

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 79 · function

```
void __anon564e8f5d0111::DNxUncompressedErrorHandler(const char * Message,void *)
```

Передаёт управление UE_LOGF с аргументами LogAvidDNxMedia, Error, "DNxUncompressed Error: %s", Message. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает UE_LOGF(LogAvidDNxMedia, Error, "DNxUncompressed Error: %s", Message)
```

<a id="sym-432053"></a>

## __anon564e8f5d0111::MXFerrorHandler

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 84 · function

```
void __anon564e8f5d0111::MXFerrorHandler(const char * Message,void *)
```

Передаёт управление UE_LOGF с аргументами LogAvidDNxMedia, Error, "Error initializing DNX MXF SDK: %s", Message. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Error initializing DNX MXF SDK: %s", Message)
```

<a id="sym-432054"></a>

## UAvidDNxEncoderProtocol::UAvidDNxEncoderProtocol

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 90 · function

```
UAvidDNxEncoderProtocol::UAvidDNxEncoderProtocol(const FObjectInitializer & InObjInit)
```

AST · строки 90–101

```
91 Инициализирует — : Super(InObjInit) , bUncompressed(false) , NumberOfEncodingThreads(4) , bEncoderIsUncompressed(false) , DNxHRencoder(nullptr) , DNxUncEncoder(nullptr) , DNxUncCompressedParams() , DNxUncUncompressedParams() , MXFwriter(nullptr)
100 Пустое тело функции.
```

<a id="sym-432055"></a>

## UAvidDNxEncoderProtocol::SetupImpl

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 103 · function

```
bool UAvidDNxEncoderProtocol::SetupImpl()
```

AST · строки 103–113

```
105 Записывает в bEncoderIsUncompressed значение bUncompressed
107 Если (!InitializeEncoder())
109   Возвращает false
112 Возвращает Super::SetupImpl()
```

<a id="sym-432056"></a>

## UAvidDNxEncoderProtocol::InitializeEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 115 · function

```
bool UAvidDNxEncoderProtocol::InitializeEncoder()
```

AST · строки 115–131

```
117 Объявляет — unsigned int OutputBufferSize = 0;
118 Объявляет — const bool bEncoderInitialized = bEncoderIsUncompressed ? InitializeUncompressedEncoder(OutputBufferSize) : InitializeHRencoder(OutputBufferSize);
119 Если (bEncoderInitialized)
121   Объявляет — const unsigned int Width = (unsigned int)CaptureHost->GetSettings().Resolution.ResX;
122   Объявляет — const unsigned int Height = (unsigned int)CaptureHost->GetSettings().Resolution.ResY;
123   Объявляет — const unsigned int SubSampledBufferSize = ((Width * Height) / 2);
124   Вызывает SubSampledBuffer.Init(FY0CbY1Cr{ 0 }, SubSampledBufferSize)
126   Вызывает ensure(OutputBufferSize > 0)
127   Вызывает EncodedBuffer.Init(0, OutputBufferSize)
130 Возвращает bEncoderInitialized && EncodedBuffer.Num() > 0
```

<a id="sym-432057"></a>

## UAvidDNxEncoderProtocol::InitializeUncompressedEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 133 · function

```
bool UAvidDNxEncoderProtocol::InitializeUncompressedEncoder(unsigned int & OutEncodedBufferSize)
```

AST · строки 133–173

```
135 Объявляет — const DNXUncompressed_Options_t Options = { sizeof(DNXUncompressed_Options_t), NumberOfEncodingThreads, nullptr, DNxUncompressedErrorHandler };
143 Если (DNX_UNCOMPRESSED_ERR_SUCCESS != DNXUncompressed_CreateEncoder(&Options, &DNxUncEncoder))
145   Возвращает false
148 Объявляет — const unsigned int Width = (unsigned int)CaptureHost->GetSettings().Resolution.ResX;
149 Объявляет — const unsigned int Height = (unsigned int)CaptureHost->GetSettings().Resolution.ResY;
151 Записывает в DNxUncUncompressedParams значение DNXUncompressed_UncompressedParams_t { sizeof(DNXUncompressed_UncompressedParams_t), DNX_UNCOMPRESSED_CCO_YCbYCr, // color component order DNX_UNCOMPRESSED_CT_UCHAR, // component type Width, Height, 0, // row bytes DNX_UNCOMPRESSED_FL_FULL_FRAME, // frame layout 0 // row bytes 2 }
163 Записывает в DNxUncCompressedParams значение DNXUncompressed_CompressedParams_t { sizeof(DNXUncompressed_CompressedParams_t), false, // compress alpha 0 // slice count for RLE if compress alpha is enabled }
170 Записывает в OutEncodedBufferSize значение DNXUncompressed_GetCompressedBufSize(&DNxUncUncompressedParams, &DNxUncCompressedParams)
172 Возвращает true
```

<a id="sym-432058"></a>

## UAvidDNxEncoderProtocol::InitializeHRencoder

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 175 · function

```
bool UAvidDNxEncoderProtocol::InitializeHRencoder(unsigned int & OutEncodedBufferSize)
```

AST · строки 175–245

```
177 Объявляет — const int InitResult = DNX_Initialize();
178 Если (InitResult != DNX_NO_ERROR)
180   Объявляет — char ErrorMessage[256];
181   Вызывает DNX_GetErrorString(InitResult, &ErrorMessage[0])
182   Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Error initializing DNX SDK: %s", ErrorMessage)
183   Возвращает false
186 Объявляет — const DNX_UncompressedParams_t UncompressedParamsHR = { sizeof(DNX_UncompressedParams_t), DNX_CT_UCHAR, // Component type DNX_CV_709, // Color volume DNX_CF_YCbCr, // Color format DNX_CCO_YCbYCr_NoA, // Component order DNX_BFO_Progressive, // Field order DNX_RGT_Display, // Raster geometry type 0, // Interfield gap bytes 0, // Row bytes // Used only for DNX_CT_SHORT_2_14 0, // Black point 0, // White point 0, // ChromaExcursion // Used only for planar component orders 0 // Row bytes2 };
205 Объявляет — const unsigned int Width = (unsigned int)CaptureHost->GetSettings().Resolution.ResX;
206 Объявляет — const unsigned int Height = (unsigned int)CaptureHost->GetSettings().Resolution.ResY;
208 Объявляет — const DNX_CompressedParams_t CompressedParamsHR = { sizeof(DNX_CompressedParams_t), Width, Height, DNX_HQ_COMPRESSION_ID, DNX_CV_709, // Color volume DNX_CF_YCbCr, // Color format // Parameters below are used for RI only DNX_SSC_422, // Sub-sampling 8, // bit-depth, is used only for RI compression IDs 1, // PARC 1, // PARN 0, // CRC-presence 0, // VBR 0, // Alpha-presence 0, // Lossless alpha 0 // Premultiplied alpha };
228 Объявляет — const DNX_EncodeOperationParams_t OperationParams = { sizeof(DNX_EncodeOperationParams_t), NumberOfEncodingThreads };
234 Объявляет — const int CreateResult = DNX_CreateEncoder(&CompressedParamsHR, &UncompressedParamsHR, &OperationParams, &DNxHRencoder);
235 Если (CreateResult != DNX_NO_ERROR)
237   Объявляет — char ErrorMessage[256];
238   Вызывает DNX_GetErrorString(CreateResult, &ErrorMessage[0])
239   Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Error initializing DNX Encoder: %s", ErrorMessage)
240   Возвращает false
243 Записывает в OutEncodedBufferSize значение DNX_GetCompressedBufferSize(&CompressedParamsHR)
244 Возвращает true
```

<a id="sym-432059"></a>

## UAvidDNxEncoderProtocol::InitializeMXFwriter

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 247 · function

```
bool UAvidDNxEncoderProtocol::InitializeMXFwriter()
```

AST · строки 247–282

```
249 Объявляет — const DNXMXF_Options_t MXFoptions{ sizeof(DNXMXF_Options_t), nullptr, MXFerrorHandler };
250 Объявляет — const DNXMXF_Rational_t FrameRate { static_cast<unsigned int>(CaptureHost->GetCaptureFrameRate().Numerator * 1000), static_cast<unsigned int>(CaptureHost->GetCaptureFrameRate().Denominator * 1000) };
255 Объявляет — const DNXMXF_Rational_t AspectRatio = AspectRatioFromResolution(CaptureHost->GetSettings().Resolution);
256 Объявляет — const FString VideoOutPath = GenerateFilenameImpl(FFrameMetrics(), TEXT(".mxf"));
258 Объявляет — const DNXMXF_WriterParams_t MXFwriterParams { sizeof(DNXMXF_WriterParams_t), *VideoOutPath, DNXMXF_OP_1a, DNXMXF_WRAP_FRAME, FrameRate, VERSION_TEXT(EPIC_COMPANY_NAME), VERSION_TEXT(EPIC_PRODUCT_NAME), VERSION_STRINGIFY(ENGINE_VERSION_STRING), ProductUID, nullptr, AspectRatio, 0, 0, bEncoderIsUncompressed ? DNXMXF_ESSENCE_DNXUNCOMPRESSED : DNXMXF_ESSENCE_DNXHR_HD };
275 Если (DNXMXF_CreateWriter(&MXFoptions, &MXFwriterParams, &MXFwriter) != DNXMXF_SUCCESS)
277   Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Could not create MXF writer")
278   Возвращает false
281 Возвращает true
```

<a id="sym-432060"></a>

## UAvidDNxEncoderProtocol::GetFramePayload

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 289 · function

```
FFramePayloadPtr UAvidDNxEncoderProtocol::GetFramePayload(const FFrameMetrics & InFrameMetrics)
```

AST · строки 289–294

```
291 Объявляет — TSharedRef<FVideoFrameData, ESPMode::ThreadSafe> FrameData = MakeShared<FVideoFrameData, ESPMode::ThreadSafe>();
292 Записывает в FrameData->Metrics значение InFrameMetrics
293 Возвращает FrameData
```

<a id="sym-432061"></a>

## UAvidDNxEncoderProtocol::ProcessFrame

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 296 · function

```
void UAvidDNxEncoderProtocol::ProcessFrame(FCapturedFrameData InFrame)
```

AST · строки 296–381

```
299 Если (MXFwriter == nullptr)
301   Если (!InitializeMXFwriter())
303     Завершает вызов без значения
307 Объявляет — const double StartTime = FPlatformTime::Seconds();
309 Вызывает ensure(InFrame.ColorBuffer.Num() % 2 == 0)
310 Цикл — for (size_t InIdx = 0, OutIdx = 0; InIdx < InFrame.ColorBuffer.Num(); InIdx += 2, ++OutIdx)
312   Записывает в SubSampledBuffer[OutIdx] значение SubSample422(InFrame.ColorBuffer[InIdx], InFrame.ColorBuffer[InIdx + 1])
315 Объявляет — const char* InBuffer = (const char*)SubSampledBuffer.GetData();
316 Объявляет — const unsigned int InputBufferSize = SubSampledBuffer.Num() * 4;
318 Объявляет — char* OutBuffer = (char*)EncodedBuffer.GetData();
319 Объявляет — const int32 OutBufferSize = EncodedBuffer.Num();
320 Объявляет — unsigned int CompressedFrameSize = 0;
321 Объявляет — bool bEncodingSuccessful = false;
323 Объявляет — const double ConvertionTime = FPlatformTime::Seconds();
325 Если (bEncoderIsUncompressed)
327   Объявляет — const unsigned int UncompressedBufferSize = DNXUncompressed_GetUncompressedBufSize(&DNxUncUncompressedParams);
329   Объявляет — const DNXUncompressed_Err_t EncodeStatus = DNXUncompressed_EncodeFrame( DNxUncEncoder, &DNxUncUncompressedParams, &DNxUncCompressedParams, InBuffer, UncompressedBufferSize, OutBuffer, OutBufferSize, &CompressedFrameSize);
338   Записывает в bEncodingSuccessful значение EncodeStatus == DNX_UNCOMPRESSED_ERR_SUCCESS
340 Иначе
342   Объявляет — const int EncodeStatus = DNX_EncodeFrame( DNxHRencoder, InBuffer, OutBuffer, InputBufferSize, OutBufferSize, &CompressedFrameSize);
350   Если (EncodeStatus != DNX_NO_ERROR)
352     Объявляет — char ErrorString[256];
353     Вызывает DNX_GetErrorString(EncodeStatus, ErrorString)
354     Объявляет — FVideoFrameData* FramePayload = InFrame.GetPayload<FVideoFrameData>();
355     Объявляет — int32 FrameNumberDisplay = FramePayload->Metrics.FrameNumber;
356     Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Unable to encode Frame:%d %s", FrameNumberDisplay, ErrorString)
359   Записывает в bEncodingSuccessful значение EncodeStatus == DNX_NO_ERROR
362 Если (bEncodingSuccessful)
364   Вызывает DNXMXF_WriteFrame(MXFwriter, OutBuffer, CompressedFrameSize)
367 Объявляет — const double EndTime = FPlatformTime::Seconds();
369 Объявляет — const double ConversionDeltaTimeMs = (ConvertionTime - StartTime) * 1000.0;
370 Объявляет — const double CodecDeltaTimeMs = (EndTime - ConvertionTime) * 1000.0;
371 Объявляет — const double TotalDeltaTimeMs = (EndTime - StartTime) * 1000.0;
373 Объявляет — FVideoFrameData* FramePayload = InFrame.GetPayload<FVideoFrameData>();
374 Вызывает UE_LOGF(LogAvidDNxMedia, Verbose, "Processing Frame:%dx%d Frame:%d Conversion:%fms Codec:%fms Total:%fms", InFrame.BufferSize.X, InFrame.BufferSize.Y, FramePayload->Metrics.FrameNumber, ConversionDeltaTimeMs, CodecDeltaTimeMs, TotalDeltaTimeMs)
```

<a id="sym-432062"></a>

## UAvidDNxEncoderProtocol::DestroyEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 383 · function

```
void UAvidDNxEncoderProtocol::DestroyEncoder()
```

AST · строки 383–400

```
385 Если (bEncoderIsUncompressed)
387   Если (DNxUncEncoder)
389     Вызывает DNXUncompressed_DestroyEncoder(DNxUncEncoder)
392 Иначе
394   Если (DNxHRencoder)
396     Вызывает DNX_DeleteEncoder(DNxHRencoder)
398   Вызывает DNX_Finalize()
```

<a id="sym-432063"></a>

## UAvidDNxEncoderProtocol::DestroyMXFwriter

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 402 · function

```
void UAvidDNxEncoderProtocol::DestroyMXFwriter()
```

AST · строки 402–412

```
404 Если (MXFwriter)
406   Если (DNXMXF_FinishWrite(MXFwriter) != DNXMXF_SUCCESS)
408     Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Could not finish writing to MXF")
410   Вызывает DNXMXF_DestroyWriter(MXFwriter)
```

<a id="sym-432064"></a>

## UAvidDNxEncoderProtocol::FinalizeImpl

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.cpp, строка 414 · function

```
void UAvidDNxEncoderProtocol::FinalizeImpl()
```

AST · строки 414–420

```
416 Вызывает Super::FinalizeImpl()
418 Вызывает DestroyMXFwriter()
419 Вызывает DestroyEncoder()
```

<a id="sym-432065"></a>

## UAvidDNxEncoderProtocol::UAvidDNxEncoderProtocol

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.h, строка 26 · prototype

```
UAvidDNxEncoderProtocol::UAvidDNxEncoderProtocol(const FObjectInitializer & InObjInit)
```

[Разбор связанной реализации](symbols-0433.md#sym-432054)

<a id="sym-432066"></a>

## UAvidDNxEncoderProtocol::SetupImpl

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.h, строка 29 · prototype

```
bool UAvidDNxEncoderProtocol::SetupImpl()
```

[Разбор связанной реализации](symbols-0433.md#sym-432055)

<a id="sym-432067"></a>

## UAvidDNxEncoderProtocol::FinalizeImpl

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.h, строка 30 · prototype

```
void UAvidDNxEncoderProtocol::FinalizeImpl()
```

[Разбор связанной реализации](symbols-0433.md#sym-432064)

<a id="sym-432068"></a>

## UAvidDNxEncoderProtocol::GetFramePayload

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.h, строка 31 · prototype

```
FFramePayloadPtr UAvidDNxEncoderProtocol::GetFramePayload(const FFrameMetrics & InFrameMetrics)
```

[Разбор связанной реализации](symbols-0433.md#sym-432060)

<a id="sym-432069"></a>

## UAvidDNxEncoderProtocol::ProcessFrame

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.h, строка 32 · prototype

```
void UAvidDNxEncoderProtocol::ProcessFrame(FCapturedFrameData InFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432061)

<a id="sym-432070"></a>

## UAvidDNxEncoderProtocol::InitializeEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.h, строка 48 · prototype

```
bool UAvidDNxEncoderProtocol::InitializeEncoder()
```

[Разбор связанной реализации](symbols-0433.md#sym-432056)

<a id="sym-432071"></a>

## UAvidDNxEncoderProtocol::InitializeUncompressedEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.h, строка 49 · prototype

```
bool UAvidDNxEncoderProtocol::InitializeUncompressedEncoder(unsigned int & OutEncodedBufferSize)
```

[Разбор связанной реализации](symbols-0433.md#sym-432057)

<a id="sym-432072"></a>

## UAvidDNxEncoderProtocol::InitializeHRencoder

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.h, строка 50 · prototype

```
bool UAvidDNxEncoderProtocol::InitializeHRencoder(unsigned int & OutEncodedBufferSize)
```

[Разбор связанной реализации](symbols-0433.md#sym-432058)

<a id="sym-432073"></a>

## UAvidDNxEncoderProtocol::InitializeMXFwriter

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.h, строка 51 · prototype

```
bool UAvidDNxEncoderProtocol::InitializeMXFwriter()
```

[Разбор связанной реализации](symbols-0433.md#sym-432059)

<a id="sym-432074"></a>

## UAvidDNxEncoderProtocol::DestroyEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.h, строка 53 · prototype

```
void UAvidDNxEncoderProtocol::DestroyEncoder()
```

[Разбор связанной реализации](symbols-0433.md#sym-432062)

<a id="sym-432075"></a>

## UAvidDNxEncoderProtocol::DestroyMXFwriter

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxEncoderProtocol.h, строка 54 · prototype

```
void UAvidDNxEncoderProtocol::DestroyMXFwriter()
```

[Разбор связанной реализации](symbols-0433.md#sym-432063)

<a id="sym-432076"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxMediaModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogAvidDNxMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-432077"></a>

## FAvidDNxMediaModule::StartupModule

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxMediaModule.cpp, строка 17 · function

```
void FAvidDNxMediaModule::StartupModule()
```

AST · строки 17–25

```
19 Записывает в LibHandleDNx значение LoadDll(TEXT("DNxHR.dll"))
20 Записывает в LibHandleMXF значение LoadDll(TEXT("DNxMXF-dynamic.dll"))
21 Записывает в LibHandleDNxUncompressed значение LoadDll(TEXT("DNxUncompressedSDK.dll"))
24 Вызывает FName::AddNameToDisplayStringExemption(TEXT("DNxHR"))
```

<a id="sym-432078"></a>

## FAvidDNxMediaModule::ShutdownModule

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxMediaModule.cpp, строка 27 · function

```
void FAvidDNxMediaModule::ShutdownModule()
```

AST · строки 27–32

```
29 Вызывает FreeDll(LibHandleDNx)
30 Вызывает FreeDll(LibHandleMXF)
31 Вызывает FreeDll(LibHandleDNxUncompressed)
```

<a id="sym-432079"></a>

## FAvidDNxMediaModule::LoadDll

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxMediaModule.cpp, строка 34 · function

```
void * FAvidDNxMediaModule::LoadDll(const TCHAR * InDllName)
```

AST · строки 34–66

```
36 Объявляет — void* DllHandle = nullptr;
40 Ветка препроцессора — #if 0
42   Объявляет — FString DllPath = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("AvidDNxMedia"))->GetBaseDir(), TEXT("/Binaries/ThirdParty/Win64"));
43   Вызывает FPlatformProcess::PushDllDirectory(*DllPath)
44   Записывает в DllPath значение FPaths::Combine(DllPath, InDllName)
46   Если (!FPaths::FileExists(DllPath))
48     Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Failed to find the binary folder for %ls. Plug-in will not be functional.", InDllName)
49     Возвращает nullptr
52   Записывает в DllHandle значение FPlatformProcess::GetDllHandle(*DllPath)
53   Если (!DllHandle)
55     Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Failed to load required library %ls. Plug-in will not be functional.", *DllPath)
57   Ветка препроцессора — #else
58     Записывает в DllHandle значение FPlatformProcess::GetDllHandle(InDllName)
59     Если (!DllHandle)
61       Вызывает UE_LOGF(LogAvidDNxMedia, Error, "Failed to load required library %ls. Plug-in will not be functional.", InDllName)
65 Возвращает DllHandle
```

<a id="sym-432080"></a>

## FAvidDNxMediaModule::FreeDll

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxMediaModule.cpp, строка 68 · function

```
void FAvidDNxMediaModule::FreeDll(void * OutHandle)
```

AST · строки 68–75

```
70 Если (OutHandle)
72   Вызывает FPlatformProcess::FreeDllHandle(OutHandle)
73   Записывает в OutHandle значение nullptr
```

<a id="sym-432081"></a>

## FAvidDNxMediaModule::SupportsDynamicReloading

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxMediaModule.cpp, строка 78 · function

```
bool FAvidDNxMediaModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–81

```
80 Возвращает false
```

<a id="sym-432082"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/AvidDNxMedia/Source/Source/Private/AvidDNxMediaModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvidDNxMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-432083"></a>

## UMovieGraphAvidDNxHRNode::UMovieGraphAvidDNxHRNode

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 18 · function

```
UMovieGraphAvidDNxHRNode::UMovieGraphAvidDNxHRNode()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-432084"></a>

## UMovieGraphAvidDNxHRNode::GetNodeTitle

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 23 · function

```
FText UMovieGraphAvidDNxHRNode::GetNodeTitle(const bool bGetDescriptive) const
```

AST · строки 23–27

```
25 Объявляет — static const FText AvidDNxHRNodeName = NSLOCTEXT("MovieGraphNodes", "NodeName_AvidDNxHR", "Avid DNxHR Movie");
26 Возвращает AvidDNxHRNodeName
```

<a id="sym-432085"></a>

## UMovieGraphAvidDNxHRNode::GetMenuCategory

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 29 · function

```
FText UMovieGraphAvidDNxHRNode::GetMenuCategory() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "AvidDNxHRNode_Category", "Output Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает NSLOCTEXT("MovieGraphNodes", "AvidDNxHRNode_Category", "Output Type")
```

<a id="sym-432086"></a>

## UMovieGraphAvidDNxHRNode::GetKeywords

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 34 · function

```
FText UMovieGraphAvidDNxHRNode::GetKeywords() const
```

AST · строки 34–38

```
36 Объявляет — static const FText Keywords = NSLOCTEXT("MovieGraphNodes", "AvidDNxHRGraphNode_Keywords", "avid dnxhr mxf mov movie video");
37 Возвращает Keywords
```

<a id="sym-432087"></a>

## UMovieGraphAvidDNxHRNode::GetNodeTitleColor

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 40 · function

```
FLinearColor UMovieGraphAvidDNxHRNode::GetNodeTitleColor() const
```

AST · строки 40–44

```
42 Объявляет — static const FLinearColor AvidDNxHRNodeColor = FLinearColor(0.047f, 0.654f, 0.537f);
43 Возвращает AvidDNxHRNodeColor
```

<a id="sym-432088"></a>

## UMovieGraphAvidDNxHRNode::GetIconAndTint

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 46 · function

```
FSlateIcon UMovieGraphAvidDNxHRNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 46–52

```
48 Объявляет — static const FSlateIcon AvidDNxHRIcon = FSlateIcon(FName("MovieRenderPipelineStyle"), "MovieRenderPipeline.Graph.Icon.RenderMovieFile");
50 Записывает в OutColor значение FLinearColor::White
51 Возвращает AvidDNxHRIcon
```

<a id="sym-432089"></a>

## UMovieGraphAvidDNxHRNode::GetBasicConfigShortDisplayName

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 54 · function

```
FText UMovieGraphAvidDNxHRNode::GetBasicConfigShortDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieGraphNodes", "BasicConfigShortName_AVID", "AVID". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает NSLOCTEXT("MovieGraphNodes", "BasicConfigShortName_AVID", "AVID")
```

<a id="sym-432090"></a>

## UMovieGraphAvidDNxHRNode::Initialize_GameThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 60 · function

```
TUniquePtr<MovieRenderGraph::IVideoCodecWriter> UMovieGraphAvidDNxHRNode::Initialize_GameThread(const FMovieGraphVideoNodeInitializationContext & InInitializationContext)
```

AST · строки 60–120

```
62 Объявляет — bool bIncludeCDOs = true;
63 Объявляет — constexpr bool bExactMatch = true;
64 Объявляет — UMovieGraphGlobalOutputSettingNode* OutputSetting = InInitializationContext.EvaluatedConfig->GetSettingForBranch<UMovieGraphGlobalOutputSettingNode>(GlobalsPinName, bIncludeCDOs, bExactMatch);
67 Записывает в bIncludeCDOs значение false
68 Объявляет — const UMovieGraphAvidDNxHRNode* EvaluatedNode = Cast<UMovieGraphAvidDNxHRNode>( InInitializationContext.EvaluatedConfig->GetSettingForBranch(GetClass(), InInitializationContext.PassData->Key.RootBranchName, bIncludeCDOs, bExactMatch));
70 Вызывает checkf(EvaluatedNode, TEXT("Avid DNxHR node could not be found in the graph in branch [%s]."), *InInitializationContext.PassData->Key.RootBranchName.ToString())
72 Объявляет — const FFrameRate SourceFrameRate = InInitializationContext.Pipeline->GetDataSourceInstance()->GetDisplayRate();
73 Объявляет — const FFrameRate EffectiveFrameRate = UMovieGraphBlueprintLibrary::GetEffectiveFrameRate(OutputSetting, SourceFrameRate);
76 Объявляет — FTimecode StartTimecode;
77 Если (OutputSetting->bOverride_CustomTimecodeStart)
79   Объявляет — const int32 OutputFrameNumber = InInitializationContext.TraversalContext->Time.OutputFrameNumber;
82   Записывает в StartTimecode значение FTimecode::FromFrameNumber( OutputFrameNumber + OutputSetting->CustomTimecodeStart.ToFrameNumber(EffectiveFrameRate).Value, EffectiveFrameRate, OutputSetting->bDropFrameTimecode)
87 Иначе
90   Записывает в StartTimecode значение InInitializationContext.TraversalContext->Time.RootTimeCode
93 Объявляет — FAvidDNxEncoderOptions Options;
94 Записывает в Options.OutputFilename значение InInitializationContext.FileName
95 Записывает в Options.Width значение InInitializationContext.Resolution.X
96 Записывает в Options.Height значение InInitializationContext.Resolution.Y
97 Записывает в Options.Quality значение EvaluatedNode->Quality
98 Записывает в Options.FrameRate значение EffectiveFrameRate
99 Записывает в Options.bCompress значение true
100 Записывает в Options.NumberOfEncodingThreads значение 4
101 Записывает в Options.bDropFrameTimecode значение OutputSetting->bDropFrameTimecode
102 Записывает в Options.StartTimecode значение StartTimecode
105 Если (EvaluatedNode->Quality == EAvidDNxEncoderQuality::RGB444_12bit)
107   Записывает в Options.bConvertToSrgb значение false
109 Иначе
111   Записывает в Options.bConvertToSrgb значение !(EvaluatedNode->bOverride_OCIOConfiguration && EvaluatedNode->OCIOConfiguration.bIsEnabled && InInitializationContext.bAllowOCIO)
114 Объявляет — TUniquePtr<FAvidWriter> NewWriter = MakeUnique<FAvidWriter>();
115 Записывает в NewWriter->Writer значение MakeUnique<FAvidDNxEncoder>(Options)
117 Записывает в CachedPipeline значение InInitializationContext.Pipeline
119 Возвращает NewWriter
```

<a id="sym-432091"></a>

## UMovieGraphAvidDNxHRNode::Initialize_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 122 · function

```
bool UMovieGraphAvidDNxHRNode::Initialize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

AST · строки 122–132

```
124 Объявляет — const FAvidWriter* CodecWriter = static_cast<FAvidWriter*>(InWriter);
125 Если (!CodecWriter->Writer->Initialize())
127   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to initialize Avid DNxHR writer.")
128   Возвращает false
131 Возвращает true
```

<a id="sym-432092"></a>

## UMovieGraphAvidDNxHRNode::WriteFrame_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 134 · function

```
void UMovieGraphAvidDNxHRNode::WriteFrame_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<FMovieGraphPassData> && InCompositePasses,TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FString & InBranchName)
```

AST · строки 134–200

```
136 Объявляет — const FAvidWriter* CodecWriter = static_cast<FAvidWriter*>(InWriter);
138 Объявляет — const UE::MovieGraph::FMovieGraphSampleState* Payload = InPixelData->GetPayload<UE::MovieGraph::FMovieGraphSampleState>();
140 Объявляет — constexpr bool bIncludeCDOs = false;
141 Объявляет — constexpr bool bExactMatch = true;
142 Объявляет — const FName BranchName = Payload->TraversalContext.RenderDataIdentifier.RootBranchName;
143 Объявляет — const UMovieGraphAvidDNxHRNode* EvaluatedNode = Cast<UMovieGraphAvidDNxHRNode>( InEvaluatedConfig->GetSettingForBranch(GetClass(), BranchName, bIncludeCDOs, bExactMatch));
145 Вызывает checkf(EvaluatedNode, TEXT("Avid DNxHR node could not be found in the graph in branch [%s]."), *BranchName.ToString())
147 Объявляет — TArray<FPixelPreProcessor> PixelPreProcessors;
150 Ветка препроцессора — #if WITH_OCIO
151   Если (FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessor(Payload, CachedPipeline.Get(), InEvaluatedConfig, EvaluatedNode->OCIOConfiguration, EvaluatedNode->OCIOContext, PixelPreProcessors))
153     Вызывает PixelPreProcessors.Pop()(InPixelData)
158 Объявляет — const int32 BitDepth = ((EvaluatedNode->Quality == EAvidDNxEncoderQuality::HQX_10bit) || (EvaluatedNode->Quality == EAvidDNxEncoderQuality::RGB444_12bit)) ? 16 : 8;
159 Объявляет — const TUniquePtr<FImagePixelData> QuantizedPixelData = UE::MoviePipeline::QuantizeImagePixelDataToBitDepth(InPixelData, BitDepth, nullptr, CodecWriter->Writer->GetOptions().bConvertToSrgb);
162 Перебор — for (const FMovieGraphPassData& CompositePass : InCompositePasses)
166   Выбор ветви — switch (QuantizedPixelData->GetType())
168     Ветка EImagePixelType::Color
169       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FColor>(CompositePass.Value->MoveImageDataToNew()))
170       Выходит из ближайшего цикла или switch — break;
171     Ветка EImagePixelType::Float16
172       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FFloat16Color>(CompositePass.Value->MoveImageDataToNew()))
173       Выходит из ближайшего цикла или switch — break;
174     Ветка EImagePixelType::Float32
175       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FLinearColor>(CompositePass.Value->MoveImageDataToNew()))
176       Выходит из ближайшего цикла или switch — break;
181 Объявляет — FImagePixelData* PixelData = QuantizedPixelData.Get();
182 Перебор — for (const FPixelPreProcessor& PreProcessor : PixelPreProcessors)
185   Вызывает PreProcessor(PixelData)
188 Объявляет — const void* Data = nullptr;
189 Объявляет — int64 DataSize;
190 Вызывает QuantizedPixelData->GetRawData(Data, DataSize)
192 Если (BitDepth == 8)
194   Вызывает CodecWriter->Writer->WriteFrame((uint8*)Data)
196 Иначе
198   Вызывает CodecWriter->Writer->WriteFrame_16bit((FFloat16Color*)Data)
```

<a id="sym-432093"></a>

## UMovieGraphAvidDNxHRNode::BeginFinalize_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 202 · function

```
void UMovieGraphAvidDNxHRNode::BeginFinalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

AST · строки 202–205

```
204 Завершает вызов без значения
```

<a id="sym-432094"></a>

## UMovieGraphAvidDNxHRNode::Finalize_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 207 · function

```
void UMovieGraphAvidDNxHRNode::Finalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

AST · строки 207–212

```
210 Объявляет — const FAvidWriter* CodecWriter = static_cast<FAvidWriter*>(InWriter);
211 Вызывает CodecWriter->Writer->Finalize()
```

<a id="sym-432095"></a>

## UMovieGraphAvidDNxHRNode::GetFilenameExtension

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 214 · function

```
const TCHAR * UMovieGraphAvidDNxHRNode::GetFilenameExtension() const
```

Возвращает результат TEXT с аргументами "mxf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–218

```
217 Возвращает TEXT("mxf")
```

<a id="sym-432096"></a>

## UMovieGraphAvidDNxHRNode::IsAudioSupported

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 220 · function

```
bool UMovieGraphAvidDNxHRNode::IsAudioSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 220–224

```
223 Возвращает false
```

<a id="sym-432097"></a>

## UMovieGraphAvidDNxHRNode::UpdateTelemetry

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 226 · function

```
void UMovieGraphAvidDNxHRNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesAvid из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–229

```
228 Записывает в InTelemetry->bUsesAvid значение true
```

<a id="sym-432098"></a>

## UMovieGraphAvidDNxHRNode::InjectNodesPostEvaluation

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.cpp, строка 231 · function

```
void UMovieGraphAvidDNxHRNode::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

AST · строки 231–251

```
233 Если (bEnableBurnIn)
235   Объявляет — UMovieGraphOutputBurnInNode* BurnInNode = NewObject<UMovieGraphOutputBurnInNode>(InEvaluatedConfig);
236   Записывает в BurnInNode->bOverride_OutputName значение true
237   Записывает в BurnInNode->bOverride_FileNameFormat значение true
238   Записывает в BurnInNode->bOverride_OutputRestriction значение true
239   Записывает в BurnInNode->bOverride_LayerNameFormat значение true
240   Записывает в BurnInNode->bOverride_BurnInClass значение true
241   Записывает в BurnInNode->bOverride_bCompositeOntoFinalImage значение true
242   Записывает в BurnInNode->OutputName значение TEXT("Avid")
243   Записывает в BurnInNode->FileNameFormat значение BurnInFileNameFormat
244   Записывает в BurnInNode->OutputRestriction значение FSoftClassPath(GetClass())
245   Записывает в BurnInNode->LayerNameFormat значение TEXT("")
246   Записывает в BurnInNode->BurnInClass значение BurnInClass
247   Записывает в BurnInNode->bCompositeOntoFinalImage значение bCompositeOntoFinalImage
249   Вызывает OutInjectedNodes.Add(BurnInNode)
```

<a id="sym-432099"></a>

## UMovieGraphAvidDNxHRNode::UMovieGraphAvidDNxHRNode

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 20 · prototype

```
UMovieGraphAvidDNxHRNode::UMovieGraphAvidDNxHRNode()
```

[Разбор связанной реализации](symbols-0433.md#sym-432083)

<a id="sym-432100"></a>

## UMovieGraphAvidDNxHRNode::GetNodeTitle

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 23 · prototype

```
FText UMovieGraphAvidDNxHRNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432084)

<a id="sym-432101"></a>

## UMovieGraphAvidDNxHRNode::GetMenuCategory

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 24 · prototype

```
FText UMovieGraphAvidDNxHRNode::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432085)

<a id="sym-432102"></a>

## UMovieGraphAvidDNxHRNode::GetKeywords

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 25 · prototype

```
FText UMovieGraphAvidDNxHRNode::GetKeywords() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432086)

<a id="sym-432103"></a>

## UMovieGraphAvidDNxHRNode::GetNodeTitleColor

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 26 · prototype

```
FLinearColor UMovieGraphAvidDNxHRNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432087)

<a id="sym-432104"></a>

## UMovieGraphAvidDNxHRNode::GetIconAndTint

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 27 · prototype

```
FSlateIcon UMovieGraphAvidDNxHRNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432088)

<a id="sym-432105"></a>

## UMovieGraphAvidDNxHRNode::GetBasicConfigShortDisplayName

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 30 · prototype

```
FText UMovieGraphAvidDNxHRNode::GetBasicConfigShortDisplayName() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432089)

Комментарий исходника

```
UMovieGraphFileOutputNode Interface
```

<a id="sym-432106"></a>

## UMovieGraphAvidDNxHRNode::Initialize_GameThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 36 · prototype

```
TUniquePtr<MovieRenderGraph::IVideoCodecWriter> UMovieGraphAvidDNxHRNode::Initialize_GameThread(const FMovieGraphVideoNodeInitializationContext & InInitializationContext)
```

[Разбор связанной реализации](symbols-0433.md#sym-432090)

Комментарий исходника

```
UMovieGraphVideoOutputNode Interface
```

<a id="sym-432107"></a>

## UMovieGraphAvidDNxHRNode::Initialize_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 37 · prototype

```
bool UMovieGraphAvidDNxHRNode::Initialize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0433.md#sym-432091)

<a id="sym-432108"></a>

## UMovieGraphAvidDNxHRNode::WriteFrame_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 38 · prototype

```
void UMovieGraphAvidDNxHRNode::WriteFrame_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<FMovieGraphPassData> && InCompositePasses,TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FString & InBranchName)
```

[Разбор связанной реализации](symbols-0433.md#sym-432092)

<a id="sym-432109"></a>

## UMovieGraphAvidDNxHRNode::BeginFinalize_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 39 · prototype

```
void UMovieGraphAvidDNxHRNode::BeginFinalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0433.md#sym-432093)

<a id="sym-432110"></a>

## UMovieGraphAvidDNxHRNode::Finalize_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 40 · prototype

```
void UMovieGraphAvidDNxHRNode::Finalize_EncodeThread(MovieRenderGraph::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0433.md#sym-432094)

<a id="sym-432111"></a>

## UMovieGraphAvidDNxHRNode::GetFilenameExtension

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 41 · prototype

```
const TCHAR * UMovieGraphAvidDNxHRNode::GetFilenameExtension() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432095)

<a id="sym-432112"></a>

## UMovieGraphAvidDNxHRNode::IsAudioSupported

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 42 · prototype

```
bool UMovieGraphAvidDNxHRNode::IsAudioSupported() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432096)

<a id="sym-432113"></a>

## UMovieGraphAvidDNxHRNode::UpdateTelemetry

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 46 · prototype

```
void UMovieGraphAvidDNxHRNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432097)

Комментарий исходника

```
UMovieGraphSettingNode Interface
```

<a id="sym-432114"></a>

## UMovieGraphAvidDNxHRNode::InjectNodesPostEvaluation

Plugins/Media/AvidDNxMedia/Source/Source/Private/MovieGraphAvidDNxHRNode.h, строка 50 · prototype

```
void UMovieGraphAvidDNxHRNode::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

[Разбор связанной реализации](symbols-0433.md#sym-432098)

Комментарий исходника

```
IMovieGraphEvaluationNodeInjector Interface
```

<a id="sym-432115"></a>

## UMoviePipelineAvidDNxOutput::Initialize_GameThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.cpp, строка 18 · function

```
TUniquePtr<MovieRenderPipeline::IVideoCodecWriter> UMoviePipelineAvidDNxOutput::Initialize_GameThread(const FString & InFileName,FIntPoint InResolution,EImagePixelType InPixelType,ERGBFormat InPixelFormat,uint8 InBitDepth,uint8 InNumChannels)
```

AST · строки 18–42

```
20 Объявляет — UMoviePipelineOutputSetting* OutputSettings = GetPipeline()->GetPipelinePrimaryConfig()->FindSetting<UMoviePipelineOutputSetting>();
21 Если (!OutputSettings)
23   Возвращает nullptr
27 Объявляет — FAvidDNxEncoderOptions Options;
28 Записывает в Options.OutputFilename значение InFileName
29 Записывает в Options.Width значение InResolution.X
30 Записывает в Options.Height значение InResolution.Y
31 Записывает в Options.FrameRate значение GetPipeline()->GetPipelinePrimaryConfig()->GetEffectiveFrameRate(GetPipeline()->GetTargetSequence())
32 Записывает в Options.bCompress значение bUseCompression
33 Записывает в Options.NumberOfEncodingThreads значение NumberOfEncodingThreads
35 Объявляет — TUniquePtr<FAvidDNxEncoder> Encoder = MakeUnique<FAvidDNxEncoder>(Options);
37 Объявляет — TUniquePtr<FAvidWriter> OutWriter = MakeUnique<FAvidWriter>();
38 Записывает в OutWriter->Writer значение MoveTemp(Encoder)
39 Записывает в OutWriter->FileName значение InFileName
41 Возвращает OutWriter
```

<a id="sym-432116"></a>

## UMoviePipelineAvidDNxOutput::Initialize_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.cpp, строка 44 · function

```
bool UMoviePipelineAvidDNxOutput::Initialize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

AST · строки 44–53

```
46 Объявляет — FAvidWriter* CodecWriter = static_cast<FAvidWriter*>(InWriter);
47 Если (!CodecWriter->Writer->Initialize())
49   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to initialize Avid DNxHD/Avid DNxHR Writer.")
50   Возвращает false
52 Возвращает true
```

<a id="sym-432117"></a>

## UMoviePipelineAvidDNxOutput::WriteFrame_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.cpp, строка 55 · function

```
void UMoviePipelineAvidDNxOutput::WriteFrame_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<MoviePipeline::FCompositePassInfo> && InCompositePasses)
```

AST · строки 55–95

```
57 Объявляет — FAvidWriter* CodecWriter = static_cast<FAvidWriter*>(InWriter);
60 Объявляет — TUniquePtr<FImagePixelData> QuantizedPixelData = UE::MoviePipeline::QuantizeImagePixelDataToBitDepth(InPixelData, 8, nullptr, InWriter->bConvertToSrgb);
63 Объявляет — TArray<FPixelPreProcessor> PixelPreProcessors;
64 Перебор — for (const MoviePipeline::FCompositePassInfo& CompositePass : InCompositePasses)
68   Выбор ветви — switch (QuantizedPixelData->GetType())
70     Ветка EImagePixelType::Color
71       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FColor>(CompositePass.PixelData->MoveImageDataToNew()))
72       Выходит из ближайшего цикла или switch — break;
73     Ветка EImagePixelType::Float16
74       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FFloat16Color>(CompositePass.PixelData->MoveImageDataToNew()))
75       Выходит из ближайшего цикла или switch — break;
76     Ветка EImagePixelType::Float32
77       Вызывает PixelPreProcessors.Add(TAsyncCompositeImage<FLinearColor>(CompositePass.PixelData->MoveImageDataToNew()))
78       Выходит из ближайшего цикла или switch — break;
83 Объявляет — FImagePixelData* PixelData = QuantizedPixelData.Get();
84 Перебор — for (const FPixelPreProcessor& PreProcessor : PixelPreProcessors)
87   Вызывает PreProcessor(PixelData)
90 Объявляет — const void* Data = nullptr;
91 Объявляет — int64 DataSize;
92 Вызывает QuantizedPixelData->GetRawData(Data, DataSize)
94 Вызывает CodecWriter->Writer->WriteFrame((uint8*)Data)
```

<a id="sym-432118"></a>

## UMoviePipelineAvidDNxOutput::BeginFinalize_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.cpp, строка 97 · function

```
void UMoviePipelineAvidDNxOutput::BeginFinalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

AST · строки 97–101

```
100 Завершает вызов без значения
```

<a id="sym-432119"></a>

## UMoviePipelineAvidDNxOutput::Finalize_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.cpp, строка 103 · function

```
void UMoviePipelineAvidDNxOutput::Finalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

AST · строки 103–108

```
106 Объявляет — FAvidWriter* CodecWriter = static_cast<FAvidWriter*>(InWriter);
107 Вызывает CodecWriter->Writer->Finalize()
```

<a id="sym-432120"></a>

## UMoviePipelineAvidDNxOutput::UpdateTelemetry

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.cpp, строка 110 · function

```
void UMoviePipelineAvidDNxOutput::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesAvid из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в InTelemetry->bUsesAvid значение true
```

<a id="sym-432121"></a>

## UMoviePipelineAvidDNxOutput::UMoviePipelineAvidDNxOutput

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.h, строка 17 · function

```
UMoviePipelineAvidDNxOutput::UMoviePipelineAvidDNxOutput()
```

AST · строки 17–22

```
18 Инициализирует — : UMoviePipelineVideoOutputBase() , bUseCompression(true) , NumberOfEncodingThreads(4)
21 Пустое тело функции.
```

<a id="sym-432122"></a>

## UMoviePipelineAvidDNxOutput::Initialize_GameThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.h, строка 26 · prototype

```
TUniquePtr<MovieRenderPipeline::IVideoCodecWriter> UMoviePipelineAvidDNxOutput::Initialize_GameThread(const FString & InFileName,FIntPoint InResolution,EImagePixelType InPixelType,ERGBFormat InPixelFormat,uint8 InBitDepth,uint8 InNumChannels)
```

[Разбор связанной реализации](symbols-0433.md#sym-432115)

Комментарий исходника

```
UMoviePipelineVideoOutputBase Interface
```

<a id="sym-432123"></a>

## UMoviePipelineAvidDNxOutput::Initialize_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.h, строка 27 · prototype

```
bool UMoviePipelineAvidDNxOutput::Initialize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0433.md#sym-432116)

<a id="sym-432124"></a>

## UMoviePipelineAvidDNxOutput::WriteFrame_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.h, строка 28 · prototype

```
void UMoviePipelineAvidDNxOutput::WriteFrame_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<MoviePipeline::FCompositePassInfo> && InCompositePasses)
```

[Разбор связанной реализации](symbols-0433.md#sym-432117)

<a id="sym-432125"></a>

## UMoviePipelineAvidDNxOutput::BeginFinalize_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.h, строка 29 · prototype

```
void UMoviePipelineAvidDNxOutput::BeginFinalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0433.md#sym-432118)

<a id="sym-432126"></a>

## UMoviePipelineAvidDNxOutput::Finalize_EncodeThread

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.h, строка 30 · prototype

```
void UMoviePipelineAvidDNxOutput::Finalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

[Разбор связанной реализации](symbols-0433.md#sym-432119)

<a id="sym-432127"></a>

## UMoviePipelineAvidDNxOutput::GetFilenameExtension

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.h, строка 31 · function

```
const TCHAR * UMoviePipelineAvidDNxOutput::GetFilenameExtension() const
```

Возвращает результат TEXT с аргументами "mxf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("mxf")
```

<a id="sym-432128"></a>

## UMoviePipelineAvidDNxOutput::IsAudioSupported

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.h, строка 32 · function

```
bool UMoviePipelineAvidDNxOutput::IsAudioSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-432129"></a>

## UMoviePipelineAvidDNxOutput::GetDisplayText

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.h, строка 37 · function

```
FText UMoviePipelineAvidDNxOutput::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "AvidDNx_DisplayName", "Avid DNx [8bit]". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает NSLOCTEXT("MovieRenderPipeline", "AvidDNx_DisplayName", "Avid DNx [8bit]")
```

<a id="sym-432130"></a>

## UMoviePipelineAvidDNxOutput::UpdateTelemetry

Plugins/Media/AvidDNxMedia/Source/Source/Private/MoviePipelineAvidDNxOutput.h, строка 42 · prototype

```
void UMoviePipelineAvidDNxOutput::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432120)

Комментарий исходника

```
UMoviePipelineSetting Interface
```

<a id="sym-432131"></a>

## FAvidDNxEncoderOptions::FAvidDNxEncoderOptions

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 46 · function

```
FAvidDNxEncoderOptions::FAvidDNxEncoderOptions()
```

AST · строки 46–55

```
47 Инициализирует — : OutputFilename() , Width(0) , Height(0) , Quality(EAvidDNxEncoderQuality::HQ_8bit) , FrameRate(30, 1) , bCompress(true) , NumberOfEncodingThreads(0) , bDropFrameTimecode(false)
55 Пустое тело функции.
```

<a id="sym-432132"></a>

## FAvidDNxEncoder::FAvidDNxEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 95 · prototype

```
FAvidDNxEncoder::FAvidDNxEncoder(const FAvidDNxEncoderOptions & InOptions)
```

[Разбор связанной реализации](symbols-0433.md#sym-432034)

<a id="sym-432133"></a>

## FAvidDNxEncoder::~FAvidDNxEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 96 · prototype

```
FAvidDNxEncoder::~FAvidDNxEncoder()
```

[Разбор связанной реализации](symbols-0433.md#sym-432035)

<a id="sym-432134"></a>

## FAvidDNxEncoder::Initialize

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 99 · prototype

```
bool FAvidDNxEncoder::Initialize()
```

[Разбор связанной реализации](symbols-0433.md#sym-432036)

Комментарий исходника

```
Call to initialize the encoder. This must be done before attempting to write data to it.
```

<a id="sym-432135"></a>

## FAvidDNxEncoder::Finalize

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 102 · prototype

```
void FAvidDNxEncoder::Finalize()
```

[Разбор связанной реализации](symbols-0433.md#sym-432048)

Комментарий исходника

```
Finalize the video file and finish writing it to disk. Called by the destructor if not automatically called.
```

<a id="sym-432136"></a>

## FAvidDNxEncoder::WriteFrame

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 105 · prototype

```
bool FAvidDNxEncoder::WriteFrame(const uint8 * InFrameData)
```

[Разбор связанной реализации](symbols-0433.md#sym-432041)

Комментарий исходника

```
Appends a new frame onto the output file (8-bit).
```

<a id="sym-432137"></a>

## FAvidDNxEncoder::WriteFrame_16bit

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 108 · prototype

```
bool FAvidDNxEncoder::WriteFrame_16bit(const FFloat16Color * InFrameData)
```

[Разбор связанной реализации](symbols-0433.md#sym-432043)

Комментарий исходника

```
Appends a new frame onto the output file (16-bit).
```

<a id="sym-432138"></a>

## FAvidDNxEncoder::GetOptions

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 111 · prototype

```
const FAvidDNxEncoderOptions & FAvidDNxEncoder::GetOptions() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432044)

Комментарий исходника

```
Gets the options that the encoder was initialized with.
```

<a id="sym-432139"></a>

## FAvidDNxEncoder::InitializeCompressedEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 114 · prototype

```
bool FAvidDNxEncoder::InitializeCompressedEncoder()
```

[Разбор связанной реализации](symbols-0433.md#sym-432037)

<a id="sym-432140"></a>

## FAvidDNxEncoder::InitializeUncompressedEncoder

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 115 · prototype

```
bool FAvidDNxEncoder::InitializeUncompressedEncoder()
```

[Разбор связанной реализации](symbols-0433.md#sym-432038)

<a id="sym-432141"></a>

## FAvidDNxEncoder::InitializeMXFWriter

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 116 · prototype

```
bool FAvidDNxEncoder::InitializeMXFWriter()
```

[Разбор связанной реализации](symbols-0433.md#sym-432039)

<a id="sym-432142"></a>

## FAvidDNxEncoder::WriteFrame_Avid

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 119 · prototype

```
bool FAvidDNxEncoder::WriteFrame_Avid(const void * InSubSampledBuffer,int32 InSubSampledBufferSize,void * OutEncodedBuffer,int32 InEncodedBufferSize)
```

[Разбор связанной реализации](symbols-0433.md#sym-432040)

Комментарий исходника

```
Ask the AVID SDK to encode and write the buffer.
```

<a id="sym-432143"></a>

## FAvidDNxEncoder::WriteFrame_16bit_Impl

Plugins/Media/AvidDNxMedia/Source/Source/Public/AvidDNxEncoder/AvidDNxEncoder.h, строка 123 · prototype

```
bool FAvidDNxEncoder::WriteFrame_16bit_Impl(const FFloat16Color * InFrameData)
```

[Разбор связанной реализации](symbols-0433.md#sym-432045)

Комментарий исходника

```
Templated implementation of WriteFrame_16bit(). EncodedBufferType supports FRGB_16bit and FY0CbY1Cr_16bit.
```

<a id="sym-432144"></a>

## Command_ShowBinks

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 22 · function

```
void Command_ShowBinks()
```

AST · строки 22–53

```
24 Цикл — for (TObjectIterator<UBinkMediaPlayer> It; It; ++It)
26   Если (!It->HasAnyFlags(RF_ClassDefaultObject))
28     Объявляет — const TCHAR* StateStr = TEXT("Unloaded");
29     Если (It->IsInitialized())
31       Если (It->IsPaused())
33         Записывает в StateStr значение TEXT("Paused")
35       Иначе
37         Записывает в StateStr значение TEXT("Playing")
41     Объявляет — const TCHAR* DrawStyleStr = TEXT("RenderToTexture");
42     Если (It->BinkDrawStyle != BMASM_Bink_DS_RenderToTexture)
44       Записывает в DrawStyleStr значение TEXT("Overlay")
47     Объявляет — const double DurationSeconds = It->GetDuration().GetTotalSeconds();
48     Объявляет — const double PlaybackCompletion = (DurationSeconds > 0.0) ? It->GetTime().GetTotalSeconds() / DurationSeconds : 0.0;
50     Вызывает UE_LOGF(LogBinkMoviePlayer, Display, "[%ls] URL: %ls, DrawStyle: %ls, State: %ls, PlaybackPercentage: %d%%", *It->GetName(), *It->GetUrl(), DrawStyleStr, StateStr, static_cast<int>(PlaybackCompletion * 100.f))
```

<a id="sym-432145"></a>

## UBinkMediaPlayer::UBinkMediaPlayer

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 60 · function

```
UBinkMediaPlayer::UBinkMediaPlayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 60–84

```
61 Инициализирует — : Super(ObjectInitializer) , FTickableGameObject(ETickableTickType::Never) , Looping(true) , StartImmediately(true) , DelayedOpen(true) , BinkDestinationUpperLeft(0,0) , BinkDestinationLowerRight(1,1) , BinkBufferMode(BMASM_Bink_Stream) , BinkSoundTrack(BMASM_Bink_Sound_None) , BinkSoundTrackStart(0) , BinkDrawStyle() , BinkLayerDepth() , CurrentBinkBufferMode(BMASM_Bink_MAX) , CurrentBinkSoundTrack(BMASM_Bink_Sound_MAX) , CurrentBinkSoundTrackStart(-1) , CurrentUrl() , CurrentDrawStyle() , CurrentLayerDepth() , bnk() , bink_textures() , paused() , reached_end()
83 Пустое тело функции.
```

<a id="sym-432146"></a>

## UBinkMediaPlayer::CanPause

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 86 · function

```
bool UBinkMediaPlayer::CanPause() const
```

Возвращает результат IsPlaying без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает IsPlaying()
```

<a id="sym-432147"></a>

## UBinkMediaPlayer::CanPlay

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 87 · function

```
bool UBinkMediaPlayer::CanPlay() const
```

Возвращает результат IsReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает IsReady()
```

<a id="sym-432148"></a>

## UBinkMediaPlayer::IsStopped

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 88 · function

```
bool UBinkMediaPlayer::IsStopped() const
```

AST · строки 88–88

```
88 Возвращает !IsReady()
```

<a id="sym-432149"></a>

## UBinkMediaPlayer::GetUrl

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 89 · function

```
const FString & UBinkMediaPlayer::GetUrl() const
```

Границы Ctags · строки 89–89

```
89 Возвращает CurrentUrl
```

<a id="sym-432150"></a>

## UBinkMediaPlayer::Pause

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 90 · function

```
bool UBinkMediaPlayer::Pause()
```

Возвращает результат SetRate с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает SetRate(0.0f)
```

<a id="sym-432151"></a>

## UBinkMediaPlayer::Play

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 91 · function

```
bool UBinkMediaPlayer::Play()
```

Возвращает результат SetRate с аргументами 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает SetRate(1.0f)
```

<a id="sym-432152"></a>

## UBinkMediaPlayer::Rewind

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 92 · function

```
bool UBinkMediaPlayer::Rewind()
```

AST · строки 92–92

```
92 Возвращает Seek(FTimespan::Zero())
```

<a id="sym-432153"></a>

## UBinkMediaPlayer::SupportsRate

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 93 · function

```
bool UBinkMediaPlayer::SupportsRate(float Rate,bool Unthinned) const
```

Результат определяет оператор == для левого операнда Rate и правого операнда 1.

AST · строки 93–93

```
93 Возвращает Rate == 1
```

<a id="sym-432154"></a>

## UBinkMediaPlayer::SupportsScrubbing

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 94 · function

```
bool UBinkMediaPlayer::SupportsScrubbing() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-432155"></a>

## UBinkMediaPlayer::SupportsSeeking

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 95 · function

```
bool UBinkMediaPlayer::SupportsSeeking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-432156"></a>

## UBinkMediaPlayer::GetDesc

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 96 · function

```
FString UBinkMediaPlayer::GetDesc()
```

Возвращает результат TEXT с аргументами "UBinkMediaPlayer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает TEXT("UBinkMediaPlayer")
```

<a id="sym-432157"></a>

## UBinkMediaPlayer::OnMediaChanged

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 97 · function

```
UBinkMediaPlayer::FOnMediaChanged & UBinkMediaPlayer::OnMediaChanged()
```

Границы Ctags · строки 97–97

```
97 Возвращает MediaChangedEvent
```

<a id="sym-432158"></a>

## UBinkMediaPlayer::GetDuration

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 99 · function

```
FTimespan UBinkMediaPlayer::GetDuration() const
```

AST · строки 99–109

```
101 Объявляет — double ms = 0;
102 Если (bnk)
104   Объявляет — BINKHLINFO info = {};
105   Вызывает BinkHLGetInfo(bnk, &info)
106   Записывает в ms значение ((double)info.Frames) * ((double)info.FrameRateDiv) * 1000.0 / ((double)info.FrameRate)
108 Возвращает FTimespan::FromMilliseconds(ms)
```

<a id="sym-432159"></a>

## UBinkMediaPlayer::GetRate

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 111 · function

```
float UBinkMediaPlayer::GetRate() const
```

AST · строки 111–120

```
113 Если (bnk)
115   Объявляет — BINKHLINFO info = {};
116   Вызывает BinkHLGetInfo(bnk, &info)
117   Возвращает info.PlaybackState == 0 && !paused ? 1 : 0
119 Возвращает 0
```

<a id="sym-432160"></a>

## UBinkMediaPlayer::GetTime

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 122 · function

```
FTimespan UBinkMediaPlayer::GetTime() const
```

AST · строки 122–132

```
124 Объявляет — double ms = 0;
125 Если (bnk)
127   Объявляет — BINKHLINFO info = {};
128   Вызывает BinkHLGetInfo(bnk, &info)
129   Записывает в ms значение ((double)info.FrameNum) * ((double)info.FrameRateDiv) * 1000.0 / ((double)info.FrameRate)
131 Возвращает FTimespan::FromMilliseconds(ms)
```

<a id="sym-432161"></a>

## UBinkMediaPlayer::IsLooping

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 134 · function

```
bool UBinkMediaPlayer::IsLooping() const
```

AST · строки 134–146

```
136 Если (bnk)
138   Объявляет — BINKHLINFO info = {};
139   Вызывает BinkHLGetInfo(bnk, &info)
140   Если (info.PlaybackState < 3 && !info.LoopsRemaining)
142     Возвращает true
145 Возвращает false
```

<a id="sym-432162"></a>

## UBinkMediaPlayer::IsPaused

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 148 · function

```
bool UBinkMediaPlayer::IsPaused() const
```

AST · строки 148–157

```
150 Если (bnk)
152   Объявляет — BINKHLINFO info = {};
153   Вызывает BinkHLGetInfo(bnk, &info)
154   Возвращает info.PlaybackState == 1 || paused
156 Возвращает false
```

<a id="sym-432163"></a>

## UBinkMediaPlayer::IsPlaying

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 159 · function

```
bool UBinkMediaPlayer::IsPlaying() const
```

AST · строки 159–168

```
161 Если (bnk)
163   Объявляет — BINKHLINFO info = {};
164   Вызывает BinkHLGetInfo(bnk, &info)
165   Возвращает info.PlaybackState == 0 && !paused
167 Возвращает false
```

<a id="sym-432164"></a>

## UBinkMediaPlayer::IsGotoing

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 170 · function

```
bool UBinkMediaPlayer::IsGotoing() const
```

AST · строки 170–179

```
172 Если (bnk)
174   Объявляет — BINKHLINFO info = {};
175   Вызывает BinkHLGetInfo(bnk, &info)
176   Возвращает info.PlaybackState == 2
178 Возвращает false
```

<a id="sym-432165"></a>

## UBinkMediaPlayer::OpenUrl

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 181 · function

```
bool UBinkMediaPlayer::OpenUrl(const FString & NewUrl)
```

AST · строки 181–191

```
183 Если (NewUrl.IsEmpty())
185   Возвращает false
188 Записывает в URL значение NewUrl
189 Вызывает InitializePlayer()
190 Возвращает CurrentUrl == NewUrl
```

<a id="sym-432166"></a>

## UBinkMediaPlayer::CloseUrl

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 193 · function

```
void UBinkMediaPlayer::CloseUrl()
```

AST · строки 193–197

```
195 Записывает в URL значение ""
196 Вызывает InitializePlayer()
```

<a id="sym-432167"></a>

## UBinkMediaPlayer::SetLooping

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 199 · function

```
bool UBinkMediaPlayer::SetLooping(bool InLooping)
```

AST · строки 199–207

```
201 Если (bnk)
204   Вызывает BinkHLLoopCount(bnk, InLooping ? 0 : 1)
206 Возвращает false
```

<a id="sym-432168"></a>

## UBinkMediaPlayer::SetRate

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 209 · function

```
bool UBinkMediaPlayer::SetRate(float Rate)
```

AST · строки 209–240

```
211 Если (bnk)
213   Объявляет — BINKHLINFO info = {};
214   Вызывает BinkHLGetInfo(bnk, &info)
215   Если ((info.PlaybackState == 1 || paused) && Rate == 1)
217     Вызывает BinkHLPause(bnk, 0)
218     Записывает в paused значение false
219     Записывает в reached_end значение false
220     Возвращает true
222   Иначе
222     Если (info.PlaybackState == 3 && Rate == 1)
225       Вызывает BinkHLGoto(bnk, 1, 4)
226       Вызывает BinkHLPause(bnk, 0)
227       Записывает в paused значение false
228       Записывает в reached_end значение false
229       Возвращает true
231     Иначе
231       Если (info.PlaybackState == 0 && Rate == 0)
233         Вызывает BinkHLPause(bnk, 1)
234         Записывает в paused значение true
235         Вызывает OnPlaybackSuspended.Broadcast()
236         Возвращает true
239 Возвращает false
```

<a id="sym-432169"></a>

## UBinkMediaPlayer::SetVolume

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 242 · function

```
void UBinkMediaPlayer::SetVolume(float Volume)
```

AST · строки 242–249

```
244 Если (bnk)
246   Записывает в Volume значение Volume < 0 ? 0 : Volume > 1 ? 1 : Volume
247   Вызывает BinkHLVolume(bnk, Volume)
```

<a id="sym-432170"></a>

## UBinkMediaPlayer::Seek

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 251 · function

```
bool UBinkMediaPlayer::Seek(const FTimespan & InTime)
```

AST · строки 251–266

```
253 Если (!bnk)
255   Возвращает false
257 Объявляет — BINKHLINFO info = {};
258 Вызывает BinkHLGetInfo(bnk, &info)
259 Объявляет — U32 desiredFrame = (U32)(InTime.GetTotalMilliseconds() * ((double)info.FrameRate) / (1000.0 * ((double)info.FrameRateDiv)));
260 Если (info.FrameNum != (desiredFrame + 1))
262   Вызывает BinkHLGoto(bnk, desiredFrame + 1, 4)
263   Записывает в reached_end значение false
265 Возвращает true
```

<a id="sym-432171"></a>

## UBinkMediaPlayer::BeginDestroy

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 268 · function

```
void UBinkMediaPlayer::BeginDestroy()
```

AST · строки 268–272

```
270 Вызывает Super::BeginDestroy()
271 Вызывает Close()
```

<a id="sym-432172"></a>

## UBinkMediaPlayer::PostLoad

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 274 · function

```
void UBinkMediaPlayer::PostLoad()
```

AST · строки 274–281

```
276 Вызывает Super::PostLoad()
277 Если (!HasAnyFlags(RF_ClassDefaultObject) && !GIsBuildMachine && (!DelayedOpen || StartImmediately))
279   Вызывает InitializePlayer()
```

<a id="sym-432173"></a>

## UBinkMediaPlayer::PostEditChangeProperty

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 284 · function

```
void UBinkMediaPlayer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 284–288

```
286 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
287 Вызывает InitializePlayer()
```

<a id="sym-432174"></a>

## UBinkMediaPlayer::Open

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 291 · function

```
bool UBinkMediaPlayer::Open(const FString & Url)
```

AST · строки 291–415

```
293 Если (!BinkInitialize())
295   Вызывает UE_LOGF(LogBinkMoviePlayer, Error, "UBinkMediaPlayer::Open: failed to initialize bink!")
296   Возвращает false
299 Если (Url.IsEmpty())
301   Вызывает UE_LOGF(LogBinkMoviePlayer, Error, "UBinkMediaPlayer::Open: Failed! Url is empty.")
302   Возвращает false
305 Если (IsPlaying())
307   Вызывает UE_LOGF(LogBinkMoviePlayer, Error, "UBinkMediaPlayer::Open: Failed! Already playing.")
308   Возвращает false
311 Если (bnk)
313   Вызывает BinkCloseOnRenderThread(bnk, bink_textures)
316 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
324 Объявляет — FScopeLock HLLock(&GBinkHLProcessLock);
326 Ветка препроцессора — #if PLATFORM_ANDROID
327   Объявляет — FString MoviePath = Url;
328   Вызывает FPaths::NormalizeFilename(MoviePath)
330   Если (!IAndroidPlatformFile::GetPlatformPhysical().FileExists(*MoviePath))
332     Вызывает UE_LOGF(LogBinkMoviePlayer, Error, "UBinkMediaPlayer::Open: Failed! File doesn't exist. URL :%ls File :%ls", *Url, *MoviePath)
333     Возвращает false
336   Объявляет — int64 FileOffset = IAndroidPlatformFile::GetPlatformPhysical().FileStartOffset(*MoviePath);
337   Объявляет — FString FileRootPath = IAndroidPlatformFile::GetPlatformPhysical().FileRootPath(*MoviePath);
339   Если (IAndroidPlatformFile::GetPlatformPhysical().IsAsset(*MoviePath))
341     Объявляет — FString APKPath = BinkGetAndroidAPKPath();
342     Если (!APKPath.IsEmpty())
344       Записывает в bnk значение BinkHLOpen(TCHAR_TO_UTF8(*APKPath), (U32)BinkSoundTrack, (U32)BinkSoundTrackStart, (U32)BinkBufferMode, (U64)FileOffset)
347   Иначе
349     Записывает в bnk значение BinkHLOpen(TCHAR_TO_UTF8(*FileRootPath), (U32)BinkSoundTrack, (U32)BinkSoundTrackStart, (U32)BinkBufferMode, (U64)FileOffset)
351   Ветка препроцессора — #else
352     Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*Url))
354       Объявляет — FString AbsPath = PlatformFile.ConvertToAbsolutePathForExternalAppForRead(*Url);
355       Записывает в bnk значение BinkHLOpen(TCHAR_TO_UTF8(*AbsPath), (U32)BinkSoundTrack, (U32)BinkSoundTrackStart, (U32)BinkBufferMode, 0)
359 Если (!bnk)
361   Вызывает UE_LOGF(LogBinkMoviePlayer, Error, "UBinkMediaPlayer::Open: Failed! BinkHLOpen failed. URL: %ls Error: %ls", *Url, UTF8_TO_TCHAR(BinkGetError()))
362   Возвращает false
367 Записывает в bink_textures значение FBinkTextures::CreateCPU(bnk, nullptr)
370 Если (!bink_textures)
372   Вызывает UE_LOGF(LogBinkMoviePlayer, Error, "UBinkMediaPlayer::Open: Failed to create CPU decode buffers. URL: %ls", *Url)
373   Вызывает BinkCloseOnRenderThread(bnk, bink_textures)
374   Возвращает false
377 Записывает в paused значение false
378 Записывает в reached_end значение false
379 Записывает в CurrentHasSubtitles значение 0
383 Объявляет — IPlatformFile& PF = FPlatformFileManager::Get().GetPlatformFile();
384 Объявляет — FInternationalization& I18N = FInternationalization::Get();
385 Объявляет — const TArray<FString> LangNames = I18N.GetPrioritizedCultureNames(I18N.GetCurrentLanguage()->GetName());
387 Перебор — for (const FString& LangName : LangNames)
389   Объявляет — int32 DotPos = INDEX_NONE;
390   Если (Url.FindLastChar(TEXT('.'), DotPos))
392     Объявляет — const int32 SlashPos = Url.FindLastCharByPredicate([](TCHAR C){ return C == TEXT('/') || C == TEXT('\\'); });
393     Если (SlashPos != INDEX_NONE && SlashPos > DotPos)
395       Записывает в DotPos значение INDEX_NONE
398   Объявляет — FString SubUrl = (DotPos == INDEX_NONE ? Url : Url.Left(DotPos)) + TEXT("_") + LangName + TEXT(".srt");
400   Если (PF.FileExists(*SubUrl))
402     Объявляет — FString AbsSub = PF.ConvertToAbsolutePathForExternalAppForRead(*SubUrl);
403     Если (BinkLoadSubtitles(bnk, TCHAR_TO_UTF8(*AbsSub)))
405       Записывает в CurrentHasSubtitles значение 1
406       Выходит из ближайшего цикла или switch — break;
412 Вызывает SetTickableTickType(ETickableTickType::Conditional)
413 Вызывает HandleMediaPlayerMediaOpened(Url)
414 Возвращает true
```

<a id="sym-432175"></a>

## UBinkMediaPlayer::Open::__anon41fc73460102

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 392 · function

```
UBinkMediaPlayer::Open::__anon41fc73460102(TCHAR C)
```

Лямбда AST · строки 392–392

```
392 Захват лямбды — []
392 Возвращает C == TEXT('/') || C == TEXT('\\')
```

<a id="sym-432176"></a>

## UBinkMediaPlayer::Close

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 417 · function

```
void UBinkMediaPlayer::Close()
```

AST · строки 417–433

```
419 Вызывает SetTickableTickType(ETickableTickType::Never)
420 Если (bnk)
422   Если (CurrentHasSubtitles)
424     Записывает в CurrentHasSubtitles значение 0
425     Объявляет — TArray<FString> Empty = { TEXT("") };
426     Вызывает FSubtitleManager::GetSubtitleManager()->SetMovieSubtitle(this, Empty)
429   Вызывает BinkCloseOnRenderThread(bnk, bink_textures)
431 Записывает в CurrentUrl значение FString()
432 Вызывает HandleMediaPlayerMediaClosed()
```

<a id="sym-432177"></a>

## UBinkMediaPlayer::InitializePlayer

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 435 · function

```
void UBinkMediaPlayer::InitializePlayer()
```

AST · строки 435–474

```
437 Если (URL != CurrentUrl || BinkBufferMode != CurrentBinkBufferMode || BinkSoundTrack != CurrentBinkSoundTrack || BinkSoundTrackStart != CurrentBinkSoundTrackStart || BinkDrawStyle != CurrentDrawStyle || BinkLayerDepth != CurrentLayerDepth )
444   Вызывает Close()
446   Если (URL.IsEmpty())
448     Завершает вызов без значения
451   Объявляет — bool OpenedSuccessfully = false;
453   Объявляет — FString FullUrl = FPaths::ConvertRelativePathToFull(FPaths::IsRelative(URL) ? BINKCONTENTPATH / URL : URL);
454   Записывает в OpenedSuccessfully значение Open(FullUrl)
455   Если (!OpenedSuccessfully)
457     Объявляет — FString cookpath = BinkUE4CookOnTheFlyPath(FPaths::ConvertRelativePathToFull(BINKCONTENTPATH), *URL);
458     Записывает в OpenedSuccessfully значение Open(cookpath)
461   Если (OpenedSuccessfully)
463     Записывает в CurrentUrl значение URL
464     Записывает в CurrentBinkBufferMode значение BinkBufferMode
465     Записывает в CurrentBinkSoundTrack значение BinkSoundTrack
466     Записывает в CurrentBinkSoundTrackStart значение BinkSoundTrackStart
467     Записывает в CurrentDrawStyle значение BinkDrawStyle
468     Записывает в CurrentLayerDepth значение BinkLayerDepth
472 Вызывает SetLooping(Looping)
473 Вызывает SetRate(StartImmediately ? 1 : 0)
```

<a id="sym-432178"></a>

## UBinkMediaPlayer::HandleMediaPlayerMediaClosed

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 476 · function

```
void UBinkMediaPlayer::HandleMediaPlayerMediaClosed()
```

AST · строки 476–480

```
478 Вызывает MediaChangedEvent.Broadcast()
479 Вызывает OnMediaClosed.Broadcast()
```

<a id="sym-432179"></a>

## UBinkMediaPlayer::HandleMediaPlayerMediaOpened

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 482 · function

```
void UBinkMediaPlayer::HandleMediaPlayerMediaOpened(FString OpenedUrl)
```

AST · строки 482–486

```
484 Вызывает MediaChangedEvent.Broadcast()
485 Вызывает OnMediaOpened.Broadcast(OpenedUrl)
```

<a id="sym-432180"></a>

## UBinkMediaPlayer::Tick

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 488 · function

```
void UBinkMediaPlayer::Tick(float DeltaTime)
```

AST · строки 488–564

```
491 Если (bnk && !reached_end && !IsPlaying() && !IsGotoing() && !IsPaused() && !IsLooping())
493   Вызывает OnMediaReachedEnd.Broadcast()
494   Записывает в reached_end значение true
498 Если (bnk && CurrentHasSubtitles)
500   Объявляет — TArray<FString> SubtitlesText;
501   Объявляет — U32 iterate = 0;
502   Цикл с условием — while (const char* sub = BinkCurrentSubtitle(bnk, &iterate, nullptr, nullptr))
504     Вызывает SubtitlesText.Add(FString(UTF8_TO_TCHAR(sub)))
506   Вызывает FSubtitleManager::GetSubtitleManager()->SetMovieSubtitle(this, SubtitlesText)
510 Если (bnk && BinkDrawStyle != 0 && GEngine && GEngine->GameViewport)
512   Если (!IsPlaying() && !IsPaused())
514     Завершает вызов без значения
517   Объявляет — FVector2D screenSize;
518   Вызывает GEngine->GameViewport->GetViewportSize(screenSize)
520   Объявляет — float ulx = BinkDestinationUpperLeft.X;
521   Объявляет — float uly = BinkDestinationUpperLeft.Y;
522   Объявляет — float lrx = BinkDestinationLowerRight.X;
523   Объявляет — float lry = BinkDestinationLowerRight.Y;
525   Объявляет — BINKHLINFO info = {};
526   Вызывает BinkHLGetInfo(bnk, &info)
527   Объявляет — int binkw = (int)info.Width;
528   Объявляет — int binkh = (int)info.Height;
530   Если (BinkDrawStyle == 1 /*OverlayFillScreenWithAspectRatio*/)
532     Записывает в lrx значение binkw / screenSize.X
533     Записывает в lry значение binkh / screenSize.Y
534     Если (lrx > lry)
536       Обновляет lry операцией /= с lrx
536       Записывает в lrx значение 1
538     Иначе
540       Обновляет lrx операцией /= с lry
540       Записывает в lry значение 1
542     Записывает в ulx значение (1.0f - lrx) / 2.0f
543     Записывает в uly значение (1.0f - lry) / 2.0f
544     Обновляет lrx операцией += с ulx
545     Обновляет lry операцией += с uly
547   Иначе
547     Если (BinkDrawStyle == 2 /*OverlayOriginalMovieSize*/)
549       Записывает в ulx значение (screenSize.X - binkw) / (2.0f * screenSize.X)
550       Записывает в uly значение (screenSize.Y - binkh) / (2.0f * screenSize.Y)
551       Записывает в lrx значение binkw / screenSize.X + ulx
552       Записывает в lry значение binkh / screenSize.Y + uly
555   Ветка препроцессора — #if PLATFORM_ANDROID
556     Записывает в uly значение 1 - uly
557     Записывает в lry значение 1 - lry
562   Вызывает PendingBinkOverlays.Add({ this, ulx, uly, lrx, lry })
```

<a id="sym-432181"></a>

## UBinkMediaPlayer::UpdateTexture

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 566 · function

```
void UBinkMediaPlayer::UpdateTexture(const UTexture * tex,FRHICommandListImmediate & RHICmdList,FTextureRHIRef ref,void * nativePtr,int width,int height,bool isEditor,bool tonemap,int output_nits,float alpha,bool srgb_decode,bool is_hdr)
```

AST · строки 566–593

```
568 Вызывает check(IsInRenderingThread())
570 Если (!bnk || !bink_textures || (!isEditor && BinkDrawStyle != 0))
572   Завершает вызов без значения
577 Объявляет — S32 draw_flags = srgb_decode ? (S32)0x80000000 : 0;
579 Вызывает bink_textures->SetRenderTarget(ref.GetReference(), ERenderTargetLoadAction::EClear)
581 Вызывает bink_textures->SetHDRSettings(tonemap, 1.0f, output_nits)
582 Вызывает bink_textures->SetAlphaSettings(alpha, draw_flags)
583 Вызывает bink_textures->SetDrawPosition( (float)BinkDestinationUpperLeft.X, (float)BinkDestinationUpperLeft.Y, (float)BinkDestinationLowerRight.X, (float)BinkDestinationLowerRight.Y)
587 Вызывает bink_textures->Draw()
589 Если (tex)
591   Объявляет — RectLightAtlas::FAtlasTextureInvalidationScope InvalidationScope(tex);
```

<a id="sym-432182"></a>

## UBinkMediaPlayer::Draw

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 595 · function

```
void UBinkMediaPlayer::Draw(UTexture * texture,bool tonemap,int out_nits,float alpha,bool srgb_decode,bool hdr)
```

AST · строки 595–633

```
597 Если (!bnk || !texture->GetResource())
599   Завершает вызов без значения
601 Объявляет — FTextureRHIRef ref = texture->GetResource()->TextureRHI->GetTexture2D();
602 Если ((!IsPlaying() && !IsPaused()) || !ref)
604   Завершает вызов без значения
606 Объявляет — int width = texture->GetSurfaceWidth();
607 Объявляет — int height = texture->GetSurfaceHeight();
608 Объявляет — void *native = ref->GetNativeResource();
609 Если (!native)
611   Вызывает texture->UpdateResource()
612   Завершает вызов без значения
615 Объявляет — struct parms_t { UBinkMediaPlayer* player; UTexture* tex; FTextureRHIRef ref; void* native; int width, height; bool tonemap; bool srgb_decode; bool hdr; int out_nits; float alpha; } parms = { this, texture, ref, native, width, height, tonemap, srgb_decode, hdr, out_nits, alpha };
629 Вызывает ENQUEUE_RENDER_COMMAND(BinkMediaPlayer_Draw)([parms](FRHICommandListImmediate& RHICmdList) { parms.player->UpdateTexture(parms.tex, RHICmdList, parms.ref, parms.native, parms.width, parms.height, false, parms.tonemap, parms.out_nits, parms.alpha, parms.srgb_decode, parms.hdr); })
```

<a id="sym-432183"></a>

## UBinkMediaPlayer::Draw::__anon41fc73460202

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 630 · function

```
UBinkMediaPlayer::Draw::__anon41fc73460202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [parms]
631 Вызывает parms.player->UpdateTexture(parms.tex, RHICmdList, parms.ref, parms.native, parms.width, parms.height, false, parms.tonemap, parms.out_nits, parms.alpha, parms.srgb_decode, parms.hdr)
```

<a id="sym-432184"></a>

## UBinkMediaPlayer::GetDimensions

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 635 · function

```
FIntPoint UBinkMediaPlayer::GetDimensions() const
```

AST · строки 635–644

```
637 Если (bnk)
639   Объявляет — BINKHLINFO info = {};
640   Вызывает BinkHLGetInfo(bnk, &info)
641   Возвращает FIntPoint(info.Width, info.Height)
643 Возвращает FIntPoint(0, 0)
```

<a id="sym-432185"></a>

## UBinkMediaPlayer::GetFrameRate

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaPlayer.cpp, строка 646 · function

```
float UBinkMediaPlayer::GetFrameRate() const
```

AST · строки 646–655

```
648 Если (bnk)
650   Объявляет — BINKHLINFO info = {};
651   Вызывает BinkHLGetInfo(bnk, &info)
652   Возвращает (float)(((double)info.FrameRate) / ((double)info.FrameRateDiv))
654 Возвращает 0
```

<a id="sym-432186"></a>

## UBinkMediaTexture::UBinkMediaTexture

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 11 · function

```
UBinkMediaTexture::UBinkMediaTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–32

```
12 Инициализирует — : Super(ObjectInitializer) , MediaPlayer(nullptr) , Tonemap(false) , OutputNits(10000) , Alpha(1) , CachedDimensions() , CurrentMediaPlayer() , ReleasePlayerFence()
21 Записывает в NeverStream значение true
22 Если (GRHISupportsHDROutput)
24   Записывает в PixelFormat значение PF_A2B10G10R10
25   Записывает в DecodeSRGB значение true
27 Иначе
29   Записывает в PixelFormat значение PF_B8G8R8A8
30   Записывает в DecodeSRGB значение true
```

<a id="sym-432187"></a>

## UBinkMediaTexture::~UBinkMediaTexture

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 34 · function

```
UBinkMediaTexture::~UBinkMediaTexture()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-432188"></a>

## UBinkMediaTexture::SetMediaPlayer

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 38 · function

```
void UBinkMediaTexture::SetMediaPlayer(UBinkMediaPlayer * InMediaPlayer)
```

AST · строки 38–42

```
40 Записывает в MediaPlayer значение InMediaPlayer
41 Вызывает InitializeTrack()
```

<a id="sym-432189"></a>

## UBinkMediaTexture::Clear

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 44 · function

```
void UBinkMediaTexture::Clear()
```

AST · строки 44–51

```
46 Если (GetResource())
48   Объявляет — FBinkMediaTextureResource *res = (FBinkMediaTextureResource *)GetResource();
49   Вызывает res->Clear()
```

<a id="sym-432190"></a>

## UBinkMediaTexture::BeginDestroy

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 53 · function

```
void UBinkMediaTexture::BeginDestroy()
```

AST · строки 53–63

```
55 Вызывает Super::BeginDestroy()
58 Если (!ReleasePlayerFence)
59   Записывает в ReleasePlayerFence значение new FRenderCommandFence()
62 Вызывает ReleasePlayerFence->BeginFence()
```

<a id="sym-432191"></a>

## UBinkMediaTexture::FinishDestroy

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 65 · function

```
void UBinkMediaTexture::FinishDestroy()
```

AST · строки 65–71

```
67 Операция — delete ReleasePlayerFence
68 Записывает в ReleasePlayerFence значение nullptr
70 Вызывает Super::FinishDestroy()
```

<a id="sym-432192"></a>

## UBinkMediaTexture::GetDesc

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 73 · function

```
FString UBinkMediaTexture::GetDesc()
```

AST · строки 73–76

```
75 Возвращает FString::Printf(TEXT("%dx%d [%s]"), CachedDimensions.X, CachedDimensions.Y, GPixelFormats[PixelFormat].Name)
```

<a id="sym-432193"></a>

## UBinkMediaTexture::PostLoad

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 78 · function

```
void UBinkMediaTexture::PostLoad()
```

AST · строки 78–86

```
80 Вызывает Super::PostLoad()
82 Если (!HasAnyFlags(RF_ClassDefaultObject) && !GIsBuildMachine)
84   Вызывает InitializeTrack()
```

<a id="sym-432194"></a>

## UBinkMediaTexture::PreEditChange

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 90 · function

```
void UBinkMediaTexture::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 90–96

```
93 Вызывает Super::PreEditChange(PropertyAboutToChange)
95 Вызывает FlushRenderingCommands()
```

<a id="sym-432195"></a>

## UBinkMediaTexture::PostEditChangeProperty

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 99 · function

```
void UBinkMediaTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 99–105

```
101 Вызывает InitializeTrack()
104 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-432196"></a>

## UBinkMediaTexture::InitializeTrack

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 109 · function

```
void UBinkMediaTexture::InitializeTrack()
```

AST · строки 109–141

```
112 Если (CurrentMediaPlayer != MediaPlayer)
114   Если (CurrentMediaPlayer)
116     Вызывает CurrentMediaPlayer->OnMediaChanged().RemoveAll(this)
119   Записывает в CurrentMediaPlayer значение MediaPlayer
121   Если (MediaPlayer)
123     Вызывает MediaPlayer->OnMediaChanged().AddUObject(this, &UBinkMediaTexture::HandleMediaPlayerMediaChanged)
127 Если (MediaPlayer)
129   Объявляет — FIntPoint NewDimensions = MediaPlayer->GetDimensions();
130   Если (NewDimensions != CachedDimensions && NewDimensions != FIntPoint(ForceInit))
132     Записывает в CachedDimensions значение NewDimensions
133     Вызывает UpdateResource()
136 Иначе
136   Если (CachedDimensions.X != 0 || CachedDimensions.Y != 0)
138     Записывает в CachedDimensions значение FIntPoint(ForceInit)
139     Вызывает UpdateResource()
```

<a id="sym-432197"></a>

## UBinkMediaTexture::HandleMediaPlayerMediaChanged

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 143 · function

```
void UBinkMediaTexture::HandleMediaPlayerMediaChanged()
```

Передаёт управление InitializeTrack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает InitializeTrack()
```

<a id="sym-432198"></a>

## UBinkMediaTexture::CreateResource

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTexture.cpp, строка 148 · function

```
FTextureResource * UBinkMediaTexture::CreateResource()
```

AST · строки 148–152

```
151 Возвращает new FBinkMediaTextureResource(this, PixelFormat)
```

<a id="sym-432199"></a>

## FBinkMediaTextureResource::InitRHI

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTextureResource.cpp, строка 12 · function

```
void FBinkMediaTextureResource::InitRHI(FRHICommandListBase & RHICmdListBase)
```

AST · строки 12–79

```
14 Объявляет — FRHICommandListImmediate& RHICmdList = RHICmdListBase.GetAsImmediate();
16 Объявляет — int w = Owner->GetSurfaceWidth() > 0 ? Owner->GetSurfaceWidth() : 1;
17 Объявляет — int h = Owner->GetSurfaceHeight() > 0 ? Owner->GetSurfaceHeight() : 1;
19 Записывает в w значение (w + 7) & -8
20 Записывает в h значение (h + 7) & -8
23 Объявляет — ETextureCreateFlags TexCreateFlags = Owner->SRGB ? TexCreate_SRGB : TexCreate_None;
25 Если (bink_force_pixel_format != PF_Unknown)
27   Записывает в PixelFormat значение bink_force_pixel_format
31 Если (PixelFormat == PF_A2B10G10R10)
33   Записывает в TexCreateFlags значение TexCreate_None
36 Объявляет — const TCHAR* DebugName = TEXT("Bink");
38 Ветка препроцессора — #if !(UE_BUILD_TEST || UE_BUILD_SHIPPING)
39   Объявляет — FString DebugNameString = TEXT("Bink:");
40   Обновляет DebugNameString операцией += с Owner->GetName()
41   Записывает в DebugName значение *DebugNameString
44 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(DebugName) .SetExtent(w, h) .SetFormat(PixelFormat) .SetFlags(TexCreateFlags | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask);
51 Записывает в TextureRHI значение RenderTargetTextureRHI = RHICmdList.CreateTexture(Desc)
54 Если (Owner->GetSurfaceWidth() && Owner->GetSurfaceHeight())
56   Вызывает AddToDeferredUpdateList(false)
60 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer( (ESamplerFilter)UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings()->GetSamplerFilter(Owner), Owner->AddressX == TA_Wrap ? AM_Wrap : (Owner->AddressX == TA_Clamp ? AM_Clamp : AM_Mirror), Owner->AddressY == TA_Wrap ? AM_Wrap : (Owner->AddressY == TA_Clamp ? AM_Clamp : AM_Mirror), AM_Wrap );
67 Записывает в SamplerStateRHI значение RHICreateSamplerState(SamplerStateInitializer)
69 Вызывает RHICmdList.UpdateTextureReference(Owner->TextureReference.TextureReferenceRHI, RenderTargetTextureRHI.GetReference())
72 Объявляет — FRHIRenderPassInfo RPInfo(TextureRHI, ERenderTargetActions::Clear_Store);
73 Вызывает RHICmdList.Transition(FRHITransitionInfo(TextureRHI.GetReference(), ERHIAccess::Unknown, ERHIAccess::RTV))
74 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearTexture"))
75 Вызывает RHICmdList.EndRenderPass()
76 Вызывает RHICmdList.SetViewport(0, 0, 0, w, h, 1)
77 Вызывает RHICmdList.Transition(FRHITransitionInfo(TextureRHI.GetReference(), ERHIAccess::RTV, ERHIAccess::SRVGraphics))
```

<a id="sym-432200"></a>

## FBinkMediaTextureResource::ReleaseRHI

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTextureResource.cpp, строка 81 · function

```
void FBinkMediaTextureResource::ReleaseRHI()
```

AST · строки 81–86

```
83 Вызывает FTexture::ReleaseRHI()
84 Вызывает RenderTargetTextureRHI.SafeRelease()
85 Вызывает RemoveFromDeferredUpdateList()
```

<a id="sym-432201"></a>

## FBinkMediaTextureResource::UpdateDeferredResource

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTextureResource.cpp, строка 88 · function

```
void FBinkMediaTextureResource::UpdateDeferredResource(FRHICommandListImmediate & RHICmdList,bool bClearRenderTarget)
```

AST · строки 88–105

```
90 Вызывает check(IsInRenderingThread())
91 Объявляет — auto Player = Owner->MediaPlayer;
92 Если (!Player || (!Player->IsPlaying() && !Player->IsPaused()) || !TextureRHI)
94   Завершает вызов без значения
96 Объявляет — FTextureRHIRef tex = TextureRHI->GetTexture2D();
97 Если (!tex.GetReference())
99   Завершает вызов без значения
101 Объявляет — uint32 width = tex->GetSizeX();
102 Объявляет — uint32 height = tex->GetSizeY();
103 Объявляет — bool is_hdr = PixelFormat != PF_B8G8R8A8;
104 Вызывает Player->UpdateTexture(Owner, RHICmdList, tex, tex->GetNativeResource(), width, height, false, Owner->Tonemap, Owner->OutputNits, Owner->Alpha, Owner->DecodeSRGB, is_hdr)
```

<a id="sym-432202"></a>

## FBinkMediaTextureResource::Clear

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTextureResource.cpp, строка 107 · function

```
void FBinkMediaTextureResource::Clear()
```

AST · строки 107–127

```
109 Объявляет — int w = Owner->GetSurfaceWidth() > 0 ? Owner->GetSurfaceWidth() : 1;
110 Объявляет — int h = Owner->GetSurfaceHeight() > 0 ? Owner->GetSurfaceHeight() : 1;
113 Записывает в w значение (w + 7) & -8
114 Записывает в h значение (h + 7) & -8
116 Объявляет — FTextureRHIRef ref = RenderTargetTextureRHI;
117 Объявляет — FTextureRHIRef ref2 = TextureRHI;
118 Вызывает ENQUEUE_RENDER_COMMAND(BinkMediaPlayer_Draw)([ref,ref2,w,h](FRHICommandListImmediate& RHICmdList) { FRHIRenderPassInfo RPInfo(ref2, ERenderTargetActions::Clear_Store); RHICmdList.Transition(FRHITransitionInfo(ref2.GetReference(), ERHIAccess::Unknown, ERHIAccess::RTV)); RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearTexture")); RHICmdList.EndRenderPass(); RHICmdList.SetViewport(0, 0, 0, w, h, 1); RHICmdList.Transition(FRHITransitionInfo(ref2.GetReference(), ERHIAccess::RTV, ERHIAccess::SRVGraphics)); })
```

<a id="sym-432203"></a>

## FBinkMediaTextureResource::Clear::__anon516e00920102

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTextureResource.cpp, строка 119 · function

```
FBinkMediaTextureResource::Clear::__anon516e00920102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 119–126

```
118 Захват лямбды — [ref,ref2,w,h]
120 Объявляет — FRHIRenderPassInfo RPInfo(ref2, ERenderTargetActions::Clear_Store);
121 Вызывает RHICmdList.Transition(FRHITransitionInfo(ref2.GetReference(), ERHIAccess::Unknown, ERHIAccess::RTV))
122 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearTexture"))
123 Вызывает RHICmdList.EndRenderPass()
124 Вызывает RHICmdList.SetViewport(0, 0, 0, w, h, 1)
125 Вызывает RHICmdList.Transition(FRHITransitionInfo(ref2.GetReference(), ERHIAccess::RTV, ERHIAccess::SRVGraphics))
```

<a id="sym-432204"></a>

## FBinkMediaTextureResource::FBinkMediaTextureResource

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTextureResource.h, строка 11 · function

```
FBinkMediaTextureResource::FBinkMediaTextureResource(const UBinkMediaTexture * InOwner,EPixelFormat fmt)
```

AST · строки 11–14

```
12 Инициализирует — : Owner(InOwner), PixelFormat(fmt)
13 Пустое тело функции.
```

<a id="sym-432205"></a>

## FBinkMediaTextureResource::InitRHI

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTextureResource.h, строка 16 · prototype

```
void FBinkMediaTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0433.md#sym-432199)

<a id="sym-432206"></a>

## FBinkMediaTextureResource::ReleaseRHI

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTextureResource.h, строка 17 · prototype

```
void FBinkMediaTextureResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0433.md#sym-432200)

<a id="sym-432207"></a>

## FBinkMediaTextureResource::GetSizeXY

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTextureResource.h, строка 18 · function

```
FIntPoint FBinkMediaTextureResource::GetSizeXY() const
```

AST · строки 18–18

```
18 Возвращает Owner->CachedDimensions
```

<a id="sym-432208"></a>

## FBinkMediaTextureResource::UpdateDeferredResource

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTextureResource.h, строка 19 · prototype

```
void FBinkMediaTextureResource::UpdateDeferredResource(FRHICommandListImmediate & RHICmdList,bool bClearRenderTarget=true)
```

[Разбор связанной реализации](symbols-0433.md#sym-432201)

<a id="sym-432209"></a>

## FBinkMediaTextureResource::Clear

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/Assets/BinkMediaTextureResource.h, строка 21 · prototype

```
void FBinkMediaTextureResource::Clear()
```

[Разбор связанной реализации](symbols-0433.md#sym-432202)

<a id="sym-432210"></a>

## Bink_DrawOverlays_Internal

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkFunctionLibrary.cpp, строка 29 · function

```
void Bink_DrawOverlays_Internal(FRHICommandListImmediate & RHICmdList,FTextureRHIRef BackBuffer,TArray<FBinkOverlayRenderJob> Jobs)
```

AST · строки 29–60

```
34 Если (!BackBuffer.GetReference() || Jobs.IsEmpty())
36   Завершает вызов без значения
39 Перебор — for (FBinkOverlayRenderJob& job : Jobs)
41   Если (!job.BinkTextures)
43     Переходит к следующей итерации — continue;
47   Объявляет — int32 tonemap, out_nits;
48   Вызывает BinkGetHDRSettings(tonemap, out_nits)
51   Вызывает job.BinkTextures->SetRenderTarget(BackBuffer.GetReference(), ERenderTargetLoadAction::ELoad)
53   Вызывает job.BinkTextures->SetHDRSettings(tonemap, 1.0f, out_nits)
54   Вызывает job.BinkTextures->SetAlphaSettings(1.0f, 0)
55   Вызывает job.BinkTextures->SetDrawPosition(job.ulx, job.uly, job.lrx, job.lry)
57   Вызывает job.BinkTextures->Draw()
```

<a id="sym-432211"></a>

## UBinkFunctionLibrary::Bink_DrawOverlays

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkFunctionLibrary.cpp, строка 62 · function

```
void UBinkFunctionLibrary::Bink_DrawOverlays()
```

AST · строки 62–126

```
64 Если (PendingBinkOverlays.IsEmpty())
66   Завершает вызов без значения
69 Если (!GEngine || !GEngine->GameViewport || !GEngine->GameViewport->Viewport)
71   Вызывает PendingBinkOverlays.Reset()
72   Завершает вызов без значения
77 Объявляет — TArray<FBinkOverlayRenderJob> RenderJobs;
78 Вызывает RenderJobs.Reserve(PendingBinkOverlays.Num())
80 Перебор — for (const FBinkOverlayJob& job : PendingBinkOverlays)
82   Объявляет — FBinkTextures* tex = job.Player ? job.Player->bink_textures : nullptr;
83   Если (tex)
85     Вызывает RenderJobs.Add({ tex, job.ulx, job.uly, job.lrx, job.lry, 0, 80 })
89 Вызывает PendingBinkOverlays.Reset()
91 Если (RenderJobs.IsEmpty())
93   Завершает вызов без значения
96 Объявляет — FVector2D ScreenSize;
97 Вызывает GEngine->GameViewport->GetViewportSize(ScreenSize)
98 Объявляет — FTextureRHIRef BackBuffer = GEngine->GameViewport->Viewport->GetRenderTargetTexture();
100 Если (BackBuffer.IsValid())
102   Вызывает ENQUEUE_RENDER_COMMAND(BinkOverlays)( [BackBuffer, Jobs = MoveTemp(RenderJobs)](FRHICommandListImmediate& RHICmdList) mutable { Bink_DrawOverlays_Internal(RHICmdList, BackBuffer, MoveTemp(Jobs)); })
108 Иначе
110   Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().GetActiveTopLevelWindow();
111   Объявляет — ISlateViewportProvider* ViewportProvider = Window.IsValid() ? FSlateApplication::Get().GetRenderer()->GetViewportProvider(*Window) : nullptr;
112   Если (ViewportProvider)
114     Вызывает ENQUEUE_RENDER_COMMAND(BinkOverlays)( [ViewportProvider, Jobs = MoveTemp(RenderJobs)](FRHICommandListImmediate& RHICmdList) mutable { FRHITexture* BB = ViewportProvider->GetBackBufferResource(); if (BB) { FTextureRHIRef BBRef = BB; Bink_DrawOverlays_Internal(RHICmdList, BBRef, MoveTemp(Jobs)); } })
```

<a id="sym-432212"></a>

## UBinkFunctionLibrary::Bink_DrawOverlays::__anon0adeadd20102

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkFunctionLibrary.cpp, строка 104 · function

```
UBinkFunctionLibrary::Bink_DrawOverlays::__anon0adeadd20102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [BackBuffer, Jobs = MoveTemp(RenderJobs)]
105 Вызывает Bink_DrawOverlays_Internal(RHICmdList, BackBuffer, MoveTemp(Jobs))
```

<a id="sym-432213"></a>

## UBinkFunctionLibrary::Bink_DrawOverlays::__anon0adeadd20202

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkFunctionLibrary.cpp, строка 116 · function

```
UBinkFunctionLibrary::Bink_DrawOverlays::__anon0adeadd20202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 116–123

```
115 Захват лямбды — [ViewportProvider, Jobs = MoveTemp(RenderJobs)]
117 Объявляет — FRHITexture* BB = ViewportProvider->GetBackBufferResource();
118 Если (BB)
120   Объявляет — FTextureRHIRef BBRef = BB;
121   Вызывает Bink_DrawOverlays_Internal(RHICmdList, BBRef, MoveTemp(Jobs))
```

<a id="sym-432214"></a>

## UBinkFunctionLibrary::BinkLoadingMovie_GetDuration

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkFunctionLibrary.cpp, строка 128 · function

```
FTimespan UBinkFunctionLibrary::BinkLoadingMovie_GetDuration()
```

AST · строки 128–138

```
130 Объявляет — double ms = 0;
131 Если (GBinkMovieStreamer.IsValid() && GBinkMovieStreamer.Get()->bnk)
133   Объявляет — BINKHLINFO info = {};
134   Вызывает BinkHLGetInfo(GBinkMovieStreamer.Get()->bnk, &info)
135   Записывает в ms значение ((double)info.Frames) * ((double)info.FrameRateDiv) * 1000.0 / ((double)info.FrameRate)
137 Возвращает FTimespan::FromMilliseconds(ms)
```

<a id="sym-432215"></a>

## UBinkFunctionLibrary::BinkLoadingMovie_GetTime

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkFunctionLibrary.cpp, строка 140 · function

```
FTimespan UBinkFunctionLibrary::BinkLoadingMovie_GetTime()
```

AST · строки 140–150

```
142 Объявляет — double ms = 0;
143 Если (GBinkMovieStreamer.IsValid() && GBinkMovieStreamer.Get()->bnk)
145   Объявляет — BINKHLINFO info = {};
146   Вызывает BinkHLGetInfo(GBinkMovieStreamer.Get()->bnk, &info)
147   Записывает в ms значение ((double)info.FrameNum) * ((double)info.FrameRateDiv) * 1000.0 / ((double)info.FrameRate)
149 Возвращает FTimespan::FromMilliseconds(ms)
```

<a id="sym-432216"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogBink)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-432217"></a>

## BinkGetHDRSettings

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 28 · function

```
void BinkGetHDRSettings(int32 & OutTonemap,int32 & OutNits)
```

AST · строки 28–70

```
30 Объявляет — static const auto CVarHDROutputEnabled = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.HDR.EnableHDROutput"));
31 Объявляет — static const auto CVarDisplayOutputDevice = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.HDR.Display.OutputDevice"));
33 Записывает в OutTonemap значение 1
34 Записывает в OutNits значение 80
36 Если (GRHISupportsHDROutput && CVarHDROutputEnabled->GetValueOnRenderThread() != 0)
38   Объявляет — EDisplayOutputFormat outDev = static_cast<EDisplayOutputFormat>(CVarDisplayOutputDevice->GetValueOnRenderThread());
39   Объявляет — float DisplayMaxLuminance = HDRGetDisplayMaximumLuminance();
40   Выбор ветви — switch (outDev)
42     Ветка EDisplayOutputFormat::SDR_sRGB
43     Ветка EDisplayOutputFormat::SDR_Rec709
44     Ветка EDisplayOutputFormat::SDR_ExplicitGammaMapping
45       Записывает в OutTonemap значение 1
46       Записывает в OutNits значение 80
47       Выходит из ближайшего цикла или switch — break;
48     Ветка EDisplayOutputFormat::HDR_ACES_1000nit_ST2084
49       Записывает в OutTonemap значение 2
50       Записывает в OutNits значение (int32)DisplayMaxLuminance
51       Выходит из ближайшего цикла или switch — break;
52     Ветка EDisplayOutputFormat::HDR_ACES_1000nit_ScRGB
53       Записывает в OutTonemap значение 1
54       Записывает в OutNits значение (int32)DisplayMaxLuminance
55       Выходит из ближайшего цикла или switch — break;
56     Ветка EDisplayOutputFormat::HDR_ACES_2000nit_ST2084
57       Записывает в OutTonemap значение 2
58       Записывает в OutNits значение (int32)DisplayMaxLuminance
59       Выходит из ближайшего цикла или switch — break;
60     Ветка EDisplayOutputFormat::HDR_ACES_2000nit_ScRGB
61       Записывает в OutTonemap значение 1
62       Записывает в OutNits значение (int32)DisplayMaxLuminance
63       Выходит из ближайшего цикла или switch — break;
64     Ветка default
65       Записывает в OutTonemap значение 0
66       Записывает в OutNits значение 1000
67       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-432218"></a>

## BinkCloseOnRenderThread

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 74 · function

```
void BinkCloseOnRenderThread(struct BINK * & InOutBnk,struct FBinkTextures * & InOutTextures)
```

AST · строки 74–94

```
76 Объявляет — HBINK OldBnk = InOutBnk;
77 Объявляет — FBinkTextures* OldTextures = InOutTextures;
78 Записывает в InOutBnk значение nullptr
79 Записывает в InOutTextures значение nullptr
81 Если (OldBnk || OldTextures)
83   Вызывает ENQUEUE_RENDER_COMMAND(BinkClose)([OldBnk, OldTextures](FRHICommandListImmediate& RHICmdList) { // BinkClose must run BEFORE the texture buffers are freed: the bink async // worker threads decode directly into the CPU buffers registered via // BinkHLRegisterTextureBuffers, and BinkClose is what waits for any // in-flight frame decode to finish. Freeing the buffers first lets the // decoder scribble into freed memory (access violation on BinkTxx threads). if (OldBnk) { BinkClose(OldBnk); } if (OldTextures) { OldTextures->Destroy(); } })
```

<a id="sym-432219"></a>

## BinkCloseOnRenderThread::__anon1ac7524a0102

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 84 · function

```
BinkCloseOnRenderThread::__anon1ac7524a0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 84–92

```
83 Захват лямбды — [OldBnk, OldTextures]
90 Если (OldBnk)
90   Вызывает BinkClose(OldBnk)
91 Если (OldTextures)
91   Вызывает OldTextures->Destroy()
```

<a id="sym-432220"></a>

## BinkGetAndroidAPKPath

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 97 · function

```
FString BinkGetAndroidAPKPath()
```

AST · строки 97–112

```
99 Если (JNIEnv* env = FAndroidApplication::GetJavaEnv())
101   Объявляет — extern struct android_app* GNativeAndroidApp;
102   Объявляет — jclass clazz = env->GetObjectClass(GNativeAndroidApp->activity->clazz);
103   Объявляет — jmethodID methodID = env->GetMethodID(clazz, "getPackageCodePath", "()Ljava/lang/String;");
104   Объявляет — jobject result = env->CallObjectMethod(GNativeAndroidApp->activity->clazz, methodID);
105   Объявляет — jboolean isCopy;
106   Объявляет — const char* apkPath = env->GetStringUTFChars((jstring)result, &isCopy);
107   Объявляет — FString Path = FString(UTF8_TO_TCHAR(apkPath));
108   Вызывает env->ReleaseStringUTFChars((jstring)result, apkPath)
109   Возвращает Path
111 Возвращает FString()
```

<a id="sym-432221"></a>

## BinkImmediateCloseSoundSystem

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 127 · prototype

```
RADEXPFUNC void RADEXPLINK BinkImmediateCloseSoundSystem(S32 onoff)
```

Комментарий исходника

```
Expose this function for now so we can control sound system behavior
```

<a id="sym-432222"></a>

## BinkInitialize

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 129 · function

```
bool BinkInitialize()
```

AST · строки 129–146

```
131 Если (bink_initialized)
133   Возвращает true
136 Объявляет — int numSpeakers = GetNumSpeakers();
137 Если (numSpeakers <= 0)
139   Записывает в numSpeakers значение 2
142 Вызывает BinkImmediateCloseSoundSystem(0)
143 Вызывает BinkHLInit(4, 48000, (U32)numSpeakers)
144 Записывает в bink_initialized значение true
145 Возвращает true
```

<a id="sym-432223"></a>

## BinkUE4CookOnTheFlyPath

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 148 · function

```
FString BinkUE4CookOnTheFlyPath(FString path,const TCHAR * filename)
```

AST · строки 148–156

```
150 Объявляет — FString toPath = FPaths::ConvertRelativePathToFull(BINKTEMPPATH) + filename;
151 Объявляет — FString fromPath = path + filename;
152 Записывает в toPath значение toPath.Replace(TEXT("/./"), TEXT("/"))
153 Записывает в fromPath значение fromPath.Replace(TEXT("/./"), TEXT("/"))
154 Вызывает FPlatformFileManager::Get().GetPlatformFile().CopyFile(*toPath, *fromPath)
155 Возвращает toPath
```

<a id="sym-432224"></a>

## FBinkMediaPlayerModule::StartupModule

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 160 · function

```
void FBinkMediaPlayerModule::StartupModule()
```

AST · строки 160–192

```
162 Если (IsRunningCommandlet())
164   Завершает вызов без значения
167 Записывает в bPluginInitialized значение BinkInitialize()
169 Если (!bPluginInitialized)
171   Вызывает printf("Bink Error: %s\n", BinkGetError())
174 Записывает в GBinkMovieStreamer значение MakeShareable(new FBinkMovieStreamer)
175 Вызывает GetMoviePlayer()->RegisterMovieStreamer(GBinkMovieStreamer)
177 Ветка препроцессора — #if BINKPLUGIN_UE4_EDITOR
178   Объявляет — static ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
179   Если (SettingsModule && !IsRunningGame())
181     Вызывает SettingsModule->RegisterSettings("Project", "Project", "Bink Movies", LOCTEXT("MovieSettingsName", "Bink Movies"), LOCTEXT("MovieSettingsDescription", "Bink Movie player settings"), GetMutableDefault<UBinkMoviePlayerSettings>() )
187     Вызывает FEditorDelegates::BeginPIE.AddRaw(this, &FBinkMediaPlayerModule::HandleEditorTogglePIE)
188     Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FBinkMediaPlayerModule::HandleEditorTogglePIE)
191 Вызывает GetMutableDefault<UBinkMoviePlayerSettings>()->LoadConfig()
```

<a id="sym-432225"></a>

## FBinkMediaPlayerModule::ShutdownModule

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 194 · function

```
void FBinkMediaPlayerModule::ShutdownModule()
```

AST · строки 194–209

```
196 Если (bPluginInitialized)
198   Вызывает BinkHLShutdown()
199   Если (overlayHook.IsValid() && GEngine && GEngine->GameViewport)
201     Вызывает GEngine->GameViewport->OnDrawn().Remove(overlayHook)
204 Вызывает GBinkMovieStreamer.Reset()
205 Ветка препроцессора — #if BINKPLUGIN_UE4_EDITOR
206   Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
207   Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
```

<a id="sym-432226"></a>

## FBinkMediaPlayerModule::HandleEditorTogglePIE

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 212 · function

```
void FBinkMediaPlayerModule::HandleEditorTogglePIE(bool bIsSimulating)
```

AST · строки 212–223

```
214 Цикл — for (TObjectIterator<UBinkMediaPlayer> It; It; ++It)
216   Объявляет — UBinkMediaPlayer* Player = *It;
217   Вызывает Player->Close()
218   Если (Player->StartImmediately)
220     Вызывает Player->InitializePlayer()
```

<a id="sym-432227"></a>

## FBinkMediaPlayerModule::IsTickable

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 226 · function

```
bool FBinkMediaPlayerModule::IsTickable() const
```

AST · строки 226–226

```
226 Возвращает bPluginInitialized
```

<a id="sym-432228"></a>

## FBinkMediaPlayerModule::IsTickableInEditor

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 227 · function

```
bool FBinkMediaPlayerModule::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 227–227

```
227 Возвращает true
```

<a id="sym-432229"></a>

## FBinkMediaPlayerModule::GetStatId

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 228 · function

```
TStatId FBinkMediaPlayerModule::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FBinkMediaPlayerModule, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 228–228

```
228 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FBinkMediaPlayerModule, STATGROUP_Tickables)
```

<a id="sym-432230"></a>

## FBinkMediaPlayerModule::DrawBinks

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 230 · function

```
void FBinkMediaPlayerModule::DrawBinks()
```

AST · строки 230–243

```
234 Вызывает ENQUEUE_RENDER_COMMAND(BinkProcess)([](FRHICommandListImmediate& RHICmdList) { // GBinkHLProcessLock keeps BinkHLProcess from decoding a Bink that the // game thread has opened but not yet registered texture buffers for. FScopeLock HLLock(&GBinkHLProcessLock); BinkHLProcess(); })
242 Вызывает UBinkFunctionLibrary::Bink_DrawOverlays()
```

<a id="sym-432231"></a>

## FBinkMediaPlayerModule::DrawBinks::__anon1ac7524a0202

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 235 · function

```
FBinkMediaPlayerModule::DrawBinks::__anon1ac7524a0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 235–240

```
234 Захват лямбды — []
238 Объявляет — FScopeLock HLLock(&GBinkHLProcessLock);
239 Вызывает BinkHLProcess()
```

<a id="sym-432232"></a>

## FBinkMediaPlayerModule::Tick

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerModule.cpp, строка 245 · function

```
void FBinkMediaPlayerModule::Tick(float DeltaTime)
```

AST · строки 245–259

```
247 Если (GEngine && GEngine->GameViewport)
249   Если (overlayHook.IsValid())
251     Вызывает GEngine->GameViewport->OnDrawn().Remove(overlayHook)
253   Записывает в overlayHook значение GEngine->GameViewport->OnDrawn().AddRaw(this, &FBinkMediaPlayerModule::DrawBinks)
255 Иначе
257   Вызывает DrawBinks()
```

<a id="sym-432233"></a>

## BinkUE4CookOnTheFlyPath

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerPrivate.h, строка 24 · prototype

```
FString BinkUE4CookOnTheFlyPath(FString path,const TCHAR * filename)
```

[Разбор связанной реализации](symbols-0433.md#sym-432223)

<a id="sym-432234"></a>

## BinkInitialize

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerPrivate.h, строка 25 · prototype

```
bool BinkInitialize()
```

[Разбор связанной реализации](symbols-0433.md#sym-432222)

<a id="sym-432235"></a>

## GetNumSpeakers

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerPrivate.h, строка 27 · function

```
int GetNumSpeakers()
```

AST · строки 27–41

```
29 Если (!GEngine || !GEngine->GetAudioDeviceManager())
31   Возвращает 2
33 Объявляет — FAudioDevice *dev = FAudioDevice::GetMainAudioDevice().GetAudioDevice();
34 Если (dev)
35   Объявляет — Audio::FMixerDevice *mix = static_cast<Audio::FMixerDevice*>(dev);
36   Если (mix)
37     Возвращает mix->GetNumDeviceChannels()
40 Возвращает 2
```

<a id="sym-432236"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerPrivate.h, строка 43 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBink,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-432237"></a>

## BinkGetHDRSettings

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerPrivate.h, строка 62 · prototype

```
void BinkGetHDRSettings(int32 & OutTonemap,int32 & OutNits)
```

[Разбор связанной реализации](symbols-0433.md#sym-432217)

Комментарий исходника

```
Queries HDR CVars on the render thread and returns tonemap mode + output nits.
Call from the render thread only.
```

<a id="sym-432238"></a>

## BinkCloseOnRenderThread

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerPrivate.h, строка 66 · prototype

```
void BinkCloseOnRenderThread(struct BINK * & InOutBnk,struct FBinkTextures * & InOutTextures)
```

[Разбор связанной реализации](symbols-0433.md#sym-432218)

Комментарий исходника

```
Closes a Bink handle and frees its textures on the render thread.
Nulls out both pointers. Safe to call from the game thread.
```

<a id="sym-432239"></a>

## BinkGetAndroidAPKPath

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMediaPlayerPrivate.h, строка 81 · prototype

```
FString BinkGetAndroidAPKPath()
```

[Разбор связанной реализации](symbols-0433.md#sym-432220)

Комментарий исходника

```
Retrieves the APK code path via JNI. Returns empty string on failure.
```

<a id="sym-432240"></a>

## UBinkMoviePlayerSettings::UBinkMoviePlayerSettings

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMoviePlayerSettings.cpp, строка 7 · function

```
UBinkMoviePlayerSettings::UBinkMoviePlayerSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–16

```
8 Инициализирует — : Super(ObjectInitializer) , BinkBufferMode(MP_Bink_Stream) , BinkSoundTrack(MP_Bink_Sound_Simple) , BinkSoundTrackStart(0) , BinkDestinationUpperLeft(0,0) , BinkDestinationLowerRight(1,1) , BinkPixelFormat(PF_B8G8R8A8)
15 Пустое тело функции.
```

<a id="sym-432241"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogBinkMoviePlayer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-432242"></a>

## FBinkMovieStreamer::FBinkMovieStreamer

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 17 · function

```
FBinkMovieStreamer::FBinkMovieStreamer()
```

AST · строки 17–23

```
18 Инициализирует — : bnk() , bink_textures()
21 Записывает в MovieViewport значение MakeShareable(new FMovieViewport())
22 Записывает в PlaybackType значение MT_Normal
```

<a id="sym-432243"></a>

## FBinkMovieStreamer::~FBinkMovieStreamer

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 25 · function

```
FBinkMovieStreamer::~FBinkMovieStreamer()
```

AST · строки 25–32

```
27 Вызывает CloseMovie()
28 Вызывает Cleanup()
30 Вызывает FlushRenderingCommands()
31 Вызывает TextureFreeList.Empty()
```

<a id="sym-432244"></a>

## FBinkMovieStreamer::Init

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 34 · function

```
bool FBinkMovieStreamer::Init(const TArray<FString> & MoviePaths,TEnumAsByte<EMoviePlaybackType> inPlaybackType)
```

AST · строки 34–44

```
36 Если (MoviePaths.Num() == 0)
38   Возвращает false
40 Записывает в MovieIndex значение -1
41 Записывает в PlaybackType значение inPlaybackType
42 Записывает в StoredMoviePaths значение MoviePaths
43 Возвращает OpenNextMovie()
```

<a id="sym-432245"></a>

## FBinkMovieStreamer::GetMovieName

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 46 · function

```
FString FBinkMovieStreamer::GetMovieName()
```

AST · строки 46–49

```
48 Возвращает StoredMoviePaths.IsValidIndex(MovieIndex) ? StoredMoviePaths[MovieIndex] : TEXT("")
```

<a id="sym-432246"></a>

## FBinkMovieStreamer::IsLastMovieInPlaylist

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 51 · function

```
bool FBinkMovieStreamer::IsLastMovieInPlaylist()
```

AST · строки 51–54

```
53 Возвращает MovieIndex == StoredMoviePaths.Num() - 1
```

<a id="sym-432247"></a>

## FBinkMovieStreamer::ForceCompletion

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 56 · function

```
void FBinkMovieStreamer::ForceCompletion()
```

Передаёт управление CloseMovie без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает CloseMovie()
```

<a id="sym-432248"></a>

## FBinkMovieStreamer::Tick

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 61 · function

```
bool FBinkMovieStreamer::Tick(FRHICommandListBase & RHICmdList,float DeltaTime)
```

AST · строки 61–151

```
63 Если (!bnk)
65   Вызывает CloseMovie()
66   Если (MovieIndex < StoredMoviePaths.Num() - 1)
68     Вызывает OpenNextMovie()
70   Иначе
70     Если (PlaybackType != MT_Normal)
72       Записывает в MovieIndex значение PlaybackType == MT_LoadingLoop ? StoredMoviePaths.Num() - 2 : -1
73       Вызывает OpenNextMovie()
75     Иначе
77       Возвращает true
81 Объявляет — BINKHLINFO info = {};
82 Вызывает BinkHLGetInfo(bnk, &info)
83 Если (info.PlaybackState == 3)
85   Вызывает CloseMovie()
86   Если (MovieIndex < StoredMoviePaths.Num() - 1)
88     Вызывает OpenNextMovie()
90   Иначе
90     Если (PlaybackType != MT_Normal)
92       Записывает в MovieIndex значение PlaybackType == MT_LoadingLoop ? StoredMoviePaths.Num() - 2 : -1
93       Вызывает OpenNextMovie()
95     Иначе
97       Возвращает true
100 Если (!bnk)
102   Возвращает false
110 Объявляет — FScopeLock HLLock(&GBinkHLProcessLock);
111 Вызывает BinkHLProcess()
114 Объявляет — FSlateTexture2DRHIRef* CurrentTexture = Texture.Get();
115 Если (CurrentTexture)
117   Объявляет — FVector2D destUpperLeft = GetDefault<UBinkMoviePlayerSettings>()->BinkDestinationUpperLeft;
118   Объявляет — FVector2D destLowerRight = GetDefault<UBinkMoviePlayerSettings>()->BinkDestinationLowerRight;
120   Если (!CurrentTexture->IsInitialized())
122     Вызывает CurrentTexture->InitResource(RHICmdList)
125   Объявляет — FTextureRHIRef tex = CurrentTexture->GetTypedResource();
126   Объявляет — uint32 binkw = tex.GetReference()->GetSizeX();
127   Объявляет — uint32 binkh = tex.GetReference()->GetSizeY();
128   Объявляет — bool is_hdr = tex.GetReference()->GetFormat() != PF_B8G8R8A8;
130   Если (bink_textures)
132     Объявляет — int32 tonemap, out_nits;
133     Вызывает BinkGetHDRSettings(tonemap, out_nits)
137     Вызывает bink_textures->SetHDRSettings(tonemap, 1.0f, out_nits)
138     Вызывает bink_textures->SetDrawPosition( destUpperLeft.X, destUpperLeft.Y, destLowerRight.X, destLowerRight.Y)
142     Вызывает bink_textures->SetRenderTarget(tex.GetReference(), ERenderTargetLoadAction::EClear)
144     Вызывает bink_textures->Draw()
147   Вызывает MovieViewport->SetTexture(Texture)
150 Возвращает false
```

<a id="sym-432249"></a>

## FBinkMovieStreamer::Cleanup

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 153 · function

```
void FBinkMovieStreamer::Cleanup()
```

AST · строки 153–160

```
155 Вызывает FlushRenderingCommands()
156 Цикл — for (int32 TextureIndex = 0; TextureIndex < TextureFreeList.Num(); ++TextureIndex)
158   Вызывает BeginReleaseResource(TextureFreeList[TextureIndex].Get())
```

<a id="sym-432250"></a>

## FBinkMovieStreamer::OpenNextMovie

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 162 · function

```
bool FBinkMovieStreamer::OpenNextMovie()
```

AST · строки 162–269

```
164 Операция — MovieIndex++
165 Вызывает check(StoredMoviePaths.Num() > 0 && MovieIndex < StoredMoviePaths.Num())
167 Объявляет — U32 bufferMode = (U32)(int)GetDefault<UBinkMoviePlayerSettings>()->BinkBufferMode;
168 Объявляет — U32 soundTrack = (U32)(int)GetDefault<UBinkMoviePlayerSettings>()->BinkSoundTrack;
169 Объявляет — U32 soundStart = (U32)GetDefault<UBinkMoviePlayerSettings>()->BinkSoundTrackStart;
171 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
173 Объявляет — FString MoviePathTbl[] = { StoredMoviePaths[MovieIndex] + TEXT(".bk2") };
177 Цикл — for (int i = 0; i < (int)(sizeof(MoviePathTbl) / sizeof(MoviePathTbl[0])) && !bnk; ++i)
179   Объявляет — FString FullMoviePath = BINKMOVIEPATH + MoviePathTbl[i];
180   Ветка препроцессора — #if PLATFORM_ANDROID
181     Если (!IAndroidPlatformFile::GetPlatformPhysical().FileExists(*FullMoviePath))
182       Переходит к следующей итерации — continue;
185     Объявляет — int64 FileOffset = IAndroidPlatformFile::GetPlatformPhysical().FileStartOffset(*FullMoviePath);
186     Объявляет — FString FileRootPath = IAndroidPlatformFile::GetPlatformPhysical().FileRootPath(*FullMoviePath);
188     Если (IAndroidPlatformFile::GetPlatformPhysical().IsAsset(*FullMoviePath))
190       Объявляет — FString APKPath = BinkGetAndroidAPKPath();
191       Если (!APKPath.IsEmpty())
193         Записывает в bnk значение BinkHLOpen(TCHAR_TO_UTF8(*APKPath), soundTrack, soundStart, bufferMode, (U64)FileOffset)
196     Иначе
198       Записывает в bnk значение BinkHLOpen(TCHAR_TO_UTF8(*FileRootPath), soundTrack, soundStart, bufferMode, (U64)FileOffset)
200     Ветка препроцессора — #else
201       Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*FullMoviePath))
203         Объявляет — FString AbsPath = PlatformFile.ConvertToAbsolutePathForExternalAppForRead(*FullMoviePath);
204         Записывает в bnk значение BinkHLOpen(TCHAR_TO_UTF8(*AbsPath), soundTrack, soundStart, bufferMode, 0)
206       Если (!bnk)
208         Объявляет — FString CookPath = *BinkUE4CookOnTheFlyPath(FPaths::ConvertRelativePathToFull(BINKMOVIEPATH), *MoviePathTbl[i]);
209         Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*CookPath))
211           Объявляет — FString AbsPath = PlatformFile.ConvertToAbsolutePathForExternalAppForRead(*CookPath);
212           Записывает в bnk значение BinkHLOpen(TCHAR_TO_UTF8(*AbsPath), soundTrack, soundStart, bufferMode, 0)
218 Если (!bnk)
220   Возвращает false
224 Записывает в bink_textures значение FBinkTextures::CreateCPU(bnk, nullptr)
226 Если (!bink_textures)
228   Вызывает UE_LOGF(LogBinkMoviePlayer, Error, "FBinkMovieStreamer::OpenNextMovie: Failed to create CPU decode buffers.")
229   Вызывает BinkCloseOnRenderThread(bnk, bink_textures)
230   Возвращает false
233 Объявляет — BINKHLINFO info = {};
234 Вызывает BinkHLGetInfo(bnk, &info)
235 Объявляет — FIntPoint VideoDimensions = FIntPoint(info.Width, info.Height);
237 Если (VideoDimensions.X > 0 && VideoDimensions.Y > 0)
239   Объявляет — EPixelFormat pixelFmt = bink_force_pixel_format == PF_Unknown ? (EPixelFormat)GetDefault<UBinkMoviePlayerSettings>()->BinkPixelFormat : bink_force_pixel_format;
243   Если (TextureFreeList.Num() > 0)
245     Записывает в Texture значение TextureFreeList.Pop()
247     Если (Texture->GetWidth() != VideoDimensions.X || Texture->GetHeight() != VideoDimensions.Y)
249       Объявляет — FSlateTexture2DRHIRef* ref = Texture.Get();
250       Вызывает ENQUEUE_RENDER_COMMAND(UpdateMovieTexture)([ref, VideoDimensions](FRHICommandListImmediate& RHICmdList) { ref->Resize(VideoDimensions.X, VideoDimensions.Y); })
256   Иначе
258     Объявляет — const bool bCreateEmptyTexture = true;
259     Записывает в Texture значение MakeShareable(new FSlateTexture2DRHIRef(VideoDimensions.X, VideoDimensions.Y, pixelFmt, NULL, TexCreate_RenderTargetable, bCreateEmptyTexture))
260     Объявляет — FSlateTexture2DRHIRef* ref = Texture.Get();
262     Вызывает ENQUEUE_RENDER_COMMAND(InitMovieTexture)([ref](FRHICommandListImmediate& RHICmdList) { ref->InitResource(RHICmdList); })
268 Возвращает true
```

<a id="sym-432251"></a>

## FBinkMovieStreamer::OpenNextMovie::__anon8feb76da0102

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 251 · function

```
FBinkMovieStreamer::OpenNextMovie::__anon8feb76da0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [ref, VideoDimensions]
252 Вызывает ref->Resize(VideoDimensions.X, VideoDimensions.Y)
```

<a id="sym-432252"></a>

## FBinkMovieStreamer::OpenNextMovie::__anon8feb76da0202

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 263 · function

```
FBinkMovieStreamer::OpenNextMovie::__anon8feb76da0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [ref]
264 Вызывает ref->InitResource(RHICmdList)
```

<a id="sym-432253"></a>

## FBinkMovieStreamer::CloseMovie

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.cpp, строка 271 · function

```
void FBinkMovieStreamer::CloseMovie()
```

AST · строки 271–289

```
273 Если (GetMoviePlayer() != nullptr)
275   Вызывает BroadcastCurrentMovieClipFinished(GetMovieName())
278 Если (Texture.IsValid())
280   Вызывает TextureFreeList.Add(Texture)
281   Вызывает MovieViewport->SetTexture(NULL)
282   Вызывает Texture.Reset()
285 Если (bnk)
287   Вызывает BinkCloseOnRenderThread(bnk, bink_textures)
```

<a id="sym-432254"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBinkMoviePlayer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-432255"></a>

## FBinkMovieStreamer::FBinkMovieStreamer

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 17 · prototype

```
FBinkMovieStreamer::FBinkMovieStreamer()
```

[Разбор связанной реализации](symbols-0433.md#sym-432242)

<a id="sym-432256"></a>

## FBinkMovieStreamer::~FBinkMovieStreamer

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 18 · prototype

```
FBinkMovieStreamer::~FBinkMovieStreamer()
```

[Разбор связанной реализации](symbols-0433.md#sym-432243)

<a id="sym-432257"></a>

## FBinkMovieStreamer::Init

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 20 · prototype

```
bool FBinkMovieStreamer::Init(const TArray<FString> & MoviePaths,TEnumAsByte<EMoviePlaybackType> inPlaybackType)
```

[Разбор связанной реализации](symbols-0433.md#sym-432244)

<a id="sym-432258"></a>

## FBinkMovieStreamer::ForceCompletion

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 21 · prototype

```
void FBinkMovieStreamer::ForceCompletion()
```

[Разбор связанной реализации](symbols-0433.md#sym-432247)

<a id="sym-432259"></a>

## FBinkMovieStreamer::Tick

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 22 · prototype

```
bool FBinkMovieStreamer::Tick(FRHICommandListBase & RHICmdList,float DeltaTime)
```

[Разбор связанной реализации](symbols-0433.md#sym-432248)

<a id="sym-432260"></a>

## FBinkMovieStreamer::GetViewportInterface

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 23 · function

```
TSharedPtr<class ISlateViewport> FBinkMovieStreamer::GetViewportInterface()
```

AST · строки 23–23

```
23 Возвращает MovieViewport
```

<a id="sym-432261"></a>

## FBinkMovieStreamer::GetAspectRatio

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 24 · function

```
float FBinkMovieStreamer::GetAspectRatio() const
```

AST · строки 24–24

```
24 Возвращает (float)MovieViewport->GetSize().X / (float)MovieViewport->GetSize().Y
```

<a id="sym-432262"></a>

## FBinkMovieStreamer::GetMovieName

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 25 · prototype

```
FString FBinkMovieStreamer::GetMovieName()
```

[Разбор связанной реализации](symbols-0433.md#sym-432245)

<a id="sym-432263"></a>

## FBinkMovieStreamer::IsLastMovieInPlaylist

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 26 · prototype

```
bool FBinkMovieStreamer::IsLastMovieInPlaylist()
```

[Разбор связанной реализации](symbols-0433.md#sym-432246)

<a id="sym-432264"></a>

## FBinkMovieStreamer::Cleanup

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 27 · prototype

```
void FBinkMovieStreamer::Cleanup()
```

[Разбор связанной реализации](symbols-0433.md#sym-432249)

<a id="sym-432265"></a>

## FBinkMovieStreamer::GetTexture

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 28 · function

```
FTextureRHIRef FBinkMovieStreamer::GetTexture()
```

AST · строки 28–28

```
28 Возвращает Texture->IsValid() ? Texture->GetRHIRef() : nullptr
```

<a id="sym-432266"></a>

## FBinkMovieStreamer::OnCurrentMovieClipFinished

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 31 · function

```
FOnCurrentMovieClipFinished & FBinkMovieStreamer::OnCurrentMovieClipFinished()
```

Границы Ctags · строки 31–31

```
31 Возвращает OnCurrentMovieClipFinishedDelegate
```

<a id="sym-432267"></a>

## FBinkMovieStreamer::OpenNextMovie

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 33 · prototype

```
bool FBinkMovieStreamer::OpenNextMovie()
```

[Разбор связанной реализации](symbols-0433.md#sym-432250)

<a id="sym-432268"></a>

## FBinkMovieStreamer::CloseMovie

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkMovieStreamer.h, строка 34 · prototype

```
void FBinkMovieStreamer::CloseMovie()
```

[Разбор связанной реализации](symbols-0433.md#sym-432253)

<a id="sym-432269"></a>

## FBinkTextures::Create

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkRHI.h, строка 19 · prototype

```
FBinkTextures * FBinkTextures::Create(HBINK bink,void * user_ptr=nullptr)
```

[Разбор связанной реализации](symbols-0433.md#sym-432285)

Комментарий исходника

```
Full creation (CPU + GPU). Must be called on the render thread.
```

<a id="sym-432270"></a>

## FBinkTextures::CreateCPU

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkRHI.h, строка 24 · prototype

```
FBinkTextures * FBinkTextures::CreateCPU(HBINK bink,void * user_ptr=nullptr)
```

[Разбор связанной реализации](symbols-0433.md#sym-432286)

Комментарий исходника

```
Creates only the CPU-side decode buffers and registers them with BinkHL.
Safe to call from the game thread. GPU textures are created lazily on
the render thread the first time Draw() is called.
```

<a id="sym-432271"></a>

## FBinkTextures::Destroy

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkRHI.h, строка 27 · prototype

```
void FBinkTextures::Destroy()
```

[Разбор связанной реализации](symbols-0433.md#sym-432288)

Комментарий исходника

```
Frees all GPU + CPU resources.
```

<a id="sym-432272"></a>

## FBinkTextures::SetRenderTarget

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkRHI.h, строка 31 · prototype

```
void FBinkTextures::SetRenderTarget(FRHITexture * rt,ERenderTargetLoadAction load_action)
```

[Разбор связанной реализации](symbols-0433.md#sym-432296)

<a id="sym-432273"></a>

## FBinkTextures::SetDrawPosition

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkRHI.h, строка 32 · prototype

```
void FBinkTextures::SetDrawPosition(float x0,float y0,float x1,float y1)
```

[Разбор связанной реализации](symbols-0433.md#sym-432291)

<a id="sym-432274"></a>

## FBinkTextures::SetDrawCorners

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkRHI.h, строка 33 · prototype

```
void FBinkTextures::SetDrawCorners(float Ax,float Ay,float Bx,float By,float Cx,float Cy)
```

[Разбор связанной реализации](symbols-0433.md#sym-432292)

<a id="sym-432275"></a>

## FBinkTextures::SetSourceRect

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkRHI.h, строка 34 · prototype

```
void FBinkTextures::SetSourceRect(float u0,float v0,float u1,float v1)
```

[Разбор связанной реализации](symbols-0433.md#sym-432293)

<a id="sym-432276"></a>

## FBinkTextures::SetAlphaSettings

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkRHI.h, строка 35 · prototype

```
void FBinkTextures::SetAlphaSettings(float alpha,int32 draw_flags)
```

[Разбор связанной реализации](symbols-0433.md#sym-432294)

<a id="sym-432277"></a>

## FBinkTextures::SetHDRSettings

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkRHI.h, строка 36 · prototype

```
void FBinkTextures::SetHDRSettings(int32 tonemap,float exposure,int32 out_nits)
```

[Разбор связанной реализации](symbols-0433.md#sym-432295)

<a id="sym-432278"></a>

## FBinkTextures::Draw

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkRHI.h, строка 39 · prototype

```
void FBinkTextures::Draw()
```

[Разбор связанной реализации](symbols-0433.md#sym-432289)

Комментарий исходника

```
Draws the current Bink frame to the previously-set render target.
```

<a id="sym-432279"></a>

## FBinkTextures::EnsureGpuTextures

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/BinkRHI.h, строка 80 · prototype

```
void FBinkTextures::EnsureGpuTextures()
```

[Разбор связанной реализации](symbols-0433.md#sym-432287)

<a id="sym-432280"></a>

## binkdefopen

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binkpluginRHI.cpp, строка 15 · function

```
S32 RADLINK binkdefopen(UINTa * user_data,const char * fn,U64 * optional_out_file_size)
```

AST · строки 15–29

```
17 Объявляет — FString Path = UTF8_TO_TCHAR(fn);
18 Объявляет — IFileHandle* Handle = FPlatformFileManager::Get().GetPlatformFile().OpenRead(*Path);
19 Если (!Handle)
21   Возвращает 0
23 Записывает в user_data[0] значение (UINTa)Handle
24 Если (optional_out_file_size)
26   Записывает в *optional_out_file_size значение (U64)Handle->Size()
28 Возвращает 1
```

<a id="sym-432281"></a>

## binkdefread

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binkpluginRHI.cpp, строка 32 · function

```
U64 RADLINK binkdefread(UINTa * user_data,void * dest,U64 bytes)
```

AST · строки 32–46

```
34 Объявляет — IFileHandle* Handle = (IFileHandle*)user_data[0];
35 Если (!Handle)
37   Возвращает 0
40 Объявляет — int64 ToRead = (int64)bytes;
41 Если (Handle->Read(static_cast<uint8*>(dest), ToRead))
43   Возвращает (U64)ToRead
45 Возвращает 0
```

<a id="sym-432282"></a>

## binkdefseek

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binkpluginRHI.cpp, строка 49 · function

```
void RADLINK binkdefseek(UINTa * user_data,U64 pos)
```

AST · строки 49–56

```
51 Объявляет — IFileHandle* Handle = (IFileHandle*)user_data[0];
52 Если (Handle)
54   Вызывает Handle->Seek((int64)pos)
```

<a id="sym-432283"></a>

## binkdefclose

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binkpluginRHI.cpp, строка 59 · function

```
void RADLINK binkdefclose(UINTa * user_data)
```

AST · строки 59–64

```
61 Объявляет — IFileHandle* Handle = (IFileHandle*)user_data[0];
62 Операция — delete Handle
63 Записывает в user_data[0] значение 0
```

<a id="sym-432284"></a>

## BinkRegisterExternalTexture

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 13 · function

```
FRDGTextureRef BinkRegisterExternalTexture(FRDGBuilder & GraphBuilder,FRHITexture * Texture,const TCHAR * NameIfUnregistered)
```

AST · строки 13–20

```
15 Если (FRDGTextureRef FoundTexture = GraphBuilder.FindExternalTexture(Texture))
17   Возвращает FoundTexture
19 Возвращает GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Texture, NameIfUnregistered))
```

<a id="sym-432285"></a>

## FBinkTextures::Create

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 26 · function

```
FBinkTextures * FBinkTextures::Create(HBINK bink,void * user_ptr)
```

AST · строки 26–36

```
28 Объявляет — FBinkTextures* textures = FBinkTextures::CreateCPU(bink, user_ptr);
29 Если (!textures)
31   Возвращает nullptr
34 Вызывает textures->EnsureGpuTextures()
35 Возвращает textures
```

<a id="sym-432286"></a>

## FBinkTextures::CreateCPU

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 41 · function

```
FBinkTextures * FBinkTextures::CreateCPU(HBINK bink,void * user_ptr)
```

AST · строки 41–109

```
43 Объявляет — FBinkTextures* textures = (FBinkTextures*)FMemory::Malloc(sizeof(*textures));
44 Если (textures == 0)
46   Возвращает 0
49 Объявляет — BINKHLINFO hlinfo = {};
50 Вызывает BinkHLGetInfo(bink, &hlinfo)
52 Вызывает FMemory::Memset(textures, 0, sizeof(*textures))
53 Записывает в textures->user_ptr значение user_ptr
54 Записывает в textures->bink значение bink
55 Записывает в textures->video_width значение hlinfo.Width
56 Записывает в textures->video_height значение hlinfo.Height
59 Записывает в textures->YABufferWidth значение hlinfo.TextureBufferYAWidth
60 Записывает в textures->YABufferHeight значение hlinfo.TextureBufferYAHeight
61 Записывает в textures->ChBufferWidth значение hlinfo.TextureBufferChWidth
62 Записывает в textures->ChBufferHeight значение hlinfo.TextureBufferChHeight
63 Записывает в textures->NeedAlpha значение hlinfo.NeedAlpha
64 Записывает в textures->NeedHDR значение hlinfo.NeedHDR
65 Записывает в textures->bGpuTexturesCreated значение 0
67 Объявляет — const U32 LumaSize = textures->YABufferWidth * textures->YABufferHeight;
68 Объявляет — const U32 ChromaSize = textures->ChBufferWidth * textures->ChBufferHeight;
70 Цикл — for (int i = 0; i < BINKMAXFRAMEBUFFERS; ++i)
72   Записывает в textures->Luma[i] значение (U8*)FMemory::Malloc(LumaSize)
73   Записывает в textures->cR[i] значение (U8*)FMemory::Malloc(ChromaSize)
74   Записывает в textures->cB[i] значение (U8*)FMemory::Malloc(ChromaSize)
75   Записывает в textures->Alpha[i] значение textures->NeedAlpha ? (U8*)FMemory::Malloc(LumaSize) : nullptr
76   Записывает в textures->HDR[i] значение textures->NeedHDR ? (U8*)FMemory::Malloc(LumaSize) : nullptr
78   Если (!textures->Luma[i] || !textures->cR[i] || !textures->cB[i] || (textures->NeedAlpha && !textures->Alpha[i]) || (textures->NeedHDR && !textures->HDR[i]))
82     Вызывает textures->Destroy()
83     Возвращает nullptr
86   Вызывает FMemory::Memset(textures->Luma[i], 0, LumaSize)
87   Вызывает FMemory::Memset(textures->cR[i], 128, ChromaSize)
88   Вызывает FMemory::Memset(textures->cB[i], 128, ChromaSize)
89   Если (textures->Alpha[i])
89     Вызывает FMemory::Memset(textures->Alpha[i], 255, LumaSize)
90   Если (textures->HDR[i])
90     Вызывает FMemory::Memset(textures->HDR[i], 0, LumaSize)
93 Объявляет — U8* AlphaPtrs[BINKMAXFRAMEBUFFERS] = { textures->Alpha[0], textures->Alpha[1] };
94 Объявляет — U8* HDRPtrs[BINKMAXFRAMEBUFFERS] = { textures->HDR[0], textures->HDR[1] };
96 Вызывает BinkHLRegisterTextureBuffers(bink, textures->Luma, textures->cR, textures->cB, textures->NeedAlpha ? AlphaPtrs : nullptr, textures->NeedHDR ? HDRPtrs : nullptr)
103 Вызывает textures->SetDrawCorners(0, 0, 1, 0, 0, 1)
104 Вызывает textures->SetSourceRect(0, 0, 1, 1)
105 Вызывает textures->SetAlphaSettings(1, 0)
106 Вызывает textures->SetHDRSettings(0, 1.0f, 80)
108 Возвращает textures
```

<a id="sym-432287"></a>

## FBinkTextures::EnsureGpuTextures

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 115 · function

```
void FBinkTextures::EnsureGpuTextures()
```

AST · строки 115–145

```
117 Если (bGpuTexturesCreated)
119   Завершает вызов без значения
122 Вызывает check(IsInRenderingThread())
124 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
125 Объявляет — EPixelFormat Format = PF_R8;
126 Объявляет — ETextureCreateFlags TexFlags = TexCreate_NoTiling;
128 Объявляет — const FRHITextureCreateDesc YADesc = FRHITextureCreateDesc::Create2D(TEXT("BINK"), YABufferWidth, YABufferHeight, Format) .SetFlags(TexFlags);
131 Объявляет — const FRHITextureCreateDesc ChDesc = FRHITextureCreateDesc::Create2D(TEXT("BINK"), ChBufferWidth, ChBufferHeight, Format) .SetFlags(TexFlags);
135 Цикл — for (int i = 0; i < BINKMAXFRAMEBUFFERS; ++i)
137   Записывает в Ytexture[i] значение RHICmdList.CreateTexture(YADesc)
138   Записывает в cRtexture[i] значение RHICmdList.CreateTexture(ChDesc)
139   Записывает в cBtexture[i] значение RHICmdList.CreateTexture(ChDesc)
140   Если (NeedAlpha)
140     Записывает в Atexture[i] значение RHICmdList.CreateTexture(YADesc)
141   Если (NeedHDR)
141     Записывает в Htexture[i] значение RHICmdList.CreateTexture(YADesc)
144 Записывает в bGpuTexturesCreated значение 1
```

<a id="sym-432288"></a>

## FBinkTextures::Destroy

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 149 · function

```
void FBinkTextures::Destroy()
```

AST · строки 149–173

```
155 Записывает в bGpuTexturesCreated значение 0
157 Цикл — for (int i = 0; i < BINKMAXFRAMEBUFFERS; ++i)
159   Если (Ytexture[i].IsValid())
159     Вызывает Ytexture[i].SafeRelease()
160   Если (cRtexture[i].IsValid())
160     Вызывает cRtexture[i].SafeRelease()
161   Если (cBtexture[i].IsValid())
161     Вызывает cBtexture[i].SafeRelease()
162   Если (Atexture[i].IsValid())
162     Вызывает Atexture[i].SafeRelease()
163   Если (Htexture[i].IsValid())
163     Вызывает Htexture[i].SafeRelease()
165   Если (Luma[i])
165     Вызывает FMemory::Free(Luma[i])
165     Записывает в Luma[i] значение nullptr
166   Если (cR[i])
166     Вызывает FMemory::Free(cR[i])
166     Записывает в cR[i] значение nullptr
167   Если (cB[i])
167     Вызывает FMemory::Free(cB[i])
167     Записывает в cB[i] значение nullptr
168   Если (Alpha[i])
168     Вызывает FMemory::Free(Alpha[i])
168     Записывает в Alpha[i] значение nullptr
169   Если (HDR[i])
169     Вызывает FMemory::Free(HDR[i])
169     Записывает в HDR[i] значение nullptr
172 Вызывает FMemory::Free(this)
```

<a id="sym-432289"></a>

## FBinkTextures::Draw

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 176 · function

```
void FBinkTextures::Draw()
```

AST · строки 176–398

```
179 Если (RenderTarget == nullptr)
181   Завершает вызов без значения
185 Вызывает EnsureGpuTextures()
187 Объявляет — int hasAPlane = NeedAlpha;
188 Объявляет — int hasHPlane = NeedHDR;
190 Объявляет — BINKHLINFO Info;
191 Вызывает BinkHLGetInfo(bink, &Info)
192 Если (Info.TextureDrawFrame == 0)
194   Завершает вызов без значения
196 Объявляет — int Idx = (int)Info.TextureDrawIndex;
197 Если (Idx < 0 || Idx >= BINKMAXFRAMEBUFFERS)
199   Вызывает UE_LOGF(LogBink, Error, "FBinkTextures::Draw: TextureDrawIndex %d out of range [0, %d)", Idx, BINKMAXFRAMEBUFFERS)
200   Завершает вызов без значения
203 Объявляет — FRDGBuilder BinkGraphBuilder(FRHICommandListImmediate::Get());
204 Объявляет — FBinkParameters* consts = BinkGraphBuilder.AllocParameters<FBinkParameters>();
206 Объявляет — FRDGTexture* BinkRDGTexture = BinkRegisterExternalTexture(BinkGraphBuilder, RenderTarget, TEXT("Bink_RT"));
207 Записывает в consts->RenderTargets[0] значение FRenderTargetBinding(BinkRDGTexture, RenderTargetLoadAction, 0)
208 Записывает в consts->tex0 значение BinkRegisterExternalTexture(BinkGraphBuilder, Ytexture[Idx], TEXT("BinkY"))
209 Записывает в consts->tex1 значение BinkRegisterExternalTexture(BinkGraphBuilder, cRtexture[Idx], TEXT("BinkCr"))
210 Записывает в consts->tex2 значение BinkRegisterExternalTexture(BinkGraphBuilder, cBtexture[Idx], TEXT("BinkCb"))
211 Записывает в consts->tex3 значение BinkRegisterExternalTexture(BinkGraphBuilder, hasAPlane ? Atexture[Idx] : Ytexture[Idx], TEXT("BinkA"))
212 Записывает в consts->tex4 значение BinkRegisterExternalTexture(BinkGraphBuilder, hasHPlane ? Htexture[Idx] : Ytexture[Idx], TEXT("BinkH"))
213 Записывает в consts->samp0 значение TStaticSamplerState<SF_Bilinear>::GetRHI()
214 Записывает в consts->samp1 значение TStaticSamplerState<SF_Bilinear>::GetRHI()
215 Записывает в consts->samp2 значение TStaticSamplerState<SF_Bilinear>::GetRHI()
216 Записывает в consts->samp3 значение TStaticSamplerState<SF_Bilinear>::GetRHI()
217 Записывает в consts->samp4 значение TStaticSamplerState<SF_Bilinear>::GetRHI()
219 Если (draw_type == 3)
221   Объявляет — unsigned BinkColorA = 0xffffffff;
222   Объявляет — unsigned BinkColorB = 0xffc0c0c0;
223   Записывает в consts->consta.X значение ((F32)(S32)((BinkColorA >> 0) & 255)) * (1.0f / 255.0f)
224   Записывает в consts->consta.Y значение ((F32)(S32)((BinkColorA >> 8) & 255)) * (1.0f / 255.0f)
225   Записывает в consts->consta.Z значение ((F32)(S32)((BinkColorA >> 16) & 255)) * (1.0f / 255.0f)
226   Записывает в consts->consta.W значение ((F32)(S32)((BinkColorA >> 24) & 255)) * (1.0f / 255.0f)
227   Записывает в consts->crc.X значение ((F32)(S32)((BinkColorB >> 0) & 255)) * (1.0f / 255.0f)
228   Записывает в consts->crc.Y значение ((F32)(S32)((BinkColorB >> 8) & 255)) * (1.0f / 255.0f)
229   Записывает в consts->crc.Z значение ((F32)(S32)((BinkColorB >> 16) & 255)) * (1.0f / 255.0f)
230   Записывает в consts->crc.W значение ((F32)(S32)((BinkColorB >> 24) & 255)) * (1.0f / 255.0f)
231   Записывает в consts->cbc.X значение ((F32)video_width) / 8.0f
232   Записывает в consts->cbc.Y значение ((F32)video_height) / 8.0f
233   Записывает в consts->cbc.Z значение 0.f
234   Записывает в consts->cbc.W значение 0.f
236 Иначе
238   Записывает в consts->consta.Z значение consts->consta.Y = consts->consta.X = draw_type == 1 ? alpha : 1.0f
239   Записывает в consts->consta.W значение alpha
241   Если (hasHPlane)
244     Записывает в consts->crc.X значение Info.cs0
245     Записывает в consts->crc.Y значение exposure
246     Записывает в consts->crc.Z значение out_luma
247     Записывает в consts->crc.W значение 0
248     Записывает в consts->cbc.X значение Info.cs1
249     Записывает в consts->cbc.Y значение Info.cs2
250     Записывает в consts->cbc.Z значение Info.cs3
251     Записывает в consts->cbc.W значение Info.cs4
253   Иначе
256     Записывает в consts->crc.X значение Info.cs0
257     Записывает в consts->crc.Y значение Info.cs1
258     Записывает в consts->crc.Z значение Info.cs2
259     Записывает в consts->crc.W значение Info.cs3
260     Записывает в consts->cbc.X значение Info.cs4
261     Записывает в consts->cbc.Y значение Info.cs5
262     Записывает в consts->cbc.Z значение Info.cs6
263     Записывает в consts->cbc.W значение Info.cs7
264     Записывает в consts->adj.X значение Info.cs8
265     Записывает в consts->adj.Y значение Info.cs9
266     Записывает в consts->adj.Z значение Info.cs10
267     Записывает в consts->adj.W значение Info.cs11
268     Записывает в consts->yscale.X значение Info.cs12
269     Записывает в consts->yscale.Y значение Info.cs13
270     Записывает в consts->yscale.Z значение Info.cs14
271     Записывает в consts->yscale.W значение Info.cs15
275 Записывает в consts->xy_xform0.X значение (Bx - Ax) * 2.0f
276 Записывает в consts->xy_xform0.Y значение (Cx - Ax) * 2.0f
277 Записывает в consts->xy_xform0.Z значение (By - Ay) * -2.0f
278 Записывает в consts->xy_xform0.W значение (Cy - Ay) * -2.0f
279 Записывает в consts->xy_xform1.X значение Ax * 2.0f - 1.0f
280 Записывает в consts->xy_xform1.Y значение 1.0f - Ay * 2.0f
281 Записывает в consts->xy_xform1.Z значение 0.0f
282 Записывает в consts->xy_xform1.W значение 0.0f
285 Объявляет — F32 luma_u = (F32)video_width / (F32)YABufferWidth;
286 Объявляет — F32 luma_v = (F32)video_height / (F32)YABufferHeight;
287 Объявляет — F32 chroma_u = (F32)(video_width / 2) / (F32)ChBufferWidth;
288 Объявляет — F32 chroma_v = (F32)(video_height / 2) / (F32)ChBufferHeight;
290 Записывает в consts->uv_xform0.X значение (u1 - u0) * luma_u
291 Записывает в consts->uv_xform0.Y значение 0.0f
292 Записывает в consts->uv_xform0.Z значение (u1 - u0) * chroma_u
293 Записывает в consts->uv_xform0.W значение 0.0f
295 Записывает в consts->uv_xform1.X значение 0.0f
296 Записывает в consts->uv_xform1.Y значение (v1 - v0) * luma_v
297 Записывает в consts->uv_xform1.Z значение 0.0f
298 Записывает в consts->uv_xform1.W значение (v1 - v0) * chroma_v
300 Записывает в consts->uv_xform2.X значение u0 * luma_u
301 Записывает в consts->uv_xform2.Y значение v0 * luma_v
302 Записывает в consts->uv_xform2.Z значение u0 * chroma_u
303 Записывает в consts->uv_xform2.W значение v0 * chroma_v
306 Объявляет — FBinkDrawVS::FParameters* vert_params = BinkGraphBuilder.AllocParameters<FBinkDrawVS::FParameters>();
307 Записывает в vert_params->BinkParameters значение *consts
309 Объявляет — FBinkDrawICtCpPS::FParameters* ictcp_params = BinkGraphBuilder.AllocParameters<FBinkDrawICtCpPS::FParameters>();
310 Записывает в ictcp_params->BinkParameters значение *consts
312 Объявляет — FBinkDrawYCbCrPS::FParameters* ycbcr_params = BinkGraphBuilder.AllocParameters<FBinkDrawYCbCrPS::FParameters>();
313 Записывает в ycbcr_params->BinkParameters значение *consts
315 Объявляет — auto* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
316 Объявляет — TShaderMapRef<FBinkDrawVS> DrawVS(ShaderMap);
318 Объявляет — FBinkDrawICtCpPS::FPermutationDomain ictcp_pv;
319 Вызывает ictcp_pv.Set<FBinkDrawICtCpPS::FALPHA>(!!hasAPlane)
320 Вызывает ictcp_pv.Set<FBinkDrawICtCpPS::FTONEMAP>(tonemap == 1)
321 Вызывает ictcp_pv.Set<FBinkDrawICtCpPS::FST2084>(tonemap == 2)
322 Объявляет — TShaderMapRef<FBinkDrawICtCpPS> DrawICtCpPS(ShaderMap, ictcp_pv);
324 Объявляет — FBinkDrawYCbCrPS::FPermutationDomain ycbcr_pv;
325 Вызывает ycbcr_pv.Set<FBinkDrawYCbCrPS::FALPHA>(!!hasAPlane)
326 Вызывает ycbcr_pv.Set<FBinkDrawYCbCrPS::FSRGB>(!!(draw_flags & 0x80000000))
327 Объявляет — TShaderMapRef<FBinkDrawYCbCrPS> DrawYCbCrPS(ShaderMap, ycbcr_pv);
329 Объявляет — FRDGEventName EventName(TEXT("Bink"));
330 Вызывает BinkGraphBuilder.AddPass( MoveTemp(EventName), consts, ERDGPassFlags::Raster | ERDGPassFlags::SkipRenderPass, [&](FRHICommandListImmediate& RHICmdList) { FUpdateTextureRegion2D region_YAH(0, 0, 0, 0, YABufferWidth, YABufferHeight); FUpdateTextureRegion2D region_Ch(0, 0, 0, 0, ChBufferWidth, ChBufferHeight); RHICmdList.UpdateTexture2D(Ytexture[Idx], 0, region_YAH, YABufferWidth, (uint8*)Luma[Idx]); RHICmdList.UpdateTexture2D(cRtexture[Idx], 0, region_Ch, ChBufferWidth, (uint8*)cR[Idx]); RHICmdList.UpdateTexture2D(cBtexture[Idx], 0, region_Ch, ChBufferWidth, (uint8*)cB[Idx]); if (hasAPlane && Alpha[Idx]) { RHICmdList.UpdateTexture2D(Atexture[Idx], 0, region_YAH, YABufferWidth, (uint8*)Alpha[Idx]); } if (hasHPlane && HDR[Idx]) { RHICmdList.UpdateTexture2D(Htexture[Idx], 0, region_YAH, YABufferWidth, (uint8*)HDR[Idx]); } RHICmdList.Transition(FRHITransitionInfo(consts->RenderTargets[0].GetTexture()->GetRHI()->GetTexture2D(), ERHIAccess::Unknown, ERHIAccess::RTV)); FRHIRenderPassInfo RPInfo(consts->RenderTargets[0].GetTexture()->GetRHI()->GetTexture2D(), MakeRenderTargetActions(RenderTargetLoadAction, ERenderTargetStoreAction::EStore)); RHICmdList.BeginRenderPass(RPInfo, TEXT("BinkPass")); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); if ((!hasAPlane && alpha >= 0.999f) || draw_type == 2) { GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); } else if (draw_type == 1) { GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_Zero>::GetRHI(); } else { GraphicsPSOInit.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_One, BF_Zero>::GetRHI(); } GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None, ERasterizerDepthClipMode::DepthClip, false>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); FVertexDeclarationElementList Elements; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = PipelineStateCache::GetOrCreateVertexDeclaration(Elements); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = DrawVS.GetVertexShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleStrip; if (hasHPlane) { GraphicsPSOInit.BoundShaderState.PixelShaderRHI = DrawICtCpPS.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, DrawICtCpPS, DrawICtCpPS.GetPixelShader(), *ictcp_params); } else { GraphicsPSOInit.BoundShaderState.PixelShaderRHI = DrawYCbCrPS.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParameters(RHICmdList, DrawYCbCrPS, DrawYCbCrPS.GetPixelShader(), *ycbcr_params); } SetShaderParameters(RHICmdList, DrawVS, DrawVS.GetVertexShader(), *vert_params); RHICmdList.DrawPrimitive(0, 2, 1); RHICmdList.EndRenderPass(); })
397 Вызывает BinkGraphBuilder.Execute()
```

<a id="sym-432290"></a>

## FBinkTextures::Draw::__anon7079487e0102

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 335 · function

```
FBinkTextures::Draw::__anon7079487e0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 335–395

```
334 Захват лямбды — [&]
336 Объявляет — FUpdateTextureRegion2D region_YAH(0, 0, 0, 0, YABufferWidth, YABufferHeight);
337 Объявляет — FUpdateTextureRegion2D region_Ch(0, 0, 0, 0, ChBufferWidth, ChBufferHeight);
339 Вызывает RHICmdList.UpdateTexture2D(Ytexture[Idx], 0, region_YAH, YABufferWidth, (uint8*)Luma[Idx])
340 Вызывает RHICmdList.UpdateTexture2D(cRtexture[Idx], 0, region_Ch, ChBufferWidth, (uint8*)cR[Idx])
341 Вызывает RHICmdList.UpdateTexture2D(cBtexture[Idx], 0, region_Ch, ChBufferWidth, (uint8*)cB[Idx])
342 Если (hasAPlane && Alpha[Idx])
344   Вызывает RHICmdList.UpdateTexture2D(Atexture[Idx], 0, region_YAH, YABufferWidth, (uint8*)Alpha[Idx])
346 Если (hasHPlane && HDR[Idx])
348   Вызывает RHICmdList.UpdateTexture2D(Htexture[Idx], 0, region_YAH, YABufferWidth, (uint8*)HDR[Idx])
351 Вызывает RHICmdList.Transition(FRHITransitionInfo(consts->RenderTargets[0].GetTexture()->GetRHI()->GetTexture2D(), ERHIAccess::Unknown, ERHIAccess::RTV))
352 Объявляет — FRHIRenderPassInfo RPInfo(consts->RenderTargets[0].GetTexture()->GetRHI()->GetTexture2D(), MakeRenderTargetActions(RenderTargetLoadAction, ERenderTargetStoreAction::EStore));
353 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("BinkPass"))
355 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
356 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
358 Если ((!hasAPlane && alpha >= 0.999f) || draw_type == 2)
360   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
362 Иначе
362   Если (draw_type == 1)
364     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_Zero>::GetRHI()
366   Иначе
368     Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_One, BF_Zero>::GetRHI()
371 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None, ERasterizerDepthClipMode::DepthClip, false>::GetRHI()
372 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
374 Объявляет — FVertexDeclarationElementList Elements;
375 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
376 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение DrawVS.GetVertexShader()
377 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
379 Если (hasHPlane)
381   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение DrawICtCpPS.GetPixelShader()
382   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
383   Вызывает SetShaderParameters(RHICmdList, DrawICtCpPS, DrawICtCpPS.GetPixelShader(), *ictcp_params)
385 Иначе
387   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение DrawYCbCrPS.GetPixelShader()
388   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
389   Вызывает SetShaderParameters(RHICmdList, DrawYCbCrPS, DrawYCbCrPS.GetPixelShader(), *ycbcr_params)
392 Вызывает SetShaderParameters(RHICmdList, DrawVS, DrawVS.GetVertexShader(), *vert_params)
393 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
394 Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-432291"></a>

## FBinkTextures::SetDrawPosition

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 400 · function

```
void FBinkTextures::SetDrawPosition(float x0,float y0,float x1,float y1)
```

AST · строки 400–405

```
402 Записывает в Ax значение x0
402 Записывает в Ay значение y0
403 Записывает в Bx значение x1
403 Записывает в By значение y0
404 Записывает в Cx значение x0
404 Записывает в Cy значение y1
```

<a id="sym-432292"></a>

## FBinkTextures::SetDrawCorners

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 407 · function

```
void FBinkTextures::SetDrawCorners(float InAx,float InAy,float InBx,float InBy,float InCx,float InCy)
```

AST · строки 407–412

```
409 Записывает в Ax значение InAx
409 Записывает в Ay значение InAy
410 Записывает в Bx значение InBx
410 Записывает в By значение InBy
411 Записывает в Cx значение InCx
411 Записывает в Cy значение InCy
```

<a id="sym-432293"></a>

## FBinkTextures::SetSourceRect

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 414 · function

```
void FBinkTextures::SetSourceRect(float InU0,float InV0,float InU1,float InV1)
```

AST · строки 414–418

```
416 Записывает в u0 значение InU0
416 Записывает в v0 значение InV0
417 Записывает в u1 значение InU1
417 Записывает в v1 значение InV1
```

<a id="sym-432294"></a>

## FBinkTextures::SetAlphaSettings

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 420 · function

```
void FBinkTextures::SetAlphaSettings(float InAlpha,int32 InDrawFlags)
```

AST · строки 420–425

```
422 Записывает в alpha значение InAlpha
423 Записывает в draw_type значение InDrawFlags & 0x0FFFFFFF
424 Записывает в draw_flags значение InDrawFlags & 0xF0000000
```

<a id="sym-432295"></a>

## FBinkTextures::SetHDRSettings

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 427 · function

```
void FBinkTextures::SetHDRSettings(int32 InTonemap,float InExposure,int32 InOutNits)
```

AST · строки 427–432

```
429 Записывает в tonemap значение InTonemap
430 Записывает в exposure значение InExposure
431 Записывает в out_luma значение ((F32)InOutNits) / 80.f
```

<a id="sym-432296"></a>

## FBinkTextures::SetRenderTarget

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Private/binktexturesRHI.cpp, строка 434 · function

```
void FBinkTextures::SetRenderTarget(FRHITexture * rt,ERenderTargetLoadAction load_action)
```

AST · строки 434–438

```
436 Записывает в RenderTarget значение rt
437 Записывает в RenderTargetLoadAction значение load_action
```

<a id="sym-432297"></a>

## UBinkFunctionLibrary::Bink_DrawOverlays

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkFunctionLibrary.h, строка 16 · prototype

```
void UBinkFunctionLibrary::Bink_DrawOverlays()
```

[Разбор связанной реализации](symbols-0433.md#sym-432211)

<a id="sym-432298"></a>

## UBinkFunctionLibrary::BinkLoadingMovie_GetDuration

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkFunctionLibrary.h, строка 19 · prototype

```
FTimespan UBinkFunctionLibrary::BinkLoadingMovie_GetDuration()
```

[Разбор связанной реализации](symbols-0433.md#sym-432214)

<a id="sym-432299"></a>

## UBinkFunctionLibrary::BinkLoadingMovie_GetTime

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkFunctionLibrary.h, строка 22 · prototype

```
FTimespan UBinkFunctionLibrary::BinkLoadingMovie_GetTime()
```

[Разбор связанной реализации](symbols-0433.md#sym-432215)

<a id="sym-432300"></a>

## BinkUE4CookOnTheFlyPath

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 16 · prototype

```
FString BinkUE4CookOnTheFlyPath(FString path,const TCHAR * filename)
```

[Разбор связанной реализации](symbols-0433.md#sym-432223)

<a id="sym-432301"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 91 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnBinkMediaPlayerMediaClosed)
```

Явное объявление · строки 91–91

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBinkMediaPlayerMediaClosed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-432302"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 94 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnBinkMediaPlayerMediaOpened,FString,OpenedUrl)
```

Явное объявление · строки 94–94

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBinkMediaPlayerMediaOpened,FString,OpenedUrl). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-432303"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 97 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnBinkMediaPlayerMediaReachedEnd)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBinkMediaPlayerMediaReachedEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-432304"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 100 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnBinkMediaPlayerMediaEvent)
```

Явное объявление · строки 100–100

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBinkMediaPlayerMediaEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-432305"></a>

## UBinkMediaPlayer::CanPause

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 122 · prototype

```
bool UBinkMediaPlayer::CanPause() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432146)

Комментарий исходника

```
Checks whether media playback can be paused right now.

Playback can be paused if the media supports pausing and if it is currently playing.

@return true if pausing playback can be paused, false otherwise.
@see CanPlay, Pause
```

<a id="sym-432306"></a>

## UBinkMediaPlayer::CanPlay

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 131 · prototype

```
bool UBinkMediaPlayer::CanPlay() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432147)

Комментарий исходника

```
Checks whether media playback can be started right now.

@return true if playback can be started, false otherwise.
@see CanPause, Play
```

<a id="sym-432307"></a>

## UBinkMediaPlayer::GetDuration

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 140 · prototype

```
FTimespan UBinkMediaPlayer::GetDuration() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432158)

Комментарий исходника

```
Gets the media's duration.

@return A time span representing the duration.
@see GetTime, Seek
```

<a id="sym-432308"></a>

## UBinkMediaPlayer::GetRate

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 149 · prototype

```
float UBinkMediaPlayer::GetRate() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432159)

Комментарий исходника

```
Gets the media's current playback rate.

@return The playback rate.
@see SetRate, SupportsRate
```

<a id="sym-432309"></a>

## UBinkMediaPlayer::GetTime

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 158 · prototype

```
FTimespan UBinkMediaPlayer::GetTime() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432160)

Комментарий исходника

```
Gets the media's current playback time.

@return Playback time.
@see GetDuration, Seek
```

<a id="sym-432310"></a>

## UBinkMediaPlayer::GetUrl

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 167 · prototype

```
const FString & UBinkMediaPlayer::GetUrl() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432149)

Комментарий исходника

```
Gets the URL of the currently loaded media, if any.

@return Media URL, or empty string if no media was loaded.
@see OpenUrl
```

<a id="sym-432311"></a>

## UBinkMediaPlayer::IsLooping

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 176 · prototype

```
bool UBinkMediaPlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432161)

Комментарий исходника

```
Checks whether playback is looping.

@return true if looping, false otherwise.
@see SetLooping
```

<a id="sym-432312"></a>

## UBinkMediaPlayer::IsPaused

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 185 · prototype

```
bool UBinkMediaPlayer::IsPaused() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432162)

Комментарий исходника

```
Checks whether playback is currently paused.

@return true if playback is paused, false otherwise.
@see CanPause, IsPlaying, IsStopped, Pause
```

<a id="sym-432313"></a>

## UBinkMediaPlayer::IsPlaying

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 194 · prototype

```
bool UBinkMediaPlayer::IsPlaying() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432163)

Комментарий исходника

```
Checks whether playback has started.

@return true if playback has started, false otherwise.
@see CanPlay, IsPaused, IsStopped, Play
```

<a id="sym-432314"></a>

## UBinkMediaPlayer::IsStopped

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 203 · prototype

```
bool UBinkMediaPlayer::IsStopped() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432148)

Комментарий исходника

```
Checks whether playback has stopped.

@return true if playback has stopped, false otherwise.
@see IsPaused, IsPlaying, Stop
```

<a id="sym-432315"></a>

## UBinkMediaPlayer::IsGotoing

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 212 · prototype

```
bool UBinkMediaPlayer::IsGotoing() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432164)

Комментарий исходника

```
Checks whether playback is "GoTo'ing".

@return true if playback is gotoing, false otherwise.
@see IsPaused, IsPlaying, Stop
```

<a id="sym-432316"></a>

## UBinkMediaPlayer::OpenUrl

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 222 · prototype

```
bool UBinkMediaPlayer::OpenUrl(const FString & NewUrl)
```

[Разбор связанной реализации](symbols-0433.md#sym-432165)

Комментарий исходника

```
Opens the specified media URL.

@param NewUrl The URL to open.
@return true on success, false otherwise.
@see GetUrl
```

<a id="sym-432317"></a>

## UBinkMediaPlayer::CloseUrl

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 232 · prototype

```
void UBinkMediaPlayer::CloseUrl()
```

[Разбор связанной реализации](symbols-0433.md#sym-432166)

Комментарий исходника

```
Closes the specified media URL.

@param NewUrl The URL to open.
@return true on success, false otherwise.
@see GetUrl
```

<a id="sym-432318"></a>

## UBinkMediaPlayer::Pause

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 243 · prototype

```
bool UBinkMediaPlayer::Pause()
```

[Разбор связанной реализации](symbols-0433.md#sym-432150)

Комментарий исходника

```
Pauses media playback.

This is the same as setting the playback rate to 0.0.

@return true if playback is being paused, false otherwise.
@see CanPause, Play, Rewind, Seek, SetRate
```

<a id="sym-432319"></a>

## UBinkMediaPlayer::Play

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 254 · prototype

```
bool UBinkMediaPlayer::Play()
```

[Разбор связанной реализации](symbols-0433.md#sym-432151)

Комментарий исходника

```
Starts media playback.

This is the same as setting the playback rate to 1.0.

@return true if playback is starting, false otherwise.
@see CanPlay, Pause, Rewind, Seek, SetRate
```

<a id="sym-432320"></a>

## UBinkMediaPlayer::Rewind

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 265 · prototype

```
bool UBinkMediaPlayer::Rewind()
```

[Разбор связанной реализации](symbols-0433.md#sym-432152)

Комментарий исходника

```
Rewinds the media to the beginning.

This is the same as seeking to zero time.

@return true if rewinding, false otherwise.
@see GetTime, Pause, Play, Seek
```

<a id="sym-432321"></a>

## UBinkMediaPlayer::Seek

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 275 · prototype

```
bool UBinkMediaPlayer::Seek(const FTimespan & InTime)
```

[Разбор связанной реализации](symbols-0433.md#sym-432170)

Комментарий исходника

```
Seeks to the specified playback time.

@param InTime The playback time to set.
@return true on success, false otherwise.
@see GetTime, Rewind
```

<a id="sym-432322"></a>

## UBinkMediaPlayer::SetLooping

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 285 · prototype

```
bool UBinkMediaPlayer::SetLooping(bool InLooping)
```

[Разбор связанной реализации](symbols-0433.md#sym-432167)

Комментарий исходника

```
Enables or disables playback looping.

@param Looping Whether playback should be looped.
@return true on success, false otherwise.
@see IsLooping
```

<a id="sym-432323"></a>

## UBinkMediaPlayer::SetRate

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 295 · prototype

```
bool UBinkMediaPlayer::SetRate(float Rate)
```

[Разбор связанной реализации](symbols-0433.md#sym-432168)

Комментарий исходника

```
Changes the media's playback rate.

@param Rate The playback rate to set.
@return true on success, false otherwise.
@see GetRate, SupportsRate
```

<a id="sym-432324"></a>

## UBinkMediaPlayer::SetVolume

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 303 · prototype

```
void UBinkMediaPlayer::SetVolume(float Rate)
```

[Разбор связанной реализации](symbols-0433.md#sym-432169)

Комментарий исходника

```
Changes the media's volume

@param Rate The playback volume to set. 0 to 1
```

<a id="sym-432325"></a>

## UBinkMediaPlayer::Stop

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 312 · function

```
void UBinkMediaPlayer::Stop()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 312–312

```
312 Вызывает Close()
```

<a id="sym-432326"></a>

## UBinkMediaPlayer::SupportsRate

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 322 · prototype

```
bool UBinkMediaPlayer::SupportsRate(float Rate,bool Unthinned) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432153)

Комментарий исходника

```
Checks whether the specified playback rate is supported.

@param Rate The playback rate to check.
@param Unthinned Whether no frames should be dropped at the given rate.
@see SupportsScrubbing, SupportsSeeking
```

<a id="sym-432327"></a>

## UBinkMediaPlayer::SupportsScrubbing

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 331 · prototype

```
bool UBinkMediaPlayer::SupportsScrubbing() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432154)

Комментарий исходника

```
Checks whether the currently loaded media supports scrubbing.

@return true if scrubbing is supported, false otherwise.
@see SupportsRate, SupportsSeeking
```

<a id="sym-432328"></a>

## UBinkMediaPlayer::SupportsSeeking

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 340 · prototype

```
bool UBinkMediaPlayer::SupportsSeeking() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432155)

Комментарий исходника

```
Checks whether the currently loaded media can jump to a certain position.

@return true if seeking is supported, false otherwise.
@see SupportsRate, SupportsScrubbing
```

<a id="sym-432329"></a>

## UBinkMediaPlayer::IsInitialized

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 349 · function

```
bool UBinkMediaPlayer::IsInitialized() const
```

Возвращает результат IsReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–349

```
349 Возвращает IsReady()
```

<a id="sym-432330"></a>

## UBinkMediaPlayer::Draw

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 355 · prototype

```
void UBinkMediaPlayer::Draw(UTexture * texture,bool tonemap=false,int out_nits=10000,float alpha=1,bool srgb_decode=false,bool hdr=false)
```

[Разбор связанной реализации](symbols-0433.md#sym-432182)

Комментарий исходника

```
Draws this bink to the specified texture
```

<a id="sym-432331"></a>

## UBinkMediaPlayer::DECLARE_EVENT

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 358 · prototype

```
UBinkMediaPlayer::DECLARE_EVENT(UBinkMediaPlayer,FOnMediaChanged)
```

Явное объявление · строки 358–358

```
Объявляет событие. Аргументы объявления — (UBinkMediaPlayer,FOnMediaChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-432332"></a>

## UBinkMediaPlayer::BeginDestroy

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 384 · prototype

```
void UBinkMediaPlayer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0433.md#sym-432171)

<a id="sym-432333"></a>

## UBinkMediaPlayer::GetDesc

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 385 · prototype

```
FString UBinkMediaPlayer::GetDesc()
```

[Разбор связанной реализации](symbols-0433.md#sym-432156)

<a id="sym-432334"></a>

## UBinkMediaPlayer::PostLoad

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 386 · prototype

```
void UBinkMediaPlayer::PostLoad()
```

[Разбор связанной реализации](symbols-0433.md#sym-432172)

<a id="sym-432335"></a>

## UBinkMediaPlayer::PostEditChangeProperty

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 389 · prototype

```
void UBinkMediaPlayer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0433.md#sym-432173)

<a id="sym-432336"></a>

## UBinkMediaPlayer::InitializePlayer

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 393 · prototype

```
void UBinkMediaPlayer::InitializePlayer()
```

[Разбор связанной реализации](symbols-0433.md#sym-432177)

Комментарий исходника

```
Initializes the media player.
```

<a id="sym-432337"></a>

## UBinkMediaPlayer::HandleMediaPlayerMediaClosed

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 449 · prototype

```
void UBinkMediaPlayer::HandleMediaPlayerMediaClosed()
```

[Разбор связанной реализации](symbols-0433.md#sym-432178)

Комментарий исходника

```
Callback for when the media player has closed a media source.
```

<a id="sym-432338"></a>

## UBinkMediaPlayer::HandleMediaPlayerMediaOpened

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 452 · prototype

```
void UBinkMediaPlayer::HandleMediaPlayerMediaOpened(FString OpenedUrl)
```

[Разбор связанной реализации](symbols-0433.md#sym-432179)

Комментарий исходника

```
Callback for when the media player has opened a new media source.
```

<a id="sym-432339"></a>

## UBinkMediaPlayer::Tick

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 467 · prototype

```
void UBinkMediaPlayer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0433.md#sym-432180)

<a id="sym-432340"></a>

## UBinkMediaPlayer::IsTickableInEditor

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 468 · function

```
bool UBinkMediaPlayer::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 468–468

```
468 Возвращает true
```

<a id="sym-432341"></a>

## UBinkMediaPlayer::GetStatId

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 469 · function

```
TStatId UBinkMediaPlayer::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UBinkMediaPlayer, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 469–469

```
469 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UBinkMediaPlayer, STATGROUP_Tickables)
```

<a id="sym-432342"></a>

## UBinkMediaPlayer::IsTickable

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 470 · function

```
bool UBinkMediaPlayer::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 470–470

```
470 Возвращает true
```

<a id="sym-432343"></a>

## UBinkMediaPlayer::Open

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 472 · prototype

```
bool UBinkMediaPlayer::Open(const FString & Url)
```

[Разбор связанной реализации](symbols-0433.md#sym-432174)

<a id="sym-432344"></a>

## UBinkMediaPlayer::Close

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 473 · prototype

```
void UBinkMediaPlayer::Close()
```

[Разбор связанной реализации](symbols-0433.md#sym-432176)

<a id="sym-432345"></a>

## UBinkMediaPlayer::IsReady

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 474 · function

```
bool UBinkMediaPlayer::IsReady() const
```

Результат определяет оператор != для левого операнда bnk и правого операнда NULL.

AST · строки 474–474

```
474 Возвращает bnk != NULL
```

<a id="sym-432346"></a>

## UBinkMediaPlayer::UpdateTexture

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 475 · prototype

```
void UBinkMediaPlayer::UpdateTexture(const UTexture * tex,FRHICommandListImmediate & RHICmdList,FTextureRHIRef ref,void * nativePtr,int width,int height,bool isEditor,bool tonemap,int output_nits,float alpha,bool srgb_decode,bool is_hdr)
```

[Разбор связанной реализации](symbols-0433.md#sym-432181)

<a id="sym-432347"></a>

## UBinkMediaPlayer::GetDimensions

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 478 · prototype

```
FIntPoint UBinkMediaPlayer::GetDimensions() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432184)

<a id="sym-432348"></a>

## UBinkMediaPlayer::GetFrameRate

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaPlayer.h, строка 479 · prototype

```
float UBinkMediaPlayer::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432185)

<a id="sym-432349"></a>

## UBinkMediaTexture::~UBinkMediaTexture

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 34 · prototype

```
UBinkMediaTexture::~UBinkMediaTexture()
```

[Разбор связанной реализации](symbols-0433.md#sym-432187)

<a id="sym-432350"></a>

## UBinkMediaTexture::CreateResource

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 38 · prototype

```
FTextureResource * UBinkMediaTexture::CreateResource()
```

[Разбор связанной реализации](symbols-0433.md#sym-432198)

<a id="sym-432351"></a>

## UBinkMediaTexture::GetMaterialType

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 39 · function

```
EMaterialValueType UBinkMediaTexture::GetMaterialType() const
```

AST · строки 39–39

```
39 Возвращает MCT_Texture2D
```

<a id="sym-432352"></a>

## UBinkMediaTexture::GetSurfaceWidth

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 40 · function

```
float UBinkMediaTexture::GetSurfaceWidth() const
```

AST · строки 40–40

```
40 Возвращает CachedDimensions.X
```

<a id="sym-432353"></a>

## UBinkMediaTexture::GetSurfaceHeight

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 41 · function

```
float UBinkMediaTexture::GetSurfaceHeight() const
```

AST · строки 41–41

```
41 Возвращает CachedDimensions.Y
```

<a id="sym-432354"></a>

## UBinkMediaTexture::GetSurfaceDepth

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 42 · function

```
float UBinkMediaTexture::GetSurfaceDepth() const
```

AST · строки 42–42

```
42 Возвращает 0
```

<a id="sym-432355"></a>

## UBinkMediaTexture::GetSurfaceArraySize

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 43 · function

```
uint32 UBinkMediaTexture::GetSurfaceArraySize() const
```

AST · строки 43–43

```
43 Возвращает 0
```

<a id="sym-432356"></a>

## UBinkMediaTexture::GetTextureClass

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 44 · function

```
ETextureClass UBinkMediaTexture::GetTextureClass() const
```

AST · строки 44–44

```
44 Возвращает ETextureClass::Other2DNoSource
```

<a id="sym-432357"></a>

## UBinkMediaTexture::BeginDestroy

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 48 · prototype

```
void UBinkMediaTexture::BeginDestroy()
```

[Разбор связанной реализации](symbols-0433.md#sym-432190)

<a id="sym-432358"></a>

## UBinkMediaTexture::FinishDestroy

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 49 · prototype

```
void UBinkMediaTexture::FinishDestroy()
```

[Разбор связанной реализации](symbols-0433.md#sym-432191)

<a id="sym-432359"></a>

## UBinkMediaTexture::GetDesc

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 50 · prototype

```
FString UBinkMediaTexture::GetDesc()
```

[Разбор связанной реализации](symbols-0433.md#sym-432192)

<a id="sym-432360"></a>

## UBinkMediaTexture::IsReadyForFinishDestroy

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 51 · function

```
bool UBinkMediaTexture::IsReadyForFinishDestroy()
```

AST · строки 51–51

```
51 Возвращает (Super::IsReadyForFinishDestroy() && ReleasePlayerFence && ReleasePlayerFence->IsFenceComplete())
```

<a id="sym-432361"></a>

## UBinkMediaTexture::PostLoad

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 52 · prototype

```
void UBinkMediaTexture::PostLoad()
```

[Разбор связанной реализации](symbols-0433.md#sym-432193)

<a id="sym-432362"></a>

## UBinkMediaTexture::PreEditChange

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 55 · prototype

```
void UBinkMediaTexture::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0433.md#sym-432194)

<a id="sym-432363"></a>

## UBinkMediaTexture::PostEditChangeProperty

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 56 · prototype

```
void UBinkMediaTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0433.md#sym-432195)

<a id="sym-432364"></a>

## UBinkMediaTexture::SetMediaPlayer

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 65 · prototype

```
void UBinkMediaTexture::SetMediaPlayer(UBinkMediaPlayer * InMediaPlayer)
```

[Разбор связанной реализации](symbols-0433.md#sym-432188)

Комментарий исходника

```
Sets the media player asset to be used for this texture.

@param InMediaPlayer The asset to set.
```

<a id="sym-432365"></a>

## UBinkMediaTexture::Clear

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 71 · prototype

```
void UBinkMediaTexture::Clear()
```

[Разбор связанной реализации](symbols-0433.md#sym-432189)

Комментарий исходника

```
Clears this texture to transparent-black.
```

<a id="sym-432366"></a>

## UBinkMediaTexture::InitializeTrack

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 98 · prototype

```
void UBinkMediaTexture::InitializeTrack()
```

[Разбор связанной реализации](symbols-0433.md#sym-432196)

<a id="sym-432367"></a>

## UBinkMediaTexture::HandleMediaPlayerMediaChanged

Plugins/Media/BinkMedia/Source/BinkMediaPlayer/Public/BinkMediaTexture.h, строка 99 · prototype

```
void UBinkMediaTexture::HandleMediaPlayerMediaChanged()
```

[Разбор связанной реализации](symbols-0433.md#sym-432197)

<a id="sym-432368"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.cpp, строка 23 · prototype

```
DECLARE_DELEGATE_OneParam(FBinkOnPathPicked,const FString &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FBinkOnPathPicked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-432369"></a>

## SBinkFilePathPicker::SLATE_BEGIN_ARGS

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.cpp, строка 27 · function

```
SBinkFilePathPicker::SLATE_BEGIN_ARGS(SBinkFilePathPicker)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-432370"></a>

## SBinkFilePathPicker::SLATE_EVENT

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.cpp, строка 28 · function

```
SBinkFilePathPicker::SLATE_EVENT(FBinkOnPathPicked,OnPathPicked)
```

Границы Ctags · строки 28–56

```
32 Записывает в OnPathPicked значение InArgs._OnPathPicked
34 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .ToolTipText( LOCTEXT( "FileButtonToolTipText", "Choose a file from this computer") ) .OnClicked( FOnClicked::CreateSP(this, &SBinkFilePathPicker::OnPickFile) ) .ContentPadding( 2.0f ) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) [ SNew( SImage ) .Image( FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ]
```

<a id="sym-432371"></a>

## SBinkFilePathPicker::OnPickFile

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.cpp, строка 60 · function

```
FReply SBinkFilePathPicker::OnPickFile()
```

AST · строки 60–85

```
62 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
63 Если ( DesktopPlatform )
65   Объявляет — const FString DefaultPath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN);
67   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
68   Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
69   Объявляет — FString Filter = TEXT("Bink 2 files (*.bk2)|*.bk2");
71   Объявляет — TArray<FString> OutFiles;
73   Если (DesktopPlatform->OpenFileDialog(ParentWindowHandle, LOCTEXT("PropertyEditorTitle", "File picker...").ToString(), DefaultPath, TEXT(""), Filter, EFileDialogFlags::None, OutFiles))
75     Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_OPEN, FPaths::GetPath(OutFiles[0]))
77     Если (OnPathPicked.IsBound())
79       Вызывает OnPathPicked.Execute(OutFiles[0])
84 Возвращает FReply::Handled()
```

<a id="sym-432372"></a>

## FBinkMediaPlayerCustomization::CustomizeDetails

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.cpp, строка 93 · function

```
void FBinkMediaPlayerCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 93–192

```
95 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedMediaPlayers)
98 Объявляет — IDetailCategoryBuilder& SourceCategory = DetailBuilder.EditCategory("Source");
101 Записывает в UrlProperty значение DetailBuilder.GetProperty("URL")
103 Объявляет — IDetailPropertyRow& UrlRow = SourceCategory.AddProperty(UrlProperty);
105 Вызывает UrlRow.DisplayName(LOCTEXT("URLLabel", "URL"))
106 Операция — UrlRow.CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("FileOrUrlPropertyName", "File or URL")) .ToolTipText(UrlProperty->GetToolTipText()) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Icons.Warning")) .ToolTipText(LOCTEXT("InvalidUrlPathWarning", "The current URL points to a file that does not exist or is not located inside the /Content/Movies/ directory.")) .Visibility(this, &FBinkMediaPlayerCustomization::HandleUrlWarningIconVisibility) ] ] .ValueContent() .MaxDesiredWidth(0.0f) .MinDesiredWidth(125.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SEditableText) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text_Lambda([=, this]() { FText UrlValueText; UrlProperty->GetValueAsDisplayText(UrlValueText); return UrlValueText; }) .OnTextCommitted_Lambda([this](const FText& Val, ETextCommit::Type TextCommitType) { if (TextCommitType != ETextCommit::OnEnter) return; FString NewPathStr = Val.ToString(); HandleUrlPickerPathPicked(NewPathStr); }) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SBinkFilePathPicker) .OnPathPicked(this, &FBinkMediaPlayerCustomization::HandleUrlPickerPathPicked) ] ]
173 Объявляет — IDetailCategoryBuilder& InformationCategory = DetailBuilder.EditCategory("Information", FText::GetEmpty(), ECategoryPriority::Uncommon);
176 Операция — InformationCategory.AddCustomRow(LOCTEXT("Duration", "Duration")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("Duration", "Duration")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] .ValueContent() .MaxDesiredWidth(0.0f) [ SNew(STextBlock) .Text(this, &FBinkMediaPlayerCustomization::HandleDurationTextBlockText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .ToolTipText(LOCTEXT("DurationToolTip", "The total duration of this media, i.e. how long it plays")) ]
```

<a id="sym-432373"></a>

## FBinkMediaPlayerCustomization::CustomizeDetails::__anon1d89d5240102

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.cpp, строка 145 · function

```
FBinkMediaPlayerCustomization::CustomizeDetails::__anon1d89d5240102()
```

Лямбда AST · строки 145–149

```
144 Захват лямбды — [=, this]
146 Объявляет — FText UrlValueText;
147 Вызывает UrlProperty->GetValueAsDisplayText(UrlValueText)
148 Возвращает UrlValueText
```

<a id="sym-432374"></a>

## FBinkMediaPlayerCustomization::CustomizeDetails::__anon1d89d5240202

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.cpp, строка 151 · function

```
FBinkMediaPlayerCustomization::CustomizeDetails::__anon1d89d5240202(const FText& Val, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 151–157

```
150 Захват лямбды — [this]
152 Если (TextCommitType != ETextCommit::OnEnter)
153   Завершает вызов без значения
155 Объявляет — FString NewPathStr = Val.ToString();
156 Вызывает HandleUrlPickerPathPicked(NewPathStr)
```

<a id="sym-432375"></a>

## FBinkMediaPlayerCustomization::HandleDurationTextBlockText

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.cpp, строка 198 · function

```
FText FBinkMediaPlayerCustomization::HandleDurationTextBlockText() const
```

AST · строки 198–226

```
200 Объявляет — TOptional<FTimespan> Duration;
203 Перебор — for (auto MediaPlayerObject : CustomizedMediaPlayers)
205   Если (MediaPlayerObject.IsValid())
207     Объявляет — FTimespan OtherDuration = Cast<UBinkMediaPlayer>(MediaPlayerObject.Get())->GetDuration();
209     Если (!Duration.IsSet())
211       Записывает в Duration значение OtherDuration
213     Иначе
213       Если (OtherDuration != Duration.GetValue())
215         Возвращает FText::GetEmpty()
220 Если (!Duration.IsSet())
222   Возвращает FText::GetEmpty()
225 Возвращает FText::AsTimespan(Duration.GetValue())
```

<a id="sym-432376"></a>

## FBinkMediaPlayerCustomization::HandleUrlPickerPathPicked

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.cpp, строка 228 · function

```
void FBinkMediaPlayerCustomization::HandleUrlPickerPathPicked(const FString & PickedPath)
```

AST · строки 228–247

```
230 Если (PickedPath.IsEmpty() || PickedPath.StartsWith(TEXT("./")) || PickedPath.Contains(TEXT("://")))
232   Вызывает UrlProperty->SetValue(PickedPath)
234 Иначе
236   Объявляет — FString FullUrl = FPaths::ConvertRelativePathToFull(PickedPath);
237   Объявляет — const FString FullGameContentDir = FPaths::ConvertRelativePathToFull( BINKCONTENTPATH );
239   Если (FullUrl.StartsWith(FullGameContentDir))
241     Вызывает FPaths::MakePathRelativeTo(FullUrl, *FullGameContentDir)
242     Записывает в FullUrl значение FString(TEXT("./")) + FullUrl
245   Вызывает UrlProperty->SetValue(FullUrl)
```

<a id="sym-432377"></a>

## FBinkMediaPlayerCustomization::HandleUrlWarningIconVisibility

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.cpp, строка 250 · function

```
EVisibility FBinkMediaPlayerCustomization::HandleUrlWarningIconVisibility() const
```

AST · строки 250–275

```
252 Объявляет — FString Url;
254 Если ((UrlProperty->GetValue(Url) != FPropertyAccess::Success) || Url.IsEmpty() || Url.Contains(TEXT("://")))
256   Возвращает EVisibility::Hidden
259 Объявляет — const FString FullMoviesPath = FPaths::ConvertRelativePathToFull( BINKMOVIEPATH );
260 Объявляет — const FString FullUrl = FPaths::ConvertRelativePathToFull(FPaths::IsRelative(Url) ? BINKCONTENTPATH / Url : Url);
262 Если (FullUrl.StartsWith(FullMoviesPath))
264   Если (FPaths::FileExists(FullUrl))
266     Возвращает EVisibility::Hidden
270   Возвращает EVisibility::Visible
274 Возвращает EVisibility::Visible
```

<a id="sym-432378"></a>

## FBinkMediaPlayerCustomization::CustomizeDetails

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.h, строка 15 · prototype

```
void FBinkMediaPlayerCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0433.md#sym-432372)

<a id="sym-432379"></a>

## FBinkMediaPlayerCustomization::MakeInstance

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.h, строка 17 · function

```
TSharedRef<IDetailCustomization> FBinkMediaPlayerCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShareable(new FBinkMediaPlayerCustomization())
```

<a id="sym-432380"></a>

## FBinkMediaPlayerCustomization::HandleDurationTextBlockText

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.h, строка 22 · prototype

```
FText FBinkMediaPlayerCustomization::HandleDurationTextBlockText() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432375)

<a id="sym-432381"></a>

## FBinkMediaPlayerCustomization::HandleUrlPickerFilePath

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.h, строка 23 · function

```
FString FBinkMediaPlayerCustomization::HandleUrlPickerFilePath() const
```

AST · строки 23–28

```
25 Объявляет — FString Url;
26 Вызывает UrlProperty->GetValue(Url)
27 Возвращает Url
```

<a id="sym-432382"></a>

## FBinkMediaPlayerCustomization::HandleUrlPickerFileTypeFilter

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.h, строка 29 · function

```
FString FBinkMediaPlayerCustomization::HandleUrlPickerFileTypeFilter() const
```

AST · строки 29–32

```
31 Возвращает TEXT("Bink 2 files (*.bk2)|*.bk2")
```

<a id="sym-432383"></a>

## FBinkMediaPlayerCustomization::HandleUrlPickerPathPicked

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.h, строка 33 · prototype

```
void FBinkMediaPlayerCustomization::HandleUrlPickerPathPicked(const FString & PickedPath)
```

[Разбор связанной реализации](symbols-0433.md#sym-432376)

<a id="sym-432384"></a>

## FBinkMediaPlayerCustomization::HandleUrlWarningIconVisibility

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerCustomization.h, строка 34 · prototype

```
EVisibility FBinkMediaPlayerCustomization::HandleUrlWarningIconVisibility() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432377)

<a id="sym-432385"></a>

## FBinkMediaPlayerEditorStyle::FBinkMediaPlayerEditorStyle

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 29 · function

```
FBinkMediaPlayerEditorStyle::FBinkMediaPlayerEditorStyle()
```

AST · строки 29–46

```
29 Инициализирует — : FSlateStyleSet("BinkMediaPlayerEditorStyle")
31 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Media/MediaPlayerEditor/Content"))
34 Объявляет — FVector2D Icon20x20(20, 20);
35 Объявляет — FVector2D Icon40x40(40, 40);
36 Вызывает Set("BinkMediaPlayerEditor.PauseMedia", new IMAGE_BRUSH("icon_pause_40x", Icon40x40))
37 Вызывает Set("BinkMediaPlayerEditor.PauseMedia.Small", new IMAGE_BRUSH("icon_pause_40x", Icon20x20))
38 Вызывает Set("BinkMediaPlayerEditor.PlayMedia", new IMAGE_BRUSH("icon_play_40x", Icon40x40))
39 Вызывает Set("BinkMediaPlayerEditor.PlayMedia.Small", new IMAGE_BRUSH("icon_play_40x", Icon20x20))
40 Вызывает Set("BinkMediaPlayerEditor.RewindMedia", new IMAGE_BRUSH("icon_rewind_40x", Icon40x40))
41 Вызывает Set("BinkMediaPlayerEditor.RewindMedia.Small", new IMAGE_BRUSH("icon_rewind_40x", Icon20x20))
42 Вызывает Set("BinkMediaPlayerEditor.StopMedia", new IMAGE_BRUSH("icon_stop_40x", Icon40x40))
43 Вызывает Set("BinkMediaPlayerEditor.StopMedia.Small", new IMAGE_BRUSH("icon_stop_40x", Icon20x20))
45 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-432386"></a>

## FBinkMediaPlayerEditorStyle::~FBinkMediaPlayerEditorStyle

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 48 · function

```
FBinkMediaPlayerEditorStyle::~FBinkMediaPlayerEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-432387"></a>

## FBinkMediaTextureActions::GetActions

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 56 · function

```
void FBinkMediaTextureActions::GetActions(const TArray<UObject * > & InObjects,FMenuBuilder & MenuBuilder)
```

AST · строки 56–71

```
58 Вызывает FAssetTypeActions_Base::GetActions(InObjects, MenuBuilder)
60 Объявляет — auto Textures = GetTypedWeakObjectPtrs<UTexture>(InObjects);
62 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MediaTexture_CreateMaterial", "Create Material"), LOCTEXT("MediaTexture_CreateMaterialTooltip", "Creates a new material using this texture."), FSlateIcon( FAppStyle::GetAppStyleSetName(), "ClassIcon.Material" ), FUIAction( FExecuteAction::CreateSP(this, &FBinkMediaTextureActions::ExecuteCreateMaterial, Textures), FCanExecuteAction() ) )
```

<a id="sym-432388"></a>

## FBinkMediaTextureActions::OpenAssetEditor

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 73 · function

```
void FBinkMediaTextureActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

AST · строки 73–86

```
75 Объявляет — EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
77 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
79   Объявляет — auto Texture = Cast<UTexture>(*ObjIt);
80   Если (Texture)
82     Объявляет — ITextureEditorModule* TextureEditorModule = &FModuleManager::LoadModuleChecked<ITextureEditorModule>("TextureEditor");
83     Вызывает TextureEditorModule->CreateTextureEditor(Mode, EditWithinLevelEditor, Texture)
```

<a id="sym-432389"></a>

## FBinkMediaTextureActions::ExecuteCreateMaterial

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 88 · function

```
void FBinkMediaTextureActions::ExecuteCreateMaterial(TArray<TWeakObjectPtr<UTexture>> Objects)
```

AST · строки 88–140

```
90 Объявляет — IContentBrowserSingleton& ContentBrowserSingleton = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
91 Объявляет — const FString DefaultSuffix = TEXT("_Mat");
93 Если (Objects.Num() == 1)
95   Объявляет — auto Object = Objects[0].Get();
96   Если (Object)
99     Объявляет — FString Name;
100     Объявляет — FString PackagePath;
101     Вызывает CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackagePath, Name)
104     Объявляет — UMaterialFactoryNew* Factory = NewObject<UMaterialFactoryNew>();
105     Записывает в Factory->InitialTexture значение Object
107     Вызывает ContentBrowserSingleton.CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackagePath), UMaterial::StaticClass(), Factory)
110 Иначе
112   Объявляет — TArray<UObject*> ObjectsToSync;
114   Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
116     Объявляет — auto Object = (*ObjIt).Get();
117     Если (Object != nullptr)
119       Объявляет — FString Name;
120       Объявляет — FString PackageName;
121       Вызывает CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
124       Объявляет — UMaterialFactoryNew* Factory = NewObject<UMaterialFactoryNew>();
125       Записывает в Factory->InitialTexture значение Object
127       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
128       Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), UMaterial::StaticClass(), Factory);
129       Если (NewAsset)
131         Вызывает ObjectsToSync.Add(NewAsset)
135   Если (ObjectsToSync.Num() > 0)
137     Вызывает ContentBrowserSingleton.SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-432390"></a>

## FBinkMediaTextureActions::CanFilter

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 142 · function

```
bool FBinkMediaTextureActions::CanFilter()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–145

```
144 Возвращает true
```

<a id="sym-432391"></a>

## FBinkMediaTextureActions::GetCategories

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 146 · function

```
uint32 FBinkMediaTextureActions::GetCategories()
```

AST · строки 146–149

```
148 Возвращает EAssetTypeCategories::Materials | EAssetTypeCategories::Textures
```

<a id="sym-432392"></a>

## FBinkMediaTextureActions::GetName

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 150 · function

```
FText FBinkMediaTextureActions::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MediaTexture", "Media Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MediaTexture", "Media Texture")
```

<a id="sym-432393"></a>

## FBinkMediaTextureActions::GetSupportedClass

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 154 · function

```
UClass * FBinkMediaTextureActions::GetSupportedClass() const
```

Возвращает результат UBinkMediaTexture::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает UBinkMediaTexture::StaticClass()
```

<a id="sym-432394"></a>

## FBinkMediaTextureActions::GetTypeColor

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 158 · function

```
FColor FBinkMediaTextureActions::GetTypeColor() const
```

AST · строки 158–161

```
160 Возвращает FColor::Red
```

<a id="sym-432395"></a>

## FBinkMediaPlayerActions::FBinkMediaPlayerActions

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 166 · function

```
FBinkMediaPlayerActions::FBinkMediaPlayerActions(const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 166–168

```
166 Инициализирует — : Style(InStyle)
167 Пустое тело функции.
```

<a id="sym-432396"></a>

## FBinkMediaPlayerActions::GetActions

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 170 · function

```
void FBinkMediaPlayerActions::GetActions(const TArray<UObject * > & InObjects,FMenuBuilder & MenuBuilder)
```

AST · строки 170–209

```
172 Вызывает FAssetTypeActions_Base::GetActions(InObjects, MenuBuilder)
174 Объявляет — auto MediaPlayers = GetTypedWeakObjectPtrs<UBinkMediaPlayer>(InObjects);
176 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MediaPlayer_PlayMovie", "Play Movie"), LOCTEXT("MediaPlayer_PlayMovieToolTip", "Starts playback of the media."), FSlateIcon( FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Play" ), FUIAction( FExecuteAction::CreateSP(this, &FBinkMediaPlayerActions::HandlePlayMovieActionExecute, MediaPlayers), FCanExecuteAction() ) )
186 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MediaPlayer_PauseMovie", "Pause Movie"), LOCTEXT("MediaPlayer_PauseMovieToolTip", "Pauses playback of the media."), FSlateIcon( FAppStyle::GetAppStyleSetName(), "MediaAsset.AssetActions.Pause" ), FUIAction( FExecuteAction::CreateSP(this, &FBinkMediaPlayerActions::HandlePauseMovieActionExecute, MediaPlayers), FCanExecuteAction() ) )
196 Вызывает MenuBuilder.AddMenuSeparator()
198 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MediaPlayer_CreateMediaTexture", "Create Media Texture"), LOCTEXT("MediaPlayer_CreateMediaTextureTooltip", "Creates a new MediaTexture using this BinkMediaPlayer asset."), FSlateIcon( FAppStyle::GetAppStyleSetName(), "ClassIcon.MediaTexture" ), FUIAction( FExecuteAction::CreateSP(this, &FBinkMediaPlayerActions::ExecuteCreateMediaTexture, MediaPlayers), FCanExecuteAction() ) )
208 Вызывает FAssetTypeActions_Base::GetActions(InObjects, MenuBuilder)
```

<a id="sym-432397"></a>

## FBinkMediaPlayerActions::OpenAssetEditor

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 211 · function

```
void FBinkMediaPlayerActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

AST · строки 211–224

```
213 Объявляет — EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
215 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
217   Объявляет — auto MediaPlayer = Cast<UBinkMediaPlayer>(*ObjIt);
218   Если (MediaPlayer)
220     Объявляет — TSharedRef<FBinkMediaPlayerEditorToolkit> EditorToolkit = MakeShareable(new FBinkMediaPlayerEditorToolkit(Style));
221     Вызывает EditorToolkit->Initialize(MediaPlayer, Mode, EditWithinLevelEditor)
```

<a id="sym-432398"></a>

## FBinkMediaPlayerActions::ExecuteCreateMediaTexture

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 226 · function

```
void FBinkMediaPlayerActions::ExecuteCreateMediaTexture(TArray<TWeakObjectPtr<UBinkMediaPlayer>> Objects)
```

AST · строки 226–278

```
228 Объявляет — IContentBrowserSingleton& ContentBrowserSingleton = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
229 Объявляет — const FString DefaultSuffix = TEXT("_Tex");
231 Если (Objects.Num() == 1)
233   Объявляет — auto Object = Objects[0].Get();
234   Если (Object)
237     Объявляет — FString Name;
238     Объявляет — FString PackagePath;
239     Вызывает CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackagePath, Name)
242     Объявляет — UBinkMediaTextureFactoryNew* Factory = NewObject<UBinkMediaTextureFactoryNew>();
243     Записывает в Factory->InitialMediaPlayer значение Object
245     Вызывает ContentBrowserSingleton.CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackagePath), UBinkMediaTexture::StaticClass(), Factory)
248 Иначе
250   Объявляет — TArray<UObject*> ObjectsToSync;
251   Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
253     Объявляет — auto Object = (*ObjIt).Get();
254     Если (Object)
256       Объявляет — FString Name;
257       Объявляет — FString PackageName;
258       Вызывает CreateUniqueAssetName(Object->GetOutermost()->GetName(), DefaultSuffix, PackageName, Name)
261       Объявляет — UBinkMediaTextureFactoryNew* Factory = NewObject<UBinkMediaTextureFactoryNew>();
262       Записывает в Factory->InitialMediaPlayer значение Object
264       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
265       Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), UBinkMediaTexture::StaticClass(), Factory);
266       Если (NewAsset)
268         Вызывает ObjectsToSync.Add(NewAsset)
273   Если (ObjectsToSync.Num() > 0)
275     Вызывает ContentBrowserSingleton.SyncBrowserToAssets(ObjectsToSync)
```

<a id="sym-432399"></a>

## FBinkMediaPlayerActions::HandlePauseMovieActionExecute

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 280 · function

```
void FBinkMediaPlayerActions::HandlePauseMovieActionExecute(TArray<TWeakObjectPtr<UBinkMediaPlayer>> Objects)
```

AST · строки 280–289

```
282 Перебор — for (auto MediaPlayer : Objects)
284   Если (MediaPlayer.IsValid())
286     Вызывает MediaPlayer->Pause()
```

<a id="sym-432400"></a>

## FBinkMediaPlayerActions::HandlePlayMovieActionExecute

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 291 · function

```
void FBinkMediaPlayerActions::HandlePlayMovieActionExecute(TArray<TWeakObjectPtr<UBinkMediaPlayer>> Objects)
```

AST · строки 291–300

```
293 Перебор — for (auto MediaPlayer : Objects)
295   Если (MediaPlayer.IsValid())
297     Вызывает MediaPlayer->Play()
```

<a id="sym-432401"></a>

## FBinkMediaPlayerActions::CanFilter

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 302 · function

```
bool FBinkMediaPlayerActions::CanFilter()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 302–302

```
302 Возвращает true
```

<a id="sym-432402"></a>

## FBinkMediaPlayerActions::GetCategories

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 303 · function

```
uint32 FBinkMediaPlayerActions::GetCategories()
```

AST · строки 303–303

```
303 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-432403"></a>

## FBinkMediaPlayerActions::GetName

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 304 · function

```
FText FBinkMediaPlayerActions::GetName() const
```

AST · строки 304–304

```
304 Возвращает FText::FromString(TEXT("Bink Media Player"))
```

<a id="sym-432404"></a>

## FBinkMediaPlayerActions::GetSupportedClass

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 305 · function

```
UClass * FBinkMediaPlayerActions::GetSupportedClass() const
```

Возвращает результат UBinkMediaPlayer::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает UBinkMediaPlayer::StaticClass()
```

<a id="sym-432405"></a>

## FBinkMediaPlayerActions::GetTypeColor

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 306 · function

```
FColor FBinkMediaPlayerActions::GetTypeColor() const
```

AST · строки 306–306

```
306 Возвращает FColor::Red
```

<a id="sym-432406"></a>

## FBinkMediaPlayerEditorModule::StartupModule

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 314 · function

```
void FBinkMediaPlayerEditorModule::StartupModule()
```

AST · строки 314–339

```
316 Записывает в Style значение MakeShareable(new FBinkMediaPlayerEditorStyle())
318 Вызывает FBinkMediaPlayerEditorCommands::Register()
320 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
322 Объявляет — auto reg = [&](TSharedRef<IAssetTypeActions> Action) { AssetTools.RegisterAssetTypeActions(Action); RegisteredAssetTypeActions.Add(Action); };
327 Вызывает reg(MakeShareable(new FBinkMediaPlayerActions(Style.ToSharedRef())))
328 Вызывает reg(MakeShareable(new FBinkMediaTextureActions))
330 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
331 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
333 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UBinkMediaTexture::StaticClass(), UTextureThumbnailRenderer::StaticClass())
335 Объявляет — static FName PropertyEditor("PropertyEditor");
336 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(PropertyEditor);
337 Вызывает PropertyModule.RegisterCustomClassLayout("BinkMediaPlayer", FOnGetDetailCustomizationInstance::CreateStatic(&FBinkMediaPlayerCustomization::MakeInstance))
338 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-432407"></a>

## FBinkMediaPlayerEditorModule::StartupModule::__anonbce8aa980102

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 323 · function

```
FBinkMediaPlayerEditorModule::StartupModule::__anonbce8aa980102(TSharedRef<IAssetTypeActions> Action)
```

Лямбда AST · строки 323–326

```
322 Захват лямбды — [&]
324 Вызывает AssetTools.RegisterAssetTypeActions(Action)
325 Вызывает RegisteredAssetTypeActions.Add(Action)
```

<a id="sym-432408"></a>

## FBinkMediaPlayerEditorModule::ShutdownModule

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 341 · function

```
void FBinkMediaPlayerEditorModule::ShutdownModule()
```

AST · строки 341–369

```
343 Объявляет — FAssetToolsModule* AssetToolsModule = FModuleManager::GetModulePtr<FAssetToolsModule>("AssetTools");
344 Если (AssetToolsModule)
346   Объявляет — IAssetTools& AssetTools = AssetToolsModule->Get();
347   Перебор — for (auto Action : RegisteredAssetTypeActions)
349     Вызывает AssetTools.UnregisterAssetTypeActions(Action)
353 Вызывает MenuExtensibilityManager.Reset()
354 Вызывает ToolBarExtensibilityManager.Reset()
356 Если (UObjectInitialized())
358   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UBinkMediaTexture::StaticClass())
361 Объявляет — static FName PropertyEditor("PropertyEditor");
362 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
363 Если (ModuleManager.IsModuleLoaded(PropertyEditor))
365   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
366   Вызывает PropertyModule.UnregisterCustomClassLayout("BinkMediaPlayer")
367   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-432409"></a>

## FBinkMediaPlayerEditorModule::GetMenuExtensibilityManager

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 371 · function

```
TSharedPtr<FExtensibilityManager> FBinkMediaPlayerEditorModule::GetMenuExtensibilityManager()
```

AST · строки 371–371

```
371 Возвращает MenuExtensibilityManager
```

<a id="sym-432410"></a>

## FBinkMediaPlayerEditorModule::GetToolBarExtensibilityManager

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 372 · function

```
TSharedPtr<FExtensibilityManager> FBinkMediaPlayerEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 372–372

```
372 Возвращает ToolBarExtensibilityManager
```

<a id="sym-432411"></a>

## IMPLEMENT_MODULE

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorModule.cpp, строка 381 · prototype

```
IMPLEMENT_MODULE(FBinkMediaPlayerEditorModule,BinkMediaPlayerEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-432412"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMediaPlayerEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-432413"></a>

## FBinkMediaPlayerEditorToolkit::Initialize

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.cpp, строка 21 · function

```
void FBinkMediaPlayerEditorToolkit::Initialize(UBinkMediaPlayer * InMediaPlayer,const EToolkitMode::Type InMode,const TSharedPtr<class IToolkitHost> & InToolkitHost)
```

AST · строки 21–90

```
23 Записывает в MediaPlayer значение InMediaPlayer
25 Вызывает MediaPlayer->InitializePlayer()
26 Вызывает MediaPlayer->SetFlags(RF_Transactional)
27 Вызывает GEditor->RegisterForUndo(this)
29 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FBinkMediaPlayerEditorToolkit::HandleEditorEndPIE)
31 Объявляет — const FBinkMediaPlayerEditorCommands& Commands = FBinkMediaPlayerEditorCommands::Get();
33 Вызывает ToolkitCommands->MapAction( Commands.PauseMedia, FExecuteAction::CreateSP(this, &FBinkMediaPlayerEditorToolkit::HandlePauseMediaActionExecute), FCanExecuteAction::CreateSP(this, &FBinkMediaPlayerEditorToolkit::HandlePauseMediaActionCanExecute))
38 Вызывает ToolkitCommands->MapAction( Commands.PlayMedia, FExecuteAction::CreateSP(this, &FBinkMediaPlayerEditorToolkit::HandlePlayMediaActionExecute), FCanExecuteAction::CreateSP(this, &FBinkMediaPlayerEditorToolkit::HandlePlayMediaActionCanExecute))
43 Вызывает ToolkitCommands->MapAction( Commands.RewindMedia, FExecuteAction::CreateSP(this, &FBinkMediaPlayerEditorToolkit::HandleRewindMediaActionExecute), FCanExecuteAction::CreateSP(this, &FBinkMediaPlayerEditorToolkit::HandleRewindMediaActionCanExecute))
48 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("BinkMediaPlayerEditor_Layout_v2") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->AddTab(ViewerTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.66f) ) ->Split ( FTabManager::NewStack() ->AddTab(DetailsTabId, ETabState::OpenedTab) ->SetSizeCoefficient(0.33f) ) );
68 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
69 Объявляет — const bool bCreateDefaultToolbar = true;
71 Вызывает FAssetEditorToolkit::InitAssetEditor(InMode, InToolkitHost, MediaPlayerEditorAppIdentifier, Layout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InMediaPlayer)
73 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
75 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic([](FToolBarBuilder& ToolbarBuilder, const TSharedRef<FUICommandList> ToolkitCommandsParam) { ToolbarBuilder.BeginSection("PlaybackControls"); ToolbarBuilder.AddToolBarButton(FBinkMediaPlayerEditorCommands::Get().RewindMedia); ToolbarBuilder.AddToolBarButton(FBinkMediaPlayerEditorCommands::Get().PlayMedia); ToolbarBuilder.AddToolBarButton(FBinkMediaPlayerEditorCommands::Get().PauseMedia); ToolbarBuilder.EndSection(); }, GetToolkitCommands()) )
88 Вызывает AddToolbarExtender(ToolbarExtender)
89 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-432414"></a>

## FBinkMediaPlayerEditorToolkit::Initialize::__anon73bf23980102

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.cpp, строка 79 · function

```
FBinkMediaPlayerEditorToolkit::Initialize::__anon73bf23980102(FToolBarBuilder& ToolbarBuilder, const TSharedRef<FUICommandList> ToolkitCommandsParam)
```

Лямбда AST · строки 79–85

```
79 Захват лямбды — []
80 Вызывает ToolbarBuilder.BeginSection("PlaybackControls")
81 Вызывает ToolbarBuilder.AddToolBarButton(FBinkMediaPlayerEditorCommands::Get().RewindMedia)
82 Вызывает ToolbarBuilder.AddToolBarButton(FBinkMediaPlayerEditorCommands::Get().PlayMedia)
83 Вызывает ToolbarBuilder.AddToolBarButton(FBinkMediaPlayerEditorCommands::Get().PauseMedia)
84 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-432415"></a>

## FBinkMediaPlayerEditorToolkit::HandleEditorEndPIE

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.cpp, строка 92 · function

```
void FBinkMediaPlayerEditorToolkit::HandleEditorEndPIE(bool bIsSimulating)
```

Передаёт управление MediaPlayer->InitializePlayer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–94

```
93 Вызывает MediaPlayer->InitializePlayer()
```

<a id="sym-432416"></a>

## FBinkMediaPlayerEditorToolkit::RegisterTabSpawners

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.cpp, строка 96 · function

```
void FBinkMediaPlayerEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManagerParam)
```

AST · строки 96–112

```
98 Записывает в WorkspaceMenuCategory значение TabManagerParam->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_MediaPlayerEditor", "Bink Media Player Editor"))
99 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
101 Вызывает FAssetEditorToolkit::RegisterTabSpawners(TabManagerParam)
103 Вызывает TabManagerParam->RegisterTabSpawner( ViewerTabId, FOnSpawnTab::CreateSP( this, &FBinkMediaPlayerEditorToolkit::HandleTabManagerSpawnTab, ViewerTabId ) ) .SetDisplayName( LOCTEXT( "PlayerTabName", "Player" ) ) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon( FSlateIcon( FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports" ) )
108 Вызывает TabManagerParam->RegisterTabSpawner( DetailsTabId, FOnSpawnTab::CreateSP( this, &FBinkMediaPlayerEditorToolkit::HandleTabManagerSpawnTab, DetailsTabId ) ) .SetDisplayName( LOCTEXT( "DetailsTabName", "Details" ) ) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon( FSlateIcon( FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details" ) )
```

<a id="sym-432417"></a>

## FBinkMediaPlayerEditorToolkit::UnregisterTabSpawners

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.cpp, строка 115 · function

```
void FBinkMediaPlayerEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManagerParam)
```

AST · строки 115–121

```
117 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(TabManagerParam)
119 Вызывает TabManagerParam->UnregisterTabSpawner(ViewerTabId)
120 Вызывает TabManagerParam->UnregisterTabSpawner(DetailsTabId)
```

<a id="sym-432418"></a>

## FBinkMediaPlayerEditorToolkit::HandleTabManagerSpawnTab

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.cpp, строка 123 · function

```
TSharedRef<SDockTab> FBinkMediaPlayerEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

AST · строки 123–141

```
125 Объявляет — TSharedPtr<SWidget> TabWidget = SNullWidget::NullWidget;
127 Если (TabIdentifier == DetailsTabId)
129   Записывает в TabWidget значение SNew(SBinkMediaPlayerEditorDetails, MediaPlayer, Style)
131 Иначе
131   Если (TabIdentifier == ViewerTabId)
133     Записывает в TabWidget значение SNew(SBinkMediaPlayerEditorViewer, MediaPlayer, Style)
136 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ TabWidget.ToSharedRef() ]
```

<a id="sym-432419"></a>

## FBinkMediaPlayerEditorToolkit::FBinkMediaPlayerEditorToolkit

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 15 · function

```
FBinkMediaPlayerEditorToolkit::FBinkMediaPlayerEditorToolkit(const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 15–19

```
16 Инициализирует — : MediaPlayer(nullptr) , Style(InStyle)
18 Пустое тело функции.
```

<a id="sym-432420"></a>

## FBinkMediaPlayerEditorToolkit::~FBinkMediaPlayerEditorToolkit

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 21 · function

```
FBinkMediaPlayerEditorToolkit::~FBinkMediaPlayerEditorToolkit()
```

AST · строки 21–28

```
23 Вызывает FReimportManager::Instance()->OnPreReimport().RemoveAll(this)
24 Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
26 Вызывает GEditor->UnregisterForUndo(this)
27 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
```

<a id="sym-432421"></a>

## FBinkMediaPlayerEditorToolkit::Initialize

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 30 · prototype

```
void FBinkMediaPlayerEditorToolkit::Initialize(UBinkMediaPlayer * InMediaPlayer,const EToolkitMode::Type InMode,const TSharedPtr<class IToolkitHost> & InToolkitHost)
```

[Разбор связанной реализации](symbols-0433.md#sym-432413)

<a id="sym-432422"></a>

## FBinkMediaPlayerEditorToolkit::GetDocumentationLink

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 34 · function

```
FString FBinkMediaPlayerEditorToolkit::GetDocumentationLink() const
```

AST · строки 34–34

```
34 Возвращает FString(TEXT("WorkingWithMedia/IntegratingMedia/BinkVideo"))
```

<a id="sym-432423"></a>

## FBinkMediaPlayerEditorToolkit::RegisterTabSpawners

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 35 · prototype

```
void FBinkMediaPlayerEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0433.md#sym-432416)

<a id="sym-432424"></a>

## FBinkMediaPlayerEditorToolkit::UnregisterTabSpawners

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 36 · prototype

```
void FBinkMediaPlayerEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0433.md#sym-432417)

<a id="sym-432425"></a>

## FBinkMediaPlayerEditorToolkit::GetBaseToolkitName

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 40 · function

```
FText FBinkMediaPlayerEditorToolkit::GetBaseToolkitName() const
```

AST · строки 40–40

```
40 Возвращает FText::FromString(FString(TEXT("Media Asset Editor")))
```

<a id="sym-432426"></a>

## FBinkMediaPlayerEditorToolkit::GetToolkitFName

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 41 · function

```
FName FBinkMediaPlayerEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MediaPlayerEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FName("MediaPlayerEditor")
```

<a id="sym-432427"></a>

## FBinkMediaPlayerEditorToolkit::GetWorldCentricTabColorScale

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 42 · function

```
FLinearColor FBinkMediaPlayerEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-432428"></a>

## FBinkMediaPlayerEditorToolkit::GetWorldCentricTabPrefix

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 43 · function

```
FString FBinkMediaPlayerEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 43–43

```
43 Возвращает FString(TEXT("BinkMediaPlayer "))
```

<a id="sym-432429"></a>

## FBinkMediaPlayerEditorToolkit::AddReferencedObjects

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 47 · function

```
void FBinkMediaPlayerEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами MediaPlayer. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает Collector.AddReferencedObject(MediaPlayer)
```

<a id="sym-432430"></a>

## FBinkMediaPlayerEditorToolkit::GetReferencerName

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 48 · function

```
FString FBinkMediaPlayerEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FBinkMediaPlayerEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает TEXT("FBinkMediaPlayerEditorToolkit")
```

<a id="sym-432431"></a>

## FBinkMediaPlayerEditorToolkit::PostUndo

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 55 · function

```
void FBinkMediaPlayerEditorToolkit::PostUndo(bool bSuccess)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-432432"></a>

## FBinkMediaPlayerEditorToolkit::PostRedo

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 56 · function

```
void FBinkMediaPlayerEditorToolkit::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает PostUndo(bSuccess)
```

<a id="sym-432433"></a>

## FBinkMediaPlayerEditorToolkit::HandlePauseMediaActionCanExecute

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 60 · function

```
bool FBinkMediaPlayerEditorToolkit::HandlePauseMediaActionCanExecute() const
```

Возвращает результат MediaPlayer->CanPause без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает MediaPlayer->CanPause()
```

<a id="sym-432434"></a>

## FBinkMediaPlayerEditorToolkit::HandlePauseMediaActionExecute

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 61 · function

```
void FBinkMediaPlayerEditorToolkit::HandlePauseMediaActionExecute()
```

Передаёт управление MediaPlayer->Pause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает MediaPlayer->Pause()
```

<a id="sym-432435"></a>

## FBinkMediaPlayerEditorToolkit::HandlePlayMediaActionCanExecute

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 62 · function

```
bool FBinkMediaPlayerEditorToolkit::HandlePlayMediaActionCanExecute() const
```

AST · строки 62–62

```
62 Возвращает MediaPlayer->CanPlay() && (MediaPlayer->GetRate() != 1.0f)
```

<a id="sym-432436"></a>

## FBinkMediaPlayerEditorToolkit::HandlePlayMediaActionExecute

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 63 · function

```
void FBinkMediaPlayerEditorToolkit::HandlePlayMediaActionExecute()
```

Передаёт управление MediaPlayer->Play без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает MediaPlayer->Play()
```

<a id="sym-432437"></a>

## FBinkMediaPlayerEditorToolkit::HandleRewindMediaActionCanExecute

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 64 · function

```
bool FBinkMediaPlayerEditorToolkit::HandleRewindMediaActionCanExecute() const
```

AST · строки 64–64

```
64 Возвращает MediaPlayer->CanPlay() && MediaPlayer->GetTime() > FTimespan::Zero()
```

<a id="sym-432438"></a>

## FBinkMediaPlayerEditorToolkit::HandleRewindMediaActionExecute

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 65 · function

```
void FBinkMediaPlayerEditorToolkit::HandleRewindMediaActionExecute()
```

Передаёт управление MediaPlayer->Rewind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает MediaPlayer->Rewind()
```

<a id="sym-432439"></a>

## FBinkMediaPlayerEditorToolkit::HandleEditorEndPIE

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 66 · prototype

```
void FBinkMediaPlayerEditorToolkit::HandleEditorEndPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0433.md#sym-432415)

<a id="sym-432440"></a>

## FBinkMediaPlayerEditorToolkit::HandleTabManagerSpawnTab

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/BinkMediaPlayerEditorToolkit.h, строка 68 · prototype

```
TSharedRef<SDockTab> FBinkMediaPlayerEditorToolkit::HandleTabManagerSpawnTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

[Разбор связанной реализации](symbols-0433.md#sym-432418)

<a id="sym-432441"></a>

## UBinkMediaPlayerFactory::UBinkMediaPlayerFactory

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Factories/BinkMediaPlayerFactory.cpp, строка 10 · function

```
UBinkMediaPlayerFactory::UBinkMediaPlayerFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–19

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в SupportedClass значение UBinkMediaPlayer::StaticClass()
15 Записывает в bCreateNew значение false
16 Записывает в bEditorImport значение true
18 Вызывает Formats.Add(TEXT("bk2;Bink 2 Movie File"))
```

<a id="sym-432442"></a>

## UBinkMediaPlayerFactory::FactoryCreateBinary

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Factories/BinkMediaPlayerFactory.cpp, строка 21 · function

```
UObject * UBinkMediaPlayerFactory::FactoryCreateBinary(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 21–43

```
23 Объявляет — UBinkMediaPlayer* MediaPlayer = NewObject<UBinkMediaPlayer>(InParent, Class, Name, Flags);
26 Если (CurrentFilename.IsEmpty() || CurrentFilename.StartsWith(TEXT("./")) || CurrentFilename.Contains(TEXT("://")))
28   Вызывает MediaPlayer->OpenUrl(CurrentFilename)
30 Иначе
32   Объявляет — FString FullUrl = FPaths::ConvertRelativePathToFull(CurrentFilename);
33   Объявляет — const FString FullGameContentDir = FPaths::ConvertRelativePathToFull(BINKCONTENTPATH);
34   Если (FullUrl.StartsWith(FullGameContentDir))
36     Вызывает FPaths::MakePathRelativeTo(FullUrl, *FullGameContentDir)
37     Записывает в FullUrl значение FString(TEXT("./")) + FullUrl
39   Вызывает MediaPlayer->OpenUrl(FullUrl)
42 Возвращает MediaPlayer
```

<a id="sym-432443"></a>

## UBinkMediaPlayerFactory::FactoryCreateBinary

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Factories/BinkMediaPlayerFactory.h, строка 14 · prototype

```
UObject * UBinkMediaPlayerFactory::FactoryCreateBinary(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0433.md#sym-432442)

<a id="sym-432444"></a>

## UBinkMediaPlayerFactoryNew::UBinkMediaPlayerFactoryNew

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Factories/BinkMediaPlayerFactoryNew.cpp, строка 7 · function

```
UBinkMediaPlayerFactoryNew::UBinkMediaPlayerFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–13

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в SupportedClass значение UBinkMediaPlayer::StaticClass()
11 Записывает в bCreateNew значение true
12 Записывает в bEditAfterNew значение true
```

<a id="sym-432445"></a>

## UBinkMediaPlayerFactoryNew::FactoryCreateNew

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Factories/BinkMediaPlayerFactoryNew.h, строка 15 · function

```
UObject * UBinkMediaPlayerFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 15–18

```
17 Возвращает NewObject<UBinkMediaPlayer>(InParent, InClass, InName, Flags)
```

<a id="sym-432446"></a>

## UBinkMediaPlayerFactoryNew::ShouldShowInNewMenu

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Factories/BinkMediaPlayerFactoryNew.h, строка 19 · function

```
bool UBinkMediaPlayerFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-432447"></a>

## UBinkMediaTextureFactoryNew::UBinkMediaTextureFactoryNew

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Factories/BinkMediaTextureFactoryNew.cpp, строка 9 · function

```
UBinkMediaTextureFactoryNew::UBinkMediaTextureFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в SupportedClass значение UBinkMediaTexture::StaticClass()
13 Записывает в bCreateNew значение true
14 Записывает в bEditAfterNew значение true
```

<a id="sym-432448"></a>

## UBinkMediaTextureFactoryNew::FactoryCreateNew

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Factories/BinkMediaTextureFactoryNew.cpp, строка 17 · function

```
UObject * UBinkMediaTextureFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 17–25

```
19 Объявляет — UBinkMediaTexture* MediaTexture = NewObject<UBinkMediaTexture>(InParent, InClass, InName, Flags);
20 Если (MediaTexture && InitialMediaPlayer)
22   Вызывает MediaTexture->SetMediaPlayer(InitialMediaPlayer)
24 Возвращает MediaTexture
```

<a id="sym-432449"></a>

## UBinkMediaTextureFactoryNew::FactoryCreateNew

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Factories/BinkMediaTextureFactoryNew.h, строка 17 · prototype

```
UObject * UBinkMediaTextureFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0433.md#sym-432448)

<a id="sym-432450"></a>

## UBinkMediaTextureFactoryNew::ShouldShowInNewMenu

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Factories/BinkMediaTextureFactoryNew.h, строка 18 · function

```
bool UBinkMediaTextureFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–21

```
20 Возвращает true
```

<a id="sym-432451"></a>

## FBinkMediaPlayerEditorCommands::FBinkMediaPlayerEditorCommands

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Models/BinkMediaPlayerEditorCommands.h, строка 10 · function

```
FBinkMediaPlayerEditorCommands::FBinkMediaPlayerEditorCommands()
```

AST · строки 10–12

```
10 Инициализирует — : TCommands<FBinkMediaPlayerEditorCommands>("BinkMediaPlayerEditor", NSLOCTEXT("Contexts", "BinkMediaPlayerEditor", "Bink MediaPlayer Editor"), NAME_None, "BinkMediaPlayerEditorStyle")
11 Пустое тело функции.
```

<a id="sym-432452"></a>

## FBinkMediaPlayerEditorCommands::RegisterCommands

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Models/BinkMediaPlayerEditorCommands.h, строка 15 · function

```
void FBinkMediaPlayerEditorCommands::RegisterCommands()
```

AST · строки 15–20

```
17 Вызывает UI_COMMAND(PauseMedia, "Pause", "Pause media playback", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(PlayMedia, "Play", "Start media playback", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(RewindMedia, "Rewind", "Rewinds the media to the beginning", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-432453"></a>

## FBinkMediaPlayerEditorTexture::FBinkMediaPlayerEditorTexture

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Models/BinkMediaPlayerEditorTexture.h, строка 12 · function

```
FBinkMediaPlayerEditorTexture::FBinkMediaPlayerEditorTexture(FSlateTexture2DRHIRef * InSlateTexture,UBinkMediaPlayer * InMediaPlayer)
```

AST · строки 12–17

```
13 Инициализирует — : FTickableGameObject() , SlateTexture(InSlateTexture) , MediaPlayer(InMediaPlayer)
16 Пустое тело функции.
```

<a id="sym-432454"></a>

## FBinkMediaPlayerEditorTexture::~FBinkMediaPlayerEditorTexture

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Models/BinkMediaPlayerEditorTexture.h, строка 19 · function

```
FBinkMediaPlayerEditorTexture::~FBinkMediaPlayerEditorTexture()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-432455"></a>

## FBinkMediaPlayerEditorTexture::Tick

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Models/BinkMediaPlayerEditorTexture.h, строка 23 · function

```
void FBinkMediaPlayerEditorTexture::Tick(float DeltaTime)
```

AST · строки 23–39

```
25 Вызывает ENQUEUE_RENDER_COMMAND(BinkEditorUpdateTexture)([MediaPlayer=MediaPlayer,SlateTexture=SlateTexture](FRHICommandListImmediate& RHICmdList) { if (!SlateTexture->IsInitialized()) { SlateTexture->InitResource(RHICmdList); } FTextureRHIRef tex = SlateTexture->GetTypedResource(); if (!tex.GetReference()) { return; } MediaPlayer->UpdateTexture(NULL, RHICmdList, tex, tex->GetNativeResource(), tex->GetSizeX(), tex->GetSizeY(), true, true, 80, 1, false, false); })
```

<a id="sym-432456"></a>

## FBinkMediaPlayerEditorTexture::Tick::__anon47bc787b0102

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Models/BinkMediaPlayerEditorTexture.h, строка 26 · function

```
FBinkMediaPlayerEditorTexture::Tick::__anon47bc787b0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 26–38

```
25 Захват лямбды — [MediaPlayer=MediaPlayer,SlateTexture=SlateTexture]
27 Если (!SlateTexture->IsInitialized())
29   Вызывает SlateTexture->InitResource(RHICmdList)
31 Объявляет — FTextureRHIRef tex = SlateTexture->GetTypedResource();
32 Если (!tex.GetReference())
34   Завершает вызов без значения
37 Вызывает MediaPlayer->UpdateTexture(NULL, RHICmdList, tex, tex->GetNativeResource(), tex->GetSizeX(), tex->GetSizeY(), true, true, 80, 1, false, false)
```

<a id="sym-432457"></a>

## FBinkMediaPlayerEditorTexture::GetStatId

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Models/BinkMediaPlayerEditorTexture.h, строка 41 · function

```
TStatId FBinkMediaPlayerEditorTexture::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FBinkMediaPlayerEditorTexture, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FBinkMediaPlayerEditorTexture, STATGROUP_Tickables)
```

<a id="sym-432458"></a>

## FBinkMediaPlayerEditorTexture::IsTickable

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Models/BinkMediaPlayerEditorTexture.h, строка 42 · function

```
bool FBinkMediaPlayerEditorTexture::IsTickable() const
```

Результат определяет оператор != для левого операнда MediaPlayer и правого операнда nullptr.

AST · строки 42–42

```
42 Возвращает MediaPlayer != nullptr
```

<a id="sym-432459"></a>

## FBinkMediaPlayerEditorTexture::IsTickableInEditor

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/Models/BinkMediaPlayerEditorTexture.h, строка 43 · function

```
bool FBinkMediaPlayerEditorTexture::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-432460"></a>

## FBinkMediaPlayerEditorViewport::FBinkMediaPlayerEditorViewport

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 22 · function

```
FBinkMediaPlayerEditorViewport::FBinkMediaPlayerEditorViewport()
```

AST · строки 22–24

```
22 Инициализирует — : EditorTexture(), SlateTexture()
23 Пустое тело функции.
```

<a id="sym-432461"></a>

## FBinkMediaPlayerEditorViewport::~FBinkMediaPlayerEditorViewport

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 25 · function

```
FBinkMediaPlayerEditorViewport::~FBinkMediaPlayerEditorViewport()
```

Передаёт управление ReleaseResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает ReleaseResources()
```

<a id="sym-432462"></a>

## FBinkMediaPlayerEditorViewport::Initialize

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 30 · function

```
void FBinkMediaPlayerEditorViewport::Initialize(UBinkMediaPlayer * MediaPlayer)
```

AST · строки 30–48

```
32 Если (SlateTexture)
34   Вызывает ENQUEUE_RENDER_COMMAND(ResizeBinkMediaPlayerEditorViewport)([EditorTexture=EditorTexture,SlateTexture=SlateTexture,MediaPlayer=MediaPlayer](FRHICommandListImmediate& RHICmdList) { const FIntPoint dim = MediaPlayer->GetDimensions(); SlateTexture->Resize(dim.X, dim.Y); EditorTexture->MediaPlayer = MediaPlayer; })
41 Иначе
43   Объявляет — const FIntPoint dim = MediaPlayer->GetDimensions();
44   Объявляет — EPixelFormat format = bink_force_pixel_format != PF_Unknown ? bink_force_pixel_format : GRHISupportsHDROutput ? PF_A2B10G10R10 : PF_B8G8R8A8;
45   Записывает в SlateTexture значение new FSlateTexture2DRHIRef(dim.X, dim.Y, format, nullptr, TexCreate_RenderTargetable, true)
46   Записывает в EditorTexture значение new FBinkMediaPlayerEditorTexture(SlateTexture, MediaPlayer)
```

<a id="sym-432463"></a>

## FBinkMediaPlayerEditorViewport::Initialize::__anoncf8a97680102

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 35 · function

```
FBinkMediaPlayerEditorViewport::Initialize::__anoncf8a97680102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 35–39

```
34 Захват лямбды — [EditorTexture=EditorTexture,SlateTexture=SlateTexture,MediaPlayer=MediaPlayer]
36 Объявляет — const FIntPoint dim = MediaPlayer->GetDimensions();
37 Вызывает SlateTexture->Resize(dim.X, dim.Y)
38 Записывает в EditorTexture->MediaPlayer значение MediaPlayer
```

<a id="sym-432464"></a>

## FBinkMediaPlayerEditorViewport::GetSize

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 50 · function

```
FIntPoint FBinkMediaPlayerEditorViewport::GetSize() const
```

AST · строки 50–53

```
52 Возвращает SlateTexture ? FIntPoint(SlateTexture->GetWidth(), SlateTexture->GetHeight()) : FIntPoint(0,0)
```

<a id="sym-432465"></a>

## FBinkMediaPlayerEditorViewport::GetViewportRenderTargetTexture

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 54 · function

```
class:FSlateShaderResource * FBinkMediaPlayerEditorViewport::GetViewportRenderTargetTexture() const
```

AST · строки 54–57

```
56 Возвращает SlateTexture
```

<a id="sym-432466"></a>

## FBinkMediaPlayerEditorViewport::RequiresVsync

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 58 · function

```
bool FBinkMediaPlayerEditorViewport::RequiresVsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-432467"></a>

## FBinkMediaPlayerEditorViewport::ReleaseResources

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 63 · function

```
void FBinkMediaPlayerEditorViewport::ReleaseResources()
```

AST · строки 63–78

```
65 Если (!SlateTexture)
67   Завершает вызов без значения
70 Вызывает ENQUEUE_RENDER_COMMAND(ReleaseBinkMediaPlayerEditorResources)([SlateTexture=SlateTexture](FRHICommandListImmediate& RHICmdList) { SlateTexture->ReleaseResource(); delete SlateTexture; })
75 Операция — delete EditorTexture
76 Записывает в EditorTexture значение nullptr
77 Записывает в SlateTexture значение nullptr
```

<a id="sym-432468"></a>

## FBinkMediaPlayerEditorViewport::ReleaseResources::__anoncf8a97680202

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 71 · function

```
FBinkMediaPlayerEditorViewport::ReleaseResources::__anoncf8a97680202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [SlateTexture=SlateTexture]
72 Вызывает SlateTexture->ReleaseResource()
73 Операция — delete SlateTexture
```

<a id="sym-432469"></a>

## SBinkMediaPlayerEditorDetails::Construct

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 84 · function

```
void SBinkMediaPlayerEditorDetails::Construct(const FArguments & InArgs,UBinkMediaPlayer * InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 84–110

```
86 Записывает в MediaPlayer значение InMediaPlayer
88 Объявляет — FDetailsViewArgs DetailsViewArgs;
89 Записывает в DetailsViewArgs.bAllowSearch значение true
90 Записывает в DetailsViewArgs.bHideSelectionTip значение true
91 Записывает в DetailsViewArgs.bLockable значение false
92 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
93 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
94 Записывает в DetailsViewArgs.bShowOptions значение true
95 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
97 Объявляет — TSharedPtr<IDetailsView> DetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
98 Вызывает DetailsView->SetObject(MediaPlayer)
100 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ DetailsView.ToSharedRef() ] ]
```

<a id="sym-432470"></a>

## SBinkMediaPlayerEditorViewer::Construct

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 112 · function

```
void SBinkMediaPlayerEditorViewer::Construct(const FArguments & InArgs,UBinkMediaPlayer * InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

AST · строки 112–218

```
114 Записывает в MediaPlayer значение InMediaPlayer
115 Записывает в Viewport значение MakeShareable(new FBinkMediaPlayerEditorViewport())
117 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 0.0f) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) [ SNew(SHorizontalBox) .Visibility(this, &SBinkMediaPlayerEditorViewer::HandleNoMediaSelectedTextVisibility) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Icons.Error")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoMediaSelectedText", "Please pick a media source in the Details panel!")) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 8.0f) [ SNew(SOverlay) + SOverlay::Slot() [ // movie viewport SNew(SViewport) .EnableGammaCorrection(false) .IgnoreTextureAlpha(false) .EnableBlending(true) .PreMultipliedAlpha(false) .ViewportInterface(Viewport) ] + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(FMargin(12.0f, 8.0f)) [ // playback state SNew(STextBlock) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 20, "Regular")) .ShadowOffset(FVector2D(1.f, 1.f)) .Text(this, &SBinkMediaPlayerEditorViewer::HandleOverlayStateText) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) // elapsed time + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &SBinkMediaPlayerEditorViewer::HandleElapsedTimeTextBlockText) .ToolTipText(LOCTEXT("ElapsedTimeTooltip", "Elapsed Time")) ] // scrubber + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(8.0f, 0.0f) [ SAssignNew(ScrubberSlider, SSlider) .IsEnabled(this, &SBinkMediaPlayerEditorViewer::HandlePositionSliderIsEnabled) .OnMouseCaptureBegin(this, &SBinkMediaPlayerEditorViewer::HandlePositionSliderMouseCaptureBegin) .OnMouseCaptureEnd(this, &SBinkMediaPlayerEditorViewer::HandlePositionSliderMouseCaptureEnd) .OnValueChanged(this, &SBinkMediaPlayerEditorViewer::HandlePositionSliderValueChanged) .Orientation(Orient_Horizontal) .Value(this, &SBinkMediaPlayerEditorViewer::HandlePositionSliderValue) ] // remaining time + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &SBinkMediaPlayerEditorViewer::HandleRemainingTimeTextBlockText) .ToolTipText(LOCTEXT("RemainingTimeTooltip", "Remaining Time")) ] ] ]
215 Вызывает MediaPlayer->OnMediaChanged().AddRaw(this, &SBinkMediaPlayerEditorViewer::HandleMediaPlayerMediaChanged)
216 Вызывает RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SBinkMediaPlayerEditorViewer::HandleActiveTimer))
217 Вызывает ReloadMediaPlayer()
```

<a id="sym-432471"></a>

## SBinkMediaPlayerEditorViewer::ReloadMediaPlayer

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 220 · function

```
void SBinkMediaPlayerEditorViewer::ReloadMediaPlayer()
```

Передаёт управление Viewport->Initialize с аргументами MediaPlayer. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает Viewport->Initialize(MediaPlayer)
```

<a id="sym-432472"></a>

## SBinkMediaPlayerEditorViewer::HandleOverlayStateText

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.cpp, строка 225 · function

```
FText SBinkMediaPlayerEditorViewer::HandleOverlayStateText() const
```

AST · строки 225–249

```
227 Если (MediaPlayer->GetUrl().IsEmpty())
229   Возвращает LOCTEXT("StateOverlayNoMedia", "No Media")
231 Если (MediaPlayer->IsPaused())
233   Возвращает LOCTEXT("StateOverlayPaused", "Paused")
235 Если (MediaPlayer->IsStopped())
237   Возвращает LOCTEXT("StateOverlayStopped", "Stopped")
239 Объявляет — float Rate = MediaPlayer->GetRate();
240 Если (FMath::IsNearlyZero(Rate) || (Rate == 1.0f))
242   Возвращает FText::GetEmpty()
244 Если (Rate < 0.0f)
246   Возвращает FText::Format(LOCTEXT("StateOverlayReverseFormat", "Reverse ({0}x)"), FText::AsNumber(-Rate))
248 Возвращает FText::Format(LOCTEXT("StateOverlayForwardFormat", "Forward ({0}x)"), FText::AsNumber(Rate))
```

<a id="sym-432473"></a>

## SBinkMediaPlayerEditorDetails::SLATE_BEGIN_ARGS

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 14 · function

```
SBinkMediaPlayerEditorDetails::SLATE_BEGIN_ARGS(SBinkMediaPlayerEditorDetails)
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-432474"></a>

## SBinkMediaPlayerEditorDetails::SLATE_END_ARGS

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 17 · prototype

```
SBinkMediaPlayerEditorDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-432475"></a>

## SBinkMediaPlayerEditorViewer::SLATE_BEGIN_ARGS

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 26 · function

```
SBinkMediaPlayerEditorViewer::SLATE_BEGIN_ARGS(SBinkMediaPlayerEditorViewer)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-432476"></a>

## SBinkMediaPlayerEditorViewer::SBinkMediaPlayerEditorViewer

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 31 · function

```
SLATE_END_ARGS () SBinkMediaPlayerEditorViewer::SBinkMediaPlayerEditorViewer()
```

AST · строки 31–33

```
31 Инициализирует — : MediaPlayer()
32 Пустое тело функции.
```

<a id="sym-432477"></a>

## SBinkMediaPlayerEditorViewer::~SBinkMediaPlayerEditorViewer

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 34 · function

```
SBinkMediaPlayerEditorViewer::~SBinkMediaPlayerEditorViewer()
```

AST · строки 34–40

```
36 Если (MediaPlayer)
38   Вызывает MediaPlayer->OnMediaChanged().RemoveAll(this)
```

<a id="sym-432478"></a>

## SBinkMediaPlayerEditorViewer::Construct

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 42 · prototype

```
void SBinkMediaPlayerEditorViewer::Construct(const FArguments & InArgs,UBinkMediaPlayer * InMediaPlayer,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0433.md#sym-432470)

<a id="sym-432479"></a>

## SBinkMediaPlayerEditorViewer::ReloadMediaPlayer

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 43 · prototype

```
void SBinkMediaPlayerEditorViewer::ReloadMediaPlayer()
```

[Разбор связанной реализации](symbols-0433.md#sym-432471)

<a id="sym-432480"></a>

## SBinkMediaPlayerEditorViewer::HandleOverlayStateText

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 45 · prototype

```
FText SBinkMediaPlayerEditorViewer::HandleOverlayStateText() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432472)

<a id="sym-432481"></a>

## SBinkMediaPlayerEditorViewer::HandleRemainingTimeTextBlockText

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 46 · function

```
FText SBinkMediaPlayerEditorViewer::HandleRemainingTimeTextBlockText() const
```

AST · строки 46–49

```
48 Возвращает FText::AsTimespan(MediaPlayer->GetDuration() - MediaPlayer->GetTime())
```

<a id="sym-432482"></a>

## SBinkMediaPlayerEditorViewer::HandlePositionSliderMouseCaptureBegin

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 51 · function

```
void SBinkMediaPlayerEditorViewer::HandlePositionSliderMouseCaptureBegin()
```

AST · строки 51–58

```
53 Если (MediaPlayer->SupportsScrubbing())
55   Записывает в PreScrubRate значение MediaPlayer->GetRate()
56   Вызывает MediaPlayer->SetRate(0.0f)
```

<a id="sym-432483"></a>

## SBinkMediaPlayerEditorViewer::HandlePositionSliderValue

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 59 · function

```
float SBinkMediaPlayerEditorViewer::HandlePositionSliderValue() const
```

AST · строки 59–62

```
61 Возвращает MediaPlayer->GetDuration() <= FTimespan::Zero() ? 0 : (float)MediaPlayer->GetTime().GetTicks() / (float)MediaPlayer->GetDuration().GetTicks()
```

<a id="sym-432484"></a>

## SBinkMediaPlayerEditorViewer::HandlePositionSliderMouseCaptureEnd

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 63 · function

```
void SBinkMediaPlayerEditorViewer::HandlePositionSliderMouseCaptureEnd()
```

AST · строки 63–69

```
65 Если (MediaPlayer->SupportsScrubbing())
67   Вызывает MediaPlayer->SetRate(PreScrubRate)
```

<a id="sym-432485"></a>

## SBinkMediaPlayerEditorViewer::HandlePositionSliderValueChanged

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 71 · function

```
void SBinkMediaPlayerEditorViewer::HandlePositionSliderValueChanged(float NewValue)
```

AST · строки 71–77

```
73 Если (!ScrubberSlider->HasMouseCapture() || MediaPlayer->SupportsScrubbing())
75   Вызывает MediaPlayer->Seek(MediaPlayer->GetDuration() * NewValue)
```

<a id="sym-432486"></a>

## SBinkMediaPlayerEditorViewer::HandleActiveTimer

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 79 · function

```
EActiveTimerReturnType SBinkMediaPlayerEditorViewer::HandleActiveTimer(double InCurrentTime,float InDeltaTime)
```

AST · строки 79–82

```
81 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-432487"></a>

## SBinkMediaPlayerEditorViewer::HandleElapsedTimeTextBlockText

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 83 · function

```
FText SBinkMediaPlayerEditorViewer::HandleElapsedTimeTextBlockText() const
```

AST · строки 83–86

```
85 Возвращает FText::AsTimespan(MediaPlayer->GetTime())
```

<a id="sym-432488"></a>

## SBinkMediaPlayerEditorViewer::HandleMediaPlayerMediaChanged

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 87 · function

```
void SBinkMediaPlayerEditorViewer::HandleMediaPlayerMediaChanged()
```

Передаёт управление ReloadMediaPlayer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает ReloadMediaPlayer()
```

<a id="sym-432489"></a>

## SBinkMediaPlayerEditorViewer::HandleNoMediaSelectedTextVisibility

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 91 · function

```
EVisibility SBinkMediaPlayerEditorViewer::HandleNoMediaSelectedTextVisibility() const
```

AST · строки 91–94

```
93 Возвращает MediaPlayer->GetUrl().IsEmpty() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-432490"></a>

## SBinkMediaPlayerEditorViewer::HandlePositionSliderIsEnabled

Plugins/Media/BinkMedia/Source/BinkMediaPlayerEditor/Private/SBinkWidgets.h, строка 95 · function

```
bool SBinkMediaPlayerEditorViewer::HandlePositionSliderIsEnabled() const
```

Возвращает результат MediaPlayer->SupportsSeeking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает MediaPlayer->SupportsSeeking()
```

<a id="sym-432491"></a>

## BinkZipOpen

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 38 · prototype

```
RADEXPFUNC void * RADEXPLINK BinkZipOpen(char const * zipfn)
```

Реализация для этой записи пока не установлена.

<a id="sym-432492"></a>

## BinkZipFindUncompressedFileOffset

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 39 · prototype

```
RADEXPFUNC S32 RADEXPLINK BinkZipFindUncompressedFileOffset(void * zip,char const * filename,U64 * out_ofs)
```

Реализация для этой записи пока не установлена.

<a id="sym-432493"></a>

## BinkZipGetFileInfo

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 40 · prototype

```
RADEXPFUNC S32 RADEXPLINK BinkZipGetFileInfo(void * zip,U64 index,char * out_filename,U32 bytes_filename,U64 * out_offset,S32 * out_uncompressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-432494"></a>

## BinkZipClose

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 41 · prototype

```
RADEXPFUNC void RADEXPLINK BinkZipClose(void * zip)
```

Реализация для этой записи пока не установлена.

<a id="sym-432495"></a>

## BinkHLInit

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 47 · prototype

```
RADEXPFUNC void RADEXPLINK BinkHLInit(U32 thread_count,U32 snd_freq,U32 snd_chans)
```

Реализация для этой записи пока не установлена.

<a id="sym-432496"></a>

## BinkHLShutdown

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 48 · prototype

```
RADEXPFUNC void RADEXPLINK BinkHLShutdown(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-432497"></a>

## BinkHLOpen

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 63 · prototype

```
RADEXPFUNC HBINK RADEXPLINK BinkHLOpen(char const * name,U32 snd_track_type,U32 snd_track_start,U32 buffering_type,U64 file_byte_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-432498"></a>

## BinkHLPreload

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 66 · prototype

```
RADEXPFUNC BINKHLPRELOADED * RADEXPLINK BinkHLPreload(char const * name,U64 file_byte_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-432499"></a>

## BinkHLUnpreload

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 67 · prototype

```
RADEXPFUNC void RADEXPLINK BinkHLUnpreload(BINKHLPRELOADED * pre)
```

Реализация для этой записи пока не установлена.

<a id="sym-432500"></a>

## BinkHLOpenPreload

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 68 · prototype

```
RADEXPFUNC HBINK RADEXPLINK BinkHLOpenPreload(BINKHLPRELOADED * pre,U32 snd_track_type,U32 snd_track_start)
```

Реализация для этой записи пока не установлена.

<a id="sym-432501"></a>

## BinkHLGetInfo

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 93 · prototype

```
RADEXPFUNC void RADEXPLINK BinkHLGetInfo(HBINK b,BINKHLINFO * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-432502"></a>

## BinkHLRegisterTextureBuffers

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 95 · prototype

```
RADEXPFUNC void RADEXPLINK BinkHLRegisterTextureBuffers(HBINK b,U8 ** Luma,U8 ** cR,U8 ** cB,U8 ** Alpha,U8 ** HDR)
```

Реализация для этой записи пока не установлена.

<a id="sym-432503"></a>

## BinkHLPause

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 101 · prototype

```
RADEXPFUNC void RADEXPLINK BinkHLPause(HBINK b,U32 on_off)
```

Реализация для этой записи пока не установлена.

<a id="sym-432504"></a>

## BinkHLVolume

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 103 · prototype

```
RADEXPFUNC void RADEXPLINK BinkHLVolume(HBINK b,F32 vol)
```

Реализация для этой записи пока не установлена.

<a id="sym-432505"></a>

## BinkHLSpeakerVolumes

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 112 · prototype

```
RADEXPFUNC void RADEXPLINK BinkHLSpeakerVolumes(HBINK b,F32 * vols,U32 count)
```

Комментарий исходника

```
set speaker volumes
BinkSndSimple = count must be 2 (l/r) - OR match filename (is there a "_51." or "_51L." or "_71." or "_71L." in the filename?)
BinkSndLanguageOverride = count must be 3 (l,r)/language
BinkSnd51 = count must be 6 (front l/r),center,sub,(rear l/r),
BinkSnd51LanguageOverride = 7 (front l/r),center,sub,(rear l/r),language
BinkSnd71 = count must be 8 (front l/r),center,sub,(read l/r),(surr l/r)
BinkSnd71LanguageOverride = 9 (front l/r),center,sub,(read l/r),(surr l/r), lang
```

<a id="sym-432506"></a>

## BinkHLLoopCount

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 114 · prototype

```
RADEXPFUNC void RADEXPLINK BinkHLLoopCount(HBINK b,U32 count)
```

Реализация для этой записи пока не установлена.

<a id="sym-432507"></a>

## BinkHLGoto

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 116 · prototype

```
RADEXPFUNC void RADEXPLINK BinkHLGoto(HBINK b,U32 goto_frame,U32 max_frames_to_decode_per_process)
```

Реализация для этой записи пока не установлена.

<a id="sym-432508"></a>

## BinkHLProcess

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 118 · prototype

```
RADEXPFUNC void RADEXPLINK BinkHLProcess(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-432509"></a>

## BinkGetError

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 120 · prototype

```
RADEXPFUNC char * RADEXPLINK BinkGetError(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-432510"></a>

## BinkClose

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 122 · prototype

```
RADEXPFUNC void RADEXPLINK BinkClose(HBINK bnk)
```

Реализация для этой записи пока не установлена.

<a id="sym-432511"></a>

## BinkCopyToBuffer

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 130 · prototype

```
RADEXPFUNC S32 RADEXPLINK BinkCopyToBuffer(HBINK bnk,void * dest,S32 destpitch,U32 destheight,U32 destx,U32 desty,U32 flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-432512"></a>

## BinkCopyToBufferRect

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 131 · prototype

```
RADEXPFUNC S32 RADEXPLINK BinkCopyToBufferRect(HBINK bnk,void * dest,S32 destpitch,U32 destheight,U32 destx,U32 desty,U32 srcx,U32 srcy,U32 srcw,U32 srch,U32 flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-432513"></a>

## BinkLoadSubtitles

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 133 · prototype

```
RADEXPFUNC S32 RADEXPLINK BinkLoadSubtitles(HBINK bink,char const * srt_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-432514"></a>

## BinkCurrentSubtitle

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 134 · prototype

```
RADEXPFUNC char const * RADEXPLINK BinkCurrentSubtitle(HBINK bink,U32 * iterate,U32 * opt_out_start_ms,U32 * opt_out_end_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-432515"></a>

## BinkGetSubtitleByIndex

Plugins/Media/BinkMedia/Source/BinkMediaPlayerSDK/include/binktiny.h, строка 135 · prototype

```
RADEXPFUNC char const * RADEXPLINK BinkGetSubtitleByIndex(HBINK bink,U32 index,U32 * opt_out_start_ms,U32 * opt_out_end_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-432516"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicCoreModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogBlackmagicCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-432517"></a>

## FBlackmagicCoreModule::StartupModule

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicCoreModule.cpp, строка 9 · function

```
void FBlackmagicCoreModule::StartupModule()
```

AST · строки 9–17

```
11 Записывает в bCanForceBlackmagicUsage значение FParse::Param(FCommandLine::Get(), TEXT("forceblackmagicusage"))
13 Если (CanUseBlackmagicCard())
15   Записывает в bInitialized значение BlackmagicDesign::ApiInitialization()
```

<a id="sym-432518"></a>

## FBlackmagicCoreModule::ShutdownModule

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicCoreModule.cpp, строка 18 · function

```
void FBlackmagicCoreModule::ShutdownModule()
```

AST · строки 18–25

```
20 Если (bInitialized)
22   Записывает в bInitialized значение false
23   Вызывает BlackmagicDesign::ApiUninitialization()
```

<a id="sym-432519"></a>

## IMPLEMENT_MODULE

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicCoreModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FBlackmagicCoreModule,BlackmagicCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-432520"></a>

## BlackmagicDesign::Private::FDevice::CreateInstance

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 18 · function

```
void BlackmagicDesign::Private::FDevice::CreateInstance()
```

AST · строки 18–21

```
20 Записывает в DeviceInstance значение new FDevice()
```

<a id="sym-432521"></a>

## BlackmagicDesign::Private::FDevice::DestroyInstance

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 23 · function

```
void BlackmagicDesign::Private::FDevice::DestroyInstance()
```

AST · строки 23–27

```
25 Операция — delete DeviceInstance
26 Записывает в DeviceInstance значение nullptr
```

<a id="sym-432522"></a>

## BlackmagicDesign::Private::StaticThread_CommandThread

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 29 · function

```
void BlackmagicDesign::Private::StaticThread_CommandThread(FDevice * Device)
```

Передаёт управление Device->Thread_CommandThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Device->Thread_CommandThread()
```

<a id="sym-432523"></a>

## BlackmagicDesign::Private::FDevice::FDevice

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 34 · function

```
BlackmagicDesign::Private::FDevice::FDevice()
```

AST · строки 34–38

```
36 Записывает в bIsCommandThreadRunning значение true
37 Записывает в CommandThread значение std::thread(StaticThread_CommandThread, this)
```

<a id="sym-432524"></a>

## BlackmagicDesign::Private::FDevice::~FDevice

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 40 · function

```
BlackmagicDesign::Private::FDevice::~FDevice()
```

AST · строки 40–52

```
43 Объявляет — std::unique_lock<std::mutex> Lock(CommandMutex);
44 Записывает в bIsCommandThreadRunning значение false
45 Вызывает CommandVariable.notify_all()
47 Вызывает CommandThread.join()
49 Вызывает check(Commands.size() == 0)
50 Вызывает check(Channels.size() == 0)
51 Вызывает check(OutputChannels.size() == 0)
```

<a id="sym-432525"></a>

## BlackmagicDesign::Private::FDevice::AddCommand

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 54 · function

```
void BlackmagicDesign::Private::FDevice::AddCommand(FCommand * InCommand)
```

AST · строки 54–62

```
56 Объявляет — std::unique_lock<std::mutex> Lock(CommandMutex);
57 Если (bIsCommandThreadRunning)
59   Вызывает Commands.push_back(InCommand)
60   Вызывает CommandVariable.notify_all()
```

<a id="sym-432526"></a>

## BlackmagicDesign::Private::FDevice::FindChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 64 · function

```
FOutputChannel * BlackmagicDesign::Private::FDevice::FindChannel(const FChannelInfo & InChannelInfo)
```

AST · строки 64–76

```
66 Объявляет — FOutputChannel* FoundChannel = nullptr;
67 Объявляет — std::lock_guard<std::mutex> Lock(ChannelsMutex);
68 Объявляет — auto FoundItt = std::find_if(std::begin(OutputChannels), std::end(OutputChannels), [&](FOutputChannel* Other) { return Other->GetChannelInfo().DeviceIndex == InChannelInfo.DeviceIndex; });
69 Если (FoundItt != std::end(OutputChannels))
71   Записывает в FoundChannel значение *FoundItt
72   Вызывает check(FoundChannel->bIsDebugAlive)
75 Возвращает FoundChannel
```

<a id="sym-432527"></a>

## BlackmagicDesign::Private::FDevice::FindChannel::__anone2fd18110102

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 68 · function

```
BlackmagicDesign::Private::FDevice::FindChannel::__anone2fd18110102(FOutputChannel* Other)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [&]
68 Возвращает Other->GetChannelInfo().DeviceIndex == InChannelInfo.DeviceIndex
```

<a id="sym-432528"></a>

## BlackmagicDesign::Private::FDevice::Thread_CommandThread

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 78 · function

```
void BlackmagicDesign::Private::FDevice::Thread_CommandThread()
```

AST · строки 78–122

```
80 Цикл с условием — while (bIsCommandThreadRunning)
83   Цикл с условием — while (Commands.size() > 0 && bIsCommandThreadRunning)
85     Объявляет — FCommand* FrontCommands = nullptr;
87     Объявляет — std::unique_lock<std::mutex> Lock(CommandMutex);
88     Если (Commands.size() > 0)
90       Записывает в FrontCommands значение Commands.front()
91       Вызывает Commands.erase(std::begin(Commands))
95     Если (FrontCommands)
97       Вызывает FrontCommands->Execute()
98       Операция — delete FrontCommands
103   Объявляет — std::unique_lock<std::mutex> Lock(CommandMutex);
104   Если (bIsCommandThreadRunning)
106     Вызывает CommandVariable.wait(Lock)
110 Объявляет — std::unique_lock<std::mutex> Lock(CommandMutex);
111 Перебор — for (FCommand* Command : Commands)
113   Если (Command->MustExecuteOnShutdown())
115     Вызывает Command->Execute()
118   Операция — delete Command
121 Вызывает Commands.clear()
```

<a id="sym-432529"></a>

## BlackmagicDesign::Private::FDevice::RegisterChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 128 · function

```
FUniqueIdentifier BlackmagicDesign::Private::FDevice::RegisterChannel(const FChannelInfo & InChannelInfo,const FInputChannelOptions & InInputChannelOptions,ReferencePtr<IInputEventCallback> InCallback)
```

AST · строки 128–206

```
130 Если (InCallback == nullptr)
132   Возвращает FUniqueIdentifier()
135 Операция — struct FRegisterCommand : FCommand { FChannelInfo ChannelInfo; FInputChannelOptions InputChannelOptions; FUniqueIdentifier UniqueIdentifier; ReferencePtr<IInputEventCallback> Callback; FDevice* Device; virtual void Execute() override { FInputChannel* FoundChannel = nullptr; { std::lock_guard<std::mutex> Lock(Device->ChannelsMutex); auto FoundItt = std::find_if(std::begin(Device->Channels), std::end(Device->Channels), [&](FInputChannel* Other) { return Other->GetChannelInfo() == ChannelInfo; }); if (FoundItt != std::end(Device->Channels)) { FoundChannel = *FoundItt; check(FoundChannel); } } if (FoundChannel) { if (FoundChannel->IsCompatible(ChannelInfo, InputChannelOptions)) { FoundChannel->InitializeListener(UniqueIdentifier, InputChannelOptions, Callback); } else { UE_LOGF(LogBlackmagicCore, Error,"The channel options are not compatible with the already defined options for channel '%d'.", ChannelInfo.DeviceIndex); Callback->OnInitializationCompleted(false); } } else { FInputChannel* NewChannel = new FInputChannel(ChannelInfo); if (NewChannel->Initialize(InputChannelOptions)) { if (NewChannel->InitializeListener(UniqueIdentifier, InputChannelOptions, Callback)) { std::lock_guard<std::mutex> Lock(Device->ChannelsMutex); Device->Channels.push_back(NewChannel); } else { delete NewChannel; Callback->OnInitializationCompleted(false); } } else { delete NewChannel; Callback->OnInitializationCompleted(false); } } } virtual bool MustExecuteOnShutdown() const override { return false; } }
198 Объявляет — FRegisterCommand* Command = new FRegisterCommand();
199 Записывает в Command->ChannelInfo значение InChannelInfo
200 Записывает в Command->InputChannelOptions значение InInputChannelOptions
201 Записывает в Command->Callback значение std::move(InCallback)
202 Записывает в Command->UniqueIdentifier значение UniqueIdentifierGenerator::GenerateNextUniqueIdentifier()
203 Записывает в Command->Device значение this
204 Вызывает AddCommand(Command)
205 Возвращает Command->UniqueIdentifier
```

<a id="sym-432530"></a>

## BlackmagicDesign::Private::FDevice::RegisterChannel::FRegisterCommand::Execute

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 143 · function

```
void BlackmagicDesign::Private::FDevice::RegisterChannel::FRegisterCommand::Execute()
```

AST · строки 143–190

```
145 Объявляет — FInputChannel* FoundChannel = nullptr;
147 Объявляет — std::lock_guard<std::mutex> Lock(Device->ChannelsMutex);
148 Объявляет — auto FoundItt = std::find_if(std::begin(Device->Channels), std::end(Device->Channels), [&](FInputChannel* Other) { return Other->GetChannelInfo() == ChannelInfo; });
149 Если (FoundItt != std::end(Device->Channels))
151   Записывает в FoundChannel значение *FoundItt
152   Вызывает check(FoundChannel)
156 Если (FoundChannel)
158   Если (FoundChannel->IsCompatible(ChannelInfo, InputChannelOptions))
160     Вызывает FoundChannel->InitializeListener(UniqueIdentifier, InputChannelOptions, Callback)
162   Иначе
164     Вызывает UE_LOGF(LogBlackmagicCore, Error,"The channel options are not compatible with the already defined options for channel '%d'.", ChannelInfo.DeviceIndex)
165     Вызывает Callback->OnInitializationCompleted(false)
168 Иначе
170   Объявляет — FInputChannel* NewChannel = new FInputChannel(ChannelInfo);
171   Если (NewChannel->Initialize(InputChannelOptions))
173     Если (NewChannel->InitializeListener(UniqueIdentifier, InputChannelOptions, Callback))
175       Объявляет — std::lock_guard<std::mutex> Lock(Device->ChannelsMutex);
176       Вызывает Device->Channels.push_back(NewChannel)
178     Иначе
180       Операция — delete NewChannel
181       Вызывает Callback->OnInitializationCompleted(false)
184   Иначе
186     Операция — delete NewChannel
187     Вызывает Callback->OnInitializationCompleted(false)
```

<a id="sym-432531"></a>

## BlackmagicDesign::Private::FDevice::RegisterChannel::FRegisterCommand::Execute::__anone2fd18110202

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 148 · function

```
BlackmagicDesign::Private::FDevice::RegisterChannel::FRegisterCommand::Execute::__anone2fd18110202(FInputChannel* Other)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [&]
148 Возвращает Other->GetChannelInfo() == ChannelInfo
```

<a id="sym-432532"></a>

## BlackmagicDesign::Private::FDevice::RegisterChannel::FRegisterCommand::MustExecuteOnShutdown

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 192 · function

```
bool BlackmagicDesign::Private::FDevice::RegisterChannel::FRegisterCommand::MustExecuteOnShutdown() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–195

```
194 Возвращает false
```

<a id="sym-432533"></a>

## BlackmagicDesign::Private::FDevice::UnregisterCallbackForChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 208 · function

```
void BlackmagicDesign::Private::FDevice::UnregisterCallbackForChannel(const FChannelInfo & InChannelInfo,FUniqueIdentifier InIdentifier)
```

AST · строки 208–264

```
210 Если (!InIdentifier.IsValid())
212   Завершает вызов без значения
215 Операция — struct FUnregisterCommand : FCommand { FChannelInfo ChannelInfo; FUniqueIdentifier UniqueIdentifier; FDevice* Device; virtual void Execute() override { auto FindLambda = [&](FInputChannel* Other) { return Other->GetChannelInfo() == ChannelInfo; }; FInputChannel* FoundChannel = nullptr; { std::lock_guard<std::mutex> Lock(Device->ChannelsMutex); auto FoundItt = std::find_if(std::begin(Device->Channels), std::end(Device->Channels), FindLambda); if (FoundItt != std::end(Device->Channels)) { FoundChannel = *FoundItt; check(FoundChannel); } } if (FoundChannel) { FoundChannel->UninitializeListener(UniqueIdentifier); if (FoundChannel->NumberOfListeners() == 0) { { std::lock_guard<std::mutex> Lock(Device->ChannelsMutex); auto FoundItt = std::find_if(std::begin(Device->Channels), std::end(Device->Channels), FindLambda); check(FoundItt != std::end(Device->Channels)); Device->Channels.erase(FoundItt); } delete FoundChannel; } } } virtual bool MustExecuteOnShutdown() const override { return true; } }
259 Объявляет — FUnregisterCommand* Command = new FUnregisterCommand();
260 Записывает в Command->ChannelInfo значение InChannelInfo
261 Записывает в Command->UniqueIdentifier значение InIdentifier
262 Записывает в Command->Device значение this
263 Вызывает AddCommand(Command)
```

<a id="sym-432534"></a>

## BlackmagicDesign::Private::FDevice::UnregisterCallbackForChannel::FUnregisterCommand::Execute

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 221 · function

```
void BlackmagicDesign::Private::FDevice::UnregisterCallbackForChannel::FUnregisterCommand::Execute()
```

AST · строки 221–251

```
223 Объявляет — auto FindLambda = [&](FInputChannel* Other) { return Other->GetChannelInfo() == ChannelInfo; };
224 Объявляет — FInputChannel* FoundChannel = nullptr;
226 Объявляет — std::lock_guard<std::mutex> Lock(Device->ChannelsMutex);
227 Объявляет — auto FoundItt = std::find_if(std::begin(Device->Channels), std::end(Device->Channels), FindLambda);
228 Если (FoundItt != std::end(Device->Channels))
230   Записывает в FoundChannel значение *FoundItt
231   Вызывает check(FoundChannel)
235 Если (FoundChannel)
237   Вызывает FoundChannel->UninitializeListener(UniqueIdentifier)
239   Если (FoundChannel->NumberOfListeners() == 0)
242     Объявляет — std::lock_guard<std::mutex> Lock(Device->ChannelsMutex);
243     Объявляет — auto FoundItt = std::find_if(std::begin(Device->Channels), std::end(Device->Channels), FindLambda);
244     Вызывает check(FoundItt != std::end(Device->Channels))
245     Вызывает Device->Channels.erase(FoundItt)
248     Операция — delete FoundChannel
```

<a id="sym-432535"></a>

## BlackmagicDesign::Private::FDevice::UnregisterCallbackForChannel::FUnregisterCommand::Execute::__anone2fd18110302

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 223 · function

```
BlackmagicDesign::Private::FDevice::UnregisterCallbackForChannel::FUnregisterCommand::Execute::__anone2fd18110302(FInputChannel* Other)
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [&]
223 Возвращает Other->GetChannelInfo() == ChannelInfo
```

<a id="sym-432536"></a>

## BlackmagicDesign::Private::FDevice::UnregisterCallbackForChannel::FUnregisterCommand::MustExecuteOnShutdown

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 253 · function

```
bool BlackmagicDesign::Private::FDevice::UnregisterCallbackForChannel::FUnregisterCommand::MustExecuteOnShutdown() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 253–256

```
255 Возвращает true
```

<a id="sym-432537"></a>

## BlackmagicDesign::Private::FDevice::RegisterOutputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 266 · function

```
FUniqueIdentifier BlackmagicDesign::Private::FDevice::RegisterOutputChannel(const FChannelInfo & InChannelInfo,const FOutputChannelOptions & InChannelOptions,ReferencePtr<IOutputEventCallback> InCallback)
```

AST · строки 266–343

```
268 Если (InCallback == nullptr)
270   Возвращает FUniqueIdentifier()
273 Операция — struct FRegisterOutputCommand : FCommand { FChannelInfo ChannelInfo; FOutputChannelOptions ChannelOptions; FUniqueIdentifier Identifier; ReferencePtr<IOutputEventCallback> Callback; FDevice* Device; virtual void Execute() override { FOutputChannel* FoundChannel = nullptr; { std::lock_guard<std::mutex> Lock(Device->ChannelsMutex); auto FoundItt = std::find_if(std::begin(Device->OutputChannels), std::end(Device->OutputChannels), [&](FOutputChannel* Other) { return Other->GetChannelInfo().DeviceIndex == ChannelInfo.DeviceIndex; }); if (FoundItt != std::end(Device->OutputChannels)) { FoundChannel = *FoundItt; check(FoundChannel); } } if (FoundChannel) { if (FoundChannel->IsCompatible(ChannelInfo, ChannelOptions)) { Callback->OnInitializationCompleted(true); FoundChannel->AddListener(Identifier, Callback); } else { UE_LOGF(LogBlackmagicCore, Error,"The channel options are not compatible with the already defined options for channel '%d'.", ChannelInfo.DeviceIndex); Callback->OnInitializationCompleted(false); } } else { FOutputChannel* NewChannel = new FOutputChannel(ChannelInfo, ChannelOptions); if (NewChannel->Initialize()) { NewChannel->bIsDebugAlive = true; Callback->OnInitializationCompleted(true); NewChannel->AddListener(Identifier, Callback); { std::lock_guard<std::mutex> Lock(Device->ChannelsMutex); Device->OutputChannels.push_back(NewChannel); } } else { delete NewChannel; Callback->OnInitializationCompleted(false); } } } virtual bool MustExecuteOnShutdown() const override { return false; } }
334 Объявляет — FRegisterOutputCommand* Command = new FRegisterOutputCommand();
335 Записывает в Command->ChannelInfo значение InChannelInfo
336 Записывает в Command->ChannelOptions значение InChannelOptions
337 Записывает в Command->Callback значение std::move(InCallback)
338 Записывает в Command->Identifier значение UniqueIdentifierGenerator::GenerateNextUniqueIdentifier()
339 Записывает в Command->Device значение this
340 Вызывает AddCommand(Command)
342 Возвращает Command->Identifier
```

<a id="sym-432538"></a>

## BlackmagicDesign::Private::FDevice::RegisterOutputChannel::FRegisterOutputCommand::Execute

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 281 · function

```
void BlackmagicDesign::Private::FDevice::RegisterOutputChannel::FRegisterOutputCommand::Execute()
```

AST · строки 281–326

```
283 Объявляет — FOutputChannel* FoundChannel = nullptr;
285 Объявляет — std::lock_guard<std::mutex> Lock(Device->ChannelsMutex);
286 Объявляет — auto FoundItt = std::find_if(std::begin(Device->OutputChannels), std::end(Device->OutputChannels), [&](FOutputChannel* Other) { return Other->GetChannelInfo().DeviceIndex == ChannelInfo.DeviceIndex; });
287 Если (FoundItt != std::end(Device->OutputChannels))
289   Записывает в FoundChannel значение *FoundItt
290   Вызывает check(FoundChannel)
294 Если (FoundChannel)
296   Если (FoundChannel->IsCompatible(ChannelInfo, ChannelOptions))
298     Вызывает Callback->OnInitializationCompleted(true)
299     Вызывает FoundChannel->AddListener(Identifier, Callback)
301   Иначе
303     Вызывает UE_LOGF(LogBlackmagicCore, Error,"The channel options are not compatible with the already defined options for channel '%d'.", ChannelInfo.DeviceIndex)
304     Вызывает Callback->OnInitializationCompleted(false)
307 Иначе
309   Объявляет — FOutputChannel* NewChannel = new FOutputChannel(ChannelInfo, ChannelOptions);
310   Если (NewChannel->Initialize())
312     Записывает в NewChannel->bIsDebugAlive значение true
313     Вызывает Callback->OnInitializationCompleted(true)
314     Вызывает NewChannel->AddListener(Identifier, Callback)
316     Объявляет — std::lock_guard<std::mutex> Lock(Device->ChannelsMutex);
317     Вызывает Device->OutputChannels.push_back(NewChannel)
320   Иначе
322     Операция — delete NewChannel
323     Вызывает Callback->OnInitializationCompleted(false)
```

<a id="sym-432539"></a>

## BlackmagicDesign::Private::FDevice::RegisterOutputChannel::FRegisterOutputCommand::Execute::__anone2fd18110402

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 286 · function

```
BlackmagicDesign::Private::FDevice::RegisterOutputChannel::FRegisterOutputCommand::Execute::__anone2fd18110402(FOutputChannel* Other)
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [&]
286 Возвращает Other->GetChannelInfo().DeviceIndex == ChannelInfo.DeviceIndex
```

<a id="sym-432540"></a>

## BlackmagicDesign::Private::FDevice::RegisterOutputChannel::FRegisterOutputCommand::MustExecuteOnShutdown

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 328 · function

```
bool BlackmagicDesign::Private::FDevice::RegisterOutputChannel::FRegisterOutputCommand::MustExecuteOnShutdown() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 328–331

```
330 Возвращает false
```

<a id="sym-432541"></a>

## BlackmagicDesign::Private::FDevice::UnregisterOutputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 345 · function

```
void BlackmagicDesign::Private::FDevice::UnregisterOutputChannel(const FChannelInfo & InChannelInfo,FUniqueIdentifier InIdentifier)
```

AST · строки 345–408

```
347 Если (!InIdentifier.IsValid())
349   Завершает вызов без значения
352 Операция — struct FUnregisterOutputCommand : FCommand { FChannelInfo ChannelInfo; FUniqueIdentifier Identifier; FDevice* Device; virtual void Execute() override { auto FindLambda = [&](FOutputChannel* Other) { return Other->GetChannelInfo().DeviceIndex == ChannelInfo.DeviceIndex; }; FOutputChannel* FoundChannel = nullptr; { std::lock_guard<std::mutex> Lock(Device->ChannelsMutex); auto FoundItt = std::find_if(std::begin(Device->OutputChannels), std::end(Device->OutputChannels), FindLambda); if (FoundItt != std::end(Device->OutputChannels)) { FoundChannel = *FoundItt; check(FoundChannel); } } if (FoundChannel) { FoundChannel->RemoveListener(Identifier); if (FoundChannel->NumberOfListeners() == 0) { FoundChannel->bIsDebugAlive = false; { std::lock_guard<std::mutex> Lock(Device->ChannelsMutex); auto FoundItt = std::find_if(std::begin(Device->OutputChannels), std::end(Device->OutputChannels), FindLambda); check(FoundItt != std::end(Device->OutputChannels)); Device->OutputChannels.erase(FoundItt); } delete FoundChannel; } } } virtual bool MustExecuteOnShutdown() const override { return true; } }
398 Если (FOutputChannel* FoundChannel = FindChannel(InChannelInfo))
400   Вызывает FoundChannel->UnregisterBuffers()
403 Объявляет — FUnregisterOutputCommand* Command = new FUnregisterOutputCommand();
404 Записывает в Command->ChannelInfo значение InChannelInfo
405 Записывает в Command->Identifier значение InIdentifier
406 Записывает в Command->Device значение this
407 Вызывает AddCommand(Command)
```

<a id="sym-432542"></a>

## BlackmagicDesign::Private::FDevice::UnregisterOutputChannel::FUnregisterOutputCommand::Execute

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 358 · function

```
void BlackmagicDesign::Private::FDevice::UnregisterOutputChannel::FUnregisterOutputCommand::Execute()
```

AST · строки 358–390

```
360 Объявляет — auto FindLambda = [&](FOutputChannel* Other) { return Other->GetChannelInfo().DeviceIndex == ChannelInfo.DeviceIndex; };
362 Объявляет — FOutputChannel* FoundChannel = nullptr;
364 Объявляет — std::lock_guard<std::mutex> Lock(Device->ChannelsMutex);
365 Объявляет — auto FoundItt = std::find_if(std::begin(Device->OutputChannels), std::end(Device->OutputChannels), FindLambda);
366 Если (FoundItt != std::end(Device->OutputChannels))
368   Записывает в FoundChannel значение *FoundItt
369   Вызывает check(FoundChannel)
373 Если (FoundChannel)
375   Вызывает FoundChannel->RemoveListener(Identifier)
376   Если (FoundChannel->NumberOfListeners() == 0)
378     Записывает в FoundChannel->bIsDebugAlive значение false
381     Объявляет — std::lock_guard<std::mutex> Lock(Device->ChannelsMutex);
382     Объявляет — auto FoundItt = std::find_if(std::begin(Device->OutputChannels), std::end(Device->OutputChannels), FindLambda);
383     Вызывает check(FoundItt != std::end(Device->OutputChannels))
384     Вызывает Device->OutputChannels.erase(FoundItt)
387     Операция — delete FoundChannel
```

<a id="sym-432543"></a>

## BlackmagicDesign::Private::FDevice::UnregisterOutputChannel::FUnregisterOutputCommand::Execute::__anone2fd18110502

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 360 · function

```
BlackmagicDesign::Private::FDevice::UnregisterOutputChannel::FUnregisterOutputCommand::Execute::__anone2fd18110502(FOutputChannel* Other)
```

Лямбда AST · строки 360–360

```
360 Захват лямбды — [&]
360 Возвращает Other->GetChannelInfo().DeviceIndex == ChannelInfo.DeviceIndex
```

<a id="sym-432544"></a>

## BlackmagicDesign::Private::FDevice::UnregisterOutputChannel::FUnregisterOutputCommand::MustExecuteOnShutdown

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 392 · function

```
bool BlackmagicDesign::Private::FDevice::UnregisterOutputChannel::FUnregisterOutputCommand::MustExecuteOnShutdown() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 392–395

```
394 Возвращает true
```

<a id="sym-432545"></a>

## BlackmagicDesign::Private::FDevice::SendVideoFrameData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 410 · function

```
bool BlackmagicDesign::Private::FDevice::SendVideoFrameData(const FChannelInfo & InChannelInfo,const FFrameDescriptor & InFrame)
```

AST · строки 410–419

```
413 Если (FOutputChannel * FoundChannel = FindChannel(InChannelInfo))
415   Возвращает FoundChannel->SetVideoFrameData(InFrame)
418 Возвращает false
```

<a id="sym-432546"></a>

## BlackmagicDesign::Private::FDevice::ShouldCaptureThisFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 421 · function

```
bool BlackmagicDesign::Private::FDevice::ShouldCaptureThisFrame(const FChannelInfo & InChannelInfo,::FTimecode Timecode,uint32 FrameNumber)
```

AST · строки 421–428

```
423 Если (FOutputChannel* FoundChannel = FindChannel(InChannelInfo))
425   Возвращает FoundChannel->ShouldCaptureThisFrame(Timecode, FrameNumber)
427 Возвращает false
```

<a id="sym-432547"></a>

## BlackmagicDesign::Private::FDevice::SendVideoFrameData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 430 · function

```
bool BlackmagicDesign::Private::FDevice::SendVideoFrameData(const FChannelInfo & InChannelInfo,FFrameDescriptor_GPUDMA & InFrame)
```

AST · строки 430–439

```
433 Если (FOutputChannel* FoundChannel = FindChannel(InChannelInfo))
435   Возвращает FoundChannel->SetVideoFrameData(InFrame)
438 Возвращает false
```

<a id="sym-432548"></a>

## BlackmagicDesign::Private::FDevice::SendAudioSamples

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.cpp, строка 442 · function

```
bool BlackmagicDesign::Private::FDevice::SendAudioSamples(const FChannelInfo & InChannelInfo,const FAudioSamplesDescriptor & InSamples)
```

AST · строки 442–451

```
445 Если (FOutputChannel* FoundChannel = FindChannel(InChannelInfo))
447   Возвращает FoundChannel->SetAudioFrameData(InSamples)
450 Возвращает false
```

<a id="sym-432549"></a>

## BlackmagicDesign::Private::FDevice::GetDevice

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 18 · function

```
FDevice * BlackmagicDesign::Private::FDevice::GetDevice()
```

AST · строки 18–18

```
18 Возвращает DeviceInstance
```

<a id="sym-432550"></a>

## BlackmagicDesign::Private::FDevice::CreateInstance

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 19 · prototype

```
void BlackmagicDesign::Private::FDevice::CreateInstance()
```

[Разбор связанной реализации](symbols-0433.md#sym-432520)

<a id="sym-432551"></a>

## BlackmagicDesign::Private::FDevice::DestroyInstance

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 20 · prototype

```
void BlackmagicDesign::Private::FDevice::DestroyInstance()
```

[Разбор связанной реализации](symbols-0433.md#sym-432521)

<a id="sym-432552"></a>

## BlackmagicDesign::Private::FDevice::RegisterChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 23 · prototype

```
FUniqueIdentifier BlackmagicDesign::Private::FDevice::RegisterChannel(const FChannelInfo & InChannelInfo,const FInputChannelOptions & InInputChannelOptions,ReferencePtr<IInputEventCallback> InCallback)
```

[Разбор связанной реализации](symbols-0433.md#sym-432529)

<a id="sym-432553"></a>

## BlackmagicDesign::Private::FDevice::UnregisterCallbackForChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 24 · prototype

```
void BlackmagicDesign::Private::FDevice::UnregisterCallbackForChannel(const FChannelInfo & InChannelInfo,FUniqueIdentifier InIdentifier)
```

[Разбор связанной реализации](symbols-0433.md#sym-432533)

<a id="sym-432554"></a>

## BlackmagicDesign::Private::FDevice::RegisterOutputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 25 · prototype

```
FUniqueIdentifier BlackmagicDesign::Private::FDevice::RegisterOutputChannel(const FChannelInfo & InChannelInfo,const FOutputChannelOptions & InChannelOptions,ReferencePtr<IOutputEventCallback> InCallback)
```

[Разбор связанной реализации](symbols-0433.md#sym-432537)

<a id="sym-432555"></a>

## BlackmagicDesign::Private::FDevice::UnregisterOutputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 26 · prototype

```
void BlackmagicDesign::Private::FDevice::UnregisterOutputChannel(const FChannelInfo & InChannelInfo,FUniqueIdentifier InIdentifier)
```

[Разбор связанной реализации](symbols-0433.md#sym-432541)

<a id="sym-432556"></a>

## BlackmagicDesign::Private::FDevice::SendVideoFrameData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 27 · prototype

```
bool BlackmagicDesign::Private::FDevice::SendVideoFrameData(const FChannelInfo & InChannelInfo,const FFrameDescriptor & InFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432545)

<a id="sym-432557"></a>

## BlackmagicDesign::Private::FDevice::ShouldCaptureThisFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 28 · prototype

```
bool BlackmagicDesign::Private::FDevice::ShouldCaptureThisFrame(const FChannelInfo & InChannelInfo,::FTimecode Timecode,uint32 FrameNumber)
```

[Разбор связанной реализации](symbols-0433.md#sym-432546)

<a id="sym-432558"></a>

## BlackmagicDesign::Private::FDevice::SendVideoFrameData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 29 · prototype

```
bool BlackmagicDesign::Private::FDevice::SendVideoFrameData(const FChannelInfo & InChannelInfo,FFrameDescriptor_GPUDMA & InFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432547)

<a id="sym-432559"></a>

## BlackmagicDesign::Private::FDevice::SendAudioSamples

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 30 · prototype

```
bool BlackmagicDesign::Private::FDevice::SendAudioSamples(const FChannelInfo & InChannelInfo,const FAudioSamplesDescriptor & InSamples)
```

[Разбор связанной реализации](symbols-0433.md#sym-432548)

<a id="sym-432560"></a>

## BlackmagicDesign::Private::FDevice::FCommand::~FCommand

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 34 · function

```
BlackmagicDesign::Private::FDevice::FCommand::~FCommand()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-432561"></a>

## BlackmagicDesign::Private::FDevice::FCommand::Execute

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 35 · prototype

```
void BlackmagicDesign::Private::FDevice::FCommand::Execute()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-432562"></a>

## BlackmagicDesign::Private::FDevice::FCommand::MustExecuteOnShutdown

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 36 · prototype

```
bool BlackmagicDesign::Private::FDevice::FCommand::MustExecuteOnShutdown() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-432563"></a>

## BlackmagicDesign::Private::FDevice::Thread_CommandThread

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 39 · prototype

```
void BlackmagicDesign::Private::FDevice::Thread_CommandThread()
```

[Разбор связанной реализации](symbols-0433.md#sym-432528)

<a id="sym-432564"></a>

## BlackmagicDesign::Private::FDevice::AddCommand

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 42 · prototype

```
void BlackmagicDesign::Private::FDevice::AddCommand(FCommand * InCommand)
```

[Разбор связанной реализации](symbols-0433.md#sym-432525)

<a id="sym-432565"></a>

## BlackmagicDesign::Private::FDevice::FindChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 43 · prototype

```
FOutputChannel * BlackmagicDesign::Private::FDevice::FindChannel(const FChannelInfo & InChannelInfo)
```

[Разбор связанной реализации](symbols-0433.md#sym-432526)

<a id="sym-432566"></a>

## BlackmagicDesign::Private::FDevice::FDevice

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 47 · prototype

```
BlackmagicDesign::Private::FDevice::FDevice()
```

[Разбор связанной реализации](symbols-0433.md#sym-432523)

<a id="sym-432567"></a>

## BlackmagicDesign::Private::FDevice::~FDevice

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 48 · prototype

```
BlackmagicDesign::Private::FDevice::~FDevice()
```

[Разбор связанной реализации](symbols-0433.md#sym-432524)

<a id="sym-432568"></a>

## BlackmagicDesign::Private::FDevice::FDevice

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 49 · prototype

```
BlackmagicDesign::Private::FDevice::FDevice(const FDevice &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-432569"></a>

## BlackmagicDesign::Private::FDevice::operator =

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDevice.h, строка 50 · prototype

```
FDevice & BlackmagicDesign::Private::FDevice::operator =(const FDevice &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-432570"></a>

## BlackmagicDesign::Private::DeviceScanner::DeviceScanner

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.cpp, строка 14 · function

```
BlackmagicDesign::Private::DeviceScanner::DeviceScanner()
```

AST · строки 14–27

```
16 Объявляет — IDeckLinkIterator* DeckLinkIterator = BlackmagicPlatform::CreateDeckLinkIterator();
17 Если (DeckLinkIterator)
19   Объявляет — IDeckLink* DeckLink = nullptr;
20   Цикл с условием — while (DeckLinkIterator->Next(&DeckLink) == S_OK)
22     Вызывает Devices.push_back(DeckLink)
25   Вызывает BlackmagicPlatform::DestroyDeckLinkIterator(DeckLinkIterator)
```

<a id="sym-432571"></a>

## BlackmagicDesign::Private::DeviceScanner::~DeviceScanner

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.cpp, строка 29 · function

```
BlackmagicDesign::Private::DeviceScanner::~DeviceScanner()
```

AST · строки 29–38

```
31 Перебор — for (auto Device : Devices)
33   Если (Device)
35     Вызывает Device->Release()
```

<a id="sym-432572"></a>

## BlackmagicDesign::Private::DeviceScanner::GetNumDevices

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.cpp, строка 40 · function

```
int32_t BlackmagicDesign::Private::DeviceScanner::GetNumDevices() const
```

AST · строки 40–43

```
42 Возвращает (int32_t)Devices.size()
```

<a id="sym-432573"></a>

## BlackmagicDesign::Private::DeviceScanner::GetDeviceTextId

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.cpp, строка 45 · function

```
bool BlackmagicDesign::Private::DeviceScanner::GetDeviceTextId(int32_t InDeviceIndex,BlackmagicDesign::BlackmagicDeviceScanner::FormatedTextType & OutTextId) const
```

AST · строки 45–54

```
47 Объявляет — IDeckLink* Device = GetDevice(InDeviceIndex);
48 Если (Device == nullptr)
50   Возвращает false
53 Возвращает BlackmagicPlatform::GetDisplayName(Device, OutTextId, BlackmagicDesign::BlackmagicDeviceScanner::FormatedTextSize)
```

<a id="sym-432574"></a>

## BlackmagicDesign::Private::DeviceScanner::GetDeviceInfo

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.cpp, строка 56 · function

```
bool BlackmagicDesign::Private::DeviceScanner::GetDeviceInfo(int32_t InDeviceIndex,BlackmagicDesign::BlackmagicDeviceScanner::DeviceInfo & OutDeviceInfo) const
```

AST с фрагментами · строки 56–202

```
58 Объявляет — bool bSuccess = false;
59 Объявляет — HRESULT Result = S_FALSE;
61 Объявляет — IDeckLink* DeckLink = GetDevice(InDeviceIndex);
62 Если (DeckLink != nullptr)
64   Записывает в OutDeviceInfo значение { 0 }
66   Объявляет — IDeckLinkProfileAttributes* Attributes = nullptr;
67   Записывает в Result значение DeckLink->QueryInterface(IID_IDeckLinkProfileAttributes, (void**)&Attributes)
68   Если (Result == S_OK)
70     Объявляет — BOOL bSupported = false;
71     Записывает в Result значение Attributes->GetFlag(BMDDeckLinkSupportsDualLinkSDI, &bSupported)
72     Если (Result == S_OK)
74       Записывает в OutDeviceInfo.bCanDoDualLink значение bSupported != 0
77     Записывает в Result значение Attributes->GetFlag(BMDDeckLinkSupportsQuadLinkSDI, &bSupported)
78     Если (Result == S_OK)
80       Записывает в OutDeviceInfo.bCanDoQuadLink значение bSupported != 0
83     Записывает в Result значение Attributes->GetFlag(BMDDeckLinkHasReferenceInput, &bSupported)
84     Если (Result == S_OK)
86       Записывает в OutDeviceInfo.bHasGenlockReferenceInput значение bSupported != 0
89     Объявляет — int64_t Connections = 0;
90     Записывает в Result значение Attributes->GetInt(ENUM(BMDDeckLinkAttributeID)::BMDDeckLinkVideoInputConnections, &Connections)
91     Если (Result == S_OK)
93       Объявляет — int64_t VideoCapabilities = 0;
94       Записывает в Result значение Attributes->GetInt(ENUM(BMDDeckLinkAttributeID)::BMDDeckLinkVideoIOSupport, &VideoCapabilities)
95       Если (Result == S_OK)
97         Если (((Connections & ENUM(BMDVideoConnection)::bmdVideoConnectionSDI) != 0) || ((Connections & ENUM(BMDVideoConnection)::bmdVideoConnectionHDMI) != 0))
99           Записывает в OutDeviceInfo.bCanDoCapture значение (VideoCapabilities & bmdDeviceSupportsCapture) != 0
100           Записывает в OutDeviceInfo.bCanDoPlayback значение (VideoCapabilities & bmdDeviceSupportsPlayback) != 0
105     Объявляет — int64_t SubDeviceCount = 0;
106     Записывает в Result значение Attributes->GetInt(ENUM(BMDDeckLinkAttributeID)::BMDDeckLinkNumberOfSubDevices, &SubDeviceCount)
107     Если (Result == S_OK)
109       Записывает в OutDeviceInfo.NumberOfSubDevices значение (uint32_t)SubDeviceCount
112     Объявляет — int64_t PersistenId = 0;
113     Записывает в Result значение Attributes->GetInt(ENUM(BMDDeckLinkAttributeID)::BMDDeckLinkPersistentID, &PersistenId)
114     Если (Result == S_OK)
116       Записывает в OutDeviceInfo.DevicePersistentId значение (uint32_t)PersistenId
119     Объявляет — int64_t ProfileId = 0;
120     Записывает в Result значение Attributes->GetInt(ENUM(BMDDeckLinkAttributeID)::BMDDeckLinkProfileID, &ProfileId)
121     Если (Result == S_OK)
123       Записывает в OutDeviceInfo.ProfileId значение (uint32_t)ProfileId
126     Объявляет — int64_t GroupPersistenId = 0;
127     Записывает в Result значение Attributes->GetInt(ENUM(BMDDeckLinkAttributeID)::BMDDeckLinkDeviceGroupID, &GroupPersistenId)
128     Если (Result == S_OK)
130       Записывает в OutDeviceInfo.DeviceGroupId значение (uint32_t)GroupPersistenId
133     Объявляет — int64_t SubDeviceIndex = 0;
134     Записывает в Result значение Attributes->GetInt(ENUM(BMDDeckLinkAttributeID)::BMDDeckLinkSubDeviceIndex, &SubDeviceIndex)
135     Если (Result == S_OK)
137       Записывает в OutDeviceInfo.SubDeviceIndex значение (uint32_t)SubDeviceIndex
140     Объявляет — int64_t Duplex = 0;
141     Записывает в Result значение Attributes->GetInt(BMDDeckLinkDuplex, &Duplex)
142     Если (Result == S_OK)
144       Записывает в OutDeviceInfo.bCanDoFullDuplex значение Duplex == bmdDuplexFull
147     Записывает в Result значение Attributes->GetFlag(BMDDeckLinkHasLTCTimecodeInput, &bSupported)
148     Если (Result == S_OK)
150       Записывает в OutDeviceInfo.bHasLTCTimecodeInput значение bSupported != 0
153     Записывает в Result значение Attributes->GetFlag(BMDDeckLinkSupportsInputFormatDetection, &bSupported)
154     Если (Result == S_OK)
156       Записывает в OutDeviceInfo.bCanAutoDetectInputFormat значение bSupported != 0
159     Записывает в Result значение Attributes->GetFlag(BMDDeckLinkSupportsInternalKeying, &bSupported)
160     Если (Result == S_OK)
162       Записывает в OutDeviceInfo.bSupportInternalKeying значение bSupported != 0
165     Записывает в Result значение Attributes->GetFlag(BMDDeckLinkSupportsExternalKeying, &bSupported)
166     Если (Result == S_OK)
168       Записывает в OutDeviceInfo.bSupportExternalKeying значение bSupported != 0
171     Записывает в OutDeviceInfo.bIsSupported значение true
173     Вызывает Attributes->Release()
174     Записывает в bSuccess значение true
177   Если (bSuccess)
179     Записывает в bSuccess значение false
182     Объявляет — IDeckLinkConfiguration* DeckLinkConfiguration = nullptr;
183     Записывает в Result значение DeckLink->QueryInterface(IID_IDeckLinkConfiguration, (void**)&DeckLinkConfiguration)
184     Если (Result == S_OK)
186       Объявляет — BOOL bCurrentValue = false;
189       Записывает в Result значение DeckLinkConfiguration->GetFlag(bmdDeckLinkConfigQuadLinkSDIVideoOutputSquareDivisionSplit, &bCurrentValue)
190       Если (Result == S_OK)
192         Записывает в OutDeviceInfo.bCanDoQuadSquareLink значение true
194       Записывает в bSuccess значение true
196       Вызывает DeckLinkConfiguration->Release()
201 Возвращает bSuccess
```

<a id="sym-432575"></a>

## BlackmagicDesign::Private::DeviceScanner::GetDevice

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.cpp, строка 204 · function

```
IDeckLink * BlackmagicDesign::Private::DeviceScanner::GetDevice(int32_t InDeviceIndex) const
```

AST · строки 204–212

```
206 Если (InDeviceIndex >= 1 && InDeviceIndex <= Devices.size())
208   Возвращает Devices[InDeviceIndex-1]
211 Возвращает nullptr
```

<a id="sym-432576"></a>

## BlackmagicDesign::Private::DeviceScanner::DeviceScanner

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.h, строка 19 · prototype

```
BlackmagicDesign::Private::DeviceScanner::DeviceScanner()
```

[Разбор связанной реализации](symbols-0433.md#sym-432570)

<a id="sym-432577"></a>

## BlackmagicDesign::Private::DeviceScanner::~DeviceScanner

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.h, строка 20 · prototype

```
BlackmagicDesign::Private::DeviceScanner::~DeviceScanner()
```

[Разбор связанной реализации](symbols-0433.md#sym-432571)

<a id="sym-432578"></a>

## BlackmagicDesign::Private::DeviceScanner::DeviceScanner

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.h, строка 22 · prototype

```
BlackmagicDesign::Private::DeviceScanner::DeviceScanner(const DeviceScanner &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-432579"></a>

## BlackmagicDesign::Private::DeviceScanner::operator =

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.h, строка 23 · prototype

```
DeviceScanner & BlackmagicDesign::Private::DeviceScanner::operator =(const DeviceScanner &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-432580"></a>

## BlackmagicDesign::Private::DeviceScanner::GetNumDevices

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.h, строка 25 · prototype

```
int32_t BlackmagicDesign::Private::DeviceScanner::GetNumDevices() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432572)

<a id="sym-432581"></a>

## BlackmagicDesign::Private::DeviceScanner::GetDeviceTextId

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.h, строка 26 · prototype

```
bool BlackmagicDesign::Private::DeviceScanner::GetDeviceTextId(int32_t InDeviceIndex,BlackmagicDesign::BlackmagicDeviceScanner::FormatedTextType & OutTextId) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432573)

<a id="sym-432582"></a>

## BlackmagicDesign::Private::DeviceScanner::GetDeviceInfo

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.h, строка 27 · prototype

```
bool BlackmagicDesign::Private::DeviceScanner::GetDeviceInfo(int32_t InDeviceIndex,BlackmagicDesign::BlackmagicDeviceScanner::DeviceInfo & OutDeviceInfo) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432574)

<a id="sym-432583"></a>

## BlackmagicDesign::Private::DeviceScanner::GetDevice

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicDeviceScanner.h, строка 30 · prototype

```
IDeckLink * BlackmagicDesign::Private::DeviceScanner::GetDevice(int32_t InDeviceIndex) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432575)

<a id="sym-432584"></a>

## BlackmagicDesign::Private::UniqueIdentifierGenerator::GenerateNextUniqueIdentifier

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 21 · function

```
FUniqueIdentifier BlackmagicDesign::Private::UniqueIdentifierGenerator::GenerateNextUniqueIdentifier()
```

AST · строки 21–29

```
23 Объявляет — int32_t NewId = CurrentId++;
24 Если (NewId == UniqueIdentifierGenerator::InvalidId)
26   Записывает в NewId значение CurrentId++
28 Возвращает FUniqueIdentifier(NewId)
```

<a id="sym-432585"></a>

## BlackmagicDesign::Private::Helpers::EPixelFormatToBMDPixelFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 33 · function

```
bool BlackmagicDesign::Private::Helpers::EPixelFormatToBMDPixelFormat(EPixelFormat InPixelFormat,BMDPixelFormat & OutPixelFormat)
```

AST с фрагментами · строки 33–41

```
35 Выбор ветви — switch (InPixelFormat)
37   Ветка EPixelFormat::pf_8Bits
37     Операция — OutPixelFormat = ENUM(BMDPixelFormat)::bmdFormat8BitYUV
37     Возвращает true
38   Ветка EPixelFormat::pf_10Bits
38     Операция — OutPixelFormat = ENUM(BMDPixelFormat)::bmdFormat10BitYUV
38     Возвращает true
40 Возвращает false
```

<a id="sym-432586"></a>

## BlackmagicDesign::Private::Helpers::ETimecodeFormatToBMDTimecodeFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 43 · function

```
bool BlackmagicDesign::Private::Helpers::ETimecodeFormatToBMDTimecodeFormat(ETimecodeFormat InTimecodeFormat,BMDTimecodeFormat & OutTimecodeFormat)
```

AST с фрагментами · строки 43–53

```
45 Выбор ветви — switch (InTimecodeFormat)
47   Ветка ETimecodeFormat::TCF_LTC
47     Операция — OutTimecodeFormat = ENUM(BMDTimecodeFormat)::bmdTimecodeRP188LTC
47     Возвращает true
48   Ветка ETimecodeFormat::TCF_VITC1
48     Операция — OutTimecodeFormat = ENUM(BMDTimecodeFormat)::bmdTimecodeRP188VITC1
48     Возвращает true
49   Ветка ETimecodeFormat::TCF_Auto
49     Операция — OutTimecodeFormat = ENUM(BMDTimecodeFormat)::bmdTimecodeRP188Any
49     Возвращает true
50   Ветка ETimecodeFormat::TCF_None
50     Возвращает false
52 Возвращает false
```

<a id="sym-432587"></a>

## BlackmagicDesign::Private::Helpers::BMDPixelFormatToEPixelFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 55 · function

```
bool BlackmagicDesign::Private::Helpers::BMDPixelFormatToEPixelFormat(BMDPixelFormat InPixelFormat,EPixelFormat & OutPixelFormat,EFullPixelFormat & OutFullPixelFormat)
```

AST с фрагментами · строки 55–67

```
57 Выбор ветви — switch (InPixelFormat)
59   Ветка ENUM(BMDPixelFormat)
59     Фрагмент с неоднозначным синтаксисом — :
59     Операция — bmdFormat8BitBGRA: OutPixelFormat = EPixelFormat::pf_8Bits;
59     Записывает в OutFullPixelFormat значение EFullPixelFormat::pf_8BitBGRA
59     Возвращает true
60   Ветка ENUM(BMDPixelFormat)
60     Фрагмент с неоднозначным синтаксисом — :
60     Операция — bmdFormat8BitYUV: OutPixelFormat = EPixelFormat::pf_8Bits;
60     Записывает в OutFullPixelFormat значение EFullPixelFormat::pf_8BitYUV
60     Возвращает true
61   Ветка ENUM(BMDPixelFormat)
61     Фрагмент с неоднозначным синтаксисом — :
61     Операция — bmdFormat10BitRGB: OutPixelFormat = EPixelFormat::pf_10Bits;
61     Записывает в OutFullPixelFormat значение EFullPixelFormat::pf_10BitRGB
61     Возвращает true
62   Ветка ENUM(BMDPixelFormat)
62     Фрагмент с неоднозначным синтаксисом — :
62     Операция — bmdFormat10BitRGBXLE: OutPixelFormat = EPixelFormat::pf_10Bits;
62     Записывает в OutFullPixelFormat значение EFullPixelFormat::pf_10BitRGBXLE
62     Возвращает true
63   Ветка ENUM(BMDPixelFormat)
63     Фрагмент с неоднозначным синтаксисом — :
63     Операция — bmdFormat10BitYUV: OutPixelFormat = EPixelFormat::pf_10Bits;
63     Записывает в OutFullPixelFormat значение EFullPixelFormat::pf_10BitYUV
63     Возвращает true
64   Ветка ENUM(BMDPixelFormat)
64     Фрагмент с неоднозначным синтаксисом — :
64     Операция — bmdFormat10BitRGBX: OutPixelFormat = EPixelFormat::pf_10Bits;
64     Записывает в OutFullPixelFormat значение EFullPixelFormat::pf_10BitRGBX
64     Возвращает true
66 Возвращает false
```

<a id="sym-432588"></a>

## BlackmagicDesign::Private::Helpers::EFieldDominanceToBMDFieldDominance

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 69 · function

```
bool BlackmagicDesign::Private::Helpers::EFieldDominanceToBMDFieldDominance(EFieldDominance InFieldDominance,BMDFieldDominance & OutFieldDominance)
```

AST с фрагментами · строки 69–78

```
71 Выбор ветви — switch (InFieldDominance)
73   Ветка EFieldDominance::Progressive
73     Операция — OutFieldDominance = ENUM(BMDFieldDominance)::bmdProgressiveFrame
73     Возвращает true
74   Ветка EFieldDominance::Interlaced
74     Операция — OutFieldDominance = ENUM(BMDFieldDominance)::bmdLowerFieldFirst
74     Возвращает true
75   Ветка EFieldDominance::ProgressiveSegmentedFrame
75     Операция — OutFieldDominance = ENUM(BMDFieldDominance)::bmdProgressiveSegmentedFrame
75     Возвращает true
77 Возвращает false
```

<a id="sym-432589"></a>

## BlackmagicDesign::Private::Helpers::BMDFieldDominanceToEFieldDominance

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 80 · function

```
bool BlackmagicDesign::Private::Helpers::BMDFieldDominanceToEFieldDominance(BMDFieldDominance InFieldDominance,EFieldDominance & OutFieldDominance)
```

AST с фрагментами · строки 80–90

```
82 Выбор ветви — switch (InFieldDominance)
84   Ветка ENUM(BMDFieldDominance)
84     Фрагмент с неоднозначным синтаксисом — :
84     Операция — bmdLowerFieldFirst: OutFieldDominance = EFieldDominance::Interlaced;
84     Возвращает true
85   Ветка ENUM(BMDFieldDominance)
85     Фрагмент с неоднозначным синтаксисом — :
85     Операция — bmdUpperFieldFirst: OutFieldDominance = EFieldDominance::Interlaced;
85     Возвращает true
86   Ветка ENUM(BMDFieldDominance)
86     Фрагмент с неоднозначным синтаксисом — :
86     Операция — bmdProgressiveFrame: OutFieldDominance = EFieldDominance::Progressive;
86     Возвращает true
87   Ветка ENUM(BMDFieldDominance)
87     Фрагмент с неоднозначным синтаксисом — :
87     Операция — bmdProgressiveSegmentedFrame: OutFieldDominance = EFieldDominance::ProgressiveSegmentedFrame;
87     Возвращает true
89 Возвращает false
```

<a id="sym-432590"></a>

## BlackmagicDesign::Private::Helpers::Is8Bits

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 92 · function

```
bool BlackmagicDesign::Private::Helpers::Is8Bits(EPixelFormat InPixelFormat)
```

Результат определяет оператор == для левого операнда InPixelFormat и правого операнда EPixelFormat::pf_8Bits.

AST · строки 92–95

```
94 Возвращает InPixelFormat == EPixelFormat::pf_8Bits
```

<a id="sym-432591"></a>

## BlackmagicDesign::Private::Helpers::Is8Bits

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 97 · function

```
bool BlackmagicDesign::Private::Helpers::Is8Bits(BMDPixelFormat InPixelFormat)
```

AST с фрагментами · строки 97–102

```
99 Возвращает InPixelFormat == ENUM(BMDPixelFormat)::bmdFormat8BitYUV || InPixelFormat == ENUM(BMDPixelFormat)::bmdFormat8BitARGB || InPixelFormat == ENUM(BMDPixelFormat)::bmdFormat8BitBGRA
```

<a id="sym-432592"></a>

## BlackmagicDesign::Private::Helpers::Is10Bits

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 104 · function

```
bool BlackmagicDesign::Private::Helpers::Is10Bits(EPixelFormat InPixelFormat)
```

Результат определяет оператор == для левого операнда InPixelFormat и правого операнда EPixelFormat::pf_10Bits.

AST · строки 104–107

```
106 Возвращает InPixelFormat == EPixelFormat::pf_10Bits
```

<a id="sym-432593"></a>

## BlackmagicDesign::Private::Helpers::Is10Bits

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 109 · function

```
bool BlackmagicDesign::Private::Helpers::Is10Bits(BMDPixelFormat InPixelFormat)
```

AST с фрагментами · строки 109–115

```
111 Возвращает InPixelFormat == ENUM(BMDPixelFormat)::bmdFormat10BitYUV || InPixelFormat == ENUM(BMDPixelFormat)::bmdFormat10BitRGB || InPixelFormat == ENUM(BMDPixelFormat)::bmdFormat10BitRGBXLE || InPixelFormat == ENUM(BMDPixelFormat)::bmdFormat10BitRGBX
```

<a id="sym-432594"></a>

## BlackmagicDesign::Private::Helpers::IsYUV

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 117 · function

```
bool BlackmagicDesign::Private::Helpers::IsYUV(BMDPixelFormat InPixelFormat)
```

AST с фрагментами · строки 117–120

```
119 Возвращает InPixelFormat == ENUM(BMDPixelFormat)::bmdFormat8BitYUV || InPixelFormat == ENUM(BMDPixelFormat)::bmdFormat10BitYUV
```

<a id="sym-432595"></a>

## BlackmagicDesign::Private::Helpers::IsSDFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 123 · function

```
bool BlackmagicDesign::Private::Helpers::IsSDFormat(const BMDDisplayMode InMode)
```

AST с фрагментами · строки 123–129

```
125 Возвращает InMode == ENUM(BMDDisplayMode)::bmdModeNTSC || InMode == ENUM(BMDDisplayMode)::bmdModeNTSC2398 || InMode == ENUM(BMDDisplayMode)::bmdModePAL || InMode == ENUM(BMDDisplayMode)::bmdModePALp
```

<a id="sym-432596"></a>

## BlackmagicDesign::Private::Helpers::IsHDFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 131 · function

```
bool BlackmagicDesign::Private::Helpers::IsHDFormat(const BMDDisplayMode InMode)
```

AST с фрагментами · строки 131–147

```
133 Возвращает InMode == ENUM(BMDDisplayMode)::bmdModeHD1080p2398 || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080p24 || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080p25 || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080p2997 || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080p30 || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080p50 || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080p5994 || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080p6000 || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080i50 || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080i5994 || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080i6000 || InMode == ENUM(BMDDisplayMode)::bmdModeHD720p50 || InMode == ENUM(BMDDisplayMode)::bmdModeHD720p5994 || InMode == ENUM(BMDDisplayMode)::bmdModeHD720p60
```

<a id="sym-432597"></a>

## BlackmagicDesign::Private::Helpers::Is2kFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 149 · function

```
bool BlackmagicDesign::Private::Helpers::Is2kFormat(const BMDDisplayMode InMode)
```

AST с фрагментами · строки 149–162

```
151 Возвращает InMode == ENUM(BMDDisplayMode)::bmdMode2k2398 || InMode == ENUM(BMDDisplayMode)::bmdMode2k24 || InMode == ENUM(BMDDisplayMode)::bmdMode2k25 || InMode == ENUM(BMDDisplayMode)::bmdMode2kDCI2398 || InMode == ENUM(BMDDisplayMode)::bmdMode2kDCI24 || InMode == ENUM(BMDDisplayMode)::bmdMode2kDCI25 || InMode == ENUM(BMDDisplayMode)::bmdMode2kDCI2997 || InMode == ENUM(BMDDisplayMode)::bmdMode2kDCI30 || InMode == ENUM(BMDDisplayMode)::bmdMode2kDCI50 || InMode == ENUM(BMDDisplayMode)::bmdMode2kDCI5994 || InMode == ENUM(BMDDisplayMode)::bmdMode2kDCI60
```

<a id="sym-432598"></a>

## BlackmagicDesign::Private::Helpers::Is4kFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 164 · function

```
bool BlackmagicDesign::Private::Helpers::Is4kFormat(const BMDDisplayMode InMode)
```

AST с фрагментами · строки 164–182

```
166 Возвращает InMode == ENUM(BMDDisplayMode)::bmdMode4K2160p2398 || InMode == ENUM(BMDDisplayMode)::bmdMode4K2160p24 || InMode == ENUM(BMDDisplayMode)::bmdMode4K2160p25 || InMode == ENUM(BMDDisplayMode)::bmdMode4K2160p2997 || InMode == ENUM(BMDDisplayMode)::bmdMode4K2160p30 || InMode == ENUM(BMDDisplayMode)::bmdMode4K2160p50 || InMode == ENUM(BMDDisplayMode)::bmdMode4K2160p5994 || InMode == ENUM(BMDDisplayMode)::bmdMode4K2160p60 || InMode == ENUM(BMDDisplayMode)::bmdMode4kDCI2398 || InMode == ENUM(BMDDisplayMode)::bmdMode4kDCI24 || InMode == ENUM(BMDDisplayMode)::bmdMode4kDCI25 || InMode == ENUM(BMDDisplayMode)::bmdMode4kDCI2997 || InMode == ENUM(BMDDisplayMode)::bmdMode4kDCI30 || InMode == ENUM(BMDDisplayMode)::bmdMode4kDCI50 || InMode == ENUM(BMDDisplayMode)::bmdMode4kDCI5994 || InMode == ENUM(BMDDisplayMode)::bmdMode4kDCI60
```

<a id="sym-432599"></a>

## BlackmagicDesign::Private::Helpers::Is8kFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 184 · function

```
bool BlackmagicDesign::Private::Helpers::Is8kFormat(const BMDDisplayMode InMode)
```

AST с фрагментами · строки 184–202

```
186 Возвращает InMode == ENUM(BMDDisplayMode)::bmdMode8K4320p2398 || InMode == ENUM(BMDDisplayMode)::bmdMode8K4320p24 || InMode == ENUM(BMDDisplayMode)::bmdMode8K4320p25 || InMode == ENUM(BMDDisplayMode)::bmdMode8K4320p2997 || InMode == ENUM(BMDDisplayMode)::bmdMode8K4320p30 || InMode == ENUM(BMDDisplayMode)::bmdMode8K4320p50 || InMode == ENUM(BMDDisplayMode)::bmdMode8K4320p5994 || InMode == ENUM(BMDDisplayMode)::bmdMode8K4320p60 || InMode == ENUM(BMDDisplayMode)::bmdMode8kDCI2398 || InMode == ENUM(BMDDisplayMode)::bmdMode8kDCI24 || InMode == ENUM(BMDDisplayMode)::bmdMode8kDCI25 || InMode == ENUM(BMDDisplayMode)::bmdMode8kDCI2997 || InMode == ENUM(BMDDisplayMode)::bmdMode8kDCI30 || InMode == ENUM(BMDDisplayMode)::bmdMode8kDCI50 || InMode == ENUM(BMDDisplayMode)::bmdMode8kDCI5994 || InMode == ENUM(BMDDisplayMode)::bmdMode8kDCI60
```

<a id="sym-432600"></a>

## BlackmagicDesign::Private::Helpers::IsInterlacedDisplayMode

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 204 · function

```
bool BlackmagicDesign::Private::Helpers::IsInterlacedDisplayMode(const BMDDisplayMode InMode)
```

AST с фрагментами · строки 204–211

```
206 Возвращает InMode == ENUM(BMDDisplayMode)::bmdModeNTSC || InMode == ENUM(BMDDisplayMode)::bmdModePAL || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080i50 || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080i5994 || InMode == ENUM(BMDDisplayMode)::bmdModeHD1080i6000
```

<a id="sym-432601"></a>

## BlackmagicDesign::Private::Helpers::BlockForAmountOfTime

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 213 · function

```
void BlackmagicDesign::Private::Helpers::BlockForAmountOfTime(float InSeconds)
```

AST · строки 213–247

```
215 Объявляет — std::chrono::nanoseconds TimeToWait = std::chrono::nanoseconds(int64_t(InSeconds * 1000.0f * 1000.0f * 1000.0f));
216 Объявляет — const std::chrono::nanoseconds WhileThreshold = std::chrono::nanoseconds(100 * 1000);
217 Объявляет — const std::chrono::nanoseconds SleepZeroThreshold = std::chrono::nanoseconds(5 * 1000 * 1000);
219 Если (TimeToWait < std::chrono::nanoseconds(100))
221   Завершает вызов без значения
224 Если (TimeToWait > SleepZeroThreshold)
226   Объявляет — const std::chrono::nanoseconds SleepFor = TimeToWait - SleepZeroThreshold;
227   Вызывает std::this_thread::sleep_for(SleepFor)
228   Обновляет TimeToWait операцией -= с SleepFor
232 Если (TimeToWait > WhileThreshold)
234   Объявляет — const std::chrono::nanoseconds SleepFor = TimeToWait - WhileThreshold;
235   Объявляет — std::chrono::high_resolution_clock::time_point TargetTime = std::chrono::high_resolution_clock::now() + (SleepFor);
236   Цикл с условием — while (std::chrono::high_resolution_clock::now() < TargetTime)
238     Вызывает std::this_thread::sleep_for(std::chrono::seconds(0))
241   Обновляет TimeToWait операцией -= с SleepFor
245 Объявляет — const std::chrono::high_resolution_clock::time_point TargetTime = std::chrono::high_resolution_clock::now() + TimeToWait;
246 Цикл с условием — while (std::chrono::high_resolution_clock::now() < TargetTime)
246   Операция — ;
```

<a id="sym-432602"></a>

## BlackmagicDesign::Private::Helpers::GetDeviceForIndex

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 249 · function

```
IDeckLink * BlackmagicDesign::Private::Helpers::GetDeviceForIndex(int32_t InIndex)
```

AST · строки 249–278

```
251 Объявляет — IDeckLink* FoundDevice = nullptr;
254 Объявляет — IDeckLinkIterator* DeckLinkIterator = BlackmagicPlatform::CreateDeckLinkIterator();
256 Если (DeckLinkIterator)
259   Объявляет — IDeckLink* DeckLinkItt = nullptr;
260   Объявляет — int32_t Index = 1;
261   Цикл — for (; (DeckLinkIterator->Next(&DeckLinkItt) == S_OK); ++Index)
263     Если (Index == InIndex)
265       Записывает в FoundDevice значение DeckLinkItt
266       Выходит из ближайшего цикла или switch — break;
268     Иначе
270       Вызывает DeckLinkItt->Release()
274   Вызывает BlackmagicPlatform::DestroyDeckLinkIterator(DeckLinkIterator)
277 Возвращает FoundDevice
```

<a id="sym-432603"></a>

## BlackmagicDesign::Private::Helpers::GetDeviceForIdentifier

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 280 · function

```
IDeckLink * BlackmagicDesign::Private::Helpers::GetDeviceForIdentifier(int64_t InIdentifier)
```

AST с фрагментами · строки 280–319

```
282 Объявляет — IDeckLink* FoundDevice = nullptr;
285 Объявляет — IDeckLinkIterator* DeckLinkIterator = BlackmagicPlatform::CreateDeckLinkIterator();
287 Если (DeckLinkIterator)
290   Объявляет — IDeckLink* DeckLinkItt = nullptr;
291   Объявляет — int32_t Index = 1;
292   Цикл — for (; (DeckLinkIterator->Next(&DeckLinkItt) == S_OK); ++Index)
294     Объявляет — ReferencePtr<IDeckLinkProfileAttributes> DeckLinkAttributes;
295     Объявляет — HRESULT Result = DeckLinkItt->QueryInterface(IID_IDeckLinkProfileAttributes, (void**)&DeckLinkAttributes);
296     Если (Result != S_OK)
298       Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not obtain the IDeckLinkAttributes interface looking for device identifier '%lld' - result = %08x.", InIdentifier, Result)
299       Выходит из ближайшего цикла или switch — break;
302     Объявляет — int64_t PersistenId = 0;
303     Вызывает DeckLinkAttributes->GetInt(ENUM(BMDDeckLinkAttributeID)::BMDDeckLinkPersistentID, &PersistenId)
304     Если (PersistenId == InIdentifier)
306       Записывает в FoundDevice значение DeckLinkItt
307       Выходит из ближайшего цикла или switch — break;
309     Иначе
311       Вызывает DeckLinkItt->Release()
315   Вызывает BlackmagicPlatform::DestroyDeckLinkIterator(DeckLinkIterator)
318 Возвращает FoundDevice
```

<a id="sym-432604"></a>

## BlackmagicDesign::Private::Helpers::AdjustTimecodeForUE

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 321 · function

```
FTimecode BlackmagicDesign::Private::Helpers::AdjustTimecodeForUE(const FFormatInfo & InFormatInfo,const FTimecode & InTimecode,const FTimecode & InPreviousTimecode)
```

AST · строки 321–338

```
323 Объявляет — FTimecode AdjustedTimecode = InTimecode;
326 Объявляет — const int32_t FrameRate = InFormatInfo.FrameRateNumerator / InFormatInfo.FrameRateDenominator;
327 Если (FrameRate > 30 || InFormatInfo.FieldDominance == EFieldDominance::Interlaced)
329   Обновляет AdjustedTimecode.Frames операцией *= с 2
332 Если ((InPreviousTimecode == InTimecode))
334   Операция — ++AdjustedTimecode.Frames
337 Возвращает AdjustedTimecode
```

<a id="sym-432605"></a>

## BlackmagicDesign::Private::Helpers::AdjustTimecodeFromUE

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.cpp, строка 340 · function

```
BlackmagicDesign::FTimecode BlackmagicDesign::Private::Helpers::AdjustTimecodeFromUE(const FFormatInfo & InFormatInfo,const FTimecode & InTimecode)
```

AST · строки 340–350

```
342 Объявляет — FTimecode AdjustedTimecode = InTimecode;
343 Объявляет — const int32_t FrameRate = InFormatInfo.FrameRateNumerator / InFormatInfo.FrameRateDenominator;
344 Если (FrameRate > 30 || InFormatInfo.FieldDominance == EFieldDominance::Interlaced)
346   Обновляет AdjustedTimecode.Frames операцией /= с 2
349 Возвращает AdjustedTimecode
```

<a id="sym-432606"></a>

## BlackmagicDesign::Private::UniqueIdentifierGenerator::GenerateNextUniqueIdentifier

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 20 · prototype

```
FUniqueIdentifier BlackmagicDesign::Private::UniqueIdentifierGenerator::GenerateNextUniqueIdentifier()
```

[Разбор связанной реализации](symbols-0433.md#sym-432584)

<a id="sym-432607"></a>

## BlackmagicDesign::Private::Helpers::EPixelFormatToBMDPixelFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 28 · prototype

```
bool BlackmagicDesign::Private::Helpers::EPixelFormatToBMDPixelFormat(EPixelFormat InPixelFormat,BMDPixelFormat & OutPixelFormat)
```

[Разбор связанной реализации](symbols-0433.md#sym-432585)

<a id="sym-432608"></a>

## BlackmagicDesign::Private::Helpers::ETimecodeFormatToBMDTimecodeFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 29 · prototype

```
bool BlackmagicDesign::Private::Helpers::ETimecodeFormatToBMDTimecodeFormat(ETimecodeFormat InTimecodeFormat,BMDTimecodeFormat & OutTimecodeFormat)
```

[Разбор связанной реализации](symbols-0433.md#sym-432586)

<a id="sym-432609"></a>

## BlackmagicDesign::Private::Helpers::BMDPixelFormatToEPixelFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 30 · prototype

```
bool BlackmagicDesign::Private::Helpers::BMDPixelFormatToEPixelFormat(BMDPixelFormat InPixelFormat,EPixelFormat & OutPixelFormat,EFullPixelFormat & OutFullPixelFormat)
```

[Разбор связанной реализации](symbols-0433.md#sym-432587)

<a id="sym-432610"></a>

## BlackmagicDesign::Private::Helpers::EFieldDominanceToBMDFieldDominance

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 31 · prototype

```
bool BlackmagicDesign::Private::Helpers::EFieldDominanceToBMDFieldDominance(EFieldDominance InFieldDominance,BMDFieldDominance & OutFieldDominance)
```

[Разбор связанной реализации](symbols-0433.md#sym-432588)

<a id="sym-432611"></a>

## BlackmagicDesign::Private::Helpers::BMDFieldDominanceToEFieldDominance

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 32 · prototype

```
bool BlackmagicDesign::Private::Helpers::BMDFieldDominanceToEFieldDominance(BMDFieldDominance InFieldDominance,EFieldDominance & OutFieldDominance)
```

[Разбор связанной реализации](symbols-0433.md#sym-432589)

<a id="sym-432612"></a>

## BlackmagicDesign::Private::Helpers::Is8Bits

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 33 · prototype

```
bool BlackmagicDesign::Private::Helpers::Is8Bits(BMDPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0433.md#sym-432591)

<a id="sym-432613"></a>

## BlackmagicDesign::Private::Helpers::Is8Bits

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 34 · prototype

```
bool BlackmagicDesign::Private::Helpers::Is8Bits(EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0433.md#sym-432590)

<a id="sym-432614"></a>

## BlackmagicDesign::Private::Helpers::Is10Bits

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 35 · prototype

```
bool BlackmagicDesign::Private::Helpers::Is10Bits(BMDPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0433.md#sym-432593)

<a id="sym-432615"></a>

## BlackmagicDesign::Private::Helpers::Is10Bits

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 36 · prototype

```
bool BlackmagicDesign::Private::Helpers::Is10Bits(EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0433.md#sym-432592)

<a id="sym-432616"></a>

## BlackmagicDesign::Private::Helpers::IsYUV

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 37 · prototype

```
bool BlackmagicDesign::Private::Helpers::IsYUV(BMDPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0433.md#sym-432594)

<a id="sym-432617"></a>

## BlackmagicDesign::Private::Helpers::IsSDFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 38 · prototype

```
bool BlackmagicDesign::Private::Helpers::IsSDFormat(const BMDDisplayMode InMode)
```

[Разбор связанной реализации](symbols-0433.md#sym-432595)

<a id="sym-432618"></a>

## BlackmagicDesign::Private::Helpers::IsHDFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 39 · prototype

```
bool BlackmagicDesign::Private::Helpers::IsHDFormat(const BMDDisplayMode InMode)
```

[Разбор связанной реализации](symbols-0433.md#sym-432596)

<a id="sym-432619"></a>

## BlackmagicDesign::Private::Helpers::Is2kFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 40 · prototype

```
bool BlackmagicDesign::Private::Helpers::Is2kFormat(const BMDDisplayMode InMode)
```

[Разбор связанной реализации](symbols-0433.md#sym-432597)

<a id="sym-432620"></a>

## BlackmagicDesign::Private::Helpers::Is4kFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 41 · prototype

```
bool BlackmagicDesign::Private::Helpers::Is4kFormat(const BMDDisplayMode InMode)
```

[Разбор связанной реализации](symbols-0433.md#sym-432598)

<a id="sym-432621"></a>

## BlackmagicDesign::Private::Helpers::Is8kFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 42 · prototype

```
bool BlackmagicDesign::Private::Helpers::Is8kFormat(const BMDDisplayMode InMode)
```

[Разбор связанной реализации](symbols-0433.md#sym-432599)

<a id="sym-432622"></a>

## BlackmagicDesign::Private::Helpers::IsInterlacedDisplayMode

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 43 · prototype

```
bool BlackmagicDesign::Private::Helpers::IsInterlacedDisplayMode(const BMDDisplayMode InMode)
```

[Разбор связанной реализации](symbols-0433.md#sym-432600)

<a id="sym-432623"></a>

## BlackmagicDesign::Private::Helpers::BlockForAmountOfTime

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 44 · prototype

```
void BlackmagicDesign::Private::Helpers::BlockForAmountOfTime(float InSeconds)
```

[Разбор связанной реализации](symbols-0433.md#sym-432601)

<a id="sym-432624"></a>

## BlackmagicDesign::Private::Helpers::GetDeviceForIndex

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 47 · prototype

```
IDeckLink * BlackmagicDesign::Private::Helpers::GetDeviceForIndex(int32_t InIndex)
```

[Разбор связанной реализации](symbols-0433.md#sym-432602)

Комментарий исходника

```
Returned DeckLink pointer must be released by the caller
```

<a id="sym-432625"></a>

## BlackmagicDesign::Private::Helpers::GetDeviceForIdentifier

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 48 · prototype

```
IDeckLink * BlackmagicDesign::Private::Helpers::GetDeviceForIdentifier(int64_t InIdentifier)
```

[Разбор связанной реализации](symbols-0433.md#sym-432603)

<a id="sym-432626"></a>

## BlackmagicDesign::Private::Helpers::AdjustTimecodeForUE

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 50 · prototype

```
FTimecode BlackmagicDesign::Private::Helpers::AdjustTimecodeForUE(const FFormatInfo & InFormatInfo,const FTimecode & InTimecode,const FTimecode & InPreviousTimecode)
```

[Разбор связанной реализации](symbols-0433.md#sym-432604)

<a id="sym-432627"></a>

## BlackmagicDesign::Private::Helpers::AdjustTimecodeFromUE

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicHelper.h, строка 51 · prototype

```
FTimecode BlackmagicDesign::Private::Helpers::AdjustTimecodeFromUE(const FFormatInfo & InFormatInfo,const FTimecode & InTimecode)
```

[Разбор связанной реализации](symbols-0433.md#sym-432605)

<a id="sym-432628"></a>

## BlackmagicDesign::Private::GetTimecodeFormatName

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 39 · function

```
const ANSICHAR * BlackmagicDesign::Private::GetTimecodeFormatName(ETimecodeFormat InTimecodeFormat)
```

AST · строки 39–49

```
41 Выбор ветви — switch (InTimecodeFormat)
43   Ветка ETimecodeFormat::TCF_LTC
43     Возвращает "LTC"
44   Ветка ETimecodeFormat::TCF_VITC1
44     Возвращает "VITC1"
45   Ветка ETimecodeFormat::TCF_Auto
45     Возвращает "Auto"
46   Ветка ETimecodeFormat::TCF_None
46     Возвращает "None"
48 Возвращает "Unknown"
```

<a id="sym-432629"></a>

## BlackmagicDesign::Private::FSampleBufferHolder::FSampleBufferHolder

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 55 · function

```
BlackmagicDesign::Private::FSampleBufferHolder::FSampleBufferHolder(IUnknown * InObject)
```

AST · строки 55–62

```
56 Инициализирует — : Object(InObject)
58 Если (Object)
60   Вызывает Object->AddRef()
```

<a id="sym-432630"></a>

## BlackmagicDesign::Private::FSampleBufferHolder::~FSampleBufferHolder

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 64 · function

```
BlackmagicDesign::Private::FSampleBufferHolder::~FSampleBufferHolder()
```

AST · строки 64–70

```
66 Если (Object)
68   Вызывает Object->Release()
```

<a id="sym-432631"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::FInputChannelNotificationCallback

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 77 · function

```
BlackmagicDesign::Private::FInputChannelNotificationCallback::FInputChannelNotificationCallback(FInputChannel * InOwner,IDeckLinkInput * InDeckLinkInput,IDeckLinkStatus * InDeckLinkStatus)
```

AST · строки 77–85

```
78 Инициализирует — : InputChannel(InOwner) , DeckLinkInput(InDeckLinkInput) , DeckLinkStatus(InDeckLinkStatus) , RefCount(1) , FrameNumber(0) , HDRLogCount(0)
84 Пустое тело функции.
```

<a id="sym-432632"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::QueryInterface

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 87 · function

```
HRESULT BlackmagicDesign::Private::FInputChannelNotificationCallback::QueryInterface(REFIID iid,LPVOID * ppv)
```

AST · строки 87–90

```
89 Возвращает E_NOINTERFACE
```

<a id="sym-432633"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::AddRef

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 92 · function

```
ULONG BlackmagicDesign::Private::FInputChannelNotificationCallback::AddRef()
```

AST · строки 92–95

```
94 Возвращает ++RefCount
```

<a id="sym-432634"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::Release

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 97 · function

```
ULONG BlackmagicDesign::Private::FInputChannelNotificationCallback::Release()
```

AST · строки 97–105

```
99 Операция — --RefCount
100 Если (RefCount == 0)
102   Операция — delete this
104 Возвращает RefCount
```

<a id="sym-432635"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::VideoInputFormatChanged

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 107 · function

```
HRESULT BlackmagicDesign::Private::FInputChannelNotificationCallback::VideoInputFormatChanged(BMDVideoInputFormatChangedEvents InNotificationEvents,IDeckLinkDisplayMode * InNewDisplayMode,BMDDetectedVideoInputFormatFlags InDetectedSignalFlags)
```

AST · строки 107–220

```
109 Вызывает check(InputChannel)
111 Объявляет — bool bProcessFormatChanged = false;
112 Если ((InNotificationEvents & bmdVideoInputDisplayModeChanged) != 0)
115   Если (InNewDisplayMode->GetDisplayMode() != InputChannel->DisplayMode)
117     Объявляет — std::string DisplayModeName = BlackmagicPlatform::GetName(InNewDisplayMode);
118     Если (DisplayModeName.empty())
120       Объявляет — static std::string InvalidName = "<invalid name>";
121       Записывает в DisplayModeName значение InvalidName
124     Вызывает UE_LOGF(LogBlackmagicCore, Display,"The video input format changed on the device '%d'. The new display mode is '%s'", InputChannel->ChannelInfo.DeviceIndex, DisplayModeName.c_str())
125     Записывает в bProcessFormatChanged значение true
129 Если ((InNotificationEvents & bmdVideoInputColorspaceChanged) != 0)
133   Если ((InDetectedSignalFlags & bmdDetectedVideoInputYCbCr422) == 0)
135     Записывает в bProcessFormatChanged значение true
138     Если (bHasProcessedVideoInput)
140       Вызывает UE_LOGF(LogBlackmagicCore, Display,"The color space have changed on the device '%d'. Only YUV is supported.", InputChannel->ChannelInfo.DeviceIndex)
142       Если (InDetectedSignalFlags == bmdDetectedVideoInputYCbCr422)
144         Вызывает UE_LOGF(LogBlackmagicCore, Display,"VideoInputYCbCr422")
146       Если (InDetectedSignalFlags == bmdDetectedVideoInputRGB444)
148         Вызывает UE_LOGF(LogBlackmagicCore, Display,"VideoInputRGB444")
157 Объявляет — EFieldDominance NewFieldDominance = EFieldDominance::Progressive;
158 Если (!Helpers::BMDFieldDominanceToEFieldDominance(InNewDisplayMode->GetFieldDominance(), NewFieldDominance))
160   Возвращает RS_VideoInputFormatChanged_BMDFieldDominanceToEFieldDominance
163 Если ((InNotificationEvents & bmdVideoInputFieldDominanceChanged) != 0)
166   Если (NewFieldDominance != InputChannel->ChannelOptions.FormatInfo.FieldDominance && (NewFieldDominance == EFieldDominance::ProgressiveSegmentedFrame && InputChannel->ChannelOptions.FormatInfo.FieldDominance != EFieldDominance::Progressive))
169     Вызывает UE_LOGF(LogBlackmagicCore, Display,"The FieldDominance have changed on the device '%d'.", InputChannel->ChannelInfo.DeviceIndex)
170     Записывает в bProcessFormatChanged значение true
174 Если (bProcessFormatChanged)
176   Объявляет — FFormatInfo FormatInfo;
177   Записывает в FormatInfo.DisplayMode значение InNewDisplayMode->GetDisplayMode()
180   Объявляет — BMDTimeValue Denominator;
181   Объявляет — BMDTimeScale Numerator;
182   Объявляет — HRESULT Result = InNewDisplayMode->GetFrameRate(&Denominator, &Numerator);
183   Если (Result != S_OK || Denominator == 0)
185     Возвращает RS_VideoInputFormatChanged_GetFrameRate
188   Записывает в FormatInfo.FrameRateNumerator значение (uint32_t)Numerator
189   Записывает в FormatInfo.FrameRateDenominator значение (uint32_t)Denominator
191   Записывает в FormatInfo.Width значение InNewDisplayMode->GetWidth()
192   Записывает в FormatInfo.Height значение InNewDisplayMode->GetHeight()
193   Записывает в FormatInfo.FieldDominance значение NewFieldDominance
196   Записывает в InputChannel->ChannelOptions.FormatInfo.FrameRateNumerator значение (uint32_t)Numerator
197   Записывает в InputChannel->ChannelOptions.FormatInfo.FrameRateDenominator значение (uint32_t)Denominator
198   Записывает в InputChannel->ChannelOptions.FormatInfo.Width значение FormatInfo.Width
199   Записывает в InputChannel->ChannelOptions.FormatInfo.Height значение FormatInfo.Height
200   Записывает в InputChannel->ChannelOptions.FormatInfo.FieldDominance значение FormatInfo.FieldDominance
201   Записывает в InputChannel->ChannelOptions.FormatInfo.DisplayMode значение InNewDisplayMode->GetDisplayMode()
203   Если (InputChannel->ChannelOptions.bAutoDetect || InputChannel->ChannelOptions.TimecodeFormat == ETimecodeFormat::TCF_Auto)
205     Записывает в InputChannel->DisplayMode значение InNewDisplayMode->GetDisplayMode()
206     Вызывает InputChannel->Reinitialize()
209   Объявляет — std::lock_guard<std::mutex> Lock(InputChannel->ListenerMutex);
210   Перебор — for (FInputChannel::FListener& Listener : InputChannel->Listeners)
212     Записывает в Listener.Option.FormatInfo значение InputChannel->ChannelOptions.FormatInfo
213     Вызывает Listener.Callback->OnFrameFormatChanged(FormatInfo)
217 Записывает в HDRLogCount значение 0
219 Возвращает S_OK
```

<a id="sym-432636"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::VideoInputFrameArrived

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 222 · function

```
HRESULT BlackmagicDesign::Private::FInputChannelNotificationCallback::VideoInputFrameArrived(IDeckLinkVideoInputFrame * InVideoFrame,IDeckLinkAudioInputPacket * InAudioPacket)
```

AST с фрагментами · строки 222–384

```
224 Вызывает check(InputChannel)
226 Объявляет — IInputEventCallback::FFrameReceivedInfo FrameInfo;
228 Если (InVideoFrame)
230   Операция — ++FrameNumber
231   Записывает в FrameInfo.FrameNumber значение FrameNumber
233   Записывает в FrameInfo.bHasInputSource значение (InVideoFrame->GetFlags() & bmdFrameHasNoInputSource) == 0
235   Объявляет — IDeckLinkTimecode* DeckLinkTimecode = nullptr;
236   Если (InputChannel->ReadTimecodeCounter > 0)
238     Объявляет — HRESULT Result = S_FALSE;
239     Записывает в Result значение InVideoFrame->GetTimecode(InputChannel->DeviceTimecodeFormat, &DeckLinkTimecode)
240     Если (Result == S_FALSE && InputChannel->DeviceTimecodeFormat == ENUM(BMDTimecodeFormat)::bmdTimecodeRP188VITC1)
243       Записывает в Result значение InVideoFrame->GetTimecode(ENUM(BMDTimecodeFormat)::bmdTimecodeRP188VITC2, &DeckLinkTimecode)
246     Записывает в FrameInfo.bHaveTimecode значение (Result == S_OK && DeckLinkTimecode)
247     Если (FrameInfo.bHaveTimecode)
249       Объявляет — unsigned char Hours, Minutes, Seconds, Frames;
250       Если (DeckLinkTimecode->GetComponents(&Hours, &Minutes, &Seconds, &Frames) != S_OK)
252         Возвращает RS_VideoInputFrameArrived_GetComponents
255       Объявляет — FTimecode ReadTimecode;
256       Записывает в ReadTimecode.Hours значение Hours
257       Записывает в ReadTimecode.Minutes значение Minutes
258       Записывает в ReadTimecode.Seconds значение Seconds
259       Записывает в ReadTimecode.Frames значение Frames
260       Записывает в ReadTimecode.bIsDropFrame значение (DeckLinkTimecode->GetFlags() & bmdTimecodeIsDropFrame) == bmdTimecodeIsDropFrame
261       Вызывает DeckLinkTimecode->Release()
263       Записывает в FrameInfo.Timecode значение Helpers::AdjustTimecodeForUE(InputChannel->ChannelOptions.FormatInfo, ReadTimecode, InputChannel->PreviousReceivedTimecode)
264       Записывает в InputChannel->PreviousReceivedTimecode значение ReadTimecode
268   Вызывает GetHDRMetaData(FrameInfo, InVideoFrame)
271 Если (FrameInfo.bHasInputSource && InputChannel->ReadVideoCounter > 0)
273   Записывает в bHasProcessedVideoInput значение true
275   Вызывает check(InVideoFrame)
277   Объявляет — IDeckLinkVideoFrame* VideoFrame = InVideoFrame;
279   Если (!Helpers::BMDPixelFormatToEPixelFormat(VideoFrame->GetPixelFormat(), FrameInfo.PixelFormat, FrameInfo.FullPixelFormat))
282     Возвращает RS_VideoInputFrameArrived_BMDPixelFormatToEPixelFormat
285   Записывает в FrameInfo.VideoPitch значение VideoFrame->GetRowBytes()
286   Записывает в FrameInfo.VideoWidth значение VideoFrame->GetWidth()
287   Записывает в FrameInfo.VideoHeight значение VideoFrame->GetHeight()
288   Если (VideoFrame->GetBytes(&FrameInfo.VideoBuffer) != S_OK)
290     Возвращает RS_VideoInputFrameArrived_VideoConvertFrame
293   Записывает в FrameInfo.FieldDominance значение EFieldDominance::Progressive
294   Если ((InVideoFrame->GetFlags() & bmdFrameCapturedAsPsF) != 0)
296     Записывает в FrameInfo.FieldDominance значение EFieldDominance::ProgressiveSegmentedFrame
298   Иначе
298     Если (Helpers::IsInterlacedDisplayMode(InputChannel->DisplayMode))
300       Записывает в FrameInfo.FieldDominance значение EFieldDominance::Interlaced
303 Иначе
305   Записывает в bHasProcessedVideoInput значение false
318 Если (InAudioPacket && InputChannel->ReadAudioCounter > 0)
320   Если (InAudioPacket->GetBytes(&FrameInfo.AudioBuffer) != S_OK)
322     Возвращает RS_VideoInputFrameArrived_AudioGetBytes
325   Вызывает check(DefaultAudioSampleType == bmdAudioSampleType32bitInteger)
326   Объявляет — const uint32_t SizeOfSample = sizeof(int32_t);
327   Записывает в FrameInfo.AudioBufferSize значение InAudioPacket->GetSampleFrameCount() * InputChannel->ChannelOptions.NumberOfAudioChannel * SizeOfSample
328   Записывает в FrameInfo.NumberOfAudioChannel значение InputChannel->ChannelOptions.NumberOfAudioChannel
329   Записывает в FrameInfo.AudioRate значение DefaultAudioSampleRate
333 Объявляет — std::lock_guard<std::mutex> Lock(InputChannel->ListenerMutex);
334 Перебор — for (FInputChannel::FListener& Listener : InputChannel->Listeners)
336   Вызывает Listener.Callback->OnFrameReceived(FrameInfo)
339   Объявляет — IInputEventCallback::FFrameReceivedBufferHolders BufferHolders;
340   Вызывает Listener.Callback->OnFrameReceived(FrameInfo, BufferHolders)
343   Если (BufferHolders.AudioBufferHolder)
345     Записывает в *BufferHolders.AudioBufferHolder значение MakeShared<BlackmagicDesign::Private::FSampleBufferHolder>(InAudioPacket)
349   Если (BufferHolders.VideoBufferHolder)
351     Записывает в *BufferHolders.VideoBufferHolder значение MakeShared<BlackmagicDesign::Private::FSampleBufferHolder>(InVideoFrame)
357 Если (Helpers::IsInterlacedDisplayMode(InputChannel->DisplayMode) && (FrameInfo.bHasInputSource || CVarBlackmagicAlwaysLockToFieldRate.GetValueOnAnyThread()))
359   Если (!InputChannel->bIsWaitingForInterlaceEvent)
362     Записывает в InputChannel->bIsWaitingForInterlaceEvent значение true
363     Объявляет — const float SecondsToWait = ((float)InputChannel->ChannelOptions.FormatInfo.FrameRateDenominator / (float)InputChannel->ChannelOptions.FormatInfo.FrameRateNumerator) * 0.5f;
364     Вызывает Helpers::BlockForAmountOfTime(SecondsToWait)
365     Операция — FrameNumber++
368     Объявляет — std::lock_guard<std::mutex> Lock(InputChannel->ListenerMutex);
369     Перебор — for (FInputChannel::FListener& Listener : InputChannel->Listeners)
371       Вызывает Listener.Callback->OnInterlacedOddFieldEvent(FrameNumber)
375     Записывает в InputChannel->bIsWaitingForInterlaceEvent значение false
377   Иначе
379     Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Video frame has arrived faster than expected on device '%d'", InputChannel->ChannelInfo.DeviceIndex)
383 Возвращает S_OK
```

<a id="sym-432637"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::GetHDRMetaData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 386 · function

```
void BlackmagicDesign::Private::FInputChannelNotificationCallback::GetHDRMetaData(IInputEventCallback::FFrameReceivedInfo & FrameInfo,IDeckLinkVideoInputFrame * InVideoFrame)
```

AST · строки 386–465

```
388 Записывает в FrameInfo.HDRMetaData.bIsAvailable значение (InVideoFrame->GetFlags() & bmdFrameContainsHDRMetadata) != 0
389 Если ((FrameInfo.HDRMetaData.bIsAvailable) && (FrameInfo.bHasInputSource))
391   Объявляет — IDeckLinkVideoFrameMetadataExtensions* MetadataExtensions = nullptr;
392   Объявляет — HRESULT Result = InVideoFrame->QueryInterface( IID_IDeckLinkVideoFrameMetadataExtensions, (void**)&MetadataExtensions);
395   Если (Result == S_OK)
397     Объявляет — int64_t EOTF = 0;
398     Если (MetadataExtensions->GetInt( bmdDeckLinkFrameMetadataHDRElectroOpticalTransferFunc, &EOTF) == S_OK)
401       Записывает в FrameInfo.HDRMetaData.EOTF значение (EHDRMetaDataEOTF)EOTF
403     Иначе
403       Если (IsHDRLoggingOK())
405         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR EOTF for device '%d'.", InputChannel->ChannelInfo.DeviceIndex)
409     Объявляет — int64_t Colourspace = 0;
410     Если (MetadataExtensions->GetInt( bmdDeckLinkFrameMetadataColorspace, &Colourspace) == S_OK)
413       Выбор ветви — switch (Colourspace)
415         Ветка bmdColorspaceRec601
416           Записывает в FrameInfo.HDRMetaData.ColorSpace значение EHDRMetaDataColorspace::Rec601
417           Выходит из ближайшего цикла или switch — break;
418         Ветка bmdColorspaceRec709
419           Записывает в FrameInfo.HDRMetaData.ColorSpace значение EHDRMetaDataColorspace::Rec709
420           Выходит из ближайшего цикла или switch — break;
421         Ветка bmdColorspaceRec2020
422           Записывает в FrameInfo.HDRMetaData.ColorSpace значение EHDRMetaDataColorspace::Rec2020
423           Выходит из ближайшего цикла или switch — break;
426     Иначе
426       Если (IsHDRLoggingOK())
428         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR colourspace for device '%d'.", InputChannel->ChannelInfo.DeviceIndex)
433     Если (FrameInfo.HDRMetaData.EOTF == EHDRMetaDataEOTF::PQ)
435       Записывает в FrameInfo.HDRMetaData.WhitePointX значение GetFloatMetaData(MetadataExtensions, bmdDeckLinkFrameMetadataHDRWhitePointX)
437       Записывает в FrameInfo.HDRMetaData.WhitePointY значение GetFloatMetaData(MetadataExtensions, bmdDeckLinkFrameMetadataHDRWhitePointY)
440       Записывает в FrameInfo.HDRMetaData.DisplayPrimariesRedX значение GetFloatMetaData(MetadataExtensions, bmdDeckLinkFrameMetadataHDRDisplayPrimariesRedX)
442       Записывает в FrameInfo.HDRMetaData.DisplayPrimariesRedY значение GetFloatMetaData(MetadataExtensions, bmdDeckLinkFrameMetadataHDRDisplayPrimariesRedY)
444       Записывает в FrameInfo.HDRMetaData.DisplayPrimariesGreenX значение GetFloatMetaData(MetadataExtensions, bmdDeckLinkFrameMetadataHDRDisplayPrimariesGreenX)
446       Записывает в FrameInfo.HDRMetaData.DisplayPrimariesGreenY значение GetFloatMetaData(MetadataExtensions, bmdDeckLinkFrameMetadataHDRDisplayPrimariesGreenY)
448       Записывает в FrameInfo.HDRMetaData.DisplayPrimariesBlueX значение GetFloatMetaData(MetadataExtensions, bmdDeckLinkFrameMetadataHDRDisplayPrimariesBlueX)
450       Записывает в FrameInfo.HDRMetaData.DisplayPrimariesBlueY значение GetFloatMetaData(MetadataExtensions, bmdDeckLinkFrameMetadataHDRDisplayPrimariesBlueY)
452       Записывает в FrameInfo.HDRMetaData.MaxDisplayLuminance значение GetFloatMetaData(MetadataExtensions, bmdDeckLinkFrameMetadataHDRMaxDisplayMasteringLuminance)
454       Записывает в FrameInfo.HDRMetaData.MinDisplayLuminance значение GetFloatMetaData(MetadataExtensions, bmdDeckLinkFrameMetadataHDRMinDisplayMasteringLuminance)
456       Записывает в FrameInfo.HDRMetaData.MaxContentLightLevel значение GetFloatMetaData(MetadataExtensions, bmdDeckLinkFrameMetadataHDRMaximumContentLightLevel)
458       Записывает в FrameInfo.HDRMetaData.MaxFrameAverageLightLevel значение GetFloatMetaData(MetadataExtensions, bmdDeckLinkFrameMetadataHDRMaximumFrameAverageLightLevel)
462     Вызывает MetadataExtensions->Release()
```

<a id="sym-432638"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::GetFloatMetaData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 467 · function

```
double BlackmagicDesign::Private::FInputChannelNotificationCallback::GetFloatMetaData(IDeckLinkVideoFrameMetadataExtensions * MetadataExtensions,BMDDeckLinkFrameMetadataID MetaDataID)
```

AST · строки 467–518

```
469 Объявляет — double MetaDataValue = 0.0f;
471 Если (MetadataExtensions->GetFloat(MetaDataID, &MetaDataValue) != S_OK)
473   Если (IsHDRLoggingOK())
475     Выбор ветви — switch (MetaDataID)
477       Ветка bmdDeckLinkFrameMetadataHDRDisplayPrimariesRedX
478         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR display primaries red X.")
479         Выходит из ближайшего цикла или switch — break;
480       Ветка bmdDeckLinkFrameMetadataHDRDisplayPrimariesRedY
481         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR display primaries red Y.")
482         Выходит из ближайшего цикла или switch — break;
483       Ветка bmdDeckLinkFrameMetadataHDRDisplayPrimariesGreenX
484         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR display primaries green X.")
485         Выходит из ближайшего цикла или switch — break;
486       Ветка bmdDeckLinkFrameMetadataHDRDisplayPrimariesGreenY
487         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR display primaries green Y.")
488         Выходит из ближайшего цикла или switch — break;
489       Ветка bmdDeckLinkFrameMetadataHDRDisplayPrimariesBlueX
490         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR display primaries blue X.")
491         Выходит из ближайшего цикла или switch — break;
492       Ветка bmdDeckLinkFrameMetadataHDRDisplayPrimariesBlueY
493         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR display primaries blue Y.")
494         Выходит из ближайшего цикла или switch — break;
495       Ветка bmdDeckLinkFrameMetadataHDRWhitePointX
496         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR white point X.")
497         Выходит из ближайшего цикла или switch — break;
498       Ветка bmdDeckLinkFrameMetadataHDRWhitePointY
499         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR white point Y.")
500         Выходит из ближайшего цикла или switch — break;
501       Ветка bmdDeckLinkFrameMetadataHDRMaxDisplayMasteringLuminance
502         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR maximum mastering luminance.")
503         Выходит из ближайшего цикла или switch — break;
504       Ветка bmdDeckLinkFrameMetadataHDRMinDisplayMasteringLuminance
505         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR minimum mastering luminance.")
506         Выходит из ближайшего цикла или switch — break;
507       Ветка bmdDeckLinkFrameMetadataHDRMaximumContentLightLevel
508         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR maximum content light level.")
509         Выходит из ближайшего цикла или switch — break;
510       Ветка bmdDeckLinkFrameMetadataHDRMaximumFrameAverageLightLevel
511         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not get meta data HDR maximum frame average light level.")
512         Выходит из ближайшего цикла или switch — break;
517 Возвращает MetaDataValue
```

<a id="sym-432639"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::IsHDRLoggingOK

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 520 · function

```
bool BlackmagicDesign::Private::FInputChannelNotificationCallback::IsHDRLoggingOK()
```

AST · строки 520–537

```
523 Если (std::chrono::system_clock::now() > HDRLogResetCountTime)
525   Записывает в HDRLogCount значение 0
528 Объявляет — bool bIsOK = HDRLogCount < 30;
530 Если (bIsOK)
532   Операция — HDRLogCount++
533   Записывает в HDRLogResetCountTime значение std::chrono::system_clock::now() + std::chrono::seconds(2)
536 Возвращает bIsOK
```

<a id="sym-432640"></a>

## BlackmagicDesign::Private::FInputChannel::FInputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 540 · function

```
BlackmagicDesign::Private::FInputChannel::FInputChannel(const FChannelInfo & InChannelInfo)
```

AST · строки 540–560

```
541 Инициализирует — : ChannelInfo(InChannelInfo) , ReadAudioCounter(0) , ReadLTCCounter(0) , ReadVideoCounter(0) , ReadTimecodeCounter(0) , DeckLink(nullptr) , DeckLinkInput(nullptr) , DeckLinkAttributes(nullptr) , DeckLinkConfiguration(nullptr) , NotificationCallback(nullptr) , DeckLinkStatus(nullptr) , bStreamStarted(false) , VideoInputFlags(bmdVideoInputFlagDefault) , PixelFormat(bmdFormat8BitYUV) , DisplayMode(bmdModeHD1080p24) , DeviceTimecodeFormat(ENUM(BMDTimecodeFormat)::bmdTimecodeRP188Any) , bIsWaitingForInterlaceEvent(false) , bCanProcessOddFrame(false)
559 Пустое тело функции.
```

<a id="sym-432641"></a>

## BlackmagicDesign::Private::FInputChannel::IsCompatible

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 562 · function

```
bool BlackmagicDesign::Private::FInputChannel::IsCompatible(const FChannelInfo & InChannelInfo,const FInputChannelOptions & InChannelOptions) const
```

AST · строки 562–606

```
565 Объявляет — bool bResult = (ChannelOptions.FormatInfo.DisplayMode == InChannelOptions.FormatInfo.DisplayMode || InChannelOptions.bAutoDetect);
567 Если (bResult)
569   Если (ChannelOptions.bReadAudio && InChannelOptions.bReadAudio)
571     Записывает в bResult значение ChannelOptions.NumberOfAudioChannel == InChannelOptions.NumberOfAudioChannel
575 Если (bResult)
577   Если (ChannelOptions.bReadVideo && InChannelOptions.bReadVideo)
579     Записывает в bResult значение ChannelOptions.PixelFormat == InChannelOptions.PixelFormat
583 Если (bResult)
585   Если (ChannelOptions.bUseTheDedicatedLTCInput && InChannelOptions.bUseTheDedicatedLTCInput)
590 Если (bResult)
592   Если (ReadTimecodeCounter > 0)
597     Объявляет — const ETimecodeFormat RequestedFormat = InChannelOptions.TimecodeFormat;
598     Записывает в bResult значение RequestedFormat == ETimecodeFormat::TCF_None || RequestedFormat == ETimecodeFormat::TCF_Auto || ChannelOptions.TimecodeFormat == ETimecodeFormat::TCF_Auto || RequestedFormat == ChannelOptions.TimecodeFormat
605 Возвращает bResult
```

<a id="sym-432642"></a>

## BlackmagicDesign::Private::FInputChannel::Initialize

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 608 · function

```
bool BlackmagicDesign::Private::FInputChannel::Initialize(const FInputChannelOptions & InChannelOptions)
```

AST с фрагментами · строки 608–666

```
610 Записывает в ChannelOptions значение InChannelOptions
611 Если (!InitializeDeckLink())
613   Возвращает false
616 Если (!InitializeInterfaces())
618   Возвращает false
622 Объявляет — BOOL bSupportsInputFormatDetection = false;
623 Объявляет — HRESULT Result = DeckLinkAttributes->GetFlag(BMDDeckLinkSupportsInputFormatDetection, &bSupportsInputFormatDetection);
624 Если (Result != S_OK)
626   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Couldn't get the attribute flags for device '%d'.", ChannelInfo.DeviceIndex)
627   Возвращает false
630 Если (bSupportsInputFormatDetection)
632   Записывает в VideoInputFlags значение bmdVideoInputEnableFormatDetection
635 Если (!VerifyDeviceUsage())
637   Возвращает false
641 Операция — PixelFormat = ENUM(BMDPixelFormat)::bmdFormat8BitYUV
642 Записывает в DisplayMode значение static_cast<BMDDisplayMode>(InChannelOptions.FormatInfo.DisplayMode)
644 Если (!VerifyFormatSupport())
646   Возвращает false
650 Записывает в NotificationCallback значение new FInputChannelNotificationCallback(this, DeckLinkInput, DeckLinkStatus)
651 Если (NotificationCallback == nullptr)
653   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not create notification callback object for device '%d'.", ChannelInfo.DeviceIndex)
654   Возвращает false
658 Записывает в Result значение DeckLinkInput->SetCallback(NotificationCallback)
659 Если (Result != S_OK)
661   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not set callback for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
662   Возвращает false
665 Возвращает true
```

<a id="sym-432643"></a>

## BlackmagicDesign::Private::FInputChannel::Reinitialize

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 668 · function

```
void BlackmagicDesign::Private::FInputChannel::Reinitialize()
```

AST · строки 668–676

```
670 Записывает в DisplayMode значение static_cast<BMDDisplayMode>(ChannelOptions.FormatInfo.DisplayMode)
672 Вызывает DeckLinkInput->PauseStreams()
673 Вызывает DeckLinkInput->EnableVideoInput(DisplayMode, PixelFormat, VideoInputFlags)
674 Вызывает DeckLinkInput->FlushStreams()
675 Вызывает DeckLinkInput->StartStreams()
```

<a id="sym-432644"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeDeckLink

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 678 · function

```
bool BlackmagicDesign::Private::FInputChannel::InitializeDeckLink()
```

AST · строки 678–688

```
680 Записывает в DeckLink значение Helpers::GetDeviceForIndex(ChannelInfo.DeviceIndex)
681 Если (DeckLink == nullptr)
683   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not find the device '%d'.", ChannelInfo.DeviceIndex)
684   Возвращает false
687 Возвращает true
```

<a id="sym-432645"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeInterfaces

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 690 · function

```
bool BlackmagicDesign::Private::FInputChannel::InitializeInterfaces()
```

AST · строки 690–727

```
692 Вызывает check(DeckLink)
695 Объявляет — HRESULT Result = DeckLink->QueryInterface(IID_IDeckLinkProfileAttributes, (void**)&DeckLinkAttributes);
696 Если (Result != S_OK)
698   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not obtain the IDeckLinkAttributes interface for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
699   Возвращает false
703 Записывает в Result значение DeckLink->QueryInterface(IID_IDeckLinkInput, (void**)&DeckLinkInput)
704 Если (Result != S_OK)
706   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not obtain the IDeckLinkInput interface for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
707   Возвращает false
711 Записывает в Result значение DeckLink->QueryInterface(IID_IDeckLinkConfiguration, (void**)&DeckLinkConfiguration)
712 Если (Result != S_OK)
714   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not obtain the IDeckLinkConfiguration interface for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
715   Возвращает false
719 Записывает в Result значение DeckLink->QueryInterface(IID_IDeckLinkStatus, (void**)&DeckLinkStatus)
720 Если (Result != S_OK)
722   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not obtain the IDeckLinkStatus interface for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
723   Возвращает false
726 Возвращает true
```

<a id="sym-432646"></a>

## BlackmagicDesign::Private::FInputChannel::VerifyFormatSupport

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 729 · function

```
bool BlackmagicDesign::Private::FInputChannel::VerifyFormatSupport()
```

AST · строки 729–773

```
731 Объявляет — BOOL bSupported = FALSE;
732 Объявляет — HRESULT Result = DeckLinkInput->DoesSupportVideoMode(bmdVideoConnectionUnspecified, DisplayMode, PixelFormat, bmdNoVideoInputConversion, bmdSupportedVideoModeDefault, nullptr, &bSupported);
733 Если (Result != S_OK)
735   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not check if the video mode is supported on device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
736   Возвращает false
739 Объявляет — ReferencePtr<IDeckLinkDisplayMode> DeckLinkDisplayMode;
740 Записывает в Result значение DeckLinkInput->GetDisplayMode(DisplayMode, (IDeckLinkDisplayMode**)&DeckLinkDisplayMode)
741 Если (Result != S_OK || DeckLinkDisplayMode == nullptr)
743   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not get the display mode on device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
744   Возвращает false
747 Если (!bSupported)
749   Вызывает UE_LOGF(LogBlackmagicCore, Error,"The desired video mode '%s' is not supported on device '%d'.", BlackmagicPlatform::GetName(DeckLinkDisplayMode.Get()).c_str(), ChannelInfo.DeviceIndex)
750   Возвращает false
754 Объявляет — BMDTimeValue Denominator;
755 Объявляет — BMDTimeScale Numerator;
756 Записывает в Result значение DeckLinkDisplayMode->GetFrameRate(&Denominator, &Numerator)
757 Если (Result != S_OK || Denominator == 0)
759   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not get a valid frame rate for input on device '%d'.", ChannelInfo.DeviceIndex)
760   Возвращает false
763 Записывает в ChannelOptions.FormatInfo.FrameRateNumerator значение (uint32_t)Numerator
764 Записывает в ChannelOptions.FormatInfo.FrameRateDenominator значение (uint32_t)Denominator
766 Объявляет — const BMDFieldDominance FieldDominance = DeckLinkDisplayMode->GetFieldDominance();
767 Вызывает Helpers::BMDFieldDominanceToEFieldDominance(DeckLinkDisplayMode->GetFieldDominance(), ChannelOptions.FormatInfo.FieldDominance)
769 Записывает в ChannelOptions.FormatInfo.Width значение DeckLinkDisplayMode->GetWidth()
770 Записывает в ChannelOptions.FormatInfo.Height значение DeckLinkDisplayMode->GetHeight()
772 Возвращает true
```

<a id="sym-432647"></a>

## BlackmagicDesign::Private::FInputChannel::VerifyDeviceUsage

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 775 · function

```
bool BlackmagicDesign::Private::FInputChannel::VerifyDeviceUsage()
```

AST с фрагментами · строки 775–817

```
777 Объявляет — int64_t BusyStatus = 0;
778 Объявляет — HRESULT Result = DeckLinkStatus->GetInt(bmdDeckLinkStatusBusy, &BusyStatus);
779 Если (Result != S_OK)
781   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Couldn't get the Busy status for device '%d'.", ChannelInfo.DeviceIndex)
782   Возвращает false
786 Если ((BusyStatus & bmdDeviceCaptureBusy) != 0)
788   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Device %d can't be used because it's already being used as an input.", ChannelInfo.DeviceIndex)
789   Возвращает false
792 Объявляет — int64_t DuplexStatus = 0;
793 Записывает в Result значение DeckLinkAttributes->GetInt(BMDDeckLinkDuplex, &DuplexStatus)
794 Если (Result != S_OK)
796   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Couldn't get the DuplexMode status for device '%d'.", ChannelInfo.DeviceIndex)
797   Возвращает false
800 Если (DuplexStatus == ENUM(BMDDuplexMode)::bmdDuplexInactive)
802   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Device %d is inactive.", ChannelInfo.DeviceIndex)
803   Возвращает false
807 Если (DuplexStatus == ENUM(BMDDuplexMode)::bmdDuplexHalf)
809   Если ((BusyStatus & bmdDevicePlaybackBusy) != 0)
811     Вызывает UE_LOGF(LogBlackmagicCore, Error,"Device %d can't be used because it's already being used as an output and it can't do input at the same time.", ChannelInfo.DeviceIndex)
812     Возвращает false
816 Возвращает true
```

<a id="sym-432648"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeAudio

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 819 · function

```
bool BlackmagicDesign::Private::FInputChannel::InitializeAudio()
```

AST · строки 819–831

```
821 Вызывает check(DeckLinkInput)
823 Объявляет — HRESULT Result = DeckLinkInput->EnableAudioInput(bmdDefaultAudioSampleRate, DefaultAudioSampleType, ChannelOptions.NumberOfAudioChannel);
824 Если (Result != S_OK)
826   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not enable the audio input on device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
827   Возвращает false
830 Возвращает true
```

<a id="sym-432649"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeLTC

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 833 · function

```
bool BlackmagicDesign::Private::FInputChannel::InitializeLTC()
```

AST · строки 833–849

```
835 Вызывает check(DeckLinkAttributes)
836 Вызывает check(DeckLinkConfiguration)
838 Объявляет — BOOL bSupported = false;
839 Объявляет — HRESULT Result = DeckLinkAttributes->GetFlag(BMDDeckLinkHasLTCTimecodeInput, &bSupported);
840 Операция — ;
841 Если (Result != S_OK || !bSupported)
843   Вызывает UE_LOGF(LogBlackmagicCore, Error,"The device '%d' doesn't have a dedicated LTC input - result = %08x.", ChannelInfo.DeviceIndex, Result)
844   Возвращает false
847 Записывает в Result значение DeckLinkConfiguration->SetFlag(bmdDeckLinkConfigUseDedicatedLTCInput, true)
848 Возвращает Result == S_OK
```

<a id="sym-432650"></a>

## BlackmagicDesign::Private::FInputChannel::ReleaseLTC

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 851 · function

```
void BlackmagicDesign::Private::FInputChannel::ReleaseLTC()
```

AST · строки 851–856

```
853 Вызывает check(DeckLinkConfiguration)
855 Вызывает DeckLinkConfiguration->SetFlag(bmdDeckLinkConfigUseDedicatedLTCInput, false)
```

<a id="sym-432651"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeStream

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 858 · function

```
bool BlackmagicDesign::Private::FInputChannel::InitializeStream()
```

AST · строки 858–887

```
860 Вызывает check(DeckLinkInput)
863 Объявляет — HRESULT Result = DeckLinkInput->EnableVideoInput(DisplayMode, PixelFormat, VideoInputFlags);
864 Если (Result != S_OK)
866   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not enable video input for device '%d'.", ChannelInfo.DeviceIndex)
867   Возвращает false
870 Записывает в Result значение DeckLinkInput->FlushStreams()
871 Если (Result != S_OK)
873   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not flush the streams video for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
874   Возвращает false
878 Записывает в Result значение DeckLinkInput->StartStreams()
879 Если (Result != S_OK)
881   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not start the streams video for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
882   Возвращает false
884 Записывает в bStreamStarted значение true
886 Возвращает true
```

<a id="sym-432652"></a>

## BlackmagicDesign::Private::FInputChannel::~FInputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 889 · function

```
BlackmagicDesign::Private::FInputChannel::~FInputChannel()
```

AST · строки 889–953

```
891 Если (DeckLinkInput)
894   Если (bStreamStarted)
896     Вызывает DeckLinkInput->StopStreams()
897     Вызывает DeckLinkInput->DisableAudioInput()
898     Вызывает DeckLinkInput->DisableVideoInput()
902 Если (NotificationCallback && DeckLinkInput)
904   Вызывает DeckLinkInput->SetCallback(nullptr)
907 Если (NotificationCallback)
909   Вызывает NotificationCallback->Release()
913 Если (DeckLink)
915   Если (DeckLinkStatus)
917     Объявляет — static const std::chrono::milliseconds TimeToWait = std::chrono::milliseconds(500);
918     Объявляет — const std::chrono::high_resolution_clock::time_point TargetTime = std::chrono::high_resolution_clock::now() + TimeToWait;
920     Объявляет — int64_t BusyStatus = bmdDeviceCaptureBusy;
921     Цикл с условием — while ((BusyStatus & bmdDeviceCaptureBusy) != 0 && std::chrono::high_resolution_clock::now() < TargetTime)
923       Вызывает DeckLinkStatus->GetInt(bmdDeckLinkStatusBusy, &BusyStatus)
926     Если ((BusyStatus & bmdDeviceCaptureBusy) != 0)
928       Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not stop capture activity on device '%d' while closing it.", ChannelInfo.DeviceIndex)
930     Вызывает DeckLinkStatus->Release()
934 Если (DeckLinkConfiguration)
936   Вызывает DeckLinkConfiguration->Release()
939 Если (DeckLinkAttributes)
941   Вызывает DeckLinkAttributes->Release()
944 Если (DeckLinkInput)
946   Вызывает DeckLinkInput->Release()
949 Если (DeckLink)
951   Вызывает DeckLink->Release()
```

<a id="sym-432653"></a>

## BlackmagicDesign::Private::FInputChannel::NumberOfListeners

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 955 · function

```
size_t BlackmagicDesign::Private::FInputChannel::NumberOfListeners()
```

AST · строки 955–959

```
957 Объявляет — std::lock_guard<std::mutex> Lock(ListenerMutex);
958 Возвращает Listeners.size()
```

<a id="sym-432654"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeListener

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 961 · function

```
bool BlackmagicDesign::Private::FInputChannel::InitializeListener(FUniqueIdentifier InIdentifier,const FInputChannelOptions & InChannelOptions,ReferencePtr<IInputEventCallback> InCallback)
```

AST · строки 961–977

```
963 Объявляет — FListener Listener;
964 Записывает в Listener.Identifier значение InIdentifier
965 Записывает в Listener.Callback значение std::move(InCallback)
966 Записывает в Listener.Option значение InChannelOptions
968 Объявляет — bool bResult = InitializeListener_Helper(Listener);
969 Вызывает Listener.Callback->OnInitializationCompleted(bResult)
970 Если (bResult)
972   Объявляет — std::lock_guard<std::mutex> Lock(ListenerMutex);
973   Вызывает Listeners.push_back(Listener)
974   Вызывает std::sort(std::begin(Listeners), std::end(Listeners), [](const FListener& lhs, const FListener& rhs) { return lhs.Option.CallbackPriority > rhs.Option.CallbackPriority; })
976 Возвращает bResult
```

<a id="sym-432655"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeListener::__anon5ab01aaa0102

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 974 · function

```
BlackmagicDesign::Private::FInputChannel::InitializeListener::__anon5ab01aaa0102(const FListener& lhs, const FListener& rhs)
```

Лямбда AST · строки 974–974

```
974 Захват лямбды — []
974 Возвращает lhs.Option.CallbackPriority > rhs.Option.CallbackPriority
```

<a id="sym-432656"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeListener_Helper

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 979 · function

```
bool BlackmagicDesign::Private::FInputChannel::InitializeListener_Helper(const FListener InListener)
```

AST · строки 979–1085

```
982 Объявляет — const bool bNeedToPauseStream = bStreamStarted && (InListener.Option.bReadAudio && ReadAudioCounter == 0);
984 Если (bNeedToPauseStream)
986   Объявляет — HRESULT Result = DeckLinkInput->PauseStreams();
987   Если (Result != S_OK)
989     Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not pause the the streams video for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
990     Возвращает false
994 Если (InListener.Option.TimecodeFormat != ETimecodeFormat::TCF_None)
996   Если (ReadTimecodeCounter == 0)
998     Вызывает Helpers::ETimecodeFormatToBMDTimecodeFormat(InListener.Option.TimecodeFormat, DeviceTimecodeFormat)
999     Записывает в ChannelOptions.TimecodeFormat значение InListener.Option.TimecodeFormat
1001   Иначе
1001     Если (InListener.Option.TimecodeFormat != ChannelOptions.TimecodeFormat)
1004       Если (InListener.Option.TimecodeFormat == ETimecodeFormat::TCF_Auto)
1006         Вызывает UE_LOGF(LogBlackmagicCore, Verbose,"Timecode format 'Auto' requested on device '%d' is narrowed to '%s', the format the channel is already reading.", ChannelInfo.DeviceIndex, GetTimecodeFormatName(ChannelOptions.TimecodeFormat))
1009       Иначе
1011         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Timecode format '%s' requested on device '%d' is not applied, the channel is already reading '%s'.", GetTimecodeFormatName(InListener.Option.TimecodeFormat), ChannelInfo.DeviceIndex, GetTimecodeFormatName(ChannelOptions.TimecodeFormat))
1016   Операция — ++ReadTimecodeCounter
1019 Объявляет — bool bResult = true;
1020 Если (bResult && InListener.Option.bReadVideo)
1022   Если (ReadVideoCounter == 0)
1024     Если (!Helpers::EPixelFormatToBMDPixelFormat(InListener.Option.PixelFormat, PixelFormat))
1026       Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not find the pixel format '%d'.", (int32_t)InListener.Option.PixelFormat)
1027       Записывает в bResult значение false
1031     Записывает в ChannelOptions.PixelFormat значение InListener.Option.PixelFormat
1034   Если (bResult)
1036     Операция — ++ReadVideoCounter
1040 Если (bResult && InListener.Option.bReadAudio)
1042   Если (ReadAudioCounter == 0)
1045     Записывает в ChannelOptions.NumberOfAudioChannel значение InListener.Option.NumberOfAudioChannel
1048     Если (!InitializeAudio())
1050       Записывает в bResult значение false
1054   Если (bResult)
1056     Операция — ++ReadAudioCounter
1060 Если (bResult && InListener.Option.bUseTheDedicatedLTCInput)
1062   Если (ReadLTCCounter == 0)
1067     Если (!InitializeLTC())
1069       Записывает в bResult значение false
1073   Если (bResult)
1075     Операция — ++ReadLTCCounter
1079 Объявляет — bool bInitializeStreamResult = true;
1080 Если (bNeedToPauseStream || !bStreamStarted)
1082   Записывает в bInitializeStreamResult значение InitializeStream()
1084 Возвращает bInitializeStreamResult && bResult
```

<a id="sym-432657"></a>

## BlackmagicDesign::Private::FInputChannel::UninitializeListener

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 1087 · function

```
void BlackmagicDesign::Private::FInputChannel::UninitializeListener(FUniqueIdentifier InIdentifier)
```

AST · строки 1087–1108

```
1089 Объявляет — bool bFound = false;
1090 Объявляет — FListener FoundListener;
1093 Объявляет — std::lock_guard<std::mutex> Lock(ListenerMutex);
1094 Объявляет — auto FoundItt = std::find_if(std::begin(Listeners), std::end(Listeners), [=](const FListener& InOther) { return InOther.Identifier == InIdentifier; });
1095 Если (FoundItt != std::end(Listeners))
1097   Записывает в bFound значение true
1098   Записывает в FoundListener значение *FoundItt
1099   Вызывает Listeners.erase(FoundItt)
1103 Если (bFound)
1105   Вызывает UninitializeListener_Helper(FoundListener)
1106   Вызывает FoundListener.Callback->OnShutdownCompleted()
```

<a id="sym-432658"></a>

## BlackmagicDesign::Private::FInputChannel::UninitializeListener::__anon5ab01aaa0202

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 1094 · function

```
BlackmagicDesign::Private::FInputChannel::UninitializeListener::__anon5ab01aaa0202(const FListener& InOther)
```

Лямбда AST · строки 1094–1094

```
1094 Захват лямбды — [=]
1094 Возвращает InOther.Identifier == InIdentifier
```

<a id="sym-432659"></a>

## BlackmagicDesign::Private::FInputChannel::UninitializeListener_Helper

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.cpp, строка 1110 · function

```
bool BlackmagicDesign::Private::FInputChannel::UninitializeListener_Helper(const FListener InListener)
```

AST · строки 1110–1142

```
1112 Если (InListener.Option.bUseTheDedicatedLTCInput)
1114   Операция — --ReadLTCCounter
1115   Если (ReadLTCCounter == 0)
1117     Вызывает ReleaseLTC()
1121 Если (InListener.Option.bReadVideo)
1123   Операция — --ReadVideoCounter
1126 Если (InListener.Option.bReadAudio)
1128   Операция — --ReadAudioCounter
1132 Если (InListener.Option.TimecodeFormat != BlackmagicDesign::ETimecodeFormat::TCF_None)
1134   Операция — --ReadTimecodeCounter
1135   Если (ReadTimecodeCounter == 0)
1137     Записывает в ChannelOptions.TimecodeFormat значение ETimecodeFormat::TCF_None
1141 Возвращает true
```

<a id="sym-432660"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::FInputChannelNotificationCallback

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 17 · prototype

```
BlackmagicDesign::Private::FInputChannelNotificationCallback::FInputChannelNotificationCallback(FInputChannel * InOwner,IDeckLinkInput * InDeckLinkInput,IDeckLinkStatus * InDeckLinkStatus)
```

[Разбор связанной реализации](symbols-0433.md#sym-432631)

<a id="sym-432661"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::~FInputChannelNotificationCallback

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 18 · prototype

```
BlackmagicDesign::Private::FInputChannelNotificationCallback::~FInputChannelNotificationCallback()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-432662"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::QueryInterface

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 20 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FInputChannelNotificationCallback::QueryInterface(REFIID iid,LPVOID * ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-432663"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::AddRef

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 22 · prototype

```
ULONG STDMETHODCALLTYPE BlackmagicDesign::Private::FInputChannelNotificationCallback::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-432664"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::Release

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 23 · prototype

```
ULONG STDMETHODCALLTYPE BlackmagicDesign::Private::FInputChannelNotificationCallback::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-432665"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::VideoInputFormatChanged

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 25 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FInputChannelNotificationCallback::VideoInputFormatChanged(BMDVideoInputFormatChangedEvents InNotificationEvents,IDeckLinkDisplayMode * InNewDisplayMode,BMDDetectedVideoInputFormatFlags InDetectedSignalFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-432666"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::VideoInputFrameArrived

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 26 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FInputChannelNotificationCallback::VideoInputFrameArrived(IDeckLinkVideoInputFrame * InVideoFrame,IDeckLinkAudioInputPacket * InAudioPacket)
```

Реализация для этой записи пока не установлена.

<a id="sym-432667"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::GetHDRMetaData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 29 · prototype

```
void BlackmagicDesign::Private::FInputChannelNotificationCallback::GetHDRMetaData(IInputEventCallback::FFrameReceivedInfo & FrameInfo,IDeckLinkVideoInputFrame * InVideoFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432637)

<a id="sym-432668"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::GetFloatMetaData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 30 · prototype

```
double BlackmagicDesign::Private::FInputChannelNotificationCallback::GetFloatMetaData(IDeckLinkVideoFrameMetadataExtensions * MetadataExtensions,BMDDeckLinkFrameMetadataID MetaDataID)
```

[Разбор связанной реализации](symbols-0433.md#sym-432638)

<a id="sym-432669"></a>

## BlackmagicDesign::Private::FInputChannelNotificationCallback::IsHDRLoggingOK

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 31 · prototype

```
bool BlackmagicDesign::Private::FInputChannelNotificationCallback::IsHDRLoggingOK()
```

[Разбор связанной реализации](symbols-0433.md#sym-432639)

<a id="sym-432670"></a>

## BlackmagicDesign::Private::FInputChannel::FInputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 54 · prototype

```
BlackmagicDesign::Private::FInputChannel::FInputChannel(const FChannelInfo & InChannelInfo)
```

[Разбор связанной реализации](symbols-0433.md#sym-432640)

<a id="sym-432671"></a>

## BlackmagicDesign::Private::FInputChannel::~FInputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 55 · prototype

```
BlackmagicDesign::Private::FInputChannel::~FInputChannel()
```

[Разбор связанной реализации](symbols-0433.md#sym-432652)

<a id="sym-432672"></a>

## BlackmagicDesign::Private::FInputChannel::FInputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 56 · prototype

```
BlackmagicDesign::Private::FInputChannel::FInputChannel(const FInputChannel &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-432673"></a>

## BlackmagicDesign::Private::FInputChannel::operator =

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 57 · prototype

```
FInputChannel & BlackmagicDesign::Private::FInputChannel::operator =(const FInputChannel &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-432674"></a>

## BlackmagicDesign::Private::FInputChannel::Initialize

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 59 · prototype

```
bool BlackmagicDesign::Private::FInputChannel::Initialize(const FInputChannelOptions & InChannelOptions)
```

[Разбор связанной реализации](symbols-0433.md#sym-432642)

<a id="sym-432675"></a>

## BlackmagicDesign::Private::FInputChannel::Reinitialize

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 60 · prototype

```
void BlackmagicDesign::Private::FInputChannel::Reinitialize()
```

[Разбор связанной реализации](symbols-0433.md#sym-432643)

<a id="sym-432676"></a>

## BlackmagicDesign::Private::FInputChannel::GetChannelInfo

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 62 · function

```
const FChannelInfo & BlackmagicDesign::Private::FInputChannel::GetChannelInfo() const
```

Границы Ctags · строки 62–62

```
62 Возвращает ChannelInfo
```

<a id="sym-432677"></a>

## BlackmagicDesign::Private::FInputChannel::IsCompatible

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 64 · prototype

```
bool BlackmagicDesign::Private::FInputChannel::IsCompatible(const FChannelInfo & InChannelInfo,const FInputChannelOptions & InChannelOptions) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432641)

<a id="sym-432678"></a>

## BlackmagicDesign::Private::FInputChannel::NumberOfListeners

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 66 · prototype

```
size_t BlackmagicDesign::Private::FInputChannel::NumberOfListeners()
```

[Разбор связанной реализации](symbols-0433.md#sym-432653)

<a id="sym-432679"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeListener

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 67 · prototype

```
bool BlackmagicDesign::Private::FInputChannel::InitializeListener(FUniqueIdentifier InIdentifier,const FInputChannelOptions & InChannelOptions,ReferencePtr<IInputEventCallback> InCallback)
```

[Разбор связанной реализации](symbols-0433.md#sym-432654)

<a id="sym-432680"></a>

## BlackmagicDesign::Private::FInputChannel::UninitializeListener

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 68 · prototype

```
void BlackmagicDesign::Private::FInputChannel::UninitializeListener(FUniqueIdentifier InIdentifier)
```

[Разбор связанной реализации](symbols-0433.md#sym-432657)

<a id="sym-432681"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeListener_Helper

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 71 · prototype

```
bool BlackmagicDesign::Private::FInputChannel::InitializeListener_Helper(const FListener InListener)
```

[Разбор связанной реализации](symbols-0433.md#sym-432656)

<a id="sym-432682"></a>

## BlackmagicDesign::Private::FInputChannel::UninitializeListener_Helper

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 72 · prototype

```
bool BlackmagicDesign::Private::FInputChannel::UninitializeListener_Helper(const FListener InListener)
```

[Разбор связанной реализации](symbols-0433.md#sym-432659)

<a id="sym-432683"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeInterfaces

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 74 · prototype

```
bool BlackmagicDesign::Private::FInputChannel::InitializeInterfaces()
```

[Разбор связанной реализации](symbols-0433.md#sym-432645)

<a id="sym-432684"></a>

## BlackmagicDesign::Private::FInputChannel::VerifyFormatSupport

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 75 · prototype

```
bool BlackmagicDesign::Private::FInputChannel::VerifyFormatSupport()
```

[Разбор связанной реализации](symbols-0433.md#sym-432646)

<a id="sym-432685"></a>

## BlackmagicDesign::Private::FInputChannel::VerifyDeviceUsage

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 76 · prototype

```
bool BlackmagicDesign::Private::FInputChannel::VerifyDeviceUsage()
```

[Разбор связанной реализации](symbols-0433.md#sym-432647)

<a id="sym-432686"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeDeckLink

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 77 · prototype

```
bool BlackmagicDesign::Private::FInputChannel::InitializeDeckLink()
```

[Разбор связанной реализации](symbols-0433.md#sym-432644)

<a id="sym-432687"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeAudio

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 78 · prototype

```
bool BlackmagicDesign::Private::FInputChannel::InitializeAudio()
```

[Разбор связанной реализации](symbols-0433.md#sym-432648)

<a id="sym-432688"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeLTC

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 79 · prototype

```
bool BlackmagicDesign::Private::FInputChannel::InitializeLTC()
```

[Разбор связанной реализации](symbols-0433.md#sym-432649)

<a id="sym-432689"></a>

## BlackmagicDesign::Private::FInputChannel::ReleaseLTC

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 80 · prototype

```
void BlackmagicDesign::Private::FInputChannel::ReleaseLTC()
```

[Разбор связанной реализации](symbols-0433.md#sym-432650)

<a id="sym-432690"></a>

## BlackmagicDesign::Private::FInputChannel::InitializeStream

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicInputChannel.h, строка 81 · prototype

```
bool BlackmagicDesign::Private::FInputChannel::InitializeStream()
```

[Разбор связанной реализации](symbols-0433.md#sym-432651)

<a id="sym-432691"></a>

## BlackmagicDesign::FUniqueIdentifier::FUniqueIdentifier

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 22 · function

```
BlackmagicDesign::FUniqueIdentifier::FUniqueIdentifier()
```

AST · строки 22–24

```
23 Инициализирует — : Identifier(Private::UniqueIdentifierGenerator::InvalidId)
24 Пустое тело функции.
```

<a id="sym-432692"></a>

## BlackmagicDesign::FUniqueIdentifier::FUniqueIdentifier

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 26 · function

```
BlackmagicDesign::FUniqueIdentifier::FUniqueIdentifier(int32_t InIdentifier)
```

AST · строки 26–28

```
27 Инициализирует — : Identifier(InIdentifier)
28 Пустое тело функции.
```

<a id="sym-432693"></a>

## BlackmagicDesign::FUniqueIdentifier::IsValid

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 30 · function

```
bool BlackmagicDesign::FUniqueIdentifier::IsValid() const
```

Результат определяет оператор != для левого операнда Identifier и правого операнда Private::UniqueIdentifierGenerator::InvalidId.

AST · строки 30–33

```
32 Возвращает Identifier != Private::UniqueIdentifierGenerator::InvalidId
```

<a id="sym-432694"></a>

## BlackmagicDesign::FUniqueIdentifier::operator ==

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 35 · function

```
bool BlackmagicDesign::FUniqueIdentifier::operator ==(const FUniqueIdentifier & rhs) const
```

Результат определяет оператор == для левого операнда Identifier и правого операнда rhs.Identifier.

AST · строки 35–38

```
37 Возвращает Identifier == rhs.Identifier
```

<a id="sym-432695"></a>

## BlackmagicDesign::FTimecode::FTimecode

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 42 · function

```
BlackmagicDesign::FTimecode::FTimecode()
```

AST · строки 42–48

```
43 Инициализирует — : Hours(0) , Minutes(0) , Seconds(0) , Frames(0) , bIsDropFrame(false)
48 Пустое тело функции.
```

<a id="sym-432696"></a>

## BlackmagicDesign::FTimecode::operator ==

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 50 · function

```
bool BlackmagicDesign::FTimecode::operator ==(const FTimecode & Other) const
```

AST · строки 50–57

```
52 Возвращает Other.Hours == Hours && Other.Minutes == Minutes && Other.Seconds == Seconds && Other.Frames == Frames && Other.bIsDropFrame == bIsDropFrame
```

<a id="sym-432697"></a>

## BlackmagicDesign::FChannelInfo::operator ==

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 61 · function

```
bool BlackmagicDesign::FChannelInfo::operator ==(FChannelInfo & Other) const
```

Результат определяет оператор == для левого операнда DeviceIndex и правого операнда Other.DeviceIndex.

AST · строки 61–64

```
63 Возвращает DeviceIndex == Other.DeviceIndex
```

<a id="sym-432698"></a>

## BlackmagicDesign::FHDRMetaData::FHDRMetaData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 68 · function

```
BlackmagicDesign::FHDRMetaData::FHDRMetaData()
```

AST · строки 68–85

```
69 Инициализирует — : bIsAvailable(false) , ColorSpace(EHDRMetaDataColorspace::Rec601) , EOTF(EHDRMetaDataEOTF::SDR) , WhitePointX(0.0) , WhitePointY(0.0) , DisplayPrimariesRedX(0.0) , DisplayPrimariesRedY(0.0) , DisplayPrimariesGreenX(0.0) , DisplayPrimariesGreenY(0.0) , DisplayPrimariesBlueX(0.0) , DisplayPrimariesBlueY(0.0) , MaxDisplayLuminance(0) , MinDisplayLuminance(0) , MaxContentLightLevel(0) , MaxFrameAverageLightLevel(0)
85 Пустое тело функции.
```

<a id="sym-432699"></a>

## BlackmagicDesign::FInputChannelOptions::FInputChannelOptions

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 89 · function

```
BlackmagicDesign::FInputChannelOptions::FInputChannelOptions()
```

AST · строки 89–98

```
90 Инициализирует — : CallbackPriority(0) , bReadVideo(false) , PixelFormat(EPixelFormat::pf_8Bits) , bReadAudio(false) , NumberOfAudioChannel(2) , bUseTheDedicatedLTCInput(false) , bAutoDetect(false)
97 Пустое тело функции.
```

<a id="sym-432700"></a>

## BlackmagicDesign::FOutputChannelOptions::FOutputChannelOptions

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 102 · function

```
BlackmagicDesign::FOutputChannelOptions::FOutputChannelOptions()
```

AST · строки 102–120

```
103 Инициализирует — : CallbackPriority(0) , PixelFormat(EPixelFormat::pf_8Bits) , AudioSampleRate(EAudioSampleRate::SR_48kHz) , AudioBitDepth(EAudioBitDepth::Signed_32Bits) , NumAudioChannels(EAudioChannelConfiguration::Channels_2) , TimecodeFormat(ETimecodeFormat::TCF_None) , bOutputKey(false) , bOutputVideo(true) , bOutputAudio(false) , bOutputInterlacedFieldsTimecodeNeedToMatch(false) , bOutputInterlaceAsProgressive(false) , bOutputInterlaceOnEvenFrames(false) , bLogDropFrames(false) , bUseGPUDMA(false) , bScheduleInDifferentThread(false) , bEncodeTimecodeInTexel(false)
119 Пустое тело функции.
```

<a id="sym-432701"></a>

## BlackmagicDesign::IInputEventCallback::~IInputEventCallback

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 124 · function

```
BlackmagicDesign::IInputEventCallback::~IInputEventCallback()
```

AST · строки 124–125

```
125 Пустое тело функции.
```

<a id="sym-432702"></a>

## BlackmagicDesign::IInputEventCallback::FFrameReceivedInfo::FFrameReceivedInfo

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 127 · function

```
BlackmagicDesign::IInputEventCallback::FFrameReceivedInfo::FFrameReceivedInfo()
```

Границы Ctags · строки 127–133

```
133 Пустое тело функции.
```

<a id="sym-432703"></a>

## BlackmagicDesign::IOutputEventCallback::~IOutputEventCallback

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 137 · function

```
BlackmagicDesign::IOutputEventCallback::~IOutputEventCallback()
```

AST · строки 137–138

```
138 Пустое тело функции.
```

<a id="sym-432704"></a>

## BlackmagicDesign::IOutputEventCallback::FFrameSentInfo::FFrameSentInfo

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 140 · function

```
BlackmagicDesign::IOutputEventCallback::FFrameSentInfo::FFrameSentInfo()
```

Границы Ctags · строки 140–142

```
142 Пустое тело функции.
```

<a id="sym-432705"></a>

## BlackmagicDesign::BlackmagicDeviceScanner::BlackmagicDeviceScanner

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 148 · function

```
BlackmagicDesign::BlackmagicDeviceScanner::BlackmagicDeviceScanner()
```

AST · строки 148–151

```
150 Записывает в Scanner значение new BlackmagicDesign::Private::DeviceScanner()
```

<a id="sym-432706"></a>

## BlackmagicDesign::BlackmagicDeviceScanner::~BlackmagicDeviceScanner

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 153 · function

```
BlackmagicDesign::BlackmagicDeviceScanner::~BlackmagicDeviceScanner()
```

AST · строки 153–156

```
155 Операция — delete Scanner
```

<a id="sym-432707"></a>

## BlackmagicDesign::BlackmagicDeviceScanner::GetNumDevices

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 158 · function

```
int32_t BlackmagicDesign::BlackmagicDeviceScanner::GetNumDevices() const
```

Возвращает результат Scanner->GetNumDevices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает Scanner->GetNumDevices()
```

<a id="sym-432708"></a>

## BlackmagicDesign::BlackmagicDeviceScanner::GetDeviceTextId

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 163 · function

```
bool BlackmagicDesign::BlackmagicDeviceScanner::GetDeviceTextId(int32_t InDeviceIndex,FormatedTextType & OutTextId) const
```

Возвращает результат Scanner->GetDeviceTextId с аргументами InDeviceIndex, OutTextId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает Scanner->GetDeviceTextId(InDeviceIndex, OutTextId)
```

<a id="sym-432709"></a>

## BlackmagicDesign::BlackmagicDeviceScanner::GetDeviceInfo

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 168 · function

```
bool BlackmagicDesign::BlackmagicDeviceScanner::GetDeviceInfo(int32_t InDeviceIndex,DeviceInfo & OutDeviceInfo) const
```

Возвращает результат Scanner->GetDeviceInfo с аргументами InDeviceIndex, OutDeviceInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает Scanner->GetDeviceInfo(InDeviceIndex, OutDeviceInfo)
```

<a id="sym-432710"></a>

## BlackmagicDesign::BlackmagicVideoFormats::VideoFormatDescriptor::VideoFormatDescriptor

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 175 · function

```
BlackmagicDesign::BlackmagicVideoFormats::VideoFormatDescriptor::VideoFormatDescriptor()
```

Границы Ctags · строки 175–177

```
177 Пустое тело функции.
```

<a id="sym-432711"></a>

## BlackmagicDesign::BlackmagicVideoFormats::BlackmagicVideoFormats

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 179 · function

```
BlackmagicDesign::BlackmagicVideoFormats::BlackmagicVideoFormats(int32_t InDeviceId,bool bForOutput)
```

AST · строки 179–182

```
181 Записывает в Formats значение new BlackmagicDesign::Private::VideoFormatsScanner(InDeviceId, bForOutput)
```

<a id="sym-432712"></a>

## BlackmagicDesign::BlackmagicVideoFormats::~BlackmagicVideoFormats

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 184 · function

```
BlackmagicDesign::BlackmagicVideoFormats::~BlackmagicVideoFormats()
```

AST · строки 184–187

```
186 Операция — delete Formats
```

<a id="sym-432713"></a>

## BlackmagicDesign::BlackmagicVideoFormats::GetNumSupportedFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 189 · function

```
int32_t BlackmagicDesign::BlackmagicVideoFormats::GetNumSupportedFormat() const
```

AST · строки 189–192

```
191 Возвращает (int32_t)Formats->FormatList.size()
```

<a id="sym-432714"></a>

## BlackmagicDesign::BlackmagicVideoFormats::GetSupportedFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 194 · function

```
BlackmagicVideoFormats::VideoFormatDescriptor BlackmagicDesign::BlackmagicVideoFormats::GetSupportedFormat(int32_t InIndex) const
```

AST · строки 194–201

```
196 Если (InIndex < Formats->FormatList.size())
198   Возвращает Formats->FormatList[InIndex]
200 Возвращает BlackmagicVideoFormats::VideoFormatDescriptor()
```

<a id="sym-432715"></a>

## BlackmagicDesign::ApiInitialization

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 206 · function

```
bool BlackmagicDesign::ApiInitialization()
```

AST · строки 206–215

```
208 Объявляет — bool bResult = BlackmagicPlatform::InitializeAPI();
209 Если (bResult)
211   Вызывает Private::FDevice::CreateInstance()
212   Записывает в bResult значение Private::FDevice::GetDevice() != nullptr
214 Возвращает bResult
```

<a id="sym-432716"></a>

## BlackmagicDesign::ApiUninitialization

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 217 · function

```
void BlackmagicDesign::ApiUninitialization()
```

AST · строки 217–224

```
219 Если (Private::FDevice::GetDevice() != nullptr)
221   Вызывает Private::FDevice::DestroyInstance()
223 Вызывает BlackmagicPlatform::ReleaseAPI()
```

<a id="sym-432717"></a>

## BlackmagicDesign::RegisterCallbackForChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 226 · function

```
FUniqueIdentifier BlackmagicDesign::RegisterCallbackForChannel(const FChannelInfo & InChannelInfo,const FInputChannelOptions & InChannelOptions,ReferencePtr<IInputEventCallback> InCallback)
```

AST · строки 226–235

```
228 Если (Private::FDevice::GetDevice() == nullptr)
230   Вызывает UE_LOGF(LogBlackmagicCore, Error,"The api is not initialized")
231   Возвращает FUniqueIdentifier()
234 Возвращает Private::FDevice::GetDevice()->RegisterChannel(InChannelInfo, InChannelOptions, std::move(InCallback))
```

<a id="sym-432718"></a>

## BlackmagicDesign::UnregisterCallbackForChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 237 · function

```
void BlackmagicDesign::UnregisterCallbackForChannel(const FChannelInfo & InChannelInfo,FUniqueIdentifier InIdentifier)
```

AST · строки 237–246

```
239 Если (Private::FDevice::GetDevice() == nullptr)
241   Вызывает UE_LOGF(LogBlackmagicCore, Error,"The api is not initialized")
242   Завершает вызов без значения
245 Вызывает Private::FDevice::GetDevice()->UnregisterCallbackForChannel(InChannelInfo, InIdentifier)
```

<a id="sym-432719"></a>

## BlackmagicDesign::RegisterOutputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 248 · function

```
FUniqueIdentifier BlackmagicDesign::RegisterOutputChannel(const FChannelInfo & InChannelInfo,const FOutputChannelOptions & InChannelOptions,ReferencePtr<IOutputEventCallback> InCallback)
```

AST · строки 248–257

```
250 Если (Private::FDevice::GetDevice() == nullptr)
252   Вызывает UE_LOGF(LogBlackmagicCore, Error,"The api is not initialized")
253   Возвращает FUniqueIdentifier()
256 Возвращает Private::FDevice::GetDevice()->RegisterOutputChannel(InChannelInfo, InChannelOptions, std::move(InCallback))
```

<a id="sym-432720"></a>

## BlackmagicDesign::UnregisterOutputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 259 · function

```
void BlackmagicDesign::UnregisterOutputChannel(const FChannelInfo & InChannelInfo,FUniqueIdentifier InIdentifier,bool bCallCompleted)
```

AST · строки 259–268

```
261 Если (Private::FDevice::GetDevice() == nullptr)
263   Вызывает UE_LOGF(LogBlackmagicCore, Error,"The api is not initialized")
264   Завершает вызов без значения
267 Вызывает Private::FDevice::GetDevice()->UnregisterOutputChannel(InChannelInfo, InIdentifier)
```

<a id="sym-432721"></a>

## BlackmagicDesign::SendVideoFrameData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 270 · function

```
bool BlackmagicDesign::SendVideoFrameData(const FChannelInfo & InChannelInfo,const FFrameDescriptor & InFrame)
```

AST · строки 270–279

```
272 Если (Private::FDevice::GetDevice() == nullptr)
274   Вызывает UE_LOGF(LogBlackmagicCore, Error,"The api is not initialized")
275   Возвращает false
278 Возвращает Private::FDevice::GetDevice()->SendVideoFrameData(InChannelInfo, InFrame)
```

<a id="sym-432722"></a>

## BlackmagicDesign::SendVideoFrameData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 281 · function

```
bool BlackmagicDesign::SendVideoFrameData(const FChannelInfo & InChannelInfo,FFrameDescriptor_GPUDMA & InFrame)
```

AST · строки 281–295

```
283 Ветка препроцессора — #if PLATFORM_WINDOWS
284   Если (Private::FDevice::GetDevice() == nullptr)
286     Вызывает UE_LOGF(LogBlackmagicCore, Error,"The api is not initialized")
287     Возвращает false
290   Возвращает Private::FDevice::GetDevice()->SendVideoFrameData(InChannelInfo, InFrame)
291   Ветка препроцессора — #else
292     Вызывает UE_LOGF(LogBlackmagicCore, Error,"GPU DMA is not available on linux.")
293     Возвращает false
```

<a id="sym-432723"></a>

## BlackmagicDesign::ShouldCaptureThisFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 297 · function

```
bool BlackmagicDesign::ShouldCaptureThisFrame(const FChannelInfo & InChannelInfo,::FTimecode Timecode,uint32 FrameNumber)
```

AST · строки 297–300

```
299 Возвращает Private::FDevice::GetDevice()->ShouldCaptureThisFrame(InChannelInfo, Timecode, FrameNumber)
```

<a id="sym-432724"></a>

## BlackmagicDesign::SendAudioSamples

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicLib.cpp, строка 302 · function

```
bool BlackmagicDesign::SendAudioSamples(const FChannelInfo & InChannelInfo,const FAudioSamplesDescriptor & InSamples)
```

AST · строки 302–311

```
304 Если (Private::FDevice::GetDevice() == nullptr)
306   Вызывает UE_LOGF(LogBlackmagicCore, Error,"The api is not initialized")
307   Возвращает false
310 Возвращает Private::FDevice::GetDevice()->SendAudioSamples(InChannelInfo, InSamples)
```

<a id="sym-432725"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::FOutputChannelNotificationCallback

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 29 · function

```
BlackmagicDesign::Private::FOutputChannelNotificationCallback::FOutputChannelNotificationCallback(FOutputChannel * InOwner,IDeckLinkOutput * InDeckLinkOutput)
```

AST · строки 29–34

```
30 Инициализирует — : OutputChannel(InOwner) , DeckLinkOutput(InDeckLinkOutput) , RefCount(1)
33 Пустое тело функции.
```

<a id="sym-432726"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::QueryInterface

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 36 · function

```
HRESULT BlackmagicDesign::Private::FOutputChannelNotificationCallback::QueryInterface(REFIID iid,LPVOID * ppv)
```

AST · строки 36–39

```
38 Возвращает E_NOINTERFACE
```

<a id="sym-432727"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::AddRef

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 41 · function

```
ULONG BlackmagicDesign::Private::FOutputChannelNotificationCallback::AddRef()
```

AST · строки 41–44

```
43 Возвращает ++RefCount
```

<a id="sym-432728"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::Release

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 46 · function

```
ULONG BlackmagicDesign::Private::FOutputChannelNotificationCallback::Release()
```

AST · строки 46–55

```
48 Операция — --RefCount
49 Если (RefCount == 0)
51   Операция — delete this
52   Возвращает 0
54 Возвращает RefCount
```

<a id="sym-432729"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::ScheduledFrameCompleted

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 57 · function

```
HRESULT BlackmagicDesign::Private::FOutputChannelNotificationCallback::ScheduledFrameCompleted(IDeckLinkVideoFrame * InCompletedFrame,BMDOutputFrameCompletionResult InResult)
```

AST · строки 57–63

```
59 Вызывает check(OutputChannel)
60 Вызывает OutputChannel->OnScheduledFrameCompleted(InCompletedFrame, InResult)
62 Возвращает S_OK
```

<a id="sym-432730"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::ScheduledPlaybackHasStopped

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 65 · function

```
HRESULT BlackmagicDesign::Private::FOutputChannelNotificationCallback::ScheduledPlaybackHasStopped()
```

AST · строки 65–76

```
67 Вызывает check(OutputChannel)
69 Объявляет — std::lock_guard<std::mutex> Lock(OutputChannel->CallbackMutex);
70 Перебор — for (FOutputChannel::FListener& Listener : OutputChannel->Listeners)
72   Вызывает Listener.Callback->OnPlaybackStopped()
75 Возвращает S_OK
```

<a id="sym-432731"></a>

## BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::FOutputChannelRenderAudioCallback

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 78 · function

```
BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::FOutputChannelRenderAudioCallback(FOutputChannel * InOwner,IDeckLinkOutput * InDeckLinkOutput)
```

AST · строки 78–83

```
79 Инициализирует — : OutputChannel(InOwner) , DeckLinkOutput(InDeckLinkOutput) , RefCount(1)
82 Пустое тело функции.
```

<a id="sym-432732"></a>

## BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::RenderAudioSamples

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 85 · function

```
HRESULT BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::RenderAudioSamples(BOOL Preroll)
```

AST · строки 85–89

```
87 Вызывает check(OutputChannel)
88 Возвращает OutputChannel->OnRenderAudio(Preroll) ? S_OK : S_FALSE
```

<a id="sym-432733"></a>

## BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::QueryInterface

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 91 · function

```
HRESULT BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::QueryInterface(REFIID iid,LPVOID * ppv)
```

AST · строки 91–94

```
93 Возвращает E_NOINTERFACE
```

<a id="sym-432734"></a>

## BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::AddRef

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 96 · function

```
ULONG BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::AddRef()
```

AST · строки 96–99

```
98 Возвращает ++RefCount
```

<a id="sym-432735"></a>

## BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::Release

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 101 · function

```
ULONG BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::Release()
```

AST · строки 101–110

```
103 Операция — --RefCount
104 Если (RefCount == 0)
106   Операция — delete this
107   Возвращает 0
109 Возвращает RefCount
```

<a id="sym-432736"></a>

## BlackmagicDesign::Private::EncodeTimecodeInTexel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 112 · function

```
void BlackmagicDesign::Private::EncodeTimecodeInTexel(BMDPixelFormat PixelFormat,BlackmagicDesign::FTimecode Timecode,void * Buffer,int32 Width,int32 Height,int32 XOffset=0,int32 YOffset=0)
```

AST · строки 112–137

```
114 Выбор ветви — switch (PixelFormat)
116   Ветка bmdFormat8BitYUV
118     Объявляет — FMediaIOCoreEncodeTime EncodeTime(EMediaIOCoreEncodePixelFormat::CharUYVY, Buffer, Width * 4, Width * 2, Height, XOffset, YOffset);
119     Вызывает EncodeTime.Render(Timecode.Hours, Timecode.Minutes, Timecode.Seconds, Timecode.Frames)
120     Выходит из ближайшего цикла или switch — break;
122   Ветка bmdFormat8BitBGRA
124     Объявляет — FMediaIOCoreEncodeTime EncodeTime(EMediaIOCoreEncodePixelFormat::CharBGRA, Buffer, Width * 4, Width, Height, XOffset, YOffset);
125     Вызывает EncodeTime.Render(Timecode.Hours, Timecode.Minutes, Timecode.Seconds, Timecode.Frames)
126     Выходит из ближайшего цикла или switch — break;
128   Ветка bmdFormat10BitYUV
130     Объявляет — FMediaIOCoreEncodeTime EncodeTime(EMediaIOCoreEncodePixelFormat::YUVv210, Buffer, Width * 16, Width * 6, Height, XOffset, YOffset);
131     Вызывает EncodeTime.Render(Timecode.Hours, Timecode.Minutes, Timecode.Seconds, Timecode.Frames)
132     Выходит из ближайшего цикла или switch — break;
134   Ветка default
135     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-432737"></a>

## BlackmagicDesign::Private::FOutputChannel::FOutputFrame::FOutputFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 143 · function

```
BlackmagicDesign::Private::FOutputChannel::FOutputFrame::FOutputFrame()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 143–150

```
149 Вызывает Clear()
```

<a id="sym-432738"></a>

## BlackmagicDesign::Private::FOutputChannel::FOutputFrame::~FOutputFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 152 · function

```
BlackmagicDesign::Private::FOutputChannel::FOutputFrame::~FOutputFrame()
```

Границы Ctags · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-432739"></a>

## BlackmagicDesign::Private::FOutputChannel::FOutputFrame::Clear

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 156 · function

```
void BlackmagicDesign::Private::FOutputChannel::FOutputFrame::Clear()
```

Границы Ctags · строки 156–164

```
158 Записывает в CopiedVideoBufferSize значение 0
159 Записывает в FrameIdentifier значение InvalidFrameIdentifier
160 Записывает в FrameIdentifierF2 значение InvalidFrameIdentifier
161 Записывает в bVideoLineFilled значение false
162 Записывает в bVideoF2LineFilled значение false
163 Записывает в bVideoScheduled значение false
```

<a id="sym-432740"></a>

## BlackmagicDesign::Private::FOutputChannel::FOutputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 168 · function

```
BlackmagicDesign::Private::FOutputChannel::FOutputChannel(const FChannelInfo & InChannelInfo,const FOutputChannelOptions InChannelOptions)
```

AST · строки 168–205

```
169 Инициализирует — : ChannelInfo(InChannelInfo) , ChannelOptions(InChannelOptions) , DeckLink(nullptr) , DeckLinkAttributes(nullptr) , DeckLinkOutput(nullptr) , DeckLinkConfiguration(nullptr) , Keyer(nullptr) , NotificationCallback(nullptr) , RenderAudioCallback(nullptr) , bAudioOutputStarted(false) , bVideoOutputStarted(false) , VideoOutputFlags(bmdVideoOutputFlagDefault) , PixelFormat(bmdFormat8BitYUV) , DisplayMode(bmdModeHD1080p24) , bOutputTimecode(false) , DeviceTimecodeFormat(ENUM(BMDTimecodeFormat)::bmdTimecodeRP188Any) , bWaitForInterlacedOddFieldActive(false) , bScheduleAudioSamplesActive(false) , bScheduleVideoActive(false) , InFlightFrames(0) , LostFrameCounter(0) , DroppedFrameCounter(0) , QueuedDroppedFrameCount(0) , NumBufferedAudioSamples(0) , bIsWaitingForInterlaceEvent(false) , AudioPacketPool(200) , bIsSSE2Available(IsSSE2Available()) , bIsFieldAEven(true) , bIsFirstFetch(true) , bIsPrerollingAudio(true) , bPlaybackStopped(false)
203 Пустое тело функции.
```

<a id="sym-432741"></a>

## BlackmagicDesign::Private::FOutputChannel::Initialize

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 207 · function

```
bool BlackmagicDesign::Private::FOutputChannel::Initialize()
```

AST с фрагментами · строки 207–323

```
209 Если (!InitializeDeckLink())
211   Возвращает false
214 Если (!InitializeInterfaces())
216   Возвращает false
220 Объявляет — int64_t VideoCapabilities = 0;
221 Объявляет — HRESULT Result = DeckLinkAttributes->GetInt(ENUM(BMDDeckLinkAttributeID)::BMDDeckLinkVideoIOSupport, &VideoCapabilities);
222 Если (Result != S_OK)
224   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Couldn't get the attribute flags for device '%d'.", ChannelInfo.DeviceIndex)
225   Возвращает false
228 Если ((VideoCapabilities & bmdDeviceSupportsPlayback) == 0)
230   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Device '%d' doesn't support playback mode.", ChannelInfo.DeviceIndex)
231   Возвращает false
234 Операция — VideoOutputFlags = ENUM(BMDVideoOutputFlags)::bmdVideoOutputFlagDefault
235 Если (ChannelOptions.TimecodeFormat != ETimecodeFormat::TCF_None)
237   Операция — VideoOutputFlags = ENUM(BMDVideoOutputFlags)::bmdVideoOutputRP188
238   Если (Helpers::ETimecodeFormatToBMDTimecodeFormat(ChannelOptions.TimecodeFormat, DeviceTimecodeFormat))
240     Записывает в bOutputTimecode значение true
244 Если (!InitializeLinkConfiguration())
246   Возвращает false
249 Если (!VerifyIfDeviceUsed())
251   Возвращает false
254 Записывает в Allocator значение new CustomAllocator()
255 Вызывает DeckLinkOutput->SetVideoOutputFrameMemoryAllocator(Allocator)
258 Если (!InitializeFrameBuffer())
260   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not create output buffers for device '%d'.", ChannelInfo.DeviceIndex)
261   Возвращает false
264 Записывает в DisplayMode значение static_cast<BMDDisplayMode>(ChannelOptions.FormatInfo.DisplayMode)
265 Если (!Helpers::EPixelFormatToBMDPixelFormat(ChannelOptions.PixelFormat, PixelFormat))
267   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not find the pixel format '%d'.", (int32_t)ChannelOptions.PixelFormat)
268   Возвращает false
271 Если (!VerifyFormatSupport())
273   Возвращает false
276 Если (!InitializeKeyer())
278   Возвращает false
282 Записывает в NotificationCallback значение new FOutputChannelNotificationCallback(this, DeckLinkOutput)
283 Если (NotificationCallback == nullptr)
285   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not create notification callback object for device '%d'.", ChannelInfo.DeviceIndex)
286   Возвращает false
289 Записывает в RenderAudioCallback значение new FOutputChannelRenderAudioCallback(this, DeckLinkOutput)
292 Записывает в Result значение DeckLinkOutput->SetScheduledFrameCompletionCallback(NotificationCallback)
293 Если (Result != S_OK)
295   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not set callback for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
296   Возвращает false
299 Если (FGPUTextureTransferModule::Get().IsEnabled() && FGPUTextureTransferModule::Get().IsInitialized())
301   Записывает в TextureTransfer значение FGPUTextureTransferModule::Get().GetTextureTransfer()
304 Если (ChannelOptions.bOutputAudio)
306   Если (!InitializeAudio())
308     Возвращает false
312 Если (!InitializeVideo())
314   Возвращает false
317 Если (!InitializeWaitForInterlacedOddFieldEvent())
319   Возвращает false
322 Возвращает true
```

<a id="sym-432742"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeDeckLink

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 325 · function

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeDeckLink()
```

AST · строки 325–335

```
327 Записывает в DeckLink значение Helpers::GetDeviceForIndex(ChannelInfo.DeviceIndex)
328 Если (DeckLink == nullptr)
330   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not find the device '%d'.", ChannelInfo.DeviceIndex)
331   Возвращает false
334 Возвращает true
```

<a id="sym-432743"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeInterfaces

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 337 · function

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeInterfaces()
```

AST · строки 337–366

```
339 Вызывает check(DeckLink)
342 Объявляет — HRESULT Result = DeckLink->QueryInterface(IID_IDeckLinkProfileAttributes, (void**)&DeckLinkAttributes);
343 Если (Result != S_OK)
345   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not obtain the IDeckLinkAttributes interface for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
346   Возвращает false
350 Записывает в Result значение DeckLink->QueryInterface(IID_IDeckLinkOutput, (void**)&DeckLinkOutput)
351 Если (Result != S_OK)
353   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not obtain the IDeckLinkOutput interface for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
354   Возвращает false
358 Записывает в Result значение DeckLink->QueryInterface(IID_IDeckLinkConfiguration, (void**)&DeckLinkConfiguration)
359 Если (Result != S_OK)
361   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not obtain the IDeckLinkConfiguration interface for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
362   Возвращает false
365 Возвращает true
```

<a id="sym-432744"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeLinkConfiguration

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 368 · function

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeLinkConfiguration()
```

AST · строки 368–418

```
370 Вызывает check(DeckLink)
371 Вызывает check(DeckLinkAttributes)
372 Вызывает check(DeckLinkConfiguration)
374 Объявляет — BMDLinkConfiguration Configuration;
375 Выбор ветви — switch (ChannelOptions.LinkConfiguration)
377   Ветка ELinkConfiguration::SingleLink
378     Записывает в Configuration значение bmdLinkConfigurationSingleLink
379     Выходит из ближайшего цикла или switch — break;
380   Ветка ELinkConfiguration::DualLink
381     Записывает в Configuration значение bmdLinkConfigurationDualLink
382     Выходит из ближайшего цикла или switch — break;
383   Ветка ELinkConfiguration::QuadLinkTSI
384   Ветка ELinkConfiguration::QuadLinkSqr
385     Записывает в Configuration значение bmdLinkConfigurationQuadLink
386     Выходит из ближайшего цикла или switch — break;
387   Ветка default
388     Вызывает check(false)
389     Возвращает false
392 Объявляет — HRESULT Result = DeckLinkConfiguration->SetInt(bmdDeckLinkConfigSDIOutputLinkConfiguration, (int64_t)Configuration);
393 Если (Result != S_OK)
395   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not change device '%d' link mode.", ChannelInfo.DeviceIndex)
396   Возвращает false
399 Если (Configuration == bmdLinkConfigurationQuadLink)
401   Объявляет — BOOL bCurrentValue = ChannelOptions.LinkConfiguration == ELinkConfiguration::QuadLinkSqr;
402   Записывает в Result значение DeckLinkConfiguration->SetFlag(bmdDeckLinkConfigQuadLinkSDIVideoOutputSquareDivisionSplit, bCurrentValue)
405   Если (Result == E_NOTIMPL && ChannelOptions.LinkConfiguration == ELinkConfiguration::QuadLinkSqr)
407     Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not change device '%d' Quad-link output. It is not supported by the device.", ChannelInfo.DeviceIndex)
408     Возвращает false
410   Иначе
410     Если (Result == E_FAIL && Result == E_INVALIDARG)
412       Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not change device %d Quad-link output to Square Division Quad Split mode.", ChannelInfo.DeviceIndex)
413       Возвращает false
417 Возвращает true
```

<a id="sym-432745"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeFrameBuffer

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 420 · function

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeFrameBuffer()
```

AST · строки 420–487

```
422 Вызывает check(DeckLinkOutput)
424 Вызывает LastScheduledFrame.store(nullptr)
426 Объявляет — bool bSuccess = true;
427 Если (ChannelOptions.NumberOfBuffers > 0)
429   Объявляет — const int32_t VideoWidth = ChannelOptions.FormatInfo.Width;
430   Объявляет — const int32_t VideoHeight = ChannelOptions.FormatInfo.Height;
431   Объявляет — int32_t VideoStride = VideoWidth * 4;
432   Объявляет — BMDPixelFormat InputPixelFormat = bmdFormat8BitYUV;
434   Если (Helpers::Is8Bits(ChannelOptions.PixelFormat))
436     Если (ChannelOptions.bOutputKey)
438       Записывает в VideoStride значение VideoWidth * 4
439       Записывает в InputPixelFormat значение bmdFormat8BitBGRA
441     Иначе
443       Записывает в VideoStride значение VideoWidth * 2
444       Записывает в InputPixelFormat значение bmdFormat8BitYUV
447   Иначе
450     Записывает в VideoStride значение (((VideoWidth + 47) / 48) * 48) * 16 / 6
451     Записывает в InputPixelFormat значение bmdFormat10BitYUV
454   Объявляет — bool bFailed = false;
455   Вызывает AllFrames.reserve(ChannelOptions.NumberOfBuffers)
456   Цикл — for (uint32_t Index = 0; Index < ChannelOptions.NumberOfBuffers; ++Index)
458     Объявляет — IDeckLinkMutableVideoFrame* NewBlackmagicFrame = nullptr;
459     Объявляет — HRESULT Result = DeckLinkOutput->CreateVideoFrame(VideoWidth, VideoHeight, VideoStride, InputPixelFormat, bmdFrameFlagDefault, &NewBlackmagicFrame);
461     Если (Result == S_OK)
463       Объявляет — FOutputFrame* NewFrame = new FOutputFrame();
464       Записывает в NewFrame->BlackmagicFrame значение ReferencePtr<FDecklinkVideoFrame>(new FDecklinkVideoFrame(NewBlackmagicFrame, ChannelOptions.HDRMetadata))
465       Вызывает AllFrames.push_back(NewFrame)
466       Вызывает FrameReadyToWrite.push_back(NewFrame)
468     Иначе
470       Записывает в bFailed значение true
471       Выходит из ближайшего цикла или switch — break;
475   Если (bFailed)
477     Перебор — for (auto Frame : AllFrames)
479       Операция — delete Frame
481     Вызывает AllFrames.clear()
482     Записывает в bSuccess значение false
486 Возвращает bSuccess
```

<a id="sym-432746"></a>

## BlackmagicDesign::Private::FOutputChannel::OnScheduledFrameCompleted

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 489 · function

```
void BlackmagicDesign::Private::FOutputChannel::OnScheduledFrameCompleted(IDeckLinkVideoFrame * InCompletedFrame,BMDOutputFrameCompletionResult InResult)
```

AST с фрагментами · строки 489–582

```
493 Объявляет — IOutputEventCallback::FFrameSentInfo Info;
494 Записывает в Info.FramesLost значение LostFrameCounter
495 Записывает в Info.FramesDropped значение DroppedFrameCounter
497 Объявляет — std::lock_guard<std::mutex> Lock(CallbackMutex);
498 Перебор — for (FOutputChannel::FListener& Listener : Listeners)
500   Вызывает Listener.Callback->OnOutputFrameCopied(Info)
505 Если (WaitForInterlacedOddFieldCondition)
507   Вызывает WaitForInterlacedOddFieldCondition->notify_one()
511 Операция — --InFlightFrames
513 Объявляет — FOutputFrame* FoundFrame = nullptr;
514 Перебор — for (FOutputFrame* FrameItt : AllFrames)
516   Если (FrameItt->BlackmagicFrame == InCompletedFrame)
518     Записывает в FoundFrame значение FrameItt
519     Выходит из ближайшего цикла или switch — break;
523 Вызывает UE_LOGF(LogBlackmagicCore, Verbose, "\tOnScheduledFrame %d, %d:%d", FoundFrame->FrameIdentifier, FoundFrame->Timecode.Seconds, FoundFrame->Timecode.Frames)
525 Вызывает check(FoundFrame)
526 Если (FoundFrame->InFlightCount == 0)
528   Вызывает UE_LOGF(LogBlackmagicCore, Error,"No frame is currently in flight, verify that the engine framerate is high enough to support the output framerate.")
530 Иначе
532   Операция — --FoundFrame->InFlightCount
539 Если (InResult != ENUM(BMDOutputFrameCompletionResult)::bmdOutputFrameCompleted)
541   Вызывает AdvanceTime()
543   Если (InResult == ENUM(BMDOutputFrameCompletionResult)::bmdOutputFrameFlushed || InResult == ENUM(BMDOutputFrameCompletionResult)::bmdOutputFrameDropped)
545     Операция — ++QueuedDroppedFrameCount
551 Вызывает std::lock(FrameLock, ScheduleLock)
552 Объявляет — std::lock_guard<std::mutex> FrameLockGuard(FrameLock, std::adopt_lock);
553 Объявляет — std::lock_guard<std::mutex> ScheduleLockGuard(ScheduleLock, std::adopt_lock);
557 Если (FoundFrame->InFlightCount == 0 && (InFlightFrames > 0 || FoundFrame != LastScheduledFrame))
559   Вызывает FoundFrame->Clear()
560   Вызывает FrameReadyToWrite.push_back(FoundFrame)
565 Если (InFlightFrames <= 0)
567   Операция — ++QueuedDroppedFrameCount
568   Если (ChannelOptions.bScheduleInDifferentThread)
570     Вызывает WaitForVideoScheduleCondition.notify_one()
573   Вызывает UE_LOGF(LogBlackmagicCore, Verbose, "\tResending last frame: %d", LastScheduledFrame.load()->FrameIdentifier)
574   Вызывает ScheduleOutputFrame(LastScheduledFrame)
576 Иначе
578   Обновляет DroppedFrameCounter операцией += с QueuedDroppedFrameCount
579   Записывает в QueuedDroppedFrameCount значение 0
```

<a id="sym-432747"></a>

## BlackmagicDesign::Private::FOutputChannel::OnRenderAudio

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 584 · function

```
bool BlackmagicDesign::Private::FOutputChannel::OnRenderAudio(BOOL bPreRoll)
```

AST · строки 584–605

```
587 Объявляет — uint32_t BufferedSamples = 0;
588 Если (DeckLinkOutput->GetBufferedAudioSampleFrameCount(&BufferedSamples) != S_OK)
590   Возвращает false
594 Ветка препроцессора — #if AUDIO_DEBUGGING
595   Объявляет — auto millisec_since_epoch = std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::system_clock::now().time_since_epoch()).count();
596   Вызывает UE_LOGF(LogBlackmagicCore, Warning,"RenderAudio, %d, NumSamples: %d", millisec_since_epoch, BufferedSamples)
599 Объявляет — std::unique_lock<std::mutex> lock(WaitForAudioRenderMutex);
600 Записывает в NumBufferedAudioSamples значение BufferedSamples
603 Вызывает WaitForAudioRenderCondition.notify_one()
604 Возвращает true
```

<a id="sym-432748"></a>

## BlackmagicDesign::Private::FOutputChannel::UnregisterBuffers

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 607 · function

```
void BlackmagicDesign::Private::FOutputChannel::UnregisterBuffers()
```

AST · строки 607–623

```
609 Ветка препроцессора — #if PLATFORM_WINDOWS
610   Если (bRegisteredDMABuffers && TextureTransfer && ChannelOptions.bUseGPUDMA)
612     Перебор — for (FOutputFrame* Frame : AllFrames)
614       Если (Frame)
616         Объявляет — void* Buffer = nullptr;
617         Вызывает Frame->BlackmagicFrame->GetBytes(&Buffer)
618         Вызывает TextureTransfer->UnregisterBuffer(Buffer)
```

<a id="sym-432749"></a>

## BlackmagicDesign::Private::FOutputChannel::ScheduleOutputFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 625 · function

```
bool BlackmagicDesign::Private::FOutputChannel::ScheduleOutputFrame(FOutputFrame * InFrame)
```

AST · строки 625–694

```
627 Объявляет — std::lock_guard<std::mutex> Lock(ScheduleLock);
628 Вызывает AdvanceTime()
630 Если (bOutputTimecode)
632   Вызывает EmbedTimecodeInFrame(InFrame)
635 Объявляет — void* DestinationBuffer;
636 Вызывает InFrame->BlackmagicFrame->GetBytes(&DestinationBuffer)
638 Объявляет — const int32_t VideoHeight = ChannelOptions.FormatInfo.Height;
639 Объявляет — const uint32_t Stride = InFrame->BlackmagicFrame->GetRowBytes();
640 Объявляет — const uint32_t VideoWidth = ChannelOptions.PixelFormat == EPixelFormat::pf_8Bits ? Stride / 4 : Stride / 16;
642 Если (ChannelOptions.FormatInfo.FieldDominance == EFieldDominance::Progressive)
644   Если (ChannelOptions.bEncodeTimecodeInTexel)
646     Вызывает EncodeTimecodeInTexel(PixelFormat, InFrame->Timecode, DestinationBuffer, VideoWidth, VideoHeight)
649 Иначе
651   Если (ChannelOptions.bEncodeTimecodeInTexel)
653     Вызывает EncodeTimecodeInTexel(PixelFormat, InFrame->Timecode, DestinationBuffer, VideoWidth, VideoHeight)
654     Вызывает EncodeTimecodeInTexel(PixelFormat, InFrame->Timecode2, DestinationBuffer, VideoWidth, VideoHeight, 0, 20)
657   Если (InFrame->Timecode.Frames % 2 == 0)
659     Вызывает UE_LOGF(LogBlackmagicCore, VeryVerbose, "Scheduled frame starting with even timecode. (%d)", InFrame->Timecode.Frames)
661   Иначе
663     Вызывает UE_LOGF(LogBlackmagicCore, VeryVerbose, "Scheduled frame starting with odd timecode. (%d)", InFrame->Timecode.Frames)
667 Объявляет — const BMDTimeValue Duration = ChannelOptions.FormatInfo.FrameRateDenominator;
668 Объявляет — const BMDTimeScale Scale = ChannelOptions.FormatInfo.FrameRateNumerator;
669 Объявляет — HRESULT ScheduleVideoResult = DeckLinkOutput->ScheduleVideoFrame(static_cast<IDeckLinkVideoFrame*>(InFrame->BlackmagicFrame.Get()), OutputTime, Duration, Scale);
671 Ветка препроцессора — #if PLATFORM_WINDOWS
673   Если (InFrame != LastScheduledFrame)
675     Объявляет — void* Buffer = nullptr;
676     Вызывает InFrame->BlackmagicFrame->GetBytes(&Buffer)
677     Если (ChannelOptions.bUseGPUDMA && TextureTransfer)
679       Вызывает TextureTransfer->EndSync(Buffer)
684 Если (ScheduleVideoResult == S_OK)
686   Операция — ++InFlightFrames
687   Операция — ++InFrame->InFlightCount
688   Вызывает LastScheduledFrame.store(InFrame)
689   Возвращает true
692 Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not schedule frame for Output device %d", ChannelInfo.DeviceIndex)
693 Возвращает false
```

<a id="sym-432750"></a>

## BlackmagicDesign::Private::FOutputChannel::AdvanceTime

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 696 · function

```
void BlackmagicDesign::Private::FOutputChannel::AdvanceTime()
```

AST · строки 696–699

```
698 Обновляет OutputTime операцией += с ChannelOptions.FormatInfo.FrameRateDenominator
```

<a id="sym-432751"></a>

## BlackmagicDesign::Private::FOutputChannel::GetNumAudioSamplesPerFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 701 · function

```
uint32_t BlackmagicDesign::Private::FOutputChannel::GetNumAudioSamplesPerFrame()
```

AST · строки 701–705

```
703 Объявляет — const uint32_t SampleRate = ChannelOptions.AudioSampleRate == EAudioSampleRate::SR_48kHz ? 48000 : 96000;
704 Возвращает SampleRate * ChannelOptions.FormatInfo.FrameRateDenominator / ChannelOptions.FormatInfo.FrameRateNumerator
```

<a id="sym-432752"></a>

## BlackmagicDesign::Private::FOutputChannel::GetAudioBitDepth

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 707 · function

```
uint8_t BlackmagicDesign::Private::FOutputChannel::GetAudioBitDepth()
```

AST · строки 707–710

```
709 Возвращает ChannelOptions.AudioBitDepth == EAudioBitDepth::Signed_16Bits ? 16 : 32
```

<a id="sym-432753"></a>

## BlackmagicDesign::Private::FOutputChannel::VideoThread_ScheduleVideo

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 712 · function

```
void BlackmagicDesign::Private::FOutputChannel::VideoThread_ScheduleVideo()
```

AST · строки 712–753

```
714 Если (TextureTransfer)
716   Вызывает TextureTransfer->ThreadPrep()
718 Цикл с условием — while (true)
720   Если (!bScheduleVideoActive)
722     Выходит из ближайшего цикла или switch — break;
725   Объявляет — FOutputFrame* OutputFrameToSchedule = nullptr;
728   Объявляет — std::unique_lock<std::mutex> lock(WaitForVideoScheduleMutex);
729   Вызывает WaitForVideoScheduleCondition.wait(lock, [this]() { return !bScheduleVideoActive || InFlightFrames <= 1; })
731   Вызывает VideoFramesToSchedule.Pop(OutputFrameToSchedule)
733   Если (OutputFrameToSchedule)
735     Ветка препроцессора — #if PLATFORM_WINDOWS
736       Если (ChannelOptions.bUseGPUDMA && TextureTransfer)
738         Объявляет — void* DestinationBuffer;
739         Вызывает OutputFrameToSchedule->BlackmagicFrame->GetBytes(&DestinationBuffer)
740         Вызывает TextureTransfer->BeginSync(DestinationBuffer, UE::GPUTextureTransfer::ETransferDirection::GPU_TO_CPU)
744     Вызывает ScheduleOutputFrame(OutputFrameToSchedule)
749 Если (TextureTransfer)
751   Вызывает TextureTransfer->ThreadCleanup()
```

<a id="sym-432754"></a>

## BlackmagicDesign::Private::FOutputChannel::VideoThread_ScheduleVideo::__anon1e61fc2b0102

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 729 · function

```
BlackmagicDesign::Private::FOutputChannel::VideoThread_ScheduleVideo::__anon1e61fc2b0102()
```

Лямбда AST · строки 729–729

```
729 Захват лямбды — [this]
729 Возвращает !bScheduleVideoActive || InFlightFrames <= 1
```

<a id="sym-432755"></a>

## BlackmagicDesign::Private::FOutputChannel::AudioThread_ScheduleAudioSamples

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 755 · function

```
void BlackmagicDesign::Private::FOutputChannel::AudioThread_ScheduleAudioSamples()
```

AST · строки 755–814

```
757 Цикл с условием — while (true)
759   Если (!bScheduleAudioSamplesActive)
761     Выходит из ближайшего цикла или switch — break;
764   Объявляет — HRESULT ScheduleAudioResult = S_OK;
766   Объявляет — FAudioPacket* PacketToSchedule = nullptr;
768   Объявляет — std::unique_lock<std::mutex> lock(WaitForAudioRenderMutex);
769   Вызывает WaitForAudioRenderCondition.wait(lock, [this]() { return !bScheduleAudioSamplesActive || NumBufferedAudioSamples.load() < AudioSamplesWaterLevel * 2; })
771   Если (bIsPrerollingAudio && NumBufferedAudioSamples < AudioSamplesWaterLevel)
773     Записывает в PacketToSchedule значение AudioPacketPool.Acquire()
774     Если (PacketToSchedule)
777       Записывает в PacketToSchedule->NumAudioSamples значение GetNumAudioSamplesPerFrame()
778       Записывает в PacketToSchedule->AudioBufferSize значение PacketToSchedule->NumAudioSamples * (uint8_t)ChannelOptions.NumAudioChannels * GetAudioBitDepth() / 8
779       Вызывает PacketToSchedule->Clear()
781     Иначе
783       Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not preroll audio for Output device %d", ChannelInfo.DeviceIndex)
788   Если (!bIsPrerollingAudio && !PacketToSchedule)
790     Вызывает AudioPacketsToSchedule.Pop(PacketToSchedule)
793   Если (PacketToSchedule)
795     Объявляет — uint32_t SamplesWritten = 0;
796     Записывает в ScheduleAudioResult значение DeckLinkOutput->ScheduleAudioSamples(PacketToSchedule->AudioBuffer, PacketToSchedule->NumAudioSamples, 0, 0, &SamplesWritten)
797     Вызывает AudioPacketPool.Release(PacketToSchedule)
799     Объявляет — uint32_t BufferedSamples = 0;
800     Вызывает DeckLinkOutput->GetBufferedAudioSampleFrameCount(&BufferedSamples)
801     Вызывает NumBufferedAudioSamples.store(BufferedSamples)
802     Ветка препроцессора — #if AUDIO_DEBUGGING
803       Объявляет — auto millisec_since_epoch = std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::system_clock::now().time_since_epoch()).count();
804       Вызывает UE_LOGF(LogBlackmagicCore, Warning,"(%d) Samples Buffered: %d, Expected: %d, Written: %d, PacketsToScheduleSize: %d", millisec_since_epoch, NumBufferedAudioSamples.load(), PacketToSchedule->NumAudioSamples, SamplesWritten, AudioPacketsToSchedule.Size())
809   Если (ScheduleAudioResult != S_OK)
811     Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not schedule audio for Output device %d", ChannelInfo.DeviceIndex)
```

<a id="sym-432756"></a>

## BlackmagicDesign::Private::FOutputChannel::AudioThread_ScheduleAudioSamples::__anon1e61fc2b0202

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 769 · function

```
BlackmagicDesign::Private::FOutputChannel::AudioThread_ScheduleAudioSamples::__anon1e61fc2b0202()
```

Лямбда AST · строки 769–769

```
769 Захват лямбды — [this]
769 Возвращает !bScheduleAudioSamplesActive || NumBufferedAudioSamples.load() < AudioSamplesWaterLevel * 2
```

<a id="sym-432757"></a>

## BlackmagicDesign::Private::FOutputChannel::VerifyFormatSupport

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 816 · function

```
bool BlackmagicDesign::Private::FOutputChannel::VerifyFormatSupport()
```

AST · строки 816–856

```
818 Объявляет — BMDDisplayMode ActualDisplayMode = bmdModeUnknown;
819 Объявляет — BOOL bSupported = FALSE;
820 Объявляет — HRESULT Result = DeckLinkOutput->DoesSupportVideoMode(bmdVideoConnectionUnspecified, DisplayMode, PixelFormat, bmdNoVideoOutputConversion, bmdSupportedVideoModeDefault, &ActualDisplayMode, &bSupported);
821 Если (Result != S_OK || ActualDisplayMode == bmdModeUnknown || !bSupported)
823   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not check if the video mode is supported on device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
824   Возвращает false
827 Объявляет — IDeckLinkDisplayMode* DeckLinkDisplayMode = nullptr;
828 Записывает в Result значение DeckLinkOutput->GetDisplayMode(ActualDisplayMode, &DeckLinkDisplayMode)
829 Если (Result != S_OK || DeckLinkDisplayMode == nullptr)
831   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not get the display mode on device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
832   Возвращает false
835 Объявляет — BMDTimeValue Denominator;
836 Объявляет — BMDTimeScale Numerator;
837 Записывает в Result значение DeckLinkDisplayMode->GetFrameRate(&Denominator, &Numerator)
838 Если (Result != S_OK || Denominator == 0)
840   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not get a valid frame rate for output on device '%d'.", ChannelInfo.DeviceIndex)
841   Возвращает false
844 Записывает в ChannelOptions.FormatInfo.FrameRateNumerator значение (uint32_t)Numerator
845 Записывает в ChannelOptions.FormatInfo.FrameRateDenominator значение (uint32_t)Denominator
847 Вызывает DeckLinkDisplayMode->Release()
849 Если (!bSupported)
851   Вызывает UE_LOGF(LogBlackmagicCore, Error,"The video format '%d' is not support on device '%d'.", DisplayMode, ChannelInfo.DeviceIndex)
852   Возвращает false
855 Возвращает true
```

<a id="sym-432758"></a>

## BlackmagicDesign::Private::FOutputChannel::VerifyIfDeviceUsed

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 858 · function

```
bool BlackmagicDesign::Private::FOutputChannel::VerifyIfDeviceUsed()
```

AST с фрагментами · строки 858–909

```
860 Объявляет — ReferencePtr<IDeckLinkStatus> DeckLinkStatus;
861 Объявляет — HRESULT Result = DeckLink->QueryInterface(IID_IDeckLinkStatus, (void**)&DeckLinkStatus);
862 Если (Result != S_OK)
864   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Couldn't get the DeckLinkStatus for device '%d'.", ChannelInfo.DeviceIndex)
865   Возвращает false
868 Объявляет — int64_t BusyStatus = 0;
869 Записывает в Result значение DeckLinkStatus->GetInt(bmdDeckLinkStatusBusy, &BusyStatus)
870 Если (Result != S_OK)
872   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Couldn't get the Busy status for device '%d'.", ChannelInfo.DeviceIndex)
873   Возвращает false
877 Если ((BusyStatus & bmdDevicePlaybackBusy) != 0)
879   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Device %d can't be used because it's already being used as an output.", ChannelInfo.DeviceIndex)
880   Возвращает false
883 Объявляет — int64_t DuplexStatus = 0;
884 Записывает в Result значение DeckLinkAttributes->GetInt(BMDDeckLinkDuplex, &DuplexStatus)
885 Если (Result != S_OK)
887   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Couldn't get the DuplexMode status for device '%d'.", ChannelInfo.DeviceIndex)
888   Возвращает false
892 Если (DuplexStatus == ENUM(BMDDuplexMode)::bmdDuplexInactive)
894   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Device %d is inactive.", ChannelInfo.DeviceIndex)
895   Возвращает false
899 Если (DuplexStatus == ENUM(BMDDuplexMode)::bmdDuplexHalf)
901   Если ((BusyStatus & bmdDeviceCaptureBusy) != 0)
903     Вызывает UE_LOGF(LogBlackmagicCore, Error,"Device %d can't be used because it's already being used as an input and it can't do output at the same time.", ChannelInfo.DeviceIndex)
904     Возвращает false
908 Возвращает true
```

<a id="sym-432759"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeKeyer

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 911 · function

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeKeyer()
```

AST · строки 911–946

```
913 Вызывает check(DeckLinkConfiguration)
915 Если (ChannelOptions.bOutputKey)
917   Если (!Helpers::Is8Bits(ChannelOptions.PixelFormat))
919     Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Can only key if the pixel format contains alpha.")
922   Объявляет — HRESULT Result = DeckLink->QueryInterface(IID_IDeckLinkKeyer, (void**)&Keyer);
923   Если (Result != S_OK)
925     Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not obtain the IDeckLinkKeyer interface for device '%d'.", ChannelInfo.DeviceIndex)
926     Возвращает false
929   Объявляет — const bool bExternalKeyer = true;
930   Записывает в Result значение Keyer->Enable(bExternalKeyer)
931   Если (Result != S_OK)
933     Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not enable external Keyer for device '%d'. Does the device need special configuration in Blackmagic Desktop Video Setup utility?", ChannelInfo.DeviceIndex)
934     Возвращает false
937   Записывает в Result значение Keyer->SetLevel(255)
938   Если (Result != S_OK)
940     Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not set Keyer level for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
941     Возвращает false
945 Возвращает true
```

<a id="sym-432760"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeAudio

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 948 · function

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeAudio()
```

AST · строки 948–991

```
950 Вызывает check(DeckLinkOutput)
952 Записывает в AudioSamplesWaterLevel значение NumVideoPrerollFrames * (uint32_t)ChannelOptions.AudioSampleRate / (ChannelOptions.FormatInfo.FrameRateNumerator / ChannelOptions.FormatInfo.FrameRateDenominator)
954 Объявляет — BMDAudioSampleType SampleType;
955 Если (ChannelOptions.AudioBitDepth == EAudioBitDepth::Signed_16Bits)
957   Записывает в SampleType значение bmdAudioSampleType16bitInteger
959 Иначе
959   Если (ChannelOptions.AudioBitDepth == EAudioBitDepth::Signed_32Bits)
961     Записывает в SampleType значение bmdAudioSampleType32bitInteger
963   Иначе
965     Вызывает check(false)
966     Вызывает UE_LOGF(LogBlackmagicCore, Error,"Unsupported audio bit depth.")
967     Возвращает false
970 Записывает в bScheduleAudioSamplesActive значение true
971 Записывает в ScheduleAudioSamplesThread значение std::make_unique<std::thread>(&FOutputChannel::AudioThread_ScheduleAudioSamples, this)
972 Вызывает BlackmagicPlatform::SetThreadPriority_TimeCritical(*ScheduleAudioSamplesThread)
975 Если (FAILED(DeckLinkOutput->EnableAudioOutput(bmdAudioSampleRate48kHz, SampleType, static_cast<uint32_t>(ChannelOptions.NumAudioChannels), bmdAudioOutputStreamContinuous)) || FAILED(DeckLinkOutput->SetAudioCallback(RenderAudioCallback)))
978   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not enable audio output for device '%d'.", ChannelInfo.DeviceIndex)
979   Возвращает false
982 Если (FAILED(DeckLinkOutput->BeginAudioPreroll()))
984   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not begin audio preroll for device '%d'.", ChannelInfo.DeviceIndex)
985   Возвращает false
988 Записывает в bAudioOutputStarted значение true
990 Возвращает true
```

<a id="sym-432761"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeVideo

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 993 · function

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeVideo()
```

AST · строки 993–1034

```
995 Вызывает check(DeckLinkOutput)
997 Объявляет — HRESULT Result = DeckLinkOutput->EnableVideoOutput(DisplayMode, VideoOutputFlags);
998 Если (Result != S_OK)
1000   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not enable video output for device '%d'.", ChannelInfo.DeviceIndex)
1001   Возвращает false
1004 Записывает в bVideoOutputStarted значение true
1005 Записывает в OutputTime значение 0
1007 Если (ChannelOptions.bScheduleInDifferentThread)
1009   Записывает в bScheduleVideoActive значение true
1010   Записывает в ScheduleVideoThread значение std::make_unique<std::thread>(&FOutputChannel::VideoThread_ScheduleVideo, this)
1011   Вызывает BlackmagicPlatform::SetThreadPriority_TimeCritical(*ScheduleVideoThread)
1015 Если (!SendPreRollFrames())
1017   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not send preroll frames for device '%d'.", ChannelInfo.DeviceIndex)
1018   Возвращает false
1022 Объявляет — const BMDTimeValue StartTime = 0;
1023 Объявляет — const BMDTimeScale Scale = ChannelOptions.FormatInfo.FrameRateNumerator;
1024 Объявляет — const double PlaybackSpeed = 1.0;
1025 Записывает в Result значение DeckLinkOutput->StartScheduledPlayback(StartTime, Scale, PlaybackSpeed)
1026 Если (Result != S_OK)
1028   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Could not start playback for device '%d' - result = %08x.", ChannelInfo.DeviceIndex, Result)
1029   Возвращает false
1033 Возвращает true
```

<a id="sym-432762"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeWaitForInterlacedOddFieldEvent

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1036 · function

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeWaitForInterlacedOddFieldEvent()
```

AST · строки 1036–1081

```
1038 Если (ChannelOptions.FormatInfo.FieldDominance == EFieldDominance::Interlaced)
1040   Объявляет — auto WaitLambda = [&]() { //Stall for half a frame if in interlaced mode to trigger the artificial field event if (ChannelOptions.FormatInfo.FieldDominance == EFieldDominance::Interlaced) { while (bWaitForInterlacedOddFieldActive) { std::unique_lock<std::mutex> lock(*WaitForInterlacedOddFieldMutex); WaitForInterlacedOddFieldCondition->wait(lock); if (!bWaitForInterlacedOddFieldActive) { return; } //Check for re-entrance if (!bIsWaitingForInterlaceEvent) { bIsWaitingForInterlaceEvent = true; const float SecondsToWait = ((float)ChannelOptions.FormatInfo.FrameRateDenominator / (float)ChannelOptions.FormatInfo.FrameRateNumerator) * 0.5f; Helpers::BlockForAmountOfTime(SecondsToWait); bIsWaitingForInterlaceEvent = false; std::lock_guard<std::mutex> Lock(CallbackMutex); for (FOutputChannel::FListener& Listener : Listeners) { Listener.Callback->OnInterlacedOddFieldEvent(); } } } } };
1073   Записывает в bWaitForInterlacedOddFieldActive значение true
1074   Записывает в WaitForInterlacedOddFieldMutex значение std::make_unique<std::mutex>()
1075   Записывает в WaitForInterlacedOddFieldCondition значение std::make_unique<std::condition_variable>()
1076   Записывает в WaitForInterlacedOddFieldThread значение std::make_unique<std::thread>(WaitLambda)
1077   Вызывает BlackmagicPlatform::SetThreadPriority_TimeCritical(*WaitForInterlacedOddFieldThread)
1080 Возвращает true
```

<a id="sym-432763"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeWaitForInterlacedOddFieldEvent::__anon1e61fc2b0302

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1041 · function

```
BlackmagicDesign::Private::FOutputChannel::InitializeWaitForInterlacedOddFieldEvent::__anon1e61fc2b0302()
```

Лямбда AST · строки 1041–1071

```
1040 Захват лямбды — [&]
1043 Если (ChannelOptions.FormatInfo.FieldDominance == EFieldDominance::Interlaced)
1045   Цикл с условием — while (bWaitForInterlacedOddFieldActive)
1047     Объявляет — std::unique_lock<std::mutex> lock(*WaitForInterlacedOddFieldMutex);
1048     Вызывает WaitForInterlacedOddFieldCondition->wait(lock)
1050     Если (!bWaitForInterlacedOddFieldActive)
1052       Завершает вызов без значения
1056     Если (!bIsWaitingForInterlaceEvent)
1058       Записывает в bIsWaitingForInterlaceEvent значение true
1059       Объявляет — const float SecondsToWait = ((float)ChannelOptions.FormatInfo.FrameRateDenominator / (float)ChannelOptions.FormatInfo.FrameRateNumerator) * 0.5f;
1060       Вызывает Helpers::BlockForAmountOfTime(SecondsToWait)
1061       Записывает в bIsWaitingForInterlaceEvent значение false
1063       Объявляет — std::lock_guard<std::mutex> Lock(CallbackMutex);
1064       Перебор — for (FOutputChannel::FListener& Listener : Listeners)
1066         Вызывает Listener.Callback->OnInterlacedOddFieldEvent()
```

<a id="sym-432764"></a>

## BlackmagicDesign::Private::FOutputChannel::SendPreRollFrames

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1083 · function

```
bool BlackmagicDesign::Private::FOutputChannel::SendPreRollFrames()
```

AST · строки 1083–1112

```
1085 Вызывает check(!FrameReadyToWrite.empty())
1086 Если (FrameReadyToWrite.size() < 3)
1088   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Can't initiate PreRoll. Need at least 3 frames and only '%zu' are available.", FrameReadyToWrite.size())
1089   Возвращает false
1093 Объявляет — FOutputFrame* Frame = FrameReadyToWrite.back();
1094 Вызывает FrameReadyToWrite.erase(--FrameReadyToWrite.end())
1098 Цикл — for (int32_t i = 0; i < NumVideoPrerollFrames; ++i)
1100   Если (!ScheduleOutputFrame(Frame))
1102     Возвращает false
1106 Если (ChannelOptions.bOutputAudio)
1108   Вызывает DeckLinkOutput->EndAudioPreroll()
1109   Записывает в bIsPrerollingAudio значение false
1111 Возвращает true
```

<a id="sym-432765"></a>

## BlackmagicDesign::Private::FOutputChannel::EmbedTimecodeInFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1114 · function

```
void BlackmagicDesign::Private::FOutputChannel::EmbedTimecodeInFrame(FOutputFrame * InFrame)
```

AST · строки 1114–1123

```
1116 Объявляет — const FTimecode AdjustedTimecode = Helpers::AdjustTimecodeFromUE(ChannelOptions.FormatInfo, InFrame->Timecode);
1117 Объявляет — const BMDTimecodeFlags Flags = InFrame->Timecode.bIsDropFrame ? bmdTimecodeIsDropFrame : bmdTimecodeFlagDefault;
1118 Объявляет — HRESULT Result = InFrame->BlackmagicFrame->SetTimecodeFromComponents(DeviceTimecodeFormat, AdjustedTimecode.Hours, AdjustedTimecode.Minutes, AdjustedTimecode.Seconds, AdjustedTimecode.Frames, Flags);
1119 Если (Result != S_OK)
1121   Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not set Timecode on frame for Output device %d", ChannelInfo.DeviceIndex)
```

<a id="sym-432766"></a>

## BlackmagicDesign::Private::FOutputChannel::~FOutputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1125 · function

```
BlackmagicDesign::Private::FOutputChannel::~FOutputChannel()
```

AST · строки 1125–1258

```
1127 Если (NotificationCallback && DeckLinkOutput)
1129   Вызывает DeckLinkOutput->SetScheduledFrameCompletionCallback(nullptr)
1132 Если (ScheduleVideoThread)
1134   Записывает в bScheduleVideoActive значение false
1135   Вызывает WaitForVideoScheduleCondition.notify_one()
1136   Вызывает ScheduleVideoThread->join()
1137   Вызывает ScheduleVideoThread.reset()
1140 Если (ScheduleAudioSamplesThread)
1142   Записывает в bScheduleAudioSamplesActive значение false
1143   Вызывает WaitForAudioRenderCondition.notify_one()
1144   Вызывает ScheduleAudioSamplesThread->join()
1145   Вызывает ScheduleAudioSamplesThread.reset()
1148 Если (DeckLinkOutput)
1151   Если (bVideoOutputStarted)
1153     Если (Keyer)
1155       Вызывает Keyer->Disable()
1157     Вызывает DeckLinkOutput->DisableVideoOutput()
1158     Вызывает DeckLinkOutput->StopScheduledPlayback(0, nullptr, 0)
1160     Записывает в bVideoOutputStarted значение false
1163   Если (bAudioOutputStarted)
1165     Вызывает DeckLinkOutput->DisableAudioOutput()
1166     Записывает в bAudioOutputStarted значение false
1169   Если (bAudioOutputStarted)
1171     Записывает в bAudioOutputStarted значение false
1174   Если (RenderAudioCallback)
1176     Вызывает DeckLinkOutput->SetAudioCallback(nullptr)
1179   Если (Allocator)
1181     Вызывает DeckLinkOutput->SetVideoOutputFrameMemoryAllocator(nullptr)
1182     Вызывает Allocator->Release()
1186 Если (NotificationCallback)
1188   Вызывает NotificationCallback->Release()
1191 Если (RenderAudioCallback)
1193   Вызывает RenderAudioCallback->Release()
1196 Если (Keyer)
1198   Вызывает Keyer->Release()
1202 Если (DeckLink)
1204   Объявляет — ReferencePtr<IDeckLinkStatus> DeckLinkStatus;
1205   Объявляет — HRESULT Result = DeckLink->QueryInterface(IID_IDeckLinkStatus, (void**)&DeckLinkStatus);
1206   Если (Result == S_OK)
1208     Объявляет — static const std::chrono::milliseconds TimeToWait = std::chrono::milliseconds(500);
1209     Объявляет — const std::chrono::high_resolution_clock::time_point TargetTime = std::chrono::high_resolution_clock::now() + TimeToWait;
1211     Объявляет — int64_t BusyStatus = bmdDevicePlaybackBusy;
1212     Цикл с условием — while ((BusyStatus & bmdDevicePlaybackBusy) != 0 && std::chrono::high_resolution_clock::now() < TargetTime)
1214       Вызывает DeckLinkStatus->GetInt(bmdDeckLinkStatusBusy, &BusyStatus)
1217     Если ((BusyStatus & bmdDevicePlaybackBusy) != 0)
1219       Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not stop capture activity on device '%d' while closing it.", ChannelInfo.DeviceIndex)
1224 Если (DeckLinkConfiguration)
1226   Вызывает DeckLinkConfiguration->Release()
1229 Если (DeckLinkAttributes)
1231   Вызывает DeckLinkAttributes->Release()
1234 Если (DeckLinkOutput)
1236   Вызывает DeckLinkOutput->Release()
1239 Если (DeckLink)
1241   Вызывает DeckLink->Release()
1244 Если (WaitForInterlacedOddFieldThread)
1246   Записывает в bWaitForInterlacedOddFieldActive значение false
1247   Вызывает WaitForInterlacedOddFieldCondition->notify_one()
1248   Вызывает WaitForInterlacedOddFieldThread->join()
1249   Вызывает WaitForInterlacedOddFieldThread.reset()
1253 Перебор — for (FOutputFrame* FrameIterator : AllFrames)
1255   Операция — delete FrameIterator
1257 Вызывает AllFrames.clear()
```

<a id="sym-432767"></a>

## BlackmagicDesign::Private::FOutputChannel::NumberOfListeners

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1260 · function

```
size_t BlackmagicDesign::Private::FOutputChannel::NumberOfListeners()
```

AST · строки 1260–1264

```
1262 Объявляет — std::lock_guard<std::mutex> Lock(CallbackMutex);
1263 Возвращает Listeners.size()
```

<a id="sym-432768"></a>

## BlackmagicDesign::Private::FOutputChannel::AddListener

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1266 · function

```
void BlackmagicDesign::Private::FOutputChannel::AddListener(const FUniqueIdentifier & InIdentifier,ReferencePtr<IOutputEventCallback> InCallback)
```

AST · строки 1266–1274

```
1268 Объявляет — FListener Listener;
1269 Записывает в Listener.Identifier значение InIdentifier
1270 Записывает в Listener.Callback значение std::move(InCallback)
1272 Объявляет — std::lock_guard<std::mutex> Lock(CallbackMutex);
1273 Вызывает Listeners.push_back(Listener)
```

<a id="sym-432769"></a>

## BlackmagicDesign::Private::FOutputChannel::RemoveListener

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1276 · function

```
void BlackmagicDesign::Private::FOutputChannel::RemoveListener(const FUniqueIdentifier & InIdentifier)
```

AST · строки 1276–1296

```
1278 Объявляет — bool bFound = false;
1279 Объявляет — FListener FoundListener;
1282 Объявляет — std::lock_guard<std::mutex> Lock(CallbackMutex);
1283 Объявляет — auto FoundItt = std::find_if(std::begin(Listeners), std::end(Listeners), [=](const FListener& InOther) { return InOther.Identifier == InIdentifier; });
1284 Если (FoundItt != std::end(Listeners))
1286   Записывает в bFound значение true
1287   Записывает в FoundListener значение *FoundItt
1288   Вызывает Listeners.erase(FoundItt)
1292 Если (bFound)
1294   Вызывает FoundListener.Callback->OnShutdownCompleted()
```

<a id="sym-432770"></a>

## BlackmagicDesign::Private::FOutputChannel::RemoveListener::__anon1e61fc2b0402

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1283 · function

```
BlackmagicDesign::Private::FOutputChannel::RemoveListener::__anon1e61fc2b0402(const FListener& InOther)
```

Лямбда AST · строки 1283–1283

```
1283 Захват лямбды — [=]
1283 Возвращает InOther.Identifier == InIdentifier
```

<a id="sym-432771"></a>

## BlackmagicDesign::Private::FOutputChannel::SetVideoFrameData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1298 · function

```
bool BlackmagicDesign::Private::FOutputChannel::SetVideoFrameData(const FFrameDescriptor & InFrame)
```

AST · строки 1298–1368

```
1300 Объявляет — const bool bIsProgressive = ChannelOptions.FormatInfo.FieldDominance != EFieldDominance::Interlaced || ChannelOptions.bOutputInterlaceAsProgressive;
1302 Если (InFrame.VideoBuffer == nullptr)
1304   Вызывает UE_LOGF(LogBlackmagicCore, Error,"SetVideoFrameData: Can't set the video. The buffer is invalid or the buffer size is not the same as the Blackmagic Video Format for output channel %d.\n", ChannelInfo.DeviceIndex)
1305   Возвращает false
1308 Объявляет — FOutputChannel::FOutputFrame* AvailableWritingFrame = FetchAvailableWritingFrame(InFrame);
1309 Если (!AvailableWritingFrame)
1311   Возвращает false
1314 Объявляет — void* DestinationBuffer;
1315 Вызывает AvailableWritingFrame->BlackmagicFrame->GetBytes(&DestinationBuffer)
1316 Объявляет — const uint32_t VideoBufferSize = AvailableWritingFrame->BlackmagicFrame->GetRowBytes() * AvailableWritingFrame->BlackmagicFrame->GetHeight();
1318 Объявляет — const int32_t Stride = AvailableWritingFrame->BlackmagicFrame->GetRowBytes();
1319 Объявляет — const bool bField1 = AvailableWritingFrame->FrameIdentifier == InFrame.FrameIdentifier;
1321 Если (bIsProgressive)
1325   Если (bIsSSE2Available && IsCorrectlyAlignedForSSE2MemCpy(DestinationBuffer, InFrame.VideoBuffer, VideoBufferSize))
1327     Вызывает SSE2MemCpy(DestinationBuffer, InFrame.VideoBuffer, VideoBufferSize)
1329   Иначе
1331     Вызывает memcpy(DestinationBuffer, InFrame.VideoBuffer, VideoBufferSize)
1334 Иначе
1337   Цикл — for (int32_t IndexY = bField1 ? 0 : 1; IndexY < InFrame.VideoHeight; IndexY += 2)
1339     Объявляет — int8_t* Destination = reinterpret_cast<int8_t*>(DestinationBuffer) + (Stride*IndexY);
1340     Объявляет — int8_t* Source = reinterpret_cast<int8_t*>(InFrame.VideoBuffer) + (Stride*IndexY);
1341     Вызывает memcpy(Destination, Source, Stride)
1346 Если (bIsProgressive)
1348   Записывает в AvailableWritingFrame->bVideoLineFilled значение true
1349   Записывает в AvailableWritingFrame->bVideoF2LineFilled значение true
1351 Иначе
1353   Если (bField1)
1355     Записывает в AvailableWritingFrame->bVideoLineFilled значение true
1357   Иначе
1359     Записывает в AvailableWritingFrame->bVideoF2LineFilled значение true
1363 Записывает в AvailableWritingFrame->CopiedVideoBufferSize значение VideoBufferSize
1365 Вызывает PushWhenFrameReady(AvailableWritingFrame)
1367 Возвращает true
```

<a id="sym-432772"></a>

## BlackmagicDesign::Private::FOutputChannel::SetVideoFrameData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1370 · function

```
bool BlackmagicDesign::Private::FOutputChannel::SetVideoFrameData(FFrameDescriptor_GPUDMA & InFrame)
```

AST · строки 1370–1445

```
1372 Ветка препроцессора — #if PLATFORM_WINDOWS
1373   Объявляет — const bool bIsProgressive = ChannelOptions.FormatInfo.FieldDominance != EFieldDominance::Interlaced || ChannelOptions.bOutputInterlaceAsProgressive;
1375   Если (!bIsProgressive)
1377     Вызывает UE_LOGF(LogBlackmagicCore, Error,"SetVideoFrameData: Can't set the video, GPUTextureTransfer is not supported with interlaced video.\n")
1378     Возвращает false
1381   Если (InFrame.RHITexture == nullptr)
1383     Вызывает UE_LOGF(LogBlackmagicCore, Error,"SetVideoFrameData: Can't set the video. The texture is invalid.\n")
1384     Возвращает false
1387   Если (!ChannelOptions.bUseGPUDMA || !TextureTransfer)
1389     Вызывает UE_LOGF(LogBlackmagicCore, Error,"SetVideoFrameData: Can't set the video. GPU DMA was not setup correctly.\n")
1390     Возвращает false
1393   Объявляет — FOutputChannel::FOutputFrame* AvailableWritingFrame = FetchAvailableWritingFrame(InFrame);
1394   Если (!AvailableWritingFrame)
1396     Возвращает false
1399   Объявляет — const int32_t VideoHeight = ChannelOptions.FormatInfo.Height;
1400   Объявляет — const uint32_t Stride = AvailableWritingFrame->BlackmagicFrame->GetRowBytes();
1401   Объявляет — const uint32_t VideoWidth = ChannelOptions.PixelFormat == EPixelFormat::pf_8Bits ? Stride / 4 : Stride / 16;
1403   Объявляет — void* DestinationBuffer;
1404   Вызывает AvailableWritingFrame->BlackmagicFrame->GetBytes(&DestinationBuffer)
1406   Объявляет — const uint32_t VideoBufferSize = AvailableWritingFrame->BlackmagicFrame->GetRowBytes() * AvailableWritingFrame->BlackmagicFrame->GetHeight();
1408   Если (!bRegisteredDMABuffers)
1410     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlackmagicOutputChannel::RegisterGPUDirectBuffer)
1411     Перебор — for (FOutputFrame* Frame : AllFrames)
1413       Объявляет — void* Buffer = nullptr;
1414       Если (SUCCEEDED(Frame->BlackmagicFrame->GetBytes(&Buffer)) && TextureTransfer)
1416         Объявляет — UE::GPUTextureTransfer::FRegisterDMABufferArgs Args;
1417         Записывает в Args.Height значение VideoHeight
1418         Записывает в Args.Width значение VideoWidth
1419         Записывает в Args.Stride значение Stride
1420         Записывает в Args.Buffer значение Buffer
1421         Записывает в Args.PixelFormat значение ChannelOptions.PixelFormat == EPixelFormat::pf_8Bits ? UE::GPUTextureTransfer::EPixelFormat::PF_8Bit : UE::GPUTextureTransfer::EPixelFormat::PF_10Bit
1422         Вызывает TextureTransfer->RegisterBuffer(Args)
1426     Записывает в bRegisteredDMABuffers значение true
1429   Если (TextureTransfer)
1431     Объявляет — UE::GPUTextureTransfer::ETransferDirection Direction = UE::GPUTextureTransfer::ETransferDirection::GPU_TO_CPU;
1433     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BlackmagicOutputChannel::TransferTexture)
1434     Вызывает TextureTransfer->TransferTexture(DestinationBuffer, InFrame.RHITexture, Direction)
1435     Записывает в AvailableWritingFrame->bVideoLineFilled значение true
1436     Записывает в AvailableWritingFrame->bVideoF2LineFilled значение true
1437     Записывает в AvailableWritingFrame->CopiedVideoBufferSize значение VideoBufferSize
1439   Вызывает PushWhenFrameReady(AvailableWritingFrame)
1441   Возвращает true
1442   Ветка препроцессора — #else
1443     Возвращает false
```

<a id="sym-432773"></a>

## BlackmagicDesign::Private::FOutputChannel::ShouldCaptureThisFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1447 · function

```
bool BlackmagicDesign::Private::FOutputChannel::ShouldCaptureThisFrame(::FTimecode Timecode,uint32 FrameNumber)
```

AST · строки 1447–1484

```
1450 Если (ChannelOptions.IsInterlaced() && Timecode.Frames % 2 != 0 && ChannelOptions.bOutputInterlaceOnEvenFrames)
1454   Перебор — for (FOutputFrame* Frame : FrameReadyToWrite)
1456     Если (Frame->FrameIdentifier != FOutputFrame::InvalidFrameIdentifier && Frame->FrameIdentifierF2 == FOutputFrame::InvalidFrameIdentifier)
1458       Если (Frame->FrameIdentifier + 1 == FrameNumber)
1460         Возвращает true
1465   Если (!FrameReadyToWrite.size())
1467     Вызывает UE_LOGF(LogBlackmagicCore, Verbose, "Skipping output because no writable frame is available.")
1469   Иначе
1471     Перебор — for (FOutputFrame* Frame : FrameReadyToWrite)
1473       Вызывает UE_LOGF(LogBlackmagicCore, VeryVerbose, "\t F1: %d, F2: %d", Frame->FrameIdentifier, Frame->FrameIdentifierF2)
1478   Возвращает false
1480 Иначе
1482   Возвращает true
```

<a id="sym-432774"></a>

## BlackmagicDesign::Private::FOutputChannel::SetAudioFrameData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1487 · function

```
bool BlackmagicDesign::Private::FOutputChannel::SetAudioFrameData(const FAudioSamplesDescriptor & InSamples)
```

AST · строки 1487–1520

```
1489 Если (InSamples.NumAudioSamples == 0)
1491   Возвращает true
1494 Если (InSamples.AudioBuffer == nullptr)
1496   Вызывает UE_LOGF(LogBlackmagicCore, Error,"SetAudioFrameData: Can't set the audio. The buffer is invalid or the buffer size is not the same as the Blackmagic Audio Format for output channel %d.\n", ChannelInfo.DeviceIndex)
1497   Возвращает false
1500 Если (FAudioPacket* Packet = AudioPacketPool.Acquire())
1502   Вызывает memcpy(Packet->AudioBuffer, InSamples.AudioBuffer, InSamples.AudioBufferLength)
1503   Записывает в Packet->AudioBufferSize значение InSamples.AudioBufferLength
1504   Записывает в Packet->NumAudioSamples значение InSamples.NumAudioSamples
1506   Ветка препроцессора — #if AUDIO_DEBUGGING
1507     Объявляет — auto millisec_since_epoch = std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::system_clock::now().time_since_epoch()).count();
1508     Объявляет — std::ofstream myFile("data.pcm", std::ios::out | std::ios::binary | std::ios::app);
1509     Вызывает myFile.write((char*)Packet->AudioBuffer, Packet->AudioBufferSize)
1511     Вызывает UE_LOGF(LogBlackmagicCore, Error,"SetAudio (%d), (%d:%d) %d samples", millisec_since_epoch, InSamples.Timecode.Seconds, InSamples.Timecode.Frames, Packet->NumAudioSamples)
1511     Операция — ;
1513   Вызывает AudioPacketsToSchedule.Push(Packet)
1516   Возвращает true
1519 Возвращает false
```

<a id="sym-432775"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1524 · function

```
BlackmagicDesign::Private::FOutputChannel::FOutputFrame * BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrame(const FBaseFrameData & InFrame)
```

AST · строки 1524–1528

```
1526 Объявляет — const bool bIsProgressive = ChannelOptions.FormatInfo.FieldDominance != EFieldDominance::Interlaced || ChannelOptions.bOutputInterlaceAsProgressive;
1527 Возвращает bIsProgressive ? FetchAvailableWritingFrameProgressive(InFrame) : FetchAvailableWritingFrameInterlaced(InFrame)
```

<a id="sym-432776"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameProgressive

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1530 · function

```
BlackmagicDesign::Private::FOutputChannel::FOutputFrame * BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameProgressive(const FBaseFrameData & InFrame)
```

AST · строки 1530–1577

```
1532 Объявляет — FOutputFrame* AvailableWritingFrame = nullptr;
1533 Объявляет — auto InitializeFrame = [&InFrame](FOutputFrame* OutputFrame) -> FOutputFrame* { OutputFrame->FrameIdentifier = InFrame.FrameIdentifier; OutputFrame->FrameIdentifierF2 = InFrame.FrameIdentifier; OutputFrame->Timecode = InFrame.Timecode; return OutputFrame; };
1541 Объявляет — std::lock_guard<std::mutex> Lock(FrameLock);
1543 Объявляет — auto FindFrameFromIdentifier = [this](uint32_t TargetFrameIdentifier) { auto MatchingFrameIt = std::find_if(FrameReadyToWrite.begin(), FrameReadyToWrite.end(), [TargetFrameIdentifier] (FOutputFrame* FrameIt) { return FrameIt->FrameIdentifier == TargetFrameIdentifier; }); return MatchingFrameIt != FrameReadyToWrite.end() ? *MatchingFrameIt : nullptr; };
1551 Если (FOutputFrame* MatchingFrame = FindFrameFromIdentifier(InFrame.FrameIdentifier))
1553   Возвращает MatchingFrame
1557 Если (FOutputFrame* EmptyFrame = FindFrameFromIdentifier(FOutputFrame::InvalidFrameIdentifier))
1559   Вызывает check(EmptyFrame->FrameIdentifierF2 == FOutputFrame::InvalidFrameIdentifier)
1560   Возвращает InitializeFrame(EmptyFrame)
1564 Если (FrameReadyToWrite.size() > 0)
1566   Вызывает std::sort(FrameReadyToWrite.begin(), FrameReadyToWrite.end(), [](FOutputFrame* FrameA, FOutputFrame* FrameB) { return FrameA->FrameIdentifier < FrameB->FrameIdentifier; })
1570   Объявляет — FOutputFrame* OldestFrame = FrameReadyToWrite[0];
1571   Вызывает OldestFrame->Clear()
1572   Операция — ++LostFrameCounter
1573   Возвращает InitializeFrame(OldestFrame)
1576 Возвращает nullptr
```

<a id="sym-432777"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameProgressive::__anon1e61fc2b0502

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1534 · function

```
FOutputFrame * BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameProgressive::__anon1e61fc2b0502(FOutputFrame* OutputFrame)
```

Лямбда AST · строки 1534–1539

```
1533 Захват лямбды — [&InFrame]
1535 Записывает в OutputFrame->FrameIdentifier значение InFrame.FrameIdentifier
1536 Записывает в OutputFrame->FrameIdentifierF2 значение InFrame.FrameIdentifier
1537 Записывает в OutputFrame->Timecode значение InFrame.Timecode
1538 Возвращает OutputFrame
```

<a id="sym-432778"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameProgressive::__anon1e61fc2b0602

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1544 · function

```
BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameProgressive::__anon1e61fc2b0602(uint32_t TargetFrameIdentifier)
```

Лямбда AST · строки 1544–1547

```
1543 Захват лямбды — [this]
1545 Объявляет — auto MatchingFrameIt = std::find_if(FrameReadyToWrite.begin(), FrameReadyToWrite.end(), [TargetFrameIdentifier] (FOutputFrame* FrameIt) { return FrameIt->FrameIdentifier == TargetFrameIdentifier; });
1546 Возвращает MatchingFrameIt != FrameReadyToWrite.end() ? *MatchingFrameIt : nullptr
```

<a id="sym-432779"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameProgressive::__anon1e61fc2b0602::__anon1e61fc2b0702

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1545 · function

```
BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameProgressive::__anon1e61fc2b0602::__anon1e61fc2b0702(FOutputFrame* FrameIt)
```

Лямбда AST · строки 1545–1545

```
1545 Захват лямбды — [TargetFrameIdentifier]
1545 Возвращает FrameIt->FrameIdentifier == TargetFrameIdentifier
```

<a id="sym-432780"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameProgressive::__anon1e61fc2b0802

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1566 · function

```
BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameProgressive::__anon1e61fc2b0802(FOutputFrame* FrameA, FOutputFrame* FrameB)
```

Лямбда AST · строки 1566–1566

```
1566 Захват лямбды — []
1566 Возвращает FrameA->FrameIdentifier < FrameB->FrameIdentifier
```

<a id="sym-432781"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameInterlaced

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1579 · function

```
BlackmagicDesign::Private::FOutputChannel::FOutputFrame * BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameInterlaced(const FBaseFrameData & InFrame)
```

AST · строки 1579–1679

```
1581 Объявляет — auto InitializeFrame = [&InFrame](FOutputFrame* Frame) -> FOutputFrame* { if (Frame->FrameIdentifier == FOutputFrame::InvalidFrameIdentifier) { Frame->FrameIdentifier = InFrame.FrameIdentifier; Frame->Timecode = InFrame.Timecode; } else { Frame->FrameIdentifierF2 = InFrame.FrameIdentifier; Frame->Timecode2 = InFrame.Timecode; } return Frame; };
1597 Объявляет — auto FindFrameFromIdentifier = [this](uint32_t TargetFrameIdentifier) { auto MatchingFrameIt = std::find_if(FrameReadyToWrite.begin(), FrameReadyToWrite.end(), [TargetFrameIdentifier](FOutputFrame* FrameIt) { return FrameIt->FrameIdentifier == TargetFrameIdentifier; }); return MatchingFrameIt != FrameReadyToWrite.end() ? *MatchingFrameIt : nullptr; };
1603 Объявляет — std::lock_guard<std::mutex> Lock(FrameLock);
1606 Перебор — for (FOutputFrame* FrameItt : FrameReadyToWrite)
1608   Если (FrameItt->FrameIdentifierF2 == InFrame.FrameIdentifier)
1610     Возвращает InitializeFrame(FrameItt)
1615 Перебор — for (FOutputFrame* FrameItt : FrameReadyToWrite)
1617   Если (FrameItt->FrameIdentifier != FOutputFrame::InvalidFrameIdentifier && FrameItt->FrameIdentifierF2 == FOutputFrame::InvalidFrameIdentifier)
1619     Если (FrameItt->FrameIdentifier + 1 == InFrame.FrameIdentifier)
1621       Если (ChannelOptions.bOutputInterlacedFieldsTimecodeNeedToMatch)
1623         Если (FrameItt->Timecode == InFrame.Timecode)
1625           Возвращает InitializeFrame(FrameItt)
1628       Иначе
1630         Возвращает InitializeFrame(FrameItt)
1637 Если (!ChannelOptions.bOutputInterlacedFieldsTimecodeNeedToMatch)
1641   Если (!ChannelOptions.bOutputInterlaceOnEvenFrames)
1643     Если (!InFrame.bEvenFrame)
1647       Операция — ++LostFrameCounter
1648       Если (ChannelOptions.bLogDropFrames)
1650         Вызывает UE_LOGF(LogBlackmagicCore, Warning,"Could not find frame. id %d, total flight %d, available %zu", InFrame.FrameIdentifier, InFlightFrames.load(), FrameReadyToWrite.size())
1653       Возвращает nullptr
1659 Если (FOutputFrame* EmptyFrame = FindFrameFromIdentifier(FOutputFrame::InvalidFrameIdentifier))
1661   Вызывает check(EmptyFrame->FrameIdentifierF2 == FOutputFrame::InvalidFrameIdentifier)
1662   Возвращает InitializeFrame(EmptyFrame)
1666 Если (FrameReadyToWrite.size() > 0)
1668   Вызывает std::sort(FrameReadyToWrite.begin(), FrameReadyToWrite.end(), [](FOutputFrame* FrameA, FOutputFrame* FrameB) { return FrameA->FrameIdentifier < FrameB->FrameIdentifier; })
1672   Объявляет — FOutputFrame* OldestFrame = FrameReadyToWrite[0];
1673   Вызывает OldestFrame->Clear()
1674   Операция — ++LostFrameCounter
1675   Возвращает InitializeFrame(OldestFrame)
1678 Возвращает nullptr
```

<a id="sym-432782"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameInterlaced::__anon1e61fc2b0902

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1582 · function

```
FOutputFrame * BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameInterlaced::__anon1e61fc2b0902(FOutputFrame* Frame)
```

Лямбда AST · строки 1582–1595

```
1581 Захват лямбды — [&InFrame]
1583 Если (Frame->FrameIdentifier == FOutputFrame::InvalidFrameIdentifier)
1585   Записывает в Frame->FrameIdentifier значение InFrame.FrameIdentifier
1586   Записывает в Frame->Timecode значение InFrame.Timecode
1588 Иначе
1590   Записывает в Frame->FrameIdentifierF2 значение InFrame.FrameIdentifier
1591   Записывает в Frame->Timecode2 значение InFrame.Timecode
1594 Возвращает Frame
```

<a id="sym-432783"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameInterlaced::__anon1e61fc2b0a02

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1598 · function

```
BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameInterlaced::__anon1e61fc2b0a02(uint32_t TargetFrameIdentifier)
```

Лямбда AST · строки 1598–1601

```
1597 Захват лямбды — [this]
1599 Объявляет — auto MatchingFrameIt = std::find_if(FrameReadyToWrite.begin(), FrameReadyToWrite.end(), [TargetFrameIdentifier](FOutputFrame* FrameIt) { return FrameIt->FrameIdentifier == TargetFrameIdentifier; });
1600 Возвращает MatchingFrameIt != FrameReadyToWrite.end() ? *MatchingFrameIt : nullptr
```

<a id="sym-432784"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameInterlaced::__anon1e61fc2b0a02::__anon1e61fc2b0b02

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1599 · function

```
BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameInterlaced::__anon1e61fc2b0a02::__anon1e61fc2b0b02(FOutputFrame* FrameIt)
```

Лямбда AST · строки 1599–1599

```
1599 Захват лямбды — [TargetFrameIdentifier]
1599 Возвращает FrameIt->FrameIdentifier == TargetFrameIdentifier
```

<a id="sym-432785"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameInterlaced::__anon1e61fc2b0c02

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1668 · function

```
BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameInterlaced::__anon1e61fc2b0c02(FOutputFrame* FrameA, FOutputFrame* FrameB)
```

Лямбда AST · строки 1668–1668

```
1668 Захват лямбды — []
1668 Возвращает FrameA->FrameIdentifier < FrameB->FrameIdentifier
```

<a id="sym-432786"></a>

## BlackmagicDesign::Private::FOutputChannel::PushWhenFrameReady

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1681 · function

```
void BlackmagicDesign::Private::FOutputChannel::PushWhenFrameReady(FOutputFrame * InFrame)
```

AST · строки 1681–1715

```
1683 Объявляет — std::lock_guard<std::mutex> Lock(FrameLock);
1684 Если (IsFrameReadyToBeRead(InFrame))
1686   Вызывает UE_LOGF(LogBlackmagicCore, Verbose, "Pushing frame %d, FrameReadyToWriteSize = %zu", InFrame->FrameIdentifier, FrameReadyToWrite.size())
1687   Объявляет — auto FoundItt = std::find(std::begin(FrameReadyToWrite), std::end(FrameReadyToWrite), InFrame);
1688   Если (FoundItt != std::end(FrameReadyToWrite))
1690     Вызывает FrameReadyToWrite.erase(FoundItt)
1692     Если (ChannelOptions.bScheduleInDifferentThread)
1694       Вызывает VideoFramesToSchedule.Push(InFrame)
1695       Вызывает WaitForVideoScheduleCondition.notify_one()
1697     Иначе
1699       Ветка препроцессора — #if PLATFORM_WINDOWS
1700         Если (ChannelOptions.bUseGPUDMA && TextureTransfer)
1703           Объявляет — void* DestinationBuffer;
1704           Вызывает InFrame->BlackmagicFrame->GetBytes(&DestinationBuffer)
1706           Объявляет — UE::GPUTextureTransfer::ETransferDirection Direction = UE::GPUTextureTransfer::ETransferDirection::GPU_TO_CPU;
1707           Вызывает TextureTransfer->BeginSync(DestinationBuffer, UE::GPUTextureTransfer::ETransferDirection::GPU_TO_CPU)
1711       Вызывает ScheduleOutputFrame(InFrame)
```

<a id="sym-432787"></a>

## BlackmagicDesign::Private::FOutputChannel::IsFrameReadyToBeRead

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1717 · function

```
bool BlackmagicDesign::Private::FOutputChannel::IsFrameReadyToBeRead(FOutputFrame * InFrame)
```

AST · строки 1717–1738

```
1720 Если (InFrame->FrameIdentifier == FOutputFrame::InvalidFrameIdentifier)
1722   Вызывает InFrame->Clear()
1723   Возвращает false
1733 Если (ChannelOptions.bOutputVideo && (!InFrame->bVideoF2LineFilled || !InFrame->bVideoLineFilled || InFrame->CopiedVideoBufferSize == 0))
1735   Возвращает false
1737 Возвращает true
```

<a id="sym-432788"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::QueryInterface

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1740 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::QueryInterface(REFIID RIID,LPVOID * PPV)
```

AST · строки 1740–1766

```
1742 Объявляет — HRESULT Result = S_OK;
1744 Если (PPV == nullptr)
1746   Возвращает E_INVALIDARG
1749 Если (IsEqualIID(RIID, IID_IUnknown) || IsEqualIID(RIID, IID_IDeckLinkVideoFrame))
1751   Записывает в *PPV значение static_cast<IDeckLinkMutableVideoFrame*>(this)
1752   Вызывает AddRef()
1754 Иначе
1754   Если (IsEqualIID(RIID, IID_IDeckLinkVideoFrameMetadataExtensions) && HDRMetadata.bIsAvailable)
1756     Записывает в *PPV значение static_cast<IDeckLinkVideoFrameMetadataExtensions*>(this)
1757     Вызывает AddRef()
1759   Иначе
1761     Записывает в *PPV значение nullptr
1762     Записывает в Result значение E_NOINTERFACE
1765 Возвращает Result
```

<a id="sym-432789"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::AddRef

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1768 · function

```
ULONG BlackmagicDesign::Private::FDecklinkVideoFrame::AddRef()
```

AST · строки 1768–1771

```
1770 Возвращает ++RefCount
```

<a id="sym-432790"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::Release

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1773 · function

```
ULONG BlackmagicDesign::Private::FDecklinkVideoFrame::Release()
```

AST · строки 1773–1783

```
1775 Объявляет — const ULONG NewRefValue = --RefCount;
1777 Если (NewRefValue == 0)
1779   Операция — delete this
1782 Возвращает NewRefValue
```

<a id="sym-432791"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetFlags

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1785 · function

```
BMDFrameFlags BlackmagicDesign::Private::FDecklinkVideoFrame::GetFlags(void)
```

AST · строки 1785–1792

```
1787 Если (HDRMetadata.bIsAvailable)
1789   Возвращает WrappedVideoFrame->GetFlags() | bmdFrameContainsHDRMetadata
1791 Возвращает WrappedVideoFrame->GetFlags()
```

<a id="sym-432792"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetWidth

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1794 · function

```
long BlackmagicDesign::Private::FDecklinkVideoFrame::GetWidth(void)
```

Возвращает результат WrappedVideoFrame->GetWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1794–1797

```
1796 Возвращает WrappedVideoFrame->GetWidth()
```

<a id="sym-432793"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetHeight

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1799 · function

```
long BlackmagicDesign::Private::FDecklinkVideoFrame::GetHeight(void)
```

Возвращает результат WrappedVideoFrame->GetHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1799–1802

```
1801 Возвращает WrappedVideoFrame->GetHeight()
```

<a id="sym-432794"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetRowBytes

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1804 · function

```
long BlackmagicDesign::Private::FDecklinkVideoFrame::GetRowBytes(void)
```

Возвращает результат WrappedVideoFrame->GetRowBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1804–1807

```
1806 Возвращает WrappedVideoFrame->GetRowBytes()
```

<a id="sym-432795"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetPixelFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1809 · function

```
BMDPixelFormat BlackmagicDesign::Private::FDecklinkVideoFrame::GetPixelFormat(void)
```

Возвращает результат WrappedVideoFrame->GetPixelFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1809–1812

```
1811 Возвращает WrappedVideoFrame->GetPixelFormat()
```

<a id="sym-432796"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetBytes

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1814 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::GetBytes(void ** Buffer)
```

Возвращает результат WrappedVideoFrame->GetBytes с аргументами Buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1814–1817

```
1816 Возвращает WrappedVideoFrame->GetBytes(Buffer)
```

<a id="sym-432797"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetTimecode

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1819 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::GetTimecode(BMDTimecodeFormat Format,IDeckLinkTimecode ** Timecode)
```

Возвращает результат WrappedVideoFrame->GetTimecode с аргументами Format, Timecode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1819–1822

```
1821 Возвращает WrappedVideoFrame->GetTimecode(Format, Timecode)
```

<a id="sym-432798"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetAncillaryData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1824 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::GetAncillaryData(IDeckLinkVideoFrameAncillary ** Ancillary)
```

Возвращает результат WrappedVideoFrame->GetAncillaryData с аргументами Ancillary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1824–1827

```
1826 Возвращает WrappedVideoFrame->GetAncillaryData(Ancillary)
```

<a id="sym-432799"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::SetFlags

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1829 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::SetFlags(BMDFrameFlags NewFlags)
```

Возвращает результат WrappedVideoFrame->SetFlags с аргументами NewFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1829–1832

```
1831 Возвращает WrappedVideoFrame->SetFlags(NewFlags)
```

<a id="sym-432800"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::SetTimecode

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1834 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::SetTimecode(BMDTimecodeFormat Format,IDeckLinkTimecode * Timecode)
```

Возвращает результат WrappedVideoFrame->SetTimecode с аргументами Format, Timecode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1834–1837

```
1836 Возвращает WrappedVideoFrame->SetTimecode(Format, Timecode)
```

<a id="sym-432801"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::SetTimecodeFromComponents

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1839 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::SetTimecodeFromComponents(BMDTimecodeFormat Format,unsigned char Hours,unsigned char Minutes,unsigned char Seconds,unsigned char Frames,BMDTimecodeFlags Flags)
```

Возвращает результат WrappedVideoFrame->SetTimecodeFromComponents с аргументами Format, Hours, Minutes, Seconds, Frames, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1839–1842

```
1841 Возвращает WrappedVideoFrame->SetTimecodeFromComponents(Format, Hours, Minutes, Seconds, Frames, Flags)
```

<a id="sym-432802"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::SetAncillaryData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1844 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::SetAncillaryData(IDeckLinkVideoFrameAncillary * Ancillary)
```

Возвращает результат WrappedVideoFrame->SetAncillaryData с аргументами Ancillary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1844–1847

```
1846 Возвращает WrappedVideoFrame->SetAncillaryData(Ancillary)
```

<a id="sym-432803"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::SetTimecodeUserBits

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1849 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::SetTimecodeUserBits(BMDTimecodeFormat Format,BMDTimecodeUserBits UserBits)
```

Возвращает результат WrappedVideoFrame->SetTimecodeUserBits с аргументами Format, UserBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1849–1852

```
1851 Возвращает WrappedVideoFrame->SetTimecodeUserBits(Format, UserBits)
```

<a id="sym-432804"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetInt

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1854 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::GetInt(BMDDeckLinkFrameMetadataID MetadataId,LONGLONG * Value)
```

AST · строки 1854–1895

```
1856 Объявляет — HRESULT Result = S_OK;
1858 Выбор ветви — switch (MetadataId)
1860   Ветка bmdDeckLinkFrameMetadataHDRElectroOpticalTransferFunc
1862     Записывает в *Value значение static_cast<int64>(HDRMetadata.EOTF)
1863     Выходит из ближайшего цикла или switch — break;
1865   Ветка bmdDeckLinkFrameMetadataColorspace
1867     Выбор ветви — switch (HDRMetadata.ColorSpace)
1869       Ветка EHDRMetaDataColorspace::Rec601
1870         Записывает в *Value значение bmdColorspaceRec601
1871         Выходит из ближайшего цикла или switch — break;
1872       Ветка EHDRMetaDataColorspace::Rec709
1873         Записывает в *Value значение bmdColorspaceRec709
1874         Выходит из ближайшего цикла или switch — break;
1875       Ветка EHDRMetaDataColorspace::Rec2020
1876         Записывает в *Value значение bmdColorspaceRec2020
1877         Выходит из ближайшего цикла или switch — break;
1878       Ветка default
1879         Если (IsHDRLoggingOK())
1881           Вызывает UE_LOGF(LogBlackmagicCore, Warning, "Invalid color space detected.")
1884         Записывает в *Value значение bmdColorspaceRec709
1885         Выходит из ближайшего цикла или switch — break;
1887     Выходит из ближайшего цикла или switch — break;
1889   Ветка default
1890     Записывает в Result значение E_INVALIDARG
1891     Выходит из ближайшего цикла или switch — break;
1894 Возвращает Result
```

<a id="sym-432805"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetFloat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1897 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::GetFloat(BMDDeckLinkFrameMetadataID MetadataId,double * Value)
```

AST · строки 1897–1944

```
1899 Объявляет — HRESULT Result = S_OK;
1901 Выбор ветви — switch (MetadataId)
1903   Ветка bmdDeckLinkFrameMetadataHDRDisplayPrimariesRedX
1904     Записывает в *Value значение HDRMetadata.DisplayPrimariesRedX
1905     Выходит из ближайшего цикла или switch — break;
1906   Ветка bmdDeckLinkFrameMetadataHDRDisplayPrimariesRedY
1907     Записывает в *Value значение HDRMetadata.DisplayPrimariesRedY
1908     Выходит из ближайшего цикла или switch — break;
1909   Ветка bmdDeckLinkFrameMetadataHDRDisplayPrimariesGreenX
1910     Записывает в *Value значение HDRMetadata.DisplayPrimariesGreenX
1911     Выходит из ближайшего цикла или switch — break;
1912   Ветка bmdDeckLinkFrameMetadataHDRDisplayPrimariesGreenY
1913     Записывает в *Value значение HDRMetadata.DisplayPrimariesGreenY
1914     Выходит из ближайшего цикла или switch — break;
1915   Ветка bmdDeckLinkFrameMetadataHDRDisplayPrimariesBlueX
1916     Записывает в *Value значение HDRMetadata.DisplayPrimariesBlueX
1917     Выходит из ближайшего цикла или switch — break;
1918   Ветка bmdDeckLinkFrameMetadataHDRDisplayPrimariesBlueY
1919     Записывает в *Value значение HDRMetadata.DisplayPrimariesBlueY
1920     Выходит из ближайшего цикла или switch — break;
1921   Ветка bmdDeckLinkFrameMetadataHDRWhitePointX
1922     Записывает в *Value значение HDRMetadata.WhitePointX
1923     Выходит из ближайшего цикла или switch — break;
1924   Ветка bmdDeckLinkFrameMetadataHDRWhitePointY
1925     Записывает в *Value значение HDRMetadata.WhitePointY
1926     Выходит из ближайшего цикла или switch — break;
1927   Ветка bmdDeckLinkFrameMetadataHDRMaxDisplayMasteringLuminance
1928     Записывает в *Value значение HDRMetadata.MaxDisplayLuminance
1929     Выходит из ближайшего цикла или switch — break;
1930   Ветка bmdDeckLinkFrameMetadataHDRMinDisplayMasteringLuminance
1931     Записывает в *Value значение HDRMetadata.MinDisplayLuminance
1932     Выходит из ближайшего цикла или switch — break;
1933   Ветка bmdDeckLinkFrameMetadataHDRMaximumContentLightLevel
1934     Записывает в *Value значение HDRMetadata.MaxContentLightLevel
1935     Выходит из ближайшего цикла или switch — break;
1936   Ветка bmdDeckLinkFrameMetadataHDRMaximumFrameAverageLightLevel
1937     Записывает в *Value значение HDRMetadata.MaxFrameAverageLightLevel
1938     Выходит из ближайшего цикла или switch — break;
1939   Ветка default
1940     Записывает в Result значение E_INVALIDARG
1941     Выходит из ближайшего цикла или switch — break;
1943 Возвращает Result
```

<a id="sym-432806"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetFlag

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1946 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::GetFlag(BMDDeckLinkFrameMetadataID MetadataId,BOOL * Value)
```

AST · строки 1946–1949

```
1948 Возвращает E_INVALIDARG
```

<a id="sym-432807"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetString

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1951 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::GetString(BMDDeckLinkFrameMetadataID MetadataId,BSTR * Value)
```

AST · строки 1951–1954

```
1953 Возвращает E_INVALIDARG
```

<a id="sym-432808"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetBytes

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1956 · function

```
HRESULT BlackmagicDesign::Private::FDecklinkVideoFrame::GetBytes(BMDDeckLinkFrameMetadataID MetadataId,void * Buffer,unsigned int * BufferSize)
```

AST · строки 1956–1959

```
1958 Возвращает E_INVALIDARG
```

<a id="sym-432809"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::IsHDRLoggingOK

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1961 · function

```
bool BlackmagicDesign::Private::FDecklinkVideoFrame::IsHDRLoggingOK()
```

AST · строки 1961–1978

```
1964 Если (FPlatformTime::Seconds() > LastHDRLogResetTime)
1966   Записывает в HDRLogCount значение 0
1969 Объявляет — bool bIsOK = HDRLogCount < 30;
1971 Если (bIsOK)
1973   Операция — HDRLogCount++
1974   Записывает в LastHDRLogResetTime значение FPlatformTime::Seconds() + 2
1977 Возвращает bIsOK
```

<a id="sym-432810"></a>

## CustomAllocator::CustomAllocator

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1982 · function

```
CustomAllocator::CustomAllocator()
```

AST · строки 1982–1987

```
1983 Инициализирует — : RefCount(1) , AllocatedSize(0) , AllocatedBuffer(nullptr)
1986 Пустое тело функции.
```

<a id="sym-432811"></a>

## CustomAllocator::~CustomAllocator

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1989 · function

```
CustomAllocator::~CustomAllocator()
```

AST · строки 1989–1991

```
1990 Пустое тело функции.
```

<a id="sym-432812"></a>

## CustomAllocator::QueryInterface

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1993 · function

```
HRESULT CustomAllocator::QueryInterface(REFIID iid,LPVOID * ppv)
```

AST · строки 1993–1996

```
1995 Возвращает E_NOTIMPL
```

<a id="sym-432813"></a>

## CustomAllocator::AddRef

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 1998 · function

```
ULONG CustomAllocator::AddRef(void)
```

AST · строки 1998–2001

```
2000 Возвращает ++RefCount
```

<a id="sym-432814"></a>

## CustomAllocator::Release

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 2003 · function

```
ULONG CustomAllocator::Release(void)
```

AST · строки 2003–2013

```
2005 Операция — RefCount--
2006 Если (RefCount == 0)
2008   Операция — delete this
2009   Возвращает 0
2012 Возвращает RefCount
```

<a id="sym-432815"></a>

## CustomAllocator::AllocateBuffer

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 2015 · function

```
HRESULT CustomAllocator::AllocateBuffer(unsigned int bufferSize,void ** allocatedBuffer)
```

AST · строки 2015–2026

```
2017 Записывает в *allocatedBuffer значение BlackmagicPlatform::Allocate(bufferSize)
2018 Записывает в AllocatedSize значение bufferSize
2020 Если (!*allocatedBuffer)
2022   Возвращает E_OUTOFMEMORY
2025 Возвращает S_OK
```

<a id="sym-432816"></a>

## CustomAllocator::ReleaseBuffer

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 2028 · function

```
HRESULT CustomAllocator::ReleaseBuffer(void * buffer)
```

AST · строки 2028–2032

```
2030 Вызывает BlackmagicPlatform::Free(buffer, AllocatedSize)
2031 Возвращает S_OK
```

<a id="sym-432817"></a>

## CustomAllocator::Commit

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 2034 · function

```
HRESULT CustomAllocator::Commit()
```

AST · строки 2034–2037

```
2036 Возвращает S_OK
```

<a id="sym-432818"></a>

## CustomAllocator::Decommit

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.cpp, строка 2039 · function

```
HRESULT CustomAllocator::Decommit()
```

AST · строки 2039–2043

```
2041 Вызывает BlackmagicPlatform::Free(AllocatedBuffer, AllocatedSize)
2042 Возвращает S_OK
```

<a id="sym-432819"></a>

## CustomAllocator::CustomAllocator

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 15 · prototype

```
CustomAllocator::CustomAllocator()
```

[Разбор связанной реализации](symbols-0433.md#sym-432810)

<a id="sym-432820"></a>

## CustomAllocator::~CustomAllocator

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 16 · prototype

```
CustomAllocator::~CustomAllocator()
```

[Разбор связанной реализации](symbols-0433.md#sym-432811)

<a id="sym-432821"></a>

## CustomAllocator::QueryInterface

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 19 · prototype

```
HRESULT STDMETHODCALLTYPE CustomAllocator::QueryInterface(REFIID iid,LPVOID * ppv)
```

Комментарий исходника

```
IUnknown methods
```

<a id="sym-432822"></a>

## CustomAllocator::AddRef

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 20 · prototype

```
ULONG STDMETHODCALLTYPE CustomAllocator::AddRef(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-432823"></a>

## CustomAllocator::Release

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 21 · prototype

```
ULONG STDMETHODCALLTYPE CustomAllocator::Release(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-432824"></a>

## CustomAllocator::AllocateBuffer

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 24 · prototype

```
HRESULT STDMETHODCALLTYPE CustomAllocator::AllocateBuffer(unsigned int bufferSize,void ** allocatedBuffer)
```

Комментарий исходника

```
IDeckLinkMemoryAllocator methods
```

<a id="sym-432825"></a>

## CustomAllocator::ReleaseBuffer

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 25 · prototype

```
HRESULT STDMETHODCALLTYPE CustomAllocator::ReleaseBuffer(void * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-432826"></a>

## CustomAllocator::Commit

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 26 · prototype

```
HRESULT STDMETHODCALLTYPE CustomAllocator::Commit()
```

Реализация для этой записи пока не установлена.

<a id="sym-432827"></a>

## CustomAllocator::Decommit

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 27 · prototype

```
HRESULT STDMETHODCALLTYPE CustomAllocator::Decommit()
```

Реализация для этой записи пока не установлена.

<a id="sym-432828"></a>

## BlackmagicDesign::Private::FAudioPacket::FAudioPacket

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 50 · function

```
BlackmagicDesign::Private::FAudioPacket::FAudioPacket()
```

AST · строки 50–53

```
52 Записывает в AudioBuffer значение (uint8_t*)malloc(BLACKMAGIC_AUDIOSIZE_MAX)
```

<a id="sym-432829"></a>

## BlackmagicDesign::Private::FAudioPacket::~FAudioPacket

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 55 · function

```
BlackmagicDesign::Private::FAudioPacket::~FAudioPacket()
```

AST · строки 55–61

```
57 Если (AudioBuffer)
59   Вызывает free(AudioBuffer)
```

<a id="sym-432830"></a>

## BlackmagicDesign::Private::FAudioPacket::Clear

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 63 · function

```
void BlackmagicDesign::Private::FAudioPacket::Clear()
```

AST · строки 63–69

```
65 Если (AudioBuffer && AudioBufferSize != 0)
67   Вызывает memset(AudioBuffer, 0, AudioBufferSize)
```

<a id="sym-432831"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::FOutputChannelNotificationCallback

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 77 · prototype

```
BlackmagicDesign::Private::FOutputChannelNotificationCallback::FOutputChannelNotificationCallback(FOutputChannel * InOwner,IDeckLinkOutput * InDeckLinkOutput)
```

[Разбор связанной реализации](symbols-0433.md#sym-432725)

<a id="sym-432832"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::~FOutputChannelNotificationCallback

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 78 · prototype

```
BlackmagicDesign::Private::FOutputChannelNotificationCallback::~FOutputChannelNotificationCallback()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-432833"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::QueryInterface

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 80 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FOutputChannelNotificationCallback::QueryInterface(REFIID iid,LPVOID * ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-432834"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::AddRef

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 82 · prototype

```
ULONG STDMETHODCALLTYPE BlackmagicDesign::Private::FOutputChannelNotificationCallback::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-432835"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::Release

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 83 · prototype

```
ULONG STDMETHODCALLTYPE BlackmagicDesign::Private::FOutputChannelNotificationCallback::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-432836"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::ScheduledFrameCompleted

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 85 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FOutputChannelNotificationCallback::ScheduledFrameCompleted(IDeckLinkVideoFrame * InCompletedFrame,BMDOutputFrameCompletionResult InResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-432837"></a>

## BlackmagicDesign::Private::FOutputChannelNotificationCallback::ScheduledPlaybackHasStopped

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 86 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FOutputChannelNotificationCallback::ScheduledPlaybackHasStopped()
```

Реализация для этой записи пока не установлена.

<a id="sym-432838"></a>

## BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::FOutputChannelRenderAudioCallback

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 97 · prototype

```
BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::FOutputChannelRenderAudioCallback(FOutputChannel * InOwner,IDeckLinkOutput * InDeckLinkOutput)
```

[Разбор связанной реализации](symbols-0433.md#sym-432731)

<a id="sym-432839"></a>

## BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::~FOutputChannelRenderAudioCallback

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 98 · function

```
BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::~FOutputChannelRenderAudioCallback()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-432840"></a>

## BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::RenderAudioSamples

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 100 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::RenderAudioSamples(BOOL Preroll)
```

Реализация для этой записи пока не установлена.

<a id="sym-432841"></a>

## BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::QueryInterface

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 102 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::QueryInterface(REFIID iid,LPVOID * ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-432842"></a>

## BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::AddRef

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 104 · prototype

```
ULONG STDMETHODCALLTYPE BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-432843"></a>

## BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::Release

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 105 · prototype

```
ULONG STDMETHODCALLTYPE BlackmagicDesign::Private::FOutputChannelRenderAudioCallback::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-432844"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::FDecklinkVideoFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 119 · function

```
BlackmagicDesign::Private::FDecklinkVideoFrame::FDecklinkVideoFrame(IDeckLinkMutableVideoFrame * InWrappedVideoFrame,FHDRMetaData InHDRMetadata)
```

AST · строки 119–124

```
120 Инициализирует — : RefCount(1) , WrappedVideoFrame(InWrappedVideoFrame) , HDRMetadata(MoveTemp(InHDRMetadata))
123 Пустое тело функции.
```

<a id="sym-432845"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::~FDecklinkVideoFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 126 · prototype

```
BlackmagicDesign::Private::FDecklinkVideoFrame::~FDecklinkVideoFrame()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-432846"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::QueryInterface

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 129 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::QueryInterface(REFIID RIID,LPVOID * PPV)
```

Комментарий исходника

```
~ Begin IUnknown interface
```

<a id="sym-432847"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::AddRef

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 130 · prototype

```
ULONG STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::AddRef()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1752](symbols-0433.md#sym-432788)

<a id="sym-432848"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::Release

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 131 · prototype

```
ULONG STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-432849"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetFlags

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 135 · prototype

```
BMDFrameFlags STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetFlags(void)
```

Комментарий исходника

```
~ Begin IDeckLinkVideoFrame Interface
```

<a id="sym-432850"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetWidth

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 136 · prototype

```
long STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetWidth(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-432851"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetHeight

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 137 · prototype

```
long STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetHeight(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-432852"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetRowBytes

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 138 · prototype

```
long STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetRowBytes(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-432853"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetPixelFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 139 · prototype

```
BMDPixelFormat STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetPixelFormat(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-432854"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetBytes

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 140 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetBytes(void ** Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-432855"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetTimecode

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 141 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetTimecode(BMDTimecodeFormat Format,IDeckLinkTimecode ** Timecode)
```

Реализация для этой записи пока не установлена.

<a id="sym-432856"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetAncillaryData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 142 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetAncillaryData(IDeckLinkVideoFrameAncillary ** ancillary)
```

Реализация для этой записи пока не установлена.

<a id="sym-432857"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::SetFlags

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 146 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::SetFlags(BMDFrameFlags NewFlags)
```

Комментарий исходника

```
~ Begin IDeckLinkMutableVideoFrame Interface
```

<a id="sym-432858"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::SetTimecode

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 147 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::SetTimecode(BMDTimecodeFormat Format,IDeckLinkTimecode * Timecode)
```

Реализация для этой записи пока не установлена.

<a id="sym-432859"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::SetTimecodeFromComponents

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 148 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::SetTimecodeFromComponents(BMDTimecodeFormat Format,unsigned char Hours,unsigned char Minutes,unsigned char Seconds,unsigned char Frames,BMDTimecodeFlags Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-432860"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::SetAncillaryData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 149 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::SetAncillaryData(IDeckLinkVideoFrameAncillary * Ancillary)
```

Реализация для этой записи пока не установлена.

<a id="sym-432861"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::SetTimecodeUserBits

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 150 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::SetTimecodeUserBits(BMDTimecodeFormat Format,BMDTimecodeUserBits UserBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-432862"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetInt

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 154 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetInt(BMDDeckLinkFrameMetadataID MetadataId,LONGLONG * Value)
```

Комментарий исходника

```
~ Begin IDeckLinkVideoFrameMetadataExtensions interface
```

<a id="sym-432863"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetFloat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 155 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetFloat(BMDDeckLinkFrameMetadataID MetadataId,double * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-432864"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetFlag

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 156 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetFlag(BMDDeckLinkFrameMetadataID MetadataId,BOOL * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-432865"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetString

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 157 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetString(BMDDeckLinkFrameMetadataID MetadataId,BSTR * Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-432866"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::GetBytes

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 158 · prototype

```
HRESULT STDMETHODCALLTYPE BlackmagicDesign::Private::FDecklinkVideoFrame::GetBytes(BMDDeckLinkFrameMetadataID MetadataId,void * Buffer,unsigned int * BufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-432867"></a>

## BlackmagicDesign::Private::FDecklinkVideoFrame::IsHDRLoggingOK

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 163 · prototype

```
bool BlackmagicDesign::Private::FDecklinkVideoFrame::IsHDRLoggingOK()
```

[Разбор связанной реализации](symbols-0433.md#sym-432809)

Комментарий исходника

```
Utility function to throttle HDR warning logs.
```

<a id="sym-432868"></a>

## BlackmagicDesign::Private::FOutputChannel::FOutputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 190 · prototype

```
BlackmagicDesign::Private::FOutputChannel::FOutputChannel(const FChannelInfo & InChannelInfo,const FOutputChannelOptions InChannelOptions)
```

[Разбор связанной реализации](symbols-0433.md#sym-432740)

<a id="sym-432869"></a>

## BlackmagicDesign::Private::FOutputChannel::~FOutputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 191 · prototype

```
BlackmagicDesign::Private::FOutputChannel::~FOutputChannel()
```

[Разбор связанной реализации](symbols-0433.md#sym-432766)

<a id="sym-432870"></a>

## BlackmagicDesign::Private::FOutputChannel::FOutputChannel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 192 · prototype

```
BlackmagicDesign::Private::FOutputChannel::FOutputChannel(const FOutputChannel &)
```

Явное объявление · строки 192–192

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-432871"></a>

## BlackmagicDesign::Private::FOutputChannel::operator =

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 193 · prototype

```
FOutputChannel & BlackmagicDesign::Private::FOutputChannel::operator =(const FOutputChannel &)
```

Явное объявление · строки 193–193

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-432872"></a>

## BlackmagicDesign::Private::FOutputChannel::Initialize

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 195 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::Initialize()
```

[Разбор связанной реализации](symbols-0433.md#sym-432741)

<a id="sym-432873"></a>

## BlackmagicDesign::Private::FOutputChannel::GetChannelInfo

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 197 · function

```
const FChannelInfo & BlackmagicDesign::Private::FOutputChannel::GetChannelInfo() const
```

Границы Ctags · строки 197–197

```
197 Возвращает ChannelInfo
```

<a id="sym-432874"></a>

## BlackmagicDesign::Private::FOutputChannel::IsCompatible

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 199 · function

```
bool BlackmagicDesign::Private::FOutputChannel::IsCompatible(const FChannelInfo & InChannelInfo,const FOutputChannelOptions & InChannelOptions) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 199–199

```
199 Возвращает true
```

<a id="sym-432875"></a>

## BlackmagicDesign::Private::FOutputChannel::NumberOfListeners

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 201 · prototype

```
size_t BlackmagicDesign::Private::FOutputChannel::NumberOfListeners()
```

[Разбор связанной реализации](symbols-0433.md#sym-432767)

<a id="sym-432876"></a>

## BlackmagicDesign::Private::FOutputChannel::AddListener

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 202 · prototype

```
void BlackmagicDesign::Private::FOutputChannel::AddListener(const FUniqueIdentifier & InIdentifier,ReferencePtr<IOutputEventCallback> InCallback)
```

[Разбор связанной реализации](symbols-0433.md#sym-432768)

<a id="sym-432877"></a>

## BlackmagicDesign::Private::FOutputChannel::RemoveListener

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 203 · prototype

```
void BlackmagicDesign::Private::FOutputChannel::RemoveListener(const FUniqueIdentifier & InIdentifier)
```

[Разбор связанной реализации](symbols-0433.md#sym-432769)

<a id="sym-432878"></a>

## BlackmagicDesign::Private::FOutputChannel::SetVideoFrameData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 205 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::SetVideoFrameData(const FFrameDescriptor & InFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432771)

<a id="sym-432879"></a>

## BlackmagicDesign::Private::FOutputChannel::SetVideoFrameData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 206 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::SetVideoFrameData(FFrameDescriptor_GPUDMA & InFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432772)

<a id="sym-432880"></a>

## BlackmagicDesign::Private::FOutputChannel::ShouldCaptureThisFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 209 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::ShouldCaptureThisFrame(::FTimecode Timecode,uint32 FrameNumber)
```

[Разбор связанной реализации](symbols-0433.md#sym-432773)

Комментарий исходника

```
Return whether to capture or discard a frame based on its timecode and frame number.
```

<a id="sym-432881"></a>

## BlackmagicDesign::Private::FOutputChannel::SetAudioFrameData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 211 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::SetAudioFrameData(const FAudioSamplesDescriptor & InSamples)
```

[Разбор связанной реализации](symbols-0433.md#sym-432774)

<a id="sym-432882"></a>

## BlackmagicDesign::Private::FOutputChannel::OnScheduledFrameCompleted

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 213 · prototype

```
void BlackmagicDesign::Private::FOutputChannel::OnScheduledFrameCompleted(IDeckLinkVideoFrame * InCompletedFrame,BMDOutputFrameCompletionResult InResult)
```

[Разбор связанной реализации](symbols-0433.md#sym-432746)

<a id="sym-432883"></a>

## BlackmagicDesign::Private::FOutputChannel::OnRenderAudio

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 214 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::OnRenderAudio(BOOL bPreRoll)
```

[Разбор связанной реализации](symbols-0433.md#sym-432747)

<a id="sym-432884"></a>

## BlackmagicDesign::Private::FOutputChannel::UnregisterBuffers

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 215 · prototype

```
void BlackmagicDesign::Private::FOutputChannel::UnregisterBuffers()
```

[Разбор связанной реализации](symbols-0433.md#sym-432748)

<a id="sym-432885"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeInterfaces

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 219 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeInterfaces()
```

[Разбор связанной реализации](symbols-0433.md#sym-432743)

<a id="sym-432886"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeLinkConfiguration

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 220 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeLinkConfiguration()
```

[Разбор связанной реализации](symbols-0433.md#sym-432744)

<a id="sym-432887"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeFrameBuffer

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 221 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeFrameBuffer()
```

[Разбор связанной реализации](symbols-0433.md#sym-432745)

<a id="sym-432888"></a>

## BlackmagicDesign::Private::FOutputChannel::VerifyFormatSupport

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 222 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::VerifyFormatSupport()
```

[Разбор связанной реализации](symbols-0433.md#sym-432757)

<a id="sym-432889"></a>

## BlackmagicDesign::Private::FOutputChannel::VerifyIfDeviceUsed

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 223 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::VerifyIfDeviceUsed()
```

[Разбор связанной реализации](symbols-0433.md#sym-432758)

<a id="sym-432890"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeDeckLink

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 224 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeDeckLink()
```

[Разбор связанной реализации](symbols-0433.md#sym-432742)

<a id="sym-432891"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeKeyer

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 225 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeKeyer()
```

[Разбор связанной реализации](symbols-0433.md#sym-432759)

<a id="sym-432892"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeAudio

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 226 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeAudio()
```

[Разбор связанной реализации](symbols-0433.md#sym-432760)

<a id="sym-432893"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeVideo

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 227 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeVideo()
```

[Разбор связанной реализации](symbols-0433.md#sym-432761)

<a id="sym-432894"></a>

## BlackmagicDesign::Private::FOutputChannel::InitializeWaitForInterlacedOddFieldEvent

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 228 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::InitializeWaitForInterlacedOddFieldEvent()
```

[Разбор связанной реализации](symbols-0433.md#sym-432762)

<a id="sym-432895"></a>

## BlackmagicDesign::Private::FOutputChannel::SendPreRollFrames

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 230 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::SendPreRollFrames()
```

[Разбор связанной реализации](symbols-0433.md#sym-432764)

<a id="sym-432896"></a>

## BlackmagicDesign::Private::FOutputChannel::EmbedTimecodeInFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 231 · prototype

```
void BlackmagicDesign::Private::FOutputChannel::EmbedTimecodeInFrame(FOutputFrame * InFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432765)

<a id="sym-432897"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 236 · prototype

```
FOutputFrame * BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrame(const FBaseFrameData & InFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432775)

Комментарий исходника

```
Frame management
```

<a id="sym-432898"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameInterlaced

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 237 · prototype

```
FOutputFrame * BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameInterlaced(const FBaseFrameData & InFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432781)

<a id="sym-432899"></a>

## BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameProgressive

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 238 · prototype

```
FOutputFrame * BlackmagicDesign::Private::FOutputChannel::FetchAvailableWritingFrameProgressive(const FBaseFrameData & InFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432776)

<a id="sym-432900"></a>

## BlackmagicDesign::Private::FOutputChannel::PushWhenFrameReady

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 239 · prototype

```
void BlackmagicDesign::Private::FOutputChannel::PushWhenFrameReady(FOutputFrame * InFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432786)

<a id="sym-432901"></a>

## BlackmagicDesign::Private::FOutputChannel::IsFrameReadyToBeRead

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 240 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::IsFrameReadyToBeRead(FOutputFrame * InFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432787)

<a id="sym-432902"></a>

## BlackmagicDesign::Private::FOutputChannel::ScheduleOutputFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 241 · prototype

```
bool BlackmagicDesign::Private::FOutputChannel::ScheduleOutputFrame(FOutputFrame * InFrame)
```

[Разбор связанной реализации](symbols-0433.md#sym-432749)

<a id="sym-432903"></a>

## BlackmagicDesign::Private::FOutputChannel::AdvanceTime

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 242 · prototype

```
void BlackmagicDesign::Private::FOutputChannel::AdvanceTime()
```

[Разбор связанной реализации](symbols-0433.md#sym-432750)

<a id="sym-432904"></a>

## BlackmagicDesign::Private::FOutputChannel::GetNumAudioSamplesPerFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 244 · prototype

```
uint32_t BlackmagicDesign::Private::FOutputChannel::GetNumAudioSamplesPerFrame()
```

[Разбор связанной реализации](symbols-0433.md#sym-432751)

<a id="sym-432905"></a>

## BlackmagicDesign::Private::FOutputChannel::GetAudioBitDepth

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 245 · prototype

```
uint8_t BlackmagicDesign::Private::FOutputChannel::GetAudioBitDepth()
```

[Разбор связанной реализации](symbols-0433.md#sym-432752)

<a id="sym-432906"></a>

## BlackmagicDesign::Private::FOutputChannel::VideoThread_ScheduleVideo

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 247 · prototype

```
void BlackmagicDesign::Private::FOutputChannel::VideoThread_ScheduleVideo()
```

[Разбор связанной реализации](symbols-0433.md#sym-432753)

<a id="sym-432907"></a>

## BlackmagicDesign::Private::FOutputChannel::AudioThread_ScheduleAudioSamples

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 248 · prototype

```
void BlackmagicDesign::Private::FOutputChannel::AudioThread_ScheduleAudioSamples()
```

[Разбор связанной реализации](symbols-0433.md#sym-432755)

<a id="sym-432908"></a>

## BlackmagicDesign::Private::FOutputChannel::GetBytesPerPixel

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 250 · prototype

```
uint8_t BlackmagicDesign::Private::FOutputChannel::GetBytesPerPixel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-432909"></a>

## BlackmagicDesign::Private::FOutputChannel::FOutputFrame::FOutputFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 308 · prototype

```
BlackmagicDesign::Private::FOutputChannel::FOutputFrame::FOutputFrame()
```

[Разбор связанной реализации](symbols-0433.md#sym-432737)

<a id="sym-432910"></a>

## BlackmagicDesign::Private::FOutputChannel::FOutputFrame::~FOutputFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 309 · prototype

```
BlackmagicDesign::Private::FOutputChannel::FOutputFrame::~FOutputFrame()
```

[Разбор связанной реализации](symbols-0433.md#sym-432738)

<a id="sym-432911"></a>

## BlackmagicDesign::Private::FOutputChannel::FOutputFrame::FOutputFrame

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 310 · prototype

```
BlackmagicDesign::Private::FOutputChannel::FOutputFrame::FOutputFrame(const FOutputFrame &)
```

Явное объявление · строки 310–310

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-432912"></a>

## BlackmagicDesign::Private::FOutputChannel::FOutputFrame::operator =

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 311 · prototype

```
FOutputFrame & BlackmagicDesign::Private::FOutputChannel::FOutputFrame::operator =(const FOutputFrame &)
```

Явное объявление · строки 311–311

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-432913"></a>

## BlackmagicDesign::Private::FOutputChannel::FOutputFrame::Clear

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicOutputChannel.h, строка 336 · prototype

```
void BlackmagicDesign::Private::FOutputChannel::FOutputFrame::Clear()
```

[Разбор связанной реализации](symbols-0433.md#sym-432739)

<a id="sym-432914"></a>

## BlackmagicDesign::Private::VideoFormatsScanner::VideoFormatsScanner

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicVideoFormats.cpp, строка 17 · function

```
BlackmagicDesign::Private::VideoFormatsScanner::VideoFormatsScanner(int32_t InDeviceId,bool bForOutput)
```

AST с фрагментами · строки 17–108

```
19 Объявляет — IDeckLink* DesiredDeckLink = nullptr;
20 Объявляет — IDeckLinkIterator* DeckLinkIterator = BlackmagicPlatform::CreateDeckLinkIterator();
21 Если (DeckLinkIterator)
24   Объявляет — IDeckLink* DeckLinkItt = nullptr;
25   Объявляет — int32_t Index = 1;
26   Цикл — for (; (DeckLinkIterator->Next(&DeckLinkItt) == S_OK); ++Index)
28     Если (Index == InDeviceId)
30       Записывает в DesiredDeckLink значение DeckLinkItt
31       Выходит из ближайшего цикла или switch — break;
33     Иначе
35       Вызывает DeckLinkItt->Release()
39   Вызывает BlackmagicPlatform::DestroyDeckLinkIterator(DeckLinkIterator)
42 Если (DesiredDeckLink != nullptr)
44   Если (!bForOutput)
46     Объявляет — IDeckLinkInput* DeckLinkInput = nullptr;
47     Объявляет — HRESULT Result = DesiredDeckLink->QueryInterface(IID_IDeckLinkInput, (void**)&DeckLinkInput);
48     Если (Result == S_OK && DeckLinkInput != nullptr)
50       Объявляет — IDeckLinkDisplayModeIterator* ModeIterator = nullptr;
51       Записывает в Result значение DeckLinkInput->GetDisplayModeIterator(&ModeIterator)
52       Если (Result == S_OK && ModeIterator != nullptr)
54         Объявляет — IDeckLinkDisplayMode* Mode = nullptr;
55         Цикл с условием — while (ModeIterator->Next(&Mode) == S_OK)
57           Объявляет — BOOL bSupported = FALSE;
58           Объявляет — const BMDPixelFormat PixelFormat = ENUM(BMDPixelFormat)::bmdFormat8BitYUV;
59           Записывает в Result значение DeckLinkInput->DoesSupportVideoMode(bmdVideoConnectionUnspecified, Mode->GetDisplayMode(), PixelFormat, bmdNoVideoInputConversion, bmdSupportedVideoModeDefault, nullptr, &bSupported)
60           Если (Result == S_OK && bSupported)
62             Вызывает FormatList.emplace_back(GetVideoFormat(Mode))
65           Вызывает Mode->Release()
68         Вызывает ModeIterator->Release()
71       Вызывает DeckLinkInput->Release()
74   Иначе
76     Объявляет — IDeckLinkOutput* DeckLinkOutput = nullptr;
77     Объявляет — HRESULT Result = DesiredDeckLink->QueryInterface(IID_IDeckLinkOutput, (void**)&DeckLinkOutput);
78     Если (Result == S_OK && DeckLinkOutput != nullptr)
80       Объявляет — IDeckLinkDisplayModeIterator* ModeIterator = nullptr;
81       Записывает в Result значение DeckLinkOutput->GetDisplayModeIterator(&ModeIterator)
82       Если (Result == S_OK && ModeIterator != nullptr)
84         Объявляет — IDeckLinkDisplayMode* Mode = nullptr;
85         Цикл с условием — while (ModeIterator->Next(&Mode) == S_OK)
87           Объявляет — BMDDisplayMode ActualDisplayMode = bmdModeUnknown;
88           Объявляет — BOOL bSupported = FALSE;
89           Объявляет — const BMDPixelFormat PixelFormat = ENUM(BMDPixelFormat)::bmdFormat8BitYUV;
90           Записывает в Result значение DeckLinkOutput->DoesSupportVideoMode(bmdVideoConnectionUnspecified, Mode->GetDisplayMode(), PixelFormat, bmdNoVideoOutputConversion, bmdSupportedVideoModeDefault, &ActualDisplayMode, &bSupported)
91           Если (Result == S_OK && bSupported)
93             Вызывает FormatList.emplace_back(GetVideoFormat(Mode))
96           Вызывает Mode->Release()
99         Вызывает ModeIterator->Release()
102       Вызывает DeckLinkOutput->Release()
106   Вызывает DesiredDeckLink->Release()
```

<a id="sym-432915"></a>

## BlackmagicDesign::Private::VideoFormatsScanner::GetVideoFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicVideoFormats.cpp, строка 110 · function

```
BlackmagicVideoFormats::VideoFormatDescriptor BlackmagicDesign::Private::VideoFormatsScanner::GetVideoFormat(IDeckLinkDisplayMode * InBlackmagicVideoMode)
```

AST · строки 110–140

```
112 Если (InBlackmagicVideoMode == nullptr)
114   Возвращает BlackmagicVideoFormats::VideoFormatDescriptor()
117 Объявляет — BlackmagicVideoFormats::VideoFormatDescriptor NewFormat;
118 Записывает в NewFormat.VideoFormatIndex значение InBlackmagicVideoMode->GetDisplayMode()
120 Объявляет — BMDTimeValue Scale = 0;
121 Объявляет — BMDTimeScale FrameDuration = 0;
122 Объявляет — const HRESULT Result = InBlackmagicVideoMode->GetFrameRate(&Scale, &FrameDuration);
123 Вызывает check(Result == S_OK)
124 Записывает в NewFormat.FrameRateNumerator значение (uint32_t)FrameDuration
125 Записывает в NewFormat.FrameRateDenominator значение (uint32_t)Scale
127 Записывает в NewFormat.ResolutionWidth значение InBlackmagicVideoMode->GetWidth()
128 Записывает в NewFormat.ResolutionHeight значение InBlackmagicVideoMode->GetHeight()
129 Записывает в NewFormat.bIsProgressiveStandard значение InBlackmagicVideoMode->GetFieldDominance() == bmdProgressiveFrame
130 Записывает в NewFormat.bIsInterlacedStandard значение InBlackmagicVideoMode->GetFieldDominance() == bmdUpperFieldFirst || InBlackmagicVideoMode->GetFieldDominance() == bmdLowerFieldFirst
131 Записывает в NewFormat.bIsPsfStandard значение InBlackmagicVideoMode->GetFieldDominance() == bmdProgressiveSegmentedFrame
132 Записывает в NewFormat.bIsSD значение Helpers::IsSDFormat(InBlackmagicVideoMode->GetDisplayMode())
133 Записывает в NewFormat.bIsHD значение Helpers::IsHDFormat(InBlackmagicVideoMode->GetDisplayMode())
134 Записывает в NewFormat.bIs2K значение Helpers::Is2kFormat(InBlackmagicVideoMode->GetDisplayMode())
135 Записывает в NewFormat.bIs4K значение Helpers::Is4kFormat(InBlackmagicVideoMode->GetDisplayMode())
136 Записывает в NewFormat.bIs8K значение Helpers::Is8kFormat(InBlackmagicVideoMode->GetDisplayMode())
138 Записывает в NewFormat.bIsValid значение true
139 Возвращает NewFormat
```

<a id="sym-432916"></a>

## BlackmagicDesign::Private::VideoFormatsScanner::VideoFormatsScanner

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicVideoFormats.h, строка 19 · prototype

```
BlackmagicDesign::Private::VideoFormatsScanner::VideoFormatsScanner(int32_t InDeviceId,bool bForOutput)
```

[Разбор связанной реализации](symbols-0433.md#sym-432914)

<a id="sym-432917"></a>

## BlackmagicDesign::Private::VideoFormatsScanner::GetVideoFormat

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/BlackmagicVideoFormats.h, строка 21 · prototype

```
BlackmagicDesign::BlackmagicVideoFormats::VideoFormatDescriptor BlackmagicDesign::Private::VideoFormatsScanner::GetVideoFormat(IDeckLinkDisplayMode * InBlackmagicVideoMode)
```

[Разбор связанной реализации](symbols-0433.md#sym-432915)

<a id="sym-432918"></a>

## IsEqualIID

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.cpp, строка 15 · function

```
bool IsEqualIID(REFIID LHS,REFIID RHS)
```

AST · строки 15–18

```
17 Возвращает memcmp(&LHS, &RHS, sizeof(REFIID)) == 0
```

<a id="sym-432919"></a>

## BlackmagicPlatform::InitializeAPI

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.cpp, строка 23 · function

```
bool BlackmagicPlatform::InitializeAPI()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-432920"></a>

## BlackmagicPlatform::ReleaseAPI

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.cpp, строка 28 · function

```
void BlackmagicPlatform::ReleaseAPI()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-432921"></a>

## BlackmagicPlatform::GetName

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.cpp, строка 32 · function

```
std::string BlackmagicPlatform::GetName(IDeckLinkDisplayMode * DisplayMode)
```

AST · строки 32–43

```
34 Если (DisplayMode)
36   Объявляет — const char* Str;
37   Вызывает DisplayMode->GetName(&Str)
38   Объявляет — std::string StandardStr(Str);
39   Вызывает free((void*)Str)
40   Возвращает StandardStr
42 Возвращает std::string()
```

<a id="sym-432922"></a>

## BlackmagicPlatform::CreateDeckLinkIterator

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.cpp, строка 45 · function

```
IDeckLinkIterator * BlackmagicPlatform::CreateDeckLinkIterator()
```

AST · строки 45–55

```
47 Объявляет — IDeckLinkIterator* DeckLinkIterator = CreateDeckLinkIteratorInstance();
49 Если (!DeckLinkIterator)
51   Вызывает UE_LOGF(LogBlackmagicCore, Error,"A DeckLink iterator could not be created. The DeckLink drivers may not be installed.")
54 Возвращает DeckLinkIterator
```

<a id="sym-432923"></a>

## BlackmagicPlatform::DestroyDeckLinkIterator

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.cpp, строка 57 · function

```
void BlackmagicPlatform::DestroyDeckLinkIterator(IDeckLinkIterator * DeckLink)
```

AST · строки 57–63

```
59 Если (DeckLink)
61   Вызывает DeckLink->Release()
```

<a id="sym-432924"></a>

## BlackmagicPlatform::CreateDeckLinkVideoConversion

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.cpp, строка 65 · function

```
IDeckLinkVideoConversion * BlackmagicPlatform::CreateDeckLinkVideoConversion()
```

AST · строки 65–75

```
67 Объявляет — IDeckLinkVideoConversion* DeckLinkVideoConversion = CreateVideoConversionInstance();
69 Если (!DeckLinkVideoConversion)
71   Вызывает UE_LOGF(LogBlackmagicCore, Error,"A DeckLink video conversion could not be created. The DeckLink drivers may not be installed.")
74 Возвращает DeckLinkVideoConversion
```

<a id="sym-432925"></a>

## BlackmagicPlatform::DestroyDeckLinkVideoConversion

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.cpp, строка 77 · function

```
void BlackmagicPlatform::DestroyDeckLinkVideoConversion(IDeckLinkVideoConversion * DeckLink)
```

AST · строки 77–83

```
79 Если (DeckLink)
81   Вызывает DeckLink->Release()
```

<a id="sym-432926"></a>

## BlackmagicPlatform::SetThreadPriority_TimeCritical

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.cpp, строка 85 · function

```
void BlackmagicPlatform::SetThreadPriority_TimeCritical(std::thread & InThread)
```

AST · строки 85–97

```
87 Объявляет — pthread_attr_t Attributes;
88 Объявляет — int Policy = 0;
89 Объявляет — int Priority = 0;
90 Вызывает pthread_attr_init(&Attributes)
91 Вызывает pthread_attr_getschedpolicy(&Attributes, &Policy)
92 Записывает в Policy значение sched_get_priority_max(Priority)
94 Вызывает pthread_setschedprio(InThread.native_handle(), Priority)
96 Вызывает pthread_attr_destroy(&Attributes)
```

<a id="sym-432927"></a>

## BlackmagicPlatform::GetDisplayName

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.cpp, строка 99 · function

```
bool BlackmagicPlatform::GetDisplayName(IDeckLink * Device,TCHAR * OutDisplayName,int32_t Size)
```

AST · строки 99–114

```
101 Объявляет — const char* DisplayName = 0;
102 Объявляет — HRESULT Result = Device->GetDisplayName(&DisplayName);
103 Если (Result == S_OK)
105   Объявляет — TStringConvert<UTF8CHAR, TCHAR> StringConvert;
106   Объявляет — int32 SourceLength = FCStringAnsi::Strlen(DisplayName) + 1;
107   Объявляет — int32 ConvertedLength = StringConvert.ConvertedLength(DisplayName, SourceLength);
108   Вызывает check(ConvertedLength < Size)
109   Вызывает StringConvert.Convert(OutDisplayName, ConvertedLength, DisplayName, SourceLength)
110   Возвращает true
113 Возвращает false
```

<a id="sym-432928"></a>

## BlackmagicPlatform::Allocate

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.cpp, строка 116 · function

```
void * BlackmagicPlatform::Allocate(uint32_t Size)
```

Возвращает результат malloc с аргументами Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–120

```
119 Возвращает malloc(Size)
```

<a id="sym-432929"></a>

## BlackmagicPlatform::Free

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.cpp, строка 122 · function

```
bool BlackmagicPlatform::Free(void * Address,uint32_t Size)
```

AST · строки 122–126

```
124 Вызывает free(Address)
125 Возвращает true
```

<a id="sym-432930"></a>

## IsEqualIID

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.h, строка 31 · prototype

```
bool IsEqualIID(REFIID LHS,REFIID RHS)
```

[Разбор связанной реализации](symbols-0433.md#sym-432918)

Комментарий исходника

```
Defined outside of namespace to match windows' implementation
```

<a id="sym-432931"></a>

## BlackmagicPlatform::GetName

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.h, строка 35 · prototype

```
std::string BlackmagicPlatform::GetName(IDeckLinkDisplayMode * DisplayMode)
```

[Разбор связанной реализации](symbols-0433.md#sym-432921)

<a id="sym-432932"></a>

## BlackmagicPlatform::InitializeAPI

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.h, строка 37 · prototype

```
bool BlackmagicPlatform::InitializeAPI()
```

[Разбор связанной реализации](symbols-0433.md#sym-432919)

<a id="sym-432933"></a>

## BlackmagicPlatform::ReleaseAPI

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.h, строка 38 · prototype

```
void BlackmagicPlatform::ReleaseAPI()
```

[Разбор связанной реализации](symbols-0433.md#sym-432920)

<a id="sym-432934"></a>

## BlackmagicPlatform::CreateDeckLinkIterator

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.h, строка 40 · prototype

```
IDeckLinkIterator * BlackmagicPlatform::CreateDeckLinkIterator()
```

[Разбор связанной реализации](symbols-0433.md#sym-432922)

<a id="sym-432935"></a>

## BlackmagicPlatform::DestroyDeckLinkIterator

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.h, строка 41 · prototype

```
void BlackmagicPlatform::DestroyDeckLinkIterator(IDeckLinkIterator *)
```

[Разбор связанной реализации](symbols-0433.md#sym-432923)

<a id="sym-432936"></a>

## BlackmagicPlatform::CreateDeckLinkVideoConversion

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.h, строка 43 · prototype

```
IDeckLinkVideoConversion * BlackmagicPlatform::CreateDeckLinkVideoConversion()
```

[Разбор связанной реализации](symbols-0433.md#sym-432924)

<a id="sym-432937"></a>

## BlackmagicPlatform::DestroyDeckLinkVideoConversion

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.h, строка 44 · prototype

```
void BlackmagicPlatform::DestroyDeckLinkVideoConversion(IDeckLinkVideoConversion *)
```

[Разбор связанной реализации](symbols-0433.md#sym-432925)

<a id="sym-432938"></a>

## BlackmagicPlatform::SetThreadPriority_TimeCritical

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.h, строка 46 · prototype

```
void BlackmagicPlatform::SetThreadPriority_TimeCritical(std::thread & InThread)
```

[Разбор связанной реализации](symbols-0433.md#sym-432926)

<a id="sym-432939"></a>

## BlackmagicPlatform::GetDisplayName

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.h, строка 48 · prototype

```
bool BlackmagicPlatform::GetDisplayName(IDeckLink * Device,TCHAR * OutDisplayName,int32_t Size)
```

[Разбор связанной реализации](symbols-0433.md#sym-432927)

<a id="sym-432940"></a>

## BlackmagicPlatform::Allocate

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.h, строка 50 · prototype

```
void * BlackmagicPlatform::Allocate(uint32_t Size)
```

[Разбор связанной реализации](symbols-0433.md#sym-432928)

<a id="sym-432941"></a>

## BlackmagicPlatform::Free

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Linux/LinuxPlatform.h, строка 51 · prototype

```
bool BlackmagicPlatform::Free(void * Address,uint32_t Size)
```

[Разбор связанной реализации](symbols-0433.md#sym-432929)

<a id="sym-432942"></a>

## BlackmagicPlatform::InitializeAPI

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.cpp, строка 15 · function

```
bool BlackmagicPlatform::InitializeAPI()
```

AST · строки 15–23

```
17 Объявляет — bool bResult = FWindowsPlatformMisc::CoInitialize();
18 Если (!bResult)
20   Вызывает UE_LOGF(LogBlackmagicCore, Error,"Initialization of Blackmagic COM failed")
22 Возвращает bResult
```

<a id="sym-432943"></a>

## BlackmagicPlatform::ReleaseAPI

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.cpp, строка 25 · function

```
void BlackmagicPlatform::ReleaseAPI()
```

Передаёт управление FWindowsPlatformMisc::CoUninitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает FWindowsPlatformMisc::CoUninitialize()
```

<a id="sym-432944"></a>

## BlackmagicPlatform::GetName

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.cpp, строка 30 · function

```
std::string BlackmagicPlatform::GetName(IDeckLinkDisplayMode * InDisplayMode)
```

AST · строки 30–47

```
32 Если (InDisplayMode)
34   Объявляет — BSTR str;
35   Объявляет — std::string stdStr;
37   Если (SUCCEEDED(InDisplayMode->GetName(&str)))
39     Объявляет — _bstr_t myBStr(str);
40     Записывает в stdStr значение myBStr
41     Вызывает SysFreeString(str)
44   Возвращает stdStr
46 Возвращает std::string()
```

<a id="sym-432945"></a>

## BlackmagicPlatform::CreateDeckLinkIterator

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.cpp, строка 49 · function

```
IDeckLinkIterator * BlackmagicPlatform::CreateDeckLinkIterator()
```

AST · строки 49–61

```
51 Объявляет — IDeckLinkIterator* DeckLinkIterator = nullptr;
52 Объявляет — HRESULT Result = CoCreateInstance(CLSID_CDeckLinkIterator, NULL, CLSCTX_ALL, IID_IDeckLinkIterator, (void**)&DeckLinkIterator);
54 Если (FAILED(Result))
56   Вызывает UE_LOGF(LogBlackmagicCore, Error,"A DeckLink iterator could not be created - %08x. The DeckLink drivers may not be installed.", Result)
57   Записывает в DeckLinkIterator значение nullptr
60 Возвращает DeckLinkIterator
```

<a id="sym-432946"></a>

## BlackmagicPlatform::DestroyDeckLinkIterator

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.cpp, строка 63 · function

```
void BlackmagicPlatform::DestroyDeckLinkIterator(IDeckLinkIterator * DeckLink)
```

AST · строки 63–69

```
65 Если (DeckLink)
67   Вызывает DeckLink->Release()
```

<a id="sym-432947"></a>

## BlackmagicPlatform::CreateDeckLinkVideoConversion

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.cpp, строка 71 · function

```
IDeckLinkVideoConversion * BlackmagicPlatform::CreateDeckLinkVideoConversion()
```

AST · строки 71–83

```
73 Объявляет — IDeckLinkVideoConversion* DeckLinkVideoConversion = nullptr;
74 Объявляет — HRESULT Result = CoCreateInstance(CLSID_CDeckLinkVideoConversion, NULL, CLSCTX_ALL, IID_IDeckLinkVideoConversion, (void**)&DeckLinkVideoConversion);
76 Если (FAILED(Result))
78   Вызывает UE_LOGF(LogBlackmagicCore, Error,"A DeckLink video conversion could not be created - %08x. The DeckLink drivers may not be installed.", Result)
79   Записывает в DeckLinkVideoConversion значение nullptr
82 Возвращает DeckLinkVideoConversion
```

<a id="sym-432948"></a>

## BlackmagicPlatform::DestroyDeckLinkVideoConversion

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.cpp, строка 85 · function

```
void BlackmagicPlatform::DestroyDeckLinkVideoConversion(IDeckLinkVideoConversion * DeckLink)
```

AST · строки 85–91

```
87 Если (DeckLink)
89   Вызывает DeckLink->Release()
```

<a id="sym-432949"></a>

## BlackmagicPlatform::SetThreadPriority_TimeCritical

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.cpp, строка 93 · function

```
void BlackmagicPlatform::SetThreadPriority_TimeCritical(std::thread & InThread)
```

AST · строки 93–96

```
95 Вызывает SetThreadPriority(InThread.native_handle(), THREAD_PRIORITY_TIME_CRITICAL)
```

<a id="sym-432950"></a>

## BlackmagicPlatform::GetDisplayName

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.cpp, строка 98 · function

```
bool BlackmagicPlatform::GetDisplayName(IDeckLink * Device,TCHAR * OutDisplayName,int32_t Size)
```

AST · строки 98–110

```
100 Объявляет — BSTR DeviceName = 0;
101 Объявляет — HRESULT Result = Device->GetDisplayName(&DeviceName);
102 Если (Result == S_OK)
104   Вызывает wcscpy_s(OutDisplayName, BlackmagicDesign::BlackmagicDeviceScanner::FormatedTextSize, DeviceName)
105   Вызывает ::SysFreeString(DeviceName)
106   Возвращает true
109 Возвращает false
```

<a id="sym-432951"></a>

## BlackmagicPlatform::Allocate

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.cpp, строка 112 · function

```
void * BlackmagicPlatform::Allocate(uint32_t BufferSize)
```

Возвращает результат VirtualAlloc с аргументами NULL, BufferSize, MEM_COMMIT | MEM_RESERVE | MEM_WRITE_WATCH, PAGE_READWRITE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает VirtualAlloc(NULL, BufferSize, MEM_COMMIT | MEM_RESERVE | MEM_WRITE_WATCH, PAGE_READWRITE)
```

<a id="sym-432952"></a>

## BlackmagicPlatform::Free

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.cpp, строка 117 · function

```
bool BlackmagicPlatform::Free(void * Address,uint32_t BufferSize)
```

Возвращает результат VirtualFree с аргументами Address, BufferSize, MEM_RELEASE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает VirtualFree(Address, BufferSize, MEM_RELEASE)
```

<a id="sym-432953"></a>

## BlackmagicPlatform::InitializeAPI

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.h, строка 32 · prototype

```
bool BlackmagicPlatform::InitializeAPI()
```

[Разбор связанной реализации](symbols-0433.md#sym-432942)

<a id="sym-432954"></a>

## BlackmagicPlatform::ReleaseAPI

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.h, строка 33 · prototype

```
void BlackmagicPlatform::ReleaseAPI()
```

[Разбор связанной реализации](symbols-0433.md#sym-432943)

<a id="sym-432955"></a>

## BlackmagicPlatform::GetName

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.h, строка 35 · prototype

```
std::string BlackmagicPlatform::GetName(IDeckLinkDisplayMode * DisplayMode)
```

[Разбор связанной реализации](symbols-0433.md#sym-432921)

<a id="sym-432956"></a>

## BlackmagicPlatform::CreateDeckLinkIterator

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.h, строка 37 · prototype

```
IDeckLinkIterator * BlackmagicPlatform::CreateDeckLinkIterator()
```

[Разбор связанной реализации](symbols-0433.md#sym-432945)

<a id="sym-432957"></a>

## BlackmagicPlatform::DestroyDeckLinkIterator

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.h, строка 38 · prototype

```
void BlackmagicPlatform::DestroyDeckLinkIterator(IDeckLinkIterator *)
```

[Разбор связанной реализации](symbols-0433.md#sym-432946)

<a id="sym-432958"></a>

## BlackmagicPlatform::CreateDeckLinkVideoConversion

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.h, строка 40 · prototype

```
IDeckLinkVideoConversion * BlackmagicPlatform::CreateDeckLinkVideoConversion()
```

[Разбор связанной реализации](symbols-0433.md#sym-432947)

<a id="sym-432959"></a>

## BlackmagicPlatform::DestroyDeckLinkVideoConversion

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.h, строка 41 · prototype

```
void BlackmagicPlatform::DestroyDeckLinkVideoConversion(IDeckLinkVideoConversion *)
```

[Разбор связанной реализации](symbols-0433.md#sym-432948)

<a id="sym-432960"></a>

## BlackmagicPlatform::SetThreadPriority_TimeCritical

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.h, строка 43 · prototype

```
void BlackmagicPlatform::SetThreadPriority_TimeCritical(std::thread & InThread)
```

[Разбор связанной реализации](symbols-0433.md#sym-432949)

<a id="sym-432961"></a>

## BlackmagicPlatform::GetDisplayName

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.h, строка 45 · prototype

```
bool BlackmagicPlatform::GetDisplayName(IDeckLink * Device,TCHAR * OutDisplayName,int32_t Size)
```

[Разбор связанной реализации](symbols-0433.md#sym-432950)

<a id="sym-432962"></a>

## BlackmagicPlatform::Allocate

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.h, строка 47 · prototype

```
void * BlackmagicPlatform::Allocate(uint32_t BufferSize)
```

[Разбор связанной реализации](symbols-0433.md#sym-432951)

<a id="sym-432963"></a>

## BlackmagicPlatform::Free

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/Platform/Win/WinPlatform.h, строка 48 · prototype

```
bool BlackmagicPlatform::Free(void * Address,uint32_t BufferSize)
```

[Разбор связанной реализации](symbols-0433.md#sym-432952)

<a id="sym-432964"></a>

## BlackmagicDesign::Private::IsSSE2Available

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/SSE2MemCpy.cpp, строка 22 · function

```
bool BlackmagicDesign::Private::IsSSE2Available()
```

AST · строки 22–38

```
24 Ветка препроцессора — #ifdef SSE2_MEM_CPY
25   Ветка препроцессора — #if defined(PLATFORM_WINDOWS) && PLATFORM_WINDOWS
26     Объявляет — int CPUInfo[4];
27     Вызывает __cpuid(CPUInfo, 1)
28     Возвращает (CPUInfo[3] & (1 << 26)) != 0
29     Ветка препроцессора — #elif defined(PLATFORM_LINUX) && PLATFORM_LINUX
33       Возвращает false
35   Ветка препроцессора — #else
36     Возвращает false
```

<a id="sym-432965"></a>

## BlackmagicDesign::Private::IsCorrectlyAlignedForSSE2MemCpy

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/SSE2MemCpy.cpp, строка 40 · function

```
bool BlackmagicDesign::Private::IsCorrectlyAlignedForSSE2MemCpy(const void * InDst,const void * InSrc,unsigned int InSize)
```

AST · строки 40–47

```
42 Ветка препроцессора — #ifdef SSE2_MEM_CPY
43   Возвращает (((unsigned long long)(InDst) & 15) == 0) && (((unsigned long long)(InSrc) & 15) == 0) && ((InSize & 127) == 0)
44   Ветка препроцессора — #else
45     Возвращает false
```

<a id="sym-432966"></a>

## BlackmagicDesign::Private::SSE2MemCpy

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/SSE2MemCpy.cpp, строка 49 · function

```
void BlackmagicDesign::Private::SSE2MemCpy(const void * InDst,const void * InSrc,unsigned int InSize)
```

AST · строки 49–82

```
51 Ветка препроцессора — #ifdef SSE2_MEM_CPY
52   Объявляет — __m128i* Dst = (__m128i*)InDst;
53   Объявляет — __m128i* Src = (__m128i*)InSrc;
55   Записывает в InSize значение InSize >> 7
56   Цикл — for (unsigned int i = 0; i < InSize; i++)
58     Вызывает _mm_prefetch((char *)(Src + 8), 0)
59     Вызывает _mm_prefetch((char *)(Src + 10), 0)
60     Вызывает _mm_prefetch((char *)(Src + 12), 0)
61     Вызывает _mm_prefetch((char *)(Src + 14), 0)
62     Объявляет — __m128i m0 = _mm_load_si128(Src + 0);
63     Объявляет — __m128i m1 = _mm_load_si128(Src + 1);
64     Объявляет — __m128i m2 = _mm_load_si128(Src + 2);
65     Объявляет — __m128i m3 = _mm_load_si128(Src + 3);
66     Объявляет — __m128i m4 = _mm_load_si128(Src + 4);
67     Объявляет — __m128i m5 = _mm_load_si128(Src + 5);
68     Объявляет — __m128i m6 = _mm_load_si128(Src + 6);
69     Объявляет — __m128i m7 = _mm_load_si128(Src + 7);
70     Вызывает _mm_stream_si128(Dst + 0, m0)
71     Вызывает _mm_stream_si128(Dst + 1, m1)
72     Вызывает _mm_stream_si128(Dst + 2, m2)
73     Вызывает _mm_stream_si128(Dst + 3, m3)
74     Вызывает _mm_stream_si128(Dst + 4, m4)
75     Вызывает _mm_stream_si128(Dst + 5, m5)
76     Вызывает _mm_stream_si128(Dst + 6, m6)
77     Вызывает _mm_stream_si128(Dst + 7, m7)
78     Обновляет Src операцией += с 8
79     Обновляет Dst операцией += с 8
```

<a id="sym-432967"></a>

## BlackmagicDesign::Private::IsSSE2Available

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/SSE2MemCpy.h, строка 9 · prototype

```
bool BlackmagicDesign::Private::IsSSE2Available()
```

[Разбор связанной реализации](symbols-0433.md#sym-432964)

<a id="sym-432968"></a>

## BlackmagicDesign::Private::IsCorrectlyAlignedForSSE2MemCpy

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/SSE2MemCpy.h, строка 10 · prototype

```
bool BlackmagicDesign::Private::IsCorrectlyAlignedForSSE2MemCpy(const void * InDst,const void * InSrc,unsigned int InSize)
```

[Разбор связанной реализации](symbols-0433.md#sym-432965)

<a id="sym-432969"></a>

## BlackmagicDesign::Private::SSE2MemCpy

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/SSE2MemCpy.h, строка 11 · prototype

```
void BlackmagicDesign::Private::SSE2MemCpy(const void * InDst,const void * InSrc,unsigned int InSize)
```

[Разбор связанной реализации](symbols-0433.md#sym-432966)

<a id="sym-432970"></a>

## Blackmagic::Private::IPoolable::~IPoolable

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/ThreadSafeObjectPool.h, строка 15 · function

```
Blackmagic::Private::IPoolable::~IPoolable()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-432971"></a>

## Blackmagic::Private::IPoolable::Clear

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/ThreadSafeObjectPool.h, строка 17 · prototype

```
void Blackmagic::Private::IPoolable::Clear()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-432972"></a>

## Blackmagic::Private::ThreadSafeObjectPool::ThreadSafeObjectPool

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/ThreadSafeObjectPool.h, строка 24 · function

```
Blackmagic::Private::ThreadSafeObjectPool::ThreadSafeObjectPool(uint32_t PoolCapacity)
```

AST · строки 24–28

```
26 Операция — static_assert(std::is_convertible<ObjectType*, IPoolable*>::value, "ObjectType must inherit from IPoolable");
27 Вызывает Reserve(PoolCapacity)
```

<a id="sym-432973"></a>

## Blackmagic::Private::ThreadSafeObjectPool::~ThreadSafeObjectPool

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/ThreadSafeObjectPool.h, строка 31 · function

```
Blackmagic::Private::ThreadSafeObjectPool::~ThreadSafeObjectPool()
```

Передаёт управление Reserve с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Reserve(0)
```

<a id="sym-432974"></a>

## Blackmagic::Private::ThreadSafeObjectPool::Acquire

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/ThreadSafeObjectPool.h, строка 39 · function

```
ObjectType * Blackmagic::Private::ThreadSafeObjectPool::Acquire()
```

AST · строки 39–50

```
41 Объявляет — ObjectType* Result = nullptr;
42 Объявляет — const std::lock_guard<std::mutex> ScopeLock(PoolMutex);
43 Если (Pool.size() > 0)
45   Записывает в Result значение Pool.back()
46   Вызывает Pool.pop_back()
49 Возвращает Result
```

<a id="sym-432975"></a>

## Blackmagic::Private::ThreadSafeObjectPool::Num

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/ThreadSafeObjectPool.h, строка 53 · function

```
size_t Blackmagic::Private::ThreadSafeObjectPool::Num() const
```

AST · строки 53–57

```
55 Объявляет — const std::lock_guard<std::mutex> ScopeLock(PoolMutex);
56 Возвращает Pool.size()
```

<a id="sym-432976"></a>

## Blackmagic::Private::ThreadSafeObjectPool::Release

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/ThreadSafeObjectPool.h, строка 60 · function

```
void Blackmagic::Private::ThreadSafeObjectPool::Release(ObjectType * Object)
```

AST · строки 60–71

```
62 Если (Object == nullptr)
64   Завершает вызов без значения
67 Объявляет — const std::lock_guard<std::mutex> ScopeLock(PoolMutex);
69 Вызывает Object->Clear()
70 Вызывает Pool.push_back(Object)
```

<a id="sym-432977"></a>

## Blackmagic::Private::ThreadSafeObjectPool::Reserve

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/ThreadSafeObjectPool.h, строка 74 · function

```
void Blackmagic::Private::ThreadSafeObjectPool::Reserve(uint32_t NumObjects)
```

AST · строки 74–88

```
76 Объявляет — const std::lock_guard<std::mutex> ScopeLock(PoolMutex);
78 Цикл с условием — while (NumObjects < (uint32_t)Pool.size())
80   Операция — delete Pool.back()
81   Вызывает Pool.pop_back()
84 Цикл с условием — while (NumObjects > (uint32_t)Pool.size())
86   Вызывает Pool.push_back(new ObjectType())
```

<a id="sym-432978"></a>

## Blackmagic::Private::ThreadSafeQueue::Push

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/ThreadSafeQueue.h, строка 17 · function

```
void Blackmagic::Private::ThreadSafeQueue::Push(const T & InValue)
```

AST · строки 17–21

```
19 Объявляет — const std::lock_guard<std::mutex> ScopeLock(QueueMutex);
20 Вызывает List.push_back(InValue)
```

<a id="sym-432979"></a>

## Blackmagic::Private::ThreadSafeQueue::Pop

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/ThreadSafeQueue.h, строка 23 · function

```
bool Blackmagic::Private::ThreadSafeQueue::Pop(T & OutValue)
```

AST · строки 23–33

```
25 Объявляет — const std::lock_guard<std::mutex> ScopeLock(QueueMutex);
26 Если (!List.empty())
28   Записывает в OutValue значение List.front()
29   Вызывает List.erase(List.begin())
30   Возвращает true
32 Возвращает false
```

<a id="sym-432980"></a>

## Blackmagic::Private::ThreadSafeQueue::Erase

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/ThreadSafeQueue.h, строка 35 · function

```
void Blackmagic::Private::ThreadSafeQueue::Erase(const T & InValue)
```

AST · строки 35–43

```
37 Объявляет — const std::lock_guard<std::mutex> ScopeLock(QueueMutex);
38 Объявляет — auto Found = std::find(List.begin(), List.end(), InValue);
39 Если (Found != List.end())
41   Вызывает List.erase(Found)
```

<a id="sym-432981"></a>

## Blackmagic::Private::ThreadSafeQueue::Size

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Private/ThreadSafeQueue.h, строка 45 · function

```
size_t Blackmagic::Private::ThreadSafeQueue::Size() const
```

AST · строки 45–49

```
47 Объявляет — const std::lock_guard<std::mutex> ScopeLock(QueueMutex);
48 Возвращает List.size()
```

<a id="sym-432982"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicCoreModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBlackmagicCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-432983"></a>

## FBlackmagicCoreModule::StartupModule

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicCoreModule.h, строка 15 · prototype

```
void FBlackmagicCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0433.md#sym-432517)

<a id="sym-432984"></a>

## FBlackmagicCoreModule::ShutdownModule

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicCoreModule.h, строка 16 · prototype

```
void FBlackmagicCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0433.md#sym-432518)

<a id="sym-432985"></a>

## FBlackmagicCoreModule::IsInitialized

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicCoreModule.h, строка 19 · function

```
bool FBlackmagicCoreModule::IsInitialized()
```

AST · строки 19–22

```
21 Возвращает bInitialized
```

<a id="sym-432986"></a>

## FBlackmagicCoreModule::CanUseBlackmagicCard

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicCoreModule.h, строка 25 · function

```
bool FBlackmagicCoreModule::CanUseBlackmagicCard()
```

AST · строки 25–28

```
27 Возвращает FApp::CanEverRender() || bCanForceBlackmagicUsage
```

<a id="sym-432987"></a>

## BlackmagicDesign::FUniqueIdentifier::FUniqueIdentifier

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 103 · prototype

```
BlackmagicDesign::FUniqueIdentifier::FUniqueIdentifier()
```

[Разбор связанной реализации](symbols-0433.md#sym-432691)

<a id="sym-432988"></a>

## BlackmagicDesign::FUniqueIdentifier::FUniqueIdentifier

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 104 · prototype

```
BlackmagicDesign::FUniqueIdentifier::FUniqueIdentifier(int32_t InIdentifier)
```

[Разбор связанной реализации](symbols-0433.md#sym-432692)

<a id="sym-432989"></a>

## BlackmagicDesign::FUniqueIdentifier::IsValid

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 105 · prototype

```
bool BlackmagicDesign::FUniqueIdentifier::IsValid() const
```

[Разбор связанной реализации](symbols-0433.md#sym-432693)

<a id="sym-432990"></a>

## BlackmagicDesign::FUniqueIdentifier::operator ==

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 106 · prototype

```
bool BlackmagicDesign::FUniqueIdentifier::operator ==(const FUniqueIdentifier & rhs) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432694)

<a id="sym-432991"></a>

## BlackmagicDesign::FTimecode::FTimecode

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 117 · prototype

```
BlackmagicDesign::FTimecode::FTimecode()
```

[Разбор связанной реализации](symbols-0433.md#sym-432695)

<a id="sym-432992"></a>

## BlackmagicDesign::FTimecode::operator ==

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 118 · prototype

```
bool BlackmagicDesign::FTimecode::operator ==(const FTimecode & Other) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432696)

<a id="sym-432993"></a>

## BlackmagicDesign::FFormatInfo::operator ==

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 159 · prototype

```
bool BlackmagicDesign::FFormatInfo::operator ==(FFormatInfo & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-432994"></a>

## BlackmagicDesign::FAudioFormat::operator ==

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 169 · prototype

```
bool BlackmagicDesign::FAudioFormat::operator ==(FAudioFormat & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-432995"></a>

## BlackmagicDesign::FChannelInfo::operator ==

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 178 · prototype

```
bool BlackmagicDesign::FChannelInfo::operator ==(FChannelInfo & Other) const
```

[Разбор связанной реализации](symbols-0433.md#sym-432697)

<a id="sym-432996"></a>

## BlackmagicDesign::FHDRMetaData::FHDRMetaData

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 185 · prototype

```
BlackmagicDesign::FHDRMetaData::FHDRMetaData()
```

[Разбор связанной реализации](symbols-0433.md#sym-432698)

<a id="sym-432997"></a>

## BlackmagicDesign::FInputChannelOptions::FInputChannelOptions

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 223 · prototype

```
BlackmagicDesign::FInputChannelOptions::FInputChannelOptions()
```

[Разбор связанной реализации](symbols-0433.md#sym-432699)

<a id="sym-432998"></a>

## BlackmagicDesign::FOutputChannelOptions::FOutputChannelOptions

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 244 · prototype

```
BlackmagicDesign::FOutputChannelOptions::FOutputChannelOptions()
```

[Разбор связанной реализации](symbols-0433.md#sym-432700)

<a id="sym-432999"></a>

## BlackmagicDesign::FOutputChannelOptions::IsInterlaced

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 246 · function

```
bool BlackmagicDesign::FOutputChannelOptions::IsInterlaced() const
```

Результат определяет оператор == для левого операнда FormatInfo.FieldDominance и правого операнда EFieldDominance::Interlaced.

AST · строки 246–249

```
248 Возвращает FormatInfo.FieldDominance == EFieldDominance::Interlaced
```

<a id="sym-433000"></a>

## BlackmagicDesign::IInputEventCallback::FFrameReceivedInfo::FFrameReceivedInfo

Plugins/Media/BlackmagicMedia/Source/BlackmagicCore/Public/BlackmagicLib.h, строка 285 · prototype

```
BlackmagicDesign::IInputEventCallback::FFrameReceivedInfo::FFrameReceivedInfo()
```

[Разбор связанной реализации](symbols-0433.md#sym-432702)

