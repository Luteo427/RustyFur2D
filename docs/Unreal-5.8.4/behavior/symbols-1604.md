# Записи 1603001–1604000

[По модулям](README.md) · [Предыдущий том](symbols-1603.md) · [Следующий том](symbols-1605.md)

<a id="sym-1603001"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 100 · function

```
FWebJSParam::FWebJSParam(const TMap<K,T> & Value)
```

AST · строки 100–109

```
101 Инициализирует — : Tag(PTYPE_MAP)
103 Записывает в MapValue значение new TMap<FString, FWebJSParam>()
104 Вызывает MapValue->Reserve(Value.Num())
105 Перебор — for(const auto& Pair : Value)
107   Вызывает MapValue->Add(Pair.Key.ToString(), FWebJSParam(Pair.Value))
```

<a id="sym-1603002"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 110 · prototype

```
FWebJSParam::FWebJSParam(const FWebJSParam & Other)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602647)

<a id="sym-1603003"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 111 · prototype

```
FWebJSParam::FWebJSParam(FWebJSParam && Other)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602648)

<a id="sym-1603004"></a>

## FWebJSParam::~FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 112 · prototype

```
FWebJSParam::~FWebJSParam()
```

Реализация для этой записи пока не установлена.

<a id="sym-1603005"></a>

## FWebJSCallbackBase::FWebJSCallbackBase

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 136 · function

```
GENERATED_USTRUCT_BODY () FWebJSCallbackBase::FWebJSCallbackBase()
```

AST · строки 136–137

```
137 Пустое тело функции.
```

<a id="sym-1603006"></a>

## FWebJSCallbackBase::IsValid

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 139 · function

```
bool FWebJSCallbackBase::IsValid() const
```

Возвращает результат ScriptingPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает ScriptingPtr.IsValid()
```

<a id="sym-1603007"></a>

## FWebJSCallbackBase::FWebJSCallbackBase

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 146 · function

```
FWebJSCallbackBase::FWebJSCallbackBase(TSharedPtr<FWebJSScripting> InScripting,const FGuid & InCallbackId)
```

AST · строки 146–149

```
147 Инициализирует — : ScriptingPtr(InScripting) , CallbackId(InCallbackId)
149 Пустое тело функции.
```

<a id="sym-1603008"></a>

## FWebJSCallbackBase::Invoke

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 151 · prototype

```
void FWebJSCallbackBase::Invoke(int32 ArgCount,FWebJSParam Arguments[],bool bIsError=false) const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602649)

<a id="sym-1603009"></a>

## FWebJSFunction::FWebJSFunction

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 171 · function

```
GENERATED_USTRUCT_BODY () FWebJSFunction::FWebJSFunction()
```

AST · строки 171–173

```
172 Инициализирует — : FWebJSCallbackBase()
173 Пустое тело функции.
```

<a id="sym-1603010"></a>

## FWebJSFunction::FWebJSFunction

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 175 · function

```
FWebJSFunction::FWebJSFunction(TSharedPtr<FWebJSScripting> InScripting,const FGuid & InFunctionId)
```

AST · строки 175–177

```
176 Инициализирует — : FWebJSCallbackBase(InScripting, InFunctionId)
177 Пустое тело функции.
```

<a id="sym-1603011"></a>

## FWebJSFunction::operator ()

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 179 · function

```
void FWebJSFunction::operator ()(ArgTypes...Args) const
```

AST · строки 179–183

```
181 Объявляет — FWebJSParam ArgArray[sizeof...(Args)] = {FWebJSParam(Args)...};
182 Вызывает Invoke(sizeof...(Args), ArgArray)
```

<a id="sym-1603012"></a>

## FWebJSResponse::FWebJSResponse

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 201 · function

```
GENERATED_USTRUCT_BODY () FWebJSResponse::FWebJSResponse()
```

AST · строки 201–203

```
202 Инициализирует — : FWebJSCallbackBase()
203 Пустое тело функции.
```

<a id="sym-1603013"></a>

## FWebJSResponse::FWebJSResponse

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 205 · function

```
FWebJSResponse::FWebJSResponse(TSharedPtr<FWebJSScripting> InScripting,const FGuid & InCallbackId)
```

AST · строки 205–207

```
206 Инициализирует — : FWebJSCallbackBase(InScripting, InCallbackId)
207 Пустое тело функции.
```

<a id="sym-1603014"></a>

## FWebJSResponse::Success

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 213 · function

```
void FWebJSResponse::Success() const
```

Передаёт управление Invoke с аргументами 0, nullptr, false. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает Invoke(0, nullptr, false)
```

<a id="sym-1603015"></a>

## FWebJSResponse::Success

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 223 · function

```
void FWebJSResponse::Success(T Arg) const
```

AST · строки 223–227

```
225 Объявляет — FWebJSParam ArgArray[1] = {FWebJSParam(Arg)};
226 Вызывает Invoke(1, ArgArray, false)
```

<a id="sym-1603016"></a>

## FWebJSResponse::Failure

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 234 · function

```
void FWebJSResponse::Failure(T Arg) const
```

AST · строки 234–238

```
236 Объявляет — FWebJSParam ArgArray[1] = {FWebJSParam(Arg)};
237 Вызывает Invoke(1, ArgArray, true)
```

<a id="sym-1603017"></a>

## UWebBrowserTexture::UWebBrowserTexture

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 16 · function

```
UWebBrowserTexture::UWebBrowserTexture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–26

```
17 Инициализирует — : Super(ObjectInitializer) , AddressX(TA_Clamp) , AddressY(TA_Clamp) , ClearColor(FLinearColor::Black) , Size(0)
23 Записывает в SampleQueue значение MakeShared<FWebBrowserTextureSampleQueue, ESPMode::ThreadSafe>()
24 Записывает в WebPlayerGuid значение FGuid::NewGuid()
25 Записывает в NeverStream значение true
```

<a id="sym-1603018"></a>

## UWebBrowserTexture::GetAspectRatio

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 31 · function

```
float UWebBrowserTexture::GetAspectRatio() const
```

AST · строки 31–39

```
33 Если (Dimensions.Y == 0)
35   Возвращает 0.0f
38 Возвращает (float)(Dimensions.X) / Dimensions.Y
```

<a id="sym-1603019"></a>

## UWebBrowserTexture::GetHeight

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 41 · function

```
int32 UWebBrowserTexture::GetHeight() const
```

AST · строки 41–44

```
43 Возвращает Dimensions.Y
```

<a id="sym-1603020"></a>

## UWebBrowserTexture::GetWidth

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 46 · function

```
int32 UWebBrowserTexture::GetWidth() const
```

AST · строки 46–49

```
48 Возвращает Dimensions.X
```

<a id="sym-1603021"></a>

## UWebBrowserTexture::CreateResource

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 54 · function

```
FTextureResource * UWebBrowserTexture::CreateResource()
```

AST · строки 54–57

```
56 Возвращает new FWebBrowserTextureResource(*this, Dimensions, Size)
```

<a id="sym-1603022"></a>

## UWebBrowserTexture::GetMaterialType

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 59 · function

```
EMaterialValueType UWebBrowserTexture::GetMaterialType() const
```

AST · строки 59–62

```
61 Возвращает MCT_TextureExternal
```

<a id="sym-1603023"></a>

## UWebBrowserTexture::GetSurfaceWidth

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 64 · function

```
float UWebBrowserTexture::GetSurfaceWidth() const
```

AST · строки 64–67

```
66 Возвращает Dimensions.X
```

<a id="sym-1603024"></a>

## UWebBrowserTexture::GetSurfaceHeight

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 69 · function

```
float UWebBrowserTexture::GetSurfaceHeight() const
```

AST · строки 69–72

```
71 Возвращает Dimensions.Y
```

<a id="sym-1603025"></a>

## UWebBrowserTexture::GetExternalTextureGuid

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 74 · function

```
FGuid UWebBrowserTexture::GetExternalTextureGuid() const
```

AST · строки 74–77

```
76 Возвращает WebPlayerGuid
```

<a id="sym-1603026"></a>

## UWebBrowserTexture::SetExternalTextureGuid

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 79 · function

```
void UWebBrowserTexture::SetExternalTextureGuid(FGuid guid)
```

Выполняет присваивание WebPlayerGuid из guid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в WebPlayerGuid значение guid
```

<a id="sym-1603027"></a>

## UWebBrowserTexture::BeginDestroy

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 87 · function

```
void UWebBrowserTexture::BeginDestroy()
```

AST · строки 87–92

```
89 Вызывает UnregisterPlayerGuid()
91 Вызывает Super::BeginDestroy()
```

<a id="sym-1603028"></a>

## UWebBrowserTexture::GetDesc

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 94 · function

```
FString UWebBrowserTexture::GetDesc()
```

AST · строки 94–97

```
96 Возвращает FString::Printf(TEXT("%ix%i [%s]"), Dimensions.X, Dimensions.Y, GPixelFormats[PF_B8G8R8A8].Name)
```

<a id="sym-1603029"></a>

## UWebBrowserTexture::GetResourceSizeEx

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 100 · function

```
void UWebBrowserTexture::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 100–104

```
102 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
103 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(Size)
```

<a id="sym-1603030"></a>

## UWebBrowserTexture::TickResource

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 110 · function

```
void UWebBrowserTexture::TickResource(TSharedPtr<FWebBrowserTextureSample,ESPMode::ThreadSafe> Sample)
```

AST · строки 110–138

```
112 Если (GetResource() == nullptr)
114   Завершает вызов без значения
117 Вызывает check(SampleQueue.IsValid())
119 Если (Sample.IsValid())
121   Вызывает SampleQueue.Get()->Enqueue(Sample)
125 Объявляет — FWebBrowserTextureResource::FRenderParams RenderParams;
127 Записывает в RenderParams.ClearColor значение ClearColor
128 Записывает в RenderParams.PlayerGuid значение GetExternalTextureGuid()
129 Записывает в RenderParams.SampleSource значение SampleQueue
132 Объявляет — FWebBrowserTextureResource* ResourceParam = (FWebBrowserTextureResource*)GetResource();
133 Вызывает ENQUEUE_RENDER_COMMAND(UWebBrowserTextureResourceRender)( [ResourceParam, RenderParams](FRHICommandListImmediate& RHICmdList) { ResourceParam->Render(RHICmdList, RenderParams); })
```

<a id="sym-1603031"></a>

## UWebBrowserTexture::TickResource::__anon09eae6680102

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 135 · function

```
UWebBrowserTexture::TickResource::__anon09eae6680102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [ResourceParam, RenderParams]
136 Вызывает ResourceParam->Render(RHICmdList, RenderParams)
```

<a id="sym-1603032"></a>

## UWebBrowserTexture::UnregisterPlayerGuid

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 140 · function

```
void UWebBrowserTexture::UnregisterPlayerGuid()
```

AST · строки 140–153

```
142 Если (!WebPlayerGuid.IsValid())
144   Завершает вызов без значения
147 Объявляет — FGuid PlayerGuid = WebPlayerGuid;
148 Вызывает ENQUEUE_RENDER_COMMAND(UWebBrowserTextureUnregisterPlayerGuid)( [PlayerGuid](FRHICommandListImmediate& RHICmdList) { FExternalTextureRegistry::Get().UnregisterExternalTexture(PlayerGuid); })
```

<a id="sym-1603033"></a>

## UWebBrowserTexture::UnregisterPlayerGuid::__anon09eae6680202

Source/Runtime/WebBrowserTexture/Private/WebBrowserTexture.cpp, строка 150 · function

```
UWebBrowserTexture::UnregisterPlayerGuid::__anon09eae6680202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [PlayerGuid]
151 Вызывает FExternalTextureRegistry::Get().UnregisterExternalTexture(PlayerGuid)
```

<a id="sym-1603034"></a>

## FWebBrowserTextureModule::StartupModule

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureModule.cpp, строка 10 · prototype

```
void FWebBrowserTextureModule::StartupModule()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603037)

Комментарий исходника

```
IModuleInterface Interface
```

<a id="sym-1603035"></a>

## FWebBrowserTextureModule::ShutdownModule

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureModule.cpp, строка 11 · prototype

```
void FWebBrowserTextureModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603038)

<a id="sym-1603036"></a>

## IMPLEMENT_MODULE

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FWebBrowserTextureModule,WebBrowserTexture)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1603037"></a>

## FWebBrowserTextureModule::StartupModule

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureModule.cpp, строка 16 · function

```
void FWebBrowserTextureModule::StartupModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1603038"></a>

## FWebBrowserTextureModule::ShutdownModule

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureModule.cpp, строка 20 · function

```
void FWebBrowserTextureModule::ShutdownModule()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1603039"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogWebBrowserTexture)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1603040"></a>

## FWebBrowserTextureResource::FWebBrowserTextureResource

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 25 · function

```
FWebBrowserTextureResource::FWebBrowserTextureResource(UWebBrowserTexture & InOwner,FIntPoint & InOwnerDim,SIZE_T & InOwnerSize)
```

AST · строки 25–33

```
26 Инициализирует — : Cleared(false) , CurrentClearColor(FLinearColor::Transparent) , Owner(InOwner) , OwnerDim(InOwnerDim) , OwnerSize(InOwnerSize)
32 Вызывает UE_LOGF(LogWebBrowserTexture, VeryVerbose, "FWebBrowserTextureResource:FWebBrowserTextureResource %d %d", OwnerDim.X, OwnerDim.Y)
```

<a id="sym-1603041"></a>

## FWebBrowserTextureResource::Render

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 39 · function

```
void FWebBrowserTextureResource::Render(FRHICommandList & RHICmdList,const FRenderParams & Params)
```

AST · строки 39–82

```
41 Вызывает check(IsInRenderingThread())
43 Объявляет — TSharedPtr<FWebBrowserTextureSampleQueue, ESPMode::ThreadSafe> SampleSource = Params.SampleSource.Pin();
45 Если (SampleSource.IsValid())
48   Объявляет — TSharedPtr<FWebBrowserTextureSample, ESPMode::ThreadSafe> Sample;
49   Объявляет — bool SampleValid = false;
51   Цикл с условием — while (SampleSource->Peek(Sample) && Sample.IsValid())
53     Записывает в SampleValid значение SampleSource->Dequeue(Sample)
56   Если (!SampleValid)
58     Завершает вызов без значения
61   Вызывает check(Sample.IsValid())
64   Вызывает CopySample(RHICmdList, Sample, Params.ClearColor)
66   Если (!GSupportsImageExternal && Params.PlayerGuid.IsValid())
68     Объявляет — FTextureRHIRef VideoTexture = (FTextureRHIRef)Owner.TextureReference.TextureReferenceRHI;
69     Вызывает FExternalTextureRegistry::Get().RegisterExternalTexture(Params.PlayerGuid, VideoTexture, SamplerStateRHI, Sample->GetScaleRotation(), Sample->GetOffset())
72 Иначе
72   Если (!Cleared)
74     Вызывает ClearTexture(RHICmdList, Params.ClearColor)
76     Если (!GSupportsImageExternal && Params.PlayerGuid.IsValid())
78       Объявляет — FTextureRHIRef VideoTexture = (FTextureRHIRef)Owner.TextureReference.TextureReferenceRHI;
79       Вызывает FExternalTextureRegistry::Get().RegisterExternalTexture(Params.PlayerGuid, VideoTexture, SamplerStateRHI, FLinearColor(1.0f, 0.0f, 0.0f, 1.0f), FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
```

<a id="sym-1603042"></a>

## FWebBrowserTextureResource::GetSizeXY

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 88 · function

```
FIntPoint FWebBrowserTextureResource::GetSizeXY() const
```

AST · строки 88–91

```
90 Возвращает FIntPoint(Owner.GetWidth(), Owner.GetHeight())
```

<a id="sym-1603043"></a>

## FWebBrowserTextureResource::GetFriendlyName

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 97 · function

```
FString FWebBrowserTextureResource::GetFriendlyName() const
```

Возвращает результат Owner.GetPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Owner.GetPathName()
```

<a id="sym-1603044"></a>

## FWebBrowserTextureResource::GetSizeX

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 103 · function

```
uint32 FWebBrowserTextureResource::GetSizeX() const
```

Возвращает результат Owner.GetWidth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает Owner.GetWidth()
```

<a id="sym-1603045"></a>

## FWebBrowserTextureResource::GetSizeY

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 109 · function

```
uint32 FWebBrowserTextureResource::GetSizeY() const
```

Возвращает результат Owner.GetHeight без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает Owner.GetHeight()
```

<a id="sym-1603046"></a>

## FWebBrowserTextureResource::InitRHI

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 115 · function

```
void FWebBrowserTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 115–126

```
118 Объявляет — FSamplerStateInitializerRHI SamplerStateInitializer( (ESamplerFilter)UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings()->GetSamplerFilter(&Owner), (Owner.AddressX == TA_Wrap) ? AM_Wrap : ((Owner.AddressX == TA_Clamp) ? AM_Clamp : AM_Mirror), (Owner.AddressY == TA_Wrap) ? AM_Wrap : ((Owner.AddressY == TA_Clamp) ? AM_Clamp : AM_Mirror), AM_Wrap );
125 Записывает в SamplerStateRHI значение RHICreateSamplerState(SamplerStateInitializer)
```

<a id="sym-1603047"></a>

## FWebBrowserTextureResource::ReleaseRHI

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 129 · function

```
void FWebBrowserTextureResource::ReleaseRHI()
```

AST · строки 129–140

```
131 Записывает в Cleared значение false
133 Вызывает InputTarget.SafeRelease()
134 Вызывает OutputTarget.SafeRelease()
135 Вызывает RenderTargetTextureRHI.SafeRelease()
136 Вызывает TextureRHI.SafeRelease()
138 Вызывает RHIClearTextureReference(Owner.TextureReference.TextureReferenceRHI)
139 Записывает в OwnerDim значение FIntPoint::ZeroValue
```

<a id="sym-1603048"></a>

## FWebBrowserTextureResource::ClearTexture

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 146 · function

```
void FWebBrowserTextureResource::ClearTexture(FRHICommandList & RHICmdList,const FLinearColor & ClearColor)
```

AST · строки 146–181

```
148 Вызывает UE_LOGF(LogWebBrowserTexture, VeryVerbose, "FWebBrowserTextureResource:ClearTexture")
150 Объявляет — const ETextureCreateFlags OutputCreateFlags = ETextureCreateFlags::SRGB;
152 Если ((ClearColor != CurrentClearColor) || !OutputTarget.IsValid() || !EnumHasAllFlags(OutputTarget->GetFlags(), OutputCreateFlags))
154   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FWebBrowserTextureResource")) .SetExtent(2, 2) .SetFormat(PF_B8G8R8A8) .SetFlags(OutputCreateFlags | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask) .SetClearValue(FClearValueBinding(ClearColor));
162   Записывает в OutputTarget значение RHICmdList.CreateTexture(Desc)
164   Записывает в CurrentClearColor значение ClearColor
165   Вызывает UpdateResourceSize()
168 Если (RenderTargetTextureRHI != OutputTarget)
170   Вызывает UpdateTextureReference(RHICmdList, OutputTarget)
175 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV))
176 Вызывает ClearRenderTarget(RHICmdList, RenderTargetTextureRHI)
177 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetTextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask))
180 Записывает в Cleared значение true
```

<a id="sym-1603049"></a>

## FWebBrowserTextureResource::CopySample

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 183 · function

```
void FWebBrowserTextureResource::CopySample(FRHICommandListBase & RHICmdList,const TSharedPtr<FWebBrowserTextureSample,ESPMode::ThreadSafe> & Sample,const FLinearColor & ClearColor)
```

AST · строки 183–240

```
185 Объявляет — FRHITexture* SampleTexture = Sample->GetTexture();
186 Объявляет — FRHITexture* SampleTexture2D = (SampleTexture != nullptr) ? SampleTexture->GetTexture2D() : nullptr;
190 Если (SampleTexture2D != nullptr)
192   Вызывает UE_LOGF(LogWebBrowserTexture, VeryVerbose, "FWebBrowserTextureResource:CopySample 1")
194   Если (TextureRHI != SampleTexture2D)
196     Вызывает UE_LOGF(LogWebBrowserTexture, VeryVerbose, "FWebBrowserTextureResource:CopySample 11")
197     Вызывает UpdateTextureReference(RHICmdList, SampleTexture2D)
199     Вызывает OutputTarget.SafeRelease()
200     Вызывает UpdateResourceSize()
203 Иначе
205   Вызывает UE_LOGF(LogWebBrowserTexture, VeryVerbose, "FWebBrowserTextureResource:CopySample 2")
207   Объявляет — const ETextureCreateFlags OutputCreateFlags = TexCreate_SRGB;
208   Объявляет — const FIntPoint SampleDim = Sample->GetDim();
210   Если ((ClearColor != CurrentClearColor) || !OutputTarget.IsValid() || (OutputTarget->GetSizeXY() != SampleDim) || ((OutputTarget->GetFlags() & OutputCreateFlags) != OutputCreateFlags))
212     Вызывает UE_LOGF(LogWebBrowserTexture, VeryVerbose, "FWebBrowserTextureResource:CopySample 1")
214     Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FWebBrowserTextureResource")) .SetExtent(SampleDim) .SetFormat(PF_B8G8R8A8) .SetFlags(OutputCreateFlags | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask) .SetClearValue(FClearValueBinding(ClearColor));
222     Записывает в OutputTarget значение RHICmdList.CreateTexture(Desc)
224     Записывает в CurrentClearColor значение ClearColor
225     Вызывает UpdateResourceSize()
228   Если (RenderTargetTextureRHI != OutputTarget)
230     Вызывает UpdateTextureReference(RHICmdList, OutputTarget)
233   Вызывает UE_LOGF(LogWebBrowserTexture, VeryVerbose, "WebBrowserTextureResource:CopySample: %d x %d", SampleDim.X, SampleDim.Y)
236   Объявляет — FUpdateTextureRegion2D Region(0, 0, 0, 0, SampleDim.X, SampleDim.Y);
237   Вызывает RHICmdList.UpdateTexture2D(RenderTargetTextureRHI.GetReference(), 0, Region, Sample->GetStride(), (uint8*)Sample->GetBuffer())
239 Записывает в Cleared значение false
```

<a id="sym-1603050"></a>

## FWebBrowserTextureResource::UpdateResourceSize

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 243 · function

```
void FWebBrowserTextureResource::UpdateResourceSize()
```

AST · строки 243–260

```
245 Вызывает UE_LOGF(LogWebBrowserTexture, VeryVerbose, "FWebBrowserTextureResource:UpdateResourceSize")
247 Объявляет — SIZE_T ResourceSize = 0;
249 Если (InputTarget.IsValid())
251   Обновляет ResourceSize операцией += с CalcTextureSize(InputTarget->GetSizeX(), InputTarget->GetSizeY(), InputTarget->GetFormat(), 1)
254 Если (OutputTarget.IsValid())
256   Обновляет ResourceSize операцией += с CalcTextureSize(OutputTarget->GetSizeX(), OutputTarget->GetSizeY(), OutputTarget->GetFormat(), 1)
259 Записывает в OwnerSize значение ResourceSize
```

<a id="sym-1603051"></a>

## FWebBrowserTextureResource::UpdateTextureReference

Source/Runtime/WebBrowserTexture/Private/WebBrowserTextureResource.cpp, строка 263 · function

```
void FWebBrowserTextureResource::UpdateTextureReference(FRHICommandListBase & RHICmdList,FRHITexture * NewTexture)
```

AST · строки 263–279

```
265 Записывает в TextureRHI значение NewTexture
266 Записывает в RenderTargetTextureRHI значение NewTexture
268 Вызывает RHICmdList.UpdateTextureReference(Owner.TextureReference.TextureReferenceRHI, NewTexture)
270 Если (RenderTargetTextureRHI != nullptr)
272   Записывает в OwnerDim значение FIntPoint(RenderTargetTextureRHI->GetSizeX(), RenderTargetTextureRHI->GetSizeY())
274 Иначе
276   Записывает в OwnerDim значение FIntPoint::ZeroValue
278 Вызывает UE_LOGF(LogWebBrowserTexture, VeryVerbose, "FWebBrowserTextureResource:UpdateTextureReference: %d x %d", OwnerDim.X, OwnerDim.Y)
```

<a id="sym-1603052"></a>

## UWebBrowserTexture::GetAspectRatio

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 49 · prototype

```
float UWebBrowserTexture::GetAspectRatio() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603018)

Комментарий исходника

```
Gets the current aspect ratio of the texture.

@return Texture aspect ratio.
@see GetHeight, GetWidth
```

<a id="sym-1603053"></a>

## UWebBrowserTexture::GetHeight

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 57 · prototype

```
int32 UWebBrowserTexture::GetHeight() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603019)

Комментарий исходника

```
Gets the current height of the texture.

@return Texture height (in pixels).
@see GetAspectRatio, GetWidth
```

<a id="sym-1603054"></a>

## UWebBrowserTexture::GetWidth

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 65 · prototype

```
int32 UWebBrowserTexture::GetWidth() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603020)

Комментарий исходника

```
Gets the current width of the texture.

@return Texture width (in pixels).
@see GetAspectRatio, GetHeight
```

<a id="sym-1603055"></a>

## UWebBrowserTexture::BeginDestroy

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 69 · prototype

```
void UWebBrowserTexture::BeginDestroy()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603027)

Комментарий исходника

```
~ UTexture interface.
```

<a id="sym-1603056"></a>

## UWebBrowserTexture::CreateResource

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 70 · prototype

```
FTextureResource * UWebBrowserTexture::CreateResource()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603021)

<a id="sym-1603057"></a>

## UWebBrowserTexture::GetMaterialType

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 71 · prototype

```
EMaterialValueType UWebBrowserTexture::GetMaterialType() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603022)

<a id="sym-1603058"></a>

## UWebBrowserTexture::GetSurfaceWidth

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 72 · prototype

```
float UWebBrowserTexture::GetSurfaceWidth() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603023)

<a id="sym-1603059"></a>

## UWebBrowserTexture::GetSurfaceHeight

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 73 · prototype

```
float UWebBrowserTexture::GetSurfaceHeight() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603024)

<a id="sym-1603060"></a>

## UWebBrowserTexture::GetSurfaceDepth

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 74 · function

```
float UWebBrowserTexture::GetSurfaceDepth() const
```

AST · строки 74–74

```
74 Возвращает 0
```

<a id="sym-1603061"></a>

## UWebBrowserTexture::GetSurfaceArraySize

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 75 · function

```
uint32 UWebBrowserTexture::GetSurfaceArraySize() const
```

AST · строки 75–75

```
75 Возвращает 0
```

<a id="sym-1603062"></a>

## UWebBrowserTexture::GetExternalTextureGuid

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 76 · prototype

```
FGuid UWebBrowserTexture::GetExternalTextureGuid() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603025)

<a id="sym-1603063"></a>

## UWebBrowserTexture::GetTextureClass

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 77 · function

```
ETextureClass UWebBrowserTexture::GetTextureClass() const
```

AST · строки 77–77

```
77 Возвращает ETextureClass::Other2DNoSource
```

<a id="sym-1603064"></a>

## UWebBrowserTexture::GetDesc

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 81 · prototype

```
FString UWebBrowserTexture::GetDesc()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603028)

Комментарий исходника

```
~ UObject interface.
```

<a id="sym-1603065"></a>

## UWebBrowserTexture::GetResourceSizeEx

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 82 · prototype

```
void UWebBrowserTexture::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603029)

<a id="sym-1603066"></a>

## UWebBrowserTexture::TickResource

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 84 · prototype

```
void UWebBrowserTexture::TickResource(TSharedPtr<FWebBrowserTextureSample,ESPMode::ThreadSafe> Sample)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603030)

<a id="sym-1603067"></a>

## UWebBrowserTexture::SetExternalTextureGuid

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 86 · prototype

```
void UWebBrowserTexture::SetExternalTextureGuid(FGuid guid)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603026)

<a id="sym-1603068"></a>

## UWebBrowserTexture::UnregisterPlayerGuid

Source/Runtime/WebBrowserTexture/Public/WebBrowserTexture.h, строка 89 · prototype

```
void UWebBrowserTexture::UnregisterPlayerGuid()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603032)

Комментарий исходника

```
Unregister the player's external texture GUID.
```

<a id="sym-1603069"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebBrowserTexture,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1603070"></a>

## FWebBrowserTextureResource::FWebBrowserTextureResource

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 37 · prototype

```
FWebBrowserTextureResource::FWebBrowserTextureResource(UWebBrowserTexture & InOwner,FIntPoint & InOwnerDim,SIZE_T & InOwnerSize)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603040)

Комментарий исходника

```
Creates and initializes a new instance.

@param InOwner The Movie texture object to create a resource for (must not be nullptr).
@param InOwnerDim The initial width and height of the texture.
@param InOwnerSize The initial memory allocated to the texture.
```

<a id="sym-1603071"></a>

## FWebBrowserTextureResource::~FWebBrowserTextureResource

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 40 · function

```
FWebBrowserTextureResource::~FWebBrowserTextureResource()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1603072"></a>

## FWebBrowserTextureResource::Render

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 66 · prototype

```
void FWebBrowserTextureResource::Render(FRHICommandList & RHICmdList,const FRenderParams & Params)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603041)

Комментарий исходника

```
Render the texture resource.

This method is called on the render thread by the WebBrowserTexture that owns this
texture resource to clear or redraw the resource using the given parameters.

@param Params Render parameters.
```

<a id="sym-1603073"></a>

## FWebBrowserTextureResource::GetSizeXY

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 72 · prototype

```
FIntPoint FWebBrowserTextureResource::GetSizeXY() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603042)

<a id="sym-1603074"></a>

## FWebBrowserTextureResource::GetFriendlyName

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 78 · prototype

```
FString FWebBrowserTextureResource::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603043)

<a id="sym-1603075"></a>

## FWebBrowserTextureResource::GetSizeX

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 79 · prototype

```
uint32 FWebBrowserTextureResource::GetSizeX() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603044)

<a id="sym-1603076"></a>

## FWebBrowserTextureResource::GetSizeY

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 80 · prototype

```
uint32 FWebBrowserTextureResource::GetSizeY() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603045)

<a id="sym-1603077"></a>

## FWebBrowserTextureResource::InitRHI

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 81 · prototype

```
void FWebBrowserTextureResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603046)

<a id="sym-1603078"></a>

## FWebBrowserTextureResource::ReleaseRHI

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 82 · prototype

```
void FWebBrowserTextureResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603047)

<a id="sym-1603079"></a>

## FWebBrowserTextureResource::ClearTexture

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 91 · prototype

```
void FWebBrowserTextureResource::ClearTexture(FRHICommandList & RHICmdList,const FLinearColor & ClearColor)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603048)

Комментарий исходника

```
Clear the texture using the given clear color.

@param ClearColor The clear color to use.
```

<a id="sym-1603080"></a>

## FWebBrowserTextureResource::CopySample

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 100 · prototype

```
void FWebBrowserTextureResource::CopySample(FRHICommandListBase & RHICmdList,const TSharedPtr<FWebBrowserTextureSample,ESPMode::ThreadSafe> & Sample,const FLinearColor & ClearColor)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603049)

Комментарий исходника

```
Render the given texture sample by using it as or copying it to the render target.

@param Sample The texture sample to copy.
@param ClearColor The clear color to use for the output texture.
@see ConvertSample
```

<a id="sym-1603081"></a>

## FWebBrowserTextureResource::UpdateResourceSize

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 103 · prototype

```
void FWebBrowserTextureResource::UpdateResourceSize()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603050)

Комментарий исходника

```
Calculates the current resource size and notifies the owner texture.
```

<a id="sym-1603082"></a>

## FWebBrowserTextureResource::UpdateTextureReference

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureResource.h, строка 110 · prototype

```
void FWebBrowserTextureResource::UpdateTextureReference(FRHICommandListBase & RHICmdList,FRHITexture * NewTexture)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603051)

Комментарий исходника

```
Set the owner's texture reference to the given texture.

@param NewTexture The texture to set.
```

<a id="sym-1603083"></a>

## FWebBrowserTextureSample::FWebBrowserTextureSample

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 24 · function

```
FWebBrowserTextureSample::FWebBrowserTextureSample()
```

AST · строки 24–30

```
25 Инициализирует — : Buffer(nullptr) , BufferSize(0) , Dim(FIntPoint::ZeroValue) , ScaleRotation(FLinearColor(1.0f, 0.0f, 0.0f, 1.0f)) , Offset(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
30 Пустое тело функции.
```

<a id="sym-1603084"></a>

## FWebBrowserTextureSample::~FWebBrowserTextureSample

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 33 · function

```
FWebBrowserTextureSample::~FWebBrowserTextureSample()
```

AST · строки 33–39

```
35 Если (BufferSize > 0)
37   Вызывает FMemory::Free(Buffer)
```

<a id="sym-1603085"></a>

## FWebBrowserTextureSample::GetMutableBuffer

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 48 · function

```
void * FWebBrowserTextureSample::GetMutableBuffer()
```

AST · строки 48–51

```
50 Возвращает Buffer
```

<a id="sym-1603086"></a>

## FWebBrowserTextureSample::Initialize

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 60 · function

```
bool FWebBrowserTextureSample::Initialize(const FIntPoint & InDim)
```

AST · строки 60–70

```
62 Если (InDim.GetMin() <= 0)
64   Возвращает false
67 Записывает в Dim значение InDim
69 Возвращает true
```

<a id="sym-1603087"></a>

## FWebBrowserTextureSample::InitializeBuffer

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 79 · function

```
void FWebBrowserTextureSample::InitializeBuffer(void * InBuffer,bool Copy)
```

AST · строки 79–110

```
81 Если (Copy)
83   Объявляет — SIZE_T RequiredBufferSize = Dim.X * Dim.Y * sizeof(int32);
84   Если (BufferSize < RequiredBufferSize)
86     Если (BufferSize == 0)
88       Записывает в Buffer значение FMemory::Malloc(RequiredBufferSize)
90     Иначе
92       Записывает в Buffer значение FMemory::Realloc(Buffer, RequiredBufferSize)
95     Записывает в BufferSize значение RequiredBufferSize
98   Вызывает FMemory::Memcpy(Buffer, InBuffer, RequiredBufferSize)
100 Иначе
102   Если (BufferSize > 0)
104     Вызывает FMemory::Free(Buffer)
105     Записывает в BufferSize значение 0
108   Записывает в Buffer значение InBuffer
```

<a id="sym-1603088"></a>

## FWebBrowserTextureSample::InitializeBufferForCopy

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 118 · function

```
int32 FWebBrowserTextureSample::InitializeBufferForCopy()
```

AST · строки 118–135

```
120 Объявляет — SIZE_T RequiredBufferSize = Dim.X * Dim.Y * sizeof(int32);
121 Если (BufferSize < RequiredBufferSize)
123   Если (BufferSize == 0)
125     Записывает в Buffer значение FMemory::Malloc(RequiredBufferSize)
127   Иначе
129     Записывает в Buffer значение FMemory::Realloc(Buffer, RequiredBufferSize)
132   Записывает в BufferSize значение RequiredBufferSize
134 Возвращает BufferSize
```

<a id="sym-1603089"></a>

## FWebBrowserTextureSample::InitializeTexture

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 145 · function

```
FRHITexture * FWebBrowserTextureSample::InitializeTexture(FRHICommandListBase & RHICmdList)
```

AST · строки 145–164

```
147 Вызывает check(IsInRenderingThread())
149 Если (Texture.IsValid() && (Texture->GetSizeXY() == Dim))
151   Возвращает Texture
154 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FWebBrowserTextureSample")) .SetExtent(Dim) .SetFormat(PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::SRGB | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask);
161 Записывает в Texture значение RHICmdList.CreateTexture(Desc)
163 Возвращает Texture
```

<a id="sym-1603090"></a>

## FWebBrowserTextureSample::SetScaleRotationOffset

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 172 · function

```
void FWebBrowserTextureSample::SetScaleRotationOffset(FVector4 & InScaleRotation,FVector4 & InOffset)
```

AST · строки 172–176

```
174 Записывает в ScaleRotation значение FLinearColor(InScaleRotation.X, InScaleRotation.Y, InScaleRotation.Z, InScaleRotation.W)
175 Записывает в Offset значение FLinearColor(InOffset.X, InOffset.Y, InOffset.Z, InOffset.W)
```

<a id="sym-1603091"></a>

## FWebBrowserTextureSample::GetBuffer

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 182 · function

```
const void * FWebBrowserTextureSample::GetBuffer()
```

AST · строки 182–185

```
184 Возвращает Buffer
```

<a id="sym-1603092"></a>

## FWebBrowserTextureSample::GetDim

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 187 · function

```
FIntPoint FWebBrowserTextureSample::GetDim() const
```

AST · строки 187–190

```
189 Возвращает Dim
```

<a id="sym-1603093"></a>

## FWebBrowserTextureSample::GetStride

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 192 · function

```
uint32 FWebBrowserTextureSample::GetStride() const
```

AST · строки 192–195

```
194 Возвращает Dim.X * sizeof(int32)
```

<a id="sym-1603094"></a>

## FWebBrowserTextureSample::GetTexture

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 199 · function

```
FRHITexture * FWebBrowserTextureSample::GetTexture() const
```

Возвращает результат Texture.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает Texture.GetReference()
```

<a id="sym-1603095"></a>

## FWebBrowserTextureSample::GetScaleRotation

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 206 · function

```
FLinearColor FWebBrowserTextureSample::GetScaleRotation() const
```

AST · строки 206–209

```
208 Возвращает ScaleRotation
```

<a id="sym-1603096"></a>

## FWebBrowserTextureSample::GetOffset

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 211 · function

```
FLinearColor FWebBrowserTextureSample::GetOffset() const
```

AST · строки 211–214

```
213 Возвращает Offset
```

<a id="sym-1603097"></a>

## FWebBrowserTextureSampleQueue::FWebBrowserTextureSampleQueue

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 247 · function

```
FWebBrowserTextureSampleQueue::FWebBrowserTextureSampleQueue()
```

AST · строки 247–250

```
248 Инициализирует — : NumSamples(0) , PendingFlushes(0)
250 Пустое тело функции.
```

<a id="sym-1603098"></a>

## FWebBrowserTextureSampleQueue::~FWebBrowserTextureSampleQueue

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 253 · function

```
FWebBrowserTextureSampleQueue::~FWebBrowserTextureSampleQueue()
```

AST · строки 253–253

```
253 Пустое тело функции.
```

<a id="sym-1603099"></a>

## FWebBrowserTextureSampleQueue::Num

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 263 · function

```
int32 FWebBrowserTextureSampleQueue::Num() const
```

AST · строки 263–266

```
265 Возвращает NumSamples
```

<a id="sym-1603100"></a>

## FWebBrowserTextureSampleQueue::Dequeue

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 272 · function

```
bool FWebBrowserTextureSampleQueue::Dequeue(TSharedPtr<FWebBrowserTextureSample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 272–296

```
274 Вызывает DoPendingFlushes()
276 Объявляет — TSharedPtr<FWebBrowserTextureSample, ESPMode::ThreadSafe> Sample;
278 Если (!Samples.Peek(Sample))
280   Возвращает false
283 Если (!Sample.IsValid())
285   Возвращает false
288 Вызывает Samples.Pop()
290 Вызывает FPlatformAtomics::InterlockedDecrement(&NumSamples)
291 Вызывает check(NumSamples >= 0)
293 Записывает в OutSample значение Sample
295 Возвращает true
```

<a id="sym-1603101"></a>

## FWebBrowserTextureSampleQueue::Peek

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 298 · function

```
bool FWebBrowserTextureSampleQueue::Peek(TSharedPtr<FWebBrowserTextureSample,ESPMode::ThreadSafe> & OutSample)
```

AST · строки 298–317

```
300 Вызывает DoPendingFlushes()
302 Объявляет — TSharedPtr<FWebBrowserTextureSample, ESPMode::ThreadSafe> Sample;
304 Если (!Samples.Peek(Sample))
306   Возвращает false
309 Если (!Sample.IsValid())
311   Возвращает false
314 Записывает в OutSample значение Sample
316 Возвращает true
```

<a id="sym-1603102"></a>

## FWebBrowserTextureSampleQueue::Pop

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 319 · function

```
bool FWebBrowserTextureSampleQueue::Pop()
```

AST · строки 319–339

```
321 Объявляет — TSharedPtr<FWebBrowserTextureSample, ESPMode::ThreadSafe> Sample;
323 Если (!Samples.Peek(Sample))
325   Возвращает false
328 Если (!Sample.IsValid())
330   Возвращает false
333 Вызывает Samples.Pop()
335 Вызывает FPlatformAtomics::InterlockedDecrement(&NumSamples)
336 Вызывает check(NumSamples >= 0)
338 Возвращает true
```

<a id="sym-1603103"></a>

## FWebBrowserTextureSampleQueue::Enqueue

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 345 · function

```
bool FWebBrowserTextureSampleQueue::Enqueue(const TSharedPtr<FWebBrowserTextureSample,ESPMode::ThreadSafe> & Sample)
```

AST · строки 345–363

```
347 Если (Sample.IsValid())
349   Вызывает FPlatformAtomics::InterlockedIncrement(&NumSamples)
352 Если (!Samples.Enqueue(Sample))
354   Если (Sample.IsValid())
356     Вызывает FPlatformAtomics::InterlockedDecrement(&NumSamples)
359   Возвращает false
362 Возвращает true
```

<a id="sym-1603104"></a>

## FWebBrowserTextureSampleQueue::RequestFlush

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 365 · function

```
void FWebBrowserTextureSampleQueue::RequestFlush()
```

AST · строки 365–369

```
367 Вызывает Samples.Enqueue(nullptr)
368 Вызывает FPlatformAtomics::InterlockedIncrement(&PendingFlushes)
```

<a id="sym-1603105"></a>

## FWebBrowserTextureSampleQueue::DoPendingFlushes

Source/Runtime/WebBrowserTexture/Public/WebBrowserTextureSample.h, строка 374 · function

```
void FWebBrowserTextureSampleQueue::DoPendingFlushes()
```

AST · строки 374–390

```
376 Объявляет — TSharedPtr<FWebBrowserTextureSample, ESPMode::ThreadSafe> Sample;
378 Цикл с условием — while ((PendingFlushes > 0) && Samples.Dequeue(Sample))
380   Если (Sample.IsValid())
382     Вызывает FPlatformAtomics::InterlockedDecrement(&NumSamples)
383     Вызывает check(NumSamples >= 0)
385   Иначе
387     Вызывает FPlatformAtomics::InterlockedDecrement(&PendingFlushes)
```

<a id="sym-1603106"></a>

## SCarouselNavigationBar::GetItemCount

Source/Runtime/WidgetCarousel/Private/SCarouselNavigationBar.cpp, строка 13 · function

```
int32 SCarouselNavigationBar::GetItemCount()
```

AST · строки 13–16

```
15 Возвращает ItemCount
```

<a id="sym-1603107"></a>

## SCarouselNavigationBar::SetItemCount

Source/Runtime/WidgetCarousel/Private/SCarouselNavigationBar.cpp, строка 18 · function

```
void SCarouselNavigationBar::SetItemCount(int32 InItemCount)
```

AST · строки 18–22

```
20 Записывает в ItemCount значение InItemCount
21 Вызывает BuildScrollBar()
```

<a id="sym-1603108"></a>

## SCarouselNavigationBar::Construct

Source/Runtime/WidgetCarousel/Private/SCarouselNavigationBar.cpp, строка 24 · function

```
void SCarouselNavigationBar::Construct(const FArguments & InArgs)
```

AST · строки 24–59

```
26 Записывает в Style значение InArgs._Style
27 Записывает в OnSelectedIndexChanged значение InArgs._OnSelectedIndexChanged
28 Записывает в ItemCount значение InArgs._ItemCount
29 Записывает в CurrentItemIndex значение InArgs._CurrentItemIndex
30 Записывает в CurrentSlideAmount значение InArgs._CurrentSlideAmount
32 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SFxWidget) .IgnoreClipping(false) .VisualOffset(this, &SCarouselNavigationBar::GetPlaceHolderPosition) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SImage) .Image(&Style->HighlightBrush) ] ] ] + SOverlay::Slot() [ SAssignNew(WidgetScrollBox, SHorizontalBox) ] ]
58 Вызывает BuildScrollBar()
```

<a id="sym-1603109"></a>

## SCarouselNavigationBar::BuildScrollBar

Source/Runtime/WidgetCarousel/Private/SCarouselNavigationBar.cpp, строка 61 · function

```
void SCarouselNavigationBar::BuildScrollBar()
```

AST · строки 61–96

```
64 Вызывает WidgetScrollBox->ClearChildren()
66 Если (ItemCount > 1)
68   Цикл — for (int32 Index = 0; Index < ItemCount; Index++)
70     Объявляет — const FButtonStyle* ButtonStyle;
71     Если (Index == 0)
73       Записывает в ButtonStyle значение &Style->LeftButtonStyle
75     Иначе
75       Если (Index == ItemCount - 1)
77         Записывает в ButtonStyle значение &Style->RightButtonStyle
79       Иначе
81         Записывает в ButtonStyle значение &Style->CenterButtonStyle
84     Операция — WidgetScrollBox->AddSlot() .Padding(0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(ButtonStyle) .OnClicked(this, &SCarouselNavigationBar::HandleItemButtonClicked, Index) .Cursor(EMouseCursor::Hand) ]
```

<a id="sym-1603110"></a>

## SCarouselNavigationBar::HandleItemButtonClicked

Source/Runtime/WidgetCarousel/Private/SCarouselNavigationBar.cpp, строка 98 · function

```
FReply SCarouselNavigationBar::HandleItemButtonClicked(int32 ItemIndex)
```

AST · строки 98–103

```
100 Вызывает OnSelectedIndexChanged.ExecuteIfBound(ItemIndex)
101 Вызывает BuildScrollBar()
102 Возвращает FReply::Handled()
```

<a id="sym-1603111"></a>

## SCarouselNavigationBar::GetPlaceHolderPosition

Source/Runtime/WidgetCarousel/Private/SCarouselNavigationBar.cpp, строка 105 · function

```
FVector2D SCarouselNavigationBar::GetPlaceHolderPosition() const
```

AST · строки 105–113

```
107 Объявляет — float WidgetSize = 1.f / (float)ItemCount;
109 Объявляет — float NewPos = CurrentItemIndex.Get() * WidgetSize;
110 Обновляет NewPos операцией -= с CurrentSlideAmount.Get() * WidgetSize
112 Возвращает FVector2D(NewPos, 0.f)
```

<a id="sym-1603112"></a>

## FWidgetCarouselModule::StartupModule

Source/Runtime/WidgetCarousel/Private/WidgetCarouselModule.cpp, строка 6 · function

```
void FWidgetCarouselModule::StartupModule()
```

AST · строки 6–9

```
7 Пустое тело функции.
```

<a id="sym-1603113"></a>

## FWidgetCarouselModule::ShutdownModule

Source/Runtime/WidgetCarousel/Private/WidgetCarouselModule.cpp, строка 11 · function

```
void FWidgetCarouselModule::ShutdownModule()
```

AST · строки 11–14

```
12 Пустое тело функции.
```

<a id="sym-1603114"></a>

## IMPLEMENT_MODULE

Source/Runtime/WidgetCarousel/Private/WidgetCarouselModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FWidgetCarouselModule,WidgetCarousel)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1603115"></a>

## FWidgetCarouselNavigationButtonStyle::FWidgetCarouselNavigationButtonStyle

Source/Runtime/WidgetCarousel/Private/WidgetCarouselStyle.cpp, строка 15 · function

```
FWidgetCarouselNavigationButtonStyle::FWidgetCarouselNavigationButtonStyle()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1603116"></a>

## FWidgetCarouselNavigationButtonStyle::GetDefault

Source/Runtime/WidgetCarousel/Private/WidgetCarouselStyle.cpp, строка 21 · function

```
const FWidgetCarouselNavigationButtonStyle & FWidgetCarouselNavigationButtonStyle::GetDefault()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static FWidgetCarouselNavigationButtonStyle Default;
24 Возвращает Default
```

<a id="sym-1603117"></a>

## FWidgetCarouselNavigationButtonStyle::GetResources

Source/Runtime/WidgetCarousel/Private/WidgetCarouselStyle.cpp, строка 27 · function

```
void FWidgetCarouselNavigationButtonStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 27–32

```
29 Вызывает OutBrushes.Add(&NavigationButtonLeftImage)
30 Вызывает OutBrushes.Add(&NavigationButtonRightImage)
31 Вызывает InnerButtonStyle.GetResources(OutBrushes)
```

<a id="sym-1603118"></a>

## FWidgetCarouselNavigationBarStyle::FWidgetCarouselNavigationBarStyle

Source/Runtime/WidgetCarousel/Private/WidgetCarouselStyle.cpp, строка 37 · function

```
FWidgetCarouselNavigationBarStyle::FWidgetCarouselNavigationBarStyle()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1603119"></a>

## FWidgetCarouselNavigationBarStyle::GetDefault

Source/Runtime/WidgetCarousel/Private/WidgetCarouselStyle.cpp, строка 43 · function

```
const FWidgetCarouselNavigationBarStyle & FWidgetCarouselNavigationBarStyle::GetDefault()
```

Границы Ctags · строки 43–47

```
45 Объявляет — static FWidgetCarouselNavigationBarStyle Default;
46 Возвращает Default
```

<a id="sym-1603120"></a>

## FWidgetCarouselNavigationBarStyle::GetResources

Source/Runtime/WidgetCarousel/Private/WidgetCarouselStyle.cpp, строка 49 · function

```
void FWidgetCarouselNavigationBarStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 49–55

```
51 Вызывает OutBrushes.Add(&HighlightBrush)
52 Вызывает LeftButtonStyle.GetResources(OutBrushes)
53 Вызывает CenterButtonStyle.GetResources(OutBrushes)
54 Вызывает RightButtonStyle.GetResources(OutBrushes)
```

<a id="sym-1603121"></a>

## FWidgetCarouselModuleStyle::Initialize

Source/Runtime/WidgetCarousel/Private/WidgetCarouselStyle.cpp, строка 62 · function

```
void FWidgetCarouselModuleStyle::Initialize()
```

AST · строки 62–69

```
64 Если ( !WidgetCarouselStyleInstance.IsValid() )
66   Записывает в WidgetCarouselStyleInstance значение Create()
67   Вызывает FSlateStyleRegistry::RegisterSlateStyle( *WidgetCarouselStyleInstance )
```

<a id="sym-1603122"></a>

## FWidgetCarouselModuleStyle::Shutdown

Source/Runtime/WidgetCarousel/Private/WidgetCarouselStyle.cpp, строка 71 · function

```
void FWidgetCarouselModuleStyle::Shutdown()
```

AST · строки 71–76

```
73 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *WidgetCarouselStyleInstance )
74 Вызывает ensure( WidgetCarouselStyleInstance.IsUnique() )
75 Вызывает WidgetCarouselStyleInstance.Reset()
```

<a id="sym-1603123"></a>

## FWidgetCarouselModuleStyle::GetStyleSetName

Source/Runtime/WidgetCarousel/Private/WidgetCarouselStyle.cpp, строка 78 · function

```
FName FWidgetCarouselModuleStyle::GetStyleSetName()
```

AST · строки 78–82

```
80 Объявляет — static FName StyleSetName("WidgetCarousel");
81 Возвращает StyleSetName
```

<a id="sym-1603124"></a>

## FWidgetCarouselModuleStyle::Create

Source/Runtime/WidgetCarousel/Private/WidgetCarouselStyle.cpp, строка 84 · function

```
TSharedRef<FSlateStyleSet> FWidgetCarouselModuleStyle::Create()
```

AST · строки 84–123

```
86 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("WidgetCarouselStyle"));
87 Вызывает Style->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate/WidgetCarousel"))
89 Объявляет — const FButtonStyle DefaultButton = FButtonStyle() .SetNormalPadding(0) .SetPressedPadding(0);
93 Объявляет — FLinearColor PrimaryCallToActionColor = FLinearColor(1.0f, 0.7372f, 0.05637f);
94 Объявляет — FLinearColor PrimaryCallToActionColorHovered = FLinearColor(1.0f, 0.83553f, 0.28445f);
95 Объявляет — FLinearColor PrimaryCallToActionColorPressed = FLinearColor(1.0f, 0.66612f, 0.0012f);
97 Вызывает Style->Set("CarouselNavigationButton", FWidgetCarouselNavigationButtonStyle() .SetInnerButtonStyle(FButtonStyle(DefaultButton) .SetNormal(BOX_BRUSH("WhiteBox_7px_CornerRadius", FVector2D(17, 17), FMargin(0.5), PrimaryCallToActionColor)) .SetPressed(BOX_BRUSH("WhiteBox_7px_CornerRadius", FVector2D(17, 17), FMargin(0.5), PrimaryCallToActionColorPressed)) .SetHovered(BOX_BRUSH("WhiteBox_7px_CornerRadius", FVector2D(17, 17), FMargin(0.5), PrimaryCallToActionColorHovered))) .SetNavigationButtonLeftImage(IMAGE_BRUSH("Arrow-Left", FVector2D(25.0f, 42.0f))) .SetNavigationButtonRightImage(IMAGE_BRUSH("Arrow-Right", FVector2D(25.0f, 42.0f))))
105 Вызывает Style->Set("CarouselNavigationBar", FWidgetCarouselNavigationBarStyle() .SetHighlightBrush(IMAGE_BRUSH("CarouselNavMarker", FVector2D(80.0f, 20.0f), PrimaryCallToActionColor)) .SetLeftButtonStyle(FButtonStyle(DefaultButton) .SetNormal(IMAGE_BRUSH("CarouselNavLeft", FVector2D(80.0f, 20.0f), FLinearColor::White)) .SetHovered(IMAGE_BRUSH("CarouselNavLeft", FVector2D(80.0f, 20.0f), PrimaryCallToActionColor)) .SetPressed(IMAGE_BRUSH("CarouselNavLeft", FVector2D(80.0f, 20.0f), PrimaryCallToActionColorPressed))) .SetCenterButtonStyle(FButtonStyle() .SetNormal(IMAGE_BRUSH("CarouselNavCenter", FVector2D(80.0f, 20.0f), FLinearColor::White)) .SetHovered(IMAGE_BRUSH("CarouselNavCenter", FVector2D(80.0f, 20.0f), PrimaryCallToActionColor)) .SetPressed(IMAGE_BRUSH("CarouselNavCenter", FVector2D(80.0f, 20.0f), PrimaryCallToActionColorPressed))) .SetRightButtonStyle(FButtonStyle() .SetNormal(IMAGE_BRUSH("CarouselNavRight", FVector2D(80.0f, 20.0f), FLinearColor::White)) .SetHovered(IMAGE_BRUSH("CarouselNavRight", FVector2D(80.0f, 20.0f), PrimaryCallToActionColor)) .SetPressed(IMAGE_BRUSH("CarouselNavRight", FVector2D(80.0f, 20.0f), PrimaryCallToActionColorPressed))))
120 Вызывает Style->Set("WidgetBackground", new FSlateColorBrush(FLinearColor(0, 0, 0, 0.6f)))
122 Возвращает Style
```

<a id="sym-1603125"></a>

## FWidgetCarouselModuleStyle::ReloadTextures

Source/Runtime/WidgetCarousel/Private/WidgetCarouselStyle.cpp, строка 125 · function

```
void FWidgetCarouselModuleStyle::ReloadTextures()
```

AST · строки 125–128

```
127 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-1603126"></a>

## FWidgetCarouselModuleStyle::Get

Source/Runtime/WidgetCarousel/Private/WidgetCarouselStyle.cpp, строка 130 · function

```
const ISlateStyle & FWidgetCarouselModuleStyle::Get()
```

Границы Ctags · строки 130–133

```
132 Возвращает *WidgetCarouselStyleInstance
```

<a id="sym-1603127"></a>

## SCarouselNavigationBar::SLATE_BEGIN_ARGS

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationBar.h, строка 24 · function

```
SCarouselNavigationBar::SLATE_BEGIN_ARGS(SCarouselNavigationBar)
```

AST · строки 24–31

```
25 Инициализирует — : _Style() , _OnSelectedIndexChanged() , _ItemCount(0) , _CurrentItemIndex(0) , _CurrentSlideAmount(0.0f)
31 Пустое тело функции.
```

<a id="sym-1603128"></a>

## SCarouselNavigationBar::SLATE_STYLE_ARGUMENT

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationBar.h, строка 33 · prototype

```
SCarouselNavigationBar::SLATE_STYLE_ARGUMENT(FWidgetCarouselNavigationBarStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-1603129"></a>

## SCarouselNavigationBar::SetItemCount

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationBar.h, строка 51 · prototype

```
void SCarouselNavigationBar::SetItemCount(int32 InItemCount)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603107)

<a id="sym-1603130"></a>

## SCarouselNavigationBar::Construct

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationBar.h, строка 53 · prototype

```
void SCarouselNavigationBar::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603108)

<a id="sym-1603131"></a>

## SCarouselNavigationBar::BuildScrollBar

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationBar.h, строка 56 · prototype

```
void SCarouselNavigationBar::BuildScrollBar()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603109)

<a id="sym-1603132"></a>

## SCarouselNavigationBar::HandleItemButtonClicked

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationBar.h, строка 58 · prototype

```
FReply SCarouselNavigationBar::HandleItemButtonClicked(int32 ItemIndex)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603110)

<a id="sym-1603133"></a>

## SCarouselNavigationBar::GetPlaceHolderPosition

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationBar.h, строка 60 · prototype

```
FVector2D SCarouselNavigationBar::GetPlaceHolderPosition() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603111)

<a id="sym-1603134"></a>

## SCarouselNavigationButton::SPeekBorder::SLATE_BEGIN_ARGS

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationButton.h, строка 40 · function

```
SCarouselNavigationButton::SPeekBorder::SLATE_BEGIN_ARGS(SPeekBorder)
```

AST · строки 40–46

```
41 Инициализирует — : _OnBeginPeek() , _OnEndPeek() , _HAlign(HAlign_Fill) , _VAlign(VAlign_Fill) , _Padding(FMargin(0))
46 Пустое тело функции.
```

<a id="sym-1603135"></a>

## SCarouselNavigationButton::SPeekBorder::SLATE_EVENT

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationButton.h, строка 48 · function

```
SCarouselNavigationButton::SPeekBorder::SLATE_EVENT(FOnBeginPeek,OnBeginPeek)
```

Границы Ctags · строки 48–72

```
61 Записывает в OnBeginPeek значение InArgs._OnBeginPeek
62 Записывает в OnEndPeek значение InArgs._OnEndPeek
64 Вызывает SBorder::Construct(SBorder::FArguments() .HAlign(InArgs._HAlign) .VAlign(InArgs._VAlign) .Padding(InArgs._Padding) .BorderImage(FStyleDefaults::GetNoBrush()) [ InArgs._Content.Widget ])
```

<a id="sym-1603136"></a>

## SCarouselNavigationButton::SPeekBorder::OnMouseEnter

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationButton.h, строка 74 · function

```
void SCarouselNavigationButton::SPeekBorder::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 74–84

```
76 Если (FPlatformApplicationMisc::IsThisApplicationForeground())
78   Если (OnBeginPeek.IsBound() == true)
80     Вызывает OnBeginPeek.Execute()
83 Вызывает SBorder::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1603137"></a>

## SCarouselNavigationButton::SPeekBorder::OnMouseLeave

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationButton.h, строка 86 · function

```
void SCarouselNavigationButton::SPeekBorder::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 86–96

```
88 Если (FPlatformApplicationMisc::IsThisApplicationForeground())
90   Если (OnEndPeek.IsBound() == true)
92     Вызывает OnEndPeek.Execute()
95 Вызывает SBorder::OnMouseLeave(MouseEvent)
```

<a id="sym-1603138"></a>

## SCarouselNavigationButton::SLATE_BEGIN_ARGS

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationButton.h, строка 112 · function

```
SCarouselNavigationButton::SLATE_BEGIN_ARGS(SCarouselNavigationButton)
```

AST · строки 112–114

```
113 Инициализирует — : _Style()
114 Пустое тело функции.
```

<a id="sym-1603139"></a>

## SCarouselNavigationButton::SLATE_STYLE_ARGUMENT

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationButton.h, строка 116 · function

```
SCarouselNavigationButton::SLATE_STYLE_ARGUMENT(FWidgetCarouselNavigationButtonStyle,Style)
```

Границы Ctags · строки 116–192

```
132 Записывает в ImageTransparency значение 0.f
133 Записывает в Style значение InArgs._Style
135 Операция — ChildSlot [ SNew(SBox) .WidthOverride(150.0f) [ SNew(SPeekBorder) .OnBeginPeek(InArgs._OnBeginPeek) .OnEndPeek(InArgs._OnEndPeek) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) .Visibility(InArgs._Direction == ENavigationButtonDirection::Left ? EVisibility::Collapsed : EVisibility::Visible) ] +SHorizontalBox::Slot() .HAlign(InArgs._Direction == ENavigationButtonDirection::Left ? HAlign_Left : HAlign_Right) .AutoWidth() [ SAssignNew(HiddenButton, SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(InArgs._ToolTipText) .OnClicked(InArgs._OnClicked) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .Cursor(EMouseCursor::Hand) [ SAssignNew(VisibleButton, SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(InArgs._ToolTipText) .OnClicked(InArgs._OnClicked) .ButtonStyle(&Style->InnerButtonStyle) .ContentPadding(FMargin(15, 30)) .ButtonColorAndOpacity(this, &SCarouselNavigationButton::GetButtonColor) .Cursor(EMouseCursor::Hand) [ SNew(SBox) .HeightOverride(42.0f) .WidthOverride(25.0f) [ SNew(SImage) .Image(InArgs._Direction == ENavigationButtonDirection::Left ? &Style->NavigationButtonLeftImage : &Style->NavigationButtonRightImage) .ColorAndOpacity(this, &SCarouselNavigationButton::GetButtonImageColor) ] ] ] ] + SHorizontalBox::Slot() [ SNew(SSpacer) .Visibility(InArgs._Direction == ENavigationButtonDirection::Left ? EVisibility::Visible : EVisibility::Collapsed) ] ] ] ]
```

<a id="sym-1603140"></a>

## SCarouselNavigationButton::GetButtonColor

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationButton.h, строка 196 · function

```
FSlateColor SCarouselNavigationButton::GetButtonColor() const
```

AST · строки 196–213

```
198 Если (HiddenButton->IsHovered())
200   Если (!VisibleButton->IsHovered())
202     Объявляет — FLinearColor Color = FLinearColor::White;
203     Записывает в Color.A значение ImageTransparency
204     Возвращает Color
206   Иначе
208     Возвращает FLinearColor::White
212 Возвращает FLinearColor(0.0f, 0.0f, 0.0f, ImageTransparency * 0.5f)
```

<a id="sym-1603141"></a>

## SCarouselNavigationButton::GetButtonImageColor

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationButton.h, строка 215 · function

```
FSlateColor SCarouselNavigationButton::GetButtonImageColor() const
```

AST · строки 215–228

```
217 Если (HiddenButton->IsHovered() || VisibleButton->IsHovered())
219   Если (!VisibleButton->IsHovered())
221     Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
224   Возвращает FLinearColor(0.0f, 0.0f, 0.0f, ImageTransparency)
227 Возвращает FLinearColor(1.0f, 1.0f, 1.0f, ImageTransparency)
```

<a id="sym-1603142"></a>

## SCarouselNavigationButton::Tick

Source/Runtime/WidgetCarousel/Public/SCarouselNavigationButton.h, строка 230 · function

```
void SCarouselNavigationButton::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 230–260

```
234 Объявляет — static const float BlendSpeed = 2.0f;
236 Объявляет — float DesiredBlendSpeed = BlendSpeed * InDeltaTime;
238 Если (IsHovered())
240   Если (ImageTransparency != 1.f && FPlatformApplicationMisc::IsThisApplicationForeground())
242     Записывает в ImageTransparency значение FMath::Min<float>(ImageTransparency + DesiredBlendSpeed, 1.f)
244   Иначе
246     Записывает в ImageTransparency значение 1.f
249 Иначе
251   Если (ImageTransparency != 0.f && FPlatformApplicationMisc::IsThisApplicationForeground())
253     Записывает в ImageTransparency значение FMath::Max<float>(ImageTransparency - DesiredBlendSpeed, 0.f)
255   Иначе
257     Записывает в ImageTransparency значение 0.f
```

<a id="sym-1603143"></a>

## FCarouselDisplayItem::FCarouselDisplayItem

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 40 · function

```
FCarouselDisplayItem::FCarouselDisplayItem()
```

AST · строки 40–65

```
41 Инициализирует — : OpacityValue( 0.f ) , SlideValue( 0.f ) , DesiredOpacityValue( 0.f ) , SlideValueLeftLimit( -1.0f ) , SlideValueRightLimit( 1.0f ) , PeakValueLeftLimit(-0.05f) , PeakValueRightLimit(0.05f) , OptimalSlideValue( 0.0f ) , DesiredSlideValue( 0.f ) , bTransition( false ) , bPeak(false) , bFade( false ) , MoveSpeed( 5.0f ) , PeakSpeed(.2f) , PeakDistance(0.05f) , FadeRate( 2.0f ) , Visibility(EVisibility::Visible)
60 Записывает в FXWidget значение SNew(SFxWidget) .IgnoreClipping(false)
63 Записывает в SlideInCurve значение FCurveSequence()
64 Вызывает SlideInCurve.AddCurve(0.1f, 0.5f)
```

<a id="sym-1603144"></a>

## FCarouselDisplayItem::ScrollIn

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 71 · function

```
void FCarouselDisplayItem::ScrollIn(EWidgetCarouselScrollDirection::Type ScrollDirection)
```

AST · строки 71–78

```
73 Записывает в bTransition значение true
74 Записывает в bPeak значение false
75 Записывает в bFade значение FadeRate != 0
76 Записывает в DesiredSlideValue значение OptimalSlideValue
77 Записывает в DesiredOpacityValue значение 1.0f
```

<a id="sym-1603145"></a>

## FCarouselDisplayItem::PeakIn

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 84 · function

```
void FCarouselDisplayItem::PeakIn(EWidgetCarouselScrollDirection::Type ScrollDirection)
```

AST · строки 84–112

```
86 Если (!bTransition)
88   Вызывает SlideInCurve.JumpToEnd()
89   Вызывает SlideInCurve.PlayReverse(FXWidget.ToSharedRef())
90   Записывает в bPeak значение true
91   Записывает в bFade значение FadeRate != 0
92   Выбор ветви — switch (ScrollDirection)
94     Ветка EWidgetCarouselScrollDirection::Carousel_Left
96       Записывает в DesiredSlideValue значение PeakValueLeftLimit
98       Выходит из ближайшего цикла или switch — break;
99     Ветка EWidgetCarouselScrollDirection::Carousel_Right
101       Записывает в DesiredSlideValue значение PeakValueRightLimit
103       Выходит из ближайшего цикла или switch — break;
104     Ветка EWidgetCarouselScrollDirection::Carousel_Center
106       Записывает в DesiredSlideValue значение OptimalSlideValue
108       Выходит из ближайшего цикла или switch — break;
110   Записывает в DesiredOpacityValue значение 0.0f
```

<a id="sym-1603146"></a>

## FCarouselDisplayItem::Tick

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 118 · function

```
void FCarouselDisplayItem::Tick(float DeltaTime)
```

AST · строки 118–136

```
120 Если ( bTransition )
122   Записывает в bTransition значение BlendWidget(DeltaTime, DesiredSlideValue, MoveSpeed, SlideValue)
123   Вызывает SetSlide( SlideValue )
125 Иначе
125   Если ( bPeak )
127     Записывает в bPeak значение BlendWidget(DeltaTime, DesiredSlideValue, PeakSpeed, SlideValue)
128     Вызывает SetSlide(SlideValue)
131 Если ( bFade )
133   Записывает в bFade значение BlendWidget(DeltaTime, DesiredOpacityValue, FadeRate, OpacityValue)
134   Вызывает SetOpacity(OpacityValue)
```

<a id="sym-1603147"></a>

## FCarouselDisplayItem::BlendWidget

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 146 · function

```
bool FCarouselDisplayItem::BlendWidget(const float & DeltaTime,const float & DesiredValue,const float & Speed,float & OutCurrentValue)
```

AST · строки 146–181

```
148 Объявляет — bool bStillBlending = true;
150 Объявляет — float DesiredBlendSpeed = Speed * DeltaTime;
151 Объявляет — float BlendDif = OutCurrentValue - DesiredValue;
153 Если (bPeak)
155   Если (FMath::Abs(BlendDif) > PeakDistance + (float)FLOAT_NORMAL_THRESH)
157     Вызывает SlideInCurve.JumpToEnd()
158     Вызывает SlideInCurve.PlayReverse(FXWidget.ToSharedRef())
160   Объявляет — float Lerp = FMath::Max(SlideInCurve.GetLerp(), 0.1f);
161   Записывает в DesiredBlendSpeed значение Speed * Lerp * DeltaTime
164 Если (FMath::Abs(DesiredBlendSpeed) > FMath::Abs(BlendDif))
166   Записывает в OutCurrentValue значение DesiredValue
167   Записывает в bStillBlending значение false
169 Иначе
172   Если ( BlendDif > 0.f )
174     Обновляет DesiredBlendSpeed операцией *= с -1.f
177   Обновляет OutCurrentValue операцией += с DesiredBlendSpeed
180 Возвращает bStillBlending
```

<a id="sym-1603148"></a>

## FCarouselDisplayItem::SetWidgetContent

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 187 · function

```
void FCarouselDisplayItem::SetWidgetContent(TSharedRef<SWidget> InContent)
```

AST · строки 187–211

```
189 Записывает в FXWidget значение SNew( SFxWidget ) .IgnoreClipping(false) .VisualOffset( this, &FCarouselDisplayItem::GetSlide ) [ // SNew(SOverlay) // + SOverlay::Slot() // [ InContent // ] // + SOverlay::Slot() // .HAlign(HAlign_Right) // [ // SNew(STextBlock) // .Text(this, &FCarouselDisplayItem::GetPositionText) // ] // + SOverlay::Slot() // .HAlign(HAlign_Left) // [ // SNew(STextBlock) // .Text(this, &FCarouselDisplayItem::GetPositionText) // ] ]
```

<a id="sym-1603149"></a>

## FCarouselDisplayItem::GetWidgetContent

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 213 · function

```
TSharedRef<SWidget> FCarouselDisplayItem::GetWidgetContent() const
```

AST · строки 213–225

```
215 Если (FXWidget.IsValid())
217   Объявляет — FChildren* Children = FXWidget->GetChildren();
218   Если (Children && Children->Num() > 0)
220     Возвращает Children->GetChildAt(0)
224 Возвращает SNullWidget::NullWidget
```

<a id="sym-1603150"></a>

## FCarouselDisplayItem::GetSFXWidget

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 236 · function

```
TSharedPtr<SFxWidget> FCarouselDisplayItem::GetSFXWidget()
```

AST · строки 236–239

```
238 Возвращает FXWidget
```

<a id="sym-1603151"></a>

## FCarouselDisplayItem::SetOpacity

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 245 · function

```
void FCarouselDisplayItem::SetOpacity(float InOpacity)
```

AST · строки 245–249

```
247 Записывает в OpacityValue значение InOpacity
248 Вызывает FXWidget->SetColorAndOpacity( FLinearColor(1.f,1.f,1.f, OpacityValue ) )
```

<a id="sym-1603152"></a>

## FCarouselDisplayItem::SetVisibility

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 251 · function

```
void FCarouselDisplayItem::SetVisibility(EVisibility InVisibility)
```

AST · строки 251–255

```
253 Записывает в Visibility значение InVisibility
254 Вызывает FXWidget->SetVisibility(InVisibility)
```

<a id="sym-1603153"></a>

## FCarouselDisplayItem::SetSlide

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 262 · function

```
void FCarouselDisplayItem::SetSlide(float InSlide,bool bClearTransition=false)
```

AST · строки 262–272

```
264 Записывает в SlideValue значение InSlide
266 Если (bClearTransition)
268   Записывает в bPeak значение false
269   Записывает в bTransition значение false
270   Записывает в DesiredSlideValue значение SlideValue
```

<a id="sym-1603154"></a>

## FCarouselDisplayItem::SetMoveSpeed

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 278 · function

```
void FCarouselDisplayItem::SetMoveSpeed(float DesiredMoveSpeed)
```

Выполняет присваивание MoveSpeed из DesiredMoveSpeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–281

```
280 Записывает в MoveSpeed значение DesiredMoveSpeed
```

<a id="sym-1603155"></a>

## FCarouselDisplayItem::SetSliderLeftLimit

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 287 · function

```
void FCarouselDisplayItem::SetSliderLeftLimit(float DesiredLeftLimit)
```

Выполняет присваивание SlideValueLeftLimit из DesiredLeftLimit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–290

```
289 Записывает в SlideValueLeftLimit значение DesiredLeftLimit
```

<a id="sym-1603156"></a>

## FCarouselDisplayItem::SetSliderRightLimit

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 296 · function

```
void FCarouselDisplayItem::SetSliderRightLimit(float DesiredRightLimit)
```

Выполняет присваивание SlideValueRightLimit из DesiredRightLimit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–299

```
298 Записывает в SlideValueRightLimit значение DesiredRightLimit
```

<a id="sym-1603157"></a>

## FCarouselDisplayItem::SetSliderPeakLeftLimit

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 301 · function

```
void FCarouselDisplayItem::SetSliderPeakLeftLimit(float DesiredLimit)
```

Выполняет присваивание PeakValueLeftLimit из DesiredLimit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–304

```
303 Записывает в PeakValueLeftLimit значение DesiredLimit
```

<a id="sym-1603158"></a>

## FCarouselDisplayItem::SetSliderPeakRightLimit

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 306 · function

```
void FCarouselDisplayItem::SetSliderPeakRightLimit(float DesiredLimit)
```

Выполняет присваивание PeakValueRightLimit из DesiredLimit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–309

```
308 Записывает в PeakValueRightLimit значение DesiredLimit
```

<a id="sym-1603159"></a>

## FCarouselDisplayItem::SetSliderOptimalPostion

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 315 · function

```
void FCarouselDisplayItem::SetSliderOptimalPostion(float DesiredOptimalSlideValue)
```

Выполняет присваивание OptimalSlideValue из DesiredOptimalSlideValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–318

```
317 Записывает в OptimalSlideValue значение DesiredOptimalSlideValue
```

<a id="sym-1603160"></a>

## FCarouselDisplayItem::SetFadeRate

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 324 · function

```
void FCarouselDisplayItem::SetFadeRate(float DesiredFadeRate)
```

Выполняет присваивание FadeRate из DesiredFadeRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–327

```
326 Записывает в FadeRate значение DesiredFadeRate
```

<a id="sym-1603161"></a>

## FCarouselDisplayItem::IsInTransition

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 329 · function

```
bool FCarouselDisplayItem::IsInTransition()
```

AST · строки 329–332

```
331 Возвращает bTransition || bFade
```

<a id="sym-1603162"></a>

## FCarouselDisplayItem::GetSlideValue

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 334 · function

```
const float FCarouselDisplayItem::GetSlideValue() const
```

AST · строки 334–337

```
336 Возвращает SlideValue
```

<a id="sym-1603163"></a>

## FCarouselDisplayItem::GetMoveSpeed

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 339 · function

```
const float FCarouselDisplayItem::GetMoveSpeed() const
```

AST · строки 339–342

```
341 Возвращает MoveSpeed
```

<a id="sym-1603164"></a>

## FCarouselDisplayItem::GetSlide

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 350 · function

```
FVector2D FCarouselDisplayItem::GetSlide() const
```

Возвращает результат FVector2D с аргументами  SlideValue, 0.f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает FVector2D( SlideValue, 0.f )
```

<a id="sym-1603165"></a>

## SWidgetCarousel::DECLARE_DELEGATE_OneParam

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 428 · prototype

```
SWidgetCarousel::DECLARE_DELEGATE_OneParam(FOnCarouselPageChanged,int32)
```

Явное объявление · строки 428–428

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCarouselPageChanged,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1603166"></a>

## SWidgetCarousel::SLATE_BEGIN_ARGS

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 431 · function

```
SWidgetCarousel::SLATE_BEGIN_ARGS(SWidgetCarousel<ItemType>)
```

AST · строки 431–441

```
432 Инициализирует — : _WidgetItemsSource( static_cast<const TArray<ItemType>*>(NULL) ) , _MoveSpeed( 1.f ) , _SlideValueLeftLimit( -1.f ) , _SlideValueRightLimit( 1.f ) , _PeakValueLeftLimit(-0.05f) , _PeakValueRightLimit(0.05f) , _FadeRate( 1.0f )
440 Записывает в this->_Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1603167"></a>

## SWidgetCarousel::Construct

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 468 · function

```
void SWidgetCarousel::Construct(const FArguments & InArgs)
```

AST · строки 468–511

```
470 Записывает в OnGenerateWidget значение InArgs._OnGenerateWidget
471 Записывает в OnPageChanged значение InArgs._OnPageChanged
472 Записывает в ItemsSource значение InArgs._WidgetItemsSource
473 Записывает в WidgetIndex значение 0
474 Записывает в MoveSpeed значение InArgs._MoveSpeed.Get()
475 Записывает в SlideValueLeftLimit значение InArgs._SlideValueLeftLimit.Get()
476 Записывает в SlideValueRightLimit значение InArgs._SlideValueRightLimit.Get()
477 Записывает в PeakValueLeftLimit значение InArgs._PeakValueLeftLimit.Get()
478 Записывает в PeakValueRightLimit значение InArgs._PeakValueRightLimit.Get()
480 Записывает в FadeRate значение InArgs._FadeRate.Get()
482 Записывает в LeftCarouselWidget значение MakeShareable(new FCarouselDisplayItem())
483 Записывает в CenterCarouselWidget значение MakeShareable(new FCarouselDisplayItem())
484 Записывает в RightCarouselWidget значение MakeShareable(new FCarouselDisplayItem())
487 Вызывает CenterCarouselWidget->SetOpacity(1.0f)
488 Вызывает CenterCarouselWidget->SetSlide(0.f)
489 Вызывает CenterCarouselWidget->SetMoveSpeed(MoveSpeed)
490 Вызывает CenterCarouselWidget->SetFadeRate(FadeRate)
492 Вызывает LeftCarouselWidget->SetOpacity(1.0f)
493 Вызывает LeftCarouselWidget->SetSlide(SlideValueLeftLimit)
494 Вызывает LeftCarouselWidget->SetMoveSpeed(MoveSpeed)
495 Вызывает LeftCarouselWidget->SetFadeRate(FadeRate)
497 Вызывает RightCarouselWidget->SetOpacity(1.0f)
498 Вызывает RightCarouselWidget->SetSlide(SlideValueRightLimit)
499 Вызывает RightCarouselWidget->SetMoveSpeed(MoveSpeed)
500 Вызывает RightCarouselWidget->SetFadeRate(FadeRate)
503 Операция — ChildSlot [ SAssignNew(WidgetDisplayBox, SHorizontalBox) ]
508 Вызывает GenerateCurrentWidgets()
510 Вызывает OnPageChanged.ExecuteIfBound(WidgetIndex)
```

<a id="sym-1603168"></a>

## SWidgetCarousel::GenerateCurrentWidgets

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 513 · function

```
void SWidgetCarousel::GenerateCurrentWidgets()
```

AST · строки 513–549

```
515 Объявляет — const TArray<ItemType>& ItemsSourceRef = (*ItemsSource);
516 Если (ItemsSourceRef.Num() > 0)
518   Если (WidgetIndex >= ItemsSourceRef.Num())
520     Записывает в WidgetIndex значение WidgetIndex % ItemsSourceRef.Num()
523   Объявляет — TSharedRef<SWidget> LeftWidget = OnGenerateWidget.Execute(ItemsSourceRef[GetLeftWidgetIndex(WidgetIndex)]);
524   Объявляет — TSharedRef<SWidget> RightWidget = OnGenerateWidget.Execute(ItemsSourceRef[GetRightWidgetIndex(WidgetIndex)]);
525   Объявляет — TSharedRef<SWidget> CenterWidget = OnGenerateWidget.Execute(ItemsSourceRef[WidgetIndex]);
528   Объявляет — const bool bIsLeftWidgetUnique = (LeftWidget != CenterWidget) && (RightWidget != LeftWidget);
529   Объявляет — const bool bIsRightWidgetUnique = RightWidget != CenterWidget;
530   Вызывает LeftCarouselWidget->SetWidgetContent(bIsLeftWidgetUnique ? LeftWidget : SNullWidget::NullWidget)
531   Вызывает RightCarouselWidget->SetWidgetContent(bIsRightWidgetUnique ? RightWidget : SNullWidget::NullWidget)
533   Вызывает CenterCarouselWidget->SetWidgetContent(CenterWidget)
536 Если (ItemsSourceRef.Num() == 1)
538   Вызывает LeftCarouselWidget->SetVisibility(EVisibility::Collapsed)
539   Вызывает RightCarouselWidget->SetVisibility(EVisibility::Collapsed)
541 Иначе
543   Вызывает LeftCarouselWidget->SetVisibility(EVisibility::Visible)
544   Вызывает RightCarouselWidget->SetVisibility(EVisibility::Visible)
547 Вызывает SetSliderLimits()
548 Вызывает GenerateWidgets()
```

<a id="sym-1603169"></a>

## SWidgetCarousel::GetWidgetIndex

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 555 · function

```
int32 SWidgetCarousel::GetWidgetIndex()
```

AST · строки 555–558

```
557 Возвращает WidgetIndex
```

<a id="sym-1603170"></a>

## SWidgetCarousel::SetActiveWidgetIndex

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 565 · function

```
void SWidgetCarousel::SetActiveWidgetIndex(int32 Index)
```

AST · строки 565–579

```
567 Если (!IsInTransition())
570   Если (Index != WidgetIndex)
573     Объявляет — EWidgetCarouselScrollDirection::Type ScrollDirection = Index > WidgetIndex ? EWidgetCarouselScrollDirection::Carousel_Right : EWidgetCarouselScrollDirection::Carousel_Left;
576     Вызывает SwapBuffer(ScrollDirection, Index)
```

<a id="sym-1603171"></a>

## SWidgetCarousel::SetNextWidget

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 584 · function

```
void SWidgetCarousel::SetNextWidget()
```

AST · строки 584–590

```
586 Если (!IsInTransition())
588   Вызывает SwapBuffer(EWidgetCarouselScrollDirection::Carousel_Left)
```

<a id="sym-1603172"></a>

## SWidgetCarousel::SetPreviousWidget

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 595 · function

```
void SWidgetCarousel::SetPreviousWidget()
```

AST · строки 595–601

```
597 Если (!IsInTransition())
599   Вызывает SwapBuffer(EWidgetCarouselScrollDirection::Carousel_Right)
```

<a id="sym-1603173"></a>

## SWidgetCarousel::Peak

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 603 · function

```
void SWidgetCarousel::Peak(EWidgetCarouselScrollDirection::Type Direction)
```

AST · строки 603–611

```
605 Если (!IsInTransition())
607   Вызывает CenterCarouselWidget->PeakIn(Direction)
608   Вызывает RightCarouselWidget->PeakIn(Direction)
609   Вызывает LeftCarouselWidget->PeakIn(Direction)
```

<a id="sym-1603174"></a>

## SWidgetCarousel::SetItemSource

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 617 · function

```
void SWidgetCarousel::SetItemSource(const TArray<ItemType> * InWidgetItemsSource)
```

AST · строки 617–624

```
619 Записывает в ItemsSource значение InWidgetItemsSource
620 Если ( ItemsSource->Num() )
622   Вызывает SetActiveWidgetIndex( 0 )
```

<a id="sym-1603175"></a>

## SWidgetCarousel::GetPrimarySlide

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 626 · function

```
float SWidgetCarousel::GetPrimarySlide()
```

Возвращает результат CenterCarouselWidget->GetSlideValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–629

```
628 Возвращает CenterCarouselWidget->GetSlideValue()
```

<a id="sym-1603176"></a>

## SWidgetCarousel::SetMoveSpeed

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 631 · function

```
void SWidgetCarousel::SetMoveSpeed(float InMoveSpeed)
```

AST · строки 631–639

```
633 Если (!IsInTransition())
635   Вызывает CenterCarouselWidget->SetMoveSpeed(InMoveSpeed)
636   Вызывает RightCarouselWidget->SetMoveSpeed(InMoveSpeed)
637   Вызывает LeftCarouselWidget->SetMoveSpeed(InMoveSpeed)
```

<a id="sym-1603177"></a>

## SWidgetCarousel::GetMoveSpeed

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 641 · function

```
float SWidgetCarousel::GetMoveSpeed() const
```

Возвращает результат CenterCarouselWidget->GetMoveSpeed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает CenterCarouselWidget->GetMoveSpeed()
```

<a id="sym-1603178"></a>

## SWidgetCarousel::ResetTransition

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 646 · function

```
void SWidgetCarousel::ResetTransition()
```

AST · строки 646–652

```
648 Объявляет — constexpr bool bClearTransition = true;
649 Вызывает CenterCarouselWidget->SetSlide(0.f, bClearTransition)
650 Вызывает LeftCarouselWidget->SetSlide(SlideValueLeftLimit, bClearTransition)
651 Вызывает RightCarouselWidget->SetSlide(SlideValueRightLimit, bClearTransition)
```

<a id="sym-1603179"></a>

## SWidgetCarousel::GenerateWidgets

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 659 · function

```
void SWidgetCarousel::GenerateWidgets()
```

AST · строки 659–678

```
661 Вызывает WidgetDisplayBox->ClearChildren()
662 Операция — WidgetDisplayBox->AddSlot() [ SNew( SOverlay ) +SOverlay::Slot() [ LeftCarouselWidget->GetSFXWidget().ToSharedRef() ] +SOverlay::Slot() [ RightCarouselWidget->GetSFXWidget().ToSharedRef() ] + SOverlay::Slot() [ CenterCarouselWidget->GetSFXWidget().ToSharedRef() ] ]
```

<a id="sym-1603180"></a>

## SWidgetCarousel::SwapBuffer

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 683 · function

```
void SWidgetCarousel::SwapBuffer(EWidgetCarouselScrollDirection::Type ScrollDirection,int32 OverrideWidgetIndex=INDEX_NONE)
```

AST · строки 683–745

```
686 Вызывает RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SWidgetCarousel::RegisteredTick))
688 Объявляет — const TArray<ItemType>& ItemsSourceRef = (*ItemsSource);
690 Объявляет — TSharedRef<SWidget> LeftWidget = LeftCarouselWidget->GetWidgetContent();
691 Объявляет — TSharedRef<SWidget> RightWidget = RightCarouselWidget->GetWidgetContent();
692 Объявляет — TSharedRef<SWidget> CenterWidget = CenterCarouselWidget->GetWidgetContent();
694 Объявляет — const bool bIsScrollingLeft = ScrollDirection == EWidgetCarouselScrollDirection::Carousel_Left;
696 Если (ItemsSourceRef.Num() > 0)
698   Если (bIsScrollingLeft)
700     Записывает в WidgetIndex значение GetLeftWidgetIndex(WidgetIndex)
701     Объявляет — TSharedPtr<FCarouselDisplayItem> TempWidget = RightCarouselWidget;
702     Записывает в RightCarouselWidget значение CenterCarouselWidget
703     Записывает в RightWidget значение (CenterWidget == SNullWidget::NullWidget) ? OnGenerateWidget.Execute(ItemsSourceRef[GetRightWidgetIndex(WidgetIndex)]) : CenterWidget
704     Записывает в CenterCarouselWidget значение LeftCarouselWidget
705     Записывает в CenterWidget значение (LeftWidget == SNullWidget::NullWidget) ? OnGenerateWidget.Execute(ItemsSourceRef[WidgetIndex]) : LeftWidget
706     Записывает в LeftCarouselWidget значение TempWidget
707     Записывает в LeftWidget значение OnGenerateWidget.Execute(ItemsSourceRef[GetLeftWidgetIndex(WidgetIndex)])
708     Вызывает LeftCarouselWidget->SetSlide(CenterCarouselWidget->GetSlideValue() + SlideValueLeftLimit, true)
710   Иначе
712     Записывает в WidgetIndex значение GetRightWidgetIndex(WidgetIndex)
713     Объявляет — TSharedPtr<FCarouselDisplayItem> TempWidget = LeftCarouselWidget;
714     Записывает в LeftCarouselWidget значение CenterCarouselWidget
715     Записывает в LeftWidget значение (CenterWidget == SNullWidget::NullWidget) ? OnGenerateWidget.Execute(ItemsSourceRef[GetLeftWidgetIndex(WidgetIndex)]) : CenterWidget
716     Записывает в CenterCarouselWidget значение RightCarouselWidget
717     Записывает в CenterWidget значение (RightWidget == SNullWidget::NullWidget) ? OnGenerateWidget.Execute(ItemsSourceRef[WidgetIndex]) : RightWidget
718     Записывает в RightCarouselWidget значение TempWidget
719     Записывает в RightWidget значение OnGenerateWidget.Execute(ItemsSourceRef[GetRightWidgetIndex(WidgetIndex)])
720     Вызывает RightCarouselWidget->SetSlide(CenterCarouselWidget->GetSlideValue() + SlideValueRightLimit, true)
724 Если (ItemsSourceRef.IsValidIndex(OverrideWidgetIndex))
727   Записывает в WidgetIndex значение OverrideWidgetIndex
728   Записывает в CenterWidget значение OnGenerateWidget.Execute(ItemsSourceRef[OverrideWidgetIndex])
732 Объявляет — const bool bIsLeftWidgetUnique = (LeftWidget != CenterWidget) && (!bIsScrollingLeft || RightWidget != LeftWidget);
733 Объявляет — const bool bIsRightWidgetUnique = (RightWidget != CenterWidget) && (bIsScrollingLeft || RightWidget != LeftWidget);
734 Вызывает LeftCarouselWidget->SetWidgetContent(bIsLeftWidgetUnique ? LeftWidget : SNullWidget::NullWidget)
735 Вызывает RightCarouselWidget->SetWidgetContent(bIsRightWidgetUnique ? RightWidget : SNullWidget::NullWidget)
736 Вызывает CenterCarouselWidget->SetWidgetContent(CenterWidget)
738 Вызывает SetSliderLimits()
739 Вызывает GenerateWidgets()
740 Вызывает CenterCarouselWidget->ScrollIn(ScrollDirection)
741 Вызывает RightCarouselWidget->ScrollIn(ScrollDirection)
742 Вызывает LeftCarouselWidget->ScrollIn(ScrollDirection)
744 Вызывает OnPageChanged.ExecuteIfBound(WidgetIndex)
```

<a id="sym-1603181"></a>

## SWidgetCarousel::SetSliderLimits

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 747 · function

```
void SWidgetCarousel::SetSliderLimits()
```

AST · строки 747–766

```
749 Вызывает LeftCarouselWidget->SetSliderLeftLimit(SlideValueLeftLimit)
750 Вызывает LeftCarouselWidget->SetSliderRightLimit(SlideValueRightLimit)
751 Вызывает LeftCarouselWidget->SetSliderPeakLeftLimit(SlideValueLeftLimit + PeakValueLeftLimit)
752 Вызывает LeftCarouselWidget->SetSliderPeakRightLimit(SlideValueLeftLimit + PeakValueRightLimit)
753 Вызывает LeftCarouselWidget->SetSliderOptimalPostion(SlideValueLeftLimit)
755 Вызывает RightCarouselWidget->SetSliderLeftLimit(SlideValueLeftLimit)
756 Вызывает RightCarouselWidget->SetSliderRightLimit(SlideValueRightLimit)
757 Вызывает RightCarouselWidget->SetSliderPeakLeftLimit(SlideValueRightLimit + PeakValueLeftLimit)
758 Вызывает RightCarouselWidget->SetSliderPeakRightLimit(SlideValueRightLimit + PeakValueRightLimit)
759 Вызывает RightCarouselWidget->SetSliderOptimalPostion(SlideValueRightLimit)
761 Вызывает CenterCarouselWidget->SetSliderLeftLimit(SlideValueLeftLimit)
762 Вызывает CenterCarouselWidget->SetSliderRightLimit(SlideValueRightLimit)
763 Вызывает CenterCarouselWidget->SetSliderPeakLeftLimit(PeakValueLeftLimit)
764 Вызывает CenterCarouselWidget->SetSliderPeakRightLimit(PeakValueRightLimit)
765 Вызывает CenterCarouselWidget->SetSliderOptimalPostion(0)
```

<a id="sym-1603182"></a>

## SWidgetCarousel::GetLeftWidgetIndex

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 768 · function

```
int32 SWidgetCarousel::GetLeftWidgetIndex(int32 Index)
```

AST · строки 768–776

```
770 Объявляет — int32 LeftWidgetIndex = Index - 1;
771 Если (LeftWidgetIndex < 0)
773   Записывает в LeftWidgetIndex значение FMath::Max(0, ItemsSource->Num() - 1)
775 Возвращает LeftWidgetIndex
```

<a id="sym-1603183"></a>

## SWidgetCarousel::GetRightWidgetIndex

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 778 · function

```
int32 SWidgetCarousel::GetRightWidgetIndex(int32 Index)
```

AST · строки 778–786

```
780 Объявляет — int32 RightWidgetIndex = Index + 1;
781 Если (RightWidgetIndex >= ItemsSource->Num())
783   Записывает в RightWidgetIndex значение 0
785 Возвращает RightWidgetIndex
```

<a id="sym-1603184"></a>

## SWidgetCarousel::IsInTransition

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 788 · function

```
bool SWidgetCarousel::IsInTransition()
```

AST · строки 788–791

```
790 Возвращает CenterCarouselWidget->IsInTransition() || LeftCarouselWidget->IsInTransition() || RightCarouselWidget->IsInTransition()
```

<a id="sym-1603185"></a>

## SWidgetCarousel::RegisteredTick

Source/Runtime/WidgetCarousel/Public/SWidgetCarousel.h, строка 793 · function

```
EActiveTimerReturnType SWidgetCarousel::RegisteredTick(double InCurrentTime,float InDeltaTime)
```

AST · строки 793–801

```
796 Вызывает LeftCarouselWidget->Tick(InDeltaTime)
797 Вызывает CenterCarouselWidget->Tick(InDeltaTime)
798 Вызывает RightCarouselWidget->Tick(InDeltaTime)
800 Возвращает IsInTransition() ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop
```

<a id="sym-1603186"></a>

## SWidgetCarouselWithNavigation::SLATE_BEGIN_ARGS

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 31 · function

```
SWidgetCarouselWithNavigation::SLATE_BEGIN_ARGS(SWidgetCarouselWithNavigation<ItemType>)
```

AST · строки 31–35

```
32 Инициализирует — : _NavigationBarStyle() , _NavigationButtonStyle() , _WidgetItemsSource(static_cast<const TArray<ItemType>*>(NULL))
35 Пустое тело функции.
```

<a id="sym-1603187"></a>

## SWidgetCarouselWithNavigation::SLATE_STYLE_ARGUMENT

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 37 · prototype

```
SWidgetCarouselWithNavigation::SLATE_STYLE_ARGUMENT(FWidgetCarouselNavigationBarStyle,NavigationBarStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-1603188"></a>

## SWidgetCarouselWithNavigation::Construct

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 49 · function

```
void SWidgetCarouselWithNavigation::Construct(const FArguments & InArgs)
```

AST · строки 49–132

```
51 Записывает в OnGenerateWidget значение InArgs._OnGenerateWidget
52 Записывает в WidgetItemsSource значение InArgs._WidgetItemsSource
54 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .MaxDesiredHeight(442) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FWidgetCarouselModuleStyle::Get().GetBrush("WidgetBackground")) .Padding(0) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::DownOnly) [ SAssignNew(Carousel, SWidgetCarousel<ItemType>) .WidgetItemsSource(WidgetItemsSource) .FadeRate(0) .SlideValueLeftLimit(-1) .SlideValueRightLimit(1) .MoveSpeed(5.f) .OnGenerateWidget(this, &SWidgetCarouselWithNavigation::GenerateWidget) ] ] ] + SOverlay::Slot() .Padding(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SCarouselNavigationButton) .Style(InArgs._NavigationButtonStyle) .OnClicked(this, &SWidgetCarouselWithNavigation::HandleNextButtonClicked) .Visibility(this, &SWidgetCarouselWithNavigation::GetScreenshotNavigationVisibility) .OnBeginPeek(this, &SWidgetCarouselWithNavigation::HandlePeak, EWidgetCarouselScrollDirection::Carousel_Right) .OnEndPeek(this, &SWidgetCarouselWithNavigation::HandlePeak, EWidgetCarouselScrollDirection::Carousel_Center) .Direction(SCarouselNavigationButton::ENavigationButtonDirection::Left) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SCarouselNavigationButton) .Style(InArgs._NavigationButtonStyle) .OnClicked(this, &SWidgetCarouselWithNavigation::HandlePreviousButtonClicked) .Visibility(this, &SWidgetCarouselWithNavigation::GetScreenshotNavigationVisibility) .OnBeginPeek(this, &SWidgetCarouselWithNavigation::HandlePeak, EWidgetCarouselScrollDirection::Carousel_Left) .OnEndPeek(this, &SWidgetCarouselWithNavigation::HandlePeak, EWidgetCarouselScrollDirection::Carousel_Center) .Direction(SCarouselNavigationButton::ENavigationButtonDirection::Right) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(10.0f, 10.f) [ SNew(SCarouselNavigationBar) .Style(InArgs._NavigationBarStyle) .Visibility(this, &SWidgetCarouselWithNavigation::GetScreenshotNavigationVisibility) .ItemCount(WidgetItemsSource->Num()) .CurrentItemIndex(this, &SWidgetCarouselWithNavigation::GetCurrentItemIndex) .CurrentSlideAmount(this, &SWidgetCarouselWithNavigation::GetCurrentSlideAmount) .OnSelectedIndexChanged(this, &SWidgetCarouselWithNavigation::CarouselScrollBarIndexChanged) ] ]
```

<a id="sym-1603189"></a>

## SWidgetCarouselWithNavigation::~SWidgetCarouselWithNavigation

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 134 · prototype

```
SWidgetCarouselWithNavigation::~SWidgetCarouselWithNavigation()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603190"></a>

## SWidgetCarouselWithNavigation::GenerateWidget

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 137 · function

```
TSharedRef<SWidget> SWidgetCarouselWithNavigation::GenerateWidget(ItemType Item)
```

Возвращает результат OnGenerateWidget.Execute с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает OnGenerateWidget.Execute(Item)
```

<a id="sym-1603191"></a>

## SWidgetCarouselWithNavigation::HandleNextButtonClicked

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 142 · function

```
FReply SWidgetCarouselWithNavigation::HandleNextButtonClicked()
```

AST · строки 142–146

```
144 Вызывает Carousel->SetNextWidget()
145 Возвращает FReply::Handled()
```

<a id="sym-1603192"></a>

## SWidgetCarouselWithNavigation::HandlePreviousButtonClicked

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 148 · function

```
FReply SWidgetCarouselWithNavigation::HandlePreviousButtonClicked()
```

AST · строки 148–152

```
150 Вызывает Carousel->SetPreviousWidget()
151 Возвращает FReply::Handled()
```

<a id="sym-1603193"></a>

## SWidgetCarouselWithNavigation::HandlePeak

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 154 · function

```
void SWidgetCarouselWithNavigation::HandlePeak(EWidgetCarouselScrollDirection::Type Direction)
```

Передаёт управление Carousel->Peak с аргументами Direction. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает Carousel->Peak(Direction)
```

<a id="sym-1603194"></a>

## SWidgetCarouselWithNavigation::GetScreenshotVisibility

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 159 · function

```
EVisibility SWidgetCarouselWithNavigation::GetScreenshotVisibility() const
```

AST · строки 159–162

```
161 Возвращает WidgetItemsSource->Num() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1603195"></a>

## SWidgetCarouselWithNavigation::GetScreenshotNavigationVisibility

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 164 · function

```
EVisibility SWidgetCarouselWithNavigation::GetScreenshotNavigationVisibility() const
```

AST · строки 164–167

```
166 Возвращает WidgetItemsSource->Num() > 1 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1603196"></a>

## SWidgetCarouselWithNavigation::GetCurrentItemIndex

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 169 · function

```
int32 SWidgetCarouselWithNavigation::GetCurrentItemIndex() const
```

Возвращает результат Carousel->GetWidgetIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает Carousel->GetWidgetIndex()
```

<a id="sym-1603197"></a>

## SWidgetCarouselWithNavigation::GetCurrentSlideAmount

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 174 · function

```
float SWidgetCarouselWithNavigation::GetCurrentSlideAmount() const
```

Возвращает результат Carousel->GetPrimarySlide без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает Carousel->GetPrimarySlide()
```

<a id="sym-1603198"></a>

## SWidgetCarouselWithNavigation::CarouselScrollBarIndexChanged

Source/Runtime/WidgetCarousel/Public/SWidgetCarouselWithNavigation.h, строка 179 · function

```
void SWidgetCarouselWithNavigation::CarouselScrollBarIndexChanged(int32 NewIndex)
```

Передаёт управление Carousel->SetActiveWidgetIndex с аргументами NewIndex. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает Carousel->SetActiveWidgetIndex(NewIndex)
```

<a id="sym-1603199"></a>

## FWidgetCarouselModule::StartupModule

Source/Runtime/WidgetCarousel/Public/WidgetCarouselModule.h, строка 15 · prototype

```
void FWidgetCarouselModule::StartupModule()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603112)

<a id="sym-1603200"></a>

## FWidgetCarouselModule::ShutdownModule

Source/Runtime/WidgetCarousel/Public/WidgetCarouselModule.h, строка 17 · prototype

```
void FWidgetCarouselModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603113)

<a id="sym-1603201"></a>

## FWidgetCarouselNavigationButtonStyle::FWidgetCarouselNavigationButtonStyle

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 18 · prototype

```
GENERATED_USTRUCT_BODY () FWidgetCarouselNavigationButtonStyle::FWidgetCarouselNavigationButtonStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1603202"></a>

## FWidgetCarouselNavigationButtonStyle::~FWidgetCarouselNavigationButtonStyle

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 20 · prototype

```
FWidgetCarouselNavigationButtonStyle::~FWidgetCarouselNavigationButtonStyle()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603203"></a>

## FWidgetCarouselNavigationButtonStyle::GetResources

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 22 · prototype

```
void FWidgetCarouselNavigationButtonStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603117)

<a id="sym-1603204"></a>

## FWidgetCarouselNavigationButtonStyle::GetTypeName

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 25 · function

```
const FName FWidgetCarouselNavigationButtonStyle::GetTypeName() const
```

AST · строки 25–25

```
25 Возвращает TypeName
```

<a id="sym-1603205"></a>

## FWidgetCarouselNavigationButtonStyle::GetDefault

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 27 · prototype

```
const FWidgetCarouselNavigationButtonStyle & FWidgetCarouselNavigationButtonStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603116)

<a id="sym-1603206"></a>

## FWidgetCarouselNavigationButtonStyle::SetInnerButtonStyle

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 31 · function

```
FWidgetCarouselNavigationButtonStyle & FWidgetCarouselNavigationButtonStyle::SetInnerButtonStyle(const FButtonStyle & InInnerButtonStyle)
```

Границы Ctags · строки 31–31

```
31 Записывает в InnerButtonStyle значение InInnerButtonStyle
31 Возвращает *this
```

<a id="sym-1603207"></a>

## FWidgetCarouselNavigationButtonStyle::SetNavigationButtonLeftImage

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 35 · function

```
FWidgetCarouselNavigationButtonStyle & FWidgetCarouselNavigationButtonStyle::SetNavigationButtonLeftImage(const FSlateBrush & InNavigationButtonLeftImage)
```

Границы Ctags · строки 35–35

```
35 Записывает в NavigationButtonLeftImage значение InNavigationButtonLeftImage
35 Возвращает *this
```

<a id="sym-1603208"></a>

## FWidgetCarouselNavigationButtonStyle::SetNavigationButtonRightImage

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 39 · function

```
FWidgetCarouselNavigationButtonStyle & FWidgetCarouselNavigationButtonStyle::SetNavigationButtonRightImage(const FSlateBrush & InNavigationButtonRightImage)
```

Границы Ctags · строки 39–39

```
39 Записывает в NavigationButtonRightImage значение InNavigationButtonRightImage
39 Возвращает *this
```

<a id="sym-1603209"></a>

## FWidgetCarouselNavigationBarStyle::FWidgetCarouselNavigationBarStyle

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 47 · prototype

```
GENERATED_USTRUCT_BODY () FWidgetCarouselNavigationBarStyle::FWidgetCarouselNavigationBarStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1603210"></a>

## FWidgetCarouselNavigationBarStyle::~FWidgetCarouselNavigationBarStyle

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 49 · prototype

```
FWidgetCarouselNavigationBarStyle::~FWidgetCarouselNavigationBarStyle()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603211"></a>

## FWidgetCarouselNavigationBarStyle::GetResources

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 51 · prototype

```
void FWidgetCarouselNavigationBarStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603120)

<a id="sym-1603212"></a>

## FWidgetCarouselNavigationBarStyle::GetTypeName

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 54 · function

```
const FName FWidgetCarouselNavigationBarStyle::GetTypeName() const
```

AST · строки 54–54

```
54 Возвращает TypeName
```

<a id="sym-1603213"></a>

## FWidgetCarouselNavigationBarStyle::GetDefault

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 56 · prototype

```
const FWidgetCarouselNavigationBarStyle & FWidgetCarouselNavigationBarStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603119)

<a id="sym-1603214"></a>

## FWidgetCarouselNavigationBarStyle::SetHighlightBrush

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 60 · function

```
FWidgetCarouselNavigationBarStyle & FWidgetCarouselNavigationBarStyle::SetHighlightBrush(const FSlateBrush & InHighlightBrush)
```

Границы Ctags · строки 60–60

```
60 Записывает в HighlightBrush значение InHighlightBrush
60 Возвращает *this
```

<a id="sym-1603215"></a>

## FWidgetCarouselNavigationBarStyle::SetLeftButtonStyle

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 64 · function

```
FWidgetCarouselNavigationBarStyle & FWidgetCarouselNavigationBarStyle::SetLeftButtonStyle(const FButtonStyle & InLeftButtonStyle)
```

Границы Ctags · строки 64–64

```
64 Записывает в LeftButtonStyle значение InLeftButtonStyle
64 Возвращает *this
```

<a id="sym-1603216"></a>

## FWidgetCarouselNavigationBarStyle::SetCenterButtonStyle

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 68 · function

```
FWidgetCarouselNavigationBarStyle & FWidgetCarouselNavigationBarStyle::SetCenterButtonStyle(const FButtonStyle & InCenterButtonStyle)
```

Границы Ctags · строки 68–68

```
68 Записывает в CenterButtonStyle значение InCenterButtonStyle
68 Возвращает *this
```

<a id="sym-1603217"></a>

## FWidgetCarouselNavigationBarStyle::SetRightButtonStyle

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 72 · function

```
FWidgetCarouselNavigationBarStyle & FWidgetCarouselNavigationBarStyle::SetRightButtonStyle(const FButtonStyle & InRightButtonStyle)
```

Границы Ctags · строки 72–72

```
72 Записывает в RightButtonStyle значение InRightButtonStyle
72 Возвращает *this
```

<a id="sym-1603218"></a>

## FWidgetCarouselModuleStyle::Initialize

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 80 · prototype

```
void FWidgetCarouselModuleStyle::Initialize()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603121)

<a id="sym-1603219"></a>

## FWidgetCarouselModuleStyle::Shutdown

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 82 · prototype

```
void FWidgetCarouselModuleStyle::Shutdown()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603122)

<a id="sym-1603220"></a>

## FWidgetCarouselModuleStyle::ReloadTextures

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 85 · prototype

```
void FWidgetCarouselModuleStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603125)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-1603221"></a>

## FWidgetCarouselModuleStyle::Get

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 88 · prototype

```
const ISlateStyle & FWidgetCarouselModuleStyle::Get()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603126)

Комментарий исходника

```
@return The Slate style set for the widget carousel
```

<a id="sym-1603222"></a>

## FWidgetCarouselModuleStyle::GetStyleSetName

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 90 · prototype

```
FName FWidgetCarouselModuleStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603123)

<a id="sym-1603223"></a>

## FWidgetCarouselModuleStyle::Create

Source/Runtime/WidgetCarousel/Public/WidgetCarouselStyle.h, строка 94 · prototype

```
TSharedRef<class FSlateStyleSet> FWidgetCarouselModuleStyle::Create()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603124)

<a id="sym-1603224"></a>

## Audio::FAudioMixerWasapi::FAudioMixerWasapi

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 52 · function

```
Audio::FAudioMixerWasapi::FAudioMixerWasapi()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1603225"></a>

## Audio::FAudioMixerWasapi::~FAudioMixerWasapi

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 56 · function

```
Audio::FAudioMixerWasapi::~FAudioMixerWasapi()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-1603226"></a>

## Audio::FAudioMixerWasapi::CreateDeviceManager

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 60 · function

```
void Audio::FAudioMixerWasapi::CreateDeviceManager(const bool bInUseAggregateDevice,TUniquePtr<IAudioMixerWasapiDeviceManager> & InDeviceManager)
```

AST · строки 60–72

```
62 Если (bInUseAggregateDevice)
64   Записывает в InDeviceManager значение MakeUnique<FWasapiAggregateDeviceMgr>()
66 Иначе
68   Записывает в InDeviceManager значение MakeUnique<FWasapiDefaultDeviceMgr>()
71 Вызывает ensure(InDeviceManager)
```

<a id="sym-1603227"></a>

## Audio::FAudioMixerWasapi::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 74 · function

```
bool Audio::FAudioMixerWasapi::InitializeHardware()
```

AST · строки 74–103

```
76 Вызывает SCOPED_NAMED_EVENT(FAudioMixerWasapi_InitializeHardware, FColor::Blue)
78 Вызывает RegisterDeviceChangedListener()
80 Если (IAudioMixer::ShouldRecycleThreads())
84   Вызывает CreateNullDeviceThread([] {}, 1.0f, true)
87 Ветка препроцессора — #if PLATFORM_WINDOWS
91   Если (bAudsrvWatcherEnabledCVar)
93     Записывает в ServiceWatcher значение MakeUnique<FWasapiServiceWatcher>()
94     Если (!ServiceWatcher->StartWatching([this]() { this->OnAudioServiceRestarted(); }))
96       Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::InitializeHardware: ServiceWatcher failed to start; audsrv shutdown recovery is disabled for this session.")
97       Вызывает ServiceWatcher.Reset()
102 Возвращает true
```

<a id="sym-1603228"></a>

## Audio::FAudioMixerWasapi::InitializeHardware::__anon2224cf940202

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 84 · function

```
Audio::FAudioMixerWasapi::InitializeHardware::__anon2224cf940202
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Пустое тело функции.
```

<a id="sym-1603229"></a>

## Audio::FAudioMixerWasapi::InitializeHardware::__anon2224cf940302

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 94 · function

```
Audio::FAudioMixerWasapi::InitializeHardware::__anon2224cf940302()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [this]
94 Вызывает this->OnAudioServiceRestarted()
```

<a id="sym-1603230"></a>

## Audio::FAudioMixerWasapi::TeardownHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 105 · function

```
bool Audio::FAudioMixerWasapi::TeardownHardware()
```

AST · строки 105–138

```
107 Если (!bIsInitialized)
111   Вызывает AUDIO_PLATFORM_LOG_ONCE(TEXT("FAudioMixerWasapi::TeardownHardware called when not fully initialized. Check for init errors earlier in the log."), Warning)
114 Ветка препроцессора — #if PLATFORM_WINDOWS
120   Если (ServiceWatcher.IsValid())
122     Вызывает ServiceWatcher->StopWatching()
123     Вызывает ServiceWatcher.Reset()
128 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
130 Если (DeviceManager.IsValid() && !DeviceManager->TeardownHardware())
132   Вызывает AUDIO_PLATFORM_LOG_ONCE(TEXT("FAudioMixerWasapi::TeardownHardware DeviceManager->TeardownHardware() failed."), Warning)
135 Записывает в bIsInitialized значение false
137 Возвращает true
```

<a id="sym-1603231"></a>

## Audio::FAudioMixerWasapi::IsInitialized

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 140 · function

```
bool Audio::FAudioMixerWasapi::IsInitialized() const
```

AST · строки 140–143

```
142 Возвращает bIsInitialized
```

<a id="sym-1603232"></a>

## Audio::FAudioMixerWasapi::GetNumFrames

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 145 · function

```
int32 Audio::FAudioMixerWasapi::GetNumFrames(const int32 InNumRequestedFrames)
```

AST · строки 145–153

```
147 Если (DeviceManager.IsValid())
149   Возвращает DeviceManager->GetNumFrames(InNumRequestedFrames)
152 Возвращает InNumRequestedFrames
```

<a id="sym-1603233"></a>

## Audio::FAudioMixerWasapi::GetNumOutputDevices

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 155 · function

```
bool Audio::FAudioMixerWasapi::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

AST · строки 155–171

```
157 Вызывает SCOPED_NAMED_EVENT(FAudioMixerWasapi_GetNumOutputDevices, FColor::Blue)
159 Записывает в OutNumOutputDevices значение 0
161 Если (const IAudioPlatformDeviceInfoCache* Cache = GetDeviceInfoCache())
163   Записывает в OutNumOutputDevices значение Cache->GetAllActiveOutputDevices().Num()
164   Возвращает true
166 Иначе
168   Вызывает AUDIO_PLATFORM_LOG_ONCE(TEXT("FAudioMixerWasapi device cache not initialized"), Warning)
169   Возвращает false
```

<a id="sym-1603234"></a>

## Audio::FAudioMixerWasapi::GetOutputDeviceInfo

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 173 · function

```
bool Audio::FAudioMixerWasapi::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

AST · строки 173–199

```
175 Вызывает SCOPED_NAMED_EVENT(FAudioMixerWasapi_GetOutputDeviceInfo, FColor::Blue)
177 Если (const IAudioPlatformDeviceInfoCache* Cache = GetDeviceInfoCache())
179   Если (InDeviceIndex == AUDIO_MIXER_DEFAULT_DEVICE_INDEX)
181     Если (TOptional<FAudioPlatformDeviceInfo> Defaults = Cache->FindDefaultOutputDevice())
183       Записывает в OutInfo значение *Defaults
184       Возвращает true
187   Иначе
189     Объявляет — TArray<FAudioPlatformDeviceInfo> ActiveDevices = Cache->GetAllActiveOutputDevices();
190     Если (ActiveDevices.IsValidIndex(InDeviceIndex))
192       Записывает в OutInfo значение ActiveDevices[InDeviceIndex]
193       Возвращает true
198 Возвращает false
```

<a id="sym-1603235"></a>

## Audio::FAudioMixerWasapi::GetDefaultOutputDeviceIndex

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 201 · function

```
bool Audio::FAudioMixerWasapi::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

AST · строки 201–205

```
203 Записывает в OutDefaultDeviceIndex значение AUDIO_MIXER_DEFAULT_DEVICE_INDEX
204 Возвращает true
```

<a id="sym-1603236"></a>

## Audio::FAudioMixerWasapi::InitStreamParams

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 207 · function

```
bool Audio::FAudioMixerWasapi::InitStreamParams(const uint32 InDeviceIndex,const int32 InNumBufferFrames,const int32 InNumBuffers,const int32 InSampleRate,TArray<FWasapiRenderStreamParams> & OutParams)
```

AST · строки 207–219

```
209 Вызывает SCOPED_NAMED_EVENT(FAudioMixerWasapi_InitStreamParams, FColor::Blue)
211 Объявляет — FAudioPlatformDeviceInfo DeviceInfo;
212 Если (!GetOutputDeviceInfo(InDeviceIndex, DeviceInfo))
214   Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::InitStreamParams unable to find default device")
215   Возвращает false
218 Возвращает InitStreamParams(DeviceInfo, InNumBufferFrames, InNumBuffers, InSampleRate, OutParams)
```

<a id="sym-1603237"></a>

## Audio::FAudioMixerWasapi::InitStreamParams

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 221 · function

```
bool Audio::FAudioMixerWasapi::InitStreamParams(const FAudioPlatformDeviceInfo & InDeviceInfo,const int32 InNumBufferFrames,const int32 InNumBuffers,const int32 InSampleRate,TArray<FWasapiRenderStreamParams> & OutParams) const
```

AST · строки 221–261

```
223 Вызывает SCOPED_NAMED_EVENT(FAudioMixerWasapi_InitStreamParams, FColor::Blue)
224 Вызывает check(GetDeviceInfoCache())
226 Если (GetDeviceInfoCache()->IsAggregateHardwareDeviceId(*InDeviceInfo.DeviceId))
228   Если (const IAudioPlatformDeviceInfoCache* Cache = GetDeviceInfoCache())
230     Объявляет — const FName DeviceId = *InDeviceInfo.DeviceId;
233     Объявляет — TArray<FAudioPlatformDeviceInfo> AggregateDevice = Cache->GetLogicalAggregateDevices(DeviceId, EDeviceEndpointType::Render);
235     Перебор — for (const FAudioPlatformDeviceInfo& AggregateDeviceInfo : AggregateDevice)
237       Объявляет — TComPtr<IMMDevice> MMDevice = GetMMDevice(AggregateDeviceInfo.DeviceId);
238       Если (!MMDevice)
240         Вызывает UE_LOGF(LogAudioMixer, Error, "FAudioMixerWasapi::InitStreamParams null MMDevice for aggregate device ID: '%ls'", *InDeviceInfo.DeviceId)
241         Возвращает false
244       Вызывает OutParams.Emplace(FWasapiRenderStreamParams(MMDevice, AggregateDeviceInfo, InNumBufferFrames, InNumBuffers, InSampleRate))
248 Иначе
250   Объявляет — const TComPtr<IMMDevice> MMDevice = GetMMDevice(InDeviceInfo.DeviceId);
251   Если (!MMDevice)
253     Вызывает UE_LOGF(LogAudioMixer, Error, "FAudioMixerWasapi::InitStreamParams null MMDevice for device ID: '%ls'", *InDeviceInfo.DeviceId)
254     Возвращает false
257   Вызывает OutParams.Emplace(FWasapiRenderStreamParams(MMDevice, InDeviceInfo, InNumBufferFrames, InNumBuffers, InSampleRate))
260 Возвращает true
```

<a id="sym-1603238"></a>

## Audio::FAudioMixerWasapi::OpenAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 263 · function

```
bool Audio::FAudioMixerWasapi::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

AST · строки 263–381

```
265 Вызывает SCOPED_NAMED_EVENT(FAudioMixerWasapi_OpenAudioStream, FColor::Green)
266 Вызывает check(GetDeviceInfoCache())
268 Записывает в OpenStreamParams значение Params
270 Вызывает AudioStreamInfo.Reset()
272 Записывает в AudioStreamInfo.OutputDeviceIndex значение OpenStreamParams.OutputDeviceIndex
273 Записывает в AudioStreamInfo.NumOutputFrames значение OpenStreamParams.NumFrames
274 Записывает в AudioStreamInfo.NumBuffers значение OpenStreamParams.NumBuffers
275 Записывает в AudioStreamInfo.AudioMixer значение OpenStreamParams.AudioMixer
279 Вызывает SetIsListeningForDeviceEvents(Params.bUseSystemAudioDevice)
281 Объявляет — bool bIsAggregateDevice = false;
282 Объявляет — TArray<FWasapiRenderStreamParams> StreamParams;
289 Объявляет — bool bUsingHardwareDevice = false;
291 Если (InitStreamParams(OpenStreamParams.OutputDeviceIndex, OpenStreamParams.NumFrames, OpenStreamParams.NumBuffers, OpenStreamParams.SampleRate, StreamParams))
295   Записывает в AudioStreamInfo.DeviceInfo значение StreamParams[0].HardwareDeviceInfo
298   Записывает в bIsAggregateDevice значение GetDeviceInfoCache()->IsAggregateHardwareDeviceId(*Params.AudioDeviceId)
299   Если (bIsAggregateDevice)
301     Записывает в CurrentDeviceName значение ExtractAggregateDeviceName(AudioStreamInfo.DeviceInfo.Name)
303   Иначе
305     Записывает в CurrentDeviceName значение AudioStreamInfo.DeviceInfo.Name
309   Вызывает CreateDeviceManager(bIsAggregateDevice, DeviceManager)
313   Объявляет — TFunction<void()> ReadNextBufferCallback = [this]() { ReadNextBuffer(); };
314   Если (!DeviceManager.IsValid() || !DeviceManager->InitializeHardware(StreamParams, ReadNextBufferCallback))
320     Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::OpenAudioStream: Audio device '%ls' was found but " "InitializeHardware() failed. Falling back to null device (no audio output). " "Check if another application has exclusive access to this device.", *CurrentDeviceName)
323     Если (DeviceManager.IsValid())
325       Вызывает DeviceManager->TeardownHardware()
327     Вызывает DeviceManager.Reset()
329   Иначе
333     Записывает в AudioStreamInfo.DeviceInfo.NumDirectOutChannels значение DeviceManager->GetNumDirectOutChannels()
335     Если (!DeviceManager.IsValid() || !DeviceManager->OpenAudioStream(StreamParams))
340       Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::OpenAudioStream: Audio device '%ls' initialized but " "OpenAudioStream() failed. Falling back to null device (no audio output).", *CurrentDeviceName)
342       Вызывает DeviceManager->CloseAudioStream()
343       Вызывает DeviceManager->TeardownHardware()
344       Вызывает DeviceManager.Reset()
346     Иначе
349       Записывает в bUsingHardwareDevice значение true
352       Если (Params.bRestoreIfRemoved)
354         Вызывает SetOriginalAudioDeviceId(AudioStreamInfo.DeviceInfo.DeviceId)
360 Если (!bUsingHardwareDevice)
366   Записывает в AudioStreamInfo.NumOutputFrames значение OpenStreamParams.NumFrames
367   Записывает в AudioStreamInfo.DeviceInfo.OutputChannelArray значение { EAudioMixerChannel::FrontLeft, EAudioMixerChannel::FrontRight }
368   Записывает в AudioStreamInfo.DeviceInfo.NumChannels значение 2
369   Записывает в AudioStreamInfo.DeviceInfo.SampleRate значение OpenStreamParams.SampleRate
370   Записывает в AudioStreamInfo.DeviceInfo.Format значение EAudioMixerStreamDataFormat::Float
371   Записывает в AudioStreamInfo.DeviceInfo.NumDirectOutChannels значение 0
374 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Open
375 Записывает в bIsInitialized значение true
377 Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi initialized: SampleRate=%d NumChannels=%d NumDirectOutChannels=%d bIsAggregateDevice=%d StreamParams.Num()=%d", OpenStreamParams.SampleRate, AudioStreamInfo.DeviceInfo.NumChannels, AudioStreamInfo.DeviceInfo.NumDirectOutChannels, bIsAggregateDevice, StreamParams.Num())
380 Возвращает true
```

<a id="sym-1603239"></a>

## Audio::FAudioMixerWasapi::OpenAudioStream::__anon2224cf940402

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 313 · function

```
Audio::FAudioMixerWasapi::OpenAudioStream::__anon2224cf940402()
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — [this]
313 Вызывает ReadNextBuffer()
```

<a id="sym-1603240"></a>

## Audio::FAudioMixerWasapi::CloseAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 383 · function

```
bool Audio::FAudioMixerWasapi::CloseAudioStream()
```

AST · строки 383–405

```
385 Если (!bIsInitialized || AudioStreamInfo.StreamState == EAudioOutputStreamState::Closed)
387   Возвращает false
391 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
395 Вызывает ResetActiveDeviceSwapFuture()
397 Если (DeviceManager.IsValid() && !DeviceManager->CloseAudioStream())
399   Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::CloseAudioStream CloseAudioStream failed")
402 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Closed
404 Возвращает true
```

<a id="sym-1603241"></a>

## Audio::FAudioMixerWasapi::StartAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 407 · function

```
bool Audio::FAudioMixerWasapi::StartAudioStream()
```

AST · строки 407–439

```
409 Объявляет — bool bDidStartAudioStream = false;
411 Если (bIsInitialized)
414   Если (nullptr == AudioRenderEvent)
419     Вызывает BeginGeneratingAudio()
421   Иначе
423     Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Running
426   Если (DeviceManager.IsValid() && DeviceManager->IsInitialized())
428     Записывает в bDidStartAudioStream значение DeviceManager->StartAudioStream()
430   Иначе
432     Вызывает check(!bIsUsingNullDevice)
433     Вызывает StartRunningNullDevice()
434     Записывает в bDidStartAudioStream значение true
438 Возвращает bDidStartAudioStream
```

<a id="sym-1603242"></a>

## Audio::FAudioMixerWasapi::StopAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 441 · function

```
bool Audio::FAudioMixerWasapi::StopAudioStream()
```

AST · строки 441–478

```
443 Если (!bIsInitialized)
445   Вызывает AUDIO_PLATFORM_LOG_ONCE(TEXT("FAudioMixerWasapi::StopAudioStream() not initialized."), Warning)
446   Возвращает false
450 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
452 Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::StopAudioStream() InstanceID=%d, StreamState=%d", InstanceID, static_cast<int32>(AudioStreamInfo.StreamState))
455 Если (AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped && AudioStreamInfo.StreamState != EAudioOutputStreamState::Closed)
458   Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::Running || AudioStreamInfo.StreamState == EAudioOutputStreamState::SwappingDevice)
461     Вызывает StopGeneratingAudio()
464   Если (DeviceManager.IsValid())
466     Вызывает DeviceManager->StopAudioStream()
469   Вызывает check(AudioStreamInfo.StreamState == EAudioOutputStreamState::Stopped)
472 Если (bIsUsingNullDevice)
474   Вызывает StopRunningNullDevice()
477 Возвращает true
```

<a id="sym-1603243"></a>

## Audio::FAudioMixerWasapi::GetPlatformDeviceInfo

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 480 · function

```
FAudioPlatformDeviceInfo Audio::FAudioMixerWasapi::GetPlatformDeviceInfo() const
```

AST · строки 480–483

```
482 Возвращает AudioStreamInfo.DeviceInfo
```

<a id="sym-1603244"></a>

## Audio::FAudioMixerWasapi::SubmitBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 485 · function

```
void Audio::FAudioMixerWasapi::SubmitBuffer(const uint8 * InBuffer)
```

AST · строки 485–493

```
487 Вызывает SCOPED_NAMED_EVENT(FAudioMixerWasapi_SubmitBuffer, FColor::Blue)
489 Если (DeviceManager.IsValid())
491   Вызывает DeviceManager->SubmitBuffer(InBuffer, OpenStreamParams.NumFrames)
```

<a id="sym-1603245"></a>

## Audio::FAudioMixerWasapi::SubmitDirectOutBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 495 · function

```
void Audio::FAudioMixerWasapi::SubmitDirectOutBuffer(const int32 InDirectOutIndex,const FAlignedFloatBuffer & InBuffer)
```

AST · строки 495–503

```
497 Вызывает SCOPED_NAMED_EVENT(FAudioMixerWasapi_SubmitDirectOutBuffer, FColor::Green)
499 Если (DeviceManager.IsValid())
501   Вызывает DeviceManager->SubmitDirectOutBuffer(InDirectOutIndex, InBuffer)
```

<a id="sym-1603246"></a>

## Audio::FAudioMixerWasapi::GetDefaultDeviceName

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 505 · function

```
FString Audio::FAudioMixerWasapi::GetDefaultDeviceName()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает FString()
```

<a id="sym-1603247"></a>

## Audio::FAudioMixerWasapi::GetPlatformSettings

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 510 · function

```
FAudioPlatformSettings Audio::FAudioMixerWasapi::GetPlatformSettings() const
```

AST · строки 510–517

```
512 Ветка препроцессора — #if WITH_ENGINE
513   Возвращает FAudioPlatformSettings::GetPlatformSettings(FPlatformProperties::GetRuntimeSettingsClassName())
514   Ветка препроцессора — #else
515     Возвращает FAudioPlatformSettings()
```

<a id="sym-1603248"></a>

## Audio::FAudioMixerWasapi::GetDeviceInfoCache

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 519 · function

```
IAudioPlatformDeviceInfoCache * Audio::FAudioMixerWasapi::GetDeviceInfoCache() const
```

AST · строки 519–527

```
521 Если (ShouldUseDeviceInfoCache())
523   Возвращает DeviceInfoCache.Get()
526 Возвращает nullptr
```

<a id="sym-1603249"></a>

## Audio::FAudioMixerWasapi::IsDeviceInfoValid

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 529 · function

```
bool Audio::FAudioMixerWasapi::IsDeviceInfoValid(const FAudioPlatformDeviceInfo & InDeviceInfo) const
```

AST · строки 529–539

```
533 Если (InDeviceInfo.NumChannels > 0 && InDeviceInfo.SampleRate > 0)
535   Возвращает true
538 Возвращает false
```

<a id="sym-1603250"></a>

## Audio::FAudioMixerWasapi::OnSessionDisconnect

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 541 · function

```
void Audio::FAudioMixerWasapi::OnSessionDisconnect(IAudioMixerDeviceChangedListener::EDisconnectReason InReason)
```

AST · строки 541–570

```
544 Если (InReason == IAudioMixerDeviceChangedListener::EDisconnectReason::FormatChanged)
547   Вызывает RequestDeviceSwap(GetDeviceId(), /*force*/ true, TEXT("FAudioMixerWasapi::OnSessionDisconnect() - FormatChanged"))
549 Иначе
549   Если (InReason == IAudioMixerDeviceChangedListener::EDisconnectReason::DeviceRemoval)
553   Иначе
553     Если (InReason == IAudioMixerDeviceChangedListener::EDisconnectReason::ServerShutdown)
561       Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::OnSessionDisconnect() - ServerShutdown: audsrv is shutting down, publishing unavailable flag. Audio thread will park on next tick. InstanceID=%d", InstanceID)
562       Вызывает bAudioServiceAvailable.store(false, std::memory_order_release)
564     Иначе
568       Вызывает RequestDeviceSwap(TEXT(""), /*force*/ true, TEXT("FAudioMixerWasapi::OnSessionDisconnect() - Other"))
```

<a id="sym-1603251"></a>

## Audio::FAudioMixerWasapi::OnAudioServiceRestarted

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 572 · function

```
void Audio::FAudioMixerWasapi::OnAudioServiceRestarted()
```

AST · строки 572–682

```
574 Ветка препроцессора — #if PLATFORM_WINDOWS
580   Объявляет — TComPtr<IMMDeviceEnumerator> Enumerator;
581   Объявляет — HRESULT LastHr = E_FAIL;
583   Объявляет — FScopedCoInitialize CoInitialize;
585   Цикл — for (int32 Attempt = 0; Attempt < SmokeTestMaxRetries; ++Attempt)
587     Записывает в LastHr значение CoCreateInstance( __uuidof(MMDeviceEnumerator), nullptr, CLSCTX_INPROC_SERVER, __uuidof(IMMDeviceEnumerator), IID_PPV_ARGS_Helper(&Enumerator))
594     Если (SUCCEEDED(LastHr) && Enumerator.IsValid())
596       Выходит из ближайшего цикла или switch — break;
599     Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::OnAudioServiceRestarted: smoke-test CoCreateInstance attempt %d/%d returned 0x%08x; retrying.", Attempt + 1, SmokeTestMaxRetries, static_cast<uint32>(LastHr))
602     Вызывает FPlatformProcess::Sleep(SmokeTestRetryDelaySeconds)
605   Если (FAILED(LastHr) || !Enumerator.IsValid())
607     Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::OnAudioServiceRestarted: smoke test failed after %d attempts (last HR=0x%08x). Staying parked; will retry on next service-state notification.", SmokeTestMaxRetries, static_cast<uint32>(LastHr))
610     Завершает вызов без значения
615   Вызывает Enumerator.Reset()
623   Если (IAudioPlatformDeviceInfoCache* Cache = GetDeviceInfoCache())
625     Вызывает Cache->Refresh()
634   Объявляет — const FString TargetId = GetOriginalAudioDeviceId();
635   Объявляет — FString SwapTarget = TargetId;
637   Если (!TargetId.IsEmpty())
642     Объявляет — bool bOriginalDeviceAvailable = false;
643     Если (IAudioPlatformDeviceInfoCache* Cache = GetDeviceInfoCache())
645       Если (TOptional<FAudioPlatformDeviceInfo> Info = Cache->FindActiveOutputDevice(FName(*TargetId)))
647         Записывает в bOriginalDeviceAvailable значение IsDeviceInfoValid(*Info)
651     Если (!bOriginalDeviceAvailable)
653       Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::OnAudioServiceRestarted: original device '%ls' not present after recovery; falling back to system default. InstanceID=%d", *TargetId, InstanceID)
654       Записывает в SwapTarget значение TEXT("")
671   Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
672   Если (DeviceManager.IsValid())
674     Вызывает DeviceManager->ClearDeviceLost()
676   Вызывает MarkAudioServiceAvailable()
679   Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::OnAudioServiceRestarted: smoke test passed, issuing recovery swap to '%ls'. InstanceID=%d", SwapTarget.IsEmpty() ? TEXT("[System Default]") : *SwapTarget, InstanceID)
680   Вызывает RequestDeviceSwap(SwapTarget, /*force*/ true, TEXT("FAudioMixerWasapi::OnAudioServiceRestarted"))
```

<a id="sym-1603252"></a>

## Audio::FAudioMixerWasapi::CheckThreadedDeviceSwap

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 684 · function

```
bool Audio::FAudioMixerWasapi::CheckThreadedDeviceSwap()
```

AST · строки 684–769

```
686 Объявляет — bool bDidStopGeneratingAudio = false;
687 Ветка препроцессора — #if PLATFORM_WINDOWS
692   Если (!IsAudioServiceAvailable() && AudioStreamInfo.StreamState == EAudioOutputStreamState::Running && !bIsUsingNullDevice)
696     Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
697     Если (!bIsUsingNullDevice)
707       Если (DeviceManager.IsValid())
715         Вызывает DeviceManager->SetDeviceLost()
717       Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::CheckThreadedDeviceSwap: audio service unavailable, parking on null renderer. InstanceID=%d", InstanceID)
718       Вызывает StartRunningNullDevice()
725   Если (DeviceManager.IsValid() && DeviceManager->IsDeviceLost() && AudioStreamInfo.StreamState == EAudioOutputStreamState::Running)
736     Объявляет — bool bShouldRequestSwap = false;
737     Объявляет — FString FailedDeviceId;
739     Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
740     Если (DeviceManager.IsValid() && DeviceManager->IsDeviceLost())
742       Если (IsAudioServiceAvailable())
748         Вызывает DeviceManager->ClearDeviceLost()
749         Записывает в FailedDeviceId значение AudioStreamInfo.DeviceInfo.DeviceId
750         Записывает в bShouldRequestSwap значение true
758     Если (bShouldRequestSwap)
760       Вызывает UpdateCacheFromFailedDevice(FailedDeviceId)
761       Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::CheckThreadedDeviceSwap: device lost detected by render thread, requesting swap. InstanceID=%d", InstanceID)
762       Вызывает RequestDeviceSwap(TEXT(""), /*force*/ true, TEXT("FAudioMixerWasapi::CheckThreadedDeviceSwap - device lost"))
766   Записывает в bDidStopGeneratingAudio значение FAudioMixerPlatformSwappable::CheckThreadedDeviceSwap()
768 Возвращает bDidStopGeneratingAudio
```

<a id="sym-1603253"></a>

## Audio::FAudioMixerWasapi::InitializeDeviceSwapContext

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 771 · function

```
bool Audio::FAudioMixerWasapi::InitializeDeviceSwapContext(const FString & InRequestedDeviceID,const TCHAR * InReason)
```

AST · строки 771–798

```
773 Вызывает check(GetDeviceInfoCache())
776 Объявляет — const FName NewDeviceId = *InRequestedDeviceID;
777 Объявляет — TOptional<FAudioPlatformDeviceInfo> DeviceInfo;
779 Если (TOptional<FAudioPlatformDeviceInfo> TempDeviceInfo = GetDeviceInfoCache()->FindActiveOutputDevice(NewDeviceId))
781   Если (TempDeviceInfo.IsSet())
783     Если (IsDeviceInfoValid(*TempDeviceInfo))
785       Записывает в DeviceInfo значение MoveTemp(TempDeviceInfo)
787     Иначе
789       Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::InitializeDeviceSwapContext - Ignoring attempt to switch to device with unsupported params: Channels=%u, SampleRate=%u, Id=%ls, Name=%ls", (uint32)TempDeviceInfo->NumChannels, (uint32)TempDeviceInfo->SampleRate, *TempDeviceInfo->DeviceId, *TempDeviceInfo->Name)
792       Возвращает false
797 Возвращает InitDeviceSwapContextInternal(InRequestedDeviceID, InReason, DeviceInfo)
```

<a id="sym-1603254"></a>

## Audio::FAudioMixerWasapi::InitDeviceSwapContextInternal

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 800 · function

```
bool Audio::FAudioMixerWasapi::InitDeviceSwapContextInternal(const FString & InRequestedDeviceID,const TCHAR * InReason,const TOptional<FAudioPlatformDeviceInfo> & InDeviceInfo)
```

AST · строки 800–863

```
802 Вызывает check(GetDeviceInfoCache())
805 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
807 Если (DeviceSwapContext.IsValid())
809   Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::InitDeviceSwapContextInternal - DeviceSwapContext in-flight, cancelling and starting a new swap.")
814   Если (DeviceSwapContext->OldDeviceManager.IsValid())
816     Объявляет — const uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
817     Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::InitDeviceSwapContextInternal - begin audio device manager shutdown for interrupted swap request. Thread Id %u", ThreadId)
820     Вызывает DeviceSwapContext->OldDeviceManager->StopAudioStream()
821     Вызывает DeviceSwapContext->OldDeviceManager->CloseAudioStream()
822     Вызывает DeviceSwapContext->OldDeviceManager->TeardownHardware()
823     Вызывает DeviceSwapContext->OldDeviceManager.Reset()
824     Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::InitDeviceSwapContextInternal - successfully shut down previous device manager before resetting in interrupted swap")
829 Вызывает DeviceSwapContext.Reset()
830 Записывает в DeviceSwapContext значение MakeUnique<FWasapiDeviceSwapContext>(InRequestedDeviceID, InReason)
831 Если (!DeviceSwapContext.IsValid())
833   Вызывает UE_LOGF(LogAudioMixer, Warning, "FMixerPlatformWasapi::CreateDeviceSwapContext - failed to create DeviceSwapContext")
834   Возвращает false
837 Записывает в DeviceSwapContext->NewDevice значение InDeviceInfo
839 Объявляет — const FAudioPlatformSettings EngineSettings = GetPlatformSettings();
840 Объявляет — TArray<FWasapiRenderStreamParams> StreamParams;
842 Если (DeviceSwapContext->NewDevice.IsSet())
844   Записывает в DeviceSwapContext->bIsAggregateDevice значение GetDeviceInfoCache()->IsAggregateHardwareDeviceId(*DeviceSwapContext->NewDevice->DeviceId)
846   Если (!InitStreamParams(*DeviceSwapContext->NewDevice, EngineSettings.CallbackBufferFrameSize, EngineSettings.NumBuffers, EngineSettings.SampleRate, StreamParams))
848     Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::InitializeDeviceSwapContext - InitStreamParams() failed")
849     Вызывает DeviceSwapContext->NewDevice.Reset()
850     Вызывает DeviceSwapContext.Reset()
852     Возвращает false
858 Записывает в DeviceSwapContext->ReadNextBufferCallback значение [this](){ ReadNextBuffer(); }
859 Записывает в DeviceSwapContext->StreamParams значение StreamParams
860 Записывает в DeviceSwapContext->PlatformSettings значение EngineSettings
862 Возвращает true
```

<a id="sym-1603255"></a>

## Audio::FAudioMixerWasapi::InitDeviceSwapContextInternal::__anon2224cf940502

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 858 · function

```
Audio::FAudioMixerWasapi::InitDeviceSwapContextInternal::__anon2224cf940502()
```

Лямбда AST · строки 858–858

```
858 Захват лямбды — [this]
858 Вызывает ReadNextBuffer()
```

<a id="sym-1603256"></a>

## Audio::FAudioMixerWasapi::EnqueueAsyncDeviceSwap

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 865 · function

```
void Audio::FAudioMixerWasapi::EnqueueAsyncDeviceSwap()
```

AST · строки 865–887

```
867 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
868 Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::EnqueueAsyncDeviceSwap - enqueuing async device swap")
870 Объявляет — TFunction<TUniquePtr<FDeviceSwapResult>()> AsyncDeviceSwap = [this]() mutable -> TUniquePtr<FDeviceSwapResult> { TUniquePtr<FWasapiDeviceSwapContext> TempContext; { // Hold DeviceSwapCriticalSection only for the pointer swap, not the heavy COM // teardown/init inside PerformDeviceSwap. After Swap(), TempContext is uniquely // owned by this lambda - no shared state for PerformDeviceSwap to race on. FScopeLock Lock(&DeviceSwapCriticalSection); if (AudioStreamInfo.StreamState == EAudioOutputStreamState::SwappingDevice) { Swap(TempContext, DeviceSwapContext); } } return PerformDeviceSwap(MoveTemp(TempContext)); };
886 Вызывает SetActiveDeviceSwapFuture(Async(EAsyncExecution::TaskGraph, MoveTemp(AsyncDeviceSwap)))
```

<a id="sym-1603257"></a>

## Audio::FAudioMixerWasapi::EnqueueAsyncDeviceSwap::__anon2224cf940602

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 871 · function

```
TUniquePtr<FDeviceSwapResult> Audio::FAudioMixerWasapi::EnqueueAsyncDeviceSwap::__anon2224cf940602()
```

Лямбда AST · строки 871–885

```
870 Захват лямбды — [this]
872 Объявляет — TUniquePtr<FWasapiDeviceSwapContext> TempContext;
877 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
878 Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::SwappingDevice)
880   Вызывает Swap(TempContext, DeviceSwapContext)
884 Возвращает PerformDeviceSwap(MoveTemp(TempContext))
```

<a id="sym-1603258"></a>

## Audio::FAudioMixerWasapi::SynchronousDeviceSwap

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 889 · function

```
void Audio::FAudioMixerWasapi::SynchronousDeviceSwap()
```

AST · строки 889–902

```
891 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
894 Объявляет — TUniquePtr<FDeviceSwapResult> DeviceSwapResult = PerformDeviceSwap(TUniquePtr<FWasapiDeviceSwapContext>(MoveTemp(DeviceSwapContext)));
897 Объявляет — TPromise<TUniquePtr<FDeviceSwapResult>> Promise;
900 Вызывает Promise.SetValue(MoveTemp(DeviceSwapResult))
901 Вызывает SetActiveDeviceSwapFuture(Promise.GetFuture())
```

<a id="sym-1603259"></a>

## Audio::FAudioMixerWasapi::PerformDeviceSwap

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 904 · function

```
TUniquePtr<FDeviceSwapResult> Audio::FAudioMixerWasapi::PerformDeviceSwap(TUniquePtr<FWasapiDeviceSwapContext> && InDeviceContext)
```

AST · строки 904–983

```
908 Вызывает SCOPED_NAMED_EVENT(FAudioMixerWasapi_PerformDeviceSwap, FColor::Blue)
910 Объявляет — const uint64 StartTimeCycles = FPlatformTime::Cycles64();
912 Объявляет — FScopedCoInitialize CoInitialize;
919 Если (InDeviceContext.IsValid())
921   Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::PerformDeviceSwap - Start. Because=%ls", *InDeviceContext->DeviceSwapReason)
923   Если (InDeviceContext->OldDeviceManager.IsValid())
926     Вызывает InDeviceContext->OldDeviceManager->StopAudioStream()
927     Вызывает InDeviceContext->OldDeviceManager->CloseAudioStream()
928     Вызывает InDeviceContext->OldDeviceManager->TeardownHardware()
929     Вызывает InDeviceContext->OldDeviceManager.Reset()
930     Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::PerformDeviceSwap - successfully shut down previous device manager")
932   Иначе
934     Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::PerformDeviceSwap - no device manager running, null renderer must be active")
938   Если (!InDeviceContext->NewDevice.IsSet() || InDeviceContext->StreamParams.IsEmpty())
940     Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::PerformDeviceSwap - no new device to switch to...will run null device")
941     Возвращает {}
944   Объявляет — TUniquePtr<FWasapiDeviceSwapResult> DeviceSwapResult = MakeUnique<FWasapiDeviceSwapResult>();
945   Вызывает CreateDeviceManager(InDeviceContext->bIsAggregateDevice, DeviceSwapResult->NewDeviceManager)
947   Если (!DeviceSwapResult->NewDeviceManager.IsValid())
949     Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::PerformDeviceSwap - InitializeHardware failed to create new device manager")
950     Возвращает {}
953   Если (!DeviceSwapResult->NewDeviceManager->InitializeHardware(InDeviceContext->StreamParams, InDeviceContext->ReadNextBufferCallback))
955     Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::PerformDeviceSwap - InitializeHardware failed while attempting to device swap")
956     Возвращает {}
959   Если (!DeviceSwapResult->NewDeviceManager->OpenAudioStream(InDeviceContext->StreamParams))
961     Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::PerformDeviceSwap - OpenAudioStream failed while attempting to device swap")
962     Возвращает {}
965   Ветка препроцессора — #if PLATFORM_WINDOWS
966     Вызывает RegisterForSessionEvents(InDeviceContext->RequestedDeviceId)
969   Записывает в DeviceSwapResult->SuccessfulDurationMs значение FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - StartTimeCycles)
970   Записывает в DeviceSwapResult->DeviceInfo значение InDeviceContext->StreamParams[0].HardwareDeviceInfo
971   Записывает в DeviceSwapResult->bIsAggregateDevice значение InDeviceContext->bIsAggregateDevice
972   Записывает в DeviceSwapResult->SwapReason значение InDeviceContext->DeviceSwapReason
973   Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::PerformDeviceSwap - successfully completed device swap")
975   Возвращает DeviceSwapResult
977 Иначе
979   Вызывает UE_LOGF(LogAudioMixer, Error, "FAudioMixerWasapi::PerformDeviceSwap - failed due to invalid DeviceSwapContext")
982 Возвращает {}
```

<a id="sym-1603260"></a>

## Audio::FAudioMixerWasapi::PreDeviceSwap

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 985 · function

```
bool Audio::FAudioMixerWasapi::PreDeviceSwap()
```

AST · строки 985–1012

```
987 Если (DeviceManager.IsValid())
990   Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
992   Если (DeviceSwapContext.IsValid())
995     Вызывает check(!DeviceSwapContext->OldDeviceManager)
996     Записывает в DeviceSwapContext->OldDeviceManager значение MoveTemp(DeviceManager)
997     Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::PreDeviceSwap - Starting swap to [%ls]", DeviceSwapContext->RequestedDeviceId.IsEmpty() ? TEXT("[System Default]") : *DeviceSwapContext->RequestedDeviceId)
999   Иначе
1001     Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::PreDeviceSwap - null device swap context")
1002     Возвращает false
1005 Иначе
1008   Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::PreDeviceSwap - no device manager (null renderer must be running)")
1011 Возвращает true
```

<a id="sym-1603261"></a>

## Audio::FAudioMixerWasapi::PostDeviceSwap

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 1014 · function

```
bool Audio::FAudioMixerWasapi::PostDeviceSwap()
```

AST · строки 1014–1071

```
1016 Объявляет — bool bDidSucceed = false;
1018 Объявляет — FWasapiDeviceSwapResult* DeviceSwapResult = StaticCast<FWasapiDeviceSwapResult*>(GetDeviceSwapResult());
1020 Если (DeviceSwapResult && DeviceSwapResult->IsNewDeviceReady())
1022   Вызывает SCOPED_NAMED_EVENT(FAudioMixerWasapiFAudioMixerWasapi_CheckThreadedDeviceSwap_EndSwap, FColor::Blue)
1024   Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
1027   Записывает в AudioStreamInfo.DeviceInfo значение DeviceSwapResult->DeviceInfo
1030   Если (DeviceSwapResult->bIsAggregateDevice)
1032     Записывает в CurrentDeviceName значение ExtractAggregateDeviceName(AudioStreamInfo.DeviceInfo.Name)
1034   Иначе
1036     Записывает в CurrentDeviceName значение AudioStreamInfo.DeviceInfo.Name
1040   Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::PostDeviceSwap - successful Swap new Device is (NumChannels=%u, SampleRate=%u, DeviceID=%ls, Name=%ls), Reason=%ls, InstanceID=%d, DurationMS=%.2f", (uint32)AudioStreamInfo.DeviceInfo.NumChannels, (uint32)AudioStreamInfo.DeviceInfo.SampleRate, *AudioStreamInfo.DeviceInfo.DeviceId, *AudioStreamInfo.DeviceInfo.Name, *DeviceSwapResult->SwapReason, InstanceID, DeviceSwapResult->SuccessfulDurationMs)
1045   Объявляет — const int32 NumOutputSamples = AudioStreamInfo.NumOutputFrames * AudioStreamInfo.DeviceInfo.NumChannels;
1046   Если (ensure(NumOutputSamples > 0))
1048     Вызывает OutputBuffer.Init(AudioStreamInfo.AudioMixer, NumOutputSamples, NumOutputBuffers, AudioStreamInfo.DeviceInfo.Format)
1051   Вызывает check(!DeviceManager)
1052   Записывает в DeviceManager значение MoveTemp(DeviceSwapResult->NewDeviceManager)
1054   Записывает в bDidSucceed значение true
1056 Иначе
1058   Если (!DeviceSwapResult)
1060     Вызывает UE_LOGF(LogAudioMixer, Error, "FAudioMixerWasapi::PostDeviceSwap - null device swap result!)")
1062   Иначе
1064     Вызывает UE_LOGF(LogAudioMixer, Error, "FAudioMixerWasapi::PostDeviceSwap - DeviceSwapResult->IsNewDeviceReady() = %d)", DeviceSwapResult->IsNewDeviceReady())
1068 Вызывает ResetActiveDeviceSwapFuture()
1070 Возвращает bDidSucceed
```

<a id="sym-1603262"></a>

## Audio::FAudioMixerWasapi::ResumePlaybackOnNewDevice

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.cpp, строка 1073 · function

```
void Audio::FAudioMixerWasapi::ResumePlaybackOnNewDevice()
```

AST · строки 1073–1085

```
1075 Если (DeviceSwapContext.IsValid())
1078   Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::SwappingDevice
1079   Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::ResumePlaybackOnNewDevice - device swap requested during previous device swap...not resuming audio")
1081 Иначе
1083   Вызывает FAudioMixerPlatformSwappable::ResumePlaybackOnNewDevice()
```

<a id="sym-1603263"></a>

## Audio::FWasapiDeviceSwapContext::FWasapiDeviceSwapContext

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 33 · prototype

```
Audio::FWasapiDeviceSwapContext::FWasapiDeviceSwapContext()
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1603264"></a>

## Audio::FWasapiDeviceSwapContext::FWasapiDeviceSwapContext

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 34 · function

```
Audio::FWasapiDeviceSwapContext::FWasapiDeviceSwapContext(const FString & InRequestedDeviceID,const FString & InReason)
```

AST · строки 34–36

```
34 Инициализирует — : FDeviceSwapContext(InRequestedDeviceID, InReason)
36 Пустое тело функции.
```

<a id="sym-1603265"></a>

## Audio::FWasapiDeviceSwapResult::IsNewDeviceReady

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 47 · function

```
bool Audio::FWasapiDeviceSwapResult::IsNewDeviceReady() const
```

Возвращает результат NewDeviceManager.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает NewDeviceManager.IsValid()
```

<a id="sym-1603266"></a>

## Audio::FAudioMixerWasapi::FAudioMixerWasapi

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 63 · prototype

```
Audio::FAudioMixerWasapi::FAudioMixerWasapi()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603224)

<a id="sym-1603267"></a>

## Audio::FAudioMixerWasapi::GetPlatformApi

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 67 · function

```
FString Audio::FAudioMixerWasapi::GetPlatformApi() const
```

Возвращает результат TEXT с аргументами "WASAPIMixer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает TEXT("WASAPIMixer")
```

<a id="sym-1603268"></a>

## Audio::FAudioMixerWasapi::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 68 · prototype

```
bool Audio::FAudioMixerWasapi::InitializeHardware()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603227)

<a id="sym-1603269"></a>

## Audio::FAudioMixerWasapi::TeardownHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 69 · prototype

```
bool Audio::FAudioMixerWasapi::TeardownHardware()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603230)

<a id="sym-1603270"></a>

## Audio::FAudioMixerWasapi::IsInitialized

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 70 · prototype

```
bool Audio::FAudioMixerWasapi::IsInitialized() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603231)

<a id="sym-1603271"></a>

## Audio::FAudioMixerWasapi::GetNumFrames

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 71 · prototype

```
int32 Audio::FAudioMixerWasapi::GetNumFrames(const int32 InNumRequestedFrames)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603232)

<a id="sym-1603272"></a>

## Audio::FAudioMixerWasapi::GetNumOutputDevices

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 72 · prototype

```
bool Audio::FAudioMixerWasapi::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603233)

<a id="sym-1603273"></a>

## Audio::FAudioMixerWasapi::GetOutputDeviceInfo

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 73 · prototype

```
bool Audio::FAudioMixerWasapi::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603234)

<a id="sym-1603274"></a>

## Audio::FAudioMixerWasapi::GetDefaultOutputDeviceIndex

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 74 · prototype

```
bool Audio::FAudioMixerWasapi::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603235)

<a id="sym-1603275"></a>

## Audio::FAudioMixerWasapi::OpenAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 75 · prototype

```
bool Audio::FAudioMixerWasapi::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603238)

<a id="sym-1603276"></a>

## Audio::FAudioMixerWasapi::CloseAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 76 · prototype

```
bool Audio::FAudioMixerWasapi::CloseAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603240)

<a id="sym-1603277"></a>

## Audio::FAudioMixerWasapi::StartAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 77 · prototype

```
bool Audio::FAudioMixerWasapi::StartAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603241)

<a id="sym-1603278"></a>

## Audio::FAudioMixerWasapi::StopAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 78 · prototype

```
bool Audio::FAudioMixerWasapi::StopAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603242)

<a id="sym-1603279"></a>

## Audio::FAudioMixerWasapi::GetPlatformDeviceInfo

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 79 · prototype

```
FAudioPlatformDeviceInfo Audio::FAudioMixerWasapi::GetPlatformDeviceInfo() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603243)

<a id="sym-1603280"></a>

## Audio::FAudioMixerWasapi::SubmitBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 80 · prototype

```
void Audio::FAudioMixerWasapi::SubmitBuffer(const uint8 * Buffer)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603244)

<a id="sym-1603281"></a>

## Audio::FAudioMixerWasapi::SubmitDirectOutBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 81 · prototype

```
void Audio::FAudioMixerWasapi::SubmitDirectOutBuffer(const int32 InDirectOutIndex,const FAlignedFloatBuffer & InBuffer)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603245)

<a id="sym-1603282"></a>

## Audio::FAudioMixerWasapi::GetDefaultDeviceName

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 82 · prototype

```
FString Audio::FAudioMixerWasapi::GetDefaultDeviceName()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603246)

<a id="sym-1603283"></a>

## Audio::FAudioMixerWasapi::GetPlatformSettings

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 83 · prototype

```
FAudioPlatformSettings Audio::FAudioMixerWasapi::GetPlatformSettings() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603247)

<a id="sym-1603284"></a>

## Audio::FAudioMixerWasapi::GetDeviceInfoCache

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 84 · prototype

```
IAudioPlatformDeviceInfoCache * Audio::FAudioMixerWasapi::GetDeviceInfoCache() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603248)

<a id="sym-1603285"></a>

## Audio::FAudioMixerWasapi::IsDeviceInfoValid

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 85 · prototype

```
bool Audio::FAudioMixerWasapi::IsDeviceInfoValid(const FAudioPlatformDeviceInfo & InDeviceInfo) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603249)

<a id="sym-1603286"></a>

## Audio::FAudioMixerWasapi::ShouldUseDeviceInfoCache

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 86 · function

```
bool Audio::FAudioMixerWasapi::ShouldUseDeviceInfoCache() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-1603287"></a>

## Audio::FAudioMixerWasapi::ResumePlaybackOnNewDevice

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 87 · prototype

```
void Audio::FAudioMixerWasapi::ResumePlaybackOnNewDevice()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603262)

<a id="sym-1603288"></a>

## Audio::FAudioMixerWasapi::RegisterDeviceChangedListener

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 91 · prototype

```
void Audio::FAudioMixerWasapi::RegisterDeviceChangedListener()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603321)

Комментарий исходника

```
~ Begin IAudioMixerDeviceChangedListener
```

<a id="sym-1603289"></a>

## Audio::FAudioMixerWasapi::UnregisterDeviceChangedListener

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 92 · prototype

```
void Audio::FAudioMixerWasapi::UnregisterDeviceChangedListener()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603323)

<a id="sym-1603290"></a>

## Audio::FAudioMixerWasapi::OnDefaultCaptureDeviceChanged

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 93 · prototype

```
void Audio::FAudioMixerWasapi::OnDefaultCaptureDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603324)

<a id="sym-1603291"></a>

## Audio::FAudioMixerWasapi::OnDefaultRenderDeviceChanged

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 94 · prototype

```
void Audio::FAudioMixerWasapi::OnDefaultRenderDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603325)

<a id="sym-1603292"></a>

## Audio::FAudioMixerWasapi::OnDeviceAdded

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 95 · prototype

```
void Audio::FAudioMixerWasapi::OnDeviceAdded(const FString & DeviceId,bool bIsRenderDevice)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603326)

<a id="sym-1603293"></a>

## Audio::FAudioMixerWasapi::OnDeviceRemoved

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 96 · prototype

```
void Audio::FAudioMixerWasapi::OnDeviceRemoved(const FString & DeviceId,bool bIsRenderDevice)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603327)

<a id="sym-1603294"></a>

## Audio::FAudioMixerWasapi::OnDeviceStateChanged

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 97 · prototype

```
void Audio::FAudioMixerWasapi::OnDeviceStateChanged(const FString & DeviceId,const EAudioDeviceState InState,bool bIsRenderDevice)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603328)

<a id="sym-1603295"></a>

## Audio::FAudioMixerWasapi::OnFormatChanged

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 98 · prototype

```
void Audio::FAudioMixerWasapi::OnFormatChanged(const FString & InDeviceId,const FFormatChangedData & InFormat)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603329)

<a id="sym-1603296"></a>

## Audio::FAudioMixerWasapi::OnSessionDisconnect

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 99 · prototype

```
void Audio::FAudioMixerWasapi::OnSessionDisconnect(Audio::IAudioMixerDeviceChangedListener::EDisconnectReason InReason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1603297"></a>

## Audio::FAudioMixerWasapi::GetDeviceId

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 100 · prototype

```
FString Audio::FAudioMixerWasapi::GetDeviceId() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603330)

<a id="sym-1603298"></a>

## Audio::FAudioMixerWasapi::InitializeDeviceSwapContext

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 104 · prototype

```
bool Audio::FAudioMixerWasapi::InitializeDeviceSwapContext(const FString & InRequestedDeviceID,const TCHAR * InReason)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603253)

Комментарий исходника

```
~ Begin FAudioMixerPlatformSwappable
```

<a id="sym-1603299"></a>

## Audio::FAudioMixerWasapi::CheckThreadedDeviceSwap

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 105 · prototype

```
bool Audio::FAudioMixerWasapi::CheckThreadedDeviceSwap()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603252)

<a id="sym-1603300"></a>

## Audio::FAudioMixerWasapi::PreDeviceSwap

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 106 · prototype

```
bool Audio::FAudioMixerWasapi::PreDeviceSwap()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603260)

<a id="sym-1603301"></a>

## Audio::FAudioMixerWasapi::EnqueueAsyncDeviceSwap

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 107 · prototype

```
void Audio::FAudioMixerWasapi::EnqueueAsyncDeviceSwap()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603256)

<a id="sym-1603302"></a>

## Audio::FAudioMixerWasapi::SynchronousDeviceSwap

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 108 · prototype

```
void Audio::FAudioMixerWasapi::SynchronousDeviceSwap()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603258)

<a id="sym-1603303"></a>

## Audio::FAudioMixerWasapi::PostDeviceSwap

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 109 · prototype

```
bool Audio::FAudioMixerWasapi::PostDeviceSwap()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603261)

<a id="sym-1603304"></a>

## Audio::FAudioMixerWasapi::IsAudioServiceAvailable

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 116 · function

```
bool Audio::FAudioMixerWasapi::IsAudioServiceAvailable() const
```

Возвращает результат bAudioServiceAvailable.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает bAudioServiceAvailable.load(std::memory_order_acquire)
```

<a id="sym-1603305"></a>

## Audio::FAudioMixerWasapi::MarkAudioServiceAvailable

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 121 · function

```
void Audio::FAudioMixerWasapi::MarkAudioServiceAvailable()
```

Передаёт управление bAudioServiceAvailable.store с аргументами true, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает bAudioServiceAvailable.store(true, std::memory_order_release)
```

<a id="sym-1603306"></a>

## Audio::FAudioMixerWasapi::OnAudioServiceRestarted

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 128 · prototype

```
void Audio::FAudioMixerWasapi::OnAudioServiceRestarted()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603251)

Комментарий исходника

```
Recovery handler invoked by FWasapiServiceWatcher when both Audiosrv and
 AudioEndpointBuilder have returned to SERVICE_RUNNING after either was observed
 non-RUNNING. Smoke-tests audsrv readiness via CoCreateInstance, then marks the
 service available and issues a recovery swap. Runs on the watcher thread;
 RequestDeviceSwap is thread-safe so no explicit marshalling is required.
```

<a id="sym-1603307"></a>

## Audio::FAudioMixerWasapi::InitDeviceSwapContextInternal

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 134 · prototype

```
bool Audio::FAudioMixerWasapi::InitDeviceSwapContextInternal(const FString & InRequestedDeviceID,const TCHAR * InReason,const TOptional<FAudioPlatformDeviceInfo> & InDeviceInfo)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603254)

Комментарий исходника

```
Can be used by subclasses to initialize a device swap context by supplying a specific 
 FAudioPlatformDeviceInfo rather than looking it up via the requested device Id.
```

<a id="sym-1603308"></a>

## Audio::FAudioMixerWasapi::GetDefaultDeviceRole

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 137 · function

```
EAudioDeviceRole Audio::FAudioMixerWasapi::GetDefaultDeviceRole() const
```

AST · строки 137–137

```
137 Возвращает EAudioDeviceRole::Console
```

<a id="sym-1603309"></a>

## Audio::FAudioMixerWasapi::GetMMDevice

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 171 · prototype

```
TComPtr<IMMDevice> Audio::FAudioMixerWasapi::GetMMDevice(const FString & InDeviceID) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603331)

Комментарий исходника

```
Fetches an IMMDevice with the given ID. May invalidate or refresh the device info cache when the OS reports the ID unresolvable .
```

<a id="sym-1603310"></a>

## Audio::FAudioMixerWasapi::UpdateCacheFromFailedDevice

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 177 · prototype

```
void Audio::FAudioMixerWasapi::UpdateCacheFromFailedDevice(const FString & InDeviceID) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603332)

Комментарий исходника

```
Recovery dispatch when a cached IAudioPlatformDeviceInfoCache entry is out of sync with
 the OS: either GetMMDevice could not resolve the ID, or the render thread observed
 AUDCLNT_E_DEVICE_INVALIDATED / AUDCLNT_E_SERVICE_NOT_RUNNING. Governed by
 au.AudioMixerWasapi.{Refresh,Invalidate}DeviceOnGetFailure. No-op if no cache is in use.
```

<a id="sym-1603311"></a>

## Audio::FAudioMixerWasapi::ExtractAggregateDeviceName

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 182 · prototype

```
FString Audio::FAudioMixerWasapi::ExtractAggregateDeviceName(const FString & InDeviceID) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603333)

Комментарий исходника

```
Extracts the hardware device name from a logical device name. The OS
 places the hardware name in parentheses at the end of the string).
```

<a id="sym-1603312"></a>

## Audio::FAudioMixerWasapi::CreateDeviceManager

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 185 · prototype

```
void Audio::FAudioMixerWasapi::CreateDeviceManager(const bool bInUseAggregateDevice,TUniquePtr<IAudioMixerWasapiDeviceManager> & InDeviceManager)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603226)

Комментарий исходника

```
Device manager factory
```

<a id="sym-1603313"></a>

## Audio::FAudioMixerWasapi::InitStreamParams

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 188 · prototype

```
bool Audio::FAudioMixerWasapi::InitStreamParams(const uint32 InDeviceIndex,const int32 InNumBufferFrames,const int32 InNumBuffers,const int32 InSampleRate,TArray<FWasapiRenderStreamParams> & OutParams)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603236)

Комментарий исходника

```
Initializes a Wasapi stream parameters struct with the give values.
```

<a id="sym-1603314"></a>

## Audio::FAudioMixerWasapi::InitStreamParams

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 189 · prototype

```
bool Audio::FAudioMixerWasapi::InitStreamParams(const FAudioPlatformDeviceInfo & InDeviceInfo,const int32 InNumBufferFrames,const int32 InNumBuffers,const int32 InSampleRate,TArray<FWasapiRenderStreamParams> & OutParams) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603237)

<a id="sym-1603315"></a>

## Audio::FAudioMixerWasapi::PerformDeviceSwap

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 192 · prototype

```
TUniquePtr<FDeviceSwapResult> Audio::FAudioMixerWasapi::PerformDeviceSwap(TUniquePtr<FWasapiDeviceSwapContext> && InDeviceContext)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603259)

Комментарий исходника

```
Performs a device swap with the given context. Static method enforces no other state sharing occurs.
```

<a id="sym-1603316"></a>

## Audio::FAudioMixerWasapi::RegisterForSessionEvents

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 196 · prototype

```
void Audio::FAudioMixerWasapi::RegisterForSessionEvents(const FString & InDeviceId)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603319)

Комментарий исходника

```
Register with the Windows MM Notification Client for updates
```

<a id="sym-1603317"></a>

## Audio::FAudioMixerWasapi::UnregisterForSessionEvents

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapi.h, строка 197 · prototype

```
void Audio::FAudioMixerWasapi::UnregisterForSessionEvents()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603320)

<a id="sym-1603318"></a>

## Audio::__anonf2138e6a0111::IsAudsrvCurrentlyRunning

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 79 · function

```
bool Audio::__anonf2138e6a0111::IsAudsrvCurrentlyRunning()
```

AST · строки 79–103

```
81 Объявляет — SC_HANDLE Scm = OpenSCManagerW(nullptr, nullptr, SC_MANAGER_CONNECT);
82 Если (!Scm)
84   Возвращает true
87 Объявляет — SC_HANDLE Service = OpenServiceW(Scm, L"Audiosrv", SERVICE_QUERY_STATUS);
88 Если (!Service)
90   Вызывает CloseServiceHandle(Scm)
91   Возвращает true
94 Объявляет — SERVICE_STATUS_PROCESS Status{};
95 Объявляет — DWORD BytesNeeded = 0;
96 Объявляет — const BOOL bQueried = QueryServiceStatusEx(Service, SC_STATUS_PROCESS_INFO, reinterpret_cast<LPBYTE>(&Status), sizeof(Status), &BytesNeeded);
99 Вызывает CloseServiceHandle(Service)
100 Вызывает CloseServiceHandle(Scm)
102 Возвращает !bQueried || Status.dwCurrentState == SERVICE_RUNNING
```

<a id="sym-1603319"></a>

## Audio::FAudioMixerWasapi::RegisterForSessionEvents

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 110 · function

```
void Audio::FAudioMixerWasapi::RegisterForSessionEvents(const FString & InDeviceId)
```

AST · строки 110–116

```
112 Если (WasapiWinNotificationClient)
114   Вызывает WasapiWinNotificationClient->RegisterForSessionNotifications(InDeviceId)
```

<a id="sym-1603320"></a>

## Audio::FAudioMixerWasapi::UnregisterForSessionEvents

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 117 · function

```
void Audio::FAudioMixerWasapi::UnregisterForSessionEvents()
```

AST · строки 117–123

```
119 Если (WasapiWinNotificationClient)
121   Вызывает WasapiWinNotificationClient->UnregisterForSessionNotifications()
```

<a id="sym-1603321"></a>

## Audio::FAudioMixerWasapi::RegisterDeviceChangedListener

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 126 · function

```
void Audio::FAudioMixerWasapi::RegisterDeviceChangedListener()
```

AST · строки 126–147

```
128 Если (!WasapiWinNotificationClient.IsValid())
131   Записывает в WasapiWinNotificationClient значение TSharedPtr<FWindowsMMNotificationClient>( new FWindowsMMNotificationClient, [](FWindowsMMNotificationClient* InPtr) { InPtr->ReleaseClient(); } )
136 Если (!DeviceInfoCache.IsValid())
139   Объявляет — bool bIsAggregateDeviceSupported = FAudioDeviceManager::IsAggregateDeviceSupportEnabled();
142   Записывает в DeviceInfoCache значение MakeUnique<FWindowsMMDeviceCache>(bIsAggregateDeviceSupported)
143   Вызывает WasapiWinNotificationClient->RegisterDeviceChangedListener(static_cast<FWindowsMMDeviceCache*>(DeviceInfoCache.Get()))
146 Вызывает WasapiWinNotificationClient->RegisterDeviceChangedListener(this)
```

<a id="sym-1603322"></a>

## Audio::FAudioMixerWasapi::RegisterDeviceChangedListener::__anonf2138e6a0202

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 133 · function

```
Audio::FAudioMixerWasapi::RegisterDeviceChangedListener::__anonf2138e6a0202(FWindowsMMNotificationClient* InPtr)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — []
133 Вызывает InPtr->ReleaseClient()
```

<a id="sym-1603323"></a>

## Audio::FAudioMixerWasapi::UnregisterDeviceChangedListener

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 149 · function

```
void Audio::FAudioMixerWasapi::UnregisterDeviceChangedListener()
```

AST · строки 149–163

```
151 Если (WasapiWinNotificationClient.IsValid())
153   Если (DeviceInfoCache.IsValid())
156     Вызывает WasapiWinNotificationClient->UnRegisterDeviceDeviceChangedListener(static_cast<FWindowsMMDeviceCache*>(DeviceInfoCache.Get()))
158     Вызывает DeviceInfoCache.Reset()
161   Вызывает WasapiWinNotificationClient->UnRegisterDeviceDeviceChangedListener(this)
```

<a id="sym-1603324"></a>

## Audio::FAudioMixerWasapi::OnDefaultCaptureDeviceChanged

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 165 · function

```
void Audio::FAudioMixerWasapi::OnDefaultCaptureDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

AST · строки 165–171

```
167 Если (UAudioDeviceNotificationSubsystem* AudioDeviceNotifySubsystem = UAudioDeviceNotificationSubsystem::Get())
169   Вызывает AudioDeviceNotifySubsystem->OnDefaultCaptureDeviceChanged(InAudioDeviceRole, DeviceId)
```

<a id="sym-1603325"></a>

## Audio::FAudioMixerWasapi::OnDefaultRenderDeviceChanged

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 173 · function

```
void Audio::FAudioMixerWasapi::OnDefaultRenderDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

AST · строки 173–212

```
184 Если (InAudioDeviceRole == EAudioDeviceRole::Console || InAudioDeviceRole == EAudioDeviceRole::Communications)
186   Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi: Changing default audio render device to new device: Role=%ls, DeviceName=%ls, InstanceID=%d", Audio::ToString(InAudioDeviceRole), *WasapiWinNotificationClient->GetFriendlyName(DeviceId), InstanceID)
192   Объявляет — FString DeviceIdForSwap;
193   Ветка препроцессора — #if PLATFORM_WINDOWS
194     Записывает в DeviceIdForSwap значение DeviceId
195     Ветка препроцессора — #else
196       Если (IAudioPlatformDeviceInfoCache* Cache = GetDeviceInfoCache())
198         Записывает в DeviceIdForSwap значение Cache->GetDefaultOutputDevice(GetDefaultDeviceRole()).ToString()
202   Если (GetIsListeningForDeviceEvents())
204     Вызывает RequestDeviceSwap(DeviceIdForSwap, /* force */true, TEXT("FAudioMixerWasapi::OnDefaultRenderDeviceChanged"))
208 Если (UAudioDeviceNotificationSubsystem* AudioDeviceNotifSubsystem = UAudioDeviceNotificationSubsystem::Get())
210   Вызывает AudioDeviceNotifSubsystem->OnDefaultRenderDeviceChanged(InAudioDeviceRole, DeviceId)
```

<a id="sym-1603326"></a>

## Audio::FAudioMixerWasapi::OnDeviceAdded

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 214 · function

```
void Audio::FAudioMixerWasapi::OnDeviceAdded(const FString & DeviceId,bool bIsRenderDevice)
```

AST · строки 214–242

```
217 Если (!bIsRenderDevice)
219   Завершает вызов без значения
224 Объявляет — const FString AudioDeviceId = GetOriginalAudioDeviceId();
225 Если (AudioStreamInfo.DeviceInfo.DeviceId != AudioDeviceId && DeviceId == AudioDeviceId)
227   Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi: Original audio device re-added. Moving audio back to original audio device: DeviceName=%ls, bRenderDevice=%d, InstanceID=%d", *WasapiWinNotificationClient->GetFriendlyName(*AudioDeviceId), (int32)bIsRenderDevice, InstanceID)
232   Если (GetIsListeningForDeviceEvents())
234     Вызывает RequestDeviceSwap(AudioDeviceId, /*force */ true, TEXT("FAudioMixerWasapi::OnDeviceAdded"))
238 Если (UAudioDeviceNotificationSubsystem* AudioDeviceNotifSubsystem = UAudioDeviceNotificationSubsystem::Get())
240   Вызывает AudioDeviceNotifSubsystem->OnDeviceAdded(DeviceId, bIsRenderDevice)
```

<a id="sym-1603327"></a>

## Audio::FAudioMixerWasapi::OnDeviceRemoved

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 244 · function

```
void Audio::FAudioMixerWasapi::OnDeviceRemoved(const FString & DeviceId,bool bIsRenderDevice)
```

AST с фрагментами · строки 244–281

```
247 Если (!bIsRenderDevice)
249   Завершает вызов без значения
253 Если (AudioStreamInfo.DeviceInfo.DeviceId == DeviceId)
255   Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi: Audio device removed [%ls], falling back to other windows default device. bIsRenderDevice=%d, InstanceID=%d", *WasapiWinNotificationClient->GetFriendlyName(DeviceId), (int32)bIsRenderDevice, InstanceID)
260   Если (GetIsListeningForDeviceEvents())
262     Вызывает RequestDeviceSwap(TEXT(""), /* force */ true, TEXT("FAudioMixerWasapi::OnDeviceRemoved"))
264   Ветка препроцессора — #if PLATFORM_WINDOWS
265     Объявляет — else if (IsAudioServiceAvailable() && !IsAudsrvCurrentlyRunning())
270     Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::OnDeviceRemoved: pinned device [%ls] removed and audsrv is not RUNNING; publishing unavailable flag. InstanceID=%d", *DeviceId, InstanceID)
272     Вызывает bAudioServiceAvailable.store(false, std::memory_order_release)
277 Если (UAudioDeviceNotificationSubsystem* AudioDeviceNotifySubsystem = UAudioDeviceNotificationSubsystem::Get())
279   Вызывает AudioDeviceNotifySubsystem->OnDeviceRemoved(DeviceId, bIsRenderDevice)
```

<a id="sym-1603328"></a>

## Audio::FAudioMixerWasapi::OnDeviceStateChanged

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 283 · function

```
void Audio::FAudioMixerWasapi::OnDeviceStateChanged(const FString & DeviceId,const EAudioDeviceState InState,bool bIsRenderDevice)
```

AST с фрагментами · строки 283–332

```
286 Если (!bIsRenderDevice)
288   Завершает вызов без значения
293 Если (AudioStreamInfo.DeviceInfo.DeviceId == DeviceId && !AudioStreamInfo.DeviceInfo.bIsSystemDefault && (InState == EAudioDeviceState::Disabled || InState == EAudioDeviceState::NotPresent || InState == EAudioDeviceState::Unplugged))
296   Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::OnDeviceStateChanged: Audio device not available [%ls], falling back to other windows default device. InState=%d, bIsRenderDevice=%d, InstanceID=%d", *WasapiWinNotificationClient->GetFriendlyName(DeviceId), (int32)InState, (int32)bIsRenderDevice, InstanceID)
301   Если (GetIsListeningForDeviceEvents())
303     Объявляет — FString DefaultDeviceId;
304     Если (IAudioPlatformDeviceInfoCache* Cache = GetDeviceInfoCache())
306       Объявляет — const FName DeviceIdName = Cache->GetDefaultOutputDevice(GetDefaultDeviceRole());
307       Если (DeviceIdName != NAME_None)
309         Записывает в DefaultDeviceId значение DeviceIdName.ToString()
313     Вызывает RequestDeviceSwap(DefaultDeviceId, /* force */ true, TEXT("FAudioMixerWasapi::OnDeviceStateChanged"))
315   Ветка препроцессора — #if PLATFORM_WINDOWS
316     Объявляет — else if (IsAudioServiceAvailable() && !IsAudsrvCurrentlyRunning())
321     Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::OnDeviceStateChanged: pinned device [%ls] went unavailable and audsrv is not RUNNING; publishing unavailable flag. InstanceID=%d", *DeviceId, InstanceID)
323     Вызывает bAudioServiceAvailable.store(false, std::memory_order_release)
328 Если (UAudioDeviceNotificationSubsystem* AudioDeviceNotifySubsystem = UAudioDeviceNotificationSubsystem::Get())
330   Вызывает AudioDeviceNotifySubsystem->OnDeviceStateChanged(DeviceId, InState, bIsRenderDevice)
```

<a id="sym-1603329"></a>

## Audio::FAudioMixerWasapi::OnFormatChanged

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 334 · function

```
void Audio::FAudioMixerWasapi::OnFormatChanged(const FString & InDeviceId,const FFormatChangedData & InFormat)
```

AST · строки 334–371

```
336 Объявляет — bool bShouldSwapToThisDevice = false;
340 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
343 Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::SwappingDevice)
345   Если (DeviceSwapContext.IsValid())
347     Если (DeviceSwapContext->NewDevice.IsSet())
349       Если (DeviceSwapContext->NewDevice->DeviceId.Equals(InDeviceId))
351         Записывает в bShouldSwapToThisDevice значение true
357 Иначе
357   Если (AudioStreamInfo.DeviceInfo.DeviceId == InDeviceId)
359     Записывает в bShouldSwapToThisDevice значение true
363 Если (bShouldSwapToThisDevice)
365   Объявляет — constexpr bool bForceDeviceSwap = true;
366   Объявляет — const FString SwapReason = FString::Printf(TEXT("FAudioMixerWasapi - OnFormatChange for live audio device"));
369   Вызывает RequestDeviceSwap(InDeviceId, bForceDeviceSwap, *SwapReason)
```

<a id="sym-1603330"></a>

## Audio::FAudioMixerWasapi::GetDeviceId

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 373 · function

```
FString Audio::FAudioMixerWasapi::GetDeviceId() const
```

AST · строки 373–376

```
375 Возвращает AudioStreamInfo.DeviceInfo.DeviceId
```

<a id="sym-1603331"></a>

## Audio::FAudioMixerWasapi::GetMMDevice

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 378 · function

```
TComPtr<IMMDevice> Audio::FAudioMixerWasapi::GetMMDevice(const FString & InDeviceID) const
```

AST · строки 378–392

```
380 Если (WasapiWinNotificationClient)
382   Если (TComPtr<IMMDevice> Device = WasapiWinNotificationClient->GetDevice(InDeviceID))
384     Возвращает Device
387   Вызывает UE_LOGF(LogAudioMixer, Warning, "FAudioMixerWasapi::GetMMDevice: OS cannot resolve DeviceID='%ls'", *InDeviceID)
388   Вызывает UpdateCacheFromFailedDevice(InDeviceID)
391 Возвращает TComPtr<IMMDevice>()
```

<a id="sym-1603332"></a>

## Audio::FAudioMixerWasapi::UpdateCacheFromFailedDevice

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 394 · function

```
void Audio::FAudioMixerWasapi::UpdateCacheFromFailedDevice(const FString & InDeviceID) const
```

AST · строки 394–418

```
398 Если (IAudioPlatformDeviceInfoCache* Cache = GetDeviceInfoCache())
400   Если (bWasapiRefreshCacheOnGetFailureCVar)
402     Вызывает Cache->Refresh()
404   Иначе
404     Если (bWasapiInvalidateDeviceOnGetFailureCVar && !InDeviceID.IsEmpty())
409       Объявляет — FWindowsMMDeviceCache* DeviceCache = static_cast<FWindowsMMDeviceCache*>(Cache);
410       Вызывает DeviceCache->InvalidateDevice(FName(*InDeviceID))
412       Объявляет — const double RefreshStartTime = FPlatformTime::Seconds();
413       Вызывает DeviceCache->OnDeviceAdded(InDeviceID, /*bIsRender*/ true)
414       Вызывает UE_LOGF(LogAudioMixer, Display, "FAudioMixerWasapi::UpdateCacheFromFailedDevice: targeted re-read of '%ls' took %.2f ms", *InDeviceID, (FPlatformTime::Seconds() - RefreshStartTime) * 1000.0)
```

<a id="sym-1603333"></a>

## Audio::FAudioMixerWasapi::ExtractAggregateDeviceName

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceListener.cpp, строка 420 · function

```
FString Audio::FAudioMixerWasapi::ExtractAggregateDeviceName(const FString & InName) const
```

Возвращает результат FWindowsMMDeviceCache::ExtractAggregateDeviceName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает FWindowsMMDeviceCache::ExtractAggregateDeviceName(InName)
```

<a id="sym-1603334"></a>

## Audio::FAudioMixerWasapiRunnable::FAudioMixerWasapiRunnable

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.cpp, строка 12 · function

```
Audio::FAudioMixerWasapiRunnable::FAudioMixerWasapiRunnable(const TFunction<void ()> & InDeviceRenderCallback,HANDLE & OutEventHandle)
```

AST · строки 12–19

```
12 Инициализирует — : DeviceRenderCallback(InDeviceRenderCallback)
15 Если (CreateEventHandles())
17   Записывает в OutEventHandle значение EventHandles[0]
```

<a id="sym-1603335"></a>

## Audio::FAudioMixerWasapiRunnable::FAudioMixerWasapiRunnable

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.cpp, строка 21 · function

```
Audio::FAudioMixerWasapiRunnable::FAudioMixerWasapiRunnable(const TFunction<void ()> & InDeviceRenderCallback,TArray<HANDLE> & OutEventHandles,const int32 InNumRequestedHandles)
```

AST · строки 21–28

```
21 Инициализирует — : DeviceRenderCallback(InDeviceRenderCallback)
24 Если (CreateEventHandles(InNumRequestedHandles))
26   Записывает в OutEventHandles значение EventHandles
```

<a id="sym-1603336"></a>

## Audio::FAudioMixerWasapiRunnable::CreateEventHandles

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.cpp, строка 30 · function

```
bool Audio::FAudioMixerWasapiRunnable::CreateEventHandles(const uint32 InNumRequestedHandles)
```

AST · строки 30–56

```
32 Объявляет — uint32 NumHandles = InNumRequestedHandles;
33 Если (NumHandles > MAXIMUM_WAIT_OBJECTS)
35   Записывает в NumHandles значение MAXIMUM_WAIT_OBJECTS
36   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FAudioMixerWasapiRunnable::CreateEventHandles requested %d handles which exceeds max supported. Clamping to %d. ", InNumRequestedHandles, MAXIMUM_WAIT_OBJECTS)
39 Вызывает EventHandles.SetNumZeroed(NumHandles)
41 Цикл — for (uint32 Index = 0; Index < NumHandles; ++Index)
45   Объявляет — HANDLE EventHandle = ::CreateEvent(nullptr, 0, 0, nullptr);
46   Если (EventHandle == nullptr)
48     Вызывает EventHandles.Reset()
49     Возвращает false
52   Записывает в EventHandles[Index] значение EventHandle
55 Возвращает true
```

<a id="sym-1603337"></a>

## Audio::FAudioMixerWasapiRunnable::Run

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.cpp, строка 58 · function

```
uint32 Audio::FAudioMixerWasapiRunnable::Run()
```

AST · строки 58–85

```
60 Записывает в bIsRunning значение true
62 Объявляет — FScopedCoInitialize ScopedCoInitialize;
64 Объявляет — const uint32 NumHandles = EventHandles.Num();
65 Объявляет — const HANDLE* Handles = EventHandles.GetData();
67 Цикл с условием — while (bIsRunning.load())
69   Объявляет — static constexpr uint32 TimeoutInMs = 1000;
73   Объявляет — uint32 Result = ::WaitForMultipleObjects(NumHandles, Handles, true, TimeoutInMs);
74   Если (Result == WAIT_TIMEOUT)
76     Операция — ++OutputStreamTimeoutsDetected
78   Иначе
78     Если (Result >= WAIT_OBJECT_0 && Result < (WAIT_OBJECT_0 + NumHandles))
80       Вызывает DeviceRenderCallback()
84 Возвращает 0
```

<a id="sym-1603338"></a>

## Audio::FAudioMixerWasapiRunnable::Stop

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.cpp, строка 87 · function

```
void Audio::FAudioMixerWasapiRunnable::Stop()
```

AST · строки 87–107

```
89 Записывает в bIsRunning значение false
95 Перебор — for (HANDLE Handle : EventHandles)
97   Если (Handle != nullptr)
99     Вызывает ::SetEvent(Handle)
103 Если (OutputStreamTimeoutsDetected > 0)
105   Вызывает UE_LOGF(LogAudioMixerWasapi, Display, "FAudioMixerWasapiRunnable::Stop render stream reported %d timeouts", OutputStreamTimeoutsDetected)
```

<a id="sym-1603339"></a>

## Audio::FAudioMixerWasapiDeviceThread::FAudioMixerWasapiDeviceThread

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.cpp, строка 109 · function

```
Audio::FAudioMixerWasapiDeviceThread::FAudioMixerWasapiDeviceThread(const TFunction<void ()> & InDeviceRenderCallback,HANDLE & OutEventHandle)
```

AST · строки 109–112

```
109 Инициализирует — : DeviceRenderRunnable(MakeUnique<FAudioMixerWasapiRunnable>(InDeviceRenderCallback, OutEventHandle))
111 Пустое тело функции.
```

<a id="sym-1603340"></a>

## Audio::FAudioMixerWasapiDeviceThread::FAudioMixerWasapiDeviceThread

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.cpp, строка 114 · function

```
Audio::FAudioMixerWasapiDeviceThread::FAudioMixerWasapiDeviceThread(const TFunction<void ()> & InDeviceRenderCallback,TArray<HANDLE> & OutEventHandles,const int32 InNumRequestedHandles)
```

AST · строки 114–117

```
114 Инициализирует — : DeviceRenderRunnable(MakeUnique<FAudioMixerWasapiRunnable>(InDeviceRenderCallback, OutEventHandles, InNumRequestedHandles))
116 Пустое тело функции.
```

<a id="sym-1603341"></a>

## Audio::FAudioMixerWasapiDeviceThread::Start

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.cpp, строка 119 · function

```
bool Audio::FAudioMixerWasapiDeviceThread::Start()
```

AST · строки 119–126

```
121 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Audio::FAudioMixerWasapiDeviceThread::Start)
122 Вызывает check(DeviceRenderThread == nullptr)
124 Записывает в DeviceRenderThread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(DeviceRenderRunnable.Get(), *FString::Printf(TEXT("AudioDeviceThread(%d)"), ++AudioDeviceThreadCounter), 0, TPri_TimeCritical))
125 Возвращает DeviceRenderThread.IsValid()
```

<a id="sym-1603342"></a>

## Audio::FAudioMixerWasapiDeviceThread::Stop

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.cpp, строка 128 · function

```
void Audio::FAudioMixerWasapiDeviceThread::Stop()
```

AST · строки 128–138

```
130 Если (DeviceRenderThread.IsValid())
132   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Audio::FAudioMixerWasapiDeviceThread::Stop)
134   Объявляет — bool bShouldWait = true;
135   Вызывает DeviceRenderThread->Kill(bShouldWait)
136   Вызывает DeviceRenderThread.Reset()
```

<a id="sym-1603343"></a>

## Audio::FAudioMixerWasapiDeviceThread::Abort

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.cpp, строка 140 · function

```
void Audio::FAudioMixerWasapiDeviceThread::Abort()
```

AST · строки 140–152

```
142 Если (DeviceRenderThread.IsValid())
144   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Audio::FAudioMixerWasapiDeviceThread::Abort)
148   Объявляет — bool bShouldWait = true;
149   Вызывает DeviceRenderThread->Kill(bShouldWait)
150   Вызывает DeviceRenderThread.Reset()
```

<a id="sym-1603344"></a>

## Audio::FAudioMixerWasapiRunnable::FAudioMixerWasapiRunnable

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 33 · prototype

```
Audio::FAudioMixerWasapiRunnable::FAudioMixerWasapiRunnable()
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1603345"></a>

## Audio::FAudioMixerWasapiRunnable::FAudioMixerWasapiRunnable

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 38 · prototype

```
Audio::FAudioMixerWasapiRunnable::FAudioMixerWasapiRunnable(const TFunction<void ()> & InDeviceRenderCallback,HANDLE & OutEventHandle)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603334)

Комментарий исходника

```
FAudioMixerWasapiRunnable
```

<a id="sym-1603346"></a>

## Audio::FAudioMixerWasapiRunnable::FAudioMixerWasapiRunnable

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 43 · prototype

```
Audio::FAudioMixerWasapiRunnable::FAudioMixerWasapiRunnable(const TFunction<void ()> & InDeviceRenderCallback,TArray<HANDLE> & OutEventHandles,const int32 InNumRequestedHandles)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603335)

Комментарий исходника

```
FAudioMixerWasapiRunnable
```

<a id="sym-1603347"></a>

## Audio::FAudioMixerWasapiRunnable::~FAudioMixerWasapiRunnable

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 46 · prototype

```
Audio::FAudioMixerWasapiRunnable::~FAudioMixerWasapiRunnable()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603348"></a>

## Audio::FAudioMixerWasapiRunnable::Run

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 49 · prototype

```
uint32 Audio::FAudioMixerWasapiRunnable::Run()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603337)

Комментарий исходника

```
Begin FRunnable overrides
```

<a id="sym-1603349"></a>

## Audio::FAudioMixerWasapiRunnable::Stop

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 50 · prototype

```
void Audio::FAudioMixerWasapiRunnable::Stop()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603338)

<a id="sym-1603350"></a>

## Audio::FAudioMixerWasapiRunnable::CreateEventHandles

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 72 · prototype

```
bool Audio::FAudioMixerWasapiRunnable::CreateEventHandles(const uint32 InNumRequestedHandles=1)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603336)

<a id="sym-1603351"></a>

## Audio::FAudioMixerWasapiDeviceThread::FAudioMixerWasapiDeviceThread

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 81 · prototype

```
Audio::FAudioMixerWasapiDeviceThread::FAudioMixerWasapiDeviceThread()
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1603352"></a>

## Audio::FAudioMixerWasapiDeviceThread::FAudioMixerWasapiDeviceThread

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 86 · prototype

```
Audio::FAudioMixerWasapiDeviceThread::FAudioMixerWasapiDeviceThread(const TFunction<void ()> & InDeviceRenderCallback,HANDLE & OutEventHandle)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603339)

Комментарий исходника

```
FAudioMixerWasapiDeviceThread
```

<a id="sym-1603353"></a>

## Audio::FAudioMixerWasapiDeviceThread::FAudioMixerWasapiDeviceThread

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 91 · prototype

```
Audio::FAudioMixerWasapiDeviceThread::FAudioMixerWasapiDeviceThread(const TFunction<void ()> & InDeviceRenderCallback,TArray<HANDLE> & OutEventHandles,const int32 InNumRequestedHandles)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603340)

Комментарий исходника

```
FAudioMixerWasapiDeviceThread
```

<a id="sym-1603354"></a>

## Audio::FAudioMixerWasapiDeviceThread::Start

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 98 · prototype

```
bool Audio::FAudioMixerWasapiDeviceThread::Start()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603341)

Комментарий исходника

```
Start - Creates the FRunnableThread object which immediately begins running the FAudioMixerWasapiRunnable member.

@return - Boolean indicating of the thread was successfully created.
```

<a id="sym-1603355"></a>

## Audio::FAudioMixerWasapiDeviceThread::Stop

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 103 · prototype

```
void Audio::FAudioMixerWasapiDeviceThread::Stop()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603342)

Комментарий исходника

```
Stop - Gracefully shuts down the thread.
```

<a id="sym-1603356"></a>

## Audio::FAudioMixerWasapiDeviceThread::Abort

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiDeviceThread.h, строка 109 · prototype

```
void Audio::FAudioMixerWasapiDeviceThread::Abort()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603343)

Комментарий исходника

```
Abort - Performs non-graceful shutdown of thread which will close the underlying thread handle 
without waiting for it to finish.
```

<a id="sym-1603357"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioMixerWasapi,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1603358"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioMixerWasapi)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1603359"></a>

## FAudioMixerModuleWasapi::StartupModule

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiModule.cpp, строка 12 · function

```
void FAudioMixerModuleWasapi::StartupModule()
```

AST · строки 12–19

```
14 Вызывает IAudioDeviceModule::StartupModule()
16 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("AudioMixer"))
17 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("AudioMixerCore"))
18 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("WindowsMMDeviceEnumeration"))
```

<a id="sym-1603360"></a>

## FAudioMixerModuleWasapi::IsAudioMixerModule

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiModule.cpp, строка 21 · function

```
bool FAudioMixerModuleWasapi::IsAudioMixerModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–24

```
23 Возвращает true
```

<a id="sym-1603361"></a>

## FAudioMixerModuleWasapi::CreateAudioMixerPlatformInterface

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiModule.cpp, строка 26 · function

```
Audio::IAudioMixerPlatformInterface * FAudioMixerModuleWasapi::CreateAudioMixerPlatformInterface()
```

AST · строки 26–29

```
28 Возвращает new Audio::FAudioMixerWasapi()
```

<a id="sym-1603362"></a>

## IMPLEMENT_MODULE

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FAudioMixerModuleWasapi,AudioMixerWasapi)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1603363"></a>

## FAudioMixerModuleWasapi::StartupModule

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiModule.h, строка 11 · prototype

```
void FAudioMixerModuleWasapi::StartupModule()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603359)

<a id="sym-1603364"></a>

## FAudioMixerModuleWasapi::IsAudioMixerModule

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiModule.h, строка 12 · prototype

```
bool FAudioMixerModuleWasapi::IsAudioMixerModule() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603360)

<a id="sym-1603365"></a>

## FAudioMixerModuleWasapi::CreateAudioMixerPlatformInterface

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiModule.h, строка 13 · prototype

```
Audio::IAudioMixerPlatformInterface * FAudioMixerModuleWasapi::CreateAudioMixerPlatformInterface()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603361)

<a id="sym-1603366"></a>

## Audio::FAudioMixerWasapiRenderStream::GetMinimumBufferSize

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.cpp, строка 20 · function

```
uint32 Audio::FAudioMixerWasapiRenderStream::GetMinimumBufferSize(const uint32 InSampleRate)
```

AST · строки 20–25

```
24 Возвращает InSampleRate / 100
```

<a id="sym-1603367"></a>

## Audio::FAudioMixerWasapiRenderStream::FAudioMixerWasapiRenderStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.cpp, строка 27 · function

```
Audio::FAudioMixerWasapiRenderStream::FAudioMixerWasapiRenderStream()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1603368"></a>

## Audio::FAudioMixerWasapiRenderStream::~FAudioMixerWasapiRenderStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.cpp, строка 31 · function

```
Audio::FAudioMixerWasapiRenderStream::~FAudioMixerWasapiRenderStream()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1603369"></a>

## Audio::FAudioMixerWasapiRenderStream::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.cpp, строка 35 · function

```
bool Audio::FAudioMixerWasapiRenderStream::InitializeHardware(const FWasapiRenderStreamParams & InParams)
```

AST · строки 35–195

```
37 Объявляет — TComPtr<IMMDevice> MMDevice = InParams.MMDevice;
39 Если (!MMDevice)
41   Вызывает UE_LOGF(LogAudioMixerWasapi, Error, "InitializeHardware null MMDevice")
42   Возвращает false
45 Объявляет — TComPtr<IAudioClient2> TempAudioClient;
46 Объявляет — HRESULT Result = MMDevice->Activate(__uuidof(IAudioClient2), CLSCTX_INPROC_SERVER, nullptr, IID_PPV_ARGS_Helper(&TempAudioClient));
47 Если (FAILED(Result))
49   Вызывает UE_LOGF(LogAudioMixerWasapi, Error, "OpenAudioStream failed IMMDevice::Activate %ls", *AudioClientErrorToFString(Result))
50   Возвращает false
53 Ветка препроцессора — #if PLATFORM_WINDOWS
54   Объявляет — AudioClientProperties ClientProperties = {};
55   Записывает в ClientProperties.cbSize значение sizeof(AudioClientProperties)
56   Записывает в ClientProperties.bIsOffload значение false
57   Записывает в ClientProperties.eCategory значение AudioCategory_GameEffects
58   Записывает в ClientProperties.Options значение AUDCLNT_STREAMOPTIONS_RAW
61   Записывает в Result значение TempAudioClient->SetClientProperties(&ClientProperties)
62   Если (FAILED(Result))
65     Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "InitializeHardware failed SetClientProperties %ls", *AudioClientErrorToFString(Result))
69 Объявляет — WAVEFORMATEX* MixFormat = nullptr;
70 Записывает в Result значение TempAudioClient->GetMixFormat(&MixFormat)
71 Если (FAILED(Result) || !MixFormat)
73   Вызывает UE_LOGF(LogAudioMixerWasapi, Error, "OpenAudioStream failed IAudioClient::GetMixFormat MixFormat: 0x%llx Result: %ls", (uint64)MixFormat, *AudioClientErrorToFString(Result))
74   Возвращает false
77 Объявляет — FWasapiAudioFormat StreamFormat(FMath::Min<int32>(MixFormat->nChannels, AUDIO_MIXER_MAX_OUTPUT_CHANNELS), InParams.SampleRate, EWasapiAudioEncoding::FLOATING_POINT_32);
79 Если (MixFormat)
81   Вызывает ::CoTaskMemFree(MixFormat)
82   Записывает в MixFormat значение nullptr
85 Объявляет — REFERENCE_TIME DevicePeriodRefTime = 0;
90 Записывает в Result значение TempAudioClient->GetDevicePeriod(&DevicePeriodRefTime, nullptr)
91 Если (FAILED(Result))
93   Вызывает UE_LOGF(LogAudioMixerWasapi, Error, "OpenAudioStream failed IAudioClient::GetDevicePeriod %ls", *AudioClientErrorToFString(Result))
94   Возвращает false
97 Записывает в DefaultDevicePeriod значение FWasapiAudioUtils::RefTimeToFrames(DevicePeriodRefTime, InParams.SampleRate)
98 Если (DefaultDevicePeriod == 0)
100   Вызывает UE_LOGF(LogAudioMixerWasapi, Error, "OpenAudioStream failed DefaultDevicePeriod = %d", DefaultDevicePeriod)
101   Возвращает false
105 Объявляет — bool bRoundUpFramesToRequest = false;
106 Объявляет — uint32 BufferFramesToRequest = InParams.NumFrames;
108 Если (BufferFramesToRequest < DefaultDevicePeriod)
110   Если (DefaultDevicePeriod % BufferFramesToRequest == 0)
114     Записывает в BufferFramesToRequest значение DefaultDevicePeriod
116   Иначе
120     Записывает в bRoundUpFramesToRequest значение true
123 Иначе
123   Если (BufferFramesToRequest > DefaultDevicePeriod && (BufferFramesToRequest % DefaultDevicePeriod != 0))
127     Записывает в bRoundUpFramesToRequest значение true
132 Если (bRoundUpFramesToRequest)
135   Объявляет — uint32 Multiple = FMath::CeilToInt32(static_cast<float>(BufferFramesToRequest + DefaultDevicePeriod - 1) / DefaultDevicePeriod);
136   Записывает в BufferFramesToRequest значение DefaultDevicePeriod * Multiple
138 Объявляет — REFERENCE_TIME DesiredBufferDuration = FWasapiAudioUtils::FramesToRefTime(BufferFramesToRequest, InParams.SampleRate);
140 Вызывает UE_LOGF(LogAudioMixerWasapi, Log, "FAudioMixerWasapiRenderStream::InitializeHardware DefaultDevicePeriod: %d requesting buffer size: %d", DefaultDevicePeriod, BufferFramesToRequest)
143 Объявляет — constexpr REFERENCE_TIME Periodicity = 0;
146 Объявляет — uint32 Flags = AUDCLNT_STREAMFLAGS_EVENTCALLBACK;
148 Если (InParams.SampleRate != InParams.HardwareDeviceInfo.SampleRate)
150   Обновляет Flags операцией |= с AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
151   Если (UseDefaultQualitySRC_CVar)
153     Обновляет Flags операцией |= с AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY
156   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "Sample rate mismatch. Engine sample rate: %d Device sample rate: %d", InParams.SampleRate, InParams.HardwareDeviceInfo.SampleRate)
157   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "Device level sample rate conversion will be used.")
160 Записывает в Result значение TempAudioClient->Initialize(AUDCLNT_SHAREMODE_SHARED, Flags, DesiredBufferDuration, Periodicity, StreamFormat.GetWaveFormat(), nullptr)
161 Если (FAILED(Result))
163   Вызывает UE_LOGF(LogAudioMixerWasapi, Error, "OpenAudioStream failed IAudioClient::Initialize %ls", *AudioClientErrorToFString(Result))
164   Возвращает false
167 Записывает в Result значение TempAudioClient->GetBufferSize(&NumFramesPerDeviceBuffer)
168 Если (FAILED(Result))
170   Вызывает UE_LOGF(LogAudioMixerWasapi, Error, "OpenAudioStream failed IAudioClient::GetBufferSize %ls", *AudioClientErrorToFString(Result))
171   Возвращает false
177 Объявляет — const int32 AudioMixerNumChannels = InParams.HardwareDeviceInfo.NumChannels;
178 Объявляет — const int32 RenderStreamHardwareChannels = StreamFormat.GetNumChannels();
179 Вызывает UE_LOGF(LogAudioMixerWasapi, Display, "FAudioMixerWasapiRenderStream::InitializeHardware audio mixer requested num channels: %d, Wasapi render stream hardware supports num channels: %d", AudioMixerNumChannels, RenderStreamHardwareChannels)
181 Если (AudioMixerNumChannels != RenderStreamHardwareChannels)
183   Вызывает InitializeDownmixBuffers(AudioMixerNumChannels, InParams.NumFrames, StreamFormat)
186 Записывает в AudioClient значение MoveTemp(TempAudioClient)
187 Записывает в AudioFormat значение StreamFormat
188 Записывает в RenderStreamParams значение InParams
190 Вызывает bIsInitialized.store(true, std::memory_order_release)
192 Вызывает UE_LOGF(LogAudioMixerWasapi, Display, "FAudioMixerWasapiRenderStream::InitializeHardware succeeded with sample rate: %d, buffer period: %d", InParams.SampleRate, InParams.NumFrames)
194 Возвращает true
```

<a id="sym-1603370"></a>

## Audio::FAudioMixerWasapiRenderStream::TeardownHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.cpp, строка 197 · function

```
bool Audio::FAudioMixerWasapiRenderStream::TeardownHardware()
```

AST · строки 197–213

```
199 Если (!bIsInitialized.load(std::memory_order_acquire))
201   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FAudioMixerWasapiRenderStream::TeardownHardware failed...not initialized. ")
202   Возвращает false
205 Вызывает RenderClient.Reset()
206 Вызывает AudioClient.Reset()
208 Вызывает bIsInitialized.store(false, std::memory_order_release)
210 Вызывает UE_LOGF(LogAudioMixerWasapi, Verbose, "FAudioMixerWasapiRenderStream::TeardownHardware succeeded")
212 Возвращает true
```

<a id="sym-1603371"></a>

## Audio::FAudioMixerWasapiRenderStream::IsInitialized

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.cpp, строка 215 · function

```
bool Audio::FAudioMixerWasapiRenderStream::IsInitialized() const
```

Возвращает результат bIsInitialized.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает bIsInitialized.load(std::memory_order_acquire)
```

<a id="sym-1603372"></a>

## Audio::FAudioMixerWasapiRenderStream::InitializeDownmixBuffers

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.cpp, строка 220 · function

```
void Audio::FAudioMixerWasapiRenderStream::InitializeDownmixBuffers(const int32 InNumInputChannels,const int32 InNumFrames,const FWasapiAudioFormat & InAudioOutputFormat)
```

AST · строки 220–253

```
222 Вызывает UE_LOGF(LogAudioMixerWasapi, Display, "FAudioMixerWasapiRenderStream: Initializing mono downmix buffer")
225 Вызывает check(InAudioOutputFormat.GetEncoding() == EWasapiAudioEncoding::FLOATING_POINT_32)
227 Объявляет — int32 StreamFormatNumChannels = InAudioOutputFormat.GetNumChannels();
229 Вызывает DownmixScratchBuffer.Reset()
230 Вызывает DownmixScratchBuffer.AddUninitialized(InNumFrames * StreamFormatNumChannels)
232 Вызывает MixdownGainsMap.Reset()
237 Если (InNumInputChannels == 2 && StreamFormatNumChannels == 8)
239   Записывает в MixdownGainsMap значение { 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f }
242 Иначе
245   Объявляет — const float DownmixGain = 1.0f / StreamFormatNumChannels;
248   Цикл — for (int32 Index = 0; Index < InNumInputChannels * StreamFormatNumChannels; ++Index)
250     Вызывает MixdownGainsMap.Add(DownmixGain)
```

<a id="sym-1603373"></a>

## Audio::FAudioMixerWasapiRenderStream::GetNumFrames

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.cpp, строка 255 · function

```
int32 Audio::FAudioMixerWasapiRenderStream::GetNumFrames(const int32 InNumRequestedFrames) const
```

AST · строки 255–258

```
257 Возвращает InNumRequestedFrames
```

<a id="sym-1603374"></a>

## Audio::FAudioMixerWasapiRenderStream::OpenAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.cpp, строка 260 · function

```
bool Audio::FAudioMixerWasapiRenderStream::OpenAudioStream(const FWasapiRenderStreamParams & InParams,HANDLE InEventHandle)
```

AST · строки 260–313

```
262 Объявляет — EAudioOutputStreamState::Type CurrStreamState = StreamState.load(std::memory_order_acquire);
263 Если (CurrStreamState != EAudioOutputStreamState::Closed)
265   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FAudioMixerWasapiRenderStream::OpenAudioStream stream not in closed sate. CurrStreamState: %d", CurrStreamState)
266   Возвращает false
269 Если (InParams.HardwareDeviceInfo.DeviceId != RenderStreamParams.HardwareDeviceInfo.DeviceId)
271   Если (!InitializeHardware(InParams))
273     Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "OpenAudioStream failed InitAudioClient")
274     Возвращает false
278 Если (InEventHandle == nullptr)
280   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "OpenAudioStream null EventHandle")
281   Возвращает false
284 Объявляет — HRESULT Result = AudioClient->SetEventHandle(InEventHandle);
285 Если (FAILED(Result))
287   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "OpenAudioStream failed IAudioClient::SetEventHandle %ls", *AudioClientErrorToFString(Result))
288   Возвращает false
291 Объявляет — TComPtr<IAudioRenderClient> TempRenderClient;
292 Записывает в Result значение AudioClient->GetService(__uuidof(IAudioRenderClient), IID_PPV_ARGS_Helper(&TempRenderClient))
293 Если (FAILED(Result))
295   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "OpenAudioStream failed IAudioClient::GetService IAudioRenderClient %ls", *AudioClientErrorToFString(Result))
296   Возвращает false
299 Записывает в RenderClient значение MoveTemp(TempRenderClient)
303 Объявляет — const EAudioOutputStreamState::Type OriginalState = CurrStreamState;
304 Если (!ensure(StreamState.compare_exchange_strong(CurrStreamState, EAudioOutputStreamState::Open, std::memory_order_release, std::memory_order_relaxed)))
306   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FAudioMixerWasapiRenderStream::OpenAudioStream StreamState modified during open. OriginalState: %d CurrStreamState: %d", OriginalState, CurrStreamState)
307   Возвращает false
310 Вызывает UE_LOGF(LogAudioMixerWasapi, Verbose, "FAudioMixerWasapiRenderStream::OpenAudioStream succeeded with SampeRate: %d, NumFrames: %d", InParams.SampleRate, InParams.NumFrames)
312 Возвращает true
```

<a id="sym-1603375"></a>

## Audio::FAudioMixerWasapiRenderStream::CloseAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.cpp, строка 315 · function

```
bool Audio::FAudioMixerWasapiRenderStream::CloseAudioStream()
```

AST · строки 315–339

```
317 Объявляет — EAudioOutputStreamState::Type CurrStreamState = StreamState.load(std::memory_order_acquire);
318 Если (!bIsInitialized.load(std::memory_order_acquire) || CurrStreamState == EAudioOutputStreamState::Closed)
320   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FAudioMixerWasapiRenderStream::CloseAudioStream stream in unexpected state. bIsInitialized: %d CurrStreamState: %d", bIsInitialized.load(std::memory_order_relaxed), CurrStreamState)
322   Возвращает false
325 Если (CurrStreamState == EAudioOutputStreamState::Running)
327   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FAudioMixerWasapiRenderStream::CloseAudioStream stream appears to be running. StopAudioStream() must be called prior to closing.")
328   Возвращает false
331 Объявляет — const EAudioOutputStreamState::Type OriginalState = CurrStreamState;
332 Если (!ensure(StreamState.compare_exchange_strong(CurrStreamState, EAudioOutputStreamState::Closed, std::memory_order_release, std::memory_order_relaxed)))
334   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FAudioMixerWasapiRenderStream::CloseAudioStream StreamState modified during close. OriginalState: %d CurrStreamState: %d", OriginalState, CurrStreamState)
335   Возвращает false
338 Возвращает true
```

<a id="sym-1603376"></a>

## Audio::FAudioMixerWasapiRenderStream::StartAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.cpp, строка 341 · function

```
bool Audio::FAudioMixerWasapiRenderStream::StartAudioStream()
```

AST · строки 341–368

```
343 Объявляет — EAudioOutputStreamState::Type CurrStreamState = StreamState.load(std::memory_order_acquire);
344 Если (CurrStreamState != EAudioOutputStreamState::Open)
346   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FAudioMixerWasapiRenderStream::StartAudioStream stream not in open state. bIsInitialized: %d, CurrStreamState: %d", bIsInitialized.load(std::memory_order_relaxed), CurrStreamState)
348   Возвращает false
351 Если (!AudioClient.IsValid())
353   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "StartAudioStream failed invalid audio client")
354   Возвращает false
357 Вызывает AudioClient->Start()
358 Вызывает UE_LOGF(LogAudioMixerWasapi, Verbose, "FAudioMixerWasapiRenderStream::StartAudioStream stream started")
360 Объявляет — const EAudioOutputStreamState::Type OriginalState = CurrStreamState;
361 Если (!ensure(StreamState.compare_exchange_strong(CurrStreamState, EAudioOutputStreamState::Running, std::memory_order_release, std::memory_order_relaxed)))
363   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FAudioMixerWasapiRenderStream::StartAudioStream StreamState modified during start. OriginalState: %d CurrStreamState: %d", OriginalState, CurrStreamState)
364   Возвращает false
367 Возвращает true
```

<a id="sym-1603377"></a>

## Audio::FAudioMixerWasapiRenderStream::StopAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.cpp, строка 370 · function

```
bool Audio::FAudioMixerWasapiRenderStream::StopAudioStream()
```

AST · строки 370–401

```
372 Если (!bIsInitialized.load(std::memory_order_acquire))
374   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FAudioMixerWasapiRenderStream::StopAudioStream() not initialized")
375   Возвращает false
378 Объявляет — EAudioOutputStreamState::Type CurrStreamState = StreamState.load(std::memory_order_acquire);
379 Если (CurrStreamState != EAudioOutputStreamState::Stopped && CurrStreamState != EAudioOutputStreamState::Closed)
381   Если (AudioClient.IsValid())
383     Вызывает AudioClient->Stop()
386   Объявляет — const EAudioOutputStreamState::Type OriginalState = CurrStreamState;
387   Если (!ensure(StreamState.compare_exchange_strong(CurrStreamState, EAudioOutputStreamState::Stopped, std::memory_order_release, std::memory_order_relaxed)))
389     Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FAudioMixerWasapiRenderStream::StopAudioStream StreamState modified during stop. OriginalState: %d CurrStreamState: %d", OriginalState, CurrStreamState)
390     Возвращает false
394 Если (CallbackBufferErrors > 0)
396   Вызывает UE_LOGF(LogAudioMixerWasapi, Display, "FAudioMixerWasapiRenderStream::StopAudioStream render stream reported %d callback buffer errors (can be normal if preceded by device swap).", CallbackBufferErrors)
397   Записывает в CallbackBufferErrors значение 0
400 Возвращает true
```

<a id="sym-1603378"></a>

## DECLARE_DELEGATE

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 25 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DECLARE_DELEGATE(FAudioMixerReadNextBufferDelegate)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FAudioMixerReadNextBufferDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1603379"></a>

## Audio::IsDeviceLostHResult

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 33 · function

```
bool Audio::IsDeviceLostHResult(HRESULT InResult)
```

AST · строки 33–42

```
35 Ветка препроцессора — #if PLATFORM_WINDOWS
36   Возвращает InResult == AUDCLNT_E_DEVICE_INVALIDATED || InResult == AUDCLNT_E_SERVICE_NOT_RUNNING
38   Ветка препроцессора — #else
39     Операция — (void)InResult
40     Возвращает false
```

<a id="sym-1603380"></a>

## Audio::FAudioMixerWasapiRenderStream::FAudioMixerWasapiRenderStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 51 · prototype

```
Audio::FAudioMixerWasapiRenderStream::FAudioMixerWasapiRenderStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603367)

<a id="sym-1603381"></a>

## Audio::FAudioMixerWasapiRenderStream::~FAudioMixerWasapiRenderStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 52 · prototype

```
Audio::FAudioMixerWasapiRenderStream::~FAudioMixerWasapiRenderStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603368)

<a id="sym-1603382"></a>

## Audio::FAudioMixerWasapiRenderStream::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 54 · prototype

```
bool Audio::FAudioMixerWasapiRenderStream::InitializeHardware(const FWasapiRenderStreamParams & InParams)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603369)

<a id="sym-1603383"></a>

## Audio::FAudioMixerWasapiRenderStream::TeardownHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 55 · prototype

```
bool Audio::FAudioMixerWasapiRenderStream::TeardownHardware()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603370)

<a id="sym-1603384"></a>

## Audio::FAudioMixerWasapiRenderStream::IsInitialized

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 56 · prototype

```
bool Audio::FAudioMixerWasapiRenderStream::IsInitialized() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603371)

<a id="sym-1603385"></a>

## Audio::FAudioMixerWasapiRenderStream::GetNumFrames

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 57 · prototype

```
int32 Audio::FAudioMixerWasapiRenderStream::GetNumFrames(const int32 InNumRequestedFrames) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603373)

<a id="sym-1603386"></a>

## Audio::FAudioMixerWasapiRenderStream::OpenAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 58 · prototype

```
bool Audio::FAudioMixerWasapiRenderStream::OpenAudioStream(const FWasapiRenderStreamParams & InParams,HANDLE InEventHandle)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603374)

<a id="sym-1603387"></a>

## Audio::FAudioMixerWasapiRenderStream::CloseAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 59 · prototype

```
bool Audio::FAudioMixerWasapiRenderStream::CloseAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603375)

<a id="sym-1603388"></a>

## Audio::FAudioMixerWasapiRenderStream::StartAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 60 · prototype

```
bool Audio::FAudioMixerWasapiRenderStream::StartAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603376)

<a id="sym-1603389"></a>

## Audio::FAudioMixerWasapiRenderStream::StopAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 61 · prototype

```
bool Audio::FAudioMixerWasapiRenderStream::StopAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603377)

<a id="sym-1603390"></a>

## Audio::FAudioMixerWasapiRenderStream::SubmitBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 62 · function

```
void Audio::FAudioMixerWasapiRenderStream::SubmitBuffer(const uint8 * Buffer,const SIZE_T InNumFrames)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1603391"></a>

## Audio::FAudioMixerWasapiRenderStream::SubmitDirectOutBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 63 · function

```
void Audio::FAudioMixerWasapiRenderStream::SubmitDirectOutBuffer(const int32 InChannelIndex,const FAlignedFloatBuffer & InBuffer)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1603392"></a>

## Audio::FAudioMixerWasapiRenderStream::IsDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 68 · function

```
bool Audio::FAudioMixerWasapiRenderStream::IsDeviceLost() const
```

Возвращает результат bDeviceLost.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает bDeviceLost.load(std::memory_order_acquire)
```

<a id="sym-1603393"></a>

## Audio::FAudioMixerWasapiRenderStream::SetDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 73 · function

```
void Audio::FAudioMixerWasapiRenderStream::SetDeviceLost()
```

Передаёт управление bDeviceLost.store с аргументами true, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает bDeviceLost.store(true, std::memory_order_release)
```

<a id="sym-1603394"></a>

## Audio::FAudioMixerWasapiRenderStream::ClearDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 76 · function

```
void Audio::FAudioMixerWasapiRenderStream::ClearDeviceLost()
```

Передаёт управление bDeviceLost.store с аргументами false, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 76–76

```
76 Вызывает bDeviceLost.store(false, std::memory_order_release)
```

<a id="sym-1603395"></a>

## Audio::FAudioMixerWasapiRenderStream::GetMinimumBufferSize

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 79 · prototype

```
uint32 Audio::FAudioMixerWasapiRenderStream::GetMinimumBufferSize(const uint32 InSampleRate)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603366)

<a id="sym-1603396"></a>

## Audio::FAudioMixerWasapiRenderStream::GetDefaultDevicePeriod

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 84 · function

```
uint32 Audio::FAudioMixerWasapiRenderStream::GetDefaultDevicePeriod() const
```

AST · строки 84–84

```
84 Возвращает DefaultDevicePeriod
```

<a id="sym-1603397"></a>

## Audio::FAudioMixerWasapiRenderStream::InitializeDownmixBuffers

Source/Runtime/Windows/AudioMixerWasapi/Private/AudioMixerWasapiRenderStream.h, строка 128 · prototype

```
void Audio::FAudioMixerWasapiRenderStream::InitializeDownmixBuffers(const int32 InNumInputChannels,const int32 InNumFrames,const FWasapiAudioFormat & InAudioOutputFormat)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603372)

Комментарий исходника

```
Initializes the necessary data structures needed for downmixing audio buffers.
```

<a id="sym-1603398"></a>

## DECLARE_DELEGATE

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 22 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DECLARE_DELEGATE(FAudioMixerReadNextBufferDelegate)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FAudioMixerReadNextBufferDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1603399"></a>

## Audio::FWasapiRenderStreamParams::FWasapiRenderStreamParams

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 44 · prototype

```
Audio::FWasapiRenderStreamParams::FWasapiRenderStreamParams()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603400"></a>

## Audio::FWasapiRenderStreamParams::FWasapiRenderStreamParams

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 46 · function

```
Audio::FWasapiRenderStreamParams::FWasapiRenderStreamParams(const TComPtr<IMMDevice> & InMMDevice,const FAudioPlatformDeviceInfo & InDeviceInfo,const uint32 InNumFrames,const uint32 InNumBuffers,const uint32 InSampleRate)
```

AST · строки 46–57

```
50 Инициализирует — : MMDevice(InMMDevice), HardwareDeviceInfo(InDeviceInfo), NumFrames(InNumFrames), NumBuffers(InNumBuffers), SampleRate(InSampleRate)
56 Пустое тело функции.
```

<a id="sym-1603401"></a>

## Audio::IAudioMixerWasapiDeviceManager::IAudioMixerWasapiDeviceManager

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 67 · prototype

```
Audio::IAudioMixerWasapiDeviceManager::IAudioMixerWasapiDeviceManager()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603402"></a>

## Audio::IAudioMixerWasapiDeviceManager::~IAudioMixerWasapiDeviceManager

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 68 · prototype

```
Audio::IAudioMixerWasapiDeviceManager::~IAudioMixerWasapiDeviceManager()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603403"></a>

## Audio::IAudioMixerWasapiDeviceManager::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 70 · prototype

```
bool Audio::IAudioMixerWasapiDeviceManager::InitializeHardware(const TArray<FWasapiRenderStreamParams> & InParams,const TFunction<void ()> & InCallback)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603404"></a>

## Audio::IAudioMixerWasapiDeviceManager::TeardownHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 71 · prototype

```
bool Audio::IAudioMixerWasapiDeviceManager::TeardownHardware()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603405"></a>

## Audio::IAudioMixerWasapiDeviceManager::IsInitialized

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 72 · prototype

```
bool Audio::IAudioMixerWasapiDeviceManager::IsInitialized() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603406"></a>

## Audio::IAudioMixerWasapiDeviceManager::GetNumDirectOutChannels

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 73 · prototype

```
int32 Audio::IAudioMixerWasapiDeviceManager::GetNumDirectOutChannels() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603407"></a>

## Audio::IAudioMixerWasapiDeviceManager::GetNumFrames

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 74 · prototype

```
int32 Audio::IAudioMixerWasapiDeviceManager::GetNumFrames(const int32 InNumRequestedFrames) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603408"></a>

## Audio::IAudioMixerWasapiDeviceManager::OpenAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 75 · prototype

```
bool Audio::IAudioMixerWasapiDeviceManager::OpenAudioStream(const TArray<FWasapiRenderStreamParams> & InParams)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603409"></a>

## Audio::IAudioMixerWasapiDeviceManager::CloseAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 76 · prototype

```
bool Audio::IAudioMixerWasapiDeviceManager::CloseAudioStream()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603410"></a>

## Audio::IAudioMixerWasapiDeviceManager::StartAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 77 · prototype

```
bool Audio::IAudioMixerWasapiDeviceManager::StartAudioStream()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603411"></a>

## Audio::IAudioMixerWasapiDeviceManager::StopAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 78 · prototype

```
bool Audio::IAudioMixerWasapiDeviceManager::StopAudioStream()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603412"></a>

## Audio::IAudioMixerWasapiDeviceManager::SubmitBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 79 · prototype

```
void Audio::IAudioMixerWasapiDeviceManager::SubmitBuffer(const uint8 * InBuffer,const SIZE_T InNumFrames)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603413"></a>

## Audio::IAudioMixerWasapiDeviceManager::SubmitDirectOutBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 80 · prototype

```
void Audio::IAudioMixerWasapiDeviceManager::SubmitDirectOutBuffer(const int32 InDirectOutIndex,const FAlignedFloatBuffer & InBuffer)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603414"></a>

## Audio::IAudioMixerWasapiDeviceManager::IsDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 83 · prototype

```
bool Audio::IAudioMixerWasapiDeviceManager::IsDeviceLost() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603415"></a>

## Audio::IAudioMixerWasapiDeviceManager::SetDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 87 · prototype

```
void Audio::IAudioMixerWasapiDeviceManager::SetDeviceLost()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603416"></a>

## Audio::IAudioMixerWasapiDeviceManager::ClearDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 90 · prototype

```
void Audio::IAudioMixerWasapiDeviceManager::ClearDeviceLost()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603417"></a>

## Audio::IDeviceRenderCallback::~IDeviceRenderCallback

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 100 · prototype

```
Audio::IDeviceRenderCallback::~IDeviceRenderCallback()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603418"></a>

## Audio::IDeviceRenderCallback::DeviceRenderCallback

Source/Runtime/Windows/AudioMixerWasapi/Private/IAudioMixerWasapiDeviceManager.h, строка 102 · prototype

```
void Audio::IDeviceRenderCallback::DeviceRenderCallback()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1603419"></a>

## Audio::FWasapiAggregateDeviceMgr::FWasapiAggregateDeviceMgr

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 12 · function

```
Audio::FWasapiAggregateDeviceMgr::FWasapiAggregateDeviceMgr()
```

Передаёт управление RenderStreamDevices.Reserve с аргументами MaxDeviceCount. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает RenderStreamDevices.Reserve(MaxDeviceCount)
```

<a id="sym-1603420"></a>

## Audio::FWasapiAggregateDeviceMgr::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 17 · function

```
bool Audio::FWasapiAggregateDeviceMgr::InitializeHardware(const TArray<FWasapiRenderStreamParams> & InParams,const TFunction<void ()> & InCallback)
```

AST · строки 17–63

```
19 Вызывает RenderStreamDevices.Reset()
21 Цикл — for (int32 DeviceIndex = 0; DeviceIndex < InParams.Num(); ++DeviceIndex)
25   Если (DeviceIndex == 0)
27     Объявляет — TUniquePtr<FWasapiDefaultRenderStream> DefaultRenderStream = MakeUnique<FWasapiDefaultRenderStream>();
29     Если (DefaultRenderStream.IsValid())
32       Вызывает DefaultRenderStream->OnReadNextBuffer().BindLambda(InCallback)
34       Вызывает RenderStreamDevices.Emplace(MoveTemp(DefaultRenderStream))
37   Иначе
39     Вызывает RenderStreamDevices.Emplace(MakeUnique<FWasapiAggregateRenderStream>())
42   Если (RenderStreamDevices.IsEmpty() || !RenderStreamDevices[DeviceIndex].IsValid())
44     Вызывает UE_LOGF(LogAudioMixer, Error, "FWasapiAggregateDeviceMgr::InitializeHardware failed to create RenderStreamDevice: %d", DeviceIndex)
45     Возвращает false
48   Если (!RenderStreamDevices[DeviceIndex]->InitializeHardware(InParams[DeviceIndex]))
50     Вызывает UE_LOGF(LogAudioMixer, Error, "FWasapiAggregateDeviceMgr::InitializeHardware InitializeHardware failed for RenderStreamDevice: %d", DeviceIndex)
51     Возвращает false
55 Записывает в NumChannelsPerDevice значение InParams[0].HardwareDeviceInfo.NumChannels
57 Объявляет — const int32 NumDevices = RenderStreamDevices.Num();
58 Записывает в NumDirectOutChannels значение (NumDevices > 0) ? (NumChannelsPerDevice * (NumDevices - 1)) : 0
60 Записывает в bIsInitialized значение true
62 Возвращает true
```

<a id="sym-1603421"></a>

## Audio::FWasapiAggregateDeviceMgr::TeardownHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 65 · function

```
bool Audio::FWasapiAggregateDeviceMgr::TeardownHardware()
```

AST · строки 65–87

```
67 Если (!RenderStreamDevices.IsEmpty())
69   Перебор — for (TUniquePtr<FAudioMixerWasapiRenderStream>& Device : RenderStreamDevices)
71     Если (Device.IsValid())
74       Вызывает Device->TeardownHardware()
75       Вызывает Device.Reset()
79   Вызывает RenderStreamDevices.Reset()
81   Записывает в bIsInitialized значение false
83   Возвращает true
86 Возвращает false
```

<a id="sym-1603422"></a>

## Audio::FWasapiAggregateDeviceMgr::IsInitialized

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 89 · function

```
bool Audio::FWasapiAggregateDeviceMgr::IsInitialized() const
```

AST · строки 89–92

```
91 Возвращает bIsInitialized
```

<a id="sym-1603423"></a>

## Audio::FWasapiAggregateDeviceMgr::GetNumFrames

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 94 · function

```
int32 Audio::FWasapiAggregateDeviceMgr::GetNumFrames(const int32 InNumRequestedFrames) const
```

AST · строки 94–102

```
96 Если (!RenderStreamDevices.IsEmpty())
98   Возвращает RenderStreamDevices[0]->GetNumFrames(InNumRequestedFrames)
101 Возвращает InNumRequestedFrames
```

<a id="sym-1603424"></a>

## Audio::FWasapiAggregateDeviceMgr::OpenAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 104 · function

```
bool Audio::FWasapiAggregateDeviceMgr::OpenAudioStream(const TArray<FWasapiRenderStreamParams> & InParams)
```

AST · строки 104–140

```
106 Объявляет — TArray<HANDLE> EventHandles;
107 Объявляет — const TFunction<void()> RenderCallback = [this]() { DeviceRenderCallback(); };
109 Объявляет — const uint32 NumRenderDevices = RenderStreamDevices.Num();
110 Если (NumRenderDevices == 0)
112   Вызывает UE_LOGF(LogAudioMixer, Error, "FWasapiAggregateDeviceMgr::OpenAudioStream no render devices found")
113   Возвращает false
116 Записывает в RenderDeviceThread значение MakeUnique<FAudioMixerWasapiDeviceThread>(RenderCallback, EventHandles, NumRenderDevices)
118 Если (!RenderDeviceThread.IsValid())
120   Вызывает UE_LOGF(LogAudioMixer, Error, "Unable to create RenderDeviceThread")
121   Возвращает false
124 Если (EventHandles.Num() != NumRenderDevices)
126   Вызывает UE_LOGF(LogAudioMixer, Error, "OpenAudioStream error creating EventHandles")
127   Возвращает false
130 Цикл — for (uint32 Index = 0; Index < NumRenderDevices; ++Index)
132   Если (!RenderStreamDevices[Index]->OpenAudioStream(InParams[Index], EventHandles[Index]))
134     Вызывает UE_LOGF(LogAudioMixer, Error, "OpenAudioStream failed to open main audio device")
135     Возвращает false
139 Возвращает true
```

<a id="sym-1603425"></a>

## Audio::FWasapiAggregateDeviceMgr::OpenAudioStream::__anon81961dba0102

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 107 · function

```
Audio::FWasapiAggregateDeviceMgr::OpenAudioStream::__anon81961dba0102()
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [this]
107 Вызывает DeviceRenderCallback()
```

<a id="sym-1603426"></a>

## Audio::FWasapiAggregateDeviceMgr::CloseAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 142 · function

```
bool Audio::FWasapiAggregateDeviceMgr::CloseAudioStream()
```

AST · строки 142–162

```
144 Вызывает RenderDeviceThread.Reset()
146 Если (!RenderStreamDevices.IsEmpty())
148   Объявляет — bool bDidAllClose = true;
150   Перебор — for (TUniquePtr<FAudioMixerWasapiRenderStream>& Device : RenderStreamDevices)
152     Если (Device.IsValid())
154       Обновляет bDidAllClose операцией |= с Device->CloseAudioStream()
158   Возвращает bDidAllClose
161 Возвращает false
```

<a id="sym-1603427"></a>

## Audio::FWasapiAggregateDeviceMgr::StartAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 164 · function

```
bool Audio::FWasapiAggregateDeviceMgr::StartAudioStream()
```

AST · строки 164–191

```
166 Если (RenderStreamDevices.IsEmpty())
168   Вызывает UE_LOGF(LogAudioMixer, Error, "FWasapiAggregateDeviceMgr::StartAudioStream no devices available to start")
169   Возвращает false
172 Перебор — for (TUniquePtr<FAudioMixerWasapiRenderStream>& Device : RenderStreamDevices)
174   Если (Device.IsValid())
176     Если (!Device->StartAudioStream())
178       Вызывает UE_LOGF(LogAudioMixer, Error, "FWasapiAggregateDeviceMgr::StartAudioStream unable to start render device")
179       Возвращает false
184 Если (!RenderDeviceThread->Start())
186   Вызывает UE_LOGF(LogAudioMixer, Error, "FWasapiAggregateDeviceMgr::StartAudioStream failed to start device thread")
187   Возвращает false
190 Возвращает true
```

<a id="sym-1603428"></a>

## Audio::FWasapiAggregateDeviceMgr::StopAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 193 · function

```
bool Audio::FWasapiAggregateDeviceMgr::StopAudioStream()
```

AST · строки 193–209

```
195 Если (RenderDeviceThread.IsValid())
197   Вызывает RenderDeviceThread->Stop()
200 Перебор — for (TUniquePtr<FAudioMixerWasapiRenderStream>& Device : RenderStreamDevices)
202   Если (Device.IsValid())
204     Вызывает Device->StopAudioStream()
208 Возвращает true
```

<a id="sym-1603429"></a>

## Audio::FWasapiAggregateDeviceMgr::SubmitBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 211 · function

```
void Audio::FWasapiAggregateDeviceMgr::SubmitBuffer(const uint8 * InBuffer,const SIZE_T InNumFrames)
```

AST · строки 211–217

```
213 Если (!RenderStreamDevices.IsEmpty())
215   Вызывает RenderStreamDevices[0]->SubmitBuffer(InBuffer, InNumFrames)
```

<a id="sym-1603430"></a>

## Audio::FWasapiAggregateDeviceMgr::SubmitDirectOutBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 219 · function

```
void Audio::FWasapiAggregateDeviceMgr::SubmitDirectOutBuffer(const int32 InDirectOutIndex,const FAlignedFloatBuffer & InBuffer)
```

AST · строки 219–236

```
221 Объявляет — const int32 NumDevices = RenderStreamDevices.Num();
223 Если (NumChannelsPerDevice > 0 && NumDevices > 1 && InDirectOutIndex >= 0 && InDirectOutIndex < NumDirectOutChannels)
228   Объявляет — const int32 RenderDeviceIndex = (InDirectOutIndex / NumChannelsPerDevice) + 1;
229   Объявляет — const int32 ChannelIndex = InDirectOutIndex % NumChannelsPerDevice;
231   Если (RenderDeviceIndex > 0 && RenderDeviceIndex < NumDevices)
233     Вызывает RenderStreamDevices[RenderDeviceIndex]->SubmitDirectOutBuffer(ChannelIndex, InBuffer)
```

<a id="sym-1603431"></a>

## Audio::FWasapiAggregateDeviceMgr::DeviceRenderCallback

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 238 · function

```
void Audio::FWasapiAggregateDeviceMgr::DeviceRenderCallback()
```

AST · строки 238–247

```
240 Перебор — for (TUniquePtr<FAudioMixerWasapiRenderStream>& Device : RenderStreamDevices)
242   Если (Device.IsValid())
244     Вызывает Device->DeviceRenderCallback()
```

<a id="sym-1603432"></a>

## Audio::FWasapiAggregateDeviceMgr::IsDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 249 · function

```
bool Audio::FWasapiAggregateDeviceMgr::IsDeviceLost() const
```

AST · строки 249–260

```
252 Перебор — for (const TUniquePtr<FAudioMixerWasapiRenderStream>& Device : RenderStreamDevices)
254   Если (Device.IsValid() && Device->IsDeviceLost())
256     Возвращает true
259 Возвращает false
```

<a id="sym-1603433"></a>

## Audio::FWasapiAggregateDeviceMgr::SetDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 262 · function

```
void Audio::FWasapiAggregateDeviceMgr::SetDeviceLost()
```

AST · строки 262–271

```
264 Перебор — for (TUniquePtr<FAudioMixerWasapiRenderStream>& Device : RenderStreamDevices)
266   Если (Device.IsValid())
268     Вызывает Device->SetDeviceLost()
```

<a id="sym-1603434"></a>

## Audio::FWasapiAggregateDeviceMgr::ClearDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.cpp, строка 273 · function

```
void Audio::FWasapiAggregateDeviceMgr::ClearDeviceLost()
```

AST · строки 273–282

```
275 Перебор — for (TUniquePtr<FAudioMixerWasapiRenderStream>& Device : RenderStreamDevices)
277   Если (Device.IsValid())
279     Вызывает Device->ClearDeviceLost()
```

<a id="sym-1603435"></a>

## Audio::FWasapiAggregateDeviceMgr::FWasapiAggregateDeviceMgr

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 22 · prototype

```
Audio::FWasapiAggregateDeviceMgr::FWasapiAggregateDeviceMgr()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603419)

<a id="sym-1603436"></a>

## Audio::FWasapiAggregateDeviceMgr::~FWasapiAggregateDeviceMgr

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 23 · prototype

```
Audio::FWasapiAggregateDeviceMgr::~FWasapiAggregateDeviceMgr()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603437"></a>

## Audio::FWasapiAggregateDeviceMgr::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 26 · prototype

```
bool Audio::FWasapiAggregateDeviceMgr::InitializeHardware(const TArray<FWasapiRenderStreamParams> & InParams,const TFunction<void ()> & InCallback)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603420)

Комментарий исходника

```
~ Begin IAudioMixerWasapiDeviceManager
```

<a id="sym-1603438"></a>

## Audio::FWasapiAggregateDeviceMgr::TeardownHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 27 · prototype

```
bool Audio::FWasapiAggregateDeviceMgr::TeardownHardware()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603421)

<a id="sym-1603439"></a>

## Audio::FWasapiAggregateDeviceMgr::IsInitialized

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 28 · prototype

```
bool Audio::FWasapiAggregateDeviceMgr::IsInitialized() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603422)

<a id="sym-1603440"></a>

## Audio::FWasapiAggregateDeviceMgr::GetNumDirectOutChannels

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 29 · function

```
int32 Audio::FWasapiAggregateDeviceMgr::GetNumDirectOutChannels() const
```

AST · строки 29–29

```
29 Возвращает NumDirectOutChannels
```

<a id="sym-1603441"></a>

## Audio::FWasapiAggregateDeviceMgr::GetNumFrames

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 30 · prototype

```
int32 Audio::FWasapiAggregateDeviceMgr::GetNumFrames(const int32 InNumRequestedFrames) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603423)

<a id="sym-1603442"></a>

## Audio::FWasapiAggregateDeviceMgr::OpenAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 31 · prototype

```
bool Audio::FWasapiAggregateDeviceMgr::OpenAudioStream(const TArray<FWasapiRenderStreamParams> & InParams)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603424)

<a id="sym-1603443"></a>

## Audio::FWasapiAggregateDeviceMgr::CloseAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 32 · prototype

```
bool Audio::FWasapiAggregateDeviceMgr::CloseAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603426)

<a id="sym-1603444"></a>

## Audio::FWasapiAggregateDeviceMgr::StartAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 33 · prototype

```
bool Audio::FWasapiAggregateDeviceMgr::StartAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603427)

<a id="sym-1603445"></a>

## Audio::FWasapiAggregateDeviceMgr::StopAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 34 · prototype

```
bool Audio::FWasapiAggregateDeviceMgr::StopAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603428)

<a id="sym-1603446"></a>

## Audio::FWasapiAggregateDeviceMgr::SubmitBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 35 · prototype

```
void Audio::FWasapiAggregateDeviceMgr::SubmitBuffer(const uint8 * InBuffer,const SIZE_T InNumFrames)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603429)

<a id="sym-1603447"></a>

## Audio::FWasapiAggregateDeviceMgr::SubmitDirectOutBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 36 · prototype

```
void Audio::FWasapiAggregateDeviceMgr::SubmitDirectOutBuffer(const int32 InDirectOutIndex,const FAlignedFloatBuffer & InBuffer)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603430)

<a id="sym-1603448"></a>

## Audio::FWasapiAggregateDeviceMgr::IsDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 37 · prototype

```
bool Audio::FWasapiAggregateDeviceMgr::IsDeviceLost() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603432)

<a id="sym-1603449"></a>

## Audio::FWasapiAggregateDeviceMgr::SetDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 38 · prototype

```
void Audio::FWasapiAggregateDeviceMgr::SetDeviceLost()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603433)

<a id="sym-1603450"></a>

## Audio::FWasapiAggregateDeviceMgr::ClearDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 39 · prototype

```
void Audio::FWasapiAggregateDeviceMgr::ClearDeviceLost()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603434)

<a id="sym-1603451"></a>

## Audio::FWasapiAggregateDeviceMgr::DeviceRenderCallback

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateDeviceMgr.h, строка 43 · prototype

```
void Audio::FWasapiAggregateDeviceMgr::DeviceRenderCallback()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603431)

Комментарий исходника

```
~ Begin IDeviceRenderCallback
```

<a id="sym-1603452"></a>

## Audio::FWasapiAggregateRenderStream::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateRenderStream.cpp, строка 11 · function

```
bool Audio::FWasapiAggregateRenderStream::InitializeHardware(const FWasapiRenderStreamParams & InParams)
```

AST · строки 11–41

```
13 Если (FAudioMixerWasapiRenderStream::InitializeHardware(InParams))
15   Вызывает DirectOutBuffers.Reset()
16   Вызывает DirectOutBuffers.SetNum(InParams.HardwareDeviceInfo.NumChannels)
18   Перебор — for (TCircularAudioBuffer<float>& Buffer : DirectOutBuffers)
20     Объявляет — int32 NumOutputBuffers = FMath::Max(InParams.NumBuffers, 2);
21     Объявляет — int32 BufferCapacity = InParams.NumFrames * NumOutputBuffers;
23     Вызывает Buffer.SetCapacity(BufferCapacity)
26   Вызывает InterleaveBuffers.Reset()
27   Вызывает InterleaveBuffers.SetNum(InParams.HardwareDeviceInfo.NumChannels)
29   Объявляет — const uint32 MinBufferSize = NumFramesPerDeviceBuffer;
30   Объявляет — const uint32 WriteNumFrames = FMath::Max(MinBufferSize, InParams.NumFrames);
32   Перебор — for (FAlignedFloatBuffer& Buffer : InterleaveBuffers)
34     Вызывает Buffer.SetNumZeroed(WriteNumFrames)
37   Возвращает true
40 Возвращает false
```

<a id="sym-1603453"></a>

## Audio::FWasapiAggregateRenderStream::StartAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateRenderStream.cpp, строка 43 · function

```
bool Audio::FWasapiAggregateRenderStream::StartAudioStream()
```

AST · строки 43–48

```
45 Вызывает FAudioMixerWasapiRenderStream::StartAudioStream()
47 Возвращает true
```

<a id="sym-1603454"></a>

## Audio::FWasapiAggregateRenderStream::SubmitDirectOutBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateRenderStream.cpp, строка 50 · function

```
void Audio::FWasapiAggregateRenderStream::SubmitDirectOutBuffer(const int32 InChannelIndex,const FAlignedFloatBuffer & InBuffer)
```

AST · строки 50–61

```
52 Если (InChannelIndex >= 0 && InChannelIndex < RenderStreamParams.HardwareDeviceInfo.NumChannels)
54   Объявляет — TCircularAudioBuffer<float>& DirectOutBuffer = DirectOutBuffers[InChannelIndex];
56   Если (InBuffer.Num() == RenderStreamParams.NumFrames)
58     Вызывает DirectOutBuffer.Push(InBuffer.GetData(), InBuffer.Num())
```

<a id="sym-1603455"></a>

## Audio::FWasapiAggregateRenderStream::DeviceRenderCallback

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateRenderStream.cpp, строка 63 · function

```
void Audio::FWasapiAggregateRenderStream::DeviceRenderCallback()
```

AST · строки 63–142

```
65 Вызывает SCOPED_NAMED_EVENT(FWasapiAggregateRenderStream_DeviceRenderCallback, FColor::Blue)
67 Объявляет — const int32 NumDirectOutChannels = DirectOutBuffers.Num();
68 Объявляет — const EAudioOutputStreamState::Type CurrStreamState = StreamState.load(std::memory_order_acquire);
70 Если (CurrStreamState == EAudioOutputStreamState::Running && NumDirectOutChannels > 0)
72   Ветка препроцессора — #if PLATFORM_WINDOWS
77     Если (bDeviceLost.load(std::memory_order_acquire))
79       Завершает вызов без значения
83   Объявляет — uint32 NumFramesPadding = 0;
84   Объявляет — HRESULT PaddingResult = AudioClient->GetCurrentPadding(&NumFramesPadding);
85   Если (IsDeviceLostHResult(PaddingResult))
87     Если (!bDeviceLost.exchange(true, std::memory_order_acq_rel))
89       Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiAggregateRenderStream: device lost in GetCurrentPadding (HRESULT=0x%08x). Requesting swap.", static_cast<uint32>(PaddingResult))
91     Завершает вызов без значения
93   Если (FAILED(PaddingResult))
95     Операция — ++CallbackBufferErrors
96     Завершает вызов без значения
103   Объявляет — const int32 OutputSpaceAvailable = NumFramesPerDeviceBuffer - NumFramesPadding;
105   Объявляет — const int32 EngineFramesAvailable = DirectOutBuffers[0].Num();
107   Если (const int32 WriteNumFrames = FMath::Min(EngineFramesAvailable, OutputSpaceAvailable))
109     Объявляет — uint8* RenderBufferPtr = nullptr;
111     Объявляет — HRESULT GetBufferResult = RenderClient->GetBuffer(WriteNumFrames, &RenderBufferPtr);
112     Если (SUCCEEDED(GetBufferResult))
114       Вызывает InterleaveOutput((float*)RenderBufferPtr, WriteNumFrames)
116       Объявляет — HRESULT Result = RenderClient->ReleaseBuffer(WriteNumFrames, 0 /* flags */);
117       Если (IsDeviceLostHResult(Result))
119         Если (!bDeviceLost.exchange(true, std::memory_order_acq_rel))
121           Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiAggregateRenderStream: device lost in ReleaseBuffer (HRESULT=0x%08x). Requesting swap.", static_cast<uint32>(Result))
124       Иначе
124         Если (FAILED(Result))
126           Операция — ++CallbackBufferErrors
129     Иначе
129       Если (IsDeviceLostHResult(GetBufferResult))
131         Если (!bDeviceLost.exchange(true, std::memory_order_acq_rel))
133           Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiAggregateRenderStream: device lost in GetBuffer (HRESULT=0x%08x). Requesting swap.", static_cast<uint32>(GetBufferResult))
136       Иначе
138         Операция — ++CallbackBufferErrors
```

<a id="sym-1603456"></a>

## Audio::FWasapiAggregateRenderStream::InterleaveOutput

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateRenderStream.cpp, строка 144 · function

```
void Audio::FWasapiAggregateRenderStream::InterleaveOutput(float * OutRenderBufferPtr,const uint32 InNumFrames)
```

AST · строки 144–181

```
146 Объявляет — const int32 NumChannels = InterleaveBuffers.Num();
147 Если (NumChannels <= 0)
149   Завершает вызов без значения
152 Объявляет — const int32 NumFrames = InterleaveBuffers[0].Num();
154 Если (NumFrames >= static_cast<int32>(InNumFrames))
156   Цикл — for (int32 Index = 0; Index < DirectOutBuffers.Num(); ++Index)
159     Вызывает InterleaveBuffers[Index].Reset()
160     Вызывает InterleaveBuffers[Index].SetNumZeroed(NumFrames)
162     Если (DirectOutBuffers[Index].Num() >= InNumFrames)
164       Объявляет — const int32 NumFramesPopped = DirectOutBuffers[Index].Pop(InterleaveBuffers[Index].GetData(), InNumFrames);
168   Объявляет — TArray<const float*> BufferPtrArray;
169   Вызывает BufferPtrArray.Reset(NumChannels)
171   Перебор — for (const FAlignedFloatBuffer& Buffer : InterleaveBuffers)
173     Объявляет — const float* BufferPtr = Buffer.GetData();
174     Вызывает BufferPtrArray.Add(BufferPtr)
177   Объявляет — const float** InterleaveBufferPtr = BufferPtrArray.GetData();
179   Вызывает ArrayInterleave(InterleaveBufferPtr, OutRenderBufferPtr, InNumFrames, NumChannels)
```

<a id="sym-1603457"></a>

## Audio::FWasapiAggregateRenderStream::~FWasapiAggregateRenderStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateRenderStream.h, строка 19 · prototype

```
Audio::FWasapiAggregateRenderStream::~FWasapiAggregateRenderStream()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603458"></a>

## Audio::FWasapiAggregateRenderStream::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateRenderStream.h, строка 22 · prototype

```
bool Audio::FWasapiAggregateRenderStream::InitializeHardware(const FWasapiRenderStreamParams & InParams)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603452)

Комментарий исходника

```
~ Begin FAudioMixerWasapiRenderStream
```

<a id="sym-1603459"></a>

## Audio::FWasapiAggregateRenderStream::StartAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateRenderStream.h, строка 23 · prototype

```
bool Audio::FWasapiAggregateRenderStream::StartAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603453)

<a id="sym-1603460"></a>

## Audio::FWasapiAggregateRenderStream::SubmitDirectOutBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateRenderStream.h, строка 24 · prototype

```
void Audio::FWasapiAggregateRenderStream::SubmitDirectOutBuffer(const int32 InChannelIndex,const FAlignedFloatBuffer & InBuffer)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603454)

<a id="sym-1603461"></a>

## Audio::FWasapiAggregateRenderStream::DeviceRenderCallback

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateRenderStream.h, строка 28 · prototype

```
void Audio::FWasapiAggregateRenderStream::DeviceRenderCallback()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603455)

Комментарий исходника

```
~ Begin IDeviceRenderCallback
```

<a id="sym-1603462"></a>

## Audio::FWasapiAggregateRenderStream::InterleaveOutput

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiAggregateRenderStream.h, строка 36 · prototype

```
void Audio::FWasapiAggregateRenderStream::InterleaveOutput(float * InRenderBufferPtr,const uint32 InNumFrames)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603456)

<a id="sym-1603463"></a>

## Audio::FWasapiDefaultDeviceMgr::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 7 · function

```
bool Audio::FWasapiDefaultDeviceMgr::InitializeHardware(const TArray<FWasapiRenderStreamParams> & InParams,const TFunction<void ()> & InCallback)
```

AST · строки 7–18

```
9 Записывает в MainRenderStreamDevice значение MakeUnique<FWasapiDefaultRenderStream>()
10 Если (ensure(MainRenderStreamDevice.IsValid()) && InParams.Num() > 0)
12   Вызывает MainRenderStreamDevice->OnReadNextBuffer().BindLambda(InCallback)
14   Возвращает MainRenderStreamDevice->InitializeHardware(InParams[0])
17 Возвращает false
```

<a id="sym-1603464"></a>

## Audio::FWasapiDefaultDeviceMgr::TeardownHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 20 · function

```
bool Audio::FWasapiDefaultDeviceMgr::TeardownHardware()
```

AST · строки 20–32

```
22 Если (MainRenderStreamDevice.IsValid())
25   Вызывает MainRenderStreamDevice->TeardownHardware()
26   Вызывает MainRenderStreamDevice.Reset()
28   Возвращает true
31 Возвращает false
```

<a id="sym-1603465"></a>

## Audio::FWasapiDefaultDeviceMgr::IsInitialized

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 34 · function

```
bool Audio::FWasapiDefaultDeviceMgr::IsInitialized() const
```

AST · строки 34–37

```
36 Возвращает MainRenderStreamDevice.IsValid() && MainRenderStreamDevice->IsInitialized()
```

<a id="sym-1603466"></a>

## Audio::FWasapiDefaultDeviceMgr::GetNumFrames

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 39 · function

```
int32 Audio::FWasapiDefaultDeviceMgr::GetNumFrames(const int32 InNumRequestedFrames) const
```

AST · строки 39–47

```
41 Если (MainRenderStreamDevice.IsValid())
43   Возвращает MainRenderStreamDevice->GetNumFrames(InNumRequestedFrames)
46 Возвращает InNumRequestedFrames
```

<a id="sym-1603467"></a>

## Audio::FWasapiDefaultDeviceMgr::OpenAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 49 · function

```
bool Audio::FWasapiDefaultDeviceMgr::OpenAudioStream(const TArray<FWasapiRenderStreamParams> & InParams)
```

AST · строки 49–74

```
51 Объявляет — HANDLE EventHandle = nullptr;
52 Объявляет — const TFunction<void()> RenderCallback = [this]() { MainRenderStreamDevice->DeviceRenderCallback(); };
53 Записывает в RenderDeviceThread значение MakeUnique<FAudioMixerWasapiDeviceThread>(RenderCallback, EventHandle)
55 Если (!RenderDeviceThread.IsValid())
57   Вызывает UE_LOGF(LogAudioMixer, Error, "Unable to create RenderDeviceThread")
58   Возвращает false
61 Если (EventHandle == nullptr)
63   Вызывает UE_LOGF(LogAudioMixer, Error, "OpenAudioStream null EventHandle")
64   Возвращает false
67 Если (!MainRenderStreamDevice->OpenAudioStream(InParams[0], EventHandle))
69   Вызывает UE_LOGF(LogAudioMixer, Error, "OpenAudioStream failed to open main audio device")
70   Возвращает false
73 Возвращает true
```

<a id="sym-1603468"></a>

## Audio::FWasapiDefaultDeviceMgr::OpenAudioStream::__anoneeb64b780102

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 52 · function

```
Audio::FWasapiDefaultDeviceMgr::OpenAudioStream::__anoneeb64b780102()
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — [this]
52 Вызывает MainRenderStreamDevice->DeviceRenderCallback()
```

<a id="sym-1603469"></a>

## Audio::FWasapiDefaultDeviceMgr::CloseAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 76 · function

```
bool Audio::FWasapiDefaultDeviceMgr::CloseAudioStream()
```

AST · строки 76–86

```
78 Вызывает RenderDeviceThread.Reset()
80 Если (MainRenderStreamDevice.IsValid())
82   Возвращает MainRenderStreamDevice->CloseAudioStream()
85 Возвращает false
```

<a id="sym-1603470"></a>

## Audio::FWasapiDefaultDeviceMgr::StartAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 88 · function

```
bool Audio::FWasapiDefaultDeviceMgr::StartAudioStream()
```

AST · строки 88–103

```
90 Если (!MainRenderStreamDevice->StartAudioStream())
92   Вызывает UE_LOGF(LogAudioMixer, Error, "FWasapiDefaultDeviceMgr::StartAudioStream failed to start main audio device")
93   Возвращает false
96 Если (!RenderDeviceThread->Start())
98   Вызывает UE_LOGF(LogAudioMixer, Error, "FWasapiDefaultDeviceMgr::StartAudioStream failed to start device thread")
99   Возвращает false
102 Возвращает true
```

<a id="sym-1603471"></a>

## Audio::FWasapiDefaultDeviceMgr::StopAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 105 · function

```
bool Audio::FWasapiDefaultDeviceMgr::StopAudioStream()
```

AST · строки 105–118

```
107 Если (RenderDeviceThread.IsValid())
109   Вызывает RenderDeviceThread->Stop()
112 Если (MainRenderStreamDevice.IsValid())
114   Вызывает MainRenderStreamDevice->StopAudioStream()
117 Возвращает true
```

<a id="sym-1603472"></a>

## Audio::FWasapiDefaultDeviceMgr::SubmitBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 120 · function

```
void Audio::FWasapiDefaultDeviceMgr::SubmitBuffer(const uint8 * InBuffer,const SIZE_T InNumFrames)
```

AST · строки 120–126

```
122 Если (MainRenderStreamDevice.IsValid())
124   Вызывает MainRenderStreamDevice->SubmitBuffer(InBuffer, InNumFrames)
```

<a id="sym-1603473"></a>

## Audio::FWasapiDefaultDeviceMgr::IsDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 128 · function

```
bool Audio::FWasapiDefaultDeviceMgr::IsDeviceLost() const
```

AST · строки 128–131

```
130 Возвращает MainRenderStreamDevice.IsValid() && MainRenderStreamDevice->IsDeviceLost()
```

<a id="sym-1603474"></a>

## Audio::FWasapiDefaultDeviceMgr::SetDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 133 · function

```
void Audio::FWasapiDefaultDeviceMgr::SetDeviceLost()
```

AST · строки 133–139

```
135 Если (MainRenderStreamDevice.IsValid())
137   Вызывает MainRenderStreamDevice->SetDeviceLost()
```

<a id="sym-1603475"></a>

## Audio::FWasapiDefaultDeviceMgr::ClearDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.cpp, строка 141 · function

```
void Audio::FWasapiDefaultDeviceMgr::ClearDeviceLost()
```

AST · строки 141–147

```
143 Если (MainRenderStreamDevice.IsValid())
145   Вызывает MainRenderStreamDevice->ClearDeviceLost()
```

<a id="sym-1603476"></a>

## Audio::FWasapiDefaultDeviceMgr::FWasapiDefaultDeviceMgr

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 19 · prototype

```
Audio::FWasapiDefaultDeviceMgr::FWasapiDefaultDeviceMgr()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603477"></a>

## Audio::FWasapiDefaultDeviceMgr::~FWasapiDefaultDeviceMgr

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 20 · prototype

```
Audio::FWasapiDefaultDeviceMgr::~FWasapiDefaultDeviceMgr()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603478"></a>

## Audio::FWasapiDefaultDeviceMgr::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 23 · prototype

```
bool Audio::FWasapiDefaultDeviceMgr::InitializeHardware(const TArray<FWasapiRenderStreamParams> & InParams,const TFunction<void ()> & InCallback)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603463)

Комментарий исходника

```
~ Begin IAudioMixerWasapiDeviceManager
```

<a id="sym-1603479"></a>

## Audio::FWasapiDefaultDeviceMgr::TeardownHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 24 · prototype

```
bool Audio::FWasapiDefaultDeviceMgr::TeardownHardware()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603464)

<a id="sym-1603480"></a>

## Audio::FWasapiDefaultDeviceMgr::IsInitialized

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 25 · prototype

```
bool Audio::FWasapiDefaultDeviceMgr::IsInitialized() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603465)

<a id="sym-1603481"></a>

## Audio::FWasapiDefaultDeviceMgr::GetNumDirectOutChannels

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 26 · function

```
int32 Audio::FWasapiDefaultDeviceMgr::GetNumDirectOutChannels() const
```

AST · строки 26–26

```
26 Возвращает 0
```

<a id="sym-1603482"></a>

## Audio::FWasapiDefaultDeviceMgr::GetNumFrames

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 27 · prototype

```
int32 Audio::FWasapiDefaultDeviceMgr::GetNumFrames(const int32 InNumRequestedFrames) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603466)

<a id="sym-1603483"></a>

## Audio::FWasapiDefaultDeviceMgr::OpenAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 28 · prototype

```
bool Audio::FWasapiDefaultDeviceMgr::OpenAudioStream(const TArray<FWasapiRenderStreamParams> & InParams)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603467)

<a id="sym-1603484"></a>

## Audio::FWasapiDefaultDeviceMgr::CloseAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 29 · prototype

```
bool Audio::FWasapiDefaultDeviceMgr::CloseAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603469)

<a id="sym-1603485"></a>

## Audio::FWasapiDefaultDeviceMgr::StartAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 30 · prototype

```
bool Audio::FWasapiDefaultDeviceMgr::StartAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603470)

<a id="sym-1603486"></a>

## Audio::FWasapiDefaultDeviceMgr::StopAudioStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 31 · prototype

```
bool Audio::FWasapiDefaultDeviceMgr::StopAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603471)

<a id="sym-1603487"></a>

## Audio::FWasapiDefaultDeviceMgr::SubmitBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 32 · prototype

```
void Audio::FWasapiDefaultDeviceMgr::SubmitBuffer(const uint8 * InBuffer,const SIZE_T InNumFrames)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603472)

<a id="sym-1603488"></a>

## Audio::FWasapiDefaultDeviceMgr::SubmitDirectOutBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 33 · function

```
void Audio::FWasapiDefaultDeviceMgr::SubmitDirectOutBuffer(const int32 InDirectOutIndex,const FAlignedFloatBuffer & InBuffer)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1603489"></a>

## Audio::FWasapiDefaultDeviceMgr::IsDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 34 · prototype

```
bool Audio::FWasapiDefaultDeviceMgr::IsDeviceLost() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603473)

<a id="sym-1603490"></a>

## Audio::FWasapiDefaultDeviceMgr::SetDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 35 · prototype

```
void Audio::FWasapiDefaultDeviceMgr::SetDeviceLost()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603474)

<a id="sym-1603491"></a>

## Audio::FWasapiDefaultDeviceMgr::ClearDeviceLost

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultDeviceMgr.h, строка 36 · prototype

```
void Audio::FWasapiDefaultDeviceMgr::ClearDeviceLost()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603475)

<a id="sym-1603492"></a>

## Audio::FWasapiDefaultRenderStream::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultRenderStream.cpp, строка 10 · function

```
bool Audio::FWasapiDefaultRenderStream::InitializeHardware(const FWasapiRenderStreamParams & InParams)
```

AST · строки 10–21

```
12 Если (FAudioMixerWasapiRenderStream::InitializeHardware(InParams))
14   Записывает в EngineBufferNumFrames значение InParams.NumFrames
15   Записывает в EngineBufferNumBytes значение EngineBufferNumFrames * AudioFormat.GetFrameSizeInBytes()
17   Возвращает true
20 Возвращает false
```

<a id="sym-1603493"></a>

## Audio::FWasapiDefaultRenderStream::TeardownHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultRenderStream.cpp, строка 23 · function

```
bool Audio::FWasapiDefaultRenderStream::TeardownHardware()
```

AST · строки 23–28

```
25 Вызывает ReadNextBufferDelegate.Unbind()
27 Возвращает FAudioMixerWasapiRenderStream::TeardownHardware()
```

<a id="sym-1603494"></a>

## Audio::FWasapiDefaultRenderStream::DeviceRenderCallback

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultRenderStream.cpp, строка 30 · function

```
void Audio::FWasapiDefaultRenderStream::DeviceRenderCallback()
```

AST · строки 30–122

```
32 Вызывает SCOPED_NAMED_EVENT(FWasapiDefaultRenderStream_DeviceRenderCallback, FColor::Blue)
34 Объявляет — const EAudioOutputStreamState::Type CurrStreamState = StreamState.load(std::memory_order_acquire);
35 Если (CurrStreamState == EAudioOutputStreamState::Running)
39   Если (bDeviceLost.load(std::memory_order_acquire))
41     Завершает вызов без значения
44   Объявляет — uint32 NumFramesPadding = 0;
45   Объявляет — HRESULT PaddingResult = AudioClient->GetCurrentPadding(&NumFramesPadding);
46   Если (IsDeviceLostHResult(PaddingResult))
48     Если (!bDeviceLost.exchange(true, std::memory_order_acq_rel))
50       Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiDefaultRenderStream: device lost in GetCurrentPadding (HRESULT=0x%08x). Requesting swap.", static_cast<uint32>(PaddingResult))
52     Завершает вызов без значения
54   Если (FAILED(PaddingResult))
56     Операция — ++CallbackBufferErrors
57     Завершает вызов без значения
64   Объявляет — const int32 OutputSpaceAvailable = NumFramesPerDeviceBuffer - NumFramesPadding;
66   Если (OutputSpaceAvailable >= EngineBufferNumFrames)
68     Вызывает check(RenderBufferView.IsEmpty())
71     Объявляет — const int32 NumEngineBuffersNeeded = OutputSpaceAvailable / EngineBufferNumFrames;
73     Объявляет — const int32 TotalFrames = NumEngineBuffersNeeded * EngineBufferNumFrames;
75     Объявляет — const int32 TotalBytes = TotalFrames * AudioFormat.GetFrameSizeInBytes();
77     Объявляет — uint8* BufferStartPtr = nullptr;
78     Объявляет — HRESULT GetBufferResult = RenderClient->GetBuffer(TotalFrames, &BufferStartPtr);
79     Если (SUCCEEDED(GetBufferResult))
81       Объявляет — TArrayView<uint8> BufferStartView(BufferStartPtr, TotalBytes);
83       Цикл — for (int32 i = 0; i < NumEngineBuffersNeeded; ++i)
85         Объявляет — const SIZE_T ByteOffset = i * EngineBufferNumBytes;
86         Записывает в RenderBufferView значение BufferStartView.Slice(ByteOffset, TotalBytes - ByteOffset)
88         Если (!ReadNextBufferDelegate.ExecuteIfBound())
90           Операция — ++CallbackBufferErrors
94       Объявляет — HRESULT Result = RenderClient->ReleaseBuffer(TotalFrames, 0 /* flags */);
95       Если (IsDeviceLostHResult(Result))
97         Если (!bDeviceLost.exchange(true, std::memory_order_acq_rel))
99           Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiDefaultRenderStream: device lost in ReleaseBuffer (HRESULT=0x%08x). Requesting swap.", static_cast<uint32>(Result))
102       Иначе
102         Если (FAILED(Result))
104           Операция — ++CallbackBufferErrors
107       Записывает в RenderBufferView значение TArrayView<uint8>()
109     Иначе
109       Если (IsDeviceLostHResult(GetBufferResult))
111         Если (!bDeviceLost.exchange(true, std::memory_order_acq_rel))
113           Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiDefaultRenderStream: device lost in GetBuffer (HRESULT=0x%08x). Requesting swap.", static_cast<uint32>(GetBufferResult))
116       Иначе
118         Операция — ++CallbackBufferErrors
```

<a id="sym-1603495"></a>

## Audio::FWasapiDefaultRenderStream::SubmitBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultRenderStream.cpp, строка 124 · function

```
void Audio::FWasapiDefaultRenderStream::SubmitBuffer(const uint8 * InBuffer,const SIZE_T InNumFrames)
```

AST · строки 124–152

```
126 Объявляет — const EAudioOutputStreamState::Type CurrStreamState = StreamState.load(std::memory_order_acquire);
127 Если (CurrStreamState == EAudioOutputStreamState::Running && InBuffer && RenderBufferView.Num() >= InNumFrames)
129   Вызывает checkf(InNumFrames == RenderStreamParams.NumFrames, TEXT("InNumFrames = %zu, RenderStreamParams.NumFrames = %d"), InNumFrames, RenderStreamParams.NumFrames)
130   Объявляет — const SIZE_T NumBytes = InNumFrames * AudioFormat.GetFrameSizeInBytes();
132   Если (uint8* RenderBufferPtr = RenderBufferView.GetData())
138     Объявляет — const int32 InputNumChannels = RenderStreamParams.HardwareDeviceInfo.NumChannels;
139     Объявляет — const int32 OutputNumChannels = AudioFormat.GetNumChannels();
141     Если (OutputNumChannels != InputNumChannels)
143       Вызывает DownmixBuffer(InputNumChannels, OutputNumChannels, reinterpret_cast<const float*>(InBuffer), DownmixScratchBuffer.GetData(), InNumFrames, MixdownGainsMap.GetData())
144       Вызывает FMemory::Memcpy(RenderBufferPtr, DownmixScratchBuffer.GetData(), NumBytes)
146     Иначе
148       Вызывает FMemory::Memcpy(RenderBufferPtr, InBuffer, NumBytes)
```

<a id="sym-1603496"></a>

## DECLARE_DELEGATE

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultRenderStream.h, строка 7 · prototype

```
DECLARE_DELEGATE(FAudioMixerReadNextBufferDelegate)
```

Явное объявление · строки 7–7

```
Объявляет одноадресный делегат. Аргументы объявления — (FAudioMixerReadNextBufferDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1603497"></a>

## Audio::FWasapiDefaultRenderStream::~FWasapiDefaultRenderStream

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultRenderStream.h, строка 20 · prototype

```
Audio::FWasapiDefaultRenderStream::~FWasapiDefaultRenderStream()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603498"></a>

## Audio::FWasapiDefaultRenderStream::InitializeHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultRenderStream.h, строка 23 · prototype

```
bool Audio::FWasapiDefaultRenderStream::InitializeHardware(const FWasapiRenderStreamParams & InParams)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603492)

Комментарий исходника

```
~ Begin FAudioMixerWasapiRenderStream
```

<a id="sym-1603499"></a>

## Audio::FWasapiDefaultRenderStream::TeardownHardware

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultRenderStream.h, строка 24 · prototype

```
bool Audio::FWasapiDefaultRenderStream::TeardownHardware()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603493)

<a id="sym-1603500"></a>

## Audio::FWasapiDefaultRenderStream::SubmitBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultRenderStream.h, строка 25 · prototype

```
void Audio::FWasapiDefaultRenderStream::SubmitBuffer(const uint8 * Buffer,const SIZE_T InNumFrames)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603495)

<a id="sym-1603501"></a>

## Audio::FWasapiDefaultRenderStream::DeviceRenderCallback

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultRenderStream.h, строка 29 · prototype

```
void Audio::FWasapiDefaultRenderStream::DeviceRenderCallback()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603494)

Комментарий исходника

```
~ Begin IDeviceRenderCallback
```

<a id="sym-1603502"></a>

## Audio::FWasapiDefaultRenderStream::OnReadNextBuffer

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiDefaultRenderStream.h, строка 32 · function

```
FAudioMixerReadNextBufferDelegate & Audio::FWasapiDefaultRenderStream::OnReadNextBuffer()
```

Границы Ctags · строки 32–32

```
32 Возвращает ReadNextBufferDelegate
```

<a id="sym-1603503"></a>

## Audio::__anon83ec0dbc0111::ServiceStateToString

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 24 · function

```
const TCHAR * Audio::__anon83ec0dbc0111::ServiceStateToString(DWORD InState)
```

AST · строки 24–37

```
26 Выбор ветви — switch (InState)
28   Ветка SERVICE_STOPPED
28     Возвращает TEXT("STOPPED")
29   Ветка SERVICE_START_PENDING
29     Возвращает TEXT("START_PENDING")
30   Ветка SERVICE_STOP_PENDING
30     Возвращает TEXT("STOP_PENDING")
31   Ветка SERVICE_RUNNING
31     Возвращает TEXT("RUNNING")
32   Ветка SERVICE_CONTINUE_PENDING
32     Возвращает TEXT("CONTINUE_PENDING")
33   Ветка SERVICE_PAUSE_PENDING
33     Возвращает TEXT("PAUSE_PENDING")
34   Ветка SERVICE_PAUSED
34     Возвращает TEXT("PAUSED")
35   Ветка default
35     Возвращает TEXT("UNKNOWN")
```

<a id="sym-1603504"></a>

## Audio::__anon83ec0dbc0111::ReadServiceState

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 41 · function

```
DWORD Audio::__anon83ec0dbc0111::ReadServiceState(SC_HANDLE InServiceHandle)
```

AST · строки 41–52

```
43 Объявляет — SERVICE_STATUS_PROCESS Status = {};
44 Объявляет — DWORD BytesNeeded = 0;
45 Объявляет — const BOOL Success = QueryServiceStatusEx( InServiceHandle, SC_STATUS_PROCESS_INFO, reinterpret_cast<BYTE*>(&Status), sizeof(Status), &BytesNeeded);
51 Возвращает Success ? Status.dwCurrentState : 0
```

<a id="sym-1603505"></a>

## Audio::__anon83ec0dbc0111::WakeAPC

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 58 · function

```
VOID WINAPI Audio::__anon83ec0dbc0111::WakeAPC(ULONG_PTR)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1603506"></a>

## Audio::FWasapiServiceWatcher::FWasapiServiceWatcher

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 61 · prototype

```
Audio::FWasapiServiceWatcher::FWasapiServiceWatcher()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603507"></a>

## Audio::FWasapiServiceWatcher::~FWasapiServiceWatcher

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 63 · function

```
Audio::FWasapiServiceWatcher::~FWasapiServiceWatcher()
```

Передаёт управление StopWatching без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает StopWatching()
```

<a id="sym-1603508"></a>

## Audio::FWasapiServiceWatcher::StartWatching

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 68 · function

```
bool Audio::FWasapiServiceWatcher::StartWatching(FOnServicesRunningCallback InCallback)
```

AST · строки 68–131

```
70 Если (Thread.IsValid())
72   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiServiceWatcher::StartWatching called while already running. Ignoring.")
73   Возвращает false
76 Записывает в RecoveryCallback значение MoveTemp(InCallback)
77 Вызывает bShouldStop.store(false, std::memory_order_release)
83 Записывает в ScmHandle значение OpenSCManagerW(nullptr, nullptr, SC_MANAGER_CONNECT)
84 Если (!ScmHandle)
86   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiServiceWatcher::StartWatching OpenSCManagerW failed: %u. Audio-service recovery disabled for this session.", GetLastError())
87   Записывает в RecoveryCallback значение nullptr
88   Возвращает false
91 Записывает в AudsrvState.Handle значение OpenServiceW(ScmHandle, TEXT("Audiosrv"), SERVICE_QUERY_STATUS)
92 Записывает в AudsrvState.DisplayName значение TEXT("Audiosrv")
93 Записывает в AudsrvState.Owner значение this
95 Записывает в AebState.Handle значение OpenServiceW(ScmHandle, TEXT("AudioEndpointBuilder"), SERVICE_QUERY_STATUS)
96 Записывает в AebState.DisplayName значение TEXT("AudioEndpointBuilder")
97 Записывает в AebState.Owner значение this
99 Если (!AudsrvState.Handle || !AebState.Handle)
101   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiServiceWatcher::StartWatching OpenServiceW failed (Audiosrv=%p, AEB=%p, LastError=%u). Audio-service recovery disabled for this session.", AudsrvState.Handle, AebState.Handle, GetLastError())
104   Вызывает CloseServiceHandles()
105   Записывает в RecoveryCallback значение nullptr
106   Возвращает false
109 Записывает в StopEvent значение CreateEventW(nullptr, /*bManualReset*/ true, /*bInitialState*/ false, nullptr)
110 Если (!StopEvent)
112   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiServiceWatcher::StartWatching CreateEventW failed: %u", GetLastError())
113   Вызывает CloseServiceHandles()
114   Записывает в RecoveryCallback значение nullptr
115   Возвращает false
118 Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("WasapiServiceWatcher"), 0, TPri_BelowNormal))
119 Если (!Thread.IsValid())
121   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiServiceWatcher::StartWatching failed to create runnable thread")
122   Вызывает CloseHandle(StopEvent)
123   Записывает в StopEvent значение nullptr
124   Вызывает CloseServiceHandles()
125   Записывает в RecoveryCallback значение nullptr
126   Возвращает false
129 Вызывает UE_LOGF(LogAudioMixerWasapi, Display, "FWasapiServiceWatcher started.")
130 Возвращает true
```

<a id="sym-1603509"></a>

## Audio::FWasapiServiceWatcher::StopWatching

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 133 · function

```
void Audio::FWasapiServiceWatcher::StopWatching()
```

AST · строки 133–159

```
135 Если (!Thread.IsValid())
137   Завершает вызов без значения
142 Вызывает Stop()
144 Вызывает Thread->WaitForCompletion()
145 Вызывает Thread.Reset()
147 Если (StopEvent)
149   Вызывает CloseHandle(StopEvent)
150   Записывает в StopEvent значение nullptr
155 Вызывает CloseServiceHandles()
157 Записывает в RecoveryCallback значение nullptr
158 Вызывает UE_LOGF(LogAudioMixerWasapi, Display, "FWasapiServiceWatcher stopped.")
```

<a id="sym-1603510"></a>

## Audio::FWasapiServiceWatcher::Stop

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 161 · function

```
void Audio::FWasapiServiceWatcher::Stop()
```

AST · строки 161–181

```
163 Вызывает bShouldStop.store(true, std::memory_order_release)
164 Если (StopEvent)
166   Вызывает SetEvent(StopEvent)
172 Если (Thread.IsValid())
174   Объявляет — HANDLE ThreadHandle = OpenThread(THREAD_SET_CONTEXT, false, Thread->GetThreadID());
175   Если (ThreadHandle)
177     Вызывает QueueUserAPC(&WakeAPC, ThreadHandle, 0)
178     Вызывает CloseHandle(ThreadHandle)
```

<a id="sym-1603511"></a>

## Audio::FWasapiServiceWatcher::Run

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 183 · function

```
uint32 Audio::FWasapiServiceWatcher::Run()
```

AST · строки 183–230

```
190 Записывает в AudsrvState.LastState значение ReadServiceState(AudsrvState.Handle)
191 Записывает в AebState.LastState значение ReadServiceState(AebState.Handle)
192 Записывает в bSawNonRunningStatus значение AudsrvState.LastState != SERVICE_RUNNING || AebState.LastState != SERVICE_RUNNING
193 Вызывает UE_LOGF(LogAudioMixerWasapi, Display, "FWasapiServiceWatcher initial state: Audiosrv=%ls, AudioEndpointBuilder=%ls", ServiceStateToString(AudsrvState.LastState), ServiceStateToString(AebState.LastState))
199 Вызывает ArmNotification(AudsrvState)
200 Вызывает ArmNotification(AebState)
203 Цикл с условием — while (!bShouldStop.load(std::memory_order_acquire))
205   Объявляет — const DWORD WaitResult = WaitForSingleObjectEx(StopEvent, INFINITE, /*bAlertable*/ true);
207   Если (WaitResult == WAIT_OBJECT_0)
210     Выходит из ближайшего цикла или switch — break;
212   Если (WaitResult == WAIT_IO_COMPLETION)
215     Переходит к следующей итерации — continue;
219   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiServiceWatcher: WaitForSingleObjectEx returned 0x%08x (LastError=%u), exiting.", WaitResult, GetLastError())
222   Выходит из ближайшего цикла или switch — break;
227 Вызывает SleepEx(0, true)
229 Возвращает 0
```

<a id="sym-1603512"></a>

## Audio::FWasapiServiceWatcher::ArmNotification

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 232 · function

```
bool Audio::FWasapiServiceWatcher::ArmNotification(FServiceWatchState & State)
```

AST · строки 232–254

```
234 Если (!State.Handle)
236   Возвращает false
241 Записывает в State.Notify.dwVersion значение SERVICE_NOTIFY_STATUS_CHANGE
242 Записывает в State.Notify.pfnNotifyCallback значение &FWasapiServiceWatcher::ServiceNotifyAPC
243 Записывает в State.Notify.pContext значение &State
245 Объявляет — const DWORD Result = NotifyServiceStatusChangeW(State.Handle, ServiceNotifyMask, &State.Notify);
246 Если (Result != ERROR_SUCCESS)
248   Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiServiceWatcher: NotifyServiceStatusChangeW failed for %ls: %u", State.DisplayName, Result)
251   Возвращает false
253 Возвращает true
```

<a id="sym-1603513"></a>

## Audio::FWasapiServiceWatcher::ServiceNotifyAPC

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 256 · function

```
VOID WINAPI Audio::FWasapiServiceWatcher::ServiceNotifyAPC(void * pParam)
```

AST · строки 256–308

```
259 Объявляет — SERVICE_NOTIFYW* pNotify = static_cast<SERVICE_NOTIFYW*>(pParam);
260 Если (!pNotify || !pNotify->pContext)
262   Завершает вызов без значения
265 Объявляет — FServiceWatchState* State = static_cast<FServiceWatchState*>(pNotify->pContext);
266 Объявляет — FWasapiServiceWatcher* Owner = State->Owner;
267 Если (!Owner)
269   Завершает вызов без значения
273 Если (Owner->IsStopping())
275   Завершает вызов без значения
278 Если (pNotify->dwNotificationStatus == ERROR_SUCCESS)
280   Вызывает Owner->OnServiceStateChanged(*State, pNotify->ServiceStatus.dwCurrentState)
282 Иначе
282   Если (pNotify->dwNotificationStatus == ERROR_SERVICE_MARKED_FOR_DELETE)
285     Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiServiceWatcher: service %ls marked for delete; stopping notifications.", State->DisplayName)
288     Завершает вызов без значения
290   Иначе
292     Вызывает UE_LOGF(LogAudioMixerWasapi, Warning, "FWasapiServiceWatcher: notification status for %ls: %u", State->DisplayName, pNotify->dwNotificationStatus)
300 Вызывает Owner->ArmNotification(*State)
303 Объявляет — const DWORD ActualState = ReadServiceState(State->Handle);
304 Если (ActualState != 0 && ActualState != State->LastState)
306   Вызывает Owner->OnServiceStateChanged(*State, ActualState)
```

<a id="sym-1603514"></a>

## Audio::FWasapiServiceWatcher::OnServiceStateChanged

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 310 · function

```
void Audio::FWasapiServiceWatcher::OnServiceStateChanged(FServiceWatchState & State,DWORD NewState)
```

AST · строки 310–337

```
312 Объявляет — const DWORD PreviousState = State.LastState;
313 Записывает в State.LastState значение NewState
315 Если (PreviousState != NewState)
317   Вызывает UE_LOGF(LogAudioMixerWasapi, Display, "FWasapiServiceWatcher: %ls state %ls -> %ls", State.DisplayName, ServiceStateToString(PreviousState), ServiceStateToString(NewState))
325 Если (NewState != SERVICE_RUNNING)
327   Записывает в bSawNonRunningStatus значение true
330 Если (bSawNonRunningStatus && BothServicesRunning() && RecoveryCallback)
332   Вызывает UE_LOGF(LogAudioMixerWasapi, Display, "FWasapiServiceWatcher: both services RUNNING - firing recovery callback.")
334   Записывает в bSawNonRunningStatus значение false
335   Вызывает RecoveryCallback()
```

<a id="sym-1603515"></a>

## Audio::FWasapiServiceWatcher::BothServicesRunning

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 339 · function

```
bool Audio::FWasapiServiceWatcher::BothServicesRunning() const
```

AST · строки 339–343

```
341 Возвращает AudsrvState.LastState == SERVICE_RUNNING && AebState.LastState == SERVICE_RUNNING
```

<a id="sym-1603516"></a>

## Audio::FWasapiServiceWatcher::CloseServiceHandles

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.cpp, строка 345 · function

```
void Audio::FWasapiServiceWatcher::CloseServiceHandles()
```

AST · строки 345–350

```
347 Если (AudsrvState.Handle)
347   Вызывает CloseServiceHandle(AudsrvState.Handle)
347   Записывает в AudsrvState.Handle значение nullptr
348 Если (AebState.Handle)
348   Вызывает CloseServiceHandle(AebState.Handle)
348   Записывает в AebState.Handle значение nullptr
349 Если (ScmHandle)
349   Вызывает CloseServiceHandle(ScmHandle)
349   Записывает в ScmHandle значение nullptr
```

<a id="sym-1603517"></a>

## Audio::FWasapiServiceWatcher::FWasapiServiceWatcher

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 47 · prototype

```
Audio::FWasapiServiceWatcher::FWasapiServiceWatcher()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603506)

<a id="sym-1603518"></a>

## Audio::FWasapiServiceWatcher::~FWasapiServiceWatcher

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 48 · prototype

```
Audio::FWasapiServiceWatcher::~FWasapiServiceWatcher()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603507)

<a id="sym-1603519"></a>

## Audio::FWasapiServiceWatcher::StartWatching

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 51 · prototype

```
bool Audio::FWasapiServiceWatcher::StartWatching(FOnServicesRunningCallback InCallback)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603508)

Комментарий исходника

```
Start the watcher thread. Returns false if SCM open / notification setup fails.
```

<a id="sym-1603520"></a>

## Audio::FWasapiServiceWatcher::StopWatching

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 54 · prototype

```
void Audio::FWasapiServiceWatcher::StopWatching()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603509)

Комментарий исходника

```
Stop the watcher thread and release SCM handles. Blocks until the thread exits.
```

<a id="sym-1603521"></a>

## Audio::FWasapiServiceWatcher::Run

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 57 · prototype

```
uint32 Audio::FWasapiServiceWatcher::Run()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603511)

Комментарий исходника

```
~ FRunnable
```

<a id="sym-1603522"></a>

## Audio::FWasapiServiceWatcher::Stop

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 58 · prototype

```
void Audio::FWasapiServiceWatcher::Stop()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603510)

<a id="sym-1603523"></a>

## Audio::FWasapiServiceWatcher::IsStopping

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 62 · function

```
bool Audio::FWasapiServiceWatcher::IsStopping() const
```

Возвращает результат bShouldStop.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает bShouldStop.load(std::memory_order_acquire)
```

<a id="sym-1603524"></a>

## Audio::FWasapiServiceWatcher::ServiceNotifyAPC

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 77 · prototype

```
VOID WINAPI Audio::FWasapiServiceWatcher::ServiceNotifyAPC(void * pParam)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603513)

Комментарий исходника

```
Static APC trampoline; recovers the FServiceWatchState from pNotify->pContext.
```

<a id="sym-1603525"></a>

## Audio::FWasapiServiceWatcher::OnServiceStateChanged

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 80 · prototype

```
void Audio::FWasapiServiceWatcher::OnServiceStateChanged(FServiceWatchState & State,DWORD NewState)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603514)

Комментарий исходника

```
Called from ServiceNotifyAPC on the watcher thread when a service state arrives.
```

<a id="sym-1603526"></a>

## Audio::FWasapiServiceWatcher::ArmNotification

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 83 · prototype

```
bool Audio::FWasapiServiceWatcher::ArmNotification(FServiceWatchState & State)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603512)

Комментарий исходника

```
Calls NotifyServiceStatusChangeW with our mask and re-arms the callback.
```

<a id="sym-1603527"></a>

## Audio::FWasapiServiceWatcher::BothServicesRunning

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 86 · prototype

```
bool Audio::FWasapiServiceWatcher::BothServicesRunning() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603515)

Комментарий исходника

```
True if both services are last-known RUNNING.
```

<a id="sym-1603528"></a>

## Audio::FWasapiServiceWatcher::CloseServiceHandles

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 91 · prototype

```
void Audio::FWasapiServiceWatcher::CloseServiceHandles()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603516)

Комментарий исходника

```
Closes ScmHandle and both per-service handles if open. Null-safe; pairs with
 the synchronous opens in StartWatching. Called from StopWatching after the
 watcher thread has joined, and from StartWatching's failure cleanup paths.
```

<a id="sym-1603529"></a>

## Audio::FWasapiServiceWatcher::StartWatching

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 119 · function

```
bool Audio::FWasapiServiceWatcher::StartWatching(FOnServicesRunningCallback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–119

```
119 Возвращает false
```

<a id="sym-1603530"></a>

## Audio::FWasapiServiceWatcher::StopWatching

Source/Runtime/Windows/AudioMixerWasapi/Private/WasapiServiceWatcher.h, строка 120 · function

```
void Audio::FWasapiServiceWatcher::StopWatching()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1603531"></a>

## Audio::RegisterForSessionEvents

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 36 · function

```
void Audio::RegisterForSessionEvents(const FString & InDeviceId)
```

AST · строки 36–42

```
38 Если (WindowsNotificationClient)
40   Вызывает WindowsNotificationClient->RegisterForSessionNotifications(InDeviceId)
```

<a id="sym-1603532"></a>

## Audio::UnregisterForSessionEvents

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 43 · function

```
void Audio::UnregisterForSessionEvents()
```

AST · строки 43–49

```
45 Если (WindowsNotificationClient)
47   Вызывает WindowsNotificationClient->UnregisterForSessionNotifications()
```

<a id="sym-1603533"></a>

## Audio::FMixerPlatformXAudio2::RegisterDeviceChangedListener

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 51 · function

```
void Audio::FMixerPlatformXAudio2::RegisterDeviceChangedListener()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
```

AST · строки 51–69

```
53 Если (!WindowsNotificationClient.IsValid())
56   Записывает в WindowsNotificationClient значение TSharedPtr<FWindowsMMNotificationClient>( new FWindowsMMNotificationClient, [](FWindowsMMNotificationClient* InPtr) { InPtr->ReleaseClient(); } )
61 Если (!DeviceInfoCache.IsValid())
64   Записывает в DeviceInfoCache значение MakeUnique<FWindowsMMDeviceCache>()
65   Вызывает WindowsNotificationClient->RegisterDeviceChangedListener(static_cast<FWindowsMMDeviceCache*>(DeviceInfoCache.Get()))
68 Вызывает WindowsNotificationClient->RegisterDeviceChangedListener(this)
```

<a id="sym-1603534"></a>

## Audio::FMixerPlatformXAudio2::RegisterDeviceChangedListener::__anon43eed7960102

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 58 · function

```
Audio::FMixerPlatformXAudio2::RegisterDeviceChangedListener::__anon43eed7960102(FWindowsMMNotificationClient* InPtr)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Вызывает InPtr->ReleaseClient()
```

<a id="sym-1603535"></a>

## Audio::FMixerPlatformXAudio2::UnregisterDeviceChangedListener

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 71 · function

```
void Audio::FMixerPlatformXAudio2::UnregisterDeviceChangedListener()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
```

AST · строки 71–85

```
73 Если (WindowsNotificationClient.IsValid())
75   Если (DeviceInfoCache.IsValid())
78     Вызывает WindowsNotificationClient->UnRegisterDeviceDeviceChangedListener(static_cast<FWindowsMMDeviceCache*>(DeviceInfoCache.Get()))
80     Вызывает DeviceInfoCache.Reset()
83   Вызывает WindowsNotificationClient->UnRegisterDeviceDeviceChangedListener(this)
```

<a id="sym-1603536"></a>

## Audio::FMixerPlatformXAudio2::OnDefaultCaptureDeviceChanged

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 87 · function

```
void Audio::FMixerPlatformXAudio2::OnDefaultCaptureDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
```

AST · строки 87–93

```
89 Если (UAudioDeviceNotificationSubsystem* AudioDeviceNotifSubsystem = UAudioDeviceNotificationSubsystem::Get())
91   Вызывает AudioDeviceNotifSubsystem->OnDefaultCaptureDeviceChanged(InAudioDeviceRole, DeviceId)
```

<a id="sym-1603537"></a>

## Audio::FMixerPlatformXAudio2::OnDefaultRenderDeviceChanged

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 95 · function

```
void Audio::FMixerPlatformXAudio2::OnDefaultRenderDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
```

AST · строки 95–119

```
102 Если (InAudioDeviceRole == EAudioDeviceRole::Console)
104   Вызывает UE_LOGF(LogAudioMixer, Display, "FMixerPlatformXAudio2: Changing default audio render device to new device: Role=%ls, DeviceName=%ls, InstanceID=%d", Audio::ToString(InAudioDeviceRole), *WindowsNotificationClient->GetFriendlyName(DeviceId), InstanceID)
109   Если (GetIsListeningForDeviceEvents())
111     Вызывает RequestDeviceSwap(DeviceId, /* force */true, TEXT("FMixerPlatformXAudio2::OnDefaultRenderDeviceChanged"))
115 Если (UAudioDeviceNotificationSubsystem* AudioDeviceNotifSubsystem = UAudioDeviceNotificationSubsystem::Get())
117   Вызывает AudioDeviceNotifSubsystem->OnDefaultRenderDeviceChanged(InAudioDeviceRole, DeviceId)
```

<a id="sym-1603538"></a>

## Audio::FMixerPlatformXAudio2::OnDeviceAdded

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 121 · function

```
void Audio::FMixerPlatformXAudio2::OnDeviceAdded(const FString & DeviceId,bool bIsRenderDevice)
```

AST · строки 121–149

```
124 Если (!bIsRenderDevice)
126   Завершает вызов без значения
131 Объявляет — const FString AudioDeviceId = GetOriginalAudioDeviceId();
132 Если (AudioStreamInfo.DeviceInfo.DeviceId != AudioDeviceId && DeviceId == AudioDeviceId)
134   Вызывает UE_LOGF(LogAudioMixer, Display, "FMixerPlatformXAudio2: Original audio device re-added. Moving audio back to original audio device: DeviceName=%ls, bRenderDevice=%d, InstanceID=%d", *WindowsNotificationClient->GetFriendlyName(*AudioDeviceId), (int32)bIsRenderDevice, InstanceID)
139   Если (GetIsListeningForDeviceEvents())
141     Вызывает RequestDeviceSwap(AudioDeviceId, /*force */ true, TEXT("FMixerPlatformXAudio2::OnDeviceAdded"))
145 Если (UAudioDeviceNotificationSubsystem* AudioDeviceNotifSubsystem = UAudioDeviceNotificationSubsystem::Get())
147   Вызывает AudioDeviceNotifSubsystem->OnDeviceAdded(DeviceId, bIsRenderDevice)
```

<a id="sym-1603539"></a>

## Audio::FMixerPlatformXAudio2::OnDeviceRemoved

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 151 · function

```
void Audio::FMixerPlatformXAudio2::OnDeviceRemoved(const FString & DeviceId,bool bIsRenderDevice)
```

AST · строки 151–177

```
154 Если (!bIsRenderDevice)
156   Завершает вызов без значения
160 Если (AudioStreamInfo.DeviceInfo.DeviceId == DeviceId)
162   Вызывает UE_LOGF(LogAudioMixer, Display, "FMixerPlatformXAudio2: Audio device removed [%ls], falling back to other windows default device. bIsRenderDevice=%d, InstanceID=%d", *WindowsNotificationClient->GetFriendlyName(DeviceId), (int32)bIsRenderDevice, InstanceID)
167   Если (GetIsListeningForDeviceEvents())
169     Вызывает RequestDeviceSwap(TEXT(""), /* force */ true, TEXT("FMixerPlatformXAudio2::OnDeviceRemoved"))
173 Если (UAudioDeviceNotificationSubsystem* AudioDeviceNotifSubsystem = UAudioDeviceNotificationSubsystem::Get())
175   Вызывает AudioDeviceNotifSubsystem->OnDeviceRemoved(DeviceId, bIsRenderDevice)
```

<a id="sym-1603540"></a>

## Audio::FMixerPlatformXAudio2::OnDeviceStateChanged

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 179 · function

```
void Audio::FMixerPlatformXAudio2::OnDeviceStateChanged(const FString & DeviceId,const EAudioDeviceState InState,bool bIsRenderDevice)
```

AST · строки 179–207

```
182 Если (!bIsRenderDevice)
184   Завершает вызов без значения
189 Если (AudioStreamInfo.DeviceInfo.DeviceId == DeviceId && !AudioStreamInfo.DeviceInfo.bIsSystemDefault && (InState == EAudioDeviceState::Disabled || InState == EAudioDeviceState::NotPresent || InState == EAudioDeviceState::Unplugged))
192   Вызывает UE_LOGF(LogAudioMixer, Display, "FMixerPlatformXAudio2: Audio device not available [%ls], falling back to other windows default device. InState=%d, bIsRenderDevice=%d, InstanceID=%d", *WindowsNotificationClient->GetFriendlyName(DeviceId), (int32)InState, (int32)bIsRenderDevice, InstanceID)
197   Если (GetIsListeningForDeviceEvents())
199     Вызывает RequestDeviceSwap(TEXT(""), /* force */ true, TEXT("FMixerPlatformXAudio2::OnDeviceStateChanged"))
203 Если (UAudioDeviceNotificationSubsystem* AudioDeviceNotifSubsystem = UAudioDeviceNotificationSubsystem::Get())
205   Вызывает AudioDeviceNotifSubsystem->OnDeviceStateChanged(DeviceId, InState, bIsRenderDevice)
```

<a id="sym-1603541"></a>

## Audio::FMixerPlatformXAudio2::GetDeviceId

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 209 · function

```
FString Audio::FMixerPlatformXAudio2::GetDeviceId() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS
```

AST · строки 209–212

```
211 Возвращает AudioStreamInfo.DeviceInfo.DeviceId
```

<a id="sym-1603542"></a>

## Audio::FMixerPlatformXAudio2::RegisterDeviceChangedListener

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 222 · function

```
void Audio::FMixerPlatformXAudio2::RegisterDeviceChangedListener()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS → #else
```

AST · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-1603543"></a>

## Audio::FMixerPlatformXAudio2::UnregisterDeviceChangedListener

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 223 · function

```
void Audio::FMixerPlatformXAudio2::UnregisterDeviceChangedListener()
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS → #else
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1603544"></a>

## Audio::FMixerPlatformXAudio2::OnDefaultCaptureDeviceChanged

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 224 · function

```
void Audio::FMixerPlatformXAudio2::OnDefaultCaptureDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS → #else
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-1603545"></a>

## Audio::FMixerPlatformXAudio2::OnDefaultRenderDeviceChanged

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 225 · function

```
void Audio::FMixerPlatformXAudio2::OnDefaultRenderDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS → #else
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-1603546"></a>

## Audio::FMixerPlatformXAudio2::OnDeviceAdded

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 226 · function

```
void Audio::FMixerPlatformXAudio2::OnDeviceAdded(const FString & DeviceId,bool bIsRender)
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1603547"></a>

## Audio::FMixerPlatformXAudio2::OnDeviceRemoved

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 227 · function

```
void Audio::FMixerPlatformXAudio2::OnDeviceRemoved(const FString & DeviceId,bool bIsRender)
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1603548"></a>

## Audio::FMixerPlatformXAudio2::OnDeviceStateChanged

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 228 · function

```
void Audio::FMixerPlatformXAudio2::OnDeviceStateChanged(const FString & DeviceId,const EAudioDeviceState InState,bool bIsRender)
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-1603549"></a>

## Audio::FMixerPlatformXAudio2::GetDeviceId

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformWindows.cpp, строка 229 · function

```
FString Audio::FMixerPlatformXAudio2::GetDeviceId() const
```

Внешние ветви препроцессора по исходному тексту

```
#if PLATFORM_WINDOWS → #else
```

AST · строки 229–232

```
231 Возвращает AudioStreamInfo.DeviceInfo.DeviceId
```

<a id="sym-1603550"></a>

## GetXAudio2ProcessorsToUse

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 55 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END XAUDIO2_PROCESSOR GetXAudio2ProcessorsToUse()
```

AST · строки 55–72

```
57 Объявляет — XAUDIO2_PROCESSOR ProcessorsToUse = (XAUDIO2_PROCESSOR)FPlatformAffinity::GetAudioRenderThreadMask();
62 Если (ProcessorsToUse == XAUDIO2_ANY_PROCESSOR)
64   Ветка препроцессора — #ifdef XAUDIO2_USE_DEFAULT_PROCESSOR
65     Записывает в ProcessorsToUse значение XAUDIO2_USE_DEFAULT_PROCESSOR
66     Ветка препроцессора — #else
67       Записывает в ProcessorsToUse значение XAUDIO2_DEFAULT_PROCESSOR
71 Возвращает ProcessorsToUse
```

<a id="sym-1603551"></a>

## Audio::FXAudio2VoiceCallback::OnBufferEnd

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 93 · function

```
void Audio::FXAudio2VoiceCallback::OnBufferEnd(void * BufferContext)
```

AST · строки 93–100

```
95 Вызывает SCOPED_NAMED_EVENT(FXAudio2VoiceCallback_OnBufferEnd, FColor::Blue)
97 Вызывает check(BufferContext)
98 Объявляет — IAudioMixerPlatformInterface* MixerPlatform = (IAudioMixerPlatformInterface*)BufferContext;
99 Вызывает MixerPlatform->ReadNextBuffer()
```

<a id="sym-1603552"></a>

## Audio::FMixerPlatformXAudio2::FMixerPlatformXAudio2

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 125 · function

```
Audio::FMixerPlatformXAudio2::FMixerPlatformXAudio2()
```

AST · строки 125–136

```
126 Инициализирует — : XAudio2System(nullptr) , OutputAudioStreamMasteringVoice(nullptr) , OutputAudioStreamSourceVoice(nullptr) , TimeSinceNullDeviceWasLastChecked(0.0f) , bIsInitialized(false) , bIsDeviceOpen(false)
133 Ветка препроцессора — #if PLATFORM_WINDOWS
134   Вызывает FPlatformMisc::CoInitialize()
```

<a id="sym-1603553"></a>

## Audio::FMixerPlatformXAudio2::~FMixerPlatformXAudio2

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 138 · function

```
Audio::FMixerPlatformXAudio2::~FMixerPlatformXAudio2()
```

AST · строки 138–143

```
140 Ветка препроцессора — #if PLATFORM_WINDOWS
141   Вызывает FPlatformMisc::CoUninitialize()
```

<a id="sym-1603554"></a>

## Audio::RegisterForSessionEvents

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 147 · prototype

```
void Audio::RegisterForSessionEvents(const FString & InDeviceId)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603531)

Комментарий исходника

```
Dirty extern for now.
```

<a id="sym-1603555"></a>

## Audio::FMixerPlatformXAudio2::CheckThreadedDeviceSwap

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 150 · function

```
bool Audio::FMixerPlatformXAudio2::CheckThreadedDeviceSwap()
```

AST · строки 150–157

```
152 Объявляет — bool bDidStopGeneratingAudio = false;
153 Ветка препроцессора — #if PLATFORM_WINDOWS
154   Записывает в bDidStopGeneratingAudio значение FAudioMixerPlatformSwappable::CheckThreadedDeviceSwap()
156 Возвращает bDidStopGeneratingAudio
```

<a id="sym-1603556"></a>

## Audio::FMixerPlatformXAudio2::PreDeviceSwap

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 159 · function

```
bool Audio::FMixerPlatformXAudio2::PreDeviceSwap()
```

AST · строки 159–189

```
162 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
164 Если (DeviceSwapContext.IsValid())
167   Записывает в DeviceSwapContext->PreviousSystem значение XAudio2System
168   Записывает в DeviceSwapContext->PreviousMasteringVoice значение OutputAudioStreamMasteringVoice
169   Записывает в DeviceSwapContext->PreviousSourceVoice значение OutputAudioStreamSourceVoice
170   Записывает в DeviceSwapContext->Callbacks значение &OutputVoiceCallback
171   Записывает в DeviceSwapContext->RenderingSampleRate значение OpenStreamParams.SampleRate
174   Записывает в XAudio2System значение nullptr
175   Записывает в OutputAudioStreamMasteringVoice значение nullptr
176   Записывает в OutputAudioStreamSourceVoice значение nullptr
178   Вызывает UE_LOGF(LogAudioMixer, Display, "FMixerPlatformXAudio2::PreDeviceSwap - Starting swap to [%ls]", DeviceSwapContext->RequestedDeviceId.IsEmpty() ? TEXT("[System Default]") : *DeviceSwapContext->RequestedDeviceId)
180   Возвращает true
182 Иначе
184   Вызывает UE_LOGF(LogAudioMixer, Warning, "FMixerPlatformXAudio2::PreDeviceSwap - null device swap context")
185   Возвращает false
188 Возвращает false
```

<a id="sym-1603557"></a>

## Audio::FMixerPlatformXAudio2::EnqueueAsyncDeviceSwap

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 191 · function

```
void Audio::FMixerPlatformXAudio2::EnqueueAsyncDeviceSwap()
```

AST · строки 191–212

```
193 Вызывает UE_LOGF(LogAudioMixer, Display, "FMixerPlatformXAudio2::EnqueueAsyncDeviceSwap - enqueuing async device swap")
194 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
196 Объявляет — TFunction<TUniquePtr<FDeviceSwapResult>()> AsyncDeviceSwap = [this]() mutable -> TUniquePtr<FDeviceSwapResult> { // Transfer ownership of DeviceSwapContext to the async task. TUniquePtr<FXAudio2DeviceSwapContext> TempContext; { FScopeLock Lock(&DeviceSwapCriticalSection); if (AudioStreamInfo.StreamState == EAudioOutputStreamState::SwappingDevice) { TempContext = MoveTemp(DeviceSwapContext); } } return PerformDeviceSwap(MoveTemp(TempContext)); };
211 Вызывает SetActiveDeviceSwapFuture(Async(EAsyncExecution::TaskGraph, MoveTemp(AsyncDeviceSwap)))
```

<a id="sym-1603558"></a>

## Audio::FMixerPlatformXAudio2::EnqueueAsyncDeviceSwap::__anon71ed0c670102

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 197 · function

```
TUniquePtr<FDeviceSwapResult> Audio::FMixerPlatformXAudio2::EnqueueAsyncDeviceSwap::__anon71ed0c670102()
```

Лямбда AST · строки 197–210

```
196 Захват лямбды — [this]
199 Объявляет — TUniquePtr<FXAudio2DeviceSwapContext> TempContext;
201 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
203 Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::SwappingDevice)
205   Записывает в TempContext значение MoveTemp(DeviceSwapContext)
209 Возвращает PerformDeviceSwap(MoveTemp(TempContext))
```

<a id="sym-1603559"></a>

## Audio::FMixerPlatformXAudio2::PostDeviceSwap

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 214 · function

```
bool Audio::FMixerPlatformXAudio2::PostDeviceSwap()
```

AST · строки 214–268

```
216 Объявляет — bool bDidSucceed = false;
217 Объявляет — const FXAudio2DeviceSwapResult* DeviceSwapResult = static_cast<const FXAudio2DeviceSwapResult*>(GetDeviceSwapResult());
219 Если (DeviceSwapResult && DeviceSwapResult->IsNewDeviceReady())
221   Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
223   Записывает в XAudio2System значение DeviceSwapResult->NewSystem
224   Записывает в OutputAudioStreamMasteringVoice значение DeviceSwapResult->NewMasteringVoice
225   Записывает в OutputAudioStreamSourceVoice значение DeviceSwapResult->NewSourceVoice
228   Если (XAudio2System && OutputAudioStreamSourceVoice && OutputAudioStreamMasteringVoice)
230     Объявляет — HRESULT Result;
232     Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_PostDeviceSwap_StartEngine, FColor::Blue)
233     Записывает в Result значение XAudio2System->StartEngine()
235     Если (SUCCEEDED(Result))
238       Записывает в AudioStreamInfo.DeviceInfo значение DeviceSwapResult->DeviceInfo
241       Вызывает UE_LOGF(LogAudioMixer, Display, "FMixerPlatformXAudio2::PostDeviceSwap - successful Swap new Device is (NumChannels=%u, SampleRate=%u, DeviceID=%ls, Name=%ls), Reason=%ls, InstanceID=%d, DurationMS=%.2f", (uint32)AudioStreamInfo.DeviceInfo.NumChannels, (uint32)AudioStreamInfo.DeviceInfo.SampleRate, *AudioStreamInfo.DeviceInfo.DeviceId, *AudioStreamInfo.DeviceInfo.Name, *DeviceSwapResult->SwapReason, InstanceID, DeviceSwapResult->SuccessfulDurationMs)
246       Объявляет — const int32 NumOutputSamples = AudioStreamInfo.NumOutputFrames * AudioStreamInfo.DeviceInfo.NumChannels;
247       Если (ensure(NumOutputSamples > 0))
249         Вызывает OutputBuffer.Init(AudioStreamInfo.AudioMixer, NumOutputSamples, NumOutputBuffers, AudioStreamInfo.DeviceInfo.Format)
252       Записывает в bDidSucceed значение true
254     Иначе
256       Вызывает XAUDIO2_LOG_AND_HANDLE_ON_FAIL("XAudio2System->StartEngine()", Result, {/* nop */})
259   Иначе
265 Вызывает ResetActiveDeviceSwapFuture()
267 Возвращает bDidSucceed
```

<a id="sym-1603560"></a>

## Audio::FMixerPlatformXAudio2::ResumePlaybackOnNewDevice

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 270 · function

```
void Audio::FMixerPlatformXAudio2::ResumePlaybackOnNewDevice()
```

AST · строки 270–282

```
272 Если (DeviceSwapContext.IsValid())
275   Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::SwappingDevice
276   Вызывает UE_LOGF(LogAudioMixer, Display, "FMixerPlatformXAudio2::ResumePlaybackOnNewDevice - device swap requested during previous device swap...not resuming audio")
278 Иначе
280   Вызывает FAudioMixerPlatformSwappable::ResumePlaybackOnNewDevice()
```

<a id="sym-1603561"></a>

## Audio::FMixerPlatformXAudio2::SynchronousDeviceSwap

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 284 · function

```
void Audio::FMixerPlatformXAudio2::SynchronousDeviceSwap()
```

AST · строки 284–295

```
287 Объявляет — TUniquePtr<FDeviceSwapResult> DeviceSwapResult = PerformDeviceSwap(TUniquePtr<FXAudio2DeviceSwapContext>(MoveTemp(DeviceSwapContext)));
290 Объявляет — TPromise<TUniquePtr<FDeviceSwapResult>> Promise;
293 Вызывает Promise.SetValue(MoveTemp(DeviceSwapResult))
294 Вызывает SetActiveDeviceSwapFuture(Promise.GetFuture())
```

<a id="sym-1603562"></a>

## Audio::FMixerPlatformXAudio2::PerformDeviceSwap

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 297 · function

```
TUniquePtr<FDeviceSwapResult> Audio::FMixerPlatformXAudio2::PerformDeviceSwap(TUniquePtr<FXAudio2DeviceSwapContext> && InDeviceContext)
```

AST с фрагментами · строки 297–439

```
301 Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_PerformDeviceSwap, FColor::Blue)
303 Объявляет — const uint64 StartTimeCycles = FPlatformTime::Cycles64();
306 Объявляет — FScopedCoInitialize ScopedCoInitialize;
309 Если (!InDeviceContext.IsValid())
311   Вызывает UE_LOGF(LogAudioMixer, Error, "FMixerPlatformXAudio2::PerformDeviceSwap - failed due to invalid DeviceSwapContext")
312   Возвращает {}
315 Вызывает UE_LOGF(LogAudioMixer, Display, "FMixerPlatformXAudio2::PerformDeviceSwap - AsyncTask Start. Because=%ls", *InDeviceContext->DeviceSwapReason)
318 Если (InDeviceContext->PreviousSystem)
320   Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_AsyncDeleteCreate_StopEngine, FColor::Blue)
321   Вызывает InDeviceContext->PreviousSystem->StopEngine()
325 Если (InDeviceContext->PreviousSourceVoice)
328   Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_AsyncDeleteCreate_FlushSourceBuffers, FColor::Blue)
329   Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(InDeviceContext->PreviousSourceVoice->FlushSourceBuffers(), /* nop */ )
331   Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_AsyncDeleteCreate_DestroySourceVoice, FColor::Blue)
332   Вызывает InDeviceContext->PreviousSourceVoice->DestroyVoice()
333   Записывает в InDeviceContext->PreviousSourceVoice значение nullptr
337 Если (InDeviceContext->PreviousMasteringVoice)
339   Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_AsyncDeleteCreate_DestroyMasterVoice, FColor::Blue)
340   Вызывает InDeviceContext->PreviousMasteringVoice->DestroyVoice()
341   Записывает в InDeviceContext->PreviousMasteringVoice значение nullptr
346 Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_AsyncDeleteCreate_DestroySystem, FColor::Blue)
347 Вызывает SAFE_RELEASE(InDeviceContext->PreviousSystem)
348 Записывает в InDeviceContext->PreviousSystem значение nullptr
352 Если (!InDeviceContext->NewDevice.IsSet())
354   Возвращает {}
357 Объявляет — TUniquePtr<FXAudio2DeviceSwapResult> DeviceSwapResult = MakeUnique<FXAudio2DeviceSwapResult>();
361 Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_AsyncDeleteCreate_CreateSystem, FColor::Blue)
362 Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(XAudio2Create(&DeviceSwapResult->NewSystem, 0, GetXAudio2ProcessorsToUse()), return {})
367 Вызывает check(InDeviceContext->NewDevice->NumChannels <= XAUDIO2_MAX_AUDIO_CHANNELS)
368 Вызывает check(InDeviceContext->NewDevice->SampleRate >= XAUDIO2_MIN_SAMPLE_RATE)
369 Вызывает check(InDeviceContext->NewDevice->SampleRate <= XAUDIO2_MAX_SAMPLE_RATE)
371 Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_AsyncDeleteCreate_CreateMasterVoice, FColor::Blue)
372 Записывает в DeviceSwapResult->NewMasteringVoice значение CreateMasteringVoice(*DeviceSwapResult->NewSystem, *InDeviceContext->NewDevice, InDeviceContext->bUseDefaultDevice)
373 Если (!DeviceSwapResult->NewMasteringVoice)
375   Вызывает SAFE_RELEASE(DeviceSwapResult->NewSystem)
376   Возвращает {}
382 Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_AsyncDeleteCreate_CreateSourceVoice, FColor::Blue)
385 Объявляет — WAVEFORMATEX Format = { 0 };
386 Записывает в Format.nChannels значение InDeviceContext->NewDevice->NumChannels
387 Записывает в Format.nSamplesPerSec значение InDeviceContext->RenderingSampleRate
388 Записывает в Format.wFormatTag значение WAVE_FORMAT_IEEE_FLOAT
389 Записывает в Format.nAvgBytesPerSec значение Format.nSamplesPerSec * sizeof(float) * Format.nChannels
390 Записывает в Format.nBlockAlign значение sizeof(float) * Format.nChannels
391 Записывает в Format.wBitsPerSample значение sizeof(float) * 8
394 Объявляет — HRESULT Result = DeviceSwapResult->NewSystem->CreateSourceVoice( &DeviceSwapResult->NewSourceVoice, &Format, XAUDIO2_VOICE_NOPITCH, XAUDIO2_DEFAULT_FREQ_RATIO, InDeviceContext->Callbacks, nullptr, nullptr );
404 Если (FAILED(Result))
406   Если (DeviceSwapResult->NewSourceVoice)
408     Вызывает DeviceSwapResult->NewSourceVoice->DestroyVoice()
409     Записывает в DeviceSwapResult->NewSourceVoice значение nullptr
412   Если (DeviceSwapResult->NewMasteringVoice)
414     Вызывает DeviceSwapResult->NewMasteringVoice->DestroyVoice()
415     Записывает в DeviceSwapResult->NewMasteringVoice значение nullptr
418   Вызывает SAFE_RELEASE(DeviceSwapResult->NewSystem)
419   Вызывает XAUDIO2_LOG_AND_HANDLE_ON_FAIL("XAudio2System->CreateSourceVoice", Result, return {})
424 Если (GThreadedSwapDebugExtraTimeMs > 0.f)
426   Вызывает FPlatformProcess::Sleep(GThreadedSwapDebugExtraTimeMs / 1000.f)
430 Ветка препроцессора — #if PLATFORM_WINDOWS
431   Вызывает RegisterForSessionEvents(InDeviceContext->RequestedDeviceId)
434 Записывает в DeviceSwapResult->SuccessfulDurationMs значение FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - StartTimeCycles)
435 Записывает в DeviceSwapResult->DeviceInfo значение InDeviceContext->NewDevice.Get(FAudioPlatformDeviceInfo())
436 Записывает в DeviceSwapResult->SwapReason значение InDeviceContext->DeviceSwapReason
438 Возвращает DeviceSwapResult
```

<a id="sym-1603563"></a>

## Audio::FMixerPlatformXAudio2::ResetXAudio2System

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 441 · function

```
bool Audio::FMixerPlatformXAudio2::ResetXAudio2System()
```

AST с фрагментами · строки 441–454

```
443 Вызывает SAFE_RELEASE(XAudio2System)
445 Записывает в XAudio2System значение nullptr
446 Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR( XAudio2Create(&XAudio2System, GetCreateFlags(), GetXAudio2ProcessorsToUse()), return false)
450 Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(XAudio2System->RegisterForCallbacks(this), return false)
453 Возвращает true
```

<a id="sym-1603564"></a>

## Audio::FMixerPlatformXAudio2::InitializeHardware

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 456 · function

```
bool Audio::FMixerPlatformXAudio2::InitializeHardware()
```

AST · строки 456–492

```
458 Если (bIsInitialized)
460   Вызывает AUDIO_PLATFORM_LOG_ONCE(TEXT("XAudio2 already initialized."), Warning)
461   Возвращает false
464 Объявляет — const uint32 Flags = GetCreateFlags();
465 Если (!XAudio2System && FAILED(XAudio2Create(&XAudio2System, Flags, GetXAudio2ProcessorsToUse())))
467   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("Audio", "XAudio2Error", "Failed to initialize audio. This may be an issue with your installation of XAudio 2.7. XAudio2 is available in the DirectX End-User Runtime (June 2010)."))
468   Возвращает false
471 Ветка препроцессора — #if XAUDIO2_DEBUG_ENABLED
472   Объявляет — XAUDIO2_DEBUG_CONFIGURATION DebugConfiguration = { 0 };
473   Записывает в DebugConfiguration.TraceMask значение XAUDIO2_LOG_ERRORS | XAUDIO2_LOG_WARNINGS
474   Вызывает XAudio2System->SetDebugConfiguration(&DebugConfiguration, 0)
477 Если (FAILED(XAudio2System->RegisterForCallbacks(this)))
479   Вызывает UE_LOGF(LogAudioMixer, Error, "Failed to register for callbacks.")
482 Если (IAudioMixer::ShouldRecycleThreads())
486   Вызывает CreateNullDeviceThread([] {}, 1.0f, true)
489 Записывает в bIsInitialized значение true
491 Возвращает true
```

<a id="sym-1603565"></a>

## Audio::FMixerPlatformXAudio2::InitializeHardware::__anon71ed0c670202

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 486 · function

```
Audio::FMixerPlatformXAudio2::InitializeHardware::__anon71ed0c670202
```

Лямбда AST · строки 486–486

```
486 Захват лямбды — []
486 Пустое тело функции.
```

<a id="sym-1603566"></a>

## Audio::FMixerPlatformXAudio2::TeardownHardware

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 494 · function

```
bool Audio::FMixerPlatformXAudio2::TeardownHardware()
```

AST · строки 494–514

```
496 Если (!bIsInitialized)
498   Вызывает AUDIO_PLATFORM_LOG_ONCE(TEXT("XAudio2 was already tore down."), Warning)
499   Возвращает false
503 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
505 Если (XAudio2System)
507   Вызывает XAudio2System->UnregisterForCallbacks(this)
509 Вызывает SAFE_RELEASE(XAudio2System)
511 Записывает в bIsInitialized значение false
513 Возвращает true
```

<a id="sym-1603567"></a>

## Audio::FMixerPlatformXAudio2::IsInitialized

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 516 · function

```
bool Audio::FMixerPlatformXAudio2::IsInitialized() const
```

AST · строки 516–519

```
518 Возвращает bIsInitialized
```

<a id="sym-1603568"></a>

## Audio::FMixerPlatformXAudio2::GetNumOutputDevices

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 521 · function

```
bool Audio::FMixerPlatformXAudio2::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

AST с фрагментами · строки 521–565

```
523 Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_GetNumOutputDevices, FColor::Blue)
526 Если (IAudioPlatformDeviceInfoCache* Cache = GetDeviceInfoCache())
528   Записывает в OutNumOutputDevices значение Cache->GetAllActiveOutputDevices().Num()
529   Возвращает true
532 Записывает в OutNumOutputDevices значение 0
534 Если (!bIsInitialized)
536   Вызывает AUDIO_PLATFORM_LOG_ONCE(TEXT("XAudio2 was not initialized."), Error)
537   Возвращает false
540 Ветка препроцессора — #if XAUDIO_SUPPORTS_DEVICE_DETAILS
542   Объявляет — IMMDeviceEnumerator* DeviceEnumerator = nullptr;
543   Объявляет — IMMDeviceCollection* DeviceCollection = nullptr;
544   Объявляет — bool bSuccess = false;
546   Фрагмент с неоднозначным синтаксисом — XAUDIO2_CALL_AND_HANDLE_ERROR(CoCreateInstance(__uuidof(MMDeviceEnumerator), NULL, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&DeviceEnumerator)), goto Cleanup)
546   Операция — ;
548   Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(DeviceEnumerator->EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE, &DeviceCollection), goto Cleanup)
550   Объявляет — uint32 DeviceCount;
551   Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(DeviceCollection->GetCount(&DeviceCount), goto Cleanup)
553   Записывает в OutNumOutputDevices значение DeviceCount
554   Записывает в bSuccess значение true
556   Операция — Cleanup: SAFE_RELEASE(DeviceCollection);
558   Вызывает SAFE_RELEASE(DeviceEnumerator)
560   Возвращает bSuccess
561   Ветка препроцессора — #else
562     Записывает в OutNumOutputDevices значение 1
563     Возвращает true
```

<a id="sym-1603569"></a>

## Audio::GetMMDeviceInfo

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 568 · function

```
bool Audio::GetMMDeviceInfo(IMMDevice * MMDevice,FAudioPlatformDeviceInfo & OutInfo)
```

AST с фрагментами · строки 568–720

```
570 Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_GetMMDeviceInfo, FColor::Blue)
572 Вызывает check(MMDevice)
574 Вызывает OutInfo.Reset()
576 Объявляет — bool bSuccess = false;
577 Объявляет — IPropertyStore *PropertyStore = nullptr;
578 Объявляет — WAVEFORMATEX* WaveFormatEx = nullptr;
579 Объявляет — PROPVARIANT FriendlyName;
580 Объявляет — PROPVARIANT DeviceFormat;
581 Объявляет — LPWSTR DeviceId;
583 Вызывает check(MMDevice)
584 Вызывает PropVariantInit(&FriendlyName)
585 Вызывает PropVariantInit(&DeviceFormat)
588 Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(MMDevice->GetId(&DeviceId), goto Cleanup)
591 Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(MMDevice->OpenPropertyStore(STGM_READ, &PropertyStore), goto Cleanup)
593 Ветка препроцессора — #if PLATFORM_WINDOWS
595   Вызывает PropVariantInit(&FriendlyName)
596   Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(PropertyStore->GetValue(PKEY_Device_FriendlyName, &FriendlyName), goto Cleanup)
597   Записывает в OutInfo.Name значение FString(FriendlyName.pwszVal)
601 Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(PropertyStore->GetValue(PKEY_AudioEngine_DeviceFormat, &DeviceFormat), goto Cleanup)
604 Записывает в WaveFormatEx значение (WAVEFORMATEX *)DeviceFormat.blob.pBlobData
605 Если (!WaveFormatEx)
608   Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(PropertyStore->GetValue(PKEY_AudioEngine_OEMFormat, &DeviceFormat), goto Cleanup)
610   Записывает в WaveFormatEx значение (WAVEFORMATEX*)DeviceFormat.blob.pBlobData
611   Если (!ensure(DeviceFormat.blob.pBlobData))
613     Переходит к метке — goto Cleanup;
618 Записывает в bSuccess значение true
620 Записывает в OutInfo.DeviceId значение FString(DeviceId)
621 Записывает в OutInfo.NumChannels значение FMath::Clamp((int32)WaveFormatEx->nChannels, 2, 8)
622 Записывает в OutInfo.SampleRate значение WaveFormatEx->nSamplesPerSec
625 Записывает в OutInfo.Format значение EAudioMixerStreamDataFormat::Float
627 Вызывает OutInfo.OutputChannelArray.Reset()
630 Если (WaveFormatEx->wFormatTag == WAVE_FORMAT_EXTENSIBLE)
633   Объявляет — const WAVEFORMATEXTENSIBLE* WaveFormatExtensible = (WAVEFORMATEXTENSIBLE*)WaveFormatEx;
641   Объявляет — uint32 ChanCount = 0;
642   Цикл — for (uint32 ChannelTypeIndex = 0; ChannelTypeIndex < EAudioMixerChannel::ChannelTypeCount && ChanCount < (uint32)OutInfo.NumChannels; ++ChannelTypeIndex)
644     Если (WaveFormatExtensible->dwChannelMask & ChannelTypeMap[ChannelTypeIndex])
646       Вызывает OutInfo.OutputChannelArray.Add((EAudioMixerChannel::Type)ChannelTypeIndex)
647       Операция — ++ChanCount
652   Если (ChanCount < (uint32)OutInfo.NumChannels)
654     Вызывает UE_LOGF(LogAudioMixer, Warning, "Did not find the channel type flags for audio device '%ls'. Reverting to a default channel ordering.", *OutInfo.Name)
656     Вызывает OutInfo.OutputChannelArray.Reset()
658     Объявляет — static EAudioMixerChannel::Type DefaultChannelOrdering[] = { EAudioMixerChannel::FrontLeft, EAudioMixerChannel::FrontRight, EAudioMixerChannel::FrontCenter, EAudioMixerChannel::LowFrequency, EAudioMixerChannel::SideLeft, EAudioMixerChannel::SideRight, EAudioMixerChannel::BackLeft, EAudioMixerChannel::BackRight, };
669     Объявляет — EAudioMixerChannel::Type* ChannelOrdering = DefaultChannelOrdering;
672     Если (OutInfo.NumChannels == 4)
674       Объявляет — static EAudioMixerChannel::Type DefaultChannelOrderingQuad[] = { EAudioMixerChannel::FrontLeft, EAudioMixerChannel::FrontRight, EAudioMixerChannel::BackLeft, EAudioMixerChannel::BackRight, };
681       Записывает в ChannelOrdering значение DefaultChannelOrderingQuad
683     Иначе
683       Если (OutInfo.NumChannels == 6)
685         Объявляет — static EAudioMixerChannel::Type DefaultChannelOrdering51[] = { EAudioMixerChannel::FrontLeft, EAudioMixerChannel::FrontRight, EAudioMixerChannel::FrontCenter, EAudioMixerChannel::LowFrequency, EAudioMixerChannel::BackLeft, EAudioMixerChannel::BackRight, };
694         Записывает в ChannelOrdering значение DefaultChannelOrdering51
697     Вызывает check(OutInfo.NumChannels <= 8)
698     Цикл — for (int32 Index = 0; Index < OutInfo.NumChannels; ++Index)
700       Вызывает OutInfo.OutputChannelArray.Add(ChannelOrdering[Index])
704 Иначе
707   Вызывает OutInfo.OutputChannelArray.Add(EAudioMixerChannel::FrontLeft)
708   Если (OutInfo.NumChannels == 2)
710     Вызывает OutInfo.OutputChannelArray.Add(EAudioMixerChannel::FrontRight)
714 Операция — Cleanup: PropVariantClear(&FriendlyName);
716 Вызывает PropVariantClear(&DeviceFormat)
717 Вызывает SAFE_RELEASE(PropertyStore)
719 Возвращает bSuccess
```

<a id="sym-1603570"></a>

## Audio::FMixerPlatformXAudio2::GetOutputDeviceInfo

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 722 · function

```
bool Audio::FMixerPlatformXAudio2::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

AST с фрагментами · строки 722–819

```
724 Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_GetOutputDeviceInfo, FColor::Blue)
727 Если (IAudioPlatformDeviceInfoCache* Cache = GetDeviceInfoCache())
729   Если (InDeviceIndex == AUDIO_MIXER_DEFAULT_DEVICE_INDEX)
731     Если (TOptional<FAudioPlatformDeviceInfo> Defaults = Cache->FindDefaultOutputDevice())
733       Записывает в OutInfo значение *Defaults
734       Возвращает true
737   Иначе
739     Объявляет — TArray<FAudioPlatformDeviceInfo> ActiveDevices = Cache->GetAllActiveOutputDevices();
740     Если (ActiveDevices.IsValidIndex(InDeviceIndex))
742       Записывает в OutInfo значение ActiveDevices[InDeviceIndex]
743       Возвращает true
746   Возвращает false
749 Если (!bIsInitialized)
751   Вызывает AUDIO_PLATFORM_LOG_ONCE(TEXT("XAudio2 was not initialized."), Error)
752   Возвращает false
755 Объявляет — IMMDeviceEnumerator* DeviceEnumerator = nullptr;
756 Объявляет — IMMDeviceCollection* DeviceCollection = nullptr;
757 Объявляет — IMMDevice* DefaultDevice = nullptr;
758 Объявляет — IMMDevice* Device = nullptr;
759 Объявляет — bool bIsDefault = false;
760 Объявляет — bool bSucceeded = false;
762 Фрагмент с неоднозначным синтаксисом — XAUDIO2_CALL_AND_HANDLE_ERROR(CoCreateInstance(__uuidof(MMDeviceEnumerator), NULL, CLSCTX_INPROC_SERVER, IID_PPV_ARGS(&DeviceEnumerator)), goto Cleanup)
762 Операция — ;
764 Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(DeviceEnumerator->EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE, &DeviceCollection), goto Cleanup)
766 Объявляет — uint32 DeviceCount;
767 Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(DeviceCollection->GetCount(&DeviceCount), goto Cleanup)
769 Если (DeviceCount == 0)
771   Вызывает UE_LOGF(LogAudioMixer, Warning, "No available audio device")
772   Переходит к метке — goto Cleanup;
776 Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(DeviceEnumerator->GetDefaultAudioEndpoint(eRender, eMultimedia, &DefaultDevice), goto Cleanup)
779 Если (InDeviceIndex == AUDIO_MIXER_DEFAULT_DEVICE_INDEX)
781   Записывает в Device значение DefaultDevice
782   Записывает в bIsDefault значение true
785 Иначе
785   Если (InDeviceIndex >= DeviceCount)
787     Вызывает UE_LOGF(LogAudioMixer, Error, "Requested device index (%d) is larger than the number of devices available (%d)", InDeviceIndex, DeviceCount)
788     Переходит к метке — goto Cleanup;
790   Иначе
792     Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(DeviceCollection->Item(InDeviceIndex, &Device), goto Cleanup)
795 Если (ensure(Device))
797   Записывает в bSucceeded значение GetMMDeviceInfo(Device, OutInfo)
800   Если (bIsDefault)
802     Записывает в OutInfo.bIsSystemDefault значение true
804   Иначе
804     Если (DefaultDevice)
806       Объявляет — FAudioPlatformDeviceInfo DefaultInfo;
807       Вызывает GetMMDeviceInfo(DefaultDevice, DefaultInfo)
808       Записывает в OutInfo.bIsSystemDefault значение OutInfo.DeviceId == DefaultInfo.DeviceId
812 Операция — Cleanup: SAFE_RELEASE(Device);
814 Вызывает SAFE_RELEASE(DeviceCollection)
815 Вызывает SAFE_RELEASE(DeviceEnumerator)
817 Возвращает bSucceeded
```

<a id="sym-1603571"></a>

## Audio::FMixerPlatformXAudio2::GetDefaultOutputDeviceIndex

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 821 · function

```
bool Audio::FMixerPlatformXAudio2::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

AST · строки 821–825

```
823 Записывает в OutDefaultDeviceIndex значение AUDIO_MIXER_DEFAULT_DEVICE_INDEX
824 Возвращает true
```

<a id="sym-1603572"></a>

## Audio::FMixerPlatformXAudio2::OpenAudioStream

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 827 · function

```
bool Audio::FMixerPlatformXAudio2::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

AST с фрагментами · строки 827–936

```
829 Если (!bIsInitialized)
831   Вызывает AUDIO_PLATFORM_LOG_ONCE(TEXT("XAudio2 was not initialized."), Error)
832   Возвращает false
835 Если (bIsDeviceOpen)
837   Вызывает AUDIO_PLATFORM_LOG_ONCE(TEXT("XAudio2 audio stream already opened."), Warning)
838   Возвращает false
841 Вызывает check(XAudio2System)
842 Вызывает check(OutputAudioStreamMasteringVoice == nullptr)
844 Объявляет — WAVEFORMATEX Format = { 0 };
846 Записывает в OpenStreamParams значение Params
848 Вызывает AudioStreamInfo.Reset()
850 Записывает в AudioStreamInfo.OutputDeviceIndex значение OpenStreamParams.OutputDeviceIndex
851 Записывает в AudioStreamInfo.NumOutputFrames значение OpenStreamParams.NumFrames
852 Записывает в AudioStreamInfo.NumBuffers значение OpenStreamParams.NumBuffers
853 Записывает в AudioStreamInfo.AudioMixer значение OpenStreamParams.AudioMixer
855 Объявляет — uint32 NumOutputDevices = 0;
857 Если (GetNumOutputDevices(NumOutputDevices) && NumOutputDevices > 0)
859   Если (!GetOutputDeviceInfo(AudioStreamInfo.OutputDeviceIndex, AudioStreamInfo.DeviceInfo))
861     Возвращает false
865   Если (Params.bRestoreIfRemoved)
867     Вызывает SetOriginalAudioDeviceId(AudioStreamInfo.DeviceInfo.DeviceId)
873   Записывает в OutputAudioStreamMasteringVoice значение CreateMasteringVoice(*XAudio2System, AudioStreamInfo.DeviceInfo, ShouldUseDefaultDevice())
874   Если (!OutputAudioStreamMasteringVoice)
876     Переходит к метке — goto Cleanup;
880   Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(XAudio2System->StartEngine(), goto Cleanup)
883   Записывает в Format.nChannels значение AudioStreamInfo.DeviceInfo.NumChannels
884   Записывает в Format.nSamplesPerSec значение Params.SampleRate
885   Записывает в Format.wFormatTag значение WAVE_FORMAT_IEEE_FLOAT
886   Записывает в Format.nAvgBytesPerSec значение Format.nSamplesPerSec * sizeof(float) * Format.nChannels
887   Записывает в Format.nBlockAlign значение sizeof(float) * Format.nChannels
888   Записывает в Format.wBitsPerSample значение sizeof(float) * 8
891   Вызывает XAUDIO2_CALL_AND_HANDLE_ERROR(XAudio2System->CreateSourceVoice(&OutputAudioStreamSourceVoice, &Format, XAUDIO2_VOICE_NOPITCH, 2.0f, &OutputVoiceCallback), goto Cleanup)
893 Операция — Cleanup: bool bXAudioOpenSuccessfully = OutputAudioStreamSourceVoice && OutputAudioStreamMasteringVoice;
896 Если (!bXAudioOpenSuccessfully)
899   Если (OutputAudioStreamSourceVoice)
901     Вызывает OutputAudioStreamSourceVoice->DestroyVoice()
902     Записывает в OutputAudioStreamSourceVoice значение nullptr
904   Если (OutputAudioStreamMasteringVoice)
906     Вызывает OutputAudioStreamMasteringVoice->DestroyVoice()
907     Записывает в OutputAudioStreamMasteringVoice значение nullptr
911   Записывает в AudioStreamInfo.NumOutputFrames значение OpenStreamParams.NumFrames
912   Записывает в AudioStreamInfo.DeviceInfo.OutputChannelArray значение { EAudioMixerChannel::FrontLeft, EAudioMixerChannel::FrontRight }
913   Записывает в AudioStreamInfo.DeviceInfo.NumChannels значение 2
914   Записывает в AudioStreamInfo.DeviceInfo.SampleRate значение OpenStreamParams.SampleRate
915   Записывает в AudioStreamInfo.DeviceInfo.Format значение EAudioMixerStreamDataFormat::Float
918 Ветка препроцессора — #if PLATFORM_WINDOWS || (1) // Currently all targets do this.
919   Если (!bXAudioOpenSuccessfully)
924     Записывает в bXAudioOpenSuccessfully значение true
929 Если (bXAudioOpenSuccessfully)
931   Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Open
932   Записывает в bIsDeviceOpen значение true
935 Возвращает bXAudioOpenSuccessfully
```

<a id="sym-1603573"></a>

## Audio::FMixerPlatformXAudio2::GetPlatformDeviceInfo

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 938 · function

```
FAudioPlatformDeviceInfo Audio::FMixerPlatformXAudio2::GetPlatformDeviceInfo() const
```

AST · строки 938–941

```
940 Возвращает AudioStreamInfo.DeviceInfo
```

<a id="sym-1603574"></a>

## Audio::FMixerPlatformXAudio2::GetCurrentDeviceName

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 943 · function

```
FString Audio::FMixerPlatformXAudio2::GetCurrentDeviceName() const
```

AST · строки 943–946

```
945 Возвращает AudioStreamInfo.DeviceInfo.Name
```

<a id="sym-1603575"></a>

## Audio::FMixerPlatformXAudio2::CloseAudioStream

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 948 · function

```
bool Audio::FMixerPlatformXAudio2::CloseAudioStream()
```

AST · строки 948–994

```
950 Если (!bIsInitialized || AudioStreamInfo.StreamState == EAudioOutputStreamState::Closed)
952   Возвращает false
956 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
960 Вызывает ResetActiveDeviceSwapFuture()
962 Если (bIsDeviceOpen && !StopAudioStream())
964   Возвращает false
967 Если (XAudio2System)
969   Вызывает XAudio2System->StopEngine()
972 Если (OutputAudioStreamSourceVoice)
974   Вызывает OutputAudioStreamSourceVoice->DestroyVoice()
975   Записывает в OutputAudioStreamSourceVoice значение nullptr
978 Если (OutputAudioStreamMasteringVoice)
980   Вызывает OutputAudioStreamMasteringVoice->DestroyVoice()
981   Записывает в OutputAudioStreamMasteringVoice значение nullptr
984 Если (bIsUsingNullDevice)
986   Вызывает StopRunningNullDevice()
989 Записывает в bIsDeviceOpen значение false
991 Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Closed
993 Возвращает true
```

<a id="sym-1603576"></a>

## Audio::FMixerPlatformXAudio2::StartAudioStream

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 996 · function

```
bool Audio::FMixerPlatformXAudio2::StartAudioStream()
```

AST · строки 996–1024

```
998 Вызывает UE_LOGF(LogAudioMixer, Log, "FMixerPlatformXAudio2::StartAudioStream() called. InstanceID=%d", InstanceID)
1001 Если (OutputAudioStreamSourceVoice)
1003   Вызывает OutputAudioStreamSourceVoice->Start()
1005 Иначе
1007   Вызывает check(!bIsUsingNullDevice)
1008   Вызывает StartRunningNullDevice()
1013 Если (nullptr == AudioRenderEvent)
1016   Вызывает BeginGeneratingAudio()
1018 Иначе
1020   Записывает в AudioStreamInfo.StreamState значение EAudioOutputStreamState::Running
1023 Возвращает true
```

<a id="sym-1603577"></a>

## Audio::FMixerPlatformXAudio2::StopAudioStream

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1026 · function

```
bool Audio::FMixerPlatformXAudio2::StopAudioStream()
```

AST · строки 1026–1059

```
1028 Если (!bIsInitialized)
1030   Вызывает AUDIO_PLATFORM_LOG_ONCE(TEXT("XAudio2 was not initialized."), Warning)
1031   Возвращает false
1035 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
1037 Вызывает UE_LOGF(LogAudioMixer, Display, "FMixerPlatformXAudio2::StopAudioStream() called. InstanceID=%d, StreamState=%d", InstanceID, static_cast<int32>(AudioStreamInfo.StreamState))
1040 Если (AudioStreamInfo.StreamState != EAudioOutputStreamState::Stopped && AudioStreamInfo.StreamState != EAudioOutputStreamState::Closed)
1043   Если (AudioStreamInfo.StreamState == EAudioOutputStreamState::Running || AudioStreamInfo.StreamState == EAudioOutputStreamState::SwappingDevice)
1046     Вызывает StopGeneratingAudio()
1050   Если (OutputAudioStreamSourceVoice)
1052     Вызывает OutputAudioStreamSourceVoice->Stop(0, 0)
1055   Вызывает check(AudioStreamInfo.StreamState == EAudioOutputStreamState::Stopped)
1058 Возвращает true
```

<a id="sym-1603578"></a>

## Audio::FMixerPlatformXAudio2::CheckAudioDeviceChange

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1061 · function

```
bool Audio::FMixerPlatformXAudio2::CheckAudioDeviceChange()
```

AST · строки 1061–1068

```
1063 Ветка препроцессора — #if XAUDIO_SUPPORTS_DEVICE_DETAILS
1064   Возвращает FAudioMixerPlatformSwappable::CheckAudioDeviceChange()
1065   Ветка препроцессора — #else
1066     Возвращает false
```

<a id="sym-1603579"></a>

## Audio::FMixerPlatformXAudio2::MoveAudioStreamToNewAudioDevice

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1070 · function

```
bool Audio::FMixerPlatformXAudio2::MoveAudioStreamToNewAudioDevice()
```

AST · строки 1070–1077

```
1072 Объявляет — bool bDidStopGeneratingAudio = false;
1073 Ветка препроцессора — #if XAUDIO_SUPPORTS_DEVICE_DETAILS
1074   Записывает в bDidStopGeneratingAudio значение FAudioMixerPlatformSwappable::MoveAudioStreamToNewAudioDevice()
1076 Возвращает bDidStopGeneratingAudio
```

<a id="sym-1603580"></a>

## Audio::FMixerPlatformXAudio2::SubmitBuffer

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1079 · function

```
void Audio::FMixerPlatformXAudio2::SubmitBuffer(const uint8 * Buffer)
```

AST · строки 1079–1100

```
1081 Вызывает SCOPED_NAMED_EVENT(FMixerPlatformXAudio2_SubmitBuffer, FColor::Blue)
1083 Если (OutputAudioStreamSourceVoice)
1086   Объявляет — XAUDIO2_BUFFER XAudio2Buffer = { 0 };
1087   Записывает в XAudio2Buffer.AudioBytes значение OpenStreamParams.NumFrames * AudioStreamInfo.DeviceInfo.NumChannels * sizeof(float)
1088   Записывает в XAudio2Buffer.pAudioData значение (const BYTE*)Buffer
1089   Записывает в XAudio2Buffer.pContext значение this
1092   Вызывает OutputAudioStreamSourceVoice->SubmitSourceBuffer(&XAudio2Buffer)
1094   Если (!FirstBufferSubmitted)
1096     Вызывает UE_LOGF(LogAudioMixer, Display, "FMixerPlatformXAudio2::SubmitBuffer() called for the first time. InstanceID=%d", InstanceID)
1097     Записывает в FirstBufferSubmitted значение true
```

<a id="sym-1603581"></a>

## Audio::FMixerPlatformXAudio2::InitializeDeviceSwapContext

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1102 · function

```
bool Audio::FMixerPlatformXAudio2::InitializeDeviceSwapContext(const FString & InRequestedDeviceID,const TCHAR * InReason)
```

AST · строки 1102–1128

```
1104 Вызывает check(GetDeviceInfoCache())
1107 Объявляет — const FName NewDeviceName = *InRequestedDeviceID;
1108 Объявляет — TOptional<FAudioPlatformDeviceInfo> DeviceInfo;
1110 Если (TOptional<FAudioPlatformDeviceInfo> TempDeviceInfo = GetDeviceInfoCache()->FindActiveOutputDevice(NewDeviceName))
1112   Если (TempDeviceInfo.IsSet())
1114     Если (IsDeviceInfoValid(*TempDeviceInfo))
1116       Записывает в DeviceInfo значение MoveTemp(TempDeviceInfo)
1118     Иначе
1120       Вызывает UE_LOGF(LogAudioMixer, Warning, "Ignoring attempt to switch to device with unsupported params: Channels=%u, SampleRate=%u, Id=%ls, Name=%ls", (uint32)TempDeviceInfo->NumChannels, (uint32)TempDeviceInfo->SampleRate, *TempDeviceInfo->DeviceId, *TempDeviceInfo->Name)
1122       Возвращает false
1127 Возвращает InitDeviceSwapContextInternal(InRequestedDeviceID, InReason, DeviceInfo)
```

<a id="sym-1603582"></a>

## Audio::FMixerPlatformXAudio2::InitDeviceSwapContextInternal

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1130 · function

```
bool Audio::FMixerPlatformXAudio2::InitDeviceSwapContextInternal(const FString & InRequestedDeviceID,const TCHAR * InReason,const TOptional<FAudioPlatformDeviceInfo> & InDeviceInfo)
```

AST · строки 1130–1153

```
1133 Объявляет — FScopeLock Lock(&DeviceSwapCriticalSection);
1135 Если (DeviceSwapContext.IsValid())
1137   Вызывает UE_LOGF(LogAudioMixer, Display, "FMixerPlatformXAudio2::InitDeviceSwapContextInternal DeviceSwapContext in-flight, ignoring")
1138   Возвращает false
1142 Записывает в DeviceSwapContext значение MakeUnique<FXAudio2DeviceSwapContext>(InRequestedDeviceID, InReason)
1143 Если (!DeviceSwapContext.IsValid())
1145   Вызывает UE_LOGF(LogAudioMixer, Warning, "FMixerPlatformXAudio2::InitDeviceSwapContextInternal failed to create DeviceSwapContext")
1146   Возвращает false
1149 Записывает в DeviceSwapContext->NewDevice значение InDeviceInfo
1150 Записывает в DeviceSwapContext->bUseDefaultDevice значение ShouldUseDefaultDevice()
1152 Возвращает true
```

<a id="sym-1603583"></a>

## Audio::FMixerPlatformXAudio2::GetDefaultDeviceName

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1155 · function

```
FString Audio::FMixerPlatformXAudio2::GetDefaultDeviceName()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1155–1158

```
1157 Возвращает FString()
```

<a id="sym-1603584"></a>

## Audio::FMixerPlatformXAudio2::GetPlatformSettings

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1160 · function

```
FAudioPlatformSettings Audio::FMixerPlatformXAudio2::GetPlatformSettings() const
```

AST · строки 1160–1167

```
1162 Ветка препроцессора — #if WITH_ENGINE
1163   Возвращает FAudioPlatformSettings::GetPlatformSettings(FPlatformProperties::GetRuntimeSettingsClassName())
1164   Ветка препроцессора — #else
1165     Возвращает FAudioPlatformSettings()
```

<a id="sym-1603585"></a>

## Audio::FMixerPlatformXAudio2::OnHardwareUpdate

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1169 · function

```
void Audio::FMixerPlatformXAudio2::OnHardwareUpdate()
```

AST · строки 1169–1171

```
1170 Пустое тело функции.
```

<a id="sym-1603586"></a>

## Audio::FMixerPlatformXAudio2::GetDeviceInfoCache

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1173 · function

```
Audio::IAudioPlatformDeviceInfoCache * Audio::FMixerPlatformXAudio2::GetDeviceInfoCache() const
```

AST · строки 1173–1181

```
1175 Если (ShouldUseDeviceInfoCache())
1177   Возвращает DeviceInfoCache.Get()
1180 Возвращает nullptr
```

<a id="sym-1603587"></a>

## Audio::FMixerPlatformXAudio2::IsDeviceInfoValid

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1183 · function

```
bool Audio::FMixerPlatformXAudio2::IsDeviceInfoValid(const FAudioPlatformDeviceInfo & InDeviceInfo) const
```

AST · строки 1183–1193

```
1185 Если (InDeviceInfo.NumChannels <= XAUDIO2_MAX_AUDIO_CHANNELS && InDeviceInfo.SampleRate >= XAUDIO2_MIN_SAMPLE_RATE && InDeviceInfo.SampleRate <= XAUDIO2_MAX_SAMPLE_RATE)
1189   Возвращает true
1192 Возвращает false
```

<a id="sym-1603588"></a>

## Audio::FMixerPlatformXAudio2::OnSessionDisconnect

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1195 · function

```
void Audio::FMixerPlatformXAudio2::OnSessionDisconnect(IAudioMixerDeviceChangedListener::EDisconnectReason InReason)
```

AST · строки 1195–1213

```
1198 Если (InReason == IAudioMixerDeviceChangedListener::EDisconnectReason::FormatChanged)
1201   Вызывает RequestDeviceSwap(GetDeviceId(), /*force*/ true, TEXT("FMixerPlatformXAudio2::OnSessionDisconnect() - FormatChanged"))
1203 Иначе
1203   Если (InReason == IAudioMixerDeviceChangedListener::EDisconnectReason::DeviceRemoval)
1207   Иначе
1211     Вызывает RequestDeviceSwap(TEXT(""), /*force*/ true, TEXT("FMixerPlatformXAudio2::OnSessionDisconnect() - Other"))
```

<a id="sym-1603589"></a>

## Audio::FMixerPlatformXAudio2::CreateMasteringVoice

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1215 · function

```
IXAudio2MasteringVoice * Audio::FMixerPlatformXAudio2::CreateMasteringVoice(IXAudio2 & InXAudio2System,const FAudioPlatformDeviceInfo & NewDevice,bool bUseDefaultDevice)
```

AST · строки 1215–1242

```
1217 Объявляет — IXAudio2MasteringVoice* MasteringVoice = nullptr;
1218 Объявляет — const TCHAR* DeviceId = bUseDefaultDevice ? nullptr : *NewDevice.DeviceId;
1219 Объявляет — const HRESULT Result = InXAudio2System.CreateMasteringVoice( &MasteringVoice, NewDevice.NumChannels, NewDevice.SampleRate, 0, DeviceId, nullptr, AudioCategory_GameEffects);
1227 Если (FAILED(Result))
1229   Если (MasteringVoice)
1232     Вызывает MasteringVoice->DestroyVoice()
1233     Записывает в MasteringVoice значение nullptr
1236   Объявляет — const TCHAR* DeviceIdDebug = DeviceId ? DeviceId : TEXT("(default)");
1237   Вызывает UE_LOGF(LogAudioMixer, Error, "CreateMasteringVoice failed with result 0x%X: %ls (line: %d) with Args (NumChannels=%u, SampleRate=%u, DeviceID=%ls, Name=%ls)", Result, *Audio::ToErrorFString(Result), __LINE__, NewDevice.NumChannels, NewDevice.SampleRate, DeviceIdDebug, *NewDevice.Name)
1241 Возвращает MasteringVoice
```

<a id="sym-1603590"></a>

## Audio::FMixerPlatformXAudio2::OnProcessingPassStart

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1244 · function

```
void Audio::FMixerPlatformXAudio2::OnProcessingPassStart()
```

AST · строки 1244–1246

```
1245 Пустое тело функции.
```

<a id="sym-1603591"></a>

## Audio::FMixerPlatformXAudio2::OnProcessingPassEnd

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1248 · function

```
void Audio::FMixerPlatformXAudio2::OnProcessingPassEnd()
```

AST · строки 1248–1250

```
1249 Пустое тело функции.
```

<a id="sym-1603592"></a>

## Audio::FMixerPlatformXAudio2::OnCriticalError

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.cpp, строка 1252 · function

```
void Audio::FMixerPlatformXAudio2::OnCriticalError(HRESULT Error)
```

AST · строки 1252–1256

```
1255 Вызывает UE_LOGF(LogAudioMixer, Warning, "FMixerPlatformXAudio2::OnCriticalError: 0x%X: %ls", Error, *Audio::ToErrorFString(Error))
```

<a id="sym-1603593"></a>

## Audio::FXAudio2VoiceCallback::FXAudio2VoiceCallback

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 30 · function

```
Audio::FXAudio2VoiceCallback::FXAudio2VoiceCallback()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1603594"></a>

## Audio::FXAudio2VoiceCallback::~FXAudio2VoiceCallback

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 31 · prototype

```
Audio::FXAudio2VoiceCallback::~FXAudio2VoiceCallback()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603595"></a>

## Audio::FXAudio2VoiceCallback::OnVoiceProcessingPassStart

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 34 · function

```
void STDCALL Audio::FXAudio2VoiceCallback::OnVoiceProcessingPassStart(UINT32 BytesRequired)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1603596"></a>

## Audio::FXAudio2VoiceCallback::OnVoiceProcessingPassEnd

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 35 · function

```
void STDCALL Audio::FXAudio2VoiceCallback::OnVoiceProcessingPassEnd()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1603597"></a>

## Audio::FXAudio2VoiceCallback::OnStreamEnd

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 36 · function

```
void STDCALL Audio::FXAudio2VoiceCallback::OnStreamEnd()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1603598"></a>

## Audio::FXAudio2VoiceCallback::OnBufferStart

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 37 · function

```
void STDCALL Audio::FXAudio2VoiceCallback::OnBufferStart(void * BufferContext)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1603599"></a>

## Audio::FXAudio2VoiceCallback::OnLoopEnd

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 38 · function

```
void STDCALL Audio::FXAudio2VoiceCallback::OnLoopEnd(void * BufferContext)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1603600"></a>

## Audio::FXAudio2VoiceCallback::OnVoiceError

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 39 · function

```
void STDCALL Audio::FXAudio2VoiceCallback::OnVoiceError(void * BufferContext,HRESULT Error)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1603601"></a>

## Audio::FXAudio2VoiceCallback::OnBufferEnd

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 41 · prototype

```
void STDCALL Audio::FXAudio2VoiceCallback::OnBufferEnd(void * BufferContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1603602"></a>

## Audio::FXAudio2DeviceSwapContext::FXAudio2DeviceSwapContext

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 47 · prototype

```
Audio::FXAudio2DeviceSwapContext::FXAudio2DeviceSwapContext()
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1603603"></a>

## Audio::FXAudio2DeviceSwapContext::FXAudio2DeviceSwapContext

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 48 · function

```
Audio::FXAudio2DeviceSwapContext::FXAudio2DeviceSwapContext(const FString & InRequestedDeviceID,const FString & InReason)
```

AST · строки 48–50

```
48 Инициализирует — : FDeviceSwapContext(InRequestedDeviceID, InReason)
50 Пустое тело функции.
```

<a id="sym-1603604"></a>

## Audio::FXAudio2DeviceSwapResult::IsNewDeviceReady

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 62 · function

```
bool Audio::FXAudio2DeviceSwapResult::IsNewDeviceReady() const
```

AST · строки 62–65

```
64 Возвращает NewSystem && NewMasteringVoice && NewSourceVoice
```

<a id="sym-1603605"></a>

## Audio::FMixerPlatformXAudio2::FMixerPlatformXAudio2

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 78 · prototype

```
Audio::FMixerPlatformXAudio2::FMixerPlatformXAudio2()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603552)

<a id="sym-1603606"></a>

## Audio::FMixerPlatformXAudio2::GetPlatformApi

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 82 · function

```
FString Audio::FMixerPlatformXAudio2::GetPlatformApi() const
```

Возвращает результат TEXT с аргументами "XAudio2". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает TEXT("XAudio2")
```

<a id="sym-1603607"></a>

## Audio::FMixerPlatformXAudio2::InitializeHardware

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 83 · prototype

```
bool Audio::FMixerPlatformXAudio2::InitializeHardware()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603564)

<a id="sym-1603608"></a>

## Audio::FMixerPlatformXAudio2::CheckAudioDeviceChange

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 84 · prototype

```
bool Audio::FMixerPlatformXAudio2::CheckAudioDeviceChange()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603578)

<a id="sym-1603609"></a>

## Audio::FMixerPlatformXAudio2::TeardownHardware

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 85 · prototype

```
bool Audio::FMixerPlatformXAudio2::TeardownHardware()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603566)

<a id="sym-1603610"></a>

## Audio::FMixerPlatformXAudio2::IsInitialized

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 86 · prototype

```
bool Audio::FMixerPlatformXAudio2::IsInitialized() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603567)

<a id="sym-1603611"></a>

## Audio::FMixerPlatformXAudio2::GetNumOutputDevices

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 87 · prototype

```
bool Audio::FMixerPlatformXAudio2::GetNumOutputDevices(uint32 & OutNumOutputDevices)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603568)

<a id="sym-1603612"></a>

## Audio::FMixerPlatformXAudio2::GetOutputDeviceInfo

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 88 · prototype

```
bool Audio::FMixerPlatformXAudio2::GetOutputDeviceInfo(const uint32 InDeviceIndex,FAudioPlatformDeviceInfo & OutInfo)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603570)

<a id="sym-1603613"></a>

## Audio::FMixerPlatformXAudio2::GetCurrentDeviceName

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 89 · prototype

```
FString Audio::FMixerPlatformXAudio2::GetCurrentDeviceName() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603574)

<a id="sym-1603614"></a>

## Audio::FMixerPlatformXAudio2::GetDefaultOutputDeviceIndex

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 90 · prototype

```
bool Audio::FMixerPlatformXAudio2::GetDefaultOutputDeviceIndex(uint32 & OutDefaultDeviceIndex) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603571)

<a id="sym-1603615"></a>

## Audio::FMixerPlatformXAudio2::OpenAudioStream

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 91 · prototype

```
bool Audio::FMixerPlatformXAudio2::OpenAudioStream(const FAudioMixerOpenStreamParams & Params)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603572)

<a id="sym-1603616"></a>

## Audio::FMixerPlatformXAudio2::CloseAudioStream

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 92 · prototype

```
bool Audio::FMixerPlatformXAudio2::CloseAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603575)

<a id="sym-1603617"></a>

## Audio::FMixerPlatformXAudio2::StartAudioStream

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 93 · prototype

```
bool Audio::FMixerPlatformXAudio2::StartAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603576)

<a id="sym-1603618"></a>

## Audio::FMixerPlatformXAudio2::StopAudioStream

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 94 · prototype

```
bool Audio::FMixerPlatformXAudio2::StopAudioStream()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603577)

<a id="sym-1603619"></a>

## Audio::FMixerPlatformXAudio2::MoveAudioStreamToNewAudioDevice

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 95 · prototype

```
bool Audio::FMixerPlatformXAudio2::MoveAudioStreamToNewAudioDevice()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603579)

<a id="sym-1603620"></a>

## Audio::FMixerPlatformXAudio2::GetPlatformDeviceInfo

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 97 · prototype

```
FAudioPlatformDeviceInfo Audio::FMixerPlatformXAudio2::GetPlatformDeviceInfo() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603573)

<a id="sym-1603621"></a>

## Audio::FMixerPlatformXAudio2::SubmitBuffer

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 98 · prototype

```
void Audio::FMixerPlatformXAudio2::SubmitBuffer(const uint8 * Buffer)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603580)

<a id="sym-1603622"></a>

## Audio::FMixerPlatformXAudio2::GetDefaultDeviceName

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 99 · prototype

```
FString Audio::FMixerPlatformXAudio2::GetDefaultDeviceName()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603583)

<a id="sym-1603623"></a>

## Audio::FMixerPlatformXAudio2::GetPlatformSettings

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 100 · prototype

```
FAudioPlatformSettings Audio::FMixerPlatformXAudio2::GetPlatformSettings() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603584)

<a id="sym-1603624"></a>

## Audio::FMixerPlatformXAudio2::OnHardwareUpdate

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 101 · prototype

```
void Audio::FMixerPlatformXAudio2::OnHardwareUpdate()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603585)

<a id="sym-1603625"></a>

## Audio::FMixerPlatformXAudio2::GetDeviceInfoCache

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 102 · prototype

```
IAudioPlatformDeviceInfoCache * Audio::FMixerPlatformXAudio2::GetDeviceInfoCache() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603586)

<a id="sym-1603626"></a>

## Audio::FMixerPlatformXAudio2::IsDeviceInfoValid

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 103 · prototype

```
bool Audio::FMixerPlatformXAudio2::IsDeviceInfoValid(const FAudioPlatformDeviceInfo & InDeviceInfo) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603587)

<a id="sym-1603627"></a>

## Audio::FMixerPlatformXAudio2::ShouldUseDeviceInfoCache

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 104 · function

```
bool Audio::FMixerPlatformXAudio2::ShouldUseDeviceInfoCache() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 104–104

```
104 Возвращает true
```

<a id="sym-1603628"></a>

## Audio::FMixerPlatformXAudio2::ResumePlaybackOnNewDevice

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 105 · prototype

```
void Audio::FMixerPlatformXAudio2::ResumePlaybackOnNewDevice()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603560)

<a id="sym-1603629"></a>

## Audio::FMixerPlatformXAudio2::RegisterDeviceChangedListener

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 109 · prototype

```
void Audio::FMixerPlatformXAudio2::RegisterDeviceChangedListener()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1604.md#sym-1603533) · [вариант 2](symbols-1604.md#sym-1603542)

Комментарий исходника

```
~ Begin IAudioMixerDeviceChangedListener
```

<a id="sym-1603630"></a>

## Audio::FMixerPlatformXAudio2::UnregisterDeviceChangedListener

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 110 · prototype

```
void Audio::FMixerPlatformXAudio2::UnregisterDeviceChangedListener()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1604.md#sym-1603535) · [вариант 2](symbols-1604.md#sym-1603543)

<a id="sym-1603631"></a>

## Audio::FMixerPlatformXAudio2::OnDefaultCaptureDeviceChanged

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 111 · prototype

```
void Audio::FMixerPlatformXAudio2::OnDefaultCaptureDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1604.md#sym-1603536) · [вариант 2](symbols-1604.md#sym-1603544)

<a id="sym-1603632"></a>

## Audio::FMixerPlatformXAudio2::OnDefaultRenderDeviceChanged

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 112 · prototype

```
void Audio::FMixerPlatformXAudio2::OnDefaultRenderDeviceChanged(const EAudioDeviceRole InAudioDeviceRole,const FString & DeviceId)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1604.md#sym-1603537) · [вариант 2](symbols-1604.md#sym-1603545)

<a id="sym-1603633"></a>

## Audio::FMixerPlatformXAudio2::OnDeviceAdded

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 113 · prototype

```
void Audio::FMixerPlatformXAudio2::OnDeviceAdded(const FString & DeviceId,bool bIsRenderDevice)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603538)

<a id="sym-1603634"></a>

## Audio::FMixerPlatformXAudio2::OnDeviceRemoved

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 114 · prototype

```
void Audio::FMixerPlatformXAudio2::OnDeviceRemoved(const FString & DeviceId,bool bIsRenderDevice)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603539)

<a id="sym-1603635"></a>

## Audio::FMixerPlatformXAudio2::OnDeviceStateChanged

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 115 · prototype

```
void Audio::FMixerPlatformXAudio2::OnDeviceStateChanged(const FString & DeviceId,const EAudioDeviceState InState,bool bIsRenderDevice)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603540)

<a id="sym-1603636"></a>

## Audio::FMixerPlatformXAudio2::OnSessionDisconnect

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 116 · prototype

```
void Audio::FMixerPlatformXAudio2::OnSessionDisconnect(Audio::IAudioMixerDeviceChangedListener::EDisconnectReason InReason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1603637"></a>

## Audio::FMixerPlatformXAudio2::GetDeviceId

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 117 · prototype

```
FString Audio::FMixerPlatformXAudio2::GetDeviceId() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1604.md#sym-1603541) · [вариант 2](symbols-1604.md#sym-1603549)

<a id="sym-1603638"></a>

## Audio::FMixerPlatformXAudio2::InitializeDeviceSwapContext

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 121 · prototype

```
bool Audio::FMixerPlatformXAudio2::InitializeDeviceSwapContext(const FString & InRequestedDeviceID,const TCHAR * InReason)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603581)

Комментарий исходника

```
~ Begin FAudioMixerPlatformSwappable
```

<a id="sym-1603639"></a>

## Audio::FMixerPlatformXAudio2::CheckThreadedDeviceSwap

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 122 · prototype

```
bool Audio::FMixerPlatformXAudio2::CheckThreadedDeviceSwap()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603555)

<a id="sym-1603640"></a>

## Audio::FMixerPlatformXAudio2::PreDeviceSwap

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 123 · prototype

```
bool Audio::FMixerPlatformXAudio2::PreDeviceSwap()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603556)

<a id="sym-1603641"></a>

## Audio::FMixerPlatformXAudio2::EnqueueAsyncDeviceSwap

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 124 · prototype

```
void Audio::FMixerPlatformXAudio2::EnqueueAsyncDeviceSwap()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603557)

<a id="sym-1603642"></a>

## Audio::FMixerPlatformXAudio2::SynchronousDeviceSwap

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 125 · prototype

```
void Audio::FMixerPlatformXAudio2::SynchronousDeviceSwap()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603561)

<a id="sym-1603643"></a>

## Audio::FMixerPlatformXAudio2::PostDeviceSwap

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 126 · prototype

```
bool Audio::FMixerPlatformXAudio2::PostDeviceSwap()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603559)

<a id="sym-1603644"></a>

## Audio::FMixerPlatformXAudio2::GetCreateFlags

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 130 · function

```
uint32 Audio::FMixerPlatformXAudio2::GetCreateFlags() const
```

AST · строки 130–130

```
130 Возвращает 0
```

<a id="sym-1603645"></a>

## Audio::FMixerPlatformXAudio2::ShouldUseDefaultDevice

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 131 · function

```
bool Audio::FMixerPlatformXAudio2::ShouldUseDefaultDevice() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–131

```
131 Возвращает false
```

<a id="sym-1603646"></a>

## Audio::FMixerPlatformXAudio2::CreateMasteringVoice

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 133 · prototype

```
IXAudio2MasteringVoice * Audio::FMixerPlatformXAudio2::CreateMasteringVoice(IXAudio2 & InXAudio2System,const FAudioPlatformDeviceInfo & NewDevice,bool bUseDefaultDevice)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603589)

<a id="sym-1603647"></a>

## Audio::FMixerPlatformXAudio2::OnCriticalError

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 136 · prototype

```
void Audio::FMixerPlatformXAudio2::OnCriticalError(HRESULT Error)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603592)

Комментарий исходника

```
~ Begin IXAudio2EngineCallback
```

<a id="sym-1603648"></a>

## Audio::FMixerPlatformXAudio2::OnProcessingPassStart

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 137 · prototype

```
void Audio::FMixerPlatformXAudio2::OnProcessingPassStart()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603590)

<a id="sym-1603649"></a>

## Audio::FMixerPlatformXAudio2::OnProcessingPassEnd

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 138 · prototype

```
void Audio::FMixerPlatformXAudio2::OnProcessingPassEnd()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603591)

<a id="sym-1603650"></a>

## Audio::FMixerPlatformXAudio2::ResetXAudio2System

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 143 · prototype

```
bool Audio::FMixerPlatformXAudio2::ResetXAudio2System()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603563)

Комментарий исходника

```
Used to teardown and reinitialize XAudio2.
This must be done to repopulate the playback device list in XAudio 2.7.
```

<a id="sym-1603651"></a>

## Audio::FMixerPlatformXAudio2::InitDeviceSwapContextInternal

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 148 · prototype

```
bool Audio::FMixerPlatformXAudio2::InitDeviceSwapContextInternal(const FString & InRequestedDeviceID,const TCHAR * InReason,const TOptional<FAudioPlatformDeviceInfo> & InDeviceInfo)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603582)

Комментарий исходника

```
Can be used by subclasses to initialize a device swap context by supplying a specific 
 FAudioPlatformDeviceInfo rather than looking it up via the requested device Id.
```

<a id="sym-1603652"></a>

## Audio::FMixerPlatformXAudio2::PerformDeviceSwap

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerPlatformXAudio2.h, строка 176 · prototype

```
TUniquePtr<FDeviceSwapResult> Audio::FMixerPlatformXAudio2::PerformDeviceSwap(TUniquePtr<FXAudio2DeviceSwapContext> && InDeviceContext)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603562)

Комментарий исходника

```
Performs a device swap with the given context. Static method enforces no other state sharing occurs.
```

<a id="sym-1603653"></a>

## FAudioMixerModuleXAudio2::StartupModule

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerXAudio2.cpp, строка 8 · function

```
void FAudioMixerModuleXAudio2::StartupModule()
```

AST · строки 8–14

```
10 Вызывает IAudioDeviceModule::StartupModule()
12 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("AudioMixer"))
13 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("AudioMixerCore"))
```

<a id="sym-1603654"></a>

## FAudioMixerModuleXAudio2::IsAudioMixerModule

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerXAudio2.cpp, строка 16 · function

```
bool FAudioMixerModuleXAudio2::IsAudioMixerModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-1603655"></a>

## FAudioMixerModuleXAudio2::CreateAudioMixerPlatformInterface

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerXAudio2.cpp, строка 21 · function

```
Audio::IAudioMixerPlatformInterface * FAudioMixerModuleXAudio2::CreateAudioMixerPlatformInterface()
```

AST · строки 21–24

```
23 Возвращает new Audio::FMixerPlatformXAudio2()
```

<a id="sym-1603656"></a>

## IMPLEMENT_MODULE

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerXAudio2.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(FAudioMixerModuleXAudio2,AudioMixerXAudio2)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1603657"></a>

## FAudioMixerModuleXAudio2::StartupModule

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerXAudio2.h, строка 11 · prototype

```
void FAudioMixerModuleXAudio2::StartupModule()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603653)

<a id="sym-1603658"></a>

## FAudioMixerModuleXAudio2::IsAudioMixerModule

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerXAudio2.h, строка 12 · prototype

```
bool FAudioMixerModuleXAudio2::IsAudioMixerModule() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603654)

<a id="sym-1603659"></a>

## FAudioMixerModuleXAudio2::CreateAudioMixerPlatformInterface

Source/Runtime/Windows/AudioMixerXAudio2/Private/AudioMixerXAudio2.h, строка 13 · prototype

```
Audio::IAudioMixerPlatformInterface * FAudioMixerModuleXAudio2::CreateAudioMixerPlatformInterface()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603655)

<a id="sym-1603660"></a>

## Audio::ToErrorFString

Source/Runtime/Windows/AudioMixerXAudio2/Private/ToStringHelpers.cpp, строка 8 · function

```
FString Audio::ToErrorFString(HRESULT InResult)
```

AST · строки 8–25

```
10 Операция — #define CASE_AND_STRING(RESULT) case HRESULT(RESULT): return TEXT(#RESULT)
12 Выбор ветви — switch (InResult)
14   Ветка HRESULT(XAUDIO2_E_INVALID_CALL)
14     Возвращает TEXT("XAUDIO2_E_INVALID_CALL")
15   Ветка HRESULT(XAUDIO2_E_XMA_DECODER_ERROR)
15     Возвращает TEXT("XAUDIO2_E_XMA_DECODER_ERROR")
16   Ветка HRESULT(XAUDIO2_E_XAPO_CREATION_FAILED)
16     Возвращает TEXT("XAUDIO2_E_XAPO_CREATION_FAILED")
17   Ветка HRESULT(XAUDIO2_E_DEVICE_INVALIDATED)
17     Возвращает TEXT("XAUDIO2_E_DEVICE_INVALIDATED")
19   Ветка default
22     Возвращает AudioClientErrorToFString(InResult)
```

<a id="sym-1603661"></a>

## Audio::ToErrorFString

Source/Runtime/Windows/AudioMixerXAudio2/Private/ToStringHelpers.h, строка 10 · prototype

```
FString Audio::ToErrorFString(HRESULT InResult)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603660)

<a id="sym-1603662"></a>

## FD3D11Buffer::~FD3D11Buffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 19 · function

```
FD3D11Buffer::~FD3D11Buffer()
```

Передаёт управление D3D11BufferStats::UpdateBufferStats с аргументами *this, false. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает D3D11BufferStats::UpdateBufferStats(*this, false)
```

<a id="sym-1603663"></a>

## FD3D11Buffer::TakeOwnership

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 24 · function

```
void FD3D11Buffer::TakeOwnership(FD3D11Buffer & Other)
```

AST · строки 24–28

```
26 Вызывает FRHIBuffer::TakeOwnership(Other)
27 Записывает в Resource значение MoveTemp(Other.Resource)
```

<a id="sym-1603664"></a>

## FD3D11Buffer::ReleaseOwnership

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 30 · function

```
void FD3D11Buffer::ReleaseOwnership()
```

AST · строки 30–36

```
32 Вызывает FRHIBuffer::ReleaseOwnership()
34 Вызывает D3D11BufferStats::UpdateBufferStats(*this, false)
35 Записывает в Resource значение nullptr
```

<a id="sym-1603665"></a>

## D3D11DescFromBufferDesc

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 38 · function

```
D3D11_BUFFER_DESC D3D11DescFromBufferDesc(const FRHIBufferDesc & BufferDesc)
```

AST · строки 38–97

```
40 Объявляет — D3D11_BUFFER_DESC Desc{};
41 Записывает в Desc.ByteWidth значение BufferDesc.Size
43 Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::AnyDynamic))
45   Записывает в Desc.Usage значение D3D11_USAGE_DYNAMIC
46   Записывает в Desc.CPUAccessFlags значение D3D11_CPU_ACCESS_WRITE
49 Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::VertexBuffer))
51   Обновляет Desc.BindFlags операцией |= с D3D11_BIND_VERTEX_BUFFER
54 Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::IndexBuffer))
56   Обновляет Desc.BindFlags операцией |= с D3D11_BIND_INDEX_BUFFER
59 Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::ByteAddressBuffer))
61   Обновляет Desc.MiscFlags операцией |= с D3D11_RESOURCE_MISC_BUFFER_ALLOW_RAW_VIEWS
63 Иначе
63   Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::StructuredBuffer))
65     Записывает в Desc.StructureByteStride значение BufferDesc.Stride
66     Обновляет Desc.MiscFlags операцией |= с D3D11_RESOURCE_MISC_BUFFER_STRUCTURED
69 Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::ShaderResource))
71   Обновляет Desc.BindFlags операцией |= с D3D11_BIND_SHADER_RESOURCE
74 Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::UnorderedAccess))
76   Обновляет Desc.BindFlags операцией |= с D3D11_BIND_UNORDERED_ACCESS
79 Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::DrawIndirect))
81   Обновляет Desc.MiscFlags операцией |= с D3D11_RESOURCE_MISC_DRAWINDIRECT_ARGS
84 Если (EnumHasAnyFlags(BufferDesc.Usage, EBufferUsageFlags::Shared))
86   Если (GCVarUseSharedKeyedMutex->GetInt() != 0)
88     Обновляет Desc.MiscFlags операцией |= с D3D11_RESOURCE_MISC_SHARED_KEYEDMUTEX
90   Иначе
92     Обновляет Desc.MiscFlags операцией |= с D3D11_RESOURCE_MISC_SHARED
96 Возвращает Desc
```

<a id="sym-1603666"></a>

## FD3D11DynamicRHI::BeginCreateBufferInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 99 · function

```
FD3D11Buffer * FD3D11DynamicRHI::BeginCreateBufferInternal(const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 99–105

```
102 Вызывает checkf(CreateDesc.Size > 0 || CreateDesc.IsNull(), TEXT("Attempt to create buffer '%s' with size 0."), CreateDesc.DebugName ? CreateDesc.DebugName : TEXT("(null)"))
104 Возвращает new FD3D11Buffer(nullptr, CreateDesc)
```

<a id="sym-1603667"></a>

## FD3D11DynamicRHI::FinalizeCreateBufferInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 107 · function

```
void FD3D11DynamicRHI::FinalizeCreateBufferInternal(FD3D11Buffer * Buffer,TConstArrayView<uint8> InitialData)
```

AST · строки 107–150

```
109 Объявляет — const FRHIBufferDesc& BufferDesc = Buffer->GetDesc();
110 Объявляет — const D3D11_BUFFER_DESC Desc = D3D11DescFromBufferDesc(BufferDesc);
112 Вызывает check(!BufferDesc.IsNull())
115 Объявляет — D3D11_SUBRESOURCE_DATA InitData{};
116 Объявляет — D3D11_SUBRESOURCE_DATA* pInitData = nullptr;
117 Если (InitialData.Num())
119   Вызывает check(BufferDesc.Size == InitialData.Num())
120   Записывает в InitData.pSysMem значение InitialData.GetData()
121   Записывает в InitData.SysMemPitch значение InitialData.Num()
123   Записывает в pInitData значение &InitData
126 Объявляет — TRefCountPtr<ID3D11Buffer> BufferResource;
128 Объявляет — HRESULT hr = Direct3DDevice->CreateBuffer(&Desc, pInitData, BufferResource.GetInitReference());
129 Если (FAILED(hr))
131   Объявляет — const FName BufferName = Buffer->GetName();
133   Вызывает UE_LOGF(LogD3D11RHI, Error, "Failed to create buffer '%ls' with ByteWidth=%u, Usage=%d, BindFlags=0x%x, CPUAccessFlags=0x%x, MiscFlags=0x%x, StructureByteStride=%u, InitData=0x%p", *BufferName.ToString(), Desc.ByteWidth, Desc.Usage, Desc.BindFlags, Desc.CPUAccessFlags, Desc.MiscFlags, Desc.StructureByteStride, pInitData)
135   Вызывает VerifyD3D11Result(hr, "CreateBuffer", __FILE__, __LINE__, Direct3DDevice)
139 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
140   Если (const FName BufferName = Buffer->GetName(); BufferName != NAME_None)
142     Объявляет — const FAnsiString BufferNameString(BufferName.ToString());
143     Вызывает SetD3D11ObjectName(BufferResource, BufferNameString)
147 Записывает в Buffer->Resource значение BufferResource
149 Вызывает D3D11BufferStats::UpdateBufferStats(*Buffer, true)
```

<a id="sym-1603668"></a>

## FD3D11DynamicRHI::CreateBufferInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 152 · function

```
FD3D11Buffer * FD3D11DynamicRHI::CreateBufferInternal(const FRHIBufferCreateDesc & CreateDesc,TConstArrayView<uint8> InitialData)
```

AST · строки 152–157

```
154 Объявляет — FD3D11Buffer* Buffer = BeginCreateBufferInternal(CreateDesc);
155 Вызывает FinalizeCreateBufferInternal(Buffer, InitialData)
156 Возвращает Buffer
```

<a id="sym-1603669"></a>

## FD3D11DynamicRHI::RHICreateBufferInitializer

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 159 · function

```
FRHIBufferInitializer FD3D11DynamicRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 159–215

```
161 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
162 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
163 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
165 Если (CreateDesc.IsNull())
167   Объявляет — FD3D11Buffer* Buffer = BeginCreateBufferInternal(CreateDesc);
168   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
171 Если (CreateDesc.InitAction == ERHIBufferInitAction::Default)
173   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, CreateBufferInternal(CreateDesc, {}))
176 Если (CreateDesc.InitAction == ERHIBufferInitAction::ResourceArray)
178   Вызывает check(CreateDesc.InitialData)
180   Объявляет — FD3D11Buffer* Buffer = CreateBufferInternal(CreateDesc, CreateDesc.InitialData->GetResourceDataView<uint8>());
183   Вызывает CreateDesc.InitialData->Discard()
185   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
188 Если (CreateDesc.InitAction == ERHIBufferInitAction::Zeroed)
191   Объявляет — void* UploadMemory = FMemory::MallocZeroed(CreateDesc.Size, 16);
192   Объявляет — FD3D11Buffer* Buffer = CreateBufferInternal(CreateDesc, TConstArrayView<uint8>(reinterpret_cast<uint8*>(UploadMemory), CreateDesc.Size));
193   Вызывает FMemory::Free(UploadMemory)
195   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
198 Если (CreateDesc.InitAction == ERHIBufferInitAction::Initializer)
200   Объявляет — FD3D11Buffer* Buffer = BeginCreateBufferInternal(CreateDesc);
203   Объявляет — void* UploadMemory = FMemory::Malloc(CreateDesc.Size, 16);
205   Возвращает UE::RHICore::FCustomBufferInitializer(RHICmdList, Buffer, UploadMemory, CreateDesc.Size, [this, Buffer = TRefCountPtr<FD3D11Buffer>(Buffer), UploadMemory = UE::RHICore::FInitializerScopedMemory(UploadMemory)](FRHICommandListBase& RHICmdList) mutable { FinalizeCreateBufferInternal(Buffer, TConstArrayView<uint8>(reinterpret_cast<const uint8*>(UploadMemory.Pointer), Buffer->GetDesc().Size)); return TRefCountPtr<FRHIBuffer>(MoveTemp(Buffer)); } )
214 Возвращает UE::RHICore::HandleUnknownBufferInitializerInitAction(RHICmdList, CreateDesc)
```

<a id="sym-1603670"></a>

## FD3D11DynamicRHI::RHICreateBufferInitializer::__anon48b526b30102

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 207 · function

```
FD3D11DynamicRHI::RHICreateBufferInitializer::__anon48b526b30102(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 207–210

```
206 Захват лямбды — [this, Buffer = TRefCountPtr<FD3D11Buffer>(Buffer), UploadMemory = UE::RHICore::FInitializerScopedMemory(UploadMemory)]
208 Вызывает FinalizeCreateBufferInternal(Buffer, TConstArrayView<uint8>(reinterpret_cast<const uint8*>(UploadMemory.Pointer), Buffer->GetDesc().Size))
209 Возвращает TRefCountPtr<FRHIBuffer>(MoveTemp(Buffer))
```

<a id="sym-1603671"></a>

## FD3D11DynamicRHI::LockBuffer_BottomOfPipe

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 217 · function

```
void * FD3D11DynamicRHI::LockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

AST · строки 217–288

```
219 Объявляет — FD3D11Buffer* Buffer = ResourceCast(BufferRHI);
221 Вызывает ConditionalClearShaderResource(Buffer, true)
224 Объявляет — D3D11_BUFFER_DESC Desc;
225 Вызывает Buffer->Resource->GetDesc(&Desc)
226 Объявляет — const bool bIsDynamic = (Desc.Usage == D3D11_USAGE_DYNAMIC);
228 Объявляет — FD3D11LockedKey LockedKey(Buffer->Resource);
229 Объявляет — FD3D11LockedData LockedData;
231 Если (bIsDynamic)
233   Вызывает check(LockMode == RLM_WriteOnly || LockMode == RLM_WriteOnly_NoOverwrite)
236   Объявляет — D3D11_MAPPED_SUBRESOURCE MappedSubresource;
238   Объявляет — D3D11_MAP MapType = (LockMode == RLM_WriteOnly || !GRHISupportsMapWriteNoOverwrite) ? D3D11_MAP_WRITE_DISCARD : D3D11_MAP_WRITE_NO_OVERWRITE;
239   Вызывает VERIFYD3D11RESULT_EX(Direct3DDeviceIMContext->Map(Buffer->Resource, 0, MapType, 0, &MappedSubresource), Direct3DDevice)
241   Вызывает LockedData.SetData(MappedSubresource.pData)
242   Записывает в LockedData.Pitch значение MappedSubresource.RowPitch
244 Иначе
246   Если (LockMode == RLM_ReadOnly)
249     Объявляет — D3D11_BUFFER_DESC StagingBufferDesc;
250     Вызывает ZeroMemory( &StagingBufferDesc, sizeof( D3D11_BUFFER_DESC ) )
251     Записывает в StagingBufferDesc.ByteWidth значение Size
252     Записывает в StagingBufferDesc.Usage значение D3D11_USAGE_STAGING
253     Записывает в StagingBufferDesc.BindFlags значение 0
254     Записывает в StagingBufferDesc.CPUAccessFlags значение D3D11_CPU_ACCESS_READ
255     Записывает в StagingBufferDesc.MiscFlags значение 0
256     Объявляет — TRefCountPtr<ID3D11Buffer> StagingBuffer;
257     Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateBuffer(&StagingBufferDesc, NULL, StagingBuffer.GetInitReference()), Direct3DDevice)
258     Записывает в LockedData.StagingResource значение StagingBuffer
261     Объявляет — D3D11_BOX SourceBox;
262     Записывает в SourceBox.left значение Offset
263     Записывает в SourceBox.right значение Offset + Size
264     Записывает в SourceBox.top значение SourceBox.front = 0
265     Записывает в SourceBox.bottom значение SourceBox.back = 1
266     Вызывает Direct3DDeviceIMContext->CopySubresourceRegion(StagingBuffer, 0, 0, 0, 0, Buffer->Resource, 0, &SourceBox)
269     Объявляет — D3D11_MAPPED_SUBRESOURCE MappedSubresource;
270     Вызывает VERIFYD3D11RESULT_EX(Direct3DDeviceIMContext->Map(StagingBuffer, 0, D3D11_MAP_READ, 0, &MappedSubresource), Direct3DDevice)
271     Вызывает LockedData.SetData(MappedSubresource.pData)
272     Записывает в LockedData.Pitch значение MappedSubresource.RowPitch
273     Записывает в Offset значение 0
275   Иначе
278     Вызывает LockedData.AllocData(Desc.ByteWidth)
279     Записывает в LockedData.Pitch значение Desc.ByteWidth
284 Вызывает AddLockedData(LockedKey, LockedData)
287 Возвращает (void*)((uint8*)LockedData.GetData() + Offset)
```

<a id="sym-1603672"></a>

## FD3D11DynamicRHI::UnlockBuffer_BottomOfPipe

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 290 · function

```
void FD3D11DynamicRHI::UnlockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI)
```

AST · строки 290–326

```
292 Объявляет — FD3D11Buffer* Buffer = ResourceCast(BufferRHI);
295 Объявляет — D3D11_BUFFER_DESC Desc;
296 Вызывает Buffer->Resource->GetDesc(&Desc)
297 Объявляет — const bool bIsDynamic = (Desc.Usage == D3D11_USAGE_DYNAMIC);
300 Объявляет — FD3D11LockedData LockedData;
301 Вызывает verifyf(RemoveLockedData(FD3D11LockedKey(Buffer->Resource), LockedData), TEXT("Buffer is not locked"))
303 Если (bIsDynamic)
306   Вызывает Direct3DDeviceIMContext->Unmap(Buffer->Resource, 0)
308 Иначе
311   Если (LockedData.StagingResource)
314     Объявляет — ID3D11Buffer* StagingBuffer = (ID3D11Buffer*)LockedData.StagingResource.GetReference();
315     Вызывает Direct3DDeviceIMContext->Unmap(StagingBuffer,0)
317   Иначе
320     Вызывает Direct3DDeviceIMContext->UpdateSubresource(Buffer->Resource, 0, NULL, LockedData.GetData(), LockedData.Pitch, 0)
323     Вызывает LockedData.FreeData()
```

<a id="sym-1603673"></a>

## FD3D11DynamicRHI::RHIReplaceResources

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 328 · function

```
void FD3D11DynamicRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

AST · строки 328–367

```
330 Вызывает RHICmdList.EnqueueLambda(TEXT("FD3D11DynamicRHI::RHIReplaceResources"), [ReplaceInfos = MoveTemp(ReplaceInfos)](FRHICommandListBase&) { for (FRHIResourceReplaceInfo const& Info : ReplaceInfos) { switch (Info.GetType()) { default: checkNoEntry(); break; case FRHIResourceReplaceInfo::EType::Buffer: { FD3D11Buffer* Dst = ResourceCast(Info.GetBuffer().Dst); FD3D11Buffer* Src = ResourceCast(Info.GetBuffer().Src); if (Src) { // The source buffer should not have any associated views. check(!Src->HasLinkedViews()); Dst->TakeOwnership(*Src); } else { Dst->ReleaseOwnership(); } Dst->UpdateLinkedViews(); } break; } } } )
366 Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1603674"></a>

## FD3D11DynamicRHI::RHIReplaceResources::__anon48b526b30202

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 332 · function

```
FD3D11DynamicRHI::RHIReplaceResources::__anon48b526b30202(FRHICommandListBase&)
```

Лямбда AST · строки 332–363

```
331 Захват лямбды — [ReplaceInfos = MoveTemp(ReplaceInfos)]
333 Перебор — for (FRHIResourceReplaceInfo const& Info : ReplaceInfos)
335   Выбор ветви — switch (Info.GetType())
337     Ветка default
338       Вызывает checkNoEntry()
339       Выходит из ближайшего цикла или switch — break;
341     Ветка FRHIResourceReplaceInfo::EType::Buffer
343       Объявляет — FD3D11Buffer* Dst = ResourceCast(Info.GetBuffer().Dst);
344       Объявляет — FD3D11Buffer* Src = ResourceCast(Info.GetBuffer().Src);
346       Если (Src)
349         Вызывает check(!Src->HasLinkedViews())
351         Вызывает Dst->TakeOwnership(*Src)
353       Иначе
355         Вызывает Dst->ReleaseOwnership()
358       Вызывает Dst->UpdateLinkedViews()
360       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1603675"></a>

## FD3D11DynamicRHI::RHIBindDebugLabelName

Source/Runtime/Windows/D3D11RHI/Private/D3D11Buffer.cpp, строка 369 · function

```
void FD3D11DynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI,const TCHAR * Name)
```

AST · строки 369–378

```
371 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
372   Вызывает check(BufferRHI)
374   Вызывает BufferRHI->SetName(Name)
376   Вызывает SetD3D11ResourceName(ResourceCast(BufferRHI), Name)
```

<a id="sym-1603676"></a>

## DECLARE_ISBOUNDSHADER

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 40 · prototype

```
VertexShader DECLARE_ISBOUNDSHADER(PixelShader)
```

[Одноимённые определения макроса](macros.md#macro-326)

<a id="sym-1603677"></a>

## FD3D11DynamicRHI::RHISetStreamSource

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 89 · function

```
void FD3D11DynamicRHI::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBufferRHI,uint32 Offset)
```

AST · строки 89–96

```
91 Объявляет — FD3D11Buffer* VertexBuffer = ResourceCast(VertexBufferRHI);
93 Объявляет — ID3D11Buffer* D3DBuffer = VertexBuffer ? VertexBuffer->Resource.GetReference() : nullptr;
94 Вызывает TrackResourceBoundAsVB(VertexBuffer, StreamIndex)
95 Вызывает StateCache.SetStreamSource(D3DBuffer, StreamIndex, Offset)
```

<a id="sym-1603678"></a>

## FD3D11DynamicRHI::RHISetRasterizerState

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 99 · function

```
void FD3D11DynamicRHI::RHISetRasterizerState(FRHIRasterizerState * NewStateRHI)
```

AST · строки 99–103

```
101 Объявляет — FD3D11RasterizerState* NewState = ResourceCast(NewStateRHI);
102 Вызывает StateCache.SetRasterizerState(NewState->Resource)
```

<a id="sym-1603679"></a>

## FD3D11DynamicRHI::BindUniformBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 106 · function

```
void FD3D11DynamicRHI::BindUniformBuffer(uint32 BufferIndex,FRHIUniformBuffer * BufferRHI)
```

AST · строки 106–117

```
108 Вызывает check(BufferRHI && BufferRHI->GetLayout().GetHash())
110 Объявляет — FD3D11UniformBuffer* Buffer = ResourceCast(BufferRHI);
112 Объявляет — ID3D11Buffer* ConstantBuffer = Buffer ? Buffer->Resource.GetReference() : nullptr;
113 Вызывает StateCache.SetConstantBuffer<ShaderFrequency>(ConstantBuffer, BufferIndex)
115 Записывает в BoundUniformBuffers[ShaderFrequency][BufferIndex] значение BufferRHI
116 Обновляет DirtyUniformBuffers[ShaderFrequency] операцией |= с (1 << BufferIndex)
```

<a id="sym-1603680"></a>

## FD3D11DynamicRHI::ApplyStaticUniformBuffers

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 120 · function

```
void FD3D11DynamicRHI::ApplyStaticUniformBuffers(TRHIShader * Shader)
```

AST · строки 120–130

```
122 Если (Shader)
124   Вызывает UE::RHICore::ApplyStaticUniformBuffers(Shader, StaticUniformBuffers, [this](int32 BufferIndex, FRHIUniformBuffer* Buffer) { BindUniformBuffer<static_cast<EShaderFrequency>(TRHIShader::StaticFrequency)>(BufferIndex, Buffer); })
```

<a id="sym-1603681"></a>

## FD3D11DynamicRHI::ApplyStaticUniformBuffers::__anon4115464b0102

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 126 · function

```
FD3D11DynamicRHI::ApplyStaticUniformBuffers::__anon4115464b0102(int32 BufferIndex, FRHIUniformBuffer* Buffer)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [this]
127 Вызывает BindUniformBuffer<static_cast<EShaderFrequency>(TRHIShader::StaticFrequency)>(BufferIndex, Buffer)
```

<a id="sym-1603682"></a>

## FD3D11DynamicRHI::RHISetGraphicsPipelineState

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 132 · function

```
void FD3D11DynamicRHI::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsState,uint32 StencilRef,bool bApplyAdditionalState)
```

AST · строки 132–147

```
134 Объявляет — FRHIGraphicsPipelineStateFallBack* FallbackGraphicsState = static_cast<FRHIGraphicsPipelineStateFallBack*>(GraphicsState);
135 Вызывает IRHICommandContextPSOFallback::RHISetGraphicsPipelineState(GraphicsState, StencilRef, bApplyAdditionalState)
136 Объявляет — const FGraphicsPipelineStateInitializer& PsoInit = FallbackGraphicsState->Initializer;
138 Если (bApplyAdditionalState)
140   Вызывает ApplyStaticUniformBuffers(static_cast<FD3D11VertexShader*>(PsoInit.BoundShaderState.VertexShaderRHI))
141   Вызывает ApplyStaticUniformBuffers(static_cast<FD3D11GeometryShader*>(PsoInit.BoundShaderState.GetGeometryShader()))
142   Вызывает ApplyStaticUniformBuffers(static_cast<FD3D11PixelShader*>(PsoInit.BoundShaderState.PixelShaderRHI))
146 Записывает в PrimitiveType значение PsoInit.PrimitiveType
```

<a id="sym-1603683"></a>

## FD3D11DynamicRHI::RHISetComputeShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 149 · function

```
void FD3D11DynamicRHI::RHISetComputeShader(FRHIComputeShader * ComputeShaderRHI)
```

AST · строки 149–160

```
151 Объявляет — FD3D11ComputeShader* ComputeShader = ResourceCast(ComputeShaderRHI);
152 Вызывает SetCurrentComputeShader(ComputeShaderRHI)
154 Если (GUnbindResourcesBetweenDrawsInDX11)
156   Вызывает ClearAllShaderResourcesForFrequency<SF_Compute>()
159 Вызывает ApplyStaticUniformBuffers(ComputeShader)
```

<a id="sym-1603684"></a>

## FD3D11DynamicRHI::RHIDispatchComputeShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 162 · function

```
void FD3D11DynamicRHI::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 162–180

```
164 Вызывает RHI_DISPATCH_CALL_INC()
166 Объявляет — FRHIComputeShader* ComputeShaderRHI = GetCurrentComputeShader();
167 Объявляет — FD3D11ComputeShader* ComputeShader = ResourceCast(ComputeShaderRHI);
169 Вызывает StateCache.SetComputeShader(ComputeShader->Resource)
171 Если (ComputeShader->bShaderNeedsGlobalConstantBuffer)
173   Вызывает CommitComputeShaderConstants()
175 Вызывает CommitComputeResourceTables(ComputeShader)
177 Вызывает Direct3DDeviceIMContext->Dispatch(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
178 Вызывает StateCache.SetComputeShader(nullptr)
179 Вызывает EnableUAVOverlap()
```

<a id="sym-1603685"></a>

## FD3D11DynamicRHI::RHIDispatchIndirectComputeShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 182 · function

```
void FD3D11DynamicRHI::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 182–201

```
184 Вызывает RHI_DISPATCH_CALL_INC()
186 Объявляет — FRHIComputeShader* ComputeShaderRHI = GetCurrentComputeShader();
187 Объявляет — FD3D11ComputeShader* ComputeShader = ResourceCast(ComputeShaderRHI);
188 Объявляет — FD3D11Buffer* ArgumentBuffer = ResourceCast(ArgumentBufferRHI);
190 Вызывает StateCache.SetComputeShader(ComputeShader->Resource)
192 Если (ComputeShader->bShaderNeedsGlobalConstantBuffer)
194   Вызывает CommitComputeShaderConstants()
196 Вызывает CommitComputeResourceTables(ComputeShader)
198 Вызывает Direct3DDeviceIMContext->DispatchIndirect(ArgumentBuffer->Resource,ArgumentOffset)
199 Вызывает StateCache.SetComputeShader(nullptr)
200 Вызывает EnableUAVOverlap()
```

<a id="sym-1603686"></a>

## FD3D11DynamicRHI::RHISetViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 203 · function

```
void FD3D11DynamicRHI::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

AST · строки 203–218

```
206 Вызывает check(MinX <= (float)D3D11_VIEWPORT_BOUNDS_MAX)
207 Вызывает check(MinY <= (float)D3D11_VIEWPORT_BOUNDS_MAX)
208 Вызывает check(MaxX <= (float)D3D11_VIEWPORT_BOUNDS_MAX)
209 Вызывает check(MaxY <= (float)D3D11_VIEWPORT_BOUNDS_MAX)
211 Объявляет — D3D11_VIEWPORT Viewport = { MinX, MinY, MaxX - MinX, MaxY - MinY, MinZ, MaxZ };
213 Если (Viewport.Width > 0 && Viewport.Height > 0)
215   Вызывает StateCache.SetViewport(Viewport)
216   Вызывает RHISetScissorRect(true, MinX, MinY, MaxX, MaxY)
```

<a id="sym-1603687"></a>

## ValidateScissorRect

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 220 · function

```
void ValidateScissorRect(const D3D11_VIEWPORT & Viewport,const D3D11_RECT & ScissorRect)
```

AST · строки 220–227

```
222 Вызывает ensure(ScissorRect.left >= (LONG)Viewport.TopLeftX)
223 Вызывает ensure(ScissorRect.top >= (LONG)Viewport.TopLeftY)
224 Вызывает ensure(ScissorRect.right <= (LONG)Viewport.TopLeftX + (LONG)Viewport.Width)
225 Вызывает ensure(ScissorRect.bottom <= (LONG)Viewport.TopLeftY + (LONG)Viewport.Height)
226 Вызывает ensure(ScissorRect.left <= ScissorRect.right && ScissorRect.top <= ScissorRect.bottom)
```

<a id="sym-1603688"></a>

## FD3D11DynamicRHI::RHISetStereoViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 229 · function

```
void FD3D11DynamicRHI::RHISetStereoViewport(float LeftMinX,float RightMinX,float LeftMinY,float RightMinY,float MinZ,float LeftMaxX,float RightMaxX,float LeftMaxY,float RightMaxY,float MaxZ)
```

AST · строки 229–260

```
232 Объявляет — D3D11_VIEWPORT StereoViewports[2] = {};
234 Записывает в StereoViewports[0].TopLeftX значение FMath::FloorToInt(LeftMinX)
235 Записывает в StereoViewports[0].TopLeftY значение FMath::FloorToInt(LeftMinY)
236 Записывает в StereoViewports[0].Width значение FMath::CeilToInt(LeftMaxX - LeftMinX)
237 Записывает в StereoViewports[0].Height значение FMath::CeilToInt(LeftMaxY - LeftMinY)
238 Записывает в StereoViewports[0].MinDepth значение MinZ
239 Записывает в StereoViewports[0].MaxDepth значение MaxZ
241 Записывает в StereoViewports[1].TopLeftX значение FMath::FloorToInt(RightMinX)
242 Записывает в StereoViewports[1].TopLeftY значение FMath::FloorToInt(RightMinY)
243 Записывает в StereoViewports[1].Width значение FMath::CeilToInt(RightMaxX - RightMinX)
244 Записывает в StereoViewports[1].Height значение FMath::CeilToInt(RightMaxY - RightMinY)
245 Записывает в StereoViewports[1].MinDepth значение MinZ
246 Записывает в StereoViewports[1].MaxDepth значение MaxZ
248 Объявляет — D3D11_RECT ScissorRects[2] = { { StereoViewports[0].TopLeftX, StereoViewports[0].TopLeftY, StereoViewports[0].TopLeftX + StereoViewports[0].Width, StereoViewports[0].TopLeftY + StereoViewports[0].Height }, { StereoViewports[1].TopLeftX, StereoViewports[1].TopLeftY, StereoViewports[1].TopLeftX + StereoViewports[1].Width, StereoViewports[1].TopLeftY + StereoViewports[1].Height } };
254 Вызывает ValidateScissorRect(StereoViewports[0], ScissorRects[0])
255 Вызывает ValidateScissorRect(StereoViewports[1], ScissorRects[1])
257 Вызывает StateCache.SetViewports(2, StereoViewports)
259 Вызывает Direct3DDeviceIMContext->RSSetScissorRects(2, ScissorRects)
```

<a id="sym-1603689"></a>

## FD3D11DynamicRHI::RHISetScissorRect

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 262 · function

```
void FD3D11DynamicRHI::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

AST · строки 262–285

```
264 Объявляет — D3D11_VIEWPORT Viewport;
265 Вызывает StateCache.GetViewport(&Viewport)
267 Объявляет — D3D11_RECT ScissorRect;
268 Если (bEnable)
270   Записывает в ScissorRect.left значение MinX
271   Записывает в ScissorRect.top значение MinY
272   Записывает в ScissorRect.right значение MaxX
273   Записывает в ScissorRect.bottom значение MaxY
275 Иначе
277   Записывает в ScissorRect.left значение (LONG) Viewport.TopLeftX
278   Записывает в ScissorRect.top значение (LONG) Viewport.TopLeftY
279   Записывает в ScissorRect.right значение (LONG) Viewport.TopLeftX + (LONG) Viewport.Width
280   Записывает в ScissorRect.bottom значение (LONG) Viewport.TopLeftY + (LONG) Viewport.Height
283 Вызывает ValidateScissorRect(Viewport, ScissorRect)
284 Вызывает Direct3DDeviceIMContext->RSSetScissorRects(1, &ScissorRect)
```

<a id="sym-1603690"></a>

## FD3D11DynamicRHI::RHISetBoundShaderState

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 291 · function

```
void FD3D11DynamicRHI::RHISetBoundShaderState(FRHIBoundShaderState * BoundShaderStateRHI)
```

AST · строки 291–329

```
293 Объявляет — FD3D11BoundShaderState* BoundShaderState = ResourceCast(BoundShaderStateRHI);
295 Вызывает StateCache.SetStreamStrides(BoundShaderState->StreamStrides)
296 Вызывает StateCache.SetInputLayout(BoundShaderState->InputLayout)
297 Вызывает StateCache.SetVertexShader(BoundShaderState->VertexShader)
298 Вызывает StateCache.SetPixelShader(BoundShaderState->PixelShader)
300 Вызывает StateCache.SetGeometryShader(BoundShaderState->GeometryShader)
303 Записывает в bDiscardSharedConstants значение true
307 Вызывает BoundShaderStateHistory.Add(BoundShaderState)
310 Записывает в DirtyUniformBuffers[SF_Vertex] значение 0xffff
311 Записывает в DirtyUniformBuffers[SF_Pixel] значение 0xffff
312 Записывает в DirtyUniformBuffers[SF_Geometry] значение 0xffff
317 Цикл — for (int32 Frequency = 0; Frequency < SF_NumStandardFrequencies; ++Frequency)
319   Цикл — for (int32 BindIndex = 0; BindIndex < MAX_UNIFORM_BUFFERS_PER_SHADER_STAGE; ++BindIndex)
321     Записывает в BoundUniformBuffers[Frequency][BindIndex] значение nullptr
325 Если (GUnbindResourcesBetweenDrawsInDX11 || GRHIGlobals.IsDebugLayerEnabled)
327   Вызывает ClearAllShaderResources()
```

<a id="sym-1603691"></a>

## FD3D11DynamicRHI::RHISetStaticUniformBuffers

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 331 · function

```
void FD3D11DynamicRHI::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

AST · строки 331–339

```
333 Вызывает FMemory::Memzero(StaticUniformBuffers.GetData(), StaticUniformBuffers.Num() * sizeof(FRHIUniformBuffer*))
335 Цикл — for (int32 Index = 0; Index < InUniformBuffers.GetUniformBufferCount(); ++Index)
337   Записывает в StaticUniformBuffers[InUniformBuffers.GetSlot(Index)] значение InUniformBuffers.GetUniformBuffer(Index)
```

<a id="sym-1603692"></a>

## FD3D11DynamicRHI::RHISetStaticUniformBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 341 · function

```
void FD3D11DynamicRHI::RHISetStaticUniformBuffer(FUniformBufferStaticSlot InSlot,FRHIUniformBuffer * InBuffer)
```

AST · строки 341–344

```
343 Записывает в StaticUniformBuffers[InSlot] значение InBuffer
```

<a id="sym-1603693"></a>

## FD3D11ResourceBinder::FD3D11ResourceBinder

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 351 · function

```
FD3D11ResourceBinder::FD3D11ResourceBinder(FD3D11DynamicRHI & InRHI)
```

AST · строки 351–354

```
352 Инициализирует — : RHI(InRHI)
353 Пустое тело функции.
```

<a id="sym-1603694"></a>

## FD3D11ResourceBinder::SetUAV

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 356 · function

```
void FD3D11ResourceBinder::SetUAV(FRHIUnorderedAccessView * InUnorderedAccessView,uint8 Index)
```

AST · строки 356–370

```
358 Если (ShaderFrequency == SF_Compute)
360   Вызывает RHI.InternalSetUAVCS(Index, FD3D11DynamicRHI::ResourceCast(InUnorderedAccessView))
362 Иначе
362   Если (ShaderFrequency == SF_Pixel || ShaderFrequency == SF_Vertex)
364     Вызывает RHI.InternalSetUAVVSPS(Index, FD3D11DynamicRHI::ResourceCast(InUnorderedAccessView))
366   Иначе
368     Вызывает checkf(false, TEXT("UAVs are only supported in compute, pixel and vertex shaders."))
```

<a id="sym-1603695"></a>

## FD3D11ResourceBinder::SetSRV

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 372 · function

```
void FD3D11ResourceBinder::SetSRV(FRHIShaderResourceView * InShaderResourceView,uint8 Index)
```

AST · строки 372–383

```
374 Объявляет — FD3D11ShaderResourceView* D3D11ShaderResourceView = FD3D11DynamicRHI::ResourceCast(InShaderResourceView);
375 Объявляет — FD3D11ViewableResource* D3D11ViewableResource = D3D11ShaderResourceView ? D3D11ShaderResourceView->GetBaseResource() : nullptr;
376 Объявляет — ID3D11ShaderResourceView* D3D11SRV = D3D11ShaderResourceView ? D3D11ShaderResourceView->View.GetReference() : nullptr;
378 Вызывает RHI.SetShaderResourceView<ShaderFrequency>( D3D11ViewableResource, D3D11SRV, Index )
```

<a id="sym-1603696"></a>

## FD3D11ResourceBinder::SetTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 385 · function

```
void FD3D11ResourceBinder::SetTexture(FRHITexture * InTexture,uint8 Index)
```

AST · строки 385–395

```
387 Объявляет — FD3D11Texture* D3D11Texture = FD3D11DynamicRHI::ResourceCast(InTexture);
388 Объявляет — ID3D11ShaderResourceView* ShaderResourceView = D3D11Texture ? D3D11Texture->GetShaderResourceView() : nullptr;
390 Вызывает RHI.SetShaderResourceView<ShaderFrequency>( D3D11Texture, ShaderResourceView, Index )
```

<a id="sym-1603697"></a>

## FD3D11ResourceBinder::SetSampler

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 397 · function

```
void FD3D11ResourceBinder::SetSampler(FRHISamplerState * Sampler,uint8 Index)
```

AST · строки 397–400

```
399 Вызывает RHI.GetStateCache().SetSamplerState<ShaderFrequency>(FD3D11DynamicRHI::ResourceCast(Sampler)->Resource, Index)
```

<a id="sym-1603698"></a>

## FD3D11ResourceBinder::SetResourceCollection

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 403 · function

```
void FD3D11ResourceBinder::SetResourceCollection(FRHIResourceCollection * ResourceCollection,uint32 Index)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает checkNoEntry()
```

<a id="sym-1603699"></a>

## FD3D11DynamicRHI::SetShaderParametersCommon

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 411 · function

```
void FD3D11DynamicRHI::SetShaderParametersCommon(FD3D11ConstantBuffer * StageConstantBuffer,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters)
```

AST · строки 411–455

```
413 Если (InParameters.Num())
415   Перебор — for (const FRHIShaderParameter& Parameter : InParameters)
417     Вызывает check(Parameter.BufferIndex == 0)
418     Вызывает StageConstantBuffer->UpdateConstant(&InParametersData[Parameter.ByteOffset], Parameter.BaseIndex, Parameter.ByteSize)
422 Объявляет — FD3D11ResourceBinder<ShaderFrequency> Binder(*this);
424 Перебор — for (const FRHIShaderParameterResource& Parameter : InResourceParameters)
426   Если (Parameter.Type == FRHIShaderParameterResource::EType::UnorderedAccessView)
428     Вызывает Binder.SetUAV(static_cast<FRHIUnorderedAccessView*>(Parameter.Resource), Parameter.Index)
432 Перебор — for (const FRHIShaderParameterResource& Parameter : InResourceParameters)
434   Выбор ветви — switch (Parameter.Type)
436     Ветка FRHIShaderParameterResource::EType::Texture
437       Вызывает Binder.SetTexture(static_cast<FRHITexture*>(Parameter.Resource), Parameter.Index)
438       Выходит из ближайшего цикла или switch — break;
439     Ветка FRHIShaderParameterResource::EType::ResourceView
440       Вызывает Binder.SetSRV(static_cast<FRHIShaderResourceView*>(Parameter.Resource), Parameter.Index)
441       Выходит из ближайшего цикла или switch — break;
442     Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
443       Выходит из ближайшего цикла или switch — break;
444     Ветка FRHIShaderParameterResource::EType::Sampler
445       Вызывает Binder.SetSampler(static_cast<FRHISamplerState*>(Parameter.Resource), Parameter.Index)
446       Выходит из ближайшего цикла или switch — break;
447     Ветка FRHIShaderParameterResource::EType::UniformBuffer
448       Вызывает BindUniformBuffer<ShaderFrequency>(Parameter.Index, static_cast<FRHIUniformBuffer*>(Parameter.Resource))
449       Выходит из ближайшего цикла или switch — break;
450     Ветка default
451       Вызывает checkf(false, TEXT("Unhandled resource type?"))
452       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1603700"></a>

## FD3D11DynamicRHI::RHISetShaderParameters

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 458 · function

```
void FD3D11DynamicRHI::RHISetShaderParameters(FRHIComputeShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 458–461

```
460 Вызывает SetShaderParametersCommon<SF_Compute>(CSConstantBuffer, InParametersData, InParameters, InResourceParameters)
```

<a id="sym-1603701"></a>

## FD3D11DynamicRHI::RHISetShaderParameters

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 463 · function

```
void FD3D11DynamicRHI::RHISetShaderParameters(FRHIGraphicsShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 463–482

```
465 Выбор ветви — switch (Shader->GetFrequency())
467   Ветка SF_Vertex
468     Вызывает VALIDATE_BOUND_SHADER(static_cast<FRHIVertexShader*>(Shader))
469     Вызывает SetShaderParametersCommon<SF_Vertex>(VSConstantBuffer, InParametersData, InParameters, InResourceParameters)
470     Выходит из ближайшего цикла или switch — break;
471   Ветка SF_Geometry
472     Вызывает VALIDATE_BOUND_SHADER(static_cast<FRHIGeometryShader*>(Shader))
473     Вызывает SetShaderParametersCommon<SF_Geometry>(GSConstantBuffer, InParametersData, InParameters, InResourceParameters)
474     Выходит из ближайшего цикла или switch — break;
475   Ветка SF_Pixel
476     Вызывает VALIDATE_BOUND_SHADER(static_cast<FRHIPixelShader*>(Shader))
477     Вызывает SetShaderParametersCommon<SF_Pixel>(PSConstantBuffer, InParametersData, InParameters, InResourceParameters)
478     Выходит из ближайшего цикла или switch — break;
479   Ветка default
480     Вызывает checkf(0, TEXT("Undefined FRHIGraphicsShader Type %d!"), (int32)Shader->GetFrequency())
```

<a id="sym-1603702"></a>

## FD3D11DynamicRHI::SetShaderUnbindsCommon

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 485 · function

```
void FD3D11DynamicRHI::SetShaderUnbindsCommon(TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 485–504

```
487 Объявляет — FD3D11ResourceBinder<ShaderFrequency> Binder(*this);
489 Перебор — for (const FRHIShaderParameterUnbind& Unbind : InUnbinds)
491   Выбор ветви — switch (Unbind.Type)
493     Ветка FRHIShaderParameterUnbind::EType::ResourceView
494       Вызывает Binder.SetSRV(nullptr, Unbind.Index)
495       Выходит из ближайшего цикла или switch — break;
496     Ветка FRHIShaderParameterUnbind::EType::UnorderedAccessView
497       Вызывает Binder.SetUAV(nullptr, Unbind.Index)
498       Выходит из ближайшего цикла или switch — break;
499     Ветка default
500       Вызывает checkf(false, TEXT("Unhandled unbind resource type?"))
501       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1603703"></a>

## FD3D11DynamicRHI::RHISetShaderUnbinds

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 506 · function

```
void FD3D11DynamicRHI::RHISetShaderUnbinds(FRHIComputeShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 506–509

```
508 Вызывает SetShaderUnbindsCommon<SF_Compute>(InUnbinds)
```

<a id="sym-1603704"></a>

## FD3D11DynamicRHI::RHISetShaderUnbinds

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 511 · function

```
void FD3D11DynamicRHI::RHISetShaderUnbinds(FRHIGraphicsShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 511–530

```
513 Выбор ветви — switch (Shader->GetFrequency())
515   Ветка SF_Vertex
516     Вызывает VALIDATE_BOUND_SHADER(static_cast<FRHIVertexShader*>(Shader))
517     Вызывает SetShaderUnbindsCommon<SF_Vertex>(InUnbinds)
518     Выходит из ближайшего цикла или switch — break;
519   Ветка SF_Geometry
520     Вызывает VALIDATE_BOUND_SHADER(static_cast<FRHIGeometryShader*>(Shader))
521     Вызывает SetShaderUnbindsCommon<SF_Geometry>(InUnbinds)
522     Выходит из ближайшего цикла или switch — break;
523   Ветка SF_Pixel
524     Вызывает VALIDATE_BOUND_SHADER(static_cast<FRHIPixelShader*>(Shader))
525     Вызывает SetShaderUnbindsCommon<SF_Pixel>(InUnbinds)
526     Выходит из ближайшего цикла или switch — break;
527   Ветка default
528     Вызывает checkf(0, TEXT("Undefined FRHIGraphicsShader Type %d!"), (int32)Shader->GetFrequency())
```

<a id="sym-1603705"></a>

## FD3D11DynamicRHI::ValidateExclusiveDepthStencilAccess

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 532 · function

```
void FD3D11DynamicRHI::ValidateExclusiveDepthStencilAccess(FExclusiveDepthStencil RequestedAccess) const
```

AST · строки 532–560

```
534 Объявляет — const bool bSrcDepthWrite = RequestedAccess.IsDepthWrite();
535 Объявляет — const bool bSrcStencilWrite = RequestedAccess.IsStencilWrite();
537 Если (bSrcDepthWrite || bSrcStencilWrite)
540   Вызывает ensure(CurrentDepthTexture)
542   Объявляет — const bool bDstDepthWrite = CurrentDSVAccessType.IsDepthWrite();
543   Объявляет — const bool bDstStencilWrite = CurrentDSVAccessType.IsStencilWrite();
546   Вызывает ensureMsgf( !bSrcDepthWrite || bDstDepthWrite, TEXT("Expected: SrcDepthWrite := false or DstDepthWrite := true. Actual: SrcDepthWrite := %s or DstDepthWrite := %s"), (bSrcDepthWrite) ? TEXT("true") : TEXT("false"), (bDstDepthWrite) ? TEXT("true") : TEXT("false") )
553   Вызывает ensureMsgf( !bSrcStencilWrite || bDstStencilWrite, TEXT("Expected: SrcStencilWrite := false or DstStencilWrite := true. Actual: SrcStencilWrite := %s or DstStencilWrite := %s"), (bSrcStencilWrite) ? TEXT("true") : TEXT("false"), (bDstStencilWrite) ? TEXT("true") : TEXT("false") )
```

<a id="sym-1603706"></a>

## FD3D11DynamicRHI::RHISetDepthStencilState

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 562 · function

```
void FD3D11DynamicRHI::RHISetDepthStencilState(FRHIDepthStencilState * NewStateRHI,uint32 StencilRef)
```

AST · строки 562–569

```
564 Объявляет — FD3D11DepthStencilState* NewState = ResourceCast(NewStateRHI);
566 Вызывает ValidateExclusiveDepthStencilAccess(NewState->AccessType)
568 Вызывает StateCache.SetDepthStencilState(NewState->Resource, StencilRef)
```

<a id="sym-1603707"></a>

## FD3D11DynamicRHI::RHISetStencilRef

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 571 · function

```
void FD3D11DynamicRHI::RHISetStencilRef(uint32 StencilRef)
```

Передаёт управление StateCache.SetStencilRef с аргументами StencilRef. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает StateCache.SetStencilRef(StencilRef)
```

<a id="sym-1603708"></a>

## FD3D11DynamicRHI::RHISetBlendState

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 576 · function

```
void FD3D11DynamicRHI::RHISetBlendState(FRHIBlendState * NewStateRHI,const FLinearColor & BlendFactor)
```

AST · строки 576–580

```
578 Объявляет — FD3D11BlendState* NewState = ResourceCast(NewStateRHI);
579 Вызывает StateCache.SetBlendState(NewState->Resource, (const float*)&BlendFactor, 0xffffffff)
```

<a id="sym-1603709"></a>

## FD3D11DynamicRHI::RHISetBlendFactor

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 582 · function

```
void FD3D11DynamicRHI::RHISetBlendFactor(const FLinearColor & BlendFactor)
```

AST · строки 582–585

```
584 Вызывает StateCache.SetBlendFactor((const float*)&BlendFactor, 0xffffffff)
```

<a id="sym-1603710"></a>

## FD3D11DynamicRHI::CommitRenderTargetsAndUAVs

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 586 · function

```
void FD3D11DynamicRHI::CommitRenderTargetsAndUAVs()
```

AST · строки 586–593

```
588 Вызывает CommitRenderTargets(false)
589 Вызывает FMemory::Memset(UAVBound, 0)
590 Записывает в UAVSChanged значение 1
591 Вызывает CommitUAVs()
```

<a id="sym-1603711"></a>

## FD3D11DynamicRHI::CommitRenderTargets

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 594 · function

```
void FD3D11DynamicRHI::CommitRenderTargets(bool bClearUAVs)
```

AST · строки 594–624

```
596 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11RenderTargetCommits)
597 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
598   Вызывает GDX11RTRebind.Increment()
600 Объявляет — ID3D11RenderTargetView* RTArray[D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT];
601 Цикл — for (uint32 RenderTargetIndex = 0; RenderTargetIndex < NumSimultaneousRenderTargets; ++RenderTargetIndex)
603   Записывает в RTArray[RenderTargetIndex] значение CurrentRenderTargets[RenderTargetIndex]
607 Вызывает Direct3DDeviceIMContext->OMSetRenderTargets( NumSimultaneousRenderTargets, RTArray, CurrentDepthStencilTarget )
613 Если (bClearUAVs)
615   Цикл — for(uint32 i = 0; i < D3D11_PS_CS_UAV_REGISTER_COUNT; ++i)
617     Записывает в CurrentUAVs[i] значение nullptr
618     Записывает в UAVBound[i] значение nullptr
620   Записывает в UAVBindFirst значение 0
621   Записывает в UAVBindCount значение 0
622   Записывает в UAVSChanged значение 0
```

<a id="sym-1603712"></a>

## FD3D11DynamicRHI::InternalSetUAVCS

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 626 · function

```
void FD3D11DynamicRHI::InternalSetUAVCS(uint32 BindIndex,FD3D11UnorderedAccessView * UnorderedAccessViewRHI)
```

AST · строки 626–637

```
628 Если (UnorderedAccessViewRHI)
630   Вызывает ConditionalClearShaderResource(UnorderedAccessViewRHI->GetBaseResource(), true)
633 Объявляет — ID3D11UnorderedAccessView* D3D11UAV = UnorderedAccessViewRHI ? UnorderedAccessViewRHI->View.GetReference() : nullptr;
635 Объявляет — uint32 InitialCount = -1;
636 Вызывает Direct3DDeviceIMContext->CSSetUnorderedAccessViews(BindIndex, 1, &D3D11UAV, &InitialCount)
```

<a id="sym-1603713"></a>

## FD3D11DynamicRHI::InternalSetUAVVSPS

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 639 · function

```
void FD3D11DynamicRHI::InternalSetUAVVSPS(uint32 BindIndex,FD3D11UnorderedAccessView * UnorderedAccessViewRHI)
```

AST · строки 639–658

```
641 Вызывает check(BindIndex < D3D11_PS_CS_UAV_REGISTER_COUNT)
642 Если (CurrentUAVs[BindIndex] != UnorderedAccessViewRHI)
644   Записывает в CurrentUAVs[BindIndex] значение UnorderedAccessViewRHI
645   Записывает в UAVSChanged значение 1
647 Если (UnorderedAccessViewRHI)
649   Вызывает ConditionalClearShaderResource(UnorderedAccessViewRHI->GetBaseResource(), true)
650   Цикл — for (uint32 i = 0; i < D3D11_PS_CS_UAV_REGISTER_COUNT; i++)
652     Если (i != BindIndex && CurrentUAVs[i] == UnorderedAccessViewRHI)
654       Записывает в CurrentUAVs[i] значение nullptr
```

<a id="sym-1603714"></a>

## FD3D11DynamicRHI::CommitUAVs

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 660 · function

```
void FD3D11DynamicRHI::CommitUAVs()
```

AST · строки 660–723

```
662 Если (!UAVSChanged)
664   Завершает вызов без значения
666 Объявляет — int32 First = -1;
667 Объявляет — int32 Count = 0;
668 Цикл — for (int32 i = 0; i < D3D11_PS_CS_UAV_REGISTER_COUNT; ++i)
670   Если (CurrentUAVs[i] != nullptr)
672     Записывает в First значение i
673     Выходит из ближайшего цикла или switch — break;
677 Если (First != -1)
679   Объявляет — FD3D11UnorderedAccessView* RHIUAVs[D3D11_PS_CS_UAV_REGISTER_COUNT];
680   Объявляет — ID3D11UnorderedAccessView* UAVs[D3D11_PS_CS_UAV_REGISTER_COUNT];
681   Вызывает FMemory::Memset(UAVs, 0)
683   Цикл — for (int32 i = First; i < D3D11_PS_CS_UAV_REGISTER_COUNT; ++i)
685     Если (CurrentUAVs[i] == nullptr)
686       Выходит из ближайшего цикла или switch — break;
687     Записывает в RHIUAVs[i] значение CurrentUAVs[i].GetReference()
688     Записывает в UAVs[i] значение RHIUAVs[i]->View
689     Операция — Count++
692   Если (First != UAVBindFirst || Count != UAVBindCount || 0 != FMemory::Memcmp(&UAVs[First], &UAVBound[First], sizeof(UAVs[0]) * Count))
694     Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11RenderTargetCommitsUAV)
695     Цикл — for (int32 i = First; i < First + Count; ++i)
697       Если (UAVs[i] != UAVBound[i])
699         Объявляет — FD3D11UnorderedAccessView* RHIUAV = RHIUAVs[i];
700         Объявляет — ID3D11UnorderedAccessView* UAV = UAVs[i];
703         Вызывает ConditionalClearShaderResource(RHIUAV->GetBaseResource(), true)
704         Записывает в UAVBound[i] значение UAV
707     Объявляет — static const uint32 UAVInitialCountArray[D3D11_PS_CS_UAV_REGISTER_COUNT] = { ~0u, ~0u, ~0u, ~0u, ~0u, ~0u, ~0u, ~0u };
708     Вызывает Direct3DDeviceIMContext->OMSetRenderTargetsAndUnorderedAccessViews(D3D11_KEEP_RENDER_TARGETS_AND_DEPTH_STENCIL, 0, 0, First, Count, &UAVs[First], &UAVInitialCountArray[0])
712 Иначе
714   Если (First != UAVBindFirst)
716     Вызывает Direct3DDeviceIMContext->OMSetRenderTargetsAndUnorderedAccessViews(D3D11_KEEP_RENDER_TARGETS_AND_DEPTH_STENCIL, 0, 0, 0, 0, nullptr, nullptr)
720 Записывает в UAVBindFirst значение First
721 Записывает в UAVBindCount значение Count
722 Записывает в UAVSChanged значение 0
```

<a id="sym-1603715"></a>

## GetRenderTargetViewDesc

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 734 · function

```
FRTVDesc GetRenderTargetViewDesc(ID3D11RenderTargetView * RenderTargetView)
```

AST · строки 734–784

```
736 Объявляет — D3D11_RENDER_TARGET_VIEW_DESC TargetDesc;
737 Вызывает RenderTargetView->GetDesc(&TargetDesc)
739 Объявляет — TRefCountPtr<ID3D11Resource> BaseResource;
740 Вызывает RenderTargetView->GetResource((ID3D11Resource**)BaseResource.GetInitReference())
741 Объявляет — uint32 MipIndex = 0;
742 Объявляет — FRTVDesc ret;
743 Вызывает memset(&ret, 0, sizeof(ret))
745 Выбор ветви — switch (TargetDesc.ViewDimension)
747   Ветка D3D11_RTV_DIMENSION_TEXTURE2D
748   Ветка D3D11_RTV_DIMENSION_TEXTURE2DMS
749   Ветка D3D11_RTV_DIMENSION_TEXTURE2DARRAY
750   Ветка D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY
752     Объявляет — D3D11_TEXTURE2D_DESC Desc;
753     Вызывает ((ID3D11Texture2D*)(BaseResource.GetReference()))->GetDesc(&Desc)
754     Записывает в ret.Width значение Desc.Width
755     Записывает в ret.Height значение Desc.Height
756     Записывает в ret.SampleDesc значение Desc.SampleDesc
757     Если (TargetDesc.ViewDimension == D3D11_RTV_DIMENSION_TEXTURE2D || TargetDesc.ViewDimension == D3D11_RTV_DIMENSION_TEXTURE2DARRAY)
760       Записывает в MipIndex значение TargetDesc.Texture2D.MipSlice
762     Выходит из ближайшего цикла или switch — break;
764   Ветка D3D11_RTV_DIMENSION_TEXTURE3D
766     Объявляет — D3D11_TEXTURE3D_DESC Desc;
767     Вызывает ((ID3D11Texture3D*)(BaseResource.GetReference()))->GetDesc(&Desc)
768     Записывает в ret.Width значение Desc.Width
769     Записывает в ret.Height значение Desc.Height
770     Записывает в ret.SampleDesc.Count значение 1
771     Записывает в ret.SampleDesc.Quality значение 0
772     Записывает в MipIndex значение TargetDesc.Texture3D.MipSlice
773     Выходит из ближайшего цикла или switch — break;
775   Ветка default
778     Вызывает checkNoEntry()
781 Обновляет ret.Width операцией >>= с MipIndex
782 Обновляет ret.Height операцией >>= с MipIndex
783 Возвращает ret
```

<a id="sym-1603716"></a>

## FD3D11DynamicRHI::SetRenderTargets

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 786 · function

```
void FD3D11DynamicRHI::SetRenderTargets(uint32 NewNumSimultaneousRenderTargets,const FRHIRenderTargetView * NewRenderTargetsRHI,const FRHIDepthRenderTargetView * NewDepthStencilTargetRHI)
```

AST · строки 786–909

```
791 Объявляет — FD3D11Texture* NewDepthStencilTarget = ResourceCast(NewDepthStencilTargetRHI ? NewDepthStencilTargetRHI->Texture : nullptr);
793 Вызывает check(NewNumSimultaneousRenderTargets <= MaxSimultaneousRenderTargets)
795 Объявляет — bool bTargetChanged = false;
798 Объявляет — ID3D11DepthStencilView* DepthStencilView = NULL;
799 Если (NewDepthStencilTarget)
801   Вызывает check(NewDepthStencilTargetRHI)
802   Записывает в CurrentDSVAccessType значение NewDepthStencilTargetRHI->GetDepthStencilAccess()
803   Записывает в DepthStencilView значение NewDepthStencilTarget->GetDepthStencilView(CurrentDSVAccessType)
806   Вызывает ConditionalClearShaderResource(NewDepthStencilTarget, false)
810 Если (CurrentDepthStencilTarget != DepthStencilView)
812   Записывает в CurrentDepthTexture значение NewDepthStencilTarget
813   Записывает в CurrentDepthStencilTarget значение DepthStencilView
814   Записывает в bTargetChanged значение true
818 Объявляет — ID3D11RenderTargetView* NewRenderTargetViews[MaxSimultaneousRenderTargets];
819 Цикл — for(uint32 RenderTargetIndex = 0;RenderTargetIndex < MaxSimultaneousRenderTargets;++RenderTargetIndex)
821   Объявляет — ID3D11RenderTargetView* RenderTargetView = NULL;
822   Если (RenderTargetIndex < NewNumSimultaneousRenderTargets && NewRenderTargetsRHI[RenderTargetIndex].Texture != nullptr)
824     Объявляет — int32 RTMipIndex = NewRenderTargetsRHI[RenderTargetIndex].MipIndex;
825     Объявляет — int32 RTSliceIndex = NewRenderTargetsRHI[RenderTargetIndex].ArraySliceIndex;
827     Объявляет — FD3D11Texture* NewRenderTarget = ResourceCast(NewRenderTargetsRHI[RenderTargetIndex].Texture);
828     Записывает в RenderTargetView значение NewRenderTarget ? NewRenderTarget->GetRenderTargetView(RTMipIndex, RTSliceIndex) : nullptr
830     Вызывает ensureMsgf(RenderTargetView, TEXT("Texture being set as render target has no RTV"))
833     Вызывает ConditionalClearShaderResource(NewRenderTarget, false)
835     Ветка препроцессора — #if UE_BUILD_DEBUG
839       Если (RenderTargetView && DepthStencilView)
841         Объявляет — FRTVDesc RTTDesc = GetRenderTargetViewDesc(RenderTargetView);
843         Объявляет — TRefCountPtr<ID3D11Texture2D> DepthTargetTexture;
844         Вызывает DepthStencilView->GetResource((ID3D11Resource**)DepthTargetTexture.GetInitReference())
846         Объявляет — D3D11_TEXTURE2D_DESC DTTDesc;
847         Вызывает DepthTargetTexture->GetDesc(&DTTDesc)
850         Если (RTTDesc.Width > DTTDesc.Width || RTTDesc.Height > DTTDesc.Height || RTTDesc.SampleDesc.Count != DTTDesc.SampleDesc.Count || RTTDesc.SampleDesc.Quality != DTTDesc.SampleDesc.Quality)
854           Вызывает UE_LOGF(LogD3D11RHI, Fatal,"RTV(%i,%i c=%i,q=%i) and DSV(%i,%i c=%i,q=%i) have mismatching dimensions and/or MSAA levels!", RTTDesc.Width,RTTDesc.Height,RTTDesc.SampleDesc.Count,RTTDesc.SampleDesc.Quality, DTTDesc.Width,DTTDesc.Height,DTTDesc.SampleDesc.Count,DTTDesc.SampleDesc.Quality)
862   Записывает в NewRenderTargetViews[RenderTargetIndex] значение RenderTargetView
865   Если (CurrentRenderTargets[RenderTargetIndex] != RenderTargetView)
867     Записывает в CurrentRenderTargets[RenderTargetIndex] значение RenderTargetView
868     Записывает в bTargetChanged значение true
871 Если (NumSimultaneousRenderTargets != NewNumSimultaneousRenderTargets)
873   Записывает в NumSimultaneousRenderTargets значение NewNumSimultaneousRenderTargets
874   Объявляет — uint32 Bit = 1;
875   Объявляет — uint32 Mask = 0;
876   Цикл — for (uint32 Index = 0; Index < NumSimultaneousRenderTargets; ++Index)
878     Обновляет Mask операцией |= с Bit
879     Обновляет Bit операцией <<= с 1
881   Записывает в CurrentRTVOverlapMask значение Mask
882   Записывает в bTargetChanged значение true
886 Если (bTargetChanged)
888   Вызывает CommitRenderTargets(true)
889   Записывает в CurrentUAVMask значение 0
893 Если (NewRenderTargetViews[0])
896   Вызывает check(0 < NewNumSimultaneousRenderTargets && NewRenderTargetsRHI[0].Texture != nullptr)
897   Объявляет — FRTVDesc RTTDesc = GetRenderTargetViewDesc(NewRenderTargetViews[0]);
898   Вызывает RHISetViewport(0.0f, 0.0f, 0.0f, (float)RTTDesc.Width, (float)RTTDesc.Height, 1.0f)
900 Иначе
900   Если ( DepthStencilView )
902     Объявляет — TRefCountPtr<ID3D11Texture2D> DepthTargetTexture;
903     Вызывает DepthStencilView->GetResource((ID3D11Resource**)DepthTargetTexture.GetInitReference())
905     Объявляет — D3D11_TEXTURE2D_DESC DTTDesc;
906     Вызывает DepthTargetTexture->GetDesc(&DTTDesc)
907     Вызывает RHISetViewport(0.0f, 0.0f, 0.0f, (float)DTTDesc.Width, (float)DTTDesc.Height, 1.0f)
```

<a id="sym-1603717"></a>

## FD3D11DynamicRHI::SetRenderTargetsAndClear

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 911 · function

```
void FD3D11DynamicRHI::SetRenderTargetsAndClear(const FRHISetRenderTargetsInfo & RenderTargetsInfo)
```

AST · строки 911–947

```
913 Вызывает this->SetRenderTargets(RenderTargetsInfo.NumColorRenderTargets, RenderTargetsInfo.ColorRenderTarget, &RenderTargetsInfo.DepthStencilRenderTarget)
917 Если (RenderTargetsInfo.bClearColor || RenderTargetsInfo.bClearStencil || RenderTargetsInfo.bClearDepth)
919   Объявляет — FLinearColor ClearColors[MaxSimultaneousRenderTargets];
920   Объявляет — bool bClearColorArray[MaxSimultaneousRenderTargets];
921   Объявляет — float DepthClear = 0.0;
922   Объявляет — uint32 StencilClear = 0;
924   Если (RenderTargetsInfo.bClearColor)
926     Цикл — for (int32 i = 0; i < RenderTargetsInfo.NumColorRenderTargets; ++i)
928       Записывает в bClearColorArray[i] значение RenderTargetsInfo.ColorRenderTarget[i].LoadAction == ERenderTargetLoadAction::EClear
930       Если (bClearColorArray[i] && RenderTargetsInfo.ColorRenderTarget[i].Texture != nullptr)
932         Объявляет — const FClearValueBinding& ClearValue = RenderTargetsInfo.ColorRenderTarget[i].Texture->GetClearBinding();
933         Вызывает checkf(ClearValue.ColorBinding == EClearBinding::EColorBound, TEXT("Texture: %s does not have a color bound for fast clears"), *RenderTargetsInfo.ColorRenderTarget[i].Texture->GetName().GetPlainNameString())
934         Записывает в ClearColors[i] значение ClearValue.GetClearColor()
938   Если (RenderTargetsInfo.bClearDepth || RenderTargetsInfo.bClearStencil)
940     Объявляет — const FClearValueBinding& ClearValue = RenderTargetsInfo.DepthStencilRenderTarget.Texture->GetClearBinding();
941     Вызывает checkf(ClearValue.ColorBinding == EClearBinding::EDepthStencilBound, TEXT("Texture: %s does not have a DS value bound for fast clears"), *RenderTargetsInfo.DepthStencilRenderTarget.Texture->GetName().GetPlainNameString())
942     Вызывает ClearValue.GetDepthStencil(DepthClear, StencilClear)
945   Вызывает this->RHIClearMRTImpl(RenderTargetsInfo.bClearColor ? bClearColorArray : nullptr, RenderTargetsInfo.NumColorRenderTargets, ClearColors, RenderTargetsInfo.bClearDepth, DepthClear, RenderTargetsInfo.bClearStencil, StencilClear)
```

<a id="sym-1603718"></a>

## GetD3D11PrimitiveType

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 951 · function

```
D3D11_PRIMITIVE_TOPOLOGY GetD3D11PrimitiveType(EPrimitiveType PrimitiveType)
```

AST · строки 951–964

```
953 Выбор ветви — switch(PrimitiveType)
955   Ветка PT_TriangleList
955     Возвращает D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST
956   Ветка PT_TriangleStrip
956     Возвращает D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP
957   Ветка PT_LineList
957     Возвращает D3D11_PRIMITIVE_TOPOLOGY_LINELIST
958   Ветка PT_PointList
958     Возвращает D3D11_PRIMITIVE_TOPOLOGY_POINTLIST
960   Ветка default
960     Вызывает UE_LOGF(LogD3D11RHI, Fatal,"Unknown primitive type: %u",PrimitiveType)
961 Операция — ;
963 Возвращает D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST
```

<a id="sym-1603719"></a>

## FD3DRHIUtil::CommitConstants

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 969 · function

```
void FD3DRHIUtil::CommitConstants(FD3D11ConstantBuffer * InConstantBuffer,FD3D11StateCache & StateCache,bool bDiscardSharedConstants)
```

AST · строки 969–978

```
971 Объявляет — FWinD3D11ConstantBuffer* ConstantBuffer = static_cast<FWinD3D11ConstantBuffer*>(InConstantBuffer);
973 Если (ConstantBuffer && ConstantBuffer->CommitConstantsToDevice(bDiscardSharedConstants))
975   Объявляет — ID3D11Buffer* DeviceBuffer = ConstantBuffer->GetConstantBuffer();
976   Вызывает StateCache.SetConstantBuffer<ShaderFrequencyT>(DeviceBuffer, GLOBAL_CONSTANT_BUFFER_INDEX)
```

<a id="sym-1603720"></a>

## FD3D11DynamicRHI::CommitNonComputeShaderConstants

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 981 · function

```
void FD3D11DynamicRHI::CommitNonComputeShaderConstants()
```

AST · строки 981–1007

```
983 Объявляет — FD3D11BoundShaderState* CurrentBoundShaderState = (FD3D11BoundShaderState*)BoundShaderStateHistory.GetLast();
984 Вызывает check(CurrentBoundShaderState)
988 Если (CurrentBoundShaderState->bShaderNeedsGlobalConstantBuffer[SF_Vertex])
991   Вызывает FD3DRHIUtil::CommitConstants<SF_Vertex>(VSConstantBuffer, StateCache, bDiscardSharedConstants)
994 Если (CurrentBoundShaderState->bShaderNeedsGlobalConstantBuffer[SF_Geometry])
997   Вызывает FD3DRHIUtil::CommitConstants<SF_Geometry>(GSConstantBuffer, StateCache, bDiscardSharedConstants)
1000 Если (CurrentBoundShaderState->bShaderNeedsGlobalConstantBuffer[SF_Pixel])
1003   Вызывает FD3DRHIUtil::CommitConstants<SF_Pixel>(PSConstantBuffer, StateCache, bDiscardSharedConstants)
1006 Записывает в bDiscardSharedConstants значение false
```

<a id="sym-1603721"></a>

## FD3D11DynamicRHI::CommitComputeShaderConstants

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1009 · function

```
void FD3D11DynamicRHI::CommitComputeShaderConstants()
```

AST · строки 1009–1013

```
1012 Вызывает FD3DRHIUtil::CommitConstants<SF_Compute>(CSConstantBuffer, StateCache, bDiscardSharedConstants)
```

<a id="sym-1603722"></a>

## FD3D11DynamicRHI::SetResourcesFromTables

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1016 · function

```
void FD3D11DynamicRHI::SetResourcesFromTables(const ShaderType * RESTRICT Shader)
```

AST с фрагментами · строки 1016–1030

```
1018 Вызывает checkSlow(Shader)
1019 Объявляет — static constexpr EShaderFrequency Frequency = static_cast<EShaderFrequency>(ShaderType::StaticFrequency);
1021 Вызывает UE::RHI::Private::SetUniformBufferResourcesFromTables( FD3D11ResourceBinder<Frequency> { *this } , *Shader , DirtyUniformBuffers[Frequency] , BoundUniformBuffers[Frequency] #if ENABLE_RHI_VALIDATION , Tracker #endif )
```

<a id="sym-1603723"></a>

## FD3D11DynamicRHI::CommitGraphicsResourceTables

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1032 · function

```
void FD3D11DynamicRHI::CommitGraphicsResourceTables()
```

AST с фрагментами · строки 1032–1087

```
1034 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
1035   Вызывает GDX11CommitGraphicsResourceTables.Increment()
1038 Операция — FD3D11BoundShaderState* RESTRICT CurrentBoundShaderState = (FD3D11BoundShaderState*)BoundShaderStateHistory.GetLast()
1039 Вызывает check(CurrentBoundShaderState)
1041 Объявляет — bool bRTVInvalidate = false;
1042 Объявляет — uint32 UAVMask = 0;
1044 Если (auto* Shader = CurrentBoundShaderState->GetPixelShader())
1046   Обновляет UAVMask операцией |= с Shader->UAVMask & CurrentRTVOverlapMask
1047   Вызывает SetResourcesFromTables(Shader)
1050 Если (auto* Shader = CurrentBoundShaderState->GetVertexShader())
1052   Обновляет UAVMask операцией |= с Shader->UAVMask & CurrentRTVOverlapMask
1053   Вызывает SetResourcesFromTables(Shader)
1055 Если (auto* Shader = CurrentBoundShaderState->GetGeometryShader())
1057   Обновляет UAVMask операцией |= с Shader->UAVMask & CurrentRTVOverlapMask
1058   Вызывает SetResourcesFromTables(Shader)
1063 Если (GDX11ReduceRTVRebinds && (0 != ((~CurrentUAVMask) & UAVMask) && CurrentUAVMask == (CurrentUAVMask & UAVMask)))
1067   Записывает в CurrentUAVMask значение UAVMask
1069 Иначе
1069   Если (CurrentUAVMask != UAVMask)
1071     Записывает в bRTVInvalidate значение true
1072     Записывает в CurrentUAVMask значение UAVMask
1075 Если (bRTVInvalidate)
1077   Вызывает CommitRenderTargets(true)
1078   Записывает в DirtyUniformBuffers[SF_Pixel] значение -1
1079   Записывает в DirtyUniformBuffers[SF_Vertex] значение -1
1080   Записывает в DirtyUniformBuffers[SF_Geometry] значение -1
1083 Если (UAVSChanged)
1085   Вызывает CommitUAVs()
```

<a id="sym-1603724"></a>

## FD3D11DynamicRHI::CommitComputeResourceTables

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1089 · function

```
void FD3D11DynamicRHI::CommitComputeResourceTables(FD3D11ComputeShader * InComputeShader)
```

AST с фрагментами · строки 1089–1094

```
1091 Операция — FD3D11ComputeShader* RESTRICT ComputeShader = InComputeShader
1092 Вызывает check(ComputeShader)
1093 Вызывает SetResourcesFromTables(ComputeShader)
```

<a id="sym-1603725"></a>

## FD3D11DynamicRHI::RHIDrawPrimitive

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1096 · function

```
void FD3D11DynamicRHI::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 1096–1116

```
1098 Вызывает CommitGraphicsResourceTables()
1099 Вызывает CommitNonComputeShaderConstants()
1101 Объявляет — uint32 VertexCount = GetVertexCountForPrimitiveCount(NumPrimitives, PrimitiveType);
1103 Вызывает RHI_DRAW_CALL_STATS(PrimitiveType, VertexCount, NumPrimitives, NumInstances)
1105 Вызывает StateCache.SetPrimitiveTopology(GetD3D11PrimitiveType(PrimitiveType))
1106 Если (NumInstances > 1)
1108   Вызывает Direct3DDeviceIMContext->DrawInstanced(VertexCount,NumInstances,BaseVertexIndex,0)
1110 Иначе
1112   Вызывает Direct3DDeviceIMContext->Draw(VertexCount,BaseVertexIndex)
1115 Вызывает EnableUAVOverlap()
```

<a id="sym-1603726"></a>

## FD3D11DynamicRHI::RHIDrawPrimitiveIndirect

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1118 · function

```
void FD3D11DynamicRHI::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 1118–1131

```
1120 Объявляет — FD3D11Buffer* ArgumentBuffer = ResourceCast(ArgumentBufferRHI);
1122 Вызывает RHI_DRAW_CALL_INC()
1124 Вызывает CommitGraphicsResourceTables()
1125 Вызывает CommitNonComputeShaderConstants()
1127 Вызывает StateCache.SetPrimitiveTopology(GetD3D11PrimitiveType(PrimitiveType))
1128 Вызывает Direct3DDeviceIMContext->DrawInstancedIndirect(ArgumentBuffer->Resource,ArgumentOffset)
1130 Вызывает EnableUAVOverlap()
```

<a id="sym-1603727"></a>

## FD3D11DynamicRHI::RHIDrawIndexedPrimitive

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1133 · function

```
void FD3D11DynamicRHI::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBufferRHI,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 1133–1171

```
1135 Вызывает RHI_DRAW_CALL_STATS(PrimitiveType, NumVertices, NumPrimitives, NumInstances)
1137 Объявляет — FD3D11Buffer* IndexBuffer = ResourceCast(IndexBufferRHI);
1140 Вызывает ensure(NumPrimitives > 0)
1142 Вызывает CommitGraphicsResourceTables()
1143 Вызывает CommitNonComputeShaderConstants()
1146 Объявляет — const DXGI_FORMAT Format = (IndexBuffer->GetStride() == sizeof(uint16) ? DXGI_FORMAT_R16_UINT : DXGI_FORMAT_R32_UINT);
1148 Объявляет — uint32 IndexCount = GetVertexCountForPrimitiveCount(NumPrimitives,PrimitiveType);
1152 Вызывает checkf((StartIndex + IndexCount) * IndexBuffer->GetStride() <= IndexBuffer->GetSize(), TEXT("Start %u, Count %u, Type %u, Buffer Size %u, Buffer stride %u"), StartIndex, IndexCount, PrimitiveType, IndexBuffer->GetSize(), IndexBuffer->GetStride())
1155 Вызывает TrackResourceBoundAsIB(IndexBuffer)
1156 Вызывает StateCache.SetIndexBuffer(IndexBuffer->Resource, Format, 0)
1157 Вызывает StateCache.SetPrimitiveTopology(GetD3D11PrimitiveType(PrimitiveType))
1159 Если (NumInstances > 1 || FirstInstance != 0)
1161   Объявляет — const uint64 TotalIndexCount = (uint64)NumInstances * (uint64)IndexCount + (uint64)StartIndex;
1162   Вызывает checkf(TotalIndexCount <= (uint64)0xFFFFFFFF, TEXT("Instanced Index Draw exceeds maximum d3d11 limit: Total: %llu, NumInstances: %u, IndexCount: %u, StartIndex: %u, FirstInstance: %u"), TotalIndexCount, NumInstances, IndexCount, StartIndex, FirstInstance)
1163   Вызывает Direct3DDeviceIMContext->DrawIndexedInstanced(IndexCount, NumInstances, StartIndex, BaseVertexIndex, FirstInstance)
1165 Иначе
1167   Вызывает Direct3DDeviceIMContext->DrawIndexed(IndexCount,StartIndex,BaseVertexIndex)
1170 Вызывает EnableUAVOverlap()
```

<a id="sym-1603728"></a>

## FD3D11DynamicRHI::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1173 · function

```
void FD3D11DynamicRHI::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBufferRHI,FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 1173–1192

```
1175 Объявляет — FD3D11Buffer* IndexBuffer = ResourceCast(IndexBufferRHI);
1176 Объявляет — FD3D11Buffer* ArgumentBuffer = ResourceCast(ArgumentBufferRHI);
1178 Вызывает RHI_DRAW_CALL_INC()
1180 Вызывает CommitGraphicsResourceTables()
1181 Вызывает CommitNonComputeShaderConstants()
1184 Объявляет — const uint32 SizeFormat = sizeof(DXGI_FORMAT);
1185 Объявляет — const DXGI_FORMAT Format = (IndexBuffer->GetStride() == sizeof(uint16) ? DXGI_FORMAT_R16_UINT : DXGI_FORMAT_R32_UINT);
1186 Вызывает TrackResourceBoundAsIB(IndexBuffer)
1187 Вызывает StateCache.SetIndexBuffer(IndexBuffer->Resource, Format, 0)
1188 Вызывает StateCache.SetPrimitiveTopology(GetD3D11PrimitiveType(PrimitiveType))
1189 Вызывает Direct3DDeviceIMContext->DrawIndexedInstancedIndirect(ArgumentBuffer->Resource,ArgumentOffset)
1191 Вызывает EnableUAVOverlap()
```

<a id="sym-1603729"></a>

## FD3D11DynamicRHI::RHIClearMRTImpl

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1194 · function

```
void FD3D11DynamicRHI::RHIClearMRTImpl(const bool * bClearColorArray,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

AST · строки 1194–1241

```
1196 Объявляет — FD3D11BoundRenderTargets BoundRenderTargets(Direct3DDeviceIMContext);
1199 Вызывает check(!bClearColorArray || NumClearColors >= BoundRenderTargets.GetNumActiveTargets())
1202 Если (CurrentDepthTexture)
1204   Объявляет — FExclusiveDepthStencil RequestedAccess;
1206   Вызывает RequestedAccess.SetDepthStencilWrite(bClearDepth, bClearStencil)
1208   Вызывает ensure(RequestedAccess.IsValid(CurrentDSVAccessType))
1211 Объявляет — ID3D11DepthStencilView* DepthStencilView = BoundRenderTargets.GetDepthStencilView();
1213 Если (bClearColorArray && BoundRenderTargets.GetNumActiveTargets() > 0)
1215   Цикл — for (int32 TargetIndex = 0; TargetIndex < BoundRenderTargets.GetNumActiveTargets(); TargetIndex++)
1217     Если (bClearColorArray[TargetIndex])
1219       Объявляет — ID3D11RenderTargetView* RenderTargetView = BoundRenderTargets.GetRenderTargetView(TargetIndex);
1220       Если (RenderTargetView != nullptr)
1222         Вызывает Direct3DDeviceIMContext->ClearRenderTargetView(RenderTargetView, (float*)&ClearColorArray[TargetIndex])
1228 Если ((bClearDepth || bClearStencil) && DepthStencilView)
1230   Объявляет — uint32 ClearFlags = 0;
1231   Если (bClearDepth)
1233     Обновляет ClearFlags операцией |= с D3D11_CLEAR_DEPTH
1235   Если (bClearStencil)
1237     Обновляет ClearFlags операцией |= с D3D11_CLEAR_STENCIL
1239   Вызывает Direct3DDeviceIMContext->ClearDepthStencilView(DepthStencilView,ClearFlags,Depth,Stencil)
```

<a id="sym-1603730"></a>

## FD3D11DynamicRHI::RHIBlockUntilGPUIdle

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1244 · function

```
void FD3D11DynamicRHI::RHIBlockUntilGPUIdle()
```

AST · строки 1244–1268

```
1246 Объявляет — D3D11_QUERY_DESC Desc = {};
1247 Записывает в Desc.Query значение D3D11_QUERY_EVENT
1249 Объявляет — TRefCountPtr<ID3D11Query> Query;
1250 Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateQuery(&Desc, Query.GetInitReference()), Direct3DDevice)
1252 Вызывает Direct3DDeviceIMContext->End(Query.GetReference())
1253 Вызывает Direct3DDeviceIMContext->Flush()
1255 Цикл — for(;;)
1257   Объявляет — BOOL EventComplete = false;
1258   Вызывает Direct3DDeviceIMContext->GetData(Query.GetReference(), &EventComplete, sizeof(EventComplete), 0)
1259   Если (EventComplete)
1261     Выходит из ближайшего цикла или switch — break;
1263   Иначе
1265     Вызывает FPlatformProcess::Sleep(0.005f)
```

<a id="sym-1603731"></a>

## FD3D11DynamicRHI::EnableDepthBoundsTest

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1271 · function

```
void FD3D11DynamicRHI::EnableDepthBoundsTest(bool bEnable,float MinDepth,float MaxDepth)
```

AST · строки 1271–1351

```
1273 Ветка препроцессора — #if PLATFORM_DESKTOP
1274   Если (MinDepth > MaxDepth)
1276     Вызывает UE_LOGF(LogD3D11RHI, Error,"RHIEnableDepthBoundsTest(%i,%f, %f) MinDepth > MaxDepth, cannot set DBT.",bEnable,MinDepth,MaxDepth)
1277     Завершает вызов без значения
1280   Если ( MinDepth < 0.f || MaxDepth > 1.f)
1282     Вызывает UE_LOGF(LogD3D11RHI, Verbose,"RHIEnableDepthBoundsTest(%i,%f, %f) depths out of range, will clamp.",bEnable,MinDepth,MaxDepth)
1285   Записывает в MinDepth значение FMath::Clamp(MinDepth, 0.0f, 1.0f)
1286   Записывает в MaxDepth значение FMath::Clamp(MaxDepth, 0.0f, 1.0f)
1288   Ветка препроцессора — #if WITH_NVAPI
1289     Если (IsRHIDeviceNVIDIA())
1291       Объявляет — auto Result = NvAPI_D3D11_SetDepthBoundsTest( Direct3DDevice, bEnable, MinDepth, MaxDepth );
1292       Если (Result != NVAPI_OK)
1294         Объявляет — static bool bOnce = false;
1295         Если (!bOnce)
1297           Записывает в bOnce значение true
1298           Если (bRenderDoc)
1300             Если (FApp::IsUnattended())
1302               Вызывает UE_LOGF(LogD3D11RHI, Display, "NvAPI is not available under RenderDoc")
1304             Иначе
1306               Вызывает UE_LOGF(LogD3D11RHI, Warning, "NvAPI is not available under RenderDoc")
1309           Иначе
1311             Вызывает UE_LOGF(LogD3D11RHI, Error, "NvAPI_D3D11_SetDepthBoundsTest(%i,%f, %f) returned error code %i. **********PLEASE UPDATE YOUR VIDEO DRIVERS*********", bEnable, MinDepth, MaxDepth, (unsigned int)Result)
1317   Ветка препроцессора — #if WITH_AMD_AGS
1318     Если (IsRHIDeviceAMD())
1320       Объявляет — auto Result = agsDriverExtensionsDX11_SetDepthBounds(AmdAgsContext, Direct3DDeviceIMContext, bEnable, MinDepth, MaxDepth);
1321       Если (Result != AGS_SUCCESS)
1323         Объявляет — static bool bOnce = false;
1324         Если (!bOnce)
1326           Записывает в bOnce значение true
1327           Если (bRenderDoc)
1329             Если (FApp::IsUnattended())
1331               Вызывает UE_LOGF(LogD3D11RHI, Display, "AGS is not available under RenderDoc")
1333             Иначе
1335               Вызывает UE_LOGF(LogD3D11RHI, Warning, "AGS is not available under RenderDoc")
1338           Иначе
1340             Вызывает UE_LOGF(LogD3D11RHI, Error, "agsDriverExtensionsDX11_SetDepthBounds(%i,%f, %f) returned error code %i. **********PLEASE UPDATE YOUR VIDEO DRIVERS*********", bEnable, MinDepth, MaxDepth, (unsigned int)Result)
1348 Записывает в StateCache.bDepthBoundsEnabled значение bEnable
1349 Записывает в StateCache.DepthBoundsMin значение MinDepth
1350 Записывает в StateCache.DepthBoundsMax значение MaxDepth
```

<a id="sym-1603732"></a>

## FD3D11DynamicRHI::RHIGetDefaultContext

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1353 · function

```
IRHICommandContext * FD3D11DynamicRHI::RHIGetDefaultContext()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 1353–1356

```
1355 Возвращает this
```

<a id="sym-1603733"></a>

## FD3D11DynamicRHI::RHIGetCommandContext

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1358 · function

```
IRHIComputeContext * FD3D11DynamicRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

AST · строки 1358–1362

```
1360 Вызывает UE_LOGF(LogRHI, Fatal, "FD3D11DynamicRHI::RHIGetCommandContext should never be called. D3D11 RHI does not implement parallel command list execution.")
1361 Возвращает nullptr
```

<a id="sym-1603734"></a>

## FD3D11PlatformCommandList::~FD3D11PlatformCommandList

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1366 · prototype

```
FD3D11PlatformCommandList::~FD3D11PlatformCommandList()
```

Явное объявление · строки 1366–1366

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1603735"></a>

## FD3D11DynamicRHI::RHIFinalizeContexts

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1369 · function

```
FDynamicRHI::FRHIFinalizeContextsResult FD3D11DynamicRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

AST · строки 1369–1405

```
1371 Вызывает checkf(Args.UploadContext == nullptr, TEXT("D3D11 RHI does not implement upload contexts."))
1373 Вызывает FlushProfilerStats()
1375 Объявляет — FRHIFinalizeContextsResult Result;
1377 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
1379   Вызывает checkf(Pipeline == ERHIPipeline::Graphics || !Args.Contexts[Pipeline], TEXT("Only graphics pipeline contexts are supported in D3D11 RHI."))
1381   Если (IRHIComputeContext* Context = Args.Contexts[Pipeline])
1384     Вызывает check(Context == this)
1386     Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1388       Записывает в Result.CommandLists[Pipeline] значение new FD3D11PlatformCommandList
1394 Цикл — for (int32 Frequency = 0; Frequency < SF_NumStandardFrequencies; ++Frequency)
1396   Записывает в DirtyUniformBuffers[Frequency] значение 0
1398   Цикл — for (int32 BindIndex = 0; BindIndex < MAX_UNIFORM_BUFFERS_PER_SHADER_STAGE; ++BindIndex)
1400     Записывает в BoundUniformBuffers[Frequency][BindIndex] значение nullptr
1404 Возвращает Result
```

<a id="sym-1603736"></a>

## FD3D11DynamicRHI::RHISubmitCommandLists

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1407 · function

```
void FD3D11DynamicRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

AST · строки 1407–1428

```
1410 Вызывает PollQueryResults()
1411 Вызывает FD3D11Sync::PollSyncs()
1413 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1414   Перебор — for (IRHIPlatformCommandList* CmdList : Args.CommandLists)
1416     Объявляет — FD3D11PlatformCommandList* D3DCmdList = static_cast<FD3D11PlatformCommandList*>(CmdList);
1420     Перебор — for (auto const& Allocator : D3DCmdList->BreadcrumbAllocators)
1422       Вызывает Profiler.Current.BreadcrumbAllocators.AddUnique(&Allocator.Get())
1425     Операция — delete D3DCmdList
```

<a id="sym-1603737"></a>

## FD3D11DynamicRHI::EnableUAVOverlap

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1430 · function

```
void FD3D11DynamicRHI::EnableUAVOverlap()
```

AST · строки 1430–1464

```
1436 Если (bUAVOverlapEnabled || !CVarAllowUAVFlushExt.GetValueOnRenderThread())
1438   Завершает вызов без значения
1441 Записывает в bUAVOverlapEnabled значение true
1443 Если (IsRHIDeviceNVIDIA())
1445   Ветка препроцессора — #if WITH_NVAPI
1446     Вызывает NvAPI_D3D11_BeginUAVOverlap(Direct3DDevice)
1449 Иначе
1449   Если (IsRHIDeviceAMD())
1451     Ветка препроцессора — #if WITH_AMD_AGS
1452       Вызывает agsDriverExtensionsDX11_BeginUAVOverlap(AmdAgsContext, Direct3DDeviceIMContext)
1455   Иначе
1455     Если (IsRHIDeviceIntel())
1457       Ветка препроцессора — #if INTEL_EXTENSIONS
1458         Если (bIntelSupportsUAVOverlap)
1460           Вызывает INTC_D3D11_BeginUAVOverlap(IntelExtensionContext)
```

<a id="sym-1603738"></a>

## FD3D11DynamicRHI::DisableUAVOverlap

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1466 · function

```
void FD3D11DynamicRHI::DisableUAVOverlap()
```

AST · строки 1466–1498

```
1470 Если (!bUAVOverlapEnabled)
1472   Завершает вызов без значения
1475 Если (IsRHIDeviceNVIDIA())
1477   Ветка препроцессора — #if WITH_NVAPI
1478     Вызывает NvAPI_D3D11_EndUAVOverlap(Direct3DDevice)
1481 Иначе
1481   Если (IsRHIDeviceAMD())
1483     Ветка препроцессора — #if WITH_AMD_AGS
1484       Вызывает agsDriverExtensionsDX11_EndUAVOverlap(AmdAgsContext, Direct3DDeviceIMContext)
1487   Иначе
1487     Если (IsRHIDeviceIntel())
1489       Ветка препроцессора — #if INTEL_EXTENSIONS
1490         Если (bIntelSupportsUAVOverlap)
1492           Вызывает INTC_D3D11_EndUAVOverlap(IntelExtensionContext)
1497 Записывает в bUAVOverlapEnabled значение false
```

<a id="sym-1603739"></a>

## FD3D11DynamicRHI::RHICreateTransition

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1500 · function

```
void FD3D11DynamicRHI::RHICreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

AST · строки 1500–1516

```
1502 Вызывает checkf(FMath::IsPowerOfTwo(uint32(CreateInfo.SrcPipelines)) && FMath::IsPowerOfTwo(uint32(CreateInfo.DstPipelines)), TEXT("Support for multi-pipe resources is not yet implemented."))
1504 Объявляет — FD3D11TransitionData* Data = new (Transition->GetPrivateData<FD3D11TransitionData>()) FD3D11TransitionData;
1505 Записывает в Data->bUAVBarrier значение false
1508 Перебор — for (const FRHITransitionInfo& Info : CreateInfo.TransitionInfos)
1510   Если (Info.Resource && EnumHasAnyFlags(Info.AccessAfter, ERHIAccess::UAVMask))
1512     Записывает в Data->bUAVBarrier значение true
1513     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1603740"></a>

## FD3D11DynamicRHI::RHIReleaseTransition

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1518 · function

```
void FD3D11DynamicRHI::RHIReleaseTransition(FRHITransition * Transition)
```

AST · строки 1518–1521

```
1520 Вызывает Transition->GetPrivateData<FD3D11TransitionData>()->~FD3D11TransitionData()
```

<a id="sym-1603741"></a>

## FD3D11DynamicRHI::RHIBeginTransitions

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1523 · function

```
void FD3D11DynamicRHI::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 1523–1525

```
1524 Пустое тело функции.
```

<a id="sym-1603742"></a>

## FD3D11DynamicRHI::RHIEndTransitions

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1527 · function

```
void FD3D11DynamicRHI::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 1527–1544

```
1530 Если (!bUAVOverlapEnabled)
1532   Завершает вызов без значения
1535 Перебор — for (const FRHITransition* Transition : Transitions)
1537   Объявляет — const FD3D11TransitionData* Data = Transition->GetPrivateData<FD3D11TransitionData>();
1538   Если (Data->bUAVBarrier)
1540     Вызывает DisableUAVOverlap()
1541     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1603743"></a>

## FD3D11DynamicRHI::RHICreateStagingBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1548 · function

```
FStagingBufferRHIRef FD3D11DynamicRHI::RHICreateStagingBuffer()
```

AST · строки 1548–1551

```
1550 Возвращает new FD3D11StagingBuffer()
```

<a id="sym-1603744"></a>

## FD3D11StagingBuffer::~FD3D11StagingBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1553 · function

```
FD3D11StagingBuffer::~FD3D11StagingBuffer()
```

AST · строки 1553–1559

```
1555 Если (StagedRead)
1557   Вызывает StagedRead.SafeRelease()
```

<a id="sym-1603745"></a>

## FD3D11StagingBuffer::Lock

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1561 · function

```
void * FD3D11StagingBuffer::Lock(uint32 Offset,uint32 NumBytes)
```

AST · строки 1561–1577

```
1563 Вызывает check(!bIsLocked)
1564 Записывает в bIsLocked значение true
1565 Если (StagedRead)
1568   Объявляет — D3D11_MAPPED_SUBRESOURCE MappedSubresource;
1569   Вызывает VERIFYD3D11RESULT(Context->Map(StagedRead, 0, D3D11_MAP_READ, 0, &MappedSubresource))
1571   Возвращает (void*)((uint8*)MappedSubresource.pData + Offset)
1573 Иначе
1575   Возвращает nullptr
```

<a id="sym-1603746"></a>

## FD3D11StagingBuffer::Unlock

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1579 · function

```
void FD3D11StagingBuffer::Unlock()
```

AST · строки 1579–1587

```
1581 Вызывает check(bIsLocked)
1582 Записывает в bIsLocked значение false
1583 Если (StagedRead)
1585   Вызывает Context->Unmap(StagedRead, 0)
```

<a id="sym-1603747"></a>

## FD3D11DynamicRHI::RHICopyToStagingBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1589 · function

```
void FD3D11DynamicRHI::RHICopyToStagingBuffer(FRHIBuffer * SourceBufferRHI,FRHIStagingBuffer * StagingBufferRHI,uint32 Offset,uint32 NumBytes)
```

AST · строки 1589–1630

```
1591 Объявляет — FD3D11Buffer* SourceBuffer = ResourceCast(SourceBufferRHI);
1592 Объявляет — FD3D11StagingBuffer* StagingBuffer = ResourceCast(StagingBufferRHI);
1593 Если (StagingBuffer)
1595   Вызывает ensureMsgf(!StagingBuffer->bIsLocked, TEXT("Attempting to Copy to a locked staging buffer. This may have undefined behavior"))
1596   Если (SourceBuffer)
1598     Если (!StagingBuffer->StagedRead || StagingBuffer->ShadowBufferSize < NumBytes)
1601       Если (StagingBuffer->StagedRead)
1603         Вызывает StagingBuffer->StagedRead.SafeRelease()
1608       Объявляет — D3D11_BUFFER_DESC StagedReadDesc;
1609       Вызывает ZeroMemory(&StagedReadDesc, sizeof(D3D11_BUFFER_DESC))
1610       Записывает в StagedReadDesc.ByteWidth значение NumBytes
1611       Записывает в StagedReadDesc.Usage значение D3D11_USAGE_STAGING
1612       Записывает в StagedReadDesc.BindFlags значение 0
1613       Записывает в StagedReadDesc.CPUAccessFlags значение D3D11_CPU_ACCESS_READ
1614       Записывает в StagedReadDesc.MiscFlags значение 0
1615       Объявляет — TRefCountPtr<ID3D11Buffer> StagingVertexBuffer;
1616       Вызывает VERIFYD3D11RESULT_EX(Direct3DDevice->CreateBuffer(&StagedReadDesc, NULL, StagingBuffer->StagedRead.GetInitReference()), Direct3DDevice)
1617       Записывает в StagingBuffer->ShadowBufferSize значение NumBytes
1618       Записывает в StagingBuffer->Context значение Direct3DDeviceIMContext
1622     Объявляет — D3D11_BOX SourceBox;
1623     Записывает в SourceBox.left значение Offset
1624     Записывает в SourceBox.right значение Offset + NumBytes
1625     Записывает в SourceBox.top значение SourceBox.front = 0
1626     Записывает в SourceBox.bottom значение SourceBox.back = 1
1627     Вызывает Direct3DDeviceIMContext->CopySubresourceRegion(StagingBuffer->StagedRead, 0, 0, 0, 0, SourceBuffer->Resource, 0, &SourceBox)
```

<a id="sym-1603748"></a>

## FD3D11DynamicRHI::RHILockStagingBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1632 · function

```
void * FD3D11DynamicRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBufferRHI,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

AST · строки 1632–1637

```
1634 Вызывает check(StagingBufferRHI)
1635 Объявляет — FD3D11StagingBuffer* StagingBuffer = ResourceCast(StagingBufferRHI);
1636 Возвращает StagingBuffer->Lock(Offset, SizeRHI)
```

<a id="sym-1603749"></a>

## FD3D11DynamicRHI::RHIUnlockStagingBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1639 · function

```
void FD3D11DynamicRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBufferRHI)
```

AST · строки 1639–1643

```
1641 Объявляет — FD3D11StagingBuffer* StagingBuffer = ResourceCast(StagingBufferRHI);
1642 Вызывает StagingBuffer->Unlock()
```

<a id="sym-1603750"></a>

## FD3D11Sync::EnqueueSync

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1648 · function

```
void FD3D11Sync::EnqueueSync(FGraphEventRef Event)
```

AST · строки 1648–1662

```
1650 Объявляет — FD3D11DynamicRHI& RHI = FD3D11DynamicRHI::Get();
1653 Объявляет — D3D11_QUERY_DESC Desc{};
1654 Записывает в Desc.Query значение D3D11_QUERY_EVENT
1656 Объявляет — TRefCountPtr<ID3D11Query> Query;
1657 Вызывает VERIFYD3D11RESULT(RHI.GetDevice()->CreateQuery(&Desc, Query.GetInitReference()))
1658 Вызывает RHI.GetDeviceContext()->End(Query)
1661 Вызывает ActiveSyncs.Enqueue(FD3D11Sync(MoveTemp(Event), MoveTemp(Query)))
```

<a id="sym-1603751"></a>

## FD3D11Sync::PollSyncsUntil

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1664 · function

```
void FD3D11Sync::PollSyncsUntil(FGraphEvent * Target)
```

AST · строки 1664–1708

```
1666 Объявляет — FD3D11DynamicRHI& RHI = FD3D11DynamicRHI::Get();
1670 Объявляет — UINT const Flags = Target ? 0 : D3D11_ASYNC_GETDATA_DONOTFLUSH;
1672 Цикл с условием — while (FD3D11Sync* Sync = ActiveSyncs.Peek())
1674   Операция — Retry: BOOL Value = 0;
1676   Объявляет — HRESULT Result = RHI.GetDeviceContext()->GetData(Sync->Query, &Value, sizeof(Value), Flags);
1678   Если (Result == S_FALSE || (Result == S_OK && !Value))
1681     Если (Target)
1684       Переходит к метке — goto Retry;
1686     Иначе
1688       Завершает вызов без значения
1692   Вызывает VERIFYD3D11RESULT(Result)
1694   Объявляет — bool bFoundTarget = Sync->Event == Target;
1697   Вызывает Sync->Event->DispatchSubsequents()
1698   Вызывает ActiveSyncs.Dequeue()
1700   Если (bFoundTarget)
1703     Завершает вызов без значения
1707 Вызывает UE_CLOGF(Target, LogD3D11RHI, Fatal, "FD3D11Sync::PollSyncsUntil - Attempt to poll for a specific fence (0x%p), but it was not found in the queue.", Target)
```

<a id="sym-1603752"></a>

## FD3D11GPUFence::FD3D11GPUFence

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1710 · function

```
FD3D11GPUFence::FD3D11GPUFence(FName InName)
```

AST · строки 1710–1713

```
1711 Инициализирует — : FRHIGPUFence(InName)
1712 Пустое тело функции.
```

<a id="sym-1603753"></a>

## FD3D11GPUFence::Clear

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1715 · function

```
void FD3D11GPUFence::Clear()
```

Выполняет присваивание Event из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1715–1718

```
1717 Записывает в Event значение nullptr
```

<a id="sym-1603754"></a>

## FD3D11GPUFence::Poll

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1720 · function

```
bool FD3D11GPUFence::Poll() const
```

AST · строки 1720–1723

```
1722 Возвращает Event && Event->IsComplete()
```

<a id="sym-1603755"></a>

## FD3D11GPUFence::Wait

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1725 · function

```
void FD3D11GPUFence::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

AST · строки 1725–1747

```
1727 Если (Event && !Event->IsComplete())
1736   Вызывает RHICmdList.EnqueueLambda([Event = Event](FRHICommandListImmediate&) { if (!Event->IsComplete()) { FD3D11Sync::PollSyncsUntil(Event); } })
1743   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
1745   Вызывает Event->Wait()
```

<a id="sym-1603756"></a>

## FD3D11GPUFence::Wait::__anon4115464b0202

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1737 · function

```
FD3D11GPUFence::Wait::__anon4115464b0202(FRHICommandListImmediate&)
```

Лямбда AST · строки 1737–1742

```
1736 Захват лямбды — [Event = Event]
1738 Если (!Event->IsComplete())
1740   Вызывает FD3D11Sync::PollSyncsUntil(Event)
```

<a id="sym-1603757"></a>

## FD3D11GPUFence::WriteGPUFence_TopOfPipe

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1749 · function

```
void FD3D11GPUFence::WriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList)
```

AST · строки 1749–1757

```
1751 Записывает в Event значение FGraphEvent::CreateGraphEvent()
1753 Вызывает RHICmdList.EnqueueLambda([Event = Event](FRHICommandListBase&) mutable { FD3D11Sync::EnqueueSync(Event); })
```

<a id="sym-1603758"></a>

## FD3D11GPUFence::WriteGPUFence_TopOfPipe::__anon4115464b0302

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1754 · function

```
FD3D11GPUFence::WriteGPUFence_TopOfPipe::__anon4115464b0302(FRHICommandListBase&)
```

Лямбда AST · строки 1754–1756

```
1753 Захват лямбды — [Event = Event]
1755 Вызывает FD3D11Sync::EnqueueSync(Event)
```

<a id="sym-1603759"></a>

## FD3D11DynamicRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1759 · function

```
void FD3D11DynamicRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * FenceRHI)
```

AST · строки 1759–1762

```
1761 Вызывает ResourceCast(FenceRHI)->WriteGPUFence_TopOfPipe(RHICmdList)
```

<a id="sym-1603760"></a>

## FD3D11DynamicRHI::RHIWriteGPUFence

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1764 · function

```
void FD3D11DynamicRHI::RHIWriteGPUFence(FRHIGPUFence * FenceRHI)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1764–1767

```
1766 Вызывает checkNoEntry()
```

<a id="sym-1603761"></a>

## FD3D11DynamicRHI::RHICreateGPUFence

Source/Runtime/Windows/D3D11RHI/Private/D3D11Commands.cpp, строка 1769 · function

```
FGPUFenceRHIRef FD3D11DynamicRHI::RHICreateGPUFence(const FName & Name)
```

AST · строки 1769–1772

```
1771 Возвращает new FD3D11GPUFence(Name)
```

<a id="sym-1603762"></a>

## FD3D11ConstantBuffer::FD3D11ConstantBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11ConstantBuffer.cpp, строка 11 · function

```
FD3D11ConstantBuffer::FD3D11ConstantBuffer(FD3D11DynamicRHI * InD3DRHI)
```

AST · строки 11–15

```
12 Инициализирует — : D3DRHI(InD3DRHI)
14 Вызывает InitResource(FRHICommandListImmediate::Get())
```

<a id="sym-1603763"></a>

## FD3D11ConstantBuffer::~FD3D11ConstantBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11ConstantBuffer.cpp, строка 17 · function

```
FD3D11ConstantBuffer::~FD3D11ConstantBuffer()
```

Передаёт управление ReleaseResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает ReleaseResource()
```

<a id="sym-1603764"></a>

## FD3D11ConstantBuffer::InitRHI

Source/Runtime/Windows/D3D11RHI/Private/D3D11ConstantBuffer.cpp, строка 25 · function

```
void FD3D11ConstantBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 25–31

```
29 Записывает в ShadowData значение (uint8*)FMemory::Malloc(GetMaxSize(), 16)
30 Вызывает FMemory::Memzero(ShadowData, GetMaxSize())
```

<a id="sym-1603765"></a>

## FD3D11ConstantBuffer::ReleaseRHI

Source/Runtime/Windows/D3D11RHI/Private/D3D11ConstantBuffer.cpp, строка 33 · function

```
void FD3D11ConstantBuffer::ReleaseRHI()
```

AST · строки 33–39

```
35 Если (ShadowData)
37   Вызывает FMemory::Free(ShadowData)
```

<a id="sym-1603766"></a>

## D3D11RHI_ShouldAllowAsyncResourceCreation

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 21 · function

```
bool D3D11RHI_ShouldAllowAsyncResourceCreation()
```

AST · строки 21–25

```
23 Объявляет — static bool bAllowAsyncResourceCreation = !FParse::Param(FCommandLine::Get(),TEXT("nod3dasync"));
24 Возвращает bAllowAsyncResourceCreation
```

<a id="sym-1603767"></a>

## IMPLEMENT_MODULE

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(FD3D11DynamicRHIModule,D3D11RHI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1603768"></a>

## FD3D11DynamicRHI::FD3D11DynamicRHI

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 46 · function

```
FD3D11DynamicRHI::FD3D11DynamicRHI(IDXGIFactory1 * InDXGIFactory1,D3D_FEATURE_LEVEL InFeatureLevel,const FD3D11Adapter & InAdapter)
```

AST · строки 46–241

```
47 Инициализирует — : DXGIFactory1(InDXGIFactory1) , FeatureLevel(InFeatureLevel) , AmdAgsContext(NULL) #if INTEL_EXTENSIONS , IntelExtensionContext(nullptr) , bIntelSupportsUAVOverlap(false) #endif , bCurrentDepthStencilStateIsReadOnly(false) , CurrentDepthTexture(NULL) , NumSimultaneousRenderTargets(0) , NumUAVs(0) , CurrentDSVAccessType(FExclusiveDepthStencil::DepthWrite_StencilWrite) , bDiscardSharedConstants(false) , Adapter(InAdapter)
63 Вызывает check(Adapter.IsValid())
64 Вызывает check(IsInGameThread())
65 Вызывает check(!GIsThreadedRendering)
69 Записывает в ZeroBufferSize значение FMath::Max(CVarD3D11ZeroBufferSizeInMB.GetValueOnAnyThread(), 0) * (1 << 20)
70 Записывает в ZeroBuffer значение FMemory::Malloc(ZeroBufferSize)
71 Вызывает FMemory::Memzero(ZeroBuffer,ZeroBufferSize)
73 Записывает в GPoolSizeVRAMPercentage значение 0
74 Записывает в GTexturePoolSize значение 0
75 Вызывает GConfig->GetInt( TEXT( "TextureStreaming" ), TEXT( "PoolSizeVRAMPercentage" ), GPoolSizeVRAMPercentage, GEngineIni )
78 Вызывает check(FeatureLevel >= D3D_FEATURE_LEVEL_11_0)
81 Объявляет — TRefCountPtr<IDXGIFactory5> Factory5;
82 Объявляет — HRESULT HResult = DXGIFactory1->QueryInterface(IID_PPV_ARGS(Factory5.GetInitReference()));
83 Если (SUCCEEDED(HResult))
85   Записывает в bDXGISupportsHDR значение true
87 Иначе
89   Записывает в bDXGISupportsHDR значение false
93 Записывает в GPixelFormats[ PF_Unknown ].PlatformFormat значение DXGI_FORMAT_UNKNOWN
94 Записывает в GPixelFormats[ PF_A32B32G32R32F ].PlatformFormat значение DXGI_FORMAT_R32G32B32A32_FLOAT
95 Записывает в GPixelFormats[ PF_B8G8R8A8 ].PlatformFormat значение DXGI_FORMAT_B8G8R8A8_TYPELESS
96 Записывает в GPixelFormats[ PF_G8 ].PlatformFormat значение DXGI_FORMAT_R8_UNORM
97 Записывает в GPixelFormats[ PF_G16 ].PlatformFormat значение DXGI_FORMAT_R16_UNORM
98 Записывает в GPixelFormats[ PF_DXT1 ].PlatformFormat значение DXGI_FORMAT_BC1_TYPELESS
99 Записывает в GPixelFormats[ PF_DXT3 ].PlatformFormat значение DXGI_FORMAT_BC2_TYPELESS
100 Записывает в GPixelFormats[ PF_DXT5 ].PlatformFormat значение DXGI_FORMAT_BC3_TYPELESS
101 Записывает в GPixelFormats[ PF_BC4 ].PlatformFormat значение DXGI_FORMAT_BC4_UNORM
102 Записывает в GPixelFormats[ PF_UYVY ].PlatformFormat значение DXGI_FORMAT_UNKNOWN
103 Если (CVarD3D11UseD24.GetValueOnAnyThread())
105   Записывает в GPixelFormats[PF_DepthStencil].PlatformFormat значение DXGI_FORMAT_R24G8_TYPELESS
106   Записывает в GPixelFormats[PF_DepthStencil].BlockBytes значение 4
107   Записывает в GPixelFormats[PF_DepthStencil].bIs24BitUnormDepthStencil значение true
108   Записывает в GPixelFormats[PF_X24_G8].PlatformFormat значение DXGI_FORMAT_X24_TYPELESS_G8_UINT
109   Записывает в GPixelFormats[PF_X24_G8].BlockBytes значение 4
111 Иначе
113   Записывает в GPixelFormats[PF_DepthStencil].PlatformFormat значение DXGI_FORMAT_R32G8X24_TYPELESS
114   Записывает в GPixelFormats[PF_DepthStencil].BlockBytes значение 5
115   Записывает в GPixelFormats[PF_DepthStencil].bIs24BitUnormDepthStencil значение false
116   Записывает в GPixelFormats[PF_X24_G8].PlatformFormat значение DXGI_FORMAT_X32_TYPELESS_G8X24_UINT
117   Записывает в GPixelFormats[PF_X24_G8].BlockBytes значение 5
119 Записывает в GPixelFormats[ PF_DepthStencil ].Supported значение true
120 Записывает в GPixelFormats[ PF_X24_G8 ].Supported значение true
121 Записывает в GPixelFormats[ PF_ShadowDepth ].PlatformFormat значение DXGI_FORMAT_R16_TYPELESS
122 Записывает в GPixelFormats[ PF_ShadowDepth ].BlockBytes значение 2
123 Записывает в GPixelFormats[ PF_ShadowDepth ].Supported значение true
124 Записывает в GPixelFormats[ PF_R32_FLOAT ].PlatformFormat значение DXGI_FORMAT_R32_FLOAT
125 Записывает в GPixelFormats[ PF_G16R16 ].PlatformFormat значение DXGI_FORMAT_R16G16_UNORM
126 Записывает в GPixelFormats[ PF_G16R16F ].PlatformFormat значение DXGI_FORMAT_R16G16_FLOAT
127 Записывает в GPixelFormats[ PF_G16R16F_FILTER].PlatformFormat значение DXGI_FORMAT_R16G16_FLOAT
128 Записывает в GPixelFormats[ PF_G32R32F ].PlatformFormat значение DXGI_FORMAT_R32G32_FLOAT
129 Записывает в GPixelFormats[ PF_A2B10G10R10 ].PlatformFormat значение DXGI_FORMAT_R10G10B10A2_UNORM
130 Записывает в GPixelFormats[ PF_A16B16G16R16 ].PlatformFormat значение DXGI_FORMAT_R16G16B16A16_UNORM
131 Записывает в GPixelFormats[ PF_D24 ].PlatformFormat значение DXGI_FORMAT_R24G8_TYPELESS
132 Записывает в GPixelFormats[ PF_R16F ].PlatformFormat значение DXGI_FORMAT_R16_FLOAT
133 Записывает в GPixelFormats[ PF_R16F_FILTER ].PlatformFormat значение DXGI_FORMAT_R16_FLOAT
135 Записывает в GPixelFormats[ PF_FloatRGB ].PlatformFormat значение DXGI_FORMAT_R11G11B10_FLOAT
136 Записывает в GPixelFormats[ PF_FloatRGB ].BlockBytes значение 4
137 Записывает в GPixelFormats[ PF_FloatRGBA ].PlatformFormat значение DXGI_FORMAT_R16G16B16A16_FLOAT
138 Записывает в GPixelFormats[ PF_FloatRGBA ].BlockBytes значение 8
140 Записывает в GPixelFormats[ PF_FloatR11G11B10].PlatformFormat значение DXGI_FORMAT_R11G11B10_FLOAT
141 Записывает в GPixelFormats[ PF_FloatR11G11B10].BlockBytes значение 4
142 Записывает в GPixelFormats[ PF_FloatR11G11B10].Supported значение true
144 Записывает в GPixelFormats[ PF_V8U8 ].PlatformFormat значение DXGI_FORMAT_R8G8_SNORM
145 Записывает в GPixelFormats[ PF_BC5 ].PlatformFormat значение DXGI_FORMAT_BC5_UNORM
146 Записывает в GPixelFormats[ PF_A1 ].PlatformFormat значение DXGI_FORMAT_R1_UNORM
147 Записывает в GPixelFormats[ PF_A8 ].PlatformFormat значение DXGI_FORMAT_A8_UNORM
148 Записывает в GPixelFormats[ PF_R32_UINT ].PlatformFormat значение DXGI_FORMAT_R32_UINT
149 Записывает в GPixelFormats[ PF_R32_SINT ].PlatformFormat значение DXGI_FORMAT_R32_SINT
151 Записывает в GPixelFormats[ PF_R16_UINT ].PlatformFormat значение DXGI_FORMAT_R16_UINT
152 Записывает в GPixelFormats[ PF_R16_SINT ].PlatformFormat значение DXGI_FORMAT_R16_SINT
153 Записывает в GPixelFormats[ PF_R16G16B16A16_UINT].PlatformFormat значение DXGI_FORMAT_R16G16B16A16_UINT
154 Записывает в GPixelFormats[ PF_R16G16B16A16_SINT].PlatformFormat значение DXGI_FORMAT_R16G16B16A16_SINT
156 Записывает в GPixelFormats[ PF_R5G6B5_UNORM ].PlatformFormat значение DXGI_FORMAT_B5G6R5_UNORM
157 Записывает в GPixelFormats[ PF_R5G6B5_UNORM ].Supported значение true
158 Записывает в GPixelFormats[ PF_B5G5R5A1_UNORM].PlatformFormat значение DXGI_FORMAT_B5G5R5A1_UNORM
159 Записывает в GPixelFormats[ PF_B5G5R5A1_UNORM].Supported значение true
160 Записывает в GPixelFormats[ PF_R8G8B8A8 ].PlatformFormat значение DXGI_FORMAT_R8G8B8A8_TYPELESS
161 Записывает в GPixelFormats[ PF_R8G8B8A8_UINT ].PlatformFormat значение DXGI_FORMAT_R8G8B8A8_UINT
162 Записывает в GPixelFormats[ PF_R8G8B8A8_SNORM].PlatformFormat значение DXGI_FORMAT_R8G8B8A8_SNORM
163 Записывает в GPixelFormats[ PF_R8G8 ].PlatformFormat значение DXGI_FORMAT_R8G8_UNORM
164 Записывает в GPixelFormats[ PF_R32G32B32A32_UINT].PlatformFormat значение DXGI_FORMAT_R32G32B32A32_UINT
165 Записывает в GPixelFormats[ PF_R16G16_UINT ].PlatformFormat значение DXGI_FORMAT_R16G16_UINT
166 Записывает в GPixelFormats[ PF_R16G16_SINT ].PlatformFormat значение DXGI_FORMAT_R16G16_SINT
167 Записывает в GPixelFormats[ PF_R32G32_UINT ].PlatformFormat значение DXGI_FORMAT_R32G32_UINT
169 Записывает в GPixelFormats[ PF_BC6H ].PlatformFormat значение DXGI_FORMAT_BC6H_UF16
170 Записывает в GPixelFormats[ PF_BC7 ].PlatformFormat значение DXGI_FORMAT_BC7_TYPELESS
171 Записывает в GPixelFormats[ PF_R8_UINT ].PlatformFormat значение DXGI_FORMAT_R8_UINT
172 Записывает в GPixelFormats[ PF_R8 ].PlatformFormat значение DXGI_FORMAT_R8_UNORM
174 Записывает в GPixelFormats[PF_R16G16B16A16_UNORM].PlatformFormat значение DXGI_FORMAT_R16G16B16A16_UNORM
175 Записывает в GPixelFormats[PF_R16G16B16A16_SNORM].PlatformFormat значение DXGI_FORMAT_R16G16B16A16_SNORM
177 Записывает в GPixelFormats[PF_NV12 ].PlatformFormat значение DXGI_FORMAT_NV12
178 Записывает в GPixelFormats[PF_NV12 ].Supported значение true
180 Записывает в GPixelFormats[PF_G16R16_SNORM ].PlatformFormat значение DXGI_FORMAT_R16G16_SNORM
181 Записывает в GPixelFormats[PF_R8G8_UINT ].PlatformFormat значение DXGI_FORMAT_R8G8_UINT
182 Записывает в GPixelFormats[PF_R32G32B32_UINT ].PlatformFormat значение DXGI_FORMAT_R32G32B32_UINT
183 Записывает в GPixelFormats[PF_R32G32B32_SINT ].PlatformFormat значение DXGI_FORMAT_R32G32B32_SINT
184 Записывает в GPixelFormats[PF_R32G32B32F ].PlatformFormat значение DXGI_FORMAT_R32G32B32_FLOAT
185 Записывает в GPixelFormats[PF_R8_SINT ].PlatformFormat значение DXGI_FORMAT_R8_SINT
187 Записывает в GPixelFormats[PF_P010 ].PlatformFormat значение DXGI_FORMAT_P010
188 Записывает в GPixelFormats[PF_P010 ].Supported значение true
190 Записывает в GSupportsSeparateRenderTargetBlendState значение true
191 Записывает в GMaxTextureDimensions значение D3D11_REQ_TEXTURE2D_U_OR_V_DIMENSION
192 Записывает в GMaxCubeTextureDimensions значение D3D11_REQ_TEXTURECUBE_DIMENSION
193 Записывает в GMaxTextureArrayLayers значение D3D11_REQ_TEXTURE2D_ARRAY_AXIS_DIMENSION
194 Записывает в GRHIMaxConstantBufferByteSize значение MAX_GLOBAL_CONSTANT_BUFFER_BYTE_SIZE
195 Записывает в GRHISupportsMSAADepthSampleAccess значение true
196 Записывает в GRHISupportsRHIThread значение true
198 Записывает в GMaxTextureMipCount значение FMath::CeilLogTwo( GMaxTextureDimensions ) + 1
199 Записывает в GMaxTextureMipCount значение FMath::Min<int32>( MAX_TEXTURE_MIP_COUNT, GMaxTextureMipCount )
200 Записывает в GMaxShadowDepthBufferSizeX значение GMaxTextureDimensions
201 Записывает в GMaxShadowDepthBufferSizeY значение GMaxTextureDimensions
202 Записывает в GSupportsTimestampRenderQueries значение true
204 Записывает в GRHIMaxDispatchThreadGroupsPerDimension.X значение D3D11_CS_DISPATCH_MAX_THREAD_GROUPS_PER_DIMENSION
205 Записывает в GRHIMaxDispatchThreadGroupsPerDimension.Y значение D3D11_CS_DISPATCH_MAX_THREAD_GROUPS_PER_DIMENSION
206 Записывает в GRHIMaxDispatchThreadGroupsPerDimension.Z значение D3D11_CS_DISPATCH_MAX_THREAD_GROUPS_PER_DIMENSION
210 Записывает в GRHIGlobals.SupportsVertexShaderUAVs значение true
212 Записывает в GRHIGlobals.NeedsShaderUnbinds значение true
214 Записывает в GRHITransitionPrivateData_SizeInBytes значение sizeof(FD3D11TransitionData)
215 Записывает в GRHITransitionPrivateData_AlignInBytes значение alignof(FD3D11TransitionData)
217 Записывает в GRHIGlobals.MaxViewSizeBytesForNonTypedBuffer значение 1 << 27
218 Записывает в GRHIGlobals.MaxViewDimensionForTypedBuffer значение 1 << 27
221 Записывает в GRHIGlobals.PreferredPreviewShaderCodeFormat значение TEXT("DXBC")
224 Вызывает InitConstantBuffers()
226 Цикл — for (int32 Frequency = 0; Frequency < SF_NumStandardFrequencies; ++Frequency)
228   Записывает в DirtyUniformBuffers[Frequency] значение 0
230   Цикл — for (int32 BindIndex = 0; BindIndex < MAX_UNIFORM_BUFFERS_PER_SHADER_STAGE; ++BindIndex)
232     Записывает в BoundUniformBuffers[Frequency][BindIndex] значение nullptr
236 Вызывает StaticUniformBuffers.AddZeroed(FUniformBufferStaticSlotRegistry::Get().GetSlotCount())
238 Ветка препроцессора — #if PLATFORM_WINDOWS
239   Вызывает InitializeDeviceAgnosticVendorAPI()
```

<a id="sym-1603769"></a>

## FD3D11DynamicRHI::~FD3D11DynamicRHI

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 243 · function

```
FD3D11DynamicRHI::~FD3D11DynamicRHI()
```

AST · строки 243–251

```
246 Ветка препроцессора — #if WITH_DX_PERF
```

<a id="sym-1603770"></a>

## FD3D11DynamicRHI::Shutdown

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 253 · function

```
void FD3D11DynamicRHI::Shutdown()
```

AST · строки 253–265

```
255 Вызывает UE_LOGF(LogD3D11RHI, Log, "Shutdown")
256 Вызывает check(IsInGameThread() && IsInRenderingThread())
259 Вызывает CleanupD3DDevice()
262 Вызывает FMemory::Free(ZeroBuffer)
263 Записывает в ZeroBuffer значение NULL
264 Записывает в ZeroBufferSize значение 0
```

<a id="sym-1603771"></a>

## FD3D11DynamicRHI::RHIBeginBreadcrumbGPU

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 268 · function

```
void FD3D11DynamicRHI::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 268–297

```
270 Ветка препроцессора — #if NV_AFTERMATH
271   Вызывает UE::RHICore::Nvidia::Aftermath::D3D11::BeginBreadcrumb(AftermathHandle, Breadcrumb)
275 Если (ShouldEmitBreadcrumbs())
277   Объявляет — const TCHAR* NameStr = nullptr;
278   Объявляет — FRHIBreadcrumb::FBuffer Buffer;
279   Объявляет — auto GetNameStr = [&]() { if (!NameStr) { NameStr = Breadcrumb->GetTCHAR(Buffer); } return NameStr; };
288   Ветка препроцессора — #if WITH_DX_PERF
289     Вызывает Direct3DDeviceIMAnnotation->BeginEvent(GetNameStr())
293 Вызывает FlushProfilerStats()
295 Объявляет — auto& Event = EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginBreadcrumb>(Breadcrumb);
296 Вызывает InsertProfilerTimestamp(&Event.GPUTimestampTOP, false)
```

<a id="sym-1603772"></a>

## FD3D11DynamicRHI::RHIBeginBreadcrumbGPU::__anonae79ad690102

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 280 · function

```
FD3D11DynamicRHI::RHIBeginBreadcrumbGPU::__anonae79ad690102()
```

Лямбда AST · строки 280–286

```
279 Захват лямбды — [&]
281 Если (!NameStr)
283   Записывает в NameStr значение Breadcrumb->GetTCHAR(Buffer)
285 Возвращает NameStr
```

<a id="sym-1603773"></a>

## FD3D11DynamicRHI::RHIEndBreadcrumbGPU

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 299 · function

```
void FD3D11DynamicRHI::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 299–317

```
301 Вызывает FlushProfilerStats()
303 Объявляет — auto& Event = EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndBreadcrumb>(Breadcrumb);
304 Вызывает InsertProfilerTimestamp(&Event.GPUTimestampBOP, false)
307 Если (ShouldEmitBreadcrumbs())
309   Ветка препроцессора — #if WITH_DX_PERF
310     Вызывает Direct3DDeviceIMAnnotation->EndEvent()
314 Ветка препроцессора — #if NV_AFTERMATH
315   Вызывает UE::RHICore::Nvidia::Aftermath::D3D11::EndBreadcrumb(AftermathHandle, Breadcrumb)
```

<a id="sym-1603774"></a>

## FD3D11DynamicRHI::RHIGetSupportedResolution

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 326 · function

```
void FD3D11DynamicRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

AST · строки 326–392

```
328 Объявляет — uint32 InitializedMode = false;
329 Объявляет — DXGI_MODE_DESC BestMode;
330 Записывает в BestMode.Width значение 0
331 Записывает в BestMode.Height значение 0
334 Объявляет — HRESULT HResult = S_OK;
338 Цикл — for(uint32 o = 0;o < 1; o++)
340   Объявляет — TRefCountPtr<IDXGIOutput> Output;
341   Записывает в HResult значение Adapter.DXGIAdapter->EnumOutputs(o, Output.GetInitReference())
342   Если (DXGI_ERROR_NOT_FOUND == HResult)
344     Выходит из ближайшего цикла или switch — break;
346   Если (FAILED(HResult))
348     Завершает вызов без значения
353   Объявляет — DXGI_FORMAT Format = DXGI_FORMAT_R8G8B8A8_UNORM;
354   Объявляет — uint32 NumModes = 0;
355   Записывает в HResult значение Output->GetDisplayModeList(Format,0,&NumModes,NULL)
356   Если (HResult == DXGI_ERROR_NOT_FOUND)
358     Завершает вызов без значения
360   Иначе
360     Если (HResult == DXGI_ERROR_NOT_CURRENTLY_AVAILABLE)
362       Вызывает UE_LOGF(LogD3D11RHI, Fatal, "This application cannot be run over a remote desktop configuration" )
365       Завершает вызов без значения
367   Объявляет — DXGI_MODE_DESC* ModeList = new DXGI_MODE_DESC[ NumModes ];
368   Вызывает VERIFYD3D11RESULT(Output->GetDisplayModeList(Format,0,&NumModes,ModeList))
370   Цикл — for(uint32 m = 0;m < NumModes;m++)
375     Вызывает CA_SUPPRESS( 6385 )
376     Объявляет — bool IsEqualOrBetterWidth = FMath::Abs((int32)ModeList[m].Width - (int32)Width) <= FMath::Abs((int32)BestMode.Width - (int32)Width);
377     Объявляет — bool IsEqualOrBetterHeight = FMath::Abs((int32)ModeList[m].Height - (int32)Height) <= FMath::Abs((int32)BestMode.Height - (int32)Height);
378     Если (!InitializedMode || (IsEqualOrBetterWidth && IsEqualOrBetterHeight))
380       Записывает в BestMode значение ModeList[m]
381       Записывает в InitializedMode значение true
385   Операция — delete[] ModeList
389 Вызывает check(InitializedMode)
390 Записывает в Width значение BestMode.Width
391 Записывает в Height значение BestMode.Height
```

<a id="sym-1603775"></a>

## FD3D11DynamicRHI::GetBestSupportedMSAASetting

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 394 · function

```
void FD3D11DynamicRHI::GetBestSupportedMSAASetting(DXGI_FORMAT PlatformFormat,uint32 MSAACount,uint32 & OutBestMSAACount,uint32 & OutMSAAQualityLevels)
```

AST · строки 394–407

```
397 Цикл — for(uint32 IndexCount = MSAACount;IndexCount > 0;IndexCount--)
399   Объявляет — uint32 NumMultiSampleQualities = 0;
400   Если ( SUCCEEDED(Direct3DDevice->CheckMultisampleQualityLevels(PlatformFormat,IndexCount,&NumMultiSampleQualities)) && NumMultiSampleQualities > 0 )
402     Записывает в OutBestMSAACount значение IndexCount
403     Записывает в OutMSAAQualityLevels значение NumMultiSampleQualities
404     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1603776"></a>

## FD3D11DynamicRHI::GetMaxMSAAQuality

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 409 · function

```
uint32 FD3D11DynamicRHI::GetMaxMSAAQuality(uint32 SampleCount)
```

AST · строки 409–420

```
411 Если (SampleCount <= DX_MAX_MSAA_COUNT)
415   Возвращает 0
419 Возвращает 0xffffffff
```

<a id="sym-1603777"></a>

## GetFormatSupport

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 428 · function

```
FFormatSupport GetFormatSupport(FD3D11Device * InDevice,DXGI_FORMAT InFormat)
```

AST · строки 428–455

```
430 Объявляет — FFormatSupport Result{};
433 Объявляет — D3D11_FEATURE_DATA_FORMAT_SUPPORT FormatSupport{};
434 Записывает в FormatSupport.InFormat значение InFormat
436 Объявляет — HRESULT SupportHR = InDevice->CheckFeatureSupport(D3D11_FEATURE_FORMAT_SUPPORT, &FormatSupport, sizeof(FormatSupport));
437 Если (SUCCEEDED(SupportHR))
439   Записывает в Result.FormatSupport значение (D3D11_FORMAT_SUPPORT)FormatSupport.OutFormatSupport
444 Объявляет — D3D11_FEATURE_DATA_FORMAT_SUPPORT2 FormatSupport2{};
445 Записывает в FormatSupport2.InFormat значение InFormat
447 Объявляет — HRESULT Support2HR = InDevice->CheckFeatureSupport(D3D11_FEATURE_FORMAT_SUPPORT2, &FormatSupport2, sizeof(FormatSupport2));
448 Если (SUCCEEDED(Support2HR))
450   Записывает в Result.FormatSupport2 значение (D3D11_FORMAT_SUPPORT2)FormatSupport2.OutFormatSupport2
454 Возвращает Result
```

<a id="sym-1603778"></a>

## FD3D11DynamicRHI::SetupAfterDeviceCreation

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 457 · function

```
void FD3D11DynamicRHI::SetupAfterDeviceCreation()
```

AST · строки 457–591

```
459 Цикл — for (uint32 FormatIndex = PF_Unknown; FormatIndex < PF_MAX; FormatIndex++)
461   Объявляет — FPixelFormatInfo& PixelFormatInfo = GPixelFormats[FormatIndex];
462   Объявляет — const DXGI_FORMAT PlatformFormat = static_cast<DXGI_FORMAT>(PixelFormatInfo.PlatformFormat);
463   Объявляет — const DXGI_FORMAT UAVFormat = UE::DXGIUtilities::FindUnorderedAccessFormat(PlatformFormat);
465   Объявляет — EPixelFormatCapabilities Capabilities = EPixelFormatCapabilities::None;
467   Если (PlatformFormat != DXGI_FORMAT_UNKNOWN)
469     Объявляет — const FFormatSupport FormatSupport = GetFormatSupport(Direct3DDevice, PlatformFormat);
470     Объявляет — const FFormatSupport SRVFormatSupport = GetFormatSupport(Direct3DDevice, UE::DXGIUtilities::FindShaderResourceFormat(PlatformFormat, false));
471     Объявляет — const FFormatSupport UAVFormatSupport = GetFormatSupport(Direct3DDevice, UE::DXGIUtilities::FindUnorderedAccessFormat(PlatformFormat));
472     Объявляет — const FFormatSupport RTVFormatSupport = GetFormatSupport(Direct3DDevice, UE::DXGIUtilities::FindShaderResourceFormat(PlatformFormat, false));
473     Объявляет — const FFormatSupport DSVFormatSupport = GetFormatSupport(Direct3DDevice, UE::DXGIUtilities::FindDepthStencilFormat(PlatformFormat));
475     Объявляет — auto ConvertCap1 = [&Capabilities](const FFormatSupport& InSupport, EPixelFormatCapabilities UnrealCap, D3D11_FORMAT_SUPPORT InFlag) { if (EnumHasAllFlags(InSupport.FormatSupport, InFlag)) { EnumAddFlags(Capabilities, UnrealCap); } };
482     Объявляет — auto ConvertCap2 = [&Capabilities](const FFormatSupport& InSupport, EPixelFormatCapabilities UnrealCap, D3D11_FORMAT_SUPPORT2 InFlag) { if (EnumHasAllFlags(InSupport.FormatSupport2, InFlag)) { EnumAddFlags(Capabilities, UnrealCap); } };
490     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::Texture1D, D3D11_FORMAT_SUPPORT_TEXTURE1D)
491     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::Texture2D, D3D11_FORMAT_SUPPORT_TEXTURE2D)
492     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::Texture3D, D3D11_FORMAT_SUPPORT_TEXTURE3D)
493     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::TextureCube, D3D11_FORMAT_SUPPORT_TEXTURECUBE)
494     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::Buffer, D3D11_FORMAT_SUPPORT_BUFFER)
495     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::VertexBuffer, D3D11_FORMAT_SUPPORT_IA_VERTEX_BUFFER)
496     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::IndexBuffer, D3D11_FORMAT_SUPPORT_IA_INDEX_BUFFER)
498     Если (EnumHasAnyFlags(Capabilities, EPixelFormatCapabilities::AnyTexture))
500       Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::RenderTarget, D3D11_FORMAT_SUPPORT_RENDER_TARGET)
501       Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::DepthStencil, D3D11_FORMAT_SUPPORT_DEPTH_STENCIL)
502       Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::TextureMipmaps, D3D11_FORMAT_SUPPORT_MIP)
503       Вызывает ConvertCap1(SRVFormatSupport, EPixelFormatCapabilities::TextureLoad, D3D11_FORMAT_SUPPORT_SHADER_LOAD)
504       Вызывает ConvertCap1(SRVFormatSupport, EPixelFormatCapabilities::TextureSample | EPixelFormatCapabilities::TextureFilterable, D3D11_FORMAT_SUPPORT_SHADER_SAMPLE)
505       Вызывает ConvertCap1(SRVFormatSupport, EPixelFormatCapabilities::TextureGather, D3D11_FORMAT_SUPPORT_SHADER_GATHER)
506       Вызывает ConvertCap2(UAVFormatSupport, EPixelFormatCapabilities::TextureAtomics, D3D11_FORMAT_SUPPORT2_UAV_ATOMIC_EXCHANGE)
507       Вызывает ConvertCap1(RTVFormatSupport, EPixelFormatCapabilities::TextureBlendable, D3D11_FORMAT_SUPPORT_BLENDABLE)
508       Вызывает ConvertCap2(UAVFormatSupport, EPixelFormatCapabilities::TextureStore, D3D11_FORMAT_SUPPORT2_UAV_TYPED_STORE)
511     Если (EnumHasAnyFlags(Capabilities, EPixelFormatCapabilities::Buffer))
513       Вызывает ConvertCap1(SRVFormatSupport, EPixelFormatCapabilities::BufferLoad, D3D11_FORMAT_SUPPORT_BUFFER)
514       Вызывает ConvertCap2(UAVFormatSupport, EPixelFormatCapabilities::BufferStore, D3D11_FORMAT_SUPPORT2_UAV_TYPED_STORE)
515       Вызывает ConvertCap2(UAVFormatSupport, EPixelFormatCapabilities::BufferAtomics, D3D11_FORMAT_SUPPORT2_UAV_ATOMIC_EXCHANGE)
518     Вызывает ConvertCap1(UAVFormatSupport, EPixelFormatCapabilities::UAV, D3D11_FORMAT_SUPPORT_TYPED_UNORDERED_ACCESS_VIEW)
519     Вызывает ConvertCap2(UAVFormatSupport, EPixelFormatCapabilities::TypedUAVLoad, D3D11_FORMAT_SUPPORT2_UAV_TYPED_LOAD)
520     Вызывает ConvertCap2(UAVFormatSupport, EPixelFormatCapabilities::TypedUAVStore, D3D11_FORMAT_SUPPORT2_UAV_TYPED_STORE)
523   Записывает в PixelFormatInfo.Capabilities значение Capabilities
527 Вызывает RHISetScissorRect(false, 0, 0, 0, 0)
529 Вызывает UpdateMSAASettings()
531 Если (GRHISupportsAsyncTextureCreation)
533   Вызывает UE_LOGF(LogD3D11RHI, Log, "Async texture creation enabled")
535 Иначе
537   Вызывает UE_LOGF(LogD3D11RHI, Log, "Async texture creation disabled: %ls", D3D11RHI_ShouldAllowAsyncResourceCreation() ? TEXT("no driver support") : TEXT("disabled by user"))
541 Объявляет — D3D11_FEATURE_DATA_D3D11_OPTIONS Data;
542 Если (const HRESULT Result = Direct3DDevice->CheckFeatureSupport(D3D11_FEATURE_D3D11_OPTIONS, &Data, sizeof(Data)); SUCCEEDED(Result))
544   Записывает в GRHISupportsMapWriteNoOverwrite значение Data.MapNoOverwriteOnDynamicBufferSRV
545   Если (GRHISupportsMapWriteNoOverwrite)
547     Вызывает UE_LOGF(LogD3D11RHI, Log, "D3D11_MAP_WRITE_NO_OVERWRITE for dynamic buffer SRVs is supported")
553 Ветка препроцессора — #if 0
554   Объявляет — D3D11_FEATURE_DATA_D3D11_OPTIONS2 Data;
555   Объявляет — HRESULT Result = Direct3DDevice->CheckFeatureSupport(D3D11_FEATURE_D3D11_OPTIONS2, &Data, sizeof(Data));
556   Записывает в GRHISupportsStencilRefFromPixelShader значение SUCCEEDED(Result) && Data.PSSpecifiedStencilRefSupported
557   Если (GRHISupportsStencilRefFromPixelShader)
559     Вызывает UE_LOGF(LogD3D11RHI, Log, "Stencil ref from pixel shader is supported")
561   Ветка препроцессора — #else
562     Записывает в GRHISupportsStencilRefFromPixelShader значение false
567 Объявляет — D3D11_FEATURE_DATA_D3D11_OPTIONS3 Data;
568 Объявляет — HRESULT Result = Direct3DDevice->CheckFeatureSupport(D3D11_FEATURE_D3D11_OPTIONS3, &Data, sizeof(Data));
569 Записывает в GRHISupportsArrayIndexFromAnyShader значение SUCCEEDED(Result) && Data.VPAndRTArrayIndexFromAnyShaderFeedingRasterizer
570 Если (GRHISupportsArrayIndexFromAnyShader)
572   Вызывает UE_LOGF(LogD3D11RHI, Log, "Array index from any shader is supported")
576 Записывает в TimestampCalibration значение CalibrateTimers()
579 Объявляет — UE::RHI::GPUProfiler::FQueue Queue(UE::RHI::GPUProfiler::FQueue::EType::Graphics, 0, 0);
580 Вызывает UE::RHI::GPUProfiler::InitializeQueues(MakeConstArrayView(&Queue, 1))
588 Объявляет — auto& Event = EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginWork>(FPlatformTime::Cycles64());
589 Вызывает InsertProfilerTimestamp(&Event.GPUTimestampTOP, false)
```

<a id="sym-1603779"></a>

## FD3D11DynamicRHI::SetupAfterDeviceCreation::__anonae79ad690202

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 476 · function

```
FD3D11DynamicRHI::SetupAfterDeviceCreation::__anonae79ad690202(const FFormatSupport& InSupport, EPixelFormatCapabilities UnrealCap, D3D11_FORMAT_SUPPORT InFlag)
```

Лямбда AST · строки 476–481

```
475 Захват лямбды — [&Capabilities]
477 Если (EnumHasAllFlags(InSupport.FormatSupport, InFlag))
479   Вызывает EnumAddFlags(Capabilities, UnrealCap)
```

<a id="sym-1603780"></a>

## FD3D11DynamicRHI::SetupAfterDeviceCreation::__anonae79ad690302

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 483 · function

```
FD3D11DynamicRHI::SetupAfterDeviceCreation::__anonae79ad690302(const FFormatSupport& InSupport, EPixelFormatCapabilities UnrealCap, D3D11_FORMAT_SUPPORT2 InFlag)
```

Лямбда AST · строки 483–488

```
482 Захват лямбды — [&Capabilities]
484 Если (EnumHasAllFlags(InSupport.FormatSupport2, InFlag))
486   Вызывает EnumAddFlags(Capabilities, UnrealCap)
```

<a id="sym-1603781"></a>

## FD3D11DynamicRHI::UpdateMSAASettings

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 593 · function

```
void FD3D11DynamicRHI::UpdateMSAASettings()
```

AST · строки 593–609

```
595 Вызывает check(DX_MAX_MSAA_COUNT == 8)
600 Записывает в AvailableMSAAQualities[0] значение 0xffffffff
601 Записывает в AvailableMSAAQualities[1] значение 0xffffffff
602 Записывает в AvailableMSAAQualities[2] значение 0
603 Записывает в AvailableMSAAQualities[3] значение 0xffffffff
604 Записывает в AvailableMSAAQualities[4] значение 0
605 Записывает в AvailableMSAAQualities[5] значение 0xffffffff
606 Записывает в AvailableMSAAQualities[6] значение 0xffffffff
607 Записывает в AvailableMSAAQualities[7] значение 0xffffffff
608 Записывает в AvailableMSAAQualities[8] значение 0
```

<a id="sym-1603782"></a>

## ReportDiedDuringDeviceShutdown

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 612 · function

```
int32 ReportDiedDuringDeviceShutdown(LPEXCEPTION_POINTERS ExceptionInfo)
```

AST · строки 612–621

```
614 Вызывает UE_LOGF(LogD3D11RHI, Error, "Crashed freeing up the D3D11 device.")
615 Если (GDynamicRHI)
617   Вызывает GDynamicRHI->FlushPendingLogs()
620 Возвращает EXCEPTION_EXECUTE_HANDLER
```

<a id="sym-1603783"></a>

## FD3D11DynamicRHI::CleanupD3DDevice

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 624 · function

```
void FD3D11DynamicRHI::CleanupD3DDevice()
```

AST · строки 624–756

```
626 Вызывает UE_LOGF(LogD3D11RHI, Log, "CleanupD3DDevice")
628 Если (GIsRHIInitialized)
630   Вызывает check(Direct3DDevice)
631   Вызывает check(Direct3DDeviceIMContext)
632   Ветка препроцессора — #if WITH_DX_PERF
633     Вызывает check(Direct3DDeviceIMAnnotation)
637   Записывает в GIsRHIInitialized значение false
639   Вызывает check(!GIsCriticalError)
641   Записывает в CurrentComputeShader значение nullptr
644   Вызывает FRenderResource::ReleaseRHIForAllResources()
646   Объявляет — extern void EmptyD3DSamplerStateCache();
647   Вызывает EmptyD3DSamplerStateCache()
650   Цикл — for (int32 Frequency = 0; Frequency < SF_NumStandardFrequencies; ++Frequency)
652     Цикл — for (int32 BindIndex = 0; BindIndex < MAX_UNIFORM_BUFFERS_PER_SHADER_STAGE; ++BindIndex)
654       Записывает в BoundUniformBuffers[Frequency][BindIndex] значение nullptr
659   Вызывает StateCache.SetContext(nullptr)
662   Вызывает FRHICommandListExecutor::GetImmediateCommandList().ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
664   Вызывает ReleasePooledUniformBuffers()
666   Ветка препроцессора — #if WITH_AMD_AGS
668     Если (AmdAgsContext != NULL)
670       Вызывает check(UE::RHICore::AllowVendorDevice())
673       Вызывает Direct3DDeviceIMContext->Release()
674       Вызывает agsDriverExtensionsDX11_DestroyDevice(AmdAgsContext, Direct3DDevice, NULL, Direct3DDeviceIMContext, NULL)
675       Вызывает agsDeInitialize(AmdAgsContext)
676       Записывает в GRHIDeviceIsAMDPreGCNArchitecture значение false
677       Записывает в AmdAgsContext значение NULL
681   Ветка препроцессора — #if INTEL_EXTENSIONS
682     Если (IsRHIDeviceIntel() && UE::RHICore::AllowVendorDevice())
684       Вызывает StopIntelExtensions()
689   Если (GRHIGlobals.IsDebugLayerEnabled)
691     Вызывает Direct3DDeviceIMContext->ClearState()
692     Вызывает Direct3DDeviceIMContext->Flush()
695     Объявляет — ID3D11Debug* D3D11Debug;
696     Вызывает Direct3DDevice->QueryInterface(__uuidof(ID3D11Debug), (void**)(&D3D11Debug))
697     Если (D3D11Debug)
699       Вызывает D3D11Debug->ReportLiveDeviceObjects(D3D11_RLDO_DETAIL)
703   Если (ExceptionHandlerHandle != INVALID_HANDLE_VALUE)
705     Вызывает RemoveVectoredExceptionHandler(ExceptionHandlerHandle)
709   Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
711     Ветка препроцессора — #if WITH_DX_PERF
713       Операция — __try { // Perform a detailed live object report (with resource types) Direct3DDeviceIMAnnotation = nullptr; } __except (ReportDiedDuringDeviceShutdown(GetExceptionInformation())) { FPlatformMisc::MemoryBarrier(); }
725     Операция — __try { // Perform a detailed live object report (with resource types) Direct3DDeviceIMContext = nullptr; } __except (ReportDiedDuringDeviceShutdown(GetExceptionInformation())) { FPlatformMisc::MemoryBarrier(); }
736     Операция — __try { // Perform a detailed live object report (with resource types) Direct3DDevice = nullptr; } __except (ReportDiedDuringDeviceShutdown(GetExceptionInformation())) { FPlatformMisc::MemoryBarrier(); }
746     Ветка препроцессора — #else
748       Ветка препроцессора — #if WITH_DX_PERF
749         Записывает в Direct3DDeviceIMAnnotation значение nullptr
751       Записывает в Direct3DDeviceIMContext значение nullptr
752       Записывает в Direct3DDevice значение nullptr
```

<a id="sym-1603784"></a>

## FD3D11DynamicRHI::RHIGetNativeDevice

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 758 · function

```
void * FD3D11DynamicRHI::RHIGetNativeDevice()
```

AST · строки 758–761

```
760 Возвращает (void*)Direct3DDevice.GetReference()
```

<a id="sym-1603785"></a>

## FD3D11DynamicRHI::RHIGetNativeCommandBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 763 · function

```
void * FD3D11DynamicRHI::RHIGetNativeCommandBuffer()
```

AST · строки 763–766

```
765 Возвращает (void*)Direct3DDeviceIMContext.GetReference()
```

<a id="sym-1603786"></a>

## CanFormatBeDisplayed

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 768 · function

```
bool CanFormatBeDisplayed(const FD3D11DynamicRHI * InD3DRHI,EPixelFormat InPixelFormat)
```

AST · строки 768–783

```
770 Объявляет — const DXGI_FORMAT DxgiFormat = FD3D11Viewport::GetRenderTargetFormat(InPixelFormat);
772 Объявляет — UINT FormatSupport = 0;
773 Объявляет — const HRESULT FormatSupportResult = InD3DRHI->GetDevice()->CheckFormatSupport(DxgiFormat, &FormatSupport);
774 Если (FAILED(FormatSupportResult))
776   Объявляет — const TCHAR* D3DFormatString = UE::DXGIUtilities::GetFormatString(DxgiFormat);
777   Вызывает UE_LOGF(LogD3D11RHI, Warning, "CheckFormatSupport(%ls) failed: 0x%08x", D3DFormatString, FormatSupportResult)
778   Возвращает false
781 Объявляет — const UINT RequiredFlags = D3D11_FORMAT_SUPPORT_DISPLAY | D3D11_FORMAT_SUPPORT_RENDER_TARGET | D3D11_FORMAT_SUPPORT_SHADER_SAMPLE;
782 Возвращает (FormatSupport & RequiredFlags) == RequiredFlags
```

<a id="sym-1603787"></a>

## FD3D11DynamicRHI::GetDisplayFormat

Source/Runtime/Windows/D3D11RHI/Private/D3D11Device.cpp, строка 785 · function

```
EPixelFormat FD3D11DynamicRHI::GetDisplayFormat(EPixelFormat InPixelFormat) const
```

AST · строки 785–807

```
787 Объявляет — EPixelFormat CandidateFormat = InPixelFormat;
790 Объявляет — struct SDisplayFormat { EPixelFormat PixelFormat; EPixelFormat FallbackPixelFormat; } static const DisplayFormats[] { { PF_FloatRGBA, PF_A2B10G10R10 }, { PF_A2B10G10R10, PF_B8G8R8A8 }, };
797 Перебор — for (const SDisplayFormat& DisplayFormat : DisplayFormats)
799   Если (CandidateFormat == DisplayFormat.PixelFormat && !CanFormatBeDisplayed(this, CandidateFormat))
801     Записывает в CandidateFormat значение DisplayFormat.FallbackPixelFormat
805 Вызывает check(CanFormatBeDisplayed(this, CandidateFormat))
806 Возвращает CandidateFormat
```

<a id="sym-1603788"></a>

## UE::RHICore::Nvidia::Aftermath::D3D11::InitializeDevice

Source/Runtime/Windows/D3D11RHI/Private/D3D11NvidiaAftermath.cpp, строка 19 · function

```
FCommandList UE::RHICore::Nvidia::Aftermath::D3D11::InitializeDevice(ID3D11Device * Device,ID3D11DeviceContext * DeviceContext)
```

AST · строки 19–37

```
21 Объявляет — bool bInitialized = UE::RHICore::Nvidia::Aftermath::InitializeDevice([&](uint32 Flags) { return GFSDK_Aftermath_DX11_Initialize(GFSDK_Aftermath_Version_API, Flags, Device); });
26 Объявляет — FCommandList Handle{};
27 Если (bInitialized)
29   Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_DX11_CreateContextHandle(DeviceContext, &Handle);
30   Если (!ensureMsgf(Result == GFSDK_Aftermath_Result_Success, TEXT("GFSDK_Aftermath_DX11_CreateContextHandle failed: 0x%08x"), Result))
32     Записывает в Handle значение {}
36 Возвращает Handle
```

<a id="sym-1603789"></a>

## UE::RHICore::Nvidia::Aftermath::D3D11::InitializeDevice::__anond7c836500102

Source/Runtime/Windows/D3D11RHI/Private/D3D11NvidiaAftermath.cpp, строка 22 · function

```
UE::RHICore::Nvidia::Aftermath::D3D11::InitializeDevice::__anond7c836500102(uint32 Flags)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — [&]
23 Возвращает GFSDK_Aftermath_DX11_Initialize(GFSDK_Aftermath_Version_API, Flags, Device)
```

<a id="sym-1603790"></a>

## UE::RHICore::Nvidia::Aftermath::D3D11::UnregisterCommandList

Source/Runtime/Windows/D3D11RHI/Private/D3D11NvidiaAftermath.cpp, строка 39 · function

```
void UE::RHICore::Nvidia::Aftermath::D3D11::UnregisterCommandList(FCommandList CommandList)
```

AST · строки 39–46

```
41 Если (IsEnabled() && CommandList)
43   Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_ReleaseContextHandle(CommandList);
44   Вызывает ensureMsgf(Result == GFSDK_Aftermath_Result_Success, TEXT("GFSDK_Aftermath_ReleaseContextHandle failed: 0x%08x"), Result)
```

<a id="sym-1603791"></a>

## UE::RHICore::Nvidia::Aftermath::D3D11::BeginBreadcrumb

Source/Runtime/Windows/D3D11RHI/Private/D3D11NvidiaAftermath.cpp, строка 49 · function

```
void UE::RHICore::Nvidia::Aftermath::D3D11::BeginBreadcrumb(FCommandList CommandList,FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 49–57

```
51 Объявляет — FMarker Marker(Breadcrumb);
52 Если (Marker)
54   Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_SetEventMarker(CommandList, Marker.GetPtr(), Marker.GetSize());
55   Вызывает ensureMsgf(Result == GFSDK_Aftermath_Result_Success, TEXT("GFSDK_Aftermath_SetEventMarker failed in BeginBreadcrumb: 0x%08x"), Result)
```

<a id="sym-1603792"></a>

## UE::RHICore::Nvidia::Aftermath::D3D11::EndBreadcrumb

Source/Runtime/Windows/D3D11RHI/Private/D3D11NvidiaAftermath.cpp, строка 59 · function

```
void UE::RHICore::Nvidia::Aftermath::D3D11::EndBreadcrumb(FCommandList CommandList,FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 59–67

```
61 Объявляет — FMarker Marker(Breadcrumb->GetParent());
62 Если (Marker)
64   Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_SetEventMarker(CommandList, Marker.GetPtr(), Marker.GetSize());
65   Вызывает ensureMsgf(Result == GFSDK_Aftermath_Result_Success, TEXT("GFSDK_Aftermath_SetEventMarker failed in EndBreadcrumb: 0x%08x"), Result)
```

<a id="sym-1603793"></a>

## UE::RHICore::Nvidia::Aftermath::D3D11::InitializeDevice

Source/Runtime/Windows/D3D11RHI/Private/D3D11NvidiaAftermath.h, строка 19 · prototype

```
FCommandList UE::RHICore::Nvidia::Aftermath::D3D11::InitializeDevice(ID3D11Device * Device,ID3D11DeviceContext * DeviceContext)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603788)

<a id="sym-1603794"></a>

## UE::RHICore::Nvidia::Aftermath::D3D11::UnregisterCommandList

Source/Runtime/Windows/D3D11RHI/Private/D3D11NvidiaAftermath.h, строка 20 · prototype

```
void UE::RHICore::Nvidia::Aftermath::D3D11::UnregisterCommandList(FCommandList CommandList)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603790)

<a id="sym-1603795"></a>

## UE::RHICore::Nvidia::Aftermath::D3D11::BeginBreadcrumb

Source/Runtime/Windows/D3D11RHI/Private/D3D11NvidiaAftermath.h, строка 23 · prototype

```
void UE::RHICore::Nvidia::Aftermath::D3D11::BeginBreadcrumb(FCommandList CommandList,FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603791)

<a id="sym-1603796"></a>

## UE::RHICore::Nvidia::Aftermath::D3D11::EndBreadcrumb

Source/Runtime/Windows/D3D11RHI/Private/D3D11NvidiaAftermath.h, строка 24 · prototype

```
void UE::RHICore::Nvidia::Aftermath::D3D11::EndBreadcrumb(FCommandList CommandList,FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603792)

<a id="sym-1603797"></a>

## FD3D11RenderQuery::FD3D11RenderQuery

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 26 · function

```
FD3D11RenderQuery::FD3D11RenderQuery(EType Type)
```

AST · строки 26–48

```
27 Инициализирует — : Type(Type)
29 Объявляет — D3D11_QUERY_DESC Desc {};
31 Выбор ветви — switch (Type)
33   Ветка EType::Occlusion
33     Записывает в Desc.Query значение D3D11_QUERY_OCCLUSION
33     Выходит из ближайшего цикла или switch — break;
34   Ветка EType::Timestamp
34     Записывает в Desc.Query значение D3D11_QUERY_TIMESTAMP
34     Выходит из ближайшего цикла или switch — break;
36   Ветка EType::Profiler
37   Ветка EType::ProfilerEndFrame
38     Записывает в Desc.Query значение D3D11_QUERY_TIMESTAMP
39     Выходит из ближайшего цикла или switch — break;
41   Ветка default
42     Вызывает checkNoEntry()
43     Завершает вызов без значения
46 Объявляет — ID3D11Device* Device = FD3D11DynamicRHI::Get().GetDevice();
47 Вызывает VERIFYD3D11RESULT_EX(Device->CreateQuery(&Desc, Resource.GetInitReference()), Device)
```

<a id="sym-1603798"></a>

## FD3D11RenderQuery::~FD3D11RenderQuery

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 50 · function

```
FD3D11RenderQuery::~FD3D11RenderQuery()
```

Передаёт управление Unlink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Unlink()
```

<a id="sym-1603799"></a>

## FD3D11RenderQuery::Begin

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 55 · function

```
void FD3D11RenderQuery::Begin(ID3D11DeviceContext * Context)
```

AST · строки 55–59

```
57 Вызывает check(Type == EType::Occlusion)
58 Вызывает Context->Begin(Resource)
```

<a id="sym-1603800"></a>

## FD3D11RenderQuery::End

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 61 · function

```
void FD3D11RenderQuery::End(ID3D11DeviceContext * Context,uint64 * NewTarget)
```

AST · строки 61–69

```
63 Операция — BOPCounter++
65 Вызывает Context->End(Resource)
66 Записывает в Target значение NewTarget
68 Вызывает Link()
```

<a id="sym-1603801"></a>

## FD3D11DynamicRHI::RHICreateRenderQuery

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 71 · function

```
FRenderQueryRHIRef FD3D11DynamicRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

AST · строки 71–82

```
73 Выбор ветви — switch (QueryType)
75   Ветка RQT_AbsoluteTime
75     Возвращает new FD3D11RenderQuery_RHI(FD3D11RenderQuery::EType::Timestamp)
76   Ветка RQT_Occlusion
76     Возвращает new FD3D11RenderQuery_RHI(FD3D11RenderQuery::EType::Occlusion)
78   Ветка default
79     Вызывает checkNoEntry()
80     Возвращает nullptr
```

<a id="sym-1603802"></a>

## FD3D11DynamicRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 84 · function

```
void FD3D11DynamicRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

AST · строки 84–90

```
86 Объявляет — FD3D11RenderQuery* Query = ResourceCast(RenderQuery);
87 Операция — Query->TOPCounter++
89 Вызывает FDynamicRHI::RHIEndRenderQuery_TopOfPipe(RHICmdList, RenderQuery)
```

<a id="sym-1603803"></a>

## FD3D11DynamicRHI::RHIBeginRenderQuery

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 92 · function

```
void FD3D11DynamicRHI::RHIBeginRenderQuery(FRHIRenderQuery * RenderQuery)
```

AST · строки 92–95

```
94 Вызывает ResourceCast(RenderQuery)->Begin(Direct3DDeviceIMContext)
```

<a id="sym-1603804"></a>

## FD3D11DynamicRHI::RHIEndRenderQuery

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 97 · function

```
void FD3D11DynamicRHI::RHIEndRenderQuery(FRHIRenderQuery * RenderQuery)
```

AST · строки 97–101

```
99 Объявляет — FD3D11RenderQuery_RHI* Query = ResourceCast(RenderQuery);
100 Вызывает Query->End(Direct3DDeviceIMContext, &Query->Result)
```

<a id="sym-1603805"></a>

## FD3D11DynamicRHI::RHIGetRenderQueryResult

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 103 · function

```
bool FD3D11DynamicRHI::RHIGetRenderQueryResult(FRHIRenderQuery * QueryRHI,uint64 & OutResult,bool bWait,uint32 GPUIndex)
```

AST · строки 103–173

```
105 Вызывает check(IsInRenderingThread())
106 Объявляет — FD3D11RenderQuery_RHI* Query = ResourceCast(QueryRHI);
108 Объявляет — bool bRHIThreadFlushed = false;
110 Операция — Retry: if (Query->TOPCounter == Query->LastCachedBOPCounter.load(std::memory_order_acquire)) { // Early return for queries we already have the result for. check(!Query->IsLinked()); OutResult = Query->Result; return true; }
119 Если (FRHICommandListExecutor::AreRHITasksActive())
121   Если (!bWait)
127     Записывает в OutResult значение 0
128     Возвращает false
130   Иначе
138     Вызывает FRHICommandListImmediate::Get().ImmediateFlush(EImmediateFlushType::FlushRHIThread)
139     Записывает в bRHIThreadFlushed значение true
142     Переходит к метке — goto Retry;
151 Если (Query->TOPCounter != Query->BOPCounter && !bRHIThreadFlushed)
155   Вызывает FRHICommandListImmediate::Get().ImmediateFlush(EImmediateFlushType::FlushRHIThread)
156   Записывает в bRHIThreadFlushed значение true
159   Переходит к метке — goto Retry;
162 Вызывает checkf(Query->TOPCounter == Query->BOPCounter, TEXT("Attempting to get data from an RHI render query which was never issued."))
163 Если (!Query->CacheResult(*this, bWait))
165   Записывает в OutResult значение 0
166   Возвращает false
169 Вызывает check(!Query->IsLinked())
170 Записывает в OutResult значение Query->Result
172 Возвращает true
```

<a id="sym-1603806"></a>

## FD3D11RenderQuery::CacheResult

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 175 · function

```
bool FD3D11RenderQuery::CacheResult(FD3D11DynamicRHI & RHI,bool bWait)
```

AST · строки 175–235

```
177 Если (BOPCounter == LastCachedBOPCounter.load(std::memory_order_relaxed))
180   Вызывает check(!IsLinked())
181   Возвращает true
184 Вызывает check(Target)
187 Объявляет — uint64 Temp;
188 Если (!RHI.GetQueryData(Resource, &Temp, sizeof(Temp), Type == EType::Timestamp, /*bWait = */ bWait))
190   Возвращает false
195 Выбор ветви — switch (Type)
197   Ветка EType::Profiler
198   Ветка EType::ProfilerEndFrame
201     Объявляет — uint64 GPUDelta = Temp - RHI.TimestampCalibration->GPUTimestamp;
202     Объявляет — uint64 CPUDelta = (GPUDelta * RHI.TimestampCalibration->CPUFrequency) / RHI.TimestampCalibration->GPUFrequency;
204     Записывает в Temp значение CPUDelta + RHI.TimestampCalibration->CPUTimestamp
206     Выходит из ближайшего цикла или switch — break;
208   Ветка EType::Timestamp
210     Объявляет — uint64 Div = FMath::Max(1llu, RHI.TimestampCalibration->GPUFrequency / (1000 * 1000));
213     Записывает в Temp значение Temp / Div
215     Выходит из ближайшего цикла или switch — break;
218 Записывает в *Target значение Temp
219 Записывает в Target значение nullptr
221 Вызывает Unlink()
223 Вызывает LastCachedBOPCounter.store(BOPCounter, std::memory_order_release)
228 Если (Type == EType::Profiler)
231   Вызывает RHI.Profiler.TimestampPool.Push(this)
234 Возвращает true
```

<a id="sym-1603807"></a>

## FD3D11RenderQuery::Link

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 237 · function

```
void FD3D11RenderQuery::Link()
```

AST · строки 237–263

```
241 Вызывает Unlink()
243 Объявляет — auto& List = FD3D11DynamicRHI::Get().ActiveQueries;
245 Если (!List.First)
247   Вызывает check(!List.Last)
248   Вызывает check(Next == nullptr)
250   Записывает в List.First значение this
251   Записывает в Prev значение &List.First
253 Иначе
255   Вызывает check(List.Last)
256   Вызывает check(List.Last->Next == nullptr)
258   Записывает в List.Last->Next значение this
259   Записывает в Prev значение &List.Last->Next
262 Записывает в List.Last значение this
```

<a id="sym-1603808"></a>

## FD3D11RenderQuery::Unlink

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 265 · function

```
void FD3D11RenderQuery::Unlink()
```

AST · строки 265–298

```
267 Если (!IsLinked())
268   Завершает вызов без значения
270 Объявляет — auto& List = FD3D11DynamicRHI::Get().ActiveQueries;
272 Если (List.Last == this)
275   Если (Prev == &List.First)
279     Записывает в List.Last значение nullptr
281   Иначе
289     Записывает в List.Last значение reinterpret_cast<FD3D11RenderQuery*>(reinterpret_cast<uintptr_t>(Prev) - UFIELD_OFFSET(FD3D11RenderQuery, Next))
293 Если (Next)
293   Записывает в Next->Prev значение Prev
294 Если (Prev)
294   Записывает в *Prev значение Next
296 Записывает в Next значение nullptr
297 Записывает в Prev значение nullptr
```

<a id="sym-1603809"></a>

## FD3D11DynamicRHI::PollQueryResults

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 300 · function

```
void FD3D11DynamicRHI::PollQueryResults()
```

AST · строки 300–307

```
302 Цикл с условием — while (ActiveQueries.First)
304   Если (!ActiveQueries.First->CacheResult(*this, /*bWait = */ false))
305     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1603810"></a>

## FD3D11DynamicRHI::PollQueryResultsForEndFrame

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 309 · function

```
bool FD3D11DynamicRHI::PollQueryResultsForEndFrame(FD3D11RenderQuery * Query)
```

AST · строки 309–329

```
311 Вызывает check(Query->Type == FD3D11RenderQuery::EType::ProfilerEndFrame)
314 Вызывает PollQueryResults()
316 Если (Query->IsLinked())
319   Возвращает false
321 Иначе
325   Вызывает Profiler.TimestampPoolEndFrame.Push(Query)
327   Возвращает true
```

<a id="sym-1603811"></a>

## FD3D11DynamicRHI::GetQueryData

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 331 · function

```
bool FD3D11DynamicRHI::GetQueryData(ID3D11Query * Query,void * Data,SIZE_T DataSize,bool bTimestamp,bool bWait)
```

AST · строки 331–387

```
334 Объявляет — HRESULT Result = Direct3DDeviceIMContext->GetData(Query, Data, DataSize, 0);
337 Если (Result == S_FALSE && bWait)
339   Вызывает SCOPE_CYCLE_COUNTER( STAT_RenderQueryResultTime )
340   Объявляет — FRenderThreadIdleScope IdleScope(ERenderThreadIdleTypes::WaitingForGPUQuery);
342   Объявляет — double StartTime = FPlatformTime::Seconds();
343   Объявляет — double TimeoutWarningLimit = 5.0;
345   Объявляет — double TimeoutValue = bTimestamp ? GD3D11AbsoluteTimeQueryTimeoutValue : GD3D11QueryTimeoutValue;
347   Тело цикла — do
349     Записывает в Result значение Direct3DDeviceIMContext->GetData(Query, Data, DataSize, 0)
351     Если (Result == S_OK)
353       Возвращает true
356     Объявляет — float DeltaTime = FPlatformTime::Seconds() - StartTime;
357     Если (DeltaTime > TimeoutWarningLimit)
359       Объявляет — HRESULT DeviceRemovedReason = Direct3DDevice->GetDeviceRemovedReason();
360       Обновляет TimeoutWarningLimit операцией += с 5.0
361       Вызывает UE_LOGF(LogD3D11RHI, Log, "GetQueryData is taking a very long time (%.1f s) (%08x)", DeltaTime, (uint32)DeviceRemovedReason)
364     Если (DeltaTime > TimeoutValue)
366       Вызывает UE_LOGF(LogD3D11RHI, Log, "Timed out while waiting for GPU query. (Timeout %.1f s) (ErrorCode %08x)", TimeoutValue, (uint32)Result)
367       Вызывает VERIFYD3D11RESULT_EX(Result, Direct3DDevice)
368       Возвращает false
347   Условие продолжения — (Result == S_FALSE)
373 Если (Result == S_OK)
375   Возвращает true
377 Иначе
377   Если (Result == S_FALSE && !bWait)
380     Возвращает false
382   Иначе
384     Вызывает VERIFYD3D11RESULT_EX(Result, Direct3DDevice)
385     Возвращает false
```

<a id="sym-1603812"></a>

## FD3D11DynamicRHI::CalibrateTimers

Source/Runtime/Windows/D3D11RHI/Private/D3D11Query.cpp, строка 389 · function

```
TOptional<FD3D11DynamicRHI::FTimestampCalibration> FD3D11DynamicRHI::CalibrateTimers()
```

AST · строки 389–501

```
395 Объявляет — HRESULT D3DResult = E_FAIL;
397 Объявляет — TRefCountPtr<ID3D11Query> DisjointQuery;
399 Объявляет — D3D11_QUERY_DESC QueryDesc;
400 Записывает в QueryDesc.Query значение D3D11_QUERY_TIMESTAMP_DISJOINT
401 Записывает в QueryDesc.MiscFlags значение 0
402 Записывает в D3DResult значение Direct3DDevice->CreateQuery(&QueryDesc, DisjointQuery.GetInitReference())
404 Если (D3DResult != S_OK)
405   Возвращает {}
408 Объявляет — TRefCountPtr<ID3D11Query> TimestampQuery;
410 Объявляет — D3D11_QUERY_DESC QueryDesc;
411 Записывает в QueryDesc.Query значение D3D11_QUERY_TIMESTAMP
412 Записывает в QueryDesc.MiscFlags значение 0
413 Записывает в D3DResult значение Direct3DDevice->CreateQuery(&QueryDesc, TimestampQuery.GetInitReference())
415 Если (D3DResult != S_OK)
416   Возвращает {}
419 Объявляет — TRefCountPtr<ID3D11Query> PendingWorkDoneQuery;
420 Объявляет — TRefCountPtr<ID3D11Query> TimestampDoneQuery;
422 Объявляет — D3D11_QUERY_DESC QueryDesc;
423 Записывает в QueryDesc.Query значение D3D11_QUERY_EVENT
424 Записывает в QueryDesc.MiscFlags значение 0
426 Записывает в D3DResult значение Direct3DDevice->CreateQuery(&QueryDesc, PendingWorkDoneQuery.GetInitReference())
427 Если (D3DResult != S_OK)
428   Возвращает {}
430 Записывает в D3DResult значение Direct3DDevice->CreateQuery(&QueryDesc, TimestampDoneQuery.GetInitReference())
431 Если (D3DResult != S_OK)
432   Возвращает {}
436 Вызывает Direct3DDeviceIMContext->End(PendingWorkDoneQuery)
437 Вызывает Direct3DDeviceIMContext->Flush()
439 Цикл — for (;;)
441   Объявляет — BOOL EventComplete = false;
442   Вызывает Direct3DDeviceIMContext->GetData(PendingWorkDoneQuery, &EventComplete, sizeof(EventComplete), 0)
444   Если (EventComplete)
445     Выходит из ближайшего цикла или switch — break;
447   Вызывает FPlatformProcess::Sleep(0.001f)
450 Объявляет — const uint32 MaxCalibrationAttempts = 10;
451 Цикл — for (uint32 CalibrationAttempt = 0; CalibrationAttempt < MaxCalibrationAttempts; ++CalibrationAttempt)
453   Вызывает Direct3DDeviceIMContext->Begin(DisjointQuery)
454   Вызывает Direct3DDeviceIMContext->End(TimestampQuery)
455   Вызывает Direct3DDeviceIMContext->End(DisjointQuery)
456   Вызывает Direct3DDeviceIMContext->End(TimestampDoneQuery)
458   Вызывает Direct3DDeviceIMContext->Flush()
460   Объявляет — uint64 CPUTimestamp = 0;
461   Объявляет — uint64 GPUTimestamp = 0;
464   Цикл — for (;;)
466     Объявляет — BOOL EventComplete = false;
468     Записывает в CPUTimestamp значение FPlatformTime::Cycles64()
469     Вызывает Direct3DDeviceIMContext->GetData(TimestampDoneQuery, &EventComplete, sizeof(EventComplete), 0)
471     Если (EventComplete)
472       Выходит из ближайшего цикла или switch — break;
475   Объявляет — D3D11_QUERY_DATA_TIMESTAMP_DISJOINT DisjointQueryData = {};
476   Записывает в D3DResult значение Direct3DDeviceIMContext->GetData(DisjointQuery, &DisjointQueryData, sizeof(DisjointQueryData), 0)
479   Если (D3DResult != S_OK || DisjointQueryData.Disjoint)
481     Переходит к следующей итерации — continue;
484   Записывает в D3DResult значение Direct3DDeviceIMContext->GetData(TimestampQuery, &GPUTimestamp, sizeof(GPUTimestamp), 0)
487   Если (D3DResult == S_OK && GPUTimestamp)
489     Возвращает FD3D11DynamicRHI::FTimestampCalibration { .CPUTimestamp = CPUTimestamp, .CPUFrequency = uint64(1.0 / FPlatformTime::GetSecondsPerCycle64()), .GPUTimestamp = GPUTimestamp, .GPUFrequency = DisjointQueryData.Frequency }
500 Возвращает {}
```

<a id="sym-1603813"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogD3D11RHI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1603814"></a>

## UniformBufferBeginFrame

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 19 · prototype

```
void UniformBufferBeginFrame()
```

Реализация для этой записи пока не установлена.

<a id="sym-1603815"></a>

## FD3D11DynamicRHI::RHIEndFrame

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 26 · function

```
void FD3D11DynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

AST · строки 26–68

```
32 Объявляет — auto& EndWork = EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndWork>();
33 Записывает в Profiler.Current.EndFrameQuery.Ptr значение InsertProfilerTimestamp(&EndWork.GPUTimestampBOP, true)
35 Объявляет — uint64 Timestamp = FPlatformTime::Cycles64();
38 Вызывает EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FFrameBoundary>(ERHIPipeline::Graphics, Args, Timestamp)
40 Вызывает Profiler.Pending.Enqueue(MakeUnique<FProfiler::FFrame>(MoveTemp(Profiler.Current)))
43 Цикл с условием — while (TUniquePtr<FProfiler::FFrame>* PreviousFramePtr = Profiler.Pending.Peek())
45   Объявляет — TUniquePtr<FProfiler::FFrame>& PreviousFrame = *PreviousFramePtr;
46   Если (!PollQueryResultsForEndFrame(PreviousFrame->EndFrameQuery.Ptr))
49     Выходит из ближайшего цикла или switch — break;
53   Вызывает UE::RHI::GPUProfiler::ProcessEvents(MakeArrayView(&PreviousFrame->EventStream, 1))
55   Вызывает Profiler.Pending.Pop()
59 Объявляет — auto& BeginWork = EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginWork>(Timestamp);
60 Вызывает InsertProfilerTimestamp(&BeginWork.GPUTimestampTOP, false)
63 Вызывает UpdateMemoryStats()
64 Записывает в CurrentComputeShader значение nullptr
67 Вызывает UniformBufferBeginFrame()
```

<a id="sym-1603816"></a>

## ClearShaderResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 71 · function

```
void ClearShaderResource(ID3D11DeviceContext * Direct3DDeviceIMContext,uint32 ResourceIndex)
```

AST · строки 71–81

```
73 Объявляет — ID3D11ShaderResourceView* NullView = NULL;
74 Выбор ветви — switch(Frequency)
76   Ветка SF_Pixel
76     Вызывает Direct3DDeviceIMContext->PSSetShaderResources(ResourceIndex,1,&NullView)
76     Выходит из ближайшего цикла или switch — break;
77   Ветка SF_Compute
77     Вызывает Direct3DDeviceIMContext->CSSetShaderResources(ResourceIndex,1,&NullView)
77     Выходит из ближайшего цикла или switch — break;
78   Ветка SF_Geometry
78     Вызывает Direct3DDeviceIMContext->GSSetShaderResources(ResourceIndex,1,&NullView)
78     Выходит из ближайшего цикла или switch — break;
79   Ветка SF_Vertex
79     Вызывает Direct3DDeviceIMContext->VSSetShaderResources(ResourceIndex,1,&NullView)
79     Выходит из ближайшего цикла или switch — break;
80 Операция — ;
```

<a id="sym-1603817"></a>

## FD3D11DynamicRHI::ClearState

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 83 · function

```
void FD3D11DynamicRHI::ClearState()
```

AST · строки 83–95

```
85 Вызывает StateCache.ClearState()
87 Вызывает FMemory::Memzero(CurrentResourcesBoundAsSRVs, sizeof(CurrentResourcesBoundAsSRVs))
88 Вызывает FMemory::Memzero(CurrentResourcesBoundAsVBs, sizeof(CurrentResourcesBoundAsVBs))
89 Записывает в CurrentResourceBoundAsIB значение nullptr
90 Цикл — for (int32 Frequency = 0; Frequency < SF_NumStandardFrequencies; Frequency++)
92   Записывает в MaxBoundShaderResourcesIndex[Frequency] значение INDEX_NONE
94 Записывает в MaxBoundVertexBufferIndex значение INDEX_NONE
```

<a id="sym-1603818"></a>

## GetMipAndSliceInfoFromSRV

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 97 · function

```
void GetMipAndSliceInfoFromSRV(ID3D11ShaderResourceView * SRV,int32 & MipLevel,int32 & NumMips,int32 & ArraySlice,int32 & NumSlices)
```

AST · строки 97–160

```
99 Записывает в MipLevel значение -1
100 Записывает в NumMips значение -1
101 Записывает в ArraySlice значение -1
102 Записывает в NumSlices значение -1
104 Если (SRV)
106   Объявляет — D3D11_SHADER_RESOURCE_VIEW_DESC SRVDesc;
107   Вызывает SRV->GetDesc(&SRVDesc)
108   Выбор ветви — switch (SRVDesc.ViewDimension)
110     Ветка D3D11_SRV_DIMENSION_TEXTURE1D
111       Записывает в MipLevel значение SRVDesc.Texture1D.MostDetailedMip
112       Записывает в NumMips значение SRVDesc.Texture1D.MipLevels
113       Выходит из ближайшего цикла или switch — break;
114     Ветка D3D11_SRV_DIMENSION_TEXTURE1DARRAY
115       Записывает в MipLevel значение SRVDesc.Texture1DArray.MostDetailedMip
116       Записывает в NumMips значение SRVDesc.Texture1DArray.MipLevels
117       Записывает в ArraySlice значение SRVDesc.Texture1DArray.FirstArraySlice
118       Записывает в NumSlices значение SRVDesc.Texture1DArray.ArraySize
119       Выходит из ближайшего цикла или switch — break;
120     Ветка D3D11_SRV_DIMENSION_TEXTURE2D
121       Записывает в MipLevel значение SRVDesc.Texture2D.MostDetailedMip
122       Записывает в NumMips значение SRVDesc.Texture2D.MipLevels
123       Выходит из ближайшего цикла или switch — break;
124     Ветка D3D11_SRV_DIMENSION_TEXTURE2DARRAY
125       Записывает в MipLevel значение SRVDesc.Texture2DArray.MostDetailedMip
126       Записывает в NumMips значение SRVDesc.Texture2DArray.MipLevels
127       Записывает в ArraySlice значение SRVDesc.Texture2DArray.FirstArraySlice
128       Записывает в NumSlices значение SRVDesc.Texture2DArray.ArraySize
129       Выходит из ближайшего цикла или switch — break;
130     Ветка D3D11_SRV_DIMENSION_TEXTURE2DMS
131       Записывает в MipLevel значение 0
132       Записывает в NumMips значение 1
133       Выходит из ближайшего цикла или switch — break;
134     Ветка D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY
135       Записывает в MipLevel значение 0
136       Записывает в NumMips значение 1
137       Записывает в ArraySlice значение SRVDesc.Texture2DMSArray.FirstArraySlice
138       Записывает в NumSlices значение SRVDesc.Texture2DMSArray.ArraySize
139       Выходит из ближайшего цикла или switch — break;
140     Ветка D3D11_SRV_DIMENSION_TEXTURE3D
141       Записывает в MipLevel значение SRVDesc.Texture3D.MostDetailedMip
142       Записывает в NumMips значение SRVDesc.Texture3D.MipLevels
143       Выходит из ближайшего цикла или switch — break;
144     Ветка D3D11_SRV_DIMENSION_TEXTURECUBE
145       Записывает в MipLevel значение SRVDesc.TextureCube.MostDetailedMip
146       Записывает в NumMips значение SRVDesc.TextureCube.MipLevels
147       Выходит из ближайшего цикла или switch — break;
148     Ветка D3D11_SRV_DIMENSION_TEXTURECUBEARRAY
149       Записывает в MipLevel значение SRVDesc.TextureCubeArray.MostDetailedMip
150       Записывает в NumMips значение SRVDesc.TextureCubeArray.MipLevels
151       Записывает в ArraySlice значение SRVDesc.TextureCubeArray.First2DArrayFace
152       Записывает в NumSlices значение SRVDesc.TextureCubeArray.NumCubes
153       Выходит из ближайшего цикла или switch — break;
154     Ветка D3D11_SRV_DIMENSION_BUFFER
155     Ветка D3D11_SRV_DIMENSION_BUFFEREX
156     Ветка default
157       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1603819"></a>

## FD3D11DynamicRHI::InternalSetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 163 · function

```
void FD3D11DynamicRHI::InternalSetShaderResourceView(FD3D11ViewableResource * Resource,ID3D11ShaderResourceView * SRV,int32 ResourceIndex)
```

AST · строки 163–205

```
166 Вызывает check((Resource && SRV) || (!Resource && !SRV))
169 Если (!((Resource && SRV) || (!Resource && !SRV)))
172   Завершает вызов без значения
175 Объявляет — FD3D11ViewableResource*& ResourceSlot = CurrentResourcesBoundAsSRVs[ShaderFrequency][ResourceIndex];
176 Объявляет — int32& MaxResourceIndex = MaxBoundShaderResourcesIndex[ShaderFrequency];
178 Если (Resource)
182   Записывает в MaxResourceIndex значение FMath::Max(MaxResourceIndex, ResourceIndex)
183   Записывает в ResourceSlot значение Resource
185 Иначе
185   Если (ResourceSlot != nullptr)
188     Записывает в ResourceSlot значение nullptr
191     Если (MaxResourceIndex == ResourceIndex)
195       Тело цикла — do
197         Операция — MaxResourceIndex--
195       Условие продолжения — (MaxResourceIndex >= 0 && CurrentResourcesBoundAsSRVs[ShaderFrequency][MaxResourceIndex] == nullptr)
204 Вызывает StateCache.SetShaderResourceView<ShaderFrequency>(SRV, ResourceIndex)
```

<a id="sym-1603820"></a>

## FD3D11DynamicRHI::InternalSetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 207 · prototype

```
void FD3D11DynamicRHI::InternalSetShaderResourceView(FD3D11ViewableResource * Resource,ID3D11ShaderResourceView * SRV,int32 ResourceIndex)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603819)

<a id="sym-1603821"></a>

## FD3D11DynamicRHI::InternalSetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 208 · prototype

```
void FD3D11DynamicRHI::InternalSetShaderResourceView(FD3D11ViewableResource * Resource,ID3D11ShaderResourceView * SRV,int32 ResourceIndex)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603819)

<a id="sym-1603822"></a>

## FD3D11DynamicRHI::InternalSetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 209 · prototype

```
void FD3D11DynamicRHI::InternalSetShaderResourceView(FD3D11ViewableResource * Resource,ID3D11ShaderResourceView * SRV,int32 ResourceIndex)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603819)

<a id="sym-1603823"></a>

## FD3D11DynamicRHI::InternalSetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 210 · prototype

```
void FD3D11DynamicRHI::InternalSetShaderResourceView(FD3D11ViewableResource * Resource,ID3D11ShaderResourceView * SRV,int32 ResourceIndex)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603819)

<a id="sym-1603824"></a>

## FD3D11DynamicRHI::TrackResourceBoundAsVB

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 212 · function

```
void FD3D11DynamicRHI::TrackResourceBoundAsVB(FD3D11ViewableResource * Resource,int32 StreamIndex)
```

AST · строки 212–238

```
214 Вызывает check(StreamIndex >= 0 && StreamIndex < D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT)
215 Если (Resource)
219   Записывает в MaxBoundVertexBufferIndex значение FMath::Max(MaxBoundVertexBufferIndex, StreamIndex)
220   Записывает в CurrentResourcesBoundAsVBs[StreamIndex] значение Resource
222 Иначе
222   Если (CurrentResourcesBoundAsVBs[StreamIndex] != nullptr)
225     Записывает в CurrentResourcesBoundAsVBs[StreamIndex] значение nullptr
228     Если (MaxBoundVertexBufferIndex == StreamIndex)
232       Тело цикла — do
234         Операция — MaxBoundVertexBufferIndex--
232       Условие продолжения — (MaxBoundVertexBufferIndex >= 0 && CurrentResourcesBoundAsVBs[MaxBoundVertexBufferIndex] == nullptr)
```

<a id="sym-1603825"></a>

## FD3D11DynamicRHI::TrackResourceBoundAsIB

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 240 · function

```
void FD3D11DynamicRHI::TrackResourceBoundAsIB(FD3D11ViewableResource * Resource)
```

Выполняет присваивание CurrentResourceBoundAsIB из Resource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–243

```
242 Записывает в CurrentResourceBoundAsIB значение Resource
```

<a id="sym-1603826"></a>

## FD3D11DynamicRHI::ClearShaderResourceViews

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 246 · function

```
void FD3D11DynamicRHI::ClearShaderResourceViews(FD3D11ViewableResource * Resource)
```

AST · строки 246–257

```
248 Объявляет — int32 MaxIndex = MaxBoundShaderResourcesIndex[ShaderFrequency];
249 Цикл — for (int32 ResourceIndex = MaxIndex; ResourceIndex >= 0; --ResourceIndex)
251   Если (CurrentResourcesBoundAsSRVs[ShaderFrequency][ResourceIndex] == Resource)
254     Вызывает SetShaderResourceView<ShaderFrequency>(nullptr, nullptr, ResourceIndex)
```

<a id="sym-1603827"></a>

## FD3D11DynamicRHI::ConditionalClearShaderResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 259 · function

```
void FD3D11DynamicRHI::ConditionalClearShaderResource(FD3D11ViewableResource * Resource,bool bCheckBoundInputAssembler)
```

AST · строки 259–286

```
261 Вызывает SCOPE_CYCLE_COUNTER(STAT_D3D11ClearShaderResourceTime)
262 Вызывает check(Resource)
263 Вызывает ClearShaderResourceViews<SF_Vertex>(Resource)
264 Вызывает ClearShaderResourceViews<SF_Pixel>(Resource)
265 Вызывает ClearShaderResourceViews<SF_Geometry>(Resource)
266 Вызывает ClearShaderResourceViews<SF_Compute>(Resource)
268 Если (bCheckBoundInputAssembler)
270   Цикл — for (int32 ResourceIndex = MaxBoundVertexBufferIndex; ResourceIndex >= 0; --ResourceIndex)
272     Если (CurrentResourcesBoundAsVBs[ResourceIndex] == Resource)
275       Вызывает TrackResourceBoundAsVB(nullptr, ResourceIndex)
276       Вызывает StateCache.SetStreamSource(nullptr, ResourceIndex, 0)
280   Если (Resource == CurrentResourceBoundAsIB)
282     Вызывает TrackResourceBoundAsIB(nullptr)
283     Вызывает StateCache.SetIndexBuffer(nullptr, DXGI_FORMAT_R16_UINT, 0)
```

<a id="sym-1603828"></a>

## FD3D11DynamicRHI::ClearAllShaderResourcesForFrequency

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 289 · function

```
void FD3D11DynamicRHI::ClearAllShaderResourcesForFrequency()
```

AST · строки 289–301

```
291 Объявляет — int32 MaxIndex = MaxBoundShaderResourcesIndex[ShaderFrequency];
292 Цикл — for (int32 ResourceIndex = MaxIndex; ResourceIndex >= 0; --ResourceIndex)
294   Если (CurrentResourcesBoundAsSRVs[ShaderFrequency][ResourceIndex] != nullptr)
297     Вызывает SetShaderResourceView<ShaderFrequency>(nullptr, nullptr, ResourceIndex)
300 Вызывает StateCache.ClearConstantBuffers<ShaderFrequency>()
```

<a id="sym-1603829"></a>

## FD3D11DynamicRHI::ClearAllShaderResourcesForFrequency

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 304 · prototype

```
void FD3D11DynamicRHI::ClearAllShaderResourcesForFrequency()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603828)

Комментарий исходника

```
For D3D11Commands.cpp
```

<a id="sym-1603830"></a>

## FD3D11DynamicRHI::ClearAllShaderResources

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 306 · function

```
void FD3D11DynamicRHI::ClearAllShaderResources()
```

AST · строки 306–312

```
308 Вызывает ClearAllShaderResourcesForFrequency<SF_Vertex>()
309 Вызывает ClearAllShaderResourcesForFrequency<SF_Geometry>()
310 Вызывает ClearAllShaderResourcesForFrequency<SF_Pixel>()
311 Вызывает ClearAllShaderResourcesForFrequency<SF_Compute>()
```

<a id="sym-1603831"></a>

## D3D11UpdateBufferStatsCommon

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 314 · function

```
void D3D11UpdateBufferStatsCommon(ID3D11Buffer * Buffer,int64 BufferSize,bool bAllocating)
```

AST · строки 314–332

```
320 Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT(ELLMTag::GraphicsPlatform, bAllocating ? BufferSize : -BufferSize, ELLMTracker::Platform, ELLMAllocType::None)
322 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
323   Если (bAllocating)
325     Вызывает MemoryTrace_Alloc((uint64)Buffer, BufferSize, 0, EMemoryTraceRootHeap::VideoMemory)
327   Иначе
329     Вызывает MemoryTrace_Free((uint64)Buffer, EMemoryTraceRootHeap::VideoMemory)
```

<a id="sym-1603832"></a>

## D3D11UpdateAllocationTags

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 334 · function

```
void D3D11UpdateAllocationTags(ID3D11Buffer * Buffer,int64 BufferSize)
```

AST · строки 334–340

```
337 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
338   Вызывает MemoryTrace_UpdateAlloc((uint64)Buffer, EMemoryTraceRootHeap::VideoMemory)
```

<a id="sym-1603833"></a>

## D3D11BufferStats::UpdateUniformBufferStats

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 342 · function

```
void D3D11BufferStats::UpdateUniformBufferStats(ID3D11Buffer * Buffer,int64 BufferSize,bool bAllocating)
```

AST · строки 342–346

```
344 Вызывает UE::RHICore::UpdateGlobalUniformBufferStats(BufferSize, bAllocating)
345 Вызывает D3D11UpdateBufferStatsCommon(Buffer, BufferSize, bAllocating)
```

<a id="sym-1603834"></a>

## D3D11BufferStats::UpdateBufferStats

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 348 · function

```
void D3D11BufferStats::UpdateBufferStats(FD3D11Buffer & Buffer,bool bAllocating)
```

AST · строки 348–357

```
350 Если (ID3D11Buffer* Resource = Buffer.Resource)
352   Объявляет — const FRHIBufferDesc& BufferDesc = Buffer.GetDesc();
354   Вызывает UE::RHICore::UpdateGlobalBufferStats(BufferDesc, BufferDesc.Size, bAllocating)
355   Вызывает D3D11UpdateBufferStatsCommon(Resource, BufferDesc.Size, bAllocating)
```

<a id="sym-1603835"></a>

## FD3D11DynamicRHI::UpdateMemoryStats

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 359 · function

```
void FD3D11DynamicRHI::UpdateMemoryStats()
```

AST · строки 359–368

```
361 Ветка препроцессора — #if PLATFORM_WINDOWS && (STATS || CSV_PROFILER_STATS)
363   Если (SUCCEEDED(UE::DXGIUtilities::GetD3DMemoryStats(GetAdapter().DXGIAdapter, MemoryStats)))
365     Вызывает UpdateD3DMemoryStatsAndCSV(MemoryStats, true)
```

<a id="sym-1603836"></a>

## FD3D11DynamicRHI::RHIGetMemoryStats

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 370 · function

```
void FD3D11DynamicRHI::RHIGetMemoryStats(FRHIMemoryStats & OutStats)
```

Выполняет присваивание OutStats из MemoryStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–373

```
372 Записывает в OutStats значение MemoryStats
```

<a id="sym-1603837"></a>

## FD3D11DynamicRHI::RHIUpdateAllocationTags

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 376 · function

```
void FD3D11DynamicRHI::RHIUpdateAllocationTags(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI)
```

AST · строки 376–387

```
378 Вызывает check(RHICmdList.IsBottomOfPipe())
379 Объявляет — FD3D11Buffer* Buffer = ResourceCast(BufferRHI);
381 Если (ID3D11Buffer* Resource = Buffer->Resource)
383   Объявляет — const FRHIBufferDesc& BufferDesc = Buffer->GetDesc();
385   Вызывает D3D11UpdateAllocationTags(Resource, BufferDesc.Size)
```

<a id="sym-1603838"></a>

## FD3D11DynamicRHI::RHIGetDevice

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 390 · function

```
ID3D11Device * FD3D11DynamicRHI::RHIGetDevice() const
```

Возвращает результат GetDevice без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает GetDevice()
```

<a id="sym-1603839"></a>

## FD3D11DynamicRHI::RHIGetDeviceContext

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 395 · function

```
ID3D11DeviceContext * FD3D11DynamicRHI::RHIGetDeviceContext() const
```

Возвращает результат GetDeviceContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает GetDeviceContext()
```

<a id="sym-1603840"></a>

## FD3D11DynamicRHI::RHIGetAdapter

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 400 · function

```
IDXGIAdapter * FD3D11DynamicRHI::RHIGetAdapter() const
```

AST · строки 400–403

```
402 Возвращает GetAdapter().DXGIAdapter
```

<a id="sym-1603841"></a>

## FD3D11DynamicRHI::RHIGetSingletonViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 405 · function

```
FRHIViewport * FD3D11DynamicRHI::RHIGetSingletonViewport() const
```

AST · строки 405–410

```
407 Возвращает Viewports.Num() == 1 ? Viewports[0] : nullptr
```

<a id="sym-1603842"></a>

## FD3D11DynamicRHI::RHIGetSwapChain

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 412 · function

```
IDXGISwapChain * FD3D11DynamicRHI::RHIGetSwapChain(FRHIViewport * InViewport) const
```

AST · строки 412–416

```
414 Объявляет — FD3D11Viewport* Viewport = static_cast<FD3D11Viewport*>(InViewport);
415 Возвращает Viewport->GetSwapChain()
```

<a id="sym-1603843"></a>

## FD3D11DynamicRHI::RHIGetSwapChainFormat

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 418 · function

```
DXGI_FORMAT FD3D11DynamicRHI::RHIGetSwapChainFormat(EPixelFormat InFormat) const
```

AST · строки 418–422

```
420 Объявляет — const DXGI_FORMAT PlatformFormat = UE::DXGIUtilities::FindDepthStencilFormat(static_cast<DXGI_FORMAT>(GPixelFormats[InFormat].PlatformFormat));
421 Возвращает UE::DXGIUtilities::FindShaderResourceFormat(PlatformFormat, true)
```

<a id="sym-1603844"></a>

## FD3D11DynamicRHI::RHIGetResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 424 · function

```
ID3D11Buffer * FD3D11DynamicRHI::RHIGetResource(FRHIBuffer * InBuffer) const
```

AST · строки 424–428

```
426 Объявляет — FD3D11Buffer* Buffer = ResourceCast(InBuffer);
427 Возвращает Buffer->Resource
```

<a id="sym-1603845"></a>

## FD3D11DynamicRHI::RHIGetResource

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 430 · function

```
ID3D11Resource * FD3D11DynamicRHI::RHIGetResource(FRHITexture * InTexture) const
```

AST · строки 430–434

```
432 Объявляет — FD3D11Texture* D3D11Texture = ResourceCast(InTexture);
433 Возвращает D3D11Texture->GetResource()
```

<a id="sym-1603846"></a>

## FD3D11DynamicRHI::RHIGetResourceMemorySize

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 436 · function

```
int64 FD3D11DynamicRHI::RHIGetResourceMemorySize(FRHITexture * InTexture) const
```

AST · строки 436–440

```
438 Объявляет — FD3D11Texture* D3D11Texture = ResourceCast(InTexture);
439 Возвращает D3D11Texture->GetMemorySize()
```

<a id="sym-1603847"></a>

## FD3D11DynamicRHI::RHIGetRenderTargetView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 442 · function

```
ID3D11RenderTargetView * FD3D11DynamicRHI::RHIGetRenderTargetView(FRHITexture * InTexture,int32 InMipIndex,int32 InArraySliceIndex) const
```

AST · строки 442–446

```
444 Объявляет — FD3D11Texture* D3D11Texture = ResourceCast(InTexture);
445 Возвращает D3D11Texture->GetRenderTargetView(InMipIndex, InArraySliceIndex)
```

<a id="sym-1603848"></a>

## FD3D11DynamicRHI::RHIGetShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 448 · function

```
ID3D11ShaderResourceView * FD3D11DynamicRHI::RHIGetShaderResourceView(FRHITexture * InTexture) const
```

AST · строки 448–452

```
450 Объявляет — FD3D11Texture* D3D11Texture = ResourceCast(InTexture);
451 Возвращает D3D11Texture->GetShaderResourceView()
```

<a id="sym-1603849"></a>

## FD3D11DynamicRHI::RHIVerifyResult

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 454 · function

```
void FD3D11DynamicRHI::RHIVerifyResult(ID3D11Device * Device,HRESULT Result,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line) const
```

Передаёт управление VerifyD3D11Result с аргументами Result, Code, Filename, Line, Device. Сам вызов записан как отдельная инструкция.

AST · строки 454–457

```
456 Вызывает VerifyD3D11Result(Result, Code, Filename, Line, Device)
```

<a id="sym-1603850"></a>

## FD3D11DynamicRHI::InsertProfilerTimestamp

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHI.cpp, строка 459 · function

```
FD3D11RenderQuery * FD3D11DynamicRHI::InsertProfilerTimestamp(uint64 * Target,bool bEndFrame)
```

AST · строки 459–480

```
461 Объявляет — TArray<FD3D11RenderQuery*>& Pool = bEndFrame ? Profiler.TimestampPoolEndFrame : Profiler.TimestampPool;
465 Объявляет — FD3D11RenderQuery* Query;
466 Если (Pool.IsEmpty())
468   Записывает в Query значение new FD3D11RenderQuery(bEndFrame ? FD3D11RenderQuery::EType::ProfilerEndFrame : FD3D11RenderQuery::EType::Profiler )
473 Иначе
475   Записывает в Query значение Pool.Pop()
478 Вызывает Query->End(Direct3DDeviceIMContext, Target)
479 Возвращает Query
```

<a id="sym-1603851"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogD3D11RHI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1603852"></a>

## FD3D11Adapter::FD3D11Adapter

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 137 · function

```
FD3D11Adapter::FD3D11Adapter()
```

AST · строки 137–139

```
138 Пустое тело функции.
```

<a id="sym-1603853"></a>

## FD3D11Adapter::FD3D11Adapter

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 141 · function

```
FD3D11Adapter::FD3D11Adapter(TRefCountPtr<IDXGIAdapter> InDXGIAdapter,bool bInSoftwareAdatper,const FD3D11DeviceBasicInfo & DeviceInfo)
```

AST · строки 141–151

```
142 Инициализирует — : DXGIAdapter(InDXGIAdapter) , MaxSupportedFeatureLevel(DeviceInfo.MaxFeatureLevel) , bSoftwareAdapter(bInSoftwareAdatper) , bUMA(DeviceInfo.bUMA)
147 Если (DXGIAdapter.IsValid())
149   Вызывает VERIFYD3D11RESULT(DXGIAdapter->GetDesc(&DXGIAdapterDesc))
```

<a id="sym-1603854"></a>

## FD3D11Adapter::IsValid

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 153 · function

```
bool FD3D11Adapter::IsValid() const
```

Возвращает результат DXGIAdapter.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает DXGIAdapter.IsValid()
```

<a id="sym-1603855"></a>

## FD3D11DynamicRHI::FD3D11DynamicRHI

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 169 · prototype

```
FD3D11DynamicRHI::FD3D11DynamicRHI(IDXGIFactory1 * InDXGIFactory1,D3D_FEATURE_LEVEL InFeatureLevel,const FD3D11Adapter & InAdapter)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603768)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1603856"></a>

## FD3D11DynamicRHI::~FD3D11DynamicRHI

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 172 · prototype

```
FD3D11DynamicRHI::~FD3D11DynamicRHI()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603769)

Комментарий исходника

```
Destructor
```

<a id="sym-1603857"></a>

## FD3D11DynamicRHI::InitD3DDevice

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 175 · prototype

```
void FD3D11DynamicRHI::InitD3DDevice()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604381)

Комментарий исходника

```
If it hasn't been initialized yet, initializes the D3D device.
```

<a id="sym-1603858"></a>

## FD3D11DynamicRHI::Init

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 178 · prototype

```
void FD3D11DynamicRHI::Init()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604374)

Комментарий исходника

```
FDynamicRHI interface.
```

<a id="sym-1603859"></a>

## FD3D11DynamicRHI::Shutdown

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 179 · prototype

```
void FD3D11DynamicRHI::Shutdown()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603770)

<a id="sym-1603860"></a>

## FD3D11DynamicRHI::GetName

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 180 · function

```
const TCHAR * FD3D11DynamicRHI::GetName()
```

Возвращает результат TEXT с аргументами "D3D11". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает TEXT("D3D11")
```

<a id="sym-1603861"></a>

## FD3D11DynamicRHI::FlushPendingLogs

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 182 · prototype

```
void FD3D11DynamicRHI::FlushPendingLogs()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604377)

<a id="sym-1603862"></a>

## FD3D11DynamicRHI::Get

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 184 · function

```
FD3D11DynamicRHI & FD3D11DynamicRHI::Get()
```

Границы Ctags · строки 184–184

```
184 Возвращает *GetDynamicRHI<FD3D11DynamicRHI>()
```

<a id="sym-1603863"></a>

## FD3D11DynamicRHI::ResourceCast

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 187 · function

```
TD3D11ResourceTraits<TRHIType>::TConcreteType * FD3D11DynamicRHI::ResourceCast(TRHIType * Resource)
```

AST · строки 187–190

```
189 Возвращает static_cast<typename TD3D11ResourceTraits<TRHIType>::TConcreteType*>(Resource)
```

<a id="sym-1603864"></a>

## FD3D11DynamicRHI::ResourceCast

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 192 · function

```
FD3D11Texture * FD3D11DynamicRHI::ResourceCast(FRHITexture * Texture)
```

AST · строки 192–203

```
194 Если (!Texture)
196   Возвращает nullptr
199 Объявляет — FD3D11Texture* Result = static_cast<FD3D11Texture*>(Texture->GetTextureBaseRHI());
200 Вызывает check(Result)
202 Возвращает Result
```

<a id="sym-1603865"></a>

## FD3D11DynamicRHI::BindUniformBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 206 · prototype

```
void FD3D11DynamicRHI::BindUniformBuffer(uint32 BufferIndex,FRHIUniformBuffer * BufferRHI)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603679)

<a id="sym-1603866"></a>

## FD3D11DynamicRHI::ApplyStaticUniformBuffers

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 209 · prototype

```
void FD3D11DynamicRHI::ApplyStaticUniformBuffers(TRHIShader * Shader)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603680)

<a id="sym-1603867"></a>

## FD3D11DynamicRHI::SetShaderParametersCommon

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 212 · prototype

```
void FD3D11DynamicRHI::SetShaderParametersCommon(FD3D11ConstantBuffer * StageConstantBuffer,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603699)

<a id="sym-1603868"></a>

## FD3D11DynamicRHI::SetShaderUnbindsCommon

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 215 · prototype

```
void FD3D11DynamicRHI::SetShaderUnbindsCommon(TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603702)

<a id="sym-1603869"></a>

## FD3D11DynamicRHI::GetQueryData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 226 · prototype

```
bool FD3D11DynamicRHI::GetQueryData(ID3D11Query * Query,void * Data,SIZE_T DataSize,bool bTimestamp,bool bWait)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603811)

Комментарий исходника

```
Reads a D3D query's data into the provided buffer.
@param Query - The D3D query to read data from.
@param Data - The buffer to read the data into.
@param DataSize - The size of the buffer.
@param QueryType e.g. RQT_Occlusion or RQT_AbsoluteTime
@param bWait - If true, it will wait for the query to finish.
@return true if the query finished.
```

<a id="sym-1603870"></a>

## FD3D11DynamicRHI::RHICreateSamplerState

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 228 · prototype

```
FSamplerStateRHIRef FD3D11DynamicRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604143)

<a id="sym-1603871"></a>

## FD3D11DynamicRHI::RHICreateRasterizerState

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 229 · prototype

```
FRasterizerStateRHIRef FD3D11DynamicRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604144)

<a id="sym-1603872"></a>

## FD3D11DynamicRHI::RHICreateDepthStencilState

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 230 · prototype

```
FDepthStencilStateRHIRef FD3D11DynamicRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604145)

<a id="sym-1603873"></a>

## FD3D11DynamicRHI::RHICreateBlendState

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 231 · prototype

```
FBlendStateRHIRef FD3D11DynamicRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604146)

<a id="sym-1603874"></a>

## FD3D11DynamicRHI::RHICreateVertexDeclaration

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 232 · prototype

```
FVertexDeclarationRHIRef FD3D11DynamicRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604315)

<a id="sym-1603875"></a>

## FD3D11DynamicRHI::RHICreatePixelShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 233 · prototype

```
FPixelShaderRHIRef FD3D11DynamicRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604128)

<a id="sym-1603876"></a>

## FD3D11DynamicRHI::RHICreateVertexShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 234 · prototype

```
FVertexShaderRHIRef FD3D11DynamicRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604126)

<a id="sym-1603877"></a>

## FD3D11DynamicRHI::RHICreateGeometryShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 235 · prototype

```
FGeometryShaderRHIRef FD3D11DynamicRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604127)

<a id="sym-1603878"></a>

## FD3D11DynamicRHI::RHICreateComputeShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 236 · prototype

```
FComputeShaderRHIRef FD3D11DynamicRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604129)

<a id="sym-1603879"></a>

## FD3D11DynamicRHI::RHICreateStagingBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 237 · prototype

```
FStagingBufferRHIRef FD3D11DynamicRHI::RHICreateStagingBuffer()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603743)

<a id="sym-1603880"></a>

## FD3D11DynamicRHI::RHICopyToStagingBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 238 · prototype

```
void FD3D11DynamicRHI::RHICopyToStagingBuffer(FRHIBuffer * SourceBuffer,FRHIStagingBuffer * DestinationStagingBuffer,uint32 Offset,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603747)

<a id="sym-1603881"></a>

## FD3D11DynamicRHI::RHICreateGPUFence

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 239 · prototype

```
FGPUFenceRHIRef FD3D11DynamicRHI::RHICreateGPUFence(const FName & Name)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603761)

<a id="sym-1603882"></a>

## FD3D11DynamicRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 240 · prototype

```
void FD3D11DynamicRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * FenceRHI)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603759)

<a id="sym-1603883"></a>

## FD3D11DynamicRHI::RHIWriteGPUFence

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 241 · prototype

```
void FD3D11DynamicRHI::RHIWriteGPUFence(FRHIGPUFence * Fence)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603760)

<a id="sym-1603884"></a>

## FD3D11DynamicRHI::RHILockStagingBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 242 · prototype

```
void * FD3D11DynamicRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603748)

<a id="sym-1603885"></a>

## FD3D11DynamicRHI::RHIUnlockStagingBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 243 · prototype

```
void FD3D11DynamicRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBuffer)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603749)

<a id="sym-1603886"></a>

## FD3D11DynamicRHI::RHICreateBoundShaderState

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 244 · prototype

```
FBoundShaderStateRHIRef FD3D11DynamicRHI::RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604133)

<a id="sym-1603887"></a>

## FD3D11DynamicRHI::RHICreateUniformBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 245 · prototype

```
FUniformBufferRHIRef FD3D11DynamicRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604262)

<a id="sym-1603888"></a>

## FD3D11DynamicRHI::RHIUpdateUniformBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 246 · prototype

```
void FD3D11DynamicRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604265)

<a id="sym-1603889"></a>

## FD3D11DynamicRHI::RHIUpdateAllocationTags

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 249 · prototype

```
void FD3D11DynamicRHI::RHIUpdateAllocationTags(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603837)

<a id="sym-1603890"></a>

## FD3D11DynamicRHI::BeginCreateBufferInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 252 · prototype

```
FD3D11Buffer * FD3D11DynamicRHI::BeginCreateBufferInternal(const FRHIBufferCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603666)

<a id="sym-1603891"></a>

## FD3D11DynamicRHI::FinalizeCreateBufferInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 253 · prototype

```
void FD3D11DynamicRHI::FinalizeCreateBufferInternal(FD3D11Buffer * Buffer,TConstArrayView<uint8> InitialData)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603667)

<a id="sym-1603892"></a>

## FD3D11DynamicRHI::CreateBufferInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 254 · prototype

```
FD3D11Buffer * FD3D11DynamicRHI::CreateBufferInternal(const FRHIBufferCreateDesc & CreateDesc,TConstArrayView<uint8> InitialData)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603668)

<a id="sym-1603893"></a>

## FD3D11DynamicRHI::RHICreateBufferInitializer

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 256 · prototype

```
FRHIBufferInitializer FD3D11DynamicRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603669)

<a id="sym-1603894"></a>

## FD3D11DynamicRHI::RHIReplaceResources

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 258 · prototype

```
void FD3D11DynamicRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603673)

<a id="sym-1603895"></a>

## FD3D11DynamicRHI::LockBuffer_BottomOfPipe

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 259 · prototype

```
void * FD3D11DynamicRHI::LockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603671)

<a id="sym-1603896"></a>

## FD3D11DynamicRHI::UnlockBuffer_BottomOfPipe

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 260 · prototype

```
void FD3D11DynamicRHI::UnlockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603672)

<a id="sym-1603897"></a>

## FD3D11DynamicRHI::RHICalcTexturePlatformSize

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 261 · prototype

```
FRHICalcTextureSizeResult FD3D11DynamicRHI::RHICalcTexturePlatformSize(FRHITextureDesc const & Desc,uint32 FirstMipIndex)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604201)

<a id="sym-1603898"></a>

## FD3D11DynamicRHI::RHIGetTextureMemoryStats

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 262 · prototype

```
void FD3D11DynamicRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604202)

<a id="sym-1603899"></a>

## FD3D11DynamicRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 263 · prototype

```
bool FD3D11DynamicRHI::RHIGetTextureMemoryVisualizeData(FColor * TextureData,int32 SizeX,int32 SizeY,int32 Pitch,int32 PixelSize)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604203)

<a id="sym-1603900"></a>

## FD3D11DynamicRHI::BeginCreateTextureInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 265 · prototype

```
FD3D11Texture * FD3D11DynamicRHI::BeginCreateTextureInternal(const FRHITextureCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604207)

<a id="sym-1603901"></a>

## FD3D11DynamicRHI::FinalizeCreateTexture2DInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 266 · prototype

```
void FD3D11DynamicRHI::FinalizeCreateTexture2DInternal(FD3D11Texture * Texture,TConstArrayView<D3D11_SUBRESOURCE_DATA> InitialData)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604213)

<a id="sym-1603902"></a>

## FD3D11DynamicRHI::FinalizeCreateTexture3DInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 267 · prototype

```
void FD3D11DynamicRHI::FinalizeCreateTexture3DInternal(FD3D11Texture * Texture,TConstArrayView<D3D11_SUBRESOURCE_DATA> InitialData)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604214)

<a id="sym-1603903"></a>

## FD3D11DynamicRHI::FinalizeCreateTextureInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 268 · prototype

```
FD3D11Texture * FD3D11DynamicRHI::FinalizeCreateTextureInternal(FD3D11Texture * Texture,const FRHITextureDesc & InDesc,TConstArrayView<uint8> InitialData)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604216)

<a id="sym-1603904"></a>

## FD3D11DynamicRHI::CreateTextureInternal

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 269 · prototype

```
FD3D11Texture * FD3D11DynamicRHI::CreateTextureInternal(const FRHITextureCreateDesc & CreateDesc,TConstArrayView<uint8> InitialData)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604217)

<a id="sym-1603905"></a>

## FD3D11DynamicRHI::RHICreateTextureInitializer

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 270 · prototype

```
FRHITextureInitializer FD3D11DynamicRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604218)

<a id="sym-1603906"></a>

## FD3D11DynamicRHI::RHIAsyncCreateTexture2D

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 271 · prototype

```
FTextureRHIRef FD3D11DynamicRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604220)

<a id="sym-1603907"></a>

## FD3D11DynamicRHI::RHIComputeMemorySize

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 272 · prototype

```
uint32 FD3D11DynamicRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604221)

<a id="sym-1603908"></a>

## FD3D11DynamicRHI::RHIGetMemoryStats

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 273 · prototype

```
void FD3D11DynamicRHI::RHIGetMemoryStats(FRHIMemoryStats & OutStats)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603836)

<a id="sym-1603909"></a>

## FD3D11DynamicRHI::RHILockTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 275 · prototype

```
FRHILockTextureResult FD3D11DynamicRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604225)

<a id="sym-1603910"></a>

## FD3D11DynamicRHI::RHIUnlockTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 276 · prototype

```
void FD3D11DynamicRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604226)

<a id="sym-1603911"></a>

## FD3D11DynamicRHI::RHIUpdateTexture2D

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 278 · prototype

```
void FD3D11DynamicRHI::RHIUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604228)

<a id="sym-1603912"></a>

## FD3D11DynamicRHI::RHIUpdateTexture3D

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 279 · prototype

```
void FD3D11DynamicRHI::RHIUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604230)

<a id="sym-1603913"></a>

## FD3D11DynamicRHI::RHIBindDebugLabelName

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 280 · prototype

```
void FD3D11DynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604233)

<a id="sym-1603914"></a>

## FD3D11DynamicRHI::RHIBindDebugLabelName

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 281 · prototype

```
void FD3D11DynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603675)

<a id="sym-1603915"></a>

## FD3D11DynamicRHI::RHIBindDebugLabelName

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 282 · prototype

```
void FD3D11DynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIUnorderedAccessView * UnorderedAccessViewRHI,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604252)

<a id="sym-1603916"></a>

## FD3D11DynamicRHI::RHIReadSurfaceData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 283 · prototype

```
void FD3D11DynamicRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604106)

<a id="sym-1603917"></a>

## FD3D11DynamicRHI::RHIReadSurfaceData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 284 · prototype

```
void FD3D11DynamicRHI::RHIReadSurfaceData(FRHITexture * TextureRHI,FIntRect InRect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604111)

<a id="sym-1603918"></a>

## FD3D11DynamicRHI::RHIMapStagingSurface

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 285 · prototype

```
void FD3D11DynamicRHI::RHIMapStagingSurface(FRHITexture * Texture,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex=0)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604108)

<a id="sym-1603919"></a>

## FD3D11DynamicRHI::RHIUnmapStagingSurface

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 286 · prototype

```
void FD3D11DynamicRHI::RHIUnmapStagingSurface(FRHITexture * Texture,uint32 GPUIndex=0)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604109)

<a id="sym-1603920"></a>

## FD3D11DynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 287 · prototype

```
void FD3D11DynamicRHI::RHIReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604110)

<a id="sym-1603921"></a>

## FD3D11DynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 288 · prototype

```
void FD3D11DynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604112)

<a id="sym-1603922"></a>

## FD3D11DynamicRHI::RHICreateRenderQuery

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 289 · prototype

```
FRenderQueryRHIRef FD3D11DynamicRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603801)

<a id="sym-1603923"></a>

## FD3D11DynamicRHI::RHIGetRenderQueryResult

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 290 · prototype

```
bool FD3D11DynamicRHI::RHIGetRenderQueryResult(FRHIRenderQuery * RenderQuery,uint64 & OutResult,bool bWait,uint32 GPUIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603805)

<a id="sym-1603924"></a>

## FD3D11DynamicRHI::RHIGetViewportBackBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 291 · prototype

```
FTextureRHIRef FD3D11DynamicRHI::RHIGetViewportBackBuffer(FRHIViewport * Viewport)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604335)

<a id="sym-1603925"></a>

## FD3D11DynamicRHI::RHIAliasTextureResources

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 292 · prototype

```
void FD3D11DynamicRHI::RHIAliasTextureResources(FTextureRHIRef & DestTexture,FTextureRHIRef & SrcTexture)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604243)

<a id="sym-1603926"></a>

## FD3D11DynamicRHI::RHICreateAliasedTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 293 · prototype

```
FTextureRHIRef FD3D11DynamicRHI::RHICreateAliasedTexture(FTextureRHIRef & SourceTexture)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604244)

<a id="sym-1603927"></a>

## FD3D11DynamicRHI::RHICreateViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 294 · prototype

```
FViewportRHIRef FD3D11DynamicRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604330)

<a id="sym-1603928"></a>

## FD3D11DynamicRHI::RHIResizeViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 295 · prototype

```
void FD3D11DynamicRHI::RHIResizeViewport(FRHIViewport * Viewport,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604331)

<a id="sym-1603929"></a>

## FD3D11DynamicRHI::RHIHandleDisplayChange

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 296 · prototype

```
void FD3D11DynamicRHI::RHIHandleDisplayChange()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604364)

<a id="sym-1603930"></a>

## FD3D11DynamicRHI::RHITick

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 297 · prototype

```
void FD3D11DynamicRHI::RHITick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604332)

<a id="sym-1603931"></a>

## FD3D11DynamicRHI::RHIBlockUntilGPUIdle

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 298 · prototype

```
void FD3D11DynamicRHI::RHIBlockUntilGPUIdle()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603730)

<a id="sym-1603932"></a>

## FD3D11DynamicRHI::RHIGetAvailableResolutions

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 299 · prototype

```
bool FD3D11DynamicRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604383)

<a id="sym-1603933"></a>

## FD3D11DynamicRHI::RHIGetAvailableResolutionsForDisplay

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 300 · prototype

```
bool FD3D11DynamicRHI::RHIGetAvailableResolutionsForDisplay(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate,void * NativeMonitorHandle)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604384)

<a id="sym-1603934"></a>

## FD3D11DynamicRHI::RHIGetSupportedResolution

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 301 · prototype

```
void FD3D11DynamicRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603774)

<a id="sym-1603935"></a>

## FD3D11DynamicRHI::RHIGetNativeDevice

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 302 · prototype

```
void * FD3D11DynamicRHI::RHIGetNativeDevice()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603784)

<a id="sym-1603936"></a>

## FD3D11DynamicRHI::RHIGetNativeCommandBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 303 · prototype

```
void * FD3D11DynamicRHI::RHIGetNativeCommandBuffer()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603785)

<a id="sym-1603937"></a>

## FD3D11DynamicRHI::RHIGetDefaultContext

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 304 · prototype

```
class:IRHICommandContext * FD3D11DynamicRHI::RHIGetDefaultContext()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603732)

<a id="sym-1603938"></a>

## FD3D11DynamicRHI::RHIGetCommandContext

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 305 · prototype

```
IRHIComputeContext * FD3D11DynamicRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603733)

<a id="sym-1603939"></a>

## FD3D11DynamicRHI::RHIFinalizeContexts

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 306 · prototype

```
FRHIFinalizeContextsResult FD3D11DynamicRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603735)

<a id="sym-1603940"></a>

## FD3D11DynamicRHI::RHISubmitCommandLists

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 307 · prototype

```
void FD3D11DynamicRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603736)

<a id="sym-1603941"></a>

## FD3D11DynamicRHI::RHICreateShaderResourceView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 310 · prototype

```
FShaderResourceViewRHIRef FD3D11DynamicRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604122)

Комментарий исходника

```
SRV / UAV creation functions
```

<a id="sym-1603942"></a>

## FD3D11DynamicRHI::RHICreateUnorderedAccessView

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 311 · prototype

```
FUnorderedAccessViewRHIRef FD3D11DynamicRHI::RHICreateUnorderedAccessView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604251)

<a id="sym-1603943"></a>

## FD3D11DynamicRHI::RHISetComputeShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 313 · prototype

```
void FD3D11DynamicRHI::RHISetComputeShader(FRHIComputeShader * ComputeShader)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603683)

<a id="sym-1603944"></a>

## FD3D11DynamicRHI::RHIDispatchComputeShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 314 · prototype

```
void FD3D11DynamicRHI::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603684)

<a id="sym-1603945"></a>

## FD3D11DynamicRHI::RHIDispatchIndirectComputeShader

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 315 · prototype

```
void FD3D11DynamicRHI::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603685)

<a id="sym-1603946"></a>

## FD3D11DynamicRHI::RHISetMultipleViewports

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 316 · prototype

```
void FD3D11DynamicRHI::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604130)

<a id="sym-1603947"></a>

## FD3D11DynamicRHI::RHIClearUAVFloat

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 317 · prototype

```
void FD3D11DynamicRHI::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604255)

<a id="sym-1603948"></a>

## FD3D11DynamicRHI::RHIClearUAVUint

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 318 · prototype

```
void FD3D11DynamicRHI::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604256)

<a id="sym-1603949"></a>

## FD3D11DynamicRHI::RHICopyTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 319 · prototype

```
void FD3D11DynamicRHI::RHICopyTexture(FRHITexture * SourceTexture,FRHITexture * DestTexture,const FRHICopyTextureInfo & CopyInfo)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604245)

<a id="sym-1603950"></a>

## FD3D11DynamicRHI::RHICopyBufferRegion

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 320 · prototype

```
void FD3D11DynamicRHI::RHICopyBufferRegion(FRHIBuffer * DestBuffer,uint64 DstOffset,FRHIBuffer * SourceBuffer,uint64 SrcOffset,uint64 NumBytes)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604246)

<a id="sym-1603951"></a>

## FD3D11DynamicRHI::RHICreateTransition

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 321 · prototype

```
void FD3D11DynamicRHI::RHICreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603739)

<a id="sym-1603952"></a>

## FD3D11DynamicRHI::RHIReleaseTransition

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 322 · prototype

```
void FD3D11DynamicRHI::RHIReleaseTransition(FRHITransition * Transition)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603740)

<a id="sym-1603953"></a>

## FD3D11DynamicRHI::RHIBeginTransitions

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 323 · prototype

```
void FD3D11DynamicRHI::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603741)

<a id="sym-1603954"></a>

## FD3D11DynamicRHI::RHIEndTransitions

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 324 · prototype

```
void FD3D11DynamicRHI::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603742)

<a id="sym-1603955"></a>

## FD3D11DynamicRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 326 · prototype

```
void FD3D11DynamicRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603802)

<a id="sym-1603956"></a>

## FD3D11DynamicRHI::RHIBeginRenderQuery

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 327 · prototype

```
void FD3D11DynamicRHI::RHIBeginRenderQuery(FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603803)

<a id="sym-1603957"></a>

## FD3D11DynamicRHI::RHIEndRenderQuery

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 328 · prototype

```
void FD3D11DynamicRHI::RHIEndRenderQuery(FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603804)

<a id="sym-1603958"></a>

## FD3D11DynamicRHI::RHIEndDrawingViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 330 · prototype

```
void FD3D11DynamicRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * Viewport,const FRHIPresentArgs & PresentArgs)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604333)

<a id="sym-1603959"></a>

## FD3D11DynamicRHI::RHIEndFrame

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 331 · prototype

```
void FD3D11DynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603815)

<a id="sym-1603960"></a>

## FD3D11DynamicRHI::RHISetStreamSource

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 332 · prototype

```
void FD3D11DynamicRHI::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBuffer,uint32 Offset)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603677)

<a id="sym-1603961"></a>

## FD3D11DynamicRHI::RHISetRasterizerState

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 333 · prototype

```
void FD3D11DynamicRHI::RHISetRasterizerState(FRHIRasterizerState * NewState)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603678)

<a id="sym-1603962"></a>

## FD3D11DynamicRHI::RHISetViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 334 · prototype

```
void FD3D11DynamicRHI::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603686)

<a id="sym-1603963"></a>

## FD3D11DynamicRHI::RHISetStereoViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 335 · prototype

```
void FD3D11DynamicRHI::RHISetStereoViewport(float LeftMinX,float RightMinX,float LeftMinY,float RightMinY,float MinZ,float LeftMaxX,float RightMaxX,float LeftMaxY,float RightMaxY,float MaxZ)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603688)

<a id="sym-1603964"></a>

## FD3D11DynamicRHI::RHISetScissorRect

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 336 · prototype

```
void FD3D11DynamicRHI::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603689)

<a id="sym-1603965"></a>

## FD3D11DynamicRHI::RHISetBoundShaderState

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 337 · prototype

```
void FD3D11DynamicRHI::RHISetBoundShaderState(FRHIBoundShaderState * BoundShaderState)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603690)

<a id="sym-1603966"></a>

## FD3D11DynamicRHI::RHISetGraphicsPipelineState

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 338 · prototype

```
void FD3D11DynamicRHI::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsState,uint32 StencilRef,bool bApplyAdditionalState)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603682)

<a id="sym-1603967"></a>

## FD3D11DynamicRHI::RHISetStaticUniformBuffers

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 339 · prototype

```
void FD3D11DynamicRHI::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603691)

<a id="sym-1603968"></a>

## FD3D11DynamicRHI::RHISetStaticUniformBuffer

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 340 · prototype

```
void FD3D11DynamicRHI::RHISetStaticUniformBuffer(FUniformBufferStaticSlot Slot,FRHIUniformBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603692)

<a id="sym-1603969"></a>

## FD3D11DynamicRHI::RHISetShaderParameters

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 341 · prototype

```
void FD3D11DynamicRHI::RHISetShaderParameters(FRHIComputeShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603700)

<a id="sym-1603970"></a>

## FD3D11DynamicRHI::RHISetShaderParameters

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 342 · prototype

```
void FD3D11DynamicRHI::RHISetShaderParameters(FRHIGraphicsShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603701)

<a id="sym-1603971"></a>

## FD3D11DynamicRHI::RHISetShaderUnbinds

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 343 · prototype

```
void FD3D11DynamicRHI::RHISetShaderUnbinds(FRHIComputeShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603703)

<a id="sym-1603972"></a>

## FD3D11DynamicRHI::RHISetShaderUnbinds

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 344 · prototype

```
void FD3D11DynamicRHI::RHISetShaderUnbinds(FRHIGraphicsShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603704)

<a id="sym-1603973"></a>

## FD3D11DynamicRHI::RHISetDepthStencilState

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 345 · prototype

```
void FD3D11DynamicRHI::RHISetDepthStencilState(FRHIDepthStencilState * NewState,uint32 StencilRef)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603706)

<a id="sym-1603974"></a>

## FD3D11DynamicRHI::RHISetStencilRef

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 346 · prototype

```
void FD3D11DynamicRHI::RHISetStencilRef(uint32 StencilRef)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603707)

<a id="sym-1603975"></a>

## FD3D11DynamicRHI::RHISetBlendState

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 347 · prototype

```
void FD3D11DynamicRHI::RHISetBlendState(FRHIBlendState * NewState,const FLinearColor & BlendFactor)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603708)

<a id="sym-1603976"></a>

## FD3D11DynamicRHI::RHISetBlendFactor

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 348 · prototype

```
void FD3D11DynamicRHI::RHISetBlendFactor(const FLinearColor & BlendFactor)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603709)

<a id="sym-1603977"></a>

## FD3D11DynamicRHI::SetRenderTargets

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 349 · prototype

```
void FD3D11DynamicRHI::SetRenderTargets(uint32 NumSimultaneousRenderTargets,const FRHIRenderTargetView * NewRenderTargets,const FRHIDepthRenderTargetView * NewDepthStencilTarget)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603716)

<a id="sym-1603978"></a>

## FD3D11DynamicRHI::InternalSetUAVCS

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 350 · prototype

```
void FD3D11DynamicRHI::InternalSetUAVCS(uint32 BindIndex,FD3D11UnorderedAccessView * UnorderedAccessViewRHI)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603712)

<a id="sym-1603979"></a>

## FD3D11DynamicRHI::InternalSetUAVVSPS

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 351 · prototype

```
void FD3D11DynamicRHI::InternalSetUAVVSPS(uint32 BindIndex,FD3D11UnorderedAccessView * UnorderedAccessViewRHI)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603713)

<a id="sym-1603980"></a>

## FD3D11DynamicRHI::SetRenderTargetsAndClear

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 352 · prototype

```
void FD3D11DynamicRHI::SetRenderTargetsAndClear(const FRHISetRenderTargetsInfo & RenderTargetsInfo)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603717)

<a id="sym-1603981"></a>

## FD3D11DynamicRHI::RHIDrawPrimitive

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 353 · prototype

```
void FD3D11DynamicRHI::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603725)

<a id="sym-1603982"></a>

## FD3D11DynamicRHI::RHIDrawPrimitiveIndirect

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 354 · prototype

```
void FD3D11DynamicRHI::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603726)

<a id="sym-1603983"></a>

## FD3D11DynamicRHI::RHIDrawIndexedPrimitive

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 355 · prototype

```
void FD3D11DynamicRHI::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBuffer,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603727)

<a id="sym-1603984"></a>

## FD3D11DynamicRHI::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 356 · prototype

```
void FD3D11DynamicRHI::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603728)

<a id="sym-1603985"></a>

## FD3D11DynamicRHI::RHIEnableDepthBoundsTest

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 357 · function

```
void FD3D11DynamicRHI::RHIEnableDepthBoundsTest(bool bEnable)
```

AST · строки 357–363

```
359 Если (GSupportsDepthBoundsTest && StateCache.bDepthBoundsEnabled != bEnable)
361   Вызывает EnableDepthBoundsTest(bEnable, 0.0f, 1.0f)
```

<a id="sym-1603986"></a>

## FD3D11DynamicRHI::RHISetDepthBounds

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 364 · function

```
void FD3D11DynamicRHI::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

AST · строки 364–370

```
366 Если (GSupportsDepthBoundsTest && (StateCache.DepthBoundsMin != MinDepth || StateCache.DepthBoundsMax != MaxDepth))
368   Вызывает EnableDepthBoundsTest(true, MinDepth, MaxDepth)
```

<a id="sym-1603987"></a>

## FD3D11DynamicRHI::RHIBeginBreadcrumbGPU

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 372 · prototype

```
void FD3D11DynamicRHI::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603771)

<a id="sym-1603988"></a>

## FD3D11DynamicRHI::RHIEndBreadcrumbGPU

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 373 · prototype

```
void FD3D11DynamicRHI::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603773)

<a id="sym-1603989"></a>

## FD3D11DynamicRHI::PollQueryResults

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 376 · prototype

```
void FD3D11DynamicRHI::PollQueryResults()
```

[Разбор связанной реализации](symbols-1604.md#sym-1603809)

<a id="sym-1603990"></a>

## FD3D11DynamicRHI::PollQueryResultsForEndFrame

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 377 · prototype

```
bool FD3D11DynamicRHI::PollQueryResultsForEndFrame(FD3D11RenderQuery * Query)
```

[Разбор связанной реализации](symbols-1604.md#sym-1603810)

<a id="sym-1603991"></a>

## FD3D11DynamicRHI::RHIEndUpdateTexture3D

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 379 · prototype

```
void FD3D11DynamicRHI::RHIEndUpdateTexture3D(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604232)

<a id="sym-1603992"></a>

## FD3D11DynamicRHI::RHIBeginRenderPass

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 381 · prototype

```
void FD3D11DynamicRHI::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604113)

<a id="sym-1603993"></a>

## FD3D11DynamicRHI::RHIEndRenderPass

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 382 · prototype

```
void FD3D11DynamicRHI::RHIEndRenderPass()
```

[Разбор связанной реализации](symbols-1605.md#sym-1604114)

<a id="sym-1603994"></a>

## FD3D11DynamicRHI::ResolveTexture

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 384 · prototype

```
void FD3D11DynamicRHI::ResolveTexture(UE::RHICore::FResolveTextureInfo Info)
```

[Разбор связанной реализации](symbols-1605.md#sym-1604116)

<a id="sym-1603995"></a>

## FD3D11DynamicRHI::RHIGetDevice

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 387 · prototype

```
ID3D11Device * FD3D11DynamicRHI::RHIGetDevice() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603838)

Комментарий исходника

```
ID3D11DynamicRHI interface
```

<a id="sym-1603996"></a>

## FD3D11DynamicRHI::RHIGetDeviceContext

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 388 · prototype

```
ID3D11DeviceContext * FD3D11DynamicRHI::RHIGetDeviceContext() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603839)

<a id="sym-1603997"></a>

## FD3D11DynamicRHI::RHIGetAdapter

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 389 · prototype

```
IDXGIAdapter * FD3D11DynamicRHI::RHIGetAdapter() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603840)

<a id="sym-1603998"></a>

## FD3D11DynamicRHI::RHIGetSwapChain

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 390 · prototype

```
IDXGISwapChain * FD3D11DynamicRHI::RHIGetSwapChain(FRHIViewport * InViewport) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603842)

<a id="sym-1603999"></a>

## FD3D11DynamicRHI::RHIGetSingletonViewport

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 391 · prototype

```
FRHIViewport * FD3D11DynamicRHI::RHIGetSingletonViewport() const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603841)

<a id="sym-1604000"></a>

## FD3D11DynamicRHI::RHIGetSwapChainFormat

Source/Runtime/Windows/D3D11RHI/Private/D3D11RHIPrivate.h, строка 392 · prototype

```
DXGI_FORMAT FD3D11DynamicRHI::RHIGetSwapChainFormat(EPixelFormat InFormat) const
```

[Разбор связанной реализации](symbols-1604.md#sym-1603843)

