# Записи 1455001–1456000

[По модулям](README.md) · [Предыдущий том](symbols-1455.md) · [Следующий том](symbols-1457.md)

<a id="sym-1455001"></a>

## __anon60d683990111::GetTerrainExpandPatchCount

Source/Runtime/Landscape/Public/LandscapeLight.h, строка 152 · function

```
float __anon60d683990111::GetTerrainExpandPatchCount(float LightMapRes,int32 & X,int32 & Y,int32 ComponentSize,int32 LightmapSize,int32 & DesiredSize,uint32 LightingLOD)
```

AST · строки 152–189

```
154 Если (LightMapRes <= 0)
154   Возвращает 0.f
157 Объявляет — const int32 PixelPaddingX = GPixelFormats[PF_DXT1].BlockSizeX;
158 Объявляет — const int32 PixelPaddingY = GPixelFormats[PF_DXT1].BlockSizeY;
159 Объявляет — const int32 PatchExpandCountX = static_cast<int32>(LightMapRes >= 1.f ? PixelPaddingX / LightMapRes : PixelPaddingX);
160 Объявляет — const int32 PatchExpandCountY = static_cast<int32>(LightMapRes >= 1.f ? PixelPaddingY / LightMapRes : PixelPaddingY);
162 Записывает в X значение FMath::Max<int32>(1, PatchExpandCountX >> LightingLOD)
163 Записывает в Y значение FMath::Max<int32>(1, PatchExpandCountY >> LightingLOD)
165 Записывает в DesiredSize значение (LightMapRes >= 1.f) ? FMath::Min<int32>((int32)((ComponentSize + 1) * LightMapRes), 4096) : FMath::Min<int32>((int32)((LightmapSize)* LightMapRes), 4096)
166 Объявляет — int32 CurrentSize = (LightMapRes >= 1.f) ? FMath::Min<int32>((int32)((2 * (X << LightingLOD) + ComponentSize + 1) * LightMapRes), 4096) : FMath::Min<int32>((int32)((2 * (X << LightingLOD) + LightmapSize) * LightMapRes), 4096);
169 Если (CurrentSize > DesiredSize)
172   Объявляет — int32 PriorSize = DesiredSize;
173   Цикл с условием — while (DesiredSize > 0)
175     Записывает в PriorSize значение DesiredSize
176     Записывает в DesiredSize значение DesiredSize & ~(DesiredSize & ~(DesiredSize - 1))
179   Записывает в DesiredSize значение PriorSize << 1
180   Если (CurrentSize * CurrentSize <= ((PriorSize * PriorSize) << 1))
182     Записывает в DesiredSize значение PriorSize
186 Объявляет — const float DestSize = FMath::Floor(static_cast<float>(DesiredSize) / CurrentSize * (ComponentSize*LightMapRes));
187 Объявляет — const float LightMapRatio = DestSize / (ComponentSize*LightMapRes) * CurrentSize / DesiredSize;
188 Возвращает LightMapRatio
```

<a id="sym-1455002"></a>

## UE::Landscape::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Landscape/Public/LandscapeModule.h, строка 15 · prototype

```
UE::Landscape::DECLARE_DELEGATE_RetVal_OneParam(FPrimitiveSceneProxy *,FCreateLandscapeComponentSceneProxyDelegate,ULandscapeComponent *)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FPrimitiveSceneProxy *,FCreateLandscapeComponentSceneProxyDelegate,ULandscapeComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1455003"></a>

## UE::Landscape::DECLARE_DELEGATE_TwoParams

Source/Runtime/Landscape/Public/LandscapeModule.h, строка 16 · prototype

```
UE::Landscape::DECLARE_DELEGATE_TwoParams(FSetupLandscapePSOPrecacheVertexFactoryDataListDelegate,ULandscapeComponent *,FPSOPrecacheVertexFactoryDataList &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetupLandscapePSOPrecacheVertexFactoryDataListDelegate,ULandscapeComponent *,FPSOPrecacheVertexFactoryDataList &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1455004"></a>

## ILandscapeModule::GetLandscapeSceneViewExtension

Source/Runtime/Landscape/Public/LandscapeModule.h, строка 25 · prototype

```
TSharedPtr<FLandscapeSceneViewExtension,ESPMode::ThreadSafe> ILandscapeModule::GetLandscapeSceneViewExtension() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1455005"></a>

## ILandscapeModule::SetLandscapeEditorServices

Source/Runtime/Landscape/Public/LandscapeModule.h, строка 27 · prototype

```
void ILandscapeModule::SetLandscapeEditorServices(ILandscapeEditorServices * InLandscapeEditorServices)
```

Явное объявление · строки 27–27

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1455006"></a>

## ILandscapeModule::GetLandscapeEditorServices

Source/Runtime/Landscape/Public/LandscapeModule.h, строка 28 · prototype

```
ILandscapeEditorServices * ILandscapeModule::GetLandscapeEditorServices() const
```

Явное объявление · строки 28–28

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1455007"></a>

## ILandscapeModule::SetCreateLandscapeComponentSceneProxyDelegate

Source/Runtime/Landscape/Public/LandscapeModule.h, строка 29 · prototype

```
void ILandscapeModule::SetCreateLandscapeComponentSceneProxyDelegate(const UE::Landscape::FCreateLandscapeComponentSceneProxyDelegate & InDelegate)
```

Явное объявление · строки 29–29

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1455008"></a>

## ILandscapeModule::GetCreateLandscapeComponentSceneProxyDelegate

Source/Runtime/Landscape/Public/LandscapeModule.h, строка 30 · prototype

```
const UE::Landscape::FCreateLandscapeComponentSceneProxyDelegate & ILandscapeModule::GetCreateLandscapeComponentSceneProxyDelegate() const
```

Явное объявление · строки 30–30

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1455009"></a>

## ILandscapeModule::SetSetupLandscapePSOPrecacheVertexFactoryDataListDelegate

Source/Runtime/Landscape/Public/LandscapeModule.h, строка 32 · prototype

```
void ILandscapeModule::SetSetupLandscapePSOPrecacheVertexFactoryDataListDelegate(const UE::Landscape::FSetupLandscapePSOPrecacheVertexFactoryDataListDelegate & InDelegate)
```

Явное объявление · строки 32–32

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1455010"></a>

## ILandscapeModule::GetSetupLandscapePSOPrecacheVertexFactoryDataListDelegate

Source/Runtime/Landscape/Public/LandscapeModule.h, строка 33 · prototype

```
const UE::Landscape::FSetupLandscapePSOPrecacheVertexFactoryDataListDelegate & ILandscapeModule::GetSetupLandscapePSOPrecacheVertexFactoryDataListDelegate() const
```

Явное объявление · строки 33–33

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1455011"></a>

## FLandscapeNotification::__anoncfb3a3480102

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 31 · function

```
FLandscapeNotification::__anoncfb3a3480102()
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Возвращает true
```

<a id="sym-1455012"></a>

## FLandscapeNotification::__anoncfb3a3480202

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 31 · function

```
FLandscapeNotification::__anoncfb3a3480202(FText& InText)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Пустое тело функции.
```

<a id="sym-1455013"></a>

## FLandscapeNotification::FLandscapeNotification

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 31 · prototype

```
FLandscapeNotification::FLandscapeNotification(const TWeakObjectPtr<ALandscape> & InLandscape,ELandscapeNotificationType InNotificationType,FConditionCallback InConditionCallback=FConditionCallback ([](){}),FUpdateTextCallback InUpdateTextCallback=[](FText & InText){})
```

[Разбор связанной реализации](symbols-1454.md#sym-1453655)

Комментарий исходника

```
Constructs a notification which is expected to have a longer lifetime and behave in a dynamic way.

@param InLandscape - The landscape actor associated with this notification.
@param InNotificationType - The type of notification which determines its display priority.
@param InConditionCallback - Lambda used to conditionally determine whether this notification should be displayed per tick.
@param InUpdateTextCallback - Lambda used to construct notification text when the text can change (e.g. displaying the value of a variable).
```

<a id="sym-1455014"></a>

## FLandscapeNotification::~FLandscapeNotification

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 32 · prototype

```
FLandscapeNotification::~FLandscapeNotification()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1455015"></a>

## FLandscapeNotification::operator ==

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 34 · prototype

```
bool FLandscapeNotification::operator ==(const FLandscapeNotification & Other) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453656)

<a id="sym-1455016"></a>

## FLandscapeNotification::operator <

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 35 · prototype

```
bool FLandscapeNotification::operator <(const FLandscapeNotification & Other) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453657)

<a id="sym-1455017"></a>

## FLandscapeNotification::GetLandscape

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 37 · function

```
TWeakObjectPtr<ALandscape> FLandscapeNotification::GetLandscape() const
```

AST · строки 37–37

```
37 Возвращает Landscape
```

<a id="sym-1455018"></a>

## FLandscapeNotification::GetNotificationType

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 38 · function

```
ELandscapeNotificationType FLandscapeNotification::GetNotificationType() const
```

AST · строки 38–38

```
38 Возвращает NotificationType
```

<a id="sym-1455019"></a>

## FLandscapeNotification::ShouldShowNotification

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 41 · prototype

```
bool FLandscapeNotification::ShouldShowNotification() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453658)

Комментарий исходника

```
Public wrappers for the callback functions.
```

<a id="sym-1455020"></a>

## FLandscapeNotification::SetNotificationText

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 42 · prototype

```
void FLandscapeNotification::SetNotificationText()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453659)

<a id="sym-1455021"></a>

## FLandscapeNotification::FLandscapeNotification

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 45 · prototype

```
FLandscapeNotification::FLandscapeNotification()
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1455022"></a>

## FLandscapeNotificationManager::~FLandscapeNotificationManager

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 71 · prototype

```
FLandscapeNotificationManager::~FLandscapeNotificationManager()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453660)

<a id="sym-1455023"></a>

## FLandscapeNotificationManager::Tick

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 73 · prototype

```
void FLandscapeNotificationManager::Tick()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453661)

<a id="sym-1455024"></a>

## FLandscapeNotificationManager::RegisterNotification

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 75 · prototype

```
void FLandscapeNotificationManager::RegisterNotification(const TWeakPtr<FLandscapeNotification> & InNotification)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453666)

<a id="sym-1455025"></a>

## FLandscapeNotificationManager::UnregisterNotification

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 76 · prototype

```
void FLandscapeNotificationManager::UnregisterNotification(const TWeakPtr<FLandscapeNotification> & InNotification)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453667)

<a id="sym-1455026"></a>

## FLandscapeNotificationManager::ShowNotificationItem

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 79 · prototype

```
void FLandscapeNotificationManager::ShowNotificationItem(const FText & InText)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453668)

<a id="sym-1455027"></a>

## FLandscapeNotificationManager::HideNotificationItem

Source/Runtime/Landscape/Public/LandscapeNotification.h, строка 80 · prototype

```
void FLandscapeNotificationManager::HideNotificationItem()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453669)

<a id="sym-1455028"></a>

## UE::Landscape::NeedsFixedGridVertexFactory

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 94 · prototype

```
bool UE::Landscape::NeedsFixedGridVertexFactory(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453721)

<a id="sym-1455029"></a>

## UE::Landscape::ShouldBuildGrassMapRenderingResources

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 95 · prototype

```
bool UE::Landscape::ShouldBuildGrassMapRenderingResources()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453722)

<a id="sym-1455030"></a>

## UE::Landscape::UseLandscapeVertexMask

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 96 · prototype

```
bool UE::Landscape::UseLandscapeVertexMask()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453723)

<a id="sym-1455031"></a>

## UE::Landscape::GetLandscapePSOPrecacheProxyCreationStrategy

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 97 · prototype

```
EPSOPrecacheProxyCreationStrategy UE::Landscape::GetLandscapePSOPrecacheProxyCreationStrategy()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453724)

<a id="sym-1455032"></a>

## FLandscapeVertexFactoryVertexShaderParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 166 · prototype

```
FLandscapeVertexFactoryVertexShaderParameters::DECLARE_TYPE_LAYOUT(FLandscapeVertexFactoryVertexShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1455033"></a>

## FLandscapeVertexFactoryVertexShaderParameters::Bind

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 172 · function

```
void FLandscapeVertexFactoryVertexShaderParameters::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 172–174

```
173 Пустое тело функции.
```

<a id="sym-1455034"></a>

## FLandscapeVertexFactoryVertexShaderParameters::GetElementShaderBindings

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 176 · prototype

```
void FLandscapeVertexFactoryVertexShaderParameters::GetElementShaderBindings(const class FSceneInterface * Scene,const FSceneView * InView,const class FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453806)

<a id="sym-1455035"></a>

## FLandscapeVertexFactoryPixelShaderParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 192 · prototype

```
FLandscapeVertexFactoryPixelShaderParameters::DECLARE_TYPE_LAYOUT(FLandscapeVertexFactoryPixelShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1455036"></a>

## FLandscapeVertexFactoryPixelShaderParameters::GetElementShaderBindings

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 194 · prototype

```
void FLandscapeVertexFactoryPixelShaderParameters::GetElementShaderBindings(const class FSceneInterface * Scene,const FSceneView * InView,const class FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453810)

<a id="sym-1455037"></a>

## FLandscapeVertexFactory::FLandscapeVertexFactory

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 217 · prototype

```
FLandscapeVertexFactory::FLandscapeVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453812)

<a id="sym-1455038"></a>

## FLandscapeVertexFactory::~FLandscapeVertexFactory

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 219 · function

```
FLandscapeVertexFactory::~FLandscapeVertexFactory()
```

Передаёт управление ReleaseResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–223

```
222 Вызывает ReleaseResource()
```

<a id="sym-1455039"></a>

## FLandscapeVertexFactory::ShouldCompilePermutation

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 234 · prototype

```
bool FLandscapeVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453813)

Комментарий исходника

```
Should we cache the material's shadertype on this platform with this vertex factory?
```

<a id="sym-1455040"></a>

## FLandscapeVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 239 · prototype

```
void FLandscapeVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453814)

Комментарий исходника

```
Can be overridden by FVertexFactory subclasses to modify their compile environment just before compilation occurs.
```

<a id="sym-1455041"></a>

## FLandscapeVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 244 · prototype

```
void FLandscapeVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453815)

Комментарий исходника

```
Get vertex elements used when during PSO precaching materials using this vertex factory type
```

<a id="sym-1455042"></a>

## FLandscapeVertexFactory::Copy

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 250 · prototype

```
void FLandscapeVertexFactory::Copy(const FLandscapeVertexFactory & Other)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453820)

Комментарий исходника

```
Copy the data from another vertex factory
@param Other - factory to copy from
```

<a id="sym-1455043"></a>

## FLandscapeVertexFactory::InitRHI

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 253 · prototype

```
void FLandscapeVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453811)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1455044"></a>

## FLandscapeVertexFactory::ReleaseResource

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 254 · function

```
void FLandscapeVertexFactory::ReleaseResource()
```

Передаёт управление FVertexFactory::ReleaseResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 254–254

```
254 Вызывает FVertexFactory::ReleaseResource()
```

<a id="sym-1455045"></a>

## FLandscapeVertexFactory::SetData

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 259 · function

```
void FLandscapeVertexFactory::SetData(const FDataType & InData)
```

AST · строки 259–263

```
261 Записывает в Data значение InData
262 Вызывает UpdateRHI(FRHICommandListImmediate::Get())
```

<a id="sym-1455046"></a>

## FLandscapeXYOffsetVertexFactory::FLandscapeXYOffsetVertexFactory

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 276 · function

```
FLandscapeXYOffsetVertexFactory::FLandscapeXYOffsetVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 276–279

```
277 Инициализирует — : FLandscapeVertexFactory(InFeatureLevel)
278 Пустое тело функции.
```

<a id="sym-1455047"></a>

## FLandscapeFixedGridVertexFactory::FLandscapeFixedGridVertexFactory

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 289 · function

```
FLandscapeFixedGridVertexFactory::FLandscapeFixedGridVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 289–292

```
290 Инициализирует — : FLandscapeVertexFactory(InFeatureLevel)
291 Пустое тело функции.
```

<a id="sym-1455048"></a>

## FLandscapeFixedGridVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 294 · prototype

```
void FLandscapeFixedGridVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453822)

<a id="sym-1455049"></a>

## FLandscapeVertexBuffer::FLandscapeVertexBuffer

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 318 · function

```
FLandscapeVertexBuffer::FLandscapeVertexBuffer(FRHICommandListBase & RHICmdList,ERHIFeatureLevel::Type InFeatureLevel,int32 InNumVertices,int32 InSubsectionSizeVerts,int32 InNumSubsections,const FName & InOwnerName)
```

AST · строки 318–326

```
319 Инициализирует — : FeatureLevel(InFeatureLevel) , NumVertices(InNumVertices) , SubsectionSizeVerts(InSubsectionSizeVerts) , NumSubsections(InNumSubsections)
324 Вызывает SetOwnerName(InOwnerName)
325 Вызывает InitResource(RHICmdList)
```

<a id="sym-1455050"></a>

## FLandscapeVertexBuffer::~FLandscapeVertexBuffer

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 329 · function

```
FLandscapeVertexBuffer::~FLandscapeVertexBuffer()
```

Передаёт управление ReleaseResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает ReleaseResource()
```

<a id="sym-1455051"></a>

## FLandscapeVertexBuffer::InitRHI

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 337 · prototype

```
void FLandscapeVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453801)

Комментарий исходника

```
Initialize the RHI for this rendering resource
```

<a id="sym-1455052"></a>

## FLandscapeSharedBuffers::FLandscapeSharedBuffers

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 385 · prototype

```
FLandscapeSharedBuffers::FLandscapeSharedBuffers(FRHICommandListBase & RHICmdList,int32 SharedBuffersKey,int32 SubsectionSizeQuads,int32 NumSubsections,int32 NumRayTracingSections,ERHIFeatureLevel::Type FeatureLevel,const FName & OwnerName=NAME_None)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453804)

<a id="sym-1455053"></a>

## FLandscapeSharedBuffers::CreateIndexBuffers

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 388 · prototype

```
void FLandscapeSharedBuffers::CreateIndexBuffers(FRHICommandListBase & RHICmdList,const FName & OwnerName)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453802)

<a id="sym-1455054"></a>

## FLandscapeSharedBuffers::CreateGrassIndexBuffer

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 391 · prototype

```
void FLandscapeSharedBuffers::CreateGrassIndexBuffer(FRHICommandListBase & RHICmdList,const FName & InOwnerName)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453803)

<a id="sym-1455055"></a>

## FLandscapeSharedBuffers::~FLandscapeSharedBuffers

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 393 · prototype

```
FLandscapeSharedBuffers::~FLandscapeSharedBuffers()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453805)

<a id="sym-1455056"></a>

## FLandscapeSectionInfo::FLandscapeSectionInfo

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 403 · prototype

```
FLandscapeSectionInfo::FLandscapeSectionInfo(const UWorld * InWorld,const FGuid & InLandscapeGuid,const FIntPoint & InComponentBase,uint32 LODGroupKey,uint32 InLandscapeKey)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453881)

<a id="sym-1455057"></a>

## FLandscapeSectionInfo::~FLandscapeSectionInfo

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 404 · prototype

```
FLandscapeSectionInfo::~FLandscapeSectionInfo()
```

Явное объявление · строки 404–404

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1455058"></a>

## FLandscapeSectionInfo::ComputeLODForView

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 406 · prototype

```
float FLandscapeSectionInfo::ComputeLODForView(const FSceneView & InView) const
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1455059"></a>

## FLandscapeSectionInfo::ComputeLODBias

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 407 · prototype

```
float FLandscapeSectionInfo::ComputeLODBias() const
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1455060"></a>

## FLandscapeSectionInfo::GetSectionPriority

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 408 · function

```
int32 FLandscapeSectionInfo::GetSectionPriority() const
```

AST · строки 408–408

```
408 Возвращает INDEX_NONE
```

<a id="sym-1455061"></a>

## FLandscapeSectionInfo::GetPrimitiveSceneInfo

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 409 · prototype

```
const FPrimitiveSceneInfo * FLandscapeSectionInfo::GetPrimitiveSceneInfo() const
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1455062"></a>

## FLandscapeSectionInfo::ComputeSectionResolution

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 412 · function

```
double FLandscapeSectionInfo::ComputeSectionResolution() const
```

AST · строки 412–412

```
412 Возвращает -1.0
```

<a id="sym-1455063"></a>

## FLandscapeSectionInfo::GetSectionBoundsAndLocalToWorld

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 414 · prototype

```
void FLandscapeSectionInfo::GetSectionBoundsAndLocalToWorld(FBoxSphereBounds & LocalBounds,FMatrix & LocalToWorld) const
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1455064"></a>

## FLandscapeSectionInfo::GetSectionCenterAndVectors

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 415 · prototype

```
void FLandscapeSectionInfo::GetSectionCenterAndVectors(FVector & OutSectionCenterWorldSpace,FVector & OutSectionXVectorWorldSpace,FVector & OutSectionYVectorWorldSpace) const
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1455065"></a>

## FLandscapeSectionInfo::GetComponentResolution

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 418 · function

```
int32 FLandscapeSectionInfo::GetComponentResolution() const
```

AST · строки 418–418

```
418 Возвращает -1
```

<a id="sym-1455066"></a>

## FLandscapeSectionInfo::OnRenderCoordsChanged

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 421 · prototype

```
void FLandscapeSectionInfo::OnRenderCoordsChanged(FRHICommandListBase & RHICmdList)
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1455067"></a>

## FLandscapeSectionInfo::ShouldInvalidateShadows

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 423 · function

```
bool FLandscapeSectionInfo::ShouldInvalidateShadows(const FSceneView & InView,float InLODValue,float InLastShadowInvalidationLODValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 423–423

```
423 Возвращает false
```

<a id="sym-1455068"></a>

## FLandscapeSectionInfo::RayTracingNotifyViewDeleted

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 426 · prototype

```
void FLandscapeSectionInfo::RayTracingNotifyViewDeleted(uint32 ViewKey)
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1455069"></a>

## FLandscapeRenderSystem::ComputeLODFromScreenSize

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 465 · prototype

```
float FLandscapeRenderSystem::ComputeLODFromScreenSize(const LODSettingsComponent & InLODSettings,float InScreenSizeSquared)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453737)

<a id="sym-1455070"></a>

## FLandscapeRenderSystem::FLandscapeRenderSystem

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 516 · prototype

```
FLandscapeRenderSystem::FLandscapeRenderSystem(uint32 InLandscapeKey,FSceneInterface * InScene)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453743)

<a id="sym-1455071"></a>

## FLandscapeRenderSystem::~FLandscapeRenderSystem

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 517 · prototype

```
FLandscapeRenderSystem::~FLandscapeRenderSystem()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453744)

<a id="sym-1455072"></a>

## FLandscapeRenderSystem::CreateResources

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 519 · prototype

```
void FLandscapeRenderSystem::CreateResources(FRHICommandListBase & RHICmdList,FLandscapeSectionInfo * SectionInfo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453745)

<a id="sym-1455073"></a>

## FLandscapeRenderSystem::DestroyResources

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 520 · prototype

```
void FLandscapeRenderSystem::DestroyResources(FLandscapeSectionInfo * SectionInfo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453746)

<a id="sym-1455074"></a>

## FLandscapeRenderSystem::RegisterSection

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 522 · prototype

```
void FLandscapeRenderSystem::RegisterSection(FLandscapeSectionInfo * SectionInfo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453749)

<a id="sym-1455075"></a>

## FLandscapeRenderSystem::UnregisterSection

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 523 · prototype

```
void FLandscapeRenderSystem::UnregisterSection(FLandscapeSectionInfo * SectionInfo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453750)

<a id="sym-1455076"></a>

## FLandscapeRenderSystem::IsValidCoord

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 525 · function

```
bool FLandscapeRenderSystem::IsValidCoord(FIntPoint InRenderCoord) const
```

AST · строки 525–529

```
527 Возвращает InRenderCoord.X >= Min.X && InRenderCoord.X < Min.X + Size.X && InRenderCoord.Y >= Min.Y && InRenderCoord.Y < Min.Y + Size.Y
```

<a id="sym-1455077"></a>

## FLandscapeRenderSystem::GetSectionLinearIndex

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 531 · function

```
int32 FLandscapeRenderSystem::GetSectionLinearIndex(FIntPoint InRenderCoord) const
```

AST · строки 531–536

```
533 Вызывает check(IsValidCoord(InRenderCoord))
534 Объявляет — int32 LinearIndex = (InRenderCoord.Y - Min.Y) * Size.X + InRenderCoord.X - Min.X;
535 Возвращает LinearIndex
```

<a id="sym-1455078"></a>

## FLandscapeRenderSystem::ResizeAndMoveTo

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 538 · prototype

```
void FLandscapeRenderSystem::ResizeAndMoveTo(FIntPoint NewMin,FIntPoint NewMax)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453751)

<a id="sym-1455079"></a>

## FLandscapeRenderSystem::ResizeToInclude

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 539 · prototype

```
void FLandscapeRenderSystem::ResizeToInclude(const FIntPoint & NewCoord)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453752)

<a id="sym-1455080"></a>

## FLandscapeRenderSystem::CompactMap

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 540 · prototype

```
void FLandscapeRenderSystem::CompactMap()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453753)

<a id="sym-1455081"></a>

## FLandscapeRenderSystem::AnySectionsInRangeInclusive

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 541 · prototype

```
bool FLandscapeRenderSystem::AnySectionsInRangeInclusive(FIntPoint RangeMin,FIntPoint RangeMax)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453754)

<a id="sym-1455082"></a>

## FLandscapeRenderSystem::SetSectionInfo

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 543 · function

```
void FLandscapeRenderSystem::SetSectionInfo(FIntPoint InRenderCoord,FLandscapeSectionInfo * InSectionInfo)
```

AST · строки 543–549

```
545 Если (IsValidCoord(InRenderCoord))
547   Записывает в SectionInfos[GetSectionLinearIndex(InRenderCoord)] значение InSectionInfo
```

<a id="sym-1455083"></a>

## FLandscapeRenderSystem::GetSectionInfo

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 551 · function

```
FLandscapeSectionInfo * FLandscapeRenderSystem::GetSectionInfo(FIntPoint InRenderCoord)
```

AST · строки 551–558

```
553 Если (IsValidCoord(InRenderCoord))
555   Возвращает SectionInfos[GetSectionLinearIndex(InRenderCoord)]
557 Возвращает nullptr
```

<a id="sym-1455084"></a>

## FLandscapeRenderSystem::GetSectionLODValue

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 560 · prototype

```
float FLandscapeRenderSystem::GetSectionLODValue(const FSceneView & InView,FIntPoint InRenderCoord) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453755)

<a id="sym-1455085"></a>

## FLandscapeRenderSystem::GetCachedSectionLODValues

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 561 · prototype

```
const TResourceArray<float> & FLandscapeRenderSystem::GetCachedSectionLODValues(const FSceneView & InView) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453756)

<a id="sym-1455086"></a>

## FLandscapeRenderSystem::GetSectionLODBias

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 563 · prototype

```
float FLandscapeRenderSystem::GetSectionLODBias(FIntPoint InRenderCoord) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453757)

<a id="sym-1455087"></a>

## FLandscapeRenderSystem::ComputeSectionsLODForView

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 565 · prototype

```
const TResourceArray<float> & FLandscapeRenderSystem::ComputeSectionsLODForView(const FSceneView & InView,UE::Renderer::Private::IShadowInvalidatingInstances * InShadowInvalidatingInstances)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453758)

<a id="sym-1455088"></a>

## FLandscapeRenderSystem::PerformShadowInvalidations

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 566 · prototype

```
void FLandscapeRenderSystem::PerformShadowInvalidations(UE::Renderer::Private::IShadowInvalidatingInstances & InShadowInvalidatingInstances)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453759)

<a id="sym-1455089"></a>

## FLandscapeRenderSystem::FetchHeightmapLODBiases

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 567 · prototype

```
void FLandscapeRenderSystem::FetchHeightmapLODBiases()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453760)

<a id="sym-1455090"></a>

## FLandscapeRenderSystem::UpdateBuffers

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 568 · prototype

```
void FLandscapeRenderSystem::UpdateBuffers(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453761)

<a id="sym-1455091"></a>

## FLandscapeRenderSystem::CreateResources_Internal

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 571 · prototype

```
void FLandscapeRenderSystem::CreateResources_Internal(FRHICommandListBase & RHICmdList,FLandscapeSectionInfo * InSectionInfo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453747)

<a id="sym-1455092"></a>

## FLandscapeRenderSystem::DestroyResources_Internal

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 572 · prototype

```
void FLandscapeRenderSystem::DestroyResources_Internal(FLandscapeSectionInfo * InSectionInfo)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453748)

<a id="sym-1455093"></a>

## FLandscapeLODOverridesCustomRenderPassUserData::IMPLEMENT_CUSTOM_RENDER_PASS_USER_DATA

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 581 · prototype

```
FLandscapeLODOverridesCustomRenderPassUserData::IMPLEMENT_CUSTOM_RENDER_PASS_USER_DATA(FLandscapeLODOverridesCustomRenderPassUserData)
```

[Одноимённые определения макроса](macros.md#macro-635)

<a id="sym-1455094"></a>

## FLandscapeLODOverridesCustomRenderPassUserData::FLandscapeLODOverridesCustomRenderPassUserData

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 583 · function

```
FLandscapeLODOverridesCustomRenderPassUserData::FLandscapeLODOverridesCustomRenderPassUserData(const TMap<uint32,int32> & InLandscapeLODOverrides)
```

AST · строки 583–585

```
584 Инициализирует — : LandscapeLODOverrides(InLandscapeLODOverrides)
585 Пустое тело функции.
```

<a id="sym-1455095"></a>

## FLandscapeLODOverridesCustomRenderPassUserData::GetLandscapeLODOverrides

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 588 · function

```
const TMap<uint32,int32> & FLandscapeLODOverridesCustomRenderPassUserData::GetLandscapeLODOverrides() const
```

Границы Ctags · строки 588–588

```
588 Возвращает LandscapeLODOverrides
```

<a id="sym-1455096"></a>

## FLandscapeSceneViewExtension::FLandscapeSceneViewExtension

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 600 · prototype

```
FLandscapeSceneViewExtension::FLandscapeSceneViewExtension(const FAutoRegister & AutoReg)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453763)

<a id="sym-1455097"></a>

## FLandscapeSceneViewExtension::~FLandscapeSceneViewExtension

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 601 · prototype

```
FLandscapeSceneViewExtension::~FLandscapeSceneViewExtension()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453764)

<a id="sym-1455098"></a>

## FLandscapeSceneViewExtension::BeginRenderViewFamily

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 603 · prototype

```
void FLandscapeSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453765)

<a id="sym-1455099"></a>

## FLandscapeSceneViewExtension::PreRenderViewFamily_RenderThread

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 605 · prototype

```
void FLandscapeSceneViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453766)

<a id="sym-1455100"></a>

## FLandscapeSceneViewExtension::PreRenderView_RenderThread

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 606 · prototype

```
void FLandscapeSceneViewExtension::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453767)

<a id="sym-1455101"></a>

## FLandscapeSceneViewExtension::PreInitViews_RenderThread

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 607 · prototype

```
void FLandscapeSceneViewExtension::PreInitViews_RenderThread(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453769)

<a id="sym-1455102"></a>

## FLandscapeSceneViewExtension::GetLandscapeRenderSystems

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 609 · prototype

```
const TMap<uint32,FLandscapeRenderSystem * > & FLandscapeSceneViewExtension::GetLandscapeRenderSystems()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453772)

<a id="sym-1455103"></a>

## FLandscapeSceneViewExtension::GetLandscapeRenderSystems

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 610 · prototype

```
TArray<FLandscapeRenderSystem * > FLandscapeSceneViewExtension::GetLandscapeRenderSystems(const class FSceneInterface * InScene)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453773)

<a id="sym-1455104"></a>

## FLandscapeSceneViewExtension::GetLandscapeRenderSystem

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 611 · prototype

```
FLandscapeRenderSystem * FLandscapeSceneViewExtension::GetLandscapeRenderSystem(const class FSceneInterface * InScene,uint32 InLandscapeKey)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453774)

<a id="sym-1455105"></a>

## FLandscapeSceneViewExtension::GetNumViewsWithShowCollision

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 612 · function

```
int32 FLandscapeSceneViewExtension::GetNumViewsWithShowCollision() const
```

AST · строки 612–612

```
612 Возвращает NumViewsWithShowCollision
```

<a id="sym-1455106"></a>

## FLandscapeSceneViewExtension::EndFrame_GameThread

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 615 · prototype

```
void FLandscapeSceneViewExtension::EndFrame_GameThread()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453770)

<a id="sym-1455107"></a>

## FLandscapeSceneViewExtension::EndFrame_RenderThread

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 616 · prototype

```
void FLandscapeSceneViewExtension::EndFrame_RenderThread()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453771)

<a id="sym-1455108"></a>

## FLandscapeSceneViewExtension::FLandscapeViewData::FLandscapeViewData

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 622 · prototype

```
FLandscapeSceneViewExtension::FLandscapeViewData::FLandscapeViewData()
```

Явное объявление · строки 622–622

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1455109"></a>

## FLandscapeSceneViewExtension::FLandscapeViewData::FLandscapeViewData

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 623 · prototype

```
FLandscapeSceneViewExtension::FLandscapeViewData::FLandscapeViewData(FSceneView & InView)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453762)

<a id="sym-1455110"></a>

## FLandscapeDebugOptions::FLandscapeDebugOptions

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 643 · prototype

```
FLandscapeDebugOptions::FLandscapeDebugOptions()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453725)

<a id="sym-1455111"></a>

## FLandscapeDebugOptions::Patches

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 652 · prototype

```
void FLandscapeDebugOptions::Patches()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453726)

<a id="sym-1455112"></a>

## FLandscapeDebugOptions::Static

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 653 · prototype

```
void FLandscapeDebugOptions::Static()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453727)

<a id="sym-1455113"></a>

## FLandscapeMeshProxySceneProxy::GetTypeHash

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 664 · prototype

```
SIZE_T FLandscapeMeshProxySceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453895)

<a id="sym-1455114"></a>

## FLandscapeMeshProxySceneProxy::FLandscapeMeshProxySceneProxy

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 666 · prototype

```
FLandscapeMeshProxySceneProxy::FLandscapeMeshProxySceneProxy(UStaticMeshComponent * InComponent,const FGuid & InLandscapeGuid,const TArray<FIntPoint> & InProxySectionsBases,const TArray<FVector> & InProxySectionsCentersLocalSpace,const FVector & InComponentXVector,const FVector & InComponentYVector,const FTransform & LocalToWorld,int32 ComponentResolution,int8 InProxyLOD,uint32 InLODGroupKey,uint32 LandscapeKey)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453892)

<a id="sym-1455115"></a>

## FLandscapeMeshProxySceneProxy::CreateRenderThreadResources

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 667 · prototype

```
void FLandscapeMeshProxySceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453896)

<a id="sym-1455116"></a>

## FLandscapeMeshProxySceneProxy::DestroyRenderThreadResources

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 668 · prototype

```
void FLandscapeMeshProxySceneProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453898)

<a id="sym-1455117"></a>

## FLandscapeMeshProxySceneProxy::OnForceHiddenChanged

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 671 · prototype

```
void FLandscapeMeshProxySceneProxy::OnForceHiddenChanged()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453897)

<a id="sym-1455118"></a>

## FLandscapeMeshProxySceneProxy::RegisterSections

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 674 · prototype

```
void FLandscapeMeshProxySceneProxy::RegisterSections()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453893)

<a id="sym-1455119"></a>

## FLandscapeMeshProxySceneProxy::UnregisterSections

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 675 · prototype

```
void FLandscapeMeshProxySceneProxy::UnregisterSections()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453894)

<a id="sym-1455120"></a>

## FLandscapeComponentSceneProxy::GetTypeHash

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 687 · prototype

```
SIZE_T FLandscapeComponentSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453789)

<a id="sym-1455121"></a>

## FLandscapeComponentSceneProxy::FLandscapeLCI::FLandscapeLCI

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 692 · function

```
FLandscapeComponentSceneProxy::FLandscapeLCI::FLandscapeLCI(const ULandscapeComponent * InComponent,ERHIFeatureLevel::Type FeatureLevel,bool bVFRequiresPrimitiveUniformBuffer)
```

AST · строки 692–716

```
693 Инициализирует — : FLightCacheInterface()
695 Если (InComponent->GetLightmapType() == ELightmapType::ForceVolumetric)
697   Вызывает SetGlobalVolumeLightmap(true)
700 Объявляет — const FMeshMapBuildData* MapBuildData = InComponent->GetMeshMapBuildData();
702 Если (MapBuildData)
704   Вызывает SetLightMap(MapBuildData->LightMap)
705   Вызывает SetShadowMap(MapBuildData->ShadowMap)
706   Вызывает SetResourceCluster(MapBuildData->ResourceCluster)
708   Если (FeatureLevel >= ERHIFeatureLevel::SM5 && !bVFRequiresPrimitiveUniformBuffer)
712     Записывает в bCanUsePrecomputedLightingParametersFromGPUScene значение true
714   Записывает в IrrelevantLights значение MapBuildData->IrrelevantLights
```

<a id="sym-1455122"></a>

## FLandscapeComponentSceneProxy::FLandscapeLCI::GetInteraction

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 719 · prototype

```
FLightInteraction FLandscapeComponentSceneProxy::FLandscapeLCI::GetInteraction(const FLightSceneProxy * LightSceneProxy) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453790)

Комментарий исходника

```
FLightCacheInterface
```

<a id="sym-1455123"></a>

## FLandscapeComponentSceneProxy::~FLandscapeComponentSceneProxy

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 873 · prototype

```
FLandscapeComponentSceneProxy::~FLandscapeComponentSceneProxy()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453785)

<a id="sym-1455124"></a>

## FLandscapeComponentSceneProxy::GetMeshElementForFixedGrid

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 875 · prototype

```
bool FLandscapeComponentSceneProxy::GetMeshElementForFixedGrid(int32 InLodIndex,FMaterialRenderProxy * InMaterialInterface,FMeshBatch & OutMeshBatch,TArray<FLandscapeBatchElementParams> & OutStaticBatchParamArray) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453792)

<a id="sym-1455125"></a>

## FLandscapeComponentSceneProxy::GetStaticMeshElement

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 876 · prototype

```
bool FLandscapeComponentSceneProxy::GetStaticMeshElement(int32 LODIndex,bool bForToolMesh,FMeshBatch & MeshBatch,ArrayType & OutStaticBatchParamArray) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453793)

<a id="sym-1455126"></a>

## FLandscapeComponentSceneProxy::OnForceHiddenChanged

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 878 · prototype

```
void FLandscapeComponentSceneProxy::OnForceHiddenChanged()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453784)

<a id="sym-1455127"></a>

## FLandscapeComponentSceneProxy::FLandscapeComponentSceneProxy

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 882 · prototype

```
FLandscapeComponentSceneProxy::FLandscapeComponentSceneProxy(ULandscapeComponent * InComponent)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453776)

Комментарий исходника

```
constructor
```

<a id="sym-1455128"></a>

## FLandscapeComponentSceneProxy::DrawStaticElements

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 885 · prototype

```
void FLandscapeComponentSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453794)

Комментарий исходника

```
FPrimitiveSceneProxy interface.
```

<a id="sym-1455129"></a>

## FLandscapeComponentSceneProxy::GetDynamicMeshElements

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 886 · prototype

```
void FLandscapeComponentSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453796)

<a id="sym-1455130"></a>

## FLandscapeComponentSceneProxy::ApplyViewDependentMeshArguments

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 887 · prototype

```
void FLandscapeComponentSceneProxy::ApplyViewDependentMeshArguments(const FSceneView & View,FMeshBatch & ViewDependentMeshBatch) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453799)

<a id="sym-1455131"></a>

## FLandscapeComponentSceneProxy::GetMemoryFootprint

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 888 · function

```
uint32 FLandscapeComponentSceneProxy::GetMemoryFootprint() const
```

AST · строки 888–888

```
888 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-1455132"></a>

## FLandscapeComponentSceneProxy::GetViewRelevance

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 889 · prototype

```
FPrimitiveViewRelevance FLandscapeComponentSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453787)

<a id="sym-1455133"></a>

## FLandscapeComponentSceneProxy::CanBeOccluded

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 890 · prototype

```
bool FLandscapeComponentSceneProxy::CanBeOccluded() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453786)

<a id="sym-1455134"></a>

## FLandscapeComponentSceneProxy::GetLightRelevance

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 891 · prototype

```
void FLandscapeComponentSceneProxy::GetLightRelevance(const FLightSceneProxy * LightSceneProxy,bool & bDynamic,bool & bRelevant,bool & bLightMapped,bool & bShadowMapped) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453788)

<a id="sym-1455135"></a>

## FLandscapeComponentSceneProxy::OnTransformChanged

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 892 · prototype

```
void FLandscapeComponentSceneProxy::OnTransformChanged(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453791)

<a id="sym-1455136"></a>

## FLandscapeComponentSceneProxy::CreateRenderThreadResources

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 893 · prototype

```
void FLandscapeComponentSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453780)

<a id="sym-1455137"></a>

## FLandscapeComponentSceneProxy::DestroyRenderThreadResources

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 894 · prototype

```
void FLandscapeComponentSceneProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453783)

<a id="sym-1455138"></a>

## FLandscapeComponentSceneProxy::GetGrassMeshBatch

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 902 · function

```
const FMeshBatch & FLandscapeComponentSceneProxy::GetGrassMeshBatch() const
```

Границы Ctags · строки 902–902

```
902 Возвращает GrassMeshBatch
```

<a id="sym-1455139"></a>

## FLandscapeComponentSceneProxy::HeightfieldHasPendingStreaming

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 905 · prototype

```
bool FLandscapeComponentSceneProxy::HeightfieldHasPendingStreaming() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453868)

Комментарий исходника

```
FLandcapeSceneProxy
```

<a id="sym-1455140"></a>

## FLandscapeComponentSceneProxy::GetHeightfieldRepresentation

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 907 · prototype

```
void FLandscapeComponentSceneProxy::GetHeightfieldRepresentation(UTexture2D * & OutHeightmapTexture,UTexture2D * & OutVisibilityTexture,FHeightfieldComponentDescription & OutDescription) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453869)

<a id="sym-1455141"></a>

## FLandscapeComponentSceneProxy::GetLCIs

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 909 · prototype

```
void FLandscapeComponentSceneProxy::GetLCIs(FLCIArray & LCIs)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453870)

<a id="sym-1455142"></a>

## FLandscapeComponentSceneProxy::GetLightMapResolution

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 912 · function

```
int32 FLandscapeComponentSceneProxy::GetLightMapResolution() const
```

AST · строки 912–912

```
912 Возвращает LightMapResolution
```

<a id="sym-1455143"></a>

## FLandscapeComponentSceneProxy::GetDynamicRayTracingInstances

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 916 · prototype

```
void FLandscapeComponentSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453800)

<a id="sym-1455144"></a>

## FLandscapeComponentSceneProxy::HasRayTracingRepresentation

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 917 · function

```
bool FLandscapeComponentSceneProxy::HasRayTracingRepresentation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 917–917

```
917 Возвращает true
```

<a id="sym-1455145"></a>

## FLandscapeComponentSceneProxy::IsRayTracingRelevant

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 918 · function

```
bool FLandscapeComponentSceneProxy::IsRayTracingRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 918–918

```
918 Возвращает true
```

<a id="sym-1455146"></a>

## FLandscapeComponentSceneProxy::ComputeLODForView

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 922 · prototype

```
float FLandscapeComponentSceneProxy::ComputeLODForView(const FSceneView & InView) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453871)

Комментарий исходника

```
FLandscapeSectionInfo interface
```

<a id="sym-1455147"></a>

## FLandscapeComponentSceneProxy::ComputeLODBias

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 923 · prototype

```
float FLandscapeComponentSceneProxy::ComputeLODBias() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453872)

<a id="sym-1455148"></a>

## FLandscapeComponentSceneProxy::OnRenderCoordsChanged

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 924 · prototype

```
void FLandscapeComponentSceneProxy::OnRenderCoordsChanged(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453874)

<a id="sym-1455149"></a>

## FLandscapeComponentSceneProxy::GetComponentResolution

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 925 · prototype

```
int32 FLandscapeComponentSceneProxy::GetComponentResolution() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453876)

<a id="sym-1455150"></a>

## FLandscapeComponentSceneProxy::ComputeSectionResolution

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 926 · prototype

```
double FLandscapeComponentSceneProxy::ComputeSectionResolution() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453875)

<a id="sym-1455151"></a>

## FLandscapeComponentSceneProxy::GetSectionBoundsAndLocalToWorld

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 927 · prototype

```
void FLandscapeComponentSceneProxy::GetSectionBoundsAndLocalToWorld(FBoxSphereBounds & LocalBounds,FMatrix & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453877)

<a id="sym-1455152"></a>

## FLandscapeComponentSceneProxy::GetSectionCenterAndVectors

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 928 · prototype

```
void FLandscapeComponentSceneProxy::GetSectionCenterAndVectors(FVector & OutSectionCenterWorldSpace,FVector & OutSectionXVectorWorldSpace,FVector & OutSectionYVectorWorldSpace) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453878)

<a id="sym-1455153"></a>

## FLandscapeComponentSceneProxy::GetPrimitiveSceneInfo

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 929 · prototype

```
const FPrimitiveSceneInfo * FLandscapeComponentSceneProxy::GetPrimitiveSceneInfo() const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453873)

<a id="sym-1455154"></a>

## FLandscapeComponentSceneProxy::ShouldInvalidateShadows

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 930 · prototype

```
bool FLandscapeComponentSceneProxy::ShouldInvalidateShadows(const FSceneView & InView,float InLODValue,float InLastShadowInvalidationLODValue) const
```

[Разбор связанной реализации](symbols-1454.md#sym-1453879)

<a id="sym-1455155"></a>

## FLandscapeComponentSceneProxy::RayTracingNotifyViewDeleted

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 933 · prototype

```
void FLandscapeComponentSceneProxy::RayTracingNotifyViewDeleted(uint32 ViewKey)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453880)

<a id="sym-1455156"></a>

## FLandscapeDebugMaterialRenderProxy::FLandscapeDebugMaterialRenderProxy

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 950 · function

```
FLandscapeDebugMaterialRenderProxy::FLandscapeDebugMaterialRenderProxy(const FMaterialRenderProxy * InParent,const UTexture2D * TexR,const UTexture2D * TexG,const UTexture2D * TexB,const FLinearColor & InR,const FLinearColor & InG,const FLinearColor & InB)
```

AST · строки 950–960

```
951 Инициализирует — : FMaterialRenderProxy(InParent->GetMaterialName()), Parent(InParent), RedTexture(TexR), GreenTexture(TexG), BlueTexture(TexB), R(InR), G(InG), B(InB)
960 Пустое тело функции.
```

<a id="sym-1455157"></a>

## FLandscapeDebugMaterialRenderProxy::GetMaterialNoFallback

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 963 · function

```
const FMaterial * FLandscapeDebugMaterialRenderProxy::GetMaterialNoFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetMaterialNoFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 963–966

```
965 Возвращает Parent->GetMaterialNoFallback(InFeatureLevel)
```

<a id="sym-1455158"></a>

## FLandscapeDebugMaterialRenderProxy::GetFallback

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 968 · function

```
const FMaterialRenderProxy * FLandscapeDebugMaterialRenderProxy::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–971

```
970 Возвращает Parent->GetFallback(InFeatureLevel)
```

<a id="sym-1455159"></a>

## FLandscapeDebugMaterialRenderProxy::GetParameterValue

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 973 · function

```
bool FLandscapeDebugMaterialRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 973–1015

```
975 Выбор ветви — switch (Type)
977   Ветка EMaterialParameterType::Vector
978     Если (ParameterInfo.Name == FName("Landscape_RedMask"))
980       Записывает в OutValue значение R
981       Возвращает true
983     Иначе
983       Если (ParameterInfo.Name == FName("Landscape_GreenMask"))
985         Записывает в OutValue значение G
986         Возвращает true
988       Иначе
988         Если (ParameterInfo.Name == FName("Landscape_BlueMask"))
990           Записывает в OutValue значение B
991           Возвращает true
993     Выходит из ближайшего цикла или switch — break;
994   Ветка EMaterialParameterType::Texture
995     Если (ParameterInfo.Name == FName("Landscape_RedTexture"))
997       Записывает в OutValue значение RedTexture
998       Возвращает true
1000     Иначе
1000       Если (ParameterInfo.Name == FName("Landscape_GreenTexture"))
1002         Записывает в OutValue значение GreenTexture
1003         Возвращает true
1005       Иначе
1005         Если (ParameterInfo.Name == FName("Landscape_BlueTexture"))
1007           Записывает в OutValue значение BlueTexture
1008           Возвращает true
1010     Выходит из ближайшего цикла или switch — break;
1011   Ветка default
1012     Выходит из ближайшего цикла или switch — break;
1014 Возвращает Parent->GetParameterValue(Type, ParameterInfo, OutValue, Context)
```

<a id="sym-1455160"></a>

## FLandscapeSelectMaterialRenderProxy::FLandscapeSelectMaterialRenderProxy

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 1025 · function

```
FLandscapeSelectMaterialRenderProxy::FLandscapeSelectMaterialRenderProxy(const FMaterialRenderProxy * InParent,const UTexture2D * InTexture)
```

AST · строки 1025–1029

```
1025 Инициализирует — : FMaterialRenderProxy(InParent->GetMaterialName()), Parent(InParent), SelectTexture(InTexture)
1029 Пустое тело функции.
```

<a id="sym-1455161"></a>

## FLandscapeSelectMaterialRenderProxy::GetMaterialNoFallback

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 1032 · function

```
const FMaterial * FLandscapeSelectMaterialRenderProxy::GetMaterialNoFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetMaterialNoFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1032–1035

```
1034 Возвращает Parent->GetMaterialNoFallback(InFeatureLevel)
```

<a id="sym-1455162"></a>

## FLandscapeSelectMaterialRenderProxy::GetFallback

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 1036 · function

```
const FMaterialRenderProxy * FLandscapeSelectMaterialRenderProxy::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1036–1039

```
1038 Возвращает Parent->GetFallback(InFeatureLevel)
```

<a id="sym-1455163"></a>

## FLandscapeSelectMaterialRenderProxy::GetParameterValue

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 1041 · function

```
bool FLandscapeSelectMaterialRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 1041–1063

```
1043 Выбор ветви — switch (Type)
1045   Ветка EMaterialParameterType::Vector
1046     Если (ParameterInfo.Name == FName("HighlightColor"))
1048       Записывает в OutValue значение FLinearColor(1.f, 0.5f, 0.5f)
1049       Возвращает true
1051     Выходит из ближайшего цикла или switch — break;
1052   Ветка EMaterialParameterType::Texture
1053     Если (ParameterInfo.Name == FName("SelectedData"))
1055       Записывает в OutValue значение SelectTexture
1056       Возвращает true
1058     Выходит из ближайшего цикла или switch — break;
1059   Ветка default
1060     Выходит из ближайшего цикла или switch — break;
1062 Возвращает Parent->GetParameterValue(Type, ParameterInfo, OutValue, Context)
```

<a id="sym-1455164"></a>

## FLandscapeMaskMaterialRenderProxy::FLandscapeMaskMaterialRenderProxy

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 1074 · function

```
FLandscapeMaskMaterialRenderProxy::FLandscapeMaskMaterialRenderProxy(const FMaterialRenderProxy * InParent,const UTexture2D * InTexture,const bool InbInverted)
```

AST · строки 1074–1079

```
1074 Инициализирует — : FMaterialRenderProxy(InParent->GetMaterialName()), Parent(InParent), SelectTexture(InTexture), bInverted(InbInverted)
1079 Пустое тело функции.
```

<a id="sym-1455165"></a>

## FLandscapeMaskMaterialRenderProxy::GetMaterialNoFallback

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 1082 · function

```
const FMaterial * FLandscapeMaskMaterialRenderProxy::GetMaterialNoFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetMaterialNoFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1082–1085

```
1084 Возвращает Parent->GetMaterialNoFallback(InFeatureLevel)
```

<a id="sym-1455166"></a>

## FLandscapeMaskMaterialRenderProxy::GetFallback

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 1086 · function

```
const FMaterialRenderProxy * FLandscapeMaskMaterialRenderProxy::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1086–1089

```
1088 Возвращает Parent->GetFallback(InFeatureLevel)
```

<a id="sym-1455167"></a>

## FLandscapeMaskMaterialRenderProxy::GetParameterValue

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 1091 · function

```
bool FLandscapeMaskMaterialRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 1091–1113

```
1093 Выбор ветви — switch (Type)
1095   Ветка EMaterialParameterType::Scalar
1096     Если (ParameterInfo.Name == FName("bInverted"))
1098       Записывает в OutValue значение (float)bInverted
1099       Возвращает true
1101     Выходит из ближайшего цикла или switch — break;
1102   Ветка EMaterialParameterType::Texture
1103     Если (ParameterInfo.Name == FName("SelectedData"))
1105       Записывает в OutValue значение SelectTexture
1106       Возвращает true
1108     Выходит из ближайшего цикла или switch — break;
1109   Ветка default
1110     Выходит из ближайшего цикла или switch — break;
1112 Возвращает Parent->GetParameterValue(Type, ParameterInfo, OutValue, Context)
```

<a id="sym-1455168"></a>

## FLandscapeLayerUsageRenderProxy::FLandscapeLayerUsageRenderProxy

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 1124 · function

```
FLandscapeLayerUsageRenderProxy::FLandscapeLayerUsageRenderProxy(const FMaterialRenderProxy * InParent,int32 InComponentSizeVerts,const TArray<FLinearColor> & InLayerColors,float InRotation)
```

AST · строки 1124–1130

```
1125 Инициализирует — : FMaterialRenderProxy(InParent->GetMaterialName()) , Parent(InParent) , ComponentSizeVerts(InComponentSizeVerts) , LayerColors(InLayerColors) , Rotation(InRotation)
1130 Пустое тело функции.
```

<a id="sym-1455169"></a>

## FLandscapeLayerUsageRenderProxy::GetMaterialNoFallback

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 1133 · function

```
const FMaterial * FLandscapeLayerUsageRenderProxy::GetMaterialNoFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetMaterialNoFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1133–1136

```
1135 Возвращает Parent->GetMaterialNoFallback(InFeatureLevel)
```

<a id="sym-1455170"></a>

## FLandscapeLayerUsageRenderProxy::GetFallback

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 1137 · function

```
const FMaterialRenderProxy * FLandscapeLayerUsageRenderProxy::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1137–1140

```
1139 Возвращает Parent->GetFallback(InFeatureLevel)
```

<a id="sym-1455171"></a>

## FLandscapeLayerUsageRenderProxy::GetParameterValue

Source/Runtime/Landscape/Public/LandscapeRender.h, строка 1142 · function

```
bool FLandscapeLayerUsageRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 1142–1198

```
1144 Объявляет — static FName ColorNames[] = { FName("Color0"), FName("Color1"), FName("Color2"), FName("Color3"), FName("Color4"), FName("Color5"), FName("Color6"), FName("Color7"), FName("Color8"), FName("Color9"), FName("Color10"), FName("Color11"), FName("Color12"), FName("Color13"), FName("Color14"), FName("Color15") };
1164 Выбор ветви — switch (Type)
1166   Ветка EMaterialParameterType::Vector
1167     Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(ColorNames) && i < LayerColors.Num(); i++)
1169       Если (ParameterInfo.Name == ColorNames[i])
1171         Записывает в OutValue значение LayerColors[i]
1172         Возвращает true
1175     Выходит из ближайшего цикла или switch — break;
1176   Ветка EMaterialParameterType::Scalar
1177     Если (ParameterInfo.Name == FName("Rotation"))
1179       Записывает в OutValue значение Rotation
1180       Возвращает true
1182     Иначе
1182       Если (ParameterInfo.Name == FName("NumStripes"))
1184         Записывает в OutValue значение (float)LayerColors.Num()
1185         Возвращает true
1187       Иначе
1187         Если (ParameterInfo.Name == FName("ComponentSizeVerts"))
1189           Записывает в OutValue значение (float)ComponentSizeVerts
1190           Возвращает true
1192     Выходит из ближайшего цикла или switch — break;
1193   Ветка default
1194     Выходит из ближайшего цикла или switch — break;
1197 Возвращает Parent->GetParameterValue(Type, ParameterInfo, OutValue, Context)
```

<a id="sym-1455172"></a>

## ULandscapeSettings::IsLandscapeResolutionRestricted

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 52 · function

```
bool ULandscapeSettings::IsLandscapeResolutionRestricted() const
```

Возвращает результат InRestrictiveMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает InRestrictiveMode()
```

<a id="sym-1455173"></a>

## ULandscapeSettings::AreBlueprintToolsAllowed

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 55 · function

```
bool ULandscapeSettings::AreBlueprintToolsAllowed() const
```

AST · строки 55–55

```
55 Возвращает !InRestrictiveMode()
```

<a id="sym-1455174"></a>

## ULandscapeSettings::GetTotalResolutionLimit

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 58 · function

```
int32 ULandscapeSettings::GetTotalResolutionLimit() const
```

AST · строки 58–58

```
58 Возвращает SideResolutionLimit * SideResolutionLimit
```

<a id="sym-1455175"></a>

## ULandscapeSettings::InRestrictiveMode

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 60 · function

```
bool ULandscapeSettings::InRestrictiveMode() const
```

AST · строки 60–60

```
60 Возвращает bRestrictiveMode
```

<a id="sym-1455176"></a>

## ULandscapeSettings::SetRestrictiveMode

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 61 · function

```
void ULandscapeSettings::SetRestrictiveMode(bool bEnabled)
```

Выполняет присваивание bRestrictiveMode из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в bRestrictiveMode значение bEnabled
```

<a id="sym-1455177"></a>

## ULandscapeSettings::GetSideResolutionLimit

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 63 · function

```
int32 ULandscapeSettings::GetSideResolutionLimit() const
```

AST · строки 63–63

```
63 Возвращает SideResolutionLimit
```

<a id="sym-1455178"></a>

## ULandscapeSettings::GetBrushSizeUIMax

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 65 · function

```
float ULandscapeSettings::GetBrushSizeUIMax() const
```

AST · строки 65–65

```
65 Возвращает BrushSizeUIMax
```

<a id="sym-1455179"></a>

## ULandscapeSettings::GetBrushSizeClampMax

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 66 · function

```
float ULandscapeSettings::GetBrushSizeClampMax() const
```

AST · строки 66–66

```
66 Возвращает BrushSizeClampMax
```

<a id="sym-1455180"></a>

## ULandscapeSettings::GetHLODMaxTextureSize

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 68 · function

```
int32 ULandscapeSettings::GetHLODMaxTextureSize() const
```

AST · строки 68–68

```
68 Возвращает HLODMaxTextureSize
```

<a id="sym-1455181"></a>

## ULandscapeSettings::GetSplineIconWorldZOffset

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 70 · function

```
float ULandscapeSettings::GetSplineIconWorldZOffset() const
```

AST · строки 70–70

```
70 Возвращает SplineIconWorldZOffset
```

<a id="sym-1455182"></a>

## ULandscapeSettings::GetSplineIconScale

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 71 · function

```
float ULandscapeSettings::GetSplineIconScale() const
```

AST · строки 71–71

```
71 Возвращает SplineIconScale
```

<a id="sym-1455183"></a>

## ULandscapeSettings::GetDefaultLandscapeMaterial

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 74 · function

```
TSoftObjectPtr<UMaterialInterface> ULandscapeSettings::GetDefaultLandscapeMaterial() const
```

AST · строки 74–74

```
74 Возвращает DefaultLandscapeMaterial
```

<a id="sym-1455184"></a>

## ULandscapeSettings::GetDefaultLayerInfoObject

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 77 · function

```
TSoftObjectPtr<ULandscapeLayerInfoObject> ULandscapeSettings::GetDefaultLayerInfoObject() const
```

AST · строки 77–77

```
77 Возвращает DefaultLayerInfoObject
```

<a id="sym-1455185"></a>

## ULandscapeSettings::GetShouldUpdateEditLayersDuringInteractiveChanges

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 79 · function

```
bool ULandscapeSettings::GetShouldUpdateEditLayersDuringInteractiveChanges() const
```

AST · строки 79–79

```
79 Возвращает bShouldUpdateEditLayersDuringInteractiveChanges
```

<a id="sym-1455186"></a>

## ULandscapeSettings::GetFoliageLandscapeSnappingMode

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 81 · function

```
EFoliageLandscapeSnappingMode ULandscapeSettings::GetFoliageLandscapeSnappingMode() const
```

AST · строки 81–81

```
81 Возвращает FoliageLandscapeSnappingMode
```

<a id="sym-1455187"></a>

## ULandscapeSettings::ShouldDisplayTargetLayerThumbnails

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 83 · function

```
bool ULandscapeSettings::ShouldDisplayTargetLayerThumbnails() const
```

AST · строки 83–83

```
83 Возвращает bDisplayTargetLayerThumbnails
```

<a id="sym-1455188"></a>

## ULandscapeSettings::ShouldDisableTemporalAntiAliasingInLandscapeMode

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 85 · function

```
bool ULandscapeSettings::ShouldDisableTemporalAntiAliasingInLandscapeMode() const
```

AST · строки 85–85

```
85 Возвращает bDisableTemporalAntiAliasingInLandscapeMode
```

<a id="sym-1455189"></a>

## ULandscapeSettings::GetTargetLayerDefaultBlendMethod

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 87 · function

```
ELandscapeTargetLayerBlendMethod ULandscapeSettings::GetTargetLayerDefaultBlendMethod() const
```

AST · строки 87–87

```
87 Возвращает TargetLayerDefaultBlendMethod
```

<a id="sym-1455190"></a>

## ULandscapeSettings::PostEditChangeProperty

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 91 · prototype

```
void ULandscapeSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453903)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1455191"></a>

## ULandscapeSettings::PreEditUndo

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 92 · prototype

```
void ULandscapeSettings::PreEditUndo()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453904)

<a id="sym-1455192"></a>

## ULandscapeSettings::PostEditUndo

Source/Runtime/Landscape/Public/LandscapeSettings.h, строка 93 · prototype

```
void ULandscapeSettings::PostEditUndo()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453905)

<a id="sym-1455193"></a>

## HLandscapeSplineProxy::DECLARE_HIT_PROXY

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 16 · prototype

```
HLandscapeSplineProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1455194"></a>

## HLandscapeSplineProxy::HLandscapeSplineProxy

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 18 · prototype

```
HLandscapeSplineProxy::HLandscapeSplineProxy(ULandscapeSplinesComponent * SplineComponent,EHitProxyPriority InPriority=HPP_Wireframe)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453933)

<a id="sym-1455195"></a>

## HLandscapeSplineProxy::GetMouseCursor

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 19 · prototype

```
EMouseCursor::Type HLandscapeSplineProxy::GetMouseCursor()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453934)

<a id="sym-1455196"></a>

## HLandscapeSplineProxy_Segment::DECLARE_HIT_PROXY

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 24 · prototype

```
HLandscapeSplineProxy_Segment::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1455197"></a>

## HLandscapeSplineProxy_Segment::HLandscapeSplineProxy_Segment

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 28 · prototype

```
HLandscapeSplineProxy_Segment::HLandscapeSplineProxy_Segment(ULandscapeSplineSegment * InSplineSegment)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453935)

<a id="sym-1455198"></a>

## HLandscapeSplineProxy_Segment::AddReferencedObjects

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 29 · prototype

```
void HLandscapeSplineProxy_Segment::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453936)

<a id="sym-1455199"></a>

## HLandscapeSplineProxy_ControlPoint::DECLARE_HIT_PROXY

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 34 · prototype

```
HLandscapeSplineProxy_ControlPoint::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1455200"></a>

## HLandscapeSplineProxy_ControlPoint::HLandscapeSplineProxy_ControlPoint

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 38 · prototype

```
HLandscapeSplineProxy_ControlPoint::HLandscapeSplineProxy_ControlPoint(ULandscapeSplineControlPoint * InControlPoint)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453937)

<a id="sym-1455201"></a>

## HLandscapeSplineProxy_ControlPoint::AddReferencedObjects

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 39 · prototype

```
void HLandscapeSplineProxy_ControlPoint::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453938)

<a id="sym-1455202"></a>

## HLandscapeSplineProxy_Tangent::DECLARE_HIT_PROXY

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 44 · prototype

```
HLandscapeSplineProxy_Tangent::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1455203"></a>

## HLandscapeSplineProxy_Tangent::HLandscapeSplineProxy_Tangent

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 49 · prototype

```
HLandscapeSplineProxy_Tangent::HLandscapeSplineProxy_Tangent(ULandscapeSplineSegment * InSplineSegment,bool InEnd)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453939)

<a id="sym-1455204"></a>

## HLandscapeSplineProxy_Tangent::Serialize

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 50 · prototype

```
void HLandscapeSplineProxy_Tangent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453940)

<a id="sym-1455205"></a>

## HLandscapeSplineProxy_Tangent::GetMouseCursor

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 52 · prototype

```
EMouseCursor::Type HLandscapeSplineProxy_Tangent::GetMouseCursor()
```

[Разбор связанной реализации](symbols-1454.md#sym-1453941)

<a id="sym-1455206"></a>

## HLandscapeSplineProxy_Tangent::AddReferencedObjects

Source/Runtime/Landscape/Public/LandscapeSplineProxies.h, строка 53 · prototype

```
void HLandscapeSplineProxy_Tangent::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1454.md#sym-1453942)

<a id="sym-1455207"></a>

## UE::Landscape::HasModifiedLandscapes

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 35 · prototype

```
bool UE::Landscape::HasModifiedLandscapes()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454117)

Комментарий исходника

```
Returns true if there are some landscapes in the editor world that have been automatically modified and are in need of being saved (see LandscapeDirtyingMode)
```

<a id="sym-1455208"></a>

## UE::Landscape::SaveModifiedLandscapes

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 38 · prototype

```
void UE::Landscape::SaveModifiedLandscapes(EBuildFlags InBuildFlags)
```

Комментарий исходника

```
Dirties and saves the landscapes in the editor world that have been automatically modified and are in need of being saved (see LandscapeDirtyingMode)
```

<a id="sym-1455209"></a>

## UE::Landscape::MarkModifiedLandscapesAsDirty

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 39 · prototype

```
void UE::Landscape::MarkModifiedLandscapesAsDirty(EBuildFlags InBuildFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454119)

<a id="sym-1455210"></a>

## UE::Landscape::BuildGrassMaps

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 40 · prototype

```
void UE::Landscape::BuildGrassMaps(EBuildFlags InBuildFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454120)

<a id="sym-1455211"></a>

## UE::Landscape::BuildPhysicalMaterial

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 41 · prototype

```
void UE::Landscape::BuildPhysicalMaterial(EBuildFlags InBuildFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454121)

<a id="sym-1455212"></a>

## UE::Landscape::BuildNanite

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 42 · prototype

```
void UE::Landscape::BuildNanite(EBuildFlags InBuildFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454122)

<a id="sym-1455213"></a>

## UE::Landscape::BuildAll

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 43 · prototype

```
void UE::Landscape::BuildAll(EBuildFlags InBuildFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454123)

<a id="sym-1455214"></a>

## FOnHeightmapStreamedContext::GetLandscape

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 61 · function

```
const ALandscape * FOnHeightmapStreamedContext::GetLandscape() const
```

AST · строки 61–64

```
63 Возвращает Landscape
```

<a id="sym-1455215"></a>

## FOnHeightmapStreamedContext::GetUpdateRegion

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 66 · function

```
const FBox2D & FOnHeightmapStreamedContext::GetUpdateRegion() const
```

Границы Ctags · строки 66–69

```
68 Возвращает UpdateRegion
```

<a id="sym-1455216"></a>

## FOnHeightmapStreamedContext::GetLandscapeComponentsInvolved

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 71 · function

```
const TSet<class ULandscapeComponent * > & FOnHeightmapStreamedContext::GetLandscapeComponentsInvolved() const
```

Границы Ctags · строки 71–74

```
73 Возвращает LandscapeComponentsInvolved
```

<a id="sym-1455217"></a>

## FOnHeightmapStreamedContext::FOnHeightmapStreamedContext

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 76 · function

```
FOnHeightmapStreamedContext::FOnHeightmapStreamedContext(const ALandscape * InLandscape,const FBox2D & InUpdateRegion,const TSet<class ULandscapeComponent * > & InLandscapeComponentsInvolved)
```

AST · строки 76–80

```
77 Инициализирует — : Landscape(InLandscape) , UpdateRegion(InUpdateRegion) , LandscapeComponentsInvolved(InLandscapeComponentsInvolved)
80 Пустое тело функции.
```

<a id="sym-1455218"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 83 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnHeightmapStreamedDelegate,const FOnHeightmapStreamedContext & context)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHeightmapStreamedDelegate,const FOnHeightmapStreamedContext & context). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1455219"></a>

## ULandscapeSubsystem::ULandscapeSubsystem

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 92 · prototype

```
ULandscapeSubsystem::ULandscapeSubsystem()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454124)

<a id="sym-1455220"></a>

## ULandscapeSubsystem::~ULandscapeSubsystem

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 93 · prototype

```
ULandscapeSubsystem::~ULandscapeSubsystem()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454125)

<a id="sym-1455221"></a>

## ULandscapeSubsystem::RegisterActor

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 95 · prototype

```
void ULandscapeSubsystem::RegisterActor(ALandscapeProxy * Proxy)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454126)

<a id="sym-1455222"></a>

## ULandscapeSubsystem::UnregisterActor

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 96 · prototype

```
void ULandscapeSubsystem::UnregisterActor(ALandscapeProxy * Proxy)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454127)

<a id="sym-1455223"></a>

## ULandscapeSubsystem::Tick

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 99 · prototype

```
void ULandscapeSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454144)

Комментарий исходника

```
Begin FTickableGameObject overrides
```

<a id="sym-1455224"></a>

## ULandscapeSubsystem::IsTickableInEditor

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 100 · function

```
bool ULandscapeSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-1455225"></a>

## ULandscapeSubsystem::GetTickableTickType

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 101 · prototype

```
ETickableTickType ULandscapeSubsystem::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454142)

<a id="sym-1455226"></a>

## ULandscapeSubsystem::DoesSupportWorldType

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 102 · prototype

```
bool ULandscapeSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454143)

<a id="sym-1455227"></a>

## ULandscapeSubsystem::GetStatId

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 103 · prototype

```
TStatId ULandscapeSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454134)

<a id="sym-1455228"></a>

## ULandscapeSubsystem::AddReferencedObjects

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 106 · prototype

```
void ULandscapeSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454128)

<a id="sym-1455229"></a>

## ULandscapeSubsystem::PrioritizeGrassCreation

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 109 · function

```
void ULandscapeSubsystem::PrioritizeGrassCreation(bool bPrioritizeGrassCreation)
```

Выполняет присваивание bIsGrassCreationPrioritized из bPrioritizeGrassCreation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в bIsGrassCreationPrioritized значение bPrioritizeGrassCreation
```

<a id="sym-1455230"></a>

## ULandscapeSubsystem::IsGrassCreationPrioritized

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 110 · function

```
bool ULandscapeSubsystem::IsGrassCreationPrioritized() const
```

AST · строки 110–110

```
110 Возвращает bIsGrassCreationPrioritized
```

<a id="sym-1455231"></a>

## ULandscapeSubsystem::GetGrassMapBuilder

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 111 · function

```
FLandscapeGrassMapsBuilder * ULandscapeSubsystem::GetGrassMapBuilder()
```

AST · строки 111–111

```
111 Возвращает GrassMapsBuilder
```

<a id="sym-1455232"></a>

## ULandscapeSubsystem::GetTextureStreamingManager

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 112 · function

```
FLandscapeTextureStreamingManager * ULandscapeSubsystem::GetTextureStreamingManager()
```

AST · строки 112–112

```
112 Возвращает TextureStreamingManager
```

<a id="sym-1455233"></a>

## ULandscapeSubsystem::RegenerateGrass

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 120 · prototype

```
void ULandscapeSubsystem::RegenerateGrass(bool bInFlushGrass,bool bInForceSync,TOptional<TArrayView<FVector>> InOptionalCameraLocations=TOptional<TArrayView<FVector>> ())
```

[Разбор связанной реализации](symbols-1455.md#sym-1454141)

Комментарий исходника

```
Can be called at runtime : (optionally) flushes grass on all landscape components and updates them
@param bInFlushGrass : flushes all grass from landscape components prior to updating them
@param bInForceSync : synchronously updates grass on all landscape components 
@param InOptionalCameraLocations : (optional) camera locations that should be used when updating the grass. If not specified, the usual (streaming manager-based) view locations will be used
```

<a id="sym-1455234"></a>

## ULandscapeSubsystem::RemoveGrassInstances

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 123 · prototype

```
void ULandscapeSubsystem::RemoveGrassInstances(const TSet<ULandscapeComponent * > * ComponentsToRemoveGrassInstances=nullptr)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454140)

Комментарий исходника

```
Remove all grass instances from the specified components.  If passed null, removes all grass instances from all proxies.
```

<a id="sym-1455235"></a>

## ULandscapeSubsystem::RegisterComponent

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 126 · prototype

```
void ULandscapeSubsystem::RegisterComponent(ULandscapeComponent * Component)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454137)

Комментарий исходника

```
called when components are registered to the world
```

<a id="sym-1455236"></a>

## ULandscapeSubsystem::UnregisterComponent

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 127 · prototype

```
void ULandscapeSubsystem::UnregisterComponent(ULandscapeComponent * Component)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454138)

<a id="sym-1455237"></a>

## ULandscapeSubsystem::OnLevelRemovedFromWorld

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 129 · prototype

```
void ULandscapeSubsystem::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454139)

<a id="sym-1455238"></a>

## ULandscapeSubsystem::AnyViewShowCollisions

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 132 · function

```
bool ULandscapeSubsystem::AnyViewShowCollisions() const
```

AST · строки 132–132

```
132 Возвращает bAnyViewShowCollisions
```

<a id="sym-1455239"></a>

## ULandscapeSubsystem::BuildAll

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 136 · prototype

```
void ULandscapeSubsystem::BuildAll(UE::Landscape::EBuildFlags InBuildFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454149)

<a id="sym-1455240"></a>

## ULandscapeSubsystem::BuildGrassMaps

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 139 · prototype

```
void ULandscapeSubsystem::BuildGrassMaps(UE::Landscape::EBuildFlags InBuildFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454150)

Комментарий исходника

```
Synchronously build grass maps for all components
```

<a id="sym-1455241"></a>

## ULandscapeSubsystem::BuildPhysicalMaterial

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 141 · prototype

```
void ULandscapeSubsystem::BuildPhysicalMaterial(UE::Landscape::EBuildFlags InBuildFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454151)

<a id="sym-1455242"></a>

## ULandscapeSubsystem::BuildNanite

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 148 · prototype

```
void ULandscapeSubsystem::BuildNanite(UE::Landscape::EBuildFlags InBuildFlags,TArrayView<ALandscapeProxy * > InProxiesToBuild=TArrayView<ALandscapeProxy * > ())
```

[Разбор связанной реализации](symbols-1455.md#sym-1454158)

Комментарий исходника

```
Updates the Nanite mesh on all landscape actors whose mesh is not up to date.
@param InProxiesToBuild - If specified, only the Nanite meshes of the specified landscape actors (recursively for all streaming proxies, in the case of a 1 ALandscape / N ALandscapeStreamingProxy setup) will be built
@param InBuildFlags - Various flags for driving the build
```

<a id="sym-1455243"></a>

## ULandscapeSubsystem::GetOutdatedProxyDetails

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 150 · prototype

```
TArray<TTuple<ALandscapeProxy *,UE::Landscape::EOutdatedDataFlags>> ULandscapeSubsystem::GetOutdatedProxyDetails(UE::Landscape::EOutdatedDataFlags InMatchingOutdatedDataFlags,bool bInMustMatchAllFlags) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454155)

<a id="sym-1455244"></a>

## ULandscapeSubsystem::IsGridBased

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 152 · prototype

```
bool ULandscapeSubsystem::IsGridBased() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454171)

<a id="sym-1455245"></a>

## ULandscapeSubsystem::ChangeGridSize

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 153 · prototype

```
void ULandscapeSubsystem::ChangeGridSize(ULandscapeInfo * LandscapeInfo,uint32 NewGridSizeInComponents)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454172)

<a id="sym-1455246"></a>

## ULandscapeSubsystem::FindOrAddLandscapeProxy

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 154 · prototype

```
ALandscapeProxy * ULandscapeSubsystem::FindOrAddLandscapeProxy(ULandscapeInfo * LandscapeInfo,const FIntPoint & SectionBase)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454173)

<a id="sym-1455247"></a>

## ULandscapeSubsystem::GetActionableMessage

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 156 · prototype

```
bool ULandscapeSubsystem::GetActionableMessage(FActionableMessage & OutActionableMessage)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454174)

<a id="sym-1455248"></a>

## ULandscapeSubsystem::MarkModifiedLandscapesAsDirty

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 157 · prototype

```
void ULandscapeSubsystem::MarkModifiedLandscapesAsDirty(UE::Landscape::EBuildFlags InBuildFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454167)

<a id="sym-1455249"></a>

## ULandscapeSubsystem::SaveModifiedLandscapes

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 159 · prototype

```
void ULandscapeSubsystem::SaveModifiedLandscapes(UE::Landscape::EBuildFlags InBuildFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454163)

Комментарий исходника

```
Dirties and saves the landscapes in the editor world that have been automatically modified and are in need of being saved (see LandscapeDirtyingMode)
```

<a id="sym-1455250"></a>

## ULandscapeSubsystem::HasModifiedLandscapes

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 161 · prototype

```
bool ULandscapeSubsystem::HasModifiedLandscapes() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454169)

Комментарий исходника

```
Returns true if there are some landscapes in the editor world that have been automatically modified and are in need of being saved (see LandscapeDirtyingMode)
```

<a id="sym-1455251"></a>

## ULandscapeSubsystem::GetDirtyOnlyInMode

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 162 · prototype

```
bool ULandscapeSubsystem::GetDirtyOnlyInMode() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454162)

<a id="sym-1455252"></a>

## ULandscapeSubsystem::GetNotificationManager

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 164 · function

```
FLandscapeNotificationManager * ULandscapeSubsystem::GetNotificationManager()
```

AST · строки 164–167

```
166 Возвращает NotificationManager
```

<a id="sym-1455253"></a>

## ULandscapeSubsystem::OnHeightmapStreamed

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 169 · function

```
FOnHeightmapStreamedDelegate::RegistrationType & ULandscapeSubsystem::OnHeightmapStreamed()
```

Границы Ctags · строки 169–172

```
171 Возвращает OnHeightmapStreamedDelegate
```

<a id="sym-1455254"></a>

## ULandscapeSubsystem::OnLandscapeProxyComponentDataChanged

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 174 · function

```
FOnLandscapeProxyComponentDataChanged::RegistrationType & ULandscapeSubsystem::OnLandscapeProxyComponentDataChanged() const
```

Границы Ctags · строки 174–177

```
176 Возвращает OnLandscapeProxyComponentDataChangedDelegate
```

<a id="sym-1455255"></a>

## ULandscapeSubsystem::OnLandscapeProxyMaterialChanged

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 179 · function

```
FOnLandscapeProxyMaterialChanged::RegistrationType & ULandscapeSubsystem::OnLandscapeProxyMaterialChanged() const
```

Границы Ctags · строки 179–182

```
181 Возвращает OnLandscapeProxyMaterialChangedDelegate
```

<a id="sym-1455256"></a>

## ULandscapeSubsystem::GetAppCurrentDateTime

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 184 · prototype

```
FDateTime ULandscapeSubsystem::GetAppCurrentDateTime()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454182)

<a id="sym-1455257"></a>

## ULandscapeSubsystem::CreateTrackedNaniteBuildState

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 186 · prototype

```
TSharedRef<UE::Landscape::Nanite::FAsyncBuildData> ULandscapeSubsystem::CreateTrackedNaniteBuildState(ALandscapeProxy * LandscapeProxy,int32 InLODToExport,const TArray<ULandscapeComponent * > & InComponentsToExport)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454183)

<a id="sym-1455258"></a>

## ULandscapeSubsystem::AddNaniteFinalizeBuildEvent

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 195 · prototype

```
void ULandscapeSubsystem::AddNaniteFinalizeBuildEvent(FGraphEventRef InNaniteFinalizeBuildEvent)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454184)

<a id="sym-1455259"></a>

## ULandscapeSubsystem::FinishAllNaniteBuildsInFlightNow

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 198 · prototype

```
bool ULandscapeSubsystem::FinishAllNaniteBuildsInFlightNow(EFinishAllNaniteBuildsInFlightFlags FinishFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454185)

Комментарий исходника

```
returns true if all nanite builds were completed (false if cancelled, or failed to complete)
```

<a id="sym-1455260"></a>

## ULandscapeSubsystem::IsMultithreadedNaniteBuildEnabled

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 201 · prototype

```
bool ULandscapeSubsystem::IsMultithreadedNaniteBuildEnabled()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454188)

Комментарий исходника

```
Returns true if we should build nanite meshes in parallel asynchronously.
```

<a id="sym-1455261"></a>

## ULandscapeSubsystem::IsLiveNaniteRebuildEnabled

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 204 · prototype

```
bool ULandscapeSubsystem::IsLiveNaniteRebuildEnabled()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454189)

Комментарий исходника

```
Returns true if the user has requested Nanite Meshes to be generated on landscape edit. If we return false then the nanite build will happen either on map save or explicit build
```

<a id="sym-1455262"></a>

## ULandscapeSubsystem::AreNaniteBuildsInProgress

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 206 · prototype

```
bool ULandscapeSubsystem::AreNaniteBuildsInProgress() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454190)

<a id="sym-1455263"></a>

## ULandscapeSubsystem::IncNaniteBuild

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 207 · prototype

```
void ULandscapeSubsystem::IncNaniteBuild()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454191)

<a id="sym-1455264"></a>

## ULandscapeSubsystem::DecNaniteBuild

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 208 · prototype

```
void ULandscapeSubsystem::DecNaniteBuild()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454192)

<a id="sym-1455265"></a>

## ULandscapeSubsystem::WaitLaunchNaniteBuild

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 211 · prototype

```
void ULandscapeSubsystem::WaitLaunchNaniteBuild()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454193)

Комментарий исходника

```
Wait unit we're able to continue a landscape export task (Max concurrent nanite mesh builds is defined by  landscape.Nanite.MaxSimultaneousMultithreadBuilds and landscape.Nanite.MultithreadBuild CVars)
```

<a id="sym-1455266"></a>

## ULandscapeSubsystem::FDelegateAccess::FDelegateAccess

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 220 · prototype

```
ULandscapeSubsystem::FDelegateAccess::FDelegateAccess(FOnHeightmapStreamedDelegate & InOnHeightmapStreamed,FOnLandscapeProxyComponentDataChanged & InOnLandscapeProxyComponentDataChanged,FOnLandscapeProxyMaterialChanged & InOnLandscapeProxyMaterialChanged)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454194)

<a id="sym-1455267"></a>

## ULandscapeSubsystem::GetDelegateAccess

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 226 · prototype

```
FDelegateAccess ULandscapeSubsystem::GetDelegateAccess() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454195)

<a id="sym-1455268"></a>

## ULandscapeSubsystem::TickEdgeFixup

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 230 · prototype

```
void ULandscapeSubsystem::TickEdgeFixup()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454148)

Комментарий исходника

```
runs per-tick edge fixup on ALL landscape groups in the subsystem
```

<a id="sym-1455269"></a>

## ULandscapeSubsystem::GetLandscapeGroupForProxy

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 232 · prototype

```
FLandscapeGroup * ULandscapeSubsystem::GetLandscapeGroupForProxy(TObjectPtr<ALandscapeProxy> Proxy)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454135)

<a id="sym-1455270"></a>

## ULandscapeSubsystem::GetLandscapeGroupForComponent

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 233 · prototype

```
FLandscapeGroup * ULandscapeSubsystem::GetLandscapeGroupForComponent(ULandscapeComponent * Component)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454136)

<a id="sym-1455271"></a>

## ULandscapeSubsystem::ForEachLandscapeInfo

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 235 · prototype

```
void ULandscapeSubsystem::ForEachLandscapeInfo(TFunctionRef<bool (ULandscapeInfo *)> ForEachLandscapeInfoFunc) const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454146)

<a id="sym-1455272"></a>

## ULandscapeSubsystem::Initialize

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 240 · prototype

```
void ULandscapeSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454129)

Комментарий исходника

```
Begin USubsystem
```

<a id="sym-1455273"></a>

## ULandscapeSubsystem::Deinitialize

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 241 · prototype

```
void ULandscapeSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454131)

<a id="sym-1455274"></a>

## ULandscapeSubsystem::OnNaniteWorldSettingsChanged

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 244 · function

```
void ULandscapeSubsystem::OnNaniteWorldSettingsChanged(AWorldSettings * WorldSettings)
```

Передаёт управление RegenerateGrass с аргументами true, true. Сам вызов записан как отдельная инструкция.

AST · строки 244–244

```
244 Вызывает RegenerateGrass(true, true)
```

<a id="sym-1455275"></a>

## ULandscapeSubsystem::OnNaniteEnabledChanged

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 245 · prototype

```
void ULandscapeSubsystem::OnNaniteEnabledChanged(IConsoleVariable *)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454147)

<a id="sym-1455276"></a>

## ULandscapeSubsystem::HandlePostGarbageCollect

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 247 · prototype

```
void ULandscapeSubsystem::HandlePostGarbageCollect()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454132)

<a id="sym-1455277"></a>

## ULandscapeSubsystem::GetDirtyLandscapeProxyPackages

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 249 · prototype

```
TSet<UPackage * > ULandscapeSubsystem::GetDirtyLandscapeProxyPackages() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454152)

<a id="sym-1455278"></a>

## ULandscapeSubsystem::OnProxyMoved

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 252 · prototype

```
void ULandscapeSubsystem::OnProxyMoved(USceneComponent *,EUpdateTransformFlags,ETeleportType)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454133)

Комментарий исходника

```
When proxies move, we may need to update their position in the landscape group
```

<a id="sym-1455279"></a>

## ULandscapeSubsystem::TickNaniteFinalizeBuildEvents

Source/Runtime/Landscape/Public/LandscapeSubsystem.h, строка 255 · prototype

```
void ULandscapeSubsystem::TickNaniteFinalizeBuildEvents()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454186)

<a id="sym-1455280"></a>

## UE::Landscape::DoesPlatformSupportEditLayers

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 42 · prototype

```
bool UE::Landscape::DoesPlatformSupportEditLayers(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454284)

Комментарий исходника

```
Returns true if edit layers (GPU landscape tools) are enabled on this platform :
Note: this is intended for the editor but is in runtime code since global shaders need to exist in runtime modules
```

<a id="sym-1455281"></a>

## UE::Landscape::ModifyShaderCompilerEnvironmentForDebug

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 45 · prototype

```
void UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454285)

Комментарий исходника

```
Provides an opportunity to modify the shader compiler environment (for landscape debugging purposes)
```

<a id="sym-1455282"></a>

## UE::Landscape::GetLandscapeToolTargetTypeAsFlags

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 47 · prototype

```
ELandscapeToolTargetTypeFlags UE::Landscape::GetLandscapeToolTargetTypeAsFlags(ELandscapeToolTargetType InTargetType)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454286)

<a id="sym-1455283"></a>

## UE::Landscape::GetLandscapeToolTargetTypeSingleFlagAsType

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 48 · prototype

```
ELandscapeToolTargetType UE::Landscape::GetLandscapeToolTargetTypeSingleFlagAsType(ELandscapeToolTargetTypeFlags InSingleFlag)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454287)

<a id="sym-1455284"></a>

## UE::Landscape::GetLandscapeToolTargetTypeFlagsAsString

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 49 · prototype

```
FString UE::Landscape::GetLandscapeToolTargetTypeFlagsAsString(ELandscapeToolTargetTypeFlags InTargetTypeFlags)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454288)

<a id="sym-1455285"></a>

## UE::Landscape::SupportsRuntimeGrassMapGeneration

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 51 · prototype

```
bool UE::Landscape::SupportsRuntimeGrassMapGeneration()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454290)

<a id="sym-1455286"></a>

## UE::Landscape::FRDGBuilderRecorder::FRDGBuilderRecorder

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 119 · prototype

```
UE::Landscape::FRDGBuilderRecorder::FRDGBuilderRecorder()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1455287"></a>

## UE::Landscape::FRDGBuilderRecorder::~FRDGBuilderRecorder

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 120 · prototype

```
UE::Landscape::FRDGBuilderRecorder::~FRDGBuilderRecorder()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454291)

<a id="sym-1455288"></a>

## UE::Landscape::FRDGBuilderRecorder::GetState

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 128 · function

```
EState UE::Landscape::FRDGBuilderRecorder::GetState() const
```

AST · строки 128–128

```
128 Возвращает State
```

<a id="sym-1455289"></a>

## UE::Landscape::FRDGBuilderRecorder::IsRecording

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 129 · function

```
bool UE::Landscape::FRDGBuilderRecorder::IsRecording() const
```

Результат определяет оператор == для левого операнда State и правого операнда EState::Recording.

AST · строки 129–129

```
129 Возвращает State == EState::Recording
```

<a id="sym-1455290"></a>

## UE::Landscape::FRDGBuilderRecorder::StartRecording

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 134 · prototype

```
void UE::Landscape::FRDGBuilderRecorder::StartRecording()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454292)

Комментарий исходника

```
Starts recording commands
```

<a id="sym-1455291"></a>

## UE::Landscape::FRDGBuilderRecorder::StopRecording

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 139 · prototype

```
void UE::Landscape::FRDGBuilderRecorder::StopRecording()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454293)

Комментарий исходника

```
Stops recording commands. A call to Flush is needed to ensure any pending command is flushed to the render thread (use StopRecordingAndFlush to do both)
```

<a id="sym-1455292"></a>

## UE::Landscape::FRDGBuilderRecorder::StopRecordingAndFlush

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 145 · prototype

```
void UE::Landscape::FRDGBuilderRecorder::StopRecordingAndFlush(FRDGEventName && EventName)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454294)

Комментарий исходника

```
Stops recording commands and flushes them to the render thread. Expects the recorder to be in Recording mode and changes it to Immediate mode.
@param EventName RDG event name to use on the render command's FRDGBuilder
```

<a id="sym-1455293"></a>

## UE::Landscape::FRDGBuilderRecorder::Flush

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 151 · prototype

```
void UE::Landscape::FRDGBuilderRecorder::Flush(FRDGEventName && EventName)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454295)

Комментарий исходника

```
Flushes any pending command to the render thread
@param EventName RDG event name to use on the render command's FRDGBuilder
```

<a id="sym-1455294"></a>

## UE::Landscape::FRDGBuilderRecorder::EnqueueRDGCommand

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 159 · prototype

```
void UE::Landscape::FRDGBuilderRecorder::EnqueueRDGCommand(FRDGRecorderRDGCommand InRDGCommand,TConstArrayView<FRDGExternalTextureAccessFinal> InRDGExternalTextureAccessFinalList={})
```

[Разбор связанной реализации](symbols-1455.md#sym-1454297)

Комментарий исходника

```
Records a FRDGRecorderRDGCommand to execute when registering passes to the single FRDGBuilder when in Recording mode or pushes it immediately to the render thread when in Immediate mode

@param InRDGCommand Lambda to execute on the render thread
@param InRDGTextureAccessFinalList (optional) : list of external texture with the RHIAccess they should have when executing the FRDGBuilder. This is to prevent the RDG from auto-transitioning to SRVMask at the end
```

<a id="sym-1455295"></a>

## UE::Landscape::FRDGBuilderRecorder::EnqueueRenderCommand

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 166 · prototype

```
void UE::Landscape::FRDGBuilderRecorder::EnqueueRenderCommand(FRDGRecorderRenderCommand InRenderCommand)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454299)

Комментарий исходника

```
Records a FRDGRecorderRenderCommand to execute when registering passes to the single FRDGBuilder when in Recording mode or pushes it immediately to the render thread when in Immediate mode

@param InRenderCommand Lambda to execute on the render thread
```

<a id="sym-1455296"></a>

## UE::Landscape::FRDGBuilderRecorder::IsEmpty

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 171 · prototype

```
bool UE::Landscape::FRDGBuilderRecorder::IsEmpty() const
```

[Разбор связанной реализации](symbols-1455.md#sym-1454302)

Комментарий исходника

```
@return true if there's no command currently recorded
```

<a id="sym-1455297"></a>

## UE::Landscape::FRDGBuilderRecorder::Clear

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 177 · prototype

```
void UE::Landscape::FRDGBuilderRecorder::Clear()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454303)

Комментарий исходника

```
Cancels all recorder operations. This must be used if the FRDGEventRenderRecorder is "cancelled" (i.e. its sequence of operations is not flushed to a render command).
 Otherwise, there will be an assert in ~FRDGBuilderRecorder().
```

<a id="sym-1455298"></a>

## UE::Landscape::FRDGBuilderRecorder::FScopedBreadcrumbEvent::FScopedBreadcrumbEvent

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 198 · function

```
UE::Landscape::FRDGBuilderRecorder::FScopedBreadcrumbEvent::FScopedBreadcrumbEvent(FRDGBuilderRecorder & InRecorder,TCHAR const (& StaticName)[N],FRDGEventName && EventName)
```

AST · строки 198–214

```
199 Инициализирует — : Recorder(&InRecorder) , RDGEvent(MakeShared<TOptional<TRDGEventScopeGuard<FRDGScope_RHI>>>())
204 Вызывает Recorder->EnqueueRDGCommand( [ RDGEvent = RDGEvent, &StaticName = StaticName, EventName = MoveTemp(EventName) ](FRDGBuilder& GraphBuilder) mutable { // Allocate the TOptional<TRDGEventScopeGuard> now in order to insert the tag : RDG_EVENT_SCOPE_CONSTRUCT(*RDGEvent, GraphBuilder, true, ERDGScopeFlags::None, RHI_GPU_STAT_ARGS_NONE, StaticName, MoveTemp(EventName)); })
```

<a id="sym-1455299"></a>

## UE::Landscape::FRDGBuilderRecorder::FScopedBreadcrumbEvent::FScopedBreadcrumbEvent::__anon2f71c3920102

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 210 · function

```
UE::Landscape::FRDGBuilderRecorder::FScopedBreadcrumbEvent::FScopedBreadcrumbEvent::__anon2f71c3920102(FRDGBuilder& GraphBuilder)
```

Лямбда AST · строки 210–213

```
205 Захват лямбды — [ RDGEvent = RDGEvent, &StaticName = StaticName, EventName = MoveTemp(EventName) ]
212 Вызывает RDG_EVENT_SCOPE_CONSTRUCT(*RDGEvent, GraphBuilder, true, ERDGScopeFlags::None, RHI_GPU_STAT_ARGS_NONE, StaticName, MoveTemp(EventName))
```

<a id="sym-1455300"></a>

## UE::Landscape::FRDGBuilderRecorder::FScopedBreadcrumbEvent::~FScopedBreadcrumbEvent

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 216 · function

```
UE::Landscape::FRDGBuilderRecorder::FScopedBreadcrumbEvent::~FScopedBreadcrumbEvent()
```

AST · строки 216–223

```
218 Вызывает Recorder->EnqueueRDGCommand([RDGEvent = RDGEvent](FRDGBuilder& GraphBuilder) { // Reset the TOptional in order to delete the TRDGEventScopeGuard, which will remove the tag : RDGEvent->Reset(); })
```

<a id="sym-1455301"></a>

## UE::Landscape::FRDGBuilderRecorder::FScopedBreadcrumbEvent::~FScopedBreadcrumbEvent::__anon2f71c3920202

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 219 · function

```
UE::Landscape::FRDGBuilderRecorder::FScopedBreadcrumbEvent::~FScopedBreadcrumbEvent::__anon2f71c3920202(FRDGBuilder& GraphBuilder)
```

Лямбда AST · строки 219–222

```
218 Захват лямбды — [RDGEvent = RDGEvent]
221 Вызывает RDGEvent->Reset()
```

<a id="sym-1455302"></a>

## UE::Landscape::GetTypeHash

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 252 · prototype

```
uint32 UE::Landscape::GetTypeHash(const FTextureCopyRequest & InKey)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454310)

<a id="sym-1455303"></a>

## UE::Landscape::operator ==

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 253 · prototype

```
bool UE::Landscape::operator ==(const FTextureCopyRequest & InEntryA,const FTextureCopyRequest & InEntryB)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454311)

<a id="sym-1455304"></a>

## UE::Landscape::FTextureCopyChannelMapping::FTextureCopyChannelMapping

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 260 · function

```
UE::Landscape::FTextureCopyChannelMapping::FTextureCopyChannelMapping()
```

AST · строки 260–262

```
261 Инициализирует — : Mappings{ INDEX_NONE, INDEX_NONE, INDEX_NONE, INDEX_NONE }
262 Пустое тело функции.
```

<a id="sym-1455305"></a>

## UE::Landscape::FTextureCopyChannelMapping::operator []

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 264 · function

```
int8 & UE::Landscape::FTextureCopyChannelMapping::operator [](int32 Index)
```

Возвращает результат индексирования Mappings значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Mappings.

Границы Ctags · строки 264–264

```
264 Возвращает Mappings[Index]
```

<a id="sym-1455306"></a>

## UE::Landscape::FTextureCopyChannelMapping::operator []

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 265 · function

```
const int8 UE::Landscape::FTextureCopyChannelMapping::operator [](int32 Index) const
```

Возвращает результат индексирования Mappings значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Mappings.

AST · строки 265–265

```
265 Возвращает Mappings[Index]
```

<a id="sym-1455307"></a>

## UE::Landscape::FBatchTextureCopy::AddWeightmapCopy

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 282 · prototype

```
bool UE::Landscape::FBatchTextureCopy::AddWeightmapCopy(UTexture * InDestination,int8 InDestinationSlice,int8 InDestinationChannel,const ULandscapeComponent * InComponent,ULandscapeLayerInfoObject * InLayerInfo)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454312)

Комментарий исходника

```
Uses the provided arguments to add proper source/destination entries to internal copy requests.
@param	InDestination	The texture used as a destination for the copy.
@param	InDestinationSlice	The Texture array slice to write to (use 0 for a Texture2D)
@param	InDestinationChannel	The channel used as a destination for the copy.
@param	InComponent		The component containing the wanted source weightmap.
@param	InLayerInfo		The layer info used to retrieve the proper source weightmap and channel.
@return True if the copy has been successfully added.
```

<a id="sym-1455308"></a>

## UE::Landscape::FBatchTextureCopy::ProcessTextureCopies

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 285 · prototype

```
bool UE::Landscape::FBatchTextureCopy::ProcessTextureCopies()
```

[Разбор связанной реализации](symbols-1455.md#sym-1454313)

Комментарий исходника

```
Process pending internal copy requests.
```

<a id="sym-1455309"></a>

## UE::Landscape::GetSharedAssetsPath

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 298 · prototype

```
FString UE::Landscape::GetSharedAssetsPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454304)

Комментарий исходника

```
Returns a generated path used for Landscape Shared Assets
@param	InPath	Path used as a basis to generate shared assets path. If /Temp/, it will be replaced by the last valid path used for level.
@return Path used for Landscape Shared Assets
```

<a id="sym-1455310"></a>

## UE::Landscape::GetSharedAssetsPath

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 305 · prototype

```
FString UE::Landscape::GetSharedAssetsPath(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454305)

Комментарий исходника

```
Returns a generated path used for Landscape Shared Assets
@param	InLevel		Level's Path will be used as a basis to generate shared assets path. If /Temp/, it will be replaced by the last valid path used for level.
@return Path used for Landscape Shared Assets
```

<a id="sym-1455311"></a>

## UE::Landscape::GetLayerInfoObjectPackageName

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 313 · prototype

```
FString UE::Landscape::GetLayerInfoObjectPackageName(const FName & InLayerName,const FString & InPackagePath,FName & OutLayerObjectName)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454306)

Комментарий исходника

```
Returns a generated package name for a Layer Info Object
@param	InLayerName	The LayerName of the Layer Info Object
@param	InPackagePath	Base package path that will be used, should be Current Level SharedAssetPath or the LandscapeEditorObject->TargetLayerAssetFilePath
@param	OutLayerObjectName	The generated object name for Layer Info Object
```

<a id="sym-1455312"></a>

## UE::Landscape::CreateTargetLayerInfo

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 321 · prototype

```
ULandscapeLayerInfoObject * UE::Landscape::CreateTargetLayerInfo(const FName & InLayerName,const FString & InFilePath)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454307)

Комментарий исходника

```
Creates a new layer info object, using the default template if available, or a new empty one. Sets asset file name as LayerName_LayerInfo_%d
@param	InLayerName	The layer name of the created asset info
@param	InFilePath	New asset file path, typically is CurrentLevel/SharedAssetPath or the LandscapeEditorObject->TargetLayerAssetFilePath->DirectoryPath
@return a new LandscapeLayerInfoObject.
```

<a id="sym-1455313"></a>

## UE::Landscape::CreateTargetLayerInfo

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 330 · prototype

```
ULandscapeLayerInfoObject * UE::Landscape::CreateTargetLayerInfo(const FName & InLayerName,const FString & InFilePath,const FString & InFileName)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454308)

Комментарий исходника

```
Creates a new layer info object, using the default template if available, or a new empty one at the path: InFilePath/InFilename
@param	InLayerName	The layer name of the created asset info
@param	InFilePath	New asset file path, typically is CurrentLevel/SharedAssetPath or the LandscapeEditorObject->TargetLayerAssetFilePath->DirectoryPath
@param	InFileName 	The unique file name of the created asset
@return a new LandscapeLayerInfoObject.
```

<a id="sym-1455314"></a>

## UE::Landscape::IsVisibilityLayer

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 333 · prototype

```
bool UE::Landscape::IsVisibilityLayer(const ULandscapeLayerInfoObject * InLayerInfoObject)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454309)

Комментарий исходника

```
Returns true if the provided layer info object is the current visibility layer.
```

<a id="sym-1455315"></a>

## UE::Landscape::CreateToolLandscapeMaterialInstanceConstant

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 340 · prototype

```
UMaterialInstance * UE::Landscape::CreateToolLandscapeMaterialInstanceConstant(UMaterialInterface * BaseMaterial)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454314)

Комментарий исходника

```
Returns a pointer to a newly created ULandscapeMaterialInstanceConstant
@param	BaseMaterial	The base material appended to the debug name and set as parent of MaterialInstance
@return  Pointer to ULandscapeMaterialInstanceConstant
```

<a id="sym-1455316"></a>

## UE::Landscape::CreateLandscapeLayerThumbnailMIC

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 344 · prototype

```
ULandscapeMaterialInstanceConstant * UE::Landscape::CreateLandscapeLayerThumbnailMIC(FMaterialUpdateContext & MaterialUpdateContext,UMaterialInterface * LandscapeMaterial,FName LayerName)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454315)

Комментарий исходника

```
Create a thumbnail material for a given layer. Can return nullptr if the option to disable landscape thumbnails has been turned on
```

<a id="sym-1455317"></a>

## UE::Landscape::ConvertTargetLayerNamesToString

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 347 · prototype

```
FString UE::Landscape::ConvertTargetLayerNamesToString(const TArrayView<const FName> & InTargetLayerNames)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454316)

Комментарий исходника

```
Concatenates the target layer names in parameter into a string
```

<a id="sym-1455318"></a>

## UE::Landscape::DeleteActors

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 357 · prototype

```
bool UE::Landscape::DeleteActors(const TArray<AActor * > & InActorsToDelete,UWorld * InWorld,bool bInAllowUI)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454318)

Комментарий исходника

```
Helper to delete one or multiple actors. 
@param InActorsToDelete the list of actors to delete. Cannot contain null entries and all actors should be part of the world passed in InWorld
@param InWorld world to which all actors to be deleted belong
@param bInAllowUI allows the standard delete actors UX to be displayed, allowing the user to remove lingering reference to these actors, etc.

@return true if all actors could be properly deleted
```

<a id="sym-1455319"></a>

## UE::Landscape::RetrieveTargetLayerNamesFromMaterial

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 367 · prototype

```
TArray<FName> UE::Landscape::RetrieveTargetLayerNamesFromMaterial(UMaterialInterface * InMaterial,bool bIncludeVisibilityLayer=true)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454321)

Комментарий исходника

```
Analyzes the material's material expressions and return the landscape target layer names declared in them
@param InMaterial the material to analyze
@param bIncludeVisibilityLayer when false, removes the landscape visibility layer from the list of names returned by the material

@return the list of unique target layer names declared in that material
```

<a id="sym-1455320"></a>

## UE::Landscape::LandscapeProxySortPredicate

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 372 · prototype

```
bool UE::Landscape::LandscapeProxySortPredicate(const TWeakObjectPtr<ALandscapeProxy> APtr,const TWeakObjectPtr<ALandscapeProxy> BPtr)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454323)

Комментарий исходника

```
Helper to sort ALandscapeProxy actors by their section base. Compares X axis values by default and Y values if needed
```

<a id="sym-1455321"></a>

## UE::Landscape::Grass::ConvertToNamedGrassTypesList

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 382 · prototype

```
TArray<TPair<FName,TObjectPtr<ULandscapeGrassType>>> UE::Landscape::Grass::ConvertToNamedGrassTypesList(const TMap<FName,TObjectPtr<ULandscapeGrassType>> & InNamedGrassTypes)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454324)

<a id="sym-1455322"></a>

## UE::Landscape::Grass::FilterValidNamedGrassTypes

Source/Runtime/Landscape/Public/LandscapeUtils.h, строка 384 · prototype

```
TMap<FName,TObjectPtr<ULandscapeGrassType>> UE::Landscape::Grass::FilterValidNamedGrassTypes(const TMap<FName,TObjectPtr<ULandscapeGrassType>> & InNamedGrassTypes)
```

[Разбор связанной реализации](symbols-1455.md#sym-1454326)

Комментарий исходника

```
From the list of named grass types, only retain those with a valid name and grass type.
```

<a id="sym-1455323"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogAndroidEvents)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1455324"></a>

## FAppEventManager::GetInstance

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 22 · function

```
FAppEventManager * FAppEventManager::GetInstance()
```

AST · строки 22–30

```
24 Если (!sInstance)
26   Записывает в sInstance значение new FAppEventManager()
29 Возвращает sInstance
```

<a id="sym-1455325"></a>

## GetAppEventName

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 32 · function

```
const TCHAR * GetAppEventName(EAppEventState State)
```

AST · строки 32–68

```
34 Объявляет — const TCHAR* Names[APP_EVENT_MAX_EVENTS] = { TEXT("APP_EVENT_STATE_WINDOW_CREATED"), TEXT("APP_EVENT_STATE_WINDOW_RESIZED"), TEXT("APP_EVENT_STATE_WINDOW_CHANGED"), TEXT("APP_EVENT_STATE_WINDOW_DESTROYED"), TEXT("APP_EVENT_STATE_WINDOW_REDRAW_NEEDED"), TEXT("APP_EVENT_STATE_ON_DESTROY"), TEXT("APP_EVENT_STATE_ON_PAUSE"), TEXT("APP_EVENT_STATE_ON_RESUME"), TEXT("APP_EVENT_STATE_ON_STOP"), TEXT("APP_EVENT_STATE_ON_START"), TEXT("APP_EVENT_STATE_WINDOW_LOST_FOCUS"), TEXT("APP_EVENT_STATE_WINDOW_GAINED_FOCUS"), TEXT("APP_EVENT_STATE_SAVE_STATE"), TEXT("APP_EVENT_STATE_APP_SUSPENDED"), TEXT("APP_EVENT_STATE_APP_ACTIVATED"), TEXT("APP_EVENT_STATE_SAFE_ZONE_UPDATED"), TEXT("APP_EVENT_RUN_CALLBACK"), };
54 Операция — static_assert(APP_EVENT_MAX_EVENTS == 17, "You must update this array if more app events are added!");
56 Если (State == APP_EVENT_STATE_INVALID)
58   Возвращает TEXT("APP_EVENT_STATE_INVALID")
60 Иначе
60   Если (State >= APP_EVENT_MAX_EVENTS || State < 0)
62     Возвращает TEXT("UnknownEAppEventStateValue")
64   Иначе
66     Возвращает Names[State]
```

<a id="sym-1455326"></a>

## FAppEventManager::SetAppIsActive

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 70 · function

```
void FAppEventManager::SetAppIsActive(bool bIsActive)
```

Выполняет присваивание bAppIsActive из bIsActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в bAppIsActive значение bIsActive
```

<a id="sym-1455327"></a>

## FAppEventManager::ResumePausedGameThread

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 75 · function

```
void FAppEventManager::ResumePausedGameThread()
```

AST · строки 75–93

```
77 Если (bAppIsActive || bTempRunningTriggered)
80   Завершает вызов без значения
83 Вызывает EnqueueAppEvent(APP_EVENT_STATE_APP_ACTIVATED)
85 Если (EventHandlerEvent)
87   Вызывает EventHandlerEvent->Trigger()
90 Записывает в bTempRunningTriggered значение true
```

<a id="sym-1455328"></a>

## FAppEventManager::KeepGameThreadPaused

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 95 · function

```
void FAppEventManager::KeepGameThreadPaused()
```

AST · строки 95–108

```
97 Если (bRunning && !bAppIsActive && bTempRunningTriggered)
99   Вызывает EnqueueAppEvent(APP_EVENT_STATE_APP_SUSPENDED)
102 Иначе
107 Записывает в bTempRunningTriggered значение false
```

<a id="sym-1455329"></a>

## FAppEventManager::Tick

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 111 · function

```
void FAppEventManager::Tick()
```

AST · строки 111–217

```
113 Вызывает check(IsInGameThread())
114 Цикл с условием — while (!Queue.IsEmpty())
116   Объявляет — FAppEventPacket Event = DequeueAppEvent();
117   Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("FAppEventManager::Tick processing, %d"), int(Event.State))
119   Выбор ветви — switch (Event.State)
121     Ветка APP_EVENT_STATE_WINDOW_CREATED
122       Вызывает FAndroidWindow::EventManagerUpdateWindowDimensions(Event.Data.WindowWidth, Event.Data.WindowHeight)
123       Записывает в bCreateWindow значение true
124       Выходит из ближайшего цикла или switch — break;
125     Ветка APP_EVENT_STATE_WINDOW_RESIZED
127       Вызывает FAndroidWindow::EventManagerUpdateWindowDimensions(Event.Data.WindowWidth, Event.Data.WindowHeight)
128       Вызывает ExecWindowResized()
129       Выходит из ближайшего цикла или switch — break;
130     Ветка APP_EVENT_STATE_WINDOW_CHANGED
134       Вызывает ExecWindowResized()
135       Выходит из ближайшего цикла или switch — break;
136     Ветка APP_EVENT_STATE_SAVE_STATE
137       Записывает в bSaveState значение true
138       Выходит из ближайшего цикла или switch — break;
139     Ветка APP_EVENT_STATE_WINDOW_DESTROYED
140       Записывает в bHaveWindow значение false
141       Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("APP_EVENT_STATE_WINDOW_DESTROYED, %d, %d, %d"), int(bRunning), int(bWindowInFocus), int(bHaveGame))
142       Выходит из ближайшего цикла или switch — break;
143     Ветка APP_EVENT_STATE_ON_START
145       Выходит из ближайшего цикла или switch — break;
146     Ветка APP_EVENT_STATE_ON_DESTROY
147       Вызывает check(bHaveWindow == false)
148       Вызывает check(IsEngineExitRequested())
149       Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("APP_EVENT_STATE_ON_DESTROY"))
150       Выходит из ближайшего цикла или switch — break;
151     Ветка APP_EVENT_STATE_ON_STOP
152       Записывает в bHaveGame значение false
153       Вызывает ReleaseMicrophone(false)
154       Выходит из ближайшего цикла или switch — break;
155     Ветка APP_EVENT_STATE_ON_PAUSE
156       Вызывает FAndroidAppEntry::OnPauseEvent()
157       Записывает в bHaveGame значение false
158       Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("APP_EVENT_STATE_ON_PAUSE, %d, %d, %d"), int(bRunning), int(bWindowInFocus), int(bHaveGame))
159       Выходит из ближайшего цикла или switch — break;
160     Ветка APP_EVENT_STATE_ON_RESUME
161       Записывает в bHaveGame значение true
162       Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("APP_EVENT_STATE_ON_RESUME, %d, %d, %d"), int(bRunning), int(bWindowInFocus), int(bHaveGame))
163       Выходит из ближайшего цикла или switch — break;
166     Ветка APP_EVENT_STATE_WINDOW_GAINED_FOCUS
167       Записывает в bWindowInFocus значение true
168       Выходит из ближайшего цикла или switch — break;
169     Ветка APP_EVENT_STATE_WINDOW_LOST_FOCUS
170       Записывает в bWindowInFocus значение false
171       Выходит из ближайшего цикла или switch — break;
172     Ветка APP_EVENT_RUN_CALLBACK
174       Вызывает UE_LOGF(LogAndroidEvents, Display, "Event thread callback running.")
175       Вызывает Event.Data.CallbackFunc()
176       Выходит из ближайшего цикла или switch — break;
178     Ветка APP_EVENT_STATE_APP_ACTIVATED
179       Записывает в bRunning значение true
180       Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("Execution will be resumed!"))
181       Выходит из ближайшего цикла или switch — break;
182     Ветка APP_EVENT_STATE_APP_SUSPENDED
183       Записывает в bRunning значение false
184       Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("Execution will be paused..."))
185       Выходит из ближайшего цикла или switch — break;
186     Ветка APP_EVENT_STATE_SAFE_ZONE_UPDATED
187       Вызывает FCoreDelegates::OnSafeFrameChangedEvent.Broadcast()
188       Выходит из ближайшего цикла или switch — break;
189     Ветка default
190       Вызывает UE_LOGF(LogAndroidEvents, Display, "Application Event : %u  not handled. ", Event.State)
193   Если (bCreateWindow)
196     Если (bWindowInFocus)
198       Вызывает ExecWindowCreated()
199       Записывает в bCreateWindow значение false
200       Записывает в bHaveWindow значение true
201       Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("ExecWindowCreated, %d, %d, %d"), int(bRunning), int(bHaveWindow), int(bHaveGame))
206 Если (EmptyQueueHandlerEvent)
208   Вызывает EmptyQueueHandlerEvent->Trigger()
211 Если (!bRunning)
213   Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("FAppEventManager::Tick EventHandlerEvent Wait "))
214   Вызывает EventHandlerEvent->Wait()
215   Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("FAppEventManager::Tick EventHandlerEvent DONE Wait "))
```

<a id="sym-1455330"></a>

## FAppEventManager::ReleaseMicrophone

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 219 · function

```
void FAppEventManager::ReleaseMicrophone(bool shuttingDown)
```

AST · строки 219–230

```
221 Если (FModuleManager::Get().IsModuleLoaded("Voice"))
223   Вызывает UE_LOGF(LogAndroidEvents, Log, "Android release microphone")
224   Если (shuttingDown)
226     Вызывает UE_LOGF(LogAndroidEvents, Warning, "Android release microphone - Voice module shutting down - CANNOT RESUME")
228   Вызывает FModuleManager::Get().UnloadModule("Voice", shuttingDown)
```

<a id="sym-1455331"></a>

## FAppEventManager::TriggerEmptyQueue

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 232 · function

```
void FAppEventManager::TriggerEmptyQueue()
```

AST · строки 232–238

```
234 Если (EmptyQueueHandlerEvent)
236   Вызывает EmptyQueueHandlerEvent->Trigger()
```

<a id="sym-1455332"></a>

## FAppEventManager::FAppEventManager

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 240 · function

```
FAppEventManager::FAppEventManager()
```

AST · строки 240–271

```
240 Инициализирует — : EventHandlerEvent(nullptr) ,EmptyQueueHandlerEvent(nullptr) ,FirstInitialized(false) ,bCreateWindow(false) ,bWindowInFocus(true) ,bSaveState(false) ,bAudioPaused(false) ,bHaveWindow(false) ,bHaveGame(false) ,bRunning(false) ,bTempRunningTriggered(false) ,bAppIsActive(false)
254 Вызывает pthread_mutex_init(&QueueMutex, NULL)
256 Объявляет — IConsoleVariable* CVarScale = IConsoleManager::Get().FindConsoleVariable(TEXT("r.MobileContentScaleFactor"));
257 Вызывает check(CVarScale)
258 Вызывает CVarScale->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&FAppEventManager::OnScaleFactorChanged))
260 Объявляет — IConsoleVariable* CVarResX = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.DesiredResX"));
261 Если (CVarResX != nullptr)
263   Вызывает CVarResX->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&FAppEventManager::OnScaleFactorChanged))
266 Объявляет — IConsoleVariable* CVarResY = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.DesiredResY"));
267 Если (CVarResY != nullptr)
269   Вызывает CVarResY->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&FAppEventManager::OnScaleFactorChanged))
```

<a id="sym-1455333"></a>

## FAppEventManager::OnScaleFactorChanged

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 273 · function

```
void FAppEventManager::OnScaleFactorChanged(IConsoleVariable * CVar)
```

AST · строки 273–284

```
275 Если ((CVar->GetFlags() & ECVF_SetByMask) == ECVF_SetByConsole)
277   Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("FAppEventManager::OnScaleFactorChanged with flags=0x%x"), CVar->GetFlags())
278   Вызывает FAppEventManager::GetInstance()->ExecWindowResized()
280 Иначе
282   Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("NOOP FAppEventManager::OnScaleFactorChanged with flags=0x%x"), CVar->GetFlags())
```

<a id="sym-1455334"></a>

## FAppEventManager::HandleWindowCreated_EventThread

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 286 · function

```
void FAppEventManager::HandleWindowCreated_EventThread(void * InWindow)
```

AST · строки 286–307

```
288 Если (InWindow == nullptr)
290   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAppEventManager::HandleWindowCreated_EventThread was given a NULL window so IGNORE."))
291   Завершает вызов без значения
294 Объявляет — bool AlreadyInited = FirstInitialized;
298 Вызывает FAndroidWindow::AcquireWindowRef((ANativeWindow*)InWindow)
299 Вызывает FAndroidWindow::SetHardwareWindow_EventThread(InWindow)
301 Если (!AlreadyInited)
304   Записывает в FirstInitialized значение true
306 Вызывает EnqueueAppEvent(APP_EVENT_STATE_WINDOW_CREATED, FAppEventData((ANativeWindow*)InWindow))
```

<a id="sym-1455335"></a>

## FAppEventManager::HandleWindowClosed_EventThread

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 309 · function

```
void FAppEventManager::HandleWindowClosed_EventThread()
```

AST · строки 309–322

```
311 Объявляет — void* ActiveWindow = FAndroidWindow::GetHardwareWindow_EventThread();
313 Если (ActiveWindow == nullptr)
315   Завершает вызов без значения
318 Вызывает FAndroidWindow::ReleaseWindowRef((ANativeWindow*)ActiveWindow)
319 Вызывает FAndroidWindow::SetHardwareWindow_EventThread(nullptr)
321 Вызывает EnqueueAppEvent(APP_EVENT_STATE_WINDOW_DESTROYED)
```

<a id="sym-1455336"></a>

## FAppEventManager::SetEventHandlerEvent

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 325 · function

```
void FAppEventManager::SetEventHandlerEvent(FEvent * InEventHandlerEvent)
```

Выполняет присваивание EventHandlerEvent из InEventHandlerEvent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 325–328

```
327 Записывает в EventHandlerEvent значение InEventHandlerEvent
```

<a id="sym-1455337"></a>

## FAppEventManager::SetEmptyQueueHandlerEvent

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 330 · function

```
void FAppEventManager::SetEmptyQueueHandlerEvent(FEvent * InEventHandlerEvent)
```

Выполняет присваивание EmptyQueueHandlerEvent из InEventHandlerEvent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–333

```
332 Записывает в EmptyQueueHandlerEvent значение InEventHandlerEvent
```

<a id="sym-1455338"></a>

## FAppEventManager::ExecWindowCreated

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 335 · function

```
void FAppEventManager::ExecWindowCreated()
```

AST · строки 335–359

```
337 Вызывает UE_LOGF(LogAndroidEvents, Display, "ExecWindowCreated (using new behavior %d)", FAndroidMisc::UseNewWindowBehavior())
340 Объявляет — FPlatformRect ScreenRect = FAndroidWindow::GetScreenRect();
341 Вызывает FSystemResolution::RequestResolutionChange(ScreenRect.Right - ScreenRect.Left, ScreenRect.Bottom - ScreenRect.Top, EWindowMode::Fullscreen)
346 Объявляет — TOptional<FAndroidWindow::FNativeAccessor> MainWindowAccessor = FAndroidWindowManager::Get().GetMainWindowAsNativeAccessor(false);
347 Вызывает FAndroidAppEntry::ReInitWindow(MainWindowAccessor)
348 Вызывает FAndroidApplication::OnWindowSizeChanged()
350 Если (FAndroidMisc::UseNewWindowBehavior())
353   Объявляет — const auto& OnWindowCreatedCallback = FPlatformDynamicRHI::GetRHIOnWindowCreatedCallback();
354   Если (OnWindowCreatedCallback)
356     Вызывает OnWindowCreatedCallback()
```

<a id="sym-1455339"></a>

## FAppEventManager::ExecWindowResized

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 361 · function

```
void FAppEventManager::ExecWindowResized()
```

AST · строки 361–375

```
363 Если (bRunning)
365   Вызывает FlushRenderingCommands()
367 Вызывает FAndroidWindow::InvalidateCachedScreenRect()
372 Объявляет — TOptional<FAndroidWindow::FNativeAccessor> MainWindowAccessor = FAndroidWindowManager::Get().GetMainWindowAsNativeAccessor(false);
373 Вызывает FAndroidAppEntry::ReInitWindow(MainWindowAccessor)
374 Вызывает FAndroidApplication::OnWindowSizeChanged()
```

<a id="sym-1455340"></a>

## FAppEventManager::PauseAudio

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 377 · function

```
void FAppEventManager::PauseAudio()
```

AST · строки 377–397

```
379 Если (!GEngine || !GEngine->IsInitialized())
381   Вызывает UE_LOGF(LogAndroidEvents, Log, "Engine not initialized, not pausing Android audio")
382   Завершает вызов без значения
385 Записывает в bAudioPaused значение true
386 Вызывает UE_LOGF(LogAndroidEvents, Log, "Android pause audio")
388 Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
389 Если (AudioDevice)
391   Объявляет — FAudioCommandFence Fence;
392   Вызывает Fence.BeginFence()
393   Вызывает Fence.Wait()
395   Вызывает AudioDevice->SuspendContext()
```

<a id="sym-1455341"></a>

## FAppEventManager::ResumeAudio

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 400 · function

```
void FAppEventManager::ResumeAudio()
```

AST · строки 400–416

```
402 Если (!GEngine || !GEngine->IsInitialized())
404   Вызывает UE_LOGF(LogAndroidEvents, Log, "Engine not initialized, not resuming Android audio")
405   Завершает вызов без значения
408 Записывает в bAudioPaused значение false
409 Вызывает UE_LOGF(LogAndroidEvents, Log, "Android resume audio")
411 Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
412 Если (AudioDevice)
414   Вызывает AudioDevice->ResumeContext()
```

<a id="sym-1455342"></a>

## FAppEventManager::EnqueueAppEvent

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 419 · function

```
void FAppEventManager::EnqueueAppEvent(EAppEventState InState,FAppEventData && InData)
```

AST · строки 419–438

```
421 Объявляет — FAppEventPacket Event;
422 Записывает в Event.State значение InState
423 Записывает в Event.Data значение InData
425 Объявляет — int rc = pthread_mutex_lock(&QueueMutex);
426 Вызывает check(rc == 0)
427 Вызывает Queue.Enqueue(Event)
429 Если (EmptyQueueHandlerEvent)
431   Вызывает EmptyQueueHandlerEvent->Reset()
434 Записывает в rc значение pthread_mutex_unlock(&QueueMutex)
435 Вызывает check(rc == 0)
437 Вызывает STANDALONE_DEBUG_LOGf(LogAndroidEvents, TEXT("LogAndroidEvents::EnqueueAppEvent : %u, [width=%d, height=%d], tid = %d, %s"), InState, InData.WindowWidth, InData.WindowHeight, gettid(), GetAppEventName(InState))
```

<a id="sym-1455343"></a>

## FAppEventManager::DequeueAppEvent

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 440 · function

```
FAppEventPacket FAppEventManager::DequeueAppEvent()
```

AST с фрагментами · строки 440–454

```
442 Объявляет — int rc = pthread_mutex_lock(&QueueMutex);
443 Вызывает check(rc == 0)
445 Объявляет — FAppEventPacket OutData;
446 Вызывает Queue.Dequeue( OutData )
448 Записывает в rc значение pthread_mutex_unlock(&QueueMutex)
449 Вызывает check(rc == 0)
451 Вызывает UE_LOGF(LogAndroidEvents, Display, "LogAndroidEvents::DequeueAppEvent : %u, [width=%d, height=%d], %ls", OutData.State, OutData.Data.WindowWidth, OutData.Data.WindowHeight, GetAppEventName(OutData.State))
453 Возвращает OutData
```

<a id="sym-1455344"></a>

## FAppEventManager::IsGamePaused

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 457 · function

```
bool FAppEventManager::IsGamePaused()
```

Возвращает результат применения оператора ! к bRunning.

AST · строки 457–460

```
459 Возвращает !bRunning
```

<a id="sym-1455345"></a>

## FAppEventManager::IsGameInFocus

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 463 · function

```
bool FAppEventManager::IsGameInFocus()
```

AST · строки 463–470

```
465 Ветка препроцессора — #if USE_ANDROID_STANDALONE
466   Возвращает (bWindowInFocus && bHaveWindow && bHaveGame)
467   Ветка препроцессора — #else
468     Возвращает (bWindowInFocus && bHaveWindow)
```

<a id="sym-1455346"></a>

## FAppEventManager::WaitForEventInQueue

Source/Runtime/Launch/Private/Android/AndroidEventManager.cpp, строка 473 · function

```
bool FAppEventManager::WaitForEventInQueue(EAppEventState InState,double TimeoutSeconds)
```

AST · строки 473–521

```
475 Объявляет — bool FoundEvent = false;
476 Объявляет — double StopTime = FPlatformTime::Seconds() + TimeoutSeconds;
478 Объявляет — TQueue<FAppEventPacket, EQueueMode::Spsc> HoldingQueue;
479 Цикл с условием — while (!FoundEvent)
481   Объявляет — int rc = pthread_mutex_lock(&QueueMutex);
482   Вызывает check(rc == 0)
485   Цикл с условием — while (!Queue.IsEmpty())
487     Объявляет — FAppEventPacket OutData;
488     Вызывает Queue.Dequeue(OutData)
490     Если (OutData.State == InState)
491       Записывает в FoundEvent значение true
493     Вызывает HoldingQueue.Enqueue(OutData)
496   Если (FoundEvent)
497     Выходит из ближайшего цикла или switch — break;
500   Если (FPlatformTime::Seconds() > StopTime)
501     Выходит из ближайшего цикла или switch — break;
504   Записывает в rc значение pthread_mutex_unlock(&QueueMutex)
505   Вызывает check(rc == 0)
506   Вызывает FPlatformProcess::Sleep(0.01f)
510 Цикл с условием — while (!HoldingQueue.IsEmpty())
512   Объявляет — FAppEventPacket OutData;
513   Вызывает HoldingQueue.Dequeue(OutData)
514   Вызывает Queue.Enqueue(OutData)
517 Объявляет — int rc = pthread_mutex_unlock(&QueueMutex);
518 Вызывает check(rc == 0)
520 Возвращает FoundEvent
```

<a id="sym-1455347"></a>

## InitWebRTCOnAndroid

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 56 · prototype

```
void InitWebRTCOnAndroid(JavaVM *)
```

Комментарий исходника

```
NOTE: We don't want WebRTC logic to always run.
Plugins that wish to use WebRTC should provide an implementation of this method.
```

<a id="sym-1455348"></a>

## AndroidJavaEnv::GetGameActivityThis

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 78 · function

```
jobject AndroidJavaEnv::GetGameActivityThis()
```

AST · строки 78–81

```
80 Возвращает FJavaWrapper::GameActivityThis
```

<a id="sym-1455349"></a>

## FJavaWrapper::FindClassesAndMethods

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 83 · function

```
void FJavaWrapper::FindClassesAndMethods(JNIEnv * Env)
```

AST · строки 83–219

```
85 Объявляет — auto bIsOptional = false;
86 Записывает в GameActivityClassID значение UE::Jni::Class<UE::Jni::FGameActivity>
87 Записывает в AndroidThunkJava_ShowConsoleWindow значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_ShowConsoleWindow", "(Ljava/lang/String;)V", bIsOptional)
88 Записывает в AndroidThunkJava_ShowVirtualKeyboardInputDialog значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_ShowVirtualKeyboardInputDialog", "(ILjava/lang/String;Ljava/lang/String;)V", bIsOptional)
89 Записывает в AndroidThunkJava_HideVirtualKeyboardInputDialog значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_HideVirtualKeyboardInputDialog", "()V", bIsOptional)
90 Записывает в AndroidThunkJava_ShowVirtualKeyboardInput значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_ShowVirtualKeyboardInput", "(ILjava/lang/String;Ljava/lang/String;)V", bIsOptional)
91 Записывает в AndroidThunkJava_HideVirtualKeyboardInput значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_HideVirtualKeyboardInput", "()V", bIsOptional)
92 Записывает в AndroidThunkJava_LaunchURL значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_LaunchURL", "(Ljava/lang/String;)V", bIsOptional)
93 Записывает в AndroidThunkJava_GetAssetManager значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetAssetManager", "()Landroid/content/res/AssetManager;", bIsOptional)
94 Записывает в AndroidThunkJava_Minimize значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_Minimize", "()V", bIsOptional)
95 Записывает в AndroidThunkJava_ClipboardCopy значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_ClipboardCopy", "(Ljava/lang/String;)V", bIsOptional)
96 Записывает в AndroidThunkJava_ClipboardPaste значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_ClipboardPaste", "()Ljava/lang/String;", bIsOptional)
97 Записывает в AndroidThunkJava_ForceQuit значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_ForceQuit", "()V", bIsOptional)
98 Записывает в AndroidThunkJava_GetFontDirectory значение FindStaticMethod(Env, GameActivityClassID, "AndroidThunkJava_GetFontDirectory", "()Ljava/lang/String;", bIsOptional)
99 Записывает в AndroidThunkJava_Vibrate значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_Vibrate", "(II)V", bIsOptional)
100 Записывает в AndroidThunkJava_IsMusicActive значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_IsMusicActive", "()Z", bIsOptional)
101 Записывает в AndroidThunkJava_IsScreensaverEnabled значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_IsScreensaverEnabled", "()Z", bIsOptional)
102 Записывает в AndroidThunkJava_KeepScreenOn значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_KeepScreenOn", "(Z)V", bIsOptional)
103 Записывает в AndroidThunkJava_InitHMDs значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_InitHMDs", "()V", bIsOptional)
104 Записывает в AndroidThunkJava_DismissSplashScreen значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_DismissSplashScreen", "()V", bIsOptional)
105 Записывает в AndroidThunkJava_ShowProgressDialog значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_ShowProgressDialog", "(ZLjava/lang/String;ZI)V", bIsOptional)
106 Записывает в AndroidThunkJava_UpdateProgressDialog значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_UpdateProgressDialog", "(I)V", bIsOptional)
107 Записывает в AndroidThunkJava_GetInputDeviceInfo значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetInputDeviceInfo", "(I)Lcom/epicgames/unreal/GameActivity$InputDeviceInfo;", bIsOptional)
108 Записывает в AndroidThunkJava_SetInputDeviceVibrators значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_SetInputDeviceVibrators", "(IIIII)Z", bIsOptional)
109 Записывает в AndroidThunkJava_IsGamepadAttached значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_IsGamepadAttached", "()Z", bIsOptional)
110 Записывает в AndroidThunkJava_HasMetaDataKey значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_HasMetaDataKey", "(Ljava/lang/String;)Z", bIsOptional)
111 Записывает в AndroidThunkJava_GetMetaDataBoolean значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetMetaDataBoolean", "(Ljava/lang/String;)Z", bIsOptional)
112 Записывает в AndroidThunkJava_GetMetaDataInt значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetMetaDataInt", "(Ljava/lang/String;)I", bIsOptional)
113 Записывает в AndroidThunkJava_GetMetaDataLong значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetMetaDataLong", "(Ljava/lang/String;)J", bIsOptional)
114 Записывает в AndroidThunkJava_GetMetaDataFloat значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetMetaDataFloat", "(Ljava/lang/String;)F", bIsOptional)
115 Записывает в AndroidThunkJava_GetMetaDataString значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetMetaDataString", "(Ljava/lang/String;)Ljava/lang/String;", bIsOptional)
116 Записывает в AndroidThunkJava_SetSustainedPerformanceMode значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_SetSustainedPerformanceMode", "(Z)V", bIsOptional)
117 Записывает в AndroidThunkJava_ShowHiddenAlertDialog значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_ShowHiddenAlertDialog", "()V", bIsOptional)
118 Записывает в AndroidThunkJava_LocalNotificationScheduleAtTime значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_LocalNotificationScheduleAtTime", "(Ljava/lang/String;ZLjava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;I)I", bIsOptional)
119 Записывает в AndroidThunkJava_LocalNotificationClearAll значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_LocalNotificationClearAll", "()V", bIsOptional)
120 Записывает в AndroidThunkJava_LocalNotificationExists значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_LocalNotificationExists", "(I)Z", bIsOptional)
121 Записывает в AndroidThunkJava_LocalNotificationGetLaunchNotification значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_LocalNotificationGetLaunchNotification", "()Lcom/epicgames/unreal/GameActivity$LaunchNotification;", bIsOptional)
122 Записывает в AndroidThunkJava_LocalNotificationDestroyIfExists значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_LocalNotificationDestroyIfExists", "(I)Z", bIsOptional)
123 Записывает в AndroidThunkJava_GetNetworkConnectionType значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetNetworkConnectionType", "()I", bIsOptional)
124 Записывает в AndroidThunkJava_AddNetworkListener значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_AddNetworkListener", "()V", bIsOptional)
125 Записывает в AndroidThunkJava_RemoveNetworkListener значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_AddNetworkListener", "()V", bIsOptional)
126 Записывает в AndroidThunkJava_GetAndroidId значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetAndroidId", "()Ljava/lang/String;", bIsOptional)
127 Записывает в AndroidThunkJava_ShareURL значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_ShareURL", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;II)V", bIsOptional)
128 Записывает в AndroidThunkJava_IsPackageInstalled значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_IsPackageInstalled", "(Ljava/lang/String;)Z", bIsOptional)
129 Записывает в AndroidThunkJava_LaunchPackage значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_LaunchPackage", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Z", bIsOptional)
130 Записывает в AndroidThunkJava_SendBroadcast значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_SendBroadcast", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Z)Z", bIsOptional)
131 Записывает в AndroidThunkJava_HasIntentExtrasKey значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_HasIntentExtrasKey", "(Ljava/lang/String;)Z", bIsOptional)
132 Записывает в AndroidThunkJava_GetIntentExtrasBoolean значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetIntentExtrasBoolean", "(Ljava/lang/String;)Z", bIsOptional)
133 Записывает в AndroidThunkJava_GetIntentExtrasInt значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetIntentExtrasInt", "(Ljava/lang/String;)I", bIsOptional)
134 Записывает в AndroidThunkJava_GetIntentExtrasString значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetIntentExtrasString", "(Ljava/lang/String;)Ljava/lang/String;", bIsOptional)
135 Записывает в AndroidThunkJava_GetIntentDataAsString значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetIntentDataAsString", "()Ljava/lang/String;", bIsOptional)
136 Записывает в AndroidThunkJava_PushSensorEvents значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_PushSensorEvents", "()V", bIsOptional)
137 Записывает в AndroidThunkJava_SetOrientation значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_SetOrientation", "(I)V", bIsOptional)
138 Записывает в AndroidThunkJava_HasSharedPreference значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_HasSharedPreference", "(Ljava/lang/String;Ljava/lang/String;)Z", bIsOptional)
139 Записывает в AndroidThunkJava_SetSharedPreferenceBoolean значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_SetSharedPreferenceBoolean", "(Ljava/lang/String;Ljava/lang/String;Z)V", bIsOptional)
140 Записывает в AndroidThunkJava_GetSharedPreferenceBoolean значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetSharedPreferenceBoolean", "(Ljava/lang/String;Ljava/lang/String;Z)Z", bIsOptional)
141 Записывает в AndroidThunkJava_SetSharedPreferenceInt значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_SetSharedPreferenceInt", "(Ljava/lang/String;Ljava/lang/String;I)V", bIsOptional)
142 Записывает в AndroidThunkJava_GetSharedPreferenceInt значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetSharedPreferenceInt", "(Ljava/lang/String;Ljava/lang/String;I)I", bIsOptional)
143 Записывает в AndroidThunkJava_SetSharedPreferenceString значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_SetSharedPreferenceString", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", bIsOptional)
144 Записывает в AndroidThunkJava_GetSharedPreferenceString значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetSharedPreferenceString", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;", bIsOptional)
145 Записывает в AndroidThunkJava_DeleteSharedPreference значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_DeleteSharedPreference", "(Ljava/lang/String;Ljava/lang/String;)V", bIsOptional)
146 Записывает в AndroidThunkJava_DeleteSharedPreferenceGroup значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_DeleteSharedPreferenceGroup", "(Ljava/lang/String;)V", bIsOptional)
147 Записывает в AndroidThunkJava_GetCacheDir значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetCacheDir", "()Ljava/lang/String;", bIsOptional)
150 Записывает в AndroidThunkJava_IsScreenCaptureDisabled значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_IsScreenCaptureDisabled", "()Z", bIsOptional)
151 Записывает в AndroidThunkJava_DisableScreenCapture значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_DisableScreenCapture", "(Z)V", bIsOptional)
154 Записывает в AndroidThunkJava_HasExtraIgnoreView значение FindMethod(Env, GameActivityClassID, "HasExtraIgnoreView", "()Z", bIsOptional)
154 Операция — ;
157 Записывает в AndroidThunkJava_IsOpenXRImmersiveHMDApplication значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_IsOpenXRImmersiveHMDApplication", "()Z", true)
160 Записывает в AndroidThunkJava_IsOculusMobileApplication значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_IsOculusMobileApplication", "()Z", true)
163 Записывает в AndroidThunkJava_RegisterForRemoteNotifications значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_RegisterForRemoteNotifications", "()V", true)
164 Записывает в AndroidThunkJava_UnregisterForRemoteNotifications значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_UnregisterForRemoteNotifications", "()V", true)
165 Записывает в AndroidThunkJava_IsAllowedRemoteNotifications значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_IsAllowedRemoteNotifications", "()Z", true)
168 Записывает в InputDeviceInfoClass значение FindClassGlobalRef(Env, "com/epicgames/unreal/GameActivity$InputDeviceInfo", bIsOptional)
169 Записывает в InputDeviceInfo_VendorId значение FJavaWrapper::FindField(Env, InputDeviceInfoClass, "vendorId", "I", bIsOptional)
170 Записывает в InputDeviceInfo_ProductId значение FJavaWrapper::FindField(Env, InputDeviceInfoClass, "productId", "I", bIsOptional)
171 Записывает в InputDeviceInfo_ControllerId значение FJavaWrapper::FindField(Env, InputDeviceInfoClass, "controllerId", "I", bIsOptional)
172 Записывает в InputDeviceInfo_Name значение FJavaWrapper::FindField(Env, InputDeviceInfoClass, "name", "Ljava/lang/String;", bIsOptional)
173 Записывает в InputDeviceInfo_Descriptor значение FJavaWrapper::FindField(Env, InputDeviceInfoClass, "descriptor", "Ljava/lang/String;", bIsOptional)
174 Записывает в InputDeviceInfo_FeedbackMotorCount значение FJavaWrapper::FindField(Env, InputDeviceInfoClass, "feedbackMotorCount", "I", bIsOptional)
175 Записывает в InputDeviceInfo_IsExternal значение FJavaWrapper::FindField(Env, InputDeviceInfoClass, "isExternal", "Z", bIsOptional)
178 Вызывает FindGooglePlayMethods(Env)
180 Вызывает FindGooglePlayBillingMethods(Env)
183 Записывает в LaunchNotificationClass значение FindClassGlobalRef(Env, "com/epicgames/unreal/GameActivity$LaunchNotification", bIsOptional)
184 Записывает в LaunchNotificationUsed значение FJavaWrapper::FindField(Env, LaunchNotificationClass, "used", "Z", bIsOptional)
185 Записывает в LaunchNotificationEvent значение FJavaWrapper::FindField(Env, LaunchNotificationClass, "event", "Ljava/lang/String;", bIsOptional)
186 Записывает в LaunchNotificationFireDate значение FJavaWrapper::FindField(Env, LaunchNotificationClass, "fireDate", "I", bIsOptional)
188 Записывает в ThreadClass значение FindClassGlobalRef(Env, "java/lang/Thread", bIsOptional)
189 Записывает в CurrentThreadMethod значение FindStaticMethod(Env, ThreadClass, "currentThread", "()Ljava/lang/Thread;", bIsOptional)
190 Записывает в SetNameMethod значение FindMethod(Env, ThreadClass, "setName", "(Ljava/lang/String;)V", bIsOptional)
192 Записывает в AndroidThunkJava_RestartApplication значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_RestartApplication", "(Ljava/lang/String;)V", bIsOptional)
195 Записывает в AndroidThunkJava_GetNativeDisplayRefreshRate значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetNativeDisplayRefreshRate", "()I", bIsOptional)
196 Записывает в AndroidThunkJava_SetNativeDisplayRefreshRate значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_SetNativeDisplayRefreshRate", "(I)Z", bIsOptional)
197 Записывает в AndroidThunkJava_GetSupportedNativeDisplayRefreshRates значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_GetSupportedNativeDisplayRefreshRates", "()[I", bIsOptional)
200 Записывает в AndroidThunkJava_EnableMotion значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_EnableMotion", "(Z)V", bIsOptional)
203 Записывает в AndroidThunkJava_OnAudioFocusChangedListenersUpdated значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_OnAudioFocusChangedListenersUpdated", "(Z)V", bIsOptional)
206 Записывает в bIsOptional значение true
209 Записывает в AndroidThunkJava_UseSurfaceViewWorkaround значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_UseSurfaceViewWorkaround", "()V", bIsOptional)
210 Записывает в AndroidThunkJava_SetDesiredViewSize значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_SetDesiredViewSize", "(II)V", bIsOptional)
212 Записывает в AndroidThunkJava_VirtualInputIgnoreClick значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_VirtualInputIgnoreClick", "(II)Z", bIsOptional)
215 Записывает в AndroidThunkJava_AcquireWifiManagerMulticastLock значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_AcquireWifiManagerMulticastLock", "()Z", bIsOptional)
216 Записывает в AndroidThunkJava_ReleaseWifiManagerMulticastLock значение FindMethod(Env, GameActivityClassID, "AndroidThunkJava_ReleaseWifiManagerMulticastLock", "()V", bIsOptional)
218 Вызывает SetupEmbeddedCommunication(Env)
```

<a id="sym-1455350"></a>

## FJavaWrapper::FindGooglePlayMethods

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 221 · function

```
void FJavaWrapper::FindGooglePlayMethods(JNIEnv * Env)
```

AST · строки 221–236

```
223 Объявляет — bool bIsOptional = true;
227 Записывает в GoogleServicesClassID значение GameActivityClassID
228 Записывает в AndroidThunkJava_ShowAdBanner значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_ShowAdBanner", "(Ljava/lang/String;Z)V", bIsOptional)
229 Записывает в AndroidThunkJava_HideAdBanner значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_HideAdBanner", "()V", bIsOptional)
230 Записывает в AndroidThunkJava_CloseAdBanner значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_CloseAdBanner", "()V", bIsOptional)
231 Записывает в AndroidThunkJava_LoadInterstitialAd значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_LoadInterstitialAd", "(Ljava/lang/String;)V", bIsOptional)
232 Записывает в AndroidThunkJava_IsInterstitialAdAvailable значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_IsInterstitialAdAvailable", "()Z", bIsOptional)
233 Записывает в AndroidThunkJava_IsInterstitialAdRequested значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_IsInterstitialAdRequested", "()Z", bIsOptional)
234 Записывает в AndroidThunkJava_ShowInterstitialAd значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_ShowInterstitialAd", "()V", bIsOptional)
235 Записывает в AndroidThunkJava_GetAdvertisingId значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_GetAdvertisingId", "()Ljava/lang/String;", bIsOptional)
```

<a id="sym-1455351"></a>

## FJavaWrapper::FindGooglePlayBillingMethods

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 237 · function

```
void FJavaWrapper::FindGooglePlayBillingMethods(JNIEnv * Env)
```

AST · строки 237–258

```
240 Объявляет — bool bSupportsInAppPurchasing = false;
241 Если (!GConfig->GetBool(TEXT("OnlineSubsystemGooglePlay.Store"), TEXT("bSupportsInAppPurchasing"), bSupportsInAppPurchasing, GEngineIni))
243   Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("[JNI] - Failed to determine if app purchasing is enabled!"))
245 Объявляет — bool bIsStoreOptional = !bSupportsInAppPurchasing;
247 Записывает в JavaStringClass значение UE::Jni::Class<UE::Jni::Java::Lang::FString>
248 Записывает в AndroidThunkJava_IapSetupService значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_IapSetupService", "(Ljava/lang/String;Z)V", bIsStoreOptional)
249 Записывает в AndroidThunkJava_IapQueryInAppPurchases значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_IapQueryInAppPurchases", "([Ljava/lang/String;)Z", bIsStoreOptional)
250 Записывает в AndroidThunkJava_IapBeginPurchase значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_IapBeginPurchase", "([Ljava/lang/String;Ljava/lang/String;)Z", bIsStoreOptional)
251 Записывает в AndroidThunkJava_IapIsAllowedToMakePurchases значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_IapIsAllowedToMakePurchases", "()Z", bIsStoreOptional)
252 Записывает в AndroidThunkJava_IapAcknowledgePurchase значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_IapAcknowledgePurchase", "(Ljava/lang/String;)Z", bIsStoreOptional)
253 Записывает в AndroidThunkJava_IapConsumePurchase значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_IapConsumePurchase", "(Ljava/lang/String;)Z", bIsStoreOptional)
254 Записывает в AndroidThunkJava_IapQueryExistingPurchases значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_IapQueryExistingPurchases", "()Z", bIsStoreOptional)
255 Записывает в AndroidThunkJava_IapGetBillingCountryCode значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_IapGetBillingCountryCode", "()Ljava/lang/String;", bIsStoreOptional)
256 Записывает в AndroidThunkJava_IapGetIsAlternativeBillingOnlyAvailable значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_IapGetIsAlternativeBillingOnlyAvailable", "()Z", bIsStoreOptional)
257 Записывает в AndroidThunkJava_IapShowAlternativeBillingOnlyInformationDialog значение FindMethod(Env, GoogleServicesClassID, "AndroidThunkJava_IapShowAlternativeBillingOnlyInformationDialog", "()Z", bIsStoreOptional)
```

<a id="sym-1455352"></a>

## FJavaWrapper::FindClass

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 260 · function

```
jclass FJavaWrapper::FindClass(JNIEnv * Env,const ANSICHAR * ClassName,bool bIsOptional)
```

AST · строки 260–265

```
262 Объявляет — jclass Class = Env->FindClass(ClassName);
263 Вызывает CHECK_JNI_RESULT(Class)
264 Возвращает Class
```

<a id="sym-1455353"></a>

## FJavaWrapper::FindClassGlobalRef

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 267 · function

```
jclass FJavaWrapper::FindClassGlobalRef(JNIEnv * Env,const ANSICHAR * ClassName,bool bIsOptional)
```

AST · строки 267–276

```
269 Объявляет — auto LocalClass = NewScopedJavaObject(Env, Env->FindClass(ClassName));
270 Вызывает CHECK_JNI_RESULT(*LocalClass)
271 Если (LocalClass)
273   Возвращает (jclass)Env->NewGlobalRef(*LocalClass)
275 Возвращает nullptr
```

<a id="sym-1455354"></a>

## FJavaWrapper::FindMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 278 · function

```
jmethodID FJavaWrapper::FindMethod(JNIEnv * Env,jclass Class,const ANSICHAR * MethodName,const ANSICHAR * MethodSignature,bool bIsOptional)
```

AST · строки 278–283

```
280 Объявляет — jmethodID Method = Class == NULL ? NULL : Env->GetMethodID(Class, MethodName, MethodSignature);
281 Вызывает CHECK_JNI_RESULT(Method)
282 Возвращает Method
```

<a id="sym-1455355"></a>

## FJavaWrapper::FindStaticMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 285 · function

```
jmethodID FJavaWrapper::FindStaticMethod(JNIEnv * Env,jclass Class,const ANSICHAR * MethodName,const ANSICHAR * MethodSignature,bool bIsOptional)
```

AST · строки 285–290

```
287 Объявляет — jmethodID Method = Class == NULL ? NULL : Env->GetStaticMethodID(Class, MethodName, MethodSignature);
288 Вызывает CHECK_JNI_RESULT(Method)
289 Возвращает Method
```

<a id="sym-1455356"></a>

## FJavaWrapper::FindField

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 292 · function

```
jfieldID FJavaWrapper::FindField(JNIEnv * Env,jclass Class,const ANSICHAR * FieldName,const ANSICHAR * FieldType,bool bIsOptional)
```

AST · строки 292–297

```
294 Объявляет — jfieldID Field = Class == NULL ? NULL : Env->GetFieldID(Class, FieldName, FieldType);
295 Вызывает CHECK_JNI_RESULT(Field)
296 Возвращает Field
```

<a id="sym-1455357"></a>

## FJavaWrapper::CallVoidMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 299 · function

```
void FJavaWrapper::CallVoidMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

AST · строки 299–311

```
302 Если (Method == NULL || Object == NULL)
304   Завершает вызов без значения
307 Объявляет — va_list Args;
308 Вызывает va_start(Args, Method)
309 Вызывает Env->CallVoidMethodV(Object, Method, Args)
310 Вызывает va_end(Args)
```

<a id="sym-1455358"></a>

## FJavaWrapper::CallObjectMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 313 · function

```
jobject FJavaWrapper::CallObjectMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

AST · строки 313–326

```
315 Если (Method == NULL || Object == NULL)
317   Возвращает NULL
320 Объявляет — va_list Args;
321 Вызывает va_start(Args, Method)
322 Объявляет — jobject Return = Env->CallObjectMethodV(Object, Method, Args);
323 Вызывает va_end(Args)
325 Возвращает Return
```

<a id="sym-1455359"></a>

## FJavaWrapper::CallIntMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 328 · function

```
int32 FJavaWrapper::CallIntMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

AST · строки 328–341

```
330 Если (Method == NULL || Object == NULL)
332   Возвращает 0
335 Объявляет — va_list Args;
336 Вызывает va_start(Args, Method)
337 Объявляет — jint Return = Env->CallIntMethodV(Object, Method, Args);
338 Вызывает va_end(Args)
340 Возвращает (int32)Return
```

<a id="sym-1455360"></a>

## FJavaWrapper::CallLongMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 343 · function

```
int64 FJavaWrapper::CallLongMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

AST · строки 343–356

```
345 Если (Method == NULL || Object == NULL)
347   Возвращает 0
350 Объявляет — va_list Args;
351 Вызывает va_start(Args, Method)
352 Объявляет — jlong Return = Env->CallLongMethodV(Object, Method, Args);
353 Вызывает va_end(Args)
355 Возвращает (int64)Return
```

<a id="sym-1455361"></a>

## FJavaWrapper::CallFloatMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 358 · function

```
float FJavaWrapper::CallFloatMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

AST · строки 358–371

```
360 Если (Method == NULL || Object == NULL)
362   Возвращает 0.0f
365 Объявляет — va_list Args;
366 Вызывает va_start(Args, Method)
367 Объявляет — jfloat Return = Env->CallFloatMethodV(Object, Method, Args);
368 Вызывает va_end(Args)
370 Возвращает (float)Return
```

<a id="sym-1455362"></a>

## FJavaWrapper::CallDoubleMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 373 · function

```
double FJavaWrapper::CallDoubleMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

AST · строки 373–386

```
375 Если (Method == NULL || Object == NULL)
377   Возвращает 0.0
380 Объявляет — va_list Args;
381 Вызывает va_start(Args, Method)
382 Объявляет — jdouble Return = Env->CallDoubleMethodV(Object, Method, Args);
383 Вызывает va_end(Args)
385 Возвращает (double)Return
```

<a id="sym-1455363"></a>

## FJavaWrapper::CallBooleanMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 388 · function

```
bool FJavaWrapper::CallBooleanMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

AST · строки 388–401

```
390 Если (Method == NULL || Object == NULL)
392   Возвращает false
395 Объявляет — va_list Args;
396 Вызывает va_start(Args, Method)
397 Объявляет — jboolean Return = Env->CallBooleanMethodV(Object, Method, Args);
398 Вызывает va_end(Args)
400 Возвращает (bool)Return
```

<a id="sym-1455364"></a>

## FJavaWrapper::CallStaticVoidMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 403 · function

```
void FJavaWrapper::CallStaticVoidMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

AST · строки 403–414

```
405 Если (Method == NULL || Clazz == NULL)
407   Завершает вызов без значения
410 Объявляет — va_list Args;
411 Вызывает va_start(Args, Method)
412 Вызывает Env->CallStaticVoidMethodV(Clazz, Method, Args)
413 Вызывает va_end(Args)
```

<a id="sym-1455365"></a>

## FJavaWrapper::CallStaticObjectMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 416 · function

```
jobject FJavaWrapper::CallStaticObjectMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

AST · строки 416–429

```
418 Если (Method == NULL || Clazz == NULL)
420   Возвращает nullptr
423 Объявляет — va_list Args;
424 Вызывает va_start(Args, Method)
425 Объявляет — jobject Return = Env->CallStaticObjectMethodV(Clazz, Method, Args);
426 Вызывает va_end(Args)
428 Возвращает Return
```

<a id="sym-1455366"></a>

## FJavaWrapper::CallStaticIntMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 431 · function

```
int32 FJavaWrapper::CallStaticIntMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

AST · строки 431–444

```
433 Если (Method == NULL || Clazz == NULL)
435   Возвращает 0
438 Объявляет — va_list Args;
439 Вызывает va_start(Args, Method)
440 Объявляет — jint Return = Env->CallStaticIntMethod(Clazz, Method, Args);
441 Вызывает va_end(Args)
443 Возвращает (int32)Return
```

<a id="sym-1455367"></a>

## FJavaWrapper::CallStaticLongMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 446 · function

```
int64 FJavaWrapper::CallStaticLongMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

AST · строки 446–459

```
448 Если (Method == NULL || Clazz == NULL)
450   Возвращает 0
453 Объявляет — va_list Args;
454 Вызывает va_start(Args, Method)
455 Объявляет — jlong Return = Env->CallStaticLongMethod(Clazz, Method, Args);
456 Вызывает va_end(Args)
458 Возвращает (int64)Return
```

<a id="sym-1455368"></a>

## FJavaWrapper::CallStaticFloatMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 461 · function

```
float FJavaWrapper::CallStaticFloatMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

AST · строки 461–474

```
463 Если (Method == NULL || Clazz == NULL)
465   Возвращает 0.f
468 Объявляет — va_list Args;
469 Вызывает va_start(Args, Method)
470 Объявляет — jfloat Return = Env->CallStaticFloatMethod(Clazz, Method, Args);
471 Вызывает va_end(Args)
473 Возвращает (float)Return
```

<a id="sym-1455369"></a>

## FJavaWrapper::CallStaticDoubleMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 476 · function

```
double FJavaWrapper::CallStaticDoubleMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

AST · строки 476–489

```
478 Если (Method == NULL || Clazz == NULL)
480   Возвращает 0.
483 Объявляет — va_list Args;
484 Вызывает va_start(Args, Method)
485 Объявляет — jdouble Return = Env->CallStaticDoubleMethod(Clazz, Method, Args);
486 Вызывает va_end(Args)
488 Возвращает (double)Return
```

<a id="sym-1455370"></a>

## FJavaWrapper::CallStaticBooleanMethod

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 491 · function

```
bool FJavaWrapper::CallStaticBooleanMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

AST · строки 491–504

```
493 Если (Method == NULL || Clazz == NULL)
495   Возвращает false
498 Объявляет — va_list Args;
499 Вызывает va_start(Args, Method)
500 Объявляет — jboolean Return = Env->CallStaticBooleanMethod(Clazz, Method, Args);
501 Вызывает va_end(Args)
503 Возвращает (bool)Return
```

<a id="sym-1455371"></a>

## EngineCrashHandler

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 640 · function

```
void EngineCrashHandler(const FGenericCrashContext & GenericContext)
```

AST · строки 640–665

```
642 Объявляет — const FAndroidCrashContext& Context = static_cast<const FAndroidCrashContext&>(GenericContext);
644 Объявляет — static int32 bHasEntered = 0;
645 Если (FPlatformAtomics::InterlockedCompareExchange(&bHasEntered, 1, 0) == 0)
647   Объявляет — const SIZE_T StackTraceSize = 65535;
648   Объявляет — ANSICHAR StackTrace[StackTraceSize];
649   Записывает в StackTrace[0] значение 0
652   Вызывает FPlatformStackWalk::StackWalkAndDump(StackTrace, StackTraceSize, 0, Context.Context)
653   Вызывает UE_LOGF(LogEngine, Error, "\n%ls\n", ANSI_TO_TCHAR(StackTrace))
655   Если (GLog)
657     Вызывает GLog->Panic()
660   Если (GWarn)
662     Вызывает GWarn->Flush()
```

<a id="sym-1455372"></a>

## AndroidThunkCpp_IsScreensaverEnabled

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 667 · function

```
bool AndroidThunkCpp_IsScreensaverEnabled()
```

AST · строки 667–675

```
669 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
672   Возвращает FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_IsScreensaverEnabled)
674 Возвращает true
```

<a id="sym-1455373"></a>

## AndroidThunkCpp_KeepScreenOn

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 677 · function

```
void AndroidThunkCpp_KeepScreenOn(bool Enable)
```

AST · строки 677–684

```
679 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
682   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_KeepScreenOn, Enable)
```

<a id="sym-1455374"></a>

## AndroidThunkCpp_Vibrate

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 686 · function

```
void AndroidThunkCpp_Vibrate(int32 Intensity,int32 Duration)
```

AST · строки 686–693

```
688 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
691   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_Vibrate, Intensity, Duration)
```

<a id="sym-1455375"></a>

## AndroidThunkCpp_InitHMDs

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 696 · function

```
void AndroidThunkCpp_InitHMDs()
```

AST · строки 696–702

```
698 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
700   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_InitHMDs)
```

<a id="sym-1455376"></a>

## AndroidThunkCpp_DismissSplashScreen

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 704 · function

```
void AndroidThunkCpp_DismissSplashScreen()
```

AST · строки 704–710

```
706 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
708   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_DismissSplashScreen)
```

<a id="sym-1455377"></a>

## AndroidThunkCpp_ShowProgressDialog

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 712 · function

```
void AndroidThunkCpp_ShowProgressDialog(bool bShow,const FString & Message,bool bHorizontal,int32 MaxValue)
```

AST · строки 712–719

```
714 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
716   Объявляет — auto JavaMessage = FJavaHelper::ToJavaString(Env, Message);
717   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_ShowProgressDialog, bShow, *JavaMessage, bHorizontal, MaxValue)
```

<a id="sym-1455378"></a>

## AndroidThunkCpp_UpdateProgressDialog

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 721 · function

```
void AndroidThunkCpp_UpdateProgressDialog(int32 Value)
```

AST · строки 721–727

```
723 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
725   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_UpdateProgressDialog, Value)
```

<a id="sym-1455379"></a>

## AndroidThunkCpp_GetInputDeviceInfo

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 729 · function

```
bool AndroidThunkCpp_GetInputDeviceInfo(int32 deviceId,FAndroidInputDeviceInfo & results)
```

AST · строки 729–769

```
731 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
733   Объявляет — auto deviceInfo = NewScopedJavaObject(Env, (jobject)Env->CallObjectMethod(FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetInputDeviceInfo, deviceId));
734   Если (Env->ExceptionCheck())
736     Вызывает Env->ExceptionDescribe()
737     Вызывает Env->ExceptionClear()
739   Иначе
739     Если (deviceInfo)
741       Объявляет — bool bIsOptional = false;
742       Записывает в results.DeviceId значение deviceId
743       Записывает в results.VendorId значение (int32)Env->GetIntField(*deviceInfo, FJavaWrapper::InputDeviceInfo_VendorId)
744       Записывает в results.ProductId значение (int32)Env->GetIntField(*deviceInfo, FJavaWrapper::InputDeviceInfo_ProductId)
745       Записывает в results.ControllerId значение (int32)Env->GetIntField(*deviceInfo, FJavaWrapper::InputDeviceInfo_ControllerId)
747       Объявляет — FScopedJavaObject JavaInputDeviceName = NewScopedJavaObject(Env, (jstring)Env->GetObjectField(*deviceInfo, FJavaWrapper::InputDeviceInfo_Name));
748       Объявляет — const auto chars = Env->GetStringUTFChars(*JavaInputDeviceName, 0);
749       Записывает в results.Name значение chars
750       Вызывает Env->ReleaseStringUTFChars(*JavaInputDeviceName, chars)
752       Записывает в results.Descriptor значение FJavaHelper::FStringFromLocalRef(Env, (jstring)Env->GetObjectField(*deviceInfo, FJavaWrapper::InputDeviceInfo_Descriptor))
754       Записывает в results.FeedbackMotorCount значение (int32)Env->GetIntField(*deviceInfo, FJavaWrapper::InputDeviceInfo_FeedbackMotorCount)
755       Записывает в results.IsExternal значение (bool)Env->GetBooleanField(*deviceInfo, FJavaWrapper::InputDeviceInfo_IsExternal)
756       Возвращает true
761 Записывает в results.DeviceId значение deviceId
762 Записывает в results.VendorId значение 0
763 Записывает в results.ProductId значение 0
764 Записывает в results.ControllerId значение -1
765 Записывает в results.Name значение TEXT("Unknown")
766 Записывает в results.Descriptor значение FString("Unknown")
767 Записывает в results.FeedbackMotorCount значение 0
768 Возвращает false
```

<a id="sym-1455380"></a>

## AndroidThunkCpp_SetInputDeviceVibrators

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 771 · function

```
bool AndroidThunkCpp_SetInputDeviceVibrators(int32 deviceId,int32 leftIntensity,int32 leftDuration,int32 rightIntensity,int32 rightDuration)
```

AST · строки 771–778

```
773 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
775   Возвращает FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_SetInputDeviceVibrators, deviceId, leftIntensity, leftDuration, rightIntensity, rightDuration)
777 Возвращает false
```

<a id="sym-1455381"></a>

## AndroidThunkCpp_VirtualInputIgnoreClick

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 780 · function

```
bool AndroidThunkCpp_VirtualInputIgnoreClick(int32 x,int32 y)
```

AST · строки 780–788

```
782 Объявляет — bool Result = false;
783 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
785   Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_VirtualInputIgnoreClick, x, y)
787 Возвращает Result
```

<a id="sym-1455382"></a>

## AndroidThunkCpp_HasExtraIgnoreView

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 790 · function

```
bool AndroidThunkCpp_HasExtraIgnoreView()
```

AST · строки 790–798

```
792 Объявляет — bool Result = false;
793 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
795   Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_HasExtraIgnoreView)
797 Возвращает Result
```

<a id="sym-1455383"></a>

## AndroidThunkCpp_RestartApplication

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 800 · function

```
void AndroidThunkCpp_RestartApplication(const FString & IntentString)
```

AST · строки 800–807

```
802 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
804   Объявляет — auto Argument = FJavaHelper::ToJavaString(Env, IntentString);
805   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_RestartApplication, *Argument)
```

<a id="sym-1455384"></a>

## UE::Jni::FGameActivity::Get

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 809 · function

```
UE::Jni::FGameActivity * UE::Jni::FGameActivity::Get()
```

Границы Ctags · строки 809–812

```
811 Возвращает reinterpret_cast<FGameActivity*>(FJavaWrapper::GameActivityThis)
```

<a id="sym-1455385"></a>

## UE::Jni::FGameActivity::nativeHandleNewIntentData

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 814 · function

```
void JNICALL UE::Jni::FGameActivity::nativeHandleNewIntentData(JNIEnv * jenv,jobject thiz,jstring JavaIntent)
```

Границы Ctags · строки 814–817

```
816 Вызывает FAndroidMisc::HandleNewIntentUri(FJavaHelper::FStringFromParam(jenv, JavaIntent))
```

<a id="sym-1455386"></a>

## UE::Jni::FNativeCalls::WebViewVisible

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 819 · function

```
void JNICALL UE::Jni::FNativeCalls::WebViewVisible(JNIEnv * jenv,jclass clazz,jboolean bShown)
```

Выполняет присваивание GWebViewShown из bShown. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 819–822

```
821 Записывает в GWebViewShown значение bShown
```

<a id="sym-1455387"></a>

## AndroidThunkCpp_IsWebViewShown

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 824 · function

```
bool AndroidThunkCpp_IsWebViewShown()
```

AST · строки 824–827

```
826 Возвращает GWebViewShown
```

<a id="sym-1455388"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardVisible

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 830 · function

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardVisible(JNIEnv * jenv,jobject thiz,jboolean bShown)
```

Границы Ctags · строки 830–845

```
832 Записывает в GVirtualKeyboardShown значение bShown
835 Если (!bShown)
837   Если (FTaskGraphInterface::IsRunning())
839     Объявляет — FGraphEventRef VirtualKeyboardShown = FFunctionGraphTask::CreateAndDispatchWhenReady([&]() { FAndroidApplication::Get()->OnVirtualKeyboardHidden().Broadcast(); }, TStatId(), NULL, ENamedThreads::GameThread);
```

<a id="sym-1455389"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardVisible::__anon958782af0102

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 840 · function

```
UE::Jni::FGameActivity::nativeVirtualKeyboardVisible::__anon958782af0102()
```

Лямбда AST · строки 840–842

```
839 Захват лямбды — [&]
841 Вызывает FAndroidApplication::Get()->OnVirtualKeyboardHidden().Broadcast()
```

<a id="sym-1455390"></a>

## AndroidThunkCpp_IsVirtualKeyboardShown

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 847 · function

```
bool AndroidThunkCpp_IsVirtualKeyboardShown()
```

AST · строки 847–850

```
849 Возвращает GVirtualKeyboardShown
```

<a id="sym-1455391"></a>

## AndroidThunkCpp_IsGamepadAttached

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 852 · function

```
bool AndroidThunkCpp_IsGamepadAttached()
```

AST · строки 852–860

```
854 Объявляет — bool Result = false;
855 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
857   Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_IsGamepadAttached)
859 Возвращает Result
```

<a id="sym-1455392"></a>

## AndroidThunkCpp_HasMetaDataKey

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 862 · function

```
bool AndroidThunkCpp_HasMetaDataKey(const FString & Key)
```

AST · строки 862–871

```
864 Объявляет — bool Result = false;
865 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
867   Объявляет — auto Argument = FJavaHelper::ToJavaString(Env, Key);
868   Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_HasMetaDataKey, *Argument)
870 Возвращает Result
```

<a id="sym-1455393"></a>

## AndroidThunkCpp_GetMetaDataBoolean

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 873 · function

```
bool AndroidThunkCpp_GetMetaDataBoolean(const FString & Key)
```

AST · строки 873–882

```
875 Объявляет — bool Result = false;
876 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
878   Объявляет — auto Argument = FJavaHelper::ToJavaString(Env, Key);
879   Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetMetaDataBoolean, *Argument)
881 Возвращает Result
```

<a id="sym-1455394"></a>

## AndroidThunkCpp_GetMetaDataInt

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 884 · function

```
int32 AndroidThunkCpp_GetMetaDataInt(const FString & Key)
```

AST · строки 884–893

```
886 Объявляет — int32 Result = 0;
887 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
889   Объявляет — auto Argument = FJavaHelper::ToJavaString(Env, Key);
890   Записывает в Result значение FJavaWrapper::CallIntMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetMetaDataInt, *Argument)
892 Возвращает Result
```

<a id="sym-1455395"></a>

## AndroidThunkCpp_GetMetaDataLong

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 895 · function

```
int64 AndroidThunkCpp_GetMetaDataLong(const FString & Key)
```

AST · строки 895–904

```
897 Объявляет — int64 Result = 0;
898 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
900   Объявляет — auto Argument = FJavaHelper::ToJavaString(Env, Key);
901   Записывает в Result значение (int64)FJavaWrapper::CallLongMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetMetaDataLong, *Argument)
903 Возвращает Result
```

<a id="sym-1455396"></a>

## AndroidThunkCpp_GetMetaDataFloat

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 906 · function

```
float AndroidThunkCpp_GetMetaDataFloat(const FString & Key)
```

AST · строки 906–915

```
908 Объявляет — float Result = 0.0f;
909 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
911   Объявляет — auto Argument = FJavaHelper::ToJavaString(Env, Key);
912   Записывает в Result значение (float)FJavaWrapper::CallFloatMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetMetaDataFloat, *Argument)
914 Возвращает Result
```

<a id="sym-1455397"></a>

## AndroidThunkCpp_GetMetaDataString

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 917 · function

```
FString AndroidThunkCpp_GetMetaDataString(const FString & Key)
```

AST · строки 917–926

```
919 Объявляет — FString Result = FString();
920 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
922   Объявляет — auto Argument = FJavaHelper::ToJavaString(Env, Key);
923   Записывает в Result значение FJavaHelper::FStringFromLocalRef(Env, (jstring)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetMetaDataString, *Argument))
925 Возвращает Result
```

<a id="sym-1455398"></a>

## AndroidThunkCpp_HasIntentExtrasKey

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 928 · function

```
bool AndroidThunkCpp_HasIntentExtrasKey(const FString & Key)
```

AST · строки 928–937

```
930 Объявляет — bool Result = false;
931 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
933   Объявляет — auto Argument = FJavaHelper::ToJavaString(Env, Key);
934   Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_HasIntentExtrasKey, *Argument)
936 Возвращает Result
```

<a id="sym-1455399"></a>

## AndroidThunkCpp_GetIntentExtrasBoolean

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 939 · function

```
bool AndroidThunkCpp_GetIntentExtrasBoolean(const FString & Key)
```

AST · строки 939–948

```
941 Объявляет — bool Result = false;
942 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
944   Объявляет — auto Argument = FJavaHelper::ToJavaString(Env, Key);
945   Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetIntentExtrasBoolean, *Argument)
947 Возвращает Result
```

<a id="sym-1455400"></a>

## AndroidThunkCpp_GetIntentExtrasInt

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 950 · function

```
int32 AndroidThunkCpp_GetIntentExtrasInt(const FString & Key)
```

AST · строки 950–959

```
952 Объявляет — int32 Result = 0;
953 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
955   Объявляет — auto Argument = FJavaHelper::ToJavaString(Env, Key);
956   Записывает в Result значение FJavaWrapper::CallIntMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetIntentExtrasInt, *Argument)
958 Возвращает Result
```

<a id="sym-1455401"></a>

## AndroidThunkCpp_GetIntentExtrasString

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 961 · function

```
FString AndroidThunkCpp_GetIntentExtrasString(const FString & Key)
```

AST · строки 961–970

```
963 Объявляет — FString Result = FString();
964 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
966   Объявляет — auto Argument = FJavaHelper::ToJavaString(Env, Key);
967   Записывает в Result значение FJavaHelper::FStringFromLocalRef(Env, (jstring)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetIntentExtrasString, *Argument))
969 Возвращает Result
```

<a id="sym-1455402"></a>

## AndroidThunkCpp_GetIntentDataAsString

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 972 · function

```
FString AndroidThunkCpp_GetIntentDataAsString()
```

AST · строки 972–980

```
974 Объявляет — FString Result = FString();
975 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
977   Записывает в Result значение FJavaHelper::FStringFromLocalRef(Env, (jstring)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetIntentDataAsString))
979 Возвращает Result
```

<a id="sym-1455403"></a>

## AndroidThunkCpp_SetSustainedPerformanceMode

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 982 · function

```
void AndroidThunkCpp_SetSustainedPerformanceMode(bool bEnable)
```

AST · строки 982–988

```
984 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
986   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_SetSustainedPerformanceMode, bEnable)
```

<a id="sym-1455404"></a>

## AndroidThunkCpp_PushSensorEvents

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 990 · function

```
void AndroidThunkCpp_PushSensorEvents()
```

AST · строки 990–996

```
992 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
994   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_PushSensorEvents)
```

<a id="sym-1455405"></a>

## AndroidThunkCpp_IsScreenCaptureDisabled

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 998 · function

```
bool AndroidThunkCpp_IsScreenCaptureDisabled()
```

AST · строки 998–1006

```
1000 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1003   Возвращает FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_IsScreenCaptureDisabled)
1005 Возвращает true
```

<a id="sym-1455406"></a>

## AndroidThunkCpp_DisableScreenCapture

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1008 · function

```
void AndroidThunkCpp_DisableScreenCapture(bool bDisable)
```

AST · строки 1008–1015

```
1010 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1013   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_DisableScreenCapture, bDisable)
```

<a id="sym-1455407"></a>

## AndroidThunkCpp_ShowHiddenAlertDialog

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1017 · function

```
void AndroidThunkCpp_ShowHiddenAlertDialog()
```

AST · строки 1017–1023

```
1019 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1021   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_ShowHiddenAlertDialog)
```

<a id="sym-1455408"></a>

## AndroidThunkCpp_IsOpenXRImmersiveHMDApplication

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1026 · function

```
bool AndroidThunkCpp_IsOpenXRImmersiveHMDApplication()
```

AST · строки 1026–1042

```
1028 Объявляет — static int32 IsOpenXRImmersiveHMDApplication = -1;
1030 Если (IsOpenXRImmersiveHMDApplication == -1)
1032   Записывает в IsOpenXRImmersiveHMDApplication значение 0
1033   Если (FJavaWrapper::AndroidThunkJava_IsOpenXRImmersiveHMDApplication)
1035     Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1037       Записывает в IsOpenXRImmersiveHMDApplication значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_IsOpenXRImmersiveHMDApplication) ? 1 : 0
1041 Возвращает IsOpenXRImmersiveHMDApplication == 1
```

<a id="sym-1455409"></a>

## AndroidThunkCpp_IsStandaloneApplication

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1044 · function

```
bool AndroidThunkCpp_IsStandaloneApplication()
```

Результат определяет оператор != для левого операнда USE_ANDROID_STANDALONE и правого операнда 0.

AST · строки 1044–1047

```
1046 Возвращает USE_ANDROID_STANDALONE != 0
```

<a id="sym-1455410"></a>

## AndroidThunkCpp_IsOculusMobileApplication

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1050 · function

```
bool AndroidThunkCpp_IsOculusMobileApplication()
```

AST · строки 1050–1066

```
1052 Объявляет — static int32 IsOculusMobileApplication = -1;
1054 Если (IsOculusMobileApplication == -1)
1056   Записывает в IsOculusMobileApplication значение 0
1057   Если (FJavaWrapper::AndroidThunkJava_IsOculusMobileApplication)
1059     Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1061       Записывает в IsOculusMobileApplication значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_IsOculusMobileApplication) ? 1 : 0
1065 Возвращает IsOculusMobileApplication == 1
```

<a id="sym-1455411"></a>

## AndroidThunkCpp_IsXRImmersiveHMDApplication

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1068 · function

```
bool AndroidThunkCpp_IsXRImmersiveHMDApplication()
```

AST · строки 1068–1071

```
1070 Возвращает AndroidThunkCpp_IsOpenXRImmersiveHMDApplication() || AndroidThunkCpp_IsOculusMobileApplication()
```

<a id="sym-1455412"></a>

## AndroidThunkCpp_RegisterForRemoteNotifications

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1074 · function

```
void AndroidThunkCpp_RegisterForRemoteNotifications()
```

AST · строки 1074–1083

```
1076 Если (FJavaWrapper::AndroidThunkJava_RegisterForRemoteNotifications)
1078   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1080     Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_RegisterForRemoteNotifications)
```

<a id="sym-1455413"></a>

## AndroidThunkCpp_UnregisterForRemoteNotifications

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1086 · function

```
void AndroidThunkCpp_UnregisterForRemoteNotifications()
```

AST · строки 1086–1095

```
1088 Если (FJavaWrapper::AndroidThunkJava_UnregisterForRemoteNotifications)
1090   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1092     Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_UnregisterForRemoteNotifications)
```

<a id="sym-1455414"></a>

## AndroidThunkCpp_IsAllowedRemoteNotifications

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1097 · function

```
bool AndroidThunkCpp_IsAllowedRemoteNotifications()
```

AST · строки 1097–1109

```
1099 Объявляет — bool Result = false;
1100 Если (FJavaWrapper::AndroidThunkJava_UnregisterForRemoteNotifications)
1102   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1104     Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_IsAllowedRemoteNotifications)
1108 Возвращает Result
```

<a id="sym-1455415"></a>

## AndroidThunkCpp_ShowConsoleWindow

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1111 · function

```
void AndroidThunkCpp_ShowConsoleWindow()
```

AST · строки 1111–1140

```
1113 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1116   Объявляет — TArray<FString> PossibleTargetPlatforms;
1117   Вызывает FPlatformMisc::GetValidTargetPlatforms(PossibleTargetPlatforms)
1120   Объявляет — FString ConsoleText;
1121   Цикл — for (int32 FormatIndex = 0; FormatIndex < PossibleTargetPlatforms.Num(); FormatIndex++)
1123     Объявляет — const FString& Format = PossibleTargetPlatforms[FormatIndex];
1124     Объявляет — int32 UnderscoreIndex;
1125     Если (Format.FindLastChar('_', UnderscoreIndex))
1127       Если (ConsoleText != TEXT(""))
1129         Обновляет ConsoleText операцией += с ", "
1132       Обновляет ConsoleText операцией += с Format.Mid(UnderscoreIndex + 1)
1137   Объявляет — auto ConsoleTextJava = FJavaHelper::ToJavaString(Env, ConsoleText);
1138   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_ShowConsoleWindow, *ConsoleTextJava)
```

<a id="sym-1455416"></a>

## AndroidThunkCpp_ShowVirtualKeyboardInputDialog

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1142 · function

```
void AndroidThunkCpp_ShowVirtualKeyboardInputDialog(TSharedPtr<IVirtualKeyboardEntry> TextWidget,int32 InputType,const FString & Label,const FString & Contents)
```

AST · строки 1142–1154

```
1144 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1147   Записывает в VirtualKeyboardWidget значение TextWidget
1150   Объявляет — auto LabelJava = FJavaHelper::ToJavaString(Env, Label);
1151   Объявляет — auto ContentsJava = FJavaHelper::ToJavaString(Env, Contents);
1152   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_ShowVirtualKeyboardInputDialog, InputType, *LabelJava, *ContentsJava)
```

<a id="sym-1455417"></a>

## AndroidThunkCpp_HideVirtualKeyboardInputDialog

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1156 · function

```
void AndroidThunkCpp_HideVirtualKeyboardInputDialog()
```

AST · строки 1156–1172

```
1159 Если (!VirtualKeyboardWidget.IsValid())
1161   Завершает вызов без значения
1164 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1167   Вызывает VirtualKeyboardWidget.Reset()
1170   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_HideVirtualKeyboardInputDialog)
```

<a id="sym-1455418"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardShown

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1175 · function

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardShown(JNIEnv * jenv,jobject thiz,jint left,jint top,jint right,jint bottom)
```

Границы Ctags · строки 1175–1186

```
1177 Объявляет — FPlatformRect ScreenRect(left, top, right, bottom);
1179 Если (FTaskGraphInterface::IsRunning())
1181   Объявляет — FGraphEventRef VirtualKeyboardShown = FFunctionGraphTask::CreateAndDispatchWhenReady([ScreenRect]() { FAndroidApplication::Get()->OnVirtualKeyboardShown().Broadcast(ScreenRect); }, TStatId(), NULL, ENamedThreads::GameThread);
```

<a id="sym-1455419"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardShown::__anon958782af0202

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1182 · function

```
UE::Jni::FGameActivity::nativeVirtualKeyboardShown::__anon958782af0202()
```

Лямбда AST · строки 1182–1184

```
1181 Захват лямбды — [ScreenRect]
1183 Вызывает FAndroidApplication::Get()->OnVirtualKeyboardShown().Broadcast(ScreenRect)
```

<a id="sym-1455420"></a>

## AndroidThunkCpp_HideVirtualKeyboardInput

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1188 · function

```
void AndroidThunkCpp_HideVirtualKeyboardInput()
```

AST · строки 1188–1201

```
1191 Если (!VirtualKeyboardWidget.IsValid())
1193   Завершает вызов без значения
1196 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1199   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_HideVirtualKeyboardInput)
```

<a id="sym-1455421"></a>

## AndroidThunkCpp_ShowVirtualKeyboardInput

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1203 · function

```
void AndroidThunkCpp_ShowVirtualKeyboardInput(TSharedPtr<IVirtualKeyboardEntry> TextWidget,int32 InputType,const FString & Label,const FString & Contents)
```

AST · строки 1203–1221

```
1206 Если (VirtualKeyboardWidget.HasSameObject(TextWidget.Get()))
1208   Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("[JNI] - AndroidThunkCpp_ShowVirtualKeyboardInput same control"))
1209   Вызывает AndroidThunkCpp_HideVirtualKeyboardInput()
1211 Иначе
1211   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1214     Записывает в VirtualKeyboardWidget значение TextWidget
1217     Объявляет — auto LabelJava = FJavaHelper::ToJavaString(Env, Label);
1218     Объявляет — auto ContentsJava = FJavaHelper::ToJavaString(Env, Contents);
1219     Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_ShowVirtualKeyboardInput, InputType, *LabelJava, *ContentsJava)
```

<a id="sym-1455422"></a>

## nativeVirtualKeyboardResult

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1223 · function

```
void nativeVirtualKeyboardResult(JNIEnv * jenv,jobject thiz,jboolean update,jstring contents,ETextEntryType textEntryType)
```

AST · строки 1223–1259

```
1226 Если (update == JNI_TRUE)
1228   Если (VirtualKeyboardWidget.IsValid())
1230     Объявляет — FString Contents = FJavaHelper::FStringFromParam(jenv, contents);
1233     Если (FTaskGraphInterface::IsRunning())
1235       Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([Contents=Contents, textEntryType=textEntryType]() { TSharedPtr<IVirtualKeyboardEntry> LockedKeyboardWidget(VirtualKeyboardWidget.Pin()); if (LockedKeyboardWidget.IsValid()) { LockedKeyboardWidget->SetTextFromVirtualKeyboard(FText::FromString(Contents), textEntryType); } // release reference VirtualKeyboardWidget.Reset(); }, TStatId(), NULL, ENamedThreads::GameThread)
1247     Иначе
1250       Вызывает VirtualKeyboardWidget.Reset()
1254 Иначе
1257   Вызывает VirtualKeyboardWidget.Reset()
```

<a id="sym-1455423"></a>

## nativeVirtualKeyboardResult::__anon958782af0302

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1236 · function

```
nativeVirtualKeyboardResult::__anon958782af0302()
```

Лямбда AST · строки 1236–1245

```
1235 Захват лямбды — [Contents=Contents, textEntryType=textEntryType]
1237 Объявляет — TSharedPtr<IVirtualKeyboardEntry> LockedKeyboardWidget(VirtualKeyboardWidget.Pin());
1238 Если (LockedKeyboardWidget.IsValid())
1240   Вызывает LockedKeyboardWidget->SetTextFromVirtualKeyboard(FText::FromString(Contents), textEntryType)
1244 Вызывает VirtualKeyboardWidget.Reset()
```

<a id="sym-1455424"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardResult

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1262 · function

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardResult(JNIEnv * jenv,jobject thiz,jboolean update,jstring contents)
```

Границы Ctags · строки 1262–1265

```
1264 Вызывает ::nativeVirtualKeyboardResult(jenv, thiz, update, contents, ETextEntryType::TextEntryAccepted)
```

<a id="sym-1455425"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardDismissed

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1267 · function

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardDismissed(JNIEnv * jenv,jobject thiz,jboolean update,jstring contents)
```

Границы Ctags · строки 1267–1270

```
1269 Вызывает ::nativeVirtualKeyboardResult(jenv, thiz, update, contents, ETextEntryType::TextEntryCanceled)
```

<a id="sym-1455426"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardChanged

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1273 · function

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardChanged(JNIEnv * jenv,jobject thiz,jstring contents)
```

Границы Ctags · строки 1273–1292

```
1275 Если (VirtualKeyboardWidget.IsValid())
1277   Объявляет — FString Contents = FJavaHelper::FStringFromParam(jenv, contents);
1280   Если (FTaskGraphInterface::IsRunning())
1282     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([Contents=Contents]() { TSharedPtr<IVirtualKeyboardEntry> LockedKeyboardWidget(VirtualKeyboardWidget.Pin()); if (LockedKeyboardWidget.IsValid()) { LockedKeyboardWidget->SetTextFromVirtualKeyboard(FText::FromString(Contents), ETextEntryType::TextEntryUpdated); } }, TStatId(), NULL, ENamedThreads::GameThread)
```

<a id="sym-1455427"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardChanged::__anon958782af0402

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1283 · function

```
UE::Jni::FGameActivity::nativeVirtualKeyboardChanged::__anon958782af0402()
```

Лямбда AST · строки 1283–1289

```
1282 Захват лямбды — [Contents=Contents]
1284 Объявляет — TSharedPtr<IVirtualKeyboardEntry> LockedKeyboardWidget(VirtualKeyboardWidget.Pin());
1285 Если (LockedKeyboardWidget.IsValid())
1287   Вызывает LockedKeyboardWidget->SetTextFromVirtualKeyboard(FText::FromString(Contents), ETextEntryType::TextEntryUpdated)
```

<a id="sym-1455428"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardSendKey

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1294 · function

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardSendKey(JNIEnv * jenv,jobject thiz,jint keyCode)
```

Границы Ctags · строки 1294–1311

```
1296 Если (FTaskGraphInterface::IsRunning())
1299   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([keyCode = keyCode, CurrentVirtualKeyboardWidget = VirtualKeyboardWidget]() { if (CurrentVirtualKeyboardWidget.IsValid() && CurrentVirtualKeyboardWidget == VirtualKeyboardWidget) { FDeferredAndroidMessage Message; Message.messageType = MessageType_KeyDown; Message.KeyEventData.keyId = keyCode; FAndroidInputInterface::DeferMessage(Message); } }, TStatId(), NULL, ENamedThreads::GameThread)
```

<a id="sym-1455429"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardSendKey::__anon958782af0502

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1300 · function

```
UE::Jni::FGameActivity::nativeVirtualKeyboardSendKey::__anon958782af0502()
```

Лямбда AST · строки 1300–1309

```
1299 Захват лямбды — [keyCode = keyCode, CurrentVirtualKeyboardWidget = VirtualKeyboardWidget]
1301 Если (CurrentVirtualKeyboardWidget.IsValid() && CurrentVirtualKeyboardWidget == VirtualKeyboardWidget)
1303   Объявляет — FDeferredAndroidMessage Message;
1305   Записывает в Message.messageType значение MessageType_KeyDown
1306   Записывает в Message.KeyEventData.keyId значение keyCode
1307   Вызывает FAndroidInputInterface::DeferMessage(Message)
```

<a id="sym-1455430"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardSendSelection

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1313 · function

```
void JNICALL UE::Jni::FGameActivity::nativeVirtualKeyboardSendSelection(JNIEnv * jenv,jobject thiz,jint selStart,jint selEnd)
```

Границы Ctags · строки 1313–1330

```
1316 Если (VirtualKeyboardWidget.IsValid())
1318   Если (FTaskGraphInterface::IsRunning())
1320     Объявляет — FGraphEventRef SetWidgetSelection = FFunctionGraphTask::CreateAndDispatchWhenReady([&, selStart, selEnd]() { TSharedPtr<IVirtualKeyboardEntry> LockedKeyboardWidget(VirtualKeyboardWidget.Pin()); if (LockedKeyboardWidget.IsValid()) { LockedKeyboardWidget->SetSelectionFromVirtualKeyboard(selStart, selEnd); } }, TStatId(), NULL, ENamedThreads::GameThread);
```

<a id="sym-1455431"></a>

## UE::Jni::FGameActivity::nativeVirtualKeyboardSendSelection::__anon958782af0602

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1321 · function

```
UE::Jni::FGameActivity::nativeVirtualKeyboardSendSelection::__anon958782af0602()
```

Лямбда AST · строки 1321–1327

```
1320 Захват лямбды — [&, selStart, selEnd]
1322 Объявляет — TSharedPtr<IVirtualKeyboardEntry> LockedKeyboardWidget(VirtualKeyboardWidget.Pin());
1323 Если (LockedKeyboardWidget.IsValid())
1325   Вызывает LockedKeyboardWidget->SetSelectionFromVirtualKeyboard(selStart, selEnd)
```

<a id="sym-1455432"></a>

## AndroidThunkCpp_OnAudioFocusChangedListenersUpdated

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1332 · function

```
void AndroidThunkCpp_OnAudioFocusChangedListenersUpdated(bool bInHasListeners)
```

AST · строки 1332–1338

```
1334 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1336   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_OnAudioFocusChangedListenersUpdated, bInHasListeners)
```

<a id="sym-1455433"></a>

## AndroidThunkCpp_LaunchURL

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1340 · function

```
void AndroidThunkCpp_LaunchURL(const FString & URL)
```

AST · строки 1340–1347

```
1342 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1344   Объявляет — auto Argument = FJavaHelper::ToJavaString(Env, URL);
1345   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_LaunchURL, *Argument)
```

<a id="sym-1455434"></a>

## AndroidThunkCpp_ShowAdBanner

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1349 · function

```
void AndroidThunkCpp_ShowAdBanner(const FString & AdUnitID,bool bShowOnBottomOfScreen)
```

AST · строки 1349–1356

```
1351 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1353   Объявляет — auto AdUnitIDArg = FJavaHelper::ToJavaString(Env, AdUnitID);
1354   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_ShowAdBanner, *AdUnitIDArg, bShowOnBottomOfScreen)
```

<a id="sym-1455435"></a>

## AndroidThunkCpp_HideAdBanner

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1358 · function

```
void AndroidThunkCpp_HideAdBanner()
```

AST · строки 1358–1364

```
1360 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1362   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_HideAdBanner)
```

<a id="sym-1455436"></a>

## AndroidThunkCpp_CloseAdBanner

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1366 · function

```
void AndroidThunkCpp_CloseAdBanner()
```

AST · строки 1366–1372

```
1368 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1370   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_CloseAdBanner)
```

<a id="sym-1455437"></a>

## AndroidThunkCpp_LoadInterstitialAd

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1374 · function

```
void AndroidThunkCpp_LoadInterstitialAd(const FString & AdUnitID)
```

AST · строки 1374–1381

```
1376 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1378   Объявляет — auto AdUnitIDArg = FJavaHelper::ToJavaString(Env, AdUnitID);
1379   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_LoadInterstitialAd, *AdUnitIDArg)
```

<a id="sym-1455438"></a>

## AndroidThunkCpp_IsInterstitialAdAvailable

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1383 · function

```
bool AndroidThunkCpp_IsInterstitialAdAvailable()
```

AST · строки 1383–1392

```
1385 Объявляет — bool bIsAdAvailable = false;
1386 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1388   Записывает в bIsAdAvailable значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_IsInterstitialAdAvailable)
1391 Возвращает bIsAdAvailable
```

<a id="sym-1455439"></a>

## AndroidThunkCpp_IsInterstitialAdRequested

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1394 · function

```
bool AndroidThunkCpp_IsInterstitialAdRequested()
```

AST · строки 1394–1403

```
1396 Объявляет — bool bIsAdRequested = false;
1397 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1399   Записывает в bIsAdRequested значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_IsInterstitialAdRequested)
1402 Возвращает bIsAdRequested
```

<a id="sym-1455440"></a>

## AndroidThunkCpp_ShowInterstitialAd

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1405 · function

```
void AndroidThunkCpp_ShowInterstitialAd()
```

AST · строки 1405–1411

```
1407 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1409   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_ShowInterstitialAd)
```

<a id="sym-1455441"></a>

## AndroidThunkCpp_GetAdvertisingId

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1413 · function

```
FString AndroidThunkCpp_GetAdvertisingId()
```

AST · строки 1413–1422

```
1415 Объявляет — FString adIdResult = FString();
1417 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1419   Записывает в adIdResult значение FJavaHelper::FStringFromLocalRef(Env, (jstring)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_GetAdvertisingId))
1421 Возвращает adIdResult
```

<a id="sym-1455442"></a>

## AndroidThunkCpp_GetAndroidId

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1424 · function

```
FString AndroidThunkCpp_GetAndroidId()
```

AST · строки 1424–1433

```
1426 Объявляет — FString androidIdResult = FString();
1428 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1430   Записывает в androidIdResult значение FJavaHelper::FStringFromLocalRef(Env, (jstring)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetAndroidId))
1432 Возвращает androidIdResult
```

<a id="sym-1455443"></a>

## AndroidThunkCpp_ShareURL

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1435 · function

```
void AndroidThunkCpp_ShareURL(const FString & URL,const FText & Description,const FText & SharePrompt,int32 LocationHintX,int32 LocationHintY)
```

AST · строки 1435–1444

```
1437 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1439   Объявляет — auto URLArg = FJavaHelper::ToJavaString(Env, URL);
1440   Объявляет — auto DescArg = FJavaHelper::ToJavaString(Env, Description.ToString());
1441   Объявляет — auto PromptArg = FJavaHelper::ToJavaString(Env, SharePrompt.ToString());
1442   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_ShareURL, *URLArg, *DescArg, *PromptArg, LocationHintX, LocationHintY)
```

<a id="sym-1455444"></a>

## AndroidThunkCpp_IsPackageInstalled

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1446 · function

```
bool AndroidThunkCpp_IsPackageInstalled(const FString & PackageName)
```

AST · строки 1446–1455

```
1448 Объявляет — bool result = false;
1449 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1451   Объявляет — auto PackageNameArg = FJavaHelper::ToJavaString(Env, PackageName);
1452   Записывает в result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_IsPackageInstalled, *PackageNameArg)
1454 Возвращает result
```

<a id="sym-1455445"></a>

## AndroidThunkCpp_LaunchPackage

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1457 · function

```
bool AndroidThunkCpp_LaunchPackage(const FString & PackageName,const FString & ExtraKey,const FString & ExtraValue)
```

AST · строки 1457–1468

```
1459 Объявляет — bool result = false;
1460 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1462   Объявляет — auto PackageNameArg = FJavaHelper::ToJavaString(Env, PackageName);
1463   Объявляет — auto ExtraKeyArg = FJavaHelper::ToJavaString(Env, ExtraKey);
1464   Объявляет — auto ExtraValueArg = FJavaHelper::ToJavaString(Env, ExtraValue);
1465   Записывает в result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_LaunchPackage, *PackageNameArg, *ExtraKeyArg, *ExtraValueArg)
1467 Возвращает result
```

<a id="sym-1455446"></a>

## AndroidThunkCpp_SendBroadcast

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1470 · function

```
bool AndroidThunkCpp_SendBroadcast(const FString & PackageName,const FString & ExtraKey,const FString & ExtraValue,bool bExit)
```

AST · строки 1470–1482

```
1472 Объявляет — bool result = false;
1473 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1475   Объявляет — auto PackageNameArg = FJavaHelper::ToJavaString(Env, PackageName);
1476   Объявляет — auto ExtraKeyArg = FJavaHelper::ToJavaString(Env, ExtraKey);
1477   Объявляет — auto ExtraValueArg = FJavaHelper::ToJavaString(Env, ExtraValue);
1479   Записывает в result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_SendBroadcast, *PackageNameArg, *ExtraKeyArg, *ExtraValueArg, bExit)
1481 Возвращает result
```

<a id="sym-1455447"></a>

## AndroidJNI_GetJavaAssetManager

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1490 · function

```
jobject AndroidJNI_GetJavaAssetManager()
```

AST · строки 1490–1506

```
1492 Если (!GJavaAssetManager)
1494   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1496     Объявляет — auto local = NewScopedJavaObject(Env, FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetAssetManager));
1497     Записывает в GJavaAssetManager значение (jobject)Env->NewGlobalRef(*local)
1498     Вызывает checkf(GJavaAssetManager != nullptr, TEXT("Failed get GJavaAssetManager!"))
1500   Иначе
1502     Вызывает checkf(FAndroidApplication::GetJavaEnv() != nullptr, TEXT("Failed get FAndroidApplication::GetJavaEnv() "))
1505 Возвращает GJavaAssetManager
```

<a id="sym-1455448"></a>

## AndroidThunkCpp_GetAssetManager

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1508 · function

```
AAssetManager * AndroidThunkCpp_GetAssetManager()
```

AST · строки 1508–1520

```
1510 Если (!GAssetManagerRef)
1512   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1514     Объявляет — jobject JavaAssetMgr = AndroidJNI_GetJavaAssetManager();
1515     Записывает в GAssetManagerRef значение AAssetManager_fromJava(Env, JavaAssetMgr)
1519 Возвращает GAssetManagerRef
```

<a id="sym-1455449"></a>

## AndroidThunkCpp_Minimize

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1522 · function

```
void AndroidThunkCpp_Minimize()
```

AST · строки 1522–1528

```
1524 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1526   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_Minimize)
```

<a id="sym-1455450"></a>

## AndroidThunkCpp_ForceQuit

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1530 · function

```
void AndroidThunkCpp_ForceQuit()
```

AST · строки 1530–1536

```
1532 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1534   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_ForceQuit)
```

<a id="sym-1455451"></a>

## AndroidThunkCpp_SetOrientation

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1538 · function

```
void AndroidThunkCpp_SetOrientation(int32 Value)
```

AST · строки 1538–1544

```
1540 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1542   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_SetOrientation, Value)
```

<a id="sym-1455452"></a>

## AndroidThunkCpp_HasSharedPreference

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1546 · function

```
bool AndroidThunkCpp_HasSharedPreference(const FString & Group,const FString & Key)
```

AST · строки 1546–1556

```
1548 Объявляет — bool Result = false;
1549 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1551   Объявляет — auto GroupArg = FJavaHelper::ToJavaString(Env, Group);
1552   Объявляет — auto KeyArg = FJavaHelper::ToJavaString(Env, Key);
1553   Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_HasSharedPreference, *GroupArg, *KeyArg)
1555 Возвращает Result
```

<a id="sym-1455453"></a>

## AndroidThunkCpp_SetSharedPreferenceBool

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1558 · function

```
void AndroidThunkCpp_SetSharedPreferenceBool(const FString & Group,const FString & Key,bool Value)
```

AST · строки 1558–1566

```
1560 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1562   Объявляет — auto GroupArg = FJavaHelper::ToJavaString(Env, Group);
1563   Объявляет — auto KeyArg = FJavaHelper::ToJavaString(Env, Key);
1564   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_SetSharedPreferenceBoolean, *GroupArg, *KeyArg, Value)
```

<a id="sym-1455454"></a>

## AndroidThunkCpp_GetSharedPreferenceBool

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1568 · function

```
bool AndroidThunkCpp_GetSharedPreferenceBool(const FString & Group,const FString & Key,bool DefaultValue)
```

AST · строки 1568–1578

```
1570 Объявляет — bool Result = DefaultValue;
1571 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1573   Объявляет — auto GroupArg = FJavaHelper::ToJavaString(Env, Group);
1574   Объявляет — auto KeyArg = FJavaHelper::ToJavaString(Env, Key);
1575   Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetSharedPreferenceBoolean, *GroupArg, *KeyArg, DefaultValue)
1577 Возвращает Result
```

<a id="sym-1455455"></a>

## AndroidThunkCpp_GetSharedPreferenceBoolTypeSafe

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1580 · function

```
bool AndroidThunkCpp_GetSharedPreferenceBoolTypeSafe(const FString & Group,const FString & Key,bool & OutValue)
```

AST · строки 1580–1602

```
1582 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1584   Объявляет — auto GroupArg = FJavaHelper::ToJavaString(Env, Group);
1585   Объявляет — auto KeyArg = FJavaHelper::ToJavaString(Env, Key);
1586   Объявляет — bool bResult = FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetSharedPreferenceBoolean, *GroupArg, *KeyArg, false);
1589   Если (!Env->ExceptionCheck())
1591     Записывает в OutValue значение bResult
1592     Возвращает true
1594   Иначе
1596     Вызывает Env->ExceptionClear()
1597     Возвращает false
1601 Возвращает false
```

<a id="sym-1455456"></a>

## AndroidThunkCpp_SetSharedPreferenceInt

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1604 · function

```
void AndroidThunkCpp_SetSharedPreferenceInt(const FString & Group,const FString & Key,int32 Value)
```

AST · строки 1604–1612

```
1606 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1608   Объявляет — auto GroupArg = FJavaHelper::ToJavaString(Env, Group);
1609   Объявляет — auto KeyArg = FJavaHelper::ToJavaString(Env, Key);
1610   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_SetSharedPreferenceInt, *GroupArg, *KeyArg, Value)
```

<a id="sym-1455457"></a>

## AndroidThunkCpp_GetSharedPreferenceInt

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1614 · function

```
int32 AndroidThunkCpp_GetSharedPreferenceInt(const FString & Group,const FString & Key,int32 DefaultValue)
```

AST · строки 1614–1624

```
1616 Объявляет — int32 Result = DefaultValue;
1617 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1619   Объявляет — auto GroupArg = FJavaHelper::ToJavaString(Env, Group);
1620   Объявляет — auto KeyArg = FJavaHelper::ToJavaString(Env, Key);
1621   Записывает в Result значение FJavaWrapper::CallIntMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetSharedPreferenceInt, *GroupArg, *KeyArg, DefaultValue)
1623 Возвращает Result
```

<a id="sym-1455458"></a>

## AndroidThunkCpp_GetSharedPreferenceIntTypeSafe

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1626 · function

```
bool AndroidThunkCpp_GetSharedPreferenceIntTypeSafe(const FString & Group,const FString & Key,int32 & OutValue)
```

AST · строки 1626–1648

```
1628 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1630   Объявляет — auto GroupArg = FJavaHelper::ToJavaString(Env, Group);
1631   Объявляет — auto KeyArg = FJavaHelper::ToJavaString(Env, Key);
1632   Объявляет — int32 Result = FJavaWrapper::CallIntMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetSharedPreferenceInt, *GroupArg, *KeyArg, 0);
1635   Если (!Env->ExceptionCheck())
1637     Записывает в OutValue значение Result
1638     Возвращает true
1640   Иначе
1642     Вызывает Env->ExceptionClear()
1643     Возвращает false
1647 Возвращает false
```

<a id="sym-1455459"></a>

## AndroidThunkCpp_SetSharedPreferenceString

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1650 · function

```
void AndroidThunkCpp_SetSharedPreferenceString(const FString & Group,const FString & Key,const FString & Value)
```

AST · строки 1650–1659

```
1652 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1654   Объявляет — auto GroupArg = FJavaHelper::ToJavaString(Env, Group);
1655   Объявляет — auto KeyArg = FJavaHelper::ToJavaString(Env, Key);
1656   Объявляет — auto ValueArg = FJavaHelper::ToJavaString(Env, Value);
1657   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_SetSharedPreferenceString, *GroupArg, *KeyArg, *ValueArg)
```

<a id="sym-1455460"></a>

## AndroidThunkCpp_GetSharedPreferenceString

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1661 · function

```
FString AndroidThunkCpp_GetSharedPreferenceString(const FString & Group,const FString & Key,const FString & DefaultValue)
```

AST · строки 1661–1672

```
1663 Объявляет — FString Result = DefaultValue;
1664 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1666   Объявляет — auto GroupArg = FJavaHelper::ToJavaString(Env, Group);
1667   Объявляет — auto KeyArg = FJavaHelper::ToJavaString(Env, Key);
1668   Объявляет — auto DefaultValueArg = FJavaHelper::ToJavaString(Env, DefaultValue);
1669   Записывает в Result значение FJavaHelper::FStringFromLocalRef(Env, (jstring)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetSharedPreferenceString, *GroupArg, *KeyArg, *DefaultValueArg))
1671 Возвращает Result
```

<a id="sym-1455461"></a>

## AndroidThunkCpp_GetCacheDir

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1674 · function

```
FString AndroidThunkCpp_GetCacheDir()
```

AST · строки 1674–1682

```
1676 Объявляет — FString Result;
1677 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1679   Записывает в Result значение FJavaHelper::FStringFromLocalRef(Env, (jstring)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetCacheDir))
1681 Возвращает Result
```

<a id="sym-1455462"></a>

## AndroidThunkCpp_GetSharedPreferenceStringTypeSafe

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1684 · function

```
bool AndroidThunkCpp_GetSharedPreferenceStringTypeSafe(const FString & Group,const FString & Key,FString & OutValue)
```

AST · строки 1684–1706

```
1686 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1688   Объявляет — auto GroupArg = FJavaHelper::ToJavaString(Env, Group);
1689   Объявляет — auto KeyArg = FJavaHelper::ToJavaString(Env, Key);
1690   Объявляет — auto ResultObject = FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetSharedPreferenceString, *GroupArg, *KeyArg, NULL);
1693   Если (Env->ExceptionCheck())
1695     Вызывает Env->ExceptionClear()
1696     Возвращает false
1698   Иначе
1698     Если (ResultObject && !Env->IsSameObject(ResultObject, NULL))
1700       Записывает в OutValue значение FJavaHelper::FStringFromLocalRef(Env, (jstring)ResultObject)
1701       Возвращает true
1705 Возвращает false
```

<a id="sym-1455463"></a>

## AndroidThunkCpp_DeleteSharedPreference

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1708 · function

```
void AndroidThunkCpp_DeleteSharedPreference(const FString & Group,const FString & Key)
```

AST · строки 1708–1716

```
1710 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1712   Объявляет — auto GroupArg = FJavaHelper::ToJavaString(Env, Group);
1713   Объявляет — auto KeyArg = FJavaHelper::ToJavaString(Env, Key);
1714   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_DeleteSharedPreference, *GroupArg, *KeyArg)
```

<a id="sym-1455464"></a>

## AndroidThunkCpp_DeleteSharedPreferenceGroup

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1718 · function

```
void AndroidThunkCpp_DeleteSharedPreferenceGroup(const FString & Group)
```

AST · строки 1718–1725

```
1720 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1722   Объявляет — auto GroupArg = FJavaHelper::ToJavaString(Env, Group);
1723   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_DeleteSharedPreferenceGroup, *GroupArg)
```

<a id="sym-1455465"></a>

## AndroidThunkCpp_IsMusicActive

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1727 · function

```
bool AndroidThunkCpp_IsMusicActive()
```

AST · строки 1727–1736

```
1729 Объявляет — bool bIsActive = false;
1730 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1732   Записывает в bIsActive значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_IsMusicActive)
1735 Возвращает bIsActive
```

<a id="sym-1455466"></a>

## AndroidThunkCpp_Iap_SetupIapService

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1738 · function

```
void AndroidThunkCpp_Iap_SetupIapService(const FString & InProductKey,bool InEnableAlternativeBillingOnly)
```

AST · строки 1738–1746

```
1740 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1742   Объявляет — auto ProductKey = FJavaHelper::ToJavaString(Env, InProductKey);
1743   Объявляет — jboolean EnableAlternativeBillingOnly = InEnableAlternativeBillingOnly ? JNI_TRUE : JNI_FALSE;
1744   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_IapSetupService, *ProductKey, EnableAlternativeBillingOnly)
```

<a id="sym-1455467"></a>

## AndroidThunkCpp_Iap_QueryInAppPurchases

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1748 · function

```
bool AndroidThunkCpp_Iap_QueryInAppPurchases(const TArray<FString> & ProductIDs)
```

AST · строки 1748–1773

```
1750 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("[JNI] - AndroidThunkCpp_Iap_QueryInAppPurchases"))
1751 Объявляет — bool bResult = false;
1753 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1755   Вызывает CHECK_JNI_METHOD(FJavaWrapper::AndroidThunkJava_IapQueryInAppPurchases)
1758   Объявляет — auto ProductIDArray = NewScopedJavaObject(Env, (jobjectArray)Env->NewObjectArray(ProductIDs.Num(), FJavaWrapper::JavaStringClass, NULL));
1759   Если (ProductIDArray)
1761     Цикл — for (uint32 Param = 0; Param < ProductIDs.Num(); Param++)
1763       Объявляет — auto StringValue = FJavaHelper::ToJavaString(Env, ProductIDs[Param]);
1764       Вызывает Env->SetObjectArrayElement(*ProductIDArray, Param, *StringValue)
1768     Записывает в bResult значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_IapQueryInAppPurchases, *ProductIDArray)
1772 Возвращает bResult
```

<a id="sym-1455468"></a>

## AndroidThunkCpp_Iap_QueryInAppPurchases

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1775 · function

```
bool AndroidThunkCpp_Iap_QueryInAppPurchases(const TArray<FString> & ProductIDs,const TArray<bool> & bConsumable)
```

AST · строки 1775–1779

```
1777 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("AndroidThunkCpp_Iap_QueryInAppPurchases DEPRECATED, won't use consumables array"))
1778 Возвращает AndroidThunkCpp_Iap_QueryInAppPurchases(ProductIDs)
```

<a id="sym-1455469"></a>

## AndroidThunkCpp_Iap_BeginPurchase

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1781 · function

```
bool AndroidThunkCpp_Iap_BeginPurchase(const TArray<FStringView> & ProductIds,const FString & AccountId)
```

AST · строки 1781–1802

```
1783 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[JNI] - AndroidThunkCpp_Iap_BeginPurchase"))
1784 Объявляет — bool bResult = false;
1785 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1787   Вызывает CHECK_JNI_METHOD(FJavaWrapper::AndroidThunkJava_IapBeginPurchase)
1789   Объявляет — auto ProductIdsJava = FJavaHelper::ToJavaStringArray(Env, ProductIds);
1790   Если (AccountId.IsEmpty())
1792     Записывает в bResult значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_IapBeginPurchase, *ProductIdsJava, nullptr)
1794   Иначе
1796     Объявляет — auto ObfuscatedAccountIdJava = FJavaHelper::ToJavaString(Env, AccountId);
1797     Записывает в bResult значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_IapBeginPurchase, *ProductIdsJava, *ObfuscatedAccountIdJava)
1801 Возвращает bResult
```

<a id="sym-1455470"></a>

## AndroidThunkCpp_Iap_ConsumePurchase

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1804 · function

```
bool AndroidThunkCpp_Iap_ConsumePurchase(const FString & ProductToken)
```

AST · строки 1804–1823

```
1806 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[JNI] - AndroidThunkCpp_Iap_ConsumePurchase %s"), *ProductToken)
1808 Объявляет — bool bResult = false;
1809 Если (!ProductToken.IsEmpty())
1811   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1813     Вызывает CHECK_JNI_METHOD(FJavaWrapper::AndroidThunkJava_IapConsumePurchase)
1815     Объявляет — auto ProductTokenJava = FJavaHelper::ToJavaString(Env, ProductToken);
1817     Записывает в bResult значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_IapConsumePurchase, *ProductTokenJava)
1822 Возвращает bResult
```

<a id="sym-1455471"></a>

## AndroidThunkCpp_Iap_AcknowledgePurchase

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1825 · function

```
bool AndroidThunkCpp_Iap_AcknowledgePurchase(const FString & ProductToken)
```

AST · строки 1825–1844

```
1827 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[JNI] - AndroidThunkCpp_Iap_AcknowledgePurchase %s"), *ProductToken)
1829 Объявляет — bool bResult = false;
1830 Если (!ProductToken.IsEmpty())
1832   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1834     Вызывает CHECK_JNI_METHOD(FJavaWrapper::AndroidThunkJava_IapAcknowledgePurchase)
1836     Объявляет — auto ProductTokenJava = FJavaHelper::ToJavaString(Env, ProductToken);
1838     Записывает в bResult значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_IapAcknowledgePurchase, *ProductTokenJava)
1843 Возвращает bResult
```

<a id="sym-1455472"></a>

## AndroidThunkCpp_Iap_QueryExistingPurchases

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1846 · function

```
bool AndroidThunkCpp_Iap_QueryExistingPurchases()
```

AST · строки 1846–1861

```
1848 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("[JNI] - AndroidThunkCpp_Iap_QueryExistingPurchases"))
1850 Объявляет — bool bResult = false;
1851 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1853   Вызывает CHECK_JNI_METHOD(FJavaWrapper::AndroidThunkJava_IapQueryExistingPurchases)
1856   Записывает в bResult значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_IapQueryExistingPurchases)
1860 Возвращает bResult
```

<a id="sym-1455473"></a>

## AndroidThunkCpp_Iap_IsAllowedToMakePurchases

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1863 · function

```
bool AndroidThunkCpp_Iap_IsAllowedToMakePurchases()
```

AST · строки 1863–1874

```
1865 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("[JNI] - AndroidThunkCpp_Iap_IsAllowedToMakePurchases"))
1866 Объявляет — bool bResult = false;
1867 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1869   Вызывает CHECK_JNI_METHOD(FJavaWrapper::AndroidThunkJava_IapIsAllowedToMakePurchases)
1871   Записывает в bResult значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GoogleServicesThis, FJavaWrapper::AndroidThunkJava_IapIsAllowedToMakePurchases)
1873 Возвращает bResult
```

<a id="sym-1455474"></a>

## AndroidThunkJava_IapGetBillingCountryCode

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1876 · function

```
FString AndroidThunkJava_IapGetBillingCountryCode()
```

AST · строки 1876–1885

```
1878 Объявляет — FString Result = FString();
1879 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1881   Записывает в Result значение FJavaHelper::FStringFromLocalRef(Env, (jstring)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_IapGetBillingCountryCode))
1884 Возвращает Result
```

<a id="sym-1455475"></a>

## AndroidThunkJava_IapGetIsAlternativeBillingOnlyAvailable

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1887 · function

```
bool AndroidThunkJava_IapGetIsAlternativeBillingOnlyAvailable()
```

AST с фрагментами · строки 1887–1898

```
1889 Объявляет — bool Result = false;
1890 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1892   Обновляет CHECK_JNI_METHOD(FJavaWrapper::AndroidThunkJava_IapGetIsAlternativeBillingOnlyAvailable) операцией Result = с FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_IapGetIsAlternativeBillingOnlyAvailable)
1897 Возвращает Result
```

<a id="sym-1455476"></a>

## AndroidThunkJava_IapShowAlternativeBillingOnlyInformationDialog

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1900 · function

```
bool AndroidThunkJava_IapShowAlternativeBillingOnlyInformationDialog()
```

AST с фрагментами · строки 1900–1911

```
1902 Объявляет — bool Result = false;
1903 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1905   Обновляет CHECK_JNI_METHOD(FJavaWrapper::AndroidThunkJava_IapShowAlternativeBillingOnlyInformationDialog) операцией Result = с FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_IapShowAlternativeBillingOnlyInformationDialog)
1910 Возвращает Result
```

<a id="sym-1455477"></a>

## AndroidThunkCpp_UseSurfaceViewWorkaround

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1913 · function

```
void AndroidThunkCpp_UseSurfaceViewWorkaround()
```

AST · строки 1913–1919

```
1915 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1917   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_UseSurfaceViewWorkaround)
```

<a id="sym-1455478"></a>

## AndroidThunkCpp_SetDesiredViewSize

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1921 · function

```
void AndroidThunkCpp_SetDesiredViewSize(int32 Width,int32 Height)
```

AST · строки 1921–1937

```
1923 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1925   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_SetDesiredViewSize, Width, Height)
1931 Объявляет — FEmbeddedCallParamsHelper Helper;
1932 Записывает в Helper.Command значение TEXT("setueresolution")
1933 Записывает в Helper.Parameters значение { {TEXT("width"), LexToString(Width)}, {TEXT("height"), LexToString(Height)} }
1934 Вызывает FEmbeddedDelegates::GetEmbeddedToNativeParamsDelegateForSubsystem(TEXT("native")).Broadcast(Helper)
```

<a id="sym-1455479"></a>

## AndroidThunkCpp_ScheduleLocalNotificationAtTime

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1939 · function

```
int32 AndroidThunkCpp_ScheduleLocalNotificationAtTime(const FDateTime & FireDateTime,bool LocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent,int32 IdOverride)
```

AST · строки 1939–1957

```
1942 Объявляет — FString FireDateTimeFormatted = FString::FromInt(FireDateTime.GetYear()) + "-" + FString::FromInt(FireDateTime.GetMonth()) + "-" + FString::FromInt(FireDateTime.GetDay()) + " " + FString::FromInt(FireDateTime.GetHour()) + ":" + FString::FromInt(FireDateTime.GetMinute()) + ":" + FString::FromInt(FireDateTime.GetSecond());
1944 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
1945 Если (Env != NULL)
1947   Объявляет — auto jFireDateTime = FJavaHelper::ToJavaString(Env, FireDateTimeFormatted);
1948   Объявляет — auto jTitle = FJavaHelper::ToJavaString(Env, Title.ToString());
1949   Объявляет — auto jBody = FJavaHelper::ToJavaString(Env, Body.ToString());
1950   Объявляет — auto jAction = FJavaHelper::ToJavaString(Env, Action.ToString());
1951   Объявляет — auto jActivationEvent = FJavaHelper::ToJavaString(Env, ActivationEvent);
1953   Возвращает FJavaWrapper::CallIntMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_LocalNotificationScheduleAtTime, *jFireDateTime, LocalTime, *jTitle, *jBody, *jAction, *jActivationEvent, IdOverride)
1956 Возвращает -1
```

<a id="sym-1455480"></a>

## AndroidThunkCpp_GetLaunchNotification

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1959 · function

```
void AndroidThunkCpp_GetLaunchNotification(bool & NotificationLaunchedApp,FString & ActivationEvent,int32 & FireDate)
```

AST · строки 1959–1980

```
1961 Объявляет — bool bIsOptional = false;
1963 Записывает в NotificationLaunchedApp значение false
1964 Записывает в ActivationEvent значение ""
1965 Записывает в FireDate значение 0
1967 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
1968 Если (Env != NULL)
1970   Объявляет — auto launchInfo = NewScopedJavaObject(Env, (jobject)Env->CallObjectMethod(FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_LocalNotificationGetLaunchNotification));
1971   Если (launchInfo && FJavaWrapper::LaunchNotificationUsed != 0)
1973     Записывает в NotificationLaunchedApp значение (bool)Env->GetBooleanField(*launchInfo, FJavaWrapper::LaunchNotificationUsed)
1975     Записывает в ActivationEvent значение FJavaHelper::FStringFromLocalRef(Env, (jstring)Env->GetObjectField(*launchInfo, FJavaWrapper::LaunchNotificationEvent))
1977     Записывает в FireDate значение (int32)Env->GetIntField(*launchInfo, FJavaWrapper::LaunchNotificationFireDate)
```

<a id="sym-1455481"></a>

## AndroidThunkCpp_ClearAllLocalNotifications

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1982 · function

```
void AndroidThunkCpp_ClearAllLocalNotifications()
```

AST · строки 1982–1988

```
1984 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1986   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_LocalNotificationClearAll)
```

<a id="sym-1455482"></a>

## AndroidThunkCpp_LocalNotificationExists

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 1990 · function

```
bool AndroidThunkCpp_LocalNotificationExists(int32 NotificationId)
```

AST · строки 1990–1998

```
1992 Объявляет — bool Result = false;
1993 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
1995   Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_LocalNotificationExists, NotificationId)
1997 Возвращает Result
```

<a id="sym-1455483"></a>

## AndroidThunkCpp_DestroyScheduledNotificationIfExists

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2000 · function

```
bool AndroidThunkCpp_DestroyScheduledNotificationIfExists(int32 NotificationId)
```

AST · строки 2000–2008

```
2002 Объявляет — bool Result = false;
2003 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2005   Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_LocalNotificationDestroyIfExists, NotificationId)
2007 Возвращает Result
```

<a id="sym-1455484"></a>

## AndroidThunkCpp_GetNetworkConnectionType

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2010 · function

```
int32 AndroidThunkCpp_GetNetworkConnectionType()
```

AST · строки 2010–2019

```
2012 Объявляет — int32 result = -1;
2013 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2015   Записывает в result значение FJavaWrapper::CallIntMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetNetworkConnectionType)
2018 Возвращает result
```

<a id="sym-1455485"></a>

## AndroidThunkCpp_AcquireWifiManagerMulticastLock

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2021 · function

```
bool AndroidThunkCpp_AcquireWifiManagerMulticastLock()
```

AST · строки 2021–2028

```
2023 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2025   Возвращает FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_AcquireWifiManagerMulticastLock)
2027 Возвращает false
```

<a id="sym-1455486"></a>

## AndroidThunkCpp_ReleaseWifiManagerMulticastLock

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2030 · function

```
void AndroidThunkCpp_ReleaseWifiManagerMulticastLock()
```

AST · строки 2030–2036

```
2032 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2034   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_ReleaseWifiManagerMulticastLock)
```

<a id="sym-1455487"></a>

## JNI_OnLoad

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2048 · function

```
JNIEXPORT jint JNI_OnLoad(JavaVM * InJavaVM,void * InReserved)
```

AST с фрагментами · строки 2048–2104

```
2050 Вызывает FTaskTagScope::SetTagNone()
2052 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("In the JNI_OnLoad function"))
2054 Объявляет — JNIEnv* Env = NULL;
2055 Вызывает InJavaVM->GetEnv((void **)&Env, JNI_CURRENT_VERSION)
2059 Записывает в GJavaVM значение InJavaVM
2060 Вызывает FAndroidApplication::InitializeJavaEnv()
2062 Вызывает FJavaWrapper::FindClassesAndMethods(Env)
2065 Если (!FPlatformMisc::IsDebuggerPresent() || GAlwaysReportCrash)
2072 Объявляет — auto EnvClass = NewScopedJavaObject(Env, Env->FindClass("android/os/Environment"));
2073 Объявляет — jmethodID getExternalStorageDir = Env->GetStaticMethodID(*EnvClass, "getExternalStorageDirectory", "()Ljava/io/File;");
2074 Объявляет — auto externalStoragePath = NewScopedJavaObject(Env, Env->CallStaticObjectMethod(*EnvClass, getExternalStorageDir, nullptr));
2075 Объявляет — jmethodID getFilePath = Env->GetMethodID(Env->FindClass("java/io/File"), "getPath", "()Ljava/lang/String;");
2077 Записывает в GFilePathBase значение FJavaHelper::FStringFromLocalRef(Env, (jstring)Env->CallObjectMethod(*externalStoragePath, getFilePath, nullptr))
2078 Записывает в GOBBFilePathBase значение GFilePathBase
2079 Записывает в GOBBMainFilePath значение TEXT("")
2080 Записывает в GOBBPatchFilePath значение TEXT("")
2081 Записывает в GOBBOverflow1FilePath значение TEXT("")
2082 Записывает в GOBBOverflow2FilePath значение TEXT("")
2085 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Path found as '%s'\n"), *GFilePathBase)
2088 Записывает в GFontPathBase значение FJavaHelper::FStringFromLocalRef(Env, (jstring)Env->CallStaticObjectMethod(FJavaWrapper::GameActivityClassID, FJavaWrapper::AndroidThunkJava_GetFontDirectory))
2089 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Font Path found as '%s'\n"), *GFontPathBase)
2092 Фрагмент с неоднозначным синтаксисом — DECLARE_DELEGATE_OneParam(FAndroidLaunchURLDelegate, const FString&)
2092 Операция — ;
2093 Объявляет — extern CORE_API FAndroidLaunchURLDelegate OnAndroidLaunchURL;
2094 Записывает в OnAndroidLaunchURL значение FAndroidLaunchURLDelegate::CreateStatic(&AndroidThunkCpp_LaunchURL)
2096 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("In the JNI_OnLoad function 5"))
2098 Если (InitWebRTCOnAndroid)
2100   Вызывает InitWebRTCOnAndroid(GJavaVM)
2103 Возвращает JNI_CURRENT_VERSION
```

<a id="sym-1455488"></a>

## UE::Jni::FGameActivity::nativeSetObbFilePaths

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2109 · function

```
void JNICALL UE::Jni::FGameActivity::nativeSetObbFilePaths(JNIEnv * jenv,jobject thiz,jstring OBBMainFilePath,jstring OBBPatchFilePath,jstring OBBOverflow1FilePath,jstring OBBOverflow2FilePath)
```

Границы Ctags · строки 2109–2115

```
2111 Записывает в GOBBMainFilePath значение FJavaHelper::FStringFromParam(jenv, OBBMainFilePath)
2112 Записывает в GOBBPatchFilePath значение FJavaHelper::FStringFromParam(jenv, OBBPatchFilePath)
2113 Записывает в GOBBOverflow1FilePath значение FJavaHelper::FStringFromParam(jenv, OBBOverflow1FilePath)
2114 Записывает в GOBBOverflow2FilePath значение FJavaHelper::FStringFromParam(jenv, OBBOverflow2FilePath)
```

<a id="sym-1455489"></a>

## UE::Jni::FGameActivity::nativeSetGlobalActivity

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2118 · function

```
void JNICALL UE::Jni::FGameActivity::nativeSetGlobalActivity(JNIEnv * jenv,jobject thiz,jboolean bUseExternalFilesDir,jboolean bPublicLogFiles,jstring internalFilePath,jstring externalFilePath,jboolean bOBBinAPK,jstring APKFilename)
```

Границы Ctags · строки 2118–2164

```
2120 Вызывает STANDALONE_DEBUG_LOG(TEXT("nativeSetGlobalActivity(unreal): Entering unreal nativeSetGlobalActivity, GameActivityThis=%p\n"), FJavaWrapper::GameActivityThis)
2121 Если (FJavaWrapper::GameActivityThis != nullptr)
2123   Вызывает STANDALONE_DEBUG_LOG(TEXT("nativeSetGlobalActivity(unreal): Error GameActivityThis is already set GameActivityThis=%p\n"), FJavaWrapper::GameActivityThis)
2125   Записывает в FJavaWrapper::GameActivityThis значение nullptr
2127 Если (!FJavaWrapper::GameActivityThis)
2129   Записывает в FJavaWrapper::GameActivityThis значение jenv->NewGlobalRef(thiz)
2130   Если (!FJavaWrapper::GameActivityThis)
2132     Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Error setting the global GameActivity activity"))
2133     Вызывает check(false)
2135   Вызывает STANDALONE_DEBUG_LOG(TEXT("nativeSetGlobalActivity(unreal): jenv=%p, set GameActivityThis=%p, bUseExternalFilesDir=%d, bOBBinAPK=%d\n"), jenv, FJavaWrapper::GameActivityThis, bUseExternalFilesDir, bOBBinAPK)
2138   Записывает в FJavaWrapper::GoogleServicesThis значение FJavaWrapper::GameActivityThis
2144   Записывает в GOBBinAPK значение bOBBinAPK
2146   Записывает в GAPKFilename значение FJavaHelper::FStringFromParam(jenv, APKFilename)
2147   Записывает в GInternalFilePath значение FJavaHelper::FStringFromParam(jenv, internalFilePath)
2148   Записывает в GExternalFilePath значение FJavaHelper::FStringFromParam(jenv, externalFilePath)
2150   Если (bUseExternalFilesDir)
2152     Ветка препроцессора — #if UE_BUILD_SHIPPING
2153       Записывает в GFilePathBase значение GInternalFilePath
2154       Записывает в GOverrideAndroidLogDir значение bPublicLogFiles
2155       Ветка препроцессора — #else
2156         Записывает в GFilePathBase значение GExternalFilePath
2158     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("nativeSetGlobalActivity(unreal): GFilePathBase Path override to'%s'\n"), *GFilePathBase)
2161   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("nativeSetGlobalActivity(unreal): InternalFilePath found as '%s'\n"), *GInternalFilePath)
2162   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("nativeSetGlobalActivity(unreal): ExternalFilePath found as '%s'\n"), *GExternalFilePath)
```

<a id="sym-1455490"></a>

## UE::Jni::FGameActivity::nativeIsShippingBuild

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2167 · function

```
jboolean JNICALL UE::Jni::FGameActivity::nativeIsShippingBuild(JNIEnv * LocalJNIEnv,jobject LocalThiz)
```

Границы Ctags · строки 2167–2174

```
2169 Ветка препроцессора — #if UE_BUILD_SHIPPING
2170   Возвращает JNI_TRUE
2171   Ветка препроцессора — #else
2172     Возвращает JNI_FALSE
```

<a id="sym-1455491"></a>

## UE::Jni::FGameActivity::nativeOnActivityResult

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2176 · function

```
void JNICALL UE::Jni::FGameActivity::nativeOnActivityResult(JNIEnv * jenv,jobject thiz,FGameActivity * activity,jint requestCode,jint resultCode,Android::Content::FIntent * data)
```

Передаёт управление FJavaWrapper::OnActivityResultDelegate.Broadcast с аргументами jenv, thiz, activity, requestCode, resultCode, data. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2176–2179

```
2178 Вызывает FJavaWrapper::OnActivityResultDelegate.Broadcast(jenv, thiz, activity, requestCode, resultCode, data)
```

<a id="sym-1455492"></a>

## UE::Jni::FGameActivity::nativeHandleSensorEvents

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2181 · function

```
void JNICALL UE::Jni::FGameActivity::nativeHandleSensorEvents(JNIEnv * jenv,jobject thiz,Java::Lang::TArray<jfloat> * tilt,Java::Lang::TArray<jfloat> * rotation_rate,Java::Lang::TArray<jfloat> * gravity,Java::Lang::TArray<jfloat> * acceleration)
```

Границы Ctags · строки 2181–2201

```
2183 Объявляет — jfloat* tiltFloatValues = jenv->GetFloatArrayElements(tilt, 0);
2184 Объявляет — FVector current_tilt(tiltFloatValues[0], tiltFloatValues[1], tiltFloatValues[2]);
2185 Вызывает jenv->ReleaseFloatArrayElements(tilt, tiltFloatValues, 0)
2187 Объявляет — jfloat* rotation_rate_FloatValues = jenv->GetFloatArrayElements(rotation_rate, 0);
2188 Объявляет — FVector current_rotation_rate(rotation_rate_FloatValues[0], rotation_rate_FloatValues[1], rotation_rate_FloatValues[2]);
2189 Вызывает jenv->ReleaseFloatArrayElements(rotation_rate, rotation_rate_FloatValues, 0)
2191 Объявляет — jfloat* gravity_FloatValues = jenv->GetFloatArrayElements(gravity, 0);
2192 Объявляет — FVector current_gravity(gravity_FloatValues[0], gravity_FloatValues[1], gravity_FloatValues[2]);
2193 Вызывает jenv->ReleaseFloatArrayElements(gravity, gravity_FloatValues, 0)
2195 Объявляет — jfloat* acceleration_FloatValues = jenv->GetFloatArrayElements(acceleration, 0);
2196 Объявляет — FVector current_acceleration(acceleration_FloatValues[0], acceleration_FloatValues[1], acceleration_FloatValues[2]);
2197 Вызывает jenv->ReleaseFloatArrayElements(acceleration, acceleration_FloatValues, 0)
2199 Вызывает FAndroidInputInterface::QueueMotionData(current_tilt, current_rotation_rate, current_gravity, current_acceleration)
```

<a id="sym-1455493"></a>

## AndroidThunkCpp_ClipboardCopy

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2203 · function

```
void AndroidThunkCpp_ClipboardCopy(const FString & Str)
```

AST · строки 2203–2210

```
2205 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2207   Объявляет — auto JStr = FJavaHelper::ToJavaString(Env, Str);
2208   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_ClipboardCopy, *JStr)
```

<a id="sym-1455494"></a>

## AndroidThunkCpp_ClipboardPaste

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2212 · function

```
FString AndroidThunkCpp_ClipboardPaste()
```

AST · строки 2212–2221

```
2214 Объявляет — FString PasteStringResult = FString();
2216 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2218   Записывает в PasteStringResult значение FJavaHelper::FStringFromLocalRef(Env, (jstring)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_ClipboardPaste))
2220 Возвращает PasteStringResult
```

<a id="sym-1455495"></a>

## AndroidThunkCpp_GetSupportedNativeDisplayRefreshRates

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2223 · function

```
TArray<int32> AndroidThunkCpp_GetSupportedNativeDisplayRefreshRates()
```

AST · строки 2223–2246

```
2225 Объявляет — TArray<int32> Result;
2226 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2228   Объявляет — jintArray JavaIntArray = (jintArray)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetSupportedNativeDisplayRefreshRates);
2229   Если (JavaIntArray != nullptr)
2231     Объявляет — jint* JavaInts = Env->GetIntArrayElements(JavaIntArray, 0);
2232     Если (JavaInts)
2234       Объявляет — jsize IntsLen = Env->GetArrayLength(JavaIntArray);
2235       Вызывает Result.Empty(IntsLen)
2236       Цикл — for (int32 Idx = 0; Idx < IntsLen; Idx++)
2238         Вызывает Result.Add(JavaInts[Idx])
2240       Вызывает Env->ReleaseIntArrayElements(JavaIntArray, JavaInts, 0)
2242     Вызывает Env->DeleteLocalRef(JavaIntArray)
2245 Возвращает Result
```

<a id="sym-1455496"></a>

## AndroidThunkJava_AddNetworkListener

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2248 · function

```
void AndroidThunkJava_AddNetworkListener()
```

AST · строки 2248–2254

```
2250 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2252   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_AddNetworkListener)
```

<a id="sym-1455497"></a>

## AndroidThunkJava_RemoveNetworkListener

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2256 · function

```
void AndroidThunkJava_RemoveNetworkListener()
```

AST · строки 2256–2262

```
2258 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2260   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_RemoveNetworkListener)
```

<a id="sym-1455498"></a>

## AndroidThunkCpp_SetNativeDisplayRefreshRate

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2264 · function

```
bool AndroidThunkCpp_SetNativeDisplayRefreshRate(int32 RefreshRate)
```

AST · строки 2264–2272

```
2266 Объявляет — bool Result = false;
2267 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2269   Записывает в Result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_SetNativeDisplayRefreshRate, RefreshRate)
2271 Возвращает Result
```

<a id="sym-1455499"></a>

## AndroidThunkCpp_GetNativeDisplayRefreshRate

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2274 · function

```
int32 AndroidThunkCpp_GetNativeDisplayRefreshRate()
```

AST · строки 2274–2282

```
2276 Объявляет — int32 Result = 60;
2277 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2279   Записывает в Result значение FJavaWrapper::CallIntMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_GetNativeDisplayRefreshRate)
2281 Возвращает Result
```

<a id="sym-1455500"></a>

## AndroidThunkCpp_EnableMotion

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2284 · function

```
void AndroidThunkCpp_EnableMotion(bool bEnable)
```

AST · строки 2284–2291

```
2286 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2289   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, FJavaWrapper::AndroidThunkJava_EnableMotion, bEnable)
```

<a id="sym-1455501"></a>

## Java_com_epicgames_unreal_GameActivity_nativeOnSafetyNetAttestationSucceeded

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2293 · function

```
JNI_METHOD void Java_com_epicgames_unreal_GameActivity_nativeOnSafetyNetAttestationSucceeded(JNIEnv * jenv,jobject thiz,jstring jwsData)
```

AST · строки 2293–2306

```
2295 Объявляет — FString JwsString = FJavaHelper::FStringFromParam(jenv, jwsData);
2298 Если (FTaskGraphInterface::IsRunning())
2300   Объявляет — FGraphEventRef SafetyNetAttestationSucceeded = FFunctionGraphTask::CreateAndDispatchWhenReady([&]() { FJavaWrapper::OnSafetyNetAttestationResultDelegate.Broadcast(true, JwsString, 0); }, TStatId(), NULL, ENamedThreads::GameThread);
2304   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(SafetyNetAttestationSucceeded)
```

<a id="sym-1455502"></a>

## Java_com_epicgames_unreal_GameActivity_nativeOnSafetyNetAttestationSucceeded::__anon958782af0802

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2301 · function

```
Java_com_epicgames_unreal_GameActivity_nativeOnSafetyNetAttestationSucceeded::__anon958782af0802()
```

Лямбда AST · строки 2301–2303

```
2300 Захват лямбды — [&]
2302 Вызывает FJavaWrapper::OnSafetyNetAttestationResultDelegate.Broadcast(true, JwsString, 0)
```

<a id="sym-1455503"></a>

## Java_com_epicgames_unreal_GameActivity_nativeOnSafetyNetAttestationFailed

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2308 · function

```
JNI_METHOD void Java_com_epicgames_unreal_GameActivity_nativeOnSafetyNetAttestationFailed(JNIEnv * jenv,jobject thiz,jint jwsValue)
```

AST · строки 2308–2319

```
2311 Если (FTaskGraphInterface::IsRunning())
2313   Объявляет — FGraphEventRef SafetyNetAttestationFailed = FFunctionGraphTask::CreateAndDispatchWhenReady([&]() { FJavaWrapper::OnSafetyNetAttestationResultDelegate.Broadcast(false, FString(), jwsValue); }, TStatId(), NULL, ENamedThreads::GameThread);
2317   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(SafetyNetAttestationFailed)
```

<a id="sym-1455504"></a>

## Java_com_epicgames_unreal_GameActivity_nativeOnSafetyNetAttestationFailed::__anon958782af0902

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2314 · function

```
Java_com_epicgames_unreal_GameActivity_nativeOnSafetyNetAttestationFailed::__anon958782af0902()
```

Лямбда AST · строки 2314–2316

```
2313 Захват лямбды — [&]
2315 Вызывает FJavaWrapper::OnSafetyNetAttestationResultDelegate.Broadcast(false, FString(), jwsValue)
```

<a id="sym-1455505"></a>

## AndroidThunkCpp_OnNativeToEmbeddedReply

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2325 · function

```
void AndroidThunkCpp_OnNativeToEmbeddedReply(FString ID,const FEmbeddedCommunicationMap & InReturnValues,FString InError,FString RoutingFunction)
```

AST · строки 2325–2356

```
2327 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2330   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2331     Вызывает UE_LOGF(LogInit, Display, "Java call Id: %ls, Routing Function: %ls, Error %ls, Params:", *ID, *RoutingFunction, *InError)
2335   Объявляет — static auto StringClass = FJavaWrapper::FindClassGlobalRef(Env, "java/lang/String", false);
2336   Объявляет — auto ReturnValues = NewScopedJavaObject(Env, Env->NewObjectArray(InReturnValues.Num() * 2, StringClass, 0));
2337   Объявляет — int32 Index = 0;
2338   Перебор — for (auto It : InReturnValues)
2340     Объявляет — auto KeyString = FJavaHelper::ToJavaString(Env, It.Key);
2341     Объявляет — auto ValueString = FJavaHelper::ToJavaString(Env, It.Value);
2342     Вызывает Env->SetObjectArrayElement(*ReturnValues, Index++, *KeyString)
2343     Вызывает Env->SetObjectArrayElement(*ReturnValues, Index++, *ValueString)
2344     Ветка препроцессора — #if !UE_BUILD_SHIPPING
2345       Вызывает UE_LOGF(LogInit, Display, "  %ls : %ls", *It.Key, *It.Value)
2348   Объявляет — auto Error = FJavaHelper::ToJavaString(Env, InError);
2351   Объявляет — auto IDReturn = FJavaHelper::ToJavaString(Env, ID);
2352   Объявляет — auto RoutingFunctionReturn = FJavaHelper::ToJavaString(Env, RoutingFunction);
2354   Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, ReplyMethod, *IDReturn, *ReturnValues, *Error, *RoutingFunctionReturn)
```

<a id="sym-1455506"></a>

## UE::Jni::FNativeCalls::CallNativeToEmbedded

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2360 · function

```
void JNICALL UE::Jni::FNativeCalls::CallNativeToEmbedded(JNIEnv * jenv,jclass clazz,jstring InID,jint Priority,jstring InSubsystem,jstring InCommand,Java::Lang::TArray<jstring> * InParams,jstring InRoutingFunction)
```

Границы Ctags · строки 2360–2417

```
2362 Ветка препроцессора — #if BUILD_EMBEDDED_APP
2363   Объявляет — auto Subsystem = FJavaHelper::FStringFromParam(jenv, InSubsystem);
2364   Объявляет — auto Command = FJavaHelper::FStringFromParam(jenv, InCommand);
2365   Объявляет — auto ID = FJavaHelper::FStringFromParam(jenv, InID);
2366   Объявляет — auto RoutingFunction = FJavaHelper::FStringFromParam(jenv, InRoutingFunction);
2368   Объявляет — FEmbeddedCallParamsHelper Helper;
2369   Записывает в Helper.Command значение Command
2371   Объявляет — FName SubsystemName(*Subsystem);
2372   Объявляет — FName CommandName = *FString::Printf(TEXT("%s_%s"), *Subsystem, *Command);
2375   Вызывает FEmbeddedCommunication::KeepAwake(CommandName, false)
2377   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2378     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("NativeToEmbeddedCall: Subsystem: %s, Command: %s, Params:"), *Subsystem, *Helper.Command)
2381   Если (InParams != nullptr)
2383     Объявляет — int32 Count = jenv->GetArrayLength(InParams);
2384     Объявляет — int32 Index = 0;
2385     Цикл с условием — while (Index < Count)
2387       Объявляет — auto javaKey = FJavaHelper::FStringFromLocalRef(jenv, (jstring)(jenv->GetObjectArrayElement(InParams, Index++)));
2388       Объявляет — auto javaValue = FJavaHelper::FStringFromLocalRef(jenv, (jstring)(jenv->GetObjectArrayElement(InParams, Index++)));
2390       Вызывает Helper.Parameters.Add(javaKey, javaValue)
2391       Ветка препроцессора — #if !UE_BUILD_SHIPPING
2392         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("  %s : %s"), *javaKey, *javaValue)
2397   Записывает в Helper.OnCompleteDelegate значение [CommandName, ID, RoutingFunction](const FEmbeddedCommunicationMap& InReturnValues, FString InError) { // wake up UE FEmbeddedCommunication::AllowSleep(CommandName); AndroidThunkCpp_OnNativeToEmbeddedReply(ID, InReturnValues, InError, RoutingFunction); }
2405   Вызывает FEmbeddedCommunication::RunOnGameThread(Priority, [SubsystemName, Helper]() { if (FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem(SubsystemName).IsBound()) { FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem(SubsystemName).Broadcast(Helper); } else { Helper.OnCompleteDelegate({} , FString::Printf(TEXT("No one is listening to subsystem %s"), *SubsystemName.ToString())); } })
```

<a id="sym-1455507"></a>

## UE::Jni::FNativeCalls::CallNativeToEmbedded::__anon958782af0a02

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2398 · function

```
UE::Jni::FNativeCalls::CallNativeToEmbedded::__anon958782af0a02(const FEmbeddedCommunicationMap& InReturnValues, FString InError)
```

Лямбда AST · строки 2398–2403

```
2397 Захват лямбды — [CommandName, ID, RoutingFunction]
2400 Вызывает FEmbeddedCommunication::AllowSleep(CommandName)
2402 Вызывает AndroidThunkCpp_OnNativeToEmbeddedReply(ID, InReturnValues, InError, RoutingFunction)
```

<a id="sym-1455508"></a>

## UE::Jni::FNativeCalls::CallNativeToEmbedded::__anon958782af0b02

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2406 · function

```
UE::Jni::FNativeCalls::CallNativeToEmbedded::__anon958782af0b02()
```

Лямбда AST · строки 2406–2415

```
2405 Захват лямбды — [SubsystemName, Helper]
2407 Если (FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem(SubsystemName).IsBound())
2409   Вызывает FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem(SubsystemName).Broadcast(Helper)
2411 Иначе
2413   Вызывает Helper.OnCompleteDelegate({} , FString::Printf(TEXT("No one is listening to subsystem %s"), *SubsystemName.ToString()))
```

<a id="sym-1455509"></a>

## UE::Jni::FNativeCalls::SetNamedObject

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2419 · function

```
void JNICALL UE::Jni::FNativeCalls::SetNamedObject(JNIEnv * jenv,jclass clazz,jstring InName,jobject InObj)
```

Границы Ctags · строки 2419–2423

```
2421 Объявляет — auto Name = FJavaHelper::FStringFromParam(jenv, InName);
2422 Вызывает FEmbeddedDelegates::SetNamedObject(Name, (void*)InObj)
```

<a id="sym-1455510"></a>

## UE::Jni::FNativeCalls::KeepAwake

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2425 · function

```
void JNICALL UE::Jni::FNativeCalls::KeepAwake(JNIEnv * jenv,jclass clazz,jstring InRequester,jboolean bIsForRendering)
```

Границы Ctags · строки 2425–2429

```
2427 Объявляет — auto Requester = FJavaHelper::FStringFromParam(jenv, InRequester);
2428 Вызывает FEmbeddedCommunication::KeepAwake(*Requester, bIsForRendering)
```

<a id="sym-1455511"></a>

## UE::Jni::FNativeCalls::AllowSleep

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2431 · function

```
void JNICALL UE::Jni::FNativeCalls::AllowSleep(JNIEnv * jenv,jclass clazz,jstring InRequester)
```

Границы Ctags · строки 2431–2435

```
2433 Объявляет — auto Requester = FJavaHelper::FStringFromParam(jenv, InRequester);
2434 Вызывает FEmbeddedCommunication::AllowSleep(*Requester)
```

<a id="sym-1455512"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2438 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogJava,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1455513"></a>

## UE::Jni::FNativeCalls::UELogError

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2441 · function

```
void JNICALL UE::Jni::FNativeCalls::UELogError(JNIEnv * jenv,jclass clazz,jstring InString)
```

Границы Ctags · строки 2441–2453

```
2443 Объявляет — const auto chars = jenv->GetStringUTFChars(InString, 0);
2444 Ветка препроцессора — #if BUILD_EMBEDDED_APP
2445   Вызывает FEmbeddedCommunication::UELogError(UTF8_TO_TCHAR(chars))
2446   Ветка препроцессора — #else
2447     Если (GLog && UE_LOG_ACTIVE(LogJava, Error))
2449       Вызывает GLog->Log("LogJava", ELogVerbosity::Error, UTF8_TO_TCHAR(chars))
2452 Вызывает jenv->ReleaseStringUTFChars(InString, chars)
```

<a id="sym-1455514"></a>

## UE::Jni::FNativeCalls::UELogWarning

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2455 · function

```
void JNICALL UE::Jni::FNativeCalls::UELogWarning(JNIEnv * jenv,jclass clazz,jstring InString)
```

Границы Ctags · строки 2455–2467

```
2457 Объявляет — const auto chars = jenv->GetStringUTFChars(InString, 0);
2458 Ветка препроцессора — #if BUILD_EMBEDDED_APP
2459   Вызывает FEmbeddedCommunication::UELogWarning(UTF8_TO_TCHAR(chars))
2460   Ветка препроцессора — #else
2461     Если (GLog && UE_LOG_ACTIVE(LogJava, Warning))
2463       Вызывает GLog->Log("LogJava", ELogVerbosity::Warning, UTF8_TO_TCHAR(chars))
2466 Вызывает jenv->ReleaseStringUTFChars(InString, chars)
```

<a id="sym-1455515"></a>

## UE::Jni::FNativeCalls::UELogLog

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2469 · function

```
void JNICALL UE::Jni::FNativeCalls::UELogLog(JNIEnv * jenv,jclass clazz,jstring InString)
```

Границы Ctags · строки 2469–2481

```
2471 Объявляет — const auto chars = jenv->GetStringUTFChars(InString, 0);
2472 Ветка препроцессора — #if BUILD_EMBEDDED_APP
2473   Вызывает FEmbeddedCommunication::UELogLog(UTF8_TO_TCHAR(chars))
2474   Ветка препроцессора — #else
2475     Если (GLog && UE_LOG_ACTIVE(LogJava, Log))
2477       Вызывает GLog->Log("LogJava", ELogVerbosity::Log, UTF8_TO_TCHAR(chars))
2480 Вызывает jenv->ReleaseStringUTFChars(InString, chars)
```

<a id="sym-1455516"></a>

## UE::Jni::FNativeCalls::UELogVerbose

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2483 · function

```
void JNICALL UE::Jni::FNativeCalls::UELogVerbose(JNIEnv * jenv,jclass clazz,jstring InString)
```

Границы Ctags · строки 2483–2495

```
2485 Объявляет — const auto chars = jenv->GetStringUTFChars(InString, 0);
2486 Ветка препроцессора — #if BUILD_EMBEDDED_APP
2487   Вызывает FEmbeddedCommunication::UELogVerbose(UTF8_TO_TCHAR(chars))
2488   Ветка препроцессора — #else
2489     Если (GLog && UE_LOG_ACTIVE(LogJava, Verbose))
2491       Вызывает GLog->Log("LogJava", ELogVerbosity::Verbose, UTF8_TO_TCHAR(chars))
2494 Вызывает jenv->ReleaseStringUTFChars(InString, chars)
```

<a id="sym-1455517"></a>

## FJavaWrapper::SetupEmbeddedCommunication

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2497 · function

```
void FJavaWrapper::SetupEmbeddedCommunication(JNIEnv * Env)
```

AST · строки 2497–2530

```
2499 Ветка препроцессора — #if BUILD_EMBEDDED_APP
2500   Записывает в ReplyMethod значение FJavaWrapper::FindMethod(Env, GameActivityClassID, "AndroidThunkJava_OnNativeToEmbeddedReply", "(Ljava/lang/Object;[Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", false)
2502   Вызывает FEmbeddedDelegates::GetEmbeddedToNativeParamsDelegateForSubsystem(TEXT("webview")).AddLambda([](const FEmbeddedCallParamsHelper& InMessage) { UE_LOGF(LogAndroid, Display, "Calling out from embedded to native for 'webview' subsystem:"); AndroidThunkCpp_OnNativeToEmbeddedReply(InMessage.Command, InMessage.Parameters, TEXT(""), TEXT("webviewnotification")); // @todo: Do we need to have results passed back? if so we will need a wrapper block that we pass in to all of the above handling things to call back // same for ios if (InMessage.OnCompleteDelegate != nullptr) { InMessage.OnCompleteDelegate(FEmbeddedCommunicationMap(), TEXT("")); } })
2516   Вызывает FEmbeddedDelegates::GetEmbeddedToNativeParamsDelegateForSubsystem(TEXT("native")).AddLambda([](const FEmbeddedCallParamsHelper& InMessage) { UE_LOGF(LogAndroid, Display, "Calling out from embedded to native for 'native' subsystem:"); AndroidThunkCpp_OnNativeToEmbeddedReply(InMessage.Command, InMessage.Parameters, TEXT(""), TEXT("native")); // @todo: Do we need to have results passed back? if so we will need a wrapper block that we pass in to all of the above handling things to call back // same for ios if (InMessage.OnCompleteDelegate != nullptr) { InMessage.OnCompleteDelegate(FEmbeddedCommunicationMap(), TEXT("")); } })
```

<a id="sym-1455518"></a>

## FJavaWrapper::SetupEmbeddedCommunication::__anon958782af0c02

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2503 · function

```
FJavaWrapper::SetupEmbeddedCommunication::__anon958782af0c02(const FEmbeddedCallParamsHelper& InMessage)
```

Лямбда AST · строки 2503–2514

```
2502 Захват лямбды — []
2504 Вызывает UE_LOGF(LogAndroid, Display, "Calling out from embedded to native for 'webview' subsystem:")
2506 Вызывает AndroidThunkCpp_OnNativeToEmbeddedReply(InMessage.Command, InMessage.Parameters, TEXT(""), TEXT("webviewnotification"))
2510 Если (InMessage.OnCompleteDelegate != nullptr)
2512   Вызывает InMessage.OnCompleteDelegate(FEmbeddedCommunicationMap(), TEXT(""))
```

<a id="sym-1455519"></a>

## FJavaWrapper::SetupEmbeddedCommunication::__anon958782af0d02

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2517 · function

```
FJavaWrapper::SetupEmbeddedCommunication::__anon958782af0d02(const FEmbeddedCallParamsHelper& InMessage)
```

Лямбда AST · строки 2517–2528

```
2516 Захват лямбды — []
2518 Вызывает UE_LOGF(LogAndroid, Display, "Calling out from embedded to native for 'native' subsystem:")
2520 Вызывает AndroidThunkCpp_OnNativeToEmbeddedReply(InMessage.Command, InMessage.Parameters, TEXT(""), TEXT("native"))
2524 Если (InMessage.OnCompleteDelegate != nullptr)
2526   Вызывает InMessage.OnCompleteDelegate(FEmbeddedCommunicationMap(), TEXT(""))
```

<a id="sym-1455520"></a>

## UE::Jni::FNativeCalls::ForwardNotification

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2532 · function

```
void JNICALL UE::Jni::FNativeCalls::ForwardNotification(JNIEnv * jenv,jclass clazz,jstring payload)
```

Границы Ctags · строки 2532–2535

```
2533 Пустое тело функции.
```

<a id="sym-1455521"></a>

## UE::Jni::FNativeCalls::RouteServiceIntent

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2537 · function

```
void JNICALL UE::Jni::FNativeCalls::RouteServiceIntent(JNIEnv * jenv,jclass clazz,jstring InAction,jstring InPayload)
```

Границы Ctags · строки 2537–2555

```
2540 Если (FTaskGraphInterface::IsRunning())
2542   Объявляет — const char *nativeAction = jenv->GetStringUTFChars(InAction, 0);
2543   Объявляет — FString Action = FString(nativeAction);
2544   Вызывает jenv->ReleaseStringUTFChars(InAction, nativeAction)
2546   Объявляет — const char *nativePayload = jenv->GetStringUTFChars(InPayload, 0);
2547   Объявляет — FString Payload = FString(nativePayload);
2548   Вызывает jenv->ReleaseStringUTFChars(InPayload, nativePayload)
2550   Объявляет — FGraphEventRef RouteServiceIntentTask = FFunctionGraphTask::CreateAndDispatchWhenReady([Action, Payload]() { FJavaWrapper::OnRouteServiceIntentDelegate.Broadcast(Action, Payload); }, TStatId(), NULL, ENamedThreads::GameThread);
```

<a id="sym-1455522"></a>

## UE::Jni::FNativeCalls::RouteServiceIntent::__anon958782af0e02

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2551 · function

```
UE::Jni::FNativeCalls::RouteServiceIntent::__anon958782af0e02()
```

Лямбда AST · строки 2551–2553

```
2550 Захват лямбды — [Action, Payload]
2552 Вызывает FJavaWrapper::OnRouteServiceIntentDelegate.Broadcast(Action, Payload)
```

<a id="sym-1455523"></a>

## UE::Jni::FGameActivity::nativeOnThermalStatusChangedListener

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2557 · function

```
void JNICALL UE::Jni::FGameActivity::nativeOnThermalStatusChangedListener(JNIEnv * jenv,jobject thiz,jint Status)
```

Границы Ctags · строки 2557–2589

```
2559 Вызывает FAndroidStats::OnThermalStatusChanged(Status)
2561 Объявляет — FCoreDelegates::ETemperatureSeverity Severity;
2562 Выбор ветви — switch (Status)
2564   Ветка 0
2565   Ветка 1
2566     Записывает в Severity значение FCoreDelegates::ETemperatureSeverity::Good
2567     Выходит из ближайшего цикла или switch — break;
2569   Ветка 2
2570     Записывает в Severity значение FCoreDelegates::ETemperatureSeverity::Bad
2571     Выходит из ближайшего цикла или switch — break;
2573   Ветка 3
2574   Ветка 4
2575     Записывает в Severity значение FCoreDelegates::ETemperatureSeverity::Serious
2576     Выходит из ближайшего цикла или switch — break;
2578   Ветка 5
2579   Ветка 6
2580     Записывает в Severity значение FCoreDelegates::ETemperatureSeverity::Critical
2581     Выходит из ближайшего цикла или switch — break;
2583   Ветка default
2584     Записывает в Severity значение FCoreDelegates::ETemperatureSeverity::Unknown
2585     Выходит из ближайшего цикла или switch — break;
2588 Вызывает FCoreDelegates::OnTemperatureChange.Broadcast(Severity)
```

<a id="sym-1455524"></a>

## OnTrimMessage

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2591 · function

```
void OnTrimMessage(int MemoryTrimValue)
```

AST · строки 2591–2595

```
2593 Вызывает FAndroidPlatformMemory::UpdateOSMemoryStatus(FAndroidPlatformMemory::EOSMemoryStatusCategory::OSTrim, MemoryTrimValue)
2594 Вызывает FAndroidStats::OnTrimMemory(MemoryTrimValue)
```

<a id="sym-1455525"></a>

## __anon958782af0f02

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2605 · function

```
__anon958782af0f02(const TArray<FString>& Args)
```

Лямбда AST · строки 2605–2615

```
2604 Захват лямбды — []
2606 Если (Args.Num() > 0)
2608   Объявляет — uint64 MemoryTrimValue = 0;
2609   Вызывает LexFromString(MemoryTrimValue, *Args[0])
2610   Если (MemoryTrimValue)
2612     Вызывает OnTrimMessage(MemoryTrimValue)
```

<a id="sym-1455526"></a>

## UE::Jni::FGameActivity::nativeOnTrimMemory

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2618 · function

```
void JNICALL UE::Jni::FGameActivity::nativeOnTrimMemory(JNIEnv * jenv,jobject thiz,jint MemoryTrimValue)
```

Передаёт управление OnTrimMessage с аргументами MemoryTrimValue. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2618–2621

```
2620 Вызывает OnTrimMessage(MemoryTrimValue)
```

<a id="sym-1455527"></a>

## FAndroidEmbeddedExec::FAndroidEmbeddedExec

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2627 · function

```
FAndroidEmbeddedExec::FAndroidEmbeddedExec()
```

AST · строки 2627–2631

```
2628 Инициализирует — : FSelfRegisteringExec()
2629 Пустое тело функции.
```

<a id="sym-1455528"></a>

## FAndroidEmbeddedExec::Exec

Source/Runtime/Launch/Private/Android/AndroidJNI.cpp, строка 2633 · function

```
bool FAndroidEmbeddedExec::Exec(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2633–2649

```
2635 Если (FParse::Command(&Cmd, TEXT("Android")))
2638   Если (FParse::Command(&Cmd, TEXT("HideWeb")))
2640     Вызывает AndroidThunkCpp_OnNativeToEmbeddedReply(TEXT("HideWeb"), {}, TEXT(""), TEXT("native"))
2642   Иначе
2642     Если (FParse::Command(&Cmd, TEXT("ShowWeb")))
2644       Вызывает AndroidThunkCpp_OnNativeToEmbeddedReply(TEXT("ShowWeb"), {}, TEXT(""), TEXT("native"))
2648 Возвращает false
```

<a id="sym-1455529"></a>

## AndroidThunkCpp_InitHMDs

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 188 · prototype

```
void AndroidThunkCpp_InitHMDs()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 364](symbols-1456.md#sym-1455551)

<a id="sym-1455530"></a>

## AndroidThunkCpp_ShowConsoleWindow

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 189 · prototype

```
void AndroidThunkCpp_ShowConsoleWindow()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 807](symbols-1456.md#sym-1455561)

<a id="sym-1455531"></a>

## AndroidThunkCpp_VirtualInputIgnoreClick

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 190 · prototype

```
bool AndroidThunkCpp_VirtualInputIgnoreClick(int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1455532"></a>

## AndroidThunkCpp_IsVirtualKeyboardShown

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 191 · prototype

```
bool AndroidThunkCpp_IsVirtualKeyboardShown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1455533"></a>

## AndroidThunkCpp_IsWebViewShown

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 192 · prototype

```
bool AndroidThunkCpp_IsWebViewShown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1455534"></a>

## AndroidThunkCpp_HasExtraIgnoreView

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 193 · prototype

```
bool AndroidThunkCpp_HasExtraIgnoreView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1455535"></a>

## AndroidThunkCpp_RestartApplication

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 194 · prototype

```
void AndroidThunkCpp_RestartApplication(const FString & IntentString)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1889](symbols-1456.md#sym-1455589)

<a id="sym-1455536"></a>

## AndroidThunkCpp_GetIntentExtrasString

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 195 · prototype

```
FString AndroidThunkCpp_GetIntentExtrasString(const FString & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1455537"></a>

## AndroidProcessEvents

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 218 · prototype

```
void AndroidProcessEvents(struct android_app * state)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455573)

<a id="sym-1455538"></a>

## AndroidEventThreadWorker

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 221 · prototype

```
void * AndroidEventThreadWorker(void * param)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455572)

Комментарий исходника

```
Event thread stuff
```

<a id="sym-1455539"></a>

## HandleInputCB

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 227 · prototype

```
int32_t HandleInputCB(struct android_app * app,AInputEvent * event)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455577)

Комментарий исходника

```
Android event callback functions
```

<a id="sym-1455540"></a>

## OnAppCommandCB

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 228 · prototype

```
void OnAppCommandCB(struct android_app * app,int32_t cmd)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455589)

<a id="sym-1455541"></a>

## TryIgnoreClick

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 230 · prototype

```
bool TryIgnoreClick(AInputEvent * event,size_t actionPointer)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455576)

<a id="sym-1455542"></a>

## AndroidThunkCpp_SetSustainedPerformanceMode

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 245 · prototype

```
void AndroidThunkCpp_SetSustainedPerformanceMode(bool)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 254](symbols-1456.md#sym-1455543)

<a id="sym-1455543"></a>

## SetSustainedPerformanceMode

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 246 · function

```
void SetSustainedPerformanceMode()
```

AST · строки 246–256

```
248 Объявляет — static bool bSustainedPerformanceMode = false;
249 Объявляет — bool bIncomingSustainedPerformanceMode = CVarEnableSustainedPerformanceMode.GetValueOnAnyThread() != 0;
250 Если (bSustainedPerformanceMode != bIncomingSustainedPerformanceMode)
252   Записывает в bSustainedPerformanceMode значение bIncomingSustainedPerformanceMode
253   Вызывает UE_LOGF(LogAndroid, Log, "Setting sustained performance mode: %d", (int32)bSustainedPerformanceMode)
254   Вызывает AndroidThunkCpp_SetSustainedPerformanceMode(bSustainedPerformanceMode)
```

<a id="sym-1455544"></a>

## CVarEnableSustainedPerformanceModeSink

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 257 · prototype

```
FAutoConsoleVariableSink CVarEnableSustainedPerformanceModeSink(FConsoleCommandDelegate::CreateStatic (& SetSustainedPerformanceMode))
```

Реализация для этой записи пока не установлена.

<a id="sym-1455545"></a>

## IssueConsoleCommand

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 266 · function

```
void IssueConsoleCommand(FString Command)
```

AST с фрагментами · строки 266–296

```
268 Объявляет — static TArray<FString> GPendingConsoleCommands;
269 Если (GEngine != NULL)
272   Вызывает AsyncTask(ENamedThreads::GameThread, [Command]() { if (GPendingConsoleCommands.Num() > 0) { STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("IssueConsoleCommand: Pending count= %d"), GPendingConsoleCommands.Num()); for (FString& pendingCommand : GPendingConsoleCommands) { STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("IssuePendingConsoleCommand: %s"), *pendingCommand); GEngine->DeferredCommands.Add(pendingCommand); } GPendingConsoleCommands.Empty(); } STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("IssueConsoleCommand: %s"), *Command); GEngine->DeferredCommands.Add(Command); })
289 Ветка препроцессора — #if USE_ANDROID_STANDALONE
290   Операция — else { STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Ignoring console command (too early, Queue for later): %s"), *Command)
293   Вызывает GPendingConsoleCommands.Add(MoveTemp(Command))
294   Фрагмент с неоднозначным синтаксисом — }
```

<a id="sym-1455546"></a>

## IssueConsoleCommand::__anon3d68c2690102

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 273 · function

```
IssueConsoleCommand::__anon3d68c2690102()
```

Лямбда AST · строки 273–286

```
272 Захват лямбды — [Command]
274 Если (GPendingConsoleCommands.Num() > 0)
276   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("IssueConsoleCommand: Pending count= %d"), GPendingConsoleCommands.Num())
277   Перебор — for (FString& pendingCommand : GPendingConsoleCommands)
279     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("IssuePendingConsoleCommand: %s"), *pendingCommand)
280     Вызывает GEngine->DeferredCommands.Add(pendingCommand)
282   Вызывает GPendingConsoleCommands.Empty()
284 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("IssueConsoleCommand: %s"), *Command)
285 Вызывает GEngine->DeferredCommands.Add(Command)
```

<a id="sym-1455547"></a>

## SuspendApp_EventThread

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 313 · prototype

```
void SuspendApp_EventThread()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455586)

<a id="sym-1455548"></a>

## ActivateApp_EventThread

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 314 · prototype

```
void ActivateApp_EventThread()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455581)

<a id="sym-1455549"></a>

## FPlatformMisc::UnlockAndroidWindow

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 321 · function

```
void FPlatformMisc::UnlockAndroidWindow()
```

AST · строки 321–332

```
323 Вызывает check(IsInGameThread())
324 Вызывает check(FTaskGraphInterface::IsRunning())
326 Записывает в bReadyToProcessEvents значение true
327 Если (!FAndroidMisc::UseNewWindowBehavior())
329   Вызывает UE_LOGF(LogAndroid, Log, "Unlocking android HW window during preinit. bAppIsActive_EventThread=%d", bAppIsActive_EventThread)
330   Вызывает GAndroidWindowLock.Unlock()
```

<a id="sym-1455550"></a>

## UE::Jni::FGameActivity::nativeResumeMainInit

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 334 · function

```
void JNICALL UE::Jni::FGameActivity::nativeResumeMainInit(JNIEnv * jenv,jobject thiz)
```

Границы Ctags · строки 334–346

```
336 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("nativeResumeMainInit() called, prev GResumeMainInit=%d, GEventHandlerInitialized=%d"), GResumeMainInit, GEventHandlerInitialized)
338 Записывает в GResumeMainInit значение true
341 Цикл с условием — while (!GEventHandlerInitialized)
343   Вызывает FPlatformProcess::Sleep(0.01f)
344   Вызывает FPlatformMisc::MemoryBarrier()
```

<a id="sym-1455551"></a>

## InitHMDs

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 350 · function

```
void InitHMDs()
```

AST · строки 350–371

```
352 Если (FParse::Param(FCommandLine::Get(), TEXT("nohmd")) || FParse::Param(FCommandLine::Get(), TEXT("emulatestereo")))
354   Завершает вызов без значения
358 Записывает в GHMDImplementations значение IModularFeatures::Get().GetModularFeatureImplementations<IHeadMountedDisplayModule>(IHeadMountedDisplayModule::GetModularFeatureName())
359 Если (GHMDImplementations.IsEmpty())
361   Завершает вызов без значения
364 Вызывает AndroidThunkCpp_InitHMDs()
366 Цикл с условием — while (!GHMDsInitialized)
368   Вызывает FPlatformProcess::Sleep(0.01f)
369   Вызывает FPlatformMisc::MemoryBarrier()
```

<a id="sym-1455552"></a>

## AndroidThunkCpp_GetAssetManager

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 373 · prototype

```
AAssetManager * AndroidThunkCpp_GetAssetManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1455553"></a>

## EngineExit

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 378 · function

```
void EngineExit(void)
```

AST · строки 378–385

```
381 Вызывает RequestEngineExit(TEXT("EngineExit() was called"))
382 Вызывает GEngineLoop.Exit()
383 Вызывает UE_LOGF(LogAndroid, Log, "Exiting is over")
384 Вызывает FPlatformMisc::RequestExit(1)
```

<a id="sym-1455554"></a>

## InitCommandLine

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 387 · function

```
void InitCommandLine()
```

AST с фрагментами · строки 387–496

```
389 Объявляет — static constexpr int32 CMD_LINE_MAX = 16384;
390 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("LaunchAndroid::InitCommandLine called!"))
393 Вызывает FCommandLine::Set(TEXT(""))
395 Ветка препроцессора — #if !UE_BUILD_SHIPPING
396   Объявляет — FString CmdLine = AndroidThunkCpp_GetIntentExtrasString(TEXT("cmdline"));
397   Если (!CmdLine.IsEmpty())
399     Вызывает CmdLine.TrimEndInline()
400     Вызывает FCommandLine::Append(*CmdLine)
402     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("adb am start command line override: %s"), FCommandLine::Get())
404   Фрагмент с неоднозначным синтаксисом — else
407 Объявляет — AAssetManager* AssetMgr = AndroidThunkCpp_GetAssetManager();
408 Объявляет — AAsset* asset = AAssetManager_open(AssetMgr, "UECommandLine.txt", AASSET_MODE_BUFFER);
409 Если (nullptr != asset)
411   Объявляет — const void* FileContents = AAsset_getBuffer(asset);
412   Объявляет — int32 CommandLineLength = int32(FMath::Min(AAsset_getLength(asset), off_t(CMD_LINE_MAX - 1)));
414   Объявляет — UTF8CHAR CommandLine[CMD_LINE_MAX];
415   Вызывает memcpy(CommandLine, FileContents, CommandLineLength)
417   Вызывает AAsset_close(asset)
420   Записывает в CommandLineLength значение FUtf8StringView{CommandLine, CommandLineLength}.TrimEnd().Len()
421   Записывает в CommandLine[CommandLineLength] значение '\0'
423   Вызывает FCommandLine::Append(StringCast<TCHAR>(CommandLine, CommandLineLength + 1).Get())
424   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("APK Commandline: %s"), FCommandLine::Get())
427 Ветка препроцессора — #if !UE_BUILD_SHIPPING && USE_ANDROID_STANDALONE
428   Вызывает UE_SET_LOG_VERBOSITY(LogAndroid, Log)
429   Если (!GAndroidCommandLine.IsEmpty())
431     Вызывает FCommandLine::Set(TEXT(""))
432     Вызывает FCommandLine::Append(*GAndroidCommandLine)
433     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Override Commandline: %s"), FCommandLine::Get())
438 Объявляет — FString CommandLineFilePath = GFilePathBase + FString("/UnrealGame/") + (!FApp::IsProjectNameEmpty() ? FApp::GetProjectName() : FPlatformProcess::ExecutableName()) + FString("/UECommandLine.txt");
439 Объявляет — FILE* CommandLineFile = fopen(TCHAR_TO_UTF8(*CommandLineFilePath), "r");
440 Если (CommandLineFile == NULL)
443   Записывает в CommandLineFilePath значение CommandLineFilePath.Replace(TEXT("UECommandLine.txt"), TEXT("uecommandline.txt"))
444   Записывает в CommandLineFile значение fopen(TCHAR_TO_UTF8(*CommandLineFilePath), "r")
447 Если (CommandLineFile)
449   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Using override commandline file: %s"), *CommandLineFilePath)
452   Вызывает FCommandLine::Set(TEXT(""))
454   Объявляет — UTF8CHAR CommandLine[CMD_LINE_MAX];
455   Если (fgets((char*)CommandLine, CMD_LINE_MAX, CommandLineFile))
458     Объявляет — int32 CommandLineLength = FUtf8StringView{CommandLine}.TrimEnd().Len();
459     Записывает в CommandLine[CommandLineLength] значение '\0'
461     Вызывает FCommandLine::Append(StringCast<TCHAR>(CommandLine, CommandLineLength + 1).Get())
464   Вызывает fclose(CommandLineFile)
466   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Override Commandline: %s"), FCommandLine::Get())
470 Ветка препроцессора — #if !UE_BUILD_SHIPPING
471   Если (const FString* ConfigRulesCmdLineAppend = FAndroidMisc::GetConfigRulesVariable(TEXT("cmdline")))
473     Вызывает FCommandLine::Append(**ConfigRulesCmdLineAppend)
474     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("ConfigRules appended: %s"), **ConfigRulesCmdLineAppend)
477   Объявляет — char CommandLineSetpropAppend[CMD_LINE_MAX];
478   Если (__system_property_get(UECommandLineSetprop, CommandLineSetpropAppend) > 0)
480     Вызывает FCommandLine::Append(UTF8_TO_TCHAR(" "))
481     Вызывает FCommandLine::Append(UTF8_TO_TCHAR(CommandLineSetpropAppend))
482     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("UE setprop appended: %s"), UTF8_TO_TCHAR(CommandLineSetpropAppend))
486 Ветка препроцессора — #ifdef UE_ANDROID_COMMAND_LINE_OVERRIDE
487   Вызывает FCommandLine::Set(TEXT(UE_ANDROID_COMMAND_LINE_OVERRIDE))
488   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("UE_ANDROID_COMMAND_LINE_OVERRIDE: %s"), TEXT(UE_ANDROID_COMMAND_LINE_OVERRIDE))
491 Ветка препроцессора — #ifdef UE_ANDROID_COMMAND_LINE_APPEND
492   Вызывает FCommandLine::Append(TEXT(UE_ANDROID_COMMAND_LINE_APPEND))
493   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("UE_ANDROID_COMMAND_LINE_APPEND: %s"), TEXT(UE_ANDROID_COMMAND_LINE_APPEND))
```

<a id="sym-1455555"></a>

## AndroidThunkCpp_DismissSplashScreen

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 498 · prototype

```
void AndroidThunkCpp_DismissSplashScreen()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 756](symbols-1456.md#sym-1455561)

<a id="sym-1455556"></a>

## OnNativeWindowResized

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 501 · function

```
void OnNativeWindowResized(ANativeActivity * activity,ANativeWindow * window)
```

AST · строки 501–506

```
503 Объявляет — static int8_t cmd = APP_CMD_WINDOW_RESIZED;
504 Объявляет — struct android_app* app = (struct android_app *)activity->instance;
505 Вызывает write(app->msgwrite, &cmd, sizeof(cmd))
```

<a id="sym-1455557"></a>

## ApplyAndroidCompatConfigRules

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 508 · function

```
void ApplyAndroidCompatConfigRules()
```

AST · строки 508–536

```
510 Объявляет — TArray<FString> AndroidCompatCVars;
511 Если (GConfig->GetArray(TEXT("AndroidCompatCVars"), TEXT("CVars"), AndroidCompatCVars, GEngineIni))
513   Объявляет — TSet<FString> AllowedCompatCVars(AndroidCompatCVars);
514   Перебор — for (const TTuple<FString, FString>& Pair : FPlatformMisc::GetConfigRuleVars())
516     Объявляет — const FString& Key = Pair.Key;
517     Объявляет — const FString& Value = Pair.Value;
518     Объявляет — static const TCHAR AndroidCompat[] = TEXT("AndroidCompat.");
519     Если (Key.StartsWith(AndroidCompat))
521       Объявляет — FString CVarName = Key.Mid(UE_ARRAY_COUNT(AndroidCompat)-1);
522       Если (AllowedCompatCVars.Contains(CVarName))
524         Объявляет — auto* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName);
525         Если (CVar)
529           Вызывает CVar->Set(*Value, ECVF_SetByHotfix)
530           Вызывает UE_LOGF(LogAndroid, Log, "Compat Setting %ls = %ls", *CVarName, *Value)
```

<a id="sym-1455558"></a>

## ShouldUseLoggingThread

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 538 · function

```
bool ShouldUseLoggingThread()
```

AST · строки 538–550

```
540 Объявляет — bool bAllowLoggingThread = false;
541 Вызывает GConfig->GetBool(FPlatformProperties::GetRuntimeSettingsClassName(), TEXT("bAllowLoggingThread"), bAllowLoggingThread, GEngineIni)
543 Объявляет — const FString* ConfigRulesOverride = FPlatformMisc::GetConfigRulesVariable(TEXT("AllowLoggingThread"));
544 Если (ConfigRulesOverride)
546   Записывает в bAllowLoggingThread значение ConfigRulesOverride->Equals("true", ESearchCase::IgnoreCase)
549 Возвращает bAllowLoggingThread
```

<a id="sym-1455559"></a>

## AndroidMain

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 553 · prototype

```
int32 AndroidMain(struct android_app * state)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455561)

Комментарий исходника

```
Main function called from the android entry point
```

<a id="sym-1455560"></a>

## AndroidMain

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 556 · function

```
void * AndroidMain(void * param)
```

AST · строки 556–569

```
558 Объявляет — struct android_app* state = (struct android_app*)param;
559 Объявляет — FTaskTagScope Scope(ETaskTag::EGameThread);
561 Если (GGameThreadId == 0)
563   Записывает в GGameThreadId значение FPlatformTLS::GetCurrentThreadId()
564   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("AndroidMain set current GGameThreadId=%d"), GGameThreadId)
567 Вызывает AndroidMain(state)
568 Возвращает nullptr
```

<a id="sym-1455561"></a>

## AndroidMain

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 572 · function

```
int32 AndroidMain(struct android_app * state)
```

AST с фрагментами · строки 572–832

```
574 Вызывает BootTimingPoint("AndroidMain")
576 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Entered AndroidMain()\n"))
579 Вызывает FAndroidApplication::GetJavaEnv()
580 Ветка препроцессора — #if !USE_ANDROID_STANDALONE
582   Вызывает ANativeActivity_setWindowFormat(state->activity, WINDOW_FORMAT_RGBA_8888)
585 Ветка препроцессора — #if !UE_BUILD_SHIPPING && USE_ANDROID_STANDALONE
586   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("ENABLE LogAndroid verbosity!\n"))
587   Вызывает UE_SET_LOG_VERBOSITY(LogAndroid, Log)
591 Объявляет — rlimit cur_fd_limit;
593 Объявляет — int result = getrlimit(RLIMIT_NOFILE, & cur_fd_limit);
597 Объявляет — rlimit new_limit = cur_fd_limit;
598 Записывает в new_limit.rlim_cur значение cur_fd_limit.rlim_max
599 Записывает в new_limit.rlim_max значение cur_fd_limit.rlim_max
600 Объявляет — int result = setrlimit(RLIMIT_NOFILE, &new_limit);
604 Объявляет — int result = getrlimit(RLIMIT_NOFILE, & cur_fd_limit);
613 Объявляет — void* Lib = dlopen("libandroid.so",0);
614 Если (Lib != NULL)
616   Записывает в GetAxes значение (GetAxesType)dlsym(Lib, "AMotionEvent_getAxisValue")
619 Если (GetAxes != NULL)
621   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Controller interface supported\n"))
623 Иначе
625   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Controller interface UNsupported\n"))
630 Объявляет — static const uint32 MAX_KEY_MAPPINGS(256);
631 Объявляет — uint32 KeyCodes[MAX_KEY_MAPPINGS];
632 Объявляет — uint32 NumKeyCodes = FPlatformInput::GetKeyMap(KeyCodes, nullptr, MAX_KEY_MAPPINGS);
634 Цикл — for (int i = 0; i < NumKeyCodes; ++i)
636   Вызывает MappedKeyCodes.Add(KeyCodes[i])
639 Объявляет — const int AlwaysAllowedKeyCodesCount = sizeof(AlwaysAllowedKeyCodesList) / sizeof(uint32);
640 Цикл — for (int i = 0; i < AlwaysAllowedKeyCodesCount; ++i)
642   Вызывает AlwaysAllowedKeyCodes.Add(AlwaysAllowedKeyCodesList[i])
645 Объявляет — const int ValidGamepadKeyCodeCount = sizeof(ValidGamepadKeyCodesList)/sizeof(uint32);
646 Цикл — for (int i = 0; i < ValidGamepadKeyCodeCount; ++i)
648   Вызывает ValidGamepadKeyCodes.Add(ValidGamepadKeyCodesList[i])
651 Вызывает FAndroidPlatformStackWalk::InitStackWalking()
652 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT(" wait for java activity onCreate to finish, GResumeMainInit=%d"), GResumeMainInit)
656 Вызывает SCOPED_BOOT_TIMING("Wait for GResumeMainInit")
657 Цикл с условием — while (!GResumeMainInit)
659   Вызывает FPlatformProcess::Sleep(0.01f)
660   Вызывает FPlatformMisc::MemoryBarrier()
666 Вызывает InitCommandLine()
667 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Final commandline: %s (len %i)\n"), FCommandLine::Get(), FCString::Strlen(FCommandLine::Get()))
668 Объявляет — const TCHAR* CmdLine = FCommandLine::Get();
670 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
672   Если (FParse::Param(FCommandLine::Get(), TEXT("waitforattach")) || FParse::Param(FCommandLine::Get(), TEXT("WaitForDebugger")))
674     Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Waiting for debugger to attach...\n"))
675     Цикл с условием — while (!FPlatformMisc::IsDebuggerPresent())
675       Операция — ;
676     Вызывает UE_DEBUG_BREAK()
680 Записывает в EventHandlerEvent значение FPlatformProcess::GetSynchEventFromPool(false)
681 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Created sync event\n"))
682 Вызывает FAppEventManager::GetInstance()->SetEventHandlerEvent(EventHandlerEvent)
685 Записывает в GEventHandlerInitialized значение true
691 Вызывает IPlatformFile::GetPlatformPhysical().Initialize(nullptr, FCommandLine::Get())
693 Если (!FAndroidMisc::UseNewWindowBehavior())
695   Вызывает SCOPED_BOOT_TIMING("Wait for GAndroidWindowLock.Lock()")
701   Вызывает UE_LOGF(LogAndroid, Log, "PreInit android HW window lock. bAppIsActive_EventThread=%d", bAppIsActive_EventThread)
702   Вызывает GAndroidWindowLock.Lock()
704 Иначе
706   Вызывает UE_LOGF(LogAndroid, Log, "PreInit android using new window behavior. bAppIsActive_EventThread=%d", bAppIsActive_EventThread)
709 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("After GAndroidWindowLock in AndroidMain"))
711 Объявляет — FDelegateHandle ConfigReadyHandle = FCoreDelegates::TSConfigReadyForUse().AddStatic(&ApplyAndroidCompatConfigRules);
714 Объявляет — int32 PreInitResult = GEngineLoop.PreInit(0, NULL, FCommandLine::Get());
716 Вызывает FCoreDelegates::TSConfigReadyForUse().Remove(ConfigReadyHandle)
718 Если (PreInitResult != 0)
720   Вызывает checkf(false, TEXT("Engine Preinit Failed"))
721   Возвращает PreInitResult
725 Если (GAndroidEnableNativeResizeEvent)
727   Записывает в state->activity->callbacks->onNativeWindowResized значение OnNativeWindowResized
732 Вызывает SCOPED_BOOT_TIMING("InitHMDs")
733 Вызывает InitHMDs()
736 Вызывает UE_LOGF(LogAndroid, Display, "Passed PreInit()")
738 Если (!ShouldUseLoggingThread())
740   Вызывает GLog->SetCurrentThreadAsPrimaryThread()
743 Объявляет — int32 ErrorLevel = PreInitResult;
745 Вызывает FAppEventManager::GetInstance()->SetEmptyQueueHandlerEvent(FPlatformProcess::GetSynchEventFromPool(false))
747 Записывает в ErrorLevel значение GEngineLoop.Init()
749 Записывает в bDidCompleteEngineInit значение true
751 Вызывает UE_LOGF(LogAndroid, Log, "Passed GEngineLoop.Init()")
752 Объявляет — double EngineInitializationTime = FPlatformTime::Seconds() - GStartTime;
753 Вызывает UE_LOGF(LogLoad, Log, "(Engine Initialization) Total time: %.2f seconds", EngineInitializationTime)
754 Вызывает ACCUM_LOADTIME(TEXT("EngineInitialization"), EngineInitializationTime)
756 Вызывает AndroidThunkCpp_DismissSplashScreen()
758 Ветка препроцессора — #if !UE_BUILD_SHIPPING
759   Если (FParse::Param(FCommandLine::Get(), TEXT("Messaging")))
762     Вызывает FModuleManager::LoadModuleChecked<IMessagingModule>("Messaging")
763     Объявляет — TSharedPtr<ISessionService> SessionService = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices").GetSessionService();
764     Вызывает SessionService->Start()
767     Вызывает FModuleManager::Get().LoadModule("FunctionalTesting")
771 Вызывает FAndroidStats::Init()
773 Вызывает BootTimingPoint("Tick loop starting")
774 Вызывает DumpBootTiming()
777 Цикл с условием — while (!IsEngineExitRequested())
779   Вызывает FAndroidStats::UpdateAndroidStats()
781   Вызывает FAppEventManager::GetInstance()->Tick()
782   Фрагмент с неоднозначным синтаксисом — if (!FAppEventManager::GetInstance()->IsGamePaused()
783   Ветка препроцессора — #if USE_ANDROID_STANDALONE
786   Фрагмент с неоднозначным синтаксисом — )
788   Вызывает GEngineLoop.Tick()
790   Операция — else { // use less CPU when paused FPlatformProcess::Sleep(0.10f)
802 Ветка препроцессора — #if !UE_BUILD_SHIPPING
804   Если (GShowConsoleWindowNextTick)
806     Записывает в GShowConsoleWindowNextTick значение false
807     Вызывает AndroidThunkCpp_ShowConsoleWindow()
```

<a id="sym-1455562"></a>

## FChoreographer::SetupChoreographer

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 854 · function

```
void FChoreographer::SetupChoreographer()
```

AST · строки 854–888

```
856 Объявляет — FScopeLock Lock(&ChoreographerSetupLock);
858 Если (!AChoreographer_getInstance_)
860   Объявляет — void* lib = dlopen("libandroid.so", RTLD_NOW | RTLD_LOCAL);
861   Если (lib != nullptr)
864     Записывает в AChoreographer_getInstance_ значение reinterpret_cast<func_AChoreographer_getInstance>( dlsym(lib, "AChoreographer_getInstance"))
867     Записывает в AChoreographer_postFrameCallback_ значение reinterpret_cast<func_AChoreographer_postFrameCallback>( dlsym(lib, "AChoreographer_postFrameCallback"))
870     Записывает в AChoreographer_postFrameCallbackDelayed_ значение reinterpret_cast<func_AChoreographer_postFrameCallbackDelayed>( dlsym(lib, "AChoreographer_postFrameCallbackDelayed"))
875   Если (!AChoreographer_getInstance_ || !AChoreographer_postFrameCallback_ || !AChoreographer_postFrameCallbackDelayed_)
877     Вызывает UE_LOGF(LogAndroid, Warning, "Failed to set up Choreographer")
878     Записывает в AChoreographer_getInstance_ значение nullptr
879     Записывает в AChoreographer_postFrameCallback_ значение nullptr
880     Записывает в AChoreographer_postFrameCallbackDelayed_ значение nullptr
882   Иначе
884     Вызывает SetCallback(0)
885     Вызывает UE_LOGF(LogAndroid, Display, "Choreographer set up.")
```

<a id="sym-1455563"></a>

## FChoreographer::SetupCallback

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 889 · function

```
void FChoreographer::SetupCallback(TFunction<int64 (int64)> InCallback)
```

AST · строки 889–894

```
891 Вызывает check(IsAvailable())
892 Объявляет — FScopeLock Lock(&ChoreographerSetupLock);
893 Записывает в Callback значение InCallback
```

<a id="sym-1455564"></a>

## FChoreographer::SetCallback

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 896 · prototype

```
void FChoreographer::SetCallback(int64 Delay)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455570)

<a id="sym-1455565"></a>

## FChoreographer::DoCallback

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 897 · function

```
void FChoreographer::DoCallback(long frameTimeNanos)
```

AST · строки 897–911

```
902 Объявляет — int64 NextDelay = -1;
904 Объявляет — FScopeLock Lock(&ChoreographerSetupLock);
905 Если (Callback)
907   Записывает в NextDelay значение Callback(frameTimeNanos)
910 Вызывает SetCallback((NextDelay >= 0) ? NextDelay : 0)
```

<a id="sym-1455566"></a>

## FChoreographer::IsAvailable

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 912 · function

```
bool FChoreographer::IsAvailable()
```

AST · строки 912–915

```
914 Возвращает !!AChoreographer_getInstance_
```

<a id="sym-1455567"></a>

## ChoreographerIsAvailable

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 919 · function

```
bool ChoreographerIsAvailable()
```

Возвращает результат TheChoreographer.IsAvailable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–922

```
921 Возвращает TheChoreographer.IsAvailable()
```

<a id="sym-1455568"></a>

## StartChoreographer

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 924 · function

```
void StartChoreographer(TFunction<int64 (int64)> Callback)
```

AST · строки 924–928

```
926 Вызывает check(ChoreographerIsAvailable())
927 Вызывает TheChoreographer.SetupCallback(Callback)
```

<a id="sym-1455569"></a>

## choreographer_callback

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 931 · function

```
void choreographer_callback(long frameTimeNanos,void * data)
```

Передаёт управление TheChoreographer.DoCallback с аргументами frameTimeNanos. Сам вызов записан как отдельная инструкция.

AST · строки 931–934

```
933 Вызывает TheChoreographer.DoCallback(frameTimeNanos)
```

<a id="sym-1455570"></a>

## FChoreographer::SetCallback

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 936 · function

```
void FChoreographer::SetCallback(int64 Delay)
```

AST · строки 936–943

```
938 Вызывает check(IsAvailable())
939 Вызывает check(Delay >= 0)
940 Объявляет — AChoreographer* choreographer = AChoreographer_getInstance_();
941 Вызывает UE_CLOGF(!choreographer, LogAndroid, Fatal, "Choreographer was null (wrong thread?).")
942 Вызывает AChoreographer_postFrameCallbackDelayed_(choreographer, choreographer_callback, nullptr, Delay / 1000000)
```

<a id="sym-1455571"></a>

## IsInAndroidEventThread

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 945 · function

```
bool IsInAndroidEventThread()
```

AST · строки 945–952

```
950 Вызывает check(EventThreadID != 0)
951 Возвращает EventThreadID == FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-1455572"></a>

## AndroidEventThreadWorker

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 954 · function

```
void * AndroidEventThreadWorker(void * param)
```

AST · строки 954–1012

```
956 Вызывает FTaskTagScope::SwapTag(ETaskTag::EEventThread)
957 Вызывает pthread_setname_np(pthread_self(), "EventWorker")
958 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("AndroidEventThreadWorker(begin), GGameThreadId=%d, EventThreadID=%d, FPlatformTLS::GetCurrentThreadId()=%d"), GGameThreadId, EventThreadID, FPlatformTLS::GetCurrentThreadId())
960 Записывает в EventThreadID значение FPlatformTLS::GetCurrentThreadId()
961 Вызывает FAndroidMisc::RegisterThreadName("EventWorker", EventThreadID)
963 Объявляет — struct android_app* state = (struct android_app*)param;
965 Вызывает FPlatformProcess::SetThreadAffinityMask(FPlatformAffinity::GetMainGameMask())
967 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Entering event processing thread engine entry point"))
968 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("AndroidEventThreadWorker(started), EventThreadID=%d"), EventThreadID)
970 Объявляет — ALooper* looper = ALooper_prepare(ALOOPER_PREPARE_ALLOW_NON_CALLBACKS);
971 Вызывает ALooper_addFd(looper, state->msgread, LOOPER_ID_MAIN, ALOOPER_EVENT_INPUT, NULL, &state->cmdPollSource)
973 Записывает в state->looper значение looper
975 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Prepared looper for event thread"))
978 Записывает в state->onAppCmd значение OnAppCommandCB
979 Записывает в state->onInputEvent значение HandleInputCB
981 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Passed callback initialization"))
982 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Passed sensor initialization"))
984 Вызывает TheChoreographer.SetupChoreographer()
986 Если (!FAndroidMisc::UseNewWindowBehavior())
989   Вызывает UE_LOGF(LogAndroid, Log, "AndroidEventThreadWorker, Initial HW window lock.")
990   Вызывает GAndroidWindowLock.Lock()
993 Вызывает DEVELOPER_LOG_COMMANDCB_CASE(AndroidEventThreadWorker_BeforeWhile)
997 Цикл с условием — while (!IsEngineExitRequested())
999   Вызывает AndroidProcessEvents(state)
1001 Вызывает DEVELOPER_LOG_COMMANDCB_CASE(AndroidEventThreadWorker_AfterWhile)
1003 Если (!FAndroidMisc::UseNewWindowBehavior())
1005   Вызывает GAndroidWindowLock.Unlock()
1008 Вызывает UE_LOGF(LogAndroid, Log, "AndroidEventThreadWorker->Exiting")
1009 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Exiting AndroidEventThreadWorker"))
1011 Возвращает NULL
```

<a id="sym-1455573"></a>

## AndroidProcessEvents

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1015 · function

```
void AndroidProcessEvents(struct android_app * State)
```

AST · строки 1015–1024

```
1017 Объявляет — struct android_poll_source* Source = nullptr;
1018 Объявляет — int32 Result = ALooper_pollOnce(-1, nullptr, nullptr, (void**)&Source);
1020 Если (Result != ALOOPER_POLL_ERROR && Source != nullptr)
1022   Вызывает Source->process(State, Source)
```

<a id="sym-1455574"></a>

## android_main

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1026 · function

```
void android_main(struct android_app * state)
```

AST · строки 1026–1055

```
1028 Объявляет — FTaskTagScope Scope(ETaskTag::EGameThread);
1030 Записывает в GGameThreadId значение FPlatformTLS::GetCurrentThreadId()
1032 Вызывает BootTimingPoint("android_main")
1033 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Entering native app glue main function, GGameThreadId=%d"), GGameThreadId)
1035 Записывает в GNativeAndroidApp значение state
1036 Вызывает check(GNativeAndroidApp)
1037 Ветка препроцессора — #if USE_ANDROID_STANDALONE
1038   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("android_main : USE_ANDROID_STANDALONE is defined and enabled"))
1041 Объявляет — pthread_attr_t otherAttr;
1042 Вызывает pthread_attr_init(&otherAttr)
1043 Вызывает pthread_attr_setdetachstate(&otherAttr, PTHREAD_CREATE_DETACHED)
1044 Вызывает pthread_create(&G_AndroidEventThread, &otherAttr, AndroidEventThreadWorker, state)
1046 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Created event thread"))
1049 Ветка препроцессора — #if PLATFORM_ANDROID_NDK_VERSION < 150000
1050   Вызывает app_dummy()
1054 Вызывает AndroidMain(state)
```

<a id="sym-1455575"></a>

## android_main

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1057 · function

```
void * android_main(void * param)
```

AST · строки 1057–1062

```
1059 Объявляет — struct android_app* state = (struct android_app*)param;
1060 Вызывает android_main(state)
1061 Возвращает nullptr
```

<a id="sym-1455576"></a>

## TryIgnoreClick

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1066 · function

```
bool TryIgnoreClick(AInputEvent * event,size_t actionPointer)
```

AST · строки 1066–1078

```
1068 Объявляет — int pointerId = AMotionEvent_getPointerId(event, actionPointer);
1069 Объявляет — int32 x = AMotionEvent_getX(event, actionPointer);
1070 Объявляет — int32 y = AMotionEvent_getY(event, actionPointer);
1073 Если (AndroidThunkCpp_VirtualInputIgnoreClick(x, y))
1075   Возвращает true
1077 Возвращает false
```

<a id="sym-1455577"></a>

## HandleInputCB

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1081 · function

```
int32_t HandleInputCB(struct android_app * app,AInputEvent * event)
```

AST · строки 1081–1446

```
1085 Вызывает check(IsInAndroidEventThread())
1087 Объявляет — int32 EventType = AInputEvent_getType(event);
1088 Объявляет — int32 EventSource = AInputEvent_getSource(event);
1090 Если ((EventSource & AINPUT_SOURCE_MOUSE) == AINPUT_SOURCE_MOUSE)
1092   Объявляет — static int32 previousButtonState = 0;
1094   Объявляет — const int32 device = AInputEvent_getDeviceId(event);
1095   Объявляет — const int32 action = AMotionEvent_getAction(event);
1096   Объявляет — const int32 actionType = action & AMOTION_EVENT_ACTION_MASK;
1097   Объявляет — int32 buttonState = AMotionEvent_getButtonState(event);
1099   Если (!GAndroidEnableMouse)
1101     Если (actionType == AMOTION_EVENT_ACTION_DOWN || actionType == AMOTION_EVENT_ACTION_UP)
1103       Объявляет — const bool bDown = (actionType == AMOTION_EVENT_ACTION_DOWN);
1104       Если (!bDown)
1106         Записывает в buttonState значение previousButtonState
1108       Если (buttonState & AMOTION_EVENT_BUTTON_PRIMARY)
1110         Объявляет — const int32 ReplacementKeyEvent = FAndroidInputInterface::GetAlternateKeyEventForMouse(device, 0);
1111         Если (ReplacementKeyEvent != 0)
1113           Вызывает FAndroidInputInterface::JoystickButtonEvent(device, ReplacementKeyEvent, bDown)
1116       Если (buttonState & AMOTION_EVENT_BUTTON_SECONDARY)
1118         Объявляет — const int32 ReplacementKeyEvent = FAndroidInputInterface::GetAlternateKeyEventForMouse(device, 1);
1119         Если (ReplacementKeyEvent != 0)
1121           Вызывает FAndroidInputInterface::JoystickButtonEvent(device, ReplacementKeyEvent, bDown)
1124       Если (buttonState & AMOTION_EVENT_BUTTON_TERTIARY)
1126         Объявляет — const int32 ReplacementKeyEvent = FAndroidInputInterface::GetAlternateKeyEventForMouse(device, 2);
1127         Если (ReplacementKeyEvent != 0)
1129           Вызывает FAndroidInputInterface::JoystickButtonEvent(device, ReplacementKeyEvent, bDown)
1132       Записывает в previousButtonState значение buttonState
1134     Возвращает 1
1139   Если (actionType == AMOTION_EVENT_ACTION_DOWN || actionType == AMOTION_EVENT_ACTION_UP)
1141     Объявляет — const bool bDown = (actionType == AMOTION_EVENT_ACTION_DOWN);
1142     Если (!bDown)
1144       Записывает в buttonState значение previousButtonState
1146     Если (buttonState & AMOTION_EVENT_BUTTON_PRIMARY)
1149       Вызывает FAndroidInputInterface::MouseButtonEvent(device, 0, bDown)
1151     Если (buttonState & AMOTION_EVENT_BUTTON_SECONDARY)
1154       Вызывает FAndroidInputInterface::MouseButtonEvent(device, 1, bDown)
1156     Если (buttonState & AMOTION_EVENT_BUTTON_TERTIARY)
1159       Вызывает FAndroidInputInterface::MouseButtonEvent(device, 2, bDown)
1161     Записывает в previousButtonState значение buttonState
1162     Возвращает 1
1165   Если (actionType == AMOTION_EVENT_ACTION_SCROLL)
1167     Если (GetAxes)
1169       Объявляет — float WheelDelta = GetAxes(event, AMOTION_EVENT_AXIS_VSCROLL, 0);
1171       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mouse scroll: %f"), WheelDelta)
1172       Вызывает FAndroidInputInterface::MouseWheelEvent(device, WheelDelta)
1174     Возвращает 1
1177   Если (GetAxes && (actionType == AMOTION_EVENT_ACTION_MOVE || actionType == AMOTION_EVENT_ACTION_HOVER_MOVE))
1179     Объявляет — float XAbsolute = GetAxes(event, AMOTION_EVENT_AXIS_X, 0);
1180     Объявляет — float YAbsolute = GetAxes(event, AMOTION_EVENT_AXIS_Y, 0);
1181     Объявляет — float XRelative = GetAxes(event, AMOTION_EVENT_AXIS_RELATIVE_X, 0);
1182     Объявляет — float YRelative = GetAxes(event, AMOTION_EVENT_AXIS_RELATIVE_Y, 0);
1184     Если (XRelative != 0.0f || YRelative != 0.0f)
1186       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Mouse absolute: (%f, %f), relative (%f, %f)"), XAbsolute, YAbsolute, XRelative, YRelative)
1187       Вызывает FAndroidInputInterface::MouseMoveEvent(device, XAbsolute, YAbsolute, XRelative, YRelative)
1191   Возвращает 1
1194 Если (EventType == AINPUT_EVENT_TYPE_MOTION)
1196   Объявляет — int action = AMotionEvent_getAction(event);
1197   Объявляет — int actionType = action & AMOTION_EVENT_ACTION_MASK;
1198   Объявляет — size_t actionPointer = (size_t)((action & AMOTION_EVENT_ACTION_POINTER_INDEX_MASK) >> AMOTION_EVENT_ACTION_POINTER_INDEX_SHIFT);
1199   Объявляет — bool isActionTargeted = (actionType == AMOTION_EVENT_ACTION_POINTER_DOWN || actionType == AMOTION_EVENT_ACTION_POINTER_UP);
1200   Объявляет — int32 device = AInputEvent_getDeviceId(event);
1203   Если (((EventSource & AINPUT_SOURCE_CLASS_JOYSTICK) == AINPUT_SOURCE_CLASS_JOYSTICK) && (GetAxes != NULL) && (actionType == AMOTION_EVENT_ACTION_MOVE))
1207     Объявляет — const int axisCount = sizeof(AxisList)/sizeof(int32_t);
1210     Цикл — for (int axis = 0; axis < axisCount; axis++)
1212       Объявляет — float val = GetAxes( event, AxisList[axis], 0);
1213       Вызывает FAndroidInputInterface::JoystickAxisEvent(device, AxisList[axis], val)
1219     Объявляет — float ltrigger = GetAxes(event, AMOTION_EVENT_AXIS_LTRIGGER, 0);
1220     Объявляет — float rtrigger = GetAxes(event, AMOTION_EVENT_AXIS_RTRIGGER, 0);
1221     Объявляет — float brake = GetAxes(event, AMOTION_EVENT_AXIS_BRAKE, 0);
1222     Объявляет — float gas = GetAxes(event, AMOTION_EVENT_AXIS_GAS, 0);
1223     Вызывает FAndroidInputInterface::JoystickAxisEvent(device, AMOTION_EVENT_AXIS_LTRIGGER, ltrigger > brake ? ltrigger : brake)
1224     Вызывает FAndroidInputInterface::JoystickAxisEvent(device, AMOTION_EVENT_AXIS_RTRIGGER, rtrigger > gas ? rtrigger : gas)
1226     Возвращает 1
1228   Иначе
1230     Объявляет — TArray<TouchInput> TouchesArray;
1232     Объявляет — TouchType type = TouchEnded;
1234     Выбор ветви — switch (actionType)
1236       Ветка AMOTION_EVENT_ACTION_DOWN
1237       Ветка AMOTION_EVENT_ACTION_POINTER_DOWN
1238         Записывает в type значение TouchBegan
1239         Выходит из ближайшего цикла или switch — break;
1240       Ветка AMOTION_EVENT_ACTION_MOVE
1241         Записывает в type значение TouchMoved
1242         Выходит из ближайшего цикла или switch — break;
1243       Ветка AMOTION_EVENT_ACTION_UP
1244       Ветка AMOTION_EVENT_ACTION_POINTER_UP
1245       Ветка AMOTION_EVENT_ACTION_CANCEL
1246       Ветка AMOTION_EVENT_ACTION_OUTSIDE
1247         Записывает в type значение TouchEnded
1248         Выходит из ближайшего цикла или switch — break;
1249       Ветка AMOTION_EVENT_ACTION_SCROLL
1250       Ветка AMOTION_EVENT_ACTION_HOVER_ENTER
1251       Ветка AMOTION_EVENT_ACTION_HOVER_MOVE
1252       Ветка AMOTION_EVENT_ACTION_HOVER_EXIT
1253         Возвращает 0
1254       Ветка default
1255         Вызывает UE_LOGF(LogAndroid, Verbose, "Unknown AMOTION_EVENT %d ignored", actionType)
1256         Возвращает 0
1259     Объявляет — size_t pointerCount = AMotionEvent_getPointerCount(event);
1261     Если (pointerCount == 0)
1263       Возвращает 1
1266     Объявляет — ANativeWindow* Window = (ANativeWindow*)FAndroidWindow::GetHardwareWindow_EventThread();
1267     Если (!Window)
1269       Возвращает 0
1272     Объявляет — int32_t Width = 0;
1273     Объявляет — int32_t Height = 0;
1275     Если (Window)
1278       Вызывает FAndroidWindow::CalculateSurfaceSize(Width, Height, true)
1282     Если (!GAndroidGPUInfoReady)
1284       Возвращает 1
1286     Объявляет — FPlatformRect ScreenRect = FAndroidWindow::GetScreenRect(true);
1288     Если (AndroidThunkCpp_IsVirtualKeyboardShown() && (type == TouchBegan || type == TouchMoved))
1291       Если (TryIgnoreClick(event, actionPointer))
1293         Возвращает 0
1296     Иначе
1296       Если ((AndroidThunkCpp_IsWebViewShown() || AndroidThunkCpp_HasExtraIgnoreView()) && (type == TouchBegan || type == TouchMoved || type == TouchEnded))
1299         Если (TryIgnoreClick(event, actionPointer) && ((EventSource & 0x80) != 0x80))
1301           Вызывает UE_LOGF(LogAndroid, Verbose, "Received touch event %d - Ignored", type)
1302           Возвращает 0
1304         Вызывает UE_LOGF(LogAndroid, Verbose, "Received touch event %d", type)
1306     Если (isActionTargeted)
1308       Если (actionPointer < 0 || pointerCount < (int)actionPointer)
1310         Возвращает 1
1313       Объявляет — int pointerId = AMotionEvent_getPointerId(event, actionPointer);
1314       Объявляет — float x = FMath::Min<float>(AMotionEvent_getX(event, actionPointer) / Width, 1.f);
1315       Обновляет x операцией *= с (ScreenRect.Right - 1)
1316       Объявляет — float y = FMath::Min<float>(AMotionEvent_getY(event, actionPointer) / Height, 1.f);
1317       Обновляет y операцией *= с (ScreenRect.Bottom - 1)
1319       Вызывает UE_LOGF(LogAndroid, Verbose, "Received targeted motion event from pointer %zu (id %d) action %d: (%.2f, %.2f)", actionPointer, pointerId, action, x, y)
1321       Объявляет — TouchInput TouchMessage;
1322       Записывает в TouchMessage.DeviceId значение device
1323       Записывает в TouchMessage.Handle значение pointerId
1324       Записывает в TouchMessage.Type значение type
1325       Записывает в TouchMessage.Position значение FVector2D(x, y)
1326       Записывает в TouchMessage.LastPosition значение FVector2D(x, y)
1327       Вызывает TouchesArray.Add(TouchMessage)
1329     Иначе
1331       Цикл — for (size_t i = 0; i < pointerCount; ++i)
1333         Объявляет — int pointerId = AMotionEvent_getPointerId(event, i);
1335         Объявляет — float x = FMath::Min<float>(AMotionEvent_getX(event, i) / Width, 1.f);
1336         Обновляет x операцией *= с (ScreenRect.Right - 1)
1337         Объявляет — float y = FMath::Min<float>(AMotionEvent_getY(event, i) / Height, 1.f);
1338         Обновляет y операцией *= с (ScreenRect.Bottom - 1)
1340         Вызывает UE_LOGF(LogAndroid, Verbose, "Received motion event from index %zu (id %d) action %d: (%.2f, %.2f)", i, pointerId, action, x, y)
1342         Объявляет — TouchInput TouchMessage;
1343         Записывает в TouchMessage.DeviceId значение device
1344         Записывает в TouchMessage.Handle значение pointerId
1345         Записывает в TouchMessage.Type значение type
1346         Записывает в TouchMessage.Position значение FVector2D(x, y)
1347         Записывает в TouchMessage.LastPosition значение FVector2D(x, y)
1348         Вызывает TouchesArray.Add(TouchMessage)
1352     Вызывает FAndroidInputInterface::QueueTouchInput(TouchesArray)
1354     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1355       Если ((pointerCount >= 4) && (type == TouchBegan))
1357         Объявляет — bool bShowConsole = true;
1358         Вызывает GConfig->GetBool(TEXT("/Script/Engine.InputSettings"), TEXT("bShowConsoleOnFourFingerTap"), bShowConsole, GInputIni)
1360         Если (bShowConsole)
1362           Записывает в GShowConsoleWindowNextTick значение true
1363           Записывает в GDebugConsoleOpen значение true
1369   Возвращает 0
1372 Если (EventType == AINPUT_EVENT_TYPE_KEY)
1374   Объявляет — int keyCode = AKeyEvent_getKeyCode(event);
1375   Объявляет — int keyFlags = AKeyEvent_getFlags(event);
1376   Объявляет — bool bSoftKey = (keyFlags & AKEY_EVENT_FLAG_SOFT_KEYBOARD) != 0;
1378   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Received keycode: %d, softkey: %d"), keyCode, bSoftKey ? 1 : 0)
1381   Объявляет — int32 device = -1;
1382   Если ((((EventSource & AINPUT_SOURCE_JOYSTICK) == AINPUT_SOURCE_JOYSTICK) && (GetAxes != NULL)) || ((EventSource & AINPUT_SOURCE_GAMEPAD) == AINPUT_SOURCE_GAMEPAD) || ((EventSource & AINPUT_SOURCE_DPAD) == AINPUT_SOURCE_DPAD))
1386     Записывает в device значение AInputEvent_getDeviceId(event)
1390   Если (device >= 0 && ValidGamepadKeyCodes.Contains(keyCode))
1392     Объявляет — bool down = AKeyEvent_getAction(event) != AKEY_EVENT_ACTION_UP;
1393     Вызывает FAndroidInputInterface::JoystickButtonEvent(device, keyCode, down)
1394     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Received gamepad button: %d"), keyCode)
1396   Иначе
1398     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Received key event: %d"), keyCode)
1401     Если (!MappedKeyCodes.Contains(keyCode))
1403       Возвращает 0
1407     Если (AndroidThunkCpp_IsVirtualKeyboardShown())
1409       Возвращает 0
1412     Если (bSoftKey || (GAndroidEnableHardwareKeyboard && !AndroidThunkCpp_IsVirtualKeyboardShown()) || AlwaysAllowedKeyCodes.Contains(keyCode))
1416       Объявляет — FDeferredAndroidMessage Message;
1418       Записывает в Message.messageType значение AKeyEvent_getAction(event) == AKEY_EVENT_ACTION_UP ? MessageType_KeyUp : MessageType_KeyDown
1419       Записывает в Message.KeyEventData.unichar значение keyCode
1420       Записывает в Message.KeyEventData.keyId значение keyCode
1421       Записывает в Message.KeyEventData.modifier значение AKeyEvent_getMetaState(event)
1422       Записывает в Message.KeyEventData.isRepeat значение AKeyEvent_getAction(event) == AKEY_EVENT_ACTION_MULTIPLE
1423       Вызывает FAndroidInputInterface::DeferMessage(Message)
1427     Если (keyCode == AKEYCODE_VOLUME_UP || keyCode == AKEYCODE_VOLUME_DOWN)
1429       Если (FPlatformMisc::GetVolumeButtonsHandledBySystem())
1431         Возвращает 0
1436     Если (keyCode == AKEYCODE_BACK && GAllowJavaBackButtonEvent)
1438       Возвращает 0
1442   Возвращает 1
1445 Возвращает 0
```

<a id="sym-1455578"></a>

## IsStartupMoviePlaying

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1448 · function

```
bool IsStartupMoviePlaying()
```

AST · строки 1448–1451

```
1450 Возвращает GEngine && GEngine->IsInitialized() && GetMoviePlayer() && GetMoviePlayer()->IsStartupMoviePlaying()
```

<a id="sym-1455579"></a>

## IsPreLoadScreenPlaying

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1453 · function

```
bool IsPreLoadScreenPlaying()
```

AST · строки 1453–1457

```
1455 Возвращает IsStartupMoviePlaying() || (FPreLoadScreenManager::Get() && (FPreLoadScreenManager::Get()->HasValidActivePreLoadScreen()))
```

<a id="sym-1455580"></a>

## FAppEventData::FAppEventData

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1459 · function

```
FAppEventData::FAppEventData(ANativeWindow * WindowIn)
```

AST · строки 1459–1490

```
1461 Если (WindowIn == nullptr)
1463   Вызывает UE_LOGF(LogAndroid, Log, "FAppEventData was passed a NULL WindowsIn pointer.")
1464   Завершает вызов без значения
1468 Если (GAndroidWindowOverride != nullptr )
1470   Записывает в GSurfaceViewWidth значение WindowWidth = ANativeWindow_getWidth((ANativeWindow*)GAndroidWindowOverride)
1471   Записывает в GSurfaceViewHeight значение WindowHeight = ANativeWindow_getHeight((ANativeWindow*)GAndroidWindowOverride)
1473 Иначе
1475   Записывает в GSurfaceViewWidth значение WindowWidth = ANativeWindow_getWidth(WindowIn)
1476   Записывает в GSurfaceViewHeight значение WindowHeight = ANativeWindow_getHeight(WindowIn)
1479 Если (WindowWidth <= 0)
1481   Вызывает UE_LOGF(LogAndroid, Log, "FAppEventData was passed a window with ZERO Height.")
1482   Записывает в WindowWidth значение 1
1484 Если (WindowHeight <= 0)
1486   Вызывает UE_LOGF(LogAndroid, Log, "FAppEventData was passed a window with ZERO Height.")
1487   Записывает в WindowHeight значение 1
```

<a id="sym-1455581"></a>

## ActivateApp_EventThread

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1492 · function

```
void ActivateApp_EventThread()
```

AST · строки 1492–1538

```
1494 Вызывает DEVELOPER_LOG_COMMANDCB_CASE(ActivateApp_EventThread)
1495 Если (bAppIsActive_EventThread)
1497   Завершает вызов без значения
1500 Если (!FAndroidMisc::UseNewWindowBehavior())
1503   Вызывает UE_LOGF(LogAndroid, Log, "event thread, activate app, unlocking HW window")
1504   Вызывает GAndroidWindowLock.Unlock()
1508 Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_APP_ACTIVATED)
1510 Записывает в bAppIsActive_EventThread значение true
1511 Вызывает FAppEventManager::GetInstance()->SetAppIsActive(bAppIsActive_EventThread)
1513 Вызывает UE::GC::Private::SetSkipDestroy(false)
1514 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("event thread, activate app, UNLOCKED HW window lock. bReadyToProcessEvents=%d, bAppIsActive_EventThread=%d"), bReadyToProcessEvents, bAppIsActive_EventThread)
1515 Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_RUN_CALLBACK, FAppEventData([]() { UE_LOGF(LogAndroid, Log, "performing app foregrounding callback."); FCoreDelegates::ApplicationHasEnteredForegroundDelegate.Broadcast(); FCoreDelegates::ApplicationHasReactivatedDelegate.Broadcast(); FAppEventManager::GetInstance()->ResumeAudio(); }))
1523 Если (EventHandlerEvent)
1526   Вызывает EventHandlerEvent->Trigger()
1529 Если (FThreadHeartBeat* ThreadHeartBeat = FThreadHeartBeat::GetNoInit())
1531   Вызывает ThreadHeartBeat->ResumeHeartBeat(true)
1534 Вызывает FPreLoadScreenManager::EnableRendering(true)
1536 Объявляет — extern void AndroidThunkCpp_ShowHiddenAlertDialog();
1537 Вызывает AndroidThunkCpp_ShowHiddenAlertDialog()
```

<a id="sym-1455582"></a>

## ActivateApp_EventThread::__anon3d68c2690202

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1516 · function

```
ActivateApp_EventThread::__anon3d68c2690202()
```

Лямбда AST · строки 1516–1521

```
1515 Захват лямбды — []
1517 Вызывает UE_LOGF(LogAndroid, Log, "performing app foregrounding callback.")
1518 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.Broadcast()
1519 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.Broadcast()
1520 Вызывает FAppEventManager::GetInstance()->ResumeAudio()
```

<a id="sym-1455583"></a>

## BlockRendering

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1540 · prototype

```
void BlockRendering()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1664](symbols-1456.md#sym-1455586)

<a id="sym-1455584"></a>

## OnNewWindow_EventThread

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1543 · function

```
void OnNewWindow_EventThread(ANativeWindow * NewNativeWindow,ANativeWindow * OldNativeWindow)
```

AST · строки 1543–1565

```
1546 Вызывает UE_LOGF(LogAndroid, Log, "event thread, new window")
1548 Объявляет — TOptional<FAndroidWindow::FNativeAccessor> WindowAccessor = FAndroidWindowManager::Get().FindFromANativeWindow(true, true, OldNativeWindow);
1549 Если (WindowAccessor.IsSet())
1552   Вызывает WindowAccessor->SetANativeWindow(NewNativeWindow)
1554   Объявляет — const auto& OnReinitWindowCallback = UE::FAndroidPlatformDynamicRHI::GetRHIOnReInitWindowCallback();
1555   Если (OnReinitWindowCallback)
1557     Вызывает OnReinitWindowCallback(MoveTemp(WindowAccessor))
1560 Иначе
1563   Вызывает FAndroidWindowManager::GetPendingWindowAccessor().SetANativeWindow(NewNativeWindow)
```

<a id="sym-1455585"></a>

## OnLostWindow_EventThread

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1568 · function

```
void OnLostWindow_EventThread(ANativeWindow * OutgoingWindow)
```

AST · строки 1568–1585

```
1570 Объявляет — TOptional<FAndroidWindow::FNativeAccessor> WindowAccessor = FAndroidWindowManager::Get().FindFromANativeWindow(true, false, OutgoingWindow);
1571 Если (WindowAccessor.IsSet())
1573   Вызывает WindowAccessor->SetANativeWindow(nullptr)
1575   Объявляет — const auto& OnReleaseWindowCallback = UE::FAndroidPlatformDynamicRHI::GetRHIOnReleaseWindowCallback();
1576   Если (OnReleaseWindowCallback)
1578     Вызывает OnReleaseWindowCallback(MoveTemp(WindowAccessor))
1581 Иначе
1583   Вызывает FAndroidWindowManager::GetPendingWindowAccessor().SetANativeWindow(nullptr)
```

<a id="sym-1455586"></a>

## SuspendApp_EventThread

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1588 · function

```
void SuspendApp_EventThread()
```

AST · строки 1588–1672

```
1590 Вызывает DEVELOPER_LOG_COMMANDCB_CASE(SuspendApp_EventThread)
1591 Если (!bAppIsActive_EventThread)
1593   Вызывает UE_LOGF(LogAndroid, Warning, "SuspendApp_EventThread -> event thread, suspending app, bAppIsActive_EventThread is false so early return!")
1594   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("SuspendApp_EventThread -> UNEXPECTED: event thread, SuspendApp_EventThread called but aborted, bReadyToProcessEvents=%d, bAppIsActive_EventThread=%d, bHasFocus=%d"), bReadyToProcessEvents, bAppIsActive_EventThread, bHasFocus)
1595   Завершает вызов без значения
1597 Записывает в bAppIsActive_EventThread значение false
1598 Вызывает FAppEventManager::GetInstance()->SetAppIsActive(bAppIsActive_EventThread)
1600 Вызывает UE::GC::Private::SetSkipDestroy(true)
1603 Если (!FAndroidMisc::UseNewWindowBehavior())
1605   Вызывает UE_LOGF(LogAndroid, Log, "SuspendApp_EventThread -> event thread, suspending app, acquiring HW window lock.")
1606   Вызывает GAndroidWindowLock.Lock()
1608 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("SuspendApp_EventThread -> event thread, suspending app, acquiring HW window lock. bReadyToProcessEvents=%d, bAppIsActive_EventThread=%d"), bReadyToProcessEvents, bAppIsActive_EventThread)
1610 Если (bReadyToProcessEvents == false)
1615   Вызывает UE_LOGF(LogAndroid, Warning, "SuspendApp_EventThread -> UNEXPECTED: event thread, app not yet ready.")
1616   Завершает вызов без значения
1619 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("SuspendApp_EventThread -> event thread, suspending app, ACQUIRED HW window lock. bReadyToProcessEvents=%d, bAppIsActive_EventThread=%d"), bReadyToProcessEvents, bAppIsActive_EventThread)
1621 Объявляет — TSharedPtr<FEvent, ESPMode::ThreadSafe> EMDoneTrigger = MakeShareable(FPlatformProcess::GetSynchEventFromPool(), [](FEvent* EventToDelete) { FPlatformProcess::ReturnSynchEventToPool(EventToDelete); });
1628 Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_RUN_CALLBACK, FAppEventData([EMDoneTrigger]() { UE_LOGF(LogAndroid, Log, "SuspendApp_EventThread -> performing app backgrounding callback. %p", EMDoneTrigger.Get()); FCoreDelegates::ApplicationWillDeactivateDelegate.Broadcast(); FCoreDelegates::ApplicationWillEnterBackgroundDelegate.Broadcast(); FAppEventManager::GetInstance()->PauseAudio(); FAppEventManager::ReleaseMicrophone(false); EMDoneTrigger->Trigger(); }))
1640 Ветка препроцессора — #if USE_ANDROID_ALTERNATIVE_SUSPEND
1642   Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_APP_SUSPENDED)
1645 Объявляет — uint32 StartCycles = FPlatformTime::Cycles();
1647 Вызывает FEmbeddedCommunication::WakeGameThread()
1649 Вызывает FPreLoadScreenManager::EnableRendering(false)
1651 Вызывает FThreadHeartBeat::Get().SuspendHeartBeat(true)
1653 Если (!FAndroidMisc::UseNewWindowBehavior())
1656   Вызывает UE_LOGF(LogAndroid, Log, "SuspendApp_EventThread -> , waiting for event manager to process. tid: %d", FPlatformTLS::GetCurrentThreadId())
1658   Объявляет — bool bSuccess = EMDoneTrigger->Wait(4000);
1660   Объявляет — float ElapsedTimeInMs_EMDoneTrigger_Wait = FPlatformTime::ToMilliseconds(FPlatformTime::Cycles() - StartCycles);
1661   Вызывает UE_CLOGF(!bSuccess, LogAndroid, Log, "SuspendApp_EventThread -> ERROR: backgrounding callback, not responded in timely manner. EMDoneTrigger->Wait, waited '%f' ms", (float)ElapsedTimeInMs_EMDoneTrigger_Wait)
1662   Вызывает UE_LOGF(LogAndroid, Log, "SuspendApp_EventThread -> EMDoneTrigger->Wait, waited '%f' ms", (float)ElapsedTimeInMs_EMDoneTrigger_Wait)
1664   Вызывает BlockRendering()
1667 Ветка препроцессора — #if !USE_ANDROID_ALTERNATIVE_SUSPEND
1668   Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_APP_SUSPENDED)
1671 Вызывает UE_LOGF(LogAndroid, Log, "SuspendApp_EventThread(EOF)")
```

<a id="sym-1455587"></a>

## SuspendApp_EventThread::__anon3d68c2690302

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1622 · function

```
SuspendApp_EventThread::__anon3d68c2690302(FEvent* EventToDelete)
```

Лямбда AST · строки 1622–1624

```
1621 Захват лямбды — []
1623 Вызывает FPlatformProcess::ReturnSynchEventToPool(EventToDelete)
```

<a id="sym-1455588"></a>

## SuspendApp_EventThread::__anon3d68c2690402

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1629 · function

```
SuspendApp_EventThread::__anon3d68c2690402()
```

Лямбда AST · строки 1629–1638

```
1628 Захват лямбды — [EMDoneTrigger]
1630 Вызывает UE_LOGF(LogAndroid, Log, "SuspendApp_EventThread -> performing app backgrounding callback. %p", EMDoneTrigger.Get())
1632 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.Broadcast()
1633 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.Broadcast()
1634 Вызывает FAppEventManager::GetInstance()->PauseAudio()
1635 Вызывает FAppEventManager::ReleaseMicrophone(false)
1637 Вызывает EMDoneTrigger->Trigger()
```

<a id="sym-1455589"></a>

## OnAppCommandCB

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1675 · function

```
void OnAppCommandCB(struct android_app * app,int32_t cmd)
```

AST · строки 1675–1996

```
1677 Вызывает check(IsInAndroidEventThread())
1680 Объявляет — static ANativeWindow* LastDestroyedANativeWindow = nullptr;
1683 Объявляет — ANativeWindow* DimensionWindow = app->pendingWindow ? app->pendingWindow : app->window;
1684 Если (DimensionWindow)
1686   Вызывает FAndroidWindow::SetWindowDimensions_EventThread(DimensionWindow)
1690 Выбор ветви — switch (cmd)
1692   Ветка APP_CMD_SAVE_STATE
1701     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_SAVE_STATE)
1702     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_SAVE_STATE")
1703     Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_SAVE_STATE)
1704     Выходит из ближайшего цикла или switch — break;
1705   Ветка APP_CMD_INIT_WINDOW
1712     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_INIT_WINDOW)
1713     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_INIT_WINDOW")
1715     Если (FAndroidMisc::UseNewWindowBehavior())
1717       Вызывает OnNewWindow_EventThread(app->window, LastDestroyedANativeWindow)
1719   Ветка препроцессора — #if USE_ANDROID_STANDALONE
1721     Объявляет — ANativeWindow* win = app->pendingWindow ? app->pendingWindow : app->window;
1722     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Case APP_CMD_INIT_WINDOW(STANDALONE), app->pendingWindow=%p, app->window=%p, GAndroidWindowOverride=%p"), app->pendingWindow, app->window, GAndroidWindowOverride)
1723     Если (GAndroidWindowOverride != NULL)
1725       Записывает в win значение (ANativeWindow*)GAndroidWindowOverride
1727     Вызывает checkf(win != NULL, TEXT("Engine APP_CMD_INIT_WINDOW with STANDALONE Failed since win is NULL!"))
1728     Вызывает FAppEventManager::GetInstance()->HandleWindowCreated_EventThread((ANativeWindow*)win)
1729     Записывает в bHasWindow значение win != nullptr
1731     Ветка препроцессора — #else
1732       Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Case APP_CMD_INIT_WINDOW"))
1733       Вызывает FAppEventManager::GetInstance()->HandleWindowCreated_EventThread(app->pendingWindow)
1734       Записывает в bHasWindow значение true
1736   Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_INIT_WINDOW: bHasWindow=%d, bHasFocus=%d, bIsResumed=%d", bHasWindow, bHasFocus, bIsResumed)
1737   Если (!FAndroidMisc::UseNewWindowBehavior())
1739     Если (bHasWindow && bHasFocus && bIsResumed)
1741       Вызывает ActivateApp_EventThread()
1744   Выходит из ближайшего цикла или switch — break;
1745   Ветка APP_CMD_TERM_WINDOW
1752     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_TERM_WINDOW)
1753     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Case APP_CMD_TERM_WINDOW, tid = %d"), gettid())
1755     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_TERM_WINDOW")
1756     Записывает в LastDestroyedANativeWindow значение app->window
1758     Если (FAndroidMisc::UseNewWindowBehavior())
1760       Вызывает OnLostWindow_EventThread(app->window)
1762     Иначе
1764       Вызывает SuspendApp_EventThread()
1767     Вызывает FAppEventManager::GetInstance()->HandleWindowClosed_EventThread()
1768     Записывает в bHasWindow значение false
1769     Выходит из ближайшего цикла или switch — break;
1770   Ветка APP_CMD_LOST_FOCUS
1777     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_LOST_FOCUS)
1778     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_LOST_FOCUS")
1780     Выходит из ближайшего цикла или switch — break;
1781   Ветка APP_CMD_GAINED_FOCUS
1786     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_GAINED_FOCUS)
1790     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_GAINED_FOCUS")
1793     Если ((bHasWindow || FAndroidMisc::UseNewWindowBehavior()) && bHasFocus && bIsResumed)
1795       Вызывает ActivateApp_EventThread()
1797     Выходит из ближайшего цикла или switch — break;
1798   Ветка APP_CMD_INPUT_CHANGED
1799     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_INPUT_CHANGED")
1800     Выходит из ближайшего цикла или switch — break;
1801   Ветка APP_CMD_WINDOW_RESIZED
1806     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_WINDOW_RESIZED)
1807     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_WINDOW_RESIZED")
1808     Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_WINDOW_RESIZED, FAppEventData(app->window))
1809     Выходит из ближайшего цикла или switch — break;
1810   Ветка APP_CMD_WINDOW_REDRAW_NEEDED
1816     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_WINDOW_REDRAW_NEEDED)
1817     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_WINDOW_REDRAW_NEEDED")
1818     Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_WINDOW_REDRAW_NEEDED)
1819     Выходит из ближайшего цикла или switch — break;
1820   Ветка APP_CMD_CONTENT_RECT_CHANGED
1826     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_CONTENT_RECT_CHANGED)
1827     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_CONTENT_RECT_CHANGED")
1828     Выходит из ближайшего цикла или switch — break;
1843   Ветка APP_CMD_LOW_MEMORY
1848     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_LOW_MEMORY)
1849     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_LOW_MEMORY")
1850     Выходит из ближайшего цикла или switch — break;
1851   Ветка APP_CMD_START
1855     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_START)
1856     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_START")
1857     Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_ON_START)
1859     Выходит из ближайшего цикла или switch — break;
1860   Ветка APP_CMD_RESUME
1865     Записывает в bIsResumed значение true
1868     Записывает в bHasFocus значение true
1869     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_RESUME)
1871     Если ((bHasWindow || FAndroidMisc::UseNewWindowBehavior()) && bHasFocus && bIsResumed)
1873       Вызывает ActivateApp_EventThread()
1876     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Case APP_CMD_RESUME, bShouldRestartFromInterrupt=%d"), bShouldRestartFromInterrupt)
1877     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_RESUME")
1878     Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_ON_RESUME)
1881     Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_WINDOW_GAINED_FOCUS)
1887     Если (bShouldRestartFromInterrupt)
1889       Вызывает AndroidThunkCpp_RestartApplication(TEXT(""))
1891     Выходит из ближайшего цикла или switch — break;
1892   Ветка APP_CMD_PAUSE
1897     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_PAUSE)
1898     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Case APP_CMD_PAUSE"))
1899     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_PAUSE")
1902     Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_WINDOW_LOST_FOCUS)
1903     Записывает в bHasFocus значение false
1907     Если (!bHasWindow && FAndroidMisc::GetDeviceMake() == FString("Oculus"))
1909       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Oculus: Ignoring APP_CMD_PAUSE command before APP_CMD_INIT_WINDOW"))
1910       Вызывает UE_LOGF(LogAndroid, Log, "Oculus: Ignoring APP_CMD_PAUSE command before APP_CMD_INIT_WINDOW")
1911       Выходит из ближайшего цикла или switch — break;
1914     Записывает в bIsResumed значение false
1915     Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_ON_PAUSE)
1917     Объявляет — bool bAllowReboot = true;
1918     Ветка препроцессора — #if FAST_BOOT_HACKS
1919       Если (FEmbeddedDelegates::GetNamedObject(TEXT("LoggedInObject")) == nullptr)
1921         Записывает в bAllowReboot значение false
1926     Если (!bDidCompleteEngineInit && !bIgnorePauseOnDownloaderStart && bAllowReboot)
1935     Записывает в bIgnorePauseOnDownloaderStart значение false
1941     Если (IsPreLoadScreenPlaying() && bAllowReboot)
1943       Вызывает UE_LOGF(LogAndroid, Log, "MoviePlayer force completion")
1944       Вызывает GetMoviePlayer()->ForceCompletion()
1947     Вызывает SuspendApp_EventThread()
1949     Выходит из ближайшего цикла или switch — break;
1951   Ветка APP_CMD_STOP
1955     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_STOP)
1956     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_STOP")
1957     Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_ON_STOP)
1958     Выходит из ближайшего цикла или switch — break;
1959   Ветка APP_CMD_DESTROY
1964     Вызывает DEVELOPER_LOG_COMMANDCB_CASE(APP_CMD_DESTROY)
1965     Вызывает UE_LOGF(LogAndroid, Log, "Case APP_CMD_DESTROY")
1967     Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_RUN_CALLBACK, FAppEventData([]() { FGraphEventRef WillTerminateTask = FFunctionGraphTask::CreateAndDispatchWhenReady([]() { if (!UE::IsGCLocked()) { FCoreDelegates::GetApplicationWillTerminateDelegate().Broadcast(); } }, TStatId(), NULL, ENamedThreads::GameThread); FTaskGraphInterface::Get().WaitUntilTaskCompletes(WillTerminateTask); FAndroidMisc::NonReentrantRequestExit(); }))
1981     Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_ON_DESTROY)
1984     Объявляет — extern void AndroidThunkCpp_ForceQuit();
1985     Вызывает AndroidThunkCpp_ForceQuit()
1987     Выходит из ближайшего цикла или switch — break;
1990 Если (EventHandlerEvent)
1992   Вызывает EventHandlerEvent->Trigger()
```

<a id="sym-1455590"></a>

## OnAppCommandCB::__anon3d68c2690502

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1968 · function

```
OnAppCommandCB::__anon3d68c2690502()
```

Лямбда AST · строки 1968–1978

```
1967 Захват лямбды — []
1969 Объявляет — FGraphEventRef WillTerminateTask = FFunctionGraphTask::CreateAndDispatchWhenReady([]() { if (!UE::IsGCLocked()) { FCoreDelegates::GetApplicationWillTerminateDelegate().Broadcast(); } }, TStatId(), NULL, ENamedThreads::GameThread);
1976 Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(WillTerminateTask)
1977 Вызывает FAndroidMisc::NonReentrantRequestExit()
```

<a id="sym-1455591"></a>

## OnAppCommandCB::__anon3d68c2690502::__anon3d68c2690602

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 1970 · function

```
OnAppCommandCB::__anon3d68c2690502::__anon3d68c2690602()
```

Лямбда AST · строки 1970–1975

```
1969 Захват лямбды — []
1971 Если (!UE::IsGCLocked())
1973   Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().Broadcast()
```

<a id="sym-1455592"></a>

## UE::Jni::FGameActivity::nativeGetCPUFamily

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2000 · function

```
jint JNICALL UE::Jni::FGameActivity::nativeGetCPUFamily(JNIEnv * jenv,jobject thiz)
```

Границы Ctags · строки 2000–2003

```
2002 Возвращает (jint)android_getCpuFamily()
```

<a id="sym-1455593"></a>

## UE::Jni::FGameActivity::nativeSupportsNEON

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2005 · function

```
jboolean JNICALL UE::Jni::FGameActivity::nativeSupportsNEON(JNIEnv * jenv,jobject thiz)
```

Границы Ctags · строки 2005–2018

```
2007 Объявляет — AndroidCpuFamily Family = android_getCpuFamily();
2009 Если (Family == ANDROID_CPU_FAMILY_ARM64)
2011   Возвращает JNI_TRUE
2013 Если (Family == ANDROID_CPU_FAMILY_ARM)
2015   Возвращает ((android_getCpuFeatures() & ANDROID_CPU_ARM_FEATURE_NEON) != 0) ? JNI_TRUE : JNI_FALSE
2017 Возвращает JNI_FALSE
```

<a id="sym-1455594"></a>

## UE::Jni::FGameActivity::nativeOnOrientationChanged

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2021 · function

```
void JNICALL UE::Jni::FGameActivity::nativeOnOrientationChanged(JNIEnv * jenv,jobject thiz,jint orientation)
```

Границы Ctags · строки 2021–2036

```
2025 Если (FAndroidWindow::OnWindowOrientationChanged((EDeviceScreenOrientation)orientation))
2028   Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_WINDOW_CHANGED)
2029   Вызывает FAppEventManager::GetInstance()->EnqueueAppEvent(APP_EVENT_STATE_SAFE_ZONE_UPDATED)
2031   Если (EventHandlerEvent)
2033     Вызывает EventHandlerEvent->Trigger()
```

<a id="sym-1455595"></a>

## UE::Jni::FGameActivity::nativeConsoleCommand

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2039 · function

```
void JNICALL UE::Jni::FGameActivity::nativeConsoleCommand(JNIEnv * jenv,jobject thiz,jstring commandString)
```

Границы Ctags · строки 2039–2064

```
2041 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2043   Записывает в GDebugConsoleOpen значение false
2046 Объявляет — FString Command = FJavaHelper::FStringFromParam(jenv, commandString);
2047 Ветка препроцессора — #if !USE_ANDROID_STANDALONE
2048   Если (GEngine != NULL)
2051     Вызывает AsyncTask(ENamedThreads::GameThread, [Command]() { GEngine->DeferredCommands.Add(Command); })
2056   Иначе
2058     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("UNEXPECTED -> Ignoring console command (too early): %s"), *Command)
2060   Ветка препроцессора — #else
2061     Вызывает IssueConsoleCommand(Command)
```

<a id="sym-1455596"></a>

## UE::Jni::FGameActivity::nativeConsoleCommand::__anon3d68c2690702

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2052 · function

```
UE::Jni::FGameActivity::nativeConsoleCommand::__anon3d68c2690702()
```

Лямбда AST · строки 2052–2054

```
2051 Захват лямбды — [Command]
2053 Вызывает GEngine->DeferredCommands.Add(Command)
```

<a id="sym-1455597"></a>

## UE::Jni::FGameActivity::nativeInitHMDs

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2067 · function

```
void JNICALL UE::Jni::FGameActivity::nativeInitHMDs(JNIEnv * jenv,jobject thiz)
```

Границы Ctags · строки 2067–2075

```
2069 Цикл — for (auto HMDModuleIt = GHMDImplementations.CreateIterator(); HMDModuleIt; ++HMDModuleIt)
2071   Вызывает (*HMDModuleIt)->PreInit()
2074 Записывает в GHMDsInitialized значение true
```

<a id="sym-1455598"></a>

## UE::Jni::FGameActivity::nativeSetAndroidVersionInformation

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2077 · function

```
void JNICALL UE::Jni::FGameActivity::nativeSetAndroidVersionInformation(JNIEnv * jenv,jobject thiz,jstring androidVersion,jint targetSDKversion,jstring phoneMake,jstring phoneModel,jstring phoneBuildNumber,jstring osLanguage,jstring productName)
```

Границы Ctags · строки 2077–2087

```
2079 Объявляет — auto UEAndroidVersion = FJavaHelper::FStringFromParam(jenv, androidVersion);
2080 Объявляет — auto UEPhoneMake = FJavaHelper::FStringFromParam(jenv, phoneMake);
2081 Объявляет — auto UEPhoneModel = FJavaHelper::FStringFromParam(jenv, phoneModel);
2082 Объявляет — auto UEPhoneBuildNumber = FJavaHelper::FStringFromParam(jenv, phoneBuildNumber);
2083 Объявляет — auto UEOSLanguage = FJavaHelper::FStringFromParam(jenv, osLanguage);
2084 Объявляет — auto UEProductName = FJavaHelper::FStringFromParam(jenv, productName);
2086 Вызывает FAndroidMisc::SetVersionInfo(UEAndroidVersion, targetSDKversion, UEPhoneMake, UEPhoneModel, UEPhoneBuildNumber, UEOSLanguage, UEProductName)
```

<a id="sym-1455599"></a>

## UE::Jni::FGameActivity::nativeOnInitialDownloadStarted

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2090 · function

```
void JNICALL UE::Jni::FGameActivity::nativeOnInitialDownloadStarted(JNIEnv * jenv,jobject thiz)
```

Выполняет присваивание bIgnorePauseOnDownloaderStart из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 2090–2093

```
2092 Записывает в bIgnorePauseOnDownloaderStart значение true
```

<a id="sym-1455600"></a>

## UE::Jni::FGameActivity::nativeOnInitialDownloadCompleted

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2096 · function

```
void JNICALL UE::Jni::FGameActivity::nativeOnInitialDownloadCompleted(JNIEnv * jenv,jobject thiz)
```

Выполняет присваивание bIgnorePauseOnDownloaderStart из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 2096–2099

```
2098 Записывает в bIgnorePauseOnDownloaderStart значение false
```

<a id="sym-1455601"></a>

## UE::Jni::FNativeCalls::HandleCustomTouchEvent

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2103 · function

```
void JNICALL UE::Jni::FNativeCalls::HandleCustomTouchEvent(JNIEnv * jenv,jclass clazz,jint deviceId,jint pointerId,jint action,jint soucre,jfloat x,jfloat y)
```

Границы Ctags · строки 2103–2136

```
2105 Ветка препроцессора — #if ANDROID_ALLOWCUSTOMTOUCHEVENT
2107   Если (!GAllowCustomInput)
2109     Завершает вызов без значения
2112   Объявляет — TArray<TouchInput> TouchesArray;
2114   Объявляет — TouchInput TouchMessage;
2115   Записывает в TouchMessage.DeviceId значение deviceId
2116   Записывает в TouchMessage.Handle значение pointerId
2117   Выбор ветви — switch (action)
2118     Ветка 0
2119       Записывает в TouchMessage.Type значение TouchBegan
2120       Выходит из ближайшего цикла или switch — break;
2121     Ветка 2
2122       Записывает в TouchMessage.Type значение TouchMoved
2123       Выходит из ближайшего цикла или switch — break;
2124     Ветка default
2125       Записывает в TouchMessage.Type значение TouchEnded
2126       Выходит из ближайшего цикла или switch — break;
2128   Записывает в TouchMessage.Position значение FVector2D(x, y)
2129   Записывает в TouchMessage.LastPosition значение FVector2D(x, y)
2131   Вызывает TouchesArray.Add(TouchMessage)
2133   Вызывает UE_LOGF(LogAndroid, Verbose, "Handle custom touch event %d (%d) x=%f y=%f", TouchMessage.Type, action, x, y)
2134   Вызывает FAndroidInputInterface::QueueTouchInput(TouchesArray)
```

<a id="sym-1455602"></a>

## UE::Jni::FNativeCalls::AllowJavaBackButtonEvent

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2138 · function

```
void JNICALL UE::Jni::FNativeCalls::AllowJavaBackButtonEvent(JNIEnv * jenv,jclass clazz,jboolean allow)
```

Границы Ctags · строки 2138–2141

```
2140 Записывает в GAllowJavaBackButtonEvent значение (allow == JNI_TRUE)
```

<a id="sym-1455603"></a>

## WaitForAndroidLoseFocusEvent

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2143 · function

```
bool WaitForAndroidLoseFocusEvent(double TimeoutSeconds)
```

AST · строки 2143–2146

```
2145 Возвращает FAppEventManager::GetInstance()->WaitForEventInQueue(EAppEventState::APP_EVENT_STATE_WINDOW_LOST_FOCUS, TimeoutSeconds)
```

<a id="sym-1455604"></a>

## get_APP_CMD_String

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2185 · function

```
const TCHAR * get_APP_CMD_String(uint32 cmd)
```

AST · строки 2185–2189

```
2187 Вызывает check(cmd <= 15)
2188 Возвращает (cmd <= 15) ? eAppCommandNamed[cmd] : eAppCommandNamed[16]
```

<a id="sym-1455605"></a>

## AndroidThunkCpp_Engine_SendEvent

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2191 · function

```
void AndroidThunkCpp_Engine_SendEvent(int32 event,const FString & param1,int32 param2,int32 param3,float param4)
```

AST · строки 2191–2214

```
2193 Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
2195   Объявляет — static jclass EngineClass = FAndroidApplication::FindJavaClassGlobalRef("com/epicgames/asis/Engine");
2196   Объявляет — static jmethodID SendEventFunc = FJavaWrapper::FindStaticMethod(Env, EngineClass, "AndroidThunkJava_Engine_ReceiveEvent", "(ILjava/lang/String;IIF)V", false);
2198   Если (SendEventFunc != nullptr)
2200     Объявляет — auto StringParam = FJavaHelper::ToJavaString(Env, param1);
2201     Вызывает Env->CallStaticVoidMethod(EngineClass, SendEventFunc, event, *StringParam, param2, param3, param4)
2203   Иначе
2205     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("AndroidThunkCpp_Engine_SendEvent WARNING: SendEventFunc not found"))
2209 Иначе
2212   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("AndroidThunkCpp_Engine_SendEvent ERROR: FAndroidApplication::GetJavaEnv() == null"))
```

<a id="sym-1455606"></a>

## InitEvent

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2216 · function

```
void InitEvent()
```

AST · строки 2216–2220

```
2218 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("LaunchAndroid received InitEvent"))
2219 Вызывает AndroidThunkCpp_Engine_SendEvent(EVENTTYPE_INIT, TEXT(""), 0, 0, 0.0f)
```

<a id="sym-1455607"></a>

## AppSuspended

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2222 · function

```
void AppSuspended()
```

AST · строки 2222–2226

```
2224 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("LaunchAndroid received AppSuspended, GFrameCounter=%d"), (int32)GFrameCounter)
2225 Вызывает AndroidThunkCpp_Engine_SendEvent(EVENTTYPE_APP_SUSPENDED, TEXT(""), (int32)GFrameCounter, 0, 0.0f)
```

<a id="sym-1455608"></a>

## PostEngineInitEvent

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2228 · function

```
void PostEngineInitEvent()
```

AST · строки 2228–2233

```
2230 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("LaunchAndroid received PostEngineInitEvent"))
2232 Вызывает AndroidThunkCpp_Engine_SendEvent(EVENTTYPE_POST_ENGINE_INIT, TEXT(""), 0, 0, 0.0f)
```

<a id="sym-1455609"></a>

## EngineLoopInitCompleteEvent

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2235 · function

```
void EngineLoopInitCompleteEvent()
```

AST · строки 2235–2239

```
2237 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("LaunchAndroid received EngineLoopInitCompleteEvent"))
2238 Вызывает AndroidThunkCpp_Engine_SendEvent(EVENTTYPE_ENGINELOOP_INIT_COMPLETE, TEXT(""), 0, 0, 0.0f)
```

<a id="sym-1455610"></a>

## BeginFrameEvent

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2241 · function

```
void BeginFrameEvent()
```

AST · строки 2241–2244

```
2243 Вызывает AndroidThunkCpp_Engine_SendEvent(EVENTTYPE_FRAME_BEGIN, TEXT(""), (int32)GFrameCounter, 0, 0.0f)
```

<a id="sym-1455611"></a>

## EndFrameEvent

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2246 · function

```
void EndFrameEvent()
```

AST · строки 2246–2249

```
2248 Вызывает AndroidThunkCpp_Engine_SendEvent(EVENTTYPE_FRAME_END, TEXT(""), (int32)(GFrameCounter - 1), 0, 0.0f)
```

<a id="sym-1455612"></a>

## PreLoadMapEvent

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2251 · function

```
void PreLoadMapEvent(const FString & Param)
```

Передаёт управление AndroidThunkCpp_Engine_SendEvent с аргументами EVENTTYPE_PRE_LOAD_MAP, Param, 0, 0, 0.0f. Сам вызов записан как отдельная инструкция.

AST · строки 2251–2254

```
2253 Вызывает AndroidThunkCpp_Engine_SendEvent(EVENTTYPE_PRE_LOAD_MAP, Param, 0, 0, 0.0f)
```

<a id="sym-1455613"></a>

## PostLoadMapEvent

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2256 · function

```
void PostLoadMapEvent(UWorld * World)
```

AST · строки 2256–2267

```
2258 Если (World != nullptr)
2260   Объявляет — FString LevelName = World->GetMapName();
2261   Вызывает AndroidThunkCpp_Engine_SendEvent(EVENTTYPE_POST_LOAD_MAP, LevelName, 0, 0, 0.0f)
2263 Иначе
2265   Вызывает AndroidThunkCpp_Engine_SendEvent(EVENTTYPE_POST_LOAD_MAP, TEXT(""), 0, 0, 0.0f)
```

<a id="sym-1455614"></a>

## UE::Jni::Asis::FAsisGameActivity::nativeSetCommandline

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2269 · function

```
void JNICALL UE::Jni::Asis::FAsisGameActivity::nativeSetCommandline(JNIEnv * jenv,jclass clazz,jstring commandline)
```

Границы Ctags · строки 2269–2273

```
2271 Объявляет — auto UECommandLine = FJavaHelper::FStringFromParam(jenv, commandline);
2272 Записывает в GAndroidCommandLine значение UECommandLine
```

<a id="sym-1455615"></a>

## UE::Jni::Asis::FAsisGameActivity::nativeMain

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2275 · function

```
void JNICALL UE::Jni::Asis::FAsisGameActivity::nativeMain(JNIEnv * jenv,jclass clazz,jstring projectModule)
```

Границы Ctags · строки 2275–2311

```
2277 Вызывает BootTimingPoint("native_main")
2278 Записывает в GIsGameAgnosticExe значение true
2280 Объявляет — FString projectModuleName = FJavaHelper::FStringFromParam(jenv, projectModule);
2282 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("UE::Jni::Asis::FAsisGameActivity::nativeMain : use current!, requesting ProjectModule: %s"), *projectModuleName)
2284 Если (EventThreadID == 0)
2286   Вызывает FTaskTagScope::SwapTag(ETaskTag::EEventThread)
2287   Записывает в EventThreadID значение FPlatformTLS::GetCurrentThreadId()
2288   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("AndroidMain set current EventThreadID=%d"), EventThreadID)
2292 Вызывает FCoreDelegates::OnInit.AddStatic(InitEvent)
2293 Вызывает FCoreDelegates::GetOnPostEngineInit().AddStatic(PostEngineInitEvent)
2294 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddStatic(EngineLoopInitCompleteEvent)
2295 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddStatic(AppSuspended)
2296 Вызывает FCoreDelegates::OnBeginFrame.AddStatic(BeginFrameEvent)
2297 Вызывает FCoreDelegates::OnEndFrame.AddStatic(EndFrameEvent)
2298 Вызывает FCoreUObjectDelegates::PreLoadMap.AddStatic(PreLoadMapEvent)
2299 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddStatic(PostLoadMapEvent)
2301 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Entering engine main function"))
2303 Записывает в dummy_state.activity значение nullptr
2305 Объявляет — pthread_attr_t otherAttr;
2306 Вызывает pthread_attr_init(&otherAttr)
2307 Вызывает pthread_attr_setdetachstate(&otherAttr, PTHREAD_CREATE_DETACHED)
2308 Вызывает pthread_create(&G_AndroidMainThread, &otherAttr, AndroidMain, &dummy_state)
2310 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("Created main thread"))
```

<a id="sym-1455616"></a>

## MountPak

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2313 · function

```
bool MountPak(const FString & PakFilePath,int32 PakOrder,const FString & PakMountPoint)
```

AST · строки 2313–2329

```
2316 Объявляет — FPakPlatformFile* PakFileMgr = (FPakPlatformFile*)(FPlatformFileManager::Get().FindPlatformFile(TEXT("PakFile")));
2317 Если (PakFileMgr == nullptr)
2319   Возвращает false
2322 Если (!PakMountPoint.IsEmpty())
2324   Объявляет — const TCHAR* MountPoint = PakMountPoint.GetCharArray().GetData();
2325   Возвращает PakFileMgr->Mount(*PakFilePath, PakOrder, MountPoint)
2328 Возвращает PakFileMgr->Mount(*PakFilePath, PakOrder)
```

<a id="sym-1455617"></a>

## Java_com_epicgames_asis_Engine_nativeMountPak

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2331 · function

```
JNI_METHOD bool Java_com_epicgames_asis_Engine_nativeMountPak(JNIEnv * jenv,jobject thiz,jstring pakFile,jint order,jstring mountPoint)
```

AST · строки 2331–2352

```
2333 Объявляет — FString PakFilePath = FJavaHelper::FStringFromParam(jenv, pakFile);
2334 Объявляет — uint32 PakOrder = (uint32)FMath::Max(0, order);
2335 Объявляет — FString PakMountPoint = FJavaHelper::FStringFromParam(jenv, mountPoint);
2337 Если (!IsInGameThread() && FTaskGraphInterface::IsRunning())
2339   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("nativeMountPak: deferred '%s'"), *PakFilePath)
2340   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([=]() { MountPak(PakFilePath, PakOrder, PakMountPoint); }), TStatId(), nullptr, ENamedThreads::GameThread)
2345   Возвращает true
2347 Иначе
2349   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("nativeMountPak: immediate '%s'"), *PakFilePath)
2350   Возвращает MountPak(PakFilePath, PakOrder, PakMountPoint)
```

<a id="sym-1455618"></a>

## Java_com_epicgames_asis_Engine_nativeMountPak::__anon3d68c2690802

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2342 · function

```
Java_com_epicgames_asis_Engine_nativeMountPak::__anon3d68c2690802()
```

Лямбда AST · строки 2342–2344

```
2341 Захват лямбды — [=]
2343 Вызывает MountPak(PakFilePath, PakOrder, PakMountPoint)
```

<a id="sym-1455619"></a>

## UE::Jni::Asis::FAsisGameActivity::nativeAppCommand

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2354 · function

```
void JNICALL UE::Jni::Asis::FAsisGameActivity::nativeAppCommand(JNIEnv * jenv,jclass clazz,jint cmd)
```

Границы Ctags · строки 2354–2371

```
2356 Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("AsisGameActivity -> nativeAppCommand[%u, %s] -> EventThreadID=%d, GGameThreadId=%d, GResumeMainInit=%d, GEventHandlerInitialized=%d, FTaskGraphInterface::IsRunning()=%d, FPlatformTLS::GetCurrentThreadId()=%d"), cmd, get_APP_CMD_String(cmd), EventThreadID, GGameThreadId, GResumeMainInit, GEventHandlerInitialized, FTaskGraphInterface::IsRunning(), FPlatformTLS::GetCurrentThreadId() )
2367 Записывает в dummy_state.window значение (ANativeWindow*)GAndroidWindowOverride
2368 Записывает в dummy_state.pendingWindow значение (ANativeWindow*)GAndroidWindowOverride
2370 Вызывает OnAppCommandCB(&dummy_state, cmd)
```

<a id="sym-1455620"></a>

## __wrap___cxa_atexit

Source/Runtime/Launch/Private/Android/LaunchAndroid.cpp, строка 2378 · function

```
int __wrap___cxa_atexit(void (* f)(void *),void * objptr,void * dso)
```

AST · строки 2378–2381

```
2380 Возвращает 0
```

<a id="sym-1455621"></a>

## KickoffEngine

Source/Runtime/Launch/Private/Apple/LaunchCPPToSwift.h, строка 9 · prototype

```
void KickoffEngine()
```

Реализация для этой записи пока не установлена.

<a id="sym-1455622"></a>

## KickoffWithCompositingLayer

Source/Runtime/Launch/Private/Apple/LaunchCPPToSwift.h, строка 25 · prototype

```
void KickoffWithCompositingLayer(CP_OBJECT_cp_layer_renderer * Layer)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455668)

<a id="sym-1455623"></a>

## KickoffEngine

Source/Runtime/Launch/Private/Apple/LaunchCPPToSwift.h, строка 29 · prototype

```
void KickoffEngine()
```

Реализация для этой записи пока не установлена.

<a id="sym-1455624"></a>

## UE::SwiftMainBridgeNS::ConfigureImmersiveSpace

Source/Runtime/Launch/Private/Apple/SwiftMainBridge.cpp, строка 13 · function

```
void UE::SwiftMainBridgeNS::ConfigureImmersiveSpace(int32 InImmersiveStyle,int32 InUpperLimbVisibility)
```

Границы Ctags с фрагментами · строки 13–19

```
15 Вызывает dispatch_async(dispatch_get_main_queue(), ^{ [SwiftMainBridge configureImmersiveSpaceInImmersiveStyle :InImmersiveStyle inUpperLimbVisibility:InUpperLimbVisibility]; })
```

<a id="sym-1455625"></a>

## UE::SwiftMainBridgeNS::ConfigureImmersiveSpace

Source/Runtime/Launch/Private/Apple/SwiftMainBridge.h, строка 14 · prototype

```
void UE::SwiftMainBridgeNS::ConfigureImmersiveSpace(int32 InImmersiveStyle,int32 InUpperLimbVisibility)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455624)

<a id="sym-1455626"></a>

## FGameLaunchDaemonMessageHandler::Init

Source/Runtime/Launch/Private/IOS/GameLaunchDaemonMessageHandler.cpp, строка 15 · function

```
void FGameLaunchDaemonMessageHandler::Init()
```

AST · строки 15–27

```
17 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("LaunchDaemonMessages"))
19 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FGameLaunchDaemonMessageHandler") .Handling<FIOSLaunchDaemonPing>(this, &FGameLaunchDaemonMessageHandler::HandlePingMessage) .Handling<FIOSLaunchDaemonLaunchApp>(this, &FGameLaunchDaemonMessageHandler::HandleLaunchRequest)
23 Если (MessageEndpoint.IsValid())
25   Вызывает MessageEndpoint->Subscribe<FIOSLaunchDaemonPing>()
```

<a id="sym-1455627"></a>

## FGameLaunchDaemonMessageHandler::Shutdown

Source/Runtime/Launch/Private/IOS/GameLaunchDaemonMessageHandler.cpp, строка 30 · function

```
void FGameLaunchDaemonMessageHandler::Shutdown()
```

AST · строки 30–36

```
32 Если (MessageEndpoint.IsValid())
34   Вызывает MessageEndpoint.Reset()
```

<a id="sym-1455628"></a>

## FGameLaunchDaemonMessageHandler::HandlePingMessage

Source/Runtime/Launch/Private/IOS/GameLaunchDaemonMessageHandler.cpp, строка 39 · function

```
void FGameLaunchDaemonMessageHandler::HandlePingMessage(const FIOSLaunchDaemonPing & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST с фрагментами · строки 39–57

```
41 Если (MessageEndpoint.IsValid())
43   Объявляет — FMessageAddress MessageSender = Context->GetSender();
45   Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FIOSLaunchDaemonPong>(FString(FPlatformProperties::PlatformName()) + (TARGET_IPHONE_SIMULATOR ? FString("Simulator:") : FString("@")) + FString(FPlatformProcess::ComputerName()) , FString("udid") , FPlatformProcess::ComputerName() , "Game_Running" , [[UIDevice currentDevice] userInterfaceIdiom] == UIUserInterfaceIdiomPhone? "Phone" : "Tablet" , FString("local") , false , false , false , true ), MessageSender)
```

<a id="sym-1455629"></a>

## FGameLaunchDaemonMessageHandler::HandleLaunchRequest

Source/Runtime/Launch/Private/IOS/GameLaunchDaemonMessageHandler.cpp, строка 60 · function

```
void FGameLaunchDaemonMessageHandler::HandleLaunchRequest(const FIOSLaunchDaemonLaunchApp & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST с фрагментами · строки 60–84

```
62 Объявляет — FString Error;
65 Объявляет — FString NewURL = "UnrealLaunchDaemon:// -directlaunch ";
66 Вызывает NSLog(@"Launching ULD\n")
69 Объявляет — FString LaunchURL = NewURL + FString(Message.AppID + TEXT("://") + Message.Parameters);
70 Вызывает FPlatformProcess::LaunchURL(*LaunchURL, NULL, &Error)
83 Вызывает exit(0)
```

<a id="sym-1455630"></a>

## FGameLaunchDaemonMessageHandler::Init

Source/Runtime/Launch/Private/IOS/GameLaunchDaemonMessageHandler.h, строка 19 · prototype

```
void FGameLaunchDaemonMessageHandler::Init()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455626)

<a id="sym-1455631"></a>

## FGameLaunchDaemonMessageHandler::Shutdown

Source/Runtime/Launch/Private/IOS/GameLaunchDaemonMessageHandler.h, строка 20 · prototype

```
void FGameLaunchDaemonMessageHandler::Shutdown()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455627)

<a id="sym-1455632"></a>

## FGameLaunchDaemonMessageHandler::HandlePingMessage

Source/Runtime/Launch/Private/IOS/GameLaunchDaemonMessageHandler.h, строка 24 · prototype

```
void FGameLaunchDaemonMessageHandler::HandlePingMessage(const FIOSLaunchDaemonPing & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455628)

<a id="sym-1455633"></a>

## FGameLaunchDaemonMessageHandler::HandleLaunchRequest

Source/Runtime/Launch/Private/IOS/GameLaunchDaemonMessageHandler.h, строка 25 · prototype

```
void FGameLaunchDaemonMessageHandler::HandleLaunchRequest(const FIOSLaunchDaemonLaunchApp & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455629)

<a id="sym-1455634"></a>

## EnqueueConsoleCommand

Source/Runtime/Launch/Private/IOS/IOSAppDelegateConsoleHandling.cpp, строка 238 · function

```
void EnqueueConsoleCommand(uint8 * Command)
```

AST с фрагментами · строки 238–248

```
240 Ветка препроцессора — #if !UE_BUILD_SHIPPING
241   Если (!Command)
243     Завершает вызов без значения
246   Операция — [[IOSAppDelegate GetDelegate] HandleConsoleCommand:[NSString stringWithUTF8String : (const char *)Command]];
```

<a id="sym-1455635"></a>

## FAppEntry::ResetAudioContextResumeTime

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 61 · function

```
void FAppEntry::ResetAudioContextResumeTime()
```

Выполняет присваивание AudioContextResumeTime из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в AudioContextResumeTime значение 0
```

<a id="sym-1455636"></a>

## FAppEntry::Suspend

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 66 · function

```
void FAppEntry::Suspend(bool bIsInterrupt)
```

AST с фрагментами · строки 66–169

```
70 Если (GetMoviePlayer())
72   Вызывает GetMoviePlayer()->Suspend()
75 Вызывает FPreLoadScreenManager::EnableRendering(false)
78 Если ([[IOSAppDelegate GetDelegate] IsFeatureActive:EAudioFeature::BackgroundAudio] == false)
80   Если (GEngine && GEngine->GetMainAudioDevice() && !IsEngineExitRequested())
82     Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
83     Если (bIsInterrupt && DisableAudioSuspendOnAudioInterruptCvar)
85       Если (FTaskGraphInterface::IsRunning() && !IsEngineExitRequested())
87         Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([]() { FAudioThread::RunCommandOnAudioThread([]() { if (GEngine && GEngine->GetMainAudioDevice()) { GEngine->GetMainAudioDevice()->SetTransientPrimaryVolume(0.0f); } }, TStatId()); }, TStatId(), NULL, ENamedThreads::GameThread)
98       Иначе
100         Вызывает AudioDevice->SetTransientPrimaryVolume(0.0f)
103     Иначе
105       Если (AudioContextResumeTime == 0)
109         Записывает в AudioContextResumeTime значение FPlatformTime::Seconds() + cMaxAudioContextResumeDelay
111       Иначе
114         Записывает в AudioContextResumeTime значение 0
117       Если (FTaskGraphInterface::IsRunning())
119         Объявляет — FGraphEventRef ResignTask = FFunctionGraphTask::CreateAndDispatchWhenReady([]() { FAudioThread::RunCommandOnAudioThread([]() { if (GEngine && GEngine->GetMainAudioDevice()) { GEngine->GetMainAudioDevice()->SuspendContext(); } }, TStatId()); FAudioCommandFence AudioCommandFence; AudioCommandFence.BeginFence(); AudioCommandFence.Wait(); }, TStatId(), NULL, ENamedThreads::GameThread);
134         Объявляет — float BlockTime = [[IOSAppDelegate GetDelegate] GetBackgroundingMainThreadBlockTime];
137         Вызывает FEmbeddedCommunication::KeepAwake(TEXT("Background"), false)
138         Объявляет — double startTime = FPlatformTime::Seconds();
139         Цикл с условием — while((FPlatformTime::Seconds() - startTime) < BlockTime)
141           Вызывает FPlatformProcess::Sleep(0.05f)
142           Если (ResignTask->IsComplete())
144             Выходит из ближайшего цикла или switch — break;
147         Вызывает FEmbeddedCommunication::AllowSleep(TEXT("Background"))
149       Иначе
151         Вызывает AudioDevice->SuspendContext()
155   Иначе
158     Вызывает IncrementAudioSuspendCounters()
162 Если (FTaskGraphInterface::IsRunning())
164   Объявляет — FGraphEventRef FlushRenderThreadTask = FFunctionGraphTask::CreateAndDispatchWhenReady([]() { FlushRenderingCommands(); }, TStatId(), NULL, ENamedThreads::GameThread);
```

<a id="sym-1455637"></a>

## FAppEntry::Suspend::__anon5d72e5bd0102

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 88 · function

```
FAppEntry::Suspend::__anon5d72e5bd0102()
```

Лямбда AST · строки 88–96

```
87 Захват лямбды — []
89 Вызывает FAudioThread::RunCommandOnAudioThread([]() { if (GEngine && GEngine->GetMainAudioDevice()) { GEngine->GetMainAudioDevice()->SetTransientPrimaryVolume(0.0f); } }, TStatId())
```

<a id="sym-1455638"></a>

## FAppEntry::Suspend::__anon5d72e5bd0102::__anon5d72e5bd0202

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 90 · function

```
FAppEntry::Suspend::__anon5d72e5bd0102::__anon5d72e5bd0202()
```

Лямбда AST · строки 90–95

```
89 Захват лямбды — []
91 Если (GEngine && GEngine->GetMainAudioDevice())
93   Вызывает GEngine->GetMainAudioDevice()->SetTransientPrimaryVolume(0.0f)
```

<a id="sym-1455639"></a>

## FAppEntry::Suspend::__anon5d72e5bd0302

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 120 · function

```
FAppEntry::Suspend::__anon5d72e5bd0302()
```

Лямбда AST · строки 120–132

```
119 Захват лямбды — []
121 Вызывает FAudioThread::RunCommandOnAudioThread([]() { if (GEngine && GEngine->GetMainAudioDevice()) { GEngine->GetMainAudioDevice()->SuspendContext(); } }, TStatId())
129 Объявляет — FAudioCommandFence AudioCommandFence;
130 Вызывает AudioCommandFence.BeginFence()
131 Вызывает AudioCommandFence.Wait()
```

<a id="sym-1455640"></a>

## FAppEntry::Suspend::__anon5d72e5bd0302::__anon5d72e5bd0402

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 122 · function

```
FAppEntry::Suspend::__anon5d72e5bd0302::__anon5d72e5bd0402()
```

Лямбда AST · строки 122–127

```
121 Захват лямбды — []
123 Если (GEngine && GEngine->GetMainAudioDevice())
125   Вызывает GEngine->GetMainAudioDevice()->SuspendContext()
```

<a id="sym-1455641"></a>

## FAppEntry::Suspend::__anon5d72e5bd0502

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 165 · function

```
FAppEntry::Suspend::__anon5d72e5bd0502()
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — []
166 Вызывает FlushRenderingCommands()
```

<a id="sym-1455642"></a>

## FAppEntry::Resume

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 171 · function

```
void FAppEntry::Resume(bool bIsInterrupt)
```

AST с фрагментами · строки 171–228

```
173 Если (GetMoviePlayer())
175   Вызывает GetMoviePlayer()->Resume()
178 Вызывает FPreLoadScreenManager::EnableRendering(true)
182 Если ([[IOSAppDelegate GetDelegate] IsFeatureActive:EAudioFeature::BackgroundAudio] == false)
184   Если (GEngine && GEngine->GetMainAudioDevice())
186     Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
188     Если (bIsInterrupt && DisableAudioSuspendOnAudioInterruptCvar)
190       Если (FTaskGraphInterface::IsRunning())
192         Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([]() { FAudioThread::RunCommandOnAudioThread([]() { if (GEngine && GEngine->GetMainAudioDevice()) { GEngine->GetMainAudioDevice()->SetTransientPrimaryVolume(1.0f); } }, TStatId()); }, TStatId(), NULL, ENamedThreads::GameThread)
203       Иначе
205         Вызывает AudioDevice->SetTransientPrimaryVolume(1.0f)
208     Иначе
210       Если (AudioContextResumeTime != 0)
213         Записывает в AudioContextResumeTime значение FPlatformTime::Seconds() + cMaxAudioContextResumeDelay
215       Иначе
218         Вызывает ResumeAudioContext()
222   Иначе
225     Вызывает DecrementAudioSuspendCounters()
```

<a id="sym-1455643"></a>

## FAppEntry::Resume::__anon5d72e5bd0602

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 193 · function

```
FAppEntry::Resume::__anon5d72e5bd0602()
```

Лямбда AST · строки 193–201

```
192 Захват лямбды — []
194 Вызывает FAudioThread::RunCommandOnAudioThread([]() { if (GEngine && GEngine->GetMainAudioDevice()) { GEngine->GetMainAudioDevice()->SetTransientPrimaryVolume(1.0f); } }, TStatId())
```

<a id="sym-1455644"></a>

## FAppEntry::Resume::__anon5d72e5bd0602::__anon5d72e5bd0702

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 195 · function

```
FAppEntry::Resume::__anon5d72e5bd0602::__anon5d72e5bd0702()
```

Лямбда AST · строки 195–200

```
194 Захват лямбды — []
196 Если (GEngine && GEngine->GetMainAudioDevice())
198   Вызывает GEngine->GetMainAudioDevice()->SetTransientPrimaryVolume(1.0f)
```

<a id="sym-1455645"></a>

## FAppEntry::ResumeAudioContext

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 231 · function

```
void FAppEntry::ResumeAudioContext()
```

AST · строки 231–257

```
233 Если (GEngine && GEngine->GetMainAudioDevice())
235   Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
236   Если (AudioDevice)
238     Если (FTaskGraphInterface::IsRunning())
240       Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([]() { FAudioThread::RunCommandOnAudioThread([]() { if (GEngine && GEngine->GetMainAudioDevice()) { GEngine->GetMainAudioDevice()->ResumeContext(); } }, TStatId()); }, TStatId(), NULL, ENamedThreads::GameThread)
251     Иначе
253       Вызывает AudioDevice->ResumeContext()
```

<a id="sym-1455646"></a>

## FAppEntry::ResumeAudioContext::__anon5d72e5bd0802

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 241 · function

```
FAppEntry::ResumeAudioContext::__anon5d72e5bd0802()
```

Лямбда AST · строки 241–249

```
240 Захват лямбды — []
242 Вызывает FAudioThread::RunCommandOnAudioThread([]() { if (GEngine && GEngine->GetMainAudioDevice()) { GEngine->GetMainAudioDevice()->ResumeContext(); } }, TStatId())
```

<a id="sym-1455647"></a>

## FAppEntry::ResumeAudioContext::__anon5d72e5bd0802::__anon5d72e5bd0902

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 243 · function

```
FAppEntry::ResumeAudioContext::__anon5d72e5bd0802::__anon5d72e5bd0902()
```

Лямбда AST · строки 243–248

```
242 Захват лямбды — []
244 Если (GEngine && GEngine->GetMainAudioDevice())
246   Вызывает GEngine->GetMainAudioDevice()->ResumeContext()
```

<a id="sym-1455648"></a>

## FAppEntry::RestartAudio

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 259 · function

```
void FAppEntry::RestartAudio()
```

AST · строки 259–286

```
261 Если (GEngine && GEngine->GetMainAudioDevice())
263   Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
265   Если (FTaskGraphInterface::IsRunning())
268     Вызывает IncrementAudioSuspendCounters()
270     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([]() { FAudioThread::RunCommandOnAudioThread([]() { if (GEngine && GEngine->GetMainAudioDevice()) { GEngine->GetMainAudioDevice()->ResumeContext(); } }, TStatId()); }, TStatId(), NULL, ENamedThreads::GameThread)
281   Иначе
283     Вызывает AudioDevice->ResumeContext()
```

<a id="sym-1455649"></a>

## FAppEntry::RestartAudio::__anon5d72e5bd0a02

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 271 · function

```
FAppEntry::RestartAudio::__anon5d72e5bd0a02()
```

Лямбда AST · строки 271–279

```
270 Захват лямбды — []
272 Вызывает FAudioThread::RunCommandOnAudioThread([]() { if (GEngine && GEngine->GetMainAudioDevice()) { GEngine->GetMainAudioDevice()->ResumeContext(); } }, TStatId())
```

<a id="sym-1455650"></a>

## FAppEntry::RestartAudio::__anon5d72e5bd0a02::__anon5d72e5bd0b02

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 273 · function

```
FAppEntry::RestartAudio::__anon5d72e5bd0a02::__anon5d72e5bd0b02()
```

Лямбда AST · строки 273–278

```
272 Захват лямбды — []
274 Если (GEngine && GEngine->GetMainAudioDevice())
276   Вызывает GEngine->GetMainAudioDevice()->ResumeContext()
```

<a id="sym-1455651"></a>

## FAppEntry::IncrementAudioSuspendCounters

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 288 · function

```
void FAppEntry::IncrementAudioSuspendCounters()
```

AST · строки 288–301

```
291 Если (FModuleManager::Get().IsModuleLoaded("IOSAudio"))
293   Вызывает FIOSAudioDevice::IncrementSuspendCounter()
297 Если (FModuleManager::Get().IsModuleLoaded("AudioMixerAudioUnit"))
299   Вызывает Audio::IncrementIOSAudioMixerPlatformSuspendCounter()
```

<a id="sym-1455652"></a>

## FAppEntry::DecrementAudioSuspendCounters

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 303 · function

```
void FAppEntry::DecrementAudioSuspendCounters()
```

AST · строки 303–316

```
306 Если (FModuleManager::Get().IsModuleLoaded("IOSAudio"))
308   Вызывает FIOSAudioDevice::DecrementSuspendCounter()
312 Если (FModuleManager::Get().IsModuleLoaded("AudioMixerAudioUnit"))
314   Вызывает Audio::DecrementIOSAudioMixerPlatformSuspendCounter()
```

<a id="sym-1455653"></a>

## FAppEntry::PreInit

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 318 · function

```
void FAppEntry::PreInit(IOSAppDelegate * AppDelegate,UIApplication * Application)
```

AST с фрагментами · строки 318–360

```
321 Ветка препроцессора — #if !UE_USE_SWIFT_UI_MAIN
323   Объявляет — IOSViewController* IOSController = [[IOSViewController alloc] init];
327   Записывает в IOSController.controllerUserInteractionEnabled значение true
329   Ветка препроцессора — #if PLATFORM_TVOS
332     Записывает в IOSController.controllerUserInteractionEnabled значение NO
336   Операция — AppDelegate.RootView
340   Ветка препроцессора — #if !PLATFORM_TVOS
343     Операция — #pragma clang diagnostic push
344     Операция — #pragma clang diagnostic ignored "-Wdeprecated-declarations"
345     Объявляет — UNUserNotificationCenter* currentNotificationCenter = [UNUserNotificationCenter currentNotificationCenter];
346     Если ([currentNotificationCenter respondsToSelector:@selector(setBadgeCount:withCompletionHandler:)]) { [currentNotificationCenter setBadgeCount:0 withCompletionHandler:nil]; }
350       Операция — else { // Setting applicationIconBadgeNumber to 0 also deletes all pending notifications from the Notification Center. Setting it to -1 // clears the badge count but doesn't delete pending notifications. This is an unofficial workaround and behaviour isn't documented. Application.applicationIconBadgeNumber = -1; }
356     Операция — #pragma clang diagnostic pop
```

<a id="sym-1455654"></a>

## MainThreadInit

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 362 · function

```
void MainThreadInit()
```

AST с фрагментами · строки 362–445

```
364 Вызывает FTaskTagScope::SetTagNone()
367 Ветка препроцессора — #if !UE_USE_SWIFT_UI_MAIN
368   Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate];
370   Ветка препроцессора — #if PLATFORM_VISIONOS
371     Объявляет — CGRect MainFrame = CGRectMake(0, 0, 1000, 1000);
372     Ветка препроцессора — #else
375       Объявляет — CGRect MainFrame = [[UIScreen mainScreen] bounds];
377       Ветка препроцессора — #if UE_IOS_SCENE_LIFECYCLE && !PLATFORM_TVOS
382         Если (UIWindowScene* WindowScene = AppDelegate.Window.windowScene)
384           Обновляет AppDelegate.InterfaceOrientation операцией = [WindowScene interfaceOrientation]; с AppDelegate.bDeviceInPortraitMode = UIInterfaceOrientationIsPortrait(AppDelegate.InterfaceOrientation)
387           Объявляет — const CGRect SceneBounds = WindowScene.coordinateSpace.bounds;
388           Если (SceneBounds.size.width > 0 && SceneBounds.size.height > 0)
390             Записывает в MainFrame значение SceneBounds
400         Если (AppDelegate.InterfaceOrientation != UIInterfaceOrientationUnknown)
402           Записывает в FIOSApplication::CachedOrientation значение AppDelegate.InterfaceOrientation
420   Объявляет — CGRect FullResolutionRect = MainFrame;
423   Ветка препроцессора — #if BUILD_EMBEDDED_APP
425     Объявляет — FEmbeddedCallParamsHelper Helper;
426     Записывает в Helper.Command значение TEXT("inisareready")
427     Вызывает FEmbeddedDelegates::GetEmbeddedToNativeParamsDelegateForSubsystem(TEXT("native")).Broadcast(Helper)
429     Ветка препроцессора — #else
430       Обновляет AppDelegate.IOSView операцией = [[FIOSView alloc] initWithFrame:FullResolutionRect]; с AppDelegate.IOSView.clearsContextBeforeDrawing = NO
434       Ветка препроцессора — #if !PLATFORM_TVOS
435         Записывает в AppDelegate.IOSView.multipleTouchEnabled значение YES
439       Фрагмент с неоднозначным синтаксисом — [AppDelegate.RootView addSubview:AppDelegate.IOSView]; // initialize the backbuffer of the view (so the RHI can use it) [AppDelegate.IOSView CreateFramebuffer]
442       Операция — ;
```

<a id="sym-1455655"></a>

## FAppEntry::IsStartupMoviePlaying

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 448 · function

```
bool FAppEntry::IsStartupMoviePlaying()
```

AST · строки 448–451

```
450 Возвращает GEngine && GEngine->IsInitialized() && GetMoviePlayer() && GetMoviePlayer()->IsStartupMoviePlaying()
```

<a id="sym-1455656"></a>

## FAppEntry::PlatformInit

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 454 · function

```
void FAppEntry::PlatformInit()
```

AST с фрагментами · строки 454–499

```
458 Вызывает dispatch_async(dispatch_get_main_queue(), ^{ MainThreadInit(); })
461 Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate];
463 Ветка препроцессора — #if UE_USE_SWIFT_UI_MAIN
464   Ветка препроцессора — #if PLATFORM_VISIONOS
466     Объявляет — int ImmersiveStyle = 0;
467     Вызывает GConfig->GetInt(TEXT("/Script/VisionOSRuntimeSettings.VisionOSRuntimeSettings"), TEXT("ImmersiveStyle"), ImmersiveStyle, GEngineIni)
468     Объявляет — int UpperLimbVisibility = 2;
469     Вызывает GConfig->GetInt(TEXT("/Script/VisionOSRuntimeSettings.VisionOSRuntimeSettings"), TEXT("UpperLimbVisibility"), UpperLimbVisibility, GEngineIni)
470     Вызывает UE::SwiftMainBridgeNS::ConfigureImmersiveSpace(ImmersiveStyle, UpperLimbVisibility)
472   Вызывает GSwiftTriggerEvent->Wait()
473   Ветка препроцессора — #else
475     Цикл с условием — while (!AppDelegate.IOSView || !AppDelegate.IOSView->bIsInitialized)
477       Ветка препроцессора — #if BUILD_EMBEDDED_APP
480         Вызывает FTSTicker::GetCoreTicker().Tick(0.005f)
481         Вызывает FThreadManager::Get().Tick()
483       Вызывает FPlatformProcess::Sleep(0.005f)
487 Объявляет — FDisplayMetrics DisplayMetrics;
488 Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
489 Вызывает FSystemResolution::RequestResolutionChange(DisplayMetrics.PrimaryDisplayWidth, DisplayMetrics.PrimaryDisplayHeight, EWindowMode::Fullscreen)
490 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
492 Вызывает dispatch_async(dispatch_get_main_queue(), ^{ AppDelegate.bPlatformInit = true; #if !PLATFORM_TVOS && !PLATFORM_VISIONOS // Update rotation state now the game thread and taskgraph are ready [AppDelegate didRotate:nil]; #endif })
```

<a id="sym-1455657"></a>

## ApplyIOSCompatConfigRules

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 503 · function

```
void ApplyIOSCompatConfigRules()
```

AST · строки 503–531

```
505 Объявляет — TArray<FString> IOSCompatCVars;
506 Если (GConfig->GetArray(TEXT("IOSCompatCVars"), TEXT("CVars"), IOSCompatCVars, GEngineIni))
508   Объявляет — TSet<FString> AllowedCompatCVars(IOSCompatCVars);
509   Перебор — for (const TTuple<FString, FString>& Pair : FPlatformMisc::GetConfigRuleVars())
511     Объявляет — const FString& Key = Pair.Key;
512     Объявляет — const FString& Value = Pair.Value;
513     Объявляет — static const TCHAR IOSCompat[] = TEXT("IOSCompat.");
514     Если (Key.StartsWith(IOSCompat))
516       Объявляет — FString CVarName = Key.Mid(UE_ARRAY_COUNT(IOSCompat) - 1);
517       Если (AllowedCompatCVars.Contains(CVarName))
519         Объявляет — auto* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName);
520         Если (CVar)
524           Вызывает CVar->Set(*Value, ECVF_SetByHotfix)
525           Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Config rule compat Setting %s = %s"), *CVarName, *Value)
```

<a id="sym-1455658"></a>

## ShouldUseLoggingThread

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 533 · function

```
bool ShouldUseLoggingThread()
```

AST · строки 533–545

```
535 Объявляет — bool bAllowLoggingThread = false;
536 Вызывает GConfig->GetBool(FPlatformProperties::GetRuntimeSettingsClassName(), TEXT("bAllowLoggingThread"), bAllowLoggingThread, GEngineIni)
538 Объявляет — const FString* ConfigRulesOverride = FPlatformMisc::GetConfigRulesVariable(TEXT("AllowLoggingThread"));
539 Если (ConfigRulesOverride)
541   Записывает в bAllowLoggingThread значение ConfigRulesOverride->Equals("true", ESearchCase::IgnoreCase)
544 Возвращает bAllowLoggingThread
```

<a id="sym-1455659"></a>

## FAppEntry::Init

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 547 · function

```
void FAppEntry::Init()
```

AST с фрагментами · строки 547–635

```
549 Вызывает SCOPED_BOOT_TIMING("FAppEntry::Init()")
551 Объявляет — FDelegateHandle ConfigReadyHandle = FCoreDelegates::TSConfigReadyForUse().AddStatic(&ApplyIOSCompatConfigRules);
554 Вызывает GEngineLoop.PreInit(FCommandLine::Get())
557 Вызывает FModuleManager::LoadModuleChecked<IMessagingModule>("Messaging")
560 Вызывает NSLog(@"%s", "Initializing ULD Communications in game mode\n")
561 Вызывает GCommandSystem.Init()
564 Объявляет — bool bLowPower = [[NSProcessInfo processInfo] isLowPowerModeEnabled]; NSLog(@"Low power mode: %s", bLowPower ? "ENABLED" : "DISABLED");
567 Если (!ShouldUseLoggingThread())
569   Вызывает GLog->SetCurrentThreadAsPrimaryThread()
573 Если (gAppLaunchedWithLocalNotification)
575   Объявляет — ILocalNotificationService* notificationService = NULL;
578   Объявляет — FString ModuleName;
579   Вызывает GConfig->GetString(TEXT("LocalNotification"), TEXT("DefaultPlatformService"), ModuleName, GEngineIni)
581   Если (ModuleName.Len() > 0)
584     Объявляет — ILocalNotificationModule* module = FModuleManager::LoadModulePtr<ILocalNotificationModule>(*ModuleName);
587     Если (module != nullptr)
589       Записывает в notificationService значение module->GetLocalNotificationService()
590       Если (notificationService != NULL)
592         Вызывает notificationService->SetLaunchNotification(gLaunchLocalNotificationActivationEvent, gLaunchLocalNotificationFireDate)
599 Вызывает GEngineLoop.Init()
601 Ветка препроцессора — #if CSV_PROFILER
603   Вызывает FCsvProfiler::Get()->OnCSVProfileEndRequested().AddStatic([]() { bool bLowPower = [[NSProcessInfo processInfo]isLowPowerModeEnabled]; CSV_METADATA(TEXT("IOS/LowPowerMode"), bLowPower ? TEXT("1") : TEXT("0")); })
609 Ветка препроцессора — #if !UE_BUILD_SHIPPING
610   Объявляет — FIPv4Endpoint ConsoleTCP(FIPv4Address::InternalLoopback, 8888);
611   Если (ConsoleListener == nullptr)
613     Записывает в ConsoleListener значение new TcpConsoleListener(ConsoleTCP)
616   Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddLambda([]() { if (ConsoleListener) { delete ConsoleListener; ConsoleListener = nullptr; } })
624   Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddLambda([ConsoleTCP]() { if (ConsoleListener == nullptr) { ConsoleListener = new TcpConsoleListener(ConsoleTCP); } })
```

<a id="sym-1455660"></a>

## FAppEntry::Init::__anon5d72e5bd0c02

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 603 · function

```
FAppEntry::Init::__anon5d72e5bd0c02()
```

Лямбда AST с фрагментами · строки 603–606

```
603 Захват лямбды — []
604 Объявляет — bool bLowPower = [[NSProcessInfo processInfo]isLowPowerModeEnabled]; CSV_METADATA(TEXT("IOS/LowPowerMode"), bLowPower ? TEXT("1") : TEXT("0"));
```

<a id="sym-1455661"></a>

## FAppEntry::Init::__anon5d72e5bd0d02

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 617 · function

```
FAppEntry::Init::__anon5d72e5bd0d02()
```

Лямбда AST · строки 617–623

```
616 Захват лямбды — []
618 Если (ConsoleListener)
620   Операция — delete ConsoleListener
621   Записывает в ConsoleListener значение nullptr
```

<a id="sym-1455662"></a>

## FAppEntry::Init::__anon5d72e5bd0e02

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 625 · function

```
FAppEntry::Init::__anon5d72e5bd0e02()
```

Лямбда AST · строки 625–630

```
624 Захват лямбды — [ConsoleTCP]
626 Если (ConsoleListener == nullptr)
628   Записывает в ConsoleListener значение new TcpConsoleListener(ConsoleTCP)
```

<a id="sym-1455663"></a>

## FAppEntry::Tick

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 642 · function

```
void FAppEntry::Tick()
```

AST · строки 642–660

```
644 Ветка препроцессора — #if BUILD_EMBEDDED_APP
645   Записывает в GWasTickSuspended значение false
647 Вызывает UE::ThermalStats::GetAndPushStats()
649 Если (AudioContextResumeTime != 0)
651   Если (FPlatformTime::Seconds() >= AudioContextResumeTime)
653     Вызывает ResumeAudioContext()
654     Записывает в AudioContextResumeTime значение 0
659 Вызывает GEngineLoop.Tick()
```

<a id="sym-1455664"></a>

## FAppEntry::SuspendTick

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 662 · function

```
void FAppEntry::SuspendTick()
```

AST · строки 662–682

```
664 Ветка препроцессора — #if BUILD_EMBEDDED_APP
665   Объявляет — static double PreviousTime = FPlatformTime::Seconds();
666   Если (!GWasTickSuspended)
668     Записывает в GWasTickSuspended значение true
670     Записывает в PreviousTime значение FPlatformTime::Seconds()
673   Объявляет — float DeltaTime = FPlatformTime::Seconds() - PreviousTime;
674   Записывает в PreviousTime значение FPlatformTime::Seconds()
677   Вызывает FEmbeddedCommunication::TickGameThread(DeltaTime)
678   Вызывает FCoreDelegates::MobileBackgroundTickDelegate.Broadcast(DeltaTime)
681 Вызывает FPlatformProcess::Sleep(0.1f)
```

<a id="sym-1455665"></a>

## FAppEntry::Shutdown

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 684 · function

```
void FAppEntry::Shutdown()
```

AST с фрагментами · строки 684–695

```
686 Если (ConsoleListener)
688   Операция — delete ConsoleListener
690 Вызывает NSLog(@"%s", "Shutting down Game ULD Communications\n")
691 Вызывает GCommandSystem.Shutdown()
694 Вызывает GEngineLoop.Exit()
```

<a id="sym-1455666"></a>

## EngineCrashHandler

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 703 · function

```
void EngineCrashHandler(const FGenericCrashContext & GenericContext)
```

AST · строки 703–725

```
705 Объявляет — const FIOSCrashContext& Context = static_cast<const FIOSCrashContext&>(GenericContext);
706 Вызывает Context.ReportCrash()
708 Если (GLog)
710   Вызывает GLog->Panic()
713 Если (GWarn)
715   Вызывает GWarn->Flush()
718 Если (GError)
720   Вызывает GError->Flush()
721   Вызывает GError->HandleError()
724 Возвращает Context.GenerateCrashInfo()
```

<a id="sym-1455667"></a>

## main

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 728 · function

```
int main(int argc,char * argv[])
```

AST с фрагментами · строки 728–763

```
730 Цикл — for(int Option = 1; Option < argc; Option++)
732   Обновляет GSavedCommandLine операцией += с TEXT(" ")
733   Обновляет GSavedCommandLine операцией += с UTF8_TO_TCHAR(argv[Option])
737 Записывает в GSavedCommandLine значение GSavedCommandLine.Replace(TEXT("$"), TEXT("\""))
739 Вызывает FIOSCommandLineHelper::InitCommandArgs(FString())
741 Ветка препроцессора — #if !UE_BUILD_SHIPPING
742   Если (FParse::Param(FCommandLine::Get(), TEXT("WaitForDebugger")))
744     Цикл с условием — while(!FPlatformMisc::IsDebuggerPresent())
746       Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Waiting for debugger...\n"))
747       Вызывает FPlatformProcess::Sleep(1.f)
749     Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Debugger attached.\n"))
753 Фрагмент с неоднозначным синтаксисом — #if !UE_ENABLE_IOS_CRASHDUMP if (FParse::Param(FCommandLine::Get(), TEXT("EnableIOSCrashDump"))) #endif { FPlatformMisc::SetCrashHandler(EngineCrashHandler); } @autoreleasepool { return UIApplicationMain(argc, argv, nil, NSStringFromClass([IOSAppDelegate class])); }
```

<a id="sym-1455668"></a>

## KickoffWithCompositingLayer

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 772 · function

```
void KickoffWithCompositingLayer(CP_OBJECT_cp_layer_renderer * Layer)
```

AST с фрагментами · строки 772–835

```
774 Ветка препроцессора — #if UE_USE_SWIFT_UI_MAIN
775   Объявляет — IOSAppDelegate* AppDelegate = [IOSAppDelegate GetDelegate];
779   Объявляет — cp_layer_renderer_properties_t Props = cp_layer_renderer_get_properties(Layer);
780   Объявляет — int NumViews = cp_layer_renderer_properties_get_view_count(Props);
782   Объявляет — NSMutableArray* Viewports = [NSMutableArray arrayWithCapacity:NumViews];
797   Объявляет — cp_frame_t SwiftLayerFrame = cp_layer_renderer_query_next_frame(Layer);
798   Объявляет — cp_drawable_t SwiftDrawable = cp_frame_query_drawable(SwiftLayerFrame);
799   Цикл — for (int ViewIndex = 0; ViewIndex < NumViews; ViewIndex++)
801     Объявляет — cp_view_t View = cp_drawable_get_view(SwiftDrawable, ViewIndex);
802     Объявляет — cp_view_texture_map_t TextureMap = cp_view_get_view_texture_map(View);
803     Объявляет — MTLViewport Viewport = cp_view_texture_map_get_viewport(TextureMap);
805     Объявляет — float X = Viewport.originX;
806     Объявляет — float Y = Viewport.originY;
807     Объявляет — float W = Viewport.width;
808     Объявляет — float H = Viewport.height;
809     Объявляет — NSValue* VPValue = [NSValue valueWithCGRect:CGRectMake(X, Y, W, H)]; [Viewports addObject:VPValue]; FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Adding eye viewport : [%f. %f] / [%f x %f]\n"), X, Y, W, H);
813   Вызывает cp_frame_start_submission(SwiftLayerFrame)
814   Объявляет — id<MTLDevice> Device = cp_layer_renderer_get_device(Layer);
815   Объявляет — id<MTLCommandQueue> CommandQueue = [[Device newCommandQueue] autorelease]; id<MTLCommandBuffer> CommandBuffer = [CommandQueue commandBuffer]; cp_drawable_encode_present(cp_frame_query_drawable(SwiftLayerFrame), CommandBuffer);
818   Фрагмент с неоднозначным синтаксисом — [CommandBuffer commit]
818   Операция — ;
819   Вызывает cp_frame_end_submission(SwiftLayerFrame)
823   Записывает в AppDelegate.SwiftLayerViewports значение Viewports
825   Объявляет — CGRect FirstViewport = [[AppDelegate.SwiftLayerViewports firstObject] CGRectValue]; FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Kicking off UE with Swift Layer. Commandline: %s\n"), *GSavedCommandLine);
828   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("NumViews: %d, Full size = %f x %f\n"), NumViews, FirstViewport.size.width, FirstViewport.size.height)
830   Записывает в AppDelegate.SwiftLayer значение Layer
833   Вызывает GSwiftTriggerEvent->Trigger()
```

<a id="sym-1455669"></a>

## KickoffEngine

Source/Runtime/Launch/Private/IOS/LaunchIOS.cpp, строка 840 · function

```
void KickoffEngine()
```

AST · строки 840–848

```
842 Ветка препроцессора — #if UE_USE_SWIFT_UI_MAIN
843   Вызывает FTaskTagScope::SetTagNone()
845   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Kicking off UE from Swift. Commandline: %s\n"), *GSavedCommandLine)
846   Вызывает GSwiftTriggerEvent->Trigger()
```

<a id="sym-1455670"></a>

## EnqueueConsoleCommand

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.cpp, строка 8 · prototype

```
void EnqueueConsoleCommand(uint8 * Command)
```

Реализация для этой записи пока не установлена.

<a id="sym-1455671"></a>

## TcpConsoleListener::TcpConsoleListener

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.cpp, строка 14 · function

```
TcpConsoleListener::TcpConsoleListener(const FIPv4Endpoint & InListenEndpoint)
```

AST · строки 14–21

```
15 Инициализирует — : ListenEndpoint(InListenEndpoint) , bStopping(false) , Listener(nullptr)
19 Вызывает UE_LOGF(LogTemp, Display, "Initializing TCPConsoleListener.")
20 Записывает в Thread значение FRunnableThread::Create(this, TEXT("TcpConsoleListener"), 128 * 1024, TPri_Normal)
```

<a id="sym-1455672"></a>

## TcpConsoleListener::~TcpConsoleListener

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.cpp, строка 23 · function

```
TcpConsoleListener::~TcpConsoleListener()
```

AST · строки 23–37

```
25 Вызывает UE_LOGF(LogTemp, Display, "Stopping TCPConsoleListener.")
26 Если (Listener)
28   Операция — delete Listener
29   Записывает в Listener значение nullptr
32 Если (Thread != nullptr)
34   Вызывает Thread->Kill(true)
35   Операция — delete Thread
```

<a id="sym-1455673"></a>

## TcpConsoleListener::HandleListenerConnectionAccepted

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.cpp, строка 39 · function

```
bool TcpConsoleListener::HandleListenerConnectionAccepted(FSocket * ClientSocket,const FIPv4Endpoint & ClientEndpoint)
```

AST · строки 39–43

```
41 Вызывает Connections.Add(ClientSocket)
42 Возвращает true
```

<a id="sym-1455674"></a>

## TcpConsoleListener::Exit

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.cpp, строка 48 · function

```
void TcpConsoleListener::Exit()
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-1455675"></a>

## TcpConsoleListener::Init

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.cpp, строка 54 · function

```
bool TcpConsoleListener::Init()
```

AST · строки 54–60

```
56 Записывает в Listener значение new FTcpListener(ListenEndpoint)
57 Вызывает Listener->OnConnectionAccepted().BindRaw(this, &TcpConsoleListener::HandleListenerConnectionAccepted)
59 Возвращает true
```

<a id="sym-1455676"></a>

## TcpConsoleListener::Run

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.cpp, строка 63 · function

```
uint32 TcpConsoleListener::Run()
```

AST · строки 63–108

```
65 Объявляет — static const SIZE_T CommandSize = 1024;
66 Объявляет — uint8 RecvBuffer[CommandSize];
68 Объявляет — TArray<FSocket*> ToRemove;
70 Цикл с условием — while (!bStopping)
72   Вызывает ToRemove.Empty()
74   Перебор — for (auto Connection : Connections)
76     Объявляет — uint32 PendingDataSize;
77     Если (Connection->HasPendingData(PendingDataSize))
79       Объявляет — int32 BytesRead = 0;
80       Вызывает memset(RecvBuffer, 0, CommandSize)
81       Если (Connection->Recv(RecvBuffer, CommandSize, BytesRead))
84         Объявляет — int32 BufferIdx = BytesRead - 1;
85         Цикл с условием — while (BufferIdx >= 0 && (RecvBuffer[BufferIdx] == '\n' || RecvBuffer[BufferIdx] == '\r'))
87           Записывает в RecvBuffer[BufferIdx--] значение 0
89         Вызывает UE_LOGF(LogTemp, Display, "Received TCP console command '%ls'", *FString(UTF8_TO_TCHAR(RecvBuffer)))
90         Вызывает EnqueueConsoleCommand(RecvBuffer)
92       Иначе
94         Вызывает ToRemove.Add(Connection)
99   Перебор — for (auto& Remove : ToRemove)
101     Вызывает Connections.Remove(Remove)
104   Вызывает FPlatformProcess::Sleep(0.5f)
107 Возвращает 0
```

<a id="sym-1455677"></a>

## TcpConsoleListener::Stop

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.cpp, строка 110 · function

```
void TcpConsoleListener::Stop()
```

AST · строки 110–119

```
112 Записывает в bStopping значение true
114 Если (Listener)
116   Операция — delete Listener
117   Записывает в Listener значение nullptr
```

<a id="sym-1455678"></a>

## TcpConsoleListener::TcpConsoleListener

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.h, строка 24 · prototype

```
TcpConsoleListener::TcpConsoleListener(const FIPv4Endpoint & InListenEndpoint)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455671)

Комментарий исходника

```
Creates and initializes a new instance.
```

<a id="sym-1455679"></a>

## TcpConsoleListener::~TcpConsoleListener

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.h, строка 27 · prototype

```
TcpConsoleListener::~TcpConsoleListener()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455672)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1455680"></a>

## TcpConsoleListener::Exit

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.h, строка 33 · prototype

```
void TcpConsoleListener::Exit()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455674)

<a id="sym-1455681"></a>

## TcpConsoleListener::Init

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.h, строка 34 · prototype

```
bool TcpConsoleListener::Init()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455675)

<a id="sym-1455682"></a>

## TcpConsoleListener::Run

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.h, строка 35 · prototype

```
uint32 TcpConsoleListener::Run()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455676)

<a id="sym-1455683"></a>

## TcpConsoleListener::Stop

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.h, строка 36 · prototype

```
void TcpConsoleListener::Stop()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455677)

<a id="sym-1455684"></a>

## TcpConsoleListener::HandleListenerConnectionAccepted

Source/Runtime/Launch/Private/IOS/TcpConsoleListener.h, строка 41 · prototype

```
bool TcpConsoleListener::HandleListenerConnectionAccepted(FSocket * ClientSocket,const FIPv4Endpoint & ClientEndpoint)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455673)

Комментарий исходника

```
Callback for accepted connections to the local server.
```

<a id="sym-1455685"></a>

## IMPLEMENT_MODULE

Source/Runtime/Launch/Private/Launch.cpp, строка 24 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,Launch)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1455686"></a>

## test_main

Source/Runtime/Launch/Private/Launch.cpp, строка 30 · function

```
int test_main(int argc,char ** argp)
```

AST · строки 30–33

```
32 Возвращает 0
```

<a id="sym-1455687"></a>

## EnginePreInit

Source/Runtime/Launch/Private/Launch.cpp, строка 38 · function

```
int32 EnginePreInit(const TCHAR * CmdLine)
```

AST · строки 38–43

```
40 Объявляет — int32 ErrorLevel = GEngineLoop.PreInit( CmdLine );
42 Возвращает ( ErrorLevel )
```

<a id="sym-1455688"></a>

## EngineInit

Source/Runtime/Launch/Private/Launch.cpp, строка 48 · function

```
int32 EngineInit()
```

AST · строки 48–53

```
50 Объявляет — int32 ErrorLevel = GEngineLoop.Init();
52 Возвращает ( ErrorLevel )
```

<a id="sym-1455689"></a>

## EngineTick

Source/Runtime/Launch/Private/Launch.cpp, строка 58 · function

```
void EngineTick(void)
```

Передаёт управление GEngineLoop.Tick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает GEngineLoop.Tick()
```

<a id="sym-1455690"></a>

## EngineExit

Source/Runtime/Launch/Private/Launch.cpp, строка 66 · function

```
void EngineExit(void)
```

AST · строки 66–72

```
69 Вызывает RequestEngineExit(TEXT("EngineExit() was called"))
71 Вызывает GEngineLoop.Exit()
```

<a id="sym-1455691"></a>

## LaunchStaticShutdownAfterError

Source/Runtime/Launch/Private/Launch.cpp, строка 77 · function

```
void LaunchStaticShutdownAfterError()
```

Передаёт управление TermGamePhys без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–81

```
80 Вызывает TermGamePhys()
```

<a id="sym-1455692"></a>

## GuardedMain

Source/Runtime/Launch/Private/Launch.cpp, строка 87 · function

```
int32 GuardedMain(const TCHAR * CmdLine)
```

AST с фрагментами · строки 87–205

```
89 Вызывает FTrackedActivity::GetEngineActivity().Update(TEXT("Starting"), FTrackedActivity::ELight::Yellow)
91 Объявляет — FTaskTagScope Scope(ETaskTag::EGameThread);
93 Записывает в GGameThreadId значение FPlatformTLS::GetCurrentThreadId()
94 Записывает в GIsGameThreadIdInitialized значение true
96 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
100   Объявляет — const bool bWaitForDebuggerAndBreak = FParse::Param(CmdLine, TEXT("waitforattach")) || FParse::Param(CmdLine, TEXT("WaitForDebugger"));
101   Объявляет — const bool bWaitForDebugger = bWaitForDebuggerAndBreak || FParse::Param(CmdLine, TEXT("WaitForAttachNoBreak")) || FParse::Param(CmdLine, TEXT("WaitForDebuggerNoBreak"));
103   Если (bWaitForDebugger)
105     Цикл с условием — while (!FPlatformMisc::IsDebuggerPresent())
107       Вызывает FPlatformProcess::Sleep(0.1f)
110     Если (bWaitForDebuggerAndBreak)
112       Вызывает UE_DEBUG_BREAK()
118 Вызывает BootTimingPoint("DefaultMain")
121 Вызывает FCoreDelegates::GetPreMainInitDelegate().Broadcast()
124 Объявляет — struct EngineLoopCleanupGuard { ~EngineLoopCleanupGuard() { // Don't shut down the engine on scope exit when we are running embedded // because the outer application will take care of that. if (!GUELibraryOverrideSettings.bIsEmbedded) { EngineExit(); } } } CleanupGuard;
141 Ветка препроцессора — #if PLATFORM_WINDOWS
142   Вызывает FCString::Strcpy(MiniDumpFilenameW, *FString::Printf(TEXT("unreal-v%i-%s.dmp"), FEngineVersion::Current().GetChangelist(), *FDateTime::Now().ToString()))
145 Вызывает FTrackedActivity::GetEngineActivity().Update(TEXT("Initializing"))
146 Объявляет — int32 ErrorLevel = EnginePreInit( CmdLine );
149 Если ( ErrorLevel != 0 || IsEngineExitRequested() )
151   Возвращает ErrorLevel
155 Объявляет — FScopedSlowTask SlowTask(100, NSLOCTEXT("EngineInit", "EngineInit_Loading", "Loading..."));
160 Вызывает SlowTask.EnterProgressFrame(80)
162 Вызывает SlowTask.EnterProgressFrame(20)
164 Ветка препроцессора — #if WITH_EDITOR
165   Если (GIsEditor)
167     Записывает в ErrorLevel значение EditorInit(GEngineLoop)
169   Фрагмент с неоднозначным синтаксисом — else
172 Записывает в ErrorLevel значение EngineInit()
176 Объявляет — double EngineInitializationTime = FPlatformTime::Seconds() - GStartTime;
177 Вызывает UE_LOGF(LogLoad, Log, "(Engine Initialization) Total time: %.2f seconds", EngineInitializationTime)
179 Вызывает ACCUM_LOADTIME(TEXT("EngineInitialization"), EngineInitializationTime)
181 Вызывает BootTimingPoint("Tick loop starting")
182 Вызывает DumpBootTiming()
184 Вызывает FTrackedActivity::GetEngineActivity().Update(TEXT("Ticking loop"), FTrackedActivity::ELight::Green)
188 Если (!GUELibraryOverrideSettings.bIsEmbedded)
190   Цикл с условием — while( !IsEngineExitRequested() )
192     Вызывает EngineTick()
196 Вызывает TRACE_BOOKMARK(TEXT("Tick loop end"))
198 Ветка препроцессора — #if WITH_EDITOR
199   Если ( GIsEditor )
201     Вызывает EditorExit()
204 Возвращает ErrorLevel
```

<a id="sym-1455693"></a>

## GuardedMain::EngineLoopCleanupGuard::~EngineLoopCleanupGuard

Source/Runtime/Launch/Private/Launch.cpp, строка 126 · function

```
GuardedMain::EngineLoopCleanupGuard::~EngineLoopCleanupGuard()
```

AST · строки 126–134

```
130 Если (!GUELibraryOverrideSettings.bIsEmbedded)
132   Вызывает EngineExit()
```

<a id="sym-1455694"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 320 · prototype

```
UE_TRACE_EVENT_BEGIN(Cpu,Frame,NoSync)
```

[Одноимённые определения макроса](macros.md#macro-1990)

<a id="sym-1455695"></a>

## FExecuteConcurrentWithSlateTickTask::FExecuteConcurrentWithSlateTickTask

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 367 · function

```
FExecuteConcurrentWithSlateTickTask::FExecuteConcurrentWithSlateTickTask(TFunction<void ()> InTickWithSlate,FEvent * InCompleteEvent)
```

AST · строки 367–372

```
368 Инициализирует — : TickWithSlate(InTickWithSlate) , CompleteEvent(InCompleteEvent)
371 Вызывает check(CompleteEvent)
```

<a id="sym-1455696"></a>

## FExecuteConcurrentWithSlateTickTask::GetStatId

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 374 · function

```
TStatId FExecuteConcurrentWithSlateTickTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FExecuteConcurrentWithSlateTickTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 374–377

```
376 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FExecuteConcurrentWithSlateTickTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1455697"></a>

## FExecuteConcurrentWithSlateTickTask::GetDesiredThread

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 379 · function

```
ENamedThreads::Type FExecuteConcurrentWithSlateTickTask::GetDesiredThread()
```

Возвращает результат CPrio_AsyncEndOfFrameGameTasks.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 379–382

```
381 Возвращает CPrio_AsyncEndOfFrameGameTasks.Get()
```

<a id="sym-1455698"></a>

## FExecuteConcurrentWithSlateTickTask::GetSubsequentsMode

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 384 · function

```
ESubsequentsMode::Type FExecuteConcurrentWithSlateTickTask::GetSubsequentsMode()
```

Границы Ctags · строки 384–384

```
384 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1455699"></a>

## FExecuteConcurrentWithSlateTickTask::DoTask

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 386 · function

```
void FExecuteConcurrentWithSlateTickTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 386–390

```
388 Вызывает TickWithSlate()
389 Вызывает CompleteEvent->Trigger()
```

<a id="sym-1455700"></a>

## FOutputDeviceTestExit::FOutputDeviceTestExit

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 402 · function

```
FOutputDeviceTestExit::FOutputDeviceTestExit(TArray<FString> && InExitPhrases)
```

AST · строки 402–405

```
403 Инициализирует — : ExitPhrases(InExitPhrases)
404 Пустое тело функции.
```

<a id="sym-1455701"></a>

## FOutputDeviceTestExit::~FOutputDeviceTestExit

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 406 · function

```
FOutputDeviceTestExit::~FOutputDeviceTestExit()
```

AST · строки 406–408

```
407 Пустое тело функции.
```

<a id="sym-1455702"></a>

## FOutputDeviceTestExit::RequestExit

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 409 · function

```
bool FOutputDeviceTestExit::RequestExit()
```

AST · строки 409–409

```
409 Возвращает !IsEngineExitRequested() && FoundExitPhrase
```

<a id="sym-1455703"></a>

## FOutputDeviceTestExit::RequestExitPhrase

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 410 · function

```
FString FOutputDeviceTestExit::RequestExitPhrase()
```

AST · строки 410–410

```
410 Возвращает FoundExitPhrase ? *FoundExitPhrase : FString()
```

<a id="sym-1455704"></a>

## FOutputDeviceTestExit::Serialize

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 411 · function

```
void FOutputDeviceTestExit::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 411–427

```
413 Если (FoundExitPhrase || IsEngineExitRequested())
415   Завершает вызов без значения
418 Перебор — for (auto& Phrase : ExitPhrases)
421   Если (FCString::Stristr(V, *Phrase) && !FCString::Stristr(V, TEXT("-testexit=")))
423     Записывает в FoundExitPhrase значение &Phrase
424     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1455705"></a>

## __anon5b36c4480102

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 435 · function

```
__anon5b36c4480102(const TArray<FString>& Args)
```

Лямбда AST с фрагментами · строки 435–493

```
434 Захват лямбды — []
436 Если ( Args.Num() == 0 )
438   Вызывает UE_LOGF(LogInit, Error, "Need to specify a commandlet name to run!")
439   Завершает вызов без значения
442 Объявляет — FString CommandletName = Args[0];
443 Объявляет — UClass* CommandletClass = nullptr;
445 Записывает в CommandletClass значение Cast<UClass>(StaticFindFirstObject(UClass::StaticClass(), *CommandletName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("looking for commandlet")))
446 Объявляет — int32 PeriodIdx;
447 Если (!CommandletClass && CommandletName.FindChar('.', PeriodIdx))
450   Вызывает FModuleManager::Get().LoadModule(*CommandletName.Left(PeriodIdx))
451   Записывает в CommandletClass значение FindFirstObject<UClass>(*CommandletName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("Looking for commandlet class"))
453 Если (!CommandletClass)
455   Вызывает UE_LOGF(LogInit, Error, "Commandlet class '%ls' not found!", *CommandletName)
456   Завершает вызов без значения
458 Объявляет — TStrongObjectPtr<UCommandlet> Commandlet( NewObject<UCommandlet>(GetTransientPackage(), CommandletClass) );
461 Объявляет — double CommandletExecutionStartTime = FPlatformTime::Seconds();
465 Объявляет — TArray<FString> CmdlineArgs = Args;
466 Вызывает CmdlineArgs.RemoveAt(0)
467 Объявляет — FString CommandletCommandLine = FString::Join(CmdlineArgs, TEXT(" "));
468 Вызывает Commandlet->ParseParms(*CommandletCommandLine)
470 Записывает в PRIVATE_GRunningCommandletClass значение CommandletClass
473 Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnCommandletPreMain", CoreDelegatesColor)
474 Вызывает FCoreDelegates::OnCommandletPreMain.Broadcast()
477 Объявляет — int32 ErrorLevel;
479 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*WriteToString<512>(TEXT("Commandlet Main "), Commandlet->GetFName()))
480 Объявляет — FTrackedActivityScope CommandletActivity(FTrackedActivity::GetEngineActivity(), *FString::Printf(TEXT("Running %s"), *Commandlet->GetName()), false, FTrackedActivity::ELight::Green);
481 Записывает в ErrorLevel значение Commandlet->Main(CommandletCommandLine)
485 Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnCommandletPostMain", CoreDelegatesColor)
486 Вызывает FCoreDelegates::OnCommandletPostMain.Broadcast()
489 Записывает в PRIVATE_GRunningCommandletClass значение nullptr
491 Объявляет — double CommandletExecutionTime = FPlatformTime::Seconds() - CommandletExecutionStartTime;
492 Фрагмент с неоднозначным синтаксисом — UE_LOG(LogInit, Display, LINE_TERMINATOR TEXT(
492 Операция — "Commandlet returned %d. Execution time:  %.2f seconds"), ErrorLevel, CommandletExecutionTime
```

<a id="sym-1455706"></a>

## FPakValidator::FPakValidator

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 500 · function

```
FPakValidator::FPakValidator()
```

AST · строки 500–503

```
502 Записывает в Handle значение FCoreDelegates::PakFileMountFailedDelegate.AddLambda([this](const FString& InError) { PakMountErrors.Add(InError); })
```

<a id="sym-1455707"></a>

## FPakValidator::FPakValidator::__anon5b36c4480202

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 502 · function

```
FPakValidator::FPakValidator::__anon5b36c4480202(const FString& InError)
```

Лямбда AST · строки 502–502

```
502 Захват лямбды — [this]
502 Вызывает PakMountErrors.Add(InError)
```

<a id="sym-1455708"></a>

## FPakValidator::~FPakValidator

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 505 · function

```
FPakValidator::~FPakValidator()
```

Передаёт управление FCoreDelegates::PakFileMountFailedDelegate.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 505–508

```
507 Вызывает FCoreDelegates::PakFileMountFailedDelegate.Remove(Handle)
```

<a id="sym-1455709"></a>

## FPakValidator::HasPakMountFailed

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 510 · function

```
bool FPakValidator::HasPakMountFailed() const
```

AST · строки 510–510

```
510 Возвращает !PakMountErrors.IsEmpty()
```

<a id="sym-1455710"></a>

## FPakValidator::HandlePakMountError

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 512 · function

```
void FPakValidator::HandlePakMountError()
```

AST · строки 512–564

```
514 Вызывает UE_LOGF(LogInit, Warning, "Corrupt or missing files detected: %ls", *FString::Join(PakMountErrors, TEXT(", ")))
515 Объявляет — const FText DialogTitle = LOCTEXT("Error.CorruptInstall.Title", "Corrupt/missing files detected");
517 Если (ILauncherCheckModule::Get().WasRanFromLauncher())
519   Объявляет — bool bRunVerifyInstallation = FMessageDialog::Open( EAppMsgCategory::Error, EAppMsgType::YesNo, EAppReturnType::No, LOCTEXT("Error.CorruptInstall.VerifyLauncher", "Corrupt or missing files detected. \n\nDo you want to verify your installation?"), DialogTitle ) == EAppReturnType::Yes;
527   Если (bRunVerifyInstallation)
529     Вызывает ILauncherCheckModule::Get().RunLauncher(ELauncherAction::AppVerifyInstallation)
531   Вызывает RequestEngineExit(TEXT("Corrupt files detected; running verify in launcher"))
533 Иначе
535   Ветка препроцессора — #if UE_BUILD_SHIPPING
536     Вызывает FMessageDialog::Open( EAppMsgCategory::Error, EAppMsgType::Ok, LOCTEXT("Error.CorruptInstall", "Corrupt or missing files detected. Please verify your installation."), DialogTitle )
542     Вызывает RequestEngineExit(TEXT("Corrupt or missing files detected; exiting"))
543     Ветка препроцессора — #else
544       Объявляет — constexpr int MAX_PAK_ERRORS { 10 };
545       Объявляет — const FString TruncatedMessage = PakMountErrors.Num() > MAX_PAK_ERRORS ? FString::Format(TEXT("(showing first {0} errors)"), { MAX_PAK_ERRORS }) : TEXT("");
546       Объявляет — const TConstArrayView<FString> PakMountErrorsSubset = MakeArrayView(PakMountErrors).Slice(0, FMath::Min(MAX_PAK_ERRORS, PakMountErrors.Num()));
547       Объявляет — const FString Message = FString::Format(TEXT("Corrupt or missing files detected {0}:\n{1}\n\nWould you like to continue loading anyway?"), { TruncatedMessage, FString::Join(PakMountErrorsSubset, TEXT("\n")) } );
550       Объявляет — bool bRequestExit = FMessageDialog::Open( EAppMsgCategory::Error, EAppMsgType::YesNo, EAppReturnType::No, FText::FromString(Message), DialogTitle ) == EAppReturnType::No;
558       Если (bRequestExit)
560         Вызывает RequestEngineExit(TEXT("Corrupt or missing files detected; exiting"))
```

<a id="sym-1455711"></a>

## FPakValidator::HandlePakMountError

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 574 · function

```
void FPakValidator::HandlePakMountError()
```

AST · строки 574–574

```
574 Пустое тело функции.
```

<a id="sym-1455712"></a>

## FPakValidator::HasPakMountFailed

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 575 · function

```
bool FPakValidator::HasPakMountFailed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 575–575

```
575 Возвращает false
```

<a id="sym-1455713"></a>

## InitializeStdOutDevice

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 589 · function

```
void InitializeStdOutDevice()
```

AST · строки 589–596

```
592 Вызывает check(!GScopedStdOut)
594 Записывает в GScopedStdOut значение MakeUnique<FOutputDeviceStdOutput>()
595 Вызывает GLog->AddOutputDevice(GScopedStdOut.Get())
```

<a id="sym-1455714"></a>

## ParseGameProjectFromCommandLine

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 599 · function

```
bool ParseGameProjectFromCommandLine(const TCHAR * InCmdLine,FString & OutProjectFilePath,FString & OutGameName)
```

AST · строки 599–643

```
601 Объявляет — FString ProjectFilePathOption;
603 Объявляет — const TCHAR *CmdLine = InCmdLine;
604 Объявляет — bool ParseProjectOptionResult = FParse::Value(CmdLine, TEXT("project="), ProjectFilePathOption);
605 Объявляет — FString FirstCommandLineToken = FParse::Token(CmdLine, 0);
609 Вызывает FirstCommandLineToken.TrimStartInline()
612 Записывает в OutProjectFilePath значение TEXT("")
613 Записывает в OutGameName значение TEXT("")
615 Если ( ( FirstCommandLineToken.Len() && !FirstCommandLineToken.StartsWith(TEXT("-"))) || ParseProjectOptionResult)
618   Объявляет — FString ProjectFilePath = ProjectFilePathOption.IsEmpty() ? FString(FirstCommandLineToken) : ProjectFilePathOption;
619   Если ( FPaths::GetExtension(ProjectFilePath) == FProjectDescriptor::GetExtension() )
621     Записывает в OutProjectFilePath значение ProjectFilePath
623     Записывает в OutGameName значение FPaths::GetBaseFilename(OutProjectFilePath)
624     Возвращает true
626   Иначе
626     Если (FPaths::IsRelative(ProjectFilePath) && FPlatformProperties::IsMonolithicBuild() == false && FPlatformProperties::IsMergedModulesBuild() == false)
629       Записывает в OutGameName значение MoveTemp(ProjectFilePath)
631       Записывает в OutProjectFilePath значение FPaths::Combine(*FPaths::RootDir(), *OutGameName, *FString(OutGameName + TEXT(".") + FProjectDescriptor::GetExtension()))
632       Возвращает true
636 Ветка препроцессора — #if WITH_EDITOR && WITH_ENGINE
637   Если (FEditorCommandLineUtils::ParseGameProjectPath(InCmdLine, OutProjectFilePath, OutGameName))
639     Возвращает true
642 Возвращает false
```

<a id="sym-1455715"></a>

## ReadInstalledProjectPath

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 646 · function

```
bool ReadInstalledProjectPath(FString & OutProjFilePath)
```

AST · строки 646–663

```
648 Если (FApp::IsInstalled())
650   Объявляет — FString ProjFilePath;
651   Если (FFileHelper::LoadFileToString(ProjFilePath, *(FPaths::RootDir() / TEXT("Engine/Build/InstalledProjectBuild.txt"))))
653     Вызывает ProjFilePath.TrimStartAndEndInline()
654     Если (ProjFilePath.Len() > 0)
656       Записывает в OutProjFilePath значение FPaths::RootDir() / ProjFilePath
657       Вызывает FPaths::NormalizeFilename(OutProjFilePath)
658       Возвращает true
662 Возвращает false
```

<a id="sym-1455716"></a>

## LaunchSetGameName

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 666 · function

```
bool LaunchSetGameName(const TCHAR * InCmdLine,FString & OutGameProjectFilePathUnnormalized)
```

AST с фрагментами · строки 666–771

```
668 Если (GIsGameAgnosticExe)
671   Вызывает FApp::SetProjectName(TEXT(""))
673   Объявляет — FString ProjFilePath;
674   Объявляет — FString LocalGameName;
675   Если (ParseGameProjectFromCommandLine(InCmdLine, ProjFilePath, LocalGameName) == true)
678     Если (FPlatformProperties::IsProgram() == false)
680       Вызывает FApp::SetProjectName(*LocalGameName)
682     Записывает в OutGameProjectFilePathUnnormalized значение ProjFilePath
683     Вызывает FPaths::SetProjectFilePath(ProjFilePath)
685   Ветка препроцессора — #if WITH_EDITOR
686     Вложенное определение — else if(ReadInstalledProjectPath(ProjFilePath))
697   Ветка препроцессора — #if UE_GAME
698     Операция — else { // Try to use the executable name as the game name. LocalGameName = FPlatformProcess::ExecutableName()
702     Объявляет — int32 FirstCharToRemove = INDEX_NONE;
703     Если (LocalGameName.FindChar(TCHAR('-'), FirstCharToRemove))
705       Вызывает LocalGameName.LeftInline(FirstCharToRemove, EAllowShrinking::No)
707     Вызывает FApp::SetProjectName(*LocalGameName)
710     Если (LocalGameName != TEXT("UnrealGame"))
712       Записывает в ProjFilePath значение FPaths::Combine(TEXT(".."), TEXT(".."), TEXT(".."), *LocalGameName, *FString(LocalGameName + TEXT(".") + FProjectDescriptor::GetExtension()))
713       Записывает в OutGameProjectFilePathUnnormalized значение ProjFilePath
714       Вызывает FPaths::SetProjectFilePath(ProjFilePath)
716     Фрагмент с неоднозначным синтаксисом — }
719   Объявляет — static bool bPrinted = false;
720   Если (!bPrinted)
722     Записывает в bPrinted значение true
723     Если (FApp::HasProjectName())
725       Вызывает UE_LOGF(LogInit, Display, "Running engine for game: %ls", FApp::GetProjectName())
727     Иначе
729       Если (FPlatformProperties::RequiresCookedData())
731         Вызывает UE_LOGF(LogInit, Fatal, "Non-agnostic games on cooked platforms require a uproject file be specified.")
733       Иначе
735         Вызывает UE_LOGF(LogInit, Display, "Running engine without a game")
740 Иначе
742   Объявляет — FString ProjFilePath;
743   Объявляет — FString LocalGameName;
744   Если (ParseGameProjectFromCommandLine(InCmdLine, ProjFilePath, LocalGameName) == true)
746     Если (FPlatformProperties::RequiresCookedData())
749       Если (LocalGameName != FApp::GetProjectName())
751         Вызывает UE_LOGF(LogInit, Fatal, "Non-agnostic games cannot load projects on cooked platforms - expected [%ls], found [%ls]", FApp::GetProjectName(), *LocalGameName)
755     Если (FPlatformProperties::IsProgram() == false)
757       Вызывает FApp::SetProjectName(*LocalGameName)
759     Записывает в OutGameProjectFilePathUnnormalized значение ProjFilePath
760     Вызывает FPaths::SetProjectFilePath(ProjFilePath)
764   Если (!FApp::HasProjectName())
766     Вызывает UE_LOGF(LogInit, Fatal,"Could not set game name!")
770 Возвращает true
```

<a id="sym-1455717"></a>

## LaunchFixProjectPathCase

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 773 · function

```
void LaunchFixProjectPathCase()
```

AST · строки 773–781

```
775 Если (FPaths::IsProjectFilePathSet())
777   Объявляет — FString ProjectFilePath = FPaths::GetProjectFilePath();
778   Объявляет — FString ProjectFilePathCorrectCase = FPaths::FindCorrectCase(ProjectFilePath);
779   Вызывает FPaths::SetProjectFilePath(ProjectFilePathCorrectCase)
```

<a id="sym-1455718"></a>

## LaunchFixGameNameCase

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 783 · function

```
void LaunchFixGameNameCase()
```

AST · строки 783–822

```
785 Ветка препроцессора — #if PLATFORM_DESKTOP && !IS_PROGRAM
787   Вызывает check(FApp::HasProjectName())
790   Если (FPaths::IsProjectFilePathSet())
792     Объявляет — const FString GameName(FPaths::GetBaseFilename(FPaths::GetProjectFilePath()));
794     Объявляет — const bool bGameNameMatchesProjectCaseSensitive = (FCString::Strcmp(*GameName, FApp::GetProjectName()) == 0);
795     Если (!bGameNameMatchesProjectCaseSensitive && (FApp::IsProjectNameEmpty() || GIsGameAgnosticExe || (GameName.Len() > 0 && GIsGameAgnosticExe)))
797       Если (GameName == FApp::GetProjectName())
799         Вызывает FApp::SetProjectName(*GameName)
801       Иначе
803         Объявляет — const FText Message = FText::Format( NSLOCTEXT("Core", "MismatchedGameNames", "The name of the .uproject file ('{0}') must match the name of the project passed in the command line ('{1}')."), FText::FromString(*GameName), FText::FromString(FApp::GetProjectName()));
807         Если (!GIsBuildMachine)
809           Вызывает UE_LOGF(LogInit, Warning, "%ls", *Message.ToString())
810           Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
812         Вызывает FApp::SetProjectName(TEXT(""))
813         Если (!GIsBuildMachine)
815           Вызывает exit(1)
817         Вызывает UE_LOGF(LogInit, Fatal, "%ls", *Message.ToString())
```

<a id="sym-1455719"></a>

## ConditionallyCreateFileWrapper

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 825 · function

```
IPlatformFile * ConditionallyCreateFileWrapper(const TCHAR * Name,IPlatformFile * CurrentPlatformFile,const TCHAR * CommandLine,bool * OutFailedToInitialize=nullptr,bool * bOutShouldBeUsed=nullptr)
```

AST · строки 825–858

```
827 Если (OutFailedToInitialize)
829   Записывает в *OutFailedToInitialize значение false
831 Если ( bOutShouldBeUsed )
833   Записывает в *bOutShouldBeUsed значение false
835 Объявляет — IPlatformFile* WrapperFile = FPlatformFileManager::Get().GetPlatformFile(Name);
836 Если (WrapperFile != nullptr && WrapperFile->ShouldBeUsed(CurrentPlatformFile, CommandLine))
838   Если ( bOutShouldBeUsed )
840     Записывает в *bOutShouldBeUsed значение true
842   Если (WrapperFile->Initialize(CurrentPlatformFile, CommandLine) == false)
844     Если (OutFailedToInitialize)
846       Записывает в *OutFailedToInitialize значение true
849     Записывает в WrapperFile значение nullptr
852 Иначе
855   Записывает в WrapperFile значение nullptr
857 Возвращает WrapperFile
```

<a id="sym-1455720"></a>

## LaunchCheckForFileOverride

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 864 · function

```
bool LaunchCheckForFileOverride(const TCHAR * CmdLine,bool & OutFileOverrideFound)
```

AST · строки 864–1034

```
866 Записывает в OutFileOverrideFound значение false
869 Объявляет — IPlatformFile* CurrentPlatformFile = &FPlatformFileManager::Get().GetPlatformFile();
873 Объявляет — IPlatformFile* NetworkPlatformFile = nullptr;
875 Ветка препроцессора — #if !UE_BUILD_SHIPPING
876   Если (!NetworkPlatformFile)
878     Записывает в NetworkPlatformFile значение ConditionallyCreateFileWrapper(TEXT("StorageServerClient"), CurrentPlatformFile, CmdLine)
879     Если (NetworkPlatformFile)
881       Записывает в CurrentPlatformFile значение NetworkPlatformFile
882       Вызывает FPlatformFileManager::Get().SetPlatformFile(*CurrentPlatformFile)
886       Если (UE::IsUsingZenPakFileStreaming())
888         Вызывает FPlatformFileManager::Get().SetPlatformPhysical(*CurrentPlatformFile)
894   Объявляет — bool bShouldInitializeNetwork = !NetworkPlatformFile;
895   Цикл с условием — while (bShouldInitializeNetwork)
897     Объявляет — bool bShouldUseStreamingFile = false;
898     Записывает в NetworkPlatformFile значение ConditionallyCreateFileWrapper(TEXT("StreamingFile"), CurrentPlatformFile, CmdLine, &bShouldInitializeNetwork, &bShouldUseStreamingFile)
899     Если (NetworkPlatformFile)
901       Записывает в CurrentPlatformFile значение NetworkPlatformFile
902       Вызывает FPlatformFileManager::Get().SetPlatformFile(*CurrentPlatformFile)
907     Если (!bShouldUseStreamingFile && !NetworkPlatformFile)
909       Записывает в NetworkPlatformFile значение ConditionallyCreateFileWrapper(TEXT("NetworkFile"), CurrentPlatformFile, CmdLine, &bShouldInitializeNetwork)
910       Если (NetworkPlatformFile)
912         Записывает в CurrentPlatformFile значение NetworkPlatformFile
913         Вызывает FPlatformFileManager::Get().SetPlatformFile(*CurrentPlatformFile)
917     Если (bShouldInitializeNetwork)
919       Объявляет — FString HostIpString;
920       Вызывает FParse::Value(CmdLine, TEXT("-FileHostIP="), HostIpString)
921       Ветка препроцессора — #if PLATFORM_REQUIRES_FILESERVER
922         Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Failed to connect to file server at %s. RETRYING in 5s.\n"), *HostIpString)
923         Вызывает FPlatformProcess::Sleep(5.0f)
924         Объявляет — constexpr uint32 Result = 2;
925         Ветка препроцессора — #else //PLATFORM_REQUIRES_FILESERVER
927           Объявляет — FString Error = FString::Printf(TEXT("Failed to connect to any of the following file servers:\n\n    %s\n\nWould you like to try again? No will fallback to local disk files, Cancel will quit."), *HostIpString.Replace( TEXT("+"), TEXT("\n    ")));
928           Объявляет — uint32 Result = FMessageDialog::Open( EAppMsgType::YesNoCancel, FText::FromString( Error ) );
931       Если (Result == EAppReturnType::No)
933         Выходит из ближайшего цикла или switch — break;
935       Иначе
935         Если (Result == EAppReturnType::Cancel)
938           Возвращает false
943 Если (UE::IsUsingZenPakFileStreaming() || !NetworkPlatformFile)
945   Объявляет — FPakValidator Validator;
946   Объявляет — IPlatformFile* PlatformFile = ConditionallyCreateFileWrapper(TEXT("PakFile"), CurrentPlatformFile, CmdLine);
947   Если (Validator.HasPakMountFailed())
949     Вызывает Validator.HandlePakMountError()
950     Если (IsEngineExitRequested())
952       Возвращает false
955   Если (PlatformFile)
957     Записывает в CurrentPlatformFile значение PlatformFile
958     Вызывает FPlatformFileManager::Get().SetPlatformFile(*CurrentPlatformFile)
962 Если (!NetworkPlatformFile)
964   Объявляет — IPlatformFile* PlatformFile = ConditionallyCreateFileWrapper(TEXT("CachedReadFile"), CurrentPlatformFile, CmdLine);
965   Если (PlatformFile)
967     Записывает в CurrentPlatformFile значение PlatformFile
968     Вызывает FPlatformFileManager::Get().SetPlatformFile(*CurrentPlatformFile)
971   Записывает в PlatformFile значение ConditionallyCreateFileWrapper(TEXT("SandboxFile"), CurrentPlatformFile, CmdLine)
972   Если (PlatformFile)
974     Записывает в CurrentPlatformFile значение PlatformFile
975     Вызывает FPlatformFileManager::Get().SetPlatformFile(*CurrentPlatformFile)
979 Ветка препроцессора — #if !UE_BUILD_SHIPPING
982   Объявляет — IPlatformFile* PlatformFile = ConditionallyCreateFileWrapper(TEXT("ProfileFile"), CurrentPlatformFile, CmdLine);
983   Если (PlatformFile)
985     Записывает в CurrentPlatformFile значение PlatformFile
986     Вызывает FPlatformFileManager::Get().SetPlatformFile(*CurrentPlatformFile)
990   Объявляет — IPlatformFile* PlatformFile = ConditionallyCreateFileWrapper(TEXT("SimpleProfileFile"), CurrentPlatformFile, CmdLine);
991   Если (PlatformFile)
993     Записывает в CurrentPlatformFile значение PlatformFile
994     Вызывает FPlatformFileManager::Get().SetPlatformFile(*CurrentPlatformFile)
999   Объявляет — IPlatformFile* PlatformFile = ConditionallyCreateFileWrapper(TEXT("FileReadStats"), CurrentPlatformFile, CmdLine);
1000   Если (PlatformFile)
1002     Записывает в CurrentPlatformFile значение PlatformFile
1003     Вызывает FPlatformFileManager::Get().SetPlatformFile(*CurrentPlatformFile)
1008   Объявляет — IPlatformFile* PlatformFile = ConditionallyCreateFileWrapper(TEXT("FileOpenLog"), CurrentPlatformFile, CmdLine);
1009   Если (PlatformFile)
1011     Записывает в CurrentPlatformFile значение PlatformFile
1012     Вызывает FPlatformFileManager::Get().SetPlatformFile(*CurrentPlatformFile)
1019 Объявляет — IPlatformFile* PlatformFile = ConditionallyCreateFileWrapper(TEXT("LogFile"), CurrentPlatformFile, CmdLine);
1020 Если (PlatformFile)
1022   Записывает в CurrentPlatformFile значение PlatformFile
1023   Вызывает FPlatformFileManager::Get().SetPlatformFile(*CurrentPlatformFile)
1028 Записывает в OutFileOverrideFound значение (CurrentPlatformFile != &FPlatformFileManager::Get().GetPlatformFile())
1031 Вызывает CSV_METADATA(TEXT("ZenStreaming"), FPlatformFileManager::Get().FindPlatformFile(TEXT("StorageServer")) == nullptr ? TEXT("0") : TEXT("1"))
1033 Возвращает true
```

<a id="sym-1455721"></a>

## LaunchCheckForCommandLineAliases

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1041 · function

```
void LaunchCheckForCommandLineAliases(const FConfigFile & Config,TArray<FString> & PrevExpansions,bool & bChanged)
```

AST · строки 1041–1087

```
1043 Записывает в bChanged значение false
1045 Если (const FConfigSection* Section = Config.FindSection(TEXT("CommandLineAliases")))
1047   Объявляет — TArray<FString> Tokens;
1049   Объявляет — const TCHAR* Stream = FCommandLine::Get();
1050   Объявляет — FString NextToken;
1051   Цикл с условием — while (FParse::Token(Stream, NextToken, false))
1053     Вызывает Tokens.Add(NextToken)
1057   Цикл — for (FConfigSection::TConstIterator ConfigIt(*Section); ConfigIt; ++ConfigIt)
1059     Объявляет — FString Key = FString("-") + ConfigIt.Key().ToString();
1060     Объявляет — TArray<FString>::TIterator TokenIt(Tokens);
1061     Цикл с условием — while (TokenIt)
1063       Если (PrevExpansions.Contains(*TokenIt))
1065         Вызывает TokenIt.RemoveCurrent()
1066         Записывает в bChanged значение true
1067         Переходит к следующей итерации — continue;
1070       Если (*TokenIt == Key)
1072         Вызывает PrevExpansions.Add(MoveTemp(*TokenIt))
1073         Записывает в *TokenIt значение ConfigIt.Value().GetValue()
1074         Записывает в bChanged значение true
1077       Операция — ++TokenIt
1081   Если (bChanged)
1083     Объявляет — FString NewCommandLine = FString::Join(Tokens, TEXT(" "));
1084     Вызывает FCommandLine::Set(*NewCommandLine)
```

<a id="sym-1455722"></a>

## LaunchCheckForCmdLineFile

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1093 · function

```
void LaunchCheckForCmdLineFile(TArray<FString> & PrevExpansions,bool & bChanged)
```

AST · строки 1093–1202

```
1095 Записывает в bChanged значение false
1097 Объявляет — auto RemoveExpansion = [&bChanged]() { FString NewCommandLine = FCommandLine::Get(); FString Left; FString Right; if (NewCommandLine.Split(TEXT("-CmdLineFile="), &Left, &Right)) { FString NextToken; const TCHAR* Stream = *Right; if (FParse::Token(Stream, NextToken, /*bUseEscape=*/ false)) { Right = FString(Stream); } NewCommandLine = Left + TEXT(" ") + Right; NewCommandLine.TrimStartAndEndInline(); FCommandLine::Set(*NewCommandLine); bChanged = true; } };
1118 Объявляет — auto TryProcessFile = [&RemoveExpansion, &bChanged](const FString& InFilePath) { FString FileCmds; if (FFileHelper::LoadFileToString(FileCmds, *InFilePath)) { UE_LOGF(LogInit, Log, "Inserting commandline from file: %ls, %ls", *InFilePath, *FileCmds); FileCmds = FileCmds.TrimStartAndEnd(); if (FileCmds.Len() == 0) { RemoveExpansion(); return true; } FString NewCommandLine = FCommandLine::Get(); FString Left; FString Right; if (NewCommandLine.Split(TEXT("-CmdLineFile="), &Left, &Right)) { FString NextToken; const TCHAR* Stream = *Right; if (FParse::Token(Stream, NextToken, /*bUseEscape=*/ false)) { Right = FString(Stream); } NewCommandLine = Left + TEXT(" ") + FileCmds + TEXT(" ") + Right; NewCommandLine.TrimStartAndEndInline(); FCommandLine::Set(*NewCommandLine); bChanged = true; return true; } } return false; };
1155 Объявляет — FString CmdLineFile;
1156 Цикл с условием — while (FParse::Value(FCommandLine::Get(), TEXT("-CmdLineFile="), CmdLineFile))
1158   Если (!CmdLineFile.EndsWith(TEXT(".txt")))
1160     Вызывает UE_LOGF(LogInit, Warning, "Can only load commandline files ending with .txt, can't load: %ls", *CmdLineFile)
1161     Вызывает RemoveExpansion()
1162     Переходит к следующей итерации — continue;
1165   Если (PrevExpansions.Contains(CmdLineFile))
1168     Вызывает RemoveExpansion()
1169     Переходит к следующей итерации — continue;
1172   Объявляет — bool bFoundFile = TryProcessFile(CmdLineFile);
1173   Если (!bFoundFile && FPaths::ProjectDir().Len() > 0)
1175     Объявляет — const FString ProjectDir = FPaths::ProjectDir();
1176     Записывает в bFoundFile значение TryProcessFile(ProjectDir + CmdLineFile)
1177     Если (!bFoundFile)
1179       Объявляет — const FString ProjectPluginsDir = ProjectDir + TEXT("Plugins/");
1180       Объявляет — TArray<FString> DirectoryNames;
1181       Вызывает IFileManager::Get().IterateDirectory(*ProjectPluginsDir, [&](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { if (bIsDirectory && TryProcessFile(FString(FilenameOrDirectory) + TEXT("/") + CmdLineFile)) { bFoundFile = true; return false; } return true; })
1193   Если (!bFoundFile)
1195     Вызывает UE_LOGF(LogInit, Warning, "Failed to load commandline file '%ls'.", *CmdLineFile)
1196     Вызывает RemoveExpansion()
1197     Переходит к следующей итерации — continue;
1200   Вызывает PrevExpansions.Add(MoveTemp(CmdLineFile))
```

<a id="sym-1455723"></a>

## LaunchCheckForCmdLineFile::__anon5b36c4480302

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1098 · function

```
LaunchCheckForCmdLineFile::__anon5b36c4480302()
```

Лямбда AST · строки 1098–1116

```
1097 Захват лямбды — [&bChanged]
1099 Объявляет — FString NewCommandLine = FCommandLine::Get();
1100 Объявляет — FString Left;
1101 Объявляет — FString Right;
1102 Если (NewCommandLine.Split(TEXT("-CmdLineFile="), &Left, &Right))
1104   Объявляет — FString NextToken;
1105   Объявляет — const TCHAR* Stream = *Right;
1106   Если (FParse::Token(Stream, NextToken, /*bUseEscape=*/ false))
1108     Записывает в Right значение FString(Stream)
1111   Записывает в NewCommandLine значение Left + TEXT(" ") + Right
1112   Вызывает NewCommandLine.TrimStartAndEndInline()
1113   Вызывает FCommandLine::Set(*NewCommandLine)
1114   Записывает в bChanged значение true
```

<a id="sym-1455724"></a>

## LaunchCheckForCmdLineFile::__anon5b36c4480402

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1119 · function

```
LaunchCheckForCmdLineFile::__anon5b36c4480402(const FString& InFilePath)
```

Лямбда AST · строки 1119–1153

```
1118 Захват лямбды — [&RemoveExpansion, &bChanged]
1120 Объявляет — FString FileCmds;
1121 Если (FFileHelper::LoadFileToString(FileCmds, *InFilePath))
1123   Вызывает UE_LOGF(LogInit, Log, "Inserting commandline from file: %ls, %ls", *InFilePath, *FileCmds)
1125   Записывает в FileCmds значение FileCmds.TrimStartAndEnd()
1126   Если (FileCmds.Len() == 0)
1128     Вызывает RemoveExpansion()
1129     Возвращает true
1132   Объявляет — FString NewCommandLine = FCommandLine::Get();
1133   Объявляет — FString Left;
1134   Объявляет — FString Right;
1135   Если (NewCommandLine.Split(TEXT("-CmdLineFile="), &Left, &Right))
1137     Объявляет — FString NextToken;
1138     Объявляет — const TCHAR* Stream = *Right;
1139     Если (FParse::Token(Stream, NextToken, /*bUseEscape=*/ false))
1141       Записывает в Right значение FString(Stream)
1144     Записывает в NewCommandLine значение Left + TEXT(" ") + FileCmds + TEXT(" ") + Right
1145     Вызывает NewCommandLine.TrimStartAndEndInline()
1146     Вызывает FCommandLine::Set(*NewCommandLine)
1147     Записывает в bChanged значение true
1148     Возвращает true
1152 Возвращает false
```

<a id="sym-1455725"></a>

## LaunchCheckForCmdLineFile::__anon5b36c4480502

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1182 · function

```
bool LaunchCheckForCmdLineFile::__anon5b36c4480502(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 1182–1189

```
1181 Захват лямбды — [&]
1183 Если (bIsDirectory && TryProcessFile(FString(FilenameOrDirectory) + TEXT("/") + CmdLineFile))
1185   Записывает в bFoundFile значение true
1186   Возвращает false
1188 Возвращает true
```

<a id="sym-1455726"></a>

## LaunchHasIncompleteGameName

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1205 · function

```
bool LaunchHasIncompleteGameName()
```

AST · строки 1205–1223

```
1207 Если ( FApp::HasProjectName() && !FPaths::IsProjectFilePathSet() )
1211   Объявляет — const FString NonSuffixedGameFolder = FPaths::RootDir() / FApp::GetProjectName();
1212   Если (FPlatformFileManager::Get().GetPlatformFile().DirectoryExists(*NonSuffixedGameFolder) == false)
1214     Объявляет — const FString SuffixedGameFolder = NonSuffixedGameFolder + TEXT("Game");
1215     Если (FPlatformFileManager::Get().GetPlatformFile().DirectoryExists(*SuffixedGameFolder))
1217       Возвращает true
1222 Возвращает false
```

<a id="sym-1455727"></a>

## LaunchUpdateMostRecentProjectFile

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1226 · function

```
void LaunchUpdateMostRecentProjectFile()
```

AST · строки 1226–1257

```
1229 Объявляет — const FString& AutoLoadProjectFileName = IProjectManager::Get().GetAutoLoadProjectFileName();
1230 Объявляет — FString RecentProjectFileContents;
1231 Если ( FFileHelper::LoadFileToString(RecentProjectFileContents, *AutoLoadProjectFileName) )
1233   Если ( RecentProjectFileContents.Len() )
1235     Объявляет — const FString AutoLoadInProgressFilename = AutoLoadProjectFileName + TEXT(".InProgress");
1236     Если ( FPlatformFileManager::Get().GetPlatformFile().FileExists(*AutoLoadInProgressFilename) )
1241       Вызывает UE_LOGF(LogInit, Display, "There was a problem auto-loading %ls. Auto-load will be disabled until the editor successfully starts up with a project.", *RecentProjectFileContents)
1243     Иначе
1243       Если ( FPlatformFileManager::Get().GetPlatformFile().FileExists(*RecentProjectFileContents) )
1246         Вызывает FApp::SetProjectName(*FPaths::GetBaseFilename(RecentProjectFileContents))
1247         Вызывает FPaths::SetProjectFilePath(RecentProjectFileContents)
1248         Вызывает UE_LOGF(LogInit, Display, "Loading recent project file: %ls", *RecentProjectFileContents)
1253         Вызывает FFileHelper::SaveStringToFile(TEXT(""), *AutoLoadInProgressFilename)
```

<a id="sym-1455728"></a>

## OnStartupContentMounted

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1260 · prototype

```
void OnStartupContentMounted(FInstallBundleRequestResultInfo Result,bool bDumpEarlyConfigReads,bool bDumpEarlyPakFileReads,bool bReloadConfig,bool bForceQuitAfterEarlyReads)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455783)

<a id="sym-1455729"></a>

## DumpEarlyReads

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1262 · prototype

```
void DumpEarlyReads(bool bDumpEarlyConfigReads,bool bDumpEarlyPakFileReads,bool bForceQuitAfterEarlyReads)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455784)

<a id="sym-1455730"></a>

## HandleConfigReload

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1263 · prototype

```
void HandleConfigReload(bool bReloadConfig)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455785)

<a id="sym-1455731"></a>

## GetTypeHash

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1274 · function

```
uint32 GetTypeHash(const FFileInPakFileHistory & H)
```

AST · строки 1274–1279

```
1276 Объявляет — uint32 Hash = GetTypeHash(H.PakFileName);
1277 Записывает в Hash значение HashCombine(Hash, GetTypeHash(H.FileName))
1278 Возвращает Hash
```

<a id="sym-1455732"></a>

## operator ==

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1280 · function

```
bool operator ==(const FFileInPakFileHistory & A,const FFileInPakFileHistory & B)
```

AST · строки 1280–1283

```
1282 Возвращает A.PakFileName == B.PakFileName && A.FileName == B.FileName
```

<a id="sym-1455733"></a>

## FFileInPakFileHistoryHelper::OnFileOpenedForRead

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1288 · function

```
void FFileInPakFileHistoryHelper::OnFileOpenedForRead(const TCHAR * PakFileName,const TCHAR * FileName)
```

AST · строки 1288–1294

```
1292 Объявляет — FScopeLock ScopeLock(&HistoryLock);
1293 Вызывает History.Emplace(FFileInPakFileHistory{ PakFileName, FileName })
```

<a id="sym-1455734"></a>

## FFileInPakFileHistoryHelper::FFileInPakFileHistoryHelper

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1297 · function

```
FFileInPakFileHistoryHelper::FFileInPakFileHistoryHelper()
```

AST · строки 1297–1300

```
1299 Вызывает FCoreDelegates::GetOnFileOpenedForReadFromPakFile().AddRaw(this, &FFileInPakFileHistoryHelper::OnFileOpenedForRead)
```

<a id="sym-1455735"></a>

## FFileInPakFileHistoryHelper::~FFileInPakFileHistoryHelper

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1302 · function

```
FFileInPakFileHistoryHelper::~FFileInPakFileHistoryHelper()
```

AST · строки 1302–1305

```
1304 Вызывает FCoreDelegates::GetOnFileOpenedForReadFromPakFile().RemoveAll(this)
```

<a id="sym-1455736"></a>

## FFileInPakFileHistoryHelper::DumpHistory

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1307 · function

```
void FFileInPakFileHistoryHelper::DumpHistory()
```

AST · строки 1307–1345

```
1309 Объявляет — FScopeLock ScopeLock(&HistoryLock);
1311 Вызывает History.Sort([](const FFileInPakFileHistory& A, const FFileInPakFileHistory& B) { if (A.PakFileName == B.PakFileName) { return A.FileName < B.FileName; } return A.PakFileName < B.PakFileName; })
1321 Объявляет — const FString SavePath = FPaths::ProjectLogDir() / TEXT("FilesLoadedFromPakFiles.csv");
1323 Объявляет — FArchive* Writer = IFileManager::Get().CreateFileWriter(*SavePath, FILEWRITE_NoFail);
1325 Объявляет — auto WriteLine = [Writer](FString&& Line) { UE_LOGF(LogInit, Display, "%ls", *Line); FTCHARToUTF8 UTF8String(*(MoveTemp(Line) + LINE_TERMINATOR)); Writer->Serialize((UTF8CHAR*)UTF8String.Get(), UTF8String.Length()); };
1332 Вызывает UE_LOGF(LogInit, Display, "Dumping History of files read from Paks to %ls", *SavePath)
1333 Вызывает UE_LOGF(LogInit, Display, "Begin History of files read from Paks")
1334 Вызывает UE_LOGF(LogInit, Display, "------------------------------------------------------")
1335 Вызывает WriteLine(FString::Printf(TEXT("PakFile, File")))
1336 Перебор — for (const FFileInPakFileHistory& H : History)
1338   Вызывает WriteLine(FString::Printf(TEXT("%s, %s"), *H.PakFileName, *H.FileName))
1340 Вызывает UE_LOGF(LogInit, Display, "------------------------------------------------------")
1341 Вызывает UE_LOGF(LogInit, Display, "End History of files read from Paks")
1343 Операция — delete Writer
1344 Записывает в Writer значение nullptr
```

<a id="sym-1455737"></a>

## FFileInPakFileHistoryHelper::DumpHistory::__anon5b36c4480602

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1312 · function

```
FFileInPakFileHistoryHelper::DumpHistory::__anon5b36c4480602(const FFileInPakFileHistory& A, const FFileInPakFileHistory& B)
```

Лямбда AST · строки 1312–1319

```
1311 Захват лямбды — []
1313 Если (A.PakFileName == B.PakFileName)
1315   Возвращает A.FileName < B.FileName
1318 Возвращает A.PakFileName < B.PakFileName
```

<a id="sym-1455738"></a>

## FFileInPakFileHistoryHelper::DumpHistory::__anon5b36c4480702

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1326 · function

```
FFileInPakFileHistoryHelper::DumpHistory::__anon5b36c4480702(FString&& Line)
```

Лямбда AST · строки 1326–1330

```
1325 Захват лямбды — [Writer]
1327 Вызывает UE_LOGF(LogInit, Display, "%ls", *Line)
1328 Объявляет — FTCHARToUTF8 UTF8String(*(MoveTemp(Line) + LINE_TERMINATOR));
1329 Вызывает Writer->Serialize((UTF8CHAR*)UTF8String.Get(), UTF8String.Length())
```

<a id="sym-1455739"></a>

## RecordFileReadsFromPaks

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1350 · function

```
void RecordFileReadsFromPaks()
```

AST · строки 1350–1355

```
1352 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1353   Записывает в FileInPakFileHistoryHelper значение MakeUnique<FFileInPakFileHistoryHelper>()
```

<a id="sym-1455740"></a>

## DumpRecordedFileReadsFromPaks

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1357 · function

```
void DumpRecordedFileReadsFromPaks()
```

AST · строки 1357–1365

```
1359 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1360   Если (FileInPakFileHistoryHelper)
1362     Вызывает FileInPakFileHistoryHelper->DumpHistory()
```

<a id="sym-1455741"></a>

## DeleteRecordedFileReadsFromPaks

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1367 · function

```
void DeleteRecordedFileReadsFromPaks()
```

AST · строки 1367–1372

```
1369 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1370   Записывает в FileInPakFileHistoryHelper значение nullptr
```

<a id="sym-1455742"></a>

## FEngineLoop::FEngineLoop

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1380 · function

```
FEngineLoop::FEngineLoop()
```

Границы Ctags · строки 1380–1384

```
1384 Пустое тело функции.
```

<a id="sym-1455743"></a>

## FEngineLoop::OverrideProjectModule

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1390 · function

```
void FEngineLoop::OverrideProjectModule(const FString & InOriginalProjectModuleName,const FString & InReplacementProjectModuleName)
```

AST · строки 1390–1396

```
1392 Записывает в OriginalProjectModuleName значение InOriginalProjectModuleName
1393 Записывает в ReplacementProjectModuleName значение InReplacementProjectModuleName
1394 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("OverrideProjectModule : OriginalProjectModuleName=%s, ReplacementProjectModuleName=%s\n"), *OriginalProjectModuleName, *ReplacementProjectModuleName)
```

<a id="sym-1455744"></a>

## FEngineLoop::PreInit

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1398 · function

```
int32 FEngineLoop::PreInit(int32 ArgC,TCHAR * ArgV[],const TCHAR * AdditionalCommandline)
```

AST · строки 1398–1404

```
1400 Объявляет — FString CmdLine = FCommandLine::BuildFromArgV(nullptr, ArgC, ArgV, AdditionalCommandline);
1403 Возвращает GEngineLoop.PreInit(*CmdLine)
```

<a id="sym-1455745"></a>

## IsServerDelegateForOSS

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1407 · function

```
bool IsServerDelegateForOSS(FName WorldContextHandle)
```

AST · строки 1407–1452

```
1409 Если (IsRunningDedicatedServer())
1411   Возвращает true
1414 Объявляет — UWorld* World = nullptr;
1415 Ветка препроцессора — #if WITH_EDITOR
1416   Если (GEngine && WorldContextHandle != NAME_None)
1418     Объявляет — const FWorldContext* WorldContext = GEngine->GetWorldContextFromHandle(WorldContextHandle);
1419     Если (WorldContext)
1421       Вызывает check(WorldContext->WorldType == EWorldType::Game || WorldContext->WorldType == EWorldType::PIE)
1422       Записывает в World значение WorldContext->World()
1427 Если (!World)
1429   Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
1430   Если (GameEngine)
1432     Записывает в World значение GameEngine->GetGameWorld()
1434   Иначе
1437     Если (GIsPlayInEditorWorld)
1439       Записывает в World значение GWorld
1442     Ветка препроцессора — #if !WITH_DEV_AUTOMATION_TESTS
1445       Вызывает UE_CLOGF(World == nullptr, LogInit, Error, "Failed to determine if OSS is server in PIE, OSS requests will fail")
1450 Объявляет — ENetMode NetMode = World ? World->GetNetMode() : NM_Standalone;
1451 Возвращает (NetMode == NM_ListenServer || NetMode == NM_DedicatedServer)
```

<a id="sym-1455746"></a>

## UpdateCoreCsvStats_BeginFrame

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1456 · function

```
void UpdateCoreCsvStats_BeginFrame()
```

AST · строки 1456–1507

```
1458 Если (FCsvProfiler::Get()->IsCapturing())
1460   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateCoreCsvStats_BeginFrame)
1461   Если (!IsRunningDedicatedServer())
1463     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1464       Объявляет — const uint32 ProcessId = (uint32)FPlatformProcess::GetCurrentProcessId();
1465       Объявляет — float ProcessUsagePercent = 0.f, IdleUsagePercent = 0.f;
1466       Если (FPlatformProcess::GetPerFrameProcessorUsage(ProcessId, ProcessUsagePercent, IdleUsagePercent))
1468         Вызывает CSV_CUSTOM_STAT_GLOBAL(CPUUsage_Process, ProcessUsagePercent, ECsvCustomStatOp::Set)
1469         Вызывает CSV_CUSTOM_STAT_GLOBAL(CPUUsage_Idle, IdleUsagePercent, ECsvCustomStatOp::Set)
1474   Ветка препроцессора — #if CSV_PROFILER_ALLOW_DEBUG_FEATURES
1476     Если (GEngine && GWorld)
1478       Объявляет — TArray<FString> FrameCommands;
1479       Вызывает FCsvProfiler::Get()->GetFrameExecCommands(FrameCommands)
1480       Перебор — for (FString Cmd : FrameCommands)
1482         Вызывает CSV_EVENT_GLOBAL(TEXT("CsvExecCommand : %s"), *Cmd)
1485         Объявляет — bool bExecuted = false;
1486         Цикл — for (FConstPlayerControllerIterator Iterator = GWorld->GetPlayerControllerIterator(); Iterator; ++Iterator)
1488           Объявляет — APlayerController* PlayerController = Iterator->Get();
1489           Если (PlayerController)
1491             Если (ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(PlayerController->Player))
1493               Вызывает LocalPlayer->Exec(GWorld, *Cmd, *GLog)
1494               Записывает в bExecuted значение true
1498         Если (!bExecuted)
1501           Вызывает GEngine->Exec(GWorld, *Cmd)
```

<a id="sym-1455747"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1510 · prototype

```
CSV_DEFINE_CATEGORY(GPUUsage,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1455748"></a>

## UpdateCoreCsvStats_EndFrame

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1513 · function

```
void UpdateCoreCsvStats_EndFrame()
```

AST · строки 1513–1560

```
1515 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateCoreCsvStats_EndFrame)
1516 Если (!IsRunningDedicatedServer())
1518   Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(RenderThreadTime, FPlatformTime::ToMilliseconds(GRenderThreadTime), ECsvCustomStatOp::Set)
1519   Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(GameThreadTime, FPlatformTime::ToMilliseconds(GGameThreadTime), ECsvCustomStatOp::Set)
1520   Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(GPUTime, FPlatformTime::ToMilliseconds(RHIGetGPUFrameCycles()), ECsvCustomStatOp::Set)
1521   Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(RenderThreadTime_CriticalPath, FPlatformTime::ToMilliseconds(GRenderThreadTimeCriticalPath), ECsvCustomStatOp::Set)
1522   Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(GameThreadTime_CriticalPath, FPlatformTime::ToMilliseconds(GGameThreadTimeCriticalPath), ECsvCustomStatOp::Set)
1523   Если (IsRunningRHIInSeparateThread())
1525     Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(RHIThreadTime, FPlatformTime::ToMilliseconds(GRHIThreadTime), ECsvCustomStatOp::Set)
1527   Если (GInputLatencyTime > 0)
1529     Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(InputLatencyTime, FPlatformTime::ToMilliseconds64(GInputLatencyTime), ECsvCustomStatOp::Set)
1531   Объявляет — FPlatformMemoryStats MemoryStats = PlatformMemoryHelpers::GetFrameMemoryStats();
1532   Объявляет — float PhysicalMBFree = float(MemoryStats.AvailablePhysical / 1024) / 1024.0f;
1533   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1535     Обновляет PhysicalMBFree операцией -= с float(FPlatformMemory::GetExtraDevelopmentMemorySize() / 1024ull / 1024ull)
1537   Вызывает CSV_CUSTOM_STAT_MINIMAL_GLOBAL(MemoryFreeMB, PhysicalMBFree, ECsvCustomStatOp::Set)
1539   Ветка препроцессора — #if !UE_BUILD_SHIPPING && !CSV_PROFILER_MINIMAL
1540     Объявляет — float TargetFPS = 30.0f;
1541     Объявляет — static IConsoleVariable* MaxFPSCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("t.MaxFPS"));
1542     Если (MaxFPSCVar && MaxFPSCVar->GetFloat() > 0)
1544       Записывает в TargetFPS значение MaxFPSCVar->GetFloat()
1546     Вызывает CSV_CUSTOM_STAT_GLOBAL(MaxFrameTime, 1000.0f / TargetFPS, ECsvCustomStatOp::Set)
1548     Если (GRHISupportsGPUUsage && GNumExplicitGPUsForRendering == 1)
1550       Объявляет — static const auto CVarPerProcessGPUStats = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GPUStatisticsPerProcess"));
1551       Объявляет — FRHIGPUUsageFractions GPUUsage = RHIGetGPUUsage(/* GPUIndex = */ 0);
1552       Вызывает CSV_CUSTOM_STAT(GPUUsage, Clock, GPUUsage.ClockScaling * 100.0f, ECsvCustomStatOp::Set)
1553       Вызывает CSV_CUSTOM_STAT(GPUUsage, Usage, GPUUsage.CurrentProcessMHz * 100.0f, ECsvCustomStatOp::Set)
1554       Вызывает CSV_CUSTOM_STAT(GPUUsage, Memory, GPUUsage.CurrentProcessMemoryUsage * 100.0f, ECsvCustomStatOp::Set)
1555       Вызывает CSV_CUSTOM_STAT(GPUUsage, ExternalUsage, GPUUsage.ExternalProcessesMHz * 100.0f, ECsvCustomStatOp::Set)
1556       Вызывает CSV_CUSTOM_STAT(GPUUsage, ExternalMemory, GPUUsage.ExternalProcessMemoryUsage * 100.0f, ECsvCustomStatOp::Set)
```

<a id="sym-1455749"></a>

## AppLifetimeEventCapture::AppWillDeactivate

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1566 · function

```
void AppLifetimeEventCapture::AppWillDeactivate()
```

AST · строки 1566–1570

```
1568 Вызывает UE_LOGF( LogCore, Display, "AppLifetime: Application will deactivate" )
1569 Вызывает CSV_EVENT_GLOBAL(TEXT("App_WillDeactivate"))
```

<a id="sym-1455750"></a>

## AppLifetimeEventCapture::AppHasReactivated

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1572 · function

```
void AppLifetimeEventCapture::AppHasReactivated()
```

AST · строки 1572–1576

```
1574 Вызывает UE_LOGF( LogCore, Display, "AppLifetime: Application has reactivated" )
1575 Вызывает CSV_EVENT_GLOBAL(TEXT("App_HasReactivated"))
```

<a id="sym-1455751"></a>

## AppLifetimeEventCapture::AppWillEnterBackground

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1578 · function

```
void AppLifetimeEventCapture::AppWillEnterBackground()
```

AST · строки 1578–1582

```
1580 Вызывает UE_LOGF( LogCore, Display, "AppLifetime: Application will enter background" )
1581 Вызывает CSV_EVENT_GLOBAL(TEXT("App_WillEnterBackground"))
```

<a id="sym-1455752"></a>

## AppLifetimeEventCapture::AppHasEnteredForeground

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1584 · function

```
void AppLifetimeEventCapture::AppHasEnteredForeground()
```

AST · строки 1584–1588

```
1586 Вызывает UE_LOGF( LogCore, Display, "AppLifetime: Application has entered foreground" )
1587 Вызывает CSV_EVENT_GLOBAL(TEXT("App_HasEnteredForeground"))
```

<a id="sym-1455753"></a>

## AppLifetimeEventCapture::Init

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1590 · function

```
void AppLifetimeEventCapture::Init()
```

AST · строки 1590–1596

```
1592 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.AddStatic(AppWillDeactivate)
1593 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.AddStatic(AppHasReactivated)
1594 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddStatic(AppWillEnterBackground)
1595 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddStatic(AppHasEnteredForeground)
```

<a id="sym-1455754"></a>

## UpdateGInputTime

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1600 · function

```
void UpdateGInputTime()
```

AST · строки 1600–1603

```
1602 Записывает в GInputTime значение FPlatformTime::Cycles64()
```

<a id="sym-1455755"></a>

## TokenizeCommandline

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1605 · function

```
TArray<FString> TokenizeCommandline(const TCHAR * CmdLine,bool bRetainQuotes)
```

AST · строки 1605–1641

```
1607 Объявляет — TArray<FString> TokenArray;
1609 Объявляет — const TCHAR* ParsedCmdLine = CmdLine;
1611 Цикл с условием — while (*ParsedCmdLine)
1613   Объявляет — FString Token;
1616   Цикл с условием — while (FChar::IsWhitespace(*ParsedCmdLine))
1618     Операция — ParsedCmdLine++
1623   Если (bRetainQuotes && (*ParsedCmdLine == TEXT('"')))
1625     Вызывает FParse::Token(ParsedCmdLine, Token, 0)
1626     Записывает в Token значение FString::Printf(TEXT("\"%s\""), *Token)
1628   Иначе
1630     Вызывает FParse::Token(ParsedCmdLine, Token, 0)
1631     Вызывает Token.TrimStartAndEndInline()
1634   Если (!Token.IsEmpty())
1636     Вызывает TokenArray.Add(MoveTemp(Token))
1640 Возвращает MoveTemp(TokenArray)
```

<a id="sym-1455756"></a>

## ExtractGameStringArgument

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1660 · function

```
FString ExtractGameStringArgument(TArray<FString> & TokenArray,TArray<FString> & QuotedTokenArray,EGameStringType & OutStringType)
```

AST · строки 1660–1700

```
1662 Цикл — for (int32 I = 0; I < TokenArray.Num(); ++I)
1664   Объявляет — FString NormalizedToken = TokenArray[I];
1667   Вызывает FPaths::NormalizeFilename(NormalizedToken)
1669   Объявляет — const bool bTokenIsGameName = (FApp::HasProjectName() && TokenArray[I] == FApp::GetProjectName());
1670   Объявляет — const bool bTokenIsGameProjectFilePath = (FPaths::IsProjectFilePathSet() && NormalizedToken == FPaths::GetProjectFilePath());
1671   Объявляет — const bool bTokenIsGameProjectFileShortName = (FPaths::IsProjectFilePathSet() && TokenArray[I] == FPaths::GetCleanFilename(FPaths::GetProjectFilePath()));
1673   Если (bTokenIsGameName || bTokenIsGameProjectFilePath || bTokenIsGameProjectFileShortName)
1675     Если (bTokenIsGameName)
1677       Записывает в OutStringType значение EGameStringType::GameName
1679     Иначе
1679       Если (bTokenIsGameProjectFilePath)
1681         Записывает в OutStringType значение EGameStringType::ProjectPath
1683       Иначе
1683         Если (bTokenIsGameProjectFileShortName)
1685           Записывает в OutStringType значение EGameStringType::ProjectShortName
1688     Объявляет — FString Result = TokenArray[I];
1690     Вызывает TokenArray.RemoveAt(I)
1691     Вызывает QuotedTokenArray.RemoveAt(I)
1693     Возвращает Result
1697 Записывает в OutStringType значение EGameStringType::Unknown
1699 Возвращает FString()
```

<a id="sym-1455757"></a>

## GenerateShaderHeaders

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1703 · function

```
void GenerateShaderHeaders()
```

AST · строки 1703–1722

```
1707 Объявляет — ITargetPlatformManagerModule* PlatformModule = GetTargetPlatformManager();
1708 Если (PlatformModule)
1710   Объявляет — const TArray<ITargetPlatform*>& ActivePlatforms = PlatformModule->GetActiveTargetPlatforms();
1711   Перебор — for (const ITargetPlatform* Platform : ActivePlatforms)
1713     Объявляет — TArray<FName> ShaderPlatformNameArray;
1714     Вызывает Platform->GetAllTargetedShaderFormats(ShaderPlatformNameArray)
1716     Перебор — for (const FName& ShaderPlatformName : ShaderPlatformNameArray)
1718       Вызывает FShaderCompileUtilities::GenerateBrdfHeaders(ShaderPlatformName)
```

<a id="sym-1455758"></a>

## FEngineLoop::PreInitPreStartupScreen

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 1728 · function

```
int32 FEngineLoop::PreInitPreStartupScreen(const TCHAR * CmdLine)
```

AST с фрагментами · строки 1728–3435

```
1730 Операция — ON_SCOPE_EXIT { FBootProfiling::OnPreInitPreStartupScreenComplete(); }
1731 Вызывает FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::StartOfEnginePreInit)
1732 Ветка препроцессора — #if WITH_ENGINE && CSV_PROFILER
1734   Вызывает FCsvProfiler::PreInit(CmdLine)
1736 Вызывает SCOPED_BOOT_TIMING("FEngineLoop::PreInitPreStartupScreen")
1742 Вызывает GLog->SetCurrentThreadAsPrimaryThread()
1744 Ветка препроцессора — #if IS_PROGRAM
1748   Объявляет — const bool bDisableBacklog = !GLog->EnableBacklog(true);
1749   Операция — ON_SCOPE_EXIT { if (bDisableBacklog) { GLog->EnableBacklog(false); } }
1759 Если (FParse::Param(CmdLine, TEXT("statnamedevents")))
1761   Операция — ++GCycleStatsShouldEmitNamedEvents
1764 Если (FParse::Param(CmdLine, TEXT("verbosenamedevents")))
1766   Операция — ++GCycleStatsShouldEmitNamedEvents
1767   Записывает в GShouldEmitVerboseNamedEvents значение true
1772 Ветка препроцессора — #if UE_BUILD_DEVELOPMENT && defined(UE_BUILD_DEVELOPMENT_WITH_DEBUGGAME) && UE_BUILD_DEVELOPMENT_WITH_DEBUGGAME
1773   Вызывает FApp::SetDebugGame(true)
1776 Ветка препроцессора — #if PLATFORM_WINDOWS
1778   Вызывает FWindowsPlatformMisc::SetGracefulTerminationHandler()
1781 Ветка препроцессора — #if BUILD_EMBEDDED_APP
1782   Ветка препроцессора — #ifdef EMBEDDED_LINKER_GAME_HELPER_FUNCTION
1783     Объявляет — extern void EMBEDDED_LINKER_GAME_HELPER_FUNCTION();
1784     Вызывает EMBEDDED_LINKER_GAME_HELPER_FUNCTION()
1786   Вызывает FEmbeddedCommunication::Init()
1787   Вызывает FEmbeddedCommunication::KeepAwake(TEXT("Startup"), false)
1790 Вызывает FMemory::SetupTLSCachesOnCurrentThread()
1792 Вызывает FPlatformMisc::SetUTF8Output()
1794 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1795   Если (FParse::Param(CmdLine, TEXT("IgnoreDebugger")))
1797     Записывает в GIgnoreDebugger значение true
1802 Ветка препроцессора — #if !defined(DISABLE_CWD_CHANGES) || DISABLE_CWD_CHANGES==0
1803   Вызывает FPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
1808 Если (!FCommandLine::Set(CmdLine))
1811   Возвращает -1
1815 Ветка препроцессора — #if !UE_BUILD_SHIPPING && WITH_EDITORONLY_DATA
1817   Объявляет — FString Env = FPlatformMisc::GetEnvironmentVariable(TEXT("UE-CmdLineArgs")).TrimStart();
1818   Если (Env.Len())
1820     Вызывает UE_LOGF(LogInit, Log, "Inserting commandline from UE-CmdLineArgs: %ls", *Env)
1824     Вызывает FCommandLine::Append(TEXT(" -EnvAfterHere "))
1825     Вызывает FCommandLine::Append(*Env)
1826     Записывает в CmdLine значение FCommandLine::Get()
1832 Объявляет — FString GameProjectFilePathUnnormalized;
1835 Вызывает SCOPED_BOOT_TIMING("LaunchSetGameName")
1838 Если (LaunchSetGameName(CmdLine, GameProjectFilePathUnnormalized) == false)
1841   Возвращает 1
1846 Вызывает FTraceAuxiliary::Initialize(CmdLine)
1847 Вызывает FTraceAuxiliary::TryAutoConnect()
1851 Вызывает SCOPED_BOOT_TIMING("LLM Init")
1852 Вызывает LLM(FLowLevelMemTracker::Get().ProcessCommandLine(CmdLine))
1853 Ветка препроцессора — #if MEMPRO_ENABLED
1854   Вызывает FMemProProfiler::Init(CmdLine)
1857 Вызывает LLM_SCOPE(ELLMTag::EnginePreInitMemory)
1860 Вызывает SCOPED_BOOT_TIMING("InitTaggedStorage")
1861 Вызывает FPlatformMisc::InitTaggedStorage(1024)
1864 Ветка препроцессора — #if WITH_ENGINE
1865   Вызывает FCoreUObjectDelegates::PostGarbageCollectConditionalBeginDestroy.AddStatic(DeferredPhysResourceCleanup)
1867 Вызывает FCoreDelegates::OnSamplingInput.AddStatic(UpdateGInputTime)
1869 Ветка препроцессора — #if defined(WITH_LAUNCHERCHECK) && WITH_LAUNCHERCHECK && !WITH_EDITOR
1870   Если (ILauncherCheckModule::Get().WasRanFromLauncher() == false)
1873     Вызывает ILauncherCheckModule::Get().RunLauncher(ELauncherAction::AppLaunch)
1875     Вызывает RequestEngineExit(TEXT("Run outside of launcher; restarting via launcher"))
1876     Возвращает 1
1880 Ветка препроцессора — #if WITH_APPLICATION_CORE
1882   Вызывает SCOPED_BOOT_TIMING("CreateConsoleOutputDevice")
1884   Записывает в GScopedLogConsole значение TUniquePtr<FOutputDeviceConsole>(FPlatformApplicationMisc::CreateConsoleOutputDevice())
1889 Ветка препроцессора — #if PLATFORM_DESKTOP
1892   Если (FParse::Param(FCommandLine::Get(), TEXT("stdout")))
1894     Вызывает InitializeStdOutDevice()
1898 Если (FParse::Param(CmdLine, TEXT("UTF8Output")))
1901   Вызывает UE_LOGF(LogInit, Display, "Output is UTF-8 by default. Use of -UTF8Output on the command is deprecated and can be removed.")
1906 Ветка препроцессора — #if WITH_PROFILEGPU
1907   Если (!FParse::Param(FCommandLine::Get(), TEXT("nodrawevents")))
1909     Вызывает SetEmitDrawEvents(true)
1912   Ветка препроцессора — #elif !UE_BUILD_SHIPPING
1913     Если (FParse::Param(FCommandLine::Get(), TEXT("emitdrawevents")))
1915       Вызывает SetEmitDrawEvents(true)
1919 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1920   Если (FPlatformProperties::SupportsQuit())
1922     Объявляет — FString ExitPhrases;
1923     Если (FParse::Value(FCommandLine::Get(), TEXT("testexit="), ExitPhrases))
1925       Объявляет — TArray<FString> ExitPhrasesList;
1926       Если (ExitPhrases.ParseIntoArray(ExitPhrasesList, TEXT("+"), true) > 0)
1928         Записывает в GScopedTestExit значение MakeUnique<FOutputDeviceTestExit>(MoveTemp(ExitPhrasesList))
1929         Вызывает GLog->AddOutputDevice(GScopedTestExit.Get())
1937   Если (FParse::Param(FCommandLine::Get(), TEXT("mallocframeprofiler")))
1939     Записывает в GMallocFrameProfilerEnabled значение true
1940     Записывает в UE::Private::GMalloc значение FMallocFrameProfiler::OverrideIfEnabled(UE::Private::GMalloc)
1945 Ветка препроцессора — #if !defined(DISABLE_CWD_CHANGES) || DISABLE_CWD_CHANGES==0
1946   Вызывает FPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
1950 Если (FPlatformProperties::IsProgram() == false)
1952   Вызывает SCOPED_BOOT_TIMING("Fix up the relative project path")
1954   Если (FPaths::IsProjectFilePathSet())
1956     Объявляет — FString ProjPath = FPaths::GetProjectFilePath();
1957     Если (FPaths::FileExists(ProjPath) == false)
1960       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Project file not found: %s\n"), *ProjPath)
1961       Вызывает UE_LOGF(LogInit, Display, "Project file not found: %ls", *ProjPath)
1962       Вызывает UE_LOGF(LogInit, Display, "\tAttempting to find via project info helper.")
1964       Объявляет — FString GameProjectFile = FUProjectDictionary::GetDefault().GetRelativeProjectPathForGame(FApp::GetProjectName(), FPlatformProcess::BaseDir());
1965       Если (GameProjectFile.IsEmpty() == false)
1967         Вызывает UE_LOGF(LogInit, Display, "\tFound project file %ls.", *GameProjectFile)
1968         Вызывает FPaths::SetProjectFilePath(GameProjectFile)
1971         Объявляет — FString OldCommandLine = FString(FCommandLine::Get());
1972         Вызывает OldCommandLine.ReplaceInline(*GameProjectFilePathUnnormalized, *GameProjectFile, ESearchCase::CaseSensitive)
1973         Вызывает FCommandLine::Set(*OldCommandLine)
1974         Записывает в CmdLine значение FCommandLine::Get()
1980 Ветка препроцессора — #if !IS_PROGRAM && !IS_MONOLITHIC
1981   Объявляет — FString EngineBinariesRootDirectory = FPlatformMisc::EngineDir();
1983 Объявляет — FString ProjectBinariesRootDirectory;
1984 Если (FApp::HasProjectName())
1986   Записывает в ProjectBinariesRootDirectory значение FPlatformMisc::ProjectDir()
1987   Фрагмент с неоднозначным синтаксисом — #if !IS_MONOLITHIC #if !IS_PROGRAM FPlatformMisc::GetEngineAndProjectAbsoluteDirsFromExecutable(ProjectBinariesRootDirectory, EngineBinariesRootDirectory); #endif // Strip suffix "-Platform-Config" to allow building module name to load: "App" + "-ModuleName" + "-Platform-Config" const FString ExecutableNameWithoutExtension = FPlatformProcess::ExecutableName(); const FStringView BaseExecutableName = FPathViews::GetBaseFilename(ExecutableNameWithoutExtension); FStringView BasePrefix = BaseExecutableName; FString BaseSuffix; if (FApp::GetBuildConfiguration() != EBuildConfiguration::Development) { int32 LastDash = INDEX_NONE; if (BasePrefix.FindLastChar(TEXT('-'), LastDash)) { BasePrefix.LeftInline(LastDash); LastDash = INDEX_NONE; if (BasePrefix.FindLastChar(TEXT('-'), LastDash)) { BasePrefix.LeftInline(LastDash); } } BaseSuffix = BaseExecutableName.RightChop(BasePrefix.Len()); } const FString PathPrefix = FPaths::Combine(FPathViews::GetPath(ExecutableNameWithoutExtension), BasePrefix); // Loading preinit/common module if it exists. // PreInit module can contain things like decryption logic for pak files and things that is project specific but needs to initialize very early // Common module is a merged binary containing all the important modules for the project TArray<FString> FileNames = { #if UE_MERGED_MODULES FString::Printf(TEXT("%s-Common%s.%s"), *PathPrefix, *BaseSuffix, FPlatformProcess::GetModuleExtension()), FString::Printf(TEXT("%s-Common-%s-%s.%s"), FPlatformProcess::ExecutableName(), FPlatformProcess::GetBinariesSubdirectory(), LexToString(FApp::GetBuildConfiguration()), FPlatformProcess::GetModuleExtension()), #else FString::Printf(TEXT("%s-%sPreInit%s.%s"), *PathPrefix, FApp::GetProjectName(), *BaseSuffix, FPlatformProcess::GetModuleExtension()), FString::Printf(TEXT("%s-%sPreInit-%s-%s.%s"), *FApp::GetName(), FApp::GetProjectName(), FPlatformProcess::GetBinariesSubdirectory(), LexToString(FApp::GetBuildConfiguration()), FPlatformProcess::GetModuleExtension()) #endif }; // UE-230629: On mac UnrealLightmass this would cause assert on main thread #if PLATFORM_MAC && WITH_APPLICATION_CORE if (!FMacPlatformApplicationMisc::IsMainThread()) { #endif FTaskTagScope scope(ETaskTag::EStaticInit); #if PLATFORM_MAC && WITH_APPLICATION_CORE } #endif for (const FString& FileName : FileNames) { FString ModulePath = FPaths::Combine(ProjectBinariesRootDirectory, "Binaries", FPlatformProcess::GetBinariesSubdirectory(), FileName); if (FPaths::FileExists(ModulePath)) { FPlatformProcess::GetDllHandle(*ModulePath); break; } } #endif } // Output devices. { SCOPED_BOOT_TIMING("Init Output Devices"); #if WITH_APPLICATION_CORE GError = FPlatformApplicationMisc::GetErrorOutputDevice(); GWarn = FPlatformApplicationMisc::GetFeedbackContext(); #else GError = FPlatformOutputDevices::GetError(); GWarn = FPlatformOutputDevices::GetFeedbackContext(); #endif { SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnOutputDevicesInit", CoreDelegatesColor); FCoreDelegates::OnOutputDevicesInit.Broadcast(); } } // Avoiding potential exploits by not exposing command line overrides in the shipping games. #if !UE_BUILD_SHIPPING { SCOPED_BOOT_TIMING("Command Line Adjustments"); FConfigFile CommandLineAliasesConfigFile; if (FPaths::ProjectDir().Len() > 0) { // Pass EngineIntermediateDir as GeneratedConfigDir of FPaths::GeneratedConfigDir() so that saved directory is not cached before -saveddir argument can be added FConfigCacheIni::LoadExternalIniFile(CommandLineAliasesConfigFile, TEXT("CommandLineAliases"), nullptr, *FPaths::Combine(FPaths::ProjectDir(), TEXT("Config")), /*bIsBaseIniName=*/ false, /*Platform=*/ nullptr, /*bForceReload=*/ false, /*bWriteDestIni=*/ false, /*bAllowGeneratedIniWhenCooked=*/ true, /*GeneratedConfigDir=*/ *FPaths::EngineIntermediateDir()); } TArray<FString> PrevAliasExpansions; TArray<FString> PrevCmdLineFileExpansions; for (;;) { bool bExpandedAliases = false; LaunchCheckForCommandLineAliases(CommandLineAliasesConfigFile, PrevAliasExpansions, bExpandedAliases); bool bExpandedCmdLineFile = false; LaunchCheckForCmdLineFile(PrevCmdLineFileExpansions, bExpandedCmdLineFile); if (!bExpandedAliases && !bExpandedCmdLineFile) { break; } } // Refresh local CmdLine: the alias/file-expansion loop above and OnOutputDevicesInit // may have called FCommandLine::Set/Append internally. CmdLine = FCommandLine::Get(); } #endif #if USE_IO_DISPATCHER if (FIoStatus Status = FIoDispatcher::Initialize(); !Status.IsOk()) { UE_LOGF(LogInit, Error, "Failed to initialize I/O dispatcher: '%ls'", *Status.ToString()); return 1; } #endif { SCOPED_BOOT_TIMING("BeginPreInitTextLocalization"); BeginPreInitTextLocalization(); } #if WITH_ENGINE { SCOPED_BOOT_TIMING("PreInitShaderLibrary"); FShaderCodeLibrary::PreInit(); } #endif // WITH_ENGINE // allow the command line to override the platform file singleton bool bFileOverrideFound = false; bool bErrorExitAfterSettingUpLogging = false; { SCOPED_BOOT_TIMING("LaunchCheckForFileOverride"); if (LaunchCheckForFileOverride(CmdLine, bFileOverrideFound) == false) { // We will crash at some point. Try to reach log initialization to record the buffered logs and then exit. bErrorExitAfterSettingUpLogging = true; } } // #if PLATFORM_DESKTOP && !IS_MONOLITHIC { SCOPED_BOOT_TIMING("AddExtraBinarySearchPaths"); FModuleManager::Get().AddExtraBinarySearchPaths(); } #endif // Initialize file manager { SCOPED_BOOT_TIMING("IFileManager::Get().ProcessCommandLineOptions"); IFileManager::Get().ProcessCommandLineOptions(); } #if WITH_COREUOBJECT { SCOPED_BOOT_TIMING("InitializeNewAsyncIO"); FPlatformFileManager::Get().InitializeNewAsyncIO(); } #endif FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::FileSystemReady); if (GIsGameAgnosticExe) { // If we launched without a project file, but with a game name that is incomplete, warn about the improper use of a Game suffix if (LaunchHasIncompleteGameName()) { // We did not find a non-suffixed folder and we DID find the suffixed one. // The engine MUST be launched with <GameName>Game. const FText GameNameText = FText::FromString(FApp::GetProjectName()); FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("RequiresGamePrefix", "Error: UnrealEditor does not append 'Game' to the passed in game name.\nYou must use the full name.\nYou specified '{0}', use '{0}Game'."), GameNameText)); // We will crash at some point. Try to reach log initialization to record the buffered logs and then exit. bErrorExitAfterSettingUpLogging = true; } } // remember thread id of the main thread GGameThreadId = FPlatformTLS::GetCurrentThreadId(); GIsGameThreadIdInitialized = true; FPlatformProcess::SetThreadPriority(FPlatformAffinity::GetGameThreadPriority()); FPlatformProcess::SetThreadAffinityMask(FPlatformAffinity::GetMainGameMask()); FPlatformProcess::SetupGameThread(); // These bools are the mode selector and are mutually exclusive. This function selects the mode by calling one of the // SetIsRunningAs* lambdas, which it does based on commandline and configuration considerations in a specific order. // TODO: Convert these bools to an enum since they are mutually exclusive. bool bHasCommandletToken = false; bool bHasEditorToken = false; bool bIsRunningAsDedicatedServer = false; bool bIsRegularClient = false; FString TokenToForward; // these tokens are use later to restore a single commandline string, so keep a version that has quotes around tokens, // in case there are spaces in a token which will break parsing that single string TArray<FString> TokenArray = TokenizeCommandline(CmdLine, false); TArray<FString> QuotedTokenArray = TokenizeCommandline(CmdLine, true); EGameStringType GameStringType = EGameStringType::Unknown; FString GameString = ExtractGameStringArgument(TokenArray, QuotedTokenArray, GameStringType); auto IsModeSelected = [&bHasCommandletToken, &bHasEditorToken, &bIsRegularClient, &bIsRunningAsDedicatedServer]() { return bHasCommandletToken || bHasEditorToken || bIsRegularClient || bIsRunningAsDedicatedServer; }; #if UE_EDITOR || WITH_ENGINE FString CommandletCommandLine; auto SetIsRunningAsCommandlet = [&CommandletCommandLine, &QuotedTokenArray, &bHasCommandletToken, &bIsRunningAsDedicatedServer, &bHasEditorToken, &bIsRegularClient, &IsModeSelected, &TokenToForward] (FStringView CommandletName) { checkf(!IsModeSelected(), TEXT("SetIsRunningAsCommandlet should not be called after mode has been selected.")); bHasCommandletToken = true; TokenToForward = CommandletName; GIsClient = true; GIsServer = true; #if WITH_EDITORONLY_DATA GIsEditor = true; #endif #if STATS // Leave the stats enabled. if (!UE::Stats::FStats::EnabledForCommandlet()) { FThreadStats::PrimaryDisableForever(); } #endif CommandletCommandLine = FString::Join(QuotedTokenArray, TEXT(" ")); #if WITH_EDITOR && WITH_ENGINE if (CommandletName == TEXTVIEW("cookcommandlet") || FParse::Param(FCommandLine::Get(), TEXT("RunAsCookCommandlet"))) { PRIVATE_GIsRunningCookCommandlet = true; UE::Cook::InitializeCookGlobals(); PRIVATE_GIsRunningDLCCookCommandlet = (FCString::Strifind(FCommandLine::Get(), TEXT("-dlcname=")) != nullptr); } #endif #if WITH_ENGINE PRIVATE_GIsRunningCommandlet = true; #endif // Allow commandlet rendering and/or audio based on command line switch (too early to let the commandlet itself override this). PRIVATE_GAllowCommandletRendering = FParse::Param(FCommandLine::Get(), TEXT("AllowCommandletRendering")); PRIVATE_GAllowCommandletAudio = FParse::Param(FCommandLine::Get(), TEXT("AllowCommandletAudio")); }; #endif // UE_EDITOR || WITH_ENGINE || WITH_EDITOR auto SetIsRunningAsRegularClient = [&IsModeSelected, &bIsRegularClient, &TokenArray, &TokenToForward]() { checkf(!IsModeSelected(), TEXT("SetIsRunningAsRegularClient should not be called after mode has been selected.")); bIsRegularClient = true; // Take the first non-switch command-line parameter (i.e. one not starting with a dash) and remember // it to check later as it could be a mistyped commandlet (short name). const FString* NonSwitchParam = TokenArray.FindByPredicate( [](const FString& Token) { return Token[0] != TCHAR('-'); } ); if (NonSwitchParam) { TokenToForward = *NonSwitchParam; } GIsClient = true; GIsServer = false; #if WITH_EDITORONLY_DATA GIsEditor = false; #endif #if WITH_ENGINE checkf(!PRIVATE_GIsRunningCommandlet, TEXT("It should not be possible for PRIVATE_GIsRunningCommandlet to have been set when calling SetIsRunningAsRegularClient")); #endif }; auto SetIsRunningAsDedicatedServer = [&IsModeSelected, &bIsRunningAsDedicatedServer]() { checkf(!IsModeSelected(), TEXT("SetIsRunningAsDedicatedServer should not be called after mode has been selected.")); bIsRunningAsDedicatedServer = true; GIsClient = false; GIsServer = true; #if WITH_EDITORONLY_DATA GIsEditor = false; #endif #if WITH_ENGINE checkf(!PRIVATE_GIsRunningCommandlet, TEXT("It should not be possible for PRIVATE_GIsRunningCommandlet to have been set when calling SetIsRunningAsDedicatedServer")); #endif }; #if WITH_EDITORONLY_DATA auto SetIsRunningAsEditor = [&IsModeSelected, &bHasEditorToken]() { checkf(!IsModeSelected(), TEXT("SetIsRunningAsEditor should not be called after mode has been selected.")); bHasEditorToken = true; GIsClient = true; GIsServer = true; GIsEditor = true; #if WITH_ENGINE checkf(!PRIVATE_GIsRunningCommandlet, TEXT("It should not be possible for PRIVATE_GIsRunningCommandlet to have been set when calling SetIsRunningAsEditor")); #endif }; #endif if (IsRunningDedicatedServer()) { SetIsRunningAsDedicatedServer(); } #if UE_EDITOR || WITH_ENGINE TArray<FString> NonSwitchTokens; TArray<FString> Switches; UCommandlet::ParseCommandLine(CmdLine, NonSwitchTokens, Switches); if (!IsModeSelected()) { for (const FString& ParsedToken : NonSwitchTokens) { if (ParsedToken.EndsWith(TEXT("Commandlet"))) { SetIsRunningAsCommandlet(ParsedToken.TrimStartAndEnd()); break; } } if (!bHasCommandletToken) { for (const FString& ParsedSwitch : Switches) { if (ParsedSwitch.StartsWith(TEXT("RUN="))) { FString LocalToken = ParsedSwitch.RightChop(4); LocalToken.TrimStartAndEndInline(); if (!LocalToken.EndsWith(TEXT("Commandlet"))) { LocalToken += TEXT("Commandlet"); } SetIsRunningAsCommandlet(LocalToken); break; } } } } #endif // UE_EDITOR || WITH_ENGINE || WITH_EDITOR #if WITH_EDITOR int32 MultiprocessId; if (FParse::Value(CmdLine, TEXT("-MultiprocessId="), MultiprocessId)) { UE::Private::SetMultiprocessId(MultiprocessId); } #endif // In the commandlet case, we have set the Token to something other than the first token from commandline. // In all other cases we should check for the first token being the Project Specifier if (!bHasCommandletToken) { if (GameStringType != EGameStringType::Unknown) { // Set a new command-line that doesn't include the game name as the first argument.
			FCommandLine::Set(*FString::Join(QuotedTokenArray, TEXT(" ")));

			// Remove spurious project file tokens (which can happen on some platforms that combine commandlines).
			// This handles extra .uprojects, but if you run with MyGame MyGame, we can't tell if the second MyGame is a map or not. TokenArray.RemoveAll( [](const FString& Token) { return Token[0] != TCHAR('-') && FPaths::GetExtension(Token) == FProjectDescriptor::GetExtension(); } ); if (GameStringType == EGameStringType::ProjectPath || GameStringType == EGameStringType::ProjectShortName) { // Convert it to relative if possible... FString RelativeGameProjectFilePath = FFileManagerGeneric::DefaultConvertToRelativePath(*FPaths::GetProjectFilePath()); if (RelativeGameProjectFilePath != FPaths::GetProjectFilePath()) { FPaths::SetProjectFilePath(RelativeGameProjectFilePath); } } } #if UE_EDITOR // Handle the first token being '-game' or '-server' if (!TokenArray.IsEmpty()) { if (TokenArray[0] == TEXT("-GAME") || TokenArray[0] == TEXT("-SERVER")) { // This isn't necessarily pretty, but many requests have been made to allow
				//   UnrealEditor.exe <GAMENAME> -game <map>
				// or
				//   UnrealEditor.exe <GAMENAME> -game 127.0.0.0
				// We don't want to remove the -game from the commandline just yet in case // we need it for something later. So, just move it to the end for now... FString LocalToken = TokenArray[0]; TokenArray.Add(LocalToken); TokenArray.RemoveAt(0); QuotedTokenArray.Add(LocalToken); QuotedTokenArray.RemoveAt(0); FCommandLine::Set(*FString::Join(QuotedTokenArray, TEXT(" "))); } } #endif } // If we have no Commandlet or -server, test if we are running as the editor, and set the GIsEditor/GIsClient/GIsServer flags if so. // Do this early (and certainly before AppInit) so plugin-consumed library code can know (they wouldn't otherwise)
	// Things like the config system behave differently based on these globals, and we aren't the editor by default. if (!IsModeSelected()) { #if UE_EDITOR if (!Switches.Contains(TEXT("GAME"))) { SetIsRunningAsEditor(); } #elif WITH_ENGINE && WITH_EDITOR && WITH_EDITORONLY_DATA // If a non-editor target build w/ WITH_EDITOR and WITH_EDITORONLY_DATA, use the old token check... //@todo. Is this something we need to support? if (TokenArray.Contains(TEXT("EDITOR"))) { SetIsRunningAsEditor(); } #endif // Game, server and non-engine programs never run as the editor } #if UE_EDITOR // In the UE_EDITOR configuration we now know enough to finish the mode decision and decide between commandlet or client // In other configurations we still may need to check the Token for whether it is a commandlet and we make the decision below if (!IsModeSelected()) { SetIsRunningAsRegularClient(); } if (bHasEditorToken && GIsGameAgnosticExe) { // If we launched the editor IDE (e.g. not commandlet or -game) without a game name or project name, try to load the most recently loaded project file. // We can not do this if we are using a FilePlatform override since the game directory may already be established. const bool bIsBuildMachine = FParse::Param(FCommandLine::Get(), TEXT("BUILDMACHINE")); const bool bLoadMostRecentProjectFileIfItExists = !FApp::HasProjectName() && !bFileOverrideFound && !bIsBuildMachine && !FParse::Param(CmdLine, TEXT("norecentproject")); if (bLoadMostRecentProjectFileIfItExists) { LaunchUpdateMostRecentProjectFile(); } } #endif #if !UE_BUILD_SHIPPING // Benchmarking. FApp::SetBenchmarking(FParse::Param(FCommandLine::Get(), TEXT("BENCHMARK"))); #else FApp::SetBenchmarking(false); #endif // !UE_BUILD_SHIPPING #if WITH_FIXED_TIME_STEP_SUPPORT // "-Deterministic" is a shortcut for "-UseFixedTimeStep -FixedSeed" bool bDeterministic = FParse::Param(FCommandLine::Get(), TEXT("Deterministic")); FApp::SetUseFixedTimeStep(bDeterministic || FParse::Param(FCommandLine::Get(), TEXT("UseFixedTimeStep"))); FApp::bUseFixedSeed = bDeterministic || FApp::IsBenchmarking() || FParse::Param(FCommandLine::Get(), TEXT("FixedSeed")); #endif // Initialize random number generator. { uint32 Seed1 = 0; uint32 Seed2 = 0; if (!FApp::bUseFixedSeed) { Seed1 = FPlatformTime::Cycles(); Seed2 = FPlatformTime::Cycles(); } FMath::RandInit(Seed1); FMath::SRandInit(Seed2); UE_LOGF(LogInit, Verbose, "RandInit(%d) SRandInit(%d).", Seed1, Seed2); } #if !IS_PROGRAM if (!GIsGameAgnosticExe && FApp::HasProjectName() && !FPaths::IsProjectFilePathSet()) { // If we are using a non-agnostic exe where a name was specified but we did not specify a project path. Assemble one based on the game name. const FString ProjectFilePath = FPaths::Combine(*FPaths::ProjectDir(), *FString::Printf(TEXT("%s.%s"), FApp::GetProjectName(), *FProjectDescriptor::GetExtension())); FPaths::SetProjectFilePath(ProjectFilePath); } #endif // Initialize platform file with knowledge of the project file path before fixing the casing IPlatformFile* CurrentPlatformFile = &FPlatformFileManager::Get().GetPlatformFile(); { SCOPED_BOOT_TIMING("PlatformFileChainElement->InitializeAfterProjectFilePath"); for (IPlatformFile* PlatformFileChainElement = CurrentPlatformFile; PlatformFileChainElement; PlatformFileChainElement = PlatformFileChainElement->GetLowerLevel()) { PlatformFileChainElement->InitializeAfterProjectFilePath(); } } #if !IS_PROGRAM // Now let the platform file fix the project file path case before we attempt to fix the game name LaunchFixProjectPathCase(); #endif // Now verify the project file if we have one if (FPaths::IsProjectFilePathSet() #if IS_PROGRAM // Programs don't need uproject files to exist, but some do specify them and if they exist we should load them
		&& FPaths::FileExists(FPaths::GetProjectFilePath())
#endif
		)
	{
		SCOPED_BOOT_TIMING("IProjectManager::Get().LoadProjectFile");

		if (!IProjectManager::Get().LoadProjectFile(FPaths::GetProjectFilePath()))
		{
			// The project file was invalid or saved with a newer version of the engine. Exit.
			UE_LOGF(LogInit, Warning, "Could not find a valid project file, the engine will exit now.");
			// We will crash at some point. Try to reach log initialization to record the buffered logs and then exit.
			bErrorExitAfterSettingUpLogging = true;
		}

		if (IProjectManager::Get().IsEnterpriseProject() && FPaths::DirectoryExists(FPaths::EnterpriseDir()))
		{
			// Add the enterprise binaries directory if we're an enterprise project FModuleManager::Get().AddBinariesDirectory(*FPaths::Combine(FPaths::EnterpriseDir(), TEXT("Binaries"), FPlatformProcess::GetBinariesSubdirectory()), false); } if (!ReplacementProjectModuleName.IsEmpty()) { IProjectManager::Get().SubstituteModule(OriginalProjectModuleName, ReplacementProjectModuleName); } } #if !IS_PROGRAM if (FApp::HasProjectName()) { // Tell the module manager what the game binaries folder is FString ProjectBinariesDirectory = FPaths::Combine(ProjectBinariesRootDirectory, TEXT("Binaries"), FPlatformProcess::GetBinariesSubdirectory()); FPlatformProcess::AddDllDirectory(*ProjectBinariesDirectory); FModuleManager::Get().SetGameBinariesDirectory(*ProjectBinariesDirectory); LaunchFixGameNameCase(); } #endif #if WITH_ENGINE // Add the default engine shader dir AddShaderSourceDirectoryMapping(TEXT("/Engine"), FPlatformProcess::ShaderDir()); // Add <PROJECT>/Shaders/ folder to virtual shader include directories const FString ProjectShaderPath = FPaths::Combine(FPaths::ProjectDir(), TEXT("Shaders")); if (FPaths::DirectoryExists(ProjectShaderPath)) { AddShaderSourceDirectoryMapping(TEXT("/Project"), ProjectShaderPath); } #if WITH_EDITOR { IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); FString ProjectIntermediateDir = FPaths::ProjectIntermediateDir(); bool bCreateIntermediateSuccess = PlatformFile.CreateDirectoryTree(*ProjectIntermediateDir); if (!bCreateIntermediateSuccess) { UE_LOGF(LogInit, Fatal, "Failed to create Intermediate directory '%ls'.", *ProjectIntermediateDir); } FString AutogenAbsolutePath = FPaths::ConvertRelativePathToFull(ProjectIntermediateDir / TEXT("ShaderAutogen")); bool bCreateAutogenSuccess = PlatformFile.CreateDirectory(*AutogenAbsolutePath); if (!bCreateAutogenSuccess) { UE_LOGF(LogInit, Fatal, "Failed to create Intermediate/ShaderAutogen/ directory '%ls'. Make sure Intermediate exists.", *AutogenAbsolutePath); } AddShaderSourceDirectoryMapping(TEXT("/ShaderAutogen"), AutogenAbsolutePath); } #endif //WITH_EDITOR #endif //WITH_ENGINE // Some programs might not use the taskgraph or thread pool bool bCreateTaskGraphAndThreadPools = true; // If STATS is defined (via FORCE_USE_STATS or other), we have to call FTaskGraphInterface::Startup() #if IS_PROGRAM && !STATS bCreateTaskGraphAndThreadPools = !FParse::Param(FCommandLine::Get(), TEXT("ReduceThreadUsage")); #endif if (bCreateTaskGraphAndThreadPools) { // initialize task graph sub-system with potential multiple threads SCOPED_BOOT_TIMING("FTaskGraphInterface::Startup"); FTaskGraphInterface::Startup(FPlatformMisc::NumberOfWorkerThreadsToSpawn()); FTaskGraphInterface::Get().AttachToThread(ENamedThreads::GameThread); } #if WITH_EDITOR && PLATFORM_WINDOWS FWindowsPlatformPerfCounters::Init(); #endif if (FPlatformProcess::SupportsMultithreading() && bCreateTaskGraphAndThreadPools) { SCOPED_BOOT_TIMING("Init FQueuedThreadPool's"); int32 StackSize = FPlatformProcess::GetDefaultPoolThreadStackSize(); bool bForceEditorStackSize = false; #if WITH_EDITOR bForceEditorStackSize = true; #endif if (bHasEditorToken || bForceEditorStackSize) { StackSize = 1024 * 1024; } #if WITH_EDITOR { int32 NumThreadsInThreadPool = FPlatformMisc::NumberOfWorkerThreadsToSpawn(); // when we are in the editor we like to do things like build lighting and such // this thread pool can be used for those purposes GLargeThreadPool = new FQueuedLowLevelThreadPool(); // we are only going to give dedicated servers one pool thread if (FPlatformProperties::IsServerOnly()) { NumThreadsInThreadPool = 1; } // GThreadPool will schedule on the LargeThreadPool but limit max concurrency to the given number. GThreadPool = new FQueuedThreadPoolWrapper(GLargeThreadPool, NumThreadsInThreadPool); } #else { GThreadPool = new FQueuedLowLevelThreadPool(); } #endif { GBackgroundPriorityThreadPool = FQueuedThreadPool::Allocate(); int32 NumThreadsInThreadPool = 2; if (FPlatformProperties::IsServerOnly()) { NumThreadsInThreadPool = 1; } verify(GBackgroundPriorityThreadPool->Create(NumThreadsInThreadPool, StackSize, TPri_Lowest, TEXT("BackgroundThreadPool"))); } } // this can start using TaskGraph and ThreadPool so they must be created before FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::TaskGraphSystemReady); #if !IS_PROGRAM && !IS_MONOLITHIC if (FApp::HasProjectName() && FCString::Strcmp(CurrentPlatformFile->GetName(), TEXT("PakFile")) == 0) { IPluginManager::Get().SetBinariesRootDirectories(EngineBinariesRootDirectory, ProjectBinariesRootDirectory); IPluginManager::Get().SetPreloadBinaries(); } #endif UE::Stats::FStats::Init(); #if STATS FThreadStats::StartThread(); #endif FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::StatSystemReady); FScopeCycleCounter CycleCount_AfterStats(GET_STATID(STAT_FEngineLoop_PreInitPreStartupScreen_AfterStats)); // Load Core modules required for everything else to work (needs to be loaded before InitializeRenderingCVarsCaching) { SCOPED_BOOT_TIMING("LoadCoreModules"); if (!LoadCoreModules()) { UE_LOGF(LogInit, Error, "Failed to load Core modules."); // We will crash at some point. Try to reach log initialization to record the buffered logs and then exit. bErrorExitAfterSettingUpLogging = true; } } const bool bDumpEarlyConfigReads = FParse::Param(FCommandLine::Get(), TEXT("DumpEarlyConfigReads")); const bool bDumpEarlyPakFileReads = FParse::Param(FCommandLine::Get(), TEXT("DumpEarlyPakFileReads")); const bool bForceQuitAfterEarlyReads = FParse::Param(FCommandLine::Get(), TEXT("ForceQuitAfterEarlyReads")); // Overly verbose to avoid a dumb static analysis warning #if WITH_CONFIG_PATCHING constexpr bool bWithConfigPatching = true; #else constexpr bool bWithConfigPatching = false; #endif if (bDumpEarlyConfigReads) { UE::ConfigUtilities::RecordConfigReadsFromIni(); } if (bDumpEarlyPakFileReads) { RecordFileReadsFromPaks(); } if(bWithConfigPatching) { UE_LOGF(LogInit, Verbose, "Begin recording CVar changes for config patching."); UE::ConfigUtilities::RecordApplyCVarSettingsFromIni(); } #if WITH_ENGINE extern ENGINE_API void InitializeRenderingCVarsCaching(); InitializeRenderingCVarsCaching(); #endif #if WITH_EDITOR && WITH_ENGINE // If we're running as a game or server but don't have a project, inform the user and exit. if (bHasEditorToken == false && bHasCommandletToken == false) { if (!FPaths::IsProjectFilePathSet()) { //@todo this is too early to localize FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("Engine", "UERequiresProjectFiles", "Unreal Engine games require a project file as the first parameter.")); // We will crash at some point. Try to reach log initialization to record the buffered logs and then exit. bErrorExitAfterSettingUpLogging = true; } } #endif //WITH_EDITOR #if WITH_APPLICATION_CORE // Get a pointer to the log output device GLogConsole = GScopedLogConsole.Get(); #endif // init Oodle here ; note Decompressions are okay to run before this point FOodleDataCompression::StartupPreInit(); // install named compression format modular features // must be done after FCommandLine and DLL dirs are set up FCompression::Init(); { SCOPED_BOOT_TIMING("LoadPreInitModules"); LoadPreInitModules(); } #if WITH_ENGINE && CSV_PROFILER FCsvProfiler::Get()->Init(); #endif #if WITH_ENGINE AppLifetimeEventCapture::Init(); if (bHasEditorToken) { #if WITH_EDITOR GWarn = &UnrealEdWarn; #else //WITH_EDITOR FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("Engine", "EditorNotSupported", "Editor not supported in this mode.")); FPlatformMisc::RequestExit(false, TEXT("FEngineLoop::PreInitPreStartupScreen.bHasEditorToken")); // We will crash at some point. Try to reach log initialization to record the buffered logs and then exit. bErrorExitAfterSettingUpLogging = true; #endif //WITH_EDITOR } #endif // WITH_ENGINE #if WITH_ENGINE && FRAMEPRO_ENABLED FFrameProProfiler::Initialize(); #endif // FRAMEPRO_ENABLED // Start the application { SCOPED_BOOT_TIMING("AppInit"); if (bErrorExitAfterSettingUpLogging) { AppInitLoggingOnly(); return 1; } else { if (!AppInit()) { return 1; } } } // Try to start the dedicated primary thread now that the command line is available, // and the default output devices have been created. Initializing earlier will cause // logs to be missed by the default output devices. if (!FParse::Param(FCommandLine::Get(), TEXT("NoLogThread"))) { GLog->TryStartDedicatedPrimaryThread(); } if (FPlatformProcess::SupportsMultithreading()) { { SCOPED_BOOT_TIMING("GIOThreadPool->Create"); GIOThreadPool = FQueuedThreadPool::Allocate(); int32 NumThreadsInThreadPool = FPlatformMisc::NumberOfIOWorkerThreadsToSpawn(); if (FPlatformProperties::IsServerOnly()) { NumThreadsInThreadPool = 2; } verify(GIOThreadPool->Create(NumThreadsInThreadPool, 96 * 1024, TPri_AboveNormal, TEXT("IOThreadPool"))); } } FEmbeddedCommunication::ForceTick(1); #if WITH_ENGINE { SCOPED_BOOT_TIMING("System settings and cvar init"); // Initialize system settings before anyone tries to use it... GSystemSettings.Initialize(bHasEditorToken); // Apply renderer settings from console variables stored in the INI. UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("/Script/Engine.RendererSettings"), *GEngineIni, ECVF_SetByProjectSetting); UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("/Script/Engine.RendererOverrideSettings"), *GEngineIni, ECVF_SetByProjectSetting); UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("/Script/Engine.StreamingSettings"), *GEngineIni, ECVF_SetByProjectSetting); UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("/Script/Engine.GarbageCollectionSettings"), *GEngineIni, ECVF_SetByProjectSetting); UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("/Script/Engine.NetworkSettings"), *GEngineIni, ECVF_SetByProjectSetting); #if WITH_EDITOR UE::ConfigUtilities::ApplyCVarSettingsFromIni(TEXT("/Script/UnrealEd.CookerSettings"), *GEngineIni, ECVF_SetByProjectSetting); #endif // WITH_EDITOR #if !UE_SERVER if (!bIsRunningAsDedicatedServer) { if (!bHasCommandletToken) { // Note: It is critical that resolution settings are loaded before the movie starts playing so that the window size and fullscreen state is known UGameUserSettings::PreloadResolutionSettings(); } } #endif // !UE_SERVER } { { SCOPED_BOOT_TIMING("InitScalabilitySystem"); // Init scalability system and defaults Scalability::InitScalabilitySystem(); } #if UE_WITH_CONSTINIT_UOBJECT { SCOPED_BOOT_TIMING("ConstructCompiledInObjects Early"); UE::CoreUObject::ConstructCompiledInObjects(); } #endif // UE_WITH_CONSTINIT_UOBJECT { SCOPED_BOOT_TIMING("InitializeCVarsForActiveDeviceProfile"); // Set all CVars which have been setup in the device profiles. // This may include scalability group settings which will override // the defaults set above which can then be replaced below when // the game user settings are loaded and applied. UDeviceProfileManager::InitializeCVarsForActiveDeviceProfile(); } { SCOPED_BOOT_TIMING("Scalability::LoadState"); // As early as possible to avoid expensive re-init of subsystems, // after SystemSettings.ini file loading so we get the right state, // before ConsoleVariables.ini so the local developer can always override. // after InitializeCVarsForActiveDeviceProfile() so the user can override platform defaults Scalability::LoadState((bHasEditorToken && !GEditorSettingsIni.IsEmpty()) ? GEditorSettingsIni : GGameUserSettingsIni); } if (FPlatformMisc::UseRenderThread()) { GUseThreadedRendering = true; } } #endif // WITH_ENGINE { SCOPED_BOOT_TIMING("LoadConsoleVariablesFromINI"); FConfigCacheIni::LoadConsoleVariablesFromINI(); } { SCOPED_BOOT_TIMING("Platform Initialization"); DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Platform Initialization"), STAT_PlatformInit, STATGROUP_LoadTime); // platform specific initialization now that the SystemSettings are loaded FPlatformMisc::PlatformInit(); #if WITH_APPLICATION_CORE FPlatformApplicationMisc::Init(); #endif FPlatformMemory::Init(); } { SCOPED_BOOT_TIMING("AutoRTFM"); #if WITH_VERSE_VM AutoRTFM::InitializeForUE(Verse::RollbackAutoRTFMWrite); #else AutoRTFM::InitializeForUE(nullptr); #endif } #if WITH_ENGINE { SCOPED_BOOT_TIMING("InitDerivedData"); UE::DerivedData::IoStore::InitializeIoDispatcher(); } #endif // WITH_ENGINE #if !UE_BUILD_SHIPPING { int32 ExtraDevelopmentMemoryMB = (int32)(FPlatformMemory::GetExtraDevelopmentMemorySize() / 1024ull / 1024ull); CSV_METADATA(TEXT("ExtraDevelopmentMemoryMB"), *FString::FromInt(ExtraDevelopmentMemoryMB)); } #endif #if USE_IO_DISPATCHER { SCOPED_BOOT_TIMING("InitIoDispatcher"); FIoDispatcher::InitializePostSettings(); } FModuleManager::Get().LoadModule("IoStoreOnDemandCore"); #if UE_WITH_IOSTOREONDEMAND FModuleManager::Get().LoadModule("IoStoreOnDemand"); #endif // UE_WITH_IOSTOREONDEMAND #if UE_CLIENT || UE_EDITOR FModuleManager::Get().LoadModule("BandwidthDebugDelegates"); FModuleManager::Get().LoadModule("BandwidthMeasurementTool"); FModuleManager::Get().LoadModule("DownlinkBandwidthManager"); #endif // UE_CLIENT || UE_EDITOR #endif // USE_IO_DISPATCHER // Let LogConsole know what ini file it should use to save its setting on exit. // We can't use GGameIni inside log console because it's destroyed in the global // scoped pointer and at that moment GGameIni may already be gone. if (GLogConsole != nullptr) { GLogConsole->SetIniFilename(*GGameIni); } #if CHECK_PUREVIRTUALS FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("Engine", "Error_PureVirtualsEnabled", "The game cannot run with CHECK_PUREVIRTUALS enabled.  Please disable CHECK_PUREVIRTUALS and rebuild the executable.")); FPlatformMisc::RequestExit(false, TEXT("FEngineLoop::PreInitPreStartupScreen.Check_PureVirtuals")); #endif FEmbeddedCommunication::ForceTick(2); PreInitContext.SlowTaskPtr = new FScopedSlowTask(100, NSLOCTEXT("EngineLoop", "EngineLoop_Initializing", "Initializing...")); FScopedSlowTask& SlowTask = *PreInitContext.SlowTaskPtr; #if WITH_ENGINE // allow for game explorer processing (including parental controls) and firewalls installation if (!FPlatformMisc::CommandLineCommands()) { FPlatformMisc::RequestExit(false, TEXT("FEngineLoop::PreInitPreStartupScreen.CommandLineCommands")); } #if !UE_EDITOR // UE_EDITOR doesn't care the meaning of the token except for a few special cases (FooCommandlet, -run=, -game, -server)
	// But when running without UE_EDITOR, we look up the token as a class to see if it is a commandlet name prefix
	FString LateCommandletName;
	if (!IsModeSelected())
	{
		//@hack: We need to set these before calling StaticLoadClass so all required data gets loaded for the commandlets.
		TGuardValue<bool> ScopedGIsClient(GIsClient, true);
		TGuardValue<bool> ScopedGIsServer(GIsServer, true);
#if WITH_EDITOR
		TGuardValue<bool> ScopedGIsEditor(GIsEditor, true);
#endif // WITH_EDITOR
		TGuardValue<bool> ScopedGIsRunningCommandlet(PRIVATE_GIsRunningCommandlet, true);

		// Take the first non-switch command-line parameter (i.e. one not starting with a dash). We will check if it's possibly a commandlet. const FString* NonSwitchParam = TokenArray.FindByPredicate( [](const FString& Token) { return Token[0] != TCHAR('-'); } ); bool bIsPossiblyCommandletName = NonSwitchParam != nullptr; if (bIsPossiblyCommandletName) { FString CommandletName = *NonSwitchParam; if (!CommandletName.EndsWith(TEXT("Commandlet"))) { CommandletName += TEXT("Commandlet"); } UClass* TempCommandletClass = FindFirstObject<UClass>(*CommandletName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("Looking for commandlet class")); if (TempCommandletClass) { checkf(TempCommandletClass->IsChildOf(UCommandlet::StaticClass()), TEXT("It is not valid to have a class that ends with \"Commandlet\" that is not a UCommandlet subclass.")); LateCommandletName = CommandletName; } } } if (!LateCommandletName.IsEmpty()) { SetIsRunningAsCommandlet(LateCommandletName); } // In non-UE_EDITOR configuration this is the point where know enough to finish the mode decision and decide between commandlet or client if (!IsModeSelected()) { SetIsRunningAsRegularClient(); } #endif // If std out device hasn't been initialized yet (there was no -stdout param in the command line) and
	// we meet all the criteria, initialize it now.
	if (!GScopedStdOut && !bHasEditorToken && !bIsRegularClient && !bIsRunningAsDedicatedServer)
	{
		SCOPED_BOOT_TIMING("InitializeStdOutDevice");

		InitializeStdOutDevice();
	}

#if WITH_EDITOR
	if (IsRunningCookCommandlet())
	{
		ITargetPlatformManagerModule* TargetPlatformManager = GetTargetPlatformManager(false);
		FString InitErrors;
		if (TargetPlatformManager && TargetPlatformManager->HasInitErrors(&InitErrors))
		{
			RequestEngineExit(InitErrors);
			return 1;
		}
	}
#endif

	{
		SCOPED_BOOT_TIMING("IPlatformFeaturesModule::Get()");
		// allow the platform to start up any features it may need
		IPlatformFeaturesModule::Get();
	}

	{
		SCOPED_BOOT_TIMING("InitGamePhys");
		// Init physics engine before loading anything, in case we want to do things like cook during post-load.
		if (!InitGamePhys())
		{
			// If we failed to initialize physics we cannot continue.
			return 1;
		}
	}

	{
		bool bShouldCleanShaderWorkingDirectory = true;

		// Only clean the shader working directory if we are the first instance, to avoid deleting files in use by other instances
		//@todo - check if any other instances are running right now
		bShouldCleanShaderWorkingDirectory = FPlatformProcess::IsFirstInstance();

		if (bShouldCleanShaderWorkingDirectory && !FParse::Param(FCommandLine::Get(), TEXT("Multiprocess")))
		{
			SCOPED_BOOT_TIMING("FPlatformProcess::CleanShaderWorkingDirectory");

			// get shader path, and convert it to the userdirectory
			for (const auto& SHaderSourceDirectoryEntry : AllShaderSourceDirectoryMappings())
			{
				FString ShaderDir = FString(FPlatformProcess::BaseDir()) / SHaderSourceDirectoryEntry.Value;
				FString UserShaderDir = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*ShaderDir);
				FPaths::CollapseRelativeDirectories(ShaderDir);

				// make sure we don't delete from the source directory if (ShaderDir != UserShaderDir) { IFileManager::Get().DeleteDirectory(*UserShaderDir, false, true); } } FPlatformProcess::CleanShaderWorkingDir(); } } #if !UE_BUILD_SHIPPING GIsDemoMode = FParse::Param(FCommandLine::Get(), TEXT("DEMOMODE")); #endif // InitEngineTextLocalization loads Paks, needs Oodle to be setup before here InitEngineTextLocalization(); bool bForceEnableHighDPI = false; // This must be called before any window (including the splash screen is created FSlateApplication::InitHighDPI(bForceEnableHighDPI); UStringTable::InitializeEngineBridge(); if (FApp::ShouldUseThreadingForPerformance() && FPlatformMisc::AllowAudioThread()) { bool bUseThreadedAudio = false; if (!GIsEditor) { GConfig->GetBool(TEXT("Audio"), TEXT("UseAudioThread"), bUseThreadedAudio, GEngineIni); } FAudioThread::SetUseThreadedAudio(bUseThreadedAudio); } // Ensure engine localization has loaded before we show the splash FTextLocalizationManager::Get().WaitForAsyncTasks(); // Are we creating a slate application? bool bSlateApplication = !IsRunningDedicatedServer() && (bIsRegularClient || bHasEditorToken); if (bSlateApplication) { if (FPlatformProcess::SupportsMultithreading() && !FParse::Param(FCommandLine::Get(), TEXT("RenderOffScreen"))) { SCOPED_BOOT_TIMING("FPlatformSplash::Show()"); FPlatformSplash::Show(); } // Init platform application SCOPED_BOOT_TIMING("FSlateApplication::Create()"); FSlateApplication::Create(); } else { // If we're not creating the slate application there is some basic initialization
		// that it does that still must be done
		EKeys::Initialize();
		FSlateApplication::InitializeCoreStyle();
	}

	if (GIsEditor)
	{
		// The editor makes use of all cultures in its UI, so pre-load the resource data now to avoid a hitch later
		FInternationalization::Get().LoadAllCultureData();
	}

	FEmbeddedCommunication::ForceTick(3);

	SlowTask.EnterProgressFrame(5);

#if USE_LOCALIZED_PACKAGE_CACHE
	FPackageLocalizationManager::Get().InitializeFromLazyCallback([](FPackageLocalizationManager& InPackageLocalizationManager)
	{
		InPackageLocalizationManager.InitializeFromCache(MakeShareable(new FEnginePackageLocalizationCache()));
	});
#endif	// USE_LOCALIZED_PACKAGE_CACHE

	{
		SCOPED_BOOT_TIMING("FShaderParametersMetadataRegistration::CommitAll()");
		FShaderParametersMetadataRegistration::CommitAll();
	}
	
	{
		SCOPED_BOOT_TIMING("FShaderTypeRegistration::CommitAll()");
		FShaderTypeRegistration::CommitAll();
	}

	{
		SCOPED_BOOT_TIMING("FUniformBufferStruct::InitializeStructs()");
		FShaderParametersMetadata::InitializeAllUniformBufferStructs();
	}

	{
		SCOPED_BOOT_TIMING("PreInitHMDDevice()");
		PreInitHMDDevice();
	}

	FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::PreRHIInit);
	SlowTask.EnterProgressFrame(5, LOCTEXT("InitializingRHI", "Initializing Render Hardware Interface..."));
	{
		SCOPED_BOOT_TIMING("RHIInit");
		// Initialize the RHI.
		RHIInit(bHasEditorToken);
	}

	{
		SCOPED_BOOT_TIMING("PipelineStateCacheInit");
		PipelineStateCache::Init();
	}

	{
		UE_SCOPED_ENGINE_ACTIVITY(TEXT("Initializing Render Settings"));
		SCOPED_BOOT_TIMING("RenderUtilsInit");
		// One-time initialization of global variables based on engine configuration.
		RenderUtilsInit();
	}

	{
		bool bUseCodeLibrary = FPlatformProperties::RequiresCookedData() || GAllowCookedDataInEditorBuilds;
		if (bUseCodeLibrary)
		{
			{
				SCOPED_BOOT_TIMING("FShaderCodeLibrary::InitForRuntime");
				// Will open material shader code storage if project was packaged with it
				// This only opens the Global shader library, which is always in the content dir.
				FShaderCodeLibrary::InitForRuntime(GMaxRHIShaderPlatform);
			}

	#if !UE_EDITOR
			// Cooked data only - but also requires the code library - game only
			if (FPlatformProperties::RequiresCookedData())
			{
				SCOPED_BOOT_TIMING("FShaderPipelineCache::Initialize");
				// Initialize the pipeline cache system. Opening is deferred until the manual call to
				// OpenPipelineFileCache below, after content pak's ShaderCodeLibraries are loaded. FShaderPipelineCache::Initialize(GMaxRHIShaderPlatform); } #endif //!UE_EDITOR } } #if WITH_ODSC check(!GODSCManager); if (FODSCManager::IsODSCEnabled()) { GODSCManager = new FODSCManager(); } #endif if (!FPlatformProperties::RequiresCookedData()) { #if WITH_EDITORONLY_DATA { // Ensure that DDC is initialized from the game thread. UE_SCOPED_ENGINE_ACTIVITY(TEXT("Initializing Derived Data Cache")); SCOPED_BOOT_TIMING("InitDerivedData"); UE::DerivedData::GetCache(); UE::DerivedData::GetBuild(); GetDerivedDataCacheRef(); } #endif #if WITH_EDITOR if (UE::Virtualization::ShouldInitializePreSlate()) { // Explicit initialization of the virtualization system, before slate has initialized and we cannot show error dialogs UE::Virtualization::Initialize(UE::Virtualization::EInitializationFlags::None); } #endif //WITH_EDITOR check(!GDistanceFieldAsyncQueue); GDistanceFieldAsyncQueue = new FDistanceFieldAsyncQueue(); check(!GCardRepresentationAsyncQueue); GCardRepresentationAsyncQueue = new FCardRepresentationAsyncQueue(); if (AllowShaderCompiling()) { check(!GShaderCompilerStats); GShaderCompilerStats = new FShaderCompilerStats(); check(!GShaderCompilingManager); GShaderCompilingManager = new FShaderCompilingManager(); // Shader hash cache is required only for shader compilation. InitializeShaderHashCache(); } else { // create a manager, but it won't do anything internally
			GShaderCompilingManager = new FShaderCompilingManager();
		}
	}

	{
		EShaderPermutationFlags Flags = EShaderPermutationFlags::None;
		
		bool bSupportCookedEditor = false;
		GConfig->GetBool(TEXT("CookedEditorSettings"), TEXT("bSupportCookedEditor"), bSupportCookedEditor, GGameIni);
		Flags |= bSupportCookedEditor ? EShaderPermutationFlags::HasEditorOnlyData : EShaderPermutationFlags::None;
		
		const bool bShouldCompileODSCOnlyShaders = ShouldCompileODSCOnlyShaders();
		Flags |= bShouldCompileODSCOnlyShaders ? EShaderPermutationFlags::IsODSCOnly : EShaderPermutationFlags::None;

		SetAdditionalShaderPermutationFlags(Flags);
	}

	{
		SCOPED_BOOT_TIMING("GetRendererModule");
		// Cache the renderer module in the main thread so that we can safely retrieve it later from the rendering thread.
		GetRendererModule();
	}

	{
		if (AllowShaderCompiling())
		{
			UE_SCOPED_ENGINE_ACTIVITY(TEXT("Initializing Shader Types"));
			SCOPED_BOOT_TIMING("InitializeShaderTypes");

#if WITH_EDITOR
			// Explicitly generate AutogenShaderHeaders.ush prior to shader type initialization
			// (since that process will load and cache this header as a sideeffect)
			FShaderCompileUtilities::GenerateBrdfHeaders(GMaxRHIShaderPlatform);
#endif

			// Initialize shader types before loading any shaders
			InitializeShaderTypes();
		}

		FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::ShaderTypesReady);

		SlowTask.EnterProgressFrame(25, LOCTEXT("CompileGlobalShaderMap", "Compiling Global Shaders..."));

		// Load the global shaders
		if (AllowGlobalShaderLoad())
		{
			LLM_SCOPE(ELLMTag::Shaders);
			SCOPED_BOOT_TIMING("CompileGlobalShaderMap");
			CompileGlobalShaderMap(false);
			if (IsEngineExitRequested())
			{
				// This means we can't continue without the global shader map. return 1; } } SlowTask.EnterProgressFrame(5); { SCOPED_BOOT_TIMING("CreateMoviePlayer"); CreateMoviePlayer(); } if (FPreLoadScreenManager::ArePreLoadScreensEnabled()) { SCOPED_BOOT_TIMING("FPreLoadScreenManager::Create"); FPreLoadScreenManager::Create(); ensure(FPreLoadScreenManager::Get()); } // If platforms support early movie playback we have to start the rendering thread much earlier #if PLATFORM_SUPPORTS_EARLY_MOVIE_PLAYBACK { SCOPED_BOOT_TIMING("PostInitRHI"); PostInitRHI(); } InitRenderingThread(); #endif FEmbeddedCommunication::ForceTick(4); { #if !UE_SERVER// && !UE_EDITOR if (!IsRunningDedicatedServer() && !IsRunningCommandlet()) { TSharedPtr<FSlateRenderer> SlateRenderer = GUsingNullRHI ? FModuleManager::Get().LoadModuleChecked<ISlateNullRendererModule>("SlateNullRenderer").CreateSlateNullRenderer() : FModuleManager::Get().GetModuleChecked<ISlateRHIRendererModule>("SlateRHIRenderer").CreateSlateRHIRenderer(); TSharedRef<FSlateRenderer> SlateRendererSharedRef = SlateRenderer.ToSharedRef(); { SCOPED_BOOT_TIMING("CurrentSlateApp.InitializeRenderer"); // If Slate is being used, initialize the renderer after RHIInit FSlateApplication& CurrentSlateApp = FSlateApplication::Get(); CurrentSlateApp.InitializeRenderer(SlateRendererSharedRef); } { SCOPED_BOOT_TIMING("FEngineFontServices::Create"); // Create the engine font services now that the Slate renderer is ready FEngineFontServices::Create(); } { SCOPED_BOOT_TIMING("LoadModulesForProject(ELoadingPhase::PostSplashScreen)"); // Load up all modules that need to hook into the custom splash screen if (!IProjectManager::Get().LoadModulesForProject(ELoadingPhase::PostSplashScreen) || !IPluginManager::Get().LoadModulesForEnabledPlugins(ELoadingPhase::PostSplashScreen)) { return 1; } } { SCOPED_BOOT_TIMING("PlayFirstPreLoadScreen"); if (FPreLoadScreenManager::Get()) { { SCOPED_BOOT_TIMING("PlayFirstPreLoadScreen - FPreLoadScreenManager::Get()->Initialize"); // initialize and present custom splash screen FPreLoadScreenManager::Get()->Initialize(SlateRendererSharedRef.Get()); } if (FPreLoadScreenManager::Get()->HasRegisteredPreLoadScreenType(EPreLoadScreenTypes::CustomSplashScreen)) { FPreLoadScreenManager::Get()->PlayFirstPreLoadScreen(EPreLoadScreenTypes::CustomSplashScreen); } } } PreInitContext.SlateRenderer = SlateRenderer; } else #endif // !UE_SERVER { { SCOPED_BOOT_TIMING("LoadModulesForProject(ELoadingPhase::PostSplashScreen)"); // Load up all modules that need to hook into the custom splash screen if (!IProjectManager::Get().LoadModulesForProject(ELoadingPhase::PostSplashScreen) || !IPluginManager::Get().LoadModulesForEnabledPlugins(ELoadingPhase::PostSplashScreen)) { return 1; } } } } } #endif // WITH_ENGINE // Save PreInitContext PreInitContext.bDumpEarlyConfigReads = bDumpEarlyConfigReads; PreInitContext.bDumpEarlyPakFileReads = bDumpEarlyPakFileReads; PreInitContext.bForceQuitAfterEarlyReads = bForceQuitAfterEarlyReads; PreInitContext.bWithConfigPatching = bWithConfigPatching; PreInitContext.bHasEditorToken = bHasEditorToken; #if WITH_ENGINE PreInitContext.bIsRegularClient = bIsRegularClient; #endif // WITH_ENGINE PreInitContext.bIsPossiblyUnrecognizedCommandlet = bIsRegularClient && TokenToForward.Len() && !TokenToForward.Contains(TEXT("-")); PRAGMA_DISABLE_DEPRECATION_WARNINGS; PreInitContext.bTokenDoesNotHaveDash = PreInitContext.bIsPossiblyUnrecognizedCommandlet; PRAGMA_ENABLE_DEPRECATION_WARNINGS; PreInitContext.Token = TokenToForward; #if UE_EDITOR || WITH_ENGINE PreInitContext.CommandletCommandLine = CommandletCommandLine; #endif // UE_EDITOR || WITH_ENGINE #if WITH_COREUOBJECT #if (WITH_VERSE_VM || defined(__INTELLISENSE__)) Verse::VerseVM::Startup(); #else verse::FExecutionContext::Create(); #endif #endif return 0;
```

<a id="sym-1455759"></a>

## FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480802

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 2206 · function

```
FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480802()
```

Лямбда AST · строки 2206–2208

```
2205 Захват лямбды — [&bHasCommandletToken, &bHasEditorToken, &bIsRegularClient, &bIsRunningAsDedicatedServer]
2207 Возвращает bHasCommandletToken || bHasEditorToken || bIsRegularClient || bIsRunningAsDedicatedServer
```

<a id="sym-1455760"></a>

## FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480902

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 2214 · function

```
FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480902(FStringView CommandletName)
```

Лямбда AST · строки 2214–2248

```
2211 Захват лямбды — [&CommandletCommandLine, &QuotedTokenArray, &bHasCommandletToken, &bIsRunningAsDedicatedServer, &bHasEditorToken, &bIsRegularClient, &IsModeSelected, &TokenToForward]
2215 Вызывает checkf(!IsModeSelected(), TEXT("SetIsRunningAsCommandlet should not be called after mode has been selected."))
2216 Записывает в bHasCommandletToken значение true
2218 Записывает в TokenToForward значение CommandletName
2220 Записывает в GIsClient значение true
2221 Записывает в GIsServer значение true
2222 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2223   Записывает в GIsEditor значение true
2225 Ветка препроцессора — #if STATS
2227   Если (!UE::Stats::FStats::EnabledForCommandlet())
2229     Вызывает FThreadStats::PrimaryDisableForever()
2233 Записывает в CommandletCommandLine значение FString::Join(QuotedTokenArray, TEXT(" "))
2234 Ветка препроцессора — #if WITH_EDITOR && WITH_ENGINE
2235   Если (CommandletName == TEXTVIEW("cookcommandlet") || FParse::Param(FCommandLine::Get(), TEXT("RunAsCookCommandlet")))
2237     Записывает в PRIVATE_GIsRunningCookCommandlet значение true
2238     Вызывает UE::Cook::InitializeCookGlobals()
2239     Записывает в PRIVATE_GIsRunningDLCCookCommandlet значение (FCString::Strifind(FCommandLine::Get(), TEXT("-dlcname=")) != nullptr)
2242 Ветка препроцессора — #if WITH_ENGINE
2243   Записывает в PRIVATE_GIsRunningCommandlet значение true
2246 Записывает в PRIVATE_GAllowCommandletRendering значение FParse::Param(FCommandLine::Get(), TEXT("AllowCommandletRendering"))
2247 Записывает в PRIVATE_GAllowCommandletAudio значение FParse::Param(FCommandLine::Get(), TEXT("AllowCommandletAudio"))
```

<a id="sym-1455761"></a>

## FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480a02

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 2251 · function

```
FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480a02()
```

Лямбда AST · строки 2251–2277

```
2250 Захват лямбды — [&IsModeSelected, &bIsRegularClient, &TokenArray, &TokenToForward]
2252 Вызывает checkf(!IsModeSelected(), TEXT("SetIsRunningAsRegularClient should not be called after mode has been selected."))
2253 Записывает в bIsRegularClient значение true
2257 Объявляет — const FString* NonSwitchParam = TokenArray.FindByPredicate( [](const FString& Token) { return Token[0] != TCHAR('-'); } );
2264 Если (NonSwitchParam)
2266   Записывает в TokenToForward значение *NonSwitchParam
2269 Записывает в GIsClient значение true
2270 Записывает в GIsServer значение false
2271 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2272   Записывает в GIsEditor значение false
2274 Ветка препроцессора — #if WITH_ENGINE
2275   Вызывает checkf(!PRIVATE_GIsRunningCommandlet, TEXT("It should not be possible for PRIVATE_GIsRunningCommandlet to have been set when calling SetIsRunningAsRegularClient"))
```

<a id="sym-1455762"></a>

## FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480a02::__anon5b36c4480b02

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 2259 · function

```
FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480a02::__anon5b36c4480b02(const FString& Token)
```

Лямбда AST · строки 2259–2261

```
2258 Захват лямбды — []
2260 Возвращает Token[0] != TCHAR('-')
```

<a id="sym-1455763"></a>

## FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480c02

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 2279 · function

```
FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480c02()
```

Лямбда AST · строки 2279–2291

```
2278 Захват лямбды — [&IsModeSelected, &bIsRunningAsDedicatedServer]
2280 Вызывает checkf(!IsModeSelected(), TEXT("SetIsRunningAsDedicatedServer should not be called after mode has been selected."))
2281 Записывает в bIsRunningAsDedicatedServer значение true
2283 Записывает в GIsClient значение false
2284 Записывает в GIsServer значение true
2285 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2286   Записывает в GIsEditor значение false
2288 Ветка препроцессора — #if WITH_ENGINE
2289   Вызывает checkf(!PRIVATE_GIsRunningCommandlet, TEXT("It should not be possible for PRIVATE_GIsRunningCommandlet to have been set when calling SetIsRunningAsDedicatedServer"))
```

<a id="sym-1455764"></a>

## FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480d02

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 2294 · function

```
FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480d02()
```

Лямбда AST · строки 2294–2304

```
2293 Захват лямбды — [&IsModeSelected, &bHasEditorToken]
2295 Вызывает checkf(!IsModeSelected(), TEXT("SetIsRunningAsEditor should not be called after mode has been selected."))
2296 Записывает в bHasEditorToken значение true
2298 Записывает в GIsClient значение true
2299 Записывает в GIsServer значение true
2300 Записывает в GIsEditor значение true
2301 Ветка препроцессора — #if WITH_ENGINE
2302   Вызывает checkf(!PRIVATE_GIsRunningCommandlet, TEXT("It should not be possible for PRIVATE_GIsRunningCommandlet to have been set when calling SetIsRunningAsEditor"))
```

<a id="sym-1455765"></a>

## FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480e02

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 2367 · function

```
FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480e02(const FString& Token)
```

Лямбда AST · строки 2367–2369

```
2366 Захват лямбды — []
2368 Возвращает Token[0] != TCHAR('-') && FPaths::GetExtension(Token) == FProjectDescriptor::GetExtension()
```

<a id="sym-1455766"></a>

## FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480f02

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 2978 · function

```
FEngineLoop::PreInitPreStartupScreen::__anon5b36c4480f02(const FString& Token)
```

Лямбда AST · строки 2978–2980

```
2977 Захват лямбды — []
2979 Возвращает Token[0] != TCHAR('-')
```

<a id="sym-1455767"></a>

## FEngineLoop::PreInitPreStartupScreen::__anon5b36c4481002

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 3141 · function

```
FEngineLoop::PreInitPreStartupScreen::__anon5b36c4481002(FPackageLocalizationManager& InPackageLocalizationManager)
```

Лямбда AST · строки 3141–3143

```
3140 Захват лямбды — []
3142 Вызывает InPackageLocalizationManager.InitializeFromCache(MakeShareable(new FEnginePackageLocalizationCache()))
```

<a id="sym-1455768"></a>

## ConditionallyEnsureOnCommandletErrors

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 3437 · function

```
void ConditionallyEnsureOnCommandletErrors(int32 InNumErrors)
```

AST · строки 3437–3445

```
3439 Объявляет — bool bEnsureOnError = false;
3440 Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("EnsureCommandletOnError"), bEnsureOnError, GEngineIni)
3441 Если (bEnsureOnError)
3443   Вызывает ensureMsgf(InNumErrors == 0, TEXT("Commandlet generated %d errors!"), InNumErrors)
```

<a id="sym-1455769"></a>

## FEngineLoop::PreInitPostStartupScreen

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 3447 · function

```
int32 FEngineLoop::PreInitPostStartupScreen(const TCHAR * CmdLine)
```

AST с фрагментами · строки 3447–4393

```
3449 Операция — ON_SCOPE_EXIT{ FBootProfiling::OnPreInitPostStartupScreenComplete(); }
3450 Вызывает SCOPED_BOOT_TIMING("FEngineLoop::PreInitPostStartupScreen")
3451 Вызывает LLM_SCOPE(ELLMTag::EnginePreInitMemory)
3453 Если (IsEngineExitRequested())
3455   Возвращает 0
3458 Объявляет — extern bool GIsConsoleExecutable;
3459 Ветка препроцессора — #if PLATFORM_WINDOWS
3465   Если (PIMAGE_NT_HEADERS NtHeaders = ImageNtHeader(GetModuleHandle(nullptr)))
3467     Записывает в GIsConsoleExecutable значение (NtHeaders->OptionalHeader.Subsystem == IMAGE_SUBSYSTEM_WINDOWS_CUI)
3469   Иначе
3471     Записывает в GIsConsoleExecutable значение (GetFileType(GetStdHandle(STD_OUTPUT_HANDLE)) == FILE_TYPE_CHAR)
3475 Объявляет — FScopeCycleCounter CycleCount_AfterStats(GET_STATID(STAT_FEngineLoop_PreInitPostStartupScreen_AfterStats));
3478 Объявляет — bool bDumpEarlyConfigReads = PreInitContext.bDumpEarlyConfigReads;
3479 Объявляет — bool bDumpEarlyPakFileReads = PreInitContext.bDumpEarlyPakFileReads;
3480 Объявляет — bool bForceQuitAfterEarlyReads = PreInitContext.bForceQuitAfterEarlyReads;
3481 Объявляет — bool bWithConfigPatching = PreInitContext.bWithConfigPatching;
3482 Объявляет — bool bHasEditorToken = PreInitContext.bHasEditorToken;
3483 Ветка препроцессора — #if WITH_ENGINE
3484   Объявляет — bool bIsRegularClient = PreInitContext.bIsRegularClient;
3486 Объявляет — bool bIsPossiblyUnrecognizedCommandlet = PreInitContext.bIsPossiblyUnrecognizedCommandlet;
3487 Объявляет — FString Token = PreInitContext.Token;
3488 Ветка препроцессора — #if UE_EDITOR || WITH_ENGINE
3489   Объявляет — const TCHAR* CommandletCommandLine = *PreInitContext.CommandletCommandLine;
3492 Вызывает check(PreInitContext.SlowTaskPtr)
3493 Объявляет — FScopedSlowTask& SlowTask = *PreInitContext.SlowTaskPtr;
3495 Ветка препроцессора — #if WITH_ENGINE
3497   Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
3499   Ветка препроцессора — #if !UE_SERVER// && !UE_EDITOR
3500     Если (!IsRunningDedicatedServer() && !IsRunningCommandlet())
3502       Вызывает SCOPED_BOOT_TIMING("PreInitPostStartupScreen_StartupGraphics")
3504       Объявляет — TSharedPtr<FSlateRenderer> SlateRenderer = PreInitContext.SlateRenderer;
3505       Объявляет — TSharedRef<FSlateRenderer> SlateRendererSharedRef = SlateRenderer.ToSharedRef();
3508       Вызывает SCOPED_BOOT_TIMING("LoadModulesForProject(ELoadingPhase::PreEarlyLoadingScreen)")
3510       Если (!IProjectManager::Get().LoadModulesForProject(ELoadingPhase::PreEarlyLoadingScreen) || !IPluginManager::Get().LoadModulesForEnabledPlugins(ELoadingPhase::PreEarlyLoadingScreen))
3512         Возвращает 1
3516       Если (BundleManager != nullptr && !BundleManager->IsNullInterface())
3518         Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.AddStatic( &OnStartupContentMounted, bDumpEarlyConfigReads, bDumpEarlyPakFileReads, bWithConfigPatching, bForceQuitAfterEarlyReads)
3524       Объявляет — bool hasPreloadStartupMovie = false;
3526       Объявляет — bool useDefaultSplash = true;
3528       Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Play Preload Screen"))
3529       Вызывает SCOPED_BOOT_TIMING("PlayFirstPreLoadScreen")
3531       Если (FPreLoadScreenManager::Get())
3533         Вызывает SCOPED_BOOT_TIMING("PlayFirstPreLoadScreen - FPreLoadScreenManager::Get()->Initialize")
3535         Вызывает FPreLoadScreenManager::Get()->Initialize(SlateRendererSharedRef.Get())
3538         Записывает в hasPreloadStartupMovie значение FPreLoadScreenManager::Get()->HasRegisteredPreLoadScreenType(EPreLoadScreenTypes::EarlyStartupScreen) || FPreLoadScreenManager::Get()->HasRegisteredPreLoadScreenType(EPreLoadScreenTypes::EngineLoadingScreen)
3542         Если (FPreLoadScreenManager::Get()->HasRegisteredPreLoadScreenType(EPreLoadScreenTypes::EarlyStartupScreen))
3545           Вызывает FPreLoadScreenManager::Get()->IsResponsibleForRenderingDelegate.AddLambda( [](bool bIsPreloadScreenManResponsibleForRendering) { FPlatformMisc::PlatformHandleSplashScreen(!bIsPreloadScreenManResponsibleForRendering); } )
3551           Вызывает FPreLoadScreenManager::Get()->PlayFirstPreLoadScreen(EPreLoadScreenTypes::EarlyStartupScreen)
3553           Записывает в useDefaultSplash значение false
3555         Иначе
3557           Записывает в useDefaultSplash значение true
3562       Если (IsMoviePlayerEnabled() && !hasPreloadStartupMovie)
3564         Вызывает SCOPED_BOOT_TIMING("GetMoviePlayer()->SetupLoadingScreenFromIni")
3567         Вызывает GetMoviePlayer()->SetupLoadingScreenFromIni()
3570       Если (IsMoviePlayerEnabled() && GetMoviePlayer()->HasEarlyStartupMovie())
3572         Вызывает SCOPED_BOOT_TIMING("EarlyStartupMovie")
3573         Вызывает GetMoviePlayer()->Initialize(SlateRendererSharedRef.Get(), FPreLoadScreenManager::Get() ? FPreLoadScreenManager::Get()->GetRenderWindow() : nullptr)
3576         Вызывает FPlatformMisc::PlatformHandleSplashScreen(false)
3579         Вызывает GetMoviePlayer()->PlayEarlyStartupMovies()
3582         Вызывает FPlatformMisc::PlatformHandleSplashScreen(true)
3584         Ветка препроцессора — #if 0 && PAK_TRACKER// dump the files which have been accessed inside the pak file
3585           Объявляет — FPakPlatformFile* PakPlatformFile = (FPakPlatformFile*)(FPlatformFileManager::Get().FindPlatformFile(FPakPlatformFile::GetTypeName()));
3586           Объявляет — FString FileList = "All files accessed before init\n";
3587           Перебор — for (const auto& PakMapFile : PakPlatformFile->GetPakMap())
3589             Обновляет FileList операцией += с PakMapFile.Key + TEXT("\n")
3591           Вызывает UE_LOGF(LogInit, Display, "\n%ls", *FileList)
3594         Обновляет useDefaultSplash операцией &= с true
3597       Если (useDefaultSplash)
3600         Вызывает FPlatformMisc::PlatformHandleSplashScreen(true)
3603     Фрагмент с неоднозначным синтаксисом — else
3606   Ветка препроцессора — #if !UE_SERVER
3607     Если (IsRunningCommandlet())
3610       Вызывает FEngineFontServices::Create()
3614   Вызывает SCOPED_BOOT_TIMING("LoadModulesForProject(ELoadingPhase::PreEarlyLoadingScreen)")
3617   Если (!IProjectManager::Get().LoadModulesForProject(ELoadingPhase::PreEarlyLoadingScreen) || !IPluginManager::Get().LoadModulesForEnabledPlugins(ELoadingPhase::PreEarlyLoadingScreen))
3620     Возвращает 1
3627   Если (BundleManager == nullptr || BundleManager->IsNullInterface() || !BundleManager->SupportsEarlyStartupPatching())
3630     Если (FCoreDelegates::OnMountAllPakFiles.IsBound() && FPaths::HasProjectPersistentDownloadDir() )
3632       Вызывает SCOPED_BOOT_TIMING("MountPaksAfterEarlyStartupScreen")
3634       Объявляет — FString InstalledGameContentDir = FPaths::Combine(*FPaths::ProjectPersistentDownloadDir(), TEXT("InstalledContent"), FApp::GetProjectName(), TEXT("Content"), TEXT("Paks"));
3635       Вызывает FPlatformMisc::AddAdditionalRootDirectory(FPaths::Combine(*FPaths::ProjectPersistentDownloadDir(), TEXT("InstalledContent")))
3637       Объявляет — TArray<FString> PakFolders;
3638       Вызывает PakFolders.Add(InstalledGameContentDir)
3639       Вызывает FCoreDelegates::OnMountAllPakFiles.Execute(PakFolders)
3642       Вызывает IPluginManager::Get().RefreshPluginsList()
3643       Вызывает IPluginManager::Get().LoadModulesForEnabledPlugins(ELoadingPhase::PreEarlyLoadingScreen)
3646     Вызывает DumpEarlyReads(bDumpEarlyConfigReads, bDumpEarlyPakFileReads, bForceQuitAfterEarlyReads)
3649     Если (bWithConfigPatching)
3651       Вызывает SCOPED_BOOT_TIMING("ReapplyCVarsFromIniAfterEarlyStartupScreen")
3652       Вызывает HandleConfigReload(bWithConfigPatching)
3657     Вызывает LLM_SCOPE(ELLMTag::Shaders)
3658     Вызывает SCOPED_BOOT_TIMING("FShaderCodeLibrary::OpenLibrary")
3661     Вызывает FShaderCodeLibrary::OpenLibrary(FApp::GetProjectName(), FPaths::ProjectContentDir())
3662     Перебор — for (const FString& RootDir : FPlatformMisc::GetAdditionalRootDirectories())
3664       Вызывает FShaderCodeLibrary::OpenLibrary(FApp::GetProjectName(), FPaths::Combine(RootDir, FApp::GetProjectName(), TEXT("Content")))
3668     Вызывает FShaderPipelineCache::OpenPipelineFileCache(GMaxRHIShaderPlatform)
3671   Ветка препроцессора — #if WITH_EDITOR
3672     Вложенное определение — else if (GAllowCookedDataInEditorBuilds)
3685   Вызывает InitGameTextLocalization()
3687   Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Initial UObject load"), STAT_InitialUObjectLoad, STATGROUP_LoadTime)
3691   Вызывает FPackageName::RegisterShortPackageNamesForUObjectModules()
3693   Вызывает SlowTask.EnterProgressFrame(5)
3697   Вызывает SCOPED_BOOT_TIMING("LoadAssetRegistryModule")
3698   Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Loading AssetRegistry"))
3700   Вызывает FModuleManager::Get().LoadModule("AssetRegistry")
3702   Ветка препроцессора — #if WITH_COREUOBJECT
3705     Вызывает IPackageResourceManager::Initialize()
3707   Ветка препроцессора — #if WITH_EDITOR
3709     Вызывает IBulkDataRegistry::Initialize()
3712   Вызывает FEmbeddedCommunication::ForceTick(5)
3716   Вызывает FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::PreObjectSystemReady)
3720   Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Initializing UObject Classes"))
3721   Вызывает ProcessNewlyLoadedUObjects()
3724   Ветка препроцессора — #if WITH_EDITOR
3730     Если (AllowShaderCompiling())
3732       Вызывает GenerateShaderHeaders()
3735     Если (!UE::Virtualization::ShouldInitializePreSlate())
3738       Вызывает UE::Virtualization::Initialize(UE::Virtualization::EInitializationFlags::None)
3743   Вызывает FTextLocalizationManager::Get().WaitForAsyncTasks()
3745   Вызывает FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::ObjectSystemReady)
3747   Вызывает FEmbeddedCommunication::ForceTick(6)
3749   Ветка препроцессора — #if USE_LOCALIZED_PACKAGE_CACHE
3751     Вызывает SCOPED_BOOT_TIMING("FPackageLocalizationManager::Get().PerformLazyInitialization()")
3754     Вызывает FPackageLocalizationManager::Get().PerformLazyInitialization()
3759   Вызывает SCOPED_BOOT_TIMING("InitDefaultMaterials etc")
3762   Вызывает UMaterialInterface::InitDefaultMaterials()
3763   Вызывает UMaterialInterface::AssertDefaultMaterialsExist()
3764   Вызывает UMaterialInterface::AssertDefaultMaterialsPostLoaded()
3769   Вызывает SCOPED_BOOT_TIMING("IStreamingManager::Get()")
3771   Вызывает IStreamingManager::Get()
3774   Вызывает SlowTask.EnterProgressFrame(5)
3777   Вызывает FModuleManager::Get().StartProcessingNewlyLoadedObjects()
3779   Вызывает FEmbeddedCommunication::ForceTick(7)
3781   Вызывает SlowTask.EnterProgressFrame(10)
3784   Вызывает SCOPED_BOOT_TIMING("LoadStartupCoreModules")
3785   Если (!LoadStartupCoreModules())
3788     Возвращает 1
3793   Вызывает SlowTask.EnterProgressFrame(10)
3796   Вызывает SCOPED_BOOT_TIMING("IProjectManager::Get().LoadModulesForProject(ELoadingPhase::PreLoadingScreen)")
3798   Если (!IProjectManager::Get().LoadModulesForProject(ELoadingPhase::PreLoadingScreen) || !IPluginManager::Get().LoadModulesForEnabledPlugins(ELoadingPhase::PreLoadingScreen))
3800     Возвращает 1
3804   Ветка препроцессора — #if !UE_SERVER
3806     Если (IsMoviePlayerEnabled() && !GetMoviePlayer()->IsMovieCurrentlyPlaying())
3808       Вызывает SCOPED_BOOT_TIMING("FPreLoadScreenManager::Get()->Initialize etc")
3809       Если (FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer())
3811         Если (FPreLoadScreenManager::Get())
3813           Если (FPreLoadScreenManager::Get()->HasRegisteredPreLoadScreenType(EPreLoadScreenTypes::EngineLoadingScreen))
3815             Вызывает FPreLoadScreenManager::Get()->Initialize(*Renderer)
3817           Иначе
3820             Вызывает GetMoviePlayer()->Initialize(*Renderer, FPreLoadScreenManager::Get()->GetRenderWindow())
3823         Иначе
3825           Вызывает GetMoviePlayer()->Initialize(*Renderer, nullptr)
3832   Вызывает SCOPED_BOOT_TIMING("FPlatformApplicationMisc::PostInit")
3834   Вызывает FPlatformApplicationMisc::PostInit()
3836   Вызывает SlowTask.EnterProgressFrame(5)
3838   Ветка препроцессора — #if !PLATFORM_SUPPORTS_EARLY_MOVIE_PLAYBACK
3840     Вызывает SCOPED_BOOT_TIMING("PostInitRHI etc")
3841     Вызывает PostInitRHI()
3844     Вызывает InitRenderingThread()
3848   Ветка препроцессора — #if !UE_SERVER// && !UE_EDITOR
3849     Если (IsMoviePlayerEnabled() && !GetMoviePlayer()->IsMovieCurrentlyPlaying())
3851       Вызывает SCOPED_BOOT_TIMING("PlayFirstPreLoadScreen etc")
3852       Если (FPreLoadScreenManager::Get() && FPreLoadScreenManager::Get()->HasRegisteredPreLoadScreenType(EPreLoadScreenTypes::EngineLoadingScreen))
3854         Вызывает FPreLoadScreenManager::Get()->PlayFirstPreLoadScreen(EPreLoadScreenTypes::EngineLoadingScreen)
3855         Вызывает FPreLoadScreenManager::Get()->SetEngineLoadingComplete(false)
3857       Иначе
3860         Вызывает GetMoviePlayer()->PlayMovie()
3866   Вызывает SCOPED_BOOT_TIMING("PlatformHandleSplashScreen etc")
3867   Ветка препроцессора — #if !UE_SERVER
3868     Если (!IsRunningDedicatedServer())
3871       Вызывает FPlatformMisc::PlatformHandleSplashScreen(!(IsMoviePlayerEnabled() && GetMoviePlayer()->IsMovieCurrentlyPlaying()))
3873     Фрагмент с неоднозначным синтаксисом — else
3877   Вызывает FPlatformMisc::PlatformHandleSplashScreen(true)
3882   Вызывает FCoreUObjectDelegates::PreGarbageCollectConditionalBeginDestroy.AddStatic(StartRenderCommandFenceBundler)
3883   Вызывает FCoreUObjectDelegates::PostGarbageCollectConditionalBeginDestroy.AddStatic(StopRenderCommandFenceBundler)
3886   Ветка препроцессора — #if WITH_EDITOR
3888     Вызывает FUnrealEdMisc::Get().MountTemplateSharedPaths()
3891     Вызывает FAnimationUtils::PreloadCompressionSettings()
3895   Вызывает SCOPED_BOOT_TIMING("LoadStartupModules")
3896   Если (!LoadStartupModules())
3899     Возвращает 1
3902   Ветка препроцессора — #else // !WITH_ENGINE
3903     Ветка препроцессора — #if WITH_COREUOBJECT
3905       Вызывает IPackageResourceManager::Initialize()
3909 Ветка препроцессора — #if WITH_COREUOBJECT
3910   Если (GUObjectArray.IsOpenForDisregardForGC())
3914     Вызывает FlushAsyncLoading()
3916     Вызывает SCOPED_BOOT_TIMING("CloseDisregardForGC")
3917     Вызывает GUObjectArray.CloseDisregardForGC()
3919   Вызывает NotifyRegistrationComplete()
3920   Вызывает FReferencerFinder::NotifyRegistrationComplete()
3923 Ветка препроцессора — #if WITH_ENGINE
3924   Если (UOnlineEngineInterface::Get()->IsLoaded())
3926     Вызывает SetIsServerForOnlineSubsystemsDelegate(FQueryIsRunningServer::CreateStatic(&IsServerDelegateForOSS))
3929   Вызывает SlowTask.EnterProgressFrame(5)
3931   Если (!bHasEditorToken && !IsRunningDedicatedServer())
3933     Объявляет — UClass* CommandletClass = nullptr;
3935     Если (!bIsRegularClient)
3937       Вызывает checkf(PRIVATE_GIsRunningCommandlet, TEXT("This should have been set in PreInitPreStartupScreen"))
3939       Записывает в CommandletClass значение Cast<UClass>(StaticFindFirstObject(UClass::StaticClass(), *Token, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("looking for commandlet")))
3940       Объявляет — int32 PeriodIdx;
3941       Если (!CommandletClass && Token.FindChar('.', PeriodIdx))
3944         Вызывает FModuleManager::Get().LoadModule(*Token.Left(PeriodIdx))
3945         Записывает в CommandletClass значение FindFirstObject<UClass>(*Token, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("Looking for commandlet class"))
3947       Если (!CommandletClass)
3949         Если (GLogConsole && !GIsSilent)
3951           Вызывает GLogConsole->Show(true)
3953         Вызывает UE_LOGF(LogInit, Error, "%ls looked like a commandlet, but we could not find the class.", *Token)
3954         Вызывает RequestEngineExit(FString::Printf(TEXT("Failed to find commandlet class %s"), *Token))
3955         Возвращает 1
3958       Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_MAC || PLATFORM_UNIX
3959         Если (GIsConsoleExecutable)
3961           Если (GLogConsole != nullptr && GLogConsole->IsAttached())
3963             Вызывает GLog->RemoveOutputDevice(GLogConsole)
3966           Вызывает FPlatformMisc::SetGracefulTerminationHandler()
3968         Фрагмент с неоднозначным синтаксисом — else
3972       Если ( GLogConsole && !GIsSilent )
3974         Вызывает GLogConsole->Show( true )
3979       Вызывает setvbuf(stdout, nullptr, _IONBF, 0)
3981       Вызывает UE_LOGF(LogInit, Log, "Executing %ls", *CommandletClass->GetFullName() )
3984       Объявляет — UCommandlet* Default = CastChecked<UCommandlet>(CommandletClass->GetDefaultObject());
3986       Если ( IsEngineExitRequested() )
3989         Возвращает 1
3992       Записывает в GIsClient значение Default->IsClient
3993       Записывает в GIsServer значение Default->IsServer
3994       Ветка препроцессора — #if WITH_EDITOR
3995         Записывает в GIsEditor значение Default->IsEditor
3996         Ветка препроцессора — #else
3997           Если (Default->IsEditor)
3999             Вызывает UE_LOGF(LogInit, Error, "Cannot run editor commandlet %ls with game executable.", *CommandletClass->GetFullName())
4000             Вызывает RequestEngineExit(TEXT("Tried to run commandlet in non-editor build"))
4001             Возвращает 1
4005       Если ( !Default->LogToConsole )
4007         Вызывает GLog->RemoveOutputDevice( GLogConsole )
4011       Вызывает CommandletClass->GetDefaultObject<UCommandlet>()->CreateCustomEngine(CommandletCommandLine)
4012       Если ( GEngine == nullptr )
4014         Ветка препроцессора — #if WITH_EDITOR
4015           Если ( GIsEditor )
4017             Объявляет — FString EditorEngineClassName;
4018             Вызывает GConfig->GetString(TEXT("/Script/Engine.Engine"), TEXT("EditorEngine"), EditorEngineClassName, GEngineIni)
4019             Объявляет — UClass* EditorEngineClass = StaticLoadClass( UEditorEngine::StaticClass(), nullptr, *EditorEngineClassName);
4020             Если (EditorEngineClass == nullptr)
4022               Вызывает UE_LOGF(LogInit, Fatal, "Failed to load Editor Engine class '%ls'.", *EditorEngineClassName)
4025             Записывает в GEngine значение GEditor = NewObject<UEditorEngine>(GetTransientPackage(), EditorEngineClass)
4027             Вызывает GEngine->ParseCommandline()
4029             Вызывает UE_LOGF(LogInit, Log, "Initializing Editor Engine...")
4030             Вызывает GEditor->InitEditor(this)
4031             Вызывает UE_LOGF(LogInit, Log, "Initializing Editor Engine Completed")
4033           Фрагмент с неоднозначным синтаксисом — else
4036         Объявляет — FString GameEngineClassName;
4037         Вызывает GConfig->GetString(TEXT("/Script/Engine.Engine"), TEXT("GameEngine"), GameEngineClassName, GEngineIni)
4039         Объявляет — UClass* EngineClass = StaticLoadClass( UEngine::StaticClass(), nullptr, *GameEngineClassName);
4041         Если (EngineClass == nullptr)
4043           Вызывает UE_LOGF(LogInit, Fatal, "Failed to load Engine class '%ls'.", *GameEngineClassName)
4047         Записывает в GEngine значение NewObject<UEngine>(GetTransientPackage(), EngineClass)
4048         Вызывает check(GEngine)
4050         Вызывает GEngine->ParseCommandline()
4052         Вызывает UE_LOGF(LogInit, Log, "Initializing Game Engine...")
4053         Вызывает GEngine->Init(this)
4054         Вызывает UE_LOGF(LogInit, Log, "Initializing Game Engine Completed")
4060       Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnPostEngineInit", CoreDelegatesColor)
4061       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FCoreDelegates::OnPostEngineInit.Broadcast();
4063       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FCoreDelegates::GetOnPostEngineInit().Broadcast();
4068       Вызывает ensure(IProjectManager::Get().LoadModulesForProject(ELoadingPhase::PostEngineInit))
4069       Вызывает ensure(IPluginManager::Get().LoadModulesForEnabledPlugins(ELoadingPhase::PostEngineInit))
4072       Вызывает SetEngineStartupModuleLoadingComplete()
4076       Вызывает GLog->EnableBacklog(false)
4079       Вызывает FAutomationTestFramework::Get().RunSmokeTests()
4081       Объявляет — UCommandlet* Commandlet = NewObject<UCommandlet>(GetTransientPackage(), CommandletClass);
4082       Вызывает check(Commandlet)
4083       Вызывает Commandlet->AddToRoot()
4086       Объявляет — double CommandletExecutionStartTime = FPlatformTime::Seconds();
4090       Вызывает Commandlet->ParseParms( CommandletCommandLine )
4091       Ветка препроцессора — #if STATS
4093         Вызывает CycleCount_AfterStats.StopAndResetStatId()
4095       Вызывает UE::Stats::FStats::TickCommandletStats()
4097       Ветка препроцессора — #if WITH_ENGINE
4098         Записывает в PRIVATE_GRunningCommandletClass значение CommandletClass
4102       Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnCommandletPreMain", CoreDelegatesColor)
4103       Вызывает FCoreDelegates::OnCommandletPreMain.Broadcast()
4106       Объявляет — int32 ErrorLevel;
4108       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*WriteToString<512>(TEXT("Commandlet Main "), Commandlet->GetFName()))
4109       Объявляет — FTrackedActivityScope CommandletActivity(FTrackedActivity::GetEngineActivity(), *FString::Printf(TEXT("Running %s"), *Commandlet->GetName()), false, FTrackedActivity::ELight::Green);
4110       Записывает в ErrorLevel значение Commandlet->Main(CommandletCommandLine)
4114       Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnCommandletPostMain", CoreDelegatesColor)
4115       Вызывает FCoreDelegates::OnCommandletPostMain.Broadcast()
4118       Ветка препроцессора — #if WITH_ENGINE
4119         Записывает в PRIVATE_GRunningCommandletClass значение nullptr
4122       Вызывает UE::Stats::FStats::TickCommandletStats()
4124       Вызывает RequestEngineExit(FString::Printf(TEXT("Commandlet %s finished execution (result %d)"), *Commandlet->GetName(), ErrorLevel))
4127       Если ( Commandlet->ShowErrorCount )
4129         Объявляет — TArray<FString> AllErrors;
4130         Объявляет — TArray<FString> AllWarnings;
4131         Вызывает GWarn->GetErrors(AllErrors)
4132         Вызывает GWarn->GetWarnings(AllWarnings)
4134         Если (AllErrors.Num() || AllWarnings.Num())
4136           Вызывает SET_WARN_COLOR(COLOR_WHITE)
4137           Вызывает UE_LOGF(LogInit, Display, "")
4138           Вызывает UE_LOGF(LogInit, Display, "Warning/Error Summary (Unique only)")
4139           Вызывает UE_LOGF(LogInit, Display, "-----------------------------------")
4141           Объявляет — const int32 MaxMessagesToShow = (GIsBuildMachine || FParse::Param(FCommandLine::Get(), TEXT("DUMPALLWARNINGS"))) ? (AllErrors.Num() + AllWarnings.Num()) : 50;
4144           Объявляет — TSet<FString> ShownMessages;
4145           Вызывает ShownMessages.Empty(MaxMessagesToShow)
4147           Вызывает SET_WARN_COLOR(COLOR_RED)
4149           Перебор — for (const FString& ErrorMessage : AllErrors)
4151             Объявляет — bool bAlreadyShown = false;
4152             Вызывает ShownMessages.Add(ErrorMessage, &bAlreadyShown)
4154             Если (!bAlreadyShown)
4156               Если (ShownMessages.Num() > MaxMessagesToShow)
4158                 Вызывает SET_WARN_COLOR(COLOR_WHITE)
4159                 Вызывает UE_CLOG(MaxMessagesToShow < AllErrors.Num(), LogInit, Display, TEXT("NOTE: Only first %d errors displayed."), MaxMessagesToShow)
4160                 Выходит из ближайшего цикла или switch — break;
4163               Вызывает UE_LOGF(LogInit, Display, "%ls", *ErrorMessage)
4167           Вызывает SET_WARN_COLOR(COLOR_YELLOW)
4168           Вызывает ShownMessages.Empty(MaxMessagesToShow)
4170           Перебор — for (const FString& WarningMessage : AllWarnings)
4172             Объявляет — bool bAlreadyShown = false;
4173             Вызывает ShownMessages.Add(WarningMessage, &bAlreadyShown)
4175             Если (!bAlreadyShown)
4177               Если (ShownMessages.Num() > MaxMessagesToShow)
4179                 Вызывает SET_WARN_COLOR(COLOR_WHITE)
4180                 Вызывает UE_CLOG(MaxMessagesToShow < AllWarnings.Num(), LogInit, Display, TEXT("NOTE: Only first %d warnings displayed."), MaxMessagesToShow)
4181                 Выходит из ближайшего цикла или switch — break;
4184               Вызывает UE_LOGF(LogInit, Display, "%ls", *WarningMessage)
4190         Вызывает ConditionallyEnsureOnCommandletErrors(AllErrors.Num())
4192         Вызывает UE_LOGF(LogInit, Display, "")
4194         Если ( ErrorLevel != 0 )
4196           Вызывает SET_WARN_COLOR(COLOR_RED)
4197           Вызывает UE_LOGF(LogInit, Display, "Commandlet->Main return this error code: %d", ErrorLevel )
4198           Вызывает UE_LOGF(LogInit, Display, "With %d error(s), %d warning(s)", AllErrors.Num(), AllWarnings.Num() )
4200         Иначе
4200           Если ( ( AllErrors.Num() == 0 ) )
4202             Вызывает SET_WARN_COLOR(AllWarnings.Num() ? COLOR_YELLOW : COLOR_GREEN)
4203             Вызывает UE_LOGF(LogInit, Display, "Success - %d error(s), %d warning(s)", AllErrors.Num(), AllWarnings.Num() )
4205           Иначе
4207             Вызывает SET_WARN_COLOR(COLOR_RED)
4208             Вызывает UE_LOGF(LogInit, Display, "Failure - %d error(s), %d warning(s)", AllErrors.Num(), AllWarnings.Num() )
4210         Вызывает CLEAR_WARN_COLOR()
4212       Иначе
4214         Вызывает UE_LOGF(LogInit, Display, "Finished.")
4218       Если (!Commandlet->UseCommandletResultAsExitCode)
4220         Если ((ErrorLevel == 0) && (GWarn->GetNumErrors() > 0))
4222           Записывает в ErrorLevel значение 1
4226       Объявляет — double CommandletExecutionTime = FPlatformTime::Seconds() - CommandletExecutionStartTime;
4227       Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
4228       Объявляет — uint64 PeakPhysMemoryMB = static_cast<uint64>(Stats.PeakUsedPhysical) / (1024 * 1024);
4229       Объявляет — uint64 PeakVirtMemoryMB = static_cast<uint64>(Stats.PeakUsedVirtual) / (1024 * 1024);
4230       Если (CommandletExecutionTime <= 60)
4232         Фрагмент с неоднозначным синтаксисом — UE_LOG(LogInit, Display, LINE_TERMINATOR TEXT(
4232         Операция — "Execution of commandlet took:  %.2f seconds, PeakPhysMemoryMB=%llu MB, PeakVirtMemoryMB=%llu MB"), CommandletExecutionTime, PeakPhysMemoryMB, PeakVirtMemoryMB
4235       Иначе
4237         Объявляет — FTimespan ExecutionTimeSpan = FTimespan::FromSeconds(CommandletExecutionTime);
4238         Объявляет — int32 Hours = (int32)(ExecutionTimeSpan.GetTotalHours());
4239         Объявляет — int32 Minutes = ExecutionTimeSpan.GetMinutes();
4240         Объявляет — int32 Seconds = ExecutionTimeSpan.GetSeconds();
4243         Если (Hours)
4245           Фрагмент с неоднозначным синтаксисом — UE_LOG(LogInit, Display, LINE_TERMINATOR TEXT(
4245           Операция — "Execution of commandlet took:  %dh %dm %ds (%.2f seconds), PeakPhysMemoryMB=%llu MB, PeakVirtMemoryMB=%llu MB"), Hours, Minutes, Seconds, CommandletExecutionTime, PeakPhysMemoryMB, PeakVirtMemoryMB
4248         Иначе
4250           Фрагмент с неоднозначным синтаксисом — UE_LOG(LogInit, Display, LINE_TERMINATOR TEXT(
4250           Операция — "Execution of commandlet took:  %dm %ds (%.2f seconds), PeakPhysMemoryMB=%llu MB, PeakVirtMemoryMB=%llu MB"), Minutes, Seconds, CommandletExecutionTime, PeakPhysMemoryMB, PeakVirtMemoryMB
4255       Объявляет — const bool bShouldPerformFastExit = Commandlet->FastExit || FParse::Param(FCommandLine::Get(), TEXT("fastexit"));
4256       Если (bShouldPerformFastExit)
4258         Вызывает FPlatformMisc::RequestExitWithStatus(true, ErrorLevel)
4262       Возвращает ErrorLevel
4264     Иначе
4267       Вызывает check(bIsRegularClient)
4269       Если (bIsPossiblyUnrecognizedCommandlet)
4272         Объявляет — UClass* TempCommandletClass = FindFirstObject<UClass>(*(Token + TEXT("Commandlet")), EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("Looking for commandlet class"));
4273         Если (TempCommandletClass)
4275           Вызывает UE_LOGF(LogInit, Fatal, "You probably meant to call a commandlet. Please use the full name %ls.", *(Token+TEXT("Commandlet")))
4282   Если ( IsEngineExitRequested() )
4284     Если ( GEngine != nullptr )
4286       Ветка препроцессора — #if WITH_EDITOR
4287         Если (GIsEditor)
4289           Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnEditorPreExit", CoreDelegatesColor)
4290           Вызывает FEditorDelegates::OnEditorPreExit.Broadcast()
4294       Вызывает GEngine->PreExit()
4296     Вызывает AppPreExit()
4298     Возвращает 1
4301   Вызывает FEmbeddedCommunication::ForceTick(8)
4303   Если (FParse::Param(FCommandLine::Get(),TEXT("DUMPMOVIE")))
4306     Записывает в GIsDumpingMovie значение -1
4310   Записывает в GAreScreenMessagesEnabled значение !GIsDumpingMovie && !GIsDemoMode
4312   Ветка препроцессора — #if !UE_BUILD_SHIPPING
4313     Если (FParse::Param(FCommandLine::Get(),TEXT("NOSCREENMESSAGES")))
4315       Записывает в GAreScreenMessagesEnabled значение false
4318     Если (GEngine && FParse::Param(FCommandLine::Get(), TEXT("statunit")))
4320       Вызывает GEngine->Exec(nullptr, TEXT("stat unit"))
4324     Если ( FApp::IsBenchmarking() || FParse::Param(FCommandLine::Get(),TEXT("NOINI")))
4326       Вызывает GConfig->Detach( GEngineIni )
4327       Вызывает GConfig->Detach( GInputIni )
4328       Вызывает GConfig->Detach( GGameIni )
4329       Вызывает GConfig->Detach( GEditorIni )
4334   Записывает в PendingCleanupObjects значение nullptr
4337   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
4338     Вызывает FModuleManager::Get().LoadModule(TEXT("ProfileVisualizer"))
4342   Если (!IsRunningDedicatedServer())
4344     Вызывает GetHighResScreenshotConfig().Init()
4348   Если (AllowGlobalShaderLoad())
4350     Вызывает PrecacheComputePipelineStatesForGlobalShaders(GMaxRHIFeatureLevel, nullptr)
4353   Вызывает UE::RenderCommandPipe::Initialize()
4355   Ветка препроцессора — #else // WITH_ENGINE
4356     Вызывает InitEngineTextLocalization()
4357     Вызывает InitGameTextLocalization()
4358     Вызывает FTextLocalizationManager::Get().WaitForAsyncTasks()
4359     Ветка препроцессора — #if USE_LOCALIZED_PACKAGE_CACHE
4361       Вызывает SCOPED_BOOT_TIMING("FPackageLocalizationManager::Get().InitializeFromDefaultCache")
4362       Вызывает FPackageLocalizationManager::Get().InitializeFromDefaultCache()
4365     Ветка препроцессора — #if WITH_APPLICATION_CORE
4367       Вызывает SCOPED_BOOT_TIMING("FPlatformApplicationMisc::PostInit")
4368       Вызывает FPlatformApplicationMisc::PostInit()
4374 Вызывает SCOPED_BOOT_TIMING("RunSmokeTests")
4376 Вызывает FAutomationTestFramework::Get().RunSmokeTests()
4379 Ветка препроцессора — #if WITH_ENGINE && (!UE_BUILD_SHIPPING)
4380   Объявляет — IRHITestModule* RHIUnitTests = static_cast<IRHITestModule*>(FModuleManager::Get().GetModule(TEXT("RHITests")));
4381   Если (RHIUnitTests)
4383     Вызывает RHIUnitTests->RunAllTests()
4387 Вызывает FEmbeddedCommunication::ForceTick(9)
4389 Вызывает PreInitContext.Cleanup()
4392 Возвращает 0
```

<a id="sym-1455770"></a>

## FEngineLoop::PreInitPostStartupScreen::__anon5b36c4481102

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 3547 · function

```
FEngineLoop::PreInitPostStartupScreen::__anon5b36c4481102(bool bIsPreloadScreenManResponsibleForRendering)
```

Лямбда AST · строки 3547–3549

```
3546 Захват лямбды — []
3548 Вызывает FPlatformMisc::PlatformHandleSplashScreen(!bIsPreloadScreenManResponsibleForRendering)
```

<a id="sym-1455771"></a>

## FEngineLoop::PreInit

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 4395 · function

```
int32 FEngineLoop::PreInit(const TCHAR * CmdLine)
```

AST · строки 4395–4422

```
4397 Ветка препроцессора — #if UE_ENABLE_ARRAY_SLACK_TRACKING
4402   Вызывает ArraySlackTrackInit()
4405 Вызывает FBootProfiling::InitCounters()
4407 Объявляет — const int32 rv1 = PreInitPreStartupScreen(CmdLine);
4408 Если (rv1 != 0)
4410   Вызывает PreInitContext.Cleanup()
4411   Возвращает rv1
4414 Объявляет — const int32 rv2 = PreInitPostStartupScreen(CmdLine);
4415 Если (rv2 != 0)
4417   Вызывает PreInitContext.Cleanup()
4418   Возвращает rv2
4421 Возвращает 0
```

<a id="sym-1455772"></a>

## FEngineLoop::LoadCoreModules

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 4424 · function

```
bool FEngineLoop::LoadCoreModules()
```

AST · строки 4424–4434

```
4427 Ветка препроцессора — #if WITH_COREUOBJECT
4429   Вызывает RegisterModularObjectsProcessing()
4430   Возвращает FModuleManager::Get().LoadModule(TEXT("CoreUObject")) != nullptr
4431   Ветка препроцессора — #else
4432     Возвращает true
```

<a id="sym-1455773"></a>

## FEngineLoop::CleanupPreInitContext

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 4437 · function

```
void FEngineLoop::CleanupPreInitContext()
```

Передаёт управление PreInitContext.Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4437–4440

```
4439 Вызывает PreInitContext.Cleanup()
```

<a id="sym-1455774"></a>

## FEngineLoop::LoadPreInitModules

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 4442 · function

```
void FEngineLoop::LoadPreInitModules()
```

AST · строки 4442–4495

```
4444 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Loading PreInit Modules"), STAT_PreInitModules, STATGROUP_LoadTime)
4447 Ветка препроцессора — #if WITH_ENGINE
4448   Вызывает FModuleManager::Get().LoadModule(TEXT("Engine"))
4450   Вызывает FModuleManager::Get().LoadModule(TEXT("Renderer"))
4452   Вызывает FModuleManager::Get().LoadModule(TEXT("AnimGraphRuntime"))
4454   Вызывает FPlatformApplicationMisc::LoadPreInitModules()
4456   Ветка препроцессора — #if !UE_SERVER
4457     Если (!IsRunningDedicatedServer() )
4459       Если (!GUsingNullRHI)
4462         Вызывает FModuleManager::Get().LoadModuleChecked<ISlateRHIRendererModule>("SlateRHIRenderer")
4467   Вызывает FModuleManager::Get().LoadModule(TEXT("Landscape"))
4469   Вызывает FModuleManager::Get().LoadModule(TEXT("RHICore"))
4473   Вызывает FModuleManager::Get().LoadModule(TEXT("RenderCore"))
4475   Ветка препроцессора — #if WITH_EDITORONLY_DATA
4478     Вызывает FModuleManager::Get().LoadModule(TEXT("TextureCompressor"))
4481   Если (!FPlatformProperties::RequiresCookedData())
4483     Вызывает FModuleManager::Get().LoadModule(TEXT("Virtualization"))
4487 Ветка препроцессора — #if WITH_EDITOR
4489   Вызывает FModuleManager::Get().LoadModule(TEXT("AudioEditor"))
4491   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) // todo: revist
4492     Вызывает FModuleManager::Get().LoadModule(TEXT("AnimationModifiers"))
```

<a id="sym-1455775"></a>

## FEngineLoop::LoadStartupCoreModules

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 4501 · function

```
bool FEngineLoop::LoadStartupCoreModules()
```

AST с фрагментами · строки 4501–4666

```
4503 Объявляет — FScopedSlowTask SlowTask(100);
4505 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Loading Startup Modules"), STAT_StartupModules, STATGROUP_LoadTime)
4507 Объявляет — bool bSuccess = true;
4510 Вызывает SlowTask.EnterProgressFrame(10)
4512 Вызывает FModuleManager::Get().LoadModule(TEXT("Core"))
4513 Вызывает FModuleManager::Get().LoadModule(TEXT("Networking"))
4517 Ветка препроцессора — #if WITH_LIVE_CODING
4518   Вызывает FModuleManager::Get().LoadModule("LiveCoding")
4521 Вызывает SlowTask.EnterProgressFrame(10)
4522 Вызывает FPlatformApplicationMisc::LoadStartupModules()
4525 Вызывает SlowTask.EnterProgressFrame(10)
4526 Если (FPlatformProcess::SupportsMultithreading())
4528   Вызывает FModuleManager::LoadModuleChecked<IMessagingModule>("Messaging")
4532 Ветка препроцессора — #if !UE_SERVER
4533   Если (!IsRunningDedicatedServer())
4535     Вызывает FModuleManager::LoadModuleChecked<IMRMeshModule>("MRMesh")
4539 Вызывает SlowTask.EnterProgressFrame(10)
4540 Ветка препроцессора — #if WITH_EDITOR
4541   Вызывает FModuleManager::Get().LoadModuleChecked("UnrealEd")
4542   Вызывает FModuleManager::Get().LoadModuleChecked("LandscapeEditorUtilities")
4543   Вызывает FModuleManager::Get().LoadModuleChecked("SubobjectDataInterface")
4547 Вызывает SlowTask.EnterProgressFrame(10)
4548 Если ( !IsRunningDedicatedServer() )
4550   Вызывает FModuleManager::Get().LoadModule("SlateCore")
4551   Вызывает FModuleManager::Get().LoadModule("Slate")
4553   Ветка препроцессора — #if !UE_BUILD_SHIPPING
4555     Вызывает FModuleManager::Get().LoadModule("SlateReflector")
4559 Ветка препроцессора — #if WITH_EDITOR
4560   Вызывает FModuleManager::Get().LoadModule("EditorStyle")
4563   Вызывает FModuleManager::Get().LoadModule("UMG")
4566   Вызывает FModuleManager::Get().LoadModule("ScriptableEditorWidgets")
4567   Ветка препроцессора — #else
4568     Если ( !IsRunningDedicatedServer() )
4571       Вызывает FModuleManager::Get().LoadModule("UMG")
4576 Вызывает SlowTask.EnterProgressFrame(20)
4577 Если (!IsRunningDedicatedServer())
4579   Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
4580     Вызывает FModuleManager::Get().LoadModule("MessageLog")
4582   Ветка препроцессора — #if WITH_EDITOR
4583     Вызывает FModuleManager::Get().LoadModule("CollisionAnalyzer")
4587 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
4588   Вызывает FModuleManager::Get().LoadModule("FunctionalTesting")
4591 Вызывает SlowTask.EnterProgressFrame(30)
4592 Ветка препроцессора — #if (WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)) // todo: revisit
4595   Вызывает FModuleManager::Get().LoadModule(TEXT("BehaviorTreeEditor"))
4598   Вызывает FModuleManager::Get().LoadModule(TEXT("GameplayTasksEditor"))
4601 Ветка препроцессора — #if WITH_EDITOR
4602   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS IAudioEditorModule* AudioEditorModule = &FModuleManager::LoadModuleChecked<IAudioEditorModule>("AudioEditor");
4604   Вызывает AudioEditorModule->RegisterAssetActions()
4605   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
4608 Ветка препроцессора — #if (WITH_EDITOR && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)) // todo: revisit
4610   Вызывает FModuleManager::Get().LoadModule("StringTableEditor")
4612   Если ( !IsRunningDedicatedServer() )
4615     Вызывает FModuleManager::Get().LoadModule(TEXT("VREditor"))
4618   Если (IsRunningCommandlet())
4620     Вызывает FModuleManager::Get().LoadModule(TEXT("Blutility"))
4625 Ветка препроцессора — #if WITH_EDITOR
4626   Если (!IsRunningDedicatedServer())
4628     Вызывает FModuleManager::Get().LoadModule(TEXT("MaterialEditor"))
4632 Ветка препроцессора — #if WITH_ENGINE
4634   Если ( !IsRunningDedicatedServer() )
4636     Вызывает FModuleManager::Get().LoadModule(TEXT("Overlay"))
4639   Вызывает FModuleManager::Get().LoadModule(TEXT("MediaAssets"))
4642 Вызывает FModuleManager::Get().LoadModule(TEXT("ClothingSystemRuntimeNv"))
4643 Ветка препроцессора — #if WITH_EDITOR
4644   Вызывает FModuleManager::Get().LoadModule(TEXT("ClothingSystemEditor"))
4645   Вызывает FModuleManager::Get().LoadModule(TEXT("AnimationDataController"))
4649   Вызывает FModuleManager::Get().LoadModule(TEXT("TimeManagement"))
4653   Вызывает FModuleManager::Get().LoadModule(TEXT("AnimGraph"))
4655   Вызывает FModuleManager::Get().LoadModule(TEXT("WorldBookmark"))
4657   Вызывает FModuleManager::Get().LoadModule(TEXT("WorldPartitionEditor"))
4660 Вызывает FModuleManager::Get().LoadModule(TEXT("PacketHandler"))
4661 Вызывает FModuleManager::Get().LoadModule(TEXT("NetworkReplayStreaming"))
4663 Вызывает FModuleManager::Get().LoadModule(TEXT("MassEntity"))
4665 Возвращает bSuccess
```

<a id="sym-1455776"></a>

## FEngineLoop::LoadStartupModules

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 4669 · function

```
bool FEngineLoop::LoadStartupModules()
```

AST · строки 4669–4695

```
4671 Объявляет — FScopedSlowTask SlowTask(3);
4672 Вызывает LLM_SCOPE_BYNAME(TEXT("Modules"))
4673 Вызывает SlowTask.EnterProgressFrame(1)
4675 Если (!IProjectManager::Get().LoadModulesForProject(ELoadingPhase::PreDefault) || !IPluginManager::Get().LoadModulesForEnabledPlugins(ELoadingPhase::PreDefault))
4677   Возвращает false
4680 Вызывает SlowTask.EnterProgressFrame(1)
4682 Если (!IProjectManager::Get().LoadModulesForProject(ELoadingPhase::Default) || !IPluginManager::Get().LoadModulesForEnabledPlugins(ELoadingPhase::Default))
4684   Возвращает false
4687 Вызывает SlowTask.EnterProgressFrame(1)
4689 Если (!IProjectManager::Get().LoadModulesForProject(ELoadingPhase::PostDefault) || !IPluginManager::Get().LoadModulesForEnabledPlugins(ELoadingPhase::PostDefault))
4691   Возвращает false
4694 Возвращает true
```

<a id="sym-1455777"></a>

## FEngineLoop::InitTime

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 4698 · function

```
void FEngineLoop::InitTime()
```

AST · строки 4698–4737

```
4701 Вызывает FApp::SetCurrentTime(FPlatformTime::Seconds())
4702 Записывает в MaxFrameCounter значение 0
4703 Записывает в MaxTickTime значение 0
4704 Записывает в TotalTickTime значение 0
4705 Записывает в LastFrameCycles значение FPlatformTime::Cycles()
4707 Объявляет — float FloatMaxTickTime = 0;
4708 Ветка препроцессора — #if (!UE_BUILD_SHIPPING || ENABLE_PGO_PROFILE)
4709   Вызывает FParse::Value(FCommandLine::Get(),TEXT("SECONDS="),FloatMaxTickTime)
4710   Записывает в MaxTickTime значение FloatMaxTickTime
4717   Если (FApp::IsBenchmarking())
4719     Если (FParse::Value(FCommandLine::Get(),TEXT("BENCHMARKSECONDS="),FloatMaxTickTime) && FloatMaxTickTime)
4721       Записывает в MaxTickTime значение FloatMaxTickTime
4726   Объявляет — float FixedFPS = 0;
4727   Вызывает FParse::Value(FCommandLine::Get(),TEXT("FPS="),FixedFPS)
4728   Если ( FixedFPS > 0 )
4730     Вызывает FApp::SetFixedDeltaTime(1 / FixedFPS)
4736 Записывает в MaxFrameCounter значение FMath::TruncToInt(MaxTickTime / FApp::GetFixedDeltaTime())
```

<a id="sym-1455778"></a>

## GameLoopIsStarved

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 4741 · function

```
void GameLoopIsStarved()
```

Передаёт управление FlushRenderingCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4741–4744

```
4743 Вызывает FlushRenderingCommands()
```

<a id="sym-1455779"></a>

## FEngineLoop::Init

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 4747 · function

```
int32 FEngineLoop::Init()
```

AST с фрагментами · строки 4747–4976

```
4749 Фрагмент с неоднозначным синтаксисом — ON_SCOPE_EXIT {
4751 Ветка препроцессора — #if TRACK_DISK_UTILIZATION
4752   Вызывает CSV_METADATA(TEXT("BootMBLoaded"), *FString::FromInt(GDiskUtilizationTracker.GetLongTermStats().TotalBytesRead / (1024 * 1024)))
4754 Вызывает FBootProfiling::OnInitComplete()
```

<a id="sym-1455780"></a>

## PipelineStateCache::WaitForAllTasks

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 4983 · prototype

```
void PipelineStateCache::WaitForAllTasks()
```

Комментарий исходника

```
Waits for any pending tasks to complete.
```

<a id="sym-1455781"></a>

## FEngineLoop::Exit

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 4987 · function

```
void FEngineLoop::Exit()
```

AST · строки 4987–5228

```
4989 Вызывает STAT_ADD_CUSTOMMESSAGE_NAME( STAT_NamedMarker, TEXT( "EngineLoop.Exit" ) )
4990 Вызывает SCOPED_NAMED_EVENT_TEXT("FEngineLoop::Exit", FrameColor)
4991 Вызывает TRACE_BOOKMARK(TEXT("EngineLoop.Exit"))
4995 Вызывает FTSTicker::GetCoreTicker().Reset()
4997 Вызывает ClearPendingCleanupObjects()
4999 Записывает в GIsRunning значение 0
5000 Записывает в GLogConsole значение nullptr
5002 Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.RemoveAll(this)
5004 Если (FPreLoadScreenManager::Get())
5007   Если (FPreLoadScreenManager::Get()->HasActivePreLoadScreenType(EPreLoadScreenTypes::EngineLoadingScreen))
5009     Вызывает FPreLoadScreenManager::Get()->SetEngineLoadingComplete(true)
5010     Вызывает FPreLoadScreenManager::Get()->WaitForEngineLoadingScreenToFinish()
5013   Вызывает FPreLoadScreenManager::Destroy()
5017 Ветка препроцессора — #if ENABLE_VISUAL_LOG
5018   Вызывает FVisualLogger::Get().TearDown()
5021 Вызывает FAssetCompilingManager::Get().Shutdown()
5023 Ветка препроцессора — #if WITH_ENGINE
5025   Операция — delete EngineService
5026   Записывает в EngineService значение nullptr
5028   Операция — delete TraceService
5029   Записывает в TraceService значение nullptr
5031   Если (SessionService.IsValid())
5033     Вызывает SessionService->Stop()
5034     Вызывает SessionService.Reset()
5037   Если (GDistanceFieldAsyncQueue)
5039     Операция — delete GDistanceFieldAsyncQueue
5040     Записывает в GDistanceFieldAsyncQueue значение nullptr
5043   Если (GCardRepresentationAsyncQueue)
5045     Операция — delete GCardRepresentationAsyncQueue
5046     Записывает в GCardRepresentationAsyncQueue значение nullptr
5053 Вызывает FlushAsyncLoading()
5055 Если ( GEngine != nullptr )
5057   Ветка препроцессора — #if WITH_EDITOR
5058     Если (GIsEditor)
5060       Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnEditorPreExit", CoreDelegatesColor)
5061       Вызывает FEditorDelegates::OnEditorPreExit.Broadcast()
5065   Вызывает GEngine->PreExit()
5068 Если (GEngine != nullptr)
5070   Вызывает GEngine->ReleaseAudioDeviceManager()
5076 Вызывает FlushAsyncLoading()
5080 Вызывает SetAsyncLoadingAllowed(false)
5084 Если (!IStreamingManager::HasShutdown())
5086   Вызывает UTexture2D::CancelPendingTextureStreaming()
5087   Если (FStreamingManagerCollection* StreamingManager = IStreamingManager::Get_Concurrent())
5089     Вызывает StreamingManager->BlockTillAllRequestsFinished()
5092 Вызывает FAudioDeviceManager::Shutdown()
5095 Вызывает FSlateApplication::Shutdown()
5097 Ветка препроцессора — #if !UE_SERVER
5098   Если ( FEngineFontServices::IsInitialized() )
5100     Вызывает FEngineFontServices::Destroy()
5106 Ветка препроцессора — #if WITH_EDITOR
5109   Вызывает FModuleManager::Get().UnloadModule("AssetTools", true)
5112 Вызывает FModuleManager::Get().UnloadModule("WorldBrowser", true)
5115 Ветка препроцессора — #if WITH_ENGINE
5117   Вызывает ClearMaterialPSORequests()
5121 Вызывает PipelineStateCache::WaitForAllTasks()
5123 Вызывает AppPreExit()
5125 Вызывает TermGamePhys()
5127 Ветка препроцессора — #if WITH_EDITOR
5128   Вызывает IBulkDataRegistry::Shutdown()
5131 Ветка препроцессора — #if WITH_COREUOBJECT
5133   Вызывает IPackageResourceManager::Shutdown()
5135 Вызывает FModuleManager::Get().UnloadModule("AssetRegistry", true)
5138 Вызывает ShutdownRenderingThread()
5141 Вызывает FShaderPipelineCache::Shutdown()
5145 Вызывает ShutdownGlobalShaderMap()
5148 Вызывает FShaderCodeLibrary::Shutdown()
5151 Ветка препроцессора — #if WITH_ENGINE
5152   Вызывает UE::DerivedData::IoStore::TearDownIoDispatcher()
5154 Ветка препроцессора — #if USE_IO_DISPATCHER
5155   Вызывает FIoDispatcher::Shutdown()
5156   Вызывает FModuleManager::Get().UnloadModule("IoStoreOnDemandCore", true)
5157   Ветка препроцессора — #if UE_WITH_IOSTOREONDEMAND
5158     Вызывает FModuleManager::Get().UnloadModule("IoStoreOnDemand", true)
5162 Ветка препроцессора — #if WITH_EDITOR
5165   Вызывает UE::Virtualization::Shutdown()
5168 Ветка препроцессора — #if WITH_ENGINE
5170   Объявляет — IHotReloadInterface* HotReload = IHotReloadInterface::GetPtr();
5171   Если (HotReload != nullptr)
5173     Вызывает HotReload->SaveConfig()
5181 Вызывает SCOPED_BOOT_TIMING("UnloadModulesAtShutdown")
5182 Вызывает FModuleManager::Get().UnloadModulesAtShutdown()
5185 Вызывает IStreamingManager::Shutdown()
5187 Вызывает DestroyMoviePlayer()
5190 Ветка препроцессора — #if STATS
5191   Вызывает FThreadStats::StopThread()
5196 Если (GThreadPool != nullptr)
5198   Вызывает GThreadPool->Destroy()
5201 Ветка препроцессора — #if WITH_EDITOR
5202   Если (GLargeThreadPool != nullptr)
5204     Вызывает GLargeThreadPool->Destroy()
5208 Если (GBackgroundPriorityThreadPool != nullptr)
5210   Вызывает GBackgroundPriorityThreadPool->Destroy()
5213 Вызывает RHIExit()
5215 Вызывает FTaskGraphInterface::Shutdown()
5217 Вызывает FPlatformMisc::ShutdownTaggedStorage()
5219 Ветка препроцессора — #if WITH_EDITOR && PLATFORM_WINDOWS
5220   Вызывает FWindowsPlatformPerfCounters::Shutdown()
5223 Ветка препроцессора — #if WITH_ENGINE && FRAMEPRO_ENABLED
5224   Вызывает FFrameProProfiler::TearDown()
5227 Вызывает UE::Trace::Exit()
```

<a id="sym-1455782"></a>

## FEngineLoop::ProcessLocalPlayerSlateOperations

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5231 · function

```
void FEngineLoop::ProcessLocalPlayerSlateOperations() const
```

AST · строки 5231–5273

```
5233 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
5236 Перебор — for ( const FWorldContext& Context : GEngine->GetWorldContexts() )
5238   Объявляет — UWorld* CurWorld = Context.World();
5239   Если ( CurWorld && CurWorld->IsGameWorld() )
5241     Объявляет — UGameViewportClient* GameViewportClient = CurWorld->GetGameViewport();
5242     Объявляет — TSharedPtr< SViewport > ViewportWidget = GameViewportClient ? GameViewportClient->GetGameViewportWidget() : nullptr;
5244     Если ( ViewportWidget.IsValid() )
5246       Объявляет — FWidgetPath PathToWidget;
5247       Вызывает SlateApp.GeneratePathToWidgetUnchecked(ViewportWidget.ToSharedRef(), PathToWidget)
5249       Если (PathToWidget.IsValid())
5251         Цикл — for (FConstPlayerControllerIterator Iterator = CurWorld->GetPlayerControllerIterator(); Iterator; ++Iterator)
5253           Объявляет — APlayerController* PlayerController = Iterator->Get();
5254           Если (PlayerController)
5256             Если (ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(PlayerController->Player))
5258               Объявляет — TOptional<int32> UserIndex = SlateApp.GetUserIndexForController(LocalPlayer->GetControllerId());
5259               Если (UserIndex.IsSet())
5261                 Объявляет — FReply& TheReply = LocalPlayer->GetSlateOperations();
5262                 Вызывает SlateApp.ProcessExternalReply(PathToWidget, TheReply, UserIndex.GetValue())
5264                 Записывает в TheReply значение FReply::Unhandled()
```

<a id="sym-1455783"></a>

## OnStartupContentMounted

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5276 · function

```
void OnStartupContentMounted(FInstallBundleRequestResultInfo Result,bool bDumpEarlyConfigReads,bool bDumpEarlyPakFileReads,bool bReloadConfig,bool bForceQuitAfterEarlyReads)
```

AST · строки 5276–5285

```
5278 Если (Result.bIsStartup && Result.Result == EInstallBundleResult::OK)
5280   Вызывает DumpEarlyReads(bDumpEarlyConfigReads, bDumpEarlyPakFileReads, bForceQuitAfterEarlyReads)
5281   Вызывает HandleConfigReload(bReloadConfig)
5283   Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.RemoveAll(&GEngineLoop)
```

<a id="sym-1455784"></a>

## DumpEarlyReads

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5288 · function

```
void DumpEarlyReads(bool bDumpEarlyConfigReads,bool bDumpEarlyPakFileReads,bool bForceQuitAfterEarlyReads)
```

AST · строки 5288–5314

```
5290 Если (bDumpEarlyConfigReads)
5292   Вызывает UE::ConfigUtilities::DumpRecordedConfigReadsFromIni()
5293   Вызывает UE::ConfigUtilities::DeleteRecordedConfigReadsFromIni()
5296 Если (bDumpEarlyPakFileReads)
5298   Вызывает DumpRecordedFileReadsFromPaks()
5299   Вызывает DeleteRecordedFileReadsFromPaks()
5302 Если (bForceQuitAfterEarlyReads)
5304   Вызывает GLog->Flush()
5305   Если (GEngine)
5307     Вызывает GEngine->DeferredCommands.Emplace(TEXT("Quit force"))
5309   Иначе
5311     Вызывает FPlatformMisc::RequestExit(true, TEXT("DumpEarlyReads"))
```

<a id="sym-1455785"></a>

## HandleConfigReload

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5316 · function

```
void HandleConfigReload(bool bReloadConfig)
```

AST · строки 5316–5323

```
5318 Если (bReloadConfig)
5320   Вызывает UE::ConfigUtilities::ReapplyRecordedCVarSettingsFromIni()
5321   Вызывает UE::ConfigUtilities::DeleteRecordedCVarSettingsFromIni()
```

<a id="sym-1455786"></a>

## FEngineLoop::ShouldUseIdleMode

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5325 · function

```
bool FEngineLoop::ShouldUseIdleMode() const
```

AST · строки 5325–5359

```
5327 Объявляет — static const auto CVarIdleWhenNotForeground = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("t.IdleWhenNotForeground"));
5328 Объявляет — bool bIdleMode = false;
5331 Если (FApp::IsGame() && FPlatformProperties::SupportsWindowedMode() && CVarIdleWhenNotForeground->GetValueOnGameThread() && !FApp::HasFocus())
5336   Записывает в bIdleMode значение true
5339 Ветка препроцессора — #if BUILD_EMBEDDED_APP
5340   Если (FEmbeddedCommunication::IsAwakeForTicking() == false)
5342     Записывает в bIdleMode значение true
5346 Если (bIdleMode)
5348   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
5350     Если (!Context.World()->AreAlwaysLoadedLevelsLoaded())
5352       Записывает в bIdleMode значение false
5353       Выходит из ближайшего цикла или switch — break;
5358 Возвращает bIdleMode
```

<a id="sym-1455787"></a>

## FScopedSampleMallocChurn::__anon5b36c4481202

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5416 · function

```
FScopedSampleMallocChurn::__anon5b36c4481202(int32 Index)
```

Лямбда AST · строки 5416–5422

```
5415 Захват лямбды — [this]
5417 Если (--CountDown <= 0)
5419   Записывает в CountDown значение CVarLogGameThreadMallocChurn_SampleFrequency.GetValueOnGameThread()
5420   Вызывает CollectSample()
```

<a id="sym-1455788"></a>

## FScopedSampleMallocChurn::FScopedSampleMallocChurn

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5411 · function

```
FScopedSampleMallocChurn::FScopedSampleMallocChurn()
```

AST · строки 5411–5447

```
5412 Инициализирует — : bEnabled(CVarLogGameThreadMallocChurn.GetValueOnGameThread() > 0) , CountDown(CVarLogGameThreadMallocChurn_SampleFrequency.GetValueOnGameThread()) , Hook( [this](int32 Index) { if (--CountDown <= 0) { CountDown = CVarLogGameThreadMallocChurn_SampleFrequency.GetValueOnGameThread(); CollectSample(); } } )
5425 Если (bEnabled)
5427   Вызывает check(IsInGameThread())
5428   Вызывает check(!GGameThreadMallocHook)
5429   Если (!DumpFrame)
5431     Записывает в DumpFrame значение GFrameCounter + CVarLogGameThreadMallocChurn_PrintFrequency.GetValueOnGameThread()
5432     Вызывает GGameThreadMallocChurnTracker.ResetTracking()
5434   Вызывает GGameThreadMallocChurnTracker.ToggleTracking(true, true)
5435   Записывает в GGameThreadMallocHook значение &Hook
5437 Иначе
5439   Вызывает check(IsInGameThread())
5440   Вызывает GGameThreadMallocChurnTracker.ToggleTracking(false, true)
5441   Если (DumpFrame)
5443     Записывает в DumpFrame значение 0
5444     Вызывает GGameThreadMallocChurnTracker.ResetTracking()
```

<a id="sym-1455789"></a>

## FScopedSampleMallocChurn::~FScopedSampleMallocChurn

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5448 · function

```
FScopedSampleMallocChurn::~FScopedSampleMallocChurn()
```

AST · строки 5448–5462

```
5450 Если (bEnabled)
5452   Вызывает check(IsInGameThread())
5453   Вызывает check(GGameThreadMallocHook == &Hook)
5454   Записывает в GGameThreadMallocHook значение nullptr
5455   Вызывает GGameThreadMallocChurnTracker.ToggleTracking(false, true)
5456   Вызывает check(DumpFrame)
5457   Если (GFrameCounter > DumpFrame)
5459     Вызывает PrintResultsAndReset()
```

<a id="sym-1455790"></a>

## FScopedSampleMallocChurn::CollectSample

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5464 · function

```
void FScopedSampleMallocChurn::CollectSample()
```

AST · строки 5464–5468

```
5466 Вызывает check(IsInGameThread())
5467 Вызывает GGameThreadMallocChurnTracker.CaptureStackTrace(CVarLogGameThreadMallocChurn_StackIgnore.GetValueOnGameThread(), nullptr, CVarLogGameThreadMallocChurn_StackLen.GetValueOnGameThread(), CVarLogGameThreadMallocChurn_RemoveAliases.GetValueOnGameThread() > 0)
```

<a id="sym-1455791"></a>

## FScopedSampleMallocChurn::PrintResultsAndReset

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5469 · function

```
void FScopedSampleMallocChurn::PrintResultsAndReset()
```

AST · строки 5469–5476

```
5471 Записывает в DumpFrame значение GFrameCounter + CVarLogGameThreadMallocChurn_PrintFrequency.GetValueOnGameThread()
5472 Объявляет — FOutputDeviceRedirector* Log = FOutputDeviceRedirector::Get();
5473 Объявляет — float SampleAndFrameCorrection = float(CVarLogGameThreadMallocChurn_SampleFrequency.GetValueOnGameThread()) / float(CVarLogGameThreadMallocChurn_PrintFrequency.GetValueOnGameThread());
5474 Вызывает GGameThreadMallocChurnTracker.DumpStackTraces(CVarLogGameThreadMallocChurn_Threshhold.GetValueOnGameThread(), *Log, SampleAndFrameCorrection)
5475 Вызывает GGameThreadMallocChurnTracker.ResetTracking()
```

<a id="sym-1455792"></a>

## BeginFrameRenderThread

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5487 · function

```
void BeginFrameRenderThread(FRHICommandListImmediate & RHICmdList,uint64 CurrentFrameCounter)
```

AST с фрагментами · строки 5487–5534

```
5489 Если ( !FApp::CanEverRender() )
5491   Операция — GFrameNumberRenderThread++
5492   Завершает вызов без значения
5495 Вызывает TRACE_BEGIN_FRAME(TraceFrameType_Rendering)
5496 Операция — GFrameNumberRenderThread++
5498 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
5499   Ветка препроцессора — #if CSV_PROFILER
5500     Если (FCsvProfiler::Get()->IsCapturing_Renderthread())
5502       Вызывает GRHIFrameBreadcrumb.Emplace(RHICmdList, RHI_BREADCRUMB_DESC_FORWARD_VALUES(TEXT("Frame"), TEXT("Frame %d (CsvFrame %d)"), RHI_GPU_STAT_ARGS_NONE)( RHI_BREADCRUMB_FIELD("Frame Number", CurrentFrameCounter) , RHI_BREADCRUMB_FIELD("Csv Frame Number", FCsvProfiler::Get()->GetCaptureFrameNumberRT()) ))
5507     Фрагмент с неоднозначным синтаксисом — else
5510   Вызывает GRHIFrameBreadcrumb.Emplace(RHICmdList, RHI_BREADCRUMB_DESC_FORWARD_VALUES(TEXT("Frame"), TEXT("Frame %d"), RHI_GPU_STAT_ARGS_NONE)( RHI_BREADCRUMB_FIELD("Frame Number", CurrentFrameCounter) ))
5517 Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnBeginFrameRT", CoreDelegatesColor)
5518 Вызывает FCoreDelegates::OnBeginFrameRT.Broadcast()
5521 Вызывает RHICmdList.EnqueueLambda([CurrentFrameCounter](FRHICommandListImmediate& InRHICmdList) { UEngine::SetRenderSubmitLatencyMarkerStart(CurrentFrameCounter); })
5526 Ветка препроцессора — #if CSV_PROFILER_STATS
5527   Вызывает FCsvProfiler::BeginExclusiveStat("RenderThreadOther")
5530 Вызывает GVisualizeTexture.BeginFrameRenderThread()
5533 Вызывает UE::Stats::FThreadIdleStats::EndCriticalPath()
```

<a id="sym-1455793"></a>

## BeginFrameRenderThread::__anon5b36c4481302

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5522 · function

```
BeginFrameRenderThread::__anon5b36c4481302(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 5522–5524

```
5521 Захват лямбды — [CurrentFrameCounter]
5523 Вызывает UEngine::SetRenderSubmitLatencyMarkerStart(CurrentFrameCounter)
```

<a id="sym-1455794"></a>

## EndFrameRenderThread

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5537 · function

```
void EndFrameRenderThread(FRHICommandListImmediate & RHICmdList,uint64 CurrentFrameCounter)
```

AST · строки 5537–5569

```
5539 Если ( !FApp::CanEverRender() )
5541   Вызывает RHICmdList.EndFrame()
5542   Завершает вызов без значения
5545 Ветка препроцессора — #if CSV_PROFILER_STATS
5546   Вызывает FCsvProfiler::EndExclusiveStat("RenderThreadOther")
5549 Вызывает RHICmdList.EnqueueLambda([CurrentFrameCounter](FRHICommandListImmediate& InRHICmdList) { UEngine::SetRenderSubmitLatencyMarkerEnd(CurrentFrameCounter); })
5555 Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnEndFrameRT", CoreDelegatesColor)
5556 Вызывает FCoreDelegates::OnEndFrameRT.Broadcast()
5559 Вызывает GVisualizeTexture.EndFrameRenderThread()
5561 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
5562   Вызывает GRHIFrameBreadcrumb->End(RHICmdList)
5563   Вызывает GRHIFrameBreadcrumb.Reset()
5566 Вызывает RHICmdList.EndFrame()
5568 Вызывает TRACE_END_FRAME(TraceFrameType_Rendering)
```

<a id="sym-1455795"></a>

## EndFrameRenderThread::__anon5b36c4481402

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5550 · function

```
EndFrameRenderThread::__anon5b36c4481402(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 5550–5552

```
5549 Захват лямбды — [CurrentFrameCounter]
5551 Вызывает UEngine::SetRenderSubmitLatencyMarkerEnd(CurrentFrameCounter)
```

<a id="sym-1455796"></a>

## FEngineLoop::Tick

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5575 · function

```
void FEngineLoop::Tick()
```

AST с фрагментами · строки 5575–6197

```
5577 Вызывает SCOPED_NAMED_EVENT_TEXT("FEngineLoop::Tick", FrameColor)
5578 Вызывает SCOPE_STALL_COUNTER(FEngineLoop::Tick, 2.0)
5580 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST && MALLOC_GT_HOOKS
5581   Объявляет — FScopedSampleMallocChurn ChurnTracker;
5584 Вызывает LLM(FLowLevelMemTracker::Get().UpdateStatsPerFrame())
5586 Вызывает LLM_SCOPE(ELLMTag::EngineMisc)
5588 Вызывает BeginExitIfRequested()
5589 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5590   Если (GScopedTestExit.IsValid() && GScopedTestExit->RequestExit())
5592     Вызывает UE_LOGF(LogExit, Display, "**** TestExit: %ls ****", *GScopedTestExit->RequestExitPhrase())
5593     Вызывает FPlatformMisc::RequestExit(true, TEXT("FEngineLoop::Tick.GScopedTestExit"))
5598 Вызывает SCOPED_NAMED_EVENT(FEngineLoop_HeartBeat, SystemColor)
5600 Вызывает FThreadHeartBeat::Get().HeartBeat()
5602 Вызывает FGameThreadHitchHeartBeat::Get().FrameStart()
5606 Вызывает LatchRenderThreadConfiguration()
5609 Если (!GUseThreadedRendering)
5611   Вызывает SCOPED_NAMED_EVENT(Tick_RenderingTickables, SystemColor)
5612   Вызывает TickRenderingTickables(FRHICommandListImmediate::Get())
5616 Вызывает FMoviePlayerProxy::BlockingForceFinished()
5617 Вызывает ensure(!IsMoviePlayerEnabled() || (GetMoviePlayer()->IsLoadingFinished() && !GetMoviePlayer()->IsMovieCurrentlyPlaying()))
5620 Ветка препроцессора — #if UE_EXTERNAL_PROFILING_ENABLED
5621   Объявляет — FExternalProfiler* ActiveProfiler = FActiveExternalProfilerBase::GetActiveProfiler();
5622   Если (ActiveProfiler)
5624     Вызывает ActiveProfiler->FrameSync()
5628 Вызывает FPlatformMisc::BeginNamedEventFrame()
5630 Объявляет — uint64 CurrentFrameCounter = GFrameCounter;
5632 Ветка препроцессора — #if ENABLE_NAMED_EVENTS
5633   Объявляет — bool bTraceCpuChannelEnabled = false;
5634   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
5635     Записывает в bTraceCpuChannelEnabled значение UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel)
5636     Объявляет — static FAutoNamedEventsToggler TraceNamedEventsToggler;
5637     Вызывает TraceNamedEventsToggler.Update(bTraceCpuChannelEnabled && UE::Trace::IsTracing())
5641   Объявляет — TCHAR IndexedFrameString[32] = { 0 };
5642   Объявляет — const TCHAR* FrameStringPrefix = bTraceCpuChannelEnabled ? TEXT(" ") : TEXT("Frame ");
5643   Ветка препроцессора — #if CSV_PROFILER
5644     Если (FCsvProfiler::Get()->IsCapturing())
5646       Вызывает FCString::Snprintf(IndexedFrameString, 32, TEXT("Csv%s%d"), FrameStringPrefix, FCsvProfiler::Get()->GetCaptureFrameNumber())
5648     Фрагмент с неоднозначным синтаксисом — else
5651   Вызывает FCString::Snprintf(IndexedFrameString, 32, TEXT("%s%d"), FrameStringPrefix, CurrentFrameCounter)
5653   Объявляет — const TCHAR* FrameString = IndexedFrameString;
5654   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
5655     Операция — UE_TRACE_LOG_SCOPED_T(Cpu, Frame, CpuChannel) << Frame.Name(FrameString)
5659   Ветка препроцессора — #if PLATFORM_LIMIT_PROFILER_UNIQUE_NAMED_EVENTS
5660     Записывает в FrameString значение TEXT("FEngineLoop")
5662   Вызывает SCOPED_NAMED_EVENT_TCHAR_CONDITIONAL(FrameString, FrameColor, !bTraceCpuChannelEnabled)
5667 Вызывает SCOPED_NAMED_EVENT(FEngineLoop_CallAllConsoleVariableSinks, SystemColor)
5668 Вызывает IConsoleManager::Get().CallAllConsoleVariableSinks()
5671 Вызывает TRACE_BEGIN_FRAME(TraceFrameType_Game)
5674 Вызывает SCOPE_CYCLE_COUNTER(STAT_FrameTime)
5676 Ветка препроцессора — #if WITH_ENGINE && CSV_PROFILER
5677   Вызывает UpdateCoreCsvStats_BeginFrame()
5681 Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnBeginFrame", CoreDelegatesColor)
5682 Вызывает FCoreDelegates::OnBeginFrame.Broadcast()
5687 Вызывает SCOPED_NAMED_EVENT(FEngineLoop_FlushThreadedLogs, SystemColor)
5688 Вызывает GLog->FlushThreadedLogs(EOutputDeviceRedirectorFlushOptions::Async)
5692 Если ((FApp::IsBenchmarking() && MaxFrameCounter && (GFrameCounter > MaxFrameCounter)) || (MaxTickTime && (TotalTickTime > MaxTickTime)))
5695   Вызывает FPlatformMisc::RequestExit(false, TEXT("FEngineLoop::Tick.Benchmarking"))
5700 Вызывает SCOPED_NAMED_EVENT(FEngineLoop_UpdateTimeAndHandleMaxTickRate, SystemColor)
5701 Вызывает GEngine->UpdateTimeAndHandleMaxTickRate()
5702 Вызывает GEngine->SetSimulationLatencyMarkerStart(CurrentFrameCounter)
5703 Ветка препроцессора — #if WITH_ENGINE && CSV_PROFILER
5704   Вызывает FCsvProfiler::Get()->UpdateFrameTime()
5710 Вызывает SCOPED_NAMED_EVENT(Render_BeginFrame, SystemColor)
5712 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
5714   Вызывает ENQUEUE_RENDER_COMMAND_NOMARKER(BeginFrame)([CurrentFrameCounter](FRHICommandListImmediate& RHICmdList) { BeginFrameRenderThread(RHICmdList, CurrentFrameCounter); })
5718   Ветка препроцессора — #else // WITH_RHI_BREADCRUMBS
5719     Вызывает ENQUEUE_RENDER_COMMAND(BeginFrame)([CurrentFrameCounter](FRHICommandListImmediate& RHICmdList) { BeginFrameRenderThread(RHICmdList, CurrentFrameCounter); })
5725 Перебор — for (FSceneInterface* Scene : GetRendererModule().GetAllocatedScenes())
5727   Вызывает ENQUEUE_RENDER_COMMAND(FScene_StartFrame)([Scene](FRHICommandListImmediate& RHICmdList) { Scene->StartFrame(); })
5733 Вызывает UE::RenderCommandPipe::StartRecording()
5735 Ветка препроцессора — #if !UE_SERVER && WITH_ENGINE
5736   Если (!GIsEditor && GEngine->GameViewport && GEngine->GameViewport->GetWorld() && GEngine->GameViewport->GetWorld()->IsCameraMoveable())
5739     Вызывает GEngine->EmitDynamicResolutionEvent(EDynamicResolutionStateEvent::BeginFrame)
5746 Вызывает SCOPED_NAMED_EVENT(Tick_PerformanceMonitoring, SystemColor)
5747 Вызывает GEngine->TickPerformanceMonitoring( FApp::GetDeltaTime() )
5749 Объявляет — extern COREUOBJECT_API void ResetAsyncLoadingStats();
5750 Вызывает ResetAsyncLoadingStats()
5753 Ветка препроцессора — #if UPDATE_MALLOC_STATS
5756   Вызывает SCOPED_NAMED_EVENT(Malloc_UpdateStats, SystemColor)
5757   Вызывает UE::Private::GMalloc->UpdateStats()
5762 Вызывает UE::Stats::FStats::AdvanceFrame( false, UE::Stats::FStats::FOnAdvanceRenderingThreadStats::CreateStatic( &AdvanceRenderingThreadStatsGT ) )
5765 Вызывает SCOPE_CYCLE_COUNTER( STAT_FrameTime )
5768 Вызывает CalculateFPSTimings()
5771 Вызывает ENQUEUE_RENDER_COMMAND(ResetDeferredUpdates)( [](FRHICommandListImmediate& RHICmdList) { FDeferredUpdateResource::ResetNeedsUpdate(); })
5779 Если (!GUELibraryOverrideSettings.bIsEmbedded)
5781   Вызывает GEngine->SetInputSampleLatencyMarker(CurrentFrameCounter)
5783   Вызывает SCOPED_NAMED_EVENT(FEngineLoop_PumpMessages, SystemColor)
5784   Вызывает FPlatformApplicationMisc::PumpMessages(true)
5787 Объявляет — bool bIdleMode;
5789 Вызывает SCOPED_NAMED_EVENT(FEngineLoop_Idle, SystemColor)
5792 Записывает в bIdleMode значение ShouldUseIdleMode()
5793 Если (bIdleMode)
5796   Вызывает FPlatformProcess::Sleep(.1f)
5802 Объявляет — extern ENGINE_API float GNewWorldToMetersScale;
5803 Если ( GNewWorldToMetersScale != 0.0f )
5805   Ветка препроцессора — #if WITH_ENGINE
5806     Объявляет — UWorld* WorldToScale = GWorld;
5808     Ветка препроцессора — #if WITH_EDITOR
5809       Если ( GIsEditor && GEditor->PlayWorld != nullptr && GEditor->bIsSimulatingInEditor )
5811         Записывает в WorldToScale значение GEditor->PlayWorld
5815     Если ( WorldToScale != nullptr )
5817       Если ( GNewWorldToMetersScale != WorldToScale->GetWorldSettings()->WorldToMeters )
5819         Записывает в WorldToScale->GetWorldSettings()->WorldToMeters значение GNewWorldToMetersScale
5823     Записывает в GNewWorldToMetersScale значение 0.0f
5824     Фрагмент с неоднозначным синтаксисом — }
5828   Вызывает FPlatformFileManager::Get().TickActivePlatformFile()
5832   Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnSamplingInput", CoreDelegatesColor)
5833   Вызывает FCoreDelegates::OnSamplingInput.Broadcast()
5837   Если (FSlateApplication::IsInitialized() && !bIdleMode)
5839     Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(Input)
5840     Вызывает SCOPE_TIME_GUARD(TEXT("SlateInput"))
5841     Вызывает SCOPED_NAMED_EVENT(Tick_SlateInput, SystemColor)
5842     Вызывает LLM_SCOPE(ELLMTag::UI)
5844     Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
5846     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PollGameDeviceState)
5847     Вызывает SlateApp.PollGameDeviceState()
5851     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FinishedInputThisFrame)
5852     Вызывает SlateApp.FinishedInputThisFrame()
5857   Вызывает SCOPED_NAMED_EVENT(Tick_Engine, SystemColor)
5859   Вызывает GEngine->Tick(FApp::GetDeltaTime(), bIdleMode)
5866   Если (FPreLoadScreenManager::Get())
5868     Если (FPreLoadScreenManager::Get()->HasRegisteredPreLoadScreenType(EPreLoadScreenTypes::EngineLoadingScreen))
5871       Если (FPreLoadScreenManager::Get()->HasActivePreLoadScreenType(EPreLoadScreenTypes::EngineLoadingScreen))
5873         Вызывает FPreLoadScreenManager::Get()->WaitForEngineLoadingScreenToFinish()
5877       Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
5878       Если (GameEngine)
5880         Вызывает GameEngine->SwitchGameWindowToUseGameViewport()
5884     Ветка препроцессора — #if !UE_SERVER
5886       Если (IsMoviePlayerEnabled() && !GetMoviePlayer()->IsMovieCurrentlyPlaying())
5889         Если (FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer())
5891           Вызывает GetMoviePlayer()->Initialize(*Renderer, FPreLoadScreenManager::Get()->GetRenderWindow())
5897     Вызывает FPreLoadScreenManager::Destroy()
5899   Иначе
5899     Если (IsMoviePlayerEnabled())
5901       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitForMovieToFinish)
5902       Вызывает GetMoviePlayer()->WaitForMovieToFinish(true)
5906   Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks(true)
5908   Вызывает FMoviePlayerProxy::BlockingForceFinished()
5911   Если (FSlateApplication::IsInitialized() && !bIdleMode)
5914     Вызывает SCOPED_NAMED_EVENT(ProcessLocalPlayerSlateOperations, SystemColor)
5915     Вызывает check(!IsRunningDedicatedServer())
5918     Вызывает ProcessLocalPlayerSlateOperations()
5921     Вызывает FSlateApplication::Get().Tick(ESlateTickType::PlatformAndInput)
5924   Ветка препроцессора — #if WITH_ENGINE
5926     Объявляет — FGraphEventRef ConcurrentTask;
5927     Объявляет — FEvent* ConcurrentTaskCompleteEvent = nullptr;
5928     Объявляет — const bool bDoConcurrentSlateTick = GEngine->ShouldDoAsyncEndOfFrameTasks();
5930     Объявляет — const UGameViewportClient* const GameViewport = GEngine->GameViewport;
5931     Объявляет — const UWorld* const GameViewportWorld = GameViewport ? GameViewport->GetWorld() : nullptr;
5932     Объявляет — UDemoNetDriver* const CurrentDemoNetDriver = GameViewportWorld ? GameViewportWorld->GetDemoNetDriver() : nullptr;
5934     Объявляет — const bool bValidateReplicatedProperties = CurrentDemoNetDriver && CVarDoAsyncEndOfFrameTasksValidateReplicatedProperties.GetValueOnGameThread() != 0;
5936     Если (bDoConcurrentSlateTick)
5938       Объявляет — const float DeltaSeconds = FApp::GetDeltaTime();
5940       Если (CurrentDemoNetDriver && CurrentDemoNetDriver->ShouldTickFlushAsyncEndOfFrame())
5942         Записывает в ConcurrentTaskCompleteEvent значение FPlatformProcess::GetSynchEventFromPool()
5943         Вызывает check(ConcurrentTaskCompleteEvent)
5945         Записывает в ConcurrentTask значение TGraphTask<FExecuteConcurrentWithSlateTickTask>::CreateTask(nullptr, ENamedThreads::GameThread).ConstructAndDispatchWhenReady( [CurrentDemoNetDriver, DeltaSeconds]() { if (CVarDoAsyncEndOfFrameTasksRandomize.GetValueOnAnyThread(true) > 0) { FPlatformProcess::Sleep(FMath::RandRange(0.0f, .003f)); // this shakes up the threading to find race conditions } if (CurrentDemoNetDriver != nullptr) { CurrentDemoNetDriver->TickFlushAsyncEndOfFrame(DeltaSeconds); } }, ConcurrentTaskCompleteEvent)
5959         Вызывает check(ConcurrentTask.IsValid())
5962         Если (bValidateReplicatedProperties)
5964           Вызывает CSV_SCOPED_SET_WAIT_STAT(ConcurrentWithSlate)
5966           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConcurrentWithSlateTickTasks_Wait)
5967           Вызывает check(ConcurrentTaskCompleteEvent)
5968           Вызывает ConcurrentTaskCompleteEvent->Wait()
5969           Вызывает FPlatformProcess::ReturnSynchEventToPool(ConcurrentTaskCompleteEvent)
5970           Записывает в ConcurrentTaskCompleteEvent значение nullptr
5971           Записывает в ConcurrentTask значение nullptr
5977     Объявляет — FDemoSavedPropertyState PreSlateObjectStates;
5978     Если (bValidateReplicatedProperties)
5980       Записывает в PreSlateObjectStates значение CurrentDemoNetDriver->SavePropertyState()
5986   Если (FSlateApplication::IsInitialized() && !bIdleMode)
5988     Объявляет — const bool bRenderingSuspended = GEngine->IsRenderingSuspended();
5990     Вызывает FMoviePlayerProxy::SetIsSlateThreadAllowed(false)
5991     Вызывает FSlateApplication::Get().Tick(bRenderingSuspended ? ESlateTickType::Time : ESlateTickType::TimeAndWidgets)
5992     Вызывает FMoviePlayerProxy::SetIsSlateThreadAllowed(true)
5995   Ветка препроцессора — #if WITH_ENGINE
5996     Если (bValidateReplicatedProperties)
5998       Объявляет — const bool bReplicatedPropertiesDifferent = CurrentDemoNetDriver->ComparePropertyState(PreSlateObjectStates);
5999       Если (bReplicatedPropertiesDifferent)
6001         Вызывает UE_LOGF(LogInit, Log, "Replicated properties changed during Slate tick!")
6005     Если (ConcurrentTask.GetReference())
6007       Вызывает CSV_SCOPED_SET_WAIT_STAT(ConcurrentWithSlate)
6009       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConcurrentWithSlateTickTasks_Wait)
6010       Вызывает check(ConcurrentTaskCompleteEvent)
6011       Вызывает ConcurrentTaskCompleteEvent->Wait()
6012       Вызывает FPlatformProcess::ReturnSynchEventToPool(ConcurrentTaskCompleteEvent)
6013       Записывает в ConcurrentTaskCompleteEvent значение nullptr
6014       Записывает в ConcurrentTask значение nullptr
6018   Ветка препроцессора — #if STATS
6020     Объявляет — extern CORE_API void ClearPendingStatGroups();
6021     Вызывает ClearPendingStatGroups()
6024   Ветка препроцессора — #if WITH_EDITOR && !UE_BUILD_SHIPPING
6027     Вызывает SCOPED_NAMED_EVENT(Tick_AutomationController, SystemColor)
6028     Объявляет — static FName AutomationController("AutomationController");
6029     Если (FModuleManager::Get().IsModuleLoaded(AutomationController))
6031       Вызывает FModuleManager::GetModuleChecked<IAutomationControllerModule>(AutomationController).Tick()
6036   Ветка препроцессора — #if WITH_ENGINE && WITH_AUTOMATION_WORKER
6039     Вызывает SCOPED_NAMED_EVENT(Tick_AutomationWorker, SystemColor)
6040     Объявляет — static const FName AutomationWorkerModuleName = "AutomationWorker";
6041     Если (FModuleManager::Get().IsModuleLoaded(AutomationWorkerModuleName))
6043       Вызывает FModuleManager::GetModuleChecked<IAutomationWorkerModule>(AutomationWorkerModuleName).Tick()
6049   Вызывает SCOPED_NAMED_EVENT(Render_UpdateFrame, SystemColor)
6051   Вызывает UE::RenderCommandPipe::StopRecording()
6053   Перебор — for (FSceneInterface* Scene : GetRendererModule().GetAllocatedScenes())
6055     Вызывает ENQUEUE_RENDER_COMMAND(FScene_EndFrame)([Scene](FRHICommandListImmediate& RHICmdList) { Scene->EndFrame(RHICmdList); })
6063   Вызывает SCOPE_CYCLE_COUNTER(STAT_RHITickTime)
6064   Вызывает RHITick( FApp::GetDeltaTime() )
6070   Вызывает GEngine->SetSimulationLatencyMarkerEnd(CurrentFrameCounter)
6073   Если (GFrameCounter > 5)
6075     Обновляет TotalTickTime операцией += с FApp::GetDeltaTime()
6079   Объявляет — FPendingCleanupObjects* PreviousPendingCleanupObjects = PendingCleanupObjects;
6080   Записывает в PendingCleanupObjects значение GetPendingCleanupObjects()
6084   Вызывает FFrameEndSync::Sync(FFrameEndSync::EFlushMode::EndFrame)
6088   Вызывает SCOPE_CYCLE_COUNTER(STAT_DeferredTickTime)
6089   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(DeferredTickTime)
6093   Вызывает SCOPED_NAMED_EVENT(DeletePendingCleanupObjects, SystemColor)
6095   Операция — delete PreviousPendingCleanupObjects
6096   Ветка препроцессора — #if WITH_COREUOBJECT
6097     Вызывает DeleteLoaders()
6102   Вызывает SCOPED_NAMED_EVENT(Tick_Core, SystemColor)
6103   Вызывает FTSTicker::GetCoreTicker().Tick(FApp::GetDeltaTime())
6104   Вызывает FThreadManager::Get().Tick()
6108   Вызывает SCOPED_NAMED_EVENT(Tick_DeferredCommands, SystemColor)
6109   Вызывает GEngine->TickDeferredCommands()
6112   Вызывает FMoviePlayerProxy::BlockingForceFinished()
6114   Ветка препроцессора — #if !UE_SERVER
6116     Объявляет — static const FName MediaModuleName("Media");
6117     Объявляет — IMediaModule* MediaModule = FModuleManager::LoadModulePtr<IMediaModule>(MediaModuleName);
6118     Если (MediaModule != nullptr)
6120       Вызывает SCOPED_NAMED_EVENT(Tick_PostRender, SystemColor)
6121       Вызывает MediaModule->TickPostRender()
6126   Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnEndFrame", CoreDelegatesColor)
6127   Вызывает FCoreDelegates::OnEndFrame.Broadcast()
6131   Операция — GFrameCounter++
6133   Вызывает ENQUEUE_RENDER_COMMAND(FrameCounter)( [CurrentFrameCounter = GFrameCounter](FRHICommandListImmediate& RHICmdList) { GFrameCounterRenderThread = CurrentFrameCounter; })
6139   Ветка препроцессора — #if WITH_ENGINE && CSV_PROFILER
6144     Вызывает UpdateCoreCsvStats_EndFrame()
6148   Вызывает SCOPED_NAMED_EVENT(Render_EndFrame, SystemColor)
6151   Ветка препроцессора — #if WITH_ENGINE && WITH_DUMPGPU
6152     Вызывает UE::RenderCore::DumpGPU::TickEndFrame()
6155   Ветка препроцессора — #if !UE_SERVER && WITH_ENGINE
6158     Вызывает GEngine->EmitDynamicResolutionEvent(EDynamicResolutionStateEvent::EndFrame)
6163   Вызывает ENQUEUE_RENDER_COMMAND(EndFrame)( [CurrentFrameCounter](FRHICommandListImmediate& RHICmdList) { EndFrameRenderThread(RHICmdList, CurrentFrameCounter); })
6171   Объявляет — const FCPUTime CPUTime = FPlatformTime::GetCPUTime();
6172   Вызывает SET_FLOAT_STAT( STAT_CPUTimePct, CPUTime.CPUTimePct )
6173   Вызывает SET_FLOAT_STAT( STAT_CPUTimePctRelative, CPUTime.CPUTimePctRelative )
6176   Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
6177     Вызывает SET_DWORD_STAT(STAT_Hash_NumObjects, GUObjectArray.GetObjectArrayNumMinusAvailable())
6181 Вызывает TRACE_END_FRAME(TraceFrameType_Game)
6183 Ветка препроцессора — #if BUILD_EMBEDDED_APP
6184   Объявляет — static double LastSleepTime = FPlatformTime::Seconds();
6185   Объявляет — double TimeNow = FPlatformTime::Seconds();
6186   Если (LastSleepTime > 0 && TimeNow - LastSleepTime >= CVarSecondsBeforeEmbeddedAppSleeps.GetValueOnAnyThread())
6188     Записывает в LastSleepTime значение 0
6189     Вызывает FEmbeddedCommunication::AllowSleep(TEXT("FirstTicks"))
6193 Ветка препроцессора — #if PLATFORM_MAC
6195   Вызывает FMacPlatformApplicationMisc::ProcessAsyncTasks()
```

<a id="sym-1455797"></a>

## FEngineLoop::Tick::__anon5b36c4481502

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5715 · function

```
FEngineLoop::Tick::__anon5b36c4481502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 5715–5717

```
5714 Захват лямбды — [CurrentFrameCounter]
5716 Вызывает BeginFrameRenderThread(RHICmdList, CurrentFrameCounter)
```

<a id="sym-1455798"></a>

## FEngineLoop::Tick::__anon5b36c4481602

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5720 · function

```
FEngineLoop::Tick::__anon5b36c4481602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 5720–5722

```
5719 Захват лямбды — [CurrentFrameCounter]
5721 Вызывает BeginFrameRenderThread(RHICmdList, CurrentFrameCounter)
```

<a id="sym-1455799"></a>

## FEngineLoop::Tick::__anon5b36c4481702

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5728 · function

```
FEngineLoop::Tick::__anon5b36c4481702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 5728–5730

```
5727 Захват лямбды — [Scene]
5729 Вызывает Scene->StartFrame()
```

<a id="sym-1455800"></a>

## FEngineLoop::Tick::__anon5b36c4481802

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5773 · function

```
FEngineLoop::Tick::__anon5b36c4481802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 5773–5775

```
5772 Захват лямбды — []
5774 Вызывает FDeferredUpdateResource::ResetNeedsUpdate()
```

<a id="sym-1455801"></a>

## FEngineLoop::Tick::__anon5b36c4481902

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 5947 · function

```
FEngineLoop::Tick::__anon5b36c4481902()
```

Лямбда AST · строки 5947–5957

```
5946 Захват лямбды — [CurrentDemoNetDriver, DeltaSeconds]
5948 Если (CVarDoAsyncEndOfFrameTasksRandomize.GetValueOnAnyThread(true) > 0)
5950   Вызывает FPlatformProcess::Sleep(FMath::RandRange(0.0f, .003f))
5953 Если (CurrentDemoNetDriver != nullptr)
5955   Вызывает CurrentDemoNetDriver->TickFlushAsyncEndOfFrame(DeltaSeconds)
```

<a id="sym-1455802"></a>

## FEngineLoop::Tick::__anon5b36c4481a02

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6056 · function

```
FEngineLoop::Tick::__anon5b36c4481a02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 6056–6058

```
6055 Захват лямбды — [Scene]
6057 Вызывает Scene->EndFrame(RHICmdList)
```

<a id="sym-1455803"></a>

## FEngineLoop::Tick::__anon5b36c4481b02

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6135 · function

```
FEngineLoop::Tick::__anon5b36c4481b02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 6135–6137

```
6134 Захват лямбды — [CurrentFrameCounter = GFrameCounter]
6136 Записывает в GFrameCounterRenderThread значение CurrentFrameCounter
```

<a id="sym-1455804"></a>

## FEngineLoop::Tick::__anon5b36c4481c02

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6165 · function

```
FEngineLoop::Tick::__anon5b36c4481c02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 6165–6167

```
6164 Захват лямбды — [CurrentFrameCounter]
6166 Вызывает EndFrameRenderThread(RHICmdList, CurrentFrameCounter)
```

<a id="sym-1455805"></a>

## FEngineLoop::ClearPendingCleanupObjects

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6200 · function

```
void FEngineLoop::ClearPendingCleanupObjects()
```

AST · строки 6200–6205

```
6202 Вызывает FlushRenderingCommands()
6203 Операция — delete PendingCleanupObjects
6204 Записывает в PendingCleanupObjects значение nullptr
```

<a id="sym-1455806"></a>

## CVarLogSinkFunction

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6232 · function

```
void CVarLogSinkFunction()
```

AST · строки 6232–6258

```
6236 Объявляет — ELogTimes::Type OldGPrintLogTimes = GPrintLogTimes;
6238 Объявляет — int32 LogTimestampValue = CVarLogTimestamp.GetValueOnGameThread();
6241 Выбор ветви — switch(LogTimestampValue)
6243   Ветка default
6244   Ветка 0
6244     Записывает в GPrintLogTimes значение ELogTimes::None
6244     Выходит из ближайшего цикла или switch — break;
6245   Ветка 1
6245     Записывает в GPrintLogTimes значение ELogTimes::UTC
6245     Выходит из ближайшего цикла или switch — break;
6246   Ветка 2
6246     Записывает в GPrintLogTimes значение ELogTimes::SinceGStartTime
6246     Выходит из ближайшего цикла или switch — break;
6247   Ветка 3
6247     Записывает в GPrintLogTimes значение ELogTimes::Local
6247     Выходит из ближайшего цикла или switch — break;
6248   Ветка 4
6248     Записывает в GPrintLogTimes значение ELogTimes::Timecode
6248     Выходит из ближайшего цикла или switch — break;
6253 Объявляет — int32 LogCategoryValue = CVarLogCategory.GetValueOnGameThread();
6256 Записывает в GPrintLogCategory значение LogCategoryValue != 0
```

<a id="sym-1455807"></a>

## CVarLogSink

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6261 · prototype

```
FAutoConsoleVariableSink CVarLogSink(FConsoleCommandDelegate::CreateStatic (& CVarLogSinkFunction))
```

Реализация для этой записи пока не установлена.

<a id="sym-1455808"></a>

## CheckForPrintTimesOverride

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6263 · function

```
void CheckForPrintTimesOverride()
```

AST · строки 6263–6320

```
6266 Объявляет — FString LogTimes;
6267 Если (GConfig->GetString( TEXT( "LogFiles" ), TEXT( "LogTimes" ), LogTimes, GEngineIni ))
6269   Если (LogTimes == TEXT( "None" ))
6271     Вызывает CVarLogTimestamp->Set((int)ELogTimes::None, ECVF_SetBySystemSettingsIni)
6273   Иначе
6273     Если (LogTimes == TEXT( "UTC" ))
6275       Вызывает CVarLogTimestamp->Set((int)ELogTimes::UTC, ECVF_SetBySystemSettingsIni)
6277     Иначе
6277       Если (LogTimes == TEXT( "SinceStart" ))
6279         Вызывает CVarLogTimestamp->Set((int)ELogTimes::SinceGStartTime, ECVF_SetBySystemSettingsIni)
6281       Иначе
6281         Если (LogTimes == TEXT( "Local" ))
6283           Вызывает CVarLogTimestamp->Set((int)ELogTimes::Local, ECVF_SetBySystemSettingsIni)
6285         Иначе
6285           Если (LogTimes == TEXT( "Timecode" ))
6287             Вызывает CVarLogTimestamp->Set((int)ELogTimes::Timecode, ECVF_SetBySystemSettingsIni)
6290           Иначе
6290             Если (FCString::ToBool( *LogTimes ))
6292               Вызывает CVarLogTimestamp->Set((int)ELogTimes::UTC, ECVF_SetBySystemSettingsIni)
6296 Если (FParse::Param( FCommandLine::Get(), TEXT( "LOGTIMES" ) ))
6298   Вызывает CVarLogTimestamp->Set((int)ELogTimes::UTC, ECVF_SetByCommandline)
6300 Иначе
6300   Если (FParse::Param( FCommandLine::Get(), TEXT( "UTCLOGTIMES" ) ))
6302     Вызывает CVarLogTimestamp->Set((int)ELogTimes::UTC, ECVF_SetByCommandline)
6304   Иначе
6304     Если (FParse::Param( FCommandLine::Get(), TEXT( "NOLOGTIMES" ) ))
6306       Вызывает CVarLogTimestamp->Set((int)ELogTimes::None, ECVF_SetByCommandline)
6308     Иначе
6308       Если (FParse::Param( FCommandLine::Get(), TEXT( "LOGTIMESINCESTART" ) ))
6310         Вызывает CVarLogTimestamp->Set((int)ELogTimes::SinceGStartTime, ECVF_SetByCommandline)
6312       Иначе
6312         Если (FParse::Param( FCommandLine::Get(), TEXT( "LOCALLOGTIMES" ) ))
6314           Вызывает CVarLogTimestamp->Set((int)ELogTimes::Local, ECVF_SetByCommandline)
6316         Иначе
6316           Если (FParse::Param(FCommandLine::Get(), TEXT( "LOGTIMECODE" )))
6318             Вызывает CVarLogTimestamp->Set((int)ELogTimes::Timecode, ECVF_SetByCommandline)
```

<a id="sym-1455809"></a>

## CleanUpPath

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6324 · function

```
void CleanUpPath(FString & InPath)
```

AST · строки 6324–6329

```
6327 Записывает в InPath значение FPaths::ConvertRelativePathToFull(InPath)
6328 Вызывает FPaths::RemoveDuplicateSlashes(InPath)
```

<a id="sym-1455810"></a>

## DoesCurrentTargetRequireUpgrade

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6331 · function

```
bool DoesCurrentTargetRequireUpgrade(const FString & EditorTargetFileName,FString & InTargetName)
```

AST · строки 6331–6375

```
6333 Объявляет — FTargetReceipt Receipt;
6335 Если (!FPaths::FileExists(EditorTargetFileName))
6337   Возвращает false
6342 Вызывает Receipt.Read(EditorTargetFileName)
6345 Если (Receipt.BuildSettingsVersion.IsEmpty() || Receipt.TargetBuildEnvironment.IsEmpty())
6347   Вызывает UE_LOGF( LogInit, Log, "Unable to discern build settings version & build environment used for target - target may require upgrade. Target file: %ls", *EditorTargetFileName )
6353   Возвращает false
6356 Записывает в InTargetName значение Receipt.TargetName
6357 Объявляет — const bool bIsShared = (Receipt.TargetBuildEnvironment == TEXT("Shared"));
6358 Объявляет — const bool bIsUpToDate = (Receipt.BuildSettingsVersion == TEXT("V7"));
6360 Если (!bIsUpToDate && bIsShared)
6362   Вызывает UE_LOGF( LogInit, Warning, "Current target requires upgrade to V7, as it is not a unique build environment. File: %ls, BuildSettingsVersion: %ls, TargetBuildEnvironment: %ls", *EditorTargetFileName, *Receipt.BuildSettingsVersion, *Receipt.TargetBuildEnvironment )
6371   Возвращает true
6374 Возвращает false
```

<a id="sym-1455811"></a>

## DoesCurrentExecutableMatch

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6377 · function

```
bool DoesCurrentExecutableMatch(const FString & EditorTargetFileName)
```

AST · строки 6377–6388

```
6379 Объявляет — FTargetReceipt Receipt;
6380 Если (!FPaths::FileExists(EditorTargetFileName) || !Receipt.Read(EditorTargetFileName))
6382   Возвращает false
6386 Объявляет — const bool bCheckLaunch_true = true, bCheckCmd_false = false;
6387 Возвращает Receipt.LaunchesCurrentExecutable(bCheckLaunch_true, bCheckCmd_false)
```

<a id="sym-1455812"></a>

## LaunchCorrectEditorExecutable

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6390 · function

```
bool LaunchCorrectEditorExecutable(const FString & EditorTargetFileName)
```

AST · строки 6390–6439

```
6393 Если (FApp::IsUnattended())
6395   Возвращает false
6399 Объявляет — FString LaunchExecutableName;
6400 Если (EditorTargetFileName.Len() == 0)
6402   Записывает в LaunchExecutableName значение FPlatformProcess::GenerateApplicationPath(TEXT("UnrealEditor"), FApp::GetBuildConfiguration())
6403   Если (const TCHAR* ArchitectureSuffix = FPlatformProcess::GetArchitectureSuffix())
6406     Объявляет — const FString Extension = FPaths::GetExtension(LaunchExecutableName, /*bIncludeDot*/ true);
6407     Вызывает LaunchExecutableName.InsertAt(LaunchExecutableName.Len() - Extension.Len(), ArchitectureSuffix)
6410 Иначе
6412   Объявляет — FTargetReceipt Receipt;
6413   Если (!FPaths::FileExists(EditorTargetFileName) || !Receipt.Read(EditorTargetFileName))
6415     Возвращает false
6417   Записывает в LaunchExecutableName значение Receipt.Launch
6419 Вызывает CleanUpPath(LaunchExecutableName)
6422 Объявляет — FString CurrentExecutableName = FPlatformProcess::ExecutablePath();
6423 Если (FPaths::GetBaseFilename(CurrentExecutableName).EndsWith(TEXT("-Cmd")))
6425   Возвращает false
6427 Вызывает CleanUpPath(CurrentExecutableName)
6430 Если (FPaths::IsSamePath(LaunchExecutableName, CurrentExecutableName))
6432   Возвращает false
6436 Вызывает UE_LOGF(LogInit, Display, "Running incorrect executable for target (%ls). Launching %ls instead...", *CurrentExecutableName, *LaunchExecutableName)
6437 Вызывает FPlatformProcess::CreateProc(*IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*LaunchExecutableName), FCommandLine::GetOriginal(), true, false, false, nullptr, 0, nullptr, nullptr, nullptr)
6438 Возвращает true
```

<a id="sym-1455813"></a>

## FEngineLoop::AppInitUpToSetupOutputDevices

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6445 · function

```
void FEngineLoop::AppInitUpToSetupOutputDevices()
```

AST с фрагментами · строки 6445–6517

```
6448 Вызывает SCOPED_BOOT_TIMING("BeginInitTextLocalization")
6449 Вызывает BeginInitTextLocalization()
6455 Вызывает FCString::Strcpy(GErrorHist, TEXT("Fatal error!" LINE_TERMINATOR_ANSI LINE_TERMINATOR_ANSI))
6459 Вызывает SCOPED_BOOT_TIMING("FPlatformMisc::PlatformPreInit")
6460 Вызывает FPlatformMisc::PlatformPreInit()
6462 Ветка препроцессора — #if WITH_APPLICATION_CORE
6464   Вызывает SCOPED_BOOT_TIMING("FPlatformApplicationMisc::PreInit")
6465   Вызывает FPlatformApplicationMisc::PreInit()
6470 Записывает в GSystemStartTime значение FDateTime::Now().ToString()
6473 Ветка препроцессора — #if !defined(DISABLE_CWD_CHANGES) || DISABLE_CWD_CHANGES==0
6474   Вызывает FPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
6478 Вызывает SCOPED_BOOT_TIMING("IFileManager::Get().ProcessCommandLineOptions()")
6480 Вызывает IFileManager::Get().ProcessCommandLineOptions()
6483 Вызывает FPageAllocator::Get().LatchProtectedMode()
6485 Если (FParse::Param(FCommandLine::Get(), TEXT("purgatorymallocproxy")))
6487   Вызывает FMemory::EnablePurgatoryTests()
6490 Если (FParse::Param(FCommandLine::Get(), TEXT("poisonmallocproxy")))
6492   Вызывает FMemory::EnablePoisonTests()
6495 Ветка препроцессора — #if !UE_BUILD_SHIPPING
6496   Если (FParse::Param(FCommandLine::Get(), TEXT("BUILDMACHINE")))
6498     Записывает в GIsBuildMachine значение true
6500     Вызывает FCommandLine::AddToSubprocessCommandLine(TEXT(" -buildmachine"), ECommandLineArgumentFlags::AllContexts)
6504 Ветка препроцессора — #if PLATFORM_WINDOWS
6507   Вызывает IFileManager::Get().MakeDirectory(*FPaths::ProjectLogDir(), true)
6510   Вызывает FCString::Strcpy(MiniDumpFilenameW, *IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FString::Printf(TEXT("%sunreal-v%i-%s.dmp"), *FPaths::ProjectLogDir(), FEngineVersion::Current().GetChangelist(), *FDateTime::Now().ToString())))
6513 Вызывает SCOPED_BOOT_TIMING("FPlatformOutputDevices::SetupOutputDevices")
6515 Вызывает FPlatformOutputDevices::SetupOutputDevices()
```

<a id="sym-1455814"></a>

## FEngineLoop::AppInitLoggingOnly

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6519 · function

```
void FEngineLoop::AppInitLoggingOnly()
```

Передаёт управление AppInitUpToSetupOutputDevices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6519–6522

```
6521 Вызывает AppInitUpToSetupOutputDevices()
```

<a id="sym-1455815"></a>

## FEngineLoop::AppInit

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6524 · function

```
bool FEngineLoop::AppInit()
```

AST с фрагментами · строки 6524–6927

```
6526 Вызывает AppInitUpToSetupOutputDevices()
6529 Вызывает SCOPED_BOOT_TIMING("FConfigCacheIni::InitializeConfigSystem")
6530 Вызывает LLM_SCOPE(ELLMTag::ConfigSystem)
6532 Вызывает FConfigCacheIni::InitializeConfigSystem()
6535 Ветка препроцессора — #if WITH_EDITOR
6536   Если (GIsEditor)
6538     Объявляет — int32 NumPreallocateNames = 0;
6539     Вызывает GConfig->GetInt(TEXT("NameTable"), TEXT("PreallocateNames"), NumPreallocateNames, GEditorIni)
6540     Объявляет — int32 PreAllocateNameMB = 0;
6541     Вызывает GConfig->GetInt(TEXT("NameTable"), TEXT("PreallocateNameMemoryMB"), PreAllocateNameMB, GEditorIni)
6542     Если (NumPreallocateNames || PreAllocateNameMB)
6544       Вызывает FName::Reserve(PreAllocateNameMB * 1024 * 1024, NumPreallocateNames)
6550 Вызывает SCOPED_BOOT_TIMING("ConfigUtilities::ApplyCVarsFromBootHotfix")
6552 Вызывает UE::ConfigUtilities::ApplyCVarsFromBootHotfix()
6555 Ветка препроцессора — #if PLATFORM_WINDOWS
6557   Вызывает SCOPED_BOOT_TIMING("ApplyWindowsCompatConfigRules")
6558   Вызывает FWindowsPlatformMisc::ApplyWindowsCompatConfigRules()
6563 Вызывает FTraceAuxiliary::InitializePresets(FCommandLine::Get())
6565 Вызывает FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::IniSystemReady)
6568 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
6569 Объявляет — IProjectManager& ProjectManager = IProjectManager::Get();
6570 Если (!ProjectManager.LoadModulesForProject(ELoadingPhase::EarliestPossible) || !PluginManager.LoadModulesForEnabledPlugins(ELoadingPhase::EarliestPossible))
6572   Возвращает false
6575 Вызывает FDelayedAutoRegisterHelper::RunAndClearDelayedAutoRegisterDelegates(EDelayedRegisterRunPhase::EarliestPossiblePluginsLoaded)
6578 Вызывает SCOPED_BOOT_TIMING("FPlatformStackWalk::Init")
6580 Вызывает FPlatformStackWalk::Init()
6583 Вызывает CheckForPrintTimesOverride()
6586 Ветка препроцессора — #if UE_EDITOR && !IS_MONOLITHIC
6587   Если (!GIsBuildMachine && !FApp::IsUnattended() && FPaths::IsProjectFilePathSet() && !PluginManager.GetPreloadBinaries())
6590     Если (!PluginManager.AreRequiredPluginsAvailable())
6592       Возвращает false
6596     Объявляет — FString EditorTargetFileName;
6597     Объявляет — FString DefaultEditorTarget;
6598     Объявляет — bool bIsRunningExe = false;
6599     Вызывает GConfig->GetString(TEXT("/Script/BuildSettings.BuildSettings"), TEXT("DefaultEditorTarget"), DefaultEditorTarget, GEngineIni)
6603     Перебор — for (const FTargetInfo& Target : FDesktopPlatformModule::Get()->GetTargetsForProject(FPaths::GetProjectFilePath()))
6605       Если (Target.Type == EBuildTargetType::Editor)
6607         Объявляет — const TCHAR* ArchitectureSuffix = FPlatformProcess::GetArchitectureSuffix();
6609         Объявляет — FString ScratchEditorTargetFileName;
6610         Если (FPaths::IsUnderDirectory(Target.Path, FPlatformMisc::ProjectDir()))
6612           Записывает в ScratchEditorTargetFileName значение FTargetReceipt::GetDefaultPath(FPlatformMisc::ProjectDir(), *Target.Name, FPlatformProcess::GetBinariesSubdirectory(), FApp::GetBuildConfiguration(), ArchitectureSuffix)
6614         Иначе
6614           Если (FPaths::IsUnderDirectory(Target.Path, FPaths::EngineDir()))
6616             Записывает в ScratchEditorTargetFileName значение FTargetReceipt::GetDefaultPath(*FPaths::EngineDir(), *Target.Name, FPlatformProcess::GetBinariesSubdirectory(), FApp::GetBuildConfiguration(), ArchitectureSuffix)
6619         Если (DoesCurrentExecutableMatch(ScratchEditorTargetFileName))
6621           Записывает в EditorTargetFileName значение MoveTemp(ScratchEditorTargetFileName)
6622           Записывает в bIsRunningExe значение true
6623           Выходит из ближайшего цикла или switch — break;
6625         Иначе
6625           Если (DefaultEditorTarget.Len() == 0 || Target.Name == DefaultEditorTarget)
6627             Если (EditorTargetFileName.Len() == 0)
6629               Записывает в EditorTargetFileName значение MoveTemp(ScratchEditorTargetFileName)
6636     Если (!bIsRunningExe && LaunchCorrectEditorExecutable(EditorTargetFileName))
6638       Возвращает false
6642     Объявляет — bool bNeedCompile = false;
6643     Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.EditorLoadingSavingSettings"), TEXT("bForceCompilationAtStartup"), bNeedCompile, GEditorPerProjectIni)
6644     Если (FParse::Param(FCommandLine::Get(), TEXT("SKIPCOMPILE")) || FParse::Param(FCommandLine::Get(), TEXT("MULTIPROCESS")))
6646       Записывает в bNeedCompile значение false
6648     Если (!bNeedCompile)
6651       Объявляет — FString targetName;
6652       Объявляет — bool TargetRequiresUpgrade = DoesCurrentTargetRequireUpgrade(EditorTargetFileName, targetName);
6654       Если (TargetRequiresUpgrade)
6656         Объявляет — FString TargetRequiresUpgradeMessage = FString::Printf( TEXT("The last build used an outdated BuildSettingsVersion, or the target still requires upgrading." "\n\nPlease upgrade %s.Target.cs:" "\n\n  Update the build settings version (Installed Engine Build & Source Build):" "\n    DefaultBuildSettings = BuildSettingsVersion.V7;" "\n\n  OR" "\n\n  Declare a unique build environment (Source Build only):" "\n    BuildEnvironment = TargetBuildEnvironment.Unique;" "\n\nIf you have already updated the target, would you like to rebuild & open the project?"), *targetName );
6668         Если (FPlatformMisc::MessageBoxExt(EAppMsgType::YesNo, *TargetRequiresUpgradeMessage, TEXT("Target Upgrade Required")) == EAppReturnType::No)
6670           Возвращает false
6674         Записывает в bNeedCompile значение true
6677       Объявляет — TArray<FString> IncompatibleFiles;
6678       Вызывает ProjectManager.CheckModuleCompatibility(IncompatibleFiles)
6680       Объявляет — TArray<FString> IncompatibleEngineFiles;
6681       Вызывает PluginManager.CheckModuleCompatibility(IncompatibleFiles, IncompatibleEngineFiles)
6683       Если (IncompatibleFiles.Num() > 0)
6686         Цикл — for (int Idx = 0; Idx < IncompatibleFiles.Num(); Idx++)
6688           Вызывает UE_LOGF(LogInit, Warning, "Incompatible or missing module: %ls", *IncompatibleFiles[Idx])
6692         Объявляет — FString ModulesList = "The following modules are missing or built with a different engine version:\n\n";
6694         Объявляет — int NumModulesToDisplay = (IncompatibleFiles.Num() <= 20)? IncompatibleFiles.Num() : 15;
6695         Цикл — for (int Idx = 0; Idx < NumModulesToDisplay; Idx++)
6697           Обновляет ModulesList операцией += с FString::Printf(TEXT("  %s\n"), *IncompatibleFiles[Idx])
6699         Если (IncompatibleFiles.Num() > NumModulesToDisplay)
6701           Обновляет ModulesList операцией += с FString::Printf(TEXT("  (+%d others, see log for details)\n"), IncompatibleFiles.Num() - NumModulesToDisplay)
6705         Если (FApp::IsUnattended() || FParse::Param(FCommandLine::Get(), TEXT("stdout")))
6707           Возвращает false
6711         Если (IncompatibleEngineFiles.Num() > 0)
6713           Объявляет — FString CompileForbidden = ModulesList + TEXT("\nEngine modules cannot be compiled at runtime. Please build through your IDE.");
6714           Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *CompileForbidden, TEXT("Missing Modules"))
6715           Возвращает false
6719         Объявляет — FString CompilePrompt = ModulesList + TEXT("\nWould you like to rebuild them now?");
6720         Если (FPlatformMisc::MessageBoxExt(EAppMsgType::YesNo, *CompilePrompt, *FString::Printf(TEXT("Missing %s Modules"), FApp::GetProjectName())) == EAppReturnType::Yes)
6722           Записывает в bNeedCompile значение true
6724         Иначе
6726           Объявляет — FString ProceedWithoutCompilePrompt = ModulesList + TEXT("\nWould you like to proceed anyway? Code and content that depends on these modules may not work correctly. Enter at your own risk.");
6727           Если (FPlatformMisc::MessageBoxExt(EAppMsgType::YesNo, *ProceedWithoutCompilePrompt, *FString::Printf(TEXT("Missing %s Modules"), FApp::GetProjectName())) == EAppReturnType::No)
6729             Возвращает false
6733       Иначе
6733         Если (EditorTargetFileName.Len() > 0 && !FPaths::FileExists(EditorTargetFileName))
6736           Если (FPlatformMisc::MessageBoxExt(EAppMsgType::YesNo, *FString::Printf(TEXT("The %s file does not exist. Would you like to build the editor?"), *FPaths::GetCleanFilename(EditorTargetFileName)), TEXT("Missing target file")) == EAppReturnType::Yes)
6738             Записывает в bNeedCompile значение true
6743     Вызывает FEmbeddedCommunication::ForceTick(16)
6745     Если (bNeedCompile)
6748       Объявляет — FFeedbackContext *Context = (FFeedbackContext*)FDesktopPlatformModule::Get()->GetNativeFeedbackContext();
6749       Вызывает Context->BeginSlowTask(FText::FromString(TEXT("Starting build...")), true, true)
6750       Объявляет — ECompilationResult::Type CompilationResult = ECompilationResult::Unknown;
6751       Объявляет — bool bCompileResult = FDesktopPlatformModule::Get()->CompileGameProject(FPaths::RootDir(), FPaths::GetProjectFilePath(), Context, &CompilationResult);
6752       Вызывает Context->EndSlowTask()
6755       Если (bCompileResult && LaunchCorrectEditorExecutable(EditorTargetFileName))
6757         Возвращает false
6761       Если (!bCompileResult && CompilationResult == ECompilationResult::FailedDueToEngineChange)
6763         Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, TEXT("Engine modules are out of date, and cannot be compiled while the engine is running. Please build through your IDE."), TEXT("Missing Modules"))
6764         Возвращает false
6768       Объявляет — TArray<FString> StillIncompatibleFiles;
6769       Вызывает ProjectManager.CheckModuleCompatibility(StillIncompatibleFiles)
6771       Объявляет — TArray<FString> StillIncompatibleEngineFiles;
6772       Вызывает PluginManager.CheckModuleCompatibility(StillIncompatibleFiles, StillIncompatibleEngineFiles)
6774       Если (!bCompileResult || StillIncompatibleFiles.Num() > 0)
6776         Цикл — for (int Idx = 0; Idx < StillIncompatibleFiles.Num(); Idx++)
6778           Вызывает UE_LOGF(LogInit, Warning, "Still incompatible or missing module: %ls", *StillIncompatibleFiles[Idx])
6780         Если (!FApp::IsUnattended())
6782           Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *FString::Printf(TEXT("%s could not be compiled. Try rebuilding from source manually."), FApp::GetProjectName()), TEXT("Error"))
6784         Возвращает false
6791 Вызывает FLogSuppressionInterface::Get().ProcessConfigAndCommandLine()
6793 Ветка препроцессора — #if WITH_APPLICATION_CORE && (PLATFORM_IOS || PLATFORM_TVOS)
6795   Фрагмент с неоднозначным синтаксисом — [[IOSAppDelegate GetDelegate] InitializeAudioSession]
6795   Операция — ;
6799 Если (GLogConsole && FParse::Param(FCommandLine::Get(), TEXT("LOG")))
6801   Вызывает GLogConsole->Show(true)
6811 Вызывает SCOPED_BOOT_TIMING("Load pre-init plugin modules")
6812 Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Loading Plugins (PreInit)"))
6815 Если (!ProjectManager.LoadModulesForProject(ELoadingPhase::PostConfigInit) || !PluginManager.LoadModulesForEnabledPlugins(ELoadingPhase::PostConfigInit))
6817   Возвращает false
6821 Вызывает FEmbeddedCommunication::ForceTick(17)
6826 Ветка препроцессора — #if !UE_BUILD_SHIPPING
6828   Объявляет — bool bPromptForRemoteDebug = false;
6829   Вызывает GConfig->GetBool(TEXT("Engine.ErrorHandling"), TEXT("bPromptForRemoteDebugging"), bPromptForRemoteDebug, GEngineIni)
6830   Объявляет — bool bPromptForRemoteDebugOnEnsure = false;
6831   Вызывает GConfig->GetBool(TEXT("Engine.ErrorHandling"), TEXT("bPromptForRemoteDebugOnEnsure"), bPromptForRemoteDebugOnEnsure, GEngineIni)
6833   Если (FParse::Param(FCommandLine::Get(), TEXT("PROMPTREMOTEDEBUG")))
6835     Записывает в bPromptForRemoteDebug значение true
6838   Если (FParse::Param(FCommandLine::Get(), TEXT("PROMPTREMOTEDEBUGENSURE")))
6840     Записывает в bPromptForRemoteDebug значение true
6841     Записывает в bPromptForRemoteDebugOnEnsure значение true
6844   Вызывает FPlatformMisc::SetShouldPromptForRemoteDebugging(bPromptForRemoteDebug)
6845   Вызывает FPlatformMisc::SetShouldPromptForRemoteDebugOnEnsure(bPromptForRemoteDebugOnEnsure)
6848   Если (FParse::Param(FCommandLine::Get(), TEXT("WARNINGSASERRORS")))
6850     Записывает в GWarn->TreatWarningsAsErrors значение true
6853   Если (FParse::Param(FCommandLine::Get(), TEXT("ERRORSASWARNINGS")))
6855     Записывает в GWarn->TreatErrorsAsWarnings значение true
6858   Если (FParse::Param(FCommandLine::Get(), TEXT("SILENT")))
6860     Записывает в GIsSilent значение true
6863   Если (FParse::Param(FCommandLine::Get(), TEXT("RUNNINGUNATTENDEDSCRIPT")))
6865     Записывает в GIsRunningUnattendedScript значение true
6871 Вызывает FApp::PrintStartupLogMessages()
6874 Ветка препроцессора — #if !NO_LOGGING
6875   Если (!FParse::Param(FCommandLine::Get(), TEXT("MULTIPROCESS")))
6877     Вызывает FMaintenance::DeleteOldLogs()
6881 Ветка препроцессора — #if !UE_BUILD_SHIPPING
6883   Вызывает SCOPED_BOOT_TIMING("FApp::InitializeSession")
6884   Вызывает FApp::InitializeSession()
6888 Ветка препроцессора — #if PLATFORM_USE_PLATFORM_FILE_MANAGED_STORAGE_WRAPPER
6890   Вызывает FPersistentStorageManager::Get().Initialize()
6894 Операция — static_assert(sizeof(uint8) == 1);
6895 Операция — static_assert(sizeof(int8) == 1);
6896 Операция — static_assert(sizeof(uint16) == 2);
6897 Операция — static_assert(sizeof(uint32) == 4);
6898 Операция — static_assert(sizeof(uint64) == 8);
6899 Операция — static_assert(sizeof(ANSICHAR) == 1);
6900 Операция — static_assert(sizeof(TCHAR) == 2);
6901 Операция — static_assert(sizeof(int16) == 2);
6902 Операция — static_assert(sizeof(int32) == 4);
6903 Операция — static_assert(sizeof(int64) == 8);
6904 Операция — static_assert(sizeof(bool) == 1);
6905 Операция — static_assert(sizeof(float) == 4);
6906 Операция — static_assert(sizeof(double) == 8);
6909 Вызывает GColorList.CreateColorMap()
6911 Объявляет — bool bForceSmokeTests = false;
6912 Вызывает GConfig->GetBool(TEXT("AutomationTesting"), TEXT("bForceSmokeTests"), bForceSmokeTests, GEngineIni)
6913 Обновляет bForceSmokeTests операцией |= с FParse::Param(FCommandLine::Get(), TEXT("bForceSmokeTests"))
6914 Вызывает FAutomationTestFramework::Get().SetForceSmokeTests(bForceSmokeTests)
6916 Вызывает FEmbeddedCommunication::ForceTick(18)
6920 Вызывает SCOPED_BOOT_TIMING("FCoreDelegates::OnInit")
6921 Вызывает FCoreDelegates::OnInit.Broadcast()
6924 Вызывает FEmbeddedCommunication::ForceTick(19)
6926 Возвращает true
```

<a id="sym-1455816"></a>

## FEngineLoop::AppPreExit

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6929 · function

```
void FEngineLoop::AppPreExit()
```

AST · строки 6929–6993

```
6931 Вызывает SCOPED_BOOT_TIMING("AppPreExit")
6933 Вызывает UE_LOGF(LogExit, Log, "Preparing to exit." )
6936 Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnPreExit", CoreDelegatesColor)
6937 Вызывает FCoreDelegates::OnPreExit.Broadcast()
6940 Ветка препроцессора — #if WITH_EDITOR
6941   Вызывает FRemoteConfig::Flush()
6945 Вызывает SCOPED_NAMED_EVENT_TEXT("FCoreDelegates::OnExit", CoreDelegatesColor)
6946 Вызывает FCoreDelegates::OnExit.Broadcast()
6955 Записывает в GFrameNumberRenderThread значение MAX_uint32
6957 Если (GIOThreadPool != nullptr)
6959   Вызывает GIOThreadPool->Destroy()
6962 Ветка препроцессора — #if (WITH_VERSE_VM || defined(__INTELLISENSE__)) && WITH_COREUOBJECT
6963   Вызывает Verse::VerseVM::Shutdown()
6966 Ветка препроцессора — #if WITH_ENGINE
6967   Если ( GShaderCompilingManager )
6969     Операция — delete GShaderCompilingManager
6970     Записывает в GShaderCompilingManager значение nullptr
6972   Если (GShaderCompilerStats)
6974     Операция — delete GShaderCompilerStats
6975     Записывает в GShaderCompilerStats значение nullptr
6978   Ветка препроцессора — #if WITH_ODSC
6979     Если (GODSCManager)
6981       Операция — delete GODSCManager
6982       Записывает в GODSCManager значение nullptr
6986   Ветка препроцессора — #else
6987     Ветка препроцессора — #if WITH_COREUOBJECT
6989       Вызывает IPackageResourceManager::Shutdown()
```

<a id="sym-1455817"></a>

## FEngineLoop::AppExit

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 6996 · function

```
void FEngineLoop::AppExit()
```

AST · строки 6996–7038

```
6998 Объявляет — static bool bCalledOnce;
6999 Если (bCalledOnce)
7001   Завершает вызов без значения
7003 Записывает в bCalledOnce значение true
7006 Ветка препроцессора — #if !WITH_ENGINE
7007   Ветка препроцессора — #if STATS
7008     Вызывает FThreadStats::StopThread()
7010   Вызывает FTaskGraphInterface::Shutdown()
7013 Вызывает UE_LOGF(LogExit, Log, "Exiting.")
7015 Ветка препроцессора — #if WITH_APPLICATION_CORE
7016   Вызывает FPlatformApplicationMisc::TearDown()
7018 Вызывает FPlatformMisc::PlatformTearDown()
7020 Если (GConfig)
7022   Вызывает GConfig->Exit()
7023   Операция — delete GConfig
7024   Записывает в GConfig значение nullptr
7027 Если ( GLog )
7029   Вызывает GLog->TearDown()
7032 Вызывает FTextLocalizationManager::TearDown()
7033 Вызывает FInternationalization::TearDown()
7035 Вызывает FTraceAuxiliary::Shutdown()
7037 Вызывает AutoRTFM::Shutdown()
```

<a id="sym-1455818"></a>

## FEngineLoop::PostInitRHI

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 7040 · function

```
void FEngineLoop::PostInitRHI()
```

AST · строки 7040–7068

```
7042 Ветка препроцессора — #if WITH_ENGINE
7043   Объявляет — TArray<uint32> PixelFormatByteWidth;
7044   Вызывает PixelFormatByteWidth.AddUninitialized(PF_MAX)
7045   Цикл — for (int i = 0; i < PF_MAX; i++)
7047     Записывает в PixelFormatByteWidth[i] значение GPixelFormats[i].BlockBytes
7049   Вызывает RHIPostInit(PixelFormatByteWidth)
7051   Если (FApp::CanEverRender())
7054     Объявляет — EShaderPlatform ShaderPlatform = GMaxRHIShaderPlatform;
7056     Объявляет — const UE::StereoRenderUtils::FStereoShaderAspects Aspects(ShaderPlatform);
7058     Вызывает UE::StereoRenderUtils::LogISRInit(Aspects)
7061     Вызывает ENQUEUE_RENDER_COMMAND(InitializeSystemTextures)([](FRHICommandListImmediate& RHICmdList) { GetRendererModule().InitializeSystemTextures(RHICmdList); })
```

<a id="sym-1455819"></a>

## FEngineLoop::PostInitRHI::__anon5b36c4481d02

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 7062 · function

```
FEngineLoop::PostInitRHI::__anon5b36c4481d02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 7062–7064

```
7061 Захват лямбды — []
7063 Вызывает GetRendererModule().InitializeSystemTextures(RHICmdList)
```

<a id="sym-1455820"></a>

## FEngineLoop::PreInitHMDDevice

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 7070 · function

```
void FEngineLoop::PreInitHMDDevice()
```

AST · строки 7070–7121

```
7072 Ветка препроцессора — #if WITH_ENGINE && !UE_SERVER
7073   Если (!FParse::Param(FCommandLine::Get(), TEXT("nohmd")) && !FParse::Param(FCommandLine::Get(), TEXT("emulatestereo")))
7076     Объявляет — FName Type = IHeadMountedDisplayModule::GetModularFeatureName();
7077     Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
7078     Объявляет — TArray<IHeadMountedDisplayModule*> HMDModules = ModularFeatures.GetModularFeatureImplementations<IHeadMountedDisplayModule>(Type);
7081     Объявляет — FString ExplicitHMDName;
7082     Объявляет — bool bUseExplicitHMDName = FParse::Value(FCommandLine::Get(), TEXT("hmd="), ExplicitHMDName);
7085     Цикл — for (auto HMDModuleIt = HMDModules.CreateIterator(); HMDModuleIt; ++HMDModuleIt)
7087       Объявляет — IHeadMountedDisplayModule* HMDModule = *HMDModuleIt;
7090       Объявляет — bool bUnregisterHMDModule = false;
7091       Если (bUseExplicitHMDName)
7093         Объявляет — TArray<FString> HMDAliases;
7094         Вызывает HMDModule->GetModuleAliases(HMDAliases)
7095         Вызывает HMDAliases.Add(HMDModule->GetModuleKeyName())
7097         Записывает в bUnregisterHMDModule значение true
7098         Перебор — for (const FString& HMDModuleName : HMDAliases)
7100           Если (ExplicitHMDName.Equals(HMDModuleName, ESearchCase::IgnoreCase))
7102             Записывает в bUnregisterHMDModule значение !HMDModule->PreInit()
7103             Выходит из ближайшего цикла или switch — break;
7107       Иначе
7109         Записывает в bUnregisterHMDModule значение !HMDModule->PreInit()
7112       Если (bUnregisterHMDModule)
7115         Вызывает ModularFeatures.UnregisterModularFeature(Type, HMDModule)
```

<a id="sym-1455821"></a>

## FPreInitContext::Cleanup

Source/Runtime/Launch/Private/LaunchEngineLoop.cpp, строка 7123 · function

```
void FPreInitContext::Cleanup()
```

AST · строки 7123–7131

```
7125 Ветка препроцессора — #if WITH_ENGINE && !UE_SERVER
7126   Записывает в SlateRenderer значение nullptr
7129 Операция — delete SlowTaskPtr
7130 Записывает в SlowTaskPtr значение nullptr
```

<a id="sym-1455822"></a>

## GuardedMain

Source/Runtime/Launch/Private/Linux/LaunchLinux.cpp, строка 7 · prototype

```
int32 GuardedMain(const TCHAR * CmdLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1455823"></a>

## LaunchUnix_FEngineLoop_AppExit

Source/Runtime/Launch/Private/Linux/LaunchLinux.cpp, строка 12 · prototype

```
void LaunchUnix_FEngineLoop_AppExit()
```

Комментарий исходника

```
Workaround function to avoid circular dependencies between Launch and CommonUnixStartup modules (see LaunchUnix.cpp)
```

<a id="sym-1455824"></a>

## main

Source/Runtime/Launch/Private/Linux/LaunchLinux.cpp, строка 14 · function

```
int main(int argc,char * argv[])
```

Возвращает результат CommonUnixMain с аргументами argc, argv, &GuardedMain, &LaunchUnix_FEngineLoop_AppExit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает CommonUnixMain(argc, argv, &GuardedMain, &LaunchUnix_FEngineLoop_AppExit)
```

<a id="sym-1455825"></a>

## GuardedMain

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 31 · prototype

```
int32 GuardedMain(const TCHAR * CmdLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1455826"></a>

## LaunchStaticShutdownAfterError

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 32 · prototype

```
void LaunchStaticShutdownAfterError()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 291](symbols-1456.md#sym-1455856)

<a id="sym-1455827"></a>

## LogCrashCallstack

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 35 · function

```
void LogCrashCallstack(const FMacCrashContext & Context)
```

AST · строки 35–51

```
37 Вызывает Context.ReportCrash()
38 Если (GLog)
40   Вызывает GLog->Panic()
42 Если (GWarn)
44   Вызывает GWarn->Flush()
46 Если (GError)
48   Вызывает GError->Flush()
49   Вызывает GError->HandleError()
```

<a id="sym-1455828"></a>

## EngineMinimalCrashHandler

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 56 · function

```
void EngineMinimalCrashHandler(const FGenericCrashContext & GenericContext)
```

AST · строки 56–59

```
58 Вызывает LogCrashCallstack(static_cast<const FMacCrashContext&>( GenericContext ))
```

<a id="sym-1455829"></a>

## EngineFullCrashHandler

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 64 · function

```
void EngineFullCrashHandler(const FGenericCrashContext & GenericContext)
```

AST · строки 64–69

```
66 Объявляет — const FMacCrashContext& Context = static_cast<const FMacCrashContext&>( GenericContext );
67 Вызывает LogCrashCallstack(Context)
68 Вызывает Context.GenerateCrashInfoAndLaunchReporter()
```

<a id="sym-1455830"></a>

## Argument

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 80 · prototype

```
FString Argument(Arguments[Option])
```

Реализация для этой записи пока не установлена.

<a id="sym-1455831"></a>

## FTaskTagScope::SetTagStaticInit

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 247 · prototype

```
FTaskTagScope::SetTagStaticInit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1455832"></a>

## FEngineLoop::AppExit

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 284 · prototype

```
FEngineLoop::AppExit()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 38](symbols-1456.md#sym-1455844) · [строка 306](symbols-1456.md#sym-1455857)

<a id="sym-1455833"></a>

## dispatch_get_main_queue

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 288 · prototype

```
dispatch_async (,^{ [NSApp terminate: nil]; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1455834"></a>

## _Exit

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 294 · prototype

```
_Exit(GGuardedMainErrorLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1455835"></a>

## CFRelease

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 337 · prototype

```
CFRelease(SessionDictionary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1455836"></a>

## CFRelease

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 364 · prototype

```
CFRelease(SessionDictionary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1455837"></a>

## CFRelease

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 400 · prototype

```
CFRelease(SessionDictionary)
```

Вхождение вызова · строки 400–400

```
400 В теле другой функции вызывается CFRelease(SessionDictionary). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1455838"></a>

## FPlatformMisc::SetGracefulTerminationHandler

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 416 · prototype

```
FPlatformMisc::SetGracefulTerminationHandler()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3966](symbols-1456.md#sym-1455769)

<a id="sym-1455839"></a>

## Argument

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 430 · prototype

```
FString Argument(Filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1455840"></a>

## INT32_MAIN_INT32_ARGC_TCHAR_ARGV

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 463 · function

```
INT32_MAIN_INT32_ARGC_TCHAR_ARGV()
```

AST с фрагментами · строки 463–474

```
465 Вызывает FTaskTagScope::SetTagNone()
467 Записывает в GIsConsoleExecutable значение !FCString::Strstr(ArgV[0], TEXT(".app/Contents/MacOS/"))
469 Операция — SCOPED_AUTORELEASE_POOL
470 Фрагмент с неоднозначным синтаксисом — [NSApplication sharedApplication]; [NSApp setDelegate:[UEAppDelegate new]]; [NSApp run]
472 Операция — ;
473 Возвращает GGuardedMainErrorLevel
```

<a id="sym-1455841"></a>

## KickoffEngine

Source/Runtime/Launch/Private/Mac/LaunchMac.cpp, строка 479 · function

```
void KickoffEngine()
```

AST · строки 479–487

```
481 Ветка препроцессора — #if UE_USE_SWIFT_UI_MAIN
482   Вызывает FTaskTagScope::SetTagNone()
484   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Kicking off UE from Swift. Commandline: %s\n"), *GSavedCommandLine)
485   Вызывает GSwiftTriggerEvent->Trigger()
```

<a id="sym-1455842"></a>

## __asan_default_options

Source/Runtime/Launch/Private/Unix/LaunchUnix.cpp, строка 18 · function

```
const char * __asan_default_options()
```

AST · строки 18–25

```
20 Ветка препроцессора — #if DISABLE_ASAN_LEAK_DETECTOR
21   Возвращает "protect_shadow_gap=0 detect_container_overflow=0 detect_leaks=0"
22   Ветка препроцессора — #else
23     Возвращает "protect_shadow_gap=0 detect_container_overflow=0"
```

<a id="sym-1455843"></a>

## GuardedMain

Source/Runtime/Launch/Private/Unix/LaunchUnix.cpp, строка 27 · prototype

```
int32 GuardedMain(const TCHAR * CmdLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1455844"></a>

## LaunchUnix_FEngineLoop_AppExit

Source/Runtime/Launch/Private/Unix/LaunchUnix.cpp, строка 36 · function

```
void LaunchUnix_FEngineLoop_AppExit()
```

Возвращает результат FEngineLoop::AppExit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FEngineLoop::AppExit()
```

<a id="sym-1455845"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogASan,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1455846"></a>

## ASanErrorCallback

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 24 · function

```
void ASanErrorCallback(const char * ErrorStr)
```

AST · строки 24–32

```
26 Если (GIsCriticalError)
28   Вызывает UE_LOGF(LogASan, Warning, "Critical error raised prior to ASan error; engine memory may be unstable in this state!")
31 Вызывает UE_LOGF(LogASan, Fatal, "ASan Error: %ls\nEnd of Address Sanitizer report", ANSI_TO_TCHAR(ErrorStr))
```

<a id="sym-1455847"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLaunchWindows,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1455848"></a>

## GuardedMain

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 38 · prototype

```
int32 GuardedMain(const TCHAR * CmdLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1455849"></a>

## LaunchStaticShutdownAfterError

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 39 · prototype

```
void LaunchStaticShutdownAfterError()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 291](symbols-1456.md#sym-1455856)

<a id="sym-1455850"></a>

## _declspec

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 44 · prototype

```
_declspec(dllexport)
```

Комментарий исходника

```
http://developer.download.nvidia.com/devzone/devcenter/gamegraphics/files/OptimusRenderingPolicies.pdf
The following line is to favor the high performance NVIDIA GPU if there are multiple GPUs
Has to be .exe module to be correctly detected.
```

<a id="sym-1455851"></a>

## _declspec

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 48 · prototype

```
_declspec(dllexport)
```

Комментарий исходника

```
And the AMD equivalent
Also has to be .exe module to be correctly detected.
```

<a id="sym-1455852"></a>

## InvalidParameterHandler

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 71 · function

```
void InvalidParameterHandler(const TCHAR * Expression,const TCHAR * Function,const TCHAR * File,uint32 Line,uintptr_t Reserved)
```

AST · строки 71–82

```
77 Вызывает UE_LOGF(LogLaunchWindows, Fatal,"SECURE CRT: Invalid parameter detected.\nExpression: %ls Function: %ls. File: %ls Line: %d\n", Expression ? Expression : TEXT("Unknown"), Function ? Function : TEXT("Unknown"), File ? File : TEXT("Unknown"), Line )
```

<a id="sym-1455853"></a>

## SetupWindowsEnvironment

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 87 · function

```
void SetupWindowsEnvironment(void)
```

AST · строки 87–98

```
90 Вызывает _set_invalid_parameter_handler(InvalidParameterHandler)
92 Ветка препроцессора — #if UE_BUILD_DEBUG
94   Вызывает _CrtSetReportMode( _CRT_ASSERT, _CRTDBG_MODE_DEBUG )
96   Вызывает _CrtSetDebugFillThreshold( 0 )
```

<a id="sym-1455854"></a>

## GuardedMainWrapper

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 113 · function

```
int32 GuardedMainWrapper(const TCHAR * CmdLine)
```

AST с фрагментами · строки 113–139

```
115 Объявляет — int32 ErrorLevel = 0;
116 Если ( GEnableInnerException )
118   Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
119     Фрагмент с неоднозначным синтаксисом — __try
123   Записывает в ErrorLevel значение GuardedMain( CmdLine )
125   Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
126     Вызывает __except( FPlatformMisc::GetCrashHandlingType() == ECrashHandlingType::Default ? (ReportCrash( GetExceptionInformation()), EXCEPTION_CONTINUE_SEARCH) : EXCEPTION_CONTINUE_SEARCH )
129     Операция — (void)0
133 Иначе
136   Записывает в ErrorLevel значение GuardedMain( CmdLine )
138 Возвращает ErrorLevel
```

<a id="sym-1455855"></a>

## ProcessCommandLine

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 147 · function

```
bool ProcessCommandLine()
```

AST · строки 147–183

```
149 Объявляет — int argc = 0;
150 Объявляет — LPWSTR* argv = ::CommandLineToArgvW(::GetCommandLineW(), &argc);
151 Если (argv != nullptr)
154   Записывает в GSavedCommandLine значение ""
155   Цикл — for (int32 Option = 1; Option < argc; Option++)
157     Обновляет GSavedCommandLine операцией += с TEXT(" ")
160     Объявляет — FString Temp = argv[Option];
161     Если (Temp.Contains(TEXT(" ")))
163       Объявляет — int32 Quote = 0;
164       Если (Temp.StartsWith(TEXT("-")))
166         Объявляет — int32 Separator;
167         Если (Temp.FindChar('=', Separator))
169           Записывает в Quote значение Separator + 1
172       Записывает в Temp значение Temp.Left(Quote) + TEXT("\"") + Temp.Mid(Quote) + TEXT("\"")
174     Обновляет GSavedCommandLine операцией += с Temp
178   Вызывает ::LocalFree(argv)
179   Возвращает true
182 Возвращает false
```

<a id="sym-1455856"></a>

## LaunchWindowsStartup

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 185 · function

```
int32 LaunchWindowsStartup(HINSTANCE hInInstance,HINSTANCE hPrevInstance,char *,int32 nCmdShow,const TCHAR * CmdLine)
```

AST с фрагментами · строки 185–301

```
187 Вызывает TRACE_BOOKMARK(TEXT("WinMain.Enter"))
188 Ветка препроцессора — #if USING_ADDRESS_SANITISER
189   Вызывает __asan_set_error_report_callback(ASanErrorCallback)
193 Вызывает SetupWindowsEnvironment()
195 Объявляет — int32 ErrorLevel = 0;
196 Записывает в hInstance значение hInInstance
198 Если (!CmdLine)
200   Записывает в CmdLine значение ::GetCommandLineW()
204   Если ( ProcessCommandLine() )
206     Записывает в CmdLine значение *GSavedCommandLine
211 Если ( FParse::Param( CmdLine, TEXT("unattended") ) )
213   Вызывает SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX)
216 Если ( FParse::Param( CmdLine,TEXT("crashreports") ) )
218   Записывает в GAlwaysReportCrash значение true
221 Объявляет — uint32 LogicalCoreAffinity = 0;
222 Объявляет — uint32 PhysicalCoreAffinity = 0;
223 Вызывает FParse::Value(CmdLine, TEXT("-processaffinity="), LogicalCoreAffinity)
224 Вызывает FParse::Value(CmdLine, TEXT("-processaffinityphysical="), PhysicalCoreAffinity)
226 Если (LogicalCoreAffinity > 0)
228   Вызывает FWindowsPlatformProcess::SetProcessAffinity(LogicalCoreAffinity, false)
230 Иначе
230   Если (PhysicalCoreAffinity > 0)
232     Вызывает FWindowsPlatformProcess::SetProcessAffinity(PhysicalCoreAffinity, true)
235 Объявляет — bool bNoExceptionHandler = FParse::Param(CmdLine,TEXT("noexceptionhandler"));
236 Операция — (void)bNoExceptionHandler
238 Объявляет — bool bIgnoreDebugger = FParse::Param(CmdLine, TEXT("IgnoreDebugger"));
239 Операция — (void)bIgnoreDebugger
241 Объявляет — bool bIsDebuggerPresent = FPlatformMisc::IsDebuggerPresent() && !bIgnoreDebugger;
242 Операция — (void)bIsDebuggerPresent
250 Ветка препроцессора — #ifdef _WIN64
251   Если ( FParse::Param(CmdLine,TEXT("noinnerexception")) || FApp::IsBenchmarking() || bNoExceptionHandler)
253     Записывает в GEnableInnerException значение false
258 Ветка препроцессора — #if UE_BUILD_DEBUG
259   Если (GUELibraryOverrideSettings.bIsEmbedded || !GAlwaysReportCrash)
261     Если (GUELibraryOverrideSettings.bIsEmbedded || bNoExceptionHandler || (bIsDebuggerPresent && !GAlwaysReportCrash))
266       Записывает в ErrorLevel значение GuardedMain( CmdLine )
268     Иначе
271       Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
272         Фрагмент с неоднозначным синтаксисом — __try
275       Записывает в GIsGuarded значение 1
277       Записывает в ErrorLevel значение GuardedMainWrapper( CmdLine )
278       Записывает в GIsGuarded значение 0
280       Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
281         Вызывает __except( FPlatformMisc::GetCrashHandlingType() == ECrashHandlingType::Default ? ( GEnableInnerException ? EXCEPTION_EXECUTE_HANDLER : ReportCrash(GetExceptionInformation()) ) : EXCEPTION_CONTINUE_SEARCH )
286         Записывает в ErrorLevel значение 1
287         Если (GError)
289           Вызывает GError->HandleError()
291         Вызывает LaunchStaticShutdownAfterError()
292         Вызывает FPlatformMallocCrash::Get().PrintPoolsUsage()
293         Вызывает FPlatformMisc::RequestExit( true, TEXT("LaunchWindowsStartup.ExceptionHandler"))
298   Вызывает TRACE_BOOKMARK(TEXT("WinMain.Exit"))
300   Возвращает ErrorLevel
```

<a id="sym-1455857"></a>

## LaunchWindowsShutdown

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 303 · function

```
void LaunchWindowsShutdown()
```

AST · строки 303–313

```
306 Вызывает FEngineLoop::AppExit()
309 Если (GShouldPauseBeforeExit)
311   Вызывает Sleep(INFINITE)
```

<a id="sym-1455858"></a>

## WinMain

Source/Runtime/Launch/Private/Windows/LaunchWindows.cpp, строка 317 · function

```
int32 WINAPI WinMain(_In_ HINSTANCE hInInstance,_In_opt_ HINSTANCE hPrevInstance,_In_ char * pCmdLine,_In_ int32 nCmdShow)
```

AST с фрагментами · строки 317–342

```
319 Объявляет — int32 Result;
321 Ветка препроцессора — #if USING_INSTRUMENTATION
323   Если (!UE::Sanitizer::RaceDetector::Initialize())
325     Возвращает 1
328   Операция — ON_SCOPE_EXIT { if (!UE::Sanitizer::RaceDetector::Shutdown()) { Result = 1; } }
338 Записывает в Result значение LaunchWindowsStartup(hInInstance, hPrevInstance, pCmdLine, nCmdShow, nullptr)
339 Вызывает LaunchWindowsShutdown()
341 Возвращает Result
```

<a id="sym-1455859"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAndroidEvents,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1455860"></a>

## FAppEventData::FAppEventData

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 40 · function

```
FAppEventData::FAppEventData()
```

AST · строки 40–41

```
40 Инициализирует — : WindowWidth(-1), WindowHeight(-1)
41 Пустое тело функции.
```

<a id="sym-1455861"></a>

## FAppEventData::FAppEventData

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 42 · function

```
FAppEventData::FAppEventData(TFunction<void (void)> CallbackFuncIN)
```

AST · строки 42–43

```
42 Инициализирует — : WindowWidth(-1), WindowHeight(-1), CallbackFunc(MoveTemp(CallbackFuncIN))
43 Пустое тело функции.
```

<a id="sym-1455862"></a>

## FAppEventData::FAppEventData

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 46 · prototype

```
FAppEventData::FAppEventData(ANativeWindow * WindowIn)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455580)

<a id="sym-1455863"></a>

## FAppEventPacket::FAppEventPacket

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 59 · function

```
FAppEventPacket::FAppEventPacket()
```

AST · строки 59–61

```
59 Инициализирует — : State(APP_EVENT_STATE_INVALID)
61 Пустое тело функции.
```

<a id="sym-1455864"></a>

## FAppEventManager::GetInstance

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 67 · prototype

```
FAppEventManager * FAppEventManager::GetInstance()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455324)

<a id="sym-1455865"></a>

## FAppEventManager::Tick

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 69 · prototype

```
void FAppEventManager::Tick()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455329)

<a id="sym-1455866"></a>

## FAppEventManager::EnqueueAppEvent

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 70 · prototype

```
void FAppEventManager::EnqueueAppEvent(EAppEventState InState,FAppEventData && InData=FAppEventData ())
```

[Разбор связанной реализации](symbols-1456.md#sym-1455342)

<a id="sym-1455867"></a>

## FAppEventManager::SetEventHandlerEvent

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 71 · prototype

```
void FAppEventManager::SetEventHandlerEvent(FEvent * InEventHandlerEvent)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455336)

<a id="sym-1455868"></a>

## FAppEventManager::HandleWindowCreated_EventThread

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 73 · prototype

```
void FAppEventManager::HandleWindowCreated_EventThread(void * InWindow)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455334)

Комментарий исходника

```
These are called directly from the android event thread.
```

<a id="sym-1455869"></a>

## FAppEventManager::HandleWindowClosed_EventThread

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 74 · prototype

```
void FAppEventManager::HandleWindowClosed_EventThread()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455335)

<a id="sym-1455870"></a>

## FAppEventManager::IsGamePaused

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 75 · prototype

```
bool FAppEventManager::IsGamePaused()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455344)

<a id="sym-1455871"></a>

## FAppEventManager::IsGameInFocus

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 76 · prototype

```
bool FAppEventManager::IsGameInFocus()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455345)

<a id="sym-1455872"></a>

## FAppEventManager::WaitForEventInQueue

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 77 · prototype

```
bool FAppEventManager::WaitForEventInQueue(EAppEventState InState,double TimeoutSeconds)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455346)

<a id="sym-1455873"></a>

## FAppEventManager::SetEmptyQueueHandlerEvent

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 79 · prototype

```
void FAppEventManager::SetEmptyQueueHandlerEvent(FEvent * InEventHandlerEvent)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455337)

<a id="sym-1455874"></a>

## FAppEventManager::TriggerEmptyQueue

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 80 · prototype

```
void FAppEventManager::TriggerEmptyQueue()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455331)

<a id="sym-1455875"></a>

## FAppEventManager::SetAppIsActive

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 82 · prototype

```
void FAppEventManager::SetAppIsActive(bool bIsActive)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455326)

<a id="sym-1455876"></a>

## FAppEventManager::PauseAudio

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 84 · prototype

```
void FAppEventManager::PauseAudio()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455340)

<a id="sym-1455877"></a>

## FAppEventManager::ResumeAudio

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 85 · prototype

```
void FAppEventManager::ResumeAudio()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455341)

<a id="sym-1455878"></a>

## FAppEventManager::ReleaseMicrophone

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 86 · prototype

```
void FAppEventManager::ReleaseMicrophone(bool shuttingDown)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455330)

<a id="sym-1455879"></a>

## FAppEventManager::GameThreadTicker::GameThreadTicker

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 97 · function

```
FAppEventManager::GameThreadTicker::GameThreadTicker()
```

AST · строки 97–100

```
99 Вызывает FAppEventManager::GetInstance()->ResumePausedGameThread()
```

<a id="sym-1455880"></a>

## FAppEventManager::GameThreadTicker::~GameThreadTicker

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 102 · function

```
FAppEventManager::GameThreadTicker::~GameThreadTicker()
```

AST · строки 102–105

```
104 Вызывает FAppEventManager::GetInstance()->KeepGameThreadPaused()
```

<a id="sym-1455881"></a>

## FAppEventManager::FAppEventManager

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 111 · prototype

```
FAppEventManager::FAppEventManager()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455332)

<a id="sym-1455882"></a>

## FAppEventManager::ResumePausedGameThread

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 113 · prototype

```
void FAppEventManager::ResumePausedGameThread()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455327)

<a id="sym-1455883"></a>

## FAppEventManager::KeepGameThreadPaused

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 114 · prototype

```
void FAppEventManager::KeepGameThreadPaused()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455328)

<a id="sym-1455884"></a>

## FAppEventManager::DequeueAppEvent

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 117 · prototype

```
FAppEventPacket FAppEventManager::DequeueAppEvent()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455343)

<a id="sym-1455885"></a>

## FAppEventManager::ExecWindowCreated

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 119 · prototype

```
void FAppEventManager::ExecWindowCreated()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455338)

<a id="sym-1455886"></a>

## FAppEventManager::ExecWindowResized

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 120 · prototype

```
void FAppEventManager::ExecWindowResized()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455339)

<a id="sym-1455887"></a>

## FAppEventManager::OnScaleFactorChanged

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 122 · prototype

```
void FAppEventManager::OnScaleFactorChanged(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455333)

<a id="sym-1455888"></a>

## IsInAndroidEventThread

Source/Runtime/Launch/Public/Android/AndroidEventManager.h, строка 148 · prototype

```
bool IsInAndroidEventThread()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455571)

<a id="sym-1455889"></a>

## DECLARE_MULTICAST_DELEGATE_SixParams

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE_SixParams(FOnActivityResult,JNIEnv *,jobject,jobject,jint,jint,jobject)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActivityResult,JNIEnv *,jobject,jobject,jint,jint,jobject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:94  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-1455890"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnSafetyNetAttestationResult,bool,const FString &,int32)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSafetyNetAttestationResult,bool,const FString &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1455891"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRouteServiceIntent,const FString &,const FString &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRouteServiceIntent,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1455892"></a>

## FJavaWrapper::FindClassesAndMethods

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 176 · prototype

```
void FJavaWrapper::FindClassesAndMethods(JNIEnv * Env)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455349)

Комментарий исходника

```
Find all known classes and methods
```

<a id="sym-1455893"></a>

## FJavaWrapper::FindClass

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 181 · prototype

```
jclass FJavaWrapper::FindClass(JNIEnv * Env,const ANSICHAR * ClassName,bool bIsOptional)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455352)

Комментарий исходника

```
Helper wrapper functions around the JNIEnv versions with NULL/error handling
```

<a id="sym-1455894"></a>

## FJavaWrapper::FindClassGlobalRef

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 182 · prototype

```
jclass FJavaWrapper::FindClassGlobalRef(JNIEnv * Env,const ANSICHAR * ClassName,bool bIsOptional)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455353)

<a id="sym-1455895"></a>

## FJavaWrapper::FindMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 183 · prototype

```
jmethodID FJavaWrapper::FindMethod(JNIEnv * Env,jclass Class,const ANSICHAR * MethodName,const ANSICHAR * MethodSignature,bool bIsOptional)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455354)

<a id="sym-1455896"></a>

## FJavaWrapper::FindStaticMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 184 · prototype

```
jmethodID FJavaWrapper::FindStaticMethod(JNIEnv * Env,jclass Class,const ANSICHAR * MethodName,const ANSICHAR * MethodSignature,bool bIsOptional)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455355)

<a id="sym-1455897"></a>

## FJavaWrapper::FindField

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 185 · prototype

```
jfieldID FJavaWrapper::FindField(JNIEnv * Env,jclass Class,const ANSICHAR * FieldName,const ANSICHAR * FieldType,bool bIsOptional)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455356)

<a id="sym-1455898"></a>

## FJavaWrapper::CallVoidMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 187 · prototype

```
void FJavaWrapper::CallVoidMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455357)

<a id="sym-1455899"></a>

## FJavaWrapper::CallObjectMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 188 · prototype

```
jobject FJavaWrapper::CallObjectMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455358)

<a id="sym-1455900"></a>

## FJavaWrapper::CallIntMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 189 · prototype

```
int32 FJavaWrapper::CallIntMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455359)

<a id="sym-1455901"></a>

## FJavaWrapper::CallLongMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 190 · prototype

```
int64 FJavaWrapper::CallLongMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455360)

<a id="sym-1455902"></a>

## FJavaWrapper::CallFloatMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 191 · prototype

```
float FJavaWrapper::CallFloatMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455361)

<a id="sym-1455903"></a>

## FJavaWrapper::CallDoubleMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 192 · prototype

```
double FJavaWrapper::CallDoubleMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455362)

<a id="sym-1455904"></a>

## FJavaWrapper::CallBooleanMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 193 · prototype

```
bool FJavaWrapper::CallBooleanMethod(JNIEnv * Env,jobject Object,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455363)

<a id="sym-1455905"></a>

## FJavaWrapper::CallStaticVoidMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 195 · prototype

```
void FJavaWrapper::CallStaticVoidMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455364)

<a id="sym-1455906"></a>

## FJavaWrapper::CallStaticObjectMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 196 · prototype

```
jobject FJavaWrapper::CallStaticObjectMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455365)

<a id="sym-1455907"></a>

## FJavaWrapper::CallStaticIntMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 197 · prototype

```
int32 FJavaWrapper::CallStaticIntMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455366)

<a id="sym-1455908"></a>

## FJavaWrapper::CallStaticLongMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 198 · prototype

```
int64 FJavaWrapper::CallStaticLongMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455367)

<a id="sym-1455909"></a>

## FJavaWrapper::CallStaticFloatMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 199 · prototype

```
float FJavaWrapper::CallStaticFloatMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455368)

<a id="sym-1455910"></a>

## FJavaWrapper::CallStaticDoubleMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 200 · prototype

```
double FJavaWrapper::CallStaticDoubleMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455369)

<a id="sym-1455911"></a>

## FJavaWrapper::CallStaticBooleanMethod

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 201 · prototype

```
bool FJavaWrapper::CallStaticBooleanMethod(JNIEnv * Env,jclass Clazz,jmethodID Method,...)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455370)

<a id="sym-1455912"></a>

## FJavaWrapper::FindGooglePlayMethods

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 215 · prototype

```
void FJavaWrapper::FindGooglePlayMethods(JNIEnv * Env)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455350)

Комментарий исходника

```
Find GooglePlay "game services" classes and methods
```

<a id="sym-1455913"></a>

## FJavaWrapper::FindGooglePlayBillingMethods

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 217 · prototype

```
void FJavaWrapper::FindGooglePlayBillingMethods(JNIEnv * Env)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455351)

Комментарий исходника

```
Find GooglePlay billing classes and methods
```

<a id="sym-1455914"></a>

## FJavaWrapper::SetupEmbeddedCommunication

Source/Runtime/Launch/Public/Android/AndroidJNI.h, строка 220 · prototype

```
void FJavaWrapper::SetupEmbeddedCommunication(JNIEnv * Env)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455517)

Комментарий исходника

```
Setup communication with wrapper apps
```

<a id="sym-1455915"></a>

## FPreInitContext::Cleanup

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 38 · prototype

```
void FPreInitContext::Cleanup()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455821)

<a id="sym-1455916"></a>

## FEngineLoop::FEngineLoop

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 56 · prototype

```
FEngineLoop::FEngineLoop()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455742)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1455917"></a>

## FEngineLoop::~FEngineLoop

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 58 · prototype

```
FEngineLoop::~FEngineLoop()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1455918"></a>

## FEngineLoop::PreInit

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 70 · prototype

```
int32 FEngineLoop::PreInit(int32 ArgC,TCHAR * ArgV[],const TCHAR * AdditionalCommandline=nullptr)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455744)

Комментарий исходника

```
Pre-Initialize the main loop, and generates the commandline from standard ArgC/ArgV from main().

@param ArgC The number of strings in ArgV.
@param ArgV The command line parameters (ArgV[0] is expected to be the executable name).
@param AdditionalCommandLine Optional string to append to the command line (after ArgV is put together).
@return Returns the error level, 0 if successful and > 0 if there were errors.
```

<a id="sym-1455919"></a>

## FEngineLoop::PreInit

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 78 · prototype

```
int32 FEngineLoop::PreInit(const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455771)

Комментарий исходника

```
Pre-Initialize the main loop - parse command line, sets up GIsEditor, etc.

@param CmdLine The command line.
@return The error level; 0 if successful, > 0 if there were errors.
```

<a id="sym-1455920"></a>

## FEngineLoop::PreInitPreStartupScreen

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 81 · prototype

```
int32 FEngineLoop::PreInitPreStartupScreen(const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455758)

Комментарий исходника

```
First part of PreInit.
```

<a id="sym-1455921"></a>

## FEngineLoop::PreInitPostStartupScreen

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 84 · prototype

```
int32 FEngineLoop::PreInitPostStartupScreen(const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455769)

Комментарий исходника

```
Second part of PreInit.
```

<a id="sym-1455922"></a>

## FEngineLoop::LoadPreInitModules

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 87 · prototype

```
void FEngineLoop::LoadPreInitModules()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455774)

Комментарий исходника

```
Load all modules needed before Init.
```

<a id="sym-1455923"></a>

## FEngineLoop::LoadCoreModules

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 90 · prototype

```
bool FEngineLoop::LoadCoreModules()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455772)

Комментарий исходника

```
Load core modules.
```

<a id="sym-1455924"></a>

## FEngineLoop::OverrideProjectModule

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 93 · prototype

```
void FEngineLoop::OverrideProjectModule(const FString & InOriginalProjectModuleName,const FString & InReplacementProjectModuleName)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455743)

Комментарий исходника

```
Allow override of the project module loaded from project file
```

<a id="sym-1455925"></a>

## FEngineLoop::CleanupPreInitContext

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 96 · prototype

```
void FEngineLoop::CleanupPreInitContext()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455773)

Комментарий исходника

```
Clean up PreInit context.
```

<a id="sym-1455926"></a>

## FEngineLoop::LoadStartupCoreModules

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 101 · prototype

```
bool FEngineLoop::LoadStartupCoreModules()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455775)

Комментарий исходника

```
Load all core modules needed at startup time.
```

<a id="sym-1455927"></a>

## FEngineLoop::LoadStartupModules

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 104 · prototype

```
bool FEngineLoop::LoadStartupModules()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455776)

Комментарий исходника

```
Load all modules needed at startup time.
```

<a id="sym-1455928"></a>

## FEngineLoop::Init

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 111 · prototype

```
int32 FEngineLoop::Init()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455779)

Комментарий исходника

```
Initialize the main loop (the rest of the initialization).

@return The error level; 0 if successful, > 0 if there were errors.
```

<a id="sym-1455929"></a>

## FEngineLoop::InitTime

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 114 · prototype

```
void FEngineLoop::InitTime()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455777)

Комментарий исходника

```
Initialize the timing options from the command line.
```

<a id="sym-1455930"></a>

## FEngineLoop::Exit

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 117 · prototype

```
void FEngineLoop::Exit()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455781)

Комментарий исходника

```
Performs shut down.
```

<a id="sym-1455931"></a>

## FEngineLoop::ShouldUseIdleMode

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 120 · prototype

```
bool FEngineLoop::ShouldUseIdleMode() const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455786)

Комментарий исходника

```
Whether the engine should operate in an idle mode that uses no CPU or GPU time.
```

<a id="sym-1455932"></a>

## FEngineLoop::Tick

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 123 · prototype

```
void FEngineLoop::Tick()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455796)

Комментарий исходника

```
Advances the main loop.
```

<a id="sym-1455933"></a>

## FEngineLoop::ClearPendingCleanupObjects

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 126 · prototype

```
void FEngineLoop::ClearPendingCleanupObjects()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455805)

Комментарий исходника

```
Removes references to any objects pending cleanup by deleting them.
```

<a id="sym-1455934"></a>

## FEngineLoop::PostInitRHI

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 131 · prototype

```
void FEngineLoop::PostInitRHI()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455818)

Комментарий исходника

```
RHI post-init initialization
```

<a id="sym-1455935"></a>

## FEngineLoop::PreInitHMDDevice

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 134 · prototype

```
void FEngineLoop::PreInitHMDDevice()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455820)

Комментарий исходника

```
Pre-init HMD device (if necessary).
```

<a id="sym-1455936"></a>

## FEngineLoop::AppInit

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 139 · prototype

```
bool FEngineLoop::AppInit()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455815)

Комментарий исходника

```
Initializes the application.
```

<a id="sym-1455937"></a>

## FEngineLoop::AppInitLoggingOnly

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 142 · prototype

```
void FEngineLoop::AppInitLoggingOnly()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455814)

Комментарий исходника

```
Initializes the application sufficiently far to record a log, but then returns without any further setup.
```

<a id="sym-1455938"></a>

## FEngineLoop::AppPreExit

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 149 · prototype

```
void FEngineLoop::AppPreExit()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455816)

Комментарий исходника

```
Prepares the application for shutdown.

This function is called from within guarded exit code, only during non-error exits.
```

<a id="sym-1455939"></a>

## FEngineLoop::AppExit

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 156 · prototype

```
void FEngineLoop::AppExit()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455817)

Комментарий исходника

```
Shuts down the application.

This function called outside guarded exit code, during all exits (including error exits).
```

<a id="sym-1455940"></a>

## FEngineLoop::AppInitUpToSetupOutputDevices

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 160 · prototype

```
void FEngineLoop::AppInitUpToSetupOutputDevices()
```

[Разбор связанной реализации](symbols-1456.md#sym-1455813)

Комментарий исходника

```
The first part of AppInit, which is shared with AppInitLoggingOnly.
```

<a id="sym-1455941"></a>

## FEngineLoop::ProcessLocalPlayerSlateOperations

Source/Runtime/Launch/Public/LaunchEngineLoop.h, строка 163 · prototype

```
void FEngineLoop::ProcessLocalPlayerSlateOperations() const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455782)

Комментарий исходника

```
Utility function that processes Slate operations.
```

<a id="sym-1455942"></a>

## UAnimSequenceLevelSequenceLink::SetLevelSequence

Source/Runtime/LevelSequence/Private/AnimSequenceLevelSequenceLink.cpp, строка 9 · function

```
void UAnimSequenceLevelSequenceLink::SetLevelSequence(ULevelSequence * InLevelSequence)
```

AST · строки 9–12

```
11 Записывает в PathToLevelSequence значение FSoftObjectPath(InLevelSequence)
```

<a id="sym-1455943"></a>

## UAnimSequenceLevelSequenceLink::ResolveLevelSequence

Source/Runtime/LevelSequence/Private/AnimSequenceLevelSequenceLink.cpp, строка 14 · function

```
ULevelSequence * UAnimSequenceLevelSequenceLink::ResolveLevelSequence()
```

AST · строки 14–18

```
16 Объявляет — UObject *Object = PathToLevelSequence.TryLoad();
17 Возвращает Cast<ULevelSequence>(Object)
```

<a id="sym-1455944"></a>

## UAnimSequenceLevelSequenceLink::UAnimSequenceLevelSequenceLink

Source/Runtime/LevelSequence/Private/AnimSequenceLevelSequenceLink.cpp, строка 21 · function

```
UAnimSequenceLevelSequenceLink::UAnimSequenceLevelSequenceLink(class FObjectInitializer const & ObjectInitializer)
```

AST · строки 21–25

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-1455945"></a>

## UDefaultLevelSequenceInstanceData::PostEditChangeProperty

Source/Runtime/LevelSequence/Private/DefaultLevelSequenceInstanceData.cpp, строка 6 · function

```
void UDefaultLevelSequenceInstanceData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 6–16

```
8 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
10 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDefaultLevelSequenceInstanceData, TransformOriginActor) || PropertyName == GET_MEMBER_NAME_CHECKED(UDefaultLevelSequenceInstanceData, TransformOrigin))
12   Вызывает TransformOriginChangedEvent.Broadcast()
15 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1455946"></a>

## FLegacyLazyObjectPtrFragment::Resolve

Source/Runtime/LevelSequence/Private/LegacyLazyObjectPtrFragment.cpp, строка 15 · function

```
UE::UniversalObjectLocator::FResolveResult FLegacyLazyObjectPtrFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

AST · строки 15–37

```
17 Объявляет — using namespace UE::UniversalObjectLocator;
19 Если (LazyObjectId.IsValid() && Params.Context != nullptr)
21   Объявляет — int32 PIEInstanceID = Params.Context->GetOutermost()->GetPIEInstanceID();
22   Объявляет — FUniqueObjectGuid FixedUpId = PIEInstanceID == -1 ? FUniqueObjectGuid(LazyObjectId) : FUniqueObjectGuid(LazyObjectId).FixupForPIE(PIEInstanceID);
24   Если (PIEInstanceID != -1 && FixedUpId == LazyObjectId)
26     Возвращает FResolveResult()
29   Объявляет — FLazyObjectPtr LazyPtr;
30   Записывает в LazyPtr значение FixedUpId
32   Возвращает FResolveResultData(LazyPtr.Get())
36 Возвращает FResolveResult()
```

<a id="sym-1455947"></a>

## FLegacyLazyObjectPtrFragment::Initialize

Source/Runtime/LevelSequence/Private/LegacyLazyObjectPtrFragment.cpp, строка 39 · function

```
UE::UniversalObjectLocator::FInitializeResult FLegacyLazyObjectPtrFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

AST · строки 39–46

```
41 Объявляет — using namespace UE::UniversalObjectLocator;
44 Вызывает checkNoEntry()
45 Возвращает FInitializeResult::Failure()
```

<a id="sym-1455948"></a>

## FLegacyLazyObjectPtrFragment::ToString

Source/Runtime/LevelSequence/Private/LegacyLazyObjectPtrFragment.cpp, строка 48 · function

```
void FLegacyLazyObjectPtrFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-1455949"></a>

## FLegacyLazyObjectPtrFragment::TryParseString

Source/Runtime/LevelSequence/Private/LegacyLazyObjectPtrFragment.cpp, строка 53 · function

```
UE::UniversalObjectLocator::FParseStringResult FLegacyLazyObjectPtrFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

AST · строки 53–57

```
56 Возвращает UE::UniversalObjectLocator::FParseStringResult().Failure(FText())
```

<a id="sym-1455950"></a>

## FLegacyLazyObjectPtrFragment::ComputePriority

Source/Runtime/LevelSequence/Private/LegacyLazyObjectPtrFragment.cpp, строка 59 · function

```
uint32 FLegacyLazyObjectPtrFragment::ComputePriority(const UObject * ObjectToReference,const UObject * Context)
```

AST · строки 59–63

```
62 Возвращает 0
```

<a id="sym-1455951"></a>

## GetTypeHash

Source/Runtime/LevelSequence/Private/LegacyLazyObjectPtrFragment.h, строка 23 · function

```
uint32 GetTypeHash(const FLegacyLazyObjectPtrFragment & A)
```

Возвращает результат GetTypeHash с аргументами A.LazyObjectId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает GetTypeHash(A.LazyObjectId)
```

<a id="sym-1455952"></a>

## operator ==

Source/Runtime/LevelSequence/Private/LegacyLazyObjectPtrFragment.h, строка 28 · function

```
bool operator ==(const FLegacyLazyObjectPtrFragment & A,const FLegacyLazyObjectPtrFragment & B)
```

Результат определяет оператор == для левого операнда A.LazyObjectId и правого операнда B.LazyObjectId.

AST · строки 28–31

```
30 Возвращает A.LazyObjectId == B.LazyObjectId
```

<a id="sym-1455953"></a>

## FLegacyLazyObjectPtrFragment::Resolve

Source/Runtime/LevelSequence/Private/LegacyLazyObjectPtrFragment.h, строка 33 · prototype

```
UE::UniversalObjectLocator::FResolveResult FLegacyLazyObjectPtrFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455946)

<a id="sym-1455954"></a>

## FLegacyLazyObjectPtrFragment::Initialize

Source/Runtime/LevelSequence/Private/LegacyLazyObjectPtrFragment.h, строка 34 · prototype

```
UE::UniversalObjectLocator::FInitializeResult FLegacyLazyObjectPtrFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455947)

<a id="sym-1455955"></a>

## FLegacyLazyObjectPtrFragment::ToString

Source/Runtime/LevelSequence/Private/LegacyLazyObjectPtrFragment.h, строка 35 · prototype

```
void FLegacyLazyObjectPtrFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-1456.md#sym-1455948)

<a id="sym-1455956"></a>

## FLegacyLazyObjectPtrFragment::TryParseString

Source/Runtime/LevelSequence/Private/LegacyLazyObjectPtrFragment.h, строка 36 · prototype

```
UE::UniversalObjectLocator::FParseStringResult FLegacyLazyObjectPtrFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455949)

<a id="sym-1455957"></a>

## FLegacyLazyObjectPtrFragment::ComputePriority

Source/Runtime/LevelSequence/Private/LegacyLazyObjectPtrFragment.h, строка 38 · prototype

```
uint32 FLegacyLazyObjectPtrFragment::ComputePriority(const UObject * Object,const UObject * Context)
```

[Разбор связанной реализации](symbols-1456.md#sym-1455950)

<a id="sym-1455958"></a>

## ULevelSequence::ULevelSequence

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 96 · function

```
ULevelSequence::ULevelSequence(const FObjectInitializer & ObjectInitializer)
```

AST · строки 96–101

```
97 Инициализирует — : Super(ObjectInitializer) , MovieScene(nullptr)
100 Записывает в bParentContextsAreSignificant значение true
```

<a id="sym-1455959"></a>

## ULevelSequence::Initialize

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 103 · function

```
void ULevelSequence::Initialize()
```

AST · строки 103–131

```
105 Записывает в MovieScene значение NewObject<UMovieScene>(this, NAME_None, RF_Transactional)
107 Объявляет — const bool bFrameLocked = CVarDefaultLockEngineToDisplayRate.GetValueOnGameThread() != 0;
109 Вызывает MovieScene->SetEvaluationType( bFrameLocked ? EMovieSceneEvaluationType::FrameLocked : EMovieSceneEvaluationType::WithSubFrames )
111 Объявляет — FFrameRate TickResolution(60000, 1);
112 Вызывает TryParseString(TickResolution, *CVarDefaultTickResolution.GetValueOnGameThread())
113 Вызывает MovieScene->SetTickResolutionDirectly(TickResolution)
115 Объявляет — FFrameRate DisplayRate(30, 1);
116 Вызывает TryParseString(DisplayRate, *CVarDefaultDisplayRate.GetValueOnGameThread())
117 Вызывает MovieScene->SetDisplayRate(DisplayRate)
119 Объявляет — int32 ClockSource = CVarDefaultClockSource.GetValueOnGameThread();
120 Вызывает MovieScene->SetClockSource((EUpdateClockSource)ClockSource)
122 Ветка препроцессора — #if WITH_EDITOR
123   Объявляет — UMovieSceneMetaData* MetaData = FindOrAddMetaData<UMovieSceneMetaData>();
124   Вызывает MetaData->SetCreated(FDateTime::UtcNow())
126   Если (MetaData->GetAuthor().IsEmpty())
128     Вызывает MetaData->SetAuthor(FApp::GetSessionOwner())
```

<a id="sym-1455960"></a>

## ULevelSequence::MakeSpawnableTemplateFromInstance

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 133 · function

```
UObject * ULevelSequence::MakeSpawnableTemplateFromInstance(UObject & InSourceObject,FName ObjectName)
```

Возвращает результат MovieSceneHelpers::MakeSpawnableTemplateFromInstance с аргументами InSourceObject, MovieScene, ObjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает MovieSceneHelpers::MakeSpawnableTemplateFromInstance(InSourceObject, MovieScene, ObjectName)
```

<a id="sym-1455961"></a>

## ULevelSequence::CanAnimateObject

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 138 · function

```
bool ULevelSequence::CanAnimateObject(UObject & InObject) const
```

AST · строки 138–141

```
140 Возвращает InObject.IsA<AActor>() || InObject.IsA<UActorComponent>() || InObject.IsA<UAnimInstance>()
```

<a id="sym-1455962"></a>

## ULevelSequence::IsTrackSupportedImpl

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 145 · function

```
ETrackSupport ULevelSequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

AST · строки 145–169

```
147 Если (InTrackClass == UMovieScene3DAttachTrack::StaticClass() || InTrackClass == UMovieScene3DPathTrack::StaticClass() || InTrackClass == UMovieSceneAudioTrack::StaticClass() || InTrackClass == UMovieSceneCameraCutTrack::StaticClass() || InTrackClass == UMovieSceneCinematicShotTrack::StaticClass() || InTrackClass == UMovieSceneEventTrack::StaticClass() || InTrackClass == UMovieSceneFadeTrack::StaticClass() || InTrackClass == UMovieSceneLevelVisibilityTrack::StaticClass() || InTrackClass == UMovieSceneDataLayerTrack::StaticClass() || InTrackClass == UMovieSceneMaterialParameterCollectionTrack::StaticClass() || InTrackClass == UMovieSceneSkeletalAnimationTrack::StaticClass() || InTrackClass == UMovieSceneSlomoTrack::StaticClass() || InTrackClass == UMovieSceneSpawnTrack::StaticClass() || InTrackClass == UMovieSceneSubTrack::StaticClass() || InTrackClass == UMovieSceneCVarTrack::StaticClass() || InTrackClass == UMovieSceneBindingLifetimeTrack::StaticClass() || InTrackClass == UMovieSceneTimeWarpTrack::StaticClass())
165   Возвращает ETrackSupport::Supported
168 Возвращает Super::IsTrackSupportedImpl(InTrackClass)
```

<a id="sym-1455963"></a>

## ULevelSequence::IsFilterSupportedImpl

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 171 · function

```
bool ULevelSequence::IsFilterSupportedImpl(const FString & InFilterName) const
```

AST · строки 171–204

```
173 Объявляет — static const TArray<FString> SupportedFilters = { TEXT("Audio"), TEXT("Camera"), TEXT("CameraCut"), TEXT("CinematicShot"), TEXT("Condition"), TEXT("ControlRigControl"), TEXT("DataLayer"), TEXT("Event"), TEXT("Fade"), TEXT("Folder"), TEXT("Keyed"), TEXT("Group"), TEXT("Level"), TEXT("LevelVisibility"), TEXT("Light"), TEXT("LiveLink"), TEXT("Media"), TEXT("Niagara"), TEXT("Particle"), TEXT("Selected"), TEXT("SelectedAnimLayersFilter"), TEXT("SelectedControlRigControl"), TEXT("SkeletalMesh"), TEXT("StickySelection"), TEXT("Subsequence"), TEXT("TimeDilation"), TEXT("TimeWarp"), TEXT("Unbound") };
203 Возвращает SupportedFilters.Contains(InFilterName)
```

<a id="sym-1455964"></a>

## ULevelSequence::GetAssetRegistryTags

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 206 · function

```
void ULevelSequence::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 206–211

```
208 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
209 Вызывает Super::GetAssetRegistryTags(OutTags)
210 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1455965"></a>

## ULevelSequence::GetAssetRegistryTags

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 213 · function

```
void ULevelSequence::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 213–240

```
215 Ветка препроцессора — #if WITH_EDITORONLY_DATA
216   Если (DirectorBlueprint)
218     Вызывает DirectorBlueprint->GetAssetRegistryTags(Context)
222 Перебор — for (UObject* MetaData : MetaDataObjects)
224   Объявляет — IMovieSceneMetaDataInterface* MetaDataInterface = Cast<IMovieSceneMetaDataInterface>(MetaData);
225   Если (MetaDataInterface)
227     Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
228     Объявляет — TArray<UObject::FAssetRegistryTag> DeprecatedFunctionTags;
229     Вызывает MetaDataInterface->ExtendAssetRegistryTags(DeprecatedFunctionTags)
230     Перебор — for (UObject::FAssetRegistryTag& Tag : DeprecatedFunctionTags)
232       Вызывает Context.AddTag(MoveTemp(Tag))
234     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
235     Вызывает MetaDataInterface->ExtendAssetRegistryTags(Context)
239 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1455966"></a>

## ULevelSequence::GetAssetRegistryTagMetadata

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 242 · function

```
void ULevelSequence::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 242–254

```
244 Перебор — for (UObject* MetaData : MetaDataObjects)
246   Объявляет — IMovieSceneMetaDataInterface* MetaDataInterface = Cast<IMovieSceneMetaDataInterface>(MetaData);
247   Если (MetaDataInterface)
249     Вызывает MetaDataInterface->ExtendAssetRegistryTagMetaData(OutMetadata)
253 Вызывает Super::GetAssetRegistryTagMetadata(OutMetadata)
```

<a id="sym-1455967"></a>

## ULevelSequence::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 256 · function

```
void ULevelSequence::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

AST · строки 256–262

```
258 Вызывает Super::ThreadedPostLoadAssetRegistryTagsOverride(Context)
261 Вызывает UBlueprint::PostLoadBlueprintAssetRegistryTags(Context)
```

<a id="sym-1455968"></a>

## PurgeLegacyBlueprints

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 264 · function

```
void PurgeLegacyBlueprints(UObject * InObject,UPackage * Package)
```

AST · строки 264–317

```
266 Если (UBlueprint* BP = Cast<UBlueprint>(InObject))
268   Объявляет — UPackage* TransientPackage = GetTransientPackage();
271   Объявляет — FString OldName = BP->GetName();
273   Вызывает BP->ClearFlags(RF_Public)
274   Вызывает BP->SetFlags(RF_Transient)
275   Вызывает BP->RemoveFromRoot()
277   Объявляет — FName NewName = MakeUniqueObjectName(TransientPackage, UBlueprint::StaticClass(), *FString::Printf(TEXT("DEAD_SPAWNABLE_BLUEPRINT_%s"), *BP->GetName()));
278   Вызывает BP->Rename(*NewName.ToString(), GetTransientPackage(), REN_NonTransactional | REN_DoNotDirty)
280   Вызывает UE_LOGF(LogLevelSequence, Log, "Discarding blueprint '%ls' from package '%ls'.", *OldName, *Package->GetName())
283   Если (BP->GeneratedClass)
285     Объявляет — FName OldName = BP->GeneratedClass->GetFName();
286     Объявляет — UObject* OldOuter = BP->GeneratedClass->GetOuter();
287     Объявляет — UClass* SuperClass = BP->GeneratedClass->GetSuperClass();
289     Если (UObject* ClassDefaultObject = BP->GeneratedClass->GetDefaultObject(false))
291       Вызывает ClassDefaultObject->ClearFlags(RF_Public)
292       Вызывает ClassDefaultObject->SetFlags(RF_Transient)
293       Вызывает ClassDefaultObject->RemoveFromRoot()
296     Вызывает BP->GeneratedClass->ClearFlags(RF_Public)
297     Вызывает BP->GeneratedClass->SetFlags(RF_Transient)
298     Обновляет BP->GeneratedClass->ClassFlags операцией |= с CLASS_Deprecated
299     Вызывает BP->GeneratedClass->RemoveFromRoot()
301     Объявляет — FName NewName = MakeUniqueObjectName(TransientPackage, BP->GeneratedClass, *FString::Printf(TEXT("DEAD_SPAWNABLE_BP_CLASS_%s_C"), *BP->GeneratedClass->ClassGeneratedBy->GetName()));
302     Вызывает BP->GeneratedClass->Rename(*NewName.ToString(), GetTransientPackage(), REN_DoNotDirty | REN_NonTransactional)
304     Если (SuperClass)
306       Объявляет — UObjectRedirector* Redirector = NewObject<UObjectRedirector>(OldOuter, OldName);
307       Записывает в Redirector->DestinationObject значение SuperClass
309       Вызывает UE_LOGF(LogLevelSequence, Log, "Discarding generated class '%ls' from package '%ls'. Replacing with redirector to '%ls'", *OldName.ToString(), *Package->GetName(), *SuperClass->GetName())
311     Иначе
313       Вызывает UE_LOGF(LogLevelSequence, Log, "Discarding generated class '%ls' from package '%ls'. Unable to create redirector due to no super class.", *OldName.ToString(), *Package->GetName())
```

<a id="sym-1455969"></a>

## ULevelSequence::PostDuplicate

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 320 · function

```
void ULevelSequence::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 320–352

```
322 Вызывает Super::PostDuplicate(bDuplicateForPIE)
324 Ветка препроцессора — #if WITH_EDITORONLY_DATA
325   Если (DirectorBlueprint)
327     Записывает в DirectorClass значение DirectorBlueprint->GeneratedClass.Get()
330     Вызывает DirectorBlueprint->OnCompiled().RemoveAll(this)
331     Вызывает DirectorBlueprint->OnCompiled().AddUObject(this, &ULevelSequence::OnDirectorRecompiled)
333   Иначе
335     Записывает в DirectorClass значение nullptr
339 Ветка препроцессора — #if WITH_EDITOR
340   Если (PostDuplicateEvent.IsBound())
342     Вызывает PostDuplicateEvent.Execute(this)
346 Ветка препроцессора — #if WITH_EDITOR
347   Объявляет — UMovieSceneMetaData* MetaData = FindOrAddMetaData<UMovieSceneMetaData>();
348   Вызывает MetaData->SetCreated(FDateTime::UtcNow())
349   Вызывает MetaData->SetAuthor(FApp::GetSessionOwner())
350   Вызывает MetaData->SetNotes(FString())
```

<a id="sym-1455970"></a>

## ULevelSequence::PostLoad

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 354 · function

```
void ULevelSequence::PostLoad()
```

AST · строки 354–487

```
356 Вызывает Super::PostLoad()
358 Ветка препроцессора — #if WITH_EDITOR
359   Если (MovieScene)
363     Объявляет — TSet<FGuid> ValidObjectBindings;
364     Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
366       Вызывает ValidObjectBindings.Add(MovieScene->GetSpawnable(Index).GetGuid())
368     Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
370       Вызывает ValidObjectBindings.Add(MovieScene->GetPossessable(Index).GetGuid())
373     Вызывает BindingReferences.RemoveInvalidBindings(ValidObjectBindings)
376   Если (!DirectorBlueprint)
378     Объявляет — UBlueprint* PhantomDirector = FindObject<UBlueprint>(this, TEXT("SequenceDirector"));
379     Если (!ensureMsgf(!PhantomDirector, TEXT("Phantom sequence director found in sequence '%s' which has a nullptr DirectorBlueprint. Re-assigning to prevent future crash."), *GetName()))
381       Записывает в DirectorBlueprint значение PhantomDirector
385   Если (DirectorBlueprint)
387     Вызывает DirectorBlueprint->ClearFlags(RF_Standalone)
390     Вызывает DirectorBlueprint->OnCompiled().RemoveAll(this)
391     Вызывает DirectorBlueprint->OnCompiled().AddUObject(this, &ULevelSequence::OnDirectorRecompiled)
393     Объявляет — const int32 RenameFlags = REN_AllowPackageLinkerMismatch | REN_NonTransactional | REN_DoNotDirty | REN_DontCreateRedirectors;
394     Если (DirectorBlueprint->Rename(*GetDirectorBlueprintName(), nullptr, (RenameFlags | REN_Test)))
396       Вызывает DirectorBlueprint->Rename(*GetDirectorBlueprintName(), nullptr, RenameFlags)
400   Если (MovieScene)
402     Объявляет — TSet<FGuid> InvalidSpawnables;
404     Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
406       Объявляет — FMovieSceneSpawnable& Spawnable = MovieScene->GetSpawnable(Index);
407       Если (!Spawnable.GetObjectTemplate())
409         Если (Spawnable.GeneratedClass_DEPRECATED && Spawnable.GeneratedClass_DEPRECATED->ClassGeneratedBy)
411           Объявляет — const FName TemplateName = MakeUniqueObjectName(MovieScene, UObject::StaticClass(), Spawnable.GeneratedClass_DEPRECATED->ClassGeneratedBy->GetFName());
413           Объявляет — UObject* NewTemplate = NewObject<UObject>(MovieScene, Spawnable.GeneratedClass_DEPRECATED->GetSuperClass(), TemplateName);
414           Если (NewTemplate)
416             Вызывает Spawnable.CopyObjectTemplate(*NewTemplate, *this)
421       Если (!Spawnable.GetObjectTemplate())
423         Вызывает InvalidSpawnables.Add(Spawnable.GetGuid())
424         Вызывает UE_LOGF(LogLevelSequence, Warning, "Spawnable '%ls' with ID '%ls' does not have a valid object template", *Spawnable.GetName(), *Spawnable.GetGuid().ToString())
429   Если (GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::PurgeSpawnableBlueprints)
433     Объявляет — UPackage* Package = GetOutermost();
434     Объявляет — TArray<UObject*> PackageSubobjects;
435     Вызывает GetObjectsWithOuter(Package, PackageSubobjects, EGetObjectsFlags::None)
436     Перебор — for (UObject* ObjectInPackage : PackageSubobjects)
438       Вызывает PurgeLegacyBlueprints(ObjectInPackage, Package)
443   Перебор — for (TPair<FGuid, FLevelSequenceLegacyObjectReference>& Pair : ObjectReferences_DEPRECATED.Map)
445     Если (Pair.Value.ObjectId.IsValid())
447       Объявляет — FUniversalObjectLocator NewLocator;
448       Вызывает NewLocator.AddFragment<FLegacyLazyObjectPtrFragment>(Pair.Value.ObjectId.GetGuid())
449       Вызывает BindingReferences.FMovieSceneBindingReferences::AddBinding(Pair.Key, MoveTemp(NewLocator))
451     Иначе
451       Если (Pair.Value.ObjectPath.Len() > 0)
453         Объявляет — FUniversalObjectLocator NewLocator;
454         Вызывает NewLocator.AddFragment<FSubObjectLocator>(Pair.Value.ObjectPath)
455         Вызывает BindingReferences.FMovieSceneBindingReferences::AddBinding(Pair.Key, MoveTemp(NewLocator))
458   Вызывает ObjectReferences_DEPRECATED.Map.Empty()
460   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::LevelSequenceUpgradeDynamicBindings)
462     Объявляет — bool bConvertedDynamicBinding = ConvertOldSpawnables();
464     Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
466       Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
467       Если (Possessable.DynamicBinding_DEPRECATED.Function)
469         Записывает в bConvertedDynamicBinding значение true
470         Вызывает ConvertDynamicBindingPossessable(Possessable)
473     Если (bConvertedDynamicBinding && FixupDynamicBindingsEvent.IsBound())
475       Если (!GetPackage()->GetHasBeenEndLoaded())
477         Вызывает FCoreUObjectDelegates::OnEndLoadPackage.AddUObject(this, &ULevelSequence::OnEndLoadPackage)
479       Иначе
481         Вызывает FixupDynamicBindingsEvent.Broadcast(this)
```

<a id="sym-1455971"></a>

## ULevelSequence::OnEndLoadPackage

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 490 · function

```
void ULevelSequence::OnEndLoadPackage(const FEndLoadPackageContext & Context)
```

AST · строки 490–498

```
492 Вызывает FCoreUObjectDelegates::OnEndLoadPackage.RemoveAll(this)
494 Если (FixupDynamicBindingsEvent.IsBound())
496   Вызывает FixupDynamicBindingsEvent.Broadcast(this)
```

<a id="sym-1455972"></a>

## ULevelSequence::ConvertOldSpawnables

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 501 · function

```
bool ULevelSequence::ConvertOldSpawnables()
```

AST · строки 501–589

```
503 Объявляет — bool bConvertedDynamicBinding = false;
504 Цикл с условием — while (MovieScene->GetSpawnableCount() > 0)
506   Объявляет — FMovieSceneSpawnable& Spawnable = MovieScene->GetSpawnable(0);
508   Объявляет — FMovieScenePossessable* CreatedPossessable = nullptr;
510   Объявляет — UObject* ObjectToConvert = Spawnable.GetObjectTemplate();
512   Объявляет — UClass* CustomBindingType = nullptr;
513   Если (Spawnable.DynamicBinding_DEPRECATED.Function)
515     Записывает в CustomBindingType значение UMovieSceneSpawnableDirectorBlueprintBinding::StaticClass()
517   Иначе
520     Объявляет — static TArray<const TSubclassOf<UMovieSceneCustomBinding>> CachedCustomBindingTypes;
521     Объявляет — static bool CustomBindingTypesCached = false;
522     Если (!CustomBindingTypesCached)
524       Записывает в CustomBindingTypesCached значение true
525       Вызывает MovieSceneHelpers::GetPrioritySortedCustomBindingTypes(CachedCustomBindingTypes)
528     Перебор — for (const TSubclassOf<UMovieSceneCustomBinding>& CandidateCustomBindingType : CachedCustomBindingTypes)
530       Если (CandidateCustomBindingType && CandidateCustomBindingType->IsChildOf(UMovieSceneSpawnableBindingBase::StaticClass()) && CandidateCustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->SupportsBindingCreationFromObject(Spawnable.GetObjectTemplate()))
532         Записывает в CustomBindingType значение CandidateCustomBindingType
533         Выходит из ближайшего цикла или switch — break;
538   Если (!CustomBindingType)
540     Вызывает UE_LOGF(LogLevelSequence, Warning, "Could not upgrade Spawnable '%ls' with ID '%ls'", *Spawnable.GetName(), *Spawnable.GetGuid().ToString())
541     Выходит из ближайшего цикла или switch — break;
544   Объявляет — UMovieSceneCustomBinding* NewCustomBinding = CustomBindingType->GetDefaultObject<UMovieSceneCustomBinding>()->CreateNewCustomBinding(ObjectToConvert, *MovieScene);
546   Если (!NewCustomBinding)
548     Вызывает UE_LOGF(LogLevelSequence, Warning, "Could not upgrade Spawnable '%ls' with ID '%ls'", *Spawnable.GetName(), *Spawnable.GetGuid().ToString())
549     Выходит из ближайшего цикла или switch — break;
552   Если (UMovieSceneSpawnableDirectorBlueprintBinding* DirectorBlueprintBinding = Cast<UMovieSceneSpawnableDirectorBlueprintBinding>(NewCustomBinding))
555     Записывает в DirectorBlueprintBinding->DynamicBinding значение Spawnable.DynamicBinding_DEPRECATED
556     Записывает в bConvertedDynamicBinding значение true
558   Иначе
558     Если (UMovieSceneSpawnableActorBinding* SpawnableActorBinding = Cast<UMovieSceneSpawnableActorBinding>(NewCustomBinding))
560       Записывает в SpawnableActorBinding->bNetAddressableName значение Spawnable.bNetAddressableName
561       Записывает в SpawnableActorBinding->LevelName значение Spawnable.LevelName
562       Записывает в SpawnableActorBinding->bContinuouslyRespawn значение Spawnable.bContinuouslyRespawn
563       Записывает в SpawnableActorBinding->SpawnOwnership значение Spawnable.GetSpawnOwnership()
566   Объявляет — FString PossessableName = Spawnable.GetName();
567   Объявляет — FGuid SpawnableGuid = Spawnable.GetGuid();
569   Объявляет — FMovieScenePossessable NewPossessable(PossessableName, NewCustomBinding->GetBoundObjectClass());
571   Вызывает NewPossessable.SetGuid(SpawnableGuid)
573   Если (FMovieSceneBinding* SpawnableBinding = MovieScene->FindBinding(SpawnableGuid))
576     Объявляет — FMovieSceneBinding PossessableBinding = *SpawnableBinding;
578     Вызывает BindingReferences.AddOrReplaceBinding(SpawnableGuid, NewCustomBinding, 0)
581     Если (MovieScene->RemoveSpawnable(SpawnableGuid))
584       Вызывает MovieScene->AddPossessable(NewPossessable, PossessableBinding)
588 Возвращает bConvertedDynamicBinding
```

<a id="sym-1455973"></a>

## ULevelSequence::ConvertDynamicBindingPossessable

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 591 · function

```
void ULevelSequence::ConvertDynamicBindingPossessable(FMovieScenePossessable & Possessable)
```

AST · строки 591–628

```
593 Объявляет — UMovieSceneReplaceableDirectorBlueprintBinding* NewCustomBinding = nullptr;
595 Объявляет — const FName InstancedBindingName = MakeUniqueObjectName(MovieScene, UObject::StaticClass(), *FString(Possessable.GetName() + TEXT("_CustomBinding")));
596 Записывает в NewCustomBinding значение NewObject<UMovieSceneReplaceableDirectorBlueprintBinding>(MovieScene, UMovieSceneReplaceableDirectorBlueprintBinding::StaticClass(), InstancedBindingName, RF_Transactional)
598 Если (!NewCustomBinding)
600   Завершает вызов без значения
603 Если (UMovieSceneReplaceableDirectorBlueprintBinding* DirectorBlueprintBinding = Cast<UMovieSceneReplaceableDirectorBlueprintBinding>(NewCustomBinding))
606   Записывает в DirectorBlueprintBinding->DynamicBinding значение Possessable.DynamicBinding_DEPRECATED
607   Записывает в Possessable.DynamicBinding_DEPRECATED значение FMovieSceneDynamicBinding()
612 Вызывает BindingReferences.RemoveBinding(Possessable.GetGuid())
613 Вызывает BindingReferences.AddOrReplaceBinding(Possessable.GetGuid(), NewCustomBinding, 0)
616 Объявляет — UMovieSceneBindingLifetimeTrack* BindingLifetimeTrack = Cast<UMovieSceneBindingLifetimeTrack>(MovieScene->FindTrack(UMovieSceneBindingLifetimeTrack::StaticClass(), Possessable.GetGuid(), NAME_None));
617 Если (!BindingLifetimeTrack)
619   Записывает в BindingLifetimeTrack значение Cast<UMovieSceneBindingLifetimeTrack>(MovieScene->AddTrack(UMovieSceneBindingLifetimeTrack::StaticClass(), Possessable.GetGuid()))
622 Если (BindingLifetimeTrack && BindingLifetimeTrack->GetAllSections().IsEmpty())
624   Объявляет — UMovieSceneBindingLifetimeSection* BindingLifetimeSection = Cast<UMovieSceneBindingLifetimeSection>(BindingLifetimeTrack->CreateNewSection());
625   Вызывает BindingLifetimeSection->SetRange(TRange<FFrameNumber>::All())
626   Вызывает BindingLifetimeTrack->AddSection(*BindingLifetimeSection)
```

<a id="sym-1455974"></a>

## ULevelSequence::DeclareConstructClasses

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 633 · function

```
void ULevelSequence::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 633–639

```
635 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
636 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UObjectRedirector::StaticClass()))
637 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UMovieSceneSpawnableActorBinding::StaticClass()))
638 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UMovieSceneSpawnableDirectorBlueprintBinding::StaticClass()))
```

<a id="sym-1455975"></a>

## ULevelSequence::PostInitProperties

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 642 · function

```
void ULevelSequence::PostInitProperties()
```

Передаёт управление Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 642–645

```
644 Вызывает Super::PostInitProperties()
```

<a id="sym-1455976"></a>

## ULevelSequence::Rename

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 647 · function

```
bool ULevelSequence::Rename(const TCHAR * NewName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 647–659

```
649 Объявляет — bool bRetVal = Super::Rename(NewName, NewOuter, Flags);
651 Ветка препроцессора — #if WITH_EDITOR
652   Если (DirectorBlueprint)
654     Обновляет bRetVal операцией &= с DirectorBlueprint->Rename(*GetDirectorBlueprintName(), this, Flags)
658 Возвращает bRetVal
```

<a id="sym-1455977"></a>

## ULevelSequence::BindPossessableObject

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 661 · function

```
void ULevelSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

AST · строки 661–667

```
663 Если (Context)
665   Вызывает BindingReferences.AddBinding(ObjectId, &PossessedObject, Context)
```

<a id="sym-1455978"></a>

## ULevelSequence::CanPossessObject

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 669 · function

```
bool ULevelSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 669–672

```
671 Возвращает true
```

<a id="sym-1455979"></a>

## ULevelSequence::LocateBoundObjects

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 674 · function

```
void ULevelSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,const FLevelSequenceBindingReference::FResolveBindingParams & InResolveBindingParams,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 674–687

```
676 Объявляет — using namespace UE::UniversalObjectLocator;
678 Объявляет — TResolveParamsWithBuffer<128> ResolveParams;
680 Вызывает ResolveParams.AddParameter(FActorLocatorFragmentResolveParameter::ParameterType, InResolveBindingParams.StreamingWorld, InResolveBindingParams.WorldPartitionResolveData ? InResolveBindingParams.WorldPartitionResolveData->ContainerID : FActorContainerID(), InResolveBindingParams.WorldPartitionResolveData ? InResolveBindingParams.WorldPartitionResolveData->SourceWorldAssetPath : InResolveBindingParams.StreamedLevelAssetPath )
686 Вызывает LocateBoundObjects(ObjectId, ResolveParams, nullptr, OutObjects)
```

<a id="sym-1455980"></a>

## ULevelSequence::FindBindingFromObject

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 689 · function

```
FGuid ULevelSequence::FindBindingFromObject(UObject * InObject,UObject * Context) const
```

AST с фрагментами · строки 689–694

```
691 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return UMovieSceneSequence::FindBindingFromObject(InObject, Context);
693 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1455981"></a>

## ULevelSequence::FindBindingFromObject

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 697 · function

```
FGuid ULevelSequence::FindBindingFromObject(UObject * InObject,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 697–708

```
699 Если (InObject)
701   Если (FMovieSceneEvaluationState* EvaluationState = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
703     Объявляет — FMovieSceneSequenceID SequenceID = EvaluationState->FindSequenceId(this);
704     Возвращает EvaluationState->FindCachedObjectId(*InObject, SequenceID, SharedPlaybackState)
707 Возвращает FGuid()
```

<a id="sym-1455982"></a>

## ULevelSequence::GatherExpiredObjects

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 710 · function

```
void ULevelSequence::GatherExpiredObjects(const FMovieSceneObjectCache & InObjectCache,TArray<FGuid> & OutInvalidIDs) const
```

AST · строки 710–752

```
712 Объявляет — using namespace UE::UniversalObjectLocator;
714 Объявляет — TArrayView<const FMovieSceneBindingReference> References = BindingReferences.GetAllReferences();
715 Цикл — for (int32 Index = 0; Index < References.Num(); ++Index)
717   Объявляет — const FMovieSceneBindingReference& Reference = References[Index];
719   Если (Reference.Locator.GetLastFragmentTypeHandle() == FAnimInstanceLocatorFragment::FragmentType)
722     Объявляет — EAnimInstanceLocatorFragmentType LocatorType = EAnimInstanceLocatorFragmentType::AnimInstance;
723     Если (const FAnimInstanceLocatorFragment* AnimFragment = Reference.Locator.GetLastFragment()->GetPayloadAs(FAnimInstanceLocatorFragment::FragmentType))
725       Записывает в LocatorType значение AnimFragment->Type
728     Перебор — for (TWeakObjectPtr<> WeakObject : InObjectCache.IterateBoundObjects(Reference.ID))
730       Объявляет — UAnimInstance* AnimInstance = Cast<UAnimInstance>(WeakObject.Get());
731       Объявляет — UAnimInstance* AnimInstanceToTest = nullptr;
732       Если (AnimInstance && AnimInstance->GetOwningComponent())
735         Записывает в AnimInstanceToTest значение LocatorType == EAnimInstanceLocatorFragmentType::PostProcessAnimInstance ? AnimInstance->GetOwningComponent()->GetPostProcessInstance() : AnimInstance->GetOwningComponent()->GetAnimInstance()
739       Если (!AnimInstance || !AnimInstance->GetOwningComponent() || AnimInstanceToTest != AnimInstance)
741         Вызывает OutInvalidIDs.Add(Reference.ID)
746     Цикл с условием — while (Index < References.Num()-1 && References[Index+1].ID == Reference.ID)
748       Операция — ++Index
```

<a id="sym-1455983"></a>

## ULevelSequence::GetMovieScene

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 754 · function

```
UMovieScene * ULevelSequence::GetMovieScene() const
```

AST · строки 754–757

```
756 Возвращает MovieScene
```

<a id="sym-1455984"></a>

## ULevelSequence::GetParentObject

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 759 · function

```
UObject * ULevelSequence::GetParentObject(UObject * Object) const
```

AST · строки 759–775

```
761 Если (UActorComponent* Component = Cast<UActorComponent>(Object))
763   Возвращает Component->GetOwner()
766 Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Object))
768   Если (AnimInstance->GetWorld())
770     Возвращает AnimInstance->GetOwningComponent()
774 Возвращает nullptr
```

<a id="sym-1455985"></a>

## ULevelSequence::AllowsSpawnableObjects

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 777 · function

```
bool ULevelSequence::AllowsSpawnableObjects() const
```

AST · строки 777–791

```
779 Объявляет — TArray<const TSubclassOf<UMovieSceneCustomBinding>> CustomBindingTypes;
781 Вызывает MovieSceneHelpers::GetPrioritySortedCustomBindingTypes(CustomBindingTypes)
782 Перебор — for (const TSubclassOf<UMovieSceneCustomBinding>& CustomBindingType : CustomBindingTypes)
784   Объявляет — const bool bIsCustomSpawnableBinding = CustomBindingType->IsChildOf<UMovieSceneSpawnableBindingBase>();
785   Если (bIsCustomSpawnableBinding)
787     Возвращает true
790 Возвращает false
```

<a id="sym-1455986"></a>

## ULevelSequence::AllowsCustomBindings

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 793 · function

```
bool ULevelSequence::AllowsCustomBindings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 793–796

```
795 Возвращает true
```

<a id="sym-1455987"></a>

## ULevelSequence::CanRebindPossessable

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 798 · function

```
bool ULevelSequence::CanRebindPossessable(const FMovieScenePossessable & InPossessable) const
```

AST · строки 798–801

```
800 Возвращает !InPossessable.GetParent().IsValid()
```

<a id="sym-1455988"></a>

## ULevelSequence::UnbindPossessableObjects

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 803 · function

```
void ULevelSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

Передаёт управление BindingReferences.RemoveBinding с аргументами ObjectId. Сам вызов записан как отдельная инструкция.

AST · строки 803–806

```
805 Вызывает BindingReferences.RemoveBinding(ObjectId)
```

<a id="sym-1455989"></a>

## ULevelSequence::UnbindObjects

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 808 · function

```
void ULevelSequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * InContext)
```

Передаёт управление BindingReferences.RemoveObjects с аргументами ObjectId, InObjects, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 808–811

```
810 Вызывает BindingReferences.RemoveObjects(ObjectId, InObjects, InContext)
```

<a id="sym-1455990"></a>

## ULevelSequence::UnbindInvalidObjects

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 813 · function

```
void ULevelSequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * InContext)
```

Передаёт управление BindingReferences.RemoveInvalidObjects с аргументами ObjectId, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 813–816

```
815 Вызывает BindingReferences.RemoveInvalidObjects(ObjectId, InContext)
```

<a id="sym-1455991"></a>

## ULevelSequence::GetBindingReferences

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 818 · function

```
const FMovieSceneBindingReferences * ULevelSequence::GetBindingReferences() const
```

Применяет унарный оператор & к BindingReferences и возвращает результат.

AST · строки 818–821

```
820 Возвращает &BindingReferences
```

<a id="sym-1455992"></a>

## ULevelSequence::GetDirectorBlueprint

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 825 · function

```
UBlueprint * ULevelSequence::GetDirectorBlueprint() const
```

AST · строки 825–828

```
827 Возвращает DirectorBlueprint
```

<a id="sym-1455993"></a>

## ULevelSequence::GetDirectorBlueprintName

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 830 · function

```
FString ULevelSequence::GetDirectorBlueprintName() const
```

AST · строки 830–833

```
832 Возвращает GetDisplayName().ToString() + "_DirectorBP"
```

<a id="sym-1455994"></a>

## ULevelSequence::SetDirectorBlueprint

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 835 · function

```
void ULevelSequence::SetDirectorBlueprint(UBlueprint * NewDirectorBlueprint)
```

AST · строки 835–855

```
837 Если (DirectorBlueprint)
839   Вызывает DirectorBlueprint->OnCompiled().RemoveAll(this)
842 Записывает в DirectorBlueprint значение NewDirectorBlueprint
844 Если (DirectorBlueprint)
846   Записывает в DirectorClass значение NewDirectorBlueprint->GeneratedClass.Get()
847   Вызывает DirectorBlueprint->OnCompiled().AddUObject(this, &ULevelSequence::OnDirectorRecompiled)
849 Иначе
851   Записывает в DirectorClass значение nullptr
854 Вызывает MarkAsChanged()
```

<a id="sym-1455995"></a>

## ULevelSequence::OnDirectorRecompiled

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 857 · function

```
void ULevelSequence::OnDirectorRecompiled(UBlueprint * InCompiledBlueprint)
```

AST · строки 857–863

```
859 Вызывает ensure(InCompiledBlueprint == DirectorBlueprint)
860 Записывает в DirectorClass значение DirectorBlueprint->GeneratedClass.Get()
862 Вызывает MarkAsChanged()
```

<a id="sym-1455996"></a>

## ULevelSequence::FindOrAddBinding

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 865 · function

```
FGuid ULevelSequence::FindOrAddBinding(UObject * InObject)
```

AST · строки 865–941

```
867 Объявляет — using namespace UE::MovieScene;
869 Объявляет — UObject* PlaybackContext = InObject ? InObject->GetWorld() : nullptr;
870 Если (!InObject || !PlaybackContext)
872   Возвращает FGuid()
875 Объявляет — AActor* Actor = Cast<AActor>(InObject);
876 Если (Actor && Actor->ActorHasTag("SequencerActor"))
878   Объявляет — TOptional<FMovieSceneSpawnableAnnotation> Annotation = FMovieSceneSpawnableAnnotation::Find(Actor);
879   Если (Annotation.IsSet() && Annotation->OriginatingSequence == this)
881     Возвращает Annotation->ObjectBindingID
888 Объявляет — UObject* ParentObject = GetParentObject(InObject);
889 Объявляет — FGuid ParentGuid = ParentObject ? FindOrAddBinding(ParentObject) : FGuid();
891 Если (ParentObject && !ParentGuid.IsValid())
893   Вызывает UE_LOGF(LogLevelSequence, Error, "Unable to possess object '%ls' because it's parent could not be bound.", *InObject->GetName())
894   Возвращает FGuid()
899 Объявляет — FSharedPlaybackStateCreateParams CreateParams;
900 Записывает в CreateParams.PlaybackContext значение PlaybackContext
901 Объявляет — TSharedRef<FSharedPlaybackState> TransientPlaybackState = MakeShared<FSharedPlaybackState>(*this, CreateParams);
903 Объявляет — FMovieSceneEvaluationState State;
904 Вызывает TransientPlaybackState->AddCapabilityRaw(&State)
905 Вызывает State.AssignSequence(MovieSceneSequenceID::Root, *this, TransientPlaybackState)
907 Объявляет — FGuid ExistingID = State.FindObjectId(*InObject, MovieSceneSequenceID::Root, TransientPlaybackState);
908 Если (ExistingID.IsValid())
910   Возвращает ExistingID
915 Если (!CanPossessObject(*InObject, PlaybackContext))
917   Возвращает FGuid()
920 Объявляет — FString NewName = Actor ? Actor->GetActorLabel() : InObject->GetName();
922 Объявляет — const FGuid NewGuid = MovieScene->AddPossessable(NewName, InObject->GetClass());
925 Объявляет — UObject* BindingContext = ParentObject && AreParentContextsSignificant() ? ParentObject : PlaybackContext;
928 Если (ParentGuid.IsValid())
930   Объявляет — FMovieScenePossessable* ChildPossessable = MovieScene->FindPossessable(NewGuid);
931   Если (ensure(ChildPossessable))
933     Вызывает ChildPossessable->SetParent(ParentGuid, MovieScene)
937 Вызывает BindPossessableObject(NewGuid, *InObject, BindingContext)
939 Возвращает NewGuid
```

<a id="sym-1455997"></a>

## ULevelSequence::CreatePossessable

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 943 · function

```
FGuid ULevelSequence::CreatePossessable(UObject * ObjectToPossess)
```

Возвращает результат FindOrAddBinding с аргументами ObjectToPossess. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 943–946

```
945 Возвращает FindOrAddBinding(ObjectToPossess)
```

<a id="sym-1455998"></a>

## ULevelSequence::CreateSpawnable

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 948 · function

```
FGuid ULevelSequence::CreateSpawnable(UObject * ObjectToSpawn)
```

AST · строки 948–965

```
950 Если (!MovieScene || !ObjectToSpawn)
952   Возвращает FGuid()
955 Объявляет — FGuid NewGuid = MovieSceneHelpers::TryCreateCustomSpawnableBinding(this, ObjectToSpawn);
957 Объявляет — UMovieSceneSpawnTrack* NewSpawnTrack = MovieScene->AddTrack<UMovieSceneSpawnTrack>(NewGuid);
958 Если (NewSpawnTrack)
960   Вызывает NewSpawnTrack->Modify()
962   Вызывает NewSpawnTrack->AddSection(*NewSpawnTrack->CreateNewSection())
964 Возвращает NewGuid
```

<a id="sym-1455999"></a>

## ULevelSequence::CreateDirectorInstance

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 969 · function

```
UObject * ULevelSequence::CreateDirectorInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID SequenceID)
```

AST · строки 969–1008

```
971 Объявляет — UObject* DirectorOuter = SharedPlaybackState->GetPlaybackContext();
972 Объявляет — IMovieScenePlayer* OptionalPlayer = UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
974 Ветка препроцессора — #if WITH_EDITOR
975   Если (!UMovieScene::IsTrackClassAllowed(ULevelSequenceDirector::StaticClass()))
977     Возвращает nullptr
981 Если (DirectorClass && DirectorOuter && DirectorClass->IsChildOf(ULevelSequenceDirector::StaticClass()))
983   Объявляет — FName DirectorName = NAME_None;
985   Ветка препроцессора — #if WITH_EDITOR
987     Записывает в DirectorName значение MakeUniqueObjectName(DirectorOuter, DirectorClass, *(GetFName().ToString() + TEXT("_Director")))
990   Объявляет — ULevelSequencePlayer* LevelSequencePlayer = nullptr;
991   Если (OptionalPlayer)
993     Записывает в LevelSequencePlayer значение Cast<ULevelSequencePlayer>(OptionalPlayer->AsUObject())
996   Объявляет — ULevelSequenceDirector* NewDirector = NewObject<ULevelSequenceDirector>(DirectorOuter, DirectorClass, DirectorName, RF_Transient);
997   Записывает в NewDirector->SubSequenceID значение SequenceID.GetInternalValue()
998   Записывает в NewDirector->WeakLinker значение SharedPlaybackState->GetLinker()
999   Записывает в NewDirector->InstanceID значение SharedPlaybackState->GetRootInstanceHandle().InstanceID
1000   Записывает в NewDirector->InstanceSerial значение SharedPlaybackState->GetRootInstanceHandle().InstanceSerial
1001   Записывает в NewDirector->Player значение LevelSequencePlayer
1002   Записывает в NewDirector->MovieScenePlayerIndex значение OptionalPlayer ? OptionalPlayer->GetUniqueIndex() : INDEX_NONE
1003   Вызывает NewDirector->OnCreated()
1004   Возвращает NewDirector
1007 Возвращает nullptr
```

<a id="sym-1456000"></a>

## ULevelSequence::AddAssetUserData

Source/Runtime/LevelSequence/Private/LevelSequence.cpp, строка 1010 · function

```
void ULevelSequence::AddAssetUserData(UAssetUserData * InUserData)
```

AST · строки 1010–1021

```
1012 Если (InUserData != NULL)
1014   Объявляет — UAssetUserData* ExistingData = GetAssetUserDataOfClass(InUserData->GetClass());
1015   Если (ExistingData != NULL)
1017     Вызывает AssetUserData.Remove(ExistingData)
1019   Вызывает AssetUserData.Add(InUserData)
```

