# Записи 835001–836000

[По модулям](README.md) · [Предыдущий том](symbols-0835.md) · [Следующий том](symbols-0837.md)

<a id="sym-835001"></a>

## FAvaBroadcastMediaOutputInfo::IsRemote

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastMediaOutputInfo.cpp, строка 6 · function

```
bool FAvaBroadcastMediaOutputInfo::IsRemote(const FString & InServerName)
```

AST · строки 6–9

```
8 Возвращает !InServerName.IsEmpty() && InServerName != FAvaBroadcastDeviceProviderProxyManager::LocalServerName
```

<a id="sym-835002"></a>

## FAvaBroadcastMediaOutputInfo::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastMediaOutputInfo.cpp, строка 11 · function

```
void FAvaBroadcastMediaOutputInfo::PostLoad()
```

AST · строки 11–17

```
13 Если (!Guid.IsValid())
15   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-835003"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaOutputChannel,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-835004"></a>

## FAvaBroadcastCapture::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 40 · function

```
void FAvaBroadcastCapture::Reset(UMediaCapture * InMediaCapture,UMediaOutput * InMediaOutput,UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 40–55

```
42 Если (IsValid(MediaCapture))
44   Вызывает MediaCapture->OnStateChangedNative.RemoveAll(this)
47 Вызывает OnMediaCaptureStateChanged.Clear()
48 Записывает в MediaCapture значение InMediaCapture
49 Записывает в MediaOutput значение InMediaOutput
50 Записывает в RenderTarget значение InRenderTarget
51 Если (IsValid(MediaCapture))
53   Вызывает MediaCapture->OnStateChangedNative.AddRaw(this, &FAvaBroadcastCapture::OnStateChangedNative)
```

<a id="sym-835005"></a>

## FAvaBroadcastCapture::OnStateChangedNative

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 57 · function

```
void FAvaBroadcastCapture::OnStateChangedNative()
```

AST · строки 57–63

```
59 Если (OnMediaCaptureStateChanged.IsBound())
61   Вызывает OnMediaCaptureStateChanged.Broadcast(MediaCapture, MediaOutput)
```

<a id="sym-835006"></a>

## FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 65 · function

```
FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel(ENoInit NoInit)
```

AST · строки 65–68

```
66 Инициализирует — : QualitySettings(NoInit)
67 Пустое тело функции.
```

<a id="sym-835007"></a>

## FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 70 · function

```
FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel(FAvaBroadcastProfile * InProfile)
```

AST · строки 70–76

```
71 Инициализирует — : FAvaBroadcastOutputChannel( InProfile ? InProfile->GetName() : NAME_None, InProfile ? &InProfile->GetBroadcast() : &UAvaBroadcast::Get())
74 Пустое тело функции.
```

<a id="sym-835008"></a>

## FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 78 · function

```
FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel(FName InProfileName,UAvaBroadcast * InBroadcast)
```

AST · строки 78–83

```
79 Инициализирует — : ProfileName(InProfileName) , ParentBroadcastWeak(InBroadcast)
81 Пустое тело функции.
```

<a id="sym-835009"></a>

## UE::AvaMedia::Private::GetCaptureOverrunAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 87 · function

```
EMediaCaptureOverrunAction UE::AvaMedia::Private::GetCaptureOverrunAction()
```

AST · строки 87–98

```
89 Объявляет — const UAvaMediaSettings& Settings = UAvaMediaSettings::Get();
90 Выбор ветви — switch (Settings.ChannelOutputOverrunAction)
92   Ветка EAvaBroadcastOutputOverrunAction::Skip
93     Возвращает EMediaCaptureOverrunAction::Skip
94   Ветка EAvaBroadcastOutputOverrunAction::Flush
95   Ветка default
96     Возвращает EMediaCaptureOverrunAction::Flush
```

<a id="sym-835010"></a>

## UE::AvaMedia::Private::IsCapturing

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 100 · function

```
bool UE::AvaMedia::Private::IsCapturing(const UMediaCapture * InMediaCapture)
```

AST · строки 100–110

```
102 Если (IsValid(InMediaCapture))
104   Объявляет — const EMediaCaptureState CaptureState = InMediaCapture->GetState();
106   Возвращает CaptureState == EMediaCaptureState::Capturing || CaptureState == EMediaCaptureState::Preparing
109 Возвращает false
```

<a id="sym-835011"></a>

## UE::AvaMedia::Private::AddInvertAlphaConversionPass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 112 · function

```
void UE::AvaMedia::Private::AddInvertAlphaConversionPass(FRDGBuilder & GraphBuilder,const FRDGTextureRef & SourceRGBTexture,const FResolveRect & ResolveRect,const FVector2D & SizeU,const FVector2D & SizeV,FRDGTextureRef OutputResource)
```

AST · строки 112–151

```
120 Объявляет — const FIntRect ViewRect(ResolveRect.X1, ResolveRect.Y1, ResolveRect.X2, ResolveRect.Y2);
123 Объявляет — FSceneViewFamily ViewFamily(FSceneViewFamily::ConstructionValues(nullptr, nullptr, FEngineShowFlags(ESFIM_Game)) .SetTime(FGameTime()));
125 Объявляет — FSceneViewInitOptions ViewInitOptions;
126 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
127 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
128 Записывает в ViewInitOptions.ViewOrigin значение FVector::ZeroVector
129 Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
130 Записывает в ViewInitOptions.ProjectionMatrix значение FMatrix::Identity
131 Объявляет — FSceneView ViewInfo(ViewInitOptions);
134 Объявляет — constexpr bool bDoLinearToSRGB = false;
136 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
137 Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
140 Объявляет — FScreenPassTextureViewport InputViewport(SourceRGBTexture, ViewRect);
141 Объявляет — FScreenPassTextureViewport OutputViewport(OutputResource);
144 Объявляет — EMediaCaptureConversionOperation MediaConversionOperation = EMediaCaptureConversionOperation::INVERT_ALPHA;
145 Объявляет — FModifyAlphaSwizzleRgbaPS::FPermutationDomain PermutationVector;
146 Вызывает PermutationVector.Set<FModifyAlphaSwizzleRgbaPS::FConversionOp>(static_cast<int32>(MediaConversionOperation))
148 Объявляет — TShaderMapRef<FModifyAlphaSwizzleRgbaPS> PixelShader(GlobalShaderMap, PermutationVector);
149 Объявляет — FModifyAlphaSwizzleRgbaPS::FParameters* Parameters = PixelShader->AllocateAndSetParameters(GraphBuilder, SourceRGBTexture, OutputResource);
150 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("AvaOutputInvertAlpha"), ViewInfo, OutputViewport, InputViewport, VertexShader, PixelShader, Parameters)
```

<a id="sym-835012"></a>

## UE::AvaMedia::Private::ExecuteInvertAlphaConversionPass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 153 · function

```
void UE::AvaMedia::Private::ExecuteInvertAlphaConversionPass(FRHICommandListImmediate & RHICmdList,UTextureRenderTarget2D * SourceRT,UTextureRenderTarget2D * DestinationRT)
```

AST · строки 153–171

```
155 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
157 Объявляет — const FTextureRHIRef SourceTexture = SourceRT->GetRenderTargetResource()->GetTexture2DRHI();
158 Объявляет — const FRDGTextureRef SourceRGBTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTexture, TEXT("SourceTexture")));
160 Объявляет — const FTextureRHIRef DestinationTexture = DestinationRT->GetRenderTargetResource()->GetTexture2DRHI();
161 Объявляет — const FRDGTextureRef OutputResource = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestinationTexture, TEXT("DestTexture")));
163 Объявляет — const FVector2D SizeU = { 0.0f, 1.0f };
164 Объявляет — const FVector2D SizeV = { 0.0f, 1.0f };
166 Объявляет — const FResolveRect ResolveRect(0, 0, SourceTexture->GetSizeX(), SourceTexture->GetSizeY());
168 Вызывает AddInvertAlphaConversionPass(GraphBuilder, SourceRGBTexture, ResolveRect, SizeU, SizeV, OutputResource)
170 Вызывает GraphBuilder.Execute()
```

<a id="sym-835013"></a>

## UE::AvaMedia::Private::MediaOutputInfoHelper::InitFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 182 · function

```
FAvaBroadcastMediaOutputInfo UE::AvaMedia::Private::MediaOutputInfoHelper::InitFrom(const UMediaOutput * InMediaOutput)
```

AST · строки 182–203

```
184 Объявляет — FAvaBroadcastMediaOutputInfo OutputInfo;
186 Если (::IsValid(InMediaOutput))
188   Объявляет — const FString DeviceNameString = UE::AvaBroadcastOutputUtils::GetDeviceName(InMediaOutput);
189   Если (!DeviceNameString.IsEmpty())
191     Объявляет — const FName DeviceName = *DeviceNameString;
192     Объявляет — const FName DeviceProviderName = UE::AvaBroadcastOutputUtils::GetDeviceProviderName(InMediaOutput);
193     Объявляет — const FString ServerName = IAvaMediaModule::Get().GetServerNameForDevice(DeviceProviderName, DeviceName);
194     Если (!ServerName.IsEmpty() || IAvaMediaModule::Get().IsLocalDevice(DeviceProviderName, DeviceName))
196       Записывает в OutputInfo.DeviceName значение DeviceName
197       Записывает в OutputInfo.DeviceProviderName значение DeviceProviderName
198       Записывает в OutputInfo.ServerName значение ServerName
202 Возвращает OutputInfo
```

<a id="sym-835014"></a>

## FAvaBroadcastOutputChannel::GetNullChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 207 · function

```
FAvaBroadcastOutputChannel & FAvaBroadcastOutputChannel::GetNullChannel()
```

Границы Ctags · строки 207–212

```
209 Объявляет — static FAvaBroadcastOutputChannel NullChannel(NoInit);
211 Возвращает NullChannel
```

<a id="sym-835015"></a>

## FAvaBroadcastOutputChannel::~FAvaBroadcastOutputChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 217 · function

```
FAvaBroadcastOutputChannel::~FAvaBroadcastOutputChannel()
```

AST · строки 217–230

```
219 Вызывает StopPlaceholderTick()
221 Ветка препроцессора — #if WITH_EDITOR
222   Перебор — for (UMediaOutput* MediaOutput : MediaOutputs)
224     Если (MediaOutput)
226       Вызывает MediaOutput->OnOutputModified().RemoveAll(this)
```

<a id="sym-835016"></a>

## FAvaBroadcastOutputChannel::ReleasePlaceholderResources

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 232 · function

```
void FAvaBroadcastOutputChannel::ReleasePlaceholderResources()
```

AST · строки 232–240

```
234 Вызывает OverridePlaceholderWidget.Reset()
235 Если (OverridePlaceholderUserWidget)
237   Вызывает OverridePlaceholderUserWidget->ReleaseSlateResources(true)
238   Записывает в OverridePlaceholderUserWidget значение nullptr
```

<a id="sym-835017"></a>

## FAvaBroadcastOutputChannel::ReleasePlaceholderRenderTargets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 242 · function

```
void FAvaBroadcastOutputChannel::ReleasePlaceholderRenderTargets()
```

AST · строки 242–246

```
244 Записывает в PlaceholderRenderTarget значение nullptr
245 Записывает в PlaceholderRenderTargetTmp значение nullptr
```

<a id="sym-835018"></a>

## FAvaBroadcastOutputChannel::ReleaseOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 248 · function

```
void FAvaBroadcastOutputChannel::ReleaseOutputs()
```

AST · строки 248–258

```
250 Перебор — for (UMediaOutput* MediaOutput : MediaOutputs)
252   Вызывает StopCaptureForOutput(MediaOutput)
253   Ветка препроцессора — #if WITH_EDITOR
254     Вызывает MediaOutput->OnOutputModified().RemoveAll(this)
257 Вызывает MediaOutputs.Reset()
```

<a id="sym-835019"></a>

## FAvaBroadcastOutputChannel::DuplicateChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 260 · function

```
void FAvaBroadcastOutputChannel::DuplicateChannel(const FAvaBroadcastOutputChannel & InSourceChannel,FAvaBroadcastOutputChannel & OutTargetChannel)
```

AST · строки 260–276

```
262 Вызывает OutTargetChannel.MediaOutputs.Reset(InSourceChannel.MediaOutputs.Num())
263 Перебор — for (const UMediaOutput* const SourceMediaOutput : InSourceChannel.MediaOutputs)
265   Объявляет — UMediaOutput* const TargetMediaOutput = DuplicateObject<UMediaOutput>(SourceMediaOutput , SourceMediaOutput->GetOuter() , NAME_None);
269   Вызывает OutTargetChannel.MediaOutputs.Add(TargetMediaOutput)
270   Вызывает OutTargetChannel.MediaOutputInfos.Add(InSourceChannel.GetMediaOutputInfo(SourceMediaOutput))
271   Записывает в OutTargetChannel.MediaOutputInfos.Last().Guid значение FGuid::NewGuid()
273 Вызывает OnChannelChanged.Broadcast(OutTargetChannel, EAvaBroadcastChannelChange::MediaOutputs)
274 Вызывает OutTargetChannel.UpdateChannelResources(/*bInIsProfileActive*/false)
275 Вызывает OutTargetChannel.RefreshState()
```

<a id="sym-835020"></a>

## FAvaBroadcastOutputChannel::SetChannelIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 278 · function

```
void FAvaBroadcastOutputChannel::SetChannelIndex(int32 InIndex)
```

Выполняет присваивание ChannelIndex из InIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–281

```
280 Записывает в ChannelIndex значение InIndex
```

<a id="sym-835021"></a>

## FAvaBroadcastOutputChannel::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 283 · function

```
FName FAvaBroadcastOutputChannel::GetChannelName() const
```

AST · строки 283–286

```
285 Возвращает GetProfile().GetBroadcast().GetOrAddChannelName(ChannelIndex)
```

<a id="sym-835022"></a>

## FAvaBroadcastOutputChannel::GetChannelType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 288 · function

```
EAvaBroadcastChannelType FAvaBroadcastOutputChannel::GetChannelType() const
```

AST · строки 288–293

```
290 Объявляет — UAvaBroadcast& Broadcast = GetProfile().GetBroadcast();
291 Объявляет — const FName ChannelName = Broadcast.GetOrAddChannelName(ChannelIndex);
292 Возвращает Broadcast.GetChannelType(ChannelName)
```

<a id="sym-835023"></a>

## FAvaBroadcastOutputChannel::GetProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 295 · function

```
FName FAvaBroadcastOutputChannel::GetProfileName() const
```

AST · строки 295–298

```
297 Возвращает ProfileName
```

<a id="sym-835024"></a>

## FAvaBroadcastOutputChannel::GetProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 300 · function

```
FAvaBroadcastProfile & FAvaBroadcastOutputChannel::GetProfile() const
```

Границы Ctags · строки 300–309

```
305 Вызывает ensure(ParentBroadcastWeak.IsValid())
306 Объявляет — UAvaBroadcast& Broadcast = ParentBroadcastWeak.IsValid() ? *ParentBroadcastWeak.Get() : UAvaBroadcast::Get();
307 Объявляет — FAvaBroadcastProfile& Profile = Broadcast.GetProfile(ProfileName);
308 Возвращает Profile.IsValidProfile() ? Profile : Broadcast.GetCurrentProfile()
```

<a id="sym-835025"></a>

## FAvaBroadcastOutputChannel::RefreshState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 311 · function

```
EAvaBroadcastChannelState FAvaBroadcastOutputChannel::RefreshState()
```

AST · строки 311–342

```
314 Объявляет — EAvaBroadcastChannelState NewChannelState = EAvaBroadcastChannelState::Offline;
315 Объявляет — EAvaBroadcastIssueSeverity NewChannelIssueSeverity = EAvaBroadcastIssueSeverity::None;
317 Перебор — for (const UMediaOutput* MediaOutput : GetMediaOutputs())
320   Объявляет — const EAvaBroadcastOutputState OutputState = GetMediaOutputState(MediaOutput);
321   Если (OutputState == EAvaBroadcastOutputState::Live || OutputState == EAvaBroadcastOutputState::Preparing)
323     Записывает в NewChannelState значение EAvaBroadcastChannelState::Live
325   Иначе
325     Если (OutputState == EAvaBroadcastOutputState::Idle && NewChannelState != EAvaBroadcastChannelState::Live)
327       Записывает в NewChannelState значение EAvaBroadcastChannelState::Idle
330   Объявляет — const EAvaBroadcastIssueSeverity OutputIssueSeverity = GetMediaOutputIssueSeverity(OutputState, MediaOutput);
331   Если (OutputIssueSeverity > NewChannelIssueSeverity)
333     Записывает в NewChannelIssueSeverity значение OutputIssueSeverity
339 Вызывает SetState(NewChannelState, NewChannelIssueSeverity)
341 Возвращает GetState()
```

<a id="sym-835026"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputIssueSeverity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 344 · function

```
EAvaBroadcastIssueSeverity FAvaBroadcastOutputChannel::GetMediaOutputIssueSeverity(EAvaBroadcastOutputState InOutputState,const UMediaOutput * InMediaOutput) const
```

AST · строки 344–377

```
346 Если (!IsValid(InMediaOutput))
348   Возвращает EAvaBroadcastIssueSeverity::Errors
351 Если (InOutputState == EAvaBroadcastOutputState::Live || InOutputState == EAvaBroadcastOutputState::Preparing)
354   Если (IAvaMediaModule::Get().IsPlaybackClientStarted() && IsMediaOutputRemote(InMediaOutput))
356     Объявляет — const FAvaBroadcastMediaOutputInfo& OutputInfo = GetMediaOutputInfo(InMediaOutput);
357     Объявляет — const IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
358     Возвращает PlaybackClient.GetMediaOutputIssueSeverity(GetMediaOutputServerName(InMediaOutput), GetChannelName().ToString(), OutputInfo.Guid)
361   Объявляет — const UMediaCapture* const MediaCapture = GetMediaCaptureForOutput(InMediaOutput);
365   Если (IsValid(MediaCapture) && UE::AvaMedia::Private::IsCapturing(MediaCapture))
367     Возвращает GetLocalSeverityForOutput(InMediaOutput)
371   Возвращает EAvaBroadcastIssueSeverity::Errors
376 Возвращает (InOutputState == EAvaBroadcastOutputState::Error) ? EAvaBroadcastIssueSeverity::Errors : GetLocalSeverityForOutput(InMediaOutput)
```

<a id="sym-835027"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputIssueMessages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 379 · function

```
const TArray<FString> & FAvaBroadcastOutputChannel::GetMediaOutputIssueMessages(const UMediaOutput * InMediaOutput) const
```

Границы Ctags · строки 379–398

```
381 Если (IsValid(InMediaOutput))
383   Если (IAvaMediaModule::Get().IsPlaybackClientStarted() && IsMediaOutputRemote(InMediaOutput))
385     Объявляет — const FAvaBroadcastMediaOutputInfo& OutputInfo = GetMediaOutputInfo(InMediaOutput);
386     Объявляет — const IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
387     Возвращает PlaybackClient.GetMediaOutputIssueMessages(GetMediaOutputServerName(InMediaOutput), GetChannelName().ToString(), OutputInfo.Guid)
390   Если (const FLocalMediaOutputStatus* LocalMediaOutputStatus = LocalMediaOutputStatuses.Find(InMediaOutput))
392     Возвращает LocalMediaOutputStatus->Messages
396 Объявляет — static const TArray<FString> EmptyStringArray;
397 Возвращает EmptyStringArray
```

<a id="sym-835028"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 400 · function

```
EAvaBroadcastOutputState FAvaBroadcastOutputChannel::GetMediaOutputState(const UMediaOutput * InMediaOutput) const
```

AST · строки 400–452

```
402 Если (!IsValid(InMediaOutput))
404   Возвращает EAvaBroadcastOutputState::Invalid
407 Если (IsMediaOutputRemote(InMediaOutput))
409   Если (IAvaMediaModule::Get().IsPlaybackClientStarted())
411     Объявляет — const FAvaBroadcastMediaOutputInfo& OutputInfo = GetMediaOutputInfo(InMediaOutput);
412     Если (!OutputInfo.IsValid())
414       Вызывает UE_LOGF(LogAvaOutputChannel, Error, "Channel \"%ls\": MediaOutput \"%ls\" has invalid info.", *GetNameSafe(InMediaOutput), *GetChannelName().ToString())
419     Объявляет — const IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
420     Возвращает PlaybackClient.GetMediaOutputState(GetMediaOutputServerName(InMediaOutput),GetChannelName().ToString(), OutputInfo.Guid)
422   Иначе
425     Возвращает EAvaBroadcastOutputState::Offline
429 Объявляет — const UMediaCapture* const MediaCapture = GetMediaCaptureForOutput(InMediaOutput);
431 Если (IsValid(MediaCapture))
435   Выбор ветви — switch (MediaCapture->GetState())
437     Ветка EMediaCaptureState::Capturing
438     Ветка EMediaCaptureState::StopRequested
439       Возвращает EAvaBroadcastOutputState::Live
440     Ветка EMediaCaptureState::Preparing
441       Возвращает EAvaBroadcastOutputState::Preparing
442     Ветка EMediaCaptureState::Error
443       Возвращает EAvaBroadcastOutputState::Error
444     Ветка default
445       Возвращает EAvaBroadcastOutputState::Idle
450 Возвращает GetLocalSeverityForOutput(InMediaOutput) == EAvaBroadcastIssueSeverity::Errors ? EAvaBroadcastOutputState::Error : EAvaBroadcastOutputState::Idle
```

<a id="sym-835029"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 454 · function

```
const FAvaBroadcastMediaOutputInfo & FAvaBroadcastOutputChannel::GetMediaOutputInfo(const UMediaOutput * InMediaOutput) const
```

Границы Ctags · строки 454–463

```
456 Объявляет — const int32 Index = MediaOutputs.Find(const_cast<UMediaOutput*>(InMediaOutput));
457 Если (MediaOutputInfos.IsValidIndex(Index))
459   Возвращает MediaOutputInfos[Index]
461 Объявляет — static FAvaBroadcastMediaOutputInfo Empty;
462 Возвращает Empty
```

<a id="sym-835030"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputInfoMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 465 · function

```
FAvaBroadcastMediaOutputInfo * FAvaBroadcastOutputChannel::GetMediaOutputInfoMutable(const UMediaOutput * InMediaOutput)
```

AST · строки 465–469

```
467 Объявляет — const int32 Index = MediaOutputs.Find(const_cast<UMediaOutput*>(InMediaOutput));
468 Возвращает (MediaOutputInfos.IsValidIndex(Index)) ? &MediaOutputInfos[Index] : nullptr
```

<a id="sym-835031"></a>

## UE::AvaMedia::BroadcastChannel::UpdatePlaceHolderRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 473 · function

```
void UE::AvaMedia::BroadcastChannel::UpdatePlaceHolderRenderTarget(TObjectPtr<UTextureRenderTarget2D> & InOutRenderTarget,FName InBaseName,const FIntPoint & InSize,EPixelFormat InFormat,const FLinearColor & InClearColor)
```

AST · строки 473–482

```
475 Объявляет — using namespace UE::AvaMediaRenderTargetUtils;
476 Если (!InOutRenderTarget)
478   Записывает в InOutRenderTarget значение CreateDefaultRenderTarget(InBaseName)
481 Вызывает UpdateRenderTarget(InOutRenderTarget.Get(), InSize, InFormat, InClearColor)
```

<a id="sym-835032"></a>

## FAvaBroadcastOutputChannel::IsEditingEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 485 · function

```
bool FAvaBroadcastOutputChannel::IsEditingEnabled() const
```

Результат определяет оператор != для левого операнда ChannelState и правого операнда EAvaBroadcastChannelState::Live.

AST · строки 485–488

```
487 Возвращает ChannelState != EAvaBroadcastChannelState::Live
```

<a id="sym-835033"></a>

## FAvaBroadcastOutputChannel::SetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 490 · function

```
void FAvaBroadcastOutputChannel::SetState(EAvaBroadcastChannelState InState,EAvaBroadcastIssueSeverity InIssueSeverity)
```

AST · строки 490–507

```
492 Если (ChannelState != InState || ChannelIssueSeverity != InIssueSeverity)
494   Записывает в ChannelState значение InState
495   Записывает в ChannelIssueSeverity значение InIssueSeverity
497   Если (InState == EAvaBroadcastChannelState::Live)
499     Вызывает StartPlaceholderTick()
501   Иначе
503     Вызывает StopPlaceholderTick()
505   Вызывает OnChannelChanged.Broadcast(*this, EAvaBroadcastChannelChange::State)
```

<a id="sym-835034"></a>

## FAvaBroadcastOutputChannel::UpdatePlaceholder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 509 · function

```
void FAvaBroadcastOutputChannel::UpdatePlaceholder()
```

AST · строки 509–539

```
511 Если (!FSlateApplication::IsInitialized())
513   Завершает вызов без значения
516 Если (!PlaceholderWidget.IsValid())
518   Записывает в PlaceholderWidget значение SNew(SAvaBroadcastPlaceholderWidget)
521 Если (!WidgetRenderer.IsValid())
523   Записывает в WidgetRenderer значение MakeShared<FWidgetRenderer>()
525   Вызывает WidgetRenderer->SetIsPrepassNeeded(true)
528   Вызывает WidgetRenderer->SetUseGammaCorrection(true)
531   Вызывает WidgetRenderer->SetShouldClearTarget(true)
534 Вызывает UpdateOverridePlaceholder()
536 Вызывает PlaceholderWidget->SetChannelName(ChannelNameText)
538 Вызывает UpdatePlaceholderRenderTargets()
```

<a id="sym-835035"></a>

## FAvaBroadcastOutputChannel::UpdatePlaceholderRenderTargets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 541 · function

```
void FAvaBroadcastOutputChannel::UpdatePlaceholderRenderTargets()
```

AST · строки 541–561

```
543 Объявляет — const FIntPoint RenderTargetSize = DetermineRenderTargetSize();
544 Объявляет — const EPixelFormat RenderTargetFormat = DetermineRenderTargetFormat();
545 Объявляет — const FLinearColor ClearColor = IAvaMediaModule::Get().GetBroadcastSettings().GetChannelClearColor();
546 Объявляет — static const FName PlaceholderRenderTargetName = TEXT("AvaOutputChannel_PlaceHolderRT");
547 Объявляет — static const FName PlaceholderRenderTargetTmpName = TEXT("AvaOutputChannel_TmpPlaceHolderRT");
549 Объявляет — using namespace UE::AvaMediaRenderTargetUtils;
550 Объявляет — const FIntPoint PreviousRenderTargetSize = GetRenderTargetSizeSafe(PlaceholderRenderTarget);
552 Объявляет — using namespace UE::AvaMedia::BroadcastChannel;
553 Вызывает UpdatePlaceHolderRenderTarget(PlaceholderRenderTarget, PlaceholderRenderTargetName, RenderTargetSize, RenderTargetFormat, ClearColor)
554 Вызывает UpdatePlaceHolderRenderTarget(PlaceholderRenderTargetTmp, PlaceholderRenderTargetTmpName, RenderTargetSize, RenderTargetFormat, ClearColor)
557 Если (PreviousRenderTargetSize != GetRenderTargetSizeSafe(PlaceholderRenderTarget))
559   Вызывает OnChannelChanged.Broadcast(*this, EAvaBroadcastChannelChange::RenderTarget)
```

<a id="sym-835036"></a>

## FAvaBroadcastOutputChannel::UpdateOverridePlaceholder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 563 · function

```
void FAvaBroadcastOutputChannel::UpdateOverridePlaceholder()
```

AST · строки 563–635

```
565 Объявляет — const IAvaBroadcastSettings& BroadcastSettings = IAvaMediaModule::Get().GetBroadcastSettings();
567 Если (!BroadcastSettings.IsDrawPlaceholderWidget())
569   Вызывает OverridePlaceholderWidget.Reset()
570   Завершает вызов без значения
573 Объявляет — UClass* const CurrentOverridePlaceholderClass = OverridePlaceholderUserWidget ? OverridePlaceholderUserWidget->GetClass() : nullptr;
580 Объявляет — TSoftClassPtr<UUserWidget> PlaceholderWidgetClass(BroadcastSettings.GetPlaceholderWidgetClass());
581 Объявляет — UClass* const TargetOverridePlaceholderClass = PlaceholderWidgetClass.LoadSynchronous();
584 Если (CurrentOverridePlaceholderClass != TargetOverridePlaceholderClass)
586   Записывает в OverridePlaceholderUserWidget значение nullptr
587   Если (TargetOverridePlaceholderClass)
589     Записывает в OverridePlaceholderUserWidget значение NewObject<UUserWidget>(GetTransientPackage() , TargetOverridePlaceholderClass , NAME_None , RF_Transient)
595   Вызывает OverridePlaceholderWidget.Reset()
596   Если (OverridePlaceholderUserWidget)
598     Записывает в OverridePlaceholderWidget значение OverridePlaceholderUserWidget->TakeWidget()
601     Если (OverridePlaceholderWidget.IsValid())
604       Объявляет — bool bCanTick = false;
607       Если (OverridePlaceholderUserWidget->GetDesiredTickFrequency() == EWidgetTickFrequency::Auto)
610         Объявляет — UWidgetBlueprintGeneratedClass* const WidgetBPClass = Cast<UWidgetBlueprintGeneratedClass>(OverridePlaceholderUserWidget->GetClass());
611         Обновляет bCanTick операцией |= с !WidgetBPClass || WidgetBPClass->ClassRequiresNativeTick()
612         Обновляет bCanTick операцией |= с OverridePlaceholderUserWidget->bHasScriptImplementedTick
613         Если (!bCanTick)
615           Перебор — for (UUserWidgetExtension* const Extension : OverridePlaceholderUserWidget->GetExtensions(UUserWidgetExtension::StaticClass()))
617             Если (Extension->RequiresTick())
619               Записывает в bCanTick значение true
620               Выходит из ближайшего цикла или switch — break;
626       Вызывает OverridePlaceholderWidget->SetCanTick(bCanTick)
631 Если (OverridePlaceholderUserWidget && OverridePlaceholderUserWidget->Implements<UAvaBroadcastOutputChannelViewInterface>())
633   Вызывает IAvaBroadcastOutputChannelViewInterface::Execute_SetChannelName(OverridePlaceholderUserWidget, ChannelNameText)
```

<a id="sym-835037"></a>

## AreDimensionsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 637 · function

```
bool AreDimensionsValid(const UTextureRenderTarget2D * InRenderTarget,const int32 InMaxAllowedDrawSize)
```

AST · строки 637–643

```
639 Возвращает (InRenderTarget->SizeX <= 0 || InRenderTarget->SizeY <= 0 || InRenderTarget->SizeX > InMaxAllowedDrawSize || InRenderTarget->SizeY > InMaxAllowedDrawSize) ? false : true
```

<a id="sym-835038"></a>

## FAvaBroadcastOutputChannel::DrawPlaceholderWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 645 · function

```
void FAvaBroadcastOutputChannel::DrawPlaceholderWidget() const
```

AST · строки 645–688

```
647 Если (!IsValid(PlaceholderRenderTarget) || !IsValid(PlaceholderRenderTargetTmp))
649   Завершает вызов без значения
652 Объявляет — const int32 MaxAllowedDrawSize = GetMax2DTextureDimension();
654 Если (!AreDimensionsValid(PlaceholderRenderTarget.Get(), MaxAllowedDrawSize) || !AreDimensionsValid(PlaceholderRenderTargetTmp.Get(), MaxAllowedDrawSize))
657   Завершает вызов без значения
660 Объявляет — const bool bHasWidgetResources = PlaceholderWidget.IsValid() && WidgetRenderer.IsValid();
662 Если (IAvaMediaModule::Get().GetBroadcastSettings().IsDrawPlaceholderWidget() && bHasWidgetResources)
664   Объявляет — TSharedRef<SWidget> Widget = OverridePlaceholderWidget.IsValid() ? OverridePlaceholderWidget.ToSharedRef() : PlaceholderWidget.ToSharedRef();
669   Вызывает WidgetRenderer->DrawWidget(PlaceholderRenderTargetTmp.Get() , Widget , FVector2D(PlaceholderRenderTargetTmp->SizeX, PlaceholderRenderTargetTmp->SizeY) , FSlateApplication::Get().GetDeltaTime())
675   Объявляет — UTextureRenderTarget2D* SourceRT = PlaceholderRenderTargetTmp.Get();
676   Объявляет — UTextureRenderTarget2D* DestinationRT = PlaceholderRenderTarget.Get();
678   Вызывает ENQUEUE_RENDER_COMMAND(FAvaOutputInvertAlpha)( [SourceRT, DestinationRT](FRHICommandListImmediate& RHICmdList) { UE::AvaMedia::Private::ExecuteInvertAlphaConversionPass(RHICmdList, SourceRT, DestinationRT); })
684 Иначе
686   Вызывает UE::AvaBroadcastRenderTargetMediaUtils::ClearRenderTarget(PlaceholderRenderTarget.Get())
```

<a id="sym-835039"></a>

## FAvaBroadcastOutputChannel::DrawPlaceholderWidget::__anona776a0710102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 680 · function

```
FAvaBroadcastOutputChannel::DrawPlaceholderWidget::__anona776a0710102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 680–682

```
679 Захват лямбды — [SourceRT, DestinationRT]
681 Вызывает UE::AvaMedia::Private::ExecuteInvertAlphaConversionPass(RHICmdList, SourceRT, DestinationRT)
```

<a id="sym-835040"></a>

## FAvaBroadcastOutputChannel::IsValidChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 690 · function

```
bool FAvaBroadcastOutputChannel::IsValidChannel() const
```

AST · строки 690–693

```
692 Возвращает this != &FAvaBroadcastOutputChannel::GetNullChannel() && GetChannelName() != NAME_None
```

<a id="sym-835041"></a>

## FAvaBroadcastOutputChannel::StartChannelBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 695 · function

```
bool FAvaBroadcastOutputChannel::StartChannelBroadcast()
```

AST · строки 695–796

```
697 Объявляет — IAvaMediaModule& Module = IAvaMediaModule::Get();
698 Если (Module.IsPlaybackClientStarted())
700   Объявляет — const TArray<UMediaOutput*> RemoteMediaOutputs = GetRemoteMediaOutputs();
701   Если (!RemoteMediaOutputs.IsEmpty())
703     Вызывает Module.GetPlaybackClient().RequestBroadcast(ProfileName.ToString(), GetChannelName(), RemoteMediaOutputs, EAvaBroadcastAction::Start)
707 Объявляет — const FString ChannelName = GetChannelName().ToString();
709 Если (GetState() == EAvaBroadcastChannelState::Live)
711   Вызывает UE_LOGF(LogAvaOutputChannel, Warning , "Output Channel (%ls) attempted to Start Channel Broadcast while already Running!" , *ChannelName)
714   Возвращает true
718 Вызывает UpdateChannelResources(/*bInIsProfileActive*/true)
720 Объявляет — UTextureRenderTarget2D* const RenderTarget = GetCurrentRenderTarget(/*bInFallbackToPlaceholder*/true);
722 Перебор — for (UMediaOutput* MediaOutput : MediaOutputs)
724   Если (!IsValid(MediaOutput))
726     Вызывает UE_LOGF(LogAvaOutputChannel, Warning , "Output Channel (%ls) has an Invalid Media Output." , *ChannelName)
729     Переходит к следующей итерации — continue;
732   Вызывает ResetLocalMediaOutputStatus(MediaOutput)
735   Если (IsMediaOutputRemote(MediaOutput))
737     Переходит к следующей итерации — continue;
741   Если (!IsMediaOutputCompatible(MediaOutput, RenderTarget))
743     Вызывает StopCaptureForOutput(MediaOutput)
744     Переходит к следующей итерации — continue;
747   Объявляет — UMediaCapture* const MediaCapture = MediaOutput->CreateMediaCapture();
749   Если (!IsValid(MediaCapture))
751     Объявляет — FString& Message = EmplaceMessageForOutput(MediaOutput, EAvaBroadcastIssueSeverity::Errors);
754     Объявляет — FString FailureReason;
755     Если (!MediaOutput->Validate(FailureReason))
757       Записывает в Message значение FString::Printf(TEXT("Couldn't create media capture. %s"), *FailureReason)
759     Иначе
761       Записывает в Message значение FString::Printf(TEXT("Couldn't create media capture."))
764     Вызывает UE_LOGF(LogAvaOutputChannel, Error, "Output Channel (%ls) has a Media Output (%ls): %ls", *ChannelName, *MediaOutput->GetName(), *Message)
767     Вызывает StopCaptureForOutput(MediaOutput)
768     Переходит к следующей итерации — continue;
772   Объявляет — FMediaCaptureOptions CaptureOptions;
775   Записывает в CaptureOptions.bSkipFrameWhenRunningExpensiveTasks значение false
777   Записывает в CaptureOptions.bConvertToDesiredPixelFormat значение true
778   Записывает в CaptureOptions.OverrunAction значение UE::AvaMedia::Private::GetCaptureOverrunAction()
780   Вызывает check(RenderTarget)
781   Если (MediaCapture->CaptureTextureRenderTarget2D(RenderTarget, CaptureOptions))
783     Объявляет — FAvaBroadcastCapture& AvaMediaCapture = MediaCaptures.Emplace(MediaOutput);
784     Вызывает AvaMediaCapture.Reset(MediaCapture, MediaOutput, RenderTarget)
785     Вызывает AvaMediaCapture.OnMediaCaptureStateChanged.AddRaw(this, &FAvaBroadcastOutputChannel::OnAvaMediaCaptureStateChanged)
787   Иначе
789     Объявляет — FString& Message = EmplaceMessageForOutput(MediaOutput, EAvaBroadcastIssueSeverity::Errors);
790     Записывает в Message значение TEXT("Failed to initialize. See logs for more info.")
794 Вызывает RefreshState()
795 Возвращает true
```

<a id="sym-835042"></a>

## FAvaBroadcastOutputChannel::StopChannelBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 798 · function

```
void FAvaBroadcastOutputChannel::StopChannelBroadcast()
```

AST · строки 798–833

```
800 Вызывает StopPlaceholderTick()
802 Объявляет — IAvaMediaModule& Module = IAvaMediaModule::Get();
803 Если (Module.IsPlaybackClientStarted())
805   Объявляет — const TArray<UMediaOutput*> RemoteMediaOutputs = GetRemoteMediaOutputs();
806   Если (!RemoteMediaOutputs.IsEmpty())
808     Вызывает Module.GetPlaybackClient().RequestBroadcast(ProfileName.ToString(), GetChannelName(), RemoteMediaOutputs, EAvaBroadcastAction::Stop)
812 Перебор — for (const UMediaOutput* MediaOutput : MediaOutputs)
814   Вызывает ResetLocalMediaOutputStatus(MediaOutput)
815   Вызывает StopCaptureForOutput(MediaOutput)
818 Вызывает MediaCaptures.Reset()
819 Вызывает LastActivePlayableGroup.Reset()
820 Вызывает CurrentRenderTarget.Reset()
822 Если (IsValid(PlaceholderRenderTarget))
824   Вызывает PlaceholderRenderTarget->UpdateResourceImmediate()
827 Если (IsValid(PlaceholderRenderTargetTmp))
829   Вызывает PlaceholderRenderTargetTmp->UpdateResourceImmediate()
832 Вызывает SetState(EAvaBroadcastChannelState::Idle, EAvaBroadcastIssueSeverity::None)
```

<a id="sym-835043"></a>

## FAvaBroadcastOutputChannel::AddMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 835 · function

```
UMediaOutput * FAvaBroadcastOutputChannel::AddMediaOutput(const UClass * InMediaOutputClass,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

AST · строки 835–882

```
838 Если (InOutputInfo.IsRemote() && GetChannelType() == EAvaBroadcastChannelType::Preview)
840   Возвращает nullptr
843 Если (InMediaOutputClass && InMediaOutputClass->IsChildOf(UMediaOutput::StaticClass()))
845   Объявляет — UMediaOutput* const MediaOutput = NewObject<UMediaOutput>(UAvaBroadcast::GetBroadcast() , InMediaOutputClass , NAME_None , RF_Transactional);
852   Объявляет — static const int32 MinimumNumberOfTextureBuffers = 3;
853   Если (MediaOutput->NumberOfTextureBuffers < MinimumNumberOfTextureBuffers)
855     Записывает в MediaOutput->NumberOfTextureBuffers значение MinimumNumberOfTextureBuffers
862   Объявляет — FBoolProperty* const Property = FindFProperty<FBoolProperty>(MediaOutput->GetClass(), TEXT("bInvertKeyOutput"));
863   Если (Property)
865     Вызывает Property->SetPropertyValue(Property->ContainerPtrToValuePtr<bool>(MediaOutput, 0), true)
869   Объявляет — FAvaBroadcastMediaOutputInfo OutputInfo = InOutputInfo;
872   Если (OutputInfo.DeviceName.IsNone())
874     Записывает в OutputInfo.DeviceName значение FName(UE::AvaBroadcastOutputUtils::GetDeviceName(MediaOutput))
877   Вызывает AddMediaOutput(MediaOutput, OutputInfo)
879   Возвращает MediaOutput
881 Возвращает nullptr
```

<a id="sym-835044"></a>

## FAvaBroadcastOutputChannel::AddMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 884 · function

```
void FAvaBroadcastOutputChannel::AddMediaOutput(UMediaOutput * InMediaOutput,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

AST · строки 884–900

```
886 Если (IsValid(InMediaOutput))
889   Вызывает check(!(InOutputInfo.IsValid() && InOutputInfo.IsRemote() && GetChannelType() == EAvaBroadcastChannelType::Preview))
890   Ветка препроцессора — #if WITH_EDITOR
891     Вызывает InMediaOutput->OnOutputModified().AddRaw(this, &FAvaBroadcastOutputChannel::OnMediaOutputModified)
893   Вызывает MediaOutputs.Add(InMediaOutput)
894   Вызывает MediaOutputInfos.Add(InOutputInfo)
896   Вызывает OnChannelChanged.Broadcast(*this, EAvaBroadcastChannelChange::MediaOutputs)
897   Вызывает UpdateChannelResources(/*bInIsProfileActive*/true)
898   Вызывает RefreshState()
```

<a id="sym-835045"></a>

## FAvaBroadcastOutputChannel::RemoveMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 902 · function

```
int32 FAvaBroadcastOutputChannel::RemoveMediaOutput(UMediaOutput * InMediaOutput)
```

AST · строки 902–920

```
904 Объявляет — int32 RemoveCount = 0;
905 Объявляет — const int32 IndexToRemove = MediaOutputs.Find(InMediaOutput);
906 Если (IndexToRemove != INDEX_NONE)
908   Ветка препроцессора — #if WITH_EDITOR
909     Вызывает InMediaOutput->OnOutputModified().RemoveAll(this)
911   Записывает в RemoveCount значение 1
912   Вызывает MediaOutputs.RemoveAt(IndexToRemove)
913   Вызывает MediaOutputInfos.RemoveAt(IndexToRemove)
914   Вызывает LocalMediaOutputStatuses.Remove(InMediaOutput)
915   Вызывает OnChannelChanged.Broadcast(*this, EAvaBroadcastChannelChange::MediaOutputs)
916   Вызывает UpdateChannelResources(/*bInIsProfileActive*/true)
917   Вызывает RefreshState()
919 Возвращает RemoveCount
```

<a id="sym-835046"></a>

## FAvaBroadcastOutputChannel::OnMediaOutputModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 922 · function

```
void FAvaBroadcastOutputChannel::OnMediaOutputModified(UMediaOutput * InMediaOutput)
```

AST · строки 922–944

```
925 Если (const FString DeviceName = UE::AvaBroadcastOutputUtils::GetDeviceName(InMediaOutput); !DeviceName.IsEmpty())
927   Если (FAvaBroadcastMediaOutputInfo* OutputInfo = GetMediaOutputInfoMutable(InMediaOutput))
929     Записывает в OutputInfo->DeviceName значение FName(DeviceName)
933 Объявляет — IAvaMediaModule& AvaMediaModule = IAvaMediaModule::Get();
934 Если (IsMediaOutputRemote(InMediaOutput) && AvaMediaModule.IsPlaybackClientStarted())
936   Объявляет — IAvaPlaybackClient& PlaybackClient = AvaMediaModule.GetPlaybackClient();
937   Вызывает PlaybackClient.RequestBroadcast(ProfileName.ToString(), GetChannelName(), GetRemoteMediaOutputs(), EAvaBroadcastAction::UpdateConfig)
939 Иначе
941   Вызывает UpdateChannelResources(/*bInIsProfileActive*/true)
942   Вызывает RefreshState()
```

<a id="sym-835047"></a>

## FAvaBroadcastOutputChannel::SetProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 946 · function

```
void FAvaBroadcastOutputChannel::SetProfileName(FName InProfileName)
```

Выполняет присваивание ProfileName из InProfileName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 946–949

```
948 Записывает в ProfileName значение InProfileName
```

<a id="sym-835048"></a>

## FAvaBroadcastOutputChannel::PostLoadMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 951 · function

```
void FAvaBroadcastOutputChannel::PostLoadMediaOutputs(bool bInIsProfileActive,FAvaBroadcastProfile * InProfile)
```

AST · строки 951–955

```
953 Вызывает PostLoadMediaOutputs(bInIsProfileActive, InProfile ? InProfile->GetName() : NAME_None, InProfile ? &InProfile->GetBroadcast() : &UAvaBroadcast::Get())
```

<a id="sym-835049"></a>

## FAvaBroadcastOutputChannel::PostLoadMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 957 · function

```
void FAvaBroadcastOutputChannel::PostLoadMediaOutputs(bool bInIsProfileActive,FName InProfileName,UAvaBroadcast * InBroadcast)
```

AST · строки 957–1011

```
959 Записывает в ProfileName значение InProfileName
960 Записывает в ParentBroadcastWeak значение InBroadcast
963 Если (MediaOutputInfos.Num() != MediaOutputs.Num())
965   Вызывает MediaOutputInfos.Empty(MediaOutputs.Num())
966   Перебор — for (const UMediaOutput* Output : MediaOutputs)
968     Вызывает MediaOutputInfos.Add(UE::AvaMedia::Private::MediaOutputInfoHelper::InitFrom(Output))
973 Цикл — for (int32 OutputIndex = 0; OutputIndex < MediaOutputs.Num();)
975   Если (!IsValid(MediaOutputs[OutputIndex]))
977     Вызывает MediaOutputs.RemoveAt(OutputIndex)
978     Вызывает MediaOutputInfos.RemoveAt(OutputIndex)
980   Иначе
982     Операция — ++OutputIndex
987 Перебор — for (UMediaOutput* MediaOutput : MediaOutputs)
989   Вызывает MediaOutput->SetFlags(RF_Transactional)
993 Перебор — for (FAvaBroadcastMediaOutputInfo& MediaOutputInfo : MediaOutputInfos)
995   Вызывает MediaOutputInfo.PostLoad()
998 Ветка препроцессора — #if WITH_EDITOR
999   Перебор — for (UMediaOutput* MediaOutput : MediaOutputs)
1001     Если (!MediaOutput->OnOutputModified().IsBoundToObject(this))
1003       Вызывает MediaOutput->OnOutputModified().AddRaw(this, &FAvaBroadcastOutputChannel::OnMediaOutputModified)
1008 Вызывает OnChannelChanged.Broadcast(*this, EAvaBroadcastChannelChange::MediaOutputs)
1009 Вызывает UpdateChannelResources(bInIsProfileActive)
1010 Вызывает RefreshState()
```

<a id="sym-835050"></a>

## FAvaBroadcastOutputChannel::UpdateRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1013 · function

```
void FAvaBroadcastOutputChannel::UpdateRenderTarget(UAvaPlayableGroup * InPlayableGroup,UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 1013–1027

```
1018 Объявляет — const bool bRenderTargetChanged = CurrentRenderTarget.Get() != InRenderTarget;
1020 Записывает в LastActivePlayableGroup значение InPlayableGroup
1021 Записывает в CurrentRenderTarget значение InRenderTarget
1023 Если (bRenderTargetChanged)
1025   Вызывает UpdateViewportTarget()
```

<a id="sym-835051"></a>

## FAvaBroadcastOutputChannel::UpdateAudioDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1029 · function

```
void FAvaBroadcastOutputChannel::UpdateAudioDevice(const FAudioDeviceHandle & InAudioDeviceHandle)
```

AST · строки 1029–1039

```
1031 Перебор — for (TPair<TObjectPtr<UMediaOutput>, FAvaBroadcastCapture>& MediaCapture : MediaCaptures)
1033   Объявляет — UMediaCapture* MediaCapturePtr = MediaCapture.Value.MediaCapture;
1034   Если (MediaCapturePtr->GetCaptureAudioDevice().GetDeviceID() != InAudioDeviceHandle.GetDeviceID())
1036     Вызывает MediaCapturePtr->SetCaptureAudioDevice(InAudioDeviceHandle)
```

<a id="sym-835052"></a>

## FAvaBroadcastOutputChannel::GetLastActivePlayableGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1041 · function

```
UAvaPlayableGroup * FAvaBroadcastOutputChannel::GetLastActivePlayableGroup() const
```

Возвращает результат LastActivePlayableGroup.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1041–1044

```
1043 Возвращает LastActivePlayableGroup.Get()
```

<a id="sym-835053"></a>

## FAvaBroadcastOutputChannel::GetCurrentRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1046 · function

```
UTextureRenderTarget2D * FAvaBroadcastOutputChannel::GetCurrentRenderTarget(bool bInFallbackToPlaceholder) const
```

AST · строки 1046–1056

```
1048 Если (CurrentRenderTarget.IsValid())
1050   Возвращает CurrentRenderTarget.Get()
1053 Возвращает bInFallbackToPlaceholder ? GetPlaceholderRenderTarget() : nullptr
```

<a id="sym-835054"></a>

## FAvaBroadcastOutputChannel::GetPlaceholderRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1058 · function

```
UTextureRenderTarget2D * FAvaBroadcastOutputChannel::GetPlaceholderRenderTarget() const
```

Возвращает результат PlaceholderRenderTarget.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1061

```
1060 Возвращает PlaceholderRenderTarget.Get()
```

<a id="sym-835055"></a>

## FAvaBroadcastOutputChannel::HasAnyLocalMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1063 · function

```
bool FAvaBroadcastOutputChannel::HasAnyLocalMediaOutputs() const
```

AST · строки 1063–1073

```
1065 Перебор — for (const UMediaOutput* MediaOutput : MediaOutputs)
1067   Если (IsValid(MediaOutput) && !IsMediaOutputRemote(MediaOutput))
1069     Возвращает true
1072 Возвращает false
```

<a id="sym-835056"></a>

## FAvaBroadcastOutputChannel::HasAnyRemoteMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1075 · function

```
bool FAvaBroadcastOutputChannel::HasAnyRemoteMediaOutputs() const
```

AST · строки 1075–1085

```
1077 Перебор — for (const UMediaOutput* MediaOutput : MediaOutputs)
1079   Если (IsValid(MediaOutput) && IsMediaOutputRemote(MediaOutput))
1081     Возвращает true
1084 Возвращает false
```

<a id="sym-835057"></a>

## FAvaBroadcastOutputChannel::IsMediaOutputRemote

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1088 · function

```
bool FAvaBroadcastOutputChannel::IsMediaOutputRemote(const UMediaOutput * InMediaOutput) const
```

AST · строки 1088–1108

```
1092 Объявляет — const FAvaBroadcastMediaOutputInfo& OutputInfo = GetMediaOutputInfo(InMediaOutput);
1093 Если (OutputInfo.IsValid())
1095   Возвращает OutputInfo.IsRemote()
1101 Объявляет — IAvaMediaModule& AvaMediaModule = IAvaMediaModule::Get();
1102 Если (AvaMediaModule.IsPlaybackClientStarted())
1104   Возвращает AvaMediaModule.GetPlaybackClient().IsMediaOutputRemoteFallback(InMediaOutput)
1107 Возвращает false
```

<a id="sym-835058"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1110 · function

```
const FString & FAvaBroadcastOutputChannel::GetMediaOutputServerName(const UMediaOutput * InMediaOutput) const
```

Границы Ctags · строки 1110–1120

```
1112 Объявляет — const FAvaBroadcastMediaOutputInfo& OutputInfo = GetMediaOutputInfo(InMediaOutput);
1113 Если (OutputInfo.IsValid())
1115   Возвращает OutputInfo.ServerName
1118 Объявляет — static const FString EmptyString;
1119 Возвращает EmptyString
```

<a id="sym-835059"></a>

## FAvaBroadcastOutputChannel::GetRemoteMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1122 · function

```
TArray<UMediaOutput * > FAvaBroadcastOutputChannel::GetRemoteMediaOutputs() const
```

AST · строки 1122–1134

```
1124 Объявляет — TArray<UMediaOutput*> RemoteMediaOutputs;
1125 Вызывает RemoteMediaOutputs.Reserve(MediaOutputs.Num())
1126 Перебор — for (UMediaOutput* MediaOutput : MediaOutputs)
1128   Если (IsValid(MediaOutput) && IsMediaOutputRemote(MediaOutput))
1130     Вызывает RemoteMediaOutputs.Add(MediaOutput)
1133 Возвращает RemoteMediaOutputs
```

<a id="sym-835060"></a>

## FAvaBroadcastOutputChannel::IsMediaOutputCompatible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1136 · function

```
bool FAvaBroadcastOutputChannel::IsMediaOutputCompatible(UMediaOutput * InMediaOutput,UTextureRenderTarget2D * InRenderTarget) const
```

AST с фрагментами · строки 1136–1204

```
1139 Если (IsValid(InRenderTarget) && IsValid(InMediaOutput))
1143   Объявляет — const FIntPoint MediaOutputSize = InMediaOutput->GetRequestedSize();
1144   Объявляет — const FIntPoint RenderTargetSize = UE::AvaMediaRenderTargetUtils::GetRenderTargetSize(InRenderTarget);
1145   Если (MediaOutputSize != UMediaOutput::RequestCaptureSourceSize && MediaOutputSize != RenderTargetSize)
1147     Объявляет — FString& Message = EmplaceMessageForOutput(InMediaOutput, EAvaBroadcastIssueSeverity::Errors);
1148     Записывает в Message значение FString::Printf( TEXT("Media Output \"%s\" requested size (%d, %d) is not compatible with Channel \"%s\" Render Target \"%s\" size (%d, %d).") , *InMediaOutput->GetName(), MediaOutputSize.X, MediaOutputSize.Y , *GetChannelName().ToString() , *InRenderTarget->GetName(), RenderTargetSize.X, RenderTargetSize.Y)
1154     Вызывает UE_LOGF(LogAvaOutputChannel, Error, "%ls", *Message)
1155     Возвращает false
1161   Объявляет — const EPixelFormat MediaOutputFormat = InMediaOutput->GetRequestedPixelFormat();
1162   Объявляет — const EPixelFormat RenderTargetFormat = InRenderTarget->GetFormat();
1163   Если (MediaOutputFormat != PF_Unknown && MediaOutputFormat != RenderTargetFormat)
1165     Объявляет — const int32 TargetNumColorBits = UE::AvaMediaRenderTargetUtils::GetNumColorChannelBits(RenderTargetFormat);
1166     Объявляет — const int32 OutputNumColorBits = UE::AvaMediaRenderTargetUtils::GetNumColorChannelBits(MediaOutputFormat);
1167     Если (OutputNumColorBits > TargetNumColorBits)
1169       Объявляет — FString& Message = EmplaceMessageForOutput(InMediaOutput, EAvaBroadcastIssueSeverity::Errors);
1170       Записывает в Message значение FString::Printf( TEXT("Media Output \"%s\" requested format %s is not compatible with Channel \"%s\" Render Target \"%s\" format %s") TEXT(" because it has higher color precision (%d vs %d bits).") , *InMediaOutput->GetName(), GetPixelFormatString(MediaOutputFormat) , *GetChannelName().ToString() , *InRenderTarget->GetName(), GetPixelFormatString(RenderTargetFormat) , OutputNumColorBits, TargetNumColorBits)
1178       Вызывает UE_LOGF(LogAvaOutputChannel, Error, "%ls", *Message)
1179       Возвращает false
1184     Объявляет — const int32 TargetNumAlphaBits = UE::AvaMediaRenderTargetUtils::GetNumAlphaChannelBits(RenderTargetFormat);
1185     Объявляет — const int32 OutputNumAlphaBits = UE::AvaMediaRenderTargetUtils::GetNumAlphaChannelBits(MediaOutputFormat);
1186     Если (OutputNumAlphaBits > TargetNumAlphaBits)
1188       Объявляет — FString& Message = EmplaceMessageForOutput(InMediaOutput, EAvaBroadcastIssueSeverity::Warnings);
1189       Записывает в Message значение FString::Printf( TEXT("Media Output \"%s\" requested format %s is not compatible with Channel \"%s\" Render Target \"%s\" format %s") TEXT(" because it has higher alpha precision (%d vs %d bits).") , *InMediaOutput->GetName(), GetPixelFormatString(MediaOutputFormat) , *GetChannelName().ToString() , *InRenderTarget->GetName(), GetPixelFormatString(RenderTargetFormat) , OutputNumAlphaBits, TargetNumAlphaBits)
1197       Вызывает UE_LOGF(LogAvaOutputChannel, Warning, "%ls", *Message)
1201   Возвращает true
1203 Возвращает false
```

<a id="sym-835061"></a>

## FAvaBroadcastOutputChannel::UpdateViewportTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1206 · function

```
void FAvaBroadcastOutputChannel::UpdateViewportTarget()
```

AST · строки 1206–1279

```
1209 Если (GetState() == EAvaBroadcastChannelState::Live)
1211   Объявляет — UTextureRenderTarget2D* const RenderTarget = GetCurrentRenderTarget(/*bInFallbackToPlaceholder*/true);
1213   Объявляет — bool bNeedStateRefresh = false;
1217   Перебор — for (UMediaOutput* const MediaOutput : MediaOutputs)
1219     Если (!IsValid(MediaOutput))
1221       Переходит к следующей итерации — continue;
1224     Если (IsMediaOutputRemote(MediaOutput))
1226       Переходит к следующей итерации — continue;
1230     Если (GetMediaOutputState(MediaOutput) != EAvaBroadcastOutputState::Live)
1232       Переходит к следующей итерации — continue;
1238     Если (!IsMediaOutputCompatible(MediaOutput, RenderTarget))
1241       Вызывает StopCaptureForOutput(MediaOutput)
1242       Записывает в bNeedStateRefresh значение true
1243       Переходит к следующей итерации — continue;
1246     Объявляет — FAvaBroadcastCapture* AvaMediaCapture = MediaCaptures.Find(MediaOutput);
1247     Объявляет — UMediaCapture* const MediaCapture = AvaMediaCapture ? AvaMediaCapture->MediaCapture.Get() : nullptr;
1252     Если (!UE::AvaMedia::Private::IsCapturing(MediaCapture))
1254       Записывает в bNeedStateRefresh значение true
1255       Переходит к следующей итерации — continue;
1258     Вызывает check(RenderTarget)
1262     Если (AvaMediaCapture && AvaMediaCapture->RenderTarget.IsValid() && AvaMediaCapture->RenderTarget == RenderTarget)
1264       Переходит к следующей итерации — continue;
1267     Если (AvaMediaCapture && MediaCapture->UpdateTextureRenderTarget2D(RenderTarget))
1269       Записывает в AvaMediaCapture->RenderTarget значение RenderTarget
1273   Если (bNeedStateRefresh)
1275     Вызывает RefreshState()
1278 Вызывает OnChannelChanged.Broadcast(*this, EAvaBroadcastChannelChange::RenderTarget)
```

<a id="sym-835062"></a>

## FAvaBroadcastOutputChannel::GetMediaCaptureForOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1281 · function

```
UMediaCapture * FAvaBroadcastOutputChannel::GetMediaCaptureForOutput(const UMediaOutput * InMediaOutput) const
```

AST · строки 1281–1285

```
1283 Объявляет — const FAvaBroadcastCapture* AvaMediaCapture = MediaCaptures.Find(InMediaOutput);
1284 Возвращает AvaMediaCapture ? AvaMediaCapture->MediaCapture : nullptr
```

<a id="sym-835063"></a>

## FAvaBroadcastOutputChannel::StopCaptureForOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1287 · function

```
void FAvaBroadcastOutputChannel::StopCaptureForOutput(const UMediaOutput * InMediaOutput)
```

AST · строки 1287–1295

```
1289 Объявляет — UMediaCapture* const MediaCapture = GetMediaCaptureForOutput(InMediaOutput);
1290 Если (IsValid(MediaCapture) && UE::AvaMedia::Private::IsCapturing(MediaCapture))
1292   Вызывает MediaCapture->StopCapture(/*bAllowPendingFrameToBeProcess*/false)
1294 Вызывает MediaCaptures.Remove(InMediaOutput)
```

<a id="sym-835064"></a>

## FAvaBroadcastOutputChannel::TickPlaceholder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1297 · function

```
void FAvaBroadcastOutputChannel::TickPlaceholder(float)
```

AST · строки 1297–1304

```
1300 Если (GetState() == EAvaBroadcastChannelState::Live && !IsValid(GetCurrentRenderTarget(/*bInFallbackToPlaceholder*/false)))
1302   Вызывает DrawPlaceholderWidget()
```

<a id="sym-835065"></a>

## FAvaBroadcastOutputChannel::StartPlaceholderTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1306 · function

```
void FAvaBroadcastOutputChannel::StartPlaceholderTick()
```

AST · строки 1306–1312

```
1308 Если (!PlaceholderTickHandle.IsValid() && FSlateApplication::IsInitialized())
1310   Записывает в PlaceholderTickHandle значение FSlateApplication::Get().OnPreTick().AddRaw(this, &FAvaBroadcastOutputChannel::TickPlaceholder)
```

<a id="sym-835066"></a>

## FAvaBroadcastOutputChannel::StopPlaceholderTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1314 · function

```
void FAvaBroadcastOutputChannel::StopPlaceholderTick()
```

AST · строки 1314–1322

```
1316 Если (PlaceholderTickHandle.IsValid() && FSlateApplication::IsInitialized())
1318   Вызывает FSlateApplication::Get().OnPreTick().Remove(PlaceholderTickHandle)
1320 Вызывает PlaceholderTickHandle.Reset()
1321 Вызывает ReleasePlaceholderResources()
```

<a id="sym-835067"></a>

## FAvaBroadcastOutputChannel::OnAvaMediaCaptureStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1324 · function

```
void FAvaBroadcastOutputChannel::OnAvaMediaCaptureStateChanged(const UMediaCapture * InMediaCapture,const UMediaOutput * InMediaOutput)
```

AST · строки 1324–1332

```
1326 Вызывает RefreshState()
1331 Вызывает OnMediaOutputStateChanged.Broadcast(*this, InMediaOutput)
```

<a id="sym-835068"></a>

## FAvaBroadcastOutputChannel::UpdateChannelResources

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1334 · function

```
void FAvaBroadcastOutputChannel::UpdateChannelResources(bool bInIsProfileActive)
```

AST · строки 1334–1349

```
1336 Записывает в ChannelNameText значение FText::FromName(GetChannelName())
1338 Если (bInIsProfileActive)
1341   Вызывает UpdatePlaceholder()
1343 Иначе
1346   Вызывает ReleasePlaceholderResources()
1347   Вызывает ReleasePlaceholderRenderTargets()
```

<a id="sym-835069"></a>

## FAvaBroadcastOutputChannel::DetermineRenderTargetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1351 · function

```
FIntPoint FAvaBroadcastOutputChannel::DetermineRenderTargetSize() const
```

AST · строки 1351–1367

```
1355 Перебор — for (UMediaOutput* const MediaOutput : MediaOutputs)
1357   Если (IsValid(MediaOutput))
1359     Объявляет — const FIntPoint TargetSize = MediaOutput->GetRequestedSize();
1360     Если (TargetSize != UMediaOutput::RequestCaptureSourceSize && TargetSize.X > 0 && TargetSize.Y > 0)
1362       Возвращает TargetSize
1366 Возвращает GetDefaultMediaOutputSize(GetChannelType())
```

<a id="sym-835070"></a>

## FAvaBroadcastOutputChannel::DetermineRenderTargetFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1369 · function

```
EPixelFormat FAvaBroadcastOutputChannel::DetermineRenderTargetFormat() const
```

AST · строки 1369–1427

```
1373 Объявляет — EPixelFormat HighestBitsPerColorChannelFormat = PF_Unknown;
1374 Объявляет — int32 HighestNumBitsPerColorChannel = 0;
1375 Объявляет — int32 HighestNumColorComponents = 0;
1376 Объявляет — EPixelFormat HighestAlphaBitsFormat = PF_Unknown;
1377 Объявляет — int32 HighestNumAlphaBits = 0;
1379 Перебор — for (const UMediaOutput* const MediaOutput : MediaOutputs)
1381   Если (IsValid(MediaOutput))
1383     Объявляет — const EPixelFormat TargetFormat = MediaOutput->GetRequestedPixelFormat();
1384     Если (TargetFormat != PF_Unknown)
1386       Объявляет — const int32 NumBitsPerColorChannel = UE::AvaMediaRenderTargetUtils::GetNumColorChannelBits(TargetFormat);
1387       Объявляет — const int32 NumColorComponents = UE::AvaMediaRenderTargetUtils::GetNumColorComponents(TargetFormat);
1390       Если (NumBitsPerColorChannel > HighestNumBitsPerColorChannel && NumColorComponents >= HighestNumColorComponents)
1392         Записывает в HighestNumBitsPerColorChannel значение NumBitsPerColorChannel
1393         Записывает в HighestNumColorComponents значение NumColorComponents
1394         Записывает в HighestBitsPerColorChannelFormat значение TargetFormat
1397       Объявляет — const int32 NumAlphaBits = UE::AvaMediaRenderTargetUtils::GetNumAlphaChannelBits(TargetFormat);
1398       Если (NumAlphaBits > HighestNumAlphaBits)
1400         Записывает в HighestNumAlphaBits значение NumAlphaBits
1401         Записывает в HighestAlphaBitsFormat значение TargetFormat
1411 Если (HighestNumAlphaBits > HighestNumBitsPerColorChannel && HighestAlphaBitsFormat != PF_Unknown)
1413   Возвращает HighestAlphaBitsFormat
1416 Если (HighestBitsPerColorChannelFormat != PF_Unknown)
1418   Возвращает HighestBitsPerColorChannelFormat
1421 Если (HighestAlphaBitsFormat != PF_Unknown)
1423   Возвращает HighestAlphaBitsFormat
1426 Возвращает GetDefaultMediaOutputFormat()
```

<a id="sym-835071"></a>

## FAvaBroadcastOutputChannel::GetDefaultMediaOutputSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1429 · function

```
FIntPoint FAvaBroadcastOutputChannel::GetDefaultMediaOutputSize(EAvaBroadcastChannelType InChannelType)
```

AST · строки 1429–1439

```
1432 Если (InChannelType == EAvaBroadcastChannelType::Preview)
1434   Возвращает UAvaMediaSettings::Get().PreviewDefaultResolution
1438 Возвращает IAvaMediaModule::Get().GetBroadcastSettings().GetDefaultResolution()
```

<a id="sym-835072"></a>

## FAvaBroadcastOutputChannel::GetDefaultMediaOutputFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1441 · function

```
EPixelFormat FAvaBroadcastOutputChannel::GetDefaultMediaOutputFormat()
```

AST · строки 1441–1444

```
1443 Возвращает IAvaMediaModule::Get().GetBroadcastSettings().GetDefaultPixelFormat()
```

<a id="sym-835073"></a>

## FAvaBroadcastOutputChannel::SetViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1446 · function

```
void FAvaBroadcastOutputChannel::SetViewportQualitySettings(const FAvaViewportQualitySettings & InQualitySettings)
```

AST · строки 1446–1450

```
1448 Записывает в QualitySettings значение InQualitySettings
1449 Вызывает OnChannelChanged.Broadcast(*this, EAvaBroadcastChannelChange::Settings)
```

<a id="sym-835074"></a>

## FAvaBroadcastOutputChannel::EmplaceMessageForOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1452 · function

```
FString & FAvaBroadcastOutputChannel::EmplaceMessageForOutput(const UMediaOutput * InMediaOutput,EAvaBroadcastIssueSeverity InSeverity) const
```

Границы Ctags · строки 1452–1457

```
1454 Объявляет — FLocalMediaOutputStatus& LocalMediaOutputStatus = LocalMediaOutputStatuses.Emplace(InMediaOutput);
1455 Записывает в LocalMediaOutputStatus.Severity значение InSeverity
1456 Возвращает LocalMediaOutputStatus.Messages.Emplace_GetRef()
```

<a id="sym-835075"></a>

## FAvaBroadcastOutputChannel::GetLocalSeverityForOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1459 · function

```
EAvaBroadcastIssueSeverity FAvaBroadcastOutputChannel::GetLocalSeverityForOutput(const UMediaOutput * InMediaOutput) const
```

AST · строки 1459–1463

```
1461 Объявляет — const FLocalMediaOutputStatus* LocalMediaOutputStatus = LocalMediaOutputStatuses.Find(InMediaOutput);
1462 Возвращает LocalMediaOutputStatus ? LocalMediaOutputStatus->Severity : EAvaBroadcastIssueSeverity::None
```

<a id="sym-835076"></a>

## FAvaBroadcastOutputChannel::ResetLocalMediaOutputStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/AvaBroadcastOutputChannel.cpp, строка 1465 · function

```
void FAvaBroadcastOutputChannel::ResetLocalMediaOutputStatus(const UMediaOutput * InMediaOutput)
```

AST · строки 1465–1471

```
1467 Если (IsValid(InMediaOutput))
1469   Вызывает LocalMediaOutputStatuses.Add(InMediaOutput,FLocalMediaOutputStatus())
```

<a id="sym-835077"></a>

## SAvaBroadcastPlaceholderWidget::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/Slate/SAvaBroadcastPlaceholderWidget.cpp, строка 15 · function

```
void SAvaBroadcastPlaceholderWidget::Construct(const FArguments & InArgs)
```

AST · строки 15–93

```
17 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.1f) [ SNew(SBox) ] + SVerticalBox::Slot() .FillHeight(0.2f) .VAlign(EVerticalAlignment::VAlign_Fill) .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SAssignNew(ChannelText, STextBlock) .Justification(ETextJustify::Center) ] ] + SVerticalBox::Slot() .FillHeight(0.5f) .VAlign(EVerticalAlignment::VAlign_Fill) .HAlign(EHorizontalAlignment::HAlign_Fill) .Padding(0.f, 25.f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .Image(FAvaMediaStyle::Get().GetBrush(TEXT("AvaMedia.UnrealIcon"))) ] ] + SVerticalBox::Slot() .FillHeight(0.1f) .VAlign(EVerticalAlignment::VAlign_Fill) .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.2f) .Padding(0.f, 5.f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SCircularThrobber) .Period(1.f) .NumPieces(3) ] ] + SHorizontalBox::Slot() .FillWidth(0.8f) .Padding(5.f, 0.f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(STextBlock) .Text(LOCTEXT("WaitingForPlayback_Text", "Waiting for Playback")) ] ] ] ] + SVerticalBox::Slot() .FillHeight(0.1f) [ SNew(SBox) ] ]
```

<a id="sym-835078"></a>

## SAvaBroadcastPlaceholderWidget::SetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/Slate/SAvaBroadcastPlaceholderWidget.cpp, строка 95 · function

```
void SAvaBroadcastPlaceholderWidget::SetChannelName(const FText & InChannelName)
```

AST · строки 95–101

```
97 Если (ChannelText.IsValid())
99   Вызывает ChannelText->SetText(InChannelName)
```

<a id="sym-835079"></a>

## SAvaBroadcastPlaceholderWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/Slate/SAvaBroadcastPlaceholderWidget.h, строка 14 · function

```
SAvaBroadcastPlaceholderWidget::SLATE_BEGIN_ARGS(SAvaBroadcastPlaceholderWidget)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-835080"></a>

## SAvaBroadcastPlaceholderWidget::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/Slate/SAvaBroadcastPlaceholderWidget.h, строка 15 · prototype

```
SAvaBroadcastPlaceholderWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-835081"></a>

## SAvaBroadcastPlaceholderWidget::SetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/Channel/Slate/SAvaBroadcastPlaceholderWidget.h, строка 20 · prototype

```
void SAvaBroadcastPlaceholderWidget::SetChannelName(const FText & InChannelName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835078)

<a id="sym-835082"></a>

## FAvaBroadcastDeviceProviderData::PopulateFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 15 · function

```
void FAvaBroadcastDeviceProviderData::PopulateFrom(const FName & InName,const IMediaIOCoreDeviceProvider * InDeviceProvider)
```

AST · строки 15–38

```
17 Записывает в Name значение InName
18 Записывает в Connections значение InDeviceProvider->GetConnections()
19 Записывает в Configurations значение InDeviceProvider->GetConfigurations()
20 Записывает в Devices значение InDeviceProvider->GetDevices()
22 Записывает в InputConfigurations значение InDeviceProvider->GetInputConfigurations()
23 Записывает в OutputConfigurations значение InDeviceProvider->GetOutputConfigurations()
24 Записывает в TimecodeConfigurations значение InDeviceProvider->GetTimecodeConfigurations()
25 Записывает в DefaultConfiguration значение InDeviceProvider->GetDefaultConfiguration()
26 Записывает в DefaultMode значение InDeviceProvider->GetDefaultMode()
27 Записывает в DefaultInputConfiguration значение InDeviceProvider->GetDefaultInputConfiguration()
28 Записывает в DefaultOutputConfiguration значение InDeviceProvider->GetDefaultOutputConfiguration()
29 Записывает в DefaultTimecodeConfiguration значение InDeviceProvider->GetDefaultTimecodeConfiguration()
31 Ветка препроцессора — #if WITH_EDITOR
32   Записывает в bShowInputTransportInSelector значение InDeviceProvider->ShowInputTransportInSelector()
33   Записывает в bShowOutputTransportInSelector значение InDeviceProvider->ShowOutputTransportInSelector()
34   Записывает в bShowInputKeyInSelector значение InDeviceProvider->ShowInputKeyInSelector()
35   Записывает в bShowOutputKeyInSelector значение InDeviceProvider->ShowOutputKeyInSelector()
36   Записывает в bShowReferenceInSelector значение InDeviceProvider->ShowReferenceInSelector()
```

<a id="sym-835083"></a>

## FDeviceProviderDataHelper::ApplyServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 41 · function

```
void FDeviceProviderDataHelper::ApplyServerName(const FString & InServerName,FMediaIODevice & OutDevice)
```

AST · строки 41–45

```
43 Объявляет — FString NewDeviceName = FString::Printf(TEXT("%s: %s"), *InServerName, * OutDevice.DeviceName.ToString());
44 Записывает в OutDevice.DeviceName значение *NewDeviceName
```

<a id="sym-835084"></a>

## FDeviceProviderDataHelper::ApplyServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 46 · function

```
void FDeviceProviderDataHelper::ApplyServerName(const FString & InServerName,FMediaIOConnection & OutConnection)
```

Передаёт управление ApplyServerName с аргументами InServerName, OutConnection.Device. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает ApplyServerName(InServerName, OutConnection.Device)
```

<a id="sym-835085"></a>

## FDeviceProviderDataHelper::ApplyServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 50 · function

```
void FDeviceProviderDataHelper::ApplyServerName(const FString & InServerName,FMediaIOConfiguration & OutConfig)
```

Передаёт управление ApplyServerName с аргументами InServerName, OutConfig.MediaConnection. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает ApplyServerName(InServerName, OutConfig.MediaConnection)
```

<a id="sym-835086"></a>

## FDeviceProviderDataHelper::ApplyServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 54 · function

```
void FDeviceProviderDataHelper::ApplyServerName(const FString & InServerName,FMediaIOInputConfiguration & OutConfig)
```

Передаёт управление ApplyServerName с аргументами InServerName, OutConfig.MediaConfiguration. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает ApplyServerName(InServerName, OutConfig.MediaConfiguration)
```

<a id="sym-835087"></a>

## FDeviceProviderDataHelper::ApplyServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 58 · function

```
void FDeviceProviderDataHelper::ApplyServerName(const FString & InServerName,FMediaIOOutputConfiguration & OutConfig)
```

Передаёт управление ApplyServerName с аргументами InServerName, OutConfig.MediaConfiguration. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает ApplyServerName(InServerName, OutConfig.MediaConfiguration)
```

<a id="sym-835088"></a>

## FDeviceProviderDataHelper::ApplyServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 62 · function

```
void FDeviceProviderDataHelper::ApplyServerName(const FString & InServerName,FMediaIOVideoTimecodeConfiguration & OutConfig)
```

Передаёт управление ApplyServerName с аргументами InServerName, OutConfig.MediaConfiguration. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает ApplyServerName(InServerName, OutConfig.MediaConfiguration)
```

<a id="sym-835089"></a>

## FAvaBroadcastDeviceProviderData::ApplyServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 68 · function

```
void FAvaBroadcastDeviceProviderData::ApplyServerName(const FString & InServerName)
```

AST · строки 68–99

```
70 Перебор — for (FMediaIOConnection& Connection : Connections)
72   Вызывает FDeviceProviderDataHelper::ApplyServerName(InServerName,Connection)
74 Перебор — for (FMediaIOConfiguration& Config : Configurations)
76   Вызывает FDeviceProviderDataHelper::ApplyServerName(InServerName,Config)
78 Перебор — for (FMediaIODevice& Device : Devices)
80   Вызывает FDeviceProviderDataHelper::ApplyServerName(InServerName,Device)
82 Перебор — for (FMediaIOInputConfiguration& Config : InputConfigurations)
84   Вызывает FDeviceProviderDataHelper::ApplyServerName(InServerName,Config)
86 Перебор — for (FMediaIOOutputConfiguration& Config : OutputConfigurations)
88   Вызывает FDeviceProviderDataHelper::ApplyServerName(InServerName,Config)
90 Перебор — for (FMediaIOVideoTimecodeConfiguration& Config : TimecodeConfigurations)
92   Вызывает FDeviceProviderDataHelper::ApplyServerName(InServerName,Config)
95 Вызывает FDeviceProviderDataHelper::ApplyServerName(InServerName,DefaultConfiguration)
96 Вызывает FDeviceProviderDataHelper::ApplyServerName(InServerName,DefaultInputConfiguration)
97 Вызывает FDeviceProviderDataHelper::ApplyServerName(InServerName,DefaultOutputConfiguration)
98 Вызывает FDeviceProviderDataHelper::ApplyServerName(InServerName,DefaultTimecodeConfiguration)
```

<a id="sym-835090"></a>

## FDeviceProviderDataListHelper::GetJsonSaveFilepath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 103 · function

```
const TCHAR * FDeviceProviderDataListHelper::GetJsonSaveFilepath()
```

AST · строки 103–107

```
105 Объявляет — static const FString SaveFilepath = FPaths::ProjectConfigDir() / TEXT("DeviceProviders.json");
106 Возвращает *SaveFilepath
```

<a id="sym-835091"></a>

## FDeviceProviderDataListHelper::GetXmlSaveFilepath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 108 · function

```
const TCHAR * FDeviceProviderDataListHelper::GetXmlSaveFilepath()
```

AST · строки 108–112

```
110 Объявляет — static const FString SaveFilepath = FPaths::ProjectConfigDir() / TEXT("DeviceProviders.xml");
111 Возвращает *SaveFilepath
```

<a id="sym-835092"></a>

## FAvaBroadcastDeviceProviderDataList::SaveToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 116 · function

```
bool FAvaBroadcastDeviceProviderDataList::SaveToJson()
```

AST · строки 116–125

```
118 Объявляет — TUniquePtr<FArchive> FileWriter( IFileManager::Get().CreateFileWriter(FDeviceProviderDataListHelper::GetJsonSaveFilepath()));
120 Объявляет — FJsonStructSerializerBackend Backend(*FileWriter, EStructSerializerBackendFlags::Default);
121 Вызывает FStructSerializer::Serialize(*this, Backend)
123 Вызывает FileWriter->Close()
124 Возвращает !FileWriter->IsError()
```

<a id="sym-835093"></a>

## FAvaBroadcastDeviceProviderDataList::SaveToXml

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 127 · function

```
bool FAvaBroadcastDeviceProviderDataList::SaveToXml()
```

AST · строки 127–137

```
129 Объявляет — TUniquePtr<FArchive> FileWriter( IFileManager::Get().CreateFileWriter(FDeviceProviderDataListHelper::GetXmlSaveFilepath()));
131 Объявляет — FXmlStructSerializerBackend Backend(*FileWriter, EStructSerializerBackendFlags::Default);
132 Вызывает FStructSerializer::Serialize(*this, Backend)
133 Вызывает Backend.SaveDocument()
135 Вызывает FileWriter->Close()
136 Возвращает !FileWriter->IsError()
```

<a id="sym-835094"></a>

## FAvaBroadcastDeviceProviderDataList::LoadFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 139 · function

```
bool FAvaBroadcastDeviceProviderDataList::LoadFromJson()
```

AST · строки 139–148

```
141 Объявляет — const TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>( IFileManager::Get().CreateFileReader(FDeviceProviderDataListHelper::GetJsonSaveFilepath()));
143 Объявляет — FJsonStructDeserializerBackend Backend(*FileReader);
144 Вызывает FStructDeserializer::Deserialize(*this, Backend)
146 Вызывает FileReader->Close()
147 Возвращает !FileReader->IsError()
```

<a id="sym-835095"></a>

## FAvaBroadcastDeviceProviderDataList::Populate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderData.cpp, строка 150 · function

```
void FAvaBroadcastDeviceProviderDataList::Populate(const FString & InAssignedServerName)
```

AST · строки 150–167

```
152 Записывает в ServerName значение InAssignedServerName
154 Если (!IMediaIOCoreModule::IsAvailable())
156   Вызывает UE_LOGF(LogTemp, Error, "IMediaIOCoreModule is not available, sad face.")
157   Завершает вызов без значения
160 Объявляет — const TConstArrayView<IMediaIOCoreDeviceProvider*> LocalDeviceProviders = IMediaIOCoreModule::Get().GetDeviceProviders();
161 Перебор — for (IMediaIOCoreDeviceProvider* DeviceProvider : LocalDeviceProviders)
163   Объявляет — FAvaBroadcastDeviceProviderData DeviceProviderData;
164   Вызывает DeviceProviderData.PopulateFrom(DeviceProvider->GetFName(), DeviceProvider)
165   Вызывает DeviceProviders.Add(DeviceProviderData)
```

<a id="sym-835096"></a>

## FAvaBroadcastDeviceProviderProxy::FAvaBroadcastDeviceProviderProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 17 · function

```
FAvaBroadcastDeviceProviderProxy::FAvaBroadcastDeviceProviderProxy(FAvaBroadcastDeviceProviderProxyManager * InManager,const FAvaBroadcastDeviceProviderData & InData)
```

AST · строки 17–22

```
18 Инициализирует — : Manager(InManager) , Data(InData)
20 Пустое тело функции.
```

<a id="sym-835097"></a>

## FAvaBroadcastDeviceProviderProxy::GetConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 24 · function

```
TArray<FMediaIOConfiguration> FAvaBroadcastDeviceProviderProxy::GetConfigurations(bool bAllowInput,bool bAllowOutput) const
```

AST · строки 24–35

```
26 Объявляет — TArray<FMediaIOConfiguration> Out;
27 Перебор — for (const FMediaIOConfiguration& Config : Data.Configurations)
29   Если ((Config.bIsInput && bAllowInput) || (!Config.bIsInput && bAllowOutput))
31     Вызывает Out.Add(Config)
34 Возвращает Out
```

<a id="sym-835098"></a>

## FAvaBroadcastDeviceProviderProxy::GetModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 37 · function

```
TArray<FMediaIOMode> FAvaBroadcastDeviceProviderProxy::GetModes(const FMediaIODevice & InDevice,bool bInOutput) const
```

AST · строки 37–40

```
39 Возвращает Data.Modes
```

<a id="sym-835099"></a>

## FAvaBroadcastDeviceProviderWrapper::FAvaBroadcastDeviceProviderWrapper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 46 · function

```
FAvaBroadcastDeviceProviderWrapper::FAvaBroadcastDeviceProviderWrapper(FName InName,FAvaBroadcastDeviceProviderProxyManager * InManager)
```

AST · строки 46–50

```
47 Инициализирует — : Manager(InManager) , Name(InName) , DummyProxy(InManager, FAvaBroadcastDeviceProviderData())
50 Пустое тело функции.
```

<a id="sym-835100"></a>

## FAvaBroadcastDeviceProviderWrapper::AddProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 52 · function

```
void FAvaBroadcastDeviceProviderWrapper::AddProvider(const FString & InServerName,IMediaIOCoreDeviceProvider * InProvider,bool bInIsLocal)
```

AST · строки 52–69

```
54 Если (bInIsLocal)
56   Записывает в LocalProvider значение InProvider
59 Перебор — for (FProviderInfo& Info : Providers)
61   Если (Info.ServerName == InServerName)
63     Записывает в Info.Provider значение InProvider
64     Завершает вызов без значения
68 Вызывает Providers.Add(FProviderInfo{InServerName, InProvider, nullptr})
```

<a id="sym-835101"></a>

## FAvaBroadcastDeviceProviderWrapper::AddProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 71 · function

```
void FAvaBroadcastDeviceProviderWrapper::AddProvider(const FString & InServerName,TUniquePtr<FAvaBroadcastDeviceProviderProxy> && InProviderProxy)
```

AST · строки 71–84

```
73 Перебор — for (FProviderInfo& Info : Providers)
75   Если (Info.ServerName == InServerName)
77     Записывает в Info.Proxy значение MoveTemp(InProviderProxy)
78     Записывает в Info.Provider значение Info.Proxy.Get()
79     Завершает вызов без значения
83 Вызывает Providers.Add(FProviderInfo{InServerName, InProviderProxy.Get(), MoveTemp(InProviderProxy)})
```

<a id="sym-835102"></a>

## FAvaBroadcastDeviceProviderWrapper::RemoveProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 86 · function

```
void FAvaBroadcastDeviceProviderWrapper::RemoveProvider(IMediaIOCoreDeviceProvider * InProvider)
```

AST · строки 86–97

```
88 Цикл — for (int32 i = 0; i < Providers.Num(); ++i)
90   Если (Providers[i].Provider == InProvider)
92     Вызывает OnRemoveProvider(InProvider)
93     Вызывает Providers.RemoveAt(i)
94     Завершает вызов без значения
```

<a id="sym-835103"></a>

## FAvaBroadcastDeviceProviderWrapper::RemoveProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 99 · function

```
void FAvaBroadcastDeviceProviderWrapper::RemoveProvider(const FString & InServerName)
```

AST · строки 99–110

```
101 Цикл — for (int32 i = 0; i < Providers.Num(); ++i)
103   Если (Providers[i].ServerName == InServerName)
105     Вызывает OnRemoveProvider(Providers[i].Provider)
106     Вызывает Providers.RemoveAt(i)
107     Завершает вызов без значения
```

<a id="sym-835104"></a>

## FAvaBroadcastDeviceProviderWrapper::GetProviderForDeviceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 112 · function

```
const IMediaIOCoreDeviceProvider * FAvaBroadcastDeviceProviderWrapper::GetProviderForDeviceName(const FName & InDeviceName) const
```

AST · строки 112–125

```
114 Объявляет — const FString DeviceName = InDeviceName.ToString();
115 Перебор — for (const FProviderInfo& ProviderInfo : Providers)
119   Если (DeviceName.StartsWith(ProviderInfo.ServerName))
121     Возвращает (ProviderInfo.Proxy.IsValid()) ? ProviderInfo.Proxy.Get() : ProviderInfo.Provider
124 Возвращает GetLocalProvider()
```

<a id="sym-835105"></a>

## FAvaBroadcastDeviceProviderWrapper::GetProviderForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 127 · function

```
const IMediaIOCoreDeviceProvider * FAvaBroadcastDeviceProviderWrapper::GetProviderForServer(const FString & InServerName) const
```

AST · строки 127–139

```
129 Перебор — for (const FProviderInfo& ProviderInfo : Providers)
133   Если (ProviderInfo.ServerName == InServerName)
135     Возвращает (ProviderInfo.Proxy.IsValid()) ? ProviderInfo.Proxy.Get() : ProviderInfo.Provider
138 Возвращает nullptr
```

<a id="sym-835106"></a>

## FAvaBroadcastDeviceProviderWrapper::GetServerNameForDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 141 · function

```
FString FAvaBroadcastDeviceProviderWrapper::GetServerNameForDevice(const FName & InDeviceName) const
```

AST · строки 141–152

```
144 Перебор — for (const FProviderInfo& ProviderInfo : Providers)
146   Если (FAvaBroadcastDeviceProviderProxyManager::IsDevicePresent(ProviderInfo.Provider, InDeviceName))
148     Возвращает ProviderInfo.ServerName
151 Возвращает FString()
```

<a id="sym-835107"></a>

## FAvaBroadcastDeviceProviderWrapper::ShouldRemove

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 154 · function

```
bool FAvaBroadcastDeviceProviderWrapper::ShouldRemove() const
```

AST · строки 154–158

```
157 Возвращает (Providers.IsEmpty() || (Providers.Num() == 1 && Providers[0].Provider == LocalProvider))
```

<a id="sym-835108"></a>

## FAvaBroadcastDeviceProviderWrapper::GetConnections

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 160 · function

```
TArray<FMediaIOConnection> FAvaBroadcastDeviceProviderWrapper::GetConnections() const
```

AST · строки 160–173

```
162 Если (Providers.Num() == 1)
164   Возвращает Providers[0].Provider->GetConnections()
167 Объявляет — TArray<FMediaIOConnection> Connections;
168 Перебор — for (const FProviderInfo& Info : Providers)
170   Вызывает Connections.Append(Info.Provider->GetConnections())
172 Возвращает Connections
```

<a id="sym-835109"></a>

## FAvaBroadcastDeviceProviderWrapper::GetConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 175 · function

```
TArray<FMediaIOConfiguration> FAvaBroadcastDeviceProviderWrapper::GetConfigurations() const
```

AST · строки 175–188

```
177 Если (Providers.Num() == 1)
179   Возвращает Providers[0].Provider->GetConfigurations()
182 Объявляет — TArray<FMediaIOConfiguration> Configurations;
183 Перебор — for (const FProviderInfo& Info : Providers)
185   Вызывает Configurations.Append(Info.Provider->GetConfigurations())
187 Возвращает Configurations
```

<a id="sym-835110"></a>

## FAvaBroadcastDeviceProviderWrapper::GetConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 190 · function

```
TArray<FMediaIOConfiguration> FAvaBroadcastDeviceProviderWrapper::GetConfigurations(bool bInAllowInput,bool bInAllowOutput) const
```

AST · строки 190–203

```
192 Если (Providers.Num() == 1)
194   Возвращает Providers[0].Provider->GetConfigurations(bInAllowInput, bInAllowOutput)
197 Объявляет — TArray<FMediaIOConfiguration> Configurations;
198 Перебор — for (const FProviderInfo& Info : Providers)
200   Вызывает Configurations.Append(Info.Provider->GetConfigurations(bInAllowInput, bInAllowOutput))
202 Возвращает Configurations
```

<a id="sym-835111"></a>

## FAvaBroadcastDeviceProviderWrapper::GetDevices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 205 · function

```
TArray<FMediaIODevice> FAvaBroadcastDeviceProviderWrapper::GetDevices() const
```

AST · строки 205–218

```
207 Если (Providers.Num() == 1)
209   Возвращает Providers[0].Provider->GetDevices()
212 Объявляет — TArray<FMediaIODevice> Devices;
213 Перебор — for (const FProviderInfo& Info : Providers)
215   Вызывает Devices.Append(Info.Provider->GetDevices())
217 Возвращает Devices
```

<a id="sym-835112"></a>

## FAvaBroadcastDeviceProviderWrapper::GetModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 220 · function

```
TArray<FMediaIOMode> FAvaBroadcastDeviceProviderWrapper::GetModes(const FMediaIODevice & InDevice,bool bInOutput) const
```

AST · строки 220–235

```
224 Если (Providers.Num() == 1)
226   Возвращает Providers[0].Provider->GetModes(InDevice, bInOutput)
229 Объявляет — TArray<FMediaIOMode> Modes;
230 Перебор — for (const FProviderInfo& Info : Providers)
232   Вызывает Modes.Append(Info.Provider->GetModes(InDevice, bInOutput))
234 Возвращает Modes
```

<a id="sym-835113"></a>

## FAvaBroadcastDeviceProviderWrapper::GetInputConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 237 · function

```
TArray<FMediaIOInputConfiguration> FAvaBroadcastDeviceProviderWrapper::GetInputConfigurations() const
```

AST · строки 237–250

```
239 Если (Providers.Num() == 1)
241   Возвращает Providers[0].Provider->GetInputConfigurations()
244 Объявляет — TArray<FMediaIOInputConfiguration> InputConfigurations;
245 Перебор — for (const FProviderInfo& Info : Providers)
247   Вызывает InputConfigurations.Append(Info.Provider->GetInputConfigurations())
249 Возвращает InputConfigurations
```

<a id="sym-835114"></a>

## FAvaBroadcastDeviceProviderWrapper::GetOutputConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 252 · function

```
TArray<FMediaIOOutputConfiguration> FAvaBroadcastDeviceProviderWrapper::GetOutputConfigurations() const
```

AST · строки 252–265

```
254 Если (Providers.Num() == 1)
256   Возвращает Providers[0].Provider->GetOutputConfigurations()
259 Объявляет — TArray<FMediaIOOutputConfiguration> OutputConfigurations;
260 Перебор — for (const FProviderInfo& Info : Providers)
262   Вызывает OutputConfigurations.Append(Info.Provider->GetOutputConfigurations())
264 Возвращает OutputConfigurations
```

<a id="sym-835115"></a>

## FAvaBroadcastDeviceProviderWrapper::GetTimecodeConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 267 · function

```
TArray<FMediaIOVideoTimecodeConfiguration> FAvaBroadcastDeviceProviderWrapper::GetTimecodeConfigurations() const
```

AST · строки 267–280

```
269 Если (Providers.Num() == 1)
271   Возвращает Providers[0].Provider->GetTimecodeConfigurations()
274 Объявляет — TArray<FMediaIOVideoTimecodeConfiguration> TimecodeConfigurations;
275 Перебор — for (const FProviderInfo& Info : Providers)
277   Вызывает TimecodeConfigurations.Append(Info.Provider->GetTimecodeConfigurations())
279 Возвращает TimecodeConfigurations
```

<a id="sym-835116"></a>

## FAvaBroadcastDeviceProviderProxyManager::GetDeviceProviderWrapper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 287 · function

```
const FAvaBroadcastDeviceProviderWrapper * FAvaBroadcastDeviceProviderProxyManager::GetDeviceProviderWrapper(FName InDeviceProviderName) const
```

AST · строки 287–291

```
289 Объявляет — const TUniquePtr<FAvaBroadcastDeviceProviderWrapper>* DeviceProviderWrapper = DeviceProviderWrappers.Find(InDeviceProviderName);
290 Возвращает DeviceProviderWrapper ? DeviceProviderWrapper->Get() : nullptr
```

<a id="sym-835117"></a>

## FAvaBroadcastDeviceProviderProxyManager::GetDeviceProvidersForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 293 · function

```
TArray<const IMediaIOCoreDeviceProvider * > FAvaBroadcastDeviceProviderProxyManager::GetDeviceProvidersForServer(const FString & InServerName) const
```

AST · строки 293–304

```
295 Объявляет — TArray<const IMediaIOCoreDeviceProvider*> Providers;
296 Перебор — for (const TPair<FName, TUniquePtr<FAvaBroadcastDeviceProviderWrapper>>& WrapperEntry : DeviceProviderWrappers)
298   Если (const IMediaIOCoreDeviceProvider* const Provider = WrapperEntry.Value->GetProviderForServer(InServerName))
300     Вызывает Providers.Add(Provider)
303 Возвращает Providers
```

<a id="sym-835118"></a>

## FAvaBroadcastDeviceProviderProxyManager::FindServerNameForDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 306 · function

```
FString FAvaBroadcastDeviceProviderProxyManager::FindServerNameForDevice(const FName & InDeviceProviderName,const FName & InDeviceName) const
```

AST · строки 306–328

```
308 Объявляет — const FAvaBroadcastDeviceProviderWrapper* DeviceProviderWrapper = GetDeviceProviderWrapper(InDeviceProviderName);
310 Если (DeviceProviderWrapper)
313   Возвращает DeviceProviderWrapper->GetServerNameForDevice(InDeviceName)
315 Иначе
319   Объявляет — const IMediaIOCoreDeviceProvider* LocalProvider = GetLocalDeviceProvider(InDeviceProviderName);
320   Если (LocalProvider && IsDevicePresent(LocalProvider, InDeviceName))
322     Возвращает LocalServerName
327 Возвращает FString()
```

<a id="sym-835119"></a>

## FAvaBroadcastDeviceProviderProxyManager::IsLocalDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 330 · function

```
bool FAvaBroadcastDeviceProviderProxyManager::IsLocalDevice(const FName & InDeviceProviderName,const FName & InDeviceName) const
```

AST · строки 330–343

```
332 Объявляет — const FAvaBroadcastDeviceProviderWrapper* DeviceProviderWrapper = GetDeviceProviderWrapper(InDeviceProviderName);
334 Если (DeviceProviderWrapper && DeviceProviderWrapper->HasLocalProvider())
336   Возвращает FAvaBroadcastDeviceProviderProxyManager::IsDevicePresent(DeviceProviderWrapper->GetLocalProvider(), InDeviceName)
338 Иначе
338   Если (const IMediaIOCoreDeviceProvider* LocalProvider = GetLocalDeviceProvider(InDeviceProviderName))
340     Возвращает FAvaBroadcastDeviceProviderProxyManager::IsDevicePresent(LocalProvider, InDeviceName)
342 Возвращает false
```

<a id="sym-835120"></a>

## FAvaBroadcastDeviceProviderProxyManager::Install

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 345 · function

```
void FAvaBroadcastDeviceProviderProxyManager::Install(const FString & InServerName,const FAvaBroadcastDeviceProviderDataList & InDeviceProviderDataList)
```

AST · строки 345–393

```
347 Если (!IMediaIOCoreModule::IsAvailable())
349   Завершает вызов без значения
352 Вызывает DeviceProviderDataListByServer.Add(InServerName, MakeShared<FAvaBroadcastDeviceProviderDataList>(InDeviceProviderDataList))
354 Перебор — for (const FAvaBroadcastDeviceProviderData& ProviderData : InDeviceProviderDataList.DeviceProviders)
356   Объявляет — FAvaBroadcastDeviceProviderWrapper* Wrapper = nullptr;
357   Если (DeviceProviderWrappers.Contains(ProviderData.Name))
359     Записывает в Wrapper значение (*DeviceProviderWrappers.Find(ProviderData.Name)).Get()
361   Иначе
364     Объявляет — TUniquePtr<FAvaBroadcastDeviceProviderWrapper> DeviceProviderWrapper = MakeUnique<FAvaBroadcastDeviceProviderWrapper>(ProviderData.Name, this);
367     Объявляет — IMediaIOCoreDeviceProvider* LocalProvider = IMediaIOCoreModule::Get().GetDeviceProvider(ProviderData.Name);
368     Если (LocalProvider)
370       Вызывает DeviceProviderWrapper->AddProvider(LocalServerName, LocalProvider, true)
373     Вызывает IMediaIOCoreModule::Get().RegisterDeviceProvider(DeviceProviderWrapper.Get())
375     Записывает в Wrapper значение DeviceProviderWrapper.Get()
377     Вызывает DeviceProviderWrappers.Add(ProviderData.Name, MoveTemp(DeviceProviderWrapper))
380   Если (Wrapper)
383     Объявляет — TUniquePtr<FAvaBroadcastDeviceProviderProxy> DeviceProviderProxy = MakeUnique<FAvaBroadcastDeviceProviderProxy>(this, ProviderData);
384     Вызывает DeviceProviderProxy->ApplyServerName(InServerName)
385     Вызывает Wrapper->AddProvider(InServerName, MoveTemp(DeviceProviderProxy))
390 Вызывает ReorderWrappedLocalProviders()
392 Вызывает UAvaBroadcast::Get().QueueNotifyChange(EAvaBroadcastChange::OutputDevices)
```

<a id="sym-835121"></a>

## FAvaBroadcastDeviceProviderProxyManager::Uninstall

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 395 · function

```
void FAvaBroadcastDeviceProviderProxyManager::Uninstall(const FString & InServerName)
```

AST · строки 395–423

```
397 Если (!IMediaIOCoreModule::IsAvailable())
399   Завершает вызов без значения
402 Объявляет — TArray<FName> EntriesToRemove;
405 Перебор — for (TPair<FName, TUniquePtr<FAvaBroadcastDeviceProviderWrapper>>& Entry : DeviceProviderWrappers )
407   Вызывает Entry.Value->RemoveProvider(InServerName)
408   Если (Entry.Value->ShouldRemove())
410     Вызывает IMediaIOCoreModule::Get().UnregisterDeviceProvider(Entry.Value.Get())
411     Вызывает EntriesToRemove.Add(Entry.Key)
415 Перебор — for (const FName& Key : EntriesToRemove)
417   Вызывает DeviceProviderWrappers.Remove(Key)
420 Вызывает DeviceProviderDataListByServer.Remove(InServerName)
422 Вызывает UAvaBroadcast::Get().QueueNotifyChange(EAvaBroadcastChange::OutputDevices)
```

<a id="sym-835122"></a>

## FAvaBroadcastDeviceProviderProxyManager::ListAllProviders

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 425 · function

```
void FAvaBroadcastDeviceProviderProxyManager::ListAllProviders()
```

AST · строки 425–480

```
427 Если (!IMediaIOCoreModule::IsAvailable())
429   Вызывает UE_LOGF(LogAvaMedia, Error, "IMediaIOCoreModule is not available.")
430   Завершает вызов без значения
434 Объявляет — const TConstArrayView<IMediaIOCoreDeviceProvider*> DeviceProviders = IMediaIOCoreModule::Get().GetDeviceProviders();
435 Перебор — for (IMediaIOCoreDeviceProvider* DeviceProvider : DeviceProviders)
437   Вызывает UE_LOGF(LogAvaMedia, Log, "Found DeviceProvider: \"%ls\".", *DeviceProvider->GetFName().ToString())
439   Объявляет — const TArray<FMediaIOConfiguration> OutputConfigs = DeviceProvider->GetConfigurations(false, true);
441   Если (OutputConfigs.Num() > 0)
443     Объявляет — TSet<FString> OutputDeviceNames;
444     Перебор — for (const FMediaIOConfiguration& Config : OutputConfigs)
447       Вызывает OutputDeviceNames.Add(Config.MediaConnection.Device.DeviceName.ToString())
450     Перебор — for (const FString& OutputDeviceName : OutputDeviceNames)
452       Вызывает UE_LOGF(LogAvaMedia, Log, "Found Output Device: \"%ls\".", *OutputDeviceName)
455   Иначе
457     Вызывает UE_LOGF(LogAvaMedia, Log, "No Output Devices Available for \"%ls\".", *DeviceProvider->GetFName().ToString())
461 Ветка препроцессора — #if WITH_EDITORONLY_DATA
462   Перебор — for (const UClass* Class : TObjectRange<UClass>())
464     Если (Class->IsChildOf(UMediaOutput::StaticClass()))
467       Если (FName DeviceProviderName = UE::AvaBroadcastOutputUtils::GetDeviceProviderName(Class); !DeviceProviderName.IsNone())
469         Вызывает UE_LOGF(LogAvaMedia, Log, "Found DeviceProviderName: \"%ls\" for class \"%ls\".", *DeviceProviderName.ToString(), *Class->GetName())
471         Если (IMediaIOCoreModule::Get().GetDeviceProvider(DeviceProviderName) == nullptr)
474           Вызывает UE_LOGF(LogAvaMedia, Log, "DeviceProvider \"%ls\" not found in IMediaIOCoreModule.", *DeviceProviderName.ToString())
```

<a id="sym-835123"></a>

## FAvaBroadcastDeviceProviderProxyManager::TestInstall

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 482 · function

```
void FAvaBroadcastDeviceProviderProxyManager::TestInstall()
```

AST · строки 482–489

```
484 Объявляет — FAvaBroadcastDeviceProviderDataList OutProviders;
485 Если (OutProviders.LoadFromJson())
487   Вызывает Install(TEXT("RemoteTest"), OutProviders)
```

<a id="sym-835124"></a>

## FAvaBroadcastDeviceProviderProxyManager::TestUninstall

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 491 · function

```
void FAvaBroadcastDeviceProviderProxyManager::TestUninstall()
```

AST · строки 491–494

```
493 Вызывает Uninstall(TEXT("RemoteTest"))
```

<a id="sym-835125"></a>

## FAvaBroadcastDeviceProviderProxyManager::IsDevicePresent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 496 · function

```
bool FAvaBroadcastDeviceProviderProxyManager::IsDevicePresent(const IMediaIOCoreDeviceProvider * InProvider,const FName & InDeviceName)
```

AST · строки 496–507

```
498 Объявляет — TArray<FMediaIODevice> Devices = InProvider->GetDevices();
499 Перебор — for (const FMediaIODevice& Device : Devices)
501   Если (Device.DeviceName == InDeviceName)
503     Возвращает true
506 Возвращает false
```

<a id="sym-835126"></a>

## FAvaBroadcastDeviceProviderProxyManager::ReorderWrappedLocalProviders

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 509 · function

```
void FAvaBroadcastDeviceProviderProxyManager::ReorderWrappedLocalProviders()
```

AST · строки 509–535

```
511 Если (IMediaIOCoreModule::IsAvailable())
513   Объявляет — IMediaIOCoreModule& MediaIOCoreModule = IMediaIOCoreModule::Get();
516   Перебор — for (TPair<FName, TUniquePtr<FAvaBroadcastDeviceProviderWrapper>>& WrapperEntry : DeviceProviderWrappers)
518     Если (WrapperEntry.Value->HasLocalProvider())
520       Вызывает MediaIOCoreModule.UnregisterDeviceProvider(WrapperEntry.Value->GetLocalProvider())
527   Перебор — for (TPair<FName, TUniquePtr<FAvaBroadcastDeviceProviderWrapper>>& WrapperEntry : DeviceProviderWrappers)
529     Если (WrapperEntry.Value->HasLocalProvider())
531       Вызывает MediaIOCoreModule.RegisterDeviceProvider(WrapperEntry.Value->GetLocalProvider())
```

<a id="sym-835127"></a>

## FAvaBroadcastDeviceProviderProxyManager::GetLocalDeviceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 537 · function

```
const IMediaIOCoreDeviceProvider * FAvaBroadcastDeviceProviderProxyManager::GetLocalDeviceProvider(const FName & InDeviceProviderName)
```

AST · строки 537–544

```
539 Если (IMediaIOCoreModule::IsAvailable())
541   Возвращает IMediaIOCoreModule::Get().GetDeviceProvider(InDeviceProviderName)
543 Возвращает nullptr
```

<a id="sym-835128"></a>

## FAvaBroadcastDeviceProviderProxyManager::GetServerNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 546 · function

```
TSet<FString> FAvaBroadcastDeviceProviderProxyManager::GetServerNames() const
```

AST · строки 546–551

```
548 Объявляет — TSet<FString> ServerNames;
549 Вызывает DeviceProviderDataListByServer.GetKeys(ServerNames)
550 Возвращает (ServerNames)
```

<a id="sym-835129"></a>

## FAvaBroadcastDeviceProviderProxyManager::GetDeviceProviderDataListForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.cpp, строка 553 · function

```
const TSharedPtr<const FAvaBroadcastDeviceProviderDataList> FAvaBroadcastDeviceProviderProxyManager::GetDeviceProviderDataListForServer(const FString & InServerName) const
```

AST · строки 553–557

```
555 Объявляет — const TSharedPtr<FAvaBroadcastDeviceProviderDataList>* FoundDeviceProviderDataList = DeviceProviderDataListByServer.Find(InServerName);
556 Возвращает FoundDeviceProviderDataList ? *FoundDeviceProviderDataList : nullptr
```

<a id="sym-835130"></a>

## FAvaBroadcastDeviceProviderProxy::FAvaBroadcastDeviceProviderProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 17 · prototype

```
FAvaBroadcastDeviceProviderProxy::FAvaBroadcastDeviceProviderProxy(FAvaBroadcastDeviceProviderProxyManager * InManager,const FAvaBroadcastDeviceProviderData & InData)
```

[Разбор связанной реализации](symbols-0836.md#sym-835096)

<a id="sym-835131"></a>

## FAvaBroadcastDeviceProviderProxy::~FAvaBroadcastDeviceProviderProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 18 · prototype

```
FAvaBroadcastDeviceProviderProxy::~FAvaBroadcastDeviceProviderProxy()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-835132"></a>

## FAvaBroadcastDeviceProviderProxy::ApplyServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 21 · function

```
void FAvaBroadcastDeviceProviderProxy::ApplyServerName(const FString & InServerName)
```

Передаёт управление Data.ApplyServerName с аргументами InServerName. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает Data.ApplyServerName(InServerName)
```

<a id="sym-835133"></a>

## FAvaBroadcastDeviceProviderProxy::GetFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 24 · function

```
FName FAvaBroadcastDeviceProviderProxy::GetFName()
```

AST · строки 24–24

```
24 Возвращает Data.Name
```

<a id="sym-835134"></a>

## FAvaBroadcastDeviceProviderProxy::GetConnections

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 26 · function

```
TArray<FMediaIOConnection> FAvaBroadcastDeviceProviderProxy::GetConnections() const
```

AST · строки 26–26

```
26 Возвращает Data.Connections
```

<a id="sym-835135"></a>

## FAvaBroadcastDeviceProviderProxy::GetConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 27 · function

```
TArray<FMediaIOConfiguration> FAvaBroadcastDeviceProviderProxy::GetConfigurations() const
```

AST · строки 27–27

```
27 Возвращает Data.Configurations
```

<a id="sym-835136"></a>

## FAvaBroadcastDeviceProviderProxy::GetConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 28 · prototype

```
TArray<FMediaIOConfiguration> FAvaBroadcastDeviceProviderProxy::GetConfigurations(bool bAllowInput,bool bAllowOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835097)

<a id="sym-835137"></a>

## FAvaBroadcastDeviceProviderProxy::GetDevices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 29 · function

```
TArray<FMediaIODevice> FAvaBroadcastDeviceProviderProxy::GetDevices() const
```

AST · строки 29–29

```
29 Возвращает Data.Devices
```

<a id="sym-835138"></a>

## FAvaBroadcastDeviceProviderProxy::GetModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 30 · prototype

```
TArray<FMediaIOMode> FAvaBroadcastDeviceProviderProxy::GetModes(const FMediaIODevice & InDevice,bool bInOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835098)

<a id="sym-835139"></a>

## FAvaBroadcastDeviceProviderProxy::GetInputConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 31 · function

```
TArray<FMediaIOInputConfiguration> FAvaBroadcastDeviceProviderProxy::GetInputConfigurations() const
```

AST · строки 31–31

```
31 Возвращает Data.InputConfigurations
```

<a id="sym-835140"></a>

## FAvaBroadcastDeviceProviderProxy::GetOutputConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 32 · function

```
TArray<FMediaIOOutputConfiguration> FAvaBroadcastDeviceProviderProxy::GetOutputConfigurations() const
```

AST · строки 32–32

```
32 Возвращает Data.OutputConfigurations
```

<a id="sym-835141"></a>

## FAvaBroadcastDeviceProviderProxy::GetTimecodeConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 33 · function

```
TArray<FMediaIOVideoTimecodeConfiguration> FAvaBroadcastDeviceProviderProxy::GetTimecodeConfigurations() const
```

AST · строки 33–33

```
33 Возвращает Data.TimecodeConfigurations
```

<a id="sym-835142"></a>

## FAvaBroadcastDeviceProviderProxy::GetDefaultConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 35 · function

```
FMediaIOConfiguration FAvaBroadcastDeviceProviderProxy::GetDefaultConfiguration() const
```

AST · строки 35–35

```
35 Возвращает Data.DefaultConfiguration
```

<a id="sym-835143"></a>

## FAvaBroadcastDeviceProviderProxy::GetDefaultMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 36 · function

```
FMediaIOMode FAvaBroadcastDeviceProviderProxy::GetDefaultMode() const
```

AST · строки 36–36

```
36 Возвращает Data.DefaultMode
```

<a id="sym-835144"></a>

## FAvaBroadcastDeviceProviderProxy::GetDefaultInputConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 37 · function

```
FMediaIOInputConfiguration FAvaBroadcastDeviceProviderProxy::GetDefaultInputConfiguration() const
```

AST · строки 37–37

```
37 Возвращает Data.DefaultInputConfiguration
```

<a id="sym-835145"></a>

## FAvaBroadcastDeviceProviderProxy::GetDefaultOutputConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 38 · function

```
FMediaIOOutputConfiguration FAvaBroadcastDeviceProviderProxy::GetDefaultOutputConfiguration() const
```

AST · строки 38–38

```
38 Возвращает Data.DefaultOutputConfiguration
```

<a id="sym-835146"></a>

## FAvaBroadcastDeviceProviderProxy::GetDefaultTimecodeConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 39 · function

```
FMediaIOVideoTimecodeConfiguration FAvaBroadcastDeviceProviderProxy::GetDefaultTimecodeConfiguration() const
```

AST · строки 39–39

```
39 Возвращает Data.DefaultTimecodeConfiguration
```

<a id="sym-835147"></a>

## FAvaBroadcastDeviceProviderProxy::ShowInputTransportInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 42 · function

```
bool FAvaBroadcastDeviceProviderProxy::ShowInputTransportInSelector() const
```

AST · строки 42–42

```
42 Возвращает Data.bShowInputTransportInSelector
```

<a id="sym-835148"></a>

## FAvaBroadcastDeviceProviderProxy::ShowOutputTransportInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 43 · function

```
bool FAvaBroadcastDeviceProviderProxy::ShowOutputTransportInSelector() const
```

AST · строки 43–43

```
43 Возвращает Data.bShowOutputTransportInSelector
```

<a id="sym-835149"></a>

## FAvaBroadcastDeviceProviderProxy::ShowInputKeyInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 44 · function

```
bool FAvaBroadcastDeviceProviderProxy::ShowInputKeyInSelector() const
```

AST · строки 44–44

```
44 Возвращает Data.bShowInputKeyInSelector
```

<a id="sym-835150"></a>

## FAvaBroadcastDeviceProviderProxy::ShowOutputKeyInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 45 · function

```
bool FAvaBroadcastDeviceProviderProxy::ShowOutputKeyInSelector() const
```

AST · строки 45–45

```
45 Возвращает Data.bShowOutputKeyInSelector
```

<a id="sym-835151"></a>

## FAvaBroadcastDeviceProviderProxy::ShowReferenceInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 46 · function

```
bool FAvaBroadcastDeviceProviderProxy::ShowReferenceInSelector() const
```

AST · строки 46–46

```
46 Возвращает Data.bShowReferenceInSelector
```

<a id="sym-835152"></a>

## FAvaBroadcastDeviceProviderWrapper::FAvaBroadcastDeviceProviderWrapper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 65 · prototype

```
FAvaBroadcastDeviceProviderWrapper::FAvaBroadcastDeviceProviderWrapper(FName InName,FAvaBroadcastDeviceProviderProxyManager * InManager)
```

[Разбор связанной реализации](symbols-0836.md#sym-835099)

Комментарий исходника

```
@param InName Device Provider Name (ex: Blackmagic, AJA, etc).
@param InManager Parent Manager.
```

<a id="sym-835153"></a>

## FAvaBroadcastDeviceProviderWrapper::~FAvaBroadcastDeviceProviderWrapper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 66 · prototype

```
FAvaBroadcastDeviceProviderWrapper::~FAvaBroadcastDeviceProviderWrapper()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-835154"></a>

## FAvaBroadcastDeviceProviderWrapper::AddProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 69 · prototype

```
void FAvaBroadcastDeviceProviderWrapper::AddProvider(const FString & InServerName,IMediaIOCoreDeviceProvider * InProvider,bool bInIsLocal)
```

[Разбор связанной реализации](symbols-0836.md#sym-835100)

Комментарий исходника

```
Add a provider for the given server name.
```

<a id="sym-835155"></a>

## FAvaBroadcastDeviceProviderWrapper::AddProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 70 · prototype

```
void FAvaBroadcastDeviceProviderWrapper::AddProvider(const FString & InServerName,TUniquePtr<FAvaBroadcastDeviceProviderProxy> && InProvider)
```

[Разбор связанной реализации](symbols-0836.md#sym-835101)

<a id="sym-835156"></a>

## FAvaBroadcastDeviceProviderWrapper::RemoveProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 73 · prototype

```
void FAvaBroadcastDeviceProviderWrapper::RemoveProvider(IMediaIOCoreDeviceProvider * InProvider)
```

[Разбор связанной реализации](symbols-0836.md#sym-835102)

Комментарий исходника

```
Removes the provider from the list.
```

<a id="sym-835157"></a>

## FAvaBroadcastDeviceProviderWrapper::RemoveProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 74 · prototype

```
void FAvaBroadcastDeviceProviderWrapper::RemoveProvider(const FString & InServerName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835103)

<a id="sym-835158"></a>

## FAvaBroadcastDeviceProviderWrapper::HasLocalProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 76 · function

```
bool FAvaBroadcastDeviceProviderWrapper::HasLocalProvider() const
```

Результат определяет оператор != для левого операнда LocalProvider и правого операнда nullptr.

AST · строки 76–76

```
76 Возвращает LocalProvider != nullptr
```

<a id="sym-835159"></a>

## FAvaBroadcastDeviceProviderWrapper::GetLocalProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 78 · function

```
IMediaIOCoreDeviceProvider * FAvaBroadcastDeviceProviderWrapper::GetLocalProvider() const
```

AST · строки 78–78

```
78 Возвращает LocalProvider
```

<a id="sym-835160"></a>

## FAvaBroadcastDeviceProviderWrapper::GetProviderForDeviceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 79 · prototype

```
const IMediaIOCoreDeviceProvider * FAvaBroadcastDeviceProviderWrapper::GetProviderForDeviceName(const FName & InDeviceName) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835104)

<a id="sym-835161"></a>

## FAvaBroadcastDeviceProviderWrapper::GetProviderForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 80 · prototype

```
const IMediaIOCoreDeviceProvider * FAvaBroadcastDeviceProviderWrapper::GetProviderForServer(const FString & InServerName) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835105)

<a id="sym-835162"></a>

## FAvaBroadcastDeviceProviderWrapper::GetServerNameForDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 85 · prototype

```
FString FAvaBroadcastDeviceProviderWrapper::GetServerNameForDevice(const FName & InDeviceName) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835106)

Комментарий исходника

```
Search in the list of all wrapped proxies to find the device and returns the corresponding
server name. If the provider is local, the server name is FAvaBroadcastDeviceProviderProxyManager::LocalServerName.
```

<a id="sym-835163"></a>

## FAvaBroadcastDeviceProviderWrapper::ShouldRemove

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 88 · prototype

```
bool FAvaBroadcastDeviceProviderWrapper::ShouldRemove() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835107)

Комментарий исходника

```
Check if the wrapper is still wrapping something.
```

<a id="sym-835164"></a>

## FAvaBroadcastDeviceProviderWrapper::GetFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 91 · function

```
FName FAvaBroadcastDeviceProviderWrapper::GetFName()
```

AST · строки 91–91

```
91 Возвращает Name
```

<a id="sym-835165"></a>

## FAvaBroadcastDeviceProviderWrapper::GetConnections

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 93 · prototype

```
TArray<FMediaIOConnection> FAvaBroadcastDeviceProviderWrapper::GetConnections() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835108)

<a id="sym-835166"></a>

## FAvaBroadcastDeviceProviderWrapper::GetConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 94 · prototype

```
TArray<FMediaIOConfiguration> FAvaBroadcastDeviceProviderWrapper::GetConfigurations() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835109)

<a id="sym-835167"></a>

## FAvaBroadcastDeviceProviderWrapper::GetConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 95 · prototype

```
TArray<FMediaIOConfiguration> FAvaBroadcastDeviceProviderWrapper::GetConfigurations(bool bInAllowInput,bool bInAllowOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835110)

<a id="sym-835168"></a>

## FAvaBroadcastDeviceProviderWrapper::GetDevices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 96 · prototype

```
TArray<FMediaIODevice> FAvaBroadcastDeviceProviderWrapper::GetDevices() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835111)

<a id="sym-835169"></a>

## FAvaBroadcastDeviceProviderWrapper::GetModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 97 · prototype

```
TArray<FMediaIOMode> FAvaBroadcastDeviceProviderWrapper::GetModes(const FMediaIODevice & InDevice,bool bInOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835112)

<a id="sym-835170"></a>

## FAvaBroadcastDeviceProviderWrapper::GetInputConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 98 · prototype

```
TArray<FMediaIOInputConfiguration> FAvaBroadcastDeviceProviderWrapper::GetInputConfigurations() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835113)

<a id="sym-835171"></a>

## FAvaBroadcastDeviceProviderWrapper::GetOutputConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 99 · prototype

```
TArray<FMediaIOOutputConfiguration> FAvaBroadcastDeviceProviderWrapper::GetOutputConfigurations() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835114)

<a id="sym-835172"></a>

## FAvaBroadcastDeviceProviderWrapper::GetTimecodeConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 100 · prototype

```
TArray<FMediaIOVideoTimecodeConfiguration> FAvaBroadcastDeviceProviderWrapper::GetTimecodeConfigurations() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835115)

<a id="sym-835173"></a>

## FAvaBroadcastDeviceProviderWrapper::GetDefaultConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 103 · function

```
FMediaIOConfiguration FAvaBroadcastDeviceProviderWrapper::GetDefaultConfiguration() const
```

AST · строки 103–103

```
103 Возвращает GetDefault()->GetDefaultConfiguration()
```

<a id="sym-835174"></a>

## FAvaBroadcastDeviceProviderWrapper::GetDefaultMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 104 · function

```
FMediaIOMode FAvaBroadcastDeviceProviderWrapper::GetDefaultMode() const
```

AST · строки 104–104

```
104 Возвращает GetDefault()->GetDefaultMode()
```

<a id="sym-835175"></a>

## FAvaBroadcastDeviceProviderWrapper::GetDefaultInputConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 105 · function

```
FMediaIOInputConfiguration FAvaBroadcastDeviceProviderWrapper::GetDefaultInputConfiguration() const
```

AST · строки 105–105

```
105 Возвращает GetDefault()->GetDefaultInputConfiguration()
```

<a id="sym-835176"></a>

## FAvaBroadcastDeviceProviderWrapper::GetDefaultOutputConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 106 · function

```
FMediaIOOutputConfiguration FAvaBroadcastDeviceProviderWrapper::GetDefaultOutputConfiguration() const
```

AST · строки 106–106

```
106 Возвращает GetDefault()->GetDefaultOutputConfiguration()
```

<a id="sym-835177"></a>

## FAvaBroadcastDeviceProviderWrapper::GetDefaultTimecodeConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 107 · function

```
FMediaIOVideoTimecodeConfiguration FAvaBroadcastDeviceProviderWrapper::GetDefaultTimecodeConfiguration() const
```

AST · строки 107–107

```
107 Возвращает GetDefault()->GetDefaultTimecodeConfiguration()
```

<a id="sym-835178"></a>

## FAvaBroadcastDeviceProviderWrapper::ShowInputTransportInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 110 · function

```
bool FAvaBroadcastDeviceProviderWrapper::ShowInputTransportInSelector() const
```

AST · строки 110–110

```
110 Возвращает GetDefault()->ShowInputTransportInSelector()
```

<a id="sym-835179"></a>

## FAvaBroadcastDeviceProviderWrapper::ShowOutputTransportInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 111 · function

```
bool FAvaBroadcastDeviceProviderWrapper::ShowOutputTransportInSelector() const
```

AST · строки 111–111

```
111 Возвращает GetDefault()->ShowOutputTransportInSelector()
```

<a id="sym-835180"></a>

## FAvaBroadcastDeviceProviderWrapper::ShowInputKeyInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 112 · function

```
bool FAvaBroadcastDeviceProviderWrapper::ShowInputKeyInSelector() const
```

AST · строки 112–112

```
112 Возвращает GetDefault()->ShowInputKeyInSelector()
```

<a id="sym-835181"></a>

## FAvaBroadcastDeviceProviderWrapper::ShowOutputKeyInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 113 · function

```
bool FAvaBroadcastDeviceProviderWrapper::ShowOutputKeyInSelector() const
```

AST · строки 113–113

```
113 Возвращает GetDefault()->ShowOutputKeyInSelector()
```

<a id="sym-835182"></a>

## FAvaBroadcastDeviceProviderWrapper::ShowReferenceInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 114 · function

```
bool FAvaBroadcastDeviceProviderWrapper::ShowReferenceInSelector() const
```

AST · строки 114–114

```
114 Возвращает GetDefault()->ShowReferenceInSelector()
```

<a id="sym-835183"></a>

## FAvaBroadcastDeviceProviderWrapper::GetDefault

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 119 · function

```
const IMediaIOCoreDeviceProvider * FAvaBroadcastDeviceProviderWrapper::GetDefault() const
```

AST · строки 119–122

```
121 Возвращает !Providers.IsEmpty() ? Providers[0].Provider : &DummyProxy
```

<a id="sym-835184"></a>

## FAvaBroadcastDeviceProviderWrapper::OnRemoveProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 124 · function

```
void FAvaBroadcastDeviceProviderWrapper::OnRemoveProvider(IMediaIOCoreDeviceProvider * InProviderToRemove)
```

AST · строки 124–130

```
126 Если (InProviderToRemove == LocalProvider)
128   Записывает в LocalProvider значение nullptr
```

<a id="sym-835185"></a>

## FAvaBroadcastDeviceProviderProxyManager::~FAvaBroadcastDeviceProviderProxyManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 154 · function

```
FAvaBroadcastDeviceProviderProxyManager::~FAvaBroadcastDeviceProviderProxyManager()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-835186"></a>

## FAvaBroadcastDeviceProviderProxyManager::GetDeviceProviderWrapper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 157 · prototype

```
const FAvaBroadcastDeviceProviderWrapper * FAvaBroadcastDeviceProviderProxyManager::GetDeviceProviderWrapper(FName InDeviceProviderName) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835116)

Комментарий исходника

```
~ Begin IAvaBroadcastDeviceProviderProxyManager
```

<a id="sym-835187"></a>

## FAvaBroadcastDeviceProviderProxyManager::GetDeviceProvidersForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 158 · prototype

```
TArray<const IMediaIOCoreDeviceProvider * > FAvaBroadcastDeviceProviderProxyManager::GetDeviceProvidersForServer(const FString & InServerName) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835117)

<a id="sym-835188"></a>

## FAvaBroadcastDeviceProviderProxyManager::FindServerNameForDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 159 · prototype

```
FString FAvaBroadcastDeviceProviderProxyManager::FindServerNameForDevice(const FName & InDeviceProviderName,const FName & InDeviceName) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835118)

<a id="sym-835189"></a>

## FAvaBroadcastDeviceProviderProxyManager::IsLocalDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 160 · prototype

```
bool FAvaBroadcastDeviceProviderProxyManager::IsLocalDevice(const FName & InDeviceProviderName,const FName & InDeviceName) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835119)

<a id="sym-835190"></a>

## FAvaBroadcastDeviceProviderProxyManager::Install

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 162 · prototype

```
void FAvaBroadcastDeviceProviderProxyManager::Install(const FString & InServerName,const FAvaBroadcastDeviceProviderDataList & InDeviceProviderDataList)
```

[Разбор связанной реализации](symbols-0836.md#sym-835120)

<a id="sym-835191"></a>

## FAvaBroadcastDeviceProviderProxyManager::Uninstall

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 163 · prototype

```
void FAvaBroadcastDeviceProviderProxyManager::Uninstall(const FString & InServerName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835121)

<a id="sym-835192"></a>

## FAvaBroadcastDeviceProviderProxyManager::GetServerNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 165 · prototype

```
TSet<FString> FAvaBroadcastDeviceProviderProxyManager::GetServerNames() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835128)

<a id="sym-835193"></a>

## FAvaBroadcastDeviceProviderProxyManager::GetDeviceProviderDataListForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 166 · prototype

```
const TSharedPtr<const FAvaBroadcastDeviceProviderDataList> FAvaBroadcastDeviceProviderProxyManager::GetDeviceProviderDataListForServer(const FString & InServerName) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835129)

<a id="sym-835194"></a>

## FAvaBroadcastDeviceProviderProxyManager::GetLocalServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 167 · function

```
FString FAvaBroadcastDeviceProviderProxyManager::GetLocalServerName() const
```

AST · строки 167–167

```
167 Возвращает LocalServerName
```

<a id="sym-835195"></a>

## FAvaBroadcastDeviceProviderProxyManager::ListAllProviders

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 171 · prototype

```
void FAvaBroadcastDeviceProviderProxyManager::ListAllProviders()
```

[Разбор связанной реализации](symbols-0836.md#sym-835122)

Комментарий исходника

```
Lists all the devices from all device providers from all the media output classes.
```

<a id="sym-835196"></a>

## FAvaBroadcastDeviceProviderProxyManager::TestInstall

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 173 · prototype

```
void FAvaBroadcastDeviceProviderProxyManager::TestInstall()
```

[Разбор связанной реализации](symbols-0836.md#sym-835123)

<a id="sym-835197"></a>

## FAvaBroadcastDeviceProviderProxyManager::TestUninstall

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 174 · prototype

```
void FAvaBroadcastDeviceProviderProxyManager::TestUninstall()
```

[Разбор связанной реализации](symbols-0836.md#sym-835124)

<a id="sym-835198"></a>

## FAvaBroadcastDeviceProviderProxyManager::IsDevicePresent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 177 · prototype

```
bool FAvaBroadcastDeviceProviderProxyManager::IsDevicePresent(const IMediaIOCoreDeviceProvider * InProvider,const FName & InDeviceName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835125)

Комментарий исходника

```
Returns true if the given device name can be found in the device provider.
```

<a id="sym-835199"></a>

## FAvaBroadcastDeviceProviderProxyManager::ReorderWrappedLocalProviders

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 183 · prototype

```
void FAvaBroadcastDeviceProviderProxyManager::ReorderWrappedLocalProviders()
```

[Разбор связанной реализации](symbols-0836.md#sym-835126)

Комментарий исходника

```
Ensure all the wrapped local providers are at the end of IMediaIOCoreModule's array.
```

<a id="sym-835200"></a>

## FAvaBroadcastDeviceProviderProxyManager::GetLocalDeviceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderProxy.h, строка 186 · prototype

```
const IMediaIOCoreDeviceProvider * FAvaBroadcastDeviceProviderProxyManager::GetLocalDeviceProvider(const FName & InDeviceProviderName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835127)

Комментарий исходника

```
Returns the given local provider.
```

<a id="sym-835201"></a>

## UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::InitializeData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 17 · prototype

```
void UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::InitializeData(FAvaBroadcastDeviceProviderRegistryData & OutData)
```

[Разбор связанной реализации](symbols-0836.md#sym-835209)

<a id="sym-835202"></a>

## UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::SaveData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 18 · prototype

```
bool UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::SaveData(const FAvaBroadcastDeviceProviderRegistryData & OutData)
```

[Разбор связанной реализации](symbols-0836.md#sym-835214)

<a id="sym-835203"></a>

## UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::LoadData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 19 · prototype

```
bool UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::LoadData(FAvaBroadcastDeviceProviderRegistryData & OutData)
```

[Разбор связанной реализации](symbols-0836.md#sym-835212)

<a id="sym-835204"></a>

## FAvaBroadcastDeviceProviderRegistry::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 22 · function

```
const FAvaBroadcastDeviceProviderRegistry & FAvaBroadcastDeviceProviderRegistry::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static FAvaBroadcastDeviceProviderRegistry Instance;
25 Возвращает Instance
```

<a id="sym-835205"></a>

## FAvaBroadcastDeviceProviderRegistry::FAvaBroadcastDeviceProviderRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 28 · function

```
FAvaBroadcastDeviceProviderRegistry::FAvaBroadcastDeviceProviderRegistry()
```

AST · строки 28–37

```
30 Объявляет — using namespace UE::AvaMedia::BroadcastDeviceProviderRegistry::Private;
31 Ветка препроцессора — #if WITH_EDITORONLY_DATA
32   Вызывает InitializeData(Data)
33   Вызывает SaveData(Data)
34   Ветка препроцессора — #else
35     Вызывает LoadData(Data)
```

<a id="sym-835206"></a>

## FAvaBroadcastDeviceProviderRegistry::HasDeviceProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 39 · function

```
bool FAvaBroadcastDeviceProviderRegistry::HasDeviceProviderName(const UClass * InMediaOutputClass) const
```

AST · строки 39–46

```
41 Если (InMediaOutputClass)
43   Возвращает Data.DeviceProviderNames.Contains(InMediaOutputClass->GetFName())
45 Возвращает false
```

<a id="sym-835207"></a>

## FAvaBroadcastDeviceProviderRegistry::GetDeviceProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 48 · function

```
FName FAvaBroadcastDeviceProviderRegistry::GetDeviceProviderName(const UClass * InMediaOutputClass) const
```

AST · строки 48–58

```
50 Если (InMediaOutputClass)
52   Если (const FName* FoundName = Data.DeviceProviderNames.Find(InMediaOutputClass->GetFName()))
54     Возвращает *FoundName
57 Возвращает FName()
```

<a id="sym-835208"></a>

## FAvaBroadcastDeviceProviderRegistry::GetOutputClassDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 60 · function

```
const FText & FAvaBroadcastDeviceProviderRegistry::GetOutputClassDisplayText(const UClass * InMediaOutputClass) const
```

Границы Ctags · строки 60–70

```
62 Если (InMediaOutputClass)
64   Если (const FText* FoundText = Data.OutputClassDisplayNames.Find(InMediaOutputClass->GetFName()))
66     Возвращает *FoundText
69 Возвращает FText::GetEmpty()
```

<a id="sym-835209"></a>

## UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::InitializeData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 75 · function

```
void UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::InitializeData(FAvaBroadcastDeviceProviderRegistryData & OutData)
```

AST · строки 75–96

```
77 Вызывает OutData.DeviceProviderNames.Reset()
78 Вызывает OutData.OutputClassDisplayNames.Reset()
80 Ветка препроцессора — #if WITH_EDITORONLY_DATA
81   Перебор — for (const UClass* const Class : TObjectRange<UClass>())
83     Объявляет — const bool bIsMediaOutputClass = Class->IsChildOf(UMediaOutput::StaticClass()) && Class != UMediaOutput::StaticClass();
84     Если (bIsMediaOutputClass)
86       Вызывает OutData.OutputClassDisplayNames.Add(Class->GetFName(), Class->GetDisplayNameText())
88       Объявляет — const FName DeviceProviderName = UE::AvaBroadcastOutputUtils::GetDeviceProviderName(Class);
89       Если (!DeviceProviderName.IsNone())
91         Вызывает OutData.DeviceProviderNames.Add(Class->GetFName(), DeviceProviderName)
```

<a id="sym-835210"></a>

## UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::GetRegistryFilepath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 98 · function

```
FString UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::GetRegistryFilepath()
```

AST · строки 98–102

```
100 Объявляет — const FString RegistryName = TEXT("BroadcastDeviceProviderRegistry.json");
101 Возвращает FPaths::ProjectConfigDir() / RegistryName
```

<a id="sym-835211"></a>

## UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::LoadData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 104 · function

```
bool UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::LoadData(FAvaBroadcastDeviceProviderRegistryData & OutData,FArchive & InArchive)
```

AST · строки 104–108

```
106 Объявляет — FJsonStructDeserializerBackend Backend(InArchive);
107 Возвращает FStructDeserializer::Deserialize(&OutData, *FAvaBroadcastDeviceProviderRegistryData::StaticStruct(), Backend)
```

<a id="sym-835212"></a>

## UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::LoadData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 110 · function

```
bool UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::LoadData(FAvaBroadcastDeviceProviderRegistryData & OutData)
```

AST · строки 110–120

```
112 Объявляет — bool bLoaded = false;
113 Объявляет — const TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*GetRegistryFilepath()));
114 Если (FileReader)
116   Записывает в bLoaded значение LoadData(OutData, *FileReader)
117   Вызывает FileReader->Close()
119 Возвращает bLoaded
```

<a id="sym-835213"></a>

## UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::SaveData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 122 · function

```
void UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::SaveData(const FAvaBroadcastDeviceProviderRegistryData & OutData,FArchive & InArchive)
```

AST · строки 122–126

```
124 Объявляет — FJsonStructSerializerBackend Backend(InArchive, EStructSerializerBackendFlags::Default);
125 Вызывает FStructSerializer::Serialize(&OutData, *FAvaBroadcastDeviceProviderRegistryData::StaticStruct(), Backend)
```

<a id="sym-835214"></a>

## UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::SaveData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.cpp, строка 128 · function

```
bool UE::AvaMedia::BroadcastDeviceProviderRegistry::Private::SaveData(const FAvaBroadcastDeviceProviderRegistryData & OutData)
```

AST · строки 128–138

```
130 Объявляет — const TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*GetRegistryFilepath()));
131 Если (FileWriter)
133   Вызывает SaveData(OutData, *FileWriter)
134   Вызывает FileWriter->Close()
135   Возвращает true
137 Возвращает false
```

<a id="sym-835215"></a>

## FAvaBroadcastDeviceProviderRegistry::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.h, строка 28 · prototype

```
const FAvaBroadcastDeviceProviderRegistry & FAvaBroadcastDeviceProviderRegistry::Get()
```

[Разбор связанной реализации](symbols-0836.md#sym-835204)

<a id="sym-835216"></a>

## FAvaBroadcastDeviceProviderRegistry::HasDeviceProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.h, строка 30 · prototype

```
bool FAvaBroadcastDeviceProviderRegistry::HasDeviceProviderName(const UClass * InMediaOutputClass) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835206)

<a id="sym-835217"></a>

## FAvaBroadcastDeviceProviderRegistry::GetDeviceProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.h, строка 31 · prototype

```
FName FAvaBroadcastDeviceProviderRegistry::GetDeviceProviderName(const UClass * InMediaOutputClass) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835207)

<a id="sym-835218"></a>

## FAvaBroadcastDeviceProviderRegistry::GetOutputClassDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.h, строка 32 · prototype

```
const FText & FAvaBroadcastDeviceProviderRegistry::GetOutputClassDisplayText(const UClass * InMediaOutputClass) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835208)

<a id="sym-835219"></a>

## FAvaBroadcastDeviceProviderRegistry::FAvaBroadcastDeviceProviderRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.h, строка 35 · prototype

```
FAvaBroadcastDeviceProviderRegistry::FAvaBroadcastDeviceProviderRegistry()
```

[Разбор связанной реализации](symbols-0836.md#sym-835205)

<a id="sym-835220"></a>

## FAvaBroadcastDeviceProviderRegistry::~FAvaBroadcastDeviceProviderRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDeviceProviderRegistry.h, строка 36 · prototype

```
FAvaBroadcastDeviceProviderRegistry::~FAvaBroadcastDeviceProviderRegistry()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-835221"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaDisplayDeviceManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-835222"></a>

## AvaDXGIHelper::GuessOutputPixelFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.cpp, строка 23 · function

```
DXGI_FORMAT AvaDXGIHelper::GuessOutputPixelFormat(IDXGIOutput * InOutput)
```

AST · строки 23–46

```
25 Объявляет — DXGI_FORMAT OutputPixelFormat = DXGI_FORMAT_R8G8B8A8_UNORM;
27 Объявляет — TRefCountPtr<IDXGIOutput6> Output6;
28 Если (SUCCEEDED( InOutput->QueryInterface(__uuidof(IDXGIOutput6), (void**)Output6.GetInitReference())))
31   Объявляет — DXGI_OUTPUT_DESC1 OutputDesc1;
32   Вызывает Output6->GetDesc1(&OutputDesc1)
33   Выбор ветви — switch (OutputDesc1.BitsPerColor)
35     Ветка 8
35       Записывает в OutputPixelFormat значение DXGI_FORMAT_R8G8B8A8_UNORM
36       Выходит из ближайшего цикла или switch — break;
37     Ветка 10
37       Записывает в OutputPixelFormat значение DXGI_FORMAT_R10G10B10A2_UNORM
38       Выходит из ближайшего цикла или switch — break;
39     Ветка 16
39       Записывает в OutputPixelFormat значение DXGI_FORMAT_R16G16B16A16_FLOAT
40       Выходит из ближайшего цикла или switch — break;
41     Ветка default
41       Записывает в OutputPixelFormat значение DXGI_FORMAT_R8G8B8A8_UNORM
42       Выходит из ближайшего цикла или switch — break;
45 Возвращает OutputPixelFormat
```

<a id="sym-835223"></a>

## AvaDXGIHelper::GetOutputModesForFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.cpp, строка 48 · function

```
TArray<DXGI_MODE_DESC> AvaDXGIHelper::GetOutputModesForFormat(IDXGIOutput * InOutput,DXGI_FORMAT InFormat)
```

AST · строки 48–60

```
50 Объявляет — TArray<DXGI_MODE_DESC> ModeDescriptors;
51 Объявляет — UINT Num = 0;
52 Объявляет — const UINT Flags = DXGI_ENUM_MODES_INTERLACED;
53 Вызывает InOutput->GetDisplayModeList(InFormat, Flags, &Num, 0)
54 Если (Num)
56   Вызывает ModeDescriptors.SetNumUninitialized(Num)
57   Вызывает InOutput->GetDisplayModeList(InFormat, Flags, &Num, ModeDescriptors.GetData())
59 Возвращает ModeDescriptors
```

<a id="sym-835224"></a>

## AvaDXGIHelper::ToFramerate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.cpp, строка 62 · function

```
FFrameRate AvaDXGIHelper::ToFramerate(const DXGI_RATIONAL & InFrameRate)
```

Возвращает результат FFrameRate с аргументами InFrameRate.Numerator, InFrameRate.Denominator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FFrameRate(InFrameRate.Numerator, InFrameRate.Denominator)
```

<a id="sym-835225"></a>

## AvaDXGIHelper::GuessFrameRate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.cpp, строка 71 · function

```
FFrameRate AvaDXGIHelper::GuessFrameRate(IDXGIOutput * InOutput,const DEVMODE & InDevMode)
```

AST · строки 71–120

```
74 Объявляет — FFrameRate ApproxFrameRate(InDevMode.dmDisplayFrequency, 1);
77 Объявляет — const DXGI_FORMAT GuessedOutputPixelFormat = GuessOutputPixelFormat(InOutput);
80 Объявляет — DXGI_MODE_DESC ModeToMatch;
81 Записывает в ModeToMatch.Format значение GuessedOutputPixelFormat
82 Записывает в ModeToMatch.Height значение InDevMode.dmPelsHeight
83 Записывает в ModeToMatch.Width значение InDevMode.dmPelsWidth
84 Записывает в ModeToMatch.RefreshRate.Numerator значение InDevMode.dmDisplayFrequency
85 Записывает в ModeToMatch.RefreshRate.Denominator значение 1
86 Записывает в ModeToMatch.Scaling значение DXGI_MODE_SCALING_UNSPECIFIED
87 Объявляет — DXGI_MODE_DESC ClosestMatch;
88 Если (SUCCEEDED(InOutput->FindClosestMatchingMode(&ModeToMatch, &ClosestMatch, nullptr)))
90   Возвращает ToFramerate(ClosestMatch.RefreshRate)
94 Объявляет — TArray<DXGI_MODE_DESC> ModeDescriptors = GetOutputModesForFormat(InOutput, GuessedOutputPixelFormat);
95 Если (!ModeDescriptors.IsEmpty())
97   Объявляет — FFrameRate ClosestFrameRate(0,0);
98   Объявляет — double ClosestDist = 0.0;
100   Перебор — for (DXGI_MODE_DESC& ModeDesc : ModeDescriptors)
102     Если (ModeDesc.Width == InDevMode.dmPelsWidth && ModeDesc.Height == InDevMode.dmPelsHeight)
104       Объявляет — FFrameRate FrameRate = ToFramerate(ModeDesc.RefreshRate);
105       Объявляет — double Dist = FGenericPlatformMath::Abs(ApproxFrameRate.AsDecimal() - FrameRate.AsDecimal());
106       Если (!ClosestFrameRate.IsValid() || Dist < ClosestDist)
108         Записывает в ClosestFrameRate значение FrameRate
109         Записывает в ClosestDist значение Dist
114   Если (ClosestFrameRate.IsValid())
116     Записывает в ApproxFrameRate значение ClosestFrameRate
119 Возвращает ApproxFrameRate
```

<a id="sym-835226"></a>

## AvaDXGIHelper::EnumMonitorsWindowsDXGI

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.cpp, строка 122 · function

```
void AvaDXGIHelper::EnumMonitorsWindowsDXGI(TArray<FAvaBroadcastMonitorInfo> & OutMonitorInfo)
```

AST · строки 122–194

```
124 Объявляет — TRefCountPtr<IDXGIFactory1> DXGIFactory1;
125 Если (CreateDXGIFactory1(__uuidof(IDXGIFactory1), (void**)DXGIFactory1.GetInitReference()) != S_OK || !DXGIFactory1)
127   Завершает вызов без значения
130 Вызывает OutMonitorInfo.Empty(2)
132 Объявляет — TRefCountPtr<IDXGIAdapter> TempAdapter;
133 Цикл — for (uint32 AdapterIndex = 0; DXGIFactory1->EnumAdapters(AdapterIndex, TempAdapter.GetInitReference()) != DXGI_ERROR_NOT_FOUND; ++AdapterIndex)
135   Если (TempAdapter)
137     Объявляет — DXGI_ADAPTER_DESC AdapterDesc;
138     Вызывает TempAdapter->GetDesc(&AdapterDesc)
140     Объявляет — FAvaBroadcastDisplayAdapterInfo AdapterInfo;
141     Записывает в AdapterInfo.Description значение AdapterDesc.Description
142     Записывает в AdapterInfo.VendorId значение AdapterDesc.VendorId
143     Записывает в AdapterInfo.DeviceId значение AdapterDesc.DeviceId
144     Записывает в AdapterInfo.SubSysId значение AdapterDesc.SubSysId
145     Записывает в AdapterInfo.Revision значение AdapterDesc.Revision
146     Записывает в AdapterInfo.DedicatedVideoMemory значение AdapterDesc.DedicatedVideoMemory
148     Объявляет — TRefCountPtr<IDXGIOutput> TempOutput;
149     Цикл — for (uint32 OutputIndex =0; TempAdapter->EnumOutputs(OutputIndex, TempOutput.GetInitReference()) != DXGI_ERROR_NOT_FOUND; ++OutputIndex)
151       Объявляет — DXGI_OUTPUT_DESC OutputDesc;
152       Вызывает TempOutput->GetDesc(&OutputDesc)
155       Объявляет — DEVMODE DevMode;
156       Вызывает ZeroMemory(&DevMode, sizeof(DevMode))
157       Записывает в DevMode.dmSize значение sizeof(DevMode)
158       Вызывает EnumDisplaySettings(OutputDesc.DeviceName, ENUM_CURRENT_SETTINGS, &DevMode)
160       Объявляет — FFrameRate ApproxFrameRate = GuessFrameRate(TempOutput.GetReference(), DevMode);
161       Вызывает UE_LOGF(LogAvaDisplayDeviceManager, Verbose, "Mode: %d x %d @ %f Hz", DevMode.dmPelsWidth, DevMode.dmPelsHeight, ApproxFrameRate.AsDecimal())
165       Объявляет — MONITORINFOEX MonitorInfo;
166       Вызывает ZeroMemory(&MonitorInfo, sizeof(MonitorInfo))
167       Записывает в MonitorInfo.cbSize значение sizeof(MonitorInfo)
168       Вызывает GetMonitorInfo(OutputDesc.Monitor, &MonitorInfo)
174       Объявляет — FAvaBroadcastMonitorInfo AvaInfo;
175       Записывает в AvaInfo.Name значение OutputDesc.DeviceName
176       Вызывает AvaInfo.Name.RemoveFromStart(TEXT("\\\\.\\"))
177       Записывает в AvaInfo.AdapterInfo значение AdapterInfo
178       Записывает в AvaInfo.Width значение DevMode.dmPelsWidth
179       Записывает в AvaInfo.Height значение DevMode.dmPelsHeight
180       Записывает в AvaInfo.DisplayFrequency значение ApproxFrameRate
181       Записывает в AvaInfo.DisplayRect.Bottom значение MonitorInfo.rcMonitor.bottom
182       Записывает в AvaInfo.DisplayRect.Left значение MonitorInfo.rcMonitor.left
183       Записывает в AvaInfo.DisplayRect.Right значение MonitorInfo.rcMonitor.right
184       Записывает в AvaInfo.DisplayRect.Top значение MonitorInfo.rcMonitor.top
185       Записывает в AvaInfo.WorkArea.Bottom значение MonitorInfo.rcWork.bottom
186       Записывает в AvaInfo.WorkArea.Left значение MonitorInfo.rcWork.left
187       Записывает в AvaInfo.WorkArea.Right значение MonitorInfo.rcWork.right
188       Записывает в AvaInfo.WorkArea.Top значение MonitorInfo.rcWork.top
189       Записывает в AvaInfo.bIsPrimary значение (MonitorInfo.dwFlags & MONITORINFOF_PRIMARY) > 0
190       Вызывает OutMonitorInfo.Add(AvaInfo)
```

<a id="sym-835227"></a>

## EnumMonitorsGeneric

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.cpp, строка 198 · function

```
void EnumMonitorsGeneric(TArray<FAvaBroadcastMonitorInfo> & OutMonitorInfo)
```

AST · строки 198–219

```
200 Объявляет — FDisplayMetrics DisplayMetrics;
202 Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
204 Вызывает OutMonitorInfo.Empty(DisplayMetrics.MonitorInfo.Num())
206 Перебор — for (const FMonitorInfo& Info : DisplayMetrics.MonitorInfo)
208   Объявляет — FAvaBroadcastMonitorInfo AvaInfo;
209   Записывает в AvaInfo.Name значение Info.Name
211   Записывает в AvaInfo.Width значение Info.DisplayRect.Right - Info.DisplayRect.Left
212   Записывает в AvaInfo.Height значение Info.DisplayRect.Bottom - Info.DisplayRect.Top
214   Записывает в AvaInfo.DisplayRect значение Info.DisplayRect
215   Записывает в AvaInfo.WorkArea значение Info.WorkArea
216   Записывает в AvaInfo.bIsPrimary значение Info.bIsPrimary
217   Вызывает OutMonitorInfo.Add(AvaInfo)
```

<a id="sym-835228"></a>

## FAvaBroadcastDisplayDeviceManager::EnumMonitors

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.cpp, строка 221 · function

```
void FAvaBroadcastDisplayDeviceManager::EnumMonitors(TArray<FAvaBroadcastMonitorInfo> & OutMonitorInfo)
```

AST · строки 221–232

```
223 Ветка препроцессора — #if PLATFORM_WINDOWS
224   Объявляет — static bool bUseDXGIEnumeration = true;
225   Если (bUseDXGIEnumeration)
227     Вызывает AvaDXGIHelper::EnumMonitorsWindowsDXGI(OutMonitorInfo)
228     Завершает вызов без значения
231 Вызывает EnumMonitorsGeneric(OutMonitorInfo)
```

<a id="sym-835229"></a>

## FAvaBroadcastDisplayDeviceManager::GetCachedMonitors

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.cpp, строка 236 · function

```
const TArray<FAvaBroadcastMonitorInfo> & FAvaBroadcastDisplayDeviceManager::GetCachedMonitors(bool bInForceUpdate)
```

Границы Ctags · строки 236–243

```
238 Если (bInForceUpdate || CachedMonitorInfo.Num() == 0)
240   Вызывает EnumMonitors(CachedMonitorInfo)
242 Возвращает CachedMonitorInfo
```

<a id="sym-835230"></a>

## FAvaBroadcastDisplayDeviceManager::GetMonitorDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.cpp, строка 245 · function

```
FString FAvaBroadcastDisplayDeviceManager::GetMonitorDisplayName(const FAvaBroadcastMonitorInfo & InMonitorInfo)
```

AST · строки 245–261

```
247 Объявляет — FString DisplayName = FString::Format(TEXT("{0}: {1}x{2} @ {3},{4}"), { InMonitorInfo.Name, InMonitorInfo.Width, InMonitorInfo.Height, InMonitorInfo.DisplayRect.Left, InMonitorInfo.DisplayRect.Top });
256 Если (InMonitorInfo.bIsPrimary)
258   Обновляет DisplayName операцией += с TEXT(" (Primary Monitor)")
260 Возвращает DisplayName
```

<a id="sym-835231"></a>

## FAvaBroadcastDisplayDeviceManager::EnumMonitors

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.h, строка 48 · prototype

```
void FAvaBroadcastDisplayDeviceManager::EnumMonitors(TArray<FAvaBroadcastMonitorInfo> & OutMonitorInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835228)

<a id="sym-835232"></a>

## FAvaBroadcastDisplayDeviceManager::GetCachedMonitors

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.h, строка 50 · prototype

```
const TArray<FAvaBroadcastMonitorInfo> & FAvaBroadcastDisplayDeviceManager::GetCachedMonitors(bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-0836.md#sym-835229)

<a id="sym-835233"></a>

## FAvaBroadcastDisplayDeviceManager::GetMonitorDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceManager.h, строка 55 · prototype

```
FString FAvaBroadcastDisplayDeviceManager::GetMonitorDisplayName(const FAvaBroadcastMonitorInfo & InMonitorInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835230)

Комментарий исходника

```
Returns a string with a display name for the monitor.
```

<a id="sym-835234"></a>

## FAvaBroadcastDisplayDeviceProvider::GetProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 11 · function

```
FName FAvaBroadcastDisplayDeviceProvider::GetProviderName()
```

AST · строки 11–15

```
13 Объявляет — static FName NAME_Provider = "AvaDisplay";
14 Возвращает NAME_Provider
```

<a id="sym-835235"></a>

## FAvaBroadcastDisplayDeviceProvider::GetProtocolName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 18 · function

```
FName FAvaBroadcastDisplayDeviceProvider::GetProtocolName()
```

AST · строки 18–22

```
20 Объявляет — static FName NAME_Protocol = "avadisplay";
21 Возвращает NAME_Protocol
```

<a id="sym-835236"></a>

## FAvaBroadcastDisplayDeviceProvider::GetFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 24 · function

```
FName FAvaBroadcastDisplayDeviceProvider::GetFName()
```

Возвращает результат GetProviderName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает GetProviderName()
```

<a id="sym-835237"></a>

## FAvaBroadcastDisplayDeviceProvider::GetConnections

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 29 · function

```
TArray<FMediaIOConnection> FAvaBroadcastDisplayDeviceProvider::GetConnections() const
```

AST · строки 29–32

```
31 Возвращает TArray<FMediaIOConnection>()
```

<a id="sym-835238"></a>

## FAvaBroadcastDisplayDeviceProvider::GetConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 34 · function

```
TArray<FMediaIOConfiguration> FAvaBroadcastDisplayDeviceProvider::GetConfigurations() const
```

Возвращает результат GetConfigurations с аргументами true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает GetConfigurations(true, true)
```

<a id="sym-835239"></a>

## FAvaBroadcastDisplayDeviceProvider::GetConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 39 · function

```
TArray<FMediaIOConfiguration> FAvaBroadcastDisplayDeviceProvider::GetConfigurations(bool,bool bInAllowOutput) const
```

AST · строки 39–67

```
41 Объявляет — TArray<FMediaIOConfiguration> Results;
42 Если (bInAllowOutput)
44   Объявляет — TArray<FAvaBroadcastMonitorInfo> MonitorInfos = FAvaBroadcastDisplayDeviceManager::GetCachedMonitors();
46   Цикл — for (int32 i = 0; i < MonitorInfos.Num(); ++i)
48     Объявляет — const FAvaBroadcastMonitorInfo& MonitorInfo = MonitorInfos[i];
50     Объявляет — FMediaIOConfiguration MediaConfiguration = GetDefaultConfiguration();
51     Записывает в MediaConfiguration.bIsInput значение false
52     Записывает в MediaConfiguration.MediaMode.Resolution значение FIntPoint(MonitorInfo.Width, MonitorInfo.Height)
53     Если (MonitorInfo.DisplayFrequency.IsValid())
55       Записывает в MediaConfiguration.MediaMode.FrameRate значение MonitorInfo.DisplayFrequency
58     Записывает в MediaConfiguration.MediaConnection.Device.DeviceName значение *FAvaBroadcastDisplayDeviceManager::GetMonitorDisplayName(MonitorInfo)
59     Записывает в MediaConfiguration.MediaConnection.Device.DeviceIdentifier значение i
60     Записывает в MediaConfiguration.MediaConnection.Protocol значение GetProtocolName()
61     Записывает в MediaConfiguration.MediaConnection.PortIdentifier значение 0
63     Вызывает Results.Add(MediaConfiguration)
66 Возвращает Results
```

<a id="sym-835240"></a>

## FAvaBroadcastDisplayDeviceProvider::GetInputConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 69 · function

```
TArray<FMediaIOInputConfiguration> FAvaBroadcastDisplayDeviceProvider::GetInputConfigurations() const
```

AST · строки 69–72

```
71 Возвращает TArray<FMediaIOInputConfiguration>()
```

<a id="sym-835241"></a>

## FAvaBroadcastDisplayDeviceProvider::GetOutputConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 74 · function

```
TArray<FMediaIOOutputConfiguration> FAvaBroadcastDisplayDeviceProvider::GetOutputConfigurations() const
```

AST · строки 74–91

```
76 Объявляет — TArray<FMediaIOOutputConfiguration> Results;
78 Объявляет — TArray<FMediaIOConfiguration> Configs = GetConfigurations(false, true);
80 Объявляет — FMediaIOOutputConfiguration DefaultOutputConfiguration = GetDefaultOutputConfiguration();
81 Записывает в DefaultOutputConfiguration.KeyPortIdentifier значение 0
82 Записывает в DefaultOutputConfiguration.OutputType значение EMediaIOOutputType::Fill
83 Записывает в DefaultOutputConfiguration.OutputReference значение EMediaIOReferenceType::FreeRun
85 Перебор — for (const FMediaIOConfiguration& Config : Configs)
87   Записывает в DefaultOutputConfiguration.MediaConfiguration значение Config
88   Вызывает Results.Add(DefaultOutputConfiguration)
90 Возвращает Results
```

<a id="sym-835242"></a>

## FAvaBroadcastDisplayDeviceProvider::GetTimecodeConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 93 · function

```
TArray<FMediaIOVideoTimecodeConfiguration> FAvaBroadcastDisplayDeviceProvider::GetTimecodeConfigurations() const
```

AST · строки 93–97

```
95 Объявляет — TArray<FMediaIOVideoTimecodeConfiguration> MediaConfigurations;
96 Возвращает MediaConfigurations
```

<a id="sym-835243"></a>

## FAvaBroadcastDisplayDeviceProvider::GetDevices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 99 · function

```
TArray<FMediaIODevice> FAvaBroadcastDisplayDeviceProvider::GetDevices() const
```

AST · строки 99–115

```
101 Объявляет — TArray<FMediaIODevice> Results;
103 Объявляет — TArray<FAvaBroadcastMonitorInfo> MonitorInfos = FAvaBroadcastDisplayDeviceManager::GetCachedMonitors();
105 Цикл — for (int32 i = 0; i < MonitorInfos.Num(); ++i)
107   Объявляет — const FAvaBroadcastMonitorInfo& MonitorInfo = MonitorInfos[i];
108   Объявляет — FMediaIODevice Device;
109   Записывает в Device.DeviceName значение *FAvaBroadcastDisplayDeviceManager::GetMonitorDisplayName(MonitorInfo)
110   Записывает в Device.DeviceIdentifier значение i
111   Вызывает Results.Add(Device)
114 Возвращает Results
```

<a id="sym-835244"></a>

## FAvaBroadcastDisplayDeviceProvider::GetModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 118 · function

```
TArray<FMediaIOMode> FAvaBroadcastDisplayDeviceProvider::GetModes(const FMediaIODevice & InDevice,bool bInOutput) const
```

AST · строки 118–122

```
120 Объявляет — TArray<FMediaIOMode> Results;
121 Возвращает Results
```

<a id="sym-835245"></a>

## FAvaBroadcastDisplayDeviceProvider::GetDefaultConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 124 · function

```
FMediaIOConfiguration FAvaBroadcastDisplayDeviceProvider::GetDefaultConfiguration() const
```

AST · строки 124–133

```
126 Объявляет — FMediaIOConfiguration Configuration;
127 Записывает в Configuration.bIsInput значение true
128 Записывает в Configuration.MediaConnection.Device.DeviceIdentifier значение 1
129 Записывает в Configuration.MediaConnection.Protocol значение GetProtocolName()
130 Записывает в Configuration.MediaConnection.PortIdentifier значение 0
131 Записывает в Configuration.MediaMode значение GetDefaultMode()
132 Возвращает Configuration
```

<a id="sym-835246"></a>

## FAvaBroadcastDisplayDeviceProvider::GetDefaultMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 136 · function

```
FMediaIOMode FAvaBroadcastDisplayDeviceProvider::GetDefaultMode() const
```

AST · строки 136–144

```
138 Объявляет — FMediaIOMode Mode;
139 Записывает в Mode.DeviceModeIdentifier значение 0
140 Записывает в Mode.FrameRate значение FFrameRate(30, 1)
141 Записывает в Mode.Resolution значение FIntPoint(1920, 1080)
142 Записывает в Mode.Standard значение EMediaIOStandardType::Progressive
143 Возвращает Mode
```

<a id="sym-835247"></a>

## FAvaBroadcastDisplayDeviceProvider::GetDefaultInputConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 147 · function

```
FMediaIOInputConfiguration FAvaBroadcastDisplayDeviceProvider::GetDefaultInputConfiguration() const
```

AST · строки 147–154

```
149 Объявляет — FMediaIOInputConfiguration Configuration;
150 Записывает в Configuration.MediaConfiguration значение GetDefaultConfiguration()
151 Записывает в Configuration.MediaConfiguration.bIsInput значение true
152 Записывает в Configuration.InputType значение EMediaIOInputType::Fill
153 Возвращает Configuration
```

<a id="sym-835248"></a>

## FAvaBroadcastDisplayDeviceProvider::GetDefaultOutputConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 156 · function

```
FMediaIOOutputConfiguration FAvaBroadcastDisplayDeviceProvider::GetDefaultOutputConfiguration() const
```

AST · строки 156–164

```
158 Объявляет — FMediaIOOutputConfiguration Configuration;
159 Записывает в Configuration.MediaConfiguration значение GetDefaultConfiguration()
160 Записывает в Configuration.MediaConfiguration.bIsInput значение false
161 Записывает в Configuration.OutputReference значение EMediaIOReferenceType::FreeRun
162 Записывает в Configuration.OutputType значение EMediaIOOutputType::Fill
163 Возвращает Configuration
```

<a id="sym-835249"></a>

## FAvaBroadcastDisplayDeviceProvider::GetDefaultTimecodeConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 166 · function

```
FMediaIOVideoTimecodeConfiguration FAvaBroadcastDisplayDeviceProvider::GetDefaultTimecodeConfiguration() const
```

AST · строки 166–171

```
168 Объявляет — FMediaIOVideoTimecodeConfiguration Configuration;
169 Записывает в Configuration.MediaConfiguration значение GetDefaultConfiguration()
170 Возвращает Configuration
```

<a id="sym-835250"></a>

## FAvaBroadcastDisplayDeviceProvider::ToText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 173 · function

```
FText FAvaBroadcastDisplayDeviceProvider::ToText(const FMediaIOConfiguration & InConfiguration,bool bInIsAutoDetected) const
```

AST · строки 173–193

```
175 Если (bInIsAutoDetected)
177   Возвращает FText::Format(LOCTEXT("FMediaIOAutoConfigurationToText", "{0} - {1} [device{2}/auto]") , InConfiguration.bIsInput ? LOCTEXT("In", "In") : LOCTEXT("Out", "Out") , FText::FromName(InConfiguration.MediaConnection.Device.DeviceName) , FText::AsNumber(InConfiguration.MediaConnection.Device.DeviceIdentifier) )
183 Если (InConfiguration.IsValid())
185   Возвращает FText::Format(LOCTEXT("FMediaIOConfigurationToText", "[{0}] - {1} [device{2}/{3}]") , InConfiguration.bIsInput ? LOCTEXT("In", "In") : LOCTEXT("Out", "Out") , FText::FromName(InConfiguration.MediaConnection.Device.DeviceName) , FText::AsNumber(InConfiguration.MediaConnection.Device.DeviceIdentifier) , InConfiguration.MediaMode.GetModeName() )
192 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-835251"></a>

## FAvaBroadcastDisplayDeviceProvider::ToText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 196 · function

```
FText FAvaBroadcastDisplayDeviceProvider::ToText(const FMediaIOConnection & InConnection) const
```

AST · строки 196–207

```
198 Если (InConnection.IsValid())
200   Возвращает FText::Format(LOCTEXT("FMediaIOConnectionToText", "{0} [device{1}]") , FText::FromName(InConnection.Device.DeviceName) , LOCTEXT("Device", "device") , FText::AsNumber(InConnection.Device.DeviceIdentifier) )
206 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-835252"></a>

## FAvaBroadcastDisplayDeviceProvider::ToText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.cpp, строка 209 · function

```
FText FAvaBroadcastDisplayDeviceProvider::ToText(const FMediaIOOutputConfiguration & InConfiguration) const
```

AST · строки 209–222

```
211 Если (InConfiguration.IsValid())
213   Возвращает FText::Format(LOCTEXT("FMediaIOOutputConfigurationToText", "{0} - {1} [device{2}/{3}/{4}]") , InConfiguration.OutputType == EMediaIOOutputType::Fill ? LOCTEXT("Fill", "Fill") : LOCTEXT("FillAndKey", "Fill&Key") , FText::FromName(InConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName) , FText::AsNumber(InConfiguration.MediaConfiguration.MediaConnection.Device.DeviceIdentifier) , GetTransportName(InConfiguration.MediaConfiguration.MediaConnection.TransportType, InConfiguration.MediaConfiguration.MediaConnection.QuadTransportType) , InConfiguration.MediaConfiguration.MediaMode.GetModeName() )
221 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-835253"></a>

## FAvaBroadcastDisplayDeviceProvider::GetProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 23 · prototype

```
FName FAvaBroadcastDisplayDeviceProvider::GetProviderName()
```

[Разбор связанной реализации](symbols-0836.md#sym-835234)

<a id="sym-835254"></a>

## FAvaBroadcastDisplayDeviceProvider::GetProtocolName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 24 · prototype

```
FName FAvaBroadcastDisplayDeviceProvider::GetProtocolName()
```

[Разбор связанной реализации](symbols-0836.md#sym-835235)

<a id="sym-835255"></a>

## FAvaBroadcastDisplayDeviceProvider::GetFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 27 · prototype

```
FName FAvaBroadcastDisplayDeviceProvider::GetFName()
```

[Разбор связанной реализации](symbols-0836.md#sym-835236)

<a id="sym-835256"></a>

## FAvaBroadcastDisplayDeviceProvider::GetConnections

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 29 · prototype

```
TArray<FMediaIOConnection> FAvaBroadcastDisplayDeviceProvider::GetConnections() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835237)

<a id="sym-835257"></a>

## FAvaBroadcastDisplayDeviceProvider::GetConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 30 · prototype

```
TArray<FMediaIOConfiguration> FAvaBroadcastDisplayDeviceProvider::GetConfigurations() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835238)

<a id="sym-835258"></a>

## FAvaBroadcastDisplayDeviceProvider::GetConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 31 · prototype

```
TArray<FMediaIOConfiguration> FAvaBroadcastDisplayDeviceProvider::GetConfigurations(bool bInAllowInput,bool bInAllowOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835239)

<a id="sym-835259"></a>

## FAvaBroadcastDisplayDeviceProvider::GetDevices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 32 · prototype

```
TArray<FMediaIODevice> FAvaBroadcastDisplayDeviceProvider::GetDevices() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835243)

<a id="sym-835260"></a>

## FAvaBroadcastDisplayDeviceProvider::GetModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 33 · prototype

```
TArray<FMediaIOMode> FAvaBroadcastDisplayDeviceProvider::GetModes(const FMediaIODevice & InDevice,bool bInOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835244)

<a id="sym-835261"></a>

## FAvaBroadcastDisplayDeviceProvider::GetInputConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 34 · prototype

```
TArray<FMediaIOInputConfiguration> FAvaBroadcastDisplayDeviceProvider::GetInputConfigurations() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835240)

<a id="sym-835262"></a>

## FAvaBroadcastDisplayDeviceProvider::GetOutputConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 35 · prototype

```
TArray<FMediaIOOutputConfiguration> FAvaBroadcastDisplayDeviceProvider::GetOutputConfigurations() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835241)

<a id="sym-835263"></a>

## FAvaBroadcastDisplayDeviceProvider::GetTimecodeConfigurations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 36 · prototype

```
TArray<FMediaIOVideoTimecodeConfiguration> FAvaBroadcastDisplayDeviceProvider::GetTimecodeConfigurations() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835242)

<a id="sym-835264"></a>

## FAvaBroadcastDisplayDeviceProvider::GetDefaultConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 38 · prototype

```
FMediaIOConfiguration FAvaBroadcastDisplayDeviceProvider::GetDefaultConfiguration() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835245)

<a id="sym-835265"></a>

## FAvaBroadcastDisplayDeviceProvider::GetDefaultMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 39 · prototype

```
FMediaIOMode FAvaBroadcastDisplayDeviceProvider::GetDefaultMode() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835246)

<a id="sym-835266"></a>

## FAvaBroadcastDisplayDeviceProvider::GetDefaultInputConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 40 · prototype

```
FMediaIOInputConfiguration FAvaBroadcastDisplayDeviceProvider::GetDefaultInputConfiguration() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835247)

<a id="sym-835267"></a>

## FAvaBroadcastDisplayDeviceProvider::GetDefaultOutputConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 41 · prototype

```
FMediaIOOutputConfiguration FAvaBroadcastDisplayDeviceProvider::GetDefaultOutputConfiguration() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835248)

<a id="sym-835268"></a>

## FAvaBroadcastDisplayDeviceProvider::GetDefaultTimecodeConfiguration

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 42 · prototype

```
FMediaIOVideoTimecodeConfiguration FAvaBroadcastDisplayDeviceProvider::GetDefaultTimecodeConfiguration() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835249)

<a id="sym-835269"></a>

## FAvaBroadcastDisplayDeviceProvider::ToText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 44 · prototype

```
FText FAvaBroadcastDisplayDeviceProvider::ToText(const FMediaIOConfiguration & InConfiguration,bool bInIsAutoDetected=false) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835250)

<a id="sym-835270"></a>

## FAvaBroadcastDisplayDeviceProvider::ToText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 45 · prototype

```
FText FAvaBroadcastDisplayDeviceProvider::ToText(const FMediaIOConnection & InConnection) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835251)

<a id="sym-835271"></a>

## FAvaBroadcastDisplayDeviceProvider::ToText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 46 · prototype

```
FText FAvaBroadcastDisplayDeviceProvider::ToText(const FMediaIOOutputConfiguration & InConfiguration) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835252)

<a id="sym-835272"></a>

## FAvaBroadcastDisplayDeviceProvider::ShowInputTransportInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 49 · function

```
bool FAvaBroadcastDisplayDeviceProvider::ShowInputTransportInSelector() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-835273"></a>

## FAvaBroadcastDisplayDeviceProvider::ShowInputKeyInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 50 · function

```
bool FAvaBroadcastDisplayDeviceProvider::ShowInputKeyInSelector() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-835274"></a>

## FAvaBroadcastDisplayDeviceProvider::ShowOutputKeyInSelector

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayDeviceProvider.h, строка 51 · function

```
bool FAvaBroadcastDisplayDeviceProvider::ShowOutputKeyInSelector() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-835275"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaBroadcastDisplayMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-835276"></a>

## UAvaBroadcastDisplayMediaCapture::FCaptureInstance::FCaptureInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.cpp, строка 24 · function

```
UAvaBroadcastDisplayMediaCapture::FCaptureInstance::FCaptureInstance(UAvaBroadcastDisplayMediaOutput * InMediaOutput,UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 24–90

```
26 Если (!InRenderTarget)
28   Завершает вызов без значения
31 Объявляет — TArray<FAvaBroadcastMonitorInfo> MonitorInfos = FAvaBroadcastDisplayDeviceManager::GetCachedMonitors();
33 Объявляет — FString DeviceName = InMediaOutput->OutputConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName.ToString();
35 Объявляет — FVector2D Size(InRenderTarget->SizeX, InRenderTarget->SizeY);
36 Объявляет — FVector2D Position(0, 0);
37 Объявляет — EAutoCenter CenterRule = EAutoCenter::PreferredWorkArea;
39 Цикл — for (int32 i = 0; i < MonitorInfos.Num(); ++i)
41   Объявляет — const FAvaBroadcastMonitorInfo& MonitorInfo = MonitorInfos[i];
43   Если (DeviceName.Contains(MonitorInfo.Name))
45     Записывает в Size значение FVector2D(MonitorInfo.Width, MonitorInfo.Height)
46     Записывает в Position значение FVector2D(MonitorInfo.DisplayRect.Left, MonitorInfo.DisplayRect.Top)
47     Записывает в CenterRule значение EAutoCenter::None
48     Выходит из ближайшего цикла или switch — break;
52 Записывает в ImageBrush значение MakeShared<FSlateImageBrush>(InRenderTarget, FVector2D(InRenderTarget->SizeX, InRenderTarget->SizeY))
56 Объявляет — static FWindowStyle BackgroundlessStyle = FCoreStyle::Get().GetWidgetStyle<FWindowStyle>("Window");
57 Вызывает BackgroundlessStyle.SetBackgroundBrush(FSlateNoResource())
60 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Style(&BackgroundlessStyle) .ScreenPosition(Position) .ClientSize(Size) .UseOSWindowBorder(false) .LayoutBorder(FMargin(0)) .SizingRule(ESizingRule::FixedSize) .CreateTitleBar(false) .HasCloseButton(false) .SupportsMinimize(false) .SupportsMaximize(false) .AutoCenter(CenterRule) // Don't mess with requested position/size
			.AdjustInitialSizeAndPositionForDPIScale(false)	// Don't mess with requested position/size [ SNew(SAvaBroadcastCaptureImage) .ImageArgs(SImage::FArguments() .Image(ImageBrush.Get())) .EnableGammaCorrection(false) .EnableBlending(false) ];
82 Вызывает FSlateApplication::Get().AddWindow(NewWindow, true)
85 Ветка препроцессора — #if !PLATFORM_MAC
86   Вызывает NewWindow->SetWindowMode(EWindowMode::Type::WindowedFullscreen)
89 Записывает в Window значение NewWindow
```

<a id="sym-835277"></a>

## UAvaBroadcastDisplayMediaCapture::FCaptureInstance::~FCaptureInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.cpp, строка 92 · function

```
UAvaBroadcastDisplayMediaCapture::FCaptureInstance::~FCaptureInstance()
```

AST · строки 92–98

```
94 Если (Window.IsValid() && FSlateApplicationBase::IsInitialized())
96   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-835278"></a>

## UAvaBroadcastDisplayMediaCapture::~UAvaBroadcastDisplayMediaCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.cpp, строка 106 · function

```
UAvaBroadcastDisplayMediaCapture::~UAvaBroadcastDisplayMediaCapture()
```

AST · строки 106–109

```
108 Операция — delete CaptureInstance
```

<a id="sym-835279"></a>

## UAvaBroadcastDisplayMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.cpp, строка 111 · function

```
void UAvaBroadcastDisplayMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

AST · строки 111–130

```
113 Объявляет — FScopeLock ScopeLock(&CaptureInstanceCriticalSection);
114 Если (CaptureInstance)
116   Объявляет — FTextureRHIRef Target;
120   Если (RenderTarget)
122     Записывает в Target значение RenderTarget->GetRenderTargetResource() ? RenderTarget->GetRenderTargetResource()->GetRenderTargetTexture() : nullptr
125   Если (Target.IsValid())
127     Вызывает UE::AvaBroadcastRenderTargetMediaUtils::CopyTexture(RHICmdList, InTexture, Target)
```

<a id="sym-835280"></a>

## UAvaBroadcastDisplayMediaCapture::InitializeCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.cpp, строка 132 · function

```
bool UAvaBroadcastDisplayMediaCapture::InitializeCapture()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 132–135

```
134 Возвращает true
```

<a id="sym-835281"></a>

## UAvaBroadcastDisplayMediaCapture::PostInitializeCaptureViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.cpp, строка 137 · function

```
bool UAvaBroadcastDisplayMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

AST · строки 137–151

```
139 Объявляет — bool bSuccess = false;
140 Объявляет — const FTextureRHIRef& BackBuffer = InSceneViewport->GetRenderTargetTexture();
141 Если (BackBuffer.IsValid())
143   Объявляет — const FRHITextureDesc& Desc = BackBuffer->GetDesc();
144   Записывает в bSuccess значение StartNewCapture(Desc.Extent, Desc.Format)
146 Иначе
148   Вызывает UE_LOGF(LogAvaBroadcastDisplayMedia, Error, "Can't start capture of a scene viewport with no back buffer.")
150 Возвращает bSuccess
```

<a id="sym-835282"></a>

## UAvaBroadcastDisplayMediaCapture::PostInitializeCaptureRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.cpp, строка 153 · function

```
bool UAvaBroadcastDisplayMediaCapture::PostInitializeCaptureRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 153–157

```
155 Объявляет — bool bSuccess = StartNewCapture(FIntPoint(InRenderTarget->SizeX, InRenderTarget->SizeY), InRenderTarget->GetFormat());
156 Возвращает bSuccess
```

<a id="sym-835283"></a>

## UAvaBroadcastDisplayMediaCapture::StopCaptureImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.cpp, строка 159 · function

```
void UAvaBroadcastDisplayMediaCapture::StopCaptureImpl(bool)
```

AST · строки 159–167

```
161 Вызывает TRACE_BOOKMARK(TEXT("UAvaBroadcastDisplayMediaCapture::StopCapture"))
163 Объявляет — FScopeLock ScopeLock(&CaptureInstanceCriticalSection);
165 Операция — delete CaptureInstance
166 Записывает в CaptureInstance значение nullptr
```

<a id="sym-835284"></a>

## UAvaBroadcastDisplayMediaCapture::StartNewCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.cpp, строка 169 · function

```
bool UAvaBroadcastDisplayMediaCapture::StartNewCapture(const FIntPoint & InSourceTargetSize,EPixelFormat InSourceTargetFormat)
```

AST · строки 169–210

```
171 Вызывает TRACE_BOOKMARK(TEXT("UAvaBroadcastDisplayMediaCapture::StartNewCapture"))
173 Объявляет — FScopeLock ScopeLock(&CaptureInstanceCriticalSection);
175 Операция — delete CaptureInstance
176 Записывает в CaptureInstance значение nullptr
178 Объявляет — UAvaBroadcastDisplayMediaOutput* AvaDisplayMediaOutput = CastChecked<UAvaBroadcastDisplayMediaOutput>(MediaOutput);
179 Если (AvaDisplayMediaOutput)
181   Объявляет — static const FName RenderTargetBaseName = TEXT("AvaDisplayCapture_RenderTarget");
182   Записывает в RenderTarget значение UE::AvaMediaRenderTargetUtils::CreateDefaultRenderTarget(RenderTargetBaseName)
183   Вызывает check(RenderTarget)
185   Объявляет — FIntPoint TargetSize = AvaDisplayMediaOutput->GetRequestedSize();
186   Если (TargetSize == UMediaOutput::RequestCaptureSourceSize)
188     Записывает в TargetSize значение InSourceTargetSize
191   Объявляет — EPixelFormat TargetFormat = AvaDisplayMediaOutput->GetRequestedPixelFormat();
192   Если (TargetFormat == EPixelFormat::PF_Unknown)
194     Записывает в TargetFormat значение InSourceTargetFormat
197   Записывает в RenderTarget->OverrideFormat значение TargetFormat
198   Вызывает RenderTarget->ResizeTarget(TargetSize.X, TargetSize.Y)
200   Записывает в CaptureInstance значение new FCaptureInstance(AvaDisplayMediaOutput, RenderTarget)
202 Иначе
204   Вызывает UE_LOGF(LogAvaBroadcastDisplayMedia, Error, "Internal Error: Media Capture's associated Media Output is not of type \"UAvaBroadcastDisplayMediaOutput\".")
208 Вызывает SetState(EMediaCaptureState::Capturing)
209 Возвращает true
```

<a id="sym-835285"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaBroadcastDisplayMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-835286"></a>

## UAvaBroadcastDisplayMediaCapture::ShouldCaptureRHIResource

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.h, строка 20 · function

```
bool UAvaBroadcastDisplayMediaCapture::ShouldCaptureRHIResource() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-835287"></a>

## UAvaBroadcastDisplayMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.h, строка 21 · prototype

```
void UAvaBroadcastDisplayMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

[Разбор связанной реализации](symbols-0836.md#sym-835279)

<a id="sym-835288"></a>

## UAvaBroadcastDisplayMediaCapture::InitializeCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.h, строка 23 · prototype

```
bool UAvaBroadcastDisplayMediaCapture::InitializeCapture()
```

[Разбор связанной реализации](symbols-0836.md#sym-835280)

<a id="sym-835289"></a>

## UAvaBroadcastDisplayMediaCapture::PostInitializeCaptureViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.h, строка 24 · prototype

```
bool UAvaBroadcastDisplayMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

[Разбор связанной реализации](symbols-0836.md#sym-835281)

<a id="sym-835290"></a>

## UAvaBroadcastDisplayMediaCapture::PostInitializeCaptureRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.h, строка 25 · prototype

```
bool UAvaBroadcastDisplayMediaCapture::PostInitializeCaptureRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0836.md#sym-835282)

<a id="sym-835291"></a>

## UAvaBroadcastDisplayMediaCapture::StopCaptureImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.h, строка 26 · prototype

```
void UAvaBroadcastDisplayMediaCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

[Разбор связанной реализации](symbols-0836.md#sym-835283)

<a id="sym-835292"></a>

## UAvaBroadcastDisplayMediaCapture::StartNewCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaCapture.h, строка 32 · prototype

```
bool UAvaBroadcastDisplayMediaCapture::StartNewCapture(const FIntPoint & InSourceTargetSize,EPixelFormat InSourceTargetFormat)
```

[Разбор связанной реализации](symbols-0836.md#sym-835284)

<a id="sym-835293"></a>

## UAvaBroadcastDisplayMediaOutput::UAvaBroadcastDisplayMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutput.cpp, строка 7 · function

```
UAvaBroadcastDisplayMediaOutput::UAvaBroadcastDisplayMediaOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-835294"></a>

## UAvaBroadcastDisplayMediaOutput::Validate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutput.cpp, строка 12 · function

```
bool UAvaBroadcastDisplayMediaOutput::Validate(FString & OutFailureReason) const
```

AST · строки 12–20

```
14 Если (!Super::Validate(OutFailureReason))
16   Возвращает false
19 Возвращает true
```

<a id="sym-835295"></a>

## UAvaBroadcastDisplayMediaOutput::GetRequestedSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutput.cpp, строка 22 · function

```
FIntPoint UAvaBroadcastDisplayMediaOutput::GetRequestedSize() const
```

AST · строки 22–25

```
24 Возвращает OutputConfiguration.MediaConfiguration.MediaMode.Resolution
```

<a id="sym-835296"></a>

## UAvaBroadcastDisplayMediaOutput::GetRequestedPixelFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutput.cpp, строка 27 · function

```
EPixelFormat UAvaBroadcastDisplayMediaOutput::GetRequestedPixelFormat() const
```

AST · строки 27–30

```
29 Возвращает PF_A2B10G10R10
```

<a id="sym-835297"></a>

## UAvaBroadcastDisplayMediaOutput::GetConversionOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutput.cpp, строка 32 · function

```
EMediaCaptureConversionOperation UAvaBroadcastDisplayMediaOutput::GetConversionOperation(EMediaCaptureSourceType) const
```

AST · строки 32–35

```
34 Возвращает EMediaCaptureConversionOperation::NONE
```

<a id="sym-835298"></a>

## UAvaBroadcastDisplayMediaOutput::CreateMediaCaptureImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutput.cpp, строка 37 · function

```
UMediaCapture * UAvaBroadcastDisplayMediaOutput::CreateMediaCaptureImpl()
```

AST · строки 37–46

```
39 Объявляет — UMediaCapture* Result = NewObject<UAvaBroadcastDisplayMediaCapture>();
40 Если (Result)
42   Вызывает UE_LOGF(LogAvaBroadcastDisplayMedia, Log, "Created Motion Design Display Media Capture")
43   Вызывает Result->SetMediaOutput(this)
45 Возвращает Result
```

<a id="sym-835299"></a>

## UE::AvaOutputClassItem::Private::GetDeviceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.cpp, строка 28 · function

```
IMediaIOCoreDeviceProvider * UE::AvaOutputClassItem::Private::GetDeviceProvider(const UClass * InMediaOutputClass)
```

AST · строки 28–39

```
30 Объявляет — const FName DeviceProviderName = UE::AvaBroadcastOutputUtils::GetDeviceProviderName(InMediaOutputClass);
31 Если (!IMediaIOCoreModule::IsAvailable() || DeviceProviderName.IsNone())
33   Возвращает nullptr
38 Возвращает IMediaIOCoreModule::Get().GetDeviceProvider(DeviceProviderName)
```

<a id="sym-835300"></a>

## UE::AvaOutputClassItem::Private::UpdateDeviceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.cpp, строка 41 · function

```
void UE::AvaOutputClassItem::Private::UpdateDeviceName(UAvaBroadcast & InBroadcast,const FName & InChannelName,const UMediaOutput * InMediaOutput,const FString & InDeviceName)
```

AST · строки 41–51

```
43 Объявляет — FAvaBroadcastOutputChannel& Channel = InBroadcast.GetCurrentProfile().GetChannelMutable(InChannelName);
44 Если (Channel.IsValidChannel())
46   Если (FAvaBroadcastMediaOutputInfo* ExistingOutputInfo = Channel.GetMediaOutputInfoMutable(InMediaOutput))
48     Записывает в ExistingOutputInfo->DeviceName значение FName(InDeviceName)
```

<a id="sym-835301"></a>

## FAvaBroadcastOutputClassItem::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.cpp, строка 54 · function

```
FText FAvaBroadcastOutputClassItem::GetDisplayName() const
```

AST · строки 54–66

```
56 Ветка препроцессора — #if WITH_EDITOR
57   Вызывает check(OutputClass.IsValid())
58   Возвращает OutputClass->GetDisplayNameText()
59   Ветка препроцессора — #else
60     Если (OutputClass.IsValid())
62       Возвращает FAvaBroadcastDeviceProviderRegistry::Get().GetOutputClassDisplayText(OutputClass.Get())
64     Возвращает LOCTEXT("DisplayName_NotAvailable", "NotAvailable")
```

<a id="sym-835302"></a>

## FAvaBroadcastOutputClassItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.cpp, строка 68 · function

```
const FSlateBrush * FAvaBroadcastOutputClassItem::GetIconBrush() const
```

AST · строки 68–72

```
70 Вызывает check(OutputClass.IsValid())
71 Возвращает FSlateIconFinder::FindIconBrushForClass(OutputClass.Get())
```

<a id="sym-835303"></a>

## FAvaBroadcastOutputClassItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.cpp, строка 74 · function

```
void FAvaBroadcastOutputClassItem::RefreshChildren(const FRefreshChildrenParams & InParams)
```

AST · строки 74–157

```
76 Объявляет — IMediaIOCoreDeviceProvider* DeviceProvider = UE::AvaOutputClassItem::Private::GetDeviceProvider(OutputClass.Get());
78 Если (!DeviceProvider)
80   Вызывает Children.Reset()
81   Завершает вызов без значения
84 Объявляет — TSharedPtr<FAvaBroadcastOutputTreeItem> Parent = ParentWeak.Pin();
85 Если (!Parent.IsValid())
87   Завершает вызов без значения
90 Объявляет — TSharedPtr<FAvaBroadcastOutputServerItem> ParentServerItem = StaticCastSharedPtr<FAvaBroadcastOutputServerItem>(Parent);
91 Вызывает check(ParentServerItem.IsValid())
93 Объявляет — const FName DeviceProviderName = DeviceProvider->GetFName();
94 Объявляет — const IAvaBroadcastDeviceProviderProxyManager& DeviceProviderProxyManager = IAvaMediaModule::Get().GetDeviceProviderProxyManager();
96 Объявляет — TArray<FMediaIOConfiguration> OutputConfigs = DeviceProvider->GetConfigurations(false, true);
99 Объявляет — TSet<FAvaBroadcastDevice> CurrentDevices;
100 Вызывает CurrentDevices.Reserve(OutputConfigs.Num())
102 Перебор — for (const FMediaIOConfiguration& Config : OutputConfigs)
104   Объявляет — const FString ServerName = DeviceProviderProxyManager.FindServerNameForDevice(DeviceProviderName, Config.MediaConnection.Device.DeviceName);
105   Объявляет — const bool bIsLocal = DeviceProviderProxyManager.IsLocalDevice(DeviceProviderName, Config.MediaConnection.Device.DeviceName);
106   Объявляет — const FAvaBroadcastDeviceProviderData* DeviceProviderDataForServer = ParentServerItem->GetDeviceProviderData(DeviceProviderName);
108   Если ((!DeviceProviderDataForServer && bIsLocal) || (DeviceProviderDataForServer && !bIsLocal && ServerName == ParentServerItem->GetServerName()))
111     Вызывает CurrentDevices.Add({ Config.MediaConnection.Device, DeviceProviderName, ServerName })
116 Объявляет — TSet<FAvaBroadcastDevice> SeenDevices;
117 Вызывает SeenDevices.Reserve(CurrentDevices.Num())
120 Цикл — for (TArray<FAvaOutputTreeItemPtr>::TIterator ItemIt = Children.CreateIterator(); ItemIt; ++ItemIt)
122   Объявляет — FAvaOutputTreeItemPtr Item(*ItemIt);
125   Если (!Item.IsValid() || !Item->IsA<FAvaBroadcastOutputDeviceItem>())
127     Вызывает ItemIt.RemoveCurrent()
128     Переходит к следующей итерации — continue;
131   Объявляет — const TSharedPtr<FAvaBroadcastOutputDeviceItem> DeviceItem = StaticCastSharedPtr<FAvaBroadcastOutputDeviceItem>(Item);
132   Объявляет — const FAvaBroadcastDevice& UnderlyingDevice = DeviceItem->GetDevice();
134   Если (UnderlyingDevice.IsValid() && CurrentDevices.Contains(UnderlyingDevice))
136     Вызывает SeenDevices.Add(UnderlyingDevice)
138   Иначе
141     Вызывает ItemIt.RemoveCurrent()
147 Объявляет — TSharedPtr<FAvaBroadcastOutputClassItem> This = SharedThis(this);
148 Объявляет — TArray<FAvaBroadcastDevice> NewDevices = CurrentDevices.Difference(SeenDevices).Array();
149 Вызывает Children.Reserve(Children.Num() + NewDevices.Num())
151 Перебор — for (const FAvaBroadcastDevice& Device : NewDevices)
153   Объявляет — TSharedPtr<FAvaBroadcastOutputDeviceItem> DeviceItem = MakeShared<FAvaBroadcastOutputDeviceItem>(This, Device);
154   Вызывает Children.Add(DeviceItem)
```

<a id="sym-835304"></a>

## FAvaBroadcastOutputClassItem::GenerateRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.cpp, строка 159 · function

```
TSharedPtr<SWidget> FAvaBroadcastOutputClassItem::GenerateRowWidget()
```

AST · строки 159–162

```
161 Возвращает SNew(SAvaBroadcastOutputTreeItem, SharedThis(this))
```

<a id="sym-835305"></a>

## FAvaBroadcastOutputClassItem::AddMediaOutputToChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.cpp, строка 164 · function

```
UMediaOutput * FAvaBroadcastOutputClassItem::AddMediaOutputToChannel(FName InTargetChannel,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

AST · строки 164–217

```
166 Вызывает check(OutputClass.IsValid())
168 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
170 Ветка препроцессора — #if WITH_EDITOR
171   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddMediaOutput", "Add Media Output"));
173 Вызывает Broadcast.Modify()
175 Объявляет — FAvaBroadcastMediaOutputInfo OutputInfo = InOutputInfo;
178 Если (!OutputInfo.IsValid() || !OutputInfo.Guid.IsValid())
180   Если (TSharedPtr<FAvaBroadcastOutputTreeItem> Parent = ParentWeak.Pin())
182     Объявляет — const TSharedPtr<FAvaBroadcastOutputServerItem> ParentServerItem = StaticCastSharedPtr<FAvaBroadcastOutputServerItem>(Parent);
183     Вызывает check(ParentServerItem.IsValid())
186     Записывает в OutputInfo.Guid значение FGuid::NewGuid()
187     Записывает в OutputInfo.ServerName значение ParentServerItem->GetServerName()
190     Записывает в OutputInfo.DeviceProviderName значение UE::AvaBroadcastOutputUtils::GetDeviceProviderName(OutputClass.Get())
197 Объявляет — UMediaOutput* const MediaOutput = Broadcast.GetCurrentProfile().AddChannelMediaOutput(InTargetChannel, OutputClass.Get(), OutputInfo);
200 Если (MediaOutput && OutputInfo.DeviceName.IsNone())
202   Объявляет — const FString DeviceName = UE::AvaBroadcastOutputUtils::GetDeviceName(MediaOutput);
203   Если (!DeviceName.IsEmpty())
205     Вызывает UE::AvaOutputClassItem::Private::UpdateDeviceName(Broadcast, InTargetChannel, MediaOutput, DeviceName)
209 Ветка препроцессора — #if WITH_EDITOR
210   Если (!MediaOutput)
212     Вызывает Transaction.Cancel()
216 Возвращает MediaOutput
```

<a id="sym-835306"></a>

## FAvaBroadcastOutputClassItem::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.h, строка 12 · prototype

```
FAvaBroadcastOutputClassItem::UE_AVA_INHERITS_WITH_SUPER(FAvaBroadcastOutputClassItem,FAvaBroadcastOutputTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-835307"></a>

## FAvaBroadcastOutputClassItem::FAvaBroadcastOutputClassItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.h, строка 14 · function

```
FAvaBroadcastOutputClassItem::FAvaBroadcastOutputClassItem(const TSharedPtr<FAvaBroadcastOutputTreeItem> & InParent,UClass * InOutputClass)
```

AST · строки 14–18

```
15 Инициализирует — : Super(InParent) , OutputClass(InOutputClass)
17 Пустое тело функции.
```

<a id="sym-835308"></a>

## FAvaBroadcastOutputClassItem::GetOutputClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.h, строка 20 · function

```
UClass * FAvaBroadcastOutputClassItem::GetOutputClass() const
```

Возвращает результат OutputClass.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает OutputClass.Get()
```

<a id="sym-835309"></a>

## FAvaBroadcastOutputClassItem::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.h, строка 26 · prototype

```
FText FAvaBroadcastOutputClassItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835301)

Комментарий исходника

```
~ Begin IAvaBroadcastOutputTreeItem
```

<a id="sym-835310"></a>

## FAvaBroadcastOutputClassItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.h, строка 27 · prototype

```
const FSlateBrush * FAvaBroadcastOutputClassItem::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835302)

<a id="sym-835311"></a>

## FAvaBroadcastOutputClassItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.h, строка 28 · prototype

```
void FAvaBroadcastOutputClassItem::RefreshChildren(const FRefreshChildrenParams & InParams)
```

[Разбор связанной реализации](symbols-0836.md#sym-835303)

<a id="sym-835312"></a>

## FAvaBroadcastOutputClassItem::GenerateRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.h, строка 29 · prototype

```
TSharedPtr<SWidget> FAvaBroadcastOutputClassItem::GenerateRowWidget()
```

[Разбор связанной реализации](symbols-0836.md#sym-835304)

<a id="sym-835313"></a>

## FAvaBroadcastOutputClassItem::AddMediaOutputToChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputClassItem.h, строка 30 · prototype

```
UMediaOutput * FAvaBroadcastOutputClassItem::AddMediaOutputToChannel(FName InTargetChannel,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835305)

<a id="sym-835314"></a>

## FAvaBroadcastOutputDeviceItem::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.cpp, строка 15 · function

```
FText FAvaBroadcastOutputDeviceItem::GetDisplayName() const
```

Возвращает результат Device.GetDisplayNameText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает Device.GetDisplayNameText()
```

<a id="sym-835315"></a>

## FAvaBroadcastOutputDeviceItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.cpp, строка 20 · function

```
const FSlateBrush * FAvaBroadcastOutputDeviceItem::GetIconBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–23

```
22 Возвращает nullptr
```

<a id="sym-835316"></a>

## FAvaBroadcastOutputDeviceItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.cpp, строка 25 · function

```
void FAvaBroadcastOutputDeviceItem::RefreshChildren(const FRefreshChildrenParams & InParams)
```

Передаёт управление Children.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–29

```
28 Вызывает Children.Reset()
```

<a id="sym-835317"></a>

## FAvaBroadcastOutputDeviceItem::GenerateRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.cpp, строка 31 · function

```
TSharedPtr<SWidget> FAvaBroadcastOutputDeviceItem::GenerateRowWidget()
```

AST · строки 31–35

```
33 Возвращает SNew(STextBlock) .Text(GetDisplayName())
```

<a id="sym-835318"></a>

## FAvaBroadcastOutputDeviceItem::IsValidToDropInChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.cpp, строка 37 · function

```
bool FAvaBroadcastOutputDeviceItem::IsValidToDropInChannel(FName InTargetChannelName)
```

AST · строки 37–45

```
40 Если (UAvaBroadcast::Get().GetChannelType(InTargetChannelName) == EAvaBroadcastChannelType::Preview)
42   Возвращает !FAvaBroadcastMediaOutputInfo::IsRemote(Device.GetServerName())
44 Возвращает true
```

<a id="sym-835319"></a>

## FAvaBroadcastOutputDeviceItem::AddMediaOutputToChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.cpp, строка 47 · function

```
UMediaOutput * FAvaBroadcastOutputDeviceItem::AddMediaOutputToChannel(FName InTargetChannel,const FAvaBroadcastMediaOutputInfo &)
```

AST · строки 47–104

```
49 Если (TSharedPtr<FAvaBroadcastOutputTreeItem> Parent = ParentWeak.Pin())
51   Объявляет — FAvaBroadcastMediaOutputInfo OutputInfo;
52   Записывает в OutputInfo.Guid значение FGuid::NewGuid()
53   Записывает в OutputInfo.ServerName значение Device.GetServerName()
54   Записывает в OutputInfo.DeviceProviderName значение Device.GetDeviceProviderName()
55   Записывает в OutputInfo.DeviceName значение Device.GetDevice().DeviceName
57   Объявляет — UMediaOutput* const MediaOutput = Parent->AddMediaOutputToChannel(InTargetChannel, OutputInfo);
59   Если (MediaOutput)
61     Объявляет — const UClass* const MediaOutputClass = MediaOutput->GetClass();
62     Объявляет — const IMediaIOCoreDeviceProvider* const DeviceProvider = IMediaIOCoreModule::Get().GetDeviceProvider(Device.GetDeviceProviderName());
64     Если (DeviceProvider)
66       Объявляет — FStructProperty* const Property = FindFProperty<FStructProperty>(MediaOutputClass, TEXT("OutputConfiguration"));
67       Если (Property && Property->Struct->IsChildOf(FMediaIOOutputConfiguration::StaticStruct()))
69         Если (FMediaIOOutputConfiguration* const OutputConfig = Property->ContainerPtrToValuePtr<FMediaIOOutputConfiguration>(MediaOutput))
76           Записывает в *OutputConfig значение DeviceProvider->GetDefaultOutputConfiguration()
77           Записывает в OutputConfig->MediaConfiguration.MediaConnection.Device значение Device.GetDevice()
81           Объявляет — TArray<FMediaIOOutputConfiguration> OutputConfigs = DeviceProvider->GetOutputConfigurations();
85           Перебор — for (const FMediaIOOutputConfiguration& Config : OutputConfigs)
87             Если (Config.MediaConfiguration.MediaConnection.Device.DeviceName == Device.GetDevice().DeviceName)
89               Записывает в *OutputConfig значение Config
90               Выходит из ближайшего цикла или switch — break;
93           Ветка препроцессора — #if WITH_EDITOR
94             Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet);
95             Вызывает MediaOutput->PostEditChangeProperty(PropertyChangedEvent)
101   Возвращает MediaOutput
103 Возвращает nullptr
```

<a id="sym-835320"></a>

## FAvaBroadcastOutputDeviceItem::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.h, строка 13 · prototype

```
FAvaBroadcastOutputDeviceItem::UE_AVA_INHERITS_WITH_SUPER(FAvaBroadcastOutputDeviceItem,FAvaBroadcastOutputTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-835321"></a>

## FAvaBroadcastOutputDeviceItem::FAvaBroadcastOutputDeviceItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.h, строка 15 · function

```
FAvaBroadcastOutputDeviceItem::FAvaBroadcastOutputDeviceItem(const TSharedPtr<FAvaBroadcastOutputTreeItem> & InParent,const FAvaBroadcastDevice & InDevice)
```

AST · строки 15–19

```
16 Инициализирует — : Super(InParent) , Device(InDevice)
18 Пустое тело функции.
```

<a id="sym-835322"></a>

## FAvaBroadcastOutputDeviceItem::GetDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.h, строка 21 · function

```
const FAvaBroadcastDevice & FAvaBroadcastOutputDeviceItem::GetDevice() const
```

Границы Ctags · строки 21–24

```
23 Возвращает Device
```

<a id="sym-835323"></a>

## FAvaBroadcastOutputDeviceItem::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.h, строка 27 · prototype

```
FText FAvaBroadcastOutputDeviceItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835314)

Комментарий исходника

```
~ Begin IAvaBroadcastOutputTreeItem
```

<a id="sym-835324"></a>

## FAvaBroadcastOutputDeviceItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.h, строка 28 · prototype

```
const FSlateBrush * FAvaBroadcastOutputDeviceItem::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835315)

<a id="sym-835325"></a>

## FAvaBroadcastOutputDeviceItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.h, строка 29 · prototype

```
void FAvaBroadcastOutputDeviceItem::RefreshChildren(const FRefreshChildrenParams & InParams)
```

[Разбор связанной реализации](symbols-0836.md#sym-835316)

<a id="sym-835326"></a>

## FAvaBroadcastOutputDeviceItem::GenerateRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.h, строка 30 · prototype

```
TSharedPtr<SWidget> FAvaBroadcastOutputDeviceItem::GenerateRowWidget()
```

[Разбор связанной реализации](symbols-0836.md#sym-835317)

<a id="sym-835327"></a>

## FAvaBroadcastOutputDeviceItem::IsValidToDropInChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.h, строка 31 · prototype

```
bool FAvaBroadcastOutputDeviceItem::IsValidToDropInChannel(FName InTargetChannelName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835318)

<a id="sym-835328"></a>

## FAvaBroadcastOutputDeviceItem::AddMediaOutputToChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputDeviceItem.h, строка 32 · prototype

```
UMediaOutput * FAvaBroadcastOutputDeviceItem::AddMediaOutputToChannel(FName InTargetChannel,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835319)

<a id="sym-835329"></a>

## FAvaBroadcastOutputRootItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.cpp, строка 12 · function

```
void FAvaBroadcastOutputRootItem::RefreshChildren(const FRefreshChildrenParams & InParams)
```

AST · строки 12–71

```
14 Объявляет — const IAvaBroadcastDeviceProviderProxyManager& DeviceProviderProxyManager = IAvaMediaModule::Get().GetDeviceProviderProxyManager();
16 Объявляет — const TSet<FString> CurrentServers = DeviceProviderProxyManager.GetServerNames();
18 Объявляет — TSet<FString> SeenServerNames;
19 Вызывает SeenServerNames.Reserve(CurrentServers.Num())
22 Объявляет — const TSharedPtr<FAvaBroadcastOutputServerItem> OutputLocalServerItem = MakeShared<FAvaBroadcastOutputServerItem>(DeviceProviderProxyManager.GetLocalServerName(), nullptr);
23 Вызывает Children.Add(OutputLocalServerItem)
26 Цикл — for (TArray<FAvaOutputTreeItemPtr>::TIterator ItemIt = Children.CreateIterator(); ItemIt; ++ItemIt)
28   Объявляет — FAvaOutputTreeItemPtr Item(*ItemIt);
31   Если (Item == OutputLocalServerItem)
33     Переходит к следующей итерации — continue;
37   Если (!Item.IsValid() || !Item->IsA<FAvaBroadcastOutputServerItem>())
39     Вызывает ItemIt.RemoveCurrent()
40     Переходит к следующей итерации — continue;
43   Объявляет — const TSharedPtr<FAvaBroadcastOutputServerItem> OutputServerItem = StaticCastSharedPtr<FAvaBroadcastOutputServerItem>(Item);
44   Объявляет — const FString UnderlyingServerName = OutputServerItem->GetServerName();
46   Если (!UnderlyingServerName.IsEmpty() && CurrentServers.Contains(UnderlyingServerName))
48     Вызывает SeenServerNames.Add(UnderlyingServerName)
50   Иначе
53     Вызывает ItemIt.RemoveCurrent()
59 Объявляет — TSet<FString> NewServers = CurrentServers.Difference(SeenServerNames);
60 Вызывает Children.Reserve(Children.Num() + NewServers.Num())
62 Перебор — for (const FString& ServerName : NewServers)
64   Если (const TSharedPtr<const FAvaBroadcastDeviceProviderDataList> ServerDeviceProviderDataList = DeviceProviderProxyManager.GetDeviceProviderDataListForServer(ServerName))
66     Объявляет — TSharedPtr<FAvaBroadcastOutputServerItem> OutputServerItem = MakeShared<FAvaBroadcastOutputServerItem>(ServerName, ServerDeviceProviderDataList);
67     Вызывает Children.Add(OutputServerItem)
```

<a id="sym-835330"></a>

## FAvaBroadcastOutputRootItem::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.cpp, строка 73 · function

```
FText FAvaBroadcastOutputRootItem::GetDisplayName() const
```

AST · строки 73–78

```
76 Вызывает check(0)
77 Возвращает FText::GetEmpty()
```

<a id="sym-835331"></a>

## FAvaBroadcastOutputRootItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.cpp, строка 80 · function

```
const FSlateBrush * FAvaBroadcastOutputRootItem::GetIconBrush() const
```

AST · строки 80–84

```
82 Вызывает check(0)
83 Возвращает nullptr
```

<a id="sym-835332"></a>

## FAvaBroadcastOutputRootItem::GenerateRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.cpp, строка 86 · function

```
TSharedPtr<SWidget> FAvaBroadcastOutputRootItem::GenerateRowWidget()
```

AST · строки 86–91

```
89 Вызывает check(0)
90 Возвращает nullptr
```

<a id="sym-835333"></a>

## FAvaBroadcastOutputRootItem::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.cpp, строка 93 · function

```
FReply FAvaBroadcastOutputRootItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 93–97

```
95 Вызывает check(0)
96 Возвращает FReply::Unhandled()
```

<a id="sym-835334"></a>

## FAvaBroadcastOutputRootItem::AddMediaOutputToChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputRootItem.cpp, строка 99 · function

```
UMediaOutput * FAvaBroadcastOutputRootItem::AddMediaOutputToChannel(FName InTargetChannel,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

AST · строки 99–103

```
101 Вызывает check(0)
102 Возвращает nullptr
```

<a id="sym-835335"></a>

## FAvaBroadcastOutputServerItem::GetServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.cpp, строка 20 · function

```
FString FAvaBroadcastOutputServerItem::GetServerName() const
```

AST · строки 20–23

```
22 Возвращает ServerName
```

<a id="sym-835336"></a>

## FAvaBroadcastOutputServerItem::GetDeviceProviderData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.cpp, строка 25 · function

```
const FAvaBroadcastDeviceProviderData * FAvaBroadcastOutputServerItem::GetDeviceProviderData(FName InDeviceProviderName) const
```

AST · строки 25–41

```
27 Если (!DeviceProviderDataList.IsValid())
29   Возвращает nullptr
32 Перебор — for (const FAvaBroadcastDeviceProviderData& DeviceProviderData : DeviceProviderDataList->DeviceProviders)
34   Если (DeviceProviderData.Name == InDeviceProviderName)
36     Возвращает &DeviceProviderData
40 Возвращает nullptr
```

<a id="sym-835337"></a>

## FAvaBroadcastOutputServerItem::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.cpp, строка 43 · function

```
FText FAvaBroadcastOutputServerItem::GetDisplayName() const
```

Возвращает результат FText::FromString с аргументами ServerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FText::FromString(ServerName)
```

<a id="sym-835338"></a>

## FAvaBroadcastOutputServerItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.cpp, строка 48 · function

```
const FSlateBrush * FAvaBroadcastOutputServerItem::GetIconBrush() const
```

AST · строки 48–51

```
50 Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.Server"))
```

<a id="sym-835339"></a>

## FAvaBroadcastOutputServerItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.cpp, строка 53 · function

```
void FAvaBroadcastOutputServerItem::RefreshChildren(const FRefreshChildrenParams & InParams)
```

AST · строки 53–116

```
55 Если (!IMediaIOCoreModule::IsAvailable())
57   Вызывает Children.Reset()
58   Завершает вызов без значения
63 Объявляет — TSet<UClass*> CurrentOutputClasses;
64 Перебор — for (UClass* const Class : TObjectRange<UClass>())
66   Объявляет — const bool bIsMediaOutputClass = Class->IsChildOf(UMediaOutput::StaticClass()) && Class != UMediaOutput::StaticClass();
67   Объявляет — const bool bHasDeviceProvider = UE::AvaBroadcastOutputUtils::HasDeviceProviderName(Class);
69   Если (bIsMediaOutputClass && (InParams.bShowAllMediaOutputClasses || bHasDeviceProvider))
71     Вызывает CurrentOutputClasses.Add(Class)
75 Объявляет — TSet<UClass*> SeenOutputClasses;
76 Вызывает SeenOutputClasses.Reserve(CurrentOutputClasses.Num())
79 Цикл — for (TArray<FAvaOutputTreeItemPtr>::TIterator ItemIt = Children.CreateIterator(); ItemIt; ++ItemIt)
81   Объявляет — FAvaOutputTreeItemPtr Item(*ItemIt);
84   Если (!Item.IsValid() || !Item->IsA<FAvaBroadcastOutputClassItem>())
86     Вызывает ItemIt.RemoveCurrent()
87     Переходит к следующей итерации — continue;
90   Объявляет — const TSharedPtr<FAvaBroadcastOutputClassItem> OutputClassItem = StaticCastSharedPtr<FAvaBroadcastOutputClassItem>(Item);
91   Объявляет — UClass* const UnderlyingOutputClass = OutputClassItem->GetOutputClass();
93   Если (UnderlyingOutputClass && CurrentOutputClasses.Contains(UnderlyingOutputClass))
95     Вызывает SeenOutputClasses.Add(UnderlyingOutputClass)
97   Иначе
100     Вызывает ItemIt.RemoveCurrent()
106 Объявляет — TSharedPtr<FAvaBroadcastOutputServerItem> This = SharedThis(this);
107 Объявляет — TArray<UClass*> NewOutputClasses = CurrentOutputClasses.Difference(SeenOutputClasses).Array();
108 Вызывает Children.Reserve(Children.Num() + NewOutputClasses.Num())
110 Перебор — for (UClass* const NewOutputClass : NewOutputClasses)
112   Объявляет — TSharedPtr<FAvaBroadcastOutputClassItem> OutputClassItem = MakeShared<FAvaBroadcastOutputClassItem>(This, NewOutputClass);
113   Вызывает Children.Add(OutputClassItem)
```

<a id="sym-835340"></a>

## FAvaBroadcastOutputServerItem::GenerateRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.cpp, строка 118 · function

```
TSharedPtr<SWidget> FAvaBroadcastOutputServerItem::GenerateRowWidget()
```

AST · строки 118–121

```
120 Возвращает SNew(SAvaBroadcastOutputTreeItem, SharedThis(this))
```

<a id="sym-835341"></a>

## FAvaBroadcastOutputServerItem::AddMediaOutputToChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.cpp, строка 123 · function

```
UMediaOutput * FAvaBroadcastOutputServerItem::AddMediaOutputToChannel(FName InTargetChannel,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 123–126

```
125 Возвращает nullptr
```

<a id="sym-835342"></a>

## FAvaBroadcastOutputServerItem::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.h, строка 13 · prototype

```
FAvaBroadcastOutputServerItem::UE_AVA_INHERITS_WITH_SUPER(FAvaBroadcastOutputServerItem,FAvaBroadcastOutputTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-835343"></a>

## FAvaBroadcastOutputServerItem::FAvaBroadcastOutputServerItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.h, строка 15 · function

```
FAvaBroadcastOutputServerItem::FAvaBroadcastOutputServerItem(const FString & InServerName,const TSharedPtr<const FAvaBroadcastDeviceProviderDataList> & InDeviceProviderDataList)
```

AST · строки 15–20

```
16 Инициализирует — : Super(nullptr) , ServerName(InServerName) , DeviceProviderDataList(InDeviceProviderDataList)
19 Пустое тело функции.
```

<a id="sym-835344"></a>

## FAvaBroadcastOutputServerItem::GetServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.h, строка 22 · prototype

```
FString FAvaBroadcastOutputServerItem::GetServerName() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835335)

<a id="sym-835345"></a>

## FAvaBroadcastOutputServerItem::GetDeviceProviderData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.h, строка 23 · prototype

```
const FAvaBroadcastDeviceProviderData * FAvaBroadcastOutputServerItem::GetDeviceProviderData(FName InDeviceProviderName) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835336)

<a id="sym-835346"></a>

## FAvaBroadcastOutputServerItem::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.h, строка 26 · prototype

```
FText FAvaBroadcastOutputServerItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835337)

Комментарий исходника

```
~ Begin IAvaBroadcastOutputTreeItem
```

<a id="sym-835347"></a>

## FAvaBroadcastOutputServerItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.h, строка 27 · prototype

```
const FSlateBrush * FAvaBroadcastOutputServerItem::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835338)

<a id="sym-835348"></a>

## FAvaBroadcastOutputServerItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.h, строка 28 · prototype

```
void FAvaBroadcastOutputServerItem::RefreshChildren(const FRefreshChildrenParams & InParams)
```

[Разбор связанной реализации](symbols-0836.md#sym-835339)

<a id="sym-835349"></a>

## FAvaBroadcastOutputServerItem::GenerateRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.h, строка 29 · prototype

```
TSharedPtr<SWidget> FAvaBroadcastOutputServerItem::GenerateRowWidget()
```

[Разбор связанной реализации](symbols-0836.md#sym-835340)

<a id="sym-835350"></a>

## FAvaBroadcastOutputServerItem::IsValidToDropInChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.h, строка 30 · function

```
bool FAvaBroadcastOutputServerItem::IsValidToDropInChannel(FName InTargetChannelName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-835351"></a>

## FAvaBroadcastOutputServerItem::AddMediaOutputToChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputServerItem.h, строка 31 · prototype

```
UMediaOutput * FAvaBroadcastOutputServerItem::AddMediaOutputToChannel(FName InTargetChannel,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835341)

<a id="sym-835352"></a>

## FAvaBroadcastOutputTreeItem::GetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.cpp, строка 7 · function

```
const TWeakPtr<FAvaBroadcastOutputTreeItem> & FAvaBroadcastOutputTreeItem::GetParent() const
```

Границы Ctags · строки 7–10

```
9 Возвращает ParentWeak
```

<a id="sym-835353"></a>

## FAvaBroadcastOutputTreeItem::GetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.cpp, строка 12 · function

```
const TArray<FAvaOutputTreeItemPtr> & FAvaBroadcastOutputTreeItem::GetChildren() const
```

Границы Ctags · строки 12–15

```
14 Возвращает Children
```

<a id="sym-835354"></a>

## FAvaBroadcastOutputTreeItem::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.cpp, строка 17 · function

```
FReply FAvaBroadcastOutputTreeItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 17–27

```
19 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
21   Если (OnCreateDragDropOperationDelegate.IsBound())
23     Возвращает FReply::Handled().BeginDragDrop(OnCreateDragDropOperationDelegate.Execute(SharedThis(this)))
26 Возвращает FReply::Unhandled()
```

<a id="sym-835355"></a>

## FAvaBroadcastOutputTreeItem::RefreshTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputTreeItem.cpp, строка 29 · function

```
void FAvaBroadcastOutputTreeItem::RefreshTree(const FAvaOutputTreeItemPtr & InItem,const FRefreshChildrenParams & InParams)
```

AST · строки 29–43

```
31 Объявляет — TArray<FAvaOutputTreeItemPtr> ItemsRemainingToRefresh;
32 Вызывает ItemsRemainingToRefresh.Add(InItem)
34 Цикл с условием — while (ItemsRemainingToRefresh.Num() > 0)
36   Объявляет — FAvaOutputTreeItemPtr Item = ItemsRemainingToRefresh.Pop();
37   Если (Item.IsValid())
39     Вызывает Item->RefreshChildren(InParams)
40     Вызывает ItemsRemainingToRefresh.Append(Item->GetChildren())
```

<a id="sym-835356"></a>

## UE::AvaBroadcastOutputUtils::GetDeviceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputUtils.cpp, строка 20 · function

```
FString UE::AvaBroadcastOutputUtils::GetDeviceName(const UMediaOutput * InMediaOutput)
```

Границы Ctags · строки 20–43

```
22 Объявляет — const UClass* const MediaOutputClass = InMediaOutput->GetClass();
24 Объявляет — const FStructProperty* const Property = FindFProperty<FStructProperty>(MediaOutputClass, TEXT("OutputConfiguration"));
25 Если (Property && Property->Struct->IsChildOf(FMediaIOOutputConfiguration::StaticStruct()))
27   Объявляет — const FMediaIOOutputConfiguration* const OutputConfig = Property->ContainerPtrToValuePtr<FMediaIOOutputConfiguration>(InMediaOutput);
28   Возвращает OutputConfig->MediaConfiguration.MediaConnection.Device.DeviceName.ToString()
32 Если (const FProperty* const SourceNameProperty = FindFProperty<FProperty>(MediaOutputClass, TEXT("SourceName")))
34   Возвращает *SourceNameProperty->ContainerPtrToValuePtr<FString>(InMediaOutput)
37 Если (const FProperty* const StreamerIdProperty = FindFProperty<FProperty>(MediaOutputClass, TEXT("StreamerId")))
39   Возвращает *StreamerIdProperty->ContainerPtrToValuePtr<FString>(InMediaOutput)
42 Возвращает TEXT("")
```

<a id="sym-835357"></a>

## UE::AvaBroadcastOutputUtils::HasDeviceProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputUtils.cpp, строка 45 · function

```
bool UE::AvaBroadcastOutputUtils::HasDeviceProviderName(const UClass * InMediaOutputClass)
```

Границы Ctags · строки 45–54

```
47 Ветка препроцессора — #if WITH_EDITORONLY_DATA
48   Возвращает IsValid(InMediaOutputClass) && InMediaOutputClass->IsChildOf(UMediaOutput::StaticClass()) && InMediaOutputClass->HasMetaData(Private::NAME_MediaIOCustomLayout)
51   Ветка препроцессора — #else
52     Возвращает FAvaBroadcastDeviceProviderRegistry::Get().HasDeviceProviderName(InMediaOutputClass)
```

<a id="sym-835358"></a>

## UE::AvaBroadcastOutputUtils::GetDeviceProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputUtils.cpp, строка 56 · function

```
FName UE::AvaBroadcastOutputUtils::GetDeviceProviderName(const UClass * InMediaOutputClass)
```

Границы Ctags · строки 56–67

```
58 Ветка препроцессора — #if WITH_EDITORONLY_DATA
59   Если (HasDeviceProviderName(InMediaOutputClass))
61     Возвращает FName(InMediaOutputClass->GetMetaData(Private::NAME_MediaIOCustomLayout))
63   Возвращает FName()
64   Ветка препроцессора — #else
65     Возвращает FAvaBroadcastDeviceProviderRegistry::Get().GetDeviceProviderName(InMediaOutputClass)
```

<a id="sym-835359"></a>

## UE::AvaBroadcastOutputUtils::GetDeviceProviderName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputUtils.cpp, строка 69 · function

```
FName UE::AvaBroadcastOutputUtils::GetDeviceProviderName(const UMediaOutput * InMediaOutput)
```

Границы Ctags · строки 69–84

```
71 Объявляет — const UClass* const MediaOutputClass = IsValid(InMediaOutput) ? InMediaOutput->GetClass() : nullptr;
72 Если (MediaOutputClass && IsValid(MediaOutputClass))
74   Ветка препроцессора — #if WITH_EDITORONLY_DATA
75     Если (MediaOutputClass->HasMetaData(Private::NAME_MediaIOCustomLayout))
77       Возвращает FName(MediaOutputClass->GetMetaData(Private::NAME_MediaIOCustomLayout))
79     Ветка препроцессора — #else
80       Возвращает FAvaBroadcastDeviceProviderRegistry::Get().GetDeviceProviderName(MediaOutputClass)
83 Возвращает FName()
```

<a id="sym-835360"></a>

## UE::AvaBroadcastOutputUtils::IsGameViewportOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputUtils.cpp, строка 86 · function

```
bool UE::AvaBroadcastOutputUtils::IsGameViewportOutput(const UMediaOutput * InMediaOutput)
```

Границы Ctags · строки 86–89

```
88 Возвращает InMediaOutput->IsA<UAvaGameViewportMediaOutput>()
```

<a id="sym-835361"></a>

## UE::AvaBroadcastOutputUtils::CreateMediaOutputData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputUtils.cpp, строка 91 · function

```
FAvaBroadcastOutputData UE::AvaBroadcastOutputUtils::CreateMediaOutputData(UMediaOutput * InMediaOutput)
```

Границы Ctags · строки 91–105

```
93 Объявляет — FAvaBroadcastOutputData MediaOutputData;
94 Записывает в MediaOutputData.MediaOutputClass значение InMediaOutput->GetClass()
96 Объявляет — TArray<uint8> SerializedData;
97 Объявляет — FMemoryWriter MemoryWriter(SerializedData, true);
98 Объявляет — FObjectAndNameAsStringProxyArchive ObjectWriter = FObjectAndNameAsStringProxyArchive(MemoryWriter, false);
99 Вызывает InMediaOutput->Serialize(ObjectWriter)
101 Записывает в MediaOutputData.SerializedData значение MoveTemp(SerializedData)
102 Записывает в MediaOutputData.ObjectFlags значение InMediaOutput->GetFlags()
104 Возвращает MediaOutputData
```

<a id="sym-835362"></a>

## UE::AvaBroadcastOutputUtils::CreateMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastOutputUtils.cpp, строка 107 · function

```
UMediaOutput * UE::AvaBroadcastOutputUtils::CreateMediaOutput(const FAvaBroadcastOutputData & InMediaOutputData,UObject * InOuter)
```

Границы Ctags · строки 107–125

```
109 Объявляет — UClass* const MediaOutputClass = InMediaOutputData.MediaOutputClass.LoadSynchronous();
110 Объявляет — UMediaOutput* MediaOutput = nullptr;
111 Если (MediaOutputClass)
113   Записывает в MediaOutput значение NewObject<UMediaOutput>( InOuter , MediaOutputClass , NAME_None , InMediaOutputData.GetObjectFlags())
119   Объявляет — FMemoryReader MemoryReader(InMediaOutputData.SerializedData, true);
120   Объявляет — FObjectAndNameAsStringProxyArchive ObjectReader = FObjectAndNameAsStringProxyArchive(MemoryReader, false);
121   Вызывает MediaOutput->Serialize(ObjectReader)
122   Вызывает MediaOutput->PostLoad()
124 Возвращает MediaOutput
```

<a id="sym-835363"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaBroadcastRenderTargetMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-835364"></a>

## UAvaBroadcastRenderTargetMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.cpp, строка 15 · function

```
void UAvaBroadcastRenderTargetMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

AST · строки 15–57

```
17 Объявляет — FScopeLock ScopeLock(&RenderTargetCriticalSection);
19 Если (!RenderTarget || !RenderTarget->GetRenderTargetResource())
21   Завершает вызов без значения
24 Объявляет — const FTextureRHIRef RenderTargetRHIRef = RenderTarget->GetRenderTargetResource()->GetRenderTargetTexture();
26 Если (RenderTargetRHIRef.IsValid())
29   Объявляет — constexpr bool bSRGBToLinear = true;
31   Объявляет — float Gamma = 1.0f;
33   Если (const FTextureRenderTarget2DResource* Resource = static_cast<FTextureRenderTarget2DResource*>(RenderTarget->GetResource()))
40     Объявляет — const bool bBackupLinearGamma = RenderTarget->bForceLinearGamma;
41     Объявляет — const float BackupTargetGamma = RenderTarget->TargetGamma;
42     Записывает в RenderTarget->bForceLinearGamma значение false
43     Если (UE::AvaMediaRenderTargetUtils::IsFloatFormat(RenderTarget))
45       Записывает в RenderTarget->TargetGamma значение GEngine ? GEngine->GetDisplayGamma() : 2.2f
49     Записывает в Gamma значение Resource ? Resource->GetDisplayGamma()/2.2f : 1.0f
50     Записывает в RenderTarget->bForceLinearGamma значение bBackupLinearGamma
51     Записывает в RenderTarget->TargetGamma значение BackupTargetGamma
55   Вызывает UE::AvaBroadcastRenderTargetMediaUtils::ConvertTextureRGBGamma(RHICmdList, InTexture, RenderTargetRHIRef, bSRGBToLinear, Gamma)
```

<a id="sym-835365"></a>

## UAvaBroadcastRenderTargetMediaCapture::InitializeCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.cpp, строка 59 · function

```
bool UAvaBroadcastRenderTargetMediaCapture::InitializeCapture()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-835366"></a>

## UAvaBroadcastRenderTargetMediaCapture::PostInitializeCaptureViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.cpp, строка 64 · function

```
bool UAvaBroadcastRenderTargetMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

AST · строки 64–78

```
66 Объявляет — bool bSuccess = false;
67 Объявляет — const FTextureRHIRef& BackBuffer = InSceneViewport->GetRenderTargetTexture();
68 Если (BackBuffer.IsValid())
70   Объявляет — const FRHITextureDesc& Desc = BackBuffer->GetDesc();
71   Записывает в bSuccess значение StartNewCapture(Desc.Extent, Desc.Format)
73 Иначе
75   Вызывает UE_LOGF(LogAvaBroadcastRenderTargetMedia, Error, "Can't start capture of a scene viewport with no back buffer.")
77 Возвращает bSuccess
```

<a id="sym-835367"></a>

## UAvaBroadcastRenderTargetMediaCapture::PostInitializeCaptureRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.cpp, строка 80 · function

```
bool UAvaBroadcastRenderTargetMediaCapture::PostInitializeCaptureRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 80–83

```
82 Возвращает StartNewCapture(FIntPoint(InRenderTarget->SizeX, InRenderTarget->SizeY), InRenderTarget->GetFormat())
```

<a id="sym-835368"></a>

## UAvaBroadcastRenderTargetMediaCapture::PostInitializeCaptureRHIResource

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.cpp, строка 85 · function

```
bool UAvaBroadcastRenderTargetMediaCapture::PostInitializeCaptureRHIResource(const FRHICaptureResourceDescription & InResourceDescription)
```

Возвращает результат StartNewCapture с аргументами InResourceDescription.ResourceSize, InResourceDescription.PixelFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает StartNewCapture(InResourceDescription.ResourceSize, InResourceDescription.PixelFormat)
```

<a id="sym-835369"></a>

## UAvaBroadcastRenderTargetMediaCapture::StopCaptureImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.cpp, строка 90 · function

```
void UAvaBroadcastRenderTargetMediaCapture::StopCaptureImpl(bool)
```

AST · строки 90–93

```
92 Вызывает TRACE_BOOKMARK(TEXT("UAvaBroadcastRenderTargetMediaCapture::StopCapture"))
```

<a id="sym-835370"></a>

## UAvaBroadcastRenderTargetMediaCapture::StartNewCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.cpp, строка 95 · function

```
bool UAvaBroadcastRenderTargetMediaCapture::StartNewCapture(const FIntPoint & InSourceTargetSize,EPixelFormat InSourceTargetFormat)
```

AST · строки 95–124

```
97 Вызывает TRACE_BOOKMARK(TEXT("UAvaBroadcastRenderTargetMediaCapture::StartNewCapture"))
99 Объявляет — FScopeLock ScopeLock(&RenderTargetCriticalSection);
101 Записывает в RenderTarget значение nullptr
103 Объявляет — const UAvaBroadcastRenderTargetMediaOutput* AvaRenderTargetMediaOutput = CastChecked<UAvaBroadcastRenderTargetMediaOutput>(MediaOutput);
104 Если (AvaRenderTargetMediaOutput)
106   Записывает в RenderTarget значение AvaRenderTargetMediaOutput->RenderTarget.LoadSynchronous()
107   Если (RenderTarget)
109     Вызывает SetState(EMediaCaptureState::Capturing)
110     Возвращает true
112   Иначе
114     Вызывает UE_LOGF(LogAvaBroadcastRenderTargetMedia, Error, "Missing render target object: \"%ls\".", *AvaRenderTargetMediaOutput->RenderTarget.ToString())
117 Иначе
119   Вызывает UE_LOGF(LogAvaBroadcastRenderTargetMedia, Error, "Internal Error: Media Capture's associated Media Output is not of type \"UAvaBroadcastRenderTargetMediaOutput\".")
122 Вызывает SetState(EMediaCaptureState::Error)
123 Возвращает false
```

<a id="sym-835371"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaBroadcastRenderTargetMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-835372"></a>

## UAvaBroadcastRenderTargetMediaCapture::ShouldCaptureRHIResource

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.h, строка 17 · function

```
bool UAvaBroadcastRenderTargetMediaCapture::ShouldCaptureRHIResource() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-835373"></a>

## UAvaBroadcastRenderTargetMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.h, строка 18 · prototype

```
void UAvaBroadcastRenderTargetMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

[Разбор связанной реализации](symbols-0836.md#sym-835364)

<a id="sym-835374"></a>

## UAvaBroadcastRenderTargetMediaCapture::InitializeCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.h, строка 20 · prototype

```
bool UAvaBroadcastRenderTargetMediaCapture::InitializeCapture()
```

[Разбор связанной реализации](symbols-0836.md#sym-835365)

<a id="sym-835375"></a>

## UAvaBroadcastRenderTargetMediaCapture::PostInitializeCaptureViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.h, строка 21 · prototype

```
bool UAvaBroadcastRenderTargetMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

[Разбор связанной реализации](symbols-0836.md#sym-835366)

<a id="sym-835376"></a>

## UAvaBroadcastRenderTargetMediaCapture::PostInitializeCaptureRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.h, строка 22 · prototype

```
bool UAvaBroadcastRenderTargetMediaCapture::PostInitializeCaptureRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0836.md#sym-835367)

<a id="sym-835377"></a>

## UAvaBroadcastRenderTargetMediaCapture::PostInitializeCaptureRHIResource

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.h, строка 23 · prototype

```
bool UAvaBroadcastRenderTargetMediaCapture::PostInitializeCaptureRHIResource(const FRHICaptureResourceDescription & InResourceDescription)
```

[Разбор связанной реализации](symbols-0836.md#sym-835368)

<a id="sym-835378"></a>

## UAvaBroadcastRenderTargetMediaCapture::StopCaptureImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.h, строка 24 · prototype

```
void UAvaBroadcastRenderTargetMediaCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

[Разбор связанной реализации](symbols-0836.md#sym-835369)

<a id="sym-835379"></a>

## UAvaBroadcastRenderTargetMediaCapture::StartNewCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaCapture.h, строка 30 · prototype

```
bool UAvaBroadcastRenderTargetMediaCapture::StartNewCapture(const FIntPoint & InSourceTargetSize,EPixelFormat InSourceTargetFormat)
```

[Разбор связанной реализации](symbols-0836.md#sym-835370)

<a id="sym-835380"></a>

## UAvaBroadcastRenderTargetMediaOutput::Validate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaOutput.cpp, строка 8 · function

```
bool UAvaBroadcastRenderTargetMediaOutput::Validate(FString & OutFailureReason) const
```

AST · строки 8–22

```
10 Если (!Super::Validate(OutFailureReason))
12   Возвращает false
15 Объявляет — const UTextureRenderTarget2D* LoadedRenderTarget = RenderTarget.LoadSynchronous();
16 Если (!LoadedRenderTarget)
18   Записывает в OutFailureReason значение FString::Printf(TEXT("Missing render target object: \"%s\"."), *RenderTarget.ToString())
19   Возвращает false
21 Возвращает true
```

<a id="sym-835381"></a>

## UAvaBroadcastRenderTargetMediaOutput::GetRequestedSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaOutput.cpp, строка 24 · function

```
FIntPoint UAvaBroadcastRenderTargetMediaOutput::GetRequestedSize() const
```

AST · строки 24–28

```
26 Объявляет — const UTextureRenderTarget2D* LoadedRenderTarget = RenderTarget.LoadSynchronous();
27 Возвращает (LoadedRenderTarget) ? FIntPoint(LoadedRenderTarget->SizeX, LoadedRenderTarget->SizeY) : RequestCaptureSourceSize
```

<a id="sym-835382"></a>

## UAvaBroadcastRenderTargetMediaOutput::GetRequestedPixelFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaOutput.cpp, строка 31 · function

```
EPixelFormat UAvaBroadcastRenderTargetMediaOutput::GetRequestedPixelFormat() const
```

AST · строки 31–35

```
33 Объявляет — const UTextureRenderTarget2D* LoadedRenderTarget = RenderTarget.LoadSynchronous();
34 Возвращает (LoadedRenderTarget) ? LoadedRenderTarget->GetFormat() : EPixelFormat::PF_Unknown
```

<a id="sym-835383"></a>

## UAvaBroadcastRenderTargetMediaOutput::GetConversionOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaOutput.cpp, строка 37 · function

```
EMediaCaptureConversionOperation UAvaBroadcastRenderTargetMediaOutput::GetConversionOperation(EMediaCaptureSourceType) const
```

Выбирает возвращаемое выражение по условию bInvertKeyOutput. При истинном условии вычисляется EMediaCaptureConversionOperation::INVERT_ALPHA, при ложном — EMediaCaptureConversionOperation::NONE.

AST · строки 37–40

```
39 Возвращает bInvertKeyOutput ? EMediaCaptureConversionOperation::INVERT_ALPHA : EMediaCaptureConversionOperation::NONE
```

<a id="sym-835384"></a>

## UAvaBroadcastRenderTargetMediaOutput::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaOutput.cpp, строка 43 · function

```
void UAvaBroadcastRenderTargetMediaOutput::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 43–55

```
46 Записывает в SourceName значение RenderTarget.GetAssetName()
49 Если (SourceName.IsEmpty())
51   Записывает в SourceName значение GetFName().ToString()
54 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-835385"></a>

## UAvaBroadcastRenderTargetMediaOutput::CreateMediaCaptureImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaOutput.cpp, строка 58 · function

```
UMediaCapture * UAvaBroadcastRenderTargetMediaOutput::CreateMediaCaptureImpl()
```

AST · строки 58–67

```
60 Объявляет — UMediaCapture* Result = NewObject<UAvaBroadcastRenderTargetMediaCapture>();
61 Если (Result)
63   Вызывает UE_LOGF(LogAvaBroadcastRenderTargetMedia, Log, "Created Motion Design Render Target Media Capture")
64   Вызывает Result->SetMediaOutput(this)
66 Возвращает Result
```

<a id="sym-835386"></a>

## UAvaBroadcastRenderTargetMediaOutput::Validate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaOutput.h, строка 40 · prototype

```
bool UAvaBroadcastRenderTargetMediaOutput::Validate(FString & FailureReason) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835380)

<a id="sym-835387"></a>

## UAvaBroadcastRenderTargetMediaOutput::GetRequestedSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaOutput.h, строка 41 · prototype

```
FIntPoint UAvaBroadcastRenderTargetMediaOutput::GetRequestedSize() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835381)

<a id="sym-835388"></a>

## UAvaBroadcastRenderTargetMediaOutput::GetRequestedPixelFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaOutput.h, строка 42 · prototype

```
EPixelFormat UAvaBroadcastRenderTargetMediaOutput::GetRequestedPixelFormat() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835382)

<a id="sym-835389"></a>

## UAvaBroadcastRenderTargetMediaOutput::GetConversionOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaOutput.h, строка 43 · prototype

```
EMediaCaptureConversionOperation UAvaBroadcastRenderTargetMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835383)

<a id="sym-835390"></a>

## UAvaBroadcastRenderTargetMediaOutput::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaOutput.h, строка 46 · prototype

```
void UAvaBroadcastRenderTargetMediaOutput::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0836.md#sym-835384)

<a id="sym-835391"></a>

## UAvaBroadcastRenderTargetMediaOutput::CreateMediaCaptureImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaOutput.h, строка 50 · prototype

```
UMediaCapture * UAvaBroadcastRenderTargetMediaOutput::CreateMediaCaptureImpl()
```

[Разбор связанной реализации](symbols-0836.md#sym-835385)

<a id="sym-835392"></a>

## UE::AvaBroadcastRenderTargetMediaUtils::ClearRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaUtils.cpp, строка 15 · function

```
void UE::AvaBroadcastRenderTargetMediaUtils::ClearRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

Границы Ctags · строки 15–27

```
17 Объявляет — FLinearColor ClearColor = InRenderTarget->ClearColor;
18 Объявляет — FTextureRenderTargetResource* RenderTargetResource = InRenderTarget->GameThread_GetRenderTargetResource();
19 Вызывает ENQUEUE_RENDER_COMMAND(FAvaClearRenderTarget)( [RenderTargetResource, ClearColor, RenderTargetName = InRenderTarget->GetName()](FRHICommandListImmediate& RHICmdList) { FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("ClearRenderTarget(%s)", *RenderTargetName)); const FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(RenderTargetResource->TextureRHI, *RenderTargetName)); AddClearRenderTargetPass(GraphBuilder, OutputTexture, ClearColor); GraphBuilder.Execute(); })
```

<a id="sym-835393"></a>

## UE::AvaBroadcastRenderTargetMediaUtils::ClearRenderTarget::__anon71372b7a0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaUtils.cpp, строка 21 · function

```
UE::AvaBroadcastRenderTargetMediaUtils::ClearRenderTarget::__anon71372b7a0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 21–26

```
20 Захват лямбды — [RenderTargetResource, ClearColor, RenderTargetName = InRenderTarget->GetName()]
22 Объявляет — FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("ClearRenderTarget(%s)", *RenderTargetName));
23 Объявляет — const FRDGTextureRef OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(RenderTargetResource->TextureRHI, *RenderTargetName));
24 Вызывает AddClearRenderTargetPass(GraphBuilder, OutputTexture, ClearColor)
25 Вызывает GraphBuilder.Execute()
```

<a id="sym-835394"></a>

## UE::AvaBroadcastRenderTargetMediaUtils::CopyTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaUtils.cpp, строка 29 · function

```
void UE::AvaBroadcastRenderTargetMediaUtils::CopyTexture(FRHICommandListImmediate & InRHICmdList,FTextureRHIRef InSourceTexture,FTextureRHIRef InDestTarget)
```

Границы Ctags · строки 29–84

```
31 Если (!InSourceTexture.IsValid() || !InDestTarget.IsValid())
33   Завершает вызов без значения
36 Объявляет — FRDGBuilder GraphBuilder(InRHICmdList);
38 Объявляет — FRDGTexture* InputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InSourceTexture, TEXT("SourceTexture")));
39 Объявляет — FRDGTexture* OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InDestTarget, TEXT("DestTarget")));
40 Объявляет — const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
42 Если (InputTexture->Desc.Format == OutputTexture->Desc.Format && InputTexture->Desc.Extent.X == OutputTexture->Desc.Extent.X && InputTexture->Desc.Extent.Y == OutputTexture->Desc.Extent.Y)
49   Вызывает AddDrawTexturePass(GraphBuilder, GlobalShaderMap, InputTexture, OutputTexture, FRDGDrawTextureInfo())
51 Иначе
55   Объявляет — const FScreenPassTextureViewport InputViewport(InputTexture);
56   Объявляет — const FScreenPassTextureViewport OutputViewport(OutputTexture);
58   Объявляет — const TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
61   Объявляет — constexpr int32 ConversionOperation = 0;
62   Объявляет — FModifyAlphaSwizzleRgbaPS::FPermutationDomain PermutationVector;
63   Вызывает PermutationVector.Set<FModifyAlphaSwizzleRgbaPS::FConversionOp>(ConversionOperation)
66   Объявляет — const FIntRect ViewRect(FIntPoint(0, 0), InputTexture->Desc.Extent);
69   Объявляет — const FSceneViewFamily ViewFamily(FSceneViewFamily::ConstructionValues(nullptr, nullptr, FEngineShowFlags(ESFIM_Game)) .SetTime(FGameTime()));
71   Объявляет — FSceneViewInitOptions ViewInitOptions;
72   Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
73   Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
74   Записывает в ViewInitOptions.ViewOrigin значение FVector::ZeroVector
75   Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
76   Записывает в ViewInitOptions.ProjectionMatrix значение FMatrix::Identity
77   Объявляет — FSceneView ViewInfo(ViewInitOptions);
79   Объявляет — const TShaderMapRef<FModifyAlphaSwizzleRgbaPS> PixelShader(GlobalShaderMap, PermutationVector);
80   Объявляет — FModifyAlphaSwizzleRgbaPS::FParameters* Parameters = PixelShader->AllocateAndSetParameters(GraphBuilder, InputTexture, OutputTexture);
81   Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("AvaRenderTargetMediaSwizzle"), ViewInfo, OutputViewport, InputViewport, VertexShader, PixelShader, Parameters)
83 Вызывает GraphBuilder.Execute()
```

<a id="sym-835395"></a>

## UE::AvaBroadcastRenderTargetMediaUtils::Private::FAvaRGBGammaConvertPS::DECLARE_SHADER_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaUtils.cpp, строка 90 · prototype

```
UE::AvaBroadcastRenderTargetMediaUtils::Private::FAvaRGBGammaConvertPS::DECLARE_SHADER_TYPE(FAvaRGBGammaConvertPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-835396"></a>

## UE::AvaBroadcastRenderTargetMediaUtils::Private::FAvaRGBGammaConvertPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaUtils.cpp, строка 91 · prototype

```
UE::AvaBroadcastRenderTargetMediaUtils::Private::FAvaRGBGammaConvertPS::SHADER_USE_PARAMETER_STRUCT(FAvaRGBGammaConvertPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-835397"></a>

## UE::AvaBroadcastRenderTargetMediaUtils::Private::FAvaRGBGammaConvertPS::ShouldCompilePermutation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaUtils.cpp, строка 102 · function

```
bool UE::AvaBroadcastRenderTargetMediaUtils::Private::FAvaRGBGammaConvertPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & InParameters)
```

Возвращает результат IsFeatureLevelSupported с аргументами InParameters.Platform, ERHIFeatureLevel::ES3_1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает IsFeatureLevelSupported(InParameters.Platform, ERHIFeatureLevel::ES3_1)
```

<a id="sym-835398"></a>

## UE::AvaBroadcastRenderTargetMediaUtils::Private::FAvaRGBGammaConvertPS::AllocateAndSetParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaUtils.cpp, строка 107 · function

```
FParameters * UE::AvaBroadcastRenderTargetMediaUtils::Private::FAvaRGBGammaConvertPS::AllocateAndSetParameters(FRDGBuilder & InGraphBuilder,FRDGTextureRef InRGBATexture,bool bInSrgbToLinear,float InGamma,FRDGTextureRef InOutputTexture)
```

AST · строки 107–116

```
109 Объявляет — FParameters* Parameters = InGraphBuilder.AllocParameters<FParameters>();
110 Записывает в Parameters->InputTexture значение InRGBATexture
111 Записывает в Parameters->InputSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
112 Записывает в Parameters->SrgbToLinear значение bInSrgbToLinear ? 1 : 0
113 Записывает в Parameters->Gamma значение InGamma
114 Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding{ InOutputTexture, ERenderTargetLoadAction::ENoAction }
115 Возвращает Parameters
```

<a id="sym-835399"></a>

## UE::AvaBroadcastRenderTargetMediaUtils::ConvertTextureRGBGamma

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaBroadcastRenderTargetMediaUtils.cpp, строка 123 · function

```
void UE::AvaBroadcastRenderTargetMediaUtils::ConvertTextureRGBGamma(FRHICommandListImmediate & InRHICmdList,FTextureRHIRef InSourceTexture,FTextureRHIRef InDestTarget,bool bInSrgbToLinear,float InGamma)
```

Границы Ctags · строки 123–157

```
125 Объявляет — FRDGBuilder GraphBuilder(InRHICmdList);
127 Объявляет — FRDGTexture* InputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InSourceTexture, TEXT("SourceTexture")));
128 Объявляет — FRDGTexture* OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InDestTarget, TEXT("DestTarget")));
129 Объявляет — const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
133 Объявляет — const FScreenPassTextureViewport InputViewport(InputTexture);
134 Объявляет — const FScreenPassTextureViewport OutputViewport(OutputTexture);
136 Объявляет — const TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
139 Объявляет — const FIntRect ViewRect(FIntPoint(0, 0), InputTexture->Desc.Extent);
142 Объявляет — const FSceneViewFamily ViewFamily(FSceneViewFamily::ConstructionValues(nullptr, nullptr, FEngineShowFlags(ESFIM_Game)) .SetTime(FGameTime()));
144 Объявляет — FSceneViewInitOptions ViewInitOptions;
145 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
146 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
147 Записывает в ViewInitOptions.ViewOrigin значение FVector::ZeroVector
148 Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
149 Записывает в ViewInitOptions.ProjectionMatrix значение FMatrix::Identity
150 Объявляет — FSceneView ViewInfo(ViewInitOptions);
152 Объявляет — const TShaderMapRef<Private::FAvaRGBGammaConvertPS> PixelShader(GlobalShaderMap);
153 Объявляет — Private::FAvaRGBGammaConvertPS::FParameters* Parameters = PixelShader->AllocateAndSetParameters(GraphBuilder, InputTexture, bInSrgbToLinear, InGamma, OutputTexture);
154 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("ConvertTextureRGBGamma"), ViewInfo, OutputViewport, InputViewport, VertexShader, PixelShader, Parameters)
156 Вызывает GraphBuilder.Execute()
```

<a id="sym-835400"></a>

## UAvaGameViewportMediaCapture::InitializeCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaCapture.cpp, строка 10 · function

```
bool UAvaGameViewportMediaCapture::InitializeCapture()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 10–13

```
12 Возвращает true
```

<a id="sym-835401"></a>

## UAvaGameViewportMediaCapture::PostInitializeCaptureViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaCapture.cpp, строка 15 · function

```
bool UAvaGameViewportMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

AST · строки 15–19

```
17 Вызывает SetState(EMediaCaptureState::Capturing)
18 Возвращает true
```

<a id="sym-835402"></a>

## UAvaGameViewportMediaCapture::PostInitializeCaptureRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaCapture.cpp, строка 21 · function

```
bool UAvaGameViewportMediaCapture::PostInitializeCaptureRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 21–25

```
23 Вызывает SetState(EMediaCaptureState::Capturing)
24 Возвращает true
```

<a id="sym-835403"></a>

## UAvaGameViewportMediaCapture::ShouldCaptureRHIResource

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaCapture.h, строка 17 · function

```
bool UAvaGameViewportMediaCapture::ShouldCaptureRHIResource() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-835404"></a>

## UAvaGameViewportMediaCapture::InitializeCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaCapture.h, строка 18 · prototype

```
bool UAvaGameViewportMediaCapture::InitializeCapture()
```

[Разбор связанной реализации](symbols-0836.md#sym-835400)

<a id="sym-835405"></a>

## UAvaGameViewportMediaCapture::PostInitializeCaptureViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaCapture.h, строка 19 · prototype

```
bool UAvaGameViewportMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

[Разбор связанной реализации](symbols-0836.md#sym-835401)

<a id="sym-835406"></a>

## UAvaGameViewportMediaCapture::PostInitializeCaptureRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaCapture.h, строка 20 · prototype

```
bool UAvaGameViewportMediaCapture::PostInitializeCaptureRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0836.md#sym-835402)

<a id="sym-835407"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaOutput.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaGameViewportMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-835408"></a>

## UAvaGameViewportMediaOutput::CreateMediaCaptureImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaOutput.cpp, строка 9 · function

```
UMediaCapture * UAvaGameViewportMediaOutput::CreateMediaCaptureImpl()
```

AST · строки 9–17

```
11 Объявляет — UMediaCapture* Result = NewObject<UAvaGameViewportMediaCapture>();
12 Если (Result)
14   Вызывает Result->SetMediaOutput(this)
16 Возвращает Result
```

<a id="sym-835409"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaOutput.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaGameViewportMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-835410"></a>

## UAvaGameViewportMediaOutput::GetRequestedSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaOutput.h, строка 18 · function

```
FIntPoint UAvaGameViewportMediaOutput::GetRequestedSize() const
```

AST · строки 18–18

```
18 Возвращает UMediaOutput::RequestCaptureSourceSize
```

<a id="sym-835411"></a>

## UAvaGameViewportMediaOutput::GetRequestedPixelFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaOutput.h, строка 19 · function

```
EPixelFormat UAvaGameViewportMediaOutput::GetRequestedPixelFormat() const
```

AST · строки 19–19

```
19 Возвращает EPixelFormat::PF_B8G8R8A8
```

<a id="sym-835412"></a>

## UAvaGameViewportMediaOutput::GetConversionOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaOutput.h, строка 20 · function

```
EMediaCaptureConversionOperation UAvaGameViewportMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

AST · строки 20–20

```
20 Возвращает EMediaCaptureConversionOperation::NONE
```

<a id="sym-835413"></a>

## UAvaGameViewportMediaOutput::CreateMediaCaptureImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/AvaGameViewportMediaOutput.h, строка 22 · prototype

```
UMediaCapture * UAvaGameViewportMediaOutput::CreateMediaCaptureImpl()
```

[Разбор связанной реализации](symbols-0836.md#sym-835408)

<a id="sym-835414"></a>

## SAvaBroadcastCaptureImage::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastCaptureImage.cpp, строка 16 · function

```
void SAvaBroadcastCaptureImage::Construct(const FArguments & InArgs)
```

AST · строки 16–23

```
18 Записывает в ShouldInvertAlpha значение InArgs._ShouldInvertAlpha
19 Записывает в bEnableGammaCorrection значение InArgs._EnableGammaCorrection
20 Записывает в EnableBlending значение InArgs._EnableBlending
22 Вызывает SImage::Construct(InArgs._ImageArgs)
```

<a id="sym-835415"></a>

## SAvaBroadcastCaptureImage::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastCaptureImage.cpp, строка 25 · function

```
int32 SAvaBroadcastCaptureImage::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 25–83

```
33 Объявляет — const FSlateBrush* const ImageBrush = GetImageAttribute().Get();
35 Если (ImageBrush && ImageBrush->DrawAs != ESlateBrushDrawType::NoDrawType)
37   Объявляет — const bool bIsEnabled = ShouldBeEnabled(bParentEnabled);
39   Объявляет — ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
41   Если (ShouldInvertAlpha.IsSet() && ShouldInvertAlpha.Get())
43     Обновляет DrawEffects операцией |= с ESlateDrawEffect::InvertAlpha
46   Если (EnableBlending.IsSet() && EnableBlending.Get() == false)
48     Обновляет DrawEffects операцией |= с ESlateDrawEffect::NoBlending
51   Если (!bEnableGammaCorrection)
53     Обновляет DrawEffects операцией |= с ESlateDrawEffect::NoGamma
56   Объявляет — const FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint() * GetColorAndOpacityAttribute().Get().GetColor(InWidgetStyle) * ImageBrush->GetTint(InWidgetStyle));
60   Если (bFlipForRightToLeftFlowDirection && GSlateFlowDirection == EFlowDirection::RightToLeft)
62     Объявляет — const FGeometry FlippedGeometry = AllottedGeometry.MakeChild(FSlateRenderTransform(FScale2D(-1, 1)));
64     Вызывает FSlateDrawElement::MakeBox(OutDrawElements , LayerId , FlippedGeometry.ToPaintGeometry() , ImageBrush , DrawEffects , FinalColorAndOpacity)
71   Иначе
73     Вызывает FSlateDrawElement::MakeBox(OutDrawElements , LayerId , AllottedGeometry.ToPaintGeometry() , ImageBrush , DrawEffects , FinalColorAndOpacity)
82 Возвращает LayerId
```

<a id="sym-835416"></a>

## SAvaBroadcastOutputTreeItem::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputTreeItem.cpp, строка 10 · function

```
void SAvaBroadcastOutputTreeItem::Construct(const FArguments & InArgs,const TSharedPtr<FAvaBroadcastOutputTreeItem> & InOutputTreeItem)
```

AST · строки 10–33

```
12 Вызывает check(InOutputTreeItem.IsValid())
13 Записывает в OutputTreeItemWeak значение InOutputTreeItem
15 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(InOutputTreeItem->GetIconBrush()) ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(5.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InOutputTreeItem->GetDisplayName()) ] ]
```

<a id="sym-835417"></a>

## SAvaBroadcastOutputTreeItem::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputTreeItem.h, строка 12 · function

```
SAvaBroadcastOutputTreeItem::SLATE_BEGIN_ARGS(SAvaBroadcastOutputTreeItem)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-835418"></a>

## SAvaBroadcastOutputTreeItem::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputTreeItem.h, строка 13 · prototype

```
SAvaBroadcastOutputTreeItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-835419"></a>

## FAvaMediaSync::FAvaMediaSync

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.cpp, строка 9 · function

```
FAvaMediaSync::FAvaMediaSync()
```

AST · строки 9–16

```
11 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
12 Вызывает ModularFeatures.OnModularFeatureRegistered().AddRaw(this, &FAvaMediaSync::HandleModularFeatureRegistered)
13 Вызывает ModularFeatures.OnModularFeatureUnregistered().AddRaw(this, &FAvaMediaSync::HandleModularFeatureUnregistered)
14 Вызывает UseProvider(IAvaMediaSyncProvider::Get())
15 Вызывает RefreshFeatureAvailability()
```

<a id="sym-835420"></a>

## FAvaMediaSync::~FAvaMediaSync

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.cpp, строка 18 · function

```
FAvaMediaSync::~FAvaMediaSync()
```

AST · строки 18–24

```
20 Вызывает UseProvider(nullptr)
21 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
22 Вызывает ModularFeatures.OnModularFeatureRegistered().RemoveAll(this)
23 Вызывает ModularFeatures.OnModularFeatureUnregistered().RemoveAll(this)
```

<a id="sym-835421"></a>

## FAvaMediaSync::SetFeatureEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.cpp, строка 26 · function

```
void FAvaMediaSync::SetFeatureEnabled(bool bInIsFeatureEnabled)
```

AST · строки 26–33

```
28 Записывает в bIsFeatureEnabled значение bInIsFeatureEnabled
30 Вызывает UE_LOGF(LogAvaMedia, Log, "Modular Feature %ls is %ls.", *IAvaMediaSyncProvider::GetModularFeatureName().ToString(), bInIsFeatureEnabled ? TEXT("enabled") : TEXT("disabled"))
```

<a id="sym-835422"></a>

## FAvaMediaSync::GetCurrentProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.cpp, строка 35 · function

```
IAvaMediaSyncProvider * FAvaMediaSync::GetCurrentProvider()
```

AST · строки 35–47

```
37 Если (!bIsFeatureEnabled)
39   Возвращает nullptr
42 Если (!CurrentProvider && IsFeatureAvailable())
44   Вызывает UseProvider(IAvaMediaSyncProvider::Get())
46 Возвращает CurrentProvider
```

<a id="sym-835423"></a>

## FAvaMediaSync::GetModularFeatureImplementationCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.cpp, строка 49 · function

```
int32 FAvaMediaSync::GetModularFeatureImplementationCount()
```

AST · строки 49–53

```
51 Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
52 Возвращает IModularFeatures::Get().GetModularFeatureImplementationCount(IAvaMediaSyncProvider::GetModularFeatureName())
```

<a id="sym-835424"></a>

## FAvaMediaSync::UseProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.cpp, строка 55 · function

```
void FAvaMediaSync::UseProvider(IAvaMediaSyncProvider * InSyncProvider)
```

AST · строки 55–76

```
57 Если (CurrentProvider)
59   Вызывает CurrentProvider->GetOnAvaSyncPackageModified().RemoveAll(this)
61 Если (InSyncProvider)
63   Вызывает InSyncProvider->GetOnAvaSyncPackageModified().AddRaw(this, &FAvaMediaSync::HandleAvaSyncPackageModified)
65 Если (InSyncProvider != CurrentProvider)
67   Записывает в CurrentProvider значение InSyncProvider
68   Вызывает IAvaMediaModule::Get().GetOnAvaMediaSyncProviderChanged().Broadcast(CurrentProvider)
70   Если (CurrentProvider)
72     Вызывает UE_LOGF(LogAvaMedia, Display, "Using Modular Feature %ls Implementation: \"%ls\".", *IAvaMediaSyncProvider::GetModularFeatureName().ToString(), *CurrentProvider->GetName().ToString())
```

<a id="sym-835425"></a>

## FAvaMediaSync::RefreshFeatureAvailability

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.cpp, строка 78 · function

```
void FAvaMediaSync::RefreshFeatureAvailability()
```

AST · строки 78–86

```
80 Записывает в bIsFeatureAvailable значение GetModularFeatureImplementationCount() > 0 ? true : false
81 Если (!bIsFeatureAvailable)
83   Вызывает UE_LOGF(LogAvaMedia, Display, "No %ls Implementations available. Feature Disabled.", *IAvaMediaSyncProvider::GetModularFeatureName().ToString())
```

<a id="sym-835426"></a>

## FAvaMediaSync::HandleModularFeatureRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.cpp, строка 88 · function

```
void FAvaMediaSync::HandleModularFeatureRegistered(const FName & InFeatureName,IModularFeature * InFeature)
```

AST · строки 88–95

```
90 Если (InFeatureName == IAvaMediaSyncProvider::GetModularFeatureName())
92   Вызывает UseProvider(static_cast<IAvaMediaSyncProvider*>(InFeature))
93   Записывает в bIsFeatureAvailable значение true
```

<a id="sym-835427"></a>

## FAvaMediaSync::HandleModularFeatureUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.cpp, строка 97 · function

```
void FAvaMediaSync::HandleModularFeatureUnregistered(const FName & InFeatureName,IModularFeature * InFeature)
```

AST · строки 97–108

```
99 Если (InFeatureName == IAvaMediaSyncProvider::GetModularFeatureName())
101   Если (CurrentProvider == InFeature)
104     Вызывает UseProvider(nullptr)
106   Вызывает RefreshFeatureAvailability()
```

<a id="sym-835428"></a>

## FAvaMediaSync::HandleAvaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.cpp, строка 110 · function

```
void FAvaMediaSync::HandleAvaSyncPackageModified(const FName & InPackageName)
```

AST · строки 110–113

```
112 Вызывает IAvaMediaModule::Get().GetOnAvaMediaSyncPackageModified().Broadcast(CurrentProvider, InPackageName)
```

<a id="sym-835429"></a>

## FAvaMediaSync::FAvaMediaSync

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.h, строка 21 · prototype

```
FAvaMediaSync::FAvaMediaSync()
```

[Разбор связанной реализации](symbols-0836.md#sym-835419)

<a id="sym-835430"></a>

## FAvaMediaSync::~FAvaMediaSync

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.h, строка 22 · prototype

```
FAvaMediaSync::~FAvaMediaSync()
```

[Разбор связанной реализации](symbols-0836.md#sym-835420)

<a id="sym-835431"></a>

## FAvaMediaSync::IsFeatureEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.h, строка 28 · function

```
bool FAvaMediaSync::IsFeatureEnabled() const
```

AST · строки 28–28

```
28 Возвращает bIsFeatureEnabled
```

<a id="sym-835432"></a>

## FAvaMediaSync::SetFeatureEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.h, строка 35 · prototype

```
void FAvaMediaSync::SetFeatureEnabled(bool bInIsFeatureEnabled)
```

[Разбор связанной реализации](symbols-0836.md#sym-835421)

Комментарий исходника

```
The feature is enabled by default, but can be disabled even if it is available.
The use case of disabling the media sync feature is if a local server process is
launched in game mode from the same folder as the client.
```

<a id="sym-835433"></a>

## FAvaMediaSync::GetCurrentProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.h, строка 40 · prototype

```
IAvaMediaSyncProvider * FAvaMediaSync::GetCurrentProvider()
```

[Разбор связанной реализации](symbols-0836.md#sym-835422)

Комментарий исходника

```
Returns the currently available Media Sync Provider or null if feature is disabled.
```

<a id="sym-835434"></a>

## FAvaMediaSync::IsFeatureAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.h, строка 46 · function

```
bool FAvaMediaSync::IsFeatureAvailable() const
```

AST · строки 46–46

```
46 Возвращает bIsFeatureAvailable
```

<a id="sym-835435"></a>

## FAvaMediaSync::GetModularFeatureImplementationCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.h, строка 52 · prototype

```
int32 FAvaMediaSync::GetModularFeatureImplementationCount()
```

[Разбор связанной реализации](symbols-0836.md#sym-835423)

Комментарий исходника

```
Returns the number of IAvaMediaSyncProvider implementations registered.
remark: This call is thread safe.
```

<a id="sym-835436"></a>

## FAvaMediaSync::UseProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.h, строка 55 · prototype

```
void FAvaMediaSync::UseProvider(IAvaMediaSyncProvider * InSyncProvider)
```

[Разбор связанной реализации](symbols-0836.md#sym-835424)

<a id="sym-835437"></a>

## FAvaMediaSync::RefreshFeatureAvailability

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.h, строка 56 · prototype

```
void FAvaMediaSync::RefreshFeatureAvailability()
```

[Разбор связанной реализации](symbols-0836.md#sym-835425)

<a id="sym-835438"></a>

## FAvaMediaSync::HandleModularFeatureRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.h, строка 59 · prototype

```
void FAvaMediaSync::HandleModularFeatureRegistered(const FName & InFeatureName,IModularFeature * InFeature)
```

[Разбор связанной реализации](symbols-0836.md#sym-835426)

Комментарий исходника

```
Delegate handlers
```

<a id="sym-835439"></a>

## FAvaMediaSync::HandleModularFeatureUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.h, строка 60 · prototype

```
void FAvaMediaSync::HandleModularFeatureUnregistered(const FName & InFeatureName,IModularFeature * InFeature)
```

[Разбор связанной реализации](symbols-0836.md#sym-835427)

<a id="sym-835440"></a>

## FAvaMediaSync::HandleAvaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSync.h, строка 61 · prototype

```
void FAvaMediaSync::HandleAvaSyncPackageModified(const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835428)

<a id="sym-835441"></a>

## FAvaMediaSyncConnectionInfo::FAvaMediaSyncConnectionInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSyncProviderFeatureTypes.cpp, строка 11 · function

```
FAvaMediaSyncConnectionInfo::FAvaMediaSyncConnectionInfo()
```

AST · строки 11–46

```
12 Инициализирует — : EngineVersion(FNetworkVersion::GetLocalNetworkVersion()) , InstanceId(FApp::GetInstanceId()) , SessionId(FApp::GetSessionId()) , HostName(FPlatformProcess::ComputerName()) , ProjectName(FApp::GetProjectName())
19 Записывает в ProjectDir значение GetBasename(FPaths::ProjectDir())
22 Если (GEngine == nullptr)
24   Записывает в InstanceType значение EAvaMediaSyncEngineType::Unknown
26 Иначе
26   Если (IsRunningDedicatedServer())
28     Записывает в InstanceType значение EAvaMediaSyncEngineType::Server
30   Иначе
30     Если (IsRunningCommandlet())
32       Записывает в InstanceType значение EAvaMediaSyncEngineType::Commandlet
34     Иначе
34       Если (GEngine->IsEditor())
36         Записывает в InstanceType значение EAvaMediaSyncEngineType::Editor
38       Иначе
38         Если (IsRunningGame())
40           Записывает в InstanceType значение EAvaMediaSyncEngineType::Game
42         Иначе
44           Записывает в InstanceType значение EAvaMediaSyncEngineType::Other
```

<a id="sym-835442"></a>

## FAvaMediaSyncConnectionInfo::ToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSyncProviderFeatureTypes.cpp, строка 48 · function

```
FString FAvaMediaSyncConnectionInfo::ToString() const
```

AST · строки 48–60

```
50 Возвращает FString::Printf( TEXT("EngineVersion: %d, HostName: %s, InstanceId: %s, InstanceType: %s, SessionId: %s, ProjectName: %s, ProjectDir: %s"), EngineVersion, *HostName, *InstanceId.ToString(), *UEnum::GetValueAsString(InstanceType), *SessionId.ToString(), *ProjectName, *ProjectDir )
```

<a id="sym-835443"></a>

## FAvaMediaSyncConnectionInfo::GetBasename

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSyncProviderFeatureTypes.cpp, строка 62 · function

```
FString FAvaMediaSyncConnectionInfo::GetBasename(const FString & InPath)
```

AST · строки 62–67

```
64 Объявляет — FString LocalPath = InPath;
65 Вызывает LocalPath.RemoveFromEnd(TEXT("/"))
66 Возвращает FPaths::GetBaseFilename(LocalPath)
```

<a id="sym-835444"></a>

## FAvaMediaSyncConnectionInfo::GetHumanReadableInstanceType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSyncProviderFeatureTypes.cpp, строка 69 · function

```
FText FAvaMediaSyncConnectionInfo::GetHumanReadableInstanceType() const
```

AST · строки 69–97

```
71 Объявляет — FText Result;
73 Выбор ветви — switch (InstanceType)
75   Ветка EAvaMediaSyncEngineType::Server
76     Записывает в Result значение LOCTEXT("Instance_Type_Server", "Server")
77     Выходит из ближайшего цикла или switch — break;
78   Ветка EAvaMediaSyncEngineType::Commandlet
79     Записывает в Result значение LOCTEXT("Instance_Type_Commandlet", "Commandlet")
80     Выходит из ближайшего цикла или switch — break;
81   Ветка EAvaMediaSyncEngineType::Editor
82     Записывает в Result значение LOCTEXT("Instance_Type_Editor", "Editor")
83     Выходит из ближайшего цикла или switch — break;
84   Ветка EAvaMediaSyncEngineType::Game
85     Записывает в Result значение LOCTEXT("Instance_Type_Game", "Game")
86     Выходит из ближайшего цикла или switch — break;
87   Ветка EAvaMediaSyncEngineType::Other
88     Записывает в Result значение LOCTEXT("Instance_Type_Other", "Other")
89     Выходит из ближайшего цикла или switch — break;
90   Ветка EAvaMediaSyncEngineType::Unknown
91     Записывает в Result значение LOCTEXT("Instance_Type_Unknown", "Unknown")
92     Выходит из ближайшего цикла или switch — break;
93   Ветка default
93     Выходит из ближайшего цикла или switch — break;
96 Возвращает Result
```

<a id="sym-835445"></a>

## FAvaMediaSynchronizedEventDispatcher::PushEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 34 · function

```
bool FAvaMediaSynchronizedEventDispatcher::PushEvent(FString && InEventSignature,TUniqueFunction<void ()> InFunction)
```

AST · строки 34–52

```
36 Вызывает check(IsInGameThread())
38 Если (!InFunction)
40   Возвращает false
43 Если (UE::AvaMedia::SynchronizedEvents::Private::CVarSyncEarlyDispatch.GetValueOnAnyThread())
45   Вызывает InFunction()
47 Иначе
49   Вызывает Events.Add(MakeUnique<FAvaMediaSynchronizedEvent>(MoveTemp(InEventSignature), MoveTemp(InFunction)))
51 Возвращает true
```

<a id="sym-835446"></a>

## FAvaMediaSynchronizedEventDispatcher::GetEventState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 54 · function

```
EAvaMediaSynchronizedEventState FAvaMediaSynchronizedEventDispatcher::GetEventState(const FString & InEventSignature) const
```

AST · строки 54–57

```
56 Возвращает EAvaMediaSynchronizedEventState::NotFound
```

<a id="sym-835447"></a>

## FAvaMediaSynchronizedEventDispatcher::DispatchEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 59 · function

```
void FAvaMediaSynchronizedEventDispatcher::DispatchEvents()
```

AST · строки 59–68

```
61 Вызывает check(IsInGameThread())
63 Перебор — for (const TUniquePtr<FAvaMediaSynchronizedEvent>& Event : Events)
65   Вызывает Event->Function()
67 Вызывает Events.Reset()
```

<a id="sym-835448"></a>

## FAvaMediaSynchronizedEventsNoSync::GetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 75 · function

```
FName FAvaMediaSynchronizedEventsNoSync::GetName() const
```

AST · строки 75–79

```
77 Объявляет — static const FName ImplementationName(TEXT("NoSync"));
78 Возвращает ImplementationName
```

<a id="sym-835449"></a>

## FAvaMediaSynchronizedEventsNoSync::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 81 · function

```
FText FAvaMediaSynchronizedEventsNoSync::GetDisplayName() const
```

AST · строки 81–85

```
83 Объявляет — static const FText DisplayName = LOCTEXT("NoSyncDisplayName", "No Sync");
84 Возвращает DisplayName
```

<a id="sym-835450"></a>

## FAvaMediaSynchronizedEventsNoSync::GetDisplayDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 87 · function

```
FText FAvaMediaSynchronizedEventsNoSync::GetDisplayDescription() const
```

AST · строки 87–93

```
89 Объявляет — static const FText DisplayDescription = LOCTEXT("NoSyncDisplayDescription", "This implementation does not perform synchronisation. " "Events are either executed immedially or on the next frame depending on the configuration.");
92 Возвращает DisplayDescription
```

<a id="sym-835451"></a>

## FAvaMediaSynchronizedEventsNoSync::GetPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 95 · function

```
int32 FAvaMediaSynchronizedEventsNoSync::GetPriority() const
```

AST · строки 95–98

```
97 Возвращает 0
```

<a id="sym-835452"></a>

## FAvaMediaSynchronizedEventsNoSync::CreateDispatcher

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 100 · function

```
TSharedPtr<IAvaMediaSynchronizedEventDispatcher> FAvaMediaSynchronizedEventsNoSync::CreateDispatcher(const FString & InSignature)
```

AST · строки 100–103

```
102 Возвращает MakeShared<FAvaMediaSynchronizedEventDispatcher>()
```

<a id="sym-835453"></a>

## FAvaMediaSynchronizedEventsFeature::Startup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 106 · function

```
void FAvaMediaSynchronizedEventsFeature::Startup()
```

AST · строки 106–109

```
108 Вызывает IModularFeatures::Get().RegisterModularFeature(IAvaMediaSynchronizedEventsFeature::GetModularFeatureName(), GetInternalImplementation())
```

<a id="sym-835454"></a>

## FAvaMediaSynchronizedEventsFeature::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 111 · function

```
void FAvaMediaSynchronizedEventsFeature::Shutdown()
```

AST · строки 111–114

```
113 Вызывает IModularFeatures::Get().UnregisterModularFeature(IAvaMediaSynchronizedEventsFeature::GetModularFeatureName(), GetInternalImplementation())
```

<a id="sym-835455"></a>

## FAvaMediaSynchronizedEventsFeature::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 116 · function

```
IAvaMediaSynchronizedEventsFeature * FAvaMediaSynchronizedEventsFeature::Get()
```

AST · строки 116–122

```
118 Объявляет — const FName SelectedImplementation(IAvaMediaModule::Get().GetPlayableSettings().SynchronizedEventsFeature.Implementation);
120 Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
121 Возвращает FindImplementation(SelectedImplementation)
```

<a id="sym-835456"></a>

## FAvaMediaSynchronizedEventsFeature::CreateDispatcher

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 124 · function

```
TSharedPtr<IAvaMediaSynchronizedEventDispatcher> FAvaMediaSynchronizedEventsFeature::CreateDispatcher(const FString & InSignature)
```

AST · строки 124–133

```
126 Если (IAvaMediaSynchronizedEventsFeature* Feature = Get())
128   Возвращает Feature->CreateDispatcher(InSignature)
132 Возвращает MakeShared<FAvaMediaSynchronizedEventDispatcher>()
```

<a id="sym-835457"></a>

## FAvaMediaSynchronizedEventsFeature::EnumerateImplementations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 135 · function

```
void FAvaMediaSynchronizedEventsFeature::EnumerateImplementations(TFunctionRef<void (const IAvaMediaSynchronizedEventsFeature *)> InCallback)
```

AST · строки 135–147

```
137 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
138 Объявляет — static const FName FeatureName = IAvaMediaSynchronizedEventsFeature::GetModularFeatureName();
140 Объявляет — const int32 NumImplementations = ModularFeatures.GetModularFeatureImplementationCount(FeatureName);
141 Цикл — for (int32 ImplementationIndex = 0; ImplementationIndex < NumImplementations; ++ImplementationIndex)
143   Объявляет — const IAvaMediaSynchronizedEventsFeature* Implementation = static_cast<IAvaMediaSynchronizedEventsFeature*>(ModularFeatures.GetModularFeatureImplementation(FeatureName, ImplementationIndex));
145   Вызывает InCallback(Implementation)
```

<a id="sym-835458"></a>

## FAvaMediaSynchronizedEventsFeature::FindImplementation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 149 · function

```
IAvaMediaSynchronizedEventsFeature * FAvaMediaSynchronizedEventsFeature::FindImplementation(FName InImplementation)
```

AST · строки 149–194

```
151 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
152 Объявляет — static const FName FeatureName = IAvaMediaSynchronizedEventsFeature::GetModularFeatureName();
154 Объявляет — const int32 NumImplementations = ModularFeatures.GetModularFeatureImplementationCount(FeatureName);
156 Если (InImplementation == UAvaMediaSettings::SynchronizedEventsFeatureSelection_Default)
159   Объявляет — IAvaMediaSynchronizedEventsFeature* SelectedImplementation = nullptr;
160   Объявляет — int SelectedPriority = 0;
162   Цикл — for (int32 ImplementationIndex = 0; ImplementationIndex < NumImplementations; ++ImplementationIndex)
164     Объявляет — IAvaMediaSynchronizedEventsFeature* Implementation = static_cast<IAvaMediaSynchronizedEventsFeature*>(ModularFeatures.GetModularFeatureImplementation(FeatureName, ImplementationIndex));
166     Если (Implementation && (!SelectedImplementation || Implementation->GetPriority() > SelectedPriority))
168       Записывает в SelectedPriority значение Implementation->GetPriority()
169       Записывает в SelectedImplementation значение Implementation
173   Если (SelectedImplementation)
175     Возвращает SelectedImplementation
178 Иначе
181   Цикл — for (int32 ImplementationIndex = 0; ImplementationIndex < NumImplementations; ++ImplementationIndex)
183     Объявляет — IAvaMediaSynchronizedEventsFeature* Implementation = static_cast<IAvaMediaSynchronizedEventsFeature*>(ModularFeatures.GetModularFeatureImplementation(FeatureName, ImplementationIndex));
185     Если (Implementation && Implementation->GetName() == InImplementation)
187       Возвращает Implementation
193 Возвращает GetInternalImplementation()
```

<a id="sym-835459"></a>

## FAvaMediaSynchronizedEventsFeature::GetInternalImplementation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/AvaMediaSynchronizedEventsFeature.cpp, строка 196 · function

```
IAvaMediaSynchronizedEventsFeature * FAvaMediaSynchronizedEventsFeature::GetInternalImplementation()
```

AST · строки 196–200

```
198 Объявляет — static FAvaMediaSynchronizedEventsNoSync SynchronizedEventsNoSync;
199 Возвращает &SynchronizedEventsNoSync
```

<a id="sym-835460"></a>

## IAvaMediaSyncProvider::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/ModularFeature/IAvaMediaSyncProvider.cpp, строка 9 · function

```
IAvaMediaSyncProvider * IAvaMediaSyncProvider::Get()
```

AST · строки 9–18

```
11 Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
12 Объявляет — IModularFeatures& ModularFeatureManager = IModularFeatures::Get();
13 Если (ModularFeatureManager.GetModularFeatureImplementationCount(GetModularFeatureName()) > 0)
15   Возвращает &ModularFeatureManager.GetModularFeature<IAvaMediaSyncProvider>(GetModularFeatureName())
17 Возвращает nullptr
```

<a id="sym-835461"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaPlayable)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-835462"></a>

## UE::AvaPlayable::Private::GetPrettyPlayableInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 67 · function

```
FString UE::AvaPlayable::Private::GetPrettyPlayableInfo(const UAvaPlayable * InPlayable)
```

AST · строки 67–77

```
69 Если (InPlayable)
71   Возвращает FString::Printf(TEXT("Id:%s, Asset:%s, Status:%s"), *InPlayable->GetInstanceId().ToString(), *InPlayable->GetSourceAssetPath().GetAssetName(), *AvaPlayback::Utils::StaticEnumToString(InPlayable->GetPlayableStatus()))
76 Возвращает TEXT("(nullptr)")
```

<a id="sym-835463"></a>

## UE::AvaPlayable::Private::GetPrettySequenceInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 79 · function

```
FString UE::AvaPlayable::Private::GetPrettySequenceInfo(const UAvaSequence * InSequence)
```

AST · строки 79–88

```
81 Если (InSequence)
83   Возвращает FString::Printf(TEXT("Name:%s, Label:%s"), *InSequence->GetFName().ToString(), *InSequence->GetLabel().ToString())
87 Возвращает TEXT("(nullptr)")
```

<a id="sym-835464"></a>

## UE::AvaPlayable::Private::GetBriefFrameInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 90 · function

```
FString UE::AvaPlayable::Private::GetBriefFrameInfo()
```

Возвращает результат UE::AvaPlayback::Utils::GetBriefFrameInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает UE::AvaPlayback::Utils::GetBriefFrameInfo()
```

<a id="sym-835465"></a>

## UE::AvaPlayable::Private::GetPrettySequenceCommandInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 95 · function

```
FString UE::AvaPlayable::Private::GetPrettySequenceCommandInfo(EAvaPlaybackAnimAction InAnimAction,const FAvaPlaybackAnimPlaySettings & InAnimPlaySettings)
```

AST · строки 95–100

```
97 Возвращает FString::Printf(TEXT("Action:%s, Name:%s"), *AvaPlayback::Utils::StaticEnumToString(InAnimAction), *InAnimPlaySettings.AnimationName.ToString())
```

<a id="sym-835466"></a>

## UAvaPlayable::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 106 · function

```
UAvaPlayable * UAvaPlayable::Create(UObject * InOuter,const FPlayableCreationInfo & InPlayableInfo)
```

AST · строки 106–143

```
108 Объявляет — using namespace UE::AvaPlayable::Private;
110 Объявляет — const UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
112 Объявляет — UAvaPlayable* NewPlayable;
119 Если (UE::AvaMedia::PlayableUtils::HasLocalPlay(Broadcast, InPlayableInfo.ChannelName))
122   Если (UE::AvaMedia::PlayableUtils::HasRemotePlay(Broadcast, InPlayableInfo.ChannelName))
124     Вызывает UE_LOGF(LogAvaPlayable, Error, "Forked Channels with both local and remote outputs are not supported in this version. Only local instance will be created.")
127   Записывает в NewPlayable значение CreateLocalPlayable(InOuter, InPlayableInfo)
129 Иначе
132   Записывает в NewPlayable значение CreateRemoteProxyPlayable(InOuter, InPlayableInfo)
136 Если (NewPlayable && !NewPlayable->InitPlayable(InPlayableInfo))
139   Возвращает nullptr
142 Возвращает NewPlayable
```

<a id="sym-835467"></a>

## UAvaPlayable::GetSourceAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 145 · function

```
const FSoftObjectPath & UAvaPlayable::GetSourceAssetPath() const
```

Границы Ctags · строки 145–149

```
147 Объявляет — static const FSoftObjectPath Empty;
148 Возвращает Empty
```

<a id="sym-835468"></a>

## UAvaPlayable::ExecuteAnimationCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 151 · function

```
EAvaPlayableCommandResult UAvaPlayable::ExecuteAnimationCommand(EAvaPlaybackAnimAction InAnimAction,const FAvaPlaybackAnimPlaySettings & InAnimPlaySettings)
```

AST · строки 151–249

```
153 Объявляет — using namespace UE::AvaPlayable::Private;
155 Объявляет — const EAvaPlayableStatus PlayableStatus = GetPlayableStatus();
157 Если (PlayableStatus == EAvaPlayableStatus::Unknown || PlayableStatus == EAvaPlayableStatus::Error || PlayableStatus == EAvaPlayableStatus::Unloaded)
161   Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable {%ls} -> Discarding Sequence Command: {%ls}.", *GetBriefFrameInfo(), *GetPrettyPlayableInfo(this), *GetPrettySequenceCommandInfo(InAnimAction, InAnimPlaySettings))
166   Возвращает EAvaPlayableCommandResult::ErrorDiscard
171 Если (PlayableStatus != EAvaPlayableStatus::Visible)
173   Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable {%ls} -> ReQueueing Sequence Command: {%ls}.", *GetBriefFrameInfo(), *GetPrettyPlayableInfo(this), *GetPrettySequenceCommandInfo(InAnimAction, InAnimPlaySettings))
178   Возвращает EAvaPlayableCommandResult::KeepPending
181 Объявляет — const IAvaSceneInterface* Scene = GetSceneInterface();
182 Если (!Scene)
184   Возвращает EAvaPlayableCommandResult::ErrorDiscard
187 Объявляет — IAvaSequencePlaybackObject* PlaybackObject = Scene->GetPlaybackObject();
189 Если (!PlaybackObject)
191   Возвращает EAvaPlayableCommandResult::ErrorDiscard
194 Объявляет — const IAvaSequenceProvider* SequenceProvider = Scene->GetSequenceProvider();
196 Если (!SequenceProvider)
198   Возвращает EAvaPlayableCommandResult::ErrorDiscard
201 Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable {%ls} -> Executing Sequence Command: {%ls}.", *GetBriefFrameInfo(), *GetPrettyPlayableInfo(this), *GetPrettySequenceCommandInfo(InAnimAction, InAnimPlaySettings))
205 Объявляет — bool bFoundPreviewMark = false;
207 Перебор — for (const TObjectPtr<UAvaSequence>& Sequence : SequenceProvider->GetSequences())
210   Если (Sequence && (Sequence->GetFName() == InAnimPlaySettings.AnimationName || InAnimPlaySettings.AnimationName.IsNone()))
212     Выбор ветви — switch (InAnimAction)
214       Ветка EAvaPlaybackAnimAction::Play
215         Вызывает PlaybackObject->PlaySequence(Sequence, InAnimPlaySettings.AsPlayParams())
216         Выходит из ближайшего цикла или switch — break;
218       Ветка EAvaPlaybackAnimAction::Continue
219         Вызывает PlaybackObject->ContinueSequence(Sequence)
220         Выходит из ближайшего цикла или switch — break;
222       Ветка EAvaPlaybackAnimAction::Stop
223         Вызывает PlaybackObject->StopSequence(Sequence)
224         Выходит из ближайшего цикла или switch — break;
226       Ветка EAvaPlaybackAnimAction::PreviewFrame
228         Если (Sequence->GetPreviewMark() || Sequence->GetFName() == InAnimPlaySettings.AnimationName)
230           Записывает в bFoundPreviewMark значение true
231           Вызывает PlaybackObject->PreviewFrame(Sequence)
233         Выходит из ближайшего цикла или switch — break;
239 Если (InAnimPlaySettings.AnimationName.IsNone() && InAnimAction == EAvaPlaybackAnimAction::PreviewFrame && !bFoundPreviewMark)
241   Объявляет — const FString SequenceList = FString::JoinBy(SequenceProvider->GetSequences(), TEXT(", "), [](const TObjectPtr<UAvaSequence>& InSequence) { return FString::Printf(TEXT("%s' ('%s')"), *InSequence->GetLabel().ToString(), *InSequence->GetName()); });
245   Вызывает UE_LOGF(LogAvaPlayable, Warning , "Failed to Preview Sequence. Preview Mark was not found in any sequences: %ls." , *SequenceList)
248 Возвращает EAvaPlayableCommandResult::Executed
```

<a id="sym-835469"></a>

## UAvaPlayable::ExecuteAnimationCommand::__anonb4c60dad0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 242 · function

```
UAvaPlayable::ExecuteAnimationCommand::__anonb4c60dad0102(const TObjectPtr<UAvaSequence>& InSequence)
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — []
243 Возвращает FString::Printf(TEXT("%s' ('%s')"), *InSequence->GetLabel().ToString(), *InSequence->GetName())
```

<a id="sym-835470"></a>

## UAvaPlayable::UpdateRemoteControlCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 251 · function

```
EAvaPlayableCommandResult UAvaPlayable::UpdateRemoteControlCommand(const TSharedRef<FAvaPlayableRemoteControlValues> & InRemoteControlValues,EAvaPlayableRCUpdateFlags InFlags)
```

AST с фрагментами · строки 251–422

```
253 Объявляет — const EAvaPlayableStatus PlayableStatus = GetPlayableStatus();
255 Если (PlayableStatus == EAvaPlayableStatus::Unknown || PlayableStatus == EAvaPlayableStatus::Error || PlayableStatus == EAvaPlayableStatus::Unloaded)
259   Объявляет — using namespace UE::AvaPlayable::Private;
260   Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable {%ls} -> Discarding RC Update.", *GetBriefFrameInfo(), *GetPrettyPlayableInfo(this))
263   Возвращает EAvaPlayableCommandResult::ErrorDiscard
268 Если (PlayableStatus != EAvaPlayableStatus::Visible)
270   Объявляет — using namespace UE::AvaPlayable::Private;
271   Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable {%ls} -> ReQueueing RC Update.", *GetBriefFrameInfo(), *GetPrettyPlayableInfo(this))
274   Возвращает EAvaPlayableCommandResult::KeepPending
277 Объявляет — const IAvaSceneInterface* Scene = GetSceneInterface();
278 Если (!Scene)
280   Возвращает EAvaPlayableCommandResult::ErrorDiscard
283 Объявляет — URemoteControlPreset* const RemoteControlPreset = Scene->GetRemoteControlPreset();
284 Если (!RemoteControlPreset)
286   Объявляет — const bool bIsRemoteControlPresetExpectedToBePresent = Scene->IsRemoteControlPresetExpectedToBePresent();
288   Вызывает UE_CLOGF(bIsRemoteControlPresetExpectedToBePresent, LogAvaPlayable, Error, "Remote Control command for asset \"%ls\": Remote Control Preset is null.", *GetSourceAssetPath().ToString())
292   Возвращает bIsRemoteControlPresetExpectedToBePresent ? EAvaPlayableCommandResult::ErrorDiscard : EAvaPlayableCommandResult::Executed
297 Объявляет — using namespace UE::AvaPlayable::Private;
298 Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable {%ls} -> Executing RC Update.", *GetBriefFrameInfo(), *GetPrettyPlayableInfo(this))
300 Ветка препроцессора — #if WITH_EDITOR
301   Объявляет — extern ENGINE_API bool GFlushRenderingCommandsOnPreEditChange;
302   Объявляет — bool bFlushRenderingCommandsOnPreEditChange = GFlushRenderingCommandsOnPreEditChange;
306   Если (!CVarPlayableAllowFlushRenderingCommandsOnPreEditChange.GetValueOnGameThread())
308     Записывает в bFlushRenderingCommandsOnPreEditChange значение false
311   Объявляет — TGuardValue<bool> ShouldFlushRenderingCommands(GFlushRenderingCommandsOnPreEditChange, bFlushRenderingCommandsOnPreEditChange);
314 Объявляет — TSet<FGuid> AppliedOrIgnoredEntities;
316 Если (CVarUpdateRCControllerValues.GetValueOnGameThread())
318   Объявляет — using namespace UE::AvaPlayableRemoteControl;
321   Объявляет — const bool bExecuteSpecialControllerBehavior = CVarExecuteSpecialRCControllerBehavior.GetValueOnGameThread();
322   Объявляет — const bool bExecuteAllControllerBehaviors = EnumHasAnyFlags(InFlags, EAvaPlayableRCUpdateFlags::ExecuteControllerBehaviors);
323   Объявляет — const bool bExecuteNonOverlappingControllers = CVarExecuteNonOverlappingRCControllerBehavior.GetValueOnGameThread();
324   Объявляет — const bool bExecuteEventControllers = EnumHasAnyFlags(InFlags, EAvaPlayableRCUpdateFlags::ControllerValuesAsEvents);
326   Объявляет — TSet<FGuid> ModifiedControllers;
331   Если (bExecuteAllControllerBehaviors)
333     Перебор — for (const TPair<FGuid, FAvaPlayableRemoteControlValue>& Controller : InRemoteControlValues->ControllerValues)
335       Если (LatestRemoteControlValues)
337         Объявляет — const FAvaPlayableRemoteControlValue* FoundValue = LatestRemoteControlValues->ControllerValues.Find(Controller.Key);
338         Если (!FoundValue || !FoundValue->IsSameValueAs(Controller.Value))
340           Вызывает ModifiedControllers.Add(Controller.Key)
343       Иначе
345         Вызывает ModifiedControllers.Add(Controller.Key)
350   Объявляет — TSharedPtr<FAvaPlayableRemoteControlPresetInfo> RCPInfo = IAvaPlayableRemoteControlPresetInfoCache::Get().GetRemoteControlPresetInfo(GetSourceAssetPath(), RemoteControlPreset);
353   Объявляет — using namespace UE::RCCustomControllers;
355   Объявляет — TArray<URCVirtualPropertyBase*> Controllers = RemoteControlPreset->GetControllers();
356   Перебор — for (URCVirtualPropertyBase* Controller : Controllers)
358     Если (!Controller)
360       Переходит к следующей итерации — continue;
364     Если (FAvaPlayableRemoteControlValues::ShouldIgnoreController(Controller))
366       Вызывает GetEntitiesControlledByController(RemoteControlPreset, Controller, AppliedOrIgnoredEntities)
367       Переходит к следующей итерации — continue;
370     Если (const FAvaPlayableRemoteControlValue* ControllerValue = InRemoteControlValues->GetControllerValue(Controller->Id))
372       Объявляет — const bool bIsEventController = FAvaPlayableRemoteControlValues::IsRuntimeEventController(Controller);
375       Если (bIsEventController && !bExecuteEventControllers)
377         Переходит к следующей итерации — continue;
380       Объявляет — const bool bBehaviorsEnabled = // Texture Controller Require the Bind Behavior to be executed to setup the texture in external mode. (bExecuteSpecialControllerBehavior && GetCustomControllerTypeName(Controller) == CustomTextureControllerName) // Modified controller's behavior are executed when updating RC values
					|| (bExecuteAllControllerBehaviors && ModifiedControllers.Contains(Controller->Id))
					// Non-overlapping controller's behavior can be enabled (experimental) || (bExecuteNonOverlappingControllers && RCPInfo.IsValid() && !RCPInfo->IsControllerOverlapping(Controller->Id)) // Execute event controllers if this is an event update regardless of the controller value (i.e. modified or not) || (bIsEventController && bExecuteEventControllers);
390       Вызывает SetValueOfController(Controller, ControllerValue->Value, bBehaviorsEnabled)
394       Если (bIsEventController && bExecuteEventControllers && LatestRemoteControlValues)
396         Вызывает LatestRemoteControlValues->SetControllerValue(Controller->Id, *ControllerValue)
399       Если (bBehaviorsEnabled)
401         Вызывает GetEntitiesControlledByController(RemoteControlPreset, Controller, AppliedOrIgnoredEntities)
402         Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable {%ls} -> Updating Controller %ls (with behaviors).", *GetBriefFrameInfo(), *GetPrettyPlayableInfo(this), *Controller->DisplayName.ToString())
414 Если (!EnumHasAnyFlags(InFlags, EAvaPlayableRCUpdateFlags::ControllerValuesAsEvents))
416   Вызывает InRemoteControlValues->ApplyEntityValuesToRemoteControlPreset(RemoteControlPreset, AppliedOrIgnoredEntities)
417   Записывает в LatestRemoteControlValues значение InRemoteControlValues
418   Вызывает OnRemoteControlValuesApplied()
421 Возвращает EAvaPlayableCommandResult::Executed
```

<a id="sym-835471"></a>

## UAvaPlayable::BeginPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 424 · function

```
void UAvaPlayable::BeginPlay(const FAvaInstancePlaySettings & InWorldPlaySettings)
```

AST · строки 424–444

```
426 Если (!PlayableGroup)
428   Завершает вызов без значения
431 Объявляет — const bool bGroupHasBegunPlay = PlayableGroup->ConditionalBeginPlay(InWorldPlaySettings);
433 Если (!bIsPlaying || bGroupHasBegunPlay)
435   Записывает в bIsPlaying значение true
438   Вызывает UAvaSequencePlayer::OnSequenceStarted().AddUObject(this, &UAvaPlayable::HandleOnSequenceStarted)
439   Вызывает UAvaSequencePlayer::OnSequencePaused().AddUObject(this, &UAvaPlayable::HandleOnSequencePaused)
440   Вызывает UAvaSequencePlayer::OnSequenceFinished().AddUObject(this, &UAvaPlayable::HandleOnSequenceFinished)
442   Вызывает OnPlay()
```

<a id="sym-835472"></a>

## UAvaPlayable::EndPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 446 · function

```
void UAvaPlayable::EndPlay(EAvaPlayableEndPlayOptions InOptions)
```

AST · строки 446–464

```
448 Если (!bIsPlaying)
450   Завершает вызов без значения
453 Записывает в bIsPlaying значение false
454 Вызывает UAvaSequencePlayer::OnSequenceStarted().RemoveAll(this)
455 Вызывает UAvaSequencePlayer::OnSequencePaused().RemoveAll(this)
456 Вызывает UAvaSequencePlayer::OnSequenceFinished().RemoveAll(this)
457 Вызывает OnEndPlay()
459 Если (PlayableGroup && EnumHasAnyFlags(InOptions, EAvaPlayableEndPlayOptions::ConditionalEndPlayWorld) && !PlayableGroup->HasPlayingPlayables())
461   Объявляет — const bool bForceImmediate = EnumHasAnyFlags(InOptions, EAvaPlayableEndPlayOptions::ForceImmediate);
462   Вызывает PlayableGroup->RequestEndPlayWorld(bForceImmediate)
```

<a id="sym-835473"></a>

## UAvaPlayable::HasSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 466 · function

```
bool UAvaPlayable::HasSequence(const UAvaSequence * InSequence) const
```

AST · строки 466–488

```
468 Объявляет — const IAvaSceneInterface* SceneInterface = GetSceneInterface();
469 Если (!SceneInterface)
471   Возвращает false
474 Объявляет — const IAvaSequenceProvider* SequenceProvider = SceneInterface->GetSequenceProvider();
475 Если (!SequenceProvider)
477   Возвращает false
480 Перебор — for (const TObjectPtr<UAvaSequence>& Sequence : SequenceProvider->GetSequences())
482   Если (Sequence == InSequence)
484     Возвращает true
487 Возвращает false
```

<a id="sym-835474"></a>

## UAvaPlayable::InitPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 490 · function

```
bool UAvaPlayable::InitPlayable(const FPlayableCreationInfo & InPlayableInfo)
```

AST · строки 490–503

```
492 Если (PlayableGroup)
496   Вызывает PlayableGroup->RegisterPlayable(this)
497   Возвращает true
501 Вызывает UE_LOGF(LogAvaPlayable, Error, "Failed to create or acquire a playable group for \"%ls\". Playable will be discarded.", *InPlayableInfo.SourceAsset.ToSoftObjectPath().ToString())
502 Возвращает false
```

<a id="sym-835475"></a>

## UAvaPlayable::HandleOnSequenceStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 505 · function

```
void UAvaPlayable::HandleOnSequenceStarted(UAvaSequencePlayer * InSequencePlayer,UAvaSequence * InSequence)
```

AST · строки 505–514

```
507 Если (HasSequence(InSequence))
509   Объявляет — using namespace UE::AvaPlayable::Private;
510   Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable {%ls}: Sequence {%ls} started.", *GetBriefFrameInfo(), *GetPrettyPlayableInfo(this), *GetPrettySequenceInfo(InSequence))
512   Вызывает OnSequenceEventDelegate.Broadcast(this, InSequence->GetLabel(), EAvaPlayableSequenceEventType::Started)
```

<a id="sym-835476"></a>

## UAvaPlayable::HandleOnSequencePaused

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 516 · function

```
void UAvaPlayable::HandleOnSequencePaused(UAvaSequencePlayer * InSequencePlayer,UAvaSequence * InSequence)
```

AST · строки 516–525

```
518 Если (HasSequence(InSequence))
520   Объявляет — using namespace UE::AvaPlayable::Private;
521   Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable {%ls}: Sequence {%ls} paused.", *GetBriefFrameInfo(), *GetPrettyPlayableInfo(this), *GetPrettySequenceInfo(InSequence))
523   Вызывает OnSequenceEventDelegate.Broadcast(this, InSequence->GetLabel(), EAvaPlayableSequenceEventType::Paused)
```

<a id="sym-835477"></a>

## UAvaPlayable::HandleOnSequenceFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 527 · function

```
void UAvaPlayable::HandleOnSequenceFinished(UAvaSequencePlayer * InSequencePlayer,UAvaSequence * InSequence)
```

AST · строки 527–536

```
529 Если (HasSequence(InSequence))
531   Объявляет — using namespace UE::AvaPlayable::Private;
532   Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable {%ls}: Sequence {%ls} finished.", *GetBriefFrameInfo(), *GetPrettyPlayableInfo(this), *GetPrettySequenceInfo(InSequence))
534   Вызывает OnSequenceEventDelegate.Broadcast(this, InSequence->GetLabel(), EAvaPlayableSequenceEventType::Finished)
```

<a id="sym-835478"></a>

## UAvaPlayable::CreateLocalPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 538 · function

```
UAvaPlayable * UAvaPlayable::CreateLocalPlayable(UObject * InOuter,const FPlayableCreationInfo & InPlayableInfo)
```

AST · строки 538–548

```
540 Выбор ветви — switch (InPlayableInfo.SourceAsset.GetAssetType())
542   Ветка EMotionDesignAssetType::World
543     Возвращает NewObject<UAvaPlayableLevelStreaming>(InOuter ? InOuter : GEngine)
544   Ветка default
545     Вызывает UE_LOGF(LogAvaPlayable, Error, "Asset \"%ls\" is an unsupported type.", *InPlayableInfo.SourceAsset.ToSoftObjectPath().ToString())
546     Возвращает nullptr
```

<a id="sym-835479"></a>

## UAvaPlayable::CreateRemoteProxyPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayable.cpp, строка 550 · function

```
UAvaPlayable * UAvaPlayable::CreateRemoteProxyPlayable(UObject * InOuter,const FPlayableCreationInfo & InPlayableInfo)
```

AST · строки 550–553

```
552 Возвращает NewObject<UAvaPlayableRemoteProxy>(InOuter ? InOuter : GEngine)
```

<a id="sym-835480"></a>

## UE::AvaMedia::PlayableGroup::Private::CleanStaleKeys

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 33 · function

```
void UE::AvaMedia::PlayableGroup::Private::CleanStaleKeys(TSet<TObjectKey<InElementType>> & InOutSetToClean)
```

AST · строки 33–42

```
35 Цикл — for (typename TSet<TObjectKey<InElementType>>::TIterator It(InOutSetToClean); It; ++It)
37   Если (!It->ResolveObjectPtr())
39     Вызывает It.RemoveCurrent()
```

<a id="sym-835481"></a>

## UE::AvaMedia::PlayableGroup::Private::FindPlayableGroupAssetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 44 · function

```
UAvaPlayableGroupAssetUserData * UE::AvaMedia::PlayableGroup::Private::FindPlayableGroupAssetUserData(IInterface_AssetUserData * InAssetInstance)
```

AST · строки 44–47

```
46 Возвращает InAssetInstance->GetAssetUserData<UAvaPlayableGroupAssetUserData>()
```

<a id="sym-835482"></a>

## UE::AvaMedia::PlayableGroup::Private::FindPlayableGroupAssetUserDataSafe

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 49 · function

```
UAvaPlayableGroupAssetUserData * UE::AvaMedia::PlayableGroup::Private::FindPlayableGroupAssetUserDataSafe(IInterface_AssetUserData * InAssetInstance)
```

AST · строки 49–52

```
51 Возвращает InAssetInstance ? InAssetInstance->GetAssetUserData<UAvaPlayableGroupAssetUserData>() : nullptr
```

<a id="sym-835483"></a>

## UE::AvaMedia::PlayableGroup::Private::FindOrAddPlayableGroupAssetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 54 · function

```
UAvaPlayableGroupAssetUserData * UE::AvaMedia::PlayableGroup::Private::FindOrAddPlayableGroupAssetUserData(IInterface_AssetUserData * InAssetInstance)
```

AST · строки 54–68

```
56 Если (!InAssetInstance)
58   Возвращает nullptr
61 Объявляет — UAvaPlayableGroupAssetUserData* PlayableGroupUserData = FindPlayableGroupAssetUserData(InAssetInstance);
62 Если (!PlayableGroupUserData)
64   Записывает в PlayableGroupUserData значение NewObject<UAvaPlayableGroupAssetUserData>()
65   Вызывает InAssetInstance->AddAssetUserData(PlayableGroupUserData)
67 Возвращает PlayableGroupUserData
```

<a id="sym-835484"></a>

## UAvaPlayableGroup::MakePlayableGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 71 · function

```
UAvaPlayableGroup * UAvaPlayableGroup::MakePlayableGroup(UObject * InOuter,const FPlayableGroupCreationInfo & InPlayableGroupInfo)
```

AST · строки 71–109

```
73 Объявляет — UObject* Outer = InOuter ? InOuter : GetTransientPackage();
75 Объявляет — UAvaPlayableGroup* NewPlayableGroup = nullptr;
76 Если (InPlayableGroupInfo.bIsRemoteProxy)
79   Записывает в NewPlayableGroup значение NewObject<UAvaRemoteProxyPlayableGroup>(Outer)
80   Записывает в NewPlayableGroup->ParentPlayableGroupManagerWeak значение InPlayableGroupInfo.PlayableGroupManager
82 Иначе
84   Если (InPlayableGroupInfo.GameInstance)
86     Записывает в NewPlayableGroup значение UAvaGameViewportPlayableGroup::Create(InOuter, InPlayableGroupInfo.GameInstance, InPlayableGroupInfo.PlayableGroupManager)
88   Иначе
90     Записывает в NewPlayableGroup значение UAvaGameInstancePlayableGroup::Create(InOuter, InPlayableGroupInfo)
94 Если (NewPlayableGroup)
96   Записывает в NewPlayableGroup->ChannelName значение InPlayableGroupInfo.ChannelName
98   Если (const UWorld* PlayWorld = NewPlayableGroup->GetPlayWorld())
100     Объявляет — using namespace UE::AvaMedia::PlayableGroup::Private;
101     Если (UAvaPlayableGroupAssetUserData* PlayableGroupUserData = FindOrAddPlayableGroupAssetUserData(PlayWorld->PersistentLevel))
103       Вызывает PlayableGroupUserData->PlayableGroupsWeak.AddUnique(NewPlayableGroup)
108 Возвращает NewPlayableGroup
```

<a id="sym-835485"></a>

## UAvaPlayableGroup::RegisterPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 111 · function

```
void UAvaPlayableGroup::RegisterPlayable(UAvaPlayable * InPlayable)
```

AST · строки 111–121

```
114 Вызывает UE::AvaMedia::PlayableGroup::Private::CleanStaleKeys(Playables)
116 Если (InPlayable)
118   Вызывает InPlayable->OnPlayableStatusChanged().AddUObject(this, &UAvaPlayableGroup::OnPlayableStatusChanged)
119   Вызывает Playables.Add(InPlayable)
```

<a id="sym-835486"></a>

## UAvaPlayableGroup::UnregisterPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 124 · function

```
void UAvaPlayableGroup::UnregisterPlayable(UAvaPlayable * InPlayable)
```

AST · строки 124–131

```
126 Если (InPlayable)
128   Вызывает InPlayable->OnPlayableStatusChanged().RemoveAll(this)
129   Вызывает Playables.Remove(InPlayable)
```

<a id="sym-835487"></a>

## UAvaPlayableGroup::HasPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 133 · function

```
bool UAvaPlayableGroup::HasPlayables() const
```

AST · строки 133–143

```
135 Перебор — for (const TObjectKey<UAvaPlayable>& PlayableKey : Playables)
137   Если (PlayableKey.ResolveObjectPtr())
139     Возвращает true
142 Возвращает false
```

<a id="sym-835488"></a>

## UAvaPlayableGroup::HasPlayingPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 145 · function

```
bool UAvaPlayableGroup::HasPlayingPlayables() const
```

AST · строки 145–156

```
147 Перебор — for (const TObjectKey<UAvaPlayable>& PlayableKey : Playables)
149   Объявляет — const UAvaPlayable* Playable = PlayableKey.ResolveObjectPtr();
150   Если (Playable && Playable->IsPlaying())
152     Возвращает true
155 Возвращает false
```

<a id="sym-835489"></a>

## UAvaPlayableGroup::FindPlayablesBySourceAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 158 · function

```
void UAvaPlayableGroup::FindPlayablesBySourceAssetPath(const FSoftObjectPath & InSourceAssetPath,TArray<UAvaPlayable * > & OutFoundPlayables) const
```

AST · строки 158–168

```
160 Перебор — for (const TObjectKey<UAvaPlayable>& PlayableKey : Playables)
162   Объявляет — UAvaPlayable* Playable = PlayableKey.ResolveObjectPtr();
163   Если (Playable && Playable->GetSourceAssetPath() == InSourceAssetPath)
165     Вызывает OutFoundPlayables.Add(Playable)
```

<a id="sym-835490"></a>

## UAvaPlayableGroup::RegisterPlayableTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 170 · function

```
void UAvaPlayableGroup::RegisterPlayableTransition(UAvaPlayableTransition * InPlayableTransition)
```

AST · строки 170–192

```
172 Если (InPlayableTransition)
175   Если (bIsTickingTransitions)
177     Вызывает PlayableTransitionsToRemove.Remove(InPlayableTransition)
178     Вызывает PlayableTransitionsToAdd.Add(InPlayableTransition)
179     Завершает вызов без значения
183   Вызывает UE::AvaMedia::PlayableGroup::Private::CleanStaleKeys(PlayableTransitions)
185   Вызывает PlayableTransitions.Add(InPlayableTransition)
187   Если (UAvaPlayableGroupManager* PlayableGroupManager = GetPlayableGroupManager())
189     Вызывает PlayableGroupManager->RegisterForTransitionTicking(this)
```

<a id="sym-835491"></a>

## UAvaPlayableGroup::UnregisterPlayableTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 194 · function

```
void UAvaPlayableGroup::UnregisterPlayableTransition(UAvaPlayableTransition * InPlayableTransition)
```

AST · строки 194–218

```
196 Если (InPlayableTransition)
199   Если (bIsTickingTransitions)
201     Вызывает PlayableTransitionsToAdd.Remove(InPlayableTransition)
202     Вызывает PlayableTransitionsToRemove.Add(InPlayableTransition)
203     Завершает вызов без значения
206   Вызывает PlayableTransitions.Remove(InPlayableTransition)
208   Вызывает UE::AvaMedia::PlayableGroup::Private::CleanStaleKeys(PlayableTransitions)
210   Если (PlayableTransitions.IsEmpty())
212     Если (UAvaPlayableGroupManager* PlayableGroupManager = GetPlayableGroupManager())
214       Вызывает PlayableGroupManager->UnregisterFromTransitionTicking(this)
```

<a id="sym-835492"></a>

## UAvaPlayableGroup::TickTransitions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 220 · function

```
void UAvaPlayableGroup::TickTransitions(double InDeltaSeconds)
```

AST · строки 220–253

```
225 Объявляет — TGuardValue TickGuard(bIsTickingTransitions, true);
227 Цикл — for (TSet<TObjectKey<UAvaPlayableTransition>>::TIterator TickIt(PlayableTransitions); TickIt; ++TickIt)
229   Если (UAvaPlayableTransition* TransitionToTick = TickIt->ResolveObjectPtr())
231     Вызывает TransitionToTick->Tick(InDeltaSeconds)
233   Иначе
237     Вызывает TickIt.RemoveCurrent()
242 Перебор — for (const TObjectKey<UAvaPlayableTransition>& ToRemove : PlayableTransitionsToRemove)
244   Вызывает UnregisterPlayableTransition(ToRemove.ResolveObjectPtr())
246 Вызывает PlayableTransitionsToRemove.Reset()
248 Перебор — for (const TObjectKey<UAvaPlayableTransition>& ToAdd : PlayableTransitionsToAdd)
250   Вызывает RegisterPlayableTransition(ToAdd.ResolveObjectPtr())
252 Вызывает PlayableTransitionsToAdd.Reset()
```

<a id="sym-835493"></a>

## UAvaPlayableGroup::HasTransitions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 255 · function

```
bool UAvaPlayableGroup::HasTransitions() const
```

AST · строки 255–258

```
257 Возвращает !PlayableTransitions.IsEmpty()
```

<a id="sym-835494"></a>

## UAvaPlayableGroup::PushSynchronizedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 260 · function

```
void UAvaPlayableGroup::PushSynchronizedEvent(FString && InEventSignature,TUniqueFunction<void ()> InFunction)
```

AST · строки 260–272

```
262 Если (UAvaPlayableGroupManager* Manager = GetPlayableGroupManager())
266   Вызывает Manager->PushSynchronizedEvent(MoveTemp(InEventSignature), MoveTemp(InFunction))
268 Иначе
268   Если (InFunction)
270     Вызывает InFunction()
```

<a id="sym-835495"></a>

## UAvaPlayableGroup::IsSynchronizedEventPushed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 274 · function

```
bool UAvaPlayableGroup::IsSynchronizedEventPushed(const FString & InEventSignature) const
```

AST · строки 274–281

```
276 Если (const UAvaPlayableGroupManager* Manager = GetPlayableGroupManager())
278   Возвращает Manager->IsSynchronizedEventPushed(InEventSignature)
280 Возвращает false
```

<a id="sym-835496"></a>

## UAvaPlayableGroup::SetLastAppliedCameraPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 283 · function

```
void UAvaPlayableGroup::SetLastAppliedCameraPlayable(UAvaPlayable * InPlayable)
```

Выполняет присваивание LastAppliedCameraPlayableWeak из InPlayable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 283–286

```
285 Записывает в LastAppliedCameraPlayableWeak значение InPlayable
```

<a id="sym-835497"></a>

## UAvaPlayableGroup::GetRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 288 · function

```
UTextureRenderTarget2D * UAvaPlayableGroup::GetRenderTarget() const
```

Возвращает результат ManagedRenderTarget.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает ManagedRenderTarget.Get()
```

<a id="sym-835498"></a>

## UAvaPlayableGroup::GetManagedRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 293 · function

```
UTextureRenderTarget2D * UAvaPlayableGroup::GetManagedRenderTarget() const
```

Возвращает результат ManagedRenderTarget.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает ManagedRenderTarget.Get()
```

<a id="sym-835499"></a>

## UAvaPlayableGroup::SetManagedRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 299 · function

```
void UAvaPlayableGroup::SetManagedRenderTarget(UTextureRenderTarget2D * InManageRenderTarget)
```

Выполняет присваивание ManagedRenderTarget из InManageRenderTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–302

```
301 Записывает в ManagedRenderTarget значение InManageRenderTarget
```

<a id="sym-835500"></a>

## UAvaPlayableGroup::GetPlayWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 304 · function

```
UWorld * UAvaPlayableGroup::GetPlayWorld() const
```

AST · строки 304–307

```
306 Возвращает GameInstance ? GameInstance->GetWorld() : nullptr
```

<a id="sym-835501"></a>

## UAvaPlayableGroup::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 309 · function

```
FName UAvaPlayableGroup::GetChannelName() const
```

AST · строки 309–312

```
311 Возвращает ChannelName
```

<a id="sym-835502"></a>

## UAvaPlayableGroup::NotifyLevelStreaming

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 314 · function

```
void UAvaPlayableGroup::NotifyLevelStreaming(UAvaPlayable * InPlayable)
```

AST · строки 314–324

```
317 Если (!IsWorldPlaying())
319   Если (UAvaPlayableGroupManager* PlayableGroupManager = GetPlayableGroupManager())
321     Вызывает PlayableGroupManager->RegisterForLevelStreamingUpdate(this)
```

<a id="sym-835503"></a>

## UAvaPlayableGroup::FVisibilityRequest::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 326 · function

```
void UAvaPlayableGroup::FVisibilityRequest::Execute(const UAvaPlayableGroup * InPlayableGroup) const
```

Границы Ctags · строки 326–340

```
328 Объявляет — UAvaPlayable* Playable = PlayableWeak.Get();
330 Если (!Playable)
332   Объявляет — using namespace UE::AvaPlayback::Utils;
333   Вызывает UE_LOGF(LogAvaPlayable, Error, "%ls Failed to Set Visibility to \"%ls\" because the playable has become stale. Playable Group: \"%ls\".", *GetBriefFrameInfo(), bShouldBeVisible ? TEXT("true") : TEXT("false"), *InPlayableGroup->GetFullName())
336   Завершает вызов без значения
339 Вызывает Playable->SetShouldBeVisible(bShouldBeVisible)
```

<a id="sym-835504"></a>

## UAvaPlayableGroup::RegisterVisibilityConstraint

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 342 · function

```
void UAvaPlayableGroup::RegisterVisibilityConstraint(const TWeakInterfacePtr<IAvaPlayableVisibilityConstraint> & InVisibilityConstraint)
```

AST · строки 342–349

```
344 Если (!VisibilityConstraints.Contains(InVisibilityConstraint))
346   Вызывает VisibilityConstraints.RemoveAll([](const TWeakInterfacePtr<IAvaPlayableVisibilityConstraint>& InConstraint) { return InConstraint.IsStale();})
347   Вызывает VisibilityConstraints.Add(InVisibilityConstraint)
```

<a id="sym-835505"></a>

## UAvaPlayableGroup::RegisterVisibilityConstraint::__anon85da585a0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 346 · function

```
UAvaPlayableGroup::RegisterVisibilityConstraint::__anon85da585a0102(const TWeakInterfacePtr<IAvaPlayableVisibilityConstraint>& InConstraint)
```

Лямбда AST · строки 346–346

```
346 Захват лямбды — []
346 Возвращает InConstraint.IsStale()
```

<a id="sym-835506"></a>

## UAvaPlayableGroup::UnregisterVisibilityConstraint

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 351 · function

```
void UAvaPlayableGroup::UnregisterVisibilityConstraint(const IAvaPlayableVisibilityConstraint * InVisibilityConstraint)
```

AST · строки 351–358

```
353 Вызывает VisibilityConstraints.RemoveAll([InVisibilityConstraint](const TWeakInterfacePtr<IAvaPlayableVisibilityConstraint>& InConstraint) { // also remove stale pointers. return InConstraint.IsStale() || InConstraint.Get() == InVisibilityConstraint; })
```

<a id="sym-835507"></a>

## UAvaPlayableGroup::UnregisterVisibilityConstraint::__anon85da585a0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 354 · function

```
UAvaPlayableGroup::UnregisterVisibilityConstraint::__anon85da585a0202(const TWeakInterfacePtr<IAvaPlayableVisibilityConstraint>& InConstraint)
```

Лямбда AST · строки 354–357

```
353 Захват лямбды — [InVisibilityConstraint]
356 Возвращает InConstraint.IsStale() || InConstraint.Get() == InVisibilityConstraint
```

<a id="sym-835508"></a>

## UAvaPlayableGroup::RequestSetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 360 · function

```
void UAvaPlayableGroup::RequestSetVisibility(UAvaPlayable * InPlayable,bool bInShouldBeVisible)
```

AST · строки 360–372

```
362 Объявляет — FVisibilityRequest Request = { InPlayable, bInShouldBeVisible };
364 Если (IsVisibilityConstrained(InPlayable))
366   Вызывает VisibilityRequests.Add(MoveTemp(Request))
368 Иначе
370   Вызывает Request.Execute(this)
```

<a id="sym-835509"></a>

## UAvaPlayableGroup::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 374 · function

```
void UAvaPlayableGroup::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 374–391

```
376 Объявляет — const FAvaPlayableSettings& PlayableSettings = IAvaMediaModule::Get().GetPlayableSettings();
377 Если (PlayableSettings.bHidePawnActors)
379   Вызывает HidePawnsForView(GetPlayWorld(), InView)
382 Перебор — for (const TObjectKey<UAvaPlayable>& PlayableKey : Playables)
384   Объявляет — UAvaPlayable* Playable = PlayableKey.ResolveObjectPtr();
386   Если (Playable && Playable->IsPlaying())
388     Вызывает Playable->SetupView(InViewFamily, InView)
```

<a id="sym-835510"></a>

## UAvaPlayableGroup::IsVisibilityConstrained

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 393 · function

```
bool UAvaPlayableGroup::IsVisibilityConstrained(const UAvaPlayable * InPlayable) const
```

AST · строки 393–406

```
395 Перебор — for (const TWeakInterfacePtr<IAvaPlayableVisibilityConstraint>& ConstraintWeak : VisibilityConstraints)
397   Если (const IAvaPlayableVisibilityConstraint* Constraint = ConstraintWeak.Get())
399     Если (Constraint->IsVisibilityConstrained(InPlayable))
401       Возвращает true
405 Возвращает false
```

<a id="sym-835511"></a>

## UAvaPlayableGroup::ForEachPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 408 · function

```
void UAvaPlayableGroup::ForEachPlayable(TFunctionRef<bool (UAvaPlayable *)> InFunction)
```

AST · строки 408–420

```
410 Перебор — for (const TObjectKey<UAvaPlayable>& PlayableKey : Playables)
412   Если (UAvaPlayable* Playable = PlayableKey.ResolveObjectPtr())
414     Если (!InFunction(Playable))
416       Завершает вызов без значения
```

<a id="sym-835512"></a>

## UAvaPlayableGroup::ForEachPlayableTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 422 · function

```
void UAvaPlayableGroup::ForEachPlayableTransition(TFunctionRef<bool (UAvaPlayableTransition *)> InFunction)
```

AST · строки 422–434

```
424 Перебор — for (const TObjectKey<UAvaPlayableTransition>& TransitionKey : PlayableTransitions)
426   Если (UAvaPlayableTransition* Transition = TransitionKey.ResolveObjectPtr())
428     Если (!InFunction(Transition))
430       Завершает вызов без значения
```

<a id="sym-835513"></a>

## UAvaPlayableGroup::FindPlayableGroupForWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 436 · function

```
UAvaPlayableGroup * UAvaPlayableGroup::FindPlayableGroupForWorld(const UWorld * InWorld,bool bInFallbackToGlobalSearch)
```

AST · строки 436–491

```
438 Если (!InWorld || !InWorld->PersistentLevel)
440   Возвращает nullptr
445 Объявляет — using namespace UE::AvaMedia::PlayableGroup::Private;
446 Если (UAvaPlayableGroupAssetUserData* PlayableGroupUserData = FindPlayableGroupAssetUserData(InWorld->PersistentLevel))
448   Перебор — for (const TWeakObjectPtr<UAvaPlayableGroup>& PlayableGroupWeak : PlayableGroupUserData->PlayableGroupsWeak)
450     Если (UAvaPlayableGroup* PlayableGroup = PlayableGroupWeak.Get())
452       Возвращает PlayableGroup
457 Если (!bInFallbackToGlobalSearch)
459   Возвращает nullptr
463 Объявляет — const UAvaPlayableGroupManager* PlayableGroupManager = nullptr;
466 Если (const UGameInstance* GameInstance = InWorld->GetGameInstance())
468   Если (const UAvaPlayableGroupSubsystem* PlayableGroupSubsystem = GameInstance->GetSubsystem<UAvaPlayableGroupSubsystem>())
470     Записывает в PlayableGroupManager значение PlayableGroupSubsystem->PlayableGroupManager
474 Если (!PlayableGroupManager)
476   Объявляет — const FAvaPlaybackManager& PlaybackManager = IAvaMediaModule::Get().GetLocalPlaybackManager();
477   Записывает в PlayableGroupManager значение PlaybackManager.GetPlayableGroupManager()
481 Объявляет — UAvaPlayableGroup* PlayableGroup = PlayableGroupManager->FindPlayableGroupForWorld(InWorld);
484 Если (!PlayableGroup && IAvaMediaModule::Get().IsPlaybackServerStarted())
486   Записывает в PlayableGroupManager значение IAvaMediaModule::Get().GetPlaybackServer()->GetPlaybackManager().GetPlayableGroupManager()
487   Записывает в PlayableGroup значение PlayableGroupManager->FindPlayableGroupForWorld(InWorld)
490 Возвращает PlayableGroup
```

<a id="sym-835514"></a>

## UAvaPlayableGroup::OnPlayableStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 493 · function

```
void UAvaPlayableGroup::OnPlayableStatusChanged(UAvaPlayable * InPlayable)
```

AST · строки 493–507

```
496 Цикл — for (TArray<FVisibilityRequest>::TIterator RequestIt(VisibilityRequests); RequestIt; ++RequestIt)
498   Объявляет — const UAvaPlayable* Playable = RequestIt->PlayableWeak.Get();
499   Если (Playable && IsVisibilityConstrained(Playable))
501     Переходит к следующей итерации — continue;
504   Вызывает RequestIt->Execute(this)
505   Вызывает RequestIt.RemoveCurrent()
```

<a id="sym-835515"></a>

## UAvaPlayableGroup::ConditionalRegisterWorldDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 509 · function

```
void UAvaPlayableGroup::ConditionalRegisterWorldDelegates(UWorld * InWorld)
```

AST · строки 509–538

```
511 Если (!DisplayDelegateIndices.IsEmpty() && LastWorldBoundToDisplayDelegates.Get() == InWorld)
513   Завершает вызов без значения
516 Если (!DisplayDelegateIndices.IsEmpty() && LastWorldBoundToDisplayDelegates.IsValid())
518   Вызывает UnregisterWorldDelegates(LastWorldBoundToDisplayDelegates.Get())
521 Если (UViewportStatsSubsystem* ViewportSubsystem = InWorld->GetSubsystem<UViewportStatsSubsystem>())
523   Вызывает DisplayDelegateIndices.Add(ViewportSubsystem->AddDisplayDelegate([this](FText& OutText, FLinearColor& OutColor) { return DisplayLoadedAssets(OutText, OutColor); }))
527   Вызывает DisplayDelegateIndices.Add(ViewportSubsystem->AddDisplayDelegate([this](FText& OutText, FLinearColor& OutColor) { return DisplayPlayingAssets(OutText, OutColor); }))
531   Вызывает DisplayDelegateIndices.Add(ViewportSubsystem->AddDisplayDelegate([this](FText& OutText, FLinearColor& OutColor) { return DisplayTransitions(OutText, OutColor); }))
536   Записывает в LastWorldBoundToDisplayDelegates значение InWorld
```

<a id="sym-835516"></a>

## UAvaPlayableGroup::ConditionalRegisterWorldDelegates::__anon85da585a0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 524 · function

```
UAvaPlayableGroup::ConditionalRegisterWorldDelegates::__anon85da585a0302(FText& OutText, FLinearColor& OutColor)
```

Лямбда AST · строки 524–526

```
523 Захват лямбды — [this]
525 Возвращает DisplayLoadedAssets(OutText, OutColor)
```

<a id="sym-835517"></a>

## UAvaPlayableGroup::ConditionalRegisterWorldDelegates::__anon85da585a0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 528 · function

```
UAvaPlayableGroup::ConditionalRegisterWorldDelegates::__anon85da585a0402(FText& OutText, FLinearColor& OutColor)
```

Лямбда AST · строки 528–530

```
527 Захват лямбды — [this]
529 Возвращает DisplayPlayingAssets(OutText, OutColor)
```

<a id="sym-835518"></a>

## UAvaPlayableGroup::ConditionalRegisterWorldDelegates::__anon85da585a0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 532 · function

```
UAvaPlayableGroup::ConditionalRegisterWorldDelegates::__anon85da585a0502(FText& OutText, FLinearColor& OutColor)
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — [this]
533 Возвращает DisplayTransitions(OutText, OutColor)
```

<a id="sym-835519"></a>

## UAvaPlayableGroup::UnregisterWorldDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 540 · function

```
void UAvaPlayableGroup::UnregisterWorldDelegates(UWorld * InWorld)
```

AST · строки 540–563

```
542 Если (!DisplayDelegateIndices.IsEmpty())
545   Вызывает check(LastWorldBoundToDisplayDelegates.Get() == InWorld)
547   Если (UViewportStatsSubsystem* ViewportSubsystem = InWorld->GetSubsystem<UViewportStatsSubsystem>())
552     Цикл — for (int32 Index = DisplayDelegateIndices.Num()-1; Index >= 0; --Index)
554       Вызывает ViewportSubsystem->RemoveDisplayDelegate(DisplayDelegateIndices[Index])
558   Вызывает DisplayDelegateIndices.Reset()
559   Вызывает LastWorldBoundToDisplayDelegates.Reset()
562 Вызывает check(LastWorldBoundToDisplayDelegates.Get() == nullptr)
```

<a id="sym-835520"></a>

## UAvaPlayableGroup::DisplayLoadedAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 565 · function

```
bool UAvaPlayableGroup::DisplayLoadedAssets(FText & OutText,FLinearColor & OutColor)
```

AST · строки 565–584

```
567 Объявляет — FString AssetList;
568 Перебор — for (const TObjectKey<UAvaPlayable>& PlayableKey : Playables)
570   Если (const UAvaPlayable* Playable = PlayableKey.ResolveObjectPtr())
572     Обновляет AssetList операцией += с AssetList.IsEmpty() ? TEXT("") : TEXT(", ")
573     Обновляет AssetList операцией += с Playable->GetSourceAssetPath().GetAssetName()
577 Если (!AssetList.IsEmpty())
579   Записывает в OutText значение FText::Format(LOCTEXT("DisplayLoadedGraphics", "Loaded Graphic(s): {0}"), FText::FromString(AssetList))
580   Записывает в OutColor значение FLinearColor::Red
581   Возвращает true
583 Возвращает false
```

<a id="sym-835521"></a>

## UAvaPlayableGroup::DisplayPlayingAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 586 · function

```
bool UAvaPlayableGroup::DisplayPlayingAssets(FText & OutText,FLinearColor & OutColor)
```

AST · строки 586–611

```
588 Объявляет — FString AssetList;
589 Перебор — for (const TObjectKey<UAvaPlayable>& PlayableKey : Playables)
591   Объявляет — const UAvaPlayable* Playable = PlayableKey.ResolveObjectPtr();
592   Если (Playable && Playable->IsPlaying())
594     Обновляет AssetList операцией += с AssetList.IsEmpty() ? TEXT("") : TEXT(", ")
595     Обновляет AssetList операцией += с Playable->GetSourceAssetPath().GetAssetName()
597     Если (!Playable->GetUserData().IsEmpty())
599       Обновляет AssetList операцией += с FString::Printf(TEXT(" (%s)"), *Playable->GetUserData())
604 Если (!AssetList.IsEmpty())
606   Записывает в OutText значение FText::Format(LOCTEXT("DisplayPlayingGraphics", "Playing Graphic(s): {0}"), FText::FromString(AssetList))
607   Записывает в OutColor значение FLinearColor::Green
608   Возвращает true
610 Возвращает false
```

<a id="sym-835522"></a>

## UAvaPlayableGroup::DisplayTransitions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 613 · function

```
bool UAvaPlayableGroup::DisplayTransitions(FText & OutText,FLinearColor & OutColor)
```

AST · строки 613–633

```
615 Объявляет — FString TransitionList;
616 Перебор — for (const TObjectKey<UAvaPlayableTransition>& TransitionKey : PlayableTransitions)
618   Объявляет — const UAvaPlayableTransition* Transition = TransitionKey.ResolveObjectPtr();
619   Если (Transition && Transition->IsRunning())
621     Обновляет TransitionList операцией += с TransitionList.IsEmpty() ? TEXT("") : TEXT(", ")
622     Обновляет TransitionList операцией += с Transition->GetPrettyInfo()
626 Если (!TransitionList.IsEmpty())
628   Записывает в OutText значение FText::Format(LOCTEXT("DisplayTransitions", "Transition(s): {0}"), FText::FromString(TransitionList))
629   Записывает в OutColor значение FLinearColor::Green
630   Возвращает true
632 Возвращает false
```

<a id="sym-835523"></a>

## UAvaPlayableGroup::HidePawnsForView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroup.cpp, строка 635 · function

```
void UAvaPlayableGroup::HidePawnsForView(const UWorld * InPlayWorld,FSceneView & InView) const
```

AST · строки 635–647

```
637 Если (!InPlayWorld)
639   Завершает вызов без значения
642 Перебор — for (const APawn* Pawn : TActorRange<APawn>(InPlayWorld))
644   Объявляет — using namespace UE::AvaMedia::PlayableUtils;
645   Вызывает AddPrimitiveComponentIds(Pawn, InView.HiddenPrimitives)
```

<a id="sym-835524"></a>

## UE::AvaMedia::PlayableGroupManager::Private::FindGameViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 22 · function

```
UGameViewportClient * UE::AvaMedia::PlayableGroupManager::Private::FindGameViewportClient()
```

AST · строки 22–37

```
24 Если (GEngine->GameViewport)
26   Возвращает GEngine->GameViewport
28 Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
29 Перебор — for (const FWorldContext& Context : WorldContexts)
31   Если ((Context.WorldType == EWorldType::PIE) && Context.World() != nullptr && Context.GameViewport != nullptr)
33     Возвращает Context.GameViewport
36 Возвращает nullptr
```

<a id="sym-835525"></a>

## UE::AvaMedia::PlayableGroupManager::Private::HasLocalGameViewportOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 39 · function

```
bool UE::AvaMedia::PlayableGroupManager::Private::HasLocalGameViewportOutput(const FAvaBroadcastOutputChannel & InBroadcastChannel)
```

AST · строки 39–54

```
41 Если (!InBroadcastChannel.IsValidChannel())
43   Возвращает false
46 Перебор — for (const UMediaOutput* MediaOutput : InBroadcastChannel.GetMediaOutputs())
48   Если (AvaBroadcastOutputUtils::IsGameViewportOutput(MediaOutput) && !InBroadcastChannel.IsMediaOutputRemote(MediaOutput))
50     Возвращает true
53 Возвращает false
```

<a id="sym-835526"></a>

## UAvaPlayableGroupChannelManager::GetOrCreatePlayableGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 57 · function

```
UAvaPlayableGroup * UAvaPlayableGroupChannelManager::GetOrCreatePlayableGroup(UGameInstance * InExistingGameInstance,bool bInIsRemoteProxy)
```

AST · строки 57–95

```
60 Перебор — for (const TWeakObjectPtr<UAvaPlayableGroup>& PlayableGroupWeak : PlayableGroupsWeak)
62   Если (UAvaPlayableGroup* PlayableGroup = PlayableGroupWeak.Get())
64     Если (InExistingGameInstance && PlayableGroup->GetGameInstance() == InExistingGameInstance)
66       Возвращает PlayableGroup
69     Объявляет — const bool bIsRemoteProxy = PlayableGroup->IsA<UAvaRemoteProxyPlayableGroup>();
70     Если (bInIsRemoteProxy && bIsRemoteProxy)
72       Возвращает PlayableGroup
75     Если (InExistingGameInstance == nullptr && !bInIsRemoteProxy && !bIsRemoteProxy)
77       Возвращает PlayableGroup
82 Объявляет — UAvaPlayableGroup::FPlayableGroupCreationInfo PlayableGroupCreationInfo;
83 Записывает в PlayableGroupCreationInfo.PlayableGroupManager значение GetPlayableGroupManager()
84 Записывает в PlayableGroupCreationInfo.ChannelName значение ChannelName
85 Записывает в PlayableGroupCreationInfo.bIsRemoteProxy значение bInIsRemoteProxy
86 Записывает в PlayableGroupCreationInfo.bIsSharedGroup значение true
87 Записывает в PlayableGroupCreationInfo.GameInstance значение InExistingGameInstance
89 Объявляет — UAvaPlayableGroup* NewPlayableGroup = UAvaPlayableGroup::MakePlayableGroup(GetPlayableGroupManager(), PlayableGroupCreationInfo);
92 Вызывает PlayableGroupsWeak.Add(NewPlayableGroup)
94 Возвращает NewPlayableGroup
```

<a id="sym-835527"></a>

## UAvaPlayableGroupChannelManager::GetPlayableGroupManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 97 · function

```
UAvaPlayableGroupManager * UAvaPlayableGroupChannelManager::GetPlayableGroupManager() const
```

AST · строки 97–100

```
99 Возвращает Cast<UAvaPlayableGroupManager>(GetOuter())
```

<a id="sym-835528"></a>

## UAvaPlayableGroupChannelManager::GetPlayableGroups

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 102 · function

```
void UAvaPlayableGroupChannelManager::GetPlayableGroups(TArray<TWeakObjectPtr<UAvaPlayableGroup>> & OutGroups) const
```

Передаёт управление OutGroups.Append с аргументами PlayableGroupsWeak. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает OutGroups.Append(PlayableGroupsWeak)
```

<a id="sym-835529"></a>

## UAvaPlayableGroupChannelManager::FindPlayableGroupForWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 107 · function

```
UAvaPlayableGroup * UAvaPlayableGroupChannelManager::FindPlayableGroupForWorld(const UWorld * InWorld) const
```

AST · строки 107–120

```
109 Перебор — for (const TWeakObjectPtr<UAvaPlayableGroup>& PlayableGroupWeak : PlayableGroupsWeak)
111   Если (UAvaPlayableGroup* PlayableGroup = PlayableGroupWeak.Get())
113     Если (PlayableGroup->GetPlayWorld() == InWorld)
115       Возвращает PlayableGroup
119 Возвращает nullptr
```

<a id="sym-835530"></a>

## UAvaPlayableGroupChannelManager::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 122 · function

```
void UAvaPlayableGroupChannelManager::Shutdown()
```

Передаёт управление PlayableGroupsWeak.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает PlayableGroupsWeak.Reset()
```

<a id="sym-835531"></a>

## UAvaPlayableGroupChannelManager::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 127 · function

```
void UAvaPlayableGroupChannelManager::BeginDestroy()
```

AST · строки 127–131

```
129 Вызывает Shutdown()
130 Вызывает Super::BeginDestroy()
```

<a id="sym-835532"></a>

## UAvaPlayableGroupManager::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 133 · function

```
void UAvaPlayableGroupManager::Init()
```

AST · строки 133–145

```
135 Если (!SynchronizedEventDispatcher)
138   Записывает в SynchronizedEventDispatcher значение FAvaMediaSynchronizedEventsFeature::CreateDispatcher(TEXT("DefaultGroup"))
141 Если (!UAvaGameInstance::GetOnEndPlay().IsBoundToObject(this))
143   Вызывает UAvaGameInstance::GetOnEndPlay().AddUObject(this, &UAvaPlayableGroupManager::OnGameInstanceEndPlay)
```

<a id="sym-835533"></a>

## UAvaPlayableGroupManager::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 147 · function

```
void UAvaPlayableGroupManager::Shutdown()
```

AST · строки 147–157

```
149 Перебор — for (TPair<FName, TObjectPtr<UAvaPlayableGroupChannelManager>>& Pair : ChannelManagers)
151   Если (UAvaPlayableGroupChannelManager* const ChannelManager = Pair.Value)
153     Вызывает ChannelManager->Shutdown()
156 Вызывает UAvaGameInstance::GetOnEndPlay().RemoveAll(this)
```

<a id="sym-835534"></a>

## UAvaPlayableGroupManager::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 159 · function

```
void UAvaPlayableGroupManager::Tick(double InDeltaSeconds)
```

AST · строки 159–169

```
161 Вызывает SCOPE_TIME_GUARD(TEXT("UAvaPlayableGroupManager::Tick"))
162 Вызывает UpdateLevelStreaming()
163 Вызывает TickTransitions(InDeltaSeconds)
165 Если (SynchronizedEventDispatcher)
167   Вызывает SynchronizedEventDispatcher->DispatchEvents()
```

<a id="sym-835535"></a>

## UAvaPlayableGroupManager::PushSynchronizedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 171 · function

```
void UAvaPlayableGroupManager::PushSynchronizedEvent(FString && InEventSignature,TUniqueFunction<void ()> InFunction)
```

AST · строки 171–181

```
173 Если (SynchronizedEventDispatcher)
175   Вызывает SynchronizedEventDispatcher->PushEvent(MoveTemp(InEventSignature), MoveTemp(InFunction))
177 Иначе
177   Если (InFunction)
179     Вызывает InFunction()
```

<a id="sym-835536"></a>

## UAvaPlayableGroupManager::IsSynchronizedEventPushed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 183 · function

```
bool UAvaPlayableGroupManager::IsSynchronizedEventPushed(const FString & InEventSignature) const
```

AST · строки 183–191

```
185 Если (SynchronizedEventDispatcher)
187   Объявляет — const EAvaMediaSynchronizedEventState EventState = SynchronizedEventDispatcher->GetEventState(InEventSignature);
188   Возвращает EventState == EAvaMediaSynchronizedEventState::Pending || EventState == EAvaMediaSynchronizedEventState::Ready
190 Возвращает false
```

<a id="sym-835537"></a>

## UAvaPlayableGroupManager::FindOrAddChannelManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 193 · function

```
UAvaPlayableGroupChannelManager * UAvaPlayableGroupManager::FindOrAddChannelManager(const FName & InChannelName)
```

AST · строки 193–203

```
195 Объявляет — UAvaPlayableGroupChannelManager* ChannelManager = FindChannelManager(InChannelName);
196 Если (!ChannelManager)
198   Записывает в ChannelManager значение NewObject<UAvaPlayableGroupChannelManager>(this)
199   Записывает в ChannelManager->ChannelName значение InChannelName
200   Вызывает ChannelManagers.Add(InChannelName, ChannelManager)
202 Возвращает ChannelManager
```

<a id="sym-835538"></a>

## UAvaPlayableGroupManager::GetOrCreateSharedPlayableGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 205 · function

```
UAvaPlayableGroup * UAvaPlayableGroupManager::GetOrCreateSharedPlayableGroup(const FName & InChannelName,bool bInIsRemoteProxy)
```

AST · строки 205–222

```
207 Объявляет — using namespace UE::AvaMedia::PlayableGroupManager::Private;
209 Объявляет — UGameInstance* ExistingGameInstance = nullptr;
211 Объявляет — const FAvaBroadcastOutputChannel& BroadcastChannel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(InChannelName);
212 Если (HasLocalGameViewportOutput(BroadcastChannel) && !bInIsRemoteProxy)
214   Если (const UGameViewportClient* GameViewport = FindGameViewportClient())
216     Записывает в ExistingGameInstance значение GameViewport->GetGameInstance()
220 Объявляет — UAvaPlayableGroupChannelManager* ChannelManager = FindOrAddChannelManager(InChannelName);
221 Возвращает ChannelManager ? ChannelManager->GetOrCreatePlayableGroup(ExistingGameInstance, bInIsRemoteProxy) : nullptr
```

<a id="sym-835539"></a>

## UAvaPlayableGroupManager::RegisterForLevelStreamingUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 224 · function

```
void UAvaPlayableGroupManager::RegisterForLevelStreamingUpdate(UAvaPlayableGroup * InPlayableGroup)
```

AST · строки 224–230

```
226 Если (ensure(!bIsUpdatingStreaming))
228   Вызывает GroupsToUpdateStreaming.Add(InPlayableGroup)
```

<a id="sym-835540"></a>

## UAvaPlayableGroupManager::UnregisterFromLevelStreamingUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 232 · function

```
void UAvaPlayableGroupManager::UnregisterFromLevelStreamingUpdate(UAvaPlayableGroup * InPlayableGroup)
```

AST · строки 232–238

```
234 Если (!bIsUpdatingStreaming)
236   Вызывает GroupsToUpdateStreaming.Remove(InPlayableGroup)
```

<a id="sym-835541"></a>

## UAvaPlayableGroupManager::RegisterForTransitionTicking

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 240 · function

```
void UAvaPlayableGroupManager::RegisterForTransitionTicking(UAvaPlayableGroup * InPlayableGroup)
```

AST · строки 240–246

```
242 Если (ensure(!bIsTickingTransitions))
244   Вызывает GroupsToTickTransitions.Add(InPlayableGroup)
```

<a id="sym-835542"></a>

## UAvaPlayableGroupManager::UnregisterFromTransitionTicking

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 248 · function

```
void UAvaPlayableGroupManager::UnregisterFromTransitionTicking(UAvaPlayableGroup * InPlayableGroup)
```

AST · строки 248–254

```
250 Если (!bIsTickingTransitions)
252   Вызывает GroupsToTickTransitions.Remove(InPlayableGroup)
```

<a id="sym-835543"></a>

## UAvaPlayableGroupManager::GetPlayableGroups

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 256 · function

```
TArray<TWeakObjectPtr<UAvaPlayableGroup>> UAvaPlayableGroupManager::GetPlayableGroups(FName InChannelName) const
```

AST · строки 256–277

```
258 Объявляет — TArray<TWeakObjectPtr<UAvaPlayableGroup>> Groups;
259 Если (InChannelName.IsNone())
261   Перебор — for (const TPair<FName, TObjectPtr<UAvaPlayableGroupChannelManager>>& ChannelManager : ChannelManagers)
263     Если (ChannelManager.Value)
265       Вызывает ChannelManager.Value->GetPlayableGroups(Groups)
269 Иначе
271   Если (const UAvaPlayableGroupChannelManager* ChannelManager = FindChannelManager(InChannelName))
273     Вызывает ChannelManager->GetPlayableGroups(Groups)
276 Возвращает Groups
```

<a id="sym-835544"></a>

## UAvaPlayableGroupManager::FindPlayableGroupForWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 279 · function

```
UAvaPlayableGroup * UAvaPlayableGroupManager::FindPlayableGroupForWorld(const UWorld * InWorld) const
```

AST · строки 279–292

```
281 Перебор — for (const TPair<FName, TObjectPtr<UAvaPlayableGroupChannelManager>>& ChannelManager : ChannelManagers)
283   Если (ChannelManager.Value)
285     Если (UAvaPlayableGroup* PlayableGroup = ChannelManager.Value->FindPlayableGroupForWorld(InWorld))
287       Возвращает PlayableGroup
291 Возвращает nullptr
```

<a id="sym-835545"></a>

## UAvaPlayableGroupManager::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 294 · function

```
void UAvaPlayableGroupManager::BeginDestroy()
```

AST · строки 294–298

```
296 Вызывает Shutdown()
297 Вызывает Super::BeginDestroy()
```

<a id="sym-835546"></a>

## UAvaPlayableGroupManager::OnGameInstanceEndPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 300 · function

```
void UAvaPlayableGroupManager::OnGameInstanceEndPlay(UAvaGameInstance * InGameInstance,FName InChannelName)
```

AST · строки 300–337

```
302 Объявляет — FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannelMutable(InChannelName);
303 Если (!Channel.IsValidChannel())
305   Завершает вызов без значения
319 Если (const UAvaPlayableGroup* PlayableGroup = Channel.GetLastActivePlayableGroup())
321   Если (PlayableGroup->GetGameInstance() == InGameInstance)
323     Вызывает Channel.UpdateRenderTarget(nullptr, nullptr)
324     Вызывает Channel.UpdateAudioDevice(FAudioDeviceHandle())
330 Если (Channel.GetState() != EAvaBroadcastChannelState::Live)
332   Если (UTextureRenderTarget2D* const RenderTarget = Channel.GetCurrentRenderTarget(true))
334     Вызывает UE::AvaBroadcastRenderTargetMediaUtils::ClearRenderTarget(RenderTarget)
```

<a id="sym-835547"></a>

## UAvaPlayableGroupManager::UpdateLevelStreaming

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 339 · function

```
void UAvaPlayableGroupManager::UpdateLevelStreaming()
```

AST · строки 339–366

```
341 Объявляет — TGuardValue TransitionsTickGuard(bIsUpdatingStreaming, true);
342 Цикл — for (TSet<TWeakObjectPtr<UAvaPlayableGroup>>::TIterator GroupIterator(GroupsToUpdateStreaming); GroupIterator; ++GroupIterator)
344   Объявляет — const UAvaPlayableGroup* GroupToUpdate = GroupIterator->Get();
346   Если (GroupToUpdate && !GroupToUpdate->IsWorldPlaying())
349     Если (UWorld* PlayWorld = GroupToUpdate->GetPlayWorld())
352       Вызывает PlayWorld->UpdateLevelStreaming()
355       Если (!PlayWorld->HasStreamingLevelsToConsider())
357         Вызывает GroupIterator.RemoveCurrent()
361   Иначе
363     Вызывает GroupIterator.RemoveCurrent()
```

<a id="sym-835548"></a>

## UAvaPlayableGroupManager::TickTransitions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.cpp, строка 368 · function

```
void UAvaPlayableGroupManager::TickTransitions(double InDeltaSeconds)
```

AST · строки 368–386

```
370 Объявляет — TGuardValue TransitionsTickGuard(bIsTickingTransitions, true);
371 Цикл — for (TSet<TWeakObjectPtr<UAvaPlayableGroup>>::TIterator GroupIterator(GroupsToTickTransitions); GroupIterator; ++GroupIterator)
373   Объявляет — bool bHasTransitions = false;
374   Если (UAvaPlayableGroup* GroupToTick = GroupIterator->Get())
376     Вызывает GroupToTick->TickTransitions(InDeltaSeconds)
377     Записывает в bHasTransitions значение GroupToTick->HasTransitions()
381   Если (!bHasTransitions)
383     Вызывает GroupIterator.RemoveCurrent()
```

<a id="sym-835549"></a>

## UAvaPlayableGroupChannelManager::GetOrCreatePlayableGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 26 · prototype

```
UAvaPlayableGroup * UAvaPlayableGroupChannelManager::GetOrCreatePlayableGroup(UGameInstance * InExistingGameInstance,bool bInIsRemoteProxy)
```

[Разбор связанной реализации](symbols-0836.md#sym-835526)

<a id="sym-835550"></a>

## UAvaPlayableGroupChannelManager::GetPlayableGroupManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 28 · prototype

```
UAvaPlayableGroupManager * UAvaPlayableGroupChannelManager::GetPlayableGroupManager() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835527)

<a id="sym-835551"></a>

## UAvaPlayableGroupChannelManager::GetPlayableGroups

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 30 · prototype

```
void UAvaPlayableGroupChannelManager::GetPlayableGroups(TArray<TWeakObjectPtr<UAvaPlayableGroup>> & OutGroups) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835528)

<a id="sym-835552"></a>

## UAvaPlayableGroupChannelManager::FindPlayableGroupForWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 32 · prototype

```
UAvaPlayableGroup * UAvaPlayableGroupChannelManager::FindPlayableGroupForWorld(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835529)

<a id="sym-835553"></a>

## UAvaPlayableGroupChannelManager::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 36 · prototype

```
void UAvaPlayableGroupChannelManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-0836.md#sym-835531)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-835554"></a>

## UAvaPlayableGroupChannelManager::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 39 · prototype

```
void UAvaPlayableGroupChannelManager::Shutdown()
```

[Разбор связанной реализации](symbols-0836.md#sym-835530)

<a id="sym-835555"></a>

## UAvaPlayableGroupManager::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 65 · prototype

```
void UAvaPlayableGroupManager::Init()
```

[Разбор связанной реализации](symbols-0836.md#sym-835532)

<a id="sym-835556"></a>

## UAvaPlayableGroupManager::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 67 · prototype

```
void UAvaPlayableGroupManager::Shutdown()
```

[Разбор связанной реализации](symbols-0836.md#sym-835533)

<a id="sym-835557"></a>

## UAvaPlayableGroupManager::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 69 · prototype

```
void UAvaPlayableGroupManager::Tick(double InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0836.md#sym-835534)

<a id="sym-835558"></a>

## UAvaPlayableGroupManager::PushSynchronizedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 71 · prototype

```
void UAvaPlayableGroupManager::PushSynchronizedEvent(FString && InEventSignature,TUniqueFunction<void ()> InFunction)
```

[Разбор связанной реализации](symbols-0836.md#sym-835535)

<a id="sym-835559"></a>

## UAvaPlayableGroupManager::IsSynchronizedEventPushed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 73 · prototype

```
bool UAvaPlayableGroupManager::IsSynchronizedEventPushed(const FString & InEventSignature) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835536)

<a id="sym-835560"></a>

## UAvaPlayableGroupManager::FindChannelManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 75 · function

```
UAvaPlayableGroupChannelManager * UAvaPlayableGroupManager::FindChannelManager(const FName & InChannelName) const
```

AST · строки 75–79

```
77 Объявляет — const TObjectPtr<UAvaPlayableGroupChannelManager>* ChannelManager = ChannelManagers.Find(InChannelName);
78 Возвращает ChannelManager ? *ChannelManager : nullptr
```

<a id="sym-835561"></a>

## UAvaPlayableGroupManager::FindOrAddChannelManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 81 · prototype

```
UAvaPlayableGroupChannelManager * UAvaPlayableGroupManager::FindOrAddChannelManager(const FName & InChannelName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835537)

<a id="sym-835562"></a>

## UAvaPlayableGroupManager::GetOrCreateSharedPlayableGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 89 · prototype

```
UAvaPlayableGroup * UAvaPlayableGroupManager::GetOrCreateSharedPlayableGroup(const FName & InChannelName,bool bInIsRemoteProxy)
```

[Разбор связанной реализации](symbols-0836.md#sym-835538)

Комментарий исходника

```
@brief Returns the playable group for the given channel.
@param InChannelName Channel name, should correspond to a configured broadcast channel.
@param bInIsRemoteProxy Indicate if the implementation is local or remote.
@return Playable group.
```

<a id="sym-835563"></a>

## UAvaPlayableGroupManager::RegisterForLevelStreamingUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 91 · prototype

```
void UAvaPlayableGroupManager::RegisterForLevelStreamingUpdate(UAvaPlayableGroup * InPlayableGroup)
```

[Разбор связанной реализации](symbols-0836.md#sym-835539)

<a id="sym-835564"></a>

## UAvaPlayableGroupManager::UnregisterFromLevelStreamingUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 92 · prototype

```
void UAvaPlayableGroupManager::UnregisterFromLevelStreamingUpdate(UAvaPlayableGroup * InPlayableGroup)
```

[Разбор связанной реализации](symbols-0836.md#sym-835540)

<a id="sym-835565"></a>

## UAvaPlayableGroupManager::RegisterForTransitionTicking

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 94 · prototype

```
void UAvaPlayableGroupManager::RegisterForTransitionTicking(UAvaPlayableGroup * InPlayableGroup)
```

[Разбор связанной реализации](symbols-0836.md#sym-835541)

<a id="sym-835566"></a>

## UAvaPlayableGroupManager::UnregisterFromTransitionTicking

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 95 · prototype

```
void UAvaPlayableGroupManager::UnregisterFromTransitionTicking(UAvaPlayableGroup * InPlayableGroup)
```

[Разбор связанной реализации](symbols-0836.md#sym-835542)

<a id="sym-835567"></a>

## UAvaPlayableGroupManager::GetPlayableGroups

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 100 · prototype

```
TArray<TWeakObjectPtr<UAvaPlayableGroup>> UAvaPlayableGroupManager::GetPlayableGroups(FName InChannelName=NAME_None) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835543)

Комментарий исходника

```
Returns playable groups part of the given channel, or all playable groups if channel is None.
```

<a id="sym-835568"></a>

## UAvaPlayableGroupManager::FindPlayableGroupForWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 105 · prototype

```
UAvaPlayableGroup * UAvaPlayableGroupManager::FindPlayableGroupForWorld(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835544)

Комментарий исходника

```
Return the playable group corresponding to the given world.
```

<a id="sym-835569"></a>

## UAvaPlayableGroupManager::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 109 · prototype

```
void UAvaPlayableGroupManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-0836.md#sym-835545)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-835570"></a>

## UAvaPlayableGroupManager::OnGameInstanceEndPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 113 · prototype

```
void UAvaPlayableGroupManager::OnGameInstanceEndPlay(UAvaGameInstance * InGameInstance,FName InChannelName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835546)

Комментарий исходника

```
Move to UAvaGameInstancePlayableGroup
```

<a id="sym-835571"></a>

## UAvaPlayableGroupManager::UpdateLevelStreaming

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 115 · prototype

```
void UAvaPlayableGroupManager::UpdateLevelStreaming()
```

[Разбор связанной реализации](symbols-0836.md#sym-835547)

<a id="sym-835572"></a>

## UAvaPlayableGroupManager::TickTransitions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupManager.h, строка 117 · prototype

```
void UAvaPlayableGroupManager::TickTransitions(double InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0836.md#sym-835548)

<a id="sym-835573"></a>

## FAvaPlayableGroupSceneViewExtension::FAvaPlayableGroupSceneViewExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupSceneViewExtension.cpp, строка 8 · function

```
FAvaPlayableGroupSceneViewExtension::FAvaPlayableGroupSceneViewExtension(const FAutoRegister & InAutoReg)
```

AST · строки 8–11

```
9 Инициализирует — : FSceneViewExtensionBase(InAutoReg)
10 Пустое тело функции.
```

<a id="sym-835574"></a>

## FAvaPlayableGroupSceneViewExtension::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupSceneViewExtension.cpp, строка 13 · function

```
void FAvaPlayableGroupSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 13–30

```
15 Если (!InViewFamily.Scene)
17   Завершает вызов без значения
20 Объявляет — const UWorld* ViewWorld = InViewFamily.Scene->GetWorld();
21 Если (!ViewWorld)
23   Завершает вызов без значения
26 Если (UAvaPlayableGroup* ViewPlayableGroup = UAvaPlayableGroup::FindPlayableGroupForWorld(ViewWorld))
28   Вызывает ViewPlayableGroup->SetupView(InViewFamily, InView)
```

<a id="sym-835575"></a>

## FAvaPlayableGroupSceneViewExtension::FAvaPlayableGroupSceneViewExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupSceneViewExtension.h, строка 12 · prototype

```
FAvaPlayableGroupSceneViewExtension::FAvaPlayableGroupSceneViewExtension(const FAutoRegister & InAutoReg)
```

[Разбор связанной реализации](symbols-0836.md#sym-835573)

<a id="sym-835576"></a>

## FAvaPlayableGroupSceneViewExtension::~FAvaPlayableGroupSceneViewExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupSceneViewExtension.h, строка 13 · prototype

```
FAvaPlayableGroupSceneViewExtension::~FAvaPlayableGroupSceneViewExtension()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-835577"></a>

## FAvaPlayableGroupSceneViewExtension::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupSceneViewExtension.h, строка 15 · prototype

```
void FAvaPlayableGroupSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0836.md#sym-835574)

<a id="sym-835578"></a>

## UAvaPlayableGroupSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupSubsystem.cpp, строка 8 · function

```
void UAvaPlayableGroupSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

Передаёт управление Super::Initialize с аргументами Collection. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает Super::Initialize(Collection)
```

<a id="sym-835579"></a>

## UAvaPlayableGroupSubsystem::Deinitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupSubsystem.cpp, строка 13 · function

```
void UAvaPlayableGroupSubsystem::Deinitialize()
```

AST · строки 13–32

```
15 Если (PlayableGroupManager)
17   Объявляет — TArray<TWeakObjectPtr<UAvaPlayableGroup>> PlayableGroupsWeak = PlayableGroupManager->GetPlayableGroups();
18   Перебор — for (const TWeakObjectPtr<UAvaPlayableGroup>& PlayableGroupWeak : PlayableGroupsWeak)
20     Объявляет — UAvaGameViewportPlayableGroup* GameViewportPlayableGroup = Cast<UAvaGameViewportPlayableGroup>(PlayableGroupWeak.Get());
22     Если (GameViewportPlayableGroup && GameViewportPlayableGroup->GetGameInstance() == GetGameInstance())
24       Вызывает GameViewportPlayableGroup->DetachGameInstance()
29 Записывает в PlayableGroupManager значение nullptr
31 Вызывает Super::Deinitialize()
```

<a id="sym-835580"></a>

## UAvaPlayableGroupSubsystem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupSubsystem.h, строка 18 · prototype

```
void UAvaPlayableGroupSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0836.md#sym-835578)

Комментарий исходника

```
~ Begin UGameInstanceSubsystem
```

<a id="sym-835581"></a>

## UAvaPlayableGroupSubsystem::Deinitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableGroupSubsystem.h, строка 19 · prototype

```
void UAvaPlayableGroupSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0836.md#sym-835579)

<a id="sym-835582"></a>

## UE::AvaPlayableLibrary::Private::GetLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 16 · function

```
ULevel * UE::AvaPlayableLibrary::Private::GetLevel(const UObject * InWorldContextObject)
```

AST · строки 16–32

```
18 Если (!InWorldContextObject)
20   Возвращает nullptr
23 Объявляет — ULevel* Level = InWorldContextObject->GetTypedOuter<ULevel>();
24 Если (!Level && GEngine)
26   Если (const UWorld* World = GEngine->GetWorldFromContextObject(InWorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
28     Записывает в Level значение World->PersistentLevel
31 Возвращает Level
```

<a id="sym-835583"></a>

## UAvaPlayableLibrary::GetPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 36 · function

```
UAvaPlayable * UAvaPlayableLibrary::GetPlayable(const UObject * InWorldContextObject)
```

AST · строки 36–54

```
38 Объявляет — using namespace UE::AvaPlayableLibrary::Private;
39 Объявляет — ULevel* Level = GetLevel(InWorldContextObject);
40 Если (!Level)
42   Возвращает nullptr
45 Если (const UAvaPlayableAssetUserData* PlayableUserData = Level->GetAssetUserData<UAvaPlayableAssetUserData>())
47   Если (UAvaPlayable* Playable = PlayableUserData->PlayableWeak.Get())
49     Возвращает Playable
53 Возвращает nullptr
```

<a id="sym-835584"></a>

## UAvaPlayableLibrary::GetPlayableTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 56 · function

```
UAvaPlayableTransition * UAvaPlayableLibrary::GetPlayableTransition(const UAvaPlayable * InPlayable)
```

AST · строки 56–83

```
58 Если (!InPlayable)
60   Возвращает nullptr
63 Объявляет — UAvaPlayableGroup* PlayableGroup = InPlayable->GetPlayableGroup();
64 Если (!PlayableGroup)
66   Возвращает nullptr
69 Объявляет — UAvaPlayableTransition* FoundTransition = nullptr;
70 Вызывает PlayableGroup->ForEachPlayableTransition([&FoundTransition, InPlayable](UAvaPlayableTransition* InTransition) { if (InTransition->IsEnterPlayable(InPlayable) || InTransition->IsPlayingPlayable(InPlayable) || InTransition->IsExitPlayable(InPlayable)) { FoundTransition = InTransition; return false; } return true; })
82 Возвращает FoundTransition
```

<a id="sym-835585"></a>

## UAvaPlayableLibrary::GetPlayableTransition::__anon4a8a08620102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 71 · function

```
UAvaPlayableLibrary::GetPlayableTransition::__anon4a8a08620102(UAvaPlayableTransition* InTransition)
```

Лямбда AST · строки 71–80

```
70 Захват лямбды — [&FoundTransition, InPlayable]
72 Если (InTransition->IsEnterPlayable(InPlayable) || InTransition->IsPlayingPlayable(InPlayable) || InTransition->IsExitPlayable(InPlayable))
76   Записывает в FoundTransition значение InTransition
77   Возвращает false
79 Возвращает true
```

<a id="sym-835586"></a>

## UAvaPlayableLibrary::UpdatePlayableRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 85 · function

```
bool UAvaPlayableLibrary::UpdatePlayableRemoteControlValues(const UObject * InWorldContextObject)
```

AST · строки 85–104

```
87 Если (UAvaPlayable* Playable = GetPlayable(InWorldContextObject))
89   Если (UAvaPlayableTransition* Transition = GetPlayableTransition(Playable))
92     Объявляет — constexpr bool bIsEnterPlayable = true;
94     Если (const TSharedPtr<FAvaPlayableRemoteControlValues> RemoteControlValues = Transition->GetValuesForPlayable(Playable, bIsEnterPlayable))
96       Если (Playable->UpdateRemoteControlCommand(RemoteControlValues.ToSharedRef(), EAvaPlayableRCUpdateFlags::ExecuteControllerBehaviors) == EAvaPlayableCommandResult::Executed)
98         Возвращает true
103 Возвращает false
```

<a id="sym-835587"></a>

## UAvaPlayableLibrary::IsPlayableHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 106 · function

```
bool UAvaPlayableLibrary::IsPlayableHidden(const UObject * InWorldContextObject)
```

AST · строки 106–110

```
108 Объявляет — const UAvaPlayableLevelStreaming* LevelStreamingPlayable = Cast<UAvaPlayableLevelStreaming>(GetPlayable(InWorldContextObject));
109 Возвращает LevelStreamingPlayable ? LevelStreamingPlayable->GetShouldBeHidden() : false
```

<a id="sym-835588"></a>

## UAvaPlayableLibrary::SetPlayableHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 112 · function

```
bool UAvaPlayableLibrary::SetPlayableHidden(const UObject * InWorldContextObject,bool bInShouldBeHidden)
```

AST · строки 112–120

```
114 Если (UAvaPlayableLevelStreaming* LevelStreamingPlayable = Cast<UAvaPlayableLevelStreaming>(GetPlayable(InWorldContextObject)))
116   Вызывает LevelStreamingPlayable->SetShouldBeHidden(bInShouldBeHidden)
117   Возвращает true
119 Возвращает false
```

<a id="sym-835589"></a>

## FAvaPlayableSyncEventLatentAction::FAvaPlayableSyncEventLatentAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 130 · function

```
FAvaPlayableSyncEventLatentAction::FAvaPlayableSyncEventLatentAction(const FLatentActionInfo & InLatentInfo,UAvaPlayable * InPlayable,const FString & InEventSignature,bool & InSuccess)
```

AST · строки 130–164

```
131 Инициализирует — : ExecutionFunction(InLatentInfo.ExecutionFunction) , OutputLink(InLatentInfo.Linkage) , CallbackTarget(InLatentInfo.CallbackTarget) , TimeRemaining(10.0) , OutSuccess(InSuccess)
137 Если (UAvaPlayableGroup* Group = (InPlayable ? InPlayable->GetPlayableGroup() : nullptr))
140   Объявляет — const FString PlayableId = InPlayable->GetInstanceId().IsValid() ? InPlayable->GetInstanceId().ToString() : InPlayable->GetSourceAssetPath().ToString();
143   Объявляет — FString PlayableEventSignature = FString(TEXT("PlayableSyncEvent_")) + PlayableId + FString(TEXT("_")) + InEventSignature;
145   Если (!Group->IsSynchronizedEventPushed(PlayableEventSignature))
147     Записывает в SyncFence значение MakeShared<bool>(false)
148     Объявляет — TWeakPtr<bool> SyncFenceWeak = SyncFence;
150     Объявляет — auto SyncEventHandler = [SyncFenceWeak]() { if (TSharedPtr<bool> SyncFencePtr = SyncFenceWeak.Pin()) { *SyncFencePtr = true; } };
159     Записывает в EventSignature значение PlayableEventSignature
161     Вызывает Group->PushSynchronizedEvent(MoveTemp(PlayableEventSignature), MoveTemp(SyncEventHandler))
```

<a id="sym-835590"></a>

## FAvaPlayableSyncEventLatentAction::FAvaPlayableSyncEventLatentAction::__anon4a8a08620202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 151 · function

```
FAvaPlayableSyncEventLatentAction::FAvaPlayableSyncEventLatentAction::__anon4a8a08620202()
```

Лямбда AST · строки 151–156

```
150 Захват лямбды — [SyncFenceWeak]
152 Если (TSharedPtr<bool> SyncFencePtr = SyncFenceWeak.Pin())
154   Записывает в *SyncFencePtr значение true
```

<a id="sym-835591"></a>

## FAvaPlayableSyncEventLatentAction::FailedOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 166 · function

```
void FAvaPlayableSyncEventLatentAction::FailedOperation(FLatentResponse & InResponse) const
```

AST · строки 166–170

```
168 Записывает в OutSuccess значение false
169 Вызывает InResponse.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-835592"></a>

## FAvaPlayableSyncEventLatentAction::UpdateOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 173 · function

```
void FAvaPlayableSyncEventLatentAction::UpdateOperation(FLatentResponse & InResponse)
```

AST · строки 173–194

```
175 Если (!SyncFence)
177   Вызывает FailedOperation(InResponse)
180 Если (*SyncFence)
182   Записывает в OutSuccess значение true
183   Вызывает InResponse.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
184   Завершает вызов без значения
188 Обновляет TimeRemaining операцией -= с InResponse.ElapsedTime()
189 Если (TimeRemaining <= 0.0f)
191   Вызывает UE_LOGF(LogAvaPlayable, Warning, "Playable Sync Event %ls: Timed out", *EventSignature)
192   Вызывает FailedOperation(InResponse)
```

<a id="sym-835593"></a>

## FAvaPlayableSyncEventLatentAction::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 197 · function

```
FString FAvaPlayableSyncEventLatentAction::GetDescription() const
```

AST · строки 197–200

```
199 Возвращает FString::Printf(TEXT("Playable Sync Event: %s"), *EventSignature)
```

<a id="sym-835594"></a>

## UAvaPlayableLibrary::PlayableSyncEventLatent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableLibrary.cpp, строка 227 · function

```
void UAvaPlayableLibrary::PlayableSyncEventLatent(const UObject * InWorldContextObject,FLatentActionInfo InLatentInfo,const FString & InEventSignature,bool & bInSuccess)
```

AST · строки 227–245

```
229 Записывает в bInSuccess значение false
231 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(InWorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
232 Объявляет — UAvaPlayable* Playable = GetPlayable(InWorldContextObject);
234 Если (!World || !Playable)
236   Завершает вызов без значения
239 Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
240 Если (LatentManager.FindExistingAction<FAvaPlayableSyncEventLatentAction>(InLatentInfo.CallbackTarget, InLatentInfo.UUID) == nullptr)
242   Объявляет — FAvaPlayableSyncEventLatentAction* NewAction = new FAvaPlayableSyncEventLatentAction(InLatentInfo, Playable, InEventSignature, bInSuccess);
243   Вызывает LatentManager.AddNewAction(InLatentInfo.CallbackTarget, InLatentInfo.UUID, NewAction)
```

<a id="sym-835595"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaPlayableRemoteControl)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-835596"></a>

## UE::AvaPlayableRemoteControl::Private::CastEntity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 29 · function

```
TSharedPtr<TCopyQualifiersFromTo_T<From,To>> UE::AvaPlayableRemoteControl::Private::CastEntity(const TSharedPtr<From> & InEntity)
```

AST · строки 29–37

```
31 Объявляет — const UScriptStruct* EntityStruct = InEntity.IsValid() ? InEntity->GetStruct() : nullptr;
32 Если (EntityStruct && EntityStruct->IsChildOf(To::StaticStruct()))
34   Возвращает StaticCastSharedPtr<TCopyQualifiersFromTo_T<From, To>>(InEntity)
36 Возвращает nullptr
```

<a id="sym-835597"></a>

## UE::AvaPlayableRemoteControl::Private::ResolveObjectPropertyForReadOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 39 · function

```
bool UE::AvaPlayableRemoteControl::Private::ResolveObjectPropertyForReadOnly(UObject * Object,FRCFieldPathInfo PropertyPath,FRCObjectReference & OutObjectRef,FString & OutErrorText)
```

AST · строки 39–66

```
41 Если (!Object)
43   Записывает в OutErrorText значение FString::Printf(TEXT("Invalid object to resolve property '%s'"), *PropertyPath.GetFieldName().ToString())
44   Возвращает false
47 Объявляет — bool bSuccess = true;
49 Если (PropertyPath.GetSegmentCount() != 0)
51   Если (PropertyPath.Resolve(Object))
53     Записывает в OutObjectRef значение FRCObjectReference{ERCAccess::READ_ACCESS, Object, MoveTemp(PropertyPath)}
55   Иначе
57     Записывает в OutErrorText значение FString::Printf(TEXT("Object property: %s could not be resolved on object: %s"), *PropertyPath.GetFieldName().ToString(), *Object->GetPathName())
58     Записывает в bSuccess значение false
61 Иначе
63   Записывает в OutObjectRef значение FRCObjectReference{ERCAccess::READ_ACCESS, Object}
65 Возвращает bSuccess
```

<a id="sym-835598"></a>

## UE::AvaPlayableRemoteControl::Private::GetObjectRef

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 68 · function

```
bool UE::AvaPlayableRemoteControl::Private::GetObjectRef(const TSharedPtr<const FRemoteControlProperty> & InField,const ERCAccess InAccess,FRCObjectReference & OutObjectRef)
```

AST · строки 68–107

```
70 Если (!InField.IsValid())
72   Возвращает false
74 Если (UObject* FieldBoundObject = InField->GetBoundObject(); IsValid(FieldBoundObject))
76   Объявляет — FString ErrorText;
77   Объявляет — bool bSuccess = false;
79   Если (InAccess == ERCAccess::READ_ACCESS)
84     Записывает в bSuccess значение ResolveObjectPropertyForReadOnly(FieldBoundObject, InField->FieldPathInfo, OutObjectRef, ErrorText)
86   Иначе
88     Записывает в bSuccess значение IRemoteControlModule::Get().ResolveObjectProperty(InAccess, FieldBoundObject, InField->FieldPathInfo, OutObjectRef, &ErrorText)
91   Если (bSuccess)
93     Возвращает true
96   Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Couldn\'t resolve object property \"%ls\" in object \"%ls\": %ls", *InField->FieldName.ToString(), *FieldBoundObject->GetPathName(), *ErrorText)
100 Иначе
102   Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Couldn\'t resolve object property \"%ls\": Invalid Field Bound Object.", *InField->FieldName.ToString())
106 Возвращает false
```

<a id="sym-835599"></a>

## UE::AvaPlayableRemoteControl::Private::HasAccess

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 109 · function

```
bool UE::AvaPlayableRemoteControl::Private::HasAccess(const TSharedPtr<const FRemoteControlEntity> & InRemoteControlEntity,const ERCAccess InAccess,FString & OutErrorText)
```

AST · строки 109–138

```
111 Объявляет — using namespace UE::AvaPlayableRemoteControl::Private;
113 Если (!InRemoteControlEntity.IsValid())
115   Записывает в OutErrorText значение TEXT("Entity is null")
116   Возвращает false
119 Объявляет — TSharedPtr<const FRemoteControlProperty> Field = CastEntity<FRemoteControlProperty>(InRemoteControlEntity);
120 Если (!Field.IsValid())
122   Записывает в OutErrorText значение FString::Printf(TEXT("Wrong Entity type \"%s\", expected \"%s\"."), *GetNameSafe(InRemoteControlEntity->GetStruct()), *GetNameSafe(FRemoteControlProperty::StaticStruct()))
123   Возвращает false
126 Если (UObject* FieldBoundObject = Field->GetBoundObject(); IsValid(FieldBoundObject))
128   Объявляет — FRCObjectReference DummyObjectRef;
129   Если (InAccess == ERCAccess::READ_ACCESS)
131     Возвращает ResolveObjectPropertyForReadOnly(FieldBoundObject, Field->FieldPathInfo, DummyObjectRef, OutErrorText)
133   Возвращает IRemoteControlModule::Get().ResolveObjectProperty(InAccess, FieldBoundObject, Field->FieldPathInfo, DummyObjectRef, &OutErrorText)
136 Записывает в OutErrorText значение TEXT("Invalid bound object")
137 Возвращает false
```

<a id="sym-835600"></a>

## UE::AvaPlayableRemoteControl::HasReadAccess

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 141 · function

```
bool UE::AvaPlayableRemoteControl::HasReadAccess(const TSharedPtr<const FRemoteControlEntity> & InRemoteControlEntity,FString & OutErrorText)
```

Границы Ctags · строки 141–145

```
143 Объявляет — using namespace UE::AvaPlayableRemoteControl::Private;
144 Возвращает HasAccess(InRemoteControlEntity, ERCAccess::READ_ACCESS, OutErrorText)
```

<a id="sym-835601"></a>

## UE::AvaPlayableRemoteControl::HasWriteAccess

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 147 · function

```
bool UE::AvaPlayableRemoteControl::HasWriteAccess(const TSharedPtr<const FRemoteControlEntity> & InRemoteControlEntity,FString & OutErrorText)
```

Границы Ctags · строки 147–151

```
149 Объявляет — using namespace UE::AvaPlayableRemoteControl::Private;
150 Возвращает HasAccess(InRemoteControlEntity, ERCAccess::WRITE_ACCESS, OutErrorText)
```

<a id="sym-835602"></a>

## UE::AvaPlayableRemoteControl::GetValueOfEntity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 153 · function

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::GetValueOfEntity(const TSharedPtr<const FRemoteControlEntity> & InRemoteControlEntity,TArray<uint8> & OutValue)
```

Границы Ctags · строки 153–172

```
155 Объявляет — using namespace UE::AvaPlayableRemoteControl::Private;
156 Вызывает OutValue.Reset()
158 Объявляет — TSharedPtr<const FRemoteControlProperty> Field = CastEntity<FRemoteControlProperty>(InRemoteControlEntity);
159 Если (!Field.IsValid())
161   Возвращает EAvaPlayableRemoteControlResult::InvalidParameter
164 Объявляет — FRCObjectReference ObjectRef;
165 Если (!GetObjectRef(Field, ERCAccess::READ_ACCESS, ObjectRef))
167   Возвращает EAvaPlayableRemoteControlResult::ReadAccessDenied
169 Объявляет — FMemoryWriter Writer = FMemoryWriter(OutValue);
170 Объявляет — FJsonStructSerializerBackend WriterBackend = FJsonStructSerializerBackend(Writer, EStructSerializerBackendFlags::Default);
171 Возвращает IRemoteControlModule::Get().GetObjectProperties(ObjectRef, WriterBackend) ? EAvaPlayableRemoteControlResult::Completed : EAvaPlayableRemoteControlResult::ReadPropertyFailed
```

<a id="sym-835603"></a>

## UE::AvaPlayableRemoteControl::GetValueOfEntity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 174 · function

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::GetValueOfEntity(const TSharedPtr<const FRemoteControlEntity> & InRemoteControlEntity,FString & OutValue)
```

Границы Ctags · строки 174–180

```
176 Объявляет — TArray<uint8> ValueAsBytes;
177 Объявляет — const EAvaPlayableRemoteControlResult Result = GetValueOfEntity(InRemoteControlEntity, ValueAsBytes);
178 Вызывает AvaMediaSerializationUtils::JsonValueConversion::BytesToString(ValueAsBytes, OutValue)
179 Возвращает Result
```

<a id="sym-835604"></a>

## UE::AvaPlayableRemoteControl::SetValueOfEntity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 182 · function

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::SetValueOfEntity(const TSharedPtr<FRemoteControlEntity> & InRemoteControlEntity,const TArrayView<const uint8> & InValue)
```

Границы Ctags · строки 182–269

```
184 Объявляет — using namespace UE::AvaPlayableRemoteControl::Private;
186 Объявляет — TSharedPtr<FRemoteControlProperty> Field = CastEntity<FRemoteControlProperty>(InRemoteControlEntity);
187 Если (!Field.IsValid())
189   Возвращает EAvaPlayableRemoteControlResult::InvalidParameter
192 Объявляет — FRCObjectReference ObjectRefRead;
193 Если (GetObjectRef(Field, ERCAccess::READ_ACCESS, ObjectRefRead))
195   Объявляет — TArray<uint8> CurrentValueAsBytes;
196   Объявляет — FMemoryWriter Writer(CurrentValueAsBytes);
197   Объявляет — FJsonStructSerializerBackend WriterBackend = FJsonStructSerializerBackend(Writer, EStructSerializerBackendFlags::Default);
198   Если (IRemoteControlModule::Get().GetObjectProperties(ObjectRefRead, WriterBackend))
200     Если (CurrentValueAsBytes == InValue)
203       Возвращает EAvaPlayableRemoteControlResult::UpToDate
208 Объявляет — FRCObjectReference ObjectRefWrite;
209 Если (!GetObjectRef(Field, ERCAccess::WRITE_ACCESS, ObjectRefWrite))
211   Возвращает EAvaPlayableRemoteControlResult::WriteAccessDenied
214 Объявляет — FMemoryReaderView Reader(InValue);
215 Объявляет — FJsonStructDeserializerBackend ReaderBackend = FJsonStructDeserializerBackend(Reader);
221 Объявляет — const bool bDeserializationSucceeded = IRemoteControlModule::Get().SetObjectProperties(ObjectRefWrite, ReaderBackend, ERCPayloadType::Json);
223 Если (!bDeserializationSucceeded && !ReaderBackend.GetLastErrorMessage().IsEmpty())
225   Объявляет — UObject* FieldBoundObject = Field->GetBoundObject();
226   Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Couldn\'t set object property \"%ls\" in object \"%ls\" - Deserializer Error: %ls", *Field->FieldName.ToString(), IsValid(FieldBoundObject) ? *FieldBoundObject->GetPathName() : TEXT("[InvalidFieldBoundObject]"), *ReaderBackend.GetLastErrorMessage())
232 Ветка препроцессора — #if WITH_EDITOR
233   Объявляет — UObject* const Object = ObjectRefWrite.Object.Get();
234   Если (bDeserializationSucceeded && IsValid(Object))
236     Объявляет — FEditPropertyChain EditPropertyChain;
237     Вызывает ObjectRefWrite.PropertyPathInfo.ToEditPropertyChain(EditPropertyChain)
241     Если (!EditPropertyChain.IsEmpty())
243       Объявляет — FPropertyChangedEvent PropertyEvent = ObjectRefWrite.PropertyPathInfo.ToPropertyChangedEvent(EPropertyChangeType::ValueSet);
245       Объявляет — FPropertyChangedChainEvent ChainEvent(EditPropertyChain, PropertyEvent);
247       Объявляет — TArray<TMap<FString, int32>> ArrayIndicesPerObject;
249       Объявляет — TMap<FString, int32> ArrayIndices;
250       Вызывает ArrayIndices.Reserve(ObjectRefWrite.PropertyPathInfo.Segments.Num())
252       Перебор — for (FRCFieldPathSegment& Segment : ObjectRefWrite.PropertyPathInfo.Segments)
254         Вызывает ArrayIndices.Add(Segment.Name.ToString(), Segment.ArrayIndex)
257       Вызывает ArrayIndicesPerObject.Add(MoveTemp(ArrayIndices))
260       Записывает в ChainEvent.ObjectIteratorIndex значение 0
261       Вызывает ChainEvent.SetArrayIndexPerObject(ArrayIndicesPerObject)
263       Вызывает Object->PostEditChangeChainProperty(ChainEvent)
268 Возвращает bDeserializationSucceeded ? EAvaPlayableRemoteControlResult::Completed : EAvaPlayableRemoteControlResult::WritePropertyFailed
```

<a id="sym-835605"></a>

## UE::AvaPlayableRemoteControl::SetValueOfEntity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 271 · function

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::SetValueOfEntity(const TSharedPtr<FRemoteControlEntity> & InRemoteControlEntity,const FString & InValue)
```

Границы Ctags · строки 271–274

```
273 Возвращает SetValueOfEntity(InRemoteControlEntity, AvaMediaSerializationUtils::JsonValueConversion::ValueToConstBytesView(InValue))
```

<a id="sym-835606"></a>

## UE::AvaPlayableRemoteControl::GetValueOfController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 276 · function

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::GetValueOfController(URCVirtualPropertyBase * InController,TArray<uint8> & OutValue)
```

Границы Ctags · строки 276–289

```
278 Вызывает OutValue.Reset()
280 Если (!InController)
282   Возвращает EAvaPlayableRemoteControlResult::InvalidParameter
285 Объявляет — FMemoryWriter Writer = FMemoryWriter(OutValue);
286 Объявляет — FJsonStructSerializerBackend WriterBackend = FJsonStructSerializerBackend(Writer, EStructSerializerBackendFlags::Default);
287 Вызывает InController->SerializeToBackend(WriterBackend)
288 Возвращает EAvaPlayableRemoteControlResult::Completed
```

<a id="sym-835607"></a>

## UE::AvaPlayableRemoteControl::GetValueOfController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 291 · function

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::GetValueOfController(URCVirtualPropertyBase * InController,FString & OutValue)
```

Границы Ctags · строки 291–298

```
293 Объявляет — TArray<uint8> ValueAsBytes;
294 Объявляет — const EAvaPlayableRemoteControlResult Result = GetValueOfController(InController, ValueAsBytes);
296 Вызывает AvaMediaSerializationUtils::JsonValueConversion::BytesToString(ValueAsBytes, OutValue)
297 Возвращает Result
```

<a id="sym-835608"></a>

## UE::AvaPlayableRemoteControl::SetValueOfController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 300 · function

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::SetValueOfController(URCVirtualPropertyBase * InController,const TArrayView<const uint8> & InValue)
```

Границы Ctags · строки 300–311

```
302 Если (!InController)
304   Возвращает EAvaPlayableRemoteControlResult::InvalidParameter
308 Объявляет — FMemoryReaderView Reader(InValue);
309 Объявляет — FJsonStructDeserializerBackend ReaderBackend = FJsonStructDeserializerBackend(Reader);
310 Возвращает InController->DeserializeFromBackend(ReaderBackend) ? EAvaPlayableRemoteControlResult::Completed : EAvaPlayableRemoteControlResult::WritePropertyFailed
```

<a id="sym-835609"></a>

## UE::AvaPlayableRemoteControl::SetValueOfController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 313 · function

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::SetValueOfController(URCVirtualPropertyBase * InController,const FString & InValue)
```

Границы Ctags · строки 313–316

```
315 Возвращает SetValueOfController(InController, AvaMediaSerializationUtils::JsonValueConversion::ValueToConstBytesView(InValue))
```

<a id="sym-835610"></a>

## UE::AvaPlayableRemoteControl::SetValueOfController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 318 · function

```
EAvaPlayableRemoteControlResult UE::AvaPlayableRemoteControl::SetValueOfController(URCVirtualPropertyBase * InController,const FString & InValue,bool bInBehaviorsEnabled)
```

Границы Ctags · строки 318–327

```
320 Если (bInBehaviorsEnabled)
322   Возвращает SetValueOfController(InController, InValue)
325 Объявляет — FScopedPushControllerBehavioursEnable PushBehavioursEnable(InController, false);
326 Возвращает SetValueOfController(InController, InValue)
```

<a id="sym-835611"></a>

## UE::AvaPlayableRemoteControl::EnumToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 329 · function

```
FString UE::AvaPlayableRemoteControl::EnumToString(EAvaPlayableRemoteControlResult InValue)
```

Границы Ctags · строки 329–332

```
331 Возвращает StaticEnum<EAvaPlayableRemoteControlResult>()->GetNameStringByValue(static_cast<int64>(InValue))
```

<a id="sym-835612"></a>

## UE::AvaPlayableRemoteControl::FScopedPushControllerBehavioursEnable::FScopedPushControllerBehavioursEnable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 336 · function

```
UE::AvaPlayableRemoteControl::FScopedPushControllerBehavioursEnable::FScopedPushControllerBehavioursEnable(URCVirtualPropertyBase * InVirtualProperty,bool bInBehavioursEnabled)
```

AST · строки 336–351

```
337 Инициализирует — : VirtualProperty(InVirtualProperty)
339 Если (URCController* const Controller = Cast<URCController>(InVirtualProperty))
341   Вызывает PreviousBehavioursEnabled.Reserve(Controller->GetBehaviors().Num())
342   Перебор — for (URCBehaviour* const Behavior : Controller->GetBehaviors())
344     Если (Behavior)
346       Вызывает PreviousBehavioursEnabled.Add(Behavior->bIsEnabled)
347       Записывает в Behavior->bIsEnabled значение bInBehavioursEnabled
```

<a id="sym-835613"></a>

## UE::AvaPlayableRemoteControl::FScopedPushControllerBehavioursEnable::~FScopedPushControllerBehavioursEnable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControl.cpp, строка 353 · function

```
UE::AvaPlayableRemoteControl::FScopedPushControllerBehavioursEnable::~FScopedPushControllerBehavioursEnable()
```

AST · строки 353–366

```
355 Если (URCController* const Controller = Cast<URCController>(VirtualProperty))
357   Объявляет — int32 BehaviourIndex = 0;
358   Перебор — for (URCBehaviour* const Behavior : Controller->GetBehaviors())
360     Если (Behavior)
362       Записывает в Behavior->bIsEnabled значение PreviousBehavioursEnabled[BehaviourIndex++]
```

<a id="sym-835614"></a>

## FAvaPlayableRemoteControlPresetInfo::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfo.cpp, строка 10 · function

```
void FAvaPlayableRemoteControlPresetInfo::Refresh(const URemoteControlPreset * InRemoteControlPreset)
```

AST · строки 10–65

```
12 Вызывает EntitiesControlledByController.Reset()
13 Вызывает OverlappingControllers.Reset()
15 Если (IsValid(InRemoteControlPreset))
17   Записывает в PresetId значение InRemoteControlPreset->GetPresetId()
20   Объявляет — TSet<FGuid> TmpControlledEntities;
21   Вызывает TmpControlledEntities.Reserve(EntitiesControlledByController.GetAllocatedSize())
23   Объявляет — const TArray<URCVirtualPropertyBase*> Controllers = InRemoteControlPreset->GetControllers();
24   Перебор — for (const URCVirtualPropertyBase* Controller : Controllers)
26     Если (!Controller)
28       Переходит к следующей итерации — continue;
31     Вызывает TmpControlledEntities.Reset()
33     Если (!UE::RCCustomControllers::GetEntitiesControlledByController(InRemoteControlPreset, Controller, TmpControlledEntities))
35       Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Warning, "Failed to get controlled entities for controller \"%ls\" (id:%ls).", *Controller->DisplayName.ToString(), *Controller->Id.ToString())
39     Если (!TmpControlledEntities.IsEmpty())
42       Перебор — for (const FGuid& EntityId : TmpControlledEntities)
44         Объявляет — auto& EntityInfo = EntitiesControlledByController.FindOrAdd(EntityId);
47         Если (!FAvaPlayableRemoteControlValues::ShouldIgnoreController(Controller))
49           Вызывает EntityInfo.ControlledBy.AddUnique(Controller->Id)
50           Если (EntityInfo.ControlledBy.Num() > 1)
52             Вызывает OverlappingControllers.Append(EntityInfo.ControlledBy)
59 Иначе
61   Вызывает PresetId.Invalidate()
64 Записывает в bDirty значение false
```

<a id="sym-835615"></a>

## IAvaPlayableRemoteControlPresetInfoCache::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 10 · function

```
IAvaPlayableRemoteControlPresetInfoCache & IAvaPlayableRemoteControlPresetInfoCache::Get()
```

Границы Ctags · строки 10–13

```
12 Возвращает IAvaMediaModule::Get().GetPlayableRemoteControlPresetInfoCache()
```

<a id="sym-835616"></a>

## FAvaPlayableRemoteControlPresetInfoCache::GetRemoteControlPresetInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 15 · function

```
TSharedPtr<FAvaPlayableRemoteControlPresetInfo> FAvaPlayableRemoteControlPresetInfoCache::GetRemoteControlPresetInfo(const FSoftObjectPath & InAssetPath,const URemoteControlPreset * InRemoteControlPreset)
```

AST · строки 15–44

```
17 Если (InAssetPath.IsNull())
19   Возвращает nullptr
22 Вызывает OrderQueue.Remove(InAssetPath)
23 Вызывает OrderQueue.Add(InAssetPath)
25 Если (TSharedPtr<FAvaPlayableRemoteControlPresetInfo>* ExistingEntry = PresetInfoCache.Find(InAssetPath))
27   Если (ExistingEntry->IsValid())
29     Если ((*ExistingEntry)->IsDirty())
31       Вызывает (*ExistingEntry)->Refresh(InRemoteControlPreset)
33     Возвращает *ExistingEntry
37 Объявляет — TSharedPtr<FAvaPlayableRemoteControlPresetInfo> NewPresetInfo = MakeShared<FAvaPlayableRemoteControlPresetInfo>();
38 Вызывает NewPresetInfo->Refresh(InRemoteControlPreset)
40 Вызывает PresetInfoCache.Add(InAssetPath, NewPresetInfo)
41 Вызывает TrimCache()
43 Возвращает NewPresetInfo
```

<a id="sym-835617"></a>

## FAvaPlayableRemoteControlPresetInfoCache::Flush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 46 · function

```
void FAvaPlayableRemoteControlPresetInfoCache::Flush(const FSoftObjectPath & InAssetPath)
```

AST · строки 46–55

```
48 Если (const TSharedPtr<FAvaPlayableRemoteControlPresetInfo>* ExistingEntry = PresetInfoCache.Find(InAssetPath))
50   Если (ExistingEntry->GetSharedReferenceCount() <= 1)
52     Вызывает RemoveEntry(InAssetPath)
```

<a id="sym-835618"></a>

## FAvaPlayableRemoteControlPresetInfoCache::Flush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 57 · function

```
void FAvaPlayableRemoteControlPresetInfoCache::Flush()
```

AST · строки 57–63

```
59 Вызывает RemoveEntries([](const FSoftObjectPath& InAssetPath, const TSharedPtr<FAvaPlayableRemoteControlPresetInfo>& InPresetInfo) { return InPresetInfo.GetSharedReferenceCount() <= 1; })
```

<a id="sym-835619"></a>

## FAvaPlayableRemoteControlPresetInfoCache::Flush::__anon3eaf316d0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 60 · function

```
FAvaPlayableRemoteControlPresetInfoCache::Flush::__anon3eaf316d0102(const FSoftObjectPath& InAssetPath, const TSharedPtr<FAvaPlayableRemoteControlPresetInfo>& InPresetInfo)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — []
61 Возвращает InPresetInfo.GetSharedReferenceCount() <= 1
```

<a id="sym-835620"></a>

## FAvaPlayableRemoteControlPresetInfoCache::GetMaximumCacheSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 65 · function

```
int32 FAvaPlayableRemoteControlPresetInfoCache::GetMaximumCacheSize()
```

AST · строки 65–68

```
67 Возвращает 100
```

<a id="sym-835621"></a>

## FAvaPlayableRemoteControlPresetInfoCache::TrimCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 70 · function

```
void FAvaPlayableRemoteControlPresetInfoCache::TrimCache()
```

AST · строки 70–82

```
72 Объявляет — const int32 MaximumCacheSize = GetMaximumCacheSize();
73 Если (MaximumCacheSize > 0)
75   Цикл с условием — while (OrderQueue.Num() > MaximumCacheSize)
78     Вызывает PresetInfoCache.Remove(OrderQueue[0])
79     Вызывает OrderQueue.RemoveAt(0)
```

<a id="sym-835622"></a>

## FAvaPlayableRemoteControlPresetInfoCache::RemoveEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 84 · function

```
void FAvaPlayableRemoteControlPresetInfoCache::RemoveEntry(const FSoftObjectPath & InAssetPath)
```

AST · строки 84–88

```
86 Вызывает OrderQueue.Remove(InAssetPath)
87 Вызывает PresetInfoCache.Remove(InAssetPath)
```

<a id="sym-835623"></a>

## FAvaPlayableRemoteControlPresetInfoCache::RemoveEntries

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 90 · function

```
void FAvaPlayableRemoteControlPresetInfoCache::RemoveEntries(TFunctionRef<bool (const FSoftObjectPath &,const TSharedPtr<FAvaPlayableRemoteControlPresetInfo> &)> InRemovePredicate)
```

AST · строки 90–100

```
92 Цикл — for (TMap<FSoftObjectPath, TSharedPtr<FAvaPlayableRemoteControlPresetInfo>>::TIterator EntryIt = PresetInfoCache.CreateIterator(); EntryIt; ++EntryIt)
94   Если (InRemovePredicate(EntryIt.Key(), EntryIt.Value()))
96     Вызывает OrderQueue.Remove(EntryIt.Key())
97     Вызывает EntryIt.RemoveCurrent()
```

<a id="sym-835624"></a>

## FAvaPlayableRemoteControlPresetInfoCache::OnPackageSaved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 102 · function

```
void FAvaPlayableRemoteControlPresetInfoCache::OnPackageSaved(const FString & InPackageFileName,UPackage * InPackage,FObjectPostSaveContext InObjectSaveContext)
```

AST · строки 102–110

```
104 Если (InObjectSaveContext.IsProceduralSave())
106   Завершает вызов без значения
109 Вызывает OnPackageModified(InPackage->GetFName())
```

<a id="sym-835625"></a>

## FAvaPlayableRemoteControlPresetInfoCache::OnAvaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 112 · function

```
void FAvaPlayableRemoteControlPresetInfoCache::OnAvaSyncPackageModified(IAvaMediaSyncProvider * InAvaMediaSyncProvider,const FName & InPackageName)
```

AST · строки 112–119

```
114 Вызывает UE_LOGF(LogAvaMedia, Verbose, "A sync operation has touched the package \"%ls\" on disk. Remote Control Preset Info Cache notified.", *InPackageName.ToString())
118 Вызывает OnPackageModified(InPackageName)
```

<a id="sym-835626"></a>

## FAvaPlayableRemoteControlPresetInfoCache::OnAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 121 · function

```
void FAvaPlayableRemoteControlPresetInfoCache::OnAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 121–128

```
124 Вызывает RemoveEntries([PackageName = InAssetData.PackageName](const FSoftObjectPath& InAssetPath, const TSharedPtr<FAvaPlayableRemoteControlPresetInfo>& InPresetInfo) { return InAssetPath.GetLongPackageFName() == PackageName; })
```

<a id="sym-835627"></a>

## FAvaPlayableRemoteControlPresetInfoCache::OnAssetRemoved::__anon3eaf316d0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 125 · function

```
FAvaPlayableRemoteControlPresetInfoCache::OnAssetRemoved::__anon3eaf316d0202(const FSoftObjectPath& InAssetPath, const TSharedPtr<FAvaPlayableRemoteControlPresetInfo>& InPresetInfo)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [PackageName = InAssetData.PackageName]
126 Возвращает InAssetPath.GetLongPackageFName() == PackageName
```

<a id="sym-835628"></a>

## FAvaPlayableRemoteControlPresetInfoCache::OnPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.cpp, строка 130 · function

```
void FAvaPlayableRemoteControlPresetInfoCache::OnPackageModified(const FName & InPackageName)
```

AST · строки 130–144

```
133 Перебор — for (const TPair<FSoftObjectPath, TSharedPtr<FAvaPlayableRemoteControlPresetInfo>>& Entry : PresetInfoCache)
135   Если (Entry.Key.GetLongPackageFName() == InPackageName && Entry.Value.IsValid())
137     Вызывает UE_LOGF(LogAvaMedia, Verbose, "Remote Control Preset Info Cache: Package \"%ls\" being touched caused asset \"%ls\" to be invalidated.", *InPackageName.ToString(), *Entry.Key.ToString())
141     Вызывает Entry.Value->MarkDirty()
```

<a id="sym-835629"></a>

## FAvaPlayableRemoteControlPresetInfoCache::GetRemoteControlPresetInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.h, строка 19 · prototype

```
TSharedPtr<FAvaPlayableRemoteControlPresetInfo> FAvaPlayableRemoteControlPresetInfoCache::GetRemoteControlPresetInfo(const FSoftObjectPath & InAssetPath,const URemoteControlPreset * InRemoteControlPreset)
```

[Разбор связанной реализации](symbols-0836.md#sym-835616)

Комментарий исходника

```
~ Begin IAvaPlayableRemoteControlPresetInfoCache
```

<a id="sym-835630"></a>

## FAvaPlayableRemoteControlPresetInfoCache::Flush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.h, строка 20 · prototype

```
void FAvaPlayableRemoteControlPresetInfoCache::Flush(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0836.md#sym-835617)

<a id="sym-835631"></a>

## FAvaPlayableRemoteControlPresetInfoCache::Flush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.h, строка 21 · prototype

```
void FAvaPlayableRemoteControlPresetInfoCache::Flush()
```

[Разбор связанной реализации](symbols-0836.md#sym-835618)

<a id="sym-835632"></a>

## FAvaPlayableRemoteControlPresetInfoCache::GetMaximumCacheSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.h, строка 27 · prototype

```
int32 FAvaPlayableRemoteControlPresetInfoCache::GetMaximumCacheSize()
```

[Разбор связанной реализации](symbols-0836.md#sym-835620)

Комментарий исходника

```
Get the maximum size of the cache beyond witch it will start flushing elements.
```

<a id="sym-835633"></a>

## FAvaPlayableRemoteControlPresetInfoCache::TrimCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.h, строка 32 · prototype

```
void FAvaPlayableRemoteControlPresetInfoCache::TrimCache()
```

[Разбор связанной реализации](symbols-0836.md#sym-835621)

Комментарий исходника

```
Trim the cache elements that exceed the cache capacity according to LRU replacement policy.
```

<a id="sym-835634"></a>

## FAvaPlayableRemoteControlPresetInfoCache::RemoveEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.h, строка 35 · prototype

```
void FAvaPlayableRemoteControlPresetInfoCache::RemoveEntry(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0836.md#sym-835622)

<a id="sym-835635"></a>

## FAvaPlayableRemoteControlPresetInfoCache::RemoveEntries

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.h, строка 36 · prototype

```
void FAvaPlayableRemoteControlPresetInfoCache::RemoveEntries(TFunctionRef<bool (const FSoftObjectPath &,const TSharedPtr<FAvaPlayableRemoteControlPresetInfo> &)> InRemovePredicate)
```

[Разбор связанной реализации](symbols-0836.md#sym-835623)

<a id="sym-835636"></a>

## FAvaPlayableRemoteControlPresetInfoCache::OnPackageSaved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.h, строка 38 · prototype

```
void FAvaPlayableRemoteControlPresetInfoCache::OnPackageSaved(const FString & InPackageFileName,UPackage * InPackage,FObjectPostSaveContext InObjectSaveContext)
```

[Разбор связанной реализации](symbols-0836.md#sym-835624)

<a id="sym-835637"></a>

## FAvaPlayableRemoteControlPresetInfoCache::OnAvaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.h, строка 39 · prototype

```
void FAvaPlayableRemoteControlPresetInfoCache::OnAvaSyncPackageModified(IAvaMediaSyncProvider * InAvaMediaSyncProvider,const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835625)

<a id="sym-835638"></a>

## FAvaPlayableRemoteControlPresetInfoCache::OnAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.h, строка 40 · prototype

```
void FAvaPlayableRemoteControlPresetInfoCache::OnAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0836.md#sym-835626)

<a id="sym-835639"></a>

## FAvaPlayableRemoteControlPresetInfoCache::OnPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlPresetInfoCache.h, строка 41 · prototype

```
void FAvaPlayableRemoteControlPresetInfoCache::OnPackageModified(const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835628)

<a id="sym-835640"></a>

## UE::AvaPlayableRemoteControlValues::Private::PruneValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 20 · function

```
bool UE::AvaPlayableRemoteControlValues::Private::PruneValues(const TMap<FGuid,FAvaPlayableRemoteControlValue> & InValues,TMap<FGuid,FAvaPlayableRemoteControlValue> & OutValues)
```

AST · строки 20–32

```
22 Объявляет — bool bModified = false;
23 Цикл — for (TMap<FGuid, FAvaPlayableRemoteControlValue>::TIterator ValueIterator(OutValues); ValueIterator; ++ValueIterator)
25   Если (!InValues.Contains(ValueIterator->Key))
27     Вызывает ValueIterator.RemoveCurrent()
28     Записывает в bModified значение true
31 Возвращает bModified
```

<a id="sym-835641"></a>

## UE::AvaPlayableRemoteControlValues::Private::UpdateValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 34 · function

```
bool UE::AvaPlayableRemoteControlValues::Private::UpdateValues(const TMap<FGuid,FAvaPlayableRemoteControlValue> & InValues,TMap<FGuid,FAvaPlayableRemoteControlValue> & OutValues,bool bInUpdateDefaults)
```

AST · строки 34–56

```
37 Объявляет — bool bModified = PruneValues(InValues, OutValues);
40 Перебор — for (const TPair<FGuid, FAvaPlayableRemoteControlValue>& SourceValue : InValues)
42   Объявляет — FAvaPlayableRemoteControlValue* ExistingValue = OutValues.Find(SourceValue.Key);
43   Если (!ExistingValue)
46     Вызывает OutValues.Add(SourceValue.Key, SourceValue.Value)
47     Записывает в bModified значение true
49   Иначе
49     Если (bInUpdateDefaults && ExistingValue->bIsDefault && !ExistingValue->IsSameValueAs(SourceValue.Value))
51       Вызывает ExistingValue->SetValueFrom(SourceValue.Value)
52       Записывает в bModified значение true
55 Возвращает bModified
```

<a id="sym-835642"></a>

## UE::AvaPlayableRemoteControlValues::Private::HasSameValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 58 · function

```
bool UE::AvaPlayableRemoteControlValues::Private::HasSameValues(const TMap<FGuid,FAvaPlayableRemoteControlValue> & InValues,const TMap<FGuid,FAvaPlayableRemoteControlValue> & InOtherValues)
```

AST · строки 58–78

```
61 Если (InValues.Num() != InOtherValues.Num())
63   Возвращает false
67 Перебор — for (const TPair<FGuid, FAvaPlayableRemoteControlValue>& Pair : InValues)
69   Объявляет — const FAvaPlayableRemoteControlValue* FoundValue = InOtherValues.Find(Pair.Key);
70   Если (!FoundValue || !FoundValue->IsSameValueAs(Pair.Value))
73     Возвращает false
77 Возвращает true
```

<a id="sym-835643"></a>

## UE::AvaPlayableRemoteControlValues::Private::HasSameValueAndDefault

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 80 · function

```
bool UE::AvaPlayableRemoteControlValues::Private::HasSameValueAndDefault(const FAvaPlayableRemoteControlValue & InValue,const FAvaPlayableRemoteControlValue & InOtherValue)
```

AST · строки 80–83

```
82 Возвращает InOtherValue.IsSameValueAs(InValue.Value) && InOtherValue.bIsDefault == InValue.bIsDefault
```

<a id="sym-835644"></a>

## UE::AvaPlayableRemoteControlValues::Private::HasSameValuesAndDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 86 · function

```
bool UE::AvaPlayableRemoteControlValues::Private::HasSameValuesAndDefaults(const TMap<FGuid,FAvaPlayableRemoteControlValue> & InValues,const TMap<FGuid,FAvaPlayableRemoteControlValue> & InOtherValues)
```

AST · строки 86–104

```
89 Если (InValues.Num() != InOtherValues.Num())
91   Возвращает false
94 Перебор — for (const TPair<FGuid, FAvaPlayableRemoteControlValue>& Pair : InValues)
96   Объявляет — const FAvaPlayableRemoteControlValue* FoundValue = InOtherValues.Find(Pair.Key);
97   Если (!FoundValue || !HasSameValueAndDefault(Pair.Value, *FoundValue))
100     Возвращает false
103 Возвращает true
```

<a id="sym-835645"></a>

## UE::AvaPlayableRemoteControlValues::Private::ResetValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 106 · function

```
bool UE::AvaPlayableRemoteControlValues::Private::ResetValues(const TMap<FGuid,FAvaPlayableRemoteControlValue> & InValues,TMap<FGuid,FAvaPlayableRemoteControlValue> & OutValues,bool bInIsDefaults)
```

AST · строки 106–121

```
108 Объявляет — TMap<FGuid, FAvaPlayableRemoteControlValue> ResetValues = InValues;
109 Если (bInIsDefaults)
111   Перебор — for (TPair<FGuid, FAvaPlayableRemoteControlValue>& Value : ResetValues)
113     Записывает в Value.Value.bIsDefault значение true
117 Объявляет — const bool bModified = !HasSameValuesAndDefaults(OutValues, ResetValues);
118 Записывает в OutValues значение ResetValues
120 Возвращает bModified
```

<a id="sym-835646"></a>

## UE::AvaPlayableRemoteControlValues::Private::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 123 · function

```
bool UE::AvaPlayableRemoteControlValues::Private::ResetValue(const FAvaPlayableRemoteControlValue & InValue,FAvaPlayableRemoteControlValue & OutValue,bool bInIsDefaults)
```

AST · строки 123–135

```
125 Объявляет — FAvaPlayableRemoteControlValue ResetValue = InValue;
126 Если (bInIsDefaults)
128   Записывает в ResetValue.bIsDefault значение true
131 Объявляет — const bool bModified = !HasSameValueAndDefault(OutValue, ResetValue);
132 Записывает в OutValue значение ResetValue
134 Возвращает bModified
```

<a id="sym-835647"></a>

## UE::AvaPlayableRemoteControlValues::Private::ToRemoteControlChanges

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 137 · function

```
EAvaPlayableRemoteControlChanges UE::AvaPlayableRemoteControlValues::Private::ToRemoteControlChanges(bool bInModified,EAvaPlayableRemoteControlChanges InModifiedChanges)
```

Выбирает возвращаемое выражение по условию bInModified. При истинном условии вычисляется InModifiedChanges, при ложном — EAvaPlayableRemoteControlChanges::None.

AST · строки 137–140

```
139 Возвращает bInModified ? InModifiedChanges : EAvaPlayableRemoteControlChanges::None
```

<a id="sym-835648"></a>

## UE::AvaPlayableRemoteControlValues::Private::CollectReferencedAssetPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 142 · function

```
void UE::AvaPlayableRemoteControlValues::Private::CollectReferencedAssetPaths(const TSharedPtr<FJsonValue> & InJsonValue,TSet<FSoftObjectPath> & OutReferencedPaths)
```

AST · строки 142–180

```
144 Если (!InJsonValue.IsValid())
146   Завершает вызов без значения
149 Выбор ветви — switch (InJsonValue->Type)
151   Ветка EJson::String
154     Объявляет — const FString ValueAsString = InJsonValue->AsString();
155     Если ((FPackageName::IsValidTextForLongPackageName(ValueAsString) || FPackageName::IsValidObjectPath(ValueAsString)) && FPackageName::DoesPackageExist(ValueAsString))
158       Вызывает OutReferencedPaths.Add(FSoftObjectPath(*ValueAsString))
161     Выходит из ближайшего цикла или switch — break;
162   Ветка EJson::Array
163     Перебор — for(const TSharedPtr<FJsonValue>& JsonValue : InJsonValue->AsArray())
165       Вызывает CollectReferencedAssetPaths(JsonValue, OutReferencedPaths)
167     Выходит из ближайшего цикла или switch — break;
168   Ветка EJson::Object
169     Если (const TSharedPtr<FJsonObject>& JsonObject = InJsonValue->AsObject())
171       Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& JsonValue : JsonObject->Values)
173         Вызывает CollectReferencedAssetPaths(JsonValue.Value, OutReferencedPaths)
176     Выходит из ближайшего цикла или switch — break;
177   Ветка default
178     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-835649"></a>

## FAvaPlayableRemoteControlValue::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 188 · function

```
bool FAvaPlayableRemoteControlValue::Serialize(FArchive & Ar)
```

AST · строки 188–208

```
190 Вызывает Ar.UsingCustomVersion(FAvaPlayableRemoteControlValueCustomVersion::Key)
192 Если (Ar.CustomVer(FAvaPlayableRemoteControlValueCustomVersion::Key) >= FAvaPlayableRemoteControlValueCustomVersion::ValueAsString)
194   Объявляет — UScriptStruct* Struct = FAvaPlayableRemoteControlValue::StaticStruct();
195   Вызывает Struct->SerializeTaggedProperties(Ar, reinterpret_cast<uint8*>(this), Struct, nullptr)
197 Иначе
199   Объявляет — FAvaPlayableRemoteControlValueAsBytes_Legacy LegacyValue;
200   Объявляет — UScriptStruct* Struct = FAvaPlayableRemoteControlValueAsBytes_Legacy::StaticStruct();
201   Вызывает Struct->SerializeTaggedProperties(Ar, reinterpret_cast<uint8*>(&LegacyValue), Struct, nullptr)
203   Вызывает UE::AvaMediaSerializationUtils::JsonValueConversion::BytesToString(LegacyValue.Bytes, Value)
204   Записывает в bIsDefault значение LegacyValue.bIsDefault
207 Возвращает true
```

<a id="sym-835650"></a>

## FAvaPlayableRemoteControlValues::CopyFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 210 · function

```
void FAvaPlayableRemoteControlValues::CopyFrom(const URemoteControlPreset * InRemoteControlPreset,bool bInIsDefault)
```

AST · строки 210–263

```
212 Объявляет — using namespace UE::AvaPlayableRemoteControl;
214 Вызывает EntityValues.Reset()
215 Вызывает ControllerValues.Reset()
217 Если (IsValid(InRemoteControlPreset))
219   Объявляет — FString ValueAsString;
220   Перебор — for (const TWeakPtr<const FRemoteControlEntity>& EntityWeakPtr : InRemoteControlPreset->GetExposedEntities<FRemoteControlEntity>())
222     Объявляет — const TSharedPtr<const FRemoteControlEntity> Entity = EntityWeakPtr.Pin();
223     Если (!Entity.IsValid())
225       Переходит к следующей итерации — continue;
228     Объявляет — const EAvaPlayableRemoteControlResult Result = GetValueOfEntity(Entity, ValueAsString);
230     Если (Failed(Result))
232       Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Failed to read value of entity \"%ls\" (id:%ls) from RemoteControlPreset \"%ls\": %ls.", *Entity->GetLabel().ToString(), *Entity->GetId().ToString(), *InRemoteControlPreset->GetName(), *EnumToString(Result))
235       Переходит к следующей итерации — continue;
238     Вызывает EntityValues.Add(Entity->GetId(), FAvaPlayableRemoteControlValue(ValueAsString, bInIsDefault))
241   Объявляет — TArray<URCVirtualPropertyBase*> Controllers = InRemoteControlPreset->GetControllers();
242   Перебор — for (URCVirtualPropertyBase* Controller : Controllers)
245     Если (ShouldIgnoreController(Controller))
247       Переходит к следующей итерации — continue;
250     Объявляет — const EAvaPlayableRemoteControlResult Result = GetValueOfController(Controller, ValueAsString);
252     Если (Failed(Result))
254       Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Failed to read value of controller \"%ls\" (id:%ls) from RemoteControlPreset \"%ls\": %ls.", *Controller->DisplayName.ToString(), *Controller->Id.ToString(), *InRemoteControlPreset->GetName(), *EnumToString(Result))
257       Переходит к следующей итерации — continue;
260     Вызывает ControllerValues.Add(Controller->Id, FAvaPlayableRemoteControlValue(ValueAsString, bInIsDefault))
```

<a id="sym-835651"></a>

## FAvaPlayableRemoteControlValues::HasSameEntityValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 265 · function

```
bool FAvaPlayableRemoteControlValues::HasSameEntityValues(const FAvaPlayableRemoteControlValues & InOther) const
```

Возвращает результат UE::AvaPlayableRemoteControlValues::Private::HasSameValues с аргументами EntityValues, InOther.EntityValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает UE::AvaPlayableRemoteControlValues::Private::HasSameValues(EntityValues, InOther.EntityValues)
```

<a id="sym-835652"></a>

## FAvaPlayableRemoteControlValues::HasSameControllerValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 270 · function

```
bool FAvaPlayableRemoteControlValues::HasSameControllerValues(const FAvaPlayableRemoteControlValues & InOther) const
```

Возвращает результат UE::AvaPlayableRemoteControlValues::Private::HasSameValues с аргументами ControllerValues, InOther.ControllerValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает UE::AvaPlayableRemoteControlValues::Private::HasSameValues(ControllerValues, InOther.ControllerValues)
```

<a id="sym-835653"></a>

## FAvaPlayableRemoteControlValues::PruneRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 275 · function

```
EAvaPlayableRemoteControlChanges FAvaPlayableRemoteControlValues::PruneRemoteControlValues(const FAvaPlayableRemoteControlValues & InRemoteControlValues)
```

AST · строки 275–280

```
277 Объявляет — using namespace UE::AvaPlayableRemoteControlValues::Private;
278 Возвращает ToRemoteControlChanges(PruneValues(InRemoteControlValues.EntityValues, EntityValues), EAvaPlayableRemoteControlChanges::EntityValues) | ToRemoteControlChanges(PruneValues(InRemoteControlValues.ControllerValues, ControllerValues), EAvaPlayableRemoteControlChanges::ControllerValues)
```

<a id="sym-835654"></a>

## FAvaPlayableRemoteControlValues::UpdateRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 282 · function

```
EAvaPlayableRemoteControlChanges FAvaPlayableRemoteControlValues::UpdateRemoteControlValues(const FAvaPlayableRemoteControlValues & InRemoteControlValues,bool bInUpdateDefaults)
```

AST · строки 282–287

```
284 Объявляет — using namespace UE::AvaPlayableRemoteControlValues::Private;
285 Возвращает ToRemoteControlChanges(UpdateValues(InRemoteControlValues.EntityValues, EntityValues, bInUpdateDefaults), EAvaPlayableRemoteControlChanges::EntityValues) | ToRemoteControlChanges(UpdateValues(InRemoteControlValues.ControllerValues, ControllerValues, bInUpdateDefaults), EAvaPlayableRemoteControlChanges::ControllerValues)
```

<a id="sym-835655"></a>

## FAvaPlayableRemoteControlValues::ResetRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 289 · function

```
EAvaPlayableRemoteControlChanges FAvaPlayableRemoteControlValues::ResetRemoteControlValues(const FAvaPlayableRemoteControlValues & InReferenceValues,bool bInIsDefaults)
```

AST · строки 289–294

```
291 Объявляет — using namespace UE::AvaPlayableRemoteControlValues::Private;
292 Возвращает ToRemoteControlChanges(ResetValues(InReferenceValues.EntityValues, EntityValues, bInIsDefaults), EAvaPlayableRemoteControlChanges::EntityValues) | ToRemoteControlChanges(ResetValues(InReferenceValues.ControllerValues, ControllerValues, bInIsDefaults), EAvaPlayableRemoteControlChanges::ControllerValues)
```

<a id="sym-835656"></a>

## FAvaPlayableRemoteControlValues::ResetRemoteControlEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 296 · function

```
EAvaPlayableRemoteControlChanges FAvaPlayableRemoteControlValues::ResetRemoteControlEntityValue(const FGuid & InId,const FAvaPlayableRemoteControlValue & InReferenceValue,bool bInIsDefaults)
```

AST · строки 296–305

```
299 Если (EntityValues.Contains(InId))
301   Объявляет — using namespace UE::AvaPlayableRemoteControlValues::Private;
302   Возвращает ToRemoteControlChanges(ResetValue(InReferenceValue, EntityValues[InId], bInIsDefaults), EAvaPlayableRemoteControlChanges::EntityValues)
304 Возвращает EAvaPlayableRemoteControlChanges::None
```

<a id="sym-835657"></a>

## FAvaPlayableRemoteControlValues::ResetRemoteControlControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 307 · function

```
EAvaPlayableRemoteControlChanges FAvaPlayableRemoteControlValues::ResetRemoteControlControllerValue(const FGuid & InId,const FAvaPlayableRemoteControlValue & InReferenceValue,bool bInIsDefaults)
```

AST · строки 307–316

```
310 Если (ControllerValues.Contains(InId))
312   Объявляет — using namespace UE::AvaPlayableRemoteControlValues::Private;
313   Возвращает ToRemoteControlChanges(ResetValue(InReferenceValue, ControllerValues[InId], bInIsDefaults), EAvaPlayableRemoteControlChanges::ControllerValues)
315 Возвращает EAvaPlayableRemoteControlChanges::None
```

<a id="sym-835658"></a>

## FAvaPlayableRemoteControlValues::SetEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 318 · function

```
bool FAvaPlayableRemoteControlValues::SetEntityValue(const FGuid & InId,const URemoteControlPreset * InRemoteControlPreset,bool bInIsDefault)
```

AST · строки 318–346

```
320 Объявляет — const TSharedPtr<const FRemoteControlEntity> Entity = InRemoteControlPreset->GetExposedEntity<FRemoteControlEntity>(InId).Pin();
322 Если (!Entity)
324   Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Requested entity id \"%ls\" was not found in RemoteControlPreset \"%ls\".", *InId.ToString(), *InRemoteControlPreset->GetName())
327   Возвращает false
330 Объявляет — using namespace UE::AvaPlayableRemoteControl;
331 Объявляет — FAvaPlayableRemoteControlValue Value;
332 Записывает в Value.bIsDefault значение bInIsDefault
334 Объявляет — const EAvaPlayableRemoteControlResult Result = GetValueOfEntity(Entity, Value.Value);
336 Если (Failed(Result))
338   Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Failed to read value of entity \"%ls\" (id:%ls) from RemoteControlPreset \"%ls\": %ls.", *Entity->GetLabel().ToString(), *InId.ToString(), *InRemoteControlPreset->GetName(), *EnumToString(Result))
341   Возвращает false
344 Вызывает EntityValues.Add(Entity->GetId(), MoveTemp(Value))
345 Возвращает true
```

<a id="sym-835659"></a>

## FAvaPlayableRemoteControlValues::SetControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 348 · function

```
bool FAvaPlayableRemoteControlValues::SetControllerValue(const FGuid & InId,const URemoteControlPreset * InRemoteControlPreset,bool bInIsDefault)
```

AST · строки 348–376

```
350 Объявляет — URCVirtualPropertyBase* Controller = InRemoteControlPreset->GetController(InId);
352 Если (!Controller)
354   Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Requested controller id \"%ls\" was not found in RemoteControlPreset \"%ls\".", *InId.ToString(), *InRemoteControlPreset->GetName())
357   Возвращает false
360 Объявляет — using namespace UE::AvaPlayableRemoteControl;
361 Объявляет — FAvaPlayableRemoteControlValue Value;
362 Записывает в Value.bIsDefault значение bInIsDefault
364 Объявляет — const EAvaPlayableRemoteControlResult Result = GetValueOfController(Controller, Value.Value);
366 Если (Failed(Result))
368   Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Failed to read value of controller \"%ls\" (id:%ls) from RemoteControlPreset \"%ls\": %ls.", *Controller->DisplayName.ToString(), *InId.ToString(), *InRemoteControlPreset->GetName(), *EnumToString(Result))
371   Возвращает false
374 Вызывает ControllerValues.Add(InId, MoveTemp(Value))
375 Возвращает true
```

<a id="sym-835660"></a>

## FAvaPlayableRemoteControlValues::ApplyEntityValuesToRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 378 · function

```
void FAvaPlayableRemoteControlValues::ApplyEntityValuesToRemoteControlPreset(URemoteControlPreset * InRemoteControlPreset,const TSet<FGuid> & InSkipEntities) const
```

AST · строки 378–421

```
380 Если (!InRemoteControlPreset)
382   Завершает вызов без значения
384 Объявляет — using namespace UE::AvaPlayableRemoteControl;
385 Перебор — for (const TWeakPtr<FRemoteControlEntity>& EntityWeakPtr : InRemoteControlPreset->GetExposedEntities<FRemoteControlEntity>())
387   Если (const TSharedPtr<FRemoteControlEntity> Entity = EntityWeakPtr.Pin())
389     Если (InSkipEntities.Contains(Entity->GetId()))
391       Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Verbose, "Skipping exposed entity \"%ls\" (id:%ls).", *Entity->GetLabel().ToString(), *Entity->GetId().ToString())
393       Переходит к следующей итерации — continue;
396     Если (const FAvaPlayableRemoteControlValue* Value = GetEntityValue(Entity->GetId()))
398       Объявляет — const EAvaPlayableRemoteControlResult Result = SetValueOfEntity(Entity, Value->Value);
399       Если (Failed(Result))
401         Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Failed to set value of exposed entity \"%ls\" (id:%ls): %ls.", *Entity->GetLabel().ToString(), *Entity->GetId().ToString(), *EnumToString(Result))
405     Иначе
407       Объявляет — FString AccessError;
408       Если (!HasReadAccess(Entity, AccessError))
410         Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Exposed entity \"%ls\" (id:%ls): value not found in page. Reason: %ls.", *Entity->GetLabel().ToString(), *Entity->GetId().ToString(), *AccessError)
413       Иначе
415         Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Exposed entity \"%ls\" (id:%ls): value not found in page.", *Entity->GetLabel().ToString(), *Entity->GetId().ToString())
```

<a id="sym-835661"></a>

## FAvaPlayableRemoteControlValues::ApplyControllerValuesToRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 423 · function

```
void FAvaPlayableRemoteControlValues::ApplyControllerValuesToRemoteControlPreset(URemoteControlPreset * InRemoteControlPreset,bool bInForceDisableBehaviors) const
```

AST · строки 423–448

```
425 Если (!InRemoteControlPreset)
427   Завершает вызов без значения
429 Объявляет — TArray<URCVirtualPropertyBase*> Controllers = InRemoteControlPreset->GetControllers();
430 Перебор — for (URCVirtualPropertyBase* Controller : Controllers)
432   Если (const FAvaPlayableRemoteControlValue* Value = GetControllerValue(Controller->Id))
434     Объявляет — using namespace UE::AvaPlayableRemoteControl;
435     Объявляет — EAvaPlayableRemoteControlResult Result = SetValueOfController(Controller, Value->Value, /*bInBehaviorsEnabled*/ !bInForceDisableBehaviors);
436     Если (Failed(Result))
438       Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Failed to set virtual value of controller \"%ls\" (id:%ls): %ls.", *Controller->DisplayName.ToString(), *Controller->Id.ToString(), *EnumToString(Result))
442   Иначе
444     Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Controller \"%ls\" (id:%ls): value not found in page.", *Controller->DisplayName.ToString(), *Controller->Id.ToString())
```

<a id="sym-835662"></a>

## FAvaPlayableRemoteControlValues::HasIdCollisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 450 · function

```
bool FAvaPlayableRemoteControlValues::HasIdCollisions(const FAvaPlayableRemoteControlValues & InOtherValues) const
```

AST · строки 450–455

```
452 Объявляет — const bool bHasControllerIdCollisions = HasIdCollisions(ControllerValues, InOtherValues.ControllerValues);
453 Объявляет — const bool bHasEntityIdCollisions = HasIdCollisions(EntityValues, InOtherValues.EntityValues);
454 Возвращает bHasControllerIdCollisions || bHasEntityIdCollisions
```

<a id="sym-835663"></a>

## FAvaPlayableRemoteControlValues::Merge

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 457 · function

```
bool FAvaPlayableRemoteControlValues::Merge(const FAvaPlayableRemoteControlValues & InOtherValues)
```

AST · строки 457–465

```
459 Объявляет — const bool bHasIdCollisions = HasIdCollisions(InOtherValues);
461 Вызывает ControllerValues.Append(InOtherValues.ControllerValues)
462 Вызывает EntityValues.Append(InOtherValues.EntityValues)
464 Возвращает !bHasIdCollisions
```

<a id="sym-835664"></a>

## FAvaPlayableRemoteControlValues::HasIdCollisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 467 · function

```
bool FAvaPlayableRemoteControlValues::HasIdCollisions(const TMap<FGuid,FAvaPlayableRemoteControlValue> & InValues,const TMap<FGuid,FAvaPlayableRemoteControlValue> & InOtherValues)
```

AST · строки 467–477

```
469 Перебор — for (const TPair<FGuid, FAvaPlayableRemoteControlValue>& ValueEntry : InValues)
471   Если (InOtherValues.Contains(ValueEntry.Key))
473     Возвращает true
476 Возвращает false
```

<a id="sym-835665"></a>

## FAvaPlayableRemoteControlValues::GetDefaultEmpty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 479 · function

```
const FAvaPlayableRemoteControlValues & FAvaPlayableRemoteControlValues::GetDefaultEmpty()
```

Границы Ctags · строки 479–483

```
481 Объявляет — const static FAvaPlayableRemoteControlValues Empty;
482 Возвращает Empty
```

<a id="sym-835666"></a>

## FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 485 · function

```
void FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(const TMap<FGuid,FAvaPlayableRemoteControlValue> & InValues,TSet<FSoftObjectPath> & OutReferencedPaths)
```

AST · строки 485–504

```
488 Перебор — for (const TPair<FGuid, FAvaPlayableRemoteControlValue>& Value : InValues)
490   Объявляет — TSharedPtr<FJsonObject> ValueObject;
491   Если (!FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(Value.Value.Value), ValueObject) || !ValueObject.IsValid())
493     Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Warning, "CollectReferencedPaths: Unable to parse json '%ls'", *Value.Value.Value)
494     Переходит к следующей итерации — continue;
499   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& JsonValue : ValueObject->Values)
501     Вызывает UE::AvaPlayableRemoteControlValues::Private::CollectReferencedAssetPaths(JsonValue.Value, OutReferencedPaths)
```

<a id="sym-835667"></a>

## FAvaPlayableRemoteControlValues::ShouldIgnoreController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 506 · function

```
bool FAvaPlayableRemoteControlValues::ShouldIgnoreController(const URCVirtualPropertyBase * InController)
```

AST · строки 506–523

```
508 Если (InController)
510   Объявляет — const FAvaPlayableSettings& PlayableSettings = IAvaMediaModule::Get().GetPlayableSettings();
513   Объявляет — const FString ControllerName = InController->DisplayName.ToString();
514   Перебор — for (const FString& PostFixToIgnore : PlayableSettings.IgnoredControllerPostfix)
516     Если (ControllerName.EndsWith(PostFixToIgnore))
518       Возвращает true
522 Возвращает false
```

<a id="sym-835668"></a>

## FAvaPlayableRemoteControlValues::IsRuntimeEventController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValues.cpp, строка 525 · function

```
bool FAvaPlayableRemoteControlValues::IsRuntimeEventController(const URCVirtualPropertyBase * InController)
```

Возвращает результат FRCStatelessEventController::IsStatelessEventController с аргументами InController. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–530

```
529 Возвращает FRCStatelessEventController::IsStatelessEventController(InController)
```

<a id="sym-835669"></a>

## FAvaPlayableRemoteControlValueCustomVersion::FAvaPlayableRemoteControlValueCustomVersion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableRemoteControlValuesPrivate.h, строка 28 · prototype

```
FAvaPlayableRemoteControlValueCustomVersion::FAvaPlayableRemoteControlValueCustomVersion()
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-835670"></a>

## UE::AvaMedia::PlayableUtils::AddPrimitiveComponentIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableUtils.cpp, строка 11 · function

```
void UE::AvaMedia::PlayableUtils::AddPrimitiveComponentIds(const AActor * InActor,TSet<FPrimitiveComponentId> & InComponentIds)
```

AST · строки 11–32

```
13 Объявляет — TInlineComponentArray<UPrimitiveComponent*> Components;
14 Вызывает InActor->GetComponents(Components)
15 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Components.Num(); ComponentIndex++)
17   Объявляет — const UPrimitiveComponent* PrimitiveComponent = Components[ComponentIndex];
18   Если (PrimitiveComponent->IsRegistered())
20     Вызывает InComponentIds.Add(PrimitiveComponent->GetPrimitiveSceneId())
22     Перебор — for (USceneComponent* AttachedChild : PrimitiveComponent->GetAttachChildren())
24       Объявляет — const UPrimitiveComponent* AttachChildPC = Cast<UPrimitiveComponent>(AttachedChild);
25       Если (AttachChildPC && AttachChildPC->IsRegistered())
27         Вызывает InComponentIds.Add(AttachChildPC->GetPrimitiveSceneId())
```

<a id="sym-835671"></a>

## UE::AvaMedia::PlayableUtils::HasLocalPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableUtils.cpp, строка 34 · function

```
bool UE::AvaMedia::PlayableUtils::HasLocalPlay(const UAvaBroadcast & InBroadcast,FName InChannelName)
```

AST · строки 34–52

```
36 Объявляет — const FAvaBroadcastOutputChannel& Channel = InBroadcast.GetCurrentProfile().GetChannel(InChannelName);
39 Если (!Channel.IsValidChannel())
41   Возвращает true
46 Если (Channel.HasAnyLocalMediaOutputs() || Channel.GetMediaOutputs().IsEmpty())
48   Возвращает true
51 Возвращает false
```

<a id="sym-835672"></a>

## UE::AvaMedia::PlayableUtils::HasRemotePlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableUtils.cpp, строка 54 · function

```
bool UE::AvaMedia::PlayableUtils::HasRemotePlay(const UAvaBroadcast & InBroadcast,FName InChannelName)
```

AST · строки 54–58

```
56 Объявляет — const FAvaBroadcastOutputChannel& Channel = InBroadcast.GetCurrentProfile().GetChannel(InChannelName);
57 Возвращает Channel.IsValidChannel() && Channel.HasAnyRemoteMediaOutputs()
```

<a id="sym-835673"></a>

## UE::AvaMedia::PlayableUtils::AddPrimitiveComponentIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableUtils.h, строка 13 · prototype

```
void UE::AvaMedia::PlayableUtils::AddPrimitiveComponentIds(const AActor * InActor,TSet<FPrimitiveComponentId> & InComponentIds)
```

[Разбор связанной реализации](symbols-0836.md#sym-835670)

<a id="sym-835674"></a>

## UE::AvaMedia::PlayableUtils::HasLocalPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableUtils.h, строка 16 · prototype

```
bool UE::AvaMedia::PlayableUtils::HasLocalPlay(const UAvaBroadcast & InBroadcast,FName InChannelName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835671)

Комментарий исходника

```
Returns true if the broadcast's current profile for the given channel is configured to have local play
```

<a id="sym-835675"></a>

## UE::AvaMedia::PlayableUtils::HasRemotePlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/AvaPlayableUtils.h, строка 19 · prototype

```
bool UE::AvaMedia::PlayableUtils::HasRemotePlay(const UAvaBroadcast & InBroadcast,FName InChannelName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835672)

Комментарий исходника

```
Returns true if the broadcast's current profile for the given channel is configured to have remote play
```

<a id="sym-835676"></a>

## UE::AvaMedia::PlayableGroup::Private::MakeInstancePackage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 12 · function

```
UPackage * UE::AvaMedia::PlayableGroup::Private::MakeInstancePackage(const FString & InInstancePackageName)
```

AST · строки 12–25

```
14 Объявляет — UPackage* InstancePackage = CreatePackage(*InInstancePackageName);
15 Если (InstancePackage)
17   Вызывает InstancePackage->SetFlags(RF_Transient)
19 Иначе
22   Вызывает UE_LOGF(LogAvaPlayable, Error, "Unable to create package \"%ls\" for Motion Design Game Instance.", *InInstancePackageName)
24 Возвращает InstancePackage
```

<a id="sym-835677"></a>

## UE::AvaMedia::PlayableGroup::Private::MakeGameInstancePackage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 27 · function

```
UPackage * UE::AvaMedia::PlayableGroup::Private::MakeGameInstancePackage(const FSoftObjectPath & InSourceAssetPath,const FName & InChannelName)
```

AST · строки 27–55

```
33 Объявляет — FString InstancePackageName = TEXT("/Temp/");
36 Обновляет InstancePackageName операцией += с InChannelName.ToString()
39 Объявляет — FString InstanceSubPath;
40 Если (!InSourceAssetPath.GetLongPackageName().Split(TEXT("/Game"), nullptr, &InstanceSubPath))
42   Записывает в InstanceSubPath значение InSourceAssetPath.GetLongPackageName()
46 Если (InstanceSubPath.IsEmpty())
49   Записывает в InstanceSubPath значение TEXT("InvalidAssetName")
52 Обновляет InstancePackageName операцией += с InstanceSubPath
54 Возвращает MakeInstancePackage(InstancePackageName)
```

<a id="sym-835678"></a>

## UE::AvaMedia::PlayableGroup::Private::MakeSharedInstancePackage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 57 · function

```
UPackage * UE::AvaMedia::PlayableGroup::Private::MakeSharedInstancePackage(const FName & InChannelName)
```

AST · строки 57–72

```
63 Объявляет — FString SharedPackageName = TEXT("/Temp/");
66 Обновляет SharedPackageName операцией += с InChannelName.ToString()
69 Обновляет SharedPackageName операцией += с TEXT("/SharedLevels")
71 Возвращает MakeInstancePackage(SharedPackageName)
```

<a id="sym-835679"></a>

## UAvaGameInstancePlayableGroup::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 75 · function

```
UAvaGameInstancePlayableGroup * UAvaGameInstancePlayableGroup::Create(UObject * InOuter,const FPlayableGroupCreationInfo & InPlayableGroupInfo)
```

AST · строки 75–99

```
77 Объявляет — using namespace UE::AvaMedia::PlayableGroup::Private;
79 Объявляет — UAvaGameInstancePlayableGroup* GameInstanceGroup = NewObject<UAvaGameInstancePlayableGroup>(InOuter);
80 Записывает в GameInstanceGroup->ParentPlayableGroupManagerWeak значение InPlayableGroupInfo.PlayableGroupManager
82 Если (InPlayableGroupInfo.bIsSharedGroup)
84   Записывает в GameInstanceGroup->GameInstancePackage значение MakeSharedInstancePackage(InPlayableGroupInfo.ChannelName)
86 Иначе
89   Если (!InPlayableGroupInfo.SourceAssetPath.IsNull())
91     Вызывает UE_LOGF(LogAvaPlayable, Error, "Creating game instance package for asset with unspecified name.")
93   Записывает в GameInstanceGroup->GameInstancePackage значение MakeGameInstancePackage(InPlayableGroupInfo.SourceAssetPath, InPlayableGroupInfo.ChannelName)
96 Записывает в GameInstanceGroup->GameInstance значение UAvaGameInstance::Create(GameInstanceGroup->GameInstancePackage)
98 Возвращает GameInstanceGroup
```

<a id="sym-835680"></a>

## UAvaGameInstancePlayableGroup::GetAvaGameInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 101 · function

```
UAvaGameInstance * UAvaGameInstancePlayableGroup::GetAvaGameInstance() const
```

AST · строки 101–104

```
103 Возвращает Cast<UAvaGameInstance>(GameInstance)
```

<a id="sym-835681"></a>

## UAvaGameInstancePlayableGroup::ConditionalCreateWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 106 · function

```
bool UAvaGameInstancePlayableGroup::ConditionalCreateWorld()
```

AST · строки 106–129

```
108 Объявляет — UAvaGameInstance* AvaGameInstance = GetAvaGameInstance();
110 Если (!AvaGameInstance)
112   Возвращает false
115 Объявляет — bool bWorldWasCreated = false;
117 Если (!AvaGameInstance->IsWorldCreated())
119   Записывает в bWorldWasCreated значение AvaGameInstance->CreateWorld()
123 Если (AvaGameInstance->GetPlayWorld())
125   Вызывает ConditionalRegisterWorldDelegates(AvaGameInstance->GetPlayWorld())
128 Возвращает bWorldWasCreated
```

<a id="sym-835682"></a>

## UAvaGameInstancePlayableGroup::ConditionalBeginPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 131 · function

```
bool UAvaGameInstancePlayableGroup::ConditionalBeginPlay(const FAvaInstancePlaySettings & InWorldPlaySettings)
```

AST · строки 131–154

```
133 Объявляет — UAvaGameInstance* AvaGameInstance = GetAvaGameInstance();
135 Объявляет — bool bHasBegunPlay = false;
136 Если (!AvaGameInstance)
138   Возвращает bHasBegunPlay
142 Вызывает AvaGameInstance->CancelWorldRequests()
144 Если (!AvaGameInstance->IsWorldPlaying())
146   Записывает в bHasBegunPlay значение AvaGameInstance->BeginPlayWorld(InWorldPlaySettings)
148 Иначе
150   Вызывает AvaGameInstance->UpdateRenderTarget(InWorldPlaySettings.RenderTarget)
151   Вызывает AvaGameInstance->UpdateSceneViewportSize(InWorldPlaySettings.ViewportSize)
153 Возвращает bHasBegunPlay
```

<a id="sym-835683"></a>

## UAvaGameInstancePlayableGroup::RequestEndPlayWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 156 · function

```
void UAvaGameInstancePlayableGroup::RequestEndPlayWorld(bool bInForceImmediate)
```

AST · строки 156–162

```
158 Если (UAvaGameInstance* AvaGameInstance = GetAvaGameInstance())
160   Вызывает AvaGameInstance->RequestEndPlayWorld(bInForceImmediate)
```

<a id="sym-835684"></a>

## UAvaGameInstancePlayableGroup::IsWorldPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 164 · function

```
bool UAvaGameInstancePlayableGroup::IsWorldPlaying() const
```

AST · строки 164–168

```
166 Объявляет — const UAvaGameInstance* AvaGameInstance = GetAvaGameInstance();
167 Возвращает AvaGameInstance ? AvaGameInstance->IsWorldPlaying() : false
```

<a id="sym-835685"></a>

## UAvaGameInstancePlayableGroup::IsRenderTargetReady

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 170 · function

```
bool UAvaGameInstancePlayableGroup::IsRenderTargetReady() const
```

AST · строки 170–174

```
172 Объявляет — const UAvaGameInstance* AvaGameInstance = GetAvaGameInstance();
173 Возвращает AvaGameInstance ? AvaGameInstance->IsRenderTargetReady() : false
```

<a id="sym-835686"></a>

## UAvaGameInstancePlayableGroup::GetRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 176 · function

```
UTextureRenderTarget2D * UAvaGameInstancePlayableGroup::GetRenderTarget() const
```

AST · строки 176–180

```
178 Объявляет — const UAvaGameInstance* AvaGameInstance = GetAvaGameInstance();
179 Возвращает AvaGameInstance ? AvaGameInstance->GetRenderTarget() : ManagedRenderTarget.Get()
```

<a id="sym-835687"></a>

## UAvaGameInstancePlayableGroup::GetPlayWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 182 · function

```
UWorld * UAvaGameInstancePlayableGroup::GetPlayWorld() const
```

AST · строки 182–186

```
184 Объявляет — const UAvaGameInstance* AvaGameInstance = GetAvaGameInstance();
185 Возвращает AvaGameInstance ? AvaGameInstance->GetPlayWorld() : nullptr
```

<a id="sym-835688"></a>

## UAvaGameInstancePlayableGroup::ConditionalRequestUnloadWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.cpp, строка 188 · function

```
bool UAvaGameInstancePlayableGroup::ConditionalRequestUnloadWorld(bool bForceImmediate)
```

AST · строки 188–204

```
190 Объявляет — UAvaGameInstance* AvaGameInstance = GetAvaGameInstance();
192 Если (!AvaGameInstance)
194   Возвращает false
197 Если (!HasPlayables())
199   Вызывает UnregisterWorldDelegates(AvaGameInstance->GetPlayWorld())
200   Вызывает AvaGameInstance->RequestUnloadWorld(bForceImmediate)
201   Возвращает true
203 Возвращает false
```

<a id="sym-835689"></a>

## UAvaGameInstancePlayableGroup::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.h, строка 26 · prototype

```
UAvaGameInstancePlayableGroup * UAvaGameInstancePlayableGroup::Create(UObject * InOuter,const FPlayableGroupCreationInfo & InPlayableGroupInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835679)

<a id="sym-835690"></a>

## UAvaGameInstancePlayableGroup::GetAvaGameInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.h, строка 28 · prototype

```
UAvaGameInstance * UAvaGameInstancePlayableGroup::GetAvaGameInstance() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835680)

<a id="sym-835691"></a>

## UAvaGameInstancePlayableGroup::ConditionalCreateWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.h, строка 31 · prototype

```
bool UAvaGameInstancePlayableGroup::ConditionalCreateWorld()
```

[Разбор связанной реализации](symbols-0836.md#sym-835681)

Комментарий исходника

```
~ Begin UAvaPlayableGroup
```

<a id="sym-835692"></a>

## UAvaGameInstancePlayableGroup::ConditionalBeginPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.h, строка 32 · prototype

```
bool UAvaGameInstancePlayableGroup::ConditionalBeginPlay(const FAvaInstancePlaySettings & InWorldPlaySettings)
```

[Разбор связанной реализации](symbols-0836.md#sym-835682)

<a id="sym-835693"></a>

## UAvaGameInstancePlayableGroup::RequestEndPlayWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.h, строка 33 · prototype

```
void UAvaGameInstancePlayableGroup::RequestEndPlayWorld(bool bInForceImmediate)
```

[Разбор связанной реализации](symbols-0836.md#sym-835683)

<a id="sym-835694"></a>

## UAvaGameInstancePlayableGroup::ConditionalRequestUnloadWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.h, строка 34 · prototype

```
bool UAvaGameInstancePlayableGroup::ConditionalRequestUnloadWorld(bool bForceImmediate)
```

[Разбор связанной реализации](symbols-0836.md#sym-835688)

<a id="sym-835695"></a>

## UAvaGameInstancePlayableGroup::IsWorldPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.h, строка 35 · prototype

```
bool UAvaGameInstancePlayableGroup::IsWorldPlaying() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835684)

<a id="sym-835696"></a>

## UAvaGameInstancePlayableGroup::IsRenderTargetReady

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.h, строка 36 · prototype

```
bool UAvaGameInstancePlayableGroup::IsRenderTargetReady() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835685)

<a id="sym-835697"></a>

## UAvaGameInstancePlayableGroup::GetRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.h, строка 37 · prototype

```
UTextureRenderTarget2D * UAvaGameInstancePlayableGroup::GetRenderTarget() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835686)

<a id="sym-835698"></a>

## UAvaGameInstancePlayableGroup::GetPlayWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameInstancePlayableGroup.h, строка 38 · prototype

```
UWorld * UAvaGameInstancePlayableGroup::GetPlayWorld() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835687)

<a id="sym-835699"></a>

## UAvaGameViewportPlayableGroup::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.cpp, строка 16 · function

```
UAvaGameViewportPlayableGroup * UAvaGameViewportPlayableGroup::Create(UObject * InOuter,UGameInstance * InGameInstance,UAvaPlayableGroupManager * InPlayableGroupManager)
```

AST · строки 16–33

```
21 Если (InGameInstance)
23   Объявляет — UAvaGameViewportPlayableGroup* PlayableGroup = NewObject<UAvaGameViewportPlayableGroup>(InOuter);
24   Записывает в PlayableGroup->ParentPlayableGroupManagerWeak значение InPlayableGroupManager
25   Записывает в PlayableGroup->GameInstance значение InGameInstance
26   Если (UAvaPlayableGroupSubsystem* PlayableGroupSubsystem = InGameInstance->GetSubsystem<UAvaPlayableGroupSubsystem>())
28     Записывает в PlayableGroupSubsystem->PlayableGroupManager значение InPlayableGroupManager
30   Возвращает PlayableGroup
32 Возвращает nullptr
```

<a id="sym-835700"></a>

## UAvaGameViewportPlayableGroup::~UAvaGameViewportPlayableGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.cpp, строка 35 · function

```
UAvaGameViewportPlayableGroup::~UAvaGameViewportPlayableGroup()
```

Передаёт управление UnregisterViewportDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает UnregisterViewportDelegates()
```

<a id="sym-835701"></a>

## UAvaGameViewportPlayableGroup::DetachGameInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.cpp, строка 40 · function

```
void UAvaGameViewportPlayableGroup::DetachGameInstance()
```

AST · строки 40–45

```
42 Вызывает UnregisterViewportDelegates()
43 Записывает в GameInstance значение nullptr
44 Записывает в bIsPlaying значение false
```

<a id="sym-835702"></a>

## UAvaGameViewportPlayableGroup::ConditionalBeginPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.cpp, строка 47 · function

```
bool UAvaGameViewportPlayableGroup::ConditionalBeginPlay(const FAvaInstancePlaySettings & InWorldPlaySettings)
```

AST · строки 47–58

```
49 Записывает в ViewportRenderTargetWeak значение InWorldPlaySettings.RenderTarget
51 Если (!bIsPlaying)
53   Вызывает RegisterViewportDelegates()
54   Записывает в bIsPlaying значение true
55   Возвращает true
57 Возвращает false
```

<a id="sym-835703"></a>

## UAvaGameViewportPlayableGroup::RequestEndPlayWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.cpp, строка 60 · function

```
void UAvaGameViewportPlayableGroup::RequestEndPlayWorld(bool bInForceImmediate)
```

AST · строки 60–64

```
62 Вызывает UnregisterViewportDelegates()
63 Записывает в bIsPlaying значение false
```

<a id="sym-835704"></a>

## UAvaGameViewportPlayableGroup::GetRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.cpp, строка 66 · function

```
UTextureRenderTarget2D * UAvaGameViewportPlayableGroup::GetRenderTarget() const
```

AST · строки 66–73

```
68 Если (UTextureRenderTarget2D* ViewportRenderTarget = ViewportRenderTargetWeak.Get())
70   Возвращает ViewportRenderTarget
72 Возвращает ManagedRenderTarget
```

<a id="sym-835705"></a>

## UAvaGameViewportPlayableGroup::RegisterViewportDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.cpp, строка 75 · function

```
void UAvaGameViewportPlayableGroup::RegisterViewportDelegates()
```

AST · строки 75–81

```
77 Если (!UGameViewportClient::OnViewportRendered().IsBoundToObject(this))
79   Вызывает UGameViewportClient::OnViewportRendered().AddUObject(this, &UAvaGameViewportPlayableGroup::OnViewportRendered)
```

<a id="sym-835706"></a>

## UAvaGameViewportPlayableGroup::UnregisterViewportDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.cpp, строка 83 · function

```
void UAvaGameViewportPlayableGroup::UnregisterViewportDelegates()
```

AST · строки 83–86

```
85 Вызывает UGameViewportClient::OnViewportRendered().RemoveAll(this)
```

<a id="sym-835707"></a>

## UAvaGameViewportPlayableGroup::OnViewportRendered

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.cpp, строка 88 · function

```
void UAvaGameViewportPlayableGroup::OnViewportRendered(FViewport * InViewport)
```

AST · строки 88–110

```
91 Если (GameInstance)
93   Если (const UGameViewportClient* GameViewportClient = GameInstance->GetGameViewportClient())
95     Если (GameViewportClient->Viewport == InViewport)
97       Вызывает CopyViewportRenderTarget(InViewport)
98       Завершает вызов без значения
103 Ветка препроцессора — #if WITH_EDITOR
105   Если (GCurrentLevelEditingViewportClient && GCurrentLevelEditingViewportClient->Viewport == InViewport)
107     Вызывает CopyViewportRenderTarget(InViewport)
```

<a id="sym-835708"></a>

## UAvaGameViewportPlayableGroup::CopyViewportRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.cpp, строка 112 · function

```
void UAvaGameViewportPlayableGroup::CopyViewportRenderTarget(FViewport * InViewport) const
```

AST · строки 112–149

```
114 Если (!ViewportRenderTargetWeak.IsValid())
116   Завершает вызов без значения
119 Объявляет — TWeakObjectPtr<UTextureRenderTarget2D> RenderTargetWeak = ViewportRenderTargetWeak;
121 Объявляет — const FTextureRHIRef SourceRef = InViewport->GetRenderTargetTexture();
122 Если (!SourceRef.IsValid())
124   Завершает вызов без значения
127 Вызывает ENQUEUE_RENDER_COMMAND(CopyViewportRenderTarget)([SourceRef, RenderTargetWeak](FRHICommandListImmediate& RHICmdList) { UTextureRenderTarget2D* Target = RenderTargetWeak.Get(); if (!Target) { return; } const FTextureRenderTargetResource* TargetResource = Target->GetRenderTargetResource(); if (!TargetResource) { return; } const FTextureRHIRef TargetRef = TargetResource->GetRenderTargetTexture(); if (!TargetRef.IsValid()) { return; } UE::AvaBroadcastRenderTargetMediaUtils::CopyTexture(RHICmdList, SourceRef, TargetRef); })
```

<a id="sym-835709"></a>

## UAvaGameViewportPlayableGroup::CopyViewportRenderTarget::__anon303482ad0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.cpp, строка 128 · function

```
UAvaGameViewportPlayableGroup::CopyViewportRenderTarget::__anon303482ad0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 128–148

```
127 Захват лямбды — [SourceRef, RenderTargetWeak]
129 Объявляет — UTextureRenderTarget2D* Target = RenderTargetWeak.Get();
130 Если (!Target)
132   Завершает вызов без значения
135 Объявляет — const FTextureRenderTargetResource* TargetResource = Target->GetRenderTargetResource();
136 Если (!TargetResource)
138   Завершает вызов без значения
141 Объявляет — const FTextureRHIRef TargetRef = TargetResource->GetRenderTargetTexture();
142 Если (!TargetRef.IsValid())
144   Завершает вызов без значения
147 Вызывает UE::AvaBroadcastRenderTargetMediaUtils::CopyTexture(RHICmdList, SourceRef, TargetRef)
```

<a id="sym-835710"></a>

## UAvaGameViewportPlayableGroup::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.h, строка 27 · prototype

```
UAvaGameViewportPlayableGroup * UAvaGameViewportPlayableGroup::Create(UObject * InOuter,UGameInstance * InGameInstance,UAvaPlayableGroupManager * InPlayableGroupManager)
```

[Разбор связанной реализации](symbols-0836.md#sym-835699)

<a id="sym-835711"></a>

## UAvaGameViewportPlayableGroup::DetachGameInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.h, строка 34 · prototype

```
void UAvaGameViewportPlayableGroup::DetachGameInstance()
```

[Разбор связанной реализации](symbols-0836.md#sym-835701)

<a id="sym-835712"></a>

## UAvaGameViewportPlayableGroup::ConditionalBeginPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.h, строка 37 · prototype

```
bool UAvaGameViewportPlayableGroup::ConditionalBeginPlay(const FAvaInstancePlaySettings & InWorldPlaySettings)
```

[Разбор связанной реализации](symbols-0836.md#sym-835702)

Комментарий исходника

```
~ Begin UAvaPlayableGroup
```

<a id="sym-835713"></a>

## UAvaGameViewportPlayableGroup::RequestEndPlayWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.h, строка 38 · prototype

```
void UAvaGameViewportPlayableGroup::RequestEndPlayWorld(bool bInForceImmediate)
```

[Разбор связанной реализации](symbols-0836.md#sym-835703)

<a id="sym-835714"></a>

## UAvaGameViewportPlayableGroup::GetRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.h, строка 39 · prototype

```
UTextureRenderTarget2D * UAvaGameViewportPlayableGroup::GetRenderTarget() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835704)

<a id="sym-835715"></a>

## UAvaGameViewportPlayableGroup::RegisterViewportDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.h, строка 43 · prototype

```
void UAvaGameViewportPlayableGroup::RegisterViewportDelegates()
```

[Разбор связанной реализации](symbols-0836.md#sym-835705)

<a id="sym-835716"></a>

## UAvaGameViewportPlayableGroup::UnregisterViewportDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.h, строка 44 · prototype

```
void UAvaGameViewportPlayableGroup::UnregisterViewportDelegates()
```

[Разбор связанной реализации](symbols-0836.md#sym-835706)

<a id="sym-835717"></a>

## UAvaGameViewportPlayableGroup::CopyViewportRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.h, строка 45 · prototype

```
void UAvaGameViewportPlayableGroup::CopyViewportRenderTarget(FViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835708)

<a id="sym-835718"></a>

## UAvaGameViewportPlayableGroup::OnViewportRendered

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaGameViewportPlayableGroup.h, строка 46 · prototype

```
void UAvaGameViewportPlayableGroup::OnViewportRendered(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0836.md#sym-835707)

<a id="sym-835719"></a>

## UAvaRemoteProxyPlayableGroup::ConditionalBeginPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaRemoteProxyPlayableGroup.cpp, строка 5 · function

```
bool UAvaRemoteProxyPlayableGroup::ConditionalBeginPlay(const FAvaInstancePlaySettings & InWorldPlaySettings)
```

AST · строки 5–13

```
7 Если (!bIsPlaying)
9   Записывает в bIsPlaying значение true
10   Возвращает true
12 Возвращает false
```

<a id="sym-835720"></a>

## UAvaRemoteProxyPlayableGroup::RequestEndPlayWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaRemoteProxyPlayableGroup.cpp, строка 15 · function

```
void UAvaRemoteProxyPlayableGroup::RequestEndPlayWorld(bool bInForceImmediate)
```

Выполняет присваивание bIsPlaying из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в bIsPlaying значение false
```

<a id="sym-835721"></a>

## UAvaRemoteProxyPlayableGroup::ConditionalBeginPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaRemoteProxyPlayableGroup.h, строка 18 · prototype

```
bool UAvaRemoteProxyPlayableGroup::ConditionalBeginPlay(const FAvaInstancePlaySettings & InWorldPlaySettings)
```

[Разбор связанной реализации](symbols-0836.md#sym-835719)

Комментарий исходника

```
~ Begin UAvaPlayableGroup
```

<a id="sym-835722"></a>

## UAvaRemoteProxyPlayableGroup::RequestEndPlayWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/PlayableGroups/AvaRemoteProxyPlayableGroup.h, строка 19 · prototype

```
void UAvaRemoteProxyPlayableGroup::RequestEndPlayWorld(bool bInForceImmediate)
```

[Разбор связанной реализации](symbols-0836.md#sym-835720)

<a id="sym-835723"></a>

## UE::AvaMedia::LevelStreamingPlayable::Private::FindOrAddPlayableAssetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 48 · function

```
UAvaPlayableAssetUserData * UE::AvaMedia::LevelStreamingPlayable::Private::FindOrAddPlayableAssetUserData(ULevel * InLevel)
```

AST · строки 48–62

```
50 Если (!InLevel)
52   Возвращает nullptr
55 Объявляет — UAvaPlayableAssetUserData* PlayableUserData = InLevel->GetAssetUserData<UAvaPlayableAssetUserData>();
56 Если (!PlayableUserData)
58   Записывает в PlayableUserData значение NewObject<UAvaPlayableAssetUserData>()
59   Вызывает InLevel->AddAssetUserData(PlayableUserData)
61 Возвращает PlayableUserData
```

<a id="sym-835724"></a>

## UE::AvaMedia::LevelStreamingPlayable::Private::FindAvaScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 64 · function

```
AAvaScene * UE::AvaMedia::LevelStreamingPlayable::Private::FindAvaScene(const ULevel * InLevel)
```

AST · строки 64–69

```
66 Объявляет — AAvaScene* AvaScene = nullptr;
67 Вызывает InLevel->Actors.FindItemByClass(&AvaScene)
68 Возвращает AvaScene
```

<a id="sym-835725"></a>

## UE::AvaMedia::LevelStreamingPlayable::Private::GetTransformFromOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 75 · function

```
bool UE::AvaMedia::LevelStreamingPlayable::Private::GetTransformFromOptions(FTransform & OutTransform,const FString & InOptions,const UAvaPlayableGroup * InPlayableGroup,const FAvaSoftAssetPtr & InSourceAsset)
```

AST · строки 75–118

```
78 Объявляет — FString TransformString;
79 Если (FParse::Value(*InOptions,TEXT("Transform="), TransformString))
81   Если (OutTransform.InitFromString(TransformString))
83     Возвращает true
87 Объявляет — FString SpawnPointString;
88 Если (FParse::Value(*InOptions,TEXT("SpawnPointTag="), SpawnPointString))
90   Если (InPlayableGroup)
92     Объявляет — FName SpawnPointName = FName(*SpawnPointString);
93     Если (UWorld* World = InPlayableGroup->GetPlayWorld())
95       Перебор — for (AAvaNullActor* Actor : TActorRange<AAvaNullActor>(World))
97         Если (Actor && Actor->ActorHasTag(SpawnPointName))
99           Записывает в OutTransform значение Actor->GetTransform()
100           Возвращает true
104       Вызывает UE_LOGF(LogAvaPlayable, Verbose, "Loading Level [%ls]: NullActor with tag \"%ls\" was not found.", *InSourceAsset.ToSoftObjectPath().ToString(), *SpawnPointString)
108   Иначе
110     Вызывает UE_LOGF(LogAvaPlayable, Error, "Loading Level [%ls]: \"SpawnPoint\" option was specified but the playable doesn't have a valid playable group.", *InSourceAsset.ToSoftObjectPath().ToString())
116 Записывает в OutTransform значение FTransform::Identity
117 Возвращает false
```

<a id="sym-835726"></a>

## UE::AvaMedia::LevelStreamingPlayable::Private::GetCacheShadersOnLevelLoadMethod

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 124 · function

```
UAvaPlayableLevelStreaming::ECacheShadersOnLevelLoadMethod UE::AvaMedia::LevelStreamingPlayable::Private::GetCacheShadersOnLevelLoadMethod(const FString & InOptions)
```

AST · строки 124–140

```
126 Если (FParse::Param(*InOptions, TEXT("CacheShaders")))
128   Объявляет — constexpr UAvaPlayableLevelStreaming::ECacheShadersOnLevelLoadMethod CacheShadersOnLevelLoadMethods[] = { UAvaPlayableLevelStreaming::ECacheShadersOnLevelLoadMethod::None, UAvaPlayableLevelStreaming::ECacheShadersOnLevelLoadMethod::FirstLoad, UAvaPlayableLevelStreaming::ECacheShadersOnLevelLoadMethod::EveryLoad, };
134   Объявляет — constexpr int32 LastElementIndex = static_cast<int32>(UE_ARRAY_COUNT(CacheShadersOnLevelLoadMethods)) - 1;
136   Объявляет — const int32 Index = FMath::Clamp(CVarCacheShadersOnLevelLoadMethod.GetValueOnGameThread(), 0, LastElementIndex);
137   Возвращает CacheShadersOnLevelLoadMethods[Index]
139 Возвращает UAvaPlayableLevelStreaming::ECacheShadersOnLevelLoadMethod::None
```

<a id="sym-835727"></a>

## UE::AvaMedia::LevelStreamingPlayable::Private::ApplyLevelTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 149 · function

```
AActor * UE::AvaMedia::LevelStreamingPlayable::Private::ApplyLevelTransform(ULevel * InLevel,const FTransform & InTransform,AActor * InExistingPivotActor)
```

AST · строки 149–206

```
152 Объявляет — UWorld* const World = InLevel->GetWorld();
153 Если (!IsValid(World))
155   Возвращает nullptr
158 Объявляет — AActor* PivotActor = InExistingPivotActor;
159 Если (!PivotActor)
161   Объявляет — FActorSpawnParameters SpawnParams;
162   Записывает в SpawnParams.OverrideLevel значение InLevel
163   Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
164   Записывает в SpawnParams.bNoFail значение true
165   Записывает в PivotActor значение World->SpawnActor<AAvaNullActor>(SpawnParams)
167   Если (!PivotActor)
169     Вызывает UE_LOGF(LogAvaPlayable, Error, "Failed to create a pivot actor to transform the level.")
170     Возвращает nullptr
174 Перебор — for (AActor* Actor : InLevel->Actors)
177   Если (Actor && Actor != PivotActor)
180     Если (Actor->GetAttachParentActor())
182       Переходит к следующей итерации — continue;
187     Если (!Actor->AttachToActor(PivotActor, FAttachmentTransformRules::KeepRelativeTransform))
190       Если (USceneComponent* RootComponent = Actor->GetRootComponent())
192         Вызывает RootComponent->SetRelativeLocation_Direct(InTransform.TransformPosition(RootComponent->GetRelativeLocation()))
193         Вызывает RootComponent->SetRelativeRotation_Direct(InTransform.TransformRotation(RootComponent->GetRelativeRotation().Quaternion()).Rotator())
194         Вызывает RootComponent->SetRelativeScale3D_Direct(InTransform.GetScale3D() * RootComponent->GetRelativeScale3D())
197         Вызывает Actor->MarkNeedsRecomputeBoundsOnceForGame()
203 Вызывает PivotActor->SetActorTransform(InTransform)
205 Возвращает PivotActor
```

<a id="sym-835728"></a>

## UE::AvaMedia::LevelStreamingPlayable::Private::GetPlayableStatusFromLevelStreamingState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 208 · function

```
EAvaPlayableStatus UE::AvaMedia::LevelStreamingPlayable::Private::GetPlayableStatusFromLevelStreamingState(ELevelStreamingState InState,bool bInShouldBeLoaded)
```

AST · строки 208–237

```
210 Выбор ветви — switch (InState)
212   Ветка ELevelStreamingState::Removed
213     Возвращает EAvaPlayableStatus::Unloaded
215   Ветка ELevelStreamingState::Unloaded
218     Возвращает bInShouldBeLoaded ? EAvaPlayableStatus::Loading : EAvaPlayableStatus::Unloaded
220   Ветка ELevelStreamingState::FailedToLoad
221     Возвращает EAvaPlayableStatus::Error
223   Ветка ELevelStreamingState::Loading
224     Возвращает EAvaPlayableStatus::Loading
226   Ветка ELevelStreamingState::LoadedNotVisible
227   Ветка ELevelStreamingState::MakingVisible
228   Ветка ELevelStreamingState::MakingInvisible
229     Возвращает EAvaPlayableStatus::Loaded
231   Ветка ELevelStreamingState::LoadedVisible
232     Возвращает EAvaPlayableStatus::Visible
234   Ветка default
235     Возвращает EAvaPlayableStatus::Error
```

<a id="sym-835729"></a>

## UE::AvaMedia::LevelStreamingPlayable::Private::GetPlayableStatusFromLevelStreaming

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 239 · function

```
EAvaPlayableStatus UE::AvaMedia::LevelStreamingPlayable::Private::GetPlayableStatusFromLevelStreaming(const ULevelStreaming * InLevelStreaming)
```

AST · строки 239–247

```
241 Если (!InLevelStreaming)
243   Возвращает EAvaPlayableStatus::Unloaded
246 Возвращает GetPlayableStatusFromLevelStreamingState(InLevelStreaming->GetLevelStreamingState(), InLevelStreaming->ShouldBeLoaded())
```

<a id="sym-835730"></a>

## UE::AvaMedia::LevelStreamingPlayable::Private::GetLevelStreamingState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 249 · function

```
ELevelStreamingState UE::AvaMedia::LevelStreamingPlayable::Private::GetLevelStreamingState(const ULevelStreaming * InLevelStreaming)
```

AST · строки 249–252

```
251 Возвращает InLevelStreaming ? InLevelStreaming->GetLevelStreamingState() : ELevelStreamingState::Unloaded
```

<a id="sym-835731"></a>

## UE::AvaMedia::LevelStreamingPlayable::Private::GetPlayableStatusRelevanceShouldBeUnloaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 254 · function

```
int32 UE::AvaMedia::LevelStreamingPlayable::Private::GetPlayableStatusRelevanceShouldBeUnloaded(EAvaPlayableStatus InStatus)
```

AST · строки 254–273

```
256 Выбор ветви — switch (InStatus)
258   Ветка EAvaPlayableStatus::Unknown
259     Возвращает 0
260   Ветка EAvaPlayableStatus::Error
261     Возвращает 1
262   Ветка EAvaPlayableStatus::Unloaded
263     Возвращает 2
264   Ветка EAvaPlayableStatus::Loading
265     Возвращает 3
266   Ветка EAvaPlayableStatus::Loaded
267     Возвращает 4
268   Ветка EAvaPlayableStatus::Visible
269     Возвращает 5
270   Ветка default
271     Возвращает 0
```

<a id="sym-835732"></a>

## UE::AvaMedia::LevelStreamingPlayable::Private::GetPlayableStatusRelevanceShouldBeLoadedOrVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 275 · function

```
int32 UE::AvaMedia::LevelStreamingPlayable::Private::GetPlayableStatusRelevanceShouldBeLoadedOrVisible(EAvaPlayableStatus InStatus)
```

AST · строки 275–294

```
277 Выбор ветви — switch (InStatus)
279   Ветка EAvaPlayableStatus::Unknown
280     Возвращает 0
281   Ветка EAvaPlayableStatus::Error
282     Возвращает 1
283   Ветка EAvaPlayableStatus::Unloaded
284     Возвращает 5
285   Ветка EAvaPlayableStatus::Loading
286     Возвращает 4
287   Ветка EAvaPlayableStatus::Loaded
288     Возвращает 3
289   Ветка EAvaPlayableStatus::Visible
290     Возвращает 2
291   Ветка default
292     Возвращает 0
```

<a id="sym-835733"></a>

## UE::AvaMedia::LevelStreamingPlayable::Private::GetPlayableStatusRelevance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 300 · function

```
int32 UE::AvaMedia::LevelStreamingPlayable::Private::GetPlayableStatusRelevance(EAvaPlayableStatus InStatus,bool bInShouldBeLoaded,bool bInShouldBeVisible)
```

AST · строки 300–309

```
303 Если (bInShouldBeLoaded || bInShouldBeVisible)
305   Возвращает GetPlayableStatusRelevanceShouldBeLoadedOrVisible(InStatus)
308 Возвращает GetPlayableStatusRelevanceShouldBeUnloaded(InStatus)
```

<a id="sym-835734"></a>

## UAvaPlayableLevelStreaming::LoadAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 312 · function

```
bool UAvaPlayableLevelStreaming::LoadAsset(const FAvaSoftAssetPtr & InSourceAsset,bool bInInitiallyVisible,const FString & InLoadOptions)
```

AST · строки 312–342

```
314 Если (!PlayableGroup)
316   Возвращает false
320 Вызывает PlayableGroup->ConditionalCreateWorld()
323 Записывает в bHasTransform значение UE::AvaMedia::LevelStreamingPlayable::Private::GetTransformFromOptions(LevelTransform, InLoadOptions, PlayableGroup, InSourceAsset)
326 Записывает в CacheShadersOnLevelLoadMethod значение UE::AvaMedia::LevelStreamingPlayable::Private::GetCacheShadersOnLevelLoadMethod(InLoadOptions)
328 Объявляет — const FAvaInstanceSettings& PlaybackInstanceSettings = IAvaMediaModule::Get().GetAvaInstanceSettings();
329 Записывает в bLoadSubPlayables значение PlaybackInstanceSettings.bEnableLoadSubPlayables
331 Вызывает check(InSourceAsset.GetAssetType() == EMotionDesignAssetType::World)
333 Объявляет — const bool bAssetLoading = LoadLevel(TSoftObjectPtr<UWorld>(InSourceAsset.ToSoftObjectPath()), FTransform::Identity, bInInitiallyVisible);
334 Если (bAssetLoading)
337   Записывает в SynchronizedLevelStreamingState значение UE::AvaMedia::LevelStreamingPlayable::Private::GetLevelStreamingState(LevelStreaming)
338   Вызывает UpdatePlayableStatus(SynchronizedLevelStreamingState)
339   Вызывает PlayableGroup->NotifyLevelStreaming(this)
341 Возвращает bAssetLoading
```

<a id="sym-835735"></a>

## UAvaPlayableLevelStreaming::UnloadAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 344 · function

```
bool UAvaPlayableLevelStreaming::UnloadAsset()
```

AST · строки 344–379

```
346 Если (Scene)
348   Вызывает FAvaRemoteControlUtils::UnregisterRemoteControlPreset(Scene->GetRemoteControlPreset())
351 Вызывает UnloadSubPlayables()
354 Если (LevelStreaming)
356   Записывает в LevelStreaming->bShouldBlockOnUnload значение false
357   Вызывает LevelStreaming->SetShouldBeVisible(false)
358   Вызывает LevelStreaming->SetShouldBeLoaded(false)
359   Вызывает LevelStreaming->SetIsRequestingUnloadAndRemoval(true)
360   Вызывает LevelStreaming->OnLevelShown.RemoveAll(this)
361   Вызывает LevelStreaming->OnLevelLoaded.RemoveAll(this)
363   Объявляет — const ULevel* const Level = LevelStreaming->GetLoadedLevel();
364   Если (IsValid(Level) && Level->GetPackage())
367     Вызывает Level->GetPackage()->SetPackageFlags(PKG_PlayInEditor)
370 Записывает в LevelStreaming значение nullptr
371 Записывает в Scene значение nullptr
372 Вызывает SourceLevel.Reset()
375 Записывает в SynchronizedLevelStreamingState значение UE::AvaMedia::LevelStreamingPlayable::Private::GetLevelStreamingState(LevelStreaming)
376 Вызывает UpdatePlayableStatus(SynchronizedLevelStreamingState)
378 Возвращает true
```

<a id="sym-835736"></a>

## UAvaPlayableLevelStreaming::UpdatePlayableStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 381 · function

```
void UAvaPlayableLevelStreaming::UpdatePlayableStatus(ELevelStreamingState InNewState)
```

AST · строки 381–414

```
383 Объявляет — using namespace UE::AvaMedia::LevelStreamingPlayable::Private;
385 Объявляет — bool bShouldBeLoaded = LevelStreaming ? LevelStreaming->ShouldBeLoaded() : false;
386 Объявляет — bool bShouldBeVisible = LevelStreaming ? LevelStreaming->ShouldBeVisible() : false;
388 Объявляет — EAvaPlayableStatus MostRelevantStatus = EAvaPlayableStatus::Unknown;
389 Объявляет — int32 HighestRelevance = -1;
391 Объявляет — auto CompareAndSetMostRelevantStatus = [&MostRelevantStatus, &HighestRelevance, bShouldBeLoaded, bShouldBeVisible](EAvaPlayableStatus InStatus) { const int32 CurrentRelevance = GetPlayableStatusRelevance(InStatus, bShouldBeLoaded, bShouldBeVisible); if (CurrentRelevance > HighestRelevance) { MostRelevantStatus = InStatus; HighestRelevance = CurrentRelevance; } };
402 Перебор — for (const UAvaPlayableLevelStreaming* SubPlayable : SubPlayables)
404   Вызывает CompareAndSetMostRelevantStatus(SubPlayable->GetPlayableStatus())
407 Вызывает CompareAndSetMostRelevantStatus(GetPlayableStatusFromLevelStreamingState(InNewState, bShouldBeLoaded))
409 Если (PlayableStatus != MostRelevantStatus)
411   Записывает в PlayableStatus значение MostRelevantStatus
412   Вызывает NotifyPlayableStatusChanged()
```

<a id="sym-835737"></a>

## UAvaPlayableLevelStreaming::UpdatePlayableStatus::__anoncf3277fb0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 392 · function

```
UAvaPlayableLevelStreaming::UpdatePlayableStatus::__anoncf3277fb0102(EAvaPlayableStatus InStatus)
```

Лямбда AST · строки 392–399

```
391 Захват лямбды — [&MostRelevantStatus, &HighestRelevance, bShouldBeLoaded, bShouldBeVisible]
393 Объявляет — const int32 CurrentRelevance = GetPlayableStatusRelevance(InStatus, bShouldBeLoaded, bShouldBeVisible);
394 Если (CurrentRelevance > HighestRelevance)
396   Записывает в MostRelevantStatus значение InStatus
397   Записывает в HighestRelevance значение CurrentRelevance
```

<a id="sym-835738"></a>

## UAvaPlayableLevelStreaming::IsReadyToPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 416 · function

```
bool UAvaPlayableLevelStreaming::IsReadyToPlay() const
```

AST · строки 416–443

```
418 Если (bCachingShaders)
420   Возвращает false
423 Если (const ULevel* LoadedLevel = GetLoadedLevel())
425   Если (UWorld* const World = LoadedLevel->GetWorld())
427     Объявляет — const UAvaSceneSubsystem* const SceneSubsystem = World->GetSubsystem<UAvaSceneSubsystem>();
428     Если (SceneSubsystem && !SceneSubsystem->IsReadyToPlay(LoadedLevel))
430       Возвращает false
435 Перебор — for (const UAvaPlayableLevelStreaming* SubPlayable : SubPlayables)
437   Если (SubPlayable && !SubPlayable->IsReadyToPlay())
439     Возвращает false
442 Возвращает true
```

<a id="sym-835739"></a>

## UAvaPlayableLevelStreaming::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 445 · function

```
IAvaSceneInterface * UAvaPlayableLevelStreaming::GetSceneInterface() const
```

AST · строки 445–452

```
447 Если (Scene)
449   Возвращает static_cast<IAvaSceneInterface*>(Scene)
451 Возвращает nullptr
```

<a id="sym-835740"></a>

## UAvaPlayableLevelStreaming::GetShouldBeVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 454 · function

```
bool UAvaPlayableLevelStreaming::GetShouldBeVisible() const
```

AST · строки 454–457

```
456 Возвращает LevelStreaming ? LevelStreaming->GetShouldBeVisibleFlag() : false
```

<a id="sym-835741"></a>

## UAvaPlayableLevelStreaming::SetShouldBeVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 459 · function

```
void UAvaPlayableLevelStreaming::SetShouldBeVisible(bool bInShouldBeVisible)
```

AST · строки 459–470

```
461 Если (LevelStreaming)
463   Вызывает LevelStreaming->SetShouldBeVisible(bInShouldBeVisible)
466 Перебор — for (UAvaPlayableLevelStreaming* SubPlayable : SubPlayables)
468   Вызывает SubPlayable->UpdateVisibilityFromParents()
```

<a id="sym-835742"></a>

## UAvaPlayableLevelStreaming::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 472 · function

```
void UAvaPlayableLevelStreaming::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 472–508

```
474 Если (!LevelStreaming)
476   Завершает вызов без значения
479 Объявляет — const ULevel* const Level = LevelStreaming->GetLoadedLevel();
480 Если (!IsValid(Level))
482   Завершает вызов без значения
486 Объявляет — const ELevelStreamingState StreamingState = LevelStreaming->GetLevelStreamingState();
487 Объявляет — const bool bIsVisible = StreamingState == ELevelStreamingState::MakingVisible || StreamingState == ELevelStreamingState::LoadedVisible;
489 Если (bIsVisible && (bShouldBeHidden || bWaitingForShowPlayable))
491   Объявляет — TSet<FPrimitiveComponentId> HiddenPrimitives;
493   Объявляет — using namespace UE::AvaMedia::PlayableUtils;
495   Перебор — for (TObjectPtr<AActor> Actor : Level->Actors)
497     Если (IsValid(Actor))
499       Вызывает AddPrimitiveComponentIds(Actor, HiddenPrimitives)
503   Если (!HiddenPrimitives.IsEmpty())
505     Вызывает InView.HiddenPrimitives.Append(HiddenPrimitives)
```

<a id="sym-835743"></a>

## UAvaPlayableLevelStreaming::LoadLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 510 · function

```
bool UAvaPlayableLevelStreaming::LoadLevel(const TSoftObjectPtr<UWorld> & InSourceLevel,const FTransform & InTransform,bool bInInitiallyVisible)
```

AST · строки 510–545

```
512 Если (SourceLevel == InSourceLevel)
515   Возвращает false
518 Если (!PlayableGroup)
520   Возвращает false
523 Объявляет — bool bSuccess = false;
525 Объявляет — ULevelStreamingDynamic::FLoadLevelInstanceParams Params(PlayableGroup->GetPlayWorld(), InSourceLevel.GetLongPackageName(), InTransform);
526 Записывает в Params.bLoadAsTempPackage значение true
527 Записывает в Params.bInitiallyVisible значение bInInitiallyVisible
529 Записывает в LevelStreaming значение ULevelStreamingDynamic::LoadLevelInstance(Params, bSuccess)
531 Если (!bSuccess || !LevelStreaming)
533   Вызывает UE_LOGF(LogAvaPlayable, Error, "[%ls]: Failed to load level instance `%ls`.", *GetPathNameSafe(this), *InSourceLevel.ToString())
534   Возвращает false
537 Записывает в SourceLevel значение InSourceLevel
540 Записывает в bHasEverCachedShaders значение false
542 Вызывает LevelStreaming->SetShouldBeLoaded(true)
543 Вызывает LevelStreaming->SetShouldBeVisible(bInInitiallyVisible)
544 Возвращает true
```

<a id="sym-835744"></a>

## UAvaPlayableLevelStreaming::HandleTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 547 · function

```
void UAvaPlayableLevelStreaming::HandleTransitionEvent(UAvaPlayable * InPlayable,UAvaPlayableTransition * InTransition,EAvaPlayableTransitionEventFlags InTransitionFlags)
```

AST · строки 547–553

```
549 Если (InPlayable == this && EnumHasAnyFlags(InTransitionFlags, EAvaPlayableTransitionEventFlags::ShowPlayable))
551   Записывает в bWaitingForShowPlayable значение false
```

<a id="sym-835745"></a>

## UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 555 · function

```
void UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged(UWorld * InWorld,const ULevelStreaming * InLevelStreaming,ULevel * InLevelIfLoaded,ELevelStreamingState InPreviousState,ELevelStreamingState InNewState)
```

AST · строки 555–598

```
562 Если (InLevelStreaming != LevelStreaming)
564   Завершает вызов без значения
567 Объявляет — using namespace UE::AvaMedia::LevelStreamingPlayable::Private;
570 Если (UAvaPlayableAssetUserData* PlayableUserData = FindOrAddPlayableAssetUserData(InLevelIfLoaded))
572   Записывает в PlayableUserData->PlayableWeak значение this
576 Объявляет — TWeakObjectPtr<UAvaPlayableLevelStreaming> ThisPlayableWeak(this);
577 Объявляет — auto SyncEventHandler = [ThisPlayableWeak, InNewState]() { if (UAvaPlayableLevelStreaming* ThisPlayable = ThisPlayableWeak.Get()) { ThisPlayable->OnLevelStreamingStateChanged_Synchronized(InNewState); } };
587 Объявляет — const FString InstanceIdString = GetInstanceId().IsValid() ? GetInstanceId().ToString() : GetSourceAssetPath().ToString();
590 Объявляет — FString SyncEventSignature = FString(TEXT("Playable_")) + InstanceIdString + FString(TEXT("_LevelStreaming_")) + EnumToString(InNewState);
594 Если (!GetPlayableGroup()->IsSynchronizedEventPushed(SyncEventSignature))
596   Вызывает GetPlayableGroup()->PushSynchronizedEvent(MoveTemp(SyncEventSignature), MoveTemp(SyncEventHandler))
```

<a id="sym-835746"></a>

## UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged::__anoncf3277fb0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 578 · function

```
UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged::__anoncf3277fb0202()
```

Лямбда AST · строки 578–583

```
577 Захват лямбды — [ThisPlayableWeak, InNewState]
579 Если (UAvaPlayableLevelStreaming* ThisPlayable = ThisPlayableWeak.Get())
581   Вызывает ThisPlayable->OnLevelStreamingStateChanged_Synchronized(InNewState)
```

<a id="sym-835747"></a>

## UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged_Synchronized

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 600 · function

```
void UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged_Synchronized(ELevelStreamingState InNewState)
```

AST · строки 600–710

```
602 Если (!LevelStreaming)
604   Завершает вызов без значения
609 Записывает в SynchronizedLevelStreamingState значение InNewState
611 Если (InNewState == ELevelStreamingState::FailedToLoad)
613   Вызывает UE_LOGF(LogAvaPlayable, Error, "Level \"%ls\" failed to load.", *LevelStreaming->PackageNameToLoad.ToString())
615 Иначе
615   Если (InNewState == ELevelStreamingState::LoadedNotVisible || InNewState == ELevelStreamingState::LoadedVisible)
617     Объявляет — ULevel* Level = LevelStreaming->GetLoadedLevel();
618     Если (!IsValid(Level))
620       Завершает вызов без значения
623     Если (UWorld* OuterWorld = Level->GetTypedOuter<UWorld>())
627       Записывает в OuterWorld->WorldType значение EWorldType::GamePreview
629       Если (UPackage* Package = OuterWorld->GetPackage())
632         Вызывает Package->SetFlags(RF_Transient)
635       Если (bLoadSubPlayables)
637         Вызывает LoadSubPlayables(OuterWorld)
642     Если (Level->GetPackage())
644       Вызывает FAvaPlaybackUtils::FlushPackageLoading(Level->GetPackage())
647     Если (bHasTransform && !bTransformApplied)
649       Записывает в PivotActorForTransform значение UE::AvaMedia::LevelStreamingPlayable::Private::ApplyLevelTransform(Level, LevelTransform, PivotActorForTransform.Get())
650       Записывает в bTransformApplied значение true
654     Вызывает ResolveScene(Level)
656     Объявляет — FName ShaderProfile;
657     Объявляет — bool bShouldCacheShaders = false;
664     Если (InNewState == ELevelStreamingState::LoadedNotVisible && CacheShadersOnLevelLoadMethod != ECacheShadersOnLevelLoadMethod::None)
667       Если (!bHasEverCachedShaders || CacheShadersOnLevelLoadMethod == ECacheShadersOnLevelLoadMethod::EveryLoad)
669         Записывает в ShaderProfile значение GetDefault<UAvaMaterialCacheSettings>()->GetOfflineProfile()
670         Записывает в bShouldCacheShaders значение true
673     Иначе
673       Если (InNewState == ELevelStreamingState::LoadedVisible && UE::AvaMedia::LevelStreamingPlayable::Private::CVarRuntimePrecacheShaders.GetValueOnGameThread())
675         Записывает в ShaderProfile значение GetDefault<UAvaMaterialCacheSettings>()->GetRealtimeProfile()
676         Записывает в bShouldCacheShaders значение true
680     Если (bShouldCacheShaders && !bCachingShaders)
682       Объявляет — UE::Ava::FMaterialCacheHelper& MaterialCacheHelper = UE::Ava::FMaterialCacheHelper::Get();
683       Вызывает MaterialCacheHelper.RequestCacheMaterials(Level, ShaderProfile)
684       Записывает в bCachingShaders значение MaterialCacheHelper.IsCaching(Level)
685       Записывает в bHasEverCachedShaders значение true
687       Если (bCachingShaders)
689         Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [this](float) { const ULevel* const Level = LevelStreaming ? LevelStreaming->GetLoadedLevel() : nullptr; if (Level) { bCachingShaders = UE::Ava::FMaterialCacheHelper::Get().IsCaching(Level); } else { bCachingShaders = false; } // Continue ticking until caching shaders stops return bCachingShaders; }))
709 Вызывает UpdatePlayableStatus(SynchronizedLevelStreamingState)
```

<a id="sym-835748"></a>

## UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged_Synchronized::__anoncf3277fb0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 691 · function

```
UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged_Synchronized::__anoncf3277fb0302(float)
```

Лямбда AST · строки 691–703

```
690 Захват лямбды — [this]
692 Объявляет — const ULevel* const Level = LevelStreaming ? LevelStreaming->GetLoadedLevel() : nullptr;
693 Если (Level)
695   Записывает в bCachingShaders значение UE::Ava::FMaterialCacheHelper::Get().IsCaching(Level)
697 Иначе
699   Записывает в bCachingShaders значение false
702 Возвращает bCachingShaders
```

<a id="sym-835749"></a>

## UAvaPlayableLevelStreaming::NotifyPlayableStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 712 · function

```
void UAvaPlayableLevelStreaming::NotifyPlayableStatusChanged()
```

AST · строки 712–744

```
714 Объявляет — using namespace UE::AvaPlayback::Utils;
716 Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable \"%ls\" (id:%ls) Status Changed: %ls", *GetBriefFrameInfo(), *GetSourceAssetPath().GetAssetName(), *GetInstanceId().ToString(), *StaticEnumToString(PlayableStatus))
724 Если (GetPlayableStatus() == EAvaPlayableStatus::Visible)
726   Если (bOnPlayQueued)
728     Записывает в bOnPlayQueued значение false
729     Вызывает OnPlay()
733 Вызывает OnPlayableStatusChanged().Broadcast(this)
736 Перебор — for (const TObjectKey<UAvaPlayableLevelStreaming>& ParentPlayableKey : ParentPlayables)
738   Если (UAvaPlayableLevelStreaming* ParentPlayable = ParentPlayableKey.ResolveObjectPtr())
741     Вызывает ParentPlayable->UpdatePlayableStatus(ParentPlayable->SynchronizedLevelStreamingState)
```

<a id="sym-835750"></a>

## UAvaPlayableLevelStreaming::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 746 · function

```
void UAvaPlayableLevelStreaming::BindDelegates()
```

AST · строки 746–756

```
748 Если (!FLevelStreamingDelegates::OnLevelStreamingStateChanged.IsBoundToObject(this))
750   Вызывает FLevelStreamingDelegates::OnLevelStreamingStateChanged.AddUObject(this, &UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged)
752 Если (!UAvaPlayable::OnTransitionEvent().IsBoundToObject(this))
754   Вызывает UAvaPlayable::OnTransitionEvent().AddUObject(this, &UAvaPlayableLevelStreaming::HandleTransitionEvent)
```

<a id="sym-835751"></a>

## UAvaPlayableLevelStreaming::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 758 · function

```
void UAvaPlayableLevelStreaming::UnbindDelegates()
```

AST · строки 758–762

```
760 Вызывает FLevelStreamingDelegates::OnLevelStreamingStateChanged.RemoveAll(this)
761 Вызывает UAvaPlayable::OnTransitionEvent().RemoveAll(this)
```

<a id="sym-835752"></a>

## UAvaPlayableLevelStreaming::GetLoadedLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 764 · function

```
ULevel * UAvaPlayableLevelStreaming::GetLoadedLevel() const
```

AST · строки 764–773

```
766 Если (!LevelStreaming)
768   Возвращает nullptr
771 Объявляет — ULevel* Level = LevelStreaming->GetLoadedLevel();
772 Возвращает IsValid(Level) ? Level : nullptr
```

<a id="sym-835753"></a>

## UAvaPlayableLevelStreaming::ResolveScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 775 · function

```
void UAvaPlayableLevelStreaming::ResolveScene(const ULevel * InLevel)
```

AST · строки 775–790

```
777 Если (!IsValid(Scene))
779   Записывает в Scene значение UE::AvaMedia::LevelStreamingPlayable::Private::FindAvaScene((InLevel))
780   Если (Scene)
782     Вызывает FAvaRemoteControlUtils::RegisterRemoteControlPreset(Scene->GetRemoteControlPreset(), /*bInEnsureUniqueId*/ true)
783     Вызывает FAvaRemoteControlRebind::RebindUnboundEntities(Scene->GetRemoteControlPreset(), InLevel)
785   Иначе
787     Вызывает UE_LOGF(LogAvaPlayable, Error, "Loaded level \"%ls\" is not an Motion Design level.", *LevelStreaming->PackageNameToLoad.ToString())
```

<a id="sym-835754"></a>

## UAvaPlayableLevelStreaming::InitPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 792 · function

```
bool UAvaPlayableLevelStreaming::InitPlayable(const FPlayableCreationInfo & InPlayableInfo)
```

AST · строки 792–805

```
795 Записывает в PlayableGroup значение InPlayableInfo.PlayableGroup ? InPlayableInfo.PlayableGroup : InPlayableInfo.PlayableGroupManager->GetOrCreateSharedPlayableGroup(InPlayableInfo.ChannelName, false)
798 Объявляет — const bool bInitSuccess = Super::InitPlayable(InPlayableInfo);
800 Если (bInitSuccess)
802   Вызывает BindDelegates()
804 Возвращает bInitSuccess
```

<a id="sym-835755"></a>

## UAvaPlayableLevelStreaming::OnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 807 · function

```
void UAvaPlayableLevelStreaming::OnPlay()
```

AST · строки 807–850

```
809 Если (!LevelStreaming || !GetPlayableGroup())
811   Завершает вызов без значения
814 Если (!LevelStreaming->GetShouldBeVisibleFlag())
817   Вызывает GetPlayableGroup()->RequestSetVisibility(this, true)
820 Объявляет — const ULevel* const Level = LevelStreaming->GetLoadedLevel();
821 Если (!IsValid(Level))
825   Объявляет — const ELevelStreamingState LevelStreamingState = LevelStreaming->GetLevelStreamingState();
826   Вызывает ensure(LevelStreaming->ShouldBeLoaded())
827   Если (LevelStreamingState != ELevelStreamingState::FailedToLoad)
829     Записывает в bOnPlayQueued значение true
831   Иначе
833     Вызывает UE_LOGF(LogAvaPlayable, Error, "Level \"%ls\" is not loading. Current Streaming State: \"%ls\".", *LevelStreaming->PackageNameToLoad.ToString(), EnumToString(LevelStreamingState))
836   Завершает вызов без значения
841 Объявляет — const ELevelStreamingState LevelStreamingState = LevelStreaming->GetLevelStreamingState();
842 Если (LevelStreamingState != ELevelStreamingState::LoadedVisible)
844   Записывает в bOnPlayQueued значение true
845   Завершает вызов без значения
849 Вызывает ResolveScene(Level)
```

<a id="sym-835756"></a>

## UAvaPlayableLevelStreaming::OnEndPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 852 · function

```
void UAvaPlayableLevelStreaming::OnEndPlay()
```

AST · строки 852–868

```
855 Если (LevelStreaming)
857   Объявляет — const ULevel* const Level = LevelStreaming->GetLoadedLevel();
858   Если (IsValid(Level))
860     Если (UPackage* LevelPackage = Level->GetPackage())
862       Вызывает LevelPackage->ClearDirtyFlag()
866   Вызывает LevelStreaming->SetShouldBeVisible(false)
```

<a id="sym-835757"></a>

## UAvaPlayableLevelStreaming::OnRemoteControlValuesApplied

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 870 · function

```
void UAvaPlayableLevelStreaming::OnRemoteControlValuesApplied()
```

AST · строки 870–896

```
872 Объявляет — const ULevel* const Level = LevelStreaming->GetLoadedLevel();
873 Если (!IsValid(Level))
875   Завершает вызов без значения
878 Объявляет — auto NotifyRemoteControlValuesApplied = [](UObject* InObject) { check(InObject); if (InObject->GetClass()->ImplementsInterface(UAvaRemoteControlInterface::StaticClass())) { IAvaRemoteControlInterface::Execute_OnValuesApplied(InObject); } };
888 Перебор — for (AActor* Actor : Level->Actors)
890   Если (IsValid(Actor))
892     Вызывает NotifyRemoteControlValuesApplied(Actor)
893     Вызывает Actor->ForEachComponent(/*bNestedComps*/false, NotifyRemoteControlValuesApplied)
```

<a id="sym-835758"></a>

## UAvaPlayableLevelStreaming::OnRemoteControlValuesApplied::__anoncf3277fb0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 880 · function

```
UAvaPlayableLevelStreaming::OnRemoteControlValuesApplied::__anoncf3277fb0402(UObject* InObject)
```

Лямбда AST · строки 880–886

```
879 Захват лямбды — []
881 Вызывает check(InObject)
882 Если (InObject->GetClass()->ImplementsInterface(UAvaRemoteControlInterface::StaticClass()))
884   Вызывает IAvaRemoteControlInterface::Execute_OnValuesApplied(InObject)
```

<a id="sym-835759"></a>

## UAvaPlayableLevelStreaming::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 898 · function

```
void UAvaPlayableLevelStreaming::BeginDestroy()
```

AST · строки 898–902

```
900 Вызывает UnbindDelegates()
901 Вызывает Super::BeginDestroy()
```

<a id="sym-835760"></a>

## UAvaPlayableLevelStreaming::LoadSubPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 904 · function

```
void UAvaPlayableLevelStreaming::LoadSubPlayables(const UWorld * InLevelInstanceWorld)
```

AST · строки 904–915

```
906 Вызывает check(InLevelInstanceWorld)
908 Перебор — for (const ULevelStreaming* SubLevelStreaming : InLevelInstanceWorld->GetStreamingLevels())
910   Если (SubLevelStreaming)
912     Вызывает GetOrLoadSubPlayable(SubLevelStreaming)
```

<a id="sym-835761"></a>

## UAvaPlayableLevelStreaming::UnloadSubPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 917 · function

```
void UAvaPlayableLevelStreaming::UnloadSubPlayables()
```

AST · строки 917–939

```
919 Перебор — for (UAvaPlayableLevelStreaming* SubPlayable : SubPlayables)
921   Если (SubPlayable)
923     Вызывает SubPlayable->ParentPlayables.Remove(this)
927     Если (!SubPlayable->HasParentPlayables())
929       Вызывает SubPlayable->UnloadAsset()
930       Если (UAvaPlayableGroup* ParentPlayableGroup = SubPlayable->GetPlayableGroup())
932         Вызывает ParentPlayableGroup->UnregisterPlayable(SubPlayable)
938 Вызывает SubPlayables.Reset()
```

<a id="sym-835762"></a>

## UAvaPlayableLevelStreaming::GetOrLoadSubPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 941 · function

```
void UAvaPlayableLevelStreaming::GetOrLoadSubPlayable(const ULevelStreaming * InLevelStreaming)
```

AST · строки 941–989

```
943 Если (!PlayableGroup)
945   Завершает вызов без значения
948 Объявляет — const FSoftObjectPath SourceAssetPath = InLevelStreaming->GetWorldAsset().ToSoftObjectPath();
951 Перебор — for (const TObjectPtr<UAvaPlayableLevelStreaming>& SubPlayable : SubPlayables)
953   Если (SubPlayable->GetSourceAssetPath() == SourceAssetPath)
955     Завершает вызов без значения
961 Объявляет — TArray<UAvaPlayable*> FoundPlayables;
962 Вызывает PlayableGroup->FindPlayablesBySourceAssetPath(SourceAssetPath, FoundPlayables)
963 Перебор — for (UAvaPlayable* FoundPlayable : FoundPlayables)
965   Если (UAvaPlayableLevelStreaming* ExistingPlayable = Cast<UAvaPlayableLevelStreaming>(FoundPlayable))
968     Если (ExistingPlayable->HasParentPlayables())
970       Вызывает AddSubPlayable(ExistingPlayable)
971       Завершает вызов без значения
976 Если (UAvaPlayableLevelStreaming* NewPlayable = CreateSubPlayable(PlayableGroup, SourceAssetPath))
979   Объявляет — const FAvaSoftAssetPtr AssetPtr = { UWorld::StaticClass(), TSoftObjectPtr<UObject>(SourceAssetPath)};
980   Если (NewPlayable->LoadAsset(AssetPtr, GetShouldBeVisible(), FString()))
982     Вызывает AddSubPlayable(NewPlayable)
984   Иначе
986     Вызывает PlayableGroup->UnregisterPlayable(NewPlayable)
```

<a id="sym-835763"></a>

## UAvaPlayableLevelStreaming::CreateSubPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 991 · function

```
UAvaPlayableLevelStreaming * UAvaPlayableLevelStreaming::CreateSubPlayable(UAvaPlayableGroup * InPlayableGroup,const FSoftObjectPath & InSourceAssetPath)
```

AST · строки 991–1015

```
993 Если (!InPlayableGroup)
995   Возвращает nullptr
998 Объявляет — UAvaPlayableLevelStreaming* NewPlayable = NewObject<UAvaPlayableLevelStreaming>(GEngine);
1000 Объявляет — const FPlayableCreationInfo PlayableCreationInfo = { InPlayableGroup->GetPlayableGroupManager(), { UWorld::StaticClass(), TSoftObjectPtr<UObject>(InSourceAssetPath) }, FName(), InPlayableGroup };
1008 Если (NewPlayable && !NewPlayable->InitPlayable(PlayableCreationInfo))
1011   Возвращает nullptr
1014 Возвращает NewPlayable
```

<a id="sym-835764"></a>

## UAvaPlayableLevelStreaming::AddSubPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 1017 · function

```
void UAvaPlayableLevelStreaming::AddSubPlayable(UAvaPlayableLevelStreaming * InSubPlayable)
```

AST · строки 1017–1024

```
1019 Если (InSubPlayable)
1021   Вызывает SubPlayables.AddUnique(InSubPlayable)
1022   Вызывает InSubPlayable->ParentPlayables.Add(this)
```

<a id="sym-835765"></a>

## UAvaPlayableLevelStreaming::RemoveSubPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 1026 · function

```
void UAvaPlayableLevelStreaming::RemoveSubPlayable(UAvaPlayableLevelStreaming * InSubPlayable)
```

AST · строки 1026–1033

```
1028 Если (InSubPlayable)
1030   Вызывает SubPlayables.Remove(InSubPlayable)
1031   Вызывает InSubPlayable->ParentPlayables.Remove(this)
```

<a id="sym-835766"></a>

## UAvaPlayableLevelStreaming::HasParentPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 1035 · function

```
bool UAvaPlayableLevelStreaming::HasParentPlayables() const
```

AST · строки 1035–1045

```
1037 Перебор — for (const TObjectKey<UAvaPlayableLevelStreaming>& ParentPlayableKey : ParentPlayables)
1039   Если (ParentPlayableKey.ResolveObjectPtr())
1041     Возвращает true
1044 Возвращает false
```

<a id="sym-835767"></a>

## UAvaPlayableLevelStreaming::UpdateVisibilityFromParents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.cpp, строка 1047 · function

```
void UAvaPlayableLevelStreaming::UpdateVisibilityFromParents()
```

AST · строки 1047–1064

```
1049 Объявляет — bool bShouldBeVisible = false;
1051 Перебор — for (const TObjectKey<UAvaPlayableLevelStreaming>& ParentPlayableKey : ParentPlayables)
1053   Если (const UAvaPlayableLevelStreaming* ParentPlayable = ParentPlayableKey.ResolveObjectPtr())
1055     Если (ParentPlayable->GetShouldBeVisible())
1057       Записывает в bShouldBeVisible значение true
1058       Выходит из ближайшего цикла или switch — break;
1063 Вызывает SetShouldBeVisible(bShouldBeVisible)
```

<a id="sym-835768"></a>

## UAvaPlayableLevelStreaming::LoadAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 32 · prototype

```
bool UAvaPlayableLevelStreaming::LoadAsset(const FAvaSoftAssetPtr & InSourceAsset,bool bInInitiallyVisible,const FString & InLoadOptions)
```

[Разбор связанной реализации](symbols-0836.md#sym-835734)

Комментарий исходника

```
~ Begin UAvaPlayable
```

<a id="sym-835769"></a>

## UAvaPlayableLevelStreaming::UnloadAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 33 · prototype

```
bool UAvaPlayableLevelStreaming::UnloadAsset()
```

[Разбор связанной реализации](symbols-0836.md#sym-835735)

<a id="sym-835770"></a>

## UAvaPlayableLevelStreaming::GetSourceAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 34 · function

```
const FSoftObjectPath & UAvaPlayableLevelStreaming::GetSourceAssetPath() const
```

Возвращает результат SourceLevel.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34–34

```
34 Возвращает SourceLevel.ToSoftObjectPath()
```

<a id="sym-835771"></a>

## UAvaPlayableLevelStreaming::GetPlayableStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 35 · function

```
EAvaPlayableStatus UAvaPlayableLevelStreaming::GetPlayableStatus() const
```

AST · строки 35–35

```
35 Возвращает PlayableStatus
```

<a id="sym-835772"></a>

## UAvaPlayableLevelStreaming::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 36 · prototype

```
IAvaSceneInterface * UAvaPlayableLevelStreaming::GetSceneInterface() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835739)

<a id="sym-835773"></a>

## UAvaPlayableLevelStreaming::GetShouldBeVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 37 · prototype

```
bool UAvaPlayableLevelStreaming::GetShouldBeVisible() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835740)

<a id="sym-835774"></a>

## UAvaPlayableLevelStreaming::SetShouldBeVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 38 · prototype

```
void UAvaPlayableLevelStreaming::SetShouldBeVisible(bool bInShouldBeVisible)
```

[Разбор связанной реализации](symbols-0836.md#sym-835741)

<a id="sym-835775"></a>

## UAvaPlayableLevelStreaming::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 39 · prototype

```
void UAvaPlayableLevelStreaming::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0836.md#sym-835742)

<a id="sym-835776"></a>

## UAvaPlayableLevelStreaming::IsReadyToPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 40 · prototype

```
bool UAvaPlayableLevelStreaming::IsReadyToPlay() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835738)

<a id="sym-835777"></a>

## UAvaPlayableLevelStreaming::InitPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 43 · prototype

```
bool UAvaPlayableLevelStreaming::InitPlayable(const FPlayableCreationInfo & InPlayableInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835754)

<a id="sym-835778"></a>

## UAvaPlayableLevelStreaming::OnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 44 · prototype

```
void UAvaPlayableLevelStreaming::OnPlay()
```

[Разбор связанной реализации](symbols-0836.md#sym-835755)

<a id="sym-835779"></a>

## UAvaPlayableLevelStreaming::OnEndPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 45 · prototype

```
void UAvaPlayableLevelStreaming::OnEndPlay()
```

[Разбор связанной реализации](symbols-0836.md#sym-835756)

<a id="sym-835780"></a>

## UAvaPlayableLevelStreaming::OnRemoteControlValuesApplied

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 46 · prototype

```
void UAvaPlayableLevelStreaming::OnRemoteControlValuesApplied()
```

[Разбор связанной реализации](symbols-0836.md#sym-835757)

<a id="sym-835781"></a>

## UAvaPlayableLevelStreaming::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 50 · prototype

```
void UAvaPlayableLevelStreaming::BeginDestroy()
```

[Разбор связанной реализации](symbols-0836.md#sym-835759)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-835782"></a>

## UAvaPlayableLevelStreaming::GetLevelStreaming

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 54 · function

```
ULevelStreamingDynamic * UAvaPlayableLevelStreaming::GetLevelStreaming() const
```

AST · строки 54–54

```
54 Возвращает LevelStreaming
```

<a id="sym-835783"></a>

## UAvaPlayableLevelStreaming::SetShouldBeHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 56 · function

```
void UAvaPlayableLevelStreaming::SetShouldBeHidden(bool bInShouldBeHidden)
```

Выполняет присваивание bShouldBeHidden из bInShouldBeHidden. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в bShouldBeHidden значение bInShouldBeHidden
```

<a id="sym-835784"></a>

## UAvaPlayableLevelStreaming::GetShouldBeHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 57 · function

```
bool UAvaPlayableLevelStreaming::GetShouldBeHidden() const
```

AST · строки 57–57

```
57 Возвращает bShouldBeHidden
```

<a id="sym-835785"></a>

## UAvaPlayableLevelStreaming::LoadLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 60 · prototype

```
bool UAvaPlayableLevelStreaming::LoadLevel(const TSoftObjectPtr<UWorld> & InSourceLevel,const FTransform & InTransform,bool bInInitiallyVisible)
```

[Разбор связанной реализации](symbols-0836.md#sym-835743)

<a id="sym-835786"></a>

## UAvaPlayableLevelStreaming::HandleTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 62 · prototype

```
void UAvaPlayableLevelStreaming::HandleTransitionEvent(UAvaPlayable * InPlayable,UAvaPlayableTransition * InTransition,EAvaPlayableTransitionEventFlags InTransitionFlags)
```

[Разбор связанной реализации](symbols-0836.md#sym-835744)

<a id="sym-835787"></a>

## UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 64 · prototype

```
void UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged(UWorld * InWorld,const ULevelStreaming * InLevelStreaming,ULevel * InLevelIfLoaded,ELevelStreamingState InPreviousState,ELevelStreamingState InNewState)
```

[Разбор связанной реализации](symbols-0836.md#sym-835745)

<a id="sym-835788"></a>

## UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged_Synchronized

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 70 · prototype

```
void UAvaPlayableLevelStreaming::OnLevelStreamingStateChanged_Synchronized(ELevelStreamingState InNewState)
```

[Разбор связанной реализации](symbols-0836.md#sym-835747)

<a id="sym-835789"></a>

## UAvaPlayableLevelStreaming::UpdatePlayableStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 72 · prototype

```
void UAvaPlayableLevelStreaming::UpdatePlayableStatus(ELevelStreamingState InNewState)
```

[Разбор связанной реализации](symbols-0836.md#sym-835736)

<a id="sym-835790"></a>

## UAvaPlayableLevelStreaming::NotifyPlayableStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 73 · prototype

```
void UAvaPlayableLevelStreaming::NotifyPlayableStatusChanged()
```

[Разбор связанной реализации](symbols-0836.md#sym-835749)

<a id="sym-835791"></a>

## UAvaPlayableLevelStreaming::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 75 · prototype

```
void UAvaPlayableLevelStreaming::BindDelegates()
```

[Разбор связанной реализации](symbols-0836.md#sym-835750)

<a id="sym-835792"></a>

## UAvaPlayableLevelStreaming::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 76 · prototype

```
void UAvaPlayableLevelStreaming::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0836.md#sym-835751)

<a id="sym-835793"></a>

## UAvaPlayableLevelStreaming::GetLoadedLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 77 · prototype

```
ULevel * UAvaPlayableLevelStreaming::GetLoadedLevel() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835752)

<a id="sym-835794"></a>

## UAvaPlayableLevelStreaming::ResolveScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 78 · prototype

```
void UAvaPlayableLevelStreaming::ResolveScene(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0836.md#sym-835753)

<a id="sym-835795"></a>

## UAvaPlayableLevelStreaming::LoadSubPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 80 · prototype

```
void UAvaPlayableLevelStreaming::LoadSubPlayables(const UWorld * InLevelInstance)
```

[Разбор связанной реализации](symbols-0836.md#sym-835760)

<a id="sym-835796"></a>

## UAvaPlayableLevelStreaming::UnloadSubPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 81 · prototype

```
void UAvaPlayableLevelStreaming::UnloadSubPlayables()
```

[Разбор связанной реализации](symbols-0836.md#sym-835761)

<a id="sym-835797"></a>

## UAvaPlayableLevelStreaming::GetOrLoadSubPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 83 · prototype

```
void UAvaPlayableLevelStreaming::GetOrLoadSubPlayable(const ULevelStreaming * InLevelStreaming)
```

[Разбор связанной реализации](symbols-0836.md#sym-835762)

<a id="sym-835798"></a>

## UAvaPlayableLevelStreaming::CreateSubPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 89 · prototype

```
UAvaPlayableLevelStreaming * UAvaPlayableLevelStreaming::CreateSubPlayable(UAvaPlayableGroup * InPlayableGroup,const FSoftObjectPath & InSourceAssetPath)
```

[Разбор связанной реализации](symbols-0836.md#sym-835763)

Комментарий исходника

```
Creates a level streaming playable from the given level streaming information.
A new level streaming object is created, wrapped in the returned playable.
```

<a id="sym-835799"></a>

## UAvaPlayableLevelStreaming::AddSubPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 91 · prototype

```
void UAvaPlayableLevelStreaming::AddSubPlayable(UAvaPlayableLevelStreaming * InSubPlayable)
```

[Разбор связанной реализации](symbols-0836.md#sym-835764)

<a id="sym-835800"></a>

## UAvaPlayableLevelStreaming::RemoveSubPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 92 · prototype

```
void UAvaPlayableLevelStreaming::RemoveSubPlayable(UAvaPlayableLevelStreaming * InSubPlayable)
```

[Разбор связанной реализации](symbols-0836.md#sym-835765)

<a id="sym-835801"></a>

## UAvaPlayableLevelStreaming::HasParentPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 95 · prototype

```
bool UAvaPlayableLevelStreaming::HasParentPlayables() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835766)

Комментарий исходника

```
For shared playables (loaded through streaming dependencies), returns true if the playable is still part of other dependencies.
```

<a id="sym-835802"></a>

## UAvaPlayableLevelStreaming::UpdateVisibilityFromParents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableLevelStreaming.h, строка 97 · prototype

```
void UAvaPlayableLevelStreaming::UpdateVisibilityFromParents()
```

[Разбор связанной реализации](symbols-0836.md#sym-835767)

<a id="sym-835803"></a>

## UAvaPlayableRemoteProxy::LoadAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 15 · function

```
bool UAvaPlayableRemoteProxy::LoadAsset(const FAvaSoftAssetPtr & InSourceAsset,bool bInInitiallyVisible,const FString & InLoadOptions)
```

AST · строки 15–67

```
17 Если (!PlayableGroup)
19   Возвращает false
22 Записывает в SourceAssetPath значение InSourceAsset.ToSoftObjectPath()
23 Объявляет — IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
24 Объявляет — const TArray<FString> OnlineServers = PlaybackClient.GetOnlineServersForChannel(PlayingChannelFName);
26 Объявляет — bool bShouldRequestLoad = false;
29 Перебор — for (const FString& Server : OnlineServers)
31   Объявляет — const TOptional<EAvaPlaybackStatus> RemoteStatusOpt = PlaybackClient.GetRemotePlaybackStatus(InstanceId, SourceAssetPath, PlayingChannelName, Server);
34   Если (!RemoteStatusOpt.IsSet())
36     Вызывает PlaybackClient.RequestPlaybackAssetStatus(SourceAssetPath, Server, /*bInForceRefresh*/ false)
39   Объявляет — const EAvaPlaybackStatus RemoteStatus = RemoteStatusOpt.IsSet() ? RemoteStatusOpt.GetValue() : EAvaPlaybackStatus::Unknown;
41   Объявляет — const bool bCanLoad = RemoteStatus == EAvaPlaybackStatus::Available || RemoteStatus == EAvaPlaybackStatus::Unknown;
44   Объявляет — const bool bIsLoaded = RemoteStatus == EAvaPlaybackStatus::Loading || RemoteStatus == EAvaPlaybackStatus::Loaded || RemoteStatus == EAvaPlaybackStatus::Starting || RemoteStatus == EAvaPlaybackStatus::Started;
49   Если (bCanLoad && !bIsLoaded)
51     Записывает в bShouldRequestLoad значение true
56 Если (bShouldRequestLoad)
60   Вызывает PlaybackClient.RequestPlayback(InstanceId, SourceAssetPath, PlayingChannelName, EAvaPlaybackAction::Load, InLoadOptions)
61   Вызывает PlaybackClient.RequestPlayback(InstanceId, SourceAssetPath, PlayingChannelName, EAvaPlaybackAction::SetUserData, UserData)
65 Записывает в bShouldBeLoaded значение true
66 Возвращает true
```

<a id="sym-835804"></a>

## UAvaPlayableRemoteProxy::UnloadAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 69 · function

```
bool UAvaPlayableRemoteProxy::UnloadAsset()
```

AST · строки 69–78

```
71 Объявляет — IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
72 Если (PlaybackClient.HasAnyServerOnlineForChannel(PlayingChannelFName))
74   Вызывает PlaybackClient.RequestPlayback(InstanceId, SourceAssetPath, PlayingChannelName, EAvaPlaybackAction::Unload)
76 Записывает в bShouldBeLoaded значение false
77 Возвращает true
```

<a id="sym-835805"></a>

## UE::AvaMedIaRemoteProxyPlayable::Private::GetPlayableStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 82 · function

```
EAvaPlayableStatus UE::AvaMedIaRemoteProxyPlayable::Private::GetPlayableStatus(EAvaPlaybackStatus InPlaybackStatus)
```

AST · строки 82–108

```
84 Выбор ветви — switch (InPlaybackStatus)
86   Ветка EAvaPlaybackStatus::Unknown
87     Возвращает EAvaPlayableStatus::Unknown
88   Ветка EAvaPlaybackStatus::Missing
89   Ветка EAvaPlaybackStatus::Syncing
90   Ветка EAvaPlaybackStatus::Available
91     Возвращает EAvaPlayableStatus::Unloaded
92   Ветка EAvaPlaybackStatus::Loading
93     Возвращает EAvaPlayableStatus::Loading
94   Ветка EAvaPlaybackStatus::Loaded
95     Возвращает EAvaPlayableStatus::Loaded
96   Ветка EAvaPlaybackStatus::Starting
97     Возвращает EAvaPlayableStatus::Loaded
98   Ветка EAvaPlaybackStatus::Started
99     Возвращает EAvaPlayableStatus::Visible
100   Ветка EAvaPlaybackStatus::Stopping
101     Возвращает EAvaPlayableStatus::Loaded
102   Ветка EAvaPlaybackStatus::Unloading
103     Возвращает EAvaPlayableStatus::Unloaded
104   Ветка EAvaPlaybackStatus::Error
105   Ветка default
106     Возвращает EAvaPlayableStatus::Error
```

<a id="sym-835806"></a>

## UE::AvaMedIaRemoteProxyPlayable::Private::PlayableStatusPriorityForLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 112 · function

```
int32 UE::AvaMedIaRemoteProxyPlayable::Private::PlayableStatusPriorityForLoaded(EAvaPlayableStatus InStatus)
```

AST · строки 112–125

```
114 Выбор ветви — switch (InStatus)
116   Ветка EAvaPlayableStatus::Unknown
116     Возвращает 0
117   Ветка EAvaPlayableStatus::Error
117     Возвращает 5
118   Ветка EAvaPlayableStatus::Unloaded
118     Возвращает 4
119   Ветка EAvaPlayableStatus::Loading
119     Возвращает 3
120   Ветка EAvaPlayableStatus::Loaded
120     Возвращает 2
121   Ветка EAvaPlayableStatus::Visible
121     Возвращает 1
122   Ветка default
123     Возвращает -1
```

<a id="sym-835807"></a>

## UE::AvaMedIaRemoteProxyPlayable::Private::PlayableStatusPriorityForUnloaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 129 · function

```
int32 UE::AvaMedIaRemoteProxyPlayable::Private::PlayableStatusPriorityForUnloaded(EAvaPlayableStatus InStatus)
```

AST · строки 129–142

```
131 Выбор ветви — switch (InStatus)
133   Ветка EAvaPlayableStatus::Unknown
133     Возвращает 0
134   Ветка EAvaPlayableStatus::Error
134     Возвращает 5
135   Ветка EAvaPlayableStatus::Unloaded
135     Возвращает 1
136   Ветка EAvaPlayableStatus::Loading
136     Возвращает 2
137   Ветка EAvaPlayableStatus::Loaded
137     Возвращает 3
138   Ветка EAvaPlayableStatus::Visible
138     Возвращает 4
139   Ветка default
140     Возвращает -1
```

<a id="sym-835808"></a>

## UE::AvaMedIaRemoteProxyPlayable::Private::PlayableStatusPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 144 · function

```
int32 UE::AvaMedIaRemoteProxyPlayable::Private::PlayableStatusPriority(EAvaPlayableStatus InStatus,bool bInShouldBeLoaded)
```

AST · строки 144–147

```
146 Возвращает bInShouldBeLoaded ? PlayableStatusPriorityForLoaded(InStatus) : PlayableStatusPriorityForUnloaded(InStatus)
```

<a id="sym-835809"></a>

## UE::AvaMedIaRemoteProxyPlayable::Private::ReconcilePlayableStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 150 · function

```
EAvaPlayableStatus UE::AvaMedIaRemoteProxyPlayable::Private::ReconcilePlayableStatus(EAvaPlayableStatus InStatus,EAvaPlayableStatus InOtherStatus,bool bInShouldBeLoaded)
```

AST · строки 150–157

```
152 Если (PlayableStatusPriority(InStatus, bInShouldBeLoaded) > PlayableStatusPriority(InOtherStatus, bInShouldBeLoaded))
154   Возвращает InStatus
156 Возвращает InOtherStatus
```

<a id="sym-835810"></a>

## UAvaPlayableRemoteProxy::GetPlayableStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 160 · function

```
EAvaPlayableStatus UAvaPlayableRemoteProxy::GetPlayableStatus() const
```

AST · строки 160–183

```
162 Объявляет — using namespace UE::AvaMedIaRemoteProxyPlayable;
163 Объявляет — IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
164 Объявляет — const TArray<FString> OnlineServers = PlaybackClient.GetOnlineServersForChannel(PlayingChannelFName);
166 Объявляет — EAvaPlayableStatus PlayableStatus = EAvaPlayableStatus::Unknown;
168 Перебор — for (const FString& Server : OnlineServers)
170   Объявляет — TOptional<EAvaPlaybackStatus> PlaybackStatus = PlaybackClient.GetRemotePlaybackStatus(InstanceId, SourceAssetPath, PlayingChannelName, Server);
172   Если (PlaybackStatus.IsSet())
174     Записывает в PlayableStatus значение Private::ReconcilePlayableStatus(PlayableStatus, Private::GetPlayableStatus(PlaybackStatus.GetValue()), bShouldBeLoaded)
176   Иначе
178     Вызывает PlaybackClient.RequestPlayback(InstanceId, SourceAssetPath, PlayingChannelName, EAvaPlaybackAction::Status)
182 Возвращает PlayableStatus
```

<a id="sym-835811"></a>

## UAvaPlayableRemoteProxy::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 185 · function

```
IAvaSceneInterface * UAvaPlayableRemoteProxy::GetSceneInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 185–188

```
187 Возвращает nullptr
```

<a id="sym-835812"></a>

## UAvaPlayableRemoteProxy::ExecuteAnimationCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 190 · function

```
EAvaPlayableCommandResult UAvaPlayableRemoteProxy::ExecuteAnimationCommand(EAvaPlaybackAnimAction InAnimAction,const FAvaPlaybackAnimPlaySettings & InAnimPlaySettings)
```

AST · строки 190–222

```
192 Объявляет — IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
196 Если (PlaybackClient.HasAnyServerOnlineForChannel(PlayingChannelFName))
198   Выбор ветви — switch (InAnimAction)
200     Ветка EAvaPlaybackAnimAction::None
201       Выходит из ближайшего цикла или switch — break;
202     Ветка EAvaPlaybackAnimAction::Play
203     Ветка EAvaPlaybackAnimAction::PreviewFrame
204       Вызывает PlaybackClient.RequestAnimPlayback(InstanceId, SourceAssetPath, PlayingChannelName, InAnimPlaySettings)
205       Выходит из ближайшего цикла или switch — break;
207     Ветка EAvaPlaybackAnimAction::Continue
208     Ветка EAvaPlaybackAnimAction::Stop
209     Ветка EAvaPlaybackAnimAction::CameraCut
210       Вызывает PlaybackClient.RequestAnimAction(InstanceId, SourceAssetPath, PlayingChannelName, InAnimPlaySettings.AnimationName.ToString(), InAnimAction)
211       Выходит из ближайшего цикла или switch — break;
213     Ветка default
214     Объявляет — using namespace UE::AvaPlayback::Utils;
215     Вызывает UE_LOGF(LogAvaPlayable, Warning, "%ls Animation command action \"%ls\" for asset \"%ls\" on channel \"%ls\" is not implemented.", *GetBriefFrameInfo(), *StaticEnumToString(InAnimAction), *SourceAssetPath.ToString(), *PlayingChannelName)
218     Выходит из ближайшего цикла или switch — break;
221 Возвращает EAvaPlayableCommandResult::Executed
```

<a id="sym-835813"></a>

## UAvaPlayableRemoteProxy::UpdateRemoteControlCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 224 · function

```
EAvaPlayableCommandResult UAvaPlayableRemoteProxy::UpdateRemoteControlCommand(const TSharedRef<FAvaPlayableRemoteControlValues> & InRemoteControlValues,EAvaPlayableRCUpdateFlags InFlags)
```

AST · строки 224–232

```
226 Объявляет — IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
227 Если (PlaybackClient.HasAnyServerOnlineForChannel(PlayingChannelFName))
229   Вызывает PlaybackClient.RequestRemoteControlUpdate(InstanceId, SourceAssetPath, PlayingChannelName, *InRemoteControlValues, InFlags)
231 Возвращает EAvaPlayableCommandResult::Executed
```

<a id="sym-835814"></a>

## UAvaPlayableRemoteProxy::SetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 234 · function

```
void UAvaPlayableRemoteProxy::SetUserData(const FString & InUserData)
```

AST · строки 234–262

```
236 Если (UserData != InUserData)
239   Если (!GetSourceAssetPath().IsNull())
241     Объявляет — IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
242     Если (!GetSourceAssetPath().IsNull() && PlaybackClient.HasAnyServerOnlineForChannel(PlayingChannelFName))
244       Вызывает PlaybackClient.RequestPlayback(InstanceId, GetSourceAssetPath(), PlayingChannelName, EAvaPlaybackAction::SetUserData, InUserData)
247   Иначе
251     Если (bShouldBeLoaded)
253       Объявляет — using namespace UE::AvaPlayback::Utils;
254       Вызывает UE_LOGF(LogAvaPlayable, Warning, "%ls Failed to set user data. Source Asset Path is not specified (it should be) for instance (id:%ls) on channel \"%ls\".", *GetBriefFrameInfo(), *InstanceId.ToString(), *PlayingChannelName)
261 Вызывает Super::SetUserData(InUserData)
```

<a id="sym-835815"></a>

## UAvaPlayableRemoteProxy::InitPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 264 · function

```
bool UAvaPlayableRemoteProxy::InitPlayable(const FPlayableCreationInfo & InPlayableInfo)
```

AST · строки 264–289

```
267 Записывает в PlayingChannelFName значение InPlayableInfo.ChannelName
268 Записывает в PlayingChannelName значение InPlayableInfo.ChannelName.ToString()
270 Объявляет — constexpr bool bIsRemoteProxy = true;
273 Выбор ветви — switch (InPlayableInfo.SourceAsset.GetAssetType())
275   Ветка EMotionDesignAssetType::World
276     Записывает в PlayableGroup значение InPlayableInfo.PlayableGroupManager->GetOrCreateSharedPlayableGroup(InPlayableInfo.ChannelName, bIsRemoteProxy)
277     Выходит из ближайшего цикла или switch — break;
278   Ветка default
279     Вызывает UE_LOGF(LogAvaPlayable, Error, "Asset \"%ls\" is an unsupported type.", *InPlayableInfo.SourceAsset.ToSoftObjectPath().ToString())
280     Выходит из ближайшего цикла или switch — break;
283 Объявляет — const bool bInitSucceeded = Super::InitPlayable(InPlayableInfo);
284 Если (bInitSucceeded)
286   Вызывает RegisterClientEventHandlers()
288 Возвращает bInitSucceeded
```

<a id="sym-835816"></a>

## UAvaPlayableRemoteProxy::OnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 291 · function

```
void UAvaPlayableRemoteProxy::OnPlay()
```

AST · строки 291–316

```
293 Объявляет — IAvaMediaModule& AvaMediaModule = IAvaMediaModule::Get();
294 Если (!AvaMediaModule.IsPlaybackClientStarted())
296   Завершает вызов без значения
299 Объявляет — IAvaPlaybackClient& Client = AvaMediaModule.GetPlaybackClient();
301 Если (Client.HasAnyServerOnlineForChannel(PlayingChannelFName))
303   Объявляет — const FString ChannelName = PlayingChannelName;
304   Объявляет — const TOptional<EAvaPlaybackStatus> RemoteStatusOpt = Client.GetRemotePlaybackStatus(InstanceId, SourceAssetPath, ChannelName);
305   Объявляет — const EAvaPlaybackStatus RemoteStatus = RemoteStatusOpt.IsSet() ? RemoteStatusOpt.GetValue() : EAvaPlaybackStatus::Unknown;
307   Если (RemoteStatus == EAvaPlaybackStatus::Available || RemoteStatus == EAvaPlaybackStatus::Loading || RemoteStatus == EAvaPlaybackStatus::Loaded || RemoteStatus == EAvaPlaybackStatus::Unknown || RemoteStatus == EAvaPlaybackStatus::Stopping || RemoteStatus == EAvaPlaybackStatus::Unloading)
313     Вызывает Client.RequestPlayback(InstanceId, SourceAssetPath, ChannelName, EAvaPlaybackAction::Start)
```

<a id="sym-835817"></a>

## UAvaPlayableRemoteProxy::OnEndPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 318 · function

```
void UAvaPlayableRemoteProxy::OnEndPlay()
```

AST · строки 318–325

```
320 Объявляет — IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
321 Если (PlaybackClient.HasAnyServerOnlineForChannel(PlayingChannelFName))
323   Вызывает PlaybackClient.RequestPlayback(InstanceId, SourceAssetPath, PlayingChannelName, EAvaPlaybackAction::Stop)
```

<a id="sym-835818"></a>

## UAvaPlayableRemoteProxy::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 327 · function

```
void UAvaPlayableRemoteProxy::BeginDestroy()
```

AST · строки 327–331

```
329 Вызывает UnregisterClientEventHandlers()
330 Вызывает Super::BeginDestroy()
```

<a id="sym-835819"></a>

## UAvaPlayableRemoteProxy::RegisterClientEventHandlers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 333 · function

```
void UAvaPlayableRemoteProxy::RegisterClientEventHandlers()
```

AST · строки 333–340

```
335 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
336 Вызывает GetOnPlaybackSequenceEvent().RemoveAll(this)
337 Вызывает GetOnPlaybackSequenceEvent().AddUObject(this, &UAvaPlayableRemoteProxy::HandlePlaybackSequenceEvent)
338 Вызывает GetOnPlaybackStatusChanged().RemoveAll(this)
339 Вызывает GetOnPlaybackStatusChanged().AddUObject(this, &UAvaPlayableRemoteProxy::HandlePlaybackStatusChanged)
```

<a id="sym-835820"></a>

## UAvaPlayableRemoteProxy::UnregisterClientEventHandlers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 342 · function

```
void UAvaPlayableRemoteProxy::UnregisterClientEventHandlers() const
```

AST · строки 342–347

```
344 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
345 Вызывает GetOnPlaybackSequenceEvent().RemoveAll(this)
346 Вызывает GetOnPlaybackStatusChanged().RemoveAll(this)
```

<a id="sym-835821"></a>

## UAvaPlayableRemoteProxy::HandlePlaybackSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 349 · function

```
void UAvaPlayableRemoteProxy::HandlePlaybackSequenceEvent(IAvaPlaybackClient & InPlaybackClient,const UE::AvaPlaybackClient::Delegates::FPlaybackSequenceEventArgs & InEventArgs)
```

AST · строки 349–357

```
352 Если (InEventArgs.InstanceId == InstanceId && InEventArgs.ChannelName == PlayingChannelName)
354   Объявляет — const FName SequenceName(InEventArgs.SequenceName);
355   Вызывает OnSequenceEventDelegate.Broadcast(this, SequenceName, InEventArgs.EventType)
```

<a id="sym-835822"></a>

## UAvaPlayableRemoteProxy::HandlePlaybackStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.cpp, строка 359 · function

```
void UAvaPlayableRemoteProxy::HandlePlaybackStatusChanged(IAvaPlaybackClient & InPlaybackClient,const UE::AvaPlaybackClient::Delegates::FPlaybackStatusChangedArgs & InEventArgs)
```

AST · строки 359–366

```
362 Если (InEventArgs.InstanceId == InstanceId && InEventArgs.ChannelName == PlayingChannelName)
364   Вызывает OnPlayableStatusChanged().Broadcast(this)
```

<a id="sym-835823"></a>

## UAvaPlayableRemoteProxy::GetPlayingChannelFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 22 · function

```
FName UAvaPlayableRemoteProxy::GetPlayingChannelFName() const
```

AST · строки 22–22

```
22 Возвращает PlayingChannelFName
```

<a id="sym-835824"></a>

## UAvaPlayableRemoteProxy::LoadAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 25 · prototype

```
bool UAvaPlayableRemoteProxy::LoadAsset(const FAvaSoftAssetPtr & InSourceAsset,bool bInInitiallyVisible,const FString & InLoadOptions)
```

[Разбор связанной реализации](symbols-0836.md#sym-835803)

Комментарий исходника

```
~ Begin UAvaPlayable
```

<a id="sym-835825"></a>

## UAvaPlayableRemoteProxy::UnloadAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 26 · prototype

```
bool UAvaPlayableRemoteProxy::UnloadAsset()
```

[Разбор связанной реализации](symbols-0836.md#sym-835804)

<a id="sym-835826"></a>

## UAvaPlayableRemoteProxy::GetSourceAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 27 · function

```
const FSoftObjectPath & UAvaPlayableRemoteProxy::GetSourceAssetPath() const
```

Границы Ctags · строки 27–27

```
27 Возвращает SourceAssetPath
```

<a id="sym-835827"></a>

## UAvaPlayableRemoteProxy::GetPlayableStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 28 · prototype

```
EAvaPlayableStatus UAvaPlayableRemoteProxy::GetPlayableStatus() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835810)

<a id="sym-835828"></a>

## UAvaPlayableRemoteProxy::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 29 · prototype

```
IAvaSceneInterface * UAvaPlayableRemoteProxy::GetSceneInterface() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835811)

<a id="sym-835829"></a>

## UAvaPlayableRemoteProxy::ExecuteAnimationCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 30 · prototype

```
EAvaPlayableCommandResult UAvaPlayableRemoteProxy::ExecuteAnimationCommand(EAvaPlaybackAnimAction InAnimAction,const FAvaPlaybackAnimPlaySettings & InAnimPlaySettings)
```

[Разбор связанной реализации](symbols-0836.md#sym-835812)

<a id="sym-835830"></a>

## UAvaPlayableRemoteProxy::UpdateRemoteControlCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 31 · prototype

```
EAvaPlayableCommandResult UAvaPlayableRemoteProxy::UpdateRemoteControlCommand(const TSharedRef<FAvaPlayableRemoteControlValues> & InRemoteControlValues,EAvaPlayableRCUpdateFlags InFlags)
```

[Разбор связанной реализации](symbols-0836.md#sym-835813)

<a id="sym-835831"></a>

## UAvaPlayableRemoteProxy::IsRemoteProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 32 · function

```
bool UAvaPlayableRemoteProxy::IsRemoteProxy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-835832"></a>

## UAvaPlayableRemoteProxy::SetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 33 · prototype

```
void UAvaPlayableRemoteProxy::SetUserData(const FString & InUserData)
```

[Разбор связанной реализации](symbols-0836.md#sym-835814)

<a id="sym-835833"></a>

## UAvaPlayableRemoteProxy::InitPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 36 · prototype

```
bool UAvaPlayableRemoteProxy::InitPlayable(const FPlayableCreationInfo & InPlayableInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835815)

<a id="sym-835834"></a>

## UAvaPlayableRemoteProxy::OnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 37 · prototype

```
void UAvaPlayableRemoteProxy::OnPlay()
```

[Разбор связанной реализации](symbols-0836.md#sym-835816)

<a id="sym-835835"></a>

## UAvaPlayableRemoteProxy::OnEndPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 38 · prototype

```
void UAvaPlayableRemoteProxy::OnEndPlay()
```

[Разбор связанной реализации](symbols-0836.md#sym-835817)

<a id="sym-835836"></a>

## UAvaPlayableRemoteProxy::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 42 · prototype

```
void UAvaPlayableRemoteProxy::BeginDestroy()
```

[Разбор связанной реализации](symbols-0836.md#sym-835818)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-835837"></a>

## UAvaPlayableRemoteProxy::RegisterClientEventHandlers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 45 · prototype

```
void UAvaPlayableRemoteProxy::RegisterClientEventHandlers()
```

[Разбор связанной реализации](symbols-0836.md#sym-835819)

<a id="sym-835838"></a>

## UAvaPlayableRemoteProxy::UnregisterClientEventHandlers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 46 · prototype

```
void UAvaPlayableRemoteProxy::UnregisterClientEventHandlers() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835820)

<a id="sym-835839"></a>

## UAvaPlayableRemoteProxy::HandlePlaybackSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 48 · prototype

```
void UAvaPlayableRemoteProxy::HandlePlaybackSequenceEvent(IAvaPlaybackClient & InPlaybackClient,const UE::AvaPlaybackClient::Delegates::FPlaybackSequenceEventArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-0836.md#sym-835821)

<a id="sym-835840"></a>

## UAvaPlayableRemoteProxy::HandlePlaybackStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Playables/AvaPlayableRemoteProxy.h, строка 51 · prototype

```
void UAvaPlayableRemoteProxy::HandlePlaybackStatusChanged(IAvaPlaybackClient & InPlaybackClient,const UE::AvaPlaybackClient::Delegates::FPlaybackStatusChangedArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-0836.md#sym-835822)

<a id="sym-835841"></a>

## UE::AvaPlayableTransition::Private::GetTransitionSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 22 · function

```
UAvaTransitionSubsystem * UE::AvaPlayableTransition::Private::GetTransitionSubsystem(const UAvaPlayable & InPlayable)
```

AST · строки 22–32

```
24 Если (const UAvaPlayableGroup* PlayableGroup = InPlayable.GetPlayableGroup())
26   Если (const UWorld* World = PlayableGroup->GetPlayWorld())
28     Возвращает World->GetSubsystem<UAvaTransitionSubsystem>()
31 Возвращает nullptr
```

<a id="sym-835842"></a>

## UE::AvaPlayableTransition::Private::GetTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 34 · function

```
IAvaTransitionBehavior * UE::AvaPlayableTransition::Private::GetTransitionBehavior(const UAvaPlayable & InPlayable,const UAvaTransitionSubsystem & InTransitionSubsystem)
```

AST · строки 34–44

```
36 Если (const IAvaSceneInterface* SceneInterface = InPlayable.GetSceneInterface())
38   Если (ULevel* const Level = SceneInterface->GetSceneLevel())
40     Возвращает InTransitionSubsystem.GetTransitionBehavior(Level)
43 Возвращает nullptr
```

<a id="sym-835843"></a>

## UE::AvaPlayableTransition::Private::GetTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 46 · function

```
IAvaTransitionBehavior * UE::AvaPlayableTransition::Private::GetTransitionBehavior(const UAvaPlayable & InPlayable)
```

AST · строки 46–53

```
48 Если (const UAvaTransitionSubsystem* TransitionSubsystem = GetTransitionSubsystem(InPlayable))
50   Возвращает GetTransitionBehavior(InPlayable, *TransitionSubsystem)
52 Возвращает nullptr
```

<a id="sym-835844"></a>

## UE::AvaPlayableTransition::Private::MakeNullTransitionBehaviorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 55 · function

```
bool UE::AvaPlayableTransition::Private::MakeNullTransitionBehaviorInstance(UAvaPlayableTransition * InPlayableTransition,const FAvaTagHandle & InTransitionLayer,FAvaTransitionBehaviorInstance & OutBehaviorInstance)
```

AST · строки 55–62

```
57 Объявляет — IAvaTransitionBehavior* const TransitionBehavior = nullptr;
58 Записывает в OutBehaviorInstance значение FAvaTransitionBehaviorInstance()
59 Вызывает OutBehaviorInstance.SetBehavior(TransitionBehavior)
60 Вызывает OutBehaviorInstance.CreateScene<FAvaPlayableTransitionScene>(InPlayableTransition, InTransitionLayer, InPlayableTransition)
61 Возвращает true
```

<a id="sym-835845"></a>

## UE::AvaPlayableTransition::Private::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 64 · function

```
FAvaTagHandle UE::AvaPlayableTransition::Private::GetTransitionLayer(const IAvaTransitionBehavior * InBehavior)
```

AST · строки 64–71

```
66 Если (InBehavior)
68   Возвращает InBehavior->GetTransitionLayer()
70 Возвращает FAvaTagHandle()
```

<a id="sym-835846"></a>

## UE::AvaPlayableTransition::Private::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 73 · function

```
FAvaTagHandle UE::AvaPlayableTransition::Private::GetTransitionLayer(const FAvaTransitionBehaviorInstance & InBehaviorInstance)
```

AST · строки 73–77

```
76 Возвращает GetTransitionLayer(InBehaviorInstance.GetBehavior())
```

<a id="sym-835847"></a>

## UE::AvaPlayableTransition::Private::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 79 · function

```
FAvaTagHandle UE::AvaPlayableTransition::Private::GetTransitionLayer(const UAvaPlayable & InPlayable)
```

AST · строки 79–82

```
81 Возвращает GetTransitionLayer(GetTransitionBehavior(InPlayable))
```

<a id="sym-835848"></a>

## UE::AvaPlayableTransition::Private::FBuilderHelper::FBuilderHelper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 87 · function

```
UE::AvaPlayableTransition::Private::FBuilderHelper::FBuilderHelper(FString && InContextName,UAvaPlayableTransition * InPlayableTransition)
```

AST · строки 87–92

```
88 Инициализирует — : ContextName(MoveTemp(InContextName)) , PlayableTransition(InPlayableTransition)
91 Вызывает ExecutorBuilder.SetContextName(ContextName)
```

<a id="sym-835849"></a>

## UE::AvaPlayableTransition::Private::FBuilderHelper::GetContextName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 94 · function

```
const FString & UE::AvaPlayableTransition::Private::FBuilderHelper::GetContextName() const
```

Границы Ctags · строки 94–94

```
94 Возвращает ContextName
```

<a id="sym-835850"></a>

## UE::AvaPlayableTransition::Private::FBuilderHelper::HasBehaviorInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 96 · function

```
bool UE::AvaPlayableTransition::Private::FBuilderHelper::HasBehaviorInstances() const
```

AST · строки 96–99

```
98 Возвращает NumEnterInstance > 0 || NumExitInstance > 0
```

<a id="sym-835851"></a>

## UE::AvaPlayableTransition::Private::FBuilderHelper::AddTransitionBehaviorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 101 · function

```
bool UE::AvaPlayableTransition::Private::FBuilderHelper::AddTransitionBehaviorInstance(UAvaPlayable * InPlayable,EAvaPlayableTransitionEntryRole InPlayableRole)
```

AST · строки 101–157

```
103 Если (!InPlayable)
105   Вызывает UE_LOGF(LogAvaPlayable, Error, "Playable Transition \"%ls\" setup error: Invalid playable.", *ContextName)
106   Возвращает false
109 Объявляет — UAvaTransitionSubsystem* TransitionSubsystem = GetTransitionSubsystem(*InPlayable);
111 Если (!TransitionSubsystem)
113   Вызывает UE_LOGF(LogAvaPlayable, Error, "Playable Transition \"%ls\" setup error: Can't retrieve transition subsystem for playable {%ls}.", *ContextName, *GetPrettyPlayableInfo(InPlayable))
116   Возвращает false
119 Если (LastTransitionSubsystem != nullptr && LastTransitionSubsystem != TransitionSubsystem)
122   Вызывает UE_LOGF(LogAvaPlayable, Error, "Playable Transition \"%ls\" setup error: Playable {%ls} is in a different subsystem.", *ContextName, *GetPrettyPlayableInfo(InPlayable))
125   Возвращает false
128 Записывает в LastTransitionSubsystem значение TransitionSubsystem
130 Объявляет — FAvaTransitionBehaviorInstance BehaviorInstance;
131 Если (MakeTransitionBehaviorInstance(InPlayable, TransitionSubsystem, BehaviorInstance))
133   Если (InPlayableRole == EAvaPlayableTransitionEntryRole::Enter)
135     Вызывает ExecutorBuilder.AddEnterInstance(BehaviorInstance)
136     Операция — ++NumEnterInstance
138   Иначе
141     Вызывает ExecutorBuilder.AddExitInstance(BehaviorInstance)
142     Операция — ++NumExitInstance
145     Если (InPlayableRole == EAvaPlayableTransitionEntryRole::Exit)
147       Объявляет — FAvaTransitionBehaviorInstance NullEnterInstance;
148       Если (MakeNullTransitionBehaviorInstance(PlayableTransition, GetTransitionLayer(BehaviorInstance), NullEnterInstance))
150         Вызывает ExecutorBuilder.AddEnterInstance(NullEnterInstance)
154   Возвращает true
156 Возвращает false
```

<a id="sym-835852"></a>

## UE::AvaPlayableTransition::Private::FBuilderHelper::MakeTransitionBehaviorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 159 · function

```
bool UE::AvaPlayableTransition::Private::FBuilderHelper::MakeTransitionBehaviorInstance(UAvaPlayable * InPlayable,const UAvaTransitionSubsystem * InTransitionSubsystem,FAvaTransitionBehaviorInstance & OutBehaviorInstance) const
```

AST · строки 159–172

```
161 Если (IAvaTransitionBehavior* TransitionBehavior = GetTransitionBehavior(*InPlayable, *InTransitionSubsystem))
163   Если (TransitionBehavior->IsEnabled() && TransitionBehavior->GetTransitionTree())
165     Записывает в OutBehaviorInstance значение FAvaTransitionBehaviorInstance()
166     Вызывает OutBehaviorInstance.SetBehavior(TransitionBehavior)
167     Вызывает OutBehaviorInstance.CreateScene<FAvaPlayableTransitionScene>(InPlayable, InPlayable, PlayableTransition)
168     Возвращает true
171 Возвращает false
```

<a id="sym-835853"></a>

## UE::AvaPlayableTransition::Private::FSequenceHelper::FSequenceHelper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 190 · function

```
UE::AvaPlayableTransition::Private::FSequenceHelper::FSequenceHelper(const UAvaPlayable * InPlayable)
```

AST · строки 190–200

```
192 Если (InPlayable)
194   Если (IAvaSceneInterface* SceneInterface = InPlayable->GetSceneInterface())
196     Записывает в SequenceProvider значение SceneInterface->GetSequenceProvider()
197     Записывает в SequencePlayback значение SceneInterface->GetPlaybackObject()
```

<a id="sym-835854"></a>

## UE::AvaPlayableTransition::Private::FSequenceHelper::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 202 · function

```
bool UE::AvaPlayableTransition::Private::FSequenceHelper::IsValid() const
```

AST · строки 202–205

```
204 Возвращает SequenceProvider && SequencePlayback
```

<a id="sym-835855"></a>

## UE::AvaPlayableTransition::Private::InitializeSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 209 · function

```
void UE::AvaPlayableTransition::Private::InitializeSequences(const UAvaPlayable * InPlayable)
```

AST · строки 209–223

```
211 Объявляет — const FSequenceHelper Helper(InPlayable);
212 Если (Helper.IsValid())
214   Объявляет — FAvaSequencePlayParams PlaySettings;
215   Записывает в PlaySettings.Start значение PlaySettings.End = FAvaSequenceTime(0.0)
216   Записывает в PlaySettings.PlayMode значение EAvaSequencePlayMode::Forward
218   Перебор — for (const TObjectPtr<UAvaSequence>& Sequence : Helper.SequenceProvider->GetSequences())
220     Вызывает Helper.SequencePlayback->PlaySequence(Sequence.Get(), PlaySettings)
```

<a id="sym-835856"></a>

## UE::AvaPlayableTransition::Private::HasActiveSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 226 · function

```
bool UE::AvaPlayableTransition::Private::HasActiveSequences(const UAvaPlayable * InPlayable)
```

AST · строки 226–244

```
228 Объявляет — const FSequenceHelper Helper(InPlayable);
229 Если (Helper.IsValid())
231   Перебор — for (const TObjectPtr<UAvaSequence>& Sequence : Helper.SequenceProvider->GetSequences())
233     Если (const UAvaSequencePlayer* SequencePlayer = Helper.SequencePlayback->GetSequencePlayer(Sequence.Get()))
236       Если (SequencePlayer->GetPlaybackStatus() != EMovieScenePlayerStatus::Paused)
238         Возвращает true
243 Возвращает false
```

<a id="sym-835857"></a>

## UE::AvaPlayableTransition::Private::HasActiveSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 246 · function

```
bool UE::AvaPlayableTransition::Private::HasActiveSequences(const TArray<TWeakObjectPtr<UAvaPlayable>> & InPlayablesWeak)
```

AST · строки 246–256

```
248 Перебор — for (const TWeakObjectPtr<UAvaPlayable> PlayableWeak : InPlayablesWeak)
250   Если (HasActiveSequences(PlayableWeak.Get()))
252     Возвращает true
255 Возвращает false
```

<a id="sym-835858"></a>

## UE::AvaPlayableTransition::Private::ShouldKickOutPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 261 · function

```
bool UE::AvaPlayableTransition::Private::ShouldKickOutPlayable(bool bInIsPreviewFrameLogic,const UAvaPlayable * InPlayable,const TArray<FAvaTagHandle> & InTransitionLayersToKickOut)
```

AST · строки 261–280

```
263 Если (bInIsPreviewFrameLogic && InPlayable)
265   Объявляет — const FAvaTagHandle TransitionLayer = GetTransitionLayer(*InPlayable);
267   Объявляет — auto IsTransitionLayerOverlap = [&TransitionLayer](const FAvaTagHandle& InOtherLayer) { // Note: Invalid layer (No TL) means everything is kicked out. return !InOtherLayer.IsValid() || InOtherLayer.Overlaps(TransitionLayer); };
273   Если (!TransitionLayer.IsValid() // No TL gets kicked out regardless. || InTransitionLayersToKickOut.ContainsByPredicate(IsTransitionLayerOverlap))
276     Возвращает true
279 Возвращает false
```

<a id="sym-835859"></a>

## UE::AvaPlayableTransition::Private::ShouldKickOutPlayable::__anoncae3ac3d0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 268 · function

```
UE::AvaPlayableTransition::Private::ShouldKickOutPlayable::__anoncae3ac3d0102(const FAvaTagHandle& InOtherLayer)
```

Лямбда AST · строки 268–271

```
267 Захват лямбды — [&TransitionLayer]
270 Возвращает !InOtherLayer.IsValid() || InOtherLayer.Overlaps(TransitionLayer)
```

<a id="sym-835860"></a>

## UAvaPlayableLocalTransition::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 283 · function

```
bool UAvaPlayableLocalTransition::Start()
```

AST · строки 283–404

```
285 Если (!Super::Start())
287   Возвращает false
290 Объявляет — using namespace UE::AvaPlayableTransition::Private;
292 Объявляет — FBuilderHelper Helper(GetInstanceName(), this);
294 Объявляет — TArray<UAvaPlayable*> EnterPlayables = Pin(EnterPlayablesWeak);
295 Объявляет — TArray<UAvaPlayable*> PlayingPlayables = Pin(PlayingPlayablesWeak);
296 Объявляет — TArray<UAvaPlayable*> ExitPlayables = Pin(ExitPlayablesWeak);
298 Если (EnterPlayables.IsEmpty() && PlayingPlayables.IsEmpty() && ExitPlayables.IsEmpty())
300   Вызывает UE_LOGF(LogAvaPlayable, Error, "Playable Transition \"%ls\" setup error: no playables specified, either as enter or exit. Nothing to do transition on.", *Helper.GetContextName())
303   Возвращает false
308 Вызывает OtherPlayableValues.Empty(PlayingPlayables.Num() + ExitPlayables.Num())
310 Перебор — for (UAvaPlayable* Playable : PlayingPlayables)
312   Вызывает OtherPlayableValues.Add(Playable, Playable->GetLatestRemoteControlValues())
315 Перебор — for (UAvaPlayable* Playable : ExitPlayables)
317   Вызывает OtherPlayableValues.Add(Playable, Playable->GetLatestRemoteControlValues())
321 Объявляет — const bool bIsPreviewFrameTransition = EnumHasAnyFlags(TransitionFlags, EAvaPlayableTransitionFlags::PlayEnterPlayablesAtPreviewFrame);
322 Объявляет — TArray<FAvaTagHandle> TransitionLayersToKickOut;
324 Объявляет — int32 ArrayIndex = 0;
325 Перебор — for (UAvaPlayable* Playable : EnterPlayables)
327   Если (EnterPlayableValues.IsValidIndex(ArrayIndex) && EnterPlayableValues[ArrayIndex].IsValid() && !IsPlayingPlayable(Playable))
330     Вызывает Playable->UpdateRemoteControlCommand(EnterPlayableValues[ArrayIndex].ToSharedRef(), EAvaPlayableRCUpdateFlags::None)
333   Если (bIsPreviewFrameTransition || !Helper.AddTransitionBehaviorInstance(Playable, EAvaPlayableTransitionEntryRole::Enter))
336     Вызывает InitializeSequences(Playable)
337     Вызывает PostExecutorSequencePlayablesWeak.Add(Playable)
341     Если (bIsPreviewFrameTransition)
344       Вызывает TransitionLayersToKickOut.Add(GetTransitionLayer(*Playable))
349   Вызывает UAvaPlayable::OnTransitionEvent().Broadcast(Playable, this, EAvaPlayableTransitionEventFlags::ShowPlayable)
350   Операция — ++ArrayIndex
353 Объявляет — const EAvaPlayableTransitionEntryRole PlayingPlayablesRole = EnumHasAnyFlags(TransitionFlags, EAvaPlayableTransitionFlags::TreatPlayingAsExiting) ? EAvaPlayableTransitionEntryRole::Exit : EAvaPlayableTransitionEntryRole::Playing;
356 Перебор — for (UAvaPlayable* Playable : PlayingPlayables)
358   Если (ShouldKickOutPlayable(bIsPreviewFrameTransition, Playable, TransitionLayersToKickOut) || !Helper.AddTransitionBehaviorInstance(Playable, PlayingPlayablesRole))
363     Вызывает UAvaPlayable::OnTransitionEvent().Broadcast(Playable, this, EAvaPlayableTransitionEventFlags::StopPlayable)
367 Перебор — for (UAvaPlayable* Playable : ExitPlayables)
369   Если (ShouldKickOutPlayable(bIsPreviewFrameTransition, Playable, TransitionLayersToKickOut) || !Helper.AddTransitionBehaviorInstance(Playable, EAvaPlayableTransitionEntryRole::Exit))
374     Вызывает UAvaPlayable::OnTransitionEvent().Broadcast(Playable, this, EAvaPlayableTransitionEventFlags::StopPlayable)
378 Объявляет — bool bTransitionExecutorStarted = false;
379 Если (Helper.HasBehaviorInstances() && Helper.LastTransitionSubsystem)
381   Объявляет — using namespace UE::AvaPlayback::Utils;
382   Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable Transition \"%ls\" starting.", *GetBriefFrameInfo(), *Helper.GetContextName())
384   Вызывает Helper.ExecutorBuilder.SetOnFinished(FSimpleDelegate::CreateUObject(this, &UAvaPlayableLocalTransition::OnTransitionExecutorEnded))
386   Записывает в TransitionExecutor значение Helper.ExecutorBuilder.Build(*Helper.LastTransitionSubsystem)
387   Если (TransitionExecutor)
389     Вызывает TransitionExecutor->Start()
390     Записывает в bTransitionExecutorStarted значение true
395 Если (!bTransitionExecutorStarted)
397   Вызывает PostTransitionExecutorPhase()
401 Вызывает UAvaPlayable::OnTransitionEvent().Broadcast(nullptr, this, EAvaPlayableTransitionEventFlags::Starting)
403 Возвращает true
```

<a id="sym-835861"></a>

## UAvaPlayableLocalTransition::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 406 · function

```
void UAvaPlayableLocalTransition::Stop()
```

AST · строки 406–419

```
408 Если (TransitionExecutor.IsValid())
410   Вызывает TransitionExecutor->Stop()
413   Вызывает ensure(!TransitionExecutor.IsValid())
416 Вызывает UAvaPlayable::OnSequenceEvent().RemoveAll(this)
418 Вызывает Super::Stop()
```

<a id="sym-835862"></a>

## UAvaPlayableLocalTransition::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 421 · function

```
bool UAvaPlayableLocalTransition::IsRunning() const
```

AST · строки 421–426

```
425 Возвращает TransitionExecutor.IsValid() || bWaitOnPostExecutorSequences
```

<a id="sym-835863"></a>

## UAvaPlayableLocalTransition::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 428 · function

```
void UAvaPlayableLocalTransition::Tick(double InDeltaSeconds)
```

AST · строки 428–441

```
430 Объявляет — using namespace UE::AvaPlayableTransition::Private;
433 Если (bWaitOnPostExecutorSequences)
435   Если (!HasActiveSequences(PostExecutorSequencePlayablesWeak))
437     Вызывает FinishWaitOnPostExecutorSequences()
438     Вызывает NotifyTransitionFinished()
```

<a id="sym-835864"></a>

## UAvaPlayableLocalTransition::OnTransitionExecutorEnded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 443 · function

```
void UAvaPlayableLocalTransition::OnTransitionExecutorEnded()
```

AST · строки 443–473

```
445 Объявляет — using namespace UE::AvaPlayback::Utils;
447 Если (TransitionExecutor.IsValid())
450   Объявляет — auto StopDiscardedPlayables = [this](const TArray<TWeakObjectPtr<UAvaPlayable>>& InPlayablesWeak) { for (const TWeakObjectPtr<UAvaPlayable>& PlayableWeak : InPlayablesWeak) { if (UAvaPlayable* Playable = PlayableWeak.Get()) { if (DiscardPlayablesWeak.Contains(Playable)) { UAvaPlayable::OnTransitionEvent().Broadcast(Playable, this, EAvaPlayableTransitionEventFlags::StopPlayable); } } } };
464   Вызывает StopDiscardedPlayables(PlayingPlayablesWeak)
465   Вызывает StopDiscardedPlayables(ExitPlayablesWeak)
467   Вызывает TransitionExecutor.Reset()
469   Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Transition Executor \"%ls\" ended.", *GetBriefFrameInfo(), *GetInstanceName())
472 Вызывает PostTransitionExecutorPhase()
```

<a id="sym-835865"></a>

## UAvaPlayableLocalTransition::OnTransitionExecutorEnded::__anoncae3ac3d0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 451 · function

```
UAvaPlayableLocalTransition::OnTransitionExecutorEnded::__anoncae3ac3d0202(const TArray<TWeakObjectPtr<UAvaPlayable>>& InPlayablesWeak)
```

Лямбда AST · строки 451–462

```
450 Захват лямбды — [this]
452 Перебор — for (const TWeakObjectPtr<UAvaPlayable>& PlayableWeak : InPlayablesWeak)
454   Если (UAvaPlayable* Playable = PlayableWeak.Get())
456     Если (DiscardPlayablesWeak.Contains(Playable))
458       Вызывает UAvaPlayable::OnTransitionEvent().Broadcast(Playable, this, EAvaPlayableTransitionEventFlags::StopPlayable)
```

<a id="sym-835866"></a>

## UAvaPlayableLocalTransition::PostTransitionExecutorPhase

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 475 · function

```
void UAvaPlayableLocalTransition::PostTransitionExecutorPhase()
```

AST · строки 475–512

```
477 Объявляет — bool bSequenceStarted = false;
480 Перебор — for (const TWeakObjectPtr<UAvaPlayable>& EnterPlayableWeak : PostExecutorSequencePlayablesWeak)
482   Если (UAvaPlayable* Playable = EnterPlayableWeak.Get())
484     Объявляет — FAvaPlaybackAnimPlaySettings AnimSettings;
485     Если (EnumHasAnyFlags(TransitionFlags, EAvaPlayableTransitionFlags::PlayEnterPlayablesAtPreviewFrame))
487       Записывает в AnimSettings.Action значение EAvaPlaybackAnimAction::PreviewFrame
489     Иначе
491       Записывает в AnimSettings.Action значение EAvaPlaybackAnimAction::Play
495     Если (Playable->ExecuteAnimationCommand(AnimSettings.Action, AnimSettings) == EAvaPlayableCommandResult::Executed)
497       Записывает в bSequenceStarted значение true
502 Объявляет — const FAvaInstanceSettings& PlaybackInstanceSettings = IAvaMediaModule::Get().GetAvaInstanceSettings();
504 Если (bSequenceStarted && PlaybackInstanceSettings.bDefaultPlayableTransitionWaitForSequences)
506   Вызывает StartWaitOnPostExecutorSequences()
508 Иначе
510   Вызывает NotifyTransitionFinished()
```

<a id="sym-835867"></a>

## UAvaPlayableLocalTransition::NotifyTransitionFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 514 · function

```
void UAvaPlayableLocalTransition::NotifyTransitionFinished()
```

AST · строки 514–522

```
516 Объявляет — using namespace UE::AvaPlayback::Utils;
517 Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Playable Transition \"%ls\" ended.", *GetBriefFrameInfo(), *GetInstanceName())
521 Вызывает UAvaPlayable::OnTransitionEvent().Broadcast(nullptr, this, EAvaPlayableTransitionEventFlags::Finished)
```

<a id="sym-835868"></a>

## UAvaPlayableLocalTransition::StartWaitOnPostExecutorSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 524 · function

```
void UAvaPlayableLocalTransition::StartWaitOnPostExecutorSequences()
```

AST · строки 524–533

```
526 Записывает в bWaitOnPostExecutorSequences значение true
529 Если (UAvaPlayable::OnSequenceEvent().IsBoundToObject(this))
531   Вызывает UAvaPlayable::OnSequenceEvent().AddUObject(this, &UAvaPlayableLocalTransition::OnPlayableSequenceEvent)
```

<a id="sym-835869"></a>

## UAvaPlayableLocalTransition::FinishWaitOnPostExecutorSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 535 · function

```
void UAvaPlayableLocalTransition::FinishWaitOnPostExecutorSequences()
```

AST · строки 535–541

```
537 Записывает в bWaitOnPostExecutorSequences значение false
540 Вызывает UAvaPlayable::OnSequenceEvent().RemoveAll(this)
```

<a id="sym-835870"></a>

## UAvaPlayableLocalTransition::OnPlayableSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 543 · function

```
void UAvaPlayableLocalTransition::OnPlayableSequenceEvent(UAvaPlayable * InPlayable,FName InSequenceLabel,EAvaPlayableSequenceEventType InEventType)
```

AST · строки 543–558

```
547 Объявляет — using namespace UE::AvaPlayableTransition::Private;
549 Если (PostExecutorSequencePlayablesWeak.Contains(InPlayable) && InEventType == EAvaPlayableSequenceEventType::Finished)
552   Если (!HasActiveSequences(PostExecutorSequencePlayablesWeak))
554     Вызывает FinishWaitOnPostExecutorSequences()
555     Вызывает NotifyTransitionFinished()
```

<a id="sym-835871"></a>

## UAvaPlayableLocalTransition::GetInstanceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.cpp, строка 560 · function

```
FString UAvaPlayableLocalTransition::GetInstanceName() const
```

AST · строки 560–563

```
562 Возвращает TransitionId.IsValid() ? TransitionId.ToString() : GetFullName()
```

<a id="sym-835872"></a>

## UAvaPlayableLocalTransition::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.h, строка 27 · prototype

```
bool UAvaPlayableLocalTransition::Start()
```

[Разбор связанной реализации](symbols-0836.md#sym-835860)

Комментарий исходника

```
~ Begin UAvaPlayableTransition
```

<a id="sym-835873"></a>

## UAvaPlayableLocalTransition::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.h, строка 28 · prototype

```
void UAvaPlayableLocalTransition::Stop()
```

[Разбор связанной реализации](symbols-0836.md#sym-835861)

<a id="sym-835874"></a>

## UAvaPlayableLocalTransition::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.h, строка 29 · prototype

```
bool UAvaPlayableLocalTransition::IsRunning() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835862)

<a id="sym-835875"></a>

## UAvaPlayableLocalTransition::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.h, строка 30 · prototype

```
void UAvaPlayableLocalTransition::Tick(double InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0836.md#sym-835863)

<a id="sym-835876"></a>

## UAvaPlayableLocalTransition::OnTransitionExecutorEnded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.h, строка 34 · prototype

```
void UAvaPlayableLocalTransition::OnTransitionExecutorEnded()
```

[Разбор связанной реализации](symbols-0836.md#sym-835864)

<a id="sym-835877"></a>

## UAvaPlayableLocalTransition::PostTransitionExecutorPhase

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.h, строка 36 · prototype

```
void UAvaPlayableLocalTransition::PostTransitionExecutorPhase()
```

[Разбор связанной реализации](symbols-0836.md#sym-835866)

<a id="sym-835878"></a>

## UAvaPlayableLocalTransition::OnPlayableSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.h, строка 38 · prototype

```
void UAvaPlayableLocalTransition::OnPlayableSequenceEvent(UAvaPlayable * InPlayable,FName InSequenceLabel,EAvaPlayableSequenceEventType InEventType)
```

[Разбор связанной реализации](symbols-0836.md#sym-835870)

<a id="sym-835879"></a>

## UAvaPlayableLocalTransition::NotifyTransitionFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.h, строка 40 · prototype

```
void UAvaPlayableLocalTransition::NotifyTransitionFinished()
```

[Разбор связанной реализации](symbols-0836.md#sym-835867)

<a id="sym-835880"></a>

## UAvaPlayableLocalTransition::StartWaitOnPostExecutorSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.h, строка 42 · prototype

```
void UAvaPlayableLocalTransition::StartWaitOnPostExecutorSequences()
```

[Разбор связанной реализации](symbols-0836.md#sym-835868)

<a id="sym-835881"></a>

## UAvaPlayableLocalTransition::FinishWaitOnPostExecutorSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.h, строка 43 · prototype

```
void UAvaPlayableLocalTransition::FinishWaitOnPostExecutorSequences()
```

[Разбор связанной реализации](symbols-0836.md#sym-835869)

<a id="sym-835882"></a>

## UAvaPlayableLocalTransition::GetInstanceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableLocalTransition.h, строка 45 · prototype

```
FString UAvaPlayableLocalTransition::GetInstanceName() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835871)

<a id="sym-835883"></a>

## UAvaPlayableRemoteTransition::~UAvaPlayableRemoteTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 12 · function

```
UAvaPlayableRemoteTransition::~UAvaPlayableRemoteTransition()
```

Передаёт управление UnregisterFromPlaybackClientDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает UnregisterFromPlaybackClientDelegates()
```

<a id="sym-835884"></a>

## UAvaPlayableRemoteTransition::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 17 · function

```
bool UAvaPlayableRemoteTransition::Start()
```

AST · строки 17–62

```
19 Объявляет — IAvaMediaModule& AvaMediaModule = IAvaMediaModule::Get();
21 Если (!AvaMediaModule.IsPlaybackClientStarted())
23   Возвращает false
26 Если (!Super::Start())
28   Возвращает false
31 Если (!TransitionId.IsValid())
33   Записывает в TransitionId значение FGuid::NewGuid()
36 Объявляет — using namespace UE::AvaPlayableTransition::Private;
37 Объявляет — TArray<FGuid> EnterInstanceIds = GetInstanceIds(EnterPlayablesWeak);
38 Объявляет — TArray<FGuid> PlayingInstanceIds = GetInstanceIds(PlayingPlayablesWeak);
39 Объявляет — TArray<FGuid> ExitInstanceIds = GetInstanceIds(ExitPlayablesWeak);
40 Объявляет — TArray<FAvaPlayableRemoteControlValues> EnterValues;
41 Вызывает EnterValues.Reserve(EnterPlayableValues.Num())
42 Перебор — for (const TSharedPtr<FAvaPlayableRemoteControlValues>& Values : EnterPlayableValues)
44   Вызывает EnterValues.Add(Values.IsValid() ? *Values : FAvaPlayableRemoteControlValues::GetDefaultEmpty())
47 Объявляет — IAvaPlaybackClient& PlaybackClient = AvaMediaModule.GetPlaybackClient();
48 Вызывает PlaybackClient.RequestPlayableTransitionStart(TransitionId, MoveTemp(EnterInstanceIds), MoveTemp(PlayingInstanceIds), MoveTemp(ExitInstanceIds), MoveTemp(EnterValues), ChannelName, TransitionFlags)
50 Объявляет — TArray<FString> Servers = PlaybackClient.GetOnlineServersForChannel(ChannelName);
51 Перебор — for (const FString& Server : Servers)
53   Объявляет — FRemoteStatusInfo& StatusInfo = RemoteStatusPerServer.Add(Server);
54   Записывает в StatusInfo.Status значение ERemoteStatus::StartRequest
57 Вызывает RegisterToPlaybackClientDelegates()
59 Объявляет — using namespace UE::AvaPlayback::Utils;
60 Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Remote Playable Transition \"%ls\" starting.", *GetBriefFrameInfo(), *GetInstanceName())
61 Возвращает true
```

<a id="sym-835885"></a>

## UAvaPlayableRemoteTransition::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 64 · function

```
void UAvaPlayableRemoteTransition::Stop()
```

AST · строки 64–114

```
66 Объявляет — IAvaMediaModule& AvaMediaModule = IAvaMediaModule::Get();
69 Если (AvaMediaModule.IsPlaybackClientStarted() && !IsTransitionFinishedOnAllServers())
71   Вызывает AvaMediaModule.GetPlaybackClient().RequestPlayableTransitionStop(TransitionId, ChannelName)
75 Если (RemoteStatusPerServer.Num() > 1 && IsTransitionFinishedOnAllServers())
77   Объявляет — auto CheckForDesync = [this](const FString& InValueName, const TFunction<int32(const FRemoteStatusInfo& InStatusInfo)>& InGetValueFunction) { bool bDesyncDetected = false; int32 DesyncDeltaFrame = 0; TOptional<int32> PreviousValue; for (const TPair<FString, FRemoteStatusInfo>& StatusInfo : RemoteStatusPerServer) { const int32 CurrentValue = InGetValueFunction(StatusInfo.Value); if (PreviousValue.IsSet() && PreviousValue.GetValue() != CurrentValue) { DesyncDeltaFrame = FMath::Abs(PreviousValue.GetValue() - CurrentValue); bDesyncDetected = true; break; } PreviousValue = CurrentValue; } // Report desync if (bDesyncDetected) { using namespace UE::AvaPlayback::Utils; UE_LOGF(LogAvaPlayable, Warning, "%ls Remote Playable Transition \"%ls\" %ls Desync Detected: Delta Frames: %d.", *GetBriefFrameInfo(), *GetInstanceName(), *InValueName, DesyncDeltaFrame); } };
103   Вызывает CheckForDesync(TEXT("Start"), [](const FRemoteStatusInfo& InStatusInfo) { return InStatusInfo.StartFrameNumber; })
107   Вызывает CheckForDesync(TEXT("Finish"), [](const FRemoteStatusInfo& InStatusInfo) { return InStatusInfo.FinishFrameNumber; })
113 Вызывает Super::Stop()
```

<a id="sym-835886"></a>

## UAvaPlayableRemoteTransition::Stop::__anon594e999e0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 78 · function

```
UAvaPlayableRemoteTransition::Stop::__anon594e999e0102(const FString& InValueName, const TFunction<int32(const FRemoteStatusInfo& InStatusInfo)>& InGetValueFunction)
```

Лямбда AST · строки 78–101

```
77 Захват лямбды — [this]
79 Объявляет — bool bDesyncDetected = false;
80 Объявляет — int32 DesyncDeltaFrame = 0;
81 Объявляет — TOptional<int32> PreviousValue;
82 Перебор — for (const TPair<FString, FRemoteStatusInfo>& StatusInfo : RemoteStatusPerServer)
84   Объявляет — const int32 CurrentValue = InGetValueFunction(StatusInfo.Value);
85   Если (PreviousValue.IsSet() && PreviousValue.GetValue() != CurrentValue)
87     Записывает в DesyncDeltaFrame значение FMath::Abs(PreviousValue.GetValue() - CurrentValue)
88     Записывает в bDesyncDetected значение true
89     Выходит из ближайшего цикла или switch — break;
91   Записывает в PreviousValue значение CurrentValue
95 Если (bDesyncDetected)
97   Объявляет — using namespace UE::AvaPlayback::Utils;
98   Вызывает UE_LOGF(LogAvaPlayable, Warning, "%ls Remote Playable Transition \"%ls\" %ls Desync Detected: Delta Frames: %d.", *GetBriefFrameInfo(), *GetInstanceName(), *InValueName, DesyncDeltaFrame)
```

<a id="sym-835887"></a>

## UAvaPlayableRemoteTransition::Stop::__anon594e999e0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 104 · function

```
UAvaPlayableRemoteTransition::Stop::__anon594e999e0202(const FRemoteStatusInfo& InStatusInfo)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — []
105 Возвращает InStatusInfo.StartFrameNumber
```

<a id="sym-835888"></a>

## UAvaPlayableRemoteTransition::Stop::__anon594e999e0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 108 · function

```
UAvaPlayableRemoteTransition::Stop::__anon594e999e0302(const FRemoteStatusInfo& InStatusInfo)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — []
109 Возвращает InStatusInfo.FinishFrameNumber
```

<a id="sym-835889"></a>

## UAvaPlayableRemoteTransition::RegisterToPlaybackClientDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 116 · function

```
void UAvaPlayableRemoteTransition::RegisterToPlaybackClientDelegates()
```

AST · строки 116–122

```
118 Вызывает UE::AvaPlaybackClient::Delegates::GetOnPlaybackTransitionEvent().RemoveAll(this)
119 Вызывает UE::AvaPlaybackClient::Delegates::GetOnPlaybackTransitionEvent().AddUObject(this, &UAvaPlayableRemoteTransition::HandlePlaybackTransitionEvent)
120 Вызывает UE::AvaPlaybackClient::Delegates::GetOnConnectionEvent().RemoveAll(this)
121 Вызывает UE::AvaPlaybackClient::Delegates::GetOnConnectionEvent().AddUObject(this, &UAvaPlayableRemoteTransition::HandleRemoteConnectionEvent)
```

<a id="sym-835890"></a>

## UAvaPlayableRemoteTransition::UnregisterFromPlaybackClientDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 124 · function

```
void UAvaPlayableRemoteTransition::UnregisterFromPlaybackClientDelegates() const
```

AST · строки 124–128

```
126 Вызывает UE::AvaPlaybackClient::Delegates::GetOnPlaybackTransitionEvent().RemoveAll(this)
127 Вызывает UE::AvaPlaybackClient::Delegates::GetOnConnectionEvent().RemoveAll(this)
```

<a id="sym-835891"></a>

## UAvaPlayableRemoteTransition::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 130 · function

```
bool UAvaPlayableRemoteTransition::IsRunning() const
```

AST · строки 130–133

```
132 Возвращает !RemoteStatusPerServer.IsEmpty() && !IsTransitionFinishedOnAllServers()
```

<a id="sym-835892"></a>

## UAvaPlayableRemoteTransition::HandlePlaybackTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 135 · function

```
void UAvaPlayableRemoteTransition::HandlePlaybackTransitionEvent(IAvaPlaybackClient & InPlaybackClient,const UE::AvaPlaybackClient::Delegates::FPlaybackTransitionEventArgs & InArgs)
```

AST · строки 135–226

```
138 Объявляет — using namespace UE::AvaPlayback::Utils;
140 Если (InArgs.TransitionId != TransitionId)
142   Завершает вызов без значения
145 Объявляет — const bool bIsTransitionStartingEvent = EnumHasAnyFlags(InArgs.EventFlags, EAvaPlayableTransitionEventFlags::Starting);
146 Объявляет — const bool bIsTransitionFinishedEvent = EnumHasAnyFlags(InArgs.EventFlags, EAvaPlayableTransitionEventFlags::Finished);
148 Если (bIsTransitionStartingEvent)
151   Если (GetRemoteStatus(InArgs.ServerName) != ERemoteStatus::Finished)
153     Вызывает SetRemoteStatus(InArgs.ServerName, ERemoteStatus::Started)
155   Иначе
157     Вызывает UE_LOGF(LogAvaPlayable, Warning, "%ls Remote Playable Transition \"%ls\" discarding \"Starting\" event from server \"%ls\" because it is already finished.", *GetBriefFrameInfo(), *GetInstanceName(), *InArgs.ServerName)
162   Вызывает SetRemoteStartFrame(InArgs.ServerName, InArgs.ServerFrameNumber)
165 Если (bIsTransitionFinishedEvent)
167   Вызывает SetRemoteStatus(InArgs.ServerName, ERemoteStatus::Finished)
168   Вызывает SetRemoteFinishFrame(InArgs.ServerName, InArgs.ServerFrameNumber)
170   Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Remote Playable Transition \"%ls\" ended on server \"%ls\" at frame [%d].", *GetBriefFrameInfo(), *GetInstanceName(), *InArgs.ServerName, InArgs.ServerFrameNumber)
174 Если (InArgs.InstanceId.IsValid())
176   Если (UAvaPlayable* Playable = FindPlayable(InArgs.InstanceId))
178     Объявляет — const bool bIsStopPlayableEvent = EnumHasAnyFlags(InArgs.EventFlags, EAvaPlayableTransitionEventFlags::StopPlayable);
182     Если (bIsStopPlayableEvent)
184       Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Remote Playable Transition \"%ls\": Marking playable instance Id \"%ls\" for stop on server \"%ls\".", *GetBriefFrameInfo(), *GetInstanceName(), *InArgs.InstanceId.ToString(), *InArgs.ServerName)
188       Вызывает MarkPlayableForStop(InArgs.ServerName, InArgs.InstanceId)
192     Если (!bIsStopPlayableEvent || IsPlayableMarkedForStopOnAllServers(InArgs.InstanceId))
195       Если (!HasEventBeenBroadcast(InArgs.InstanceId, InArgs.EventFlags))
197         Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Remote Playable Transition \"%ls\": Playable instance Id \"%ls\" was marked for stop on all servers. Broadcasting locally.", *GetBriefFrameInfo(), *GetInstanceName(), *InArgs.InstanceId.ToString())
201         Вызывает UAvaPlayable::OnTransitionEvent().Broadcast(Playable, this, InArgs.EventFlags)
202         Вызывает MarkEventsBroadcast(InArgs.InstanceId, InArgs.EventFlags)
206   Иначе
208     Вызывает UE_LOGF(LogAvaPlayable, Error, "%ls Remote Playable Transition \"%ls\" doesn't have playable instance Id \"%ls\".", *GetBriefFrameInfo(), *GetInstanceName(), *InArgs.InstanceId.ToString())
213 Иначе
217   Если ((bIsTransitionFinishedEvent && IsTransitionFinishedOnAllServers()) || bIsTransitionStartingEvent)
219     Вызывает UE_LOGF(LogAvaPlayable, Verbose, "%ls Remote Playable Transition \"%ls\": Finish event received from on all servers. Broadcasting locally.", *GetBriefFrameInfo(), *GetInstanceName())
223     Вызывает UAvaPlayable::OnTransitionEvent().Broadcast(nullptr, this, InArgs.EventFlags)
```

<a id="sym-835893"></a>

## UAvaPlayableRemoteTransition::HandleRemoteConnectionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 228 · function

```
void UAvaPlayableRemoteTransition::HandleRemoteConnectionEvent(IAvaPlaybackClient & InPlaybackClient,const UE::AvaPlaybackClient::Delegates::FConnectionEventArgs & InArgs)
```

AST · строки 228–240

```
231 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
232 Если (InArgs.Event == EConnectionEvent::ServerDisconnected)
234   Вызывает RemoteStatusPerServer.Remove(InArgs.ServerName)
235   Если (IsTransitionFinishedOnAllServers())
237     Вызывает UAvaPlayable::OnTransitionEvent().Broadcast(nullptr, this, EAvaPlayableTransitionEventFlags::Finished)
```

<a id="sym-835894"></a>

## UAvaPlayableRemoteTransition::GetRemoteStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 242 · function

```
UAvaPlayableRemoteTransition::ERemoteStatus UAvaPlayableRemoteTransition::GetRemoteStatus(const FString & InServer) const
```

AST · строки 242–246

```
244 Объявляет — const FRemoteStatusInfo* FoundRemoteStatus = RemoteStatusPerServer.Find(InServer);
245 Возвращает FoundRemoteStatus ? FoundRemoteStatus->Status : ERemoteStatus::Unknown
```

<a id="sym-835895"></a>

## UAvaPlayableRemoteTransition::SetRemoteStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 248 · function

```
void UAvaPlayableRemoteTransition::SetRemoteStatus(const FString & InServer,ERemoteStatus InStatus)
```

AST · строки 248–251

```
250 Записывает в RemoteStatusPerServer.FindOrAdd(InServer).Status значение InStatus
```

<a id="sym-835896"></a>

## UAvaPlayableRemoteTransition::SetRemoteStartFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 253 · function

```
void UAvaPlayableRemoteTransition::SetRemoteStartFrame(const FString & InServer,int32 InFrameNumber)
```

AST · строки 253–256

```
255 Записывает в RemoteStatusPerServer.FindOrAdd(InServer).StartFrameNumber значение InFrameNumber
```

<a id="sym-835897"></a>

## UAvaPlayableRemoteTransition::SetRemoteFinishFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 258 · function

```
void UAvaPlayableRemoteTransition::SetRemoteFinishFrame(const FString & InServer,int32 InFrameNumber)
```

AST · строки 258–261

```
260 Записывает в RemoteStatusPerServer.FindOrAdd(InServer).FinishFrameNumber значение InFrameNumber
```

<a id="sym-835898"></a>

## UAvaPlayableRemoteTransition::IsTransitionFinishedOnAllServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 263 · function

```
bool UAvaPlayableRemoteTransition::IsTransitionFinishedOnAllServers() const
```

AST · строки 263–273

```
265 Перебор — for (const TPair<FString, FRemoteStatusInfo>& StatusInfo : RemoteStatusPerServer)
267   Если (StatusInfo.Value.Status != ERemoteStatus::Finished)
269     Возвращает false
272 Возвращает true
```

<a id="sym-835899"></a>

## UAvaPlayableRemoteTransition::MarkPlayableForStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 275 · function

```
void UAvaPlayableRemoteTransition::MarkPlayableForStop(const FString & InServer,const FGuid & InInstanceId)
```

AST · строки 275–281

```
277 Если (FRemoteStatusInfo* FoundRemoteStatus = RemoteStatusPerServer.Find(InServer))
279   Вызывает FoundRemoteStatus->PlayablesMarkedForStop.Add(InInstanceId)
```

<a id="sym-835900"></a>

## UAvaPlayableRemoteTransition::IsPlayableMarkedForStopOnAllServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 283 · function

```
bool UAvaPlayableRemoteTransition::IsPlayableMarkedForStopOnAllServers(const FGuid & InInstanceId) const
```

AST · строки 283–293

```
285 Перебор — for (const TPair<FString, FRemoteStatusInfo>& StatusInfo : RemoteStatusPerServer)
287   Если (!StatusInfo.Value.PlayablesMarkedForStop.Contains(InInstanceId))
289     Возвращает false
292 Возвращает true
```

<a id="sym-835901"></a>

## UAvaPlayableRemoteTransition::GetInstanceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.cpp, строка 295 · function

```
FString UAvaPlayableRemoteTransition::GetInstanceName() const
```

Возвращает результат TransitionId.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает TransitionId.ToString()
```

<a id="sym-835902"></a>

## UAvaPlayableRemoteTransition::SetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 24 · function

```
void UAvaPlayableRemoteTransition::SetChannelName(const FName & InChannelName)
```

Выполняет присваивание ChannelName из InChannelName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в ChannelName значение InChannelName
```

<a id="sym-835903"></a>

## UAvaPlayableRemoteTransition::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 27 · prototype

```
bool UAvaPlayableRemoteTransition::Start()
```

[Разбор связанной реализации](symbols-0836.md#sym-835884)

Комментарий исходника

```
~ Begin UAvaPlayableTransition
```

<a id="sym-835904"></a>

## UAvaPlayableRemoteTransition::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 28 · prototype

```
void UAvaPlayableRemoteTransition::Stop()
```

[Разбор связанной реализации](symbols-0836.md#sym-835885)

<a id="sym-835905"></a>

## UAvaPlayableRemoteTransition::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 29 · prototype

```
bool UAvaPlayableRemoteTransition::IsRunning() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835891)

<a id="sym-835906"></a>

## UAvaPlayableRemoteTransition::HandlePlaybackTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 33 · prototype

```
void UAvaPlayableRemoteTransition::HandlePlaybackTransitionEvent(IAvaPlaybackClient & InPlaybackClient,const UE::AvaPlaybackClient::Delegates::FPlaybackTransitionEventArgs & InArgs)
```

[Разбор связанной реализации](symbols-0836.md#sym-835892)

<a id="sym-835907"></a>

## UAvaPlayableRemoteTransition::HandleRemoteConnectionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 36 · prototype

```
void UAvaPlayableRemoteTransition::HandleRemoteConnectionEvent(IAvaPlaybackClient & InPlaybackClient,const UE::AvaPlaybackClient::Delegates::FConnectionEventArgs & InArgs)
```

[Разбор связанной реализации](symbols-0836.md#sym-835893)

<a id="sym-835908"></a>

## UAvaPlayableRemoteTransition::RegisterToPlaybackClientDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 39 · prototype

```
void UAvaPlayableRemoteTransition::RegisterToPlaybackClientDelegates()
```

[Разбор связанной реализации](symbols-0836.md#sym-835889)

<a id="sym-835909"></a>

## UAvaPlayableRemoteTransition::UnregisterFromPlaybackClientDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 40 · prototype

```
void UAvaPlayableRemoteTransition::UnregisterFromPlaybackClientDelegates() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835890)

<a id="sym-835910"></a>

## UAvaPlayableRemoteTransition::GetRemoteStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 50 · prototype

```
ERemoteStatus UAvaPlayableRemoteTransition::GetRemoteStatus(const FString & InServer) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835894)

<a id="sym-835911"></a>

## UAvaPlayableRemoteTransition::SetRemoteStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 51 · prototype

```
void UAvaPlayableRemoteTransition::SetRemoteStatus(const FString & InServer,ERemoteStatus InStatus)
```

[Разбор связанной реализации](symbols-0836.md#sym-835895)

<a id="sym-835912"></a>

## UAvaPlayableRemoteTransition::SetRemoteStartFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 52 · prototype

```
void UAvaPlayableRemoteTransition::SetRemoteStartFrame(const FString & InServer,int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0836.md#sym-835896)

<a id="sym-835913"></a>

## UAvaPlayableRemoteTransition::SetRemoteFinishFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 53 · prototype

```
void UAvaPlayableRemoteTransition::SetRemoteFinishFrame(const FString & InServer,int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0836.md#sym-835897)

<a id="sym-835914"></a>

## UAvaPlayableRemoteTransition::IsTransitionFinishedOnAllServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 55 · prototype

```
bool UAvaPlayableRemoteTransition::IsTransitionFinishedOnAllServers() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835898)

<a id="sym-835915"></a>

## UAvaPlayableRemoteTransition::MarkPlayableForStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 57 · prototype

```
void UAvaPlayableRemoteTransition::MarkPlayableForStop(const FString & InServer,const FGuid & InInstanceId)
```

[Разбор связанной реализации](symbols-0836.md#sym-835899)

<a id="sym-835916"></a>

## UAvaPlayableRemoteTransition::IsPlayableMarkedForStopOnAllServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 58 · prototype

```
bool UAvaPlayableRemoteTransition::IsPlayableMarkedForStopOnAllServers(const FGuid & InInstanceId) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835900)

<a id="sym-835917"></a>

## UAvaPlayableRemoteTransition::GetInstanceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 60 · prototype

```
FString UAvaPlayableRemoteTransition::GetInstanceName() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835901)

<a id="sym-835918"></a>

## UAvaPlayableRemoteTransition::MarkEventsBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 63 · function

```
void UAvaPlayableRemoteTransition::MarkEventsBroadcast(const FGuid & InInstanceId,EAvaPlayableTransitionEventFlags InFlags)
```

AST · строки 63–73

```
65 Если (EAvaPlayableTransitionEventFlags* Flags = InstanceBroadcastEvent.Find(InInstanceId))
67   Обновляет *Flags операцией |= с InFlags
69 Иначе
71   Вызывает InstanceBroadcastEvent.Add(InInstanceId, InFlags)
```

<a id="sym-835919"></a>

## UAvaPlayableRemoteTransition::HasEventBeenBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableRemoteTransition.h, строка 76 · function

```
bool UAvaPlayableRemoteTransition::HasEventBeenBroadcast(const FGuid & InInstanceId,EAvaPlayableTransitionEventFlags InFlags) const
```

AST · строки 76–83

```
78 Если (const EAvaPlayableTransitionEventFlags* Flags = InstanceBroadcastEvent.Find(InInstanceId))
80   Возвращает EnumHasAllFlags(*Flags, InFlags)
82 Возвращает false
```

<a id="sym-835920"></a>

## UAvaPlayableTransition::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 11 · function

```
bool UAvaPlayableTransition::Start()
```

AST · строки 11–39

```
13 Объявляет — using namespace UE::AvaPlayableTransition::Private;
16 Вызывает PlayableGroupsWeak.Reset()
17 Объявляет — auto AccumulatePlayableGroups = [this](const TArray<TWeakObjectPtr<UAvaPlayable>>& InPlayablesWeak) { for (const TWeakObjectPtr<UAvaPlayable>& PlayableWeak : InPlayablesWeak) { if (const UAvaPlayable* Playable = PlayableWeak.Get()) { PlayableGroupsWeak.Add(Playable->GetPlayableGroup()); } } };
28 Вызывает AccumulatePlayableGroups(EnterPlayablesWeak)
29 Вызывает AccumulatePlayableGroups(ExitPlayablesWeak)
31 Перебор — for (const TWeakObjectPtr<UAvaPlayableGroup>& PlayableGroupWeak : PlayableGroupsWeak)
33   Если (UAvaPlayableGroup* PlayableGroup = PlayableGroupWeak.Get())
35     Вызывает PlayableGroup->RegisterPlayableTransition(this)
38 Возвращает true
```

<a id="sym-835921"></a>

## UAvaPlayableTransition::Start::__anon6988e0d20102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 18 · function

```
UAvaPlayableTransition::Start::__anon6988e0d20102(const TArray<TWeakObjectPtr<UAvaPlayable>>& InPlayablesWeak)
```

Лямбда AST · строки 18–26

```
17 Захват лямбды — [this]
19 Перебор — for (const TWeakObjectPtr<UAvaPlayable>& PlayableWeak : InPlayablesWeak)
21   Если (const UAvaPlayable* Playable = PlayableWeak.Get())
23     Вызывает PlayableGroupsWeak.Add(Playable->GetPlayableGroup())
```

<a id="sym-835922"></a>

## UAvaPlayableTransition::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 41 · function

```
void UAvaPlayableTransition::Stop()
```

AST · строки 41–50

```
43 Перебор — for (const TWeakObjectPtr<UAvaPlayableGroup>& PlayableGroupWeak : PlayableGroupsWeak)
45   Если (UAvaPlayableGroup* PlayableGroup = PlayableGroupWeak.Get())
47     Вызывает PlayableGroup->UnregisterPlayableTransition(this)
```

<a id="sym-835923"></a>

## UAvaPlayableTransition::SetTransitionId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 52 · function

```
void UAvaPlayableTransition::SetTransitionId(const FGuid & InTransitionId)
```

Выполняет присваивание TransitionId из InTransitionId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в TransitionId значение InTransitionId
```

<a id="sym-835924"></a>

## UAvaPlayableTransition::SetTransitionFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 57 · function

```
void UAvaPlayableTransition::SetTransitionFlags(EAvaPlayableTransitionFlags InFlags)
```

Выполняет присваивание TransitionFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в TransitionFlags значение InFlags
```

<a id="sym-835925"></a>

## UAvaPlayableTransition::SetEnterPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 62 · function

```
void UAvaPlayableTransition::SetEnterPlayables(TArray<TWeakObjectPtr<UAvaPlayable>> && InPlayablesWeak)
```

AST · строки 62–65

```
64 Записывает в EnterPlayablesWeak значение MoveTemp(InPlayablesWeak)
```

<a id="sym-835926"></a>

## UAvaPlayableTransition::SetPlayingPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 67 · function

```
void UAvaPlayableTransition::SetPlayingPlayables(TArray<TWeakObjectPtr<UAvaPlayable>> && InPlayablesWeak)
```

AST · строки 67–70

```
69 Записывает в PlayingPlayablesWeak значение MoveTemp(InPlayablesWeak)
```

<a id="sym-835927"></a>

## UAvaPlayableTransition::SetExitPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 72 · function

```
void UAvaPlayableTransition::SetExitPlayables(TArray<TWeakObjectPtr<UAvaPlayable>> && InPlayablesWeak)
```

AST · строки 72–75

```
74 Записывает в ExitPlayablesWeak значение MoveTemp(InPlayablesWeak)
```

<a id="sym-835928"></a>

## UAvaPlayableTransition::IsEnterPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 77 · function

```
bool UAvaPlayableTransition::IsEnterPlayable(const UAvaPlayable * InPlayable) const
```

Возвращает результат EnterPlayablesWeak.Contains с аргументами InPlayable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает EnterPlayablesWeak.Contains(InPlayable)
```

<a id="sym-835929"></a>

## UAvaPlayableTransition::IsPlayingPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 82 · function

```
bool UAvaPlayableTransition::IsPlayingPlayable(const UAvaPlayable * InPlayable) const
```

Возвращает результат PlayingPlayablesWeak.Contains с аргументами InPlayable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает PlayingPlayablesWeak.Contains(InPlayable)
```

<a id="sym-835930"></a>

## UAvaPlayableTransition::IsExitPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 87 · function

```
bool UAvaPlayableTransition::IsExitPlayable(const UAvaPlayable * InPlayable) const
```

Возвращает результат ExitPlayablesWeak.Contains с аргументами InPlayable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает ExitPlayablesWeak.Contains(InPlayable)
```

<a id="sym-835931"></a>

## UAvaPlayableTransition::SetEnterPlayableValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 92 · function

```
void UAvaPlayableTransition::SetEnterPlayableValues(TArray<TSharedPtr<FAvaPlayableRemoteControlValues>> && InPlayableValues)
```

AST · строки 92–95

```
94 Записывает в EnterPlayableValues значение MoveTemp(InPlayableValues)
```

<a id="sym-835932"></a>

## UAvaPlayableTransition::GetValuesForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 97 · function

```
TSharedPtr<FAvaPlayableRemoteControlValues> UAvaPlayableTransition::GetValuesForPlayable(const UAvaPlayable * InPlayable,bool bInIsEnterPlayable)
```

AST · строки 97–118

```
99 Если (bInIsEnterPlayable)
101   Объявляет — int32 ArrayIndex = 0;
102   Перебор — for (const TWeakObjectPtr<UAvaPlayable> PlayableWeak : EnterPlayablesWeak)
104     Объявляет — const UAvaPlayable* Playable = PlayableWeak.Get();
105     Если (Playable == InPlayable && EnterPlayableValues.IsValidIndex(ArrayIndex))
107       Возвращает EnterPlayableValues[ArrayIndex]
109     Операция — ++ArrayIndex
112 Иначе
112   Если (TSharedPtr<FAvaPlayableRemoteControlValues>* FoundValues = OtherPlayableValues.Find(InPlayable))
114     Возвращает *FoundValues
117 Возвращает nullptr
```

<a id="sym-835933"></a>

## UAvaPlayableTransition::MarkPlayableAsDiscard

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 120 · function

```
void UAvaPlayableTransition::MarkPlayableAsDiscard(UAvaPlayable * InPlayable)
```

AST · строки 120–130

```
123 Если (IsEnterPlayable(InPlayable) && IsPlayingPlayable(InPlayable))
125   Завершает вызов без значения
128 Вызывает DiscardPlayablesWeak.AddUnique(InPlayable)
129 Вызывает UAvaPlayable::OnTransitionEvent().Broadcast(InPlayable, this, EAvaPlayableTransitionEventFlags::MarkPlayableDiscard)
```

<a id="sym-835934"></a>

## UAvaPlayableTransition::GetPrettyInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 132 · function

```
FString UAvaPlayableTransition::GetPrettyInfo() const
```

AST · строки 132–162

```
134 Объявляет — auto MakePrettyPlayableList = [](const TArray<TWeakObjectPtr<UAvaPlayable>>& InPlayablesWeak) -> FString { FString List; for (const TWeakObjectPtr<UAvaPlayable>& PlayableWeak : InPlayablesWeak) { if (const UAvaPlayable* Playable = PlayableWeak.Get()) { List += List.IsEmpty() ? TEXT("") : TEXT(", "); List += Playable->GetUserData(); } } return List; };
148 Объявляет — const FString InList = MakePrettyPlayableList(EnterPlayablesWeak);
149 Объявляет — const FString OutList = MakePrettyPlayableList(ExitPlayablesWeak);
151 Если (InList.IsEmpty())
153   Возвращает FString::Printf(TEXT("{Out:{%s}}"), *OutList)
156 Если (OutList.IsEmpty())
158   Возвращает FString::Printf(TEXT("{In:{%s}}"), *InList)
161 Возвращает FString::Printf(TEXT("{In:{%s}, Out:{%s}}"), *InList, *OutList)
```

<a id="sym-835935"></a>

## UAvaPlayableTransition::GetPrettyInfo::__anon6988e0d20202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 135 · function

```
FString UAvaPlayableTransition::GetPrettyInfo::__anon6988e0d20202(const TArray<TWeakObjectPtr<UAvaPlayable>>& InPlayablesWeak)
```

Лямбда AST · строки 135–146

```
134 Захват лямбды — []
136 Объявляет — FString List;
137 Перебор — for (const TWeakObjectPtr<UAvaPlayable>& PlayableWeak : InPlayablesWeak)
139   Если (const UAvaPlayable* Playable = PlayableWeak.Get())
141     Обновляет List операцией += с List.IsEmpty() ? TEXT("") : TEXT(", ")
142     Обновляет List операцией += с Playable->GetUserData()
145 Возвращает List
```

<a id="sym-835936"></a>

## UAvaPlayableTransition::FindPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 164 · function

```
UAvaPlayable * UAvaPlayableTransition::FindPlayable(const FGuid & InInstanceId) const
```

AST · строки 164–194

```
166 Объявляет — auto IsPlayablePredicate = [&InInstanceId](const TWeakObjectPtr<UAvaPlayable>& InPlayableWeak) -> bool { if (const UAvaPlayable* Playable = InPlayableWeak.Get()) { return Playable->GetInstanceId() == InInstanceId; } return false; };
175 Объявляет — const TWeakObjectPtr<UAvaPlayable>* PlayableWeak = EnterPlayablesWeak.FindByPredicate(IsPlayablePredicate);
176 Если (PlayableWeak && PlayableWeak->IsValid())
178   Возвращает PlayableWeak->Get()
181 Записывает в PlayableWeak значение PlayingPlayablesWeak.FindByPredicate(IsPlayablePredicate)
182 Если (PlayableWeak && PlayableWeak->IsValid())
184   Возвращает PlayableWeak->Get()
187 Записывает в PlayableWeak значение ExitPlayablesWeak.FindByPredicate(IsPlayablePredicate)
188 Если (PlayableWeak && PlayableWeak->IsValid())
190   Возвращает PlayableWeak->Get()
193 Возвращает nullptr
```

<a id="sym-835937"></a>

## UAvaPlayableTransition::FindPlayable::__anon6988e0d20302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 167 · function

```
bool UAvaPlayableTransition::FindPlayable::__anon6988e0d20302(const TWeakObjectPtr<UAvaPlayable>& InPlayableWeak)
```

Лямбда AST · строки 167–173

```
166 Захват лямбды — [&InInstanceId]
168 Если (const UAvaPlayable* Playable = InPlayableWeak.Get())
170   Возвращает Playable->GetInstanceId() == InInstanceId
172 Возвращает false
```

<a id="sym-835938"></a>

## FAvaPlayableTransitionBuilder::FAvaPlayableTransitionBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 196 · prototype

```
FAvaPlayableTransitionBuilder::FAvaPlayableTransitionBuilder()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-835939"></a>

## FAvaPlayableTransitionBuilder::AddEnterPlayableValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 198 · function

```
void FAvaPlayableTransitionBuilder::AddEnterPlayableValues(const TSharedPtr<FAvaPlayableRemoteControlValues> & InValues)
```

Передаёт управление EnterPlayableValues.Add с аргументами InValues. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает EnterPlayableValues.Add(InValues)
```

<a id="sym-835940"></a>

## FAvaPlayableTransitionBuilder::AddEnterPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 203 · function

```
bool FAvaPlayableTransitionBuilder::AddEnterPlayable(UAvaPlayable * InPlayable,bool bInAllowMultipleAdd)
```

AST · строки 203–225

```
205 Если (!bInAllowMultipleAdd && ExitPlayablesWeak.Contains(InPlayable))
207   Объявляет — using namespace UE::AvaPlayableTransition::Private;
208   Вызывает UE_LOGF(LogAvaPlayable, Error, "Playable Transition setup error: Playable {%ls} can't added as an \"enter\" playable because it is already in the \"exit\" list.", *GetPrettyPlayableInfo(InPlayable))
211   Возвращает false
214 Если (!bInAllowMultipleAdd && PlayingPlayablesWeak.Contains(InPlayable))
216   Объявляет — using namespace UE::AvaPlayableTransition::Private;
217   Вызывает UE_LOGF(LogAvaPlayable, Error, "Playable Transition setup error: Playable {%ls} can't added as an \"enter\" playable because it is already in the \"playing\" list.", *GetPrettyPlayableInfo(InPlayable))
220   Возвращает false
223 Вызывает EnterPlayablesWeak.AddUnique(InPlayable)
224 Возвращает true
```

<a id="sym-835941"></a>

## FAvaPlayableTransitionBuilder::AddPlayingPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 227 · function

```
bool FAvaPlayableTransitionBuilder::AddPlayingPlayable(UAvaPlayable * InPlayable,bool bInAllowMultipleAdd)
```

AST · строки 227–250

```
229 Если (!bInAllowMultipleAdd && EnterPlayablesWeak.Contains(InPlayable))
231   Объявляет — using namespace UE::AvaPlayableTransition::Private;
232   Вызывает UE_LOGF(LogAvaPlayable, Error, "Playable Transition setup error: Playable {%ls} can't added as an \"exit\" playable because it is already in the \"enter\" list.", *GetPrettyPlayableInfo(InPlayable))
235   Возвращает false
238 Если (!bInAllowMultipleAdd && ExitPlayablesWeak.Contains(InPlayable))
240   Объявляет — using namespace UE::AvaPlayableTransition::Private;
241   Вызывает UE_LOGF(LogAvaPlayable, Error, "Playable Transition setup error: Playable {%ls} can't added as an \"exit\" playable because it is already in the \"exit\" list.", *GetPrettyPlayableInfo(InPlayable))
244   Возвращает false
248 Вызывает PlayingPlayablesWeak.AddUnique(InPlayable)
249 Возвращает true
```

<a id="sym-835942"></a>

## FAvaPlayableTransitionBuilder::AddExitPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 252 · function

```
bool FAvaPlayableTransitionBuilder::AddExitPlayable(UAvaPlayable * InPlayable,bool bInAllowMultipleAdd)
```

AST · строки 252–274

```
254 Если (!bInAllowMultipleAdd && EnterPlayablesWeak.Contains(InPlayable))
256   Объявляет — using namespace UE::AvaPlayableTransition::Private;
257   Вызывает UE_LOGF(LogAvaPlayable, Error, "Playable Transition setup error: Playable {%ls} can't added as an \"exit\" playable because it is already in the \"enter\" list.", *GetPrettyPlayableInfo(InPlayable))
260   Возвращает false
263 Если (!bInAllowMultipleAdd && PlayingPlayablesWeak.Contains(InPlayable))
265   Объявляет — using namespace UE::AvaPlayableTransition::Private;
266   Вызывает UE_LOGF(LogAvaPlayable, Error, "Playable Transition setup error: Playable {%ls} can't added as an \"enter\" playable because it is already in the \"playing\" list.", *GetPrettyPlayableInfo(InPlayable))
269   Возвращает false
272 Вызывает ExitPlayablesWeak.AddUnique(InPlayable)
273 Возвращает true
```

<a id="sym-835943"></a>

## FAvaPlayableTransitionBuilder::MakeTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 276 · function

```
UAvaPlayableTransition * FAvaPlayableTransitionBuilder::MakeTransition(UObject * InOuter,const FGuid & InTransitionId)
```

AST · строки 276–343

```
279 Объявляет — using namespace UE::AvaPlayableTransition::Private;
282 Если (EnterPlayablesWeak.IsEmpty() && ExitPlayablesWeak.IsEmpty())
284   Возвращает nullptr
288 Объявляет — const bool bCreateRemoteTransition = AreAllPlayablesRemote(EnterPlayablesWeak) && AreAllPlayablesRemote(ExitPlayablesWeak) && AreAllPlayablesRemote(PlayingPlayablesWeak);
292 Объявляет — UAvaPlayableTransition* PlayableTransition;
293 Если (bCreateRemoteTransition)
295   Объявляет — UAvaPlayableRemoteTransition* RemotePlayableTransition = NewObject<UAvaPlayableRemoteTransition>(InOuter);
296   Объявляет — TArray<FName> ChannelNames;
297   Вызывает ChannelNames.Reserve(1)
298   Вызывает GetChannelNamesFromPlayables(EnterPlayablesWeak, ChannelNames)
299   Вызывает GetChannelNamesFromPlayables(ExitPlayablesWeak, ChannelNames)
300   Вызывает GetChannelNamesFromPlayables(PlayingPlayablesWeak, ChannelNames)
301   Если (ChannelNames.Num() > 1)
303     Объявляет — const FString ChannelNameList = Algo::Accumulate(ChannelNames, FString(), [](FString InResult, const FName& InName) { InResult = InResult.IsEmpty() ? InName.ToString() : InResult + ", " + InName.ToString(); return InResult; });
309     Вызывает UE_LOGF(LogAvaPlayable, Warning, "Playable Transition setup warning: Playables from different channels (%ls) are in the same transition.", *ChannelNameList)
314   Если (ChannelNames.Num() > 0)
316     Вызывает RemotePlayableTransition->SetChannelName(ChannelNames[0])
318   Иначе
320     Вызывает UE_LOGF(LogAvaPlayable, Error, "Playable Transition setup error: Couldn't get a channel name from the list of playables.")
324   Записывает в PlayableTransition значение RemotePlayableTransition
326 Иначе
328   Записывает в PlayableTransition значение NewObject<UAvaPlayableLocalTransition>(InOuter)
332 Если (ensure(EnterPlayableValues.Num() == EnterPlayablesWeak.Num()))
334   Вызывает PlayableTransition->SetEnterPlayableValues(MoveTemp(EnterPlayableValues))
337 Вызывает PlayableTransition->SetEnterPlayables(MoveTemp(EnterPlayablesWeak))
338 Вызывает PlayableTransition->SetPlayingPlayables(MoveTemp(PlayingPlayablesWeak))
339 Вызывает PlayableTransition->SetExitPlayables(MoveTemp(ExitPlayablesWeak))
340 Вызывает PlayableTransition->SetTransitionId(InTransitionId)
342 Возвращает PlayableTransition
```

<a id="sym-835944"></a>

## FAvaPlayableTransitionBuilder::MakeTransition::__anon6988e0d20402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransition.cpp, строка 304 · function

```
FAvaPlayableTransitionBuilder::MakeTransition::__anon6988e0d20402(FString InResult, const FName& InName)
```

Лямбда AST · строки 304–307

```
303 Захват лямбды — []
305 Записывает в InResult значение InResult.IsEmpty() ? InName.ToString() : InResult + ", " + InName.ToString()
306 Возвращает InResult
```

<a id="sym-835945"></a>

## UE::AvaPlayableTransition::Private::Pin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionPrivate.cpp, строка 14 · function

```
TArray<UAvaPlayable * > UE::AvaPlayableTransition::Private::Pin(const TArray<TWeakObjectPtr<UAvaPlayable>> & InPlayablesWeak)
```

AST · строки 14–26

```
16 Объявляет — TArray<UAvaPlayable*> Playables;
17 Вызывает Playables.Reserve(InPlayablesWeak.Num())
18 Перебор — for (const TWeakObjectPtr<UAvaPlayable>& PlayableWeak : InPlayablesWeak)
20   Если (UAvaPlayable* Playable = PlayableWeak.Get())
22     Вызывает Playables.Add(Playable)
25 Возвращает Playables
```

<a id="sym-835946"></a>

## UE::AvaPlayableTransition::Private::GetInstanceIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionPrivate.cpp, строка 28 · function

```
TArray<FGuid> UE::AvaPlayableTransition::Private::GetInstanceIds(const TArray<TWeakObjectPtr<UAvaPlayable>> & InPlayablesWeak)
```

AST · строки 28–40

```
30 Объявляет — TArray<FGuid> InstanceIds;
31 Вызывает InstanceIds.Reserve(InPlayablesWeak.Num())
32 Перебор — for (const TWeakObjectPtr<UAvaPlayable>& PlayableWeak : InPlayablesWeak)
34   Если (const UAvaPlayable* Playable = PlayableWeak.Get())
36     Вызывает InstanceIds.Add(Playable->GetInstanceId())
39 Возвращает InstanceIds
```

<a id="sym-835947"></a>

## UE::AvaPlayableTransition::Private::AreAllPlayablesRemote

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionPrivate.cpp, строка 42 · function

```
bool UE::AvaPlayableTransition::Private::AreAllPlayablesRemote(const TArray<TWeakObjectPtr<UAvaPlayable>> & InPlayablesWeak)
```

AST · строки 42–55

```
44 Перебор — for (const TWeakObjectPtr<UAvaPlayable>& PlayableWeak : InPlayablesWeak)
46   Если (const UAvaPlayable* Playable = PlayableWeak.Get())
48     Если (!Playable->IsA<UAvaPlayableRemoteProxy>())
50       Возвращает false
54 Возвращает true
```

<a id="sym-835948"></a>

## UE::AvaPlayableTransition::Private::GetChannelNamesFromPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionPrivate.cpp, строка 57 · function

```
void UE::AvaPlayableTransition::Private::GetChannelNamesFromPlayables(const TArray<TWeakObjectPtr<UAvaPlayable>> & InPlayablesWeak,TArray<FName> & OutChannelNames)
```

AST · строки 57–69

```
59 Перебор — for (const TWeakObjectPtr<UAvaPlayable>& PlayableWeak : InPlayablesWeak)
61   Если (const UAvaPlayable* Playable = PlayableWeak.Get())
63     Если (const UAvaPlayableRemoteProxy* RemotePlayable = Cast<UAvaPlayableRemoteProxy>(Playable))
65       Вызывает OutChannelNames.AddUnique(RemotePlayable->GetPlayingChannelFName())
```

<a id="sym-835949"></a>

## UE::AvaPlayableTransition::Private::GetPrettyPlayableInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionPrivate.cpp, строка 71 · function

```
FString UE::AvaPlayableTransition::Private::GetPrettyPlayableInfo(const UAvaPlayable * InPlayable)
```

AST · строки 71–81

```
73 Если (InPlayable)
75   Возвращает FString::Printf(TEXT("Id:%s, Asset:%s, Status:%s"), *InPlayable->GetInstanceId().ToString(), *InPlayable->GetSourceAssetPath().ToString(), *AvaPlayback::Utils::StaticEnumToString(InPlayable->GetPlayableStatus()))
80 Возвращает TEXT("(nullptr)")
```

<a id="sym-835950"></a>

## UE::AvaPlayableTransition::Private::Pin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionPrivate.h, строка 10 · prototype

```
TArray<UAvaPlayable * > UE::AvaPlayableTransition::Private::Pin(const TArray<TWeakObjectPtr<UAvaPlayable>> & InPlayablesWeak)
```

[Разбор связанной реализации](symbols-0836.md#sym-835945)

Комментарий исходника

```
Convert the array of weak objects to an array of objects than can be used (hasn't expired).
```

<a id="sym-835951"></a>

## UE::AvaPlayableTransition::Private::GetInstanceIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionPrivate.h, строка 13 · prototype

```
TArray<FGuid> UE::AvaPlayableTransition::Private::GetInstanceIds(const TArray<TWeakObjectPtr<UAvaPlayable>> & InPlayablesWeak)
```

[Разбор связанной реализации](symbols-0836.md#sym-835946)

Комментарий исходника

```
Returns the array of playable instance ids.
```

<a id="sym-835952"></a>

## UE::AvaPlayableTransition::Private::AreAllPlayablesRemote

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionPrivate.h, строка 16 · prototype

```
bool UE::AvaPlayableTransition::Private::AreAllPlayablesRemote(const TArray<TWeakObjectPtr<UAvaPlayable>> & InPlayablesWeak)
```

[Разбор связанной реализации](symbols-0836.md#sym-835947)

Комментарий исходника

```
Returns true if all the given playables are remote.
```

<a id="sym-835953"></a>

## UE::AvaPlayableTransition::Private::GetChannelNamesFromPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionPrivate.h, строка 19 · prototype

```
void UE::AvaPlayableTransition::Private::GetChannelNamesFromPlayables(const TArray<TWeakObjectPtr<UAvaPlayable>> & InPlayablesWeak,TArray<FName> & OutChannelNames)
```

[Разбор связанной реализации](symbols-0836.md#sym-835948)

Комментарий исходника

```
Collects all the channel names from the given playables. Only remote playables have channel.
```

<a id="sym-835954"></a>

## UE::AvaPlayableTransition::Private::GetPrettyPlayableInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionPrivate.h, строка 22 · prototype

```
FString UE::AvaPlayableTransition::Private::GetPrettyPlayableInfo(const UAvaPlayable * InPlayable)
```

[Разбор связанной реализации](symbols-0836.md#sym-835949)

Комментарий исходника

```
Returns a string with prettified information about the playable suitable for logging.
```

<a id="sym-835955"></a>

## UE::AvaMedia::Private::FAvaRCTransitionPlayableExtension::CompareControllers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.cpp, строка 16 · function

```
EAvaTransitionComparisonResult UE::AvaMedia::Private::FAvaRCTransitionPlayableExtension::CompareControllers(const FGuid & InControllerId,const FAvaTransitionContext & InMyContext,const FAvaTransitionContext & InOtherContext) const
```

AST · строки 16–64

```
18 Объявляет — const FAvaTransitionScene* MyScene = InMyContext.GetTransitionScene();
19 Объявляет — const FAvaTransitionScene* OtherScene = InOtherContext.GetTransitionScene();
21 Если (!MyScene || !OtherScene)
23   Возвращает EAvaTransitionComparisonResult::None
26 Объявляет — const UAvaPlayable* MyPlayable = MyScene->GetDataView().GetPtr<UAvaPlayable>();
27 Объявляет — const UAvaPlayable* OtherPlayable = OtherScene->GetDataView().GetPtr<UAvaPlayable>();
29 Если (!MyPlayable || !OtherPlayable)
31   Возвращает EAvaTransitionComparisonResult::None
34 Объявляет — UAvaPlayableTransition* MyTransition = static_cast<const FAvaPlayableTransitionScene*>(MyScene)->PlayableTransitionWeak.Get();
35 Объявляет — UAvaPlayableTransition* OtherTransition = static_cast<const FAvaPlayableTransitionScene*>(OtherScene)->PlayableTransitionWeak.Get();
37 Если (!MyTransition || !OtherTransition)
39   Возвращает EAvaTransitionComparisonResult::None
42 Объявляет — const bool bIsMyPlayableEnter = InMyContext.GetTransitionType() == EAvaTransitionType::In;
43 Объявляет — const bool bIsOtherPlayableEnter = InOtherContext.GetTransitionType() == EAvaTransitionType::In;
45 Объявляет — TSharedPtr<const FAvaPlayableRemoteControlValues> MyValues = MyTransition->GetValuesForPlayable(MyPlayable, bIsMyPlayableEnter);
46 Объявляет — TSharedPtr<const FAvaPlayableRemoteControlValues> OtherValues = OtherTransition->GetValuesForPlayable(OtherPlayable, bIsOtherPlayableEnter);
48 Если (!MyValues.IsValid() || !OtherValues.IsValid())
50   Возвращает EAvaTransitionComparisonResult::None
53 Объявляет — const FAvaPlayableRemoteControlValue* MyValue = MyValues->ControllerValues.Find(InControllerId);
54 Объявляет — const FAvaPlayableRemoteControlValue* OtherValue = OtherValues->ControllerValues.Find(InControllerId);
56 Если (!MyValue || !OtherValue)
58   Возвращает EAvaTransitionComparisonResult::None
61 Возвращает MyValue->IsSameValueAs(*OtherValue) ? EAvaTransitionComparisonResult::Same : EAvaTransitionComparisonResult::Different
```

<a id="sym-835956"></a>

## FAvaPlayableTransitionScene::FAvaPlayableTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.cpp, строка 68 · function

```
FAvaPlayableTransitionScene::FAvaPlayableTransitionScene(UAvaPlayable * InPlayable,UAvaPlayableTransition * InPlayableTransition)
```

AST · строки 68–73

```
69 Инициализирует — : FAvaTransitionScene(InPlayable) , PlayableTransitionWeak(InPlayableTransition)
72 Вызывает AddExtension<UE::AvaMedia::Private::FAvaRCTransitionPlayableExtension>()
```

<a id="sym-835957"></a>

## FAvaPlayableTransitionScene::FAvaPlayableTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.cpp, строка 75 · function

```
FAvaPlayableTransitionScene::FAvaPlayableTransitionScene(const FAvaTagHandle & InTransitionLayer,UAvaPlayableTransition * InPlayableTransition)
```

AST · строки 75–79

```
76 Инициализирует — : FAvaPlayableTransitionScene(nullptr, InPlayableTransition)
78 Записывает в OverrideTransitionLayer значение InTransitionLayer
```

<a id="sym-835958"></a>

## FAvaPlayableTransitionScene::Compare

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.cpp, строка 81 · function

```
EAvaTransitionComparisonResult FAvaPlayableTransitionScene::Compare(const FAvaTransitionScene & InOther) const
```

AST · строки 81–98

```
83 Объявляет — const UAvaPlayable* MyPlayable = GetDataView().GetPtr<UAvaPlayable>();
84 Объявляет — const UAvaPlayable* OtherPlayable = InOther.GetDataView().GetPtr<UAvaPlayable>();
86 Если (!MyPlayable || !OtherPlayable)
88   Возвращает EAvaTransitionComparisonResult::None
92 Если (MyPlayable->GetSourceAssetPath() == OtherPlayable->GetSourceAssetPath())
94   Возвращает EAvaTransitionComparisonResult::Same
97 Возвращает EAvaTransitionComparisonResult::Different
```

<a id="sym-835959"></a>

## FAvaPlayableTransitionScene::GetLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.cpp, строка 100 · function

```
ULevel * FAvaPlayableTransitionScene::GetLevel() const
```

AST · строки 100–105

```
102 Объявляет — const UAvaPlayable* Playable = GetDataView().GetPtr<UAvaPlayable>();
103 Объявляет — const IAvaSceneInterface* SceneInterface = Playable ? Playable->GetSceneInterface() : nullptr;
104 Возвращает SceneInterface ? SceneInterface->GetSceneLevel() : nullptr
```

<a id="sym-835960"></a>

## FAvaPlayableTransitionScene::GetOverrideTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.cpp, строка 107 · function

```
void FAvaPlayableTransitionScene::GetOverrideTransitionLayer(FAvaTagHandle & OutTransitionLayer) const
```

AST · строки 107–113

```
109 Если (OverrideTransitionLayer.IsSet())
111   Записывает в OutTransitionLayer значение *OverrideTransitionLayer
```

<a id="sym-835961"></a>

## FAvaPlayableTransitionScene::OnFlagsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.cpp, строка 115 · function

```
void FAvaPlayableTransitionScene::OnFlagsChanged()
```

AST · строки 115–134

```
117 Объявляет — UAvaPlayable* Playable = GetDataView().GetMutablePtr<UAvaPlayable>();
118 Объявляет — UAvaPlayableTransition* PlayableTransition = PlayableTransitionWeak.Get();
119 Если (!Playable || !PlayableTransition)
121   Завершает вызов без значения
125 Если (HasAnyFlags(EAvaTransitionSceneFlags::NeedsDiscard))
128   Если (PlayableTransition->IsEnterPlayable(Playable))
130     Вызывает UE_LOGF(LogAvaPlayable, Error, "Playable Transition \"%ls\" Error: An \"enter\" playable is being discarded.", *PlayableTransition->GetFullName())
132   Вызывает PlayableTransition->MarkPlayableAsDiscard(Playable)
```

<a id="sym-835962"></a>

## FAvaPlayableTransitionScene::FAvaPlayableTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.h, строка 17 · prototype

```
FAvaPlayableTransitionScene::FAvaPlayableTransitionScene()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-835963"></a>

## FAvaPlayableTransitionScene::FAvaPlayableTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.h, строка 19 · prototype

```
FAvaPlayableTransitionScene::FAvaPlayableTransitionScene(UAvaPlayable * InPlayable,UAvaPlayableTransition * InPlayableTransition)
```

[Разбор связанной реализации](symbols-0836.md#sym-835956)

<a id="sym-835964"></a>

## FAvaPlayableTransitionScene::FAvaPlayableTransitionScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.h, строка 21 · prototype

```
FAvaPlayableTransitionScene::FAvaPlayableTransitionScene(const FAvaTagHandle & InTransitionLayer,UAvaPlayableTransition * InPlayableTransition)
```

[Разбор связанной реализации](symbols-0836.md#sym-835957)

<a id="sym-835965"></a>

## FAvaPlayableTransitionScene::Compare

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.h, строка 24 · prototype

```
EAvaTransitionComparisonResult FAvaPlayableTransitionScene::Compare(const FAvaTransitionScene & InOther) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835958)

Комментарий исходника

```
~ Begin FAvaTransitionScene
```

<a id="sym-835966"></a>

## FAvaPlayableTransitionScene::GetLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.h, строка 25 · prototype

```
ULevel * FAvaPlayableTransitionScene::GetLevel() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835959)

<a id="sym-835967"></a>

## FAvaPlayableTransitionScene::GetOverrideTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.h, строка 26 · prototype

```
void FAvaPlayableTransitionScene::GetOverrideTransitionLayer(FAvaTagHandle & OutTransitionLayer) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835960)

<a id="sym-835968"></a>

## FAvaPlayableTransitionScene::OnFlagsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playable/Transition/AvaPlayableTransitionScene.h, строка 27 · prototype

```
void FAvaPlayableTransitionScene::OnFlagsChanged()
```

[Разбор связанной реализации](symbols-0836.md#sym-835961)

<a id="sym-835969"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaPlaybackClient,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-835970"></a>

## UE::AvaPlaybackClient::Private::IsPlaybackActionAllowedForNullAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 29 · function

```
bool UE::AvaPlaybackClient::Private::IsPlaybackActionAllowedForNullAsset(EAvaPlaybackAction InAction)
```

AST · строки 29–46

```
31 Выбор ветви — switch (InAction)
33   Ветка EAvaPlaybackAction::None
34     Возвращает false
35   Ветка EAvaPlaybackAction::Load
36   Ветка EAvaPlaybackAction::Start
37   Ветка EAvaPlaybackAction::Stop
38   Ветка EAvaPlaybackAction::Unload
39     Возвращает true
40   Ветка EAvaPlaybackAction::Status
41   Ветка EAvaPlaybackAction::SetUserData
42   Ветка EAvaPlaybackAction::GetUserData
43   Ветка default
44     Возвращает false
```

<a id="sym-835971"></a>

## UE::AvaPlaybackClient::Private::IsAssetMissing

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 48 · function

```
bool UE::AvaPlaybackClient::Private::IsAssetMissing(EAvaPlaybackAssetStatus InAssetStatus)
```

Результат определяет оператор == для левого операнда InAssetStatus и правого операнда EAvaPlaybackAssetStatus::Missing.

AST · строки 48–51

```
50 Возвращает InAssetStatus == EAvaPlaybackAssetStatus::Missing
```

<a id="sym-835972"></a>

## UE::AvaPlaybackClient::Private::IsAssetAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 53 · function

```
bool UE::AvaPlaybackClient::Private::IsAssetAvailable(EAvaPlaybackAssetStatus InAssetStatus)
```

AST · строки 53–57

```
55 Возвращает InAssetStatus == EAvaPlaybackAssetStatus::Available || InAssetStatus == EAvaPlaybackAssetStatus::MissingDependencies
```

<a id="sym-835973"></a>

## UE::AvaPlaybackClient::Private::GetCommandActionString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 59 · function

```
FString UE::AvaPlaybackClient::Private::GetCommandActionString(EAvaPlaybackAction InAction,const FString & InArguments)
```

AST · строки 59–68

```
61 Объявляет — FString ActionString = AvaPlayback::Utils::StaticEnumToString(InAction);
62 Если (InArguments.IsEmpty())
64   Возвращает ActionString
67 Возвращает FString::Printf(TEXT("%s \"%s\""), *ActionString, *InArguments)
```

<a id="sym-835974"></a>

## FAvaPlaybackClient::FAvaPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 71 · function

```
FAvaPlaybackClient::FAvaPlaybackClient(IAvaMediaModule * InParentModule)
```

AST · строки 71–80

```
72 Инициализирует — : ParentModule(InParentModule)
74 Вызывает UPackage::PreSavePackageWithContextEvent.AddRaw(this, &FAvaPlaybackClient::OnPreSavePackage)
75 Вызывает UPackage::PackageSavedWithContextEvent.AddRaw(this, &FAvaPlaybackClient::OnPackageSaved)
76 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
78   Вызывает AssetRegistry->OnAssetRemoved().AddRaw(this, &FAvaPlaybackClient::OnAssetRemoved)
```

<a id="sym-835975"></a>

## FAvaPlaybackClient::~FAvaPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 82 · function

```
FAvaPlaybackClient::~FAvaPlaybackClient()
```

AST · строки 82–115

```
84 Если (BroadcastChangedHandle.IsValid())
86   Вызывает UAvaBroadcast::Get().RemoveChangeListener(BroadcastChangedHandle)
89 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().RemoveAll(this)
91 Вызывает UPackage::PreSavePackageWithContextEvent.RemoveAll(this)
92 Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
93 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
95   Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
98 Вызывает FTSTicker::RemoveTicker(PingTickDelegateHandle)
99 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
100 Вызывает FMessageEndpoint::SafeRelease(MessageEndpoint)
102 Перебор — for (IConsoleObject* ConsoleCmd : ConsoleCommands)
104   Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleCmd)
106 Вызывает ConsoleCommands.Empty()
108 Ветка препроцессора — #if WITH_EDITOR
109   Если (UObjectInitialized())
111     Объявляет — UAvaMediaSettings& AvaMediaSettings = UAvaMediaSettings::GetMutable();
112     Вызывает AvaMediaSettings.OnSettingChanged().RemoveAll(this)
```

<a id="sym-835976"></a>

## FAvaPlaybackClient::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 117 · function

```
void FAvaPlaybackClient::Init()
```

AST · строки 117–160

```
119 Записывает в ComputerName значение FPlatformProcess::ComputerName()
120 Записывает в ProjectContentPath значение FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir())
121 Записывает в ProcessId значение FPlatformProcess::GetCurrentProcessId()
123 Вызывает RegisterCommands()
126 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("AvaPlaybackClient") .Handling<FAvaPlaybackPong>(this, &FAvaPlaybackClient::HandlePlaybackPongMessage) .Handling<FAvaPlaybackLog>(this, &FAvaPlaybackClient::HandlePlaybackLogMessage) .Handling<FAvaPlaybackUpdateServerUserData>(this, &FAvaPlaybackClient::HandleUpdateServerUserData) .Handling<FAvaPlaybackStatStatus>(this, &FAvaPlaybackClient::HandleStatStatus) .Handling<FAvaBroadcastDeviceProviderDataList>(this, &FAvaPlaybackClient::HandleDeviceProviderDataListMessage) .Handling<FAvaBroadcastStatus>(this, &FAvaPlaybackClient::HandleBroadcastStatusMessage) .Handling<FAvaPlaybackAssetStatus>(this, &FAvaPlaybackClient::HandlePlaybackAssetStatusMessage) .Handling<FAvaPlaybackStatus>(this, &FAvaPlaybackClient::HandlePlaybackStatusMessage) .Handling<FAvaPlaybackStatuses>(this, &FAvaPlaybackClient::HandlePlaybackStatusesMessage) .Handling<FAvaPlaybackSequenceEvent>(this, &FAvaPlaybackClient::HandlePlaybackSequenceEventMessage) .Handling<FAvaPlaybackTransitionEvent>(this, &FAvaPlaybackClient::HandlePlaybackTransitionEventMessage) .Handling<FAvaPlaybackTransitionEventMulti>(this, &FAvaPlaybackClient::HandlePlaybackTransitionEventMultiMessage)
140 Если (MessageEndpoint.IsValid())
142   Записывает в PingTickDelegate значение FTickerDelegate::CreateRaw(this, &FAvaPlaybackClient::HandlePingTicker)
143   Записывает в PingTickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(PingTickDelegate, UAvaMediaSettings::Get().PingInterval)
144   Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FAvaPlaybackClient::Tick)
146   Вызывает UE_LOGF(LogAvaPlaybackClient, Log, "Motion Design Playback Client \"%ls\" Started.", *ComputerName)
149 Записывает в BroadcastChangedHandle значение UAvaBroadcast::Get().AddChangeListener( FOnAvaBroadcastChanged::FDelegate::CreateRaw(this, &FAvaPlaybackClient::OnBroadcastChanged))
152 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().AddRaw(this, &FAvaPlaybackClient::OnChannelChanged)
154 Ветка препроцессора — #if WITH_EDITOR
155   Объявляет — UAvaMediaSettings& AvaMediaSettings = UAvaMediaSettings::GetMutable();
156   Вызывает AvaMediaSettings.OnSettingChanged().AddRaw(this, &FAvaPlaybackClient::OnAvaMediaSettingsChanged)
159 Вызывает ApplyAvaMediaSettings()
```

<a id="sym-835977"></a>

## FAvaPlaybackClient::GetNumConnectedServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 162 · function

```
int32 FAvaPlaybackClient::GetNumConnectedServers() const
```

Возвращает результат Servers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает Servers.Num()
```

<a id="sym-835978"></a>

## FAvaPlaybackClient::GetServerNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 167 · function

```
TArray<FString> FAvaPlaybackClient::GetServerNames() const
```

AST · строки 167–176

```
169 Объявляет — TArray<FString> ServerNames;
170 Вызывает ServerNames.Empty(Servers.Num())
171 Вызывает ForAllServers([&ServerNames](const FServerInfo& InServerInfo) { ServerNames.Add(InServerInfo.ServerName); })
175 Возвращает ServerNames
```

<a id="sym-835979"></a>

## FAvaPlaybackClient::GetServerNames::__anon5ea2dcc60102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 172 · function

```
FAvaPlaybackClient::GetServerNames::__anon5ea2dcc60102(const FServerInfo& InServerInfo)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [&ServerNames]
173 Вызывает ServerNames.Add(InServerInfo.ServerName)
```

<a id="sym-835980"></a>

## FAvaPlaybackClient::GetServerAddress

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 178 · function

```
FMessageAddress FAvaPlaybackClient::GetServerAddress(const FString & InServerName) const
```

AST · строки 178–187

```
180 Если (const FServerInfo* ServerInfo = GetServerInfo(InServerName))
182   Возвращает ServerInfo->Address
184 Объявляет — FMessageAddress InvalidAddress;
185 Вызывает InvalidAddress.Invalidate()
186 Возвращает InvalidAddress
```

<a id="sym-835981"></a>

## FAvaPlaybackClient::GetServerProjectContentPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 189 · function

```
FString FAvaPlaybackClient::GetServerProjectContentPath(const FString & InServerName) const
```

AST · строки 189–196

```
191 Если (const FServerInfo* ServerInfo = GetServerInfo(InServerName))
193   Возвращает ServerInfo->ProjectContentPath
195 Возвращает FString()
```

<a id="sym-835982"></a>

## FAvaPlaybackClient::GetServerProcessId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 198 · function

```
uint32 FAvaPlaybackClient::GetServerProcessId(const FString & InServerName) const
```

AST · строки 198–205

```
200 Если (const FServerInfo* ServerInfo = GetServerInfo(InServerName))
202   Возвращает ServerInfo->ProcessId
204 Возвращает 0
```

<a id="sym-835983"></a>

## FAvaPlaybackClient::HasServerUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 207 · function

```
bool FAvaPlaybackClient::HasServerUserData(const FString & InServerName,const FString & InKey) const
```

AST · строки 207–214

```
209 Если (const FServerInfo* ServerInfo = GetServerInfo(InServerName))
211   Возвращает ServerInfo->UserDataEntries.Contains(InKey)
213 Возвращает false
```

<a id="sym-835984"></a>

## FAvaPlaybackClient::GetServerUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 216 · function

```
const FString & FAvaPlaybackClient::GetServerUserData(const FString & InServerName,const FString & InKey) const
```

Границы Ctags · строки 216–227

```
218 Если (const FServerInfo* ServerInfo = GetServerInfo(InServerName))
220   Если (const FString* Data = ServerInfo->UserDataEntries.Find(InKey))
222     Возвращает *Data
225 Объявляет — static FString EmptyData;
226 Возвращает EmptyData
```

<a id="sym-835985"></a>

## FAvaPlaybackClient::HasUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 229 · function

```
bool FAvaPlaybackClient::HasUserData(const FString & InKey) const
```

Возвращает результат UserDataEntries.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает UserDataEntries.Contains(InKey)
```

<a id="sym-835986"></a>

## FAvaPlaybackClient::GetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 234 · function

```
const FString & FAvaPlaybackClient::GetUserData(const FString & InKey) const
```

Границы Ctags · строки 234–242

```
236 Если (const FString* Data = UserDataEntries.Find(InKey))
238   Возвращает *Data
240 Объявляет — static FString EmptyString;
241 Возвращает EmptyString
```

<a id="sym-835987"></a>

## FAvaPlaybackClient::SetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 244 · function

```
void FAvaPlaybackClient::SetUserData(const FString & InKey,const FString & InData)
```

AST · строки 244–248

```
246 Вызывает UserDataEntries.Add(InKey, InData)
247 Вызывает SendUserDataUpdate(AllServerAddresses)
```

<a id="sym-835988"></a>

## FAvaPlaybackClient::RemoveUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 250 · function

```
void FAvaPlaybackClient::RemoveUserData(const FString & InKey)
```

AST · строки 250–254

```
252 Вызывает UserDataEntries.Remove(InKey)
253 Вызывает SendUserDataUpdate(AllServerAddresses)
```

<a id="sym-835989"></a>

## FAvaPlaybackClient::BroadcastStatCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 256 · function

```
void FAvaPlaybackClient::BroadcastStatCommand(const FString & InCommand,bool bInBroadcastLocalState)
```

Передаёт управление SendStatCommand с аргументами InCommand, bInBroadcastLocalState, AllServerAddresses. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает SendStatCommand(InCommand, bInBroadcastLocalState, AllServerAddresses)
```

<a id="sym-835990"></a>

## FAvaPlaybackClient::RequestPlaybackAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 261 · function

```
void FAvaPlaybackClient::RequestPlaybackAssetStatus(const FSoftObjectPath & InAssetPath,const FString & InChannelOrServerName,bool bInForceRefresh)
```

AST · строки 261–275

```
263 Если (!InAssetPath.IsValid())
265   Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "Invalid asset path for Playback Asset Status Request.")
266   Завершает вызов без значения
269 Объявляет — TArray<FString> ServerNames = Servers.Contains(InChannelOrServerName) ? TArray<FString>{InChannelOrServerName} : GetServerNamesForChannel(FName(InChannelOrServerName));
271 Перебор — for (const FString& ServerName : ServerNames)
273   Вызывает RequestPlaybackAssetStatusForServer(InAssetPath, ServerName, bInForceRefresh)
```

<a id="sym-835991"></a>

## FAvaPlaybackClient::RequestPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 277 · function

```
void FAvaPlaybackClient::RequestPlayback(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,EAvaPlaybackAction InAction,const FString & InArguments)
```

AST · строки 277–362

```
280 Объявляет — using namespace UE::AvaPlayback::Utils;
281 Объявляет — using namespace UE::AvaPlaybackClient::Private;
283 Если (InAssetPath.IsNull() && !IsPlaybackActionAllowedForNullAsset(InAction))
285   Вызывает UE_LOGF(LogAvaPlaybackClient, Error, "Playback request [%ls] on channel \"%ls\" with no asset specified is not allowed.", *GetCommandActionString(InAction, InArguments), *InChannelName)
288   Завершает вызов без значения
294 Если (InAction == EAvaPlaybackAction::Status)
296   Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
297   Объявляет — const FString RequestKey = GetPlaybackStatusRequestKey(InInstanceId, InAssetPath, InChannelName);
298   Объявляет — const FDateTime* PendingRequest = PendingPlaybackStatusRequests.Find(RequestKey);
300   Если (PendingRequest && CurrentTime < *PendingRequest)
302     Завершает вызов без значения
306   Объявляет — const FDateTime ExpirationTime = CurrentTime + FTimespan::FromSeconds(UAvaMediaSettings::Get().ClientPendingStatusRequestTimeout);
307   Вызывает PendingPlaybackStatusRequests.Add(RequestKey, ExpirationTime)
311 Если (InChannelName.IsEmpty() || InAssetPath.IsNull())
313   Объявляет — FAvaPlaybackRequest* Request = FMessageEndpoint::MakeMessage<FAvaPlaybackRequest>();
314   Вызывает Request->Commands.Reserve(1)
315   Вызывает Request->Commands.Add({InInstanceId, InAssetPath, InChannelName, InAction, InArguments})
316   Вызывает SendRequest(Request, AllServerAddresses)
317   Завершает вызов без значения
320 Если (InAssetPath.IsValid())
323   Объявляет — TArray<FString> ServerNames = GetServerNamesForChannel(FName(InChannelName));
324   Перебор — for (const FString& ServerName : ServerNames)
326     Если (FServerInfo* ServerInfo = GetServerInfo(ServerName))
329       Вызывает ServerInfo->PendingPlaybackCommands.Add({InInstanceId, InAssetPath, InChannelName, InAction, InArguments})
332       Выбор ветви — switch (InAction)
334         Ветка EAvaPlaybackAction::None
335         Ветка EAvaPlaybackAction::Status
336         Ветка EAvaPlaybackAction::GetUserData
337         Ветка EAvaPlaybackAction::SetUserData
338           Выходит из ближайшего цикла или switch — break;
339         Ветка EAvaPlaybackAction::Load
340           Вызывает ServerInfo->SetInstanceStatus(InChannelName, InInstanceId, InAssetPath, EAvaPlaybackStatus::Loading)
341           Выходит из ближайшего цикла или switch — break;
342         Ветка EAvaPlaybackAction::Start
343           Вызывает ServerInfo->SetInstanceStatus(InChannelName, InInstanceId, InAssetPath, EAvaPlaybackStatus::Starting)
344           Выходит из ближайшего цикла или switch — break;
345         Ветка EAvaPlaybackAction::Stop
346           Вызывает ServerInfo->SetInstanceStatus(InChannelName, InInstanceId, InAssetPath, EAvaPlaybackStatus::Stopping)
347           Выходит из ближайшего цикла или switch — break;
348         Ветка EAvaPlaybackAction::Unload
349           Вызывает ServerInfo->SetInstanceStatus(InChannelName, InInstanceId, InAssetPath, EAvaPlaybackStatus::Unloading)
350           Выходит из ближайшего цикла или switch — break;
355 Иначе
358   Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "Playback request \"%ls\" on channel \"%ls\" with no asset specified. Unable to update playback status.", *StaticEnumToString(InAction), *InChannelName)
```

<a id="sym-835992"></a>

## FAvaPlaybackClient::RequestAnimPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 364 · function

```
void FAvaPlaybackClient::RequestAnimPlayback(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FAvaPlaybackAnimPlaySettings & InAnimSettings)
```

AST · строки 364–380

```
367 Объявляет — FAvaPlaybackAnimPlaybackRequest* Request = FMessageEndpoint::MakeMessage<FAvaPlaybackAnimPlaybackRequest>();
368 Записывает в Request->InstanceId значение InInstanceId
369 Записывает в Request->AssetPath значение InAssetPath
370 Записывает в Request->ChannelName значение InChannelName
371 Вызывает Request->AnimPlaySettings.Add(InAnimSettings)
373 Если (!InAssetPath.IsValid())
375   Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "Animation \"%ls\" request with invalid asset path on channel \"%ls\".", *InAnimSettings.AnimationName.ToString(), *InChannelName)
379 Вызывает SendRequest(Request, GetServerAddressesForChannel(InChannelName))
```

<a id="sym-835993"></a>

## FAvaPlaybackClient::RequestAnimAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 382 · function

```
void FAvaPlaybackClient::RequestAnimAction(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InAnimationName,EAvaPlaybackAnimAction InAction)
```

AST · строки 382–399

```
385 Объявляет — using namespace UE::AvaPlayback::Utils;
386 Объявляет — FAvaPlaybackAnimPlaybackRequest* Request = FMessageEndpoint::MakeMessage<FAvaPlaybackAnimPlaybackRequest>();
387 Записывает в Request->InstanceId значение InInstanceId
388 Записывает в Request->AssetPath значение InAssetPath
389 Записывает в Request->ChannelName значение InChannelName
390 Вызывает Request->AnimActionInfos.Add({InAnimationName, InAction})
392 Если (!InAssetPath.IsValid())
394   Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "Animation \"%ls\" %ls request with invalid asset path on channel \"%ls\".", *InAnimationName, *StaticEnumToString(InAction), *InChannelName)
398 Вызывает SendRequest(Request, GetServerAddressesForChannel(InChannelName))
```

<a id="sym-835994"></a>

## FAvaPlaybackClient::RequestRemoteControlUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 401 · function

```
void FAvaPlaybackClient::RequestRemoteControlUpdate(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FAvaPlayableRemoteControlValues & InRemoteControlValues,EAvaPlayableRCUpdateFlags InFlags)
```

AST · строки 401–419

```
406 Объявляет — FAvaPlaybackRemoteControlUpdateRequest* Request = FMessageEndpoint::MakeMessage<FAvaPlaybackRemoteControlUpdateRequest>();
407 Записывает в Request->InstanceId значение InInstanceId
408 Записывает в Request->AssetPath значение InAssetPath
409 Записывает в Request->ChannelName значение InChannelName
410 Записывает в Request->RemoteControlValues значение InRemoteControlValues
411 Записывает в Request->UpdateFlags значение InFlags
413 Если (!InAssetPath.IsValid())
415   Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "Remote Control Values Update request with invalid asset path on channel \"%ls\".", *InChannelName)
418 Вызывает SendRequest(Request, GetServerAddressesForChannel(InChannelName))
```

<a id="sym-835995"></a>

## FAvaPlaybackClient::RequestPlayableTransitionStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 421 · function

```
void FAvaPlaybackClient::RequestPlayableTransitionStart(const FGuid & InTransitionId,TArray<FGuid> && InEnterInstanceIds,TArray<FGuid> && InPlayingInstanceIds,TArray<FGuid> && InExitInstanceIds,TArray<FAvaPlayableRemoteControlValues> && InEnterValues,const FName & InChannelName,EAvaPlayableTransitionFlags InTransitionFlags)
```

AST · строки 421–433

```
423 Объявляет — FAvaPlaybackTransitionStartRequest* Request = FMessageEndpoint::MakeMessage<FAvaPlaybackTransitionStartRequest>();
424 Записывает в Request->TransitionId значение InTransitionId
425 Записывает в Request->ChannelName значение InChannelName.ToString()
426 Записывает в Request->EnterInstanceIds значение MoveTemp(InEnterInstanceIds)
427 Записывает в Request->PlayingInstanceIds значение MoveTemp(InPlayingInstanceIds)
428 Записывает в Request->ExitInstanceIds значение MoveTemp(InExitInstanceIds)
429 Записывает в Request->EnterValues значение MoveTemp(InEnterValues)
430 Записывает в Request->bUnloadDiscardedInstances значение !UAvaMediaSettings::Get().bKeepPagesLoaded
431 Вызывает Request->SetTransitionFlags(InTransitionFlags)
432 Вызывает SendRequest(Request, GetServerAddressesForChannel(InChannelName))
```

<a id="sym-835996"></a>

## FAvaPlaybackClient::RequestPlayableTransitionStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 435 · function

```
void FAvaPlaybackClient::RequestPlayableTransitionStop(const FGuid & InTransitionId,const FName & InChannelName)
```

AST · строки 435–442

```
437 Объявляет — FAvaPlaybackTransitionStopRequest* Request = FMessageEndpoint::MakeMessage<FAvaPlaybackTransitionStopRequest>();
438 Записывает в Request->TransitionId значение InTransitionId
439 Записывает в Request->ChannelName значение InChannelName.ToString()
440 Записывает в Request->bUnloadDiscardedInstances значение !UAvaMediaSettings::Get().bKeepPagesLoaded
441 Вызывает SendRequest(Request, GetServerAddressesForChannel(InChannelName))
```

<a id="sym-835997"></a>

## FAvaPlaybackClient::RequestBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 444 · function

```
void FAvaPlaybackClient::RequestBroadcast(const FString & InProfile,const FName & InChannel,const TArray<UMediaOutput * > & InRemoteMediaOutputs,EAvaBroadcastAction InAction,const FString & InServerName)
```

AST · строки 444–513

```
448 Объявляет — FAvaBroadcastRequest* Request = FMessageEndpoint::MakeMessage<FAvaBroadcastRequest>();
449 Записывает в Request->Profile значение InProfile
450 Записывает в Request->Channel значение InChannel.ToString()
451 Записывает в Request->Action значение InAction
453 Объявляет — bool bNeedMediaOutputs = (InAction == EAvaBroadcastAction::Start || InAction == EAvaBroadcastAction::UpdateConfig);
454 Если (Request->Channel.IsEmpty())
457   Записывает в bNeedMediaOutputs значение false
459   Если (InAction == EAvaBroadcastAction::UpdateConfig)
461     Вызывает UE_LOGF(LogAvaPlaybackClient, Error, "Invalid Broadcast Request: UpdateConfig requires a channel to be specified.")
462     Завершает вызов без значения
466 Если (bNeedMediaOutputs)
469   Объявляет — uint32 TotalOutputDataSize = 0;
470   Перебор — for (UMediaOutput* const MediaOutput : InRemoteMediaOutputs)
472     Если (IsValid(MediaOutput))
474       Объявляет — FAvaBroadcastOutputData MediaOutputData = UE::AvaBroadcastOutputUtils::CreateMediaOutputData(MediaOutput);
477       Записывает в MediaOutputData.OutputInfo значение UAvaBroadcast::Get().GetCurrentProfile().GetChannel(InChannel).GetMediaOutputInfo(MediaOutput)
480       Если (!MediaOutputData.OutputInfo.IsValid())
482         Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "MediaOutput information is not valid for channel \"%ls\".", *InChannel.ToString())
485       Обновляет TotalOutputDataSize операцией += с MediaOutputData.SerializedData.Num()
486       Вызывает Request->MediaOutputs.Add(MoveTemp(MediaOutputData))
493   Объявляет — const uint32 SafeMessageSizeLimit = UE::AvaMediaMessageUtils::GetSafeMessageSizeLimit();
494   Если (TotalOutputDataSize > SafeMessageSizeLimit)
496     Вызывает UE_LOGF(LogAvaPlaybackClient, Warning, "The broadcast request (DataSize: %d) is larger that the safe message size limit (%d).", TotalOutputDataSize, SafeMessageSizeLimit)
502 Объявляет — const TArray<FMessageAddress> ServerAddresses = InServerName.IsEmpty() ? GetServerAddressesForChannel(InChannel) : TArray<FMessageAddress>({ GetServerAddress(InServerName) });
506 Если (InAction == EAvaBroadcastAction::Start || InAction == EAvaBroadcastAction::UpdateConfig)
508   Вызывает SendBroadcastChannelSettingsUpdate(ServerAddresses, UAvaBroadcast::Get().GetCurrentProfile().GetChannel(InChannel))
512 Вызывает SendRequest(Request, ServerAddresses)
```

<a id="sym-835998"></a>

## FAvaPlaybackClient::IsMediaOutputRemoteFallback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 515 · function

```
bool FAvaPlaybackClient::IsMediaOutputRemoteFallback(const UMediaOutput * InMediaOutput)
```

AST · строки 515–575

```
517 Объявляет — const FString DeviceName = UE::AvaBroadcastOutputUtils::GetDeviceName(InMediaOutput);
518 Если (!DeviceName.IsEmpty())
523   Перебор — for (const TPair<FString, TSharedPtr<FServerInfo>>& Server : Servers)
525     Если (DeviceName.StartsWith(Server.Key))
527       Возвращает true
536 Объявляет — const FName DeviceProviderName = UE::AvaBroadcastOutputUtils::GetDeviceProviderName(InMediaOutput);
537 Если (!DeviceProviderName.IsNone() && !DeviceName.IsEmpty())
541   Объявляет — const FAvaBroadcastDeviceProviderWrapper* DeviceProviderWrapper = ParentModule->GetDeviceProviderProxyManager().GetDeviceProviderWrapper(DeviceProviderName);
544   Объявляет — IMediaIOCoreDeviceProvider* LocalDeviceProvider;
546   Если (DeviceProviderWrapper && DeviceProviderWrapper->HasLocalProvider())
548     Записывает в LocalDeviceProvider значение DeviceProviderWrapper->GetLocalProvider()
550   Иначе
553     Записывает в LocalDeviceProvider значение IMediaIOCoreModule::Get().GetDeviceProvider(DeviceProviderName)
556   Если (LocalDeviceProvider)
558     Объявляет — const FName DeviceFName(DeviceName);
559     Объявляет — TArray<FMediaIODevice> LocalDevices = LocalDeviceProvider->GetDevices();
560     Перебор — for (const FMediaIODevice& LocalDevice : LocalDevices)
562       Если (DeviceFName == LocalDevice.DeviceName)
564         Возвращает false
569     Возвращает true
574 Возвращает false
```

<a id="sym-835999"></a>

## FAvaPlaybackClient::GetMediaOutputIssueSeverity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 577 · function

```
EAvaBroadcastIssueSeverity FAvaPlaybackClient::GetMediaOutputIssueSeverity(const FString & InServerName,const FString & InChannelName,const FGuid & InOutputGuid) const
```

AST · строки 577–588

```
580 Если (const FBroadcastChannelInfo* ChannelInfo = GetChannelInfo(InServerName, InChannelName))
582   Если (const FAvaBroadcastOutputStatus* MediaOutputStatus = ChannelInfo->MediaOutputStatuses.Find(InOutputGuid))
584     Возвращает MediaOutputStatus->MediaIssueSeverity
587 Возвращает EAvaBroadcastIssueSeverity::None
```

<a id="sym-836000"></a>

## FAvaPlaybackClient::GetMediaOutputIssueMessages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Playback/AvaPlaybackClient.cpp, строка 590 · function

```
const TArray<FString> & FAvaPlaybackClient::GetMediaOutputIssueMessages(const FString & InServerName,const FString & InChannelName,const FGuid & InOutputGuid) const
```

Границы Ctags · строки 590–602

```
593 Если (const FBroadcastChannelInfo* ChannelInfo = GetChannelInfo(InServerName, InChannelName))
595   Если (const FAvaBroadcastOutputStatus* MediaOutputStatus = ChannelInfo->MediaOutputStatuses.Find(InOutputGuid))
597     Возвращает MediaOutputStatus->MediaIssueMessages
600 Объявляет — static const TArray<FString> EmptyStringArray;
601 Возвращает EmptyStringArray
```

