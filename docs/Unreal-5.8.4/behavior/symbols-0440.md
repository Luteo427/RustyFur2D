# Записи 439001–440000

[По модулям](README.md) · [Предыдущий том](symbols-0439.md) · [Следующий том](symbols-0441.md)

<a id="sym-439001"></a>

## FElectraMP3Decoder::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 168 · prototype

```
void FElectraMP3Decoder::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0440.md#sym-439021)

<a id="sym-439002"></a>

## FElectraMP3Decoder::SetupChannelMap

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 170 · prototype

```
bool FElectraMP3Decoder::SetupChannelMap()
```

[Разбор связанной реализации](symbols-0440.md#sym-439028)

<a id="sym-439003"></a>

## FElectraCommonAudioMP3DecoderFactory::~FElectraCommonAudioMP3DecoderFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 199 · function

```
FElectraCommonAudioMP3DecoderFactory::~FElectraCommonAudioMP3DecoderFactory()
```

AST · строки 199–200

```
200 Пустое тело функции.
```

<a id="sym-439004"></a>

## FElectraCommonAudioMP3DecoderFactory::FElectraCommonAudioMP3DecoderFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 202 · function

```
FElectraCommonAudioMP3DecoderFactory::FElectraCommonAudioMP3DecoderFactory()
```

AST · строки 202–207

```
204 Ветка препроцессора — #if WITH_DR_LIBS_MP3 && defined(DR_LIBS_VERSION_NUMBER)
205   Записывает в LibVersion значение ANSI_TO_TCHAR(DR_LIBS_VERSION_NUMBER)
```

<a id="sym-439005"></a>

## FElectraCommonAudioMP3DecoderFactory::GetListOfFactories

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 209 · function

```
void FElectraCommonAudioMP3DecoderFactory::GetListOfFactories(TArray<TWeakPtr<IElectraCodecFactory,ESPMode::ThreadSafe>> & OutCodecFactories)
```

AST · строки 209–212

```
211 Вызывает OutCodecFactories.Add(AsShared())
```

<a id="sym-439006"></a>

## FElectraCommonAudioMP3DecoderFactory::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 214 · function

```
void FElectraCommonAudioMP3DecoderFactory::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление FElectraMP3Decoder::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает FElectraMP3Decoder::GetConfigurationOptions(OutOptions)
```

<a id="sym-439007"></a>

## FElectraCommonAudioMP3DecoderFactory::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 219 · function

```
int32 FElectraCommonAudioMP3DecoderFactory::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 219–230

```
221 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Audio || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FAudio>())
223   Возвращает 0
225 Если (!Permitted4CCs.Contains(InCodecFormat.RFC6381))
227   Возвращает 0
229 Возвращает 5
```

<a id="sym-439008"></a>

## FElectraCommonAudioMP3DecoderFactory::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 232 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FElectraCommonAudioMP3DecoderFactory::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 232–235

```
234 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FAudio>() ? MakeShared<FElectraMP3Decoder, ESPMode::ThreadSafe>(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-439009"></a>

## FElectraCommonAudioMP3DecoderFactory::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 238 · function

```
const IProviderInformation & FElectraCommonAudioMP3DecoderFactory::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 238–239

```
239 Возвращает *this
```

<a id="sym-439010"></a>

## FElectraCommonAudioMP3DecoderFactory::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 240 · function

```
FString FElectraCommonAudioMP3DecoderFactory::GetName() const
```

AST · строки 240–241

```
241 Возвращает FString(TEXT("dr_libs"))
```

<a id="sym-439011"></a>

## FElectraCommonAudioMP3DecoderFactory::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 242 · function

```
FString FElectraCommonAudioMP3DecoderFactory::GetVersion() const
```

AST · строки 242–243

```
243 Возвращает LibVersion
```

<a id="sym-439012"></a>

## FElectraCommonAudioMP3DecoderFactory::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 244 · function

```
FString FElectraCommonAudioMP3DecoderFactory::GetImplementation() const
```

AST · строки 244–245

```
245 Возвращает (FString())
```

<a id="sym-439013"></a>

## FElectraCommonAudioMP3DecoderFactory::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 246 · function

```
FString FElectraCommonAudioMP3DecoderFactory::GetVendor() const
```

AST · строки 246–247

```
247 Возвращает (FString())
```

<a id="sym-439014"></a>

## FElectraMediaMP3Decoder::Startup

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 260 · function

```
void FElectraMediaMP3Decoder::Startup()
```

AST · строки 260–272

```
262 Ветка препроцессора — #if WITH_DR_LIBS_MP3
264   Вызывает FModuleManager::Get().LoadModule(TEXT("ElectraCodecFactory"))
267   Вызывает check(!FElectraCommonAudioMP3DecoderFactory::Self.IsValid())
268   Записывает в FElectraCommonAudioMP3DecoderFactory::Self значение MakeShared<FElectraCommonAudioMP3DecoderFactory, ESPMode::ThreadSafe>()
270   Вызывает IModularFeatures::Get().RegisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FElectraCommonAudioMP3DecoderFactory::Self.Get())
```

<a id="sym-439015"></a>

## FElectraMediaMP3Decoder::Shutdown

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 274 · function

```
void FElectraMediaMP3Decoder::Shutdown()
```

AST · строки 274–280

```
276 Ветка препроцессора — #if WITH_DR_LIBS_MP3
277   Вызывает IModularFeatures::Get().UnregisterModularFeature(IElectraCodecFactoryModule::GetModularFeatureName(), FElectraCommonAudioMP3DecoderFactory::Self.Get())
278   Вызывает FElectraCommonAudioMP3DecoderFactory::Self.Reset()
```

<a id="sym-439016"></a>

## FElectraMediaMP3Decoder::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 282 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FElectraMediaMP3Decoder::CreateFactory()
```

AST · строки 282–285

```
284 Возвращает MakeShared<FElectraCommonAudioMP3DecoderFactory, ESPMode::ThreadSafe>()
284 Операция — ;
```

<a id="sym-439017"></a>

## FElectraMP3Decoder::FElectraMP3Decoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 291 · function

```
FElectraMP3Decoder::FElectraMP3Decoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 291–293

```
292 Пустое тело функции.
```

<a id="sym-439018"></a>

## FElectraMP3Decoder::~FElectraMP3Decoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 296 · function

```
FElectraMP3Decoder::~FElectraMP3Decoder()
```

AST · строки 296–302

```
299 Вызывает check(LastError.Code == ERRCODE_MP3DEC_INTERNAL_ALREADY_CLOSED)
301 Вызывает Close()
```

<a id="sym-439019"></a>

## FElectraMP3Decoder::ParseMpegAudioHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 304 · function

```
bool FElectraMP3Decoder::ParseMpegAudioHeader(FMpegAudioConfig & OutConfig,const void * InData,int64 InDataSize)
```

AST · строки 304–320

```
306 Если (InDataSize >= 4)
308   Объявляет — const uint8* Data = reinterpret_cast<const uint8*>(InData);
309   Объявляет — const uint32 HeaderValue = (static_cast<uint32>(Data[0]) << 24) | (static_cast<uint32>(Data[1]) << 16) | (static_cast<uint32>(Data[2]) << 8) | static_cast<uint32>(Data[3]);
310   Если (ElectraDecodersUtil::MPEG::UtilsMPEG123::HasValidSync(HeaderValue))
312     Записывает в OutConfig.SampleRate значение ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRate(HeaderValue)
313     Записывает в OutConfig.NumberOfChannels значение ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelCount(HeaderValue)
314     Записывает в OutConfig.Bitrate значение ElectraDecodersUtil::MPEG::UtilsMPEG123::GetBitrate(HeaderValue)
315     Записывает в OutConfig.SamplesPerFrame значение ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplesPerFrame(HeaderValue)
316     Возвращает true
319 Возвращает false
```

<a id="sym-439020"></a>

## FElectraMP3Decoder::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 324 · function

```
bool FElectraMP3Decoder::InternalDecoderCreate()
```

AST · строки 324–335

```
326 Ветка препроцессора — #if WITH_DR_LIBS_MP3
327   Если (!DecoderHandle)
329     Записывает в DecoderHandle значение new FMP3Decoder
331   Возвращает true
332   Ветка препроцессора — #else
333     Возвращает false
```

<a id="sym-439021"></a>

## FElectraMP3Decoder::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 337 · function

```
void FElectraMP3Decoder::InternalDecoderDestroy()
```

AST · строки 337–346

```
339 Ветка препроцессора — #if WITH_DR_LIBS_MP3
340   Если (DecoderHandle)
342     Операция — delete DecoderHandle
343     Записывает в DecoderHandle значение nullptr
```

<a id="sym-439022"></a>

## FElectraMP3Decoder::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 349 · function

```
void FElectraMP3Decoder::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 349–352

```
351 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-439023"></a>

## FElectraMP3Decoder::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 354 · function

```
IElectraDecoder::FError FElectraMP3Decoder::GetError() const
```

AST · строки 354–357

```
356 Возвращает LastError
```

<a id="sym-439024"></a>

## FElectraMP3Decoder::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 359 · function

```
bool FElectraMP3Decoder::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 359–365

```
361 Записывает в LastError.Code значение Code
362 Записывает в LastError.SdkCode значение ApiReturnValue
363 Записывает в LastError.Message значение MoveTemp(Message)
364 Возвращает false
```

<a id="sym-439025"></a>

## FElectraMP3Decoder::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 367 · function

```
void FElectraMP3Decoder::Close()
```

AST · строки 367–372

```
369 Вызывает ResetToCleanStart()
371 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_MP3DEC_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-439026"></a>

## FElectraMP3Decoder::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 374 · function

```
IElectraDecoder::ECSDCompatibility FElectraMP3Decoder::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 374–383

```
377 Если (!bHaveParsedMpegHeader)
379   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
382 Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
```

<a id="sym-439027"></a>

## FElectraMP3Decoder::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 385 · function

```
bool FElectraMP3Decoder::ResetToCleanStart()
```

AST · строки 385–395

```
387 Записывает в bFlushPending значение false
388 Вызывает CurrentOutput.Reset()
390 Записывает в bHaveParsedMpegHeader значение false
391 Вызывает MpegConfig.Reset()
392 Вызывает OutputChannelMap.Empty()
393 Вызывает InternalDecoderDestroy()
394 Возвращает true
```

<a id="sym-439028"></a>

## FElectraMP3Decoder::SetupChannelMap

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 397 · function

```
bool FElectraMP3Decoder::SetupChannelMap()
```

AST · строки 397–421

```
399 Если (OutputChannelMap.Num())
401   Возвращает true
404 Вызывает OutputChannelMap.Empty()
405 Вызывает OutputChannelMap.Init(IElectraDecoderAudioOutput::EChannelPosition::Disabled, MpegConfig.NumberOfChannels)
406 Если (MpegConfig.NumberOfChannels == 1)
408   Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::C
410 Иначе
410   Если (MpegConfig.NumberOfChannels == 2)
412     Записывает в OutputChannelMap[0] значение IElectraDecoderAudioOutput::EChannelPosition::L
413     Записывает в OutputChannelMap[1] значение IElectraDecoderAudioOutput::EChannelPosition::R
415   Иначе
418     Возвращает false
420 Возвращает true
```

<a id="sym-439029"></a>

## FElectraMP3Decoder::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 426 · function

```
IElectraDecoder::EDecoderError FElectraMP3Decoder::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 426–514

```
429 Если (LastError.IsSet())
431   Возвращает IElectraDecoder::EDecoderError::Error
435 Если (bFlushPending)
437   Возвращает IElectraDecoder::EDecoderError::EndOfData
442 Если (CurrentOutput.IsValid())
444   Возвращает IElectraDecoder::EDecoderError::NoBuffer
447 Ветка препроцессора — #if WITH_DR_LIBS_MP3
449   Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
452     Если (!bHaveParsedMpegHeader)
454       Если (!ParseMpegAudioHeader(MpegConfig, InInputAccessUnit.Data, InInputAccessUnit.DataSize))
456         Возвращает IElectraDecoder::EDecoderError::Error
458       Записывает в bHaveParsedMpegHeader значение true
461     Если (!SetupChannelMap())
464       Возвращает IElectraDecoder::EDecoderError::Error
467     Если (!DecoderHandle && !InternalDecoderCreate())
469       Возвращает IElectraDecoder::EDecoderError::Error
472     Объявляет — TSharedPtr<FElectraAudioDecoderOutputMP3_Common, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraAudioDecoderOutputMP3_Common>();
473     Записывает в NewOutput->PTS значение InInputAccessUnit.PTS
474     Записывает в NewOutput->UserValue значение InInputAccessUnit.UserValue
475     Объявляет — int32 AllocSize = sizeof(float) * MpegConfig.SamplesPerFrame * MpegConfig.NumberOfChannels;
476     Записывает в NewOutput->Buffer значение (float*)FMemory::Malloc(AllocSize)
477     Записывает в NewOutput->NumChannels значение MpegConfig.NumberOfChannels
478     Записывает в NewOutput->SampleRate значение MpegConfig.SampleRate
479     Объявляет — FMP3Decoder::FFrameInfo fi;
480     Объявляет — int Result = DecoderHandle->Decode(&fi, NewOutput->Buffer, AllocSize, (const unsigned char*) InInputAccessUnit.Data, (int) InInputAccessUnit.DataSize);
481     Если (Result < 0)
483       Вызывает PostError(Result, TEXT("FElectraMP3Decoder decoding failed"), ERRCODE_MP3DEC_INTERNAL_FAILED_TO_DECODE_INPUT)
484       Возвращает IElectraDecoder::EDecoderError::Error
486     Если (NewOutput->NumChannels != fi.NumChannels)
488       Вызывает PostError(0, TEXT("Mismatching number of decoded channels during decode sequence!"), ERRCODE_MP3DEC_INTERNAL_FAILED_TO_DECODE_INPUT)
489       Возвращает IElectraDecoder::EDecoderError::Error
491     Если (NewOutput->SampleRate != fi.SampleRate)
493       Вызывает PostError(0, TEXT("Mismatching sample rate during decode sequence!"), ERRCODE_MP3DEC_INTERNAL_FAILED_TO_DECODE_INPUT)
494       Возвращает IElectraDecoder::EDecoderError::Error
496     Если (Result > 0 && Result != MpegConfig.SamplesPerFrame)
498       Вызывает PostError(0, TEXT("Mismatching samples per frame count during decode sequence!"), ERRCODE_MP3DEC_INTERNAL_FAILED_TO_DECODE_INPUT)
499       Возвращает IElectraDecoder::EDecoderError::Error
501     Если ((int32) InInputAccessUnit.DataSize != fi.NumFrameBytes)
503       Вызывает PostError(Result, TEXT("FElectraMP3Decoder did not consume the entire input"), ERRCODE_MP3DEC_INTERNAL_FAILED_TO_DECODE_INPUT)
504       Возвращает IElectraDecoder::EDecoderError::Error
506     Записывает в NewOutput->NumFrames значение Result
507     Записывает в NewOutput->ChannelPositions значение OutputChannelMap
508     Записывает в CurrentOutput значение MoveTemp(NewOutput)
510   Возвращает IElectraDecoder::EDecoderError::None
511   Ветка препроцессора — #else
512     Возвращает IElectraDecoder::EDecoderError::Error
```

<a id="sym-439030"></a>

## FElectraMP3Decoder::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 516 · function

```
IElectraDecoder::EDecoderError FElectraMP3Decoder::SendEndOfData()
```

AST · строки 516–530

```
519 Если (LastError.IsSet())
521   Возвращает IElectraDecoder::EDecoderError::Error
524 Если (bFlushPending)
526   Возвращает IElectraDecoder::EDecoderError::EndOfData
528 Записывает в bFlushPending значение true
529 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439031"></a>

## FElectraMP3Decoder::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 532 · function

```
IElectraDecoder::EDecoderError FElectraMP3Decoder::Flush()
```

AST · строки 532–541

```
535 Если (LastError.IsSet())
537   Возвращает IElectraDecoder::EDecoderError::Error
539 Вызывает ResetToCleanStart()
540 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439032"></a>

## FElectraMP3Decoder::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 543 · function

```
IElectraDecoder::EOutputStatus FElectraMP3Decoder::HaveOutput()
```

AST · строки 543–562

```
546 Если (LastError.IsSet())
548   Возвращает IElectraDecoder::EOutputStatus::Error
551 Если (CurrentOutput.IsValid())
553   Возвращает IElectraDecoder::EOutputStatus::Available
556 Если (bFlushPending)
558   Записывает в bFlushPending значение false
559   Возвращает IElectraDecoder::EOutputStatus::EndOfData
561 Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-439033"></a>

## FElectraMP3Decoder::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.cpp, строка 564 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraMP3Decoder::GetOutput()
```

AST · строки 564–569

```
566 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
567 Вызывает CurrentOutput.Reset()
568 Возвращает Out
```

<a id="sym-439034"></a>

## FElectraMediaMP3Decoder::Startup

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.h, строка 11 · prototype

```
void FElectraMediaMP3Decoder::Startup()
```

[Разбор связанной реализации](symbols-0440.md#sym-439014)

<a id="sym-439035"></a>

## FElectraMediaMP3Decoder::Shutdown

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.h, строка 12 · prototype

```
void FElectraMediaMP3Decoder::Shutdown()
```

[Разбор связанной реализации](symbols-0440.md#sym-439015)

<a id="sym-439036"></a>

## FElectraMediaMP3Decoder::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/ElectraMediaMP3Decoder.h, строка 13 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FElectraMediaMP3Decoder::CreateFactory()
```

[Разбор связанной реализации](symbols-0440.md#sym-439016)

<a id="sym-439037"></a>

## FElectraDecodersPlatformResourcesLinux::CreatePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/LinuxElectraDecodersPlatformResources.cpp, строка 30 · function

```
FElectraDecodersPlatformResourcesLinux::IDecoderPlatformResource * FElectraDecodersPlatformResourcesLinux::CreatePlatformVideoResource(void * InOwnerHandle,const TMap<FString,FVariant> InOptions)
```

AST · строки 30–37

```
32 Объявляет — IDecoderPlatformResource* pr = new IDecoderPlatformResource;
33 Записывает в pr->MaxWidth значение Align((uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InOptions, TEXT("max_width"), 1920), 16)
34 Записывает в pr->MaxHeight значение Align((uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InOptions, TEXT("max_height"), 1080), 16)
35 Записывает в pr->MaxOutputBuffers значение (uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InOptions, TEXT("max_output_buffers"), 5)
36 Возвращает pr
```

<a id="sym-439038"></a>

## FElectraDecodersPlatformResourcesLinux::ReleasePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/LinuxElectraDecodersPlatformResources.cpp, строка 39 · function

```
void FElectraDecodersPlatformResourcesLinux::ReleasePlatformVideoResource(void * InOwnerHandle,FElectraDecodersPlatformResourcesLinux::IDecoderPlatformResource * InHandleToRelease)
```

AST · строки 39–45

```
41 Если (InHandleToRelease)
43   Операция — delete InHandleToRelease
```

<a id="sym-439039"></a>

## LibavcodecConversion::ConvertDecodedImageToNV12

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/LinuxElectraDecodersPlatformResources.cpp, строка 51 · function

```
bool LibavcodecConversion::ConvertDecodedImageToNV12(TArray64<uint8> & OutNV12Buffer,FIntPoint OutBufDim,int32 NumBits,ILibavDecoderDecodedImage * InImage)
```

AST · строки 51–252

```
53 Если (!InImage || !OutNV12Buffer.GetData())
55   Возвращает false
57 Объявляет — const ILibavDecoderVideoCommon::FOutputInfo& ImageInfo = InImage->GetOutputInfo();
58 Если (ImageInfo.NumPlanes == 2 && ImageInfo.Planes[0].Content == ILibavDecoderVideoCommon::FPlaneInfo::EContent::Luma && ImageInfo.Planes[1].Content == ILibavDecoderVideoCommon::FPlaneInfo::EContent::ChromaUV)
62   Если (ImageInfo.Planes[0].BytesPerPixel == 1)
64     Объявляет — const int32 w = ImageInfo.Planes[0].Width;
65     Объявляет — const int32 h = ImageInfo.Planes[0].Height;
66     Объявляет — const int32 aw = ((w + 1) / 2) * 2;
67     Объявляет — const int32 ah = ((h + 1) / 2) * 2;
68     Объявляет — uint8* DstY = OutNV12Buffer.GetData();
69     Объявляет — uint8* DstUV = DstY + aw * ah;
70     Объявляет — const uint8* SrcY = (const uint8*)ImageInfo.Planes[0].Address;
71     Объявляет — const uint8* SrcUV = (const uint8*)ImageInfo.Planes[1].Address;
73     Вызывает check(OutBufDim.X == aw && OutBufDim.Y == ah)
74     Если (!SrcY || !SrcUV || OutBufDim.X != aw || OutBufDim.Y != ah)
76       Возвращает false
78     Если ((w & 1) == 0)
80       Вызывает FMemory::Memcpy(DstY, SrcY, w*h)
81       Вызывает FMemory::Memcpy(DstUV, SrcUV, w*h/2)
83     Иначе
85       Цикл — for(int32 y=0; y<h; ++y)
87         Вызывает FMemory::Memcpy(DstY, SrcY, w)
88         Обновляет DstY операцией += с aw
89         Обновляет SrcY операцией += с w
91       Цикл — for(int32 y=0; y<h/2; ++y)
93         Вызывает FMemory::Memcpy(DstUV, SrcUV, w)
94         Обновляет DstUV операцией += с aw
95         Обновляет SrcUV операцией += с w
99   Иначе
99     Если (ImageInfo.Planes[0].BytesPerPixel == 2)
101       Объявляет — const int32 w = ImageInfo.Planes[0].Width;
102       Объявляет — const int32 h = ImageInfo.Planes[0].Height;
103       Объявляет — const int32 aw = ((w + 1) / 2) * 2;
104       Объявляет — const int32 ah = ((h + 1) / 2) * 2;
105       Объявляет — uint16* DstY = (uint16*)OutNV12Buffer.GetData();
106       Объявляет — uint16* DstUV = DstY + aw * ah;
107       Объявляет — const uint16* SrcY = (const uint16*)ImageInfo.Planes[0].Address;
108       Объявляет — const uint16* SrcUV = (const uint16*)ImageInfo.Planes[1].Address;
110       Вызывает check(OutBufDim.X == aw && OutBufDim.Y == ah)
111       Если (!SrcY || !SrcUV || OutBufDim.X != aw || OutBufDim.Y != ah)
113         Возвращает false
115       Ветка препроцессора — #if 0
117         Если ((w & 1) == 0)
119           Вызывает FMemory::Memcpy(DstY, SrcY, w*h*2)
120           Вызывает FMemory::Memcpy(DstUV, SrcUV, w*h)
122         Иначе
124           Цикл — for(int32 y=0; y<h; ++y)
126             Вызывает FMemory::Memcpy(DstY, SrcY, w*2)
127             Обновляет DstY операцией += с aw
128             Обновляет SrcY операцией += с w
130           Цикл — for(int32 y=0; y<h/2; ++y)
132             Вызывает FMemory::Memcpy(DstUV, SrcUV, w*2)
133             Обновляет DstUV операцией += с aw
134             Обновляет SrcUV операцией += с w
137         Ветка препроцессора — #else
139           Объявляет — uint8* Dst8Y = OutNV12Buffer.GetData();
140           Объявляет — uint8* Dst8UV = Dst8Y + aw * ah;
141           Цикл — for(int32 y=0; y<h; ++y)
143             Цикл — for(int32 x=0; x<w; ++x)
145               Записывает в Dst8Y[x] значение (*SrcY++) >> 8
147             Обновляет Dst8Y операцией += с aw
149           Цикл — for(int32 y=0; y<h/2; ++y)
151             Цикл — for(int32 u=0; u<w/2; ++u)
153               Записывает в Dst8UV[u*2+0] значение (*SrcUV++) >> 8
154               Записывает в Dst8UV[u*2+1] значение (*SrcUV++) >> 8
156             Обновляет Dst8UV операцией += с aw
161 Иначе
161   Если (ImageInfo.NumPlanes == 3 && ImageInfo.Planes[0].Content == ILibavDecoderVideoCommon::FPlaneInfo::EContent::Luma && ImageInfo.Planes[1].Content == ILibavDecoderVideoCommon::FPlaneInfo::EContent::ChromaU && ImageInfo.Planes[2].Content == ILibavDecoderVideoCommon::FPlaneInfo::EContent::ChromaV)
166     Если (ImageInfo.Planes[0].BytesPerPixel == 1)
168       Объявляет — const int32 w = ImageInfo.Planes[0].Width;
169       Объявляет — const int32 h = ImageInfo.Planes[0].Height;
170       Объявляет — const int32 aw = ((w + 1) / 2) * 2;
171       Объявляет — const int32 ah = ((h + 1) / 2) * 2;
172       Объявляет — uint8* DstY = OutNV12Buffer.GetData();
173       Объявляет — uint8* DstUV = DstY + aw * ah;
174       Объявляет — const uint8* SrcY = (const uint8*)ImageInfo.Planes[0].Address;
175       Объявляет — const uint8* SrcU = (const uint8*)ImageInfo.Planes[1].Address;
176       Объявляет — const uint8* SrcV = (const uint8*)ImageInfo.Planes[2].Address;
178       Вызывает check(OutBufDim.X == aw && OutBufDim.Y == ah)
179       Если (!SrcY || !SrcU || !SrcV || OutBufDim.X != aw || OutBufDim.Y != ah)
181         Возвращает false
183       Если ((w & 1) == 0)
185         Вызывает FMemory::Memcpy(DstY, SrcY, w*h)
186         Цикл — for(int32 i=0, iMax=w*h/4; i<iMax; ++i)
188           Записывает в *DstUV++ значение *SrcU++
189           Записывает в *DstUV++ значение *SrcV++
192       Иначе
194         Цикл — for(int32 y=0; y<h; ++y)
196           Вызывает FMemory::Memcpy(DstY, SrcY, w)
197           Обновляет DstY операцией += с aw
198           Обновляет SrcY операцией += с w
200         Объявляет — int32 padUV = (aw - w) * 2;
201         Цикл — for(int32 v=0; v<h/2; ++v)
203           Цикл — for(int32 u=0; u<w/2; ++u)
205             Записывает в *DstUV++ значение *SrcU++
206             Записывает в *DstUV++ значение *SrcV++
208           Обновляет DstUV операцией += с padUV
212     Иначе
212       Если (ImageInfo.Planes[0].BytesPerPixel == 2)
214         Объявляет — const int32 w = ImageInfo.Planes[0].Width;
215         Объявляет — const int32 h = ImageInfo.Planes[0].Height;
216         Объявляет — const int32 aw = ((w + 1) / 2) * 2;
217         Объявляет — const int32 ah = ((h + 1) / 2) * 2;
219         Объявляет — uint8* DstY = OutNV12Buffer.GetData();
220         Объявляет — uint8* DstUV = DstY + aw * ah;
221         Объявляет — const uint16* SrcY = (const uint16*)ImageInfo.Planes[0].Address;
222         Объявляет — const uint16* SrcU = (const uint16*)ImageInfo.Planes[1].Address;
223         Объявляет — const uint16* SrcV = (const uint16*)ImageInfo.Planes[2].Address;
225         Вызывает check(OutBufDim.X == aw && OutBufDim.Y == ah)
226         Если (!SrcY || !SrcU || !SrcV || OutBufDim.X != aw || OutBufDim.Y != ah)
228           Возвращает false
230         Цикл — for(int32 y=0; y<h; ++y)
232           Цикл — for(int32 x=0; x<w; ++x)
234             Записывает в DstY[x] значение SrcY[x] >> 2
236           Обновляет DstY операцией += с aw
237           Обновляет SrcY операцией += с w
239         Объявляет — int32 padUV = (aw - w) * 2;
240         Цикл — for(int32 v=0; v<h/2; ++v)
242           Цикл — for(int32 u=0; u<w/2; ++u)
244             Записывает в *DstUV++ значение (*SrcU++) >> 2
245             Записывает в *DstUV++ значение (*SrcV++) >> 2
247           Обновляет DstUV операцией += с padUV
251 Возвращает true
```

<a id="sym-439040"></a>

## FElectraDecodersPlatformResourcesLinux::SetupOutputTextureSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/LinuxElectraDecodersPlatformResources.cpp, строка 259 · function

```
bool FElectraDecodersPlatformResourcesLinux::SetupOutputTextureSample(FString & OutErrorMessage,TSharedPtr<FElectraTextureSample,ESPMode::ThreadSafe> InOutTextureSampleToSetup,TSharedPtr<IElectraDecoderVideoOutput,ESPMode::ThreadSafe> InDecoderOutput,TSharedPtr<Electra::FParamDict,ESPMode::ThreadSafe> InOutBufferPropertes,FElectraDecodersPlatformResourcesLinux::IDecoderPlatformResource * InPlatformResource)
```

AST · строки 259–373

```
261 Если (!InOutTextureSampleToSetup.IsValid() || !InDecoderOutput.IsValid() || !InOutBufferPropertes.IsValid() || !InPlatformResource)
263   Записывает в OutErrorMessage значение TEXT("Bad parameter")
264   Возвращает false
267 Объявляет — TMap<FString, FVariant> ExtraValues;
268 Вызывает InDecoderOutput->GetExtraValues(ExtraValues)
270 Объявляет — FElectraVideoDecoderOutputCropValues Crop = InDecoderOutput->GetCropValues();
271 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Width, Electra::FVariantValue((int64)InDecoderOutput->GetWidth()))
272 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Height, Electra::FVariantValue((int64)InDecoderOutput->GetHeight()))
273 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::CropLeft, Electra::FVariantValue((int64)Crop.Left))
274 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::CropRight, Electra::FVariantValue((int64)Crop.Right))
275 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::CropTop, Electra::FVariantValue((int64)Crop.Top))
276 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::CropBottom, Electra::FVariantValue((int64)Crop.Bottom))
277 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::AspectRatio, Electra::FVariantValue((double)InDecoderOutput->GetAspectRatioW() / (double)InDecoderOutput->GetAspectRatioH()))
278 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::AspectW, Electra::FVariantValue((int64)InDecoderOutput->GetAspectRatioW()))
279 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::AspectH, Electra::FVariantValue((int64)InDecoderOutput->GetAspectRatioH()))
280 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::FPSNumerator, Electra::FVariantValue((int64)InDecoderOutput->GetFrameRateNumerator()))
281 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::FPSDenominator, Electra::FVariantValue((int64)InDecoderOutput->GetFrameRateDenominator()))
282 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::PixelDataScale, Electra::FVariantValue((double)ElectraDecodersUtil::GetVariantValueSafeDouble(ExtraValues, TEXT("pix_datascale"), 1.0)))
284 Объявляет — ILibavDecoderDecodedImage* DecodedImage = reinterpret_cast<ILibavDecoderDecodedImage*>(InDecoderOutput->GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType::LibavDecoderDecodedImage));
285 Объявляет — IElectraDecoderVideoOutputImageBuffers* ImageBuffers = !DecodedImage ? reinterpret_cast<IElectraDecoderVideoOutputImageBuffers*>(InDecoderOutput->GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType::ImageBuffers)) : nullptr;
286 Если (DecodedImage || ImageBuffers)
288   Если (DecodedImage)
290     Ветка препроцессора — #if WITH_LIBAV
292       Объявляет — int32 NumBits = 8;
293       Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::BitsPerComponent, Electra::FVariantValue((int64) NumBits))
294       Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::PixelFormat, Electra::FVariantValue((int64)((NumBits <= 8) ? EPixelFormat::PF_NV12 : EPixelFormat::PF_P010)))
295       Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Pitch, Electra::FVariantValue((int64)InDecoderOutput->GetDecodedWidth() * ((NumBits <= 8) ? 1 : 2)))
297       Объявляет — const ILibavDecoderVideoCommon::FOutputInfo& DecodedImageInfo = DecodedImage->GetOutputInfo();
298       Объявляет — FIntPoint ImageDim(DecodedImageInfo.Planes[0].Width, DecodedImageInfo.Planes[0].Height);
299       Объявляет — FIntPoint AlignedDim(ImageDim);
301       Вызывает InOutTextureSampleToSetup->InitializeCommon(*InOutBufferPropertes)
304       Записывает в AlignedDim.X значение ((AlignedDim.X + 1) / 2) * 2
305       Записывает в AlignedDim.Y значение ((AlignedDim.Y + 1) / 2) * 2
307       Записывает в AlignedDim.Y значение AlignedDim.Y * 3 / 2
309       Вызывает InOutTextureSampleToSetup->SetDim(AlignedDim)
311       Записывает в InOutTextureSampleToSetup->Stride значение AlignedDim.X
314       Записывает в InOutTextureSampleToSetup->Buffer значение MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>()
315       Объявляет — int32 AllocSize = AlignedDim.X * AlignedDim.Y * (NumBits > 8 ? 2 : 1);
316       Вызывает InOutTextureSampleToSetup->Buffer->SetNum(AllocSize)
318       Вызывает LibavcodecConversion::ConvertDecodedImageToNV12(*InOutTextureSampleToSetup->Buffer, ImageDim, NumBits, DecodedImage)
321       Если (!InOutTextureSampleToSetup->FinishInitialization())
323         Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSampleFromBuffer(): Unsupported pixel format encoding"))
324         Возвращает false
326       Возвращает true
329   Иначе
329     Если (ImageBuffers && ImageBuffers->GetNumberOfBuffers() == 1)
332       Если ((ImageBuffers->GetBufferFormatByIndex(0) == EPixelFormat::PF_NV12 || ImageBuffers->GetBufferFormatByIndex(0) == EPixelFormat::PF_P010) && ImageBuffers->GetBufferEncodingByIndex(0) == EElectraTextureSamplePixelEncoding::Native)
336         Объявляет — int32 NumBits = InDecoderOutput->GetNumberOfBits();
337         Объявляет — int32 Pitch = ImageBuffers->GetBufferPitchByIndex(0);
338         Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::BitsPerComponent, Electra::FVariantValue((int64) NumBits))
339         Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::PixelFormat, Electra::FVariantValue((int64)((NumBits <= 8) ? EPixelFormat::PF_NV12 : EPixelFormat::PF_P010)))
340         Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Pitch, Electra::FVariantValue((int64)Pitch))
341         Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::PixelEncoding, Electra::FVariantValue((int64)EElectraTextureSamplePixelEncoding::Native))
343         Объявляет — FIntPoint AlignedDim((int32) InDecoderOutput->GetWidth(), (int32) InDecoderOutput->GetHeight());
345         Вызывает InOutTextureSampleToSetup->InitializeCommon(*InOutBufferPropertes)
348         Записывает в AlignedDim.X значение ((AlignedDim.X + 1) / 2) * 2
349         Записывает в AlignedDim.Y значение ((AlignedDim.Y + 1) / 2) * 2
351         Записывает в AlignedDim.Y значение AlignedDim.Y * 3 / 2
353         Вызывает InOutTextureSampleToSetup->SetDim(AlignedDim)
356         Записывает в InOutTextureSampleToSetup->Buffer значение ImageBuffers->GetBufferDataByIndex(0)
359         Записывает в InOutTextureSampleToSetup->Stride значение Pitch
362         Если (!InOutTextureSampleToSetup->FinishInitialization())
364           Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSampleFromBuffer(): Unsupported pixel format encoding"))
365           Возвращает false
367         Возвращает true
371 Записывает в OutErrorMessage значение TEXT("Unhandled decoder output format")
372 Возвращает false
```

<a id="sym-439041"></a>

## FPlatformElectraDecodersLinux::Startup

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/LinuxPlatformElectraDecoders.cpp, строка 20 · function

```
void FPlatformElectraDecodersLinux::Startup()
```

Передаёт управление ILibavDecoder::Startup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает ILibavDecoder::Startup()
```

<a id="sym-439042"></a>

## FPlatformElectraDecodersLinux::Shutdown

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/LinuxPlatformElectraDecoders.cpp, строка 25 · function

```
void FPlatformElectraDecodersLinux::Shutdown()
```

AST · строки 25–29

```
27 Вызывает PlatformElectraDecodersLinux::Factories.Empty()
28 Вызывает ILibavDecoder::Shutdown()
```

<a id="sym-439043"></a>

## FPlatformElectraDecodersLinux::RegisterWithCodecFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/LinuxPlatformElectraDecoders.cpp, строка 31 · function

```
void FPlatformElectraDecodersLinux::RegisterWithCodecFactory(IElectraCodecRegistry * InCodecFactoryToRegisterWith)
```

AST · строки 31–57

```
33 Вызывает check(InCodecFactoryToRegisterWith)
34 Если (InCodecFactoryToRegisterWith)
36   Объявляет — auto RegisterFactory = [&](TSharedPtr<IElectraCodecFactory, ESPMode::ThreadSafe> InFactory) -> void { if (InFactory.IsValid()) { PlatformElectraDecodersLinux::Factories.Emplace(InFactory); InCodecFactoryToRegisterWith->AddCodecFactory(InFactory); } };
45   Если (ILibavDecoder::IsLibAvAvailable())
48     Вызывает RegisterFactory(FH264VideoDecoderLinux::CreateFactory())
50     Вызывает RegisterFactory(FH265VideoDecoderLinux::CreateFactory())
52     Вызывает RegisterFactory(FVPxVideoDecoderLinux::CreateFactory())
54     Вызывает RegisterFactory(FAACAudioDecoderLinux::CreateFactory())
```

<a id="sym-439044"></a>

## FPlatformElectraDecodersLinux::RegisterWithCodecFactory::__anon90716b550102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/LinuxPlatformElectraDecoders.cpp, строка 37 · function

```
void FPlatformElectraDecodersLinux::RegisterWithCodecFactory::__anon90716b550102(TSharedPtr<IElectraCodecFactory, ESPMode::ThreadSafe> InFactory)
```

Лямбда AST · строки 37–43

```
36 Захват лямбды — [&]
38 Если (InFactory.IsValid())
40   Вызывает PlatformElectraDecodersLinux::Factories.Emplace(InFactory)
41   Вызывает InCodecFactoryToRegisterWith->AddCodecFactory(InFactory)
```

<a id="sym-439045"></a>

## FPlatformElectraDecodersLinux::Startup

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/LinuxPlatformElectraDecoders.h, строка 14 · prototype

```
void FPlatformElectraDecodersLinux::Startup()
```

[Разбор связанной реализации](symbols-0440.md#sym-439041)

<a id="sym-439046"></a>

## FPlatformElectraDecodersLinux::Shutdown

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/LinuxPlatformElectraDecoders.h, строка 15 · prototype

```
void FPlatformElectraDecodersLinux::Shutdown()
```

[Разбор связанной реализации](symbols-0440.md#sym-439042)

<a id="sym-439047"></a>

## FPlatformElectraDecodersLinux::RegisterWithCodecFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/LinuxPlatformElectraDecoders.h, строка 16 · prototype

```
void FPlatformElectraDecodersLinux::RegisterWithCodecFactory(IElectraCodecRegistry * InCodecFactoryToRegisterWith)
```

[Разбор связанной реализации](symbols-0440.md#sym-439043)

<a id="sym-439048"></a>

## FAACAudioDecoderFactoryLinux::~FAACAudioDecoderFactoryLinux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AAC_AudioDecoder_Linux.cpp, строка 18 · function

```
FAACAudioDecoderFactoryLinux::~FAACAudioDecoderFactoryLinux()
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-439049"></a>

## FAACAudioDecoderFactoryLinux::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AAC_AudioDecoder_Linux.cpp, строка 21 · function

```
void FAACAudioDecoderFactoryLinux::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление IElectraAudioDecoderAAC_Linux::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает IElectraAudioDecoderAAC_Linux::GetConfigurationOptions(OutOptions)
```

<a id="sym-439050"></a>

## FAACAudioDecoderFactoryLinux::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AAC_AudioDecoder_Linux.cpp, строка 26 · function

```
int32 FAACAudioDecoderFactoryLinux::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST с фрагментами · строки 26–63

```
29 Если (!ILibavDecoderAAC::IsAvailable())
31   Возвращает 0
33 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Audio || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FAudio>())
35   Возвращает 0
37 Если (InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('m','p','4','a'))
39   Возвращает 0
42 Объявляет — const Electra::FCodecTypeFormat::FAudio& ai = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FAudio>();
43 Если (ai.ObjectType.IsType<Electra::FCodecTypeFormat::FAudio::FMPEGObjectType>())
46   Объявляет — const Electra::FCodecTypeFormat::FAudio::FMPEGObjectType& OT(ai.ObjectType.Get<Electra::FCodecTypeFormat::FAudio::FMPEGObjectType>());
47   Если (OT.ObjectType != 0x40 || (OT.AudioObjectType != 2 && OT.AudioObjectType != 5 && OT.AudioObjectType != 29))
49     Возвращает 0
53 Если (!(ai.NumChannels <= 6 && ( ai.ChannelConfiguration == 0 || // unspecified ai.ChannelConfiguration == 1 || // Mono ai.ChannelConfiguration == 2 || // Stereo ai.ChannelConfiguration == 3 || // L/C/R ai.ChannelConfiguration == 6)))
60   Возвращает 0
62 Возвращает 1
```

<a id="sym-439051"></a>

## FAACAudioDecoderFactoryLinux::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AAC_AudioDecoder_Linux.cpp, строка 65 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FAACAudioDecoderFactoryLinux::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 65–68

```
67 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FAudio>() ? IElectraAudioDecoderAAC_Linux::Create(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-439052"></a>

## FAACAudioDecoderFactoryLinux::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AAC_AudioDecoder_Linux.cpp, строка 71 · function

```
const IProviderInformation & FAACAudioDecoderFactoryLinux::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 71–72

```
72 Возвращает *this
```

<a id="sym-439053"></a>

## FAACAudioDecoderFactoryLinux::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AAC_AudioDecoder_Linux.cpp, строка 73 · function

```
FString FAACAudioDecoderFactoryLinux::GetName() const
```

AST · строки 73–74

```
74 Возвращает FString(TEXT("libav"))
```

<a id="sym-439054"></a>

## FAACAudioDecoderFactoryLinux::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AAC_AudioDecoder_Linux.cpp, строка 75 · function

```
FString FAACAudioDecoderFactoryLinux::GetVersion() const
```

AST · строки 75–76

```
76 Возвращает (FString())
```

<a id="sym-439055"></a>

## FAACAudioDecoderFactoryLinux::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AAC_AudioDecoder_Linux.cpp, строка 77 · function

```
FString FAACAudioDecoderFactoryLinux::GetImplementation() const
```

AST · строки 77–78

```
78 Возвращает (FString())
```

<a id="sym-439056"></a>

## FAACAudioDecoderFactoryLinux::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AAC_AudioDecoder_Linux.cpp, строка 79 · function

```
FString FAACAudioDecoderFactoryLinux::GetVendor() const
```

AST · строки 79–80

```
80 Возвращает (FString())
```

<a id="sym-439057"></a>

## FAACAudioDecoderLinux::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AAC_AudioDecoder_Linux.cpp, строка 84 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FAACAudioDecoderLinux::CreateFactory()
```

AST · строки 84–87

```
86 Возвращает MakeShared<FAACAudioDecoderFactoryLinux, ESPMode::ThreadSafe>()
```

<a id="sym-439058"></a>

## FAACAudioDecoderLinux::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AAC_AudioDecoder_Linux.h, строка 15 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FAACAudioDecoderLinux::CreateFactory()
```

[Разбор связанной реализации](symbols-0440.md#sym-439057)

<a id="sym-439059"></a>

## FElectraAudioDecoderOutputAAC_Linux::~FElectraAudioDecoderOutputAAC_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 25 · function

```
FElectraAudioDecoderOutputAAC_Linux::~FElectraAudioDecoderOutputAAC_Linux()
```

Передаёт управление FMemory::Free с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает FMemory::Free(Buffer)
```

<a id="sym-439060"></a>

## FElectraAudioDecoderOutputAAC_Linux::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 30 · function

```
FTimespan FElectraAudioDecoderOutputAAC_Linux::GetPTS() const
```

AST · строки 30–31

```
31 Возвращает PTS
```

<a id="sym-439061"></a>

## FElectraAudioDecoderOutputAAC_Linux::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 32 · function

```
uint64 FElectraAudioDecoderOutputAAC_Linux::GetUserValue() const
```

AST · строки 32–33

```
33 Возвращает UserValue
```

<a id="sym-439062"></a>

## FElectraAudioDecoderOutputAAC_Linux::GetNumChannels

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 35 · function

```
int32 FElectraAudioDecoderOutputAAC_Linux::GetNumChannels() const
```

AST · строки 35–36

```
36 Возвращает NumChannels
```

<a id="sym-439063"></a>

## FElectraAudioDecoderOutputAAC_Linux::GetSampleRate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 37 · function

```
int32 FElectraAudioDecoderOutputAAC_Linux::GetSampleRate() const
```

AST · строки 37–38

```
38 Возвращает SampleRate
```

<a id="sym-439064"></a>

## FElectraAudioDecoderOutputAAC_Linux::GetNumFrames

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 39 · function

```
int32 FElectraAudioDecoderOutputAAC_Linux::GetNumFrames() const
```

AST · строки 39–40

```
40 Возвращает NumFrames
```

<a id="sym-439065"></a>

## FElectraAudioDecoderOutputAAC_Linux::IsInterleaved

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 41 · function

```
bool FElectraAudioDecoderOutputAAC_Linux::IsInterleaved() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–42

```
42 Возвращает true
```

<a id="sym-439066"></a>

## FElectraAudioDecoderOutputAAC_Linux::GetChannelPosition

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 43 · function

```
EChannelPosition FElectraAudioDecoderOutputAAC_Linux::GetChannelPosition(int32 InChannelNumber) const
```

AST · строки 43–44

```
44 Возвращает InChannelNumber >= 0 && InChannelNumber < GetNumChannels() ? ChannelPositions[InChannelNumber] : EChannelPosition::Invalid
```

<a id="sym-439067"></a>

## FElectraAudioDecoderOutputAAC_Linux::GetSampleFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 45 · function

```
ESampleFormat FElectraAudioDecoderOutputAAC_Linux::GetSampleFormat() const
```

AST · строки 45–46

```
46 Возвращает ESampleFormat::Float
```

<a id="sym-439068"></a>

## FElectraAudioDecoderOutputAAC_Linux::GetBytesPerSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 47 · function

```
int32 FElectraAudioDecoderOutputAAC_Linux::GetBytesPerSample() const
```

Возвращает результат sizeof с аргументами float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–48

```
48 Возвращает sizeof(float)
```

<a id="sym-439069"></a>

## FElectraAudioDecoderOutputAAC_Linux::GetBytesPerFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 49 · function

```
int32 FElectraAudioDecoderOutputAAC_Linux::GetBytesPerFrame() const
```

AST · строки 49–50

```
50 Возвращает GetBytesPerSample() * GetNumChannels()
```

<a id="sym-439070"></a>

## FElectraAudioDecoderOutputAAC_Linux::GetData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 51 · function

```
const void * FElectraAudioDecoderOutputAAC_Linux::GetData(int32 InChannelNumber) const
```

AST · строки 51–52

```
52 Возвращает InChannelNumber >= 0 && InChannelNumber < GetNumChannels() ? Buffer + InChannelNumber : nullptr
```

<a id="sym-439071"></a>

## FElectraAudioDecoderAAC_Linux::FElectraAudioDecoderAAC_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 73 · prototype

```
FElectraAudioDecoderAAC_Linux::FElectraAudioDecoderAAC_Linux(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439094)

<a id="sym-439072"></a>

## FElectraAudioDecoderAAC_Linux::~FElectraAudioDecoderAAC_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 74 · prototype

```
FElectraAudioDecoderAAC_Linux::~FElectraAudioDecoderAAC_Linux()
```

[Разбор связанной реализации](symbols-0440.md#sym-439095)

<a id="sym-439073"></a>

## FElectraAudioDecoderAAC_Linux::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 76 · function

```
IElectraDecoder::EType FElectraAudioDecoderAAC_Linux::GetType() const
```

AST · строки 76–77

```
77 Возвращает IElectraDecoder::EType::Audio
```

<a id="sym-439074"></a>

## FElectraAudioDecoderAAC_Linux::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 79 · prototype

```
void FElectraAudioDecoderAAC_Linux::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439097)

<a id="sym-439075"></a>

## FElectraAudioDecoderAAC_Linux::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 81 · prototype

```
FError FElectraAudioDecoderAAC_Linux::GetError() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439098)

<a id="sym-439076"></a>

## FElectraAudioDecoderAAC_Linux::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 83 · prototype

```
void FElectraAudioDecoderAAC_Linux::Close()
```

[Разбор связанной реализации](symbols-0440.md#sym-439099)

<a id="sym-439077"></a>

## FElectraAudioDecoderAAC_Linux::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 84 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraAudioDecoderAAC_Linux::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439100)

<a id="sym-439078"></a>

## FElectraAudioDecoderAAC_Linux::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 85 · prototype

```
bool FElectraAudioDecoderAAC_Linux::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0440.md#sym-439101)

<a id="sym-439079"></a>

## FElectraAudioDecoderAAC_Linux::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 87 · prototype

```
EDecoderError FElectraAudioDecoderAAC_Linux::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439102)

<a id="sym-439080"></a>

## FElectraAudioDecoderAAC_Linux::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 88 · prototype

```
EDecoderError FElectraAudioDecoderAAC_Linux::SendEndOfData()
```

[Разбор связанной реализации](symbols-0440.md#sym-439104)

<a id="sym-439081"></a>

## FElectraAudioDecoderAAC_Linux::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 89 · prototype

```
EDecoderError FElectraAudioDecoderAAC_Linux::Flush()
```

[Разбор связанной реализации](symbols-0440.md#sym-439105)

<a id="sym-439082"></a>

## FElectraAudioDecoderAAC_Linux::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 90 · prototype

```
EOutputStatus FElectraAudioDecoderAAC_Linux::HaveOutput()
```

[Разбор связанной реализации](symbols-0440.md#sym-439106)

<a id="sym-439083"></a>

## FElectraAudioDecoderAAC_Linux::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 91 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_Linux::GetOutput()
```

[Разбор связанной реализации](symbols-0440.md#sym-439107)

<a id="sym-439084"></a>

## FElectraAudioDecoderAAC_Linux::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 93 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_Linux::CreateBitstreamProcessor()
```

Возвращает результат FElectraDecoderBitstreamProcessorDefault::Create без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–94

```
94 Возвращает FElectraDecoderBitstreamProcessorDefault::Create()
```

<a id="sym-439085"></a>

## FElectraAudioDecoderAAC_Linux::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 96 · prototype

```
void FElectraAudioDecoderAAC_Linux::Suspend()
```

[Разбор связанной реализации](symbols-0440.md#sym-439108)

<a id="sym-439086"></a>

## FElectraAudioDecoderAAC_Linux::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 97 · prototype

```
void FElectraAudioDecoderAAC_Linux::Resume()
```

[Разбор связанной реализации](symbols-0440.md#sym-439109)

<a id="sym-439087"></a>

## FElectraAudioDecoderAAC_Linux::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 112 · prototype

```
bool FElectraAudioDecoderAAC_Linux::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0440.md#sym-439110)

<a id="sym-439088"></a>

## FElectraAudioDecoderAAC_Linux::GetCSDFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 114 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_Linux::GetCSDFromOptions(const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439096)

<a id="sym-439089"></a>

## FElectraAudioDecoderAAC_Linux::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 116 · prototype

```
bool FElectraAudioDecoderAAC_Linux::InternalDecoderCreate()
```

[Разбор связанной реализации](symbols-0440.md#sym-439111)

<a id="sym-439090"></a>

## FElectraAudioDecoderAAC_Linux::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 117 · prototype

```
void FElectraAudioDecoderAAC_Linux::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0440.md#sym-439112)

<a id="sym-439091"></a>

## FElectraAudioDecoderAAC_Linux::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 119 · prototype

```
bool FElectraAudioDecoderAAC_Linux::ConvertDecoderOutput(const ILibavDecoderAAC::FOutputInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0440.md#sym-439113)

<a id="sym-439092"></a>

## IElectraAudioDecoderAAC_Linux::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 153 · function

```
void IElectraAudioDecoderAAC_Linux::GetConfigurationOptions(TMap<FString,FVariant> & OutFeatures)
```

AST · строки 153–155

```
154 Пустое тело функции.
```

<a id="sym-439093"></a>

## IElectraAudioDecoderAAC_Linux::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 157 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraAudioDecoderAAC_Linux::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 157–161

```
159 Объявляет — TSharedPtr<FElectraAudioDecoderAAC_Linux, ESPMode::ThreadSafe> New = MakeShared<FElectraAudioDecoderAAC_Linux>(InCodecFormat, InAdditionalOptions);
160 Возвращает New
```

<a id="sym-439094"></a>

## FElectraAudioDecoderAAC_Linux::FElectraAudioDecoderAAC_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 163 · function

```
FElectraAudioDecoderAAC_Linux::FElectraAudioDecoderAAC_Linux(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 163–173

```
165 Если (InCodecFormat.CSD.Num())
167   Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord, ESPMode::ThreadSafe> NewConfigRecord = MakeShared<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord, ESPMode::ThreadSafe>();
168   Если (NewConfigRecord->Parse(InCodecFormat.CSD))
170     Записывает в ConfigRecord значение MoveTemp(NewConfigRecord)
```

<a id="sym-439095"></a>

## FElectraAudioDecoderAAC_Linux::~FElectraAudioDecoderAAC_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 175 · function

```
FElectraAudioDecoderAAC_Linux::~FElectraAudioDecoderAAC_Linux()
```

AST · строки 175–181

```
178 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
180 Вызывает Close()
```

<a id="sym-439096"></a>

## FElectraAudioDecoderAAC_Linux::GetCSDFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 183 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_Linux::GetCSDFromOptions(const TMap<FString,FVariant> & InOptions)
```

AST · строки 183–201

```
185 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("csd"));
186 Если (SidebandData.Num())
188   Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord, ESPMode::ThreadSafe> NewConfigRecord;
189   Записывает в NewConfigRecord значение MakeShared<ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord, ESPMode::ThreadSafe>()
190   Если (NewConfigRecord->ParseFrom(SidebandData.GetData(), SidebandData.Num()))
192     Возвращает NewConfigRecord
194   Иначе
196     Записывает в LastError.Code значение ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD
197     Записывает в LastError.Message значение TEXT("Failed to parse codec specific data")
200 Возвращает nullptr
```

<a id="sym-439097"></a>

## FElectraAudioDecoderAAC_Linux::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 203 · function

```
void FElectraAudioDecoderAAC_Linux::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

AST · строки 203–205

```
204 Пустое тело функции.
```

<a id="sym-439098"></a>

## FElectraAudioDecoderAAC_Linux::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 207 · function

```
IElectraDecoder::FError FElectraAudioDecoderAAC_Linux::GetError() const
```

AST · строки 207–210

```
209 Возвращает LastError
```

<a id="sym-439099"></a>

## FElectraAudioDecoderAAC_Linux::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 212 · function

```
void FElectraAudioDecoderAAC_Linux::Close()
```

AST · строки 212–217

```
214 Вызывает ResetToCleanStart()
216 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-439100"></a>

## FElectraAudioDecoderAAC_Linux::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 219 · function

```
IElectraDecoder::ECSDCompatibility FElectraAudioDecoderAAC_Linux::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 219–222

```
221 Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
```

<a id="sym-439101"></a>

## FElectraAudioDecoderAAC_Linux::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 224 · function

```
bool FElectraAudioDecoderAAC_Linux::ResetToCleanStart()
```

AST · строки 224–232

```
226 Вызывает InternalDecoderDestroy()
227 Вызывает ConfigRecord.Reset()
228 Вызывает InDecoderInput.Empty()
229 Вызывает CurrentOutput.Reset()
230 Записывает в DecodeState значение EDecodeState::Decoding
231 Возвращает !LastError.IsSet()
```

<a id="sym-439102"></a>

## FElectraAudioDecoderAAC_Linux::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 234 · function

```
IElectraDecoder::EDecoderError FElectraAudioDecoderAAC_Linux::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 234–305

```
237 Если (LastError.IsSet())
239   Возвращает IElectraDecoder::EDecoderError::Error
243 Если (DecodeState == EDecodeState::Draining)
245   Возвращает IElectraDecoder::EDecoderError::EndOfData
250 Если (CurrentOutput.IsValid())
252   Возвращает IElectraDecoder::EDecoderError::NoBuffer
256 Если ((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) != EElectraDecoderFlags::None)
258   Вызывает ConfigRecord.Reset()
259   Вызывает InternalDecoderDestroy()
263 Если (!ConfigRecord.IsValid())
265   Записывает в ConfigRecord значение GetCSDFromOptions(InAdditionalOptions)
266   Если (!ConfigRecord.IsValid())
268     Возвращает IElectraDecoder::EDecoderError::Error
273 Если (!DecoderInstance.IsValid() && !InternalDecoderCreate())
275   Возвращает IElectraDecoder::EDecoderError::Error
279 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
281   Объявляет — ILibavDecoderAAC::FInputAU DecAU;
282   Записывает в DecAU.Data значение InInputAccessUnit.Data
283   Записывает в DecAU.DataSize значение (int32) InInputAccessUnit.DataSize
284   Записывает в DecAU.DTS значение InInputAccessUnit.DTS.GetTicks()
285   Записывает в DecAU.PTS значение InInputAccessUnit.PTS.GetTicks()
286   Записывает в DecAU.Duration значение InInputAccessUnit.Duration.GetTicks()
287   Записывает в DecAU.UserValue значение InInputAccessUnit.PTS.GetTicks()
288   Объявляет — ILibavDecoder::EDecoderError DecErr = DecoderInstance->DecodeAccessUnit(DecAU);
289   Если (DecErr != ILibavDecoder::EDecoderError::None)
291     Вызывает PostError((int32)DecErr, "Failed to decode access unit", ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
292     Возвращает IElectraDecoder::EDecoderError::Error
295   Объявляет — FDecoderInput In;
296   Записывает в In.AdditionalOptions значение InAdditionalOptions
297   Записывает в In.AccessUnit значение InInputAccessUnit
298   Вызывает InDecoderInput.Emplace(MoveTemp(In))
299   Вызывает InDecoderInput.Sort([](const FDecoderInput& e1, const FDecoderInput& e2) { return e1.AccessUnit.PTS < e2.AccessUnit.PTS; })
304 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439103"></a>

## FElectraAudioDecoderAAC_Linux::DecodeAccessUnit::__anon38dd9e270202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 300 · function

```
FElectraAudioDecoderAAC_Linux::DecodeAccessUnit::__anon38dd9e270202(const FDecoderInput& e1, const FDecoderInput& e2)
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — []
301 Возвращает e1.AccessUnit.PTS < e2.AccessUnit.PTS
```

<a id="sym-439104"></a>

## FElectraAudioDecoderAAC_Linux::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 307 · function

```
IElectraDecoder::EDecoderError FElectraAudioDecoderAAC_Linux::SendEndOfData()
```

AST · строки 307–327

```
310 Если (LastError.IsSet())
312   Возвращает IElectraDecoder::EDecoderError::Error
316 Если (DecodeState == EDecodeState::Draining)
318   Возвращает IElectraDecoder::EDecoderError::EndOfData
321 Если (DecoderInstance.IsValid())
323   Вызывает DecoderInstance->SendEndOfData()
324   Записывает в DecodeState значение EDecodeState::Draining
326 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439105"></a>

## FElectraAudioDecoderAAC_Linux::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 329 · function

```
IElectraDecoder::EDecoderError FElectraAudioDecoderAAC_Linux::Flush()
```

AST · строки 329–345

```
332 Если (LastError.IsSet())
334   Возвращает IElectraDecoder::EDecoderError::Error
336 Если (DecoderInstance.IsValid())
338   Вызывает InternalDecoderDestroy()
339   Вызывает ConfigRecord.Reset()
340   Записывает в DecodeState значение EDecodeState::Decoding
341   Вызывает InDecoderInput.Empty()
342   Вызывает CurrentOutput.Reset()
344 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439106"></a>

## FElectraAudioDecoderAAC_Linux::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 347 · function

```
IElectraDecoder::EOutputStatus FElectraAudioDecoderAAC_Linux::HaveOutput()
```

AST · строки 347–385

```
350 Если (LastError.IsSet())
352   Возвращает IElectraDecoder::EOutputStatus::Error
355 Если (CurrentOutput.IsValid())
357   Возвращает IElectraDecoder::EOutputStatus::Available
360 Если (!DecoderInstance.IsValid())
362   Возвращает IElectraDecoder::EOutputStatus::NeedInput
365 Объявляет — ILibavDecoderAAC::FOutputInfo Out;
366 Выбор ветви — switch(DecoderInstance->HaveOutput(Out))
368   Ветка ILibavDecoder::EOutputStatus::Available
370     Возвращает ConvertDecoderOutput(Out) ? IElectraDecoder::EOutputStatus::Available : IElectraDecoder::EOutputStatus::Error
372   Ветка ILibavDecoder::EOutputStatus::EndOfData
374     Вызывает InDecoderInput.Empty()
375     Вызывает InternalDecoderDestroy()
376     Записывает в DecodeState значение EDecodeState::Decoding
377     Возвращает IElectraDecoder::EOutputStatus::EndOfData
379   Ветка default
380   Ветка ILibavDecoder::EOutputStatus::NeedInput
382     Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-439107"></a>

## FElectraAudioDecoderAAC_Linux::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 387 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraAudioDecoderAAC_Linux::GetOutput()
```

AST · строки 387–392

```
389 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
390 Вызывает CurrentOutput.Reset()
391 Возвращает Out
```

<a id="sym-439108"></a>

## FElectraAudioDecoderAAC_Linux::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 394 · function

```
void FElectraAudioDecoderAAC_Linux::Suspend()
```

AST · строки 394–396

```
395 Пустое тело функции.
```

<a id="sym-439109"></a>

## FElectraAudioDecoderAAC_Linux::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 399 · function

```
void FElectraAudioDecoderAAC_Linux::Resume()
```

AST · строки 399–401

```
400 Пустое тело функции.
```

<a id="sym-439110"></a>

## FElectraAudioDecoderAAC_Linux::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 403 · function

```
bool FElectraAudioDecoderAAC_Linux::PostError(int32 ApiReturnValue,FString Message,int32 Code)
```

AST · строки 403–409

```
405 Записывает в LastError.Code значение Code
406 Записывает в LastError.SdkCode значение ApiReturnValue
407 Записывает в LastError.Message значение MoveTemp(Message)
408 Возвращает false
```

<a id="sym-439111"></a>

## FElectraAudioDecoderAAC_Linux::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 411 · function

```
bool FElectraAudioDecoderAAC_Linux::InternalDecoderCreate()
```

AST · строки 411–426

```
413 Если (!ILibavDecoderAAC::IsAvailable())
415   Возвращает PostError(0, "libavcodec does not support this audio format", ERRCODE_INTERNAL_DECODER_NOT_SUPPORTED)
417 Записывает в DecoderInstance значение ILibavDecoderAAC::Create(ConfigRecord->GetCodecSpecificData())
418 Объявляет — int32 ErrorCode = 0;
419 Если (DecoderInstance.IsValid() && ((ErrorCode = DecoderInstance->GetLastLibraryError())==0))
421   Возвращает true
423 Вызывает InternalDecoderDestroy()
424 Вызывает PostError(ErrorCode, "libavcodec failed to open audio decoder", ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
425 Возвращает false
```

<a id="sym-439112"></a>

## FElectraAudioDecoderAAC_Linux::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 428 · function

```
void FElectraAudioDecoderAAC_Linux::InternalDecoderDestroy()
```

AST · строки 428–435

```
430 Если (DecoderInstance.IsValid())
432   Вызывает DecoderInstance->Reset()
433   Вызывает DecoderInstance.Reset()
```

<a id="sym-439113"></a>

## FElectraAudioDecoderAAC_Linux::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.cpp, строка 437 · function

```
bool FElectraAudioDecoderAAC_Linux::ConvertDecoderOutput(const ILibavDecoderAAC::FOutputInfo & OutInfo)
```

AST · строки 437–469

```
441 Если (!InDecoderInput.Num())
443   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
444   Возвращает false
446 Объявляет — FDecoderInput MatchingInput = InDecoderInput[0];
447 Вызывает InDecoderInput.RemoveAt(0)
449 Объявляет — TSharedPtr<FElectraAudioDecoderOutputAAC_Linux, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraAudioDecoderOutputAAC_Linux>();
450 Записывает в NewOutput->PTS значение MatchingInput.AccessUnit.PTS
451 Записывает в NewOutput->UserValue значение MatchingInput.AccessUnit.UserValue
452 Записывает в NewOutput->SampleRate значение OutInfo.SampleRate
453 Записывает в NewOutput->NumFrames значение OutInfo.NumSamples
454 Записывает в NewOutput->NumChannels значение OutInfo.NumChannels
455 Цикл — for(uint32 i=0; i<NewOutput->NumChannels; ++i)
457   Записывает в NewOutput->ChannelPositions[i] значение MostCommonChannelMapping[NewOutput->NumChannels-1][i]
460 Объявляет — int32 BufferSize = NewOutput->NumFrames * NewOutput->NumChannels * sizeof(float);
461 Записывает в NewOutput->Buffer значение (float*)FMemory::Malloc(BufferSize)
462 Если (!DecoderInstance->GetOutputAsF32(NewOutput->Buffer, BufferSize))
464   Возвращает PostError(0, "Could not get decoded output due to decoded format being unsupported", ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
467 Записывает в CurrentOutput значение MoveTemp(NewOutput)
468 Возвращает true
```

<a id="sym-439114"></a>

## IElectraAudioDecoderAAC_Linux::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.h, строка 12 · prototype

```
void IElectraAudioDecoderAAC_Linux::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439092)

<a id="sym-439115"></a>

## IElectraAudioDecoderAAC_Linux::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.h, строка 13 · prototype

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraAudioDecoderAAC_Linux::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439093)

<a id="sym-439116"></a>

## IElectraAudioDecoderAAC_Linux::~IElectraAudioDecoderAAC_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/aac/AudioDecoderAAC_Linux.h, строка 15 · prototype

```
IElectraAudioDecoderAAC_Linux::~IElectraAudioDecoderAAC_Linux()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439117"></a>

## FH264VideoDecoderFactoryLinux::~FH264VideoDecoderFactoryLinux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/H264_VideoDecoder_Linux.cpp, строка 16 · function

```
FH264VideoDecoderFactoryLinux::~FH264VideoDecoderFactoryLinux()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-439118"></a>

## FH264VideoDecoderFactoryLinux::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/H264_VideoDecoder_Linux.cpp, строка 19 · function

```
void FH264VideoDecoderFactoryLinux::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление IElectraVideoDecoderH264_Linux::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает IElectraVideoDecoderH264_Linux::GetConfigurationOptions(OutOptions)
```

<a id="sym-439119"></a>

## FH264VideoDecoderFactoryLinux::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/H264_VideoDecoder_Linux.cpp, строка 24 · function

```
int32 FH264VideoDecoderFactoryLinux::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 24–73

```
27 Если (!ILibavDecoderH264::IsAvailable())
29   Возвращает 0
31 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
33   Возвращает 0
35 Если (InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('a','v','c','1') && InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('a','v','c','3'))
37   Возвращает 0
39 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
40 Объявляет — const uint32 Width = (uint32)vid.Width;
41 Объявляет — const uint32 Height = (uint32)vid.Height;
42 Объявляет — const double fps = vid.FrameRate.IsValid() ? vid.FrameRate.AsDecimal() : 0.0;
44 Объявляет — TArray<IElectraVideoDecoderH264_Linux::FSupportedConfiguration> Configs;
45 Вызывает IElectraVideoDecoderH264_Linux::PlatformGetSupportedConfigurations(Configs)
46 Объявляет — bool bSupported = false;
47 Цикл — for(int32 i=0; i<Configs.Num(); ++i)
49   Объявляет — const IElectraVideoDecoderH264_Linux::FSupportedConfiguration& Cfg = Configs[i];
50   Если (Cfg.Profile == vid.Profile.Profile)
52     Если (vid.Profile.Level > Cfg.Level)
54       Переходит к следующей итерации — continue;
56     Если (ElectraDecodersUtil::ExceedsMaxDimensions(Width, Height, Cfg.Width, Cfg.Height))
58       Переходит к следующей итерации — continue;
60     Если (fps > 0.0 && Cfg.FramesPerSecond && (int32)fps > Cfg.FramesPerSecond)
62       Переходит к следующей итерации — continue;
64     Если (Cfg.Num16x16Macroblocks && ((Align(Width, 16) * Align(Height, 16)) / 256) > Cfg.Num16x16Macroblocks)
66       Переходит к следующей итерации — continue;
68     Записывает в bSupported значение true
69     Выходит из ближайшего цикла или switch — break;
72 Возвращает bSupported ? 1 : 0
```

<a id="sym-439120"></a>

## FH264VideoDecoderFactoryLinux::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/H264_VideoDecoder_Linux.cpp, строка 75 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FH264VideoDecoderFactoryLinux::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 75–78

```
77 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? IElectraVideoDecoderH264_Linux::Create(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-439121"></a>

## FH264VideoDecoderFactoryLinux::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/H264_VideoDecoder_Linux.cpp, строка 81 · function

```
const IProviderInformation & FH264VideoDecoderFactoryLinux::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 81–82

```
82 Возвращает *this
```

<a id="sym-439122"></a>

## FH264VideoDecoderFactoryLinux::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/H264_VideoDecoder_Linux.cpp, строка 83 · function

```
FString FH264VideoDecoderFactoryLinux::GetName() const
```

AST · строки 83–84

```
84 Возвращает FString(TEXT("libav"))
```

<a id="sym-439123"></a>

## FH264VideoDecoderFactoryLinux::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/H264_VideoDecoder_Linux.cpp, строка 85 · function

```
FString FH264VideoDecoderFactoryLinux::GetVersion() const
```

AST · строки 85–86

```
86 Возвращает (FString())
```

<a id="sym-439124"></a>

## FH264VideoDecoderFactoryLinux::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/H264_VideoDecoder_Linux.cpp, строка 87 · function

```
FString FH264VideoDecoderFactoryLinux::GetImplementation() const
```

AST · строки 87–88

```
88 Возвращает (FString())
```

<a id="sym-439125"></a>

## FH264VideoDecoderFactoryLinux::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/H264_VideoDecoder_Linux.cpp, строка 89 · function

```
FString FH264VideoDecoderFactoryLinux::GetVendor() const
```

AST · строки 89–90

```
90 Возвращает (FString())
```

<a id="sym-439126"></a>

## FH264VideoDecoderLinux::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/H264_VideoDecoder_Linux.cpp, строка 94 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH264VideoDecoderLinux::CreateFactory()
```

AST · строки 94–97

```
96 Возвращает MakeShared<FH264VideoDecoderFactoryLinux, ESPMode::ThreadSafe>()
```

<a id="sym-439127"></a>

## FH264VideoDecoderLinux::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/H264_VideoDecoder_Linux.h, строка 12 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH264VideoDecoderLinux::CreateFactory()
```

[Разбор связанной реализации](symbols-0440.md#sym-439126)

<a id="sym-439128"></a>

## FElectraVideoDecoderOutputH264_Linux::~FElectraVideoDecoderOutputH264_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 27 · function

```
FElectraVideoDecoderOutputH264_Linux::~FElectraVideoDecoderOutputH264_Linux()
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-439129"></a>

## FElectraVideoDecoderOutputH264_Linux::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 30 · function

```
FTimespan FElectraVideoDecoderOutputH264_Linux::GetPTS() const
```

AST · строки 30–31

```
31 Возвращает PTS
```

<a id="sym-439130"></a>

## FElectraVideoDecoderOutputH264_Linux::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 32 · function

```
uint64 FElectraVideoDecoderOutputH264_Linux::GetUserValue() const
```

AST · строки 32–33

```
33 Возвращает UserValue
```

<a id="sym-439131"></a>

## FElectraVideoDecoderOutputH264_Linux::GetOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 35 · function

```
EOutputType FElectraVideoDecoderOutputH264_Linux::GetOutputType() const
```

AST · строки 35–36

```
36 Возвращает EOutputType::Output
```

<a id="sym-439132"></a>

## FElectraVideoDecoderOutputH264_Linux::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 37 · function

```
int32 FElectraVideoDecoderOutputH264_Linux::GetWidth() const
```

AST · строки 37–38

```
38 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-439133"></a>

## FElectraVideoDecoderOutputH264_Linux::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 39 · function

```
int32 FElectraVideoDecoderOutputH264_Linux::GetHeight() const
```

AST · строки 39–40

```
40 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-439134"></a>

## FElectraVideoDecoderOutputH264_Linux::GetDecodedWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 41 · function

```
int32 FElectraVideoDecoderOutputH264_Linux::GetDecodedWidth() const
```

AST · строки 41–42

```
42 Возвращает Width
```

<a id="sym-439135"></a>

## FElectraVideoDecoderOutputH264_Linux::GetDecodedHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 43 · function

```
int32 FElectraVideoDecoderOutputH264_Linux::GetDecodedHeight() const
```

AST · строки 43–44

```
44 Возвращает Height
```

<a id="sym-439136"></a>

## FElectraVideoDecoderOutputH264_Linux::GetCropValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 45 · function

```
FElectraVideoDecoderOutputCropValues FElectraVideoDecoderOutputH264_Linux::GetCropValues() const
```

AST · строки 45–46

```
46 Возвращает Crop
```

<a id="sym-439137"></a>

## FElectraVideoDecoderOutputH264_Linux::GetAspectRatioW

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 47 · function

```
int32 FElectraVideoDecoderOutputH264_Linux::GetAspectRatioW() const
```

AST · строки 47–48

```
48 Возвращает AspectW
```

<a id="sym-439138"></a>

## FElectraVideoDecoderOutputH264_Linux::GetAspectRatioH

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 49 · function

```
int32 FElectraVideoDecoderOutputH264_Linux::GetAspectRatioH() const
```

AST · строки 49–50

```
50 Возвращает AspectH
```

<a id="sym-439139"></a>

## FElectraVideoDecoderOutputH264_Linux::GetFrameRateNumerator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 51 · function

```
int32 FElectraVideoDecoderOutputH264_Linux::GetFrameRateNumerator() const
```

AST · строки 51–52

```
52 Возвращает FrameRateN
```

<a id="sym-439140"></a>

## FElectraVideoDecoderOutputH264_Linux::GetFrameRateDenominator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 53 · function

```
int32 FElectraVideoDecoderOutputH264_Linux::GetFrameRateDenominator() const
```

AST · строки 53–54

```
54 Возвращает FrameRateD
```

<a id="sym-439141"></a>

## FElectraVideoDecoderOutputH264_Linux::GetNumberOfBits

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 55 · function

```
int32 FElectraVideoDecoderOutputH264_Linux::GetNumberOfBits() const
```

AST · строки 55–56

```
56 Возвращает NumBits
```

<a id="sym-439142"></a>

## FElectraVideoDecoderOutputH264_Linux::GetExtraValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 57 · function

```
void FElectraVideoDecoderOutputH264_Linux::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–58

```
58 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-439143"></a>

## FElectraVideoDecoderOutputH264_Linux::GetPlatformOutputHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 59 · function

```
void * FElectraVideoDecoderOutputH264_Linux::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 59–66

```
61 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::LibavDecoderDecodedImage)
63   Возвращает DecodedImage.Get()
65 Возвращает nullptr
```

<a id="sym-439144"></a>

## FElectraVideoDecoderOutputH264_Linux::CopyPlatformImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 67 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FElectraVideoDecoderOutputH264_Linux::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 67–68

```
68 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-439145"></a>

## FElectraVideoDecoderH264_Linux::FElectraVideoDecoderH264_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 94 · prototype

```
FElectraVideoDecoderH264_Linux::FElectraVideoDecoderH264_Linux(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439169)

<a id="sym-439146"></a>

## FElectraVideoDecoderH264_Linux::~FElectraVideoDecoderH264_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 95 · prototype

```
FElectraVideoDecoderH264_Linux::~FElectraVideoDecoderH264_Linux()
```

[Разбор связанной реализации](symbols-0440.md#sym-439170)

<a id="sym-439147"></a>

## FElectraVideoDecoderH264_Linux::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 97 · function

```
IElectraDecoder::EType FElectraVideoDecoderH264_Linux::GetType() const
```

AST · строки 97–98

```
98 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-439148"></a>

## FElectraVideoDecoderH264_Linux::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 100 · prototype

```
void FElectraVideoDecoderH264_Linux::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439172)

<a id="sym-439149"></a>

## FElectraVideoDecoderH264_Linux::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 102 · prototype

```
FError FElectraVideoDecoderH264_Linux::GetError() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439173)

<a id="sym-439150"></a>

## FElectraVideoDecoderH264_Linux::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 104 · prototype

```
void FElectraVideoDecoderH264_Linux::Close()
```

[Разбор связанной реализации](symbols-0440.md#sym-439174)

<a id="sym-439151"></a>

## FElectraVideoDecoderH264_Linux::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 105 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH264_Linux::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439176)

<a id="sym-439152"></a>

## FElectraVideoDecoderH264_Linux::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 106 · prototype

```
bool FElectraVideoDecoderH264_Linux::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0440.md#sym-439175)

<a id="sym-439153"></a>

## FElectraVideoDecoderH264_Linux::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 108 · prototype

```
EDecoderError FElectraVideoDecoderH264_Linux::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439177)

<a id="sym-439154"></a>

## FElectraVideoDecoderH264_Linux::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 109 · prototype

```
EDecoderError FElectraVideoDecoderH264_Linux::SendEndOfData()
```

[Разбор связанной реализации](symbols-0440.md#sym-439179)

<a id="sym-439155"></a>

## FElectraVideoDecoderH264_Linux::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 110 · prototype

```
EDecoderError FElectraVideoDecoderH264_Linux::Flush()
```

[Разбор связанной реализации](symbols-0440.md#sym-439180)

<a id="sym-439156"></a>

## FElectraVideoDecoderH264_Linux::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 111 · prototype

```
EOutputStatus FElectraVideoDecoderH264_Linux::HaveOutput()
```

[Разбор связанной реализации](symbols-0440.md#sym-439181)

<a id="sym-439157"></a>

## FElectraVideoDecoderH264_Linux::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 112 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH264_Linux::GetOutput()
```

[Разбор связанной реализации](symbols-0440.md#sym-439182)

<a id="sym-439158"></a>

## FElectraVideoDecoderH264_Linux::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 114 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraVideoDecoderH264_Linux::CreateBitstreamProcessor()
```

AST · строки 114–119

```
116 Объявляет — TMap<FString, FVariant> DecoderFeatures;
117 Вызывает GetFeatures(DecoderFeatures)
118 Возвращает FElectraDecoderBitstreamProcessorH264::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-439159"></a>

## FElectraVideoDecoderH264_Linux::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 121 · prototype

```
void FElectraVideoDecoderH264_Linux::Suspend()
```

[Разбор связанной реализации](symbols-0440.md#sym-439183)

<a id="sym-439160"></a>

## FElectraVideoDecoderH264_Linux::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 122 · prototype

```
void FElectraVideoDecoderH264_Linux::Resume()
```

[Разбор связанной реализации](symbols-0440.md#sym-439184)

<a id="sym-439161"></a>

## FElectraVideoDecoderH264_Linux::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 142 · prototype

```
bool FElectraVideoDecoderH264_Linux::PostError(int32_t ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0440.md#sym-439185)

<a id="sym-439162"></a>

## FElectraVideoDecoderH264_Linux::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 144 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH264_Linux::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439171)

<a id="sym-439163"></a>

## FElectraVideoDecoderH264_Linux::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 146 · prototype

```
bool FElectraVideoDecoderH264_Linux::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439186)

<a id="sym-439164"></a>

## FElectraVideoDecoderH264_Linux::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 147 · prototype

```
void FElectraVideoDecoderH264_Linux::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0440.md#sym-439187)

<a id="sym-439165"></a>

## FElectraVideoDecoderH264_Linux::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 154 · prototype

```
EConvertResult FElectraVideoDecoderH264_Linux::ConvertDecoderOutput(const ILibavDecoderVideoCommon::FOutputInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0440.md#sym-439188)

<a id="sym-439166"></a>

## IElectraVideoDecoderH264_Linux::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 177 · function

```
void IElectraVideoDecoderH264_Linux::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

AST · строки 177–195

```
179 Если (IElectraVideoDecoderH264_Linux_Platform::bDecoderConfigurationsDirty)
181   Вызывает IElectraVideoDecoderH264_Linux_Platform::DecoderConfigurations.Empty()
186   Вызывает IElectraVideoDecoderH264_Linux_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH264_Linux::FSupportedConfiguration(66, 52, 60, 3840, 2160, 0))
188   Вызывает IElectraVideoDecoderH264_Linux_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH264_Linux::FSupportedConfiguration(77, 52, 60, 3840, 2160, 0))
190   Вызывает IElectraVideoDecoderH264_Linux_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH264_Linux::FSupportedConfiguration(100, 52, 60, 3840, 2160, 0))
192   Записывает в IElectraVideoDecoderH264_Linux_Platform::bDecoderConfigurationsDirty значение false
194 Записывает в OutSupportedConfigurations значение IElectraVideoDecoderH264_Linux_Platform::DecoderConfigurations
```

<a id="sym-439167"></a>

## IElectraVideoDecoderH264_Linux::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 197 · function

```
void IElectraVideoDecoderH264_Linux::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 197–203

```
199 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)8))
201 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(true))
202 Вызывает OutOptions.Emplace(IElectraDecoderFeature::SupportsDroppingOutput, FVariant(true))
```

<a id="sym-439168"></a>

## IElectraVideoDecoderH264_Linux::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 205 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH264_Linux::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 205–209

```
207 Объявляет — TSharedPtr<FElectraVideoDecoderH264_Linux, ESPMode::ThreadSafe> New = MakeShared<FElectraVideoDecoderH264_Linux>(InCodecFormat, InAdditionalOptions);
208 Возвращает New
```

<a id="sym-439169"></a>

## FElectraVideoDecoderH264_Linux::FElectraVideoDecoderH264_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 211 · function

```
FElectraVideoDecoderH264_Linux::FElectraVideoDecoderH264_Linux(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 211–215

```
212 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
214 Пустое тело функции.
```

<a id="sym-439170"></a>

## FElectraVideoDecoderH264_Linux::~FElectraVideoDecoderH264_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 218 · function

```
FElectraVideoDecoderH264_Linux::~FElectraVideoDecoderH264_Linux()
```

AST · строки 218–224

```
221 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
223 Вызывает Close()
```

<a id="sym-439171"></a>

## FElectraVideoDecoderH264_Linux::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 226 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH264_Linux::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

AST · строки 226–252

```
228 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("csd"));
229 Если (SidebandData.Num())
231   Объявляет — TArray<ElectraDecodersUtil::MPEG::H264::FNaluInfo> NALUs;
232   Вызывает ElectraDecodersUtil::MPEG::H264::ParseBitstreamForNALUs(NALUs, SidebandData.GetData(), SidebandData.Num())
233   Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
235     Если (NALUs[i].Type == 7)
237       Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet, ESPMode::ThreadSafe> NewSPS = MakeShared<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet, ESPMode::ThreadSafe>();
238       Если (ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(*NewSPS, ElectraDecodersUtil::AdvancePointer(SidebandData.GetData(), NALUs[i].Offset + NALUs[i].UnitLength), NALUs[i].Size))
240         Возвращает NewSPS
242       Иначе
244         Выходит из ближайшего цикла или switch — break;
248   Записывает в LastError.Code значение ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD
249   Записывает в LastError.Message значение TEXT("Failed to parse codec specific data")
251 Возвращает nullptr
```

<a id="sym-439172"></a>

## FElectraVideoDecoderH264_Linux::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 254 · function

```
void FElectraVideoDecoderH264_Linux::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-439173"></a>

## FElectraVideoDecoderH264_Linux::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 259 · function

```
IElectraDecoder::FError FElectraVideoDecoderH264_Linux::GetError() const
```

AST · строки 259–262

```
261 Возвращает LastError
```

<a id="sym-439174"></a>

## FElectraVideoDecoderH264_Linux::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 264 · function

```
void FElectraVideoDecoderH264_Linux::Close()
```

AST · строки 264–269

```
266 Вызывает ResetToCleanStart()
268 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-439175"></a>

## FElectraVideoDecoderH264_Linux::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 271 · function

```
bool FElectraVideoDecoderH264_Linux::ResetToCleanStart()
```

AST · строки 271–281

```
273 Вызывает InternalDecoderDestroy()
275 Вызывает InDecoderInput.Empty()
276 Вызывает CurrentOutput.Reset()
277 Вызывает CurrentSPS.Reset()
278 Записывает в bNewDecoderRequired значение false
279 Записывает в DecodeState значение EDecodeState::Decoding
280 Возвращает !LastError.IsSet()
```

<a id="sym-439176"></a>

## FElectraVideoDecoderH264_Linux::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 283 · function

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH264_Linux::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 283–302

```
288 Если (!DecoderInstance.IsValid())
290   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
293 Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet, ESPMode::ThreadSafe> NewSPS = GetSPSFromOptions(CSDAndAdditionalOptions);
294 Если (!NewSPS.IsValid())
296   Вызывает UE_LOGF(LogElectraDecoders, Warning, "No CSD provided to IsCompatibleWith(), returning to drain and reset.")
297   Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
301 Возвращает IElectraDecoder::ECSDCompatibility::Compatible
```

<a id="sym-439177"></a>

## FElectraVideoDecoderH264_Linux::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 304 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH264_Linux::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 304–407

```
307 Если (LastError.IsSet())
309   Возвращает IElectraDecoder::EDecoderError::Error
313 Если (DecodeState == EDecodeState::Draining)
315   Возвращает IElectraDecoder::EDecoderError::EndOfData
319 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
322 Если ((InInputAccessUnit.Flags & (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable)) == (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable))
324   Возвращает IElectraDecoder::EDecoderError::None
329 Если (CurrentOutput.IsValid())
331   Возвращает IElectraDecoder::EDecoderError::NoBuffer
335 Если (bNewDecoderRequired)
337   Вызывает InternalDecoderDestroy()
341 Если (!DecoderInstance.IsValid() && !InternalDecoderCreate(InAdditionalOptions))
343   Возвращает IElectraDecoder::EDecoderError::Error
347 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
349   Объявляет — uint8* Temp = nullptr;
350   Объявляет — ILibavDecoderVideoCommon::FInputAU DecAU;
353   Записывает в DecAU.DataSize значение InInputAccessUnit.DataSize
354   Если ((InInputAccessUnit.Flags & EElectraDecoderFlags::IsSyncSample) != EElectraDecoderFlags::None)
356     Записывает в CurrentSPS значение GetSPSFromOptions(InAdditionalOptions)
357     Если (!CurrentSPS.IsValid())
359       Вызывает PostError(0, TEXT("Failed to parse video SPS"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
360       Возвращает IElectraDecoder::EDecoderError::Error
363     Объявляет — TArray<uint8> CSD = ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("csd"));
364     Записывает в Temp значение (uint8*)FMemory::Malloc(DecAU.DataSize + CSD.Num())
365     Вызывает FMemory::Memcpy(Temp, CSD.GetData(), CSD.Num())
366     Вызывает FMemory::Memcpy(Temp + CSD.Num(), InInputAccessUnit.Data, InInputAccessUnit.DataSize)
367     Обновляет DecAU.DataSize операцией += с CSD.Num()
368     Записывает в DecAU.Data значение Temp
370   Иначе
372     Записывает в DecAU.Data значение InInputAccessUnit.Data
375   Записывает в DecAU.DTS значение InInputAccessUnit.DTS.GetTicks()
376   Записывает в DecAU.UserValue значение DecAU.PTS = InInputAccessUnit.PTS.GetTicks()
377   Записывает в DecAU.Duration значение InInputAccessUnit.Duration.GetTicks()
378   Записывает в DecAU.Flags значение 0
379   Объявляет — ILibavDecoder::EDecoderError Result = DecoderInstance->DecodeAccessUnit(DecAU);
380   Вызывает FMemory::Free(Temp)
381   Если (Result == ILibavDecoder::EDecoderError::None)
384     Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In(new FDecoderInput);
385     Записывает в In->AdditionalOptions значение InAdditionalOptions
386     Записывает в In->AccessUnit значение InInputAccessUnit
387     Записывает в In->bDropOutput значение (InInputAccessUnit.Flags & EElectraDecoderFlags::DoNotOutput) == EElectraDecoderFlags::DoNotOutput
388     Записывает в In->SPS значение CurrentSPS
391     Записывает в In->AccessUnit.Data значение nullptr
392     Записывает в In->AccessUnit.DataSize значение 0
393     Вызывает InDecoderInput.Emplace(MoveTemp(In))
394     Вызывает InDecoderInput.Sort([](const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e2) { return e1->AccessUnit.PTS < e2->AccessUnit.PTS; })
398     Возвращает IElectraDecoder::EDecoderError::None
400   Иначе
402     Вызывает PostError(DecoderInstance->GetLastLibraryError(), TEXT("Failed to decode video frame"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
403     Возвращает IElectraDecoder::EDecoderError::Error
406 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439178"></a>

## FElectraVideoDecoderH264_Linux::DecodeAccessUnit::__anonfe8e5cea0102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 395 · function

```
FElectraVideoDecoderH264_Linux::DecodeAccessUnit::__anonfe8e5cea0102(const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e2)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — []
396 Возвращает e1->AccessUnit.PTS < e2->AccessUnit.PTS
```

<a id="sym-439179"></a>

## FElectraVideoDecoderH264_Linux::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 409 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH264_Linux::SendEndOfData()
```

AST · строки 409–430

```
412 Если (LastError.IsSet())
414   Возвращает IElectraDecoder::EDecoderError::Error
418 Если (DecodeState == EDecodeState::Draining)
420   Возвращает IElectraDecoder::EDecoderError::EndOfData
424 Если (DecoderInstance.IsValid())
426   Вызывает DecoderInstance->SendEndOfData()
427   Записывает в DecodeState значение EDecodeState::Draining
429 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439180"></a>

## FElectraVideoDecoderH264_Linux::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 432 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH264_Linux::Flush()
```

AST · строки 432–449

```
435 Если (LastError.IsSet())
437   Возвращает IElectraDecoder::EDecoderError::Error
439 Если (DecoderInstance.IsValid())
441   Вызывает InternalDecoderDestroy()
443 Вызывает InDecoderInput.Empty()
444 Вызывает CurrentOutput.Reset()
445 Вызывает CurrentSPS.Reset()
446 Записывает в bNewDecoderRequired значение false
447 Записывает в DecodeState значение EDecodeState::Decoding
448 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439181"></a>

## FElectraVideoDecoderH264_Linux::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 451 · function

```
IElectraDecoder::EOutputStatus FElectraVideoDecoderH264_Linux::HaveOutput()
```

AST · строки 451–489

```
454 Если (LastError.IsSet())
456   Возвращает IElectraDecoder::EOutputStatus::Error
459 Если (CurrentOutput.IsValid())
461   Возвращает IElectraDecoder::EOutputStatus::Available
464 Если (bNewDecoderRequired || !DecoderInstance.IsValid())
466   Возвращает IElectraDecoder::EOutputStatus::NeedInput
469 Объявляет — ILibavDecoderVideoCommon::FOutputInfo Out;
470 Выбор ветви — switch(DecoderInstance->HaveOutput(Out))
472   Ветка ILibavDecoder::EOutputStatus::Available
474     Возвращает ConvertDecoderOutput(Out) == EConvertResult::Success ? IElectraDecoder::EOutputStatus::Available : IElectraDecoder::EOutputStatus::Error
476   Ветка ILibavDecoder::EOutputStatus::EndOfData
478     Записывает в DecodeState значение EDecodeState::Decoding
479     Вызывает InDecoderInput.Empty()
480     Записывает в bNewDecoderRequired значение true
481     Возвращает IElectraDecoder::EOutputStatus::EndOfData
483   Ветка default
484   Ветка ILibavDecoder::EOutputStatus::NeedInput
486     Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-439182"></a>

## FElectraVideoDecoderH264_Linux::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 491 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH264_Linux::GetOutput()
```

AST · строки 491–496

```
493 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
494 Вызывает CurrentOutput.Reset()
495 Возвращает Out
```

<a id="sym-439183"></a>

## FElectraVideoDecoderH264_Linux::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 498 · function

```
void FElectraVideoDecoderH264_Linux::Suspend()
```

AST · строки 498–500

```
499 Пустое тело функции.
```

<a id="sym-439184"></a>

## FElectraVideoDecoderH264_Linux::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 502 · function

```
void FElectraVideoDecoderH264_Linux::Resume()
```

AST · строки 502–504

```
503 Пустое тело функции.
```

<a id="sym-439185"></a>

## FElectraVideoDecoderH264_Linux::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 506 · function

```
bool FElectraVideoDecoderH264_Linux::PostError(int32_t ApiReturnValue,FString Message,int32 Code)
```

AST · строки 506–512

```
508 Записывает в LastError.Code значение Code
509 Записывает в LastError.SdkCode значение ApiReturnValue
510 Записывает в LastError.Message значение MoveTemp(Message)
511 Возвращает false
```

<a id="sym-439186"></a>

## FElectraVideoDecoderH264_Linux::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 514 · function

```
bool FElectraVideoDecoderH264_Linux::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 514–535

```
516 Вызывает CurrentSPS.Reset()
517 Вызывает CurrentOutput.Reset()
518 Записывает в bNewDecoderRequired значение false
520 Если (!ILibavDecoderH264::IsAvailable())
522   Возвращает PostError(0, "libavcodec does not support this video format", ERRCODE_INTERNAL_DECODER_NOT_SUPPORTED)
524 Объявляет — TMap<FString, FVariant> Options;
525 Вызывает Options.Add(TEXT("hw_priority"), FVariant(FString("cuda;vdpau;vaapi")))
526 Записывает в DecoderInstance значение ILibavDecoderH264::Create(this, Options)
527 Объявляет — int32 ErrorCode = 0;
528 Если (DecoderInstance.IsValid() && ((ErrorCode = DecoderInstance->GetLastLibraryError())==0))
530   Возвращает true
532 Вызывает InternalDecoderDestroy()
533 Вызывает PostError(ErrorCode, "libavcodec failed to open video decoder", ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
534 Возвращает false
```

<a id="sym-439187"></a>

## FElectraVideoDecoderH264_Linux::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 537 · function

```
void FElectraVideoDecoderH264_Linux::InternalDecoderDestroy()
```

AST · строки 537–544

```
539 Если (DecoderInstance.IsValid())
541   Вызывает DecoderInstance->Reset()
542   Вызывает DecoderInstance.Reset()
```

<a id="sym-439188"></a>

## FElectraVideoDecoderH264_Linux::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.cpp, строка 546 · function

```
FElectraVideoDecoderH264_Linux::EConvertResult FElectraVideoDecoderH264_Linux::ConvertDecoderOutput(const ILibavDecoderVideoCommon::FOutputInfo & OutInfo)
```

AST · строки 546–610

```
548 Если (!InDecoderInput.Num())
550   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
551   Возвращает EConvertResult::Failure
555 Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In;
556 Цикл — for(int32 nInDec=0; nInDec<InDecoderInput.Num(); ++nInDec)
558   Если (InDecoderInput[nInDec]->AccessUnit.PTS.GetTicks() == OutInfo.UserValue)
560     Записывает в In значение InDecoderInput[nInDec]
561     Вызывает InDecoderInput.RemoveAt(nInDec)
562     Выходит из ближайшего цикла или switch — break;
565 Если (!In.IsValid())
567   Вызывает PostError(0, TEXT("There is no matching decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
568   Возвращает EConvertResult::Failure
570 Если (!In->SPS.IsValid())
572   Вызывает PostError(0, TEXT("There is no SPS associated with the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
573   Возвращает EConvertResult::Failure
576 Объявляет — TSharedPtr<FElectraVideoDecoderOutputH264_Linux, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraVideoDecoderOutputH264_Linux>();
577 Записывает в NewOutput->PTS значение In->AccessUnit.PTS
578 Записывает в NewOutput->UserValue значение In->AccessUnit.UserValue
579 Записывает в NewOutput->DecodedImage значение DecoderInstance->GetOutput()
581 Записывает в NewOutput->Width значение In->SPS->GetWidth()
582 Записывает в NewOutput->Height значение In->SPS->GetHeight()
583 Записывает в NewOutput->Pitch значение NewOutput->Width
584 Записывает в NewOutput->NumBits значение 8 + In->SPS->bit_depth_luma_minus8
585 Записывает в NewOutput->PixelFormat значение 0
586 Вызывает In->SPS->GetCrop(NewOutput->Crop.Left, NewOutput->Crop.Right, NewOutput->Crop.Top, NewOutput->Crop.Bottom)
587 Вызывает In->SPS->GetAspect(NewOutput->AspectW, NewOutput->AspectH)
588 Если (NewOutput->AspectW == 0 || NewOutput->AspectH == 0)
590   Записывает в NewOutput->AspectW значение 1
591   Записывает в NewOutput->AspectH значение 1
593 Если (In->SPS->timing_info_present_flag && In->SPS->vui_parameters_present_flag)
595   Записывает в NewOutput->FrameRateN значение In->SPS->time_scale
596   Записывает в NewOutput->FrameRateD значение In->SPS->num_units_in_tick * 2
599 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("linux")))
600 Вызывает NewOutput->ExtraValues.Emplace(TEXT("decoder"), FVariant(TEXT("libavcodec")))
601 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("avc")))
605 Если (!In->bDropOutput)
607   Записывает в CurrentOutput значение MoveTemp(NewOutput)
609 Возвращает EConvertResult::Success
```

<a id="sym-439189"></a>

## IElectraVideoDecoderH264_Linux::FSupportedConfiguration::FSupportedConfiguration

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.h, строка 12 · function

```
IElectraVideoDecoderH264_Linux::FSupportedConfiguration::FSupportedConfiguration(int32 InProfile,int32 InLevel,int32 InFramesPerSecond,int32 InWidth,int32 InHeight,int32 InNum16x16Macroblocks)
```

AST · строки 12–14

```
13 Инициализирует — : Profile(InProfile), Level(InLevel), FramesPerSecond(InFramesPerSecond), Width(InWidth), Height(InHeight), Num16x16Macroblocks(InNum16x16Macroblocks)
14 Пустое тело функции.
```

<a id="sym-439190"></a>

## IElectraVideoDecoderH264_Linux::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.h, строка 23 · prototype

```
void IElectraVideoDecoderH264_Linux::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

[Разбор связанной реализации](symbols-0440.md#sym-439166)

<a id="sym-439191"></a>

## IElectraVideoDecoderH264_Linux::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.h, строка 25 · prototype

```
void IElectraVideoDecoderH264_Linux::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439167)

<a id="sym-439192"></a>

## IElectraVideoDecoderH264_Linux::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.h, строка 26 · prototype

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH264_Linux::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439168)

<a id="sym-439193"></a>

## IElectraVideoDecoderH264_Linux::~IElectraVideoDecoderH264_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h264/VideoDecoderH264_Linux.h, строка 28 · prototype

```
IElectraVideoDecoderH264_Linux::~IElectraVideoDecoderH264_Linux()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439194"></a>

## FH265VideoDecoderFactoryLinux::~FH265VideoDecoderFactoryLinux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/H265_VideoDecoder_Linux.cpp, строка 16 · function

```
FH265VideoDecoderFactoryLinux::~FH265VideoDecoderFactoryLinux()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-439195"></a>

## FH265VideoDecoderFactoryLinux::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/H265_VideoDecoder_Linux.cpp, строка 19 · function

```
void FH265VideoDecoderFactoryLinux::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление IElectraVideoDecoderH265_Linux::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает IElectraVideoDecoderH265_Linux::GetConfigurationOptions(OutOptions)
```

<a id="sym-439196"></a>

## FH265VideoDecoderFactoryLinux::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/H265_VideoDecoder_Linux.cpp, строка 24 · function

```
int32 FH265VideoDecoderFactoryLinux::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 24–73

```
27 Если (!ILibavDecoderH265::IsAvailable())
29   Возвращает 0
31 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
33   Возвращает 0
35 Если (InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('h','v','c','1') && InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('h','e','v','1'))
37   Возвращает 0
39 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
40 Объявляет — const uint32 Width = (uint32)vid.Width;
41 Объявляет — const uint32 Height = (uint32)vid.Height;
42 Объявляет — const double fps = vid.FrameRate.IsValid() ? vid.FrameRate.AsDecimal() : 0.0;
44 Объявляет — TArray<IElectraVideoDecoderH265_Linux::FSupportedConfiguration> Configs;
45 Вызывает IElectraVideoDecoderH265_Linux::PlatformGetSupportedConfigurations(Configs)
46 Объявляет — bool bSupported = false;
47 Цикл — for(int32 i=0; i<Configs.Num(); ++i)
49   Объявляет — const IElectraVideoDecoderH265_Linux::FSupportedConfiguration& Cfg = Configs[i];
50   Если (Cfg.Profile == vid.Profile.Profile)
52     Если (vid.Profile.Level > Cfg.Level)
54       Переходит к следующей итерации — continue;
56     Если (ElectraDecodersUtil::ExceedsMaxDimensions(Width, Height, Cfg.Width, Cfg.Height))
58       Переходит к следующей итерации — continue;
60     Если (fps > 0.0 && Cfg.FramesPerSecond && (int32)fps > Cfg.FramesPerSecond)
62       Переходит к следующей итерации — continue;
64     Если (Cfg.Num8x8Macroblocks && (((Align(Width, 8) * Align(Height, 8)) / 64) * (fps > 0.0 ? fps : 1.0)) > Cfg.Num8x8Macroblocks)
66       Переходит к следующей итерации — continue;
68     Записывает в bSupported значение true
69     Выходит из ближайшего цикла или switch — break;
72 Возвращает bSupported ? 1 : 0
```

<a id="sym-439197"></a>

## FH265VideoDecoderFactoryLinux::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/H265_VideoDecoder_Linux.cpp, строка 75 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FH265VideoDecoderFactoryLinux::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 75–78

```
77 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? IElectraVideoDecoderH265_Linux::Create(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-439198"></a>

## FH265VideoDecoderFactoryLinux::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/H265_VideoDecoder_Linux.cpp, строка 81 · function

```
const IProviderInformation & FH265VideoDecoderFactoryLinux::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 81–82

```
82 Возвращает *this
```

<a id="sym-439199"></a>

## FH265VideoDecoderFactoryLinux::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/H265_VideoDecoder_Linux.cpp, строка 83 · function

```
FString FH265VideoDecoderFactoryLinux::GetName() const
```

AST · строки 83–84

```
84 Возвращает FString(TEXT("libav"))
```

<a id="sym-439200"></a>

## FH265VideoDecoderFactoryLinux::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/H265_VideoDecoder_Linux.cpp, строка 85 · function

```
FString FH265VideoDecoderFactoryLinux::GetVersion() const
```

AST · строки 85–86

```
86 Возвращает (FString())
```

<a id="sym-439201"></a>

## FH265VideoDecoderFactoryLinux::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/H265_VideoDecoder_Linux.cpp, строка 87 · function

```
FString FH265VideoDecoderFactoryLinux::GetImplementation() const
```

AST · строки 87–88

```
88 Возвращает (FString())
```

<a id="sym-439202"></a>

## FH265VideoDecoderFactoryLinux::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/H265_VideoDecoder_Linux.cpp, строка 89 · function

```
FString FH265VideoDecoderFactoryLinux::GetVendor() const
```

AST · строки 89–90

```
90 Возвращает (FString())
```

<a id="sym-439203"></a>

## FH265VideoDecoderLinux::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/H265_VideoDecoder_Linux.cpp, строка 94 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH265VideoDecoderLinux::CreateFactory()
```

AST · строки 94–97

```
96 Возвращает MakeShared<FH265VideoDecoderFactoryLinux, ESPMode::ThreadSafe>()
```

<a id="sym-439204"></a>

## FH265VideoDecoderLinux::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/H265_VideoDecoder_Linux.h, строка 12 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH265VideoDecoderLinux::CreateFactory()
```

[Разбор связанной реализации](symbols-0440.md#sym-439203)

<a id="sym-439205"></a>

## FElectraVideoDecoderOutputH265_Linux::~FElectraVideoDecoderOutputH265_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 27 · function

```
FElectraVideoDecoderOutputH265_Linux::~FElectraVideoDecoderOutputH265_Linux()
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-439206"></a>

## FElectraVideoDecoderOutputH265_Linux::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 30 · function

```
FTimespan FElectraVideoDecoderOutputH265_Linux::GetPTS() const
```

AST · строки 30–31

```
31 Возвращает PTS
```

<a id="sym-439207"></a>

## FElectraVideoDecoderOutputH265_Linux::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 32 · function

```
uint64 FElectraVideoDecoderOutputH265_Linux::GetUserValue() const
```

AST · строки 32–33

```
33 Возвращает UserValue
```

<a id="sym-439208"></a>

## FElectraVideoDecoderOutputH265_Linux::GetOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 35 · function

```
EOutputType FElectraVideoDecoderOutputH265_Linux::GetOutputType() const
```

AST · строки 35–36

```
36 Возвращает EOutputType::Output
```

<a id="sym-439209"></a>

## FElectraVideoDecoderOutputH265_Linux::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 37 · function

```
int32 FElectraVideoDecoderOutputH265_Linux::GetWidth() const
```

AST · строки 37–38

```
38 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-439210"></a>

## FElectraVideoDecoderOutputH265_Linux::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 39 · function

```
int32 FElectraVideoDecoderOutputH265_Linux::GetHeight() const
```

AST · строки 39–40

```
40 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-439211"></a>

## FElectraVideoDecoderOutputH265_Linux::GetDecodedWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 41 · function

```
int32 FElectraVideoDecoderOutputH265_Linux::GetDecodedWidth() const
```

AST · строки 41–42

```
42 Возвращает Width
```

<a id="sym-439212"></a>

## FElectraVideoDecoderOutputH265_Linux::GetDecodedHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 43 · function

```
int32 FElectraVideoDecoderOutputH265_Linux::GetDecodedHeight() const
```

AST · строки 43–44

```
44 Возвращает Height
```

<a id="sym-439213"></a>

## FElectraVideoDecoderOutputH265_Linux::GetCropValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 45 · function

```
FElectraVideoDecoderOutputCropValues FElectraVideoDecoderOutputH265_Linux::GetCropValues() const
```

AST · строки 45–46

```
46 Возвращает Crop
```

<a id="sym-439214"></a>

## FElectraVideoDecoderOutputH265_Linux::GetAspectRatioW

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 47 · function

```
int32 FElectraVideoDecoderOutputH265_Linux::GetAspectRatioW() const
```

AST · строки 47–48

```
48 Возвращает AspectW
```

<a id="sym-439215"></a>

## FElectraVideoDecoderOutputH265_Linux::GetAspectRatioH

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 49 · function

```
int32 FElectraVideoDecoderOutputH265_Linux::GetAspectRatioH() const
```

AST · строки 49–50

```
50 Возвращает AspectH
```

<a id="sym-439216"></a>

## FElectraVideoDecoderOutputH265_Linux::GetFrameRateNumerator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 51 · function

```
int32 FElectraVideoDecoderOutputH265_Linux::GetFrameRateNumerator() const
```

AST · строки 51–52

```
52 Возвращает FrameRateN
```

<a id="sym-439217"></a>

## FElectraVideoDecoderOutputH265_Linux::GetFrameRateDenominator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 53 · function

```
int32 FElectraVideoDecoderOutputH265_Linux::GetFrameRateDenominator() const
```

AST · строки 53–54

```
54 Возвращает FrameRateD
```

<a id="sym-439218"></a>

## FElectraVideoDecoderOutputH265_Linux::GetNumberOfBits

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 55 · function

```
int32 FElectraVideoDecoderOutputH265_Linux::GetNumberOfBits() const
```

AST · строки 55–56

```
56 Возвращает NumBits
```

<a id="sym-439219"></a>

## FElectraVideoDecoderOutputH265_Linux::GetExtraValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 57 · function

```
void FElectraVideoDecoderOutputH265_Linux::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–58

```
58 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-439220"></a>

## FElectraVideoDecoderOutputH265_Linux::GetPlatformOutputHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 59 · function

```
void * FElectraVideoDecoderOutputH265_Linux::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 59–66

```
61 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::LibavDecoderDecodedImage)
63   Возвращает DecodedImage.Get()
65 Возвращает nullptr
```

<a id="sym-439221"></a>

## FElectraVideoDecoderOutputH265_Linux::CopyPlatformImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 67 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FElectraVideoDecoderOutputH265_Linux::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 67–68

```
68 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-439222"></a>

## FElectraVideoDecoderH265_Linux::FElectraVideoDecoderH265_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 94 · prototype

```
FElectraVideoDecoderH265_Linux::FElectraVideoDecoderH265_Linux(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439247)

<a id="sym-439223"></a>

## FElectraVideoDecoderH265_Linux::~FElectraVideoDecoderH265_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 95 · prototype

```
FElectraVideoDecoderH265_Linux::~FElectraVideoDecoderH265_Linux()
```

[Разбор связанной реализации](symbols-0440.md#sym-439248)

<a id="sym-439224"></a>

## FElectraVideoDecoderH265_Linux::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 97 · function

```
IElectraDecoder::EType FElectraVideoDecoderH265_Linux::GetType() const
```

AST · строки 97–98

```
98 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-439225"></a>

## FElectraVideoDecoderH265_Linux::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 100 · prototype

```
void FElectraVideoDecoderH265_Linux::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439251)

<a id="sym-439226"></a>

## FElectraVideoDecoderH265_Linux::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 102 · prototype

```
FError FElectraVideoDecoderH265_Linux::GetError() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439252)

<a id="sym-439227"></a>

## FElectraVideoDecoderH265_Linux::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 104 · prototype

```
void FElectraVideoDecoderH265_Linux::Close()
```

[Разбор связанной реализации](symbols-0440.md#sym-439253)

<a id="sym-439228"></a>

## FElectraVideoDecoderH265_Linux::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 105 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH265_Linux::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439255)

<a id="sym-439229"></a>

## FElectraVideoDecoderH265_Linux::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 106 · prototype

```
bool FElectraVideoDecoderH265_Linux::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0440.md#sym-439254)

<a id="sym-439230"></a>

## FElectraVideoDecoderH265_Linux::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 108 · prototype

```
EDecoderError FElectraVideoDecoderH265_Linux::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439256)

<a id="sym-439231"></a>

## FElectraVideoDecoderH265_Linux::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 109 · prototype

```
EDecoderError FElectraVideoDecoderH265_Linux::SendEndOfData()
```

[Разбор связанной реализации](symbols-0440.md#sym-439258)

<a id="sym-439232"></a>

## FElectraVideoDecoderH265_Linux::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 110 · prototype

```
EDecoderError FElectraVideoDecoderH265_Linux::Flush()
```

[Разбор связанной реализации](symbols-0440.md#sym-439259)

<a id="sym-439233"></a>

## FElectraVideoDecoderH265_Linux::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 111 · prototype

```
EOutputStatus FElectraVideoDecoderH265_Linux::HaveOutput()
```

[Разбор связанной реализации](symbols-0440.md#sym-439260)

<a id="sym-439234"></a>

## FElectraVideoDecoderH265_Linux::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 112 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Linux::GetOutput()
```

[Разбор связанной реализации](symbols-0440.md#sym-439261)

<a id="sym-439235"></a>

## FElectraVideoDecoderH265_Linux::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 114 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Linux::CreateBitstreamProcessor()
```

AST · строки 114–119

```
116 Объявляет — TMap<FString, FVariant> DecoderFeatures;
117 Вызывает GetFeatures(DecoderFeatures)
118 Возвращает FElectraDecoderBitstreamProcessorH265::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-439236"></a>

## FElectraVideoDecoderH265_Linux::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 121 · prototype

```
void FElectraVideoDecoderH265_Linux::Suspend()
```

[Разбор связанной реализации](symbols-0440.md#sym-439262)

<a id="sym-439237"></a>

## FElectraVideoDecoderH265_Linux::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 122 · prototype

```
void FElectraVideoDecoderH265_Linux::Resume()
```

[Разбор связанной реализации](symbols-0440.md#sym-439263)

<a id="sym-439238"></a>

## FElectraVideoDecoderH265_Linux::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 142 · prototype

```
bool FElectraVideoDecoderH265_Linux::PostError(int32_t ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0440.md#sym-439264)

<a id="sym-439239"></a>

## FElectraVideoDecoderH265_Linux::GetDCRFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 144 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Linux::GetDCRFromOptions(const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439249)

<a id="sym-439240"></a>

## FElectraVideoDecoderH265_Linux::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 145 · prototype

```
TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Linux::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439250)

<a id="sym-439241"></a>

## FElectraVideoDecoderH265_Linux::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 147 · prototype

```
bool FElectraVideoDecoderH265_Linux::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439265)

<a id="sym-439242"></a>

## FElectraVideoDecoderH265_Linux::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 148 · prototype

```
void FElectraVideoDecoderH265_Linux::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0440.md#sym-439266)

<a id="sym-439243"></a>

## FElectraVideoDecoderH265_Linux::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 155 · prototype

```
EConvertResult FElectraVideoDecoderH265_Linux::ConvertDecoderOutput(const ILibavDecoderVideoCommon::FOutputInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0440.md#sym-439267)

<a id="sym-439244"></a>

## IElectraVideoDecoderH265_Linux::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 179 · function

```
void IElectraVideoDecoderH265_Linux::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

AST · строки 179–197

```
181 Если (IElectraVideoDecoderH265_Linux_Platform::bDecoderConfigurationsDirty)
183   Вызывает IElectraVideoDecoderH265_Linux_Platform::DecoderConfigurations.Empty()
188   Вызывает IElectraVideoDecoderH265_Linux_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_Linux::FSupportedConfiguration(0, 1, 0, 153, 60, 4096, 2304, 0))
189   Вызывает IElectraVideoDecoderH265_Linux_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_Linux::FSupportedConfiguration(0, 1, 0, 153, 0, 0, 0, (3840 / 8) * (2160 / 8) * 60))
191   Вызывает IElectraVideoDecoderH265_Linux_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_Linux::FSupportedConfiguration(0, 2, 0, 153, 60, 4096, 2304, 0))
192   Вызывает IElectraVideoDecoderH265_Linux_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_Linux::FSupportedConfiguration(0, 2, 0, 153, 0, 0, 0, (3840 / 8) * (2160 / 8) * 60))
194   Записывает в IElectraVideoDecoderH265_Linux_Platform::bDecoderConfigurationsDirty значение false
196 Записывает в OutSupportedConfigurations значение IElectraVideoDecoderH265_Linux_Platform::DecoderConfigurations
```

<a id="sym-439245"></a>

## IElectraVideoDecoderH265_Linux::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 199 · function

```
void IElectraVideoDecoderH265_Linux::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 199–205

```
201 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)8))
203 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(true))
204 Вызывает OutOptions.Emplace(IElectraDecoderFeature::SupportsDroppingOutput, FVariant(true))
```

<a id="sym-439246"></a>

## IElectraVideoDecoderH265_Linux::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 207 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH265_Linux::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 207–211

```
209 Объявляет — TSharedPtr<FElectraVideoDecoderH265_Linux, ESPMode::ThreadSafe> New = MakeShared<FElectraVideoDecoderH265_Linux>(InCodecFormat, InAdditionalOptions);
210 Возвращает New
```

<a id="sym-439247"></a>

## FElectraVideoDecoderH265_Linux::FElectraVideoDecoderH265_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 213 · function

```
FElectraVideoDecoderH265_Linux::FElectraVideoDecoderH265_Linux(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 213–217

```
214 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
216 Пустое тело функции.
```

<a id="sym-439248"></a>

## FElectraVideoDecoderH265_Linux::~FElectraVideoDecoderH265_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 219 · function

```
FElectraVideoDecoderH265_Linux::~FElectraVideoDecoderH265_Linux()
```

AST · строки 219–225

```
222 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
224 Вызывает Close()
```

<a id="sym-439249"></a>

## FElectraVideoDecoderH265_Linux::GetDCRFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 227 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Linux::GetDCRFromOptions(const TMap<FString,FVariant> & InOptions)
```

AST · строки 227–245

```
229 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("dcr"));
230 Если (SidebandData.Num())
232   Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord, ESPMode::ThreadSafe> NewConfigRecord;
233   Записывает в NewConfigRecord значение MakeShared<ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord, ESPMode::ThreadSafe>()
234   Если (NewConfigRecord->Parse(SidebandData))
236     Возвращает NewConfigRecord
238   Иначе
240     Записывает в LastError.Code значение ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD
241     Записывает в LastError.Message значение TEXT("Failed to parse codec specific data")
244 Возвращает nullptr
```

<a id="sym-439250"></a>

## FElectraVideoDecoderH265_Linux::GetSPSFromOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 247 · function

```
TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Linux::GetSPSFromOptions(const TMap<FString,FVariant> & InOptions)
```

AST · строки 247–272

```
249 Объявляет — TArray<uint8> SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InOptions, TEXT("csd"));
250 Если (SidebandData.Num())
252   Объявляет — TArray<ElectraDecodersUtil::MPEG::H265::FNaluInfo> NALUs;
253   Вызывает ElectraDecodersUtil::MPEG::H265::ParseBitstreamForNALUs(NALUs, SidebandData.GetData(), SidebandData.Num())
254   Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
256     Если (NALUs[i].Type == 33)
258       Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet, ESPMode::ThreadSafe> NewSPS = MakeShared<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet, ESPMode::ThreadSafe>();
259       Если (ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(*NewSPS, ElectraDecodersUtil::AdvancePointer(SidebandData.GetData(), NALUs[i].Offset + NALUs[i].UnitLength), NALUs[i].Size))
261         Возвращает NewSPS
263       Иначе
265         Выходит из ближайшего цикла или switch — break;
269   Вызывает PostError(0, TEXT("Failed to parse codec specific data"), ERRCODE_INTERNAL_FAILED_TO_PARSE_CSD)
271 Возвращает nullptr
```

<a id="sym-439251"></a>

## FElectraVideoDecoderH265_Linux::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 274 · function

```
void FElectraVideoDecoderH265_Linux::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-439252"></a>

## FElectraVideoDecoderH265_Linux::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 279 · function

```
IElectraDecoder::FError FElectraVideoDecoderH265_Linux::GetError() const
```

AST · строки 279–282

```
281 Возвращает LastError
```

<a id="sym-439253"></a>

## FElectraVideoDecoderH265_Linux::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 284 · function

```
void FElectraVideoDecoderH265_Linux::Close()
```

AST · строки 284–289

```
286 Вызывает ResetToCleanStart()
288 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-439254"></a>

## FElectraVideoDecoderH265_Linux::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 291 · function

```
bool FElectraVideoDecoderH265_Linux::ResetToCleanStart()
```

AST · строки 291–301

```
293 Вызывает InternalDecoderDestroy()
295 Вызывает InDecoderInput.Empty()
296 Вызывает CurrentOutput.Reset()
297 Вызывает CurrentSPS.Reset()
298 Записывает в bNewDecoderRequired значение false
299 Записывает в DecodeState значение EDecodeState::Decoding
300 Возвращает !LastError.IsSet()
```

<a id="sym-439255"></a>

## FElectraVideoDecoderH265_Linux::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 303 · function

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderH265_Linux::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 303–322

```
308 Если (!DecoderInstance.IsValid())
310   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
313 Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet, ESPMode::ThreadSafe> NewSPS = GetSPSFromOptions(CSDAndAdditionalOptions);
314 Если (!NewSPS.IsValid())
316   Вызывает UE_LOGF(LogElectraDecoders, Warning, "No CSD provided to IsCompatibleWith(), returning to drain and reset.")
317   Возвращает IElectraDecoder::ECSDCompatibility::DrainAndReset
321 Возвращает IElectraDecoder::ECSDCompatibility::Compatible
```

<a id="sym-439256"></a>

## FElectraVideoDecoderH265_Linux::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 324 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH265_Linux::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 324–427

```
327 Если (LastError.IsSet())
329   Возвращает IElectraDecoder::EDecoderError::Error
333 Если (DecodeState == EDecodeState::Draining)
335   Возвращает IElectraDecoder::EDecoderError::EndOfData
339 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
342 Если ((InInputAccessUnit.Flags & (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable)) == (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable))
344   Возвращает IElectraDecoder::EDecoderError::None
349 Если (CurrentOutput.IsValid())
351   Возвращает IElectraDecoder::EDecoderError::NoBuffer
355 Если (bNewDecoderRequired)
357   Вызывает InternalDecoderDestroy()
361 Если (!DecoderInstance.IsValid() && !InternalDecoderCreate(InAdditionalOptions))
363   Возвращает IElectraDecoder::EDecoderError::Error
367 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
369   Объявляет — uint8* Temp = nullptr;
370   Объявляет — ILibavDecoderVideoCommon::FInputAU DecAU;
373   Записывает в DecAU.DataSize значение InInputAccessUnit.DataSize
374   Если ((InInputAccessUnit.Flags & EElectraDecoderFlags::IsSyncSample) != EElectraDecoderFlags::None)
376     Записывает в CurrentSPS значение GetSPSFromOptions(InAdditionalOptions)
377     Если (!CurrentSPS.IsValid())
379       Вызывает PostError(0, TEXT("Failed to parse video SPS"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
380       Возвращает IElectraDecoder::EDecoderError::Error
383     Объявляет — TArray<uint8> CSD = ElectraDecodersUtil::GetVariantValueUInt8Array(InAdditionalOptions, TEXT("csd"));
384     Записывает в Temp значение (uint8*)FMemory::Malloc(DecAU.DataSize + CSD.Num())
385     Вызывает FMemory::Memcpy(Temp, CSD.GetData(), CSD.Num())
386     Вызывает FMemory::Memcpy(Temp + CSD.Num(), InInputAccessUnit.Data, InInputAccessUnit.DataSize)
387     Обновляет DecAU.DataSize операцией += с CSD.Num()
388     Записывает в DecAU.Data значение Temp
390   Иначе
392     Записывает в DecAU.Data значение InInputAccessUnit.Data
395   Записывает в DecAU.DTS значение InInputAccessUnit.DTS.GetTicks()
396   Записывает в DecAU.UserValue значение DecAU.PTS = InInputAccessUnit.PTS.GetTicks()
397   Записывает в DecAU.Duration значение InInputAccessUnit.Duration.GetTicks()
398   Записывает в DecAU.Flags значение 0
399   Объявляет — ILibavDecoder::EDecoderError Result = DecoderInstance->DecodeAccessUnit(DecAU);
400   Вызывает FMemory::Free(Temp)
401   Если (Result == ILibavDecoder::EDecoderError::None)
404     Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In(new FDecoderInput);
405     Записывает в In->AdditionalOptions значение InAdditionalOptions
406     Записывает в In->AccessUnit значение InInputAccessUnit
407     Записывает в In->bDropOutput значение (InInputAccessUnit.Flags & EElectraDecoderFlags::DoNotOutput) == EElectraDecoderFlags::DoNotOutput
408     Записывает в In->SPS значение CurrentSPS
411     Записывает в In->AccessUnit.Data значение nullptr
412     Записывает в In->AccessUnit.DataSize значение 0
413     Вызывает InDecoderInput.Emplace(MoveTemp(In))
414     Вызывает InDecoderInput.Sort([](const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e2) { return e1->AccessUnit.PTS < e2->AccessUnit.PTS; })
418     Возвращает IElectraDecoder::EDecoderError::None
420   Иначе
422     Вызывает PostError(DecoderInstance->GetLastLibraryError(), TEXT("Failed to decode video frame"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
423     Возвращает IElectraDecoder::EDecoderError::Error
426 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439257"></a>

## FElectraVideoDecoderH265_Linux::DecodeAccessUnit::__anon0687118c0102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 415 · function

```
FElectraVideoDecoderH265_Linux::DecodeAccessUnit::__anon0687118c0102(const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e2)
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — []
416 Возвращает e1->AccessUnit.PTS < e2->AccessUnit.PTS
```

<a id="sym-439258"></a>

## FElectraVideoDecoderH265_Linux::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 429 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH265_Linux::SendEndOfData()
```

AST · строки 429–450

```
432 Если (LastError.IsSet())
434   Возвращает IElectraDecoder::EDecoderError::Error
438 Если (DecodeState == EDecodeState::Draining)
440   Возвращает IElectraDecoder::EDecoderError::EndOfData
444 Если (DecoderInstance.IsValid())
446   Вызывает DecoderInstance->SendEndOfData()
447   Записывает в DecodeState значение EDecodeState::Draining
449 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439259"></a>

## FElectraVideoDecoderH265_Linux::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 452 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderH265_Linux::Flush()
```

AST · строки 452–469

```
455 Если (LastError.IsSet())
457   Возвращает IElectraDecoder::EDecoderError::Error
459 Если (DecoderInstance.IsValid())
461   Вызывает InternalDecoderDestroy()
463 Вызывает InDecoderInput.Empty()
464 Вызывает CurrentOutput.Reset()
465 Вызывает CurrentSPS.Reset()
466 Записывает в bNewDecoderRequired значение false
467 Записывает в DecodeState значение EDecodeState::Decoding
468 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439260"></a>

## FElectraVideoDecoderH265_Linux::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 471 · function

```
IElectraDecoder::EOutputStatus FElectraVideoDecoderH265_Linux::HaveOutput()
```

AST · строки 471–509

```
474 Если (LastError.IsSet())
476   Возвращает IElectraDecoder::EOutputStatus::Error
479 Если (CurrentOutput.IsValid())
481   Возвращает IElectraDecoder::EOutputStatus::Available
484 Если (bNewDecoderRequired || !DecoderInstance.IsValid())
486   Возвращает IElectraDecoder::EOutputStatus::NeedInput
489 Объявляет — ILibavDecoderVideoCommon::FOutputInfo Out;
490 Выбор ветви — switch(DecoderInstance->HaveOutput(Out))
492   Ветка ILibavDecoder::EOutputStatus::Available
494     Возвращает ConvertDecoderOutput(Out) == EConvertResult::Success ? IElectraDecoder::EOutputStatus::Available : IElectraDecoder::EOutputStatus::Error
496   Ветка ILibavDecoder::EOutputStatus::EndOfData
498     Записывает в DecodeState значение EDecodeState::Decoding
499     Вызывает InDecoderInput.Empty()
500     Записывает в bNewDecoderRequired значение true
501     Возвращает IElectraDecoder::EOutputStatus::EndOfData
503   Ветка default
504   Ветка ILibavDecoder::EOutputStatus::NeedInput
506     Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-439261"></a>

## FElectraVideoDecoderH265_Linux::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 511 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderH265_Linux::GetOutput()
```

AST · строки 511–516

```
513 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
514 Вызывает CurrentOutput.Reset()
515 Возвращает Out
```

<a id="sym-439262"></a>

## FElectraVideoDecoderH265_Linux::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 518 · function

```
void FElectraVideoDecoderH265_Linux::Suspend()
```

AST · строки 518–520

```
519 Пустое тело функции.
```

<a id="sym-439263"></a>

## FElectraVideoDecoderH265_Linux::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 522 · function

```
void FElectraVideoDecoderH265_Linux::Resume()
```

AST · строки 522–524

```
523 Пустое тело функции.
```

<a id="sym-439264"></a>

## FElectraVideoDecoderH265_Linux::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 526 · function

```
bool FElectraVideoDecoderH265_Linux::PostError(int32_t ApiReturnValue,FString Message,int32 Code)
```

AST · строки 526–532

```
528 Записывает в LastError.Code значение Code
529 Записывает в LastError.SdkCode значение ApiReturnValue
530 Записывает в LastError.Message значение MoveTemp(Message)
531 Возвращает false
```

<a id="sym-439265"></a>

## FElectraVideoDecoderH265_Linux::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 534 · function

```
bool FElectraVideoDecoderH265_Linux::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 534–555

```
536 Вызывает CurrentSPS.Reset()
537 Вызывает CurrentOutput.Reset()
538 Записывает в bNewDecoderRequired значение false
540 Если (!ILibavDecoderH265::IsAvailable())
542   Возвращает PostError(0, "libavcodec does not support this video format", ERRCODE_INTERNAL_DECODER_NOT_SUPPORTED)
544 Объявляет — TMap<FString, FVariant> Options;
545 Вызывает Options.Add(TEXT("hw_priority"), FVariant(FString("cuda;vdpau;vaapi")))
546 Записывает в DecoderInstance значение ILibavDecoderH265::Create(this, Options)
547 Объявляет — int32 ErrorCode = 0;
548 Если (DecoderInstance.IsValid() && ((ErrorCode = DecoderInstance->GetLastLibraryError())==0))
550   Возвращает true
552 Вызывает InternalDecoderDestroy()
553 Вызывает PostError(ErrorCode, "libavcodec failed to open video decoder", ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
554 Возвращает false
```

<a id="sym-439266"></a>

## FElectraVideoDecoderH265_Linux::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 557 · function

```
void FElectraVideoDecoderH265_Linux::InternalDecoderDestroy()
```

AST · строки 557–564

```
559 Если (DecoderInstance.IsValid())
561   Вызывает DecoderInstance->Reset()
562   Вызывает DecoderInstance.Reset()
```

<a id="sym-439267"></a>

## FElectraVideoDecoderH265_Linux::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.cpp, строка 566 · function

```
FElectraVideoDecoderH265_Linux::EConvertResult FElectraVideoDecoderH265_Linux::ConvertDecoderOutput(const ILibavDecoderVideoCommon::FOutputInfo & OutInfo)
```

AST · строки 566–631

```
568 Если (!InDecoderInput.Num())
570   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
571   Возвращает EConvertResult::Failure
575 Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In;
576 Цикл — for(int32 nInDec=0; nInDec<InDecoderInput.Num(); ++nInDec)
578   Если (InDecoderInput[nInDec]->AccessUnit.PTS.GetTicks() == OutInfo.UserValue)
580     Записывает в In значение InDecoderInput[nInDec]
581     Вызывает InDecoderInput.RemoveAt(nInDec)
582     Выходит из ближайшего цикла или switch — break;
585 Если (!In.IsValid())
587   Вызывает PostError(0, TEXT("There is no matching decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
588   Возвращает EConvertResult::Failure
590 Если (!In->SPS.IsValid())
592   Вызывает PostError(0, TEXT("There is no SPS associated with the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
593   Возвращает EConvertResult::Failure
596 Объявляет — TSharedPtr<FElectraVideoDecoderOutputH265_Linux, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraVideoDecoderOutputH265_Linux>();
597 Записывает в NewOutput->PTS значение In->AccessUnit.PTS
598 Записывает в NewOutput->UserValue значение In->AccessUnit.UserValue
599 Записывает в NewOutput->DecodedImage значение DecoderInstance->GetOutput()
601 Записывает в NewOutput->Width значение In->SPS->GetWidth()
602 Записывает в NewOutput->Height значение In->SPS->GetHeight()
603 Записывает в NewOutput->Pitch значение NewOutput->Width
604 Записывает в NewOutput->NumBits значение 8 + In->SPS->bit_depth_luma_minus8
605 Записывает в NewOutput->PixelFormat значение 0
606 Вызывает In->SPS->GetCrop(NewOutput->Crop.Left, NewOutput->Crop.Right, NewOutput->Crop.Top, NewOutput->Crop.Bottom)
607 Вызывает In->SPS->GetAspect(NewOutput->AspectW, NewOutput->AspectH)
608 Если (NewOutput->AspectW == 0 || NewOutput->AspectH == 0)
610   Записывает в NewOutput->AspectW значение 1
611   Записывает в NewOutput->AspectH значение 1
613 Объявляет — ElectraDecodersUtil::FFractionalValue fr(In->SPS->GetTiming());
614 Если (fr.Denom)
616   Записывает в NewOutput->FrameRateN значение fr.Num
617   Записывает в NewOutput->FrameRateD значение fr.Denom
620 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("linux")))
621 Вызывает NewOutput->ExtraValues.Emplace(TEXT("decoder"), FVariant(TEXT("libavcodec")))
622 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("hevc")))
626 Если (!In->bDropOutput)
628   Записывает в CurrentOutput значение MoveTemp(NewOutput)
630 Возвращает EConvertResult::Success
```

<a id="sym-439268"></a>

## IElectraVideoDecoderH265_Linux::FSupportedConfiguration::FSupportedConfiguration

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.h, строка 12 · function

```
IElectraVideoDecoderH265_Linux::FSupportedConfiguration::FSupportedConfiguration(int32 InTier,int32 InProfile,uint32 InProfileCompatibility,int32 InLevel,int32 InFramesPerSecond,int32 InWidth,int32 InHeight,int32 InNum8x8Macroblocks)
```

AST · строки 12–14

```
13 Инициализирует — : Tier(InTier), Profile(InProfile), ProfileCompatibility(InProfileCompatibility), Level(InLevel), FramesPerSecond(InFramesPerSecond), Width(InWidth), Height(InHeight), Num8x8Macroblocks(InNum8x8Macroblocks)
14 Пустое тело функции.
```

<a id="sym-439269"></a>

## IElectraVideoDecoderH265_Linux::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.h, строка 25 · prototype

```
void IElectraVideoDecoderH265_Linux::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

[Разбор связанной реализации](symbols-0440.md#sym-439244)

<a id="sym-439270"></a>

## IElectraVideoDecoderH265_Linux::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.h, строка 27 · prototype

```
void IElectraVideoDecoderH265_Linux::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439245)

<a id="sym-439271"></a>

## IElectraVideoDecoderH265_Linux::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.h, строка 28 · prototype

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderH265_Linux::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439246)

<a id="sym-439272"></a>

## IElectraVideoDecoderH265_Linux::~IElectraVideoDecoderH265_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/h265/VideoDecoderH265_Linux.h, строка 30 · prototype

```
IElectraVideoDecoderH265_Linux::~IElectraVideoDecoderH265_Linux()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439273"></a>

## FVPxVideoDecoderFactoryLinux::~FVPxVideoDecoderFactoryLinux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VPx_VideoDecoder_Linux.cpp, строка 17 · function

```
FVPxVideoDecoderFactoryLinux::~FVPxVideoDecoderFactoryLinux()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-439274"></a>

## FVPxVideoDecoderFactoryLinux::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VPx_VideoDecoder_Linux.cpp, строка 20 · function

```
void FVPxVideoDecoderFactoryLinux::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление IElectraVideoDecoderVPx_Linux::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает IElectraVideoDecoderVPx_Linux::GetConfigurationOptions(OutOptions)
```

<a id="sym-439275"></a>

## FVPxVideoDecoderFactoryLinux::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VPx_VideoDecoder_Linux.cpp, строка 25 · function

```
int32 FVPxVideoDecoderFactoryLinux::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 25–51

```
28 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
30   Возвращает 0
32 Если ((InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('v','p','0','8') && InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('v','p','0','9')) || (InCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('v','p','0','8') && !ILibavDecoderVP8::IsAvailable()) || (InCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('v','p','0','9') && !ILibavDecoderVP9::IsAvailable()))
36   Возвращает 0
38 Объявляет — const Electra::FCodecTypeFormat::FVideo& vid = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
39 Объявляет — const uint32 Width = vid.Width;
40 Объявляет — const uint32 Height = vid.Height;
42 Если ((Width && Width < 128) || (Height && Height < 128))
44   Возвращает 0
46 Иначе
46   Если ((Width && Width > 8192) || (Height && Height > 8192))
48     Возвращает 0
50 Возвращает 5
```

<a id="sym-439276"></a>

## FVPxVideoDecoderFactoryLinux::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VPx_VideoDecoder_Linux.cpp, строка 53 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FVPxVideoDecoderFactoryLinux::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 53–56

```
55 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? IElectraVideoDecoderVPx_Linux::Create(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-439277"></a>

## FVPxVideoDecoderFactoryLinux::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VPx_VideoDecoder_Linux.cpp, строка 59 · function

```
const IProviderInformation & FVPxVideoDecoderFactoryLinux::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 59–60

```
60 Возвращает *this
```

<a id="sym-439278"></a>

## FVPxVideoDecoderFactoryLinux::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VPx_VideoDecoder_Linux.cpp, строка 61 · function

```
FString FVPxVideoDecoderFactoryLinux::GetName() const
```

AST · строки 61–62

```
62 Возвращает FString(TEXT("libav"))
```

<a id="sym-439279"></a>

## FVPxVideoDecoderFactoryLinux::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VPx_VideoDecoder_Linux.cpp, строка 63 · function

```
FString FVPxVideoDecoderFactoryLinux::GetVersion() const
```

AST · строки 63–64

```
64 Возвращает (FString())
```

<a id="sym-439280"></a>

## FVPxVideoDecoderFactoryLinux::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VPx_VideoDecoder_Linux.cpp, строка 65 · function

```
FString FVPxVideoDecoderFactoryLinux::GetImplementation() const
```

AST · строки 65–66

```
66 Возвращает (FString())
```

<a id="sym-439281"></a>

## FVPxVideoDecoderFactoryLinux::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VPx_VideoDecoder_Linux.cpp, строка 67 · function

```
FString FVPxVideoDecoderFactoryLinux::GetVendor() const
```

AST · строки 67–68

```
68 Возвращает (FString())
```

<a id="sym-439282"></a>

## FVPxVideoDecoderLinux::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VPx_VideoDecoder_Linux.cpp, строка 72 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FVPxVideoDecoderLinux::CreateFactory()
```

AST · строки 72–75

```
74 Возвращает MakeShared<FVPxVideoDecoderFactoryLinux, ESPMode::ThreadSafe>()
```

<a id="sym-439283"></a>

## FVPxVideoDecoderLinux::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VPx_VideoDecoder_Linux.h, строка 12 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FVPxVideoDecoderLinux::CreateFactory()
```

[Разбор связанной реализации](symbols-0440.md#sym-439282)

<a id="sym-439284"></a>

## FElectraVideoDecoderOutputVPx_Linux::~FElectraVideoDecoderOutputVPx_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 28 · function

```
FElectraVideoDecoderOutputVPx_Linux::~FElectraVideoDecoderOutputVPx_Linux()
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-439285"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 31 · function

```
FTimespan FElectraVideoDecoderOutputVPx_Linux::GetPTS() const
```

AST · строки 31–32

```
32 Возвращает PTS
```

<a id="sym-439286"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 33 · function

```
uint64 FElectraVideoDecoderOutputVPx_Linux::GetUserValue() const
```

AST · строки 33–34

```
34 Возвращает UserValue
```

<a id="sym-439287"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 36 · function

```
EOutputType FElectraVideoDecoderOutputVPx_Linux::GetOutputType() const
```

AST · строки 36–37

```
37 Возвращает EOutputType::Output
```

<a id="sym-439288"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 38 · function

```
int32 FElectraVideoDecoderOutputVPx_Linux::GetWidth() const
```

AST · строки 38–39

```
39 Возвращает Width - Crop.Left - Crop.Right
```

<a id="sym-439289"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 40 · function

```
int32 FElectraVideoDecoderOutputVPx_Linux::GetHeight() const
```

AST · строки 40–41

```
41 Возвращает Height - Crop.Top - Crop.Bottom
```

<a id="sym-439290"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetDecodedWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 42 · function

```
int32 FElectraVideoDecoderOutputVPx_Linux::GetDecodedWidth() const
```

AST · строки 42–43

```
43 Возвращает Width
```

<a id="sym-439291"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetDecodedHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 44 · function

```
int32 FElectraVideoDecoderOutputVPx_Linux::GetDecodedHeight() const
```

AST · строки 44–45

```
45 Возвращает Height
```

<a id="sym-439292"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetCropValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 46 · function

```
FElectraVideoDecoderOutputCropValues FElectraVideoDecoderOutputVPx_Linux::GetCropValues() const
```

AST · строки 46–47

```
47 Возвращает Crop
```

<a id="sym-439293"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetAspectRatioW

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 48 · function

```
int32 FElectraVideoDecoderOutputVPx_Linux::GetAspectRatioW() const
```

AST · строки 48–49

```
49 Возвращает AspectW
```

<a id="sym-439294"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetAspectRatioH

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 50 · function

```
int32 FElectraVideoDecoderOutputVPx_Linux::GetAspectRatioH() const
```

AST · строки 50–51

```
51 Возвращает AspectH
```

<a id="sym-439295"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetFrameRateNumerator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 52 · function

```
int32 FElectraVideoDecoderOutputVPx_Linux::GetFrameRateNumerator() const
```

AST · строки 52–53

```
53 Возвращает FrameRateN
```

<a id="sym-439296"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetFrameRateDenominator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 54 · function

```
int32 FElectraVideoDecoderOutputVPx_Linux::GetFrameRateDenominator() const
```

AST · строки 54–55

```
55 Возвращает FrameRateD
```

<a id="sym-439297"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetNumberOfBits

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 56 · function

```
int32 FElectraVideoDecoderOutputVPx_Linux::GetNumberOfBits() const
```

AST · строки 56–57

```
57 Возвращает NumBits
```

<a id="sym-439298"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetExtraValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 58 · function

```
void FElectraVideoDecoderOutputVPx_Linux::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Выполняет присваивание OutExtraValues из ExtraValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–59

```
59 Записывает в OutExtraValues значение ExtraValues
```

<a id="sym-439299"></a>

## FElectraVideoDecoderOutputVPx_Linux::GetPlatformOutputHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 60 · function

```
void * FElectraVideoDecoderOutputVPx_Linux::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

AST · строки 60–67

```
62 Если (InTypeOfHandle == EElectraDecoderPlatformOutputHandleType::LibavDecoderDecodedImage)
64   Возвращает DecodedImage.Get()
66 Возвращает nullptr
```

<a id="sym-439300"></a>

## FElectraVideoDecoderOutputVPx_Linux::CopyPlatformImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 68 · function

```
IElectraDecoderVideoOutput::EImageCopyResult FElectraVideoDecoderOutputVPx_Linux::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

AST · строки 68–69

```
69 Возвращает IElectraDecoderVideoOutput::EImageCopyResult::NotSupported
```

<a id="sym-439301"></a>

## FElectraVideoDecoderVPx_Linux::FElectraVideoDecoderVPx_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 95 · prototype

```
FElectraVideoDecoderVPx_Linux::FElectraVideoDecoderVPx_Linux(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439323)

<a id="sym-439302"></a>

## FElectraVideoDecoderVPx_Linux::~FElectraVideoDecoderVPx_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 96 · prototype

```
FElectraVideoDecoderVPx_Linux::~FElectraVideoDecoderVPx_Linux()
```

[Разбор связанной реализации](symbols-0440.md#sym-439324)

<a id="sym-439303"></a>

## FElectraVideoDecoderVPx_Linux::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 98 · function

```
IElectraDecoder::EType FElectraVideoDecoderVPx_Linux::GetType() const
```

AST · строки 98–99

```
99 Возвращает IElectraDecoder::EType::Video
```

<a id="sym-439304"></a>

## FElectraVideoDecoderVPx_Linux::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 101 · prototype

```
void FElectraVideoDecoderVPx_Linux::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439325)

<a id="sym-439305"></a>

## FElectraVideoDecoderVPx_Linux::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 103 · prototype

```
FError FElectraVideoDecoderVPx_Linux::GetError() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439326)

<a id="sym-439306"></a>

## FElectraVideoDecoderVPx_Linux::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 105 · prototype

```
void FElectraVideoDecoderVPx_Linux::Close()
```

[Разбор связанной реализации](symbols-0440.md#sym-439327)

<a id="sym-439307"></a>

## FElectraVideoDecoderVPx_Linux::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 106 · prototype

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderVPx_Linux::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439329)

<a id="sym-439308"></a>

## FElectraVideoDecoderVPx_Linux::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 107 · prototype

```
bool FElectraVideoDecoderVPx_Linux::ResetToCleanStart()
```

[Разбор связанной реализации](symbols-0440.md#sym-439328)

<a id="sym-439309"></a>

## FElectraVideoDecoderVPx_Linux::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 109 · prototype

```
EDecoderError FElectraVideoDecoderVPx_Linux::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439330)

<a id="sym-439310"></a>

## FElectraVideoDecoderVPx_Linux::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 110 · prototype

```
EDecoderError FElectraVideoDecoderVPx_Linux::SendEndOfData()
```

[Разбор связанной реализации](symbols-0440.md#sym-439332)

<a id="sym-439311"></a>

## FElectraVideoDecoderVPx_Linux::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 111 · prototype

```
EDecoderError FElectraVideoDecoderVPx_Linux::Flush()
```

[Разбор связанной реализации](symbols-0440.md#sym-439333)

<a id="sym-439312"></a>

## FElectraVideoDecoderVPx_Linux::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 112 · prototype

```
EOutputStatus FElectraVideoDecoderVPx_Linux::HaveOutput()
```

[Разбор связанной реализации](symbols-0440.md#sym-439334)

<a id="sym-439313"></a>

## FElectraVideoDecoderVPx_Linux::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 113 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderVPx_Linux::GetOutput()
```

[Разбор связанной реализации](symbols-0440.md#sym-439335)

<a id="sym-439314"></a>

## FElectraVideoDecoderVPx_Linux::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 115 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraVideoDecoderVPx_Linux::CreateBitstreamProcessor()
```

AST · строки 115–120

```
117 Объявляет — TMap<FString, FVariant> DecoderFeatures;
118 Вызывает GetFeatures(DecoderFeatures)
119 Возвращает FElectraDecoderBitstreamProcessorVPx::Create(DecoderFeatures, InitialCodecFormat, InitialCreationOptions)
```

<a id="sym-439315"></a>

## FElectraVideoDecoderVPx_Linux::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 122 · prototype

```
void FElectraVideoDecoderVPx_Linux::Suspend()
```

[Разбор связанной реализации](symbols-0440.md#sym-439336)

<a id="sym-439316"></a>

## FElectraVideoDecoderVPx_Linux::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 123 · prototype

```
void FElectraVideoDecoderVPx_Linux::Resume()
```

[Разбор связанной реализации](symbols-0440.md#sym-439337)

<a id="sym-439317"></a>

## FElectraVideoDecoderVPx_Linux::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 149 · prototype

```
bool FElectraVideoDecoderVPx_Linux::PostError(int32_t ApiReturnValue,FString Message,int32 Code)
```

[Разбор связанной реализации](symbols-0440.md#sym-439338)

<a id="sym-439318"></a>

## FElectraVideoDecoderVPx_Linux::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 151 · prototype

```
bool FElectraVideoDecoderVPx_Linux::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439339)

<a id="sym-439319"></a>

## FElectraVideoDecoderVPx_Linux::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 152 · prototype

```
void FElectraVideoDecoderVPx_Linux::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-0440.md#sym-439340)

<a id="sym-439320"></a>

## FElectraVideoDecoderVPx_Linux::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 159 · prototype

```
EConvertResult FElectraVideoDecoderVPx_Linux::ConvertDecoderOutput(const ILibavDecoderVideoCommon::FOutputInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0440.md#sym-439341)

<a id="sym-439321"></a>

## IElectraVideoDecoderVPx_Linux::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 176 · function

```
void IElectraVideoDecoderVPx_Linux::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 176–182

```
178 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)8))
180 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(true))
181 Вызывает OutOptions.Emplace(IElectraDecoderFeature::SupportsDroppingOutput, FVariant(true))
```

<a id="sym-439322"></a>

## IElectraVideoDecoderVPx_Linux::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 184 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderVPx_Linux::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 184–188

```
186 Объявляет — TSharedPtr<FElectraVideoDecoderVPx_Linux, ESPMode::ThreadSafe> New = MakeShared<FElectraVideoDecoderVPx_Linux>(InCodecFormat, InAdditionalOptions);
187 Возвращает New
```

<a id="sym-439323"></a>

## FElectraVideoDecoderVPx_Linux::FElectraVideoDecoderVPx_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 190 · function

```
FElectraVideoDecoderVPx_Linux::FElectraVideoDecoderVPx_Linux(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 190–195

```
191 Инициализирует — : InitialCodecFormat(InCodecFormat) , InitialCreationOptions(InAdditionalOptions)
194 Записывает в ActiveCodec значение InitialCodecFormat.FourCC == ElectraDecodersUtil::Make4CC('v','p','0','9') ? ECodec::VP9 : ECodec::VP8
```

<a id="sym-439324"></a>

## FElectraVideoDecoderVPx_Linux::~FElectraVideoDecoderVPx_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 197 · function

```
FElectraVideoDecoderVPx_Linux::~FElectraVideoDecoderVPx_Linux()
```

AST · строки 197–203

```
200 Вызывает check(LastError.Code == ERRCODE_INTERNAL_ALREADY_CLOSED)
202 Вызывает Close()
```

<a id="sym-439325"></a>

## FElectraVideoDecoderVPx_Linux::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 205 · function

```
void FElectraVideoDecoderVPx_Linux::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Передаёт управление GetConfigurationOptions с аргументами OutFeatures. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает GetConfigurationOptions(OutFeatures)
```

<a id="sym-439326"></a>

## FElectraVideoDecoderVPx_Linux::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 210 · function

```
IElectraDecoder::FError FElectraVideoDecoderVPx_Linux::GetError() const
```

AST · строки 210–213

```
212 Возвращает LastError
```

<a id="sym-439327"></a>

## FElectraVideoDecoderVPx_Linux::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 215 · function

```
void FElectraVideoDecoderVPx_Linux::Close()
```

AST · строки 215–220

```
217 Вызывает ResetToCleanStart()
219 Вызывает PostError(0, TEXT("Already closed"), ERRCODE_INTERNAL_ALREADY_CLOSED)
```

<a id="sym-439328"></a>

## FElectraVideoDecoderVPx_Linux::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 222 · function

```
bool FElectraVideoDecoderVPx_Linux::ResetToCleanStart()
```

AST · строки 222–231

```
224 Вызывает InternalDecoderDestroy()
226 Вызывает InDecoderInput.Empty()
227 Вызывает CurrentOutput.Reset()
228 Записывает в bNewDecoderRequired значение false
229 Записывает в DecodeState значение EDecodeState::Decoding
230 Возвращает !LastError.IsSet()
```

<a id="sym-439329"></a>

## FElectraVideoDecoderVPx_Linux::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 233 · function

```
IElectraDecoder::ECSDCompatibility FElectraVideoDecoderVPx_Linux::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

AST · строки 233–246

```
238 Если (!DecoderInstance.IsValid())
240   Возвращает IElectraDecoder::ECSDCompatibility::Compatible
245 Возвращает IElectraDecoder::ECSDCompatibility::Compatible
```

<a id="sym-439330"></a>

## FElectraVideoDecoderVPx_Linux::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 248 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderVPx_Linux::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 248–350

```
251 Если (LastError.IsSet())
253   Возвращает IElectraDecoder::EDecoderError::Error
257 Если (DecodeState == EDecodeState::Draining)
259   Возвращает IElectraDecoder::EDecoderError::EndOfData
263 Вызывает check((InInputAccessUnit.Flags & EElectraDecoderFlags::InitCSDOnly) == EElectraDecoderFlags::None)
266 Если ((InInputAccessUnit.Flags & (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable)) == (EElectraDecoderFlags::DoNotOutput | EElectraDecoderFlags::IsDiscardable))
268   Возвращает IElectraDecoder::EDecoderError::None
273 Если (CurrentOutput.IsValid())
275   Возвращает IElectraDecoder::EDecoderError::NoBuffer
279 Если (bNewDecoderRequired)
281   Вызывает InternalDecoderDestroy()
285 Если (!DecoderInstance.IsValid() && !InternalDecoderCreate(InAdditionalOptions))
287   Возвращает IElectraDecoder::EDecoderError::Error
291 Если (InInputAccessUnit.Data && InInputAccessUnit.DataSize)
293   Объявляет — int32 NumBits = 8;
294   Если (ActiveCodec == ECodec::VP9)
296     Объявляет — ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader Hdr;
297     Если (!ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader(Hdr, InInputAccessUnit.Data, InInputAccessUnit.DataSize))
299       Вызывает PostError(0, TEXT("Failed to validate VP9 bitstream header"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
300       Возвращает IElectraDecoder::EDecoderError::Error
302     Записывает в NumBits значение Hdr.GetBitDepth()
304   Иначе
306     Объявляет — ElectraDecodersUtil::VPxVideo::FVP8UncompressedHeader Hdr;
307     Если (!ElectraDecodersUtil::VPxVideo::ParseVP8UncompressedHeader(Hdr, InInputAccessUnit.Data, InInputAccessUnit.DataSize))
309       Вызывает PostError(0, TEXT("Failed to validate VP8 bitstream header"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
310       Возвращает IElectraDecoder::EDecoderError::Error
314   Объявляет — uint8* Temp = nullptr;
315   Объявляет — ILibavDecoderVideoCommon::FInputAU DecAU;
316   Записывает в DecAU.DataSize значение InInputAccessUnit.DataSize
317   Записывает в DecAU.Data значение InInputAccessUnit.Data
318   Записывает в DecAU.DTS значение InInputAccessUnit.DTS.GetTicks()
319   Записывает в DecAU.UserValue значение DecAU.PTS = InInputAccessUnit.PTS.GetTicks()
320   Записывает в DecAU.Duration значение InInputAccessUnit.Duration.GetTicks()
321   Записывает в DecAU.Flags значение 0
322   Объявляет — ILibavDecoder::EDecoderError Result = DecoderInstance->DecodeAccessUnit(DecAU);
323   Вызывает FMemory::Free(Temp)
324   Если (Result == ILibavDecoder::EDecoderError::None)
327     Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In(new FDecoderInput);
328     Записывает в In->AdditionalOptions значение InAdditionalOptions
329     Записывает в In->AccessUnit значение InInputAccessUnit
330     Записывает в In->bDropOutput значение (InInputAccessUnit.Flags & EElectraDecoderFlags::DoNotOutput) == EElectraDecoderFlags::DoNotOutput
331     Записывает в In->NumBits значение NumBits
334     Записывает в In->AccessUnit.Data значение nullptr
335     Записывает в In->AccessUnit.DataSize значение 0
336     Вызывает InDecoderInput.Emplace(MoveTemp(In))
337     Вызывает InDecoderInput.Sort([](const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e2) { return e1->AccessUnit.PTS < e2->AccessUnit.PTS; })
341     Возвращает IElectraDecoder::EDecoderError::None
343   Иначе
345     Вызывает PostError(DecoderInstance->GetLastLibraryError(), TEXT("Failed to decode video frame"), ERRCODE_INTERNAL_FAILED_TO_DECODE_INPUT)
346     Возвращает IElectraDecoder::EDecoderError::Error
349 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439331"></a>

## FElectraVideoDecoderVPx_Linux::DecodeAccessUnit::__anona6d6a77e0102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 338 · function

```
FElectraVideoDecoderVPx_Linux::DecodeAccessUnit::__anona6d6a77e0102(const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e1, const TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe>& e2)
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — []
339 Возвращает e1->AccessUnit.PTS < e2->AccessUnit.PTS
```

<a id="sym-439332"></a>

## FElectraVideoDecoderVPx_Linux::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 352 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderVPx_Linux::SendEndOfData()
```

AST · строки 352–373

```
355 Если (LastError.IsSet())
357   Возвращает IElectraDecoder::EDecoderError::Error
361 Если (DecodeState == EDecodeState::Draining)
363   Возвращает IElectraDecoder::EDecoderError::EndOfData
367 Если (DecoderInstance.IsValid())
369   Вызывает DecoderInstance->SendEndOfData()
370   Записывает в DecodeState значение EDecodeState::Draining
372 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439333"></a>

## FElectraVideoDecoderVPx_Linux::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 375 · function

```
IElectraDecoder::EDecoderError FElectraVideoDecoderVPx_Linux::Flush()
```

AST · строки 375–391

```
378 Если (LastError.IsSet())
380   Возвращает IElectraDecoder::EDecoderError::Error
382 Если (DecoderInstance.IsValid())
384   Вызывает InternalDecoderDestroy()
386 Вызывает InDecoderInput.Empty()
387 Вызывает CurrentOutput.Reset()
388 Записывает в bNewDecoderRequired значение false
389 Записывает в DecodeState значение EDecodeState::Decoding
390 Возвращает IElectraDecoder::EDecoderError::None
```

<a id="sym-439334"></a>

## FElectraVideoDecoderVPx_Linux::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 393 · function

```
IElectraDecoder::EOutputStatus FElectraVideoDecoderVPx_Linux::HaveOutput()
```

AST · строки 393–431

```
396 Если (LastError.IsSet())
398   Возвращает IElectraDecoder::EOutputStatus::Error
401 Если (CurrentOutput.IsValid())
403   Возвращает IElectraDecoder::EOutputStatus::Available
406 Если (bNewDecoderRequired || !DecoderInstance.IsValid())
408   Возвращает IElectraDecoder::EOutputStatus::NeedInput
411 Объявляет — ILibavDecoderVideoCommon::FOutputInfo Out;
412 Выбор ветви — switch(DecoderInstance->HaveOutput(Out))
414   Ветка ILibavDecoder::EOutputStatus::Available
416     Возвращает ConvertDecoderOutput(Out) == EConvertResult::Success ? IElectraDecoder::EOutputStatus::Available : IElectraDecoder::EOutputStatus::Error
418   Ветка ILibavDecoder::EOutputStatus::EndOfData
420     Записывает в DecodeState значение EDecodeState::Decoding
421     Вызывает InDecoderInput.Empty()
422     Записывает в bNewDecoderRequired значение true
423     Возвращает IElectraDecoder::EOutputStatus::EndOfData
425   Ветка default
426   Ветка ILibavDecoder::EOutputStatus::NeedInput
428     Возвращает IElectraDecoder::EOutputStatus::NeedInput
```

<a id="sym-439335"></a>

## FElectraVideoDecoderVPx_Linux::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 433 · function

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> FElectraVideoDecoderVPx_Linux::GetOutput()
```

AST · строки 433–438

```
435 Объявляет — TSharedPtr<IElectraDecoderOutput, ESPMode::ThreadSafe> Out = CurrentOutput;
436 Вызывает CurrentOutput.Reset()
437 Возвращает Out
```

<a id="sym-439336"></a>

## FElectraVideoDecoderVPx_Linux::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 440 · function

```
void FElectraVideoDecoderVPx_Linux::Suspend()
```

AST · строки 440–442

```
441 Пустое тело функции.
```

<a id="sym-439337"></a>

## FElectraVideoDecoderVPx_Linux::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 444 · function

```
void FElectraVideoDecoderVPx_Linux::Resume()
```

AST · строки 444–446

```
445 Пустое тело функции.
```

<a id="sym-439338"></a>

## FElectraVideoDecoderVPx_Linux::PostError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 448 · function

```
bool FElectraVideoDecoderVPx_Linux::PostError(int32_t ApiReturnValue,FString Message,int32 Code)
```

AST · строки 448–454

```
450 Записывает в LastError.Code значение Code
451 Записывает в LastError.SdkCode значение ApiReturnValue
452 Записывает в LastError.Message значение MoveTemp(Message)
453 Возвращает false
```

<a id="sym-439339"></a>

## FElectraVideoDecoderVPx_Linux::InternalDecoderCreate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 456 · function

```
bool FElectraVideoDecoderVPx_Linux::InternalDecoderCreate(const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 456–487

```
458 Вызывает CurrentOutput.Reset()
459 Записывает в bNewDecoderRequired значение false
461 Объявляет — TMap<FString, FVariant> Options;
462 Вызывает Options.Add(TEXT("hw_priority"), FVariant(FString("cuda;vdpau;vaapi")))
463 Если (ActiveCodec == ECodec::VP8)
465   Если (!ILibavDecoderVP8::IsAvailable())
467     Возвращает PostError(0, "libavcodec does not support this video format", ERRCODE_INTERNAL_DECODER_NOT_SUPPORTED)
469   Записывает в DecoderInstance значение ILibavDecoderVP8::Create(this, Options)
471 Иначе
473   Если (!ILibavDecoderVP9::IsAvailable())
475     Возвращает PostError(0, "libavcodec does not support this video format", ERRCODE_INTERNAL_DECODER_NOT_SUPPORTED)
477   Записывает в DecoderInstance значение ILibavDecoderVP9::Create(this, Options)
479 Объявляет — int32 ErrorCode = 0;
480 Если (DecoderInstance.IsValid() && ((ErrorCode = DecoderInstance->GetLastLibraryError())==0))
482   Возвращает true
484 Вызывает InternalDecoderDestroy()
485 Вызывает PostError(ErrorCode, "libavcodec failed to open video decoder", ERRCODE_INTERNAL_COULD_NOT_CREATE_DECODER)
486 Возвращает false
```

<a id="sym-439340"></a>

## FElectraVideoDecoderVPx_Linux::InternalDecoderDestroy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 489 · function

```
void FElectraVideoDecoderVPx_Linux::InternalDecoderDestroy()
```

AST · строки 489–496

```
491 Если (DecoderInstance.IsValid())
493   Вызывает DecoderInstance->Reset()
494   Вызывает DecoderInstance.Reset()
```

<a id="sym-439341"></a>

## FElectraVideoDecoderVPx_Linux::ConvertDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.cpp, строка 498 · function

```
FElectraVideoDecoderVPx_Linux::EConvertResult FElectraVideoDecoderVPx_Linux::ConvertDecoderOutput(const ILibavDecoderVideoCommon::FOutputInfo & OutInfo)
```

AST · строки 498–547

```
500 Если (!InDecoderInput.Num())
502   Вызывает PostError(0, TEXT("There is no pending decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
503   Возвращает EConvertResult::Failure
507 Объявляет — TSharedPtr<FDecoderInput, ESPMode::NotThreadSafe> In;
508 Цикл — for(int32 nInDec=0; nInDec<InDecoderInput.Num(); ++nInDec)
510   Если (InDecoderInput[nInDec]->AccessUnit.PTS.GetTicks() == OutInfo.UserValue)
512     Записывает в In значение InDecoderInput[nInDec]
513     Вызывает InDecoderInput.RemoveAt(nInDec)
514     Выходит из ближайшего цикла или switch — break;
517 Если (!In.IsValid())
519   Вызывает PostError(0, TEXT("There is no matching decoder input for the decoded output!"), ERRCODE_INTERNAL_FAILED_TO_CONVERT_OUTPUT_SAMPLE)
520   Возвращает EConvertResult::Failure
523 Объявляет — TSharedPtr<FElectraVideoDecoderOutputVPx_Linux, ESPMode::ThreadSafe> NewOutput = MakeShared<FElectraVideoDecoderOutputVPx_Linux>();
524 Записывает в NewOutput->PTS значение In->AccessUnit.PTS
525 Записывает в NewOutput->UserValue значение In->AccessUnit.UserValue
526 Записывает в NewOutput->DecodedImage значение DecoderInstance->GetOutput()
528 Записывает в NewOutput->Width значение OutInfo.Width
529 Записывает в NewOutput->Height значение OutInfo.Height
530 Записывает в NewOutput->Pitch значение NewOutput->Width
531 Записывает в NewOutput->NumBits значение In->NumBits
532 Записывает в NewOutput->PixelFormat значение 0
533 Записывает в NewOutput->AspectW значение 1
534 Записывает в NewOutput->AspectH значение 1
536 Вызывает NewOutput->ExtraValues.Emplace(TEXT("platform"), FVariant(TEXT("linux")))
537 Вызывает NewOutput->ExtraValues.Emplace(TEXT("decoder"), FVariant(TEXT("libavcodec")))
538 Вызывает NewOutput->ExtraValues.Emplace(TEXT("codec"), FVariant(TEXT("vpx")))
542 Если (!In->bDropOutput)
544   Записывает в CurrentOutput значение MoveTemp(NewOutput)
546 Возвращает EConvertResult::Success
```

<a id="sym-439342"></a>

## IElectraVideoDecoderVPx_Linux::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.h, строка 11 · prototype

```
void IElectraVideoDecoderVPx_Linux::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439321)

<a id="sym-439343"></a>

## IElectraVideoDecoderVPx_Linux::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.h, строка 12 · prototype

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> IElectraVideoDecoderVPx_Linux::Create(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439322)

<a id="sym-439344"></a>

## IElectraVideoDecoderVPx_Linux::~IElectraVideoDecoderVPx_Linux

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Linux/vpx/VideoDecoderVPx_Linux.h, строка 14 · prototype

```
IElectraVideoDecoderVPx_Linux::~IElectraVideoDecoderVPx_Linux()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439345"></a>

## FPlatformElectraDecodersNull::Startup

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/PlatformElectraDecoders.h, строка 14 · function

```
void FPlatformElectraDecodersNull::Startup()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-439346"></a>

## FPlatformElectraDecodersNull::Shutdown

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/PlatformElectraDecoders.h, строка 17 · function

```
void FPlatformElectraDecodersNull::Shutdown()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-439347"></a>

## FPlatformElectraDecodersNull::RegisterWithCodecFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/PlatformElectraDecoders.h, строка 20 · function

```
void FPlatformElectraDecodersNull::RegisterWithCodecFactory(IElectraCodecRegistry * InCodecFactoryToRegisterWith)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-439348"></a>

## FElectraDecoderBitstreamProcessorAV1::FImpl::FBitstreamInfo::~FBitstreamInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 16 · prototype

```
FElectraDecoderBitstreamProcessorAV1::FImpl::FBitstreamInfo::~FBitstreamInfo()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439349"></a>

## FElectraDecoderBitstreamProcessorAV1::FImpl::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 19 · function

```
void FElectraDecoderBitstreamProcessorAV1::FImpl::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties)
```

AST · строки 19–41

```
21 Если (CurrentColorimetry.IsValid() && bColorimetryChanged)
23   Записывает в bColorimetryChanged значение false
24   Объявляет — TConstArrayView<uint8> Colorimetry = MakeConstArrayView(reinterpret_cast<const uint8*>(CurrentColorimetry.Get()), sizeof(ElectraDecodersUtil::MPEG::FCommonColorimetry));
25   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::CommonColorimetry, TArray<uint8>(Colorimetry))
28 Если (CurrentMDCV.IsValid() && bMDCVChanged)
30   Записывает в bMDCVChanged значение false
31   Объявляет — TConstArrayView<uint8> Params = MakeConstArrayView(reinterpret_cast<const uint8*>(CurrentMDCV.Get()), sizeof(ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume));
32   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::SeiMasteringDisplayColorVolume, TArray<uint8>(Params))
35 Если (CurrentCLLI.IsValid() && bCLLIChanged)
37   Записывает в bCLLIChanged значение false
38   Объявляет — TConstArrayView<uint8> Params = MakeConstArrayView(reinterpret_cast<const uint8*>(CurrentCLLI.Get()), sizeof(ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info));
39   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::SeiContentLightLeveInfo, TArray<uint8>(Params))
```

<a id="sym-439350"></a>

## FElectraDecoderBitstreamProcessorAV1::FImpl::UpdateColorimetry

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 43 · function

```
void FElectraDecoderBitstreamProcessorAV1::FImpl::UpdateColorimetry(uint8 colour_primaries,uint8 transfer_characteristics,uint8 matrix_coeffs,uint8 video_full_range_flag,uint8 video_format)
```

AST · строки 43–60

```
45 Если (!CurrentColorimetry.IsValid() || CurrentColorimetry->colour_primaries != colour_primaries || CurrentColorimetry->transfer_characteristics != transfer_characteristics || CurrentColorimetry->matrix_coeffs != matrix_coeffs || CurrentColorimetry->video_full_range_flag != video_full_range_flag || CurrentColorimetry->video_format != video_format)
52   Записывает в CurrentColorimetry значение MakeShared<ElectraDecodersUtil::MPEG::FCommonColorimetry, ESPMode::ThreadSafe>()
53   Записывает в CurrentColorimetry->colour_primaries значение colour_primaries
54   Записывает в CurrentColorimetry->transfer_characteristics значение transfer_characteristics
55   Записывает в CurrentColorimetry->matrix_coeffs значение matrix_coeffs
56   Записывает в CurrentColorimetry->video_full_range_flag значение video_full_range_flag
57   Записывает в CurrentColorimetry->video_format значение video_format
58   Записывает в bColorimetryChanged значение true
```

<a id="sym-439351"></a>

## FElectraDecoderBitstreamProcessorAV1::FImpl::UpdateMDCV

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 62 · function

```
void FElectraDecoderBitstreamProcessorAV1::FImpl::UpdateMDCV(const ElectraDecodersUtil::AV1Video::FMetadata_hdr_mdvc & InMDCV)
```

AST · строки 62–82

```
64 Объявляет — ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume mdcv;
65 Записывает в mdcv.display_primaries_x[0] значение InMDCV.primary_chromaticity_x[0]
66 Записывает в mdcv.display_primaries_y[0] значение InMDCV.primary_chromaticity_y[0]
67 Записывает в mdcv.display_primaries_x[1] значение InMDCV.primary_chromaticity_x[1]
68 Записывает в mdcv.display_primaries_y[1] значение InMDCV.primary_chromaticity_y[1]
69 Записывает в mdcv.display_primaries_x[2] значение InMDCV.primary_chromaticity_x[2]
70 Записывает в mdcv.display_primaries_y[2] значение InMDCV.primary_chromaticity_y[2]
71 Записывает в mdcv.white_point_x значение InMDCV.white_point_chromaticity_x
72 Записывает в mdcv.white_point_y значение InMDCV.white_point_chromaticity_y
73 Записывает в mdcv.max_display_mastering_luminance значение InMDCV.luminance_max
74 Записывает в mdcv.min_display_mastering_luminance значение InMDCV.luminance_min
76 Если (!CurrentMDCV || *CurrentMDCV != mdcv)
78   Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume, ESPMode::ThreadSafe> NewMDCV = MakeShared<ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume, ESPMode::ThreadSafe>(mdcv);
79   Записывает в CurrentMDCV значение MoveTemp(NewMDCV)
80   Записывает в bMDCVChanged значение true
```

<a id="sym-439352"></a>

## FElectraDecoderBitstreamProcessorAV1::FImpl::UpdateCLL

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 84 · function

```
void FElectraDecoderBitstreamProcessorAV1::FImpl::UpdateCLL(const ElectraDecodersUtil::AV1Video::FMetadata_hdr_cll & InCLL)
```

AST · строки 84–95

```
86 Объявляет — ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info cll;
87 Записывает в cll.max_content_light_level значение InCLL.max_cll
88 Записывает в cll.max_pic_average_light_level значение InCLL.max_fall
89 Если (!CurrentCLLI || *CurrentCLLI != cll)
91   Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info, ESPMode::ThreadSafe> NewCLL = MakeShared<ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info, ESPMode::ThreadSafe>(cll);
92   Записывает в CurrentCLLI значение MoveTemp(NewCLL)
93   Записывает в bCLLIChanged значение true
```

<a id="sym-439353"></a>

## FElectraDecoderBitstreamProcessorAV1::FImpl::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 97 · function

```
void FElectraDecoderBitstreamProcessorAV1::FImpl::Clear()
```

AST · строки 97–106

```
99 Вызывает CurrentColorimetry.Reset()
100 Вызывает CurrentMDCV.Reset()
101 Вызывает CurrentCLLI.Reset()
102 Записывает в bColorimetryChanged значение false
103 Записывает в bMDCVChanged значение false
104 Записывает в bCLLIChanged значение false
105 Вызывает LastErrorMessage.Empty()
```

<a id="sym-439354"></a>

## FElectraDecoderBitstreamProcessorAV1::~FElectraDecoderBitstreamProcessorAV1

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 125 · function

```
FElectraDecoderBitstreamProcessorAV1::~FElectraDecoderBitstreamProcessorAV1()
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-439355"></a>

## FElectraDecoderBitstreamProcessorAV1::FElectraDecoderBitstreamProcessorAV1

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 129 · function

```
FElectraDecoderBitstreamProcessorAV1::FElectraDecoderBitstreamProcessorAV1(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

AST · строки 129–132

```
131 Записывает в Impl значение MakePimpl<FImpl>()
```

<a id="sym-439356"></a>

## FElectraDecoderBitstreamProcessorAV1::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 134 · function

```
bool FElectraDecoderBitstreamProcessorAV1::WillModifyBitstreamInPlace()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–137

```
136 Возвращает false
```

<a id="sym-439357"></a>

## FElectraDecoderBitstreamProcessorAV1::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 139 · function

```
void FElectraDecoderBitstreamProcessorAV1::Clear()
```

Передаёт управление Impl->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает Impl->Clear()
```

<a id="sym-439358"></a>

## FElectraDecoderBitstreamProcessorAV1::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 144 · function

```
IElectraDecoderBitstreamProcessor::EProcessResult FElectraDecoderBitstreamProcessorAV1::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

AST · строки 144–226

```
147 Если ((InOutAccessUnit.Flags & EElectraDecoderFlags::InputIsProcessed) != EElectraDecoderFlags::None)
149   Возвращает EProcessResult::Ok
153 Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::InputIsProcessed
156 Объявляет — const uint8* CurrentOBU = (const uint8*)InOutAccessUnit.Data;
157 Объявляет — const uint8* EndOfOBUs = CurrentOBU + InOutAccessUnit.DataSize;
158 Цикл с условием — while(CurrentOBU < EndOfOBUs)
160   Объявляет — const uint8 OBUheaderByte = *CurrentOBU;
161   Если ((OBUheaderByte & 0x80) != 0)
163     Записывает в Impl->LastErrorMessage значение FString::Printf(TEXT("obu_forbidden_bit not zero"))
164     Возвращает EProcessResult::Error
166   Объявляет — const ElectraDecodersUtil::AV1Video::EOBUType OBUtype = (const ElectraDecodersUtil::AV1Video::EOBUType)(OBUheaderByte >> 3);
167   Объявляет — const uint8 obu_extension_flag = (OBUheaderByte >> 2) & 1;
168   Объявляет — const uint8 obu_has_size_field = (OBUheaderByte >> 1) & 1;
169   Объявляет — const uint8 obu_reserved_1bit = OBUheaderByte & 1;
170   Обновляет CurrentOBU операцией += с obu_extension_flag ? 2 : 1
171   Объявляет — uint32 obu_size;
172   Объявляет — uint32 nr = 0;
173   Если (obu_has_size_field)
175     Объявляет — ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1 bs(CurrentOBU, EndOfOBUs - CurrentOBU);
176     Записывает в obu_size значение bs.leb128(nr)
177     Обновляет CurrentOBU операцией += с nr
179   Иначе
181     Записывает в obu_size значение EndOfOBUs - CurrentOBU
184   Если (OBUtype == ElectraDecodersUtil::AV1Video::EOBUType::OBU_SEQUENCE_HEADER)
186     Объявляет — ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1 bs(CurrentOBU, obu_size);
187     Объявляет — ElectraDecodersUtil::AV1Video::FSequenceHeader sh;
188     Если (!sh.ParseFrom(bs))
190       Записывает в Impl->LastErrorMessage значение FString::Printf(TEXT("Failed to parse sequence_header_obu"))
191       Возвращает EProcessResult::Error
193     Вызывает Impl->UpdateColorimetry((uint8)sh.color_config.color_primaries, (uint8)sh.color_config.transfer_characteristics, (uint8)sh.color_config.matrix_coefficients, sh.color_config.color_range, 5)
196   Иначе
196     Если (OBUtype == ElectraDecodersUtil::AV1Video::EOBUType::OBU_METADATA)
198       Объявляет — ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1 bs(CurrentOBU, obu_size);
199       Объявляет — const ElectraDecodersUtil::AV1Video::EMetadataType MetadataType = (const ElectraDecodersUtil::AV1Video::EMetadataType)(bs.leb128(nr));
200       Выбор ветви — switch(MetadataType)
202         Ветка ElectraDecodersUtil::AV1Video::EMetadataType::METADATA_TYPE_HDR_CLL
204           Объявляет — ElectraDecodersUtil::AV1Video::FMetadata_hdr_cll cll;
205           Если (cll.ParseFrom(bs))
207             Вызывает Impl->UpdateCLL(cll)
209           Выходит из ближайшего цикла или switch — break;
211         Ветка ElectraDecodersUtil::AV1Video::EMetadataType::METADATA_TYPE_HDR_MDCV
213           Объявляет — ElectraDecodersUtil::AV1Video::FMetadata_hdr_mdvc mdcv;
214           Если (mdcv.ParseFrom(bs))
216             Вызывает Impl->UpdateMDCV(mdcv)
218           Выходит из ближайшего цикла или switch — break;
222   Обновляет CurrentOBU операцией += с obu_size
225 Возвращает EProcessResult::Ok
```

<a id="sym-439359"></a>

## FElectraDecoderBitstreamProcessorAV1::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 228 · function

```
void FElectraDecoderBitstreamProcessorAV1::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

Передаёт управление Impl->SetPropertiesOnOutput с аргументами InOutProperties. Сам вызов записан как отдельная инструкция.

AST · строки 228–233

```
230 Вызывает Impl->SetPropertiesOnOutput(InOutProperties)
```

<a id="sym-439360"></a>

## FElectraDecoderBitstreamProcessorAV1::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraBitstreamProcessor_AV1.cpp, строка 235 · function

```
FString FElectraDecoderBitstreamProcessorAV1::GetLastError()
```

AST · строки 235–238

```
237 Возвращает Impl->LastErrorMessage
```

<a id="sym-439361"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraUtilsAV1Video.cpp, строка 12 · function

```
FString ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetFormatInfo(uint32 InProfile,uint32 InLevel)
```

AST · строки 12–41

```
14 Объявляет — FString fi;
15 Если (InProfile == 0)
17   Записывает в fi значение TEXT("Main")
19 Иначе
19   Если (InProfile == 1)
21     Записывает в fi значение TEXT("High")
23   Иначе
23     Если (InProfile == 2)
25       Записывает в fi значение TEXT("Professional")
27     Иначе
29       Записывает в fi значение TEXT("<Unknown>")
31 Вызывает fi.Append(TEXT(" Profile"))
32 Если (InLevel <= 23)
34   Вызывает fi.Append(FString::Printf(TEXT(", level %d.%d"), 2 + (InLevel >> 2), InLevel & 3))
36 Иначе
38   Вызывает fi.Append(TEXT(" at unknown level"))
40 Возвращает fi
```

<a id="sym-439362"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraUtilsAV1Video.cpp, строка 43 · function

```
FString ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetFormatInfo()
```

AST · строки 43–46

```
45 Возвращает FString::Printf(TEXT("AV1, %s"), *GetFormatInfo(Profile, Level))
```

<a id="sym-439363"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraUtilsAV1Video.cpp, строка 49 · function

```
bool ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::Parse(const TConstArrayView<uint8> & InDCR)
```

AST · строки 49–91

```
51 Вызывает CSD.Empty()
52 Вызывает RawData.Empty()
53 Если (InDCR.Num() < 4)
55   Возвращает false
57 Записывает в RawData значение InDCR
58 Объявляет — const uint8* Inav1CBox = InDCR.GetData();
60 Записывает в Profile значение Inav1CBox[1] >> 5
61 Записывает в Level значение Inav1CBox[1] & 31
62 Записывает в Tier значение Inav1CBox[2] >> 7
63 Объявляет — const uint8 high_bitdepth = !!(Inav1CBox[2] & 0x40);
64 Объявляет — const uint8 twelve_bit = !!(Inav1CBox[2] & 0x20);
65 Записывает в BitDepth значение 8
66 Если (Profile == 2 && high_bitdepth)
68   Записывает в BitDepth значение twelve_bit ? 12 : 10
70 Иначе
70   Если (Profile <= 2)
72     Записывает в BitDepth значение high_bitdepth ? 10 : 8
74 Записывает в ColorInfo.monochrome значение (Inav1CBox[2] >> 4) & 1
75 Записывает в ColorInfo.chromaSubsamplingX значение (Inav1CBox[2] >> 3) & 1
76 Записывает в ColorInfo.chromaSubsamplingY значение (Inav1CBox[2] >> 2) & 1
77 Записывает в ColorInfo.chromaSamplingPosition значение Inav1CBox[2] & 3
79 Записывает в initial_presentation_delay_present значение !!(Inav1CBox[3] & 0x10)
80 Если (initial_presentation_delay_present)
82   Записывает в initial_presentation_delay_minus_one значение Inav1CBox[3] & 0x0f
85 Если (InDCR.Num() > 4)
87   Записывает в CSD значение InDCR
88   Вызывает CSD.RemoveAt(0, 4)
90 Возвращает true
```

<a id="sym-439364"></a>

## ElectraDecodersUtil::AV1Video::FMetadata_hdr_cll::ParseFrom

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraUtilsAV1Video.cpp, строка 95 · function

```
bool ElectraDecodersUtil::AV1Video::FMetadata_hdr_cll::ParseFrom(FBitstreamReaderAV1 & InReader)
```

AST · строки 95–104

```
97 Если (InReader.GetRemainingBits() < 32)
99   Возвращает false
101 Записывает в max_cll значение InReader.GetBits(16)
102 Записывает в max_fall значение InReader.GetBits(16)
103 Возвращает true
```

<a id="sym-439365"></a>

## ElectraDecodersUtil::AV1Video::FMetadata_hdr_mdvc::ParseFrom

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraUtilsAV1Video.cpp, строка 106 · function

```
bool ElectraDecodersUtil::AV1Video::FMetadata_hdr_mdvc::ParseFrom(FBitstreamReaderAV1 & InReader)
```

AST · строки 106–123

```
108 Если (InReader.GetRemainingBits() < 192)
110   Возвращает false
112 Записывает в primary_chromaticity_x[0] значение InReader.GetBits(16)
113 Записывает в primary_chromaticity_y[0] значение InReader.GetBits(16)
114 Записывает в primary_chromaticity_x[1] значение InReader.GetBits(16)
115 Записывает в primary_chromaticity_y[1] значение InReader.GetBits(16)
116 Записывает в primary_chromaticity_x[2] значение InReader.GetBits(16)
117 Записывает в primary_chromaticity_y[2] значение InReader.GetBits(16)
118 Записывает в white_point_chromaticity_x значение InReader.GetBits(16)
119 Записывает в white_point_chromaticity_y значение InReader.GetBits(16)
120 Записывает в luminance_max значение InReader.GetBits(32)
121 Записывает в luminance_min значение InReader.GetBits(32)
122 Возвращает true
```

<a id="sym-439366"></a>

## ElectraDecodersUtil::AV1Video::FSequenceHeader::ParseFrom

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AOMedia/ElectraUtilsAV1Video.cpp, строка 127 · function

```
bool ElectraDecodersUtil::AV1Video::FSequenceHeader::ParseFrom(FBitstreamReaderAV1 & InReader)
```

AST · строки 127–371

```
129 Записывает в seq_profile значение (uint8) InReader.GetBits(3)
130 Если (seq_profile > 2)
132   Возвращает false
134 Записывает в still_picture значение InReader.GetBits(1)
135 Записывает в reduced_still_picture_header значение InReader.GetBits(1)
136 Если (reduced_still_picture_header && !still_picture)
138   Возвращает false
140 Записывает в decoder_model_info_present_flag значение 0
141 Записывает в initial_display_delay_present_flag значение 0
142 Записывает в operating_points_cnt_minus_1 значение 0
143 Если (!reduced_still_picture_header)
145   Записывает в timing_info_present_flag значение InReader.GetBits(1)
146   Если (timing_info_present_flag)
149     Записывает в timing_info.num_units_in_display_tick значение InReader.GetBits(32)
150     Записывает в timing_info.time_scale значение InReader.GetBits(32)
151     Записывает в timing_info.equal_picture_interval значение InReader.GetBits(1)
152     Если (timing_info.equal_picture_interval)
154       Записывает в timing_info.num_ticks_per_picture_minus_1 значение InReader.uvlc()
155       Если (timing_info.num_ticks_per_picture_minus_1 == 0xffffffffU)
157         Возвращает false
160     Записывает в decoder_model_info_present_flag значение InReader.GetBits(1)
161     Если (decoder_model_info_present_flag)
164       Записывает в decoder_model_info.buffer_delay_length_minus_1 значение InReader.GetBits(5)
165       Записывает в decoder_model_info.num_units_in_decoding_tick значение InReader.GetBits(32)
166       Записывает в decoder_model_info.buffer_removal_time_length_minus_1 значение InReader.GetBits(5)
167       Записывает в decoder_model_info.frame_presentation_time_length_minus_1 значение InReader.GetBits(5)
171   Записывает в initial_display_delay_present_flag значение InReader.GetBits(1)
172   Записывает в operating_points_cnt_minus_1 значение InReader.GetBits(5)
173   Цикл — for(int32 i=0; i<=operating_points_cnt_minus_1; ++i)
175     Записывает в operating_points[i].operating_point_idc значение InReader.GetBits(12)
176     Записывает в operating_points[i].seq_level_idx значение InReader.GetBits(5)
177     Записывает в operating_points[i].seq_tier значение 0
178     Если (operating_points[i].seq_level_idx > 7)
180       Записывает в operating_points[i].seq_tier значение InReader.GetBits(1)
182     Если (decoder_model_info_present_flag)
184       Записывает в operating_points[i].decoder_model_present_for_this_op значение InReader.GetBits(1)
185       Если (operating_points[i].decoder_model_present_for_this_op)
188         Объявляет — uint32 nb = decoder_model_info.buffer_delay_length_minus_1 + 1;
189         Записывает в operating_parameters_info[i].decoder_buffer_delay значение InReader.GetBits(nb)
190         Записывает в operating_parameters_info[i].encoder_buffer_delay значение InReader.GetBits(nb)
191         Записывает в operating_parameters_info[i].low_delay_mode_flag значение InReader.GetBits(1)
194     Иначе
196       Записывает в operating_points[i].decoder_model_present_for_this_op значение 0
198     Записывает в operating_points[i].initial_display_delay_present_for_this_op значение 0
199     Записывает в operating_points[i].initial_display_delay_minus_1 значение 0
200     Если (initial_display_delay_present_flag)
202       Записывает в operating_points[i].initial_display_delay_present_for_this_op значение InReader.GetBits(1)
203       Если (operating_points[i].initial_display_delay_present_for_this_op)
205         Записывает в operating_points[i].initial_display_delay_minus_1 значение InReader.GetBits(4)
210 Иначе
212   Записывает в timing_info_present_flag значение 0
213   Записывает в operating_points[0].operating_point_idc значение 0
214   Записывает в operating_points[0].seq_level_idx значение InReader.GetBits(5)
215   Записывает в operating_points[0].seq_tier значение 0
216   Записывает в operating_points[0].decoder_model_present_for_this_op значение 0
217   Записывает в operating_points[0].initial_display_delay_present_for_this_op значение 0
223 Записывает в frame_width_bits_minus_1 значение InReader.GetBits(4)
224 Записывает в frame_height_bits_minus_1 значение InReader.GetBits(4)
225 Записывает в max_frame_width_minus_1 значение InReader.GetBits(frame_width_bits_minus_1 + 1)
226 Записывает в max_frame_height_minus_1 значение InReader.GetBits(frame_height_bits_minus_1 + 1)
227 Записывает в frame_id_numbers_present_flag значение 0
228 Если (!reduced_still_picture_header)
230   Записывает в frame_id_numbers_present_flag значение InReader.GetBits(1)
232 Если (frame_id_numbers_present_flag)
234   Записывает в delta_frame_id_length_minus_2 значение InReader.GetBits(4)
235   Записывает в additional_frame_id_length_minus_1 значение InReader.GetBits(3)
237 Записывает в use_128x128_superblock значение InReader.GetBits(1)
238 Записывает в enable_filter_intra значение InReader.GetBits(1)
239 Записывает в enable_intra_edge_filter значение InReader.GetBits(1)
241 Объявляет — const uint8 SELECT_SCREEN_CONTENT_TOOLS = 2;
242 Объявляет — const uint8 SELECT_INTEGER_MV = 2;
244 Записывает в enable_interintra_compound значение 0
245 Записывает в enable_masked_compound значение 0
246 Записывает в enable_warped_motion значение 0
247 Записывает в enable_dual_filter значение 0
248 Записывает в enable_order_hint значение 0
249 Записывает в enable_jnt_comp значение 0
250 Записывает в enable_ref_frame_mvs значение 0
251 Записывает в seq_force_screen_content_tools значение SELECT_SCREEN_CONTENT_TOOLS
252 Записывает в seq_force_integer_mv значение SELECT_INTEGER_MV
253 Записывает в OrderHintBits значение 0
254 Если (!reduced_still_picture_header)
256   Записывает в enable_interintra_compound значение InReader.GetBits(1)
257   Записывает в enable_masked_compound значение InReader.GetBits(1)
258   Записывает в enable_warped_motion значение InReader.GetBits(1)
259   Записывает в enable_dual_filter значение InReader.GetBits(1)
260   Записывает в enable_order_hint значение InReader.GetBits(1)
261   Записывает в enable_jnt_comp значение 0
262   Записывает в enable_ref_frame_mvs значение 0
263   Если (enable_order_hint)
265     Записывает в enable_jnt_comp значение InReader.GetBits(1)
266     Записывает в enable_ref_frame_mvs значение InReader.GetBits(1)
268   Записывает в seq_choose_screen_content_tools значение InReader.GetBits(1)
269   Записывает в seq_force_screen_content_tools значение SELECT_SCREEN_CONTENT_TOOLS
270   Если (!seq_choose_screen_content_tools)
272     Записывает в seq_force_screen_content_tools значение InReader.GetBits(1)
274   Записывает в seq_force_integer_mv значение SELECT_INTEGER_MV
275   Если (seq_force_screen_content_tools)
277     Записывает в seq_choose_integer_mv значение InReader.GetBits(1)
278     Если (!seq_choose_integer_mv)
280       Записывает в seq_force_integer_mv значение InReader.GetBits(1)
283   Если (enable_order_hint)
285     Записывает в order_hint_bits_minus_1 значение InReader.GetBits(3)
289 Записывает в enable_superres значение InReader.GetBits(1)
290 Записывает в enable_cdef значение InReader.GetBits(1)
291 Записывает в enable_restoration значение InReader.GetBits(1)
294 Объявляет — int32 BitDepth = 8;
295 Записывает в color_config.high_bitdepth значение InReader.GetBits(1)
296 Если (seq_profile == 2 && color_config.high_bitdepth)
298   Записывает в color_config.twelve_bit значение InReader.GetBits(1)
299   Записывает в BitDepth значение color_config.twelve_bit ? 12 : 10
301 Иначе
301   Если (seq_profile <= 2)
303     Записывает в BitDepth значение color_config.high_bitdepth ? 10 : 8
305 Записывает в color_config.mono_chrome значение seq_profile == 1 ? 0 : InReader.GetBits(1)
306 Записывает в color_config.color_description_present_flag значение InReader.GetBits(1)
307 Если (color_config.color_description_present_flag)
309   Записывает в color_config.color_primaries значение (EColorPrimaries) InReader.GetBits(8)
310   Записывает в color_config.transfer_characteristics значение (ETransferCharacteristics) InReader.GetBits(8)
311   Записывает в color_config.matrix_coefficients значение (EMatrixCoefficients) InReader.GetBits(8)
313 Иначе
315   Записывает в color_config.color_primaries значение EColorPrimaries::CP_UNSPECIFIED
316   Записывает в color_config.transfer_characteristics значение ETransferCharacteristics::TC_UNSPECIFIED
317   Записывает в color_config.matrix_coefficients значение EMatrixCoefficients::MC_UNSPECIFIED
319 Если (color_config.mono_chrome)
321   Записывает в color_config.color_range значение InReader.GetBits(1)
322   Записывает в color_config.subsampling_x значение 1
323   Записывает в color_config.subsampling_y значение 1
324   Записывает в color_config.chroma_sample_position значение EChromaSamplePosition::CSP_UNKNOWN
325   Записывает в color_config.separate_uv_delta_q значение 0
327 Иначе
327   Если (color_config.color_primaries == EColorPrimaries::CP_BT_709 && color_config.transfer_characteristics == ETransferCharacteristics::TC_SRGB && color_config.matrix_coefficients == EMatrixCoefficients::MC_IDENTITY)
329     Записывает в color_config.color_range значение 1
330     Записывает в color_config.subsampling_x значение 0
331     Записывает в color_config.subsampling_y значение 0
333   Иначе
335     Записывает в color_config.color_range значение InReader.GetBits(1)
336     Если (seq_profile == 0)
338       Записывает в color_config.subsampling_x значение 1
339       Записывает в color_config.subsampling_y значение 1
341     Иначе
341       Если (seq_profile == 1)
343         Записывает в color_config.subsampling_x значение 0
344         Записывает в color_config.subsampling_y значение 0
346       Иначе
348         Если (BitDepth == 12)
350           Записывает в color_config.subsampling_x значение InReader.GetBits(1)
351           Записывает в color_config.subsampling_y значение color_config.subsampling_x ? InReader.GetBits(1) : 0
353         Иначе
355           Записывает в color_config.subsampling_x значение 1
356           Записывает в color_config.subsampling_y значение 0
359     Если (color_config.subsampling_x && color_config.subsampling_y)
361       Записывает в color_config.chroma_sample_position значение (EChromaSamplePosition) InReader.GetBits(2)
364 Если (color_config.mono_chrome == 0)
366   Записывает в color_config.separate_uv_delta_q значение InReader.GetBits(1)
369 Записывает в film_grain_params_present значение InReader.GetBits(1)
370 Возвращает true
```

<a id="sym-439367"></a>

## Electra::FAudioChannelMapper::FAudioChannelMapper

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 26 · function

```
Electra::FAudioChannelMapper::FAudioChannelMapper()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-439368"></a>

## Electra::FAudioChannelMapper::~FAudioChannelMapper

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 30 · function

```
Electra::FAudioChannelMapper::~FAudioChannelMapper()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-439369"></a>

## Electra::FAudioChannelMapper::Initialize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 35 · function

```
bool Electra::FAudioChannelMapper::Initialize(TSharedPtr<IElectraDecoderAudioOutput,ESPMode::ThreadSafe> InSampleBlock)
```

AST · строки 35–106

```
37 Вызывает Reset()
39 Вызывает check(InSampleBlock->GetSampleFormat() == IElectraDecoderAudioOutput::ESampleFormat::Int16 || InSampleBlock->GetSampleFormat() == IElectraDecoderAudioOutput::ESampleFormat::Float)
41 Если (InSampleBlock->GetSampleFormat() != IElectraDecoderAudioOutput::ESampleFormat::Int16 && InSampleBlock->GetSampleFormat() != IElectraDecoderAudioOutput::ESampleFormat::Float)
43   Возвращает false
46 Объявляет — const int32 Stride = InSampleBlock->GetBytesPerFrame();
47 Объявляет — const int32 NumBytesPerSample = InSampleBlock->GetBytesPerSample();
48 Записывает в BytesPerSample значение NumBytesPerSample
50 Записывает в bCanCopyDirectly значение CanBeCopiedDirectly(InSampleBlock)
51 Если (bCanCopyDirectly)
55   Цикл — for(int32 i=0; i<InSampleBlock->GetNumChannels(); ++i)
57     Объявляет — FTargetSource& ts = TargetSources.AddDefaulted_GetRef();
58     Записывает в ts.ChannelPosition значение InSampleBlock->GetChannelPosition(i)
59     Записывает в ts.FirstOffset значение BytesPerSample * i
60     Записывает в ts.Stride значение Stride
63 Иначе
66   Объявляет — TArray<FTargetSource> InputSources;
67   Цикл — for(int32 i=0; i<InSampleBlock->GetNumChannels(); ++i)
69     Объявляет — FTargetSource& ts = InputSources.AddDefaulted_GetRef();
70     Записывает в ts.ChannelPosition значение InSampleBlock->GetChannelPosition(i)
71     Записывает в ts.FirstOffset значение NumBytesPerSample * i
72     Записывает в ts.Stride значение Stride
75   Цикл — for(int32 i=0; i<InputSources.Num(); ++i)
77     Если (InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::C && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::L && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::R && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::LFE && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::Ls && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::Rs && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::Lsr && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::Rsr)
86       Вызывает InputSources.RemoveAt(i)
87       Операция — --i
92   Объявляет — int32 ResamplerChannelLayout = MatchesResamplerLayout(InputSources);
95   Если (ResamplerChannelLayout == 0)
97     Возвращает false
103   Вызывает CreateResamplerChannelMapping(ResamplerChannelLayout-1, InputSources)
105 Возвращает true
```

<a id="sym-439370"></a>

## Electra::FAudioChannelMapper::Initialize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 109 · function

```
bool Electra::FAudioChannelMapper::Initialize(int32 NumBytesPerSample,uint32 ChannelConfiguration)
```

AST · строки 109–189

```
111 Вызывает Reset()
112 Операция — #define CP(ch) { IElectraDecoderAudioOutput::EChannelPosition::ch }
113 Выбор ветви — switch(ChannelConfiguration)
115   Ветка default
117     Выходит из ближайшего цикла или switch — break;
119   Ветка 1
121     Объявляет — FSourceLayout Layout[] = { CP(C) };
122     Возвращает Initialize(NumBytesPerSample, Layout)
124   Ветка 2
125   Ветка 8
127     Объявляет — FSourceLayout Layout[] = { CP(L), CP(R) };
128     Возвращает Initialize(NumBytesPerSample, Layout)
130   Ветка 3
132     Объявляет — FSourceLayout Layout[] = { CP(C), CP(L), CP(R) };
133     Возвращает Initialize(NumBytesPerSample, Layout)
135   Ветка 4
137     Объявляет — FSourceLayout Layout[] = { CP(C), CP(L), CP(R), CP(Cs) };
138     Возвращает Initialize(NumBytesPerSample, Layout)
140   Ветка 5
142     Объявляет — FSourceLayout Layout[] = { CP(C), CP(L), CP(R), CP(Ls), CP(Rs) };
143     Возвращает Initialize(NumBytesPerSample, Layout)
145   Ветка 6
147     Объявляет — FSourceLayout Layout[] = { CP(C), CP(L), CP(R), CP(Ls), CP(Rs), CP(LFE) };
148     Возвращает Initialize(NumBytesPerSample, Layout)
150   Ветка 7
152     Объявляет — FSourceLayout Layout[] = { CP(C), CP(Lc), CP(Rc), CP(L), CP(R), CP(Ls), CP(Rs), CP(LFE) };
153     Возвращает Initialize(NumBytesPerSample, Layout)
155   Ветка 9
157     Объявляет — FSourceLayout Layout[] = { CP(L), CP(R), CP(Cs) };
158     Возвращает Initialize(NumBytesPerSample, Layout)
160   Ветка 10
162     Объявляет — FSourceLayout Layout[] = { CP(L), CP(R), CP(Ls), CP(Rs) };
163     Возвращает Initialize(NumBytesPerSample, Layout)
165   Ветка 11
167     Объявляет — FSourceLayout Layout[] = { CP(C), CP(L), CP(R), CP(Ls), CP(Rs), CP(Cs), CP(LFE) };
168     Возвращает Initialize(NumBytesPerSample, Layout)
170   Ветка 12
172     Объявляет — FSourceLayout Layout[] = { CP(C), CP(L), CP(R), CP(Ls), CP(Rs), CP(Lsr), CP(Rsr), CP(LFE) };
173     Возвращает Initialize(NumBytesPerSample, Layout)
175   Ветка 13
177     Объявляет — FSourceLayout Layout[] = { CP(C), CP(Lc), CP(Rc), CP(L), CP(R), CP(Lss), CP(Rss), CP(Lsr), CP(Rsr), CP(Cs), CP(LFE), CP(LFE2), CP(Cv), CP(Lv), CP(Rv), CP(Lvss), CP(Rvss), CP(Ts), CP(Lvr), CP(Rvr), CP(Cvr), CP(Cb), CP(Lb), CP(Rb) };
179     Возвращает Initialize(NumBytesPerSample, Layout)
181   Ветка 14
183     Объявляет — FSourceLayout Layout[] = { CP(C), CP(L), CP(R), CP(Ls), CP(Rs), CP(LFE), CP(Lv), CP(Rv) };
184     Возвращает Initialize(NumBytesPerSample, Layout)
187 Операция — #undef CP
188 Возвращает false
```

<a id="sym-439371"></a>

## Electra::FAudioChannelMapper::Initialize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 191 · function

```
bool Electra::FAudioChannelMapper::Initialize(int32 NumBytesPerSample,TArrayView<const FSourceLayout> ChannelPositions)
```

AST · строки 191–255

```
193 Вызывает check(NumBytesPerSample == 2 || NumBytesPerSample == 4)
194 Вызывает Reset()
196 Записывает в bCanCopyDirectly значение CanBeCopiedDirectly(ChannelPositions)
197 Если (bCanCopyDirectly)
201   Цикл — for(int32 i=0; i<ChannelPositions.Num(); ++i)
203     Объявляет — FTargetSource& ts = TargetSources.AddDefaulted_GetRef();
204     Записывает в ts.ChannelPosition значение ChannelPositions[i].ChannelPosition
205     Записывает в ts.FirstOffset значение NumBytesPerSample * i
206     Записывает в ts.Stride значение NumBytesPerSample * ChannelPositions.Num()
209 Иначе
211   Объявляет — int32 Stride = NumBytesPerSample * ChannelPositions.Num();
213   Объявляет — TArray<FTargetSource> InputSources;
214   Цикл — for(int32 i=0; i<ChannelPositions.Num(); ++i)
216     Объявляет — FTargetSource& ts = InputSources.AddDefaulted_GetRef();
217     Записывает в ts.ChannelPosition значение ChannelPositions[i].ChannelPosition
218     Записывает в ts.FirstOffset значение NumBytesPerSample * i
219     Записывает в ts.Stride значение Stride
222   Цикл — for(int32 i=0; i<InputSources.Num(); ++i)
224     Если (InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::C && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::L && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::R && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::LFE && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::Ls && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::Rs && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::Lsr && InputSources[i].ChannelPosition != IElectraDecoderAudioOutput::EChannelPosition::Rsr)
233       Вызывает InputSources.RemoveAt(i)
234       Операция — --i
239   Объявляет — int32 ResamplerChannelLayout = MatchesResamplerLayout(InputSources);
241   Вызывает check(ResamplerChannelLayout)
242   Если (ResamplerChannelLayout == 0)
244     Возвращает false
250   Вызывает CreateResamplerChannelMapping(ResamplerChannelLayout-1, InputSources)
253 Записывает в BytesPerSample значение NumBytesPerSample
254 Возвращает true
```

<a id="sym-439372"></a>

## Electra::FAudioChannelMapper::IsInitialized

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 257 · function

```
bool Electra::FAudioChannelMapper::IsInitialized() const
```

Результат определяет оператор != для левого операнда BytesPerSample и правого операнда 0.

AST · строки 257–260

```
259 Возвращает BytesPerSample != 0
```

<a id="sym-439373"></a>

## Electra::FAudioChannelMapper::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 263 · function

```
void Electra::FAudioChannelMapper::Reset()
```

AST · строки 263–268

```
265 Вызывает TargetSources.Empty()
266 Записывает в BytesPerSample значение 0
267 Записывает в bCanCopyDirectly значение false
```

<a id="sym-439374"></a>

## Electra::FAudioChannelMapper::GetNumTargetChannels

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 270 · function

```
int32 Electra::FAudioChannelMapper::GetNumTargetChannels() const
```

Возвращает результат TargetSources.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает TargetSources.Num()
```

<a id="sym-439375"></a>

## Electra::FAudioChannelMapper::MapChannels

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 275 · function

```
void Electra::FAudioChannelMapper::MapChannels(void * OutputBuffer,uint32 OutputBufferSize,const void * InputBuffer,uint32 InputBufferSize,int32 NumSamplesPerChannel) const
```

AST · строки 275–342

```
278 Вызывает check(IsInitialized())
279 Если (IsInitialized())
281   Если (bCanCopyDirectly)
283     Объявляет — uint32 nc = InputBufferSize < OutputBufferSize ? InputBufferSize : OutputBufferSize;
284     Вызывает FMemory::Memcpy(OutputBuffer, InputBuffer, nc)
286   Иначе
288     Объявляет — int32 OutStride = BytesPerSample * TargetSources.Num();
290     Цикл — for(int32 Ch=0,ChMax=TargetSources.Num(); Ch<ChMax; ++Ch)
292       Объявляет — void* OutCh = ElectraDecodersUtil::AdvancePointer(OutputBuffer, Ch * BytesPerSample);
293       Объявляет — const void* InCh = ElectraDecodersUtil::AdvancePointer(InputBuffer, TargetSources[Ch].FirstOffset);
294       Объявляет — int32 InStride = TargetSources[Ch].Stride;
295       Если (BytesPerSample == 2)
297         Если (TargetSources[Ch].ChannelPosition == IElectraDecoderAudioOutput::EChannelPosition::Disabled)
299           Цикл — for(int32 i=0; i<NumSamplesPerChannel; ++i)
301             Записывает в *reinterpret_cast<uint16*>(OutCh) значение 0
302             Записывает в OutCh значение ElectraDecodersUtil::AdvancePointer(OutCh, OutStride)
305         Иначе
307           Цикл — for(int32 i=0; i<NumSamplesPerChannel; ++i)
309             Записывает в *reinterpret_cast<uint16*>(OutCh) значение *reinterpret_cast<const uint16*>(InCh)
310             Записывает в OutCh значение ElectraDecodersUtil::AdvancePointer(OutCh, OutStride)
311             Записывает в InCh значение ElectraDecodersUtil::AdvancePointer(InCh, InStride)
315       Иначе
315         Если (BytesPerSample == 4)
317           Если (TargetSources[Ch].ChannelPosition == IElectraDecoderAudioOutput::EChannelPosition::Disabled)
319             Цикл — for(int32 i=0; i<NumSamplesPerChannel; ++i)
321               Записывает в *reinterpret_cast<uint32*>(OutCh) значение 0
322               Записывает в OutCh значение ElectraDecodersUtil::AdvancePointer(OutCh, OutStride)
325           Иначе
327             Цикл — for(int32 i=0; i<NumSamplesPerChannel; ++i)
329               Записывает в *reinterpret_cast<uint32*>(OutCh) значение *reinterpret_cast<const uint32*>(InCh)
330               Записывает в OutCh значение ElectraDecodersUtil::AdvancePointer(OutCh, OutStride)
331               Записывает в InCh значение ElectraDecodersUtil::AdvancePointer(InCh, InStride)
338 Иначе
340   Вызывает FMemory::Memzero(OutputBuffer, OutputBufferSize)
```

<a id="sym-439376"></a>

## Electra::FAudioChannelMapper::CanBeCopiedDirectly

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 345 · function

```
bool Electra::FAudioChannelMapper::CanBeCopiedDirectly(TSharedPtr<IElectraDecoderAudioOutput,ESPMode::ThreadSafe> InSampleBlock)
```

AST · строки 345–380

```
347 Объявляет — int32 nc = InSampleBlock->GetNumChannels();
348 Объявляет — int32 NumUnspecifiedChannels = 0;
349 Цикл — for(int32 i=0; i<nc; ++i)
351   Объявляет — IElectraDecoderAudioOutput::EChannelPosition cp = InSampleBlock->GetChannelPosition(i);
352   Если (cp >= IElectraDecoderAudioOutput::EChannelPosition::Unspec0 && cp <= IElectraDecoderAudioOutput::EChannelPosition::Unspec31)
354     Операция — ++NumUnspecifiedChannels
359 Если (NumUnspecifiedChannels == nc)
361   Возвращает true
364 Если (nc >= 1 && nc <= 8)
366   Объявляет — const IElectraDecoderAudioOutput::EChannelPosition * const ResamplerOrder = DirectlyCopyable::ResamplerOrderMap[nc - 1];
367   Если (ResamplerOrder)
369     Цикл — for(int32 i=0; i<nc; ++i)
371       Если (InSampleBlock->GetChannelPosition(i) != ResamplerOrder[i])
373         Возвращает false
376     Возвращает true
379 Возвращает false
```

<a id="sym-439377"></a>

## Electra::FAudioChannelMapper::CanBeCopiedDirectly

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 382 · function

```
bool Electra::FAudioChannelMapper::CanBeCopiedDirectly(TArrayView<const FSourceLayout> ChannelPositions)
```

AST · строки 382–400

```
384 Если (ChannelPositions.Num() >= 1 && ChannelPositions.Num() <= 8)
386   Объявляет — const IElectraDecoderAudioOutput::EChannelPosition * const ResamplerOrder = DirectlyCopyable::ResamplerOrderMap[ChannelPositions.Num() - 1];
387   Если (ResamplerOrder)
389     Цикл — for(int32 i=0; i<ChannelPositions.Num(); ++i)
391       Если (ResamplerOrder[i] != ChannelPositions[i].ChannelPosition)
393         Возвращает false
396     Возвращает true
399 Возвращает false
```

<a id="sym-439378"></a>

## Electra::FAudioChannelMapper::MatchesResamplerLayout

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 402 · function

```
int32 Electra::FAudioChannelMapper::MatchesResamplerLayout(TArray<FTargetSource> & InputSources)
```

AST · строки 402–425

```
404 Если (InputSources.Num())
406   Цикл — for(int32 i=InputSources.Num(); i<=UE_ARRAY_COUNT(DirectlyCopyable::ResamplerOrderMap); ++i)
408     Объявляет — TArrayView<const IElectraDecoderAudioOutput::EChannelPosition> ResamplerChannels(DirectlyCopyable::ResamplerOrderMap[i-1], i);
409     Объявляет — bool bAllChannelsPresent = true;
410     Цикл — for(int32 j=0; j<InputSources.Num(); ++j)
412       Если (!ResamplerChannels.Contains(InputSources[j].ChannelPosition))
414         Записывает в bAllChannelsPresent значение false
415         Выходит из ближайшего цикла или switch — break;
418     Если (bAllChannelsPresent)
420       Возвращает i
424 Возвращает 0
```

<a id="sym-439379"></a>

## Electra::FAudioChannelMapper::CreateResamplerChannelMapping

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 427 · function

```
void Electra::FAudioChannelMapper::CreateResamplerChannelMapping(int32 ResamplerChannelIndex,const TArray<FTargetSource> & InSources)
```

AST · строки 427–452

```
429 Вызывает check(ResamplerChannelIndex >= 0 && ResamplerChannelIndex < UE_ARRAY_COUNT(DirectlyCopyable::ResamplerOrderMap))
430 Если (ResamplerChannelIndex >= 0 && ResamplerChannelIndex < UE_ARRAY_COUNT(DirectlyCopyable::ResamplerOrderMap))
432   Объявляет — TArrayView<const IElectraDecoderAudioOutput::EChannelPosition> ResamplerChannels(DirectlyCopyable::ResamplerOrderMap[ResamplerChannelIndex], ResamplerChannelIndex+1);
433   Перебор — for(auto &ResamplerChannel : ResamplerChannels)
435     Объявляет — FTargetSource ts;
436     Объявляет — int32 SourceIndex = InSources.IndexOfByPredicate([ResamplerChannel](const FTargetSource& In){return In.ChannelPosition == ResamplerChannel;});
437     Если (SourceIndex != INDEX_NONE)
439       Вызывает TargetSources.Emplace(InSources[SourceIndex])
441     Иначе
443       Вызывает TargetSources.AddDefaulted()
447 Иначе
450   Вызывает TargetSources.AddDefaulted()
```

<a id="sym-439380"></a>

## Electra::FAudioChannelMapper::CreateResamplerChannelMapping::__anon49ce50280102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/AudioChannelMapper.cpp, строка 436 · function

```
Electra::FAudioChannelMapper::CreateResamplerChannelMapping::__anon49ce50280102(const FTargetSource& In)
```

Лямбда AST · строки 436–436

```
436 Захват лямбды — [ResamplerChannel]
436 Возвращает In.ChannelPosition == ResamplerChannel
```

<a id="sym-439381"></a>

## FElectraDecoderBitstreamProcessorDefault::~FElectraDecoderBitstreamProcessorDefault

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorDefault.cpp, строка 13 · function

```
FElectraDecoderBitstreamProcessorDefault::~FElectraDecoderBitstreamProcessorDefault()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-439382"></a>

## FElectraDecoderBitstreamProcessorDefault::FElectraDecoderBitstreamProcessorDefault

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorDefault.cpp, строка 17 · function

```
FElectraDecoderBitstreamProcessorDefault::FElectraDecoderBitstreamProcessorDefault()
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-439383"></a>

## FElectraDecoderBitstreamProcessorDefault::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorDefault.cpp, строка 22 · function

```
bool FElectraDecoderBitstreamProcessorDefault::WillModifyBitstreamInPlace()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–25

```
24 Возвращает false
```

<a id="sym-439384"></a>

## FElectraDecoderBitstreamProcessorDefault::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorDefault.cpp, строка 27 · function

```
void FElectraDecoderBitstreamProcessorDefault::Clear()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-439385"></a>

## FElectraDecoderBitstreamProcessorDefault::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorDefault.cpp, строка 31 · function

```
IElectraDecoderBitstreamProcessor::EProcessResult FElectraDecoderBitstreamProcessorDefault::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

AST · строки 31–35

```
33 Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::InputIsProcessed
34 Возвращает EProcessResult::Ok
```

<a id="sym-439386"></a>

## FElectraDecoderBitstreamProcessorDefault::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorDefault.cpp, строка 37 · function

```
void FElectraDecoderBitstreamProcessorDefault::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-439387"></a>

## FElectraDecoderBitstreamProcessorDefault::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorDefault.cpp, строка 41 · function

```
FString FElectraDecoderBitstreamProcessorDefault::GetLastError()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FString()
```

<a id="sym-439388"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::FImpl::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 13 · function

```
void FElectraDecoderBitstreamProcessorGenericVideo::FImpl::Clear()
```

AST · строки 13–19

```
15 Записывает в bSentColorimetry значение false
16 Записывает в bSentMDCV значение false
17 Записывает в bSentCLLI значение false
```

<a id="sym-439389"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::FImpl::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 21 · function

```
FString FElectraDecoderBitstreamProcessorGenericVideo::FImpl::GetLastError()
```

AST · строки 21–24

```
23 Возвращает LastErrorMessage
```

<a id="sym-439390"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::FImpl::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 26 · function

```
void FElectraDecoderBitstreamProcessorGenericVideo::FImpl::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties)
```

AST · строки 26–48

```
28 Если (CurrentColorimetry.IsValid() && !bSentColorimetry)
30   Записывает в bSentColorimetry значение true
31   Объявляет — TConstArrayView<uint8> Colorimetry = MakeConstArrayView(reinterpret_cast<const uint8*>(CurrentColorimetry.Get()), sizeof(ElectraDecodersUtil::MPEG::FCommonColorimetry));
32   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::CommonColorimetry, TArray<uint8>(Colorimetry))
35 Если (CurrentMDCV.IsValid() && !bSentMDCV)
37   Записывает в bSentMDCV значение true
38   Объявляет — TConstArrayView<uint8> Params = MakeConstArrayView(reinterpret_cast<const uint8*>(CurrentMDCV.Get()), sizeof(ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume));
39   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::SeiMasteringDisplayColorVolume, TArray<uint8>(Params))
42 Если (CurrentCLLI.IsValid() && !bSentCLLI)
44   Записывает в bSentCLLI значение true
45   Объявляет — TConstArrayView<uint8> Params = MakeConstArrayView(reinterpret_cast<const uint8*>(CurrentCLLI.Get()), sizeof(ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info));
46   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::SeiContentLightLeveInfo, TArray<uint8>(Params))
```

<a id="sym-439391"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::FImpl::SetColorimetryFromCOLRBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 50 · function

```
void FElectraDecoderBitstreamProcessorGenericVideo::FImpl::SetColorimetryFromCOLRBox(const TArray<uint8> & InCOLRBox)
```

AST · строки 50–54

```
52 Записывает в COLRBox значение InCOLRBox
53 Вызывает UpdateCOLR()
```

<a id="sym-439392"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::FImpl::SetMasteringDisplayColorVolumeFromMDCVBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 55 · function

```
void FElectraDecoderBitstreamProcessorGenericVideo::FImpl::SetMasteringDisplayColorVolumeFromMDCVBox(const TArray<uint8> & InMDCVBox)
```

AST · строки 55–59

```
57 Записывает в MDCVBox значение InMDCVBox
58 Вызывает UpdateMDCV()
```

<a id="sym-439393"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::FImpl::SetContentLightLevelInfoFromCLLIBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 60 · function

```
void FElectraDecoderBitstreamProcessorGenericVideo::FImpl::SetContentLightLevelInfoFromCLLIBox(const TArray<uint8> & InCLLIBox)
```

AST · строки 60–64

```
62 Записывает в CLLIBox значение InCLLIBox
63 Вызывает UpdateCLLI()
```

<a id="sym-439394"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::FImpl::SetContentLightLevelFromCOLLBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 65 · function

```
void FElectraDecoderBitstreamProcessorGenericVideo::FImpl::SetContentLightLevelFromCOLLBox(const TArray<uint8> & InCOLLBox)
```

AST · строки 65–77

```
67 Если (InCOLLBox.Num() > 4)
69   Объявляет — uint8 BoxVersion = InCOLLBox[0];
70   Если (BoxVersion == 0)
73     Записывает в CLLIBox значение TArray<uint8>(InCOLLBox.GetData() + 4, InCOLLBox.Num() - 4)
76 Вызывает UpdateCLLI()
```

<a id="sym-439395"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::FImpl::UpdateCOLR

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 79 · function

```
void FElectraDecoderBitstreamProcessorGenericVideo::FImpl::UpdateCOLR()
```

AST · строки 79–94

```
81 Если (COLRBox.IsEmpty())
83   Завершает вызов без значения
85 Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FCommonColorimetry, ESPMode::ThreadSafe> NewColorimetry = MakeShared<ElectraDecodersUtil::MPEG::FCommonColorimetry, ESPMode::ThreadSafe>();
86 Если (ElectraDecodersUtil::MPEG::ParseFromCOLRBox(*NewColorimetry, COLRBox))
88   Записывает в CurrentColorimetry значение MoveTemp(NewColorimetry)
90 Иначе
92   Записывает в LastErrorMessage значение TEXT("Failed to parse `colr` box data")
```

<a id="sym-439396"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::FImpl::UpdateMDCV

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 96 · function

```
void FElectraDecoderBitstreamProcessorGenericVideo::FImpl::UpdateMDCV()
```

AST · строки 96–111

```
98 Если (MDCVBox.IsEmpty())
100   Завершает вызов без значения
102 Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume, ESPMode::ThreadSafe> NewMDCV = MakeShared<ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume, ESPMode::ThreadSafe>();
103 Если (ElectraDecodersUtil::MPEG::ParseFromMDCVBox(*NewMDCV, MDCVBox))
105   Записывает в CurrentMDCV значение MoveTemp(NewMDCV)
107 Иначе
109   Записывает в LastErrorMessage значение TEXT("Failed to parse `mdcv` box data")
```

<a id="sym-439397"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::FImpl::UpdateCLLI

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 113 · function

```
void FElectraDecoderBitstreamProcessorGenericVideo::FImpl::UpdateCLLI()
```

AST · строки 113–128

```
115 Если (CLLIBox.IsEmpty())
117   Завершает вызов без значения
119 Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info, ESPMode::ThreadSafe> NewCLLI = MakeShared<ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info, ESPMode::ThreadSafe>();
120 Если (ElectraDecodersUtil::MPEG::ParseFromCLLIBox(*NewCLLI, CLLIBox))
122   Записывает в CurrentCLLI значение MoveTemp(NewCLLI)
124 Иначе
126   Записывает в LastErrorMessage значение TEXT("Failed to parse `coll`/`clli` box data")
```

<a id="sym-439398"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::~FElectraDecoderBitstreamProcessorGenericVideo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 143 · function

```
FElectraDecoderBitstreamProcessorGenericVideo::~FElectraDecoderBitstreamProcessorGenericVideo()
```

AST · строки 143–145

```
144 Пустое тело функции.
```

<a id="sym-439399"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::FElectraDecoderBitstreamProcessorGenericVideo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 147 · function

```
FElectraDecoderBitstreamProcessorGenericVideo::FElectraDecoderBitstreamProcessorGenericVideo(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

AST · строки 147–171

```
149 Записывает в Impl значение MakePimpl<FImpl>()
151 Объявляет — const TArray<uint8>* colr_Box = InInitialCodecFormat.ExtraBoxes.Find(ElectraDecodersUtil::Make4CC('c','o','l','r'));
152 Объявляет — const TArray<uint8>* mdcv_Box = InInitialCodecFormat.ExtraBoxes.Find(ElectraDecodersUtil::Make4CC('m','d','c','v'));
153 Объявляет — const TArray<uint8>* coll_Box = InInitialCodecFormat.ExtraBoxes.Find(ElectraDecodersUtil::Make4CC('c','o','l','l'));
154 Объявляет — const TArray<uint8>* clli_Box = InInitialCodecFormat.ExtraBoxes.Find(ElectraDecodersUtil::Make4CC('c','l','l','i'));
155 Если (colr_Box)
157   Вызывает Impl->SetColorimetryFromCOLRBox(*colr_Box)
159 Если (mdcv_Box)
161   Вызывает Impl->SetMasteringDisplayColorVolumeFromMDCVBox(*mdcv_Box)
163 Если (coll_Box)
165   Вызывает Impl->SetContentLightLevelFromCOLLBox(*coll_Box)
167 Если (clli_Box)
169   Вызывает Impl->SetContentLightLevelInfoFromCLLIBox(*clli_Box)
```

<a id="sym-439400"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 173 · function

```
bool FElectraDecoderBitstreamProcessorGenericVideo::WillModifyBitstreamInPlace()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–176

```
175 Возвращает false
```

<a id="sym-439401"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 178 · function

```
void FElectraDecoderBitstreamProcessorGenericVideo::Clear()
```

Передаёт управление Impl->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–183

```
182 Вызывает Impl->Clear()
```

<a id="sym-439402"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 185 · function

```
IElectraDecoderBitstreamProcessor::EProcessResult FElectraDecoderBitstreamProcessorGenericVideo::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

AST · строки 185–189

```
187 Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::InputIsProcessed
188 Возвращает EProcessResult::Ok
```

<a id="sym-439403"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 191 · function

```
void FElectraDecoderBitstreamProcessorGenericVideo::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

Передаёт управление Impl->SetPropertiesOnOutput с аргументами InOutProperties. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает Impl->SetPropertiesOnOutput(InOutProperties)
```

<a id="sym-439404"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraBitstreamProcessorGenericVideo.cpp, строка 196 · function

```
FString FElectraDecoderBitstreamProcessorGenericVideo::GetLastError()
```

Возвращает результат Impl->GetLastError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает Impl->GetLastError()
```

<a id="sym-439405"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogElectraFormatUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-439406"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogElectraFormatUtils)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-439407"></a>

## FElectraCodecFormatUtilsModularFeature::Startup

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 22 · function

```
void FElectraCodecFormatUtilsModularFeature::Startup()
```

AST · строки 22–26

```
24 Записывает в Self значение new FElectraCodecFormatUtilsModularFeature
25 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), Self)
```

<a id="sym-439408"></a>

## FElectraCodecFormatUtilsModularFeature::Shutdown

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 28 · function

```
void FElectraCodecFormatUtilsModularFeature::Shutdown()
```

AST · строки 28–33

```
30 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), Self)
31 Операция — delete Self
32 Записывает в Self значение nullptr
```

<a id="sym-439409"></a>

## __anonee2df0900111::BitReverse32

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 79 · function

```
uint32 __anonee2df0900111::BitReverse32(uint32 InValue)
```

AST · строки 79–88

```
81 Объявляет — uint32 rev = 0;
82 Цикл — for (int32 i = 0; i < 32; ++i)
84   Записывает в rev значение (rev << 1) | (InValue & 1)
85   Обновляет InValue операцией >>= с 1
87 Возвращает rev
```

<a id="sym-439410"></a>

## __anonee2df0900111::Make4CC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 90 · function

```
uint32 __anonee2df0900111::Make4CC(const uint8 A,const uint8 B,const uint8 C,const uint8 D)
```

AST · строки 90–93

```
92 Возвращает (static_cast<uint32>(A) << 24) | (static_cast<uint32>(B) << 16) | (static_cast<uint32>(C) << 8) | static_cast<uint32>(D)
```

<a id="sym-439411"></a>

## __anonee2df0900111::MakePrintable4CC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 95 · function

```
FString __anonee2df0900111::MakePrintable4CC(uint32 InFourCC)
```

AST · строки 95–107

```
97 Объявляет — TCHAR tc[4];
98 Записывает в tc[0] значение (TCHAR) ((InFourCC >> 24) & 255)
99 Записывает в tc[1] значение (TCHAR) ((InFourCC >> 16) & 255)
100 Записывает в tc[2] значение (TCHAR) ((InFourCC >> 8) & 255)
101 Записывает в tc[3] значение (TCHAR) ((InFourCC >> 0) & 255)
102 Цикл — for(int32 i=0;i<4; ++i)
104   Записывает в tc[i] значение tc[i] >= 32 && tc[i] <= 127 ? tc[i] : TCHAR(' ')
106 Возвращает FString::ConstructFromPtrSize(tc, 4)
```

<a id="sym-439412"></a>

## __anonee2df0900111::LexFromStringHex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 109 · function

```
void __anonee2df0900111::LexFromStringHex(int32 & OutValue,const TCHAR * Buffer)
```

AST · строки 109–112

```
111 Записывает в OutValue значение FCString::Strtoi(Buffer, nullptr, 16)
```

<a id="sym-439413"></a>

## __anonee2df0900111::LexFromStringHexU64

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 114 · function

```
void __anonee2df0900111::LexFromStringHexU64(uint64 & OutValue,const TCHAR * Buffer)
```

AST · строки 114–117

```
116 Записывает в OutValue значение FCString::Strtoui64(Buffer, nullptr, 16)
```

<a id="sym-439414"></a>

## __anonee2df0900111::GetTypeName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 120 · function

```
const TCHAR * __anonee2df0900111::GetTypeName(Electra::FCodecTypeFormat::EType InType)
```

AST · строки 120–142

```
122 Выбор ветви — switch(InType)
124   Ветка Electra::FCodecTypeFormat::EType::Video
126     Возвращает TEXT("video")
128   Ветка Electra::FCodecTypeFormat::EType::Audio
130     Возвращает TEXT("audio")
132   Ветка Electra::FCodecTypeFormat::EType::Subtitle
134     Возвращает TEXT("subtitle")
136   Ветка Electra::FCodecTypeFormat::EType::Timecode
138     Возвращает TEXT("timecode")
141 Возвращает TEXT("undefined")
```

<a id="sym-439415"></a>

## __anonee2df0900111::RemapLegacyFourCC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 145 · function

```
void __anonee2df0900111::RemapLegacyFourCC(Electra::FCodecTypeFormat & InOut)
```

AST · строки 145–151

```
147 Если (InOut.FourCC == Make4CC('.','m','p','3'))
149   Записывает в InOut.FourCC значение Make4CC('m','p','g','a')
```

<a id="sym-439416"></a>

## __anonee2df0900111::SetDefaultMimeTypeAndRFC6381For4CC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 156 · function

```
void __anonee2df0900111::SetDefaultMimeTypeAndRFC6381For4CC(Electra::FCodecTypeFormat & InOut)
```

AST · строки 156–224

```
158 Если (InOut.MimeType.IsEmpty())
160   Выбор ветви — switch(InOut.FourCC)
162     Ветка Make4CC('m','p','g','a')
164       Записывает в InOut.MimeType значение TEXT("audio/mpeg")
166       Записывает в InOut.RFC6381 значение TEXT("mp4a.40.34")
167       Выходит из ближайшего цикла или switch — break;
169     Ветка Make4CC('O','p','u','s')
171       Записывает в InOut.MimeType значение TEXT("audio/opus")
172       Если (InOut.RFC6381.IsEmpty())
174         Записывает в InOut.RFC6381 значение TEXT("opus")
176       Выходит из ближайшего цикла или switch — break;
178     Ветка Make4CC('f','L','a','C')
180       Записывает в InOut.MimeType значение TEXT("audio/flac")
181       Если (InOut.RFC6381.IsEmpty())
183         Записывает в InOut.RFC6381 значение TEXT("flac")
185       Выходит из ближайшего цикла или switch — break;
187     Ветка Make4CC('s','t','p','p')
189       Записывает в InOut.MimeType значение TEXT("application/ttml+xml")
190       Если (InOut.RFC6381.IsEmpty())
192         Записывает в InOut.RFC6381 значение TEXT("stpp.ttml.im1t")
194       Выходит из ближайшего цикла или switch — break;
196     Ветка Make4CC('w','v','t','t')
198       Записывает в InOut.MimeType значение TEXT("text/vtt")
199       Если (InOut.RFC6381.IsEmpty())
201         Записывает в InOut.RFC6381 значение TEXT("wvtt")
203       Выходит из ближайшего цикла или switch — break;
205     Ветка Make4CC('t','x','3','g')
207       Записывает в InOut.MimeType значение TEXT("application/mp4")
208       Если (InOut.RFC6381.IsEmpty())
210         Записывает в InOut.RFC6381 значение TEXT("tx3g")
212       Выходит из ближайшего цикла или switch — break;
214     Ветка default
216       Если (InOut.RFC6381.IsEmpty())
218         Записывает в InOut.RFC6381 значение MakePrintable4CC(InOut.FourCC)
220       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-439417"></a>

## __anonee2df0900111::ParseMimeType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 231 · function

```
bool __anonee2df0900111::ParseMimeType(FString & OutType,FString & OutSubType,TArray<FString> & OutCodecs,const FString & InMimeType)
```

AST · строки 231–269

```
233 Если (InMimeType.IsEmpty())
235   Возвращает false
237 Объявляет — int32 DelimiterPos = INDEX_NONE;
238 Объявляет — FString TypeSubType = InMimeType.FindChar(TCHAR(';'), DelimiterPos) ? InMimeType.Mid(0, DelimiterPos) : InMimeType;
239 Объявляет — FString Parameter = DelimiterPos != INDEX_NONE ? InMimeType.Mid(DelimiterPos+1) : FString();
240 Вызывает TypeSubType.TrimStartAndEndInline()
241 Если (!TypeSubType.FindChar(TCHAR('/'), DelimiterPos))
243   Возвращает false
245 Записывает в OutType значение TypeSubType.Mid(0, DelimiterPos)
246 Записывает в OutSubType значение TypeSubType.Mid(DelimiterPos+1)
247 Вызывает Parameter.TrimStartAndEndInline()
250 Если ((DelimiterPos = Parameter.Find(MimeType_CodecsPrefix)) != INDEX_NONE)
252   Объявляет — FString Codecs = Parameter.Mid(DelimiterPos + MimeType_CodecsPrefix.Len());
254   Вызывает Codecs.TrimQuotesInline()
256   Вызывает OutCodecs.Empty()
257   Вызывает Codecs.ParseIntoArray(OutCodecs, TEXT(","), true)
258   Цикл — for(int32 i=0; i<OutCodecs.Num(); ++i)
260     Вызывает OutCodecs[i].TrimStartAndEndInline()
261     Если (OutCodecs[i].IsEmpty())
263       Вызывает OutCodecs.RemoveAt(i)
264       Операция — --i
268 Возвращает true
```

<a id="sym-439418"></a>

## __anonee2df0900111::DetermineCodecTypeFromMimeType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 274 · function

```
void __anonee2df0900111::DetermineCodecTypeFromMimeType(Electra::FCodecTypeFormat & InOut)
```

AST · строки 274–346

```
276 Объявляет — Electra::FCodecTypeFormat::EType Type = Electra::FCodecTypeFormat::EType::Invalid;
278 Объявляет — FString MimeType, MimeSubtype;
279 Объявляет — TArray<FString> MimeCodecs;
280 Если (ParseMimeType(MimeType, MimeSubtype, MimeCodecs, InOut.MimeType))
282   Если (MimeType.Equals(MimeType_Video, ESearchCase::IgnoreCase))
284     Записывает в Type значение Electra::FCodecTypeFormat::EType::Video
286     Если (MimeSubtype.Equals(MimeSubType_MPA, ESearchCase::IgnoreCase) || MimeSubtype.Equals(MimeSubType_MP4A, ESearchCase::IgnoreCase) || MimeSubtype.Equals(MimeSubType_MP3, ESearchCase::IgnoreCase))
290       Записывает в Type значение Electra::FCodecTypeFormat::EType::Audio
293   Иначе
293     Если (MimeType.Equals(MimeType_Audio, ESearchCase::IgnoreCase))
295       Записывает в Type значение Electra::FCodecTypeFormat::EType::Audio
297     Иначе
297       Если (MimeType.Equals(MimeType_Text, ESearchCase::IgnoreCase))
299         Если (MimeSubtype.Equals(MimeSubType_VTT, ESearchCase::IgnoreCase))
301           Записывает в Type значение Electra::FCodecTypeFormat::EType::Subtitle
304       Иначе
304         Если (MimeType.Equals(MimeType_Application, ESearchCase::IgnoreCase))
306           Если (MimeSubtype.Equals(MimeSubType_TTMLXML, ESearchCase::IgnoreCase) || MimeSubtype.Equals(MimeSubType_MP4, ESearchCase::IgnoreCase))
309             Записывает в Type значение Electra::FCodecTypeFormat::EType::Subtitle
313   Если (InOut.Type != Electra::FCodecTypeFormat::EType::Invalid && Type != Electra::FCodecTypeFormat::EType::Invalid && InOut.Type != Type)
315     Вызывает UE_LOGF(LogElectraFormatUtils, Log, "Format was set as %ls but identifed as %ls from MIME type \"%ls\"", GetTypeName(InOut.Type), GetTypeName(Type), *InOut.MimeType)
319   Если (InOut.Type == Electra::FCodecTypeFormat::EType::Invalid)
321     Записывает в InOut.Type значение Type
325   Если (!MimeCodecs.IsEmpty())
331     Если (MimeCodecs.Num() == 1)
335       Если (InOut.RFC6381.IsEmpty())
337         Записывает в InOut.RFC6381 значение MimeCodecs[0]
340     Иначе
342       Вызывает UE_LOGF(LogElectraFormatUtils, Log, "The MIME type \"%ls\" specifies more than one codec. Ignoring all of them.", *InOut.MimeType)
```

<a id="sym-439419"></a>

## __anonee2df0900111::ParseCodecRFC_AVC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 348 · function

```
bool __anonee2df0900111::ParseCodecRFC_AVC(Electra::FCodecTypeFormat & InOut)
```

AST с фрагментами · строки 348–428

```
351 Объявляет — const FString& rfc(InOut.RFC6381);
352 Если (rfc.Len() < 4)
354   Возвращает false
357 Если (rfc[3] != TCHAR('1') && rfc[3] != TCHAR('3'))
359   Возвращает false
361 Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Video
362 Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
364   Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FVideo>()
366 Объявляет — uint32 Codec4CC = rfc[3] == TCHAR('1') ? Make4CC('a','v','c','1') : Make4CC('a','v','c','3');
367 Если (InOut.FourCC == 0)
369   Записывает в InOut.FourCC значение Codec4CC
371 Если (InOut.MimeType.IsEmpty())
373   Записывает в InOut.MimeType значение TEXT("video/H264")
377 Если (rfc.Len() > 5 && rfc[4] == TCHAR('.'))
379   Объявляет — Electra::FCodecTypeFormat::FVideo::FProfile pl;
380   Объявляет — FString Temp;
381   Объявляет — int32 TempValue;
382   Объявляет — int32 DotPos;
383   Вызывает rfc.FindLastChar(TCHAR('.'), DotPos)
385   Если (rfc.Len() == 11 && DotPos == 4)
387     Записывает в Temp значение rfc.Mid(5, 2)
388     Вызывает LexFromStringHex(TempValue, *Temp)
389     Записывает в pl.Profile значение TempValue
390     Записывает в Temp значение rfc.Mid(7, 2)
391     Вызывает LexFromStringHex(TempValue, *Temp)
392     Записывает в pl.Constraints значение TempValue
393     Записывает в Temp значение rfc.Mid(9, 2)
394     Вызывает LexFromStringHex(TempValue, *Temp)
395     Записывает в pl.Level значение TempValue
397   Иначе
397     Если (DotPos != INDEX_NONE)
399       Записывает в Temp значение rfc.Mid(5, DotPos-5)
400       Вызывает LexFromString(TempValue, *Temp)
401       Записывает в pl.Profile значение TempValue
402       Записывает в Temp значение rfc.Mid(DotPos+1)
403       Вызывает LexFromString(TempValue, *Temp)
404       Записывает в pl.Level значение TempValue
406     Иначе
408       Возвращает false
411   Если (InOut.FourCC && InOut.FourCC != Codec4CC)
413     Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x from RFC6381 \"%ls\"", InOut.FourCC, Codec4CC, *InOut.RFC6381)
415   Если (InOut.FourCC == Codec4CC)
417     Записывает в InOut.FourCC значение Codec4CC
418     Операция — Electra::FCodecTypeFormat::FVideo& vid(InOut.Properties.Get<Electra::FCodecTypeFormat::FVideo>())
419     Записывает в vid.Profile значение pl
421   Записывает в InOut.HumanReadableFormatInfo значение FString::Printf(TEXT("AVC, %s"), *ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetFormatInfo(pl.Profile, pl.Level, (uint32)pl.Constraints))
423 Иначе
425   Записывает в InOut.HumanReadableFormatInfo значение TEXT("AVC")
427 Возвращает true
```

<a id="sym-439420"></a>

## __anonee2df0900111::ParseCodecRFC_HEVC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 430 · function

```
bool __anonee2df0900111::ParseCodecRFC_HEVC(Electra::FCodecTypeFormat & InOut)
```

AST · строки 430–538

```
433 Объявляет — FString rfc(InOut.RFC6381);
434 Если (rfc.Len() < 4)
436   Возвращает false
438 Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Video
439 Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
441   Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FVideo>()
443 Объявляет — uint32 Codec4CC = rfc.StartsWith(TEXT("hev")) ? Make4CC('h','e','v','1') : Make4CC('h','v','c','1');
444 Если (InOut.FourCC == 0)
446   Записывает в InOut.FourCC значение Codec4CC
448 Если (InOut.MimeType.IsEmpty())
450   Записывает в InOut.MimeType значение TEXT("video/H265")
453 Объявляет — int32 DotPos;
454 Если (rfc.FindChar(TCHAR('.'), DotPos))
456   Объявляет — Electra::FCodecTypeFormat::FVideo::FProfile pl;
457   Объявляет — FString Temp;
458   Объявляет — int32 general_profile_space = 0;
459   Объявляет — int32 general_tier_flag = 0;
460   Объявляет — int32 general_profile_idc = 0;
461   Объявляет — int32 general_level_idc = 0;
462   Объявляет — uint32 general_profile_compatibility_flag = 0;
463   Объявляет — uint64 contraint_flags = 0;
464   Вызывает rfc.RightChopInline(DotPos + 1)
466   Если (rfc[0] == TCHAR('A') || rfc[0] == TCHAR('B') || rfc[0] == TCHAR('C'))
468     Записывает в general_profile_space значение rfc[0] - TCHAR('A') + 1
469     Вызывает rfc.RightChopInline(1)
471   Иначе
471     Если (rfc[0] == TCHAR('a') || rfc[0] == TCHAR('b') || rfc[0] == TCHAR('c'))
473       Записывает в general_profile_space значение rfc[0] - TCHAR('a') + 1
474       Вызывает rfc.RightChopInline(1)
477   Если (rfc.FindChar(TCHAR('.'), DotPos))
479     Записывает в Temp значение rfc.Left(DotPos)
480     Вызывает rfc.RightChopInline(DotPos + 1)
481     Вызывает LexFromString(general_profile_idc, *Temp)
484   Если (rfc.FindChar(TCHAR('.'), DotPos))
486     Записывает в Temp значение rfc.Left(DotPos)
487     Вызывает rfc.RightChopInline(DotPos + 1)
488     Вызывает LexFromString(general_profile_compatibility_flag, *Temp)
491   Если (rfc[0] != TCHAR('L') && rfc[0] != TCHAR('H') && rfc[0] != TCHAR('l') && rfc[0] != TCHAR('h'))
493     Возвращает false
495   Иначе
495     Если (rfc[0] == TCHAR('H') || rfc[0] == TCHAR('h'))
497       Записывает в general_tier_flag значение 1
499   Вызывает rfc.RightChopInline(1)
501   Объявляет — FString ConstraintFlags;
502   Если (rfc.FindChar(TCHAR('.'), DotPos))
504     Записывает в ConstraintFlags значение rfc.Mid(DotPos + 1)
505     Вызывает rfc.LeftInline(DotPos)
506     Вызывает ConstraintFlags.ReplaceInline(TEXT("."), TEXT(""))
507     Обновляет ConstraintFlags операцией += с TEXT("000000000000")
508     Вызывает ConstraintFlags.LeftInline(12)
509     Вызывает LexFromStringHexU64(contraint_flags, *ConstraintFlags)
512   Вызывает LexFromString(general_level_idc, *rfc)
514   Записывает в pl.Profile значение general_profile_idc
515   Записывает в pl.Level значение general_level_idc
516   Записывает в pl.ProfileSpace значение general_profile_space
517   Записывает в pl.CompatibilityFlags значение BitReverse32(general_profile_compatibility_flag)
518   Записывает в pl.Tier значение general_tier_flag
519   Записывает в pl.Constraints значение contraint_flags
521   Если (InOut.FourCC && InOut.FourCC != Codec4CC)
523     Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x from RFC6381 \"%ls\"", InOut.FourCC, Codec4CC, *InOut.RFC6381)
525   Если (InOut.FourCC == Codec4CC)
527     Записывает в InOut.FourCC значение Codec4CC
528     Операция — Electra::FCodecTypeFormat::FVideo& vid(InOut.Properties.Get<Electra::FCodecTypeFormat::FVideo>())
529     Записывает в vid.Profile значение pl
531   Записывает в InOut.HumanReadableFormatInfo значение FString::Printf(TEXT("HEVC, %s"), *ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetFormatInfo(pl.Profile, pl.Level, pl.Constraints))
533 Иначе
535   Записывает в InOut.HumanReadableFormatInfo значение TEXT("HEVC")
537 Возвращает true
```

<a id="sym-439421"></a>

## __anonee2df0900111::ParseCodecRFC_VPx

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 540 · function

```
bool __anonee2df0900111::ParseCodecRFC_VPx(Electra::FCodecTypeFormat & InOut)
```

AST · строки 540–634

```
542 Если (InOut.RFC6381.StartsWith(TEXT("vp9")))
544   Вызывает InOut.RFC6381.RightChopInline(3)
545   Вызывает InOut.RFC6381.InsertAt(0, TEXT("vp09"))
547 Иначе
547   Если (InOut.RFC6381.StartsWith(TEXT("vp8")))
549     Вызывает InOut.RFC6381.RightChopInline(3)
550     Вызывает InOut.RFC6381.InsertAt(0, TEXT("vp08"))
552 Объявляет — FString rfc(InOut.RFC6381);
553 Если (rfc.Len() < 4)
555   Возвращает false
557 Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Video
558 Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
560   Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FVideo>()
562 Объявляет — uint32 Codec4CC = rfc.StartsWith(TEXT("vp08")) ? Make4CC('v','p','0','8') : Make4CC('v','p','0','9');
563 Если (InOut.FourCC == 0)
565   Записывает в InOut.FourCC значение Codec4CC
567 Если (InOut.FourCC && InOut.FourCC != Codec4CC)
569   Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x from RFC6381 \"%ls\"", InOut.FourCC, Codec4CC, *InOut.RFC6381)
570   Записывает в InOut.FourCC значение Codec4CC
572 Если (InOut.MimeType.IsEmpty())
574   Записывает в InOut.MimeType значение Codec4CC == Make4CC('v','p','0','8') ? TEXT("video/VP8") : TEXT("video/VP9")
577 Если (rfc.Len() > 4)
579   Объявляет — Electra::FCodecTypeFormat::FVideo::FProfile pl;
580   Объявляет — FString Temp;
581   Объявляет — int32 DotPos;
582   Если (rfc.FindChar(TCHAR('.'), DotPos))
584     Объявляет — int32 Components[8] {0}, NumComponents=0;
585     Вызывает rfc.RightChopInline(DotPos + 1)
586     Цикл с условием — while(rfc.Len() && NumComponents<UE_ARRAY_COUNT(Components))
588       Если (rfc.FindChar(TCHAR('.'), DotPos))
590         Записывает в Temp значение rfc.Left(DotPos)
591         Вызывает rfc.RightChopInline(DotPos + 1)
592         Вызывает LexFromString(Components[NumComponents++], *Temp)
594       Иначе
596         Вызывает LexFromString(Components[NumComponents++], *rfc)
597         Выходит из ближайшего цикла или switch — break;
601     Если (NumComponents < 3)
603       Возвращает false
606     Операция — Electra::FCodecTypeFormat::FVideo& vid(InOut.Properties.Get<Electra::FCodecTypeFormat::FVideo>())
607     Записывает в pl.Profile значение Components[0]
608     Записывает в pl.Level значение Components[1]
609     Записывает в vid.Profile значение pl
610     Записывает в vid.BitDepth значение Components[2]
611     Объявляет — Electra::FCodecTypeFormat::FVideo::FColorInfo ci;
612     Записывает в ci.chromaSubsampling значение 1
613     Записывает в ci.colourPrimaries значение 1
614     Записывает в ci.transferCharacteristics значение 1
615     Записывает в ci.matrixCoefficients значение 1
616     Записывает в ci.videoFullRangeFlag значение 0
617     Если (NumComponents > 3)
619       Записывает в ci.chromaSubsampling значение (uint8) Components[3]
620       Записывает в ci.colourPrimaries значение (uint8) Components[4]
621       Записывает в ci.transferCharacteristics значение (uint8) Components[5]
622       Записывает в ci.matrixCoefficients значение (uint8) Components[6]
623       Записывает в ci.videoFullRangeFlag значение (uint8) Components[7]
625     Записывает в vid.OptColorInfo значение ci
626     Записывает в InOut.HumanReadableFormatInfo значение FString::Printf(TEXT("VP%d, Profile %u, level %u.%u"), Codec4CC == Make4CC('v','p','0','8') ? 8 : 9, pl.Profile, pl.Level / 10, pl.Level % 10)
629 Иначе
631   Записывает в InOut.HumanReadableFormatInfo значение FString::Printf(TEXT("VP%d"), Codec4CC == Make4CC('v','p','0','8') ? 8 : 9)
633 Возвращает true
```

<a id="sym-439422"></a>

## __anonee2df0900111::ParseCodecRFC_AV1

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 636 · function

```
bool __anonee2df0900111::ParseCodecRFC_AV1(Electra::FCodecTypeFormat & InOut)
```

AST с фрагментами · строки 636–814

```
638 Объявляет — const FString& rfc(InOut.RFC6381);
639 Если (rfc.Len() < 4)
641   Возвращает false
643 Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Video
644 Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
646   Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FVideo>()
648 Объявляет — const uint32 Codec4CC = Make4CC('a','v','0','1');
649 Если (InOut.FourCC == 0)
651   Записывает в InOut.FourCC значение Codec4CC
653 Если (InOut.FourCC && InOut.FourCC != Codec4CC)
655   Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x from RFC6381 \"%ls\"", InOut.FourCC, Codec4CC, *InOut.RFC6381)
656   Записывает в InOut.FourCC значение Codec4CC
658 Если (InOut.MimeType.IsEmpty())
660   Записывает в InOut.MimeType значение TEXT("video/AV1")
662 Если (rfc.Len() > 4)
664   Объявляет — TArray<FString> Parts;
665   Вызывает rfc.ParseIntoArray(Parts, TEXT("."), false)
667   Если (Parts.Num() < 4)
669     Возвращает false
671   Объявляет — Electra::FCodecTypeFormat::FVideo::FProfile pl;
672   Объявляет — ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::FColorInfo av1Col;
673   Объявляет — int32 NumBitsLuma = 8;
674   Объявляет — auto ParseParts = [&]() -> bool { for(int32 i=1; i<Parts.Num(); ++i) { switch(i) { case 1: { // Profile. Has to be a single digit. if (Parts[i].Len() > 1) { return false; } LexFromString(pl.Profile, *Parts[i]); break; } case 2: { // Level and tier. Needs to be 2 digits and an 'M' or 'H'. if (Parts[i].Len() != 3 || (Parts[i][2]!=TCHAR('M') && Parts[i][2]!=TCHAR('m') && Parts[i][2]!=TCHAR('H') && Parts[i][2]!=TCHAR('h'))) { return false; } pl.Tier = Parts[i][2]==TCHAR('H') || Parts[i][2]==TCHAR('h') ? 1 : 0; Parts[i].LeftChopInline(1); LexFromString(pl.Level, *Parts[i]); break; } case 3: { // Bitdepth, 2 digits if (Parts[i].Len() != 2) { return false; } LexFromString(NumBitsLuma, *Parts[i]); break; } /* From this point on missing or malformed components are not critical. As per the standard: "If any character that is not '.', digits, part of the AV1 4CC, or a tier value is encountered,
							the string SHALL be interpreted ignoring all the characters starting from that character." */ case 4: { // Monochrome, 1 digit if (Parts[i].Len() != 1) { return true; } LexFromString(av1Col.monochrome, *Parts[i]); break; } case 5: { // Chroma subsampling, 3 digits if (Parts[i].Len() != 3) { return true; } if (FChar::IsDigit(Parts[i][0])) av1Col.chromaSubsamplingX = Parts[i][0]-TCHAR('0'); else return true; if (FChar::IsDigit(Parts[i][1])) av1Col.chromaSubsamplingY = Parts[i][1]-TCHAR('0'); else return true; if (FChar::IsDigit(Parts[i][2])) av1Col.chromaSamplingPosition = Parts[i][2]-TCHAR('0'); else return true; break; } case 6: { // colorPrimaries. if (Parts[i].Len() != 2) { return false; } LexFromString(av1Col.colorPrimaries, *Parts[i]); break; } case 7: { // transferCharacteristics. if (Parts[i].Len() != 2) { return false; } LexFromString(av1Col.transferCharacteristics, *Parts[i]); break; } case 8: { // matrixCoefficients. if (Parts[i].Len() != 2) { return false; } LexFromString(av1Col.matrixCoefficients, *Parts[i]); break; } case 9: { // videoFullRangeFlag. if (Parts[i].Len() != 1) { return false; } LexFromString(av1Col.videoFullRangeFlag, *Parts[i]); break; } default: { break; } } } return true; };
787   Если (!ParseParts())
789     Возвращает false
792   Операция — Electra::FCodecTypeFormat::FVideo& vid(InOut.Properties.Get<Electra::FCodecTypeFormat::FVideo>())
793   Записывает в vid.Profile значение pl
794   Записывает в vid.BitDepth значение NumBitsLuma
795   Объявляет — Electra::FCodecTypeFormat::FVideo::FColorInfo ci;
796   Записывает в ci.colourPrimaries значение av1Col.colorPrimaries
797   Записывает в ci.transferCharacteristics значение av1Col.transferCharacteristics
798   Записывает в ci.matrixCoefficients значение av1Col.matrixCoefficients
799   Записывает в ci.videoFullRangeFlag значение av1Col.videoFullRangeFlag
800   Объявляет — Electra::FCodecTypeFormat::FVideo::FColorInfo::FChromaInfo cri;
801   Записывает в cri.monochrome значение av1Col.monochrome
802   Записывает в cri.chromaSubsamplingX значение av1Col.chromaSubsamplingX
803   Записывает в cri.chromaSubsamplingY значение av1Col.chromaSubsamplingY
804   Записывает в cri.chromaSamplingPosition значение av1Col.chromaSamplingPosition
805   Записывает в ci.ChromaInfo значение cri
806   Записывает в vid.OptColorInfo значение ci
807   Записывает в InOut.HumanReadableFormatInfo значение FString::Printf(TEXT("AV1, %s"), *ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetFormatInfo(pl.Profile, pl.Level))
809 Иначе
811   Записывает в InOut.HumanReadableFormatInfo значение TEXT("AV1")
813 Возвращает true
```

<a id="sym-439423"></a>

## __anonee2df0900111::ParseCodecRFC_AV1::__anonee2df0900202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 675 · function

```
bool __anonee2df0900111::ParseCodecRFC_AV1::__anonee2df0900202()
```

Лямбда AST · строки 675–786

```
674 Захват лямбды — [&]
676 Цикл — for(int32 i=1; i<Parts.Num(); ++i)
678   Выбор ветви — switch(i)
680     Ветка 1
683       Если (Parts[i].Len() > 1)
685         Возвращает false
687       Вызывает LexFromString(pl.Profile, *Parts[i])
688       Выходит из ближайшего цикла или switch — break;
690     Ветка 2
693       Если (Parts[i].Len() != 3 || (Parts[i][2]!=TCHAR('M') && Parts[i][2]!=TCHAR('m') && Parts[i][2]!=TCHAR('H') && Parts[i][2]!=TCHAR('h')))
695         Возвращает false
697       Записывает в pl.Tier значение Parts[i][2]==TCHAR('H') || Parts[i][2]==TCHAR('h') ? 1 : 0
698       Вызывает Parts[i].LeftChopInline(1)
699       Вызывает LexFromString(pl.Level, *Parts[i])
700       Выходит из ближайшего цикла или switch — break;
702     Ветка 3
705       Если (Parts[i].Len() != 2)
707         Возвращает false
709       Вызывает LexFromString(NumBitsLuma, *Parts[i])
710       Выходит из ближайшего цикла или switch — break;
717     Ветка 4
720       Если (Parts[i].Len() != 1)
722         Возвращает true
724       Вызывает LexFromString(av1Col.monochrome, *Parts[i])
725       Выходит из ближайшего цикла или switch — break;
727     Ветка 5
730       Если (Parts[i].Len() != 3)
732         Возвращает true
734       Если (FChar::IsDigit(Parts[i][0]))
734         Записывает в av1Col.chromaSubsamplingX значение Parts[i][0]-TCHAR('0')
734       Иначе
734         Возвращает true
735       Если (FChar::IsDigit(Parts[i][1]))
735         Записывает в av1Col.chromaSubsamplingY значение Parts[i][1]-TCHAR('0')
735       Иначе
735         Возвращает true
736       Если (FChar::IsDigit(Parts[i][2]))
736         Записывает в av1Col.chromaSamplingPosition значение Parts[i][2]-TCHAR('0')
736       Иначе
736         Возвращает true
737       Выходит из ближайшего цикла или switch — break;
739     Ветка 6
742       Если (Parts[i].Len() != 2)
744         Возвращает false
746       Вызывает LexFromString(av1Col.colorPrimaries, *Parts[i])
747       Выходит из ближайшего цикла или switch — break;
749     Ветка 7
752       Если (Parts[i].Len() != 2)
754         Возвращает false
756       Вызывает LexFromString(av1Col.transferCharacteristics, *Parts[i])
757       Выходит из ближайшего цикла или switch — break;
759     Ветка 8
762       Если (Parts[i].Len() != 2)
764         Возвращает false
766       Вызывает LexFromString(av1Col.matrixCoefficients, *Parts[i])
767       Выходит из ближайшего цикла или switch — break;
769     Ветка 9
772       Если (Parts[i].Len() != 1)
774         Возвращает false
776       Вызывает LexFromString(av1Col.videoFullRangeFlag, *Parts[i])
777       Выходит из ближайшего цикла или switch — break;
779     Ветка default
781       Выходит из ближайшего цикла или switch — break;
785 Возвращает true
```

<a id="sym-439424"></a>

## __anonee2df0900111::MakeHumanReadableRFC_MP4A

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 818 · function

```
void __anonee2df0900111::MakeHumanReadableRFC_MP4A(Electra::FCodecTypeFormat & InOut,int32 InAudioObjectType,int32 InMpegVersion,int32 InLayer)
```

AST · строки 818–843

```
820 Если (InOut.FourCC == Make4CC('m','p','4','a'))
822   Если (InAudioObjectType)
824     Записывает в InOut.HumanReadableFormatInfo значение FString::Printf(TEXT("AAC (%s)"), InAudioObjectType==2 ? TEXT("LC") : InAudioObjectType==5 ? TEXT("SBR") : InAudioObjectType==29 ? TEXT("PS") : TEXT("unknown"))
826   Иначе
828     Записывает в InOut.HumanReadableFormatInfo значение TEXT("AAC")
831 Иначе
833   Объявляет — FString mp(InMpegVersion ? FString::Printf(TEXT("MPEG%d"), InMpegVersion) : TEXT("MPEG"));
834   Если (InLayer)
836     Записывает в InOut.HumanReadableFormatInfo значение FString::Printf(TEXT("%s layer %d"), *mp, InLayer)
838   Иначе
840     Записывает в InOut.HumanReadableFormatInfo значение FString::Printf(TEXT("%s audio"), *mp)
```

<a id="sym-439425"></a>

## __anonee2df0900111::ParseCodecRFC_MP4A

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 845 · function

```
bool __anonee2df0900111::ParseCodecRFC_MP4A(Electra::FCodecTypeFormat & InOut)
```

AST с фрагментами · строки 845–967

```
847 Объявляет — const FString& rfc(InOut.RFC6381);
848 Если (rfc.Len() < 4)
850   Возвращает false
852 Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Audio
853 Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FAudio>())
855   Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FAudio>()
857 Операция — Electra::FCodecTypeFormat::FAudio& aud(InOut.Properties.Get<Electra::FCodecTypeFormat::FAudio>())
859 Объявляет — TArray<FString> Parts;
860 Вызывает rfc.ParseIntoArray(Parts, TEXT("."))
861 Объявляет — uint32 Codec4CC = Make4CC('m','p','4','a');
862 Объявляет — int32 AudioObjectType = 0;
863 Объявляет — int32 Mpeg = 0;
864 Объявляет — int32 Layer = 0;
865 Если (Parts.Num() > 1)
867   Объявляет — int32 OTI = 0;
868   Вызывает LexFromStringHex(OTI, *Parts[1])
869   Выбор ветви — switch(static_cast<ElectraDecodersUtil::MPEG::FESDescriptor::FObjectTypeID>(OTI))
872     Ветка ElectraDecodersUtil::MPEG::FESDescriptor::FObjectTypeID::MPEG4_Audio
874       Если (Parts.Num() < 3)
876         Вызывает UE_LOGF(LogElectraFormatUtils, Log, "RFC6381 \"%ls\" type needs the audio type indicator", *InOut.RFC6381)
877         Возвращает false
879       Вызывает LexFromString(AudioObjectType, *Parts[2])
880       Выбор ветви — switch(AudioObjectType)
882         Ветка 2
883         Ветка 5
884         Ветка 29
886           Записывает в Codec4CC значение Make4CC('m','p','4','a')
887           Если (InOut.MimeType.IsEmpty())
889             Записывает в InOut.MimeType значение TEXT("audio/mp4")
891           Выходит из ближайшего цикла или switch — break;
893         Ветка 32
894         Ветка 33
895         Ветка 34
897           Записывает в Codec4CC значение Make4CC('m','p','g','a')
898           Если (InOut.MimeType.IsEmpty())
900             Записывает в InOut.MimeType значение TEXT("audio/mpeg")
902           Записывает в Layer значение AudioObjectType - 31
903           Записывает в Mpeg значение 1
904           Выходит из ближайшего цикла или switch — break;
906         Ветка default
909           Возвращает false
912       Выходит из ближайшего цикла или switch — break;
915     Ветка ElectraDecodersUtil::MPEG::FESDescriptor::FObjectTypeID::MPEG2_AAC_LC
917       Записывает в Codec4CC значение Make4CC('m','p','4','a')
918       Записывает в AudioObjectType значение 2
919       Если (InOut.MimeType.IsEmpty())
921         Записывает в InOut.MimeType значение TEXT("audio/mp4a")
923       Выходит из ближайшего цикла или switch — break;
926     Ветка ElectraDecodersUtil::MPEG::FESDescriptor::FObjectTypeID::MPEG2_Audio
928     Ветка ElectraDecodersUtil::MPEG::FESDescriptor::FObjectTypeID::MPEG1_Audio
930       Записывает в Mpeg значение static_cast<ElectraDecodersUtil::MPEG::FESDescriptor::FObjectTypeID>(OTI) == ElectraDecodersUtil::MPEG::FESDescriptor::FObjectTypeID::MPEG1_Audio ? 1 : 2
932       Записывает в Codec4CC значение Make4CC('m','p','g','a')
933       Если (InOut.MimeType.IsEmpty())
935         Записывает в InOut.MimeType значение TEXT("audio/mpeg")
937       Выходит из ближайшего цикла или switch — break;
939     Ветка default
941       Возвращает false
944   Если (!aud.ObjectType.IsType<Electra::FCodecTypeFormat::FAudio::FMPEGObjectType>())
946     Вызывает aud.ObjectType.Emplace<Electra::FCodecTypeFormat::FAudio::FMPEGObjectType>()
948   Операция — Electra::FCodecTypeFormat::FAudio::FMPEGObjectType& OT(aud.ObjectType.Get<Electra::FCodecTypeFormat::FAudio::FMPEGObjectType>())
949   Записывает в OT.ObjectType значение (uint32) OTI
950   Записывает в OT.AudioObjectType значение (uint32)AudioObjectType
951   Записывает в OT.MPEG значение Mpeg
952   Записывает в OT.Layer значение Layer
955 Если (InOut.FourCC == 0)
957   Записывает в InOut.FourCC значение Codec4CC
959 Если (InOut.FourCC && Codec4CC && InOut.FourCC != Codec4CC)
961   Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x from RFC6381 \"%ls\"", InOut.FourCC, Codec4CC, *InOut.RFC6381)
962   Записывает в InOut.FourCC значение Codec4CC
965 Вызывает MakeHumanReadableRFC_MP4A(InOut, AudioObjectType, Mpeg, Layer)
966 Возвращает true
```

<a id="sym-439426"></a>

## __anonee2df0900111::DetermineCodecTypeFromRFC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 970 · function

```
bool __anonee2df0900111::DetermineCodecTypeFromRFC(Electra::FCodecTypeFormat & InOut)
```

AST · строки 970–1052

```
972 Объявляет — bool bOk = true;
974 Если (!InOut.RFC6381.IsEmpty())
976   Если (InOut.RFC6381.StartsWith(CodecPrefix_AVC))
978     Записывает в bOk значение ParseCodecRFC_AVC(InOut)
980   Иначе
980     Если (InOut.RFC6381.StartsWith(CodecPrefix_HVC1) || InOut.RFC6381.StartsWith(CodecPrefix_HEV1))
982       Записывает в bOk значение ParseCodecRFC_HEVC(InOut)
984     Иначе
984       Если (InOut.RFC6381.StartsWith(CodecPrefix_VP08) || InOut.RFC6381.StartsWith(CodecPrefix_VP8))
986         Записывает в bOk значение ParseCodecRFC_VPx(InOut)
988       Иначе
988         Если (InOut.RFC6381.StartsWith(CodecPrefix_VP09) || InOut.RFC6381.StartsWith(CodecPrefix_VP9))
990           Записывает в bOk значение ParseCodecRFC_VPx(InOut)
992         Иначе
992           Если (InOut.RFC6381.StartsWith(CodecPrefix_AV1))
994             Записывает в bOk значение ParseCodecRFC_AV1(InOut)
996           Иначе
996             Если (InOut.RFC6381.StartsWith(CodecPrefix_MP4A))
998               Записывает в bOk значение ParseCodecRFC_MP4A(InOut)
1000             Иначе
1000               Если (InOut.RFC6381.StartsWith(CodecPrefix_Opus))
1002                 Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Audio
1003                 Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FAudio>())
1005                   Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FAudio>()
1007                 Записывает в InOut.FourCC значение Make4CC('O','p','u','s')
1008                 Записывает в InOut.HumanReadableFormatInfo значение TEXT("Opus")
1010               Иначе
1010                 Если (InOut.RFC6381.StartsWith(CodecPrefix_Flac))
1012                   Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Audio
1013                   Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FAudio>())
1015                     Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FAudio>()
1017                   Записывает в InOut.FourCC значение Make4CC('f','L','a','C')
1018                   Записывает в InOut.HumanReadableFormatInfo значение TEXT("Free Lossless Audio Codec (FLAC)")
1020                 Иначе
1020                   Если (InOut.RFC6381.StartsWith(CodecPrefix_WebVTT))
1022                     Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Subtitle
1023                     Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FSubtitle>())
1025                       Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FSubtitle>()
1027                     Записывает в InOut.FourCC значение Make4CC('w','v','t','t')
1028                     Записывает в InOut.HumanReadableFormatInfo значение TEXT("WebVTT")
1030                   Иначе
1030                     Если (InOut.RFC6381.StartsWith(CodecPrefix_TTML))
1032                       Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Subtitle
1033                       Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FSubtitle>())
1035                         Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FSubtitle>()
1037                       Записывает в InOut.FourCC значение Make4CC('s','t','p','p')
1038                       Записывает в InOut.HumanReadableFormatInfo значение TEXT("Timed Text (TTML)")
1040                     Иначе
1040                       Если (InOut.RFC6381.StartsWith(CodecPrefix_TX3G))
1042                         Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Subtitle
1043                         Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FSubtitle>())
1045                           Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FSubtitle>()
1047                         Записывает в InOut.FourCC значение Make4CC('t','x','3','g')
1048                         Записывает в InOut.HumanReadableFormatInfo значение TEXT("Timed Text (TX3G)")
1051 Возвращает bOk
```

<a id="sym-439427"></a>

## __anonee2df0900111::DetermineCodecTypeFromDCR_avcc

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1055 · function

```
int32 __anonee2df0900111::DetermineCodecTypeFromDCR_avcc(Electra::FCodecTypeFormat & InOut)
```

AST · строки 1055–1157

```
1057 Объявляет — const TArray<uint8>* avcC_Box = InOut.ExtraBoxes.Find(Make4CC('a','v','c','C'));
1059 Объявляет — bool bFromDCR = false;
1060 Если (!avcC_Box && InOut.DCR.Num() && (InOut.FourCC == Make4CC('a','v','c','1') || InOut.FourCC == Make4CC('a','v','c','3')))
1062   Вызывает InOut.ExtraBoxes.Emplace(Make4CC('a','v','c','C'), InOut.DCR)
1063   Записывает в avcC_Box значение InOut.ExtraBoxes.Find(Make4CC('a','v','c','C'))
1064   Записывает в bFromDCR значение true
1066 Если (avcC_Box)
1068   Если (InOut.MimeType.IsEmpty())
1070     Записывает в InOut.MimeType значение TEXT("video/H264")
1072   Объявляет — ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord dcr;
1073   Если (dcr.Parse(*avcC_Box))
1075     Записывает в InOut.DCR значение *avcC_Box
1076     Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Video
1077     Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
1079       Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FVideo>()
1081     Операция — Electra::FCodecTypeFormat::FVideo& vid(InOut.Properties.Get<Electra::FCodecTypeFormat::FVideo>())
1082     Если ((vid.Profile.Profile && vid.Profile.Profile != dcr.GetAVCProfileIndication()) || (vid.Profile.Level && vid.Profile.Level != dcr.GetAVCLevelIndication()))
1085       Вызывает UE_LOGF(LogElectraFormatUtils, Log, "AVC profile and level was set as %d,%d but specified as %d,%d in AVCDecoderConfigurationRecord", vid.Profile.Profile, vid.Profile.Level, dcr.GetAVCProfileIndication(), dcr.GetAVCLevelIndication())
1087     Записывает в vid.Profile.Profile значение dcr.GetAVCProfileIndication()
1088     Записывает в vid.Profile.Level значение dcr.GetAVCLevelIndication()
1089     Записывает в vid.Profile.Constraints значение dcr.GetProfileCompatibility()
1090     Записывает в InOut.CSD значение dcr.GetCodecSpecificData()
1091     Объявляет — int32 FourCC = InOut.CSD.IsEmpty() ? Make4CC('a','v','c','3') : Make4CC('a','v','c','1');
1092     Если (InOut.FourCC && InOut.FourCC != FourCC && FourCC == Make4CC('a','v','c','3'))
1094       Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x from AVCDecoderConfigurationRecord", InOut.FourCC, FourCC)
1096     Записывает в InOut.FourCC значение FourCC
1098     Записывает в vid.BitDepth значение dcr.GetBitDepthLuma()
1100     Объявляет — uint32 MaxWidth = 0;
1101     Объявляет — uint32 MaxHeight = 0;
1102     Объявляет — FFrameRate MaxResoFPS(0, 0);
1103     Цикл — for(int32 i=0,iMax=dcr.GetSequenceParameterSets().Num(); i<iMax; ++i)
1105       Объявляет — ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet sps;
1106       Если (ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(sps, dcr.GetSequenceParameterSets()[i]))
1108         Объявляет — uint32 w, h;
1109         Вызывает sps.GetDisplaySize(w, h)
1110         Если (w > MaxWidth || h > MaxHeight)
1112           Записывает в MaxWidth значение w > MaxWidth ? w : MaxWidth
1113           Записывает в MaxHeight значение h > MaxHeight ? h : MaxHeight
1115           Объявляет — ElectraDecodersUtil::FFractionalValue vuiTiming = sps.GetTiming();
1116           Если (vuiTiming.Num && vuiTiming.Denom)
1118             Объявляет — double fps = (double)vuiTiming.Num / vuiTiming.Denom;
1119             Объявляет — double cfps = MaxResoFPS.IsValid() ? MaxResoFPS.AsDecimal() : 0.0;
1120             Объявляет — double r = cfps / fps;
1122             Если ((r < 1.2 && r > 0.8) || (cfps == 0.0 && fps <= 240.0))
1124               Записывает в MaxResoFPS.Numerator значение (int32)vuiTiming.Num
1125               Записывает в MaxResoFPS.Denominator значение (int32)vuiTiming.Denom
1132     Если ((vid.Width && vid.Width != MaxWidth) || (vid.Height && vid.Height != MaxHeight))
1134       Вызывает UE_LOGF(LogElectraFormatUtils, Log, "Dimensions were set as %u*%u but given as %d*%d by the SPS", vid.Width, vid.Height, MaxWidth, MaxHeight)
1135       Записывает в vid.Width значение MaxWidth > 0 ? MaxWidth : vid.Width
1136       Записывает в vid.Height значение MaxHeight > 0 ? MaxHeight : vid.Height
1138     Иначе
1138       Если ((!vid.Width && MaxWidth) || (!vid.Height && MaxHeight))
1140         Записывает в vid.Width значение MaxWidth
1141         Записывает в vid.Height значение MaxHeight
1145     Если (MaxResoFPS.Numerator > 0)
1147       Записывает в vid.FrameRate значение MaxResoFPS
1150     Записывает в InOut.RFC6381 значение dcr.GetCodecSpecifierRFC6381(FourCC == Make4CC('a','v','c','1') ? TEXT("avc1") : TEXT("avc3"))
1151     Записывает в InOut.HumanReadableFormatInfo значение FString::Printf(TEXT("AVC, %s"), *ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetFormatInfo(vid.Profile.Profile, vid.Profile.Level, (uint32)vid.Profile.Constraints))
1152     Возвращает 1
1154   Возвращает bFromDCR ? 0 : -1
1156 Возвращает 0
```

<a id="sym-439428"></a>

## __anonee2df0900111::DetermineCodecTypeFromDCR_hvcc

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1159 · function

```
int32 __anonee2df0900111::DetermineCodecTypeFromDCR_hvcc(Electra::FCodecTypeFormat & InOut)
```

AST · строки 1159–1265

```
1161 Объявляет — const TArray<uint8>* hvcC_Box = InOut.ExtraBoxes.Find(Make4CC('h','v','c','C'));
1163 Объявляет — bool bFromDCR = false;
1164 Если (!hvcC_Box && InOut.DCR.Num() && (InOut.FourCC == Make4CC('h','v','c','1') || InOut.FourCC == Make4CC('h','e','v','1')))
1166   Вызывает InOut.ExtraBoxes.Emplace(Make4CC('h','v','c','C'), InOut.DCR)
1167   Записывает в hvcC_Box значение InOut.ExtraBoxes.Find(Make4CC('h','v','c','C'))
1168   Записывает в bFromDCR значение true
1170 Если (hvcC_Box)
1172   Если (InOut.MimeType.IsEmpty())
1174     Записывает в InOut.MimeType значение TEXT("video/H265")
1176   Объявляет — ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord dcr;
1177   Если (dcr.Parse(*hvcC_Box))
1179     Записывает в InOut.DCR значение *hvcC_Box
1180     Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Video
1181     Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
1183       Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FVideo>()
1185     Операция — Electra::FCodecTypeFormat::FVideo& vid(InOut.Properties.Get<Electra::FCodecTypeFormat::FVideo>())
1186     Если ((vid.Profile.Profile && vid.Profile.Profile != dcr.GetGeneralProfileIDC()) || (vid.Profile.Level && vid.Profile.Level != dcr.GetGeneralLevelIDC()))
1189       Вызывает UE_LOGF(LogElectraFormatUtils, Log, "HEVC profile and level was set as %d,%d but specified as %d,%d in HEVCDecoderConfigurationRecord", vid.Profile.Profile, vid.Profile.Level, dcr.GetGeneralProfileIDC(), dcr.GetGeneralLevelIDC())
1191     Записывает в vid.Profile.Tier значение dcr.GetGeneralTierFlag()
1192     Записывает в vid.Profile.ProfileSpace значение dcr.GetGeneralProfileSpace()
1193     Записывает в vid.Profile.Profile значение dcr.GetGeneralProfileIDC()
1194     Записывает в vid.Profile.Level значение dcr.GetGeneralLevelIDC()
1195     Записывает в vid.Profile.Constraints значение dcr.GetGeneralConstraintIndicatorFlags()
1196     Записывает в vid.Profile.CompatibilityFlags значение dcr.GetGeneralProfileCompatibilityFlags()
1197     Записывает в InOut.CSD значение dcr.GetCodecSpecificData()
1198     Объявляет — int32 FourCC = InOut.CSD.IsEmpty() ? Make4CC('h','e','v','1') : Make4CC('h','v','c','1');
1199     Если (InOut.FourCC && InOut.FourCC != FourCC && FourCC == Make4CC('h','e','v','1'))
1201       Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x from HEVCDecoderConfigurationRecord", InOut.FourCC, FourCC)
1203     Записывает в InOut.FourCC значение FourCC
1205     Записывает в vid.BitDepth значение 8 + dcr.GetBitDepthLumaMinus8()
1207     Объявляет — uint32 MaxWidth = 0;
1208     Объявляет — uint32 MaxHeight = 0;
1209     Объявляет — FFrameRate MaxResoFPS(0, 0);
1210     Цикл — for(int32 i=0,iMax=dcr.GetSequenceParameterSets().Num(); i<iMax; ++i)
1212       Объявляет — ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet sps;
1213       Если (ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(sps, dcr.GetSequenceParameterSets()[i]))
1215         Объявляет — uint32 w, h;
1216         Вызывает sps.GetDisplaySize(w, h)
1217         Если (w > MaxWidth || h > MaxHeight)
1219           Записывает в MaxWidth значение w > MaxWidth ? w : MaxWidth
1220           Записывает в MaxHeight значение h > MaxHeight ? h : MaxHeight
1222           Объявляет — ElectraDecodersUtil::FFractionalValue vuiTiming = sps.GetTiming();
1223           Если (vuiTiming.Num && vuiTiming.Denom)
1225             Объявляет — double fps = (double)vuiTiming.Num / vuiTiming.Denom;
1226             Объявляет — double cfps = MaxResoFPS.IsValid() ? MaxResoFPS.AsDecimal() : 0.0;
1227             Объявляет — double r = cfps / fps;
1229             Если ((r < 1.2 && r > 0.8) || (cfps == 0.0 && fps <= 240.0))
1231               Записывает в MaxResoFPS.Numerator значение (int32)vuiTiming.Num
1232               Записывает в MaxResoFPS.Denominator значение (int32)vuiTiming.Denom
1239     Если ((vid.Width && vid.Width != MaxWidth) || (vid.Height && vid.Height != MaxHeight))
1241       Вызывает UE_LOGF(LogElectraFormatUtils, Log, "Dimensions were set as %u*%u but given as %d*%d by the SPS", vid.Width, vid.Height, MaxWidth, MaxHeight)
1242       Записывает в vid.Width значение MaxWidth > 0 ? MaxWidth : vid.Width
1243       Записывает в vid.Height значение MaxHeight > 0 ? MaxHeight : vid.Height
1245     Иначе
1245       Если ((!vid.Width && MaxWidth) || (!vid.Height && MaxHeight))
1247         Записывает в vid.Width значение MaxWidth
1248         Записывает в vid.Height значение MaxHeight
1253     Если (MaxResoFPS.Numerator > 0)
1255       Записывает в vid.FrameRate значение MaxResoFPS
1258     Записывает в InOut.RFC6381 значение dcr.GetCodecSpecifierRFC6381(FourCC == Make4CC('h','e','v','1') ? TEXT("hev1") : TEXT("hvc1"))
1259     Записывает в InOut.HumanReadableFormatInfo значение FString::Printf(TEXT("HEVC, %s"), *ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetFormatInfo(vid.Profile.Profile, vid.Profile.Level, (uint32)vid.Profile.Constraints))
1260     Возвращает 1
1262   Возвращает bFromDCR ? 0 : -1
1264 Возвращает 0
```

<a id="sym-439429"></a>

## __anonee2df0900111::DetermineCodecTypeFromDCR_vpcc

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1267 · function

```
int32 __anonee2df0900111::DetermineCodecTypeFromDCR_vpcc(Electra::FCodecTypeFormat & InOut)
```

AST · строки 1267–1331

```
1269 Объявляет — const TArray<uint8>* vpcC_Box = InOut.ExtraBoxes.Find(Make4CC('v','p','c','C'));
1270 Объявляет — int32 DataOffset = 4;
1272 Объявляет — bool bFromDCR = false;
1273 Если (!vpcC_Box && InOut.DCR.Num() > 4 && (InOut.FourCC == Make4CC('v','p','0','8') || InOut.FourCC == Make4CC('v','p','0','9')))
1276   Записывает в DataOffset значение (InOut.DCR.Num() > 8 && (InOut.DCR[0] == 0 || InOut.DCR[0] == 1) && (InOut.DCR[1] == 0 && InOut.DCR[2] == 0 && InOut.DCR[3] == 0)) ? 4 : 0
1277   Вызывает InOut.ExtraBoxes.Emplace(Make4CC('v','p','c','C'), InOut.DCR)
1278   Записывает в vpcC_Box значение InOut.ExtraBoxes.Find(Make4CC('v','p','c','C'))
1279   Записывает в bFromDCR значение true
1281 Если (vpcC_Box && vpcC_Box->Num() > 4)
1283   Если (InOut.MimeType.IsEmpty())
1285     Записывает в InOut.MimeType значение InOut.FourCC == Make4CC('v','p','0','8') ? TEXT("video/VP8") : TEXT("video/VP9")
1287   Объявляет — ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord dcr;
1289   Объявляет — auto BoxData = MakeConstArrayView<const uint8>(vpcC_Box->GetData() + DataOffset, vpcC_Box->Num() - DataOffset);
1290   Если (dcr.Parse(InOut.FourCC == Make4CC('v','p','0','8') ? 8 : 9, BoxData))
1292     Записывает в InOut.DCR значение BoxData
1293     Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Video
1294     Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
1296       Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FVideo>()
1298     Операция — Electra::FCodecTypeFormat::FVideo& vid(InOut.Properties.Get<Electra::FCodecTypeFormat::FVideo>())
1299     Если ((vid.Profile.Profile && vid.Profile.Profile != dcr.GetProfile()) || (vid.Profile.Level && vid.Profile.Level != dcr.GetLevel()))
1302       Вызывает UE_LOGF(LogElectraFormatUtils, Log, "VPx profile and level was set as %d,%d but specified as %d,%d in VPCodecConfigurationRecord", vid.Profile.Profile, vid.Profile.Level, dcr.GetProfile(), dcr.GetLevel())
1304     Записывает в vid.Profile.Profile значение dcr.GetProfile()
1305     Записывает в vid.Profile.Level значение dcr.GetLevel()
1306     Записывает в InOut.CSD значение dcr.GetCodecSpecificData()
1308     Записывает в vid.BitDepth значение dcr.GetBitDepth()
1309     Объявляет — Electra::FCodecTypeFormat::FVideo::FColorInfo ci;
1310     Объявляет — const ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::FColorInfo& vpxCol = dcr.GetColorInfo();
1311     Записывает в ci.chromaSubsampling значение vpxCol.chromaSubsampling
1312     Записывает в ci.colourPrimaries значение vpxCol.colourPrimaries
1313     Записывает в ci.transferCharacteristics значение vpxCol.transferCharacteristics
1314     Записывает в ci.matrixCoefficients значение vpxCol.matrixCoefficients
1315     Записывает в ci.videoFullRangeFlag значение vpxCol.videoFullRangeFlag
1316     Записывает в vid.OptColorInfo значение ci
1318     Объявляет — FString rfc(FString::Printf(TEXT("vp0%d.%02d.%02d.%02d.%02d.%02d.%02d.%02d.%02d"), InOut.FourCC == Make4CC('v','p','0','8') ? 8 : 9, vid.Profile.Profile, vid.Profile.Level, vid.BitDepth,ci.chromaSubsampling, ci.colourPrimaries, ci.transferCharacteristics, ci.matrixCoefficients, ci.videoFullRangeFlag));
1320     Если (rfc.EndsWith(TEXT(".01.01.01.01.00")))
1322       Вызывает rfc.LeftChopInline(15)
1324     Записывает в InOut.RFC6381 значение MoveTemp(rfc)
1325     Записывает в InOut.HumanReadableFormatInfo значение FString::Printf(TEXT("VP%d, Profile %u, level %u.%u"), InOut.FourCC == Make4CC('v','p','0','8') ? 8 : 9, vid.Profile.Profile, vid.Profile.Level / 10, vid.Profile.Level % 10)
1326     Возвращает 1
1328   Возвращает bFromDCR ? 0 : -1
1330 Возвращает 0
```

<a id="sym-439430"></a>

## __anonee2df0900111::DetermineCodecTypeFromDCR_av1c

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1333 · function

```
int32 __anonee2df0900111::DetermineCodecTypeFromDCR_av1c(Electra::FCodecTypeFormat & InOut)
```

AST с фрагментами · строки 1333–1478

```
1335 Объявляет — const TArray<uint8>* av1C_Box = InOut.ExtraBoxes.Find(Make4CC('a','v','1','C'));
1337 Объявляет — bool bFromDCR = false;
1338 Если (!av1C_Box && InOut.DCR.Num() && InOut.FourCC == Make4CC('a','v','0','1'))
1340   Вызывает InOut.ExtraBoxes.Emplace(Make4CC('a','v','1','C'), InOut.DCR)
1341   Записывает в av1C_Box значение InOut.ExtraBoxes.Find(Make4CC('a','v','1','C'))
1342   Записывает в bFromDCR значение true
1344 Если (av1C_Box && av1C_Box->Num() > 4)
1346   Если (InOut.MimeType.IsEmpty())
1348     Записывает в InOut.MimeType значение TEXT("video/AV1")
1350   Объявляет — ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord dcr;
1351   Если (dcr.Parse(*av1C_Box))
1353     Записывает в InOut.DCR значение *av1C_Box
1354     Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Video
1355     Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
1357       Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FVideo>()
1359     Операция — Electra::FCodecTypeFormat::FVideo& vid(InOut.Properties.Get<Electra::FCodecTypeFormat::FVideo>())
1360     Если ((vid.Profile.Profile && vid.Profile.Profile != dcr.GetProfile()) || (vid.Profile.Level && vid.Profile.Level != dcr.GetLevel()))
1363       Вызывает UE_LOGF(LogElectraFormatUtils, Log, "AV1 profile and level was set as %d,%d but specified as %d,%d in AV1CodecConfigurationRecord", vid.Profile.Profile, vid.Profile.Level, dcr.GetProfile(), dcr.GetLevel())
1365     Записывает в vid.Profile.Profile значение dcr.GetProfile()
1366     Записывает в vid.Profile.Level значение dcr.GetLevel()
1367     Записывает в InOut.CSD значение dcr.GetCodecSpecificData()
1368     Если (!InOut.CSD.IsEmpty())
1370       Объявляет — const uint8* CurrentOBU = InOut.CSD.GetData();
1371       Объявляет — const uint8* EndOfOBUs = CurrentOBU + InOut.CSD.Num();
1372       Цикл с условием — while(CurrentOBU < EndOfOBUs)
1374         Объявляет — const uint8 OBUheaderByte = *CurrentOBU;
1375         Если ((OBUheaderByte & 0x80) != 0)
1377           Вызывает UE_LOGF(LogElectraFormatUtils, Log, "obu_forbidden_bit not zero")
1378           Возвращает -1
1380         Объявляет — const ElectraDecodersUtil::AV1Video::EOBUType OBUtype = (const ElectraDecodersUtil::AV1Video::EOBUType)(OBUheaderByte >> 3);
1381         Объявляет — const uint8 obu_extension_flag = (OBUheaderByte >> 2) & 1;
1382         Объявляет — const uint8 obu_has_size_field = (OBUheaderByte >> 1) & 1;
1383         Объявляет — const uint8 obu_reserved_1bit = OBUheaderByte & 1;
1384         Обновляет CurrentOBU операцией += с obu_extension_flag ? 2 : 1
1385         Объявляет — uint32 obu_size;
1386         Объявляет — uint32 nr = 0;
1387         Если (obu_has_size_field)
1389           Объявляет — ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1 bs(CurrentOBU, EndOfOBUs - CurrentOBU);
1390           Записывает в obu_size значение bs.leb128(nr)
1391           Обновляет CurrentOBU операцией += с nr
1393         Иначе
1395           Записывает в obu_size значение EndOfOBUs - CurrentOBU
1398         Если (OBUtype == ElectraDecodersUtil::AV1Video::EOBUType::OBU_SEQUENCE_HEADER)
1400           Объявляет — ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1 bs(CurrentOBU, obu_size);
1401           Объявляет — ElectraDecodersUtil::AV1Video::FSequenceHeader sh;
1402           Если (!sh.ParseFrom(bs))
1404             Вызывает UE_LOGF(LogElectraFormatUtils, Log, "Failed to parse sequence_header_obu")
1405             Возвращает -1
1409           Объявляет — uint32 w = 1 + sh.max_frame_width_minus_1;
1410           Объявляет — uint32 h = 1 + sh.max_frame_height_minus_1;
1411           Если ((vid.Width && vid.Width != w) || (vid.Height && vid.Height != h))
1414             Вызывает UE_LOGF(LogElectraFormatUtils, Log, "Dimensions were set as %u*%u but given as %d*%d by the sequence header", vid.Width, vid.Height, w, h)
1415             Записывает в vid.Width значение w ? w : vid.Width
1416             Записывает в vid.Height значение h ? h : vid.Height
1418           Иначе
1418             Если ((!vid.Width && w) || (!vid.Height && h))
1420               Записывает в vid.Width значение w
1421               Записывает в vid.Height значение h
1424         Ветка препроцессора — #if 0
1426           Объявляет — else if (OBUtype == ElectraDecodersUtil::AV1Video::EOBUType::OBU_METADATA)
1428           Объявляет — ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1 bs(CurrentOBU, obu_size);
1429           Объявляет — const ElectraDecodersUtil::AV1Video::EMetadataType MetadataType = (const ElectraDecodersUtil::AV1Video::EMetadataType)(bs.leb128(nr));
1430           Выбор ветви — switch(MetadataType)
1432             Ветка ElectraDecodersUtil::AV1Video::EMetadataType::METADATA_TYPE_HDR_CLL
1434               Объявляет — ElectraDecodersUtil::AV1Video::FMetadata_hdr_cll cll;
1435               Если (cll.ParseFrom(bs))
1439               Выходит из ближайшего цикла или switch — break;
1441             Ветка ElectraDecodersUtil::AV1Video::EMetadataType::METADATA_TYPE_HDR_MDCV
1443               Объявляет — ElectraDecodersUtil::AV1Video::FMetadata_hdr_mdvc mdcv;
1444               Если (mdcv.ParseFrom(bs))
1448               Выходит из ближайшего цикла или switch — break;
1453         Обновляет CurrentOBU операцией += с obu_size
1457     Записывает в vid.BitDepth значение dcr.GetBitDepth()
1458     Объявляет — Electra::FCodecTypeFormat::FVideo::FColorInfo ci;
1459     Объявляет — const ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::FColorInfo& av1Col = dcr.GetColorInfo();
1460     Записывает в ci.colourPrimaries значение av1Col.colorPrimaries
1461     Записывает в ci.transferCharacteristics значение av1Col.transferCharacteristics
1462     Записывает в ci.matrixCoefficients значение av1Col.matrixCoefficients
1463     Записывает в ci.videoFullRangeFlag значение av1Col.videoFullRangeFlag
1464     Объявляет — Electra::FCodecTypeFormat::FVideo::FColorInfo::FChromaInfo cri;
1465     Записывает в cri.monochrome значение av1Col.monochrome
1466     Записывает в cri.chromaSubsamplingX значение av1Col.chromaSubsamplingX
1467     Записывает в cri.chromaSubsamplingY значение av1Col.chromaSubsamplingY
1468     Записывает в cri.chromaSamplingPosition значение av1Col.chromaSamplingPosition
1469     Записывает в ci.ChromaInfo значение cri
1470     Записывает в vid.OptColorInfo значение ci
1471     Записывает в InOut.RFC6381 значение dcr.GetCodecSpecifierRFC6381()
1472     Записывает в InOut.HumanReadableFormatInfo значение dcr.GetFormatInfo()
1473     Возвращает 1
1475   Возвращает bFromDCR ? 0 : -1
1477 Возвращает 0
```

<a id="sym-439431"></a>

## __anonee2df0900111::DetermineCodecTypeFromDCR_mp4a

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1480 · function

```
int32 __anonee2df0900111::DetermineCodecTypeFromDCR_mp4a(Electra::FCodecTypeFormat & InOut)
```

AST · строки 1480–1642

```
1482 Объявляет — const TArray<uint8>* esds_Box = InOut.ExtraBoxes.Find(Make4CC('e','s','d','s'));
1484 Если (!esds_Box)
1486   Если (const TArray<uint8>* wave_Box = InOut.ExtraBoxes.Find(Make4CC('w','a','v','e')))
1488     Объявляет — TArray<TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>> ChildBoxes;
1489     Если (MP4Utilities::FMP4BoxLocator::LocateAndReadBoxesFromBuffer(ChildBoxes, *wave_Box))
1491       Если (auto ESDS = ChildBoxes.FindByPredicate([](const TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>& e) { return e->Type == MP4Utilities::MakeBoxAtom('e','s','d','s');} ))
1493         Вызывает InOut.ExtraBoxes.Emplace(Make4CC('e','s','d','s'), (*ESDS)->DataBuffer)
1494         Записывает в esds_Box значение InOut.ExtraBoxes.Find(Make4CC('e','s','d','s'))
1500 Объявляет — bool bFromDCR = false;
1501 Если (!esds_Box && InOut.DCR.Num() && InOut.FourCC == Make4CC('m','p','4','a'))
1503   Вызывает InOut.ExtraBoxes.Emplace(Make4CC('e','s','d','s'), InOut.DCR)
1504   Записывает в esds_Box значение InOut.ExtraBoxes.Find(Make4CC('e','s','d','s'))
1505   Записывает в bFromDCR значение true
1508 Если (esds_Box && esds_Box->Num() > 4)
1510   Объявляет — ElectraDecodersUtil::MPEG::FESDescriptor esds;
1512   Объявляет — auto BoxData = MakeConstArrayView<const uint8>(esds_Box->GetData() + 4, esds_Box->Num() - 4);
1513   Если (!esds.Parse(BoxData))
1515     Возвращает bFromDCR ? 0 : -1
1517   Если (esds.GetStreamType() != ElectraDecodersUtil::MPEG::FESDescriptor::FStreamType::AudioStream)
1519     Возвращает 0
1521   Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FAudio>())
1523     Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FAudio>()
1525   Операция — Electra::FCodecTypeFormat::FAudio& aud(InOut.Properties.Get<Electra::FCodecTypeFormat::FAudio>())
1527   Если (!aud.ObjectType.IsType<Electra::FCodecTypeFormat::FAudio::FMPEGObjectType>())
1529     Вызывает aud.ObjectType.Emplace<Electra::FCodecTypeFormat::FAudio::FMPEGObjectType>()
1531   Операция — Electra::FCodecTypeFormat::FAudio::FMPEGObjectType& OT(aud.ObjectType.Get<Electra::FCodecTypeFormat::FAudio::FMPEGObjectType>())
1533   Объявляет — uint32 FourCC = 0;
1534   Записывает в OT.ObjectType значение (uint32) esds.GetObjectTypeID()
1535   Выбор ветви — switch(esds.GetObjectTypeID())
1538     Ветка ElectraDecodersUtil::MPEG::FESDescriptor::FObjectTypeID::MPEG4_Audio
1540       Объявляет — ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord dcr;
1541       Если (!(esds.GetCodecSpecificData().Num() && dcr.Parse(esds.GetCodecSpecificData())))
1543         Вызывает UE_LOGF(LogElectraFormatUtils, Log, "ESDescriptor lacks mandatory AudioSpecificConfig for ISO/IEC 14496-3 streams")
1544         Возвращает -1
1546       Записывает в InOut.DCR значение BoxData
1547       Записывает в InOut.CSD значение esds.GetCodecSpecificData()
1548       Записывает в InOut.RFC6381 значение dcr.GetCodecSpecifierRFC6381()
1550       Объявляет — uint32 NumChan = (uint32) ElectraDecodersUtil::MPEG::AACUtils::GetNumberOfChannelsFromChannelConfiguration(dcr.ChannelConfiguration);
1551       Объявляет — uint32 SmpRate = dcr.ExtSamplingFrequency ? dcr.ExtSamplingFrequency : dcr.SamplingRate;
1552       Записывает в aud.ChannelConfiguration значение dcr.ChannelConfiguration
1553       Если ((aud.NumChannels == 0) || (aud.NumChannels && NumChan && aud.NumChannels != NumChan))
1555         Записывает в aud.NumChannels значение NumChan
1557       Если ((aud.SampleRate == 0) || (aud.SampleRate && SmpRate && aud.SampleRate != SmpRate))
1559         Записывает в aud.SampleRate значение SmpRate
1561       Записывает в OT.AudioObjectType значение dcr.ExtAOT ? dcr.ExtAOT : dcr.AOT
1562       Выбор ветви — switch(OT.AudioObjectType)
1564         Ветка 2
1565         Ветка 5
1566         Ветка 29
1568           Записывает в FourCC значение Make4CC('m','p','4','a')
1569           Если (InOut.MimeType.IsEmpty())
1571             Записывает в InOut.MimeType значение TEXT("audio/mp4")
1573           Выходит из ближайшего цикла или switch — break;
1575         Ветка 32
1576         Ветка 33
1577         Ветка 34
1579           Записывает в FourCC значение Make4CC('m','p','g','a')
1580           Если (InOut.MimeType.IsEmpty())
1582             Записывает в InOut.MimeType значение TEXT("audio/mpeg")
1584           Записывает в OT.Layer значение OT.AudioObjectType - 31
1585           Записывает в OT.MPEG значение 1
1586           Выходит из ближайшего цикла или switch — break;
1588         Ветка default
1591           Возвращает -1
1594       Выходит из ближайшего цикла или switch — break;
1597     Ветка ElectraDecodersUtil::MPEG::FESDescriptor::FObjectTypeID::MPEG2_AAC_LC
1599       Записывает в FourCC значение Make4CC('m','p','4','a')
1600       Записывает в OT.AudioObjectType значение 2
1601       Если (InOut.MimeType.IsEmpty())
1603         Записывает в InOut.MimeType значение TEXT("audio/mp4a")
1605       Записывает в InOut.RFC6381 значение FString::Printf(TEXT("mp4a.%02X"), (uint32)esds.GetObjectTypeID())
1606       Выходит из ближайшего цикла или switch — break;
1609     Ветка ElectraDecodersUtil::MPEG::FESDescriptor::FObjectTypeID::MPEG2_Audio
1611     Ветка ElectraDecodersUtil::MPEG::FESDescriptor::FObjectTypeID::MPEG1_Audio
1613       Записывает в OT.MPEG значение esds.GetObjectTypeID() == ElectraDecodersUtil::MPEG::FESDescriptor::FObjectTypeID::MPEG1_Audio ? 1 : 2
1614       Записывает в FourCC значение Make4CC('m','p','g','a')
1615       Если (InOut.MimeType.IsEmpty())
1617         Записывает в InOut.MimeType значение TEXT("audio/mpeg")
1619       Записывает в InOut.RFC6381 значение FString::Printf(TEXT("mp4a.%02X"), (uint32)esds.GetObjectTypeID())
1620       Выходит из ближайшего цикла или switch — break;
1622     Ветка default
1624       Возвращает -1
1628   Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Audio
1629   Если (InOut.FourCC == 0)
1631     Записывает в InOut.FourCC значение FourCC
1633   Если (InOut.FourCC && InOut.FourCC != FourCC)
1635     Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x from FESDescriptor", InOut.FourCC, FourCC)
1637   Записывает в InOut.FourCC значение FourCC
1638   Вызывает MakeHumanReadableRFC_MP4A(InOut, OT.AudioObjectType, OT.MPEG, OT.Layer)
1639   Возвращает 1
1641 Возвращает 0
```

<a id="sym-439432"></a>

## __anonee2df0900111::DetermineCodecTypeFromDCR_mp4a::__anonee2df0900302

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1491 · function

```
__anonee2df0900111::DetermineCodecTypeFromDCR_mp4a::__anonee2df0900302(const TSharedPtr<MP4Utilities::FMP4BoxData, ESPMode::ThreadSafe>& e)
```

Лямбда AST · строки 1491–1491

```
1491 Захват лямбды — []
1491 Возвращает e->Type == MP4Utilities::MakeBoxAtom('e','s','d','s')
```

<a id="sym-439433"></a>

## __anonee2df0900111::DetermineCodecTypeFromDCR_Opus

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1644 · function

```
int32 __anonee2df0900111::DetermineCodecTypeFromDCR_Opus(Electra::FCodecTypeFormat & InOut)
```

AST · строки 1644–1676

```
1646 Объявляет — const TArray<uint8>* dOps_Box = InOut.ExtraBoxes.Find(Make4CC('d','O','p','s'));
1648 Если (!dOps_Box && InOut.DCR.Num() && InOut.FourCC == Make4CC('O','p','u','s'))
1651   Если ((InOut.DCR.Num() == 11 && InOut.DCR[0] == 0 && InOut.DCR[10] == 0) || (InOut.DCR.Num() > 11 && InOut.DCR[0] == 0 && InOut.DCR.Num() == 11+InOut.DCR[10]))
1654     Вызывает InOut.ExtraBoxes.Emplace(Make4CC('d','O','p','s'), InOut.DCR)
1655     Записывает в dOps_Box значение InOut.ExtraBoxes.Find(Make4CC('d','O','p','s'))
1658 Если (dOps_Box)
1660   Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FAudio>())
1662     Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FAudio>()
1664   Записывает в InOut.DCR значение *dOps_Box
1665   Записывает в InOut.RFC6381 значение TEXT("opus")
1666   Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Audio
1667   Объявляет — uint32 FourCC = Make4CC('O','p','u','s');
1668   Если (InOut.FourCC && InOut.FourCC != FourCC)
1670     Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x", InOut.FourCC, FourCC)
1672   Записывает в InOut.FourCC значение FourCC
1673   Возвращает 1
1675 Возвращает 0
```

<a id="sym-439434"></a>

## __anonee2df0900111::DetermineCodecTypeFromDCR_Flac

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1678 · function

```
int32 __anonee2df0900111::DetermineCodecTypeFromDCR_Flac(Electra::FCodecTypeFormat & InOut)
```

AST · строки 1678–1726

```
1680 Объявляет — const TArray<uint8>* dfLa_Box = InOut.ExtraBoxes.Find(Make4CC('d','f','L','a'));
1681 Объявляет — int32 DataOffset = 4;
1683 Если (!dfLa_Box && InOut.DCR.Num() > 4 && InOut.FourCC == Make4CC('f','L','a','C'))
1686   Записывает в DataOffset значение (InOut.DCR.Num() > 4 && InOut.DCR[0] == 0 && (InOut.DCR[1] == 0 && InOut.DCR[2] == 0 && InOut.DCR[3] == 0)) ? 4 : 0
1688   Объявляет — auto BoxData = MakeConstArrayView<const uint8>(InOut.DCR.GetData() + DataOffset, InOut.DCR.Num() - DataOffset);
1689   Объявляет — int32 LenToGo = BoxData.Num();
1690   Объявляет — int32 Off = 0;
1691   Цикл с условием — while(LenToGo > 0)
1693     Объявляет — uint8 BlockType = BoxData[Off] & 0x7f;
1694     Объявляет — bool bIsLast = (BoxData[Off] & 0x80) != 0;
1695     Объявляет — int32 Len = (int32)((((uint32)BoxData[Off+1] << 16) | ((uint32)BoxData[Off+2] << 8) | (uint32)BoxData[Off+3]) + 4);
1696     Если (LenToGo - Len < 0)
1698       Возвращает 0
1700     Обновляет LenToGo операцией -= с Len
1701     Обновляет Off операцией += с Len
1703   Вызывает InOut.ExtraBoxes.Emplace(Make4CC('d','f','L','a'), InOut.DCR)
1704   Записывает в dfLa_Box значение InOut.ExtraBoxes.Find(Make4CC('d','f','L','a'))
1706 Если (dfLa_Box)
1708   Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FAudio>())
1710     Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FAudio>()
1713   Объявляет — auto BoxData = MakeConstArrayView<const uint8>(dfLa_Box->GetData() + DataOffset, dfLa_Box->Num() - DataOffset);
1714   Записывает в InOut.DCR значение BoxData
1715   Записывает в InOut.RFC6381 значение TEXT("flac")
1716   Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Audio
1717   Объявляет — uint32 FourCC = Make4CC('f','L','a','C');
1718   Если (InOut.FourCC && InOut.FourCC != FourCC)
1720     Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x", InOut.FourCC, FourCC)
1722   Записывает в InOut.FourCC значение FourCC
1723   Возвращает 1
1725 Возвращает 0
```

<a id="sym-439435"></a>

## __anonee2df0900111::DetermineCodecTypeFromDCR_tx3g

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1728 · function

```
int32 __anonee2df0900111::DetermineCodecTypeFromDCR_tx3g(Electra::FCodecTypeFormat & InOut)
```

AST · строки 1728–1758

```
1730 Объявляет — const TArray<uint8>* tx3g_Box = InOut.ExtraBoxes.Find(Make4CC('t','x','3','g'));
1732 Если (!tx3g_Box && InOut.DCR.Num() && InOut.FourCC == Make4CC('t','x','3','g'))
1736   Вызывает InOut.ExtraBoxes.Emplace(Make4CC('t','x','3','g'), InOut.DCR)
1737   Записывает в tx3g_Box значение InOut.ExtraBoxes.Find(Make4CC('t','x','3','g'))
1739 Если (tx3g_Box)
1741   Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FSubtitle>())
1743     Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FSubtitle>()
1745   Записывает в InOut.DCR значение *tx3g_Box
1746   Записывает в InOut.CSD значение *tx3g_Box
1747   Записывает в InOut.RFC6381 значение TEXT("tx3g")
1748   Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Subtitle
1749   Объявляет — uint32 FourCC = Make4CC('t','x','3','g');
1750   Если (InOut.FourCC && InOut.FourCC != FourCC)
1752     Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x", InOut.FourCC, FourCC)
1754   Записывает в InOut.FourCC значение FourCC
1755   Возвращает 1
1757 Возвращает 0
```

<a id="sym-439436"></a>

## __anonee2df0900111::DetermineCodecTypeFromDCR_wvtt

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1760 · function

```
int32 __anonee2df0900111::DetermineCodecTypeFromDCR_wvtt(Electra::FCodecTypeFormat & InOut)
```

AST · строки 1760–1790

```
1762 Объявляет — const TArray<uint8>* wvtt_Box = InOut.ExtraBoxes.Find(Make4CC('w','v','t','t'));
1764 Если (!wvtt_Box && InOut.DCR.Num() && InOut.FourCC == Make4CC('w','v','t','t'))
1768   Вызывает InOut.ExtraBoxes.Emplace(Make4CC('w','v','t','t'), InOut.DCR)
1769   Записывает в wvtt_Box значение InOut.ExtraBoxes.Find(Make4CC('w','v','t','t'))
1771 Если (wvtt_Box)
1773   Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FSubtitle>())
1775     Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FSubtitle>()
1777   Записывает в InOut.DCR значение *wvtt_Box
1778   Записывает в InOut.CSD значение *wvtt_Box
1779   Записывает в InOut.RFC6381 значение TEXT("wvtt")
1780   Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Subtitle
1781   Объявляет — uint32 FourCC = Make4CC('w','v','t','t');
1782   Если (InOut.FourCC && InOut.FourCC != FourCC)
1784     Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x", InOut.FourCC, FourCC)
1786   Записывает в InOut.FourCC значение FourCC
1787   Возвращает 1
1789 Возвращает 0
```

<a id="sym-439437"></a>

## __anonee2df0900111::DetermineCodecTypeFromDCR_stpp

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1792 · function

```
int32 __anonee2df0900111::DetermineCodecTypeFromDCR_stpp(Electra::FCodecTypeFormat & InOut)
```

AST · строки 1792–1815

```
1794 Объявляет — const TArray<uint8>* stpp_Box = InOut.ExtraBoxes.Find(Make4CC('s','t','p','p'));
1795 Если (stpp_Box)
1797   Если (!InOut.Properties.IsType<Electra::FCodecTypeFormat::FSubtitle>())
1799     Вызывает InOut.Properties.Emplace<Electra::FCodecTypeFormat::FSubtitle>()
1804   Записывает в InOut.RFC6381 значение TEXT("stpp.ttml.im1t")
1805   Записывает в InOut.Type значение Electra::FCodecTypeFormat::EType::Subtitle
1806   Объявляет — uint32 FourCC = Make4CC('s','t','p','p');
1807   Если (InOut.FourCC && InOut.FourCC != FourCC)
1809     Вызывает UE_LOGF(LogElectraFormatUtils, Log, "FourCC was set as %08x but identifed as %08x", InOut.FourCC, FourCC)
1811   Записывает в InOut.FourCC значение FourCC
1812   Возвращает 1
1814 Возвращает 0
```

<a id="sym-439438"></a>

## __anonee2df0900111::DetermineCodecTypeFromDCR

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1819 · function

```
bool __anonee2df0900111::DetermineCodecTypeFromDCR(Electra::FCodecTypeFormat & InOut)
```

AST · строки 1819–1857

```
1821 Объявляет — int32 Result = 0;
1824 Записывает в Result значение DetermineCodecTypeFromDCR_avcc(InOut)
1825 Если (Result)
1825   Возвращает Result < 0 ? false : true
1827 Записывает в Result значение DetermineCodecTypeFromDCR_hvcc(InOut)
1828 Если (Result)
1828   Возвращает Result < 0 ? false : true
1830 Записывает в Result значение DetermineCodecTypeFromDCR_vpcc(InOut)
1831 Если (Result)
1831   Возвращает Result < 0 ? false : true
1833 Записывает в Result значение DetermineCodecTypeFromDCR_av1c(InOut)
1834 Если (Result)
1834   Возвращает Result < 0 ? false : true
1837 Записывает в Result значение DetermineCodecTypeFromDCR_mp4a(InOut)
1838 Если (Result)
1838   Возвращает Result < 0 ? false : true
1840 Записывает в Result значение DetermineCodecTypeFromDCR_Opus(InOut)
1841 Если (Result)
1841   Возвращает /*Result < 0 ? false :*/ true
1843 Записывает в Result значение DetermineCodecTypeFromDCR_Flac(InOut)
1844 Если (Result)
1844   Возвращает /*Result < 0 ? false :*/ true
1847 Записывает в Result значение DetermineCodecTypeFromDCR_tx3g(InOut)
1848 Если (Result)
1848   Возвращает /*Result < 0 ? false :*/ true
1850 Записывает в Result значение DetermineCodecTypeFromDCR_wvtt(InOut)
1851 Если (Result)
1851   Возвращает /*Result < 0 ? false :*/ true
1853 Записывает в Result значение DetermineCodecTypeFromDCR_stpp(InOut)
1854 Если (Result)
1854   Возвращает /*Result < 0 ? false :*/ true
1856 Возвращает true
```

<a id="sym-439439"></a>

## __anonee2df0900111::ProcessExtraBoxes

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1862 · function

```
bool __anonee2df0900111::ProcessExtraBoxes(Electra::FCodecTypeFormat & InOut)
```

AST · строки 1862–1872

```
1864 Если (const TArray<uint8>* btrt_Box = InOut.ExtraBoxes.Find(Make4CC('b','t','r','t')))
1866   Объявляет — auto Btrt = StaticCastSharedPtr<MP4Boxes::FMP4BoxBTRT>(MP4Boxes::FMP4BoxBTRT::Create(nullptr, { *btrt_Box }));
1867   Записывает в InOut.Bitrate значение Btrt->GetMaxBitrate() ? Btrt->GetMaxBitrate() : InOut.Bitrate
1868   Записывает в InOut.AverageBitrate значение Btrt->GetAverageBitrate() ? Btrt->GetAverageBitrate() : InOut.AverageBitrate
1871 Возвращает true
```

<a id="sym-439440"></a>

## __anonee2df0900111::DetermineKeyframeMode

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1874 · function

```
bool __anonee2df0900111::DetermineKeyframeMode(Electra::FCodecTypeFormat & InOut)
```

AST · строки 1874–1912

```
1879 Если (InOut.KeyframeMode == Electra::FCodecTypeFormat::EKeyframeMode::Unknown)
1882   Если (InOut.Type == Electra::FCodecTypeFormat::EType::Audio || InOut.Type == Electra::FCodecTypeFormat::EType::Subtitle || InOut.Type == Electra::FCodecTypeFormat::EType::Timecode)
1884     Записывает в InOut.KeyframeMode значение Electra::FCodecTypeFormat::EKeyframeMode::OnlyKeyframes
1886   Иначе
1886     Если (InOut.Type == Electra::FCodecTypeFormat::EType::Video)
1890       Выбор ветви — switch(InOut.FourCC)
1892         Ветка Make4CC('a','v','c','1')
1893         Ветка Make4CC('a','v','c','3')
1894         Ветка Make4CC('h','e','v','1')
1895         Ветка Make4CC('h','v','c','1')
1896         Ветка Make4CC('v','p','0','8')
1897         Ветка Make4CC('v','p','0','9')
1898         Ветка Make4CC('a','v','0','1')
1900           Записывает в InOut.KeyframeMode значение Electra::FCodecTypeFormat::EKeyframeMode::DeltaFrames
1901           Выходит из ближайшего цикла или switch — break;
1903         Ветка default
1905           Записывает в InOut.KeyframeMode значение Electra::FCodecTypeFormat::EKeyframeMode::OnlyKeyframes
1906           Выходит из ближайшего цикла или switch — break;
1911 Возвращает true
```

<a id="sym-439441"></a>

## FElectraCodecFormatUtilsModularFeature::SetupCodecTypeFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1917 · function

```
bool FElectraCodecFormatUtilsModularFeature::SetupCodecTypeFormat(Electra::FCodecTypeFormat & InOutCodecTypeFormat,const FCodecTypeFormatParams & InCodecTypeFormatParams)
```

AST · строки 1917–1924

```
1919 Вызывает RemapLegacyFourCC(InOutCodecTypeFormat)
1920 Вызывает SetDefaultMimeTypeAndRFC6381For4CC(InOutCodecTypeFormat)
1921 Вызывает DetermineCodecTypeFromMimeType(InOutCodecTypeFormat)
1922 Объявляет — bool bOk = DetermineCodecTypeFromRFC(InOutCodecTypeFormat) && DetermineCodecTypeFromDCR(InOutCodecTypeFormat) && ProcessExtraBoxes(InOutCodecTypeFormat) && DetermineKeyframeMode(InOutCodecTypeFormat);
1923 Возвращает bOk
```

<a id="sym-439442"></a>

## FElectraCodecFormatUtilsModularFeature::SetupCodecTypeFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1926 · function

```
bool FElectraCodecFormatUtilsModularFeature::SetupCodecTypeFormat(Electra::FCodecTypeFormat & InOutCodecTypeFormat)
```

AST · строки 1926–1929

```
1928 Возвращает SetupCodecTypeFormat(InOutCodecTypeFormat, FCodecTypeFormatParams())
```

<a id="sym-439443"></a>

## FElectraCodecFormatUtilsModularFeature::PrepareCodecTypeFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.cpp, строка 1933 · function

```
bool FElectraCodecFormatUtilsModularFeature::PrepareCodecTypeFormat(Electra::FCodecTypeFormat & InOutCodecTypeFormat,const FCodecTypeFormatParams & InCodecTypeFormatParams)
```

Возвращает результат SetupCodecTypeFormat с аргументами InOutCodecTypeFormat, InCodecTypeFormatParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1933–1936

```
1935 Возвращает SetupCodecTypeFormat(InOutCodecTypeFormat, InCodecTypeFormatParams)
```

<a id="sym-439444"></a>

## FElectraCodecFormatUtilsModularFeature::Startup

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.h, строка 9 · prototype

```
void FElectraCodecFormatUtilsModularFeature::Startup()
```

[Разбор связанной реализации](symbols-0440.md#sym-439407)

<a id="sym-439445"></a>

## FElectraCodecFormatUtilsModularFeature::Shutdown

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.h, строка 10 · prototype

```
void FElectraCodecFormatUtilsModularFeature::Shutdown()
```

[Разбор связанной реализации](symbols-0440.md#sym-439408)

<a id="sym-439446"></a>

## FElectraCodecFormatUtilsModularFeature::~FElectraCodecFormatUtilsModularFeature

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.h, строка 12 · prototype

```
FElectraCodecFormatUtilsModularFeature::~FElectraCodecFormatUtilsModularFeature()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439447"></a>

## FElectraCodecFormatUtilsModularFeature::PrepareCodecTypeFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.h, строка 13 · prototype

```
bool FElectraCodecFormatUtilsModularFeature::PrepareCodecTypeFormat(Electra::FCodecTypeFormat & InOutCodecTypeFormat,const FCodecTypeFormatParams & InCodecTypeFormatParams)
```

[Разбор связанной реализации](symbols-0440.md#sym-439443)

<a id="sym-439448"></a>

## FElectraCodecFormatUtilsModularFeature::SetupCodecTypeFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.h, строка 15 · prototype

```
bool FElectraCodecFormatUtilsModularFeature::SetupCodecTypeFormat(Electra::FCodecTypeFormat & InOutCodecTypeFormat,const FCodecTypeFormatParams & InCodecTypeFormatParams)
```

[Разбор связанной реализации](symbols-0440.md#sym-439441)

<a id="sym-439449"></a>

## FElectraCodecFormatUtilsModularFeature::SetupCodecTypeFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraCodecFormatUtils.h, строка 16 · prototype

```
bool FElectraCodecFormatUtilsModularFeature::SetupCodecTypeFormat(Electra::FCodecTypeFormat & InOutCodecTypeFormat)
```

[Разбор связанной реализации](symbols-0440.md#sym-439442)

<a id="sym-439450"></a>

## ElectraDecodersUtil::PrepareCodecTypeFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraDecodersUtils.cpp, строка 9 · function

```
bool ElectraDecodersUtil::PrepareCodecTypeFormat(Electra::FCodecTypeFormat & InOutCodecTypeFormat)
```

Возвращает результат FElectraCodecFormatUtilsModularFeature::SetupCodecTypeFormat с аргументами InOutCodecTypeFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает FElectraCodecFormatUtilsModularFeature::SetupCodecTypeFormat(InOutCodecTypeFormat)
```

<a id="sym-439451"></a>

## ElectraDecodersUtil::GetVariantValueSafeI64

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraDecodersUtils.cpp, строка 15 · function

```
int64 ElectraDecodersUtil::GetVariantValueSafeI64(const TMap<FString,FVariant> & InFromMap,const FString & InName,int64 InDefaultValue)
```

AST · строки 15–67

```
17 Объявляет — int64 V = InDefaultValue;
18 Объявляет — const FVariant* Var = InFromMap.Find(InName);
19 Если (Var)
21   Если (Var->GetType() == EVariantTypes::Int32)
23     Записывает в V значение Var->GetValue<int32>()
25   Иначе
25     Если (Var->GetType() == EVariantTypes::Int64)
27       Записывает в V значение Var->GetValue<int64>()
29     Иначе
29       Если (Var->GetType() == EVariantTypes::UInt64)
31         Записывает в V значение (int64) Var->GetValue<uint64>()
33       Иначе
33         Если (Var->GetType() == EVariantTypes::UInt32)
35           Записывает в V значение (int64) Var->GetValue<uint32>()
37         Иначе
37           Если (Var->GetType() == EVariantTypes::Int16)
39             Записывает в V значение Var->GetValue<int16>()
41           Иначе
41             Если (Var->GetType() == EVariantTypes::Int8)
43               Записывает в V значение Var->GetValue<int8>()
45             Иначе
45               Если (Var->GetType() == EVariantTypes::UInt16)
47                 Записывает в V значение Var->GetValue<uint16>()
49               Иначе
49                 Если (Var->GetType() == EVariantTypes::UInt8)
51                   Записывает в V значение Var->GetValue<uint8>()
53                 Иначе
53                   Если (Var->GetType() == EVariantTypes::Float)
55                     Записывает в V значение (int64) Var->GetValue<float>()
57                   Иначе
57                     Если (Var->GetType() == EVariantTypes::Double)
59                       Записывает в V значение (int64) Var->GetValue<double>()
61                     Иначе
61                       Если (Var->GetType() == EVariantTypes::Bool)
63                         Записывает в V значение Var->GetValue<bool>() ? 1 : 0
66 Возвращает V
```

<a id="sym-439452"></a>

## ElectraDecodersUtil::GetVariantValueSafeU64

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraDecodersUtils.cpp, строка 70 · function

```
uint64 ElectraDecodersUtil::GetVariantValueSafeU64(const TMap<FString,FVariant> & InFromMap,const FString & InName,uint64 InDefaultValue)
```

AST · строки 70–122

```
72 Объявляет — uint64 V = InDefaultValue;
73 Объявляет — const FVariant* Var = InFromMap.Find(InName);
74 Если (Var)
76   Если (Var->GetType() == EVariantTypes::Int32)
78     Записывает в V значение Var->GetValue<int32>()
80   Иначе
80     Если (Var->GetType() == EVariantTypes::Int64)
82       Записывает в V значение (uint64) Var->GetValue<int64>()
84     Иначе
84       Если (Var->GetType() == EVariantTypes::UInt64)
86         Записывает в V значение Var->GetValue<uint64>()
88       Иначе
88         Если (Var->GetType() == EVariantTypes::UInt32)
90           Записывает в V значение Var->GetValue<uint32>()
92         Иначе
92           Если (Var->GetType() == EVariantTypes::Int16)
94             Записывает в V значение Var->GetValue<int16>()
96           Иначе
96             Если (Var->GetType() == EVariantTypes::Int8)
98               Записывает в V значение Var->GetValue<int8>()
100             Иначе
100               Если (Var->GetType() == EVariantTypes::UInt16)
102                 Записывает в V значение Var->GetValue<uint16>()
104               Иначе
104                 Если (Var->GetType() == EVariantTypes::UInt8)
106                   Записывает в V значение Var->GetValue<uint8>()
108                 Иначе
108                   Если (Var->GetType() == EVariantTypes::Float)
110                     Записывает в V значение (uint64) Var->GetValue<float>()
112                   Иначе
112                     Если (Var->GetType() == EVariantTypes::Double)
114                       Записывает в V значение (uint64) Var->GetValue<double>()
116                     Иначе
116                       Если (Var->GetType() == EVariantTypes::Bool)
118                         Записывает в V значение Var->GetValue<bool>() ? 1 : 0
121 Возвращает V
```

<a id="sym-439453"></a>

## ElectraDecodersUtil::GetVariantValueSafeDouble

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraDecodersUtils.cpp, строка 125 · function

```
double ElectraDecodersUtil::GetVariantValueSafeDouble(const TMap<FString,FVariant> & InFromMap,const FString & InName,double InDefaultValue)
```

AST · строки 125–173

```
127 Объявляет — double V = InDefaultValue;
128 Объявляет — const FVariant* Var = InFromMap.Find(InName);
129 Если (Var)
131   Если (Var->GetType() == EVariantTypes::Int32)
133     Записывает в V значение (double) Var->GetValue<int32>()
135   Иначе
135     Если (Var->GetType() == EVariantTypes::Int64)
137       Записывает в V значение (double) Var->GetValue<int64>()
139     Иначе
139       Если (Var->GetType() == EVariantTypes::UInt32)
141         Записывает в V значение (double) Var->GetValue<uint32>()
143       Иначе
143         Если (Var->GetType() == EVariantTypes::Int16)
145           Записывает в V значение (double) Var->GetValue<int16>()
147         Иначе
147           Если (Var->GetType() == EVariantTypes::Int8)
149             Записывает в V значение (double) Var->GetValue<int8>()
151           Иначе
151             Если (Var->GetType() == EVariantTypes::UInt16)
153               Записывает в V значение (double) Var->GetValue<uint16>()
155             Иначе
155               Если (Var->GetType() == EVariantTypes::UInt8)
157                 Записывает в V значение (double) Var->GetValue<uint8>()
159               Иначе
159                 Если (Var->GetType() == EVariantTypes::Float)
161                   Записывает в V значение (double) Var->GetValue<float>()
163                 Иначе
163                   Если (Var->GetType() == EVariantTypes::Double)
165                     Записывает в V значение (double) Var->GetValue<double>()
167                   Иначе
167                     Если (Var->GetType() == EVariantTypes::Bool)
169                       Записывает в V значение Var->GetValue<bool>() ? 1.0 : 0.0
172 Возвращает V
```

<a id="sym-439454"></a>

## ElectraDecodersUtil::GetVariantValueUInt8Array

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraDecodersUtils.cpp, строка 175 · function

```
TArray<uint8> ElectraDecodersUtil::GetVariantValueUInt8Array(const TMap<FString,FVariant> & InFromMap,const FString & InName)
```

AST · строки 175–186

```
177 Объявляет — const FVariant* Var = InFromMap.Find(InName);
178 Если (Var)
180   Если (Var->GetType() == EVariantTypes::ByteArray)
182     Возвращает Var->GetValue<TArray<uint8>>()
185 Возвращает TArray<uint8>()
```

<a id="sym-439455"></a>

## ElectraDecodersUtil::GetVariantValueFString

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/ElectraDecodersUtils.cpp, строка 188 · function

```
FString ElectraDecodersUtil::GetVariantValueFString(const TMap<FString,FVariant> & InFromMap,const FString & InName)
```

AST · строки 188–199

```
190 Объявляет — const FVariant* Var = InFromMap.Find(InName);
191 Если (Var)
193   Если (Var->GetType() == EVariantTypes::String)
195     Возвращает Var->GetValue<FString>()
198 Возвращает FString()
```

<a id="sym-439456"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::FImpl

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 21 · function

```
FElectraDecoderBitstreamProcessorVPx::FImpl::FImpl(EVersion InVersion)
```

AST · строки 21–23

```
22 Инициализирует — : Version(InVersion)
23 Пустое тело функции.
```

<a id="sym-439457"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 25 · function

```
void FElectraDecoderBitstreamProcessorVPx::FImpl::Clear()
```

AST · строки 25–32

```
27 Записывает в bSentColorimetry значение false
28 Записывает в bSentMDCV значение false
29 Записывает в bSentCLLI значение false
30 Вызывает LastVP9Header.Reset()
```

<a id="sym-439458"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 34 · function

```
FString FElectraDecoderBitstreamProcessorVPx::FImpl::GetLastError()
```

AST · строки 34–37

```
36 Возвращает LastErrorMessage
```

<a id="sym-439459"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 39 · function

```
bool FElectraDecoderBitstreamProcessorVPx::FImpl::ProcessInputForDecoding(bool & OutCSDChanged,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

AST с фрагментами · строки 39–107

```
41 Записывает в OutCSDChanged значение false
42 Обновляет InOutAccessUnit.Flags операцией &= с ~EElectraDecoderFlags::IsDiscardable
43 Если (Version == EVersion::VP8)
45   Объявляет — ElectraDecodersUtil::VPxVideo::FVP8UncompressedHeader Header;
46   Если (ElectraDecodersUtil::VPxVideo::ParseVP8UncompressedHeader(Header, InOutAccessUnit.Data, InOutAccessUnit.DataSize))
48     Если (Header.IsKeyframe())
50       Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::IsSyncSample
52     Иначе
54       Обновляет InOutAccessUnit.Flags операцией &= с ~EElectraDecoderFlags::IsSyncSample
56     Возвращает true
58   Иначе
60     Записывает в LastErrorMessage значение FString::Printf(TEXT("Failed to parse VP8 header"))
63 Иначе
63   Если (Version == EVersion::VP9)
65     Объявляет — ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader Header;
66     Если (!ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader(Header, InOutAccessUnit.Data, InOutAccessUnit.DataSize))
68       Записывает в LastErrorMessage значение FString::Printf(TEXT("Failed to parse VP9 header"))
69       Возвращает false
72     Если (Header.IsKeyframe())
74       Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::IsSyncSample
76       Если (LastVP9Header.IsSet())
78         Объявляет — const ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader& prv(LastVP9Header.GetValue());
79         Записывает в OutCSDChanged значение Header.frame_width != prv.frame_width || Header.frame_height != prv.frame_height || Header.render_width != prv.render_width || Header.render_height != prv.render_height || Header.profile_low_bit != prv.profile_low_bit || Header.profile_high_bit != prv.profile_high_bit || Header.ten_or_twelve_bit != prv.ten_or_twelve_bit || Header.color_space != prv.color_space || Header.color_range != prv.color_range || Header.subsampling_x != prv.subsampling_x || Header.subsampling_y != prv.subsampling_y
91       Записывает в LastVP9Header значение Header
93     Иначе
95       Обновляет InOutAccessUnit.Flags операцией &= с ~EElectraDecoderFlags::IsSyncSample
97     Ветка препроцессора — #if 0
99       Объявляет — TArray<uint8> ITUT35SidebandData = ElectraDecodersUtil::GetVariantValueUInt8Array(InAccessUnitSidebandData, TEXT("itu-t-35"));
100       Если (ITUT35SidebandData.Num())
104     Возвращает true
106 Возвращает false
```

<a id="sym-439460"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 109 · function

```
void FElectraDecoderBitstreamProcessorVPx::FImpl::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties)
```

AST · строки 109–131

```
111 Если (CurrentColorimetry.IsValid() && !bSentColorimetry)
113   Записывает в bSentColorimetry значение true
114   Объявляет — TConstArrayView<uint8> Colorimetry = MakeConstArrayView(reinterpret_cast<const uint8*>(CurrentColorimetry.Get()), sizeof(ElectraDecodersUtil::MPEG::FCommonColorimetry));
115   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::CommonColorimetry, TArray<uint8>(Colorimetry))
118 Если (CurrentMDCV.IsValid() && !bSentMDCV)
120   Записывает в bSentMDCV значение true
121   Объявляет — TConstArrayView<uint8> Params = MakeConstArrayView(reinterpret_cast<const uint8*>(CurrentMDCV.Get()), sizeof(ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume));
122   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::SeiMasteringDisplayColorVolume, TArray<uint8>(Params))
125 Если (CurrentCLLI.IsValid() && !bSentCLLI)
127   Записывает в bSentCLLI значение true
128   Объявляет — TConstArrayView<uint8> Params = MakeConstArrayView(reinterpret_cast<const uint8*>(CurrentCLLI.Get()), sizeof(ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info));
129   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::SeiContentLightLeveInfo, TArray<uint8>(Params))
```

<a id="sym-439461"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::SetColorimetryFromCOLRBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 133 · function

```
void FElectraDecoderBitstreamProcessorVPx::FImpl::SetColorimetryFromCOLRBox(const TArray<uint8> & InCOLRBox)
```

AST · строки 133–137

```
135 Записывает в COLRBox значение InCOLRBox
136 Вызывает UpdateCOLR()
```

<a id="sym-439462"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::SetMasteringDisplayColorVolumeFromMDCVBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 138 · function

```
void FElectraDecoderBitstreamProcessorVPx::FImpl::SetMasteringDisplayColorVolumeFromMDCVBox(const TArray<uint8> & InMDCVBox)
```

AST · строки 138–142

```
140 Записывает в MDCVBox значение InMDCVBox
141 Вызывает UpdateMDCV()
```

<a id="sym-439463"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::SetContentLightLevelInfoFromCLLIBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 143 · function

```
void FElectraDecoderBitstreamProcessorVPx::FImpl::SetContentLightLevelInfoFromCLLIBox(const TArray<uint8> & InCLLIBox)
```

AST · строки 143–147

```
145 Записывает в CLLIBox значение InCLLIBox
146 Вызывает UpdateCLLI()
```

<a id="sym-439464"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::SetContentLightLevelFromCOLLBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 148 · function

```
void FElectraDecoderBitstreamProcessorVPx::FImpl::SetContentLightLevelFromCOLLBox(const TArray<uint8> & InCOLLBox)
```

AST · строки 148–160

```
150 Если (InCOLLBox.Num() > 4)
152   Объявляет — uint8 BoxVersion = InCOLLBox[0];
153   Если (BoxVersion == 0)
156     Записывает в CLLIBox значение TArray<uint8>(InCOLLBox.GetData() + 4, InCOLLBox.Num() - 4)
159 Вызывает UpdateCLLI()
```

<a id="sym-439465"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::FImpl

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 162 · prototype

```
FElectraDecoderBitstreamProcessorVPx::FImpl::FImpl()
```

Явное объявление · строки 162–162

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-439466"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::UpdateCOLR

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 164 · function

```
void FElectraDecoderBitstreamProcessorVPx::FImpl::UpdateCOLR()
```

AST · строки 164–179

```
166 Если (COLRBox.IsEmpty())
168   Завершает вызов без значения
170 Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FCommonColorimetry, ESPMode::ThreadSafe> NewColorimetry = MakeShared<ElectraDecodersUtil::MPEG::FCommonColorimetry, ESPMode::ThreadSafe>();
171 Если (ElectraDecodersUtil::MPEG::ParseFromCOLRBox(*NewColorimetry, COLRBox))
173   Записывает в CurrentColorimetry значение MoveTemp(NewColorimetry)
175 Иначе
177   Записывает в LastErrorMessage значение TEXT("Failed to parse `colr` box data")
```

<a id="sym-439467"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::UpdateMDCV

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 181 · function

```
void FElectraDecoderBitstreamProcessorVPx::FImpl::UpdateMDCV()
```

AST · строки 181–196

```
183 Если (MDCVBox.IsEmpty())
185   Завершает вызов без значения
187 Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume, ESPMode::ThreadSafe> NewMDCV = MakeShared<ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume, ESPMode::ThreadSafe>();
188 Если (ElectraDecodersUtil::MPEG::ParseFromMDCVBox(*NewMDCV, MDCVBox))
190   Записывает в CurrentMDCV значение MoveTemp(NewMDCV)
192 Иначе
194   Записывает в LastErrorMessage значение TEXT("Failed to parse `mdcv` box data")
```

<a id="sym-439468"></a>

## FElectraDecoderBitstreamProcessorVPx::FImpl::UpdateCLLI

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 198 · function

```
void FElectraDecoderBitstreamProcessorVPx::FImpl::UpdateCLLI()
```

AST · строки 198–213

```
200 Если (CLLIBox.IsEmpty())
202   Завершает вызов без значения
204 Объявляет — TSharedPtr<ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info, ESPMode::ThreadSafe> NewCLLI = MakeShared<ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info, ESPMode::ThreadSafe>();
205 Если (ElectraDecodersUtil::MPEG::ParseFromCLLIBox(*NewCLLI, CLLIBox))
207   Записывает в CurrentCLLI значение MoveTemp(NewCLLI)
209 Иначе
211   Записывает в LastErrorMessage значение TEXT("Failed to parse `coll`/`clli` box data")
```

<a id="sym-439469"></a>

## FElectraDecoderBitstreamProcessorVPx::~FElectraDecoderBitstreamProcessorVPx

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 230 · function

```
FElectraDecoderBitstreamProcessorVPx::~FElectraDecoderBitstreamProcessorVPx()
```

AST · строки 230–232

```
231 Пустое тело функции.
```

<a id="sym-439470"></a>

## FElectraDecoderBitstreamProcessorVPx::FElectraDecoderBitstreamProcessorVPx

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 234 · function

```
FElectraDecoderBitstreamProcessorVPx::FElectraDecoderBitstreamProcessorVPx(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

AST · строки 234–261

```
236 Объявляет — uint32 Codec4CC = InInitialCodecFormat.FourCC;
237 Вызывает check(Codec4CC == ElectraDecodersUtil::Make4CC('v','p','0','8') || Codec4CC == ElectraDecodersUtil::Make4CC('v','p','0','9'))
239 Записывает в Impl значение MakePimpl<FImpl>(Codec4CC == ElectraDecodersUtil::Make4CC('v','p','0','8') ? FImpl::EVersion::VP8 : FImpl::EVersion::VP9)
240 Объявляет — const TArray<uint8>* colr_Box = InInitialCodecFormat.ExtraBoxes.Find(ElectraDecodersUtil::Make4CC('c','o','l','r'));
241 Объявляет — const TArray<uint8>* mdcv_Box = InInitialCodecFormat.ExtraBoxes.Find(ElectraDecodersUtil::Make4CC('m','d','c','v'));
242 Объявляет — const TArray<uint8>* coll_Box = InInitialCodecFormat.ExtraBoxes.Find(ElectraDecodersUtil::Make4CC('c','o','l','l'));
243 Объявляет — const TArray<uint8>* clli_Box = InInitialCodecFormat.ExtraBoxes.Find(ElectraDecodersUtil::Make4CC('c','l','l','i'));
245 Если (colr_Box)
247   Вызывает Impl->SetColorimetryFromCOLRBox(*colr_Box)
249 Если (mdcv_Box)
251   Вызывает Impl->SetMasteringDisplayColorVolumeFromMDCVBox(*mdcv_Box)
253 Если (coll_Box)
255   Вызывает Impl->SetContentLightLevelFromCOLLBox(*coll_Box)
257 Если (clli_Box)
259   Вызывает Impl->SetContentLightLevelInfoFromCLLIBox(*clli_Box)
```

<a id="sym-439471"></a>

## FElectraDecoderBitstreamProcessorVPx::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 263 · function

```
bool FElectraDecoderBitstreamProcessorVPx::WillModifyBitstreamInPlace()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 263–266

```
265 Возвращает false
```

<a id="sym-439472"></a>

## FElectraDecoderBitstreamProcessorVPx::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 268 · function

```
void FElectraDecoderBitstreamProcessorVPx::Clear()
```

Передаёт управление Impl->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 268–273

```
272 Вызывает Impl->Clear()
```

<a id="sym-439473"></a>

## FElectraDecoderBitstreamProcessorVPx::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 275 · function

```
IElectraDecoderBitstreamProcessor::EProcessResult FElectraDecoderBitstreamProcessorVPx::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

AST · строки 275–290

```
277 Если ((InOutAccessUnit.Flags & EElectraDecoderFlags::InputIsProcessed) == EElectraDecoderFlags::InputIsProcessed)
279   Возвращает EProcessResult::Ok
282 Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::InputIsProcessed
283 Объявляет — bool bCSDChanged = false;
284 Если (!Impl->ProcessInputForDecoding(bCSDChanged, InOutAccessUnit, InAccessUnitSidebandData))
286   Возвращает EProcessResult::Error
289 Возвращает bCSDChanged ? EProcessResult::CSDChanged : EProcessResult::Ok
```

<a id="sym-439474"></a>

## FElectraDecoderBitstreamProcessorVPx::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 292 · function

```
void FElectraDecoderBitstreamProcessorVPx::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

Передаёт управление Impl->SetPropertiesOnOutput с аргументами InOutProperties. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает Impl->SetPropertiesOnOutput(InOutProperties)
```

<a id="sym-439475"></a>

## FElectraDecoderBitstreamProcessorVPx::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraBitstreamProcessorVPx.cpp, строка 297 · function

```
FString FElectraDecoderBitstreamProcessorVPx::GetLastError()
```

Возвращает результат Impl->GetLastError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает Impl->GetLastError()
```

<a id="sym-439476"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraUtilsVPxVideo.cpp, строка 11 · function

```
FString ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetFormatInfo(uint32 InProfile,uint32 InLevel)
```

AST · строки 11–14

```
13 Возвращает FString::Printf(TEXT("Profile %u, level %d.%d"), InProfile, InLevel / 10, InLevel % 10)
```

<a id="sym-439477"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraUtilsVPxVideo.cpp, строка 16 · function

```
FString ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetFormatInfo()
```

AST · строки 16–19

```
18 Возвращает FString::Printf(TEXT("VP%d %s"), VPx, *GetFormatInfo(Profile, Level))
```

<a id="sym-439478"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraUtilsVPxVideo.cpp, строка 22 · function

```
bool ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::Parse(int32 InVP8Or9,const TConstArrayView<uint8> & InDCR)
```

AST · строки 22–73

```
24 Вызывает check(InVP8Or9 == 8 || InVP8Or9 == 9)
25 Записывает в VPx значение InVP8Or9
26 Вызывает CSD.Empty()
27 Вызывает RawData.Empty()
28 Если (InDCR.Num() < 8)
30   Возвращает false
32 Записывает в RawData значение InDCR
33 Объявляет — Electra::FElectraByteReader ByteReader(InDCR.GetData(), InDCR.Num());
35 Вызывает ByteReader.ReadByte(Profile)
36 Если (Profile > 3)
38   Возвращает false
40 Вызывает ByteReader.ReadByte(Level)
41 Если (Level != 0 && Level != 10 && Level != 11 && Level != 20 && Level != 21 && Level != 30 && Level != 31 && Level != 40 && Level != 41 && Level != 50 && Level != 51 && Level != 52 && Level != 60 && Level != 61 && Level != 62)
44   Возвращает false
46 Объявляет — uint8 b;
47 Вызывает ByteReader.ReadByte(b)
48 Записывает в BitDepth значение b >> 4
49 Если (BitDepth != 8 && BitDepth != 10 && BitDepth != 12)
51   Возвращает false
53 Записывает в ColorInfo.chromaSubsampling значение (b >> 1) & 7U
54 Если (ColorInfo.chromaSubsampling > 3)
56   Возвращает false
58 Записывает в ColorInfo.videoFullRangeFlag значение b & 1U
59 Вызывает ByteReader.ReadByte(ColorInfo.colourPrimaries)
60 Вызывает ByteReader.ReadByte(ColorInfo.transferCharacteristics)
61 Вызывает ByteReader.ReadByte(ColorInfo.matrixCoefficients)
63 Объявляет — uint16 csdSize;
64 Вызывает ByteReader.ReadByte(csdSize)
66 Если (csdSize && ByteReader.BytesRemaining() >= csdSize)
68   Вызывает CSD.Reserve(csdSize)
69   Вызывает CSD.SetNumUninitialized(csdSize)
70   Вызывает ByteReader.ReadBytes(CSD.GetData(), csdSize)
72 Возвращает true
```

<a id="sym-439479"></a>

## ElectraDecodersUtil::VPxVideo::GetVP9SuperframeSizes

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraUtilsVPxVideo.cpp, строка 79 · function

```
bool ElectraDecodersUtil::VPxVideo::GetVP9SuperframeSizes(TArray<uint32> & OutSizes,const void * Data,int64 Size)
```

AST · строки 79–117

```
81 Если (!Data || !Size)
83   Возвращает false
85 Объявляет — const uint8* Beg = reinterpret_cast<const uint8*>(Data);
86 Объявляет — const uint8* End = Beg + Size - 1;
90 Если ((*End & 0xe0) != 0xc0)
93   Вызывает OutSizes.Emplace(Size)
95 Иначе
98   Объявляет — uint32 BytesPerFrameSize = ((*End >> 3) & 3) + 1;
99   Объявляет — uint32 NumFramesInIndex = (*End & 7) + 1;
100   Объявляет — uint32 SizeOfIndex = 2 + NumFramesInIndex * BytesPerFrameSize;
101   Объявляет — const uint8* SuperframeIndex = End - SizeOfIndex + 1;
102   Если (*SuperframeIndex != *End)
105     Возвращает false
107   Цикл — for(uint32 i=0; i<NumFramesInIndex; ++i)
109     Объявляет — uint32& FrameSize = OutSizes.Emplace_GetRef(0);
110     Цикл — for(uint32 j=0; j<BytesPerFrameSize; ++j)
112       Обновляет FrameSize операцией |= с (uint32)*(++SuperframeIndex) << (j*8)
116 Возвращает true
```

<a id="sym-439480"></a>

## ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraUtilsVPxVideo.cpp, строка 119 · function

```
bool ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader(FVP9UncompressedHeader & OutHeader,const void * Data,int64 Size)
```

AST · строки 119–271

```
121 Объявляет — auto ReadColorConfig = [](FVP9UncompressedHeader& OutHeader, Electra::FBitstreamReader& BitReader) -> bool { if (OutHeader.GetProfile() >= 2) { OutHeader.ten_or_twelve_bit = BitReader.GetBits(1); } OutHeader.color_space = BitReader.GetBits(3); if (OutHeader.GetColorSpace() != FVP9UncompressedHeader::EColorSpace::CS_RGB) { OutHeader.color_range = BitReader.GetBits(1); if (OutHeader.GetProfile() == 1 || OutHeader.GetProfile() == 3) { OutHeader.subsampling_x = BitReader.GetBits(1); OutHeader.subsampling_y = BitReader.GetBits(1); if (BitReader.GetBits(1) != 0) { return false; } } else { OutHeader.subsampling_x = OutHeader.subsampling_y = 1; } } else { OutHeader.color_range = 1; if (OutHeader.GetProfile() == 1 || OutHeader.GetProfile() == 3) { OutHeader.subsampling_x = OutHeader.subsampling_y = 0; if (BitReader.GetBits(1) != 0) { return false; } } } return true; };
160 Объявляет — auto ReadFrameSize = [](FVP9UncompressedHeader& OutHeader, Electra::FBitstreamReader& BitReader) -> bool { OutHeader.frame_width = BitReader.GetBits(16) + 1; OutHeader.frame_height = BitReader.GetBits(16) + 1; return true; };
167 Объявляет — auto ReadRenderSize = [](FVP9UncompressedHeader& OutHeader, Electra::FBitstreamReader& BitReader) -> bool { if (BitReader.GetBits(1) /*render_and_frame_size_different*/) { OutHeader.render_width = BitReader.GetBits(16) + 1; OutHeader.render_height = BitReader.GetBits(16) + 1; } else { OutHeader.render_width = OutHeader.frame_width; OutHeader.render_height = OutHeader.frame_height; } return true; };
182 Если (!Data || !Size)
184   Возвращает false
186 Объявляет — Electra::FBitstreamReader BitReader(Data, (uint64) Size);
187 Если ((OutHeader.frame_marker = BitReader.GetBits(2)) != 2)
189   Возвращает false
191 Записывает в OutHeader.profile_low_bit значение BitReader.GetBits(1)
192 Записывает в OutHeader.profile_high_bit значение BitReader.GetBits(1)
193 Если (OutHeader.GetProfile() == 3)
195   Если (BitReader.GetBits(1) != 0)
197     Возвращает false
200 Если ((OutHeader.show_existing_frame = BitReader.GetBits(1)) == 1)
202   Записывает в OutHeader.frame_to_show_map_idx значение BitReader.GetBits(3)
203   Возвращает true
206 Записывает в OutHeader.frame_type значение BitReader.GetBits(1)
207 Записывает в OutHeader.show_frame значение BitReader.GetBits(1)
208 Записывает в OutHeader.error_resilient_mode значение BitReader.GetBits(1)
210 Если (OutHeader.frame_type == 0)
213   Если (BitReader.GetBits(8) != 0x49 || BitReader.GetBits(8) != 0x83 || BitReader.GetBits(8) != 0x42)
215     Возвращает false
218   Если (!ReadColorConfig(OutHeader, BitReader))
220     Возвращает false
223   Если (!ReadFrameSize(OutHeader, BitReader))
225     Возвращает false
228   Если (!ReadRenderSize(OutHeader, BitReader))
230     Возвращает false
233 Иначе
236   Записывает в OutHeader.intra_only значение OutHeader.show_frame == 0 ? BitReader.GetBits(1) : 0
237   Записывает в OutHeader.reset_frame_context значение OutHeader.error_resilient_mode == 0 ? BitReader.GetBits(2) : 0
238   Если (OutHeader.intra_only == 1)
240     Если (BitReader.GetBits(8) != 0x49 || BitReader.GetBits(8) != 0x83 || BitReader.GetBits(8) != 0x42)
242       Возвращает false
244     Если (OutHeader.GetProfile() > 0)
247       Если (!ReadColorConfig(OutHeader, BitReader))
249         Возвращает false
252     Иначе
254       Записывает в OutHeader.color_space значение 1
255       Записывает в OutHeader.subsampling_x значение OutHeader.subsampling_y = 1
257     Объявляет — uint8 refresh_frame_flags = BitReader.GetBits(8);
259     Если (!ReadFrameSize(OutHeader, BitReader))
261       Возвращает false
264     Если (!ReadRenderSize(OutHeader, BitReader))
266       Возвращает false
270 Возвращает true
```

<a id="sym-439481"></a>

## ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader::__anon9592af0a0102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraUtilsVPxVideo.cpp, строка 122 · function

```
bool ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader::__anon9592af0a0102(FVP9UncompressedHeader& OutHeader, Electra::FBitstreamReader& BitReader)
```

Лямбда AST · строки 122–158

```
121 Захват лямбды — []
123 Если (OutHeader.GetProfile() >= 2)
125   Записывает в OutHeader.ten_or_twelve_bit значение BitReader.GetBits(1)
127 Записывает в OutHeader.color_space значение BitReader.GetBits(3)
128 Если (OutHeader.GetColorSpace() != FVP9UncompressedHeader::EColorSpace::CS_RGB)
130   Записывает в OutHeader.color_range значение BitReader.GetBits(1)
131   Если (OutHeader.GetProfile() == 1 || OutHeader.GetProfile() == 3)
133     Записывает в OutHeader.subsampling_x значение BitReader.GetBits(1)
134     Записывает в OutHeader.subsampling_y значение BitReader.GetBits(1)
135     Если (BitReader.GetBits(1) != 0)
137       Возвращает false
140   Иначе
142     Записывает в OutHeader.subsampling_x значение OutHeader.subsampling_y = 1
145 Иначе
147   Записывает в OutHeader.color_range значение 1
148   Если (OutHeader.GetProfile() == 1 || OutHeader.GetProfile() == 3)
150     Записывает в OutHeader.subsampling_x значение OutHeader.subsampling_y = 0
151     Если (BitReader.GetBits(1) != 0)
153       Возвращает false
157 Возвращает true
```

<a id="sym-439482"></a>

## ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader::__anon9592af0a0202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraUtilsVPxVideo.cpp, строка 161 · function

```
bool ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader::__anon9592af0a0202(FVP9UncompressedHeader& OutHeader, Electra::FBitstreamReader& BitReader)
```

Лямбда AST · строки 161–165

```
160 Захват лямбды — []
162 Записывает в OutHeader.frame_width значение BitReader.GetBits(16) + 1
163 Записывает в OutHeader.frame_height значение BitReader.GetBits(16) + 1
164 Возвращает true
```

<a id="sym-439483"></a>

## ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader::__anon9592af0a0302

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraUtilsVPxVideo.cpp, строка 168 · function

```
bool ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader::__anon9592af0a0302(FVP9UncompressedHeader& OutHeader, Electra::FBitstreamReader& BitReader)
```

Лямбда AST · строки 168–180

```
167 Захват лямбды — []
169 Если (BitReader.GetBits(1) /*render_and_frame_size_different*/)
171   Записывает в OutHeader.render_width значение BitReader.GetBits(16) + 1
172   Записывает в OutHeader.render_height значение BitReader.GetBits(16) + 1
174 Иначе
176   Записывает в OutHeader.render_width значение OutHeader.frame_width
177   Записывает в OutHeader.render_height значение OutHeader.frame_height
179 Возвращает true
```

<a id="sym-439484"></a>

## ElectraDecodersUtil::VPxVideo::ParseVP8UncompressedHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/Google/ElectraUtilsVPxVideo.cpp, строка 275 · function

```
bool ElectraDecodersUtil::VPxVideo::ParseVP8UncompressedHeader(FVP8UncompressedHeader & OutHeader,const void * Data,int64 Size)
```

AST · строки 275–303

```
277 Если (!Data || !Size || Size < 3)
279   Возвращает false
282 Объявляет — const uint8* rb = reinterpret_cast<const uint8*>(Data);
283 Записывает в OutHeader.key_frame значение rb[0] & 1
284 Записывает в OutHeader.version значение (rb[0] >> 1) & 3
285 Записывает в OutHeader.is_experimental значение (rb[0] >> 3) & 1
286 Записывает в OutHeader.show_frame значение (rb[0] >> 4) & 1
288 Если (OutHeader.is_experimental)
290   Возвращает false
293 Если (OutHeader.IsKeyframe())
295   Если (Size < 10 || rb[3] != 0x9d || rb[4] != 0x01 || rb[5] != 0x2a)
297     Возвращает false
299   Записывает в OutHeader.horizontal_size_code значение (rb[6] + (((uint16)rb[7]) << 8)) & 0x3fff
300   Записывает в OutHeader.vertical_size_code значение (rb[8] + (((uint16)rb[9]) << 8)) & 0x3fff
302 Возвращает true
```

<a id="sym-439485"></a>

## FElectraDecoderBitstreamProcessorH264::FImpl::FBitstreamInfo::~FBitstreamInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 17 · prototype

```
FElectraDecoderBitstreamProcessorH264::FImpl::FBitstreamInfo::~FBitstreamInfo()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439486"></a>

## FElectraDecoderBitstreamProcessorH264::FImpl::ExtractSPS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 30 · function

```
ECSDResult FElectraDecoderBitstreamProcessorH264::FImpl::ExtractSPS(const TMap<FString,FVariant> & InFromMap,const TConstArrayView<uint8> & InInbandSPS)
```

AST · строки 30–170

```
32 Объявляет — TMap<uint32, ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet> NewSPSs;
34 Объявляет — auto ParseFromBitstream = [](TMap<uint32, ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet>& OutNewSPSs, const TConstArrayView<uint8>& InBitstream) -> bool { TArray<ElectraDecodersUtil::MPEG::H264::FNaluInfo> NALUs; if (!ensure(ElectraDecodersUtil::MPEG::H264::ParseBitstreamForNALUs(NALUs, InBitstream.GetData(), InBitstream.Num()))) { return false; } for(int32 i=0; i<NALUs.Num(); ++i) { if (NALUs[i].Type != 7) { continue; } if (!ensure(ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(OutNewSPSs, InBitstream.GetData() + NALUs[i].Offset + NALUs[i].UnitLength, NALUs[i].Size))) { return false; } } return true; };
55 Объявляет — auto AreSPSsIdentical = [](const TMap<uint32, ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet>& InA, const TMap<uint32, ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet>& InB) -> bool { if (InA.Num() != InB.Num()) { return false; } for(auto& aIt : InA) { auto pB = InB.Find(aIt.Key); if (!pB || aIt.Value.ProcessedBitstream != pB->ProcessedBitstream) { return false; } } return true; };
75 Если (InInbandSPS.Num())
77   Если (CurrentDecoderConfiguration == InInbandSPS)
79     Возвращает ECSDResult::Unchanged
81   Если (!ParseFromBitstream(NewSPSs, InInbandSPS))
83     Вызывает SPSs.Empty()
84     Возвращает ECSDResult::Error
86   Если (AreSPSsIdentical(NewSPSs, SPSs))
88     Записывает в CurrentDecoderConfiguration значение InInbandSPS
89     Возвращает ECSDResult::Unchanged
91   Записывает в SPSs значение MoveTemp(NewSPSs)
92   Записывает в CurrentDecoderConfiguration значение InInbandSPS
93   Возвращает SPSs.IsEmpty() ? ECSDResult::NoCSD : ECSDResult::Changed
97 Объявляет — TArray<uint8> ConfigData = ElectraDecodersUtil::GetVariantValueUInt8Array(InFromMap, AvccBoxName);
99 Если (ConfigData.IsEmpty())
101   Записывает в ConfigData значение ElectraDecodersUtil::GetVariantValueUInt8Array(InFromMap, DCRName)
103 Если (ConfigData.Num())
106   Если (ConfigData == CurrentDecoderConfiguration)
108     Возвращает ECSDResult::Unchanged
110   Объявляет — ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord dcr;
111   Если (!dcr.Parse(ConfigData))
113     Вызывает SPSs.Empty()
114     Возвращает ECSDResult::Error
117   Если (dcr.GetSequenceParameterSets().IsEmpty())
119     Если (SPSs.IsEmpty())
121       Возвращает ECSDResult::Error
123     Иначе
125       Возвращает ECSDResult::Unchanged
129   Объявляет — const TArray<TArray<uint8>>& dcrSPSs = dcr.GetSequenceParameterSets();
130   Цикл — for(int32 i=0; i<dcrSPSs.Num(); ++i)
132     Если (!ensure(ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(NewSPSs, dcrSPSs[i].GetData(), dcrSPSs[i].Num())))
134       Вызывает SPSs.Empty()
135       Возвращает ECSDResult::Error
138   Записывает в CurrentDecoderConfiguration значение MoveTemp(ConfigData)
139   Если (AreSPSsIdentical(NewSPSs, SPSs))
141     Возвращает ECSDResult::Unchanged
143   Записывает в SPSs значение MoveTemp(NewSPSs)
144   Возвращает SPSs.IsEmpty() ? ECSDResult::NoCSD : ECSDResult::Changed
147 Записывает в ConfigData значение ElectraDecodersUtil::GetVariantValueUInt8Array(InFromMap, CSDName)
148 Если (ConfigData.Num())
151   Если (ConfigData == CurrentDecoderConfiguration)
153     Возвращает ECSDResult::Unchanged
156   Если (!ParseFromBitstream(NewSPSs, ConfigData))
158     Вызывает SPSs.Empty()
159     Возвращает ECSDResult::Error
161   Если (AreSPSsIdentical(NewSPSs, SPSs))
163     Возвращает ECSDResult::Unchanged
165   Записывает в SPSs значение MoveTemp(NewSPSs)
166   Записывает в CurrentDecoderConfiguration значение ConfigData
167   Возвращает SPSs.IsEmpty() ? ECSDResult::NoCSD : ECSDResult::Changed
169 Возвращает ECSDResult::NoCSD
```

<a id="sym-439487"></a>

## FElectraDecoderBitstreamProcessorH264::FImpl::ExtractSPS::__anoncd3be09e0102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 35 · function

```
bool FElectraDecoderBitstreamProcessorH264::FImpl::ExtractSPS::__anoncd3be09e0102(TMap<uint32, ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet>& OutNewSPSs, const TConstArrayView<uint8>& InBitstream)
```

Лямбда AST · строки 35–53

```
34 Захват лямбды — []
36 Объявляет — TArray<ElectraDecodersUtil::MPEG::H264::FNaluInfo> NALUs;
37 Если (!ensure(ElectraDecodersUtil::MPEG::H264::ParseBitstreamForNALUs(NALUs, InBitstream.GetData(), InBitstream.Num())))
39   Возвращает false
41 Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
43   Если (NALUs[i].Type != 7)
45     Переходит к следующей итерации — continue;
47   Если (!ensure(ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(OutNewSPSs, InBitstream.GetData() + NALUs[i].Offset + NALUs[i].UnitLength, NALUs[i].Size)))
49     Возвращает false
52 Возвращает true
```

<a id="sym-439488"></a>

## FElectraDecoderBitstreamProcessorH264::FImpl::ExtractSPS::__anoncd3be09e0202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 56 · function

```
bool FElectraDecoderBitstreamProcessorH264::FImpl::ExtractSPS::__anoncd3be09e0202(const TMap<uint32, ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet>& InA, const TMap<uint32, ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet>& InB)
```

Лямбда AST · строки 56–70

```
55 Захват лямбды — []
57 Если (InA.Num() != InB.Num())
59   Возвращает false
61 Перебор — for(auto& aIt : InA)
63   Объявляет — auto pB = InB.Find(aIt.Key);
64   Если (!pB || aIt.Value.ProcessedBitstream != pB->ProcessedBitstream)
66     Возвращает false
69 Возвращает true
```

<a id="sym-439489"></a>

## FElectraDecoderBitstreamProcessorH264::FImpl::UpdateColorimetry

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 172 · function

```
bool FElectraDecoderBitstreamProcessorH264::FImpl::UpdateColorimetry(uint8 colour_primaries,uint8 transfer_characteristics,uint8 matrix_coeffs,uint8 video_full_range_flag,uint8 video_format)
```

AST · строки 172–190

```
174 Если (!CurrentColorimetry.IsValid() || CurrentColorimetry->colour_primaries != colour_primaries || CurrentColorimetry->transfer_characteristics != transfer_characteristics || CurrentColorimetry->matrix_coeffs != matrix_coeffs || CurrentColorimetry->video_full_range_flag != video_full_range_flag || CurrentColorimetry->video_format != video_format)
181   Записывает в CurrentColorimetry значение MakeShared<ElectraDecodersUtil::MPEG::FCommonColorimetry, ESPMode::ThreadSafe>()
182   Записывает в CurrentColorimetry->colour_primaries значение colour_primaries
183   Записывает в CurrentColorimetry->transfer_characteristics значение transfer_characteristics
184   Записывает в CurrentColorimetry->matrix_coeffs значение matrix_coeffs
185   Записывает в CurrentColorimetry->video_full_range_flag значение video_full_range_flag
186   Записывает в CurrentColorimetry->video_format значение video_format
187   Возвращает true
189 Возвращает false
```

<a id="sym-439490"></a>

## FElectraDecoderBitstreamProcessorH264::FImpl::HandlePicTiming

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 192 · prototype

```
bool FElectraDecoderBitstreamProcessorH264::FImpl::HandlePicTiming(const ElectraDecodersUtil::MPEG::FSEIMessage & InSEI,const TMap<uint32,ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet> & InSPSs)
```

[Разбор связанной реализации](symbols-0440.md#sym-439500)

<a id="sym-439491"></a>

## FElectraDecoderBitstreamProcessorH264::FImpl::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 194 · function

```
void FElectraDecoderBitstreamProcessorH264::FImpl::Clear()
```

AST · строки 194–202

```
196 Вызывает CurrentDecoderConfiguration.Empty()
197 Вызывает SPSs.Empty()
198 Вызывает CurrentBSI.Reset()
199 Вызывает CurrentColorimetry.Reset()
200 Вызывает LastErrorMessage.Empty()
201 Вызывает FMemory::Memzero(ClockTimestamp)
```

<a id="sym-439492"></a>

## FElectraDecoderBitstreamProcessorH264::~FElectraDecoderBitstreamProcessorH264

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 222 · function

```
FElectraDecoderBitstreamProcessorH264::~FElectraDecoderBitstreamProcessorH264()
```

AST · строки 222–224

```
223 Пустое тело функции.
```

<a id="sym-439493"></a>

## FElectraDecoderBitstreamProcessorH264::FElectraDecoderBitstreamProcessorH264

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 226 · function

```
FElectraDecoderBitstreamProcessorH264::FElectraDecoderBitstreamProcessorH264(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

AST · строки 226–234

```
228 Записывает в Impl значение MakePimpl<FImpl>()
230 Объявляет — int32 S2L = (int32)ElectraDecodersUtil::GetVariantValueSafeI64(InDecoderParams, IElectraDecoderFeature::StartcodeToLength, -1);
231 Вызывает check(S2L == -1 || S2L == 0)
233 Записывает в Impl->bReplaceLengthWithStartcode значение S2L == -1
```

<a id="sym-439494"></a>

## FElectraDecoderBitstreamProcessorH264::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 236 · function

```
bool FElectraDecoderBitstreamProcessorH264::WillModifyBitstreamInPlace()
```

AST · строки 236–239

```
238 Возвращает Impl->bReplaceLengthWithStartcode
```

<a id="sym-439495"></a>

## FElectraDecoderBitstreamProcessorH264::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 241 · function

```
void FElectraDecoderBitstreamProcessorH264::Clear()
```

Передаёт управление Impl->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает Impl->Clear()
```

<a id="sym-439496"></a>

## FElectraDecoderBitstreamProcessorH264::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 246 · function

```
IElectraDecoderBitstreamProcessor::EProcessResult FElectraDecoderBitstreamProcessorH264::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

AST · строки 246–355

```
248 Объявляет — static const uint8 StartCode[4] = {0,0,0,1};
251 Если ((InOutAccessUnit.Flags & EElectraDecoderFlags::InputIsProcessed) != EElectraDecoderFlags::None)
253   Возвращает EProcessResult::Ok
256 Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::InputIsProcessed
260 Обновляет InOutAccessUnit.Flags операцией &= с ~EElectraDecoderFlags::IsSyncSample
261 Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::IsDiscardable
263 Объявляет — TArray<ElectraDecodersUtil::MPEG::FSEIMessage> SEIMessages;
264 Объявляет — TArray<uint8> InbandSPS, InbandPPS;
267 Объявляет — uint32* NALU = (uint32*)InOutAccessUnit.Data;
268 Объявляет — uint32* LastNALU = (uint32*)ElectraDecodersUtil::AdvancePointer(NALU, InOutAccessUnit.DataSize);
269 Цикл с условием — while(NALU < LastNALU)
271   Объявляет — uint32 naluLen = MP4Utilities::GetFromBigEndian(*NALU);
274   Объявляет — uint8 nal = *(const uint8*)(NALU + 1);
275   Если ((nal & 0x80) != 0)
277     Записывает в Impl->LastErrorMessage значение FString::Printf(TEXT("NAL zero bit not zero"))
278     Возвращает EProcessResult::Error
281   Если ((nal >> 5) != 0)
283     Обновляет InOutAccessUnit.Flags операцией &= с ~EElectraDecoderFlags::IsDiscardable
285   Объявляет — const uint8 nut = nal & 0x1f;
287   Если (nut == 5)
289     Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::IsSyncSample
292   Иначе
292     Если (nut == 6)
294       Вызывает ElectraDecodersUtil::MPEG::ExtractSEIMessages(SEIMessages, ElectraDecodersUtil::AdvancePointer(NALU, 5), naluLen-1, ElectraDecodersUtil::MPEG::ESEIStreamType::H264, false)
297     Иначе
297       Если (nut == 7)
299         Вызывает InbandSPS.Append(StartCode, sizeof(StartCode))
300         Вызывает InbandSPS.Append(reinterpret_cast<const uint8*>(ElectraDecodersUtil::AdvancePointer(NALU, 4)), naluLen)
303       Иначе
303         Если (nut == 8)
305           Вызывает InbandPPS.Append(StartCode, sizeof(StartCode))
306           Вызывает InbandPPS.Append(reinterpret_cast<const uint8*>(ElectraDecodersUtil::AdvancePointer(NALU, 4)), naluLen)
309   Если (Impl->bReplaceLengthWithStartcode)
311     Записывает в *NALU значение MP4Utilities::GetFromBigEndian(0x00000001U)
313   Записывает в NALU значение ElectraDecodersUtil::AdvancePointer(NALU, naluLen + 4)
317 Если (InbandSPS.IsEmpty() != InbandPPS.IsEmpty())
319   Вызывает InbandSPS.Empty()
320   Вызывает InbandPPS.Empty()
323 Объявляет — FImpl::ECSDResult CsdResult = Impl->ExtractSPS(InAccessUnitSidebandData, InbandSPS);
324 Если (CsdResult == FImpl::ECSDResult::Error)
326   Записывает в Impl->LastErrorMessage значение FString::Printf(TEXT("Failed to parse codec specific data"))
327   Возвращает EProcessResult::Error
329 Иначе
329   Если (CsdResult == FImpl::ECSDResult::Changed)
331     Объявляет — TUniquePtr<FImpl::FBitstreamInfo> BSI = MakeUnique<FImpl::FBitstreamInfo>();
332     Записывает в BSI->SPSs значение Impl->SPSs
333     Записывает в Impl->CurrentBSI значение MakeShareable<IElectraDecoderBitstreamInfo>(BSI.Release())
338 Вызывает SEIMessages.RemoveAll([](const ElectraDecodersUtil::MPEG::FSEIMessage& m) { return m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_pic_timing; })
343 Если (SEIMessages.Num())
345   Объявляет — TUniquePtr<FImpl::FBitstreamInfo> BSI = MakeUnique<FImpl::FBitstreamInfo>();
346   Записывает в BSI->SPSs значение Impl->SPSs
347   Записывает в BSI->SEIMessages значение MoveTemp(SEIMessages)
348   Записывает в OutBSI значение MakeShareable<IElectraDecoderBitstreamInfo>(BSI.Release())
350 Иначе
352   Записывает в OutBSI значение Impl->CurrentBSI
354 Возвращает CsdResult == FImpl::ECSDResult::Changed ? EProcessResult::CSDChanged : EProcessResult::Ok
```

<a id="sym-439497"></a>

## FElectraDecoderBitstreamProcessorH264::ProcessInputForDecoding::__anoncd3be09e0302

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 339 · function

```
FElectraDecoderBitstreamProcessorH264::ProcessInputForDecoding::__anoncd3be09e0302(const ElectraDecodersUtil::MPEG::FSEIMessage& m)
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — []
340 Возвращает m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_pic_timing
```

<a id="sym-439498"></a>

## FElectraDecoderBitstreamProcessorH264::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 357 · function

```
void FElectraDecoderBitstreamProcessorH264::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

AST с фрагментами · строки 357–416

```
359 Если (!InBSI.IsValid())
361   Завершает вызов без значения
363 Объявляет — const FImpl::FBitstreamInfo& BSI(*static_cast<FImpl::FBitstreamInfo*>(InBSI.Get()));
366 Если (BSI.SPSs.Num())
368   Объявляет — auto It = BSI.SPSs.CreateConstIterator();
369   Объявляет — const ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet& sps(It->Value);
371   Объявляет — uint8 colour_primaries=2, transfer_characteristics=2, matrix_coeffs=2;
372   Объявляет — uint8 video_full_range_flag=0, video_format=5;
373   Если (sps.colour_description_present_flag)
375     Записывает в colour_primaries значение sps.colour_primaries
376     Записывает в transfer_characteristics значение sps.transfer_characteristics
377     Записывает в matrix_coeffs значение sps.matrix_coefficients
379   Если (sps.video_signal_type_present_flag)
381     Записывает в video_full_range_flag значение sps.video_full_range_flag
382     Записывает в video_format значение sps.video_format
385   Если (Impl->UpdateColorimetry(colour_primaries, transfer_characteristics, matrix_coeffs, video_full_range_flag, video_format))
387     Объявляет — TConstArrayView<uint8> Colorimetry = MakeConstArrayView(reinterpret_cast<const uint8*>(Impl->CurrentColorimetry.Get()), sizeof(ElectraDecodersUtil::MPEG::FCommonColorimetry));
388     Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::CommonColorimetry, TArray<uint8>(Colorimetry))
391 Объявляет — uint8 num_bits = 8;
392 Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::NumBitsLuma, FVariant(num_bits))
395 Цикл — for(int32 i=0, iMax=BSI.SEIMessages.Num(); i<iMax; ++i)
397   Объявляет — const ElectraDecodersUtil::MPEG::FSEIMessage& sei = BSI.SEIMessages[i];
398   Выбор ветви — switch(sei.PayloadType)
400     Ветка ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_pic_timing
402       Если (Impl->HandlePicTiming(sei, BSI.SPSs))
405         Объявляет — TConstArrayView<uint8> PicTiming = MakeConstArrayView(reinterpret_cast<const uint8*>(&Impl->ClockTimestamp[0]), sizeof(ElectraDecodersUtil::MPEG::FCommonPictureTiming));
406         Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::CommonPictureTiming, TArray<uint8>(PicTiming))
408       Выходит из ближайшего цикла или switch — break;
410     Ветка default
412       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-439499"></a>

## FElectraDecoderBitstreamProcessorH264::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 418 · function

```
FString FElectraDecoderBitstreamProcessorH264::GetLastError()
```

AST · строки 418–421

```
420 Возвращает Impl->LastErrorMessage
```

<a id="sym-439500"></a>

## FElectraDecoderBitstreamProcessorH264::FImpl::HandlePicTiming

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H264.cpp, строка 424 · function

```
bool FElectraDecoderBitstreamProcessorH264::FImpl::HandlePicTiming(const ElectraDecodersUtil::MPEG::FSEIMessage & InSEI,const TMap<uint32,ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet> & InSPSs)
```

Границы Ctags с фрагментами · строки 424–511

```
428 Если (InSPSs.Num() != 1)
430   Возвращает false
432 Объявляет — auto It = InSPSs.CreateConstIterator();
433 Объявляет — const ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet& sps(It->Value);
435 Объявляет — ElectraDecodersUtil::MPEG::H264::FBitstreamReaderH264 br(InSEI.Message.GetData(), InSEI.Message.Num());
437 Объявляет — const bool CpbDpbDelaysPresentFlag = sps.nal_hrd_parameters_present_flag || sps.vcl_hrd_parameters_present_flag;
438 Если (CpbDpbDelaysPresentFlag)
440   Объявляет — int32 NumBits1 = 1 + (sps.nal_hrd_parameters_present_flag ? sps.nal_hrd_parameters.cpb_removal_delay_length_minus1 : sps.vcl_hrd_parameters.cpb_removal_delay_length_minus1);
441   Объявляет — int32 NumBits2 = 1 + (sps.nal_hrd_parameters_present_flag ? sps.nal_hrd_parameters.dpb_output_delay_length_minus1 : sps.vcl_hrd_parameters.dpb_output_delay_length_minus1);
442   Объявляет — uint32 cpb_removal_delay = br.GetBits(NumBits1);
443   Объявляет — uint32 dpb_output_delay = br.GetBits(NumBits2);
444   Операция — (void)cpb_removal_delay
445   Операция — (void)dpb_output_delay
447 Если (sps.pic_struct_present_flag)
449   Объявляет — static const uint8 kNumClockTS[9] = { 1, 1, 1, 2, 2, 3, 3, 2, 3 };
450   Объявляет — uint32 pic_struct = br.GetBits(4);
451   Если (pic_struct > 8)
453     Возвращает false
455   Цикл — for(int32 nc=0,ncMax=kNumClockTS[pic_struct]; nc<ncMax; ++nc)
457     Объявляет — ElectraDecodersUtil::MPEG::FCommonPictureTiming& ct(ClockTimestamp[nc]);
458     Записывает в ct.FromH26x значение 4
459     Записывает в ct.clock_timestamp_flag значение (uint8) br.GetBits(1)
460     Если (ct.clock_timestamp_flag)
463       Записывает в ct.timing_info_present_flag значение sps.timing_info_present_flag
464       Записывает в ct.num_units_in_tick значение sps.num_units_in_tick
465       Записывает в ct.time_scale значение sps.time_scale
468       Записывает в ct.ct_type значение (uint8) br.GetBits(2)
469       Записывает в ct.nuit_field_based_flag значение (uint8) br.GetBits(1)
470       Записывает в ct.counting_type значение (uint8) br.GetBits(5)
471       Записывает в ct.full_timestamp_flag значение (uint8) br.GetBits(1)
472       Записывает в ct.discontinuity_flag значение (uint8) br.GetBits(1)
473       Записывает в ct.cnt_dropped_flag значение (uint8) br.GetBits(1)
474       Записывает в ct.n_frames значение (uint16) br.GetBits(8)
475       Если (ct.full_timestamp_flag)
477         Записывает в ct.seconds_value значение (uint8) br.GetBits(6)
478         Записывает в ct.minutes_value значение (uint8) br.GetBits(6)
479         Записывает в ct.hours_value значение (uint8) br.GetBits(5)
481       Иначе
484         Если (br.GetBits(1))
486           Записывает в ct.seconds_value значение (uint8) br.GetBits(6)
488           Если (br.GetBits(1))
490             Записывает в ct.minutes_value значение (uint8) br.GetBits(6)
492             Если (br.GetBits(1))
494               Записывает в ct.hours_value значение (uint8) br.GetBits(5)
499       Объявляет — uint32 time_offset_length = sps.nal_hrd_parameters_present_flag ? sps.nal_hrd_parameters.time_offset_length : sps.vcl_hrd_parameters_present_flag ? sps.vcl_hrd_parameters.time_offset_length : 24;
500       Объявляет — uint32 time_offset = br.GetBits(time_offset_length);
501       Записывает в ct.time_offset значение (int32)(time_offset << (32 - time_offset_length)) >> (32 - time_offset_length)
503       Если (ct.timing_info_present_flag)
505         Записывает в ct.clockTimestamp значение (((int64)ct.hours_value * 60 + ct.minutes_value) * 60 + ct.seconds_value) * ct.time_scale + ct.n_frames * (ct.num_units_in_tick * (ct.nuit_field_based_flag + 1)) + ct.time_offset
510 Возвращает true
```

<a id="sym-439501"></a>

## FElectraDecoderBitstreamProcessorH265::FImpl::FBitstreamInfo::~FBitstreamInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 17 · prototype

```
FElectraDecoderBitstreamProcessorH265::FImpl::FBitstreamInfo::~FBitstreamInfo()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439502"></a>

## FElectraDecoderBitstreamProcessorH265::FImpl::ExtractVPSSPSPrefixSuffixNUTs

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 32 · function

```
ECSDResult FElectraDecoderBitstreamProcessorH265::FImpl::ExtractVPSSPSPrefixSuffixNUTs(const TMap<FString,FVariant> & InFromMap)
```

AST · строки 32–134

```
35 Объявляет — TArray<uint8> ConfigData = ElectraDecodersUtil::GetVariantValueUInt8Array(InFromMap, HvccBoxName);
37 Если (ConfigData.IsEmpty())
39   Записывает в ConfigData значение ElectraDecodersUtil::GetVariantValueUInt8Array(InFromMap, DCRName)
41 Если (ConfigData.Num())
44   Если (ConfigData == CurrentDecoderConfiguration)
46     Возвращает ECSDResult::Unchanged
48   Вызывает VPSs.Empty()
49   Вызывает SPSs.Empty()
50   Вызывает PrefixSEIMessages.Empty()
51   Вызывает SuffixSEIMessages.Empty()
52   Объявляет — ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord dcr;
53   Если (!dcr.Parse(ConfigData) || dcr.GetSequenceParameterSets().IsEmpty())
55     Возвращает ECSDResult::Error
57   Объявляет — const TArray<TArray<uint8>>& dcrVPSs = dcr.GetVideoParameterSets();
58   Цикл — for(int32 i=0; i<dcrVPSs.Num(); ++i)
60     Если (!ensure(ElectraDecodersUtil::MPEG::H265::ParseVideoParameterSet(VPSs, dcrVPSs[i].GetData(), dcrVPSs[i].Num())))
62       Возвращает ECSDResult::Error
65   Объявляет — const TArray<TArray<uint8>>& dcrSPSs = dcr.GetSequenceParameterSets();
66   Цикл — for(int32 i=0; i<dcrSPSs.Num(); ++i)
68     Если (!ensure(ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(SPSs, dcrSPSs[i].GetData(), dcrSPSs[i].Num())))
70       Возвращает ECSDResult::Error
73   Объявляет — const TArray<TArray<uint8>>& dcrPrfx = dcr.GetPrefixNUTs();
74   Цикл — for(int32 i=0; i<dcrPrfx.Num(); ++i)
76     Если (!ensure(ElectraDecodersUtil::MPEG::ExtractSEIMessages(PrefixSEIMessages, dcrPrfx[i].GetData()+2, dcrPrfx[i].Num()-2, ElectraDecodersUtil::MPEG::ESEIStreamType::H265, true)))
78       Возвращает ECSDResult::Error
81   Объявляет — const TArray<TArray<uint8>>& dcrSufx = dcr.GetSuffixNUTs();
82   Цикл — for(int32 i=0; i<dcrSufx.Num(); ++i)
84     Если (!ensure(ElectraDecodersUtil::MPEG::ExtractSEIMessages(SuffixSEIMessages, dcrSufx[i].GetData()+2, dcrSufx[i].Num()-2, ElectraDecodersUtil::MPEG::ESEIStreamType::H265, false)))
86       Возвращает ECSDResult::Error
89   Записывает в CurrentDecoderConfiguration значение MoveTemp(ConfigData)
90   Возвращает SPSs.IsEmpty() ? ECSDResult::NoCSD : ECSDResult::Changed
93 Записывает в ConfigData значение ElectraDecodersUtil::GetVariantValueUInt8Array(InFromMap, CSDName)
94 Если (ConfigData.Num())
97   Если (ConfigData == CurrentDecoderConfiguration)
99     Возвращает ECSDResult::Unchanged
102   Вызывает VPSs.Empty()
103   Вызывает SPSs.Empty()
104   Вызывает PrefixSEIMessages.Empty()
105   Вызывает SuffixSEIMessages.Empty()
106   Объявляет — TArray<ElectraDecodersUtil::MPEG::H265::FNaluInfo> NALUs;
107   Если (!ensure(ElectraDecodersUtil::MPEG::H265::ParseBitstreamForNALUs(NALUs, ConfigData.GetData(), ConfigData.Num())))
109     Возвращает ECSDResult::Error
111   Цикл — for(int32 i=0; i<NALUs.Num(); ++i)
114     Если (NALUs[i].Type == 32 && !ensure(ElectraDecodersUtil::MPEG::H265::ParseVideoParameterSet(VPSs, ConfigData.GetData() + NALUs[i].Offset + NALUs[i].UnitLength, NALUs[i].Size)))
116       Возвращает ECSDResult::Error
119     Иначе
119       Если (NALUs[i].Type == 33 && !ensure(ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(SPSs, ConfigData.GetData() + NALUs[i].Offset + NALUs[i].UnitLength, NALUs[i].Size)))
121         Возвращает ECSDResult::Error
124       Иначе
124         Если (NALUs[i].Type == 39 || NALUs[i].Type == 40)
126           Вызывает ElectraDecodersUtil::MPEG::ExtractSEIMessages(NALUs[i].Type == 39 ? PrefixSEIMessages : SuffixSEIMessages, ConfigData.GetData() + NALUs[i].Offset + NALUs[i].UnitLength + 2, NALUs[i].Size - 2, ElectraDecodersUtil::MPEG::ESEIStreamType::H265, NALUs[i].Type == 39)
130   Записывает в CurrentDecoderConfiguration значение MoveTemp(ConfigData)
131   Возвращает SPSs.IsEmpty() ? ECSDResult::NoCSD : ECSDResult::Changed
133 Возвращает ECSDResult::NoCSD
```

<a id="sym-439503"></a>

## FElectraDecoderBitstreamProcessorH265::FImpl::UpdateColorimetry

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 136 · function

```
bool FElectraDecoderBitstreamProcessorH265::FImpl::UpdateColorimetry(uint8 colour_primaries,uint8 transfer_characteristics,uint8 matrix_coeffs,uint8 video_full_range_flag,uint8 video_format)
```

AST · строки 136–154

```
138 Если (!CurrentColorimetry.IsValid() || CurrentColorimetry->colour_primaries != colour_primaries || CurrentColorimetry->transfer_characteristics != transfer_characteristics || CurrentColorimetry->matrix_coeffs != matrix_coeffs || CurrentColorimetry->video_full_range_flag != video_full_range_flag || CurrentColorimetry->video_format != video_format)
145   Записывает в CurrentColorimetry значение MakeShared<ElectraDecodersUtil::MPEG::FCommonColorimetry, ESPMode::ThreadSafe>()
146   Записывает в CurrentColorimetry->colour_primaries значение colour_primaries
147   Записывает в CurrentColorimetry->transfer_characteristics значение transfer_characteristics
148   Записывает в CurrentColorimetry->matrix_coeffs значение matrix_coeffs
149   Записывает в CurrentColorimetry->video_full_range_flag значение video_full_range_flag
150   Записывает в CurrentColorimetry->video_format значение video_format
151   Возвращает true
153 Возвращает false
```

<a id="sym-439504"></a>

## FElectraDecoderBitstreamProcessorH265::FImpl::HandleTimeCode

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 156 · prototype

```
bool FElectraDecoderBitstreamProcessorH265::FImpl::HandleTimeCode(const ElectraDecodersUtil::MPEG::FSEIMessage & InSEI,const TMap<uint32,ElectraDecodersUtil::MPEG::H265::FVideoParameterSet> & InVPSs,const TMap<uint32,ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet> & InSPSs)
```

[Разбор связанной реализации](symbols-0440.md#sym-439515)

<a id="sym-439505"></a>

## FElectraDecoderBitstreamProcessorH265::FImpl::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 158 · function

```
void FElectraDecoderBitstreamProcessorH265::FImpl::Clear()
```

AST · строки 158–171

```
160 Вызывает CurrentDecoderConfiguration.Empty()
161 Вызывает SPSs.Empty()
162 Вызывает PrefixSEIMessages.Empty()
163 Вызывает SuffixSEIMessages.Empty()
164 Вызывает CurrentBSI.Reset()
165 Вызывает CurrentColorimetry.Reset()
166 Вызывает CurrentMDCV.Reset()
167 Вызывает CurrentCLLI.Reset()
168 Вызывает CurrentALTC.Reset()
169 Вызывает LastErrorMessage.Empty()
170 Вызывает FMemory::Memzero(ClockTimestamp)
```

<a id="sym-439506"></a>

## FElectraDecoderBitstreamProcessorH265::~FElectraDecoderBitstreamProcessorH265

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 198 · function

```
FElectraDecoderBitstreamProcessorH265::~FElectraDecoderBitstreamProcessorH265()
```

AST · строки 198–200

```
199 Пустое тело функции.
```

<a id="sym-439507"></a>

## FElectraDecoderBitstreamProcessorH265::FElectraDecoderBitstreamProcessorH265

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 202 · function

```
FElectraDecoderBitstreamProcessorH265::FElectraDecoderBitstreamProcessorH265(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

AST · строки 202–210

```
204 Записывает в Impl значение MakePimpl<FImpl>()
206 Объявляет — int32 S2L = (int32)ElectraDecodersUtil::GetVariantValueSafeI64(InDecoderParams, IElectraDecoderFeature::StartcodeToLength, -1);
207 Вызывает check(S2L == -1 || S2L == 0)
209 Записывает в Impl->bReplaceLengthWithStartcode значение S2L == -1
```

<a id="sym-439508"></a>

## FElectraDecoderBitstreamProcessorH265::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 212 · function

```
bool FElectraDecoderBitstreamProcessorH265::WillModifyBitstreamInPlace()
```

AST · строки 212–215

```
214 Возвращает Impl->bReplaceLengthWithStartcode
```

<a id="sym-439509"></a>

## FElectraDecoderBitstreamProcessorH265::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 217 · function

```
void FElectraDecoderBitstreamProcessorH265::Clear()
```

Передаёт управление Impl->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает Impl->Clear()
```

<a id="sym-439510"></a>

## FElectraDecoderBitstreamProcessorH265::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 222 · function

```
IElectraDecoderBitstreamProcessor::EProcessResult FElectraDecoderBitstreamProcessorH265::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

AST · строки 222–331

```
225 Если ((InOutAccessUnit.Flags & EElectraDecoderFlags::InputIsProcessed) != EElectraDecoderFlags::None)
227   Возвращает EProcessResult::Ok
230 Объявляет — auto ReduceSEIMessages = [](TArray<ElectraDecodersUtil::MPEG::FSEIMessage>& io) -> void { io.RemoveAll([](const ElectraDecodersUtil::MPEG::FSEIMessage& m) { return m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_time_code && m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_mastering_display_colour_volume && m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_content_light_level_info && m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_alternative_transfer_characteristics; }); };
243 Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::InputIsProcessed
245 Объявляет — FImpl::ECSDResult CsdResult = Impl->ExtractVPSSPSPrefixSuffixNUTs(InAccessUnitSidebandData);
246 Если (CsdResult == FImpl::ECSDResult::Error)
248   Записывает в Impl->LastErrorMessage значение FString::Printf(TEXT("Failed to parse codec specific data"))
249   Возвращает EProcessResult::Error
251 Иначе
251   Если (CsdResult == FImpl::ECSDResult::Changed)
253     Объявляет — TUniquePtr<FImpl::FBitstreamInfo> BSI = MakeUnique<FImpl::FBitstreamInfo>();
254     Записывает в BSI->SPSs значение Impl->SPSs
255     Записывает в BSI->VPSs значение Impl->VPSs
256     Вызывает ReduceSEIMessages(Impl->PrefixSEIMessages)
257     Вызывает ReduceSEIMessages(Impl->SuffixSEIMessages)
258     Записывает в Impl->CurrentBSI значение MakeShareable<IElectraDecoderBitstreamInfo>(BSI.Release())
263 Обновляет InOutAccessUnit.Flags операцией &= с ~EElectraDecoderFlags::IsSyncSample
264 Обновляет InOutAccessUnit.Flags операцией &= с ~EElectraDecoderFlags::IsDiscardable
266 Объявляет — TArray<ElectraDecodersUtil::MPEG::FSEIMessage> PrefixSEIMessages;
267 Объявляет — TArray<ElectraDecodersUtil::MPEG::FSEIMessage> SuffixSEIMessages;
270 Объявляет — uint32* NALU = (uint32*)InOutAccessUnit.Data;
271 Объявляет — uint32* LastNALU = (uint32*)ElectraDecodersUtil::AdvancePointer(NALU, InOutAccessUnit.DataSize);
272 Цикл с условием — while(NALU < LastNALU)
274   Объявляет — uint32 naluLen = MP4Utilities::GetFromBigEndian(*NALU);
277   Объявляет — uint8 nut = *(const uint8*)(NALU + 1);
278   Если ((nut & 0x80) != 0)
280     Записывает в Impl->LastErrorMessage значение FString::Printf(TEXT("NUT zero bit not zero"))
281     Возвращает EProcessResult::Error
283   Обновляет nut операцией >>= с 1
286   Если (nut >= 16 && nut <= 21)
288     Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::IsSyncSample
291   Иначе
291     Если (nut <= 14 && (nut & 1) == 0)
293       Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::IsDiscardable
296     Иначе
296       Если (nut == 39 || nut == 40)
298         Вызывает ElectraDecodersUtil::MPEG::ExtractSEIMessages(nut == 39 ? PrefixSEIMessages : SuffixSEIMessages, ElectraDecodersUtil::AdvancePointer(NALU, 6), naluLen-2, ElectraDecodersUtil::MPEG::ESEIStreamType::H265, nut == 39)
303   Если (Impl->bReplaceLengthWithStartcode)
305     Записывает в *NALU значение MP4Utilities::GetFromBigEndian(0x00000001U)
307   Записывает в NALU значение ElectraDecodersUtil::AdvancePointer(NALU, naluLen + 4)
312 Вызывает ReduceSEIMessages(PrefixSEIMessages)
313 Вызывает ReduceSEIMessages(SuffixSEIMessages)
315 Если (PrefixSEIMessages.Num() || SuffixSEIMessages.Num())
317   Объявляет — TUniquePtr<FImpl::FBitstreamInfo> BSI = MakeUnique<FImpl::FBitstreamInfo>();
318   Записывает в BSI->SPSs значение Impl->SPSs
319   Записывает в BSI->VPSs значение Impl->VPSs
320   Записывает в BSI->PrefixSEIMessages значение Impl->PrefixSEIMessages
321   Записывает в BSI->SuffixSEIMessages значение Impl->SuffixSEIMessages
322   Вызывает BSI->PrefixSEIMessages.Append(MoveTemp(PrefixSEIMessages))
323   Вызывает BSI->SuffixSEIMessages.Append(MoveTemp(SuffixSEIMessages))
324   Записывает в OutBSI значение MakeShareable<IElectraDecoderBitstreamInfo>(BSI.Release())
326 Иначе
328   Записывает в OutBSI значение Impl->CurrentBSI
330 Возвращает CsdResult == FImpl::ECSDResult::Changed ? EProcessResult::CSDChanged : EProcessResult::Ok
```

<a id="sym-439511"></a>

## FElectraDecoderBitstreamProcessorH265::ProcessInputForDecoding::__anoncd4df91f0102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 231 · function

```
void FElectraDecoderBitstreamProcessorH265::ProcessInputForDecoding::__anoncd4df91f0102(TArray<ElectraDecodersUtil::MPEG::FSEIMessage>& io)
```

Лямбда AST · строки 231–239

```
230 Захват лямбды — []
232 Вызывает io.RemoveAll([](const ElectraDecodersUtil::MPEG::FSEIMessage& m) { return m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_time_code && m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_mastering_display_colour_volume && m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_content_light_level_info && m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_alternative_transfer_characteristics; })
```

<a id="sym-439512"></a>

## FElectraDecoderBitstreamProcessorH265::ProcessInputForDecoding::__anoncd4df91f0102::__anoncd4df91f0202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 233 · function

```
FElectraDecoderBitstreamProcessorH265::ProcessInputForDecoding::__anoncd4df91f0102::__anoncd4df91f0202(const ElectraDecodersUtil::MPEG::FSEIMessage& m)
```

Лямбда AST · строки 233–238

```
232 Захват лямбды — []
234 Возвращает m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_time_code && m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_mastering_display_colour_volume && m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_content_light_level_info && m.PayloadType != ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_alternative_transfer_characteristics
```

<a id="sym-439513"></a>

## FElectraDecoderBitstreamProcessorH265::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 333 · function

```
void FElectraDecoderBitstreamProcessorH265::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

AST с фрагментами · строки 333–457

```
335 Если (!InBSI.IsValid())
337   Завершает вызов без значения
339 Объявляет — const FImpl::FBitstreamInfo& BSI(*static_cast<FImpl::FBitstreamInfo*>(InBSI.Get()));
341 Объявляет — uint8 num_bits = 8;
344 Если (BSI.SPSs.Num())
346   Объявляет — auto It = Impl->SPSs.CreateConstIterator();
347   Объявляет — const ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet& sps(It->Value);
349   Объявляет — uint8 colour_primaries=2, transfer_characteristics=2, matrix_coeffs=2;
350   Объявляет — uint8 video_full_range_flag=0, video_format=5;
352   Записывает в num_bits значение sps.bit_depth_luma_minus8 + 8
353   Если (sps.vui_parameters_present_flag)
355     Если (sps.vui_parameters.colour_description_present_flag)
357       Записывает в colour_primaries значение sps.vui_parameters.colour_primaries
358       Записывает в transfer_characteristics значение sps.vui_parameters.transfer_characteristics
359       Записывает в matrix_coeffs значение sps.vui_parameters.matrix_coeffs
361     Если (sps.vui_parameters.video_signal_type_present_flag)
363       Записывает в video_full_range_flag значение sps.vui_parameters.video_full_range_flag
364       Записывает в video_format значение sps.vui_parameters.video_format
369   Если (Impl->UpdateColorimetry(colour_primaries, transfer_characteristics, matrix_coeffs, video_full_range_flag, video_format))
371     Объявляет — TConstArrayView<uint8> Colorimetry = MakeConstArrayView(reinterpret_cast<const uint8*>(Impl->CurrentColorimetry.Get()), sizeof(ElectraDecodersUtil::MPEG::FCommonColorimetry));
372     Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::CommonColorimetry, TArray<uint8>(Colorimetry))
375 Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::NumBitsLuma, FVariant(num_bits))
378 Объявляет — bool bMDCVchanged = false;
379 Объявляет — bool bCLLIchanged = false;
380 Объявляет — bool bALTCchanged = false;
381 Цикл — for(int32 i=0, iMax=BSI.PrefixSEIMessages.Num(); i<iMax; ++i)
383   Объявляет — const ElectraDecodersUtil::MPEG::FSEIMessage& sei = BSI.PrefixSEIMessages[i];
384   Выбор ветви — switch(sei.PayloadType)
386     Ветка ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_time_code
388       Если (Impl->HandleTimeCode(sei, BSI.VPSs, BSI.SPSs))
391         Объявляет — TConstArrayView<uint8> TimeCode = MakeConstArrayView(reinterpret_cast<const uint8*>(&Impl->ClockTimestamp[0]), sizeof(ElectraDecodersUtil::MPEG::FCommonPictureTiming));
392         Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::CommonPictureTiming, TArray<uint8>(TimeCode))
394       Выходит из ближайшего цикла или switch — break;
396     Ветка ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_mastering_display_colour_volume
398       Объявляет — ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume mdcv;
399       Если (ElectraDecodersUtil::MPEG::ParseFromSEIMessage(mdcv, sei))
401         Если (!Impl->CurrentMDCV.IsValid() || FMemory::Memcmp(Impl->CurrentMDCV.Get(), &mdcv, sizeof(mdcv)))
403           Записывает в Impl->CurrentMDCV значение MakeShareable<ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume>(new ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume(mdcv))
404           Записывает в bMDCVchanged значение true
407       Выходит из ближайшего цикла или switch — break;
409     Ветка ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_content_light_level_info
411       Объявляет — ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info clli;
412       Если (ElectraDecodersUtil::MPEG::ParseFromSEIMessage(clli, sei))
414         Если (!Impl->CurrentCLLI.IsValid() || FMemory::Memcmp(Impl->CurrentCLLI.Get(), &clli, sizeof(clli)))
416           Записывает в Impl->CurrentCLLI значение MakeShareable<ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info>(new ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info(clli))
417           Записывает в bCLLIchanged значение true
420       Выходит из ближайшего цикла или switch — break;
422     Ветка ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_alternative_transfer_characteristics
424       Объявляет — ElectraDecodersUtil::MPEG::FSEIalternative_transfer_characteristics altc;
425       Если (ElectraDecodersUtil::MPEG::ParseFromSEIMessage(altc, sei))
427         Если (!Impl->CurrentALTC.IsValid() || FMemory::Memcmp(Impl->CurrentALTC.Get(), &altc, sizeof(altc)))
429           Записывает в Impl->CurrentALTC значение MakeShareable<ElectraDecodersUtil::MPEG::FSEIalternative_transfer_characteristics>(new ElectraDecodersUtil::MPEG::FSEIalternative_transfer_characteristics(altc))
430           Записывает в bALTCchanged значение true
433       Выходит из ближайшего цикла или switch — break;
435     Ветка default
437       Выходит из ближайшего цикла или switch — break;
442 Если (bMDCVchanged)
444   Объявляет — TConstArrayView<uint8> Params = MakeConstArrayView(reinterpret_cast<const uint8*>(Impl->CurrentMDCV.Get()), sizeof(ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume));
445   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::SeiMasteringDisplayColorVolume, TArray<uint8>(Params))
447 Если (bCLLIchanged)
449   Объявляет — TConstArrayView<uint8> Params = MakeConstArrayView(reinterpret_cast<const uint8*>(Impl->CurrentCLLI.Get()), sizeof(ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info));
450   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::SeiContentLightLeveInfo, TArray<uint8>(Params))
452 Если (bALTCchanged)
454   Объявляет — TConstArrayView<uint8> Params = MakeConstArrayView(reinterpret_cast<const uint8*>(Impl->CurrentALTC.Get()), sizeof(ElectraDecodersUtil::MPEG::FSEIalternative_transfer_characteristics));
455   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::SeiAlternateTransferCharacteristics, TArray<uint8>(Params))
```

<a id="sym-439514"></a>

## FElectraDecoderBitstreamProcessorH265::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 459 · function

```
FString FElectraDecoderBitstreamProcessorH265::GetLastError()
```

AST · строки 459–462

```
461 Возвращает Impl->LastErrorMessage
```

<a id="sym-439515"></a>

## FElectraDecoderBitstreamProcessorH265::FImpl::HandleTimeCode

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraBitstreamProcessor_H265.cpp, строка 464 · function

```
bool FElectraDecoderBitstreamProcessorH265::FImpl::HandleTimeCode(const ElectraDecodersUtil::MPEG::FSEIMessage & InSEI,const TMap<uint32,ElectraDecodersUtil::MPEG::H265::FVideoParameterSet> & InVPSs,const TMap<uint32,ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet> & InSPSs)
```

Границы Ctags с фрагментами · строки 464–546

```
468 Если (InSPSs.Num() != 1)
470   Возвращает false
472 Объявляет — auto It = InSPSs.CreateConstIterator();
473 Объявляет — const ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet& sps(It->Value);
476 Если (!VPSs.Contains(sps.sps_video_parameter_set_id))
478   Возвращает false
480 Объявляет — const ElectraDecodersUtil::MPEG::H265::FVideoParameterSet& vps(VPSs[sps.sps_video_parameter_set_id]);
482 Объявляет — ElectraDecodersUtil::MPEG::H265::FBitstreamReaderH265 br(InSEI.Message.GetData(), InSEI.Message.Num());
484 Объявляет — uint32 num_clock_ts = br.GetBits(2);
485 Цикл — for(uint32 nc=0; nc<num_clock_ts; ++nc)
487   Объявляет — ElectraDecodersUtil::MPEG::FCommonPictureTiming& ct(ClockTimestamp[nc]);
488   Записывает в ct.FromH26x значение 5
489   Записывает в ct.clock_timestamp_flag значение (uint8) br.GetBits(1)
490   Если (ct.clock_timestamp_flag)
493     Записывает в ct.timing_info_present_flag значение vps.vps_timing_info_present_flag
494     Записывает в ct.num_units_in_tick значение sps.vui_parameters_present_flag && sps.vui_parameters.vui_timing_info_present_flag ? sps.vui_parameters.vui_num_units_in_tick : vps.vps_timing_info_present_flag ? vps.vps_num_units_in_tick : 0
495     Записывает в ct.time_scale значение sps.vui_parameters_present_flag && sps.vui_parameters.vui_timing_info_present_flag ? sps.vui_parameters.vui_time_scale : vps.vps_timing_info_present_flag ? vps.vps_time_scale : 1
498     Записывает в ct.nuit_field_based_flag значение (uint8) br.GetBits(1)
499     Записывает в ct.counting_type значение (uint8) br.GetBits(5)
500     Записывает в ct.full_timestamp_flag значение (uint8) br.GetBits(1)
501     Записывает в ct.discontinuity_flag значение (uint8) br.GetBits(1)
502     Записывает в ct.cnt_dropped_flag значение (uint8) br.GetBits(1)
503     Записывает в ct.n_frames значение (uint16) br.GetBits(9)
504     Если (ct.full_timestamp_flag)
506       Записывает в ct.seconds_value значение (uint8) br.GetBits(6)
507       Записывает в ct.minutes_value значение (uint8) br.GetBits(6)
508       Записывает в ct.hours_value значение (uint8) br.GetBits(5)
510     Иначе
513       Если (br.GetBits(1))
515         Записывает в ct.seconds_value значение (uint8) br.GetBits(6)
517         Если (br.GetBits(1))
519           Записывает в ct.minutes_value значение (uint8) br.GetBits(6)
521           Если (br.GetBits(1))
523             Записывает в ct.hours_value значение (uint8) br.GetBits(5)
528     Объявляет — uint32 time_offset_length = br.GetBits(5);
529     Если (time_offset_length)
531       Объявляет — uint32 time_offset = br.GetBits(time_offset_length);
532       Записывает в ct.time_offset значение (int32)(time_offset << (32 - time_offset_length)) >> (32 - time_offset_length)
534     Иначе
536       Записывает в ct.time_offset значение 0
539     Если (ct.timing_info_present_flag)
541       Записывает в ct.clockTimestamp значение (((int64)ct.hours_value * 60 + ct.minutes_value) * 60 + ct.seconds_value) * ct.time_scale + ct.n_frames * (ct.num_units_in_tick * (ct.nuit_field_based_flag + 1)) + ct.time_offset
545 Возвращает true
```

<a id="sym-439516"></a>

## ElectraDecodersUtil::MP4::GetTrackFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMP4.cpp, строка 16 · function

```
bool ElectraDecodersUtil::MP4::GetTrackFormatInfo(FString & OutMessage,Electra::FCodecTypeFormat & OutCodecInfo,Electra::FDRMTypeFormat & OutDRMInfo,Electra::FDecoderInformation & OutDecoderInfo,const TSharedPtr<MP4Boxes::FMP4BoxTRAK,ESPMode::ThreadSafe> & InTrack,uint32 InTrackID,bool bInCheckIfDecodable)
```

AST · строки 16–390

```
18 Объявляет — IElectraCodecFactoryModule* CodecFactoryModule = nullptr;
19 Если (bInCheckIfDecodable)
21   Записывает в CodecFactoryModule значение static_cast<IElectraCodecFactoryModule*>(FModuleManager::Get().GetModule(TEXT("ElectraCodecFactory")))
22   Если (!CodecFactoryModule)
24     Записывает в OutMessage значение FString::Printf(TEXT("Electra decoder factory not found. Unable to use any track."))
25     Возвращает false
28 Объявляет — auto CheckIfDecodable = [&]() -> void { // Shall we determine if there is a decoder able to decode this track? if (CodecFactoryModule) { TMap<FString, FVariant> FormatInfo; auto Factory = CodecFactoryModule->GetBestDecoderFactoryForFormat(FormatInfo, OutCodecInfo, TMap<FString, FVariant>()); if (Factory.IsValid()) { OutDecoderInfo.bIsDecodable = true; // Is there missing information the decoder factory could provide? TMap<FString, FVariant> ConfigOptions; Factory->GetConfigurationOptions(ConfigOptions); if (OutCodecInfo.KeyframeMode == Electra::FCodecTypeFormat::EKeyframeMode::Unknown && ConfigOptions.Find(IElectraDecoderFormatInfo::IsEveryFrameKeyframe)) { OutCodecInfo.KeyframeMode = !!ElectraDecodersUtil::GetVariantValueSafeI64(FormatInfo, IElectraDecoderFormatInfo::IsEveryFrameKeyframe, 0) ? Electra::FCodecTypeFormat::EKeyframeMode::OnlyKeyframes : Electra::FCodecTypeFormat::EKeyframeMode::DeltaFrames; } if (OutCodecInfo.HumanReadableFormatInfo.IsEmpty() && ConfigOptions.Find(IElectraDecoderFormatInfo::HumanReadableFormatName)) { OutCodecInfo.HumanReadableFormatInfo = ElectraDecodersUtil::GetVariantValueFString(FormatInfo, IElectraDecoderFormatInfo::HumanReadableFormatName); } OutDecoderInfo.ProviderInfo.Name = Factory->GetProviderInformation().GetName(); OutDecoderInfo.ProviderInfo.Version = Factory->GetProviderInformation().GetVersion(); OutDecoderInfo.ProviderInfo.Implementation = Factory->GetProviderInformation().GetImplementation(); OutDecoderInfo.ProviderInfo.Vendor = Factory->GetProviderInformation().GetVendor(); } else { OutDecoderInfo.bIsDecodable = false; } } };
64 Объявляет — auto Stsd = InTrack->FindBoxRecursive<MP4Boxes::FMP4BoxSTSD>(MP4Utilities::MakeBoxAtom('s','t','s','d'), 6);
65 Если (!Stsd)
68   Записывает в OutMessage значение FString::Printf(TEXT("No `stsd` box found, ignoring track #%u."), InTrackID)
69   Возвращает false
73 Объявляет — auto Mdhd = InTrack->FindBoxRecursive<MP4Boxes::FMP4BoxMDHD>(MP4Utilities::MakeBoxAtom('m','d','h','d'), 2);
74 Если (Mdhd)
76   Вызывает Electra::BCP47::ParseRFC5646Tag(OutCodecInfo.LanguageTag, Mdhd->GetLanguageCode639_2T())
78 Объявляет — auto Elng = InTrack->FindBoxRecursive<MP4Boxes::FMP4BoxELNG>(MP4Utilities::MakeBoxAtom('e','l','n','g'), 6);
79 Если (Elng)
81   Вызывает Electra::BCP47::ParseRFC5646Tag(OutCodecInfo.LanguageTag, Elng->GetLanguageTag())
84 Объявляет — auto AddChildren = [&OutCodecInfo](const TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>& InSample) -> void { for(auto& Ch : InSample->GetChildren()) { OutCodecInfo.ExtraBoxes.Emplace(Ch->GetType(), Ch->GetBoxData()); } };
92 Объявляет — auto SetupEncryption = [&](uint32& InOutSampleType, const TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>& InSample) -> bool { // Locate the encryption related boxes auto Frma = InSample->FindBoxRecursive<MP4Boxes::FMP4BoxFRMA>(MP4Utilities::MakeBoxAtom('f','r','m','a'), 2); if (!Frma) { OutMessage = FString::Printf(TEXT("Encrypted track #%u is missing mandatory `frma` box, ignoring this track."), InTrackID); return false; } InOutSampleType = Frma->GetOriginalFormat(); OutDRMInfo.EncryptionInfo.Emplace<Electra::FDRMTypeFormat::FISOEncryptionInfo>(); Electra::FDRMTypeFormat::FISOEncryptionInfo& iso = OutDRMInfo.EncryptionInfo.Get<Electra::FDRMTypeFormat::FISOEncryptionInfo>(); // Optional `schm` box. if (auto Schm = InSample->FindBoxRecursive<MP4Boxes::FMP4BoxSCHM>(MP4Utilities::MakeBoxAtom('s','c','h','m'), 2)) { iso.Scheme = Schm->GetSchemeType(); iso.SchemeVersion = Schm->GetSchemeVersion(); } // Optional `tenc` box. if (auto Tenc = InSample->FindBoxRecursive<MP4Boxes::FMP4BoxTENC>(MP4Utilities::MakeBoxAtom('t','e','n','c'), 3)) { if (Tenc->HasDefaultCryptBlockValues()) { Electra::FDRMTypeFormat::FISOEncryptionInfo::FBlockPattern ptn; ptn.CryptByteBlock = Tenc->GetDefaultCryptByteBlock(); ptn.SkipByteBlock = Tenc->GetDefaultSkipByteBlock(); iso.BlockPattern = MoveTemp(ptn); } iso.DefaultKID = Tenc->GetDefaultKID(); iso.DefaultIV = Tenc->GetDefaultConstantIV(); iso.DefaultIVSize = Tenc->GetDefaultPerSampleIVSize(); } // Optional `pssh` boxes. if (auto Moov = InSample->FindParentBox<MP4Boxes::FMP4BoxMOOV>(MP4Utilities::MakeBoxAtom('m','o','o','v'))) { TArray<TSharedPtr<MP4Boxes::FMP4BoxPSSH, ESPMode::ThreadSafe>> PsshBoxes; Moov->GetAllBoxInstances<MP4Boxes::FMP4BoxPSSH>(PsshBoxes, MP4Utilities::MakeBoxAtom('p','s','s','h')); for(auto &pssh : PsshBoxes) { Electra::FDRMTypeFormat::FISOEncryptionInfo::FCDMInfo& cdm = iso.CDMInfos.Emplace_GetRef(); cdm.SystemID = pssh->GetSystemID(); cdm.Data = pssh->GetData(); for(auto &kid : pssh->GetKIDs()) { cdm.KIDs.Emplace(kid); } } } return true; };
145 Объявляет — MP4Boxes::FMP4BoxSampleEntry::ESampleType SampleType = Stsd->GetSampleType();
147 Если (SampleType == MP4Boxes::FMP4BoxSampleEntry::ESampleType::Unsupported)
149   Записывает в OutMessage значение FString::Printf(TEXT("Unsupported sample type, ignoring track #%u."), InTrackID)
150   Возвращает false
153 Если (Stsd->GetChildren().Num() > 1)
155   Записывает в OutMessage значение FString::Printf(TEXT("Multiple sample descriptions found in `stsd` box, ignoring track #%u."), InTrackID)
156   Возвращает false
158 Иначе
158   Если (Stsd->GetChildren().Num() == 0)
160     Записывает в OutMessage значение FString::Printf(TEXT("No sample description found in `stsd` box, ignoring track #%u."), InTrackID)
161     Возвращает false
164 Записывает в OutDecoderInfo.bIsDecodable значение true
166 Если (SampleType == MP4Boxes::FMP4BoxSampleEntry::ESampleType::Video)
168   Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxVisualSampleEntry, ESPMode::ThreadSafe>> Visuals;
169   Вызывает Stsd->GetSampleDescriptions(Visuals)
170   Если (Visuals.Num() != 1)
172     Если (Visuals.IsEmpty())
174       Записывает в OutMessage значение FString::Printf(TEXT("No visual sample entry found in `stsd` box, ignoring track #%u."), InTrackID)
176     Иначе
178       Записывает в OutMessage значение FString::Printf(TEXT("More than one visual sample entry found in `stsd` box, ignoring track #%u."), InTrackID)
180     Возвращает false
183   Объявляет — uint32 VisualType = Visuals[0]->GetType();
185   Если (VisualType == MP4Utilities::MakeBoxAtom('e','n','c','v'))
187     Если (!SetupEncryption(VisualType, Visuals[0]))
189       Возвращает false
192   Если (Visuals[0]->GetFrameCount() == 1)
194     Записывает в OutCodecInfo.Type значение Electra::FCodecTypeFormat::EType::Video
195     Записывает в OutCodecInfo.FourCC значение VisualType
196     Вызывает OutCodecInfo.Properties.Emplace<Electra::FCodecTypeFormat::FVideo>()
197     Объявляет — Electra::FCodecTypeFormat::FVideo& cvid = OutCodecInfo.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
198     Записывает в cvid.Width значение Visuals[0]->GetWidth()
199     Записывает в cvid.Height значение Visuals[0]->GetHeight()
200     Объявляет — auto Stts = InTrack->FindBoxRecursive<MP4Boxes::FMP4BoxSTTS>(MP4Utilities::MakeBoxAtom('s','t','t','s'), 5);
201     Если (Mdhd.IsValid() && Stts.IsValid() && Stts->GetEntries().Num())
203       Если (Stts->HasConstantSampleDuration())
206         Записывает в cvid.FrameRate значение FFrameRate(Mdhd->GetTimescale(), Stts->GetConstantSampleDuration())
208       Иначе
213         Объявляет — const uint32 Timescale = Mdhd->GetTimescale();
214         Объявляет — const uint32 TotalSamples = Stts->GetNumTotalSamples();
215         Объявляет — const int64 TotalDuration = Stts->GetTotalDuration();
216         Если (TotalSamples > 0 && TotalDuration > 0 && Timescale > 0)
218           Объявляет — const double AvgFps = (double)TotalSamples * Timescale / TotalDuration;
219           Объявляет — const double NearestInt = FMath::RoundToDouble(AvgFps);
221           Если (NearestInt > 0 && FMath::Abs(AvgFps - NearestInt) / NearestInt < 0.0005)
223             Записывает в cvid.FrameRate значение FFrameRate((uint32)NearestInt, 1)
225           Иначе
231             Объявляет — int64 Numerator = (int64)TotalSamples * Timescale + TotalDuration / 2000;
232             Объявляет — int64 MilliFps = MP4Utilities::ConvertToTimescale(1000, Numerator, (uint32)TotalDuration);
233             Записывает в cvid.FrameRate значение FFrameRate((int32)MilliFps, 1000)
238     Перебор — for(auto& Ch : Visuals[0]->GetChildren())
240       Вызывает OutCodecInfo.ExtraBoxes.Emplace(Ch->GetType(), Ch->GetBoxData())
242     Если (!ElectraDecodersUtil::PrepareCodecTypeFormat(OutCodecInfo))
244       Записывает в OutMessage значение FString::Printf(TEXT("Failed to prepare the codec format type, ignoring track #%u."), InTrackID)
245       Возвращает false
248     Вызывает CheckIfDecodable()
250   Иначе
252     Записывает в OutMessage значение FString::Printf(TEXT("Track #%u has a frame count other than 1 in the VisualSampleEntry, ignoring this track."), InTrackID)
253     Возвращает false
256 Иначе
256   Если (SampleType == MP4Boxes::FMP4BoxSampleEntry::ESampleType::Audio)
258     Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxAudioSampleEntry, ESPMode::ThreadSafe>> Audios;
259     Вызывает Stsd->GetSampleDescriptions(Audios)
260     Если (Audios.Num() != 1)
262       Если (Audios.IsEmpty())
264         Записывает в OutMessage значение FString::Printf(TEXT("No audio sample entry found in `stsd` box, ignoring track #%u."), InTrackID)
266       Иначе
268         Записывает в OutMessage значение FString::Printf(TEXT("More than one audio sample entry found in `stsd` box, ignoring track #%u."), InTrackID)
270       Возвращает false
273     Объявляет — uint32 AudioType = Audios[0]->GetType();
275     Если (AudioType == MP4Utilities::MakeBoxAtom('e','n','c','a'))
277       Если (!SetupEncryption(AudioType, Audios[0]))
279         Возвращает false
282     Записывает в OutCodecInfo.Type значение Electra::FCodecTypeFormat::EType::Audio
283     Записывает в OutCodecInfo.FourCC значение AudioType
284     Вызывает OutCodecInfo.Properties.Emplace<Electra::FCodecTypeFormat::FAudio>()
285     Объявляет — Electra::FCodecTypeFormat::FAudio& caud = OutCodecInfo.Properties.Get<Electra::FCodecTypeFormat::FAudio>();
286     Записывает в caud.NumChannels значение Audios[0]->GetChannelCount()
287     Записывает в caud.SampleRate значение Audios[0]->GetSampleRate()
288     Перебор — for(auto& Ch : Audios[0]->GetChildren())
290       Вызывает OutCodecInfo.ExtraBoxes.Emplace(Ch->GetType(), Ch->GetBoxData())
292     Если (!ElectraDecodersUtil::PrepareCodecTypeFormat(OutCodecInfo))
294       Записывает в OutMessage значение FString::Printf(TEXT("Failed to prepare the codec format type, ignoring track #%u."), InTrackID)
295       Возвращает false
298     Вызывает CheckIfDecodable()
300   Иначе
300     Если (SampleType == MP4Boxes::FMP4BoxSampleEntry::ESampleType::Subtitles || SampleType == MP4Boxes::FMP4BoxSampleEntry::ESampleType::TimedText)
302       Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxSampleEntry, ESPMode::ThreadSafe>> Subtitles;
303       Вызывает Stsd->GetSampleDescriptions(Subtitles)
304       Если (Subtitles.Num() != 1)
306         Если (Subtitles.IsEmpty())
308           Записывает в OutMessage значение FString::Printf(TEXT("No subtitle sample entry found in `stsd` box, ignoring track #%u."), InTrackID)
310         Иначе
312           Записывает в OutMessage значение FString::Printf(TEXT("More than one subtitle sample entry found in `stsd` box, ignoring track #%u."), InTrackID)
314         Возвращает false
317       Объявляет — uint32 SubtitleType = Subtitles[0]->GetType();
319       Если (SubtitleType == MP4Utilities::MakeBoxAtom('e','n','c','t') || SubtitleType == MP4Utilities::MakeBoxAtom('e','n','c','u'))
321         Если (!SetupEncryption(SubtitleType, Subtitles[0]))
323           Возвращает false
326       Записывает в OutCodecInfo.Type значение Electra::FCodecTypeFormat::EType::Subtitle
327       Записывает в OutCodecInfo.FourCC значение SubtitleType
328       Вызывает OutCodecInfo.Properties.Emplace<Electra::FCodecTypeFormat::FSubtitle>()
331       Вызывает OutCodecInfo.ExtraBoxes.Emplace(SubtitleType, Subtitles[0]->GetBoxData())
332       Перебор — for(auto& Ch : Subtitles[0]->GetChildren())
334         Вызывает OutCodecInfo.ExtraBoxes.Emplace(Ch->GetType(), Ch->GetBoxData())
336       Если (!ElectraDecodersUtil::PrepareCodecTypeFormat(OutCodecInfo))
338         Записывает в OutMessage значение FString::Printf( TEXT("Failed to prepare the codec format type, ignoring track #%u."), InTrackID)
339         Возвращает false
342     Иначе
342       Если (SampleType == MP4Boxes::FMP4BoxSampleEntry::ESampleType::QTFFTimecode)
344         Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxQTFFTimecodeSampleEntry, ESPMode::ThreadSafe>> Timecodes;
345         Вызывает Stsd->GetSampleDescriptions(Timecodes)
346         Если (Timecodes.Num() != 1)
348           Если (Timecodes.IsEmpty())
350             Записывает в OutMessage значение FString::Printf(TEXT("No timecode sample entry found in `stsd` box, ignoring track #%u."), InTrackID)
352           Иначе
354             Записывает в OutMessage значение FString::Printf(TEXT("More than one timecode sample entry found in `stsd` box, ignoring track #%u."), InTrackID)
356           Возвращает false
359         Выбор ветви — switch(Timecodes[0]->GetType())
361           Ветка MP4Utilities::MakeBoxAtom('t','m','c','d')
363             Объявляет — Electra::FCodecTypeFormat::FTMCDTimecode Timecode;
365             Записывает в Timecode.Flags значение Timecodes[0]->GetFlags()
366             Записывает в Timecode.Timescale значение Timecodes[0]->GetTimescale()
367             Записывает в Timecode.FrameDuration значение Timecodes[0]->GetFrameDuration()
368             Записывает в Timecode.NumberOfFrames значение Timecodes[0]->GetNumberOfFrames()
369             Вызывает OutCodecInfo.Properties.Emplace<Electra::FCodecTypeFormat::FTMCDTimecode>(MoveTemp(Timecode))
370             Записывает в OutCodecInfo.RFC6381 значение MP4Utilities::GetPrintableBoxAtom(Timecodes[0]->GetType())
371             Записывает в OutCodecInfo.FourCC значение Timecodes[0]->GetType()
372             Записывает в OutCodecInfo.DCR значение Timecodes[0]->GetBoxData()
373             Записывает в OutCodecInfo.Type значение Electra::FCodecTypeFormat::EType::Timecode
374             Вызывает AddChildren(Timecodes[0])
375             Выходит из ближайшего цикла или switch — break;
381 Если (OutCodecInfo.Type == Electra::FCodecTypeFormat::EType::Invalid)
383   Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxSampleEntry, ESPMode::ThreadSafe>> Entries;
384   Вызывает Stsd->GetSampleDescriptions(Entries)
385   Вызывает check(Entries.Num() == 1)
386   Записывает в OutMessage значение FString::Printf(TEXT("Track of sample type \"%s\" is not supported, ignoring track #%u."), *MP4Utilities::GetPrintableBoxAtom(Entries[0]->GetType()), InTrackID)
387   Возвращает false
389 Возвращает true
```

<a id="sym-439517"></a>

## ElectraDecodersUtil::MP4::GetTrackFormatInfo::__anonec0113120102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMP4.cpp, строка 29 · function

```
void ElectraDecodersUtil::MP4::GetTrackFormatInfo::__anonec0113120102()
```

Лямбда AST · строки 29–60

```
28 Захват лямбды — [&]
31 Если (CodecFactoryModule)
33   Объявляет — TMap<FString, FVariant> FormatInfo;
34   Объявляет — auto Factory = CodecFactoryModule->GetBestDecoderFactoryForFormat(FormatInfo, OutCodecInfo, TMap<FString, FVariant>());
35   Если (Factory.IsValid())
37     Записывает в OutDecoderInfo.bIsDecodable значение true
39     Объявляет — TMap<FString, FVariant> ConfigOptions;
40     Вызывает Factory->GetConfigurationOptions(ConfigOptions)
41     Если (OutCodecInfo.KeyframeMode == Electra::FCodecTypeFormat::EKeyframeMode::Unknown && ConfigOptions.Find(IElectraDecoderFormatInfo::IsEveryFrameKeyframe))
43       Записывает в OutCodecInfo.KeyframeMode значение !!ElectraDecodersUtil::GetVariantValueSafeI64(FormatInfo, IElectraDecoderFormatInfo::IsEveryFrameKeyframe, 0) ? Electra::FCodecTypeFormat::EKeyframeMode::OnlyKeyframes : Electra::FCodecTypeFormat::EKeyframeMode::DeltaFrames
46     Если (OutCodecInfo.HumanReadableFormatInfo.IsEmpty() && ConfigOptions.Find(IElectraDecoderFormatInfo::HumanReadableFormatName))
48       Записывает в OutCodecInfo.HumanReadableFormatInfo значение ElectraDecodersUtil::GetVariantValueFString(FormatInfo, IElectraDecoderFormatInfo::HumanReadableFormatName)
50     Записывает в OutDecoderInfo.ProviderInfo.Name значение Factory->GetProviderInformation().GetName()
51     Записывает в OutDecoderInfo.ProviderInfo.Version значение Factory->GetProviderInformation().GetVersion()
52     Записывает в OutDecoderInfo.ProviderInfo.Implementation значение Factory->GetProviderInformation().GetImplementation()
53     Записывает в OutDecoderInfo.ProviderInfo.Vendor значение Factory->GetProviderInformation().GetVendor()
55   Иначе
57     Записывает в OutDecoderInfo.bIsDecodable значение false
```

<a id="sym-439518"></a>

## ElectraDecodersUtil::MP4::GetTrackFormatInfo::__anonec0113120202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMP4.cpp, строка 85 · function

```
void ElectraDecodersUtil::MP4::GetTrackFormatInfo::__anonec0113120202(const TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>& InSample)
```

Лямбда AST · строки 85–90

```
84 Захват лямбды — [&OutCodecInfo]
86 Перебор — for(auto& Ch : InSample->GetChildren())
88   Вызывает OutCodecInfo.ExtraBoxes.Emplace(Ch->GetType(), Ch->GetBoxData())
```

<a id="sym-439519"></a>

## ElectraDecodersUtil::MP4::GetTrackFormatInfo::__anonec0113120302

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMP4.cpp, строка 93 · function

```
bool ElectraDecodersUtil::MP4::GetTrackFormatInfo::__anonec0113120302(uint32& InOutSampleType, const TSharedPtr<MP4Boxes::FMP4BoxBase, ESPMode::ThreadSafe>& InSample)
```

Лямбда AST · строки 93–142

```
92 Захват лямбды — [&]
95 Объявляет — auto Frma = InSample->FindBoxRecursive<MP4Boxes::FMP4BoxFRMA>(MP4Utilities::MakeBoxAtom('f','r','m','a'), 2);
96 Если (!Frma)
98   Записывает в OutMessage значение FString::Printf(TEXT("Encrypted track #%u is missing mandatory `frma` box, ignoring this track."), InTrackID)
99   Возвращает false
101 Записывает в InOutSampleType значение Frma->GetOriginalFormat()
103 Вызывает OutDRMInfo.EncryptionInfo.Emplace<Electra::FDRMTypeFormat::FISOEncryptionInfo>()
104 Объявляет — Electra::FDRMTypeFormat::FISOEncryptionInfo& iso = OutDRMInfo.EncryptionInfo.Get<Electra::FDRMTypeFormat::FISOEncryptionInfo>();
106 Если (auto Schm = InSample->FindBoxRecursive<MP4Boxes::FMP4BoxSCHM>(MP4Utilities::MakeBoxAtom('s','c','h','m'), 2))
108   Записывает в iso.Scheme значение Schm->GetSchemeType()
109   Записывает в iso.SchemeVersion значение Schm->GetSchemeVersion()
112 Если (auto Tenc = InSample->FindBoxRecursive<MP4Boxes::FMP4BoxTENC>(MP4Utilities::MakeBoxAtom('t','e','n','c'), 3))
114   Если (Tenc->HasDefaultCryptBlockValues())
116     Объявляет — Electra::FDRMTypeFormat::FISOEncryptionInfo::FBlockPattern ptn;
117     Записывает в ptn.CryptByteBlock значение Tenc->GetDefaultCryptByteBlock()
118     Записывает в ptn.SkipByteBlock значение Tenc->GetDefaultSkipByteBlock()
119     Записывает в iso.BlockPattern значение MoveTemp(ptn)
121   Записывает в iso.DefaultKID значение Tenc->GetDefaultKID()
122   Записывает в iso.DefaultIV значение Tenc->GetDefaultConstantIV()
123   Записывает в iso.DefaultIVSize значение Tenc->GetDefaultPerSampleIVSize()
126 Если (auto Moov = InSample->FindParentBox<MP4Boxes::FMP4BoxMOOV>(MP4Utilities::MakeBoxAtom('m','o','o','v')))
128   Объявляет — TArray<TSharedPtr<MP4Boxes::FMP4BoxPSSH, ESPMode::ThreadSafe>> PsshBoxes;
129   Вызывает Moov->GetAllBoxInstances<MP4Boxes::FMP4BoxPSSH>(PsshBoxes, MP4Utilities::MakeBoxAtom('p','s','s','h'))
130   Перебор — for(auto &pssh : PsshBoxes)
132     Объявляет — Electra::FDRMTypeFormat::FISOEncryptionInfo::FCDMInfo& cdm = iso.CDMInfos.Emplace_GetRef();
133     Записывает в cdm.SystemID значение pssh->GetSystemID()
134     Записывает в cdm.Data значение pssh->GetData()
135     Перебор — for(auto &kid : pssh->GetKIDs())
137       Вызывает cdm.KIDs.Emplace(kid)
141 Возвращает true
```

<a id="sym-439520"></a>

## ElectraDecodersUtil::MPEG::FESDescriptor::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 10 · function

```
bool ElectraDecodersUtil::MPEG::FESDescriptor::Parse(const TConstArrayView<uint8> & InESDS)
```

AST · строки 10–109

```
12 Операция — class FMP4BitReader : public Electra::FBitstreamReader { public: FMP4BitReader(const void* pData, int64 nData) : FBitstreamReader(pData, nData) { } int32 ReadMP4Length() { int32 Length = 0; for (int32 i = 0; i < 4; ++i) { uint32 Bits = GetBits(8); Length = (Length << 7) + (Bits & 0x7f); if ((Bits & 0x80) == 0) break; } return Length; } }
31 Объявляет — FMP4BitReader BitReader(InESDS.GetData(), InESDS.Num());
33 Вызывает CSD.Empty()
35 Если (BitReader.GetBits(8) != 3)
37   Возвращает false
40 Объявляет — int32 ESSize = BitReader.ReadMP4Length();
42 Записывает в ESID значение (uint16)BitReader.GetBits(16)
43 Записывает в bDependsOnStream значение BitReader.GetBits(1) != 0
44 Объявляет — bool bURLFlag = BitReader.GetBits(1) != 0;
45 Объявляет — bool bOCRflag = BitReader.GetBits(1) != 0;
46 Записывает в StreamPriority значение (uint8)BitReader.GetBits(5)
47 Если (bDependsOnStream)
49   Записывает в DependsOnStreamESID значение BitReader.GetBits(16)
51 Если (bURLFlag)
54   Объявляет — uint32 urlLen = BitReader.GetBits(8);
55   Вызывает BitReader.SkipBytes(urlLen)
57 Если (bOCRflag)
60   Вызывает BitReader.SkipBits(16)
64 Если (BitReader.GetBits(8) != 4)
66   Возвращает false
68 Объявляет — int32 ConfigDescrSize = BitReader.ReadMP4Length();
69 Записывает в ObjectTypeID значение static_cast<FObjectTypeID>(BitReader.GetBits(8))
70 Записывает в StreamTypeID значение static_cast<FStreamType>(BitReader.GetBits(6))
72 Вызывает BitReader.SkipBits(1)
74 Вызывает BitReader.SkipBits(1)
75 Записывает в BufferSize значение BitReader.GetBits(24)
76 Записывает в MaxBitrate значение BitReader.GetBits(32)
77 Записывает в AvgBitrate значение BitReader.GetBits(32)
78 Если (ConfigDescrSize > 13)
81   Если (BitReader.GetBits(8) != 5)
83     Возвращает false
85   Объявляет — int32 CodecSize = BitReader.ReadMP4Length();
86   Вызывает CSD.Reserve(CodecSize)
87   Цикл — for (int32 i = 0; i < CodecSize; ++i)
89     Вызывает CSD.Push(BitReader.GetBits(8))
94 Если (BitReader.GetBits(8) != 6)
96   Возвращает false
98 Объявляет — int32 nSLSize = BitReader.ReadMP4Length();
99 Если (nSLSize != 1)
101   Возвращает false
103 Если (BitReader.GetBits(8) != 2)
105   Возвращает false
108 Возвращает true
```

<a id="sym-439521"></a>

## ElectraDecodersUtil::MPEG::FESDescriptor::Parse::FMP4BitReader::FMP4BitReader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 15 · function

```
ElectraDecodersUtil::MPEG::FESDescriptor::Parse::FMP4BitReader::FMP4BitReader(const void * pData,int64 nData)
```

AST · строки 15–17

```
15 Инициализирует — : FBitstreamReader(pData, nData)
16 Пустое тело функции.
```

<a id="sym-439522"></a>

## ElectraDecodersUtil::MPEG::FESDescriptor::Parse::FMP4BitReader::ReadMP4Length

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 18 · function

```
int32 ElectraDecodersUtil::MPEG::FESDescriptor::Parse::FMP4BitReader::ReadMP4Length()
```

AST · строки 18–29

```
20 Объявляет — int32 Length = 0;
21 Цикл — for (int32 i = 0; i < 4; ++i)
23   Объявляет — uint32 Bits = GetBits(8);
24   Записывает в Length значение (Length << 7) + (Bits & 0x7f)
25   Если ((Bits & 0x80) == 0)
26     Выходит из ближайшего цикла или switch — break;
28 Возвращает Length
```

<a id="sym-439523"></a>

## ElectraDecodersUtil::MPEG::AACUtils::GetNumberOfChannelsFromChannelConfiguration

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 122 · function

```
int32 ElectraDecodersUtil::MPEG::AACUtils::GetNumberOfChannelsFromChannelConfiguration(uint32 InChannelConfiguration)
```

AST · строки 122–126

```
124 Объявляет — static const uint8 NumChannelsForConfig[16] = { 0, 1, 2, 3, 4, 5, 6, 7, 0, 0, 0, 7, 8, 0, 8, 0 };
125 Возвращает InChannelConfiguration < 16 ? NumChannelsForConfig[InChannelConfiguration] : 0
```

<a id="sym-439524"></a>

## ElectraDecodersUtil::MPEG::AACUtils::GetSampleRateFromFrequenceIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 128 · function

```
int32 ElectraDecodersUtil::MPEG::AACUtils::GetSampleRateFromFrequenceIndex(uint32 InSamplingFrequencyIndex)
```

AST · строки 128–131

```
130 Возвращает InSamplingFrequencyIndex < 13 ? GIndexToSampleRate[InSamplingFrequencyIndex] : 0
```

<a id="sym-439525"></a>

## ElectraDecodersUtil::MPEG::AACUtils::ParseADTSHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 133 · function

```
bool ElectraDecodersUtil::MPEG::AACUtils::ParseADTSHeader(ADTSheader & OutHeader,const TConstArrayView<uint8> & InHeaderData)
```

AST · строки 133–163

```
135 Если (InHeaderData.Num() < 7)
137   Возвращает false
140 Объявляет — Electra::FBitstreamReader bs(InHeaderData.GetData(), InHeaderData.Num());
141 Записывает в OutHeader.SyncWord значение bs.GetBits(12)
142 Записывает в OutHeader.Version значение bs.GetBits(1)
143 Записывает в OutHeader.Layer значение bs.GetBits(2)
144 Записывает в OutHeader.ProtectionAbsent значение bs.GetBits(1)
145 Записывает в OutHeader.Profile значение bs.GetBits(2)
146 Записывает в OutHeader.SamplingFrequencyIndex значение bs.GetBits(4)
147 Записывает в OutHeader.PrivateStream значение bs.GetBits(1)
148 Записывает в OutHeader.ChannelConfiguration значение bs.GetBits(3)
149 Записывает в OutHeader.Originality значение bs.GetBits(1)
150 Записывает в OutHeader.Home значение bs.GetBits(1)
151 Записывает в OutHeader.Copyrighted значение bs.GetBits(1)
152 Записывает в OutHeader.CopyrightStart значение bs.GetBits(1)
153 Записывает в OutHeader.FrameLength значение bs.GetBits(13)
154 Записывает в OutHeader.BufferFullness значение bs.GetBits(11)
155 Записывает в OutHeader.NumFrames значение bs.GetBits(2)
156 Записывает в OutHeader.HeaderSize значение 7
157 Если (InHeaderData.Num() >= 9 && !OutHeader.ProtectionAbsent)
159   Записывает в OutHeader.CRCifPresent значение bs.GetBits(16)
160   Обновляет OutHeader.HeaderSize операцией += с 2
162 Возвращает OutHeader.SyncWord == 0xfff && OutHeader.Layer == 0 && OutHeader.SamplingFrequencyIndex < 13
```

<a id="sym-439526"></a>

## ElectraDecodersUtil::MPEG::AACParseHelper::GetAudioObjectType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 170 · function

```
uint32 ElectraDecodersUtil::MPEG::AACParseHelper::GetAudioObjectType(Electra::FBitstreamReader & Bitstream)
```

AST · строки 170–178

```
172 Объявляет — uint32 ObjectType = Bitstream.GetBits(5);
173 Если (ObjectType == 31)
175   Записывает в ObjectType значение 32 + Bitstream.GetBits(6)
177 Возвращает ObjectType
```

<a id="sym-439527"></a>

## ElectraDecodersUtil::MPEG::AACParseHelper::GetSamplingRateIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 179 · function

```
uint32 ElectraDecodersUtil::MPEG::AACParseHelper::GetSamplingRateIndex(Electra::FBitstreamReader & Bitstream,uint32 & Rate)
```

AST · строки 179–191

```
181 Объявляет — uint32 SamplingFrequencyIndex = Bitstream.GetBits(4);
182 Если (SamplingFrequencyIndex == 15)
184   Записывает в Rate значение Bitstream.GetBits(24)
186 Иначе
188   Записывает в Rate значение AACUtils::GIndexToSampleRate[SamplingFrequencyIndex]
190 Возвращает SamplingFrequencyIndex
```

<a id="sym-439528"></a>

## ElectraDecodersUtil::MPEG::AACParseHelper::GetGASpecificConfig

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 192 · function

```
void ElectraDecodersUtil::MPEG::AACParseHelper::GetGASpecificConfig(Electra::FBitstreamReader & Bitstream,uint32 SamplingFrequencyIndex,uint32 ChannelConfiguration,uint32 AudioObjectType)
```

AST · строки 192–228

```
194 Объявляет — int32 FrameLengthFlag = Bitstream.GetBits(1);
195 Объявляет — int32 DependsOnCoreDecoder = Bitstream.GetBits(1);
196 Если (DependsOnCoreDecoder)
198   Вызывает Bitstream.SkipBits(14)
200 Объявляет — int32 ExtensionFlag = Bitstream.GetBits(1);
201 Если (ChannelConfiguration == 0)
205 Если (AudioObjectType == 6 || AudioObjectType == 20)
207   Вызывает Bitstream.SkipBits(3)
209 Если (ExtensionFlag)
211   Если (AudioObjectType == 22)
213     Вызывает Bitstream.SkipBits(5)
214     Вызывает Bitstream.SkipBits(11)
216   Если (AudioObjectType == 17 || AudioObjectType == 19 || AudioObjectType == 20 || AudioObjectType == 23)
218     Вызывает Bitstream.SkipBits(1)
219     Вызывает Bitstream.SkipBits(1)
220     Вызывает Bitstream.SkipBits(1)
222   Объявляет — int32 ExtensionFlag3 = Bitstream.GetBits(1);
223   Если (ExtensionFlag)
```

<a id="sym-439529"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::FAACDecoderConfigurationRecord

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 233 · function

```
ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::FAACDecoderConfigurationRecord()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает Reset()
```

<a id="sym-439530"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 238 · function

```
void ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::Reset()
```

AST · строки 238–249

```
240 Записывает в SBRSignal значение -1
241 Записывает в PSSignal значение -1
242 Записывает в ChannelConfiguration значение 0
243 Записывает в SamplingFrequencyIndex значение 0
244 Записывает в SamplingRate значение 0
245 Записывает в ExtSamplingFrequencyIndex значение 0
246 Записывает в ExtSamplingFrequency значение 0
247 Записывает в AOT значение 0
248 Записывает в ExtAOT значение 0
```

<a id="sym-439531"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 251 · function

```
FString ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::GetFormatInfo() const
```

AST · строки 251–267

```
253 Объявляет — FString fi;
254 Если (PSSignal > 0)
256   Записывает в fi значение TEXT("HE-AAC v2")
258 Иначе
258   Если (SBRSignal > 0)
260     Записывает в fi значение TEXT("HE-AAC")
262   Иначе
264     Записывает в fi значение TEXT("AAC")
266 Возвращает fi
```

<a id="sym-439532"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::GetCodecSpecificData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 269 · function

```
const TArray<uint8> & ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::GetCodecSpecificData() const
```

Границы Ctags · строки 269–272

```
271 Возвращает CodecSpecificData
```

<a id="sym-439533"></a>

## ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::ParseFrom

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 274 · function

```
bool ElectraDecodersUtil::MPEG::FAACDecoderConfigurationRecord::ParseFrom(const void * Data,int64 Size)
```

AST · строки 274–344

```
276 Вызывает CodecSpecificData.Empty()
277 Вызывает CodecSpecificData.SetNumUninitialized(Size)
278 Вызывает FMemory::Memcpy(CodecSpecificData.GetData(), Data, Size)
280 Объявляет — Electra::FBitstreamReader bsp(Data, Size);
281 Записывает в SBRSignal значение -1
282 Записывает в PSSignal значение -1
283 Записывает в SamplingRate значение 0
284 Записывает в ExtSamplingFrequency значение 0
285 Записывает в ExtSamplingFrequencyIndex значение 0
286 Записывает в ExtAOT значение 0
287 Записывает в AOT значение AACParseHelper::GetAudioObjectType(bsp)
288 Записывает в SamplingFrequencyIndex значение AACParseHelper::GetSamplingRateIndex(bsp, SamplingRate)
289 Записывает в ChannelConfiguration значение bsp.GetBits(4)
291 Если (AOT == 5 /*SBR*/ || AOT == 29 /*PS*/)
293   Записывает в ExtAOT значение AOT
294   Записывает в SBRSignal значение 1
295   Если (AOT == 29)
297     Записывает в PSSignal значение 1
300   Записывает в ExtSamplingFrequencyIndex значение AACParseHelper::GetSamplingRateIndex(bsp, ExtSamplingFrequency)
301   Записывает в AOT значение AACParseHelper::GetAudioObjectType(bsp)
304 Если (AOT == 2 /*LC*/)
306   Вызывает AACParseHelper::GetGASpecificConfig(bsp, SamplingFrequencyIndex, ChannelConfiguration, AOT)
312 Если (ExtAOT != 5)
314   Цикл с условием — while (bsp.GetRemainingBits() > 15)
316     Объявляет — int32 syncExtensionType = bsp.PeekBits(11);
317     Если (syncExtensionType == 0x2b7)
319       Вызывает bsp.SkipBits(11)
320       Записывает в ExtAOT значение AACParseHelper::GetAudioObjectType(bsp)
321       Если (ExtAOT == 5)
323         Записывает в SBRSignal значение bsp.GetBits(1)
324         Если (SBRSignal)
326           Записывает в ExtSamplingFrequencyIndex значение AACParseHelper::GetSamplingRateIndex(bsp, ExtSamplingFrequency)
329       Если (bsp.GetRemainingBits() > 11 && bsp.GetBits(11) == 0x548)
331         Записывает в PSSignal значение bsp.GetBits(1)
333       Выходит из ближайшего цикла или switch — break;
335     Иначе
337       Вызывает bsp.SkipBits(1)
343 Возвращает true
```

<a id="sym-439534"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::HasValidSync

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 351 · function

```
bool ElectraDecodersUtil::MPEG::UtilsMPEG123::HasValidSync(uint32 InFrameHeader)
```

AST · строки 351–354

```
353 Возвращает (InFrameHeader & 0xffe00000U) == 0xffe00000U
```

<a id="sym-439535"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersionId

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 356 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersionId(uint32 InFrameHeader)
```

AST · строки 356–359

```
358 Возвращает (int32) ((InFrameHeader >> 19) & 3U)
```

<a id="sym-439536"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetLayerIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 361 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetLayerIndex(uint32 InFrameHeader)
```

AST · строки 361–364

```
363 Возвращает (int32) ((InFrameHeader >> 17) & 3U)
```

<a id="sym-439537"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetBitrateIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 366 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetBitrateIndex(uint32 InFrameHeader)
```

AST · строки 366–369

```
368 Возвращает (int32) ((InFrameHeader >> 12) & 15U)
```

<a id="sym-439538"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRateIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 371 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRateIndex(uint32 InFrameHeader)
```

AST · строки 371–374

```
373 Возвращает (int32) ((InFrameHeader >> 10) & 3U)
```

<a id="sym-439539"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelMode

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 376 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelMode(uint32 InFrameHeader)
```

AST · строки 376–379

```
378 Возвращает (int32) ((InFrameHeader >> 6) & 3U)
```

<a id="sym-439540"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetNumPaddingBytes

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 381 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetNumPaddingBytes(uint32 InFrameHeader)
```

AST · строки 381–384

```
383 Возвращает (int32) ((InFrameHeader >> 9) & 1U)
```

<a id="sym-439541"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 386 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetVersion(uint32 InFrameHeader)
```

AST · строки 386–407

```
388 Выбор ветви — switch(GetVersionId(InFrameHeader))
390   Ветка default
392     Возвращает 0
394   Ветка 0
396     Возвращает 3
398   Ветка 2
400     Возвращает 2
402   Ветка 3
404     Возвращает 1
```

<a id="sym-439542"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetLayer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 410 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetLayer(uint32 InFrameHeader)
```

AST · строки 410–431

```
412 Выбор ветви — switch(GetLayerIndex(InFrameHeader))
414   Ветка default
416     Возвращает 0
418   Ветка 1
420     Возвращает 3
422   Ветка 2
424     Возвращает 2
426   Ветка 3
428     Возвращает 1
```

<a id="sym-439543"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetBitrate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 433 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetBitrate(uint32 InFrameHeader)
```

AST · строки 433–456

```
435 Объявляет — static const int16 kBitrateTableMPEG1[3][16] = { { 0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, -1 }, { 0, 32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, -1 }, { 0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, -1 } };
441 Объявляет — static const int16 kBitrateTableMPEG2[3][16] = { { 0, 32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256, -1 }, { 0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160 , -1 }, { 0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160 , -1 } };
447 Объявляет — int32 Version = GetVersion(InFrameHeader);
448 Объявляет — int32 Layer = GetLayer(InFrameHeader);
449 Объявляет — int32 BitrateIndex = GetBitrateIndex(InFrameHeader);
450 Если (Version == 0 || Layer == 0 || BitrateIndex == 15)
452   Возвращает -1
454 Объявляет — int32 bps = Version == 1 ? kBitrateTableMPEG1[Layer - 1][BitrateIndex] : kBitrateTableMPEG2[Layer - 1][BitrateIndex];
455 Возвращает bps * 1000
```

<a id="sym-439544"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 458 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplingRate(uint32 InFrameHeader)
```

AST · строки 458–470

```
460 Объявляет — static const int32 kSamplingRates[4][4] = { { -1, -1, -1, -1 }, // invalid { 44100, 48000, 32000, -1 }, // MPEG 1 { 22050, 24000, 16000, -1 }, // MPEG 2 { 11025, 12000, 8000, -1 } // MPEG 2.5 };
467 Объявляет — int32 Version = GetVersion(InFrameHeader);
468 Объявляет — int32 SampleRateIndex = GetSamplingRateIndex(InFrameHeader);
469 Возвращает kSamplingRates[Version][SampleRateIndex]
```

<a id="sym-439545"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelCount

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 471 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetChannelCount(uint32 InFrameHeader)
```

AST · строки 471–474

```
473 Возвращает GetChannelMode(InFrameHeader) == 3 ? 1 : 2
```

<a id="sym-439546"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetFrameSize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 476 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetFrameSize(uint32 InFrameHeader,int32 InForcedPadding)
```

AST · строки 476–499

```
478 Объявляет — static const int32 kNumCoeffs[2][3] = { { 12, 144, 144 }, // MPEG 1 (layer 1, 2, 3) { 12, 144, 72 } // MPEG 2 / 2.5 (layer 1, 2, 3) };
483 Объявляет — static const int32 kSlotSize[3] = { 4, 1, 1 // Layer 1, 2, 3 };
488 Объявляет — int32 NumPadding = InForcedPadding < 0 ? GetNumPaddingBytes(InFrameHeader) : InForcedPadding;
489 Объявляет — int32 Version = GetVersion(InFrameHeader);
490 Объявляет — int32 Layer = GetLayer(InFrameHeader);
491 Объявляет — int32 Bitrate = GetBitrate(InFrameHeader);
492 Объявляет — int32 SampleRate = GetSamplingRate(InFrameHeader);
493 Если (Version == 0 || Layer == 0 || Bitrate <= 0 || SampleRate <= 0)
495   Возвращает 0
497 Объявляет — int32 FrameSize = (kNumCoeffs[Version==1?0:1][Layer-1] * Bitrate / SampleRate + NumPadding) * kSlotSize[Layer-1];
498 Возвращает FrameSize
```

<a id="sym-439547"></a>

## ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplesPerFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGAudio.cpp, строка 501 · function

```
int32 ElectraDecodersUtil::MPEG::UtilsMPEG123::GetSamplesPerFrame(uint32 InFrameHeader)
```

AST · строки 501–511

```
503 Объявляет — static const int32 kSamplesPerFrame[2][4] = { { 0, 384, 1152, 1152 }, // MPEG 1 (layer 1, 2, 3) { 0, 384, 1152, 576 } // MPEG 2 / 2.5 (layer 1, 2, 3) };
508 Объявляет — int32 Version = GetVersion(InFrameHeader);
509 Объявляет — int32 Layer = GetLayer(InFrameHeader);
510 Возвращает kSamplesPerFrame[Version==1?0:1][Layer]
```

<a id="sym-439548"></a>

## ElectraDecodersUtil::MPEG::FScopedDataPtr::FScopedDataPtr

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 21 · function

```
ElectraDecodersUtil::MPEG::FScopedDataPtr::FScopedDataPtr(void * Addr)
```

AST · строки 21–24

```
22 Инициализирует — : Data(static_cast<T*>(Addr))
23 Пустое тело функции.
```

<a id="sym-439549"></a>

## ElectraDecodersUtil::MPEG::FScopedDataPtr::~FScopedDataPtr

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 25 · function

```
ElectraDecodersUtil::MPEG::FScopedDataPtr::~FScopedDataPtr()
```

AST · строки 25–28

```
27 Вызывает FMemory::Free(static_cast<void*>(Data))
```

<a id="sym-439550"></a>

## ElectraDecodersUtil::MPEG::FScopedDataPtr::operator T*

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 29 · function

```
ElectraDecodersUtil::MPEG::FScopedDataPtr::operator T*()
```

Границы Ctags · строки 29–32

```
31 Возвращает Data
```

<a id="sym-439551"></a>

## ElectraDecodersUtil::MPEG::ExtractSEIMessages

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 40 · function

```
bool ElectraDecodersUtil::MPEG::ExtractSEIMessages(TArray<FSEIMessage> & OutMessages,const void * InBitstream,uint64 InBitstreamLength,ESEIStreamType StreamType,bool bIsPrefixSEI)
```

AST · строки 40–149

```
42 Объявляет — auto EBSPtoRBSP = [](uint8* OutBuf, const uint8* InBuf, int32 NumBytesIn) -> int32 { uint8* OutBase = OutBuf; while(NumBytesIn-- > 0) { uint8 b = *InBuf++; *OutBuf++ = b; if (b == 0) { if (NumBytesIn > 1) { if (InBuf[0] == 0x00 && InBuf[1] == 0x03) { *OutBuf++ = 0x00; InBuf += 2; NumBytesIn -= 2; } } } } return OutBuf - OutBase; };
65 Объявляет — FScopedDataPtr<uint8> RBSP(FMemory::Malloc((uint32) InBitstreamLength));
66 Объявляет — int32 RBSPsize = EBSPtoRBSP(RBSP, static_cast<const uint8*>(InBitstream), (int32)InBitstreamLength);
67 Объявляет — Electra::FBitstreamReader BitReader(RBSP, RBSPsize);
69 Цикл с условием — while(BitReader.GetRemainingByteLength() > 0)
71   Объявляет — uint32 next8;
72   Объявляет — uint32 payloadType = 0;
73   Тело цикла — do
75     Если (BitReader.GetRemainingByteLength() == 0)
77       Возвращает false
79     Записывает в next8 значение BitReader.GetBits(8)
80     Обновляет payloadType операцией += с next8
73   Условие продолжения — (next8 == 255)
84   Объявляет — uint32 payloadSize = 0;
85   Тело цикла — do
87     Если (BitReader.GetRemainingByteLength() == 0)
89       Возвращает false
91     Записывает в next8 значение BitReader.GetBits(8)
92     Обновляет payloadSize операцией += с next8
85   Условие продолжения — (next8 == 255)
96   Вызывает check(BitReader.GetRemainingByteLength() >= payloadSize)
97   Если (BitReader.GetRemainingByteLength() < payloadSize)
99     Возвращает false
101   Объявляет — FSEIMessage &m = OutMessages.Emplace_GetRef();
102   Записывает в m.PayloadType значение payloadType
104   Вызывает m.Message.Reserve(payloadSize)
105   Вызывает m.Message.SetNumUninitialized(payloadSize)
106   Если (!BitReader.GetAlignedBytes(m.Message.GetData(), payloadSize))
108     Возвращает false
143   Если (BitReader.GetRemainingByteLength() == 1 && BitReader.PeekBits(8) == 0x80)
145     Выходит из ближайшего цикла или switch — break;
148 Возвращает true
```

<a id="sym-439552"></a>

## ElectraDecodersUtil::MPEG::ExtractSEIMessages::__anon5cbefac10102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 43 · function

```
int32 ElectraDecodersUtil::MPEG::ExtractSEIMessages::__anon5cbefac10102(uint8* OutBuf, const uint8* InBuf, int32 NumBytesIn)
```

Лямбда AST · строки 43–63

```
42 Захват лямбды — []
44 Объявляет — uint8* OutBase = OutBuf;
45 Цикл с условием — while(NumBytesIn-- > 0)
47   Объявляет — uint8 b = *InBuf++;
48   Записывает в *OutBuf++ значение b
49   Если (b == 0)
51     Если (NumBytesIn > 1)
53       Если (InBuf[0] == 0x00 && InBuf[1] == 0x03)
55         Записывает в *OutBuf++ значение 0x00
56         Обновляет InBuf операцией += с 2
57         Обновляет NumBytesIn операцией -= с 2
62 Возвращает OutBuf - OutBase
```

<a id="sym-439553"></a>

## ElectraDecodersUtil::MPEG::ParseFromSEIMessage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 152 · function

```
bool ElectraDecodersUtil::MPEG::ParseFromSEIMessage(FSEImastering_display_colour_volume & OutMDCV,const FSEIMessage & InMessage)
```

AST · строки 152–169

```
154 Если (InMessage.PayloadType == FSEIMessage::EPayloadType::PT_mastering_display_colour_volume && InMessage.Message.Num() >= 24)
156   Объявляет — Electra::FBitstreamReader BitReader(InMessage.Message.GetData(), InMessage.Message.Num());
157   Цикл — for(int32 i=0; i<3; ++i)
159     Записывает в OutMDCV.display_primaries_x[i] значение BitReader.GetBits(16)
160     Записывает в OutMDCV.display_primaries_y[i] значение BitReader.GetBits(16)
162   Записывает в OutMDCV.white_point_x значение BitReader.GetBits(16)
163   Записывает в OutMDCV.white_point_y значение BitReader.GetBits(16)
164   Записывает в OutMDCV.max_display_mastering_luminance значение BitReader.GetBits(32)
165   Записывает в OutMDCV.min_display_mastering_luminance значение BitReader.GetBits(32)
166   Возвращает true
168 Возвращает false
```

<a id="sym-439554"></a>

## ElectraDecodersUtil::MPEG::ParseFromMDCVBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 171 · function

```
bool ElectraDecodersUtil::MPEG::ParseFromMDCVBox(FSEImastering_display_colour_volume & OutMDCV,const TConstArrayView<uint8> & InMDCVBox)
```

AST · строки 171–194

```
173 Если (InMDCVBox.IsEmpty())
175   Возвращает false
177 Объявляет — MP4Utilities::FMP4AtomReader boxReader(InMDCVBox);
178 Цикл — for(int32 i=0; i<3; ++i)
180   Если (!boxReader.Read(OutMDCV.display_primaries_x[i]) || !boxReader.Read(OutMDCV.display_primaries_y[i]))
182     Возвращает false
185 Если (!boxReader.Read(OutMDCV.white_point_x) || !boxReader.Read(OutMDCV.white_point_y))
187   Возвращает false
189 Если (!boxReader.Read(OutMDCV.max_display_mastering_luminance) || !boxReader.Read(OutMDCV.min_display_mastering_luminance))
191   Возвращает false
193 Возвращает true
```

<a id="sym-439555"></a>

## ElectraDecodersUtil::MPEG::BuildMDCVBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 195 · function

```
TArray<uint8> ElectraDecodersUtil::MPEG::BuildMDCVBox(const FSEImastering_display_colour_volume & InFromDisplayColorVolume)
```

AST · строки 195–212

```
197 Объявляет — Electra::FBitstreamWriter bw;
199 Вызывает bw.PutBits((uint16)InFromDisplayColorVolume.display_primaries_x[1], 16)
200 Вызывает bw.PutBits((uint16)InFromDisplayColorVolume.display_primaries_y[1], 16)
201 Вызывает bw.PutBits((uint16)InFromDisplayColorVolume.display_primaries_x[2], 16)
202 Вызывает bw.PutBits((uint16)InFromDisplayColorVolume.display_primaries_y[2], 16)
203 Вызывает bw.PutBits((uint16)InFromDisplayColorVolume.display_primaries_x[0], 16)
204 Вызывает bw.PutBits((uint16)InFromDisplayColorVolume.display_primaries_y[0], 16)
205 Вызывает bw.PutBits((uint16)InFromDisplayColorVolume.white_point_x, 16)
206 Вызывает bw.PutBits((uint16)InFromDisplayColorVolume.white_point_y, 16)
207 Вызывает bw.PutBits((uint32)InFromDisplayColorVolume.max_display_mastering_luminance, 32)
208 Вызывает bw.PutBits((uint32)InFromDisplayColorVolume.min_display_mastering_luminance, 32)
209 Объявляет — TArray<uint8> Box;
210 Вызывает bw.GetArray(Box)
211 Возвращает Box
```

<a id="sym-439556"></a>

## ElectraDecodersUtil::MPEG::ParseFromSEIMessage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 215 · function

```
bool ElectraDecodersUtil::MPEG::ParseFromSEIMessage(FSEIcontent_light_level_info & OutCLLI,const FSEIMessage & InMessage)
```

AST · строки 215–225

```
217 Если (InMessage.PayloadType == FSEIMessage::EPayloadType::PT_content_light_level_info && InMessage.Message.Num() >= 4)
219   Объявляет — Electra::FBitstreamReader BitReader(InMessage.Message.GetData(), InMessage.Message.Num());
220   Записывает в OutCLLI.max_content_light_level значение BitReader.GetBits(16)
221   Записывает в OutCLLI.max_pic_average_light_level значение BitReader.GetBits(16)
222   Возвращает true
224 Возвращает false
```

<a id="sym-439557"></a>

## ElectraDecodersUtil::MPEG::ParseFromCOLLBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 226 · function

```
bool ElectraDecodersUtil::MPEG::ParseFromCOLLBox(FSEIcontent_light_level_info & OutCLLI,const TConstArrayView<uint8> & InCOLLBox)
```

AST · строки 226–238

```
228 Если (InCOLLBox.Num() > 4)
230   Объявляет — uint8 BoxVersion = InCOLLBox[0];
231   Если (BoxVersion == 0)
234     Возвращает ParseFromCLLIBox(OutCLLI, MakeConstArrayView(InCOLLBox.GetData() + 4, InCOLLBox.Num() - 4))
237 Возвращает false
```

<a id="sym-439558"></a>

## ElectraDecodersUtil::MPEG::ParseFromCLLIBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 239 · function

```
bool ElectraDecodersUtil::MPEG::ParseFromCLLIBox(FSEIcontent_light_level_info & OutCLLI,const TConstArrayView<uint8> & InCLLIBox)
```

AST · строки 239–255

```
241 Операция — static_assert(sizeof(FSEIcontent_light_level_info::max_content_light_level) == 2);
242 Операция — static_assert(sizeof(FSEIcontent_light_level_info::max_pic_average_light_level) == 2);
243 Если (InCLLIBox.IsEmpty())
245   Возвращает false
247 Объявляет — MP4Utilities::FMP4AtomReader boxReader(InCLLIBox);
248 Записывает в OutCLLI.max_content_light_level значение 0
249 Записывает в OutCLLI.max_pic_average_light_level значение 0
250 Если (!boxReader.Read(OutCLLI.max_content_light_level) || !boxReader.Read(OutCLLI.max_pic_average_light_level))
252   Возвращает false
254 Возвращает true
```

<a id="sym-439559"></a>

## ElectraDecodersUtil::MPEG::BuildCLLIBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 256 · function

```
TArray<uint8> ElectraDecodersUtil::MPEG::BuildCLLIBox(const FSEIcontent_light_level_info & InFromContentLightLevel)
```

AST · строки 256–264

```
258 Объявляет — Electra::FBitstreamWriter bw;
259 Вызывает bw.PutBits((uint16)InFromContentLightLevel.max_content_light_level, 16)
260 Вызывает bw.PutBits((uint16)InFromContentLightLevel.max_pic_average_light_level, 16)
261 Объявляет — TArray<uint8> Box;
262 Вызывает bw.GetArray(Box)
263 Возвращает Box
```

<a id="sym-439560"></a>

## ElectraDecodersUtil::MPEG::ParseFromSEIMessage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 269 · function

```
bool ElectraDecodersUtil::MPEG::ParseFromSEIMessage(FSEIalternative_transfer_characteristics & OutATC,const FSEIMessage & InMessage)
```

AST · строки 269–278

```
271 Если (InMessage.PayloadType == FSEIMessage::EPayloadType::PT_alternative_transfer_characteristics && InMessage.Message.Num() >= 1)
273   Объявляет — Electra::FBitstreamReader BitReader(InMessage.Message.GetData(), InMessage.Message.Num());
274   Записывает в OutATC.preferred_transfer_characteristics значение BitReader.GetBits(8)
275   Возвращает true
277 Возвращает false
```

<a id="sym-439561"></a>

## ElectraDecodersUtil::MPEG::ParseFromCOLRBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 280 · function

```
bool ElectraDecodersUtil::MPEG::ParseFromCOLRBox(FCommonColorimetry & OutColorimetry,const TConstArrayView<uint8> & InCOLRBox)
```

AST · строки 280–309

```
282 Если (InCOLRBox.Num())
284   Объявляет — MP4Utilities::FMP4AtomReader boxReader(InCOLRBox);
285   Объявляет — uint32 Type;
286   Если (boxReader.Read(Type))
288     Если (Type == MP4Utilities::MakeBoxAtom('n','c','l','x') || Type == MP4Utilities::MakeBoxAtom('n', 'c', 'l', 'c'))
290       Объявляет — uint16 colour_primaries, transfer_characteristics, matrix_coeffs;
291       Объявляет — uint8 video_full_range_flag = 0;
292       Если (boxReader.Read(colour_primaries) && boxReader.Read(transfer_characteristics) && boxReader.Read(matrix_coeffs))
294         Если (Type == MP4Utilities::MakeBoxAtom('n','c','l','x') && !boxReader.Read(video_full_range_flag))
296           Возвращает false
298         Записывает в OutColorimetry.colour_primaries значение (uint8) colour_primaries
299         Записывает в OutColorimetry.transfer_characteristics значение (uint8)transfer_characteristics
300         Записывает в OutColorimetry.matrix_coeffs значение (uint8)matrix_coeffs
301         Записывает в OutColorimetry.video_full_range_flag значение (uint8)video_full_range_flag
302         Записывает в OutColorimetry.video_format значение 5
303         Возвращает true
308 Возвращает false
```

<a id="sym-439562"></a>

## ElectraDecodersUtil::MPEG::BuildCOLRBox

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo.cpp, строка 311 · function

```
TArray<uint8> ElectraDecodersUtil::MPEG::BuildCOLRBox(const FCommonColorimetry & InFromColorimetry)
```

AST · строки 311–323

```
313 Объявляет — Electra::FBitstreamWriter bw;
314 Вызывает bw.PutBits(MP4Utilities::MakeBoxAtom('n','c','l','x'), 32)
315 Вызывает bw.PutBits((uint16)InFromColorimetry.colour_primaries, 16)
316 Вызывает bw.PutBits((uint16)InFromColorimetry.transfer_characteristics, 16)
317 Вызывает bw.PutBits((uint16)InFromColorimetry.matrix_coeffs, 16)
318 Вызывает bw.PutBits(InFromColorimetry.video_full_range_flag, 1)
319 Вызывает bw.PutBits(0, 7)
320 Объявляет — TArray<uint8> Box;
321 Вызывает bw.GetArray(Box)
322 Возвращает Box
```

<a id="sym-439563"></a>

## ElectraDecodersUtil::MPEG::H264::EBSPtoRBSP

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 36 · function

```
uint64 ElectraDecodersUtil::MPEG::H264::EBSPtoRBSP(TArray<uint64> & OutRemovedInBufPos,uint8 * OutBuf,const uint8 * InBuf,uint64 InNumBytes)
```

AST · строки 36–73

```
39 Объявляет — const uint8* OutBase = OutBuf;
40 Объявляет — uint64 Prev=0;
41 Цикл — for(int64 i=0,iMax=(int64)InNumBytes-2; i<iMax; )
44   Если (InBuf[i+2] > 3)
46     Обновляет i операцией += с 3
47     Переходит к следующей итерации — continue;
49   Если (InBuf[i+2] != 3)
51     Операция — ++i
52     Переходит к следующей итерации — continue;
55   Если (InBuf[i] == 0 && InBuf[i+1] == 0)
57     Объявляет — const uint32 np = i+2;
58     Вызывает OutRemovedInBufPos.Emplace(np)
59     Объявляет — uint32 nb = np-Prev;
60     Вызывает FMemory::Memcpy(OutBuf, InBuf + Prev, nb)
61     Обновляет OutBuf операцией += с nb
62     Записывает в Prev значение np+1
64   Обновляет i операцией += с 3
66 Если (Prev < InNumBytes)
68   Объявляет — uint32 nb = InNumBytes-Prev;
69   Вызывает FMemory::Memcpy(OutBuf, InBuf + Prev, nb)
70   Обновляет OutBuf операцией += с nb
72 Возвращает OutBuf - OutBase
```

<a id="sym-439564"></a>

## ElectraDecodersUtil::MPEG::H264::MakeRBSP

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 74 · function

```
TUniquePtr<FRBSP> ElectraDecodersUtil::MPEG::H264::MakeRBSP(const uint8 * InData,uint64 InDataSize)
```

AST · строки 74–80

```
76 Объявляет — auto Ptr = MakeUnique<FRBSP>(InDataSize);
77 Объявляет — uint64 AdjustedSize = EBSPtoRBSP(Ptr->RemovedAtSrc, Ptr->Data.GetData(), InData, InDataSize);
78 Вызывает Ptr->Data.SetNum((int32)AdjustedSize)
79 Возвращает Ptr
```

<a id="sym-439565"></a>

## ElectraDecodersUtil::MPEG::H264::ParseBitstreamForNALUs

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 82 · function

```
bool ElectraDecodersUtil::MPEG::H264::ParseBitstreamForNALUs(TArray<FNaluInfo> & OutNALUs,const uint8 * InBitstream,uint64 InBitstreamLength)
```

AST · строки 82–140

```
84 Если (!InBitstream)
86   Возвращает false
88 Иначе
88   Если (InBitstreamLength < 3)
90     Вызывает UE_LOGF(LogElectraDecoders, Error, "Bitstream too short to parse for NALUs")
91     Возвращает false
94 Объявляет — uint64 i=0;
95 Цикл — for(uint64 iMax=InBitstreamLength-2; i<iMax; )
97   Если (InBitstream[i+2] > 1)
99     Обновляет i операцией += с 3
101   Иначе
101     Если (InBitstream[i+2] == 1)
103       Если (InBitstream[i+1] == 0 && InBitstream[i] == 0)
106         Объявляет — const bool bOff1 = i > 0 && InBitstream[i-1] == 0;
107         Объявляет — uint64 Offset = bOff1 ? i-1 : i;
109         Если (OutNALUs.Num())
111           Записывает в OutNALUs.Last().Size значение Offset - (OutNALUs.Last().Offset + OutNALUs.Last().UnitLength)
114         Объявляет — FNaluInfo& NalInfo = OutNALUs.Emplace_GetRef();
115         Записывает в NalInfo.Offset значение Offset
116         Записывает в NalInfo.UnitLength значение bOff1 ? 4 : 3
117         Объявляет — uint8 nut = InBitstream[NalInfo.Offset + NalInfo.UnitLength];
118         Если ((nut & 0x80) != 0)
120           Вызывает UE_LOGF(LogElectraDecoders, Error, "Forbidden zero bit in NAL header is not zero!")
121           Возвращает false
123         Записывает в NalInfo.Type значение nut & 31
124         Записывает в NalInfo.RefIdc значение (nut >> 5) & 3
126       Обновляет i операцией += с 3
128     Иначе
130       Операция — ++i
133 Если (OutNALUs.IsEmpty())
135   Вызывает UE_LOGF(LogElectraDecoders, Error, "No NALUs found in bitstream!")
136   Возвращает false
138 Записывает в OutNALUs.Last().Size значение InBitstreamLength - (OutNALUs.Last().Offset + OutNALUs.Last().UnitLength)
139 Возвращает true
```

<a id="sym-439566"></a>

## ElectraDecodersUtil::MPEG::H264::ParseScalingLists

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 142 · function

```
bool ElectraDecodersUtil::MPEG::H264::ParseScalingLists(const FSequenceParameterSet * InSPS,const FPictureParameterSet * InPPS,uint8 scaling_list_present_flag[12],uint8 ScalingList4x4[6][16],uint8 ScalingList8x8[6][64],FBitstreamReaderH264 & br)
```

AST · строки 142–236

```
144 Операция — struct sl { static bool scaling_list(uint8* ScalingList, int32 sizeOfScalingList, const uint8* DefaultScalingMatrix, FBitstreamReaderH264& br) { const uint8* Scanninglist = sizeOfScalingList == 16 ? ScanOrderZZ4 : ScanOrderZZ8; int32 lastScale = 8; int32 nextScale = 8; for(int32 j=0; j<sizeOfScalingList; ++j) { int32 scanJ = Scanninglist[j]; if (nextScale != 0) { int32 delta_scale = br.se_v(); if (!(delta_scale >= -128 && delta_scale < 127)) { UE_LOGF(LogElectraDecoders, Error, "delta_scale in scaling list is out of range"); return false; } nextScale = (lastScale + delta_scale + 256) % 256; bool useDefaultScalingMatrixFlag = (scanJ==0 && nextScale==0); if (useDefaultScalingMatrixFlag) { // This can only happen on the first entry (scanJ == j == 0) and if // it does the loop won't do anything useful any more as nextScale is // and will remain 0. // So it is ok to copy the provided default list now and leave. FMemory::Memcpy(ScalingList, DefaultScalingMatrix, sizeOfScalingList); return true; } } ScalingList[scanJ] = nextScale == 0 ? lastScale : nextScale; lastScale = ScalingList[scanJ]; } return true; } static bool parse_scaling_list(uint8* ScalingList, int32 sizeOfScalingList, const uint8* DefaultScalingMatrix, const uint8* FallbackScalingMatrix, FBitstreamReaderH264& br) { if (br.GetBits(1)) { return scaling_list(ScalingList, sizeOfScalingList, DefaultScalingMatrix, br); } else { FMemory::Memcpy(ScalingList, FallbackScalingMatrix, sizeOfScalingList); return true; } } }
193 Объявляет — bool bUseSPS = InPPS && InSPS->seq_scaling_matrix_present_flag != 0;
195 Если (!InPPS)
197   Если (!sl::parse_scaling_list(ScalingList4x4[0], sizeof(ScalingList4x4[0]), Default_4x4_Intra, Default_4x4_Intra, br))
197     Возвращает false
198   Если (!sl::parse_scaling_list(ScalingList4x4[1], sizeof(ScalingList4x4[1]), Default_4x4_Intra, ScalingList4x4[0], br))
198     Возвращает false
199   Если (!sl::parse_scaling_list(ScalingList4x4[2], sizeof(ScalingList4x4[2]), Default_4x4_Intra, ScalingList4x4[1], br))
199     Возвращает false
200   Если (!sl::parse_scaling_list(ScalingList4x4[3], sizeof(ScalingList4x4[3]), Default_4x4_Inter, Default_4x4_Inter, br))
200     Возвращает false
201   Если (!sl::parse_scaling_list(ScalingList4x4[4], sizeof(ScalingList4x4[4]), Default_4x4_Inter, ScalingList4x4[3], br))
201     Возвращает false
202   Если (!sl::parse_scaling_list(ScalingList4x4[5], sizeof(ScalingList4x4[5]), Default_4x4_Inter, ScalingList4x4[4], br))
202     Возвращает false
204 Иначе
206   Если (!sl::parse_scaling_list(ScalingList4x4[0], sizeof(ScalingList4x4[0]), Default_4x4_Intra, bUseSPS ? InSPS->ScalingList4x4[0] : Default_4x4_Intra, br))
206     Возвращает false
207   Если (!sl::parse_scaling_list(ScalingList4x4[1], sizeof(ScalingList4x4[1]), Default_4x4_Intra, ScalingList4x4[0], br))
207     Возвращает false
208   Если (!sl::parse_scaling_list(ScalingList4x4[2], sizeof(ScalingList4x4[2]), Default_4x4_Intra, ScalingList4x4[1], br))
208     Возвращает false
209   Если (!sl::parse_scaling_list(ScalingList4x4[3], sizeof(ScalingList4x4[3]), Default_4x4_Inter, bUseSPS ? InSPS->ScalingList4x4[3] : Default_4x4_Inter, br))
209     Возвращает false
210   Если (!sl::parse_scaling_list(ScalingList4x4[4], sizeof(ScalingList4x4[4]), Default_4x4_Inter, ScalingList4x4[3], br))
210     Возвращает false
211   Если (!sl::parse_scaling_list(ScalingList4x4[5], sizeof(ScalingList4x4[5]), Default_4x4_Inter, ScalingList4x4[4], br))
211     Возвращает false
214 Если (!InPPS || InPPS->transform_8x8_mode_flag)
216   Если (!InPPS)
218     Если (!sl::parse_scaling_list(ScalingList8x8[0], sizeof(ScalingList8x8[0]), Default_8x8_Intra, Default_8x8_Intra, br))
218       Возвращает false
219     Если (!sl::parse_scaling_list(ScalingList8x8[1], sizeof(ScalingList8x8[1]), Default_8x8_Inter, Default_8x8_Inter, br))
219       Возвращает false
221   Иначе
223     Если (!sl::parse_scaling_list(ScalingList8x8[0], sizeof(ScalingList8x8[0]), Default_8x8_Intra, bUseSPS ? InSPS->ScalingList8x8[0] : Default_8x8_Intra, br))
223       Возвращает false
224     Если (!sl::parse_scaling_list(ScalingList8x8[1], sizeof(ScalingList8x8[1]), Default_8x8_Inter, bUseSPS ? InSPS->ScalingList8x8[1] : Default_8x8_Inter, br))
224       Возвращает false
227   Если (InSPS->chroma_format_idc == 3)
229     Если (!sl::parse_scaling_list(ScalingList8x8[2], sizeof(ScalingList8x8[2]), Default_8x8_Intra, ScalingList8x8[0], br))
229       Возвращает false
230     Если (!sl::parse_scaling_list(ScalingList8x8[3], sizeof(ScalingList8x8[3]), Default_8x8_Inter, ScalingList8x8[1], br))
230       Возвращает false
231     Если (!sl::parse_scaling_list(ScalingList8x8[4], sizeof(ScalingList8x8[4]), Default_8x8_Intra, ScalingList8x8[2], br))
231       Возвращает false
232     Если (!sl::parse_scaling_list(ScalingList8x8[5], sizeof(ScalingList8x8[5]), Default_8x8_Inter, ScalingList8x8[3], br))
232       Возвращает false
235 Возвращает true
```

<a id="sym-439567"></a>

## ElectraDecodersUtil::MPEG::H264::ParseScalingLists::sl::scaling_list

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 146 · function

```
bool ElectraDecodersUtil::MPEG::H264::ParseScalingLists::sl::scaling_list(uint8 * ScalingList,int32 sizeOfScalingList,const uint8 * DefaultScalingMatrix,FBitstreamReaderH264 & br)
```

AST · строки 146–178

```
148 Объявляет — const uint8* Scanninglist = sizeOfScalingList == 16 ? ScanOrderZZ4 : ScanOrderZZ8;
149 Объявляет — int32 lastScale = 8;
150 Объявляет — int32 nextScale = 8;
151 Цикл — for(int32 j=0; j<sizeOfScalingList; ++j)
153   Объявляет — int32 scanJ = Scanninglist[j];
154   Если (nextScale != 0)
156     Объявляет — int32 delta_scale = br.se_v();
157     Если (!(delta_scale >= -128 && delta_scale < 127))
159       Вызывает UE_LOGF(LogElectraDecoders, Error, "delta_scale in scaling list is out of range")
160       Возвращает false
162     Записывает в nextScale значение (lastScale + delta_scale + 256) % 256
163     Объявляет — bool useDefaultScalingMatrixFlag = (scanJ==0 && nextScale==0);
164     Если (useDefaultScalingMatrixFlag)
170       Вызывает FMemory::Memcpy(ScalingList, DefaultScalingMatrix, sizeOfScalingList)
171       Возвращает true
174   Записывает в ScalingList[scanJ] значение nextScale == 0 ? lastScale : nextScale
175   Записывает в lastScale значение ScalingList[scanJ]
177 Возвращает true
```

<a id="sym-439568"></a>

## ElectraDecodersUtil::MPEG::H264::ParseScalingLists::sl::parse_scaling_list

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 179 · function

```
bool ElectraDecodersUtil::MPEG::H264::ParseScalingLists::sl::parse_scaling_list(uint8 * ScalingList,int32 sizeOfScalingList,const uint8 * DefaultScalingMatrix,const uint8 * FallbackScalingMatrix,FBitstreamReaderH264 & br)
```

AST · строки 179–190

```
181 Если (br.GetBits(1))
183   Возвращает scaling_list(ScalingList, sizeOfScalingList, DefaultScalingMatrix, br)
185 Иначе
187   Вызывает FMemory::Memcpy(ScalingList, FallbackScalingMatrix, sizeOfScalingList)
188   Возвращает true
```

<a id="sym-439569"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetMaxDPBSize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 239 · function

```
int32 ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetMaxDPBSize() const
```

AST · строки 239–284

```
242 Объявляет — int32 PicSizeMBs = (pic_width_in_mbs_minus1 + 1) * (pic_height_in_map_units_minus1 + 1) * (frame_mbs_only_flag ? 1:2);
243 Объявляет — int32 Size = 0;
244 Выбор ветви — switch(level_idc)
246   Ветка 0
246     Возвращает 16
247   Ветка 9
247     Записывает в Size значение 396
247     Выходит из ближайшего цикла или switch — break;
248   Ветка 10
248     Записывает в Size значение 396
248     Выходит из ближайшего цикла или switch — break;
249   Ветка 11
249     Записывает в Size значение (constraint_set3_flag && !(profile_idc==0 || profile_idc==44 || profile_idc==100 || profile_idc==110 || profile_idc==122 || profile_idc==244)) ? 396 : 900
249     Выходит из ближайшего цикла или switch — break;
250   Ветка 12
250     Записывает в Size значение 2376
250     Выходит из ближайшего цикла или switch — break;
251   Ветка 13
251     Записывает в Size значение 2376
251     Выходит из ближайшего цикла или switch — break;
252   Ветка 20
252     Записывает в Size значение 2376
252     Выходит из ближайшего цикла или switch — break;
253   Ветка 21
253     Записывает в Size значение 4752
253     Выходит из ближайшего цикла или switch — break;
254   Ветка 22
254     Записывает в Size значение 8100
254     Выходит из ближайшего цикла или switch — break;
255   Ветка 30
255     Записывает в Size значение 8100
255     Выходит из ближайшего цикла или switch — break;
256   Ветка 31
256     Записывает в Size значение 18000
256     Выходит из ближайшего цикла или switch — break;
257   Ветка 32
257     Записывает в Size значение 20480
257     Выходит из ближайшего цикла или switch — break;
258   Ветка 40
258     Записывает в Size значение 32768
258     Выходит из ближайшего цикла или switch — break;
259   Ветка 41
259     Записывает в Size значение 32768
259     Выходит из ближайшего цикла или switch — break;
260   Ветка 42
260     Записывает в Size значение 34816
260     Выходит из ближайшего цикла или switch — break;
261   Ветка 50
261     Записывает в Size значение 110400
261     Выходит из ближайшего цикла или switch — break;
262   Ветка 51
262     Записывает в Size значение 184320
262     Выходит из ближайшего цикла или switch — break;
263   Ветка 52
263     Записывает в Size значение 184320
263     Выходит из ближайшего цикла или switch — break;
264   Ветка 60
265   Ветка 61
266   Ветка 62
266     Записывает в Size значение 696320
266     Выходит из ближайшего цикла или switch — break;
267   Ветка default
268     Вызывает UE_LOGF(LogElectraDecoders, Error, "Invalid level value %u", level_idc)
269     Возвращает -1
271 Обновляет Size операцией /= с PicSizeMBs
281 Записывает в Size значение Min(Size, 16)
283 Возвращает Size
```

<a id="sym-439570"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetDPBSize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 285 · function

```
int32 ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetDPBSize() const
```

AST · строки 285–307

```
287 Объявляет — int32 MaxSize = GetMaxDPBSize();
288 Если (MaxSize <= 0)
290   Возвращает MaxSize
292 Если (vui_parameters_present_flag != 0 && bitstream_restriction_flag != 0)
303   Объявляет — uint32 SizeFromVUI = Max(1U, max_dec_frame_buffering);
304   Записывает в MaxSize значение (int32)SizeFromVUI
306 Возвращает MaxSize
```

<a id="sym-439571"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 308 · function

```
int32 ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetWidth() const
```

AST · строки 308–311

```
310 Возвращает (pic_width_in_mbs_minus1 + 1) * 16
```

<a id="sym-439572"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 312 · function

```
int32 ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetHeight() const
```

AST · строки 312–315

```
314 Возвращает (pic_height_in_map_units_minus1 + 1) * 16
```

<a id="sym-439573"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetDisplaySize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 316 · function

```
void ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetDisplaySize(int32 & OutWidth,int32 & OutHeight) const
```

AST · строки 316–322

```
318 Объявляет — int32 cl,cr,ct,cb;
319 Вызывает GetCrop(cl,cr,ct,cb)
320 Записывает в OutWidth значение GetWidth() - cl - cr
321 Записывает в OutHeight значение GetHeight() - ct - cb
```

<a id="sym-439574"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetDisplaySize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 323 · function

```
void ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetDisplaySize(uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 323–329

```
325 Объявляет — int32 w,h;
326 Вызывает GetDisplaySize(w, h)
327 Записывает в OutWidth значение (uint32) w
328 Записывает в OutHeight значение (uint32) h
```

<a id="sym-439575"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetCrop

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 330 · function

```
void ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetCrop(int32 & OutLeft,int32 & OutRight,int32 & OutTop,int32 & OutBottom) const
```

AST · строки 330–347

```
332 Если (frame_cropping_flag)
336   Объявляет — const int32 CropUnitX = 2;
337   Объявляет — const int32 CropUnitY = 2;
338   Записывает в OutLeft значение (uint16)frame_crop_left_offset * CropUnitX
339   Записывает в OutRight значение (uint16)frame_crop_right_offset * CropUnitX
340   Записывает в OutTop значение (uint16)frame_crop_top_offset * CropUnitY
341   Записывает в OutBottom значение (uint16)frame_crop_bottom_offset * CropUnitY
343 Иначе
345   Записывает в OutLeft значение OutRight = OutTop = OutBottom = 0
```

<a id="sym-439576"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetAspect

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 348 · function

```
void ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetAspect(int32 & OutSarW,int32 & OutSarH) const
```

AST · строки 348–379

```
350 Если (vui_parameters_present_flag && aspect_ratio_info_present_flag)
352   Выбор ветви — switch (aspect_ratio_idc)
354     Ветка default
354       Записывает в OutSarW значение OutSarH = 0
354       Выходит из ближайшего цикла или switch — break;
355     Ветка 0
355       Записывает в OutSarW значение OutSarH = 0
355       Выходит из ближайшего цикла или switch — break;
356     Ветка 1
356       Записывает в OutSarW значение OutSarH = 1
356       Выходит из ближайшего цикла или switch — break;
357     Ветка 2
357       Записывает в OutSarW значение 12
357       Записывает в OutSarH значение 11
357       Выходит из ближайшего цикла или switch — break;
358     Ветка 3
358       Записывает в OutSarW значение 10
358       Записывает в OutSarH значение 11
358       Выходит из ближайшего цикла или switch — break;
359     Ветка 4
359       Записывает в OutSarW значение 16
359       Записывает в OutSarH значение 11
359       Выходит из ближайшего цикла или switch — break;
360     Ветка 5
360       Записывает в OutSarW значение 40
360       Записывает в OutSarH значение 33
360       Выходит из ближайшего цикла или switch — break;
361     Ветка 6
361       Записывает в OutSarW значение 24
361       Записывает в OutSarH значение 11
361       Выходит из ближайшего цикла или switch — break;
362     Ветка 7
362       Записывает в OutSarW значение 20
362       Записывает в OutSarH значение 11
362       Выходит из ближайшего цикла или switch — break;
363     Ветка 8
363       Записывает в OutSarW значение 32
363       Записывает в OutSarH значение 11
363       Выходит из ближайшего цикла или switch — break;
364     Ветка 9
364       Записывает в OutSarW значение 80
364       Записывает в OutSarH значение 33
364       Выходит из ближайшего цикла или switch — break;
365     Ветка 10
365       Записывает в OutSarW значение 18
365       Записывает в OutSarH значение 11
365       Выходит из ближайшего цикла или switch — break;
366     Ветка 11
366       Записывает в OutSarW значение 15
366       Записывает в OutSarH значение 11
366       Выходит из ближайшего цикла или switch — break;
367     Ветка 12
367       Записывает в OutSarW значение 64
367       Записывает в OutSarH значение 33
367       Выходит из ближайшего цикла или switch — break;
368     Ветка 13
368       Записывает в OutSarW значение 160
368       Записывает в OutSarH значение 99
368       Выходит из ближайшего цикла или switch — break;
369     Ветка 14
369       Записывает в OutSarW значение 4
369       Записывает в OutSarH значение 3
369       Выходит из ближайшего цикла или switch — break;
370     Ветка 15
370       Записывает в OutSarW значение 3
370       Записывает в OutSarH значение 2
370       Выходит из ближайшего цикла или switch — break;
371     Ветка 16
371       Записывает в OutSarW значение 2
371       Записывает в OutSarH значение 1
371       Выходит из ближайшего цикла или switch — break;
372     Ветка 255
372       Записывает в OutSarW значение sar_width
372       Записывает в OutSarH значение sar_height
372       Выходит из ближайшего цикла или switch — break;
375 Иначе
377   Записывает в OutSarW значение OutSarH = 1
```

<a id="sym-439577"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetTiming

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 380 · function

```
FFractionalValue ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetTiming() const
```

AST · строки 380–397

```
382 Если (vui_parameters_present_flag && timing_info_present_flag)
390   Объявляет — const int32 DeltaTfiDivisor = 2;
391   Если (/*pic_struct_present_flag == 0 &&*/ time_scale && num_units_in_tick)
393     Возвращает FFractionalValue(time_scale, num_units_in_tick * DeltaTfiDivisor)
396 Возвращает FFractionalValue()
```

<a id="sym-439578"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 399 · function

```
FString ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetFormatInfo() const
```

AST · строки 399–402

```
401 Возвращает GetFormatInfo(profile_idc, level_idc, constraint_set0_flag | (constraint_set1_flag <<1) | (constraint_set2_flag << 2) | (constraint_set3_flag << 3) | (constraint_set4_flag << 4) | (constraint_set5_flag << 5))
```

<a id="sym-439579"></a>

## ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 403 · function

```
FString ElectraDecodersUtil::MPEG::H264::FSequenceParameterSet::GetFormatInfo(uint32 InProfileIDC,uint32 InLevelIDC,uint32 InConstraintFlags)
```

AST · строки 403–520

```
405 Объявляет — FString fi;
406 Если (InProfileIDC == 44)
408   Записывает в fi значение TEXT("CAVLC 4:4:4 Intra")
410 Иначе
410   Если (InProfileIDC == 66 && (InConstraintFlags & 2) == 2)
412     Записывает в fi значение TEXT("Constrained Baseline")
414   Иначе
414     Если (InProfileIDC == 66)
416       Записывает в fi значение TEXT("Baseline")
418     Иначе
418       Если (InProfileIDC == 77)
420         Записывает в fi значение TEXT("Main")
422       Иначе
422         Если (InProfileIDC == 83 && (InConstraintFlags & 32) == 32)
424           Записывает в fi значение TEXT("Scalable Constrained Baseline")
426         Иначе
426           Если (InProfileIDC == 83)
428             Записывает в fi значение TEXT("Scalable Baseline")
430           Иначе
430             Если (InProfileIDC == 86 && (InConstraintFlags & 32) == 32)
432               Записывает в fi значение TEXT("Scalable Constrained High")
434             Иначе
434               Если (InProfileIDC == 86 && (InConstraintFlags & 8) == 8)
436                 Записывает в fi значение TEXT("Scalable High Intra")
438               Иначе
438                 Если (InProfileIDC == 86)
440                   Записывает в fi значение TEXT("Scalable High")
442                 Иначе
442                   Если (InProfileIDC == 88)
444                     Записывает в fi значение TEXT("Extended")
446                   Иначе
446                     Если (InProfileIDC == 100 && (InConstraintFlags & 48) == 48)
448                       Записывает в fi значение TEXT("Constrained High")
450                     Иначе
450                       Если (InProfileIDC == 100 && (InConstraintFlags & 16) == 16)
452                         Записывает в fi значение TEXT("Progressive High")
454                       Иначе
454                         Если (InProfileIDC == 100)
456                           Записывает в fi значение TEXT("High")
458                         Иначе
458                           Если (InProfileIDC == 110 && (InConstraintFlags & 8) == 8)
460                             Записывает в fi значение TEXT("High 10 Intra")
462                           Иначе
462                             Если (InProfileIDC == 110)
464                               Записывает в fi значение TEXT("High 10")
466                             Иначе
466                               Если (InProfileIDC == 118)
468                                 Записывает в fi значение TEXT("Multiview High")
470                               Иначе
470                                 Если (InProfileIDC == 122 && (InConstraintFlags & 8) == 8)
472                                   Записывает в fi значение TEXT("High 4:2:2 Intra")
474                                 Иначе
474                                   Если (InProfileIDC == 122)
476                                     Записывает в fi значение TEXT("High 4:2:2")
478                                   Иначе
478                                     Если (InProfileIDC == 128)
480                                       Записывает в fi значение TEXT("Stereo High")
482                                     Иначе
482                                       Если (InProfileIDC == 134)
484                                         Записывает в fi значение TEXT("MFC High")
486                                       Иначе
486                                         Если (InProfileIDC == 135)
488                                           Записывает в fi значение TEXT("MFC Depth High")
490                                         Иначе
490                                           Если (InProfileIDC == 138)
492                                             Записывает в fi значение TEXT("Multiview Depth High")
494                                           Иначе
494                                             Если (InProfileIDC == 139)
496                                               Записывает в fi значение TEXT("Enhanced Multiview Depth High")
498                                             Иначе
498                                               Если (InProfileIDC == 244 && (InConstraintFlags & 8) == 8)
500                                                 Записывает в fi значение TEXT("High 4:4:4 Intra")
502                                               Иначе
502                                                 Если (InProfileIDC == 244)
504                                                   Записывает в fi значение TEXT("High 4:4:4 Predictive")
506                                                 Иначе
508                                                   Записывает в fi значение TEXT("Unkown")
510 Вызывает fi.Append(TEXT(" Profile"))
511 Если (InLevelIDC)
513   Вызывает fi.Append(FString::Printf(TEXT(", level %d.%d"), InLevelIDC/10, InLevelIDC%10))
515 Иначе
517   Вызывает fi.Append(TEXT(" at unknown level"))
519 Возвращает fi
```

<a id="sym-439580"></a>

## ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 524 · function

```
bool ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(FSequenceParameterSet & OutSequenceParameterSet,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

AST · строки 524–533

```
526 Объявляет — TMap<uint32, FSequenceParameterSet> spss;
527 Если (!ParseSequenceParameterSet(spss, InBitstream, InBitstreamLenInBytes))
529   Возвращает false
531 Записывает в OutSequenceParameterSet значение spss.CreateConstIterator().Value()
532 Возвращает true
```

<a id="sym-439581"></a>

## ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 535 · function

```
bool ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet(TMap<uint32,FSequenceParameterSet> & InOutSequenceParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

AST · строки 535–791

```
537 Операция — #define RANGE_CHECK_FAILURE(expr, elem) \ if (!(expr)) \ { \ UE_LOGF(LogElectraDecoders, Error, "Invalid value for %ls in SPS", elem); \ return false; \ }
544 Объявляет — TUniquePtr<FRBSP> RBSP(MakeRBSP(InBitstream, InBitstreamLenInBytes));
545 Объявляет — FBitstreamReaderH264 br(RBSP->Data.GetData(), RBSP->Data.Num());
548 Если ((br.GetBits(8) & 0x1f) != 0x7)
550   Вызывает UE_LOGF(LogElectraDecoders, Error, "Not an SPS NALU!")
551   Возвращает false
553 Если (br.GetRemainingByteLength() < 4)
555   Вызывает UE_LOGF(LogElectraDecoders, Error, "Insufficient bytes in bitstream to be an SPS NALU!")
556   Возвращает false
559 Объявляет — uint32 temp_profile_idc = br.GetBits(8);
560 Объявляет — uint32 temp_constraint_flags = br.GetBits(8);
561 Объявляет — uint32 temp_level_idc = br.GetBits(8);
562 Объявляет — uint32 temp_seq_parameter_set_id = br.ue_v();
563 Вызывает RANGE_CHECK_FAILURE(temp_seq_parameter_set_id <= 31, TEXT("seq_parameter_set_id"))
565 Объявляет — FSequenceParameterSet* spsPtr = InOutSequenceParameterSets.Find(temp_seq_parameter_set_id);
566 Если (!spsPtr)
568   Записывает в spsPtr значение &InOutSequenceParameterSets.Emplace(temp_seq_parameter_set_id)
569   Вызывает check(spsPtr)
571 Иначе
573   Вызывает spsPtr->Reset()
575 Объявляет — FSequenceParameterSet& sps = *spsPtr;
577 Записывает в sps.profile_idc значение temp_profile_idc
578 Записывает в sps.constraint_set0_flag значение (uint8)((temp_constraint_flags >> 7) & 1)
579 Записывает в sps.constraint_set1_flag значение (uint8)((temp_constraint_flags >> 6) & 1)
580 Записывает в sps.constraint_set2_flag значение (uint8)((temp_constraint_flags >> 5) & 1)
581 Записывает в sps.constraint_set3_flag значение (uint8)((temp_constraint_flags >> 4) & 1)
582 Записывает в sps.constraint_set4_flag значение (uint8)((temp_constraint_flags >> 3) & 1)
583 Записывает в sps.constraint_set5_flag значение (uint8)((temp_constraint_flags >> 2) & 1)
584 Записывает в sps.level_idc значение temp_level_idc
585 Записывает в sps.seq_parameter_set_id значение temp_seq_parameter_set_id
586 Записывает в sps.chroma_format_idc значение 1
587 Если (sps.profile_idc == 100 || sps.profile_idc == 110 || sps.profile_idc == 122 || sps.profile_idc == 244 || sps.profile_idc == 44 || sps.profile_idc == 83 || sps.profile_idc == 86 || sps.profile_idc == 118 || sps.profile_idc == 128 || sps.profile_idc == 138 || sps.profile_idc == 139 || sps.profile_idc == 134 || sps.profile_idc == 135)
593   Записывает в sps.chroma_format_idc значение br.ue_v()
594   Вызывает RANGE_CHECK_FAILURE(sps.chroma_format_idc <= 3, TEXT("chroma_format_idc"))
595   Если (sps.chroma_format_idc == 3)
597     Записывает в sps.separate_colour_plane_flag значение br.GetBits(1)
600   Записывает в sps.bit_depth_luma_minus8 значение br.ue_v()
601   Вызывает RANGE_CHECK_FAILURE(sps.bit_depth_luma_minus8 <= 6, TEXT("bit_depth_luma_minus8"))
602   Записывает в sps.bit_depth_chroma_minus8 значение br.ue_v()
603   Вызывает RANGE_CHECK_FAILURE(sps.bit_depth_chroma_minus8 <= 6, TEXT("bit_depth_chroma_minus8"))
604   Записывает в sps.qpprime_y_zero_transform_bypass_flag значение br.GetBits(1)
605   Записывает в sps.seq_scaling_matrix_present_flag значение br.GetBits(1)
606   Если (sps.seq_scaling_matrix_present_flag)
608     Если (!ParseScalingLists(&sps, nullptr, sps.seq_scaling_list_present_flag, sps.ScalingList4x4, sps.ScalingList8x8, br))
610       Вызывает UE_LOGF(LogElectraDecoders, Error, "Failed to parse SPS scaling list!")
611       Возвращает false
616 Записывает в sps.log2_max_frame_num_minus4 значение br.ue_v()
617 Вызывает RANGE_CHECK_FAILURE(sps.log2_max_frame_num_minus4 <= 12, TEXT("log2_max_frame_num_minus4"))
618 Записывает в sps.pic_order_cnt_type значение br.ue_v()
619 Вызывает RANGE_CHECK_FAILURE(sps.pic_order_cnt_type <= 2, TEXT("pic_order_cnt_type"))
620 Если (sps.pic_order_cnt_type == 0)
622   Записывает в sps.log2_max_pic_order_cnt_lsb_minus4 значение br.ue_v()
623   Вызывает RANGE_CHECK_FAILURE(sps.log2_max_pic_order_cnt_lsb_minus4 <= 12, TEXT("log2_max_pic_order_cnt_lsb_minus4"))
625 Иначе
625   Если (sps.pic_order_cnt_type == 1)
627     Записывает в sps.delta_pic_order_always_zero_flag значение br.GetBits(1)
628     Записывает в sps.offset_for_non_ref_pic значение br.se_v()
629     Записывает в sps.offset_for_top_to_bottom_field значение br.se_v()
630     Записывает в sps.num_ref_frames_in_pic_order_cnt_cycle значение br.ue_v()
631     Вызывает RANGE_CHECK_FAILURE(sps.num_ref_frames_in_pic_order_cnt_cycle <= 255, TEXT("num_ref_frames_in_pic_order_cnt_cycle"))
632     Записывает в sps.ExpectedDeltaPerPicOrderCntCycle значение 0
633     Цикл — for (uint32 i=0; i<sps.num_ref_frames_in_pic_order_cnt_cycle; ++i)
635       Записывает в sps.offset_for_ref_frame[i] значение br.se_v()
636       Обновляет sps.ExpectedDeltaPerPicOrderCntCycle операцией += с sps.offset_for_ref_frame[i]
640 Записывает в sps.max_num_ref_frames значение br.ue_v()
641 Записывает в sps.gaps_in_frame_num_value_allowed_flag значение br.GetBits(1)
642 Записывает в sps.pic_width_in_mbs_minus1 значение br.ue_v()
643 Записывает в sps.pic_height_in_map_units_minus1 значение br.ue_v()
644 Записывает в sps.frame_mbs_only_flag значение br.GetBits(1)
645 Если (!sps.frame_mbs_only_flag)
647   Записывает в sps.mb_adaptive_frame_field_flag значение br.GetBits(1)
649 Записывает в sps.direct_8x8_inference_flag значение br.GetBits(1)
651 Записывает в sps.frame_cropping_flag значение br.GetBits(1)
652 Если (sps.frame_cropping_flag)
654   Записывает в sps.frame_crop_left_offset значение br.ue_v()
655   Записывает в sps.frame_crop_right_offset значение br.ue_v()
656   Записывает в sps.frame_crop_top_offset значение br.ue_v()
657   Записывает в sps.frame_crop_bottom_offset значение br.ue_v()
659 Объявляет — uint32 MaxDpbFrames = sps.GetMaxDPBSize();
662 Объявляет — bool bIsExt = (sps.profile_idc == 44 || sps.profile_idc == 86 || sps.profile_idc == 100 || sps.profile_idc == 110 || sps.profile_idc == 122 || sps.profile_idc == 244) && sps.constraint_set3_flag!=0;
663 Записывает в sps.max_num_reorder_frames значение sps.max_dec_frame_buffering = bIsExt ? 0 : MaxDpbFrames
664 Записывает в sps.vui_parameters_present_flag значение br.GetBits(1)
665 Если (sps.vui_parameters_present_flag)
667   Записывает в sps.aspect_ratio_info_present_flag значение br.GetBits(1)
668   Если (sps.aspect_ratio_info_present_flag)
670     Записывает в sps.aspect_ratio_idc значение br.GetBits(8)
671     Вызывает RANGE_CHECK_FAILURE(sps.aspect_ratio_idc <= 16 || sps.aspect_ratio_idc == 255, TEXT("aspect_ratio_idc"))
672     Если (sps.aspect_ratio_idc == 255)
674       Записывает в sps.sar_width значение br.GetBits(16)
675       Записывает в sps.sar_height значение br.GetBits(16)
679   Записывает в sps.overscan_info_present_flag значение br.GetBits(1)
680   Если (sps.overscan_info_present_flag)
682     Записывает в sps.overscan_appropriate_flag значение br.GetBits(1)
685   Записывает в sps.video_signal_type_present_flag значение br.GetBits(1)
686   Если (sps.video_signal_type_present_flag)
688     Записывает в sps.video_format значение br.GetBits(3)
689     Вызывает RANGE_CHECK_FAILURE(sps.video_format <= 5, TEXT("video_format"))
690     Записывает в sps.video_full_range_flag значение br.GetBits(1)
692     Записывает в sps.colour_description_present_flag значение br.GetBits(1)
693     Если (sps.colour_description_present_flag)
695       Записывает в sps.colour_primaries значение br.GetBits(8)
696       Вызывает RANGE_CHECK_FAILURE(sps.colour_primaries <= 12 || sps.colour_primaries == 22, TEXT("colour_primaries"))
697       Записывает в sps.transfer_characteristics значение br.GetBits(8)
698       Вызывает RANGE_CHECK_FAILURE(sps.transfer_characteristics <= 18 && sps.transfer_characteristics != 3, TEXT("transfer_characteristics"))
699       Записывает в sps.matrix_coefficients значение br.GetBits(8)
700       Вызывает RANGE_CHECK_FAILURE(sps.matrix_coefficients <= 14 && sps.matrix_coefficients != 3, TEXT("matrix_coefficients"))
704   Записывает в sps.chroma_loc_info_present_flag значение br.GetBits(1)
705   Если (sps.chroma_loc_info_present_flag)
707     Записывает в sps.chroma_sample_loc_type_top_field значение br.ue_v()
708     Вызывает RANGE_CHECK_FAILURE(sps.chroma_sample_loc_type_top_field <= 5, TEXT("chroma_sample_loc_type_top_field"))
709     Записывает в sps.chroma_sample_loc_type_bottom_field значение br.ue_v()
710     Вызывает RANGE_CHECK_FAILURE(sps.chroma_sample_loc_type_bottom_field <= 5, TEXT("chroma_sample_loc_type_bottom_field"))
713   Записывает в sps.timing_info_present_flag значение br.GetBits(1)
714   Если (sps.timing_info_present_flag)
716     Записывает в sps.num_units_in_tick значение br.GetBits(32)
717     Вызывает RANGE_CHECK_FAILURE(sps.num_units_in_tick != 0, TEXT("num_units_in_tick"))
718     Записывает в sps.time_scale значение br.GetBits(32)
719     Вызывает RANGE_CHECK_FAILURE(sps.time_scale != 0, TEXT("time_scale"))
720     Записывает в sps.fixed_frame_rate_flag значение br.GetBits(1)
723   Объявляет — auto hrd_parameters = [&br](FSequenceParameterSet::FHRDParameters& hrd) -> bool { hrd.cpb_cnt_minus1 = br.ue_v(); RANGE_CHECK_FAILURE(hrd.cpb_cnt_minus1 <= 31, TEXT("cpb_cnt_minus1")); hrd.bit_rate_scale = br.GetBits(4); hrd.cpb_size_scale = br.GetBits(4); for(uint32 SchedSelIdx=0; SchedSelIdx<=hrd.cpb_cnt_minus1; ++SchedSelIdx) { hrd.bit_rate_value_minus1[SchedSelIdx] = br.ue_v(); hrd.cpb_size_value_minus1[SchedSelIdx] = br.ue_v(); hrd.cbr_flag[SchedSelIdx] = br.GetBits(1); } hrd.initial_cpb_removal_delay_length_minus1 = br.GetBits(5); hrd.cpb_removal_delay_length_minus1 = br.GetBits(5); hrd.dpb_output_delay_length_minus1 = br.GetBits(5); hrd.time_offset_length = br.GetBits(5); return true; };
743   Записывает в sps.nal_hrd_parameters_present_flag значение br.GetBits(1)
744   Если (sps.nal_hrd_parameters_present_flag)
746     Если (!hrd_parameters(sps.nal_hrd_parameters))
748       Возвращает false
752   Записывает в sps.vcl_hrd_parameters_present_flag значение br.GetBits(1)
753   Если (sps.vcl_hrd_parameters_present_flag)
755     Если (!hrd_parameters(sps.vcl_hrd_parameters))
757       Возвращает false
761   Если (sps.nal_hrd_parameters_present_flag || sps.vcl_hrd_parameters_present_flag)
763     Записывает в sps.low_delay_hrd_flag значение br.GetBits(1)
766   Записывает в sps.pic_struct_present_flag значение br.GetBits(1)
767   Записывает в sps.bitstream_restriction_flag значение br.GetBits(1)
768   Если (sps.bitstream_restriction_flag)
770     Записывает в sps.motion_vectors_over_pic_boundaries_flag значение br.GetBits(1)
771     Записывает в sps.max_bytes_per_pic_denom значение br.ue_v()
772     Вызывает RANGE_CHECK_FAILURE(sps.max_bytes_per_pic_denom <= 16, TEXT("max_bytes_per_pic_denom"))
773     Записывает в sps.max_bits_per_mb_denom значение br.ue_v()
774     Вызывает RANGE_CHECK_FAILURE(sps.max_bits_per_mb_denom <= 16, TEXT("max_bits_per_mb_denom"))
775     Записывает в sps.log2_max_mv_length_horizontal значение br.ue_v()
779     Записывает в sps.log2_max_mv_length_vertical значение br.ue_v()
781     Записывает в sps.max_num_reorder_frames значение br.ue_v()
782     Записывает в sps.max_dec_frame_buffering значение br.ue_v()
783     Вызывает RANGE_CHECK_FAILURE(sps.max_dec_frame_buffering <= sps.max_num_ref_frames, TEXT("max_dec_frame_buffering"))
784     Вызывает RANGE_CHECK_FAILURE(sps.max_num_reorder_frames <= sps.max_dec_frame_buffering, TEXT("max_num_reorder_frames"))
787 Вызывает RBSP->TrimToBitstream(br)
788 Записывает в sps.ProcessedBitstream значение MoveTemp(RBSP->Data)
789 Возвращает true
790 Операция — #undef RANGE_CHECK_FAILURE
```

<a id="sym-439582"></a>

## ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet::__anon282105440102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 724 · function

```
bool ElectraDecodersUtil::MPEG::H264::ParseSequenceParameterSet::__anon282105440102(FSequenceParameterSet::FHRDParameters& hrd)
```

Лямбда AST · строки 724–741

```
723 Захват лямбды — [&br]
725 Записывает в hrd.cpb_cnt_minus1 значение br.ue_v()
726 Вызывает RANGE_CHECK_FAILURE(hrd.cpb_cnt_minus1 <= 31, TEXT("cpb_cnt_minus1"))
727 Записывает в hrd.bit_rate_scale значение br.GetBits(4)
728 Записывает в hrd.cpb_size_scale значение br.GetBits(4)
729 Цикл — for(uint32 SchedSelIdx=0; SchedSelIdx<=hrd.cpb_cnt_minus1; ++SchedSelIdx)
731   Записывает в hrd.bit_rate_value_minus1[SchedSelIdx] значение br.ue_v()
732   Записывает в hrd.cpb_size_value_minus1[SchedSelIdx] значение br.ue_v()
733   Записывает в hrd.cbr_flag[SchedSelIdx] значение br.GetBits(1)
736 Записывает в hrd.initial_cpb_removal_delay_length_minus1 значение br.GetBits(5)
737 Записывает в hrd.cpb_removal_delay_length_minus1 значение br.GetBits(5)
738 Записывает в hrd.dpb_output_delay_length_minus1 значение br.GetBits(5)
739 Записывает в hrd.time_offset_length значение br.GetBits(5)
740 Возвращает true
```

<a id="sym-439583"></a>

## ElectraDecodersUtil::MPEG::H264::ParsePictureParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 795 · function

```
bool ElectraDecodersUtil::MPEG::H264::ParsePictureParameterSet(TMap<uint32,FPictureParameterSet> & InOutPictureParameterSets,const TMap<uint32,FSequenceParameterSet> & InSequenceParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

AST · строки 795–922

```
797 Операция — #define RANGE_CHECK_FAILURE(expr, elem) \ if (!(expr)) \ { \ UE_LOGF(LogElectraDecoders, Error, "Invalid value for %ls in PPS", elem); \ return false; \ }
804 Объявляет — TUniquePtr<FRBSP> RBSP(MakeRBSP(InBitstream, InBitstreamLenInBytes));
805 Объявляет — FBitstreamReaderH264 br(RBSP->Data.GetData(), RBSP->Data.Num());
808 Если ((br.GetBits(8) & 0x1f) != 0x8)
810   Вызывает UE_LOGF(LogElectraDecoders, Error, "Not a PPS NALU!")
811   Возвращает false
813 Если (br.GetRemainingByteLength() < 3)
815   Вызывает UE_LOGF(LogElectraDecoders, Error, "Insufficient bytes in bitstream to be a PPS NALU!")
816   Возвращает false
819 Объявляет — uint32 temp_pic_parameter_set_id = br.ue_v();
820 Вызывает RANGE_CHECK_FAILURE(temp_pic_parameter_set_id <= 255, TEXT("pic_parameter_set_id"))
822 Объявляет — FPictureParameterSet* ppsPtr = InOutPictureParameterSets.Find(temp_pic_parameter_set_id);
823 Если (!ppsPtr)
825   Записывает в ppsPtr значение &InOutPictureParameterSets.Emplace(temp_pic_parameter_set_id)
826   Вызывает check(ppsPtr)
828 Иначе
830   Вызывает ppsPtr->Reset()
832 Объявляет — FPictureParameterSet& pps = *ppsPtr;
834 Записывает в pps.pic_parameter_set_id значение temp_pic_parameter_set_id
835 Записывает в pps.seq_parameter_set_id значение br.ue_v()
836 Вызывает RANGE_CHECK_FAILURE(pps.seq_parameter_set_id <= 31, TEXT("seq_parameter_set_id"))
838 Объявляет — const FSequenceParameterSet* spsPtr = InSequenceParameterSets.Find(pps.seq_parameter_set_id);
839 Если (!spsPtr)
841   Вызывает UE_LOGF(LogElectraDecoders, Error, "SPS %u referenced by PPS has not been encountered yet.", pps.seq_parameter_set_id)
842   Возвращает false
844 Объявляет — const FSequenceParameterSet& sps = *spsPtr;
846 Записывает в pps.entropy_coding_mode_flag значение br.GetBits(1)
847 Записывает в pps.bottom_field_pic_order_in_frame_present_flag значение br.GetBits(1)
848 Записывает в pps.num_slice_groups_minus1 значение br.ue_v()
849 Вызывает RANGE_CHECK_FAILURE(pps.num_slice_groups_minus1 <= 7, TEXT("num_slice_groups_minus1"))
850 Если (pps.num_slice_groups_minus1 > 0)
852   Записывает в pps.slice_group_map_type значение br.ue_v()
853   Вызывает RANGE_CHECK_FAILURE(pps.slice_group_map_type <= 6, TEXT("slice_group_map_type"))
854   Если (pps.slice_group_map_type == 0)
856     Цикл — for(uint32 iGroup=0; iGroup<=pps.num_slice_groups_minus1; ++iGroup)
858       Записывает в pps.run_length_minus1[iGroup] значение br.ue_v()
861   Иначе
861     Если (pps.slice_group_map_type == 2)
863       Цикл — for(uint32 iGroup=0; iGroup<=pps.num_slice_groups_minus1; ++iGroup)
865         Записывает в pps.top_left[iGroup] значение br.ue_v()
866         Записывает в pps.bottom_right[iGroup] значение br.ue_v()
869     Иначе
869       Если (pps.slice_group_map_type == 3 || pps.slice_group_map_type == 4 || pps.slice_group_map_type == 5)
871         Записывает в pps.slice_group_change_direction_flag значение br.GetBits(1)
872         Записывает в pps.slice_group_change_rate_minus1 значение br.ue_v()
874       Иначе
874         Если (pps.slice_group_map_type == 6)
876           Записывает в pps.pic_size_in_map_units_minus1 значение br.ue_v()
877           Объявляет — const uint32 NumBits = FMath::CeilLogTwo(pps.num_slice_groups_minus1 + 1);
878           Вызывает check(NumBits < 4)
879           Вызывает pps.slice_group_id.AddUninitialized(pps.pic_size_in_map_units_minus1 + 1)
880           Цикл — for(uint32 i=0; i<=pps.pic_size_in_map_units_minus1; ++i)
882             Записывает в pps.slice_group_id[i] значение (uint8)br.GetBits(NumBits)
883             Вызывает check(pps.slice_group_id[i] <= pps.num_slice_groups_minus1)
888 Записывает в pps.num_ref_idx_l0_default_active_minus1 значение br.ue_v()
889 Вызывает RANGE_CHECK_FAILURE(pps.num_ref_idx_l0_default_active_minus1 <= 31, TEXT("num_ref_idx_l0_default_active_minus1"))
890 Записывает в pps.num_ref_idx_l1_default_active_minus1 значение br.ue_v()
891 Вызывает RANGE_CHECK_FAILURE(pps.num_ref_idx_l1_default_active_minus1 <= 31, TEXT("num_ref_idx_l1_default_active_minus1"))
892 Записывает в pps.weighted_pred_flag значение br.GetBits(1)
893 Записывает в pps.weighted_bipred_idc значение br.GetBits(2)
894 Вызывает RANGE_CHECK_FAILURE(pps.weighted_bipred_idc <= 2, TEXT("weighted_bipred_idc"))
895 Записывает в pps.pic_init_qp_minus26 значение br.se_v()
896 Записывает в pps.pic_init_qs_minus26 значение br.se_v()
897 Вызывает RANGE_CHECK_FAILURE(pps.pic_init_qs_minus26 >= -26 && pps.pic_init_qs_minus26 <= 25, TEXT("pic_init_qs_minus26"))
898 Записывает в pps.chroma_qp_index_offset значение br.se_v()
899 Вызывает RANGE_CHECK_FAILURE(pps.chroma_qp_index_offset >= -12 && pps.chroma_qp_index_offset <= 12, TEXT("chroma_qp_index_offset"))
900 Записывает в pps.second_chroma_qp_index_offset значение pps.chroma_qp_index_offset
901 Записывает в pps.deblocking_filter_control_present_flag значение br.GetBits(1)
902 Записывает в pps.constrained_intra_pred_flag значение br.GetBits(1)
903 Записывает в pps.redundant_pic_cnt_present_flag значение br.GetBits(1)
905 Если (br.more_rbsp_data())
907   Записывает в pps.transform_8x8_mode_flag значение br.GetBits(1)
908   Записывает в pps.pic_scaling_matrix_present_flag значение br.GetBits(1)
909   Если (pps.pic_scaling_matrix_present_flag)
911     Если (!ParseScalingLists(&sps, &pps, pps.pic_scaling_list_present_flag, pps.ScalingList4x4, pps.ScalingList8x8, br))
913       Вызывает UE_LOGF(LogElectraDecoders, Error, "Failed to parse PPS scaling list!")
914       Возвращает false
917   Записывает в pps.second_chroma_qp_index_offset значение br.se_v()
918   Вызывает RANGE_CHECK_FAILURE(pps.second_chroma_qp_index_offset >= -12 && pps.second_chroma_qp_index_offset <= 12, TEXT("second_chroma_qp_index_offset"))
920 Возвращает true
921 Операция — #undef RANGE_CHECK_FAILURE
```

<a id="sym-439584"></a>

## ElectraDecodersUtil::MPEG::H264::ParseSliceHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 925 · function

```
bool ElectraDecodersUtil::MPEG::H264::ParseSliceHeader(TUniquePtr<FRBSP> & OutRBSP,FBitstreamReaderH264 & OutRBSPReader,FSliceHeader & OutSlice,const TMap<uint32,FSequenceParameterSet> & InSequenceParameterSets,const TMap<uint32,FPictureParameterSet> & InPictureParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

AST · строки 925–1269

```
927 Операция — #define RANGE_CHECK_FAILURE(expr, elem) \ if (!(expr)) \ { \ UE_LOGF(LogElectraDecoders, Error, "Invalid value for %ls in slice header", elem); \ return false; \ }
934 Записывает в OutRBSP значение MakeRBSP(InBitstream, InBitstreamLenInBytes)
935 Вызывает OutRBSPReader.SetData(OutRBSP->Data.GetData(), OutRBSP->Data.Num())
936 Объявляет — FBitstreamReaderH264& br(OutRBSPReader);
939 Объявляет — uint32 nut = br.GetBits(8);
940 Объявляет — uint32 NaluRefIdc = (nut >> 5) & 3;
941 Объявляет — uint32 NaluSliceType = nut & 0x1f;
942 Если (!((NaluSliceType >= 1 && NaluSliceType <= 5) || (NaluSliceType == 20 || NaluSliceType == 21)))
944   Вызывает UE_LOGF(LogElectraDecoders, Error, "Not a supported slice type (%d)!", NaluSliceType)
945   Возвращает false
948 Записывает в OutSlice.first_mb_in_slice значение br.ue_v()
949 Записывает в OutSlice.slice_type значение br.ue_v()
950 Вызывает RANGE_CHECK_FAILURE(OutSlice.slice_type <= 9, TEXT("slice_type"))
951 Записывает в OutSlice.pic_parameter_set_id значение br.ue_v()
952 Вызывает RANGE_CHECK_FAILURE(OutSlice.pic_parameter_set_id <= 255, TEXT("pic_parameter_set_id"))
954 Объявляет — const FPictureParameterSet* ppsPtr = InPictureParameterSets.Find(OutSlice.pic_parameter_set_id);
955 Если (!ppsPtr)
957   Вызывает UE_LOGF(LogElectraDecoders, Error, "Reference picture parameter set not found!")
958   Возвращает false
960 Объявляет — const FPictureParameterSet& pps = *ppsPtr;
962 Объявляет — const FSequenceParameterSet* spsPtr = InSequenceParameterSets.Find(pps.seq_parameter_set_id);
963 Если (!spsPtr)
965   Вызывает UE_LOGF(LogElectraDecoders, Error, "Reference sequence parameter set not found!")
966   Возвращает false
968 Объявляет — const FSequenceParameterSet& sps = *spsPtr;
970 Если (sps.separate_colour_plane_flag)
972   Записывает в OutSlice.colour_plane_id значение br.GetBits(2)
973   Вызывает RANGE_CHECK_FAILURE(OutSlice.colour_plane_id <= 2, TEXT("colour_plane_id"))
976 Записывает в OutSlice.frame_num значение br.GetBits(sps.log2_max_frame_num_minus4 + 4)
978 Если (!sps.frame_mbs_only_flag)
980   Записывает в OutSlice.field_pic_flag значение br.GetBits(1)
981   Если (OutSlice.field_pic_flag)
983     Записывает в OutSlice.bottom_field_flag значение br.GetBits(1)
987 Объявляет — bool IdrPicFlag = NaluSliceType == 5;
988 Если (IdrPicFlag)
990   Записывает в OutSlice.idr_pic_id значение br.ue_v()
991   Вызывает RANGE_CHECK_FAILURE(OutSlice.idr_pic_id <= 65535, TEXT("idr_pic_id"))
994 Если (sps.pic_order_cnt_type == 0)
996   Записывает в OutSlice.pic_order_cnt_lsb значение br.GetBits(sps.log2_max_pic_order_cnt_lsb_minus4 + 4)
997   Если (pps.bottom_field_pic_order_in_frame_present_flag && !OutSlice.field_pic_flag)
999     Записывает в OutSlice.delta_pic_order_cnt_bottom значение br.se_v()
1002 Если (sps.pic_order_cnt_type == 1 && !sps.delta_pic_order_always_zero_flag)
1004   Записывает в OutSlice.delta_pic_order_cnt[0] значение br.se_v()
1005   Если (pps.bottom_field_pic_order_in_frame_present_flag && !OutSlice.field_pic_flag)
1007     Записывает в OutSlice.delta_pic_order_cnt[1] значение br.se_v()
1011 Если (pps.redundant_pic_cnt_present_flag)
1013   Записывает в OutSlice.redundant_pic_cnt значение br.ue_v()
1014   Вызывает RANGE_CHECK_FAILURE(OutSlice.redundant_pic_cnt <= 127, TEXT("redundant_pic_cnt"))
1017 Объявляет — const bool bIsP = OutSlice.slice_type == 0 || OutSlice.slice_type == 5;
1018 Объявляет — const bool bIsB = OutSlice.slice_type == 1 || OutSlice.slice_type == 6;
1019 Объявляет — const bool bIsI = OutSlice.slice_type == 2 || OutSlice.slice_type == 7;
1020 Объявляет — const bool bIsSP = OutSlice.slice_type == 3 || OutSlice.slice_type == 8;
1021 Объявляет — const bool bIsSI = OutSlice.slice_type == 4 || OutSlice.slice_type == 9;
1023 Если (bIsB)
1025   Записывает в OutSlice.direct_spatial_mv_pred_flag значение br.GetBits(1)
1028 Записывает в OutSlice.num_ref_idx_l0_active_minus1 значение pps.num_ref_idx_l0_default_active_minus1
1029 Записывает в OutSlice.num_ref_idx_l1_active_minus1 значение pps.num_ref_idx_l1_default_active_minus1
1030 Если (bIsP || bIsSP || bIsB)
1032   Записывает в OutSlice.num_ref_idx_active_override_flag значение br.GetBits(1)
1033   Если (OutSlice.num_ref_idx_active_override_flag)
1035     Записывает в OutSlice.num_ref_idx_l0_active_minus1 значение br.ue_v()
1036     Вызывает RANGE_CHECK_FAILURE((OutSlice.field_pic_flag == 1) || (OutSlice.field_pic_flag == 0 && OutSlice.num_ref_idx_l0_active_minus1 <= 15), TEXT("num_ref_idx_l0_active_minus1"))
1037     Если (bIsB)
1039       Записывает в OutSlice.num_ref_idx_l1_active_minus1 значение br.ue_v()
1040       Вызывает RANGE_CHECK_FAILURE((OutSlice.field_pic_flag == 1) || (OutSlice.field_pic_flag == 0 && OutSlice.num_ref_idx_l1_active_minus1 <= 15), TEXT("num_ref_idx_l1_active_minus1"))
1046 Если (NaluSliceType == 20 || NaluSliceType == 21)
1048   Вызывает UE_LOGF(LogElectraDecoders, Error, "MVC slice extensions are not supported!")
1049   Возвращает false
1051 Иначе
1054   Если (OutSlice.slice_type % 5 != 2 && OutSlice.slice_type % 5 != 4)
1056     Записывает в OutSlice.ref_pic_list_modification_flag_l0 значение br.GetBits(1)
1057     Если (OutSlice.ref_pic_list_modification_flag_l0)
1059       Цикл с условием — while(1)
1061         Объявляет — uint32 modification_of_pic_nums_idc = br.ue_v();
1062         Если (modification_of_pic_nums_idc == 3)
1064           Выходит из ближайшего цикла или switch — break;
1066         Объявляет — FSliceHeader::FRefPicModification& refpic = OutSlice.RefPicListModifications[0].Emplace_GetRef();
1067         Записывает в refpic.modification_of_pic_nums_idc значение modification_of_pic_nums_idc
1068         Если (refpic.modification_of_pic_nums_idc == 0 || refpic.modification_of_pic_nums_idc == 1)
1070           Записывает в refpic.abs_diff_pic_num_minus1 значение br.ue_v()
1072         Иначе
1072           Если (refpic.modification_of_pic_nums_idc == 2)
1074             Записывает в refpic.long_term_pic_num значение br.ue_v()
1076           Иначе
1078             Вызывает UE_LOGF(LogElectraDecoders, Error, "Invalid modification_of_pic_nums_idc!")
1079             Возвращает false
1085   Если (OutSlice.slice_type % 5 == 1)
1087     Записывает в OutSlice.ref_pic_list_modification_flag_l1 значение br.GetBits(1)
1088     Если (OutSlice.ref_pic_list_modification_flag_l1)
1090       Цикл с условием — while(1)
1092         Объявляет — uint32 modification_of_pic_nums_idc = br.ue_v();
1093         Если (modification_of_pic_nums_idc == 3)
1095           Выходит из ближайшего цикла или switch — break;
1097         Объявляет — FSliceHeader::FRefPicModification& refpic = OutSlice.RefPicListModifications[1].Emplace_GetRef();
1098         Записывает в refpic.modification_of_pic_nums_idc значение modification_of_pic_nums_idc
1099         Если (refpic.modification_of_pic_nums_idc == 0 || refpic.modification_of_pic_nums_idc == 1)
1101           Записывает в refpic.abs_diff_pic_num_minus1 значение br.ue_v()
1103         Иначе
1103           Если (refpic.modification_of_pic_nums_idc == 2)
1105             Записывает в refpic.long_term_pic_num значение br.ue_v()
1107           Иначе
1109             Вызывает UE_LOGF(LogElectraDecoders, Error, "Invalid modification_of_pic_nums_idc!")
1110             Возвращает false
1117 Если ((pps.weighted_pred_flag && (bIsP || bIsSP)) || (pps.weighted_bipred_idc == 1 && bIsB))
1120   Записывает в OutSlice.luma_log2_weight_denom значение br.ue_v()
1121   Вызывает RANGE_CHECK_FAILURE(OutSlice.luma_log2_weight_denom <= 7, TEXT("luma_log2_weight_denom"))
1122   Объявляет — int32 ChromaArrayType = sps.separate_colour_plane_flag == 0 ? (int32)sps.chroma_format_idc : 0;
1123   Если (ChromaArrayType != 0)
1125     Записывает в OutSlice.chroma_log2_weight_denom значение br.ue_v()
1126     Вызывает RANGE_CHECK_FAILURE(OutSlice.chroma_log2_weight_denom <= 7, TEXT("chroma_log2_weight_denom"))
1128   Объявляет — int32 LumaDefault = 1 << OutSlice.luma_log2_weight_denom;
1129   Объявляет — int32 ChromaDefault = 1 << OutSlice.chroma_log2_weight_denom;
1130   Цикл — for(int32 list=0; list<2; ++list)
1132     Объявляет — FSliceHeader::PredWeightTable_t& PredWeightTable = list == 0 ? OutSlice.PredWeightTable0 : OutSlice.PredWeightTable1;
1133     Объявляет — int32 iMax = (list == 0 ? OutSlice.num_ref_idx_l0_active_minus1 : OutSlice.num_ref_idx_l1_active_minus1) + 1;
1134     Вызывает PredWeightTable.luma_weight_l.AddDefaulted(iMax)
1135     Вызывает PredWeightTable.luma_offset_l.AddDefaulted(iMax)
1136     Вызывает PredWeightTable.chroma_weight_l[0].AddDefaulted(iMax)
1137     Вызывает PredWeightTable.chroma_offset_l[0].AddDefaulted(iMax)
1138     Вызывает PredWeightTable.chroma_weight_l[1].AddDefaulted(iMax)
1139     Вызывает PredWeightTable.chroma_offset_l[1].AddDefaulted(iMax)
1140     Объявляет — uint32 luma_weight_l_flag;
1141     Объявляет — uint32 chroma_weight_l_flag;
1142     Цикл — for(int32 i=0; i<iMax; ++i)
1144       Записывает в luma_weight_l_flag значение br.GetBits(1)
1145       Если (luma_weight_l_flag)
1147         Записывает в PredWeightTable.luma_weight_l[i] значение br.se_v()
1148         Вызывает RANGE_CHECK_FAILURE(PredWeightTable.luma_weight_l[i] >= -128 && PredWeightTable.luma_weight_l[i] <= 127, TEXT("luma_weight_l[i]"))
1149         Записывает в PredWeightTable.luma_offset_l[i] значение br.se_v()
1150         Вызывает RANGE_CHECK_FAILURE(PredWeightTable.luma_offset_l[i] >= -128 && PredWeightTable.luma_offset_l[i] <= 127, TEXT("luma_offset_l[i]"))
1152       Иначе
1154         Записывает в PredWeightTable.luma_weight_l[i] значение LumaDefault
1155         Записывает в PredWeightTable.luma_offset_l[i] значение 0
1157       Если (ChromaArrayType != 0)
1159         Записывает в chroma_weight_l_flag значение br.GetBits(1)
1160         Если (chroma_weight_l_flag)
1162           Цикл — for(int32 j=0; j<2; ++j)
1164             Записывает в PredWeightTable.chroma_weight_l[j][i] значение br.se_v()
1165             Вызывает RANGE_CHECK_FAILURE(PredWeightTable.chroma_weight_l[j][i] >= -128 && PredWeightTable.chroma_weight_l[j][i] <= 127, TEXT("chroma_weight_l[j][i]"))
1166             Записывает в PredWeightTable.chroma_offset_l[j][i] значение br.se_v()
1167             Вызывает RANGE_CHECK_FAILURE(PredWeightTable.chroma_offset_l[j][i] >= -128 && PredWeightTable.chroma_offset_l[j][i] <= 127, TEXT("chroma_offset_l[j][i]"))
1170         Иначе
1172           Записывает в PredWeightTable.chroma_weight_l[0][i] значение PredWeightTable.chroma_weight_l[1][i] = ChromaDefault
1174           Записывает в PredWeightTable.chroma_offset_l[0][i] значение PredWeightTable.chroma_offset_l[1][i] = 0
1180     Если (!(OutSlice.slice_type % 5 == 1))
1182       Выходит из ближайшего цикла или switch — break;
1187 Если (NaluRefIdc != 0)
1190   Если (IdrPicFlag)
1192     Записывает в OutSlice.no_output_of_prior_pic_flag значение br.GetBits(1)
1193     Записывает в OutSlice.long_term_reference_flag значение br.GetBits(1)
1195   Иначе
1197     Записывает в OutSlice.adaptive_ref_pic_marking_mode_flag значение br.GetBits(1)
1198     Цикл — for(;OutSlice.adaptive_ref_pic_marking_mode_flag;)
1200       Объявляет — FSliceHeader::MemoryManagementControl_t& mmco = OutSlice.MemoryManagementControl.Emplace_GetRef();
1201       Записывает в mmco.memory_management_control_operation значение br.ue_v()
1202       Если (mmco.memory_management_control_operation == 1 || mmco.memory_management_control_operation == 3)
1204         Записывает в mmco.difference_of_pic_nums_minus1 значение br.ue_v()
1206       Если (mmco.memory_management_control_operation == 2)
1208         Записывает в mmco.long_term_pic_num значение br.ue_v()
1210       Если (mmco.memory_management_control_operation == 3 || mmco.memory_management_control_operation == 6)
1212         Записывает в mmco.long_term_frame_idx значение br.ue_v()
1214       Если (mmco.memory_management_control_operation == 4)
1216         Записывает в mmco.max_long_term_frame_idx_plus1 значение br.ue_v()
1218       Если (mmco.memory_management_control_operation == 0)
1220         Выходит из ближайшего цикла или switch — break;
1222       Если (mmco.memory_management_control_operation > 6)
1224         Вызывает UE_LOGF(LogElectraDecoders, Error, "Found invalid slice mmc operation %u", mmco.memory_management_control_operation)
1225         Возвращает false
1231 Если (pps.entropy_coding_mode_flag && !bIsI && !bIsSI)
1233   Записывает в OutSlice.cabac_init_idc значение br.ue_v()
1234   Вызывает RANGE_CHECK_FAILURE(OutSlice.cabac_init_idc <= 2, TEXT("cabac_init_idc"))
1237 Записывает в OutSlice.slice_qp_delta значение br.se_v()
1239 Если (bIsSP || bIsSI)
1241   Если (bIsSP)
1243     Записывает в OutSlice.sp_for_switch_flag значение br.GetBits(1)
1245   Записывает в OutSlice.slice_qs_delta значение br.se_v()
1248 Если (pps.deblocking_filter_control_present_flag)
1250   Записывает в OutSlice.disable_deblocking_filter_idc значение br.ue_v()
1251   Вызывает RANGE_CHECK_FAILURE(OutSlice.disable_deblocking_filter_idc <= 2, TEXT("disable_deblocking_filter_idc"))
1252   Если (OutSlice.disable_deblocking_filter_idc != 1)
1254     Записывает в OutSlice.slice_alpha_c0_offset_div2 значение br.se_v()
1255     Вызывает RANGE_CHECK_FAILURE(OutSlice.slice_alpha_c0_offset_div2 >= -6 && OutSlice.slice_alpha_c0_offset_div2 <= 6, TEXT("slice_alpha_c0_offset_div2"))
1256     Записывает в OutSlice.slice_beta_offset_div2 значение br.se_v()
1257     Вызывает RANGE_CHECK_FAILURE(OutSlice.slice_beta_offset_div2 >= -6 && OutSlice.slice_beta_offset_div2 <= 6, TEXT("slice_beta_offset_div2"))
1261 Если (pps.num_slice_groups_minus1 > 0 && pps.slice_group_map_type >= 3 && pps.slice_group_map_type <= 5)
1264   Объявляет — const uint32 NumBits = FMath::CeilLogTwo((pps.pic_size_in_map_units_minus1 + 1) / ( pps.slice_group_change_rate_minus1 + 2) );
1265   Записывает в OutSlice.slice_group_change_cycle значение br.GetBits(NumBits)
1267 Возвращает true
1268 Операция — #undef RANGE_CHECK_FAILURE
```

<a id="sym-439585"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UpdateRefLists

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1275 · function

```
void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UpdateRefLists()
```

AST · строки 1275–1287

```
1277 Вызывает ShortTermRefs.Empty()
1278 Вызывает LongTermRefs.Empty()
1279 Цикл — for(int32 i=0; i<FrameDPBInfos.Num(); ++i)
1281   Записывает в FrameDPBInfos[i]->DPBIndex значение i
1282   Если (FrameDPBInfos[i]->bIsUsedForReference)
1284     Вызывает (FrameDPBInfos[i]->bIsLongTermReference ? LongTermRefs : ShortTermRefs).Emplace(FrameDPBInfos[i])
```

<a id="sym-439586"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetSmallestPOC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1288 · function

```
FSlicePOCVars::FSmallestPOC ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetSmallestPOC()
```

AST · строки 1288–1300

```
1290 Объявляет — FSmallestPOC sp;
1291 Цикл — for(int32 i=0; i<FrameDPBInfos.Num(); ++i)
1293   Если (FrameDPBInfos[i]->FramePOC < sp.POC && !FrameDPBInfos[i]->bHasBeenOutput)
1295     Записывает в sp.POC значение FrameDPBInfos[i]->FramePOC
1296     Записывает в sp.Pos значение i
1299 Возвращает sp
```

<a id="sym-439587"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::BeginFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1302 · function

```
bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::BeginFrame(uint8 InNalUnitType,uint8 InNalRefIdc,const FSliceHeader & InSliceHeader,const FSequenceParameterSet & InSequenceParameterSet,const FPictureParameterSet & InPictureParameterSet)
```

AST · строки 1302–1349

```
1304 Вызывает check(InPictureParameterSet.pic_parameter_set_id == InSliceHeader.pic_parameter_set_id)
1305 Если (InPictureParameterSet.pic_parameter_set_id != InSliceHeader.pic_parameter_set_id)
1307   Возвращает SetLastError(FString::Printf(TEXT("Non matching PPS passed for slice.")))
1309 Вызывает check(InSequenceParameterSet.seq_parameter_set_id == InPictureParameterSet.seq_parameter_set_id)
1310 Если (InSequenceParameterSet.seq_parameter_set_id != InPictureParameterSet.seq_parameter_set_id)
1312   Возвращает SetLastError(FString::Printf(TEXT("Non matching SPS passed for slice PPS.")))
1315 Объявляет — bool bIsIDR = InNalUnitType == 5;
1316 Если (bIsIDR && InSliceHeader.frame_num != 0)
1318   Возвращает SetLastError(FString::Printf(TEXT("frame_num not zero in IDR slice header")))
1320 Если (bIsIDR && InNalRefIdc == 0)
1322   Возвращает SetLastError(FString::Printf(TEXT("IDR frame_num has a ref_idc of zero")))
1324 Если (InSequenceParameterSet.pic_order_cnt_type > 2)
1326   Возвращает SetLastError(FString::Printf(TEXT("Invalid poc type %u in SPS."), InSequenceParameterSet.pic_order_cnt_type))
1328 Если (InSliceHeader.field_pic_flag)
1330   Возвращает SetLastError(FString::Printf(TEXT("Interlaced video is not supported.")))
1334 Если (max_num_ref_frames == 0 || max_frame_num == 0)
1336   Записывает в max_num_ref_frames значение InSequenceParameterSet.max_num_ref_frames
1337   Записывает в MaxDPBSize значение InSequenceParameterSet.GetDPBSize()
1338   Если (MaxDPBSize <= 0)
1340     Возвращает false
1342   Если (MaxDPBSize < max_num_ref_frames)
1344     Возвращает SetLastError(FString::Printf(TEXT("DPB size is smaller than number of reference frames.")))
1346   Записывает в max_frame_num значение 1 << (InSequenceParameterSet.log2_max_frame_num_minus4 + 4)
1348 Возвращает true
```

<a id="sym-439588"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UndoPOCUpdate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1351 · function

```
void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UndoPOCUpdate()
```

Выполняет присваивание CurrentPOC из PreviousPOC. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1351–1354

```
1353 Записывает в CurrentPOC значение PreviousPOC
```

<a id="sym-439589"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::HandleMissingFrames

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1356 · function

```
bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::HandleMissingFrames(TArray<FOutputFrameInfo> & OutOutputFrameInfos,TArray<FOutputFrameInfo> & OutUnrefFrameInfos,uint8 InNalUnitType,uint8,const FSliceHeader & InSliceHeader,const FSequenceParameterSet & InSequenceParameterSet)
```

AST · строки 1356–1407

```
1358 Объявляет — bool bIsIDR = InNalUnitType == 5;
1360 Если (bLastHadMMCO5 || bIsIDR)
1363   Возвращает true
1366 Если (!(InSliceHeader.frame_num != CurrentPOC.prev_frame_num && InSliceHeader.frame_num != (CurrentPOC.prev_frame_num + 1) % max_frame_num))
1369   Возвращает true
1381 Записывает в InNalUnitType значение 1
1382 Объявляет — uint8 InNalRefIdc = 1;
1383 Объявляет — FSliceHeader TempSliceHeader(InSliceHeader);
1384 Записывает в TempSliceHeader.delta_pic_order_cnt[0] значение TempSliceHeader.delta_pic_order_cnt[1] = 0
1385 Записывает в TempSliceHeader.adaptive_ref_pic_marking_mode_flag значение 0
1386 Вызывает TempSliceHeader.MemoryManagementControl.Empty()
1387 Записывает в TempSliceHeader.field_pic_flag значение 0
1388 Записывает в TempSliceHeader.long_term_reference_flag значение 0
1389 Объявляет — uint32 UnusedShortTermFrameNum = (CurrentPOC.prev_frame_num + 1) % max_frame_num;
1390 Объявляет — FOutputFrameInfo NoInfo;
1391 Записывает в NoInfo.bDoNotOutput значение true
1392 Цикл — for(int32 nm=0; nm<max_frame_num && InSliceHeader.frame_num != UnusedShortTermFrameNum; ++nm)
1394   Записывает в TempSliceHeader.frame_num значение UnusedShortTermFrameNum
1395   Если (InSequenceParameterSet.pic_order_cnt_type != 0)
1397     Вызывает UpdatePOCInternal(InNalUnitType, InNalRefIdc, TempSliceHeader, InSequenceParameterSet)
1399   Записывает в CurrentPOC.prev_frame_num значение UnusedShortTermFrameNum
1400   Записывает в UnusedShortTermFrameNum значение (UnusedShortTermFrameNum + 1) % max_frame_num
1401   Если (!EndFrame(OutOutputFrameInfos, OutUnrefFrameInfos, NoInfo, InNalUnitType, InNalRefIdc, TempSliceHeader, true))
1403     Возвращает false
1406 Возвращает true
```

<a id="sym-439590"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UpdatePOC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1409 · function

```
bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UpdatePOC(uint8 InNalUnitType,uint8 InNalRefIdc,const FSliceHeader & InSliceHeader,const FSequenceParameterSet & InSequenceParameterSet)
```

AST · строки 1409–1431

```
1411 Записывает в PreviousPOC значение CurrentPOC
1412 Объявляет — bool bIsIDR = InNalUnitType == 5;
1416 Если (bLastHadMMCO5)
1418   Записывает в CurrentPOC.prev_frame_num значение 0
1420 Если (bIsIDR)
1422   Записывает в CurrentPOC.prev_frame_num значение InSliceHeader.frame_num
1425 Если (InSliceHeader.frame_num != CurrentPOC.prev_frame_num && InSliceHeader.frame_num != (CurrentPOC.prev_frame_num + 1) % max_frame_num)
1427   Возвращает SetLastError(FString::Printf(TEXT("Gap in frame_num detected. Cannot conceal error.")))
1429 Вызывает UpdatePOCInternal(InNalUnitType, InNalRefIdc, InSliceHeader, InSequenceParameterSet)
1430 Возвращает true
```

<a id="sym-439591"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UpdatePOCInternal

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1433 · function

```
void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::UpdatePOCInternal(uint8 InNalUnitType,uint8 InNalRefIdc,const FSliceHeader & InSliceHeader,const FSequenceParameterSet & InSequenceParameterSet)
```

AST · строки 1433–1596

```
1435 Объявляет — bool bIsIDR = InNalUnitType == 5;
1437 Если (InSequenceParameterSet.pic_order_cnt_type == 0)
1439   Если (bIsIDR)
1441     Записывает в CurrentPOC.prev_pic_order_cnt_msb значение 0
1442     Записывает в CurrentPOC.prev_pic_order_cnt_lsb значение 0
1444   Иначе
1444     Если (bLastHadMMCO5)
1446       Записывает в CurrentPOC.prev_pic_order_cnt_msb значение 0
1447       Записывает в CurrentPOC.prev_pic_order_cnt_lsb значение CurrentPOC.TopPOC
1450   Объявляет — uint32 MaxPicOrderCntLsb = 1U << (InSequenceParameterSet.log2_max_pic_order_cnt_lsb_minus4 + 4);
1453   Если (InSliceHeader.pic_order_cnt_lsb < CurrentPOC.prev_pic_order_cnt_lsb && (CurrentPOC.prev_pic_order_cnt_lsb - InSliceHeader.pic_order_cnt_lsb) >= MaxPicOrderCntLsb / 2)
1455     Записывает в CurrentPOC.pic_order_cnt_msb значение CurrentPOC.prev_pic_order_cnt_msb + MaxPicOrderCntLsb
1457   Иначе
1457     Если (InSliceHeader.pic_order_cnt_lsb > CurrentPOC.prev_pic_order_cnt_lsb && (InSliceHeader.pic_order_cnt_lsb - CurrentPOC.prev_pic_order_cnt_lsb) > MaxPicOrderCntLsb / 2)
1459       Записывает в CurrentPOC.pic_order_cnt_msb значение CurrentPOC.prev_pic_order_cnt_msb - MaxPicOrderCntLsb
1461     Иначе
1463       Записывает в CurrentPOC.pic_order_cnt_msb значение CurrentPOC.prev_pic_order_cnt_msb
1467   Вызывает check(InSliceHeader.field_pic_flag == 0)
1468   Записывает в CurrentPOC.TopPOC значение CurrentPOC.pic_order_cnt_msb + (int32) InSliceHeader.pic_order_cnt_lsb
1469   Записывает в CurrentPOC.BottomPOC значение CurrentPOC.TopPOC + InSliceHeader.delta_pic_order_cnt_bottom
1470   Записывает в CurrentPOC.FramePOC значение Min(CurrentPOC.TopPOC, CurrentPOC.BottomPOC)
1471   Если (InNalRefIdc)
1473     Записывает в CurrentPOC.prev_pic_order_cnt_lsb значение InSliceHeader.pic_order_cnt_lsb
1474     Записывает в CurrentPOC.prev_pic_order_cnt_msb значение CurrentPOC.pic_order_cnt_msb
1476   Записывает в CurrentPOC.prev_frame_num значение InSliceHeader.frame_num
1478 Иначе
1478   Если (InSequenceParameterSet.pic_order_cnt_type == 1)
1480     Если (bIsIDR)
1482       Записывает в CurrentPOC.FrameNumOffset значение 0
1484     Иначе
1486       Если (bLastHadMMCO5)
1488         Записывает в CurrentPOC.PrevFrameNumOffset значение 0
1489         Записывает в CurrentPOC.prev_frame_num значение 0
1491       Если (InSliceHeader.frame_num < CurrentPOC.prev_frame_num)
1493         Записывает в CurrentPOC.FrameNumOffset значение CurrentPOC.PrevFrameNumOffset + (uint32)max_frame_num
1495       Иначе
1497         Записывает в CurrentPOC.FrameNumOffset значение CurrentPOC.PrevFrameNumOffset
1500     Объявляет — uint32 absFrameNum = 0;
1501     Если (InSequenceParameterSet.num_ref_frames_in_pic_order_cnt_cycle)
1503       Записывает в absFrameNum значение CurrentPOC.FrameNumOffset + InSliceHeader.frame_num
1505     Если (InNalRefIdc == 0 && absFrameNum > 0)
1507       Операция — --absFrameNum
1509     Объявляет — uint32 picOrderCntCycleCnt = 0;
1510     Объявляет — uint32 frameNumInPicOrderCntCycle = 0;
1511     Объявляет — int32 expectedPicOrderCnt = 0;
1512     Если (absFrameNum > 0)
1514       Записывает в picOrderCntCycleCnt значение (absFrameNum - 1) / InSequenceParameterSet.num_ref_frames_in_pic_order_cnt_cycle
1515       Записывает в frameNumInPicOrderCntCycle значение (absFrameNum - 1) % InSequenceParameterSet.num_ref_frames_in_pic_order_cnt_cycle
1516       Записывает в expectedPicOrderCnt значение (int32)picOrderCntCycleCnt * InSequenceParameterSet.ExpectedDeltaPerPicOrderCntCycle
1517       Цикл — for(uint32 i=0; i<=frameNumInPicOrderCntCycle; ++i)
1519         Обновляет expectedPicOrderCnt операцией += с InSequenceParameterSet.offset_for_ref_frame[i]
1522     Если (InNalRefIdc == 0)
1524       Обновляет expectedPicOrderCnt операцией += с InSequenceParameterSet.offset_for_non_ref_pic
1526     Если (InSliceHeader.field_pic_flag == 0)
1528       Записывает в CurrentPOC.TopPOC значение expectedPicOrderCnt + InSliceHeader.delta_pic_order_cnt[0]
1529       Записывает в CurrentPOC.BottomPOC значение CurrentPOC.TopPOC + InSequenceParameterSet.offset_for_top_to_bottom_field + InSliceHeader.delta_pic_order_cnt[1]
1530       Записывает в CurrentPOC.FramePOC значение Min(CurrentPOC.TopPOC, CurrentPOC.BottomPOC)
1532     Иначе
1532       Если (InSliceHeader.bottom_field_flag == 0)
1534         Записывает в CurrentPOC.FramePOC значение CurrentPOC.TopPOC = expectedPicOrderCnt + InSliceHeader.delta_pic_order_cnt[0]
1536       Иначе
1538         Записывает в CurrentPOC.FramePOC значение CurrentPOC.BottomPOC = expectedPicOrderCnt + InSequenceParameterSet.offset_for_top_to_bottom_field + InSliceHeader.delta_pic_order_cnt[0]
1540     Записывает в CurrentPOC.prev_frame_num значение InSliceHeader.frame_num
1541     Записывает в CurrentPOC.PrevFrameNumOffset значение CurrentPOC.FrameNumOffset
1543   Иначе
1543     Если (InSequenceParameterSet.pic_order_cnt_type == 2)
1545       Если (bIsIDR)
1547         Записывает в CurrentPOC.FrameNumOffset значение 0
1548         Записывает в CurrentPOC.TopPOC значение CurrentPOC.BottomPOC = CurrentPOC.FramePOC = 0
1550       Иначе
1552         Если (bLastHadMMCO5)
1554           Записывает в CurrentPOC.prev_frame_num значение 0
1555           Записывает в CurrentPOC.PrevFrameNumOffset значение 0
1557         Если (InSliceHeader.frame_num < CurrentPOC.prev_frame_num)
1559           Записывает в CurrentPOC.FrameNumOffset значение CurrentPOC.PrevFrameNumOffset + max_frame_num
1561         Иначе
1563           Записывает в CurrentPOC.FrameNumOffset значение CurrentPOC.PrevFrameNumOffset
1566         Объявляет — uint32 AbsFrameNum = CurrentPOC.FrameNumOffset + InSliceHeader.frame_num;
1567         Если (InNalRefIdc)
1569           Записывает в CurrentPOC.FramePOC значение AbsFrameNum * 2
1571         Иначе
1573           Записывает в CurrentPOC.FramePOC значение AbsFrameNum * 2 - 1
1575         Записывает в CurrentPOC.TopPOC значение CurrentPOC.BottomPOC = CurrentPOC.FramePOC
1577         Записывает в CurrentPOC.prev_frame_num значение InSliceHeader.frame_num
1578         Записывает в CurrentPOC.PrevFrameNumOffset значение CurrentPOC.FrameNumOffset
1584 Перебор — for(auto &it : FrameDPBInfos)
1586   Если (it->bIsUsedForReference && !it->bIsLongTermReference)
1588     Записывает в it->FrameNumWrap значение it->FrameNum > InSliceHeader.frame_num ? (int32)it->FrameNum - max_frame_num : (int32)it->FrameNum
1589     Записывает в it->PicNum значение it->FrameNumWrap
1591   Иначе
1591     Если (it->bIsLongTermReference)
1593       Записывает в it->LongTermPicNum значение it->LongTermFrameIndex
```

<a id="sym-439592"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetCurrentReferenceFrames

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1598 · function

```
void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetCurrentReferenceFrames(TArray<FReferenceFrameListEntry> & OutCurrentReferenceFrames)
```

AST · строки 1598–1608

```
1600 Перебор — for(auto& it : ShortTermRefs)
1602   Вызывает OutCurrentReferenceFrames.Emplace(*it)
1604 Перебор — for(auto& it : LongTermRefs)
1606   Вызывает OutCurrentReferenceFrames.Emplace(*it)
```

<a id="sym-439593"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1610 · function

```
bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists(TArray<FReferenceFrameListEntry> & OutReferenceFrameList0,TArray<FReferenceFrameListEntry> & OutReferenceFrameList1,const FSliceHeader & InSliceHeader)
```

AST · строки 1610–1789

```
1613 Если (InSliceHeader.slice_type == 2 || InSliceHeader.slice_type == 7)
1615   Вызывает OutReferenceFrameList0.Empty()
1616   Вызывает OutReferenceFrameList1.Empty()
1618   Возвращает true
1621 Иначе
1621   Если (InSliceHeader.slice_type == 0 || InSliceHeader.slice_type == 5)
1624     Объявляет — TArray<FReferenceFrameListEntry> ltList;
1626     Цикл — for(int32 i=0; i<FrameDPBInfos.Num(); ++i)
1628       Если (FrameDPBInfos[i]->bIsUsedForReference && !FrameDPBInfos[i]->bIsLongTermReference)
1630         Объявляет — FReferenceFrameListEntry& le = OutReferenceFrameList0.Emplace_GetRef(*FrameDPBInfos[i]);
1631         Записывает в le.DPBIndex значение i
1633       Если (FrameDPBInfos[i]->bIsLongTermReference)
1635         Вызывает check(FrameDPBInfos[i]->bIsUsedForReference)
1636         Объявляет — FReferenceFrameListEntry& le = ltList.Emplace_GetRef(*FrameDPBInfos[i]);
1637         Записывает в le.DPBIndex значение i
1640     Вызывает OutReferenceFrameList0.Sort([this](const FReferenceFrameListEntry& a, const FReferenceFrameListEntry& b) { return FrameDPBInfos[a.DPBIndex]->PicNum > FrameDPBInfos[b.DPBIndex]->PicNum; })
1644     Вызывает ltList.Sort([this](const FReferenceFrameListEntry& a, const FReferenceFrameListEntry& b) { return FrameDPBInfos[a.DPBIndex]->LongTermPicNum < FrameDPBInfos[b.DPBIndex]->LongTermPicNum; })
1648     Вызывает OutReferenceFrameList0.Append(ltList)
1650     Если ((uint32)OutReferenceFrameList0.Num() > InSliceHeader.num_ref_idx_l0_active_minus1 + 1)
1652       Вызывает OutReferenceFrameList0.SetNum((int32)InSliceHeader.num_ref_idx_l0_active_minus1 + 1)
1656   Иначе
1656     Если (InSliceHeader.slice_type == 1 || InSliceHeader.slice_type == 6)
1659       Объявляет — TArray<FReferenceFrameListEntry> ltList;
1660       Объявляет — TArray<FReferenceFrameListEntry> smallerPOCList;
1661       Объявляет — TArray<FReferenceFrameListEntry> largerPOCList;
1662       Цикл — for(int32 i=0; i<FrameDPBInfos.Num(); ++i)
1664         Если (FrameDPBInfos[i]->bIsUsedForReference && !FrameDPBInfos[i]->bIsLongTermReference)
1666           Объявляет — FReferenceFrameListEntry& le = CurrentPOC.FramePOC >= FrameDPBInfos[i]->FramePOC ? smallerPOCList.Emplace_GetRef() : largerPOCList.Emplace_GetRef();
1667           Записывает в le значение *FrameDPBInfos[i]
1668           Записывает в le.DPBIndex значение i
1670         Если (FrameDPBInfos[i]->bIsLongTermReference)
1672           Вызывает check(FrameDPBInfos[i]->bIsUsedForReference)
1673           Объявляет — FReferenceFrameListEntry& le = ltList.Emplace_GetRef(*FrameDPBInfos[i]);
1674           Записывает в le.DPBIndex значение i
1677       Вызывает smallerPOCList.Sort([this](const FReferenceFrameListEntry& a, const FReferenceFrameListEntry& b) { return FrameDPBInfos[a.DPBIndex]->FramePOC > FrameDPBInfos[b.DPBIndex]->FramePOC; })
1681       Вызывает largerPOCList.Sort([this](const FReferenceFrameListEntry& a, const FReferenceFrameListEntry& b) { return FrameDPBInfos[a.DPBIndex]->FramePOC < FrameDPBInfos[b.DPBIndex]->FramePOC; })
1685       Вызывает ltList.Sort([this](const FReferenceFrameListEntry& a, const FReferenceFrameListEntry& b) { return FrameDPBInfos[a.DPBIndex]->LongTermPicNum < FrameDPBInfos[b.DPBIndex]->LongTermPicNum; })
1689       Записывает в OutReferenceFrameList0 значение smallerPOCList
1690       Вызывает OutReferenceFrameList0.Append(largerPOCList)
1691       Вызывает OutReferenceFrameList0.Append(ltList)
1692       Записывает в OutReferenceFrameList1 значение largerPOCList
1693       Вызывает OutReferenceFrameList1.Append(smallerPOCList)
1694       Вызывает OutReferenceFrameList1.Append(ltList)
1696       Если (OutReferenceFrameList1.Num() > 1 && OutReferenceFrameList0.Num() == OutReferenceFrameList1.Num())
1698         Объявляет — bool bSame = true;
1699         Цикл — for(int32 i=0; i<OutReferenceFrameList0.Num(); ++i)
1701           Если (OutReferenceFrameList0[i] != OutReferenceFrameList1[i])
1703             Записывает в bSame значение false
1704             Выходит из ближайшего цикла или switch — break;
1707         Если (bSame)
1709           Вызывает Swap(OutReferenceFrameList1[0], OutReferenceFrameList1[1])
1713       Если (OutReferenceFrameList0.Num() > (int32)InSliceHeader.num_ref_idx_l0_active_minus1 + 1)
1715         Вызывает OutReferenceFrameList0.SetNum((int32)InSliceHeader.num_ref_idx_l0_active_minus1 + 1)
1717       Если (OutReferenceFrameList1.Num() > (int32)InSliceHeader.num_ref_idx_l1_active_minus1 + 1)
1719         Вызывает OutReferenceFrameList1.SetNum((int32)InSliceHeader.num_ref_idx_l1_active_minus1 + 1)
1722     Иначе
1724       Возвращает SetLastError(FString::Printf(TEXT("Unhandled slice type")))
1729 Если (InSliceHeader.slice_type != 2 && InSliceHeader.slice_type != 7)
1731   Если (InSliceHeader.ref_pic_list_modification_flag_l0)
1733     Если (!ReorderRefPicList(OutReferenceFrameList0, InSliceHeader, 0))
1735       Возвращает false
1738   Если ((int32)InSliceHeader.num_ref_idx_l0_active_minus1 >= OutReferenceFrameList0.Num())
1740     Возвращает SetLastError(FString::Printf(TEXT("RefPicList0[num_ref_idx_l0_active_minus1] has no reference picture.")))
1742   Если (OutReferenceFrameList0.Num() > (int32)InSliceHeader.num_ref_idx_l0_active_minus1 + 1)
1744     Вызывает OutReferenceFrameList0.SetNum((int32)InSliceHeader.num_ref_idx_l0_active_minus1 + 1)
1748 Если (InSliceHeader.slice_type == 1 || InSliceHeader.slice_type == 6)
1750   Если (InSliceHeader.ref_pic_list_modification_flag_l1)
1752     Если (!ReorderRefPicList(OutReferenceFrameList1, InSliceHeader, 1))
1754       Возвращает false
1757   Если ((int32)InSliceHeader.num_ref_idx_l1_active_minus1 >= OutReferenceFrameList1.Num())
1759     Возвращает SetLastError(FString::Printf(TEXT("RefPicList0[num_ref_idx_l1_active_minus1] has no reference picture.")))
1761   Если (OutReferenceFrameList1.Num() > (int32)InSliceHeader.num_ref_idx_l1_active_minus1 + 1)
1763     Вызывает OutReferenceFrameList1.SetNum((int32)InSliceHeader.num_ref_idx_l1_active_minus1 + 1)
1767 Ветка препроцессора — #if 0
1768   Объявляет — FString ls;
1769   Перебор — for(auto& it : OutReferenceFrameList0)
1771     Если (ls.Len())
1771       Обновляет ls операцией += с TEXT(", ")
1773     Обновляет ls операцией += с FString::Printf(TEXT("%d"), FrameDPBInfos[it.DPBIndex]->PicNum)
1775   Вызывает UE_LOGF(LogElectraDecoders, Log, "refpiclist 0: %ls", *ls)
1776   Если (OutReferenceFrameList1.Num())
1778     Вызывает ls.Empty()
1779     Перебор — for(auto& it : OutReferenceFrameList1)
1781       Если (ls.Len())
1781         Обновляет ls операцией += с TEXT(", ")
1783       Обновляет ls операцией += с FString::Printf(TEXT("%d"), FrameDPBInfos[it.DPBIndex]->PicNum)
1785     Вызывает UE_LOGF(LogElectraDecoders, Log, "refpiclist 1: %ls", *ls)
1788 Возвращает true
```

<a id="sym-439594"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists::__anon282105440202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1641 · function

```
ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists::__anon282105440202(const FReferenceFrameListEntry& a, const FReferenceFrameListEntry& b)
```

Лямбда AST · строки 1641–1643

```
1640 Захват лямбды — [this]
1642 Возвращает FrameDPBInfos[a.DPBIndex]->PicNum > FrameDPBInfos[b.DPBIndex]->PicNum
```

<a id="sym-439595"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists::__anon282105440302

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1645 · function

```
ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists::__anon282105440302(const FReferenceFrameListEntry& a, const FReferenceFrameListEntry& b)
```

Лямбда AST · строки 1645–1647

```
1644 Захват лямбды — [this]
1646 Возвращает FrameDPBInfos[a.DPBIndex]->LongTermPicNum < FrameDPBInfos[b.DPBIndex]->LongTermPicNum
```

<a id="sym-439596"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists::__anon282105440402

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1678 · function

```
ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists::__anon282105440402(const FReferenceFrameListEntry& a, const FReferenceFrameListEntry& b)
```

Лямбда AST · строки 1678–1680

```
1677 Захват лямбды — [this]
1679 Возвращает FrameDPBInfos[a.DPBIndex]->FramePOC > FrameDPBInfos[b.DPBIndex]->FramePOC
```

<a id="sym-439597"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists::__anon282105440502

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1682 · function

```
ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists::__anon282105440502(const FReferenceFrameListEntry& a, const FReferenceFrameListEntry& b)
```

Лямбда AST · строки 1682–1684

```
1681 Захват лямбды — [this]
1683 Возвращает FrameDPBInfos[a.DPBIndex]->FramePOC < FrameDPBInfos[b.DPBIndex]->FramePOC
```

<a id="sym-439598"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists::__anon282105440602

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1686 · function

```
ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::GetReferenceFrameLists::__anon282105440602(const FReferenceFrameListEntry& a, const FReferenceFrameListEntry& b)
```

Лямбда AST · строки 1686–1688

```
1685 Захват лямбды — [this]
1687 Возвращает FrameDPBInfos[a.DPBIndex]->LongTermPicNum < FrameDPBInfos[b.DPBIndex]->LongTermPicNum
```

<a id="sym-439599"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::ReorderRefPicList

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1791 · function

```
bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::ReorderRefPicList(TArray<FReferenceFrameListEntry> & InOutReferenceFrameList,const FSliceHeader & InSliceHeader,int32 InListNum)
```

AST · строки 1791–1914

```
1793 Объявляет — auto FindShortTermPic = [this](int32 InPicNum) -> FReferenceFrameListEntry { FReferenceFrameListEntry e; for(int32 i=0; i<FrameDPBInfos.Num(); ++i) { if (FrameDPBInfos[i]->bIsUsedForReference && !FrameDPBInfos[i]->bIsLongTermReference && FrameDPBInfos[i]->PicNum == InPicNum) { e = *FrameDPBInfos[i]; e.DPBIndex = i; break; } } return e; };
1807 Объявляет — auto FindLongTermPic = [this](int32 InPicNum) -> FReferenceFrameListEntry { FReferenceFrameListEntry e; for(int32 i=0; i<FrameDPBInfos.Num(); ++i) { if (FrameDPBInfos[i]->bIsLongTermReference && FrameDPBInfos[i]->LongTermPicNum == InPicNum) { e = *FrameDPBInfos[i]; e.DPBIndex = i; break; } } return e; };
1822 Вызывает check(InListNum == 0 || InListNum == 1)
1823 Объявляет — const TArray<FSliceHeader::FRefPicModification>& RefPicListModifications = InSliceHeader.RefPicListModifications[InListNum];
1824 Объявляет — const int32 maxPicNum = max_frame_num;
1825 Объявляет — const int32 currPicNum = InSliceHeader.frame_num;
1826 Объявляет — const int32 num_ref_idx_lX_active_minus1 = (int32)(InListNum == 0 ? InSliceHeader.num_ref_idx_l0_active_minus1 : InSliceHeader.num_ref_idx_l1_active_minus1);
1827 Объявляет — int32 picNumLXPred = currPicNum;
1828 Объявляет — int32 picNumLXNoWrap = 0;
1829 Объявляет — int32 picNumLX = 0;
1830 Объявляет — int32 refIdxLX = 0;
1831 Цикл — for(int32 i=0; i<RefPicListModifications.Num(); ++i)
1833   Вызывает check(RefPicListModifications[i].modification_of_pic_nums_idc <= 2)
1834   Если (RefPicListModifications[i].modification_of_pic_nums_idc < 2)
1836     Если (RefPicListModifications[i].modification_of_pic_nums_idc == 0)
1838       Если (picNumLXPred - ((int32)RefPicListModifications[i].abs_diff_pic_num_minus1 + 1) < 0)
1840         Записывает в picNumLXNoWrap значение picNumLXPred - ((int32)RefPicListModifications[i].abs_diff_pic_num_minus1 + 1) + maxPicNum
1842       Иначе
1844         Записывает в picNumLXNoWrap значение picNumLXPred - ((int32)RefPicListModifications[i].abs_diff_pic_num_minus1 + 1)
1847     Иначе
1849       Если (picNumLXPred + ((int32)RefPicListModifications[i].abs_diff_pic_num_minus1 + 1) >= maxPicNum)
1851         Записывает в picNumLXNoWrap значение picNumLXPred + ((int32)RefPicListModifications[i].abs_diff_pic_num_minus1 + 1) - maxPicNum
1853       Иначе
1855         Записывает в picNumLXNoWrap значение picNumLXPred + ((int32)RefPicListModifications[i].abs_diff_pic_num_minus1 + 1)
1858     Записывает в picNumLXPred значение picNumLXNoWrap
1859     Если (picNumLXNoWrap > currPicNum)
1861       Записывает в picNumLX значение picNumLXNoWrap - maxPicNum
1863     Иначе
1865       Записывает в picNumLX значение picNumLXNoWrap
1868     Объявляет — FReferenceFrameListEntry stp = FindShortTermPic(picNumLX);
1869     Вызывает check(stp.DPBIndex >= 0)
1870     Если (stp.DPBIndex < 0)
1872       Возвращает SetLastError(FString::Printf(TEXT("picNumLX for reordering does not exist as a reference in the DPB.")))
1874     Вызывает InOutReferenceFrameList.Insert(stp, refIdxLX)
1875     Цикл — for(int32 j=++refIdxLX; j<InOutReferenceFrameList.Num(); ++j)
1877       Если (!(InOutReferenceFrameList[j].bIsLongTerm || FrameDPBInfos[InOutReferenceFrameList[j].DPBIndex]->PicNum != picNumLX))
1879         Вызывает InOutReferenceFrameList.RemoveAt(j)
1880         Операция — --j
1884   Иначе
1884     Если (RefPicListModifications[i].modification_of_pic_nums_idc == 2)
1886       Записывает в picNumLX значение (int32)RefPicListModifications[i].long_term_pic_num
1887       Объявляет — FReferenceFrameListEntry stp = FindLongTermPic(picNumLX);
1888       Вызывает check(stp.DPBIndex >= 0)
1889       Если (stp.DPBIndex < 0)
1891         Возвращает SetLastError(FString::Printf(TEXT("long_term_pic_num for reordering does not exist as a reference in the DPB.")))
1893       Вызывает InOutReferenceFrameList.Insert(stp, refIdxLX)
1894       Цикл — for(int32 j=++refIdxLX; j<InOutReferenceFrameList.Num(); ++j)
1896         Если (!(!InOutReferenceFrameList[j].bIsLongTerm || FrameDPBInfos[InOutReferenceFrameList[j].DPBIndex]->LongTermPicNum != picNumLX))
1898           Вызывает InOutReferenceFrameList.RemoveAt(j)
1899           Операция — --j
1903     Иначе
1905       Выходит из ближайшего цикла или switch — break;
1909 Если (InOutReferenceFrameList.Num() > num_ref_idx_lX_active_minus1 + 1)
1911   Вызывает InOutReferenceFrameList.SetNum(num_ref_idx_lX_active_minus1 + 1)
1913 Возвращает true
```

<a id="sym-439600"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::ReorderRefPicList::__anon282105440702

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1794 · function

```
FReferenceFrameListEntry ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::ReorderRefPicList::__anon282105440702(int32 InPicNum)
```

Лямбда AST · строки 1794–1806

```
1793 Захват лямбды — [this]
1795 Объявляет — FReferenceFrameListEntry e;
1796 Цикл — for(int32 i=0; i<FrameDPBInfos.Num(); ++i)
1798   Если (FrameDPBInfos[i]->bIsUsedForReference && !FrameDPBInfos[i]->bIsLongTermReference && FrameDPBInfos[i]->PicNum == InPicNum)
1800     Записывает в e значение *FrameDPBInfos[i]
1801     Записывает в e.DPBIndex значение i
1802     Выходит из ближайшего цикла или switch — break;
1805 Возвращает e
```

<a id="sym-439601"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::ReorderRefPicList::__anon282105440802

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1808 · function

```
FReferenceFrameListEntry ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::ReorderRefPicList::__anon282105440802(int32 InPicNum)
```

Лямбда AST · строки 1808–1820

```
1807 Захват лямбды — [this]
1809 Объявляет — FReferenceFrameListEntry e;
1810 Цикл — for(int32 i=0; i<FrameDPBInfos.Num(); ++i)
1812   Если (FrameDPBInfos[i]->bIsLongTermReference && FrameDPBInfos[i]->LongTermPicNum == InPicNum)
1814     Записывает в e значение *FrameDPBInfos[i]
1815     Записывает в e.DPBIndex значение i
1816     Выходит из ближайшего цикла или switch — break;
1819 Возвращает e
```

<a id="sym-439602"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::EndFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 1917 · function

```
bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::EndFrame(TArray<FOutputFrameInfo> & OutOutputFrameInfos,TArray<FOutputFrameInfo> & OutUnrefFrameInfos,const FOutputFrameInfo & InOutputFrameInfo,uint8 InNalUnitType,uint8 InNalRefIdc,const FSliceHeader & InSliceHeader,bool bIsNonExisting)
```

AST · строки 1917–2185

```
1919 Объявляет — bool bIsIDR = InNalUnitType == 5;
1920 Записывает в bLastHadMMCO5 значение false
1921 Объявляет — TSharedPtr<FFrameInDPBInfo> dinf = MakeShared<FFrameInDPBInfo>();
1922 Записывает в dinf->UserFrameInfo значение InOutputFrameInfo
1923 Записывает в dinf->bIsUsedForReference значение !!InNalRefIdc
1924 Записывает в dinf->bIsLongTermReference значение !!InSliceHeader.long_term_reference_flag
1925 Записывает в dinf->LongTermFrameIndex значение 0
1926 Записывает в dinf->FrameNum значение InSliceHeader.frame_num
1927 Записывает в dinf->FramePOC значение CurrentPOC.FramePOC
1928 Записывает в dinf->TopPOC значение CurrentPOC.TopPOC
1929 Записывает в dinf->BottomPOC значение CurrentPOC.BottomPOC
1930 Если ((dinf->bIsNonExisting = bIsNonExisting) == true)
1932   Записывает в dinf->bHasBeenOutput значение true
1938 Если (InNalRefIdc)
1941   Если (bIsIDR)
1943     Если (InSliceHeader.no_output_of_prior_pic_flag)
1946       Перебор — for(auto& it : FrameDPBInfos)
1948         Если (!it->bHasBeenOutput)
1950           Записывает в it->UserFrameInfo.bDoNotOutput значение true
1951           Вызывает OutOutputFrameInfos.Emplace(it->UserFrameInfo)
1953         Вызывает OutUnrefFrameInfos.Emplace(it->UserFrameInfo)
1955       Вызывает FrameDPBInfos.Empty()
1957     Иначе
1959       Вызывает FlushDPB(OutOutputFrameInfos, OutUnrefFrameInfos)
1961     Вызывает ShortTermRefs.Empty()
1962     Вызывает LongTermRefs.Empty()
1963     Записывает в max_long_term_pic_index значение InSliceHeader.long_term_reference_flag ? 0 : -1
1965   Иначе
1967     Если (InSliceHeader.adaptive_ref_pic_marking_mode_flag == 0)
1970       Если (ShortTermRefs.Num() + LongTermRefs.Num() == Max(1, max_num_ref_frames))
1972         Вызывает check(ShortTermRefs.Num())
1973         Цикл — for(int32 i=0; i<FrameDPBInfos.Num(); ++i)
1975           Если (FrameDPBInfos[i]->bIsUsedForReference && !FrameDPBInfos[i]->bIsLongTermReference)
1977             Записывает в FrameDPBInfos[i]->bIsUsedForReference значение false
1978             Вызывает UpdateRefLists()
1979             Выходит из ближайшего цикла или switch — break;
1984     Иначе
1987       Записывает в bLastHadMMCO5 значение false
1988       Перебор — for(auto& mmco : InSliceHeader.MemoryManagementControl)
1990         Вызывает check(mmco.memory_management_control_operation <= 6)
1991         Если (mmco.memory_management_control_operation > 6)
1993           Возвращает SetLastError(FString::Printf(TEXT("Invalid slice mmco type")))
1995         Выбор ветви — switch(mmco.memory_management_control_operation)
1997           Ветка default
1999             Выходит из ближайшего цикла или switch — break;
2001           Ветка 1
2003             Объявляет — uint32 picNumX = InSliceHeader.frame_num - (mmco.difference_of_pic_nums_minus1 + 1);
2004             Перебор — for(auto& it : FrameDPBInfos)
2006               Если (it->bIsUsedForReference && !it->bIsLongTermReference && it->PicNum == picNumX)
2008                 Записывает в it->bIsUsedForReference значение false
2009                 Выходит из ближайшего цикла или switch — break;
2012             Вызывает UpdateRefLists()
2013             Выходит из ближайшего цикла или switch — break;
2015           Ветка 2
2017             Перебор — for(auto& it : LongTermRefs)
2019               Если (it->LongTermPicNum == (int32)mmco.long_term_pic_num)
2021                 Записывает в it->bIsUsedForReference значение false
2022                 Записывает в it->bIsLongTermReference значение false
2025             Вызывает UpdateRefLists()
2026             Выходит из ближайшего цикла или switch — break;
2028           Ветка 3
2030             Объявляет — uint32 picNumX = InSliceHeader.frame_num - (mmco.difference_of_pic_nums_minus1 + 1);
2031             Перебор — for(auto& it : LongTermRefs)
2033               Если (it->LongTermFrameIndex == (int32)mmco.long_term_frame_idx)
2035                 Записывает в it->bIsUsedForReference значение false
2036                 Записывает в it->bIsLongTermReference значение false
2040             Перебор — for(auto& it : ShortTermRefs)
2042               Вызывает check(it->PicNum != picNumX || (it->PicNum == picNumX && !it->bIsLongTermReference))
2043               Если (it->PicNum == picNumX && !it->bIsLongTermReference)
2045                 Записывает в it->LongTermFrameIndex значение it->LongTermPicNum = (int32)mmco.long_term_frame_idx
2046                 Записывает в it->bIsLongTermReference значение true
2047                 Выходит из ближайшего цикла или switch — break;
2050             Вызывает UpdateRefLists()
2051             Выходит из ближайшего цикла или switch — break;
2053           Ветка 4
2055             Записывает в max_long_term_pic_index значение mmco.max_long_term_frame_idx_plus1 - 1
2056             Перебор — for(auto& it : LongTermRefs)
2058               Если (it->LongTermFrameIndex > max_long_term_pic_index)
2060                 Записывает в it->bIsUsedForReference значение false
2061                 Записывает в it->bIsLongTermReference значение false
2062                 Выходит из ближайшего цикла или switch — break;
2065             Вызывает UpdateRefLists()
2066             Выходит из ближайшего цикла или switch — break;
2068           Ветка 5
2070             Перебор — for(auto& it : FrameDPBInfos)
2072               Записывает в it->bIsUsedForReference значение false
2073               Записывает в it->bIsLongTermReference значение false
2075             Записывает в max_long_term_pic_index значение -1
2076             Вызывает UpdateRefLists()
2077             Записывает в bLastHadMMCO5 значение true
2078             Выходит из ближайшего цикла или switch — break;
2080           Ветка 6
2082             Перебор — for(auto& it : LongTermRefs)
2084               Если (it->LongTermFrameIndex == (int32)mmco.long_term_frame_idx)
2086                 Записывает в it->bIsUsedForReference значение false
2087                 Записывает в it->bIsLongTermReference значение false
2090             Записывает в dinf->bIsLongTermReference значение true
2091             Записывает в dinf->LongTermFrameIndex значение (int32)mmco.long_term_frame_idx
2092             Выходит из ближайшего цикла или switch — break;
2097       Если (bLastHadMMCO5)
2099         Записывает в dinf->FrameNum значение dinf->PicNum = 0
2100         Обновляет CurrentPOC.TopPOC операцией -= с dinf->FramePOC
2101         Обновляет CurrentPOC.BottomPOC операцией -= с dinf->FramePOC
2102         Записывает в dinf->FramePOC значение Min(CurrentPOC.TopPOC, CurrentPOC.BottomPOC)
2103         Вызывает FlushDPB(OutOutputFrameInfos, OutUnrefFrameInfos)
2110 Если (FrameDPBInfos.Num() == MaxDPBSize)
2112   Цикл — for(int32 i=0; i<FrameDPBInfos.Num(); ++i)
2114     Если (FrameDPBInfos[i]->bHasBeenOutput && !FrameDPBInfos[i]->bIsUsedForReference)
2116       Вызывает OutUnrefFrameInfos.Emplace(FrameDPBInfos[i]->UserFrameInfo)
2117       Вызывает FrameDPBInfos.RemoveAt(i)
2118       Выходит из ближайшего цикла или switch — break;
2124 Цикл с условием — while(FrameDPBInfos.Num() == MaxDPBSize)
2126   Объявляет — FSmallestPOC SmallestPOC = GetSmallestPOC();
2128   Если (InNalRefIdc == 0)
2130     Если (SmallestPOC.Pos < 0 || dinf->FramePOC < SmallestPOC.POC)
2133       Вызывает OutOutputFrameInfos.Emplace(InOutputFrameInfo)
2134       Возвращает true
2138   Если (SmallestPOC.Pos >= 0)
2140     Вызывает OutOutputFrameInfos.Emplace(FrameDPBInfos[SmallestPOC.Pos]->UserFrameInfo)
2141     Записывает в FrameDPBInfos[SmallestPOC.Pos]->bHasBeenOutput значение true
2142     Если (!FrameDPBInfos[SmallestPOC.Pos]->bIsUsedForReference)
2144       Вызывает OutUnrefFrameInfos.Emplace(FrameDPBInfos[SmallestPOC.Pos]->UserFrameInfo)
2145       Вызывает FrameDPBInfos.RemoveAt(SmallestPOC.Pos)
2146       Выходит из ближайшего цикла или switch — break;
2149   Иначе
2151     Вызывает check(!"how could this happen?")
2152     Возвращает SetLastError(FString::Printf(TEXT("No frame found in DPB to output.")))
2157 Если (InNalRefIdc && InSliceHeader.long_term_reference_flag == 0)
2159   Перебор — for(auto& it : ShortTermRefs)
2161     Если (it->FrameNum == InSliceHeader.frame_num)
2163       Возвращает SetLastError(FString::Printf(TEXT("Duplicate frame_num in short term reference picture buffer.")))
2169 Вызывает FrameDPBInfos.Emplace(MoveTemp(dinf))
2171 Вызывает UpdateRefLists()
2172 Если (ShortTermRefs.Num() + LongTermRefs.Num() > Max(1, max_num_ref_frames))
2174   Возвращает SetLastError(FString::Printf(TEXT("Exceeded maximum number of reference frames.")))
2176 Ветка препроцессора — #if 0
2178   Вызывает UE_LOGF(LogElectraDecoders, Log, "Current DPB POC")
2179   Перебор — for(auto& it : FrameDPBInfos)
2181     Вызывает UE_LOGF(LogElectraDecoders, Log, "fn=%u  poc=%d  ref=%d  ltref=%d  out=%d", it->FrameNum, it->FramePOC, it->bIsUsedForReference, it->bIsLongTermReference, it->bHasBeenOutput)
2184 Возвращает true
```

<a id="sym-439603"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FlushDPB

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 2187 · function

```
void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::FlushDPB(TArray<FOutputFrameInfo> & InOutInfos,TArray<FOutputFrameInfo> & InUnrefInfos)
```

AST · строки 2187–2216

```
2190 Цикл — for(int32 i=0; i<FrameDPBInfos.Num(); ++i)
2192   Записывает в FrameDPBInfos[i]->bIsUsedForReference значение false
2193   Если (FrameDPBInfos[i]->bHasBeenOutput)
2195     Вызывает InUnrefInfos.Emplace(FrameDPBInfos[i]->UserFrameInfo)
2196     Вызывает FrameDPBInfos.RemoveAt(i)
2197     Операция — --i
2201 Цикл с условием — while(FrameDPBInfos.Num())
2203   Объявляет — FSmallestPOC SmallestPOC = GetSmallestPOC();
2204   Если (SmallestPOC.Pos >= 0)
2206     Вызывает InOutInfos.Emplace(FrameDPBInfos[SmallestPOC.Pos]->UserFrameInfo)
2207     Записывает в FrameDPBInfos[SmallestPOC.Pos]->bHasBeenOutput значение true
2208     Вызывает InUnrefInfos.Emplace(FrameDPBInfos[SmallestPOC.Pos]->UserFrameInfo)
2209     Вызывает FrameDPBInfos.RemoveAt(SmallestPOC.Pos)
2211   Иначе
2213     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-439604"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 2218 · function

```
void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::Flush(TArray<FOutputFrameInfo> & OutRemainingFrameInfos,TArray<FOutputFrameInfo> & OutUnrefFrameInfos)
```

AST · строки 2218–2222

```
2220 Вызывает FlushDPB(OutRemainingFrameInfos, OutUnrefFrameInfos)
2221 Вызывает Reset()
```

<a id="sym-439605"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 2224 · function

```
void ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::Reset()
```

AST · строки 2224–2236

```
2226 Вызывает CurrentPOC.Reset()
2227 Вызывает PreviousPOC.Reset()
2228 Записывает в MaxDPBSize значение 0
2229 Записывает в max_num_ref_frames значение 0
2230 Записывает в max_frame_num значение 0
2231 Записывает в max_long_term_pic_index значение -1
2232 Вызывает FrameDPBInfos.Empty()
2233 Вызывает ShortTermRefs.Empty()
2234 Вызывает LongTermRefs.Empty()
2235 Вызывает LastErrorMsg.Empty()
```

<a id="sym-439606"></a>

## ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::SetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 2238 · function

```
bool ElectraDecodersUtil::MPEG::H264::FSlicePOCVars::SetLastError(const FString & InLastErrorMsg)
```

AST · строки 2238–2243

```
2240 Записывает в LastErrorMsg значение InLastErrorMsg
2241 Вызывает UE_LOGF(LogElectraDecoders, Error, "%ls", *InLastErrorMsg)
2242 Возвращает false
```

<a id="sym-439607"></a>

## ElectraDecodersUtil::MPEG::H264::CalcNumBytesInNAL

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 2247 · function

```
int32 ElectraDecodersUtil::MPEG::H264::CalcNumBytesInNAL(int32 InProfileLevel,int32 InFrameWidth,int32 InFrameHeight,double InFrameRate)
```

AST · строки 2247–2278

```
2249 Объявляет — int32 MaxMBPS = 0;
2250 Объявляет — int32 MinCR = InProfileLevel == 31 || InProfileLevel == 32 || InProfileLevel == 40 ? 4 : 2;
2251 Объявляет — double fR = InProfileLevel >= 60 ? 1/300.0 : 1/172.0;
2252 Если (InProfileLevel <= 10)
2252   Записывает в MaxMBPS значение 1485
2253 Иначе
2253   Если (InProfileLevel == 11)
2253     Записывает в MaxMBPS значение 3000
2254   Иначе
2254     Если (InProfileLevel == 12)
2254       Записывает в MaxMBPS значение 6000
2255     Иначе
2255       Если (InProfileLevel == 13)
2255         Записывает в MaxMBPS значение 11880
2256       Иначе
2256         Если (InProfileLevel == 20)
2256           Записывает в MaxMBPS значение 11880
2257         Иначе
2257           Если (InProfileLevel == 21)
2257             Записывает в MaxMBPS значение 19800
2258           Иначе
2258             Если (InProfileLevel == 22)
2258               Записывает в MaxMBPS значение 20250
2259             Иначе
2259               Если (InProfileLevel == 30)
2259                 Записывает в MaxMBPS значение 40500
2260               Иначе
2260                 Если (InProfileLevel == 31)
2260                   Записывает в MaxMBPS значение 108000
2261                 Иначе
2261                   Если (InProfileLevel == 32)
2261                     Записывает в MaxMBPS значение 216000
2262                   Иначе
2262                     Если (InProfileLevel == 40)
2262                       Записывает в MaxMBPS значение 245760
2263                     Иначе
2263                       Если (InProfileLevel == 41)
2263                         Записывает в MaxMBPS значение 245760
2264                       Иначе
2264                         Если (InProfileLevel == 42)
2264                           Записывает в MaxMBPS значение 522240
2265                         Иначе
2265                           Если (InProfileLevel == 50)
2265                             Записывает в MaxMBPS значение 589824
2266                           Иначе
2266                             Если (InProfileLevel == 51)
2266                               Записывает в MaxMBPS значение 983040
2267                             Иначе
2267                               Если (InProfileLevel == 52)
2267                                 Записывает в MaxMBPS значение 2073600
2268                               Иначе
2268                                 Если (InProfileLevel == 60)
2268                                   Записывает в MaxMBPS значение 4177920
2269                                 Иначе
2269                                   Если (InProfileLevel == 61)
2269                                     Записывает в MaxMBPS значение 8355840
2270                                   Иначе
2270                                     Если (InProfileLevel == 62)
2270                                       Записывает в MaxMBPS значение 16711680
2271 Если (MaxMBPS == 0 || InFrameWidth <= 0 || InFrameHeight <= 0 || InFrameRate <= 1.0)
2273   Возвращает 1536 << 10
2275 Объявляет — int32 PicSizeInMbs = Align(InFrameWidth, 16) * Align(InFrameHeight, 16) / 256;
2276 Объявляет — int32 NumBytesInNAL = (int32)(384.0 * (FMath::Max((double)PicSizeInMbs, fR * (double)MaxMBPS) + ((double)MaxMBPS * 1.0 / InFrameRate)) / (double)MinCR);
2277 Возвращает NumBytesInNAL
```

<a id="sym-439608"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 2281 · function

```
bool ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::Parse(const TConstArrayView<uint8> & InDCR)
```

AST · строки 2281–2436

```
2283 Вызывает CSD.Empty()
2284 Вызывает RawData.Empty()
2286 Если (!InDCR.Num())
2288   Возвращает false
2291 Записывает в RawData значение InDCR
2292 Объявляет — Electra::FElectraByteReader ByteReader(InDCR.GetData(), InDCR.Num());
2294 Если (!ByteReader.ReadByte(ConfigurationVersion) || ConfigurationVersion != 1)
2296   Возвращает false
2298 Если (!ByteReader.ReadByte(AVCProfileIndication))
2300   Возвращает false
2302 Если (!ByteReader.ReadByte(ProfileCompatibility))
2304   Возвращает false
2306 Если (!ByteReader.ReadByte(AVCLevelIndication))
2308   Возвращает false
2310 Если (!ByteReader.ReadByte(NALUnitLength))
2312   Возвращает false
2314 Записывает в NALUnitLength значение (NALUnitLength & 3) + 1
2315 Объявляет — uint8 nSPS = 0;
2316 Если (!ByteReader.ReadByte(nSPS))
2318   Возвращает false
2320 Обновляет nSPS операцией &= с 31
2321 Если (nSPS)
2323   Вызывает SequenceParameterSets.Reserve(nSPS)
2325 Объявляет — int32 TotalSPSSize = 0;
2326 Цикл — for(int32 i=0; i<nSPS; ++i)
2328   Объявляет — uint16 spsLen = 0;
2329   Если (!ByteReader.ReadByte(spsLen))
2331     Возвращает false
2333   Объявляет — TArray<uint8>& sps = SequenceParameterSets.AddDefaulted_GetRef();
2334   Вызывает sps.Reserve(spsLen)
2335   Вызывает sps.SetNumUninitialized(spsLen)
2336   Если (!ByteReader.ReadBytes(sps.GetData(), spsLen))
2338     Возвращает false
2340   Обновляет TotalSPSSize операцией += с 4 + spsLen
2342 Объявляет — uint8 nPPS = 0;
2343 Если (!ByteReader.ReadByte(nPPS))
2345   Возвращает false
2347 Если (nPPS)
2349   Вызывает PictureParameterSets.Reserve(nPPS)
2351 Объявляет — int32 TotalPPSSize = 0;
2352 Цикл — for(int32 i=0; i<nPPS; ++i)
2354   Объявляет — uint16 ppsLen = 0;
2355   Если (!ByteReader.ReadByte(ppsLen))
2357     Возвращает false
2359   Объявляет — TArray<uint8>& pps = PictureParameterSets.AddDefaulted_GetRef();
2360   Вызывает pps.Reserve(ppsLen)
2361   Вызывает pps.SetNumUninitialized(ppsLen)
2362   Если (!ByteReader.ReadBytes(pps.GetData(), ppsLen))
2364     Возвращает false
2366   Обновляет TotalPPSSize операцией += с 4 + ppsLen
2369 Если (AVCProfileIndication != 66 && AVCProfileIndication != 77 && AVCProfileIndication != 88)
2374   Если (ByteReader.BytesRemaining() >= 4)
2376     Если (!ByteReader.ReadByte(ChromaFormat))
2378       Возвращает false
2380     Обновляет ChromaFormat операцией &= с 3
2381     Если (!ByteReader.ReadByte(BitDepthLumaMinus8))
2383       Возвращает false
2385     Обновляет BitDepthLumaMinus8 операцией &= с 7
2386     Если (!ByteReader.ReadByte(BitDepthChromaMinus8))
2388       Возвращает false
2390     Обновляет BitDepthChromaMinus8 операцией &= с 7
2391     Объявляет — uint8 nSPSExt;
2392     Если (!ByteReader.ReadByte(nSPSExt))
2394       Возвращает false
2396     Если (nSPSExt)
2398       Вызывает SequenceParameterSetsExt.Reserve(nSPSExt)
2400     Цикл — for(int32 i=0; i<nSPSExt; ++i)
2402       Объявляет — uint16 spsLenExt = 0;
2403       Если (!ByteReader.ReadByte(spsLenExt))
2405         Возвращает false
2407       Объявляет — TArray<uint8>& spsExt = SequenceParameterSetsExt.AddDefaulted_GetRef();
2408       Вызывает spsExt.Reserve(spsLenExt)
2409       Вызывает spsExt.SetNumUninitialized(spsLenExt)
2410       Если (!ByteReader.ReadBytes(spsExt.GetData(), spsLenExt))
2412         Возвращает false
2415     Записывает в bHaveAdditionalProfileIndication значение true
2419 Объявляет — int32 TotalCSDSize = TotalSPSSize + TotalPPSSize;
2420 Если (TotalCSDSize)
2422   Объявляет — const TArray<uint8> StartCode { 0,0,0,1 };
2423   Вызывает CSD.Reserve(TotalCSDSize)
2424   Цикл — for(int32 i=0; i<SequenceParameterSets.Num(); ++i)
2426     Вызывает CSD.Append(StartCode)
2427     Вызывает CSD.Append(SequenceParameterSets[i])
2429   Цикл — for(int32 i=0; i<PictureParameterSets.Num(); ++i)
2431     Вызывает CSD.Append(StartCode)
2432     Вызывает CSD.Append(PictureParameterSets[i])
2435 Возвращает true
```

<a id="sym-439609"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::CreateFromCodecSpecificData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 2438 · function

```
bool ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::CreateFromCodecSpecificData(const TConstArrayView<uint8> & InCSD)
```

AST с фрагментами · строки 2438–2537

```
2440 Вызывает CSD.Empty()
2441 Вызывает RawData.Empty()
2442 Если (InCSD.IsEmpty())
2444   Возвращает false
2447 Записывает в CSD значение InCSD
2448 Объявляет — TArray<FNaluInfo> Nalus;
2449 Если (!ParseBitstreamForNALUs(Nalus, InCSD.GetData(), InCSD.Num()))
2451   Возвращает false
2454 Операция — struct FArray { TArray<TArray<uint8>> NALUs; }
2458 Объявляет — FArray aSPS, aPPS;
2459 Цикл — for(int32 i=0; i<Nalus.Num(); ++i)
2461   Если (Nalus[i].Type == 7)
2463     Объявляет — FSequenceParameterSet sps;
2464     Если (ParseSequenceParameterSet(sps, InCSD.GetData() + Nalus[i].Offset + Nalus[i].UnitLength, Nalus[i].Size))
2466       Записывает в AVCProfileIndication значение sps.profile_idc
2467       Записывает в ProfileCompatibility значение (sps.constraint_set0_flag << 7) | (sps.constraint_set1_flag << 6) | (sps.constraint_set2_flag << 5) | (sps.constraint_set3_flag << 4) | (sps.constraint_set4_flag << 3) | (sps.constraint_set5_flag << 2)
2469       Записывает в AVCLevelIndication значение sps.level_idc
2470       Записывает в NALUnitLength значение 4
2471       Записывает в ChromaFormat значение sps.chroma_format_idc
2472       Записывает в BitDepthLumaMinus8 значение sps.bit_depth_luma_minus8
2473       Записывает в BitDepthChromaMinus8 значение sps.bit_depth_chroma_minus8
2474       Записывает в bHaveAdditionalProfileIndication значение false
2476       Операция — TArray<uint8>& NewSPS(SequenceParameterSets.Emplace_GetRef())
2477       Вызывает NewSPS.Append(InCSD.GetData() + Nalus[i].Offset + Nalus[i].UnitLength, Nalus[i].Size)
2479     Иначе
2481       Возвращает false
2483     Записывает в aSPS.NALUs.Emplace_GetRef() значение MakeArrayView<const uint8>(InCSD.GetData() + Nalus[i].Offset + Nalus[i].UnitLength, Nalus[i].Size)
2485   Иначе
2485     Если (Nalus[i].Type == 8)
2487       Записывает в aPPS.NALUs.Emplace_GetRef() значение MakeArrayView<const uint8>(InCSD.GetData() + Nalus[i].Offset + Nalus[i].UnitLength, Nalus[i].Size)
2490 Если (aSPS.NALUs.IsEmpty() || aPPS.NALUs.IsEmpty())
2492   Возвращает false
2496 Записывает в ConfigurationVersion значение 1
2497 Объявляет — Electra::FBitstreamWriter wr;
2498 Вызывает wr.PutBits(ConfigurationVersion, 8)
2499 Вызывает wr.PutBits(AVCProfileIndication, 8)
2500 Вызывает wr.PutBits(ProfileCompatibility, 8)
2501 Вызывает wr.PutBits(AVCLevelIndication, 8)
2502 Вызывает wr.PutBits(63U, 6)
2503 Вызывает wr.PutBits(NALUnitLength-1, 2)
2504 Вызывает wr.PutBits(7U, 3)
2505 Вызывает wr.PutBits(static_cast<uint32>(aSPS.NALUs.Num()), 5)
2506 Цикл — for(int32 j=0; j<aSPS.NALUs.Num(); ++j)
2508   Объявляет — const TArray<uint8>& d(aSPS.NALUs[j]);
2509   Вызывает wr.PutBits(static_cast<uint32>(d.Num()), 16)
2510   Цикл — for(int32 k=0; k<d.Num(); ++k)
2512     Вызывает wr.PutBits(d[k], 8)
2515 Вызывает wr.PutBits(static_cast<uint32>(aPPS.NALUs.Num()), 8)
2516 Цикл — for(int32 j=0; j<aPPS.NALUs.Num(); ++j)
2518   Объявляет — const TArray<uint8>& d(aPPS.NALUs[j]);
2519   Вызывает wr.PutBits(static_cast<uint32>(d.Num()), 16)
2520   Цикл — for(int32 k=0; k<d.Num(); ++k)
2522     Вызывает wr.PutBits(d[k], 8)
2525 Если (AVCProfileIndication != 66 && AVCProfileIndication != 77 && AVCProfileIndication != 88)
2527   Вызывает wr.PutBits(63U, 6)
2528   Вызывает wr.PutBits(ChromaFormat, 2)
2529   Вызывает wr.PutBits(31U, 5)
2530   Вызывает wr.PutBits(BitDepthLumaMinus8, 3)
2531   Вызывает wr.PutBits(31U, 5)
2532   Вызывает wr.PutBits(BitDepthChromaMinus8, 3)
2533   Вызывает wr.PutBits(0U, 8)
2535 Вызывает wr.GetArray(RawData)
2536 Возвращает true
```

<a id="sym-439610"></a>

## ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H264.cpp, строка 2539 · function

```
FString ElectraDecodersUtil::MPEG::H264::FAVCDecoderConfigurationRecord::GetFormatInfo() const
```

AST · строки 2539–2544

```
2541 Объявляет — FString fi(TEXT("AVC, "));
2542 Вызывает fi.Append(FSequenceParameterSet::GetFormatInfo(AVCProfileIndication, AVCLevelIndication, 0))
2543 Возвращает fi
```

<a id="sym-439611"></a>

## ElectraDecodersUtil::MPEG::H265::GetMaxDPBSize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 16 · function

```
int32 ElectraDecodersUtil::MPEG::H265::GetMaxDPBSize(int32 InGeneralLevelIdc,uint32 PicSizeInSamplesY,uint8 sps_curr_pic_ref_enabled_flag)
```

AST · строки 16–63

```
18 Объявляет — const int32 maxDpbPicBuf = sps_curr_pic_ref_enabled_flag ? 7 : 6;
19 Объявляет — int32 MaxDpbSize = 16;
21 Объявляет — uint32 MaxLumaPs = 0;
22 Выбор ветви — switch(InGeneralLevelIdc)
24   Операция — #define LEVEL(a,b) a*30+(b*3)
25   Ветка LEVEL(1,0)
25     Записывает в MaxLumaPs значение 36864
25     Выходит из ближайшего цикла или switch — break;
26   Ветка LEVEL(2,0)
26     Записывает в MaxLumaPs значение 122880
26     Выходит из ближайшего цикла или switch — break;
27   Ветка LEVEL(2,1)
27     Записывает в MaxLumaPs значение 245760
27     Выходит из ближайшего цикла или switch — break;
28   Ветка LEVEL(3,0)
28     Записывает в MaxLumaPs значение 552960
28     Выходит из ближайшего цикла или switch — break;
29   Ветка LEVEL(3,1)
29     Записывает в MaxLumaPs значение 983040
29     Выходит из ближайшего цикла или switch — break;
30   Ветка LEVEL(4,0)
31   Ветка LEVEL(4,1)
31     Записывает в MaxLumaPs значение 2228224
31     Выходит из ближайшего цикла или switch — break;
32   Ветка LEVEL(5,0)
33   Ветка LEVEL(5,1)
34   Ветка LEVEL(5,2)
34     Записывает в MaxLumaPs значение 8912896
34     Выходит из ближайшего цикла или switch — break;
35   Ветка LEVEL(6,0)
36   Ветка LEVEL(6,1)
37   Ветка LEVEL(6,2)
37     Записывает в MaxLumaPs значение 35651584
37     Выходит из ближайшего цикла или switch — break;
38   Ветка LEVEL(6,3)
38     Записывает в MaxLumaPs значение 80216064
38     Выходит из ближайшего цикла или switch — break;
39   Ветка LEVEL(7,0)
40   Ветка LEVEL(7,1)
41   Ветка LEVEL(7,2)
41     Записывает в MaxLumaPs значение 142606336
41     Выходит из ближайшего цикла или switch — break;
42   Ветка default
43     Возвращает MaxDpbSize
44   Операция — #undef LEVEL
46 Если (PicSizeInSamplesY <= (MaxLumaPs >> 2))
48   Записывает в MaxDpbSize значение Min(4 * maxDpbPicBuf, 16)
50 Иначе
50   Если (PicSizeInSamplesY <= (MaxLumaPs >> 1))
52     Записывает в MaxDpbSize значение Min(2 * maxDpbPicBuf, 16)
54   Иначе
54     Если (PicSizeInSamplesY <= ((3 * MaxLumaPs) >> 2))
56       Записывает в MaxDpbSize значение Min((4 * maxDpbPicBuf) / 3, 16)
58     Иначе
60       Записывает в MaxDpbSize значение maxDpbPicBuf
62 Возвращает MaxDpbSize
```

<a id="sym-439612"></a>

## ElectraDecodersUtil::MPEG::H265::EBSPtoRBSP

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 84 · function

```
uint64 ElectraDecodersUtil::MPEG::H265::EBSPtoRBSP(TArray<uint64> & OutRemovedInBufPos,uint8 * OutBuf,const uint8 * InBuf,uint64 InNumBytes)
```

AST · строки 84–121

```
87 Объявляет — const uint8* OutBase = OutBuf;
88 Объявляет — uint64 Prev=0;
89 Цикл — for(int64 i=0,iMax=(int64)InNumBytes-2; i<iMax; )
92   Если (InBuf[i+2] > 3)
94     Обновляет i операцией += с 3
95     Переходит к следующей итерации — continue;
97   Если (InBuf[i+2] != 3)
99     Операция — ++i
100     Переходит к следующей итерации — continue;
103   Если (InBuf[i] == 0 && InBuf[i+1] == 0)
105     Объявляет — const uint32 np = i+2;
106     Вызывает OutRemovedInBufPos.Emplace(np)
107     Объявляет — uint32 nb = np-Prev;
108     Вызывает FMemory::Memcpy(OutBuf, InBuf + Prev, nb)
109     Обновляет OutBuf операцией += с nb
110     Записывает в Prev значение np+1
112   Обновляет i операцией += с 3
114 Если (Prev < InNumBytes)
116   Объявляет — uint32 nb = InNumBytes-Prev;
117   Вызывает FMemory::Memcpy(OutBuf, InBuf + Prev, nb)
118   Обновляет OutBuf операцией += с nb
120 Возвращает OutBuf - OutBase
```

<a id="sym-439613"></a>

## ElectraDecodersUtil::MPEG::H265::MakeRBSP

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 122 · function

```
TUniquePtr<FRBSP> ElectraDecodersUtil::MPEG::H265::MakeRBSP(const uint8 * InData,uint64 InDataSize)
```

AST · строки 122–127

```
124 Объявляет — auto Ptr = MakeUnique<FRBSP>(InDataSize);
125 Записывает в Ptr->Size значение EBSPtoRBSP(Ptr->RemovedAtSrc, Ptr->Data, InData, InDataSize)
126 Возвращает Ptr
```

<a id="sym-439614"></a>

## ElectraDecodersUtil::MPEG::H265::ParseBitstreamForNALUs

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 129 · function

```
bool ElectraDecodersUtil::MPEG::H265::ParseBitstreamForNALUs(TArray<FNaluInfo> & OutNALUs,const uint8 * InBitstream,uint64 InBitstreamLength)
```

AST · строки 129–188

```
131 Если (!InBitstream)
133   Возвращает false
135 Иначе
135   Если (InBitstreamLength < 3)
137     Вызывает UE_LOGF(LogElectraDecoders, Error, "Bitstream too short to parse for NALUs")
138     Возвращает false
141 Объявляет — uint64 i=0;
142 Цикл — for(uint64 iMax=InBitstreamLength-2; i<iMax; )
144   Если (InBitstream[i+2] > 1)
146     Обновляет i операцией += с 3
148   Иначе
148     Если (InBitstream[i+2] == 1)
150       Если (InBitstream[i+1] == 0 && InBitstream[i] == 0)
153         Объявляет — const bool bOff1 = i > 0 && InBitstream[i-1] == 0;
154         Объявляет — uint64 Offset = bOff1 ? i-1 : i;
156         Если (OutNALUs.Num())
158           Записывает в OutNALUs.Last().Size значение Offset - (OutNALUs.Last().Offset + OutNALUs.Last().UnitLength)
161         Объявляет — FNaluInfo& NalInfo = OutNALUs.Emplace_GetRef();
162         Записывает в NalInfo.Offset значение Offset
163         Записывает в NalInfo.UnitLength значение bOff1 ? 4 : 3
164         Объявляет — uint32 nut = ((uint32)InBitstream[NalInfo.Offset + NalInfo.UnitLength] << 8) + InBitstream[NalInfo.Offset + NalInfo.UnitLength + 1];
165         Если ((nut & 0x8000U) != 0)
167           Вызывает UE_LOGF(LogElectraDecoders, Error, "Forbidden zero bit in NAL header is not zero!")
168           Возвращает false
170         Записывает в NalInfo.Type значение nut >> 9
171         Записывает в NalInfo.LayerId значение (nut >> 3) & 0x3f
172         Записывает в NalInfo.TemporalIdPlusOne значение nut & 7
174       Обновляет i операцией += с 3
176     Иначе
178       Операция — ++i
181 Если (OutNALUs.IsEmpty())
183   Вызывает UE_LOGF(LogElectraDecoders, Error, "No NALUs found in bitstream!")
184   Возвращает false
186 Записывает в OutNALUs.Last().Size значение InBitstreamLength - (OutNALUs.Last().Offset + OutNALUs.Last().UnitLength)
187 Возвращает true
```

<a id="sym-439615"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetMaxDPBSize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 190 · function

```
int32 ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetMaxDPBSize() const
```

Возвращает результат ElectraDecodersUtil::MPEG::H265::GetMaxDPBSize с аргументами profile_tier_level.general_level_idc, PicSizeInSamplesY, sps_scc_extension.sps_curr_pic_ref_enabled_flag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает ElectraDecodersUtil::MPEG::H265::GetMaxDPBSize(profile_tier_level.general_level_idc, PicSizeInSamplesY, sps_scc_extension.sps_curr_pic_ref_enabled_flag)
```

<a id="sym-439616"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetDPBSize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 194 · function

```
int32 ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetDPBSize() const
```

AST · строки 194–205

```
196 Объявляет — int32 MaxDPB = GetMaxDPBSize();
197 Объявляет — uint32 max_dec_buffering = 0;
198 Цикл — for(int32 i=0; i<UE_ARRAY_COUNT(sps_max_dec_pic_buffering_minus1); ++i)
200   Записывает в max_dec_buffering значение max_dec_buffering > sps_max_dec_pic_buffering_minus1[i] ? max_dec_buffering : sps_max_dec_pic_buffering_minus1[i]
202 Операция — ++max_dec_buffering
203 Вызывает check((int32)max_dec_buffering <= MaxDPB)
204 Возвращает (int32)max_dec_buffering
```

<a id="sym-439617"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetMinCbSizeY

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 206 · function

```
int32 ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetMinCbSizeY() const
```

AST · строки 206–209

```
208 Возвращает MinCbSizeY
```

<a id="sym-439618"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 210 · function

```
int32 ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetWidth() const
```

AST · строки 210–213

```
212 Возвращает (int32) pic_width_in_luma_samples
```

<a id="sym-439619"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 214 · function

```
int32 ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetHeight() const
```

AST · строки 214–217

```
216 Возвращает (int32) pic_height_in_luma_samples
```

<a id="sym-439620"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetDisplaySize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 218 · function

```
void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetDisplaySize(int32 & OutWidth,int32 & OutHeight) const
```

AST · строки 218–224

```
220 Объявляет — int32 cl,cr,ct,cb;
221 Вызывает GetCrop(cl,cr,ct,cb)
222 Записывает в OutWidth значение GetWidth() - cl - cr
223 Записывает в OutHeight значение GetHeight() - ct - cb
```

<a id="sym-439621"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetDisplaySize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 225 · function

```
void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetDisplaySize(uint32 & OutWidth,uint32 & OutHeight) const
```

AST · строки 225–231

```
227 Объявляет — int32 w,h;
228 Вызывает GetDisplaySize(w, h)
229 Записывает в OutWidth значение (uint32) w
230 Записывает в OutHeight значение (uint32) h
```

<a id="sym-439622"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetCrop

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 232 · function

```
void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetCrop(int32 & OutLeft,int32 & OutRight,int32 & OutTop,int32 & OutBottom) const
```

AST · строки 232–238

```
234 Записывает в OutLeft значение conf_win_left_offset * SubWidthC
235 Записывает в OutRight значение conf_win_right_offset * SubWidthC
236 Записывает в OutTop значение conf_win_top_offset * SubHeightC
237 Записывает в OutBottom значение conf_win_bottom_offset * SubHeightC
```

<a id="sym-439623"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetAspect

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 239 · function

```
void ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetAspect(int32 & OutSarW,int32 & OutSarH) const
```

AST · строки 239–270

```
241 Если (vui_parameters_present_flag && vui_parameters.aspect_ratio_info_present_flag)
243   Выбор ветви — switch(vui_parameters.aspect_ratio_idc)
245     Ветка default
245       Записывает в OutSarW значение OutSarH = 0
245       Выходит из ближайшего цикла или switch — break;
246     Ветка 0
246       Записывает в OutSarW значение OutSarH = 0
246       Выходит из ближайшего цикла или switch — break;
247     Ветка 1
247       Записывает в OutSarW значение OutSarH = 1
247       Выходит из ближайшего цикла или switch — break;
248     Ветка 2
248       Записывает в OutSarW значение 12
248       Записывает в OutSarH значение 11
248       Выходит из ближайшего цикла или switch — break;
249     Ветка 3
249       Записывает в OutSarW значение 10
249       Записывает в OutSarH значение 11
249       Выходит из ближайшего цикла или switch — break;
250     Ветка 4
250       Записывает в OutSarW значение 16
250       Записывает в OutSarH значение 11
250       Выходит из ближайшего цикла или switch — break;
251     Ветка 5
251       Записывает в OutSarW значение 40
251       Записывает в OutSarH значение 33
251       Выходит из ближайшего цикла или switch — break;
252     Ветка 6
252       Записывает в OutSarW значение 24
252       Записывает в OutSarH значение 11
252       Выходит из ближайшего цикла или switch — break;
253     Ветка 7
253       Записывает в OutSarW значение 20
253       Записывает в OutSarH значение 11
253       Выходит из ближайшего цикла или switch — break;
254     Ветка 8
254       Записывает в OutSarW значение 32
254       Записывает в OutSarH значение 11
254       Выходит из ближайшего цикла или switch — break;
255     Ветка 9
255       Записывает в OutSarW значение 80
255       Записывает в OutSarH значение 33
255       Выходит из ближайшего цикла или switch — break;
256     Ветка 10
256       Записывает в OutSarW значение 18
256       Записывает в OutSarH значение 11
256       Выходит из ближайшего цикла или switch — break;
257     Ветка 11
257       Записывает в OutSarW значение 15
257       Записывает в OutSarH значение 11
257       Выходит из ближайшего цикла или switch — break;
258     Ветка 12
258       Записывает в OutSarW значение 64
258       Записывает в OutSarH значение 33
258       Выходит из ближайшего цикла или switch — break;
259     Ветка 13
259       Записывает в OutSarW значение 160
259       Записывает в OutSarH значение 99
259       Выходит из ближайшего цикла или switch — break;
260     Ветка 14
260       Записывает в OutSarW значение 4
260       Записывает в OutSarH значение 3
260       Выходит из ближайшего цикла или switch — break;
261     Ветка 15
261       Записывает в OutSarW значение 3
261       Записывает в OutSarH значение 2
261       Выходит из ближайшего цикла или switch — break;
262     Ветка 16
262       Записывает в OutSarW значение 2
262       Записывает в OutSarH значение 1
262       Выходит из ближайшего цикла или switch — break;
263     Ветка 255
263       Записывает в OutSarW значение vui_parameters.sar_width
263       Записывает в OutSarH значение vui_parameters.sar_height
263       Выходит из ближайшего цикла или switch — break;
266 Иначе
268   Записывает в OutSarW значение OutSarH = 1
```

<a id="sym-439624"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetTiming

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 271 · function

```
FFractionalValue ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetTiming() const
```

AST · строки 271–278

```
273 Если (vui_parameters_present_flag && vui_parameters.vui_timing_info_present_flag)
275   Возвращает FFractionalValue(vui_parameters.vui_time_scale, vui_parameters.vui_num_units_in_tick)
277 Возвращает FFractionalValue()
```

<a id="sym-439625"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetConstraintFlags

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 280 · function

```
uint64 ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetConstraintFlags() const
```

AST · строки 280–283

```
282 Возвращает (uint64)((profile_tier_level.general_progressive_source_flag << 3) | (profile_tier_level.general_interlaced_source_flag << 2) | (profile_tier_level.general_non_packed_constraint_flag << 1) | profile_tier_level.general_frame_only_constraint_flag) << 44
```

<a id="sym-439626"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetRFC6381

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 285 · function

```
FString ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetRFC6381(const TCHAR * SampleTypePrefix) const
```

AST · строки 285–310

```
288 Объявляет — uint32 cf = BitReverse32(profile_tier_level.general_profile_compatibility_flags);
289 Объявляет — uint64 ConstraintFlags = GetConstraintFlags();
290 Объявляет — FString cfs;
291 Объявляет — bool bNonZero = false;
292 Цикл — for(int32 i=5; i>=0; --i, ConstraintFlags >>= 8)
294   Если ((ConstraintFlags & 255) == 0 && !bNonZero)
296     Переходит к следующей итерации — continue;
298   Записывает в bNonZero значение true
299   Записывает в cfs значение FString::Printf(TEXT(".%02X"), (uint8)(ConstraintFlags & 255)) + cfs
302 Если (profile_tier_level.general_profile_space == 0)
304   Возвращает FString::Printf(TEXT("%s.%d.%X.%c%d%s"), SampleTypePrefix, profile_tier_level.general_profile_idc, cf, profile_tier_level.general_tier_flag ? TCHAR('H') : TCHAR('L'), profile_tier_level.general_level_idc, *cfs)
306 Иначе
308   Возвращает FString::Printf(TEXT("%s.%c%d.%X.%c%d%s"), SampleTypePrefix, TCHAR('A')+profile_tier_level.general_profile_space-1, profile_tier_level.general_profile_idc, cf, profile_tier_level.general_tier_flag ? TCHAR('H') : TCHAR('L'), profile_tier_level.general_level_idc, *cfs)
```

<a id="sym-439627"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 313 · function

```
FString ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetFormatInfo() const
```

AST · строки 313–316

```
315 Возвращает GetFormatInfo(profile_tier_level.general_profile_idc, profile_tier_level.general_level_idc, GetConstraintFlags())
```

<a id="sym-439628"></a>

## ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 318 · function

```
FString ElectraDecodersUtil::MPEG::H265::FSequenceParameterSet::GetFormatInfo(uint32 InProfileIDC,uint32 InLevelIDC,uint64 InConstraintFlags)
```

AST · строки 318–343

```
320 Объявляет — FString fi;
321 Если (InProfileIDC == 1)
323   Записывает в fi значение TEXT("Main")
325 Иначе
325   Если (InProfileIDC == 2)
327     Записывает в fi значение TEXT("Main 10")
329   Иначе
331     Записывает в fi значение TEXT("Unknown")
333 Вызывает fi.Append(TEXT(" Profile"))
334 Если (InLevelIDC)
336   Вызывает fi.Append(FString::Printf(TEXT(", level %d.%d"), InLevelIDC/30, (InLevelIDC%30)/3))
338 Иначе
340   Вызывает fi.Append(TEXT(" at unknown level"))
342 Возвращает fi
```

<a id="sym-439629"></a>

## ElectraDecodersUtil::MPEG::H265::FHRDParameters::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 346 · function

```
bool ElectraDecodersUtil::MPEG::H265::FHRDParameters::Parse(FBitstreamReaderH265 & br,bool commonInfPresentFlag,uint32 maxNumSubLayersMinus1)
```

AST · строки 346–432

```
348 Операция — #define RANGE_CHECK_FAILURE(expr, elem) \ if (!(expr)) \ { \ UE_LOGF(LogElectraDecoders, Error, "Invalid value for %ls in hrd_parameters", elem);\ return false; \ }
354 Если (commonInfPresentFlag)
356   Записывает в nal_hrd_parameters_present_flag значение br.GetBits(1)
357   Записывает в vcl_hrd_parameters_present_flag значение br.GetBits(1)
358   Если (nal_hrd_parameters_present_flag || vcl_hrd_parameters_present_flag)
360     Записывает в sub_pic_hrd_params_present_flag значение br.GetBits(1)
361     Если (sub_pic_hrd_params_present_flag)
363       Записывает в tick_divisor_minus2 значение br.GetBits(8)
364       Записывает в du_cpb_removal_delay_increment_length_minus1 значение br.GetBits(5)
365       Записывает в sub_pic_cpb_params_in_pic_timing_sei_flag значение br.GetBits(1)
366       Записывает в dpb_output_delay_du_length_minus1 значение br.GetBits(5)
368     Записывает в bit_rate_scale значение br.GetBits(4)
369     Записывает в cpb_size_scale значение br.GetBits(4)
370     Если (sub_pic_hrd_params_present_flag)
372       Записывает в cpb_size_du_scale значение br.GetBits(4)
374     Записывает в initial_cpb_removal_delay_length_minus1 значение br.GetBits(5)
375     Записывает в au_cpb_removal_delay_length_minus1 значение br.GetBits(5)
376     Записывает в dpb_output_delay_length_minus1 значение br.GetBits(5)
379 Вызывает SubLayers.SetNum(maxNumSubLayersMinus1+1)
380 Цикл — for(uint32 i=0; i<=maxNumSubLayersMinus1; ++i)
382   Объявляет — FSubLayer& sl = SubLayers[i];
383   Записывает в sl.fixed_pic_rate_general_flag значение br.GetBits(1)
384   Записывает в sl.fixed_pic_rate_within_cvs_flag значение sl.fixed_pic_rate_general_flag ? 1 : br.GetBits(1)
385   Если (sl.fixed_pic_rate_within_cvs_flag)
387     Записывает в sl.elemental_duration_in_tc_minus1 значение br.ue_v()
389   Иначе
391     Записывает в sl.low_delay_hrd_flag значение br.GetBits(1)
393   Если (!sl.low_delay_hrd_flag)
395     Записывает в sl.cpb_cnt_minus1 значение br.ue_v()
397   Объявляет — uint32 CpbCnt = sl.cpb_cnt_minus1 + 1;
398   Если (nal_hrd_parameters_present_flag)
400     Вызывает sl.nal_sub_layer_hrd_parameters.cpb.SetNum(CpbCnt)
401     Цикл — for(uint32 j=0; j<CpbCnt; ++j)
403       Записывает в sl.nal_sub_layer_hrd_parameters.cpb[j].bit_rate_value_minus1 значение br.ue_v()
404       Записывает в sl.nal_sub_layer_hrd_parameters.cpb[j].cpb_size_value_minus1 значение br.ue_v()
405       Если (sub_pic_hrd_params_present_flag)
407         Записывает в sl.nal_sub_layer_hrd_parameters.cpb[j].cpb_size_du_value_minus1 значение br.ue_v()
408         Записывает в sl.nal_sub_layer_hrd_parameters.cpb[j].bit_rate_du_value_minus1 значение br.ue_v()
410       Записывает в sl.nal_sub_layer_hrd_parameters.cpb[j].cbr_flag значение br.GetBits(1)
413   Если (vcl_hrd_parameters_present_flag)
415     Вызывает sl.vcl_sub_layer_hrd_parameters.cpb.SetNum(CpbCnt)
416     Цикл — for(uint32 j=0; j<CpbCnt; ++j)
418       Записывает в sl.vcl_sub_layer_hrd_parameters.cpb[j].bit_rate_value_minus1 значение br.ue_v()
419       Записывает в sl.vcl_sub_layer_hrd_parameters.cpb[j].cpb_size_value_minus1 значение br.ue_v()
420       Если (sub_pic_hrd_params_present_flag)
422         Записывает в sl.vcl_sub_layer_hrd_parameters.cpb[j].cpb_size_du_value_minus1 значение br.ue_v()
423         Записывает в sl.vcl_sub_layer_hrd_parameters.cpb[j].bit_rate_du_value_minus1 значение br.ue_v()
425       Записывает в sl.vcl_sub_layer_hrd_parameters.cpb[j].cbr_flag значение br.GetBits(1)
430 Возвращает true
431 Операция — #undef RANGE_CHECK_FAILURE
```

<a id="sym-439630"></a>

## ElectraDecodersUtil::MPEG::H265::FVUIParameters::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 434 · function

```
bool ElectraDecodersUtil::MPEG::H265::FVUIParameters::Parse(FBitstreamReaderH265 & br,uint32 In_sps_max_sub_layers_minus1)
```

AST · строки 434–542

```
436 Операция — #define RANGE_CHECK_FAILURE(expr, elem) \ if (!(expr)) \ { \ UE_LOGF(LogElectraDecoders, Error, "Invalid value for %ls in vui_parameters", elem); \ return false; \ }
443 Записывает в aspect_ratio_info_present_flag значение br.GetBits(1)
444 Если (aspect_ratio_info_present_flag)
446   Записывает в aspect_ratio_idc значение br.GetBits(8)
447   Если (aspect_ratio_idc >= 17 && aspect_ratio_idc <= 254)
449     Записывает в aspect_ratio_idc значение 0
451   Если (aspect_ratio_idc == 255)
453     Записывает в sar_width значение br.GetBits(16)
454     Записывает в sar_height значение br.GetBits(16)
457 Записывает в overscan_info_present_flag значение br.GetBits(1)
458 Если (overscan_info_present_flag)
460   Записывает в overscan_appropriate_flag значение br.GetBits(1)
462 Записывает в video_signal_type_present_flag значение br.GetBits(1)
463 Если (video_signal_type_present_flag)
465   Записывает в video_format значение br.GetBits(3)
466   Записывает в video_format значение video_format == 6 || video_format == 7 ? 5 : video_format
467   Записывает в video_full_range_flag значение br.GetBits(1)
468   Записывает в colour_description_present_flag значение br.GetBits(1)
469   Если (colour_description_present_flag)
471     Записывает в colour_primaries значение br.GetBits(8)
472     Если (colour_primaries == 0 || colour_primaries == 3 || (colour_primaries >= 13 && colour_primaries <= 21) || colour_primaries >= 23)
474       Записывает в colour_primaries значение 2
476     Записывает в transfer_characteristics значение br.GetBits(8)
477     Если (transfer_characteristics == 0 || transfer_characteristics == 3 || transfer_characteristics >= 19)
479       Записывает в transfer_characteristics значение 2
481     Записывает в matrix_coeffs значение br.GetBits(8)
482     Если (matrix_coeffs == 3 || matrix_coeffs >= 15)
484       Записывает в matrix_coeffs значение 2
488 Записывает в chroma_loc_info_present_flag значение br.GetBits(1)
489 Если (chroma_loc_info_present_flag)
491   Записывает в chroma_sample_loc_type_top_field значение br.ue_v()
492   Вызывает RANGE_CHECK_FAILURE(chroma_sample_loc_type_top_field <= 5, TEXT("chroma_sample_loc_type_top_field"))
493   Записывает в chroma_sample_loc_type_bottom_field значение br.ue_v()
494   Вызывает RANGE_CHECK_FAILURE(chroma_sample_loc_type_bottom_field <= 5, TEXT("chroma_sample_loc_type_bottom_field"))
496 Записывает в neutral_chroma_indication_flag значение br.GetBits(1)
497 Записывает в field_seq_flag значение br.GetBits(1)
498 Записывает в frame_field_info_present_flag значение br.GetBits(1)
499 Записывает в default_display_window_flag значение br.GetBits(1)
500 Если (default_display_window_flag)
502   Записывает в def_disp_win_left_offset значение br.ue_v()
503   Записывает в def_disp_win_right_offset значение br.ue_v()
504   Записывает в def_disp_win_top_offset значение br.ue_v()
505   Записывает в def_disp_win_bottom_offset значение br.ue_v()
507 Записывает в vui_timing_info_present_flag значение br.GetBits(1)
508 Если (vui_timing_info_present_flag)
510   Записывает в vui_num_units_in_tick значение br.GetBits(32)
511   Записывает в vui_time_scale значение br.GetBits(32)
512   Записывает в vui_poc_proportional_to_timing_flag значение br.GetBits(1)
513   Если (vui_poc_proportional_to_timing_flag)
515     Записывает в vui_num_ticks_poc_diff_one_minus1 значение br.ue_v()
517   Записывает в vui_hrd_parameters_present_flag значение br.GetBits(1)
518   Если (vui_hrd_parameters_present_flag)
520     Вызывает hrd_parameters.Parse(br, 1, In_sps_max_sub_layers_minus1)
523 Записывает в bitstream_restriction_flag значение br.GetBits(1)
524 Если (bitstream_restriction_flag)
526   Записывает в tiles_fixed_structure_flag значение br.GetBits(1)
527   Записывает в motion_vectors_over_pic_boundaries_flag значение br.GetBits(1)
528   Записывает в restricted_ref_pic_lists_flag значение br.GetBits(1)
529   Записывает в min_spatial_segmentation_idc значение br.ue_v()
530   Вызывает RANGE_CHECK_FAILURE(min_spatial_segmentation_idc <= 4095, TEXT("min_spatial_segmentation_idc"))
531   Записывает в max_bytes_per_pic_denom значение br.ue_v()
532   Вызывает RANGE_CHECK_FAILURE(max_bytes_per_pic_denom <= 16, TEXT("max_bytes_per_pic_denom"))
533   Записывает в max_bits_per_min_cu_denom значение br.ue_v()
534   Вызывает RANGE_CHECK_FAILURE(max_bits_per_min_cu_denom <= 16, TEXT("max_bits_per_min_cu_denom"))
535   Записывает в log2_max_mv_length_horizontal значение br.ue_v()
536   Вызывает RANGE_CHECK_FAILURE(log2_max_mv_length_horizontal <= 15, TEXT("log2_max_mv_length_horizontal"))
537   Записывает в log2_max_mv_length_vertical значение br.ue_v()
538   Вызывает RANGE_CHECK_FAILURE(log2_max_mv_length_vertical <= 15, TEXT("log2_max_mv_length_vertical"))
540 Возвращает true
541 Операция — #undef RANGE_CHECK_FAILURE
```

<a id="sym-439631"></a>

## ElectraDecodersUtil::MPEG::H265::FScalingListData::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 544 · function

```
bool ElectraDecodersUtil::MPEG::H265::FScalingListData::Parse(FBitstreamReaderH265 & br)
```

AST · строки 544–617

```
546 Цикл — for(uint32 sizeId=0; sizeId<4; ++sizeId)
548   Объявляет — const uint8* ScanOrder = sizeId==0 ? ScanOrderDiag4 : ScanOrderDiag8;
549   Цикл — for(uint32 matrixId=0; matrixId<6; ++matrixId)
551     Если (sizeId == 3 && matrixId != 0 && matrixId != 3)
553       Записывает в scaling_list[sizeId][matrixId] значение scaling_list[sizeId - 1][matrixId]
554       Записывает в scaling_list_dc[sizeId][matrixId] значение scaling_list_dc[sizeId - 1][matrixId]
556     Иначе
558       Объявляет — uint32 scaling_list_pred_mode_flag = br.GetBits(1);
559       Объявляет — uint8* ScalingList = scaling_list[sizeId][matrixId].GetData();
561       Если (!scaling_list_pred_mode_flag)
563         Объявляет — uint32 scaling_list_pred_matrix_id_delta = br.ue_v();
564         Если (sizeId == 3)
566           Обновляет scaling_list_pred_matrix_id_delta операцией *= с 3
568         Объявляет — int32 ref_matrix_id = (int32)matrixId - (int32)scaling_list_pred_matrix_id_delta;
569         Вызывает check(ref_matrix_id >= 0)
570         Если (sizeId > 1)
572           Записывает в scaling_list_dc[sizeId][matrixId] значение matrixId==ref_matrix_id ? 16 : scaling_list_dc[sizeId][ref_matrix_id]
574         Если (matrixId == ref_matrix_id)
576           Если (sizeId == 0)
578             Вызывает FMemory::Memcpy(ScalingList, Default_4x4_Diag, sizeof(Default_4x4_Diag))
580           Иначе
580             Если (matrixId < 3)
582               Вызывает FMemory::Memcpy(ScalingList, Default_8x8_Intra_Diag, sizeof(Default_8x8_Intra_Diag))
584             Иначе
586               Вызывает FMemory::Memcpy(ScalingList, Default_8x8_Inter_Diag, sizeof(Default_8x8_Inter_Diag))
589         Иначе
591           Записывает в scaling_list[sizeId][matrixId] значение scaling_list[sizeId][ref_matrix_id]
594       Иначе
596         Объявляет — const int32 coefNum = sizeId==0 ? 16 : 64;
597         Объявляет — int32 nextCoef = 8;
598         Если (sizeId > 1)
600           Объявляет — int32 scaling_list_dc_coef_minus8 = br.se_v();
601           Записывает в nextCoef значение scaling_list_dc_coef_minus8 + 8
602           Вызывает check(nextCoef >=0 && nextCoef <= 255)
603           Записывает в scaling_list_dc[sizeId][matrixId] значение (uint8) nextCoef
605         Цикл — for(int32 i=0; i<coefNum; ++i)
607           Объявляет — int32 scaling_list_delta_coef = br.se_v();
608           Записывает в nextCoef значение (nextCoef + scaling_list_delta_coef + 256) % 256
609           Вызывает check(nextCoef >=0 && nextCoef <= 255)
610           Записывает в ScalingList[ScanOrder[i]] значение (uint8) nextCoef
616 Возвращает true
```

<a id="sym-439632"></a>

## ElectraDecodersUtil::MPEG::H265::FScalingListData::SetDefaults

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 619 · function

```
void ElectraDecodersUtil::MPEG::H265::FScalingListData::SetDefaults()
```

AST · строки 619–642

```
621 Вызывает FMemory::Memset(scaling_list_dc, 16)
622 Вызывает check(scaling_list[0][0].Num())
623 Цикл — for(int32 i=0; i<6; ++i)
625   Вызывает FMemory::Memset(scaling_list[0][i].GetData(), 16, 16)
627 Цикл — for(int32 i=0; i<6; ++i)
629   Если (i < 3)
631     Вызывает FMemory::Memcpy(scaling_list[1][i].GetData(), Default_8x8_Intra_Diag, 64)
632     Вызывает FMemory::Memcpy(scaling_list[2][i].GetData(), Default_8x8_Intra_Diag, 64)
633     Вызывает FMemory::Memcpy(scaling_list[3][i].GetData(), Default_8x8_Intra_Diag, 64)
635   Иначе
637     Вызывает FMemory::Memcpy(scaling_list[1][i].GetData(), Default_8x8_Inter_Diag, 64)
638     Вызывает FMemory::Memcpy(scaling_list[2][i].GetData(), Default_8x8_Inter_Diag, 64)
639     Вызывает FMemory::Memcpy(scaling_list[3][i].GetData(), Default_8x8_Inter_Diag, 64)
```

<a id="sym-439633"></a>

## ElectraDecodersUtil::MPEG::H265::FProfileTierLevel::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 644 · function

```
bool ElectraDecodersUtil::MPEG::H265::FProfileTierLevel::Parse(FBitstreamReaderH265 & br,bool profilePresentFlag,uint32 maxNumSubLayersMinus1)
```

AST · строки 644–828

```
646 Операция — #define RANGE_CHECK_FAILURE(expr, elem) \ if (!(expr)) \ { \ UE_LOGF(LogElectraDecoders, Error, "Invalid value for %ls in ProfileTierLevel", elem); \ return false; \ }
652 Если (profilePresentFlag)
654   Записывает в general_profile_space значение br.GetBits(2)
655   Записывает в general_tier_flag значение br.GetBits(1)
656   Записывает в general_profile_idc значение br.GetBits(5)
657   Записывает в general_profile_compatibility_flags значение br.PeekBits(32)
658   Цикл — for(int32 i=0; i<32; ++i)
660     Записывает в general_profile_compatibility_flag[i] значение br.GetBits(1)
662   Записывает в general_constraint_indicator_flags значение FBitstreamReaderH265(br).GetBits64(48)
663   Записывает в general_progressive_source_flag значение br.GetBits(1)
664   Записывает в general_interlaced_source_flag значение br.GetBits(1)
665   Записывает в general_non_packed_constraint_flag значение br.GetBits(1)
666   Записывает в general_frame_only_constraint_flag значение br.GetBits(1)
667   Если (general_profile_idc == 4 || general_profile_compatibility_flag[4] || general_profile_idc == 5 || general_profile_compatibility_flag[5] || general_profile_idc == 6 || general_profile_compatibility_flag[6] || general_profile_idc == 7 || general_profile_compatibility_flag[7] || general_profile_idc == 8 || general_profile_compatibility_flag[8] || general_profile_idc == 9 || general_profile_compatibility_flag[9] || general_profile_idc == 10 || general_profile_compatibility_flag[10] || general_profile_idc == 11 || general_profile_compatibility_flag[11])
676     Записывает в general_max_12bit_constraint_flag значение br.GetBits(1)
677     Записывает в general_max_10bit_constraint_flag значение br.GetBits(1)
678     Записывает в general_max_8bit_constraint_flag значение br.GetBits(1)
679     Записывает в general_max_422chroma_constraint_flag значение br.GetBits(1)
680     Записывает в general_max_420chroma_constraint_flag значение br.GetBits(1)
681     Записывает в general_max_monochrome_constraint_flag значение br.GetBits(1)
682     Записывает в general_intra_constraint_flag значение br.GetBits(1)
683     Записывает в general_one_picture_only_constraint_flag значение br.GetBits(1)
684     Записывает в general_lower_bit_rate_constraint_flag значение br.GetBits(1)
685     Если (general_profile_idc == 5 || general_profile_compatibility_flag[5] || general_profile_idc == 9 || general_profile_compatibility_flag[9] || general_profile_idc == 10 || general_profile_compatibility_flag[10] || general_profile_idc == 11 || general_profile_compatibility_flag[11])
690       Записывает в general_max_14bit_constraint_flag значение br.GetBits(1)
691       Объявляет — uint64 general_reserved_zero_33bits = br.GetBits64(33);
692       Вызывает RANGE_CHECK_FAILURE(general_reserved_zero_33bits == 0, TEXT("general_reserved_zero_33bits"))
694     Иначе
696       Объявляет — uint64 general_reserved_zero_34bits = br.GetBits64(34);
697       Вызывает RANGE_CHECK_FAILURE(general_reserved_zero_34bits == 0, TEXT("general_reserved_zero_34bits"))
700   Иначе
700     Если (general_profile_idc == 2 || general_profile_compatibility_flag[2])
702       Объявляет — uint8 general_reserved_zero_7bits = br.GetBits(7);
703       Вызывает RANGE_CHECK_FAILURE(general_reserved_zero_7bits == 0, TEXT("general_reserved_zero_7bits"))
704       Записывает в general_one_picture_only_constraint_flag значение br.GetBits(1)
705       Объявляет — uint64 general_reserved_zero_35bits = br.GetBits64(35);
706       Вызывает RANGE_CHECK_FAILURE(general_reserved_zero_35bits == 0, TEXT("general_reserved_zero_35bits"))
708     Иначе
710       Объявляет — uint64 general_reserved_zero_43bits = br.GetBits64(43);
711       Вызывает RANGE_CHECK_FAILURE(general_reserved_zero_43bits == 0, TEXT("general_reserved_zero_43bits"))
713   Если (general_profile_idc == 1 || general_profile_compatibility_flag[1] || general_profile_idc == 2 || general_profile_compatibility_flag[2] || general_profile_idc == 3 || general_profile_compatibility_flag[3] || general_profile_idc == 4 || general_profile_compatibility_flag[4] || general_profile_idc == 5 || general_profile_compatibility_flag[5] || general_profile_idc == 9 || general_profile_compatibility_flag[9] || general_profile_idc == 11 || general_profile_compatibility_flag[11])
721     Записывает в general_inbld_flag значение br.GetBits(1)
723   Иначе
725     Объявляет — uint8 general_reserved_zero_bit = br.GetBits(1);
726     Вызывает RANGE_CHECK_FAILURE(general_reserved_zero_bit == 0, TEXT("general_reserved_zero_bit"))
729 Записывает в general_level_idc значение br.GetBits(8)
730 Цикл — for(uint32 i=0; i<maxNumSubLayersMinus1; ++i)
732   Записывает в sub_layer_profile_present_flag[i] значение br.GetBits(1)
733   Записывает в sub_layer_level_present_flag[i] значение br.GetBits(1)
735 Если (maxNumSubLayersMinus1)
737   Цикл — for(uint32 i=maxNumSubLayersMinus1; i<8; ++i)
739     Объявляет — uint8 reserved_zero_2bits = br.GetBits(2);
740     Вызывает RANGE_CHECK_FAILURE(reserved_zero_2bits == 0, TEXT("reserved_zero_2bits"))
743 Цикл — for(uint32 i=0; i<maxNumSubLayersMinus1; ++i)
745   Если (sub_layer_profile_present_flag[i])
747     Объявляет — FSubLayer& sl = sub_layers[i];
748     Записывает в sl.sub_layer_profile_space значение br.GetBits(2)
749     Записывает в sl.sub_layer_tier_flag значение br.GetBits(1)
750     Записывает в sl.sub_layer_profile_idc значение br.GetBits(5)
751     Цикл — for(int32 j=0; j<32; ++j)
753       Записывает в sl.sub_layer_profile_compatibility_flag[j] значение br.GetBits(1)
755     Записывает в sl.sub_layer_progressive_source_flag значение br.GetBits(1)
756     Записывает в sl.sub_layer_interlaced_source_flag значение br.GetBits(1)
757     Записывает в sl.sub_layer_non_packed_constraint_flag значение br.GetBits(1)
758     Записывает в sl.sub_layer_frame_only_constraint_flag значение br.GetBits(1)
759     Если (sl.sub_layer_profile_idc == 4 || sl.sub_layer_profile_compatibility_flag[4] || sl.sub_layer_profile_idc == 5 || sl.sub_layer_profile_compatibility_flag[5] || sl.sub_layer_profile_idc == 6 || sl.sub_layer_profile_compatibility_flag[6] || sl.sub_layer_profile_idc == 7 || sl.sub_layer_profile_compatibility_flag[7] || sl.sub_layer_profile_idc == 8 || sl.sub_layer_profile_compatibility_flag[8] || sl.sub_layer_profile_idc == 9 || sl.sub_layer_profile_compatibility_flag[9] || sl.sub_layer_profile_idc == 10 || sl.sub_layer_profile_compatibility_flag[10] || sl.sub_layer_profile_idc == 11 || sl.sub_layer_profile_compatibility_flag[11])
768       Записывает в sl.sub_layer_max_12bit_constraint_flag значение br.GetBits(1)
769       Записывает в sl.sub_layer_max_10bit_constraint_flag значение br.GetBits(1)
770       Записывает в sl.sub_layer_max_8bit_constraint_flag значение br.GetBits(1)
771       Записывает в sl.sub_layer_max_422chroma_constraint_flag значение br.GetBits(1)
772       Записывает в sl.sub_layer_max_420chroma_constraint_flag значение br.GetBits(1)
773       Записывает в sl.sub_layer_max_monochrome_constraint_flag значение br.GetBits(1)
774       Записывает в sl.sub_layer_intra_constraint_flag значение br.GetBits(1)
775       Записывает в sl.sub_layer_one_picture_only_constraint_flag значение br.GetBits(1)
776       Записывает в sl.sub_layer_lower_bit_rate_constraint_flag значение br.GetBits(1)
777       Если (sl.sub_layer_profile_idc == 5 || sl.sub_layer_profile_compatibility_flag[5] || sl.sub_layer_profile_idc == 9 || sl.sub_layer_profile_compatibility_flag[9] || sl.sub_layer_profile_idc == 10 || sl.sub_layer_profile_compatibility_flag[10] || sl.sub_layer_profile_idc == 11 || sl.sub_layer_profile_compatibility_flag[11])
782         Записывает в sl.sub_layer_max_14bit_constraint_flag значение br.GetBits(1)
783         Объявляет — uint64 sub_layer_reserved_zero_33bits = br.GetBits64(33);
784         Вызывает RANGE_CHECK_FAILURE(sub_layer_reserved_zero_33bits == 0, TEXT("sub_layer_reserved_zero_33bits"))
786       Иначе
788         Объявляет — uint64 sub_layer_reserved_zero_34bits = br.GetBits64(34);
789         Вызывает RANGE_CHECK_FAILURE(sub_layer_reserved_zero_34bits == 0, TEXT("sub_layer_reserved_zero_34bits"))
792     Иначе
792       Если (sl.sub_layer_profile_idc == 2 || sl.sub_layer_profile_compatibility_flag[2])
794         Объявляет — uint8 sub_layer_reserved_zero_7bits = br.GetBits(7);
795         Вызывает RANGE_CHECK_FAILURE(sub_layer_reserved_zero_7bits == 0, TEXT("sub_layer_reserved_zero_7bits"))
796         Записывает в sl.sub_layer_one_picture_only_constraint_flag значение br.GetBits(1)
797         Объявляет — uint64 sub_layer_reserved_zero_35bits = br.GetBits64(35);
798         Вызывает RANGE_CHECK_FAILURE(sub_layer_reserved_zero_35bits == 0, TEXT("sub_layer_reserved_zero_35bits"))
800       Иначе
802         Объявляет — uint64 sub_layer_reserved_zero_43bits = br.GetBits64(43);
803         Вызывает RANGE_CHECK_FAILURE(sub_layer_reserved_zero_43bits == 0, TEXT("sub_layer_reserved_zero_43bits"))
805     Если (sl.sub_layer_profile_idc == 1 || sl.sub_layer_profile_compatibility_flag[1] || sl.sub_layer_profile_idc == 2 || sl.sub_layer_profile_compatibility_flag[2] || sl.sub_layer_profile_idc == 3 || sl.sub_layer_profile_compatibility_flag[3] || sl.sub_layer_profile_idc == 4 || sl.sub_layer_profile_compatibility_flag[4] || sl.sub_layer_profile_idc == 5 || sl.sub_layer_profile_compatibility_flag[5] || sl.sub_layer_profile_idc == 9 || sl.sub_layer_profile_compatibility_flag[9] || sl.sub_layer_profile_idc == 11 || sl.sub_layer_profile_compatibility_flag[11])
813       Записывает в sl.sub_layer_inbld_flag значение br.GetBits(1)
815     Иначе
817       Объявляет — uint8 sub_layer_reserved_zero_bit = br.GetBits(1);
818       Вызывает RANGE_CHECK_FAILURE(sub_layer_reserved_zero_bit == 0, TEXT("sub_layer_reserved_zero_bit"))
821   Если (sub_layer_level_present_flag[i])
823     Записывает в sub_layers[i].sub_layer_level_idc значение br.GetBits(8)
826 Возвращает true
827 Операция — #undef RANGE_CHECK_FAILURE
```

<a id="sym-439634"></a>

## ElectraDecodersUtil::MPEG::H265::FStRefPicSet::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 830 · function

```
bool ElectraDecodersUtil::MPEG::H265::FStRefPicSet::Parse(FBitstreamReaderH265 & br,int32 stRpsIdx,const TArray<FStRefPicSet> & InReferencePicSetList,int32 InReferencePicSetListNum)
```

AST · строки 830–901

```
832 Операция — #define RANGE_CHECK_FAILURE(expr, elem) \ if (!(expr)) \ { \ UE_LOGF(LogElectraDecoders, Error, "Invalid value for %ls in st_ref_pic_set", elem); \ return false; \ }
838 Записывает в inter_ref_pic_set_prediction_flag значение stRpsIdx == 0 ? 0 : br.GetBits(1)
839 Если (inter_ref_pic_set_prediction_flag)
841   Объявляет — bool bParseFromSliceHeader = stRpsIdx == InReferencePicSetListNum;
842   Записывает в delta_idx_minus1 значение bParseFromSliceHeader ? br.ue_v() : 0U
843   Вызывает RANGE_CHECK_FAILURE((int32)delta_idx_minus1 < stRpsIdx, TEXT("delta_idx_minus1"))
844   Объявляет — int32 RefRpsIdx = stRpsIdx - 1 - (int32)delta_idx_minus1;
845   Вызывает RANGE_CHECK_FAILURE(RefRpsIdx >= 0 && RefRpsIdx < stRpsIdx, TEXT("delta_idx_minus1"))
846   Объявляет — const FStRefPicSet& RefPicSet = InReferencePicSetList[RefRpsIdx];
847   Записывает в NumDeltaPocsInSliceReferencedSet значение bParseFromSliceHeader ? RefPicSet.NumDeltaPocs() : 0
849   Записывает в delta_rps_sign значение br.GetBits(1)
850   Записывает в abs_delta_rps_minus1 значение br.ue_v()
851   Вызывает RANGE_CHECK_FAILURE(abs_delta_rps_minus1 <= 32767, TEXT("abs_delta_rps_minus1"))
852   Объявляет — int32 delta_rps = (1 - (int32)(delta_rps_sign << 1)) * (int32)(abs_delta_rps_minus1 + 1);
853   Объявляет — uint32 k=0, k0=0;
854   Цикл — for(uint32 i=0, iMax=RefPicSet.NumDeltaPocs(); i<=iMax; ++i)
856     Записывает в used_by_curr_pic_flag[k] значение br.GetBits(1)
857     Записывает в raw_values.use_delta_flag[i] значение !used_by_curr_pic_flag[k] ? br.GetBits(1) : 1
858     Если (used_by_curr_pic_flag[k] != 0 || raw_values.use_delta_flag[i] != 0)
860       Объявляет — int32 deltaPOC = delta_rps + (i<iMax ? RefPicSet.GetDeltaPOC(i) : 0);
861       Записывает в delta_poc[k] значение deltaPOC
862       Если (deltaPOC < 0)
864         Операция — ++k0
866       Операция — ++k
869   Записывает в num_negative_pics значение k0
870   Записывает в num_positive_pics значение k - k0
871   Вызывает SortDeltaPOC()
873 Иначе
875   Записывает в num_negative_pics значение br.ue_v()
876   Записывает в num_positive_pics значение br.ue_v()
877   Вызывает RANGE_CHECK_FAILURE(num_negative_pics <= 16, TEXT("num_negative_pics"))
878   Вызывает RANGE_CHECK_FAILURE(num_positive_pics <= 16, TEXT("num_positive_pics"))
880   Объявляет — int32 PrevPOC = 0;
881   Цикл — for(uint32 i=0; i<num_negative_pics; ++i)
883     Записывает в raw_values.delta_poc_s0_minus1[i] значение br.ue_v()
884     Вызывает RANGE_CHECK_FAILURE(raw_values.delta_poc_s0_minus1[i] <= 32767, TEXT("delta_poc_s0_minus1"))
885     Обновляет PrevPOC операцией -= с (int32)raw_values.delta_poc_s0_minus1[i] + 1
886     Записывает в delta_poc[i] значение PrevPOC
887     Записывает в used_by_curr_pic_flag[i] значение raw_values.used_by_curr_pic_s0_flag[i] = br.GetBits(1)
889   Записывает в PrevPOC значение 0
890   Цикл — for(uint32 i=0; i<num_positive_pics; ++i)
892     Записывает в raw_values.delta_poc_s1_minus1[i] значение br.ue_v()
893     Вызывает RANGE_CHECK_FAILURE(raw_values.delta_poc_s1_minus1[i] <= 32767, TEXT("delta_poc_s1_minus1"))
894     Обновляет PrevPOC операцией += с (int32)raw_values.delta_poc_s1_minus1[i] + 1
895     Записывает в delta_poc[i + num_negative_pics] значение PrevPOC
896     Записывает в used_by_curr_pic_flag[i + num_negative_pics] значение raw_values.used_by_curr_pic_s1_flag[i] = br.GetBits(1)
899 Операция — #undef RANGE_CHECK_FAILURE
900 Возвращает true
```

<a id="sym-439635"></a>

## ElectraDecodersUtil::MPEG::H265::FStRefPicSet::SortDeltaPOC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 903 · function

```
void ElectraDecodersUtil::MPEG::H265::FStRefPicSet::SortDeltaPOC()
```

AST · строки 903–936

```
906 Если (NumDeltaPocs())
908   Цикл — for(int32 i=1, iMax=(int32)NumDeltaPocs(); i<iMax; ++i)
910     Объявляет — const int32 dp = delta_poc[i];
911     Объявляет — const uint8 temp_used_by_curr_pic_flag = used_by_curr_pic_flag[i];
912     Цикл — for(int32 j=i-1; j>=0; --j)
914       Объявляет — const int32 temp_delta_poc = delta_poc[j];
915       Если (dp < temp_delta_poc)
917         Записывает в delta_poc[j+1] значение temp_delta_poc
918         Записывает в used_by_curr_pic_flag[j+1] значение used_by_curr_pic_flag[j]
919         Записывает в delta_poc[j] значение dp
920         Записывает в used_by_curr_pic_flag[j] значение temp_used_by_curr_pic_flag
926 Объявляет — const int32 numNegPics = (int32)NumNegativePics();
927 Цикл — for(int32 i=0, j=numNegPics-1, iMax=numNegPics>>1; i<iMax; ++i, --j)
929   Объявляет — int32 temp_delta_poc = delta_poc[i];
930   Объявляет — uint8 temp_used_by_curr_pic_flag = used_by_curr_pic_flag[i];
931   Записывает в delta_poc[i] значение delta_poc[j]
932   Записывает в used_by_curr_pic_flag[i] значение used_by_curr_pic_flag[j]
933   Записывает в delta_poc[j] значение temp_delta_poc
934   Записывает в used_by_curr_pic_flag[j] значение temp_used_by_curr_pic_flag
```

<a id="sym-439636"></a>

## ElectraDecodersUtil::MPEG::H265::ParseVideoParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 938 · function

```
bool ElectraDecodersUtil::MPEG::H265::ParseVideoParameterSet(TMap<uint32,FVideoParameterSet> & InOutVideoParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

AST · строки 938–1062

```
940 Операция — #define RANGE_CHECK_FAILURE(expr, elem) \ if (!(expr)) \ { \ UE_LOGF(LogElectraDecoders, Error, "Invalid value for %ls in VPS", elem); \ return false; \ }
946 Объявляет — TUniquePtr<FRBSP> RBSP(MakeRBSP(InBitstream, InBitstreamLenInBytes));
947 Объявляет — FBitstreamReaderH265 br(RBSP->Data, RBSP->Size);
950 Если ((br.GetBits(16) >> 9) != 32)
952   Вызывает UE_LOGF(LogElectraDecoders, Error, "Not a VPS NALU!")
953   Возвращает false
955 Если (br.GetRemainingByteLength() < 4)
957   Вызывает UE_LOGF(LogElectraDecoders, Error, "Insufficient bytes in bitstream to be a VPS NALU!")
958   Возвращает false
961 Объявляет — uint32 temp_vps_video_parameter_set_id = br.GetBits(4);
963 Объявляет — FVideoParameterSet* vpsPtr = InOutVideoParameterSets.Find(temp_vps_video_parameter_set_id);
964 Если (!vpsPtr)
966   Записывает в vpsPtr значение &InOutVideoParameterSets.Emplace(temp_vps_video_parameter_set_id)
967   Вызывает check(vpsPtr)
969 Иначе
971   Вызывает vpsPtr->Reset()
973 Объявляет — FVideoParameterSet& vps = *vpsPtr;
975 Записывает в vps.vps_video_parameter_set_id значение (uint8) temp_vps_video_parameter_set_id
976 Записывает в vps.vps_base_layer_internal_flag значение br.GetBits(1)
977 Записывает в vps.vps_base_layer_available_flag значение br.GetBits(1)
978 Если (!vps.vps_base_layer_internal_flag && vps.vps_base_layer_available_flag)
980   Вызывает UE_LOGF(LogElectraDecoders, Error, "vps_base_layer_internal_flag==0 && vps_base_layer_available_flag==1 is not supported!")
981   Возвращает false
983 Записывает в vps.vps_max_layers_minus1 значение br.GetBits(6)
984 Записывает в vps.vps_max_sub_layers_minus1 значение br.GetBits(3)
985 Вызывает RANGE_CHECK_FAILURE(vps.vps_max_sub_layers_minus1 <= 6, TEXT("vps_max_sub_layers_minus1"))
986 Записывает в vps.vps_temporal_id_nesting_flag значение br.GetBits(1)
987 Объявляет — uint32 vps_reserved_0xffff_16bits = br.GetBits(16);
990 Если (!vps.profile_tier_level.Parse(br, true, vps.vps_max_sub_layers_minus1))
992   Возвращает false
994 Записывает в vps.vps_sub_layer_ordering_info_present_flag значение br.GetBits(1)
995 Цикл — for(uint32 i=vps.vps_sub_layer_ordering_info_present_flag ? 0 : vps.vps_max_sub_layers_minus1; i<=vps.vps_max_sub_layers_minus1; ++i)
997   Записывает в vps.vps_max_dec_pic_buffering_minus1[i] значение br.ue_v()
998   Записывает в vps.vps_max_num_reorder_pics[i] значение br.ue_v()
999   Записывает в vps.vps_max_latency_increase_plus1[i] значение br.ue_v()
1001 Записывает в vps.vps_max_layer_id значение br.GetBits(6)
1002 Записывает в vps.vps_num_layer_sets_minus1 значение br.ue_v()
1003 Вызывает RANGE_CHECK_FAILURE(vps.vps_num_layer_sets_minus1 <= 1023, TEXT("vps_num_layer_sets_minus1"))
1004 Вызывает vps.layer_id_included_flag.SetNum(vps.vps_num_layer_sets_minus1 + 1)
1005 Вызывает vps.layer_id_included_flag[0].SetNum(1)
1006 Записывает в vps.layer_id_included_flag[0][0] значение 1
1007 Цикл — for(uint32 i=1; i<=vps.vps_num_layer_sets_minus1; ++i)
1009   Вызывает vps.layer_id_included_flag[i].SetNum(vps.vps_max_layer_id + 1)
1010   Цикл — for(uint32 j=0; j<=vps.vps_max_layer_id; ++j)
1012     Записывает в vps.layer_id_included_flag[i][j] значение br.GetBits(1)
1016 Записывает в vps.vps_timing_info_present_flag значение br.GetBits(1)
1017 Если (vps.vps_timing_info_present_flag)
1019   Записывает в vps.vps_num_units_in_tick значение br.GetBits(32)
1020   Записывает в vps.vps_time_scale значение br.GetBits(32)
1021   Записывает в vps.vps_poc_proportional_to_timing_flag значение br.GetBits(1)
1022   Если (vps.vps_poc_proportional_to_timing_flag)
1024     Записывает в vps.vps_num_ticks_poc_diff_one_minus1 значение br.ue_v()
1026   Объявляет — uint32 vps_num_hrd_parameters = br.ue_v();
1027   Вызывает RANGE_CHECK_FAILURE(vps_num_hrd_parameters <= vps.vps_num_layer_sets_minus1+1, TEXT("vps_num_hrd_parameters"))
1028   Вызывает vps.ListOf_hrd_parameters.SetNum(vps_num_hrd_parameters)
1029   Цикл — for(uint32 i=0; i<vps_num_hrd_parameters; ++i)
1031     Записывает в vps.ListOf_hrd_parameters[i].hrd_layer_set_idx значение br.ue_v()
1032     Если (i == 0)
1034       Записывает в vps.ListOf_hrd_parameters[i].cprms_present_flag значение 1
1036     Иначе
1038       Записывает в vps.ListOf_hrd_parameters[i].cprms_present_flag значение br.GetBits(1)
1040     Если (!vps.ListOf_hrd_parameters[i].hrd_parameter.Parse(br, !!vps.ListOf_hrd_parameters[i].cprms_present_flag, vps.vps_max_sub_layers_minus1))
1042       Возвращает false
1047 Записывает в vps.vps_extension_flag значение br.GetBits(1)
1048 Если (vps.vps_extension_flag)
1050   Цикл с условием — while(br.more_rbsp_data())
1052     Вызывает br.GetBits(1)
1056 Если (!br.rbsp_trailing_bits())
1058   Вызывает UE_LOGF(LogElectraDecoders, Error, "Bad rbsp_trailing_bits in VPS NALU!")
1060 Возвращает true
1061 Операция — #undef RANGE_CHECK_FAILURE
```

<a id="sym-439637"></a>

## ElectraDecodersUtil::MPEG::H265::ParseVideoParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 1064 · function

```
bool ElectraDecodersUtil::MPEG::H265::ParseVideoParameterSet(FVideoParameterSet & OutVideoParameterSet,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

AST · строки 1064–1073

```
1066 Объявляет — TMap<uint32, FVideoParameterSet> vpss;
1067 Если (!ParseVideoParameterSet(vpss, InBitstream, InBitstreamLenInBytes))
1069   Возвращает false
1071 Записывает в OutVideoParameterSet значение vpss.CreateConstIterator().Value()
1072 Возвращает true
```

<a id="sym-439638"></a>

## ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 1075 · function

```
bool ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(FSequenceParameterSet & OutSequenceParameterSet,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

AST · строки 1075–1084

```
1077 Объявляет — TMap<uint32, FSequenceParameterSet> spss;
1078 Если (!ParseSequenceParameterSet(spss, InBitstream, InBitstreamLenInBytes))
1080   Возвращает false
1082 Записывает в OutSequenceParameterSet значение spss.CreateConstIterator().Value()
1083 Возвращает true
```

<a id="sym-439639"></a>

## ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 1086 · function

```
bool ElectraDecodersUtil::MPEG::H265::ParseSequenceParameterSet(TMap<uint32,FSequenceParameterSet> & InOutSequenceParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

AST · строки 1086–1331

```
1088 Операция — #define RANGE_CHECK_FAILURE(expr, elem) \ if (!(expr)) \ { \ UE_LOGF(LogElectraDecoders, Error, "Invalid value for %ls in SPS", elem); \ return false; \ }
1095 Объявляет — TUniquePtr<FRBSP> RBSP(MakeRBSP(InBitstream, InBitstreamLenInBytes));
1096 Объявляет — FBitstreamReaderH265 br(RBSP->Data, RBSP->Size);
1099 Если ((br.GetBits(16) >> 9) != 33)
1101   Вызывает UE_LOGF(LogElectraDecoders, Error, "Not an SPS NALU!")
1102   Возвращает false
1104 Если (br.GetRemainingByteLength() < 4)
1106   Вызывает UE_LOGF(LogElectraDecoders, Error, "Insufficient bytes in bitstream to be an SPS NALU!")
1107   Возвращает false
1110 Объявляет — uint8 temp_sps_video_parameter_set_id = br.GetBits(4);
1111 Объявляет — uint8 temp_sps_max_sub_layers_minus1 = br.GetBits(3);
1112 Вызывает RANGE_CHECK_FAILURE(temp_sps_max_sub_layers_minus1 <= 6, TEXT("sps_max_sub_layers_minus1"))
1113 Объявляет — uint8 temp_sps_temporal_id_nesting_flag = br.GetBits(1);
1114 Объявляет — FProfileTierLevel temp_profile_tier_level;
1115 Если (!temp_profile_tier_level.Parse(br, true, temp_sps_max_sub_layers_minus1))
1117   Возвращает false
1119 Объявляет — uint8 temp_sps_seq_parameter_set_id = br.ue_v();
1120 Вызывает RANGE_CHECK_FAILURE(temp_sps_seq_parameter_set_id <= 15, TEXT("seq_parameter_set_id"))
1122 Объявляет — FSequenceParameterSet* spsPtr = InOutSequenceParameterSets.Find(temp_sps_seq_parameter_set_id);
1123 Если (!spsPtr)
1125   Записывает в spsPtr значение &InOutSequenceParameterSets.Emplace(temp_sps_seq_parameter_set_id)
1126   Вызывает check(spsPtr)
1128 Иначе
1130   Вызывает spsPtr->Reset()
1132 Объявляет — FSequenceParameterSet& sps = *spsPtr;
1133 Записывает в sps.sps_video_parameter_set_id значение temp_sps_video_parameter_set_id
1134 Записывает в sps.sps_max_sub_layers_minus1 значение temp_sps_max_sub_layers_minus1
1135 Записывает в sps.sps_temporal_id_nesting_flag значение temp_sps_temporal_id_nesting_flag
1136 Записывает в sps.profile_tier_level значение temp_profile_tier_level
1137 Записывает в sps.sps_seq_parameter_set_id значение temp_sps_seq_parameter_set_id
1138 Записывает в sps.chroma_format_idc значение br.ue_v()
1139 Вызывает RANGE_CHECK_FAILURE(sps.chroma_format_idc <= 3, TEXT("chroma_format_idc"))
1140 Если (sps.chroma_format_idc == 3)
1142   Записывает в sps.separate_colour_plane_flag значение br.GetBits(1)
1144 Записывает в sps.pic_width_in_luma_samples значение br.ue_v()
1145 Вызывает RANGE_CHECK_FAILURE(sps.pic_width_in_luma_samples != 0, TEXT("pic_width_in_luma_samples"))
1146 Записывает в sps.pic_height_in_luma_samples значение br.ue_v()
1147 Вызывает RANGE_CHECK_FAILURE(sps.pic_height_in_luma_samples != 0, TEXT("pic_height_in_luma_samples"))
1148 Записывает в sps.conformance_window_flag значение br.GetBits(1)
1149 Если (sps.conformance_window_flag)
1151   Записывает в sps.conf_win_left_offset значение br.ue_v()
1152   Записывает в sps.conf_win_right_offset значение br.ue_v()
1153   Записывает в sps.conf_win_top_offset значение br.ue_v()
1154   Записывает в sps.conf_win_bottom_offset значение br.ue_v()
1156 Записывает в sps.bit_depth_luma_minus8 значение br.ue_v()
1157 Вызывает RANGE_CHECK_FAILURE(sps.bit_depth_luma_minus8 <= 8, TEXT("bit_depth_luma_minus8"))
1158 Записывает в sps.bit_depth_chroma_minus8 значение br.ue_v()
1159 Вызывает RANGE_CHECK_FAILURE(sps.bit_depth_chroma_minus8 <= 8, TEXT("bit_depth_chroma_minus8"))
1160 Записывает в sps.log2_max_pic_order_cnt_lsb_minus4 значение br.ue_v()
1161 Вызывает RANGE_CHECK_FAILURE(sps.log2_max_pic_order_cnt_lsb_minus4 <= 12, TEXT("log2_max_pic_order_cnt_lsb_minus4"))
1162 Записывает в sps.sps_sub_layer_ordering_info_present_flag значение br.GetBits(1)
1163 Цикл — for(int32 i=sps.sps_sub_layer_ordering_info_present_flag ? 0 : sps.sps_max_sub_layers_minus1; i<= sps.sps_max_sub_layers_minus1; ++i)
1166   Записывает в sps.sps_max_dec_pic_buffering_minus1[i] значение br.ue_v()
1167   Записывает в sps.sps_max_num_reorder_pics[i] значение br.ue_v()
1168   Вызывает RANGE_CHECK_FAILURE(sps.sps_max_num_reorder_pics[i] <= sps.sps_max_dec_pic_buffering_minus1[i], TEXT("sps_max_num_reorder_pics"))
1169   Вызывает RANGE_CHECK_FAILURE(i==0 ||(sps.sps_max_num_reorder_pics[i] >= sps.sps_max_num_reorder_pics[i-1]), TEXT("sps_max_num_reorder_pics"))
1170   Записывает в sps.sps_max_latency_increase_plus1[i] значение br.ue_v()
1173 Если (!sps.sps_sub_layer_ordering_info_present_flag)
1175   Цикл — for(int32 i=0; i<UE_ARRAY_COUNT(sps.sps_max_dec_pic_buffering_minus1); ++i)
1177     Если (i != sps.sps_max_sub_layers_minus1)
1179       Записывает в sps.sps_max_dec_pic_buffering_minus1[i] значение sps.sps_max_dec_pic_buffering_minus1[sps.sps_max_sub_layers_minus1]
1180       Записывает в sps.sps_max_num_reorder_pics[i] значение sps.sps_max_num_reorder_pics[sps.sps_max_sub_layers_minus1]
1181       Записывает в sps.sps_max_latency_increase_plus1[i] значение sps.sps_max_latency_increase_plus1[sps.sps_max_sub_layers_minus1]
1185 Записывает в sps.log2_min_luma_coding_block_size_minus3 значение br.ue_v()
1186 Объявляет — uint32 MinCbSizeY = 1U << (sps.log2_min_luma_coding_block_size_minus3 + 3);
1187 Вызывает RANGE_CHECK_FAILURE(sps.pic_width_in_luma_samples % MinCbSizeY == 0, TEXT("pic_width_in_luma_samples"))
1188 Вызывает RANGE_CHECK_FAILURE(sps.pic_height_in_luma_samples % MinCbSizeY == 0, TEXT("pic_height_in_luma_samples"))
1189 Записывает в sps.log2_diff_max_min_luma_coding_block_size значение br.ue_v()
1190 Записывает в sps.log2_min_luma_transform_block_size_minus2 значение br.ue_v()
1191 Записывает в sps.log2_diff_max_min_luma_transform_block_size значение br.ue_v()
1192 Записывает в sps.max_transform_hierarchy_depth_inter значение br.ue_v()
1193 Записывает в sps.max_transform_hierarchy_depth_intra значение br.ue_v()
1194 Записывает в sps.scaling_list_enabled_flag значение br.GetBits(1)
1195 Если (sps.scaling_list_enabled_flag)
1197   Записывает в sps.sps_scaling_list_data_present_flag значение br.GetBits(1)
1198   Если (sps.sps_scaling_list_data_present_flag)
1200     Если (!sps.scaling_list_data.Parse(br))
1202       Возвращает false
1205   Иначе
1207     Вызывает sps.scaling_list_data.SetDefaults()
1210 Записывает в sps.amp_enabled_flag значение br.GetBits(1)
1211 Записывает в sps.sample_adaptive_offset_enabled_flag значение br.GetBits(1)
1212 Записывает в sps.pcm_enabled_flag значение br.GetBits(1)
1213 Если (sps.pcm_enabled_flag)
1215   Записывает в sps.pcm_sample_bit_depth_luma_minus1 значение br.GetBits(4)
1216   Записывает в sps.pcm_sample_bit_depth_chroma_minus1 значение br.GetBits(4)
1217   Записывает в sps.log2_min_pcm_luma_coding_block_size_minus3 значение br.ue_v()
1218   Записывает в sps.log2_diff_max_min_pcm_luma_coding_block_size значение br.ue_v()
1219   Записывает в sps.pcm_loop_filter_disabled_flag значение br.GetBits(1)
1221 Записывает в sps.num_short_term_ref_pic_sets значение br.ue_v()
1222 Вызывает RANGE_CHECK_FAILURE(sps.num_short_term_ref_pic_sets <= 64, TEXT("num_short_term_ref_pic_sets"))
1228 Вызывает sps.st_ref_pic_set.SetNum(sps.num_short_term_ref_pic_sets + 1)
1229 Цикл — for(uint32 i=0; i<sps.num_short_term_ref_pic_sets; ++i)
1231   Если (!sps.st_ref_pic_set[i].Parse(br, i, sps.st_ref_pic_set, sps.num_short_term_ref_pic_sets))
1233     Возвращает false
1237 Записывает в sps.long_term_ref_pics_present_flag значение br.GetBits(1)
1238 Если (sps.long_term_ref_pics_present_flag)
1240   Записывает в sps.num_long_term_ref_pics_sps значение br.ue_v()
1241   Вызывает RANGE_CHECK_FAILURE(sps.num_long_term_ref_pics_sps <= 32, TEXT("num_long_term_ref_pics_sps"))
1242   Вызывает sps.long_term_ref_pics.SetNum(sps.num_long_term_ref_pics_sps)
1243   Цикл — for(uint32 i=0; i<sps.num_long_term_ref_pics_sps; ++i)
1245     Записывает в sps.long_term_ref_pics[i].lt_ref_pic_poc_lsb_sps значение br.GetBits(sps.log2_max_pic_order_cnt_lsb_minus4 + 4)
1246     Записывает в sps.long_term_ref_pics[i].used_by_curr_pic_lt_sps_flag значение br.GetBits(1)
1250 Записывает в sps.sps_temporal_mvp_enabled_flag значение br.GetBits(1)
1251 Записывает в sps.strong_intra_smoothing_enabled_flag значение br.GetBits(1)
1252 Записывает в sps.vui_parameters_present_flag значение br.GetBits(1)
1253 Если (sps.vui_parameters_present_flag)
1255   Если (!sps.vui_parameters.Parse(br, sps.sps_max_sub_layers_minus1))
1257     Возвращает false
1261 Записывает в sps.sps_extension_present_flag значение br.GetBits(1)
1262 Если (sps.sps_extension_present_flag)
1264   Записывает в sps.sps_range_extension_flag значение br.GetBits(1)
1265   Записывает в sps.sps_multilayer_extension_flag значение br.GetBits(1)
1266   Записывает в sps.sps_3d_extension_flag значение br.GetBits(1)
1267   Записывает в sps.sps_scc_extension_flag значение br.GetBits(1)
1268   Записывает в sps.sps_extension_4bits значение br.GetBits(4)
1271 Если (sps.sps_range_extension_flag)
1273   Вызывает UE_LOGF(LogElectraDecoders, Error, "Range extensions are not supported")
1274   Возвращает false
1277 Если (sps.sps_multilayer_extension_flag)
1279   Вызывает UE_LOGF(LogElectraDecoders, Error, "Multilayer extensions are not supported")
1280   Возвращает false
1283 Если (sps.sps_3d_extension_flag)
1285   Вызывает UE_LOGF(LogElectraDecoders, Error, "3D extensions are not supported")
1286   Возвращает false
1289 Если (sps.sps_scc_extension_flag)
1291   Вызывает UE_LOGF(LogElectraDecoders, Error, "Screen content coding extensions are not supported")
1292   Возвращает false
1295 Если (sps.sps_extension_4bits)
1297   Цикл с условием — while(br.more_rbsp_data())
1299     Вызывает br.GetBits(1)
1303 Если (!br.rbsp_trailing_bits())
1305   Вызывает UE_LOGF(LogElectraDecoders, Error, "Bad rbsp_trailing_bits in SPS NALU!")
1306   Возвращает false
1310 Записывает в sps.SubWidthC значение (sps.chroma_format_idc==1 || sps.chroma_format_idc==2) && sps.separate_colour_plane_flag==0 ? 2 : 1
1311 Записывает в sps.SubHeightC значение sps.chroma_format_idc==1 && sps.separate_colour_plane_flag==0 ? 2 : 1
1312 Записывает в sps.ChromaArrayType значение sps.separate_colour_plane_flag ? 0 : sps.chroma_format_idc
1313 Записывает в sps.MinCbLog2SizeY значение sps.log2_min_luma_coding_block_size_minus3 + 3
1314 Записывает в sps.CtbLog2SizeY значение sps.MinCbLog2SizeY + sps.log2_diff_max_min_luma_coding_block_size
1315 Записывает в sps.MinCbSizeY значение 1 << sps.MinCbLog2SizeY
1316 Записывает в sps.CtbSizeY значение 1 << sps.CtbLog2SizeY
1317 Записывает в sps.PicWidthInMinCbsY значение sps.pic_width_in_luma_samples / sps.MinCbSizeY
1318 Записывает в sps.PicWidthInCtbsY значение (sps.pic_width_in_luma_samples + sps.CtbSizeY - 1) / sps.CtbSizeY
1319 Записывает в sps.PicHeightInMinCbsY значение sps.pic_height_in_luma_samples / sps.MinCbSizeY
1320 Записывает в sps.PicHeightInCtbsY значение (sps.pic_height_in_luma_samples + sps.CtbSizeY - 1) / sps.CtbSizeY
1321 Записывает в sps.PicSizeInMinCbsY значение sps.PicWidthInMinCbsY * sps.PicHeightInMinCbsY
1322 Записывает в sps.PicSizeInCtbsY значение sps.PicWidthInCtbsY * sps.PicHeightInCtbsY
1323 Записывает в sps.PicSizeInSamplesY значение sps.pic_width_in_luma_samples * sps.pic_height_in_luma_samples
1324 Записывает в sps.PicWidthInSamplesC значение sps.pic_width_in_luma_samples / sps.SubWidthC
1325 Записывает в sps.PicHeightInSamplesC значение sps.pic_height_in_luma_samples / sps.SubHeightC
1326 Записывает в sps.CtbWidthC значение sps.chroma_format_idc == 0 ? 0 : sps.CtbSizeY / sps.SubWidthC
1327 Записывает в sps.CtbHeightC значение sps.chroma_format_idc == 0 ? 0 : sps.CtbSizeY / sps.SubHeightC
1329 Возвращает true
1330 Операция — #undef RANGE_CHECK_FAILURE
```

<a id="sym-439640"></a>

## ElectraDecodersUtil::MPEG::H265::ParsePictureParameterSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 1333 · function

```
bool ElectraDecodersUtil::MPEG::H265::ParsePictureParameterSet(TMap<uint32,FPictureParameterSet> & InOutPictureParameterSets,const TMap<uint32,FSequenceParameterSet> & InSequenceParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

AST · строки 1333–1503

```
1335 Операция — #define RANGE_CHECK_FAILURE(expr, elem) \ if (!(expr)) \ { \ UE_LOGF(LogElectraDecoders, Error, "Invalid value for %ls in PPS", elem); \ return false; \ }
1342 Объявляет — TUniquePtr<FRBSP> RBSP(MakeRBSP(InBitstream, InBitstreamLenInBytes));
1343 Объявляет — FBitstreamReaderH265 br(RBSP->Data, RBSP->Size);
1346 Если ((br.GetBits(16) >> 9) != 34)
1348   Вызывает UE_LOGF(LogElectraDecoders, Error, "Not a PPS NALU!")
1349   Возвращает false
1351 Если (br.GetRemainingByteLength() < 4)
1353   Вызывает UE_LOGF(LogElectraDecoders, Error, "Insufficient bytes in bitstream to be a PPS NALU!")
1354   Возвращает false
1357 Объявляет — uint32 temp_pps_pic_parameter_set_id = br.ue_v();
1358 Вызывает RANGE_CHECK_FAILURE(temp_pps_pic_parameter_set_id <= 63, TEXT("pps_pic_parameter_set_id"))
1360 Объявляет — FPictureParameterSet* ppsPtr = InOutPictureParameterSets.Find(temp_pps_pic_parameter_set_id);
1361 Если (!ppsPtr)
1363   Записывает в ppsPtr значение &InOutPictureParameterSets.Emplace(temp_pps_pic_parameter_set_id)
1364   Вызывает check(ppsPtr)
1366 Иначе
1368   Вызывает ppsPtr->Reset()
1370 Объявляет — FPictureParameterSet& pps = *ppsPtr;
1372 Записывает в pps.pps_pic_parameter_set_id значение temp_pps_pic_parameter_set_id
1373 Записывает в pps.pps_seq_parameter_set_id значение br.ue_v()
1374 Вызывает RANGE_CHECK_FAILURE(pps.pps_seq_parameter_set_id <= 15, TEXT("pps_seq_parameter_set_id"))
1375 Записывает в pps.dependent_slice_segments_enabled_flag значение br.GetBits(1)
1376 Записывает в pps.output_flag_present_flag значение br.GetBits(1)
1377 Записывает в pps.num_extra_slice_header_bits значение br.GetBits(3)
1379 Записывает в pps.sign_data_hiding_enabled_flag значение br.GetBits(1)
1380 Записывает в pps.cabac_init_present_flag значение br.GetBits(1)
1381 Записывает в pps.num_ref_idx_l0_default_active_minus1 значение br.ue_v()
1382 Вызывает RANGE_CHECK_FAILURE(pps.num_ref_idx_l0_default_active_minus1 <= 14, TEXT("num_ref_idx_l0_default_active_minus1"))
1383 Записывает в pps.num_ref_idx_l1_default_active_minus1 значение br.ue_v()
1384 Вызывает RANGE_CHECK_FAILURE(pps.num_ref_idx_l1_default_active_minus1 <= 14, TEXT("num_ref_idx_l1_default_active_minus1"))
1385 Записывает в pps.init_qp_minus26 значение br.se_v()
1386 Вызывает RANGE_CHECK_FAILURE(pps.init_qp_minus26 >= -26 && pps.init_qp_minus26 <= 25, TEXT("init_qp_minus26"))
1387 Записывает в pps.constrained_intra_pred_flag значение br.GetBits(1)
1388 Записывает в pps.transform_skip_enabled_flag значение br.GetBits(1)
1389 Записывает в pps.cu_qp_delta_enabled_flag значение br.GetBits(1)
1390 Если (pps.cu_qp_delta_enabled_flag)
1392   Записывает в pps.diff_cu_qp_delta_depth значение br.ue_v()
1394 Записывает в pps.pps_cb_qp_offset значение br.se_v()
1395 Вызывает RANGE_CHECK_FAILURE(pps.pps_cb_qp_offset >= -12 && pps.pps_cb_qp_offset <= 12, TEXT("pps_cb_qp_offset"))
1396 Записывает в pps.pps_cr_qp_offset значение br.se_v()
1397 Вызывает RANGE_CHECK_FAILURE(pps.pps_cr_qp_offset >= -12 && pps.pps_cr_qp_offset <= 12, TEXT("pps_cr_qp_offset"))
1398 Записывает в pps.pps_slice_chroma_qp_offsets_present_flag значение br.GetBits(1)
1399 Записывает в pps.weighted_pred_flag значение br.GetBits(1)
1400 Записывает в pps.weighted_bipred_flag значение br.GetBits(1)
1401 Записывает в pps.transquant_bypass_enabled_flag значение br.GetBits(1)
1402 Записывает в pps.tiles_enabled_flag значение br.GetBits(1)
1403 Записывает в pps.entropy_coding_sync_enabled_flag значение br.GetBits(1)
1404 Если (pps.tiles_enabled_flag)
1406   Записывает в pps.num_tile_columns_minus1 значение br.ue_v()
1407   Записывает в pps.num_tile_rows_minus1 значение br.ue_v()
1408   Вызывает RANGE_CHECK_FAILURE(pps.num_tile_columns_minus1 + pps.num_tile_rows_minus1 > 0, TEXT("num_tile_columns_minus1 + num_tile_rows_minus1"))
1409   Записывает в pps.uniform_spacing_flag значение br.GetBits(1)
1410   Если (!pps.uniform_spacing_flag)
1412     Вызывает pps.column_width_minus1.SetNum(pps.num_tile_columns_minus1)
1413     Цикл — for(uint32 i=0; i<pps.num_tile_columns_minus1; ++i)
1415       Записывает в pps.column_width_minus1[i] значение br.ue_v()
1417     Вызывает pps.row_height_minus1.SetNum(pps.num_tile_rows_minus1)
1418     Цикл — for(uint32 i=0; i<pps.num_tile_rows_minus1; ++i)
1420       Записывает в pps.row_height_minus1[i] значение br.ue_v()
1423   Записывает в pps.loop_filter_across_tiles_enabled_flag значение br.GetBits(1)
1425 Записывает в pps.pps_loop_filter_across_slices_enabled_flag значение br.GetBits(1)
1426 Записывает в pps.deblocking_filter_control_present_flag значение br.GetBits(1)
1427 Если (pps.deblocking_filter_control_present_flag)
1429   Записывает в pps.deblocking_filter_override_enabled_flag значение br.GetBits(1)
1430   Записывает в pps.pps_deblocking_filter_disabled_flag значение br.GetBits(1)
1431   Если (!pps.pps_deblocking_filter_disabled_flag)
1433     Записывает в pps.pps_beta_offset_div2 значение br.se_v()
1434     Вызывает RANGE_CHECK_FAILURE(pps.pps_beta_offset_div2 >= -6 && pps.pps_beta_offset_div2 <= 6, TEXT("pps_beta_offset_div2"))
1435     Записывает в pps.pps_tc_offset_div2 значение br.se_v()
1436     Вызывает RANGE_CHECK_FAILURE(pps.pps_tc_offset_div2 >= -6 && pps.pps_tc_offset_div2 <= 6, TEXT("pps_tc_offset_div2"))
1439 Записывает в pps.pps_scaling_list_data_present_flag значение br.GetBits(1)
1440 Если (pps.pps_scaling_list_data_present_flag)
1442   Если (!pps.scaling_list_data.Parse(br))
1444     Возвращает false
1447 Записывает в pps.lists_modification_present_flag значение br.GetBits(1)
1448 Записывает в pps.log2_parallel_merge_level_minus2 значение br.ue_v()
1450 Записывает в pps.slice_segment_header_extension_present_flag значение br.GetBits(1)
1451 Записывает в pps.pps_extension_present_flag значение br.GetBits(1)
1452 Если (pps.pps_extension_present_flag)
1454   Записывает в pps.pps_range_extension_flag значение br.GetBits(1)
1455   Записывает в pps.pps_multilayer_extension_flag значение br.GetBits(1)
1456   Записывает в pps.pps_3d_extension_flag значение br.GetBits(1)
1457   Записывает в pps.pps_scc_extension_flag значение br.GetBits(1)
1458   Записывает в pps.pps_extension_4bits значение br.GetBits(4)
1461 Если (pps.pps_range_extension_flag)
1463   Если (!pps.pps_range_extension.Parse(br))
1465     Возвращает false
1468 Если (pps.pps_multilayer_extension_flag)
1470   Если (!pps.pps_multilayer_extension.Parse(br))
1472     Возвращает false
1475 Если (pps.pps_3d_extension_flag)
1477   Если (!pps.pps_3d_extension.Parse(br))
1479     Возвращает false
1482 Если (pps.pps_scc_extension_flag)
1484   Если (!pps.pps_scc_extension.Parse(br))
1486     Возвращает false
1489 Если (pps.pps_extension_4bits)
1491   Цикл с условием — while(br.more_rbsp_data())
1493     Объявляет — uint8 pps_extension_data_flag = br.GetBits(1);
1496 Если (!br.rbsp_trailing_bits())
1498   Вызывает UE_LOGF(LogElectraDecoders, Error, "Bad rbsp_trailing_bits in PPS NALU!")
1499   Возвращает false
1501 Возвращает true
1502 Операция — #undef RANGE_CHECK_FAILURE
```

<a id="sym-439641"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSRangeExtension::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 1505 · function

```
bool ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSRangeExtension::Parse(FBitstreamReaderH265 & br)
```

Границы Ctags · строки 1505–1509

```
1507 Вызывает UE_LOGF(LogElectraDecoders, Error, "Range extension is not supported")
1508 Возвращает false
```

<a id="sym-439642"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSMultilayerExtension::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 1511 · function

```
bool ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSMultilayerExtension::Parse(FBitstreamReaderH265 & br)
```

Границы Ctags · строки 1511–1580

```
1513 Вызывает UE_LOGF(LogElectraDecoders, Error, "Multilayer extension is not supported")
1514 Возвращает false
```

<a id="sym-439643"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPS3DExtension::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 1582 · function

```
bool ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPS3DExtension::Parse(FBitstreamReaderH265 & br)
```

Границы Ctags · строки 1582–1586

```
1584 Вызывает UE_LOGF(LogElectraDecoders, Error, "3D extension is not supported")
1585 Возвращает false
```

<a id="sym-439644"></a>

## ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSSCCExtension::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 1588 · function

```
bool ElectraDecodersUtil::MPEG::H265::FPictureParameterSet::FPPSSCCExtension::Parse(FBitstreamReaderH265 & br)
```

Границы Ctags · строки 1588–1592

```
1590 Вызывает UE_LOGF(LogElectraDecoders, Error, "SCC extension is not supported")
1591 Возвращает false
```

<a id="sym-439645"></a>

## ElectraDecodersUtil::MPEG::H265::ParseSliceHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 1594 · function

```
bool ElectraDecodersUtil::MPEG::H265::ParseSliceHeader(TUniquePtr<FRBSP> & OutRBSP,FBitstreamReaderH265 & OutRBSPReader,FSliceSegmentHeader & OutSlice,const TMap<uint32,FVideoParameterSet> & InVideoParameterSets,const TMap<uint32,FSequenceParameterSet> & InSequenceParameterSets,const TMap<uint32,FPictureParameterSet> & InPictureParameterSets,const uint8 * InBitstream,uint64 InBitstreamLenInBytes)
```

AST · строки 1594–2026

```
1596 Операция — #define RANGE_CHECK_FAILURE(expr, elem) \ if (!(expr)) \ { \ UE_LOGF(LogElectraDecoders, Error, "Invalid value for %ls in slice_segment_header", elem); \ return false; \ }
1603 Записывает в OutRBSP значение MakeRBSP(InBitstream, InBitstreamLenInBytes)
1604 Вызывает OutRBSPReader.SetData(OutRBSP->Data, OutRBSP->Size)
1605 Объявляет — FBitstreamReaderH265& br(OutRBSPReader);
1607 Если (br.GetBits(1))
1609   Вызывает RANGE_CHECK_FAILURE(false, TEXT("forbidden_zero_bit"))
1611 Объявляет — uint32 nal_unit_type = br.GetBits(6);
1612 Объявляет — uint32 nuh_layer_id = br.GetBits(6);
1613 Объявляет — uint32 nuh_temporal_id_plus1 = br.GetBits(3);
1616 Если (!((nal_unit_type >= 0 && nal_unit_type <= 9) || (nal_unit_type >= 16 && nal_unit_type <= 21)))
1618   Вызывает UE_LOGF(LogElectraDecoders, Error, "Not a supported slice type (%d)!", nal_unit_type)
1619   Возвращает false
1623 Объявляет — bool bIsSLNR = nal_unit_type == 0/*TRAIL_N*/ || nal_unit_type == 2/*TSA_N*/ || nal_unit_type == 4/*STSA_N*/ || nal_unit_type == 6/*RADL_N*/ || nal_unit_type == 8/*RASL_N*/ || nal_unit_type == 12/*RSV_VCL_N12*/ || nal_unit_type == 14/*RSV_VCL_N14*/;
1624 Объявляет — bool bIsIRAP = nal_unit_type >= 16 && nal_unit_type <= 23;
1625 Объявляет — bool bIsBLA = nal_unit_type >= 16 && nal_unit_type <= 18;
1626 Объявляет — bool bIsIDR = nal_unit_type == 19 || nal_unit_type == 20;
1627 Объявляет — bool bIsCRA = nal_unit_type == 21;
1628 Объявляет — bool bIsReferenceNalu = (nal_unit_type <= 15 && (nal_unit_type & 1) != 0) || (nal_unit_type >= 16 && nal_unit_type <= 23);
1630 Записывает в OutSlice.first_slice_segment_in_pic_flag значение br.GetBits(1)
1631 Если (bIsIRAP)
1633   Записывает в OutSlice.no_output_of_prior_pics_flag значение br.GetBits(1)
1635 Записывает в OutSlice.slice_pic_parameter_set_id значение br.ue_v()
1636 Вызывает RANGE_CHECK_FAILURE(OutSlice.slice_pic_parameter_set_id <= 63, TEXT("slice_pic_parameter_set_id"))
1638 Объявляет — const FPictureParameterSet* ppsPtr = InPictureParameterSets.Find(OutSlice.slice_pic_parameter_set_id);
1639 Если (!ppsPtr)
1641   Вызывает UE_LOGF(LogElectraDecoders, Error, "Reference picture parameter set not found!")
1642   Возвращает false
1644 Объявляет — const FPictureParameterSet& pps = *ppsPtr;
1646 Объявляет — const FSequenceParameterSet* spsPtr = InSequenceParameterSets.Find(pps.pps_seq_parameter_set_id);
1647 Если (!spsPtr)
1649   Вызывает UE_LOGF(LogElectraDecoders, Error, "Reference sequence parameter set not found!")
1650   Возвращает false
1652 Объявляет — const FSequenceParameterSet& sps = *spsPtr;
1655 Записывает в OutSlice.NumBitsForPOCValues значение sps.log2_max_pic_order_cnt_lsb_minus4 + 4
1656 Записывает в OutSlice.NalUnitType значение nal_unit_type
1657 Записывает в OutSlice.NuhLayerId значение nuh_layer_id
1658 Записывает в OutSlice.NuhTemporalIdPlus1 значение nuh_temporal_id_plus1
1659 Записывает в OutSlice.bIsIDR значение bIsIDR
1660 Записывает в OutSlice.bIsCRA значение bIsCRA
1661 Записывает в OutSlice.bIsIRAP значение bIsIRAP
1662 Записывает в OutSlice.bIsBLA значение bIsBLA
1663 Записывает в OutSlice.bIsReferenceNalu значение bIsReferenceNalu
1664 Записывает в OutSlice.bIsSLNR значение bIsSLNR
1665 Записывает в OutSlice.CurrRpsIdx значение sps.num_short_term_ref_pic_sets
1666 Записывает в OutSlice.HighestTid значение sps.sps_max_sub_layers_minus1
1667 Записывает в OutSlice.sps_max_num_reorder_pics_HighestTid значение sps.sps_max_num_reorder_pics[OutSlice.HighestTid]
1668 Записывает в OutSlice.sps_max_latency_increase_plus1_HighestTid значение sps.sps_max_latency_increase_plus1[OutSlice.HighestTid]
1669 Записывает в OutSlice.sps_max_dec_pic_buffering_minus1_HighestTid значение sps.sps_max_dec_pic_buffering_minus1[OutSlice.HighestTid]
1670 Записывает в OutSlice.SPSLongTermRefPicsPresentFlag значение !!sps.long_term_ref_pics_present_flag
1671 Записывает в OutSlice.SPSLongTermRefPics значение sps.long_term_ref_pics
1673 Записывает в OutSlice.slice_deblocking_filter_disabled_flag значение pps.pps_deblocking_filter_disabled_flag
1674 Записывает в OutSlice.slice_beta_offset_div2 значение pps.pps_beta_offset_div2
1675 Записывает в OutSlice.slice_tc_offset_div2 значение pps.pps_tc_offset_div2
1676 Записывает в OutSlice.slice_loop_filter_across_slices_enabled_flag значение pps.pps_loop_filter_across_slices_enabled_flag
1678 Если (!OutSlice.first_slice_segment_in_pic_flag)
1680   Если (pps.dependent_slice_segments_enabled_flag)
1682     Записывает в OutSlice.dependent_slice_segment_flag значение br.GetBits(1)
1684   Объявляет — const uint32 NumBits = FMath::CeilLogTwo(sps.PicSizeInCtbsY);
1685   Записывает в OutSlice.slice_segment_address значение br.GetBits(NumBits)
1687 Если (!OutSlice.dependent_slice_segment_flag)
1689   Цикл — for(uint32 i=0; i<pps.num_extra_slice_header_bits; ++i)
1691     Вызывает br.SkipBits(1)
1693   Записывает в OutSlice.slice_type значение br.ue_v()
1694   Вызывает RANGE_CHECK_FAILURE(OutSlice.slice_type <= 2, TEXT("slice_type"))
1695   Если (pps.output_flag_present_flag)
1697     Записывает в OutSlice.pic_output_flag значение br.GetBits(1)
1699   Если (sps.separate_colour_plane_flag)
1701     Записывает в OutSlice.colour_plane_id значение br.GetBits(2)
1703   Если (!bIsIDR)
1705     Записывает в OutSlice.slice_pic_order_cnt_lsb значение br.GetBits(OutSlice.NumBitsForPOCValues)
1706     Записывает в OutSlice.short_term_ref_pic_set_sps_flag значение br.GetBits(1)
1707     Объявляет — uint64 NumBitsRemainingBefore = br.GetRemainingBits();
1708     Если (!OutSlice.short_term_ref_pic_set_sps_flag)
1710       Если (!OutSlice.st_ref_pic_set.Parse(br, sps.num_short_term_ref_pic_sets, sps.st_ref_pic_set, sps.num_short_term_ref_pic_sets))
1712         Возвращает false
1715     Иначе
1715       Если (sps.num_short_term_ref_pic_sets)
1717         Объявляет — const uint32 NumBits = FMath::CeilLogTwo(sps.num_short_term_ref_pic_sets);
1718         Записывает в OutSlice.short_term_ref_pic_set_idx значение br.GetBits(NumBits)
1719         Вызывает RANGE_CHECK_FAILURE((int32)OutSlice.short_term_ref_pic_set_idx < sps.num_short_term_ref_pic_sets, TEXT("short_term_ref_pic_set_idx"))
1720         Записывает в OutSlice.st_ref_pic_set значение sps.st_ref_pic_set[OutSlice.short_term_ref_pic_set_idx]
1722       Иначе
1724         Вызывает RANGE_CHECK_FAILURE(false, TEXT("sps.num_short_term_ref_pic_sets is 0"))
1726     Объявляет — uint64 NumBitsRemainingAfter = br.GetRemainingBits();
1727     Записывает в OutSlice.NumBitsForShortTermRefs значение NumBitsRemainingBefore - NumBitsRemainingAfter
1730     Если (OutSlice.short_term_ref_pic_set_sps_flag)
1732       Записывает в OutSlice.CurrRpsIdx значение OutSlice.short_term_ref_pic_set_idx
1735     Записывает в NumBitsRemainingBefore значение NumBitsRemainingAfter
1736     Если (sps.long_term_ref_pics_present_flag)
1738       Объявляет — const uint32 NumBits = FMath::CeilLogTwo(sps.num_long_term_ref_pics_sps);
1739       Если (sps.num_long_term_ref_pics_sps > 0)
1741         Записывает в OutSlice.num_long_term_sps значение br.ue_v()
1742         Вызывает RANGE_CHECK_FAILURE(OutSlice.num_long_term_sps <= sps.num_long_term_ref_pics_sps, TEXT("num_long_term_sps"))
1744       Записывает в OutSlice.num_long_term_pics значение br.ue_v()
1745       Вызывает OutSlice.long_term_ref.SetNum(OutSlice.num_long_term_sps + OutSlice.num_long_term_pics)
1746       Цикл — for(uint32 i=0; i<OutSlice.num_long_term_sps + OutSlice.num_long_term_pics; ++i)
1748         Если (i < OutSlice.num_long_term_sps)
1750           Если (sps.num_long_term_ref_pics_sps > 1)
1752             Записывает в OutSlice.long_term_ref[i].lt_idx_sps значение br.GetBits(NumBits)
1753             Вызывает RANGE_CHECK_FAILURE(OutSlice.long_term_ref[i].lt_idx_sps <= sps.num_long_term_ref_pics_sps, TEXT("lt_idx_sps"))
1756         Иначе
1758           Записывает в OutSlice.long_term_ref[i].poc_lsb_lt значение br.GetBits(OutSlice.NumBitsForPOCValues)
1759           Записывает в OutSlice.long_term_ref[i].used_by_curr_pic_lt_flag значение br.GetBits(1)
1761         Записывает в OutSlice.long_term_ref[i].delta_poc_msb_present_flag значение br.GetBits(1)
1762         Если (OutSlice.long_term_ref[i].delta_poc_msb_present_flag)
1764           Записывает в OutSlice.long_term_ref[i].delta_poc_msb_cycle_lt значение br.ue_v()
1768     Записывает в NumBitsRemainingAfter значение br.GetRemainingBits()
1769     Записывает в OutSlice.NumBitsForLongTermRefs значение NumBitsRemainingBefore - NumBitsRemainingAfter
1771     Если (sps.sps_temporal_mvp_enabled_flag)
1773       Записывает в OutSlice.slice_temporal_mvp_enabled_flag значение br.GetBits(1)
1777   Если (sps.sample_adaptive_offset_enabled_flag)
1779     Записывает в OutSlice.slice_sao_luma_flag значение br.GetBits(1)
1780     Если (sps.ChromaArrayType != 0)
1782       Записывает в OutSlice.slice_sao_chroma_flag значение br.GetBits(1)
1785   Если (OutSlice.slice_type == 0 /*B*/ || OutSlice.slice_type == 1 /*P*/)
1787     Записывает в OutSlice.num_ref_idx_l0_active_minus1 значение pps.num_ref_idx_l0_default_active_minus1
1788     Записывает в OutSlice.num_ref_idx_l1_active_minus1 значение pps.num_ref_idx_l1_default_active_minus1
1789     Записывает в OutSlice.num_ref_idx_active_override_flag значение br.GetBits(1)
1790     Если (OutSlice.num_ref_idx_active_override_flag)
1792       Записывает в OutSlice.num_ref_idx_l0_active_minus1 значение br.ue_v()
1793       Вызывает RANGE_CHECK_FAILURE(OutSlice.num_ref_idx_l0_active_minus1 <= 14, TEXT("num_ref_idx_l0_active_minus1"))
1794       Если (OutSlice.slice_type == 0 /*B*/)
1796         Записывает в OutSlice.num_ref_idx_l1_active_minus1 значение br.ue_v()
1797         Вызывает RANGE_CHECK_FAILURE(OutSlice.num_ref_idx_l1_active_minus1 <= 14, TEXT("num_ref_idx_l1_active_minus1"))
1800     Если (pps.lists_modification_present_flag)
1802       Объявляет — int32 NumPicTotalCurr = 0;
1803       Цикл — for(uint32 i=0,iMax=OutSlice.st_ref_pic_set.NumDeltaPocs(); i<iMax; ++i)
1805         Обновляет NumPicTotalCurr операцией += с OutSlice.st_ref_pic_set.used_by_curr_pic_flag[i]
1807       Цикл — for(int32 i=0; i<OutSlice.long_term_ref.Num(); ++i)
1809         Обновляет NumPicTotalCurr операцией += с OutSlice.long_term_ref[i].used_by_curr_pic_lt_flag
1811       Если (pps.pps_scc_extension_flag && pps.pps_scc_extension.pps_curr_pic_ref_enabled_flag)
1813         Операция — ++NumPicTotalCurr
1815       Если (NumPicTotalCurr > 1)
1817         Объявляет — const uint32 NumBits = FMath::CeilLogTwo(NumPicTotalCurr);
1818         Объявляет — uint8 ref_pic_list_modification_flag_l0 = br.GetBits(1);
1819         Если (ref_pic_list_modification_flag_l0)
1821           Вызывает OutSlice.ref_pic_lists_modification.list_entry_l0.SetNumUninitialized(OutSlice.num_ref_idx_l0_active_minus1 + 1)
1822           Цикл — for(uint32 i=0; i<=OutSlice.num_ref_idx_l0_active_minus1; ++i)
1824             Записывает в OutSlice.ref_pic_lists_modification.list_entry_l0[i] значение br.GetBits(NumBits)
1827         Если (OutSlice.slice_type == 0 /*B*/)
1829           Объявляет — uint8 ref_pic_list_modification_flag_l1 = br.GetBits(1);
1830           Если (ref_pic_list_modification_flag_l1)
1832             Вызывает OutSlice.ref_pic_lists_modification.list_entry_l1.SetNumUninitialized(OutSlice.num_ref_idx_l1_active_minus1 + 1)
1833             Цикл — for(uint32 i=0; i<=OutSlice.num_ref_idx_l1_active_minus1; ++i)
1835               Записывает в OutSlice.ref_pic_lists_modification.list_entry_l1[i] значение br.GetBits(NumBits)
1842     Если (OutSlice.slice_type == 0 /*B*/)
1844       Записывает в OutSlice.mvd_l1_zero_flag значение br.GetBits(1)
1846     Если (pps.cabac_init_present_flag)
1848       Записывает в OutSlice.cabac_init_flag значение br.GetBits(1)
1850     Если (OutSlice.slice_temporal_mvp_enabled_flag)
1852       Если (OutSlice.slice_type == 0 /*B*/)
1854         Записывает в OutSlice.collocated_from_l0_flag значение br.GetBits(1)
1856       Если ((OutSlice.collocated_from_l0_flag && OutSlice.num_ref_idx_l0_active_minus1 > 0) || (!OutSlice.collocated_from_l0_flag && OutSlice.num_ref_idx_l1_active_minus1 > 0))
1859         Записывает в OutSlice.collocated_ref_idx значение br.ue_v()
1860         Если (OutSlice.slice_type == 1 || (OutSlice.slice_type == 0 && OutSlice.collocated_from_l0_flag))
1862           Вызывает RANGE_CHECK_FAILURE(OutSlice.collocated_ref_idx <= OutSlice.num_ref_idx_l0_active_minus1, TEXT("collocated_ref_idx"))
1864         Иначе
1864           Если (OutSlice.slice_type == 0 && !OutSlice.collocated_from_l0_flag)
1866             Вызывает RANGE_CHECK_FAILURE(OutSlice.collocated_ref_idx <= OutSlice.num_ref_idx_l1_active_minus1, TEXT("collocated_ref_idx"))
1871     Если ((pps.weighted_pred_flag && OutSlice.slice_type == 1) || (pps.weighted_bipred_flag && OutSlice.slice_type == 0))
1874       Объявляет — auto HasExplicitValue = [](uint32 InI) -> bool { // FIXME: P-slice: if( ( pic_layer_id( RefPicList0[ i ] ) != nuh_layer_id ) || ( PicOrderCnt(RefPicList0[ i ]) != PicOrderCnt( CurrPic ) ) ) // B-Slice: if( ( pic_layer_id( RefPicList0[ i ] ) != nuh_layer_id ) || ( PicOrderCnt(RefPicList1[ i ]) != PicOrderCnt( CurrPic ) ) ) return true; };
1880       Записывает в OutSlice.pred_weight_table.luma_log2_weight_denom значение br.ue_v()
1881       Вызывает RANGE_CHECK_FAILURE(OutSlice.pred_weight_table.luma_log2_weight_denom <= 7, TEXT("luma_log2_weight_denom"))
1882       Записывает в OutSlice.pred_weight_table.delta_chroma_log2_weight_denom значение sps.ChromaArrayType != 0 ? br.se_v() : 0
1883       Объявляет — const int32 ChromaLog2WeightDenom = (int32)OutSlice.pred_weight_table.luma_log2_weight_denom + OutSlice.pred_weight_table.delta_chroma_log2_weight_denom;
1884       Вызывает RANGE_CHECK_FAILURE(ChromaLog2WeightDenom >= 0 && ChromaLog2WeightDenom <= 7, TEXT("luma_log2_weight_denom + delta_chroma_log2_weight_denom"))
1885       Объявляет — const int32 default_delta_luma_weight_lX = 1 << OutSlice.pred_weight_table.luma_log2_weight_denom;
1886       Объявляет — const int32 default_delta_chroma_weight_lX = 1 << ChromaLog2WeightDenom;
1887       Цикл — for(uint32 nList=0, nListMax=OutSlice.slice_type==0/*B*/?2:1; nList<nListMax; ++nList)
1889         Объявляет — uint32 num_ref_idx_lX_active_minus1 = nList == 0 ? OutSlice.num_ref_idx_l0_active_minus1 : OutSlice.num_ref_idx_l1_active_minus1;
1892         Цикл — for(uint32 i=0; i<=num_ref_idx_lX_active_minus1; ++i)
1894           Записывает в OutSlice.pred_weight_table.delta_luma_weight_lX[nList][i] значение default_delta_luma_weight_lX
1895           Цикл — for(uint32 j=0; j<2; ++j)
1897             Записывает в OutSlice.pred_weight_table.delta_chroma_weight_lX[nList][i][j] значение default_delta_chroma_weight_lX
1901         Цикл — for(uint32 i=0; i<=num_ref_idx_lX_active_minus1; ++i)
1903           Если (HasExplicitValue(i))
1905             Записывает в OutSlice.pred_weight_table.luma_weight_lX_flag[nList][i] значение br.GetBits(1)
1908         Если (sps.ChromaArrayType != 0)
1910           Цикл — for(uint32 i=0; i<=num_ref_idx_lX_active_minus1; ++i)
1912             Если (HasExplicitValue(i))
1914               Записывает в OutSlice.pred_weight_table.chroma_weight_lX_flag[nList][i] значение br.GetBits(1)
1918         Цикл — for(uint32 i=0; i<=num_ref_idx_lX_active_minus1; ++i)
1920           Если (OutSlice.pred_weight_table.luma_weight_lX_flag[nList][i])
1922             Записывает в OutSlice.pred_weight_table.delta_luma_weight_lX[nList][i] значение br.se_v()
1923             Записывает в OutSlice.pred_weight_table.luma_offset_lX[nList][i] значение br.se_v()
1925           Если (OutSlice.pred_weight_table.chroma_weight_lX_flag[nList][i])
1927             Цикл — for(uint32 j=0; j<2; ++j)
1929               Записывает в OutSlice.pred_weight_table.delta_chroma_weight_lX[nList][i][j] значение br.se_v()
1930               Записывает в OutSlice.pred_weight_table.delta_chroma_offset_lX[nList][i][j] значение br.se_v()
1937     Записывает в OutSlice.five_minus_max_num_merge_cand значение br.ue_v()
1938     Вызывает RANGE_CHECK_FAILURE(OutSlice.five_minus_max_num_merge_cand <= 4, TEXT("five_minus_max_num_merge_cand"))
1940     Если (sps.sps_scc_extension.motion_vector_resolution_control_idc == 2)
1942       Записывает в OutSlice.use_integer_mv_flag значение br.GetBits(1)
1944     Иначе
1946       Записывает в OutSlice.use_integer_mv_flag значение sps.sps_scc_extension.motion_vector_resolution_control_idc ? 1 : 0
1950   Записывает в OutSlice.slice_qp_delta значение br.se_v()
1951   Если (pps.pps_slice_chroma_qp_offsets_present_flag)
1953     Записывает в OutSlice.slice_cb_qp_offset значение br.se_v()
1954     Вызывает RANGE_CHECK_FAILURE(OutSlice.slice_cb_qp_offset >= -12 && OutSlice.slice_cb_qp_offset <= 12, TEXT("slice_cb_qp_offset"))
1955     Записывает в OutSlice.slice_cr_qp_offset значение br.se_v()
1956     Вызывает RANGE_CHECK_FAILURE(OutSlice.slice_cr_qp_offset >= -12 && OutSlice.slice_cr_qp_offset <= 12, TEXT("slice_cr_qp_offset"))
1957     Вызывает RANGE_CHECK_FAILURE(pps.pps_cb_qp_offset + OutSlice.slice_cb_qp_offset >= -12 && pps.pps_cb_qp_offset + OutSlice.slice_cb_qp_offset <= 12, TEXT("pps_cb_qp_offset + slice_cb_qp_offset"))
1958     Вызывает RANGE_CHECK_FAILURE(pps.pps_cr_qp_offset + OutSlice.slice_cr_qp_offset >= -12 && pps.pps_cr_qp_offset + OutSlice.slice_cr_qp_offset <= 12, TEXT("pps_cr_qp_offset + slice_cr_qp_offset"))
1960   Если (pps.pps_scc_extension.pps_slice_act_qp_offsets_present_flag)
1962     Записывает в OutSlice.slice_act_y_qp_offset значение br.se_v()
1963     Вызывает RANGE_CHECK_FAILURE(OutSlice.slice_act_y_qp_offset >= -12 && OutSlice.slice_act_y_qp_offset <= 12, TEXT("slice_act_y_qp_offset"))
1964     Записывает в OutSlice.slice_act_cb_qp_offset значение br.se_v()
1965     Вызывает RANGE_CHECK_FAILURE(OutSlice.slice_act_cb_qp_offset >= -12 && OutSlice.slice_act_cb_qp_offset <= 12, TEXT("slice_act_cb_qp_offset"))
1966     Записывает в OutSlice.slice_act_cr_qp_offset значение br.se_v()
1967     Вызывает RANGE_CHECK_FAILURE(OutSlice.slice_act_cr_qp_offset >= -12 && OutSlice.slice_act_cr_qp_offset <= 12, TEXT("slice_act_cr_qp_offset"))
1969   Если (pps.pps_range_extension.chroma_qp_offset_list_enabled_flag)
1971     Записывает в OutSlice.cu_chroma_qp_offset_enabled_flag значение br.GetBits(1)
1973   Если (pps.deblocking_filter_override_enabled_flag)
1975     Записывает в OutSlice.deblocking_filter_override_flag значение br.GetBits(1)
1977   Если (OutSlice.deblocking_filter_override_flag)
1979     Записывает в OutSlice.slice_deblocking_filter_disabled_flag значение br.GetBits(1)
1980     Если (!OutSlice.slice_deblocking_filter_disabled_flag)
1982       Записывает в OutSlice.slice_beta_offset_div2 значение br.se_v()
1983       Вызывает RANGE_CHECK_FAILURE(OutSlice.slice_beta_offset_div2 >= -6 && OutSlice.slice_beta_offset_div2 <= 6, TEXT("slice_beta_offset_div2"))
1984       Записывает в OutSlice.slice_tc_offset_div2 значение br.se_v()
1985       Вызывает RANGE_CHECK_FAILURE(OutSlice.slice_tc_offset_div2 >= -6 && OutSlice.slice_tc_offset_div2 <= 6, TEXT("slice_tc_offset_div2"))
1988   Если (pps.pps_loop_filter_across_slices_enabled_flag && (OutSlice.slice_sao_luma_flag || OutSlice.slice_sao_chroma_flag || !OutSlice.slice_deblocking_filter_disabled_flag))
1990     Записывает в OutSlice.slice_loop_filter_across_slices_enabled_flag значение br.GetBits(1)
1994 Если (pps.tiles_enabled_flag || pps.entropy_coding_sync_enabled_flag)
1996   Записывает в OutSlice.num_entry_point_offsets значение br.ue_v()
1997   Если (OutSlice.num_entry_point_offsets > 0)
1999     Записывает в OutSlice.offset_len_minus1 значение br.ue_v()
2000     Вызывает RANGE_CHECK_FAILURE(OutSlice.offset_len_minus1 <= 31, TEXT("offset_len_minus1"))
2001     Вызывает OutSlice.entry_point_offset_minus1.SetNumUninitialized(OutSlice.num_entry_point_offsets)
2002     Цикл — for(uint32 i=0; i<OutSlice.num_entry_point_offsets; ++i)
2004       Записывает в OutSlice.entry_point_offset_minus1[i] значение br.GetBits(OutSlice.offset_len_minus1 + 1)
2009 Если (pps.slice_segment_header_extension_present_flag)
2011   Объявляет — uint32 slice_segment_header_extension_length = br.ue_v();
2012   Вызывает RANGE_CHECK_FAILURE(slice_segment_header_extension_length <= 256, TEXT("slice_segment_header_extension_length"))
2013   Цикл — for(uint32 i=0; i<slice_segment_header_extension_length; ++i)
2015     Вызывает br.SkipBits(8)
2019 Если (!br.byte_alignment())
2021   Вызывает UE_LOGF(LogElectraDecoders, Error, "Bad byte_alignment in slice_segment_header!")
2022   Возвращает false
2024 Возвращает true
2025 Операция — #undef RANGE_CHECK_FAILURE
```

<a id="sym-439646"></a>

## ElectraDecodersUtil::MPEG::H265::ParseSliceHeader::__anon28331dc50102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 1875 · function

```
bool ElectraDecodersUtil::MPEG::H265::ParseSliceHeader::__anon28331dc50102(uint32 InI)
```

Лямбда AST · строки 1875–1879

```
1874 Захват лямбды — []
1878 Возвращает true
```

<a id="sym-439647"></a>

## ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::Update

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2028 · function

```
void ElectraDecodersUtil::MPEG::H265::FSliceSegmentHeaderPOCVars::Update(const FSliceSegmentHeader & InFromSliceHeader)
```

AST · строки 2028–2132

```
2030 Если (InFromSliceHeader.first_slice_segment_in_pic_flag && (InFromSliceHeader.bIsIDR || InFromSliceHeader.bIsBLA))
2032   Если (InFromSliceHeader.bIsIDR)
2034     Вызывает Reset()
2035     Завершает вызов без значения
2040 Записывает в rps значение InFromSliceHeader.st_ref_pic_set
2043 Объявляет — const int32 pocLsb = (int32) InFromSliceHeader.slice_pic_order_cnt_lsb;
2044 Объявляет — const int32 prevPoc = prevTid0POC;
2045 Записывает в MaxPocLsb значение 1 << InFromSliceHeader.NumBitsForPOCValues
2046 Объявляет — int32 prevPocLsb = prevPoc & (MaxPocLsb - 1);
2047 Объявляет — int32 prevPocMsb = prevPoc - prevPocLsb;
2048 Объявляет — int32 pocMsb = 0;
2049 Если (pocLsb < prevPocLsb && prevPocLsb-pocLsb >= MaxPocLsb/2)
2051   Записывает в pocMsb значение prevPocMsb + MaxPocLsb
2053 Иначе
2053   Если (pocLsb > prevPocLsb && pocLsb-prevPocLsb > MaxPocLsb/2)
2055     Записывает в pocMsb значение prevPocMsb - MaxPocLsb
2057   Иначе
2059     Записывает в pocMsb значение prevPocMsb
2062 Если (InFromSliceHeader.NalUnitType == 16 || InFromSliceHeader.NalUnitType == 17 || InFromSliceHeader.NalUnitType == 18)
2064   Записывает в pocMsb значение 0
2065   Записывает в SlicePOC значение pocMsb + pocLsb
2066   Записывает в rps значение FRefPicSet()
2068 Иначе
2070   Записывает в SlicePOC значение pocMsb + pocLsb
2072   Если (!InFromSliceHeader.bIsIDR && InFromSliceHeader.SPSLongTermRefPicsPresentFlag)
2074     Записывает в rps.num_long_term_pics значение InFromSliceHeader.num_long_term_sps + InFromSliceHeader.num_long_term_pics
2075     Объявляет — int32 prev_delta_msb = 0;
2076     Цикл — for(uint32 i=0; i<rps.num_long_term_pics; ++i)
2078       Если (i < InFromSliceHeader.num_long_term_sps)
2080         Записывает в rps.poc_lt[i] значение InFromSliceHeader.SPSLongTermRefPics[ InFromSliceHeader.long_term_ref[i].lt_idx_sps ].lt_ref_pic_poc_lsb_sps
2081         Записывает в rps.used_by_curr_pic_lt_flag[i] значение InFromSliceHeader.SPSLongTermRefPics[ InFromSliceHeader.long_term_ref[i].lt_idx_sps ].used_by_curr_pic_lt_sps_flag
2083       Иначе
2085         Записывает в rps.poc_lt[i] значение InFromSliceHeader.long_term_ref[i].poc_lsb_lt
2086         Записывает в rps.used_by_curr_pic_lt_flag[i] значение InFromSliceHeader.long_term_ref[i].used_by_curr_pic_lt_flag
2088       Если ((rps.delta_poc_msb_present_lt_flag[i] = InFromSliceHeader.long_term_ref[i].delta_poc_msb_present_flag) != 0)
2091         Объявляет — int32 delta_poc_msb_cycle_lt = InFromSliceHeader.long_term_ref[i].delta_poc_msb_cycle_lt;
2092         Если (i != 0 && i != InFromSliceHeader.num_long_term_sps)
2094           Обновляет delta_poc_msb_cycle_lt операцией += с prev_delta_msb
2096         Обновляет rps.poc_lt[i] операцией += с SlicePOC - delta_poc_msb_cycle_lt * MaxPocLsb - pocLsb
2097         Записывает в prev_delta_msb значение delta_poc_msb_cycle_lt
2104 Вызывает PocStCurrBefore.Empty()
2105 Вызывает PocStCurrAfter.Empty()
2106 Вызывает PocStFoll.Empty()
2107 Вызывает PocLtCurr.Empty()
2108 Вызывает PocLtFoll.Empty()
2109 Вызывает CurrDeltaPocMsbPresentFlag.Empty()
2110 Вызывает FollDeltaPocMsbPresentFlag.Empty()
2111 Цикл — for(uint32 i=0; i<rps.NumDeltaPocs(); ++i)
2113   Объявляет — int32 ref_pic_poc = SlicePOC + rps.GetDeltaPOC(i);
2114   Объявляет — TArray<int32>& ref_list = !rps.IsUsed(i) ? PocStFoll : (i < rps.NumNegativePics() ? PocStCurrBefore : PocStCurrAfter);
2115   Вызывает ref_list.Emplace(ref_pic_poc)
2117 Цикл — for(uint32 i=0; i<rps.GetNumLongTermPics(); ++i)
2119   Объявляет — int32 ref_pic_poc = rps.GetLongTermPOC(i);
2120   Объявляет — TArray<int32>& ref_list = rps.IsUsedLongTerm(i) ? PocLtCurr : PocLtFoll;
2121   Вызывает ref_list.Emplace(ref_pic_poc)
2122   Объявляет — TArray<bool>& msb_list = rps.IsUsedLongTerm(i) ? CurrDeltaPocMsbPresentFlag : FollDeltaPocMsbPresentFlag;
2123   Вызывает msb_list.Emplace(rps.IsLongTermPOCMSBPresent(i))
2128 Если (InFromSliceHeader.NuhTemporalIdPlus1-1 == 0 && InFromSliceHeader.NalUnitType != 7 && InFromSliceHeader.NalUnitType != 9 && !InFromSliceHeader.bIsSLNR)
2130   Записывает в prevTid0POC значение SlicePOC
```

<a id="sym-439648"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GenerateMissingFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2134 · function

```
FDecodedPictureBuffer::FReferenceFrameListEntry * ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GenerateMissingFrame(int32 InPOC,bool bIsLongterm)
```

AST · строки 2134–2160

```
2136 Объявляет — FReferenceFrameListEntry* NewEntry = nullptr;
2137 Цикл — for(int32 i=0; i<DPBEntries.Num(); ++i)
2139   Если (DPBEntries[i].DPBIndex == -1)
2141     Записывает в NewEntry значение &DPBEntries[i]
2142     Записывает в NewEntry->DPBIndex значение i
2143     Выходит из ближайшего цикла или switch — break;
2146 Если (!NewEntry)
2148   Вызывает SetLastError(FString::Printf(TEXT("DPB overflow creating missing frame")))
2149   Возвращает NewEntry
2151 Записывает в NewEntry->UserFrameInfo значение FOutputFrameInfo()
2152 Записывает в NewEntry->UserFrameInfo.bDoNotOutput значение true
2153 Записывает в NewEntry->POC значение InPOC
2154 Записывает в NewEntry->bIsShortTermReference значение !bIsLongterm
2155 Записывает в NewEntry->bIsLongTermReference значение bIsLongterm
2156 Записывает в NewEntry->bNeededForOutput значение false
2157 Записывает в NewEntry->bIsMissing значение true
2158 Записывает в NewEntry->PicLatencyCount значение 0
2159 Возвращает NewEntry
```

<a id="sym-439649"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::UpdatePOCandRPS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2162 · function

```
bool ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::UpdatePOCandRPS(const FSliceSegmentHeader & InFromSliceHeader)
```

AST с фрагментами · строки 2162–2266

```
2165 Вызывает Update(InFromSliceHeader)
2170 Цикл — for(int32 i=0; i<DPBEntries.Num(); ++i)
2172   Если (DPBEntries[i].bIsMissing)
2174     Записывает в DPBEntries[i].bIsMissing значение false
2175     Записывает в DPBEntries[i].DPBIndex значение -1
2179 Цикл — for(int32 i=0; i<DPBEntries.Num(); ++i)
2181   Записывает в DPBEntries[i].bIsShortTermReference значение false
2182   Записывает в DPBEntries[i].bIsLongTermReference значение false
2184 Вызывает DPBIdxStCurrBefore.Empty()
2185 Вызывает DPBIdxStCurrAfter.Empty()
2186 Вызывает DPBIdxStFoll.Empty()
2187 Вызывает DPBIdxLtCurr.Empty()
2188 Вызывает DPBIdxLtFoll.Empty()
2190 Цикл — for(int32 nList=0; nList<3; ++nList)
2192   Объявляет — const TArray<int32>& StRefPOCs(nList==0?GetPocStCurrBefore():nList==1?GetPocStCurrAfter():GetPocStFoll());
2193   Операция — TArray<int32>& DpbIdxList(nList==0?DPBIdxStCurrBefore:nList==1?DPBIdxStCurrAfter:DPBIdxStFoll)
2194   Цикл — for(int32 i=0; i<StRefPOCs.Num(); ++i)
2196     Объявляет — bool bFound = false;
2197     Цикл — for(int32 j=0; j<DPBEntries.Num(); ++j)
2199       Если (DPBEntries[j].DPBIndex >= 0 && DPBEntries[j].POC == StRefPOCs[i])
2201         Записывает в DPBEntries[j].bIsShortTermReference значение true
2202         Вызывает DpbIdxList.Emplace(DPBEntries[j].DPBIndex)
2203         Записывает в bFound значение true
2204         Выходит из ближайшего цикла или switch — break;
2207     Если (!bFound)
2209       Объявляет — FReferenceFrameListEntry* MissingFrame = GenerateMissingFrame(StRefPOCs[i], false);
2210       Если (!MissingFrame)
2212         Возвращает false
2214       Вызывает DpbIdxList.Emplace(MissingFrame->DPBIndex)
2218 Цикл — for(int32 nList=0; nList<2; ++nList)
2220   Объявляет — const TArray<int32>& ltPoc = nList==0 ? GetPocLtCurr() : GetPocLtFoll();
2221   Объявляет — const TArray<bool>& ltMSB = nList==0 ? GetCurrDeltaPocMsbPresentFlag() : GetFollDeltaPocMsbPresentFlag();
2222   Операция — TArray<int32>& DpbIdxList(nList==0?DPBIdxLtCurr:DPBIdxLtFoll)
2223   Вызывает check(ltPoc.Num() == ltMSB.Num())
2224   Объявляет — int32 Mask = GetMaxPocLsb() - 1;
2225   Цикл — for(int32 j=0; j<ltPoc.Num(); ++j)
2227     Объявляет — bool bFound = false;
2228     Если (!ltMSB[j])
2230       Цикл — for(int32 k=0; k<DPBEntries.Num(); ++k)
2232         Если (DPBEntries[k].DPBIndex >= 0 && (DPBEntries[k].POC & Mask) == ltPoc[j])
2234           Записывает в DPBEntries[k].bIsLongTermReference значение true
2235           Вызывает DpbIdxList.Emplace(DPBEntries[k].DPBIndex)
2236           Записывает в bFound значение true
2237           Выходит из ближайшего цикла или switch — break;
2241     Иначе
2243       Цикл — for(int32 k=0; k<DPBEntries.Num(); ++k)
2245         Если (DPBEntries[k].DPBIndex >= 0 && DPBEntries[k].POC == ltPoc[j])
2247           Записывает в DPBEntries[k].bIsLongTermReference значение true
2248           Вызывает DpbIdxList.Emplace(DPBEntries[k].DPBIndex)
2249           Записывает в bFound значение true
2250           Выходит из ближайшего цикла или switch — break;
2254     Если (!bFound)
2256       Объявляет — FReferenceFrameListEntry* MissingFrame = GenerateMissingFrame(ltPoc[j], true);
2257       Если (!MissingFrame)
2259         Возвращает false
2261       Вызывает DpbIdxList.Emplace(MissingFrame->DPBIndex)
2265 Возвращает true
```

<a id="sym-439650"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GetReferenceFramesFromDPB

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2268 · function

```
void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GetReferenceFramesFromDPB(TArray<FReferenceFrameListEntry> & OutReferenceFrames,TArray<int32> OutDPBIndexLists[eMAX])
```

AST · строки 2268–2283

```
2270 Вызывает OutReferenceFrames.Empty()
2271 Цикл — for(int32 i=0; i<DPBEntries.Num(); ++i)
2273   Если (DPBEntries[i].DPBIndex >= 0 && (DPBEntries[i].bIsShortTermReference || DPBEntries[i].bIsLongTermReference))
2275     Вызывает OutReferenceFrames.Emplace(DPBEntries[i])
2278 Записывает в OutDPBIndexLists[eStCurrBefore] значение DPBIdxStCurrBefore
2279 Записывает в OutDPBIndexLists[eStCurrAfter] значение DPBIdxStCurrAfter
2280 Записывает в OutDPBIndexLists[eStFoll] значение DPBIdxStFoll
2281 Записывает в OutDPBIndexLists[eLtCurr] значение DPBIdxLtCurr
2282 Записывает в OutDPBIndexLists[eLtFoll] значение DPBIdxLtFoll
```

<a id="sym-439651"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GetDPBEntryAtIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2285 · function

```
const FDecodedPictureBuffer::FReferenceFrameListEntry * ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::GetDPBEntryAtIndex(int32 InIndex) const
```

AST · строки 2285–2295

```
2287 Если (InIndex >= 0 && InIndex < DPBEntries.Num())
2289   Если (DPBEntries[InIndex].DPBIndex >= 0)
2291     Возвращает &DPBEntries[InIndex]
2294 Возвращает nullptr
```

<a id="sym-439652"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::ProcessFirstSliceOfFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2297 · function

```
void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::ProcessFirstSliceOfFrame(TArray<FDPBOutputFrame> & OutFrames,const FSliceSegmentHeader & InFromSliceHeader,bool bIsFirstInSequence)
```

AST · строки 2297–2385

```
2307 Записывает в bNoRaslOutputFlag значение false
2308 Записывает в bCRANoRaslOutputFlag значение false
2310 Если (InFromSliceHeader.bIsIRAP)
2312   Записывает в bNoRaslOutputFlag значение InFromSliceHeader.bIsIDR || InFromSliceHeader.bIsBLA || (InFromSliceHeader.bIsCRA && bIsFirstInSequence)
2313   Если (InFromSliceHeader.bIsCRA)
2316     Записывает в bCRANoRaslOutputFlag значение bNoRaslOutputFlag
2321 Вызывает UpdatePOCandRPS(InFromSliceHeader)
2331 Если (InFromSliceHeader.bIsIRAP && bNoRaslOutputFlag)
2333   Объявляет — bool bNoOutputOfPriorPicsFlag = false;
2335   Если (InFromSliceHeader.bIsCRA)
2337     Записывает в bNoOutputOfPriorPicsFlag значение true
2339   Иначе
2341     Записывает в bNoOutputOfPriorPicsFlag значение !!InFromSliceHeader.no_output_of_prior_pics_flag
2343   Если (bNoOutputOfPriorPicsFlag)
2349     Цикл — for(int32 i=0; i<DPBEntries.Num(); ++i)
2351       Если (DPBEntries[i].DPBIndex >= 0)
2354         Если (!DPBEntries[i].bIsMissing)
2356           Объявляет — FDPBOutputFrame& OutFrame = OutFrames.Emplace_GetRef();
2357           Записывает в OutFrame.bDoNotDisplay значение true
2358           Записывает в OutFrame.UserFrameInfo значение DPBEntries[i].UserFrameInfo
2360         Вызывает DPBEntries[i].Reset()
2364   Иначе
2372     Вызывает EmitNoLongerNeeded(OutFrames)
2373     Вызывает EmitAllRemainingAndEmpty(OutFrames)
2376 Иначе
2382   Вызывает EmitNoLongerNeeded(OutFrames)
2383   Вызывает BumpPictures(OutFrames, InFromSliceHeader, false)
```

<a id="sym-439653"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::EmitNoLongerNeeded

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2387 · function

```
void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::EmitNoLongerNeeded(TArray<FDPBOutputFrame> & OutFrames)
```

AST · строки 2387–2402

```
2389 Цикл — for(int32 i=0; i<DPBEntries.Num(); ++i)
2391   Если (DPBEntries[i].DPBIndex >= 0 && !DPBEntries[i].bNeededForOutput && !(DPBEntries[i].bIsShortTermReference || DPBEntries[i].bIsLongTermReference))
2393     Если (!DPBEntries[i].bWasAlreadyOutput)
2395       Объявляет — FDPBOutputFrame& OutFrame = OutFrames.Emplace_GetRef();
2396       Записывает в OutFrame.bDoNotDisplay значение true
2397       Записывает в OutFrame.UserFrameInfo значение DPBEntries[i].UserFrameInfo
2399     Вызывает DPBEntries[i].Reset()
```

<a id="sym-439654"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::EmitAllRemainingAndEmpty

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2404 · function

```
void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::EmitAllRemainingAndEmpty(TArray<FDPBOutputFrame> & OutFrames)
```

AST · строки 2404–2428

```
2407 Вызывает DPBEntries.Sort([](const FReferenceFrameListEntry& a, const FReferenceFrameListEntry& b) { return a.POC < b.POC; })
2412 Цикл — for(int32 i=0; i<DPBEntries.Num(); ++i)
2414   Если (DPBEntries[i].DPBIndex >= 0)
2416     Если (!DPBEntries[i].bWasAlreadyOutput && !DPBEntries[i].bIsMissing)
2418       Объявляет — FDPBOutputFrame& OutFrame = OutFrames.Emplace_GetRef();
2419       Записывает в OutFrame.bDoNotDisplay значение !DPBEntries[i].bNeededForOutput
2420       Записывает в OutFrame.UserFrameInfo значение DPBEntries[i].UserFrameInfo
2421       Ветка препроцессора — #if LOG_DPB_FRAME_OUTPUT
2422         Вызывает UE_LOGF(LogElectraDecoders, Log, "--- OUTPUT: POC %d `flush to empty`", DPBEntries[i].POC)
2426   Вызывает DPBEntries[i].Reset()
```

<a id="sym-439655"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::EmitAllRemainingAndEmpty::__anon28331dc50202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2408 · function

```
ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::EmitAllRemainingAndEmpty::__anon28331dc50202(const FReferenceFrameListEntry& a, const FReferenceFrameListEntry& b)
```

Лямбда AST · строки 2408–2410

```
2407 Захват лямбды — []
2409 Возвращает a.POC < b.POC
```

<a id="sym-439656"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::AddDecodedFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2430 · function

```
bool ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::AddDecodedFrame(TArray<FDPBOutputFrame> & OutFrames,const FOutputFrameInfo & InNewDecodedFrame,const FSliceSegmentHeader & InFromSliceHeader)
```

AST · строки 2430–2482

```
2435 Если (DPBEntries.FindByPredicate([poc=GetSlicePOC()](const FReferenceFrameListEntry& e){ return e.DPBIndex >= 0 && e.POC == poc; }))
2437   Возвращает SetLastError(FString::Printf(TEXT("POC %d already exists in DPB"), GetSlicePOC()))
2439 Объявляет — FReferenceFrameListEntry* NewEntry = nullptr;
2440 Цикл — for(int32 i=0; i<DPBEntries.Num(); ++i)
2442   Если (DPBEntries[i].DPBIndex == -1)
2444     Записывает в NewEntry значение &DPBEntries[i]
2445     Записывает в NewEntry->DPBIndex значение i
2446     Выходит из ближайшего цикла или switch — break;
2449 Если (!NewEntry)
2451   Возвращает SetLastError(FString::Printf(TEXT("DPB overflow")))
2453 Записывает в NewEntry->UserFrameInfo значение InNewDecodedFrame
2454 Записывает в NewEntry->POC значение GetSlicePOC()
2455 Записывает в NewEntry->bIsShortTermReference значение true
2456 Записывает в NewEntry->bIsLongTermReference значение false
2461 Если ((InFromSliceHeader.NalUnitType == 8/*RASL_N*/ || InFromSliceHeader.NalUnitType == 9/*RASL_R*/) && bCRANoRaslOutputFlag)
2463   Записывает в NewEntry->bNeededForOutput значение false
2465 Иначе
2467   Записывает в NewEntry->bNeededForOutput значение InFromSliceHeader.pic_output_flag != 0
2469 Записывает в NewEntry->bIsMissing значение false
2470 Записывает в NewEntry->PicLatencyCount значение 0
2473 Цикл — for(int32 i=0; i<DPBEntries.Num(); ++i)
2475   Если (DPBEntries[i].DPBIndex >= 0 && DPBEntries[i].POC > GetSlicePOC())
2477     Операция — ++DPBEntries[i].PicLatencyCount
2480 Вызывает BumpPictures(OutFrames, InFromSliceHeader, true)
2481 Возвращает true
```

<a id="sym-439657"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::AddDecodedFrame::__anon28331dc50302

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2435 · function

```
ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::AddDecodedFrame::__anon28331dc50302(const FReferenceFrameListEntry& e)
```

Лямбда AST · строки 2435–2435

```
2435 Захват лямбды — [poc=GetSlicePOC()]
2435 Возвращает e.DPBIndex >= 0 && e.POC == poc
```

<a id="sym-439658"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::BumpPictures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2484 · function

```
void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::BumpPictures(TArray<FDPBOutputFrame> & OutFrames,const FSliceSegmentHeader & InFromSliceHeader,bool bAdditionalBumping)
```

AST · строки 2484–2550

```
2486 Объявляет — const int32 sps_max_num_reorder_pics = (int32) InFromSliceHeader.sps_max_num_reorder_pics_HighestTid;
2487 Объявляет — const int32 sps_max_latency_increase_plus1 = (int32) InFromSliceHeader.sps_max_latency_increase_plus1_HighestTid;
2488 Объявляет — const int32 sps_max_dec_pic_buffering = (int32) InFromSliceHeader.sps_max_dec_pic_buffering_minus1_HighestTid + 1;
2489 Объявляет — const int32 SpsMaxLatencyPictures = sps_max_latency_increase_plus1 ? sps_max_num_reorder_pics + sps_max_latency_increase_plus1 - 1 : TNumericLimits<int32>::Max();
2490 Цикл с условием — while(1)
2493   Объявляет — int32 NumNeededForOutput = 0;
2494   Объявляет — int32 NumLatencyCount = 0;
2495   Объявляет — int32 NumInDPB = 0;
2496   Перебор — for(auto& it : DPBEntries)
2498     Обновляет NumNeededForOutput операцией += с it.DPBIndex >= 0 && it.bNeededForOutput ? 1 : 0
2499     Обновляет NumLatencyCount операцией += с it.DPBIndex >= 0 && it.bNeededForOutput && it.PicLatencyCount >= SpsMaxLatencyPictures ? 1 : 0
2500     Обновляет NumInDPB операцией += с it.DPBIndex >= 0 ? 1 : 0
2502   Если (NumNeededForOutput > sps_max_num_reorder_pics || (sps_max_latency_increase_plus1 !=0 && NumLatencyCount > 0) || (!bAdditionalBumping && NumInDPB >= sps_max_dec_pic_buffering))
2504     Объявляет — int32 SmallestPOC = TNumericLimits<int32>::Max();
2505     Объявляет — int32 IndexOfSmallestPOC = -1;
2506     Цикл — for(int32 i=0; i<DPBEntries.Num(); ++i)
2508       Если (DPBEntries[i].DPBIndex < 0)
2510         Переходит к следующей итерации — continue;
2512       Если (DPBEntries[i].bNeededForOutput && DPBEntries[i].POC < SmallestPOC)
2514         Записывает в IndexOfSmallestPOC значение i
2515         Записывает в SmallestPOC значение DPBEntries[i].POC
2518     Вызывает check(IndexOfSmallestPOC >= 0)
2519     Ветка препроцессора — #if LOG_DPB_FRAME_OUTPUT
2520       Если (NumNeededForOutput > sps_max_num_reorder_pics)
2522         Вызывает UE_LOGF(LogElectraDecoders, Log, "--- OUTPUT %d: POC %d `sps_max_num_reorder_pics`", bAdditionalBumping, DPBEntries[IndexOfSmallestPOC].POC)
2524       Если (sps_max_latency_increase_plus1 !=0 && NumLatencyCount > 0)
2526         Вызывает UE_LOGF(LogElectraDecoders, Log, "--- OUTPUT %d: POC %d `sps_max_latency_increase_plus1`", bAdditionalBumping, DPBEntries[IndexOfSmallestPOC].POC)
2528       Если (!bAdditionalBumping && NumInDPB >= sps_max_dec_pic_buffering)
2530         Вызывает UE_LOGF(LogElectraDecoders, Log, "--- OUTPUT %d: POC %d `sps_max_dec_pic_buffering`", bAdditionalBumping, DPBEntries[IndexOfSmallestPOC].POC)
2534     Объявляет — FDPBOutputFrame& OutFrame = OutFrames.Emplace_GetRef();
2535     Записывает в OutFrame.bDoNotDisplay значение false
2536     Записывает в OutFrame.UserFrameInfo значение DPBEntries[IndexOfSmallestPOC].UserFrameInfo
2537     Записывает в DPBEntries[IndexOfSmallestPOC].bNeededForOutput значение false
2538     Записывает в DPBEntries[IndexOfSmallestPOC].bWasAlreadyOutput значение true
2540     Если (!DPBEntries[IndexOfSmallestPOC].bIsShortTermReference && !DPBEntries[IndexOfSmallestPOC].bIsLongTermReference)
2542       Вызывает DPBEntries[IndexOfSmallestPOC].Reset()
2545   Иначе
2547     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-439659"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2552 · function

```
void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::Flush(TArray<FDPBOutputFrame> & OutRemainingFrames)
```

AST · строки 2552–2556

```
2554 Вызывает EmitAllRemainingAndEmpty(OutRemainingFrames)
2555 Вызывает Reset()
```

<a id="sym-439660"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2558 · function

```
void ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::Reset()
```

AST · строки 2558–2571

```
2560 Вызывает DPBEntries.Empty()
2561 Вызывает DPBEntries.SetNum(32)
2562 Вызывает DPBIdxStCurrBefore.Empty()
2563 Вызывает DPBIdxStCurrAfter.Empty()
2564 Вызывает DPBIdxStFoll.Empty()
2565 Вызывает DPBIdxLtCurr.Empty()
2566 Вызывает DPBIdxLtFoll.Empty()
2567 Вызывает LastErrorMsg.Empty()
2568 Вызывает FSliceSegmentHeaderPOCVars::Reset()
2570 Записывает в bNoRaslOutputFlag значение false
```

<a id="sym-439661"></a>

## ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::SetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2573 · function

```
bool ElectraDecodersUtil::MPEG::H265::FDecodedPictureBuffer::SetLastError(const FString & InLastErrorMsg)
```

AST · строки 2573–2578

```
2575 Записывает в LastErrorMsg значение InLastErrorMsg
2576 Вызывает UE_LOGF(LogElectraDecoders, Error, "%ls", *InLastErrorMsg)
2577 Возвращает false
```

<a id="sym-439662"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2589 · function

```
bool ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::Parse(const TConstArrayView<uint8> & InDCR)
```

AST · строки 2589–2734

```
2591 Вызывает CSD.Empty()
2592 Вызывает RawData.Empty()
2594 Если (InDCR.Num() >= 23)
2596   Записывает в RawData значение InDCR
2598   Объявляет — Electra::FBitstreamReader BitReader(InDCR.GetData(), InDCR.Num());
2600   Записывает в ConfigurationVersion значение (uint8)BitReader.GetBits(8)
2601   Если (ConfigurationVersion != 1)
2603     Возвращает false
2605   Записывает в GeneralProfileSpace значение (uint8)BitReader.GetBits(2)
2606   Записывает в GeneralTierFlag значение (uint8)BitReader.GetBits(1)
2607   Записывает в GeneralProfileIDC значение (uint8)BitReader.GetBits(5)
2608   Записывает в GeneralProfileCompatibilityFlags значение BitReader.GetBits(32)
2609   Цикл — for(int32 i=0; i<48; ++i)
2611     Записывает в GeneralConstraintIndicatorFlags значение (GeneralConstraintIndicatorFlags << 1U) | uint64(BitReader.GetBits(1))
2613   Записывает в GeneralLevelIDC значение (uint8)BitReader.GetBits(8)
2614   Если (BitReader.GetBits(4) != 15)
2616     Возвращает false
2618   Записывает в MinSpatialSegmentationIDC значение (uint16)BitReader.GetBits(12)
2619   Если (BitReader.GetBits(6) != 63)
2621     Возвращает false
2623   Записывает в ParallelismType значение (uint8)BitReader.GetBits(2)
2624   Если (BitReader.GetBits(6) != 63)
2626     Возвращает false
2628   Записывает в ChromaFormat значение (uint8)BitReader.GetBits(2)
2629   Если (BitReader.GetBits(5) != 31)
2631     Возвращает false
2633   Записывает в BitDepthLumaMinus8 значение (uint8)BitReader.GetBits(3)
2634   Если (BitReader.GetBits(5) != 31)
2636     Возвращает false
2638   Записывает в BitDepthChromaMinus8 значение (uint8)BitReader.GetBits(3)
2639   Записывает в AverageFrameRate значение (uint16)BitReader.GetBits(16)
2640   Записывает в ConstantFrameRate значение (uint8)BitReader.GetBits(2)
2641   Записывает в NumTemporalLayers значение (uint8)BitReader.GetBits(3)
2642   Записывает в TemporalIdNested значение (uint8)BitReader.GetBits(1)
2643   Записывает в NALUnitLengthMinus1 значение (uint8)BitReader.GetBits(2)
2644   Объявляет — uint32 numArrays = BitReader.GetBits(8);
2645   Вызывает Arrays.Reserve(numArrays)
2646   Цикл — for(uint32 i=0; i<numArrays; ++i)
2648     Объявляет — FArray &a = Arrays.AddDefaulted_GetRef();
2649     Записывает в a.Completeness значение (uint8)BitReader.GetBits(1)
2650     Если (BitReader.GetBits(1) != 0)
2652       Возвращает false
2654     Записывает в a.NALUnitType значение (uint8)BitReader.GetBits(6)
2655     Объявляет — uint32 numNALUs = BitReader.GetBits(16);
2656     Вызывает a.NALUs.Reserve(numNALUs)
2657     Цикл — for(uint32 j=0; j<numNALUs; ++j)
2659       Объявляет — uint16 naluLen = (uint16)BitReader.GetBits(16);
2660       Объявляет — TArray<uint8> &n = a.NALUs.AddDefaulted_GetRef();
2661       Вызывает n.Reserve(naluLen)
2662       Цикл — for(uint32 k=0; k<naluLen; ++k)
2664         Вызывает n.Emplace((uint8)BitReader.GetBits(8))
2668   Если (BitReader.GetRemainingBits() != 0)
2670     Возвращает false
2674   Цикл — for(int32 i=0; i<Arrays.Num(); ++i)
2676     Объявляет — const FArray& a = Arrays[i];
2677     Цикл — for(int32 j=0; j<a.NALUs.Num(); ++j)
2679       Вызывает CSD.Add(0)
2680       Вызывает CSD.Add(0)
2681       Вызывает CSD.Add(0)
2682       Вызывает CSD.Add(1)
2683       Вызывает CSD.Append(a.NALUs[j])
2687     Если (a.NALUnitType == 32)
2689       Цикл — for(int32 k=0; k<a.NALUs.Num(); ++k)
2691         Операция — TArray<uint8>& vps(VideoParameterSets.Emplace_GetRef())
2692         Вызывает vps.Append(a.NALUs[k])
2693         Если (!ParseVideoParameterSet(ParsedVideoParameterSets.Emplace_GetRef(), a.NALUs[k].GetData(), a.NALUs[k].Num()))
2695           Вызывает ParsedVideoParameterSets.RemoveAt(ParsedVideoParameterSets.Num()-1)
2700     Иначе
2700       Если (a.NALUnitType == 33)
2702         Цикл — for(int32 k=0; k<a.NALUs.Num(); ++k)
2704           Операция — TArray<uint8>& sps(SequenceParameterSets.Emplace_GetRef())
2705           Вызывает sps.Append(a.NALUs[k])
2706           Если (!ParseSequenceParameterSet(ParsedSequenceParameterSets.Emplace_GetRef(), a.NALUs[k].GetData(), a.NALUs[k].Num()))
2708             Вызывает ParsedSequenceParameterSets.RemoveAt(ParsedSequenceParameterSets.Num()-1)
2713       Иначе
2713         Если (a.NALUnitType == 39)
2715           Цикл — for(int32 k=0; k<a.NALUs.Num(); ++k)
2717             Операция — TArray<uint8>& Prefix(PrefixNUTs.Emplace_GetRef())
2718             Вызывает Prefix.Append(a.NALUs[k])
2722         Иначе
2722           Если (a.NALUnitType == 40)
2724             Цикл — for(int32 k=0; k<a.NALUs.Num(); ++k)
2726               Операция — TArray<uint8>& Suffix(SuffixNUTs.Emplace_GetRef())
2727               Вызывает Suffix.Append(a.NALUs[k])
2731   Возвращает true
2733 Возвращает false
```

<a id="sym-439663"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetCodecSpecifierRFC6381

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2736 · function

```
FString ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetCodecSpecifierRFC6381(const TCHAR * InPrefix) const
```

AST · строки 2736–2769

```
2746 Объявляет — FString cfs;
2747 Объявляет — uint64 ConstraintFlags = GeneralConstraintIndicatorFlags;
2748 Объявляет — bool bNonZero = false;
2749 Цикл — for(int32 i=5; i>=0; --i, ConstraintFlags >>= 8)
2751   Если ((ConstraintFlags & 255) == 0 && !bNonZero)
2753     Переходит к следующей итерации — continue;
2755   Записывает в bNonZero значение true
2756   Записывает в cfs значение FString::Printf(TEXT(".%02X"), (uint8)(ConstraintFlags & 255)) + cfs
2758 Объявляет — const uint32 cf = BitReverse32(GeneralProfileCompatibilityFlags);
2759 Объявляет — FString rfc;
2760 Если (GeneralProfileSpace == 0)
2762   Записывает в rfc значение FString::Printf(TEXT("%s.%d.%X.%c%d%s"), InPrefix, GeneralProfileIDC, cf, GeneralTierFlag ? TCHAR('H') : TCHAR('L'), GeneralLevelIDC, *cfs)
2764 Иначе
2766   Записывает в rfc значение FString::Printf(TEXT("%s.%c%d.%X.%c%d%s"), InPrefix, TCHAR(TCHAR('A')+GeneralProfileSpace-1), GeneralProfileIDC, cf, GeneralTierFlag ? TCHAR('H') : TCHAR('L'), GeneralLevelIDC, *cfs)
2768 Возвращает rfc
```

<a id="sym-439664"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2771 · function

```
FString ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::GetFormatInfo() const
```

AST · строки 2771–2776

```
2773 Объявляет — FString fi(TEXT("HEVC, "));
2774 Вызывает fi.Append(FSequenceParameterSet::GetFormatInfo(GeneralProfileIDC, GeneralLevelIDC, GeneralConstraintIndicatorFlags))
2775 Возвращает fi
```

<a id="sym-439665"></a>

## ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::CreateFromCodecSpecificData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/MPEG/ElectraUtilsMPEGVideo_H265.cpp, строка 2778 · function

```
bool ElectraDecodersUtil::MPEG::H265::FHEVCDecoderConfigurationRecord::CreateFromCodecSpecificData(const TConstArrayView<uint8> & InCSD)
```

AST с фрагментами · строки 2778–2894

```
2780 Вызывает CSD.Empty()
2781 Вызывает RawData.Empty()
2782 Если (InCSD.IsEmpty())
2784   Возвращает false
2787 Записывает в CSD значение InCSD
2788 Объявляет — TArray<FNaluInfo> Nalus;
2789 Если (!ParseBitstreamForNALUs(Nalus, InCSD.GetData(), InCSD.Num()))
2791   Возвращает false
2793 Объявляет — FArray aVPS, aSPS, aPPS;
2794 Цикл — for(int32 i=0; i<Nalus.Num(); ++i)
2796   Если (Nalus[i].Type == 32)
2798     Записывает в aVPS.NALUnitType значение 32
2799     Записывает в aVPS.NALUs.Emplace_GetRef() значение MakeArrayView<const uint8>(InCSD.GetData() + Nalus[i].Offset + Nalus[i].UnitLength, Nalus[i].Size)
2801   Иначе
2801     Если (Nalus[i].Type == 33)
2803       Объявляет — FSequenceParameterSet sps;
2804       Если (ParseSequenceParameterSet(sps, InCSD.GetData() + Nalus[i].Offset + Nalus[i].UnitLength, Nalus[i].Size))
2806         Записывает в GeneralProfileSpace значение sps.profile_tier_level.general_profile_space
2807         Записывает в GeneralTierFlag значение sps.profile_tier_level.general_tier_flag
2808         Записывает в GeneralProfileIDC значение sps.profile_tier_level.general_profile_idc
2809         Записывает в GeneralProfileCompatibilityFlags значение sps.profile_tier_level.general_profile_compatibility_flags
2810         Записывает в GeneralConstraintIndicatorFlags значение sps.profile_tier_level.general_constraint_indicator_flags
2811         Записывает в GeneralLevelIDC значение sps.profile_tier_level.general_level_idc
2812         Вызывает check(sps.vui_parameters_present_flag)
2813         Записывает в MinSpatialSegmentationIDC значение sps.vui_parameters.min_spatial_segmentation_idc
2814         Записывает в ParallelismType значение 0
2815         Записывает в ChromaFormat значение sps.chroma_format_idc
2816         Записывает в BitDepthLumaMinus8 значение sps.bit_depth_luma_minus8
2817         Записывает в BitDepthChromaMinus8 значение sps.bit_depth_chroma_minus8
2818         Записывает в AverageFrameRate значение 0
2819         Записывает в ConstantFrameRate значение 0
2820         Записывает в NumTemporalLayers значение 0
2821         Записывает в TemporalIdNested значение 0
2822         Записывает в NALUnitLengthMinus1 значение 3
2824         Операция — TArray<uint8>& NewSPS(SequenceParameterSets.Emplace_GetRef())
2825         Вызывает NewSPS.Append(InCSD.GetData() + Nalus[i].Offset + Nalus[i].UnitLength, Nalus[i].Size)
2826         Вызывает ParsedSequenceParameterSets.Emplace(MoveTemp(sps))
2828       Иначе
2830         Возвращает false
2832       Записывает в aSPS.NALUnitType значение 33
2833       Записывает в aSPS.NALUs.Emplace_GetRef() значение MakeArrayView<const uint8>(InCSD.GetData() + Nalus[i].Offset + Nalus[i].UnitLength, Nalus[i].Size)
2835     Иначе
2835       Если (Nalus[i].Type == 34)
2837         Записывает в aPPS.NALUnitType значение 34
2838         Записывает в aPPS.NALUs.Emplace_GetRef() значение MakeArrayView<const uint8>(InCSD.GetData() + Nalus[i].Offset + Nalus[i].UnitLength, Nalus[i].Size)
2841 Если (aVPS.NALUs.IsEmpty() || aSPS.NALUs.IsEmpty() || aPPS.NALUs.IsEmpty())
2843   Возвращает false
2845 Вызывает Arrays.Emplace(MoveTemp(aVPS))
2846 Вызывает Arrays.Emplace(MoveTemp(aSPS))
2847 Вызывает Arrays.Emplace(MoveTemp(aPPS))
2850 Записывает в ConfigurationVersion значение 1
2851 Объявляет — Electra::FBitstreamWriter wr;
2852 Вызывает wr.PutBits(ConfigurationVersion, 8)
2853 Вызывает wr.PutBits(GeneralProfileSpace, 2)
2854 Вызывает wr.PutBits(GeneralTierFlag, 1)
2855 Вызывает wr.PutBits(GeneralProfileIDC, 5)
2856 Вызывает wr.PutBits(GeneralProfileCompatibilityFlags, 32)
2857 Вызывает wr.PutBits64(GeneralConstraintIndicatorFlags, 48)
2858 Вызывает wr.PutBits(GeneralLevelIDC, 8)
2859 Вызывает wr.PutBits(15U, 4)
2860 Вызывает wr.PutBits(MinSpatialSegmentationIDC, 12)
2861 Вызывает wr.PutBits(63U, 6)
2862 Вызывает wr.PutBits(ParallelismType, 2)
2863 Вызывает wr.PutBits(63U, 6)
2864 Вызывает wr.PutBits(ChromaFormat, 2)
2865 Вызывает wr.PutBits(31U, 5)
2866 Вызывает wr.PutBits(BitDepthLumaMinus8, 3)
2867 Вызывает wr.PutBits(31U, 5)
2868 Вызывает wr.PutBits(BitDepthChromaMinus8, 3)
2869 Вызывает wr.PutBits(AverageFrameRate, 16)
2870 Вызывает wr.PutBits(ConstantFrameRate, 2)
2871 Вызывает wr.PutBits(NumTemporalLayers, 3)
2872 Вызывает wr.PutBits(TemporalIdNested, 1)
2873 Вызывает wr.PutBits(NALUnitLengthMinus1, 2)
2874 Вызывает wr.PutBits(static_cast<uint32>(Arrays.Num()), 8)
2875 Цикл — for(int32 i=0; i<Arrays.Num(); ++i)
2877   Объявляет — const FArray& a(Arrays[i]);
2878   Вызывает wr.PutBits(a.Completeness, 1)
2879   Вызывает wr.PutBits(0U, 1)
2880   Вызывает wr.PutBits(a.NALUnitType, 6)
2881   Вызывает wr.PutBits(static_cast<uint32>(a.NALUs.Num()), 16)
2882   Цикл — for(int32 j=0; j<a.NALUs.Num(); ++j)
2884     Объявляет — const TArray<uint8>& d(a.NALUs[j]);
2885     Вызывает wr.PutBits(static_cast<uint32>(d.Num()), 16)
2886     Цикл — for(int32 k=0; k<d.Num(); ++k)
2888       Вызывает wr.PutBits(d[k], 8)
2892 Вызывает wr.GetArray(RawData)
2893 Возвращает true
```

<a id="sym-439666"></a>

## FElectraDecoderBitstreamProcessorAPV::FImpl::FBitstreamInfo::~FBitstreamInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraBitstreamProcessor_APV.cpp, строка 15 · prototype

```
FElectraDecoderBitstreamProcessorAPV::FImpl::FBitstreamInfo::~FBitstreamInfo()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439667"></a>

## FElectraDecoderBitstreamProcessorAPV::FImpl::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraBitstreamProcessor_APV.cpp, строка 18 · function

```
void FElectraDecoderBitstreamProcessorAPV::FImpl::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties)
```

AST · строки 18–40

```
20 Если (CurrentColorimetry.IsValid() && bColorimetryChanged)
22   Записывает в bColorimetryChanged значение false
23   Объявляет — TConstArrayView<uint8> Colorimetry = MakeConstArrayView(reinterpret_cast<const uint8*>(CurrentColorimetry.Get()), sizeof(ElectraDecodersUtil::MPEG::FCommonColorimetry));
24   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::CommonColorimetry, TArray<uint8>(Colorimetry))
27 Если (CurrentMDCV.IsValid() && bMDCVChanged)
29   Записывает в bMDCVChanged значение false
30   Объявляет — TConstArrayView<uint8> Params = MakeConstArrayView(reinterpret_cast<const uint8*>(CurrentMDCV.Get()), sizeof(ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume));
31   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::SeiMasteringDisplayColorVolume, TArray<uint8>(Params))
34 Если (CurrentCLLI.IsValid() && bCLLIChanged)
36   Записывает в bCLLIChanged значение false
37   Объявляет — TConstArrayView<uint8> Params = MakeConstArrayView(reinterpret_cast<const uint8*>(CurrentCLLI.Get()), sizeof(ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info));
38   Вызывает InOutProperties.Emplace(IElectraDecoderBitstreamProcessorInfo::SeiContentLightLeveInfo, TArray<uint8>(Params))
```

<a id="sym-439668"></a>

## FElectraDecoderBitstreamProcessorAPV::FImpl::UpdateColorimetry

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraBitstreamProcessor_APV.cpp, строка 42 · function

```
void FElectraDecoderBitstreamProcessorAPV::FImpl::UpdateColorimetry(uint8 colour_primaries,uint8 transfer_characteristics,uint8 matrix_coeffs,uint8 video_full_range_flag,uint8 video_format)
```

AST · строки 42–59

```
44 Если (!CurrentColorimetry.IsValid() || CurrentColorimetry->colour_primaries != colour_primaries || CurrentColorimetry->transfer_characteristics != transfer_characteristics || CurrentColorimetry->matrix_coeffs != matrix_coeffs || CurrentColorimetry->video_full_range_flag != video_full_range_flag || CurrentColorimetry->video_format != video_format)
51   Записывает в CurrentColorimetry значение MakeShared<ElectraDecodersUtil::MPEG::FCommonColorimetry, ESPMode::ThreadSafe>()
52   Записывает в CurrentColorimetry->colour_primaries значение colour_primaries
53   Записывает в CurrentColorimetry->transfer_characteristics значение transfer_characteristics
54   Записывает в CurrentColorimetry->matrix_coeffs значение matrix_coeffs
55   Записывает в CurrentColorimetry->video_full_range_flag значение video_full_range_flag
56   Записывает в CurrentColorimetry->video_format значение video_format
57   Записывает в bColorimetryChanged значение true
```

<a id="sym-439669"></a>

## FElectraDecoderBitstreamProcessorAPV::FImpl::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraBitstreamProcessor_APV.cpp, строка 61 · function

```
void FElectraDecoderBitstreamProcessorAPV::FImpl::Clear()
```

AST · строки 61–70

```
63 Вызывает CurrentColorimetry.Reset()
64 Вызывает CurrentMDCV.Reset()
65 Вызывает CurrentCLLI.Reset()
66 Записывает в bColorimetryChanged значение false
67 Записывает в bMDCVChanged значение false
68 Записывает в bCLLIChanged значение false
69 Вызывает LastErrorMessage.Empty()
```

<a id="sym-439670"></a>

## FElectraDecoderBitstreamProcessorAPV::~FElectraDecoderBitstreamProcessorAPV

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraBitstreamProcessor_APV.cpp, строка 91 · function

```
FElectraDecoderBitstreamProcessorAPV::~FElectraDecoderBitstreamProcessorAPV()
```

AST · строки 91–93

```
92 Пустое тело функции.
```

<a id="sym-439671"></a>

## FElectraDecoderBitstreamProcessorAPV::FElectraDecoderBitstreamProcessorAPV

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraBitstreamProcessor_APV.cpp, строка 95 · function

```
FElectraDecoderBitstreamProcessorAPV::FElectraDecoderBitstreamProcessorAPV(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

AST · строки 95–99

```
97 Записывает в Impl значение MakePimpl<FImpl>()
98 Записывает в Impl->bModifiesInputAUInPlace значение !!ElectraDecodersUtil::GetVariantValueSafeI64(InDecoderParams, IElectraDecoderFeature::ModifiesInputAUInPlace, 0)
```

<a id="sym-439672"></a>

## FElectraDecoderBitstreamProcessorAPV::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraBitstreamProcessor_APV.cpp, строка 101 · function

```
bool FElectraDecoderBitstreamProcessorAPV::WillModifyBitstreamInPlace()
```

AST · строки 101–104

```
103 Возвращает Impl->bModifiesInputAUInPlace
```

<a id="sym-439673"></a>

## FElectraDecoderBitstreamProcessorAPV::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraBitstreamProcessor_APV.cpp, строка 106 · function

```
void FElectraDecoderBitstreamProcessorAPV::Clear()
```

Передаёт управление Impl->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает Impl->Clear()
```

<a id="sym-439674"></a>

## FElectraDecoderBitstreamProcessorAPV::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraBitstreamProcessor_APV.cpp, строка 111 · function

```
IElectraDecoderBitstreamProcessor::EProcessResult FElectraDecoderBitstreamProcessorAPV::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

AST · строки 111–159

```
114 Если ((InOutAccessUnit.Flags & EElectraDecoderFlags::InputIsProcessed) != EElectraDecoderFlags::None)
116   Возвращает EProcessResult::Ok
120 Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::InputIsProcessed
122 Обновляет InOutAccessUnit.Flags операцией |= с EElectraDecoderFlags::IsSyncSample
124 Ветка препроцессора — #if 0
126   Объявляет — const uint8* CurrentPBU = reinterpret_cast<const uint8*>(InOutAccessUnit.Data);
127   Объявляет — const uint8* EndOfPBUs = CurrentPBU + InOutAccessUnit.DataSize;
129   Если (InOutAccessUnit.DataSize >= 8 && Electra::GetFromBigEndian(reinterpret_cast<const uint32*>(InOutAccessUnit.Data)[1]) == 0x61507631)
131     Обновляет CurrentPBU операцией += с 8
134   Цикл с условием — while(CurrentPBU < EndOfPBUs)
136     Объявляет — const uint32 PBUsize = Electra::GetFromBigEndian(*reinterpret_cast<const uint32*>(CurrentPBU));
137     Выбор ветви — switch(CurrentPBU[4])
139       Ветка 1
140       Ветка 2
141       Ветка 25
142       Ветка 26
143       Ветка 27
144       Ветка 65
145       Ветка 67
146       Ветка default
148         Выходит из ближайшего цикла или switch — break;
150       Ветка 66
152         Выходит из ближайшего цикла или switch — break;
155     Обновляет CurrentPBU операцией += с PBUsize + 4
158 Возвращает EProcessResult::Ok
```

<a id="sym-439675"></a>

## FElectraDecoderBitstreamProcessorAPV::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraBitstreamProcessor_APV.cpp, строка 161 · function

```
void FElectraDecoderBitstreamProcessorAPV::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

Передаёт управление Impl->SetPropertiesOnOutput с аргументами InOutProperties. Сам вызов записан как отдельная инструкция.

AST · строки 161–166

```
163 Вызывает Impl->SetPropertiesOnOutput(InOutProperties)
```

<a id="sym-439676"></a>

## FElectraDecoderBitstreamProcessorAPV::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraBitstreamProcessor_APV.cpp, строка 168 · function

```
FString FElectraDecoderBitstreamProcessorAPV::GetLastError()
```

AST · строки 168–171

```
170 Возвращает Impl->LastErrorMessage
```

<a id="sym-439677"></a>

## ElectraDecodersUtil::APVVideo::ParseFrameHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraUtilsAPVVideo.cpp, строка 13 · function

```
bool ElectraDecodersUtil::APVVideo::ParseFrameHeader(FFrameInfo & OutFrameInfo,const TConstArrayView<uint8> InFramePBU)
```

AST · строки 13–47

```
15 Объявляет — Electra::FBitstreamReader bs(InFramePBU.GetData(), InFramePBU.Num(), 4);
16 Если (bs.GetRemainingByteLength() < 14)
18   Возвращает false
21 Записывает в OutFrameInfo.ProfileIDC значение bs.GetBits(8)
22 Записывает в OutFrameInfo.LevelIDC значение bs.GetBits(8)
23 Записывает в OutFrameInfo.BandIDC значение bs.GetBits(3)
24 Вызывает bs.SkipBits(5)
25 Записывает в OutFrameInfo.FrameWidth значение bs.GetBits(24)
26 Записывает в OutFrameInfo.FrameHeight значение bs.GetBits(24)
27 Записывает в OutFrameInfo.ChromaFormatIDC значение bs.GetBits(4)
28 Записывает в OutFrameInfo.BitDepthMinus8 значение bs.GetBits(4)
29 Записывает в OutFrameInfo.CaptureTimeDistance значение bs.GetBits(8)
30 Вызывает bs.SkipBits(8)
32 Вызывает bs.SkipBits(8)
33 Записывает в OutFrameInfo.bHaveColorDescription значение !!bs.GetBits(1)
34 Если (OutFrameInfo.bHaveColorDescription)
36   Если (bs.GetRemainingBits() < 25)
38     Возвращает false
40   Записывает в OutFrameInfo.ColorInfo.ColorPrimaries значение bs.GetBits(8)
41   Записывает в OutFrameInfo.ColorInfo.TransferCharacteristics значение bs.GetBits(8)
42   Записывает в OutFrameInfo.ColorInfo.MatrixCoefficients значение bs.GetBits(8)
43   Записывает в OutFrameInfo.ColorInfo.VideoFullRangeFlag значение bs.GetBits(1)
46 Возвращает true
```

<a id="sym-439678"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraUtilsAPVVideo.cpp, строка 50 · function

```
FString ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetFormatInfo(uint32 InProfile,uint32 InLevel)
```

AST · строки 50–95

```
52 Объявляет — FString fi;
53 Если (InProfile == 33)
55   Записывает в fi значение TEXT("422-10")
57 Иначе
57   Если (InProfile == 44)
59     Записывает в fi значение TEXT("422-12")
61   Иначе
61     Если (InProfile == 55)
63       Записывает в fi значение TEXT("444-10")
65     Иначе
65       Если (InProfile == 66)
67         Записывает в fi значение TEXT("444-12")
69       Иначе
69         Если (InProfile == 77)
71           Записывает в fi значение TEXT("4444-10")
73         Иначе
73           Если (InProfile == 88)
75             Записывает в fi значение TEXT("4444-12")
77           Иначе
77             Если (InProfile == 99)
79               Записывает в fi значение TEXT("400-10")
81             Иначе
83               Записывает в fi значение TEXT("Unknown")
85 Вызывает fi.Append(TEXT(" Profile"))
86 Если (InLevel >= 30 && InLevel < 240)
88   Вызывает fi.Append(FString::Printf(TEXT(", level %d.%d"), InLevel/30 , InLevel%30))
90 Иначе
92   Вызывает fi.Append(TEXT(" at unknown level"))
94 Возвращает fi
```

<a id="sym-439679"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraUtilsAPVVideo.cpp, строка 97 · function

```
FString ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::GetFormatInfo()
```

AST · строки 97–100

```
99 Возвращает FString::Printf(TEXT("APV, %s"), *GetFormatInfo(Profile, Level))
```

<a id="sym-439680"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraUtilsAPVVideo.cpp, строка 103 · function

```
bool ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::Parse(const TConstArrayView<uint8> InDCR)
```

AST · строки 103–197

```
105 Вызывает RawData.Empty()
106 Записывает в ColorInfo значение FColorInfo()
107 Записывает в Width значение 0
108 Записывает в Height значение 0
109 Записывает в Profile значение 0
110 Записывает в Level значение 0
111 Записывает в Band значение 0
112 Записывает в BitDepth значение 0
113 Записывает в LargestProfile значение 0
114 Записывает в LargestLevel значение 0
115 Записывает в LargestBand значение 0
116 Записывает в NumEncodedFrameVariants значение 0
117 Записывает в bIsNonConformant значение false
119 Если (InDCR.Num() < 2 || InDCR[0] != 1)
121   Возвращает false
123 Записывает в RawData значение InDCR
124 Объявляет — const uint8* InapvCBox = InDCR.GetData() + 1;
125 Объявляет — const uint8* End = InDCR.GetData() + InDCR.Num();
126 Объявляет — const int32 NumCfgs = *InapvCBox++;
127 Объявляет — bool bHavePrimary = false;
128 Цикл — for(int32 i=0; i<NumCfgs && InapvCBox+1<End; ++i)
130   Объявляет — FConfigurationEntry e;
131   Записывает в e.PBUType значение *InapvCBox++
132   Объявляет — const int32 NumFi = *InapvCBox++;
133   Цикл — for(int32 j=0; j<NumFi; ++j)
136     Если (InapvCBox+13 >= End)
138       Возвращает false
140     Объявляет — FFrameInfo fi;
141     Записывает в fi.bHaveColorDescription значение (*InapvCBox & 2) != 0
142     Записывает в fi.bCaptureTimeDistanceIgnored значение (*InapvCBox & 1) != 0
143     Операция — ++InapvCBox
144     Записывает в fi.ProfileIDC значение *InapvCBox++
145     Записывает в fi.LevelIDC значение *InapvCBox++
146     Записывает в fi.BandIDC значение *InapvCBox++
147     Записывает в fi.FrameWidth значение MP4Utilities::GetFromBigEndian(*reinterpret_cast<const uint32*>(InapvCBox))
148     Обновляет InapvCBox операцией += с 4
149     Записывает в fi.FrameHeight значение MP4Utilities::GetFromBigEndian(*reinterpret_cast<const uint32*>(InapvCBox))
150     Обновляет InapvCBox операцией += с 4
151     Записывает в fi.ChromaFormatIDC значение *InapvCBox >> 4
152     Записывает в fi.BitDepthMinus8 значение *InapvCBox++ & 15
153     Записывает в fi.CaptureTimeDistance значение *InapvCBox++
154     Если (fi.bHaveColorDescription)
157       Если (InapvCBox+3 >= End)
159         Возвращает false
161       Записывает в fi.ColorInfo.ColorPrimaries значение *InapvCBox++
162       Записывает в fi.ColorInfo.TransferCharacteristics значение *InapvCBox++
163       Записывает в fi.ColorInfo.MatrixCoefficients значение *InapvCBox++
164       Записывает в fi.ColorInfo.VideoFullRangeFlag значение *InapvCBox++ >> 7
167     Записывает в LargestProfile значение fi.ProfileIDC > LargestProfile ? fi.ProfileIDC : LargestProfile
168     Записывает в LargestLevel значение fi.LevelIDC > LargestLevel ? fi.LevelIDC : LargestLevel
169     Записывает в LargestBand значение fi.BandIDC > LargestBand ? fi.BandIDC : LargestBand
170     Вызывает e.FrameInfos.Emplace(fi)
171     Операция — ++NumEncodedFrameVariants
174   Если (e.PBUType == 1)
176     Записывает в bHavePrimary значение true
178     Записывает в Width значение e.FrameInfos[0].FrameWidth
179     Записывает в Height значение e.FrameInfos[0].FrameHeight
180     Записывает в ColorInfo значение e.FrameInfos[0].ColorInfo
181     Записывает в Profile значение e.FrameInfos[0].ProfileIDC
182     Записывает в Level значение e.FrameInfos[0].LevelIDC
183     Записывает в Band значение e.FrameInfos[0].BandIDC
184     Записывает в BitDepth значение 8 + e.FrameInfos[0].BitDepthMinus8
186     Записывает в bIsNonConformant значение bIsNonConformant | (e.FrameInfos.Num() > 1)
188   Вызывает ConfigurationEntries.Emplace(MoveTemp(e))
190 Если (ConfigurationEntries.IsEmpty())
192   Возвращает false
195 Обновляет bIsNonConformant операцией |= с !bHavePrimary
196 Возвращает true
```

<a id="sym-439681"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::ParseFromAU

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraUtilsAPVVideo.cpp, строка 199 · function

```
bool ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::ParseFromAU(const TConstArrayView64<uint8> InAccessUnit)
```

AST с фрагментами · строки 199–334

```
201 Операция — struct FPBU { uint8 Type; TConstArrayView<uint8> Data; }
206 Вызывает RawData.Empty()
207 Записывает в ColorInfo значение FColorInfo()
208 Записывает в Width значение 0
209 Записывает в Height значение 0
210 Записывает в Profile значение 0
211 Записывает в Level значение 0
212 Записывает в Band значение 0
213 Записывает в BitDepth значение 0
214 Записывает в LargestProfile значение 0
215 Записывает в LargestLevel значение 0
216 Записывает в LargestBand значение 0
217 Записывает в NumEncodedFrameVariants значение 0
218 Записывает в bIsNonConformant значение false
220 Объявляет — const uint8* CurrentPBU = reinterpret_cast<const uint8*>(InAccessUnit.GetData());
221 Объявляет — const uint8* EndOfPBUs = CurrentPBU + InAccessUnit.Num();
222 Объявляет — bool bHavePrimary = false;
224 Если (InAccessUnit.Num() >= 8 && MP4Utilities::GetFromBigEndian(reinterpret_cast<const uint32*>(CurrentPBU)[1]) == 0x61507631)
226   Обновляет CurrentPBU операцией += с 8
228 Объявляет — TMap<uint8, TArray<FPBU>> PBUs;
229 Цикл с условием — while(CurrentPBU < EndOfPBUs)
231   Объявляет — const uint32 PBUsize = MP4Utilities::GetFromBigEndian(*reinterpret_cast<const uint32*>(CurrentPBU));
232   Объявляет — FPBU pbu;
233   Записывает в pbu.Type значение CurrentPBU[4]
234   Записывает в pbu.Data значение MakeConstArrayView(CurrentPBU + 4, PBUsize)
235   Обновляет CurrentPBU операцией += с PBUsize + 4
236   Объявляет — TArray<FPBU>& pa = PBUs.FindOrAdd(pbu.Type);
237   Вызывает pa.Emplace(pbu)
241 Объявляет — auto ParseFrameType = [&](uint8 InType) -> bool { if (PBUs.Contains(InType)) { FConfigurationEntry* cfgE = nullptr; const TArray<FPBU>& PBUArr(PBUs[InType]); for(int32 i=0; i<PBUArr.Num(); ++i) { FFrameInfo fi; if (ParseFrameHeader(fi, PBUArr[i].Data)) { cfgE = ConfigurationEntries.FindByPredicate([&](const FConfigurationEntry& ce){return ce.PBUType == InType;}); if (!cfgE) { ConfigurationEntries.Emplace_GetRef().PBUType = InType; cfgE = &ConfigurationEntries.Last(); } // Keep track of the largest of profile, level and band for the RFC 6381 sub parameters LargestProfile = fi.ProfileIDC > LargestProfile ? fi.ProfileIDC : LargestProfile; LargestLevel = fi.LevelIDC > LargestLevel ? fi.LevelIDC : LargestLevel; LargestBand = fi.BandIDC > LargestBand ? fi.BandIDC : LargestBand; cfgE->FrameInfos.Emplace(fi); ++NumEncodedFrameVariants; } else { return false; } } // Record convenience values for primary frame only, or any type of frame if there is only one. if (cfgE && (InType == 1 || PBUs.Num() == 1)) { bHavePrimary = InType == 1; // Set the convenience values from the primary frame Width = cfgE->FrameInfos[0].FrameWidth; Height = cfgE->FrameInfos[0].FrameHeight; ColorInfo = cfgE->FrameInfos[0].ColorInfo; Profile = cfgE->FrameInfos[0].ProfileIDC; Level = cfgE->FrameInfos[0].LevelIDC; Band = cfgE->FrameInfos[0].BandIDC; BitDepth = 8 + cfgE->FrameInfos[0].BitDepthMinus8; // There can be at most one primary frame. bIsNonConformant = bIsNonConformant | (InType == 1 && cfgE->FrameInfos.Num() > 1); } } return true; };
289 Если (!ParseFrameType(1) || !ParseFrameType(2) || !ParseFrameType(25) || !ParseFrameType(26) || !ParseFrameType(27))
291   Возвращает false
293 Если (ConfigurationEntries.IsEmpty())
295   Возвращает false
298 Обновляет bIsNonConformant операцией |= с !bHavePrimary
300 Объявляет — Electra::FBitstreamWriter wr;
301 Вызывает wr.PutBits(1U, 8)
302 Вызывает wr.PutBits((uint32) ConfigurationEntries.Num(), 8)
303 Цикл — for(int32 i=0; i<ConfigurationEntries.Num(); ++i)
305   Объявляет — const FConfigurationEntry& e(ConfigurationEntries[i]);
306   Вызывает wr.PutBits(e.PBUType, 8)
307   Вызывает wr.PutBits((uint32)e.FrameInfos.Num(), 8)
308   Цикл — for(int32 j=0; j<e.FrameInfos.Num(); ++j)
310     Объявляет — const FFrameInfo& fi(e.FrameInfos[j]);
311     Вызывает wr.PutBits(0U, 6)
312     Вызывает wr.PutBits(fi.bHaveColorDescription?1U:0U, 1)
313     Вызывает wr.PutBits(fi.bCaptureTimeDistanceIgnored?1U:0U, 1)
314     Вызывает wr.PutBits(fi.ProfileIDC, 8)
315     Вызывает wr.PutBits(fi.LevelIDC, 8)
316     Вызывает wr.PutBits(fi.BandIDC, 8)
317     Вызывает wr.PutBits(fi.FrameWidth, 32)
318     Вызывает wr.PutBits(fi.FrameHeight, 32)
319     Вызывает wr.PutBits(fi.ChromaFormatIDC, 4)
320     Вызывает wr.PutBits(fi.BitDepthMinus8, 4)
321     Вызывает wr.PutBits(fi.CaptureTimeDistance, 8)
322     Если (fi.bHaveColorDescription)
324       Вызывает wr.PutBits(fi.ColorInfo.ColorPrimaries, 8)
325       Вызывает wr.PutBits(fi.ColorInfo.TransferCharacteristics, 8)
326       Вызывает wr.PutBits(fi.ColorInfo.MatrixCoefficients, 8)
327       Вызывает wr.PutBits(fi.ColorInfo.VideoFullRangeFlag, 1)
328       Вызывает wr.PutBits(0U, 7)
332 Вызывает wr.GetArray(RawData)
333 Возвращает true
```

<a id="sym-439682"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::ParseFromAU::__anon034156af0102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraUtilsAPVVideo.cpp, строка 242 · function

```
bool ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::ParseFromAU::__anon034156af0102(uint8 InType)
```

Лямбда AST · строки 242–287

```
241 Захват лямбды — [&]
243 Если (PBUs.Contains(InType))
245   Объявляет — FConfigurationEntry* cfgE = nullptr;
246   Объявляет — const TArray<FPBU>& PBUArr(PBUs[InType]);
247   Цикл — for(int32 i=0; i<PBUArr.Num(); ++i)
249     Объявляет — FFrameInfo fi;
250     Если (ParseFrameHeader(fi, PBUArr[i].Data))
252       Записывает в cfgE значение ConfigurationEntries.FindByPredicate([&](const FConfigurationEntry& ce){return ce.PBUType == InType;})
253       Если (!cfgE)
255         Записывает в ConfigurationEntries.Emplace_GetRef().PBUType значение InType
256         Записывает в cfgE значение &ConfigurationEntries.Last()
259       Записывает в LargestProfile значение fi.ProfileIDC > LargestProfile ? fi.ProfileIDC : LargestProfile
260       Записывает в LargestLevel значение fi.LevelIDC > LargestLevel ? fi.LevelIDC : LargestLevel
261       Записывает в LargestBand значение fi.BandIDC > LargestBand ? fi.BandIDC : LargestBand
262       Вызывает cfgE->FrameInfos.Emplace(fi)
263       Операция — ++NumEncodedFrameVariants
265     Иначе
267       Возвращает false
271   Если (cfgE && (InType == 1 || PBUs.Num() == 1))
273     Записывает в bHavePrimary значение InType == 1
275     Записывает в Width значение cfgE->FrameInfos[0].FrameWidth
276     Записывает в Height значение cfgE->FrameInfos[0].FrameHeight
277     Записывает в ColorInfo значение cfgE->FrameInfos[0].ColorInfo
278     Записывает в Profile значение cfgE->FrameInfos[0].ProfileIDC
279     Записывает в Level значение cfgE->FrameInfos[0].LevelIDC
280     Записывает в Band значение cfgE->FrameInfos[0].BandIDC
281     Записывает в BitDepth значение 8 + cfgE->FrameInfos[0].BitDepthMinus8
283     Записывает в bIsNonConformant значение bIsNonConformant | (InType == 1 && cfgE->FrameInfos.Num() > 1)
286 Возвращает true
```

<a id="sym-439683"></a>

## ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::ParseFromAU::__anon034156af0102::__anon034156af0202

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraUtilsAPVVideo.cpp, строка 252 · function

```
ElectraDecodersUtil::APVVideo::FAPVDecoderConfigurationRecord::ParseFromAU::__anon034156af0102::__anon034156af0202(const FConfigurationEntry& ce)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — [&]
252 Возвращает ce.PBUType == InType
```

<a id="sym-439684"></a>

## ElectraDecodersUtil::APVVideo::ParseAUIntoFramePBUSubsamples

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/OpenAPV/ElectraUtilsAPVVideo.cpp, строка 337 · function

```
void ElectraDecodersUtil::APVVideo::ParseAUIntoFramePBUSubsamples(TArray<FFramePBUInfo> & OutPBUInfos,const TConstArrayView64<uint8> InAccessUnit)
```

AST · строки 337–373

```
339 Объявляет — const uint8* AUBase = reinterpret_cast<const uint8*>(InAccessUnit.GetData());
340 Объявляет — const uint8* CurrentPBU = AUBase;
341 Объявляет — const uint8* EndOfPBUs = CurrentPBU + InAccessUnit.Num();
343 Если (InAccessUnit.Num() >= 8 && MP4Utilities::GetFromBigEndian(reinterpret_cast<const uint32*>(CurrentPBU)[1]) == 0x61507631)
345   Обновляет CurrentPBU операцией += с 8
348 Иначе
348   Если (InAccessUnit.Num() >= 4 && MP4Utilities::GetFromBigEndian(reinterpret_cast<const uint32*>(CurrentPBU)[0]) == 0x61507631)
350     Обновляет CurrentPBU операцией += с 4
352 Цикл с условием — while(CurrentPBU < EndOfPBUs)
354   Объявляет — const uint32 PBUsize = MP4Utilities::GetFromBigEndian(*reinterpret_cast<const uint32*>(CurrentPBU));
355   Объявляет — const uint8 Type = CurrentPBU[4];
357   Если (Type == 1 || Type == 2 || Type == 25 || Type == 26 || Type == 27)
359     Если (!OutPBUInfos.IsEmpty())
361       Записывает в OutPBUInfos.Last().PBUSize значение (CurrentPBU - AUBase) - OutPBUInfos.Last().PBUOffset
363     Объявляет — FFramePBUInfo& pi = OutPBUInfos.Emplace_GetRef();
364     Записывает в pi.bIsPrimaryFrame значение Type == 1
365     Записывает в pi.PBUOffset значение CurrentPBU - AUBase
367   Обновляет CurrentPBU операцией += с PBUsize + 4
369 Если (!OutPBUInfos.IsEmpty())
371   Записывает в OutPBUInfos.Last().PBUSize значение (CurrentPBU - AUBase) - OutPBUInfos.Last().PBUOffset
```

<a id="sym-439685"></a>

## Electra::MPEG::FColorimetryHelper::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 13 · function

```
void Electra::MPEG::FColorimetryHelper::Reset()
```

Передаёт управление CurrentColorimetry.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает CurrentColorimetry.Reset()
```

<a id="sym-439686"></a>

## Electra::MPEG::FColorimetryHelper::Update

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 18 · function

```
void Electra::MPEG::FColorimetryHelper::Update(uint8 colour_primaries,uint8 transfer_characteristics,uint8 matrix_coeffs,uint8 video_full_range_flag,uint8 video_format)
```

AST · строки 18–30

```
20 Если (CurrentColorimetry.IsValid() && CurrentColorimetry->Colorimetry.ColourPrimaries == colour_primaries && CurrentColorimetry->Colorimetry.MatrixCoefficients == matrix_coeffs && CurrentColorimetry->Colorimetry.TransferCharacteristics == transfer_characteristics && CurrentColorimetry->Colorimetry.VideoFullRangeFlag == video_full_range_flag && CurrentColorimetry->Colorimetry.VideoFormat == video_format)
27   Завершает вызов без значения
29 Записывает в CurrentColorimetry значение MakeShareable(new FVideoDecoderColorimetry(colour_primaries, transfer_characteristics, matrix_coeffs, video_full_range_flag, video_format))
```

<a id="sym-439687"></a>

## Electra::MPEG::FColorimetryHelper::Update

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 32 · function

```
void Electra::MPEG::FColorimetryHelper::Update(const TArray<uint8> & InFromCOLRBox)
```

AST · строки 32–55

```
34 Объявляет — MP4Utilities::FMP4AtomReader boxReader(InFromCOLRBox);
35 Объявляет — uint32 Type;
36 Если (!boxReader.Read(Type))
38   Завершает вызов без значения
40 Если (Type != MP4Utilities::MakeBoxAtom('n','c','l','x') && Type != MP4Utilities::MakeBoxAtom('n', 'c', 'l', 'c'))
42   Завершает вызов без значения
44 Объявляет — uint16 colour_primaries, transfer_characteristics, matrix_coeffs;
45 Объявляет — uint8 video_full_range_flag = 0;
46 Если (!boxReader.Read(colour_primaries) || !boxReader.Read(transfer_characteristics) || !boxReader.Read(matrix_coeffs))
48   Завершает вызов без значения
50 Если (Type == MP4Utilities::MakeBoxAtom('n', 'c', 'l', 'x') && !boxReader.Read(video_full_range_flag))
52   Завершает вызов без значения
54 Вызывает Update((uint8) colour_primaries, (uint8)transfer_characteristics, (uint8)matrix_coeffs, (uint8)video_full_range_flag, 5 /*Unspecified video format*/)
```

<a id="sym-439688"></a>

## Electra::MPEG::FColorimetryHelper::UpdateParamDict

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 57 · function

```
void Electra::MPEG::FColorimetryHelper::UpdateParamDict(FParamDict & InOutDictionary)
```

AST · строки 57–60

```
59 Вызывает InOutDictionary.Set(IDecoderOutputOptionNames::Colorimetry, FVariantValue(CurrentColorimetry))
```

<a id="sym-439689"></a>

## Electra::MPEG::FColorimetryHelper::GetCurrentValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 62 · function

```
bool Electra::MPEG::FColorimetryHelper::GetCurrentValues(uint8 & colour_primaries,uint8 & transfer_characteristics,uint8 & matrix_coeffs) const
```

AST · строки 62–76

```
64 Если (CurrentColorimetry.IsValid() && CurrentColorimetry->GetMPEGDefinition())
66   Записывает в colour_primaries значение CurrentColorimetry->GetMPEGDefinition()->ColourPrimaries
67   Записывает в transfer_characteristics значение CurrentColorimetry->GetMPEGDefinition()->TransferCharacteristics
68   Записывает в matrix_coeffs значение CurrentColorimetry->GetMPEGDefinition()->MatrixCoefficients
69   Возвращает true
71 Иначе
73   Записывает в colour_primaries значение transfer_characteristics = matrix_coeffs = 2
74   Возвращает false
```

<a id="sym-439690"></a>

## Electra::MPEG::FHDRHelper::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 82 · function

```
void Electra::MPEG::FHDRHelper::Reset()
```

AST · строки 82–90

```
84 Вызывает CurrentHDRInfo.Reset()
85 Вызывает ActiveMasteringDisplayColourVolume.Reset()
86 Вызывает ActiveContentLightLevelInfo.Reset()
87 Вызывает ActiveAlternativeTransferCharacteristics.Reset()
88 Записывает в CurrentAlternativeTransferCharacteristics значение -1
89 Записывает в bIsFirst значение true
```

<a id="sym-439691"></a>

## Electra::MPEG::FHDRHelper::SetHDRType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 92 · function

```
void Electra::MPEG::FHDRHelper::SetHDRType(int32 BitDepth,const FColorimetryHelper & InColorimetry)
```

AST · строки 92–117

```
95 Объявляет — IVideoDecoderHDRInformation::EType hdrType = IVideoDecoderHDRInformation::EType::Unknown;
96 Объявляет — uint8 colour_primaries, transfer_characteristics, matrix_coeffs;
97 Вызывает InColorimetry.GetCurrentValues(colour_primaries, transfer_characteristics, matrix_coeffs)
98 Если (colour_primaries == 9 && matrix_coeffs == 9)
100   Если (BitDepth == 10 && transfer_characteristics == 16)
102     Записывает в hdrType значение IVideoDecoderHDRInformation::EType::PQ10
103     Если (CurrentHDRInfo.IsValid() && CurrentHDRInfo->GetMasteringDisplayColourVolume() && CurrentHDRInfo->GetContentLightLevelInfo())
105       Записывает в hdrType значение IVideoDecoderHDRInformation::EType::HDR10
108   Иначе
108     Если (BitDepth >= 10 && (transfer_characteristics == 18 || (transfer_characteristics == 14 && CurrentAlternativeTransferCharacteristics == 18)))
110       Записывает в hdrType значение IVideoDecoderHDRInformation::EType::HLG10
113 Если (CurrentHDRInfo.IsValid())
115   Вызывает CurrentHDRInfo->SetHDRType(hdrType)
```

<a id="sym-439692"></a>

## Electra::MPEG::FHDRHelper::Update

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 120 · function

```
void Electra::MPEG::FHDRHelper::Update(int32 BitDepth,const FColorimetryHelper & InColorimetry,const TArray<ElectraDecodersUtil::MPEG::FSEIMessage> & InGlobalPrefixSEIs,const TArray<ElectraDecodersUtil::MPEG::FSEIMessage> & InLocalPrefixSEIs,bool bIsNewCLVS)
```

AST · строки 120–205

```
122 Объявляет — auto UseSEI = [](TOptional<ElectraDecodersUtil::MPEG::FSEIMessage>& InOutWhere, const TArray<ElectraDecodersUtil::MPEG::FSEIMessage>& InSeis, ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType InWhich) -> bool { bool bUpdated = false; for(auto &sei : InSeis) { if (sei.PayloadType == InWhich) { bUpdated = !InOutWhere.IsSet() || InOutWhere.GetValue().Message != sei.Message; if (bUpdated) { InOutWhere = sei; } break; } } return bUpdated; };
140 Объявляет — bool bChanged = false;
141 Если (bIsFirst)
143   Обновляет bChanged операцией |= с UseSEI(ActiveMasteringDisplayColourVolume, InGlobalPrefixSEIs, ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_mastering_display_colour_volume)
144   Обновляет bChanged операцией |= с UseSEI(ActiveContentLightLevelInfo, InGlobalPrefixSEIs, ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_content_light_level_info)
145   Обновляет bChanged операцией |= с UseSEI(ActiveAlternativeTransferCharacteristics, InGlobalPrefixSEIs, ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_alternative_transfer_characteristics)
147 Обновляет bChanged операцией |= с UseSEI(ActiveMasteringDisplayColourVolume, InLocalPrefixSEIs, ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_mastering_display_colour_volume)
148 Обновляет bChanged операцией |= с UseSEI(ActiveContentLightLevelInfo, InLocalPrefixSEIs, ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_content_light_level_info)
149 Обновляет bChanged операцией |= с UseSEI(ActiveAlternativeTransferCharacteristics, InLocalPrefixSEIs, ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType::PT_alternative_transfer_characteristics)
151 Если (bChanged)
153   Записывает в CurrentHDRInfo значение MakeShareable(new FVideoDecoderHDRInformation)
156   Если (ActiveMasteringDisplayColourVolume.IsSet())
158     Объявляет — ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume seim;
159     Если (ElectraDecodersUtil::MPEG::ParseFromSEIMessage(seim, ActiveMasteringDisplayColourVolume.GetValue()))
161       Объявляет — const float ST2086_Chroma_Scale = 50000.0f;
162       Объявляет — const float ST2086_Luma_Scale = 10000.0f;
163       Объявляет — FVideoDecoderHDRMetadata_mastering_display_colour_volume mdcv;
165       Записывает в mdcv.display_primaries_x[0] значение seim.display_primaries_x[2] / ST2086_Chroma_Scale
166       Записывает в mdcv.display_primaries_y[0] значение seim.display_primaries_y[2] / ST2086_Chroma_Scale
167       Записывает в mdcv.display_primaries_x[1] значение seim.display_primaries_x[0] / ST2086_Chroma_Scale
168       Записывает в mdcv.display_primaries_y[1] значение seim.display_primaries_y[0] / ST2086_Chroma_Scale
169       Записывает в mdcv.display_primaries_x[2] значение seim.display_primaries_x[1] / ST2086_Chroma_Scale
170       Записывает в mdcv.display_primaries_y[2] значение seim.display_primaries_y[1] / ST2086_Chroma_Scale
171       Записывает в mdcv.white_point_x значение seim.white_point_x / ST2086_Chroma_Scale
172       Записывает в mdcv.white_point_y значение seim.white_point_y / ST2086_Chroma_Scale
173       Записывает в mdcv.max_display_mastering_luminance значение seim.max_display_mastering_luminance / ST2086_Luma_Scale
174       Записывает в mdcv.min_display_mastering_luminance значение seim.min_display_mastering_luminance / ST2086_Luma_Scale
175       Вызывает CurrentHDRInfo->SetMasteringDisplayColourVolume(mdcv)
180   Если (ActiveContentLightLevelInfo.IsSet())
182     Объявляет — ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info seim;
183     Если (ElectraDecodersUtil::MPEG::ParseFromSEIMessage(seim, ActiveContentLightLevelInfo.GetValue()))
185       Объявляет — FVideoDecoderHDRMetadata_content_light_level_info ll;
186       Записывает в ll.max_content_light_level значение seim.max_content_light_level
187       Записывает в ll.max_pic_average_light_level значение seim.max_pic_average_light_level
188       Вызывает CurrentHDRInfo->SetContentLightLevelInfo(ll)
193   Если (ActiveAlternativeTransferCharacteristics.IsSet())
195     Объявляет — ElectraDecodersUtil::MPEG::FSEIalternative_transfer_characteristics seim;
196     Если (ElectraDecodersUtil::MPEG::ParseFromSEIMessage(seim, ActiveAlternativeTransferCharacteristics.GetValue()))
198       Записывает в CurrentAlternativeTransferCharacteristics значение seim.preferred_transfer_characteristics
203 Вызывает SetHDRType(BitDepth, InColorimetry)
204 Записывает в bIsFirst значение false
```

<a id="sym-439693"></a>

## Electra::MPEG::FHDRHelper::Update::__anoncde691980102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 123 · function

```
bool Electra::MPEG::FHDRHelper::Update::__anoncde691980102(TOptional<ElectraDecodersUtil::MPEG::FSEIMessage>& InOutWhere, const TArray<ElectraDecodersUtil::MPEG::FSEIMessage>& InSeis, ElectraDecodersUtil::MPEG::FSEIMessage::EPayloadType InWhich)
```

Лямбда AST · строки 123–138

```
122 Захват лямбды — []
124 Объявляет — bool bUpdated = false;
125 Перебор — for(auto &sei : InSeis)
127   Если (sei.PayloadType == InWhich)
129     Записывает в bUpdated значение !InOutWhere.IsSet() || InOutWhere.GetValue().Message != sei.Message
130     Если (bUpdated)
132       Записывает в InOutWhere значение sei
134     Выходит из ближайшего цикла или switch — break;
137 Возвращает bUpdated
```

<a id="sym-439694"></a>

## Electra::MPEG::FHDRHelper::UpdateWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 207 · function

```
void Electra::MPEG::FHDRHelper::UpdateWith(const ElectraDecodersUtil::MPEG::FSEImastering_display_colour_volume & InSEI)
```

AST · строки 207–228

```
209 Если (!CurrentHDRInfo.IsValid())
211   Записывает в CurrentHDRInfo значение MakeShareable(new FVideoDecoderHDRInformation)
213 Объявляет — const float ST2086_Chroma_Scale = 50000.0f;
214 Объявляет — const float ST2086_Luma_Scale = 10000.0f;
215 Объявляет — FVideoDecoderHDRMetadata_mastering_display_colour_volume mdcv;
217 Записывает в mdcv.display_primaries_x[0] значение InSEI.display_primaries_x[2] / ST2086_Chroma_Scale
218 Записывает в mdcv.display_primaries_y[0] значение InSEI.display_primaries_y[2] / ST2086_Chroma_Scale
219 Записывает в mdcv.display_primaries_x[1] значение InSEI.display_primaries_x[0] / ST2086_Chroma_Scale
220 Записывает в mdcv.display_primaries_y[1] значение InSEI.display_primaries_y[0] / ST2086_Chroma_Scale
221 Записывает в mdcv.display_primaries_x[2] значение InSEI.display_primaries_x[1] / ST2086_Chroma_Scale
222 Записывает в mdcv.display_primaries_y[2] значение InSEI.display_primaries_y[1] / ST2086_Chroma_Scale
223 Записывает в mdcv.white_point_x значение InSEI.white_point_x / ST2086_Chroma_Scale
224 Записывает в mdcv.white_point_y значение InSEI.white_point_y / ST2086_Chroma_Scale
225 Записывает в mdcv.max_display_mastering_luminance значение InSEI.max_display_mastering_luminance / ST2086_Luma_Scale
226 Записывает в mdcv.min_display_mastering_luminance значение InSEI.min_display_mastering_luminance / ST2086_Luma_Scale
227 Вызывает CurrentHDRInfo->SetMasteringDisplayColourVolume(mdcv)
```

<a id="sym-439695"></a>

## Electra::MPEG::FHDRHelper::UpdateWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 230 · function

```
void Electra::MPEG::FHDRHelper::UpdateWith(const ElectraDecodersUtil::MPEG::FSEIcontent_light_level_info & InSEI)
```

AST · строки 230–240

```
232 Если (!CurrentHDRInfo.IsValid())
234   Записывает в CurrentHDRInfo значение MakeShareable(new FVideoDecoderHDRInformation)
236 Объявляет — FVideoDecoderHDRMetadata_content_light_level_info ll;
237 Записывает в ll.max_content_light_level значение InSEI.max_content_light_level
238 Записывает в ll.max_pic_average_light_level значение InSEI.max_pic_average_light_level
239 Вызывает CurrentHDRInfo->SetContentLightLevelInfo(ll)
```

<a id="sym-439696"></a>

## Electra::MPEG::FHDRHelper::UpdateWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 242 · function

```
void Electra::MPEG::FHDRHelper::UpdateWith(const ElectraDecodersUtil::MPEG::FSEIalternative_transfer_characteristics & InSEI)
```

AST · строки 242–249

```
244 Если (!CurrentHDRInfo.IsValid())
246   Записывает в CurrentHDRInfo значение MakeShareable(new FVideoDecoderHDRInformation)
248 Записывает в CurrentAlternativeTransferCharacteristics значение InSEI.preferred_transfer_characteristics
```

<a id="sym-439697"></a>

## Electra::MPEG::FHDRHelper::UpdateFromMPEGBoxes

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 252 · function

```
void Electra::MPEG::FHDRHelper::UpdateFromMPEGBoxes(int32 BitDepth,const FColorimetryHelper & InColorimetry,const TArray<uint8> & InMDCVBox,const TArray<uint8> & InCLLIBox)
```

AST · строки 252–322

```
254 Если (!CurrentHDRInfo.IsValid() && (InMDCVBox.Num() || InCLLIBox.Num()))
256   Записывает в CurrentHDRInfo значение MakeShareable(new FVideoDecoderHDRInformation)
259 Если (InMDCVBox.Num())
261   Объявляет — MP4Utilities::FMP4AtomReader boxReader(InMDCVBox);
263   Операция — struct mastering_display_colour_volume { uint16 display_primaries_x[3]{ 0 }; uint16 display_primaries_y[3]{ 0 }; uint16 white_point_x = 0; uint16 white_point_y = 0; uint32 max_display_mastering_luminance = 0; uint32 min_display_mastering_luminance = 0; }
272   Объявляет — mastering_display_colour_volume boxData;
273   Цикл — for(int32 i=0; i<3; ++i)
275     Если (!boxReader.Read(boxData.display_primaries_x[i]) || !boxReader.Read(boxData.display_primaries_y[i]))
277       Завершает вызов без значения
280   Если (!boxReader.Read(boxData.white_point_x) || !boxReader.Read(boxData.white_point_y))
282     Завершает вызов без значения
284   Если (!boxReader.Read(boxData.max_display_mastering_luminance) || !boxReader.Read(boxData.min_display_mastering_luminance))
286     Завершает вызов без значения
288   Объявляет — const float ST2086_Chroma_Scale = 50000.0f;
289   Объявляет — const float ST2086_Luma_Scale = 10000.0f;
290   Объявляет — FVideoDecoderHDRMetadata_mastering_display_colour_volume mdcv;
292   Записывает в mdcv.display_primaries_x[0] значение boxData.display_primaries_x[2] / ST2086_Chroma_Scale
293   Записывает в mdcv.display_primaries_y[0] значение boxData.display_primaries_y[2] / ST2086_Chroma_Scale
294   Записывает в mdcv.display_primaries_x[1] значение boxData.display_primaries_x[0] / ST2086_Chroma_Scale
295   Записывает в mdcv.display_primaries_y[1] значение boxData.display_primaries_y[0] / ST2086_Chroma_Scale
296   Записывает в mdcv.display_primaries_x[2] значение boxData.display_primaries_x[1] / ST2086_Chroma_Scale
297   Записывает в mdcv.display_primaries_y[2] значение boxData.display_primaries_y[1] / ST2086_Chroma_Scale
298   Записывает в mdcv.white_point_x значение boxData.white_point_x / ST2086_Chroma_Scale
299   Записывает в mdcv.white_point_y значение boxData.white_point_y / ST2086_Chroma_Scale
300   Записывает в mdcv.max_display_mastering_luminance значение boxData.max_display_mastering_luminance / ST2086_Luma_Scale
301   Записывает в mdcv.min_display_mastering_luminance значение boxData.min_display_mastering_luminance / ST2086_Luma_Scale
302   Вызывает CurrentHDRInfo->SetMasteringDisplayColourVolume(mdcv)
305 Если (InCLLIBox.Num())
307   Объявляет — MP4Utilities::FMP4AtomReader boxReader(InCLLIBox);
309   Объявляет — uint16 max_content_light_level = 0;
310   Объявляет — uint16 max_pic_average_light_level = 0;
311   Если (!boxReader.Read(max_content_light_level) || !boxReader.Read(max_pic_average_light_level))
313     Завершает вызов без значения
315   Объявляет — FVideoDecoderHDRMetadata_content_light_level_info ll;
316   Записывает в ll.max_content_light_level значение max_content_light_level
317   Записывает в ll.max_pic_average_light_level значение max_pic_average_light_level
318   Вызывает CurrentHDRInfo->SetContentLightLevelInfo(ll)
321 Вызывает SetHDRType(BitDepth, InColorimetry)
```

<a id="sym-439698"></a>

## Electra::MPEG::FHDRHelper::Update

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 324 · function

```
void Electra::MPEG::FHDRHelper::Update(int32 BitDepth,const FColorimetryHelper & InColorimetry,const TOptional<FVideoDecoderHDRMetadata_mastering_display_colour_volume> & InMDCV,const TOptional<FVideoDecoderHDRMetadata_content_light_level_info> & InCLLI)
```

AST · строки 324–343

```
326 Если (!InMDCV.IsSet() && !InCLLI.IsSet())
328   Завершает вызов без значения
330 Если (!CurrentHDRInfo.IsValid())
332   Записывает в CurrentHDRInfo значение MakeShareable(new FVideoDecoderHDRInformation)
334 Если (InMDCV.IsSet())
336   Вызывает CurrentHDRInfo->SetMasteringDisplayColourVolume(InMDCV.GetValue())
338 Если (InCLLI.IsSet())
340   Вызывает CurrentHDRInfo->SetContentLightLevelInfo(InCLLI.GetValue())
342 Вызывает SetHDRType(BitDepth, InColorimetry)
```

<a id="sym-439699"></a>

## Electra::MPEG::FHDRHelper::UpdateParamDict

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Utils/VideoDecoderHelpers.cpp, строка 348 · function

```
void Electra::MPEG::FHDRHelper::UpdateParamDict(FParamDict & InOutDictionary)
```

AST · строки 348–351

```
350 Вызывает InOutDictionary.Set(IDecoderOutputOptionNames::HDRInfo, FVariantValue(CurrentHDRInfo))
```

<a id="sym-439700"></a>

## FElectraDecodersPlatformResourcesWindows::CreatePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsElectraDecodersPlatformResources.cpp, строка 40 · function

```
FElectraDecodersPlatformResourcesWindows::IDecoderPlatformResource * FElectraDecodersPlatformResourcesWindows::CreatePlatformVideoResource(void * InOwnerHandle,const TMap<FString,FVariant> InOptions)
```

AST · строки 40–48

```
42 Объявляет — IDecoderPlatformResource* pr = new IDecoderPlatformResource;
43 Вызывает GetD3DDeviceAndVersion(&pr->D3DDevice, &pr->D3DVersionTimes1000)
44 Записывает в pr->MaxWidth значение Align((uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InOptions, TEXT("max_width"), 1920), 16)
45 Записывает в pr->MaxHeight значение Align((uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InOptions, TEXT("max_height"), 1080), 16)
46 Записывает в pr->MaxOutputBuffers значение (uint32)ElectraDecodersUtil::GetVariantValueSafeU64(InOptions, TEXT("max_output_buffers"), 5)
47 Возвращает pr
```

<a id="sym-439701"></a>

## FElectraDecodersPlatformResourcesWindows::ReleasePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsElectraDecodersPlatformResources.cpp, строка 50 · function

```
void FElectraDecodersPlatformResourcesWindows::ReleasePlatformVideoResource(void * InOwnerHandle,FElectraDecodersPlatformResourcesWindows::IDecoderPlatformResource * InHandleToRelease)
```

AST · строки 50–56

```
52 Если (InHandleToRelease)
54   Операция — delete InHandleToRelease
```

<a id="sym-439702"></a>

## FElectraDecodersPlatformResourcesWindows::GetD3DDeviceAndVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsElectraDecodersPlatformResources.cpp, строка 60 · function

```
bool FElectraDecodersPlatformResourcesWindows::GetD3DDeviceAndVersion(void ** OutD3DDevice,int32 * OutD3DVersion)
```

AST · строки 60–82

```
62 Если (!GDynamicRHI || !OutD3DDevice || !OutD3DVersion)
64   Возвращает false
67 Выбор ветви — switch (RHIGetInterfaceType())
69   Ветка ERHIInterfaceType::D3D11
70     Записывает в *OutD3DDevice значение GetID3D11DynamicRHI()->RHIGetDevice()
71     Записывает в *OutD3DVersion значение 11000
72     Возвращает true
74   Ветка ERHIInterfaceType::D3D12
75     Записывает в *OutD3DDevice значение GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU()
76     Записывает в *OutD3DVersion значение 12000
77     Возвращает true
79   Ветка default
80     Возвращает false
```

<a id="sym-439703"></a>

## TriggerDataCopy

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsElectraDecodersPlatformResources.cpp, строка 84 · function

```
void TriggerDataCopy(TRefCountPtr<ID3D12Resource> InDstResource,TRefCountPtr<ID3D12Resource> InSrcResource,TRefCountPtr<ID3D12GraphicsCommandList> D3DCmdList,TRefCountPtr<ID3D12CommandAllocator> D3DCmdAllocator,TRefCountPtr<ID3D12Fence> D3DFence,uint64 FenceValue,const TSharedPtr<std::atomic<bool>> & FenceSignalled,const FElectraDecoderOutputSync & OutputSync)
```

AST с фрагментами · строки 84–143

```
88 Вызывает GetID3D12PlatformDynamicRHI()->RHIRunOnQueue(ED3D12RHIRunOnQueueType::Copy, [DstResource = InDstResource, SrcResource = InSrcResource, CmdList = D3DCmdList, CmdAllocator = D3DCmdAllocator, DestFence = D3DFence, DestFenceValue = FenceValue, DestFenceSignalled = FenceSignalled, OutputSync](ID3D12CommandQueue* D3DCmdQueue) { TRefCountPtr<ID3D12Fence> ResourceFence; #if ELECTRA_DECODERS_ENABLE_DX && ALLOW_MFSAMPLE_WITH_DX12 TRefCountPtr<IMFD3D12SynchronizationObjectCommands> DecoderSync; #endif if (OutputSync.Sync.IsValid()) { #if ELECTRA_DECODERS_ENABLE_DX && ALLOW_MFSAMPLE_WITH_DX12 if (OutputSync.Sync->QueryInterface(__uuidof(IMFD3D12SynchronizationObjectCommands), (void**)DecoderSync.GetInitReference()) != S_OK) #endif { OutputSync.Sync->QueryInterface(__uuidof(ID3D12Fence), (void**)ResourceFence.GetInitReference()); } } #if ELECTRA_DECODERS_ENABLE_DX && ALLOW_MFSAMPLE_WITH_DX12 if (DecoderSync) { // Sync queue to make sure decoder output is ready for us (WMF case) DecoderSync->EnqueueResourceReadyWait(D3DCmdQueue); } #endif if (ResourceFence) { // Sync queue to make sure decoder output is ready for us D3DCmdQueue->Wait(ResourceFence, OutputSync.SyncValue); } // Execute copy ID3D12CommandList* CmdLists[1] = { CmdList.GetReference() }; D3DCmdQueue->ExecuteCommandLists(1, CmdLists); #if ELECTRA_DECODERS_ENABLE_DX && ALLOW_MFSAMPLE_WITH_DX12 if (DecoderSync) { // Sync to end of copy operation and release MFSample once reached DecoderSync->EnqueueResourceRelease(D3DCmdQueue); } #endif // Trigger optional notification back to the decoder, so it could reuse its buffer after the copy if (OutputSync.CopyDoneSync) { D3DCmdQueue->Signal(OutputSync.CopyDoneSync, OutputSync.CopyDoneSyncValue); } // Notify user of the output data we just copied of its arrival D3DCmdQueue->Signal(DestFence, DestFenceValue); checkf(!*DestFenceSignalled, TEXT("Electra texture sample copy fence should not have been signalled yet at this point")); *DestFenceSignalled = true; }, false)
```

<a id="sym-439704"></a>

## TriggerDataCopy::__anona18d31460102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsElectraDecodersPlatformResources.cpp, строка 90 · function

```
TriggerDataCopy::__anona18d31460102(ID3D12CommandQueue* D3DCmdQueue)
```

Лямбда AST с фрагментами · строки 90–142

```
89 Захват лямбды — [DstResource = InDstResource, SrcResource = InSrcResource, CmdList = D3DCmdList, CmdAllocator = D3DCmdAllocator, DestFence = D3DFence, DestFenceValue = FenceValue, DestFenceSignalled = FenceSignalled, OutputSync]
91 Объявляет — TRefCountPtr<ID3D12Fence> ResourceFence;
92 Ветка препроцессора — #if ELECTRA_DECODERS_ENABLE_DX && ALLOW_MFSAMPLE_WITH_DX12
93   Объявляет — TRefCountPtr<IMFD3D12SynchronizationObjectCommands> DecoderSync;
96 Если (OutputSync.Sync.IsValid())
98   Ветка препроцессора — #if ELECTRA_DECODERS_ENABLE_DX && ALLOW_MFSAMPLE_WITH_DX12
99     Если (OutputSync.Sync->QueryInterface(__uuidof(IMFD3D12SynchronizationObjectCommands), (void**)DecoderSync.GetInitReference()) != S_OK)
99       Операция — 
102   Вызывает OutputSync.Sync->QueryInterface(__uuidof(ID3D12Fence), (void**)ResourceFence.GetInitReference())
106 Ветка препроцессора — #if ELECTRA_DECODERS_ENABLE_DX && ALLOW_MFSAMPLE_WITH_DX12
107   Если (DecoderSync)
110     Вызывает DecoderSync->EnqueueResourceReadyWait(D3DCmdQueue)
113 Если (ResourceFence)
116   Вызывает D3DCmdQueue->Wait(ResourceFence, OutputSync.SyncValue)
120 Объявляет — ID3D12CommandList* CmdLists[1] = { CmdList.GetReference() };
121 Вызывает D3DCmdQueue->ExecuteCommandLists(1, CmdLists)
123 Ветка препроцессора — #if ELECTRA_DECODERS_ENABLE_DX && ALLOW_MFSAMPLE_WITH_DX12
124   Если (DecoderSync)
127     Вызывает DecoderSync->EnqueueResourceRelease(D3DCmdQueue)
131 Если (OutputSync.CopyDoneSync)
133   Вызывает D3DCmdQueue->Signal(OutputSync.CopyDoneSync, OutputSync.CopyDoneSyncValue)
137 Вызывает D3DCmdQueue->Signal(DestFence, DestFenceValue)
138 Вызывает checkf(!*DestFenceSignalled, TEXT("Electra texture sample copy fence should not have been signalled yet at this point"))
140 Записывает в *DestFenceSignalled значение true
```

<a id="sym-439705"></a>

## SetupOutputTextureSampleFromDX12Resource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsElectraDecodersPlatformResources.cpp, строка 146 · function

```
bool SetupOutputTextureSampleFromDX12Resource(FString & OutErrorMessage,TSharedPtr<FElectraTextureSample,ESPMode::ThreadSafe> InOutTextureSampleToSetup,TRefCountPtr<ID3D12Device> & InD3D12Device,TRefCountPtr<ID3D12Resource> InResource,uint32 ResourcePitch,const FElectraDecoderOutputSync & OutputSync,const FIntPoint & InSampleDim,const Electra::FParamDict & InParamDict,TSharedPtr<FElectraMediaDecoderOutputBufferPool_DX12,ESPMode::ThreadSafe> & InOutD3D12ResourcePool,uint32 MaxWidth,uint32 MaxHeight,uint32 MaxOutputBuffers)
```

AST · строки 146–430

```
152 Объявляет — HRESULT Result;
153 Объявляет — FString ResultMsg;
156 Вызывает check(!InOutTextureSampleToSetup->D3DFence.IsValid())
159 Записывает в InOutTextureSampleToSetup->SourceType значение FElectraTextureSample::ESourceType::ResourceDX12
160 Вызывает InOutTextureSampleToSetup->ClearDX11Vars()
161 Вызывает InOutTextureSampleToSetup->ClearBufferVars()
164 Вызывает InOutTextureSampleToSetup->InitializeCommon(InParamDict)
167 Записывает в InOutTextureSampleToSetup->DecoderOutputResource значение InResource
169 Записывает в InOutTextureSampleToSetup->SampleDim значение InSampleDim
171 Если (!InOutTextureSampleToSetup->D3D12ResourcePool.IsValid() && InOutD3D12ResourcePool.IsValid())
173   Записывает в InOutTextureSampleToSetup->D3D12ResourcePool значение InOutD3D12ResourcePool
177 Если (!InOutTextureSampleToSetup->D3DCmdAllocator.IsValid())
179   Записывает в Result значение InD3D12Device->CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_COPY, IID_PPV_ARGS(InOutTextureSampleToSetup->D3DCmdAllocator.GetInitReference()))
180   Если (FAILED(Result))
182     Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSampleFromDX12Resource(): CreateCommandAllocator() failed with 0x%08x"), Result)
183     Возвращает false
185   Ветка препроцессора — #if !UE_BUILD_SHIPPING
186     Вызывает InOutTextureSampleToSetup->D3DCmdAllocator->SetName(TEXT("ElectraTextureSampleCmdAllocator"))
189 Если (!InOutTextureSampleToSetup->D3DCmdList.IsValid())
191   Записывает в Result значение InD3D12Device->CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_COPY, InOutTextureSampleToSetup->D3DCmdAllocator.GetReference(), nullptr, __uuidof(ID3D12CommandList), reinterpret_cast<void**>(InOutTextureSampleToSetup->D3DCmdList.GetInitReference()))
192   Если (FAILED(Result))
194     Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSampleFromDX12Resource(): CreateCommandList() failed with 0x%08x"), Result)
195     Возвращает false
197   Вызывает InOutTextureSampleToSetup->D3DCmdList->Close()
198   Ветка препроцессора — #if !UE_BUILD_SHIPPING
199     Вызывает InOutTextureSampleToSetup->D3DCmdList->SetName(TEXT("ElectraTextureSampleCmdList"))
205 Объявляет — D3D12_RESOURCE_DESC ResourceDesc;
206 Записывает в ResourceDesc значение InResource->GetDesc()
209 Объявляет — bool bOutputIsSRGB = true;
210 Если (auto Colorimetry = InOutTextureSampleToSetup->GetColorimetry())
212   Если (auto MPEGDef = Colorimetry->GetMPEGDefinition())
214     Записывает в bOutputIsSRGB значение (MPEGDef->TransferCharacteristics == 2)
217 Объявляет — const bool bIsTexture = ResourceDesc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D;
218 Объявляет — const FIntPoint TextureDim = bIsTexture ? FIntPoint{ static_cast<int>(MaxWidth), static_cast<int>(MaxHeight) } : InSampleDim;
219 Объявляет — const EElectraTextureSamplePixelEncoding FmtEnc = InOutTextureSampleToSetup->GetPixelFormatEncoding();
221 Объявляет — const bool bIsSRGB = bOutputIsSRGB && (FmtEnc == EElectraTextureSamplePixelEncoding::Native || FmtEnc == EElectraTextureSamplePixelEncoding::RGB || FmtEnc == EElectraTextureSamplePixelEncoding::RGBA);
223 Объявляет — uint32 BlockSizeX = 1;
224 Объявляет — uint32 BlockSizeY = 1;
225 Объявляет — DXGI_FORMAT DXGIFmt = DXGI_FORMAT_UNKNOWN;
226 Объявляет — const EPixelFormat PixelFormat = InOutTextureSampleToSetup->GetPixelFormat();
227 Выбор ветви — switch(PixelFormat)
229   Ветка PF_NV12
231     Записывает в DXGIFmt значение DXGI_FORMAT_NV12
232     Выходит из ближайшего цикла или switch — break;
234   Ветка PF_P010
236     Записывает в DXGIFmt значение DXGI_FORMAT_P010
237     Выходит из ближайшего цикла или switch — break;
239   Ветка PF_A16B16G16R16
241     Записывает в DXGIFmt значение DXGI_FORMAT_R16G16B16A16_UNORM
242     Выходит из ближайшего цикла или switch — break;
244   Ветка PF_R16G16B16A16_UNORM
246     Записывает в DXGIFmt значение DXGI_FORMAT_R16G16B16A16_UNORM
247     Выходит из ближайшего цикла или switch — break;
249   Ветка PF_A32B32G32R32F
251     Записывает в DXGIFmt значение DXGI_FORMAT_R32G32B32A32_FLOAT
252     Выходит из ближайшего цикла или switch — break;
254   Ветка PF_B8G8R8A8
256     Записывает в DXGIFmt значение bIsSRGB ? DXGI_FORMAT_B8G8R8A8_UNORM_SRGB : DXGI_FORMAT_B8G8R8A8_TYPELESS
257     Выходит из ближайшего цикла или switch — break;
259   Ветка PF_R8G8B8A8
261     Записывает в DXGIFmt значение bIsSRGB ? DXGI_FORMAT_R8G8B8A8_UNORM_SRGB : DXGI_FORMAT_R8G8B8A8_TYPELESS
262     Выходит из ближайшего цикла или switch — break;
264   Ветка PF_A2B10G10R10
266     Записывает в DXGIFmt значение DXGI_FORMAT_R10G10B10A2_UNORM
267     Выходит из ближайшего цикла или switch — break;
269   Ветка PF_DXT1
271     Записывает в DXGIFmt значение bIsSRGB ? DXGI_FORMAT_BC1_UNORM_SRGB : DXGI_FORMAT_BC1_UNORM
272     Записывает в BlockSizeX значение BlockSizeY = 4
273     Выходит из ближайшего цикла или switch — break;
275   Ветка PF_DXT5
277     Записывает в DXGIFmt значение bIsSRGB ? DXGI_FORMAT_BC3_UNORM_SRGB : DXGI_FORMAT_BC3_UNORM
278     Записывает в BlockSizeX значение BlockSizeY = 4
279     Выходит из ближайшего цикла или switch — break;
281   Ветка PF_BC4
283     Записывает в DXGIFmt значение DXGI_FORMAT_BC4_UNORM
284     Записывает в BlockSizeX значение BlockSizeY = 4
285     Выходит из ближайшего цикла или switch — break;
287   Ветка default
289     Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSampleFromDX12Resource(): Unexpected pixel format"))
290     Возвращает false
298 Объявляет — bool bIsCompatibleAsTexture = InOutTextureSampleToSetup->D3D12ResourcePool.IsValid() && InOutTextureSampleToSetup->D3D12ResourcePool->IsCompatibleAsTexture(MaxOutputBuffers + kElectraDecoderPipelineExtraFrames, MaxWidth, MaxHeight, DXGIFmt);
299 Если (!InOutTextureSampleToSetup->TextureDX12.IsValid() || TextureDim != InOutTextureSampleToSetup->TextureDX12Dim || !bIsCompatibleAsTexture)
302   Записывает в InOutTextureSampleToSetup->TextureDX12 значение nullptr
304   Объявляет — bool bPoolCompatible = InOutD3D12ResourcePool.IsValid() && InOutD3D12ResourcePool->IsCompatibleAsTexture(MaxOutputBuffers + kElectraDecoderPipelineExtraFrames, MaxWidth, MaxHeight, DXGIFmt);
305   Если (!InOutTextureSampleToSetup->D3D12ResourcePool.IsValid() || !bPoolCompatible)
307     Записывает в InOutD3D12ResourcePool значение MakeShared<FElectraMediaDecoderOutputBufferPool_DX12, ESPMode::ThreadSafe>(InD3D12Device, MaxOutputBuffers + kElectraDecoderPipelineExtraFrames, MaxWidth, MaxHeight, DXGIFmt, D3D12_HEAP_TYPE_DEFAULT)
308     Если (!InOutD3D12ResourcePool.IsValid())
310       Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSampleFromDX12Resource(): Could not allocate texture resource heap"))
311       Возвращает false
314   Записывает в InOutTextureSampleToSetup->D3D12ResourcePool значение InOutD3D12ResourcePool
316   Объявляет — FElectraMediaDecoderOutputBufferPool_DX12::FOutputData OutputData;
317   Если (!InOutTextureSampleToSetup->D3D12ResourcePool->AllocateOutputDataAsTexture(Result, ResultMsg, OutputData, TextureDim.X, TextureDim.Y, DXGIFmt))
319     Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSampleFromDX12Resource(): Could not allocate texture resource from heap (%x, %s)"), Result, *ResultMsg)
320     Возвращает false
323   Записывает в InOutTextureSampleToSetup->TextureDX12 значение OutputData.Resource
324   Ветка препроцессора — #if !UE_BUILD_SHIPPING
325     Вызывает InOutTextureSampleToSetup->TextureDX12->SetName(TEXT("ElectraTextureSampleOutputFrame"))
327   Записывает в InOutTextureSampleToSetup->D3DFence значение OutputData.Fence
328   Записывает в InOutTextureSampleToSetup->FenceValue значение OutputData.FenceValue
330   Записывает в InOutTextureSampleToSetup->TextureDX12Dim значение TextureDim
332 Иначе
335   Записывает в InOutTextureSampleToSetup->D3DFence значение InOutTextureSampleToSetup->D3D12ResourcePool->GetUpdatedBufferFence(InOutTextureSampleToSetup->FenceValue)
338 Записывает в InOutTextureSampleToSetup->FenceSignalled значение MakeShared<std::atomic<bool>>(false)
343 Вызывает InOutTextureSampleToSetup->D3DCmdAllocator->Reset()
344 Вызывает InOutTextureSampleToSetup->D3DCmdList->Reset(InOutTextureSampleToSetup->D3DCmdAllocator, nullptr)
346 Если (bIsTexture)
349   Вызывает InOutTextureSampleToSetup->D3DCmdList->CopyResource(InOutTextureSampleToSetup->TextureDX12, InResource)
351 Иначе
354   Если (PixelFormat == PF_NV12 || PixelFormat == PF_P010)
360     Объявляет — D3D12_BOX SrcBox;
361     Записывает в SrcBox.left значение 0
362     Записывает в SrcBox.top значение 0
363     Записывает в SrcBox.right значение InSampleDim.X
364     Записывает в SrcBox.bottom значение InSampleDim.Y
365     Записывает в SrcBox.back значение 1
366     Записывает в SrcBox.front значение 0
369     Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT SrcFootPrint{};
370     Записывает в SrcFootPrint.Offset значение 0
371     Записывает в SrcFootPrint.Footprint.Format значение (PixelFormat == PF_NV12) ? DXGI_FORMAT_R8_UNORM : DXGI_FORMAT_R16_UNORM
372     Записывает в SrcFootPrint.Footprint.Width значение InSampleDim.X
373     Записывает в SrcFootPrint.Footprint.Height значение InSampleDim.Y
374     Записывает в SrcFootPrint.Footprint.Depth значение 1
375     Записывает в SrcFootPrint.Footprint.RowPitch значение ResourcePitch
376     Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(InResource, SrcFootPrint);
377     Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DestCopyLocation(InOutTextureSampleToSetup->TextureDX12, 0);
378     Вызывает InOutTextureSampleToSetup->D3DCmdList->CopyTextureRegion(&DestCopyLocation, 0, 0, 0, &SourceCopyLocation, &SrcBox)
381     Записывает в SrcBox.right значение InSampleDim.X >> 1
382     Записывает в SrcBox.bottom значение InSampleDim.Y >> 1
383     Записывает в SourceCopyLocation.PlacedFootprint.Offset значение ResourcePitch * InSampleDim.Y
384     Записывает в SourceCopyLocation.PlacedFootprint.Footprint.Format значение (PixelFormat == PF_NV12) ? DXGI_FORMAT_R8G8_UNORM : DXGI_FORMAT_R16G16_UNORM
385     Записывает в SourceCopyLocation.PlacedFootprint.Footprint.Width значение InSampleDim.X >> 1
386     Записывает в SourceCopyLocation.PlacedFootprint.Footprint.Height значение InSampleDim.Y >> 1
387     Записывает в DestCopyLocation.SubresourceIndex значение 1
388     Вызывает InOutTextureSampleToSetup->D3DCmdList->CopyTextureRegion(&DestCopyLocation, 0, 0, 0, &SourceCopyLocation, &SrcBox)
390   Иначе
396     Объявляет — D3D12_BOX SrcBox;
397     Записывает в SrcBox.left значение 0
398     Записывает в SrcBox.top значение 0
399     Записывает в SrcBox.right значение InSampleDim.X
400     Записывает в SrcBox.bottom значение InSampleDim.Y
401     Записывает в SrcBox.back значение 1
402     Записывает в SrcBox.front значение 0
404     Объявляет — D3D12_PLACED_SUBRESOURCE_FOOTPRINT SrcFootPrint{};
405     Записывает в SrcFootPrint.Offset значение 0
406     Записывает в SrcFootPrint.Footprint.Format значение DXGIFmt
407     Записывает в SrcFootPrint.Footprint.Width значение Align(InSampleDim.X, BlockSizeX)
408     Записывает в SrcFootPrint.Footprint.Height значение Align(InSampleDim.Y, BlockSizeY)
409     Записывает в SrcFootPrint.Footprint.Depth значение 1
410     Записывает в SrcFootPrint.Footprint.RowPitch значение ResourcePitch
411     Объявляет — CD3DX12_TEXTURE_COPY_LOCATION SourceCopyLocation(InResource, SrcFootPrint);
412     Объявляет — CD3DX12_TEXTURE_COPY_LOCATION DestCopyLocation(InOutTextureSampleToSetup->TextureDX12, 0);
413     Вызывает InOutTextureSampleToSetup->D3DCmdList->CopyTextureRegion(&DestCopyLocation, 0, 0, 0, &SourceCopyLocation, &SrcBox)
417 Вызывает InOutTextureSampleToSetup->D3DCmdList->Close()
421 Вызывает TriggerDataCopy(InOutTextureSampleToSetup->TextureDX12, InResource, InOutTextureSampleToSetup->D3DCmdList, InOutTextureSampleToSetup->D3DCmdAllocator, InOutTextureSampleToSetup->D3DFence, InOutTextureSampleToSetup->FenceValue, InOutTextureSampleToSetup->FenceSignalled, OutputSync)
424 Если (!InOutTextureSampleToSetup->FinishInitialization())
426   Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSampleFromDX12Resource(): Unsupported pixel format encoding"))
427   Возвращает false
429 Возвращает true
```

<a id="sym-439706"></a>

## SetupOutputTextureSampleFromSharedTexture

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsElectraDecodersPlatformResources.cpp, строка 436 · function

```
bool SetupOutputTextureSampleFromSharedTexture(FString & OutErrorMessage,TSharedPtr<FElectraTextureSample,ESPMode::ThreadSafe> InOutTextureSampleToSetup,TRefCountPtr<ID3D11Device> InD3D11Device,TRefCountPtr<ID3D11DeviceContext> InDeviceContext,TRefCountPtr<ID3D11Texture2D> InDecoderTexture,uint32 InViewIndex,const FIntPoint & InOutputDim,const Electra::FParamDict & InParamDict)
```

AST · строки 436–518

```
442 Записывает в InOutTextureSampleToSetup->SourceType значение FElectraTextureSample::ESourceType::SharedTextureDX11
443 Вызывает InOutTextureSampleToSetup->ClearDX12Vars()
444 Вызывает InOutTextureSampleToSetup->ClearBufferVars()
447 Вызывает InOutTextureSampleToSetup->InitializeCommon(InParamDict)
449 Объявляет — const bool bNeedsNew = !InOutTextureSampleToSetup->TextureDX11.IsValid() || (InOutTextureSampleToSetup->SampleDim.X != InOutputDim.X || InOutTextureSampleToSetup->SampleDim.Y != InOutputDim.Y);
450 Если (bNeedsNew)
452   Записывает в InOutTextureSampleToSetup->SampleDim значение InOutputDim
454   Объявляет — D3D11_TEXTURE2D_DESC DecoderTextureDesc;
455   Вызывает InDecoderTexture->GetDesc(&DecoderTextureDesc)
458   Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
459   Записывает в TextureDesc.Width значение InOutputDim.X
460   Записывает в TextureDesc.Height значение InOutputDim.Y
461   Записывает в TextureDesc.MipLevels значение 1
462   Записывает в TextureDesc.ArraySize значение 1
463   Записывает в TextureDesc.Format значение DecoderTextureDesc.Format
464   Записывает в TextureDesc.SampleDesc.Count значение 1
465   Записывает в TextureDesc.SampleDesc.Quality значение 0
466   Записывает в TextureDesc.Usage значение D3D11_USAGE_DEFAULT
467   Записывает в TextureDesc.BindFlags значение 0
468   Записывает в TextureDesc.CPUAccessFlags значение 0
469   Записывает в TextureDesc.MiscFlags значение D3D11_RESOURCE_MISC_SHARED_KEYEDMUTEX
470   Если (FAILED(InD3D11Device->CreateTexture2D(&TextureDesc, nullptr, InOutTextureSampleToSetup->TextureDX11.GetInitReference())))
472     Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSampleFromSharedTexture(): CreateTexture2D() failed"))
473     Возвращает false
475   Записывает в InOutTextureSampleToSetup->D3D11Device значение InD3D11Device
479 Если (InOutTextureSampleToSetup->TextureDX11)
482   Объявляет — D3D11_BOX SrcBox;
483   Записывает в SrcBox.left значение 0
484   Записывает в SrcBox.top значение 0
485   Записывает в SrcBox.front значение 0
486   Записывает в SrcBox.right значение InOutputDim.X
487   Записывает в SrcBox.bottom значение InOutputDim.Y
488   Записывает в SrcBox.back значение 1
490   Объявляет — TRefCountPtr<IDXGIKeyedMutex> KeyedMutex;
491   Объявляет — HRESULT Result = InOutTextureSampleToSetup->TextureDX11->QueryInterface(_uuidof(IDXGIKeyedMutex), (void**)&KeyedMutex);
492   Если (KeyedMutex)
495     Записывает в Result значение KeyedMutex->AcquireSync(0, 0)
496     Если (Result == S_OK)
499       Вызывает InDeviceContext->CopySubresourceRegion(InOutTextureSampleToSetup->TextureDX11, 0, 0, 0, 0, InDecoderTexture, InViewIndex, &SrcBox)
502       Вызывает KeyedMutex->ReleaseSync(1)
507   Вызывает InDeviceContext->Flush()
511 Если (!InOutTextureSampleToSetup->FinishInitialization())
513   Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSampleFromSharedTexture(): Unsupported pixel format encoding"))
514   Возвращает false
517 Возвращает true
```

<a id="sym-439707"></a>

## SetupOutputTextureSampleFromBuffer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsElectraDecodersPlatformResources.cpp, строка 523 · function

```
bool SetupOutputTextureSampleFromBuffer(FString & OutErrorMessage,TSharedPtr<FElectraTextureSample,ESPMode::ThreadSafe> InOutTextureSampleToSetup,TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> InBuffer,uint32 InStride,const FIntPoint & InOutputDim,const Electra::FParamDict & InParamDict)
```

AST · строки 523–547

```
528 Записывает в InOutTextureSampleToSetup->SourceType значение FElectraTextureSample::ESourceType::Buffer
529 Вызывает InOutTextureSampleToSetup->ClearDX11Vars()
530 Вызывает InOutTextureSampleToSetup->ClearDX12Vars()
533 Вызывает InOutTextureSampleToSetup->InitializeCommon(InParamDict)
535 Записывает в InOutTextureSampleToSetup->Buffer значение MoveTemp(InBuffer)
536 Вызывает InOutTextureSampleToSetup->SetDim(InOutputDim)
537 Записывает в InOutTextureSampleToSetup->SampleDim значение InOutputDim
538 Записывает в InOutTextureSampleToSetup->Stride значение InStride
541 Если (!InOutTextureSampleToSetup->FinishInitialization())
543   Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSampleFromBuffer(): Unsupported pixel format encoding"))
544   Возвращает false
546 Возвращает true
```

<a id="sym-439708"></a>

## FElectraDecodersPlatformResourcesWindows::SetupOutputTextureSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsElectraDecodersPlatformResources.cpp, строка 552 · function

```
bool FElectraDecodersPlatformResourcesWindows::SetupOutputTextureSample(FString & OutErrorMessage,TSharedPtr<FElectraTextureSample,ESPMode::ThreadSafe> InOutTextureSampleToSetup,TSharedPtr<IElectraDecoderVideoOutput,ESPMode::ThreadSafe> InDecoderOutput,TSharedPtr<Electra::FParamDict,ESPMode::ThreadSafe> InOutBufferPropertes,FElectraDecodersPlatformResourcesWindows::IDecoderPlatformResource * InPlatformResource)
```

AST · строки 552–872

```
554 Если (!InOutTextureSampleToSetup.IsValid() || !InDecoderOutput.IsValid() || !InOutBufferPropertes.IsValid() || !InPlatformResource)
556   Записывает в OutErrorMessage значение TEXT("Bad parameter")
557   Возвращает false
560 Объявляет — TMap<FString, FVariant> ExtraValues;
561 Вызывает InDecoderOutput->GetExtraValues(ExtraValues)
562 Объявляет — const int32 Width = InDecoderOutput->GetDecodedWidth();
563 Объявляет — const int32 Height = InDecoderOutput->GetDecodedHeight();
565 Объявляет — FElectraVideoDecoderOutputCropValues Crop = InDecoderOutput->GetCropValues();
566 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Width, Electra::FVariantValue((int64)InDecoderOutput->GetWidth()))
567 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Height, Electra::FVariantValue((int64)InDecoderOutput->GetHeight()))
568 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::CropLeft, Electra::FVariantValue((int64)Crop.Left))
569 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::CropRight, Electra::FVariantValue((int64)Crop.Right))
570 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::CropTop, Electra::FVariantValue((int64)Crop.Top))
571 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::CropBottom, Electra::FVariantValue((int64)Crop.Bottom))
572 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::AspectRatio, Electra::FVariantValue((double)InDecoderOutput->GetAspectRatioW() / (double)InDecoderOutput->GetAspectRatioH()))
573 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::AspectW, Electra::FVariantValue((int64)InDecoderOutput->GetAspectRatioW()))
574 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::AspectH, Electra::FVariantValue((int64)InDecoderOutput->GetAspectRatioH()))
575 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::FPSNumerator, Electra::FVariantValue((int64)InDecoderOutput->GetFrameRateNumerator()))
576 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::FPSDenominator, Electra::FVariantValue((int64)InDecoderOutput->GetFrameRateDenominator()))
577 Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::BitsPerComponent, Electra::FVariantValue((int64)InDecoderOutput->GetNumberOfBits()))
582 Объявляет — IElectraDecoderVideoOutputImageBuffers* ImageBuffers = reinterpret_cast<IElectraDecoderVideoOutputImageBuffers*>(InDecoderOutput->GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType::ImageBuffers));
583 Если (ImageBuffers != nullptr)
586   Объявляет — int32 NumImageBuffers = ImageBuffers->GetNumberOfBuffers();
587   Вызывает check(NumImageBuffers == 1 || NumImageBuffers == 2)
590   Объявляет — EPixelFormat RHIPixFmt = ImageBuffers->GetBufferFormatByIndex(0);
591   Вызывает check(RHIPixFmt != EPixelFormat::PF_Unknown)
592   Объявляет — EElectraTextureSamplePixelEncoding DecPixEnc = ImageBuffers->GetBufferEncodingByIndex(0);
594   Объявляет — int32 Pitch = ImageBuffers->GetBufferPitchByIndex(0);
595   Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::PixelFormat, Electra::FVariantValue((int64)RHIPixFmt))
596   Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::PixelEncoding, Electra::FVariantValue((int64)DecPixEnc))
597   Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Pitch, Electra::FVariantValue((int64)Pitch))
599   Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::PixelDataScale, Electra::FVariantValue((double)ElectraDecodersUtil::GetVariantValueSafeDouble(ExtraValues, TEXT("pix_datascale"), 1.0)))
601   Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe> ColorBuffer = ImageBuffers->GetBufferDataByIndex(0);
602   Если (ColorBuffer.IsValid() && ColorBuffer->Num())
607     Возвращает SetupOutputTextureSampleFromBuffer(OutErrorMessage, InOutTextureSampleToSetup, ColorBuffer, Pitch, // Buffer stride FIntPoint(Width, Height), // Buffer dimensions *InOutBufferPropertes)
612   Иначе
614     Объявляет — TRefCountPtr<IUnknown> TextureCommon(static_cast<IUnknown*>(ImageBuffers->GetBufferTextureByIndex(0)));
615     Если (TextureCommon.IsValid())
617       Объявляет — HRESULT Result;
618       Если (InPlatformResource->D3DVersionTimes1000 >= 12000)
620         Объявляет — TRefCountPtr<ID3D12Device> D3D12Device(static_cast<ID3D12Device*>(InPlatformResource->D3DDevice));
623         Объявляет — TRefCountPtr<ID3D12Resource> Resource;
624         Записывает в Result значение TextureCommon->QueryInterface(__uuidof(ID3D12Resource), (void**)Resource.GetInitReference())
625         Если (SUCCEEDED(Result))
632           Объявляет — FElectraDecoderOutputSync OutputSync;
633           Вызывает ImageBuffers->GetBufferTextureSyncByIndex(0, OutputSync)
635           Возвращает SetupOutputTextureSampleFromDX12Resource(OutErrorMessage, InOutTextureSampleToSetup, D3D12Device, Resource, Pitch, OutputSync, FIntPoint(Width, Height), *InOutBufferPropertes, InPlatformResource->D3D12ResourcePool, InPlatformResource->MaxWidth, InPlatformResource->MaxHeight, InPlatformResource->MaxOutputBuffers)
642       Объявляет — TRefCountPtr<ID3D11Texture2D> TextureD3D11;
643       Записывает в Result значение TextureCommon->QueryInterface(__uuidof(ID3D11Texture2D), (void**)TextureD3D11.GetInitReference())
644       Если (SUCCEEDED(Result))
649         Объявляет — ID3D11Device* Device = reinterpret_cast<ID3D11Device*>(InDecoderOutput->GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType::DXDevice));
650         Объявляет — ID3D11DeviceContext* DeviceContext = reinterpret_cast<ID3D11DeviceContext*>(InDecoderOutput->GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType::DXDeviceContext));
651         Если (Device && DeviceContext)
653           Объявляет — const uint32 ViewIndex = 0;
654           Возвращает SetupOutputTextureSampleFromSharedTexture(OutErrorMessage, InOutTextureSampleToSetup, Device, DeviceContext, TextureD3D11, ViewIndex, FIntPoint(InDecoderOutput->GetWidth(), InDecoderOutput->GetHeight()), *InOutBufferPropertes)
666 Иначе
666   Если (InDecoderOutput->GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType::MFSample))
669     Объявляет — int32 DXVersion = (int32)ElectraDecodersUtil::GetVariantValueSafeI64(ExtraValues, TEXT("dxversion"), 0);
670     Объявляет — bool bIsSW = !!ElectraDecodersUtil::GetVariantValueSafeI64(ExtraValues, TEXT("sw"), 0);
672     Объявляет — HRESULT Result;
674     Если ((DXVersion == 0 || DXVersion >= 11000) && !bIsSW)
676       Объявляет — TRefCountPtr<IMFSample> DecodedOutputSample = reinterpret_cast<IMFSample*>(InDecoderOutput->GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType::MFSample));
678       Объявляет — DWORD BuffersNum = 0;
679       Если ((Result = DecodedOutputSample->GetBufferCount(&BuffersNum)) != S_OK)
681         Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): GetBufferCount() failed with %08x"), Result)
682         Возвращает false
684       Если (BuffersNum != 1)
686         Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): GetBufferCount() returned %u buffers instead of 1"), BuffersNum)
687         Возвращает false
689       Объявляет — TRefCountPtr<IMFMediaBuffer> Buffer;
690       Если ((Result = DecodedOutputSample->GetBufferByIndex(0, Buffer.GetInitReference())) != S_OK)
692         Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): GetBufferByIndex() failed with %08x"), Result)
693         Возвращает false
695       Объявляет — TRefCountPtr<IMFDXGIBuffer> DXGIBuffer;
696       Если ((Result = Buffer->QueryInterface(__uuidof(IMFDXGIBuffer), (void**)DXGIBuffer.GetInitReference())) != S_OK)
698         Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): QueryInterface(IMFDXGIBuffer) failed with %08x"), Result)
699         Возвращает false
701       Объявляет — TRefCountPtr<ID3D11Texture2D> Texture2D;
702       Если ((Result = DXGIBuffer->GetResource(IID_PPV_ARGS(Texture2D.GetInitReference()))) != S_OK)
704         Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): GetResource(ID3D11Texture2D) failed with %08x"), Result)
705         Возвращает false
707       Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
708       Вызывает Texture2D->GetDesc(&TextureDesc)
709       Если (TextureDesc.Format != DXGI_FORMAT_NV12 && TextureDesc.Format != DXGI_FORMAT_P010)
711         Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): GetDesc() did not return NV12 or P010 format as expected"))
712         Возвращает false
715       Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::PixelFormat, Electra::FVariantValue((int64)(TextureDesc.Format == DXGI_FORMAT_NV12 ? EPixelFormat::PF_NV12 : EPixelFormat::PF_P010)))
716       Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::BitsPerComponent, Electra::FVariantValue((int64)(TextureDesc.Format == DXGI_FORMAT_NV12 ? 8 : 10)))
718       Если (DXVersion == 0 || DXVersion >= 12000)
725         Объявляет — TRefCountPtr<IMF2DBuffer> Buffer2D;
726         Если ((Result = Buffer->QueryInterface(__uuidof(IMF2DBuffer), (void**)Buffer2D.GetInitReference())) != S_OK)
728           Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): QueryInterface(IMF2DBuffer) failed with %08x"), Result)
729           Возвращает false
732         Объявляет — uint8* Data = nullptr;
733         Объявляет — LONG Pitch = 0;
734         Если ((Result = Buffer2D->Lock2D(&Data, &Pitch)) != S_OK)
736           Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): Lock2D(IMF2DBuffer) failed with %08x"), Result)
737           Возвращает false
740         Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Pitch, Electra::FVariantValue((int64)Pitch))
742         Объявляет — const int32 HeightYUV = Height;
743         Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe> DataCopy = MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>(MakeArrayView<uint8>(Data, Pitch * HeightYUV));
744         Если ((Result = Buffer2D->Unlock2D()) != S_OK)
746           Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): Unlock2D(IMF2DBuffer) failed with %08x"), Result)
747           Возвращает false
749         Возвращает SetupOutputTextureSampleFromBuffer(OutErrorMessage, InOutTextureSampleToSetup, DataCopy, Pitch, // Buffer stride FIntPoint(Width, HeightYUV), // Buffer dimensions *InOutBufferPropertes)
755       Иначе
760         Вызывает check(DXVersion >= 11000)
766         Объявляет — ID3D11Device* Device = reinterpret_cast<ID3D11Device*>(InDecoderOutput->GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType::DXDevice));
767         Объявляет — ID3D11DeviceContext* DeviceContext = reinterpret_cast<ID3D11DeviceContext*>(InDecoderOutput->GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType::DXDeviceContext));
768         Если (Device && DeviceContext)
770           Объявляет — uint32 ViewIndex = 0;
771           Если ((Result = DXGIBuffer->GetSubresourceIndex(&ViewIndex)) != S_OK)
773             Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): GetSubresourceIndex failed with %08x"), Result)
774             Возвращает false
777           Возвращает SetupOutputTextureSampleFromSharedTexture(OutErrorMessage, InOutTextureSampleToSetup, Device, DeviceContext, Texture2D, ViewIndex, FIntPoint(InDecoderOutput->GetWidth(), InDecoderOutput->GetHeight()), *InOutBufferPropertes)
784     Иначе
784       Если (bIsSW)
789         Объявляет — TRefCountPtr<IMFSample> DecodedOutputSample = reinterpret_cast<IMFSample*>(InDecoderOutput->GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType::MFSample));
791         Объявляет — DWORD BuffersNum = 0;
792         Если ((Result = DecodedOutputSample->GetBufferCount(&BuffersNum)) != S_OK)
794           Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): GetBufferCount() failed with %08x"), Result)
795           Возвращает false
797         Если (BuffersNum != 1)
799           Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): GetBufferCount() returned %u buffers instead of 1"), BuffersNum)
800           Возвращает false
802         Объявляет — TRefCountPtr<IMFMediaBuffer> Buffer;
803         Если ((Result = DecodedOutputSample->GetBufferByIndex(0, Buffer.GetInitReference())) != S_OK)
805           Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): GetBufferByIndex() failed with %08x"), Result)
806           Возвращает false
810         Объявляет — EPixelFormat PixFmt = static_cast<EPixelFormat>(ElectraDecodersUtil::GetVariantValueSafeI64(ExtraValues, TEXT("pixfmt"), (int64)EPixelFormat::PF_NV12));
811         Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::PixelFormat, Electra::FVariantValue((int64)PixFmt))
812         Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::BitsPerComponent, Electra::FVariantValue((int64)((PixFmt == EPixelFormat::PF_NV12) ? 8 : 10)))
814         Объявляет — TRefCountPtr<IMF2DBuffer> Buffer2D;
815         Если ((Result = Buffer->QueryInterface(__uuidof(IMF2DBuffer), (void**)Buffer2D.GetInitReference())) == S_OK)
817           Объявляет — uint8* Data = nullptr;
818           Объявляет — LONG Pitch = 0;
819           Если ((Result = Buffer2D->Lock2D(&Data, &Pitch)) != S_OK)
821             Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): Lock2D(IMF2DBuffer) failed with %08x"), Result)
822             Возвращает false
825           Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Pitch, Electra::FVariantValue((int64)Pitch))
827           Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe> DataCopy = MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>(MakeArrayView<uint8>(Data, Pitch * Height));
828           Если ((Result = Buffer2D->Unlock2D()) != S_OK)
830             Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): Unlock2D(IMF2DBuffer) failed with %08x"), Result)
831             Возвращает false
834           Возвращает SetupOutputTextureSampleFromBuffer(OutErrorMessage, InOutTextureSampleToSetup, DataCopy, Pitch, // Buffer stride FIntPoint(Width, Height), // Buffer dimensions *InOutBufferPropertes)
840         Иначе
842           Объявляет — DWORD BufferSize = 0;
843           Объявляет — uint8* Data = nullptr;
844           Если ((Result = Buffer->GetCurrentLength(&BufferSize)) != S_OK)
846             Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): GetCurrentLength() failed with %08x"), Result)
847             Возвращает false
849           Если ((Result = Buffer->Lock(&Data, NULL, NULL)) != S_OK)
851             Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): Lock(IMFMediaBuffer) failed with %08x"), Result)
852             Возвращает false
854           Объявляет — TSharedPtr<TArray64<uint8>, ESPMode::ThreadSafe> DataCopy = MakeShared<TArray64<uint8>, ESPMode::ThreadSafe>(MakeArrayView<uint8>(Data, BufferSize));
855           Если ((Result = Buffer->Unlock()) != S_OK)
857             Записывает в OutErrorMessage значение FString::Printf(TEXT("SetupOutputTextureSample(): Unlock(IMFMediaBuffer) failed with %08x"), Result)
858             Возвращает false
860           Объявляет — int32 Pitch = Width * ((PixFmt == EPixelFormat::PF_NV12) ? 1 : 2);
861           Вызывает InOutBufferPropertes->Set(IDecoderOutputOptionNames::Pitch, Electra::FVariantValue((int64)Pitch))
862           Возвращает SetupOutputTextureSampleFromBuffer(OutErrorMessage, InOutTextureSampleToSetup, DataCopy, Pitch, // Buffer stride FIntPoint(Width, Height), // Buffer dimensions *InOutBufferPropertes)
871 Возвращает false
```

<a id="sym-439709"></a>

## FPlatformElectraDecodersWindows::Startup

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsPlatformElectraDecoders.cpp, строка 27 · function

```
void FPlatformElectraDecodersWindows::Startup()
```

AST · строки 27–58

```
30 Если (!FPlatformMisc::VerifyWindowsVersion(6, 2))
32   Вызывает UE_LOGF(LogElectraDecoders, Error, "Need at least Windows 8.0.")
33   Завершает вызов без значения
36 Если (GDynamicRHI == nullptr || RHIGetInterfaceType() == ERHIInterfaceType::Null)
38   Вызывает UE_LOGF(LogElectraDecoders, Log, "No or only dummy dynamic RHI detected, cannot use Electra decoders without RHI.")
39   Завершает вызов без значения
43 Если (!(FPlatformProcess::GetDllHandle(TEXT("mf.dll")) && FPlatformProcess::GetDllHandle(TEXT("mfplat.dll")) && FPlatformProcess::GetDllHandle(TEXT("msmpeg2vdec.dll")) && FPlatformProcess::GetDllHandle(TEXT("MSAudDecMFT.dll"))))
48   Вызывает UE_LOGF(LogElectraDecoders, Warning, "Could not load Media Foundation. One or more of these dlls not found - mf.dll, mfplat.dll, msmpeg2vdec.dll, MSAudDecMFT.dll. Usually this indicators running on a Windows Server OS.")
49   Завершает вызов без значения
51 Объявляет — HRESULT Result = MFStartup(MF_VERSION);
52 Если (FAILED(Result))
54   Вызывает UE_LOGF(LogElectraDecoders, Error, "MFStartup failed with 0x%08x", Result)
55   Завершает вызов без значения
57 Записывает в PlatformElectraDecodersWindows::bMFInitialized значение true
```

<a id="sym-439710"></a>

## FPlatformElectraDecodersWindows::Shutdown

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsPlatformElectraDecoders.cpp, строка 60 · function

```
void FPlatformElectraDecodersWindows::Shutdown()
```

AST · строки 60–69

```
62 Вызывает PlatformElectraDecodersWindows::Factories.Empty()
64 Если (PlatformElectraDecodersWindows::bMFInitialized)
66   Записывает в PlatformElectraDecodersWindows::bMFInitialized значение false
67   Вызывает MFShutdown()
```

<a id="sym-439711"></a>

## FPlatformElectraDecodersWindows::RegisterWithCodecFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsPlatformElectraDecoders.cpp, строка 71 · function

```
void FPlatformElectraDecodersWindows::RegisterWithCodecFactory(IElectraCodecRegistry * InCodecFactoryToRegisterWith)
```

AST · строки 71–94

```
73 Вызывает check(InCodecFactoryToRegisterWith)
74 Если (InCodecFactoryToRegisterWith && PlatformElectraDecodersWindows::bMFInitialized)
76   Ветка препроцессора — #ifdef ELECTRA_DECODERS_ENABLE_DX
77     Объявляет — auto RegisterFactory = [&](TSharedPtr<IElectraCodecFactory, ESPMode::ThreadSafe> InFactory) -> void { if (InFactory.IsValid()) { PlatformElectraDecodersWindows::Factories.Emplace(InFactory); InCodecFactoryToRegisterWith->AddCodecFactory(InFactory); } };
87     Вызывает RegisterFactory(FH264VideoDecoderWindows::CreateFactory())
89     Вызывает RegisterFactory(FH265VideoDecoderWindows::CreateFactory())
91     Вызывает RegisterFactory(FAACAudioDecoderWindows::CreateFactory())
```

<a id="sym-439712"></a>

## FPlatformElectraDecodersWindows::RegisterWithCodecFactory::__anon957f7a8b0102

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsPlatformElectraDecoders.cpp, строка 78 · function

```
void FPlatformElectraDecodersWindows::RegisterWithCodecFactory::__anon957f7a8b0102(TSharedPtr<IElectraCodecFactory, ESPMode::ThreadSafe> InFactory)
```

Лямбда AST · строки 78–84

```
77 Захват лямбды — [&]
79 Если (InFactory.IsValid())
81   Вызывает PlatformElectraDecodersWindows::Factories.Emplace(InFactory)
82   Вызывает InCodecFactoryToRegisterWith->AddCodecFactory(InFactory)
```

<a id="sym-439713"></a>

## FPlatformElectraDecodersWindows::Startup

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsPlatformElectraDecoders.h, строка 12 · prototype

```
void FPlatformElectraDecodersWindows::Startup()
```

[Разбор связанной реализации](symbols-0440.md#sym-439709)

<a id="sym-439714"></a>

## FPlatformElectraDecodersWindows::Shutdown

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsPlatformElectraDecoders.h, строка 13 · prototype

```
void FPlatformElectraDecodersWindows::Shutdown()
```

[Разбор связанной реализации](symbols-0440.md#sym-439710)

<a id="sym-439715"></a>

## FPlatformElectraDecodersWindows::RegisterWithCodecFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsPlatformElectraDecoders.h, строка 14 · prototype

```
void FPlatformElectraDecodersWindows::RegisterWithCodecFactory(IElectraCodecRegistry * InCodecFactoryToRegisterWith)
```

[Разбор связанной реализации](symbols-0440.md#sym-439711)

<a id="sym-439716"></a>

## FElectraVideoDecoderDXDeviceContext::Release

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsPlatformHeaders_Video_DX.h, строка 33 · function

```
void FElectraVideoDecoderDXDeviceContext::Release()
```

AST · строки 33–37

```
35 Вызывает DxDevice.SafeRelease()
36 Вызывает DxDeviceContext.SafeRelease()
```

<a id="sym-439717"></a>

## FElectraVideoDecoderDXDeviceContext::SetDeviceAndContext

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/WindowsPlatformHeaders_Video_DX.h, строка 38 · function

```
void FElectraVideoDecoderDXDeviceContext::SetDeviceAndContext(void * InDxDevice,void * InDxDeviceContext)
```

AST · строки 38–42

```
40 Записывает в DxDevice значение reinterpret_cast<ID3D11Device*>(InDxDevice)
41 Записывает в DxDeviceContext значение reinterpret_cast<ID3D11DeviceContext*>(InDxDeviceContext)
```

<a id="sym-439718"></a>

## FAACAudioDecoderFactoryWindows::~FAACAudioDecoderFactoryWindows

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/aac/AAC_AudioDecoder_Windows.cpp, строка 14 · function

```
FAACAudioDecoderFactoryWindows::~FAACAudioDecoderFactoryWindows()
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-439719"></a>

## FAACAudioDecoderFactoryWindows::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/aac/AAC_AudioDecoder_Windows.cpp, строка 17 · function

```
void FAACAudioDecoderFactoryWindows::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление IElectraAudioDecoderAAC_DX::GetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает IElectraAudioDecoderAAC_DX::GetConfigurationOptions(OutOptions)
```

<a id="sym-439720"></a>

## FAACAudioDecoderFactoryWindows::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/aac/AAC_AudioDecoder_Windows.cpp, строка 22 · function

```
int32 FAACAudioDecoderFactoryWindows::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST с фрагментами · строки 22–49

```
24 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Audio || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FAudio>())
26   Возвращает 0
28 Если (InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('m','p','4','a'))
30   Возвращает 0
33 Объявляет — const Electra::FCodecTypeFormat::FAudio& ai = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FAudio>();
34 Если (ai.ObjectType.IsType<Electra::FCodecTypeFormat::FAudio::FMPEGObjectType>())
37   Объявляет — const Electra::FCodecTypeFormat::FAudio::FMPEGObjectType& OT(ai.ObjectType.Get<Electra::FCodecTypeFormat::FAudio::FMPEGObjectType>());
38   Если (OT.ObjectType != 0x40 || (OT.AudioObjectType != 2 && OT.AudioObjectType != 5 && OT.AudioObjectType != 29))
40     Возвращает 0
44 Если (ai.NumChannels > 6 || ai.ChannelConfiguration > 6)
46   Возвращает 0
48 Возвращает 1
```

<a id="sym-439721"></a>

## FAACAudioDecoderFactoryWindows::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/aac/AAC_AudioDecoder_Windows.cpp, строка 51 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FAACAudioDecoderFactoryWindows::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 51–54

```
53 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FAudio>() ? IElectraAudioDecoderAAC_DX::Create(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-439722"></a>

## FAACAudioDecoderFactoryWindows::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/aac/AAC_AudioDecoder_Windows.cpp, строка 57 · function

```
const IProviderInformation & FAACAudioDecoderFactoryWindows::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 57–58

```
58 Возвращает *this
```

<a id="sym-439723"></a>

## FAACAudioDecoderFactoryWindows::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/aac/AAC_AudioDecoder_Windows.cpp, строка 59 · function

```
FString FAACAudioDecoderFactoryWindows::GetName() const
```

AST · строки 59–60

```
60 Возвращает FString(TEXT("Media Foundation"))
```

<a id="sym-439724"></a>

## FAACAudioDecoderFactoryWindows::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/aac/AAC_AudioDecoder_Windows.cpp, строка 61 · function

```
FString FAACAudioDecoderFactoryWindows::GetVersion() const
```

AST · строки 61–62

```
62 Возвращает (FString())
```

<a id="sym-439725"></a>

## FAACAudioDecoderFactoryWindows::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/aac/AAC_AudioDecoder_Windows.cpp, строка 63 · function

```
FString FAACAudioDecoderFactoryWindows::GetImplementation() const
```

AST · строки 63–64

```
64 Возвращает (FString(TEXT("Windows")))
```

<a id="sym-439726"></a>

## FAACAudioDecoderFactoryWindows::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/aac/AAC_AudioDecoder_Windows.cpp, строка 65 · function

```
FString FAACAudioDecoderFactoryWindows::GetVendor() const
```

AST · строки 65–66

```
66 Возвращает FString(TEXT("Microsoft"))
```

<a id="sym-439727"></a>

## FAACAudioDecoderWindows::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/aac/AAC_AudioDecoder_Windows.cpp, строка 70 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FAACAudioDecoderWindows::CreateFactory()
```

AST · строки 70–73

```
72 Возвращает MakeShared<FAACAudioDecoderFactoryWindows, ESPMode::ThreadSafe>()
```

<a id="sym-439728"></a>

## FAACAudioDecoderWindows::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/aac/AAC_AudioDecoder_Windows.h, строка 12 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FAACAudioDecoderWindows::CreateFactory()
```

[Разбор связанной реализации](symbols-0440.md#sym-439727)

<a id="sym-439729"></a>

## FH264VideoDecoderFactoryWindows::~FH264VideoDecoderFactoryWindows

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 47 · function

```
FH264VideoDecoderFactoryWindows::~FH264VideoDecoderFactoryWindows()
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-439730"></a>

## FH264VideoDecoderFactoryWindows::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 50 · function

```
void FH264VideoDecoderFactoryWindows::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление IElectraVideoDecoderH264_DX::PlatformGetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает IElectraVideoDecoderH264_DX::PlatformGetConfigurationOptions(OutOptions)
```

<a id="sym-439731"></a>

## FH264VideoDecoderFactoryWindows::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 55 · function

```
int32 FH264VideoDecoderFactoryWindows::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 55–102

```
57 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
59   Возвращает 0
61 Если (InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('a','v','c','1') && InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('a','v','c','3'))
63   Возвращает 0
66 Объявляет — const Electra::FCodecTypeFormat::FVideo& vi = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
67 Объявляет — int32 Width = (int32)vi.Width;
68 Объявляет — int32 Height = (int32)vi.Height;
69 Объявляет — double fps = vi.FrameRate.IsValid() ? vi.FrameRate.AsDecimal() : 0.0;
72 Объявляет — TArray<IElectraVideoDecoderH264_DX::FSupportedConfiguration> Configs;
73 Вызывает IElectraVideoDecoderH264_DX::PlatformGetSupportedConfigurations(Configs)
74 Объявляет — bool bSupported = false;
75 Цикл — for(int32 i=0; i<Configs.Num(); ++i)
77   Объявляет — const IElectraVideoDecoderH264_DX::FSupportedConfiguration& Cfg = Configs[i];
78   Если (Cfg.Profile == vi.Profile.Profile)
80     Если (vi.Profile.Level > (uint32)Cfg.Level)
82       Переходит к следующей итерации — continue;
84     Если (ElectraDecodersUtil::ExceedsMaxDimensions(Width, Height, Cfg.Width, Cfg.Height))
86       Переходит к следующей итерации — continue;
88     Если (fps > 0.0 && Cfg.FramesPerSecond && (int32)fps > Cfg.FramesPerSecond)
90       Переходит к следующей итерации — continue;
92     Если (Cfg.Num16x16Macroblocks && ((Align(Width, 16) * Align(Height, 16)) / 256) > Cfg.Num16x16Macroblocks)
94       Переходит к следующей итерации — continue;
96     Записывает в bSupported значение true
97     Выходит из ближайшего цикла или switch — break;
101 Возвращает bSupported ? 1 : 0
```

<a id="sym-439732"></a>

## FH264VideoDecoderFactoryWindows::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 104 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FH264VideoDecoderFactoryWindows::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 104–107

```
106 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? IElectraVideoDecoderH264_DX::Create(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-439733"></a>

## FH264VideoDecoderFactoryWindows::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 110 · function

```
const IProviderInformation & FH264VideoDecoderFactoryWindows::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 110–111

```
111 Возвращает *this
```

<a id="sym-439734"></a>

## FH264VideoDecoderFactoryWindows::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 112 · function

```
FString FH264VideoDecoderFactoryWindows::GetName() const
```

AST · строки 112–113

```
113 Возвращает FString(TEXT("Media Foundation"))
```

<a id="sym-439735"></a>

## FH264VideoDecoderFactoryWindows::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 114 · function

```
FString FH264VideoDecoderFactoryWindows::GetVersion() const
```

AST · строки 114–115

```
115 Возвращает (FString())
```

<a id="sym-439736"></a>

## FH264VideoDecoderFactoryWindows::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 116 · function

```
FString FH264VideoDecoderFactoryWindows::GetImplementation() const
```

AST · строки 116–117

```
117 Возвращает (FString(TEXT("Windows")))
```

<a id="sym-439737"></a>

## FH264VideoDecoderFactoryWindows::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 118 · function

```
FString FH264VideoDecoderFactoryWindows::GetVendor() const
```

AST · строки 118–119

```
119 Возвращает FString(TEXT("Microsoft"))
```

<a id="sym-439738"></a>

## FH264VideoDecoderWindows::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 123 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH264VideoDecoderWindows::CreateFactory()
```

AST · строки 123–130

```
125 Если (IElectraVideoDecoderH264_DX::PlatformStaticInitialize())
127   Возвращает MakeShared<FH264VideoDecoderFactoryWindows, ESPMode::ThreadSafe>()
129 Возвращает nullptr
```

<a id="sym-439739"></a>

## IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::~FPlatformHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 147 · function

```
IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::~FPlatformHandle()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает Close()
```

<a id="sym-439740"></a>

## IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::GetDXVersionTimes1000

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 151 · function

```
int32 IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::GetDXVersionTimes1000() const
```

AST · строки 151–152

```
152 Возвращает DXVersion
```

<a id="sym-439741"></a>

## IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::GetMFTransform

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 153 · function

```
void * IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::GetMFTransform() const
```

Возвращает результат MFT.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–154

```
154 Возвращает MFT.GetReference()
```

<a id="sym-439742"></a>

## IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::GetDXDevice

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 155 · function

```
void * IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::GetDXDevice() const
```

Возвращает результат Ctx.DxDevice.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–156

```
156 Возвращает Ctx.DxDevice.GetReference()
```

<a id="sym-439743"></a>

## IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::GetDXDeviceContext

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 157 · function

```
void * IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::GetDXDeviceContext() const
```

Возвращает результат Ctx.DxDeviceContext.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–158

```
158 Возвращает Ctx.DxDeviceContext.GetReference()
```

<a id="sym-439744"></a>

## IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::IsSoftware

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 159 · function

```
bool IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::IsSoftware() const
```

AST · строки 159–160

```
160 Возвращает bIsSW
```

<a id="sym-439745"></a>

## IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 162 · function

```
void IElectraVideoDecoderH264_DX_Platform::FPlatformHandle::Close()
```

AST · строки 162–167

```
164 Вызывает MFT.SafeRelease()
165 Вызывает Ctx.Release()
166 Вызывает DxDeviceManager.SafeRelease()
```

<a id="sym-439746"></a>

## IElectraVideoDecoderH264_DX::PlatformStaticInitialize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 179 · function

```
bool IElectraVideoDecoderH264_DX::PlatformStaticInitialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 179–182

```
181 Возвращает true
```

<a id="sym-439747"></a>

## IElectraVideoDecoderH264_DX::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 184 · function

```
void IElectraVideoDecoderH264_DX::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

AST · строки 184–199

```
186 Если (IElectraVideoDecoderH264_DX_Platform::bDecoderConfigurationsDirty)
188   Вызывает IElectraVideoDecoderH264_DX_Platform::DecoderConfigurations.Empty()
190   Вызывает IElectraVideoDecoderH264_DX_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH264_DX::FSupportedConfiguration(66, 52, 120, 4096, 2304, 0 /*1280*720 / 256*/))
192   Вызывает IElectraVideoDecoderH264_DX_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH264_DX::FSupportedConfiguration(77, 52, 120, 4096, 2304, 0 /*1280*720 / 256*/))
194   Вызывает IElectraVideoDecoderH264_DX_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH264_DX::FSupportedConfiguration(100, 52, 120, 4096, 2304, 0 /*1280*720 / 256*/))
196   Записывает в IElectraVideoDecoderH264_DX_Platform::bDecoderConfigurationsDirty значение false
198 Записывает в OutSupportedConfigurations значение IElectraVideoDecoderH264_DX_Platform::DecoderConfigurations
```

<a id="sym-439748"></a>

## IElectraVideoDecoderH264_DX::PlatformGetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 201 · function

```
void IElectraVideoDecoderH264_DX::PlatformGetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 201–206

```
203 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)8))
204 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(false))
205 Вызывает OutOptions.Emplace(IElectraDecoderFeature::SupportsDroppingOutput, FVariant(true))
```

<a id="sym-439749"></a>

## IElectraVideoDecoderH264_DX::PlatformCreateMFDecoderTransform

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 209 · function

```
IElectraDecoder::FError IElectraVideoDecoderH264_DX::PlatformCreateMFDecoderTransform(IPlatformHandle ** OutPlatformHandle,const TMap<FString,FVariant> & InOptions)
```

AST · строки 209–410

```
211 Объявляет — IElectraDecoder::FError Error;
212 Вызывает check(OutPlatformHandle)
213 Если (OutPlatformHandle)
215   Записывает в *OutPlatformHandle значение nullptr
217 Если (OutPlatformHandle)
220   Если (FPlatformMisc::VerifyWindowsVersion(6, 2))
222     Объявляет — TUniquePtr<IElectraVideoDecoderH264_DX_Platform::FPlatformHandle> pfh = MakeUnique<IElectraVideoDecoderH264_DX_Platform::FPlatformHandle>();
225     Объявляет — HRESULT hr;
226     Объявляет — MFT_REGISTER_TYPE_INFO MediaInputInfo { MFMediaType_Video, MFVideoFormat_H264 };
227     Объявляет — TRefCountPtr<IMFAttributes> Attributes;
228     Объявляет — IMFActivate** ActivateObjects = nullptr;
229     Объявляет — UINT32 NumActivateObjects = 0;
230     Если ((hr = MFTEnumEx(MFT_CATEGORY_VIDEO_DECODER, MFT_ENUM_FLAG_SYNCMFT, &MediaInputInfo, nullptr, &ActivateObjects, &NumActivateObjects)) != S_OK)
232       Возвращает Error.SetMessage(TEXT("MFTEnumEx() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
234     Если (NumActivateObjects == 0)
236       Возвращает Error.SetMessage(TEXT("MFTEnumEx() returned zero activation objects")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER)
238     Объявляет — IMFTransform* NewDecoder = nullptr;
239     Записывает в hr значение ActivateObjects[0]->ActivateObject(IID_PPV_ARGS(&NewDecoder))
240     Если (hr == S_OK)
242       Записывает в *(pfh->MFT.GetInitReference()) значение NewDecoder
244     Цикл — for(UINT32 i=0; i<NumActivateObjects; ++i)
246       Вызывает ActivateObjects[i]->Release()
248     Вызывает CoTaskMemFree(ActivateObjects)
249     Записывает в ActivateObjects значение nullptr
250     Если (hr != S_OK)
252       Возвращает Error.SetMessage(TEXT("H.264 decoder transform activation failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
254     Если ((hr = NewDecoder->GetAttributes(Attributes.GetInitReference())) != S_OK)
256       Возвращает Error.SetMessage(TEXT("Failed to get H.264 decoder transform attributes")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
260     Ветка препроцессора — #if defined(ELECTRACODECS_ENABLE_MF_SWDECODE_H264) && ELECTRACODECS_ENABLE_MF_SWDECODE_H264 != 0
262       Если (CVarElectraWindowsUseSoftwareDecoding.GetValueOnAnyThread() > 0)
264         Записывает в pfh->bIsSW значение true
265         Записывает в *OutPlatformHandle значение pfh.Release()
266         Возвращает Error
272     Объявляет — uint32 IsDX11Aware = 0;
273     Вызывает Attributes->GetUINT32(ElectraGuidsH264::MF_SA_D3D11_AWARE, &IsDX11Aware)
274     Если (IsDX11Aware)
276       Объявляет — uint32 DxDeviceCreationFlags = 0;
277       Объявляет — TRefCountPtr<IDXGIAdapter> DXGIAdapter;
278       Объявляет — void* ApplicationD3DDevice = nullptr;
279       Объявляет — int32 ApplicationD3DDeviceVersion = 0;
280       Если (FElectraDecodersPlatformResources::GetD3DDeviceAndVersion(&ApplicationD3DDevice, &ApplicationD3DDeviceVersion))
282         Если (ApplicationD3DDeviceVersion >= 12000)
284           Объявляет — TRefCountPtr<IDXGIFactory4> DXGIFactory;
285           Если ((hr = CreateDXGIFactory(__uuidof(IDXGIFactory4), (void**)DXGIFactory.GetInitReference())) != S_OK)
287             Возвращает Error.SetMessage(TEXT("CreateDXGIFactory() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
290           Объявляет — ID3D12Device* DxDevice = static_cast<ID3D12Device*>(ApplicationD3DDevice);
291           Объявляет — LUID Luid = DxDevice->GetAdapterLuid();
292           Если ((hr = DXGIFactory->EnumAdapterByLuid(Luid, __uuidof(IDXGIAdapter), (void**)DXGIAdapter.GetInitReference())) != S_OK)
294             Возвращает Error.SetMessage(TEXT("EnumAdapterByLuid() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
297           Записывает в pfh->DXVersion значение 12000
299         Иначе
299           Если (ApplicationD3DDeviceVersion >= 11000)
301             Объявляет — ID3D11Device* DxDevice = static_cast<ID3D11Device*>(ApplicationD3DDevice);
302             Объявляет — TRefCountPtr<IDXGIDevice> DXGIDevice;
303             Вызывает DxDevice->QueryInterface(__uuidof(IDXGIDevice), (void**)DXGIDevice.GetInitReference())
304             Если (!DXGIDevice.IsValid())
306               Возвращает Error.SetMessage(TEXT("ID3D11Device::QueryInterface(IDXGIDevice) failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER)
308             Если ((hr = DXGIDevice->GetAdapter((IDXGIAdapter**)DXGIAdapter.GetInitReference())) != S_OK)
310               Возвращает Error.SetMessage(TEXT("IDXGIDevice::GetAdapter() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
310               Операция — ;
312             Записывает в DxDeviceCreationFlags значение DxDevice->GetCreationFlags()
313             Записывает в pfh->DXVersion значение 11000
315           Иначе
317             Возвращает Error.SetMessage(TEXT("Must be either DirectX 11 or 12")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER)
320       Иначе
326       Объявляет — UINT ResetToken = 0;
327       Если ((hr = MFCreateDXGIDeviceManager(&ResetToken, pfh->DxDeviceManager.GetInitReference())) != S_OK)
329         Возвращает Error.SetMessage(TEXT("MFCreateDXGIDeviceManager() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
332       Объявляет — bool bAssociatedDeviceManager = false;
333       Ветка препроцессора — #if ALLOW_MFSAMPLE_WITH_DX12
335         Если (pfh->DXVersion == 12000)
337           Записывает в bAssociatedDeviceManager значение SUCCEEDED(pfh->DxDeviceManager->ResetDevice(static_cast<ID3D12Device*>(ApplicationD3DDevice), ResetToken))
342       Ветка препроцессора — #ifdef ELECTRA_DECODERS_HAVE_DX11
343         Если (!bAssociatedDeviceManager)
345           Объявляет — D3D_FEATURE_LEVEL FeatureLevel;
347           Объявляет — uint32 DeviceCreationFlags = 0;
348           Если ((DxDeviceCreationFlags & D3D11_CREATE_DEVICE_DEBUG) != 0)
350             Обновляет DeviceCreationFlags операцией |= с D3D11_CREATE_DEVICE_DEBUG
353           Записывает в hr значение D3D11CreateDevice(DXGIAdapter, DXGIAdapter ? D3D_DRIVER_TYPE_UNKNOWN : D3D_DRIVER_TYPE_HARDWARE, nullptr, DeviceCreationFlags, nullptr, 0, D3D11_SDK_VERSION, pfh->Ctx.DxDevice.GetInitReference(), &FeatureLevel, pfh->Ctx.DxDeviceContext.GetInitReference())
355           Если (hr != S_OK || !pfh->Ctx.DxDevice.IsValid())
357             Возвращает Error.SetMessage(TEXT("D3D11CreateDevice() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
359           Если (FeatureLevel < D3D_FEATURE_LEVEL_9_3)
361             Возвращает Error.SetMessage(TEXT("Failed to create D3D11 Device with feature level 9.3 or above")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER)
364           Записывает в hr значение pfh->DxDeviceManager->ResetDevice(pfh->Ctx.DxDevice, ResetToken)
365           Если (hr != S_OK)
367             Возвращает Error.SetMessage(TEXT("DXGIDeviceManager::ResetDevice() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
371           Объявляет — TRefCountPtr<ID3D10Multithread> DxMultithread;
372           Если ((hr = pfh->Ctx.DxDevice->QueryInterface(__uuidof(ID3D10Multithread), (void**)DxMultithread.GetInitReference())) == S_OK)
374             Вызывает DxMultithread->SetMultithreadProtected(1)
376           Записывает в bAssociatedDeviceManager значение true
381       Если (!bAssociatedDeviceManager || (hr = NewDecoder->ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, reinterpret_cast<ULONG_PTR>(pfh->DxDeviceManager.GetReference()))) != S_OK)
384         Записывает в pfh->bIsSW значение true
385         Вызывает pfh->Ctx.Release()
386         Вызывает pfh->DxDeviceManager.SafeRelease()
391       Записывает в *OutPlatformHandle значение pfh.Release()
393     Иначе
396       Записывает в pfh->bIsSW значение true
397       Записывает в *OutPlatformHandle значение pfh.Release()
400   Иначе
402     Возвращает Error.SetMessage(TEXT("Must be at least Windows 8")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER)
405 Иначе
407   Возвращает Error.SetMessage(TEXT("Bad parameters")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER)
409 Возвращает Error
```

<a id="sym-439750"></a>

## IElectraVideoDecoderH264_DX::PlatformReleaseMFDecoderTransform

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.cpp, строка 412 · function

```
void IElectraVideoDecoderH264_DX::PlatformReleaseMFDecoderTransform(IPlatformHandle ** InOutPlatformHandle)
```

AST · строки 412–421

```
414 Если (InOutPlatformHandle && *InOutPlatformHandle)
416   Объявляет — TUniquePtr<IElectraVideoDecoderH264_DX_Platform::FPlatformHandle> pfh(static_cast<IElectraVideoDecoderH264_DX_Platform::FPlatformHandle*>(*InOutPlatformHandle));
417   Записывает в *InOutPlatformHandle значение nullptr
418   Вызывает pfh->Close()
419   Вызывает pfh.Reset()
```

<a id="sym-439751"></a>

## FH264VideoDecoderWindows::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h264/H264_VideoDecoder_Windows.h, строка 12 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH264VideoDecoderWindows::CreateFactory()
```

[Разбор связанной реализации](symbols-0440.md#sym-439738)

<a id="sym-439752"></a>

## FH265VideoDecoderFactoryWindows::~FH265VideoDecoderFactoryWindows

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 34 · function

```
FH265VideoDecoderFactoryWindows::~FH265VideoDecoderFactoryWindows()
```

AST · строки 34–35

```
35 Пустое тело функции.
```

<a id="sym-439753"></a>

## FH265VideoDecoderFactoryWindows::GetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 37 · function

```
void FH265VideoDecoderFactoryWindows::GetConfigurationOptions(TMap<FString,FVariant> & OutOptions) const
```

Передаёт управление IElectraVideoDecoderH265_DX::PlatformGetConfigurationOptions с аргументами OutOptions. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает IElectraVideoDecoderH265_DX::PlatformGetConfigurationOptions(OutOptions)
```

<a id="sym-439754"></a>

## FH265VideoDecoderFactoryWindows::SupportsDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 42 · function

```
int32 FH265VideoDecoderFactoryWindows::SupportsDecoding(TMap<FString,FVariant> & OutFormatInfo,const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions) const
```

AST · строки 42–88

```
44 Если (InCodecFormat.Type != Electra::FCodecTypeFormat::EType::Video || !InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>())
46   Возвращает 0
48 Если (InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('h','v','c','1') && InCodecFormat.FourCC != ElectraDecodersUtil::Make4CC('h','e','v','1'))
50   Возвращает 0
53 Объявляет — const Electra::FCodecTypeFormat::FVideo& vi = InCodecFormat.Properties.Get<Electra::FCodecTypeFormat::FVideo>();
54 Объявляет — int32 Width = (int32)vi.Width;
55 Объявляет — int32 Height = (int32)vi.Height;
56 Объявляет — double fps = vi.FrameRate.IsValid() ? vi.FrameRate.AsDecimal() : 0.0;
59 Объявляет — TArray<IElectraVideoDecoderH265_DX::FSupportedConfiguration> Configs;
60 Вызывает IElectraVideoDecoderH265_DX::PlatformGetSupportedConfigurations(Configs)
61 Объявляет — bool bSupported = false;
62 Цикл — for(int32 i=0; i<Configs.Num(); ++i)
64   Объявляет — const IElectraVideoDecoderH265_DX::FSupportedConfiguration& Cfg = Configs[i];
65   Если (Cfg.Profile == vi.Profile.Profile)
67     Если (vi.Profile.Level > (uint32)Cfg.Level)
69       Переходит к следующей итерации — continue;
71     Если (ElectraDecodersUtil::ExceedsMaxDimensions(Width, Height, Cfg.Width, Cfg.Height))
73       Переходит к следующей итерации — continue;
75     Если (fps > 0.0 && Cfg.FramesPerSecond && (int32)fps > Cfg.FramesPerSecond)
77       Переходит к следующей итерации — continue;
79     Если (Cfg.Num8x8Macroblocks && (((Align(Width, 8) * Align(Height, 8)) / 64) * (fps > 0.0 ? fps : 1.0)) > Cfg.Num8x8Macroblocks)
81       Переходит к следующей итерации — continue;
83     Записывает в bSupported значение true
84     Выходит из ближайшего цикла или switch — break;
87 Возвращает bSupported ? 1 : 0
```

<a id="sym-439755"></a>

## FH265VideoDecoderFactoryWindows::CreateDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 90 · function

```
TSharedPtr<IElectraDecoder,ESPMode::ThreadSafe> FH265VideoDecoderFactoryWindows::CreateDecoder(const Electra::FCodecTypeFormat & InCodecFormat,const TMap<FString,FVariant> & InAdditionalOptions)
```

AST · строки 90–93

```
92 Возвращает InCodecFormat.Properties.IsType<Electra::FCodecTypeFormat::FVideo>() ? IElectraVideoDecoderH265_DX::Create(InCodecFormat, InAdditionalOptions) : TSharedPtr<IElectraDecoder, ESPMode::ThreadSafe>()
```

<a id="sym-439756"></a>

## FH265VideoDecoderFactoryWindows::GetProviderInformation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 96 · function

```
const IProviderInformation & FH265VideoDecoderFactoryWindows::GetProviderInformation() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 96–97

```
97 Возвращает *this
```

<a id="sym-439757"></a>

## FH265VideoDecoderFactoryWindows::GetName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 98 · function

```
FString FH265VideoDecoderFactoryWindows::GetName() const
```

AST · строки 98–99

```
99 Возвращает FString(TEXT("Media Foundation"))
```

<a id="sym-439758"></a>

## FH265VideoDecoderFactoryWindows::GetVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 100 · function

```
FString FH265VideoDecoderFactoryWindows::GetVersion() const
```

AST · строки 100–101

```
101 Возвращает (FString())
```

<a id="sym-439759"></a>

## FH265VideoDecoderFactoryWindows::GetImplementation

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 102 · function

```
FString FH265VideoDecoderFactoryWindows::GetImplementation() const
```

AST · строки 102–103

```
103 Возвращает (FString(TEXT("Windows")))
```

<a id="sym-439760"></a>

## FH265VideoDecoderFactoryWindows::GetVendor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 104 · function

```
FString FH265VideoDecoderFactoryWindows::GetVendor() const
```

AST · строки 104–105

```
105 Возвращает FString(TEXT("Microsoft"))
```

<a id="sym-439761"></a>

## FH265VideoDecoderWindows::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 109 · function

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH265VideoDecoderWindows::CreateFactory()
```

AST · строки 109–116

```
111 Если (IElectraVideoDecoderH265_DX::PlatformStaticInitialize())
113   Возвращает MakeShared<FH265VideoDecoderFactoryWindows, ESPMode::ThreadSafe>()
115 Возвращает nullptr
```

<a id="sym-439762"></a>

## IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::~FPlatformHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 133 · function

```
IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::~FPlatformHandle()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает Close()
```

<a id="sym-439763"></a>

## IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::GetDXVersionTimes1000

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 137 · function

```
int32 IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::GetDXVersionTimes1000() const
```

AST · строки 137–138

```
138 Возвращает DXVersion
```

<a id="sym-439764"></a>

## IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::GetMFTransform

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 139 · function

```
void * IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::GetMFTransform() const
```

Возвращает результат MFT.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–140

```
140 Возвращает MFT.GetReference()
```

<a id="sym-439765"></a>

## IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::GetDXDevice

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 141 · function

```
void * IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::GetDXDevice() const
```

Возвращает результат Ctx.DxDevice.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–142

```
142 Возвращает Ctx.DxDevice.GetReference()
```

<a id="sym-439766"></a>

## IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::GetDXDeviceContext

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 143 · function

```
void * IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::GetDXDeviceContext() const
```

Возвращает результат Ctx.DxDeviceContext.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–144

```
144 Возвращает Ctx.DxDeviceContext.GetReference()
```

<a id="sym-439767"></a>

## IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::IsSoftware

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 145 · function

```
bool IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::IsSoftware() const
```

AST · строки 145–146

```
146 Возвращает bIsSW
```

<a id="sym-439768"></a>

## IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 148 · function

```
void IElectraVideoDecoderH265_DX_Platform::FPlatformHandle::Close()
```

AST · строки 148–153

```
150 Вызывает MFT.SafeRelease()
151 Вызывает Ctx.Release()
152 Вызывает DxDeviceManager.SafeRelease()
```

<a id="sym-439769"></a>

## IElectraVideoDecoderH265_DX::PlatformStaticInitialize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 165 · function

```
bool IElectraVideoDecoderH265_DX::PlatformStaticInitialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 165–168

```
167 Возвращает true
```

<a id="sym-439770"></a>

## IElectraVideoDecoderH265_DX::PlatformGetSupportedConfigurations

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 170 · function

```
void IElectraVideoDecoderH265_DX::PlatformGetSupportedConfigurations(TArray<FSupportedConfiguration> & OutSupportedConfigurations)
```

AST · строки 170–184

```
172 Если (IElectraVideoDecoderH265_DX_Platform::bDecoderConfigurationsDirty)
174   Вызывает IElectraVideoDecoderH265_DX_Platform::DecoderConfigurations.Empty()
177   Вызывает IElectraVideoDecoderH265_DX_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_DX::FSupportedConfiguration(0, 1, 0, 156, 120, 4096, 2304, 0))
179   Вызывает IElectraVideoDecoderH265_DX_Platform::DecoderConfigurations.Emplace(IElectraVideoDecoderH265_DX::FSupportedConfiguration(0, 2, 0, 156, 120, 4096, 2304, 0))
181   Записывает в IElectraVideoDecoderH265_DX_Platform::bDecoderConfigurationsDirty значение false
183 Записывает в OutSupportedConfigurations значение IElectraVideoDecoderH265_DX_Platform::DecoderConfigurations
```

<a id="sym-439771"></a>

## IElectraVideoDecoderH265_DX::PlatformGetConfigurationOptions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 186 · function

```
void IElectraVideoDecoderH265_DX::PlatformGetConfigurationOptions(TMap<FString,FVariant> & OutOptions)
```

AST · строки 186–191

```
188 Вызывает OutOptions.Emplace(IElectraDecoderFeature::MinimumNumberOfOutputFrames, FVariant((int32)8))
189 Вызывает OutOptions.Emplace(IElectraDecoderFeature::IsAdaptive, FVariant(false))
190 Вызывает OutOptions.Emplace(IElectraDecoderFeature::SupportsDroppingOutput, FVariant(true))
```

<a id="sym-439772"></a>

## IElectraVideoDecoderH265_DX::PlatformCreateMFDecoderTransform

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 194 · function

```
IElectraDecoder::FError IElectraVideoDecoderH265_DX::PlatformCreateMFDecoderTransform(IPlatformHandle ** OutPlatformHandle,const TMap<FString,FVariant> & InOptions)
```

AST · строки 194–384

```
196 Объявляет — IElectraDecoder::FError Error;
197 Вызывает check(OutPlatformHandle)
198 Если (OutPlatformHandle)
200   Записывает в *OutPlatformHandle значение nullptr
202 Если (OutPlatformHandle)
205   Если (FPlatformMisc::VerifyWindowsVersion(6, 2))
207     Объявляет — TUniquePtr<IElectraVideoDecoderH265_DX_Platform::FPlatformHandle> pfh = MakeUnique<IElectraVideoDecoderH265_DX_Platform::FPlatformHandle>();
210     Объявляет — HRESULT hr;
211     Объявляет — MFT_REGISTER_TYPE_INFO MediaInputInfo { MFMediaType_Video, MFVideoFormat_HEVC };
212     Объявляет — TRefCountPtr<IMFAttributes> Attributes;
213     Объявляет — IMFActivate** ActivateObjects = nullptr;
214     Объявляет — UINT32 NumActivateObjects = 0;
215     Если ((hr = MFTEnumEx(MFT_CATEGORY_VIDEO_DECODER, MFT_ENUM_FLAG_SYNCMFT, &MediaInputInfo, nullptr, &ActivateObjects, &NumActivateObjects)) != S_OK)
217       Возвращает Error.SetMessage(TEXT("MFTEnumEx() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
219     Если (NumActivateObjects == 0)
221       Возвращает Error.SetMessage(TEXT("MFTEnumEx() returned zero activation objects")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER)
223     Объявляет — IMFTransform* NewDecoder = nullptr;
224     Записывает в hr значение ActivateObjects[0]->ActivateObject(IID_PPV_ARGS(&NewDecoder))
225     Если (hr == S_OK)
227       Записывает в *(pfh->MFT.GetInitReference()) значение NewDecoder
229     Цикл — for(UINT32 i=0; i<NumActivateObjects; ++i)
231       Вызывает ActivateObjects[i]->Release()
233     Вызывает CoTaskMemFree(ActivateObjects)
234     Записывает в ActivateObjects значение nullptr
235     Если (hr != S_OK)
237       Возвращает Error.SetMessage(TEXT("H.265 decoder transform activation failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
239     Если ((hr = NewDecoder->GetAttributes(Attributes.GetInitReference())) != S_OK)
241       Возвращает Error.SetMessage(TEXT("Failed to get H.265 decoder transform attributes")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
246     Объявляет — uint32 IsDX11Aware = 0;
247     Вызывает Attributes->GetUINT32(ElectraGuidsH265::MF_SA_D3D11_AWARE, &IsDX11Aware)
248     Если (IsDX11Aware)
250       Объявляет — uint32 DxDeviceCreationFlags = 0;
251       Объявляет — TRefCountPtr<IDXGIAdapter> DXGIAdapter;
252       Объявляет — void* ApplicationD3DDevice = nullptr;
253       Объявляет — int32 ApplicationD3DDeviceVersion = 0;
254       Если (FElectraDecodersPlatformResources::GetD3DDeviceAndVersion(&ApplicationD3DDevice, &ApplicationD3DDeviceVersion))
256         Если (ApplicationD3DDeviceVersion >= 12000)
258           Объявляет — TRefCountPtr<IDXGIFactory4> DXGIFactory;
259           Если ((hr = CreateDXGIFactory(__uuidof(IDXGIFactory4), (void**)DXGIFactory.GetInitReference())) != S_OK)
261             Возвращает Error.SetMessage(TEXT("CreateDXGIFactory() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
264           Объявляет — ID3D12Device* DxDevice = static_cast<ID3D12Device*>(ApplicationD3DDevice);
265           Объявляет — LUID Luid = DxDevice->GetAdapterLuid();
266           Если ((hr = DXGIFactory->EnumAdapterByLuid(Luid, __uuidof(IDXGIAdapter), (void**)DXGIAdapter.GetInitReference())) != S_OK)
268             Возвращает Error.SetMessage(TEXT("EnumAdapterByLuid() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
271           Записывает в pfh->DXVersion значение 12000
273         Иначе
273           Если (ApplicationD3DDeviceVersion >= 11000)
275             Объявляет — ID3D11Device* DxDevice = static_cast<ID3D11Device*>(ApplicationD3DDevice);
276             Объявляет — TRefCountPtr<IDXGIDevice> DXGIDevice;
277             Вызывает DxDevice->QueryInterface(__uuidof(IDXGIDevice), (void**)DXGIDevice.GetInitReference())
278             Если (!DXGIDevice.IsValid())
280               Возвращает Error.SetMessage(TEXT("ID3D11Device::QueryInterface(IDXGIDevice) failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER)
282             Если ((hr = DXGIDevice->GetAdapter((IDXGIAdapter**)DXGIAdapter.GetInitReference())) != S_OK)
284               Возвращает Error.SetMessage(TEXT("IDXGIDevice::GetAdapter() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
284               Операция — ;
286             Записывает в DxDeviceCreationFlags значение DxDevice->GetCreationFlags()
287             Записывает в pfh->DXVersion значение 11000
289           Иначе
291             Возвращает Error.SetMessage(TEXT("Must be either DirectX 11 or 12")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER)
294       Иначе
300       Объявляет — UINT ResetToken = 0;
301       Если ((hr = MFCreateDXGIDeviceManager(&ResetToken, pfh->DxDeviceManager.GetInitReference())) != S_OK)
303         Возвращает Error.SetMessage(TEXT("MFCreateDXGIDeviceManager() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
307       Объявляет — bool bAssociatedDeviceManager = false;
308       Ветка препроцессора — #if ALLOW_MFSAMPLE_WITH_DX12
309         Если (pfh->DXVersion >= 12000)
311           Записывает в bAssociatedDeviceManager значение SUCCEEDED(pfh->DxDeviceManager->ResetDevice(static_cast<ID3D12Device*>(ApplicationD3DDevice), ResetToken))
316       Ветка препроцессора — #ifdef ELECTRA_DECODERS_HAVE_DX11
317         Если (!bAssociatedDeviceManager)
319           Объявляет — D3D_FEATURE_LEVEL FeatureLevel;
321           Объявляет — uint32 DeviceCreationFlags = 0;
322           Если ((DxDeviceCreationFlags & D3D11_CREATE_DEVICE_DEBUG) != 0)
324             Обновляет DeviceCreationFlags операцией |= с D3D11_CREATE_DEVICE_DEBUG
327           Записывает в hr значение D3D11CreateDevice(DXGIAdapter, DXGIAdapter ? D3D_DRIVER_TYPE_UNKNOWN : D3D_DRIVER_TYPE_HARDWARE, nullptr, DeviceCreationFlags, nullptr, 0, D3D11_SDK_VERSION, pfh->Ctx.DxDevice.GetInitReference(), &FeatureLevel, pfh->Ctx.DxDeviceContext.GetInitReference())
329           Если (hr != S_OK || !pfh->Ctx.DxDevice.IsValid())
331             Возвращает Error.SetMessage(TEXT("D3D11CreateDevice() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
333           Если (FeatureLevel < D3D_FEATURE_LEVEL_9_3)
335             Возвращает Error.SetMessage(TEXT("Failed to create D3D11 Device with feature level 9.3 or above")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER)
338           Записывает в hr значение pfh->DxDeviceManager->ResetDevice(pfh->Ctx.DxDevice, ResetToken)
339           Если (hr != S_OK)
341             Возвращает Error.SetMessage(TEXT("DXGIDeviceManager::ResetDevice() failed")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER).SetSdkCode(hr)
345           Объявляет — TRefCountPtr<ID3D10Multithread> DxMultithread;
346           Если ((hr = pfh->Ctx.DxDevice->QueryInterface(__uuidof(ID3D10Multithread), (void**)DxMultithread.GetInitReference())) == S_OK)
348             Вызывает DxMultithread->SetMultithreadProtected(1)
350           Записывает в bAssociatedDeviceManager значение true
355       Если (!bAssociatedDeviceManager || (hr = NewDecoder->ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, reinterpret_cast<ULONG_PTR>(pfh->DxDeviceManager.GetReference()))) != S_OK)
358         Записывает в pfh->bIsSW значение true
359         Вызывает pfh->Ctx.Release()
360         Вызывает pfh->DxDeviceManager.SafeRelease()
365       Записывает в *OutPlatformHandle значение pfh.Release()
367     Иначе
370       Записывает в pfh->bIsSW значение true
371       Записывает в *OutPlatformHandle значение pfh.Release()
374   Иначе
376     Возвращает Error.SetMessage(TEXT("Must be at least Windows 8")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER)
379 Иначе
381   Возвращает Error.SetMessage(TEXT("Bad parameters")).SetCode(ERRCODE_INTERNAL_BAD_PARAMETER)
383 Возвращает Error
```

<a id="sym-439773"></a>

## IElectraVideoDecoderH265_DX::PlatformReleaseMFDecoderTransform

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.cpp, строка 386 · function

```
void IElectraVideoDecoderH265_DX::PlatformReleaseMFDecoderTransform(IPlatformHandle ** InOutPlatformHandle)
```

AST · строки 386–395

```
388 Если (InOutPlatformHandle && *InOutPlatformHandle)
390   Объявляет — TUniquePtr<IElectraVideoDecoderH265_DX_Platform::FPlatformHandle> pfh(static_cast<IElectraVideoDecoderH265_DX_Platform::FPlatformHandle*>(*InOutPlatformHandle));
391   Записывает в *InOutPlatformHandle значение nullptr
392   Вызывает pfh->Close()
393   Вызывает pfh.Reset()
```

<a id="sym-439774"></a>

## FH265VideoDecoderWindows::CreateFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Private/Windows/h265/H265_VideoDecoder_Windows.h, строка 12 · prototype

```
TSharedPtr<IElectraCodecFactory,ESPMode::ThreadSafe> FH265VideoDecoderWindows::CreateFactory()
```

[Разбор связанной реализации](symbols-0440.md#sym-439761)

<a id="sym-439775"></a>

## FElectraDecodersPlatformResourcesAndroid::IDecoderResourceInstance::~IDecoderResourceInstance

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Android/AndroidElectraDecodersPlatformResources.h, строка 25 · prototype

```
FElectraDecodersPlatformResourcesAndroid::IDecoderResourceInstance::~IDecoderResourceInstance()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439776"></a>

## FElectraDecodersPlatformResourcesAndroid::IDecoderResourceInstance::ISurfaceRequestCallback::~ISurfaceRequestCallback

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Android/AndroidElectraDecodersPlatformResources.h, строка 30 · prototype

```
FElectraDecodersPlatformResourcesAndroid::IDecoderResourceInstance::ISurfaceRequestCallback::~ISurfaceRequestCallback()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439777"></a>

## FElectraDecodersPlatformResourcesAndroid::IDecoderResourceInstance::ISurfaceRequestCallback::OnNewSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Android/AndroidElectraDecodersPlatformResources.h, строка 37 · prototype

```
void FElectraDecodersPlatformResourcesAndroid::IDecoderResourceInstance::ISurfaceRequestCallback::OnNewSurface(ESurfaceType InSurfaceType,jobject InSurface)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439778"></a>

## FElectraDecodersPlatformResourcesAndroid::IDecoderResourceInstance::RequestSurface

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Android/AndroidElectraDecodersPlatformResources.h, строка 40 · prototype

```
void FElectraDecodersPlatformResourcesAndroid::IDecoderResourceInstance::RequestSurface(TWeakPtr<ISurfaceRequestCallback,ESPMode::ThreadSafe> InRequestCallback)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439779"></a>

## FElectraDecodersPlatformResourcesAndroid::OptionKeyOutputTexturePoolID

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Android/AndroidElectraDecodersPlatformResources.h, строка 43 · function

```
const FName FElectraDecodersPlatformResourcesAndroid::OptionKeyOutputTexturePoolID()
```

Возвращает результат TEXT с аргументами "output_texturepool_id". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–44

```
44 Возвращает TEXT("output_texturepool_id")
```

<a id="sym-439780"></a>

## FElectraDecodersPlatformResourcesAndroid::RegisterOutputTexturePool

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Android/AndroidElectraDecodersPlatformResources.h, строка 45 · prototype

```
int64 FElectraDecodersPlatformResourcesAndroid::RegisterOutputTexturePool(TSharedPtr<FElectraTextureSamplePool,ESPMode::ThreadSafe> InTexturePool)
```

[Разбор связанной реализации](symbols-0438.md#sym-437718)

<a id="sym-439781"></a>

## FElectraDecodersPlatformResourcesAndroid::UnregisterOutputTexturePool

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Android/AndroidElectraDecodersPlatformResources.h, строка 46 · prototype

```
void FElectraDecodersPlatformResourcesAndroid::UnregisterOutputTexturePool(int64 InTexturePoolID)
```

[Разбор связанной реализации](symbols-0438.md#sym-437719)

<a id="sym-439782"></a>

## FElectraDecodersPlatformResourcesAndroid::CreateResourceInstance

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Android/AndroidElectraDecodersPlatformResources.h, строка 48 · prototype

```
IDecoderResourceInstance * FElectraDecodersPlatformResourcesAndroid::CreateResourceInstance(int64 InResourceID)
```

[Разбор связанной реализации](symbols-0438.md#sym-437720)

<a id="sym-439783"></a>

## FElectraDecodersPlatformResourcesAndroid::ReleaseResourceInstance

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Android/AndroidElectraDecodersPlatformResources.h, строка 49 · prototype

```
void FElectraDecodersPlatformResourcesAndroid::ReleaseResourceInstance(IDecoderResourceInstance * InInstanceToRelease)
```

[Разбор связанной реализации](symbols-0438.md#sym-437721)

<a id="sym-439784"></a>

## FElectraDecodersPlatformResourcesAndroid::CreatePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Android/AndroidElectraDecodersPlatformResources.h, строка 53 · prototype

```
IDecoderPlatformResource * FElectraDecodersPlatformResourcesAndroid::CreatePlatformVideoResource(void * InOwnerHandle,const TMap<FString,FVariant> InOptions)
```

[Разбор связанной реализации](symbols-0438.md#sym-437722)

<a id="sym-439785"></a>

## FElectraDecodersPlatformResourcesAndroid::ReleasePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Android/AndroidElectraDecodersPlatformResources.h, строка 54 · prototype

```
void FElectraDecodersPlatformResourcesAndroid::ReleasePlatformVideoResource(void * InOwnerHandle,IDecoderPlatformResource * InHandleToRelease)
```

[Разбор связанной реализации](symbols-0438.md#sym-437723)

<a id="sym-439786"></a>

## FElectraDecodersPlatformResourcesAndroid::SetupOutputTextureSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Android/AndroidElectraDecodersPlatformResources.h, строка 56 · prototype

```
bool FElectraDecodersPlatformResourcesAndroid::SetupOutputTextureSample(FString & OutErrorMessage,TSharedPtr<FElectraTextureSample,ESPMode::ThreadSafe> InOutTextureSampleToSetup,TSharedPtr<IElectraDecoderVideoOutput,ESPMode::ThreadSafe> InDecoderOutput,TSharedPtr<Electra::FParamDict,ESPMode::ThreadSafe> InOutBufferPropertes,IDecoderPlatformResource * InPlatformResource)
```

[Разбор связанной реализации](symbols-0438.md#sym-437724)

<a id="sym-439787"></a>

## ElectraVideoDecoderFormatTypesApple::GetNumComponentBitsForPixelFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecoderPlatformOutputFormatTypes.h, строка 15 · function

```
int32 ElectraVideoDecoderFormatTypesApple::GetNumComponentBitsForPixelFormat(int32 InPixelFormat)
```

AST · строки 15–114

```
17 Выбор ветви — switch(InPixelFormat)
19   Ветка kCVPixelFormatType_24RGB
20   Ветка kCVPixelFormatType_24BGR
21   Ветка kCVPixelFormatType_32ARGB
22   Ветка kCVPixelFormatType_32BGRA
23   Ветка kCVPixelFormatType_32ABGR
24   Ветка kCVPixelFormatType_32RGBA
25   Ветка kCVPixelFormatType_422YpCbCr8
26   Ветка kCVPixelFormatType_4444YpCbCrA8
27   Ветка kCVPixelFormatType_4444YpCbCrA8R
28   Ветка kCVPixelFormatType_4444AYpCbCr8
29   Ветка kCVPixelFormatType_444YpCbCr8
30   Ветка kCVPixelFormatType_420YpCbCr8Planar
31   Ветка kCVPixelFormatType_420YpCbCr8PlanarFullRange
32   Ветка kCVPixelFormatType_422YpCbCr_4A_8BiPlanar
33   Ветка kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
34   Ветка kCVPixelFormatType_420YpCbCr8BiPlanarFullRange
35   Ветка kCVPixelFormatType_422YpCbCr8BiPlanarVideoRange
36   Ветка kCVPixelFormatType_422YpCbCr8BiPlanarFullRange
37   Ветка kCVPixelFormatType_444YpCbCr8BiPlanarVideoRange
38   Ветка kCVPixelFormatType_444YpCbCr8BiPlanarFullRange
39   Ветка kCVPixelFormatType_422YpCbCr8_yuvs
40   Ветка kCVPixelFormatType_422YpCbCr8FullRange
41   Ветка kCVPixelFormatType_OneComponent8
42   Ветка kCVPixelFormatType_TwoComponent8
43   Ветка kCVPixelFormatType_420YpCbCr8VideoRange_8A_TriPlanar
44   Ветка kCVPixelFormatType_8Indexed
45   Ветка kCVPixelFormatType_8IndexedGray_WhiteIsZero
46     Возвращает 8
47   Ветка kCVPixelFormatType_64ARGB
48   Ветка kCVPixelFormatType_64RGBALE
49   Ветка kCVPixelFormatType_48RGB
50   Ветка kCVPixelFormatType_32AlphaGray
51   Ветка kCVPixelFormatType_16Gray
52   Ветка kCVPixelFormatType_4444AYpCbCr16
53   Ветка kCVPixelFormatType_OneComponent16
54   Ветка kCVPixelFormatType_TwoComponent16
55   Ветка kCVPixelFormatType_OneComponent16Half
56   Ветка kCVPixelFormatType_TwoComponent16Half
57   Ветка kCVPixelFormatType_DisparityFloat16
58   Ветка kCVPixelFormatType_DepthFloat16
59   Ветка kCVPixelFormatType_16VersatileBayer
60   Ветка kCVPixelFormatType_64RGBA_DownscaledProResRAW
61   Ветка kCVPixelFormatType_422YpCbCr16BiPlanarVideoRange
62   Ветка kCVPixelFormatType_444YpCbCr16BiPlanarVideoRange
63   Ветка kCVPixelFormatType_444YpCbCr16VideoRange_16A_TriPlanar
64   Ветка kCVPixelFormatType_16BE555
65   Ветка kCVPixelFormatType_16LE555
66   Ветка kCVPixelFormatType_16LE5551
67   Ветка kCVPixelFormatType_16BE565
68   Ветка kCVPixelFormatType_16LE565
69     Возвращает 16
70   Ветка kCVPixelFormatType_30RGB
71   Ветка kCVPixelFormatType_422YpCbCr16
72   Ветка kCVPixelFormatType_422YpCbCr10
73   Ветка kCVPixelFormatType_444YpCbCr10
74   Ветка kCVPixelFormatType_30RGBLEPackedWideGamut
75   Ветка kCVPixelFormatType_ARGB2101010LEPacked
76   Ветка kCVPixelFormatType_40ARGBLEWideGamut
77   Ветка kCVPixelFormatType_40ARGBLEWideGamutPremultiplied
78   Ветка kCVPixelFormatType_OneComponent10
79   Ветка kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange
80   Ветка kCVPixelFormatType_422YpCbCr10BiPlanarVideoRange
81   Ветка kCVPixelFormatType_444YpCbCr10BiPlanarVideoRange
82   Ветка kCVPixelFormatType_420YpCbCr10BiPlanarFullRange
83   Ветка kCVPixelFormatType_422YpCbCr10BiPlanarFullRange
84   Ветка kCVPixelFormatType_444YpCbCr10BiPlanarFullRange
85     Возвращает 10
86   Ветка kCVPixelFormatType_OneComponent12
87     Возвращает 12
88   Ветка kCVPixelFormatType_OneComponent32Float
89   Ветка kCVPixelFormatType_TwoComponent32Float
90   Ветка kCVPixelFormatType_DisparityFloat32
91   Ветка kCVPixelFormatType_DepthFloat32
92     Возвращает 32
93   Ветка kCVPixelFormatType_64RGBAHalf
94     Возвращает 64
95   Ветка kCVPixelFormatType_128RGBAFloat
96     Возвращает 128
97   Ветка kCVPixelFormatType_14Bayer_GRBG
98   Ветка kCVPixelFormatType_14Bayer_RGGB
99   Ветка kCVPixelFormatType_14Bayer_BGGR
100   Ветка kCVPixelFormatType_14Bayer_GBRG
101     Возвращает 14
102   Ветка kCVPixelFormatType_1Monochrome
103   Ветка kCVPixelFormatType_1IndexedGray_WhiteIsZero
104     Возвращает 1
105   Ветка kCVPixelFormatType_2Indexed
106   Ветка kCVPixelFormatType_2IndexedGray_WhiteIsZero
107     Возвращает 2
108   Ветка kCVPixelFormatType_4Indexed
109   Ветка kCVPixelFormatType_4IndexedGray_WhiteIsZero
110     Возвращает 4
111   Ветка default
112     Возвращает -1
```

<a id="sym-439788"></a>

## FElectraDecoderOutputSync::FElectraDecoderOutputSync

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecoderPlatformOutputHandleTypes.h, строка 18 · prototype

```
FElectraDecoderOutputSync::FElectraDecoderOutputSync()
```

[Разбор связанной реализации](symbols-0441.md#sym-440303)

<a id="sym-439789"></a>

## FElectraDecoderOutputSync::~FElectraDecoderOutputSync

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecoderPlatformOutputHandleTypes.h, строка 19 · prototype

```
FElectraDecoderOutputSync::~FElectraDecoderOutputSync()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439790"></a>

## IElectraDecoderVideoOutputImageBuffers::GetCodec4CC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecoderPlatformOutputHandleTypes.h, строка 26 · prototype

```
uint32 IElectraDecoderVideoOutputImageBuffers::GetCodec4CC() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439791"></a>

## IElectraDecoderVideoOutputImageBuffers::GetNumberOfBuffers

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecoderPlatformOutputHandleTypes.h, строка 29 · prototype

```
int32 IElectraDecoderVideoOutputImageBuffers::GetNumberOfBuffers() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439792"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferDataByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecoderPlatformOutputHandleTypes.h, строка 32 · prototype

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> IElectraDecoderVideoOutputImageBuffers::GetBufferDataByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439793"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferTextureByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecoderPlatformOutputHandleTypes.h, строка 35 · prototype

```
void * IElectraDecoderVideoOutputImageBuffers::GetBufferTextureByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439794"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferTextureSyncByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecoderPlatformOutputHandleTypes.h, строка 38 · prototype

```
bool IElectraDecoderVideoOutputImageBuffers::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439795"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferFormatByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecoderPlatformOutputHandleTypes.h, строка 41 · prototype

```
EPixelFormat IElectraDecoderVideoOutputImageBuffers::GetBufferFormatByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439796"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferEncodingByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecoderPlatformOutputHandleTypes.h, строка 44 · prototype

```
EElectraTextureSamplePixelEncoding IElectraDecoderVideoOutputImageBuffers::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439797"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferPitchByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecoderPlatformOutputHandleTypes.h, строка 47 · prototype

```
int32 IElectraDecoderVideoOutputImageBuffers::GetBufferPitchByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439798"></a>

## FElectraDecodersPlatformResourcesApple::GetMetalDevice

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecodersPlatformResources.h, строка 17 · prototype

```
bool FElectraDecodersPlatformResourcesApple::GetMetalDevice(void ** OutMetalDevice)
```

[Разбор связанной реализации](symbols-0439.md#sym-438379)

<a id="sym-439799"></a>

## FElectraDecodersPlatformResourcesApple::CreatePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecodersPlatformResources.h, строка 20 · prototype

```
IDecoderPlatformResource * FElectraDecodersPlatformResourcesApple::CreatePlatformVideoResource(void * InOwnerHandle,const TMap<FString,FVariant> InOptions)
```

[Разбор связанной реализации](symbols-0439.md#sym-438380)

<a id="sym-439800"></a>

## FElectraDecodersPlatformResourcesApple::ReleasePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecodersPlatformResources.h, строка 21 · prototype

```
void FElectraDecodersPlatformResourcesApple::ReleasePlatformVideoResource(void * InOwnerHandle,IDecoderPlatformResource * InHandleToRelease)
```

Реализация для этой записи пока не установлена.

<a id="sym-439801"></a>

## FElectraDecodersPlatformResourcesApple::SetupOutputTextureSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Apple/AppleElectraDecodersPlatformResources.h, строка 23 · prototype

```
bool FElectraDecodersPlatformResourcesApple::SetupOutputTextureSample(FString & OutErrorMessage,TSharedPtr<FElectraTextureSample,ESPMode::ThreadSafe> InOutTextureSampleToSetup,TSharedPtr<IElectraDecoderVideoOutput,ESPMode::ThreadSafe> InDecoderOutput,TSharedPtr<Electra::FParamDict,ESPMode::ThreadSafe> InOutBufferPropertes,IDecoderPlatformResource * InPlatformResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-439802"></a>

## ElectraDecodersUtil::FFractionalValue::FFractionalValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersTypes.h, строка 11 · function

```
ElectraDecodersUtil::FFractionalValue::FFractionalValue(int64 InNumerator=0,uint32 InDenominator=0)
```

AST · строки 11–13

```
12 Инициализирует — : Num(InNumerator), Denom(InDenominator)
13 Пустое тело функции.
```

<a id="sym-439803"></a>

## ElectraDecodersUtil::Make4CC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 13 · function

```
uint32 ElectraDecodersUtil::Make4CC(const uint8 A,const uint8 B,const uint8 C,const uint8 D)
```

AST · строки 13–16

```
15 Возвращает (static_cast<uint32>(A) << 24) | (static_cast<uint32>(B) << 16) | (static_cast<uint32>(C) << 8) | static_cast<uint32>(D)
```

<a id="sym-439804"></a>

## ElectraDecodersUtil::AdvancePointer

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 20 · function

```
T ElectraDecodersUtil::AdvancePointer(T pPointer,C numBytes)
```

AST · строки 20–23

```
22 Возвращает (T(UPTRINT(pPointer) + UPTRINT(numBytes)))
```

<a id="sym-439805"></a>

## ElectraDecodersUtil::AbsoluteValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 26 · function

```
T ElectraDecodersUtil::AbsoluteValue(T Value)
```

AST · строки 26–29

```
28 Возвращает Value >= T(0) ? Value : -Value
```

<a id="sym-439806"></a>

## ElectraDecodersUtil::Min

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 32 · function

```
T ElectraDecodersUtil::Min(T a,T b)
```

AST · строки 32–35

```
34 Возвращает a < b ? a : b
```

<a id="sym-439807"></a>

## ElectraDecodersUtil::Max

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 38 · function

```
T ElectraDecodersUtil::Max(T a,T b)
```

AST · строки 38–41

```
40 Возвращает a > b ? a : b
```

<a id="sym-439808"></a>

## ElectraDecodersUtil::BitReverse32

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 43 · function

```
uint32 ElectraDecodersUtil::BitReverse32(uint32 InValue)
```

AST · строки 43–52

```
45 Объявляет — uint32 rev = 0;
46 Цикл — for (int32 i = 0; i < 32; ++i)
48   Записывает в rev значение (rev << 1) | (InValue & 1)
49   Обновляет InValue операцией >>= с 1
51 Возвращает rev
```

<a id="sym-439809"></a>

## ElectraDecodersUtil::ExceedsMaxDimensions

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 59 · function

```
bool ElectraDecodersUtil::ExceedsMaxDimensions(const int64 InDimensionA,const int64 InDimensionB,const int64 InMaxDimensionA,const int64 InMaxDimensionB)
```

AST · строки 59–66

```
61 Объявляет — const int64 LongDimension = Max(InDimensionA, InDimensionB);
62 Объявляет — const int64 ShortDimension = Min(InDimensionA, InDimensionB);
63 Объявляет — const int64 MaxLongDimension = Max(InMaxDimensionA, InMaxDimensionB);
64 Объявляет — const int64 MaxShortDimension = Min(InMaxDimensionA, InMaxDimensionB);
65 Возвращает (LongDimension > MaxLongDimension && MaxLongDimension) || (ShortDimension > MaxShortDimension && MaxShortDimension)
```

<a id="sym-439810"></a>

## ElectraDecodersUtil::PrepareCodecTypeFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 68 · prototype

```
bool ElectraDecodersUtil::PrepareCodecTypeFormat(Electra::FCodecTypeFormat & InOutCodecTypeFormat)
```

[Разбор связанной реализации](symbols-0440.md#sym-439450)

<a id="sym-439811"></a>

## ElectraDecodersUtil::GetVariantValueSafeI64

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 70 · prototype

```
int64 ElectraDecodersUtil::GetVariantValueSafeI64(const TMap<FString,FVariant> & InFromMap,const FString & InName,int64 InDefaultValue=0)
```

[Разбор связанной реализации](symbols-0440.md#sym-439451)

<a id="sym-439812"></a>

## ElectraDecodersUtil::GetVariantValueSafeU64

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 71 · prototype

```
uint64 ElectraDecodersUtil::GetVariantValueSafeU64(const TMap<FString,FVariant> & InFromMap,const FString & InName,uint64 InDefaultValue=0)
```

[Разбор связанной реализации](symbols-0440.md#sym-439452)

<a id="sym-439813"></a>

## ElectraDecodersUtil::GetVariantValueSafeDouble

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 72 · prototype

```
double ElectraDecodersUtil::GetVariantValueSafeDouble(const TMap<FString,FVariant> & InFromMap,const FString & InName,double InDefaultValue=0.0)
```

[Разбор связанной реализации](symbols-0440.md#sym-439453)

<a id="sym-439814"></a>

## ElectraDecodersUtil::GetVariantValueUInt8Array

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 73 · prototype

```
TArray<uint8> ElectraDecodersUtil::GetVariantValueUInt8Array(const TMap<FString,FVariant> & InFromMap,const FString & InName)
```

[Разбор связанной реализации](symbols-0440.md#sym-439454)

<a id="sym-439815"></a>

## ElectraDecodersUtil::GetVariantValueFString

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/ElectraDecodersUtils.h, строка 74 · prototype

```
FString ElectraDecodersUtil::GetVariantValueFString(const TMap<FString,FVariant> & InFromMap,const FString & InName)
```

[Разбор связанной реализации](symbols-0440.md#sym-439455)

<a id="sym-439816"></a>

## IElectraCodecFormatUtilsModularFeature::~IElectraCodecFormatUtilsModularFeature

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraCodecFormatUtils.h, строка 15 · prototype

```
IElectraCodecFormatUtilsModularFeature::~IElectraCodecFormatUtilsModularFeature()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439817"></a>

## IElectraCodecFormatUtilsModularFeature::GetModularFeatureName

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraCodecFormatUtils.h, строка 17 · function

```
FName IElectraCodecFormatUtilsModularFeature::GetModularFeatureName()
```

AST · строки 17–21

```
19 Объявляет — static FName FeatureName = FName(TEXT("ElectraCodecFormatUtils"));
20 Возвращает FeatureName
```

<a id="sym-439818"></a>

## IElectraCodecFormatUtilsModularFeature::PrepareCodecTypeFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraCodecFormatUtils.h, строка 39 · prototype

```
bool IElectraCodecFormatUtilsModularFeature::PrepareCodecTypeFormat(Electra::FCodecTypeFormat & InOutCodecTypeFormat,const FCodecTypeFormatParams & InCodecTypeFormatParams)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439819"></a>

## IElectraDecoderOutput::~IElectraDecoderOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 17 · prototype

```
IElectraDecoderOutput::~IElectraDecoderOutput()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439820"></a>

## IElectraDecoderOutput::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 25 · prototype

```
EType IElectraDecoderOutput::GetType() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439821"></a>

## IElectraDecoderOutput::GetPTS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 27 · prototype

```
FTimespan IElectraDecoderOutput::GetPTS() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439822"></a>

## IElectraDecoderOutput::GetUserValue

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 28 · prototype

```
uint64 IElectraDecoderOutput::GetUserValue() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439823"></a>

## ENUM_CLASS_FLAGS

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 43 · prototype

```
ENUM_CLASS_FLAGS(EElectraDecoderFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-439824"></a>

## IElectraDecoderBitstreamInfo::~IElectraDecoderBitstreamInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 61 · prototype

```
IElectraDecoderBitstreamInfo::~IElectraDecoderBitstreamInfo()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439825"></a>

## IElectraDecoderBitstreamProcessor::~IElectraDecoderBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 69 · prototype

```
IElectraDecoderBitstreamProcessor::~IElectraDecoderBitstreamProcessor()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439826"></a>

## IElectraDecoderBitstreamProcessor::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 82 · prototype

```
bool IElectraDecoderBitstreamProcessor::WillModifyBitstreamInPlace()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439827"></a>

## IElectraDecoderBitstreamProcessor::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 87 · prototype

```
void IElectraDecoderBitstreamProcessor::Clear()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439828"></a>

## IElectraDecoderBitstreamProcessor::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 97 · prototype

```
EProcessResult IElectraDecoderBitstreamProcessor::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439829"></a>

## IElectraDecoderBitstreamProcessor::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 102 · prototype

```
void IElectraDecoderBitstreamProcessor::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439830"></a>

## IElectraDecoderBitstreamProcessor::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 107 · prototype

```
FString IElectraDecoderBitstreamProcessor::GetLastError()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439831"></a>

## IElectraDecoder::~IElectraDecoder

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 116 · prototype

```
IElectraDecoder::~IElectraDecoder()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439832"></a>

## IElectraDecoder::FError::IsSet

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 160 · function

```
bool IElectraDecoder::FError::IsSet() const
```

AST · строки 160–161

```
161 Возвращает Code || SdkCode || Message.Len()
```

<a id="sym-439833"></a>

## IElectraDecoder::FError::GetMessage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 162 · function

```
const FString & IElectraDecoder::FError::GetMessage() const
```

Границы Ctags · строки 162–163

```
163 Возвращает Message
```

<a id="sym-439834"></a>

## IElectraDecoder::FError::GetCode

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 164 · function

```
int32 IElectraDecoder::FError::GetCode() const
```

AST · строки 164–165

```
165 Возвращает Code
```

<a id="sym-439835"></a>

## IElectraDecoder::FError::GetSdkCode

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 166 · function

```
uint32 IElectraDecoder::FError::GetSdkCode() const
```

AST · строки 166–167

```
167 Возвращает SdkCode
```

<a id="sym-439836"></a>

## IElectraDecoder::FError::SetMessage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 169 · function

```
FError & IElectraDecoder::FError::SetMessage(const FString & InMessage)
```

Границы Ctags · строки 169–170

```
170 Записывает в Message значение InMessage
170 Возвращает *this
```

<a id="sym-439837"></a>

## IElectraDecoder::FError::SetCode

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 171 · function

```
FError & IElectraDecoder::FError::SetCode(int32 InCode)
```

Границы Ctags · строки 171–172

```
172 Записывает в Code значение InCode
172 Возвращает *this
```

<a id="sym-439838"></a>

## IElectraDecoder::FError::SetSdkCode

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 173 · function

```
FError & IElectraDecoder::FError::SetSdkCode(uint32 InSdkCode)
```

Границы Ctags · строки 173–174

```
174 Записывает в SdkCode значение InSdkCode
174 Возвращает *this
```

<a id="sym-439839"></a>

## IElectraDecoder::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 194 · prototype

```
EType IElectraDecoder::GetType() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439840"></a>

## IElectraDecoder::GetFeatures

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 201 · prototype

```
void IElectraDecoder::GetFeatures(TMap<FString,FVariant> & OutFeatures) const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439841"></a>

## IElectraDecoder::GetError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 206 · prototype

```
FError IElectraDecoder::GetError() const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439842"></a>

## IElectraDecoder::Close

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 214 · prototype

```
void IElectraDecoder::Close()
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439843"></a>

## IElectraDecoder::IsCompatibleWith

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 221 · prototype

```
ECSDCompatibility IElectraDecoder::IsCompatibleWith(const TMap<FString,FVariant> & CSDAndAdditionalOptions)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439844"></a>

## IElectraDecoder::ResetToCleanStart

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 227 · prototype

```
bool IElectraDecoder::ResetToCleanStart()
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439845"></a>

## IElectraDecoder::DecodeAccessUnit

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 247 · prototype

```
EDecoderError IElectraDecoder::DecodeAccessUnit(const FInputAccessUnit & InInputAccessUnit,const TMap<FString,FVariant> & InAdditionalOptions)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439846"></a>

## IElectraDecoder::SendEndOfData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 263 · prototype

```
EDecoderError IElectraDecoder::SendEndOfData()
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439847"></a>

## IElectraDecoder::Flush

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 276 · prototype

```
EDecoderError IElectraDecoder::Flush()
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439848"></a>

## IElectraDecoder::HaveOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 297 · prototype

```
EOutputStatus IElectraDecoder::HaveOutput()
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439849"></a>

## IElectraDecoder::GetOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 311 · prototype

```
TSharedPtr<IElectraDecoderOutput,ESPMode::ThreadSafe> IElectraDecoder::GetOutput()
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439850"></a>

## IElectraDecoder::CreateBitstreamProcessor

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 317 · prototype

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> IElectraDecoder::CreateBitstreamProcessor()
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439851"></a>

## IElectraDecoder::Suspend

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 319 · prototype

```
void IElectraDecoder::Suspend()
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439852"></a>

## IElectraDecoder::Resume

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoder.h, строка 320 · prototype

```
void IElectraDecoder::Resume()
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439853"></a>

## IElectraDecoderAudioOutput::~IElectraDecoderAudioOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputAudio.h, строка 10 · prototype

```
IElectraDecoderAudioOutput::~IElectraDecoderAudioOutput()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439854"></a>

## IElectraDecoderAudioOutput::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputAudio.h, строка 11 · function

```
EType IElectraDecoderAudioOutput::GetType() const
```

AST · строки 11–14

```
13 Возвращает EType::Audio
```

<a id="sym-439855"></a>

## IElectraDecoderAudioOutput::GetNumChannels

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputAudio.h, строка 40 · prototype

```
int32 IElectraDecoderAudioOutput::GetNumChannels() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439856"></a>

## IElectraDecoderAudioOutput::GetSampleRate

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputAudio.h, строка 46 · prototype

```
int32 IElectraDecoderAudioOutput::GetSampleRate() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439857"></a>

## IElectraDecoderAudioOutput::GetNumFrames

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputAudio.h, строка 51 · prototype

```
int32 IElectraDecoderAudioOutput::GetNumFrames() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439858"></a>

## IElectraDecoderAudioOutput::IsInterleaved

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputAudio.h, строка 59 · prototype

```
bool IElectraDecoderAudioOutput::IsInterleaved() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439859"></a>

## IElectraDecoderAudioOutput::GetChannelPosition

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputAudio.h, строка 67 · prototype

```
EChannelPosition IElectraDecoderAudioOutput::GetChannelPosition(int32 InChannelNumber) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439860"></a>

## IElectraDecoderAudioOutput::GetSampleFormat

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputAudio.h, строка 73 · prototype

```
ESampleFormat IElectraDecoderAudioOutput::GetSampleFormat() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439861"></a>

## IElectraDecoderAudioOutput::GetBytesPerSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputAudio.h, строка 80 · prototype

```
int32 IElectraDecoderAudioOutput::GetBytesPerSample() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439862"></a>

## IElectraDecoderAudioOutput::GetBytesPerFrame

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputAudio.h, строка 88 · prototype

```
int32 IElectraDecoderAudioOutput::GetBytesPerFrame() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439863"></a>

## IElectraDecoderAudioOutput::GetData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputAudio.h, строка 96 · prototype

```
const void * IElectraDecoderAudioOutput::GetData(int32 InChannelNumber) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439864"></a>

## IElectraDecoderVideoOutput::~IElectraDecoderVideoOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 41 · prototype

```
IElectraDecoderVideoOutput::~IElectraDecoderVideoOutput()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439865"></a>

## IElectraDecoderVideoOutput::GetType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 42 · function

```
EType IElectraDecoderVideoOutput::GetType() const
```

AST · строки 42–45

```
44 Возвращает EType::Video
```

<a id="sym-439866"></a>

## IElectraDecoderVideoOutput::GetOutputType

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 63 · prototype

```
EOutputType IElectraDecoderVideoOutput::GetOutputType() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439867"></a>

## IElectraDecoderVideoOutput::GetWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 70 · prototype

```
int32 IElectraDecoderVideoOutput::GetWidth() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439868"></a>

## IElectraDecoderVideoOutput::GetHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 77 · prototype

```
int32 IElectraDecoderVideoOutput::GetHeight() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439869"></a>

## IElectraDecoderVideoOutput::GetDecodedWidth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 87 · prototype

```
int32 IElectraDecoderVideoOutput::GetDecodedWidth() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439870"></a>

## IElectraDecoderVideoOutput::GetDecodedHeight

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 97 · prototype

```
int32 IElectraDecoderVideoOutput::GetDecodedHeight() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439871"></a>

## IElectraDecoderVideoOutput::GetCropValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 104 · prototype

```
FElectraVideoDecoderOutputCropValues IElectraDecoderVideoOutput::GetCropValues() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439872"></a>

## IElectraDecoderVideoOutput::GetAspectRatioW

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 109 · prototype

```
int32 IElectraDecoderVideoOutput::GetAspectRatioW() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439873"></a>

## IElectraDecoderVideoOutput::GetAspectRatioH

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 114 · prototype

```
int32 IElectraDecoderVideoOutput::GetAspectRatioH() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439874"></a>

## IElectraDecoderVideoOutput::GetFrameRateNumerator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 120 · prototype

```
int32 IElectraDecoderVideoOutput::GetFrameRateNumerator() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439875"></a>

## IElectraDecoderVideoOutput::GetFrameRateDenominator

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 126 · prototype

```
int32 IElectraDecoderVideoOutput::GetFrameRateDenominator() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439876"></a>

## IElectraDecoderVideoOutput::GetNumberOfBits

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 131 · prototype

```
int32 IElectraDecoderVideoOutput::GetNumberOfBits() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439877"></a>

## IElectraDecoderVideoOutput::GetExtraValues

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 137 · prototype

```
void IElectraDecoderVideoOutput::GetExtraValues(TMap<FString,FVariant> & OutExtraValues) const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439878"></a>

## IElectraDecoderVideoOutput::GetPlatformOutputHandle

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 143 · prototype

```
void * IElectraDecoderVideoOutput::GetPlatformOutputHandle(EElectraDecoderPlatformOutputHandleType InTypeOfHandle) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439879"></a>

## IElectraDecoderVideoOutput::CopyPlatformImage

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecoderOutputVideo.h, строка 158 · prototype

```
EImageCopyResult IElectraDecoderVideoOutput::CopyPlatformImage(IElectraDecoderVideoOutputCopyResources * InCopyResources) const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439880"></a>

## IElectraDecodersModule::~IElectraDecodersModule

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecodersModule.h, строка 17 · prototype

```
IElectraDecodersModule::~IElectraDecodersModule()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439881"></a>

## IElectraDecodersModule::RegisterDecodersWithCodecFactory

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/IElectraDecodersModule.h, строка 19 · prototype

```
void IElectraDecodersModule::RegisterDecodersWithCodecFactory(IElectraCodecRegistry * InCodecFactoryToRegisterWith)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439882"></a>

## FElectraDecoderOutputSync::FElectraDecoderOutputSync

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecoderPlatformOutputHandleTypes.h, строка 19 · prototype

```
FElectraDecoderOutputSync::FElectraDecoderOutputSync()
```

[Разбор связанной реализации](symbols-0441.md#sym-440303)

<a id="sym-439883"></a>

## FElectraDecoderOutputSync::~FElectraDecoderOutputSync

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecoderPlatformOutputHandleTypes.h, строка 20 · prototype

```
FElectraDecoderOutputSync::~FElectraDecoderOutputSync()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439884"></a>

## IElectraDecoderVideoOutputImageBuffers::GetCodec4CC

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecoderPlatformOutputHandleTypes.h, строка 27 · prototype

```
uint32 IElectraDecoderVideoOutputImageBuffers::GetCodec4CC() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439885"></a>

## IElectraDecoderVideoOutputImageBuffers::GetNumberOfBuffers

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecoderPlatformOutputHandleTypes.h, строка 30 · prototype

```
int32 IElectraDecoderVideoOutputImageBuffers::GetNumberOfBuffers() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439886"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferDataByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecoderPlatformOutputHandleTypes.h, строка 33 · prototype

```
TSharedPtr<TArray64<uint8>,ESPMode::ThreadSafe> IElectraDecoderVideoOutputImageBuffers::GetBufferDataByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439887"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferTextureByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecoderPlatformOutputHandleTypes.h, строка 36 · prototype

```
void * IElectraDecoderVideoOutputImageBuffers::GetBufferTextureByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439888"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferTextureSyncByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecoderPlatformOutputHandleTypes.h, строка 39 · prototype

```
bool IElectraDecoderVideoOutputImageBuffers::GetBufferTextureSyncByIndex(int32 InBufferIndex,FElectraDecoderOutputSync & SyncObject) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439889"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferFormatByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecoderPlatformOutputHandleTypes.h, строка 42 · prototype

```
EPixelFormat IElectraDecoderVideoOutputImageBuffers::GetBufferFormatByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439890"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferEncodingByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecoderPlatformOutputHandleTypes.h, строка 45 · prototype

```
EElectraTextureSamplePixelEncoding IElectraDecoderVideoOutputImageBuffers::GetBufferEncodingByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439891"></a>

## IElectraDecoderVideoOutputImageBuffers::GetBufferPitchByIndex

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecoderPlatformOutputHandleTypes.h, строка 48 · prototype

```
int32 IElectraDecoderVideoOutputImageBuffers::GetBufferPitchByIndex(int32 InBufferIndex) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-439892"></a>

## FElectraDecodersPlatformResourcesLinux::CreatePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecodersPlatformResources.h, строка 16 · prototype

```
IDecoderPlatformResource * FElectraDecodersPlatformResourcesLinux::CreatePlatformVideoResource(void * InOwnerHandle,const TMap<FString,FVariant> InOptions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439037)

<a id="sym-439893"></a>

## FElectraDecodersPlatformResourcesLinux::ReleasePlatformVideoResource

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecodersPlatformResources.h, строка 17 · prototype

```
void FElectraDecodersPlatformResourcesLinux::ReleasePlatformVideoResource(void * InOwnerHandle,IDecoderPlatformResource * InHandleToRelease)
```

Реализация для этой записи пока не установлена.

<a id="sym-439894"></a>

## FElectraDecodersPlatformResourcesLinux::SetupOutputTextureSample

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Linux/LinuxElectraDecodersPlatformResources.h, строка 19 · prototype

```
bool FElectraDecodersPlatformResourcesLinux::SetupOutputTextureSample(FString & OutErrorMessage,TSharedPtr<FElectraTextureSample,ESPMode::ThreadSafe> InOutTextureSampleToSetup,TSharedPtr<IElectraDecoderVideoOutput,ESPMode::ThreadSafe> InDecoderOutput,TSharedPtr<Electra::FParamDict,ESPMode::ThreadSafe> InOutBufferPropertes,IDecoderPlatformResource * InPlatformResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-439895"></a>

## FElectraDecoderBitstreamProcessorAV1::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraBitstreamProcessor_AV1.h, строка 11 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraDecoderBitstreamProcessorAV1::Create(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

AST · строки 11–12

```
12 Возвращает MakeShareable<>(new FElectraDecoderBitstreamProcessorAV1(InDecoderParams, InInitialCodecFormat, InAdditionalFormatParams))
```

<a id="sym-439896"></a>

## FElectraDecoderBitstreamProcessorAV1::~FElectraDecoderBitstreamProcessorAV1

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraBitstreamProcessor_AV1.h, строка 14 · prototype

```
FElectraDecoderBitstreamProcessorAV1::~FElectraDecoderBitstreamProcessorAV1()
```

[Разбор связанной реализации](symbols-0440.md#sym-439354)

<a id="sym-439897"></a>

## FElectraDecoderBitstreamProcessorAV1::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraBitstreamProcessor_AV1.h, строка 15 · prototype

```
bool FElectraDecoderBitstreamProcessorAV1::WillModifyBitstreamInPlace()
```

[Разбор связанной реализации](symbols-0440.md#sym-439356)

<a id="sym-439898"></a>

## FElectraDecoderBitstreamProcessorAV1::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraBitstreamProcessor_AV1.h, строка 16 · prototype

```
void FElectraDecoderBitstreamProcessorAV1::Clear()
```

[Разбор связанной реализации](symbols-0440.md#sym-439357)

<a id="sym-439899"></a>

## FElectraDecoderBitstreamProcessorAV1::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraBitstreamProcessor_AV1.h, строка 17 · prototype

```
EProcessResult FElectraDecoderBitstreamProcessorAV1::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

[Разбор связанной реализации](symbols-0440.md#sym-439358)

<a id="sym-439900"></a>

## FElectraDecoderBitstreamProcessorAV1::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraBitstreamProcessor_AV1.h, строка 18 · prototype

```
void FElectraDecoderBitstreamProcessorAV1::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

[Разбор связанной реализации](symbols-0440.md#sym-439359)

<a id="sym-439901"></a>

## FElectraDecoderBitstreamProcessorAV1::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraBitstreamProcessor_AV1.h, строка 19 · prototype

```
FString FElectraDecoderBitstreamProcessorAV1::GetLastError()
```

[Разбор связанной реализации](symbols-0440.md#sym-439360)

<a id="sym-439902"></a>

## FElectraDecoderBitstreamProcessorAV1::FElectraDecoderBitstreamProcessorAV1

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraBitstreamProcessor_AV1.h, строка 22 · prototype

```
FElectraDecoderBitstreamProcessorAV1::FElectraDecoderBitstreamProcessorAV1(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

[Разбор связанной реализации](symbols-0440.md#sym-439355)

<a id="sym-439903"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 34 · prototype

```
bool ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::Parse(const TConstArrayView<uint8> & InDCR)
```

[Разбор связанной реализации](symbols-0440.md#sym-439363)

<a id="sym-439904"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetRawData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 36 · function

```
const TArray<uint8> & ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetRawData() const
```

Границы Ctags · строки 36–37

```
37 Возвращает RawData
```

<a id="sym-439905"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetCodecSpecificData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 38 · function

```
const TArray<uint8> & ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetCodecSpecificData() const
```

Границы Ctags · строки 38–39

```
39 Возвращает CSD
```

<a id="sym-439906"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetProfile

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 41 · function

```
uint8 ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetProfile() const
```

AST · строки 41–42

```
42 Возвращает Profile
```

<a id="sym-439907"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetLevel

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 43 · function

```
uint8 ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetLevel() const
```

AST · строки 43–44

```
44 Возвращает Level
```

<a id="sym-439908"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetTier

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 45 · function

```
uint8 ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetTier() const
```

AST · строки 45–46

```
46 Возвращает Tier
```

<a id="sym-439909"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetBitDepth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 47 · function

```
uint8 ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetBitDepth() const
```

AST · строки 47–48

```
48 Возвращает BitDepth
```

<a id="sym-439910"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetColorInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 50 · function

```
const FColorInfo & ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetColorInfo() const
```

Границы Ctags · строки 50–51

```
51 Возвращает ColorInfo
```

<a id="sym-439911"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetCodecSpecifierRFC6381

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 53 · function

```
FString ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetCodecSpecifierRFC6381() const
```

AST · строки 53–62

```
55 Объявляет — FString rfc(FString::Printf(TEXT("av01.%d.%02d%c.%02d.%d.%d%d%d.%02d.%02d.%02d.%d"), Profile, Level, Tier?TCHAR('H'):TCHAR('M'), BitDepth, ColorInfo.monochrome, ColorInfo.chromaSubsamplingX, ColorInfo.chromaSubsamplingY, ColorInfo.chromaSamplingPosition, ColorInfo.colorPrimaries, ColorInfo.transferCharacteristics, ColorInfo.matrixCoefficients, ColorInfo.videoFullRangeFlag));
57 Если (rfc.EndsWith(TEXT(".0.110.01.01.01.0")))
59   Вызывает rfc.LeftChopInline(17)
61 Возвращает rfc
```

<a id="sym-439912"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 64 · prototype

```
FString ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetFormatInfo()
```

[Разбор связанной реализации](symbols-0440.md#sym-439362)

<a id="sym-439913"></a>

## ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 66 · prototype

```
FString ElectraDecodersUtil::AV1Video::FAV1CodecConfigurationRecord::GetFormatInfo(uint32 InProfile,uint32 InLevel)
```

[Разбор связанной реализации](symbols-0440.md#sym-439361)

<a id="sym-439914"></a>

## ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1::FBitstreamReaderAV1

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 84 · prototype

```
ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1::FBitstreamReaderAV1()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-439915"></a>

## ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1::FBitstreamReaderAV1

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 85 · function

```
ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1::FBitstreamReaderAV1(const uint8 * InData,uint64 InDataSize)
```

AST · строки 85–87

```
86 Инициализирует — : Electra::FBitstreamReader(InData, InDataSize)
87 Пустое тело функции.
```

<a id="sym-439916"></a>

## ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1::uvlc

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 89 · function

```
uint32 ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1::uvlc()
```

AST · строки 89–101

```
91 Объявляет — uint32 leadingZeros = 0;
92 Цикл с условием — while(!GetBits(1))
94   Если (++leadingZeros == 32)
96     Возвращает 0xffffffffU
99 Объявляет — uint32 v = GetBits(leadingZeros);
100 Возвращает v + ((1U << leadingZeros) - 1U)
```

<a id="sym-439917"></a>

## ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1::GetByte

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 103 · function

```
uint8 ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1::GetByte()
```

AST · строки 103–107

```
105 Вызывает check(IsByteAligned())
106 Возвращает (DataSize - BytePosition) ? Data[BytePosition++] : 0U
```

<a id="sym-439918"></a>

## ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1::leb128

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 109 · function

```
uint32 ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1::leb128(uint32 & OutNumBytesRead)
```

AST · строки 109–129

```
111 Объявляет — uint64 v = 0;
112 Объявляет — uint32 Shift = 0;
113 Объявляет — bool bMore = false;
114 Записывает в OutNumBytesRead значение 0
115 Тело цикла — do
117   Объявляет — uint8 lb = GetByte();
118   Записывает в bMore значение !!(lb & 0x80)
119   Обновляет v операцией |= с (uint64)(lb & 0x7fU) << Shift
120   Обновляет Shift операцией += с 7
121   Операция — ++OutNumBytesRead
115 Условие продолжения — (bMore && Shift < 56)
123 Если (v > 0xffffffffU || bMore)
126   Возвращает 0
128 Возвращает (uint32)(v & 0xffffffffU)
```

<a id="sym-439919"></a>

## ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1::leb128

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 130 · function

```
uint32 ElectraDecodersUtil::AV1Video::FBitstreamReaderAV1::leb128()
```

AST · строки 130–134

```
132 Объявляет — uint32 nr;
133 Возвращает leb128(nr)
```

<a id="sym-439920"></a>

## ElectraDecodersUtil::AV1Video::FMetadata_hdr_cll::ParseFrom

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 236 · prototype

```
bool ElectraDecodersUtil::AV1Video::FMetadata_hdr_cll::ParseFrom(FBitstreamReaderAV1 & InReader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439364)

<a id="sym-439921"></a>

## ElectraDecodersUtil::AV1Video::FMetadata_hdr_mdvc::ParseFrom

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 247 · prototype

```
bool ElectraDecodersUtil::AV1Video::FMetadata_hdr_mdvc::ParseFrom(FBitstreamReaderAV1 & InReader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439365)

<a id="sym-439922"></a>

## ElectraDecodersUtil::AV1Video::FSequenceHeader::ParseFrom

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AOMedia/ElectraUtilsAV1Video.h, строка 344 · prototype

```
bool ElectraDecodersUtil::AV1Video::FSequenceHeader::ParseFrom(FBitstreamReaderAV1 & InReader)
```

[Разбор связанной реализации](symbols-0440.md#sym-439366)

<a id="sym-439923"></a>

## Electra::FAudioChannelMapper::FAudioChannelMapper

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 43 · prototype

```
UE_API Electra::FAudioChannelMapper::FAudioChannelMapper()
```

[Разбор связанной реализации](symbols-0440.md#sym-439367)

<a id="sym-439924"></a>

## Electra::FAudioChannelMapper::~FAudioChannelMapper

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 44 · prototype

```
UE_API Electra::FAudioChannelMapper::~FAudioChannelMapper()
```

[Разбор связанной реализации](symbols-0440.md#sym-439368)

<a id="sym-439925"></a>

## Electra::FAudioChannelMapper::Initialize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 47 · prototype

```
UE_API bool Electra::FAudioChannelMapper::Initialize(int32 NumBytesPerSample,uint32 ChannelConfiguration)
```

[Разбор связанной реализации](symbols-0440.md#sym-439370)

Комментарий исходника

```
Initializes with an ISO/IEC 23001-8 channel configuration value from Table 7 (compatible with ISO/IEC 14496-3:2009/Amd 4)
```

<a id="sym-439926"></a>

## Electra::FAudioChannelMapper::Initialize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 50 · prototype

```
UE_API bool Electra::FAudioChannelMapper::Initialize(int32 NumBytesPerSample,TArrayView<const FSourceLayout> ChannelPositions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439371)

Комментарий исходника

```
Initializes with ISO/IEC 23001-8 channel positions.
```

<a id="sym-439927"></a>

## Electra::FAudioChannelMapper::IsInitialized

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 52 · prototype

```
UE_API bool Electra::FAudioChannelMapper::IsInitialized() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439372)

<a id="sym-439928"></a>

## Electra::FAudioChannelMapper::Reset

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 54 · prototype

```
UE_API void Electra::FAudioChannelMapper::Reset()
```

[Разбор связанной реализации](symbols-0440.md#sym-439373)

<a id="sym-439929"></a>

## Electra::FAudioChannelMapper::GetNumTargetChannels

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 57 · prototype

```
UE_API int32 Electra::FAudioChannelMapper::GetNumTargetChannels() const
```

[Разбор связанной реализации](symbols-0440.md#sym-439374)

Комментарий исходника

```
Gets the number of output channels mapped to the UE internal layout.
```

<a id="sym-439930"></a>

## Electra::FAudioChannelMapper::MapChannels

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 60 · prototype

```
UE_API void Electra::FAudioChannelMapper::MapChannels(void * OutputBuffer,uint32 OutputBufferSize,const void * InputBuffer,uint32 InputBufferSize,int32 NumSamplesPerChannel) const
```

[Разбор связанной реализации](symbols-0440.md#sym-439375)

Комментарий исходника

```
Maps the supported input channels to the output channels in UE internal layout.
```

<a id="sym-439931"></a>

## Electra::FAudioChannelMapper::Initialize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 62 · prototype

```
UE_API bool Electra::FAudioChannelMapper::Initialize(TSharedPtr<IElectraDecoderAudioOutput,ESPMode::ThreadSafe> InSampleBlock)
```

[Разбор связанной реализации](symbols-0440.md#sym-439369)

<a id="sym-439932"></a>

## Electra::FAudioChannelMapper::CanBeCopiedDirectly

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 72 · prototype

```
bool Electra::FAudioChannelMapper::CanBeCopiedDirectly(TArrayView<const FSourceLayout> ChannelPositions)
```

[Разбор связанной реализации](symbols-0440.md#sym-439377)

<a id="sym-439933"></a>

## Electra::FAudioChannelMapper::CanBeCopiedDirectly

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 73 · prototype

```
bool Electra::FAudioChannelMapper::CanBeCopiedDirectly(TSharedPtr<IElectraDecoderAudioOutput,ESPMode::ThreadSafe> InSampleBlock)
```

[Разбор связанной реализации](symbols-0440.md#sym-439376)

<a id="sym-439934"></a>

## Electra::FAudioChannelMapper::MatchesResamplerLayout

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 74 · prototype

```
int32 Electra::FAudioChannelMapper::MatchesResamplerLayout(TArray<FTargetSource> & InputSources)
```

[Разбор связанной реализации](symbols-0440.md#sym-439378)

<a id="sym-439935"></a>

## Electra::FAudioChannelMapper::CreateResamplerChannelMapping

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/AudioChannelMapper.h, строка 75 · prototype

```
void Electra::FAudioChannelMapper::CreateResamplerChannelMapping(int32 ResamplerChannelIndex,const TArray<FTargetSource> & InSources)
```

[Разбор связанной реализации](symbols-0440.md#sym-439379)

<a id="sym-439936"></a>

## FElectraDecoderBitstreamProcessorDefault::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorDefault.h, строка 11 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraDecoderBitstreamProcessorDefault::Create()
```

AST · строки 11–12

```
12 Возвращает MakeShareable<>(new FElectraDecoderBitstreamProcessorDefault)
```

<a id="sym-439937"></a>

## FElectraDecoderBitstreamProcessorDefault::~FElectraDecoderBitstreamProcessorDefault

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorDefault.h, строка 14 · prototype

```
FElectraDecoderBitstreamProcessorDefault::~FElectraDecoderBitstreamProcessorDefault()
```

[Разбор связанной реализации](symbols-0440.md#sym-439381)

<a id="sym-439938"></a>

## FElectraDecoderBitstreamProcessorDefault::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorDefault.h, строка 15 · prototype

```
bool FElectraDecoderBitstreamProcessorDefault::WillModifyBitstreamInPlace()
```

[Разбор связанной реализации](symbols-0440.md#sym-439383)

<a id="sym-439939"></a>

## FElectraDecoderBitstreamProcessorDefault::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorDefault.h, строка 16 · prototype

```
void FElectraDecoderBitstreamProcessorDefault::Clear()
```

[Разбор связанной реализации](symbols-0440.md#sym-439384)

<a id="sym-439940"></a>

## FElectraDecoderBitstreamProcessorDefault::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorDefault.h, строка 17 · prototype

```
EProcessResult FElectraDecoderBitstreamProcessorDefault::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

[Разбор связанной реализации](symbols-0440.md#sym-439385)

<a id="sym-439941"></a>

## FElectraDecoderBitstreamProcessorDefault::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorDefault.h, строка 18 · prototype

```
void FElectraDecoderBitstreamProcessorDefault::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

[Разбор связанной реализации](symbols-0440.md#sym-439386)

<a id="sym-439942"></a>

## FElectraDecoderBitstreamProcessorDefault::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorDefault.h, строка 19 · prototype

```
FString FElectraDecoderBitstreamProcessorDefault::GetLastError()
```

[Разбор связанной реализации](symbols-0440.md#sym-439387)

<a id="sym-439943"></a>

## FElectraDecoderBitstreamProcessorDefault::FElectraDecoderBitstreamProcessorDefault

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorDefault.h, строка 22 · prototype

```
FElectraDecoderBitstreamProcessorDefault::FElectraDecoderBitstreamProcessorDefault()
```

[Разбор связанной реализации](symbols-0440.md#sym-439382)

<a id="sym-439944"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorGenericVideo.h, строка 11 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraDecoderBitstreamProcessorGenericVideo::Create(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

AST · строки 11–12

```
12 Возвращает MakeShareable<>(new FElectraDecoderBitstreamProcessorGenericVideo(InDecoderParams, InInitialCodecFormat, InAdditionalFormatParams))
```

<a id="sym-439945"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::~FElectraDecoderBitstreamProcessorGenericVideo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorGenericVideo.h, строка 14 · prototype

```
FElectraDecoderBitstreamProcessorGenericVideo::~FElectraDecoderBitstreamProcessorGenericVideo()
```

[Разбор связанной реализации](symbols-0440.md#sym-439398)

<a id="sym-439946"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorGenericVideo.h, строка 15 · prototype

```
bool FElectraDecoderBitstreamProcessorGenericVideo::WillModifyBitstreamInPlace()
```

[Разбор связанной реализации](symbols-0440.md#sym-439400)

<a id="sym-439947"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorGenericVideo.h, строка 16 · prototype

```
void FElectraDecoderBitstreamProcessorGenericVideo::Clear()
```

[Разбор связанной реализации](symbols-0440.md#sym-439401)

<a id="sym-439948"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorGenericVideo.h, строка 17 · prototype

```
EProcessResult FElectraDecoderBitstreamProcessorGenericVideo::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

[Разбор связанной реализации](symbols-0440.md#sym-439402)

<a id="sym-439949"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorGenericVideo.h, строка 18 · prototype

```
void FElectraDecoderBitstreamProcessorGenericVideo::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

[Разбор связанной реализации](symbols-0440.md#sym-439403)

<a id="sym-439950"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorGenericVideo.h, строка 19 · prototype

```
FString FElectraDecoderBitstreamProcessorGenericVideo::GetLastError()
```

[Разбор связанной реализации](symbols-0440.md#sym-439404)

<a id="sym-439951"></a>

## FElectraDecoderBitstreamProcessorGenericVideo::FElectraDecoderBitstreamProcessorGenericVideo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/ElectraBitstreamProcessorGenericVideo.h, строка 22 · prototype

```
FElectraDecoderBitstreamProcessorGenericVideo::FElectraDecoderBitstreamProcessorGenericVideo(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

[Разбор связанной реализации](symbols-0440.md#sym-439399)

<a id="sym-439952"></a>

## FElectraDecoderBitstreamProcessorVPx::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraBitstreamProcessorVPx.h, строка 11 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraDecoderBitstreamProcessorVPx::Create(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

AST · строки 11–12

```
12 Возвращает MakeShareable<>(new FElectraDecoderBitstreamProcessorVPx(InDecoderParams, InInitialCodecFormat, InAdditionalFormatParams))
```

<a id="sym-439953"></a>

## FElectraDecoderBitstreamProcessorVPx::~FElectraDecoderBitstreamProcessorVPx

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraBitstreamProcessorVPx.h, строка 14 · prototype

```
FElectraDecoderBitstreamProcessorVPx::~FElectraDecoderBitstreamProcessorVPx()
```

[Разбор связанной реализации](symbols-0440.md#sym-439469)

<a id="sym-439954"></a>

## FElectraDecoderBitstreamProcessorVPx::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraBitstreamProcessorVPx.h, строка 15 · prototype

```
bool FElectraDecoderBitstreamProcessorVPx::WillModifyBitstreamInPlace()
```

[Разбор связанной реализации](symbols-0440.md#sym-439471)

<a id="sym-439955"></a>

## FElectraDecoderBitstreamProcessorVPx::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraBitstreamProcessorVPx.h, строка 16 · prototype

```
void FElectraDecoderBitstreamProcessorVPx::Clear()
```

[Разбор связанной реализации](symbols-0440.md#sym-439472)

<a id="sym-439956"></a>

## FElectraDecoderBitstreamProcessorVPx::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraBitstreamProcessorVPx.h, строка 17 · prototype

```
EProcessResult FElectraDecoderBitstreamProcessorVPx::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

[Разбор связанной реализации](symbols-0440.md#sym-439473)

<a id="sym-439957"></a>

## FElectraDecoderBitstreamProcessorVPx::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraBitstreamProcessorVPx.h, строка 18 · prototype

```
void FElectraDecoderBitstreamProcessorVPx::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

[Разбор связанной реализации](symbols-0440.md#sym-439474)

<a id="sym-439958"></a>

## FElectraDecoderBitstreamProcessorVPx::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraBitstreamProcessorVPx.h, строка 19 · prototype

```
FString FElectraDecoderBitstreamProcessorVPx::GetLastError()
```

[Разбор связанной реализации](symbols-0440.md#sym-439475)

<a id="sym-439959"></a>

## FElectraDecoderBitstreamProcessorVPx::FElectraDecoderBitstreamProcessorVPx

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraBitstreamProcessorVPx.h, строка 22 · prototype

```
FElectraDecoderBitstreamProcessorVPx::FElectraDecoderBitstreamProcessorVPx(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

[Разбор связанной реализации](symbols-0440.md#sym-439470)

<a id="sym-439960"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 32 · prototype

```
bool ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::Parse(int32 InVP8Or9,const TConstArrayView<uint8> & InDCR)
```

[Разбор связанной реализации](symbols-0440.md#sym-439478)

<a id="sym-439961"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetRawData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 34 · function

```
const TArray<uint8> & ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetRawData() const
```

Границы Ctags · строки 34–35

```
35 Возвращает RawData
```

<a id="sym-439962"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetCodecSpecificData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 36 · function

```
const TArray<uint8> & ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetCodecSpecificData() const
```

Границы Ctags · строки 36–37

```
37 Возвращает CSD
```

<a id="sym-439963"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetVPxVersion

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 39 · function

```
int32 ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetVPxVersion() const
```

AST · строки 39–40

```
40 Возвращает VPx
```

<a id="sym-439964"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetProfile

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 42 · function

```
uint8 ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetProfile() const
```

AST · строки 42–43

```
43 Возвращает Profile
```

<a id="sym-439965"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetLevel

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 44 · function

```
uint8 ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetLevel() const
```

AST · строки 44–45

```
45 Возвращает Level
```

<a id="sym-439966"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetBitDepth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 46 · function

```
uint8 ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetBitDepth() const
```

AST · строки 46–47

```
47 Возвращает BitDepth
```

<a id="sym-439967"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetColorInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 49 · function

```
const FColorInfo & ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetColorInfo() const
```

Границы Ctags · строки 49–50

```
50 Возвращает ColorInfo
```

<a id="sym-439968"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetCodecSpecifierRFC6381

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 52 · function

```
FString ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetCodecSpecifierRFC6381() const
```

AST · строки 52–60

```
54 Объявляет — FString Common = FString::Printf(TEXT("vp0%d.%02d.%02d.%02d"), VPx, Profile, Level, BitDepth);
55 Если (ColorInfo.chromaSubsampling != 1 || ColorInfo.colourPrimaries != 1 || ColorInfo.transferCharacteristics != 1 || ColorInfo.matrixCoefficients != 1 || ColorInfo.videoFullRangeFlag != 0)
57   Обновляет Common операцией += с FString::Printf(TEXT(".%02d.%02d.%02d.%02d.%02d"), ColorInfo.chromaSubsampling, ColorInfo.colourPrimaries, ColorInfo.transferCharacteristics, ColorInfo.matrixCoefficients, ColorInfo.videoFullRangeFlag)
59 Возвращает Common
```

<a id="sym-439969"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 62 · prototype

```
FString ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetFormatInfo()
```

[Разбор связанной реализации](symbols-0440.md#sym-439477)

<a id="sym-439970"></a>

## ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 64 · prototype

```
FString ElectraDecodersUtil::VPxVideo::FVPCodecConfigurationRecord::GetFormatInfo(uint32 InProfile,uint32 InLevel)
```

[Разбор связанной реализации](symbols-0440.md#sym-439476)

<a id="sym-439971"></a>

## ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader::IsKeyframe

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 142 · function

```
bool ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader::IsKeyframe() const
```

Результат определяет оператор == для левого операнда frame_type и правого операнда 0.

AST · строки 142–143

```
143 Возвращает frame_type == 0
```

<a id="sym-439972"></a>

## ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader::GetProfile

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 144 · function

```
int32 ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader::GetProfile() const
```

AST · строки 144–145

```
145 Возвращает (profile_high_bit << 1) + profile_low_bit
```

<a id="sym-439973"></a>

## ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader::GetBitDepth

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 146 · function

```
int32 ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader::GetBitDepth() const
```

AST · строки 146–147

```
147 Возвращает GetProfile() >= 2 ? (ten_or_twelve_bit ? 12 : 10) : 8
```

<a id="sym-439974"></a>

## ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader::GetColorSpace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 148 · function

```
EColorSpace ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader::GetColorSpace() const
```

AST · строки 148–149

```
149 Возвращает (EColorSpace) color_space
```

<a id="sym-439975"></a>

## ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader::GetColorRange

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 150 · function

```
EColorRange ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader::GetColorRange() const
```

AST · строки 150–151

```
151 Возвращает (EColorRange) color_range
```

<a id="sym-439976"></a>

## ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader::GetSubSampling

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 152 · function

```
ESubSampling ElectraDecodersUtil::VPxVideo::FVP9UncompressedHeader::GetSubSampling() const
```

AST · строки 152–153

```
153 Возвращает (ESubSampling)((subsampling_y << 1) + subsampling_x)
```

<a id="sym-439977"></a>

## ElectraDecodersUtil::VPxVideo::GetVP9SuperframeSizes

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 156 · prototype

```
bool ElectraDecodersUtil::VPxVideo::GetVP9SuperframeSizes(TArray<uint32> & OutSizes,const void * Data,int64 Size)
```

[Разбор связанной реализации](symbols-0440.md#sym-439479)

<a id="sym-439978"></a>

## ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 157 · prototype

```
bool ElectraDecodersUtil::VPxVideo::ParseVP9UncompressedHeader(FVP9UncompressedHeader & OutHeader,const void * Data,int64 Size)
```

[Разбор связанной реализации](symbols-0440.md#sym-439480)

<a id="sym-439979"></a>

## ElectraDecodersUtil::VPxVideo::FVP8UncompressedHeader::IsKeyframe

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 173 · function

```
bool ElectraDecodersUtil::VPxVideo::FVP8UncompressedHeader::IsKeyframe() const
```

Результат определяет оператор == для левого операнда key_frame и правого операнда 0.

AST · строки 173–174

```
174 Возвращает key_frame == 0
```

<a id="sym-439980"></a>

## ElectraDecodersUtil::VPxVideo::ParseVP8UncompressedHeader

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/Google/ElectraUtilsVPxVideo.h, строка 177 · prototype

```
bool ElectraDecodersUtil::VPxVideo::ParseVP8UncompressedHeader(FVP8UncompressedHeader & OutHeader,const void * Data,int64 Size)
```

[Разбор связанной реализации](symbols-0440.md#sym-439484)

<a id="sym-439981"></a>

## FElectraDecoderBitstreamProcessorH264::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H264.h, строка 11 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraDecoderBitstreamProcessorH264::Create(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

AST · строки 11–12

```
12 Возвращает MakeShareable<>(new FElectraDecoderBitstreamProcessorH264(InDecoderParams, InInitialCodecFormat, InAdditionalFormatParams))
```

<a id="sym-439982"></a>

## FElectraDecoderBitstreamProcessorH264::~FElectraDecoderBitstreamProcessorH264

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H264.h, строка 14 · prototype

```
FElectraDecoderBitstreamProcessorH264::~FElectraDecoderBitstreamProcessorH264()
```

[Разбор связанной реализации](symbols-0440.md#sym-439492)

<a id="sym-439983"></a>

## FElectraDecoderBitstreamProcessorH264::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H264.h, строка 15 · prototype

```
bool FElectraDecoderBitstreamProcessorH264::WillModifyBitstreamInPlace()
```

[Разбор связанной реализации](symbols-0440.md#sym-439494)

<a id="sym-439984"></a>

## FElectraDecoderBitstreamProcessorH264::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H264.h, строка 16 · prototype

```
void FElectraDecoderBitstreamProcessorH264::Clear()
```

[Разбор связанной реализации](symbols-0440.md#sym-439495)

<a id="sym-439985"></a>

## FElectraDecoderBitstreamProcessorH264::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H264.h, строка 17 · prototype

```
EProcessResult FElectraDecoderBitstreamProcessorH264::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

[Разбор связанной реализации](symbols-0440.md#sym-439496)

<a id="sym-439986"></a>

## FElectraDecoderBitstreamProcessorH264::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H264.h, строка 18 · prototype

```
void FElectraDecoderBitstreamProcessorH264::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

[Разбор связанной реализации](symbols-0440.md#sym-439498)

<a id="sym-439987"></a>

## FElectraDecoderBitstreamProcessorH264::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H264.h, строка 19 · prototype

```
FString FElectraDecoderBitstreamProcessorH264::GetLastError()
```

[Разбор связанной реализации](symbols-0440.md#sym-439499)

<a id="sym-439988"></a>

## FElectraDecoderBitstreamProcessorH264::FElectraDecoderBitstreamProcessorH264

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H264.h, строка 22 · prototype

```
FElectraDecoderBitstreamProcessorH264::FElectraDecoderBitstreamProcessorH264(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

[Разбор связанной реализации](symbols-0440.md#sym-439493)

<a id="sym-439989"></a>

## FElectraDecoderBitstreamProcessorH265::Create

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H265.h, строка 11 · function

```
TSharedPtr<IElectraDecoderBitstreamProcessor,ESPMode::ThreadSafe> FElectraDecoderBitstreamProcessorH265::Create(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

AST · строки 11–12

```
12 Возвращает MakeShareable<>(new FElectraDecoderBitstreamProcessorH265(InDecoderParams, InInitialCodecFormat, InAdditionalFormatParams))
```

<a id="sym-439990"></a>

## FElectraDecoderBitstreamProcessorH265::~FElectraDecoderBitstreamProcessorH265

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H265.h, строка 14 · prototype

```
FElectraDecoderBitstreamProcessorH265::~FElectraDecoderBitstreamProcessorH265()
```

[Разбор связанной реализации](symbols-0440.md#sym-439506)

<a id="sym-439991"></a>

## FElectraDecoderBitstreamProcessorH265::WillModifyBitstreamInPlace

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H265.h, строка 15 · prototype

```
bool FElectraDecoderBitstreamProcessorH265::WillModifyBitstreamInPlace()
```

[Разбор связанной реализации](symbols-0440.md#sym-439508)

<a id="sym-439992"></a>

## FElectraDecoderBitstreamProcessorH265::Clear

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H265.h, строка 16 · prototype

```
void FElectraDecoderBitstreamProcessorH265::Clear()
```

[Разбор связанной реализации](symbols-0440.md#sym-439509)

<a id="sym-439993"></a>

## FElectraDecoderBitstreamProcessorH265::ProcessInputForDecoding

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H265.h, строка 17 · prototype

```
EProcessResult FElectraDecoderBitstreamProcessorH265::ProcessInputForDecoding(TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> & OutBSI,FElectraDecoderInputAccessUnit & InOutAccessUnit,const TMap<FString,FVariant> & InAccessUnitSidebandData)
```

[Разбор связанной реализации](symbols-0440.md#sym-439510)

<a id="sym-439994"></a>

## FElectraDecoderBitstreamProcessorH265::SetPropertiesOnOutput

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H265.h, строка 18 · prototype

```
void FElectraDecoderBitstreamProcessorH265::SetPropertiesOnOutput(TMap<FString,FVariant> & InOutProperties,TSharedPtr<IElectraDecoderBitstreamInfo,ESPMode::ThreadSafe> InBSI)
```

[Разбор связанной реализации](symbols-0440.md#sym-439513)

<a id="sym-439995"></a>

## FElectraDecoderBitstreamProcessorH265::GetLastError

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H265.h, строка 19 · prototype

```
FString FElectraDecoderBitstreamProcessorH265::GetLastError()
```

[Разбор связанной реализации](symbols-0440.md#sym-439514)

<a id="sym-439996"></a>

## FElectraDecoderBitstreamProcessorH265::FElectraDecoderBitstreamProcessorH265

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraBitstreamProcessor_H265.h, строка 22 · prototype

```
FElectraDecoderBitstreamProcessorH265::FElectraDecoderBitstreamProcessorH265(const TMap<FString,FVariant> & InDecoderParams,const Electra::FCodecTypeFormat & InInitialCodecFormat,const TMap<FString,FVariant> & InAdditionalFormatParams)
```

[Разбор связанной реализации](symbols-0440.md#sym-439507)

<a id="sym-439997"></a>

## ElectraDecodersUtil::MP4::GetTrackFormatInfo

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMP4.h, строка 14 · prototype

```
bool ElectraDecodersUtil::MP4::GetTrackFormatInfo(FString & OutMessage,Electra::FCodecTypeFormat & OutCodecInfo,Electra::FDRMTypeFormat & OutDRMInfo,Electra::FDecoderInformation & OutDecoderInfo,const TSharedPtr<MP4Boxes::FMP4BoxTRAK,ESPMode::ThreadSafe> & InTrack,uint32 InTrackID,bool bInCheckIfDecodable)
```

[Разбор связанной реализации](symbols-0440.md#sym-439516)

<a id="sym-439998"></a>

## ElectraDecodersUtil::MPEG::FESDescriptor::Parse

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 18 · prototype

```
bool ElectraDecodersUtil::MPEG::FESDescriptor::Parse(const TConstArrayView<uint8> & InESDS)
```

[Разбор связанной реализации](symbols-0440.md#sym-439520)

<a id="sym-439999"></a>

## ElectraDecodersUtil::MPEG::FESDescriptor::GetCodecSpecificData

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 20 · function

```
const TArray<uint8> & ElectraDecodersUtil::MPEG::FESDescriptor::GetCodecSpecificData() const
```

Границы Ctags · строки 20–21

```
21 Возвращает CSD
```

<a id="sym-440000"></a>

## ElectraDecodersUtil::MPEG::FESDescriptor::GetBufferSize

Plugins/Media/ElectraCodecs/Source/ElectraDecoders/Public/Utils/MPEG/ElectraUtilsMPEGAudio.h, строка 23 · function

```
uint32 ElectraDecodersUtil::MPEG::FESDescriptor::GetBufferSize() const
```

AST · строки 23–24

```
24 Возвращает BufferSize
```

