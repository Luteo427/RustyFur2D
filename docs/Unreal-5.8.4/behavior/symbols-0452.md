# Записи 451001–452000

[По модулям](README.md) · [Предыдущий том](symbols-0451.md) · [Следующий том](symbols-0453.md)

<a id="sym-451001"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_Common.h, строка 21 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DECLARE_LOG_CATEGORY_EXTERN(LogEncoderNVENC,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-451002"></a>

## AVEncoder::FNVENCCommon::Setup

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_Common.h, строка 38 · prototype

```
FNVENCCommon & AVEncoder::FNVENCCommon::Setup()
```

[Разбор связанной реализации](symbols-0451.md#sym-450998)

Комментарий исходника

```
attempt to load NVENC
```

<a id="sym-451003"></a>

## AVEncoder::FNVENCCommon::Shutdown

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_Common.h, строка 40 · prototype

```
void AVEncoder::FNVENCCommon::Shutdown()
```

[Разбор связанной реализации](symbols-0451.md#sym-450999)

Комментарий исходника

```
shutdown - release loaded dll
```

<a id="sym-451004"></a>

## AVEncoder::FNVENCCommon::GetIsAvailable

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_Common.h, строка 42 · function

```
bool AVEncoder::FNVENCCommon::GetIsAvailable() const
```

AST · строки 42–42

```
42 Возвращает bIsAvailable
```

<a id="sym-451005"></a>

## AVEncoder::FNVENCCommon::GetErrorString

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_Common.h, строка 44 · function

```
FString AVEncoder::FNVENCCommon::GetErrorString(void * Encoder,NVENCSTATUS ForStatus)
```

AST · строки 44–53

```
46 Объявляет — const char* LastError = nvEncGetLastErrorString(Encoder);
47 Если (LastError)
49   Возвращает FString::Format(TEXT("error {0} ('{1}')"), { ForStatus, UTF8_TO_TCHAR(LastError) })
52 Возвращает FString("Error getting error string! Is NVENC configured correctly?")
```

<a id="sym-451006"></a>

## AVEncoder::FNVENCCommon::FNVENCCommon

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_Common.h, строка 56 · prototype

```
AVEncoder::FNVENCCommon::FNVENCCommon()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451007"></a>

## AVEncoder::FNVENCCommon::SetupNVENCFunctions

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_Common.h, строка 58 · prototype

```
void AVEncoder::FNVENCCommon::SetupNVENCFunctions()
```

[Разбор связанной реализации](symbols-0451.md#sym-451000)

<a id="sym-451008"></a>

## __anon8294e9360111::ConvertRateControlModeNVENC

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 21 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS NV_ENC_PARAMS_RC_MODE __anon8294e9360111::ConvertRateControlModeNVENC(AVEncoder::FVideoEncoder::RateControlMode mode)
```

AST · строки 21–33

```
23 Выбор ветви — switch (mode)
25   Ветка AVEncoder::FVideoEncoder::RateControlMode::CONSTQP
26     Возвращает NV_ENC_PARAMS_RC_CONSTQP
27   Ветка AVEncoder::FVideoEncoder::RateControlMode::VBR
28     Возвращает NV_ENC_PARAMS_RC_VBR
29   Ветка default
30   Ветка AVEncoder::FVideoEncoder::RateControlMode::CBR
31     Возвращает NV_ENC_PARAMS_RC_CBR
```

<a id="sym-451009"></a>

## __anon8294e9360111::ConvertMultipassModeNVENC

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 35 · function

```
NV_ENC_MULTI_PASS __anon8294e9360111::ConvertMultipassModeNVENC(AVEncoder::FVideoEncoder::MultipassMode mode)
```

AST · строки 35–47

```
37 Выбор ветви — switch (mode)
39   Ветка AVEncoder::FVideoEncoder::MultipassMode::DISABLED
40     Возвращает NV_ENC_MULTI_PASS_DISABLED
41   Ветка AVEncoder::FVideoEncoder::MultipassMode::QUARTER
42     Возвращает NV_ENC_TWO_PASS_QUARTER_RESOLUTION
43   Ветка default
44   Ветка AVEncoder::FVideoEncoder::MultipassMode::FULL
45     Возвращает NV_ENC_TWO_PASS_FULL_RESOLUTION
```

<a id="sym-451010"></a>

## __anon8294e9360111::ConvertH264Profile

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 49 · function

```
GUID __anon8294e9360111::ConvertH264Profile(AVEncoder::FVideoEncoder::H264Profile profile)
```

AST · строки 49–71

```
51 Выбор ветви — switch (profile)
53   Ветка default
54   Ветка AVEncoder::FVideoEncoder::H264Profile::AUTO
55     Возвращает NV_ENC_CODEC_PROFILE_AUTOSELECT_GUID
56   Ветка AVEncoder::FVideoEncoder::H264Profile::BASELINE
57     Возвращает NV_ENC_H264_PROFILE_BASELINE_GUID
58   Ветка AVEncoder::FVideoEncoder::H264Profile::MAIN
59     Возвращает NV_ENC_H264_PROFILE_MAIN_GUID
60   Ветка AVEncoder::FVideoEncoder::H264Profile::HIGH
61     Возвращает NV_ENC_H264_PROFILE_HIGH_GUID
62   Ветка AVEncoder::FVideoEncoder::H264Profile::HIGH444
63     Возвращает NV_ENC_H264_PROFILE_HIGH_444_GUID
64   Ветка AVEncoder::FVideoEncoder::H264Profile::STEREO
65     Возвращает NV_ENC_H264_PROFILE_STEREO_GUID
66   Ветка AVEncoder::FVideoEncoder::H264Profile::PROGRESSIVE_HIGH
67     Возвращает NV_ENC_H264_PROFILE_PROGRESSIVE_HIGH_GUID
68   Ветка AVEncoder::FVideoEncoder::H264Profile::CONSTRAINED_HIGH
69     Возвращает NV_ENC_H264_PROFILE_CONSTRAINED_HIGH_GUID
```

<a id="sym-451011"></a>

## AVEncoder::NVENCCommandLineParseValue

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 110 · function

```
void AVEncoder::NVENCCommandLineParseValue(const TCHAR * Match,TAutoConsoleVariable<T> & CVar)
```

AST · строки 110–117

```
112 Объявляет — T Value;
113 Если (FParse::Value(FCommandLine::Get(), Match, Value))
115   Вызывает CVar->Set(Value, ECVF_SetByCommandline)
```

<a id="sym-451012"></a>

## AVEncoder::NVENCCommandLineParseOption

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 119 · function

```
void AVEncoder::NVENCCommandLineParseOption(const TCHAR * Match,TAutoConsoleVariable<bool> & CVar)
```

AST · строки 119–139

```
121 Объявляет — FString ValueMatch(Match);
122 Вызывает ValueMatch.Append(TEXT("="))
123 Объявляет — FString Value;
124 Если (FParse::Value(FCommandLine::Get(), *ValueMatch, Value))
126   Если (Value.Equals(FString(TEXT("true")), ESearchCase::IgnoreCase))
128     Вызывает CVar->Set(true, ECVF_SetByCommandline)
130   Иначе
130     Если (Value.Equals(FString(TEXT("false")), ESearchCase::IgnoreCase))
132       Вызывает CVar->Set(false, ECVF_SetByCommandline)
135 Иначе
135   Если (FParse::Param(FCommandLine::Get(), Match))
137     Вызывает CVar->Set(true, ECVF_SetByCommandline)
```

<a id="sym-451013"></a>

## AVEncoder::NVENCParseCommandLineFlags

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 141 · function

```
void AVEncoder::NVENCParseCommandLineFlags()
```

AST · строки 141–165

```
145 Вызывает AsyncTask(ENamedThreads::GameThread, []() { // Values NVENCCommandLineParseValue(TEXT("-NVENCIntraRefreshPeriodFrames="), CVarNVENCIntraRefreshPeriodFrames); NVENCCommandLineParseValue(TEXT("-NVENCIntraRefreshCountFrames="), CVarNVENCIntraRefreshCountFrames); NVENCCommandLineParseValue(TEXT("-NVENCKeyframeInterval="), CVarNVENCKeyframeInterval); // Options NVENCCommandLineParseOption(TEXT("-NVENCKeyFrameQPUseLastQP"), CVarNVENCKeyframeQPUseLastQP); NVENCCommandLineParseOption(TEXT("-NVENCEnableStats"), CVarNVENCEnableStats); // When NVENC stats CVar changes, change the output to screen flag. CVarNVENCEnableStats.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([](IConsoleVariable* ChangedCVar) { FNVENCStats::Get().SetOutputToScreen(CVarNVENCEnableStats.GetValueOnAnyThread()); })); if (CVarNVENCEnableStats.GetValueOnAnyThread()) { FNVENCStats::Get().SetOutputToScreen(true); } })
```

<a id="sym-451014"></a>

## AVEncoder::NVENCParseCommandLineFlags::__anon8294e9360202

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 145 · function

```
AVEncoder::NVENCParseCommandLineFlags::__anon8294e9360202()
```

Лямбда AST · строки 145–164

```
145 Захват лямбды — []
147 Вызывает NVENCCommandLineParseValue(TEXT("-NVENCIntraRefreshPeriodFrames="), CVarNVENCIntraRefreshPeriodFrames)
148 Вызывает NVENCCommandLineParseValue(TEXT("-NVENCIntraRefreshCountFrames="), CVarNVENCIntraRefreshCountFrames)
149 Вызывает NVENCCommandLineParseValue(TEXT("-NVENCKeyframeInterval="), CVarNVENCKeyframeInterval)
152 Вызывает NVENCCommandLineParseOption(TEXT("-NVENCKeyFrameQPUseLastQP"), CVarNVENCKeyframeQPUseLastQP)
153 Вызывает NVENCCommandLineParseOption(TEXT("-NVENCEnableStats"), CVarNVENCEnableStats)
156 Вызывает CVarNVENCEnableStats.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([](IConsoleVariable* ChangedCVar) { FNVENCStats::Get().SetOutputToScreen(CVarNVENCEnableStats.GetValueOnAnyThread()); }))
160 Если (CVarNVENCEnableStats.GetValueOnAnyThread())
162   Вызывает FNVENCStats::Get().SetOutputToScreen(true)
```

<a id="sym-451015"></a>

## AVEncoder::NVENCParseCommandLineFlags::__anon8294e9360202::__anon8294e9360302

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 156 · function

```
AVEncoder::NVENCParseCommandLineFlags::__anon8294e9360202::__anon8294e9360302(IConsoleVariable* ChangedCVar)
```

Лямбда AST · строки 156–158

```
156 Захват лямбды — []
157 Вызывает FNVENCStats::Get().SetOutputToScreen(CVarNVENCEnableStats.GetValueOnAnyThread())
```

<a id="sym-451016"></a>

## AVEncoder::GetEncoderInfo

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 168 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::GetEncoderInfo(FNVENCCommon & NVENC,FVideoEncoderInfo & EncoderInfo)
```

[Разбор связанной реализации](symbols-0452.md#sym-451060)

<a id="sym-451017"></a>

## AVEncoder::GetEncoderCapability

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 170 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int AVEncoder::GetEncoderCapability(FNVENCCommon & NVENC,void * InEncoder,NV_ENC_CAPS InCapsToQuery)
```

[Разбор связанной реализации](symbols-0452.md#sym-451057)

<a id="sym-451018"></a>

## AVEncoder::FVideoEncoderNVENC_H264::GetIsAvailable

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 173 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderNVENC_H264::GetIsAvailable(const FVideoEncoderInput & InVideoFrameFactory,FVideoEncoderInfo & OutEncoderInfo)
```

AST с фрагментами · строки 173–186

```
176 Объявляет — FNVENCCommon& NVENC = FNVENCCommon::Setup();
177 Объявляет — bool bIsAvailable = NVENC.GetIsAvailable();
178 Если (bIsAvailable)
180   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OutEncoderInfo.CodecType = ECodecType::H264;
182   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
185 Возвращает bIsAvailable
```

<a id="sym-451019"></a>

## AVEncoder::FVideoEncoderNVENC_H264::Register

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 189 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderNVENC_H264::Register(FVideoEncoderFactory & InFactory)
```

AST с фрагментами · строки 189–206

```
192 Объявляет — FNVENCCommon& NVENC = FNVENCCommon::Setup();
193 Если (NVENC.GetIsAvailable() && IsRHIDeviceNVIDIA())
195   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoEncoderInfo EncoderInfo;
197   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-451020"></a>

## AVEncoder::FVideoEncoderNVENC_H264::Register::__anon8294e9360402

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 201 · function

```
AVEncoder::FVideoEncoderNVENC_H264::Register::__anon8294e9360402()
```

Лямбда AST · строки 201–201

```
201 Захват лямбды — []
201 Возвращает TUniquePtr<FVideoEncoder>(new FVideoEncoderNVENC_H264())
```

<a id="sym-451021"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FVideoEncoderNVENC_H264

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 209 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderNVENC_H264::FVideoEncoderNVENC_H264()
```

AST · строки 209–214

```
210 Инициализирует — : NVENC(FNVENCCommon::Setup())
213 Вызывает NVENCParseCommandLineFlags()
```

<a id="sym-451022"></a>

## AVEncoder::FVideoEncoderNVENC_H264::~FVideoEncoderNVENC_H264

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 218 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderNVENC_H264::~FVideoEncoderNVENC_H264()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 218–218

```
218 Вызывает Shutdown()
```

<a id="sym-451023"></a>

## AVEncoder::FVideoEncoderNVENC_H264::Setup

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 222 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderNVENC_H264::Setup(TSharedRef<FVideoEncoderInput> InputFrameFactory,const FLayerConfig & InitConfig)
```

AST с фрагментами · строки 222–266

```
225 Если (!NVENC.GetIsAvailable())
227   Вызывает UE_LOGF(LogEncoderNVENC, Error, "NVENC not avaliable")
228   Возвращает false
231 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FrameFormat = InputFrameFactory->GetFrameFormat();
233 Выбор ветви — switch (FrameFormat)
235   Ветка препроцессора — #if PLATFORM_WINDOWS
236     Ветка AVEncoder::EVideoFrameFormat::D3D11_R8G8B8A8_UNORM
237     Ветка AVEncoder::EVideoFrameFormat::D3D12_R8G8B8A8_UNORM
238       Записывает в EncoderDevice значение InputFrameFactory->GetD3D11EncoderDevice()
239       Выходит из ближайшего цикла или switch — break;
241   Ветка AVEncoder::EVideoFrameFormat::CUDA_R8G8B8A8_UNORM
242     Записывает в EncoderDevice значение InputFrameFactory->GetCUDAEncoderContext()
243     Выходит из ближайшего цикла или switch — break;
244   Ветка AVEncoder::EVideoFrameFormat::Undefined
245   Ветка default
246     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Frame format %ls is not supported by NVENC_Encoder on this platform.", *ToString(FrameFormat))
247     Возвращает false
249 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!EncoderDevice)
253 Вызывает UE_LOGF(LogEncoderNVENC, Error, "NVENC needs encoder device.")
254 Возвращает false
257 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FLayerConfig mutableConfig = InitConfig;
259 Если (mutableConfig.MaxFramerate == 0)
261   Записывает в mutableConfig.MaxFramerate значение 60
264 Возвращает AddLayer(mutableConfig)
265 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-451024"></a>

## AVEncoder::FVideoEncoderNVENC_H264::CreateLayer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 269 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoEncoder::FLayer * AVEncoder::FVideoEncoderNVENC_H264::CreateLayer(uint32 layerIdx,FLayerConfig const & config)
```

AST · строки 269–279

```
272 Объявляет — auto const layer = new FNVENCLayer(layerIdx, config, *this);
273 Если (!layer->Setup())
275   Операция — delete layer
276   Возвращает nullptr
278 Возвращает layer
```

<a id="sym-451025"></a>

## AVEncoder::FVideoEncoderNVENC_H264::DestroyLayer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 282 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderNVENC_H264::DestroyLayer(FLayer * layer)
```

AST · строки 282–282

```
282 Операция — delete layer
```

<a id="sym-451026"></a>

## AVEncoder::FVideoEncoderNVENC_H264::Encode

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 286 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderNVENC_H264::Encode(const TSharedPtr<FVideoEncoderInputFrame> InFrame,const FEncodeOptions & EncodeOptions)
```

AST с фрагментами · строки 286–296

```
289 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-451027"></a>

## AVEncoder::FVideoEncoderNVENC_H264::Flush

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 298 · function

```
void AVEncoder::FVideoEncoderNVENC_H264::Flush()
```

AST с фрагментами · строки 298–307

```
300 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-451028"></a>

## AVEncoder::FVideoEncoderNVENC_H264::Shutdown

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 309 · function

```
void AVEncoder::FVideoEncoderNVENC_H264::Shutdown()
```

AST с фрагментами · строки 309–322

```
311 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
319 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Layers.Reset();
321 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-451029"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::FNVENCLayer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 327 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::FNVENCLayer(uint32 layerIdx,FLayerConfig const & config,FVideoEncoderNVENC_H264 & encoder)
```

Границы Ctags · строки 327–334

```
333 Пустое тело функции.
```

<a id="sym-451030"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::~FNVENCLayer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 338 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::~FNVENCLayer()
```

Границы Ctags · строки 338–338

```
338 Пустое тело функции.
```

<a id="sym-451031"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Setup

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 341 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Setup()
```

Границы Ctags · строки 341–359

```
343 Если (CreateSession() && CreateInitialConfig())
346   Объявляет — NVENCSTATUS Result = NVENC.nvEncInitializeEncoder(NVEncoder, &EncoderInitParams);
347   Если (Result != NV_ENC_SUCCESS)
349     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Unable to initialize NvEnc encoder (%ls).", *NVENC.GetErrorString(NVEncoder, Result))
350     Возвращает false
352   Иначе
354     Возвращает true
358 Возвращает false
```

<a id="sym-451032"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateSession

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 361 · function

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateSession()
```

Границы Ctags с фрагментами · строки 361–396

```
363 Если (!NVEncoder)
366   Вызывает NVENCStruct(NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS, OpenEncodeSessionExParams)
367   Записывает в OpenEncodeSessionExParams.apiVersion значение NVENCAPI_VERSION
368   Записывает в OpenEncodeSessionExParams.device значение Encoder.EncoderDevice
370   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS switch (Encoder.FrameFormat)
373   Ветка EVideoFrameFormat::D3D11_R8G8B8A8_UNORM
374   Ветка EVideoFrameFormat::D3D12_R8G8B8A8_UNORM
375     Записывает в OpenEncodeSessionExParams.deviceType значение NV_ENC_DEVICE_TYPE_DIRECTX
376     Выходит из ближайшего цикла или switch — break;
377   Ветка EVideoFrameFormat::CUDA_R8G8B8A8_UNORM
378     Записывает в OpenEncodeSessionExParams.deviceType значение NV_ENC_DEVICE_TYPE_CUDA
379     Выходит из ближайшего цикла или switch — break;
380   Ветка default
381     Вызывает UE_LOGF(LogEncoderNVENC, Error, "FrameFormat %ls unavailable.", *ToString(Encoder.FrameFormat))
382     Возвращает false
384   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS auto const result = NVENC.nvEncOpenEncodeSessionEx(&OpenEncodeSessionExParams, &NVEncoder);
387   Если (result != NV_ENC_SUCCESS)
389     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Unable to open NvEnc encoding session (%ls).", *NVENC.GetErrorString(NVEncoder, result))
390     Записывает в NVEncoder значение nullptr
391     Возвращает false
395 Возвращает true
```

<a id="sym-451033"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateInitialConfig

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 398 · function

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateInitialConfig()
```

Границы Ctags с фрагментами · строки 398–496

```
401 Вызывает FMemory::Memzero(EncoderInitParams)
403 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CurrentConfig.MaxFramerate = 60;
405 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS EncoderInitParams.version = NV_ENC_INITIALIZE_PARAMS_VER;
408 Записывает в EncoderInitParams.encodeGUID значение NV_ENC_CODEC_H264_GUID
409 Записывает в EncoderInitParams.presetGUID значение NV_ENC_PRESET_P4_GUID
410 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EncoderInitParams.frameRateNum = CurrentConfig.MaxFramerate;
412 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS EncoderInitParams.frameRateDen = 1;
414 Записывает в EncoderInitParams.enablePTD значение 1
415 Записывает в EncoderInitParams.reportSliceOffsets значение 0
416 Записывает в EncoderInitParams.enableSubFrameWrite значение 0
417 Записывает в EncoderInitParams.maxEncodeWidth значение 4096
418 Записывает в EncoderInitParams.maxEncodeHeight значение 4096
419 Записывает в EncoderInitParams.tuningInfo значение NV_ENC_TUNING_INFO_ULTRA_LOW_LATENCY
422 Вызывает NVENCStruct(NV_ENC_PRESET_CONFIG, PresetConfig)
423 Записывает в PresetConfig.presetCfg.version значение NV_ENC_CONFIG_VER
424 Объявляет — auto const result = NVENC.nvEncGetEncodePresetConfigEx(NVEncoder, EncoderInitParams.encodeGUID, EncoderInitParams.presetGUID, EncoderInitParams.tuningInfo, &PresetConfig);
425 Если (result != NV_ENC_SUCCESS)
427   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Unable to get NvEnc preset config (%ls).", *NVENC.GetErrorString(NVEncoder, result))
428   Возвращает false
432 Вызывает FMemory::Memcpy(&EncoderConfig, &PresetConfig.presetCfg, sizeof(NV_ENC_CONFIG))
433 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EncoderConfig.profileGUID = ConvertH264Profile(CurrentConfig.H264Profile);
435 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS EncoderConfig.rcParams.version = NV_ENC_RC_PARAMS_VER;
438 Записывает в EncoderInitParams.encodeConfig значение &EncoderConfig
447 Объявляет — int32 IntraRefreshPeriodFrames = CVarNVENCIntraRefreshPeriodFrames.GetValueOnAnyThread();
448 Объявляет — int32 IntraRefreshCountFrames = CVarNVENCIntraRefreshCountFrames.GetValueOnAnyThread();
449 Объявляет — bool bIntraRefreshSupported = GetEncoderCapability(NVENC, NVEncoder, NV_ENC_CAPS_SUPPORT_INTRA_REFRESH) > 0;
450 Объявляет — bool bIntraRefreshEnabled = IntraRefreshPeriodFrames > 0;
452 Если (bIntraRefreshEnabled && bIntraRefreshSupported)
454   Записывает в EncoderConfig.encodeCodecConfig.h264Config.enableIntraRefresh значение 1
455   Записывает в EncoderConfig.encodeCodecConfig.h264Config.intraRefreshPeriod значение IntraRefreshPeriodFrames
456   Записывает в EncoderConfig.encodeCodecConfig.h264Config.intraRefreshCnt значение IntraRefreshCountFrames
458   Вызывает UE_LOGF(LogEncoderNVENC, Log, "NVENC intra refresh enabled.")
459   Вызывает UE_LOGF(LogEncoderNVENC, Log, "NVENC intra refresh period set to = %d", IntraRefreshPeriodFrames)
460   Вызывает UE_LOGF(LogEncoderNVENC, Log, "NVENC intra refresh count = %d", IntraRefreshCountFrames)
462 Иначе
462   Если (bIntraRefreshEnabled && !bIntraRefreshSupported)
464     Вызывает UE_LOGF(LogEncoderNVENC, Error, "NVENC intra refresh capability is not supported on this device, cannot use this feature")
470 Объявляет — int32 IdrPeriod = CVarNVENCKeyframeInterval.GetValueOnAnyThread();
471 Если (IdrPeriod > 0)
473   Записывает в EncoderConfig.encodeCodecConfig.h264Config.idrPeriod значение IdrPeriod
479 Записывает в EncoderConfig.encodeCodecConfig.h264Config.repeatSPSPPS значение 1
485 Записывает в EncoderConfig.encodeCodecConfig.h264Config.sliceMode значение 0
486 Записывает в EncoderConfig.encodeCodecConfig.h264Config.sliceModeData значение 0
491 Записывает в EncoderConfig.encodeCodecConfig.h264Config.outputFramePackingSEI значение 1
492 Записывает в EncoderConfig.encodeCodecConfig.h264Config.outputRecoveryPointSEI значение 1
494 Вызывает UpdateConfig()
495 Возвращает true
```

<a id="sym-451034"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::MaybeReconfigure

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 498 · function

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::MaybeReconfigure()
```

Границы Ctags с фрагментами · строки 498–541

```
500 Объявляет — uint64 PreReconfigureCycles = FPlatformTime::Cycles64();
502 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FScopeLock lock(&ConfigMutex);
504 Если (NeedsReconfigure)
506   Вызывает UpdateConfig()
508   Если (EncoderInitParams.frameRateNum != CurrentConfig.MaxFramerate)
510     Записывает в EncoderInitParams.frameRateNum значение CurrentConfig.MaxFramerate
513   Если (CurrentConfig.Width != InputOutputBuffer->Width)
515     Записывает в EncoderInitParams.encodeWidth значение CurrentConfig.Width = InputOutputBuffer->Width
517   Если (CurrentConfig.Height != InputOutputBuffer->Height)
519     Записывает в EncoderInitParams.encodeHeight значение CurrentConfig.Height = InputOutputBuffer->Height
522   Вызывает NVENCStruct(NV_ENC_RECONFIGURE_PARAMS, ReconfigureParams)
523   Вызывает FMemory::Memcpy(&ReconfigureParams.reInitEncodeParams, &EncoderInitParams, sizeof(EncoderInitParams))
525   Объявляет — auto const result = NVENC.nvEncReconfigureEncoder(NVEncoder, &ReconfigureParams);
526   Если (result != NV_ENC_SUCCESS)
527     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to update NVENC encoder configuration (%ls)", *NVENC.GetErrorString(NVEncoder, result))
529   Записывает в NeedsReconfigure значение false
531   Объявляет — uint64 PostReconfigureCycles = FPlatformTime::Cycles64();
533   Если (CVarNVENCEnableStats.GetValueOnAnyThread())
536     Объявляет — double ReconfigureDeltaMs = FPlatformTime::ToMilliseconds64(PostReconfigureCycles - PreReconfigureCycles);
537     Вызывает FNVENCStats::Get().SetReconfigureLatency(ReconfigureDeltaMs)
540 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-451035"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UpdateLastEncodedQP

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 543 · function

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UpdateLastEncodedQP(uint32 InLastEncodedQP)
```

Границы Ctags с фрагментами · строки 543–555

```
545 Если (InLastEncodedQP == LastEncodedQP)
548   Завершает вызов без значения
551 Записывает в LastEncodedQP значение InLastEncodedQP
552 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NeedsReconfigure = true;
554 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-451036"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UpdateConfig

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 558 · function

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UpdateConfig()
```

Границы Ctags с фрагментами · строки 558–599

```
560 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EncoderInitParams.encodeWidth = EncoderInitParams.darWidth = CurrentConfig.Width;
562 Записывает в EncoderInitParams.encodeHeight значение EncoderInitParams.darHeight = CurrentConfig.Height
564 Объявляет — uint32_t const MinQP = static_cast<uint32_t>(CurrentConfig.QPMin);
565 Объявляет — uint32_t const MaxQP = static_cast<uint32_t>(CurrentConfig.QPMax);
567 Объявляет — NV_ENC_RC_PARAMS& RateControlParams = EncoderInitParams.encodeConfig->rcParams;
568 Записывает в RateControlParams.rateControlMode значение ConvertRateControlModeNVENC(CurrentConfig.RateControlMode)
569 Записывает в RateControlParams.averageBitRate значение CurrentConfig.TargetBitrate > -1 ? CurrentConfig.TargetBitrate : DEFAULT_BITRATE
570 Записывает в RateControlParams.maxBitRate значение CurrentConfig.MaxBitrate > -1 ? CurrentConfig.MaxBitrate : DEFAULT_BITRATE
571 Записывает в RateControlParams.multiPass значение ConvertMultipassModeNVENC(CurrentConfig.MultipassMode)
572 Записывает в RateControlParams.minQP значение { MinQP, MinQP, MinQP }
573 Записывает в RateControlParams.maxQP значение { MaxQP, MaxQP, MaxQP }
574 Записывает в RateControlParams.enableMinQP значение CurrentConfig.QPMin > -1
575 Записывает в RateControlParams.enableMaxQP значение CurrentConfig.QPMax > -1
576 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // If we have QP ranges turned on use the last encoded QP to guide the max QP for an i-frame, so the i-frame doesn't look too blocky // Note: this does nothing if we have i-frames turned off. if (RateControlParams.enableMaxQP && LastEncodedQP > 0 && CVarNVENCKeyframeQPUseLastQP.GetValueOnAnyThread())
582 Записывает в RateControlParams.maxQP.qpIntra значение LastEncodedQP
585 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EncoderInitParams.encodeConfig->profileGUID = ConvertH264Profile(CurrentConfig.H264Profile);
587 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS NV_ENC_CONFIG_H264
589 Записывает в & H264Config значение EncoderInitParams.encodeConfig->encodeCodecConfig.h264Config
590 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS H264Config.enableFillerDataInsertion = CurrentConfig.FillData ? 1 : 0;
593 Если (CurrentConfig.RateControlMode == AVEncoder::FVideoEncoder::RateControlMode::CBR && CurrentConfig.FillData)
594   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { // `outputPictureTimingSEI` is used in CBR mode to fill video frame with data to match the requested bitrate. H264Config.outputPictureTimingSEI = 1; }
```

<a id="sym-451037"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::EncodeBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 601 · function

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::EncodeBuffer(FInputOutput * Buffer)
```

Границы Ctags · строки 601–683

```
603 Вызывает checkf(Buffer, TEXT("Cannot encode null buffer."))
604 Если (Buffer == nullptr)
606   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Cannot proceed with encoding in NVENC - buffer was nullptr.")
607   Завершает вызов без значения
610 Если (Buffer && Buffer->PicParams.encodePicFlags == NV_ENC_PIC_FLAG_EOS)
612   Объявляет — NVENCSTATUS Result = NVENC.nvEncEncodePicture(NVEncoder, &(Buffer->PicParams));
613   Вызывает DestroyBuffer(Buffer)
614   Завершает вызов без значения
617 Объявляет — uint64 StartQueueEncodeCycles = FPlatformTime::Cycles64();
619 Если (Buffer && !RegisterInputTexture(Buffer))
621   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Unable to register texture in NVENC")
622   Вызывает DestroyBuffer(Buffer)
623   Завершает вызов без значения
626 Записывает в Buffer->SubmitTimeCycles значение StartQueueEncodeCycles
627 Записывает в Buffer->PicParams.version значение NV_ENC_PIC_PARAMS_VER
628 Записывает в Buffer->PicParams.inputWidth значение Buffer->Width
629 Записывает в Buffer->PicParams.inputHeight значение Buffer->Height
630 Записывает в Buffer->PicParams.inputPitch значение Buffer->Pitch ? Buffer->Pitch : Buffer->Width
631 Записывает в Buffer->PicParams.inputBuffer значение Buffer->MappedInput
632 Записывает в Buffer->PicParams.bufferFmt значение Buffer->BufferFormat
633 Записывает в Buffer->PicParams.outputBitstream значение Buffer->OutputBitstream
634 Записывает в Buffer->PicParams.pictureStruct значение NV_ENC_PIC_STRUCT_FRAME
636 Вызывает MaybeReconfigure()
639 Если (Buffer->SourceFrame && (Buffer->Width != EncoderInitParams.encodeWidth || Buffer->Height != EncoderInitParams.encodeHeight))
641   Вызывает DestroyBuffer(Buffer)
642   Завершает вызов без значения
646 Объявляет — uint64 PrenvEncEncodePictureCycles = FPlatformTime::Cycles64();
647 Объявляет — NVENCSTATUS Result = NVENC.nvEncEncodePicture(NVEncoder, &(Buffer->PicParams));
649 Объявляет — uint64 PostnvEncEncodePictureCycles = FPlatformTime::Cycles64();
650 Если (CVarNVENCEnableStats.GetValueOnAnyThread())
653   Объявляет — double ProcessFramesFuncDeltaMs = FPlatformTime::ToMilliseconds64(PostnvEncEncodePictureCycles - PrenvEncEncodePictureCycles);
654   Вызывает FNVENCStats::Get().SetnvEncEncodePictureLatency(ProcessFramesFuncDeltaMs)
658 Если (Result == NV_ENC_SUCCESS)
660   Вызывает ProcessEncodedBuffer(Buffer)
662   Вызывает UnregisterInputTexture(Buffer)
664   Если (CVarNVENCEnableStats.GetValueOnAnyThread())
666     Объявляет — uint64 EndQueueEncodeCycles = FPlatformTime::Cycles64();
667     Объявляет — double QueueEncodeMs = FPlatformTime::ToMilliseconds64(EndQueueEncodeCycles - StartQueueEncodeCycles);
668     Вызывает FNVENCStats::Get().SetQueueEncodeLatency(QueueEncodeMs)
671   Завершает вызов без значения
673 Иначе
676   Вызывает UE_LOGF(LogEncoderNVENC, Error, "nvEncEncodePicture returned %ls", *NVENC.GetErrorString(NVEncoder, Result))
678   Если (Buffer)
680     Вызывает DestroyBuffer(Buffer)
```

<a id="sym-451038"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Encode

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 686 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Encode(const TSharedPtr<FVideoEncoderInputFrame> InFrame,const FEncodeOptions & EncodeOptions)
```

Границы Ctags с фрагментами · строки 686–731

```
690 Цикл с условием — while (bIsProcessingFrame)
693   Завершает вызов без значения
696 Вызывает checkf(!bIsProcessingFrame, TEXT("NVENC encoder should only ever be called one thread at a time."))
698 Записывает в bIsProcessingFrame значение true
700 Объявляет — FInputOutput* Buffer = GetOrCreateBuffer(StaticCastSharedPtr<FVideoEncoderInputFrameImpl>(InFrame));
702 Если (!Buffer)
704   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Cannot encode null buffer.")
705   Завершает вызов без значения
709 Записывает в Buffer->PicParams значение {}
710 Записывает в Buffer->PicParams.encodePicFlags значение 0
712 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
723 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Buffer->PicParams.frameIdx = InFrame->GetFrameID();
725 Записывает в Buffer->PicParams.inputTimeStamp значение Buffer->TimeStamp = InFrame->GetTimestampUs()
726 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS EncodeBuffer(Buffer);
730 Записывает в bIsProcessingFrame значение false
```

<a id="sym-451039"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Flush

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 733 · function

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Flush()
```

Передаёт управление DestroyBuffer с аргументами InputOutputBuffer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 733–736

```
735 Вызывает DestroyBuffer(InputOutputBuffer)
```

<a id="sym-451040"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Shutdown

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 738 · function

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Shutdown()
```

Границы Ctags · строки 738–773

```
740 Вызывает Flush()
744 Объявляет — FInputOutput* EmptyBuffer = CreateBuffer();
746 Если (!EmptyBuffer)
748   Завершает вызов без значения
751 Записывает в EmptyBuffer->PicParams значение {}
752 Записывает в EmptyBuffer->PicParams.version значение NV_ENC_PIC_PARAMS_VER
753 Записывает в EmptyBuffer->PicParams.encodePicFlags значение NV_ENC_PIC_FLAG_EOS
755 Вызывает EncodeBuffer(EmptyBuffer)
758 Если (NVEncoder)
760   Вызывает UE_LOGF(LogEncoderNVENC, Log, "Attempting to destroy NVENC encoder.")
762   Объявляет — auto const result = NVENC.nvEncDestroyEncoder(NVEncoder);
763   Если (result != NV_ENC_SUCCESS)
765     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to destroy NVENC encoder (%ls).", *NVENC.GetErrorString(NVEncoder, result))
767   Иначе
769     Вызывает UE_LOGF(LogEncoderNVENC, Log, "Successfully destroyed NVENC encoder.")
771   Записывает в NVEncoder значение nullptr
```

<a id="sym-451041"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::ProcessEncodedBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 775 · function

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::ProcessEncodedBuffer(FInputOutput * Buffer)
```

Границы Ctags с фрагментами · строки 775–849

```
777 Объявляет — uint64 StartProcessFramesFuncCycles;
778 Объявляет — uint64 FinishedEncodingCycles;
780 Записывает в StartProcessFramesFuncCycles значение FPlatformTime::Cycles64()
783 Если (LockOutputBuffer(Buffer))
785   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
807   Записывает в FinishedEncodingCycles значение FPlatformTime::Cycles64()
808   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Packet.VideoQP = Buffer->FrameAvgQP;
810   Записывает в Packet.Timings.StartTs значение FTimespan::FromMilliseconds(FPlatformTime::ToMilliseconds64(Buffer->SubmitTimeCycles))
811   Записывает в Packet.Timings.FinishTs значение FTimespan::FromMilliseconds(FPlatformTime::ToMilliseconds64(FinishedEncodingCycles))
812   Записывает в Packet.Framerate значение EncoderInitParams.frameRateNum
813   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Stats if (CVarNVENCEnableStats.GetValueOnAnyThread())
819   Объявляет — double ProcessFramesFuncDeltaMs = FPlatformTime::ToMilliseconds64(FinishedEncodingCycles - StartProcessFramesFuncCycles);
820   Вызывает FNVENCStats::Get().SetProcessFramesFuncLatency(ProcessFramesFuncDeltaMs)
823   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS double TotalEncoderLatencyMs = Packet.Timings.FinishTs.GetTotalMilliseconds() - Packet.Timings.StartTs.GetTotalMilliseconds();
825   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FNVENCStats::Get().SetTotalEncoderLatency(TotalEncoderLatencyMs);
830   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Encoder.OnEncodedPacket)
833   Вызывает Encoder.OnEncodedPacket(LayerIndex, Buffer->SourceFrame, Packet)
835   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
838 Если (!UnlockOutputBuffer(Buffer))
840   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to unlock output buffer.")
841   Вызывает DestroyBuffer(Buffer)
```

<a id="sym-451042"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::GetCapability

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 851 · function

```
int AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::GetCapability(NV_ENC_CAPS CapsToQuery) const
```

Границы Ctags · строки 851–863

```
853 Объявляет — int CapsValue = 0;
854 Вызывает NVENCStruct(NV_ENC_CAPS_PARAM, CapsParam)
855 Записывает в CapsParam.capsToQuery значение CapsToQuery
856 Объявляет — auto const result = NVENC.nvEncGetEncodeCaps(NVEncoder, CodecGUID, &CapsParam, &CapsValue);
857 Если (result != NV_ENC_SUCCESS)
859   Вызывает UE_LOGF(LogEncoderNVENC, Warning, "Failed to query for NVENC capability %d (%ls).", CapsToQuery, *NVENC.GetErrorString(NVEncoder, result))
860   Возвращает 0
862 Возвращает CapsValue
```

<a id="sym-451043"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::GetOrCreateBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 865 · function

```
FVideoEncoderNVENC_H264::FNVENCLayer::FInputOutput * AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::GetOrCreateBuffer(const TSharedPtr<FVideoEncoderInputFrameImpl> InFrame)
```

Границы Ctags с фрагментами · строки 865–894

```
868 Если (InputOutputBuffer == nullptr)
870   Записывает в InputOutputBuffer значение CreateBuffer()
872 Иначе
875   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
888 Записывает в InputOutputBuffer->SourceFrame значение InFrame
889 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InputOutputBuffer->Width = InFrame->GetWidth();
891 Записывает в InputOutputBuffer->Height значение InFrame->GetHeight()
892 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return InputOutputBuffer;
```

<a id="sym-451044"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 896 · function

```
FVideoEncoderNVENC_H264::FNVENCLayer::FInputOutput * AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateBuffer()
```

Границы Ctags · строки 896–915

```
898 Объявляет — FInputOutput* Buffer = new FInputOutput();
901 Вызывает NVENCStruct(NV_ENC_CREATE_BITSTREAM_BUFFER, CreateParam)
903 Объявляет — auto const result = NVENC.nvEncCreateBitstreamBuffer(NVEncoder, &CreateParam);
904 Если (result != NV_ENC_SUCCESS)
906   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to create NVENC output buffer (%ls).", *NVENC.GetErrorString(NVEncoder, result))
907   Вызывает DestroyBuffer(Buffer)
908   Возвращает nullptr
912 Записывает в Buffer->OutputBitstream значение CreateParam.bitstreamBuffer
914 Возвращает Buffer
```

<a id="sym-451045"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::DestroyBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 917 · function

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::DestroyBuffer(FInputOutput * InBuffer)
```

Границы Ctags · строки 917–951

```
919 Вызывает checkf(InBuffer, TEXT("Cannot destroy buffer in NVENC - buffer was nullptr."))
920 Если (!InBuffer)
922   Завершает вызов без значения
926 Если (InBuffer->SourceFrame)
928   Вызывает InBuffer->SourceFrame->Release()
932 Вызывает UnregisterInputTexture(InBuffer)
935 Вызывает UnlockOutputBuffer(InBuffer)
936 Если (InBuffer->OutputBitstream)
938   Объявляет — auto const result = NVENC.nvEncDestroyBitstreamBuffer(NVEncoder, InBuffer->OutputBitstream);
939   Если (result != NV_ENC_SUCCESS)
941     Вызывает UE_LOGF(LogEncoderNVENC, Warning, "Failed to destroy NVENC output buffer (%ls).", *NVENC.GetErrorString(NVEncoder, result))
943   Записывает в InBuffer->OutputBitstream значение nullptr
947 Записывает в InBuffer->InputTexture значение nullptr
949 Операция — delete InBuffer
950 Записывает в InBuffer значение nullptr
```

<a id="sym-451046"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateResourceDIRECTX

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 953 · function

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateResourceDIRECTX(FInputOutput * InBuffer,NV_ENC_REGISTER_RESOURCE & RegisterParam,FIntPoint TextureSize)
```

Границы Ctags · строки 953–992

```
955 Вызывает checkf(InBuffer, TEXT("Cannot create DirectX resource in NVENC - buffer was nullptr."))
956 Если (!InBuffer)
958   Завершает вызов без значения
961 Ветка препроцессора — #if PLATFORM_WINDOWS
962   Объявляет — D3D11_TEXTURE2D_DESC Desc;
963   Вызывает static_cast<ID3D11Texture2D*>(InBuffer->InputTexture)->GetDesc(&Desc)
965   Выбор ветви — switch (Desc.Format)
967     Ветка DXGI_FORMAT_NV12
968       Записывает в InBuffer->BufferFormat значение NV_ENC_BUFFER_FORMAT_NV12
969       Выходит из ближайшего цикла или switch — break;
970     Ветка DXGI_FORMAT_R8G8B8A8_UNORM
971       Записывает в InBuffer->BufferFormat значение NV_ENC_BUFFER_FORMAT_ABGR
972       Выходит из ближайшего цикла или switch — break;
973     Ветка DXGI_FORMAT_B8G8R8A8_UNORM
974       Записывает в InBuffer->BufferFormat значение NV_ENC_BUFFER_FORMAT_ARGB
975       Выходит из ближайшего цикла или switch — break;
976     Ветка default
977       Вызывает UE_LOGF(LogEncoderNVENC, Error, "Invalid input texture format for NVENC (%d)", Desc.Format)
978       Завершает вызов без значения
981   Записывает в InBuffer->Width значение TextureSize.X
982   Записывает в InBuffer->Height значение TextureSize.Y
983   Записывает в InBuffer->Pitch значение 0
985   Записывает в RegisterParam.resourceType значение NV_ENC_INPUT_RESOURCE_TYPE_DIRECTX
986   Записывает в RegisterParam.width значение Desc.Width
987   Записывает в RegisterParam.height значение Desc.Height
988   Записывает в RegisterParam.pitch значение InBuffer->Pitch
989   Записывает в RegisterParam.bufferFormat значение InBuffer->BufferFormat
990   Записывает в RegisterParam.bufferUsage значение NV_ENC_INPUT_IMAGE
```

<a id="sym-451047"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateResourceCUDAARRAY

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 994 · function

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateResourceCUDAARRAY(FInputOutput * InBuffer,NV_ENC_REGISTER_RESOURCE & RegisterParam,FIntPoint TextureSize)
```

Границы Ctags с фрагментами · строки 994–1027

```
996 Вызывает checkf(InBuffer, TEXT("Cannot create CUDA array in NVENC - buffer was nullptr."))
997 Если (!InBuffer)
999   Завершает вызов без значения
1002 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS switch (InBuffer->SourceFrame->GetCUDA().UnderlyingRHI)
1005 Ветка FVideoEncoderInputFrame::EUnderlyingRHI::Vulkan
1006   Записывает в InBuffer->Pitch значение TextureSize.X * GPixelFormats[EPixelFormat::PF_A8R8G8B8].BlockBytes
1007   Выходит из ближайшего цикла или switch — break;
1008 Ветка FVideoEncoderInputFrame::EUnderlyingRHI::D3D11
1009 Ветка FVideoEncoderInputFrame::EUnderlyingRHI::D3D12
1010   Записывает в InBuffer->Pitch значение 0
1011   Выходит из ближайшего цикла или switch — break;
1012 Ветка default
1013   Выходит из ближайшего цикла или switch — break;
1015 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InBuffer->Width = TextureSize.X;
1018 Записывает в InBuffer->Height значение TextureSize.Y
1019 Записывает в InBuffer->BufferFormat значение NV_ENC_BUFFER_FORMAT_ARGB
1021 Записывает в RegisterParam.resourceType значение NV_ENC_INPUT_RESOURCE_TYPE_CUDAARRAY
1022 Записывает в RegisterParam.width значение InBuffer->Width
1023 Записывает в RegisterParam.height значение InBuffer->Height
1024 Записывает в RegisterParam.pitch значение InBuffer->Pitch
1025 Записывает в RegisterParam.bufferFormat значение InBuffer->BufferFormat
1026 Записывает в RegisterParam.bufferUsage значение NV_ENC_INPUT_IMAGE
```

<a id="sym-451048"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::RegisterInputTexture

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1029 · function

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::RegisterInputTexture(FInputOutput * InBuffer)
```

Границы Ctags с фрагментами · строки 1029–1110

```
1031 Вызывает checkf(InBuffer, TEXT("Cannot register texture in NVENC - buffer was nullptr."))
1032 Если (!InBuffer)
1034   Возвращает false
1037 Если (!InBuffer->InputTexture && InBuffer->PicParams.encodePicFlags != NV_ENC_PIC_FLAG_EOS)
1039   Вызывает checkf(InBuffer->SourceFrame, TEXT("Cannot register texture if source frame is null."))
1041   Объявляет — void* TextureToCompress = nullptr;
1043   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS switch (InBuffer->SourceFrame->GetFormat())
1046   Ветка препроцессора — #if PLATFORM_WINDOWS
1047     Ветка EVideoFrameFormat::D3D11_R8G8B8A8_UNORM
1048       Записывает в TextureToCompress значение InBuffer->SourceFrame->GetD3D11().EncoderTexture
1049       Выходит из ближайшего цикла или switch — break;
1050     Ветка EVideoFrameFormat::D3D12_R8G8B8A8_UNORM
1051       Вызывает UE_LOGF(LogEncoderNVENC, Error, "NVENC got passed a DX12 texture which it does not support, make sure it has been shared with a DX11 context and pass that texture instead.")
1052       Возвращает false
1054   Ветка EVideoFrameFormat::CUDA_R8G8B8A8_UNORM
1055     Записывает в TextureToCompress значение InBuffer->SourceFrame->GetCUDA().EncoderTexture
1056     Выходит из ближайшего цикла или switch — break;
1057   Ветка AVEncoder::EVideoFrameFormat::Undefined
1058   Ветка default
1059     Выходит из ближайшего цикла или switch — break;
1061   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!TextureToCompress)
1065   Вызывает UE_LOGF(LogEncoderNVENC, Fatal, "Got passed a null texture to encode.")
1066   Возвращает false
1069   Записывает в InBuffer->InputTexture значение TextureToCompress
1070   Вызывает NVENCStruct(NV_ENC_REGISTER_RESOURCE, RegisterParam)
1072   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FIntPoint TextureSize(InBuffer->SourceFrame->GetWidth(), InBuffer->SourceFrame->GetHeight());
1075   Выбор ветви — switch (InBuffer->SourceFrame->GetFormat())
1077     Ветка препроцессора — #if PLATFORM_WINDOWS
1078       Ветка EVideoFrameFormat::D3D11_R8G8B8A8_UNORM
1079       Ветка EVideoFrameFormat::D3D12_R8G8B8A8_UNORM
1080         Вызывает CreateResourceDIRECTX(InBuffer, RegisterParam, TextureSize)
1081         Выходит из ближайшего цикла или switch — break;
1083     Ветка EVideoFrameFormat::CUDA_R8G8B8A8_UNORM
1084       Вызывает CreateResourceCUDAARRAY(InBuffer, RegisterParam, TextureSize)
1085       Выходит из ближайшего цикла или switch — break;
1086     Ветка AVEncoder::EVideoFrameFormat::Undefined
1087     Ветка default
1088       Выходит из ближайшего цикла или switch — break;
1090   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS RegisterParam.resourceToRegister = InBuffer->InputTexture;
1094   Объявляет — NVENCSTATUS Result = NVENC.nvEncRegisterResource(NVEncoder, &RegisterParam);
1095   Если (Result != NV_ENC_SUCCESS)
1097     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to register input texture with NVENC (%ls)", *NVENC.GetErrorString(NVEncoder, Result))
1098     Возвращает false
1100   Записывает в InBuffer->RegisteredInput значение RegisterParam.registeredResource
1102   Если (!MapInputTexture(InBuffer))
1104     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Could not map input texture, cannot proceed with encoding this buffer.")
1105     Возвращает false
1109 Возвращает true
```

<a id="sym-451049"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UnregisterInputTexture

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1112 · function

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UnregisterInputTexture(FInputOutput * InBuffer)
```

Границы Ctags · строки 1112–1139

```
1114 Вызывает checkf(InBuffer, TEXT("Cannot unregister texture in NVENC - buffer was nullptr."))
1115 Если (!InBuffer)
1117   Возвращает false
1120 Если (!UnmapInputTexture(InBuffer))
1122   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to unmap input texture.")
1125 Если (InBuffer->RegisteredInput)
1127   Объявляет — NVENCSTATUS Result = NVENC.nvEncUnregisterResource(NVEncoder, InBuffer->RegisteredInput);
1128   Если (Result != NV_ENC_SUCCESS)
1130     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to unregister input texture with NVENC (%ls)", *NVENC.GetErrorString(NVEncoder, Result))
1131     Записывает в InBuffer->InputTexture значение nullptr
1132     Записывает в InBuffer->RegisteredInput значение nullptr
1133     Возвращает false
1135   Записывает в InBuffer->InputTexture значение nullptr
1136   Записывает в InBuffer->RegisteredInput значение nullptr
1138 Возвращает true
```

<a id="sym-451050"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::MapInputTexture

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1141 · function

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::MapInputTexture(FInputOutput * InBuffer)
```

Границы Ctags · строки 1141–1163

```
1143 Вызывает checkf(InBuffer, TEXT("Cannot map texture in NVENC - buffer was nullptr."))
1144 Если (!InBuffer)
1146   Возвращает false
1149 Если (!InBuffer->MappedInput)
1151   Вызывает NVENCStruct(NV_ENC_MAP_INPUT_RESOURCE, MapInputResource)
1152   Записывает в MapInputResource.registeredResource значение InBuffer->RegisteredInput
1153   Объявляет — NVENCSTATUS Result = NVENC.nvEncMapInputResource(NVEncoder, &MapInputResource);
1154   Если (Result != NV_ENC_SUCCESS)
1156     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to map input texture buffer (%ls)", *NVENC.GetErrorString(NVEncoder, Result))
1157     Возвращает false
1159   Записывает в InBuffer->MappedInput значение MapInputResource.mappedResource
1160   Вызывает check(InBuffer->BufferFormat == MapInputResource.mappedBufferFmt)
1162 Возвращает true
```

<a id="sym-451051"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UnmapInputTexture

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1165 · function

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UnmapInputTexture(FInputOutput * InBuffer)
```

Границы Ctags · строки 1165–1185

```
1167 Вызывает checkf(InBuffer, TEXT("Cannot unmap texture in NVENC - buffer was nullptr."))
1168 Если (!InBuffer)
1170   Возвращает false
1173 Если (InBuffer->MappedInput)
1175   Объявляет — NVENCSTATUS Result = NVENC.nvEncUnmapInputResource(NVEncoder, InBuffer->MappedInput);
1176   Если (Result != NV_ENC_SUCCESS)
1178     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to unmap input texture buffer (%ls)", *NVENC.GetErrorString(NVEncoder, Result))
1179     Записывает в InBuffer->MappedInput значение nullptr
1180     Возвращает false
1182   Записывает в InBuffer->MappedInput значение nullptr
1184 Возвращает true
```

<a id="sym-451052"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::LockOutputBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1187 · function

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::LockOutputBuffer(FInputOutput * InBuffer)
```

Границы Ctags · строки 1187–1226

```
1189 Вызывает checkf(InBuffer, TEXT("Cannot lock output buffer in NVENC - buffer was nullptr."))
1190 Если (!InBuffer)
1192   Возвращает false
1195 Если (!InBuffer->BitstreamData)
1197   Объявляет — uint64 PreLockCycles = FPlatformTime::Cycles64();
1200   Вызывает NVENCStruct(NV_ENC_LOCK_BITSTREAM, LockBitstreamParam)
1201   Записывает в LockBitstreamParam.outputBitstream значение InBuffer->OutputBitstream
1202   Объявляет — NVENCSTATUS Result = NVENC.nvEncLockBitstream(NVEncoder, &LockBitstreamParam);
1204   Если (CVarNVENCEnableStats.GetValueOnAnyThread())
1206     Объявляет — uint64 PostLockCycles = FPlatformTime::Cycles64();
1207     Объявляет — double LockLatencyMs = FPlatformTime::ToMilliseconds64(PostLockCycles - PreLockCycles);
1208     Вызывает FNVENCStats::Get().SetLockOutputBufferLatency(LockLatencyMs)
1211   Если (Result != NV_ENC_SUCCESS)
1213     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to lock output bitstream for NVENC encoder (%ls).", *NVENC.GetErrorString(NVEncoder, Result))
1214     Возвращает false
1216   Иначе
1218     Записывает в InBuffer->BitstreamData значение LockBitstreamParam.bitstreamBufferPtr
1219     Записывает в InBuffer->BitstreamDataSize значение LockBitstreamParam.bitstreamSizeInBytes
1220     Записывает в InBuffer->PictureType значение LockBitstreamParam.pictureType
1221     Записывает в InBuffer->FrameAvgQP значение LockBitstreamParam.frameAvgQP
1222     Записывает в InBuffer->TimeStamp значение LockBitstreamParam.outputTimeStamp
1225 Возвращает true
```

<a id="sym-451053"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UnlockOutputBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1228 · function

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UnlockOutputBuffer(FInputOutput * InBuffer)
```

Границы Ctags · строки 1228–1261

```
1230 Вызывает checkf(InBuffer, TEXT("Cannot unregister texture NVENC - buffer was nullptr."))
1231 Если (!InBuffer)
1233   Возвращает false
1236 Если (InBuffer->BitstreamData)
1238   Объявляет — uint64 PreUnlockCycles = FPlatformTime::Cycles64();
1240   Объявляет — NVENCSTATUS Result = NVENC.nvEncUnlockBitstream(NVEncoder, InBuffer->OutputBitstream);
1242   Если (CVarNVENCEnableStats.GetValueOnAnyThread())
1244     Объявляет — uint64 PostUnlockCycles = FPlatformTime::Cycles64();
1245     Объявляет — double UnlockLatencyMs = FPlatformTime::ToMilliseconds64(PostUnlockCycles - PreUnlockCycles);
1246     Вызывает FNVENCStats::Get().SetUnlockOutputBufferLatency(UnlockLatencyMs)
1249   Если (Result != NV_ENC_SUCCESS)
1251     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to unlock output bitstream for NVENC encoder (%ls).", *NVENC.GetErrorString(NVEncoder, Result))
1252     Возвращает false
1254   Иначе
1256     Записывает в InBuffer->BitstreamData значение nullptr
1257     Записывает в InBuffer->BitstreamDataSize значение 0
1260 Возвращает true
```

<a id="sym-451054"></a>

## AVEncoder::CreateEncoderDevice

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1264 · function

```
bool AVEncoder::CreateEncoderDevice(TRefCountPtr<ID3D11Device> & OutEncoderDevice,TRefCountPtr<ID3D11DeviceContext> & OutEncoderDeviceContext)
```

AST · строки 1264–1307

```
1267 Объявляет — TRefCountPtr<IDXGIFactory1> DXGIFactory1;
1268 Объявляет — TRefCountPtr<IDXGIAdapter> Adapter;
1270 Объявляет — HRESULT Result = CreateDXGIFactory1(__uuidof(IDXGIFactory1), (void**)DXGIFactory1.GetInitReference());
1271 Если (Result != S_OK)
1273   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to create DX factory for NVENC.")
1274   Возвращает false
1277 Цикл — for (int GpuIndex = 0; GpuIndex < MAX_GPU_INDEXES; GpuIndex++)
1279   Если ((Result = DXGIFactory1->EnumAdapters(GpuIndex, Adapter.GetInitReference())) != S_OK)
1281     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to enum GPU #%d for NVENC.", GpuIndex)
1282     Возвращает false
1285   Объявляет — DXGI_ADAPTER_DESC AdapterDesc;
1286   Вызывает Adapter->GetDesc(&AdapterDesc)
1287   Если (AdapterDesc.VendorId != 0x10DE)
1289     Переходит к следующей итерации — continue;
1292   Если ((Result = D3D11CreateDevice(Adapter, D3D_DRIVER_TYPE_UNKNOWN, NULL, 0, NULL, 0, D3D11_SDK_VERSION, OutEncoderDevice.GetInitReference(), NULL, OutEncoderDeviceContext.GetInitReference())) != S_OK)
1296     Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to create D3D11 device for NVENC.")
1298   Иначе
1300     Вызывает UE_LOGF(LogEncoderNVENC, Log, "Created D3D11 device for NVENC on '%ls'.", AdapterDesc.Description)
1301     Возвращает true
1305 Вызывает UE_LOGF(LogEncoderNVENC, Error, "No compatible devices found for NVENC.")
1306 Возвращает false
```

<a id="sym-451055"></a>

## AVEncoder::CreateEncoderSession

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1311 · function

```
void * AVEncoder::CreateEncoderSession(FNVENCCommon & NVENC,TRefCountPtr<ID3D11Device> InD3D11Device)
```

AST · строки 1311–1328

```
1313 Объявляет — void* EncoderSession = nullptr;
1315 Вызывает NVENCStruct(NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS, OpenEncodeSessionExParams)
1316 Записывает в OpenEncodeSessionExParams.device значение InD3D11Device
1317 Записывает в OpenEncodeSessionExParams.deviceType значение NV_ENC_DEVICE_TYPE_DIRECTX
1318 Записывает в OpenEncodeSessionExParams.apiVersion значение NVENCAPI_VERSION
1320 Объявляет — NVENCSTATUS NvResult = NVENC.nvEncOpenEncodeSessionEx(&OpenEncodeSessionExParams, &EncoderSession);
1322 Если (NvResult != NV_ENC_SUCCESS)
1324   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Unable to open NvEnc encoding session (status: %d).", NvResult)
1325   Записывает в EncoderSession значение nullptr
1327 Возвращает EncoderSession
```

<a id="sym-451056"></a>

## AVEncoder::CreateEncoderSession

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1331 · function

```
void * AVEncoder::CreateEncoderSession(FNVENCCommon & NVENC,CUcontext CudaContext)
```

AST · строки 1331–1348

```
1333 Объявляет — void* EncoderSession = nullptr;
1335 Вызывает NVENCStruct(NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS, OpenEncodeSessionExParams)
1336 Записывает в OpenEncodeSessionExParams.device значение CudaContext
1337 Записывает в OpenEncodeSessionExParams.deviceType значение NV_ENC_DEVICE_TYPE_CUDA
1338 Записывает в OpenEncodeSessionExParams.apiVersion значение NVENCAPI_VERSION
1340 Объявляет — NVENCSTATUS NvResult = NVENC.nvEncOpenEncodeSessionEx(&OpenEncodeSessionExParams, &EncoderSession);
1342 Если (NvResult != NV_ENC_SUCCESS)
1344   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Unable to open NvEnc encoding session (status: %d).", NvResult)
1345   Записывает в EncoderSession значение nullptr
1347 Возвращает EncoderSession
```

<a id="sym-451057"></a>

## AVEncoder::GetEncoderCapability

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1350 · function

```
int AVEncoder::GetEncoderCapability(FNVENCCommon & NVENC,void * InEncoder,NV_ENC_CAPS InCapsToQuery)
```

AST · строки 1350–1363

```
1352 Объявляет — int CapsValue = 0;
1353 Вызывает NVENCStruct(NV_ENC_CAPS_PARAM, CapsParam)
1354 Записывает в CapsParam.capsToQuery значение InCapsToQuery
1355 Объявляет — NVENCSTATUS Result = NVENC.nvEncGetEncodeCaps(InEncoder, NV_ENC_CODEC_H264_GUID, &CapsParam, &CapsValue);
1357 Если (Result != NV_ENC_SUCCESS)
1359   Вызывает UE_LOGF(LogEncoderNVENC, Warning, "Failed to query for NVENC capability %d (error %d).", InCapsToQuery, Result)
1360   Возвращает 0
1362 Возвращает CapsValue
```

<a id="sym-451058"></a>

## AVEncoder::GetEncoderSupportedProfiles

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1365 · function

```
bool AVEncoder::GetEncoderSupportedProfiles(FNVENCCommon & NVENC,void * InEncoder,uint32 & OutSupportedProfiles)
```

AST · строки 1365–1403

```
1367 Объявляет — const uint32 MaxProfileGUIDs = 32;
1368 Объявляет — GUID ProfileGUIDs[MaxProfileGUIDs];
1369 Объявляет — uint32 NumProfileGUIDs = 0;
1371 Записывает в OutSupportedProfiles значение 0
1372 Объявляет — NVENCSTATUS Result = NVENC.nvEncGetEncodeProfileGUIDs(InEncoder, NV_ENC_CODEC_H264_GUID, ProfileGUIDs, MaxProfileGUIDs, &NumProfileGUIDs);
1374 Если (Result != NV_ENC_SUCCESS)
1376   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Unable to query profiles supported by NvEnc (error: %d).", Result)
1377   Возвращает false
1379 Цикл — for (uint32 Index = 0; Index < NumProfileGUIDs; ++Index)
1381   Если (memcmp(&NV_ENC_H264_PROFILE_BASELINE_GUID, &ProfileGUIDs[Index], sizeof(GUID)) == 0)
1383     Обновляет OutSupportedProfiles операцией |= с H264Profile_Baseline
1384     Если (GetEncoderCapability(NVENC, InEncoder, NV_ENC_CAPS_SUPPORT_CONSTRAINED_ENCODING))
1386       Обновляет OutSupportedProfiles операцией |= с H264Profile_ConstrainedBaseline
1389   Иначе
1389     Если (memcmp(&NV_ENC_H264_PROFILE_MAIN_GUID, &ProfileGUIDs[Index], sizeof(GUID)) == 0)
1391       Обновляет OutSupportedProfiles операцией |= с H264Profile_Main
1393     Иначе
1393       Если (memcmp(&NV_ENC_H264_PROFILE_HIGH_GUID, &ProfileGUIDs[Index], sizeof(GUID)) == 0)
1395         Обновляет OutSupportedProfiles операцией |= с H264Profile_High
1397       Иначе
1397         Если (memcmp(&NV_ENC_H264_PROFILE_CONSTRAINED_HIGH_GUID, &ProfileGUIDs[Index], sizeof(GUID)) == 0)
1399           Обновляет OutSupportedProfiles операцией |= с H264Profile_ConstrainedHigh
1402 Возвращает OutSupportedProfiles != 0
```

<a id="sym-451059"></a>

## AVEncoder::GetEncoderSupportedInputFormats

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1406 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::GetEncoderSupportedInputFormats(FNVENCCommon & NVENC,void * InEncoder,TArray<EVideoFrameFormat> & OutSupportedInputFormats)
```

AST с фрагментами · строки 1406–1441

```
1409 Объявляет — const uint32_t MaxInputFmtCount = 32;
1410 Объявляет — uint32_t InputFmtCount = 0;
1411 Объявляет — NV_ENC_BUFFER_FORMAT InputFormats[MaxInputFmtCount];
1412 Объявляет — NVENCSTATUS Result = NVENC.nvEncGetInputFormats(InEncoder, NV_ENC_CODEC_H264_GUID, InputFormats, MaxInputFmtCount, &InputFmtCount);
1413 Если (Result != NV_ENC_SUCCESS)
1415   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Unable to query input formats supported by NvEnc (error: %d).", Result)
1416   Возвращает false
1419 Цикл — for (uint32_t Index = 0; Index < InputFmtCount; ++Index)
1421   Выбор ветви — switch (InputFormats[Index])
1423     Ветка NV_ENC_BUFFER_FORMAT_IYUV
1424       Выходит из ближайшего цикла или switch — break;
1425     Ветка NV_ENC_BUFFER_FORMAT_NV12
1426       Выходит из ближайшего цикла или switch — break;
1427     Ветка NV_ENC_BUFFER_FORMAT_ARGB
1428       Выходит из ближайшего цикла или switch — break;
1429     Ветка NV_ENC_BUFFER_FORMAT_ABGR
1430       Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1431     Ветка препроцессора — #if PLATFORM_WINDOWS
1432       Вызывает OutSupportedInputFormats.Push(EVideoFrameFormat::D3D11_R8G8B8A8_UNORM)
1433       Вызывает OutSupportedInputFormats.Push(EVideoFrameFormat::D3D12_R8G8B8A8_UNORM)
1435     Вызывает OutSupportedInputFormats.Push(EVideoFrameFormat::CUDA_R8G8B8A8_UNORM)
1436     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS break;
1440 Возвращает true
```

<a id="sym-451060"></a>

## AVEncoder::GetEncoderInfo

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.cpp, строка 1444 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::GetEncoderInfo(FNVENCCommon & NVENC,FVideoEncoderInfo & EncoderInfo)
```

AST с фрагментами · строки 1444–1524

```
1447 Объявляет — bool bSuccess = true;
1450 Объявляет — void* EncoderSession = nullptr;
1452 Ветка препроцессора — #if PLATFORM_WINDOWS
1454   Объявляет — TRefCountPtr<ID3D11Device> EncoderDevice;
1455   Объявляет — TRefCountPtr<ID3D11DeviceContext> EncoderDeviceContext;
1457   Если (!CreateEncoderDevice(EncoderDevice, EncoderDeviceContext))
1459     Записывает в bSuccess значение false
1462   Если ((EncoderSession = CreateEncoderSession(NVENC, EncoderDevice)) == nullptr)
1464     Записывает в bSuccess значение false
1468 Если (!EncoderSession && FModuleManager::GetModulePtr<FCUDAModule>("CUDA"))
1470   Объявляет — FCUDAModule& CUDAModule = FModuleManager::GetModuleChecked<FCUDAModule>("CUDA");
1471   Если (CUDAModule.IsAvailable())
1473     Записывает в EncoderSession значение CreateEncoderSession(NVENC, CUDAModule.GetCudaContext())
1474     Записывает в bSuccess значение EncoderSession != nullptr
1476   Иначе
1478     Записывает в bSuccess значение false
1483 Если (!EncoderSession || !bSuccess)
1485   Возвращает false
1488 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EncoderInfo.CodecType = ECodecType::H264;
1490 Записывает в EncoderInfo.MaxWidth значение GetEncoderCapability(NVENC, EncoderSession, NV_ENC_CAPS_WIDTH_MAX)
1491 Записывает в EncoderInfo.MaxHeight значение GetEncoderCapability(NVENC, EncoderSession, NV_ENC_CAPS_HEIGHT_MAX)
1492 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS int LevelMax = GetEncoderCapability(NVENC, EncoderSession, NV_ENC_CAPS_LEVEL_MAX);
1495 Объявляет — int LevelMin = GetEncoderCapability(NVENC, EncoderSession, NV_ENC_CAPS_LEVEL_MIN);
1496 Если (LevelMin > 0 && LevelMax > 0 && LevelMax >= LevelMin)
1498   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EncoderInfo.H264.MinLevel = (LevelMin > 9) ? LevelMin : 9;
1500   Записывает в EncoderInfo.H264.MaxLevel значение (LevelMax < 9) ? 9 : (LevelMax > NV_ENC_LEVEL_H264_52) ? NV_ENC_LEVEL_H264_52 : LevelMax
1502   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1504 Иначе
1506   Вызывает UE_LOGF(LogEncoderNVENC, Error, "Failed to query min/max h264 level supported by NvEnc (reported min/max=%d/%d).", LevelMin, LevelMax)
1507   Записывает в bSuccess значение false
1510 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1518 Если (EncoderSession)
1520   Вызывает NVENC.nvEncDestroyEncoder(EncoderSession)
1523 Возвращает bSuccess
```

<a id="sym-451061"></a>

## AVEncoder::FVideoEncoderNVENC_H264::Setup

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 26 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderNVENC_H264::Setup(TSharedRef<FVideoEncoderInput> InputFrameFactory,const FLayerConfig & InitConfig)
```

[Разбор связанной реализации](symbols-0452.md#sym-451023)

<a id="sym-451062"></a>

## AVEncoder::FVideoEncoderNVENC_H264::Shutdown

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 28 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderNVENC_H264::Shutdown()
```

[Разбор связанной реализации](symbols-0452.md#sym-451028)

<a id="sym-451063"></a>

## AVEncoder::FVideoEncoderNVENC_H264::GetIsAvailable

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 32 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderNVENC_H264::GetIsAvailable(const FVideoEncoderInput & InFrameFactory,FVideoEncoderInfo & OutEncoderInfo)
```

[Разбор связанной реализации](symbols-0452.md#sym-451018)

<a id="sym-451064"></a>

## AVEncoder::FVideoEncoderNVENC_H264::Register

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 36 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderNVENC_H264::Register(FVideoEncoderFactory & InFactory)
```

[Разбор связанной реализации](symbols-0452.md#sym-451019)

Комментарий исходника

```
Register encoder with video encoder factory
```

<a id="sym-451065"></a>

## AVEncoder::FVideoEncoderNVENC_H264::Encode

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 39 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderNVENC_H264::Encode(const TSharedPtr<FVideoEncoderInputFrame> InFrame,const FEncodeOptions & EncodeOptions)
```

[Разбор связанной реализации](symbols-0452.md#sym-451026)

<a id="sym-451066"></a>

## AVEncoder::FVideoEncoderNVENC_H264::Flush

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 41 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderNVENC_H264::Flush()
```

[Разбор связанной реализации](symbols-0452.md#sym-451027)

<a id="sym-451067"></a>

## AVEncoder::FVideoEncoderNVENC_H264::CreateLayer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 45 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FLayer * AVEncoder::FVideoEncoderNVENC_H264::CreateLayer(uint32 InLayerIndex,const FLayerConfig & InLayerConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-451068"></a>

## AVEncoder::FVideoEncoderNVENC_H264::DestroyLayer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 46 · prototype

```
void AVEncoder::FVideoEncoderNVENC_H264::DestroyLayer(FLayer * layer)
```

[Разбор связанной реализации](symbols-0452.md#sym-451025)

<a id="sym-451069"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FVideoEncoderNVENC_H264

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 50 · prototype

```
AVEncoder::FVideoEncoderNVENC_H264::FVideoEncoderNVENC_H264()
```

[Разбор связанной реализации](symbols-0452.md#sym-451021)

<a id="sym-451070"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::FNVENCLayer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 79 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::FNVENCLayer(uint32 layerIdx,FLayerConfig const & config,FVideoEncoderNVENC_H264 & encoder)
```

[Разбор связанной реализации](symbols-0452.md#sym-451029)

<a id="sym-451071"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::~FNVENCLayer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 81 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::~FNVENCLayer()
```

[Разбор связанной реализации](symbols-0452.md#sym-451030)

<a id="sym-451072"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Setup

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 82 · prototype

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Setup()
```

[Разбор связанной реализации](symbols-0452.md#sym-451031)

<a id="sym-451073"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateSession

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 83 · prototype

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateSession()
```

[Разбор связанной реализации](symbols-0452.md#sym-451032)

<a id="sym-451074"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateInitialConfig

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 84 · prototype

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateInitialConfig()
```

[Разбор связанной реализации](symbols-0452.md#sym-451033)

<a id="sym-451075"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::GetCapability

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 85 · prototype

```
int AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::GetCapability(NV_ENC_CAPS CapsToQuery) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451042)

<a id="sym-451076"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::GetError

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 86 · prototype

```
FString AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::GetError(NVENCSTATUS ForStatus) const
```

Реализация для этой записи пока не установлена.

<a id="sym-451077"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::MaybeReconfigure

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 87 · prototype

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::MaybeReconfigure()
```

[Разбор связанной реализации](symbols-0452.md#sym-451034)

<a id="sym-451078"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UpdateConfig

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 88 · prototype

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UpdateConfig()
```

[Разбор связанной реализации](symbols-0452.md#sym-451036)

<a id="sym-451079"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UpdateLastEncodedQP

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 89 · prototype

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UpdateLastEncodedQP(uint32 InLastEncodedQP)
```

[Разбор связанной реализации](symbols-0452.md#sym-451035)

<a id="sym-451080"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Encode

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 91 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Encode(const TSharedPtr<FVideoEncoderInputFrame> InFrame,const FEncodeOptions & EncodeOptions)
```

[Разбор связанной реализации](symbols-0452.md#sym-451038)

<a id="sym-451081"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::EncodeBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 93 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::EncodeBuffer(FInputOutput * Buffer)
```

[Разбор связанной реализации](symbols-0452.md#sym-451037)

<a id="sym-451082"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::ProcessEncodedBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 94 · prototype

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::ProcessEncodedBuffer(FInputOutput * Buffer)
```

[Разбор связанной реализации](symbols-0452.md#sym-451041)

<a id="sym-451083"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Flush

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 95 · prototype

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Flush()
```

[Разбор связанной реализации](symbols-0452.md#sym-451039)

<a id="sym-451084"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Shutdown

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 96 · prototype

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::Shutdown()
```

[Разбор связанной реализации](symbols-0452.md#sym-451040)

<a id="sym-451085"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UpdateBitrate

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 97 · prototype

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UpdateBitrate(uint32 InMaxBitRate,uint32 InTargetBitRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-451086"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UpdateResolution

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 98 · prototype

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UpdateResolution(uint32 InMaxBitRate,uint32 InTargetBitRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-451087"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::GetOrCreateBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 99 · prototype

```
FInputOutput * AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::GetOrCreateBuffer(const TSharedPtr<FVideoEncoderInputFrameImpl> InFrame)
```

[Разбор связанной реализации](symbols-0452.md#sym-451043)

<a id="sym-451088"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 100 · prototype

```
FInputOutput * AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateBuffer()
```

[Разбор связанной реализации](symbols-0452.md#sym-451044)

<a id="sym-451089"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::DestroyBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 101 · prototype

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::DestroyBuffer(FInputOutput * InBuffer)
```

[Разбор связанной реализации](symbols-0452.md#sym-451045)

<a id="sym-451090"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::RegisterInputTexture

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 102 · prototype

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::RegisterInputTexture(FInputOutput * InBuffer)
```

[Разбор связанной реализации](symbols-0452.md#sym-451048)

<a id="sym-451091"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UnregisterInputTexture

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 103 · prototype

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UnregisterInputTexture(FInputOutput * InBuffer)
```

[Разбор связанной реализации](symbols-0452.md#sym-451049)

<a id="sym-451092"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::MapInputTexture

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 104 · prototype

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::MapInputTexture(FInputOutput * InBuffer)
```

[Разбор связанной реализации](symbols-0452.md#sym-451050)

<a id="sym-451093"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UnmapInputTexture

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 105 · prototype

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UnmapInputTexture(FInputOutput * InBuffer)
```

[Разбор связанной реализации](symbols-0452.md#sym-451051)

<a id="sym-451094"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::LockOutputBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 106 · prototype

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::LockOutputBuffer(FInputOutput * InBuffer)
```

[Разбор связанной реализации](symbols-0452.md#sym-451052)

<a id="sym-451095"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UnlockOutputBuffer

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 107 · prototype

```
bool AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::UnlockOutputBuffer(FInputOutput * InBuffer)
```

[Разбор связанной реализации](symbols-0452.md#sym-451053)

<a id="sym-451096"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateResourceDIRECTX

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 108 · prototype

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateResourceDIRECTX(FInputOutput * InBuffer,NV_ENC_REGISTER_RESOURCE & RegisterParam,FIntPoint TextureSize)
```

[Разбор связанной реализации](symbols-0452.md#sym-451046)

<a id="sym-451097"></a>

## AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateResourceCUDAARRAY

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderH264.h, строка 109 · prototype

```
void AVEncoder::FVideoEncoderNVENC_H264::FNVENCLayer::CreateResourceCUDAARRAY(FInputOutput * InBuffer,NV_ENC_REGISTER_RESOURCE & RegisterParam,FIntPoint TextureSize)
```

[Разбор связанной реализации](symbols-0452.md#sym-451047)

<a id="sym-451098"></a>

## FNVENCEncoderModule::StartupModule

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderModule.cpp, строка 17 · function

```
void FNVENCEncoderModule::StartupModule()
```

AST с фрагментами · строки 17–37

```
19 Объявляет — using namespace AVEncoder;
20 Если (FApp::CanEverRender())
22   Объявляет — FNVENCCommon& NVENC = FNVENCCommon::Setup();
24   Если (NVENC.GetIsAvailable())
26     Вызывает FModuleManager::LoadModuleChecked<FCUDAModule>("CUDA").OnPostCUDAInit.AddLambda([]() { if (IsRHIDeviceNVIDIA()) { PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoEncoderNVENC_H264::Register(FVideoEncoderFactory::Get()); PRAGMA_ENABLE_DEPRECATION_WARNINGS } })
```

<a id="sym-451099"></a>

## FNVENCEncoderModule::StartupModule::__anone14d2d980102

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderModule.cpp, строка 27 · function

```
FNVENCEncoderModule::StartupModule::__anone14d2d980102()
```

Лямбда AST с фрагментами · строки 27–34

```
26 Захват лямбды — []
28 Если (IsRHIDeviceNVIDIA())
30   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoEncoderNVENC_H264::Register(FVideoEncoderFactory::Get());
32   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-451100"></a>

## IMPLEMENT_MODULE

Plugins/Media/HardwareEncoders/Source/EncoderNVENC/Private/NVENC_EncoderModule.cpp, строка 40 · prototype

```
IMPLEMENT_MODULE(FNVENCEncoderModule,EncoderNVENC)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-451101"></a>

## ApplyColorTransform

Plugins/Media/ImgMedia/Shaders/Private/ExrSwizzler.usf, строка 53 · function

```
float3 ApplyColorTransform(float3 Color,float3x3 InColorSpaceMatrix,uint InEOTF)
```

AST · строки 53–67

```
56 Выбор ветви — switch(InEOTF)
58   Ветка UE_Color_EEncoding_sRGB
58     Записывает в Color значение sRGBToLinear(Color)
58     Выходит из ближайшего цикла или switch — break;
59   Ветка UE_Color_EEncoding_ST2084
59     Записывает в Color значение ST2084ToLinear(Color)
59     Выходит из ближайшего цикла или switch — break;
60   Ветка UE_Color_EEncoding_SLog3
60     Записывает в Color значение SLog3ToLinear(Color)
60     Выходит из ближайшего цикла или switch — break;
61   Ветка UE_Color_EEncoding_HLG
61     Записывает в Color значение HLGToLinear(Color)
61     Выходит из ближайшего цикла или switch — break;
62   Ветка default
62     Выходит из ближайшего цикла или switch — break;
66 Возвращает mul(InColorSpaceMatrix, Color)
```

<a id="sym-451102"></a>

## GetBufferValue

Plugins/Media/ImgMedia/Shaders/Private/ExrSwizzler.usf, строка 70 · function

```
half GetBufferValue(int Offset,int2 TextureSize,int ChannelIndex)
```

AST · строки 70–84

```
73 Объявляет — int UnpackedLocation = Offset + TextureSize.x * ChannelIndex;
75 Объявляет — int Remainder = UnpackedLocation % 2;
78 Объявляет — int PackedPosition = (UnpackedLocation - Remainder) >> 1;
80 Объявляет — uint PackedValue = (UnswizzledBuffer[PackedPosition] >> (16 * Remainder)) & 0xffff;
83 Возвращает (half)f16tof32(PackedValue)
```

<a id="sym-451103"></a>

## DrawRectangle

Plugins/Media/ImgMedia/Shaders/Private/ExrSwizzler.usf, строка 94 · prototype

```
DrawRectangle(InPosition,InTexCoord,OutPosition,OutUVAndScreenPos)
```

Вхождение вызова · строки 94–94

```
94 В теле другой функции вызывается DrawRectangle(InPosition, InTexCoord, OutPosition, OutUVAndScreenPos). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-451104"></a>

## GetStartScanlinePosition_PartialTiles

Plugins/Media/ImgMedia/Shaders/Private/ExrSwizzler.usf, строка 98 · function

```
void GetStartScanlinePosition_PartialTiles(in int2 PixelPos,out int2 SampleSize,out int StartPosition)
```

AST · строки 98–116

```
100 Объявляет — int2 TileCoord = int2(ceil(PixelPos.x / TileSize.x), ceil(PixelPos.y / TileSize.y));
101 Объявляет — FTileDesc TileDesc = TileDescBuffer[TileCoord.y * NumTiles.x + TileCoord.x];
103 Записывает в SampleSize значение TileDesc.TileResolution
105 Объявляет — int xCoord = (PixelPos.x) % TileSize.x;
106 Объявляет — int yCoord = (PixelPos.y) % TileSize.y;
109 Объявляет — const int TilePadding = 10;
112 Объявляет — int PreviousTilesOffset = TileDesc.BufferOffset / 2;
115 Записывает в StartPosition значение PreviousTilesOffset + yCoord * TileDesc.TileResolution.x * NumChannels + xCoord + TilePadding
```

<a id="sym-451105"></a>

## GetStartScanlinePosition

Plugins/Media/ImgMedia/Shaders/Private/ExrSwizzler.usf, строка 119 · function

```
void GetStartScanlinePosition(in int2 PixelPos,out int2 SampleSize,out int StartPosition)
```

AST · строки 119–149

```
122 Ветка препроцессора — #if RENDER_TILES
123   Записывает в SampleSize значение TileSize
125   Объявляет — int xCoord = (PixelPos.x) % TileSize.x;
126   Объявляет — int yCoord = (PixelPos.y) % TileSize.y;
128   Объявляет — int TileX = floor((PixelPos.x) / TileSize.x);
129   Объявляет — int TileY = floor((PixelPos.y) / TileSize.y);
132   Объявляет — const int TilePadding = 10;
135   Объявляет — int TileBufferStride = TileSize.x * TileSize.y * NumChannels;
136   Объявляет — int PreviousTilesOffset = (NumTiles.x * TileY + TileX) * TileBufferStride;
137   Записывает в StartPosition значение PreviousTilesOffset + yCoord * TileSize.x * NumChannels + xCoord + (TileY * NumTiles.x + TileX + 1) * TilePadding
139   Ветка препроцессора — #else
140     Записывает в SampleSize.x значение TextureSize.x
141     Записывает в SampleSize.y значение TextureSize.y
144     Объявляет — const int TilePadding = 4;
147     Записывает в StartPosition значение PixelPos.y * TextureSize.x * NumChannels + PixelPos.x + (PixelPos.y + 1) * 4
```

<a id="sym-451106"></a>

## __anonf227b1b70111::ReadBytes

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 28 · function

```
bool __anonf227b1b70111::ReadBytes(FILE * FileHandle,char * Buffer,int32 Length)
```

AST · строки 28–47

```
30 Объявляет — int32 Result = -1;
31 Защищённый блок — try
33   Записывает в Result значение fread(Buffer, 1, Length, FileHandle)
35   Обработчик исключения — catch (...)
37     Вызывает UE_LOGF(LogExrReaderGpu, Error, "Error reading bytes")
38     Возвращает false
41 Если (Result != Length)
43   Вызывает UE_LOGF(LogExrReaderGpu, Error, "Error reading file %i %i", ferror(FileHandle), feof(FileHandle))
44   Возвращает false
46 Возвращает true
```

<a id="sym-451107"></a>

## __anonf227b1b70111::CheckIsNullTerminated

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 50 · function

```
bool __anonf227b1b70111::CheckIsNullTerminated(const char (& StringToCheck)[Length])
```

AST · строки 50–63

```
52 Цикл — for (int32 i = 0; i < Length; ++i)
54   Если (StringToCheck[i] == '\0')
56     Возвращает true
61 Вызывает UE_LOGF(LogExrReaderGpu, Error, "Invalid EXR file with string that was never terminated")
62 Возвращает false
```

<a id="sym-451108"></a>

## __anonf227b1b70111::Read4ByteValue

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 65 · function

```
bool __anonf227b1b70111::Read4ByteValue(FILE * In,int32 & OutValue)
```

AST · строки 65–78

```
67 Объявляет — char ThrowAwayValue[4];
68 Если (!ReadBytes(In, ThrowAwayValue, 4))
70   Возвращает false
73 Записывает в OutValue значение (static_cast <unsigned char> (ThrowAwayValue[0]) & 0x000000ff) | ((static_cast <unsigned char> (ThrowAwayValue[1]) << 8) & 0x0000ff00) | ((static_cast <unsigned char> (ThrowAwayValue[2]) << 16) & 0x00ff0000) | (static_cast <unsigned char> (ThrowAwayValue[3]) << 24)
77 Возвращает true
```

<a id="sym-451109"></a>

## __anonf227b1b70111::Read8ByteValue

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 81 · function

```
bool __anonf227b1b70111::Read8ByteValue(FILE * InFileHandle,int64 & OutValue)
```

AST · строки 81–98

```
83 Объявляет — unsigned char ThrowAwayValue[8];
84 Если (!ReadBytes(InFileHandle, reinterpret_cast<char*>(ThrowAwayValue), 8))
86   Возвращает false
89 Записывает в OutValue значение ((uint64)ThrowAwayValue[0] & 0x00000000000000ffLL) | (((uint64)ThrowAwayValue[1] << 8) & 0x000000000000ff00LL) | (((uint64)ThrowAwayValue[2] << 16) & 0x0000000000ff0000LL) | (((uint64)ThrowAwayValue[3] << 24) & 0x00000000ff000000LL) | (((uint64)ThrowAwayValue[4] << 32) & 0x000000ff00000000LL) | (((uint64)ThrowAwayValue[5] << 40) & 0x0000ff0000000000LL) | (((uint64)ThrowAwayValue[6] << 48) & 0x00ff000000000000LL) | ((uint64)ThrowAwayValue[7] << 56)
97 Возвращает true
```

<a id="sym-451110"></a>

## __anonf227b1b70111::ReadString

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 100 · function

```
bool __anonf227b1b70111::ReadString(FILE * InFileHandle,int32 Length,char OutValue[])
```

AST · строки 100–118

```
102 Цикл с условием — while (Length >= 0)
104   Если (!ReadBytes(InFileHandle, OutValue, 1))
106     Возвращает false
109   Если (*OutValue == 0)
111     Выходит из ближайшего цикла или switch — break;
114   Операция — --Length
115   Операция — ++OutValue
117 Возвращает true
```

<a id="sym-451111"></a>

## __anonf227b1b70111::ReadString

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 120 · function

```
bool __anonf227b1b70111::ReadString(FILE * InFileHandle,int32 InSize)
```

AST · строки 120–133

```
122 Объявляет — TArray<char> Value;
123 Вызывает Value.SetNum(InSize)
125 Цикл — for (int32 CharNum = 0; CharNum < InSize; CharNum++)
127   Если (!ReadBytes(InFileHandle, &Value[CharNum], 1))
129     Возвращает false
132 Возвращает true
```

<a id="sym-451112"></a>

## FExrReader::ReadMagicNumberAndVersionField

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 137 · function

```
bool FExrReader::ReadMagicNumberAndVersionField(FILE * FileHandle)
```

AST · строки 137–156

```
139 Объявляет — using namespace OPENEXR_IMF_INTERNAL_NAMESPACE;
141 Объявляет — int32 Magic;
142 Объявляет — int32 Version;
143 Если (!Read4ByteValue(FileHandle, Magic))
145   Возвращает false
147 Вызывает Read4ByteValue(FileHandle, Version)
149 Если (Magic != MAGIC || getVersion(Version) != EXR_VERSION || !supportsFlags(getFlags(Version)))
151   Вызывает UE_LOGF(LogExrReaderGpu, Error, "Invalid EXR file has been detected.")
152   Возвращает false
155 Возвращает true
```

<a id="sym-451113"></a>

## FExrReader::ReadHeaderData

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 158 · function

```
bool FExrReader::ReadHeaderData(FILE * FileHandle)
```

AST · строки 158–207

```
160 Объявляет — int32 AttrCount = 0;
161 Объявляет — bool bNothingIsRead = false;
164 Цикл с условием — while (true)
166   Объявляет — char AttributeName[STRING_SIZE];
167   Вызывает ReadString(FileHandle, MAX_LENGTH, AttributeName)
170   Если (AttributeName[0] == 0)
172     Если (AttrCount == 0)
174       Записывает в bNothingIsRead значение true
177     Выходит из ближайшего цикла или switch — break;
180   Операция — AttrCount++
183   Объявляет — char TypeName[STRING_SIZE];
184   Объявляет — int32 Size;
186   Вызывает ReadString(FileHandle, MAX_LENGTH, TypeName)
187   Вызывает CheckIsNullTerminated(TypeName)
188   Вызывает Read4ByteValue(FileHandle, Size)
190   Если (Size < 0)
192     Вызывает UE_LOGF(LogExrReaderGpu, Error, "Invalid EXR file has been detected.")
193     Возвращает false
196   Защищённый блок — try
198     Вызывает ReadString(FileHandle, Size)
200     Обработчик исключения — catch (...)
202       Вызывает UE_LOGF(LogExrReaderGpu, Error, "Issue reading attribute from EXR: %s", AttributeName)
203       Возвращает false
206 Возвращает true
```

<a id="sym-451114"></a>

## FExrReader::ReadLineOrTileOffsets

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 209 · function

```
bool FExrReader::ReadLineOrTileOffsets(FILE * FileHandle,ELineOrder LineOrder,TArray<int64> & LineOrTileOffsets)
```

AST · строки 209–224

```
213 Если (LineOrder != INCREASING_Y)
215   Вызывает UE_LOGF(LogExrReaderGpu, Error, "Unsupported Line order in EXR: %d", LineOrder)
216   Возвращает false
219 Цикл — for (int32 i = 0; i < LineOrTileOffsets.Num(); i++)
221   Вызывает Read8ByteValue(FileHandle, LineOrTileOffsets[i])
223 Возвращает true
```

<a id="sym-451115"></a>

## FExrReader::GenerateTextureData

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 226 · function

```
bool FExrReader::GenerateTextureData(uint16 * Buffer,int32 BufferSize,FString FilePath,int32 NumberOfScanlines,int32 NumChannels)
```

AST · строки 226–259

```
228 Вызывает check(Buffer != nullptr)
230 Объявляет — FILE* FileHandle;
231 Объявляет — errno_t Error = fopen_s(&FileHandle, TCHAR_TO_ANSI(*FilePath), "rb");
233 Если (FileHandle == NULL || Error != 0)
235   Возвращает false
238 Вызывает fseek(FileHandle, 0, SEEK_END)
239 Объявляет — int64 FileLength = ftell(FileHandle);
240 Вызывает rewind(FileHandle)
243 Объявляет — TArray<int64> LineOrTileOffsets;
245 Вызывает ReadMagicNumberAndVersionField(FileHandle)
246 Вызывает ReadHeaderData(FileHandle)
247 Вызывает LineOrTileOffsets.SetNum(NumberOfScanlines)
250 Объявляет — ELineOrder LineOrder = INCREASING_Y;
251 Вызывает ReadLineOrTileOffsets(FileHandle, LineOrder, LineOrTileOffsets)
254 Вызывает fseek(FileHandle, LineOrTileOffsets[0], SEEK_SET)
255 Вызывает fread(Buffer, BufferSize, 1 /*NumOfElements*/, FileHandle)
257 Вызывает fclose(FileHandle)
258 Возвращает true
```

<a id="sym-451116"></a>

## FExrReader::CalculateTileOffsets

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 262 · function

```
void FExrReader::CalculateTileOffsets(TArray<int32> & OutNumTilesPerLevel,TArray<TArray<FTileDesc>> & OutPartialTileInfo,const FIntPoint & FullTextureResolution,const FIntPoint & TileDimWithBorders,int32 NumMipLevels,int64 PixelSize)
```

AST · строки 262–342

```
270 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CalculateTileOffsets)
272 Объявляет — int64 CurrentPosition = 0;
273 Цикл — for (int32 MipLevel = 0; MipLevel < NumMipLevels; MipLevel++)
275   Объявляет — int32 MipLevelDiv = 1 << MipLevel;
278   Объявляет — FIntPoint MipResolution = (FullTextureResolution / MipLevelDiv).ComponentMax(FIntPoint(1,1));
281   Объявляет — float TileResFractionX = float(MipResolution.X) / TileDimWithBorders.X;
282   Объявляет — float TileResFractionY = float(MipResolution.Y) / TileDimWithBorders.Y;
283   Объявляет — FIntPoint DimensionInTiles_PartialTiles ( FMath::CeilToInt(TileResFractionX) , FMath::CeilToInt(TileResFractionY));
288   Объявляет — FIntPoint DimensionInTiles_CompleteTiles ( FMath::FloorToInt(TileResFractionX) , FMath::FloorToInt(TileResFractionY));
293   Объявляет — int32 NumActualTiles = DimensionInTiles_PartialTiles.X * DimensionInTiles_PartialTiles.Y;
295   Вызывает OutNumTilesPerLevel.Add(DimensionInTiles_PartialTiles.X * DimensionInTiles_PartialTiles.Y)
297   Объявляет — const bool bHasPartialTiles = (DimensionInTiles_PartialTiles != DimensionInTiles_CompleteTiles) || CVarForceTileDescBufferExrGpuReader.GetValueOnAnyThread();
298   Если (!bHasPartialTiles)
300     Переходит к следующей итерации — continue;
303   Вызывает OutPartialTileInfo.Add({})
304   Объявляет — TArray<FTileDesc>& TileInfoList = OutPartialTileInfo[MipLevel];
305   Вызывает TileInfoList.SetNum(NumActualTiles)
308   Объявляет — const FIntPoint PartialTileResolution = FIntPoint(MipResolution.X % TileDimWithBorders.X, MipResolution.Y % TileDimWithBorders.Y);
309   Объявляет — const int64 MipOffsetStart = CurrentPosition;
311   Цикл — for (int TileIndex = 0; TileIndex < NumActualTiles; TileIndex++)
313     Объявляет — FIntPoint TileDim(TileDimWithBorders);
315     Если (DimensionInTiles_PartialTiles.X != DimensionInTiles_CompleteTiles.X)
318       Если (((TileIndex + 1) % DimensionInTiles_PartialTiles.X) == 0)
320         Записывает в TileDim.X значение PartialTileResolution.X
324     Если (DimensionInTiles_PartialTiles.Y != DimensionInTiles_CompleteTiles.Y)
327       Если (TileIndex >= (DimensionInTiles_PartialTiles.X * DimensionInTiles_CompleteTiles.Y))
329         Записывает в TileDim.Y значение PartialTileResolution.Y
333     Записывает в TileInfoList[TileIndex] значение { TileDim, (uint32)(CurrentPosition - MipOffsetStart) }
336     Обновляет CurrentPosition операцией += с TileDim.X * TileDim.Y * PixelSize
339     Обновляет CurrentPosition операцией += с FExrReader::TILE_PADDING
```

<a id="sym-451117"></a>

## FExrReader::OpenExrAndPrepareForPixelReading

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 344 · function

```
bool FExrReader::OpenExrAndPrepareForPixelReading(FString FilePath,const TArray<int32> & NumOffsetsPerLevel)
```

AST · строки 344–385

```
346 Если (FileHandle != nullptr)
348   Вызывает UE_LOGF(LogExrReaderGpu, Error, "The file has already been open for reading but never closed.")
349   Возвращает false
352 Объявляет — errno_t Error = fopen_s(&FileHandle, TCHAR_TO_ANSI(*FilePath), "rb");
354 Если (FileHandle == NULL || Error != 0)
356   Возвращает false
362 Вызывает ReadMagicNumberAndVersionField(FileHandle)
363 Если (!ReadHeaderData(FileHandle))
365   Возвращает false
368 Вызывает LineOrTileOffsetsPerLevel.SetNum(NumOffsetsPerLevel.Num())
371 Объявляет — ELineOrder LineOrder = INCREASING_Y;
372 Цикл — for (int Level = 0; Level < LineOrTileOffsetsPerLevel.Num(); Level++)
374   Объявляет — TArray<int64>& OffsetsPerLevel = LineOrTileOffsetsPerLevel[Level];
375   Вызывает OffsetsPerLevel.SetNum(NumOffsetsPerLevel[Level])
376   Вызывает ReadLineOrTileOffsets(FileHandle, LineOrder, OffsetsPerLevel)
380 Вызывает fseek(FileHandle, 0, SEEK_END)
381 Записывает в FileLength значение ftell(FileHandle)
382 Вызывает fseek(FileHandle, LineOrTileOffsetsPerLevel[0][0], SEEK_SET)
384 Возвращает true
```

<a id="sym-451118"></a>

## FExrReader::ReadExrImageChunk

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 388 · function

```
bool FExrReader::ReadExrImageChunk(void * Buffer,int64 ChunkSize)
```

AST · строки 388–407

```
390 Если (FileHandle == nullptr)
392   Вызывает UE_LOGF(LogExrReaderGpu, Error, "File is not open for reading. Please use OpenExrAndPrepareForPixelReading. ")
393   Возвращает false
395 Если (Buffer == nullptr)
397   Вызывает UE_LOGF(LogExrReaderGpu, Error, "Buffer provided is invalid. Please provide a valid buffer. ")
398   Возвращает false
400 Объявляет — size_t NumElements = 1;
401 Объявляет — size_t NumElementsRead = fread(Buffer, ChunkSize, NumElements, FileHandle);
402 Если (NumElementsRead != NumElements)
404   Вызывает UE_LOGF(LogExrReaderGpu, Error, "Issue reading EXR chunk. ")
406 Возвращает NumElementsRead == NumElements
```

<a id="sym-451119"></a>

## FExrReader::SeekTileWithinFile

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 409 · function

```
bool FExrReader::SeekTileWithinFile(const int32 StartTileIndex,const int32 Level,int64 & OutBufferOffset)
```

AST · строки 409–420

```
411 Если (StartTileIndex >= LineOrTileOffsetsPerLevel[Level].Num())
413   Вызывает UE_LOGF(LogExrReaderGpu, Error, "Tile index is invalid.")
414   Возвращает false
417 Объявляет — int64 LineOffset = LineOrTileOffsetsPerLevel[Level][StartTileIndex];
418 Записывает в OutBufferOffset значение LineOffset - LineOrTileOffsetsPerLevel[Level][0]
419 Возвращает fseek(FileHandle, LineOffset, SEEK_SET) == 0
```

<a id="sym-451120"></a>

## FExrReader::GetByteOffsetForTile

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 422 · function

```
bool FExrReader::GetByteOffsetForTile(const int32 TileIndex,const int32 Level,int64 & OutBufferOffset)
```

AST · строки 422–449

```
424 Если (LineOrTileOffsetsPerLevel.Num() <= Level || LineOrTileOffsetsPerLevel[Level].Num() < TileIndex)
426   Возвращает false
428 Иначе
431   Если (TileIndex == LineOrTileOffsetsPerLevel[Level].Num())
434     Если (LineOrTileOffsetsPerLevel.Num() > Level + 1)
436       Записывает в OutBufferOffset значение LineOrTileOffsetsPerLevel[Level + 1][0]
438     Иначе
440       Записывает в OutBufferOffset значение FileLength
443   Иначе
445     Записывает в OutBufferOffset значение LineOrTileOffsetsPerLevel[Level][TileIndex]
447   Возвращает true
```

<a id="sym-451121"></a>

## FExrReader::CloseExrFile

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpu.cpp, строка 451 · function

```
bool FExrReader::CloseExrFile()
```

AST · строки 451–461

```
453 Если (FileHandle == nullptr)
455   Вызывает UE_LOGF(LogExrReaderGpu, Error, "File is not open for reading. Please use OpenExrAndPrepareForPixelReading")
456   Возвращает false
458 Вызывает fclose(FileHandle)
459 Вызывает LineOrTileOffsetsPerLevel.Empty()
460 Возвращает true
```

<a id="sym-451122"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpuModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogExrReaderGpu)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-451123"></a>

## FExrReaderGpuModule::StartupModule

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpuModule.cpp, строка 15 · function

```
void FExrReaderGpuModule::StartupModule()
```

AST · строки 15–21

```
17 Ветка препроцессора — #if PLATFORM_WINDOWS
18   Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("ImgMedia"))->GetBaseDir(), TEXT("Shaders"));
19   Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/ExrReaderShaders"), PluginShaderDir)
```

<a id="sym-451124"></a>

## FExrReaderGpuModule::ShutdownModule

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpuModule.cpp, строка 23 · function

```
void FExrReaderGpuModule::ShutdownModule()
```

AST · строки 23–26

```
24 Пустое тело функции.
```

<a id="sym-451125"></a>

## IMPLEMENT_MODULE

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Private/ExrReaderGpuModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FExrReaderGpuModule,ExrReaderGpu)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-451126"></a>

## FExrReader::FExrReader

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpu.h, строка 51 · function

```
FExrReader::FExrReader()
```

AST · строки 51–55

```
52 Инициализирует — : FileHandle(nullptr) , FileLength(0) , LineOrTileOffsetsPerLevel()
55 Пустое тело функции.
```

<a id="sym-451127"></a>

## FExrReader::ReadMagicNumberAndVersionField

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpu.h, строка 58 · prototype

```
bool FExrReader::ReadMagicNumberAndVersionField(FILE * FileHandle)
```

[Разбор связанной реализации](symbols-0452.md#sym-451112)

<a id="sym-451128"></a>

## FExrReader::ReadHeaderData

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpu.h, строка 65 · prototype

```
bool FExrReader::ReadHeaderData(FILE * FileHandle)
```

[Разбор связанной реализации](symbols-0452.md#sym-451113)

Комментарий исходника

```
This is just so we can get line offsets. Based on OpenExr implementation with some caveats.
The header in general is discarded, but without reading it - it is impossible to get to the actual pixel data reliably. 
Returns false if it has failed reading the file in any way.
```

<a id="sym-451129"></a>

## FExrReader::ReadLineOrTileOffsets

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpu.h, строка 68 · prototype

```
bool FExrReader::ReadLineOrTileOffsets(FILE * FileHandle,ELineOrder LineOrder,TArray<int64> & LineOrTileOffsets)
```

[Разбор связанной реализации](symbols-0452.md#sym-451114)

Комментарий исходника

```
Reads Scan line offsets so that we can jump to a position in file.
```

<a id="sym-451130"></a>

## FExrReader::GenerateTextureData

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpu.h, строка 73 · prototype

```
bool FExrReader::GenerateTextureData(uint16 * Buffer,int32 BufferSize,FString FilePath,int32 NumberOfScanlines,int32 NumChannels)
```

[Разбор связанной реализации](symbols-0452.md#sym-451115)

Комментарий исходника

```
Discards the header and fills the buffer with plain pixel data.
```

<a id="sym-451131"></a>

## FExrReader::CalculateTileOffsets

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpu.h, строка 79 · prototype

```
void FExrReader::CalculateTileOffsets(TArray<int32> & OutNumTilesPerLevel,TArray<TArray<FTileDesc>> & OutPartialTileInfo,const FIntPoint & FullTextureResolution,const FIntPoint & TileDimWithBorders,int32 NumMipLevels,int64 PixelSize)
```

[Разбор связанной реализации](symbols-0452.md#sym-451116)

Комментарий исходника

```
To be able to read tiles, especially in cases where tiles vary in sizes, we need to calculate offsets manually
for custom exr files, since we don't write out offsets.
```

<a id="sym-451132"></a>

## FExrReader::OpenExrAndPrepareForPixelReading

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpu.h, строка 92 · prototype

```
bool FExrReader::OpenExrAndPrepareForPixelReading(FString FilePath,const TArray<int32> & NumOffsetsPerLevel)
```

[Разбор связанной реализации](symbols-0452.md#sym-451117)

Комментарий исходника

```
This function is used to open file and keep a handle to it so the file can be read in chunks.
Reading in chunks allows the process of reading to be canceled midway through reading. 
This function reads and discards the header and keeps the pointers to the scanlines or tiles.
```

<a id="sym-451133"></a>

## FExrReader::ReadExrImageChunk

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpu.h, строка 98 · prototype

```
bool FExrReader::ReadExrImageChunk(void * Buffer,int64 ChunkSize)
```

[Разбор связанной реализации](symbols-0452.md#sym-451118)

Комментарий исходника

```
Read a chunk of an Exr file previously open via OpenExrAndPrepareForPixelReading.
The read starts from the last point of file reading.
```

<a id="sym-451134"></a>

## FExrReader::SeekTileWithinFile

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpu.h, строка 103 · prototype

```
bool FExrReader::SeekTileWithinFile(const int32 StartTileIndex,const int32 Level,int64 & OutBufferOffset)
```

[Разбор связанной реализации](symbols-0452.md#sym-451119)

Комментарий исходника

```
Moves to the specified tile position in the file in preparation for reading.
```

<a id="sym-451135"></a>

## FExrReader::GetByteOffsetForTile

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpu.h, строка 108 · prototype

```
bool FExrReader::GetByteOffsetForTile(const int32 TileIndex,const int32 Level,int64 & OutBufferOffset)
```

[Разбор связанной реализации](symbols-0452.md#sym-451120)

Комментарий исходника

```
Gets byte location of the requested tile for the requested mip level.
```

<a id="sym-451136"></a>

## FExrReader::CloseExrFile

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpu.h, строка 114 · prototype

```
bool FExrReader::CloseExrFile()
```

[Разбор связанной реализации](symbols-0452.md#sym-451121)

Комментарий исходника

```
After we have finished reading the file that was open via OpenExrAndPrepareForPixelReading
We need to close it to avoid memory leaks
```

<a id="sym-451137"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpuModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogExrReaderGpu,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-451138"></a>

## FExrReaderGpuModule::StartupModule

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpuModule.h, строка 15 · prototype

```
void FExrReaderGpuModule::StartupModule()
```

[Разбор связанной реализации](symbols-0452.md#sym-451123)

Комментарий исходника

```
IModuleInterface implementation start
```

<a id="sym-451139"></a>

## FExrReaderGpuModule::ShutdownModule

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrReaderGpuModule.h, строка 16 · prototype

```
void FExrReaderGpuModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0452.md#sym-451124)

<a id="sym-451140"></a>

## FExrSwizzleVS::FExrSwizzleVS

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrSwizzlingShader.h, строка 18 · prototype

```
FExrSwizzleVS::FExrSwizzleVS()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451141"></a>

## FExrSwizzleVS::FExrSwizzleVS

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrSwizzlingShader.h, строка 19 · function

```
FExrSwizzleVS::FExrSwizzleVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 19–21

```
20 Инициализирует — : FGlobalShader(Initializer)
21 Пустое тело функции.
```

<a id="sym-451142"></a>

## FExrSwizzlePS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/ImgMedia/Source/ExrReaderGpu/Public/ExrSwizzlingShader.h, строка 28 · prototype

```
FExrSwizzlePS::SHADER_USE_PARAMETER_STRUCT(FExrSwizzlePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-451143"></a>

## FImgMediaTileVisibilityResolver::FImgMediaTileVisibilityResolver

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 18 · prototype

```
FImgMediaTileVisibilityResolver::FImgMediaTileVisibilityResolver()
```

[Разбор связанной реализации](symbols-0452.md#sym-451312)

<a id="sym-451144"></a>

## FImgMediaTileVisibilityResolver::~FImgMediaTileVisibilityResolver

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 21 · prototype

```
FImgMediaTileVisibilityResolver::~FImgMediaTileVisibilityResolver()
```

[Разбор связанной реализации](symbols-0452.md#sym-451313)

Комментарий исходника

```
Unsubscribes from every live provider so a late broadcast cannot reach the dying resolver.
```

<a id="sym-451145"></a>

## FImgMediaTileVisibilityResolver::SetSequenceInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 24 · prototype

```
void FImgMediaTileVisibilityResolver::SetSequenceInfo(const FMediaSequenceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0452.md#sym-451315)

Комментарий исходника

```
Set the sequence (size, tiling, mip count) used when resolving tiles. Invalidates the snapshot.
```

<a id="sym-451146"></a>

## FImgMediaTileVisibilityResolver::GetSequenceInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 27 · prototype

```
FMediaSequenceInfo FImgMediaTileVisibilityResolver::GetSequenceInfo() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451316)

Комментарий исходника

```
Get the current sequence info. Thread-safe.
```

<a id="sym-451147"></a>

## FImgMediaTileVisibilityResolver::RegisterProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 30 · prototype

```
void FImgMediaTileVisibilityResolver::RegisterProvider(TSharedRef<IMediaTileVisibilityProvider> InProvider)
```

[Разбор связанной реализации](symbols-0452.md#sym-451317)

Комментарий исходника

```
Add a provider. Deduplicates against existing weak refs; invalidates the snapshot on success.
```

<a id="sym-451148"></a>

## FImgMediaTileVisibilityResolver::UnregisterProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 33 · prototype

```
void FImgMediaTileVisibilityResolver::UnregisterProvider(const TSharedRef<IMediaTileVisibilityProvider> & InProvider)
```

[Разбор связанной реализации](symbols-0452.md#sym-451319)

Комментарий исходника

```
Remove a provider. Safe to call when not registered; invalidates the snapshot.
```

<a id="sym-451149"></a>

## FImgMediaTileVisibilityResolver::ClearProviders

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 36 · prototype

```
void FImgMediaTileVisibilityResolver::ClearProviders()
```

[Разбор связанной реализации](symbols-0452.md#sym-451321)

Комментарий исходника

```
Drop all registered providers and the cached snapshot.
```

<a id="sym-451150"></a>

## FImgMediaTileVisibilityResolver::NumProviders

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 39 · prototype

```
int32 FImgMediaTileVisibilityResolver::NumProviders() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451322)

Комментарий исходника

```
Count of currently-alive providers (expired weak refs are pruned by this call).
```

<a id="sym-451151"></a>

## FImgMediaTileVisibilityResolver::HasProviders

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 42 · prototype

```
bool FImgMediaTileVisibilityResolver::HasProviders() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451323)

Комментарий исходника

```
True if at least one alive provider is registered.
```

<a id="sym-451152"></a>

## FImgMediaTileVisibilityResolver::InvalidateSnapshot

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 45 · prototype

```
void FImgMediaTileVisibilityResolver::InvalidateSnapshot()
```

[Разбор связанной реализации](symbols-0452.md#sym-451324)

Комментарий исходника

```
Force the next GetSnapshot to rebuild. Called once per frame from FImgMediaLoader::TickFrame.
```

<a id="sym-451153"></a>

## FImgMediaTileVisibilityResolver::GetSnapshot

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 48 · prototype

```
TSharedPtr<FMediaTileVisibilityRequest,ESPMode::ThreadSafe> FImgMediaTileVisibilityResolver::GetSnapshot()
```

[Разбор связанной реализации](symbols-0452.md#sym-451327)

Комментарий исходника

```
Get the merged tile-visibility request, lazily rebuilt if invalidated. Thread-safe.
```

<a id="sym-451154"></a>

## FImgMediaTileVisibilityResolver::GetMinimumMipLevelToUpscale

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 51 · prototype

```
int32 FImgMediaTileVisibilityResolver::GetMinimumMipLevelToUpscale()
```

[Разбор связанной реализации](symbols-0452.md#sym-451328)

Комментарий исходника

```
Convenience: returns the snapshot's MipLevelToUpscale, or -1 if disabled.
```

<a id="sym-451155"></a>

## FImgMediaTileVisibilityResolver::AddVisibilitySnapshotDebugOverlay

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 54 · prototype

```
void FImgMediaTileVisibilityResolver::AddVisibilitySnapshotDebugOverlay()
```

[Разбор связанной реализации](symbols-0452.md#sym-451325)

Комментарий исходника

```
Push the current snapshot's mip list and tile count to the on-screen debug overlay.
```

<a id="sym-451156"></a>

## FImgMediaTileVisibilityResolver::UnsubscribeFromProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Assets/ImgMediaTileVisibilityResolver.h, строка 64 · prototype

```
void FImgMediaTileVisibilityResolver::UnsubscribeFromProvider(FProviderEntry & InOutEntry)
```

[Разбор связанной реализации](symbols-0452.md#sym-451314)

Комментарий исходника

```
Removes the OnInputsChanged subscription if the provider is still alive and clears the handle.
```

<a id="sym-451157"></a>

## FImgMediaLoaderSmartCacheSettings::FImgMediaLoaderSmartCacheSettings

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 42 · function

```
FImgMediaLoaderSmartCacheSettings::FImgMediaLoaderSmartCacheSettings(bool bInIsEnabled,float InTimeToLookAhead)
```

AST · строки 42–46

```
43 Инициализирует — : bIsEnabled(bInIsEnabled) , TimeToLookAhead(InTimeToLookAhead)
45 Пустое тело функции.
```

<a id="sym-451158"></a>

## FImgMediaLoaderBandwidth::FImgMediaLoaderBandwidth

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 62 · prototype

```
FImgMediaLoaderBandwidth::FImgMediaLoaderBandwidth()
```

[Разбор связанной реализации](symbols-0452.md#sym-451413)

Комментарий исходника

```
Constructor.
```

<a id="sym-451159"></a>

## FImgMediaLoaderBandwidth::Update

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 65 · prototype

```
void FImgMediaLoaderBandwidth::Update(const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> & Frame,double WorkTime)
```

[Разбор связанной реализации](symbols-0452.md#sym-451414)

Комментарий исходника

```
Updated calculated current and effective bandwidth numbers.
```

<a id="sym-451160"></a>

## FImgMediaLoaderBandwidth::EmptyCache

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 68 · prototype

```
void FImgMediaLoaderBandwidth::EmptyCache()
```

[Разбор связанной реализации](symbols-0452.md#sym-451415)

Комментарий исходника

```
Empty the read times cache and resets its index.
```

<a id="sym-451161"></a>

## FImgMediaLoader::FImgMediaLoader

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 99 · prototype

```
FImgMediaLoader::FImgMediaLoader(const TSharedRef<FImgMediaScheduler,ESPMode::ThreadSafe> & InScheduler,const TSharedRef<FImgMediaGlobalCache,ESPMode::ThreadSafe> & InGlobalCache,const TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> & InSourceColorSettings,bool bInFillGapsInSequence,const FString & InLayerName,const FImgMediaLoaderSmartCacheSettings & InSmartCacheSettings,IMediaEventSink * InEventSink=nullptr,const FGuid & InPlayerGuid=FGuid ())
```

[Разбор связанной реализации](symbols-0452.md#sym-451416)

Комментарий исходника

```
Create and initialize a new instance.

@param InScheduler               The scheduler for image loading.
@param InGlobalCache             The global frame cache shared across loaders.
@param InSourceColorSettings     Color space and encoding overrides for the source, or null for defaults.
@param bInFillGapsInSequence     If true, gaps in the image sequence are filled with blank frames.
@param InLayerName               EXR layer to select. Empty string reads the default (un-prefixed) channels.
@param InSmartCacheSettings      Settings controlling the smart cache pre-fetching behavior.
@param InEventSink               Optional event sink for Internal_RequestVideoSampleRefresh; the
                                 caller owns the sink and must keep it alive. Null disables.
@param InPlayerGuid              Player's identifier (same value lives on FMediaPlayerFacade and FImgMediaPlayer);
                                 used in log lines for cross-layer correlation. Defaults to an empty GUID.
```

<a id="sym-451162"></a>

## FImgMediaLoader::~FImgMediaLoader

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 109 · prototype

```
FImgMediaLoader::~FImgMediaLoader()
```

[Разбор связанной реализации](symbols-0452.md#sym-451417)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-451163"></a>

## FImgMediaLoader::TickFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 117 · prototype

```
void FImgMediaLoader::TickFrame()
```

[Разбор связанной реализации](symbols-0452.md#sym-451418)

Комментарий исходника

```
Per-frame tick driven from FImgMediaPlayer::TickInput. Invalidates the
tile-visibility snapshot so the next frame's first worker rebuilds it,
and (when enabled) draws the debug overlay for the previous frame's
snapshot. Called on the game thread, bounded by the player's lifetime.
```

<a id="sym-451164"></a>

## FImgMediaLoader::GetBitRate

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 128 · prototype

```
uint64 FImgMediaLoader::GetBitRate() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451419)

Комментарий исходника

```
Get the data bit rate of the video frames.

@return Data rate (in bits per second).
```

<a id="sym-451165"></a>

## FImgMediaLoader::GetCurrentBandwidth

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 132 · function

```
float FImgMediaLoader::GetCurrentBandwidth() const
```

AST · строки 132–132

```
132 Возвращает Bandwidth.Current
```

<a id="sym-451166"></a>

## FImgMediaLoader::GetEffectiveBandwidth

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 134 · function

```
float FImgMediaLoader::GetEffectiveBandwidth() const
```

AST · строки 134–134

```
134 Возвращает Bandwidth.Effective
```

<a id="sym-451167"></a>

## FImgMediaLoader::GetRequiredBandwidth

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 136 · function

```
float FImgMediaLoader::GetRequiredBandwidth() const
```

AST · строки 136–136

```
136 Возвращает Bandwidth.Required
```

<a id="sym-451168"></a>

## FImgMediaLoader::GetBusyTimeRanges

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 146 · prototype

```
void FImgMediaLoader::GetBusyTimeRanges(TRangeSet<FTimespan> & OutRangeSet) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451420)

Комментарий исходника

```
Get the time ranges of frames that are being loaded right now.

@param OutRangeSet Will contain the set of time ranges.
@return true on success, false otherwise.
@see GetCompletedTimeRanges, GetPendingTimeRanges
```

<a id="sym-451169"></a>

## FImgMediaLoader::GetCompletedTimeRanges

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 155 · prototype

```
void FImgMediaLoader::GetCompletedTimeRanges(TRangeSet<FTimespan> & OutRangeSet) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451421)

Комментарий исходника

```
Get the time ranges of frames that are are already loaded.

@param OutRangeSet Will contain the set of time ranges.
@return true on success, false otherwise.
@see GetBusyTimeRanges, GetPendingTimeRanges
```

<a id="sym-451170"></a>

## FImgMediaLoader::GetInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 163 · function

```
const FString & FImgMediaLoader::GetInfo() const
```

Границы Ctags · строки 163–166

```
165 Возвращает Info
```

<a id="sym-451171"></a>

## FImgMediaLoader::Seek

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 171 · prototype

```
void FImgMediaLoader::Seek(const FMediaTimeStamp & SeekTarget,bool bReverse)
```

[Разбор связанной реализации](symbols-0452.md#sym-451428)

Комментарий исходника

```
Notify loader out a seek
```

<a id="sym-451172"></a>

## FImgMediaLoader::FetchBestVideoSampleForTimeRange

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 182 · prototype

```
IMediaSamples::EFetchBestSampleResult FImgMediaLoader::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bIsLoopingEnabled,float PlayRate)
```

[Разбор связанной реализации](symbols-0452.md#sym-451430)

Комментарий исходника

```
Tries to get the best sample for a given time range.

@param TimeRange is the range to check for.
@param OutSample will be filled in with the sample if found.
@param bIsLoopingEnabled True if we can loop.
@param PlayRate How fast we are playing.
@return Return code indicating status (ok, unsupported, no sample)
```

<a id="sym-451173"></a>

## FImgMediaLoader::PeekVideoSampleTime

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 193 · prototype

```
bool FImgMediaLoader::PeekVideoSampleTime(FMediaTimeStamp & TimeStamp,bool bIsLoopingEnabled,float PlayRate,const FTimespan & CurrentTime)
```

[Разбор связанной реализации](symbols-0452.md#sym-451431)

Комментарий исходника

```
Checks to see if a sample is available at the specificed time.

@param TimeStamp Will be filled in with the time stamp of the sample if a sample is found.
@param bIsLoopingEnabled True if we can loop.
@param PlayRate How fast we are playing.
@param CurrentTime Time to get a sample for.
@return True if a sample is available.
```

<a id="sym-451174"></a>

## FImgMediaLoader::DiscardVideoSamples

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 198 · prototype

```
bool FImgMediaLoader::DiscardVideoSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bIsLoopingEnabled,float PlayRate)
```

[Разбор связанной реализации](symbols-0452.md#sym-451429)

Комментарий исходника

```
Discard any samples in the given range from the output "queue" (logically)
```

<a id="sym-451175"></a>

## FImgMediaLoader::GetPendingTimeRanges

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 207 · prototype

```
void FImgMediaLoader::GetPendingTimeRanges(TRangeSet<FTimespan> & OutRangeSet) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451434)

Комментарий исходника

```
Get the time ranges of frames that are pending to be loaded.

@param OutRangeSet Will contain the set of time ranges.
@return true on success, false otherwise.
@see GetBusyTimeRanges, GetCompletedTimeRanges
```

<a id="sym-451176"></a>

## FImgMediaLoader::IsReaderValid

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 213 · function

```
bool FImgMediaLoader::IsReaderValid() const
```

Возвращает результат Reader.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает Reader.IsValid()
```

<a id="sym-451177"></a>

## FImgMediaLoader::GetReader

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 223 · function

```
TSharedRef<IImgMediaReader,ESPMode::ThreadSafe> FImgMediaLoader::GetReader() const
```

Возвращает результат Reader.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает Reader.ToSharedRef()
```

<a id="sym-451178"></a>

## FImgMediaLoader::GetTileVisibilityResolver

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 234 · function

```
const TSharedPtr<FImgMediaTileVisibilityResolver,ESPMode::ThreadSafe> & FImgMediaLoader::GetTileVisibilityResolver() const
```

Границы Ctags · строки 234–237

```
236 Возвращает TileVisibilityResolver
```

<a id="sym-451179"></a>

## FImgMediaLoader::GetPlayerGuid

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 240 · function

```
const FGuid & FImgMediaLoader::GetPlayerGuid() const
```

Границы Ctags · строки 240–240

```
240 Возвращает PlayerGuid
```

<a id="sym-451180"></a>

## FImgMediaLoader::GetSequenceDim

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 253 · function

```
const FIntPoint & FImgMediaLoader::GetSequenceDim() const
```

Границы Ctags · строки 253–256

```
255 Возвращает SequenceDim
```

<a id="sym-451181"></a>

## FImgMediaLoader::GetSequenceDuration

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 264 · function

```
FTimespan FImgMediaLoader::GetSequenceDuration() const
```

AST · строки 264–267

```
266 Возвращает SequenceDuration
```

<a id="sym-451182"></a>

## FImgMediaLoader::GetSequenceFrameRate

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 279 · function

```
FFrameRate FImgMediaLoader::GetSequenceFrameRate() const
```

AST · строки 279–282

```
281 Возвращает SequenceFrameRate
```

<a id="sym-451183"></a>

## FImgMediaLoader::GetImagePath

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 291 · prototype

```
const FString & FImgMediaLoader::GetImagePath(int32 FrameNumber,int32 MipLevel) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451422)

Комментарий исходника

```
Get the path to images in the sequence.

@param FrameNumber Frame to get.
@param MipLevel Mip level to get.
@return Returns path and filename of image.
```

<a id="sym-451184"></a>

## FImgMediaLoader::GetLayerName

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 294 · function

```
const FString & FImgMediaLoader::GetLayerName() const
```

Границы Ctags · строки 294–294

```
294 Возвращает LayerName
```

<a id="sym-451185"></a>

## FImgMediaLoader::GetNumMipLevels

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 299 · function

```
int32 FImgMediaLoader::GetNumMipLevels() const
```

AST · строки 299–302

```
301 Возвращает NumMipLevels
```

<a id="sym-451186"></a>

## FImgMediaLoader::GetNumBytesPerPixel

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 307 · function

```
SIZE_T FImgMediaLoader::GetNumBytesPerPixel() const
```

AST · строки 307–310

```
309 Возвращает NumBytesPerPixel
```

<a id="sym-451187"></a>

## FImgMediaLoader::GetMinimumLevelToUpscale

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 315 · function

```
int32 FImgMediaLoader::GetMinimumLevelToUpscale() const
```

AST · строки 315–318

```
317 Возвращает MinimumMipLevelToUpscale
```

<a id="sym-451188"></a>

## FImgMediaLoader::MipsInSeparateFiles

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 323 · function

```
bool FImgMediaLoader::MipsInSeparateFiles() const
```

AST · строки 323–326

```
325 Возвращает ImagePaths.Num() > 1
```

<a id="sym-451189"></a>

## FImgMediaLoader::GetNumImages

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 333 · function

```
int32 FImgMediaLoader::GetNumImages() const
```

AST · строки 333–340

```
335 Если (bIsContainerFile)
337   Возвращает NumContainerFrames
339 Возвращает ImagePaths.Num() > 0 ? ImagePaths[0].Num() : 0
```

<a id="sym-451190"></a>

## FImgMediaLoader::IsContainerFile

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 343 · function

```
bool FImgMediaLoader::IsContainerFile() const
```

AST · строки 343–346

```
345 Возвращает bIsContainerFile
```

<a id="sym-451191"></a>

## FImgMediaLoader::GetNumTilesX

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 351 · function

```
int32 FImgMediaLoader::GetNumTilesX() const
```

AST · строки 351–354

```
353 Возвращает TilingDescription.TileNum.X
```

<a id="sym-451192"></a>

## FImgMediaLoader::GetNumTilesY

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 359 · function

```
int32 FImgMediaLoader::GetNumTilesY() const
```

AST · строки 359–362

```
361 Возвращает TilingDescription.TileNum.Y
```

<a id="sym-451193"></a>

## FImgMediaLoader::IsTiled

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 364 · function

```
bool FImgMediaLoader::IsTiled() const
```

AST · строки 364–367

```
366 Возвращает (TilingDescription.TileNum.X > 1) || (TilingDescription.TileNum.Y > 1)
```

<a id="sym-451194"></a>

## FImgMediaLoader::GetWork

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 376 · prototype

```
IQueuedWork * FImgMediaLoader::GetWork()
```

[Разбор связанной реализации](symbols-0452.md#sym-451435)

Комментарий исходника

```
Get the next work item.

This method is called by the scheduler.

@return The work item, or nullptr if no work is available.
```

<a id="sym-451195"></a>

## FImgMediaLoader::Initialize

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 387 · prototype

```
void FImgMediaLoader::Initialize(const FString & SequencePath,const FFrameRate & FrameRateOverride,bool Loop,bool bIsSequencerEnvironment)
```

[Разбор связанной реализации](symbols-0452.md#sym-451437)

Комментарий исходника

```
Initialize the image sequence loader.

@param SequencePath Path to the image sequence.
@param FrameRateOverride The frame rate to use (0/0 = do not override).
@param Loop Whether the cache should loop around.
@param bIsSequencerEnvironment Whether image sequence playback comes from sequencer, to decide on warmup behavior.
@see IsInitialized
```

<a id="sym-451196"></a>

## FImgMediaLoader::IsInitialized

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 395 · function

```
bool FImgMediaLoader::IsInitialized() const
```

AST · строки 395–398

```
397 Возвращает Initialized
```

<a id="sym-451197"></a>

## FImgMediaLoader::NotifyWorkComplete

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 408 · prototype

```
void FImgMediaLoader::NotifyWorkComplete(FImgMediaLoaderWork & CompletedWork,int32 JobID,int32 FrameNumber,const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> & Frame,float WorkTime)
```

[Разбор связанной реализации](symbols-0452.md#sym-451452)

Комментарий исходника

```
Notify the loader that a work item completed.

@param CompletedWork The work item that completed.
@param FrameNumber Number of the frame that was read.
@param Frame The frame that was read, or nullptr if reading failed.
@param WorkTime How long to read this frame (in seconds).
```

<a id="sym-451198"></a>

## FImgMediaLoader::RequestFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 419 · prototype

```
bool FImgMediaLoader::RequestFrame(FTimespan Time,float PlayRate,bool Loop)
```

[Разбор связанной реализации](symbols-0452.md#sym-451438)

Комментарий исходника

```
Asynchronously request the image frame at the specified time.

@param Time The time of the image frame to request (relative to the beginning of the sequence).
@param PlayRate The current play rate (used by the look-ahead logic).
@param Loop Whether the cache should loop around.
@return bool if the frame will be loaded, false otherwise.
```

<a id="sym-451199"></a>

## FImgMediaLoader::Flush

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 424 · prototype

```
void FImgMediaLoader::Flush()
```

[Разбор связанной реализации](symbols-0452.md#sym-451427)

Комментарий исходника

```
Flush state if queue emulation
```

<a id="sym-451200"></a>

## FImgMediaLoader::SetIsPlaybackBlocking

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 429 · prototype

```
void FImgMediaLoader::SetIsPlaybackBlocking(bool bIsBlocking)
```

[Разбор связанной реализации](symbols-0452.md#sym-451425)

Комментарий исходника

```
Tell the loader if playback is blocking.
```

<a id="sym-451201"></a>

## FImgMediaLoader::SetIsPaused

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 432 · prototype

```
void FImgMediaLoader::SetIsPaused(bool bInIsPaused)
```

[Разбор связанной реализации](symbols-0452.md#sym-451426)

Комментарий исходника

```
Mirror the owning player's paused state into the loader; used by Update / IsCachedFrameInRange.
```

<a id="sym-451202"></a>

## FImgMediaLoader::IsFrameFirst

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 435 · prototype

```
bool FImgMediaLoader::IsFrameFirst(const FTimespan & TimeStamp) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451432)

Комментарий исходника

```
Query if time represents last first frame or before
```

<a id="sym-451203"></a>

## FImgMediaLoader::IsFrameLast

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 438 · prototype

```
bool FImgMediaLoader::IsFrameLast(const FTimespan & TimeStamp) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451433)

Комментарий исходника

```
Query if time represents last last frame or later
```

<a id="sym-451204"></a>

## FImgMediaLoader::GetSourceColorSettings

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 443 · function

```
TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> FImgMediaLoader::GetSourceColorSettings() const
```

AST · строки 443–443

```
443 Возвращает SourceColorSettings
```

<a id="sym-451205"></a>

## FImgMediaLoader::FFrameNumberJobInfo::FFrameNumberJobInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 448 · prototype

```
FImgMediaLoader::FFrameNumberJobInfo::FFrameNumberJobInfo()
```

Явное объявление · строки 448–448

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451206"></a>

## FImgMediaLoader::FFrameNumberJobInfo::FFrameNumberJobInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 449 · function

```
FImgMediaLoader::FFrameNumberJobInfo::FFrameNumberJobInfo(int32 InFrame,int32 InJobID)
```

AST · строки 449–449

```
449 Инициализирует — : Frame(InFrame), JobID(InJobID)
449 Пустое тело функции.
```

<a id="sym-451207"></a>

## FImgMediaLoader::FFrameNumberJobInfo::operator ==

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 453 · function

```
bool FImgMediaLoader::FFrameNumberJobInfo::operator ==(const FFrameNumberJobInfo & Other) const
```

AST · строки 453–453

```
453 Возвращает JobID == Other.JobID && Frame == Other.Frame
```

<a id="sym-451208"></a>

## FImgMediaLoader::FrameNumbersToTimeRanges

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 462 · prototype

```
void FImgMediaLoader::FrameNumbersToTimeRanges(const TArray<int32> & FrameNumbers,TRangeSet<FTimespan> & OutRangeSet) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451441)

Комментарий исходника

```
Convert a collection of frame numbers to corresponding time ranges.

@param FrameNumbers The frame numbers to convert.
@param OutRangeSet Will contain the time ranges.
```

<a id="sym-451209"></a>

## FImgMediaLoader::FrameNumberToTime

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 471 · prototype

```
FTimespan FImgMediaLoader::FrameNumberToTime(uint32 FrameNumber) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451448)

Комментарий исходника

```
Get the play head time corresponding to the specified frame number.

@param FrameNumber The frame number.
@return The corresponding time.
@see TimeToFrameNumber
```

<a id="sym-451210"></a>

## FImgMediaLoader::LoadSequence

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 482 · prototype

```
bool FImgMediaLoader::LoadSequence(const FString & SequencePath,const FFrameRate & FrameRateOverride,bool Loop,FImgMediaFrameInfo & OutFirstFrameInfo)
```

[Разбор связанной реализации](symbols-0452.md#sym-451442)

Комментарий исходника

```
Initialize the image sequence loader.

@param SequencePath Path to the image sequence.
@param FrameRateOverride The frame rate to use (0/0 = do not override).
@param Loop Whether the cache should loop around.
@param OutFirstFrameInfo Sequence information based on its first frame.
@return True when loading succeeds.
```

<a id="sym-451211"></a>

## FImgMediaLoader::WarmupSequence

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 491 · prototype

```
void FImgMediaLoader::WarmupSequence(const FImgMediaFrameInfo & InFirstFrameInfo,bool Loop,bool bIsSequencerEnvironment)
```

[Разбор связанной реализации](symbols-0452.md#sym-451443)

Комментарий исходника

```
Warms up the player and start issuing requests from the start of the sequence.

@param InFirstFrameInfo Sequence information based on its first frame.
@param Loop Whether the cache should loop around.
@param bIsSequencerEnvironment Whether image sequence playback comes from sequencer.
```

<a id="sym-451212"></a>

## FImgMediaLoader::FindFiles

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 499 · prototype

```
void FImgMediaLoader::FindFiles(const FString & SequencePath,TArray<FString> & OutputPaths)
```

[Разбор связанной реализации](symbols-0452.md#sym-451444)

Комментарий исходника

```
Finds all the files in a directory and gets their path.

@param SequencePath Directory to look in.
@param OutputPaths File paths will be added to this.
```

<a id="sym-451213"></a>

## FImgMediaLoader::FindMips

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 521 · prototype

```
void FImgMediaLoader::FindMips(const FString & SequencePath)
```

[Разбор связанной реализации](symbols-0452.md#sym-451445)

Комментарий исходника

```
Finds the mip map files for this sequence (if any).

Typically with non mips, a single directory holds all the files of a single sequence.

With mip maps, a directory will hold all the files of a single sequence of a specific mip level.
The naming convention is for the directory name to end in _<SIZE>.
  SIZE does not need to be a power of 2.
  Each subsequent level should have SIZE be half of the level preceeding it.
  If SIZE does not divide evenly by 2, then round down.
The part of the name preceding _<SIZE> should be the same for all mip levels.
All mip levels of the same sequence should be in the same location
E.g. /Sequence/Seq_256/, /Sequence/Seq_128/, /Sequence/Seq_64/, etc.

FindMips will look for mip levels that are the at the level of SequencePath and below.
E.g. if SequencePath is Seq_1024, then FindMips will look for Seq_1024, Seq_512, etc
and will NOT look for Seq_2048 even if it is present.

@param SequencePath Directory of sequence.
```

<a id="sym-451214"></a>

## FImgMediaLoader::TimeToFrameNumber

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 530 · prototype

```
uint32 FImgMediaLoader::TimeToFrameNumber(FTimespan Time) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451447)

Комментарий исходника

```
Get the frame number corresponding to the specified play head time.

@param Time The play head time.
@return The corresponding frame number, or INDEX_NONE.
@see FrameNumberToTime
```

<a id="sym-451215"></a>

## FImgMediaLoader::TimeToFrameNumberUnbound

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 539 · prototype

```
int64 FImgMediaLoader::TimeToFrameNumberUnbound(FTimespan Time) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451449)

Комментарий исходника

```
Get the frame number corresponding to the specified play head time without any checks for media range bounds.

@param Time The play head time.
@return The corresponding frame number, or INDEX_NONE.
@see FrameNumberToTime
```

<a id="sym-451216"></a>

## FImgMediaLoader::Update

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 548 · prototype

```
void FImgMediaLoader::Update(int32 PlayHeadFrame,float PlayRate,bool Loop)
```

[Разбор связанной реализации](symbols-0452.md#sym-451450)

Комментарий исходника

```
Update the loader based on the current play position.

@param PlayHeadFrame Current play head frame number.
@param PlayRate Current play rate.
@param Loop Whether the cache should loop around.
```

<a id="sym-451217"></a>

## FImgMediaLoader::TryAddEmptyFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 556 · prototype

```
bool FImgMediaLoader::TryAddEmptyFrame(int32 FrameNumber)
```

[Разбор связанной реализации](symbols-0452.md#sym-451451)

Комментарий исходника

```
Adds an empty frame to the cache if no frame is present at the specified number.

@param FrameNumber Frame number to add.
@return True if the frame was added
```

<a id="sym-451218"></a>

## FImgMediaLoader::AddFrameToCache

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 564 · prototype

```
void FImgMediaLoader::AddFrameToCache(int32 FrameNumber,const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> & Frame)
```

[Разбор связанной реализации](symbols-0452.md#sym-451453)

Комментарий исходника

```
Adds a frame to the cache.

@param FrameNumber Number of frame to add.
@param Frame Frame information to add.
```

<a id="sym-451219"></a>

## FImgMediaLoader::GetDesiredMipTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 572 · prototype

```
void FImgMediaLoader::GetDesiredMipTiles(int32 FrameIndex,TMap<int32,FMediaTileSelection> & OutMipsAndTiles) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451454)

Комментарий исходника

```
Get what mip level and tiles we should be using for a given frame.

@param FrameIndex Frame to get mip level for.
@param OutMipsAndTiles Will be filled in with what tiles are actually needed.
```

<a id="sym-451220"></a>

## FImgMediaLoader::GetDesiredMinimumMipLevelToUpscale

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 579 · prototype

```
int32 FImgMediaLoader::GetDesiredMinimumMipLevelToUpscale() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451455)

Комментарий исходника

```
Get what mip level supporting readers should upscale.

@return minimum mip level to upscale.
```

<a id="sym-451221"></a>

## FImgMediaLoader::ModuloTime

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 585 · prototype

```
FTimespan FImgMediaLoader::ModuloTime(FTimespan Time) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451456)

Комментарий исходника

```
*
Modulos the time so that it is between 0 and SequenceDuration.
Handles negative numbers appropriately.
```

<a id="sym-451222"></a>

## FImgMediaLoader::GetNumberAtEndOfString

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 598 · prototype

```
bool FImgMediaLoader::GetNumberAtEndOfString(int32 & Number,const FString & String,const FString & Extension) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451457)

Комментарий исходника

```
Helper function to get the number at the end of a string.

The number does not have to be at the very end,
e.g. test1.exr will get 1.

@param Number Will be set to the number found if one is found.
@param String String to search.
@param Extension If the filename has an extension, it will be ignored (in case there is a number in the extension).
@return True if it found a number.
```

<a id="sym-451223"></a>

## FImgMediaLoader::GetSkipFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 611 · prototype

```
int32 FImgMediaLoader::GetSkipFrame(int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451458)

Комментарий исходника

```
Convert FrameIndex to a frame that fits with our skipping logic.
E.g. if SkipFramesLevel is 2, then this will return frames 4 frames apart.
E.g. FrameIndex	Return value
	0			3
	1			3
	2			3
	3			3
	4			7
	5			7
```

<a id="sym-451224"></a>

## FImgMediaLoader::UpdateBandwidthThrottling

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 616 · prototype

```
void FImgMediaLoader::UpdateBandwidthThrottling()
```

[Разбор связанной реализации](symbols-0452.md#sym-451459)

Комментарий исходника

```
Updates how we throttle bandwidth depending on current settings.
```

<a id="sym-451225"></a>

## FImgMediaLoader::GetCachedFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 621 · prototype

```
const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> * FImgMediaLoader::GetCachedFrame(int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0452.md#sym-451460)

Комментарий исходника

```
Get frame from either the local or global cache, nullptr if not found.
```

<a id="sym-451226"></a>

## FImgMediaLoader::ResetFetchLogic

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 626 · prototype

```
void FImgMediaLoader::ResetFetchLogic()
```

[Разбор связанной реализации](symbols-0452.md#sym-451423)

Комментарий исходника

```
Reset "queued fetch" related state used to emulate player output queue behavior
```

<a id="sym-451227"></a>

## FImgMediaLoader::HasMipsOrTilesEnabled

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 631 · prototype

```
bool FImgMediaLoader::HasMipsOrTilesEnabled() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451424)

Комментарий исходника

```
Check whether the current sequence has valid mip levels or tiles, and a valid mip map info object.
```

<a id="sym-451228"></a>

## FImgMediaLoader::RequestFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 715 · prototype

```
bool FImgMediaLoader::RequestFrame(int32 FrameNumber,float PlayRate,bool Loop)
```

[Разбор связанной реализации](symbols-0452.md#sym-451439)

<a id="sym-451229"></a>

## FImgMediaLoader::HandleGlobalCacheFrameEviction

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Loader/ImgMediaLoader.h, строка 718 · prototype

```
void FImgMediaLoader::HandleGlobalCacheFrameEviction()
```

[Разбор связанной реализации](symbols-0452.md#sym-451440)

Комментарий исходника

```
When using a global cache, handles the case when the last requested frame might have been evicted.
```

<a id="sym-451230"></a>

## FImgMediaPlayer::FImgMediaPlayer

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 46 · prototype

```
FImgMediaPlayer::FImgMediaPlayer(IMediaEventSink & InEventSink,const TSharedRef<FImgMediaScheduler,ESPMode::ThreadSafe> & InScheduler,const TSharedRef<FImgMediaGlobalCache,ESPMode::ThreadSafe> & InGlobalCache)
```

[Разбор связанной реализации](symbols-0452.md#sym-451476)

Комментарий исходника

```
Create and initialize a new instance.

@param InEventSink The object that receives media events from this player.
@param InScheduler The image loading scheduler to use.
@param InGlobalCache Optional global cache to use for this player.
```

<a id="sym-451231"></a>

## FImgMediaPlayer::GetLoader

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 53 · function

```
TSharedPtr<FImgMediaLoader,ESPMode::ThreadSafe> FImgMediaPlayer::GetLoader()
```

AST · строки 53–53

```
53 Возвращает Loader
```

<a id="sym-451232"></a>

## FImgMediaPlayer::Close

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 56 · prototype

```
void FImgMediaPlayer::Close()
```

[Разбор связанной реализации](symbols-0452.md#sym-451478)

Комментарий исходника

```
~ Begin IMediaPlayer
```

<a id="sym-451233"></a>

## FImgMediaPlayer::GetCache

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 57 · prototype

```
IMediaCache & FImgMediaPlayer::GetCache()
```

[Разбор связанной реализации](symbols-0452.md#sym-451479)

<a id="sym-451234"></a>

## FImgMediaPlayer::GetControls

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 58 · prototype

```
IMediaControls & FImgMediaPlayer::GetControls()
```

[Разбор связанной реализации](symbols-0452.md#sym-451480)

<a id="sym-451235"></a>

## FImgMediaPlayer::GetInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 59 · prototype

```
FString FImgMediaPlayer::GetInfo() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451481)

<a id="sym-451236"></a>

## FImgMediaPlayer::GetMediaInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 60 · prototype

```
FVariant FImgMediaPlayer::GetMediaInfo(FName InfoName) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451482)

<a id="sym-451237"></a>

## FImgMediaPlayer::GetPlayerPluginGUID

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 61 · prototype

```
FGuid FImgMediaPlayer::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451483)

<a id="sym-451238"></a>

## FImgMediaPlayer::GetSamples

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 62 · prototype

```
IMediaSamples & FImgMediaPlayer::GetSamples()
```

[Разбор связанной реализации](symbols-0452.md#sym-451484)

<a id="sym-451239"></a>

## FImgMediaPlayer::GetStats

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 63 · prototype

```
FString FImgMediaPlayer::GetStats() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451485)

<a id="sym-451240"></a>

## FImgMediaPlayer::GetTracks

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 64 · prototype

```
IMediaTracks & FImgMediaPlayer::GetTracks()
```

[Разбор связанной реализации](symbols-0452.md#sym-451486)

<a id="sym-451241"></a>

## FImgMediaPlayer::GetUrl

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 65 · prototype

```
UE_API FString FImgMediaPlayer::GetUrl() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451487)

<a id="sym-451242"></a>

## FImgMediaPlayer::GetView

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 66 · prototype

```
IMediaView & FImgMediaPlayer::GetView()
```

[Разбор связанной реализации](symbols-0452.md#sym-451488)

<a id="sym-451243"></a>

## FImgMediaPlayer::Open

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 67 · prototype

```
bool FImgMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0452.md#sym-451489)

<a id="sym-451244"></a>

## FImgMediaPlayer::Open

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 68 · prototype

```
bool FImgMediaPlayer::Open(const FString & Url,const IMediaOptions * Options,const FMediaPlayerOptions * PlayerOptions)
```

[Разбор связанной реализации](symbols-0452.md#sym-451490)

<a id="sym-451245"></a>

## FImgMediaPlayer::Open

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 69 · prototype

```
bool FImgMediaPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0452.md#sym-451497)

<a id="sym-451246"></a>

## FImgMediaPlayer::SetGuid

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 70 · function

```
void FImgMediaPlayer::SetGuid(const FGuid & Guid)
```

Выполняет присваивание PlayerGuid из Guid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в PlayerGuid значение Guid
```

<a id="sym-451247"></a>

## FImgMediaPlayer::TickInput

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 71 · prototype

```
void FImgMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-0452.md#sym-451498)

<a id="sym-451248"></a>

## FImgMediaPlayer::FlushOnSeekStarted

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 72 · prototype

```
bool FImgMediaPlayer::FlushOnSeekStarted() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451499)

<a id="sym-451249"></a>

## FImgMediaPlayer::FlushOnSeekCompleted

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 73 · prototype

```
bool FImgMediaPlayer::FlushOnSeekCompleted() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451500)

<a id="sym-451250"></a>

## FImgMediaPlayer::GetPlayerFeatureFlag

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 74 · prototype

```
bool FImgMediaPlayer::GetPlayerFeatureFlag(EFeatureFlag flag) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451501)

<a id="sym-451251"></a>

## FImgMediaPlayer::RecordSourceOpenedEvent

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 77 · prototype

```
void FImgMediaPlayer::RecordSourceOpenedEvent() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451502)

<a id="sym-451252"></a>

## FImgMediaPlayer::ShouldAutoRecordSourceOpenedEvent

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 78 · function

```
bool FImgMediaPlayer::ShouldAutoRecordSourceOpenedEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-451253"></a>

## FImgMediaPlayer::GetPlayerGuid

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 83 · function

```
const FGuid & FImgMediaPlayer::GetPlayerGuid() const
```

Границы Ctags · строки 83–83

```
83 Возвращает PlayerGuid
```

<a id="sym-451254"></a>

## FImgMediaPlayer::IsInitialized

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 91 · prototype

```
bool FImgMediaPlayer::IsInitialized() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451503)

Комментарий исходника

```
Check whether this player is initialized.

@return true if initialized, false otherwise.
```

<a id="sym-451255"></a>

## FImgMediaPlayer::QueryCacheState

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 95 · prototype

```
bool FImgMediaPlayer::QueryCacheState(EMediaCacheState State,TRangeSet<FTimespan> & OutTimeRanges) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451504)

Комментарий исходника

```
~ Begin IMediaCache
```

<a id="sym-451256"></a>

## FImgMediaPlayer::CanControl

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 99 · prototype

```
bool FImgMediaPlayer::CanControl(EMediaControl Control) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451505)

Комментарий исходника

```
~ Begin IMediaControls
```

<a id="sym-451257"></a>

## FImgMediaPlayer::GetDuration

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 100 · prototype

```
FTimespan FImgMediaPlayer::GetDuration() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451506)

<a id="sym-451258"></a>

## FImgMediaPlayer::GetRate

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 101 · prototype

```
float FImgMediaPlayer::GetRate() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451507)

<a id="sym-451259"></a>

## FImgMediaPlayer::GetState

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 102 · prototype

```
EMediaState FImgMediaPlayer::GetState() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451508)

<a id="sym-451260"></a>

## FImgMediaPlayer::GetStatus

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 103 · prototype

```
EMediaStatus FImgMediaPlayer::GetStatus() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451509)

<a id="sym-451261"></a>

## FImgMediaPlayer::GetSupportedRates

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 104 · prototype

```
TRangeSet<float> FImgMediaPlayer::GetSupportedRates(EMediaRateThinning Thinning) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451510)

<a id="sym-451262"></a>

## FImgMediaPlayer::GetTime

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 105 · prototype

```
FTimespan FImgMediaPlayer::GetTime() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451511)

<a id="sym-451263"></a>

## FImgMediaPlayer::IsLooping

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 106 · prototype

```
bool FImgMediaPlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451512)

<a id="sym-451264"></a>

## FImgMediaPlayer::Seek

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 107 · function

```
bool FImgMediaPlayer::Seek(const FTimespan & Time)
```

AST · строки 107–108

```
108 Вызывает check(!"You have to call the override with additional options!")
108 Возвращает false
```

<a id="sym-451265"></a>

## FImgMediaPlayer::Seek

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 109 · prototype

```
bool FImgMediaPlayer::Seek(const FTimespan & InNewTime,const FMediaSeekParams & InAdditionalParams)
```

[Разбор связанной реализации](symbols-0452.md#sym-451513)

<a id="sym-451266"></a>

## FImgMediaPlayer::SetLooping

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 110 · prototype

```
bool FImgMediaPlayer::SetLooping(bool Looping)
```

[Разбор связанной реализации](symbols-0452.md#sym-451514)

<a id="sym-451267"></a>

## FImgMediaPlayer::SetRate

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 111 · prototype

```
bool FImgMediaPlayer::SetRate(float Rate)
```

[Разбор связанной реализации](symbols-0452.md#sym-451515)

<a id="sym-451268"></a>

## FImgMediaPlayer::SetBlockingPlaybackHint

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 112 · prototype

```
void FImgMediaPlayer::SetBlockingPlaybackHint(bool bFacadeWillUseBlockingPlayback)
```

[Разбор связанной реализации](symbols-0452.md#sym-451516)

<a id="sym-451269"></a>

## FImgMediaPlayer::FetchVideo

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 116 · prototype

```
bool FImgMediaPlayer::FetchVideo(TRange<FTimespan> TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample)
```

[Разбор связанной реализации](symbols-0452.md#sym-451517)

Комментарий исходника

```
~ Begin IMediaSamples
```

<a id="sym-451270"></a>

## FImgMediaPlayer::FlushSamples

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 117 · prototype

```
void FImgMediaPlayer::FlushSamples()
```

[Разбор связанной реализации](symbols-0452.md#sym-451518)

<a id="sym-451271"></a>

## FImgMediaPlayer::SetMinExpectedNextSequenceIndex

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 118 · prototype

```
void FImgMediaPlayer::SetMinExpectedNextSequenceIndex(TOptional<int32> InNextSequenceIndex)
```

[Разбор связанной реализации](symbols-0452.md#sym-451520)

<a id="sym-451272"></a>

## FImgMediaPlayer::FetchBestVideoSampleForTimeRange

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 119 · prototype

```
EFetchBestSampleResult FImgMediaPlayer::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bReverse,bool bConsistentResult)
```

[Разбор связанной реализации](symbols-0452.md#sym-451521)

<a id="sym-451273"></a>

## FImgMediaPlayer::PeekVideoSampleTime

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 120 · prototype

```
bool FImgMediaPlayer::PeekVideoSampleTime(FMediaTimeStamp & TimeStamp)
```

[Разбор связанной реализации](symbols-0452.md#sym-451522)

<a id="sym-451274"></a>

## FImgMediaPlayer::DiscardVideoSamples

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 121 · prototype

```
bool FImgMediaPlayer::DiscardVideoSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

[Разбор связанной реализации](symbols-0452.md#sym-451519)

<a id="sym-451275"></a>

## FImgMediaPlayer::GetAudioTrackFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 125 · prototype

```
bool FImgMediaPlayer::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451523)

Комментарий исходника

```
~ Begin IMediaTracks
```

<a id="sym-451276"></a>

## FImgMediaPlayer::GetNumTracks

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 126 · prototype

```
int32 FImgMediaPlayer::GetNumTracks(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451524)

<a id="sym-451277"></a>

## FImgMediaPlayer::GetNumTrackFormats

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 127 · prototype

```
int32 FImgMediaPlayer::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451525)

<a id="sym-451278"></a>

## FImgMediaPlayer::GetSelectedTrack

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 128 · prototype

```
int32 FImgMediaPlayer::GetSelectedTrack(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451526)

<a id="sym-451279"></a>

## FImgMediaPlayer::GetTrackDisplayName

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 129 · prototype

```
FText FImgMediaPlayer::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451527)

<a id="sym-451280"></a>

## FImgMediaPlayer::GetTrackFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 130 · prototype

```
int32 FImgMediaPlayer::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451528)

<a id="sym-451281"></a>

## FImgMediaPlayer::GetTrackLanguage

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 131 · prototype

```
FString FImgMediaPlayer::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451529)

<a id="sym-451282"></a>

## FImgMediaPlayer::GetTrackName

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 132 · prototype

```
FString FImgMediaPlayer::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451530)

<a id="sym-451283"></a>

## FImgMediaPlayer::GetVideoTrackFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 133 · prototype

```
bool FImgMediaPlayer::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451531)

<a id="sym-451284"></a>

## FImgMediaPlayer::SelectTrack

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 134 · prototype

```
bool FImgMediaPlayer::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-0452.md#sym-451532)

<a id="sym-451285"></a>

## FImgMediaPlayer::SetTrackFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 135 · prototype

```
bool FImgMediaPlayer::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

[Разбор связанной реализации](symbols-0452.md#sym-451533)

<a id="sym-451286"></a>

## FImgMediaPlayer::AddMediaTextureTrackerEventHandlers

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 140 · prototype

```
void FImgMediaPlayer::AddMediaTextureTrackerEventHandlers()
```

[Разбор связанной реализации](symbols-0452.md#sym-451534)

Комментарий исходника

```
Subscribe to FMediaTextureTracker's register/unregister delegates so providers added after Open() are picked up. Idempotent.
```

<a id="sym-451287"></a>

## FImgMediaPlayer::RemoveMediaTextureTrackerEventHandlers

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 143 · prototype

```
void FImgMediaPlayer::RemoveMediaTextureTrackerEventHandlers()
```

[Разбор связанной реализации](symbols-0452.md#sym-451537)

Комментарий исходника

```
Drop the tracker delegate handles. Called from Close() and the destructor. Idempotent.
```

<a id="sym-451288"></a>

## FImgMediaPlayer::RebuildTileVisibilityProviders

Plugins/Media/ImgMedia/Source/ImgMedia/Internal/Player/ImgMediaPlayer.h, строка 146 · prototype

```
void FImgMediaPlayer::RebuildTileVisibilityProviders()
```

[Разбор связанной реализации](symbols-0452.md#sym-451538)

Комментарий исходника

```
Re-register providers from the tracker objects bound to MediaTextureWeakPtr. Idempotent.
```

<a id="sym-451289"></a>

## UE::ImgMediaSource::Private::GetPossibleBasePaths

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 22 · function

```
const TArray<FString> & UE::ImgMediaSource::Private::GetPossibleBasePaths()
```

Границы Ctags · строки 22–30

```
24 Объявляет — static const TArray<FString> PossibleBasePaths { FPaths::ProjectContentDir(), FPaths::ProjectDir() };
29 Возвращает PossibleBasePaths
```

<a id="sym-451290"></a>

## UE::ImgMediaSource::Private::FindFullBasePath

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 36 · function

```
FString UE::ImgMediaSource::Private::FindFullBasePath(const FString & InFullPath)
```

AST · строки 36–47

```
38 Перебор — for (const FString& BasePath : GetPossibleBasePaths())
40   Объявляет — const FString FullBasePath = FPaths::ConvertRelativePathToFull(BasePath);
41   Если (FPaths::IsUnderDirectory(InFullPath, FullBasePath))
43     Возвращает FullBasePath
46 Возвращает FString()
```

<a id="sym-451291"></a>

## UImgMediaSource::UImgMediaSource

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 53 · function

```
UImgMediaSource::UImgMediaSource()
```

AST · строки 53–60

```
54 Инициализирует — : IsPathRelativeToProjectRoot_DEPRECATED(false) , FrameRateOverride(0, 0) , LayerName(FString()) , bFillGapsInSequence(true) , NativeSourceColorSettings(MakeShared<FNativeMediaSourceColorSettings, ESPMode::ThreadSafe>())
59 Пустое тело функции.
```

<a id="sym-451292"></a>

## UImgMediaSource::GetProxies

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 66 · function

```
void UImgMediaSource::GetProxies(TArray<FString> & OutProxies) const
```

AST · строки 66–69

```
68 Вызывает IFileManager::Get().FindFiles(OutProxies, *FPaths::Combine(GetFullPath(), TEXT("*")), false, true)
```

<a id="sym-451293"></a>

## UImgMediaSource::GetSequencePath

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 71 · function

```
const FString UImgMediaSource::GetSequencePath() const
```

Возвращает результат ExpandSequencePathTokens с аргументами SequencePath.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает ExpandSequencePathTokens(SequencePath.Path)
```

<a id="sym-451294"></a>

## UImgMediaSource::SetSequencePath

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 76 · function

```
void UImgMediaSource::SetSequencePath(const FString & Path)
```

AST · строки 76–79

```
78 Записывает в SequencePath.Path значение SanitizeTokenizedSequencePath(Path)
```

<a id="sym-451295"></a>

## UImgMediaSource::SetTokenizedSequencePath

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 81 · function

```
void UImgMediaSource::SetTokenizedSequencePath(const FString & Path)
```

AST · строки 81–84

```
83 Записывает в SequencePath.Path значение SanitizeTokenizedSequencePath(Path)
```

<a id="sym-451296"></a>

## UImgMediaSource::ExpandSequencePathTokens

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 86 · function

```
FString UImgMediaSource::ExpandSequencePathTokens(const FString & InPath)
```

AST · строки 86–92

```
88 Возвращает InPath .Replace(TEXT("{engine_dir}"), *FPaths::ConvertRelativePathToFull(FPaths::EngineDir())) .Replace(TEXT("{project_dir}"), *FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()))
```

<a id="sym-451297"></a>

## UImgMediaSource::SanitizeTokenizedSequencePath

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 94 · function

```
FString UImgMediaSource::SanitizeTokenizedSequencePath(const FString & InPath)
```

AST · строки 94–182

```
96 Объявляет — FString SanitizedPath = InPath.TrimStartAndEnd().Replace(TEXT("\""), TEXT(""));
97 Вызывает FPaths::NormalizeDirectoryName(SanitizedPath)
99 Если (SanitizedPath.IsEmpty())
101   Возвращает SanitizedPath
105 Объявляет — FString ExpandedPath = ExpandSequencePathTokens(SanitizedPath);
107 Объявляет — FString SelectedRootPath;
110 Если (FPaths::IsRelative(ExpandedPath))
113   Объявляет — FString FullExpandedPath = FPaths::ConvertRelativePathToFull(ExpandedPath);
114   Если (FPaths::DirectoryExists(FullExpandedPath) || FPaths::FileExists(FullExpandedPath))
116     Записывает в ExpandedPath значение FullExpandedPath
117     Записывает в SelectedRootPath значение UE::ImgMediaSource::Private::FindFullBasePath(FullExpandedPath)
119   Иначе
122     Перебор — for (const FString& BasePath : UE::ImgMediaSource::Private::GetPossibleBasePaths())
124       Объявляет — const FString FullBasePath = FPaths::ConvertRelativePathToFull(BasePath);
125       Записывает в FullExpandedPath значение FPaths::ConvertRelativePathToFull(FullBasePath, ExpandedPath)
127       Если (FPaths::DirectoryExists(FullExpandedPath) || FPaths::FileExists(FullExpandedPath))
129         Записывает в ExpandedPath значение FullExpandedPath
130         Записывает в SelectedRootPath значение FullBasePath
131         Выходит из ближайшего цикла или switch — break;
136 Иначе
139   Записывает в SelectedRootPath значение UE::ImgMediaSource::Private::FindFullBasePath(ExpandedPath)
143 Если (!UE::MediaAssets::IsSourcePathAllowed(ExpandedPath))
145   Вызывает UE_LOGF(LogImgMedia, Warning, "Rejecting non-local sequence path: %ls", *InPath)
146   Возвращает FString()
150 Если (FPaths::FileExists(ExpandedPath))
152   Записывает в ExpandedPath значение FPaths::GetPath(ExpandedPath)
153   Записывает в SanitizedPath значение FPaths::GetPath(SanitizedPath)
158 Если (!InPath.Len() || InPath[0] != '{')
160   Если (!SelectedRootPath.IsEmpty())
162     Объявляет — FString PathRelativeToProject;
164     Если (IsPathUnderBasePath(ExpandedPath, SelectedRootPath, PathRelativeToProject))
167       Если (!PathRelativeToProject.StartsWith(TEXT("./")))
169         Записывает в PathRelativeToProject значение FPaths::Combine(TEXT("."), PathRelativeToProject)
171       Записывает в SanitizedPath значение PathRelativeToProject
174   Иначе
177     Записывает в SanitizedPath значение ExpandedPath
181 Возвращает SanitizedPath
```

<a id="sym-451298"></a>

## UImgMediaSource::AddTargetObject

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 184 · function

```
void UImgMediaSource::AddTargetObject(AActor * InActor)
```

AST с фрагментами · строки 184–193

```
189 Вызывает UE_LOG(LogImgMedia, Warning, TEXT("UImgMediaSource::AddTargetObject is deprecated and is now a no-op. ") TEXT("Tile-visibility consumers should register through FMediaTextureTracker. Actor: %s"), *GetNameSafe(InActor))
```

<a id="sym-451299"></a>

## UImgMediaSource::RemoveTargetObject

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 196 · function

```
void UImgMediaSource::RemoveTargetObject(AActor * InActor)
```

AST с фрагментами · строки 196–202

```
198 Вызывает UE_LOG(LogImgMedia, Warning, TEXT("UImgMediaSource::RemoveTargetObject is deprecated and is now a no-op. ") TEXT("Tile-visibility consumers should register through FMediaTextureTracker. Actor: %s"), *GetNameSafe(InActor))
```

<a id="sym-451300"></a>

## UImgMediaSource::GetMediaOption

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 208 · function

```
bool UImgMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

AST · строки 208–216

```
210 Если (Key == ImgMedia::FillGapsInSequenceOption)
212   Возвращает bFillGapsInSequence
215 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-451301"></a>

## UImgMediaSource::GetMediaOption

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 218 · function

```
int64 UImgMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

AST · строки 218–231

```
220 Если (Key == ImgMedia::FrameRateOverrideDenonimatorOption)
222   Возвращает FrameRateOverride.Denominator
225 Если (Key == ImgMedia::FrameRateOverrideNumeratorOption)
227   Возвращает FrameRateOverride.Numerator
230 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-451302"></a>

## UImgMediaSource::GetMediaOption

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 234 · function

```
FString UImgMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

AST · строки 234–252

```
236 Если (Key == ImgMedia::ProxyOverrideOption)
238   Возвращает ProxyOverride
241 Если (Key == ImgMedia::LayerNameOption)
243   Возвращает LayerName
246 Если (Key == UMediaPlayer::MediaInfoNameStartTimecodeValue.Resolve())
248   Возвращает StartTimecode.ToString()
251 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-451303"></a>

## UImgMediaSource::GetMediaOption

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 254 · function

```
TSharedPtr<IMediaOptions::FDataContainer,ESPMode::ThreadSafe> UImgMediaSource::GetMediaOption(const FName & Key,const TSharedPtr<FDataContainer,ESPMode::ThreadSafe> & DefaultValue) const
```

AST · строки 254–264

```
256 Если (Key == ImgMedia::SourceColorSettingsOption)
258   Вызывает NativeSourceColorSettings->Update(SourceColorSettings)
260   Возвращает NativeSourceColorSettings
263 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-451304"></a>

## UImgMediaSource::HasMediaOption

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 266 · function

```
bool UImgMediaSource::HasMediaOption(const FName & Key) const
```

AST · строки 266–279

```
268 Если ((Key == ImgMedia::FillGapsInSequenceOption) || (Key == ImgMedia::FrameRateOverrideDenonimatorOption) || (Key == ImgMedia::FrameRateOverrideNumeratorOption) || (Key == ImgMedia::ProxyOverrideOption) || (Key == ImgMedia::LayerNameOption) || (Key == ImgMedia::SourceColorSettingsOption))
275   Возвращает true
278 Возвращает Super::HasMediaOption(Key)
```

<a id="sym-451305"></a>

## UImgMediaSource::GetUrl

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 285 · function

```
FString UImgMediaSource::GetUrl() const
```

AST · строки 285–288

```
287 Возвращает FString(TEXT("img://")) + GetFullPath()
```

<a id="sym-451306"></a>

## UImgMediaSource::Validate

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 291 · function

```
bool UImgMediaSource::Validate() const
```

AST · строки 291–294

```
293 Возвращает FPaths::DirectoryExists(GetFullPath())
```

<a id="sym-451307"></a>

## UImgMediaSource::GetDetailsPanelInfoElements

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 297 · function

```
void UImgMediaSource::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

AST · строки 297–303

```
299 Вызывает OutInfoElements.Add(FInfoElement( NSLOCTEXT("ImgMediaSource", "MediaConfigurationHeader", "Media Configuration"), NSLOCTEXT("ImgMediaSource", "FilePathLabel", "File Path"), FText::FromString(GetFullPath())))
```

<a id="sym-451308"></a>

## UImgMediaSource::PostEditChangeProperty

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 305 · function

```
void UImgMediaSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 305–346

```
309 Объявляет — bool bShouldEmptyGlobalCache = false;
312 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, bFillGapsInSequence))
315   Записывает в bShouldEmptyGlobalCache значение true
317 Иначе
317   Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, SequencePath))
319     Вызывает GenerateThumbnail()
321   Иначе
321     Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FMediaSourceColorSettings, ColorSpaceOverride))
323       Вызывает SourceColorSettings.UpdateColorSpaceChromaticities()
326 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, SourceColorSettings))
328   Вызывает NativeSourceColorSettings->Update(SourceColorSettings)
332   Записывает в bShouldEmptyGlobalCache значение true
337 Если (bShouldEmptyGlobalCache)
339   Если (FImgMediaGlobalCache* GlobalCache = IImgMediaModule::GetGlobalCache())
341     Вызывает GlobalCache->EmptyCache()
345 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-451309"></a>

## UImgMediaSource::GetFullPath

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 353 · function

```
FString UImgMediaSource::GetFullPath() const
```

AST · строки 353–389

```
355 Объявляет — const FString ExpandedSequencePath = GetSequencePath();
357 Объявляет — FString FullPath;
358 Если (FPaths::IsRelative(ExpandedSequencePath))
360   Перебор — for (const FString& BasePath : UE::ImgMediaSource::Private::GetPossibleBasePaths())
362     Объявляет — const FString Candidate = FPaths::ConvertRelativePathToFull(FPaths::Combine(BasePath, ExpandedSequencePath));
363     Если (FPaths::DirectoryExists(Candidate))
365       Записывает в FullPath значение Candidate
366       Выходит из ближайшего цикла или switch — break;
371   Если (FullPath.IsEmpty())
373     Записывает в FullPath значение FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), ExpandedSequencePath))
376 Иначе
378   Записывает в FullPath значение ExpandedSequencePath
382 Если (!UE::MediaAssets::IsSourcePathAllowed(FullPath))
384   Вызывает UE_LOGF(LogImgMedia, Warning, "Rejecting non-local sequence path: %ls", *FullPath)
385   Возвращает FString()
388 Возвращает FullPath
```

<a id="sym-451310"></a>

## UImgMediaSource::Serialize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 391 · function

```
void UImgMediaSource::Serialize(FArchive & Ar)
```

AST · строки 391–413

```
393 Вызывает Super::Serialize(Ar)
395 Ветка препроцессора — #if WITH_EDITOR
396   Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
398   Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::ImgMediaPathResolutionWithEngineOrProjectTokens)
400     Если (Ar.IsLoading() && !IsPathRelativeToProjectRoot_DEPRECATED)
404       Записывает в IsPathRelativeToProjectRoot_DEPRECATED значение true
406       Если (FPaths::IsRelative(SequencePath.Path))
408         Записывает в SequencePath.Path значение SanitizeTokenizedSequencePath(SequencePath.Path)
```

<a id="sym-451311"></a>

## UImgMediaSource::IsPathUnderBasePath

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaSource.cpp, строка 415 · function

```
bool UImgMediaSource::IsPathUnderBasePath(const FString & InPath,const FString & InBasePath,FString & OutRelativePath)
```

AST · строки 415–422

```
417 Записывает в OutRelativePath значение InPath
419 Возвращает FPaths::MakePathRelativeTo(OutRelativePath, *InBasePath) && !OutRelativePath.StartsWith(TEXT(".."))
```

<a id="sym-451312"></a>

## FImgMediaTileVisibilityResolver::FImgMediaTileVisibilityResolver

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 27 · prototype

```
FImgMediaTileVisibilityResolver::FImgMediaTileVisibilityResolver()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451313"></a>

## FImgMediaTileVisibilityResolver::~FImgMediaTileVisibilityResolver

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 29 · function

```
FImgMediaTileVisibilityResolver::~FImgMediaTileVisibilityResolver()
```

AST · строки 29–35

```
31 Перебор — for (FProviderEntry& Entry : Providers)
33   Вызывает UnsubscribeFromProvider(Entry)
```

<a id="sym-451314"></a>

## FImgMediaTileVisibilityResolver::UnsubscribeFromProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 37 · function

```
void FImgMediaTileVisibilityResolver::UnsubscribeFromProvider(FProviderEntry & InOutEntry)
```

AST · строки 37–48

```
39 Если (!InOutEntry.OnInputsChangedHandle.IsValid())
41   Завершает вызов без значения
43 Если (TSharedPtr<IMediaTileVisibilityProvider> Pinned = InOutEntry.Weak.Pin())
45   Вызывает Pinned->RemoveOnInputsChangedHandler(InOutEntry.OnInputsChangedHandle)
47 Вызывает InOutEntry.OnInputsChangedHandle.Reset()
```

<a id="sym-451315"></a>

## FImgMediaTileVisibilityResolver::SetSequenceInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 50 · function

```
void FImgMediaTileVisibilityResolver::SetSequenceInfo(const FMediaSequenceInfo & InInfo)
```

AST · строки 50–55

```
52 Объявляет — FScopeLock Lock(&Mutex);
53 Записывает в SequenceInfo значение InInfo
54 Вызывает CachedSnapshot.Reset()
```

<a id="sym-451316"></a>

## FImgMediaTileVisibilityResolver::GetSequenceInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 57 · function

```
FMediaSequenceInfo FImgMediaTileVisibilityResolver::GetSequenceInfo() const
```

AST · строки 57–61

```
59 Объявляет — FScopeLock Lock(&Mutex);
60 Возвращает SequenceInfo
```

<a id="sym-451317"></a>

## FImgMediaTileVisibilityResolver::RegisterProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 63 · function

```
void FImgMediaTileVisibilityResolver::RegisterProvider(TSharedRef<IMediaTileVisibilityProvider> InProvider)
```

AST · строки 63–86

```
65 Объявляет — FScopeLock Lock(&Mutex);
67 Объявляет — const bool bAlreadyRegistered = Providers.ContainsByPredicate( [&InProvider](const FProviderEntry& Entry) { TSharedPtr<IMediaTileVisibilityProvider> P = Entry.Weak.Pin(); return P.IsValid() && P == InProvider; });
74 Если (!bAlreadyRegistered)
76   Объявляет — FProviderEntry NewEntry;
77   Записывает в NewEntry.Weak значение TWeakPtr<IMediaTileVisibilityProvider>(InProvider)
81   Записывает в NewEntry.OnInputsChangedHandle значение InProvider->AddOnInputsChangedHandler( FSimpleDelegate::CreateRaw(this, &FImgMediaTileVisibilityResolver::InvalidateSnapshot))
83   Вызывает Providers.Add(MoveTemp(NewEntry))
84   Вызывает CachedSnapshot.Reset()
```

<a id="sym-451318"></a>

## FImgMediaTileVisibilityResolver::RegisterProvider::__anonc176633f0102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 69 · function

```
FImgMediaTileVisibilityResolver::RegisterProvider::__anonc176633f0102(const FProviderEntry& Entry)
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — [&InProvider]
70 Объявляет — TSharedPtr<IMediaTileVisibilityProvider> P = Entry.Weak.Pin();
71 Возвращает P.IsValid() && P == InProvider
```

<a id="sym-451319"></a>

## FImgMediaTileVisibilityResolver::UnregisterProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 88 · function

```
void FImgMediaTileVisibilityResolver::UnregisterProvider(const TSharedRef<IMediaTileVisibilityProvider> & InProvider)
```

AST · строки 88–102

```
90 Объявляет — FScopeLock Lock(&Mutex);
91 Вызывает Providers.RemoveAll([&InProvider](FProviderEntry& Entry) { TSharedPtr<IMediaTileVisibilityProvider> P = Entry.Weak.Pin(); if (!P.IsValid() || P == InProvider) { UnsubscribeFromProvider(Entry); return true; } return false; })
101 Вызывает CachedSnapshot.Reset()
```

<a id="sym-451320"></a>

## FImgMediaTileVisibilityResolver::UnregisterProvider::__anonc176633f0202

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 92 · function

```
FImgMediaTileVisibilityResolver::UnregisterProvider::__anonc176633f0202(FProviderEntry& Entry)
```

Лямбда AST · строки 92–100

```
91 Захват лямбды — [&InProvider]
93 Объявляет — TSharedPtr<IMediaTileVisibilityProvider> P = Entry.Weak.Pin();
94 Если (!P.IsValid() || P == InProvider)
96   Вызывает UnsubscribeFromProvider(Entry)
97   Возвращает true
99 Возвращает false
```

<a id="sym-451321"></a>

## FImgMediaTileVisibilityResolver::ClearProviders

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 104 · function

```
void FImgMediaTileVisibilityResolver::ClearProviders()
```

AST · строки 104–113

```
106 Объявляет — FScopeLock Lock(&Mutex);
107 Перебор — for (FProviderEntry& Entry : Providers)
109   Вызывает UnsubscribeFromProvider(Entry)
111 Вызывает Providers.Reset()
112 Вызывает CachedSnapshot.Reset()
```

<a id="sym-451322"></a>

## FImgMediaTileVisibilityResolver::NumProviders

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 115 · function

```
int32 FImgMediaTileVisibilityResolver::NumProviders() const
```

AST · строки 115–128

```
117 Объявляет — FScopeLock Lock(&Mutex);
118 Объявляет — int32 Count = 0;
119 Перебор — for (const FProviderEntry& Entry : Providers)
121   Объявляет — TSharedPtr<IMediaTileVisibilityProvider> P = Entry.Weak.Pin();
122   Если (P.IsValid() && P->IsAlive())
124     Операция — ++Count
127 Возвращает Count
```

<a id="sym-451323"></a>

## FImgMediaTileVisibilityResolver::HasProviders

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 130 · function

```
bool FImgMediaTileVisibilityResolver::HasProviders() const
```

AST · строки 130–133

```
132 Возвращает NumProviders() > 0
```

<a id="sym-451324"></a>

## FImgMediaTileVisibilityResolver::InvalidateSnapshot

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 135 · function

```
void FImgMediaTileVisibilityResolver::InvalidateSnapshot()
```

AST · строки 135–139

```
137 Объявляет — FScopeLock Lock(&Mutex);
138 Вызывает CachedSnapshot.Reset()
```

<a id="sym-451325"></a>

## FImgMediaTileVisibilityResolver::AddVisibilitySnapshotDebugOverlay

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 141 · function

```
void FImgMediaTileVisibilityResolver::AddVisibilitySnapshotDebugOverlay()
```

AST · строки 141–180

```
143 Если (GEngine == nullptr)
145   Завершает вызов без значения
149 Объявляет — const TSharedPtr<FMediaTileVisibilityRequest, ESPMode::ThreadSafe> Snapshot = GetSnapshot();
150 Если (!Snapshot)
152   Завершает вызов без значения
155 Объявляет — const FString SequenceName = GetSequenceInfo().Name.ToString();
157 Объявляет — TArray<int32> VisibleMips;
158 Объявляет — int32 TotalVisibleTiles = 0;
159 Вызывает VisibleMips.Reserve(Snapshot->VisibleTiles.Num())
160 Перебор — for (const TPair<int32, FMediaTileSelection>& Pair : Snapshot->VisibleTiles)
162   Вызывает VisibleMips.Add(Pair.Key)
163   Обновляет TotalVisibleTiles операцией += с Pair.Value.NumVisibleTiles()
166 Если (VisibleMips.Num() > 0)
168   Вызывает VisibleMips.Sort()
169   Объявляет — const FString MipList = FString::JoinBy(VisibleMips, TEXT(", "), [](int32 Mip) { return FString::FromInt(Mip); });
173   Объявляет — const uint64 BaseKey = static_cast<uint64>(GetTypeHash(this)) << 1;
174   Объявляет — constexpr float DebugMessageTtl = 0.5f;
175   Вызывает GEngine->AddOnScreenDebugMessage(BaseKey | 0, DebugMessageTtl, FColor::Yellow, FString::Printf(TEXT("%s Mip Level(s): [%s]"), *SequenceName, *MipList))
177   Вызывает GEngine->AddOnScreenDebugMessage(BaseKey | 1, DebugMessageTtl, FColor::Yellow, FString::Printf(TEXT("%s Num Tile(s): %d"), *SequenceName, TotalVisibleTiles))
```

<a id="sym-451326"></a>

## FImgMediaTileVisibilityResolver::AddVisibilitySnapshotDebugOverlay::__anonc176633f0302

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 169 · function

```
FImgMediaTileVisibilityResolver::AddVisibilitySnapshotDebugOverlay::__anonc176633f0302(int32 Mip)
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — []
169 Возвращает FString::FromInt(Mip)
```

<a id="sym-451327"></a>

## FImgMediaTileVisibilityResolver::GetSnapshot

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 182 · function

```
TSharedPtr<FMediaTileVisibilityRequest,ESPMode::ThreadSafe> FImgMediaTileVisibilityResolver::GetSnapshot()
```

AST · строки 182–249

```
184 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImgMedia_VisibilityResolver)
188 Объявляет — FScopeLock Lock(&Mutex);
189 Если (CachedSnapshot.IsValid())
191   Возвращает CachedSnapshot
200 Объявляет — FMediaSequenceInfo LocalSequenceInfo;
201 Объявляет — TArray<TSharedPtr<IMediaTileVisibilityProvider>> LiveProviders;
203 Объявляет — FScopeLock Lock(&Mutex);
204 Если (CachedSnapshot.IsValid())
206   Возвращает CachedSnapshot
208 Записывает в LocalSequenceInfo значение SequenceInfo
209 Вызывает LiveProviders.Reserve(Providers.Num())
210 Цикл — for (auto It = Providers.CreateIterator(); It; ++It)
212   Объявляет — TSharedPtr<IMediaTileVisibilityProvider> Provider = It->Weak.Pin();
213   Если (Provider.IsValid() && Provider->IsAlive())
215     Вызывает LiveProviders.Add(MoveTemp(Provider))
217   Иначе
221     Вызывает UnsubscribeFromProvider(*It)
222     Вызывает It.RemoveCurrent()
228 Объявляет — TSharedPtr<FMediaTileVisibilityRequest, ESPMode::ThreadSafe> NewSnapshot = MakeShared<FMediaTileVisibilityRequest, ESPMode::ThreadSafe>();
230 Перебор — for (const TSharedPtr<IMediaTileVisibilityProvider>& Provider : LiveProviders)
232   Объявляет — FMediaTileVisibilityRequest Local;
233   Вызывает Provider->GatherVisibleTiles(LocalSequenceInfo, Local)
234   Вызывает NewSnapshot->Merge(Local)
243 Объявляет — FScopeLock Lock(&Mutex);
244 Если (!CachedSnapshot.IsValid())
246   Записывает в CachedSnapshot значение NewSnapshot
248 Возвращает CachedSnapshot
```

<a id="sym-451328"></a>

## FImgMediaTileVisibilityResolver::GetMinimumMipLevelToUpscale

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/ImgMediaTileVisibilityResolver.cpp, строка 251 · function

```
int32 FImgMediaTileVisibilityResolver::GetMinimumMipLevelToUpscale()
```

AST · строки 251–255

```
253 Объявляет — const TSharedPtr<FMediaTileVisibilityRequest, ESPMode::ThreadSafe> Snapshot = GetSnapshot();
254 Возвращает Snapshot.IsValid() ? Snapshot->MipLevelToUpscale : -1
```

<a id="sym-451329"></a>

## ImgMediaPlaneProvider::GetCachedMipLevel

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaPlaneVisibilityProvider.cpp, строка 25 · function

```
bool ImgMediaPlaneProvider::GetCachedMipLevel(const TArray<float> & Cache,int32 Address0X,int32 Address0Y,int32 RowSize,float & OutCalculatedLevel)
```

AST · строки 25–34

```
27 Объявляет — const int32 Index = Address0Y * RowSize + Address0X;
28 Если (Cache[Index] >= 0.0f)
30   Записывает в OutCalculatedLevel значение Cache[Index]
31   Возвращает true
33 Возвращает false
```

<a id="sym-451330"></a>

## ImgMediaPlaneProvider::SetCachedMipLevel

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaPlaneVisibilityProvider.cpp, строка 36 · function

```
void ImgMediaPlaneProvider::SetCachedMipLevel(TArray<float> & Cache,int32 Address0X,int32 Address0Y,int32 RowSize,float InCalculatedLevel)
```

AST · строки 36–39

```
38 Записывает в Cache[Address0Y * RowSize + Address0X] значение InCalculatedLevel
```

<a id="sym-451331"></a>

## ImgMediaPlaneProvider::ResetMipLevelCache

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaPlaneVisibilityProvider.cpp, строка 41 · function

```
void ImgMediaPlaneProvider::ResetMipLevelCache(TArray<float> & Cache)
```

AST · строки 41–47

```
43 Перебор — for (float& Level : Cache)
45   Записывает в Level значение -1.0f
```

<a id="sym-451332"></a>

## FImgMediaPlaneVisibilityProvider::FImgMediaPlaneVisibilityProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaPlaneVisibilityProvider.cpp, строка 50 · function

```
FImgMediaPlaneVisibilityProvider::FImgMediaPlaneVisibilityProvider(const FImgMediaPlaneVisibilityProviderParams & InParams)
```

AST · строки 50–64

```
52 Инициализирует — : Params(InParams) , PlaneSize(FVector::ZeroVector)
55 Если (UMeshComponent* Mesh = Params.MeshComponent.Get())
57   Записывает в PlaneSize значение 2.0f * Mesh->CalcLocalBounds().BoxExtent
59 Иначе
61   Вызывает UE_LOGF(LogImgMedia, Error, "FImgMediaPlaneVisibilityProvider is missing its plane mesh component.")
```

<a id="sym-451333"></a>

## FImgMediaPlaneVisibilityProvider::IsAlive

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaPlaneVisibilityProvider.cpp, строка 66 · function

```
bool FImgMediaPlaneVisibilityProvider::IsAlive() const
```

Возвращает результат Params.MeshComponent.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает Params.MeshComponent.IsValid()
```

<a id="sym-451334"></a>

## FImgMediaPlaneVisibilityProvider::GatherVisibleTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaPlaneVisibilityProvider.cpp, строка 71 · function

```
void FImgMediaPlaneVisibilityProvider::GatherVisibleTiles(const FMediaSequenceInfo & InSequenceInfo,FMediaTileVisibilityRequest & OutRequest) const
```

AST · строки 71–350

```
75 Объявляет — using namespace ImgMediaPlaneProvider;
76 Объявляет — using namespace UE::ImgMediaProviders;
80 Объявляет — FTransform MeshTransform;
81 Объявляет — FVector MeshScale;
82 Объявляет — FPrimitiveComponentId MeshPrimitiveSceneId;
84 Объявляет — FGCScopeGuard GCGuard;
85 Объявляет — UMeshComponent* Mesh = Params.MeshComponent.Get();
86 Если (Mesh == nullptr || !Mesh->ShouldRender())
88   Завершает вызов без значения
90 Записывает в MeshTransform значение Mesh->GetComponentTransform()
91 Записывает в MeshScale значение Mesh->GetComponentScale()
92 Записывает в MeshPrimitiveSceneId значение Mesh->GetPrimitiveSceneId()
95 Объявляет — TSharedPtr<FImgMediaSceneViewExtension, ESPMode::ThreadSafe> SVE = Params.SceneViewExtension.Pin();
96 Если (!SVE.IsValid())
98   Завершает вызов без значения
102 Объявляет — TArray<FImgMediaViewInfo> ViewInfos = SVE->GetViewInfos(Params.TargetViewResolutionMask);
104 Если (ViewInfos.IsEmpty())
106   Завершает вызов без значения
110 Если (InSequenceInfo.Dim.X <= 0 || InSequenceInfo.Dim.Y <= 0)
112   Завершает вызов без значения
116 Если (Params.MipLevelToUpscale >= 0)
118   Записывает в OutRequest.MipLevelToUpscale значение Params.MipLevelToUpscale
121 Объявляет — const float MipMapBias = Params.MipMapLODBias;
122 Объявляет — const float MipMapLevelPadding = GetMipLevelPadding();
123 Ветка препроцессора — #if WITH_EDITOR
124   Объявляет — const bool bDrawDebugSpheres = GetDebugDrawEnabled();
126 Объявляет — const FIntPoint& SequenceTileNum = InSequenceInfo.TilingDescription.TileNum;
127 Объявляет — const int32 CornerCacheRowSize = SequenceTileNum.X + 1;
130 Объявляет — TArray<float> CornerMipLevelsCached;
131 Вызывает CornerMipLevelsCached.SetNum(CornerCacheRowSize * (SequenceTileNum.Y + 1))
133 Объявляет — FVector PlaneCornerWS = MeshTransform.TransformPosition(FVector(0, -0.5f * PlaneSize.Y, 0.5f * PlaneSize.Z));
134 Объявляет — FVector DirXWS = MeshTransform.TransformVector(FVector(0, PlaneSize.Y, 0));
135 Объявляет — FVector DirYWS = MeshTransform.TransformVector(FVector(0, 0, -PlaneSize.Z));
136 Объявляет — FVector TexelOffsetXWS = MeshTransform.TransformVector(FVector(0, PlaneSize.Y / InSequenceInfo.Dim.X, 0));
137 Объявляет — FVector TexelOffsetYWS = MeshTransform.TransformVector(FVector(0, 0, -PlaneSize.Z / InSequenceInfo.Dim.Y));
139 Ветка препроцессора — #if WITH_EDITOR
142   Объявляет — const FVector PlateCenterWS = MeshTransform.TransformPosition(FVector::ZeroVector);
143   Объявляет — const float PlateBoundingRadiusWS = 0.5f * (float)FMath::Sqrt( 2.0 * FMath::Square((PlaneSize * MeshScale).GetAbsMax()));
147   Операция — struct FPendingDebugSphere { FVector Center; float Radius; FColor Color; int32 Segments; }
154   Объявляет — TArray<FPendingDebugSphere> PendingDebugSpheres;
157 Перебор — for (const FImgMediaViewInfo& ViewInfo : ViewInfos)
159   Если (IsPrimitiveComponentHidden(MeshPrimitiveSceneId, ViewInfo))
161     Переходит к следующей итерации — continue;
164   Вызывает ResetMipLevelCache(CornerMipLevelsCached)
167   Объявляет — FConvexVolume ViewFrustum;
168   Вызывает GetViewFrustumBounds(ViewFrustum, ViewInfo.OverscanViewProjectionMatrix, false, false)
173   Объявляет — const int32 NumMipsMax = FMath::Max(0, InSequenceInfo.NumMipLevels - 1);
174   Объявляет — const int32 MaxLevel = ComputeQuadtreeMaxMipLevel( InSequenceInfo.NumMipLevels, SequenceTileNum, InSequenceInfo.IsTiled());
176   Объявляет — int MipLevelDiv = 1 << MaxLevel;
178   Объявляет — FIntPoint CurrentNumTiles = FIntPoint(1, 1);
180   Если (InSequenceInfo.IsTiled())
182     Записывает в CurrentNumTiles.X значение FMath::CeilToInt(float(InSequenceInfo.Dim.X) / MipLevelDiv / InSequenceInfo.TilingDescription.TileSize.X)
183     Записывает в CurrentNumTiles.Y значение FMath::CeilToInt(float(InSequenceInfo.Dim.Y) / MipLevelDiv / InSequenceInfo.TilingDescription.TileSize.Y)
188   Объявляет — TArray<FIntVector> Tiles;
189   Вызывает Tiles.Reserve(CurrentNumTiles.X * CurrentNumTiles.Y)
190   Цикл — for (int32 TileY = 0; TileY < CurrentNumTiles.Y; ++TileY)
192     Цикл — for (int32 TileX = 0; TileX < CurrentNumTiles.X; ++TileX)
194       Вызывает Tiles.Emplace(TileX, TileY, MaxLevel)
198   Цикл с условием — while (!Tiles.IsEmpty())
200     Объявляет — FIntVector Tile = Tiles.Pop(EAllowShrinking::No);
202     Объявляет — int32 CurrentMipLevel = Tile.Z;
203     Записывает в MipLevelDiv значение 1 << CurrentMipLevel
205     Если (InSequenceInfo.IsTiled())
207       Записывает в CurrentNumTiles.X значение FMath::Max(1, FMath::CeilToInt((float(InSequenceInfo.Dim.X) / MipLevelDiv) / InSequenceInfo.TilingDescription.TileSize.X))
208       Записывает в CurrentNumTiles.Y значение FMath::Max(1, FMath::CeilToInt((float(InSequenceInfo.Dim.Y) / MipLevelDiv) / InSequenceInfo.TilingDescription.TileSize.Y))
211     Объявляет — FVector2f CurrentPartialTileNum = InSequenceInfo.GetPartialTileNum(CurrentMipLevel);
214     Если (Tile.X >= CurrentNumTiles.X || Tile.Y >= CurrentNumTiles.Y)
216       Переходит к следующей итерации — continue;
220     Объявляет — float StepX = float(Tile.X + 0.5f) / CurrentPartialTileNum.X;
221     Объявляет — float StepY = float(Tile.Y + 0.5f) / CurrentPartialTileNum.Y;
222     Объявляет — FVector TileCenterWS = PlaneCornerWS + (DirXWS * StepX + DirYWS * StepY);
225     Объявляет — FVector TileSizeWS = (PlaneSize * MeshScale) / FVector(1, CurrentPartialTileNum.X, CurrentPartialTileNum.Y);
226     Объявляет — float TileRadiusInWS = 0.5f * (float)FMath::Sqrt(2 * FMath::Square(TileSizeWS.GetAbsMax()));
229     Если (ViewFrustum.IntersectSphere(TileCenterWS, TileRadiusInWS))
232       Объявляет — int32 NumVisibleCorners = 0;
233       Объявляет — FIntVector2 MipLevelRange = FIntVector2(TNumericLimits<int32>::Max(), 0);
234       Цикл — for (int32 CornerY = 0; CornerY < 2; ++CornerY)
236         Цикл — for (int32 CornerX = 0; CornerX < 2; ++CornerX)
238           Объявляет — float CalculatedLevel;
239           Объявляет — int32 TileCornerX = Tile.X + CornerX;
240           Объявляет — int32 TileCornerY = Tile.Y + CornerY;
243           Объявляет — FIntPoint BaseLevelCorner;
244           Записывает в BaseLevelCorner.X значение FMath::Clamp(TileCornerX << CurrentMipLevel, 0, SequenceTileNum.X)
245           Записывает в BaseLevelCorner.Y значение FMath::Clamp(TileCornerY << CurrentMipLevel, 0, SequenceTileNum.Y)
246           Объявляет — bool bValidLevel = GetCachedMipLevel(CornerMipLevelsCached, BaseLevelCorner.X, BaseLevelCorner.Y, CornerCacheRowSize, CalculatedLevel);
249           Если (!bValidLevel)
251             Объявляет — float CornerStepX = TileCornerX / CurrentPartialTileNum.X;
252             Объявляет — float CornerStepY = TileCornerY / CurrentPartialTileNum.Y;
253             Объявляет — FVector CornersWS = PlaneCornerWS + (DirXWS * CornerStepX + DirYWS * CornerStepY);
255             Если (CalculateMipLevelAniso(ViewInfo, CornersWS, CornersWS + TexelOffsetXWS, CornersWS + TexelOffsetYWS, CalculatedLevel))
257               Обновляет CalculatedLevel операцией += с MipMapBias + ViewInfo.MaterialTextureMipBias
259               Вызывает SetCachedMipLevel(CornerMipLevelsCached, BaseLevelCorner.X, BaseLevelCorner.Y, CornerCacheRowSize, CalculatedLevel)
260               Записывает в bValidLevel значение true
264           Если (bValidLevel)
266             Записывает в MipLevelRange[0] значение FMath::Min(MipLevelRange[0], FMath::Clamp(FMath::FloorToInt32(CalculatedLevel - MipMapLevelPadding), 0, NumMipsMax))
267             Записывает в MipLevelRange[1] значение FMath::Max(MipLevelRange[1], FMath::Clamp(FMath::CeilToInt32(CalculatedLevel + MipMapLevelPadding), 0, NumMipsMax))
268             Операция — NumVisibleCorners++
274       Если (NumVisibleCorners > 0 && NumVisibleCorners < 4)
276         Записывает в MipLevelRange[0] значение 0
280       Если (MipLevelRange[0] < CurrentMipLevel)
282         Цикл — for (int32 SubY = 0; SubY < FMath::Min(SequenceTileNum.Y, 2); ++SubY)
284           Цикл — for (int32 SubX = 0; SubX < FMath::Min(SequenceTileNum.X, 2); ++SubX)
286             Вызывает Tiles.Emplace((Tile.X << 1) + SubX, (Tile.Y << 1) + SubY, CurrentMipLevel - 1)
294       Если (MipLevelRange[0] <= CurrentMipLevel && MipLevelRange[1] >= CurrentMipLevel)
296         Если (!OutRequest.VisibleTiles.Contains(CurrentMipLevel))
298           Вызывает OutRequest.VisibleTiles.Emplace(CurrentMipLevel, FMediaTileSelection(CurrentNumTiles.X, CurrentNumTiles.Y))
301         Вызывает OutRequest.VisibleTiles[CurrentMipLevel].SetVisible(Tile.X, Tile.Y)
306       Вызывает EmitVisibilityAboveQuadtreeCap(InSequenceInfo.Dim, InSequenceInfo.TilingDescription.TileSize, MaxLevel, MipLevelRange, OutRequest)
308       Ветка препроцессора — #if WITH_EDITOR
309         Если (bDrawDebugSpheres)
313           Если (MipLevelRange[0] <= CurrentMipLevel && MipLevelRange[1] >= CurrentMipLevel)
315             Вызывает PendingDebugSpheres.Add({TileCenterWS, TileRadiusInWS, FColor::Red, 8})
319           Если (MipLevelRange[1] > MaxLevel)
321             Объявляет — const int32 HighMipMin = FMath::Max(MaxLevel + 1, MipLevelRange[0]);
322             Цикл — for (int32 HighMip = HighMipMin; HighMip <= MipLevelRange[1]; ++HighMip)
324               Объявляет — const float SphereRadius = PlateBoundingRadiusWS * (1.0f + 0.05f * static_cast<float>(HighMip - HighMipMin));
326               Вызывает PendingDebugSpheres.Add({PlateCenterWS, SphereRadius, FColor::Orange, 12})
335 Ветка препроцессора — #if WITH_EDITOR
336   Если (!PendingDebugSpheres.IsEmpty())
338     Вызывает Async(EAsyncExecution::TaskGraphMainThread, [Spheres = MoveTemp(PendingDebugSpheres)]() { if (const UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : GWorld) { for (const FPendingDebugSphere& Sphere : Spheres) { DrawDebugSphere(World, Sphere.Center, Sphere.Radius, Sphere.Segments, Sphere.Color, false, 0.05f); } } })
```

<a id="sym-451335"></a>

## FImgMediaPlaneVisibilityProvider::GatherVisibleTiles::__anonfe40c3070102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaPlaneVisibilityProvider.cpp, строка 339 · function

```
FImgMediaPlaneVisibilityProvider::GatherVisibleTiles::__anonfe40c3070102()
```

Лямбда AST · строки 339–347

```
338 Захват лямбды — [Spheres = MoveTemp(PendingDebugSpheres)]
340 Если (const UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : GWorld)
342   Перебор — for (const FPendingDebugSphere& Sphere : Spheres)
344     Вызывает DrawDebugSphere(World, Sphere.Center, Sphere.Radius, Sphere.Segments, Sphere.Color, false, 0.05f)
```

<a id="sym-451336"></a>

## FImgMediaPlaneVisibilityProvider::FImgMediaPlaneVisibilityProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaPlaneVisibilityProvider.h, строка 22 · prototype

```
FImgMediaPlaneVisibilityProvider::FImgMediaPlaneVisibilityProvider(const FImgMediaPlaneVisibilityProviderParams & InParams)
```

[Разбор связанной реализации](symbols-0452.md#sym-451332)

<a id="sym-451337"></a>

## FImgMediaPlaneVisibilityProvider::GatherVisibleTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaPlaneVisibilityProvider.h, строка 25 · prototype

```
void FImgMediaPlaneVisibilityProvider::GatherVisibleTiles(const FMediaSequenceInfo & InSequenceInfo,FMediaTileVisibilityRequest & OutRequest) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451334)

Комментарий исходника

```
~ Begin IMediaTileVisibilityProvider
```

<a id="sym-451338"></a>

## FImgMediaPlaneVisibilityProvider::IsAlive

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaPlaneVisibilityProvider.h, строка 27 · prototype

```
bool FImgMediaPlaneVisibilityProvider::IsAlive() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451333)

<a id="sym-451339"></a>

## UE::ImgMediaProviders::GetMipLevelPadding

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaProviderUtils.h, строка 51 · function

```
float UE::ImgMediaProviders::GetMipLevelPadding()
```

AST · строки 51–56

```
53 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ImgMedia.MipMapLevelPadding"));
55 Возвращает CVar ? FMath::Max(CVar->GetFloat(), 0.0f) : 0.0f
```

<a id="sym-451340"></a>

## UE::ImgMediaProviders::GetDebugDrawEnabled

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaProviderUtils.h, строка 60 · function

```
bool UE::ImgMediaProviders::GetDebugDrawEnabled()
```

AST · строки 60–65

```
62 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ImgMedia.EnableMipMapTileDebugDraw"));
64 Возвращает CVar ? CVar->GetBool() : false
```

<a id="sym-451341"></a>

## UE::ImgMediaProviders::ComputeQuadtreeMaxMipLevel

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaProviderUtils.h, строка 84 · function

```
int32 UE::ImgMediaProviders::ComputeQuadtreeMaxMipLevel(int32 InNumMipLevels,const FIntPoint & InTileNum,bool bInIsTiled)
```

AST · строки 84–94

```
86 Объявляет — const int32 NumMipsMax = FMath::Max(0, InNumMipLevels - 1);
87 Если (!bInIsTiled)
89   Возвращает NumMipsMax
91 Объявляет — const int32 MinTiles = FMath::Max(1, FMath::Min(InTileNum.X, InTileNum.Y));
92 Объявляет — const int32 TileMaxLevel = FMath::FloorLog2(static_cast<uint32>(MinTiles));
93 Возвращает FMath::Min(NumMipsMax, TileMaxLevel)
```

<a id="sym-451342"></a>

## UE::ImgMediaProviders::EmitVisibilityAboveQuadtreeCap

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaProviderUtils.h, строка 119 · function

```
void UE::ImgMediaProviders::EmitVisibilityAboveQuadtreeCap(const FIntPoint & InMipZeroResolution,const FIntPoint & InTileSize,int32 InMaxLevel,const FIntVector2 & InMipLevelRange,FMediaTileVisibilityRequest & OutRequest)
```

AST · строки 119–136

```
126 Если (InMipLevelRange[1] <= InMaxLevel)
128   Завершает вызов без значения
130 Объявляет — const int32 HighMipMin = FMath::Max(InMaxLevel + 1, InMipLevelRange[0]);
131 Цикл — for (int32 HighMip = HighMipMin; HighMip <= InMipLevelRange[1]; ++HighMip)
133   Вызывает OutRequest.VisibleTiles.Emplace(HighMip, FMediaTileSelection::CreateForTargetMipLevel( InMipZeroResolution, InTileSize, HighMip, /*bInDefaultVisibility=*/true))
```

<a id="sym-451343"></a>

## UE::ImgMediaProviders::IsPrimitiveComponentHidden

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaProviderUtils.h, строка 139 · function

```
bool UE::ImgMediaProviders::IsPrimitiveComponentHidden(FPrimitiveComponentId ComponentId,const FImgMediaViewInfo & ViewInfo)
```

AST · строки 139–143

```
141 Объявляет — const bool bIsPrimitiveContained = ViewInfo.PrimitiveComponentIds.Contains(ComponentId);
142 Возвращает ViewInfo.bPrimitiveHiddenMode ? bIsPrimitiveContained : !bIsPrimitiveContained
```

<a id="sym-451344"></a>

## UE::ImgMediaProviders::ProjectWorldToScreenFast

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaProviderUtils.h, строка 146 · function

```
bool UE::ImgMediaProviders::ProjectWorldToScreenFast(const FVector & WorldPosition,const FIntRect & ViewRect,const FMatrix & ViewProjectionMatrix,FVector2D & out_ScreenPos)
```

AST · строки 146–158

```
149 Объявляет — const FPlane Result = ViewProjectionMatrix.TransformFVector4(FVector4(WorldPosition, 1.f));
150 Если (Result.W > 0.0f)
152   Объявляет — const float NormalizedX = (Result.X / (Result.W * 2.f)) + 0.5f;
153   Объявляет — const float NormalizedY = 1.f - (Result.Y / (Result.W * 2.f)) - 0.5f;
154   Записывает в out_ScreenPos значение FVector2D(NormalizedX * (float)ViewRect.Width(), NormalizedY * (float)ViewRect.Height())
155   Возвращает true
157 Возвращает false
```

<a id="sym-451345"></a>

## UE::ImgMediaProviders::CalculateMipLevelAniso

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaProviderUtils.h, строка 166 · function

```
bool UE::ImgMediaProviders::CalculateMipLevelAniso(const FImgMediaViewInfo & ViewInfo,const FVector & TexelWS,const FVector & TexelOffXWS,const FVector & TexelOffYWS,float & OutMipLevel)
```

AST · строки 166–198

```
172 Объявляет — static IConsoleVariable* MaxAnisoCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.MaxAnisotropy"));
173 Объявляет — const int32 MaxAniso = MaxAnisoCVar ? FMath::Clamp(MaxAnisoCVar->GetInt(), 1, 16) : 1;
174 Объявляет — const float MaxAnisoLog2 = FMath::Log2((float)MaxAniso);
176 Объявляет — FVector2D TexelScreenSpace[3];
177 Объявляет — bool bValid = true;
178 Обновляет bValid операцией &= с ProjectWorldToScreenFast(TexelWS, ViewInfo.ViewportRect, ViewInfo.ViewProjectionMatrix, TexelScreenSpace[0])
179 Обновляет bValid операцией &= с ProjectWorldToScreenFast(TexelOffXWS, ViewInfo.ViewportRect, ViewInfo.ViewProjectionMatrix, TexelScreenSpace[1])
180 Обновляет bValid операцией &= с ProjectWorldToScreenFast(TexelOffYWS, ViewInfo.ViewportRect, ViewInfo.ViewProjectionMatrix, TexelScreenSpace[2])
182 Если (bValid)
187   Объявляет — const float Px = FMath::SafeDivide(1.0f, static_cast<float>(FVector2D::DistSquared(TexelScreenSpace[0], TexelScreenSpace[1])));
188   Объявляет — const float Py = FMath::SafeDivide(1.0f, static_cast<float>(FVector2D::DistSquared(TexelScreenSpace[0], TexelScreenSpace[2])));
190   Объявляет — const float MinLevel = 0.5f * FMath::Log2(FMath::Min(Px, Py));
191   Объявляет — const float MaxLevel = 0.5f * FMath::Log2(FMath::Max(Px, Py));
193   Объявляет — const float AnisoBias = FMath::Min(MaxLevel - MinLevel, MaxAnisoLog2);
194   Записывает в OutMipLevel значение MaxLevel - AnisoBias
197 Возвращает bValid
```

<a id="sym-451346"></a>

## ImgMediaSphereProvider::TransformSphericalUVsToLocationWS

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.cpp, строка 25 · function

```
FVector ImgMediaSphereProvider::TransformSphericalUVsToLocationWS(const FVector2f & MeshRange,const FTransform & MeshTransform,FVector2f UV,float SphereRadius)
```

AST · строки 25–35

```
29 Обновляет UV.X операцией *= с MeshRange.X / 360.0f
30 Записывает в UV.Y значение (UV.Y - 0.5f) * (MeshRange.Y / 180.0f) + 0.5f
32 Объявляет — FVector2d TileCornerSpherical = FVector2d(UE_PI * UV.Y, UE_TWO_PI * UV.X);
33 Объявляет — FVector CornersWS = TileCornerSpherical.SphericalToUnitCartesian() * SphereRadius;
34 Возвращает MeshTransform.TransformPosition(CornersWS)
```

<a id="sym-451347"></a>

## ImgMediaSphereProvider::TransformDirectionWSToSphericalUVs

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.cpp, строка 37 · function

```
FVector2f ImgMediaSphereProvider::TransformDirectionWSToSphericalUVs(const FVector2f & MeshRange,const FTransform & MeshTransform,const FVector & InDirection)
```

AST · строки 37–52

```
41 Объявляет — FVector SphereViewPoint = MeshTransform.InverseTransformVectorNoScale(InDirection);
42 Вызывает SphereViewPoint.Normalize()
43 Объявляет — FVector2d Spherical = SphereViewPoint.UnitCartesianToSpherical();
44 Записывает в Spherical.Y значение FMath::Fmod(Spherical.Y + UE_TWO_PI, UE_TWO_PI)
46 Объявляет — FVector2f UV = FVector2f(Spherical.Y / UE_TWO_PI, Spherical.X / UE_PI);
49 Обновляет UV.X операцией /= с MeshRange.X / 360.0f
50 Записывает в UV.Y значение (UV.Y - 0.5f) / (MeshRange.Y / 180.0f) + 0.5f
51 Возвращает UV
```

<a id="sym-451348"></a>

## FImgMediaSphereVisibilityProvider::FImgMediaSphereVisibilityProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.cpp, строка 56 · function

```
FImgMediaSphereVisibilityProvider::FImgMediaSphereVisibilityProvider(const FImgMediaSphereVisibilityProviderParams & InParams)
```

AST · строки 56–60

```
58 Инициализирует — : Params(InParams)
59 Пустое тело функции.
```

<a id="sym-451349"></a>

## FImgMediaSphereVisibilityProvider::IsAlive

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.cpp, строка 62 · function

```
bool FImgMediaSphereVisibilityProvider::IsAlive() const
```

Возвращает результат Params.MeshComponent.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает Params.MeshComponent.IsValid()
```

<a id="sym-451350"></a>

## FImgMediaSphereVisibilityProvider::GatherVisibleTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.cpp, строка 67 · function

```
void FImgMediaSphereVisibilityProvider::GatherVisibleTiles(const FMediaSequenceInfo & InSequenceInfo,FMediaTileVisibilityRequest & OutRequest) const
```

AST · строки 67–311

```
71 Объявляет — using namespace ImgMediaSphereProvider;
72 Объявляет — using namespace UE::ImgMediaProviders;
79 Объявляет — FTransform MeshTransform;
80 Объявляет — FPrimitiveComponentId MeshPrimitiveSceneId;
82 Объявляет — FGCScopeGuard GCGuard;
83 Объявляет — UMeshComponent* Mesh = Params.MeshComponent.Get();
84 Если (Mesh == nullptr || !Mesh->ShouldRender())
86   Завершает вызов без значения
88 Записывает в MeshTransform значение Mesh->GetComponentTransform()
89 Записывает в MeshPrimitiveSceneId значение Mesh->GetPrimitiveSceneId()
92 Объявляет — TSharedPtr<FImgMediaSceneViewExtension, ESPMode::ThreadSafe> SVE = Params.SceneViewExtension.Pin();
93 Если (!SVE.IsValid())
95   Завершает вызов без значения
99 Объявляет — TArray<FImgMediaViewInfo> ViewInfos = SVE->GetViewInfos(Params.TargetViewResolutionMask);
101 Если (ViewInfos.IsEmpty())
103   Завершает вызов без значения
107 Если (InSequenceInfo.Dim.X <= 0 || InSequenceInfo.Dim.Y <= 0)
109   Завершает вызов без значения
112 Ветка препроцессора — #if WITH_EDITOR
113   Объявляет — const bool bDrawDebugSpheres = GetDebugDrawEnabled();
117   Операция — struct FPendingDebugSphere { FVector Center; float Radius; }
122   Объявляет — TArray<FPendingDebugSphere> PendingDebugSpheres;
124 Объявляет — const FVector2f MeshRange = FVector2f(Params.MeshRange);
125 Объявляет — const float MipMapBias = Params.MipMapLODBias;
126 Объявляет — const float MipMapLevelPadding = GetMipLevelPadding();
127 Объявляет — const int32 MaxLevel = InSequenceInfo.NumMipLevels - 1;
129 Объявляет — const FIntPoint& SequenceTileNum = InSequenceInfo.TilingDescription.TileNum;
130 Объявляет — const FVector2f SequencePartialTileNum = InSequenceInfo.GetPartialTileNum();
132 Объявляет — const float PixelDimX = 1.0f / InSequenceInfo.Dim.X;
133 Объявляет — const float PixelDimY = 1.0f / InSequenceInfo.Dim.Y;
135 Объявляет — const FVector ApproxTileSizeWS = MeshTransform.GetScale3D() * (UE_TWO_PI * DefaultSphereRadius) / FMath::Max(SequencePartialTileNum.X, SequencePartialTileNum.Y);
137 Объявляет — const int32 TotalNumTiles = FMath::CeilToInt32(SequencePartialTileNum.X * SequencePartialTileNum.Y);
139 Объявляет — const float ApproxTileRadiusInWS = 0.5f * UE_SQRT_2 * ApproxTileSizeWS.GetAbsMax();
145 Объявляет — const int32 TilePyramidRoot = ComputeQuadtreeMaxMipLevel( InSequenceInfo.NumMipLevels, SequenceTileNum, InSequenceInfo.IsTiled());
147 Объявляет — const int32 MipLevelToUpscaleExcludingPoles = (Params.MipLevelToUpscale >= 0) ? FMath::Min(Params.MipLevelToUpscale, TilePyramidRoot) : Params.MipLevelToUpscale;
150 Объявляет — const bool bAdaptivePoleMipUpscaling = Params.bAdaptivePoleMipUpscaling;
151 Объявляет — int32 RuntimeMipLevelToUpscale = MipLevelToUpscaleExcludingPoles;
153 Перебор — for (const FImgMediaViewInfo& ViewInfo : ViewInfos)
155   Если (IsPrimitiveComponentHidden(MeshPrimitiveSceneId, ViewInfo))
157     Переходит к следующей итерации — continue;
161   Объявляет — FConvexVolume ViewFrustum;
162   Вызывает GetViewFrustumBounds(ViewFrustum, ViewInfo.OverscanViewProjectionMatrix, false, false)
165   Объявляет — FVector2f ViewUV = TransformDirectionWSToSphericalUVs(MeshRange, MeshTransform, ViewInfo.ViewDirection);
168   Объявляет — const float PoleEdgeDegrees = 20.f;
170   Объявляет — const float UpscalingEnabledEdge = 10.f;
172   Объявляет — int32 NumOfTilesToLoadAtThePole = 0, PoleMipBias = -1;
173   Объявляет — const float TileReductionFactor = 0.5f;
174   Если (bAdaptivePoleMipUpscaling)
176     Записывает в NumOfTilesToLoadAtThePole значение FMath::CeilToInt32(SequencePartialTileNum.X * ((float)SequencePartialTileNum.Y * PoleEdgeDegrees / 180.f)) * TileReductionFactor
178     Записывает в PoleMipBias значение (NumOfTilesToLoadAtThePole > 0) ? FMath::CeilToInt32(FMath::LogX(4., TotalNumTiles / NumOfTilesToLoadAtThePole)) : 0
182   Объявляет — const float TipUpscalingEdgePercent = (1.f - PoleEdgeDegrees / 90.f);
183   Объявляет — const float TipInTheViewThresholdPercent = (1.f - UpscalingEnabledEdge / 90.f);
184   Объявляет — bool bPoleTipIsInView = false;
186   Объявляет — auto ProcessTileRow = [&](int32 TileY) { float TileVMin = 0, TileVMax = 0; if (bAdaptivePoleMipUpscaling) { TileVMin = ((((float)TileY) / SequencePartialTileNum.Y) - 0.5) * 2.; TileVMax = ((((float)TileY + 1.) / SequencePartialTileNum.Y) - 0.5) * 2.; } for (int32 TileX = 0; TileX < SequenceTileNum.X; ++TileX) { const FVector2f TileMinCornerUV = FVector2f((float)TileX, (float)TileY) / SequencePartialTileNum; const FVector2f TileMaxCornerUV = FVector2f(TileX + 1.0f, TileY + 1.0f) / SequencePartialTileNum; FVector2f TileUV = 0.5f * (TileMinCornerUV + TileMaxCornerUV); float CollisionSphereRadius = ApproxTileRadiusInWS; // If the view uv is inside the tile, we use its location directly. Helpful for sequences with no tiles. if (ViewUV.ComponentwiseAllGreaterOrEqual(TileMinCornerUV) && ViewUV.ComponentwiseAllLessThan(TileMaxCornerUV)) { TileUV = ViewUV; CollisionSphereRadius *= 0.5f; } const FVector TileLocationWS = TransformSphericalUVsToLocationWS(MeshRange, MeshTransform, TileUV, DefaultSphereRadius); if (ViewFrustum.IntersectSphere(TileLocationWS, CollisionSphereRadius)) { if (bAdaptivePoleMipUpscaling && (TileVMin < -TipInTheViewThresholdPercent || TileVMax > TipInTheViewThresholdPercent)) { bPoleTipIsInView = true; RuntimeMipLevelToUpscale = FMath::Max(PoleMipBias, MipLevelToUpscaleExcludingPoles); } float CalculatedLevel; FIntVector2 MipLevelRange{0, 0}; const FVector TexelOffXWS = TransformSphericalUVsToLocationWS(MeshRange, MeshTransform, TileUV + FVector2f(PixelDimX, 0), DefaultSphereRadius); const FVector TexelOffYWS = TransformSphericalUVsToLocationWS(MeshRange, MeshTransform, TileUV + FVector2f(0, PixelDimY), DefaultSphereRadius); if (CalculateMipLevelAniso(ViewInfo, TileLocationWS, TexelOffXWS, TexelOffYWS, CalculatedLevel)) { CalculatedLevel += MipMapBias + ViewInfo.MaterialTextureMipBias; MipLevelRange[0] = FMath::FloorToInt32(CalculatedLevel - MipMapLevelPadding); MipLevelRange[1] = FMath::CeilToInt32(CalculatedLevel + MipMapLevelPadding); const bool bIsTileAtPole = (TileY == 0 || TileY == SequenceTileNum.Y - 1); /* * Per-fragment mip selection diverges from per-tile estimation most strongly at the * poles due to latlong projection. As a mitigation we artifically widen their range, * unless adaptive pole upscaling is on (which addresses the same problem differently). */ if (!bAdaptivePoleMipUpscaling && bIsTileAtPole) { MipLevelRange[0]--; MipLevelRange[1]++; } MipLevelRange[0] = FMath::Clamp(MipLevelRange[0], 0, MaxLevel); MipLevelRange[1] = FMath::Clamp(MipLevelRange[1], 0, MaxLevel); for (int32 Level = MipLevelRange[0]; Level <= MipLevelRange[1]; ++Level) { if (bAdaptivePoleMipUpscaling && Level < PoleMipBias) { if (bPoleTipIsInView && (TileVMin < -TipUpscalingEdgePercent || TileVMax > TipUpscalingEdgePercent)) { continue; } } if (!OutRequest.VisibleTiles.Contains(Level)) { OutRequest.VisibleTiles.Emplace(Level, FMediaTileSelection::CreateForTargetMipLevel(InSequenceInfo.Dim, InSequenceInfo.TilingDescription.TileSize, Level, false)); } const int MipLevelDiv = 1 << Level; OutRequest.VisibleTiles[Level].SetVisible(TileX / MipLevelDiv, TileY / MipLevelDiv); } } #if WITH_EDITOR if (bDrawDebugSpheres) { const float DebugSphereRadius = FMath::Max(CollisionSphereRadius, MeshTransform.GetMaximumAxisScale()); PendingDebugSpheres.Add({TileLocationWS, DebugSphereRadius}); } #endif // WITH_EDITOR } } };
279   Объявляет — const int32 MiddleRowIndex = FMath::FloorToInt32(((float)SequenceTileNum.Y) / 2.);
281   Цикл — for (int32 TileY = 0; TileY < MiddleRowIndex; ++TileY)
283     Вызывает ProcessTileRow(TileY)
285   Цикл — for (int32 TileY = SequenceTileNum.Y - 1; TileY >= MiddleRowIndex; TileY--)
287     Вызывает ProcessTileRow(TileY)
291 Если (RuntimeMipLevelToUpscale >= 0)
293   Записывает в OutRequest.MipLevelToUpscale значение RuntimeMipLevelToUpscale
296 Ветка препроцессора — #if WITH_EDITOR
297   Если (!PendingDebugSpheres.IsEmpty())
299     Вызывает Async(EAsyncExecution::TaskGraphMainThread, [Spheres = MoveTemp(PendingDebugSpheres)]() { if (const UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : GWorld) { for (const FPendingDebugSphere& Sphere : Spheres) { DrawDebugSphere(World, Sphere.Center, Sphere.Radius, 8, FColor::Red, false, 0.05f); } } })
```

<a id="sym-451351"></a>

## FImgMediaSphereVisibilityProvider::GatherVisibleTiles::__anonc03338fe0102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.cpp, строка 187 · function

```
FImgMediaSphereVisibilityProvider::GatherVisibleTiles::__anonc03338fe0102(int32 TileY)
```

Лямбда AST · строки 187–277

```
186 Захват лямбды — [&]
188 Объявляет — float TileVMin = 0, TileVMax = 0;
189 Если (bAdaptivePoleMipUpscaling)
191   Записывает в TileVMin значение ((((float)TileY) / SequencePartialTileNum.Y) - 0.5) * 2.
192   Записывает в TileVMax значение ((((float)TileY + 1.) / SequencePartialTileNum.Y) - 0.5) * 2.
195 Цикл — for (int32 TileX = 0; TileX < SequenceTileNum.X; ++TileX)
197   Объявляет — const FVector2f TileMinCornerUV = FVector2f((float)TileX, (float)TileY) / SequencePartialTileNum;
198   Объявляет — const FVector2f TileMaxCornerUV = FVector2f(TileX + 1.0f, TileY + 1.0f) / SequencePartialTileNum;
199   Объявляет — FVector2f TileUV = 0.5f * (TileMinCornerUV + TileMaxCornerUV);
200   Объявляет — float CollisionSphereRadius = ApproxTileRadiusInWS;
203   Если (ViewUV.ComponentwiseAllGreaterOrEqual(TileMinCornerUV) && ViewUV.ComponentwiseAllLessThan(TileMaxCornerUV))
205     Записывает в TileUV значение ViewUV
206     Обновляет CollisionSphereRadius операцией *= с 0.5f
209   Объявляет — const FVector TileLocationWS = TransformSphericalUVsToLocationWS(MeshRange, MeshTransform, TileUV, DefaultSphereRadius);
211   Если (ViewFrustum.IntersectSphere(TileLocationWS, CollisionSphereRadius))
213     Если (bAdaptivePoleMipUpscaling && (TileVMin < -TipInTheViewThresholdPercent || TileVMax > TipInTheViewThresholdPercent))
215       Записывает в bPoleTipIsInView значение true
216       Записывает в RuntimeMipLevelToUpscale значение FMath::Max(PoleMipBias, MipLevelToUpscaleExcludingPoles)
219     Объявляет — float CalculatedLevel;
220     Объявляет — FIntVector2 MipLevelRange{0, 0};
222     Объявляет — const FVector TexelOffXWS = TransformSphericalUVsToLocationWS(MeshRange, MeshTransform, TileUV + FVector2f(PixelDimX, 0), DefaultSphereRadius);
223     Объявляет — const FVector TexelOffYWS = TransformSphericalUVsToLocationWS(MeshRange, MeshTransform, TileUV + FVector2f(0, PixelDimY), DefaultSphereRadius);
225     Если (CalculateMipLevelAniso(ViewInfo, TileLocationWS, TexelOffXWS, TexelOffYWS, CalculatedLevel))
227       Обновляет CalculatedLevel операцией += с MipMapBias + ViewInfo.MaterialTextureMipBias
229       Записывает в MipLevelRange[0] значение FMath::FloorToInt32(CalculatedLevel - MipMapLevelPadding)
230       Записывает в MipLevelRange[1] значение FMath::CeilToInt32(CalculatedLevel + MipMapLevelPadding)
232       Объявляет — const bool bIsTileAtPole = (TileY == 0 || TileY == SequenceTileNum.Y - 1);
238       Если (!bAdaptivePoleMipUpscaling && bIsTileAtPole)
240         Операция — MipLevelRange[0]--
241         Операция — MipLevelRange[1]++
244       Записывает в MipLevelRange[0] значение FMath::Clamp(MipLevelRange[0], 0, MaxLevel)
245       Записывает в MipLevelRange[1] значение FMath::Clamp(MipLevelRange[1], 0, MaxLevel)
247       Цикл — for (int32 Level = MipLevelRange[0]; Level <= MipLevelRange[1]; ++Level)
249         Если (bAdaptivePoleMipUpscaling && Level < PoleMipBias)
251           Если (bPoleTipIsInView && (TileVMin < -TipUpscalingEdgePercent || TileVMax > TipUpscalingEdgePercent))
253             Переходит к следующей итерации — continue;
257         Если (!OutRequest.VisibleTiles.Contains(Level))
259           Вызывает OutRequest.VisibleTiles.Emplace(Level, FMediaTileSelection::CreateForTargetMipLevel(InSequenceInfo.Dim, InSequenceInfo.TilingDescription.TileSize, Level, false))
263         Объявляет — const int MipLevelDiv = 1 << Level;
265         Вызывает OutRequest.VisibleTiles[Level].SetVisible(TileX / MipLevelDiv, TileY / MipLevelDiv)
268     Ветка препроцессора — #if WITH_EDITOR
269       Если (bDrawDebugSpheres)
271         Объявляет — const float DebugSphereRadius = FMath::Max(CollisionSphereRadius, MeshTransform.GetMaximumAxisScale());
272         Вызывает PendingDebugSpheres.Add({TileLocationWS, DebugSphereRadius})
```

<a id="sym-451352"></a>

## FImgMediaSphereVisibilityProvider::GatherVisibleTiles::__anonc03338fe0202

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.cpp, строка 300 · function

```
FImgMediaSphereVisibilityProvider::GatherVisibleTiles::__anonc03338fe0202()
```

Лямбда AST · строки 300–308

```
299 Захват лямбды — [Spheres = MoveTemp(PendingDebugSpheres)]
301 Если (const UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : GWorld)
303   Перебор — for (const FPendingDebugSphere& Sphere : Spheres)
305     Вызывает DrawDebugSphere(World, Sphere.Center, Sphere.Radius, 8, FColor::Red, false, 0.05f)
```

<a id="sym-451353"></a>

## UE::ImgMediaSphereVisibility::Tests::TransformSphericalUVsToLocationWS

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.cpp, строка 315 · function

```
FVector UE::ImgMediaSphereVisibility::Tests::TransformSphericalUVsToLocationWS(const FVector2f & InMeshRange,const FTransform & InMeshTransform,FVector2f InUV,float InSphereRadius)
```

Возвращает результат ImgMediaSphereProvider::TransformSphericalUVsToLocationWS с аргументами InMeshRange, InMeshTransform, InUV, InSphereRadius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–319

```
318 Возвращает ImgMediaSphereProvider::TransformSphericalUVsToLocationWS(InMeshRange, InMeshTransform, InUV, InSphereRadius)
```

<a id="sym-451354"></a>

## UE::ImgMediaSphereVisibility::Tests::TransformDirectionWSToSphericalUVs

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.cpp, строка 321 · function

```
FVector2f UE::ImgMediaSphereVisibility::Tests::TransformDirectionWSToSphericalUVs(const FVector2f & InMeshRange,const FTransform & InMeshTransform,const FVector & InDirection)
```

Возвращает результат ImgMediaSphereProvider::TransformDirectionWSToSphericalUVs с аргументами InMeshRange, InMeshTransform, InDirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–325

```
324 Возвращает ImgMediaSphereProvider::TransformDirectionWSToSphericalUVs(InMeshRange, InMeshTransform, InDirection)
```

<a id="sym-451355"></a>

## FImgMediaSphereVisibilityProvider::FImgMediaSphereVisibilityProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.h, строка 30 · prototype

```
FImgMediaSphereVisibilityProvider::FImgMediaSphereVisibilityProvider(const FImgMediaSphereVisibilityProviderParams & InParams)
```

[Разбор связанной реализации](symbols-0452.md#sym-451348)

<a id="sym-451356"></a>

## FImgMediaSphereVisibilityProvider::GatherVisibleTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.h, строка 33 · prototype

```
void FImgMediaSphereVisibilityProvider::GatherVisibleTiles(const FMediaSequenceInfo & InSequenceInfo,FMediaTileVisibilityRequest & OutRequest) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451350)

Комментарий исходника

```
~ Begin IMediaTileVisibilityProvider
```

<a id="sym-451357"></a>

## FImgMediaSphereVisibilityProvider::IsAlive

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.h, строка 35 · prototype

```
bool FImgMediaSphereVisibilityProvider::IsAlive() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451349)

<a id="sym-451358"></a>

## UE::ImgMediaSphereVisibility::Tests::TransformSphericalUVsToLocationWS

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.h, строка 48 · prototype

```
FVector UE::ImgMediaSphereVisibility::Tests::TransformSphericalUVsToLocationWS(const FVector2f & InMeshRange,const FTransform & InMeshTransform,FVector2f InUV,float InSphereRadius)
```

[Разбор связанной реализации](symbols-0452.md#sym-451353)

Комментарий исходника

```
Maps a UV in [0,1]^2 (mesh space) to its world-space position on a partial-range latlong sphere.
```

<a id="sym-451359"></a>

## UE::ImgMediaSphereVisibility::Tests::TransformDirectionWSToSphericalUVs

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Assets/Providers/ImgMediaSphereVisibilityProvider.h, строка 56 · prototype

```
FVector2f UE::ImgMediaSphereVisibility::Tests::TransformDirectionWSToSphericalUVs(const FVector2f & InMeshRange,const FTransform & InMeshTransform,const FVector & InDirection)
```

[Разбор связанной реализации](symbols-0452.md#sym-451354)

Комментарий исходника

```
Inverse of TransformSphericalUVsToLocationWS. Result UV may fall outside [0,1] when the
direction lies outside a partial mesh's coverage - that is the correct semantic for
"camera looking past the partial sphere".
```

<a id="sym-451360"></a>

## FImgMediaGlobalCache::FImgMediaGlobalCache

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 18 · function

```
FImgMediaGlobalCache::FImgMediaGlobalCache()
```

AST · строки 18–24

```
19 Инициализирует — : LeastRecent(nullptr) , MostRecent(nullptr) , CurrentSize(0) , MaxSize(0)
23 Пустое тело функции.
```

<a id="sym-451361"></a>

## FImgMediaGlobalCache::~FImgMediaGlobalCache

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 26 · function

```
FImgMediaGlobalCache::~FImgMediaGlobalCache()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Shutdown()
```

<a id="sym-451362"></a>

## FImgMediaGlobalCache::Initialize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 31 · function

```
void FImgMediaGlobalCache::Initialize()
```

AST · строки 31–38

```
33 Объявляет — auto Settings = GetDefault<UImgMediaSettings>();
34 Ветка препроцессора — #if WITH_EDITOR
35   Записывает в UpdateSettingsDelegateHandle значение UImgMediaSettings::OnSettingsChanged().AddThreadSafeSP(this, &FImgMediaGlobalCache::UpdateSettings)
37 Вызывает UpdateSettings(Settings)
```

<a id="sym-451363"></a>

## FImgMediaGlobalCache::Shutdown

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 40 · function

```
void FImgMediaGlobalCache::Shutdown()
```

AST · строки 40–61

```
42 Объявляет — FScopeLock Lock(&CriticalSection);
43 Вызывает Empty()
45 Ветка препроцессора — #if WITH_EDITOR
47   Объявляет — static const FName NAME_DirectoryWatcher = "DirectoryWatcher";
48   Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(NAME_DirectoryWatcher);
49   Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get();
50   Если (DirectoryWatcher != nullptr)
52     Перебор — for (const TPair<FString, FDelegateHandle>& Elem : MapSequenceToWatcher)
54       Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(Elem.Key, Elem.Value)
57   Вызывает MapSequenceToWatcher.Empty()
59   Вызывает UImgMediaSettings::OnSettingsChanged().Remove(UpdateSettingsDelegateHandle)
```

<a id="sym-451364"></a>

## FImgMediaGlobalCache::AddFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 63 · function

```
void FImgMediaGlobalCache::AddFrame(const FString & FileName,const FName & Sequence,int32 Index,const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> & Frame,bool bAdjustSizeForMipMaps)
```

AST с фрагментами · строки 63–128

```
65 Объявляет — FScopeLock Lock(&CriticalSection);
68 Объявляет — SIZE_T FrameSize = Frame->GetUncompressedSize();
69 Если (bAdjustSizeForMipMaps)
71   Записывает в FrameSize значение (FrameSize * 4) / 3
73 Если (FrameSize <= MaxSize)
75   Ветка препроцессора — #if WITH_EDITOR
77     Объявляет — FString FilePath = FPaths::GetPath(Sequence.ToString());
78     Если (MapSequenceToWatcher.Contains(FilePath) == false)
81       Вызывает AsyncTask(ENamedThreads::GameThread, [this, FilePath]() { FScopeLock Lock(&CriticalSection); // Make sure we haven't been added already. if (MapSequenceToWatcher.Contains(FilePath) == false) { // Set up watcher. static const FName NAME_DirectoryWatcher = "DirectoryWatcher"; FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(NAME_DirectoryWatcher); IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get(); if (DirectoryWatcher != nullptr) { FDelegateHandle Handle; IDirectoryWatcher::FDirectoryChanged Callback = IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FImgMediaGlobalCache::OnDirectoryChanged); DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( FilePath, Callback, Handle, IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges ); MapSequenceToWatcher.Emplace(FilePath, Handle); } } })
111   Вызывает EnforceMaxSize(FrameSize)
114   Объявляет — FImgMediaGlobalCacheEntry* NewEntry = new FImgMediaGlobalCacheEntry(FileName, FrameSize, Index, Frame);
115   Вызывает MapFrameToEntry.Emplace(TPair<FName, int32>(Sequence, Index), NewEntry)
116   Ветка препроцессора — #if WITH_EDITOR
117     Вызывает MapFileToIndex.Emplace(FileName, Index)
120   Вызывает MarkAsRecent(Sequence, *NewEntry)
122   Обновляет CurrentSize операцией += с FrameSize
124 Иначе
126   Вызывает UE_LOG(LogImgMedia, Warning, TEXT("Global cache size %" SIZE_T_FMT " is smaller than frame size %" SIZE_T_FMT "."), MaxSize, FrameSize)
```

<a id="sym-451365"></a>

## FImgMediaGlobalCache::AddFrame::__anonf0fb5d0e0102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 82 · function

```
FImgMediaGlobalCache::AddFrame::__anonf0fb5d0e0102()
```

Лямбда AST · строки 82–106

```
81 Захват лямбды — [this, FilePath]
83 Объявляет — FScopeLock Lock(&CriticalSection);
86 Если (MapSequenceToWatcher.Contains(FilePath) == false)
89   Объявляет — static const FName NAME_DirectoryWatcher = "DirectoryWatcher";
90   Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(NAME_DirectoryWatcher);
91   Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get();
92   Если (DirectoryWatcher != nullptr)
94     Объявляет — FDelegateHandle Handle;
95     Объявляет — IDirectoryWatcher::FDirectoryChanged Callback = IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FImgMediaGlobalCache::OnDirectoryChanged);
97     Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( FilePath, Callback, Handle, IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges )
103     Вызывает MapSequenceToWatcher.Emplace(FilePath, Handle)
```

<a id="sym-451366"></a>

## FImgMediaGlobalCache::Contains

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 130 · function

```
bool FImgMediaGlobalCache::Contains(const FName & Sequence,int32 Index)
```

AST · строки 130–135

```
132 Объявляет — FScopeLock Lock(&CriticalSection);
134 Возвращает MapFrameToEntry.Contains(TPair<FName, int32>(Sequence, Index))
```

<a id="sym-451367"></a>

## FImgMediaGlobalCache::FindAndTouch

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 137 · function

```
TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> * FImgMediaGlobalCache::FindAndTouch(const FName & Sequence,int32 Index)
```

AST · строки 137–155

```
139 Объявляет — FScopeLock Lock(&CriticalSection);
141 Объявляет — TSharedPtr<FImgMediaFrame, ESPMode::ThreadSafe>* Frame = nullptr;
143 Объявляет — FImgMediaGlobalCacheEntry** Entry = MapFrameToEntry.Find(TPair<FName, int32>(Sequence, Index));
145 Если ((Entry != nullptr) && (*Entry != nullptr))
147   Записывает в Frame значение &((*Entry)->Frame)
150   Вызывает Unlink(Sequence, **Entry)
151   Вызывает MarkAsRecent(Sequence, **Entry)
154 Возвращает Frame
```

<a id="sym-451368"></a>

## FImgMediaGlobalCache::GetIndices

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 157 · function

```
void FImgMediaGlobalCache::GetIndices(const FName & Sequence,TArray<int32> & OutIndices) const
```

AST · строки 157–171

```
159 Объявляет — FScopeLock Lock(&CriticalSection);
162 Объявляет — FImgMediaGlobalCacheEntry* const* CurrentPtr = MapSequenceToMostRecentEntry.Find(Sequence);
163 Объявляет — const FImgMediaGlobalCacheEntry* Current = CurrentPtr != nullptr ? *CurrentPtr : nullptr;
166 Цикл с условием — while (Current != nullptr)
168   Вызывает OutIndices.Add(Current->Index)
169   Записывает в Current значение Current->LessRecentSequence
```

<a id="sym-451369"></a>

## FImgMediaGlobalCache::EmptyCache

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 173 · function

```
void FImgMediaGlobalCache::EmptyCache()
```

AST · строки 173–177

```
175 Объявляет — FScopeLock Lock(&CriticalSection);
176 Вызывает Empty()
```

<a id="sym-451370"></a>

## FImgMediaGlobalCache::EnforceMaxSize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 179 · function

```
void FImgMediaGlobalCache::EnforceMaxSize(SIZE_T Extra)
```

AST · строки 179–187

```
181 Цикл с условием — while (CurrentSize + Extra > MaxSize)
183   Объявляет — FName* RemoveSequencePtr = MapLeastRecentToSequence.Find(LeastRecent);
184   Объявляет — FName RemoveSequence = RemoveSequencePtr != nullptr ? *RemoveSequencePtr : FName();
185   Вызывает Remove(RemoveSequence, *LeastRecent)
```

<a id="sym-451371"></a>

## FImgMediaGlobalCache::Remove

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 189 · function

```
void FImgMediaGlobalCache::Remove(const FName & Sequence,FImgMediaGlobalCacheEntry & Entry)
```

AST · строки 189–204

```
192 Вызывает Unlink(Sequence, Entry)
195 Объявляет — SIZE_T FrameSize = Entry.FrameSize;
196 Обновляет CurrentSize операцией -= с FrameSize
199 Вызывает MapFrameToEntry.Remove(TPair<FName, int32>(Sequence, Entry.Index))
200 Ветка препроцессора — #if WITH_EDITOR
201   Вызывает MapFileToIndex.Remove(Entry.FileName)
203 Операция — delete &Entry
```

<a id="sym-451372"></a>

## FImgMediaGlobalCache::MarkAsRecent

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 206 · function

```
void FImgMediaGlobalCache::MarkAsRecent(const FName & Sequence,FImgMediaGlobalCacheEntry & Entry)
```

AST · строки 206–236

```
209 Записывает в Entry.LessRecent значение MostRecent
210 Если (MostRecent != nullptr)
212   Записывает в MostRecent->MoreRecent значение &Entry
214 Записывает в MostRecent значение &Entry
217 Объявляет — FImgMediaGlobalCacheEntry** SequenceMostRecentPtr = MapSequenceToMostRecentEntry.Find(Sequence);
218 Объявляет — FImgMediaGlobalCacheEntry* SequenceMostRecent = (SequenceMostRecentPtr != nullptr) ? (*SequenceMostRecentPtr) : nullptr;
219 Записывает в Entry.LessRecentSequence значение SequenceMostRecent
220 Если (SequenceMostRecent != nullptr)
222   Записывает в SequenceMostRecent->MoreRecentSequence значение &Entry
224 Иначе
227   Вызывает MapLeastRecentToSequence.Emplace(&Entry, Sequence)
229 Вызывает MapSequenceToMostRecentEntry.Emplace(Sequence, &Entry)
232 Если (LeastRecent == nullptr)
234   Записывает в LeastRecent значение &Entry
```

<a id="sym-451373"></a>

## FImgMediaGlobalCache::Unlink

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 238 · function

```
void FImgMediaGlobalCache::Unlink(const FName & Sequence,FImgMediaGlobalCacheEntry & Entry)
```

AST · строки 238–297

```
241 Если (Entry.LessRecent != nullptr)
243   Записывает в Entry.LessRecent->MoreRecent значение Entry.MoreRecent
245 Иначе
245   Если (LeastRecent == &Entry)
247     Записывает в LeastRecent значение Entry.MoreRecent
250 Если (Entry.MoreRecent != nullptr)
252   Записывает в Entry.MoreRecent->LessRecent значение Entry.LessRecent
254 Иначе
254   Если (MostRecent == &Entry)
256     Записывает в MostRecent значение Entry.LessRecent
259 Записывает в Entry.LessRecent значение nullptr
260 Записывает в Entry.MoreRecent значение nullptr
263 Если (Entry.LessRecentSequence != nullptr)
265   Записывает в Entry.LessRecentSequence->MoreRecentSequence значение Entry.MoreRecentSequence
267 Иначе
269   Вызывает MapLeastRecentToSequence.Remove(&Entry)
270   Если (Entry.MoreRecentSequence != nullptr)
272     Вызывает MapLeastRecentToSequence.Emplace(Entry.MoreRecentSequence, Sequence)
276 Если (Entry.MoreRecentSequence != nullptr)
278   Записывает в Entry.MoreRecentSequence->LessRecentSequence значение Entry.LessRecentSequence
280 Иначе
283   Объявляет — FImgMediaGlobalCacheEntry** MostRecentSequence = MapSequenceToMostRecentEntry.Find(Sequence);
284   Если (MostRecentSequence != nullptr)
286     Если (*MostRecentSequence == &Entry)
288       Вызывает MapSequenceToMostRecentEntry.Emplace(Sequence, Entry.LessRecentSequence)
293 Записывает в Entry.LessRecent значение nullptr
294 Записывает в Entry.LessRecentSequence значение nullptr
295 Записывает в Entry.MoreRecent значение nullptr
296 Записывает в Entry.MoreRecentSequence значение nullptr
```

<a id="sym-451374"></a>

## FImgMediaGlobalCache::Empty

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 299 · function

```
void FImgMediaGlobalCache::Empty()
```

AST · строки 299–315

```
301 Цикл с условием — while (LeastRecent != nullptr)
303   Объявляет — FImgMediaGlobalCacheEntry *Entry = LeastRecent;
304   Записывает в LeastRecent значение Entry->MoreRecent
306   Операция — delete Entry
309 Записывает в MostRecent значение nullptr
310 Записывает в CurrentSize значение 0
312 Вызывает MapSequenceToMostRecentEntry.Empty()
313 Вызывает MapLeastRecentToSequence.Empty()
314 Вызывает MapFrameToEntry.Empty()
```

<a id="sym-451375"></a>

## FImgMediaGlobalCache::UpdateSettings

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 317 · function

```
void FImgMediaGlobalCache::UpdateSettings(const UImgMediaSettings * Settings)
```

AST · строки 317–321

```
319 Записывает в MaxSize значение Settings->GlobalCacheSizeGB * 1024 * 1024 * 1024
320 Вызывает EnforceMaxSize(0)
```

<a id="sym-451376"></a>

## FImgMediaGlobalCache::OnDirectoryChanged

Plugins/Media/ImgMedia/Source/ImgMedia/Private/GlobalCache/ImgMediaGlobalCache.cpp, строка 325 · function

```
void FImgMediaGlobalCache::OnDirectoryChanged(const TArray<FFileChangeData> & InFileChanges)
```

AST · строки 325–346

```
327 Объявляет — FScopeLock Lock(&CriticalSection);
330 Перебор — for (FFileChangeData FileChangeData : InFileChanges)
333   Объявляет — int32* Index = MapFileToIndex.Find(FileChangeData.Filename);
334   Если (Index != nullptr)
337     Объявляет — FString SequenceString = FPaths::GetPath(FileChangeData.Filename).AppendChar(TEXT('/'));
338     Объявляет — FName SequenceName = FName(*SequenceString);
339     Объявляет — FImgMediaGlobalCacheEntry** CacheEntry = MapFrameToEntry.Find(TPair<FName, int32>(SequenceName, *Index));
340     Если ((CacheEntry != nullptr) && (*CacheEntry != nullptr))
342       Вызывает Remove(SequenceName, **CacheEntry)
```

<a id="sym-451377"></a>

## IImgMediaModulePrivate::Get

Plugins/Media/ImgMedia/Source/ImgMedia/Private/IImgMediaModulePrivate.h, строка 17 · function

```
IImgMediaModulePrivate * IImgMediaModulePrivate::Get()
```

AST · строки 17–20

```
19 Возвращает FModuleManager::GetModulePtr<IImgMediaModulePrivate>("ImgMedia")
```

<a id="sym-451378"></a>

## IImgMediaModulePrivate::GetOrLoad

Plugins/Media/ImgMedia/Source/ImgMedia/Private/IImgMediaModulePrivate.h, строка 26 · function

```
IImgMediaModulePrivate & IImgMediaModulePrivate::GetOrLoad()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked<IImgMediaModulePrivate>("ImgMedia")
```

<a id="sym-451379"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogImgMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-451380"></a>

## FImgMediaThreadPool::FImgMediaThreadPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 34 · function

```
FImgMediaThreadPool::FImgMediaThreadPool()
```

AST · строки 34–38

```
34 Инициализирует — : Pool(nullptr), bHasInit(false)
37 Пустое тело функции.
```

<a id="sym-451381"></a>

## FImgMediaThreadPool::~FImgMediaThreadPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 40 · function

```
FImgMediaThreadPool::~FImgMediaThreadPool()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Reset()
```

<a id="sym-451382"></a>

## FImgMediaThreadPool::Reset

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 45 · function

```
void FImgMediaThreadPool::Reset()
```

AST · строки 45–55

```
47 Объявляет — FScopeLock Lock(&CriticalSection);
48 Если (Pool != nullptr)
50   Вызывает Pool->Destroy()
51   Записывает в Pool значение nullptr
54 Записывает в bHasInit значение false
```

<a id="sym-451383"></a>

## FImgMediaThreadPool::GetThreadPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 57 · function

```
FQueuedThreadPool * FImgMediaThreadPool::GetThreadPool()
```

AST · строки 57–79

```
59 Объявляет — FScopeLock Lock(&CriticalSection);
60 Если (bHasInit)
62   Возвращает Pool
66 Если (FPlatformProcess::SupportsMultithreading())
69   Объявляет — const int32 ThreadPoolSize = 1;
70   Объявляет — const uint32 StackSize = 128 * 1024;
72   Записывает в Pool значение FQueuedThreadPool::Allocate()
73   Вызывает verify(Pool->Create(ThreadPoolSize, StackSize, TPri_Normal))
76 Записывает в bHasInit значение true
78 Возвращает Pool
```

<a id="sym-451384"></a>

## GetImgMediaThreadPoolSlow

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 89 · function

```
FQueuedThreadPool * GetImgMediaThreadPoolSlow()
```

Возвращает результат ImgMediaThreadPool.GetThreadPool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает ImgMediaThreadPool.GetThreadPool()
```

<a id="sym-451385"></a>

## FImgMediaModule::FImgMediaModule

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 105 · function

```
FImgMediaModule::FImgMediaModule()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-451386"></a>

## FImgMediaModule::CreatePlayer

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 111 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FImgMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 111–126

```
113 Если (!Scheduler.IsValid())
115   Вызывает InitScheduler()
117 Если (!GlobalCache.IsValid())
119   Вызывает InitGlobalCache()
122 Объявляет — TSharedPtr<FImgMediaPlayer, ESPMode::ThreadSafe> Player = MakeShared<FImgMediaPlayer, ESPMode::ThreadSafe>(EventSink, Scheduler.ToSharedRef(), GlobalCache.ToSharedRef());
123 Вызывает OnImgMediaPlayerCreated.Broadcast(Player)
125 Возвращает Player
```

<a id="sym-451387"></a>

## FImgMediaModule::GetSceneViewExtension

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 128 · function

```
const TSharedPtr<FImgMediaSceneViewExtension,ESPMode::ThreadSafe> & FImgMediaModule::GetSceneViewExtension() const
```

Границы Ctags · строки 128–131

```
130 Возвращает SceneViewExtension
```

<a id="sym-451388"></a>

## FImgMediaModule::StartupModule

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 137 · function

```
void FImgMediaModule::StartupModule()
```

AST · строки 137–158

```
140 Объявляет — FMediaSourceSpawnDelegate SpawnDelegate = FMediaSourceSpawnDelegate::CreateRaw(this, &FImgMediaModule::SpawnMediaSourceForString);
143 Перебор — for (const FString& Ext : FileExtensions)
145   Вызывает UMediaSource::RegisterSpawnFromFileExtension(Ext, SpawnDelegate)
148 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FImgMediaModule::OnPostEngineInit)
149 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddRaw(this, &FImgMediaModule::OnAllModuleLoadingPhasesComplete)
150 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FImgMediaModule::OnEnginePreExit)
152 Вызывает ConsoleCmds.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("ImgMedia.EmptyGlobalCache"), TEXT("Empty the ImgMedia Module's global cache."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FImgMediaModule::EmptyGlobalCacheCommand), ECVF_Default ))
```

<a id="sym-451389"></a>

## FImgMediaModule::ShutdownModule

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 160 · function

```
void FImgMediaModule::ShutdownModule()
```

AST · строки 160–186

```
162 Перебор — for (IConsoleObject* ConsoleCmd : ConsoleCmds)
164   Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleCmd)
166 Вызывает ConsoleCmds.Empty()
169 Перебор — for (const FString& Ext : FileExtensions)
171   Вызывает UMediaSource::UnregisterSpawnFromFileExtension(Ext)
174 Вызывает UnregisterTmvMediaFactories()
176 Вызывает Scheduler.Reset()
177 Вызывает GlobalCache.Reset()
179 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
180 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.RemoveAll(this)
181 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
183 Ветка препроцессора — #if USE_IMGMEDIA_DEALLOC_POOL
184   Вызывает ImgMediaThreadPool.Reset()
```

<a id="sym-451390"></a>

## FImgMediaModule::OnPostEngineInit

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 190 · function

```
void FImgMediaModule::OnPostEngineInit()
```

AST · строки 190–193

```
192 Записывает в SceneViewExtension значение FSceneViewExtensions::NewExtension<FImgMediaSceneViewExtension>()
```

<a id="sym-451391"></a>

## FImgMediaModule::OnAllModuleLoadingPhasesComplete

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 195 · function

```
void FImgMediaModule::OnAllModuleLoadingPhasesComplete()
```

Передаёт управление RegisterTmvMediaFactories без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает RegisterTmvMediaFactories()
```

<a id="sym-451392"></a>

## FImgMediaModule::RegisterTmvMediaFactories

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 201 · function

```
void FImgMediaModule::RegisterTmvMediaFactories()
```

AST · строки 201–253

```
203 Объявляет — const ITmvMediaModule* TmvMediaModule = ITmvMediaModule::Get();
204 Если (!TmvMediaModule)
206   Завершает вызов без значения
209 Объявляет — FMediaSourceSpawnDelegate SpawnDelegate = FMediaSourceSpawnDelegate::CreateRaw(this, &FImgMediaModule::SpawnMediaSourceForString);
213 Объявляет — TArray<TWeakPtr<ITmvMediaDecoderFactory, ESPMode::ThreadSafe>> DecoderFactories;
214 Вызывает TmvMediaModule->GetDecoderFactories(DecoderFactories)
216 Перебор — for (const TWeakPtr<ITmvMediaDecoderFactory, ESPMode::ThreadSafe>& DecoderFactoryWeak : DecoderFactories)
218   Если (const TSharedPtr<ITmvMediaDecoderFactory> DecoderFactory = DecoderFactoryWeak.Pin())
220     Перебор — for (const FString& Extension : DecoderFactory->GetSupportedFileExtensions())
222       Если (!TmvMediaFileExtensions.Contains(Extension))
224         Вызывает UMediaSource::RegisterSpawnFromFileExtension(Extension, SpawnDelegate)
225         Вызывает TmvMediaFileExtensions.Add(Extension)
234 Объявляет — TArray<TWeakPtr<ITmvMediaDemuxerFactory, ESPMode::ThreadSafe>> DemuxerFactories;
235 Вызывает TmvMediaModule->GetDemuxerFactories(DemuxerFactories)
237 Перебор — for (const TWeakPtr<ITmvMediaDemuxerFactory, ESPMode::ThreadSafe>& DemuxerFactoryWeak : DemuxerFactories)
239   Если (const TSharedPtr<ITmvMediaDemuxerFactory> DemuxerFactory = DemuxerFactoryWeak.Pin())
241     Перебор — for (const FString& Extension : DemuxerFactory->GetSupportedContainerFormats())
243       Если (!TmvMediaFileExtensions.Contains(Extension))
245         Вызывает UMediaSource::RegisterSpawnFromFileExtension(Extension, SpawnDelegate)
246         Вызывает TmvMediaFileExtensions.Add(Extension)
247         Вызывает TmvMediaContainerExtensions.Add(Extension)
```

<a id="sym-451393"></a>

## FImgMediaModule::UnregisterTmvMediaFactories

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 255 · function

```
void FImgMediaModule::UnregisterTmvMediaFactories()
```

AST · строки 255–261

```
257 Перебор — for (const FString& Extension : TmvMediaFileExtensions)
259   Вызывает UMediaSource::UnregisterSpawnFromFileExtension(Extension)
```

<a id="sym-451394"></a>

## FImgMediaModule::OnEnginePreExit

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 263 · function

```
void FImgMediaModule::OnEnginePreExit()
```

Передаёт управление SceneViewExtension.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает SceneViewExtension.Reset()
```

<a id="sym-451395"></a>

## FImgMediaModule::InitScheduler

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 268 · function

```
void FImgMediaModule::InitScheduler()
```

AST · строки 268–280

```
271 Записывает в Scheduler значение MakeShared<FImgMediaScheduler, ESPMode::ThreadSafe>()
272 Вызывает Scheduler->Initialize()
274 Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>("Media");
276 Если (MediaModule != nullptr)
278   Вызывает MediaModule->GetClock().AddSink(Scheduler.ToSharedRef())
```

<a id="sym-451396"></a>

## FImgMediaModule::InitGlobalCache

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 282 · function

```
void FImgMediaModule::InitGlobalCache()
```

AST · строки 282–287

```
285 Записывает в GlobalCache значение MakeShared<FImgMediaGlobalCache, ESPMode::ThreadSafe>()
286 Вызывает GlobalCache->Initialize()
```

<a id="sym-451397"></a>

## FImgMediaModule::EmptyGlobalCacheCommand

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 289 · function

```
void FImgMediaModule::EmptyGlobalCacheCommand(const TArray<FString> & InArgs)
```

AST · строки 289–300

```
291 Если (GlobalCache)
293   Вызывает GlobalCache->EmptyCache()
294   Вызывает UE_LOGF(LogImgMedia, Log, "GlobalCache Emptied.")
296 Иначе
298   Вызывает UE_LOGF(LogImgMedia, Warning, "Unable to empty GlobalCache. It is either deleted or not created yet.")
```

<a id="sym-451398"></a>

## FImgMediaModule::SpawnMediaSourceForString

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 308 · function

```
UMediaSource * FImgMediaModule::SpawnMediaSourceForString(const FString & MediaPath,UObject * Outer) const
```

AST · строки 308–322

```
311 Если (TmvMediaContainerExtensions.Contains(FPaths::GetExtension(MediaPath)))
313   Объявляет — TObjectPtr<UFileMediaSource> FileMediaSource = NewObject<UFileMediaSource>(Outer, NAME_None, RF_Transactional);
314   Вызывает FileMediaSource->SetFilePath(MediaPath)
315   Возвращает FileMediaSource
319 Объявляет — TObjectPtr<UImgMediaSource> ImgMediaSource = NewObject<UImgMediaSource>(Outer, NAME_None, RF_Transactional);
320 Вызывает ImgMediaSource->SetSequencePath(MediaPath)
321 Возвращает ImgMediaSource
```

<a id="sym-451399"></a>

## IMPLEMENT_MODULE

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaModule.cpp, строка 351 · prototype

```
IMPLEMENT_MODULE(FImgMediaModule,ImgMedia)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-451400"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaPrivate.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogImgMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for this module.
```

<a id="sym-451401"></a>

## GetImgMediaThreadPoolSlow

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaPrivate.h, строка 29 · prototype

```
FQueuedThreadPool * GetImgMediaThreadPoolSlow()
```

[Разбор связанной реализации](symbols-0452.md#sym-451384)

Комментарий исходника

```
Thread pool used for deleting image frame buffers.
```

<a id="sym-451402"></a>

## __anon38e2cdbb0102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaSceneViewExtension.cpp, строка 26 · function

```
__anon38e2cdbb0102(IConsoleVariable* CVar)
```

Лямбда AST · строки 26–34

```
25 Захват лямбды — []
27 Если (CVar->GetBool())
29   Объявляет — FNotificationInfo Info(LOCTEXT("EnableUpscalingNotification", "Tile calculation enabled for Display Cluster Inner Viewports exclusively.\nUse Mip Upscaling option on Media Plate to fill empty texture areas with lower quality data."));
31   Записывает в Info.ExpireDuration значение 5.0f
32   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-451403"></a>

## __anon38e2cdbb0211::IsViewFamilyFilteredOut

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaSceneViewExtension.cpp, строка 45 · function

```
bool __anon38e2cdbb0211::IsViewFamilyFilteredOut(const FSceneViewFamily & InViewFamily)
```

AST · строки 45–49

```
47 Возвращает CVarImgMediaProcessTilesInnerOnly.GetValueOnGameThread() && !(InViewFamily.ProfileDescription.Contains("_icvfx_") && InViewFamily.ProfileDescription.Contains("_incamera"))
```

<a id="sym-451404"></a>

## FImgMediaSceneViewExtension::FImgMediaSceneViewExtension

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaSceneViewExtension.cpp, строка 52 · function

```
FImgMediaSceneViewExtension::FImgMediaSceneViewExtension(const FAutoRegister & AutoReg)
```

AST · строки 52–57

```
53 Инициализирует — : FSceneViewExtensionBase(AutoReg) , CachedViewInfos() , DisplayResolutionCachedViewInfos()
56 Пустое тело функции.
```

<a id="sym-451405"></a>

## FImgMediaSceneViewExtension::~FImgMediaSceneViewExtension

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaSceneViewExtension.cpp, строка 59 · function

```
FImgMediaSceneViewExtension::~FImgMediaSceneViewExtension()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-451406"></a>

## FImgMediaSceneViewExtension::GetViewInfos

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaSceneViewExtension.cpp, строка 63 · function

```
TArray<FImgMediaViewInfo> FImgMediaSceneViewExtension::GetViewInfos(EMediaTextureTargetViewResolution InTargetViewResolutionMask) const
```

AST · строки 63–84

```
65 Объявляет — FScopeLock Lock(&ViewInfosMutex);
67 Объявляет — TArray<FImgMediaViewInfo> ViewInfos;
71 Объявляет — const bool bDisplayCacheIsEmpty = DisplayResolutionCachedViewInfos.IsEmpty();
72 Если (EnumHasAllFlags(InTargetViewResolutionMask, EMediaTextureTargetViewResolution::RenderResolution) || bDisplayCacheIsEmpty)
75   Вызывает ViewInfos.Append(CachedViewInfos)
77 Если (EnumHasAllFlags(InTargetViewResolutionMask, EMediaTextureTargetViewResolution::DisplayResolution) && !bDisplayCacheIsEmpty)
80   Вызывает ViewInfos.Append(DisplayResolutionCachedViewInfos)
83 Возвращает ViewInfos
```

<a id="sym-451407"></a>

## FImgMediaSceneViewExtension::BeginRenderViewFamily

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaSceneViewExtension.cpp, строка 86 · function

```
void FImgMediaSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 86–146

```
88 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FImgMediaSceneViewExtension::BeginRenderViewFamily)
91 Объявляет — FScopeLock Lock(&ViewInfosMutex);
96 Объявляет — const uint64 CurrentFrameNumber = GFrameNumber;
97 Если (CurrentFrameNumber != LastFrameNumber)
99   Вызывает ResetViewInfoCache_NoLock()
100   Записывает в LastFrameNumber значение CurrentFrameNumber
103 Перебор — for (const FSceneView* View : InViewFamily.Views)
105   Если (View != nullptr)
107     Вызывает CacheViewInfo_NoLock(InViewFamily, *View)
114 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
115   Объявляет — static const IConsoleVariable* CVarMipMapDebug = IConsoleManager::Get().FindConsoleVariable(TEXT("ImgMedia.MipMapDebug"));
117   Если (!IsViewFamilyFilteredOut(InViewFamily) && GEngine != nullptr && CVarMipMapDebug != nullptr && CVarMipMapDebug->GetBool())
121     Вызывает GEngine->AddOnScreenDebugMessage(static_cast<int32>(0xF1A33044u), 0.25f, FColor::Yellow, *FString::Printf(TEXT("GFrameCounter: %llu"), static_cast<unsigned long long>(GFrameCounter)))
124     Объявляет — const FString ViewName = InViewFamily.ProfileDescription.IsEmpty() ? TEXT("View") : InViewFamily.ProfileDescription;
125     Перебор — for (const FSceneView* View : InViewFamily.Views)
127       Если (View == nullptr)
129         Переходит к следующей итерации — continue;
131       Объявляет — int32 Key = -1;
132       Объявляет — float TimeToDisplay = 0.0f;
133       Если (View->State)
135         Записывает в Key значение View->State->GetViewKey()
136         Записывает в TimeToDisplay значение 0.25f
138       Вызывает GEngine->AddOnScreenDebugMessage(Key, TimeToDisplay, FColor::Cyan, *FString::Printf(TEXT("%s location: [%s], direction: [%s]"), *ViewName, *View->ViewMatrices.GetViewOrigin().ToString(), *View->GetViewDirection().ToString()))
```

<a id="sym-451408"></a>

## FImgMediaSceneViewExtension::GetPriority

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaSceneViewExtension.cpp, строка 148 · function

```
int32 FImgMediaSceneViewExtension::GetPriority() const
```

AST · строки 148–152

```
151 Возвращает MIN_int32
```

<a id="sym-451409"></a>

## FImgMediaSceneViewExtension::CacheViewInfo_NoLock

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaSceneViewExtension.cpp, строка 154 · function

```
void FImgMediaSceneViewExtension::CacheViewInfo_NoLock(FSceneViewFamily & InViewFamily,const FSceneView & View)
```

AST · строки 154–268

```
156 Если (IsViewFamilyFilteredOut(InViewFamily))
158   Завершает вызов без значения
160 Объявляет — static const auto CVarMinAutomaticViewMipBiasOffset = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.ViewTextureMipBias.Offset"));
161 Объявляет — static const auto CVarMinAutomaticViewMipBias = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.ViewTextureMipBias.Min"));
162 Объявляет — const float FieldOfViewMultiplier = CVarImgMediaFieldOfViewMultiplier.GetValueOnGameThread();
164 Объявляет — float ResolutionFraction = InViewFamily.SecondaryViewFraction;
166 Если (InViewFamily.GetScreenPercentageInterface())
168   Объявляет — DynamicRenderScaling::TMap<float> UpperBounds = InViewFamily.GetScreenPercentageInterface()->GetResolutionFractionsUpperBound();
169   Обновляет ResolutionFraction операцией *= с UpperBounds[GDynamicPrimaryResolutionFraction]
172 Объявляет — FImgMediaViewInfo Info;
173 Записывает в Info.Location значение View.ViewMatrices.GetViewOrigin()
174 Записывает в Info.ViewDirection значение View.GetViewDirection()
175 Записывает в Info.ViewProjectionMatrix значение View.ViewMatrices.GetWorldToClip()
183 Объявляет — UE::Math::TIntRect<int64> ConstrainedViewportRect64(View.UnscaledViewRect);
184 Записывает в ConstrainedViewportRect64 значение ConstrainedViewportRect64.Scale(ResolutionFraction)
186 Если (!IntFitsIn<int32>(ConstrainedViewportRect64.Min.X) || !IntFitsIn<int32>(ConstrainedViewportRect64.Min.Y) || !IntFitsIn<int32>(ConstrainedViewportRect64.Max.X) || !IntFitsIn<int32>(ConstrainedViewportRect64.Max.Y))
191   Вызывает UE_LOGF(LogImgMedia, Error, "Scaled view rect is out of bounds. Original UnscaledViewRect: Min: %d x %d, Max: %d x %d, Screen Percentage: %f", View.UnscaledViewRect.Min.X, View.UnscaledViewRect.Min.Y, View.UnscaledViewRect.Max.X, View.UnscaledViewRect.Max.Y, ResolutionFraction)
199 Записывает в Info.ViewportRect значение FIntRect( FIntPoint((int32)ConstrainedViewportRect64.Min.X, (int32)ConstrainedViewportRect64.Min.Y), FIntPoint((int32)ConstrainedViewportRect64.Max.X, (int32)ConstrainedViewportRect64.Max.Y) )
206 Если (FMath::IsNearlyEqual(FieldOfViewMultiplier, 1.0f))
208   Записывает в Info.OverscanViewProjectionMatrix значение Info.ViewProjectionMatrix
210 Иначе
212   Объявляет — FMatrix AdjustedProjectionMatrix = View.ViewMatrices.GetViewToClip();
214   Объявляет — const double HalfHorizontalFOV = FMath::Atan(1.0 / AdjustedProjectionMatrix.M[0][0]);
215   Объявляет — const double HalfVerticalFOV = FMath::Atan(1.0 / AdjustedProjectionMatrix.M[1][1]);
217   Записывает в AdjustedProjectionMatrix.M[0][0] значение 1.0 / FMath::Tan(HalfHorizontalFOV * FieldOfViewMultiplier)
218   Записывает в AdjustedProjectionMatrix.M[1][1] значение 1.0 / FMath::Tan(HalfVerticalFOV * FieldOfViewMultiplier)
220   Записывает в Info.OverscanViewProjectionMatrix значение View.ViewMatrices.GetWorldToView() * AdjustedProjectionMatrix
224 Если (View.ShowOnlyPrimitives.IsSet())
226   Записывает в Info.bPrimitiveHiddenMode значение false
227   Записывает в Info.PrimitiveComponentIds значение View.ShowOnlyPrimitives.GetValue()
229 Иначе
231   Записывает в Info.bPrimitiveHiddenMode значение true
232   Записывает в Info.PrimitiveComponentIds значение View.HiddenPrimitives
237 Если (View.PrimaryScreenPercentageMethod == EPrimaryScreenPercentageMethod::TemporalUpscale)
239   Объявляет — const float EffectivePrimaryResolutionFraction = float(Info.ViewportRect.Width()) / (View.UnscaledViewRect.Width() * InViewFamily.SecondaryViewFraction);
240   Записывает в Info.MaterialTextureMipBias значение -(FMath::Max(-FMath::Log2(EffectivePrimaryResolutionFraction), 0.0f)) + CVarMinAutomaticViewMipBiasOffset->GetValueOnGameThread()
241   Записывает в Info.MaterialTextureMipBias значение FMath::Max(Info.MaterialTextureMipBias, CVarMinAutomaticViewMipBias->GetValueOnGameThread())
243   Если (!ensureMsgf(!FMath::IsNaN(Info.MaterialTextureMipBias) && FMath::IsFinite(Info.MaterialTextureMipBias), TEXT("Calculated material texture mip bias is invalid, defaulting to zero.")))
245     Записывает в Info.MaterialTextureMipBias значение 0.0f
248 Иначе
250   Записывает в Info.MaterialTextureMipBias значение 0.0f
254 Объявляет — const bool bIsDisplayResolutionDifferent = !FMath::IsNearlyEqual(ResolutionFraction, InViewFamily.SecondaryViewFraction);
255 Если (bIsDisplayResolutionDifferent)
257   Объявляет — FImgMediaViewInfo PostUpscaleVirtualInfo = Info;
258   Записывает в PostUpscaleVirtualInfo.MaterialTextureMipBias значение 0.0f
259   Записывает в PostUpscaleVirtualInfo.ViewportRect значение FIntRect(0, 0, FMath::CeilToInt(View.UnscaledViewRect.Width() * InViewFamily.SecondaryViewFraction), FMath::CeilToInt(View.UnscaledViewRect.Height() * InViewFamily.SecondaryViewFraction) )
264   Вызывает DisplayResolutionCachedViewInfos.Add(MoveTemp(PostUpscaleVirtualInfo))
267 Вызывает CachedViewInfos.Add(MoveTemp(Info))
```

<a id="sym-451410"></a>

## FImgMediaSceneViewExtension::ResetViewInfoCache_NoLock

Plugins/Media/ImgMedia/Source/ImgMedia/Private/ImgMediaSceneViewExtension.cpp, строка 270 · function

```
void FImgMediaSceneViewExtension::ResetViewInfoCache_NoLock()
```

AST · строки 270–274

```
272 Вызывает CachedViewInfos.Reset()
273 Вызывает DisplayResolutionCachedViewInfos.Reset()
```

<a id="sym-451411"></a>

## ImgMediaLoader::CheckAndUpdateImgDimensions

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 68 · function

```
void ImgMediaLoader::CheckAndUpdateImgDimensions(FIntPoint & InOutSequenceDim,const FIntPoint & InNewDim)
```

AST · строки 68–78

```
70 Если (InOutSequenceDim != InNewDim)
73   Вызывает UE_LOGF(LogImgMedia, Warning, "Image sequence has inconsistent dimensions. The original sequence dimension (%dx%d) is changed to the new dimension (%dx%d).", InOutSequenceDim.X, InOutSequenceDim.Y, InNewDim.X, InNewDim.Y)
76   Записывает в InOutSequenceDim значение InNewDim
```

<a id="sym-451412"></a>

## ImgMediaLoader::IsCachedFrameInRange

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 81 · function

```
bool ImgMediaLoader::IsCachedFrameInRange(int32 CurrentFrame,int32 OriginFrame,int32 OffsetCount,int32 TotalNumFrames,float PlayRate,bool bInIsPaused)
```

AST · строки 81–107

```
83 Если (OffsetCount <= 0)
85   Возвращает false
88 Вызывает ensure(CurrentFrame >= 0 && CurrentFrame < TotalNumFrames)
89 Вызывает ensure(OriginFrame >= 0 && OriginFrame < TotalNumFrames)
91 Объявляет — const int32 PlayRateSign = (PlayRate >= 0.0f) ? 1 : -1;
95 Объявляет — const int32 StartOffset = bInIsPaused ? 0 : 1;
97 Цикл — for (int32 Offset = StartOffset; Offset <= OffsetCount; ++Offset)
99   Объявляет — int32 OffsetFrame = FMath::WrapExclusive(OriginFrame + PlayRateSign * Offset, 0, TotalNumFrames);
100   Если (OffsetFrame == CurrentFrame)
102     Возвращает true
106 Возвращает false
```

<a id="sym-451413"></a>

## FImgMediaLoaderBandwidth::FImgMediaLoaderBandwidth

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 110 · function

```
FImgMediaLoaderBandwidth::FImgMediaLoaderBandwidth()
```

AST · строки 110–118

```
111 Инициализирует — : Current(0) , Effective(0) , Required(0) , ReadTimeCache() , ReadTimeCacheIndex(0)
116 Пустое тело функции.
```

<a id="sym-451414"></a>

## FImgMediaLoaderBandwidth::Update

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 120 · function

```
void FImgMediaLoaderBandwidth::Update(const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> & Frame,double WorkTime)
```

AST · строки 120–171

```
122 Объявляет — static constexpr int32 READ_TIME_CACHE_MAX = 64;
124 Объявляет — const FImgMediaFrameInfo FrameInfo = Frame->GetInfo();
126 Объявляет — SIZE_T BytesLoaded = FrameInfo.UncompressedSize;
127 Записывает в Current значение (float)BytesLoaded / WorkTime
129 Если (FrameInfo.bHasTiles)
131   Объявляет — int32 TotalNumTiles = 0;
133   Цикл — for (int32 MipLevel = 0; MipLevel < FrameInfo.NumMipLevels; ++MipLevel)
135     Объявляет — const int32 MipLevelDiv = 1 << MipLevel;
136     Объявляет — int32 NumTilesX = FMath::Max(1, FMath::CeilToInt(float(FrameInfo.NumTiles.X) / MipLevelDiv));
137     Объявляет — int32 NumTilesY = FMath::Max(1, FMath::CeilToInt(float(FrameInfo.NumTiles.Y) / MipLevelDiv));
138     Обновляет TotalNumTiles операцией += с NumTilesX * NumTilesY
142   Обновляет Current операцией *= с (float)Frame->NumTilesRead / FMath::Max(1, TotalNumTiles)
146 Если (ReadTimeCache.Num() == READ_TIME_CACHE_MAX)
148   Записывает в ReadTimeCache[ReadTimeCacheIndex] значение TPairInitializer(FPlatformTime::Seconds(), WorkTime)
149   Записывает в ReadTimeCacheIndex значение (ReadTimeCacheIndex + 1) % READ_TIME_CACHE_MAX
151 Иначе
153   Вызывает ReadTimeCache.Emplace(FPlatformTime::Seconds(), WorkTime)
157 Объявляет — double IntervalStart = TNumericLimits<double>::Max();
158 Объявляет — double IntervalEnd = TNumericLimits<double>::Lowest();
159 Объявляет — double TotalReadTime = 0.0;
161 Перебор — for (const TPair<double, double>& Pair : ReadTimeCache)
163   Объявляет — double CachedTimestamp = Pair.Key;
164   Объявляет — double CachedReadTime = Pair.Value;
165   Записывает в IntervalStart значение FMath::Min(IntervalStart, CachedTimestamp - CachedReadTime)
166   Записывает в IntervalEnd значение FMath::Max(IntervalEnd, CachedTimestamp)
167   Обновляет TotalReadTime операцией += с CachedReadTime
170 Записывает в Effective значение (TotalReadTime / (IntervalEnd - IntervalStart)) * Current
```

<a id="sym-451415"></a>

## FImgMediaLoaderBandwidth::EmptyCache

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 173 · function

```
void FImgMediaLoaderBandwidth::EmptyCache()
```

AST · строки 173–177

```
175 Вызывает ReadTimeCache.Empty(ReadTimeCache.Max())
176 Записывает в ReadTimeCacheIndex значение 0
```

<a id="sym-451416"></a>

## FImgMediaLoader::FImgMediaLoader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 182 · function

```
FImgMediaLoader::FImgMediaLoader(const TSharedRef<FImgMediaScheduler,ESPMode::ThreadSafe> & InScheduler,const TSharedRef<FImgMediaGlobalCache,ESPMode::ThreadSafe> & InGlobalCache,const TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> & InSourceColorSettings,bool bInFillGapsInSequence,const FString & InLayerName,const FImgMediaLoaderSmartCacheSettings & InSmartCacheSettings,IMediaEventSink * InEventSink,const FGuid & InPlayerGuid)
```

AST · строки 182–228

```
190 Инициализирует — : Frames(1) , Initialized(false) , bFillGapsInSequence(bInFillGapsInSequence) , TilingDescription() , NumLoadAhead(0) , NumLoadBehind(0) , NumFramesToLoad(0) , NumMipLevels(1) , NumBytesPerPixel(0) , Scheduler(InScheduler) , GlobalCache(InGlobalCache) , TileVisibilityResolver(MakeShared<FImgMediaTileVisibilityResolver, ESPMode::ThreadSafe>()) , SourceColorSettings(InSourceColorSettings) , LayerName(InLayerName) , SequenceDim(FIntPoint::ZeroValue) , SequenceDuration(FTimespan::Zero()) , SequenceFrameRate(0, 0) , LastRequestedFrame(INDEX_NONE) , EventSink(InEventSink) , PlayerGuid(InPlayerGuid) , RetryCount(0) , NextFrameNumberJobID(0) , UseGlobalCache(false) , SmartCacheSettings(InSmartCacheSettings) , bIsPlaybackBlocking(false) , bIsBandwidthThrottlingEnabled(true) , bIsSkipFramesEnabled(false) , SkipFramesCounter(0) , SkipFramesLevel(0) #if WITH_EDITOR , Bandwidth()
223 Вызывает ResetFetchLogic()
224 Вызывает QueuedSampleFetch.LastTimeStamp.SetTimeAndIndexValue(FTimespan::Zero(), 0)
225 Записывает в QueuedSampleFetch.LastDuration значение FTimespan::Zero()
227 Вызывает UE_LOGF(LogImgMedia, Verbose, "Loader %p [%ls]: Created", this, *PlayerGuid.ToString())
```

<a id="sym-451417"></a>

## FImgMediaLoader::~FImgMediaLoader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 231 · function

```
FImgMediaLoader::~FImgMediaLoader()
```

AST · строки 231–250

```
233 Вызывает UE_LOGF(LogImgMedia, Verbose, "Loader %p [%ls]: Destroyed", this, *PlayerGuid.ToString())
236 Перебор — for (auto Work : WorkPool)
238   Операция — delete Work
241 Вызывает WorkPool.Empty()
245 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImgMedia_LoaderReleaseCache)
247 Вызывает Frames.Empty()
248 Вызывает PendingFrameNumbers.Empty()
```

<a id="sym-451418"></a>

## FImgMediaLoader::TickFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 252 · function

```
void FImgMediaLoader::TickFrame()
```

AST · строки 252–274

```
254 Если (!TileVisibilityResolver.IsValid())
256   Завершает вызов без значения
261 Если (CVarImgMediaMipMapDebugEnable.GetValueOnGameThread())
263   Вызывает TileVisibilityResolver->AddVisibilitySnapshotDebugOverlay()
265 Вызывает TileVisibilityResolver->InvalidateSnapshot()
269 Объявляет — const bool bShouldRefresh = bIsPaused || GetNumImages() == 1;
270 Если (bShouldRefresh && LastRequestedFrame != INDEX_NONE && CVarImgMediaPausedRefreshEnabled.GetValueOnGameThread())
272   Вызывает Update(LastRequestedFrame, 0.0f, LastRequestedLoop)
```

<a id="sym-451419"></a>

## FImgMediaLoader::GetBitRate

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 280 · function

```
uint64 FImgMediaLoader::GetBitRate() const
```

AST · строки 280–284

```
282 Объявляет — FScopeLock Lock(&CriticalSection);
283 Возвращает SequenceDim.X * SequenceDim.Y * NumBytesPerPixel * 8 * SequenceFrameRate.AsDecimal()
```

<a id="sym-451420"></a>

## FImgMediaLoader::GetBusyTimeRanges

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 287 · function

```
void FImgMediaLoader::GetBusyTimeRanges(TRangeSet<FTimespan> & OutRangeSet) const
```

AST · строки 287–297

```
289 Объявляет — FScopeLock Lock(&CriticalSection);
290 Объявляет — TArray<int32> FrameNumbers;
291 Вызывает FrameNumbers.Reserve(QueuedFrameNumbers.Num())
292 Перебор — for (const auto& Entry : QueuedFrameNumbers)
294   Вызывает FrameNumbers.Push(Entry.Frame)
296 Вызывает FrameNumbersToTimeRanges(FrameNumbers, OutRangeSet)
```

<a id="sym-451421"></a>

## FImgMediaLoader::GetCompletedTimeRanges

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 300 · function

```
void FImgMediaLoader::GetCompletedTimeRanges(TRangeSet<FTimespan> & OutRangeSet) const
```

AST · строки 300–314

```
302 Объявляет — FScopeLock Lock(&CriticalSection);
304 Объявляет — TArray<int32> CompletedFrames;
305 Если (UseGlobalCache)
307   Вызывает GlobalCache->GetIndices(SequenceName, CompletedFrames)
309 Иначе
311   Вызывает Frames.GetKeys(CompletedFrames)
313 Вызывает FrameNumbersToTimeRanges(CompletedFrames, OutRangeSet)
```

<a id="sym-451422"></a>

## FImgMediaLoader::GetImagePath

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 316 · function

```
const FString & FImgMediaLoader::GetImagePath(int32 FrameNumber,int32 MipLevel) const
```

Границы Ctags · строки 316–330

```
318 Если ((MipLevel < 0) || (MipLevel >= ImagePaths.Num() || (FrameNumber < 0) || (FrameNumber >= ImagePaths[MipLevel].Num())))
321   Вызывает UE_LOGF(LogImgMedia, Error, "Loader %p: GetImagePath has wrong parameters, FrameNumber:%d MipLevel:%d.", this, FrameNumber, MipLevel)
323   Объявляет — static FString EmptyString(TEXT(""));
324   Возвращает EmptyString
326 Иначе
328   Возвращает ImagePaths[MipLevel][FrameNumber]
```

<a id="sym-451423"></a>

## FImgMediaLoader::ResetFetchLogic

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 333 · function

```
void FImgMediaLoader::ResetFetchLogic()
```

AST · строки 333–339

```
335 Записывает в QueuedSampleFetch.LoopIndex значение 0
337 Записывает в SkipFramesCounter значение 0
338 Записывает в SkipFramesLevel значение 0
```

<a id="sym-451424"></a>

## FImgMediaLoader::HasMipsOrTilesEnabled

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 341 · function

```
bool FImgMediaLoader::HasMipsOrTilesEnabled() const
```

AST · строки 341–345

```
343 Объявляет — const bool bHasResolverProviders = TileVisibilityResolver.IsValid() && TileVisibilityResolver->HasProviders();
344 Возвращает bHasResolverProviders && (NumMipLevels > 1 || IsTiled())
```

<a id="sym-451425"></a>

## FImgMediaLoader::SetIsPlaybackBlocking

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 347 · function

```
void FImgMediaLoader::SetIsPlaybackBlocking(bool bIsBlocking)
```

AST · строки 347–351

```
349 Записывает в bIsPlaybackBlocking значение bIsBlocking
350 Вызывает UpdateBandwidthThrottling()
```

<a id="sym-451426"></a>

## FImgMediaLoader::SetIsPaused

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 353 · function

```
void FImgMediaLoader::SetIsPaused(bool bInIsPaused)
```

AST · строки 353–363

```
355 Объявляет — const bool bWasPaused = bIsPaused.exchange(bInIsPaused, std::memory_order_relaxed);
356 Ветка препроцессора — #if WITH_EDITOR
357   Если (bInIsPaused && !bWasPaused)
360     Вызывает Bandwidth.EmptyCache()
```

<a id="sym-451427"></a>

## FImgMediaLoader::Flush

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 365 · function

```
void FImgMediaLoader::Flush()
```

AST · строки 365–371

```
367 Вызывает ResetFetchLogic()
369 Вызывает QueuedSampleFetch.LastTimeStamp.SetSequenceIndex(0)
370 Вызывает QueuedSampleFetch.LastTimeStamp.SetLoopIndex(0)
```

<a id="sym-451428"></a>

## FImgMediaLoader::Seek

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 373 · function

```
void FImgMediaLoader::Seek(const FMediaTimeStamp & SeekTarget,bool bReverse)
```

AST · строки 373–378

```
375 Вызывает ResetFetchLogic()
376 Вызывает QueuedSampleFetch.LastTimeStamp.SetTimeAndIndexValue(SeekTarget.Time, SeekTarget.GetIndexValue())
377 Записывает в QueuedSampleFetch.LastDuration значение FTimespan::Zero()
```

<a id="sym-451429"></a>

## FImgMediaLoader::DiscardVideoSamples

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 381 · function

```
bool FImgMediaLoader::DiscardVideoSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bIsLoopingEnabled,float PlayRate)
```

AST · строки 381–411

```
383 Объявляет — bool bOk = false;
385 Вызывает check(QueuedSampleFetch.LastTimeStamp.IsValid())
387 Если (PlayRate >= 0.0f)
389   Если (QueuedSampleFetch.LastTimeStamp < TimeRange.GetUpperBoundValue())
391     Записывает в QueuedSampleFetch.LastTimeStamp значение TimeRange.GetUpperBoundValue()
392     Записывает в bOk значение true
395 Иначе
397   Если (QueuedSampleFetch.LastTimeStamp >= TimeRange.GetLowerBoundValue())
399     Записывает в QueuedSampleFetch.LastTimeStamp значение TimeRange.GetLowerBoundValue() - FTimespan::FromSeconds(SequenceFrameRate.AsInterval())
400     Записывает в bOk значение true
404 Если (bOk)
406   Вызывает ResetFetchLogic()
407   Записывает в QueuedSampleFetch.LastDuration значение FTimespan::Zero()
410 Возвращает bOk
```

<a id="sym-451430"></a>

## FImgMediaLoader::FetchBestVideoSampleForTimeRange

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 414 · function

```
IMediaSamples::EFetchBestSampleResult FImgMediaLoader::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & InTimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bIsLoopingEnabled,float PlayRate)
```

AST с фрагментами · строки 414–655

```
416 Если (IsInitialized() && InTimeRange.HasLowerBound() && InTimeRange.HasUpperBound())
419   Вызывает check(InTimeRange.GetLowerBoundValue() <= InTimeRange.GetUpperBoundValue())
420   Вызывает check(InTimeRange.GetLowerBoundValue().GetSequenceIndex() == InTimeRange.GetUpperBoundValue().GetSequenceIndex())
421   Вызывает check(QueuedSampleFetch.LastTimeStamp.IsValid())
423   Объявляет — auto TimeRange = InTimeRange;
426   Если (!bIsLoopingEnabled)
428     Вызывает TimeRange.SetLowerBoundValue(FMediaTimeStamp(FMath::Clamp(TimeRange.GetLowerBoundValue().Time, FTimespan::Zero(), SequenceDuration), TimeRange.GetLowerBoundValue().GetIndexValue()))
429     Вызывает TimeRange.SetUpperBoundValue(FMediaTimeStamp(FMath::Clamp(TimeRange.GetUpperBoundValue().Time, FTimespan::Zero(), SequenceDuration), TimeRange.GetUpperBoundValue().GetIndexValue()))
431   Объявляет — FTimespan StartTime = TimeRange.GetLowerBoundValue().Time;
432   Объявляет — int32 StartLoopIndex = TimeRange.GetLowerBoundValue().GetLoopIndex();
433   Объявляет — FTimespan EndTime = TimeRange.GetUpperBoundValue().Time;
434   Объявляет — int32 EndLoopIndex;
437   Если (EndTime > FTimespan::Zero())
439     Обновляет EndTime операцией -= с FTimespan(1)
440     Записывает в EndLoopIndex значение TimeRange.GetUpperBoundValue().GetLoopIndex()
442   Иначе
444     Записывает в EndTime значение SequenceDuration - FTimespan(1)
445     Записывает в EndLoopIndex значение TimeRange.GetUpperBoundValue().GetLoopIndex() - 1
448   Объявляет — int32 NumFrames = GetNumImages();
449   Объявляет — FTimespan FrameLength = FTimespan::FromSeconds(SequenceFrameRate.AsInterval());
451   Объявляет — FTimespan UnwrappedStartTime = StartTime + FrameLength * NumFrames * StartLoopIndex;
452   Объявляет — FTimespan UnwrappedEndTime = EndTime + FrameLength * NumFrames * EndLoopIndex;
453   Объявляет — int64 UnwrappedStartIndex = TimeToFrameNumberUnbound(UnwrappedStartTime);
454   Объявляет — int64 UnwrappedEndIndex = TimeToFrameNumberUnbound(UnwrappedEndTime);
455   Объявляет — FTimespan UnwrappedStartTimeAligned = UnwrappedStartIndex * FrameLength;
456   Объявляет — FTimespan UnwrappedEndTimeAligned = UnwrappedEndIndex * FrameLength;
458   Объявляет — int64 MaxIdx;
459   Если (PlayRate >= 0.0f)
464     Если (UnwrappedStartIndex != UnwrappedEndIndex)
466       Объявляет — FTimespan FirstFrameDuration = FrameLength - (UnwrappedStartTime - UnwrappedStartTimeAligned);
467       Объявляет — FTimespan LastFrameDuration = UnwrappedEndTime - UnwrappedEndTimeAligned;
469       Объявляет — FTimespan MaxFrameDuration;
470       Если ((UnwrappedEndIndex - UnwrappedStartIndex) > 1)
472         Записывает в MaxIdx значение UnwrappedEndIndex - 1
473         Записывает в MaxFrameDuration значение FrameLength
475       Иначе
477         Записывает в MaxIdx значение UnwrappedStartIndex
478         Записывает в MaxFrameDuration значение FirstFrameDuration
480       Если (LastFrameDuration >= MaxFrameDuration)
482         Записывает в MaxIdx значение UnwrappedEndIndex
483         Записывает в MaxFrameDuration значение LastFrameDuration
486     Иначе
488       Записывает в MaxIdx значение UnwrappedEndIndex
491   Иначе
496     Если (UnwrappedStartIndex != UnwrappedEndIndex)
498       Объявляет — FTimespan FirstFrameDuration = FrameLength - (UnwrappedStartTime - UnwrappedStartTimeAligned);
499       Объявляет — FTimespan LastFrameDuration = UnwrappedEndTime - UnwrappedEndTimeAligned;
501       Объявляет — FTimespan MaxFrameDuration;
502       Если ((UnwrappedEndIndex - UnwrappedStartIndex) > 1)
504         Записывает в MaxIdx значение UnwrappedStartIndex + 1
505         Записывает в MaxFrameDuration значение FrameLength
507       Иначе
509         Записывает в MaxIdx значение UnwrappedEndIndex
510         Записывает в MaxFrameDuration значение LastFrameDuration
512       Если (FirstFrameDuration >= MaxFrameDuration)
514         Записывает в MaxIdx значение UnwrappedStartIndex
515         Записывает в MaxFrameDuration значение FirstFrameDuration
518     Иначе
520       Записывает в MaxIdx значение UnwrappedStartIndex
527   Объявляет — int32 MaxLoopIdx;
528   Если (bIsLoopingEnabled)
530     Записывает в MaxLoopIdx значение int32(MaxIdx / NumFrames)
531     Объявляет — bool bNegative = (MaxIdx < 0);
532     Записывает в MaxIdx значение bNegative ? -MaxIdx : MaxIdx
533     Записывает в MaxIdx значение MaxIdx - (MaxIdx / NumFrames) * NumFrames
534     Если (bNegative)
536       Записывает в MaxIdx значение (NumFrames - 1) - MaxIdx
539   Иначе
541     Записывает в MaxLoopIdx значение 0
543     Записывает в MaxIdx значение FMath::Clamp(MaxIdx, StartLoopIndex * NumFrames, StartLoopIndex * NumFrames + NumFrames - 1) - StartLoopIndex * NumFrames
546   Объявляет — const TSharedPtr<FImgMediaFrame, ESPMode::ThreadSafe>* Frame;
550   Объявляет — int32 FrameStride = 1;
551   Если (SkipFramesLevel > 0)
553     Записывает в FrameStride значение 1 << SkipFramesLevel
554     Записывает в MaxIdx значение GetSkipFrame(MaxIdx)
558   Вызывает RequestFrame(MaxIdx, PlayRate, bIsLoopingEnabled)
560   Объявляет — FScopeLock Lock(&CriticalSection);
563   Записывает в Frame значение GetCachedFrame(MaxIdx)
567   Если ((!bIsPlaybackBlocking) && ((Frame == nullptr) || ((*Frame).IsValid() == false)))
575     Объявляет — const bool bHavePrevious = !QueuedSampleFetch.LastDuration.IsZero();
576     Объявляет — const int64 LastDeliveredUnwrapped = bHavePrevious ? (int64)QueuedSampleFetch.LastTimeStamp.GetLoopIndex() * NumFrames + (int32)TimeToFrameNumber(QueuedSampleFetch.LastTimeStamp.Time) : 0;
579     Объявляет — const int32 SearchLimit = FMath::Max(NumFramesToLoad, 1);
580     Объявляет — const int32 Step = (PlayRate >= 0.0f) ? -1 : 1;
582     Объявляет — int32 ProbeIdx = (int32)MaxIdx + Step;
583     Цикл — for (int32 Count = 0; (Count < SearchLimit) && (ProbeIdx >= 0) && (ProbeIdx < NumFrames); ++Count, ProbeIdx += Step)
585       Объявляет — const TSharedPtr<FImgMediaFrame, ESPMode::ThreadSafe>* ProbeFrame = GetCachedFrame(ProbeIdx);
586       Если ((ProbeFrame != nullptr) && (*ProbeFrame).IsValid())
590         Объявляет — const int64 ProbeUnwrapped = (int64)MaxLoopIdx * NumFrames + ProbeIdx;
591         Объявляет — const bool bAdvances = !bHavePrevious || ((PlayRate >= 0.0f) ? (ProbeUnwrapped > LastDeliveredUnwrapped) : (ProbeUnwrapped < LastDeliveredUnwrapped));
593         Если (bAdvances)
595           Записывает в Frame значение ProbeFrame
596           Записывает в MaxIdx значение ProbeIdx
598         Выходит из ближайшего цикла или switch — break;
604   Если (Frame && (*Frame).IsValid())
614     Записывает в RetryCount значение 0
616     Объявляет — FTimespan SampleTime = FrameNumberToTime(MaxIdx);
619     Если (bIsLoopingEnabled && !QueuedSampleFetch.LastDuration.IsZero())
621       Записывает в QueuedSampleFetch.LoopIndex значение MaxLoopIdx
625     Вызывает QueuedSampleFetch.LastTimeStamp.SetTime(SampleTime)
626     Вызывает QueuedSampleFetch.LastTimeStamp.SetSequenceIndex(TimeRange.GetLowerBoundValue().GetSequenceIndex())
627     Вызывает QueuedSampleFetch.LastTimeStamp.SetLoopIndex(QueuedSampleFetch.LoopIndex)
630     Записывает в QueuedSampleFetch.LastDuration значение FrameLength * FrameStride
633     Объявляет — const TSharedPtr<FImgMediaTextureSample, ESPMode::ThreadSafe> Sample = Reader->CreateSample();
635     Вызывает ImgMediaLoader::CheckAndUpdateImgDimensions(SequenceDim, Frame->Get()->GetDim())
637     Вызывает Sample->Initialize(*Frame->Get(), SequenceDim, QueuedSampleFetch.LastTimeStamp, QueuedSampleFetch.LastDuration, GetNumMipLevels(), TilingDescription, SourceColorSettings)
639     Записывает в OutSample значение Sample
640     Вызывает CSV_EVENT(ImgMedia, TEXT("LoaderFetchHit %" INT64_FMT " %" INT64_FMT "-%" INT64_FMT), MaxIdx, UnwrappedStartIndex% NumFrames, UnwrappedEndIndex% NumFrames)
641     Возвращает IMediaSamples::EFetchBestSampleResult::Ok
643   Иначе
647     Если (UseGlobalCache)
649       Вызывает HandleGlobalCacheFrameEviction()
652   Вызывает CSV_EVENT(ImgMedia, TEXT("LoaderFetchMiss %" INT64_FMT "-%" INT64_FMT), UnwrappedStartIndex % NumFrames, UnwrappedEndIndex % NumFrames)
654 Возвращает IMediaSamples::EFetchBestSampleResult::NoSample
```

<a id="sym-451431"></a>

## FImgMediaLoader::PeekVideoSampleTime

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 658 · function

```
bool FImgMediaLoader::PeekVideoSampleTime(FMediaTimeStamp & TimeStamp,bool bIsLoopingEnabled,float PlayRate,const FTimespan & CurrentTime)
```

AST · строки 658–726

```
664 Если (IsInitialized())
666   Вызывает check(QueuedSampleFetch.LastTimeStamp.IsValid())
668   Если (PlayRate >= 0.0f)
670     Записывает в TimeStamp значение QueuedSampleFetch.LastTimeStamp + QueuedSampleFetch.LastDuration
671     Цикл с условием — while(TimeStamp.Time >= SequenceDuration)
673       Обновляет TimeStamp.Time операцией -= с SequenceDuration
674       Вызывает TimeStamp.AdjustLoopIndex(1)
677   Иначе
679     Записывает в TimeStamp значение QueuedSampleFetch.LastTimeStamp - QueuedSampleFetch.LastDuration
680     Цикл с условием — while(TimeStamp.Time.GetTicks() < 0)
682       Обновляет TimeStamp.Time операцией += с SequenceDuration
683       Вызывает TimeStamp.AdjustLoopIndex(-1)
689   Если (QueuedSampleFetch.LastDuration.IsZero() && !bIsPlaybackBlocking)
691     Объявляет — const uint32 PeekFrameNumber = TimeToFrameNumber(TimeStamp.Time);
693     Объявляет — bool bHasFrame;
694     Если (UseGlobalCache)
696       Записывает в bHasFrame значение GlobalCache->Contains(SequenceName, PeekFrameNumber)
698     Иначе
700       Объявляет — FScopeLock ScopeLock(&CriticalSection);
701       Записывает в bHasFrame значение Frames.Contains(PeekFrameNumber)
704     Если (!bHasFrame)
707       Вызывает RequestFrame(PeekFrameNumber, PlayRate, bIsLoopingEnabled)
711       Если (UseGlobalCache)
713         Объявляет — FScopeLock Lock(&CriticalSection);
714         Вызывает HandleGlobalCacheFrameEviction()
718       Вызывает TimeStamp.Invalidate()
720     Возвращает bHasFrame
723   Возвращает true
725 Возвращает false
```

<a id="sym-451432"></a>

## FImgMediaLoader::IsFrameFirst

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 729 · function

```
bool FImgMediaLoader::IsFrameFirst(const FTimespan & TimeStamp) const
```

AST · строки 729–732

```
731 Возвращает TimeToFrameNumber(TimeStamp) == 0
```

<a id="sym-451433"></a>

## FImgMediaLoader::IsFrameLast

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 735 · function

```
bool FImgMediaLoader::IsFrameLast(const FTimespan & TimeStamp) const
```

AST · строки 735–738

```
737 Возвращает TimeToFrameNumber(TimeStamp) == (GetNumImages() - 1)
```

<a id="sym-451434"></a>

## FImgMediaLoader::GetPendingTimeRanges

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 741 · function

```
void FImgMediaLoader::GetPendingTimeRanges(TRangeSet<FTimespan> & OutRangeSet) const
```

AST · строки 741–745

```
743 Объявляет — FScopeLock Lock(&CriticalSection);
744 Вызывает FrameNumbersToTimeRanges(PendingFrameNumbers, OutRangeSet)
```

<a id="sym-451435"></a>

## FImgMediaLoader::GetWork

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 748 · function

```
IQueuedWork * FImgMediaLoader::GetWork()
```

AST · строки 748–796

```
750 Объявляет — FScopeLock Lock(&CriticalSection);
752 Если (PendingFrameNumbers.IsEmpty())
754   Возвращает nullptr
757 Объявляет — int32 FrameNumber = PendingFrameNumbers.Pop(EAllowShrinking::No);
759 Объявляет — TMap<int32, FMediaTileSelection> DesiredMipsAndTiles;
760 Вызывает GetDesiredMipTiles(FrameNumber, DesiredMipsAndTiles)
762 Если (DesiredMipsAndTiles.IsEmpty())
765   Вызывает TryAddEmptyFrame(FrameNumber)
768   Возвращает nullptr
772 Записывает в MinimumMipLevelToUpscale значение GetDesiredMinimumMipLevelToUpscale()
774 Если (MinimumMipLevelToUpscale >= 0 && NumMipLevels <= 1)
776   Вызывает UE_CALL_ONCE([ImagePath = GetImagePath(0, 0)] { UE_LOGF(LogImgMedia, Display, "No upscaling for sequence without mips: %ls", *ImagePath); })
782 Объявляет — FImgMediaLoaderWork* Work = (WorkPool.Num() > 0) ? WorkPool.Pop() : new FImgMediaLoaderWork(AsShared(), Reader.ToSharedRef());
785 Объявляет — TSharedPtr<FImgMediaFrame, ESPMode::ThreadSafe> ExistingFrame;
786 Если (const TSharedPtr<FImgMediaFrame, ESPMode::ThreadSafe>* ExistingFramePtr = GetCachedFrame(FrameNumber))
788   Записывает в ExistingFrame значение *ExistingFramePtr
792 Вызывает Work->Initialize(NextFrameNumberJobID, FrameNumber, DesiredMipsAndTiles, ExistingFrame)
793 Вызывает QueuedFrameNumbers.Emplace(FrameNumber, NextFrameNumberJobID++)
795 Возвращает Work
```

<a id="sym-451436"></a>

## FImgMediaLoader::GetWork::__anon0cb03a120102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 777 · function

```
FImgMediaLoader::GetWork::__anon0cb03a120102
```

Лямбда AST · строки 777–779

```
776 Захват лямбды — [ImagePath = GetImagePath(0, 0)]
778 Вызывает UE_LOGF(LogImgMedia, Display, "No upscaling for sequence without mips: %ls", *ImagePath)
```

<a id="sym-451437"></a>

## FImgMediaLoader::Initialize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 799 · function

```
void FImgMediaLoader::Initialize(const FString & SequencePath,const FFrameRate & FrameRateOverride,bool Loop,bool bIsSequencerEnvironment)
```

AST · строки 799–821

```
802 Вызывает UE_LOGF(LogImgMedia, Verbose, "Loader %p: Initializing with %ls (FrameRateOverride = %ls, Loop = %i)", this, *SequencePath, *FrameRateOverride.ToPrettyText().ToString(), Loop )
809 Вызывает check(!Initialized)
811 Объявляет — FImgMediaFrameInfo FirstFrameInfo;
813 Если (LoadSequence(SequencePath, FrameRateOverride, Loop, FirstFrameInfo))
815   Вызывает WarmupSequence(FirstFrameInfo, Loop, bIsSequencerEnvironment)
818 Вызывает FPlatformMisc::MemoryBarrier()
820 Записывает в Initialized значение true
```

<a id="sym-451438"></a>

## FImgMediaLoader::RequestFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 824 · function

```
bool FImgMediaLoader::RequestFrame(FTimespan Time,float PlayRate,bool Loop)
```

AST · строки 824–827

```
826 Возвращает RequestFrame(TimeToFrameNumber(Time), PlayRate, Loop)
```

<a id="sym-451439"></a>

## FImgMediaLoader::RequestFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 830 · function

```
bool FImgMediaLoader::RequestFrame(int32 FrameNumber,float PlayRate,bool Loop)
```

AST · строки 830–849

```
832 Записывает в LastRequestedLoop значение Loop
834 Если ((FrameNumber == INDEX_NONE) || (FrameNumber == LastRequestedFrame))
837   Вызывает Reader->OnTick()
839   Вызывает UE_LOGF(LogImgMedia, VeryVerbose, "Loader %p: Skipping frame %i for time %ls last %d", this, FrameNumber, *FrameNumberToTime(FrameNumber).ToString(TEXT("%h:%m:%s.%t")), LastRequestedFrame)
840   Возвращает false
843 Вызывает UE_LOGF(LogImgMedia, VeryVerbose, "Loader %p: Requesting frame %i for time %ls", this, FrameNumber, *FrameNumberToTime(FrameNumber).ToString(TEXT("%h:%m:%s.%t")))
845 Вызывает Update(FrameNumber, PlayRate, Loop)
846 Записывает в LastRequestedFrame значение FrameNumber
848 Возвращает true
```

<a id="sym-451440"></a>

## FImgMediaLoader::HandleGlobalCacheFrameEviction

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 851 · function

```
void FImgMediaLoader::HandleGlobalCacheFrameEviction()
```

AST · строки 851–872

```
854 Если (LastRequestedFrame != INDEX_NONE)
857   Если ((PendingFrameNumbers.Num() == 0) && (QueuedFrameNumbers.Num() == 0))
863     Операция — RetryCount++
864     Если (RetryCount > 1)
866       Вызывает UE_LOGF(LogImgMedia, Error, "Reloading frames. The global cache may be too small.")
867       Записывает в LastRequestedFrame значение INDEX_NONE
868       Записывает в RetryCount значение 0
```

<a id="sym-451441"></a>

## FImgMediaLoader::FrameNumbersToTimeRanges

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 877 · function

```
void FImgMediaLoader::FrameNumbersToTimeRanges(const TArray<int32> & FrameNumbers,TRangeSet<FTimespan> & OutRangeSet) const
```

AST · строки 877–891

```
879 Если (!SequenceFrameRate.IsValid() || (SequenceFrameRate.Numerator <= 0))
881   Завершает вызов без значения
884 Перебор — for (const auto& FrameNumber : FrameNumbers)
886   Объявляет — const FTimespan FrameStartTime = FrameNumberToTime(FrameNumber);
887   Объявляет — const FTimespan NextStartTime = FrameNumberToTime(FrameNumber + 1);
889   Вызывает OutRangeSet.Add(TRange<FTimespan>(FrameStartTime, NextStartTime))
```

<a id="sym-451442"></a>

## FImgMediaLoader::LoadSequence

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 894 · function

```
bool FImgMediaLoader::LoadSequence(const FString & SequencePath,const FFrameRate & FrameRateOverride,bool Loop,FImgMediaFrameInfo & FirstFrameInfo)
```

AST · строки 894–1153

```
896 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImgMedia_LoaderLoadSequence)
898 Если (SequencePath.IsEmpty())
900   Возвращает false
904 Записывает в bIsContainerFile значение FTmvImgMediaReader::IsContainerFileExtensionSupported(FPaths::GetExtension(SequencePath)) && FPaths::FileExists(SequencePath)
907 Объявляет — TSharedPtr<FTmvImgMediaReader, ESPMode::ThreadSafe> ContainerReader;
909 Если (bIsContainerFile)
912   Записывает в ContainerReader значение FTmvImgMediaReader::CreateReader(AsShared(), SequencePath)
913   Если (!ContainerReader.IsValid())
915     Вызывает UE_LOGF(LogImgMedia, Error, "Failed to create container reader for %ls", *SequencePath)
916     Возвращает false
919   Объявляет — const FTmvMediaDemuxerTrackInfo* VideoTrackInfo = ContainerReader->GetVideoTrackInfo();
921   Если (!VideoTrackInfo)
923     Вызывает UE_LOGF(LogImgMedia, Error, "Container reader for %ls has no video track.", *SequencePath)
924     Возвращает false
927   Записывает в NumContainerFrames значение static_cast<int32>(VideoTrackInfo->NumSamples)
929   Если (NumContainerFrames <= 0)
931     Вызывает UE_LOGF(LogImgMedia, Error, "Container %ls has no frames", *SequencePath)
932     Возвращает false
935 Иначе
938   Объявляет — TArray<FString> FoundPaths;
939   Вызывает FindFiles(SequencePath, FoundPaths)
940   Если (FoundPaths.Num() == 0)
942     Вызывает UE_LOGF(LogImgMedia, Error, "The directory %ls does not contain any image files", *SequencePath)
943     Возвращает false
945   Вызывает ImagePaths.Emplace(MoveTemp(FoundPaths))
948   Вызывает FindMips(SequencePath)
952 Записывает в TilingDescription.TileNum значение FIntPoint(1, 1)
954 Объявляет — FScopeLock Lock(&CriticalSection);
956 Записывает в Reader значение ContainerReader
959 Если (!Reader.IsValid())
961   Объявляет — const FString FirstExtension = FPaths::GetExtension(ImagePaths[0][0]);
963   Если (FirstExtension == TEXT("exr"))
965     Ветка препроцессора — #if IMGMEDIA_EXR_SUPPORTED_PLATFORM
967       Записывает в Reader значение FExrImgMediaReader::GetReader(AsShared(), ImagePaths[0][0], LayerName)
968       Ветка препроцессора — #else
969         Вызывает UE_LOGF(LogImgMedia, Error, "EXR image sequences are currently supported on macOS, Linux and Windows only")
970         Возвращает false
973   Иначе
973     Если (FirstExtension == TEXT("dds"))
975       Записывает в Reader значение MakeShared<FDdsImgMediaReader>(AsShared())
977     Иначе
977       Если (FTmvImgMediaReader::IsImageFileExtensionSupported(FirstExtension))
979         Записывает в Reader значение FTmvImgMediaReader::CreateReader(AsShared(), ImagePaths[0][0])
981       Иначе
983         Записывает в Reader значение MakeShareable(new FGenericImgMediaReader(AsShared()))
986   Если (Reader.IsValid() == false)
988     Вызывает UE_LOGF(LogImgMedia, Error, "Reader is not valid for %ls.", *ImagePaths[0][0])
989     Возвращает false
993 Объявляет — const UImgMediaSettings* Settings = GetDefault<UImgMediaSettings>();
994 Записывает в bIsBandwidthThrottlingEnabled значение Settings->BandwidthThrottlingEnabled
995 Вызывает UpdateBandwidthThrottling()
996 Записывает в UseGlobalCache значение Settings->UseGlobalCache
997 Если (SmartCacheSettings.bIsEnabled)
1000   Записывает в UseGlobalCache значение false
1010 Записывает в SequenceName значение LayerName.IsEmpty() ? FName(*SequencePath) : FName(*FString::Printf(TEXT("%s?layer=%u"), *SequencePath, UE::HashStringFNV1a32(MakeStringView(LayerName))))
1016 Объявляет — const TSharedPtr<FImgMediaFrame, ESPMode::ThreadSafe>* CachedFrame = GetCachedFrame(0);
1019 Если (CachedFrame && !(*CachedFrame)->MipTilesPresent.IsEmpty())
1021   Записывает в FirstFrameInfo значение CachedFrame->Get()->GetInfo()
1023 Иначе
1023   Если (!Reader->GetFrameInfo(bIsContainerFile ? SequencePath : ImagePaths[0][0], FirstFrameInfo))
1025     Вызывает UE_LOGF(LogImgMedia, Error, "Failed to get frame information from first image in %ls", *SequencePath)
1026     Возвращает false
1030 Если (FirstFrameInfo.UncompressedSize == 0)
1032   Вызывает UE_LOGF(LogImgMedia, Error, "The first image in sequence %ls does not have a valid frame size", *SequencePath)
1033   Возвращает false
1036 Если (FirstFrameInfo.Dim.GetMin() <= 0)
1038   Вызывает UE_LOGF(LogImgMedia, Error, "The first image in sequence %ls does not have a valid dimension", *SequencePath)
1039   Возвращает false
1042 Записывает в NumMipLevels значение FMath::Max(FirstFrameInfo.NumMipLevels, bIsContainerFile ? 1 : ImagePaths.Num())
1043 Записывает в NumBytesPerPixel значение FirstFrameInfo.NumBytesPerPixel
1045 Записывает в MinimumMipLevelToUpscale значение -1
1047 Записывает в SequenceDim значение FirstFrameInfo.Dim
1049 Если (FrameRateOverride.IsValid() && (FrameRateOverride.Numerator > 0))
1051   Записывает в FirstFrameInfo.FrameRate значение FrameRateOverride
1052   Записывает в SequenceFrameRate значение FrameRateOverride
1054 Иначе
1056   Записывает в SequenceFrameRate значение FirstFrameInfo.FrameRate
1059 Записывает в SequenceDuration значение FrameNumberToTime(GetNumImages())
1060 Объявляет — SIZE_T UncompressedSize = FirstFrameInfo.UncompressedSize;
1064 Если (MipsInSeparateFiles())
1066   Записывает в UncompressedSize значение (UncompressedSize * 4) / 3
1069 Если (FirstFrameInfo.bHasTiles)
1071   Записывает в TilingDescription.TileBorderSize значение FirstFrameInfo.TileBorder
1072   Записывает в TilingDescription.TileNum значение FirstFrameInfo.NumTiles
1073   Записывает в TilingDescription.TileSize значение FirstFrameInfo.TileDimensions
1076 Ветка препроцессора — #if WITH_EDITOR
1078   Объявляет — float FrameTime = SequenceFrameRate.AsInterval();
1079   Если (FrameTime > 0)
1081     Записывает в Bandwidth.Required значение UncompressedSize / FrameTime
1087 Объявляет — FMediaSequenceInfo SequenceInfo;
1088 Записывает в SequenceInfo.Name значение SequenceName
1089 Записывает в SequenceInfo.NumMipLevels значение FMath::Max(1, NumMipLevels)
1090 Записывает в SequenceInfo.Dim значение SequenceDim
1091 Записывает в SequenceInfo.TilingDescription значение TilingDescription
1092 Записывает в SequenceInfo.TilingDescription.TileNum.X значение FMath::Max(1, SequenceInfo.TilingDescription.TileNum.X)
1093 Записывает в SequenceInfo.TilingDescription.TileNum.Y значение FMath::Max(1, SequenceInfo.TilingDescription.TileNum.Y)
1094 Вызывает TileVisibilityResolver->SetSequenceInfo(SequenceInfo)
1098 Объявляет — const FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
1101 Объявляет — constexpr int32 MinNumberOfFramesToLoad = 2;
1104 Если (SmartCacheSettings.bIsEnabled)
1107   Объявляет — float TimeToLookAhead = SmartCacheSettings.TimeToLookAhead;
1109   Записывает в NumFramesToLoad значение TimeToLookAhead / SequenceFrameRate.AsInterval()
1111   Объявляет — int32 NumImages = GetNumImages();
1112   Объявляет — int32 MinFrames = FMath::Min(MinNumberOfFramesToLoad, NumImages);
1113   Записывает в NumFramesToLoad значение FMath::Clamp(NumFramesToLoad, MinFrames, NumImages)
1114   Записывает в NumLoadBehind значение 0
1115   Записывает в NumLoadAhead значение NumFramesToLoad
1117 Иначе
1119   Объявляет — const SIZE_T DesiredCacheSize = Settings->CacheSizeGB * 1024 * 1024 * 1024;
1120   Объявляет — const SIZE_T CacheSize = FMath::Clamp(DesiredCacheSize, (SIZE_T)0, (SIZE_T)Stats.AvailablePhysical);
1121   Объявляет — const int32 NumImages = GetNumImages();
1122   Объявляет — const int32 MaxFramesToLoad = FMath::Min((int32)(CacheSize / UncompressedSize), NumImages);
1123   Объявляет — const int32 MinFramesToLoad = FMath::Min(MinNumberOfFramesToLoad, NumImages);
1125   Если (Settings->bEnablePrecachingTimeInterval)
1128     Записывает в NumFramesToLoad значение FMath::Clamp(Settings->PrecachingTimeInterval / SequenceFrameRate.AsInterval(), MinFramesToLoad, MaxFramesToLoad)
1130   Иначе
1133     Записывает в NumFramesToLoad значение FMath::Max(MaxFramesToLoad, MinFramesToLoad)
1137   Объявляет — const float LoadBehindScale = FMath::Clamp(Settings->CacheBehindPercentage, 0.0f, 100.0f) / 100.0f;
1138   Записывает в NumLoadBehind значение FMath::TruncToInt32(LoadBehindScale * NumFramesToLoad)
1139   Записывает в NumLoadAhead значение FMath::CeilToInt32((1.0f - LoadBehindScale) * NumFramesToLoad)
1142 Вызывает Frames.Empty(NumFramesToLoad)
1145 Записывает в Info значение TEXT("Image Sequence\n")
1146 Обновляет Info операцией += с FString::Printf(TEXT("    Dimension: %i x %i\n"), SequenceDim.X, SequenceDim.Y)
1147 Обновляет Info операцией += с FString::Printf(TEXT("    Format: %s\n"), *FirstFrameInfo.FormatName)
1148 Обновляет Info операцией += с FString::Printf(TEXT("    Compression: %s\n"), *FirstFrameInfo.CompressionName)
1149 Обновляет Info операцией += с FString::Printf(TEXT("    Frames: %i\n"), GetNumImages())
1150 Обновляет Info операцией += с FString::Printf(TEXT("    Frame Rate: %.2f (%i/%i)\n"), SequenceFrameRate.AsDecimal(), SequenceFrameRate.Numerator, SequenceFrameRate.Denominator)
1152 Возвращает true
```

<a id="sym-451443"></a>

## FImgMediaLoader::WarmupSequence

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1155 · function

```
void FImgMediaLoader::WarmupSequence(const FImgMediaFrameInfo & InFirstFrameInfo,bool Loop,bool bIsSequencerEnvironment)
```

AST · строки 1155–1174

```
1163 Если (!bIsSequencerEnvironment)
1168   Вызывает Reader->PreAllocateMemoryPool(NumFramesToLoad, InFirstFrameInfo)
1171 Объявляет — FScopeLock Lock(&CriticalSection);
1173 Вызывает Update(0, 0.0f, Loop)
```

<a id="sym-451444"></a>

## FImgMediaLoader::FindFiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1176 · function

```
void FImgMediaLoader::FindFiles(const FString & SequencePath,TArray<FString> & OutputPaths)
```

AST · строки 1176–1257

```
1179 Объявляет — TArray<FString> FoundFiles;
1180 Вызывает IFileManager::Get().FindFiles(FoundFiles, *SequencePath, TEXT("*"))
1182 Вызывает UE_LOGF(LogImgMedia, Verbose, "Loader %p: Found %i image files in %ls", this, FoundFiles.Num(), *SequencePath)
1185 Объявляет — TSet<FString> SupportedImageFileExtensions = { TEXT("exr"), TEXT("jpg"), TEXT("jpeg"), TEXT("png"), TEXT("bmp"), TEXT("dds") };
1186 Вызывает SupportedImageFileExtensions.Append(FTmvImgMediaReader::GetSupportedImageFileExtensions())
1188 Объявляет — TArray<FString> UnnumberedFiles;
1189 Объявляет — TSortedMap<int32, FString> SortedFoundFiles;
1190 Вызывает SortedFoundFiles.Reserve(FoundFiles.Num())
1192 Объявляет — int32 FrameNumber;
1193 Перебор — for (FString& File : FoundFiles)
1195   Объявляет — const FString FileExtension = FPaths::GetExtension(File).ToLower();
1197   Если (!SupportedImageFileExtensions.Contains(FileExtension))
1199     Переходит к следующей итерации — continue;
1202   Если (GetNumberAtEndOfString(FrameNumber, File, FileExtension))
1204     Вызывает SortedFoundFiles.Add(FrameNumber, File)
1206   Иначе
1208     Вызывает UnnumberedFiles.Add(File)
1212 Объявляет — int32 LastIndex = -1;
1213 Объявляет — const int32 MaxSequenceGap = CVarImgMediaMaxFrameSequenceGap.GetValueOnAnyThread();
1214 Перебор — for (const auto& Pair : SortedFoundFiles)
1217   Если (bFillGapsInSequence)
1220     Объявляет — int32 ThisIndex = Pair.Key;
1223     Если ((LastIndex != -1) && (LastIndex < ThisIndex - 1))
1226       Объявляет — const int32 SequenceGap = (ThisIndex - 1) - LastIndex;
1227       Если (SequenceGap < MaxSequenceGap)
1229         Цикл — for (int32 Index = 0; Index < SequenceGap; ++Index)
1231           Объявляет — const FString EmptyString;
1232           Вызывает OutputPaths.Add(EmptyString)
1235       Иначе
1237         Вызывает UE_LOGF(LogImgMedia, Warning, "Loader %p, sequence \"%ls\": Ignoring large frame gap (%d frames) from frame %d to %d." " If this is expected, adjust cvar \"ImgMedia.MaxFrameSequenceGap\" (current: %d) accordingly.", this, *SequencePath, SequenceGap, LastIndex, ThisIndex, MaxSequenceGap)
1243     Записывает в LastIndex значение ThisIndex
1246   Вызывает OutputPaths.Add(FPaths::Combine(SequencePath, Pair.Value))
1250 Вызывает UnnumberedFiles.Sort()
1252 Перебор — for (const FString& UnnumberedFile : UnnumberedFiles)
1254   Вызывает OutputPaths.Add(FPaths::Combine(SequencePath, UnnumberedFile))
```

<a id="sym-451445"></a>

## FImgMediaLoader::FindMips

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1259 · function

```
void FImgMediaLoader::FindMips(const FString & SequencePath)
```

AST с фрагментами · строки 1259–1338

```
1262 Объявляет — FString SequenceDir = FPaths::GetPath(SequencePath);
1265 Объявляет — FString BaseName = FPaths::GetCleanFilename(SequenceDir);
1266 Объявляет — FString ParentDir = FPaths::GetPath(SequenceDir);
1269 Объявляет — int32 Index = 0;
1270 Объявляет — const bool bFoundDelimeter = SequenceDir.FindLastChar(TEXT('x'), Index);
1271 Если (bFoundDelimeter)
1274   Объявляет — FString BaseMipDir = FPaths::GetPath(SequenceDir);
1275   Объявляет — int32 MipLevelWidth = 0;
1276   Объявляет — int32 MipLevelHeight = 0;
1280   Объявляет — FString MipLevelStringHeight = SequenceDir.RightChop(Index + 1);
1281   Объявляет — FString MipLevelStringWidth = SequenceDir.LeftChop(SequenceDir.Len() - Index);
1282   Записывает в MipLevelHeight значение FCString::Atoi(*MipLevelStringHeight)
1283   Объявляет — int32 IndexLeft = MipLevelStringWidth.Len() - 1;
1284   Цикл — for (; IndexLeft > 0; IndexLeft--)
1286     Объявляет — FString TempChop = MipLevelStringWidth.RightChop(IndexLeft);
1287     Если (!FCString::IsNumeric(*TempChop))
1289       Выходит из ближайшего цикла или switch — break;
1292   Записывает в MipLevelStringWidth значение MipLevelStringWidth.RightChop(IndexLeft + 1)
1293   Записывает в MipLevelWidth значение FCString::Atoi(*MipLevelStringWidth)
1296   Цикл с условием — while (MipLevelWidth > 1 && MipLevelHeight > 1)
1299     Обновляет MipLevelWidth операцией /= с 2
1300     Обновляет MipLevelHeight операцией /= с 2
1303     Объявляет — FString MipDir = FPaths::Combine(BaseMipDir, FString::Printf(TEXT("%dx%d"), MipLevelWidth, MipLevelHeight));
1304     Объявляет — TArray<FString> MipFiles;
1305     Вызывает FindFiles(MipDir, MipFiles)
1308     Если (MipFiles.Num() == 0)
1310       Выходит из ближайшего цикла или switch — break;
1314     Если (MipFiles.Num() != GetNumImages())
1316       Вызывает UE_LOGF(LogImgMedia, Error, "Loader %p: Found %d images, expected %d, for %ls", this, MipFiles.Num(), GetNumImages(), *MipDir)
1318       Выходит из ближайшего цикла или switch — break;
1322     Если (ImagePaths.Num() >= MAX_MIPMAP_LEVELS)
1324       Вызывает UE_LOGF(LogImgMedia, Error, "Loader %p: Found too many mipmap levels (max:%d) for %ls", this, MAX_MIPMAP_LEVELS, *MipDir)
1326       Выходит из ближайшего цикла или switch — break;
1330     Вызывает ImagePaths.Emplace(MipFiles)
1334 Если (ImagePaths.Num() > 1)
1336   Вызывает UE_CALL_ONCE([&] { UE_LOGF(LogImgMedia, Warning, "Loading mips from separate folders will be deprecated soon (%ls). Please prefer using TMV, EXR or DDS with mip levels.", *SequencePath) })
```

<a id="sym-451446"></a>

## FImgMediaLoader::FindMips::__anon0cb03a120202

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1336 · function

```
FImgMediaLoader::FindMips::__anon0cb03a120202
```

Лямбда AST с фрагментами · строки 1336–1336

```
1336 Захват лямбды — [&]
1336 Вызывает UE_LOGF(LogImgMedia, Warning, "Loading mips from separate folders will be deprecated soon (%ls). Please prefer using TMV, EXR or DDS with mip levels.", *SequencePath)
```

<a id="sym-451447"></a>

## FImgMediaLoader::TimeToFrameNumber

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1341 · function

```
uint32 FImgMediaLoader::TimeToFrameNumber(FTimespan Time) const
```

AST · строки 1341–1356

```
1343 Если ((Time < FTimespan::Zero()) || (Time >= SequenceDuration) || GetNumImages() < 1)
1345   Возвращает INDEX_NONE
1355 Возвращает UE::ImgMediaLoaderUtils::TimeToFrameNumber(Time, SequenceFrameRate)
```

<a id="sym-451448"></a>

## FImgMediaLoader::FrameNumberToTime

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1358 · function

```
FTimespan FImgMediaLoader::FrameNumberToTime(uint32 FrameNumber) const
```

Возвращает результат UE::ImgMediaLoaderUtils::GetFrameStartTime с аргументами FrameNumber, SequenceFrameRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1358–1362

```
1361 Возвращает UE::ImgMediaLoaderUtils::GetFrameStartTime(FrameNumber, SequenceFrameRate)
```

<a id="sym-451449"></a>

## FImgMediaLoader::TimeToFrameNumberUnbound

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1364 · function

```
int64 FImgMediaLoader::TimeToFrameNumberUnbound(FTimespan Time) const
```

Возвращает результат UE::ImgMediaLoaderUtils::TimeToFrameNumberUnbound с аргументами Time, SequenceFrameRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1364–1367

```
1366 Возвращает UE::ImgMediaLoaderUtils::TimeToFrameNumberUnbound(Time, SequenceFrameRate)
```

<a id="sym-451450"></a>

## FImgMediaLoader::Update

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1370 · function

```
void FImgMediaLoader::Update(int32 PlayHeadFrame,float PlayRate,bool Loop)
```

AST · строки 1370–1586

```
1374 Вызывает Reader->OnTick()
1377 Объявляет — const int32 NumImagePaths = GetNumImages();
1380 Объявляет — TArray<int32> FramesToLoad;
1382 Вызывает FramesToLoad.Empty(NumFramesToLoad)
1384 Объявляет — int32 FrameOffset = (PlayRate >= 0.0f) ? 1 : -1;
1386 Объявляет — int32 LoadAheadCount = NumLoadAhead;
1387 Объявляет — int32 LoadAheadIndex = PlayHeadFrame;
1389 Объявляет — int32 LoadBehindCount = NumLoadBehind;
1390 Объявляет — int32 LoadBehindIndex = PlayHeadFrame - FrameOffset;
1393 Если (SkipFramesLevel > 0)
1395   Объявляет — int32 Mult = (1 << SkipFramesLevel);
1396   Записывает в LoadAheadIndex значение GetSkipFrame(LoadAheadIndex)
1397   Записывает в LoadBehindIndex значение GetSkipFrame(LoadBehindIndex)
1398   Обновляет FrameOffset операцией *= с Mult
1403 Цикл с условием — while ((FramesToLoad.Num() < NumFramesToLoad) && ((LoadAheadCount > 0) || (LoadBehindCount > 0)))
1406   Если (LoadAheadCount > 0)
1408     Если (LoadAheadIndex < 0)
1410       Если (Loop)
1412         Обновляет LoadAheadIndex операцией += с NumImagePaths
1413         Записывает в LoadAheadIndex значение GetSkipFrame(LoadAheadIndex)
1415       Иначе
1417         Записывает в LoadAheadCount значение 0
1420     Иначе
1420       Если (LoadAheadIndex >= NumImagePaths)
1422         Если (Loop)
1424           Обновляет LoadAheadIndex операцией -= с NumImagePaths
1425           Записывает в LoadAheadIndex значение GetSkipFrame(LoadAheadIndex)
1427         Иначе
1429           Записывает в LoadAheadCount значение 0
1433     Если (LoadAheadCount > 0)
1435       Вызывает FramesToLoad.Add(LoadAheadIndex)
1438     Обновляет LoadAheadIndex операцией += с FrameOffset
1439     Операция — --LoadAheadCount
1442   Если (LoadBehindCount > 0)
1444     Если (LoadBehindIndex < 0)
1446       Если (Loop)
1448         Обновляет LoadBehindIndex операцией += с NumImagePaths
1449         Записывает в LoadBehindIndex значение GetSkipFrame(LoadBehindIndex)
1451       Иначе
1453         Записывает в LoadBehindCount значение 0
1456     Иначе
1456       Если (LoadBehindIndex >= NumImagePaths)
1458         Если (Loop)
1460           Обновляет LoadBehindIndex операцией -= с NumImagePaths
1461           Записывает в LoadBehindIndex значение GetSkipFrame(LoadBehindIndex)
1463         Иначе
1465           Записывает в LoadBehindCount значение 0
1469     Если (LoadBehindCount > 0)
1471       Вызывает FramesToLoad.Add(LoadBehindIndex)
1474     Обновляет LoadBehindIndex операцией -= с FrameOffset
1475     Операция — --LoadBehindCount
1480 Объявляет — FScopeLock ScopeLock(&CriticalSection);
1483 Цикл — for (int32 Idx = QueuedFrameNumbers.Num() - 1; Idx >= 0; --Idx)
1485   Объявляет — const int32 FrameNumber = QueuedFrameNumbers[Idx].Frame;
1487   Если (!FramesToLoad.Contains(FrameNumber))
1489     Вызывает UE_LOGF(LogImgMedia, Verbose, "Loader %p: Removed Frame %i", this, FrameNumber)
1490     Вызывает QueuedFrameNumbers.RemoveAtSwap(Idx)
1491     Вызывает Reader->CancelFrame(FrameNumber)
1494     Если (bIsSkipFramesEnabled)
1496       Операция — SkipFramesCounter++
1497       Если (SkipFramesCounter > SkipFramesCounterRaiseLevelThreshold)
1499         Операция — SkipFramesLevel++
1500         Записывает в SkipFramesCounter значение SkipFramesCounterNewLevelValue
1507 Вызывает PendingFrameNumbers.Empty()
1510 Объявляет — const int32 FrameInvalidationMaxCount = CVarImgMediaFrameInvalidationMaxCount.GetValueOnAnyThread();
1512 Перебор — for (int32 FrameNumber : FramesToLoad)
1515   Объявляет — bool NeedFrame = false;
1516   Объявляет — const TSharedPtr<FImgMediaFrame, ESPMode::ThreadSafe>* FramePtr = GetCachedFrame(FrameNumber);
1519   Если ((FramePtr == nullptr) || ((*FramePtr).IsValid() == false))
1522     Записывает в NeedFrame значение true
1524   Иначе
1524     Если (ImgMediaLoader::IsCachedFrameInRange(FrameNumber, PlayHeadFrame, FrameInvalidationMaxCount, NumImagePaths, PlayRate, bIsPaused))
1527       Объявляет — TMap<int32, FMediaTileSelection> DesiredMipsAndTiles;
1528       Вызывает GetDesiredMipTiles(FrameNumber, DesiredMipsAndTiles)
1530       Записывает в NeedFrame значение !(*FramePtr)->MipTilesPresent.ContainsMipTiles(DesiredMipsAndTiles)
1532       Если (NeedFrame)
1534         Вызывает UE_LOGF(LogImgMedia, VeryVerbose, "Loader %p [%ls]: Invalidating frame %i at play head %i due to missing mips or tiles.", this, *PlayerGuid.ToString(), FrameNumber, PlayHeadFrame)
1538   Если (NeedFrame)
1540     Объявляет — bool FoundFrame = false;
1541     Перебор — for (const auto& Entry : QueuedFrameNumbers)
1543       Если (Entry.Frame == FrameNumber)
1545         Записывает в FoundFrame значение true
1546         Выходит из ближайшего цикла или switch — break;
1550     Если (!FoundFrame)
1555       Если (!bIsContainerFile && ImagePaths[0][FrameNumber].Len() == 0)
1557         Вызывает TryAddEmptyFrame(FrameNumber)
1559       Иначе
1561         Вызывает PendingFrameNumbers.Add(FrameNumber)
1566 Вызывает Algo::Reverse(PendingFrameNumbers)
1569 Если ((bIsSkipFramesEnabled) && (PendingFrameNumbers.Num() == 0))
1572   Если (SkipFramesCounter > 0)
1574     Операция — SkipFramesCounter--
1575     Если (SkipFramesCounter <= 0)
1577       Если (SkipFramesLevel > 0)
1579         Операция — SkipFramesLevel--
1580         Записывает в SkipFramesCounter значение SkipFramesCounterNewLevelValue
1585 Вызывает CSV_EVENT(ImgMedia, TEXT("LoaderUpdatePending %d %d"), (PendingFrameNumbers.Num() > 0) ? PendingFrameNumbers[0] : -1, (PendingFrameNumbers.Num() > 0) ? PendingFrameNumbers[PendingFrameNumbers.Num() - 1] : -1)
```

<a id="sym-451451"></a>

## FImgMediaLoader::TryAddEmptyFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1593 · function

```
bool FImgMediaLoader::TryAddEmptyFrame(int32 FrameNumber)
```

AST · строки 1593–1619

```
1595 Объявляет — FScopeLock Lock(&CriticalSection);
1597 Объявляет — bool bAddFrame = UseGlobalCache ? !GlobalCache->Contains(SequenceName, FrameNumber) : !Frames.Contains(FrameNumber);
1599 Если (bAddFrame)
1601   Объявляет — const int32 NumChannels = 3;
1602   Объявляет — const int32 PixelSize = sizeof(uint16) * NumChannels;
1603   Объявляет — TSharedPtr<FImgMediaFrame, ESPMode::ThreadSafe> Frame = MakeShared<FImgMediaFrame>();
1605   Объявляет — FImgMediaFrameInfo FrameInfo = {};
1606   Записывает в FrameInfo.Dim значение SequenceDim
1607   Записывает в FrameInfo.FrameRate значение SequenceFrameRate
1608   Записывает в FrameInfo.NumChannels значение NumChannels
1609   Записывает в FrameInfo.bHasTiles значение false
1610   Вызывает Frame->SetInfo(FrameInfo)
1612   Записывает в Frame->Format значение EMediaTextureSampleFormat::FloatRGB
1613   Записывает в Frame->Stride значение SequenceDim.X * PixelSize
1615   Вызывает AddFrameToCache(FrameNumber, Frame)
1618 Возвращает bAddFrame
```

<a id="sym-451452"></a>

## FImgMediaLoader::NotifyWorkComplete

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1621 · function

```
void FImgMediaLoader::NotifyWorkComplete(FImgMediaLoaderWork & CompletedWork,int32 JobID,int32 FrameNumber,const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> & Frame,float WorkTime)
```

AST · строки 1621–1672

```
1624 Объявляет — bool bFrameWasAdded = false;
1625 Объявляет — bool bFrameMatchesLastRequested = false;
1627 Объявляет — FScopeLock Lock(&CriticalSection);
1630 Если (QueuedFrameNumbers.Remove({ FrameNumber, JobID }) > 0)
1632   Вызывает AddFrameToCache(FrameNumber, Frame)
1633   Записывает в bFrameWasAdded значение true
1637   Если ((bIsSkipFramesEnabled) && (SkipFramesLevel == 0) && (SkipFramesCounter > 0))
1639     Операция — SkipFramesCounter--
1645 Вызывает Reader->UncancelFrame(FrameNumber)
1647 Вызывает WorkPool.Push(&CompletedWork)
1649 Ветка препроцессора — #if WITH_EDITOR
1651   Если (Frame.IsValid() && WorkTime > 0.0)
1653     Вызывает Bandwidth.Update(Frame, WorkTime)
1659 Записывает в bFrameMatchesLastRequested значение (FrameNumber == LastRequestedFrame)
1665 Объявляет — const bool bShouldRefresh = bIsPaused.load(std::memory_order_relaxed) || GetNumImages() == 1;
1666 Если (bShouldRefresh && bFrameWasAdded && bFrameMatchesLastRequested && EventSink != nullptr && CVarImgMediaPausedRefreshEnabled.GetValueOnAnyThread())
1670   Вызывает EventSink->ReceiveMediaEvent(EMediaEvent::Internal_RequestVideoSampleRefresh)
```

<a id="sym-451453"></a>

## FImgMediaLoader::AddFrameToCache

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1674 · function

```
void FImgMediaLoader::AddFrameToCache(int32 FrameNumber,const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> & Frame)
```

AST · строки 1674–1692

```
1676 Если (Frame.IsValid())
1678   Вызывает UE_LOGF(LogImgMedia, VeryVerbose, "Loader %p: Loaded frame %i", this, FrameNumber)
1679   Если (UseGlobalCache)
1681     Если (GlobalCache->FindAndTouch(SequenceName, FrameNumber) == nullptr)
1683       Объявляет — const FString& FrameKey = bIsContainerFile ? SequenceName.ToString() : ImagePaths[0][FrameNumber];
1684       Вызывает GlobalCache->AddFrame(FrameKey, SequenceName, FrameNumber, Frame, MipsInSeparateFiles())
1687   Иначе
1689     Вызывает Frames.Add(FrameNumber, Frame)
```

<a id="sym-451454"></a>

## FImgMediaLoader::GetDesiredMipTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1694 · function

```
void FImgMediaLoader::GetDesiredMipTiles(int32 FrameIndex,TMap<int32,FMediaTileSelection> & OutMipsAndTiles) const
```

AST · строки 1694–1712

```
1698 Если (HasMipsOrTilesEnabled())
1700   Если (const TSharedPtr<FMediaTileVisibilityRequest, ESPMode::ThreadSafe> Snapshot = TileVisibilityResolver->GetSnapshot())
1702     Записывает в OutMipsAndTiles значение Snapshot->VisibleTiles
1703     Завершает вызов без значения
1708 Цикл — for (int32 MipLevel = 0; MipLevel < GetNumMipLevels(); ++MipLevel)
1710   Вызывает OutMipsAndTiles.Emplace(MipLevel, FMediaTileSelection::CreateForTargetMipLevel(SequenceDim, TilingDescription.TileSize, MipLevel, true))
```

<a id="sym-451455"></a>

## FImgMediaLoader::GetDesiredMinimumMipLevelToUpscale

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1714 · function

```
int32 FImgMediaLoader::GetDesiredMinimumMipLevelToUpscale() const
```

AST · строки 1714–1722

```
1716 Если (HasMipsOrTilesEnabled())
1718   Возвращает TileVisibilityResolver->GetMinimumMipLevelToUpscale()
1721 Возвращает -1
```

<a id="sym-451456"></a>

## FImgMediaLoader::ModuloTime

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1725 · function

```
FTimespan FImgMediaLoader::ModuloTime(FTimespan Time) const
```

AST · строки 1725–1736

```
1727 Объявляет — bool IsNegative = Time < FTimespan::Zero();
1729 Объявляет — FTimespan NewTime = Time % SequenceDuration;
1730 Если (IsNegative)
1732   Записывает в NewTime значение SequenceDuration + NewTime
1735 Возвращает NewTime
```

<a id="sym-451457"></a>

## FImgMediaLoader::GetNumberAtEndOfString

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1739 · function

```
bool FImgMediaLoader::GetNumberAtEndOfString(int32 & Number,const FString & String,const FString & Extension) const
```

AST · строки 1739–1780

```
1741 Объявляет — bool bFoundNumber = false;
1744 Объявляет — int32 Index = String.Len() - 1 - Extension.Len();
1745 Цикл — for (; Index >= 0; --Index)
1747   Объявляет — const bool bIsDigit = FChar::IsDigit(String[Index]);
1748   Если (bIsDigit)
1750     Выходит из ближайшего цикла или switch — break;
1755 Если (Index >= 0)
1757   Объявляет — int32 LastNumberIndex = Index;
1759   Цикл — for (; Index >= 0; --Index)
1761     Объявляет — bool bIsDigit = FChar::IsDigit(String[Index]);
1762     Если (bIsDigit == false)
1764       Выходит из ближайшего цикла или switch — break;
1770   Операция — Index++
1771   Если (Index < String.Len())
1773     Записывает в bFoundNumber значение true
1774     Объявляет — FString NumberString = String.Mid(Index, LastNumberIndex - Index + 1);
1775     Записывает в Number значение FCString::Atoi(*NumberString)
1779 Возвращает bFoundNumber
```

<a id="sym-451458"></a>

## FImgMediaLoader::GetSkipFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1783 · function

```
int32 FImgMediaLoader::GetSkipFrame(int32 FrameIndex) const
```

AST · строки 1783–1796

```
1785 Объявляет — int32 Mult = (1 << SkipFramesLevel);
1786 Объявляет — int32 Mask = ~(Mult - 1);
1787 Записывает в FrameIndex значение (FrameIndex & Mask) + (Mult - 1)
1789 Объявляет — const int32 NumImagePaths = GetNumImages();
1790 Если (FrameIndex >= NumImagePaths)
1792   Записывает в FrameIndex значение NumImagePaths - 1
1795 Возвращает FrameIndex
```

<a id="sym-451459"></a>

## FImgMediaLoader::UpdateBandwidthThrottling

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1798 · function

```
void FImgMediaLoader::UpdateBandwidthThrottling()
```

AST · строки 1798–1806

```
1800 Записывает в bIsSkipFramesEnabled значение bIsBandwidthThrottlingEnabled && (bIsPlaybackBlocking == false)
1801 Если (bIsSkipFramesEnabled == false)
1803   Записывает в SkipFramesCounter значение 0
1804   Записывает в SkipFramesLevel значение 0
```

<a id="sym-451460"></a>

## FImgMediaLoader::GetCachedFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoader.cpp, строка 1808 · function

```
const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> * FImgMediaLoader::GetCachedFrame(int32 InFrameNumber)
```

AST · строки 1808–1818

```
1810 Если (UseGlobalCache)
1812   Возвращает GlobalCache->FindAndTouch(SequenceName, InFrameNumber)
1814 Иначе
1816   Возвращает Frames.FindAndTouch(InFrameNumber)
```

<a id="sym-451461"></a>

## UE::ImgMediaLoaderUtils::TimeToFrameNumber

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderUtils.h, строка 20 · function

```
uint32 UE::ImgMediaLoaderUtils::TimeToFrameNumber(const FTimespan & InTime,const FFrameRate & InFrameRate)
```

AST · строки 20–23

```
22 Возвращает static_cast<uint32>(FMath::DivideAndRoundDown(InTime.GetTicks() * InFrameRate.Numerator, InFrameRate.Denominator * ETimespan::TicksPerSecond))
```

<a id="sym-451462"></a>

## UE::ImgMediaLoaderUtils::TimeToFrameNumberUnbound

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderUtils.h, строка 31 · function

```
int64 UE::ImgMediaLoaderUtils::TimeToFrameNumberUnbound(const FTimespan & InTime,const FFrameRate & InFrameRate)
```

AST · строки 31–34

```
33 Возвращает FMath::DivideAndRoundDown(InTime.GetTicks() * InFrameRate.Numerator, InFrameRate.Denominator * ETimespan::TicksPerSecond)
```

<a id="sym-451463"></a>

## UE::ImgMediaLoaderUtils::GetFrameStartTime

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderUtils.h, строка 43 · function

```
FTimespan UE::ImgMediaLoaderUtils::GetFrameStartTime(uint32 InFrameNumber,const FFrameRate & InFrameRate)
```

AST · строки 43–56

```
45 Объявляет — const int64 DenominatorTicks = InFrameRate.Denominator * ETimespan::TicksPerSecond;
46 Объявляет — const FTimespan FloorTicks(FMath::DivideAndRoundDown(int64(InFrameNumber) * DenominatorTicks, int64(InFrameRate.Numerator)));
49 Если (TimeToFrameNumber(FloorTicks, InFrameRate) == InFrameNumber)
51   Возвращает FloorTicks
55 Возвращает FTimespan(FMath::DivideAndRoundUp(int64(InFrameNumber) * DenominatorTicks, int64(InFrameRate.Numerator)))
```

<a id="sym-451464"></a>

## FImgMediaLoaderWork::FImgMediaLoaderWork

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderWork.cpp, строка 25 · function

```
FImgMediaLoaderWork::FImgMediaLoaderWork(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & InOwner,const TSharedRef<IImgMediaReader,ESPMode::ThreadSafe> & InReader)
```

AST · строки 25–29

```
26 Инициализирует — : FrameNumber(INDEX_NONE) , OwnerPtr(InOwner) , Reader(InReader)
29 Пустое тело функции.
```

<a id="sym-451465"></a>

## FImgMediaLoaderWork::Initialize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderWork.cpp, строка 35 · function

```
void FImgMediaLoaderWork::Initialize(int32 InJobID,int32 InFrameNumber,TMap<int32,FMediaTileSelection> InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> InExistingFrame)
```

AST · строки 35–46

```
39 Записывает в JobID значение InJobID
40 Записывает в FrameNumber значение InFrameNumber
41 Записывает в MipTiles значение MoveTemp(InMipTiles)
42 Записывает в ExistingFrame значение InExistingFrame
45 Вызывает MipTiles.KeySort(TLess<int32>())
```

<a id="sym-451466"></a>

## FImgMediaLoaderWork::Abandon

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderWork.cpp, строка 52 · function

```
void FImgMediaLoaderWork::Abandon()
```

AST · строки 52–58

```
54 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImgMedia_LoaderAbandonWork)
55 Вызывает CSV_EVENT(ImgMedia, TEXT("LoaderAbandon %d"), FrameNumber)
57 Вызывает Finalize(nullptr, 0.0f)
```

<a id="sym-451467"></a>

## FImgMediaLoaderWork::DoThreadedWork

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderWork.cpp, строка 61 · function

```
void FImgMediaLoaderWork::DoThreadedWork()
```

AST · строки 61–104

```
63 Объявляет — TSharedPtr<FImgMediaFrame, ESPMode::ThreadSafe> Frame;
64 Объявляет — float WorkTime = 0.0f;
65 Вызывает UE_LOGF(LogImgMedia, Verbose, "Loader %p: Starting to read %i", this, FrameNumber)
67 Если (FrameNumber == INDEX_NONE)
69   Вызывает Frame.Reset()
71 Иначе
73   Вызывает SCOPE_CYCLE_COUNTER(STAT_ImgMedia_LoaderReadFrame)
74   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("ImgMedia_LoaderReadFrame %d"), FrameNumber))
77   Если (ExistingFrame == nullptr)
79     Записывает в Frame значение MakeShareable(new FImgMediaFrame())
81   Иначе
83     Записывает в Frame значение ExistingFrame
84     Записывает в Frame->NumTilesRead значение 0
87   Объявляет — double StartTime = FPlatformTime::Seconds();
88   Если (!Reader->ReadFrame(FrameNumber, MipTiles, Frame))
90     Если (ExistingFrame == nullptr)
92       Вызывает Frame.Reset()
95   Иначе
97     Записывает в WorkTime значение FPlatformTime::Seconds() - StartTime
101 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImgMedia_LoaderFinalizeWork)
103 Вызывает Finalize(Frame, WorkTime)
```

<a id="sym-451468"></a>

## FImgMediaLoaderWork::Finalize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderWork.cpp, строка 110 · function

```
void FImgMediaLoaderWork::Finalize(TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> Frame,float WorkTime)
```

AST · строки 110–126

```
112 Вызывает ExistingFrame.Reset()
114 Объявляет — TSharedPtr<FImgMediaLoader, ESPMode::ThreadSafe> Owner = OwnerPtr.Pin();
116 Если (Owner.IsValid())
118   Вызывает Owner->NotifyWorkComplete(*this, JobID, FrameNumber, Frame, WorkTime)
120 Иначе
122   Вызывает Frame.Reset()
123   Записывает в Frame значение nullptr
124   Операция — delete this
```

<a id="sym-451469"></a>

## FImgMediaLoaderWork::FImgMediaLoaderWork

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderWork.h, строка 29 · prototype

```
FImgMediaLoaderWork::FImgMediaLoaderWork(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & InOwner,const TSharedRef<IImgMediaReader,ESPMode::ThreadSafe> & InReader)
```

[Разбор связанной реализации](symbols-0452.md#sym-451464)

Комментарий исходника

```
Create and initialize a new instance.

@param InOwner The loader that created this work item.
@param InReader The image reader to use.
```

<a id="sym-451470"></a>

## FImgMediaLoaderWork::Initialize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderWork.h, строка 43 · prototype

```
void FImgMediaLoaderWork::Initialize(int32 InJobID,int32 InFrameNumber,TMap<int32,FMediaTileSelection> InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> InExistingFrame)
```

[Разбор связанной реализации](symbols-0452.md#sym-451465)

Комментарий исходника

```
Initialize this work item.

@param InJobID An ID to identify the job while in flight
@param InFrameNumber The number of the image frame.
@param InMipLevel Will read in this level and all higher levels.
@param InTileSelection Which tiles to read.
@param InExistingFrame If set, then use this frame to load into.
@see Shutdown
```

<a id="sym-451471"></a>

## FImgMediaLoaderWork::Abandon

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderWork.h, строка 49 · prototype

```
void FImgMediaLoaderWork::Abandon()
```

[Разбор связанной реализации](symbols-0452.md#sym-451466)

<a id="sym-451472"></a>

## FImgMediaLoaderWork::DoThreadedWork

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderWork.h, строка 50 · prototype

```
void FImgMediaLoaderWork::DoThreadedWork()
```

[Разбор связанной реализации](symbols-0452.md#sym-451467)

<a id="sym-451473"></a>

## FImgMediaLoaderWork::Finalize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Loader/ImgMediaLoaderWork.h, строка 60 · prototype

```
void FImgMediaLoaderWork::Finalize(TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> Frame,float WorkTime)
```

[Разбор связанной реализации](symbols-0452.md#sym-451468)

Комментарий исходника

```
Notify the owner of this work item, or self destruct.

@param Frame The frame that was loaded by this work item.
@param WorkTime How long to read this frame (in seconds).
```

<a id="sym-451474"></a>

## __anonbbb32dfe0111::RecordImgMediaSourceOpenedEvent

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 50 · function

```
void __anonbbb32dfe0111::RecordImgMediaSourceOpenedEvent(const FImgMediaLoader & Loader)
```

AST · строки 50–97

```
52 Если (!FEngineAnalytics::IsAvailable())
54   Завершает вызов без значения
57 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
59 Объявляет — const FIntPoint& Resolution = Loader.GetSequenceDim();
60 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ResolutionWidth"), FString::Printf(TEXT("%d"), Resolution.X)))
61 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ResolutionHeight"), FString::Printf(TEXT("%d"), Resolution.Y)))
62 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("FrameRate"), Loader.GetSequenceFrameRate().ToPrettyText().ToString()))
64 Объявляет — FString FileExtension = FPaths::GetExtension(Loader.GetImagePath(0, 0));
65 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Format"), FileExtension))
67 Объявляет — const FString& LayerName = Loader.GetLayerName();
68 Если (!LayerName.IsEmpty())
70   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("EXRLayerName"), LayerName))
73 Объявляет — TSharedPtr<FNativeMediaSourceColorSettings, ESPMode::ThreadSafe> ColorSettings = Loader.GetSourceColorSettings();
74 Если (ColorSettings.IsValid() && ColorSettings->HasColorSpaceOverride())
76   Объявляет — const UE::Color::FColorSpace& ColorSpace = ColorSettings->GetColorSpaceOverride(UE::Color::FColorSpace::GetWorking());
77   Объявляет — FVector2d Red, Green, Blue, White;
78   Вызывает ColorSpace.GetChromaticities(Red, Green, Blue, White)
79   Объявляет — const FString ColorSpaceStr = FString::Format(TEXT("R:{0} G:{1} B:{2} W:{3}"), { Red.ToString(), Green.ToString(), Blue.ToString(), White.ToString() });
80   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ColorSpaceOverride"), ColorSpaceStr))
83 Если (ColorSettings.IsValid() && ColorSettings->HasEncodingOverride())
85   Объявляет — UE::Color::EEncoding Encoding = ColorSettings->GetEncodingOverride();
86   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Encoding"), UEnum::GetValueAsString((ETextureSourceEncoding)Encoding)))
90 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [EventAttributes = MoveTemp(EventAttributes)]() { if (FEngineAnalytics::IsAvailable()) { FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.ImgMediaSourceOpened"), EventAttributes); } })
```

<a id="sym-451475"></a>

## __anonbbb32dfe0111::RecordImgMediaSourceOpenedEvent::__anonbbb32dfe0202

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 91 · function

```
__anonbbb32dfe0111::RecordImgMediaSourceOpenedEvent::__anonbbb32dfe0202()
```

Лямбда AST · строки 91–96

```
90 Захват лямбды — [EventAttributes = MoveTemp(EventAttributes)]
92 Если (FEngineAnalytics::IsAvailable())
94   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.ImgMediaSourceOpened"), EventAttributes)
```

<a id="sym-451476"></a>

## FImgMediaPlayer::FImgMediaPlayer

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 105 · function

```
FImgMediaPlayer::FImgMediaPlayer(IMediaEventSink & InEventSink,const TSharedRef<FImgMediaScheduler,ESPMode::ThreadSafe> & InScheduler,const TSharedRef<FImgMediaGlobalCache,ESPMode::ThreadSafe> & InGlobalCache)
```

AST · строки 105–123

```
107 Инициализирует — : CurrentDuration(FTimespan::Zero()) , CurrentRate(0.0f) , LastNonZeroRate(0.0f) , CurrentState(EMediaState::Closed) , CurrentTime(FTimespan::Zero()) , CurrentSeekIndex(0) , DeltaTimeHackApplied(false) , EventSink(InEventSink) , LastFetchTime(FTimespan::MinValue()) , PlaybackRestarted(false) , Scheduler(InScheduler) , SelectedVideoTrack(INDEX_NONE) , ShouldLoop(false) , GlobalCache(InGlobalCache) , RequestFrameHasRun(true) , PlaybackIsBlocking(false)
123 Пустое тело функции.
```

<a id="sym-451477"></a>

## FImgMediaPlayer::~FImgMediaPlayer

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 126 · function

```
FImgMediaPlayer::~FImgMediaPlayer()
```

AST · строки 126–130

```
128 Вызывает Close()
129 Вызывает RemoveMediaTextureTrackerEventHandlers()
```

<a id="sym-451478"></a>

## FImgMediaPlayer::Close

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 135 · function

```
void FImgMediaPlayer::Close()
```

AST · строки 135–166

```
137 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImgMedia_PlayerClose)
139 Если (!Loader.IsValid())
141   Завершает вызов без значения
144 Вызывает RemoveMediaTextureTrackerEventHandlers()
145 Вызывает MediaTextureWeakPtr.Reset()
146 Вызывает OwnedTileVisibilityProviders.Reset()
148 Вызывает Scheduler->UnregisterLoader(Loader.ToSharedRef())
149 Вызывает Loader.Reset()
151 Записывает в CurrentDuration значение FTimespan::Zero()
152 Вызывает CurrentUrl.Empty()
153 Записывает в CurrentRate значение 0.0f
154 Записывает в LastNonZeroRate значение 0.0f
155 Записывает в CurrentState значение EMediaState::Closed
156 Записывает в CurrentTime значение FTimespan::Zero()
157 Записывает в CurrentSeekIndex значение 0
158 Записывает в DeltaTimeHackApplied значение false
159 Записывает в LastFetchTime значение FTimespan::MinValue()
160 Записывает в PlaybackRestarted значение false
161 Записывает в SelectedVideoTrack значение INDEX_NONE
162 Записывает в PlaybackIsBlocking значение false
164 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
165 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaClosed)
```

<a id="sym-451479"></a>

## FImgMediaPlayer::GetCache

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 169 · function

```
IMediaCache & FImgMediaPlayer::GetCache()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 169–172

```
171 Возвращает *this
```

<a id="sym-451480"></a>

## FImgMediaPlayer::GetControls

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 175 · function

```
IMediaControls & FImgMediaPlayer::GetControls()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 175–178

```
177 Возвращает *this
```

<a id="sym-451481"></a>

## FImgMediaPlayer::GetInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 181 · function

```
FString FImgMediaPlayer::GetInfo() const
```

AST · строки 181–184

```
183 Возвращает Loader.IsValid() ? Loader->GetInfo() : FString()
```

<a id="sym-451482"></a>

## FImgMediaPlayer::GetMediaInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 187 · function

```
FVariant FImgMediaPlayer::GetMediaInfo(FName InfoName) const
```

AST · строки 187–216

```
189 Объявляет — FVariant Variant;
192 Если (InfoName == UMediaPlayer::MediaInfoNameSourceNumMips.Resolve())
194   Если (Loader.IsValid())
196     Объявляет — int32 NumMips = Loader->GetNumMipLevels();
197     Записывает в Variant значение NumMips
201 Иначе
201   Если (InfoName == UMediaPlayer::MediaInfoNameSourceNumTiles.Resolve())
203     Если (Loader.IsValid())
205       Объявляет — FIntPoint TileNum(Loader->GetNumTilesX(), Loader->GetNumTilesY());
206       Записывает в Variant значение TileNum
210   Иначе
210     Если (Loader.IsValid() && Loader->IsReaderValid())
212       Записывает в Variant значение Loader->GetReader()->GetMediaInfo(InfoName)
215 Возвращает Variant
```

<a id="sym-451483"></a>

## FImgMediaPlayer::GetPlayerPluginGUID

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 219 · function

```
FGuid FImgMediaPlayer::GetPlayerPluginGUID() const
```

AST · строки 219–223

```
221 Объявляет — static FGuid PlayerPluginGUID(0x0e4a60c0, 0x2c5947ea, 0xb233562a, 0x57e5761c);
222 Возвращает PlayerPluginGUID
```

<a id="sym-451484"></a>

## FImgMediaPlayer::GetSamples

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 226 · function

```
IMediaSamples & FImgMediaPlayer::GetSamples()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 226–229

```
228 Возвращает *this
```

<a id="sym-451485"></a>

## FImgMediaPlayer::GetStats

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 232 · function

```
FString FImgMediaPlayer::GetStats() const
```

AST · строки 232–241

```
234 Объявляет — FString StatsString;
236 Обновляет StatsString операцией += с TEXT("not implemented yet")
237 Обновляет StatsString операцией += с TEXT("\n")
240 Возвращает StatsString
```

<a id="sym-451486"></a>

## FImgMediaPlayer::GetTracks

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 244 · function

```
IMediaTracks & FImgMediaPlayer::GetTracks()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 244–247

```
246 Возвращает *this
```

<a id="sym-451487"></a>

## FImgMediaPlayer::GetUrl

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 250 · function

```
FString FImgMediaPlayer::GetUrl() const
```

AST · строки 250–253

```
252 Возвращает CurrentUrl
```

<a id="sym-451488"></a>

## FImgMediaPlayer::GetView

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 256 · function

```
IMediaView & FImgMediaPlayer::GetView()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 256–259

```
258 Возвращает *this
```

<a id="sym-451489"></a>

## FImgMediaPlayer::Open

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 262 · function

```
bool FImgMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

AST · строки 262–268

```
264 Вызывает UE_LOGF(LogImgMedia, Log, "Open() called without player options, smart caching will not be available.")
265 Объявляет — FMediaPlayerOptions NoOptions;
266 Вызывает NoOptions.SetAllAsOptional()
267 Возвращает Open(Url, Options, &NoOptions)
```

<a id="sym-451490"></a>

## FImgMediaPlayer::Open

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 270 · function

```
bool FImgMediaPlayer::Open(const FString & Url,const IMediaOptions * Options,const FMediaPlayerOptions * PlayerOptions)
```

AST с фрагментами · строки 270–442

```
272 Вызывает Close()
274 Объявляет — FString UrlScheme;
275 Объявляет — FString UrlPath;
277 Если (Url.IsEmpty() || !Url.Split(TEXT("://"), &UrlScheme, &UrlPath))
279   Возвращает false
282 Объявляет — bool bIsSupportedContainer = false;
283 Если (UrlScheme == TEXT("file"))
285   Объявляет — const FString Extension = FPaths::GetExtension(UrlPath);
286   Если (const ITmvMediaModule* TmvModule = ITmvMediaModule::Get())
288     Если (TmvModule->FindDemuxerFactoryForExtension(Extension).IsValid())
290       Записывает в bIsSupportedContainer значение true
295 Если (!Url.StartsWith(TEXT("img://")) && !bIsSupportedContainer)
297   Возвращает false
300 Записывает в CurrentState значение EMediaState::Preparing
301 Записывает в CurrentUrl значение Url
304 Объявляет — FString Proxy;
306 Если (Options != nullptr)
308   Записывает в Proxy значение Options->GetMediaOption(ImgMedia::ProxyOverrideOption, FString())
311 Если (Proxy.IsEmpty())
313   Записывает в Proxy значение GetDefault<UImgMediaSettings>()->GetDefaultProxy()
316 Объявляет — auto GetBoolOption = [](const FMediaPlayerOptions* InPlayerOptions, const FName& InOptionName, bool bInDefaultValue) -> bool { const FVariant* Var = InPlayerOptions ? InPlayerOptions->InternalCustomOptions.Find(InOptionName) : nullptr; return Var && Var->GetType() == EVariantTypes::Bool ? Var->GetValue<bool>() : bInDefaultValue; };
321 Объявляет — auto GetDoubleOption = [](const FMediaPlayerOptions* InPlayerOptions, const FName& InOptionName, double InDefaultValue) -> double { const FVariant* Var = InPlayerOptions ? InPlayerOptions->InternalCustomOptions.Find(InOptionName) : nullptr; return Var && Var->GetType() == EVariantTypes::Float ? (double)Var->GetValue<float>() : Var && Var->GetType() == EVariantTypes::Double ? Var->GetValue<double>() : InDefaultValue; };
326 Объявляет — auto GetStringOption = [](const FMediaPlayerOptions* InPlayerOptions, const FName& InOptionName) -> FString { const FVariant* Var = InPlayerOptions ? InPlayerOptions->InternalCustomOptions.Find(InOptionName) : nullptr; return Var && Var->GetType() == EVariantTypes::String ? Var->GetValue<FString>() : FString(); };
331 Объявляет — auto GetNameOption = [](const FMediaPlayerOptions* InPlayerOptions, const FName& InOptionName) -> FName { const FVariant* Var = InPlayerOptions ? InPlayerOptions->InternalCustomOptions.Find(InOptionName) : nullptr; return Var && Var->GetType() == EVariantTypes::Name ? Var->GetValue<FName>() : FName(); };
338 Объявляет — FFrameRate FrameRateOverride(0, 0);
339 Объявляет — TSharedPtr<FNativeMediaSourceColorSettings, ESPMode::ThreadSafe> SourceColorSettings;
340 Объявляет — bool bFillGapsInSequence = true;
341 Объявляет — FString LayerName;
342 Объявляет — bool bIsSmartCacheEnabled = GetBoolOption(PlayerOptions, MediaPlayerOptionValues::ImgMediaSmartCacheEnabled(), false);
343 Объявляет — bool bIsSequencerEnvironment = GetNameOption(PlayerOptions, MediaPlayerOptionValues::Environment()).IsEqual(MediaPlayerOptionValues::Environment_Sequencer());
344 Объявляет — double SmartCacheTimeToLookAhead = GetDoubleOption(PlayerOptions, MediaPlayerOptionValues::ImgMediaSmartCacheTimeToLookAhead(), 0.0);
346 Объявляет — UMediaTexture* ViewTexture = nullptr;
348 Объявляет — FSoftObjectPath ViewTexturePath = GetStringOption(PlayerOptions, MediaPlayerOptionValues::ViewMediaTexture());
349 Записывает в ViewTexture значение Cast<UMediaTexture>(ViewTexturePath.ResolveObject())
354 Если (ViewTexture != nullptr)
356   Записывает в MediaTextureWeakPtr значение ViewTexture
358 Иначе
360   Перебор — for (TWeakObjectPtr<UMediaTexture> TexturePtr : FMediaTextureTracker::Get().GetTextures())
362     Объявляет — UMediaTexture* Texture = TexturePtr.Get();
363     Если (Texture == nullptr)
365       Переходит к следующей итерации — continue;
367     Объявляет — UMediaPlayer* MediaPlayer = Texture->GetMediaPlayer();
368     Если (MediaPlayer == nullptr)
370       Переходит к следующей итерации — continue;
372     Объявляет — TSharedPtr<IMediaPlayer, ESPMode::ThreadSafe> Player = MediaPlayer->GetPlayerFacade()->GetPlayer();
373     Если (Player.IsValid() && Player.Get() == this)
375       Записывает в MediaTextureWeakPtr значение TexturePtr
376       Выходит из ближайшего цикла или switch — break;
381 Если (Options != nullptr)
383   Записывает в FrameRateOverride.Denominator значение Options->GetMediaOption(ImgMedia::FrameRateOverrideDenonimatorOption, 0LL)
384   Записывает в FrameRateOverride.Numerator значение Options->GetMediaOption(ImgMedia::FrameRateOverrideNumeratorOption, 0LL)
385   Записывает в bFillGapsInSequence значение Options->GetMediaOption(ImgMedia::FillGapsInSequenceOption, true)
386   Записывает в LayerName значение Options->GetMediaOption(ImgMedia::LayerNameOption, FString())
388   Объявляет — TSharedPtr<IMediaOptions::FDataContainer, ESPMode::ThreadSafe> DefaultValue;
389   Объявляет — TSharedPtr<IMediaOptions::FDataContainer, ESPMode::ThreadSafe> DataContainer = Options->GetMediaOption(ImgMedia::SourceColorSettingsOption, DefaultValue);
391   Если (DataContainer.IsValid())
393     Записывает в SourceColorSettings значение StaticCastSharedPtr<FNativeMediaSourceColorSettings, IMediaOptions::FDataContainer, ESPMode::ThreadSafe>(DataContainer)
398 Объявляет — FImgMediaLoaderSmartCacheSettings SmartCacheSettings(bIsSmartCacheEnabled, (float)SmartCacheTimeToLookAhead);
399 Записывает в Loader значение MakeShared<FImgMediaLoader, ESPMode::ThreadSafe>(Scheduler.ToSharedRef(), GlobalCache.ToSharedRef(), SourceColorSettings, bFillGapsInSequence, LayerName, SmartCacheSettings, &EventSink, PlayerGuid)
402 Вызывает Scheduler->RegisterLoader(Loader.ToSharedRef())
404 Вызывает RebuildTileVisibilityProviders()
408 Вызывает AddMediaTextureTrackerEventHandlers()
410 Объявляет — const FString SequencePath = UrlPath;
412 Вызывает Async(EAsyncExecution::ThreadPool, [FrameRateOverride, LoaderPtr = TWeakPtr<FImgMediaLoader, ESPMode::ThreadSafe>(Loader), Proxy, SequencePath, Loop = ShouldLoop, bIsSequencerEnvironment]() { TSharedPtr<FImgMediaLoader, ESPMode::ThreadSafe> PinnedLoader = LoaderPtr.Pin(); if (PinnedLoader.IsValid()) { FString ProxyPath = FPaths::Combine(SequencePath, Proxy); if (!FPaths::DirectoryExists(ProxyPath)) { ProxyPath = SequencePath; // fall back to root folder } PinnedLoader->Initialize(ProxyPath, FrameRateOverride, Loop, bIsSequencerEnvironment); } } #if WITH_EDITOR , [LoaderPtr = TWeakPtr<FImgMediaLoader, ESPMode::ThreadSafe>(Loader)]() { // Weak-capture only the Loader so this can't dangle FImgMediaPlayer* if the player is destroyed during loader init. TSharedPtr<FImgMediaLoader, ESPMode::ThreadSafe> PinnedLoader = LoaderPtr.Pin(); if (PinnedLoader.IsValid() && PinnedLoader->IsInitialized() && PinnedLoader->GetNumImages() > 0) { RecordImgMediaSourceOpenedEvent(*PinnedLoader); } } #endif )
441 Возвращает true
```

<a id="sym-451491"></a>

## FImgMediaPlayer::Open::__anonbbb32dfe0302

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 317 · function

```
bool FImgMediaPlayer::Open::__anonbbb32dfe0302(const FMediaPlayerOptions* InPlayerOptions, const FName& InOptionName, bool bInDefaultValue)
```

Лямбда AST · строки 317–320

```
316 Захват лямбды — []
318 Объявляет — const FVariant* Var = InPlayerOptions ? InPlayerOptions->InternalCustomOptions.Find(InOptionName) : nullptr;
319 Возвращает Var && Var->GetType() == EVariantTypes::Bool ? Var->GetValue<bool>() : bInDefaultValue
```

<a id="sym-451492"></a>

## FImgMediaPlayer::Open::__anonbbb32dfe0402

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 322 · function

```
double FImgMediaPlayer::Open::__anonbbb32dfe0402(const FMediaPlayerOptions* InPlayerOptions, const FName& InOptionName, double InDefaultValue)
```

Лямбда AST · строки 322–325

```
321 Захват лямбды — []
323 Объявляет — const FVariant* Var = InPlayerOptions ? InPlayerOptions->InternalCustomOptions.Find(InOptionName) : nullptr;
324 Возвращает Var && Var->GetType() == EVariantTypes::Float ? (double)Var->GetValue<float>() : Var && Var->GetType() == EVariantTypes::Double ? Var->GetValue<double>() : InDefaultValue
```

<a id="sym-451493"></a>

## FImgMediaPlayer::Open::__anonbbb32dfe0502

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 327 · function

```
FString FImgMediaPlayer::Open::__anonbbb32dfe0502(const FMediaPlayerOptions* InPlayerOptions, const FName& InOptionName)
```

Лямбда AST · строки 327–330

```
326 Захват лямбды — []
328 Объявляет — const FVariant* Var = InPlayerOptions ? InPlayerOptions->InternalCustomOptions.Find(InOptionName) : nullptr;
329 Возвращает Var && Var->GetType() == EVariantTypes::String ? Var->GetValue<FString>() : FString()
```

<a id="sym-451494"></a>

## FImgMediaPlayer::Open::__anonbbb32dfe0602

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 332 · function

```
FName FImgMediaPlayer::Open::__anonbbb32dfe0602(const FMediaPlayerOptions* InPlayerOptions, const FName& InOptionName)
```

Лямбда AST · строки 332–335

```
331 Захват лямбды — []
333 Объявляет — const FVariant* Var = InPlayerOptions ? InPlayerOptions->InternalCustomOptions.Find(InOptionName) : nullptr;
334 Возвращает Var && Var->GetType() == EVariantTypes::Name ? Var->GetValue<FName>() : FName()
```

<a id="sym-451495"></a>

## FImgMediaPlayer::Open::__anonbbb32dfe0702

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 413 · function

```
FImgMediaPlayer::Open::__anonbbb32dfe0702()
```

Лямбда AST · строки 413–427

```
412 Захват лямбды — [FrameRateOverride, LoaderPtr = TWeakPtr<FImgMediaLoader, ESPMode::ThreadSafe>(Loader), Proxy, SequencePath, Loop = ShouldLoop, bIsSequencerEnvironment]
414 Объявляет — TSharedPtr<FImgMediaLoader, ESPMode::ThreadSafe> PinnedLoader = LoaderPtr.Pin();
416 Если (PinnedLoader.IsValid())
418   Объявляет — FString ProxyPath = FPaths::Combine(SequencePath, Proxy);
420   Если (!FPaths::DirectoryExists(ProxyPath))
422     Записывает в ProxyPath значение SequencePath
425   Вызывает PinnedLoader->Initialize(ProxyPath, FrameRateOverride, Loop, bIsSequencerEnvironment)
```

<a id="sym-451496"></a>

## FImgMediaPlayer::Open::__anonbbb32dfe0802

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 430 · function

```
FImgMediaPlayer::Open::__anonbbb32dfe0802()
```

Лямбда AST · строки 430–437

```
429 Захват лямбды — [LoaderPtr = TWeakPtr<FImgMediaLoader, ESPMode::ThreadSafe>(Loader)]
432 Объявляет — TSharedPtr<FImgMediaLoader, ESPMode::ThreadSafe> PinnedLoader = LoaderPtr.Pin();
433 Если (PinnedLoader.IsValid() && PinnedLoader->IsInitialized() && PinnedLoader->GetNumImages() > 0)
435   Вызывает RecordImgMediaSourceOpenedEvent(*PinnedLoader)
```

<a id="sym-451497"></a>

## FImgMediaPlayer::Open

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 444 · function

```
bool FImgMediaPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> &,const FString &,const IMediaOptions *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 444–447

```
446 Возвращает false
```

<a id="sym-451498"></a>

## FImgMediaPlayer::TickInput

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 449 · function

```
void FImgMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan)
```

AST · строки 449–487

```
451 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImgMedia_PlayerTickInput)
453 Если (!Loader.IsValid() || (CurrentState == EMediaState::Error))
455   Завершает вызов без значения
462 Вызывает Loader->SetIsPaused(CurrentState != EMediaState::Playing)
464 Вызывает Loader->TickFrame()
467 Если ((CurrentState == EMediaState::Preparing) && Loader->IsInitialized())
469   Если (Loader->GetSequenceDim().GetMin() == 0)
471     Записывает в CurrentState значение EMediaState::Error
473     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpenFailed)
475   Иначе
477     Записывает в CurrentDuration значение Loader->GetSequenceDuration()
478     Записывает в CurrentState значение EMediaState::Stopped
480     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
481     Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaOpened)
486 Вызывает Scheduler->TickInput(FTimespan::Zero(), FTimespan::MinValue())
```

<a id="sym-451499"></a>

## FImgMediaPlayer::FlushOnSeekStarted

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 489 · function

```
bool FImgMediaPlayer::FlushOnSeekStarted() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 489–492

```
491 Возвращает true
```

<a id="sym-451500"></a>

## FImgMediaPlayer::FlushOnSeekCompleted

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 494 · function

```
bool FImgMediaPlayer::FlushOnSeekCompleted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 494–497

```
496 Возвращает false
```

<a id="sym-451501"></a>

## FImgMediaPlayer::GetPlayerFeatureFlag

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 503 · function

```
bool FImgMediaPlayer::GetPlayerFeatureFlag(EFeatureFlag flag) const
```

AST · строки 503–515

```
505 Выбор ветви — switch (flag)
507   Ветка EFeatureFlag::UsePlaybackTimingV2
508   Ветка EFeatureFlag::PlayerUsesInternalFlushOnSeek
509     Возвращает true
510   Ветка default
511     Выходит из ближайшего цикла или switch — break;
514 Возвращает IMediaPlayer::GetPlayerFeatureFlag(flag)
```

<a id="sym-451502"></a>

## FImgMediaPlayer::RecordSourceOpenedEvent

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 518 · function

```
void FImgMediaPlayer::RecordSourceOpenedEvent() const
```

AST · строки 518–524

```
520 Если (Loader.IsValid())
522   Вызывает RecordImgMediaSourceOpenedEvent(*Loader)
```

<a id="sym-451503"></a>

## FImgMediaPlayer::IsInitialized

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 530 · function

```
bool FImgMediaPlayer::IsInitialized() const
```

AST · строки 530–536

```
532 Возвращает (CurrentState != EMediaState::Closed) && (CurrentState != EMediaState::Error) && (CurrentState != EMediaState::Preparing)
```

<a id="sym-451504"></a>

## FImgMediaPlayer::QueryCacheState

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 542 · function

```
bool FImgMediaPlayer::QueryCacheState(EMediaCacheState State,TRangeSet<FTimespan> & OutTimeRanges) const
```

AST · строки 542–567

```
544 Если (!Loader.IsValid())
546   Возвращает false
549 Если (State == EMediaCacheState::Loading)
551   Вызывает Loader->GetBusyTimeRanges(OutTimeRanges)
553 Иначе
553   Если (State == EMediaCacheState::Loaded)
555     Вызывает Loader->GetCompletedTimeRanges(OutTimeRanges)
557   Иначе
557     Если (State == EMediaCacheState::Pending)
559       Вызывает Loader->GetPendingTimeRanges(OutTimeRanges)
561     Иначе
563       Возвращает false
566 Возвращает true
```

<a id="sym-451505"></a>

## FImgMediaPlayer::CanControl

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 573 · function

```
bool FImgMediaPlayer::CanControl(EMediaControl Control) const
```

AST · строки 573–601

```
575 Если (Control == EMediaControl::BlockOnFetch)
577   Возвращает true
580 Если (!IsInitialized())
582   Возвращает false
585 Если (Control == EMediaControl::Pause)
587   Возвращает (CurrentState == EMediaState::Playing)
590 Если (Control == EMediaControl::Resume)
592   Возвращает (CurrentState != EMediaState::Playing)
595 Если ((Control == EMediaControl::Scrub) || (Control == EMediaControl::Seek))
597   Возвращает true
600 Возвращает false
```

<a id="sym-451506"></a>

## FImgMediaPlayer::GetDuration

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 604 · function

```
FTimespan FImgMediaPlayer::GetDuration() const
```

AST · строки 604–607

```
606 Возвращает CurrentDuration
```

<a id="sym-451507"></a>

## FImgMediaPlayer::GetRate

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 610 · function

```
float FImgMediaPlayer::GetRate() const
```

AST · строки 610–613

```
612 Возвращает CurrentRate
```

<a id="sym-451508"></a>

## FImgMediaPlayer::GetState

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 616 · function

```
EMediaState FImgMediaPlayer::GetState() const
```

AST · строки 616–619

```
618 Возвращает CurrentState
```

<a id="sym-451509"></a>

## FImgMediaPlayer::GetStatus

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 622 · function

```
EMediaStatus FImgMediaPlayer::GetStatus() const
```

AST · строки 622–625

```
624 Возвращает EMediaStatus::None
```

<a id="sym-451510"></a>

## FImgMediaPlayer::GetSupportedRates

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 628 · function

```
TRangeSet<float> FImgMediaPlayer::GetSupportedRates(EMediaRateThinning) const
```

AST · строки 628–638

```
630 Объявляет — TRangeSet<float> Result;
632 Если (IsInitialized())
634   Вызывает Result.Add(TRange<float>::Inclusive(-100000.0f, 100000.0f))
637 Возвращает Result
```

<a id="sym-451511"></a>

## FImgMediaPlayer::GetTime

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 641 · function

```
FTimespan FImgMediaPlayer::GetTime() const
```

AST · строки 641–644

```
643 Возвращает CurrentTime
```

<a id="sym-451512"></a>

## FImgMediaPlayer::IsLooping

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 647 · function

```
bool FImgMediaPlayer::IsLooping() const
```

AST · строки 647–650

```
649 Возвращает ShouldLoop
```

<a id="sym-451513"></a>

## FImgMediaPlayer::Seek

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 653 · function

```
bool FImgMediaPlayer::Seek(const FTimespan & Time,const FMediaSeekParams & InAdditionalParams)
```

AST · строки 653–691

```
656 Если (!IsInitialized())
658   Вызывает UE_LOGF(LogImgMedia, Warning, "Cannot seek while player is not ready")
659   Возвращает false
662 Если ((Time < FTimespan::Zero()) || (Time >= CurrentDuration))
664   Вызывает UE_LOGF(LogImgMedia, Warning, "Invalid seek time %ls (media duration is %ls)", *Time.ToString(), *CurrentDuration.ToString())
665   Возвращает false
669 Если (CurrentState == EMediaState::Stopped)
671   Записывает в CurrentState значение EMediaState::Paused
674 Записывает в CurrentTime значение Time
675 Записывает в CurrentSeekIndex значение InAdditionalParams.NewSequenceIndex.Get(0)
676 Если (Loader.IsValid())
678   Вызывает Loader->Seek(FMediaTimeStamp(CurrentTime, CurrentSeekIndex, 0), LastNonZeroRate < 0.0f)
681 Если (CurrentState == EMediaState::Paused)
683   Вызывает Loader->RequestFrame(CurrentTime, CurrentRate, ShouldLoop)
686 Записывает в LastFetchTime значение FTimespan::MinValue()
688 Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::SeekCompleted)
690 Возвращает true
```

<a id="sym-451514"></a>

## FImgMediaPlayer::SetLooping

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 694 · function

```
bool FImgMediaPlayer::SetLooping(bool Looping)
```

AST · строки 694–699

```
696 Записывает в ShouldLoop значение Looping
698 Возвращает true
```

<a id="sym-451515"></a>

## FImgMediaPlayer::SetRate

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 702 · function

```
bool FImgMediaPlayer::SetRate(float Rate)
```

AST · строки 702–755

```
704 Если (!IsInitialized())
706   Вызывает UE_LOGF(LogImgMedia, Warning, "Cannot set play rate while player is not ready")
707   Возвращает false
710 Если (Rate == CurrentRate)
712   Возвращает true
715 Если (CurrentDuration == FTimespan::Zero())
717   Возвращает false
721 Если ((CurrentRate == 0.0f) && (Rate != 0.0f))
723   Если (CurrentState == EMediaState::Stopped)
725     Записывает в PlaybackRestarted значение true
728   Записывает в CurrentRate значение Rate
729   Записывает в LastNonZeroRate значение Rate
730   Записывает в CurrentState значение EMediaState::Playing
732   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackResumed)
734   Возвращает true
738 Если ((CurrentRate != 0.0f) && (Rate == 0.0f))
740   Записывает в LastNonZeroRate значение CurrentRate
741   Записывает в CurrentRate значение Rate
742   Записывает в CurrentState значение EMediaState::Paused
744   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackSuspended)
745   Возвращает true
748 Если (Rate != 0.0f)
750   Записывает в LastNonZeroRate значение Rate
752 Записывает в CurrentRate значение Rate
754 Возвращает true
```

<a id="sym-451516"></a>

## FImgMediaPlayer::SetBlockingPlaybackHint

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 757 · function

```
void FImgMediaPlayer::SetBlockingPlaybackHint(bool FacadeWillUseBlockingPlayback)
```

AST · строки 757–767

```
759 Если (PlaybackIsBlocking != FacadeWillUseBlockingPlayback)
761   Записывает в PlaybackIsBlocking значение FacadeWillUseBlockingPlayback
762   Если (Loader.IsValid() && IsInitialized())
764     Вызывает Loader->SetIsPlaybackBlocking(PlaybackIsBlocking)
```

<a id="sym-451517"></a>

## FImgMediaPlayer::FetchVideo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 772 · function

```
bool FImgMediaPlayer::FetchVideo(TRange<FTimespan> TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 772–775

```
774 Возвращает false
```

<a id="sym-451518"></a>

## FImgMediaPlayer::FlushSamples

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 778 · function

```
void FImgMediaPlayer::FlushSamples()
```

AST · строки 778–786

```
780 Если (IsInitialized())
782   Записывает в CurrentSeekIndex значение 0
783   Записывает в LastFetchTime значение FTimespan::MinValue()
784   Вызывает Loader->Flush()
```

<a id="sym-451519"></a>

## FImgMediaPlayer::DiscardVideoSamples

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 789 · function

```
bool FImgMediaPlayer::DiscardVideoSamples(const TRange<FMediaTimeStamp> & TimeRange,bool bReverse)
```

AST · строки 789–796

```
791 Если (Loader.IsValid() && IsInitialized())
793   Возвращает Loader->DiscardVideoSamples(TimeRange, ShouldLoop, CurrentRate)
795 Возвращает false
```

<a id="sym-451520"></a>

## FImgMediaPlayer::SetMinExpectedNextSequenceIndex

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 798 · function

```
void FImgMediaPlayer::SetMinExpectedNextSequenceIndex(TOptional<int32> InNextSequenceIndex)
```

AST · строки 798–800

```
799 Пустое тело функции.
```

<a id="sym-451521"></a>

## FImgMediaPlayer::FetchBestVideoSampleForTimeRange

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 803 · function

```
IMediaSamples::EFetchBestSampleResult FImgMediaPlayer::FetchBestVideoSampleForTimeRange(const TRange<FMediaTimeStamp> & TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample,bool bReverse,bool bConsistentResult)
```

AST · строки 803–835

```
807 Объявляет — IMediaSamples::EFetchBestSampleResult SampleResult = EFetchBestSampleResult::NoSample;
809 Если (Loader.IsValid() && IsInitialized())
812   Записывает в SampleResult значение Loader->FetchBestVideoSampleForTimeRange(TimeRange, OutSample, ShouldLoop, LastNonZeroRate)
813   Вызывает Scheduler->TickInput(FTimespan::Zero(), FTimespan::MinValue())
814   Если (SampleResult == IMediaSamples::EFetchBestSampleResult::Ok)
816     Записывает в CurrentTime значение OutSample->GetTime().Time
819     Если (!ShouldLoop)
822       Если ((CurrentRate < 0.0f) ? Loader->IsFrameFirst(CurrentTime) : Loader->IsFrameLast(CurrentTime))
825         Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackEndReached)
826         Записывает в CurrentState значение EMediaState::Stopped
827         Записывает в CurrentRate значение 0.0f
828         Записывает в LastNonZeroRate значение 0.0f
829         Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::PlaybackSuspended)
834 Возвращает SampleResult
```

<a id="sym-451522"></a>

## FImgMediaPlayer::PeekVideoSampleTime

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 838 · function

```
bool FImgMediaPlayer::PeekVideoSampleTime(FMediaTimeStamp & TimeStamp)
```

AST · строки 838–846

```
840 Если (Loader.IsValid() && IsInitialized())
843   Возвращает Loader->PeekVideoSampleTime(TimeStamp, ShouldLoop, LastNonZeroRate, GetTime())
845 Возвращает false
```

<a id="sym-451523"></a>

## FImgMediaPlayer::GetAudioTrackFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 851 · function

```
bool FImgMediaPlayer::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 851–854

```
853 Возвращает false
```

<a id="sym-451524"></a>

## FImgMediaPlayer::GetNumTracks

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 857 · function

```
int32 FImgMediaPlayer::GetNumTracks(EMediaTrackType TrackType) const
```

AST · строки 857–860

```
859 Возвращает (Loader.IsValid() && (TrackType == EMediaTrackType::Video)) ? 1 : 0
```

<a id="sym-451525"></a>

## FImgMediaPlayer::GetNumTrackFormats

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 863 · function

```
int32 FImgMediaPlayer::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 863–866

```
865 Возвращает ((TrackIndex == 0) && (GetNumTracks(TrackType) > 0)) ? 1 : 0
```

<a id="sym-451526"></a>

## FImgMediaPlayer::GetSelectedTrack

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 869 · function

```
int32 FImgMediaPlayer::GetSelectedTrack(EMediaTrackType TrackType) const
```

AST · строки 869–877

```
871 Если (!IsInitialized() || (TrackType != EMediaTrackType::Video))
873   Возвращает INDEX_NONE
876 Возвращает SelectedVideoTrack
```

<a id="sym-451527"></a>

## FImgMediaPlayer::GetTrackDisplayName

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 880 · function

```
FText FImgMediaPlayer::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 880–888

```
882 Если (!IsInitialized() || (TrackType != EMediaTrackType::Video) || (TrackIndex != 0))
884   Возвращает FText::GetEmpty()
887 Возвращает LOCTEXT("DefaultVideoTrackName", "Video Track")
```

<a id="sym-451528"></a>

## FImgMediaPlayer::GetTrackFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 891 · function

```
int32 FImgMediaPlayer::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 891–894

```
893 Возвращает (GetSelectedTrack(TrackType) != INDEX_NONE) ? 0 : INDEX_NONE
```

<a id="sym-451529"></a>

## FImgMediaPlayer::GetTrackLanguage

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 897 · function

```
FString FImgMediaPlayer::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 897–905

```
899 Если (!IsInitialized() || (TrackType != EMediaTrackType::Video) || (TrackIndex != 0))
901   Возвращает FString()
904 Возвращает TEXT("und")
```

<a id="sym-451530"></a>

## FImgMediaPlayer::GetTrackName

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 908 · function

```
FString FImgMediaPlayer::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 908–916

```
910 Если (!IsInitialized() || (TrackType != EMediaTrackType::Video) || (TrackIndex != 0))
912   Возвращает FString()
915 Возвращает TEXT("VideoTrack")
```

<a id="sym-451531"></a>

## FImgMediaPlayer::GetVideoTrackFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 919 · function

```
bool FImgMediaPlayer::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

AST · строки 919–932

```
921 Если (!IsInitialized() || (TrackIndex != 0) || (FormatIndex != 0))
923   Возвращает false
926 Записывает в OutFormat.Dim значение Loader->GetSequenceDim()
927 Записывает в OutFormat.FrameRate значение Loader->GetSequenceFrameRate().AsDecimal()
928 Записывает в OutFormat.FrameRates значение TRange<float>(OutFormat.FrameRate)
929 Записывает в OutFormat.TypeName значение TEXT("Image")
931 Возвращает true
```

<a id="sym-451532"></a>

## FImgMediaPlayer::SelectTrack

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 935 · function

```
bool FImgMediaPlayer::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

AST · строки 935–950

```
937 Если (!IsInitialized() || (TrackType != EMediaTrackType::Video))
939   Возвращает false
942 Если ((TrackIndex != 0) && (TrackIndex != INDEX_NONE))
944   Возвращает false
947 Записывает в SelectedVideoTrack значение TrackIndex
949 Возвращает true
```

<a id="sym-451533"></a>

## FImgMediaPlayer::SetTrackFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 953 · function

```
bool FImgMediaPlayer::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

AST · строки 953–956

```
955 Возвращает (IsInitialized() && (TrackIndex == 0) && (FormatIndex == 0))
```

<a id="sym-451534"></a>

## FImgMediaPlayer::AddMediaTextureTrackerEventHandlers

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 961 · function

```
void FImgMediaPlayer::AddMediaTextureTrackerEventHandlers()
```

AST · строки 961–986

```
963 Если (!TrackerObjectRegisteredHandle.IsValid())
965   Записывает в TrackerObjectRegisteredHandle значение FMediaTextureTracker::Get().OnObjectRegistered().AddLambda( [this](TObjectPtr<UMediaTexture> ChangedTexture, const FMediaTextureTrackerObjectPtr& /*ChangedInfo*/) { if (ChangedTexture == MediaTextureWeakPtr.Get()) { RebuildTileVisibilityProviders(); } })
975 Если (!TrackerObjectUnregisteredHandle.IsValid())
977   Записывает в TrackerObjectUnregisteredHandle значение FMediaTextureTracker::Get().OnObjectUnregistered().AddLambda( [this](TObjectPtr<UMediaTexture> ChangedTexture, const FMediaTextureTrackerObjectPtr& /*ChangedInfo*/) { if (ChangedTexture == MediaTextureWeakPtr.Get()) { RebuildTileVisibilityProviders(); } })
```

<a id="sym-451535"></a>

## FImgMediaPlayer::AddMediaTextureTrackerEventHandlers::__anonbbb32dfe0902

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 967 · function

```
FImgMediaPlayer::AddMediaTextureTrackerEventHandlers::__anonbbb32dfe0902(TObjectPtr<UMediaTexture> ChangedTexture, const FMediaTextureTrackerObjectPtr& )
```

Лямбда AST · строки 967–972

```
966 Захват лямбды — [this]
968 Если (ChangedTexture == MediaTextureWeakPtr.Get())
970   Вызывает RebuildTileVisibilityProviders()
```

<a id="sym-451536"></a>

## FImgMediaPlayer::AddMediaTextureTrackerEventHandlers::__anonbbb32dfe0a02

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 979 · function

```
FImgMediaPlayer::AddMediaTextureTrackerEventHandlers::__anonbbb32dfe0a02(TObjectPtr<UMediaTexture> ChangedTexture, const FMediaTextureTrackerObjectPtr& )
```

Лямбда AST · строки 979–984

```
978 Захват лямбды — [this]
980 Если (ChangedTexture == MediaTextureWeakPtr.Get())
982   Вызывает RebuildTileVisibilityProviders()
```

<a id="sym-451537"></a>

## FImgMediaPlayer::RemoveMediaTextureTrackerEventHandlers

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 988 · function

```
void FImgMediaPlayer::RemoveMediaTextureTrackerEventHandlers()
```

AST · строки 988–1000

```
990 Если (TrackerObjectRegisteredHandle.IsValid())
992   Вызывает FMediaTextureTracker::Get().OnObjectRegistered().Remove(TrackerObjectRegisteredHandle)
993   Вызывает TrackerObjectRegisteredHandle.Reset()
995 Если (TrackerObjectUnregisteredHandle.IsValid())
997   Вызывает FMediaTextureTracker::Get().OnObjectUnregistered().Remove(TrackerObjectUnregisteredHandle)
998   Вызывает TrackerObjectUnregisteredHandle.Reset()
```

<a id="sym-451538"></a>

## FImgMediaPlayer::RebuildTileVisibilityProviders

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaPlayer.cpp, строка 1002 · function

```
void FImgMediaPlayer::RebuildTileVisibilityProviders()
```

AST · строки 1002–1104

```
1011 Если (!Loader.IsValid())
1013   Завершает вызов без значения
1016 Объявляет — const TSharedPtr<FImgMediaTileVisibilityResolver, ESPMode::ThreadSafe>& Resolver = Loader->GetTileVisibilityResolver();
1018 Вызывает Resolver->ClearProviders()
1019 Вызывает OwnedTileVisibilityProviders.Reset()
1021 Объявляет — UMediaTexture* Texture = MediaTextureWeakPtr.Get();
1022 Если (Texture == nullptr)
1024   Завершает вызов без значения
1027 Объявляет — const TArray<TWeakPtr<FMediaTextureTrackerObject, ESPMode::ThreadSafe>>* BoundObjects = FMediaTextureTracker::Get().GetObjects(Texture);
1029 Если (BoundObjects == nullptr)
1031   Завершает вызов без значения
1034 Объявляет — TSharedPtr<FImgMediaSceneViewExtension, ESPMode::ThreadSafe> SceneViewExtension = IImgMediaModule::Get().GetSceneViewExtension();
1037 Перебор — for (const TWeakPtr<FMediaTextureTrackerObject, ESPMode::ThreadSafe>& WeakTrackerObj : *BoundObjects)
1039   Объявляет — TSharedPtr<FMediaTextureTrackerObject, ESPMode::ThreadSafe> TrackerObj = WeakTrackerObj.Pin();
1040   Если (!TrackerObj.IsValid())
1042     Переходит к следующей итерации — continue;
1046   Если (TrackerObj->TileVisibilityProvider.IsValid())
1048     Вызывает Resolver->RegisterProvider(TrackerObj->TileVisibilityProvider.ToSharedRef())
1049     Переходит к следующей итерации — continue;
1054   Объявляет — AActor* OwnerActor = TrackerObj->Object.Get();
1055   Если (OwnerActor == nullptr)
1057     Переходит к следующей итерации — continue;
1059   Объявляет — UMeshComponent* MeshComponent = Cast<UMeshComponent>( OwnerActor->FindComponentByClass(UMeshComponent::StaticClass()));
1061   Если (MeshComponent == nullptr)
1063     Переходит к следующей итерации — continue;
1066   Объявляет — TSharedPtr<IMediaTileVisibilityProvider, ESPMode::ThreadSafe> Provider;
1067   Выбор ветви — switch (TrackerObj->VisibleMipsTilesCalculations)
1069     Ветка EMediaTextureVisibleMipsTiles::Plane
1071       Объявляет — FImgMediaPlaneVisibilityProviderParams ProviderParams;
1072       Записывает в ProviderParams.MeshComponent значение MeshComponent
1073       Записывает в ProviderParams.SceneViewExtension значение SceneViewExtension
1074       Записывает в ProviderParams.MipMapLODBias значение TrackerObj->MipMapLODBias
1075       Записывает в ProviderParams.MipLevelToUpscale значение TrackerObj->MipLevelToUpscale
1076       Записывает в ProviderParams.TargetViewResolutionMask значение TrackerObj->TargetViewResolutionMask
1077       Записывает в Provider значение MakeShared<FImgMediaPlaneVisibilityProvider, ESPMode::ThreadSafe>(ProviderParams)
1078       Выходит из ближайшего цикла или switch — break;
1080     Ветка EMediaTextureVisibleMipsTiles::Sphere
1082       Объявляет — FImgMediaSphereVisibilityProviderParams ProviderParams;
1083       Записывает в ProviderParams.MeshComponent значение MeshComponent
1084       Записывает в ProviderParams.SceneViewExtension значение SceneViewExtension
1085       Записывает в ProviderParams.MipMapLODBias значение TrackerObj->MipMapLODBias
1086       Записывает в ProviderParams.MipLevelToUpscale значение TrackerObj->MipLevelToUpscale
1087       Записывает в ProviderParams.bAdaptivePoleMipUpscaling значение TrackerObj->bAdaptivePoleMipUpscaling
1088       Записывает в ProviderParams.MeshRange значение TrackerObj->MeshRange
1089       Записывает в ProviderParams.TargetViewResolutionMask значение TrackerObj->TargetViewResolutionMask
1090       Записывает в Provider значение MakeShared<FImgMediaSphereVisibilityProvider, ESPMode::ThreadSafe>(ProviderParams)
1091       Выходит из ближайшего цикла или switch — break;
1093     Ветка EMediaTextureVisibleMipsTiles::None
1094     Ветка default
1095       Выходит из ближайшего цикла или switch — break;
1098   Если (Provider.IsValid())
1100     Вызывает OwnedTileVisibilityProviders.Add(Provider)
1101     Вызывает Resolver->RegisterProvider(Provider.ToSharedRef())
```

<a id="sym-451539"></a>

## FImgMediaTextureSample::FImgMediaTextureSample

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 24 · function

```
FImgMediaTextureSample::FImgMediaTextureSample()
```

AST · строки 24–31

```
25 Инициализирует — : Duration(FTimespan::Zero()) , OutputDim(FIntPoint::ZeroValue) , Time(FTimespan::Zero()) , NumMipMaps(1) , TilingDesc() , SourceColorSettings()
31 Пустое тело функции.
```

<a id="sym-451540"></a>

## FImgMediaTextureSample::Initialize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 46 · function

```
void FImgMediaTextureSample::Initialize(FImgMediaFrame & InFrame,const FIntPoint & InOutputDim,FMediaTimeStamp InTime,FTimespan InDuration,uint8 InNumMipMaps,FMediaTextureTilingDescription InTilingDesc,TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> InSourceColorSettings)
```

AST · строки 46–69

```
55 Записывает в Duration значение InDuration
56 Записывает в Frame значение InFrame
57 Записывает в OutputDim значение InOutputDim
58 Записывает в Time значение InTime
59 Записывает в NumMipMaps значение InNumMipMaps
60 Записывает в TilingDesc значение InTilingDesc
61 Записывает в SourceColorSettings значение InSourceColorSettings
65 Если ((Frame.Data.IsValid() == false) && (Frame.GetSampleConverter() == nullptr))
67   Записывает в NumMipMaps значение 1
```

<a id="sym-451541"></a>

## FImgMediaTextureSample::GetBuffer

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 75 · function

```
const void * FImgMediaTextureSample::GetBuffer()
```

Возвращает результат Frame.Data.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Frame.Data.Get()
```

<a id="sym-451542"></a>

## FImgMediaTextureSample::GetDim

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 80 · function

```
FIntPoint FImgMediaTextureSample::GetDim() const
```

Возвращает результат Frame.GetDim без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Frame.GetDim()
```

<a id="sym-451543"></a>

## FImgMediaTextureSample::GetNumMips

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 85 · function

```
uint8 FImgMediaTextureSample::GetNumMips() const
```

AST · строки 85–88

```
87 Возвращает NumMipMaps
```

<a id="sym-451544"></a>

## FImgMediaTextureSample::GetTilingDescription

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 90 · function

```
FMediaTextureTilingDescription FImgMediaTextureSample::GetTilingDescription() const
```

AST · строки 90–93

```
92 Возвращает TilingDesc
```

<a id="sym-451545"></a>

## FImgMediaTextureSample::GetDuration

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 95 · function

```
FTimespan FImgMediaTextureSample::GetDuration() const
```

AST · строки 95–98

```
97 Возвращает Duration
```

<a id="sym-451546"></a>

## FImgMediaTextureSample::GetFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 100 · function

```
EMediaTextureSampleFormat FImgMediaTextureSample::GetFormat() const
```

AST · строки 100–103

```
102 Возвращает Frame.Format
```

<a id="sym-451547"></a>

## FImgMediaTextureSample::GetOutputDim

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 105 · function

```
FIntPoint FImgMediaTextureSample::GetOutputDim() const
```

AST · строки 105–108

```
107 Возвращает OutputDim
```

<a id="sym-451548"></a>

## FImgMediaTextureSample::GetStride

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 110 · function

```
uint32 FImgMediaTextureSample::GetStride() const
```

AST · строки 110–113

```
112 Возвращает Frame.Stride
```

<a id="sym-451549"></a>

## FImgMediaTextureSample::GetTexture

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 116 · function

```
FRHITexture * FImgMediaTextureSample::GetTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 116–119

```
118 Возвращает nullptr
```

<a id="sym-451550"></a>

## FImgMediaTextureSample::GetMediaTextureSampleConverter

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 122 · function

```
IMediaTextureSampleConverter * FImgMediaTextureSample::GetMediaTextureSampleConverter()
```

Возвращает результат Frame.GetSampleConverter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Frame.GetSampleConverter()
```

<a id="sym-451551"></a>

## FImgMediaTextureSample::GetTime

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 127 · function

```
FMediaTimeStamp FImgMediaTextureSample::GetTime() const
```

AST · строки 127–130

```
129 Возвращает Time
```

<a id="sym-451552"></a>

## FImgMediaTextureSample::IsCacheable

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 132 · function

```
bool FImgMediaTextureSample::IsCacheable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 132–135

```
134 Возвращает true
```

<a id="sym-451553"></a>

## FImgMediaTextureSample::IsOutputSrgb

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 137 · function

```
bool FImgMediaTextureSample::IsOutputSrgb() const
```

AST · строки 137–150

```
139 Если (SourceColorSettings.IsValid())
141   Объявляет — const UE::Color::EEncoding EncodingOverride = SourceColorSettings->GetEncodingOverride();
143   Если (EncodingOverride != UE::Color::EEncoding::None)
145     Возвращает EncodingOverride == UE::Color::EEncoding::sRGB
149 Возвращает Frame.IsOutputSrgb()
```

<a id="sym-451554"></a>

## FImgMediaTextureSample::GetSourceColorSpace

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 152 · function

```
const UE::Color::FColorSpace & FImgMediaTextureSample::GetSourceColorSpace() const
```

Границы Ctags · строки 152–163

```
155 Объявляет — const UE::Color::FColorSpace& DefaultColorSpace = UE::Color::FColorSpace::GetWorking();
157 Если (SourceColorSettings.IsValid())
159   Возвращает SourceColorSettings->GetColorSpaceOverride(DefaultColorSpace)
162 Возвращает DefaultColorSpace
```

<a id="sym-451555"></a>

## FImgMediaTextureSample::GetEncodingType

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 165 · function

```
UE::Color::EEncoding FImgMediaTextureSample::GetEncodingType() const
```

AST · строки 165–178

```
167 Если (SourceColorSettings.IsValid())
169   Объявляет — const UE::Color::EEncoding EncodingOverride = SourceColorSettings->GetEncodingOverride();
171   Если (EncodingOverride != UE::Color::EEncoding::None)
173     Возвращает EncodingOverride
177 Возвращает IMediaTextureSample::GetEncodingType()
```

<a id="sym-451556"></a>

## FImgMediaTextureSample::GetChromaticAdapationMethod

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Player/ImgMediaTextureSample.h, строка 180 · function

```
UE::Color::EChromaticAdaptationMethod FImgMediaTextureSample::GetChromaticAdapationMethod() const
```

AST · строки 180–188

```
182 Если (SourceColorSettings.IsValid())
184   Возвращает SourceColorSettings->GetChromaticAdaptationMethod()
187 Возвращает IMediaTextureSample::GetChromaticAdapationMethod()
```

<a id="sym-451557"></a>

## ImgMedia::DDS::GetDDSFormatInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 38 · function

```
const FDDSFormatInfo * ImgMedia::DDS::GetDDSFormatInfo(UE::DDS::EDXGIFormat InFormat)
```

AST · строки 38–56

```
42 Если (InFormat == UE::DDS::EDXGIFormat::UNKNOWN)
44   Возвращает nullptr
47 Цикл — for (size_t Index = 0; Index < sizeof(FormatInfoList)/sizeof(*FormatInfoList); ++Index)
49   Если (InFormat == FormatInfoList[Index].Format)
51     Возвращает &FormatInfoList[Index]
55 Возвращает nullptr
```

<a id="sym-451558"></a>

## ImgMedia::DDS::IsFormatBlockCompressed

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 58 · function

```
bool ImgMedia::DDS::IsFormatBlockCompressed(UE::DDS::EDXGIFormat InDXGIFormat)
```

AST · строки 58–62

```
60 Объявляет — const FDDSFormatInfo* FormatInfo = GetDDSFormatInfo(InDXGIFormat);
61 Возвращает FormatInfo ? FormatInfo->bIsBlockCompressed : false
```

<a id="sym-451559"></a>

## ImgMedia::DDS::GetMediaTextureSampleFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 65 · function

```
bool ImgMedia::DDS::GetMediaTextureSampleFormat(const UE::DDS::EDXGIFormat & InDXGIFormat,EMediaTextureSampleFormat & OutFormat,bool & bOutIsBlockCompressed)
```

AST · строки 65–113

```
67 Выбор ветви — switch (InDXGIFormat)
69   Ветка UE::DDS::EDXGIFormat::BC1_TYPELESS
70   Ветка UE::DDS::EDXGIFormat::BC1_UNORM
71   Ветка UE::DDS::EDXGIFormat::BC1_UNORM_SRGB
72     Записывает в OutFormat значение EMediaTextureSampleFormat::DXT1
73     Записывает в bOutIsBlockCompressed значение true
74     Выходит из ближайшего цикла или switch — break;
75   Ветка UE::DDS::EDXGIFormat::BC3_TYPELESS
76   Ветка UE::DDS::EDXGIFormat::BC3_UNORM
77   Ветка UE::DDS::EDXGIFormat::BC3_UNORM_SRGB
78     Записывает в OutFormat значение EMediaTextureSampleFormat::DXT5
79     Записывает в bOutIsBlockCompressed значение true
80     Выходит из ближайшего цикла или switch — break;
81   Ветка UE::DDS::EDXGIFormat::BC4_TYPELESS
82   Ветка UE::DDS::EDXGIFormat::BC4_UNORM
83   Ветка UE::DDS::EDXGIFormat::BC4_SNORM
84     Записывает в OutFormat значение EMediaTextureSampleFormat::BC4
85     Записывает в bOutIsBlockCompressed значение true
86     Выходит из ближайшего цикла или switch — break;
87   Ветка UE::DDS::EDXGIFormat::B8G8R8A8_TYPELESS
88   Ветка UE::DDS::EDXGIFormat::B8G8R8A8_UNORM
89   Ветка UE::DDS::EDXGIFormat::R8G8B8A8_SNORM
90   Ветка UE::DDS::EDXGIFormat::B8G8R8A8_UNORM_SRGB
91     Записывает в OutFormat значение EMediaTextureSampleFormat::CharBGRA
92     Записывает в bOutIsBlockCompressed значение false
93     Выходит из ближайшего цикла или switch — break;
94   Ветка UE::DDS::EDXGIFormat::R8G8B8A8_TYPELESS
95   Ветка UE::DDS::EDXGIFormat::R8G8B8A8_UNORM
96   Ветка UE::DDS::EDXGIFormat::R8G8B8A8_UNORM_SRGB
97     Записывает в OutFormat значение EMediaTextureSampleFormat::CharRGBA
98     Записывает в bOutIsBlockCompressed значение false
99     Выходит из ближайшего цикла или switch — break;
100   Ветка UE::DDS::EDXGIFormat::R16G16B16A16_FLOAT
101     Записывает в OutFormat значение EMediaTextureSampleFormat::FloatRGBA
102     Записывает в bOutIsBlockCompressed значение false
103     Выходит из ближайшего цикла или switch — break;
105   Ветка default
106     Вызывает UE_LOGF(LogImgMedia, Error, "Unsupported compression format, only BC1/DXT1, BC3/DXT5, BC4 & FloatRGBA are currently supported.")
107     Записывает в OutFormat значение EMediaTextureSampleFormat::Undefined
108     Записывает в bOutIsBlockCompressed значение false
109     Возвращает false
112 Возвращает true
```

<a id="sym-451560"></a>

## ImgMedia::DDS::IsMipValid

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 118 · function

```
bool ImgMedia::DDS::IsMipValid(const UE::DDS::FDDSMip & InMip,bool bIsBlockCompressed)
```

AST · строки 118–128

```
120 Если (bIsBlockCompressed)
124   Возвращает FMath::Min(InMip.Width, InMip.Height) >= 4 /* CompressionBlockSize */
127 Возвращает true
```

<a id="sym-451561"></a>

## ImgMedia::DDS::GetTotalMipDataSize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 131 · function

```
SIZE_T ImgMedia::DDS::GetTotalMipDataSize(const TUniquePtr<UE::DDS::FDDSFile> & DDS)
```

AST · строки 131–146

```
133 Объявляет — const bool bIsBlockCompressed = IsFormatBlockCompressed(DDS->DXGIFormat);
134 Объявляет — SIZE_T TotalMipDataSize = 0;
135 Перебор — for (const UE::DDS::FDDSMip& Mip : DDS->Mips)
137   Если (!IsMipValid(Mip, bIsBlockCompressed))
139     Выходит из ближайшего цикла или switch — break;
142   Обновляет TotalMipDataSize операцией += с static_cast<SIZE_T>(Mip.DataSize)
145 Возвращает TotalMipDataSize
```

<a id="sym-451562"></a>

## ImgMedia::DDS::GetMipCount

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 149 · function

```
int32 ImgMedia::DDS::GetMipCount(const TUniquePtr<UE::DDS::FDDSFile> & DDS)
```

AST · строки 149–166

```
151 Объявляет — const bool bIsBlockCompressed = IsFormatBlockCompressed(DDS->DXGIFormat);
152 Объявляет — int32 MipCount = 0;
155 Перебор — for (const UE::DDS::FDDSMip& Mip : DDS->Mips)
157   Если (!IsMipValid(Mip, bIsBlockCompressed))
159     Выходит из ближайшего цикла или switch — break;
162   Операция — ++MipCount
165 Возвращает FMath::Min(MipCount, static_cast<int32>(MAX_TEXTURE_MIP_COUNT))
```

<a id="sym-451563"></a>

## ImgMedia::DDS::IsFloatFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 169 · function

```
bool ImgMedia::DDS::IsFloatFormat(UE::DDS::EDXGIFormat InFormat)
```

AST · строки 169–186

```
171 Выбор ветви — switch (InFormat)
173   Ветка UE::DDS::EDXGIFormat::R32G32B32A32_FLOAT
174   Ветка UE::DDS::EDXGIFormat::R32G32B32_FLOAT
175   Ветка UE::DDS::EDXGIFormat::R16G16B16A16_FLOAT
176   Ветка UE::DDS::EDXGIFormat::R32G32_FLOAT
177   Ветка UE::DDS::EDXGIFormat::R11G11B10_FLOAT
178   Ветка UE::DDS::EDXGIFormat::R16G16_FLOAT
179   Ветка UE::DDS::EDXGIFormat::D32_FLOAT
180   Ветка UE::DDS::EDXGIFormat::R32_FLOAT
181   Ветка UE::DDS::EDXGIFormat::R16_FLOAT
182     Возвращает true
183   Ветка default
184     Возвращает false
```

<a id="sym-451564"></a>

## ImgMedia::DDS::DDSPayloadIsSRGB

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 189 · function

```
bool ImgMedia::DDS::DDSPayloadIsSRGB(const TUniquePtr<UE::DDS::FDDSFile> & DDS)
```

AST · строки 189–218

```
192 Если (IsFloatFormat(DDS->DXGIFormat))
194   Возвращает false
197 Если (DDS->CreateFlags & UE::DDS::FDDSFile::CREATE_FLAG_WAS_D3D9)
201   Возвращает true
203 Иначе
203   Если (UE::DDS::DXGIFormatHasLinearAndSRGBForm(DDS->DXGIFormat))
207     Возвращает UE::DDS::DXGIFormatIsSRGB(DDS->DXGIFormat)
209   Иначе
216     Возвращает true
```

<a id="sym-451565"></a>

## ImgMedia::DDS::GetFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 221 · function

```
FImgMediaFrameInfo ImgMedia::DDS::GetFrameInfo(const TUniquePtr<UE::DDS::FDDSFile> & DDS)
```

AST · строки 221–240

```
223 Объявляет — FImgMediaFrameInfo OutInfo;
225 Записывает в OutInfo.CompressionName значение UE::DDS::DXGIFormatGetName(DDS->DXGIFormat)
226 Записывает в OutInfo.Dim.X значение DDS->Width
227 Записывает в OutInfo.Dim.Y значение DDS->Height
228 Записывает в OutInfo.UncompressedSize значение GetTotalMipDataSize(DDS)
229 Записывает в OutInfo.NumMipLevels значение GetMipCount(DDS)
230 Записывает в OutInfo.FormatName значение TEXT("DDS")
231 Записывает в OutInfo.FrameRate значение GetDefault<UImgMediaSettings>()->DefaultFrameRate
232 Записывает в OutInfo.Srgb значение DDSPayloadIsSRGB(DDS)
233 Записывает в OutInfo.NumChannels значение 4
234 Записывает в OutInfo.bHasTiles значение false
235 Записывает в OutInfo.TileDimensions значение OutInfo.Dim
236 Записывает в OutInfo.NumTiles значение FIntPoint(1, 1)
237 Записывает в OutInfo.TileBorder значение 0
239 Возвращает OutInfo
```

<a id="sym-451566"></a>

## FDdsReader::FDdsReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 249 · function

```
FDdsReader::FDdsReader(const FString & InFilename)
```

AST · строки 249–254

```
250 Инициализирует — : Filename(InFilename) , ArFileReader(IFileManager::Get().CreateFileReader(*InFilename)) , StartSeekPos(0)
253 Пустое тело функции.
```

<a id="sym-451567"></a>

## FDdsReader::ReadHeaderAndPrepare

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 257 · function

```
TUniquePtr<UE::DDS::FDDSFile> FDdsReader::ReadHeaderAndPrepare()
```

AST · строки 257–287

```
259 Объявляет — TArray64<uint8> HeaderData;
260 Если (!ReadHeaderData(HeaderData))
262   Возвращает nullptr
265 Объявляет — UE::DDS::EDDSError Error;
266 Объявляет — TUniquePtr<UE::DDS::FDDSFile> DDS = TUniquePtr<UE::DDS::FDDSFile>(UE::DDS::FDDSFile::CreateFromDDSInMemory(HeaderData.GetData(), HeaderData.Num(), &Error, UE::DDS::EDDSReadMipMode::HeaderWithMipInfo));
267 Если (!DDS.IsValid())
269   Вызывает check(Error != UE::DDS::EDDSError::OK)
270   Если (Error != UE::DDS::EDDSError::NotADds && Error != UE::DDS::EDDSError::IoError)
272     Вызывает UE_LOGF(LogImgMedia, Warning, "Failed to load DDS (Error=%d) [%ls]", (int)Error, *Filename)
275   Возвращает nullptr
278 Объявляет — const int64 SizeOfFile = ArFileReader->TotalSize();
279 Объявляет — int64 TotalMipDataSize = 0;
280 Перебор — for (const UE::DDS::FDDSMip& Mip : DDS->Mips)
282   Обновляет TotalMipDataSize операцией += с Mip.DataSize
284 Записывает в StartSeekPos значение SizeOfFile - TotalMipDataSize
286 Возвращает MoveTemp(DDS)
```

<a id="sym-451568"></a>

## FDdsReader::ReadRawMipData

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 290 · function

```
void FDdsReader::ReadRawMipData(int64 MipDataOffset,void * MipData,int64 MipDataSize) const
```

AST · строки 290–297

```
292 Если (ArFileReader.IsValid())
294   Вызывает ArFileReader->Seek(StartSeekPos + MipDataOffset)
295   Вызывает ArFileReader->Serialize(MipData, MipDataSize)
```

<a id="sym-451569"></a>

## FDdsReader::Close

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 300 · function

```
void FDdsReader::Close()
```

AST · строки 300–306

```
302 Если (ArFileReader.IsValid())
304   Вызывает ArFileReader->Close()
```

<a id="sym-451570"></a>

## FDdsReader::ReadHeaderData

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 311 · function

```
bool FDdsReader::ReadHeaderData(TArray64<uint8> & OutHeader) const
```

AST · строки 311–335

```
313 Если (!ArFileReader.IsValid())
315   Возвращает false
318 Объявляет — const int64 SizeOfFile = ArFileReader->TotalSize();
319 Объявляет — const int64 MinimalHeaderSize = UE::DDS::GetDDSHeaderMinimalSize();
322 Если (SizeOfFile > MinimalHeaderSize)
324   Объявляет — const int64 MaximalHeaderSize = UE::DDS::GetDDSHeaderMaximalSize();
325   Объявляет — const int64 BytesToRead = FMath::Min(SizeOfFile, MaximalHeaderSize);
327   Вызывает OutHeader.Reset(BytesToRead)
328   Вызывает OutHeader.AddUninitialized(BytesToRead)
329   Вызывает ArFileReader->Serialize(OutHeader.GetData(), OutHeader.Num())
331   Возвращает true
334 Возвращает false
```

<a id="sym-451571"></a>

## FDdsImgMediaReader::FDdsImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 353 · function

```
FDdsImgMediaReader::FDdsImgMediaReader(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & InLoader)
```

AST · строки 353–355

```
354 Инициализирует — : LoaderPtr(InLoader)
355 Пустое тело функции.
```

<a id="sym-451572"></a>

## FDdsImgMediaReader::~FDdsImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 357 · prototype

```
FDdsImgMediaReader::~FDdsImgMediaReader()
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451573"></a>

## FDdsImgMediaReader::GetFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 362 · function

```
bool FDdsImgMediaReader::GetFrameInfo(const FString & ImagePath,FImgMediaFrameInfo & OutInfo)
```

AST · строки 362–393

```
364 Объявляет — FDdsReader Reader(ImagePath);
365 Объявляет — TUniquePtr<UE::DDS::FDDSFile> DDS = Reader.ReadHeaderAndPrepare();
366 Если (!DDS.IsValid())
368   Вызывает UE_LOGFMT(LogImgMedia, Warning, "FDdsImgMediaReader: Failed to load image {0}", ImagePath)
369   Возвращает false
372 Объявляет — EMediaTextureSampleFormat SampleFormat;
373 Объявляет — bool bIsBlockCompressed;
374 Если (!ImgMedia::DDS::GetMediaTextureSampleFormat(DDS->DXGIFormat, SampleFormat, bIsBlockCompressed))
376   Вызывает UE_LOGFMT(LogImgMedia, Error, "FDdsImgMediaReader: Texture format {0} is not currently supported.", UE::DDS::DXGIFormatGetName(DDS->DXGIFormat))
377   Возвращает false
380 Объявляет — const int32 MipCount = ImgMedia::DDS::GetMipCount(DDS);
381 Если (MipCount > 1)
383   Если (bIsBlockCompressed && (!FMath::IsPowerOfTwo(DDS->Width) || !FMath::IsPowerOfTwo(DDS->Height)))
385     Вызывает UE_LOGFMT(LogImgMedia, Error, "FDdsImgMediaReader: Compressed textures with mip maps currently need to have power-of-two dimensions.")
386     Возвращает false
390 Записывает в OutInfo значение ImgMedia::DDS::GetFrameInfo(DDS)
392 Возвращает true
```

<a id="sym-451574"></a>

## FDdsImgMediaReader::ReadFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 396 · function

```
bool FDdsImgMediaReader::ReadFrame(int32 FrameId,const TMap<int32,FMediaTileSelection> & InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame)
```

AST · строки 396–475

```
398 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("DdsImgMedia.ReadFrame %d"), FrameId))
400 Объявляет — const TSharedPtr<FImgMediaLoader, ESPMode::ThreadSafe> Loader = LoaderPtr.Pin();
401 Если (!Loader.IsValid())
403   Возвращает false
406 Если (InMipTiles.IsEmpty())
408   Возвращает false
411 Объявляет — const FString& ImagePath = Loader->GetImagePath(FrameId, 0);
412 Объявляет — FDdsReader Reader(ImagePath);
414 Объявляет — TUniquePtr<UE::DDS::FDDSFile> DDS = Reader.ReadHeaderAndPrepare();
415 Если (!DDS.IsValid())
417   Вызывает UE_LOGF(LogImgMedia, Warning, "FDdsImgMediaReader: Failed to load image %ls", *ImagePath)
418   Возвращает false
421 Объявляет — int64 MipDataOffset = 0;
422 Объявляет — const int32 MipCount = ImgMedia::DDS::GetMipCount(DDS);
425 Цикл — for (int32 MipLevel = 0; MipLevel < MipCount; ++MipLevel)
427   Объявляет — const int64 MipDataSize = DDS->Mips[MipLevel].DataSize;
428   Объявляет — const bool bMipLevelRequested = InMipTiles.Contains(MipLevel);
429   Объявляет — const bool bMipLevelCached = OutFrame->MipTilesPresent.Contains(MipLevel);
431   Если (bMipLevelRequested && !bMipLevelCached)
433     Объявляет — const bool bBufferAllocated = OutFrame->Data.IsValid();
435     Если (!bBufferAllocated)
437       Объявляет — const SIZE_T TotalMipDataSize = ImgMedia::DDS::GetTotalMipDataSize(DDS);
438       Объявляет — void* Buffer = FMemory::Malloc(TotalMipDataSize, PLATFORM_CACHE_LINE_SIZE);
440       Объявляет — EMediaTextureSampleFormat SampleFormat;
441       Объявляет — bool bIsBlockCompressed;
442       Вызывает ImgMedia::DDS::GetMediaTextureSampleFormat(DDS->DXGIFormat, SampleFormat, bIsBlockCompressed)
444       Записывает в OutFrame->Data значение MakeShareable(Buffer, [](void* ObjectToDelete) { FMemory::Free(ObjectToDelete); })
445       Записывает в OutFrame->Stride значение DDS->Mips[0].RowStride
446       Вызывает OutFrame->SetInfo(ImgMedia::DDS::GetFrameInfo(DDS))
447       Записывает в OutFrame->Format значение SampleFormat
449       Вызывает OutFrame->MipTilesPresent.Reset()
452     Объявляет — void* MipData = static_cast<void*>((uint8*)OutFrame->Data.Get() + static_cast<SIZE_T>(MipDataOffset));
453     Вызывает Reader.ReadRawMipData(MipDataOffset, MipData, MipDataSize)
455     Вызывает OutFrame->MipTilesPresent.Emplace(MipLevel, InMipTiles[MipLevel])
456     Операция — OutFrame->NumTilesRead++
459   Обновляет MipDataOffset операцией += с MipDataSize
474 Возвращает true
```

<a id="sym-451575"></a>

## FDdsImgMediaReader::ReadFrame::__anonfe3976b80102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.cpp, строка 444 · function

```
FDdsImgMediaReader::ReadFrame::__anonfe3976b80102(void* ObjectToDelete)
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — []
444 Вызывает FMemory::Free(ObjectToDelete)
```

<a id="sym-451576"></a>

## FDdsImgMediaReader::FDdsImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.h, строка 23 · prototype

```
FDdsImgMediaReader::FDdsImgMediaReader(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & InLoader)
```

[Разбор связанной реализации](symbols-0452.md#sym-451571)

Комментарий исходника

```
Create and initialize a new instance.

@param InImageWrapperModule The image wrapper module to use.
```

<a id="sym-451577"></a>

## FDdsImgMediaReader::~FDdsImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.h, строка 25 · prototype

```
FDdsImgMediaReader::~FDdsImgMediaReader()
```

[Разбор связанной реализации](symbols-0452.md#sym-451572)

<a id="sym-451578"></a>

## FDdsImgMediaReader::GetFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.h, строка 31 · prototype

```
bool FDdsImgMediaReader::GetFrameInfo(const FString & ImagePath,FImgMediaFrameInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0452.md#sym-451573)

<a id="sym-451579"></a>

## FDdsImgMediaReader::ReadFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.h, строка 32 · prototype

```
bool FDdsImgMediaReader::ReadFrame(int32 FrameId,const TMap<int32,FMediaTileSelection> & InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame)
```

[Разбор связанной реализации](symbols-0452.md#sym-451574)

<a id="sym-451580"></a>

## FDdsImgMediaReader::CancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.h, строка 33 · function

```
void FDdsImgMediaReader::CancelFrame(int32 FrameNumber)
```

Границы Ctags · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-451581"></a>

## FDdsImgMediaReader::UncancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/DdsImgMediaReader.h, строка 34 · function

```
void FDdsImgMediaReader::UncancelFrame(int32 FrameNumber)
```

Границы Ctags · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-451582"></a>

## FExrImgMediaReader::FExrImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 32 · function

```
FExrImgMediaReader::FExrImgMediaReader(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & InLoader,const FString & InLayerName)
```

AST · строки 32–41

```
33 Инициализирует — : LoaderPtr(InLoader) , LayerName(InLayerName)
36 Объявляет — const UImgMediaSettings* Settings = GetDefault<UImgMediaSettings>();
38 Вызывает FOpenExr::SetGlobalThreadCount(Settings->ExrDecoderThreads == 0 ? FPlatformMisc::NumberOfCoresIncludingHyperthreads() : Settings->ExrDecoderThreads)
```

<a id="sym-451583"></a>

## FExrImgMediaReader::~FExrImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 43 · function

```
FExrImgMediaReader::~FExrImgMediaReader()
```

AST · строки 43–47

```
45 Объявляет — FScopeLock RegionScopeLock(&CanceledFramesCriticalSection);
46 Вызывает CanceledFrames.Reset()
```

<a id="sym-451584"></a>

## FExrImgMediaReader::GetFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 52 · function

```
bool FExrImgMediaReader::GetFrameInfo(const FString & ImagePath,FImgMediaFrameInfo & OutInfo)
```

AST · строки 52–68

```
54 Если (!GetInfo(ImagePath, OutInfo))
56   Возвращает false
61 Если (OutInfo.NumMipLevels > 1)
63   Записывает в OutInfo.NumMipLevels значение 1
64   Записывает в OutInfo.UncompressedSize значение GetMipBufferTotalSize(OutInfo.Dim, /*bInHasMips*/ false)
67 Возвращает true
```

<a id="sym-451585"></a>

## FExrImgMediaReader::ReadTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 70 · function

```
FExrImgMediaReader::EReadResult FExrImgMediaReader::ReadTiles(uint16 * Buffer,int64 BufferSize,const FString & ImagePath,const TArray<FIntRect> & TileRegions,FSampleConverterParameters & ConverterParams,const int32 CurrentMipLevel,TArray<UE::Math::TIntPoint<int64>> & OutBufferRegionsToCopy)
```

AST · строки 70–178

```
79 Ветка препроцессора — #if defined(PLATFORM_WINDOWS) && PLATFORM_WINDOWS
80   Объявляет — EReadResult Result = Success;
82   Объявляет — FExrReader ChunkReader;
83   Объявляет — int MipLevelDiv = 1 << CurrentMipLevel;
85   Объявляет — const FIntPoint MipResolution = (ConverterParams.FullResolution / MipLevelDiv).ComponentMax(FIntPoint(1,1));
87   Объявляет — FIntPoint DimensionInTiles ( FMath::CeilToInt(static_cast<float>(MipResolution.X) / ConverterParams.TileDimWithBorders.X) , FMath::CeilToInt(static_cast<float>(MipResolution.Y) / ConverterParams.TileDimWithBorders.Y));
91   Объявляет — TArray<int32> NumTilesPerLevel;
92   Объявляет — int32 NumMipLevels = ConverterParams.bMipsInSeparateFiles ? 1 : ConverterParams.NumMipLevels;
94   Вызывает FExrReader::CalculateTileOffsets( NumTilesPerLevel, ConverterParams.TileInfoPerMipLevel, ConverterParams.FullResolution, ConverterParams.TileDimWithBorders, NumMipLevels, ConverterParams.PixelSize)
103   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FExrImgMediaReader_ReadTiles_OpenFile")
104   Если (!ChunkReader.OpenExrAndPrepareForPixelReading(ImagePath, NumTilesPerLevel))
106     Возвращает Fail
110   Объявляет — int64 CurrentBufferPos = 0;
111   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FExrImgMediaReader_ReadTiles_ReadTiles")
112   Перебор — for (const FIntRect& RawTileRegion : TileRegions)
115     Объявляет — const FIntRect& TileRegion = FIntRect( FIntPoint(FMath::Max(RawTileRegion.Min.X, 0), FMath::Max(RawTileRegion.Min.Y, 0)), FIntPoint(FMath::Min(RawTileRegion.Max.X, DimensionInTiles.X), FMath::Min(RawTileRegion.Max.Y, DimensionInTiles.Y)));
119     Цикл — for (int32 TileRow = TileRegion.Min.Y; TileRow < TileRegion.Max.Y; TileRow++)
123       Объявляет — FScopeLock RegionScopeLock(&CanceledFramesCriticalSection);
124       Если (CanceledFrames.Remove(ConverterParams.FrameId) > 0)
126         Вызывает UE_LOGF(LogImgMedia, Verbose, "Reader %p: Canceling Frame %i At tile row # %i", this, ConverterParams.FrameId, TileRow)
127         Записывает в Result значение Cancelled
128         Выходит из ближайшего цикла или switch — break;
132       Объявляет — const uint16 Padding = FExrReader::TILE_PADDING;
133       Объявляет — const int StartTileIndex = TileRow * DimensionInTiles.X + TileRegion.Min.X;
135       Объявляет — bool bLastTile = TileRow + 1 == DimensionInTiles.Y && TileRegion.Max.X == DimensionInTiles.X;
136       Объявляет — const int EndTileIndex = TileRow * DimensionInTiles.X + TileRegion.Max.X;
138       Объявляет — int MipLevel = ConverterParams.bMipsInSeparateFiles ? 0 : CurrentMipLevel;
139       Вызывает ChunkReader.SeekTileWithinFile(StartTileIndex, MipLevel, CurrentBufferPos)
140       Объявляет — int64 ByteOffsetStart = 0;
141       Объявляет — int64 ByteOffsetEnd = 0;
143       Если (!ChunkReader.GetByteOffsetForTile(StartTileIndex, MipLevel, ByteOffsetStart) || !ChunkReader.GetByteOffsetForTile(EndTileIndex, MipLevel, ByteOffsetEnd))
146         Записывает в Result значение Fail
147         Выходит из ближайшего цикла или switch — break;
151       Объявляет — int64 ByteChunkToRead = bLastTile ? FMath::Min(ByteOffsetEnd - ByteOffsetStart, BufferSize - CurrentBufferPos) : (ByteOffsetEnd - ByteOffsetStart);
155       Если (!ChunkReader.ReadExrImageChunk(reinterpret_cast<char*>(Buffer) + CurrentBufferPos, ByteChunkToRead))
157         Записывает в Result значение Fail
158         Выходит из ближайшего цикла или switch — break;
160       Вызывает OutBufferRegionsToCopy.Add({ CurrentBufferPos, ByteChunkToRead })
166   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("FExrImgMediaReaderGpu_CloseFile %d"), CurrentMipLevel))
168   Если (!ChunkReader.CloseExrFile())
170     Возвращает Fail
173   Возвращает Result
175   Ветка препроцессора — #else
176     Возвращает Fail
```

<a id="sym-451586"></a>

## FExrImgMediaReader::ReadFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 180 · function

```
bool FExrImgMediaReader::ReadFrame(int32 FrameId,const TMap<int32,FMediaTileSelection> & InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame)
```

AST · строки 180–333

```
182 Объявляет — TSharedPtr<FImgMediaLoader, ESPMode::ThreadSafe> Loader = LoaderPtr.Pin();
183 Если (Loader.IsValid() == false)
185   Возвращает false
195 Если (!LayerName.IsEmpty() && !bLayerResolved.load(std::memory_order_acquire))
197   Объявляет — FScopeLock RegionScopeLock(&LayerResolveCriticalSection);
198   Если (!bLayerResolved.load(std::memory_order_relaxed))
200     Объявляет — const FString& FirstImage = Loader->GetImagePath(FrameId, 0);
201     Если (!ResolveLayer(FirstImage))
203       Вызывает UE_LOGFMT(LogImgMedia, Error, "Failed to resolve EXR layer '{0}'", LayerName)
204       Возвращает false
209 Объявляет — int32 BytesPerPixelPerChannel = sizeof(uint16);
210 Объявляет — int32 NumChannels = 4;
211 Объявляет — int32 BytesPerPixel = BytesPerPixelPerChannel * NumChannels;
212 Объявляет — FImgMediaFrameInfo FrameInfo;
215 Если (OutFrame->Data.IsValid() == false)
218   Объявляет — const FString& LargestImage = Loader->GetImagePath(FrameId, 0);
219   Если (!GetInfo(LargestImage, FrameInfo, OutFrame))
221     Возвращает false
224   Объявляет — const FIntPoint& Dim = FrameInfo.Dim;
226   Если (Dim.GetMin() <= 0)
228     Возвращает false
235   Записывает в FrameInfo.UncompressedSize значение GetMipBufferTotalSize(Dim, Loader->GetNumMipLevels() > 1)
236   Объявляет — SIZE_T BufferSize = FrameInfo.UncompressedSize;
237   Объявляет — void* Buffer = FMemory::Malloc(BufferSize, PLATFORM_CACHE_LINE_SIZE);
239   Объявляет — auto BufferDeleter = [BufferSize](void* ObjectToDelete) { #if USE_IMGMEDIA_DEALLOC_POOL if (FQueuedThreadPool* ImgMediaThreadPoolSlow = GetImgMediaThreadPoolSlow()) { // free buffers on the thread pool, because memory allocators may perform // expensive operations, such as filling the memory with debug values TFunction<void()> FreeBufferTask = [ObjectToDelete]() { FMemory::Free(ObjectToDelete); }; AsyncPool(*ImgMediaThreadPoolSlow, FreeBufferTask); } else { FMemory::Free(ObjectToDelete); } #else FMemory::Free(ObjectToDelete); #endif };
261   Записывает в OutFrame->Format значение EMediaTextureSampleFormat::FloatRGBA
262   Записывает в OutFrame->Data значение MakeShareable(Buffer, MoveTemp(BufferDeleter))
263   Вызывает OutFrame->MipTilesPresent.Reset()
264   Записывает в OutFrame->Stride значение FrameInfo.Dim.X * BytesPerPixel
266 Иначе
268   Записывает в FrameInfo значение OutFrame->GetInfo()
272 Объявляет — uint8* MipDataPtr = (uint8*)(OutFrame->Data.Get());
273 Объявляет — FIntPoint Dim = FrameInfo.Dim;
275 Объявляет — int32 NumMipLevels = Loader->GetNumMipLevels();
276 Цикл — for (int32 CurrentMipLevel = 0; CurrentMipLevel < NumMipLevels; ++CurrentMipLevel)
278   Если (InMipTiles.Contains(CurrentMipLevel))
280     Объявляет — const FMediaTileSelection& CurrentTileSelection = InMipTiles[CurrentMipLevel];
282     Объявляет — const int MipLevelDiv = 1 << CurrentMipLevel;
285     Объявляет — const bool ReadThisMip = !OutFrame->MipTilesPresent.ContainsTiles(CurrentMipLevel, CurrentTileSelection);
286     Если (ReadThisMip)
288       Объявляет — FString Image = Loader->GetImagePath(FrameId, CurrentMipLevel);
289       Объявляет — FString BaseImage;
291       Если (LayerName.IsEmpty())
293         Объявляет — FRgbaInputFile InputFile(Image, 2);
294         Если (InputFile.HasInputFile())
296           Вызывает InputFile.SetFrameBuffer(MipDataPtr, Dim)
297           Вызывает InputFile.ReadPixels(0, Dim.Y - 1)
298           Вызывает OutFrame->MipTilesPresent.Emplace(CurrentMipLevel, CurrentTileSelection)
299           Операция — OutFrame->NumTilesRead++
301         Иначе
303           Вызывает UE_LOGFMT(LogImgMedia, Error, "Could not load {0}", Image)
306       Иначе
308         Объявляет — FExrInputFile InputFile(Image, 2);
309         Если (InputFile.HasInputFile())
311           Вызывает InputFile.ReadPixels( MipDataPtr, Dim, ResolvedChannelR, ResolvedChannelG, ResolvedChannelB, ResolvedChannelA, 0, Dim.Y - 1)
316           Вызывает OutFrame->MipTilesPresent.Emplace(CurrentMipLevel, CurrentTileSelection)
317           Операция — OutFrame->NumTilesRead++
319         Иначе
321           Вызывает UE_LOGFMT(LogImgMedia, Error, "Could not load {0}", Image)
328   Обновляет MipDataPtr операцией += с Dim.X * Dim.Y * BytesPerPixel
329   Обновляет Dim операцией /= с 2
332 Возвращает true
```

<a id="sym-451587"></a>

## FExrImgMediaReader::ReadFrame::__anon917baa8c0102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 239 · function

```
FExrImgMediaReader::ReadFrame::__anon917baa8c0102(void* ObjectToDelete)
```

Лямбда AST · строки 239–258

```
239 Захват лямбды — [BufferSize]
240 Ветка препроцессора — #if USE_IMGMEDIA_DEALLOC_POOL
241   Если (FQueuedThreadPool* ImgMediaThreadPoolSlow = GetImgMediaThreadPoolSlow())
245     Объявляет — TFunction<void()> FreeBufferTask = [ObjectToDelete]() { FMemory::Free(ObjectToDelete); };
249     Вызывает AsyncPool(*ImgMediaThreadPoolSlow, FreeBufferTask)
251   Иначе
253     Вызывает FMemory::Free(ObjectToDelete)
255   Ветка препроцессора — #else
256     Вызывает FMemory::Free(ObjectToDelete)
```

<a id="sym-451588"></a>

## FExrImgMediaReader::ReadFrame::__anon917baa8c0102::__anon917baa8c0202

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 246 · function

```
FExrImgMediaReader::ReadFrame::__anon917baa8c0102::__anon917baa8c0202()
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [ObjectToDelete]
247 Вызывает FMemory::Free(ObjectToDelete)
```

<a id="sym-451589"></a>

## FExrImgMediaReader::CancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 335 · function

```
void FExrImgMediaReader::CancelFrame(int32 FrameNumber)
```

AST · строки 335–340

```
337 Вызывает UE_LOGF(LogImgMedia, Verbose, "Reader %p: Canceling Frame. %i", this, FrameNumber)
338 Объявляет — FScopeLock RegionScopeLock(&CanceledFramesCriticalSection);
339 Вызывает CanceledFrames.Add(FrameNumber)
```

<a id="sym-451590"></a>

## FExrImgMediaReader::UncancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 342 · function

```
void FExrImgMediaReader::UncancelFrame(int32 FrameNumber)
```

AST · строки 342–346

```
344 Объявляет — FScopeLock RegionScopeLock(&CanceledFramesCriticalSection);
345 Вызывает CanceledFrames.Remove(FrameNumber)
```

<a id="sym-451591"></a>

## FExrImgMediaReader::GetReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 349 · function

```
TSharedPtr<IImgMediaReader,ESPMode::ThreadSafe> FExrImgMediaReader::GetReader(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & InLoader,FString FirstImageInSequencePath,const FString & InLayerName)
```

AST · строки 349–386

```
351 Ветка препроцессора — #if defined(PLATFORM_WINDOWS) && PLATFORM_WINDOWS
352   Если (!FPaths::FileExists(FirstImageInSequencePath))
354     Возвращает nullptr
357   Объявляет — FImgMediaFrameInfo Info;
358   Если (!GetInfo(FirstImageInSequencePath, Info))
360     Возвращает MakeShareable(new FExrImgMediaReader(InLoader, InLayerName))
363   Объявляет — const bool bIsDevelopmentCustomFormat = Info.FormatName.Equals(TEXT("EXR CUSTOM"));
364   Если (bIsDevelopmentCustomFormat)
366     Вызывает UE_LOGF(LogImgMedia, Error, "Support for the (development-only) custom EXR format has been removed.")
367     Возвращает nullptr
370   Объявляет — const bool bIsOptimizedForGpu = Info.FormatName.Equals(TEXT("EXR GPU"));
373   Если (GDynamicRHI && GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::D3D12 && Info.CompressionName == "Uncompressed" && CVarEnableUncompressedExrGpuReader.GetValueOnAnyThread() && bIsOptimizedForGpu )
379     Объявляет — TSharedRef<FExrImgMediaReaderGpu, ESPMode::ThreadSafe> GpuReader = MakeShared<FExrImgMediaReaderGpu, ESPMode::ThreadSafe>(InLoader, InLayerName);
381     Возвращает GpuReader
385 Возвращает MakeShareable(new FExrImgMediaReader(InLoader, InLayerName))
```

<a id="sym-451592"></a>

## FExrImgMediaReader::ResolveLayer

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 388 · function

```
bool FExrImgMediaReader::ResolveLayer(const FString & ImagePath)
```

AST · строки 388–560

```
390 Если (bLayerResolved.load(std::memory_order_relaxed))
392   Возвращает true
395 Объявляет — FOpenExrHeaderReader HeaderReader(ImagePath);
396 Если (!HeaderReader.HasInputFile())
398   Возвращает false
402 Объявляет — TArray<FString> ChannelNames;
403 Вызывает HeaderReader.GetChannelNames(ChannelNames)
405 Если (ChannelNames.Num() == 0)
407   Возвращает false
414 Объявляет — TMap<FString, TArray<FString>> LayerMap;
415 Перебор — for (const FString& ChannelName : ChannelNames)
417   Объявляет — FString Prefix;
418   Объявляет — FString Suffix;
419   Если (ChannelName.Split(TEXT("."), &Prefix, &Suffix, ESearchCase::CaseSensitive, ESearchDir::FromEnd))
421     Вызывает LayerMap.FindOrAdd(Prefix).Add(Suffix)
423   Иначе
426     Вызывает LayerMap.FindOrAdd(FString()).Add(ChannelName)
431 Объявляет — FString MatchedLayer;
432 Объявляет — bool bFound = false;
434 Если (LayerName.IsEmpty())
437   Если (LayerMap.Contains(FString()))
439     Записывает в MatchedLayer значение FString()
440     Записывает в bFound значение true
443 Иначе
443   Если (LayerName.Contains(TEXT("*")) || LayerName.Contains(TEXT("?")))
446     Объявляет — TArray<FString> SortedKeys;
447     Вызывает LayerMap.GetKeys(SortedKeys)
448     Вызывает SortedKeys.Sort()
450     Объявляет — TArray<FString> AllMatches;
451     Перебор — for (const FString& Key : SortedKeys)
453       Если (!Key.IsEmpty() && Key.MatchesWildcard(LayerName))
455         Вызывает AllMatches.Add(Key)
459     Если (AllMatches.Num() > 1)
461       Вызывает UE_LOGFMT(LogImgMedia, Warning, "EXR layer wildcard '{0}' matched {1} layers in {2}; using first alphabetical match '{3}'", LayerName, AllMatches.Num(), ImagePath, AllMatches[0])
465     Если (AllMatches.Num() > 0)
467       Записывает в MatchedLayer значение AllMatches[0]
468       Записывает в bFound значение true
471   Иначе
474     Если (LayerMap.Contains(LayerName))
476       Записывает в MatchedLayer значение LayerName
477       Записывает в bFound значение true
481 Если (!bFound)
483   Вызывает UE_LOGFMT(LogImgMedia, Error, "EXR layer '{0}' not found in {1}. Available layers (set LayerName to the quoted value, or leave empty for the default):", LayerName, ImagePath)
484   Перебор — for (const TPair<FString, TArray<FString>>& Pair : LayerMap)
486     Вызывает UE_LOGFMT(LogImgMedia, Warning, "  '{0}' with channels: {1}{2}", Pair.Key, FString::Join(Pair.Value, TEXT(", ")), Pair.Key.IsEmpty() ? FString(TEXT(" (default)")) : FString())
492   Если (LayerMap.Contains(FString()))
494     Записывает в MatchedLayer значение FString()
495     Записывает в bFound значение true
497   Иначе
499     Возвращает false
504 Объявляет — const TArray<FString>& Suffixes = LayerMap[MatchedLayer];
507 Объявляет — auto MakeFullChannelName = [&MatchedLayer](const FString& Suffix) -> FString { if (MatchedLayer.IsEmpty()) { return Suffix; } return MatchedLayer + TEXT(".") + Suffix; };
517 Записывает в ResolvedChannelR значение FString()
518 Записывает в ResolvedChannelG значение FString()
519 Записывает в ResolvedChannelB значение FString()
520 Записывает в ResolvedChannelA значение FString()
523 Объявляет — bool bHasR = Suffixes.Contains(TEXT("R"));
524 Объявляет — bool bHasG = Suffixes.Contains(TEXT("G"));
525 Объявляет — bool bHasB = Suffixes.Contains(TEXT("B"));
526 Объявляет — bool bHasA = Suffixes.Contains(TEXT("A"));
528 Если (bHasR || bHasG || bHasB)
531   Если (bHasR)
531     Записывает в ResolvedChannelR значение MakeFullChannelName(TEXT("R"))
532   Если (bHasG)
532     Записывает в ResolvedChannelG значение MakeFullChannelName(TEXT("G"))
533   Если (bHasB)
533     Записывает в ResolvedChannelB значение MakeFullChannelName(TEXT("B"))
534   Если (bHasA)
534     Записывает в ResolvedChannelA значение MakeFullChannelName(TEXT("A"))
536 Иначе
536   Если (Suffixes.Num() == 1)
539     Объявляет — FString FullName = MakeFullChannelName(Suffixes[0]);
540     Записывает в ResolvedChannelR значение FullName
541     Записывает в ResolvedChannelG значение FullName
542     Записывает в ResolvedChannelB значение FullName
545   Иначе
548     Если (Suffixes.Num() > 0)
548       Записывает в ResolvedChannelR значение MakeFullChannelName(Suffixes[0])
549     Если (Suffixes.Num() > 1)
549       Записывает в ResolvedChannelG значение MakeFullChannelName(Suffixes[1])
550     Если (Suffixes.Num() > 2)
550       Записывает в ResolvedChannelB значение MakeFullChannelName(Suffixes[2])
551     Если (Suffixes.Num() > 3)
551       Записывает в ResolvedChannelA значение MakeFullChannelName(Suffixes[3])
554 Вызывает UE_LOGFMT(LogImgMedia, Log, "EXR layer resolved: '{0}' -> R='{1}', G='{2}', B='{3}', A='{4}'", LayerName.IsEmpty() ? FString(TEXT("(default)")) : LayerName, ResolvedChannelR, ResolvedChannelG, ResolvedChannelB, ResolvedChannelA)
558 Вызывает bLayerResolved.store(true, std::memory_order_release)
559 Возвращает true
```

<a id="sym-451593"></a>

## FExrImgMediaReader::ResolveLayer::__anon917baa8c0302

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 508 · function

```
FString FExrImgMediaReader::ResolveLayer::__anon917baa8c0302(const FString& Suffix)
```

Лямбда AST · строки 508–514

```
507 Захват лямбды — [&MatchedLayer]
509 Если (MatchedLayer.IsEmpty())
511   Возвращает Suffix
513 Возвращает MatchedLayer + TEXT(".") + Suffix
```

<a id="sym-451594"></a>

## FExrImgMediaReader::GetInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 565 · function

```
bool FExrImgMediaReader::GetInfo(const FString & FilePath,FImgMediaFrameInfo & OutInfo,const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> & OutFrame)
```

AST · строки 565–634

```
567 Объявляет — FOpenExrHeaderReader HeaderReader(FilePath);
568 Если (HeaderReader.HasInputFile() == false)
570   Возвращает false
573 Записывает в OutInfo.CompressionName значение HeaderReader.GetCompressionName()
574 Записывает в OutInfo.Dim значение HeaderReader.GetDataWindow()
575 Записывает в OutInfo.FrameRate значение HeaderReader.GetFrameRate(ImgMedia::DefaultFrameRate)
576 Записывает в OutInfo.Srgb значение false
577 Записывает в OutInfo.UncompressedSize значение HeaderReader.GetUncompressedSize()
578 Записывает в OutInfo.NumChannels значение HeaderReader.GetNumChannels()
579 Записывает в OutInfo.NumBytesPerPixel значение sizeof(uint16) * OutInfo.NumChannels
580 Записывает в OutInfo.NumMipLevels значение 1
582 Объявляет — int32 CustomFormat = 0;
583 Вызывает HeaderReader.GetIntAttribute(IImgMediaModule::CustomFormatAttributeName.Resolve().ToString(), CustomFormat)
584 Объявляет — bool bIsCustomFormat = CustomFormat > 0;
586 Если (bIsCustomFormat)
588   Записывает в OutInfo.FormatName значение TEXT("EXR CUSTOM")
590 Иначе
593   Если (HeaderReader.IsOptimizedForGpu())
595     Записывает в OutInfo.FormatName значение TEXT("EXR GPU")
597   Иначе
599     Записывает в OutInfo.FormatName значение TEXT("EXR")
602   Записывает в OutInfo.bHasTiles значение HeaderReader.GetTileSize(OutInfo.TileDimensions)
603   Записывает в OutInfo.TileBorder значение 0
606 Если (OutInfo.bHasTiles)
608   Записывает в OutInfo.NumTiles значение {FMath::CeilToInt(float(OutInfo.Dim.X) / (OutInfo.TileDimensions.X + OutInfo.TileBorder * 2)) , FMath::CeilToInt(float(OutInfo.Dim.Y) / (OutInfo.TileDimensions.Y + OutInfo.TileBorder * 2))}
611   Если (HeaderReader.ContainsMips())
613     Записывает в OutInfo.NumMipLevels значение HeaderReader.GetNumMipLevels()
615     Объявляет — SIZE_T SizeMip0 = OutInfo.UncompressedSize;
616     Цикл — for (int32 Level = 1; Level < OutInfo.NumMipLevels; Level++)
618       Обновляет OutInfo.UncompressedSize операцией += с HeaderReader.GetUncompressedMipSize(Level)
622 Иначе
624   Записывает в OutInfo.TileDimensions значение OutInfo.Dim
625   Записывает в OutInfo.NumTiles значение FIntPoint(1, 1)
628 Если (OutFrame.IsValid())
630   Вызывает OutFrame->SetInfo(OutInfo)
633 Возвращает (OutInfo.UncompressedSize > 0) && (OutInfo.Dim.GetMin() > 0)
```

<a id="sym-451595"></a>

## FExrImgMediaReader::GetMipBufferTotalSize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.cpp, строка 636 · function

```
SIZE_T FExrImgMediaReader::GetMipBufferTotalSize(FIntPoint Dim,bool bInHasMips)
```

AST · строки 636–649

```
638 Объявляет — SIZE_T Size = 0;
639 Если (bInHasMips)
641   Записывает в Size значение ((Dim.X * Dim.Y * 4) / 3) * sizeof(uint16) * 4
643 Иначе
645   Записывает в Size значение (Dim.X * Dim.Y ) * sizeof(uint16) * 4
648 Возвращает Size
```

<a id="sym-451596"></a>

## FExrImgMediaReader::FExrImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.h, строка 28 · prototype

```
FExrImgMediaReader::FExrImgMediaReader(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & InLoader,const FString & InLayerName=FString ())
```

[Разбор связанной реализации](symbols-0452.md#sym-451582)

Комментарий исходника

```
Constructor.
```

<a id="sym-451597"></a>

## FExrImgMediaReader::~FExrImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.h, строка 29 · prototype

```
FExrImgMediaReader::~FExrImgMediaReader()
```

[Разбор связанной реализации](symbols-0452.md#sym-451583)

<a id="sym-451598"></a>

## FExrImgMediaReader::GetFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.h, строка 34 · prototype

```
bool FExrImgMediaReader::GetFrameInfo(const FString & ImagePath,FImgMediaFrameInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0452.md#sym-451584)

<a id="sym-451599"></a>

## FExrImgMediaReader::ReadFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.h, строка 35 · prototype

```
bool FExrImgMediaReader::ReadFrame(int32 FrameId,const TMap<int32,FMediaTileSelection> & InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame)
```

[Разбор связанной реализации](symbols-0452.md#sym-451586)

<a id="sym-451600"></a>

## FExrImgMediaReader::CancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.h, строка 36 · prototype

```
void FExrImgMediaReader::CancelFrame(int32 FrameNumber)
```

[Разбор связанной реализации](symbols-0452.md#sym-451589)

<a id="sym-451601"></a>

## FExrImgMediaReader::UncancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.h, строка 37 · prototype

```
void FExrImgMediaReader::UncancelFrame(int32 FrameNumber)
```

[Разбор связанной реализации](symbols-0452.md#sym-451590)

<a id="sym-451602"></a>

## FExrImgMediaReader::GetReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.h, строка 41 · prototype

```
TSharedPtr<IImgMediaReader,ESPMode::ThreadSafe> FExrImgMediaReader::GetReader(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & InLoader,FString FirstImageInSequencePath,const FString & InLayerName=FString ())
```

[Разбор связанной реализации](symbols-0452.md#sym-451591)

Комментарий исходника

```
Gets reader type (GPU vs CPU) depending on size of EXR and its compression.
```

<a id="sym-451603"></a>

## FExrImgMediaReader::GetInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.h, строка 60 · prototype

```
bool FExrImgMediaReader::GetInfo(const FString & FilePath,FImgMediaFrameInfo & OutInfo,const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> & OutFrame=nullptr)
```

[Разбор связанной реализации](symbols-0452.md#sym-451594)

Комментарий исходника

```
Get the frame information from the given input file.

@param FilePath The location of the exr file.
@param OutInfo Will contain the frame information.
@param OutFrame Optional frame to update.
@return true on success, false otherwise.
```

<a id="sym-451604"></a>

## FExrImgMediaReader::ReadTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.h, строка 74 · prototype

```
EReadResult FExrImgMediaReader::ReadTiles(uint16 * Buffer,int64 BufferSize,const FString & ImagePath,const TArray<FIntRect> & TileRegions,FSampleConverterParameters & ConverterParams,const int32 CurrentMipLevel,TArray<UE::Math::TIntPoint<int64>> & OutBufferRegionsToCopy)
```

[Разбор связанной реализации](symbols-0452.md#sym-451585)

Комментарий исходника

```
Reads tiles from exr files in tile rows based on Tile region. If frame is pending for cancelation
stops reading tiles at the current tile row.

@param Buffer					A buffer to read into from hard drive.
@param BufferSize				The total size of the buffer. Used to limit reader to buffer region.
@param ImagePath					Path to the file to read.
@param FrameId					Frame id used to determine if frame has been canceled.
@param TileRegions				Rectangular tile regions that we read from the hard drive line by line.
@param ConverterParams			Full information about the current frame.
@param OutBufferRegionsToCopy	This buffer is used to issue copy commands on GPU Copy thread.
```

<a id="sym-451605"></a>

## FExrImgMediaReader::GetMipBufferTotalSize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.h, строка 89 · prototype

```
SIZE_T FExrImgMediaReader::GetMipBufferTotalSize(FIntPoint Dim,bool bInHasMips)
```

[Разбор связанной реализации](symbols-0452.md#sym-451595)

Комментарий исходника

```
Gets the total size needed for all mips.

@param Dim Dimensions of the largest mip.
@return Total size of all mip levels.
```

<a id="sym-451606"></a>

## FExrImgMediaReader::ResolveLayer

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReader.h, строка 98 · prototype

```
bool FExrImgMediaReader::ResolveLayer(const FString & ImagePath)
```

[Разбор связанной реализации](symbols-0452.md#sym-451592)

Комментарий исходника

```
Resolves the configured LayerName to concrete RGBA channel names.
Reads the channel list from the given file and populates ResolvedChannel[R/G/B/A].

@param ImagePath Path to an EXR file to read channel names from.
@return true if resolution succeeded.
```

<a id="sym-451607"></a>

## __anon641b2b980111::DrawScreenPass

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 53 · function

```
void __anon641b2b980111::DrawScreenPass(FRHICommandListImmediate & RHICmdList,const FIntPoint & OutputResolution,const FIntRect & Viewport,const FScreenPassPipelineState & PipelineState,TSetupFunction SetupFunction)
```

AST · строки 53–79

```
60 Вызывает RHICmdList.SetViewport(Viewport.Min.X, Viewport.Min.Y, 0.f, Viewport.Max.X, Viewport.Max.Y, 1.0f)
62 Вызывает SetScreenPassPipelineState(RHICmdList, PipelineState)
65 Вызывает SetupFunction(RHICmdList)
67 Объявляет — EDrawRectangleFlags DrawRectangleFlags = EDRF_UseTriangleOptimization;
69 Вызывает UE::Renderer::PostProcess::DrawPostProcessPass( RHICmdList, PipelineState.VertexShader, 0, 0, OutputResolution.X, OutputResolution.Y, Viewport.Min.X, Viewport.Min.Y, Viewport.Width(), Viewport.Height(), OutputResolution, OutputResolution, INDEX_NONE, false, DrawRectangleFlags)
```

<a id="sym-451608"></a>

## FExrImgMediaReaderGpu::FExrImgMediaReaderGpu

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 86 · function

```
FExrImgMediaReaderGpu::FExrImgMediaReaderGpu(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & InLoader,const FString & InLayerName)
```

AST · строки 86–92

```
87 Инициализирует — : FExrImgMediaReader(InLoader, InLayerName) , LastTickedFrameCounter((uint64)-1) , bIsShuttingDown(false) , bFallBackToCPU(false)
91 Пустое тело функции.
```

<a id="sym-451609"></a>

## FExrImgMediaReaderGpu::~FExrImgMediaReaderGpu

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 95 · function

```
FExrImgMediaReaderGpu::~FExrImgMediaReaderGpu()
```

AST · строки 95–115

```
97 Объявляет — FScopeLock ScopeLock(&MemoryPoolCriticalSection);
100 Вызывает ENQUEUE_RENDER_COMMAND(DeletePooledBuffers)([InMemoryPool = MemoryPool](FRHICommandListImmediate& RHICmdList) { SCOPED_DRAW_EVENT(RHICmdList, FExrImgMediaReaderGpu_ReleaseMemoryPool); TArray<uint32> KeysForIteration; InMemoryPool.GetKeys(KeysForIteration); for (uint32 Key : KeysForIteration) { TArray<FStructuredBufferPoolItem*> AllValues; InMemoryPool.MultiFind(Key, AllValues); for (FStructuredBufferPoolItem* MemoryPoolItem : AllValues) { delete MemoryPoolItem; } } })
```

<a id="sym-451610"></a>

## FExrImgMediaReaderGpu::~FExrImgMediaReaderGpu::__anon641b2b980202

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 101 · function

```
FExrImgMediaReaderGpu::~FExrImgMediaReaderGpu::__anon641b2b980202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 101–114

```
100 Захват лямбды — [InMemoryPool = MemoryPool]
102 Вызывает SCOPED_DRAW_EVENT(RHICmdList, FExrImgMediaReaderGpu_ReleaseMemoryPool)
103 Объявляет — TArray<uint32> KeysForIteration;
104 Вызывает InMemoryPool.GetKeys(KeysForIteration)
105 Перебор — for (uint32 Key : KeysForIteration)
107   Объявляет — TArray<FStructuredBufferPoolItem*> AllValues;
108   Вызывает InMemoryPool.MultiFind(Key, AllValues)
109   Перебор — for (FStructuredBufferPoolItem* MemoryPoolItem : AllValues)
111     Операция — delete MemoryPoolItem
```

<a id="sym-451611"></a>

## FExrImgMediaReaderGpu::GetFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 117 · function

```
bool FExrImgMediaReaderGpu::GetFrameInfo(const FString & ImagePath,FImgMediaFrameInfo & OutInfo)
```

Возвращает результат GetInfo с аргументами ImagePath, OutInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–121

```
120 Возвращает GetInfo(ImagePath, OutInfo)
```

<a id="sym-451612"></a>

## FExrImgMediaReaderGpu::ReadMip

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 123 · function

```
FExrImgMediaReader::EReadResult FExrImgMediaReaderGpu::ReadMip(const int32 CurrentMipLevel,const FMediaTileSelection & CurrentTileSelection,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame,FSampleConverterParameters & ConverterParams,TSharedPtr<FExrMediaTextureSampleConverter,ESPMode::ThreadSafe> SampleConverter,const FString & ImagePath)
```

AST · строки 123–224

```
132 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("ExrReaderGpu.ReadMip %d"), CurrentMipLevel))
135 Объявляет — const int MipLevelDiv = 1 << CurrentMipLevel;
136 Объявляет — const FIntPoint CurrentMipDim = (ConverterParams.FullResolution / MipLevelDiv).ComponentMax(FIntPoint(1,1));
137 Объявляет — const FImgMediaFrameInfo& FrameInfo = ConverterParams.FrameInfo;
138 Объявляет — const FIntPoint CurrentNumTiles = FIntPoint( FMath::Max(1, FMath::CeilToInt(static_cast<float>(FrameInfo.NumTiles.X) / MipLevelDiv)), FMath::Max(1, FMath::CeilToInt(static_cast<float>(FrameInfo.NumTiles.Y) / MipLevelDiv)));
142 Объявляет — const SIZE_T BufferSize = GetBufferSize(CurrentMipDim, FrameInfo.NumChannels, FrameInfo.bHasTiles, CurrentNumTiles);
144 Объявляет — FStructuredBufferPoolItemSharedPtr BufferData = SampleConverter->GetOrCreateMipLevelBuffer( CurrentMipLevel, [this, BufferSize]() -> FStructuredBufferPoolItemSharedPtr { return AllocateGpuBufferFromPool(BufferSize); } );
152 Объявляет — uint16* MipDataPtr = static_cast<uint16*>(BufferData->UploadBufferMapped);
154 Объявляет — EReadResult ReadResult = Fail;
156 Если (FPaths::FileExists(ImagePath))
158   Объявляет — TArray<UE::Math::TIntPoint<int64>> BufferRegionsToCopy;
160   Если (FrameInfo.bHasTiles)
162     Объявляет — TArray<FIntRect> TileRegionsToRead;
164     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("ExrReaderGpu.CalculateRegions %d"), CurrentMipLevel))
166     Если (!OutFrame->MipTilesPresent.GetVisibleRegions(CurrentMipLevel, CurrentTileSelection, TileRegionsToRead))
168       Записывает в TileRegionsToRead значение CurrentTileSelection.GetVisibleRegions()
172     Если (TileRegionsToRead.IsEmpty() && CurrentTileSelection.IsAnyVisible())
175       Записывает в ReadResult значение Skipped
177     Иначе
179       Записывает в ReadResult значение ReadTiles(MipDataPtr, BufferSize, ImagePath, TileRegionsToRead, ConverterParams, CurrentMipLevel, BufferRegionsToCopy)
181       Перебор — for (const FIntRect& Region : TileRegionsToRead)
183         Обновляет OutFrame->NumTilesRead операцией += с Region.Area()
187   Иначе
189     Записывает в ReadResult значение ReadInChunks(MipDataPtr, ImagePath, ConverterParams.FrameId, CurrentMipDim, BufferSize)
190     Операция — OutFrame->NumTilesRead++
193   Если (ReadResult == Success && bExrReaderUseUploadHeap)
195     Вызывает ENQUEUE_RENDER_COMMAND(CopyFromUploadBuffer)([SampleConverter, BufferData, BufferRegionsToCopy, FrameId = ConverterParams.FrameId](FRHICommandListImmediate& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT_F(RHICmdList, ExrImgMediaReaderGpu_CopyUploadBuffer, "ExrReaderGpu.StartCopy", "ExrReaderGpu.StartCopy %d", FrameId); RHICmdList.Transition(FRHITransitionInfo(BufferData->ShaderAccessBufferRef, ERHIAccess::SRVMask, ERHIAccess::CopyDest)); if (BufferRegionsToCopy.IsEmpty()) { RHICmdList.CopyBufferRegion(BufferData->ShaderAccessBufferRef, 0, BufferData->UploadBufferRef, 0, BufferData->ShaderAccessBufferRef->GetSize()); } else { for (UE::Math::TIntPoint<int64> Region : BufferRegionsToCopy) { RHICmdList.CopyBufferRegion(BufferData->ShaderAccessBufferRef, Region.X, BufferData->UploadBufferRef, Region.X, Region.Y); } } RHICmdList.Transition(FRHITransitionInfo(BufferData->ShaderAccessBufferRef, ERHIAccess::CopyDest, ERHIAccess::SRVMask)); })
217 Иначе
219   Вызывает UE_LOGF(LogImgMedia, Error, "Could not load %ls", *ImagePath)
220   Возвращает Fail
223 Возвращает ReadResult
```

<a id="sym-451613"></a>

## FExrImgMediaReaderGpu::ReadMip::__anon641b2b980302

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 147 · function

```
FStructuredBufferPoolItemSharedPtr FExrImgMediaReaderGpu::ReadMip::__anon641b2b980302()
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [this, BufferSize]
148 Возвращает AllocateGpuBufferFromPool(BufferSize)
```

<a id="sym-451614"></a>

## FExrImgMediaReaderGpu::ReadMip::__anon641b2b980402

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 196 · function

```
FExrImgMediaReaderGpu::ReadMip::__anon641b2b980402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 196–214

```
195 Захват лямбды — [SampleConverter, BufferData, BufferRegionsToCopy, FrameId = ConverterParams.FrameId]
197 Вызывает RHI_BREADCRUMB_EVENT_STAT_F(RHICmdList, ExrImgMediaReaderGpu_CopyUploadBuffer, "ExrReaderGpu.StartCopy", "ExrReaderGpu.StartCopy %d", FrameId)
199 Вызывает RHICmdList.Transition(FRHITransitionInfo(BufferData->ShaderAccessBufferRef, ERHIAccess::SRVMask, ERHIAccess::CopyDest))
201 Если (BufferRegionsToCopy.IsEmpty())
203   Вызывает RHICmdList.CopyBufferRegion(BufferData->ShaderAccessBufferRef, 0, BufferData->UploadBufferRef, 0, BufferData->ShaderAccessBufferRef->GetSize())
205 Иначе
207   Перебор — for (UE::Math::TIntPoint<int64> Region : BufferRegionsToCopy)
209     Вызывает RHICmdList.CopyBufferRegion(BufferData->ShaderAccessBufferRef, Region.X, BufferData->UploadBufferRef, Region.X, Region.Y)
213 Вызывает RHICmdList.Transition(FRHITransitionInfo(BufferData->ShaderAccessBufferRef, ERHIAccess::CopyDest, ERHIAccess::SRVMask))
```

<a id="sym-451615"></a>

## FExrImgMediaReaderGpu::ReadFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 229 · function

```
bool FExrImgMediaReaderGpu::ReadFrame(int32 FrameId,const TMap<int32,FMediaTileSelection> & InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame)
```

AST · строки 229–401

```
232 Если (bFallBackToCPU.load(std::memory_order_acquire))
234   Возвращает FExrImgMediaReader::ReadFrame(FrameId, InMipTiles, OutFrame)
237 Объявляет — TSharedPtr<FImgMediaLoader, ESPMode::ThreadSafe> Loader = LoaderPtr.Pin();
238 Если (Loader.IsValid() == false)
240   Возвращает false
249 Если (!LayerName.IsEmpty())
251   Вызывает UE_LOGFMT(LogImgMedia, Warning, "GPU reader does not support EXR layer selection (layer '{0}'). Falling back to CPU reader.", LayerName)
254   Вызывает bFallBackToCPU.store(true, std::memory_order_release)
256   Возвращает FExrImgMediaReader::ReadFrame(FrameId, InMipTiles, OutFrame)
259 Объявляет — const FString& LargestImagePath = Loader->GetImagePath(FrameId, 0);
260 Объявляет — FImgMediaFrameInfo FrameInfo;
261 Если (!GetInfo(LargestImagePath, FrameInfo, OutFrame))
263   Возвращает false
266 Объявляет — TSharedPtr<FExrMediaTextureSampleConverter, ESPMode::ThreadSafe> SampleConverterPtr = OutFrame->GetOrCreateSampleConverter<FExrMediaTextureSampleConverter>();
269 Объявляет — FSampleConverterParameters ConverterParams = SampleConverterPtr->GetParams();
270 Записывает в ConverterParams.FullResolution значение FrameInfo.Dim
271 Записывает в ConverterParams.FrameId значение FrameId
272 Если (ConverterParams.FullResolution.GetMin() <= 0)
274   Возвращает false
277 Записывает в ConverterParams.FrameInfo значение FrameInfo
278 Записывает в ConverterParams.PixelSize значение sizeof(uint16) * ConverterParams.FrameInfo.NumChannels
279 Записывает в ConverterParams.TileDimWithBorders значение FrameInfo.TileDimensions + FrameInfo.TileBorder * 2
280 Записывает в ConverterParams.NumMipLevels значение Loader->GetNumMipLevels()
281 Записывает в ConverterParams.bMipsInSeparateFiles значение Loader->MipsInSeparateFiles()
282 Записывает в ConverterParams.SourceColorSettings значение Loader->GetSourceColorSettings()
286 Объявляет — TMap<int32, FMediaTileSelection> InMipTilesCopy = InMipTiles;
287 Объявляет — const int32 MipToUpscale = FMath::Clamp(Loader->GetMinimumLevelToUpscale(), -1, ConverterParams.NumMipLevels - 1);
289 Если (ConverterParams.NumMipLevels > 1 && MipToUpscale >= 0)
291   Записывает в ConverterParams.UpscaleMip значение MipToUpscale
293   Объявляет — FMediaTileSelection FullSelection = FMediaTileSelection::CreateForTargetMipLevel(ConverterParams.FullResolution, FrameInfo.TileDimensions, MipToUpscale, true);
294   Если (InMipTilesCopy.Contains(MipToUpscale))
296     Записывает в InMipTilesCopy[MipToUpscale] значение FullSelection
298   Иначе
300     Вызывает InMipTilesCopy.Add(MipToUpscale, FullSelection)
305 Перебор — for (const TPair<int32, FMediaTileSelection>& TilesPerMip : InMipTilesCopy)
307   Объявляет — const int32 CurrentMipLevel = TilesPerMip.Key;
308   Объявляет — const FMediaTileSelection& CurrentTileSelection = TilesPerMip.Value;
310   Если (!CurrentTileSelection.IsAnyVisible())
312     Переходит к следующей итерации — continue;
316   Объявляет — FString ImagePath = Loader->GetImagePath(ConverterParams.FrameId, ConverterParams.bMipsInSeparateFiles ? CurrentMipLevel : 0);
318   Объявляет — EReadResult ReadResult = ReadMip(CurrentMipLevel, CurrentTileSelection, OutFrame, ConverterParams, SampleConverterPtr, ImagePath);
319   Выбор ветви — switch (ReadResult)
321     Ветка FExrImgMediaReader::Success
322       Вызывает OutFrame->MipTilesPresent.Include(CurrentMipLevel, CurrentTileSelection)
323       Выходит из ближайшего цикла или switch — break;
324     Ветка FExrImgMediaReader::Fail
327       Объявляет — FImgMediaFrameInfo Info;
328       Если (GetInfo(ImagePath, Info))
330         Если (Info.CompressionName != "Uncompressed")
332           Вызывает UE_LOGF(LogImgMedia, Error, "GPU Reader cannot read compressed file %ls.", *ImagePath)
333           Вызывает UE_LOGF(LogImgMedia, Error, "Compressed and uncompressed files should not be mixed in a single sequence.")
338       Вызывает bFallBackToCPU.store(true, std::memory_order_release)
340       Возвращает FExrImgMediaReader::ReadFrame(ConverterParams.FrameId, InMipTiles, OutFrame)
342       Выходит из ближайшего цикла или switch — break;
343     Ветка FExrImgMediaReader::Cancelled
345       Возвращает false
346     Ветка FExrImgMediaReader::Skipped
348       Выходит из ближайшего цикла или switch — break;
350     Ветка default
351       Вызывает checkNoEntry()
352       Выходит из ближайшего цикла или switch — break;
353   Операция — ;
357 Объявляет — FScopeLock Lock(&OutFrame->MipTilesPresent.CriticalSection);
358 Перебор — for (const TPair<int32, FMediaTileSelection>& TilesPerMip : OutFrame->MipTilesPresent.GetDataUnsafe())
360   Объявляет — const FMediaTileSelection& CurrentTileSelection = TilesPerMip.Value;
361   Объявляет — const int32 CurrentMipLevel = TilesPerMip.Key;
364   Если (!SampleConverterPtr->HasMipLevelBuffer(CurrentMipLevel))
366     Переходит к следующей итерации — continue;
369   Объявляет — const int32 MipLevelDiv = 1 << CurrentMipLevel;
370   Объявляет — const FIntPoint CurrentMipDim = (ConverterParams.FullResolution / MipLevelDiv).ComponentMax(FIntPoint(1,1));
372   Объявляет — TArray<FIntRect>& Viewports = ConverterParams.Viewports.Add(CurrentMipLevel);
373   Перебор — for (const FIntRect& TileRegion : CurrentTileSelection.GetVisibleRegions())
375     Объявляет — FIntRect Viewport;
376     Если (ConverterParams.FrameInfo.bHasTiles)
378       Записывает в Viewport.Min значение FIntPoint(ConverterParams.TileDimWithBorders.X * TileRegion.Min.X, ConverterParams.TileDimWithBorders.Y * TileRegion.Min.Y)
379       Записывает в Viewport.Max значение FIntPoint(ConverterParams.TileDimWithBorders.X * TileRegion.Max.X, ConverterParams.TileDimWithBorders.Y * TileRegion.Max.Y)
380       Вызывает Viewport.Clip(FIntRect(FIntPoint::ZeroValue, CurrentMipDim))
382     Иначе
384       Записывает в Viewport.Min значение FIntPoint(0, 0)
385       Записывает в Viewport.Max значение CurrentMipDim
387     Вызывает Viewports.Add(Viewport)
392 Записывает в OutFrame->Format значение ConverterParams.FrameInfo.NumChannels <= 3 ? EMediaTextureSampleFormat::FloatRGB : EMediaTextureSampleFormat::FloatRGBA
393 Записывает в OutFrame->Stride значение ConverterParams.FullResolution.X * ConverterParams.PixelSize
395 Вызывает SampleConverterPtr->SetParams(ConverterParams)
397 Вызывает CreateSampleConverterCallback(SampleConverterPtr)
399 Вызывает UE_LOGF(LogImgMedia, Verbose, "Reader %p: Read Pixels Complete. %i", this, FrameId)
400 Возвращает true
```

<a id="sym-451616"></a>

## FExrImgMediaReaderGpu::PreAllocateMemoryPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 403 · function

```
void FExrImgMediaReaderGpu::PreAllocateMemoryPool(int32 NumFrames,const FImgMediaFrameInfo & FrameInfo)
```

AST · строки 403–411

```
405 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("ExrReaderGpu.PreAllocateMemoryPool")
406 Объявляет — SIZE_T AllocSize = GetBufferSize(FrameInfo.Dim, FrameInfo.NumChannels, FrameInfo.bHasTiles, FrameInfo.NumTiles);
407 Цикл — for (int32 FrameCacheNum = 0; FrameCacheNum < NumFrames; FrameCacheNum++)
409   Вызывает AllocateGpuBufferFromPool(AllocSize)
```

<a id="sym-451617"></a>

## FExrImgMediaReaderGpu::ReadInChunks

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 416 · function

```
FExrImgMediaReaderGpu::EReadResult FExrImgMediaReaderGpu::ReadInChunks(uint16 * Buffer,const FString & ImagePath,int32 FrameId,const FIntPoint & Dim,int32 BufferSize)
```

AST · строки 416–469

```
418 Объявляет — EReadResult bResult = Success;
421 Объявляет — const int32 ChunkSize = 0xF42400;
422 Объявляет — const int32 Remainder = BufferSize % ChunkSize;
423 Объявляет — const int32 NumChunks = (BufferSize - Remainder) / ChunkSize;
424 Объявляет — int32 CurrentBufferPos = 0;
425 Объявляет — FExrReader ChunkReader;
428 Объявляет — const int32 NumLevels = 1;
429 Объявляет — TArray<int32> NumTOffsetsPerLevel;
430 Вызывает NumTOffsetsPerLevel.Add(Dim.Y)
431 Если (!ChunkReader.OpenExrAndPrepareForPixelReading(ImagePath, NumTOffsetsPerLevel))
433   Возвращает Fail
436 Цикл — for (int32 Row = 0; Row <= NumChunks; Row++)
438   Объявляет — int32 Step = Row == NumChunks ? Remainder : ChunkSize;
439   Если (Step == 0)
441     Выходит из ближайшего цикла или switch — break;
446   Объявляет — FScopeLock RegionScopeLock(&CanceledFramesCriticalSection);
447   Если (CanceledFrames.Remove(FrameId) > 0)
449     Вызывает UE_LOGF(LogImgMedia, Verbose, "Reader %p: Canceling Frame %i At chunk # %i", this, FrameId, Row)
450     Записывает в bResult значение Cancelled
451     Выходит из ближайшего цикла или switch — break;
455   Если (!ChunkReader.ReadExrImageChunk(reinterpret_cast<char*>(Buffer) + CurrentBufferPos, Step))
457     Записывает в bResult значение Fail
458     Выходит из ближайшего цикла или switch — break;
460   Обновляет CurrentBufferPos операцией += с Step
463 Если (!ChunkReader.CloseExrFile())
465   Возвращает Fail
468 Возвращает bResult
```

<a id="sym-451618"></a>

## FExrImgMediaReaderGpu::GetBufferSize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 471 · function

```
SIZE_T FExrImgMediaReaderGpu::GetBufferSize(const FIntPoint & Dim,int32 NumChannels,bool bHasTiles,const FIntPoint & TileNum)
```

AST · строки 471–498

```
473 Если (!bHasTiles)
481   Объявляет — const uint16 Padding = FExrReader::PLANAR_RGB_SCANLINE_PADDING;
482   Объявляет — SIZE_T BufferSize = Dim.X * Dim.Y * sizeof(uint16) * NumChannels + Dim.Y * Padding;
483   Возвращает BufferSize
485 Иначе
493   Объявляет — const uint16 Padding = FExrReader::TILE_PADDING;
494   Объявляет — SIZE_T BufferSize = Dim.X * Dim.Y * sizeof(uint16) * NumChannels + (TileNum.X * TileNum.Y) * Padding;
495   Возвращает BufferSize
```

<a id="sym-451619"></a>

## FExrImgMediaReaderGpu::CreateSampleConverterCallback

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 500 · function

```
void FExrImgMediaReaderGpu::CreateSampleConverterCallback(TSharedPtr<FExrMediaTextureSampleConverter,ESPMode::ThreadSafe> SampleConverter)
```

AST · строки 500–676

```
502 Объявляет — auto RenderThreadSwizzler = [] (FRHICommandListImmediate& RHICmdList, FTextureRHIRef RenderTargetTextureRHI, TMap<int32, FStructuredBufferPoolItemSharedPtr>& MipBuffers, const FSampleConverterParameters ConverterParams)->bool { RHI_BREADCRUMB_EVENT_STAT_F(RHICmdList, ExrImgMediaReaderGpu, "ExrReaderGpu.Convert", "ExrReaderGpu.Convert %d", ConverterParams.FrameId); auto RenderMip = [] ( FRHICommandListImmediate& RHICmdList , FTextureRHIRef RenderTargetTextureRHI , const FSampleConverterParameters & ConverterParams , int32 SampleMipLevel , int32 TextureMipLevel , FStructuredBufferPoolItemSharedPtr BufferData , const FIntPoint& SampleSize , const FIntPoint& TextureSize , const TArray<FIntRect>& MipViewports) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, ExrImgMediaReaderGpu_MipRender, "ExrImgGpu.MipRender"); FRHIRenderPassInfo RPInfo(RenderTargetTextureRHI, ERenderTargetActions::DontLoad_Store, nullptr, TextureMipLevel); RHICmdList.BeginRenderPass(RPInfo, TEXT("ExrTextureSwizzle")); FExrSwizzlePS::FPermutationDomain PermutationVector; PermutationVector.Set<FExrSwizzlePS::FRgbaSwizzle>(ConverterParams.FrameInfo.NumChannels - 1); PermutationVector.Set<FExrSwizzlePS::FRenderTiles>(ConverterParams.FrameInfo.bHasTiles); PermutationVector.Set<FExrSwizzlePS::FPartialTiles>(false); FExrSwizzlePS::FParameters Parameters = FExrSwizzlePS::FParameters(); Parameters.TextureSize = SampleSize; Parameters.TileSize = ConverterParams.TileDimWithBorders; Parameters.NumChannels = ConverterParams.FrameInfo.NumChannels; if (ConverterParams.FrameInfo.bHasTiles) { Parameters.NumTiles = FIntPoint(FMath::CeilToInt(float(SampleSize.X) / ConverterParams.TileDimWithBorders.X), FMath::CeilToInt(float(SampleSize.Y) / ConverterParams.TileDimWithBorders.Y)); } if (ConverterParams.SourceColorSettings.IsValid()) { Parameters.bApplyColorTransform = 1u; const UE::Color::EEncoding EncodingOverride = ConverterParams.SourceColorSettings->GetEncodingOverride(); Parameters.EOTF = static_cast<uint32>(EncodingOverride); const UE::Color::FColorSpace& DestinationCS = UE::Color::FColorSpace::GetWorking(); const UE::Color::FColorSpace& SourceCS = ConverterParams.SourceColorSettings->GetColorSpaceOverride(DestinationCS); if (SourceCS.Equals(DestinationCS)) { Parameters.ColorSpaceMatrix = FMatrix44f::Identity; } else { const UE::Color::EChromaticAdaptationMethod Method = ConverterParams.SourceColorSettings->GetChromaticAdaptationMethod(); Parameters.ColorSpaceMatrix = UE::Color::Transpose<float>(UE::Color::FColorSpaceTransform(SourceCS, DestinationCS, Method)); } const UE::Color::EReferenceWhite ReferenceWhite = ConverterParams.SourceColorSettings->GetReferenceWhiteOverride(); const float NormalizationFactor = UE::Color::GetReferenceWhiteLinearScale(EncodingOverride, ReferenceWhite); if (!FMath::IsNearlyEqual(NormalizationFactor, 1.0f)) { Parameters.ColorSpaceMatrix = Parameters.ColorSpaceMatrix.ApplyScale(NormalizationFactor); } } else { Parameters.bApplyColorTransform = 0u; Parameters.EOTF = 0u; Parameters.ColorSpaceMatrix = FMatrix44f::Identity; } if (ConverterParams.FrameInfo.bHasTiles && (ConverterParams.TileInfoPerMipLevel.Num() > SampleMipLevel && ConverterParams.TileInfoPerMipLevel[SampleMipLevel].Num() > 0)) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("ExrReaderGpu.TileDesc"); // This buffer is allocated on already allocated block, therefore the risk of fragmentation is mitigated. const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured<FExrReader::FTileDesc>(TEXT("FExrImgMediaReaderGpu_TileDesc"), ConverterParams.TileInfoPerMipLevel[SampleMipLevel].Num()) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .SetInitActionInitializer() .DetermineInitialState(); TRHIBufferInitializer<FExrReader::FTileDesc> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc); Initializer.WriteArray(MakeConstArrayView(ConverterParams.TileInfoPerMipLevel[SampleMipLevel])); FBufferRHIRef BufferRef = Initializer.Finalize(); Parameters.TileDescBuffer = RHICmdList.CreateShaderResourceView(BufferRef, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(BufferRef)); PermutationVector.Set<FExrSwizzlePS::FPartialTiles>(true); } Parameters.UnswizzledBuffer = BufferData->ShaderResourceView; FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); TShaderMapRef<FExrSwizzleVS> SwizzleShaderVS(ShaderMap); TShaderMapRef<FExrSwizzlePS> SwizzleShaderPS(ShaderMap, PermutationVector); FScreenPassPipelineState PipelineState(SwizzleShaderVS, SwizzleShaderPS, TStaticBlendState<>::GetRHI(), TStaticDepthStencilState<false, CF_Always>::GetRHI()); // If there are tiles determines if we should deliver tiles one by one or in a bulk. for (const FIntRect& Viewport : MipViewports) { DrawScreenPass(RHICmdList, TextureSize, Viewport, PipelineState, [&](FRHICommandListImmediate& RHICmdList) { SetShaderParameters(RHICmdList, SwizzleShaderPS, SwizzleShaderPS.GetPixelShader(), Parameters); }); } // Resolve render target. RHICmdList.EndRenderPass(); }; // Using the same transition pattern as ConvertTextureToOutput. RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV)); int32 MipToUpscale = ConverterParams.UpscaleMip; // Upscale to all mips below the mip to upscale. for (int32 MipLevel = 0; MipLevel <= MipToUpscale; MipLevel++) { int MipLevelDiv = 1 << MipLevel; const FIntPoint Dim = (ConverterParams.FullResolution / MipLevelDiv).ComponentMax(FIntPoint(1,1)); { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, ExrImgMediaReaderGpu_MipUpscale, "ExrImgGpu.MipRender.MipUpscale"); // Sanity check. if (!MipBuffers.Contains(MipToUpscale)) { UE_LOGF(LogImgMedia, Warning, "Requested mip could not be found %d", MipToUpscale); } FStructuredBufferPoolItemSharedPtr BufferDataToUpscale = MipBuffers[MipToUpscale]; TArray<FIntRect> FakeViewport; FakeViewport.Add(FIntRect(FIntPoint(0, 0), Dim)); RenderMip(RHICmdList, RenderTargetTextureRHI, ConverterParams, MipToUpscale, MipLevel, BufferDataToUpscale, (ConverterParams.FullResolution / (1 << MipToUpscale)).ComponentMax(FIntPoint(1,1)), Dim, FakeViewport); } } for (const TPair<int32, TArray<FIntRect>>& MipLevelViewports : ConverterParams.Viewports) { int32 MipLevel = MipLevelViewports.Key; // Sanity check. if (!MipBuffers.Contains(MipLevel)) { continue; } FStructuredBufferPoolItemSharedPtr BufferData = MipBuffers[MipLevel]; int MipLevelDiv = 1 << MipLevel; const FIntPoint Dim = (ConverterParams.FullResolution / MipLevelDiv).ComponentMax(FIntPoint(1,1)); if (BufferData.IsValid()) { if (!BufferData->UploadBufferRef.IsValid() || (bExrReaderUseUploadHeap && !BufferData->ShaderAccessBufferRef->IsValid())) { continue; } // Skip the mip to upscale because it is read and rendered already. if (MipLevelViewports.Key == MipToUpscale) { continue; } RenderMip(RHICmdList, RenderTargetTextureRHI, ConverterParams, MipLevel, MipLevel, BufferData, Dim, Dim, MipLevelViewports.Value); } } RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask)); //Doesn't need further conversion so returning false. return false; };
675 Вызывает SampleConverter->AddCallback(FExrConvertBufferCallback::CreateLambda(RenderThreadSwizzler))
```

<a id="sym-451620"></a>

## FExrImgMediaReaderGpu::CreateSampleConverterCallback::__anon641b2b980502

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 503 · function

```
bool FExrImgMediaReaderGpu::CreateSampleConverterCallback::__anon641b2b980502(FRHICommandListImmediate& RHICmdList, FTextureRHIRef RenderTargetTextureRHI, TMap<int32, FStructuredBufferPoolItemSharedPtr>& MipBuffers, const FSampleConverterParameters ConverterParams)
```

Лямбда AST · строки 503–672

```
502 Захват лямбды — []
504 Вызывает RHI_BREADCRUMB_EVENT_STAT_F(RHICmdList, ExrImgMediaReaderGpu, "ExrReaderGpu.Convert", "ExrReaderGpu.Convert %d", ConverterParams.FrameId)
506 Объявляет — auto RenderMip = [] ( FRHICommandListImmediate& RHICmdList , FTextureRHIRef RenderTargetTextureRHI , const FSampleConverterParameters & ConverterParams , int32 SampleMipLevel , int32 TextureMipLevel , FStructuredBufferPoolItemSharedPtr BufferData , const FIntPoint& SampleSize , const FIntPoint& TextureSize , const TArray<FIntRect>& MipViewports) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, ExrImgMediaReaderGpu_MipRender, "ExrImgGpu.MipRender"); FRHIRenderPassInfo RPInfo(RenderTargetTextureRHI, ERenderTargetActions::DontLoad_Store, nullptr, TextureMipLevel); RHICmdList.BeginRenderPass(RPInfo, TEXT("ExrTextureSwizzle")); FExrSwizzlePS::FPermutationDomain PermutationVector; PermutationVector.Set<FExrSwizzlePS::FRgbaSwizzle>(ConverterParams.FrameInfo.NumChannels - 1); PermutationVector.Set<FExrSwizzlePS::FRenderTiles>(ConverterParams.FrameInfo.bHasTiles); PermutationVector.Set<FExrSwizzlePS::FPartialTiles>(false); FExrSwizzlePS::FParameters Parameters = FExrSwizzlePS::FParameters(); Parameters.TextureSize = SampleSize; Parameters.TileSize = ConverterParams.TileDimWithBorders; Parameters.NumChannels = ConverterParams.FrameInfo.NumChannels; if (ConverterParams.FrameInfo.bHasTiles) { Parameters.NumTiles = FIntPoint(FMath::CeilToInt(float(SampleSize.X) / ConverterParams.TileDimWithBorders.X), FMath::CeilToInt(float(SampleSize.Y) / ConverterParams.TileDimWithBorders.Y)); } if (ConverterParams.SourceColorSettings.IsValid()) { Parameters.bApplyColorTransform = 1u; const UE::Color::EEncoding EncodingOverride = ConverterParams.SourceColorSettings->GetEncodingOverride(); Parameters.EOTF = static_cast<uint32>(EncodingOverride); const UE::Color::FColorSpace& DestinationCS = UE::Color::FColorSpace::GetWorking(); const UE::Color::FColorSpace& SourceCS = ConverterParams.SourceColorSettings->GetColorSpaceOverride(DestinationCS); if (SourceCS.Equals(DestinationCS)) { Parameters.ColorSpaceMatrix = FMatrix44f::Identity; } else { const UE::Color::EChromaticAdaptationMethod Method = ConverterParams.SourceColorSettings->GetChromaticAdaptationMethod(); Parameters.ColorSpaceMatrix = UE::Color::Transpose<float>(UE::Color::FColorSpaceTransform(SourceCS, DestinationCS, Method)); } const UE::Color::EReferenceWhite ReferenceWhite = ConverterParams.SourceColorSettings->GetReferenceWhiteOverride(); const float NormalizationFactor = UE::Color::GetReferenceWhiteLinearScale(EncodingOverride, ReferenceWhite); if (!FMath::IsNearlyEqual(NormalizationFactor, 1.0f)) { Parameters.ColorSpaceMatrix = Parameters.ColorSpaceMatrix.ApplyScale(NormalizationFactor); } } else { Parameters.bApplyColorTransform = 0u; Parameters.EOTF = 0u; Parameters.ColorSpaceMatrix = FMatrix44f::Identity; } if (ConverterParams.FrameInfo.bHasTiles && (ConverterParams.TileInfoPerMipLevel.Num() > SampleMipLevel && ConverterParams.TileInfoPerMipLevel[SampleMipLevel].Num() > 0)) { TRACE_CPUPROFILER_EVENT_SCOPE_STR("ExrReaderGpu.TileDesc"); // This buffer is allocated on already allocated block, therefore the risk of fragmentation is mitigated. const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured<FExrReader::FTileDesc>(TEXT("FExrImgMediaReaderGpu_TileDesc"), ConverterParams.TileInfoPerMipLevel[SampleMipLevel].Num()) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .SetInitActionInitializer() .DetermineInitialState(); TRHIBufferInitializer<FExrReader::FTileDesc> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc); Initializer.WriteArray(MakeConstArrayView(ConverterParams.TileInfoPerMipLevel[SampleMipLevel])); FBufferRHIRef BufferRef = Initializer.Finalize(); Parameters.TileDescBuffer = RHICmdList.CreateShaderResourceView(BufferRef, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(BufferRef)); PermutationVector.Set<FExrSwizzlePS::FPartialTiles>(true); } Parameters.UnswizzledBuffer = BufferData->ShaderResourceView; FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); TShaderMapRef<FExrSwizzleVS> SwizzleShaderVS(ShaderMap); TShaderMapRef<FExrSwizzlePS> SwizzleShaderPS(ShaderMap, PermutationVector); FScreenPassPipelineState PipelineState(SwizzleShaderVS, SwizzleShaderPS, TStaticBlendState<>::GetRHI(), TStaticDepthStencilState<false, CF_Always>::GetRHI()); // If there are tiles determines if we should deliver tiles one by one or in a bulk. for (const FIntRect& Viewport : MipViewports) { DrawScreenPass(RHICmdList, TextureSize, Viewport, PipelineState, [&](FRHICommandListImmediate& RHICmdList) { SetShaderParameters(RHICmdList, SwizzleShaderPS, SwizzleShaderPS.GetPixelShader(), Parameters); }); } // Resolve render target. RHICmdList.EndRenderPass(); };
612 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV))
614 Объявляет — int32 MipToUpscale = ConverterParams.UpscaleMip;
617 Цикл — for (int32 MipLevel = 0; MipLevel <= MipToUpscale; MipLevel++)
619   Объявляет — int MipLevelDiv = 1 << MipLevel;
620   Объявляет — const FIntPoint Dim = (ConverterParams.FullResolution / MipLevelDiv).ComponentMax(FIntPoint(1,1));
623   Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, ExrImgMediaReaderGpu_MipUpscale, "ExrImgGpu.MipRender.MipUpscale")
626   Если (!MipBuffers.Contains(MipToUpscale))
628     Вызывает UE_LOGF(LogImgMedia, Warning, "Requested mip could not be found %d", MipToUpscale)
631   Объявляет — FStructuredBufferPoolItemSharedPtr BufferDataToUpscale = MipBuffers[MipToUpscale];
632   Объявляет — TArray<FIntRect> FakeViewport;
633   Вызывает FakeViewport.Add(FIntRect(FIntPoint(0, 0), Dim))
634   Вызывает RenderMip(RHICmdList, RenderTargetTextureRHI, ConverterParams, MipToUpscale, MipLevel, BufferDataToUpscale, (ConverterParams.FullResolution / (1 << MipToUpscale)).ComponentMax(FIntPoint(1,1)), Dim, FakeViewport)
638 Перебор — for (const TPair<int32, TArray<FIntRect>>& MipLevelViewports : ConverterParams.Viewports)
640   Объявляет — int32 MipLevel = MipLevelViewports.Key;
643   Если (!MipBuffers.Contains(MipLevel))
645     Переходит к следующей итерации — continue;
648   Объявляет — FStructuredBufferPoolItemSharedPtr BufferData = MipBuffers[MipLevel];
649   Объявляет — int MipLevelDiv = 1 << MipLevel;
650   Объявляет — const FIntPoint Dim = (ConverterParams.FullResolution / MipLevelDiv).ComponentMax(FIntPoint(1,1));
652   Если (BufferData.IsValid())
654     Если (!BufferData->UploadBufferRef.IsValid() || (bExrReaderUseUploadHeap && !BufferData->ShaderAccessBufferRef->IsValid()))
656       Переходит к следующей итерации — continue;
660     Если (MipLevelViewports.Key == MipToUpscale)
662       Переходит к следующей итерации — continue;
664     Вызывает RenderMip(RHICmdList, RenderTargetTextureRHI, ConverterParams, MipLevel, MipLevel, BufferData, Dim, Dim, MipLevelViewports.Value)
668 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask))
671 Возвращает false
```

<a id="sym-451621"></a>

## FExrImgMediaReaderGpu::CreateSampleConverterCallback::__anon641b2b980502::__anon641b2b980602

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 516 · function

```
FExrImgMediaReaderGpu::CreateSampleConverterCallback::__anon641b2b980502::__anon641b2b980602( FRHICommandListImmediate& RHICmdList , FTextureRHIRef RenderTargetTextureRHI , const FSampleConverterParameters & ConverterParams , int32 SampleMipLevel , int32 TextureMipLevel , FStructuredBufferPoolItemSharedPtr BufferData , const FIntPoint& SampleSize , const FIntPoint& TextureSize , const TArray<FIntRect>& MipViewports)
```

Лямбда AST · строки 516–609

```
506 Захват лямбды — []
517 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, ExrImgMediaReaderGpu_MipRender, "ExrImgGpu.MipRender")
519 Объявляет — FRHIRenderPassInfo RPInfo(RenderTargetTextureRHI, ERenderTargetActions::DontLoad_Store, nullptr, TextureMipLevel);
520 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ExrTextureSwizzle"))
522 Объявляет — FExrSwizzlePS::FPermutationDomain PermutationVector;
523 Вызывает PermutationVector.Set<FExrSwizzlePS::FRgbaSwizzle>(ConverterParams.FrameInfo.NumChannels - 1)
524 Вызывает PermutationVector.Set<FExrSwizzlePS::FRenderTiles>(ConverterParams.FrameInfo.bHasTiles)
525 Вызывает PermutationVector.Set<FExrSwizzlePS::FPartialTiles>(false)
527 Объявляет — FExrSwizzlePS::FParameters Parameters = FExrSwizzlePS::FParameters();
528 Записывает в Parameters.TextureSize значение SampleSize
529 Записывает в Parameters.TileSize значение ConverterParams.TileDimWithBorders
530 Записывает в Parameters.NumChannels значение ConverterParams.FrameInfo.NumChannels
531 Если (ConverterParams.FrameInfo.bHasTiles)
533   Записывает в Parameters.NumTiles значение FIntPoint(FMath::CeilToInt(float(SampleSize.X) / ConverterParams.TileDimWithBorders.X), FMath::CeilToInt(float(SampleSize.Y) / ConverterParams.TileDimWithBorders.Y))
535 Если (ConverterParams.SourceColorSettings.IsValid())
537   Записывает в Parameters.bApplyColorTransform значение 1u
538   Объявляет — const UE::Color::EEncoding EncodingOverride = ConverterParams.SourceColorSettings->GetEncodingOverride();
539   Записывает в Parameters.EOTF значение static_cast<uint32>(EncodingOverride)
541   Объявляет — const UE::Color::FColorSpace& DestinationCS = UE::Color::FColorSpace::GetWorking();
542   Объявляет — const UE::Color::FColorSpace& SourceCS = ConverterParams.SourceColorSettings->GetColorSpaceOverride(DestinationCS);
544   Если (SourceCS.Equals(DestinationCS))
546     Записывает в Parameters.ColorSpaceMatrix значение FMatrix44f::Identity
548   Иначе
550     Объявляет — const UE::Color::EChromaticAdaptationMethod Method = ConverterParams.SourceColorSettings->GetChromaticAdaptationMethod();
551     Записывает в Parameters.ColorSpaceMatrix значение UE::Color::Transpose<float>(UE::Color::FColorSpaceTransform(SourceCS, DestinationCS, Method))
554   Объявляет — const UE::Color::EReferenceWhite ReferenceWhite = ConverterParams.SourceColorSettings->GetReferenceWhiteOverride();
555   Объявляет — const float NormalizationFactor = UE::Color::GetReferenceWhiteLinearScale(EncodingOverride, ReferenceWhite);
556   Если (!FMath::IsNearlyEqual(NormalizationFactor, 1.0f))
558     Записывает в Parameters.ColorSpaceMatrix значение Parameters.ColorSpaceMatrix.ApplyScale(NormalizationFactor)
561 Иначе
563   Записывает в Parameters.bApplyColorTransform значение 0u
564   Записывает в Parameters.EOTF значение 0u
565   Записывает в Parameters.ColorSpaceMatrix значение FMatrix44f::Identity
568 Если (ConverterParams.FrameInfo.bHasTiles && (ConverterParams.TileInfoPerMipLevel.Num() > SampleMipLevel && ConverterParams.TileInfoPerMipLevel[SampleMipLevel].Num() > 0))
571   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("ExrReaderGpu.TileDesc")
574   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured<FExrReader::FTileDesc>(TEXT("FExrImgMediaReaderGpu_TileDesc"), ConverterParams.TileInfoPerMipLevel[SampleMipLevel].Num()) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .SetInitActionInitializer() .DetermineInitialState();
580   Объявляет — TRHIBufferInitializer<FExrReader::FTileDesc> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
581   Вызывает Initializer.WriteArray(MakeConstArrayView(ConverterParams.TileInfoPerMipLevel[SampleMipLevel]))
583   Объявляет — FBufferRHIRef BufferRef = Initializer.Finalize();
585   Записывает в Parameters.TileDescBuffer значение RHICmdList.CreateShaderResourceView(BufferRef, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(BufferRef))
586   Вызывает PermutationVector.Set<FExrSwizzlePS::FPartialTiles>(true)
589 Записывает в Parameters.UnswizzledBuffer значение BufferData->ShaderResourceView
591 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
593 Объявляет — TShaderMapRef<FExrSwizzleVS> SwizzleShaderVS(ShaderMap);
594 Объявляет — TShaderMapRef<FExrSwizzlePS> SwizzleShaderPS(ShaderMap, PermutationVector);
596 Объявляет — FScreenPassPipelineState PipelineState(SwizzleShaderVS, SwizzleShaderPS, TStaticBlendState<>::GetRHI(), TStaticDepthStencilState<false, CF_Always>::GetRHI());
599 Перебор — for (const FIntRect& Viewport : MipViewports)
601   Вызывает DrawScreenPass(RHICmdList, TextureSize, Viewport, PipelineState, [&](FRHICommandListImmediate& RHICmdList) { SetShaderParameters(RHICmdList, SwizzleShaderPS, SwizzleShaderPS.GetPixelShader(), Parameters); })
608 Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-451622"></a>

## FExrImgMediaReaderGpu::CreateSampleConverterCallback::__anon641b2b980502::__anon641b2b980602::__anon641b2b980702

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 602 · function

```
FExrImgMediaReaderGpu::CreateSampleConverterCallback::__anon641b2b980502::__anon641b2b980602::__anon641b2b980702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 602–604

```
601 Захват лямбды — [&]
603 Вызывает SetShaderParameters(RHICmdList, SwizzleShaderPS, SwizzleShaderPS.GetPixelShader(), Parameters)
```

<a id="sym-451623"></a>

## FExrImgMediaReaderGpu::AllocateGpuBufferFromPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 678 · function

```
FStructuredBufferPoolItemSharedPtr FExrImgMediaReaderGpu::AllocateGpuBufferFromPool(uint32 AllocSize)
```

AST · строки 678–761

```
681 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("ExrReaderGpu.AllocBuffer %d"), AllocSize))
682 Объявляет — TWeakPtr<FExrImgMediaReaderGpu, ESPMode::ThreadSafe> WeakReaderPtr = AsWeak();
685 Объявляет — auto BufferDeleter = [WeakReaderPtr, AllocSize](FStructuredBufferPoolItem* ObjectToDelete) { TSharedPtr<FExrImgMediaReaderGpu, ESPMode::ThreadSafe> SharedReaderPtr = WeakReaderPtr.Pin(); if (SharedReaderPtr.IsValid()) { SharedReaderPtr->ReturnGpuBufferToPool(AllocSize, ObjectToDelete); } else { ENQUEUE_RENDER_COMMAND(DeletePooledBuffers)([ObjectToDelete](FRHICommandListImmediate& RHICmdList) { delete ObjectToDelete; }); } };
701 Объявляет — FStructuredBufferPoolItemSharedPtr AllocatedBuffer;
704 Объявляет — FScopeLock ScopeLock(&MemoryPoolCriticalSection);
705 Объявляет — FStructuredBufferPoolItem** FoundBuffer = MemoryPool.Find(AllocSize);
706 Если (FoundBuffer)
708   Записывает в AllocatedBuffer значение MakeShareable(*FoundBuffer, MoveTemp(BufferDeleter))
709   Вызывает MemoryPool.Remove(AllocSize, *FoundBuffer)
713 Если (!AllocatedBuffer)
715   Записывает в AllocatedBuffer значение MakeShareable(new FStructuredBufferPoolItem(), MoveTemp(BufferDeleter))
718   Вызывает ENQUEUE_RENDER_COMMAND(CreatePooledBuffer)([AllocatedBuffer, AllocSize](FRHICommandListImmediate& RHICmdList) { //TRACE_CPUPROFILER_EVENT_SCOPE_STR("ExrReaderGpu.AllocBuffer_RenderThread"); TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("ExrReaderGpu.AllocBuffer_RenderThread %d"), AllocSize)); RHI_BREADCRUMB_EVENT_STAT(RHICmdList, ExrImgMediaReaderGpu_AllocateBuffer, "ExrImgGpu.MipRender.AllocateBuffer"); { const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("ExrReaderGpu.UploadBuffer"), AllocSize, sizeof(uint16) * 2) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .DetermineInitialState(); AllocatedBuffer->UploadBufferRef = RHICmdList.CreateBuffer(CreateDesc); AllocatedBuffer->UploadBufferMapped = RHICmdList.LockBuffer(AllocatedBuffer->UploadBufferRef, 0, AllocSize, RLM_WriteOnly); if (bExrReaderUseUploadHeap) { // The upload buffer will remain in CopySrc state. RHICmdList.Transition(FRHITransitionInfo(AllocatedBuffer->UploadBufferRef, CreateDesc.InitialState, ERHIAccess::CopySrc)); } } if (bExrReaderUseUploadHeap) { const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("ExrReaderGpu.DestBuffer"), AllocSize, sizeof(uint16) * 2) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::FastVRAM) .DetermineInitialState(); AllocatedBuffer->ShaderAccessBufferRef = RHICmdList.CreateBuffer(CreateDesc); AllocatedBuffer->ShaderResourceView = RHICmdList.CreateShaderResourceView(AllocatedBuffer->ShaderAccessBufferRef, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(AllocatedBuffer->ShaderAccessBufferRef)); } else { AllocatedBuffer->ShaderResourceView = RHICmdList.CreateShaderResourceView(AllocatedBuffer->UploadBufferRef, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(AllocatedBuffer->UploadBufferRef)); } AllocatedBuffer->AllocationReadyEvent->Trigger(); })
760 Возвращает AllocatedBuffer
```

<a id="sym-451624"></a>

## FExrImgMediaReaderGpu::AllocateGpuBufferFromPool::__anon641b2b980802

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 685 · function

```
FExrImgMediaReaderGpu::AllocateGpuBufferFromPool::__anon641b2b980802(FStructuredBufferPoolItem* ObjectToDelete)
```

Лямбда AST · строки 685–698

```
685 Захват лямбды — [WeakReaderPtr, AllocSize]
686 Объявляет — TSharedPtr<FExrImgMediaReaderGpu, ESPMode::ThreadSafe> SharedReaderPtr = WeakReaderPtr.Pin();
687 Если (SharedReaderPtr.IsValid())
689   Вызывает SharedReaderPtr->ReturnGpuBufferToPool(AllocSize, ObjectToDelete)
691 Иначе
693   Вызывает ENQUEUE_RENDER_COMMAND(DeletePooledBuffers)([ObjectToDelete](FRHICommandListImmediate& RHICmdList) { delete ObjectToDelete; })
```

<a id="sym-451625"></a>

## FExrImgMediaReaderGpu::AllocateGpuBufferFromPool::__anon641b2b980802::__anon641b2b980902

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 694 · function

```
FExrImgMediaReaderGpu::AllocateGpuBufferFromPool::__anon641b2b980802::__anon641b2b980902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 694–696

```
693 Захват лямбды — [ObjectToDelete]
695 Операция — delete ObjectToDelete
```

<a id="sym-451626"></a>

## FExrImgMediaReaderGpu::AllocateGpuBufferFromPool::__anon641b2b980a02

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 719 · function

```
FExrImgMediaReaderGpu::AllocateGpuBufferFromPool::__anon641b2b980a02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 719–756

```
718 Захват лямбды — [AllocatedBuffer, AllocSize]
721 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("ExrReaderGpu.AllocBuffer_RenderThread %d"), AllocSize))
723 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, ExrImgMediaReaderGpu_AllocateBuffer, "ExrImgGpu.MipRender.AllocateBuffer")
726 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("ExrReaderGpu.UploadBuffer"), AllocSize, sizeof(uint16) * 2) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::Dynamic | EBufferUsageFlags::FastVRAM) .DetermineInitialState();
730 Записывает в AllocatedBuffer->UploadBufferRef значение RHICmdList.CreateBuffer(CreateDesc)
731 Записывает в AllocatedBuffer->UploadBufferMapped значение RHICmdList.LockBuffer(AllocatedBuffer->UploadBufferRef, 0, AllocSize, RLM_WriteOnly)
733 Если (bExrReaderUseUploadHeap)
736   Вызывает RHICmdList.Transition(FRHITransitionInfo(AllocatedBuffer->UploadBufferRef, CreateDesc.InitialState, ERHIAccess::CopySrc))
740 Если (bExrReaderUseUploadHeap)
742   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(TEXT("ExrReaderGpu.DestBuffer"), AllocSize, sizeof(uint16) * 2) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::FastVRAM) .DetermineInitialState();
747   Записывает в AllocatedBuffer->ShaderAccessBufferRef значение RHICmdList.CreateBuffer(CreateDesc)
748   Записывает в AllocatedBuffer->ShaderResourceView значение RHICmdList.CreateShaderResourceView(AllocatedBuffer->ShaderAccessBufferRef, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(AllocatedBuffer->ShaderAccessBufferRef))
750 Иначе
752   Записывает в AllocatedBuffer->ShaderResourceView значение RHICmdList.CreateShaderResourceView(AllocatedBuffer->UploadBufferRef, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(AllocatedBuffer->UploadBufferRef))
755 Вызывает AllocatedBuffer->AllocationReadyEvent->Trigger()
```

<a id="sym-451627"></a>

## FExrImgMediaReaderGpu::ReturnGpuBufferToPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 763 · function

```
void FExrImgMediaReaderGpu::ReturnGpuBufferToPool(uint32 AllocSize,FStructuredBufferPoolItem * Buffer)
```

AST · строки 763–768

```
765 Объявляет — FScopeLock ScopeLock(&MemoryPoolCriticalSection);
766 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("ExrReaderGpu.ReturnPoolItem")
767 Вызывает MemoryPool.Add(AllocSize, Buffer)
```

<a id="sym-451628"></a>

## FExrMediaTextureSampleConverter::Convert

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 774 · function

```
bool FExrMediaTextureSampleConverter::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

AST · строки 774–783

```
776 Объявляет — FScopeLock ScopeLock(&ConverterCallbacksCriticalSection);
777 Объявляет — bool bExecutionSuccessful = false;
778 Если (ConvertExrBufferCallback.IsBound())
780   Записывает в bExecutionSuccessful значение ConvertExrBufferCallback.Execute(RHICmdList, InDstTexture, MipBuffers, GetParams())
782 Возвращает bExecutionSuccessful
```

<a id="sym-451629"></a>

## FStructuredBufferPoolItem::FStructuredBufferPoolItem

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 785 · function

```
FStructuredBufferPoolItem::FStructuredBufferPoolItem()
```

AST · строки 785–790

```
787 Объявляет — constexpr bool bIsManualReset = true;
788 Записывает в AllocationReadyEvent значение FPlatformProcess::GetSynchEventFromPool(bIsManualReset)
789 Вызывает check(AllocationReadyEvent)
```

<a id="sym-451630"></a>

## FStructuredBufferPoolItem::~FStructuredBufferPoolItem

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.cpp, строка 792 · function

```
FStructuredBufferPoolItem::~FStructuredBufferPoolItem()
```

AST · строки 792–799

```
794 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("ExrReaderGpu.ReleasePoolItem")
795 Вызывает FRHICommandListImmediate::Get().UnlockBuffer(UploadBufferRef)
796 Записывает в UploadBufferMapped значение nullptr
798 Вызывает FPlatformProcess::ReturnSynchEventToPool(AllocationReadyEvent)
```

<a id="sym-451631"></a>

## FStructuredBufferPoolItem::FStructuredBufferPoolItem

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 44 · prototype

```
FStructuredBufferPoolItem::FStructuredBufferPoolItem()
```

[Разбор связанной реализации](symbols-0452.md#sym-451629)

Комментарий исходника

```
Constructor
```

<a id="sym-451632"></a>

## FStructuredBufferPoolItem::~FStructuredBufferPoolItem

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 47 · prototype

```
FStructuredBufferPoolItem::~FStructuredBufferPoolItem()
```

[Разбор связанной реализации](symbols-0452.md#sym-451630)

Комментарий исходника

```
Destructor to clean up render resources
```

<a id="sym-451633"></a>

## FExrImgMediaReaderGpu::FExrImgMediaReaderGpu

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 65 · prototype

```
FExrImgMediaReaderGpu::FExrImgMediaReaderGpu(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & InLoader,const FString & InLayerName=FString ())
```

[Разбор связанной реализации](symbols-0452.md#sym-451608)

Комментарий исходника

```
Constructor.
```

<a id="sym-451634"></a>

## FExrImgMediaReaderGpu::~FExrImgMediaReaderGpu

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 66 · prototype

```
FExrImgMediaReaderGpu::~FExrImgMediaReaderGpu()
```

[Разбор связанной реализации](symbols-0452.md#sym-451609)

<a id="sym-451635"></a>

## FExrImgMediaReaderGpu::GetFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 71 · prototype

```
bool FExrImgMediaReaderGpu::GetFrameInfo(const FString & ImagePath,FImgMediaFrameInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0452.md#sym-451611)

Комментарий исходника

```
~ FExrImgMediaReader interface
```

<a id="sym-451636"></a>

## FExrImgMediaReaderGpu::ReadFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 72 · prototype

```
bool FExrImgMediaReaderGpu::ReadFrame(int32 FrameId,const TMap<int32,FMediaTileSelection> & InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame)
```

[Разбор связанной реализации](symbols-0452.md#sym-451615)

<a id="sym-451637"></a>

## FExrImgMediaReaderGpu::PreAllocateMemoryPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 77 · prototype

```
void FExrImgMediaReaderGpu::PreAllocateMemoryPool(int32 NumFrames,const FImgMediaFrameInfo & FrameInfo)
```

[Разбор связанной реализации](symbols-0452.md#sym-451616)

Комментарий исходника

```
For performance reasons we want to pre-allocate structured buffers to at least the number of concurrent frames.
```

<a id="sym-451638"></a>

## FExrImgMediaReaderGpu::ReadInChunks

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 85 · prototype

```
EReadResult FExrImgMediaReaderGpu::ReadInChunks(uint16 * Buffer,const FString & ImagePath,int32 FrameId,const FIntPoint & Dim,int32 BufferSize)
```

[Разбор связанной реализации](symbols-0452.md#sym-451617)

Комментарий исходника

```
This function reads file in 16 MB chunks and if it detects that
Frame is pending for cancellation stops reading the file and returns false.
```

<a id="sym-451639"></a>

## FExrImgMediaReaderGpu::GetBufferSize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 93 · prototype

```
SIZE_T FExrImgMediaReaderGpu::GetBufferSize(const FIntPoint & Dim,int32 NumChannels,bool bHasTiles,const FIntPoint & TileNum)
```

[Разбор связанной реализации](symbols-0452.md#sym-451618)

Комментарий исходника

```
Get the size of the buffer needed to load in an image.

@param Dim Dimensions of the image.
@param NumChannels Number of channels in the image.
```

<a id="sym-451640"></a>

## FExrImgMediaReaderGpu::CreateSampleConverterCallback

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 98 · prototype

```
void FExrImgMediaReaderGpu::CreateSampleConverterCallback(TSharedPtr<FExrMediaTextureSampleConverter,ESPMode::ThreadSafe> SampleConverter)
```

[Разбор связанной реализации](symbols-0452.md#sym-451619)

Комментарий исходника

```
Creates Sample converter to be used by Media Texture Resource.
```

<a id="sym-451641"></a>

## FExrImgMediaReaderGpu::ReadMip

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 103 · prototype

```
EReadResult FExrImgMediaReaderGpu::ReadMip(const int32 CurrentMipLevel,const FMediaTileSelection & CurrentTileSelection,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame,FSampleConverterParameters & ConverterParams,TSharedPtr<FExrMediaTextureSampleConverter,ESPMode::ThreadSafe> SampleConverter,const FString & ImagePath)
```

[Разбор связанной реализации](symbols-0452.md#sym-451612)

Комментарий исходника

```
A function that reads one mip level.
```

<a id="sym-451642"></a>

## FExrImgMediaReaderGpu::AllocateGpuBufferFromPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 114 · prototype

```
FStructuredBufferPoolItemSharedPtr FExrImgMediaReaderGpu::AllocateGpuBufferFromPool(uint32 AllocSize)
```

[Разбор связанной реализации](symbols-0452.md#sym-451623)

Комментарий исходника

```
Typically we would need the (ImageResolution.x*y)*NumChannels*ChannelSize
```

<a id="sym-451643"></a>

## FExrImgMediaReaderGpu::ReturnGpuBufferToPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 117 · prototype

```
void FExrImgMediaReaderGpu::ReturnGpuBufferToPool(uint32 AllocSize,FStructuredBufferPoolItem * Buffer)
```

[Разбор связанной реализации](symbols-0452.md#sym-451627)

Комментарий исходника

```
Either return or Add new chunk of memory to the pool based on its size.
```

<a id="sym-451644"></a>

## FExrMediaTextureSampleConverter::Convert

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 190 · prototype

```
bool FExrMediaTextureSampleConverter::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

[Разбор связанной реализации](symbols-0452.md#sym-451628)

<a id="sym-451645"></a>

## FExrMediaTextureSampleConverter::~FExrMediaTextureSampleConverter

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 191 · prototype

```
FExrMediaTextureSampleConverter::~FExrMediaTextureSampleConverter()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451646"></a>

## FExrMediaTextureSampleConverter::AddCallback

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 193 · function

```
void FExrMediaTextureSampleConverter::AddCallback(FExrConvertBufferCallback && Callback)
```

AST · строки 193–201

```
195 Объявляет — FScopeLock ScopeLock(&ConverterCallbacksCriticalSection);
196 Записывает в ConvertExrBufferCallback значение Callback
199 Объявляет — FScopeLock Lock(&MipBufferCriticalSection);
200 Записывает в MipBuffersRenderThread значение MipBuffers
```

<a id="sym-451647"></a>

## FExrMediaTextureSampleConverter::HasMipLevelBuffer

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 203 · function

```
bool FExrMediaTextureSampleConverter::HasMipLevelBuffer(int32 RequestedMipLevel) const
```

AST · строки 203–207

```
205 Объявляет — FScopeLock Lock(&MipBufferCriticalSection);
206 Возвращает MipBuffers.Contains(RequestedMipLevel)
```

<a id="sym-451648"></a>

## FExrMediaTextureSampleConverter::GetOrCreateMipLevelBuffer

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 209 · function

```
FStructuredBufferPoolItemSharedPtr FExrMediaTextureSampleConverter::GetOrCreateMipLevelBuffer(int32 RequestedMipLevel,TFunction<FStructuredBufferPoolItemSharedPtr ()> AllocatorFunc)
```

AST · строки 209–230

```
211 Объявляет — FStructuredBufferPoolItemSharedPtr Result;
214 Объявляет — FScopeLock Lock(&MipBufferCriticalSection);
216 Если (FStructuredBufferPoolItemSharedPtr* BufferDataPtr = MipBuffers.Find(RequestedMipLevel))
218   Записывает в Result значение *BufferDataPtr
220 Иначе
222   Записывает в Result значение MipBuffers.Add(RequestedMipLevel, AllocatorFunc())
227 Вызывает Result->AllocationReadyEvent->Wait()
229 Возвращает Result
```

<a id="sym-451649"></a>

## FExrMediaTextureSampleConverter::GetParams

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 232 · function

```
FSampleConverterParameters FExrMediaTextureSampleConverter::GetParams()
```

AST · строки 232–236

```
234 Объявляет — FScopeLock ScopeLock(&ParamsCriticalSection);
235 Возвращает ConverterParams
```

<a id="sym-451650"></a>

## FExrMediaTextureSampleConverter::SetParams

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/ExrImgMediaReaderGpu.h, строка 238 · function

```
void FExrMediaTextureSampleConverter::SetParams(const FSampleConverterParameters & InParams)
```

AST · строки 238–242

```
240 Объявляет — FScopeLock ScopeLock(&ParamsCriticalSection);
241 Записывает в ConverterParams значение InParams
```

<a id="sym-451651"></a>

## FGenericImgMediaReader::IsSupportedFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.cpp, строка 12 · function

```
bool FGenericImgMediaReader::IsSupportedFormat(const ERawImageFormat::Type InFormat) const
```

AST · строки 12–24

```
14 Выбор ветви — switch (InFormat)
16   Ветка ERawImageFormat::BGRA8
17   Ветка ERawImageFormat::RGBA16
18   Ветка ERawImageFormat::RGBA16F
19     Возвращает true
20   Ветка default
22     Возвращает false
```

<a id="sym-451652"></a>

## FGenericImgMediaReader::GetFrameInfoFromImage

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.cpp, строка 26 · function

```
bool FGenericImgMediaReader::GetFrameInfoFromImage(const FString & ImagePath,const FImageInfo & ImageInfo,FImgMediaFrameInfo & OutInfo)
```

AST · строки 26–76

```
28 Если (!IsSupportedFormat(ImageInfo.Format))
30   Возвращает false
33 Объявляет — const FString Extension = FPaths::GetExtension(ImagePath).ToLower();
35 Если (Extension == TEXT("bmp"))
37   Записывает в OutInfo.FormatName значение TEXT("BMP")
39 Иначе
39   Если ((Extension == TEXT("jpg")) || (Extension == TEXT("jpeg")))
41     Записывает в OutInfo.FormatName значение TEXT("JPEG")
43   Иначе
43     Если (Extension == TEXT("png"))
45       Записывает в OutInfo.FormatName значение TEXT("PNG")
47     Иначе
49       Вызывает UE_LOGF(LogImgMedia, Warning, "FGenericImgMediaReader: Unsupported file format in %ls", *ImagePath)
50       Возвращает false
53 Если (ImageInfo.NumSlices > 1)
55   Вызывает UE_LOGF(LogImgMedia, Warning, "FGenericImgMediaReader: Unsupported texture arrays or 3D textures in %ls", *ImagePath)
56   Возвращает false
60 Объявляет — const UImgMediaSettings* Settings = GetDefault<UImgMediaSettings>();
61 Записывает в OutInfo.CompressionName значение TEXT("")
62 Записывает в OutInfo.Dim.X значение ImageInfo.GetWidth()
63 Записывает в OutInfo.Dim.Y значение ImageInfo.GetHeight()
64 Записывает в OutInfo.UncompressedSize значение ImageInfo.GetImageSizeBytes()
65 Записывает в OutInfo.NumMipLevels значение 1
66 Записывает в OutInfo.FrameRate значение Settings->DefaultFrameRate
67 Записывает в OutInfo.Srgb значение (ImageInfo.GetGammaSpace() == EGammaSpace::sRGB)
68 Записывает в OutInfo.NumChannels значение ERawImageFormat::NumChannels(ImageInfo.Format)
69 Записывает в OutInfo.NumBytesPerPixel значение static_cast<SIZE_T>(ImageInfo.GetBytesPerPixel())
70 Записывает в OutInfo.bHasTiles значение false
71 Записывает в OutInfo.TileDimensions значение OutInfo.Dim
72 Записывает в OutInfo.NumTiles значение FIntPoint(1, 1)
73 Записывает в OutInfo.TileBorder значение 0
75 Возвращает true
```

<a id="sym-451653"></a>

## FGenericImgMediaReader::FGenericImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.cpp, строка 81 · function

```
FGenericImgMediaReader::FGenericImgMediaReader(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & InLoader)
```

AST · строки 81–83

```
82 Инициализирует — : LoaderPtr(InLoader)
83 Пустое тело функции.
```

<a id="sym-451654"></a>

## FGenericImgMediaReader::GetFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.cpp, строка 89 · function

```
bool FGenericImgMediaReader::GetFrameInfo(const FString & ImagePath,FImgMediaFrameInfo & OutInfo)
```

AST · строки 89–98

```
91 Объявляет — FImage Image;
92 Если (FImageUtils::LoadImage(*ImagePath, Image))
94   Возвращает GetFrameInfoFromImage(ImagePath, Image, OutInfo)
97 Возвращает false
```

<a id="sym-451655"></a>

## FGenericImgMediaReader::ReadFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.cpp, строка 101 · function

```
bool FGenericImgMediaReader::ReadFrame(int32 FrameId,const TMap<int32,FMediaTileSelection> & InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame)
```

AST · строки 101–215

```
103 Объявляет — const TSharedPtr<FImgMediaLoader, ESPMode::ThreadSafe> Loader = LoaderPtr.Pin();
104 Если (Loader.IsValid() == false)
106   Возвращает false
109 Если (InMipTiles.IsEmpty())
111   Возвращает false
114 Объявляет — SIZE_T BufferDataOffset = 0;
115 Объявляет — const SIZE_T NumBytesPerPixel = Loader->GetNumBytesPerPixel();
116 Объявляет — const int32 NumMipLevels = Loader->GetNumMipLevels();
117 Объявляет — const FIntPoint BaseLevelDim = Loader->GetSequenceDim();
118 Объявляет — FIntPoint CurrenDim = BaseLevelDim;
121 Цикл — for (int32 CurrentMipLevel = 0; CurrentMipLevel < NumMipLevels; ++CurrentMipLevel)
123   Если (InMipTiles.Contains(CurrentMipLevel))
125     Объявляет — const FMediaTileSelection& CurrentSelection = InMipTiles[CurrentMipLevel];
128     Объявляет — bool ReadThisMip = !OutFrame->MipTilesPresent.Contains(CurrentMipLevel);
129     Если (ReadThisMip)
132       Объявляет — const FString& ImagePath = Loader->GetImagePath(FrameId, CurrentMipLevel);
134       Объявляет — FImage Image;
135       Объявляет — const bool bSuccess = FImageUtils::LoadImage(*ImagePath, Image);
137       Если (!bSuccess)
139         Вызывает UE_LOGF(LogImgMedia, Warning, "FGenericImgMediaReader: Failed to load image %ls", *ImagePath)
140         Возвращает false
143       Объявляет — FImgMediaFrameInfo Info;
144       Если (!GetFrameInfoFromImage(ImagePath, Image, Info))
146         Вызывает UE_LOGF(LogImgMedia, Warning, "FGenericImgMediaReader: Failed to obtain frame info, cancelling %ls read.", *ImagePath)
147         Возвращает false
151       Если (!OutFrame->Data.IsValid())
153         Объявляет — SIZE_T AllocSize = Image.GetSliceSizeBytes();
155         Если (NumMipLevels > 1)
157           Вызывает ensureMsgf(Info.Dim.X <= BaseLevelDim.X && Info.Dim.Y <= BaseLevelDim.Y, TEXT("Invalid mip dimensions, larger than sequence dimensions."))
160           Записывает в Info.Dim значение BaseLevelDim
161           Записывает в Info.NumMipLevels значение NumMipLevels
163           Объявляет — const SIZE_T SizeMip0 = (SIZE_T)BaseLevelDim.X * BaseLevelDim.Y * Image.GetBytesPerPixel();
164           Записывает в Info.UncompressedSize значение SizeMip0
165           Цикл — for (int32 Level = 1; Level < Info.NumMipLevels; Level++)
167             Обновляет Info.UncompressedSize операцией += с SizeMip0 >> (2 * Level)
171           Записывает в AllocSize значение (SizeMip0 * 4) / 3
174         Объявляет — void* Buffer = FMemory::Malloc(AllocSize, PLATFORM_CACHE_LINE_SIZE);
175         Вызывает OutFrame->SetInfo(Info)
176         Записывает в OutFrame->Data значение MakeShareable(Buffer, [](void* ObjectToDelete) { FMemory::Free(ObjectToDelete); })
177         Вызывает OutFrame->MipTilesPresent.Reset()
178         Записывает в OutFrame->Stride значение BaseLevelDim.X * NumBytesPerPixel
179         Выбор ветви — switch (Image.Format)
181           Ветка ERawImageFormat::BGRA8
181             Записывает в OutFrame->Format значение EMediaTextureSampleFormat::CharBGRA
181             Выходит из ближайшего цикла или switch — break;
182           Ветка ERawImageFormat::RGBA16
182             Записывает в OutFrame->Format значение EMediaTextureSampleFormat::RGBA16
182             Выходит из ближайшего цикла или switch — break;
183           Ветка ERawImageFormat::RGBA16F
183             Записывает в OutFrame->Format значение EMediaTextureSampleFormat::FloatRGBA
183             Выходит из ближайшего цикла или switch — break;
184           Ветка default
185             Вызывает UE_LOGF(LogImgMedia, Warning, "FGenericImgMediaReader: Unsupported image format, cancelling %ls read.", *ImagePath)
186             Возвращает false
190       Если (Image.GetBytesPerPixel() != NumBytesPerPixel)
192         Вызывает UE_LOGF(LogImgMedia, Warning, "FGenericImgMediaReader: Mismatched bytes per pixel, cancelling %ls read.", *ImagePath)
193         Возвращает false
196       Если ((Image.GetWidth() != CurrenDim.X) || (Image.GetHeight() != CurrenDim.Y))
198         Вызывает UE_LOGF(LogImgMedia, Warning, "FGenericImgMediaReader: Mismatched expected image size, cancelling %ls read.", *ImagePath)
199         Возвращает false
203       Вызывает FMemory::Memcpy((void*)((uint8*)OutFrame->Data.Get() + BufferDataOffset), Image.GetPixelPointer(0, 0), Image.GetSliceSizeBytes())
204       Вызывает OutFrame->MipTilesPresent.Emplace(CurrentMipLevel, CurrentSelection)
205       Операция — OutFrame->NumTilesRead++
210   Обновляет BufferDataOffset операцией += с (CurrenDim.X * CurrenDim.Y * NumBytesPerPixel)
211   Обновляет CurrenDim операцией /= с 2
214 Возвращает true
```

<a id="sym-451656"></a>

## FGenericImgMediaReader::ReadFrame::__anon0d14803a0102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.cpp, строка 176 · function

```
FGenericImgMediaReader::ReadFrame::__anon0d14803a0102(void* ObjectToDelete)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — []
176 Вызывает FMemory::Free(ObjectToDelete)
```

<a id="sym-451657"></a>

## FGenericImgMediaReader::FGenericImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.h, строка 29 · prototype

```
FGenericImgMediaReader::FGenericImgMediaReader(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & InLoader)
```

[Разбор связанной реализации](symbols-0452.md#sym-451653)

Комментарий исходника

```
Create and initialize a new instance.
```

<a id="sym-451658"></a>

## FGenericImgMediaReader::~FGenericImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.h, строка 32 · prototype

```
FGenericImgMediaReader::~FGenericImgMediaReader()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451659"></a>

## FGenericImgMediaReader::GetFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.h, строка 38 · prototype

```
bool FGenericImgMediaReader::GetFrameInfo(const FString & ImagePath,FImgMediaFrameInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0452.md#sym-451654)

<a id="sym-451660"></a>

## FGenericImgMediaReader::ReadFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.h, строка 39 · prototype

```
bool FGenericImgMediaReader::ReadFrame(int32 FrameId,const TMap<int32,FMediaTileSelection> & InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame)
```

[Разбор связанной реализации](symbols-0452.md#sym-451655)

<a id="sym-451661"></a>

## FGenericImgMediaReader::CancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.h, строка 40 · function

```
void FGenericImgMediaReader::CancelFrame(int32 FrameNumber)
```

Границы Ctags · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-451662"></a>

## FGenericImgMediaReader::UncancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.h, строка 41 · function

```
void FGenericImgMediaReader::UncancelFrame(int32 FrameNumber)
```

Границы Ctags · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-451663"></a>

## FGenericImgMediaReader::IsSupportedFormat

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.h, строка 45 · prototype

```
bool FGenericImgMediaReader::IsSupportedFormat(const ERawImageFormat::Type InFormat) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451651)

Комментарий исходника

```
Checks if the format is supported.
```

<a id="sym-451664"></a>

## FGenericImgMediaReader::GetFrameInfoFromImage

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/GenericImgMediaReader.h, строка 48 · prototype

```
bool FGenericImgMediaReader::GetFrameInfoFromImage(const FString & ImagePath,const FImageInfo & Image,FImgMediaFrameInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0452.md#sym-451652)

Комментарий исходника

```
Extract metadata from the loaded image.
```

<a id="sym-451665"></a>

## IImgMediaReader::CreateSample

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.cpp, строка 7 · function

```
TSharedPtr<FImgMediaTextureSample,ESPMode::ThreadSafe> IImgMediaReader::CreateSample()
```

AST · строки 7–10

```
9 Возвращает MakeShared<FImgMediaTextureSample, ESPMode::ThreadSafe>()
```

<a id="sym-451666"></a>

## FImgMediaMipTiles::FImgMediaMipTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 76 · prototype

```
FImgMediaMipTiles::FImgMediaMipTiles()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451667"></a>

## FImgMediaMipTiles::~FImgMediaMipTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 78 · prototype

```
FImgMediaMipTiles::~FImgMediaMipTiles()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451668"></a>

## FImgMediaMipTiles::FImgMediaMipTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 81 · function

```
FImgMediaMipTiles::FImgMediaMipTiles(FImgMediaMipTiles && Other)
```

AST · строки 81–84

```
83 Вызывает InternalMove(MoveTemp(Other))
```

<a id="sym-451669"></a>

## FImgMediaMipTiles::FImgMediaMipTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 87 · function

```
FImgMediaMipTiles::FImgMediaMipTiles(const FImgMediaMipTiles & Other)
```

Передаёт управление InternalCopy с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает InternalCopy(Other)
```

<a id="sym-451670"></a>

## FImgMediaMipTiles::operator =

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 93 · function

```
FImgMediaMipTiles & FImgMediaMipTiles::operator =(FImgMediaMipTiles && Other)
```

Границы Ctags · строки 93–97

```
95 Вызывает InternalMove(MoveTemp(Other))
96 Возвращает *this
```

<a id="sym-451671"></a>

## FImgMediaMipTiles::operator =

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 100 · function

```
FImgMediaMipTiles & FImgMediaMipTiles::operator =(const FImgMediaMipTiles & Other)
```

Границы Ctags · строки 100–104

```
102 Вызывает InternalCopy(Other)
103 Возвращает *this
```

<a id="sym-451672"></a>

## FImgMediaMipTiles::Contains

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 112 · function

```
bool FImgMediaMipTiles::Contains(const int32 InMipLevel) const
```

AST · строки 112–116

```
114 Объявляет — FScopeLock Lock(&CriticalSection);
115 Возвращает MipTiles.Contains(InMipLevel)
```

<a id="sym-451673"></a>

## FImgMediaMipTiles::IsEmpty

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 123 · function

```
bool FImgMediaMipTiles::IsEmpty() const
```

AST · строки 123–127

```
125 Объявляет — FScopeLock Lock(&CriticalSection);
126 Возвращает MipTiles.IsEmpty()
```

<a id="sym-451674"></a>

## FImgMediaMipTiles::Reset

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 130 · function

```
void FImgMediaMipTiles::Reset()
```

AST · строки 130–134

```
132 Объявляет — FScopeLock Lock(&CriticalSection);
133 Возвращает MipTiles.Reset()
```

<a id="sym-451675"></a>

## FImgMediaMipTiles::ContainsMipTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 142 · function

```
bool FImgMediaMipTiles::ContainsMipTiles(const TMap<int32,FMediaTileSelection> & InRequestedMipTiles)
```

AST · строки 142–153

```
144 Цикл — for (auto Iter = InRequestedMipTiles.CreateConstIterator(); Iter; ++Iter)
146   Если (!ContainsTiles(Iter.Key(), Iter.Value()))
148     Возвращает false
152 Возвращает true
```

<a id="sym-451676"></a>

## FImgMediaMipTiles::ContainsTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 162 · function

```
bool FImgMediaMipTiles::ContainsTiles(const int32 InMipLevel,const FMediaTileSelection & InSelection)
```

AST · строки 162–174

```
164 Объявляет — FScopeLock Lock(&CriticalSection);
166 Если (const FMediaTileSelection* CachedSelection = MipTiles.Find(InMipLevel))
169   Возвращает CachedSelection->Contains(InSelection)
173 Возвращает false
```

<a id="sym-451677"></a>

## FImgMediaMipTiles::Include

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 182 · function

```
void FImgMediaMipTiles::Include(const int32 InMipLevel,const FMediaTileSelection & InSelection)
```

AST · строки 182–194

```
184 Объявляет — FScopeLock Lock(&CriticalSection);
186 Если (FMediaTileSelection* Tiles = MipTiles.Find(InMipLevel))
188   Вызывает Tiles->Include(InSelection)
190 Иначе
192   Вызывает MipTiles.Emplace(InMipLevel, InSelection)
```

<a id="sym-451678"></a>

## FImgMediaMipTiles::Emplace

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 202 · function

```
void FImgMediaMipTiles::Emplace(const int32 InMipLevel,const FMediaTileSelection & InSelection)
```

AST · строки 202–207

```
204 Объявляет — FScopeLock Lock(&CriticalSection);
206 Вызывает MipTiles.Emplace(InMipLevel, InSelection)
```

<a id="sym-451679"></a>

## FImgMediaMipTiles::GetSelection

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 216 · function

```
bool FImgMediaMipTiles::GetSelection(const int32 InMipLevel,FMediaTileSelection & OutSelection) const
```

AST · строки 216–227

```
218 Объявляет — FScopeLock Lock(&CriticalSection);
220 Если (const FMediaTileSelection* Selection = MipTiles.Find(InMipLevel))
222   Записывает в OutSelection значение *Selection
223   Возвращает true
226 Возвращает false
```

<a id="sym-451680"></a>

## FImgMediaMipTiles::GetVisibleRegions

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 238 · function

```
bool FImgMediaMipTiles::GetVisibleRegions(const int32 InMipLevel,const FMediaTileSelection & InSelection,TArray<FIntRect> & OutRegions) const
```

AST · строки 238–249

```
240 Объявляет — FScopeLock Lock(&CriticalSection);
242 Если (const FMediaTileSelection* Selection = MipTiles.Find(InMipLevel))
244   Записывает в OutRegions значение Selection->GetVisibleRegions(&InSelection)
245   Возвращает true
248 Возвращает false
```

<a id="sym-451681"></a>

## FImgMediaMipTiles::GetDataUnsafe

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 252 · function

```
TMap<int32,FMediaTileSelection> & FImgMediaMipTiles::GetDataUnsafe()
```

Границы Ctags · строки 252–255

```
254 Возвращает MipTiles
```

<a id="sym-451682"></a>

## FImgMediaMipTiles::GetDataUnsafe

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 258 · function

```
const TMap<int32,FMediaTileSelection> & FImgMediaMipTiles::GetDataUnsafe() const
```

Границы Ctags · строки 258–261

```
260 Возвращает MipTiles
```

<a id="sym-451683"></a>

## FImgMediaMipTiles::InternalMove

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 269 · function

```
void FImgMediaMipTiles::InternalMove(FImgMediaMipTiles && Other)
```

AST · строки 269–274

```
271 Объявляет — FScopeLock LockOther(&Other.CriticalSection);
272 Объявляет — FScopeLock Lock(&CriticalSection);
273 Записывает в MipTiles значение MoveTemp(Other.MipTiles)
```

<a id="sym-451684"></a>

## FImgMediaMipTiles::InternalCopy

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 276 · function

```
void FImgMediaMipTiles::InternalCopy(const FImgMediaMipTiles & Other)
```

AST · строки 276–281

```
278 Объявляет — FScopeLock LockOther(&Other.CriticalSection);
279 Объявляет — FScopeLock Lock(&CriticalSection);
280 Записывает в MipTiles значение Other.MipTiles
```

<a id="sym-451685"></a>

## FImgMediaFrame::FImgMediaFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 293 · prototype

```
FImgMediaFrame::FImgMediaFrame()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451686"></a>

## FImgMediaFrame::~FImgMediaFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 296 · prototype

```
FImgMediaFrame::~FImgMediaFrame()
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451687"></a>

## FImgMediaFrame::FImgMediaFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 299 · function

```
FImgMediaFrame::FImgMediaFrame(const FImgMediaFrame & Other)
```

AST · строки 299–317

```
300 Инициализирует — : Data(Other.Data) , Format(Other.Format.load()) , MipTilesPresent(Other.MipTilesPresent) , NumTilesRead(Other.NumTilesRead.load()) , Stride(Other.Stride.load()) , Info() // copied below , SampleConverter()
309 Объявляет — FScopeLock LockOther(&Other.SampleConverterCriticalSection);
310 Записывает в SampleConverter значение Other.SampleConverter
314 Объявляет — FScopeLock LockOther(&Other.InfoCriticalSection);
315 Записывает в Info значение Other.Info
```

<a id="sym-451688"></a>

## FImgMediaFrame::operator =

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 320 · function

```
FImgMediaFrame & FImgMediaFrame::operator =(const FImgMediaFrame & Other)
```

Границы Ctags · строки 320–328

```
322 Если (this != &Other)
324   Вызывает this->~FImgMediaFrame()
325   Операция — new(this) FImgMediaFrame(Other)
327 Возвращает *this
```

<a id="sym-451689"></a>

## FImgMediaFrame::FImgMediaFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 330 · prototype

```
FImgMediaFrame::FImgMediaFrame(FImgMediaFrame && Other)
```

Явное объявление · строки 330–330

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-451690"></a>

## FImgMediaFrame::operator =

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 331 · prototype

```
FImgMediaFrame & FImgMediaFrame::operator =(FImgMediaFrame && Other)
```

Явное объявление · строки 331–331

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-451691"></a>

## FImgMediaFrame::GetSampleConverter

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 349 · function

```
IMediaTextureSampleConverter * FImgMediaFrame::GetSampleConverter()
```

Возвращает результат SampleConverter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает SampleConverter.Get()
```

<a id="sym-451692"></a>

## FImgMediaFrame::GetOrCreateSampleConverter

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 355 · function

```
TSharedPtr<T,ESPMode::ThreadSafe> FImgMediaFrame::GetOrCreateSampleConverter()
```

AST · строки 355–363

```
357 Объявляет — FScopeLock ScopedLock(&SampleConverterCriticalSection);
358 Если (!SampleConverter.IsValid())
360   Записывает в SampleConverter значение MakeShared<T>()
362 Возвращает StaticCastSharedPtr<T>(SampleConverter)
```

<a id="sym-451693"></a>

## FImgMediaFrame::GetInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 366 · function

```
FImgMediaFrameInfo FImgMediaFrame::GetInfo() const
```

AST · строки 366–370

```
368 Объявляет — FScopeLock ScopedLock(&InfoCriticalSection);
369 Возвращает Info
```

<a id="sym-451694"></a>

## FImgMediaFrame::SetInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 373 · function

```
void FImgMediaFrame::SetInfo(FImgMediaFrameInfo InInfo)
```

AST · строки 373–377

```
375 Объявляет — FScopeLock ScopedLock(&InfoCriticalSection);
376 Записывает в Info значение InInfo
```

<a id="sym-451695"></a>

## FImgMediaFrame::GetFrameRate

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 380 · function

```
FFrameRate FImgMediaFrame::GetFrameRate() const
```

AST · строки 380–384

```
382 Объявляет — FScopeLock ScopedLock(&InfoCriticalSection);
383 Возвращает Info.FrameRate
```

<a id="sym-451696"></a>

## FImgMediaFrame::GetDim

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 387 · function

```
FIntPoint FImgMediaFrame::GetDim() const
```

AST · строки 387–391

```
389 Объявляет — FScopeLock ScopedLock(&InfoCriticalSection);
390 Возвращает Info.Dim
```

<a id="sym-451697"></a>

## FImgMediaFrame::IsOutputSrgb

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 394 · function

```
bool FImgMediaFrame::IsOutputSrgb() const
```

AST · строки 394–398

```
396 Объявляет — FScopeLock ScopedLock(&InfoCriticalSection);
397 Возвращает Info.Srgb
```

<a id="sym-451698"></a>

## FImgMediaFrame::GetUncompressedSize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 401 · function

```
SIZE_T FImgMediaFrame::GetUncompressedSize() const
```

AST · строки 401–405

```
403 Объявляет — FScopeLock ScopedLock(&InfoCriticalSection);
404 Возвращает Info.UncompressedSize
```

<a id="sym-451699"></a>

## IImgMediaReader::GetFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 438 · prototype

```
bool IImgMediaReader::GetFrameInfo(const FString & ImagePath,FImgMediaFrameInfo & OutInfo)
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-451700"></a>

## IImgMediaReader::ReadFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 450 · prototype

```
bool IImgMediaReader::ReadFrame(int32 FrameId,const TMap<int32,FMediaTileSelection> & InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame)
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-451701"></a>

## IImgMediaReader::CancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 457 · prototype

```
void IImgMediaReader::CancelFrame(int32 FrameNumber)
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-451702"></a>

## IImgMediaReader::UncancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 463 · prototype

```
void IImgMediaReader::UncancelFrame(int32 FrameNumber)
```

Явное объявление · строки 463–463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-451703"></a>

## IImgMediaReader::PreAllocateMemoryPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 470 · function

```
void IImgMediaReader::PreAllocateMemoryPool(int32 NumFrames,const FImgMediaFrameInfo & FrameInfo)
```

Границы Ctags · строки 470–470

```
470 Пустое тело функции.
```

<a id="sym-451704"></a>

## IImgMediaReader::OnTick

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 477 · function

```
void IImgMediaReader::OnTick()
```

Границы Ctags · строки 477–477

```
477 Пустое тело функции.
```

<a id="sym-451705"></a>

## IImgMediaReader::GetMediaInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 481 · function

```
FVariant IImgMediaReader::GetMediaInfo(FName InfoName) const
```

Возвращает результат FVariant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–481

```
481 Возвращает FVariant()
```

<a id="sym-451706"></a>

## IImgMediaReader::CreateSample

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 491 · prototype

```
TSharedPtr<FImgMediaTextureSample,ESPMode::ThreadSafe> IImgMediaReader::CreateSample()
```

[Разбор связанной реализации](symbols-0452.md#sym-451665)

Комментарий исходника

```
Factory hook: produce the texture sample that the loader will hand to the
media pipeline for this reader. Default returns a plain
FImgMediaTextureSample. Reader subclasses can override to return a
derived sample type that opts into per-reader behavior - e.g. TMV
returns a sample that exposes the sparse-residency create-flags hint
for its intermediate render target.
```

<a id="sym-451707"></a>

## IImgMediaReader::~IImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/IImgMediaReader.h, строка 496 · prototype

```
IImgMediaReader::~IImgMediaReader()
```

Явное объявление · строки 496–496

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451708"></a>

## UE::ImgMedia::FFileAccessUnit::FFileAccessUnit

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 54 · function

```
UE::ImgMedia::FFileAccessUnit::FFileAccessUnit(const FString & InFilename,int32 InFrameId)
```

AST · строки 54–59

```
55 Инициализирует — : FrameId(InFrameId) , Filename(InFilename) , FileReader(IFileManager::Get().CreateFileReader(*InFilename))
58 Пустое тело функции.
```

<a id="sym-451709"></a>

## UE::ImgMedia::FFileAccessUnit::~FFileAccessUnit

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 61 · function

```
UE::ImgMedia::FFileAccessUnit::~FFileAccessUnit()
```

AST · строки 61–67

```
63 Если (FileReader)
65   Вызывает FileReader->Close()
```

<a id="sym-451710"></a>

## UE::ImgMedia::FFileAccessUnit::IsValid

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 69 · function

```
bool UE::ImgMedia::FFileAccessUnit::IsValid() const
```

Возвращает результат FileReader.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FileReader.IsValid()
```

<a id="sym-451711"></a>

## UE::ImgMedia::FFileAccessUnit::Tell

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 75 · function

```
int64 UE::ImgMedia::FFileAccessUnit::Tell() const
```

AST · строки 75–78

```
77 Возвращает FileReader.IsValid() ? FileReader->Tell() : 0
```

<a id="sym-451712"></a>

## UE::ImgMedia::FFileAccessUnit::GetTotalSize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 80 · function

```
int64 UE::ImgMedia::FFileAccessUnit::GetTotalSize() const
```

AST · строки 80–83

```
82 Возвращает FileReader.IsValid() ? FileReader->TotalSize() : 0
```

<a id="sym-451713"></a>

## UE::ImgMedia::FFileAccessUnit::Seek

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 85 · function

```
bool UE::ImgMedia::FFileAccessUnit::Seek(int64 InOffset)
```

AST · строки 85–93

```
87 Если (FileReader.IsValid())
89   Вызывает FileReader->Seek(InOffset)
90   Возвращает !FileReader->IsError()
92 Возвращает false
```

<a id="sym-451714"></a>

## UE::ImgMedia::FFileAccessUnit::Read

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 95 · function

```
int64 UE::ImgMedia::FFileAccessUnit::Read(void * OutBuffer,int64 InSize)
```

AST · строки 95–106

```
97 Если (FileReader.IsValid())
99   Вызывает FileReader->Serialize(OutBuffer, InSize)
100   Если (!FileReader->IsError())
102     Возвращает InSize
105 Возвращает 0
```

<a id="sym-451715"></a>

## UE::ImgMedia::FFileAccessUnit::GetFrameId

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 108 · function

```
int32 UE::ImgMedia::FFileAccessUnit::GetFrameId() const
```

AST · строки 108–111

```
110 Возвращает FrameId
```

<a id="sym-451716"></a>

## UE::ImgMedia::FFileAccessUnit::GetFilename

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 113 · function

```
const FString & UE::ImgMedia::FFileAccessUnit::GetFilename() const
```

Границы Ctags · строки 113–116

```
115 Возвращает Filename
```

<a id="sym-451717"></a>

## UE::ImgMedia::FFileAccessUnit::GetUnderlyingArchive

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 118 · function

```
FArchive * UE::ImgMedia::FFileAccessUnit::GetUnderlyingArchive() const
```

Возвращает результат FileReader.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FileReader.Get()
```

<a id="sym-451718"></a>

## UE::ImgMedia::FContainerFileAccessUnit::FContainerFileAccessUnit

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 142 · function

```
UE::ImgMedia::FContainerFileAccessUnit::FContainerFileAccessUnit(const FString & InContainerPath,int64 InBaseOffset,int64 InSampleSize,int32 InFrameId)
```

AST · строки 142–153

```
143 Инициализирует — : FrameId(InFrameId) , Filename(InContainerPath) , BaseOffset(InBaseOffset) , SampleSize(InSampleSize) , FileReader(IFileManager::Get().CreateFileReader(*InContainerPath))
149 Если (FileReader)
151   Вызывает FileReader->Seek(BaseOffset)
```

<a id="sym-451719"></a>

## UE::ImgMedia::FContainerFileAccessUnit::~FContainerFileAccessUnit

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 155 · function

```
UE::ImgMedia::FContainerFileAccessUnit::~FContainerFileAccessUnit()
```

AST · строки 155–161

```
157 Если (FileReader)
159   Вызывает FileReader->Close()
```

<a id="sym-451720"></a>

## UE::ImgMedia::FContainerFileAccessUnit::IsValid

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 163 · function

```
bool UE::ImgMedia::FContainerFileAccessUnit::IsValid() const
```

AST · строки 163–166

```
165 Возвращает FileReader.IsValid() && SampleSize > 0
```

<a id="sym-451721"></a>

## UE::ImgMedia::FContainerFileAccessUnit::Tell

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 169 · function

```
int64 UE::ImgMedia::FContainerFileAccessUnit::Tell() const
```

AST · строки 169–172

```
171 Возвращает FileReader.IsValid() ? FileReader->Tell() - BaseOffset : 0
```

<a id="sym-451722"></a>

## UE::ImgMedia::FContainerFileAccessUnit::GetTotalSize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 174 · function

```
int64 UE::ImgMedia::FContainerFileAccessUnit::GetTotalSize() const
```

AST · строки 174–177

```
176 Возвращает SampleSize
```

<a id="sym-451723"></a>

## UE::ImgMedia::FContainerFileAccessUnit::Seek

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 179 · function

```
bool UE::ImgMedia::FContainerFileAccessUnit::Seek(int64 InOffset)
```

AST · строки 179–187

```
181 Если (FileReader.IsValid())
183   Вызывает FileReader->Seek(BaseOffset + InOffset)
184   Возвращает !FileReader->IsError()
186 Возвращает false
```

<a id="sym-451724"></a>

## UE::ImgMedia::FContainerFileAccessUnit::Read

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 189 · function

```
int64 UE::ImgMedia::FContainerFileAccessUnit::Read(void * OutBuffer,int64 InSize)
```

AST · строки 189–208

```
191 Если (FileReader.IsValid())
194   Объявляет — const int64 CurrentRelative = FileReader->Tell() - BaseOffset;
195   Объявляет — const int64 Remaining = SampleSize - CurrentRelative;
196   Объявляет — const int64 ReadSize = FMath::Min(InSize, Remaining);
197   Если (ReadSize <= 0)
199     Возвращает 0
201   Вызывает FileReader->Serialize(OutBuffer, ReadSize)
202   Если (!FileReader->IsError())
204     Возвращает ReadSize
207 Возвращает 0
```

<a id="sym-451725"></a>

## UE::ImgMedia::FContainerFileAccessUnit::GetFrameId

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 210 · function

```
int32 UE::ImgMedia::FContainerFileAccessUnit::GetFrameId() const
```

AST · строки 210–213

```
212 Возвращает FrameId
```

<a id="sym-451726"></a>

## UE::ImgMedia::FContainerFileAccessUnit::GetFilename

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 215 · function

```
const FString & UE::ImgMedia::FContainerFileAccessUnit::GetFilename() const
```

Границы Ctags · строки 215–218

```
217 Возвращает Filename
```

<a id="sym-451727"></a>

## UE::ImgMedia::FContainerFileAccessUnit::GetUnderlyingArchive

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 220 · function

```
FArchive * UE::ImgMedia::FContainerFileAccessUnit::GetUnderlyingArchive() const
```

Возвращает результат FileReader.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает FileReader.Get()
```

<a id="sym-451728"></a>

## UE::ImgMedia::TTmvReaderObjectPool::FHandle::~FHandle

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 245 · function

```
UE::ImgMedia::TTmvReaderObjectPool::FHandle::~FHandle()
```

AST · строки 245–251

```
247 Если (TSharedPtr<TTmvReaderObjectPool> Pool = PoolWeak.Pin())
249   Вызывает Pool->Release(ReaderObject)
```

<a id="sym-451729"></a>

## UE::ImgMedia::TTmvReaderObjectPool::FHandle::IsValid

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 253 · function

```
bool UE::ImgMedia::TTmvReaderObjectPool::FHandle::IsValid() const
```

Возвращает результат ReaderObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает ReaderObject.IsValid()
```

<a id="sym-451730"></a>

## UE::ImgMedia::TTmvReaderObjectPool::FHandle::operator ->

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 258 · function

```
T * UE::ImgMedia::TTmvReaderObjectPool::FHandle::operator ->() const
```

Возвращает результат ReaderObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает ReaderObject.Get()
```

<a id="sym-451731"></a>

## UE::ImgMedia::TTmvReaderObjectPool::Acquire

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 274 · function

```
FHandle UE::ImgMedia::TTmvReaderObjectPool::Acquire(TFunction<TSharedPtr<T> ()> InAllocatorFunc)
```

AST · строки 274–292

```
276 Объявляет — TUniqueLock<FMutex> Lock(FreeObjectsMutex);
278 Объявляет — FHandle Handle;
279 Если (!FreeObjects.IsEmpty())
281   Записывает в Handle.ReaderObject значение FreeObjects.Top()
282   Вызывает FreeObjects.Pop()
285 Если (!Handle.ReaderObject)
287   Записывает в Handle.ReaderObject значение InAllocatorFunc()
290 Записывает в Handle.PoolWeak значение this->AsWeak()
291 Возвращает Handle
```

<a id="sym-451732"></a>

## UE::ImgMedia::TTmvReaderObjectPool::Release

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 295 · function

```
void UE::ImgMedia::TTmvReaderObjectPool::Release(const TSharedPtr<T> & InObject)
```

AST · строки 295–299

```
297 Объявляет — TUniqueLock<FMutex> Lock(FreeObjectsMutex);
298 Вызывает FreeObjects.Add(InObject)
```

<a id="sym-451733"></a>

## UE::ImgMedia::FTmvDecoderPool::AcquireDecoder

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 316 · function

```
FHandle UE::ImgMedia::FTmvDecoderPool::AcquireDecoder(ITmvMediaDecoderFactory & InFactory)
```

AST · строки 316–322

```
318 Возвращает Acquire([&InFactory]() { return InFactory.CreateDecoder(TEXT(""), {}); })
```

<a id="sym-451734"></a>

## UE::ImgMedia::FTmvDecoderPool::AcquireDecoder::__anon4ef8f2f40102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 319 · function

```
UE::ImgMedia::FTmvDecoderPool::AcquireDecoder::__anon4ef8f2f40102()
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [&InFactory]
320 Возвращает InFactory.CreateDecoder(TEXT(""), {})
```

<a id="sym-451735"></a>

## UE::ImgMedia::FTmvParserPool::AcquireParser

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 331 · function

```
FHandle UE::ImgMedia::FTmvParserPool::AcquireParser(ITmvMediaDecoderFactory & InFactory)
```

AST · строки 331–337

```
333 Возвращает Acquire([&InFactory]() { return InFactory.CreateParser(TEXT(""), {}); })
```

<a id="sym-451736"></a>

## UE::ImgMedia::FTmvParserPool::AcquireParser::__anon4ef8f2f40202

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 334 · function

```
UE::ImgMedia::FTmvParserPool::AcquireParser::__anon4ef8f2f40202()
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [&InFactory]
335 Возвращает InFactory.CreateParser(TEXT(""), {})
```

<a id="sym-451737"></a>

## UE::ImgMedia::CalculateMemorySizeInBytes

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 341 · function

```
SIZE_T UE::ImgMedia::CalculateMemorySizeInBytes(const TArray<FTmvMediaFrameMipInfo> & InMipInfos)
```

AST · строки 341–349

```
343 Объявляет — SIZE_T TotalSize = 0;
344 Перебор — for (const FTmvMediaFrameMipInfo& MipInfo : InMipInfos)
346   Обновляет TotalSize операцией += с MipInfo.GetMemorySizeInBytes()
348 Возвращает TotalSize
```

<a id="sym-451738"></a>

## UE::ImgMedia::FillFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 351 · function

```
void UE::ImgMedia::FillFrameInfo(const ITmvMediaDecoderFactory & InDecoderFactory,const TArray<FTmvMediaFrameMipInfo> & InMipInfos,const FTmvMediaDemuxerTrackInfo * InVideoTrackInfo,FImgMediaFrameInfo & OutInfo)
```

AST · строки 351–387

```
357 Записывает в OutInfo.CompressionName значение InDecoderFactory.GetName()
358 Записывает в OutInfo.Dim значение FIntPoint(InMipInfos[0].Width, InMipInfos[0].Height)
359 Записывает в OutInfo.NumMipLevels значение InMipInfos.Num()
360 Записывает в OutInfo.UncompressedSize значение CalculateMemorySizeInBytes(InMipInfos)
361 Записывает в OutInfo.FormatName значение "TMV"
362 Если (InVideoTrackInfo)
364   Если (InVideoTrackInfo->ConstantSampleDuration > 0 && InVideoTrackInfo->Timescale > 0)
366     Записывает в OutInfo.FrameRate значение FFrameRate(InVideoTrackInfo->Timescale, InVideoTrackInfo->ConstantSampleDuration)
368   Иначе
368     Если (InVideoTrackInfo->NumSamples > 0 && InVideoTrackInfo->Duration > 0)
371       Записывает в OutInfo.FrameRate значение FFrameRate( static_cast<int32>(static_cast<int64>(InVideoTrackInfo->NumSamples) * InVideoTrackInfo->Timescale / InVideoTrackInfo->Duration), 1)
376 Иначе
378   Записывает в OutInfo.FrameRate значение GetDefault<UImgMediaSettings>()->DefaultFrameRate
380 Записывает в OutInfo.Srgb значение true
381 Записывает в OutInfo.NumChannels значение InMipInfos[0].NumComponents
382 Записывает в OutInfo.NumBytesPerPixel значение OutInfo.NumChannels * 2
383 Записывает в OutInfo.bHasTiles значение InMipInfos[0].NumTiles.X * InMipInfos[0].NumTiles.Y > 1
384 Записывает в OutInfo.TileDimensions значение FIntPoint(InMipInfos[0].TileWidth, InMipInfos[0].TileHeight)
385 Записывает в OutInfo.NumTiles значение InMipInfos[0].NumTiles
386 Записывает в OutInfo.TileBorder значение 0
```

<a id="sym-451739"></a>

## UE::ImgMedia::ExpandTileRegionsToSet

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 397 · function

```
void UE::ImgMedia::ExpandTileRegionsToSet(const TArray<FIntRect> & InRegions,TSet<FIntPoint> & OutSet)
```

AST · строки 397–409

```
399 Перебор — for (const FIntRect& R : InRegions)
401   Цикл — for (int32 Y = R.Min.Y; Y < R.Max.Y; ++Y)
403     Цикл — for (int32 X = R.Min.X; X < R.Max.X; ++X)
405       Вызывает OutSet.Add(FIntPoint(X, Y))
```

<a id="sym-451740"></a>

## UE::ImgMedia::TmvSetupMipRequest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 412 · function

```
ETmvSetupResult UE::ImgMedia::TmvSetupMipRequest(const int32 InCurrentMipLevel,bool bInVisibleTilesOnly,const FMediaTileSelection & InCurrentTileSelection,const TSharedPtr<FImgMediaFrame> & OutFrame,const TSharedPtr<FTmvMediaTextureSampleConverter> & InSampleConverter,FTmvMediaFrameMipBufferPool & InConverterBufferPool,const FTmvMediaFrameMipInfo & InTmvMipInfo,FTmvMediaDecoderMipRequest & OutMipRequest)
```

AST · строки 412–580

```
425 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TmvImgMediaReader.SetupMip %d"), InCurrentMipLevel))
427 Записывает в OutMipRequest.MipInfo значение InTmvMipInfo
428 Записывает в OutMipRequest.MipBuffer значение InSampleConverter->GetOrCreateMipLevelBuffer( InCurrentMipLevel, [&InConverterBufferPool, &InTmvMipInfo]() -> FTmvMediaFrameMipBufferHandle { return InConverterBufferPool.AcquireBuffer(InTmvMipInfo); } )
437 Если (!OutMipRequest.MipBuffer.IsValid())
439   Возвращает ETmvSetupResult::Fail
442 Объявляет — ETmvSetupResult SetupResult;
444 Если (bInVisibleTilesOnly)
457   Если (OutMipRequest.MipBuffer->IsAllocatedVirtualized())
459     Объявляет — FTmvMediaTileResidency& Residency = *OutMipRequest.MipBuffer->GetResidency();
460     Объявляет — FTmvSharedTileSession Session(*OutMipRequest.MipBuffer);
461     Объявляет — const TArray<FIntRect> FullVisible = InCurrentTileSelection.GetVisibleRegions();
464     Объявляет — int32 VisibleCount = 0;
465     Перебор — for (const FIntRect& R : FullVisible)
467       Обновляет VisibleCount операцией += с FMath::Max(0, R.Max.X - R.Min.X) * FMath::Max(0, R.Max.Y - R.Min.Y)
470     Вызывает Session.EnsureCapacityFor(VisibleCount)
475     Объявляет — const bool bMightEvictLocal = !Residency.IsShared() && (VisibleCount > Residency.Capacity);
476     Объявляет — TSet<FIntPoint> VisibleSet;
477     Если (Residency.IsShared() || bMightEvictLocal)
479       Вызывает VisibleSet.Reserve(VisibleCount)
480       Вызывает ExpandTileRegionsToSet(FullVisible, VisibleSet)
483     Вызывает Session.PublishVisibility(VisibleSet)
485     Объявляет — TArray<FIntPoint> CoordsToDecode;
486     Объявляет — TArray<int32> DstSlots;
487     Объявляет — TArray<FIntRect> DecodedRects;
488     Вызывает CoordsToDecode.Reserve(VisibleCount)
489     Вызывает DstSlots.Reserve(VisibleCount)
490     Вызывает DecodedRects.Reserve(VisibleCount)
491     Объявляет — int32 NumOverflowed = 0;
493     Перебор — for (const FIntRect& R : FullVisible)
495       Цикл — for (int32 Y = R.Min.Y; Y < R.Max.Y; ++Y)
497         Цикл — for (int32 X = R.Min.X; X < R.Max.X; ++X)
499           Объявляет — const FIntPoint Tile(X, Y);
501           Объявляет — const FTmvSharedTileSession::FSlotResolution Resolution = Session.ResolveSlot(Tile, VisibleSet);
502           Если (Resolution.Result == FTmvSharedTileSession::ESlotResult::AlreadyResident)
504             Переходит к следующей итерации — continue;
506           Если (Resolution.Result == FTmvSharedTileSession::ESlotResult::Overflowed)
511             Операция — ++NumOverflowed
512             Если (NumOverflowed == 1)
514               Вызывает UE_LOGF(LogImgMedia, Warning, "TmvSetupMipRequest mip=%d: AllocateSlot returned INDEX_NONE even after blocking-grow retries. Tile (%d,%d) skipped.", InCurrentMipLevel, Tile.X, Tile.Y)
518             Переходит к следующей итерации — continue;
521           Вызывает CoordsToDecode.Add(Tile)
522           Вызывает DstSlots.Add(Resolution.Slot)
523           Вызывает DecodedRects.Add(FIntRect(Tile, Tile + FIntPoint(1, 1)))
530     Вызывает OutMipRequest.MipBuffer->SetPendingDecodeOverflowCount(NumOverflowed)
532     Если (CoordsToDecode.IsEmpty() && InCurrentTileSelection.IsAnyVisible())
536       Записывает в SetupResult значение ETmvSetupResult::Skipped
538     Иначе
542       Вызывает OutMipRequest.MipBuffer->SetPendingDecodeRouting(MoveTemp(CoordsToDecode), MoveTemp(DstSlots))
543       Записывает в OutMipRequest.TileRegions значение MoveTemp(DecodedRects)
544       Записывает в SetupResult значение ETmvSetupResult::Success
546     Возвращает SetupResult
551   Объявляет — TArray<FIntRect> TileRegionsToRead;
553   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ApvReaderGpu.CalculateRegions)
555   Если (!OutFrame->MipTilesPresent.GetVisibleRegions(InCurrentMipLevel, InCurrentTileSelection, TileRegionsToRead))
557     Записывает в TileRegionsToRead значение InCurrentTileSelection.GetVisibleRegions()
561   Если (TileRegionsToRead.IsEmpty() && InCurrentTileSelection.IsAnyVisible())
564     Записывает в SetupResult значение ETmvSetupResult::Skipped
566   Иначе
568     Записывает в OutMipRequest.TileRegions значение MoveTemp(TileRegionsToRead)
569     Записывает в SetupResult значение ETmvSetupResult::Success
572 Иначе
575   Объявляет — const FIntRect FullFrameTileRegion(FIntPoint(0,0), InTmvMipInfo.NumTiles);
576   Вызывает OutMipRequest.TileRegions.Add(FullFrameTileRegion)
577   Записывает в SetupResult значение ETmvSetupResult::Success
579 Возвращает SetupResult
```

<a id="sym-451741"></a>

## UE::ImgMedia::TmvSetupMipRequest::__anon4ef8f2f40302

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 431 · function

```
FTmvMediaFrameMipBufferHandle UE::ImgMedia::TmvSetupMipRequest::__anon4ef8f2f40302()
```

Лямбда AST · строки 431–433

```
430 Захват лямбды — [&InConverterBufferPool, &InTmvMipInfo]
432 Возвращает InConverterBufferPool.AcquireBuffer(InTmvMipInfo)
```

<a id="sym-451742"></a>

## UE::ImgMedia::UpdateTmvConverterViewports

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 585 · function

```
void UE::ImgMedia::UpdateTmvConverterViewports(const FTmvMediaTextureSampleConverterParameters & InConverterParams,const TSharedPtr<FTmvMediaTextureSampleConverter> & InSampleConverter,const TSharedPtr<FImgMediaFrame> & OutFrame,TSortedMap<int32,TArray<FIntRect>> & OutViewports)
```

AST · строки 585–644

```
591 Объявляет — FScopeLock Lock(&OutFrame->MipTilesPresent.CriticalSection);
604 Перебор — for (const TPair<int32, FMediaTileSelection>& TilesPerMip : OutFrame->MipTilesPresent.GetDataUnsafe())
606   Объявляет — const FMediaTileSelection& CurrentTileSelection = TilesPerMip.Value;
607   Объявляет — const int32 CurrentMipLevel = TilesPerMip.Key;
610   Если (!InSampleConverter->HasMipLevelBuffer(CurrentMipLevel))
612     Переходит к следующей итерации — continue;
615   Объявляет — const int32 MipLevelDiv = 1 << CurrentMipLevel;
616   Объявляет — FIntPoint CurrentMipDim = (InConverterParams.FullResolution / MipLevelDiv).ComponentMax(FIntPoint(1,1));
617   Объявляет — const FIntRect FullFrameViewport(FIntPoint::ZeroValue, CurrentMipDim);
620   Объявляет — const TArray<FIntRect> VisibleRegions = CurrentTileSelection.GetVisibleRegions();
622   Если (!VisibleRegions.IsEmpty())
624     Объявляет — TArray<FIntRect>& Viewports = OutViewports.Add(CurrentMipLevel);
626     Если (InConverterParams.bHasTiles)
628       Перебор — for (const FIntRect& TileRegion : VisibleRegions)
630         Объявляет — FIntRect Viewport;
631         Записывает в Viewport.Min значение FIntPoint(InConverterParams.TileDimWithBorders.X * TileRegion.Min.X, InConverterParams.TileDimWithBorders.Y * TileRegion.Min.Y)
632         Записывает в Viewport.Max значение FIntPoint(InConverterParams.TileDimWithBorders.X * TileRegion.Max.X, InConverterParams.TileDimWithBorders.Y * TileRegion.Max.Y)
633         Вызывает Viewport.Clip(FullFrameViewport)
634         Вызывает Viewports.Add(Viewport)
637     Иначе
640       Вызывает Viewports.Add(FullFrameViewport)
```

<a id="sym-451743"></a>

## UE::ImgMedia::GetTileInfoForMipLevel

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 646 · function

```
TConstArrayView<FTmvMediaShaderTileDesc> UE::ImgMedia::GetTileInfoForMipLevel(const FTmvMediaTextureSampleConverterParameters & InConverterParams,int32 InMipLevel)
```

AST · строки 646–654

```
648 Если (InConverterParams.TileInfoPerMipLevel.IsValidIndex(InMipLevel))
650   Возвращает InConverterParams.TileInfoPerMipLevel[InMipLevel]
653 Возвращает TConstArrayView<FTmvMediaShaderTileDesc>()
```

<a id="sym-451744"></a>

## UE::ImgMedia::CreateContainerReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 660 · function

```
TSharedPtr<FTmvImgMediaReader> UE::ImgMedia::CreateContainerReader(const TSharedRef<FImgMediaLoader> & InLoader,const FString & InMediaFilePath,const FString & InExtension,ITmvMediaModule & InTmvModule)
```

AST · строки 660–718

```
667 Объявляет — const TSharedPtr<ITmvMediaDemuxerFactory, ESPMode::ThreadSafe> DemuxerFactory = InTmvModule.FindDemuxerFactoryForExtension(InExtension);
668 Если (!DemuxerFactory.IsValid())
670   Возвращает nullptr
674 Объявляет — const TSharedPtr<ITmvMediaDemuxer, ESPMode::ThreadSafe> Demuxer = DemuxerFactory->CreateDemuxer();
675 Если (!Demuxer.IsValid())
677   Возвращает nullptr
680 Если (Demuxer->OpenFile(InMediaFilePath) != ETmvMediaContainerResult::Success)
682   Вызывает UE_LOGF(LogImgMedia, Warning, "FTmvImgMediaReader::CreateReader: Failed to open container: %ls", *Demuxer->GetLastError())
683   Возвращает nullptr
687 Объявляет — int32 VideoTrackIndex = INDEX_NONE;
688 Объявляет — FTmvMediaDemuxerTrackInfo VideoTrackInfo;
689 Цикл — for (int32 i = 0; i < Demuxer->GetTrackCount(); ++i)
691   Объявляет — FTmvMediaDemuxerTrackInfo Info;
692   Если (Demuxer->GetTrackInfo(i, Info) == ETmvMediaContainerResult::Success && Info.TrackType == ETmvMediaTrackType::Video)
694     Записывает в VideoTrackIndex значение i
695     Записывает в VideoTrackInfo значение Info
696     Выходит из ближайшего цикла или switch — break;
700 Если (VideoTrackIndex == INDEX_NONE)
702   Вызывает UE_LOGF(LogImgMedia, Warning, "FTmvImgMediaReader::CreateReader: No video track found in container \"%ls\".", *InMediaFilePath)
703   Вызывает Demuxer->Close()
704   Возвращает nullptr
708 Объявляет — const FString CodecFormat = UE::TmvMedia::Utils::FourCCToString(VideoTrackInfo.SampleEntryFormat);
710 Объявляет — TSharedPtr<ITmvMediaDecoderFactory, ESPMode::ThreadSafe> DecoderFactory = InTmvModule.GetBestDecoderFactoryForFormat(CodecFormat, {});
711 Если (!DecoderFactory.IsValid())
713   Вызывает UE_LOGF(LogImgMedia, Warning, "FTmvImgMediaReader::CreateReader: No decoder factory for codec '%ls'.", *CodecFormat)
714   Вызывает Demuxer->Close()
715   Возвращает nullptr
717 Возвращает MakeShared<FTmvContainerImgMediaReader>(InLoader, DecoderFactory.ToSharedRef(), Demuxer, VideoTrackIndex, InMediaFilePath)
```

<a id="sym-451745"></a>

## FTmvImgMediaReader::FTmvImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 725 · function

```
FTmvImgMediaReader::FTmvImgMediaReader(const TSharedRef<FImgMediaLoader> & InLoader,const TSharedRef<ITmvMediaDecoderFactory> & InDecoderFactory)
```

AST · строки 725–733

```
726 Инициализирует — : LoaderWeak(InLoader) , DecoderFactory(InDecoderFactory)
729 Объявляет — using namespace UE::ImgMedia;
730 Записывает в DecoderPool значение MakeShared<FTmvDecoderPool>()
731 Записывает в ParserPool значение MakeShared<FTmvParserPool>()
732 Записывает в FrameMipBufferPool значение MakeShared<FTmvMediaFrameMipBufferPool>()
```

<a id="sym-451746"></a>

## FTmvImgMediaReader::~FTmvImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 735 · prototype

```
FTmvImgMediaReader::~FTmvImgMediaReader()
```

Явное объявление · строки 735–735

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451747"></a>

## FTmvImgMediaReader::GetSupportedImageFileExtensions

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 737 · function

```
TArray<FString> FTmvImgMediaReader::GetSupportedImageFileExtensions()
```

AST · строки 737–752

```
739 Объявляет — TArray<FString> OutExtensions;
742 Объявляет — TArray<TWeakPtr<ITmvMediaDecoderFactory, ESPMode::ThreadSafe>> DecoderFactories;
743 Вызывает ITmvMediaModule::GetOrLoad().GetDecoderFactories(DecoderFactories)
744 Перебор — for (const TWeakPtr<ITmvMediaDecoderFactory>& FactoryWeak : DecoderFactories)
746   Если (TSharedPtr<ITmvMediaDecoderFactory> Factory = FactoryWeak.Pin())
748     Вызывает OutExtensions.Append(Factory->GetSupportedFileExtensions())
751 Возвращает OutExtensions
```

<a id="sym-451748"></a>

## FTmvImgMediaReader::GetSupportedContainerFileExtensions

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 754 · function

```
TArray<FString> FTmvImgMediaReader::GetSupportedContainerFileExtensions()
```

AST · строки 754–769

```
756 Объявляет — TArray<FString> OutExtensions;
759 Объявляет — TArray<TWeakPtr<ITmvMediaDemuxerFactory, ESPMode::ThreadSafe>> DemuxerFactories;
760 Вызывает ITmvMediaModule::GetOrLoad().GetDemuxerFactories(DemuxerFactories)
761 Перебор — for (const TWeakPtr<ITmvMediaDemuxerFactory>& FactoryWeak : DemuxerFactories)
763   Если (TSharedPtr<ITmvMediaDemuxerFactory> Factory = FactoryWeak.Pin())
765     Вызывает OutExtensions.Append(Factory->GetSupportedContainerFormats())
768 Возвращает OutExtensions
```

<a id="sym-451749"></a>

## FTmvImgMediaReader::IsImageFileExtensionSupported

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 771 · function

```
bool FTmvImgMediaReader::IsImageFileExtensionSupported(const FString & InExtension)
```

AST · строки 771–787

```
774 Объявляет — TArray<TWeakPtr<ITmvMediaDecoderFactory, ESPMode::ThreadSafe>> DecoderFactories;
775 Вызывает ITmvMediaModule::GetOrLoad().GetDecoderFactories(DecoderFactories)
776 Перебор — for (const TWeakPtr<ITmvMediaDecoderFactory>& FactoryWeak : DecoderFactories)
778   Если (TSharedPtr<ITmvMediaDecoderFactory> Factory = FactoryWeak.Pin())
780     Если (Factory->SupportsFormat(InExtension, {}))
782       Возвращает true
786 Возвращает false
```

<a id="sym-451750"></a>

## FTmvImgMediaReader::IsContainerFileExtensionSupported

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 789 · function

```
bool FTmvImgMediaReader::IsContainerFileExtensionSupported(const FString & InExtension)
```

AST · строки 789–793

```
792 Возвращает ITmvMediaModule::GetOrLoad().FindDemuxerFactoryForExtension(InExtension).IsValid()
```

<a id="sym-451751"></a>

## FTmvImgMediaReader::CreateSample

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 795 · function

```
TSharedPtr<FImgMediaTextureSample,ESPMode::ThreadSafe> FTmvImgMediaReader::CreateSample()
```

AST · строки 795–798

```
797 Возвращает MakeShared<FTmvImgMediaTextureSample, ESPMode::ThreadSafe>()
```

<a id="sym-451752"></a>

## FTmvImgMediaReader::CreateReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 800 · function

```
TSharedPtr<FTmvImgMediaReader> FTmvImgMediaReader::CreateReader(const TSharedRef<FImgMediaLoader> & InLoader,const FString & InMediaFilePath)
```

AST · строки 800–819

```
802 Объявляет — const FString Extension = FPaths::GetExtension(InMediaFilePath);
804 Объявляет — ITmvMediaModule& TmvModule = ITmvMediaModule::GetOrLoad();
806 Объявляет — TSharedPtr<FTmvImgMediaReader> ContainerReader = UE::ImgMedia::CreateContainerReader(InLoader, InMediaFilePath, Extension, TmvModule);
807 Если (ContainerReader.IsValid())
809   Возвращает ContainerReader
813 Объявляет — TSharedPtr<ITmvMediaDecoderFactory, ESPMode::ThreadSafe> Factory = TmvModule.GetBestDecoderFactoryForFormat(Extension, {});
814 Если (Factory.IsValid())
816   Возвращает MakeShared<FTmvFileSequenceImgMediaReader>(InLoader, Factory.ToSharedRef())
818 Возвращает nullptr
```

<a id="sym-451753"></a>

## FTmvImgMediaReader::GetFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 821 · function

```
bool FTmvImgMediaReader::GetFrameInfo(const FString & InImagePath,FImgMediaFrameInfo & OutInfo)
```

AST · строки 821–850

```
823 Вызывает check(ParserPool)
825 Объявляет — TUniquePtr<ITmvMediaDecoderAccessUnit> AccessUnit = CreateAccessUnit(0);
826 Если (!AccessUnit)
828   Вызывает UE_LOGF(LogImgMedia, Verbose, "FTmvImgMediaReader: Failed to create access unit for frame info")
829   Возвращает false
832 Объявляет — using namespace UE::ImgMedia;
834 Объявляет — TArray<FTmvMediaFrameMipInfo> MipInfos;
836 Объявляет — FTmvParserPool::FHandle ParserHandle = ParserPool->AcquireParser(*DecoderFactory);
837 Если (ParserHandle->ParseMipInfos(*AccessUnit, MipInfos) != ETmvMediaDecoderResult::Success)
839   Возвращает false
841 Если (MipInfos.Num() == 0)
843   Возвращает false
847 Вызывает FillFrameInfo(*DecoderFactory, MipInfos, GetVideoTrackInfo(), OutInfo)
849 Возвращает true
```

<a id="sym-451754"></a>

## FTmvImgMediaReader::CancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 852 · function

```
void FTmvImgMediaReader::CancelFrame(int32 InFrameNumber)
```

AST · строки 852–857

```
854 Вызывает UE_LOGF(LogImgMedia, Verbose, "TmvImgMediaReader %p: canceling frame %d.", this, InFrameNumber)
855 Объявляет — UE::TUniqueLock<UE::FMutex> Lock(CancelGenerationsMutex);
856 Операция — ++CancelGenerations.FindOrAdd(InFrameNumber)
```

<a id="sym-451755"></a>

## FTmvImgMediaReader::UncancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 859 · function

```
void FTmvImgMediaReader::UncancelFrame(int32 InFrameNumber)
```

AST · строки 859–864

```
860 Пустое тело функции.
```

<a id="sym-451756"></a>

## FTmvImgMediaReader::GetCancelGeneration

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 866 · function

```
uint32 FTmvImgMediaReader::GetCancelGeneration(int32 InFrameId) const
```

AST · строки 866–871

```
868 Объявляет — UE::TUniqueLock<UE::FMutex> Lock(CancelGenerationsMutex);
869 Объявляет — const uint32* const Generation = CancelGenerations.Find(InFrameId);
870 Возвращает Generation ? *Generation : 0
```

<a id="sym-451757"></a>

## FTmvImgMediaReader::AcquireFrameReadLock

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 873 · function

```
TSharedRef<FTmvImgMediaReader::FFrameReadLock> FTmvImgMediaReader::AcquireFrameReadLock(const FImgMediaFrame * InFrame,int32 InFrameId)
```

AST · строки 873–897

```
875 Объявляет — TSharedPtr<FFrameReadLock> Lock;
876 Объявляет — bool bIsContended = false;
878 Объявляет — UE::TUniqueLock<UE::FMutex> RegistryLock(FrameReadLocksMutex);
879 Если (const TSharedRef<FFrameReadLock>* const Existing = FrameReadLocks.Find(InFrame))
881   Записывает в Lock значение *Existing
883 Иначе
885   Записывает в Lock значение FrameReadLocks.Add(InFrame, MakeShared<FFrameReadLock>())
887 Записывает в bIsContended значение Lock->NumUsers > 0
888 Операция — ++Lock->NumUsers
891 Вызывает UE_CLOGF(bIsContended, LogImgMedia, Verbose, "TmvImgMediaReader %p: frame %d is already being read into FImgMediaFrame %p; waiting for that read to finish.", this, InFrameId, InFrame)
895 Вызывает Lock->Mutex.Lock()
896 Возвращает Lock.ToSharedRef()
```

<a id="sym-451758"></a>

## FTmvImgMediaReader::ReleaseFrameReadLock

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 899 · function

```
void FTmvImgMediaReader::ReleaseFrameReadLock(const FImgMediaFrame * InFrame,const TSharedRef<FFrameReadLock> & InLock)
```

AST · строки 899–908

```
901 Вызывает InLock->Mutex.Unlock()
903 Объявляет — UE::TUniqueLock<UE::FMutex> RegistryLock(FrameReadLocksMutex);
904 Если (--InLock->NumUsers == 0)
906   Вызывает FrameReadLocks.Remove(InFrame)
```

<a id="sym-451759"></a>

## FTmvImgMediaReader::ReadFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 910 · function

```
bool FTmvImgMediaReader::ReadFrame(int32 InFrameId,const TMap<int32,FMediaTileSelection> & InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame)
```

AST с фрагментами · строки 910–1334

```
912 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("TmvImgMedia.ReadFrame %d"), InFrameId))
914 Объявляет — const double ReadFrameStartT = FPlatformTime::Seconds();
915 Объявляет — bool bSuccess = false;
916 Операция — ON_SCOPE_EXIT { const double ReadFrameMs = (FPlatformTime::Seconds() - ReadFrameStartT) * 1000.0
919 Если (ReadFrameMs > 1000.0)
921   Вызывает UE_LOGF(LogImgMedia, Warning, "TmvImgMediaReader: SLOW ReadFrame frame=%d took %.0f ms (success=%d).", InFrameId, ReadFrameMs, (int32)bSuccess)
```

<a id="sym-451760"></a>

## FTmvImgMediaReader::ReadFrame::__anon4ef8f2f40402

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 952 · function

```
bool FTmvImgMediaReader::ReadFrame::__anon4ef8f2f40402(const TCHAR* InStage)
```

Лямбда AST · строки 952–962

```
951 Захват лямбды — [this, InFrameId, CancelGenerationOnEntry, ReadFrameStartT]
953 Если (GTmvReaderHonorFrameCancellation == 0 || GetCancelGeneration(InFrameId) == CancelGenerationOnEntry)
955   Возвращает false
958 Вызывает UE_LOGF(LogImgMedia, Verbose, "TmvImgMediaReader: abandoning frame %d at %ls after %.0f ms.", InFrameId, InStage, (FPlatformTime::Seconds() - ReadFrameStartT) * 1000.0)
961 Возвращает true
```

<a id="sym-451761"></a>

## FTmvImgMediaReader::ReadFrame::__anon4ef8f2f40502

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 1019 · function

```
FTmvImgMediaReader::ReadFrame::__anon4ef8f2f40502(const FTmvMediaFrameMipInfo& M)
```

Лямбда AST · строки 1019–1021

```
1018 Захват лямбды — []
1020 Возвращает M.Layout == ETmvMediaFrameBufferLayout::Tiled
```

<a id="sym-451762"></a>

## FTmvImgMediaReader::ReadFrame::__anon4ef8f2f40602

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 1135 · function

```
FTmvImgMediaReader::ReadFrame::__anon4ef8f2f40602(const FTmvMediaFrameMipInfo& InMipInfo)
```

Лямбда AST · строки 1135–1137

```
1134 Захват лямбды — [CurrentMipLevel]
1136 Возвращает CurrentMipLevel == InMipInfo.MipLevel
```

<a id="sym-451763"></a>

## FTmvFileSequenceImgMediaReader::FTmvFileSequenceImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 1340 · function

```
FTmvFileSequenceImgMediaReader::FTmvFileSequenceImgMediaReader(const TSharedRef<FImgMediaLoader> & InLoader,const TSharedRef<ITmvMediaDecoderFactory> & InDecoderFactory)
```

AST · строки 1340–1343

```
1341 Инициализирует — : FTmvImgMediaReader(InLoader, InDecoderFactory)
1342 Пустое тело функции.
```

<a id="sym-451764"></a>

## FTmvFileSequenceImgMediaReader::CreateAccessUnit

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 1345 · function

```
TUniquePtr<ITmvMediaDecoderAccessUnit> FTmvFileSequenceImgMediaReader::CreateAccessUnit(int32 InFrameId)
```

AST · строки 1345–1361

```
1347 Объявляет — const TSharedPtr<FImgMediaLoader, ESPMode::ThreadSafe> Loader = LoaderWeak.Pin();
1348 Если (!Loader.IsValid())
1350   Возвращает nullptr
1353 Объявляет — const FString& ImagePath = Loader->GetImagePath(InFrameId, 0);
1354 Объявляет — auto AccessUnit = MakeUnique<UE::ImgMedia::FFileAccessUnit>(ImagePath, InFrameId);
1355 Если (!AccessUnit->IsValid())
1357   Вызывает UE_LOGF(LogImgMedia, Warning, "FTmvFileSequenceImgMediaReader: Failed to open file %ls", *ImagePath)
1358   Возвращает nullptr
1360 Возвращает AccessUnit
```

<a id="sym-451765"></a>

## FTmvContainerImgMediaReader::FTmvContainerImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 1367 · function

```
FTmvContainerImgMediaReader::FTmvContainerImgMediaReader(const TSharedRef<FImgMediaLoader> & InLoader,const TSharedRef<ITmvMediaDecoderFactory> & InDecoderFactory,const TSharedPtr<ITmvMediaDemuxer,ESPMode::ThreadSafe> & InDemuxer,int32 InTrackIndex,const FString & InContainerFilePath)
```

AST · строки 1367–1379

```
1373 Инициализирует — : FTmvImgMediaReader(InLoader, InDecoderFactory) , Demuxer(InDemuxer) , DemuxerTrackIndex(InTrackIndex) , ContainerFilePath(InContainerFilePath)
1378 Вызывает Demuxer->GetTrackInfo(DemuxerTrackIndex, VideoTrackInfo)
```

<a id="sym-451766"></a>

## FTmvContainerImgMediaReader::GetMediaInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 1381 · function

```
FVariant FTmvContainerImgMediaReader::GetMediaInfo(FName InfoName) const
```

AST · строки 1381–1403

```
1383 Если (Demuxer.IsValid())
1385   Если (InfoName == UMediaPlayer::MediaInfoNameStartTimecodeValue.Resolve())
1387     Объявляет — TOptional<FString> TC = Demuxer->GetStartTimecode();
1388     Если (TC.IsSet())
1390       Возвращает FVariant(TC.GetValue())
1393   Иначе
1393     Если (InfoName == UMediaPlayer::MediaInfoNameStartTimecodeFrameRate.Resolve())
1395       Объявляет — TOptional<FString> Rate = Demuxer->GetStartTimecodeRate();
1396       Если (Rate.IsSet())
1398         Возвращает FVariant(Rate.GetValue())
1402 Возвращает FVariant()
```

<a id="sym-451767"></a>

## FTmvContainerImgMediaReader::~FTmvContainerImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 1405 · function

```
FTmvContainerImgMediaReader::~FTmvContainerImgMediaReader()
```

AST · строки 1405–1411

```
1407 Если (Demuxer.IsValid())
1409   Вызывает Demuxer->Close()
```

<a id="sym-451768"></a>

## FTmvContainerImgMediaReader::CreateAccessUnit

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.cpp, строка 1413 · function

```
TUniquePtr<ITmvMediaDecoderAccessUnit> FTmvContainerImgMediaReader::CreateAccessUnit(int32 InFrameId)
```

AST · строки 1413–1439

```
1415 Объявляет — using namespace UE::ImgMedia;
1417 Объявляет — FTmvMediaDemuxerSample SampleInfo;
1419 Объявляет — FScopeLock Lock(&DemuxerCS);
1420 Если (Demuxer->SeekToSample(DemuxerTrackIndex, static_cast<uint32>(InFrameId)) != ETmvMediaContainerResult::Success)
1422   Вызывает UE_LOGF(LogImgMedia, Warning, "FTmvContainerImgMediaReader: Failed to seek to sample %d", InFrameId)
1423   Возвращает nullptr
1425 Если (Demuxer->ReadSampleInfo(DemuxerTrackIndex, SampleInfo) != ETmvMediaContainerResult::Success)
1427   Вызывает UE_LOGF(LogImgMedia, Warning, "FTmvContainerImgMediaReader: Failed to read sample info for frame %d", InFrameId)
1428   Возвращает nullptr
1432 Объявляет — auto AccessUnit = MakeUnique<FContainerFileAccessUnit>(ContainerFilePath, SampleInfo.FileOffset, SampleInfo.SampleSize, InFrameId);
1433 Если (!AccessUnit->IsValid())
1435   Вызывает UE_LOGF(LogImgMedia, Warning, "FTmvContainerImgMediaReader: Failed to open container access unit for frame %d", InFrameId)
1436   Возвращает nullptr
1438 Возвращает AccessUnit
```

<a id="sym-451769"></a>

## FTmvImgMediaReader::FTmvImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 34 · prototype

```
FTmvImgMediaReader::FTmvImgMediaReader(const TSharedRef<FImgMediaLoader> & InLoader,const TSharedRef<ITmvMediaDecoderFactory> & InDecoderFactory)
```

[Разбор связанной реализации](symbols-0452.md#sym-451745)

<a id="sym-451770"></a>

## FTmvImgMediaReader::GetSupportedImageFileExtensions

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 38 · prototype

```
TArray<FString> FTmvImgMediaReader::GetSupportedImageFileExtensions()
```

[Разбор связанной реализации](symbols-0452.md#sym-451747)

Комментарий исходника

```
Get the list of supported image file extensions for TMV decoders.
```

<a id="sym-451771"></a>

## FTmvImgMediaReader::GetSupportedContainerFileExtensions

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 41 · prototype

```
TArray<FString> FTmvImgMediaReader::GetSupportedContainerFileExtensions()
```

[Разбор связанной реализации](symbols-0452.md#sym-451748)

Комментарий исходника

```
Get the list of supported container file extensions for TMV demuxers.
```

<a id="sym-451772"></a>

## FTmvImgMediaReader::IsImageFileExtensionSupported

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 46 · prototype

```
bool FTmvImgMediaReader::IsImageFileExtensionSupported(const FString & InExtension)
```

[Разбор связанной реализации](symbols-0452.md#sym-451749)

Комментарий исходника

```
Returns true if the given image file extension is supported by a Tmv Reader.
```

<a id="sym-451773"></a>

## FTmvImgMediaReader::IsContainerFileExtensionSupported

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 51 · prototype

```
bool FTmvImgMediaReader::IsContainerFileExtensionSupported(const FString & InExtension)
```

[Разбор связанной реализации](symbols-0452.md#sym-451750)

Комментарий исходника

```
Returns true if the given container file extension is supported by a Tmv Reader.
```

<a id="sym-451774"></a>

## FTmvImgMediaReader::CreateReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 58 · prototype

```
TSharedPtr<FTmvImgMediaReader> FTmvImgMediaReader::CreateReader(const TSharedRef<FImgMediaLoader> & InLoader,const FString & InMediaFilePath)
```

[Разбор связанной реализации](symbols-0452.md#sym-451752)

Комментарий исходника

```
Creates a reader of the appropriate type depending on the context (input file, settings, etc).
@param InLoader Parent Img Loader
@param InMediaFilePath Full path of the media file, either the first image of the sequence or the container.
```

<a id="sym-451775"></a>

## FTmvImgMediaReader::GetVideoTrackInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 63 · function

```
const FTmvMediaDemuxerTrackInfo * FTmvImgMediaReader::GetVideoTrackInfo() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 63–66

```
65 Возвращает nullptr
```

<a id="sym-451776"></a>

## FTmvImgMediaReader::GetFrameInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 70 · prototype

```
bool FTmvImgMediaReader::GetFrameInfo(const FString & InImagePath,FImgMediaFrameInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0452.md#sym-451753)

Комментарий исходника

```
~ Begin IImgMediaReader
```

<a id="sym-451777"></a>

## FTmvImgMediaReader::ReadFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 71 · prototype

```
bool FTmvImgMediaReader::ReadFrame(int32 InFrameId,const TMap<int32,FMediaTileSelection> & InMipTiles,TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> OutFrame)
```

[Разбор связанной реализации](symbols-0452.md#sym-451759)

<a id="sym-451778"></a>

## FTmvImgMediaReader::CancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 72 · prototype

```
void FTmvImgMediaReader::CancelFrame(int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0452.md#sym-451754)

<a id="sym-451779"></a>

## FTmvImgMediaReader::UncancelFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 73 · prototype

```
void FTmvImgMediaReader::UncancelFrame(int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0452.md#sym-451755)

<a id="sym-451780"></a>

## FTmvImgMediaReader::CreateSample

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 74 · prototype

```
TSharedPtr<FImgMediaTextureSample,ESPMode::ThreadSafe> FTmvImgMediaReader::CreateSample()
```

[Разбор связанной реализации](symbols-0452.md#sym-451751)

<a id="sym-451781"></a>

## FTmvImgMediaReader::CreateAccessUnit

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 83 · prototype

```
TUniquePtr<ITmvMediaDecoderAccessUnit> FTmvImgMediaReader::CreateAccessUnit(int32 InFrameId)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-451782"></a>

## FTmvImgMediaReader::GetCancelGeneration

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 111 · prototype

```
uint32 FTmvImgMediaReader::GetCancelGeneration(int32 InFrameId) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451756)

Комментарий исходника

```
Number of times the loader has canceled this frame.

ReadFrame snapshots it on entry and treats itself as canceled once it has moved on, so a
cancel only reaches reads that were already running when it was issued. A plain per-frame
flag would also cancel the read the loader issues to replace the abandoned one, and would be
cleared by that read's UncancelFrame while the abandoned read is still in flight.
```

<a id="sym-451783"></a>

## FTmvImgMediaReader::AcquireFrameReadLock

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 133 · prototype

```
TSharedRef<FFrameReadLock> FTmvImgMediaReader::AcquireFrameReadLock(const FImgMediaFrame * InFrame,int32 InFrameId)
```

Комментарий исходника

```
Blocks until no other read of InFrame is in progress, then returns the lock this read holds
until it calls ReleaseFrameReadLock.

The loader can issue a second read of a frame while an earlier one is still running - it
drops frames it stops wanting and re-requests them later, and a read already past its
cancellation checks keeps going. When the frame is cached, both reads receive the same
FImgMediaFrame, and with it the same sample converter, converter parameters and per-mip tile
residency, none of which are safe to mutate from two reads at once.
```

<a id="sym-451784"></a>

## FTmvImgMediaReader::ReleaseFrameReadLock

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 135 · prototype

```
void FTmvImgMediaReader::ReleaseFrameReadLock(const FImgMediaFrame * InFrame,const TSharedRef<FFrameReadLock> & InLock)
```

[Разбор связанной реализации](symbols-0452.md#sym-451758)

<a id="sym-451785"></a>

## FTmvFileSequenceImgMediaReader::FTmvFileSequenceImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 158 · prototype

```
FTmvFileSequenceImgMediaReader::FTmvFileSequenceImgMediaReader(const TSharedRef<FImgMediaLoader> & InLoader,const TSharedRef<ITmvMediaDecoderFactory> & InDecoderFactory)
```

[Разбор связанной реализации](symbols-0452.md#sym-451763)

<a id="sym-451786"></a>

## FTmvFileSequenceImgMediaReader::CreateAccessUnit

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 162 · prototype

```
TUniquePtr<ITmvMediaDecoderAccessUnit> FTmvFileSequenceImgMediaReader::CreateAccessUnit(int32 InFrameId)
```

[Разбор связанной реализации](symbols-0452.md#sym-451764)

Комментарий исходника

```
~ Begin FTmvImgMediaReader
```

<a id="sym-451787"></a>

## FTmvContainerImgMediaReader::FTmvContainerImgMediaReader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 173 · prototype

```
FTmvContainerImgMediaReader::FTmvContainerImgMediaReader(const TSharedRef<FImgMediaLoader> & InLoader,const TSharedRef<ITmvMediaDecoderFactory> & InDecoderFactory,const TSharedPtr<ITmvMediaDemuxer,ESPMode::ThreadSafe> & InDemuxer,int32 InTrackIndex,const FString & InContainerFilePath)
```

[Разбор связанной реализации](symbols-0452.md#sym-451765)

<a id="sym-451788"></a>

## FTmvContainerImgMediaReader::GetVideoTrackInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 183 · function

```
const FTmvMediaDemuxerTrackInfo * FTmvContainerImgMediaReader::GetVideoTrackInfo() const
```

AST · строки 183–186

```
185 Возвращает (VideoTrackInfo.TrackType == ETmvMediaTrackType::Video) ? &VideoTrackInfo : nullptr
```

<a id="sym-451789"></a>

## FTmvContainerImgMediaReader::GetMediaInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 190 · prototype

```
FVariant FTmvContainerImgMediaReader::GetMediaInfo(FName InfoName) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451766)

Комментарий исходника

```
~ Begin IImgMediaReader
```

<a id="sym-451790"></a>

## FTmvContainerImgMediaReader::CreateAccessUnit

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaReader.h, строка 195 · prototype

```
TUniquePtr<ITmvMediaDecoderAccessUnit> FTmvContainerImgMediaReader::CreateAccessUnit(int32 InFrameId)
```

[Разбор связанной реализации](symbols-0452.md#sym-451768)

Комментарий исходника

```
~ Begin FTmvImgMediaReader
```

<a id="sym-451791"></a>

## FTmvImgMediaTextureSample::FTmvImgMediaTextureSample

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaTextureSample.h, строка 31 · prototype

```
FTmvImgMediaTextureSample::FTmvImgMediaTextureSample()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451792"></a>

## FTmvImgMediaTextureSample::GetIntermediateTargetCreateFlagsHint

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvImgMediaTextureSample.h, строка 34 · function

```
ETextureCreateFlags FTmvImgMediaTextureSample::GetIntermediateTargetCreateFlagsHint() const
```

AST · строки 34–68

```
36 Если (!UE::TmvMedia::IsSparseOutputMipEnabled())
38   Возвращает ETextureCreateFlags::None
40 Если (!GRHIGlobals.ReservedResources.Supported)
42   Возвращает ETextureCreateFlags::None
52 Объявляет — const FIntPoint Dim = GetOutputDim();
53 Если (Dim.X <= 0 || Dim.Y <= 0)
55   Возвращает ETextureCreateFlags::None
58 Объявляет — const EPixelFormat PixelFormat = (GetFormat() == EMediaTextureSampleFormat::FloatRGB) ? PF_FloatRGB : PF_FloatRGBA;
59 Объявляет — const int64 BytesPerPixel = GPixelFormats[PixelFormat].BlockBytes;
60 Объявляет — const int64 Mip0Bytes = static_cast<int64>(Dim.X) * static_cast<int64>(Dim.Y) * BytesPerPixel;
61 Объявляет — const int64 ThresholdBytes = static_cast<int64>(UE::TmvMedia::GetSparseOutputMipMinBytesMB()) * 1024ll * 1024ll;
62 Если (Mip0Bytes < ThresholdBytes)
64   Возвращает ETextureCreateFlags::None
67 Возвращает ETextureCreateFlags::ReservedResource
```

<a id="sym-451793"></a>

## FTmvOverflowHysteresis::RecordFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvOverflowHysteresis.cpp, строка 8 · function

```
void FTmvOverflowHysteresis::RecordFrame(int32 InTotalOverflowed)
```

AST · строки 8–22

```
10 Если (InTotalOverflowed > 0)
12   Вызывает ConsecutiveCleanFrames.store(0, std::memory_order_relaxed)
13   Завершает вызов без значения
16 Объявляет — const int32 Current = ConsecutiveCleanFrames.load(std::memory_order_relaxed);
18 Если (Current < CleanFrameSaturation)
20   Вызывает ConsecutiveCleanFrames.store(Current + 1, std::memory_order_relaxed)
```

<a id="sym-451794"></a>

## FTmvOverflowHysteresis::ShouldForceUpscaleFallback

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvOverflowHysteresis.cpp, строка 24 · function

```
bool FTmvOverflowHysteresis::ShouldForceUpscaleFallback() const
```

AST · строки 24–45

```
26 Если (!UE::TmvMedia::IsVirtualizationEnabled())
28   Возвращает false
33 Если (!UE::TmvMedia::IsGrowOnDemandEnabled())
35   Возвращает true
43 Возвращает UE::TmvMedia::IsSharedTilePoolEnabled() && ConsecutiveCleanFrames.load(std::memory_order_relaxed) < FallbackHysteresisFrames
```

<a id="sym-451795"></a>

## FTmvOverflowHysteresis::RecordFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvOverflowHysteresis.h, строка 33 · prototype

```
void FTmvOverflowHysteresis::RecordFrame(int32 InTotalOverflowed)
```

[Разбор связанной реализации](symbols-0452.md#sym-451793)

Комментарий исходника

```
Fold this frame's total overflow count into the clean-frame counter:
reset to zero on any overflow, saturating-increment otherwise.
```

<a id="sym-451796"></a>

## FTmvOverflowHysteresis::ShouldForceUpscaleFallback

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Readers/TmvOverflowHysteresis.h, строка 41 · prototype

```
bool FTmvOverflowHysteresis::ShouldForceUpscaleFallback() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451794)

Комментарий исходника

```
True when the coarsest-mip upscale fallback should be forced this frame:
virtualization is on and either grow-on-demand is off (overflows are
persistent) or we are inside the post-overflow hysteresis window in
shared-pool mode. Reads the virtualization CVars itself.
```

<a id="sym-451797"></a>

## IImgMediaScheduler::GetWorkOrReturnToPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/IImgMediaScheduler.h, строка 21 · prototype

```
IQueuedWork * IImgMediaScheduler::GetWorkOrReturnToPool(FImgMediaSchedulerThread * Thread)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-451798"></a>

## IImgMediaScheduler::~IImgMediaScheduler

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/IImgMediaScheduler.h, строка 26 · prototype

```
IImgMediaScheduler::~IImgMediaScheduler()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451799"></a>

## FImgMediaScheduler::FImgMediaScheduler

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.cpp, строка 23 · function

```
FImgMediaScheduler::FImgMediaScheduler()
```

AST · строки 23–25

```
24 Инициализирует — : LoaderRoundRobin(INDEX_NONE)
25 Пустое тело функции.
```

<a id="sym-451800"></a>

## FImgMediaScheduler::~FImgMediaScheduler

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.cpp, строка 28 · function

```
FImgMediaScheduler::~FImgMediaScheduler()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Shutdown()
```

<a id="sym-451801"></a>

## FImgMediaScheduler::Initialize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.cpp, строка 37 · function

```
void FImgMediaScheduler::Initialize()
```

AST · строки 37–64

```
39 Если (AllThreads.Num() > 0)
41   Завершает вызов без значения
44 Объявляет — int32 NumWorkers = GetDefault<UImgMediaSettings>()->CacheThreads;
46 Если (NumWorkers <= 0)
48   Записывает в NumWorkers значение FPlatformMisc::NumberOfWorkerThreadsToSpawn()
51 Объявляет — uint32 StackSize = GetWorkerStackSize();
54 Объявляет — FScopeLock Lock(&CriticalSection);
56 Цикл с условием — while (NumWorkers-- > 0)
58   Вызывает CreateWorker(StackSize)
61 Ветка препроцессора — #if WITH_EDITOR
62   Записывает в UpdateSettingsHandle значение UImgMediaSettings::OnSettingsChanged().AddRaw(this, &FImgMediaScheduler::UpdateSettings)
```

<a id="sym-451802"></a>

## FImgMediaScheduler::GetWorkerStackSize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.cpp, строка 67 · function

```
uint32 FImgMediaScheduler::GetWorkerStackSize()
```

AST · строки 67–77

```
69 Объявляет — uint32 StackSize = GetDefault<UImgMediaSettings>()->CacheThreadStackSizeKB;
71 Если (StackSize < IMGMEDIA_SCHEDULERTHREAD_MIN_STACK_SIZE)
73   Записывает в StackSize значение IMGMEDIA_SCHEDULERTHREAD_MIN_STACK_SIZE
76 Возвращает StackSize
```

<a id="sym-451803"></a>

## FImgMediaScheduler::CreateWorker

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.cpp, строка 80 · function

```
void FImgMediaScheduler::CreateWorker(uint32 StackSize)
```

AST · строки 80–85

```
82 Объявляет — FImgMediaSchedulerThread* Thread = new FImgMediaSchedulerThread(*this, StackSize, TPri_Normal);
83 Вызывает AvailableThreads.Add(Thread)
84 Вызывает AllThreads.Add(Thread)
```

<a id="sym-451804"></a>

## FImgMediaScheduler::RegisterLoader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.cpp, строка 88 · function

```
void FImgMediaScheduler::RegisterLoader(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & Loader)
```

AST · строки 88–92

```
90 Объявляет — FScopeLock Lock(&CriticalSection);
91 Вызывает Loaders.Add(Loader)
```

<a id="sym-451805"></a>

## FImgMediaScheduler::Shutdown

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.cpp, строка 95 · function

```
void FImgMediaScheduler::Shutdown()
```

AST · строки 95–113

```
97 Объявляет — FScopeLock Lock(&CriticalSection);
99 Ветка препроцессора — #if WITH_EDITOR
100   Вызывает UImgMediaSettings::OnSettingsChanged().Remove(UpdateSettingsHandle)
104 Перебор — for (FImgMediaSchedulerThread* Thread : AllThreads)
106   Операция — delete Thread
109 Вызывает AllThreads.Empty()
110 Вызывает AvailableThreads.Empty()
112 Записывает в LoaderRoundRobin значение INDEX_NONE
```

<a id="sym-451806"></a>

## FImgMediaScheduler::UnregisterLoader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.cpp, строка 116 · function

```
void FImgMediaScheduler::UnregisterLoader(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & Loader)
```

AST · строки 116–122

```
118 Объявляет — FScopeLock Lock(&CriticalSection);
120 Объявляет — const int32 LoaderIndex = Loaders.Find(Loader);
121 Вызывает RemoveLoader(LoaderIndex)
```

<a id="sym-451807"></a>

## FImgMediaScheduler::RemoveLoader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.cpp, строка 125 · function

```
void FImgMediaScheduler::RemoveLoader(int32 LoaderIndex)
```

AST · строки 125–137

```
127 Если (Loaders.IsValidIndex(LoaderIndex))
129   Вызывает Loaders.RemoveAt(LoaderIndex)
131   Если (LoaderIndex <= LoaderRoundRobin)
133     Операция — --LoaderRoundRobin
134     Вызывает check(LoaderRoundRobin >= INDEX_NONE)
```

<a id="sym-451808"></a>

## FImgMediaScheduler::TickInput

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.cpp, строка 147 · function

```
void FImgMediaScheduler::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 147–165

```
149 Объявляет — FScopeLock Lock(&CriticalSection);
151 Цикл с условием — while (AvailableThreads.Num() > 0)
153   Объявляет — IQueuedWork* Work = GetWorkOrReturnToPool(nullptr);
155   Если (Work == nullptr)
157     Выходит из ближайшего цикла или switch — break;
160   Объявляет — FImgMediaSchedulerThread* Thread = AvailableThreads.Pop();
161   Вызывает check(Thread != nullptr)
163   Вызывает Thread->QueueWork(Work)
```

<a id="sym-451809"></a>

## FImgMediaScheduler::GetWorkOrReturnToPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.cpp, строка 171 · function

```
IQueuedWork * FImgMediaScheduler::GetWorkOrReturnToPool(FImgMediaSchedulerThread * Thread)
```

AST · строки 171–242

```
173 Ветка препроцессора — #if WITH_EDITOR
174   Объявляет — bool DeleteThread = false;
177 Объявляет — FScopeLock Lock(&CriticalSection);
179 Если ((Thread == nullptr) || FPlatformProcess::SupportsMultithreading())
181   Объявляет — const int32 NumLoaders = Loaders.Num();
183   Если (NumLoaders > 0)
185     Объявляет — int32 CheckedLoaders = 0;
187     Цикл с условием — while (CheckedLoaders++ < NumLoaders)
189       Записывает в LoaderRoundRobin значение (LoaderRoundRobin + 1) % Loaders.Num()
191       Объявляет — TSharedPtr<FImgMediaLoader, ESPMode::ThreadSafe> Loader = Loaders[LoaderRoundRobin].Pin();
193       Если (Loader.IsValid())
195         Объявляет — IQueuedWork* Work = Loader->GetWork();
197         Если (Work != nullptr)
199           Возвращает Work
202       Иначе
204         Вызывает RemoveLoader(LoaderRoundRobin)
210 Если (Thread != nullptr)
212   Ветка препроцессора — #if WITH_EDITOR
214     Объявляет — int32 NumWorkers = GetDefault<UImgMediaSettings>()->CacheThreads;
215     Если (NumWorkers <= 0)
217       Записывает в NumWorkers значение FPlatformMisc::NumberOfWorkerThreadsToSpawn()
219     Если (NumWorkers < AllThreads.Num())
221       Вызывает AllThreads.Remove(Thread)
222       Записывает в DeleteThread значение true
224     Иначе
226       Вызывает AvailableThreads.Add(Thread)
228     Ветка препроцессора — #else
229       Вызывает AvailableThreads.Add(Thread)
234 Ветка препроцессора — #if WITH_EDITOR
235   Если (DeleteThread)
237     Операция — delete Thread
241 Возвращает nullptr
```

<a id="sym-451810"></a>

## FImgMediaScheduler::UpdateSettings

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.cpp, строка 247 · function

```
void FImgMediaScheduler::UpdateSettings(const UImgMediaSettings * Settings)
```

AST · строки 247–258

```
249 Объявляет — FScopeLock Lock(&CriticalSection);
252 Объявляет — uint32 StackSize = GetWorkerStackSize();
253 Цикл с условием — while (Settings->CacheThreads > AllThreads.Num())
255   Вызывает CreateWorker(StackSize)
```

<a id="sym-451811"></a>

## FImgMediaScheduler::FImgMediaScheduler

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.h, строка 25 · prototype

```
FImgMediaScheduler::FImgMediaScheduler()
```

[Разбор связанной реализации](symbols-0452.md#sym-451799)

Комментарий исходника

```
Default constructor.
```

<a id="sym-451812"></a>

## FImgMediaScheduler::~FImgMediaScheduler

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.h, строка 28 · prototype

```
FImgMediaScheduler::~FImgMediaScheduler()
```

[Разбор связанной реализации](symbols-0452.md#sym-451800)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-451813"></a>

## FImgMediaScheduler::Initialize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.h, строка 37 · prototype

```
void FImgMediaScheduler::Initialize()
```

[Разбор связанной реализации](symbols-0452.md#sym-451801)

Комментарий исходника

```
Initialize the scheduler.

@see Shutdown
```

<a id="sym-451814"></a>

## FImgMediaScheduler::RegisterLoader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.h, строка 45 · prototype

```
void FImgMediaScheduler::RegisterLoader(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & Loader)
```

[Разбор связанной реализации](symbols-0452.md#sym-451804)

Комментарий исходника

```
Register an image sequencer loader.

@param Loader The loader to register.
@see UnregisterLoader
```

<a id="sym-451815"></a>

## FImgMediaScheduler::Shutdown

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.h, строка 52 · prototype

```
void FImgMediaScheduler::Shutdown()
```

[Разбор связанной реализации](symbols-0452.md#sym-451805)

Комментарий исходника

```
Shut down the scheduler.

@see Initialize
```

<a id="sym-451816"></a>

## FImgMediaScheduler::UnregisterLoader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.h, строка 60 · prototype

```
void FImgMediaScheduler::UnregisterLoader(const TSharedRef<FImgMediaLoader,ESPMode::ThreadSafe> & Loader)
```

[Разбор связанной реализации](symbols-0452.md#sym-451806)

Комментарий исходника

```
Unregister an image sequence loader.

@param Loader The loader to unregister.
@see RegisterLoader
```

<a id="sym-451817"></a>

## FImgMediaScheduler::TickInput

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.h, строка 66 · prototype

```
void FImgMediaScheduler::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-0452.md#sym-451808)

<a id="sym-451818"></a>

## FImgMediaScheduler::RemoveLoader

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.h, строка 75 · prototype

```
void FImgMediaScheduler::RemoveLoader(int32 LoaderIndex)
```

[Разбор связанной реализации](symbols-0452.md#sym-451807)

Комментарий исходника

```
Remove the loader with the specified index.

@param LoaderIndex Index of the loader to remove.
```

<a id="sym-451819"></a>

## FImgMediaScheduler::GetWorkOrReturnToPool

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.h, строка 81 · prototype

```
IQueuedWork * FImgMediaScheduler::GetWorkOrReturnToPool(FImgMediaSchedulerThread * Thread)
```

[Разбор связанной реализации](symbols-0452.md#sym-451809)

<a id="sym-451820"></a>

## FImgMediaScheduler::GetWorkerStackSize

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.h, строка 100 · prototype

```
uint32 FImgMediaScheduler::GetWorkerStackSize()
```

[Разбор связанной реализации](symbols-0452.md#sym-451802)

<a id="sym-451821"></a>

## FImgMediaScheduler::CreateWorker

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.h, строка 101 · prototype

```
void FImgMediaScheduler::CreateWorker(uint32 StackSize)
```

[Разбор связанной реализации](symbols-0452.md#sym-451803)

<a id="sym-451822"></a>

## FImgMediaScheduler::UpdateSettings

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaScheduler.h, строка 109 · prototype

```
void FImgMediaScheduler::UpdateSettings(const UImgMediaSettings * Settings)
```

[Разбор связанной реализации](symbols-0452.md#sym-451810)

Комментарий исходника

```
Updates our settings from ImgMediaAsettings.
```

<a id="sym-451823"></a>

## FImgMediaSchedulerThread::FImgMediaSchedulerThread

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaSchedulerThread.cpp, строка 17 · function

```
FImgMediaSchedulerThread::FImgMediaSchedulerThread(IImgMediaScheduler & InOwner,uint32 StackSize,EThreadPriority ThreadPriority)
```

AST · строки 17–30

```
18 Инициализирует — : Owner(InOwner) , QueuedWork(nullptr) , Stopping(false)
22 Записывает в WorkEvent значение FPlatformProcess::GetSynchEventFromPool()
23 Вызывает check(WorkEvent != nullptr)
25 Объявляет — static int32 ThreadIndex = 0;
26 Объявляет — const FString ThreadName = FString::Printf(TEXT("FImgMediaSchedulerThread %d"), ThreadIndex++);
28 Записывает в Thread значение FRunnableThread::Create(this, *ThreadName, StackSize, ThreadPriority, FPlatformAffinity::GetPoolThreadMask())
29 Вызывает check(Thread != nullptr)
```

<a id="sym-451824"></a>

## FImgMediaSchedulerThread::~FImgMediaSchedulerThread

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaSchedulerThread.cpp, строка 33 · function

```
FImgMediaSchedulerThread::~FImgMediaSchedulerThread()
```

AST · строки 33–45

```
35 Записывает в Stopping значение true
36 Вызывает WorkEvent->Trigger()
38 Вызывает Thread->WaitForCompletion()
39 Вызывает Thread->Kill(true)
40 Операция — delete Thread
41 Записывает в Thread значение nullptr
43 Вызывает FPlatformProcess::ReturnSynchEventToPool(WorkEvent)
44 Записывает в WorkEvent значение nullptr
```

<a id="sym-451825"></a>

## FImgMediaSchedulerThread::QueueWork

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaSchedulerThread.cpp, строка 51 · function

```
void FImgMediaSchedulerThread::QueueWork(IQueuedWork * Work)
```

AST · строки 51–59

```
53 Вызывает check(QueuedWork == nullptr)
55 Записывает в QueuedWork значение Work
56 Вызывает FPlatformMisc::MemoryBarrier()
58 Вызывает WorkEvent->Trigger()
```

<a id="sym-451826"></a>

## FImgMediaSchedulerThread::GetSingleThreadInterface

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaSchedulerThread.cpp, строка 65 · function

```
FSingleThreadRunnable * FImgMediaSchedulerThread::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 65–68

```
67 Возвращает this
```

<a id="sym-451827"></a>

## FImgMediaSchedulerThread::Run

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaSchedulerThread.cpp, строка 71 · function

```
uint32 FImgMediaSchedulerThread::Run()
```

AST · строки 71–95

```
73 Цикл с условием — while (!Stopping.Load(EMemoryOrder::Relaxed))
75   Если (WorkEvent->Wait(10))
78     Объявляет — IQueuedWork* Work = QueuedWork;
79     Записывает в QueuedWork значение nullptr
80     Вызывает FPlatformMisc::MemoryBarrier()
83     Вызывает check((Work != nullptr) || Stopping.Load(EMemoryOrder::Relaxed))
86     Цикл с условием — while (Work != nullptr)
88       Вызывает Work->DoThreadedWork()
89       Записывает в Work значение Owner.GetWorkOrReturnToPool(this)
94 Возвращает 0
```

<a id="sym-451828"></a>

## FImgMediaSchedulerThread::Tick

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaSchedulerThread.cpp, строка 101 · function

```
void FImgMediaSchedulerThread::Tick()
```

AST · строки 101–111

```
103 Объявляет — IQueuedWork* Work = QueuedWork;
104 Записывает в QueuedWork значение nullptr
106 Цикл с условием — while (Work != nullptr)
108   Вызывает Work->DoThreadedWork()
109   Записывает в Work значение Owner.GetWorkOrReturnToPool(this)
```

<a id="sym-451829"></a>

## FImgMediaSchedulerThread::FImgMediaSchedulerThread

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaSchedulerThread.h, строка 28 · prototype

```
FImgMediaSchedulerThread::FImgMediaSchedulerThread(IImgMediaScheduler & InOwner,uint32 StackSize,EThreadPriority ThreadPriority)
```

[Разбор связанной реализации](symbols-0452.md#sym-451823)

Комментарий исходника

```
Create and initialize a new instance.

@param InOwner The scheduler that owns this thread.
```

<a id="sym-451830"></a>

## FImgMediaSchedulerThread::~FImgMediaSchedulerThread

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaSchedulerThread.h, строка 31 · prototype

```
FImgMediaSchedulerThread::~FImgMediaSchedulerThread()
```

[Разбор связанной реализации](symbols-0452.md#sym-451824)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-451831"></a>

## FImgMediaSchedulerThread::QueueWork

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaSchedulerThread.h, строка 42 · prototype

```
void FImgMediaSchedulerThread::QueueWork(IQueuedWork * Work)
```

[Разбор связанной реализации](symbols-0452.md#sym-451825)

Комментарий исходника

```
Queue the specified work item.

This method is called by the scheduler on threads that currently do not perform any work.

@param Work The work item to queue.
```

<a id="sym-451832"></a>

## FImgMediaSchedulerThread::GetSingleThreadInterface

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaSchedulerThread.h, строка 48 · prototype

```
FSingleThreadRunnable * FImgMediaSchedulerThread::GetSingleThreadInterface()
```

[Разбор связанной реализации](symbols-0452.md#sym-451826)

<a id="sym-451833"></a>

## FImgMediaSchedulerThread::Run

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaSchedulerThread.h, строка 49 · prototype

```
uint32 FImgMediaSchedulerThread::Run()
```

[Разбор связанной реализации](symbols-0452.md#sym-451827)

<a id="sym-451834"></a>

## FImgMediaSchedulerThread::Tick

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Scheduler/ImgMediaSchedulerThread.h, строка 55 · prototype

```
void FImgMediaSchedulerThread::Tick()
```

[Разбор связанной реализации](symbols-0452.md#sym-451828)

<a id="sym-451835"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaAutomationTestMacros.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogImgMediaAutomationTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-451836"></a>

## __anoned440ffd0102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaAutomationTestMacros.cpp, строка 16 · function

```
__anoned440ffd0102(const FEnsureHandlerArgs& Args)
```

Лямбда AST · строки 16–19

```
15 Захват лямбды — []
17 Вызывает UE_LOGF(LogImgMediaAutomationTest, Display, "Ensure condition failed: %s\n%ls\n", Args.Expression, Args.Message)
18 Возвращает true
```

<a id="sym-451837"></a>

## FImgMediaTestEnsureScope::FImgMediaTestEnsureScope

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaAutomationTestMacros.cpp, строка 13 · function

```
FImgMediaTestEnsureScope::FImgMediaTestEnsureScope()
```

AST · строки 13–30

```
14 Инициализирует — : FEnsureScope( [](const FEnsureHandlerArgs& Args) { UE_LOGF(LogImgMediaAutomationTest, Display, "Ensure condition failed: %s\n%ls\n", Args.Expression, Args.Message); return true; } ) #if !UE_BUILD_SHIPPING , bIgnoreDebugger(GIgnoreDebugger) #else , bIgnoreDebugger(false)
27 Ветка препроцессора — #if !UE_BUILD_SHIPPING
28   Записывает в GIgnoreDebugger значение true
```

<a id="sym-451838"></a>

## FImgMediaTestEnsureScope::~FImgMediaTestEnsureScope

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaAutomationTestMacros.cpp, строка 32 · function

```
FImgMediaTestEnsureScope::~FImgMediaTestEnsureScope()
```

AST · строки 32–37

```
34 Ветка препроцессора — #if !UE_BUILD_SHIPPING
35   Записывает в GIgnoreDebugger значение bIgnoreDebugger
```

<a id="sym-451839"></a>

## FImgMediaTestEnsureScope::FImgMediaTestEnsureScope

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaAutomationTestMacros.h, строка 18 · prototype

```
FImgMediaTestEnsureScope::FImgMediaTestEnsureScope()
```

[Разбор связанной реализации](symbols-0452.md#sym-451837)

<a id="sym-451840"></a>

## FImgMediaTestEnsureScope::~FImgMediaTestEnsureScope

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaAutomationTestMacros.h, строка 19 · prototype

```
FImgMediaTestEnsureScope::~FImgMediaTestEnsureScope()
```

[Разбор связанной реализации](symbols-0452.md#sym-451838)

<a id="sym-451841"></a>

## FImgMediaTests::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTests.cpp, строка 17 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaTests,"System.Plugins.ImgMedia.TileSelection",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaTests::RunTest(const FString & Parameters)
```

AST · строки 17–148

```
21 Объявляет — FMediaTileSelection Selection = FMediaTileSelection(10, 10);
22 Цикл — for (int32 Ty = 3; Ty < 7; Ty++)
24   Цикл — for (int32 Tx = 1; Tx < 6; Tx++)
26     Вызывает Selection.SetVisible(Tx, Ty)
30 Объявляет — FIntRect R0 = Selection.GetVisibleRegion();
31 Объявляет — FIntRect R1 = Selection.GetVisibleRegions()[0];
32 Вызывает AddErrorIfFalse(R0 == R1, TEXT("FImgMediaTests: Mismatched tile regions."))
37 Объявляет — FMediaTileSelection Selection = FMediaTileSelection(10, 10);
38 Цикл — for (int32 Ty = 0; Ty < 10; Ty++)
40   Цикл — for (int32 Tx = 0; Tx < 2; Tx++)
42     Вызывает Selection.SetVisible(Tx, Ty)
45   Цикл — for (int32 Tx = 8; Tx < 10; Tx++)
47     Вызывает Selection.SetVisible(Tx, Ty)
50 Объявляет — TArray<FIntRect> Result = Selection.GetVisibleRegions();
52 Объявляет — bool bExpectedNum = Result.Num() == 2;
53 Если (bExpectedNum)
55   Вызывает AddErrorIfFalse(Result[0] == FIntRect(FIntPoint(0, 0), FIntPoint(2, 10)), TEXT("FImgMediaTests: Mismatched tile regions."))
56   Вызывает AddErrorIfFalse(Result[1] == FIntRect(FIntPoint(8, 0), FIntPoint(10, 10)), TEXT("FImgMediaTests: Mismatched tile regions."))
58 Иначе
60   Вызывает AddError(TEXT("FImgMediaTests: Expected 2 regions."))
66 Объявляет — FMediaTileSelection Selection = FMediaTileSelection(10, 10);
67 Цикл — for (int32 Ty = 0; Ty < 10; Ty++)
69   Цикл — for (int32 Tx = 0; Tx < Ty + 1; Tx++)
71     Вызывает Selection.SetVisible(Tx, Ty)
75 Объявляет — TArray<FIntRect> Result = Selection.GetVisibleRegions();
77 Вызывает AddErrorIfFalse(Result.Num() == 10, TEXT("FImgMediaTests: Expected 10 regions."))
82 Объявляет — FMediaTileSelection Selection = FMediaTileSelection(4, 4);
83 Вызывает Selection.SetVisible(0, 0)
83 Вызывает Selection.SetVisible(2, 0)
84 Вызывает Selection.SetVisible(1, 1)
84 Вызывает Selection.SetVisible(3, 1)
85 Вызывает Selection.SetVisible(0, 2)
85 Вызывает Selection.SetVisible(2, 2)
86 Вызывает Selection.SetVisible(1, 3)
86 Вызывает Selection.SetVisible(3, 3)
88 Объявляет — TArray<FIntRect> Result = Selection.GetVisibleRegions();
90 Вызывает AddErrorIfFalse(Result.Num() == 8, TEXT("FImgMediaTests: Expected 8 regions."))
96 Объявляет — FMediaTileSelection Sel(4, 4);
98 Объявляет — FImgMediaTestEnsureScope Scope;
99 Вызывает Sel.SetVisible(100, 100)
101 Вызывает TestTrue(TEXT("out-of-range positive clamps to corner (3,3)"), Sel.IsVisible(3, 3))
106 Объявляет — FMediaTileSelection Sel(4, 4);
108 Объявляет — FImgMediaTestEnsureScope Scope;
109 Вызывает Sel.SetVisible(-5, -5)
111 Вызывает TestTrue(TEXT("negative coords clamp to (0,0)"), Sel.IsVisible(0, 0))
116 Объявляет — FMediaTileSelection A(4, 4);
117 Вызывает A.SetVisible(0, 0)
119 Объявляет — FMediaTileSelection B(8, 8);
120 Вызывает B.SetVisible(0, 0)
123 Объявляет — FImgMediaTestEnsureScope Scope;
124 Вызывает TestFalse(TEXT("Contains returns false on dimension mismatch"), A.Contains(B))
130 Объявляет — const FMediaTileSelection Sel = FMediaTileSelection::CreateForTargetMipLevel( FIntPoint(1024, 1024), FIntPoint(256, 256), 31, false);
132 Вызывает TestEqual(TEXT("mip level 31 produces 1x1"), Sel.GetDimensions(), FIntPoint(1, 1))
135 Объявляет — const FMediaTileSelection Sel = FMediaTileSelection::CreateForTargetMipLevel( FIntPoint(1024, 1024), FIntPoint(256, 256), 100, false);
137 Вызывает TestEqual(TEXT("mip level 100 produces 1x1"), Sel.GetDimensions(), FIntPoint(1, 1))
142 Объявляет — const FMediaTileSelection Sel = FMediaTileSelection::CreateForTargetMipLevel( FIntPoint(1024, 1024), FIntPoint(256, 256), 1, false);
144 Вызывает TestEqual(TEXT("mip level 1 of 4x4 produces 2x2"), Sel.GetDimensions(), FIntPoint(2, 2))
147 Возвращает !HasAnyErrors()
```

<a id="sym-451842"></a>

## FImgMediaLoaderUtilsTests::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTests.cpp, строка 151 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaLoaderUtilsTests,"System.Plugins.ImgMedia.LoaderUtils",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaLoaderUtilsTests::RunTest(const FString & Parameters)
```

AST · строки 151–192

```
153 Объявляет — TArray<FFrameRate> FrameRates = { {60000, 1001}, // 59.95 {30000, 1001}, // 29.97 {24000, 1001}, // 23.976 {60, 1}, // 60 {30, 1}, // 30 {50, 1}, // 50 {25, 1}, // 25 {24, 1} // 24 };
168 Перебор — for (FFrameRate FrameRate : FrameRates)
170   Цикл — for (uint32 FrameNumber = 0; FrameNumber < 100; FrameNumber++)
173     Объявляет — FTimespan StartTime = UE::ImgMediaLoaderUtils::GetFrameStartTime(FrameNumber, FrameRate);
174     Объявляет — uint32 ConvertedFrameNumber = UE::ImgMediaLoaderUtils::TimeToFrameNumber(StartTime, FrameRate);
175     Вызывает AddErrorIfFalse(ConvertedFrameNumber == FrameNumber, FString::Printf(TEXT("FImgMediaLoaderUtilsTests: Frame Start Time %lld conversion at %f not reversible: Frame %i != %i"), StartTime.GetTicks(), FrameRate.AsDecimal(), FrameNumber, ConvertedFrameNumber))
176     Объявляет — int64 ConvertedFrameNumber64 = UE::ImgMediaLoaderUtils::TimeToFrameNumberUnbound(StartTime, FrameRate);
177     Вызывает AddErrorIfFalse(ConvertedFrameNumber64 == static_cast<int64>(FrameNumber), FString::Printf(TEXT("FImgMediaLoaderUtilsTests: Unbound Frame Start Time %lld conversion at %f not reversible: Frame %i != %lld"), StartTime.GetTicks(), FrameRate.AsDecimal(), FrameNumber, ConvertedFrameNumber64))
182     Объявляет — FTimespan EndTime = UE::ImgMediaLoaderUtils::GetFrameStartTime(FrameNumber + 1, FrameRate) - FTimespan(1);
183     Объявляет — uint32 ConvertedFrameNumber = UE::ImgMediaLoaderUtils::TimeToFrameNumber(EndTime, FrameRate);
184     Вызывает AddErrorIfFalse(ConvertedFrameNumber == FrameNumber, FString::Printf(TEXT("FImgMediaLoaderUtilsTests: Frame End Time %lld conversion at %f not reversible: Frame %i != %i"), EndTime.GetTicks(), FrameRate.AsDecimal(), FrameNumber, ConvertedFrameNumber))
185     Объявляет — int64 ConvertedFrameNumber64 = UE::ImgMediaLoaderUtils::TimeToFrameNumberUnbound(EndTime, FrameRate);
186     Вызывает AddErrorIfFalse(ConvertedFrameNumber64 == static_cast<int64>(FrameNumber), FString::Printf(TEXT("FImgMediaLoaderUtilsTests: Unbound Frame End Time %lld conversion at %f not reversible: Frame %i != %lld"), EndTime.GetTicks(), FrameRate.AsDecimal(), FrameNumber, ConvertedFrameNumber64))
191 Возвращает !HasAnyErrors()
```

<a id="sym-451843"></a>

## FImgMediaSanitizePathTests::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTests.cpp, строка 195 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaSanitizePathTests,"System.Plugins.ImgMedia.SanitizePath",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaSanitizePathTests::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 195–352

```
198 Объявляет — TArray<FString> CreatedDirectories;
199 Объявляет — TArray<FString> CreatedFiles;
201 Объявляет — auto MakeDirectory = [&CreatedDirectories](const FString& InPath) -> bool { if (FPaths::DirectoryExists(InPath)) { return true; } if (IFileManager::Get().MakeDirectory(*InPath)) { CreatedDirectories.Add(InPath); return true; } return false; };
215 Объявляет — auto MakeFile = [&CreatedFiles](const FString& InFilepath) -> bool { if (FPaths::FileExists(InFilepath)) { return true; } const TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*InFilepath)); if (FileWriter) { int32 value = 1234; (*FileWriter) << value; CreatedFiles.Add(InFilepath); return true; } return false; };
233 Объявляет — const FString ContentMoviesDirectory = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectContentDir(), TEXT("Movies")));
234 Объявляет — const FString ContentSequenceDirectory = FPaths::Combine(ContentMoviesDirectory, TEXT("ImgMediaTestSequence"));
235 Объявляет — const FString ContentSequenceImgPath = FPaths::Combine(ContentSequenceDirectory, TEXT("Image0000.exr"));
236 Вызывает MakeDirectory(ContentMoviesDirectory)
237 Вызывает MakeDirectory(ContentSequenceDirectory)
238 Вызывает MakeFile(ContentSequenceImgPath)
241 Объявляет — const FString ProjectMoviesDirectory = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), TEXT("Movies")));
242 Объявляет — const FString ProjectSequenceDirectory = FPaths::Combine(ProjectMoviesDirectory, TEXT("ImgMediaTestSequence"));
243 Объявляет — const FString ProjectSequenceImgPath = FPaths::Combine(ProjectSequenceDirectory, TEXT("Image0000.exr"));
244 Вызывает MakeDirectory(ProjectMoviesDirectory)
245 Вызывает MakeDirectory(ProjectSequenceDirectory)
246 Вызывает MakeFile(ProjectSequenceImgPath)
249 Объявляет — const FString EngineMoviesDirectory = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::EngineDir(), TEXT("Movies")));
250 Объявляет — const FString EngineSequenceDirectory = FPaths::Combine(EngineMoviesDirectory, TEXT("ImgMediaTestSequence"));
251 Объявляет — const FString EngineSequenceImgPath = FPaths::Combine(EngineSequenceDirectory, TEXT("Image0000.exr"));
252 Вызывает MakeDirectory(EngineMoviesDirectory)
253 Вызывает MakeDirectory(EngineSequenceDirectory)
254 Вызывает MakeFile(EngineSequenceImgPath)
257 Операция — ON_SCOPE_EXIT { for (const FString& File : CreatedFiles) { IFileManager::Get().Delete(*File); } for(const FString& Directory : ReverseIterate(CreatedDirectories)) { IFileManager::Get().DeleteDirectory(*Directory); } }
272 Объявляет — auto TestSanitizeTokenizedPath = [this](const FString& InPath, const FString& InExpectedResult, FString& OutError) { const FString SanitizedPath = UImgMediaSource::SanitizeTokenizedSequencePath(InPath); if (SanitizedPath != InExpectedResult) { OutError = FString::Printf(TEXT("SanitizeTokenizedSequencePath failed: Input: \"%s\" Result: \"%s\" Expected \"%s\""), *InPath, *SanitizedPath, *InExpectedResult); return false; } return true; };
283 Объявляет — FString Error;
286 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(TEXT(""), TEXT(""), Error), Error)
289 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(TEXT("./Movies/ImgMediaTestSequence"), TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
290 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(TEXT("./Movies/ImgMediaTestSequence/"), TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
291 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(TEXT(".\\Movies\\ImgMediaTestSequence"), TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
292 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(TEXT(".\\Movies\\ImgMediaTestSequence\\"), TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
293 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(TEXT("\".\\Movies\\ImgMediaTestSequence\""), TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
296 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(TEXT("./Movies/ImgMediaTestSequence/Image0000.exr"), TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
297 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(TEXT(".\\Movies\\ImgMediaTestSequence\\Image0000.exr"), TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
298 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(TEXT("\".\\Movies\\ImgMediaTestSequence\\Image0000.exr\""), TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
302 Объявляет — FString ProjectRelative = FPaths::Combine(FPaths::ProjectDir(), TEXT("Movies/ImgMediaTestSequence"));
303 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(ProjectRelative, TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
304 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(FPaths::ConvertRelativePathToFull(ProjectRelative), TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
307 Записывает в ProjectRelative значение FPaths::Combine(ProjectRelative, TEXT("Image0000.exr"))
308 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(ProjectRelative, TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
309 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(FPaths::ConvertRelativePathToFull(ProjectRelative), TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
314 Объявляет — FString ContentRelative = FPaths::Combine(FPaths::ProjectContentDir(), TEXT("Movies/ImgMediaTestSequence"));
315 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(ContentRelative, TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
316 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(FPaths::ConvertRelativePathToFull(ContentRelative), TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
319 Записывает в ContentRelative значение FPaths::Combine(ContentRelative, TEXT("Image0000.exr"))
320 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(ContentRelative, TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
321 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(FPaths::ConvertRelativePathToFull(ContentRelative), TEXT("./Movies/ImgMediaTestSequence"), Error), Error)
326 Объявляет — FString EngineRelative = FPaths::Combine(FPaths::EngineDir(), TEXT("Movies/ImgMediaTestSequence"));
327 Объявляет — FString EngineRelativeFull = FPaths::ConvertRelativePathToFull(EngineRelative);
328 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(EngineRelative, EngineRelativeFull, Error), Error)
329 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(FPaths::ConvertRelativePathToFull(EngineRelative), EngineRelativeFull, Error), Error)
332 Записывает в EngineRelative значение FPaths::Combine(EngineRelative, TEXT("Image0000.exr"))
333 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(EngineRelative, EngineRelativeFull, Error), Error)
334 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(FPaths::ConvertRelativePathToFull(EngineRelative), EngineRelativeFull, Error), Error)
339 Объявляет — FString Expected = TEXT("{project_dir}/Movies/ImgMediaTestSequence");
340 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(Expected, Expected, Error), Error)
341 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(TEXT("{project_dir}/Movies/ImgMediaTestSequence/Image0000.exr"), Expected, Error), Error)
346 Объявляет — FString Expected = TEXT("{engine_dir}/Movies/ImgMediaTestSequence");
347 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(Expected, Expected, Error), Error)
348 Вызывает AddErrorIfFalse(TestSanitizeTokenizedPath(TEXT("{engine_dir}/Movies/ImgMediaTestSequence/Image0000.exr"), Expected, Error), Error)
351 Возвращает !HasAnyErrors()
```

<a id="sym-451844"></a>

## FImgMediaSanitizePathTests::RunTest::__anon197d64aa0102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTests.cpp, строка 202 · function

```
bool FImgMediaSanitizePathTests::RunTest::__anon197d64aa0102(const FString& InPath)
```

Лямбда AST · строки 202–213

```
201 Захват лямбды — [&CreatedDirectories]
203 Если (FPaths::DirectoryExists(InPath))
205   Возвращает true
207 Если (IFileManager::Get().MakeDirectory(*InPath))
209   Вызывает CreatedDirectories.Add(InPath)
210   Возвращает true
212 Возвращает false
```

<a id="sym-451845"></a>

## FImgMediaSanitizePathTests::RunTest::__anon197d64aa0202

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTests.cpp, строка 216 · function

```
bool FImgMediaSanitizePathTests::RunTest::__anon197d64aa0202(const FString& InFilepath)
```

Лямбда AST · строки 216–230

```
215 Захват лямбды — [&CreatedFiles]
217 Если (FPaths::FileExists(InFilepath))
219   Возвращает true
221 Объявляет — const TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*InFilepath));
222 Если (FileWriter)
224   Объявляет — int32 value = 1234;
225   Операция — (*FileWriter) << value
226   Вызывает CreatedFiles.Add(InFilepath)
227   Возвращает true
229 Возвращает false
```

<a id="sym-451846"></a>

## FImgMediaSanitizePathTests::RunTest::__anon197d64aa0302

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTests.cpp, строка 273 · function

```
FImgMediaSanitizePathTests::RunTest::__anon197d64aa0302(const FString& InPath, const FString& InExpectedResult, FString& OutError)
```

Лямбда AST · строки 273–281

```
272 Захват лямбды — [this]
274 Объявляет — const FString SanitizedPath = UImgMediaSource::SanitizeTokenizedSequencePath(InPath);
275 Если (SanitizedPath != InExpectedResult)
277   Записывает в OutError значение FString::Printf(TEXT("SanitizeTokenizedSequencePath failed: Input: \"%s\" Result: \"%s\" Expected \"%s\""), *InPath, *SanitizedPath, *InExpectedResult)
278   Возвращает false
280 Возвращает true
```

<a id="sym-451847"></a>

## ImgMediaTileVisibilityTest::FStubProvider::FStubProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 25 · function

```
ImgMediaTileVisibilityTest::FStubProvider::FStubProvider(int32 InMipToMark,int32 InTileX,int32 InTileY,int32 InNumTilesX,int32 InNumTilesY,int32 InUpscale=-1)
```

AST · строки 25–29

```
27 Инициализирует — : MipToMark(InMipToMark), TileX(InTileX), TileY(InTileY) , NumTilesX(InNumTilesX), NumTilesY(InNumTilesY), Upscale(InUpscale)
29 Пустое тело функции.
```

<a id="sym-451848"></a>

## ImgMediaTileVisibilityTest::FStubProvider::GatherVisibleTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 31 · function

```
void ImgMediaTileVisibilityTest::FStubProvider::GatherVisibleTiles(const FMediaSequenceInfo &,FMediaTileVisibilityRequest & OutRequest) const
```

AST · строки 31–41

```
34 Объявляет — FMediaTileSelection Sel(NumTilesX, NumTilesY);
35 Вызывает Sel.SetVisible(TileX, TileY)
36 Вызывает OutRequest.VisibleTiles.Add(MipToMark, MoveTemp(Sel))
37 Если (Upscale >= 0)
39   Записывает в OutRequest.MipLevelToUpscale значение Upscale
```

<a id="sym-451849"></a>

## ImgMediaTileVisibilityTest::FStubProvider::IsAlive

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 43 · function

```
bool ImgMediaTileVisibilityTest::FStubProvider::IsAlive() const
```

AST · строки 43–43

```
43 Возвращает bAlive
```

<a id="sym-451850"></a>

## ImgMediaTileVisibilityTest::FBlockingStubProvider::FBlockingStubProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 54 · function

```
ImgMediaTileVisibilityTest::FBlockingStubProvider::FBlockingStubProvider()
```

AST · строки 54–57

```
55 Инициализирует — : InsideEvent(FPlatformProcess::GetSynchEventFromPool(true)) , ReleaseEvent(FPlatformProcess::GetSynchEventFromPool(true))
57 Пустое тело функции.
```

<a id="sym-451851"></a>

## ImgMediaTileVisibilityTest::FBlockingStubProvider::~FBlockingStubProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 58 · function

```
ImgMediaTileVisibilityTest::FBlockingStubProvider::~FBlockingStubProvider()
```

AST · строки 58–62

```
60 Вызывает FPlatformProcess::ReturnSynchEventToPool(InsideEvent)
61 Вызывает FPlatformProcess::ReturnSynchEventToPool(ReleaseEvent)
```

<a id="sym-451852"></a>

## ImgMediaTileVisibilityTest::FBlockingStubProvider::FBlockingStubProvider

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 63 · prototype

```
ImgMediaTileVisibilityTest::FBlockingStubProvider::FBlockingStubProvider(const FBlockingStubProvider &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-451853"></a>

## ImgMediaTileVisibilityTest::FBlockingStubProvider::operator =

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 64 · prototype

```
FBlockingStubProvider & ImgMediaTileVisibilityTest::FBlockingStubProvider::operator =(const FBlockingStubProvider &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-451854"></a>

## ImgMediaTileVisibilityTest::FBlockingStubProvider::GatherVisibleTiles

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 66 · function

```
void ImgMediaTileVisibilityTest::FBlockingStubProvider::GatherVisibleTiles(const FMediaSequenceInfo &,FMediaTileVisibilityRequest & OutRequest) const
```

AST · строки 66–74

```
69 Вызывает InsideEvent->Trigger()
70 Вызывает ReleaseEvent->Wait()
71 Объявляет — FMediaTileSelection Sel(4, 4);
72 Вызывает Sel.SetVisible(0, 0)
73 Вызывает OutRequest.VisibleTiles.Add(0, MoveTemp(Sel))
```

<a id="sym-451855"></a>

## ImgMediaTileVisibilityTest::FBlockingStubProvider::IsAlive

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 75 · function

```
bool ImgMediaTileVisibilityTest::FBlockingStubProvider::IsAlive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-451856"></a>

## ImgMediaTileVisibilityTest::MakeTestSequenceInfo

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 81 · function

```
FMediaSequenceInfo ImgMediaTileVisibilityTest::MakeTestSequenceInfo()
```

AST · строки 81–89

```
83 Объявляет — FMediaSequenceInfo Info;
84 Записывает в Info.Dim значение FIntPoint(1024, 1024)
85 Записывает в Info.NumMipLevels значение 1
86 Записывает в Info.TilingDescription.TileSize значение FIntPoint(256, 256)
87 Записывает в Info.TilingDescription.TileNum значение FIntPoint(4, 4)
88 Возвращает Info
```

<a id="sym-451857"></a>

## FMediaTileVisibilityRequestMergeTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 95 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMediaTileVisibilityRequestMergeTest,"System.Plugins.ImgMedia.TileVisibility.RequestMerge",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMediaTileVisibilityRequestMergeTest::RunTest(const FString &)
```

AST · строки 95–132

```
97 Объявляет — FMediaTileVisibilityRequest A;
98 Объявляет — FMediaTileSelection SelA(4, 4);
99 Вызывает SelA.SetVisible(0, 0)
100 Вызывает A.VisibleTiles.Add(0, SelA)
101 Записывает в A.MipLevelToUpscale значение 3
103 Объявляет — FMediaTileVisibilityRequest B;
104 Объявляет — FMediaTileSelection SelB(4, 4);
105 Вызывает SelB.SetVisible(3, 3)
106 Вызывает B.VisibleTiles.Add(0, SelB)
107 Записывает в B.MipLevelToUpscale значение 1
109 Вызывает A.Merge(B)
111 Вызывает TestEqual(TEXT("merged mip count"), A.VisibleTiles.Num(), 1)
112 Вызывает TestTrue(TEXT("OR'd tile (0,0) preserved"), A.VisibleTiles[0].IsVisible(0, 0))
113 Вызывает TestTrue(TEXT("OR'd tile (3,3) added"), A.VisibleTiles[0].IsVisible(3, 3))
114 Вызывает TestEqual(TEXT("min non-negative upscale wins"), A.MipLevelToUpscale, 1)
117 Объявляет — FMediaTileVisibilityRequest C;
118 Записывает в C.MipLevelToUpscale значение -1
119 Вызывает A.Merge(C)
120 Вызывает TestEqual(TEXT("disabled upscale does not clobber"), A.MipLevelToUpscale, 1)
123 Объявляет — FMediaTileVisibilityRequest D;
124 Объявляет — FMediaTileSelection SelD(2, 2);
125 Вызывает SelD.SetVisible(0, 1)
126 Вызывает D.VisibleTiles.Add(1, SelD)
127 Вызывает A.Merge(D)
128 Вызывает TestEqual(TEXT("new mip added"), A.VisibleTiles.Num(), 2)
129 Вызывает TestTrue(TEXT("new mip tile present"), A.VisibleTiles[1].IsVisible(0, 1))
131 Возвращает true
```

<a id="sym-451858"></a>

## FMediaTileVisibilityRequestResetTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 137 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMediaTileVisibilityRequestResetTest,"System.Plugins.ImgMedia.TileVisibility.RequestReset",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMediaTileVisibilityRequestResetTest::RunTest(const FString &)
```

AST · строки 137–151

```
139 Объявляет — FMediaTileVisibilityRequest A;
140 Объявляет — FMediaTileSelection Sel(4, 4);
141 Вызывает Sel.SetVisible(0, 0)
142 Вызывает A.VisibleTiles.Add(0, MoveTemp(Sel))
143 Записывает в A.MipLevelToUpscale значение 3
145 Вызывает A.Reset()
147 Вызывает TestEqual(TEXT("VisibleTiles cleared by Reset"), A.VisibleTiles.Num(), 0)
148 Вызывает TestEqual(TEXT("MipLevelToUpscale reset to -1"), A.MipLevelToUpscale, -1)
150 Возвращает true
```

<a id="sym-451859"></a>

## FMediaTileVisibilityRequestDimensionMismatchTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 156 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMediaTileVisibilityRequestDimensionMismatchTest,"System.Plugins.ImgMedia.TileVisibility.RequestDimensionMismatch",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMediaTileVisibilityRequestDimensionMismatchTest::RunTest(const FString &)
```

AST · строки 156–205

```
160 Объявляет — FMediaTileVisibilityRequest A;
161 Объявляет — FMediaTileSelection SelA(4, 4);
162 Вызывает SelA.SetVisible(0, 0)
163 Вызывает A.VisibleTiles.Add(0, MoveTemp(SelA))
165 Объявляет — FMediaTileVisibilityRequest B;
166 Объявляет — FMediaTileSelection SelB(8, 8);
167 Вызывает SelB.SetVisible(7, 7)
168 Вызывает B.VisibleTiles.Add(0, MoveTemp(SelB))
171 Объявляет — FImgMediaTestEnsureScope Scope;
172 Вызывает A.Merge(B)
175 Вызывает TestEqual(TEXT("dim-mismatch keeps larger 8x8 dimensions"), A.VisibleTiles[0].GetDimensions(), FIntPoint(8, 8))
177 Вызывает TestTrue(TEXT("larger selection's tile preserved"), A.VisibleTiles[0].IsVisible(7, 7))
183 Объявляет — FMediaTileVisibilityRequest A;
184 Объявляет — FMediaTileSelection SelA(8, 8);
185 Вызывает SelA.SetVisible(7, 7)
186 Вызывает A.VisibleTiles.Add(0, MoveTemp(SelA))
188 Объявляет — FMediaTileVisibilityRequest B;
189 Объявляет — FMediaTileSelection SelB(4, 4);
190 Вызывает SelB.SetVisible(0, 0)
191 Вызывает B.VisibleTiles.Add(0, MoveTemp(SelB))
194 Объявляет — FImgMediaTestEnsureScope Scope;
195 Вызывает A.Merge(B)
198 Вызывает TestEqual(TEXT("larger existing 8x8 dimensions kept"), A.VisibleTiles[0].GetDimensions(), FIntPoint(8, 8))
200 Вызывает TestTrue(TEXT("existing tile (7,7) preserved"), A.VisibleTiles[0].IsVisible(7, 7))
204 Возвращает true
```

<a id="sym-451860"></a>

## FImgMediaTileVisibilityResolverTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 210 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaTileVisibilityResolverTest,"System.Plugins.ImgMedia.TileVisibility.Resolver",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaTileVisibilityResolverTest::RunTest(const FString &)
```

AST · строки 210–281

```
212 Объявляет — using namespace ImgMediaTileVisibilityTest;
214 Объявляет — FMediaSequenceInfo Info;
215 Записывает в Info.Dim значение FIntPoint(1024, 1024)
216 Записывает в Info.NumMipLevels значение 1
217 Записывает в Info.TilingDescription.TileSize значение FIntPoint(256, 256)
218 Записывает в Info.TilingDescription.TileNum значение FIntPoint(4, 4)
220 Объявляет — FImgMediaTileVisibilityResolver Resolver;
221 Вызывает Resolver.SetSequenceInfo(Info)
223 Объявляет — auto TestGetSnapshot = [this](FImgMediaTileVisibilityResolver& InResolver, const FString& InContext) { const auto Snapshot = InResolver.GetSnapshot(); if (!Snapshot) { AddError(FString::Printf(TEXT("%s: GetSnapshot returned null"), *InContext), 1); } return Snapshot; };
233 Объявляет — TSharedRef<FStubProvider> P1 = MakeShared<FStubProvider>(0, 1, 1, 4, 4);
234 Объявляет — TSharedRef<FStubProvider> P2 = MakeShared<FStubProvider>(0, 2, 2, 4, 4);
235 Вызывает Resolver.RegisterProvider(P1)
236 Вызывает Resolver.RegisterProvider(P2)
237 Вызывает TestEqual(TEXT("two providers registered"), Resolver.NumProviders(), 2)
239 Если (const TSharedPtr<FMediaTileVisibilityRequest, ESPMode::ThreadSafe> Snap = TestGetSnapshot(Resolver, TEXT("Two Providers")))
241   Вызывает TestTrue(TEXT("provider 1 contributed (1,1)"), Snap->VisibleTiles[0].IsVisible(1, 1))
242   Вызывает TestTrue(TEXT("provider 2 contributed (2,2)"), Snap->VisibleTiles[0].IsVisible(2, 2))
246 Если (const TSharedPtr<FMediaTileVisibilityRequest, ESPMode::ThreadSafe> SnapCached = TestGetSnapshot(Resolver, TEXT("Two Providers - Cached")))
248   Вызывает TestTrue(TEXT("cached tile (1,1)"), SnapCached->VisibleTiles[0].IsVisible(1, 1))
252 Записывает в P1->bAlive значение false
253 Вызывает Resolver.InvalidateSnapshot()
254 Если (const TSharedPtr<FMediaTileVisibilityRequest, ESPMode::ThreadSafe> Snap2 = TestGetSnapshot(Resolver, TEXT("Provider Death")))
256   Вызывает TestFalse(TEXT("dead provider's tile gone"), Snap2->VisibleTiles[0].IsVisible(1, 1))
257   Вызывает TestTrue(TEXT("live provider's tile present"), Snap2->VisibleTiles[0].IsVisible(2, 2))
260 Вызывает TestEqual(TEXT("dead provider was pruned"), Resolver.NumProviders(), 1)
263 Вызывает Resolver.UnregisterProvider(P2)
264 Вызывает TestEqual(TEXT("no providers after explicit unregister"), Resolver.NumProviders(), 0)
265 Вызывает Resolver.InvalidateSnapshot()
266 Если (const TSharedPtr<FMediaTileVisibilityRequest, ESPMode::ThreadSafe> Snap3 = TestGetSnapshot(Resolver, TEXT("No Providers")))
268   Вызывает TestEqual(TEXT("snapshot empty after all providers gone"), Snap3->VisibleTiles.Num(), 0)
272 Объявляет — TSharedRef<FStubProvider> P3 = MakeShared<FStubProvider>(0, 0, 0, 4, 4, /*Upscale=*/5);
273 Объявляет — TSharedRef<FStubProvider> P4 = MakeShared<FStubProvider>(0, 0, 0, 4, 4, /*Upscale=*/2);
274 Вызывает Resolver.RegisterProvider(P3)
275 Вызывает Resolver.RegisterProvider(P4)
276 Вызывает Resolver.InvalidateSnapshot()
277 Вызывает TestEqual(TEXT("min non-negative upscale across providers"), Resolver.GetMinimumMipLevelToUpscale(), 2)
280 Возвращает true
```

<a id="sym-451861"></a>

## FImgMediaTileVisibilityResolverTest::RunTest::__anone1363bdf0102

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 224 · function

```
FImgMediaTileVisibilityResolverTest::RunTest::__anone1363bdf0102(FImgMediaTileVisibilityResolver& InResolver, const FString& InContext)
```

Лямбда AST · строки 224–231

```
223 Захват лямбды — [this]
225 Объявляет — const auto Snapshot = InResolver.GetSnapshot();
226 Если (!Snapshot)
228   Вызывает AddError(FString::Printf(TEXT("%s: GetSnapshot returned null"), *InContext), 1)
230 Возвращает Snapshot
```

<a id="sym-451862"></a>

## FImgMediaTileVisibilityResolverConcurrencyTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 286 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaTileVisibilityResolverConcurrencyTest,"System.Plugins.ImgMedia.TileVisibility.Resolver.Concurrency",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaTileVisibilityResolverConcurrencyTest::RunTest(const FString &)
```

AST · строки 286–340

```
288 Объявляет — using namespace ImgMediaTileVisibilityTest;
290 Объявляет — FImgMediaTileVisibilityResolver Resolver;
291 Вызывает Resolver.SetSequenceInfo(MakeTestSequenceInfo())
293 Объявляет — TArray<TSharedRef<FStubProvider>> Providers;
294 Цикл — for (int32 i = 0; i < 4; ++i)
296   Вызывает Providers.Add(MakeShared<FStubProvider>(0, i, i, 4, 4))
297   Вызывает Resolver.RegisterProvider(Providers.Last())
300 Объявляет — constexpr int32 NumWorkers = 4;
301 Объявляет — constexpr int32 IterationsPerWorker = 500;
302 Объявляет — TArray<TFuture<int32>> Results;
303 Вызывает Results.Reserve(NumWorkers)
305 Цикл — for (int32 i = 0; i < NumWorkers; ++i)
307   Вызывает Results.Add(Async(EAsyncExecution::Thread, [&Resolver]() { int32 NullCount = 0; for (int32 j = 0; j < IterationsPerWorker; ++j) { const auto Snap = Resolver.GetSnapshot(); if (!Snap.IsValid()) { ++NullCount; } } return NullCount; }))
322 Цикл — for (int32 j = 0; j < IterationsPerWorker; ++j)
324   Вызывает Resolver.InvalidateSnapshot()
327 Объявляет — int32 TotalNulls = 0;
328 Перебор — for (TFuture<int32>& F : Results)
330   Если (!F.WaitFor(FTimespan::FromSeconds(30)))
332     Вызывает AddError(TEXT("worker did not complete within 30s - possible deadlock"))
333     Возвращает false
335   Обновляет TotalNulls операцией += с F.Get()
337 Вызывает TestEqual(TEXT("no null snapshots returned under contention"), TotalNulls, 0)
339 Возвращает true
```

<a id="sym-451863"></a>

## FImgMediaTileVisibilityResolverConcurrencyTest::RunTest::__anone1363bdf0202

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 308 · function

```
FImgMediaTileVisibilityResolverConcurrencyTest::RunTest::__anone1363bdf0202()
```

Лямбда AST · строки 308–319

```
307 Захват лямбды — [&Resolver]
309 Объявляет — int32 NullCount = 0;
310 Цикл — for (int32 j = 0; j < IterationsPerWorker; ++j)
312   Объявляет — const auto Snap = Resolver.GetSnapshot();
313   Если (!Snap.IsValid())
315     Операция — ++NullCount
318 Возвращает NullCount
```

<a id="sym-451864"></a>

## FImgMediaTileVisibilityResolverNonBlockingTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 345 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaTileVisibilityResolverNonBlockingTest,"System.Plugins.ImgMedia.TileVisibility.Resolver.GameThreadNonBlocking",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaTileVisibilityResolverNonBlockingTest::RunTest(const FString &)
```

AST · строки 345–391

```
347 Объявляет — using namespace ImgMediaTileVisibilityTest;
349 Объявляет — FImgMediaTileVisibilityResolver Resolver;
350 Вызывает Resolver.SetSequenceInfo(MakeTestSequenceInfo())
352 Объявляет — TSharedRef<FBlockingStubProvider> Blocker = MakeShared<FBlockingStubProvider>();
353 Вызывает Resolver.RegisterProvider(Blocker)
355 Объявляет — TFuture<TSharedPtr<FMediaTileVisibilityRequest, ESPMode::ThreadSafe>> WorkerFuture = Async(EAsyncExecution::Thread, [&Resolver]() { return Resolver.GetSnapshot(); });
361 Если (!Blocker->InsideEvent->Wait(5000))
363   Вызывает AddError(TEXT("worker did not reach provider within 5s"))
364   Вызывает Blocker->ReleaseEvent->Trigger()
365   Возвращает false
372 Объявляет — const double StartTime = FPlatformTime::Seconds();
373 Объявляет — TSharedRef<FStubProvider> Other = MakeShared<FStubProvider>(0, 1, 1, 4, 4);
374 Вызывает Resolver.RegisterProvider(Other)
375 Вызывает Resolver.InvalidateSnapshot()
376 Объявляет — const int32 ProviderCount = Resolver.NumProviders();
377 Объявляет — const double Elapsed = FPlatformTime::Seconds() - StartTime;
379 Вызывает TestTrue(TEXT("game thread completed resolver ops while worker in provider (< 0.5s)"), Elapsed < 0.5)
380 Вызывает TestEqual(TEXT("provider count reflects new registration"), ProviderCount, 2)
382 Вызывает Blocker->ReleaseEvent->Trigger()
383 Если (!WorkerFuture.WaitFor(FTimespan::FromSeconds(5)))
385   Вызывает AddError(TEXT("worker did not complete after release"))
386   Возвращает false
388 Вызывает TestTrue(TEXT("worker returned a valid snapshot"), WorkerFuture.Get().IsValid())
390 Возвращает true
```

<a id="sym-451865"></a>

## FImgMediaTileVisibilityResolverNonBlockingTest::RunTest::__anone1363bdf0302

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 357 · function

```
FImgMediaTileVisibilityResolverNonBlockingTest::RunTest::__anone1363bdf0302()
```

Лямбда AST · строки 357–359

```
356 Захват лямбды — [&Resolver]
358 Возвращает Resolver.GetSnapshot()
```

<a id="sym-451866"></a>

## FImgMediaTileVisibilityResolverUnregisterDuringBuildTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 396 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaTileVisibilityResolverUnregisterDuringBuildTest,"System.Plugins.ImgMedia.TileVisibility.Resolver.UnregisterDuringBuild",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaTileVisibilityResolverUnregisterDuringBuildTest::RunTest(const FString &)
```

AST · строки 396–433

```
398 Объявляет — using namespace ImgMediaTileVisibilityTest;
400 Объявляет — FImgMediaTileVisibilityResolver Resolver;
401 Вызывает Resolver.SetSequenceInfo(MakeTestSequenceInfo())
403 Объявляет — TSharedRef<FBlockingStubProvider> Blocker = MakeShared<FBlockingStubProvider>();
404 Вызывает Resolver.RegisterProvider(Blocker)
406 Объявляет — TFuture<TSharedPtr<FMediaTileVisibilityRequest, ESPMode::ThreadSafe>> WorkerFuture = Async(EAsyncExecution::Thread, [&Resolver]() { return Resolver.GetSnapshot(); });
412 Если (!Blocker->InsideEvent->Wait(5000))
414   Вызывает AddError(TEXT("worker did not reach provider within 5s"))
415   Вызывает Blocker->ReleaseEvent->Trigger()
416   Возвращает false
421 Вызывает Resolver.UnregisterProvider(Blocker)
422 Вызывает TestEqual(TEXT("resolver no longer references provider"), Resolver.NumProviders(), 0)
424 Вызывает Blocker->ReleaseEvent->Trigger()
425 Если (!WorkerFuture.WaitFor(FTimespan::FromSeconds(5)))
427   Вызывает AddError(TEXT("worker did not complete after release"))
428   Возвращает false
430 Вызывает TestTrue(TEXT("worker returned a valid snapshot"), WorkerFuture.Get().IsValid())
432 Возвращает true
```

<a id="sym-451867"></a>

## FImgMediaTileVisibilityResolverUnregisterDuringBuildTest::RunTest::__anone1363bdf0402

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 408 · function

```
FImgMediaTileVisibilityResolverUnregisterDuringBuildTest::RunTest::__anone1363bdf0402()
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [&Resolver]
409 Возвращает Resolver.GetSnapshot()
```

<a id="sym-451868"></a>

## FImgMediaSphereProviderTransformTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 438 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaSphereProviderTransformTest,"System.Plugins.ImgMedia.TileVisibility.Resolver.SphereTransform",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaSphereProviderTransformTest::RunTest(const FString &)
```

AST · строки 438–517

```
440 Объявляет — using namespace UE::ImgMediaSphereVisibility::Tests;
442 Объявляет — const FTransform Identity = FTransform::Identity;
443 Объявляет — constexpr float Radius = 50.0f;
444 Объявляет — constexpr float Eps = 1e-3f;
446 Объявляет — auto NearlyEqualUV = [Eps](const FVector2f& A, const FVector2f& B) { return FMath::IsNearlyEqual(A.X, B.X, Eps) && FMath::IsNearlyEqual(A.Y, B.Y, Eps); };
451 Объявляет — auto Roundtrip = [&](const FVector2f& MeshRange, const FVector2f& UV) { const FVector WS = TransformSphericalUVsToLocationWS(MeshRange, Identity, UV, Radius); return TransformDirectionWSToSphericalUVs(MeshRange, Identity, WS.GetSafeNormal()); };
459 Объявляет — const TArray<float> Samples = {0.05f, 0.25f, 0.5f, 0.75f, 0.95f};
463 Объявляет — const FVector2f FullRange(360.f, 180.f);
464 Перебор — for (float U : Samples)
466   Перебор — for (float V : Samples)
468     Объявляет — const FVector2f UV(U, V);
469     Объявляет — const FVector2f Out = Roundtrip(FullRange, UV);
470     Вызывает TestTrue(*FString::Printf(TEXT("full-sphere roundtrip uv=(%.2f,%.2f)"), U, V), NearlyEqualUV(UV, Out))
478 Объявляет — const FVector2f PartialRange(180.f, 90.f);
479 Перебор — for (float U : Samples)
481   Перебор — for (float V : Samples)
483     Объявляет — const FVector2f UV(U, V);
484     Объявляет — const FVector2f Out = Roundtrip(PartialRange, UV);
485     Вызывает TestTrue(*FString::Printf(TEXT("partial-sphere (180,90) roundtrip uv=(%.2f,%.2f)"), U, V), NearlyEqualUV(UV, Out))
494 Объявляет — const FVector2f PartialRange(180.f, 90.f);
497 Объявляет — const FVector OutsideLong(0, -1, 0);
498 Объявляет — const FVector2f UVLong = TransformDirectionWSToSphericalUVs(PartialRange, Identity, OutsideLong);
499 Вызывает TestTrue(TEXT("partial-sphere out-of-longitude produces UV.X > 1"), UVLong.X > 1.0f)
502 Объявляет — const FVector SouthPole(0, 0, -1);
503 Объявляет — const FVector2f UVPole = TransformDirectionWSToSphericalUVs(PartialRange, Identity, SouthPole);
504 Вызывает TestTrue(TEXT("partial-sphere south pole out-of-latitude produces UV.Y > 1"), UVPole.Y > 1.0f)
509 Объявляет — const FVector2f PartialRange(180.f, 90.f);
510 Объявляет — const FVector CenterDir(0, 1, 0);
511 Объявляет — const FVector2f UV = TransformDirectionWSToSphericalUVs(PartialRange, Identity, CenterDir);
512 Вызывает TestTrue(TEXT("partial-sphere center direction inverts to UV ~ (0.5, 0.5)"), NearlyEqualUV(UV, FVector2f(0.5f, 0.5f)))
516 Возвращает true
```

<a id="sym-451869"></a>

## FImgMediaSphereProviderTransformTest::RunTest::__anone1363bdf0502

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 447 · function

```
FImgMediaSphereProviderTransformTest::RunTest::__anone1363bdf0502(const FVector2f& A, const FVector2f& B)
```

Лямбда AST · строки 447–449

```
446 Захват лямбды — [Eps]
448 Возвращает FMath::IsNearlyEqual(A.X, B.X, Eps) && FMath::IsNearlyEqual(A.Y, B.Y, Eps)
```

<a id="sym-451870"></a>

## FImgMediaSphereProviderTransformTest::RunTest::__anone1363bdf0602

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 452 · function

```
FImgMediaSphereProviderTransformTest::RunTest::__anone1363bdf0602(const FVector2f& MeshRange, const FVector2f& UV)
```

Лямбда AST · строки 452–455

```
451 Захват лямбды — [&]
453 Объявляет — const FVector WS = TransformSphericalUVsToLocationWS(MeshRange, Identity, UV, Radius);
454 Возвращает TransformDirectionWSToSphericalUVs(MeshRange, Identity, WS.GetSafeNormal())
```

<a id="sym-451871"></a>

## FImgMediaTileVisibilityResolverIdempotenceTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 522 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaTileVisibilityResolverIdempotenceTest,"System.Plugins.ImgMedia.TileVisibility.Resolver.Idempotence",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaTileVisibilityResolverIdempotenceTest::RunTest(const FString &)
```

AST · строки 522–542

```
524 Объявляет — using namespace ImgMediaTileVisibilityTest;
526 Объявляет — FImgMediaTileVisibilityResolver Resolver;
527 Вызывает Resolver.SetSequenceInfo(MakeTestSequenceInfo())
529 Объявляет — TSharedRef<FStubProvider> P = MakeShared<FStubProvider>(0, 1, 1, 4, 4);
530 Вызывает Resolver.RegisterProvider(P)
531 Вызывает Resolver.RegisterProvider(P)
532 Вызывает Resolver.RegisterProvider(P)
533 Вызывает TestEqual(TEXT("repeated registration of the same provider is idempotent"), Resolver.NumProviders(), 1)
537 Вызывает Resolver.UnregisterProvider(P)
538 Вызывает TestEqual(TEXT("single unregister removes the deduplicated entry"), Resolver.NumProviders(), 0)
541 Возвращает true
```

<a id="sym-451872"></a>

## FImgMediaTileVisibilityResolverClearProvidersTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 547 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaTileVisibilityResolverClearProvidersTest,"System.Plugins.ImgMedia.TileVisibility.Resolver.ClearProviders",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaTileVisibilityResolverClearProvidersTest::RunTest(const FString &)
```

AST · строки 547–574

```
549 Объявляет — using namespace ImgMediaTileVisibilityTest;
551 Объявляет — FImgMediaTileVisibilityResolver Resolver;
552 Вызывает Resolver.SetSequenceInfo(MakeTestSequenceInfo())
554 Объявляет — TSharedRef<FStubProvider> P1 = MakeShared<FStubProvider>(0, 1, 1, 4, 4);
555 Объявляет — TSharedRef<FStubProvider> P2 = MakeShared<FStubProvider>(0, 2, 2, 4, 4);
556 Вызывает Resolver.RegisterProvider(P1)
557 Вызывает Resolver.RegisterProvider(P2)
559 Если (const auto Snap = Resolver.GetSnapshot())
561   Вызывает TestTrue(TEXT("snapshot has providers' contributions before clear"), Snap->VisibleTiles[0].IsVisible(1, 1) && Snap->VisibleTiles[0].IsVisible(2, 2))
565 Вызывает Resolver.ClearProviders()
566 Вызывает TestEqual(TEXT("ClearProviders drops all providers"), Resolver.NumProviders(), 0)
568 Если (const auto Snap = Resolver.GetSnapshot())
570   Вызывает TestEqual(TEXT("snapshot rebuilt empty after clear"), Snap->VisibleTiles.Num(), 0)
573 Возвращает true
```

<a id="sym-451873"></a>

## FImgMediaTileVisibilityResolverSetSequenceInfoInvalidatesTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 579 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaTileVisibilityResolverSetSequenceInfoInvalidatesTest,"System.Plugins.ImgMedia.TileVisibility.Resolver.SetSequenceInfoInvalidates",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaTileVisibilityResolverSetSequenceInfoInvalidatesTest::RunTest(const FString &)
```

AST · строки 579–607

```
581 Объявляет — using namespace ImgMediaTileVisibilityTest;
583 Объявляет — FImgMediaTileVisibilityResolver Resolver;
584 Вызывает Resolver.SetSequenceInfo(MakeTestSequenceInfo())
586 Объявляет — TSharedRef<FStubProvider> P = MakeShared<FStubProvider>(0, 1, 1, 4, 4);
587 Вызывает Resolver.RegisterProvider(P)
589 Объявляет — const auto SnapBefore = Resolver.GetSnapshot();
590 Вызывает TestTrue(TEXT("initial snapshot is valid"), SnapBefore.IsValid())
592 Объявляет — const auto SnapCached = Resolver.GetSnapshot();
593 Вызывает TestEqual(TEXT("cached call returns the same snapshot instance"), SnapCached.Get(), SnapBefore.Get())
597 Объявляет — FMediaSequenceInfo NewInfo = MakeTestSequenceInfo();
598 Записывает в NewInfo.Dim значение FIntPoint(2048, 2048)
599 Вызывает Resolver.SetSequenceInfo(NewInfo)
601 Объявляет — const auto SnapAfter = Resolver.GetSnapshot();
602 Вызывает TestTrue(TEXT("rebuilt snapshot is valid"), SnapAfter.IsValid())
603 Вызывает TestNotEqual(TEXT("SetSequenceInfo invalidates the cached snapshot"), SnapAfter.Get(), SnapBefore.Get())
606 Возвращает true
```

<a id="sym-451874"></a>

## FImgMediaQuadtreeMaxMipLevelTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 612 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaQuadtreeMaxMipLevelTest,"System.Plugins.ImgMedia.TileVisibility.QuadtreeMaxMipLevel",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaQuadtreeMaxMipLevelTest::RunTest(const FString &)
```

AST · строки 612–651

```
614 Объявляет — using UE::ImgMediaProviders::ComputeQuadtreeMaxMipLevel;
619 Вызывает TestEqual(TEXT("16384x8192 / 256, 14 mips: caps at FloorLog2(min(64,32))=5"), ComputeQuadtreeMaxMipLevel(14, FIntPoint(64, 32), /*bIsTiled=*/true), 5)
623 Вызывает TestEqual(TEXT("16x16 tiles, 5 mips: cap = 4"), ComputeQuadtreeMaxMipLevel(5, FIntPoint(16, 16), true), 4)
627 Вызывает TestEqual(TEXT("16x16 tiles, 3 mips: NumMipLevels-1 wins"), ComputeQuadtreeMaxMipLevel(3, FIntPoint(16, 16), true), 2)
631 Вызывает TestEqual(TEXT("8x2 tiles: cap = log2(2) = 1"), ComputeQuadtreeMaxMipLevel(10, FIntPoint(8, 2), true), 1)
635 Вызывает TestEqual(TEXT("1x1 tiles: cap = 0"), ComputeQuadtreeMaxMipLevel(5, FIntPoint(1, 1), true), 0)
639 Вызывает TestEqual(TEXT("non-tiled, 5 mips: cap = 4"), ComputeQuadtreeMaxMipLevel(5, FIntPoint(1, 1), /*bIsTiled=*/false), 4)
641 Вызывает TestEqual(TEXT("non-tiled, 1 mip: cap = 0"), ComputeQuadtreeMaxMipLevel(1, FIntPoint(1, 1), false), 0)
645 Вызывает TestEqual(TEXT("0 mips floors at 0"), ComputeQuadtreeMaxMipLevel(0, FIntPoint(4, 4), true), 0)
647 Вызывает TestEqual(TEXT("zero tile counts treated as 1 to avoid FloorLog2(0)"), ComputeQuadtreeMaxMipLevel(5, FIntPoint(0, 0), true), 0)
650 Возвращает true
```

<a id="sym-451875"></a>

## FImgMediaEmitVisibilityAboveQuadtreeCapTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 656 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaEmitVisibilityAboveQuadtreeCapTest,"System.Plugins.ImgMedia.TileVisibility.EmitVisibilityAboveQuadtreeCap",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaEmitVisibilityAboveQuadtreeCapTest::RunTest(const FString &)
```

AST · строки 656–721

```
658 Объявляет — using UE::ImgMediaProviders::EmitVisibilityAboveQuadtreeCap;
660 Объявляет — const FIntPoint Dim(16384, 8192);
661 Объявляет — const FIntPoint TileSize(256, 256);
662 Объявляет — constexpr int32 MaxLevel = 5;
666 Объявляет — FMediaTileVisibilityRequest Req;
667 Вызывает EmitVisibilityAboveQuadtreeCap(Dim, TileSize, MaxLevel, FIntVector2(13, 13), Req)
668 Вызывает TestEqual(TEXT("far view emits one mip entry"), Req.VisibleTiles.Num(), 1)
669 Вызывает TestTrue(TEXT("mip 13 emitted"), Req.VisibleTiles.Contains(13))
670 Вызывает TestEqual(TEXT("mip 13 single-tile dimensions"), Req.VisibleTiles[13].GetDimensions(), FIntPoint(1, 1))
672 Вызывает TestTrue(TEXT("mip 13 (0,0) marked visible"), Req.VisibleTiles[13].IsVisible(0, 0))
679 Объявляет — FMediaTileVisibilityRequest Req;
680 Вызывает EmitVisibilityAboveQuadtreeCap(Dim, TileSize, MaxLevel, FIntVector2(2, 7), Req)
681 Вызывает TestEqual(TEXT("range [2,7] emits mips 6 and 7"), Req.VisibleTiles.Num(), 2)
682 Вызывает TestTrue(TEXT("mip 6 emitted"), Req.VisibleTiles.Contains(6))
683 Вызывает TestTrue(TEXT("mip 7 emitted"), Req.VisibleTiles.Contains(7))
684 Вызывает TestFalse(TEXT("mip 5 not emitted (quadtree's domain)"), Req.VisibleTiles.Contains(5))
690 Объявляет — FMediaTileVisibilityRequest Req;
691 Вызывает EmitVisibilityAboveQuadtreeCap(Dim, TileSize, MaxLevel, FIntVector2(0, 5), Req)
692 Вызывает TestEqual(TEXT("range [0,5] emits nothing"), Req.VisibleTiles.Num(), 0)
697 Объявляет — FMediaTileVisibilityRequest Req;
698 Вызывает EmitVisibilityAboveQuadtreeCap(Dim, TileSize, MaxLevel, FIntVector2(13, 13), Req)
699 Вызывает EmitVisibilityAboveQuadtreeCap(Dim, TileSize, MaxLevel, FIntVector2(13, 13), Req)
700 Вызывает TestEqual(TEXT("repeated emit stays at one mip entry"), Req.VisibleTiles.Num(), 1)
701 Вызывает TestTrue(TEXT("mip 13 still (0,0) visible"), Req.VisibleTiles[13].IsVisible(0, 0))
708 Объявляет — FMediaTileVisibilityRequest Req;
709 Вызывает EmitVisibilityAboveQuadtreeCap(FIntPoint(4096, 256), FIntPoint(256, 256), /*MaxLevel=*/0, FIntVector2(3, 3), Req)
711 Вызывает TestTrue(TEXT("asymmetric mip 3 emitted"), Req.VisibleTiles.Contains(3))
712 Вызывает TestEqual(TEXT("asymmetric dims reflect remaining X-axis tiles"), Req.VisibleTiles[3].GetDimensions(), FIntPoint(2, 1))
714 Вызывает TestTrue(TEXT("asymmetric mip 3 tile (0,0) visible"), Req.VisibleTiles[3].IsVisible(0, 0))
716 Вызывает TestTrue(TEXT("asymmetric mip 3 tile (1,0) visible"), Req.VisibleTiles[3].IsVisible(1, 0))
720 Возвращает true
```

<a id="sym-451876"></a>

## FMediaTextureTrackerCleanupTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 726 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMediaTextureTrackerCleanupTest,"System.Plugins.ImgMedia.TileVisibility.TextureTrackerCleanup",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMediaTextureTrackerCleanupTest::RunTest(const FString &)
```

AST · строки 726–756

```
730 Объявляет — TStrongObjectPtr<UMediaTexture> Texture(NewObject<UMediaTexture>());
732 Объявляет — FMediaTextureTracker& Tracker = FMediaTextureTracker::Get();
733 Объявляет — const int32 BaselineTextureCount = Tracker.GetTextures().Num();
735 Объявляет — auto ContainsTexture = [&Texture](const TArray<TWeakObjectPtr<UMediaTexture>>& Textures) { return Textures.ContainsByPredicate( [&Texture](const TWeakObjectPtr<UMediaTexture>& W) { return W.Get() == Texture.Get(); }); };
741 Объявляет — FMediaTextureTrackerObjectPtr Info = MakeShared<FMediaTextureTrackerObject, ESPMode::ThreadSafe>();
743 Вызывает Tracker.RegisterTexture(Info, Texture.Get())
744 Вызывает TestTrue(TEXT("texture appears in GetTextures after register"), ContainsTexture(Tracker.GetTextures()))
745 Вызывает TestNotNull(TEXT("GetObjects returns the registration after register"), Tracker.GetObjects(Texture.Get()))
747 Вызывает Tracker.UnregisterTexture(Info, Texture.Get())
748 Вызывает TestFalse(TEXT("texture removed from GetTextures after last consumer unregisters"), ContainsTexture(Tracker.GetTextures()))
750 Вызывает TestTrue(TEXT("GetObjects returns nullptr after last consumer unregisters"), Tracker.GetObjects(Texture.Get()) == nullptr)
752 Вызывает TestEqual(TEXT("baseline texture count restored - no entry leaked"), Tracker.GetTextures().Num(), BaselineTextureCount)
755 Возвращает true
```

<a id="sym-451877"></a>

## FMediaTextureTrackerCleanupTest::RunTest::__anone1363bdf0702

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 736 · function

```
FMediaTextureTrackerCleanupTest::RunTest::__anone1363bdf0702(const TArray<TWeakObjectPtr<UMediaTexture>>& Textures)
```

Лямбда AST · строки 736–739

```
735 Захват лямбды — [&Texture]
737 Возвращает Textures.ContainsByPredicate( [&Texture](const TWeakObjectPtr<UMediaTexture>& W) { return W.Get() == Texture.Get(); })
```

<a id="sym-451878"></a>

## FMediaTextureTrackerCleanupTest::RunTest::__anone1363bdf0702::__anone1363bdf0802

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 738 · function

```
FMediaTextureTrackerCleanupTest::RunTest::__anone1363bdf0702::__anone1363bdf0802(const TWeakObjectPtr<UMediaTexture>& W)
```

Лямбда AST · строки 738–738

```
738 Захват лямбды — [&Texture]
738 Возвращает W.Get() == Texture.Get()
```

<a id="sym-451879"></a>

## FMediaTextureTrackerNullUnregisterCleanupTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 761 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMediaTextureTrackerNullUnregisterCleanupTest,"System.Plugins.ImgMedia.TileVisibility.TextureTrackerNullUnregisterCleanup",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMediaTextureTrackerNullUnregisterCleanupTest::RunTest(const FString &)
```

AST · строки 761–780

```
763 Объявляет — TStrongObjectPtr<UMediaTexture> Texture(NewObject<UMediaTexture>());
764 Объявляет — FMediaTextureTracker& Tracker = FMediaTextureTracker::Get();
765 Объявляет — const int32 BaselineTextureCount = Tracker.GetTextures().Num();
767 Объявляет — FMediaTextureTrackerObjectPtr Info = MakeShared<FMediaTextureTrackerObject, ESPMode::ThreadSafe>();
768 Вызывает Tracker.RegisterTexture(Info, Texture.Get())
772 Вызывает Tracker.UnregisterTexture(Info, nullptr)
774 Вызывает TestTrue(TEXT("GetObjects returns nullptr after null-unregister"), Tracker.GetObjects(Texture.Get()) == nullptr)
776 Вызывает TestEqual(TEXT("baseline texture count restored after null-unregister"), Tracker.GetTextures().Num(), BaselineTextureCount)
779 Возвращает true
```

<a id="sym-451880"></a>

## FMediaTextureTrackerBroadcastInfoTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 785 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMediaTextureTrackerBroadcastInfoTest,"System.Plugins.ImgMedia.TileVisibility.TextureTrackerBroadcastInfo",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMediaTextureTrackerBroadcastInfoTest::RunTest(const FString &)
```

AST · строки 785–825

```
787 Объявляет — TStrongObjectPtr<UMediaTexture> Texture(NewObject<UMediaTexture>());
788 Объявляет — FMediaTextureTracker& Tracker = FMediaTextureTracker::Get();
789 Объявляет — FMediaTextureTrackerObjectPtr Info = MakeShared<FMediaTextureTrackerObject, ESPMode::ThreadSafe>();
791 Объявляет — UMediaTexture* CapturedRegisterTexture = nullptr;
792 Объявляет — FMediaTextureTrackerObjectPtr CapturedRegisterInfo;
793 Объявляет — UMediaTexture* CapturedUnregisterTexture = nullptr;
794 Объявляет — FMediaTextureTrackerObjectPtr CapturedUnregisterInfo;
796 Объявляет — const FDelegateHandle RegHandle = Tracker.OnObjectRegistered().AddLambda( [&](TObjectPtr<UMediaTexture> T, const FMediaTextureTrackerObjectPtr& I) { CapturedRegisterTexture = T; CapturedRegisterInfo = I; });
802 Объявляет — const FDelegateHandle UnregHandle = Tracker.OnObjectUnregistered().AddLambda( [&](TObjectPtr<UMediaTexture> T, const FMediaTextureTrackerObjectPtr& I) { CapturedUnregisterTexture = T; CapturedUnregisterInfo = I; });
809 Вызывает Tracker.RegisterTexture(Info, Texture.Get())
810 Вызывает TestEqual(TEXT("OnObjectRegistered receives the correct texture"), CapturedRegisterTexture, Texture.Get())
812 Вызывает TestTrue(TEXT("OnObjectRegistered receives the correct info"), CapturedRegisterInfo == Info)
815 Вызывает Tracker.UnregisterTexture(Info, Texture.Get())
816 Вызывает TestEqual(TEXT("OnObjectUnregistered receives the correct texture"), CapturedUnregisterTexture, Texture.Get())
818 Вызывает TestTrue(TEXT("OnObjectUnregistered receives the correct info"), CapturedUnregisterInfo == Info)
821 Вызывает Tracker.OnObjectRegistered().Remove(RegHandle)
822 Вызывает Tracker.OnObjectUnregistered().Remove(UnregHandle)
824 Возвращает true
```

<a id="sym-451881"></a>

## FMediaTextureTrackerBroadcastInfoTest::RunTest::__anone1363bdf0902

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 798 · function

```
FMediaTextureTrackerBroadcastInfoTest::RunTest::__anone1363bdf0902(TObjectPtr<UMediaTexture> T, const FMediaTextureTrackerObjectPtr& I)
```

Лямбда AST · строки 798–801

```
797 Захват лямбды — [&]
799 Записывает в CapturedRegisterTexture значение T
800 Записывает в CapturedRegisterInfo значение I
```

<a id="sym-451882"></a>

## FMediaTextureTrackerBroadcastInfoTest::RunTest::__anone1363bdf0a02

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 804 · function

```
FMediaTextureTrackerBroadcastInfoTest::RunTest::__anone1363bdf0a02(TObjectPtr<UMediaTexture> T, const FMediaTextureTrackerObjectPtr& I)
```

Лямбда AST · строки 804–807

```
803 Захват лямбды — [&]
805 Записывает в CapturedUnregisterTexture значение T
806 Записывает в CapturedUnregisterInfo значение I
```

<a id="sym-451883"></a>

## FImgMediaTileVisibilityResolverBroadcastRegisterRaceTest::RunTest

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 830 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FImgMediaTileVisibilityResolverBroadcastRegisterRaceTest,"System.Plugins.ImgMedia.TileVisibility.Resolver.BroadcastRegisterRace",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FImgMediaTileVisibilityResolverBroadcastRegisterRaceTest::RunTest(const FString &)
```

AST · строки 830–879

```
832 Объявляет — using namespace ImgMediaTileVisibilityTest;
834 Объявляет — FImgMediaTileVisibilityResolver Resolver;
835 Вызывает Resolver.SetSequenceInfo(MakeTestSequenceInfo())
837 Объявляет — TSharedRef<FStubProvider> P = MakeShared<FStubProvider>(0, 1, 1, 4, 4);
838 Вызывает Resolver.RegisterProvider(P)
847 Объявляет — constexpr int32 Iterations = 2000;
848 Объявляет — constexpr double TimeoutSec = 10.0;
850 Объявляет — TFuture<void> Broadcaster = Async(EAsyncExecution::Thread, [&P]() { for (int32 i = 0; i < Iterations; ++i) { P->BroadcastOnInputsChanged(); } });
858 Объявляет — TFuture<void> Cycler = Async(EAsyncExecution::Thread, [&Resolver, &P]() { for (int32 i = 0; i < Iterations; ++i) { Resolver.UnregisterProvider(P); Resolver.RegisterProvider(P); } });
867 Если (!Broadcaster.WaitFor(FTimespan::FromSeconds(TimeoutSec)))
869   Вызывает AddError(TEXT("broadcaster did not complete within 10s - lock-order regression between provider mutex and resolver mutex"))
870   Возвращает false
872 Если (!Cycler.WaitFor(FTimespan::FromSeconds(TimeoutSec)))
874   Вызывает AddError(TEXT("cycler did not complete within 10s - lock-order regression between resolver mutex and provider mutex"))
875   Возвращает false
878 Возвращает true
```

<a id="sym-451884"></a>

## FImgMediaTileVisibilityResolverBroadcastRegisterRaceTest::RunTest::__anone1363bdf0b02

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 851 · function

```
FImgMediaTileVisibilityResolverBroadcastRegisterRaceTest::RunTest::__anone1363bdf0b02()
```

Лямбда AST · строки 851–856

```
850 Захват лямбды — [&P]
852 Цикл — for (int32 i = 0; i < Iterations; ++i)
854   Вызывает P->BroadcastOnInputsChanged()
```

<a id="sym-451885"></a>

## FImgMediaTileVisibilityResolverBroadcastRegisterRaceTest::RunTest::__anone1363bdf0c02

Plugins/Media/ImgMedia/Source/ImgMedia/Private/Tests/ImgMediaTileVisibilityResolverTest.cpp, строка 859 · function

```
FImgMediaTileVisibilityResolverBroadcastRegisterRaceTest::RunTest::__anone1363bdf0c02()
```

Лямбда AST · строки 859–865

```
858 Захват лямбды — [&Resolver, &P]
860 Цикл — for (int32 i = 0; i < Iterations; ++i)
862   Вызывает Resolver.UnregisterProvider(P)
863   Вызывает Resolver.RegisterProvider(P)
```

<a id="sym-451886"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Media/ImgMedia/Source/ImgMedia/Public/IImgMediaModule.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnImgMediaPlayerCreated,const TSharedPtr<FImgMediaPlayer> &)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnImgMediaPlayerCreated,const TSharedPtr<FImgMediaPlayer> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-451887"></a>

## IImgMediaModule::Get

Plugins/Media/ImgMedia/Source/ImgMedia/Public/IImgMediaModule.h, строка 39 · function

```
IImgMediaModule & IImgMediaModule::Get()
```

Границы Ctags · строки 39–48

```
41 Объявляет — static IImgMediaModule* ImgMediaModulePtr = nullptr;
42 Если (!ImgMediaModulePtr)
44   Записывает в ImgMediaModulePtr значение FModuleManager::LoadModulePtr<IImgMediaModule>("ImgMedia")
47 Возвращает *ImgMediaModulePtr
```

<a id="sym-451888"></a>

## IImgMediaModule::CreatePlayer

Plugins/Media/ImgMedia/Source/ImgMedia/Public/IImgMediaModule.h, строка 56 · prototype

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> IImgMediaModule::CreatePlayer(IMediaEventSink & EventHandler)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-451889"></a>

## IImgMediaModule::GetSceneViewExtension

Plugins/Media/ImgMedia/Source/ImgMedia/Public/IImgMediaModule.h, строка 59 · prototype

```
const TSharedPtr<FImgMediaSceneViewExtension,ESPMode::ThreadSafe> & IImgMediaModule::GetSceneViewExtension() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-451890"></a>

## IImgMediaModule::~IImgMediaModule

Plugins/Media/ImgMedia/Source/ImgMedia/Public/IImgMediaModule.h, строка 63 · prototype

```
IImgMediaModule::~IImgMediaModule()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-451891"></a>

## IImgMediaModule::GetGlobalCache

Plugins/Media/ImgMedia/Source/ImgMedia/Public/IImgMediaModule.h, строка 73 · function

```
FImgMediaGlobalCache * IImgMediaModule::GetGlobalCache()
```

Возвращает результат GlobalCache.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает GlobalCache.Get()
```

<a id="sym-451892"></a>

## FImgMediaGlobalCache::FImgMediaGlobalCache

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 27 · prototype

```
UE_API FImgMediaGlobalCache::FImgMediaGlobalCache()
```

[Разбор связанной реализации](symbols-0452.md#sym-451360)

Комментарий исходника

```
Constructor.
```

<a id="sym-451893"></a>

## FImgMediaGlobalCache::~FImgMediaGlobalCache

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 32 · prototype

```
UE_API FImgMediaGlobalCache::~FImgMediaGlobalCache()
```

[Разбор связанной реализации](symbols-0452.md#sym-451361)

Комментарий исходника

```
Desctructor.
```

<a id="sym-451894"></a>

## FImgMediaGlobalCache::Initialize

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 37 · prototype

```
UE_API void FImgMediaGlobalCache::Initialize()
```

[Разбор связанной реализации](symbols-0452.md#sym-451362)

Комментарий исходника

```
Initialize the cache.
```

<a id="sym-451895"></a>

## FImgMediaGlobalCache::Shutdown

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 42 · prototype

```
UE_API void FImgMediaGlobalCache::Shutdown()
```

[Разбор связанной реализации](symbols-0452.md#sym-451363)

Комментарий исходника

```
Shut down the cache.
```

<a id="sym-451896"></a>

## FImgMediaGlobalCache::AddFrame

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 53 · prototype

```
UE_API void FImgMediaGlobalCache::AddFrame(const FString & FileName,const FName & Sequence,int32 Index,const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> & Frame,bool bAdjustSizeForMipMaps=false)
```

[Разбор связанной реализации](symbols-0452.md#sym-451364)

Комментарий исходника

```
Adds a frame to the cache.

@param	FileName		Filename of frame to add.
@param	Sequence		Indentifying name of this sequence.
@param	Index			Index of frame to add.
@param	Frame			Actual frame to add.
@param	bAdjustSizeForMipMaps	Whether this frame needs size adjustments for mip maps in separate folders.
```

<a id="sym-451897"></a>

## FImgMediaGlobalCache::Contains

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 61 · prototype

```
UE_API bool FImgMediaGlobalCache::Contains(const FName & Sequence,int32 Index)
```

[Разбор связанной реализации](symbols-0452.md#sym-451366)

Комментарий исходника

```
Check whether the entry with the specified sequence and index is present.

@param	Sequence		Indentifying name of this sequence.
@param	Index			Index of frame to touch.
```

<a id="sym-451898"></a>

## FImgMediaGlobalCache::FindAndTouch

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 69 · prototype

```
UE_API TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> * FImgMediaGlobalCache::FindAndTouch(const FName & Sequence,int32 Index)
```

[Разбор связанной реализации](symbols-0452.md#sym-451367)

Комментарий исходника

```
Find the entry with the specified sequence and index and mark it as the most recently used.

@param	Sequence		Indentifying name of this sequence.
@param	Index			Index of frame to touch.
```

<a id="sym-451899"></a>

## FImgMediaGlobalCache::GetIndices

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 77 · prototype

```
UE_API void FImgMediaGlobalCache::GetIndices(const FName & Sequence,TArray<int32> & OutIndices) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451368)

Комментарий исходника

```
Find the indices of all cached entries of a particular sequence.

@param	Sequence		Indentifying name of this sequence.
@param OutIndices Will contain the collection of indices.
```

<a id="sym-451900"></a>

## FImgMediaGlobalCache::EmptyCache

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 82 · prototype

```
UE_API void FImgMediaGlobalCache::EmptyCache()
```

[Разбор связанной реализации](symbols-0452.md#sym-451369)

Комментарий исходника

```
Empties the cache.
```

<a id="sym-451901"></a>

## FImgMediaGlobalCache::GetCurrentSize

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 87 · function

```
SIZE_T FImgMediaGlobalCache::GetCurrentSize() const
```

AST · строки 87–87

```
87 Возвращает CurrentSize
```

<a id="sym-451902"></a>

## FImgMediaGlobalCache::GetMaxSize

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 92 · function

```
SIZE_T FImgMediaGlobalCache::GetMaxSize() const
```

AST · строки 92–92

```
92 Возвращает MaxSize
```

<a id="sym-451903"></a>

## FImgMediaGlobalCache::FImgMediaGlobalCacheEntry::FImgMediaGlobalCacheEntry

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 118 · function

```
FImgMediaGlobalCache::FImgMediaGlobalCacheEntry::FImgMediaGlobalCacheEntry(const FString & InFileName,SIZE_T InFrameSize,int32 InIndex,const TSharedPtr<FImgMediaFrame,ESPMode::ThreadSafe> & InFrame)
```

AST · строки 118–128

```
119 Инициализирует — : FileName(InFileName) , FrameSize(InFrameSize) , Index(InIndex) , Frame(InFrame) , LessRecent(nullptr) , LessRecentSequence(nullptr) , MoreRecent(nullptr) , MoreRecentSequence(nullptr)
127 Пустое тело функции.
```

<a id="sym-451904"></a>

## FImgMediaGlobalCache::EnforceMaxSize

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 170 · prototype

```
UE_API void FImgMediaGlobalCache::EnforceMaxSize(SIZE_T Extra)
```

[Разбор связанной реализации](symbols-0452.md#sym-451370)

Комментарий исходника

```
Empties the cache until the current size + Extra <= the max size of the cache.
```

<a id="sym-451905"></a>

## FImgMediaGlobalCache::Remove

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 178 · prototype

```
UE_API void FImgMediaGlobalCache::Remove(const FName & Sequence,FImgMediaGlobalCacheEntry & Entry)
```

[Разбор связанной реализации](symbols-0452.md#sym-451371)

Комментарий исходника

```
Removes an entry from the cache and deletes the entry.

@param	Sequence		Indentifying name of this sequence.
@param	Entry			Entry to remove.
```

<a id="sym-451906"></a>

## FImgMediaGlobalCache::MarkAsRecent

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 187 · prototype

```
UE_API void FImgMediaGlobalCache::MarkAsRecent(const FName & Sequence,FImgMediaGlobalCacheEntry & Entry)
```

[Разбор связанной реализации](symbols-0452.md#sym-451372)

Комментарий исходника

```
Inserts an entry into the cache as the most recent entry.
Assumes the entry is not already in the cache.

@param	Sequence		Indentifying name of this sequence.
@param	Entry			Entry to mark as recent.
```

<a id="sym-451907"></a>

## FImgMediaGlobalCache::Unlink

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 195 · prototype

```
UE_API void FImgMediaGlobalCache::Unlink(const FName & Sequence,FImgMediaGlobalCacheEntry & Entry)
```

[Разбор связанной реализации](symbols-0452.md#sym-451373)

Комментарий исходника

```
Removes an entry from the cache but does not delete the entry.

@param	Sequence		Indentifying name of this sequence.
@param	Entry			Entry to remove.
```

<a id="sym-451908"></a>

## FImgMediaGlobalCache::Empty

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 202 · prototype

```
UE_API void FImgMediaGlobalCache::Empty()
```

[Разбор связанной реализации](symbols-0452.md#sym-451374)

Комментарий исходника

```
Empties the cache.

Assumes CriticalSection is already locked.
```

<a id="sym-451909"></a>

## FImgMediaGlobalCache::UpdateSettings

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 207 · prototype

```
UE_API void FImgMediaGlobalCache::UpdateSettings(const UImgMediaSettings * Settings)
```

[Разбор связанной реализации](symbols-0452.md#sym-451375)

Комментарий исходника

```
Updates our settings from ImgMediaAsettings.
```

<a id="sym-451910"></a>

## FImgMediaGlobalCache::OnDirectoryChanged

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaGlobalCache.h, строка 214 · prototype

```
UE_API void FImgMediaGlobalCache::OnDirectoryChanged(const TArray<FFileChangeData> & InFileChanges)
```

[Разбор связанной реализации](symbols-0452.md#sym-451376)

Комментарий исходника

```
Called when one of our source files changes.
```

<a id="sym-451911"></a>

## FImgMediaSceneViewExtension::FImgMediaSceneViewExtension

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSceneViewExtension.h, строка 41 · prototype

```
FImgMediaSceneViewExtension::FImgMediaSceneViewExtension(const FAutoRegister & AutoReg)
```

[Разбор связанной реализации](symbols-0452.md#sym-451404)

<a id="sym-451912"></a>

## FImgMediaSceneViewExtension::GetViewInfos

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSceneViewExtension.h, строка 53 · prototype

```
TArray<FImgMediaViewInfo> FImgMediaSceneViewExtension::GetViewInfos(EMediaTextureTargetViewResolution InTargetViewResolutionMask) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451406)

Комментарий исходника

```
Select the appropriate set(s) of cached view infos based on the target resolution mask.
When DisplayResolution is requested but the display-resolution cache is empty (which is
the common case where render resolution equals display resolution), the render-resolution
cache is returned instead. Callers that need to distinguish the two cases must check the
cache state externally - this method does not signal which set was actually returned.
@param InTargetViewResolutionMask Mask to select the set of view infos.
@return Combined ViewInfos.
```

<a id="sym-451913"></a>

## FImgMediaSceneViewExtension::BeginRenderViewFamily

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSceneViewExtension.h, строка 56 · prototype

```
void FImgMediaSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0452.md#sym-451407)

Комментарий исходника

```
~ Begin ISceneViewExtension
```

<a id="sym-451914"></a>

## FImgMediaSceneViewExtension::GetPriority

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSceneViewExtension.h, строка 57 · prototype

```
int32 FImgMediaSceneViewExtension::GetPriority() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451408)

<a id="sym-451915"></a>

## FImgMediaSceneViewExtension::CacheViewInfo_NoLock

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSceneViewExtension.h, строка 62 · prototype

```
void FImgMediaSceneViewExtension::CacheViewInfo_NoLock(FSceneViewFamily & InViewFamily,const FSceneView & View)
```

[Разбор связанной реализации](symbols-0452.md#sym-451409)

Комментарий исходника

```
Cache camera view information for the current frame. Caller must hold ViewInfosMutex.
```

<a id="sym-451916"></a>

## FImgMediaSceneViewExtension::ResetViewInfoCache_NoLock

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSceneViewExtension.h, строка 65 · prototype

```
void FImgMediaSceneViewExtension::ResetViewInfoCache_NoLock()
```

[Разбор связанной реализации](symbols-0452.md#sym-451410)

Комментарий исходника

```
Reset the view info cache. Caller must hold ViewInfosMutex.
```

<a id="sym-451917"></a>

## UImgMediaSource::UImgMediaSource

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 53 · prototype

```
UE_API UImgMediaSource::UImgMediaSource()
```

[Разбор связанной реализации](symbols-0452.md#sym-451291)

Комментарий исходника

```
Default constructor.
```

<a id="sym-451918"></a>

## UImgMediaSource::GetProxies

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 102 · prototype

```
UE_API void UImgMediaSource::GetProxies(TArray<FString> & OutProxies) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451292)

Комментарий исходника

```
Get the names of available proxy directories.

@param OutProxies Will contain the names of available proxy directories, if any.
@see GetSequencePath
```

<a id="sym-451919"></a>

## UImgMediaSource::GetSequencePath

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 111 · prototype

```
UE_API const FString UImgMediaSource::GetSequencePath() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451293)

Комментарий исходника

```
Get the path to the image sequence directory to be played. Supported tokens will be expanded.

@return The file path.
@see SetSequencePath
```

<a id="sym-451920"></a>

## UImgMediaSource::SetSequencePath

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 120 · prototype

```
UE_API void UImgMediaSource::SetSequencePath(const FString & Path)
```

[Разбор связанной реализации](symbols-0452.md#sym-451294)

Комментарий исходника

```
Set the path to the image sequence directory this source represents.

@param Path The path to an image file in the desired directory.
@see GetSequencePath
```

<a id="sym-451921"></a>

## UImgMediaSource::SetTokenizedSequencePath

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 129 · prototype

```
UE_API void UImgMediaSource::SetTokenizedSequencePath(const FString & Path)
```

[Разбор связанной реализации](symbols-0452.md#sym-451295)

Комментарий исходника

```
Set the path to the image sequence directory this source represents.

@param Path The path to the desired image sequence directory. May contain supported tokens.
@see GetSequencePath
```

<a id="sym-451922"></a>

## UImgMediaSource::AddTargetObject

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 140 · prototype

```
UE_API void UImgMediaSource::AddTargetObject(AActor * InActor)
```

[Разбор связанной реализации](symbols-0452.md#sym-451298)

Комментарий исходника

```
Deprecated. Tile-visibility registration has moved to FMediaTextureTracker; consumers
populate FMediaTextureTrackerObject::TileVisibilityProvider (or the legacy enum fields)
directly instead of registering actors against the source. This function is now a no-op.

@param InActor Ignored.
```

<a id="sym-451923"></a>

## UImgMediaSource::RemoveTargetObject

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 149 · prototype

```
UE_API void UImgMediaSource::RemoveTargetObject(AActor * InActor)
```

[Разбор связанной реализации](symbols-0452.md#sym-451299)

Комментарий исходника

```
Deprecated. Pair to AddTargetObject; now a no-op for the same reason.

@param InActor Ignored.
```

<a id="sym-451924"></a>

## UImgMediaSource::GetMediaOption

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 156 · prototype

```
UE_API bool UImgMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451300)

<a id="sym-451925"></a>

## UImgMediaSource::GetMediaOption

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 157 · prototype

```
UE_API int64 UImgMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451301)

<a id="sym-451926"></a>

## UImgMediaSource::GetMediaOption

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 158 · prototype

```
UE_API FString UImgMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451302)

<a id="sym-451927"></a>

## UImgMediaSource::GetMediaOption

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 159 · prototype

```
UE_API TSharedPtr<FDataContainer,ESPMode::ThreadSafe> UImgMediaSource::GetMediaOption(const FName & Key,const TSharedPtr<FDataContainer,ESPMode::ThreadSafe> & DefaultValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-451928"></a>

## UImgMediaSource::HasMediaOption

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 160 · prototype

```
UE_API bool UImgMediaSource::HasMediaOption(const FName & Key) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451304)

<a id="sym-451929"></a>

## UImgMediaSource::GetUrl

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 166 · prototype

```
UE_API FString UImgMediaSource::GetUrl() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451305)

<a id="sym-451930"></a>

## UImgMediaSource::Validate

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 167 · prototype

```
UE_API bool UImgMediaSource::Validate() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451306)

<a id="sym-451931"></a>

## UImgMediaSource::GetDetailsPanelInfoElements

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 170 · prototype

```
UE_API void UImgMediaSource::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

[Разбор связанной реализации](symbols-0452.md#sym-451307)

<a id="sym-451932"></a>

## UImgMediaSource::PostEditChangeProperty

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 172 · prototype

```
UE_API void UImgMediaSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0452.md#sym-451308)

<a id="sym-451933"></a>

## UImgMediaSource::Serialize

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 179 · prototype

```
UE_API void UImgMediaSource::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0452.md#sym-451310)

<a id="sym-451934"></a>

## UImgMediaSource::ExpandSequencePathTokens

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 184 · prototype

```
UE_API FString UImgMediaSource::ExpandSequencePathTokens(const FString & InPath)
```

[Разбор связанной реализации](symbols-0452.md#sym-451296)

Комментарий исходника

```
Returns the path after replacing the supported tokens
```

<a id="sym-451935"></a>

## UImgMediaSource::SanitizeTokenizedSequencePath

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 187 · prototype

```
UE_API FString UImgMediaSource::SanitizeTokenizedSequencePath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0452.md#sym-451297)

Комментарий исходника

```
Returns a sanitized sequence path, but without expanding the tokens tokens
```

<a id="sym-451936"></a>

## UImgMediaSource::IsPathUnderBasePath

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 190 · prototype

```
UE_API bool UImgMediaSource::IsPathUnderBasePath(const FString & InPath,const FString & InBasePath,FString & OutRelativePath)
```

[Разбор связанной реализации](symbols-0452.md#sym-451311)

Комментарий исходника

```
Returns true if InPath is under InBasePath. If so, fills out OutRelativePath with the relative path between them
```

<a id="sym-451937"></a>

## UImgMediaSource::GetFullPath

Plugins/Media/ImgMedia/Source/ImgMedia/Public/ImgMediaSource.h, строка 195 · prototype

```
UE_API FString UImgMediaSource::GetFullPath() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451309)

Комментарий исходника

```
Get the full path to the image sequence.
```

<a id="sym-451938"></a>

## UAssetDefinition_ImgMediaSource::GetAssetDisplayName

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/AssetDefinition/AssetDefinition_ImgMediaSource.h, строка 14 · function

```
FText UAssetDefinition_ImgMediaSource::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_ImgMediaSource", "Img Media Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_ImgMediaSource", "Img Media Source")
```

<a id="sym-451939"></a>

## UAssetDefinition_ImgMediaSource::GetAssetClass

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/AssetDefinition/AssetDefinition_ImgMediaSource.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ImgMediaSource::GetAssetClass() const
```

Возвращает результат UImgMediaSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UImgMediaSource::StaticClass()
```

<a id="sym-451940"></a>

## UAssetDefinition_ImgMediaSource::GetAssetCategories

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/AssetDefinition/AssetDefinition_ImgMediaSource.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ImgMediaSource::GetAssetCategories() const
```

AST · строки 16–20

```
18 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_ImgMediaSourceSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
19 Возвращает Categories
```

<a id="sym-451941"></a>

## FImgMediaFilePathCustomization::MakeInstance

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaFilePathCustomization.cpp, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FImgMediaFilePathCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FImgMediaFilePathCustomization>()
```

<a id="sym-451942"></a>

## FImgMediaFilePathCustomization::CustomizeHeader

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaFilePathCustomization.cpp, строка 21 · function

```
void FImgMediaFilePathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 21–24

```
23 Пустое тело функции.
```

<a id="sym-451943"></a>

## FImgMediaFilePathCustomization::CustomizeChildren

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaFilePathCustomization.cpp, строка 26 · function

```
void FImgMediaFilePathCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 26–71

```
29 Записывает в PathStringProperty значение StructPropertyHandle->GetChildHandle("FilePath")
32 Объявляет — FProperty* Property = StructPropertyHandle->GetProperty();
33 Объявляет — TObjectPtr<UObject> OwnerObject = Property->GetOwnerUObject();
34 Записывает в ConfigSettingName значение Property->GetName()
35 Если (OwnerObject != nullptr)
37   Записывает в ConfigSettingName значение OwnerObject->GetName() + ConfigSettingName
41 Объявляет — FString FileTypeFilter = TEXT("All files (*.*)|*.*");
44 Объявляет — FString PickedPath;
45 Вызывает GConfig->GetString(TEXT("ImgMedia.Settings"), *ConfigSettingName, PickedPath, GEditorPerProjectIni)
46 Вызывает PathStringProperty->SetValue(PickedPath)
49 Операция — ChildBuilder.AddCustomRow(LOCTEXT("TimeLabel", "Time")) .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(0.0f) .MinDesiredWidth(125.0f) [ SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("FileButtonToolTipText", "Choose a file from this computer")) .BrowseDirectory_Lambda([this]()->FString { return FPaths::GetPath(HandleFilePathPickerFilePath()); }) .BrowseTitle(LOCTEXT("PropertyEditorTitle", "File picker...")) .FilePath(this, &FImgMediaFilePathCustomization::HandleFilePathPickerFilePath) .FileTypeFilter(FileTypeFilter) .OnPathPicked(this, &FImgMediaFilePathCustomization::HandleFilePathPickerPathPicked) ]
```

<a id="sym-451944"></a>

## FImgMediaFilePathCustomization::CustomizeChildren::__anon7e814bbd0102

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaFilePathCustomization.cpp, строка 63 · function

```
FString FImgMediaFilePathCustomization::CustomizeChildren::__anon7e814bbd0102()
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [this]
64 Возвращает FPaths::GetPath(HandleFilePathPickerFilePath())
```

<a id="sym-451945"></a>

## FImgMediaFilePathCustomization::HandleFilePathPickerFilePath

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaFilePathCustomization.cpp, строка 73 · function

```
FString FImgMediaFilePathCustomization::HandleFilePathPickerFilePath() const
```

AST · строки 73–79

```
75 Объявляет — FString FilePath;
76 Вызывает PathStringProperty->GetValue(FilePath)
78 Возвращает FilePath
```

<a id="sym-451946"></a>

## FImgMediaFilePathCustomization::HandleFilePathPickerPathPicked

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaFilePathCustomization.cpp, строка 81 · function

```
void FImgMediaFilePathCustomization::HandleFilePathPickerPathPicked(const FString & PickedPath)
```

AST · строки 81–85

```
83 Вызывает PathStringProperty->SetValue(PickedPath)
84 Вызывает GConfig->SetString(TEXT("ImgMedia.Settings"), *ConfigSettingName, *PickedPath, GEditorPerProjectIni)
```

<a id="sym-451947"></a>

## FImgMediaFilePathCustomization::MakeInstance

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaFilePathCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FImgMediaFilePathCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0452.md#sym-451941)

<a id="sym-451948"></a>

## FImgMediaFilePathCustomization::CustomizeHeader

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaFilePathCustomization.h, строка 20 · prototype

```
void FImgMediaFilePathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0452.md#sym-451942)

<a id="sym-451949"></a>

## FImgMediaFilePathCustomization::CustomizeChildren

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaFilePathCustomization.h, строка 22 · prototype

```
void FImgMediaFilePathCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0452.md#sym-451943)

<a id="sym-451950"></a>

## FImgMediaFilePathCustomization::HandleFilePathPickerFilePath

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaFilePathCustomization.h, строка 29 · prototype

```
FString FImgMediaFilePathCustomization::HandleFilePathPickerFilePath() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451945)

Комментарий исходника

```
Gets the file path.
```

<a id="sym-451951"></a>

## FImgMediaFilePathCustomization::HandleFilePathPickerPathPicked

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaFilePathCustomization.h, строка 34 · prototype

```
void FImgMediaFilePathCustomization::HandleFilePathPickerPathPicked(const FString & PickedPath)
```

[Разбор связанной реализации](symbols-0452.md#sym-451946)

Комментарий исходника

```
Called when a path is selected.
```

<a id="sym-451952"></a>

## FImgMediaSourceCustomization::CustomizeHeader

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.cpp, строка 36 · function

```
void FImgMediaSourceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 36–97

```
38 Записывает в PropertyHandle значение InPropertyHandle
40 Объявляет — TWeakPtr<FImgMediaSourceCustomization> WeakSelf = StaticCastWeakPtr<FImgMediaSourceCustomization>(AsWeak());
43 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SequencePathPropertyName", "Sequence Path")) .ToolTipText(GetSequencePathProperty(PropertyHandle)->GetToolTipText()) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Icons.Warning")) .ToolTipText(LOCTEXT("SequencePathWarning", "The selected image sequence will not get packaged, because its path points to a directory outside the project's /Content/Movies/ directory.")) .Visibility(this, &FImgMediaSourceCustomization::HandleSequencePathWarningIconVisibility) ] ] .ValueContent() .MaxDesiredWidth(0.0f) .MinDesiredWidth(125.0f) [ SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("SequencePathBrowseButtonToolTip", "Choose a file from this computer")) .DialogReturnsFullPath(true) .BrowseDirectory_Lambda([WeakSelf]() -> FString { const TSharedPtr<FImgMediaSourceCustomization> Self = WeakSelf.Pin(); const FString SequencePath = Self ? Self->GetSequenceFullPath() : TEXT(""); return SequencePath.IsEmpty() ? (FPaths::ProjectContentDir() / TEXT("Movies")) : SequencePath; }) .FilePath_Lambda([WeakSelf]() -> FString { const TSharedPtr<FImgMediaSourceCustomization> Self = WeakSelf.Pin(); return Self ? Self->GetSequencePath() : TEXT(""); }) .FileTypeFilter_Lambda([]() -> FString { return TEXT("All files (*.*)|*.*|EXR files (*.exr)|*.exr"); }) .OnPathPicked(this, &FImgMediaSourceCustomization::HandleSequencePathPickerPathPicked) .ToolTipText(LOCTEXT("SequencePathToolTip", "The path to an image sequence file on this computer")) ]
```

<a id="sym-451953"></a>

## FImgMediaSourceCustomization::CustomizeHeader::__anon5b722f810102

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.cpp, строка 80 · function

```
FString FImgMediaSourceCustomization::CustomizeHeader::__anon5b722f810102()
```

Лямбда AST · строки 80–84

```
79 Захват лямбды — [WeakSelf]
81 Объявляет — const TSharedPtr<FImgMediaSourceCustomization> Self = WeakSelf.Pin();
82 Объявляет — const FString SequencePath = Self ? Self->GetSequenceFullPath() : TEXT("");
83 Возвращает SequencePath.IsEmpty() ? (FPaths::ProjectContentDir() / TEXT("Movies")) : SequencePath
```

<a id="sym-451954"></a>

## FImgMediaSourceCustomization::CustomizeHeader::__anon5b722f810202

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.cpp, строка 86 · function

```
FString FImgMediaSourceCustomization::CustomizeHeader::__anon5b722f810202()
```

Лямбда AST · строки 86–89

```
85 Захват лямбды — [WeakSelf]
87 Объявляет — const TSharedPtr<FImgMediaSourceCustomization> Self = WeakSelf.Pin();
88 Возвращает Self ? Self->GetSequencePath() : TEXT("")
```

<a id="sym-451955"></a>

## FImgMediaSourceCustomization::CustomizeHeader::__anon5b722f810302

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.cpp, строка 91 · function

```
FString FImgMediaSourceCustomization::CustomizeHeader::__anon5b722f810302()
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — []
92 Возвращает TEXT("All files (*.*)|*.*|EXR files (*.exr)|*.exr")
```

<a id="sym-451956"></a>

## FImgMediaSourceCustomization::CustomizeChildren

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.cpp, строка 99 · function

```
void FImgMediaSourceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 99–101

```
100 Пустое тело функции.
```

<a id="sym-451957"></a>

## FImgMediaSourceCustomization::GetSequencePathFromChildProperty

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.cpp, строка 106 · function

```
FString FImgMediaSourceCustomization::GetSequencePathFromChildProperty(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 106–119

```
108 Объявляет — FString FilePath;
109 Объявляет — TSharedPtr<IPropertyHandle> SequencePathProperty = GetSequencePathPathProperty(InPropertyHandle);
110 Если (SequencePathProperty.IsValid())
112   Если (SequencePathProperty->GetValue(FilePath) != FPropertyAccess::Success)
114     Вызывает UE_LOGF(LogImgMediaEditor, Error, "FImgMediaSourceCustomization could not get SequencePath.")
118 Возвращает FilePath
```

<a id="sym-451958"></a>

## FImgMediaSourceCustomization::GetSequencePath

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.cpp, строка 121 · function

```
FString FImgMediaSourceCustomization::GetSequencePath() const
```

Возвращает результат GetSequencePathFromChildProperty с аргументами PropertyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает GetSequencePathFromChildProperty(PropertyHandle)
```

<a id="sym-451959"></a>

## FImgMediaSourceCustomization::GetSequenceFullPath

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.cpp, строка 126 · function

```
FString FImgMediaSourceCustomization::GetSequenceFullPath() const
```

AST · строки 126–139

```
128 Объявляет — TArray<UObject*> OuterObjects;
129 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
130 Перебор — for (UObject* OuterObject : OuterObjects)
132   Если (const UImgMediaSource* Source = Cast<UImgMediaSource>(OuterObject))
135     Возвращает Source->GetFullPath()
138 Возвращает FString()
```

<a id="sym-451960"></a>

## FImgMediaSourceCustomization::GetSequencePathProperty

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.cpp, строка 141 · function

```
TSharedPtr<IPropertyHandle> FImgMediaSourceCustomization::GetSequencePathProperty(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 141–155

```
143 Объявляет — TSharedPtr<IPropertyHandle> SequencePathProperty;
145 Если ((InPropertyHandle.IsValid()) && (InPropertyHandle->IsValidHandle()))
147   Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = InPropertyHandle->GetParentHandle();
148   Если (ParentHandle.IsValid())
150     Записывает в SequencePathProperty значение ParentHandle->GetChildHandle("SequencePath")
154 Возвращает SequencePathProperty
```

<a id="sym-451961"></a>

## FImgMediaSourceCustomization::GetSequencePathPathProperty

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.cpp, строка 157 · function

```
TSharedPtr<IPropertyHandle> FImgMediaSourceCustomization::GetSequencePathPathProperty(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 157–168

```
159 Объявляет — TSharedPtr<IPropertyHandle> SequencePathPathProperty;
161 Объявляет — TSharedPtr<IPropertyHandle> SequencePathProperty = GetSequencePathProperty(InPropertyHandle);
162 Если (SequencePathProperty.IsValid())
164   Записывает в SequencePathPathProperty значение SequencePathProperty->GetChildHandle("Path")
167 Возвращает SequencePathPathProperty
```

<a id="sym-451962"></a>

## FImgMediaSourceCustomization::HandleSequencePathPickerPathPicked

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.cpp, строка 173 · function

```
void FImgMediaSourceCustomization::HandleSequencePathPickerPathPicked(const FString & PickedPath)
```

AST · строки 173–187

```
176 Объявляет — const FString SanitizedPickedPath = UImgMediaSource::SanitizeTokenizedSequencePath(PickedPath);
179 Объявляет — const TSharedPtr<IPropertyHandle> SequencePathPathProperty = GetSequencePathPathProperty(PropertyHandle);
180 Если (SequencePathPathProperty.IsValid())
182   Если (SequencePathPathProperty->SetValue(SanitizedPickedPath) != FPropertyAccess::Success)
184     Вызывает UE_LOGF(LogImgMediaEditor, Error, "FImgMediaSourceCustomization could not set SequencePath.")
```

<a id="sym-451963"></a>

## FImgMediaSourceCustomization::HandleSequencePathWarningIconVisibility

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.cpp, строка 189 · function

```
EVisibility FImgMediaSourceCustomization::HandleSequencePathWarningIconVisibility() const
```

AST · строки 189–212

```
191 Объявляет — const FString SequenceFullPath = GetSequenceFullPath();
193 Если (SequenceFullPath.IsEmpty())
195   Возвращает EVisibility::Hidden
198 Объявляет — const FString FullMoviesPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir() / TEXT("Movies"));
199 Если (FPaths::IsUnderDirectory(SequenceFullPath, FullMoviesPath))
201   Если (FPaths::DirectoryExists(SequenceFullPath))
203     Возвращает EVisibility::Hidden
207   Возвращает EVisibility::Visible
211 Возвращает EVisibility::Visible
```

<a id="sym-451964"></a>

## FImgMediaSourceCustomization::CustomizeHeader

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.h, строка 26 · prototype

```
void FImgMediaSourceCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0452.md#sym-451952)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-451965"></a>

## FImgMediaSourceCustomization::CustomizeChildren

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.h, строка 27 · prototype

```
void FImgMediaSourceCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0452.md#sym-451956)

<a id="sym-451966"></a>

## FImgMediaSourceCustomization::MakeInstance

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.h, строка 36 · function

```
TSharedRef<IPropertyTypeCustomization> FImgMediaSourceCustomization::MakeInstance()
```

AST · строки 36–39

```
38 Возвращает MakeShareable(new FImgMediaSourceCustomization())
```

<a id="sym-451967"></a>

## FImgMediaSourceCustomization::GetSequencePathFromChildProperty

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.h, строка 48 · prototype

```
FString FImgMediaSourceCustomization::GetSequencePathFromChildProperty(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0452.md#sym-451957)

Комментарий исходника

```
Get the path to the currently selected image sequence.

@param InPropertyHandle A property that is a child of the top level ImgMediaSource property.

@return Sequence path string.
```

<a id="sym-451968"></a>

## FImgMediaSourceCustomization::GetSequencePath

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.h, строка 57 · prototype

```
FString FImgMediaSourceCustomization::GetSequencePath() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451958)

Комментарий исходника

```
Get the path to the currently selected image sequence.

@return Sequence path string.
```

<a id="sym-451969"></a>

## FImgMediaSourceCustomization::GetSequenceFullPath

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.h, строка 62 · prototype

```
FString FImgMediaSourceCustomization::GetSequenceFullPath() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451959)

Комментарий исходника

```
Returns the fully resolved path to the sequence directory of the currently selected media source.
```

<a id="sym-451970"></a>

## FImgMediaSourceCustomization::HandleSequencePathPickerPathPicked

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.h, строка 67 · prototype

```
void FImgMediaSourceCustomization::HandleSequencePathPickerPathPicked(const FString & PickedPath)
```

[Разбор связанной реализации](symbols-0452.md#sym-451962)

Комментарий исходника

```
Callback for picking a path in the source directory picker.
```

<a id="sym-451971"></a>

## FImgMediaSourceCustomization::HandleSequencePathWarningIconVisibility

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.h, строка 70 · prototype

```
EVisibility FImgMediaSourceCustomization::HandleSequencePathWarningIconVisibility() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451963)

Комментарий исходника

```
Callback for getting the visibility of warning icon for invalid SequencePath paths.
```

<a id="sym-451972"></a>

## FImgMediaSourceCustomization::GetSequencePathProperty

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.h, строка 73 · prototype

```
TSharedPtr<IPropertyHandle> FImgMediaSourceCustomization::GetSequencePathProperty(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0452.md#sym-451960)

Комментарий исходника

```
Returns the property for SequencePath.
```

<a id="sym-451973"></a>

## FImgMediaSourceCustomization::GetSequencePathPathProperty

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Customizations/ImgMediaSourceCustomization.h, строка 76 · prototype

```
TSharedPtr<IPropertyHandle> FImgMediaSourceCustomization::GetSequencePathPathProperty(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0452.md#sym-451961)

Комментарий исходника

```
Returns the property for SequencePath->Path.
```

<a id="sym-451974"></a>

## UImgMediaSourceFactory::UImgMediaSourceFactory

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/ImgMediaSourceFactory.cpp, строка 13 · function

```
UImgMediaSourceFactory::UImgMediaSourceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–25

```
14 Инициализирует — : Super(ObjectInitializer)
18 Вызывает Formats.Add(TEXT("exr;EXR ImgMedia Image Sequence"))
20 Записывает в SupportedClass значение UImgMediaSource::StaticClass()
21 Записывает в bEditorImport значение true
24 Записывает в ImportPriority значение DefaultImportPriority - 1
```

<a id="sym-451975"></a>

## UImgMediaSourceFactory::FactoryCreateFile

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/ImgMediaSourceFactory.cpp, строка 31 · function

```
UObject * UImgMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 31–37

```
33 Объявляет — UImgMediaSource* MediaSource = NewObject<UImgMediaSource>(InParent, InClass, InName, Flags);
34 Вызывает MediaSource->SetSequencePath(FPaths::GetPath(CurrentFilename))
36 Возвращает MediaSource
```

<a id="sym-451976"></a>

## UImgMediaSourceFactory::FactoryCreateFile

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/ImgMediaSourceFactory.h, строка 23 · prototype

```
UObject * UImgMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0452.md#sym-451975)

<a id="sym-451977"></a>

## UImgMediaSourceFactoryNew::UImgMediaSourceFactoryNew

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/ImgMediaSourceFactoryNew.cpp, строка 14 · function

```
UImgMediaSourceFactoryNew::UImgMediaSourceFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение UImgMediaSource::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bEditAfterNew значение true
```

<a id="sym-451978"></a>

## UImgMediaSourceFactoryNew::FactoryCreateNew

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/ImgMediaSourceFactoryNew.cpp, строка 26 · function

```
UObject * UImgMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 26–29

```
28 Возвращает NewObject<UImgMediaSource>(InParent, InClass, InName, Flags)
```

<a id="sym-451979"></a>

## UImgMediaSourceFactoryNew::GetMenuCategories

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/ImgMediaSourceFactoryNew.cpp, строка 32 · function

```
uint32 UImgMediaSourceFactoryNew::GetMenuCategories() const
```

AST · строки 32–35

```
34 Возвращает EAssetTypeCategories::Media
```

<a id="sym-451980"></a>

## UImgMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/ImgMediaSourceFactoryNew.cpp, строка 38 · function

```
bool UImgMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–41

```
40 Возвращает true
```

<a id="sym-451981"></a>

## UImgMediaSourceFactoryNew::FactoryCreateNew

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/ImgMediaSourceFactoryNew.h, строка 22 · prototype

```
UObject * UImgMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0452.md#sym-451978)

<a id="sym-451982"></a>

## UImgMediaSourceFactoryNew::GetMenuCategories

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/ImgMediaSourceFactoryNew.h, строка 23 · prototype

```
uint32 UImgMediaSourceFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451979)

<a id="sym-451983"></a>

## UImgMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/ImgMediaSourceFactoryNew.h, строка 24 · prototype

```
bool UImgMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0452.md#sym-451980)

<a id="sym-451984"></a>

## UTmvFileMediaSourceFactory::UTmvFileMediaSourceFactory

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/TmvFileMediaSourceFactory.cpp, строка 19 · function

```
UTmvFileMediaSourceFactory::UTmvFileMediaSourceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–36

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в SupportedClass значение UFileMediaSource::StaticClass()
23 Записывает в bEditorImport значение true
26 Вызывает InitializeFormats()
29 Если (HasAnyFlags(RF_ClassDefaultObject))
31   Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddWeakLambda(this, [this]() { InitializeFormats(); })
```

<a id="sym-451985"></a>

## UTmvFileMediaSourceFactory::UTmvFileMediaSourceFactory::__anon4ad6e26e0102

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/TmvFileMediaSourceFactory.cpp, строка 32 · function

```
UTmvFileMediaSourceFactory::UTmvFileMediaSourceFactory::__anon4ad6e26e0102()
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [this]
33 Вызывает InitializeFormats()
```

<a id="sym-451986"></a>

## UTmvFileMediaSourceFactory::InitializeFormats

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/TmvFileMediaSourceFactory.cpp, строка 38 · function

```
void UTmvFileMediaSourceFactory::InitializeFormats()
```

AST · строки 38–60

```
40 Объявляет — const ITmvMediaModule* TmvMediaModule = ITmvMediaModule::Get();
41 Если (!TmvMediaModule)
43   Завершает вызов без значения
46 Вызывает Formats.Reset()
48 Объявляет — TArray<TWeakPtr<ITmvMediaDemuxerFactory, ESPMode::ThreadSafe>> DemuxerFactories;
49 Вызывает TmvMediaModule->GetDemuxerFactories(DemuxerFactories)
50 Перебор — for (const TWeakPtr<ITmvMediaDemuxerFactory, ESPMode::ThreadSafe>& DemuxerFactoryWeak : DemuxerFactories)
52   Если (const TSharedPtr<ITmvMediaDemuxerFactory> DemuxerFactory = DemuxerFactoryWeak.Pin())
54     Перебор — for (const FString& Extension : DemuxerFactory->GetSupportedContainerFormats())
56       Вызывает Formats.Add(FString::Printf(TEXT("%s;%s"), *Extension, *DemuxerFactory->GetDisplayName().ToString()))
```

<a id="sym-451987"></a>

## UTmvFileMediaSourceFactory::FactoryCanImport

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/TmvFileMediaSourceFactory.cpp, строка 66 · function

```
bool UTmvFileMediaSourceFactory::FactoryCanImport(const FString & InFilename)
```

AST · строки 66–77

```
68 Если (const ITmvMediaModule* TmvMediaModule = ITmvMediaModule::Get())
70   Объявляет — const FString Extension = FPaths::GetExtension(InFilename);
71   Если (TmvMediaModule->FindDemuxerFactoryForExtension(Extension).IsValid())
73     Возвращает true
76 Возвращает false
```

<a id="sym-451988"></a>

## UTmvFileMediaSourceFactory::FactoryCreateFile

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/TmvFileMediaSourceFactory.cpp, строка 80 · function

```
UObject * UTmvFileMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,const FString & InFilename,const TCHAR * InParms,FFeedbackContext * InWarn,bool & bOutOperationCanceled)
```

AST · строки 80–86

```
82 Объявляет — UFileMediaSource* MediaSource = NewObject<UFileMediaSource>(InParent, InClass, InName, InFlags);
83 Вызывает MediaSource->SetFilePath(CurrentFilename)
85 Возвращает MediaSource
```

<a id="sym-451989"></a>

## UTmvFileMediaSourceFactory::FactoryCanImport

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/TmvFileMediaSourceFactory.h, строка 20 · prototype

```
bool UTmvFileMediaSourceFactory::FactoryCanImport(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0452.md#sym-451987)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-451990"></a>

## UTmvFileMediaSourceFactory::FactoryCreateFile

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/TmvFileMediaSourceFactory.h, строка 21 · prototype

```
UObject * UTmvFileMediaSourceFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,const FString & InFilename,const TCHAR * InParms,FFeedbackContext * InWarn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0452.md#sym-451988)

<a id="sym-451991"></a>

## UTmvFileMediaSourceFactory::InitializeFormats

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/Factories/TmvFileMediaSourceFactory.h, строка 26 · prototype

```
void UTmvFileMediaSourceFactory::InitializeFormats()
```

[Разбор связанной реализации](symbols-0452.md#sym-451986)

Комментарий исходника

```
Populate the Formats array from registered demuxer factories. Safe to call multiple times.
```

<a id="sym-451992"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogImgMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-451993"></a>

## FImgMediaEditorModule::GetMediaPlayers

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 39 · function

```
const TArray<TWeakPtr<FImgMediaPlayer>> & FImgMediaEditorModule::GetMediaPlayers()
```

Границы Ctags · строки 39–42

```
41 Возвращает MediaPlayers
```

<a id="sym-451994"></a>

## FImgMediaEditorModule::StartupModule

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 46 · function

```
void FImgMediaEditorModule::StartupModule()
```

AST · строки 46–58

```
48 Вызывает RegisterCustomizations()
49 Вызывает RegisterTabSpawners()
50 Вызывает ExtendContentMenu()
52 Объявляет — IImgMediaModule* ImgMediaModule = FModuleManager::LoadModulePtr<IImgMediaModule>("ImgMedia");
53 Если (ImgMediaModule != nullptr)
55   Вызывает ImgMediaModule->OnImgMediaPlayerCreated.AddRaw(this, &FImgMediaEditorModule::OnImgMediaPlayerCreated)
```

<a id="sym-451995"></a>

## FImgMediaEditorModule::ShutdownModule

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 60 · function

```
void FImgMediaEditorModule::ShutdownModule()
```

AST · строки 60–64

```
62 Вызывает UnregisterTabSpawners()
63 Вызывает UnregisterCustomizations()
```

<a id="sym-451996"></a>

## FImgMediaEditorModule::RegisterCustomizations

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 69 · function

```
void FImgMediaEditorModule::RegisterCustomizations()
```

AST · строки 69–79

```
71 Записывает в CustomizedStructName значение FImgMediaSourceCustomizationSequenceProxy::StaticStruct()->GetFName()
73 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
75 Ветка препроцессора — #if WITH_EDITORONLY_DATA
76   Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(CustomizedStructName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FImgMediaSourceCustomization::MakeInstance))
```

<a id="sym-451997"></a>

## FImgMediaEditorModule::UnregisterCustomizations

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 82 · function

```
void FImgMediaEditorModule::UnregisterCustomizations()
```

AST · строки 82–90

```
84 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
86 Ветка препроцессора — #if WITH_EDITORONLY_DATA
87   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(CustomizedStructName)
```

<a id="sym-451998"></a>

## FImgMediaEditorModule::RegisterTabSpawners

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 92 · function

```
void FImgMediaEditorModule::RegisterTabSpawners()
```

AST · строки 92–120

```
94 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
95 Объявляет — TSharedRef<FWorkspaceItem> MediaBrowserGroup = MenuStructure.GetLevelEditorMediaCategory();
98 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(ImgMediaBandwidthTabName, FOnSpawnTab::CreateStatic(&FImgMediaEditorModule::SpawnBandwidthTab)) .SetGroup(MediaBrowserGroup) .SetDisplayName(LOCTEXT("ImgMediaBandwidthMonitorTabTitle", "Bandwidth Monitor")) .SetTooltipText(LOCTEXT("ImgMediaBandwidthMonitorTooltipText", "Open the bandwidth monitor tab.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "SequenceRecorder.TabIcon"))
106 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(ImgMediaCacheTabName, FOnSpawnTab::CreateStatic(&FImgMediaEditorModule::SpawnCacheTab)) .SetGroup(MediaBrowserGroup) .SetDisplayName(LOCTEXT("ImgMediaGlobalCacheTabTitle", "Global Cache")) .SetTooltipText(LOCTEXT("ImgMediaGlobalCacheTooltipText", "Open the global cache tab.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "SequenceRecorder.TabIcon"))
114 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(ImgMediaProcessEXRTabName, FOnSpawnTab::CreateStatic(&FImgMediaEditorModule::SpawnProcessEXRTab)) .SetGroup(MediaBrowserGroup) .SetDisplayName(LOCTEXT("ImgMediaProcessEXRTabTitle", "Process EXR")) .SetTooltipText(LOCTEXT("ImgMediaProcessEXRTooltipText", "Open the Process EXR tab.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
```

<a id="sym-451999"></a>

## FImgMediaEditorModule::UnregisterTabSpawners

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 122 · function

```
void FImgMediaEditorModule::UnregisterTabSpawners()
```

AST · строки 122–130

```
124 Если (FSlateApplication::IsInitialized())
126   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ImgMediaProcessEXRTabName)
127   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ImgMediaCacheTabName)
128   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ImgMediaBandwidthTabName)
```

<a id="sym-452000"></a>

## FImgMediaEditorModule::SpawnBandwidthTab

Plugins/Media/ImgMedia/Source/ImgMediaEditor/Private/ImgMediaEditorModule.cpp, строка 132 · function

```
TSharedRef<SDockTab> FImgMediaEditorModule::SpawnBandwidthTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 132–139

```
134 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SImgMediaBandwidth) ]
```

