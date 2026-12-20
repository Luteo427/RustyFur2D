# Записи 1369001–1370000

[По модулям](README.md) · [Предыдущий том](symbols-1369.md) · [Следующий том](symbols-1371.md)

<a id="sym-1369001"></a>

## SupportDebugViewModes

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 49 · prototype

```
bool SupportDebugViewModes()
```

[Разбор связанной реализации](symbols-1370.md#sym-1369007)

Комментарий исходника

```
DEPRECATED 5.8 - Returns true if any debug view rendering is supported. Can be used as input for shader cooking.
```

<a id="sym-1369002"></a>

## SupportDebugViewShaderMode

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 51 · prototype

```
bool SupportDebugViewShaderMode(EDebugViewShaderMode ShaderMode,EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369008)

Комментарий исходника

```
Returns true if a specific debug view supported for a platform. Can be used as input for shader cooking.
```

<a id="sym-1369003"></a>

## AllowDebugViewShaderMode

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 53 · prototype

```
bool AllowDebugViewShaderMode(EDebugViewShaderMode ShaderMode,EShaderPlatform Platform,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369009)

Комментарий исходника

```
Returns true if a specific debug view can be displayed at runtime.
```

<a id="sym-1369004"></a>

## ForceEnableDebugViewSupport

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 55 · prototype

```
bool ForceEnableDebugViewSupport(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369010)

Комментарий исходника

```
Returns true if we are forcing debug view support even for non editor or ODSC use cases.
```

<a id="sym-1369005"></a>

## ForceDisableDebugViewSupport

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 57 · prototype

```
bool ForceDisableDebugViewSupport(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369011)

Комментарий исходника

```
Returns true if we are force disabling debug view support even for editor use cases.
```

<a id="sym-1369006"></a>

## IsDebugViewShaderModeODSCOnly

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 60 · function

```
bool IsDebugViewShaderModeODSCOnly()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-1369007"></a>

## SupportDebugViewModes

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 63 · function

```
bool SupportDebugViewModes()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-1369008"></a>

## SupportDebugViewShaderMode

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 64 · function

```
bool SupportDebugViewShaderMode(EDebugViewShaderMode ShaderMode,EShaderPlatform Platform)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-1369009"></a>

## AllowDebugViewShaderMode

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 65 · function

```
bool AllowDebugViewShaderMode(EDebugViewShaderMode ShaderMode,EShaderPlatform Platform,ERHIFeatureLevel::Type FeatureLevel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-1369010"></a>

## ForceEnableDebugViewSupport

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 66 · function

```
bool ForceEnableDebugViewSupport(EShaderPlatform Platform)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-1369011"></a>

## ForceDisableDebugViewSupport

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 67 · function

```
bool ForceDisableDebugViewSupport(EShaderPlatform Platform)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1369012"></a>

## GetNumActorsInWorld

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 70 · prototype

```
int32 GetNumActorsInWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324993)

<a id="sym-1369013"></a>

## GetUsedMaterialsInWorld

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 71 · prototype

```
bool GetUsedMaterialsInWorld(UWorld * InWorld,OUT TSet<UMaterialInterface * > & OutMaterials,FSlowTask * Task)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324995)

<a id="sym-1369014"></a>

## CompileDebugViewModeShaders

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 72 · prototype

```
bool CompileDebugViewModeShaders(EDebugViewShaderMode Mode,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<UMaterialInterface * > & Materials,FSlowTask * ProgressTask)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324996)

<a id="sym-1369015"></a>

## WaitForShaderCompilation

Source/Runtime/Engine/Public/DebugViewModeHelpers.h, строка 73 · prototype

```
bool WaitForShaderCompilation(const FText & Message,FSlowTask * ProgressTask)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324994)

<a id="sym-1369016"></a>

## FDebugViewModeInterface::FRenderState::FRenderState

Source/Runtime/Engine/Public/DebugViewModeInterface.h, строка 33 · function

```
FDebugViewModeInterface::FRenderState::FRenderState()
```

AST · строки 33–36

```
34 Инициализирует — : BlendState(nullptr) , DepthStencilState(nullptr)
36 Пустое тело функции.
```

<a id="sym-1369017"></a>

## FDebugViewModeInterface::FDebugViewModeInterface

Source/Runtime/Engine/Public/DebugViewModeInterface.h, строка 41 · function

```
FDebugViewModeInterface::FDebugViewModeInterface()
```

AST · строки 41–42

```
42 Пустое тело функции.
```

<a id="sym-1369018"></a>

## FDebugViewModeInterface::~FDebugViewModeInterface

Source/Runtime/Engine/Public/DebugViewModeInterface.h, строка 44 · prototype

```
FDebugViewModeInterface::~FDebugViewModeInterface()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369019"></a>

## FDebugViewModeInterface::AddShaderTypes

Source/Runtime/Engine/Public/DebugViewModeInterface.h, строка 46 · prototype

```
void FDebugViewModeInterface::AddShaderTypes(ERHIFeatureLevel::Type InFeatureLevel,const FVertexFactoryType * InVertexFactoryType,FMaterialShaderTypes & OutShaderTypes) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369020"></a>

## FDebugViewModeInterface::SetDrawRenderState

Source/Runtime/Engine/Public/DebugViewModeInterface.h, строка 50 · prototype

```
void FDebugViewModeInterface::SetDrawRenderState(EDebugViewShaderMode DebugViewMode,EBlendMode BlendMode,FRenderState & DrawRenderState,bool bHasDepthPrepassForMaskedMaterial,bool bDitheredLODTransition=false) const
```

[Разбор связанной реализации](symbols-1325.md#sym-1324997)

<a id="sym-1369021"></a>

## FDebugViewModeInterface::GetDebugViewModeShaderBindings

Source/Runtime/Engine/Public/DebugViewModeInterface.h, строка 52 · function

```
void FDebugViewModeInterface::GetDebugViewModeShaderBindings(const FDebugViewModePS & Shader,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,EDebugViewShaderMode DebugViewMode,const FVector & ViewOrigin,int32 VisualizeLODIndex,const FColor & SkinCacheDebugColor,int32 VisualizeElementIndex,int32 NumVSInstructions,int32 NumPSInstructions,int32 LWCComplexityVS,int32 LWCComplexityPS,int32 ViewModeParam,FName ViewModeParamName,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST · строки 52–69

```
69 Пустое тело функции.
```

<a id="sym-1369022"></a>

## FDebugViewModeInterface::GetInterface

Source/Runtime/Engine/Public/DebugViewModeInterface.h, строка 72 · function

```
const FDebugViewModeInterface * FDebugViewModeInterface::GetInterface(EDebugViewShaderMode InDebugViewMode)
```

AST · строки 72–75

```
74 Возвращает (uint32)InDebugViewMode < DVSM_MAX ? Singleton : nullptr
```

<a id="sym-1369023"></a>

## FDebugViewModeInterface::SetInterface

Source/Runtime/Engine/Public/DebugViewModeInterface.h, строка 78 · prototype

```
void FDebugViewModeInterface::SetInterface(FDebugViewModeInterface * Interface)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324998)

Комментарий исходника

```
Return the interface object for the given viewmode.
```

<a id="sym-1369024"></a>

## FDebugViewModeInterface::AllowFallbackToDefaultMaterial

Source/Runtime/Engine/Public/DebugViewModeInterface.h, строка 81 · prototype

```
bool FDebugViewModeInterface::AllowFallbackToDefaultMaterial(const FMaterial * InMaterial)
```

[Разбор связанной реализации](symbols-1325.md#sym-1325000)

Комментарий исходника

```
Whether this material can be substituted by the default material.
```

<a id="sym-1369025"></a>

## FDebugViewModeInterface::AllowFallbackToDefaultMaterial

Source/Runtime/Engine/Public/DebugViewModeInterface.h, строка 82 · prototype

```
bool FDebugViewModeInterface::AllowFallbackToDefaultMaterial(bool bHasVertexPositionOffsetConnected,bool bHasPixelDepthOffsetConnected)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324999)

<a id="sym-1369026"></a>

## FDeferredDecalSceneProxyDesc::FDeferredDecalSceneProxyDesc

Source/Runtime/Engine/Public/DeferredDecalSceneProxyDesc.h, строка 17 · prototype

```
FDeferredDecalSceneProxyDesc::FDeferredDecalSceneProxyDesc()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369027"></a>

## FDeferredDecalSceneProxyDesc::FDeferredDecalSceneProxyDesc

Source/Runtime/Engine/Public/DeferredDecalSceneProxyDesc.h, строка 18 · prototype

```
UE_API FDeferredDecalSceneProxyDesc::FDeferredDecalSceneProxyDesc(const UDecalComponent * Decal)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320689)

<a id="sym-1369028"></a>

## IDeformableInterface::CustomizeDetails

Source/Runtime/Engine/Public/DeformableInterface.h, строка 28 · prototype

```
void IDeformableInterface::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369029"></a>

## FDelayAction::FDelayAction

Source/Runtime/Engine/Public/DelayAction.h, строка 19 · function

```
FDelayAction::FDelayAction(float Duration,const FLatentActionInfo & LatentInfo)
```

AST · строки 19–25

```
20 Инициализирует — : TimeRemaining(Duration) , ExecutionFunction(LatentInfo.ExecutionFunction) , OutputLink(LatentInfo.Linkage) , CallbackTarget(LatentInfo.CallbackTarget)
24 Пустое тело функции.
```

<a id="sym-1369030"></a>

## FDelayAction::UpdateOperation

Source/Runtime/Engine/Public/DelayAction.h, строка 27 · function

```
void FDelayAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 27–31

```
29 Обновляет TimeRemaining операцией -= с Response.ElapsedTime()
30 Вызывает Response.FinishAndTriggerIf(TimeRemaining <= 0.0f, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-1369031"></a>

## FDelayAction::GetDescription

Source/Runtime/Engine/Public/DelayAction.h, строка 35 · function

```
FString FDelayAction::GetDescription() const
```

AST · строки 35–41

```
37 Объявляет — static const FNumberFormattingOptions DelayTimeFormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(3) .SetMaximumFractionalDigits(3);
40 Возвращает FText::Format(NSLOCTEXT("DelayAction", "DelayActionTimeFmt", "Delay ({0} seconds left)"), FText::AsNumber(TimeRemaining, &DelayTimeFormatOptions)).ToString()
```

<a id="sym-1369032"></a>

## FDelayUntilNextTickAction::FDelayUntilNextTickAction

Source/Runtime/Engine/Public/DelayAction.h, строка 58 · function

```
FDelayUntilNextTickAction::FDelayUntilNextTickAction(const FLatentActionInfo & LatentInfo)
```

AST · строки 58–64

```
59 Инициализирует — : InitialFrameParity((uint8)GFrameCounter & 1) , ExecutionFunction(LatentInfo.ExecutionFunction) , OutputLink(LatentInfo.Linkage) , CallbackTarget(LatentInfo.CallbackTarget)
63 Пустое тело функции.
```

<a id="sym-1369033"></a>

## FDelayUntilNextTickAction::UpdateOperation

Source/Runtime/Engine/Public/DelayAction.h, строка 66 · function

```
void FDelayUntilNextTickAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 66–70

```
68 Объявляет — const bool bShouldFinish = !LatentActionCVars::GuaranteeEngineTickDelay || (((uint8)GFrameCounter & 1) != InitialFrameParity);
69 Вызывает Response.FinishAndTriggerIf(bShouldFinish, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-1369034"></a>

## FDelayUntilNextTickAction::GetDescription

Source/Runtime/Engine/Public/DelayAction.h, строка 74 · function

```
FString FDelayUntilNextTickAction::GetDescription() const
```

AST · строки 74–77

```
76 Возвращает NSLOCTEXT("DelayUntilNextTickAction", "DelayUntilNextTickActionFmt", "Delay for one tick").ToString()
```

<a id="sym-1369035"></a>

## FDelayUntilNextFrameAction::FDelayUntilNextFrameAction

Source/Runtime/Engine/Public/DelayAction.h, строка 85 · function

```
FDelayUntilNextFrameAction::FDelayUntilNextFrameAction(const FLatentActionInfo & LatentInfo)
```

AST · строки 85–88

```
86 Инициализирует — : FDelayUntilNextTickAction(LatentInfo)
87 Пустое тело функции.
```

<a id="sym-1369036"></a>

## FDelayUntilNextFrameAction::UpdateOperation

Source/Runtime/Engine/Public/DelayAction.h, строка 90 · function

```
void FDelayUntilNextFrameAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 90–94

```
92 Объявляет — const bool bHasFrameAdvanced = ((uint8)GFrameCounter & 1) != InitialFrameParity;
93 Вызывает Response.FinishAndTriggerIf(bHasFrameAdvanced, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-1369037"></a>

## FDelayUntilNextFrameAction::GetDescription

Source/Runtime/Engine/Public/DelayAction.h, строка 98 · function

```
FString FDelayUntilNextFrameAction::GetDescription() const
```

AST · строки 98–101

```
100 Возвращает NSLOCTEXT("DelayUntilNextFrameAction", "DelayUntilNextFrameActionFmt", "Delay for one engine frame").ToString()
```

<a id="sym-1369038"></a>

## UDeletedObjectPlaceholder::IsAsset

Source/Runtime/Engine/Public/DeletedObjectPlaceholder.h, строка 25 · prototype

```
bool UDeletedObjectPlaceholder::IsAsset() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325026)

<a id="sym-1369039"></a>

## UDeletedObjectPlaceholder::PostEditUndo

Source/Runtime/Engine/Public/DeletedObjectPlaceholder.h, строка 26 · prototype

```
void UDeletedObjectPlaceholder::PostEditUndo()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325031)

<a id="sym-1369040"></a>

## UDeletedObjectPlaceholder::GetOriginalObject

Source/Runtime/Engine/Public/DeletedObjectPlaceholder.h, строка 28 · function

```
const UObject * UDeletedObjectPlaceholder::GetOriginalObject() const
```

Возвращает результат OriginalObject.Get с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает OriginalObject.Get(true)
```

<a id="sym-1369041"></a>

## UDeletedObjectPlaceholder::GetDisplayName

Source/Runtime/Engine/Public/DeletedObjectPlaceholder.h, строка 29 · function

```
const FString & UDeletedObjectPlaceholder::GetDisplayName() const
```

Границы Ctags · строки 29–29

```
29 Возвращает DisplayName
```

<a id="sym-1369042"></a>

## UDeletedObjectPlaceholder::GetExternalDataLayerUID

Source/Runtime/Engine/Public/DeletedObjectPlaceholder.h, строка 30 · function

```
const FExternalDataLayerUID UDeletedObjectPlaceholder::GetExternalDataLayerUID() const
```

Возвращает результат FExternalDataLayerUID с аргументами ExternalDataLayerUID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FExternalDataLayerUID(ExternalDataLayerUID)
```

<a id="sym-1369043"></a>

## UDeletedObjectPlaceholder::Create

Source/Runtime/Engine/Public/DeletedObjectPlaceholder.h, строка 32 · prototype

```
UDeletedObjectPlaceholder * UDeletedObjectPlaceholder::Create(UObject * InOuter,UPackage * InPackage,const UObject * InOriginalObject)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325027)

<a id="sym-1369044"></a>

## UDeletedObjectPlaceholder::FindInPackage

Source/Runtime/Engine/Public/DeletedObjectPlaceholder.h, строка 33 · prototype

```
UDeletedObjectPlaceholder * UDeletedObjectPlaceholder::FindInPackage(const UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325029)

<a id="sym-1369045"></a>

## UDeletedObjectPlaceholder::RemoveFromPackage

Source/Runtime/Engine/Public/DeletedObjectPlaceholder.h, строка 34 · prototype

```
UDeletedObjectPlaceholder * UDeletedObjectPlaceholder::RemoveFromPackage(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325028)

<a id="sym-1369046"></a>

## UDeletedObjectPlaceholder::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/DeletedObjectPlaceholder.h, строка 36 · prototype

```
UDeletedObjectPlaceholder::DECLARE_MULTICAST_DELEGATE_OneParam(FObjectCreated,const UDeletedObjectPlaceholder *)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FObjectCreated,const UDeletedObjectPlaceholder *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1369047"></a>

## UE::DerivedData::FCacheKeyProxy::FCacheKeyProxy

Source/Runtime/Engine/Public/DerivedDataCacheKeyProxy.h, строка 25 · prototype

```
UE::DerivedData::FCacheKeyProxy::FCacheKeyProxy(const FCacheKey & InKey)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325247)

<a id="sym-1369048"></a>

## UE::DerivedData::FCacheKeyProxy::~FCacheKeyProxy

Source/Runtime/Engine/Public/DerivedDataCacheKeyProxy.h, строка 26 · prototype

```
UE::DerivedData::FCacheKeyProxy::~FCacheKeyProxy()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325248)

<a id="sym-1369049"></a>

## UE::DerivedData::FCacheKeyProxy::AsCacheKey

Source/Runtime/Engine/Public/DerivedDataCacheKeyProxy.h, строка 27 · function

```
FCacheKey * UE::DerivedData::FCacheKeyProxy::AsCacheKey()
```

AST · строки 27–27

```
27 Возвращает (FCacheKey*)this
```

<a id="sym-1369050"></a>

## UE::DerivedData::FCacheKeyProxy::AsCacheKey

Source/Runtime/Engine/Public/DerivedDataCacheKeyProxy.h, строка 28 · function

```
const FCacheKey * UE::DerivedData::FCacheKeyProxy::AsCacheKey() const
```

AST · строки 28–28

```
28 Возвращает (const FCacheKey*)this
```

<a id="sym-1369051"></a>

## FSourceMeshDataForDerivedDataTask::GetNumIndices

Source/Runtime/Engine/Public/DerivedMeshDataTaskUtils.h, строка 20 · function

```
int32 FSourceMeshDataForDerivedDataTask::GetNumIndices() const
```

Возвращает результат TriangleIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TriangleIndices.Num()
```

<a id="sym-1369052"></a>

## FSourceMeshDataForDerivedDataTask::GetNumVertices

Source/Runtime/Engine/Public/DerivedMeshDataTaskUtils.h, строка 25 · function

```
int32 FSourceMeshDataForDerivedDataTask::GetNumVertices() const
```

Возвращает результат VertexPositions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает VertexPositions.Num()
```

<a id="sym-1369053"></a>

## FSourceMeshDataForDerivedDataTask::IsValid

Source/Runtime/Engine/Public/DerivedMeshDataTaskUtils.h, строка 30 · function

```
bool FSourceMeshDataForDerivedDataTask::IsValid() const
```

AST · строки 30–33

```
32 Возвращает TriangleIndices.Num() > 0
```

<a id="sym-1369054"></a>

## IDestructibleInterface::ApplyDamage

Source/Runtime/Engine/Public/DestructibleInterface.h, строка 18 · prototype

```
void IDestructibleInterface::ApplyDamage(float DamageAmount,const FVector & HitLocation,const FVector & ImpulseDir,float ImpulseStrength)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369055"></a>

## IDestructibleInterface::ApplyRadiusDamage

Source/Runtime/Engine/Public/DestructibleInterface.h, строка 21 · prototype

```
void IDestructibleInterface::ApplyRadiusDamage(float BaseDamage,const FVector & HurtOrigin,float DamageRadius,float ImpulseStrength,bool bFullDamage)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369056"></a>

## FDiffSingleResult::FDiffSingleResult

Source/Runtime/Engine/Public/DiffResults.h, строка 79 · function

```
FDiffSingleResult::FDiffSingleResult()
```

AST · строки 79–88

```
81 Записывает в Diff значение EDiffType::NO_DIFFERENCE
82 Записывает в Node1 значение nullptr
83 Записывает в Node2 значение nullptr
84 Записывает в Pin1 значение nullptr
85 Записывает в Pin2 значение nullptr
86 Записывает в Object1 значение nullptr
87 Записывает в Object2 значение nullptr
```

<a id="sym-1369057"></a>

## FDiffSingleResult::GetDisplayColor

Source/Runtime/Engine/Public/DiffResults.h, строка 124 · function

```
FLinearColor FDiffSingleResult::GetDisplayColor() const
```

AST · строки 124–135

```
126 Выбор ветви — switch(Category)
128   Ветка EDiffType::ADDITION
128     Возвращает FAppStyle::Get().GetSlateColor("SourceControl.Diff.AdditionColor").GetSpecifiedColor()
129   Ветка EDiffType::SUBTRACTION
129     Возвращает FAppStyle::Get().GetSlateColor("SourceControl.Diff.SubtractionColor").GetSpecifiedColor()
130   Ветка EDiffType::MODIFICATION
130     Возвращает FAppStyle::Get().GetSlateColor("SourceControl.Diff.MajorModificationColor").GetSpecifiedColor()
131   Ветка EDiffType::MINOR
131     Возвращает FAppStyle::Get().GetSlateColor("SourceControl.Diff.MinorModificationColor").GetSpecifiedColor()
133   Ветка default
133     Возвращает FStyleColors::Foreground.GetSpecifiedColor()
```

<a id="sym-1369058"></a>

## FDiffSingleResult::IsRealDifference

Source/Runtime/Engine/Public/DiffResults.h, строка 141 · function

```
bool FDiffSingleResult::IsRealDifference() const
```

AST · строки 141–152

```
143 Выбор ветви — switch (Diff)
145   Ветка EDiffType::NO_DIFFERENCE
146   Ветка EDiffType::OBJECT_REQUEST_DIFF
147   Ветка EDiffType::INFO_MESSAGE
148     Возвращает false
149   Ветка default
150     Возвращает true
```

<a id="sym-1369059"></a>

## operator ==

Source/Runtime/Engine/Public/DiffResults.h, строка 155 · function

```
bool operator ==(const FDiffSingleResult & LHS,const FDiffSingleResult & RHS)
```

AST · строки 155–167

```
157 Возвращает LHS.Diff == RHS.Diff && LHS.Node1 == RHS.Node1 && LHS.Node2 == RHS.Node2 && LHS.Pin1 == RHS.Pin1 && LHS.Pin2 == RHS.Pin2 && LHS.Object1 == RHS.Object1 && LHS.Object2 == RHS.Object2 && LHS.DisplayString.ToString() == RHS.DisplayString.ToString() && LHS.ToolTip.ToString() == RHS.ToolTip.ToString() && LHS.Category == RHS.Category
```

<a id="sym-1369060"></a>

## FDiffResults::FDiffResults

Source/Runtime/Engine/Public/DiffResults.h, строка 172 · function

```
FDiffResults::FDiffResults(TArray<FDiffSingleResult> * InResultArray)
```

AST · строки 172–173

```
172 Инициализирует — : ResultArray(InResultArray), bHasFoundDiffs(false)
173 Пустое тело функции.
```

<a id="sym-1369061"></a>

## FDiffResults::Add

Source/Runtime/Engine/Public/DiffResults.h, строка 176 · function

```
void FDiffResults::Add(const FDiffSingleResult & Result)
```

AST · строки 176–186

```
178 Если (Result.Diff != EDiffType::NO_DIFFERENCE)
180   Записывает в bHasFoundDiffs значение true
181   Если (ResultArray)
183     Вызывает ResultArray->Add(Result)
```

<a id="sym-1369062"></a>

## FDiffResults::CanStoreResults

Source/Runtime/Engine/Public/DiffResults.h, строка 189 · function

```
bool FDiffResults::CanStoreResults() const
```

Результат определяет оператор != для левого операнда ResultArray и правого операнда nullptr.

AST · строки 189–192

```
191 Возвращает ResultArray != nullptr
```

<a id="sym-1369063"></a>

## FDiffResults::Num

Source/Runtime/Engine/Public/DiffResults.h, строка 195 · function

```
int32 FDiffResults::Num() const
```

AST · строки 195–195

```
195 Возвращает ResultArray ? ResultArray->Num() : 0
```

<a id="sym-1369064"></a>

## FDiffResults::HasFoundDiffs

Source/Runtime/Engine/Public/DiffResults.h, строка 198 · function

```
bool FDiffResults::HasFoundDiffs() const
```

AST · строки 198–198

```
198 Возвращает bHasFoundDiffs
```

<a id="sym-1369065"></a>

## IDiffCustomObject::~IDiffCustomObject

Source/Runtime/Engine/Public/DiffResults.h, строка 212 · prototype

```
IDiffCustomObject::~IDiffCustomObject()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369066"></a>

## IDiffCustomObject::GetOldWidget

Source/Runtime/Engine/Public/DiffResults.h, строка 213 · prototype

```
TSharedPtr<SWidget> IDiffCustomObject::GetOldWidget()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369067"></a>

## IDiffCustomObject::GetNewWidget

Source/Runtime/Engine/Public/DiffResults.h, строка 214 · prototype

```
TSharedPtr<SWidget> IDiffCustomObject::GetNewWidget()
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369068"></a>

## IDiffCustomProperty::~IDiffCustomProperty

Source/Runtime/Engine/Public/DiffResults.h, строка 220 · prototype

```
IDiffCustomProperty::~IDiffCustomProperty()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369069"></a>

## IDiffCustomProperty::HighlightProperty

Source/Runtime/Engine/Public/DiffResults.h, строка 221 · prototype

```
void IDiffCustomProperty::HighlightProperty(const TSharedPtr<IDiffCustomObject> Widget)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369070"></a>

## FDebugDisplayInfo::FDebugDisplayInfo

Source/Runtime/Engine/Public/DisplayDebugHelpers.h, строка 17 · function

```
FDebugDisplayInfo::FDebugDisplayInfo(const TArray<FName> & InDisplayNames,const TArray<FName> & InToggledCategories)
```

AST · строки 17–17

```
17 Инициализирует — : DisplayNames(InDisplayNames), ToggledCategories(InToggledCategories)
17 Пустое тело функции.
```

<a id="sym-1369071"></a>

## FDebugDisplayInfo::IsDisplayOn

Source/Runtime/Engine/Public/DisplayDebugHelpers.h, строка 19 · function

```
bool FDebugDisplayInfo::IsDisplayOn(FName DisplayName) const
```

Возвращает результат DisplayNames.Contains с аргументами DisplayName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает DisplayNames.Contains(DisplayName)
```

<a id="sym-1369072"></a>

## FDebugDisplayInfo::IsCategoryToggledOn

Source/Runtime/Engine/Public/DisplayDebugHelpers.h, строка 20 · function

```
bool FDebugDisplayInfo::IsCategoryToggledOn(FName Category,bool bDefaultsToOn) const
```

AST · строки 20–20

```
20 Возвращает ToggledCategories.Contains(Category) != bDefaultsToOn
```

<a id="sym-1369073"></a>

## FDebugDisplayInfo::NumDisplayNames

Source/Runtime/Engine/Public/DisplayDebugHelpers.h, строка 21 · function

```
int32 FDebugDisplayInfo::NumDisplayNames() const
```

Возвращает результат DisplayNames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает DisplayNames.Num()
```

<a id="sym-1369074"></a>

## FIndenter::FIndenter

Source/Runtime/Engine/Public/DisplayDebugHelpers.h, строка 30 · function

```
FIndenter::FIndenter(float & InIndent)
```

AST · строки 30–30

```
30 Инициализирует — : Indent(InIndent)
30 Обновляет Indent операцией += с 4.0f
```

<a id="sym-1369075"></a>

## FIndenter::~FIndenter

Source/Runtime/Engine/Public/DisplayDebugHelpers.h, строка 31 · function

```
FIndenter::~FIndenter()
```

AST · строки 31–31

```
31 Обновляет Indent операцией -= с 4.0f
```

<a id="sym-1369076"></a>

## FLandscapeTextureAtlas::FLandscapeTextureAtlas

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 63 · prototype

```
FLandscapeTextureAtlas::FLandscapeTextureAtlas(ESubAllocType InSubAllocType)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325480)

<a id="sym-1369077"></a>

## FLandscapeTextureAtlas::InitializeIfNeeded

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 65 · prototype

```
void FLandscapeTextureAtlas::InitializeIfNeeded()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325481)

<a id="sym-1369078"></a>

## FLandscapeTextureAtlas::AddAllocation

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 67 · prototype

```
void FLandscapeTextureAtlas::AddAllocation(UTexture2D * Texture,uint32 VisibilityChannel=0)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325482)

<a id="sym-1369079"></a>

## FLandscapeTextureAtlas::RemoveAllocation

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 69 · prototype

```
void FLandscapeTextureAtlas::RemoveAllocation(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325483)

<a id="sym-1369080"></a>

## FLandscapeTextureAtlas::UpdateAllocations

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 71 · prototype

```
void FLandscapeTextureAtlas::UpdateAllocations(FRDGBuilder & GraphBuilder,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325493)

<a id="sym-1369081"></a>

## FLandscapeTextureAtlas::UpdateAllocations

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 74 · prototype

```
void FLandscapeTextureAtlas::UpdateAllocations(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325495)

<a id="sym-1369082"></a>

## FLandscapeTextureAtlas::GetAllocationHandle

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 76 · prototype

```
uint32 FLandscapeTextureAtlas::GetAllocationHandle(UTexture2D * Texture) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325496)

<a id="sym-1369083"></a>

## FLandscapeTextureAtlas::GetAllocationScaleBias

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 78 · prototype

```
FVector4f FLandscapeTextureAtlas::GetAllocationScaleBias(uint32 Handle) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325497)

<a id="sym-1369084"></a>

## FLandscapeTextureAtlas::HasAtlasTexture

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 80 · function

```
bool FLandscapeTextureAtlas::HasAtlasTexture() const
```

Возвращает результат AtlasTextureRHI.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает AtlasTextureRHI.IsValid()
```

<a id="sym-1369085"></a>

## FLandscapeTextureAtlas::GetAtlasTexture

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 82 · prototype

```
FRDGTexture * FLandscapeTextureAtlas::GetAtlasTexture(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325498)

<a id="sym-1369086"></a>

## FLandscapeTextureAtlas::GetSizeX

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 84 · function

```
uint32 FLandscapeTextureAtlas::GetSizeX() const
```

AST · строки 84–87

```
86 Возвращает AddrSpaceAllocator.DimInTexels
```

<a id="sym-1369087"></a>

## FLandscapeTextureAtlas::GetSizeY

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 89 · function

```
uint32 FLandscapeTextureAtlas::GetSizeY() const
```

AST · строки 89–92

```
91 Возвращает AddrSpaceAllocator.DimInTexels
```

<a id="sym-1369088"></a>

## FLandscapeTextureAtlas::GetGeneration

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 94 · function

```
uint32 FLandscapeTextureAtlas::GetGeneration() const
```

AST · строки 94–97

```
96 Возвращает Generation
```

<a id="sym-1369089"></a>

## FLandscapeTextureAtlas::CalculateDownSampleLevel

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 100 · prototype

```
uint32 FLandscapeTextureAtlas::CalculateDownSampleLevel(uint32 SizeX,uint32 SizeY) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325492)

<a id="sym-1369090"></a>

## FLandscapeTextureAtlas::FSubAllocator::Init

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 105 · prototype

```
void FLandscapeTextureAtlas::FSubAllocator::Init(uint32 InTileSize,uint32 InBorderSize,uint32 InDimInTiles)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325499)

<a id="sym-1369091"></a>

## FLandscapeTextureAtlas::FSubAllocator::Alloc

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 107 · prototype

```
uint32 FLandscapeTextureAtlas::FSubAllocator::Alloc(uint32 SizeX,uint32 SizeY)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325500)

<a id="sym-1369092"></a>

## FLandscapeTextureAtlas::FSubAllocator::Free

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 109 · prototype

```
void FLandscapeTextureAtlas::FSubAllocator::Free(uint32 Handle)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325501)

<a id="sym-1369093"></a>

## FLandscapeTextureAtlas::FSubAllocator::GetScaleBias

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 111 · prototype

```
FVector4f FLandscapeTextureAtlas::FSubAllocator::GetScaleBias(uint32 Handle) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325502)

<a id="sym-1369094"></a>

## FLandscapeTextureAtlas::FSubAllocator::GetStartOffset

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 113 · prototype

```
FIntPoint FLandscapeTextureAtlas::FSubAllocator::GetStartOffset(uint32 Handle) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325503)

<a id="sym-1369095"></a>

## FLandscapeTextureAtlas::FAllocation::FAllocation

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 151 · prototype

```
FLandscapeTextureAtlas::FAllocation::FAllocation()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325504)

<a id="sym-1369096"></a>

## FLandscapeTextureAtlas::FAllocation::FAllocation

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 153 · prototype

```
FLandscapeTextureAtlas::FAllocation::FAllocation(UTexture2D * InTexture,uint32 InVisibilityChannel=0)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325505)

<a id="sym-1369097"></a>

## FLandscapeTextureAtlas::FAllocation::operator ==

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 155 · function

```
bool FLandscapeTextureAtlas::FAllocation::operator ==(const FAllocation & Other) const
```

Результат определяет оператор == для левого операнда SourceTexture и правого операнда Other.SourceTexture.

AST · строки 155–158

```
157 Возвращает SourceTexture == Other.SourceTexture
```

<a id="sym-1369098"></a>

## FLandscapeTextureAtlas::GetTypeHash

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 160 · function

```
uint32 FLandscapeTextureAtlas::GetTypeHash(const FAllocation & Key)
```

Возвращает результат GetTypeHash с аргументами Key.SourceTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает GetTypeHash(Key.SourceTexture)
```

<a id="sym-1369099"></a>

## FLandscapeTextureAtlas::FPendingUpload::FPendingUpload

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 173 · prototype

```
FLandscapeTextureAtlas::FPendingUpload::FPendingUpload(UTexture2D * Texture,uint32 SizeX,uint32 SizeY,uint32 MipBias,uint32 InHandle,uint32 Channel)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325506)

<a id="sym-1369100"></a>

## FLandscapeTextureAtlas::FPendingUpload::SetShaderParameters

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 175 · prototype

```
FIntPoint FLandscapeTextureAtlas::FPendingUpload::SetShaderParameters(void * ParamsPtr,const FLandscapeTextureAtlas & Atlas,FRDGTextureUAV * AtlasUAV) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325507)

<a id="sym-1369101"></a>

## FLandscapeTextureAtlas::FPendingUpload::SetCommonShaderParameters

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 178 · prototype

```
FIntPoint FLandscapeTextureAtlas::FPendingUpload::SetCommonShaderParameters(void * ParamsPtr,const FLandscapeTextureAtlas & Atlas) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325508)

<a id="sym-1369102"></a>

## FSparseDistanceFieldMip::FSparseDistanceFieldMip

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 203 · function

```
FSparseDistanceFieldMip::FSparseDistanceFieldMip()
```

AST · строки 203–211

```
203 Инициализирует — : IndirectionDimensions(FInt32Vector::ZeroValue), NumDistanceFieldBricks(0), VolumeToVirtualUVScale(FVector3f::ZeroVector), VolumeToVirtualUVAdd(FVector3f::ZeroVector), DistanceFieldToVolumeScaleBias(FVector2f::ZeroVector), BulkOffset(0), BulkSize(0)
211 Пустое тело функции.
```

<a id="sym-1369103"></a>

## operator <<

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 221 · function

```
FArchive & operator <<(FArchive & Ar,FSparseDistanceFieldMip & Mip)
```

Границы Ctags · строки 221–225

```
223 Операция — Ar << Mip.IndirectionDimensions << Mip.NumDistanceFieldBricks << Mip.VolumeToVirtualUVScale << Mip.VolumeToVirtualUVAdd << Mip.DistanceFieldToVolumeScaleBias << Mip.BulkOffset << Mip.BulkSize
224 Возвращает Ar
```

<a id="sym-1369104"></a>

## FSparseDistanceFieldMip::GetResourceSizeBytes

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 227 · function

```
SIZE_T FSparseDistanceFieldMip::GetResourceSizeBytes() const
```

AST · строки 227–232

```
229 Объявляет — FResourceSizeEx ResSize;
230 Вызывает GetResourceSizeEx(ResSize)
231 Возвращает ResSize.GetTotalMemoryBytes()
```

<a id="sym-1369105"></a>

## FSparseDistanceFieldMip::GetResourceSizeEx

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 234 · function

```
void FSparseDistanceFieldMip::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 234–237

```
236 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
```

<a id="sym-1369106"></a>

## FDistanceFieldVolumeData::FDistanceFieldVolumeData

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 266 · prototype

```
FDistanceFieldVolumeData::FDistanceFieldVolumeData()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325440)

<a id="sym-1369107"></a>

## FDistanceFieldVolumeData::GetResourceSizeEx

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 268 · function

```
void FDistanceFieldVolumeData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize) const
```

AST · строки 268–278

```
270 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(*this))
272 Перебор — for (const FSparseDistanceFieldMip& Mip : Mips)
274   Вызывает Mip.GetResourceSizeEx(CumulativeResourceSize)
277 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(AlwaysLoadedMip.GetAllocatedSize())
```

<a id="sym-1369108"></a>

## FDistanceFieldVolumeData::GetResourceSizeBytes

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 280 · function

```
SIZE_T FDistanceFieldVolumeData::GetResourceSizeBytes() const
```

AST · строки 280–285

```
282 Объявляет — FResourceSizeEx ResSize;
283 Вызывает GetResourceSizeEx(ResSize)
284 Возвращает ResSize.GetTotalMemoryBytes()
```

<a id="sym-1369109"></a>

## FDistanceFieldVolumeData::IsValid

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 287 · function

```
bool FDistanceFieldVolumeData::IsValid() const
```

AST · строки 287–290

```
289 Возвращает Mips[0].IndirectionDimensions.GetMax() > 0
```

<a id="sym-1369110"></a>

## FDistanceFieldVolumeData::CacheDerivedData

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 295 · prototype

```
void FDistanceFieldVolumeData::CacheDerivedData(const FString & InStaticMeshDerivedDataKey,const ITargetPlatform * TargetPlatform,UStaticMesh * Mesh,class FStaticMeshRenderData & RenderData,UStaticMesh * GenerateSource,float DistanceFieldResolutionScale,bool bGenerateDistanceFieldAsIfTwoSided)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325438)

<a id="sym-1369111"></a>

## FDistanceFieldVolumeData::CacheDerivedData

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 297 · prototype

```
void FDistanceFieldVolumeData::CacheDerivedData(UStaticMesh * Mesh,UStaticMesh * GenerateSource,float DistanceFieldResolutionScale,bool bGenerateDistanceFieldAsIfTwoSided)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325439)

<a id="sym-1369112"></a>

## FDistanceFieldVolumeData::Serialize

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 301 · prototype

```
void FDistanceFieldVolumeData::Serialize(FArchive & Ar,UObject * Owner)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325441)

<a id="sym-1369113"></a>

## FDistanceFieldVolumeData::GetId

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 303 · function

```
uint64 FDistanceFieldVolumeData::GetId() const
```

AST · строки 303–303

```
303 Возвращает Id
```

<a id="sym-1369114"></a>

## FAsyncDistanceFieldTaskWorker::FAsyncDistanceFieldTaskWorker

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 310 · function

```
FAsyncDistanceFieldTaskWorker::FAsyncDistanceFieldTaskWorker(FAsyncDistanceFieldTask & InTask)
```

AST · строки 310–313

```
311 Инициализирует — : Task(InTask)
312 Пустое тело функции.
```

<a id="sym-1369115"></a>

## FAsyncDistanceFieldTaskWorker::GetStatId

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 315 · function

```
TStatId FAsyncDistanceFieldTaskWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncDistanceFieldTaskWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncDistanceFieldTaskWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1369116"></a>

## FAsyncDistanceFieldTaskWorker::DoWork

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 320 · prototype

```
void FAsyncDistanceFieldTaskWorker::DoWork()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325450)

<a id="sym-1369117"></a>

## FAsyncDistanceFieldTask::FAsyncDistanceFieldTask

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 330 · prototype

```
FAsyncDistanceFieldTask::FAsyncDistanceFieldTask()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325442)

<a id="sym-1369118"></a>

## FDistanceFieldAsyncQueue::FDistanceFieldAsyncQueue

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 353 · prototype

```
FDistanceFieldAsyncQueue::FDistanceFieldAsyncQueue()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325445)

<a id="sym-1369119"></a>

## FDistanceFieldAsyncQueue::~FDistanceFieldAsyncQueue

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 355 · prototype

```
FDistanceFieldAsyncQueue::~FDistanceFieldAsyncQueue()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325447)

<a id="sym-1369120"></a>

## FDistanceFieldAsyncQueue::AddTask

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 358 · prototype

```
void FDistanceFieldAsyncQueue::AddTask(FAsyncDistanceFieldTask * Task)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325467)

Комментарий исходника

```
Adds a new build task. (Thread-Safe)
```

<a id="sym-1369121"></a>

## FDistanceFieldAsyncQueue::CancelBuild

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 361 · prototype

```
void FDistanceFieldAsyncQueue::CancelBuild(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325468)

Комментарий исходника

```
Cancel the build on this specific static mesh or block until it is completed if already started.
```

<a id="sym-1369122"></a>

## FDistanceFieldAsyncQueue::CancelBuilds

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 364 · prototype

```
void FDistanceFieldAsyncQueue::CancelBuilds(const TSet<UStaticMesh * > & InStaticMeshes)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325469)

Комментарий исходника

```
Cancel the build on these meshes or block until they are completed if already started.
```

<a id="sym-1369123"></a>

## FDistanceFieldAsyncQueue::CancelAllOutstandingBuilds

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 367 · prototype

```
void FDistanceFieldAsyncQueue::CancelAllOutstandingBuilds()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325471)

Комментарий исходника

```
Blocks the main thread until the async build are either canceled or completed.
```

<a id="sym-1369124"></a>

## FDistanceFieldAsyncQueue::BlockUntilBuildComplete

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 370 · prototype

```
void FDistanceFieldAsyncQueue::BlockUntilBuildComplete(UStaticMesh * StaticMesh,bool bWarnIfBlocked)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325474)

Комментарий исходника

```
Blocks the main thread until the async build of the specified mesh is complete.
```

<a id="sym-1369125"></a>

## FDistanceFieldAsyncQueue::BlockUntilAllBuildsComplete

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 373 · prototype

```
void FDistanceFieldAsyncQueue::BlockUntilAllBuildsComplete()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325475)

Комментарий исходника

```
Blocks the main thread until all async builds complete.
```

<a id="sym-1369126"></a>

## FDistanceFieldAsyncQueue::ProcessAsyncTasks

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 376 · prototype

```
void FDistanceFieldAsyncQueue::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325477)

Комментарий исходника

```
Called once per frame, fetches completed tasks and applies them to the scene.
```

<a id="sym-1369127"></a>

## FDistanceFieldAsyncQueue::ProcessAsyncTasksForMesh

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 379 · prototype

```
void FDistanceFieldAsyncQueue::ProcessAsyncTasksForMesh(const UStaticMesh * InStaticMesh,bool bLimitExecutionTime=false)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325478)

Комментарий исходника

```
Fetches completed tasks for a specific static mesh and applies them to the scene
```

<a id="sym-1369128"></a>

## FDistanceFieldAsyncQueue::Shutdown

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 382 · prototype

```
void FDistanceFieldAsyncQueue::Shutdown()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325479)

Комментарий исходника

```
Blocks until it is safe to shut down (worker threads are idle).
```

<a id="sym-1369129"></a>

## FDistanceFieldAsyncQueue::GetNumOutstandingTasks

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 384 · function

```
int32 FDistanceFieldAsyncQueue::GetNumOutstandingTasks() const
```

AST · строки 384–388

```
386 Объявляет — FScopeLock Lock(&CriticalSection);
387 Возвращает ReferencedTasks.Num()
```

<a id="sym-1369130"></a>

## FDistanceFieldAsyncQueue::GetNumOutstandingTasks

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 391 · prototype

```
int32 FDistanceFieldAsyncQueue::GetNumOutstandingTasks(const UStaticMesh * InStaticMesh) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325473)

Комментарий исходника

```
Returns the number of outstanding referenced tasks for a specific static mesh.
```

<a id="sym-1369131"></a>

## FDistanceFieldAsyncQueue::GetStaticAssetTypeName

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 394 · prototype

```
FName FDistanceFieldAsyncQueue::GetStaticAssetTypeName()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325451)

Комментарий исходника

```
Get the name of the asset type this compiler handles
```

<a id="sym-1369132"></a>

## FDistanceFieldAsyncQueue::GetAssetTypeName

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 397 · prototype

```
FName FDistanceFieldAsyncQueue::GetAssetTypeName() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325452)

<a id="sym-1369133"></a>

## FDistanceFieldAsyncQueue::GetAssetNameFormat

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 398 · prototype

```
FTextFormat FDistanceFieldAsyncQueue::GetAssetNameFormat() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325453)

<a id="sym-1369134"></a>

## FDistanceFieldAsyncQueue::GetDependentTypeNames

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 399 · prototype

```
TArrayView<FName> FDistanceFieldAsyncQueue::GetDependentTypeNames() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325454)

<a id="sym-1369135"></a>

## FDistanceFieldAsyncQueue::GetNumRemainingAssets

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 400 · prototype

```
int32 FDistanceFieldAsyncQueue::GetNumRemainingAssets() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325455)

<a id="sym-1369136"></a>

## FDistanceFieldAsyncQueue::FinishAllCompilation

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 401 · prototype

```
void FDistanceFieldAsyncQueue::FinishAllCompilation()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325456)

<a id="sym-1369137"></a>

## FDistanceFieldAsyncQueue::ProcessPendingTasks

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 404 · prototype

```
void FDistanceFieldAsyncQueue::ProcessPendingTasks()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325465)

<a id="sym-1369138"></a>

## FDistanceFieldAsyncQueue::ProcessPendingTasksForMesh

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 405 · prototype

```
void FDistanceFieldAsyncQueue::ProcessPendingTasksForMesh(const UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325466)

<a id="sym-1369139"></a>

## FDistanceFieldAsyncQueue::Build

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 410 · prototype

```
void FDistanceFieldAsyncQueue::Build(FAsyncDistanceFieldTask * Task)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325476)

Комментарий исходника

```
Builds a single task. Called from the worker thread.
```

<a id="sym-1369140"></a>

## FDistanceFieldAsyncQueue::RescheduleBackgroundTask

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 413 · prototype

```
void FDistanceFieldAsyncQueue::RescheduleBackgroundTask(FAsyncDistanceFieldTask * InTask,EQueuedWorkPriority InPriority)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325472)

Комментарий исходника

```
Change the priority of the background task.
```

<a id="sym-1369141"></a>

## FDistanceFieldAsyncQueue::StartBackgroundTask

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 416 · prototype

```
void FDistanceFieldAsyncQueue::StartBackgroundTask(FAsyncDistanceFieldTask * Task)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325464)

Комментарий исходника

```
Task will be sent to a background worker.
```

<a id="sym-1369142"></a>

## FDistanceFieldAsyncQueue::CancelAndDeleteTaskByPredicate

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 419 · prototype

```
void FDistanceFieldAsyncQueue::CancelAndDeleteTaskByPredicate(TFunctionRef<bool (FAsyncDistanceFieldTask *)> ShouldCancelPredicate)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325461)

Комментарий исходника

```
Cancel or finish any work for any task matching the predicate.
```

<a id="sym-1369143"></a>

## FDistanceFieldAsyncQueue::CancelAndDeleteTask

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 422 · prototype

```
void FDistanceFieldAsyncQueue::CancelAndDeleteTask(const TSet<FAsyncDistanceFieldTask * > & Tasks)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325463)

Комментарий исходника

```
Cancel or finish any work for the given task.
```

<a id="sym-1369144"></a>

## FDistanceFieldAsyncQueue::FinishCompilationForObjects

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 425 · prototype

```
void FDistanceFieldAsyncQueue::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325457)

Комментарий исходника

```
Handle generic finish compilation
```

<a id="sym-1369145"></a>

## FDistanceFieldAsyncQueue::MarkCompilationAsCanceled

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 428 · prototype

```
void FDistanceFieldAsyncQueue::MarkCompilationAsCanceled(TArrayView<UObject * const> InObjects)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325458)

Комментарий исходника

```
Mark compilation of the provided objects as canceled.
```

<a id="sym-1369146"></a>

## FDistanceFieldAsyncQueue::IsTaskInvalid

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 431 · prototype

```
bool FDistanceFieldAsyncQueue::IsTaskInvalid(FAsyncDistanceFieldTask * Task) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325460)

Комментарий исходника

```
Return whether the task has become invalid and should be cancelled (i.e. reference unreachable objects)
```

<a id="sym-1369147"></a>

## FDistanceFieldAsyncQueue::OnPostReachabilityAnalysis

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 434 · prototype

```
void FDistanceFieldAsyncQueue::OnPostReachabilityAnalysis()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325448)

Комментарий исходника

```
Used to cancel tasks that are not needed anymore when garbage collection occurs
```

<a id="sym-1369148"></a>

## FDistanceFieldAsyncQueue::OnAssetPostCompile

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 437 · prototype

```
void FDistanceFieldAsyncQueue::OnAssetPostCompile(const TArray<FAssetCompileData> & CompiledAssets)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325443)

Комментарий исходника

```
Get notified when static mesh finish compiling
```

<a id="sym-1369149"></a>

## FDistanceFieldAsyncQueue::FinalizeAsyncTask

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 441 · prototype

```
void FDistanceFieldAsyncQueue::FinalizeAsyncTask(FAsyncDistanceFieldTask * InTask,FObjectCacheContextScope & InObjectCacheScope) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325444)

Комментарий исходника

```
Finishes a singular async task to completion, but does not delete it
```

<a id="sym-1369150"></a>

## AppendDistanceFieldConstantsToClassSchema

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 471 · prototype

```
void AppendDistanceFieldConstantsToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325435)

Комментарий исходника

```
IncrementalCook: Any UClass that serializes cooked data with data loaded from DDC with key created from
BuildDistanceFieldDerivedDataKey must add the version numbers for that calculation to their ClassSchema,
to invalidate their cooked data when those constants change. This function handles that appending.
```

<a id="sym-1369151"></a>

## BuildDistanceFieldDerivedDataKey

Source/Runtime/Engine/Public/DistanceFieldAtlas.h, строка 473 · prototype

```
FString BuildDistanceFieldDerivedDataKey(const FString & InMeshKey)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325436)

<a id="sym-1369152"></a>

## FDistanceFieldDownsampling::CanDownsample

Source/Runtime/Engine/Public/DistanceFieldDownsampling.h, строка 25 · prototype

```
bool FDistanceFieldDownsampling::CanDownsample()
```

Реализация для этой записи пока не установлена.

<a id="sym-1369153"></a>

## FDistanceFieldDownsampling::GetDownsampledSize

Source/Runtime/Engine/Public/DistanceFieldDownsampling.h, строка 26 · prototype

```
void FDistanceFieldDownsampling::GetDownsampledSize(const FIntVector & Size,float Factor,FIntVector & OutDownsampledSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1369154"></a>

## FDistanceFieldDownsampling::FillDownsamplingTask

Source/Runtime/Engine/Public/DistanceFieldDownsampling.h, строка 27 · prototype

```
void FDistanceFieldDownsampling::FillDownsamplingTask(const FIntVector & SrcSize,const FIntVector & DstSize,const FIntVector & OffsetInAtlas,EPixelFormat Format,FDistanceFieldDownsamplingDataTask & OutDataTask,FUpdateTexture3DData & OutTextureUpdateData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1369155"></a>

## FDistanceFieldDownsampling::DispatchDownsampleTasks

Source/Runtime/Engine/Public/DistanceFieldDownsampling.h, строка 28 · prototype

```
void FDistanceFieldDownsampling::DispatchDownsampleTasks(FRDGBuilder & GraphBuilder,FRHIUnorderedAccessView * DFAtlasUAV,ERHIFeatureLevel::Type FeatureLevel,TArray<FDistanceFieldDownsamplingDataTask> & DownsamplingTasks,TArray<FUpdateTexture3DData> & UpdateTextureData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1369156"></a>

## FDistanceFieldDownsampling::DispatchDownsampleTasks

Source/Runtime/Engine/Public/DistanceFieldDownsampling.h, строка 31 · prototype

```
void FDistanceFieldDownsampling::DispatchDownsampleTasks(FRHICommandListImmediate & RHICmdList,FRHIUnorderedAccessView * DFAtlasUAV,ERHIFeatureLevel::Type FeatureLevel,TArray<FDistanceFieldDownsamplingDataTask> & DownsamplingTasks,TArray<FUpdateTexture3DData> & UpdateTextureData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1369157"></a>

## FDistributionLookupTable::FDistributionLookupTable

Source/Runtime/Engine/Public/Distributions.h, строка 49 · function

```
FDistributionLookupTable::FDistributionLookupTable()
```

AST · строки 49–57

```
50 Инициализирует — : TimeScale(0.0f) , TimeBias(0.0f) , Op(RDO_Uninitialized) , EntryCount(0) , EntryStride(0) , SubEntryStride(0) , LockFlag(0)
57 Пустое тело функции.
```

<a id="sym-1369158"></a>

## FDistributionLookupTable::Empty

Source/Runtime/Engine/Public/Distributions.h, строка 62 · function

```
void FDistributionLookupTable::Empty()
```

AST · строки 62–71

```
64 Записывает в Op значение RDO_Uninitialized
65 Записывает в EntryCount значение 0
66 Записывает в EntryStride значение 0
67 Записывает в SubEntryStride значение 0
68 Записывает в TimeScale значение 0.0f
69 Записывает в TimeBias значение 0.0f
70 Записывает в LockFlag значение 0
```

<a id="sym-1369159"></a>

## FDistributionLookupTable::IsEmpty

Source/Runtime/Engine/Public/Distributions.h, строка 76 · function

```
bool FDistributionLookupTable::IsEmpty() const
```

AST · строки 76–79

```
78 Возвращает Values.Num() == 0 || EntryCount == 0
```

<a id="sym-1369160"></a>

## FDistributionLookupTable::GetValuesPerEntry

Source/Runtime/Engine/Public/Distributions.h, строка 84 · function

```
float FDistributionLookupTable::GetValuesPerEntry() const
```

AST · строки 84–87

```
86 Возвращает (float)(EntryStride - SubEntryStride)
```

<a id="sym-1369161"></a>

## FDistributionLookupTable::GetValueCount

Source/Runtime/Engine/Public/Distributions.h, строка 92 · function

```
float FDistributionLookupTable::GetValueCount() const
```

AST · строки 92–95

```
94 Возвращает (float)(Values.Num())
```

<a id="sym-1369162"></a>

## FDistributionLookupTable::GetEntry

Source/Runtime/Engine/Public/Distributions.h, строка 106 · function

```
void FDistributionLookupTable::GetEntry(float Time,const float * & Entry1,const float * & Entry2,float & LerpAlpha) const
```

AST · строки 106–122

```
109 Обновляет Time операцией -= с TimeBias
110 Обновляет Time операцией *= с TimeScale
111 Записывает в Time значение FMath::FloatSelect( Time, Time, 0.0f )
114 Записывает в LerpAlpha значение FMath::Fractional(Time)
117 Объявляет — const uint32 Index = FMath::TruncToInt(Time);
118 Объявляет — const uint32 Index1 = FMath::Min<uint32>( Index + 0, EntryCount - 1 ) * EntryStride;
119 Объявляет — const uint32 Index2 = FMath::Min<uint32>( Index + 1, EntryCount - 1 ) * EntryStride;
120 Записывает в Entry1 значение &Values[Index1]
121 Записывает в Entry2 значение &Values[Index2]
```

<a id="sym-1369163"></a>

## FDistributionLookupTable::GetRange

Source/Runtime/Engine/Public/Distributions.h, строка 130 · function

```
void FDistributionLookupTable::GetRange(float * OutMinValues,float * OutMaxValues)
```

AST · строки 130–155

```
132 Если ( EntryCount > 0 )
134   Объявляет — const int32 ValuesPerEntry = (int32)GetValuesPerEntry();
135   Объявляет — const float* Entry = Values.GetData();
138   Цикл — for ( int32 ValueIndex = 0; ValueIndex < ValuesPerEntry; ++ValueIndex )
140     Записывает в OutMinValues[ValueIndex] значение Entry[ValueIndex]
141     Записывает в OutMaxValues[ValueIndex] значение Entry[ValueIndex + SubEntryStride]
145   Цикл — for ( int32 EntryIndex = 1; EntryIndex < EntryCount; ++EntryIndex )
147     Обновляет Entry операцией += с EntryStride
148     Цикл — for ( int32 ValueIndex = 0; ValueIndex < ValuesPerEntry; ++ValueIndex )
150       Записывает в OutMinValues[ValueIndex] значение FMath::Min( OutMinValues[ValueIndex], Entry[ValueIndex] )
151       Записывает в OutMaxValues[ValueIndex] значение FMath::Max( OutMaxValues[ValueIndex], Entry[ValueIndex + SubEntryStride] )
```

<a id="sym-1369164"></a>

## FRawDistribution::FRawDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 167 · function

```
FRawDistribution::FRawDistribution()
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-1369165"></a>

## FRawDistribution::Serialize

Source/Runtime/Engine/Public/Distributions.h, строка 176 · prototype

```
bool FRawDistribution::Serialize(FArchive & Ar)
```

Комментарий исходника

```
Serialization.
@param Ar - The archive with which to serialize.
@returns true if serialization was successful.
```

<a id="sym-1369166"></a>

## FRawDistribution::GetValue

Source/Runtime/Engine/Public/Distributions.h, строка 185 · prototype

```
void FRawDistribution::GetValue(float Time,float * Value,int32 NumCoords,int32 Extreme,struct FRandomStream * InRandomStream) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325532)

Комментарий исходника

```
Calcuate the float or vector value at the given time 
@param Time The time to evaluate
@param Value An array of (1 or 3) FLOATs to receive the values
@param NumCoords The number of floats in the Value array
@param Extreme For distributions that use one of the extremes, this is which extreme to use
```

<a id="sym-1369167"></a>

## FRawDistribution::GetValue1

Source/Runtime/Engine/Public/Distributions.h, строка 188 · prototype

```
void FRawDistribution::GetValue1(float Time,float * Value,int32 Extreme,struct FRandomStream * InRandomStream) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325526)

Комментарий исходника

```
prebaked versions of these
```

<a id="sym-1369168"></a>

## FRawDistribution::GetValue3

Source/Runtime/Engine/Public/Distributions.h, строка 189 · prototype

```
void FRawDistribution::GetValue3(float Time,float * Value,int32 Extreme,struct FRandomStream * InRandomStream) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325527)

<a id="sym-1369169"></a>

## FRawDistribution::GetValue1None

Source/Runtime/Engine/Public/Distributions.h, строка 190 · function

```
void FRawDistribution::GetValue1None(float Time,float * InValue) const
```

AST · строки 190–200

```
192 Объявляет — float* Value = InValue;
193 Объявляет — const float* Entry1;
194 Объявляет — const float* Entry2;
195 Объявляет — float LerpAlpha = 0.0f;
196 Вызывает LookupTable.GetEntry(Time, Entry1, Entry2, LerpAlpha)
197 Объявляет — const float* NewEntry1 = Entry1;
198 Объявляет — const float* NewEntry2 = Entry2;
199 Записывает в Value[0] значение FMath::Lerp(NewEntry1[0], NewEntry2[0], LerpAlpha)
```

<a id="sym-1369170"></a>

## FRawDistribution::GetValue3None

Source/Runtime/Engine/Public/Distributions.h, строка 201 · function

```
void FRawDistribution::GetValue3None(float Time,float * InValue) const
```

AST · строки 201–216

```
203 Объявляет — float* Value = InValue;
204 Объявляет — const float* Entry1;
205 Объявляет — const float* Entry2;
206 Объявляет — float LerpAlpha = 0.0f;
207 Вызывает LookupTable.GetEntry(Time, Entry1, Entry2, LerpAlpha)
208 Объявляет — const float* NewEntry1 = Entry1;
209 Объявляет — const float* NewEntry2 = Entry2;
210 Объявляет — float T0 = FMath::Lerp(NewEntry1[0], NewEntry2[0], LerpAlpha);
211 Объявляет — float T1 = FMath::Lerp(NewEntry1[1], NewEntry2[1], LerpAlpha);
212 Объявляет — float T2 = FMath::Lerp(NewEntry1[2], NewEntry2[2], LerpAlpha);
213 Записывает в Value[0] значение T0
214 Записывает в Value[1] значение T1
215 Записывает в Value[2] значение T2
```

<a id="sym-1369171"></a>

## FRawDistribution::GetValue1Extreme

Source/Runtime/Engine/Public/Distributions.h, строка 217 · prototype

```
void FRawDistribution::GetValue1Extreme(float Time,float * Value,int32 Extreme,struct FRandomStream * InRandomStream) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325528)

<a id="sym-1369172"></a>

## FRawDistribution::GetValue3Extreme

Source/Runtime/Engine/Public/Distributions.h, строка 218 · prototype

```
void FRawDistribution::GetValue3Extreme(float Time,float * Value,int32 Extreme,struct FRandomStream * InRandomStream) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325529)

<a id="sym-1369173"></a>

## FRawDistribution::GetValue1Random

Source/Runtime/Engine/Public/Distributions.h, строка 219 · prototype

```
void FRawDistribution::GetValue1Random(float Time,float * Value,struct FRandomStream * InRandomStream) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325530)

<a id="sym-1369174"></a>

## FRawDistribution::GetValue3Random

Source/Runtime/Engine/Public/Distributions.h, строка 220 · prototype

```
void FRawDistribution::GetValue3Random(float Time,float * Value,struct FRandomStream * InRandomStream) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325531)

<a id="sym-1369175"></a>

## FRawDistribution::IsSimple

Source/Runtime/Engine/Public/Distributions.h, строка 222 · function

```
bool FRawDistribution::IsSimple()
```

Результат определяет оператор == для левого операнда LookupTable.Op и правого операнда RDO_None.

AST · строки 222–225

```
224 Возвращает LookupTable.Op == RDO_None
```

<a id="sym-1369176"></a>

## FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty

Source/Runtime/Engine/Public/Distributions.h, строка 235 · prototype

```
UObject * FRawDistribution::TryGetDistributionObjectFromRawDistributionProperty(FStructProperty * Property,uint8 * Data)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325533)

Комментарий исходника

```
Return the UDistribution* variable if the given StructProperty
points to a FRawDistribution* struct
@param Property Some UStructProperty
@param Data Memory that owns the property
@return The UDisitribution* object if this is a FRawDistribution* struct, 
        or NULL otherwise
```

<a id="sym-1369177"></a>

## FFloatDistribution::FFloatDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 256 · prototype

```
FFloatDistribution::FFloatDistribution()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325569)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1369178"></a>

## FFloatDistribution::GetValue

Source/Runtime/Engine/Public/Distributions.h, строка 263 · function

```
void FFloatDistribution::GetValue(float Time,float * RESTRICT OutValue) const
```

AST · строки 263–273

```
265 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 1 )
267 Объявляет — const float* Entry1;
268 Объявляет — const float* Entry2;
269 Объявляет — float Alpha;
271 Вызывает LookupTable.GetEntry( Time, Entry1, Entry2, Alpha )
272 Записывает в OutValue[0] значение FMath::Lerp( Entry1[0], Entry2[0], Alpha )
```

<a id="sym-1369179"></a>

## FFloatDistribution::GetRandomValue

Source/Runtime/Engine/Public/Distributions.h, строка 281 · function

```
void FFloatDistribution::GetRandomValue(float Time,float * RESTRICT OutValue,FRandomStream & RandomStream) const
```

AST · строки 281–297

```
283 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 1 )
285 Объявляет — const float* Entry1;
286 Объявляет — const float* Entry2;
287 Объявляет — float Alpha;
288 Объявляет — float RandomAlpha;
289 Объявляет — float MinValue, MaxValue;
290 Объявляет — const int32 SubEntryStride = LookupTable.SubEntryStride;
292 Вызывает LookupTable.GetEntry( Time, Entry1, Entry2, Alpha )
293 Записывает в MinValue значение FMath::Lerp( Entry1[0], Entry2[0], Alpha )
294 Записывает в MaxValue значение FMath::Lerp( Entry1[SubEntryStride], Entry2[SubEntryStride], Alpha )
295 Записывает в RandomAlpha значение RandomStream.GetFraction()
296 Записывает в OutValue[0] значение FMath::Lerp( MinValue, MaxValue, RandomAlpha )
```

<a id="sym-1369180"></a>

## FFloatDistribution::GetRange

Source/Runtime/Engine/Public/Distributions.h, строка 304 · function

```
void FFloatDistribution::GetRange(float * OutMin,float * OutMax)
```

Передаёт управление LookupTable.GetRange с аргументами  OutMin, OutMax . Сам вызов записан как отдельная инструкция.

AST · строки 304–307

```
306 Вызывает LookupTable.GetRange( OutMin, OutMax )
```

<a id="sym-1369181"></a>

## FVectorDistribution::FVectorDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 325 · prototype

```
FVectorDistribution::FVectorDistribution()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325570)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1369182"></a>

## FVectorDistribution::GetValue

Source/Runtime/Engine/Public/Distributions.h, строка 332 · function

```
void FVectorDistribution::GetValue(float Time,float * RESTRICT OutValue) const
```

AST · строки 332–344

```
334 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
336 Объявляет — const float* Entry1;
337 Объявляет — const float* Entry2;
338 Объявляет — float Alpha;
340 Вызывает LookupTable.GetEntry( Time, Entry1, Entry2, Alpha )
341 Записывает в OutValue[0] значение FMath::Lerp( Entry1[0], Entry2[0], Alpha )
342 Записывает в OutValue[1] значение FMath::Lerp( Entry1[1], Entry2[1], Alpha )
343 Записывает в OutValue[2] значение FMath::Lerp( Entry1[2], Entry2[2], Alpha )
```

<a id="sym-1369183"></a>

## FVectorDistribution::GetRandomValue

Source/Runtime/Engine/Public/Distributions.h, строка 352 · function

```
void FVectorDistribution::GetRandomValue(float Time,float * RESTRICT OutValue,FRandomStream & RandomStream) const
```

AST · строки 352–380

```
354 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 3 )
356 Объявляет — const float* Entry1;
357 Объявляет — const float* Entry2;
358 Объявляет — float Alpha;
359 Объявляет — float RandomAlpha[3];
360 Объявляет — float MinValue[3], MaxValue[3];
361 Объявляет — const int32 SubEntryStride = LookupTable.SubEntryStride;
363 Вызывает LookupTable.GetEntry( Time, Entry1, Entry2, Alpha )
365 Записывает в MinValue[0] значение FMath::Lerp( Entry1[0], Entry2[0], Alpha )
366 Записывает в MinValue[1] значение FMath::Lerp( Entry1[1], Entry2[1], Alpha )
367 Записывает в MinValue[2] значение FMath::Lerp( Entry1[2], Entry2[2], Alpha )
369 Записывает в MaxValue[0] значение FMath::Lerp( Entry1[SubEntryStride + 0], Entry2[SubEntryStride + 0], Alpha )
370 Записывает в MaxValue[1] значение FMath::Lerp( Entry1[SubEntryStride + 1], Entry2[SubEntryStride + 1], Alpha )
371 Записывает в MaxValue[2] значение FMath::Lerp( Entry1[SubEntryStride + 2], Entry2[SubEntryStride + 2], Alpha )
373 Записывает в RandomAlpha[0] значение RandomStream.GetFraction()
374 Записывает в RandomAlpha[1] значение RandomStream.GetFraction()
375 Записывает в RandomAlpha[2] значение RandomStream.GetFraction()
377 Записывает в OutValue[0] значение FMath::Lerp( MinValue[0], MaxValue[0], RandomAlpha[0] )
378 Записывает в OutValue[1] значение FMath::Lerp( MinValue[1], MaxValue[1], RandomAlpha[1] )
379 Записывает в OutValue[2] значение FMath::Lerp( MinValue[2], MaxValue[2], RandomAlpha[2] )
```

<a id="sym-1369184"></a>

## FVectorDistribution::GetRange

Source/Runtime/Engine/Public/Distributions.h, строка 387 · function

```
void FVectorDistribution::GetRange(FVector3f * OutMin,FVector3f * OutMax)
```

AST · строки 387–390

```
389 Вызывает LookupTable.GetRange((float*)OutMin, (float*)OutMax)
```

<a id="sym-1369185"></a>

## FVectorDistribution::GetRange

Source/Runtime/Engine/Public/Distributions.h, строка 393 · function

```
void FVectorDistribution::GetRange(FVector3d * OutMin,FVector3d * OutMax)
```

AST · строки 393–399

```
395 Объявляет — FVector3f OutMinFloat, OutMaxFloat;
396 Вызывает GetRange(&OutMinFloat, &OutMaxFloat)
397 Записывает в *OutMin значение FVector3d(OutMinFloat)
398 Записывает в *OutMax значение FVector3d(OutMaxFloat)
```

<a id="sym-1369186"></a>

## FVector4Distribution::FVector4Distribution

Source/Runtime/Engine/Public/Distributions.h, строка 416 · prototype

```
FVector4Distribution::FVector4Distribution()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325571)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1369187"></a>

## FVector4Distribution::GetValue

Source/Runtime/Engine/Public/Distributions.h, строка 423 · function

```
void FVector4Distribution::GetValue(float Time,float * RESTRICT OutValue) const
```

AST · строки 423–436

```
425 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 4 )
427 Объявляет — const float* Entry1;
428 Объявляет — const float* Entry2;
429 Объявляет — float Alpha;
431 Вызывает LookupTable.GetEntry( Time, Entry1, Entry2, Alpha )
432 Записывает в OutValue[0] значение FMath::Lerp( Entry1[0], Entry2[0], Alpha )
433 Записывает в OutValue[1] значение FMath::Lerp( Entry1[1], Entry2[1], Alpha )
434 Записывает в OutValue[2] значение FMath::Lerp( Entry1[2], Entry2[2], Alpha )
435 Записывает в OutValue[3] значение FMath::Lerp( Entry1[3], Entry2[3], Alpha )
```

<a id="sym-1369188"></a>

## FVector4Distribution::GetRandomValue

Source/Runtime/Engine/Public/Distributions.h, строка 444 · function

```
void FVector4Distribution::GetRandomValue(float Time,float * RESTRICT OutValue,FRandomStream & RandomStream) const
```

AST · строки 444–476

```
446 Вызывает checkDistribution( LookupTable.GetValuesPerEntry() == 4 )
448 Объявляет — const float* Entry1;
449 Объявляет — const float* Entry2;
450 Объявляет — float Alpha;
451 Объявляет — float RandomAlpha[4];
452 Объявляет — float MinValue[4], MaxValue[4];
453 Объявляет — const int32 SubEntryStride = LookupTable.SubEntryStride;
455 Вызывает LookupTable.GetEntry( Time, Entry1, Entry2, Alpha )
457 Записывает в MinValue[0] значение FMath::Lerp( Entry1[0], Entry2[0], Alpha )
458 Записывает в MinValue[1] значение FMath::Lerp( Entry1[1], Entry2[1], Alpha )
459 Записывает в MinValue[2] значение FMath::Lerp( Entry1[2], Entry2[2], Alpha )
460 Записывает в MinValue[3] значение FMath::Lerp( Entry1[3], Entry2[3], Alpha )
462 Записывает в MaxValue[0] значение FMath::Lerp( Entry1[SubEntryStride + 0], Entry2[SubEntryStride + 0], Alpha )
463 Записывает в MaxValue[1] значение FMath::Lerp( Entry1[SubEntryStride + 1], Entry2[SubEntryStride + 1], Alpha )
464 Записывает в MaxValue[2] значение FMath::Lerp( Entry1[SubEntryStride + 2], Entry2[SubEntryStride + 2], Alpha )
465 Записывает в MaxValue[3] значение FMath::Lerp( Entry1[SubEntryStride + 3], Entry2[SubEntryStride + 3], Alpha )
467 Записывает в RandomAlpha[0] значение RandomStream.GetFraction()
468 Записывает в RandomAlpha[1] значение RandomStream.GetFraction()
469 Записывает в RandomAlpha[2] значение RandomStream.GetFraction()
470 Записывает в RandomAlpha[3] значение RandomStream.GetFraction()
472 Записывает в OutValue[0] значение FMath::Lerp( MinValue[0], MaxValue[0], RandomAlpha[0] )
473 Записывает в OutValue[1] значение FMath::Lerp( MinValue[1], MaxValue[1], RandomAlpha[1] )
474 Записывает в OutValue[2] значение FMath::Lerp( MinValue[2], MaxValue[2], RandomAlpha[2] )
475 Записывает в OutValue[3] значение FMath::Lerp( MinValue[3], MaxValue[3], RandomAlpha[3] )
```

<a id="sym-1369189"></a>

## FVector4Distribution::GetRange

Source/Runtime/Engine/Public/Distributions.h, строка 483 · function

```
void FVector4Distribution::GetRange(FVector4f * OutMin,FVector4f * OutMax)
```

AST · строки 483–486

```
485 Вызывает LookupTable.GetRange( (float*)OutMin, (float*)OutMax )
```

<a id="sym-1369190"></a>

## FVector4Distribution::GetRange

Source/Runtime/Engine/Public/Distributions.h, строка 489 · function

```
void FVector4Distribution::GetRange(FVector4d * OutMin,FVector4d * OutMax)
```

AST · строки 489–495

```
491 Объявляет — FVector4f OutMinFloat, OutMaxFloat;
492 Вызывает GetRange(&OutMinFloat, &OutMaxFloat)
493 Записывает в *OutMin значение (FVector4d)OutMinFloat
494 Записывает в *OutMax значение (FVector4d)OutMaxFloat
```

<a id="sym-1369191"></a>

## FComposableDistribution::BuildFloat

Source/Runtime/Engine/Public/Distributions.h, строка 526 · prototype

```
void FComposableDistribution::BuildFloat(class FFloatDistribution & OutDistribution,const class FComposableFloatDistribution & X)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325572)

Комментарий исходника

```
Constructs a type-safe floating point distribution.
@param OutDistribution - The distribution to build.
@param X - The source distribution.
```

<a id="sym-1369192"></a>

## FComposableDistribution::BuildVector

Source/Runtime/Engine/Public/Distributions.h, строка 533 · prototype

```
void FComposableDistribution::BuildVector(class FVectorDistribution & OutDistribution,const class FComposableVectorDistribution & XYZ)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325573)

Комментарий исходника

```
Constructs a type-safe vector distribution.
@param OutDistribution - The distribution to build.
@param XYZ - The source distribution.
```

<a id="sym-1369193"></a>

## FComposableDistribution::BuildVector4

Source/Runtime/Engine/Public/Distributions.h, строка 541 · prototype

```
void FComposableDistribution::BuildVector4(class FVector4Distribution & OutDistribution,const class FComposableVectorDistribution & XYZ,const class FComposableFloatDistribution & W)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325574)

Комментарий исходника

```
Constructs a type-safe 4-vector distribution.
@param OutDistribution - The distribution to build.
@param XYZ - The source distribution for the X, Y, and Z components.
@param W - The source distribution for the W component.
```

<a id="sym-1369194"></a>

## FComposableDistribution::BuildVector4

Source/Runtime/Engine/Public/Distributions.h, строка 550 · prototype

```
void FComposableDistribution::BuildVector4(class FVector4Distribution & OutDistribution,const class FComposableVectorDistribution & XY,const class FComposableFloatDistribution & Z,const class FComposableFloatDistribution & W)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325575)

Комментарий исходника

```
Constructs a type-safe 4-vector distribution.
@param OutDistribution - The distribution to build.
@param XY - The source distribution for the X and Y components.
@param Z - The source distribution for the Z component.
@param W - The source distribution for the W component.
```

<a id="sym-1369195"></a>

## FComposableDistribution::BuildVector4

Source/Runtime/Engine/Public/Distributions.h, строка 564 · prototype

```
void FComposableDistribution::BuildVector4(class FVector4Distribution & OutDistribution,const class FComposableFloatDistribution & X,const class FComposableFloatDistribution & Y,const class FComposableFloatDistribution & Z,const class FComposableFloatDistribution & W)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325576)

Комментарий исходника

```
Constructs a type-safe 4-vector distribution.
@param OutDistribution - The distribution to build.
@param X - The source distribution for the X component.
@param Y - The source distribution for the Y component.
@param Z - The source distribution for the Z component.
@param W - The source distribution for the W component.
```

<a id="sym-1369196"></a>

## FComposableDistribution::QuantizeVector4

Source/Runtime/Engine/Public/Distributions.h, строка 577 · prototype

```
void FComposableDistribution::QuantizeVector4(TArray<FColor> & OutQuantizedSamples,FVector4 & OutScale,FVector4 & OutBias,const class FVector4Distribution & Distribution)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325577)

Комментарий исходника

```
Quantizes a 4-component vector distribution.
@param OutQuantizedSamples - The quantized samples in the distribution.
@param OutScale - Scale to apply to quantized samples.
@param OutBias - Bias to apply to quantized samples.
```

<a id="sym-1369197"></a>

## FComposableDistribution::FComposableDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 588 · function

```
FComposableDistribution::FComposableDistribution()
```

AST · строки 588–588

```
588 Пустое тело функции.
```

<a id="sym-1369198"></a>

## FComposableDistribution::~FComposableDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 591 · prototype

```
FComposableDistribution::~FComposableDistribution()
```

Явное объявление · строки 591–591

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369199"></a>

## FComposableDistribution::FComposableDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 594 · function

```
FComposableDistribution::FComposableDistribution(const FComposableDistribution & Other)
```

AST · строки 594–597

```
595 Инициализирует — : LookupTable( Other.LookupTable )
596 Пустое тело функции.
```

<a id="sym-1369200"></a>

## FComposableDistribution::operator =

Source/Runtime/Engine/Public/Distributions.h, строка 600 · function

```
const FComposableDistribution & FComposableDistribution::operator =(const FComposableDistribution & Other)
```

Границы Ctags · строки 600–604

```
602 Записывает в LookupTable значение Other.LookupTable
603 Возвращает *this
```

<a id="sym-1369201"></a>

## FComposableFloatDistribution::FComposableFloatDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 614 · prototype

```
FComposableFloatDistribution::FComposableFloatDistribution()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325578)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1369202"></a>

## FComposableFloatDistribution::FComposableFloatDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 617 · function

```
FComposableFloatDistribution::FComposableFloatDistribution(const FComposableFloatDistribution & Other)
```

AST · строки 617–620

```
618 Инициализирует — : FComposableDistribution( Other )
619 Пустое тело функции.
```

<a id="sym-1369203"></a>

## FComposableFloatDistribution::operator =

Source/Runtime/Engine/Public/Distributions.h, строка 623 · function

```
const FComposableFloatDistribution & FComposableFloatDistribution::operator =(const FComposableFloatDistribution & Other)
```

Границы Ctags · строки 623–627

```
625 Вызывает FComposableDistribution::operator=( Other )
626 Возвращает *this
```

<a id="sym-1369204"></a>

## FComposableFloatDistribution::Initialize

Source/Runtime/Engine/Public/Distributions.h, строка 632 · prototype

```
void FComposableFloatDistribution::Initialize(const class UDistributionFloat * FloatDistribution)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325579)

Комментарий исходника

```
Initializes this distribution from that specified.
```

<a id="sym-1369205"></a>

## FComposableFloatDistribution::InitializeWithConstant

Source/Runtime/Engine/Public/Distributions.h, строка 637 · prototype

```
void FComposableFloatDistribution::InitializeWithConstant(float Value)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325580)

Комментарий исходника

```
Initializes this distribution with a constant value.
```

<a id="sym-1369206"></a>

## FComposableFloatDistribution::ScaleByConstant

Source/Runtime/Engine/Public/Distributions.h, строка 642 · prototype

```
void FComposableFloatDistribution::ScaleByConstant(float Scale)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325581)

Комментарий исходника

```
Scales each sample in the distribution by a constant.
```

<a id="sym-1369207"></a>

## FComposableFloatDistribution::ScaleByDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 647 · prototype

```
void FComposableFloatDistribution::ScaleByDistribution(const class UDistributionFloat * FloatDistribution)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325582)

Комментарий исходника

```
Scale each sample in the distribution by the corresponding sample in another distribution.
```

<a id="sym-1369208"></a>

## FComposableFloatDistribution::AddDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 652 · prototype

```
void FComposableFloatDistribution::AddDistribution(const class UDistributionFloat * FloatDistribution)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325583)

Комментарий исходника

```
Adds each sample in the distribution to the corresponding sample in another distribution.
```

<a id="sym-1369209"></a>

## FComposableFloatDistribution::Normalize

Source/Runtime/Engine/Public/Distributions.h, строка 657 · prototype

```
void FComposableFloatDistribution::Normalize(float * OutScale,float * OutBias)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325584)

Комментарий исходника

```
Normalizes each value to [0,1] and return a scale and bias to reconstruct the original values.
```

<a id="sym-1369210"></a>

## FComposableFloatDistribution::Resample

Source/Runtime/Engine/Public/Distributions.h, строка 662 · prototype

```
void FComposableFloatDistribution::Resample(float MinIn,float MaxIn)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325585)

Комментарий исходника

```
Resamples the distribution to include only information from [MinIn,MaxIn].
```

<a id="sym-1369211"></a>

## FComposableVectorDistribution::FComposableVectorDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 669 · prototype

```
FComposableVectorDistribution::FComposableVectorDistribution()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325586)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1369212"></a>

## FComposableVectorDistribution::FComposableVectorDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 672 · function

```
FComposableVectorDistribution::FComposableVectorDistribution(const FComposableVectorDistribution & Other)
```

AST · строки 672–675

```
673 Инициализирует — : FComposableDistribution( Other )
674 Пустое тело функции.
```

<a id="sym-1369213"></a>

## FComposableVectorDistribution::operator =

Source/Runtime/Engine/Public/Distributions.h, строка 678 · function

```
const FComposableVectorDistribution & FComposableVectorDistribution::operator =(const FComposableVectorDistribution & Other)
```

Границы Ctags · строки 678–682

```
680 Вызывает FComposableDistribution::operator=( Other )
681 Возвращает *this
```

<a id="sym-1369214"></a>

## FComposableVectorDistribution::Initialize

Source/Runtime/Engine/Public/Distributions.h, строка 687 · prototype

```
void FComposableVectorDistribution::Initialize(const class UDistributionVector * VectorDistribution)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325587)

Комментарий исходника

```
Initializes this distribution from that specified.
```

<a id="sym-1369215"></a>

## FComposableVectorDistribution::InitializeWithConstant

Source/Runtime/Engine/Public/Distributions.h, строка 692 · prototype

```
void FComposableVectorDistribution::InitializeWithConstant(const FVector & Value)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325588)

Комментарий исходника

```
Initializes this distribution with a constant value.
```

<a id="sym-1369216"></a>

## FComposableVectorDistribution::ScaleByConstant

Source/Runtime/Engine/Public/Distributions.h, строка 697 · prototype

```
void FComposableVectorDistribution::ScaleByConstant(float Scale)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325589)

Комментарий исходника

```
Scales each sample in the distribution by a constant.
```

<a id="sym-1369217"></a>

## FComposableVectorDistribution::ScaleByConstantVector

Source/Runtime/Engine/Public/Distributions.h, строка 702 · prototype

```
void FComposableVectorDistribution::ScaleByConstantVector(const FVector & Scale)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325590)

Комментарий исходника

```
Scales each sample in the distribution by a constant vector.
```

<a id="sym-1369218"></a>

## FComposableVectorDistribution::AddConstantVector

Source/Runtime/Engine/Public/Distributions.h, строка 707 · prototype

```
void FComposableVectorDistribution::AddConstantVector(const FVector & Value)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325591)

Комментарий исходника

```
Adds a constant vector to each sample in the distribution.
```

<a id="sym-1369219"></a>

## FComposableVectorDistribution::ScaleByDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 712 · prototype

```
void FComposableVectorDistribution::ScaleByDistribution(const class UDistributionFloat * FloatDistribution)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325592)

Комментарий исходника

```
Scale each sample in the distribution by the corresponding sample in another distribution.
```

<a id="sym-1369220"></a>

## FComposableVectorDistribution::ScaleByVectorDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 717 · prototype

```
void FComposableVectorDistribution::ScaleByVectorDistribution(const class UDistributionVector * VectorDistribution)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325593)

Комментарий исходника

```
Scale each sample in the distribution by the corresponding sample in another distribution.
```

<a id="sym-1369221"></a>

## FComposableVectorDistribution::AddDistribution

Source/Runtime/Engine/Public/Distributions.h, строка 722 · prototype

```
void FComposableVectorDistribution::AddDistribution(const class UDistributionVector * VectorDistribution)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325594)

Комментарий исходника

```
Adds each sample in the distribution to the corresponding sample in another distribution.
```

<a id="sym-1369222"></a>

## FComposableVectorDistribution::Splat

Source/Runtime/Engine/Public/Distributions.h, строка 727 · prototype

```
void FComposableVectorDistribution::Splat(int32 ChannelIndex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325595)

Комментарий исходника

```
Splats the specified channel to all channels in the distribution.
```

<a id="sym-1369223"></a>

## FComposableVectorDistribution::Resample

Source/Runtime/Engine/Public/Distributions.h, строка 732 · prototype

```
void FComposableVectorDistribution::Resample(float MinIn,float MaxIn)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325596)

Комментарий исходника

```
Resamples the distribution to include only information from [MinIn,MaxIn].
```

<a id="sym-1369224"></a>

## FlushPersistentDebugLines

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 20 · prototype

```
void FlushPersistentDebugLines(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369268)

Комментарий исходника

```
Flush persistent lines
```

<a id="sym-1369225"></a>

## DrawDebugLine

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 22 · prototype

```
void DrawDebugLine(const UWorld * InWorld,FVector const & LineStart,FVector const & LineEnd,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369269)

Комментарий исходника

```
Draw a debug line
```

<a id="sym-1369226"></a>

## DrawDebugPoint

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 24 · prototype

```
void DrawDebugPoint(const UWorld * InWorld,FVector const & Position,float Size,FColor const & PointColor,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369270)

Комментарий исходника

```
Draw a debug point
```

<a id="sym-1369227"></a>

## DrawDebugDirectionalArrow

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 26 · prototype

```
void DrawDebugDirectionalArrow(const UWorld * InWorld,FVector const & LineStart,FVector const & LineEnd,float ArrowSize,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369271)

Комментарий исходника

```
Draw directional arrow *
```

<a id="sym-1369228"></a>

## DrawDebugBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 28 · prototype

```
void DrawDebugBox(const UWorld * InWorld,FVector const & Center,FVector const & Extent,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369272)

Комментарий исходника

```
Draw a debug box
```

<a id="sym-1369229"></a>

## DrawDebugBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 30 · prototype

```
void DrawDebugBox(const UWorld * InWorld,FVector const & Center,FVector const & Extent,const FQuat & Rotation,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369273)

Комментарий исходника

```
Draw a debug box with rotation
```

<a id="sym-1369230"></a>

## DrawDebugCoordinateSystem

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 32 · prototype

```
void DrawDebugCoordinateSystem(const UWorld * InWorld,FVector const & AxisLoc,FRotator const & AxisRot,float Scale,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369274)

Комментарий исходника

```
Draw Debug coordinate system
```

<a id="sym-1369231"></a>

## DrawDebugCrosshairs

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 34 · prototype

```
void DrawDebugCrosshairs(const UWorld * InWorld,FVector const & AxisLoc,FRotator const & AxisRot,float Scale,const FColor & Color=FColor::White,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369275)

Комментарий исходника

```
Draw Debug crosshair
```

<a id="sym-1369232"></a>

## DrawDebugCircle

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 36 · prototype

```
void DrawDebugCircle(const UWorld * InWorld,const FMatrix & TransformMatrix,double Radius,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f,bool bDrawAxis=true)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369276)

Комментарий исходника

```
Draw Debug Circle
```

<a id="sym-1369233"></a>

## DrawDebugCircle

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 38 · prototype

```
void DrawDebugCircle(const UWorld * InWorld,FVector Center,double Radius,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f,FVector YAxis=FVector (0.f,1.f,0.f),FVector ZAxis=FVector (0.f,0.f,1.f),bool bDrawAxis=true)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369277)

Комментарий исходника

```
Draw Debug Circle
```

<a id="sym-1369234"></a>

## DrawDebugCircleArc

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 40 · prototype

```
void DrawDebugCircleArc(const UWorld * InWorld,const FVector & Center,float Radius,const FVector & Direction,float AngleWidth,int32 Segments,const FColor & Color,bool PersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325808)

Комментарий исходника

```
Draw Debug Circle Arc
```

<a id="sym-1369235"></a>

## DrawDebugCircleArc

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 41 · prototype

```
void DrawDebugCircleArc(const UWorld * InWorld,const FVector & Center,float Radius,const FQuat & Rotation,float AngleWidth,int32 Segments,const FColor & Color,bool PersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325809)

<a id="sym-1369236"></a>

## DrawDebug2DDonut

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 43 · prototype

```
void DrawDebug2DDonut(const UWorld * InWorld,const FMatrix & TransformMatrix,float InnerRadius,float OuterRadius,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369279)

Комментарий исходника

```
Draw Debug 2D donut
```

<a id="sym-1369237"></a>

## DrawDebugSphere

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 45 · prototype

```
void DrawDebugSphere(const UWorld * InWorld,FVector const & Center,float Radius,int32 Segments,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369280)

Комментарий исходника

```
Draw a debug sphere
```

<a id="sym-1369238"></a>

## DrawDebugCylinder

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 47 · prototype

```
void DrawDebugCylinder(const UWorld * InWorld,FVector const & Start,FVector const & End,float Radius,int32 Segments,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369281)

Комментарий исходника

```
Draw a debug cylinder
```

<a id="sym-1369239"></a>

## DrawDebugCone

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 49 · prototype

```
void DrawDebugCone(const UWorld * InWorld,FVector const & Origin,FVector const & Direction,float Length,float AngleWidth,float AngleHeight,int32 NumSides,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369282)

Комментарий исходника

```
Draw a debug cone. AngleWidth and AngleHeight are given in radians
```

<a id="sym-1369240"></a>

## DrawDebugAltCone

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 51 · prototype

```
void DrawDebugAltCone(const UWorld * InWorld,FVector const & Origin,FRotator const & Rotation,float Length,float AngleWidth,float AngleHeight,FColor const & DrawColor,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369283)

Комментарий исходника

```
Used by gameplay when defining a cone by a vertical and horizontal dot products.
```

<a id="sym-1369241"></a>

## DrawDebugString

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 52 · prototype

```
void DrawDebugString(const UWorld * InWorld,FVector const & TextLocation,const FString & Text,class AActor * TestBaseActor=NULL,FColor const & TextColor=FColor::White,float Duration=-1.000000,bool bDrawShadow=false,float FontScale=1.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369284)

<a id="sym-1369242"></a>

## DrawDebugFrustum

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 53 · prototype

```
void DrawDebugFrustum(const UWorld * InWorld,const FMatrix & FrustumToWorld,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369285)

<a id="sym-1369243"></a>

## DrawCircle

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 55 · prototype

```
void DrawCircle(const UWorld * InWorld,const FVector & Base,const FVector & X,const FVector & Y,const FColor & Color,double Radius,int32 NumSides,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369286)

Комментарий исходника

```
Draw a circle using user define axis and radius
```

<a id="sym-1369244"></a>

## DrawDebugCapsule

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 57 · prototype

```
void DrawDebugCapsule(const UWorld * InWorld,FVector const & Center,float HalfHeight,float Radius,const FQuat & Rotation,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369287)

Комментарий исходника

```
Draw a capsule using the LineBatcher
```

<a id="sym-1369245"></a>

## DrawDebugCamera

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 59 · prototype

```
void DrawDebugCamera(const UWorld * InWorld,FVector const & Location,FRotator const & Rotation,float FOVDeg,float Scale=1.f,FColor const & Color=FColor::White,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369288)

Комментарий исходника

```
Draw a debug camera shape.  FOV is full angle in degrees.
```

<a id="sym-1369246"></a>

## DrawCentripetalCatmullRomSpline

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 61 · prototype

```
void DrawCentripetalCatmullRomSpline(const UWorld * InWorld,TConstArrayView<FVector> Points,FColor const & Color,float Alpha=0.5f,int32 NumSamplesPerSegment=8,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369289)

Комментарий исходника

```
Draw a centripetal catmull rom spline. Alpha values between 0 and 1
```

<a id="sym-1369247"></a>

## DrawCentripetalCatmullRomSpline

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 62 · prototype

```
void DrawCentripetalCatmullRomSpline(const UWorld * InWorld,TConstArrayView<FVector> Points,TConstArrayView<FColor> Colors,float Alpha=0.5f,int32 NumSamplesPerSegment=8,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369290)

<a id="sym-1369248"></a>

## FlushDebugStrings

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 64 · prototype

```
void FlushDebugStrings(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369291)

<a id="sym-1369249"></a>

## DrawDebugSolidBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 68 · prototype

```
void DrawDebugSolidBox(const UWorld * InWorld,FBox const & Box,FColor const & Color,const FTransform & Transform=FTransform::Identity,bool bPersistent=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369292)

Комментарий исходника

```
Draw a Debug box with optional transform.
```

<a id="sym-1369250"></a>

## DrawDebugSolidBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 70 · prototype

```
void DrawDebugSolidBox(const UWorld * InWorld,FVector const & Center,FVector const & Extent,FColor const & Color,bool bPersistent=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369293)

Комментарий исходника

```
Draw a Debug box from (Center, Extent) with no rotation (axis-aligned)
```

<a id="sym-1369251"></a>

## DrawDebugSolidBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 72 · prototype

```
void DrawDebugSolidBox(const UWorld * InWorld,FVector const & Center,FVector const & Extent,FQuat const & Rotation,FColor const & Color,bool bPersistent=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369294)

Комментарий исходника

```
Draw a Debug box from (Center, Extent) with specified Rotation
```

<a id="sym-1369252"></a>

## DrawDebugMesh

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 74 · prototype

```
void DrawDebugMesh(const UWorld * InWorld,TArray<FVector> const & Verts,TArray<int32> const & Indices,FColor const & Color,bool bPersistent=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369295)

<a id="sym-1369253"></a>

## DrawDebugSolidPlane

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 75 · prototype

```
void DrawDebugSolidPlane(const UWorld * InWorld,FPlane const & P,FVector const & Loc,float Size,FColor const & Color,bool bPersistent=false,float LifeTime=-1,uint8 DepthPriority=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369296)

<a id="sym-1369254"></a>

## DrawDebugSolidPlane

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 76 · prototype

```
void DrawDebugSolidPlane(const UWorld * InWorld,FPlane const & P,FVector const & Loc,FVector2D const & Extents,FColor const & Color,bool bPersistent=false,float LifeTime=-1,uint8 DepthPriority=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369297)

<a id="sym-1369255"></a>

## DrawDebugFloatHistory

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 79 · prototype

```
void DrawDebugFloatHistory(UWorld const & WorldRef,FDebugFloatHistory const & FloatHistory,FTransform const & DrawTransform,FVector2D const & DrawSize,FColor const & DrawColor,bool const & bPersistent=false,float const & LifeTime=-1.f,uint8 const & DepthPriority=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369298)

Комментарий исходника

```
Draws a 2D Histogram of size 'DrawSize' based FDebugFloatHistory struct, using DrawTransform for the position in the world.
```

<a id="sym-1369256"></a>

## DrawDebugFloatHistory

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 82 · prototype

```
void DrawDebugFloatHistory(UWorld const & WorldRef,FDebugFloatHistory const & FloatHistory,FVector const & DrawLocation,FVector2D const & DrawSize,FColor const & DrawColor,bool const & bPersistent=false,float const & LifeTime=-1.f,uint8 const & DepthPriority=0)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369299)

Комментарий исходника

```
Draws a 2D Histogram of size 'DrawSize' based FDebugFloatHistory struct, using DrawLocation for the location in the world, rotation will face camera of first player.
```

<a id="sym-1369257"></a>

## DrawDebugCanvas2DLine

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 93 · prototype

```
void DrawDebugCanvas2DLine(UCanvas * Canvas,const FVector & Start,const FVector & End,const FLinearColor & LineColor)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369300)

<a id="sym-1369258"></a>

## DrawDebugCanvas2DLine

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 94 · prototype

```
void DrawDebugCanvas2DLine(UCanvas * Canvas,const FVector2D & StartPosition,const FVector2D & EndPosition,const FLinearColor & LineColor,const float & LineThickness=1.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369301)

<a id="sym-1369259"></a>

## DrawDebugCanvas2DCircle

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 95 · prototype

```
void DrawDebugCanvas2DCircle(UCanvas * Canvas,const FVector2D & Center,float Radius,int32 NumSides,const FLinearColor & LineColor,const float & LineThickness=1.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369302)

<a id="sym-1369260"></a>

## DrawDebugCanvas2DBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 96 · prototype

```
void DrawDebugCanvas2DBox(UCanvas * Canvas,const FBox2D & Box,const FLinearColor & LineColor,const float & LineThickness=1.f)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369303)

<a id="sym-1369261"></a>

## DrawDebugCanvasLine

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 108 · prototype

```
void DrawDebugCanvasLine(UCanvas * Canvas,const FVector & Start,const FVector & End,const FLinearColor & LineColor)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369304)

<a id="sym-1369262"></a>

## DrawDebugCanvasCircle

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 121 · prototype

```
void DrawDebugCanvasCircle(UCanvas * Canvas,const FVector & Base,const FVector & X,const FVector & Y,FColor Color,float Radius,int32 NumSides)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369305)

Комментарий исходника

```
Draws a circle using lines.

@param	Canvas		The Canvas to draw on.
@param	Base			Center of the circle.
@param	X				X alignment axis to draw along.
@param	Y				Y alignment axis to draw along.
@param	Color			Color of the circle.
@param	Radius			Radius of the circle.
@param	NumSides		Numbers of sides that the circle has.
```

<a id="sym-1369263"></a>

## DrawDebugCanvasHalfCircle

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 134 · prototype

```
void DrawDebugCanvasHalfCircle(UCanvas * Canvas,const FVector & Base,const FVector & X,const FVector & Y,FColor Color,float Radius,int32 NumSides)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369306)

Комментарий исходника

```
Draws a half circle using lines.

@param	Canvas			The Canvas to draw on.
@param	Base			Center of the circle.
@param	X				X alignment axis to draw along.
@param	Y				Y alignment axis to draw along.
@param	Color			Color of the circle.
@param	Radius			Radius of the circle.
@param	NumSides		Numbers of sides that the circle has.
```

<a id="sym-1369264"></a>

## DrawDebugCanvasWireSphere

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 145 · prototype

```
void DrawDebugCanvasWireSphere(UCanvas * Canvas,const FVector & Base,FColor Color,float Radius,int32 NumSides)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369307)

Комментарий исходника

```
Draws a sphere using circles.

@param	Canvas		The Canvas to draw on.
@param	Base			Center of the sphere.
@param	Color			Color of the sphere.
@param	Radius			Radius of the sphere.
@param	NumSides		Numbers of sides that the circle has.
```

<a id="sym-1369265"></a>

## DrawDebugCanvasWireCone

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 157 · prototype

```
void DrawDebugCanvasWireCone(UCanvas * Canvas,const FTransform & Transform,float ConeRadius,float ConeAngle,int32 ConeSides,FColor Color)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369308)

Комментарий исходника

```
Draws a wireframe cone

@param	Canvas			Canvas to draw on
@param	Transform		Generic transform to apply (ex. a local-to-world transform).
@param	ConeRadius		Radius of the cone.
@param	ConeAngle		Angle of the cone.
@param	ConeSides		Numbers of sides that the cone has.
@param	Color			Color of the cone.
```

<a id="sym-1369266"></a>

## DrawDebugCanvasWireBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 167 · prototype

```
void DrawDebugCanvasWireBox(UCanvas * Canvas,const FMatrix & Transform,const FBox & Box,FColor Color)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369309)

Комментарий исходника

```
Draws a box using lines.

@param	Canvas			The Canvas to draw on.
@param	Transform		Transform to apply to the capsule.
@param	Box				The box to be drawn.
@param	Color			Color of the capsule.
```

<a id="sym-1369267"></a>

## DrawDebugCanvasCapsule

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 178 · prototype

```
void DrawDebugCanvasCapsule(UCanvas * Canvas,const FMatrix & Transform,float HalfLength,float Radius,const FColor & LineColor)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369310)

Комментарий исходника

```
Draws a capsule using lines.

@param	Canvas			The Canvas to draw on.
@param	Transform		Transform to apply to the capsule.
@param	HalfLength		Distance from the center of the capsule to the tip (including the cap)
@param	Radius			Radius of the capsule.
@param	Color			Color of the capsule.
```

<a id="sym-1369268"></a>

## FlushPersistentDebugLines

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 184 · function

```
void FlushPersistentDebugLines(const UWorld * InWorld)
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-1369269"></a>

## DrawDebugLine

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 185 · function

```
void DrawDebugLine(const UWorld * InWorld,FVector const & LineStart,FVector const & LineEnd,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-1369270"></a>

## DrawDebugPoint

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 186 · function

```
void DrawDebugPoint(const UWorld * InWorld,FVector const & Position,float Size,FColor const & PointColor,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-1369271"></a>

## DrawDebugDirectionalArrow

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 187 · function

```
void DrawDebugDirectionalArrow(const UWorld * InWorld,FVector const & LineStart,FVector const & LineEnd,float ArrowSize,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1369272"></a>

## DrawDebugBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 188 · function

```
void DrawDebugBox(const UWorld * InWorld,FVector const & Center,FVector const & Extent,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1369273"></a>

## DrawDebugBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 189 · function

```
void DrawDebugBox(const UWorld * InWorld,FVector const & Center,FVector const & Extent,const FQuat & Rotation,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-1369274"></a>

## DrawDebugCoordinateSystem

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 190 · function

```
void DrawDebugCoordinateSystem(const UWorld * InWorld,FVector const & AxisLoc,FRotator const & AxisRot,float Scale,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-1369275"></a>

## DrawDebugCrosshairs

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 191 · function

```
void DrawDebugCrosshairs(const UWorld * InWorld,FVector const & AxisLoc,FRotator const & AxisRot,float Scale,const FColor & Color=FColor::White,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1369276"></a>

## DrawDebugCircle

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 192 · function

```
void DrawDebugCircle(const UWorld * InWorld,const FMatrix & TransformMatrix,double Radius,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f,bool bDrawAxis=true)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1369277"></a>

## DrawDebugCircle

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 193 · function

```
void DrawDebugCircle(const UWorld * InWorld,FVector Center,double Radius,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f,FVector YAxis=FVector (0.f,1.f,0.f),FVector ZAxis=FVector (0.f,0.f,1.f),bool bDrawAxis=true)
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-1369278"></a>

## DrawDebugCircleArc

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 194 · function

```
void DrawDebugCircleArc(const UWorld * InWorld,FVector const & Center,float Radius,FVector const & Direction,float AngleWidth,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-1369279"></a>

## DrawDebug2DDonut

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 195 · function

```
void DrawDebug2DDonut(const UWorld * InWorld,const FMatrix & TransformMatrix,float InnerRadius,float OuterRadius,int32 Segments,const FColor & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-1369280"></a>

## DrawDebugSphere

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 196 · function

```
void DrawDebugSphere(const UWorld * InWorld,FVector const & Center,float Radius,int32 Segments,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1369281"></a>

## DrawDebugCylinder

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 197 · function

```
void DrawDebugCylinder(const UWorld * InWorld,FVector const & Start,FVector const & End,float Radius,int32 Segments,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-1369282"></a>

## DrawDebugCone

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 198 · function

```
void DrawDebugCone(const UWorld * InWorld,FVector const & Origin,FVector const & Direction,float Length,float AngleWidth,float AngleHeight,int32 NumSides,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-1369283"></a>

## DrawDebugAltCone

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 199 · function

```
void DrawDebugAltCone(const UWorld * InWorld,FVector const & Origin,FRotator const & Rotation,float Length,float AngleWidth,float AngleHeight,FColor const & DrawColor,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-1369284"></a>

## DrawDebugString

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 200 · function

```
void DrawDebugString(const UWorld * InWorld,FVector const & TextLocation,const FString & Text,class AActor * TestBaseActor=NULL,FColor const & TextColor=FColor::White,float Duration=-1.000000,bool bDrawShadow=false,float FontScale=1.f)
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1369285"></a>

## DrawDebugFrustum

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 201 · function

```
void DrawDebugFrustum(const UWorld * InWorld,const FMatrix & FrustumToWorld,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1369286"></a>

## DrawCircle

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 202 · function

```
void DrawCircle(const UWorld * InWorld,const FVector & Base,const FVector & X,const FVector & Y,const FColor & Color,double Radius,int32 NumSides,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0)
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-1369287"></a>

## DrawDebugCapsule

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 203 · function

```
void DrawDebugCapsule(const UWorld * InWorld,FVector const & Center,float HalfHeight,float Radius,const FQuat & Rotation,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0)
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1369288"></a>

## DrawDebugCamera

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 204 · function

```
void DrawDebugCamera(const UWorld * InWorld,FVector const & Location,FRotator const & Rotation,float FOVDeg,float Scale=1.f,FColor const & Color=FColor::White,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-1369289"></a>

## DrawCentripetalCatmullRomSpline

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 205 · function

```
void DrawCentripetalCatmullRomSpline(const UWorld * InWorld,TConstArrayView<FVector> Points,FColor const & Color,float Alpha=0.5f,int32 NumSamplesPerSegment=8,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-1369290"></a>

## DrawCentripetalCatmullRomSpline

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 206 · function

```
void DrawCentripetalCatmullRomSpline(const UWorld * InWorld,TConstArrayView<FVector> Points,TConstArrayView<FColor> Colors,float Alpha=0.5f,int32 NumSamplesPerSegment=8,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0,float Thickness=0.f)
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-1369291"></a>

## FlushDebugStrings

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 207 · function

```
void FlushDebugStrings(const UWorld * InWorld)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1369292"></a>

## DrawDebugSolidBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 208 · function

```
void DrawDebugSolidBox(const UWorld * InWorld,FBox const & Box,FColor const & Color,const FTransform & Transform=FTransform::Identity,bool bPersistent=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-1369293"></a>

## DrawDebugSolidBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 209 · function

```
void DrawDebugSolidBox(const UWorld * InWorld,FVector const & Center,FVector const & Extent,FColor const & Color,bool bPersistent=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-1369294"></a>

## DrawDebugSolidBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 210 · function

```
void DrawDebugSolidBox(const UWorld * InWorld,FVector const & Center,FVector const & Extent,FQuat const & Rotation,FColor const & Color,bool bPersistent=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-1369295"></a>

## DrawDebugMesh

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 211 · function

```
void DrawDebugMesh(const UWorld * InWorld,TArray<FVector> const & Verts,TArray<int32> const & Indices,FColor const & Color,bool bPersistent=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-1369296"></a>

## DrawDebugSolidPlane

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 212 · function

```
void DrawDebugSolidPlane(const UWorld * InWorld,FPlane const & P,FVector const & Loc,float Size,FColor const & Color,bool bPersistent=false,float LifeTime=-1,uint8 DepthPriority=0)
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-1369297"></a>

## DrawDebugSolidPlane

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 213 · function

```
void DrawDebugSolidPlane(const UWorld * InWorld,FPlane const & P,FVector const & Loc,FVector2D const & Extents,FColor const & Color,bool bPersistent=false,float LifeTime=-1,uint8 DepthPriority=0)
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-1369298"></a>

## DrawDebugFloatHistory

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 214 · function

```
void DrawDebugFloatHistory(UWorld const & WorldRef,FDebugFloatHistory const & FloatHistory,FTransform const & DrawTransform,FVector2D const & DrawSize,FColor const & DrawColor,bool const & bPersistent=false,float const & LifeTime=-1.f,uint8 const & DepthPriority=0)
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-1369299"></a>

## DrawDebugFloatHistory

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 215 · function

```
void DrawDebugFloatHistory(UWorld const & WorldRef,FDebugFloatHistory const & FloatHistory,FVector const & DrawLocation,FVector2D const & DrawSize,FColor const & DrawColor,bool const & bPersistent=false,float const & LifeTime=-1.f,uint8 const & DepthPriority=0)
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1369300"></a>

## DrawDebugCanvas2DLine

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 216 · function

```
void DrawDebugCanvas2DLine(UCanvas * Canvas,const FVector & Start,const FVector & End,const FLinearColor & LineColor)
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1369301"></a>

## DrawDebugCanvas2DLine

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 217 · function

```
void DrawDebugCanvas2DLine(UCanvas * Canvas,const FVector2D & StartPosition,const FVector2D & EndPosition,const FLinearColor & LineColor,const float & LineThickness=1.f)
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-1369302"></a>

## DrawDebugCanvas2DCircle

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 218 · function

```
void DrawDebugCanvas2DCircle(UCanvas * Canvas,const FVector2D & Center,float Radius,int32 NumSides,const FLinearColor & LineColor,const float & LineThickness=1.f)
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-1369303"></a>

## DrawDebugCanvas2DBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 219 · function

```
void DrawDebugCanvas2DBox(UCanvas * Canvas,const FBox2D & Box,const FLinearColor & LineColor,const float & LineThickness=1.f)
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1369304"></a>

## DrawDebugCanvasLine

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 220 · function

```
void DrawDebugCanvasLine(UCanvas * Canvas,const FVector & Start,const FVector & End,const FLinearColor & LineColor)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-1369305"></a>

## DrawDebugCanvasCircle

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 221 · function

```
void DrawDebugCanvasCircle(UCanvas * Canvas,const FVector & Base,const FVector & X,const FVector & Y,FColor Color,float Radius,int32 NumSides)
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1369306"></a>

## DrawDebugCanvasHalfCircle

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 222 · function

```
void DrawDebugCanvasHalfCircle(UCanvas * Canvas,const FVector & Base,const FVector & X,const FVector & Y,FColor Color,float Radius,int32 NumSides)
```

AST · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-1369307"></a>

## DrawDebugCanvasWireSphere

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 223 · function

```
void DrawDebugCanvasWireSphere(UCanvas * Canvas,const FVector & Base,FColor Color,float Radius,int32 NumSides)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1369308"></a>

## DrawDebugCanvasWireCone

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 224 · function

```
void DrawDebugCanvasWireCone(UCanvas * Canvas,const FTransform & Transform,float ConeRadius,float ConeAngle,int32 ConeSides,FColor Color)
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-1369309"></a>

## DrawDebugCanvasWireBox

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 225 · function

```
void DrawDebugCanvasWireBox(UCanvas * Canvas,const FMatrix & Transform,const FBox & Box,FColor Color)
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-1369310"></a>

## DrawDebugCanvasCapsule

Source/Runtime/Engine/Public/DrawDebugHelpers.h, строка 226 · function

```
void DrawDebugCanvasCapsule(UCanvas * Canvas,const FMatrix & Transform,float HalfLength,float Radius,const FColor & LineColor)
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1369311"></a>

## FDummyViewport::FDummyViewport

Source/Runtime/Engine/Public/DummyViewport.h, строка 15 · prototype

```
FDummyViewport::FDummyViewport(FViewportClient * const Client)
```

Реализация для этой записи пока не установлена.

<a id="sym-1369312"></a>

## FDummyViewport::Create

Source/Runtime/Engine/Public/DummyViewport.h, строка 17 · prototype

```
TUniquePtr<FDummyViewport> FDummyViewport::Create(const TStrongPtrVariant<FViewportClient> & InClient)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358511)

<a id="sym-1369313"></a>

## FDummyViewport::Create

Source/Runtime/Engine/Public/DummyViewport.h, строка 20 · prototype

```
TUniquePtr<FDummyViewport> FDummyViewport::Create(FViewportClient * InClient)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358512)

<a id="sym-1369314"></a>

## FDummyViewport::FDummyViewport

Source/Runtime/Engine/Public/DummyViewport.h, строка 23 · prototype

```
FDummyViewport::FDummyViewport()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358510)

<a id="sym-1369315"></a>

## FDummyViewport::~FDummyViewport

Source/Runtime/Engine/Public/DummyViewport.h, строка 26 · prototype

```
FDummyViewport::~FDummyViewport()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358513)

<a id="sym-1369316"></a>

## FDummyViewport::SetupHDR

Source/Runtime/Engine/Public/DummyViewport.h, строка 29 · function

```
void FDummyViewport::SetupHDR(EDisplayColorGamut InDisplayColorGamut,EDisplayOutputFormat InDisplayOutputFormat,bool bInSceneHDREnabled)
```

AST · строки 29–34

```
31 Записывает в DisplayColorGamut значение InDisplayColorGamut
32 Записывает в DisplayOutputFormat значение InDisplayOutputFormat
33 Записывает в bSceneHDREnabled значение bInSceneHDREnabled
```

<a id="sym-1369317"></a>

## FDummyViewport::SetInitialSize

Source/Runtime/Engine/Public/DummyViewport.h, строка 36 · function

```
void FDummyViewport::SetInitialSize(FIntPoint InitialSizeXY)
```

AST · строки 36–43

```
38 Если (GetSizeXY() == FIntPoint::ZeroValue)
40   Записывает в SizeX значение InitialSizeXY.X
41   Записывает в SizeY значение InitialSizeXY.Y
```

<a id="sym-1369318"></a>

## FDummyViewport::GetWindow

Source/Runtime/Engine/Public/DummyViewport.h, строка 45 · function

```
void * FDummyViewport::GetWindow()
```

AST · строки 45–45

```
45 Возвращает 0
```

<a id="sym-1369319"></a>

## FDummyViewport::MoveWindow

Source/Runtime/Engine/Public/DummyViewport.h, строка 46 · function

```
void FDummyViewport::MoveWindow(int32 NewPosX,int32 NewPosY,int32 NewSizeX,int32 NewSizeY)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1369320"></a>

## FDummyViewport::Destroy

Source/Runtime/Engine/Public/DummyViewport.h, строка 47 · function

```
void FDummyViewport::Destroy()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1369321"></a>

## FDummyViewport::SetUserFocus

Source/Runtime/Engine/Public/DummyViewport.h, строка 48 · function

```
bool FDummyViewport::SetUserFocus(bool bFocus)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-1369322"></a>

## FDummyViewport::KeyState

Source/Runtime/Engine/Public/DummyViewport.h, строка 49 · function

```
bool FDummyViewport::KeyState(FKey Key) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-1369323"></a>

## FDummyViewport::GetMouseX

Source/Runtime/Engine/Public/DummyViewport.h, строка 50 · function

```
int32 FDummyViewport::GetMouseX() const
```

AST · строки 50–50

```
50 Возвращает 0
```

<a id="sym-1369324"></a>

## FDummyViewport::GetMouseY

Source/Runtime/Engine/Public/DummyViewport.h, строка 51 · function

```
int32 FDummyViewport::GetMouseY() const
```

AST · строки 51–51

```
51 Возвращает 0
```

<a id="sym-1369325"></a>

## FDummyViewport::GetMousePos

Source/Runtime/Engine/Public/DummyViewport.h, строка 52 · function

```
void FDummyViewport::GetMousePos(FIntPoint & MousePosition,const bool bLocalPosition=true)
```

AST · строки 52–52

```
52 Записывает в MousePosition значение FIntPoint(0, 0)
```

<a id="sym-1369326"></a>

## FDummyViewport::SetMouse

Source/Runtime/Engine/Public/DummyViewport.h, строка 53 · function

```
void FDummyViewport::SetMouse(int32 x,int32 y)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1369327"></a>

## FDummyViewport::ProcessInput

Source/Runtime/Engine/Public/DummyViewport.h, строка 54 · function

```
void FDummyViewport::ProcessInput(float DeltaTime)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1369328"></a>

## FDummyViewport::VirtualDesktopPixelToViewport

Source/Runtime/Engine/Public/DummyViewport.h, строка 55 · function

```
FVector2D FDummyViewport::VirtualDesktopPixelToViewport(FIntPoint VirtualDesktopPointPx) const
```

AST · строки 55–55

```
55 Возвращает FVector2D::ZeroVector
```

<a id="sym-1369329"></a>

## FDummyViewport::ViewportToVirtualDesktopPixel

Source/Runtime/Engine/Public/DummyViewport.h, строка 56 · function

```
FIntPoint FDummyViewport::ViewportToVirtualDesktopPixel(FVector2D ViewportCoordinate) const
```

AST · строки 56–56

```
56 Возвращает FIntPoint::ZeroValue
```

<a id="sym-1369330"></a>

## FDummyViewport::InvalidateDisplay

Source/Runtime/Engine/Public/DummyViewport.h, строка 57 · function

```
void FDummyViewport::InvalidateDisplay()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1369331"></a>

## FDummyViewport::DeferInvalidateHitProxy

Source/Runtime/Engine/Public/DummyViewport.h, строка 58 · function

```
void FDummyViewport::DeferInvalidateHitProxy()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1369332"></a>

## FDummyViewport::GetDebugCanvas

Source/Runtime/Engine/Public/DummyViewport.h, строка 59 · function

```
FCanvas * FDummyViewport::GetDebugCanvas()
```

AST · строки 59–59

```
59 Возвращает DebugCanvas
```

<a id="sym-1369333"></a>

## FDummyViewport::GetDisplayColorGamut

Source/Runtime/Engine/Public/DummyViewport.h, строка 60 · prototype

```
EDisplayColorGamut FDummyViewport::GetDisplayColorGamut() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358515)

<a id="sym-1369334"></a>

## FDummyViewport::GetDisplayOutputFormat

Source/Runtime/Engine/Public/DummyViewport.h, строка 61 · prototype

```
EDisplayOutputFormat FDummyViewport::GetDisplayOutputFormat() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358516)

<a id="sym-1369335"></a>

## FDummyViewport::GetSceneHDREnabled

Source/Runtime/Engine/Public/DummyViewport.h, строка 62 · prototype

```
bool FDummyViewport::GetSceneHDREnabled() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358517)

<a id="sym-1369336"></a>

## FDummyViewport::InitRHI

Source/Runtime/Engine/Public/DummyViewport.h, строка 66 · prototype

```
void FDummyViewport::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358514)

Комментарий исходника

```
~ Begin FRenderResource Interface
```

<a id="sym-1369337"></a>

## FDummyViewport::GetFriendlyName

Source/Runtime/Engine/Public/DummyViewport.h, строка 67 · function

```
FString FDummyViewport::GetFriendlyName() const
```

Возвращает результат FString с аргументами "FDummyViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает FString("FDummyViewport")
```

<a id="sym-1369338"></a>

## FDynamicMeshVertex::FDynamicMeshVertex

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 27 · function

```
FDynamicMeshVertex::FDynamicMeshVertex()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1369339"></a>

## FDynamicMeshVertex::FDynamicMeshVertex

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 28 · function

```
FDynamicMeshVertex::FDynamicMeshVertex(const FVector3f & InPosition)
```

AST · строки 28–41

```
28 Инициализирует — : Position(InPosition), TangentX(FVector3f(1,0,0)), TangentZ(FVector3f(0,0,1)), Color(FColor(255,255,255))
35 Записывает в TangentZ.Vector.W значение 127
37 Цикл — for (int i = 0; i < MAX_STATIC_TEXCOORDS; i++)
39   Записывает в TextureCoordinate[i] значение FVector2f::ZeroVector
```

<a id="sym-1369340"></a>

## FDynamicMeshVertex::FDynamicMeshVertex

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 43 · function

```
FDynamicMeshVertex::FDynamicMeshVertex(const FVector3f & InPosition,const FVector2f & InTexCoord,const FColor & InColor)
```

AST · строки 43–56

```
43 Инициализирует — : Position(InPosition), TangentX(FVector3f(1, 0, 0)), TangentZ(FVector3f(0, 0, 1)), Color(InColor)
50 Записывает в TangentZ.Vector.W значение 127
52 Цикл — for (int i = 0; i < MAX_STATIC_TEXCOORDS; i++)
54   Записывает в TextureCoordinate[i] значение InTexCoord
```

<a id="sym-1369341"></a>

## FDynamicMeshVertex::FDynamicMeshVertex

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 58 · function

```
FDynamicMeshVertex::FDynamicMeshVertex(const FVector3f & InPosition,const FVector3f & InTangentX,const FVector3f & InTangentZ,const FVector2f & InTexCoord,const FColor & InColor)
```

AST · строки 58–71

```
58 Инициализирует — : Position(InPosition), TangentX(InTangentX), TangentZ(InTangentZ), Color(InColor)
65 Записывает в TangentZ.Vector.W значение 127
67 Цикл — for (int i = 0; i < MAX_STATIC_TEXCOORDS; i++)
69   Записывает в TextureCoordinate[i] значение InTexCoord
```

<a id="sym-1369342"></a>

## FDynamicMeshVertex::FDynamicMeshVertex

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 73 · function

```
FDynamicMeshVertex::FDynamicMeshVertex(const FVector3f & InPosition,const FVector3f & LayerTexcoords,const FVector2f & WeightmapTexcoords)
```

AST · строки 73–86

```
74 Инициализирует — : Position(InPosition) , TangentX(FVector3f(1, 0, 0)) , TangentZ(FVector3f(0, 0, 1)) , Color(FColor::White)
80 Записывает в TangentZ.Vector.W значение 127
82 Записывает в TextureCoordinate[0] значение FVector2f(LayerTexcoords.X, LayerTexcoords.Y)
83 Записывает в TextureCoordinate[1] значение FVector2f(LayerTexcoords.X, LayerTexcoords.Y)
84 Записывает в TextureCoordinate[2] значение FVector2f(LayerTexcoords.Y, LayerTexcoords.X)
85 Записывает в TextureCoordinate[3] значение WeightmapTexcoords
```

<a id="sym-1369343"></a>

## FDynamicMeshVertex::SetTangents

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 88 · function

```
void FDynamicMeshVertex::SetTangents(const FVector3f & InTangentX,const FVector3f & InTangentY,const FVector3f & InTangentZ)
```

AST · строки 88–94

```
90 Записывает в TangentX значение InTangentX
91 Записывает в TangentZ значение InTangentZ
93 Записывает в TangentZ.Vector.W значение GetBasisDeterminantSignByte(InTangentX,InTangentY,InTangentZ)
```

<a id="sym-1369344"></a>

## FDynamicMeshVertex::GetTangentY

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 96 · function

```
FVector3f FDynamicMeshVertex::GetTangentY() const
```

AST · строки 96–99

```
98 Возвращает FVector3f(GenerateYAxis(TangentX, TangentZ))
```

<a id="sym-1369345"></a>

## FDynamicMeshBufferAllocator::GetIndexBufferSize

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 135 · prototype

```
int32 FDynamicMeshBufferAllocator::GetIndexBufferSize(uint32 NumElements) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325858)

<a id="sym-1369346"></a>

## FDynamicMeshBufferAllocator::GetVertexBufferSize

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 136 · prototype

```
int32 FDynamicMeshBufferAllocator::GetVertexBufferSize(uint32 Stride,uint32 NumElements) const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325859)

<a id="sym-1369347"></a>

## FDynamicMeshBufferAllocator::~FDynamicMeshBufferAllocator

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 137 · prototype

```
FDynamicMeshBufferAllocator::~FDynamicMeshBufferAllocator()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325857)

<a id="sym-1369348"></a>

## FDynamicMeshBufferAllocator::AllocIndexBuffer

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 139 · prototype

```
FBufferRHIRef FDynamicMeshBufferAllocator::AllocIndexBuffer(FRHICommandListBase & RHICmdList,uint32 NumElements)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325861)

<a id="sym-1369349"></a>

## FDynamicMeshBufferAllocator::ReleaseIndexBuffer

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 140 · prototype

```
void FDynamicMeshBufferAllocator::ReleaseIndexBuffer(FBufferRHIRef & IndexBufferRHI)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325862)

<a id="sym-1369350"></a>

## FDynamicMeshBufferAllocator::AllocVertexBuffer

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 141 · prototype

```
FBufferRHIRef FDynamicMeshBufferAllocator::AllocVertexBuffer(FRHICommandListBase & RHICmdList,uint32 Stride,uint32 NumElements)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325864)

<a id="sym-1369351"></a>

## FDynamicMeshBufferAllocator::ReleaseVertexBuffer

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 142 · prototype

```
void FDynamicMeshBufferAllocator::ReleaseVertexBuffer(FBufferRHIRef & VertexBufferRHI)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325865)

<a id="sym-1369352"></a>

## FDynamicMeshBufferAllocator::AllocIndexBuffer

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 145 · prototype

```
FBufferRHIRef FDynamicMeshBufferAllocator::AllocIndexBuffer(uint32 NumElements)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325860)

<a id="sym-1369353"></a>

## FDynamicMeshBufferAllocator::AllocVertexBuffer

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 148 · prototype

```
FBufferRHIRef FDynamicMeshBufferAllocator::AllocVertexBuffer(uint32 Stride,uint32 NumElements)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325863)

<a id="sym-1369354"></a>

## FDynamicMeshBuilder::FDynamicMeshBuilder

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 161 · prototype

```
FDynamicMeshBuilder::FDynamicMeshBuilder(ERHIFeatureLevel::Type InFeatureLevel,uint32 InNumTexCoords=1,uint32 InLightmapCoordinateIndex=0,bool InUse16bitTexCoord=false,FDynamicMeshBufferAllocator * InDynamicMeshBufferAllocator=nullptr)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325891)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1369355"></a>

## FDynamicMeshBuilder::~FDynamicMeshBuilder

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 164 · prototype

```
FDynamicMeshBuilder::~FDynamicMeshBuilder()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325892)

Комментарий исходника

```
Destructor.
```

<a id="sym-1369356"></a>

## FDynamicMeshBuilder::AddVertex

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 167 · prototype

```
int32 FDynamicMeshBuilder::AddVertex(const FVector3f & InPosition,const FVector2f & InTextureCoordinate,const FVector3f & InTangentX,const FVector3f & InTangentY,const FVector3f & InTangentZ,const FColor & InColor)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325893)

Комментарий исходника

```
Adds a vertex to the mesh.
```

<a id="sym-1369357"></a>

## FDynamicMeshBuilder::AddVertex

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 177 · prototype

```
int32 FDynamicMeshBuilder::AddVertex(const FDynamicMeshVertex & InVertex)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325894)

Комментарий исходника

```
Adds a vertex to the mesh.
```

<a id="sym-1369358"></a>

## FDynamicMeshBuilder::AddTriangle

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 180 · prototype

```
void FDynamicMeshBuilder::AddTriangle(int32 V0,int32 V1,int32 V2)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325895)

Комментарий исходника

```
Adds a triangle to the mesh.
```

<a id="sym-1369359"></a>

## FDynamicMeshBuilder::AddVertices

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 183 · prototype

```
int32 FDynamicMeshBuilder::AddVertices(const TArray<FDynamicMeshVertex> & InVertices)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325896)

Комментарий исходника

```
Adds many vertices to the mesh.
```

<a id="sym-1369360"></a>

## FDynamicMeshBuilder::AddTriangles

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 186 · prototype

```
void FDynamicMeshBuilder::AddTriangles(const TArray<uint32> & InIndices)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325897)

Комментарий исходника

```
Add many indices to the mesh.
```

<a id="sym-1369361"></a>

## FDynamicMeshBuilder::ReserveVertices

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 189 · prototype

```
void FDynamicMeshBuilder::ReserveVertices(int32 InNumVertices)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325898)

Комментарий исходника

```
Pre-allocate space for the given number of vertices.
```

<a id="sym-1369362"></a>

## FDynamicMeshBuilder::ReserveTriangles

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 192 · prototype

```
void FDynamicMeshBuilder::ReserveTriangles(int32 InNumTriangles)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325899)

Комментарий исходника

```
Pre-allocate space for the given number of triangles.
```

<a id="sym-1369363"></a>

## FDynamicMeshBuilder::GetMesh

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 195 · prototype

```
void FDynamicMeshBuilder::GetMesh(const FMatrix & LocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,bool bDisableBackfaceCulling,bool bReceivesDecals,int32 ViewIndex,FMeshElementCollector & Collector)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325901)

Комментарий исходника

```
Adds a mesh of what's been built so far to the collector.
```

<a id="sym-1369364"></a>

## FDynamicMeshBuilder::GetMesh

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 196 · prototype

```
void FDynamicMeshBuilder::GetMesh(const FMatrix & LocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,bool bDisableBackfaceCulling,bool bReceivesDecals,bool bUseSelectionOutline,int32 ViewIndex,FMeshElementCollector & Collector,HHitProxy * HitProxy)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325902)

<a id="sym-1369365"></a>

## FDynamicMeshBuilder::GetMesh

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 198 · prototype

```
void FDynamicMeshBuilder::GetMesh(const FMatrix & LocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,bool bDisableBackfaceCulling,bool bReceivesDecals,bool bUseSelectionOutline,int32 ViewIndex,FMeshElementCollector & Collector,const FHitProxyId HitProxyId=FHitProxyId ())
```

[Разбор связанной реализации](symbols-1326.md#sym-1325903)

<a id="sym-1369366"></a>

## FDynamicMeshBuilder::GetMesh

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 200 · prototype

```
void FDynamicMeshBuilder::GetMesh(const FMatrix & LocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,const FDynamicMeshBuilderSettings & Settings,FDynamicMeshDrawOffset const * const DrawOffset,int32 ViewIndex,FMeshElementCollector & Collector,const FHitProxyId HitProxyId=FHitProxyId ())
```

[Разбор связанной реализации](symbols-1326.md#sym-1325904)

<a id="sym-1369367"></a>

## FDynamicMeshBuilder::GetMesh

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 202 · prototype

```
void FDynamicMeshBuilder::GetMesh(const FMatrix & LocalToWorld,const FMatrix & PrevLocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,const FDynamicMeshBuilderSettings & Settings,FDynamicMeshDrawOffset const * const DrawOffset,int32 ViewIndex,FMeshElementCollector & Collector,const FHitProxyId HitProxyId=FHitProxyId ())
```

[Разбор связанной реализации](symbols-1326.md#sym-1325905)

<a id="sym-1369368"></a>

## FDynamicMeshBuilder::GetMeshElement

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 205 · prototype

```
void FDynamicMeshBuilder::GetMeshElement(const FMatrix & LocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,bool bDisableBackfaceCulling,bool bReceivesDecals,int32 ViewIndex,FMeshBuilderOneFrameResources & OneFrameResource,FMeshBatch & Mesh)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325906)

<a id="sym-1369369"></a>

## FDynamicMeshBuilder::GetMeshElement

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 206 · prototype

```
void FDynamicMeshBuilder::GetMeshElement(const FPrimitiveUniformShaderParameters & PrimitiveParams,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,bool bDisableBackfaceCulling,int32 ViewIndex,FMeshBuilderOneFrameResources & OneFrameResource,FMeshBatch & Mesh)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325907)

<a id="sym-1369370"></a>

## FDynamicMeshBuilder::Draw

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 216 · prototype

```
void FDynamicMeshBuilder::Draw(FPrimitiveDrawInterface * PDI,const FMatrix & LocalToWorld,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriorityGroup,bool bDisableBackfaceCulling=false,bool bReceivesDecals=true,const FHitProxyId HitProxyId=FHitProxyId ())
```

[Разбор связанной реализации](symbols-1326.md#sym-1325908)

Комментарий исходника

```
Draws the mesh to the given primitive draw interface.
@param PDI - The primitive draw interface to draw the mesh on.
@param LocalToWorld - The local to world transform to apply to the vertices of the mesh.
@param FMaterialRenderProxy - The material instance to render on the mesh.
@param DepthPriorityGroup - The depth priority group to render the mesh in.
@param HitProxyId - Hit proxy to use for this mesh.  Use INDEX_NONE for no hit proxy.
```

<a id="sym-1369371"></a>

## FDynamicMeshIndexBuffer32::FDynamicMeshIndexBuffer32

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 230 · prototype

```
FDynamicMeshIndexBuffer32::FDynamicMeshIndexBuffer32()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325851)

<a id="sym-1369372"></a>

## FDynamicMeshIndexBuffer32::~FDynamicMeshIndexBuffer32

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 231 · prototype

```
FDynamicMeshIndexBuffer32::~FDynamicMeshIndexBuffer32()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325852)

<a id="sym-1369373"></a>

## FDynamicMeshIndexBuffer32::InitRHI

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 236 · prototype

```
void FDynamicMeshIndexBuffer32::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325853)

<a id="sym-1369374"></a>

## FDynamicMeshIndexBuffer16::FDynamicMeshIndexBuffer16

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 242 · prototype

```
FDynamicMeshIndexBuffer16::FDynamicMeshIndexBuffer16()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325854)

<a id="sym-1369375"></a>

## FDynamicMeshIndexBuffer16::~FDynamicMeshIndexBuffer16

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 243 · prototype

```
FDynamicMeshIndexBuffer16::~FDynamicMeshIndexBuffer16()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325855)

<a id="sym-1369376"></a>

## FDynamicMeshIndexBuffer16::InitRHI

Source/Runtime/Engine/Public/DynamicMeshBuilder.h, строка 248 · prototype

```
void FDynamicMeshIndexBuffer16::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325856)

<a id="sym-1369377"></a>

## FDynamicResolutionHeuristicProxy::FDynamicResolutionHeuristicProxy

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 14 · prototype

```
FDynamicResolutionHeuristicProxy::FDynamicResolutionHeuristicProxy()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325911)

<a id="sym-1369378"></a>

## FDynamicResolutionHeuristicProxy::~FDynamicResolutionHeuristicProxy

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 15 · prototype

```
FDynamicResolutionHeuristicProxy::~FDynamicResolutionHeuristicProxy()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325912)

<a id="sym-1369379"></a>

## FDynamicResolutionHeuristicProxy::Reset_RenderThread

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 18 · prototype

```
void FDynamicResolutionHeuristicProxy::Reset_RenderThread()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325913)

Комментарий исходника

```
Resets the proxy.
```

<a id="sym-1369380"></a>

## FDynamicResolutionHeuristicProxy::CreateNewPreviousFrameTimings_RenderThread

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 21 · prototype

```
void FDynamicResolutionHeuristicProxy::CreateNewPreviousFrameTimings_RenderThread(float GameThreadTimeMs,float RenderThreadTimeMs,float TotalFrameGPUBusyTimeMs)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325915)

Комментарий исходника

```
Create a new previous frame and feeds its timings.
```

<a id="sym-1369381"></a>

## FDynamicResolutionHeuristicProxy::RefreshCurrentFrameResolutionFraction_RenderThread

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 24 · prototype

```
void FDynamicResolutionHeuristicProxy::RefreshCurrentFrameResolutionFraction_RenderThread()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325916)

Комментарий исходника

```
Refresh resolution fraction's from history.
```

<a id="sym-1369382"></a>

## FDynamicResolutionHeuristicProxy::QueryCurrentFrameResolutionFractions

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 27 · function

```
DynamicRenderScaling::TMap<float> FDynamicResolutionHeuristicProxy::QueryCurrentFrameResolutionFractions() const
```

AST · строки 27–31

```
29 Вызывает check(IsInParallelRenderingThread())
30 Возвращает QueryCurrentFrameResolutionFractions_Internal()
```

<a id="sym-1369383"></a>

## FDynamicResolutionHeuristicProxy::GetResolutionFractionsApproximation_GameThread

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 34 · function

```
DynamicRenderScaling::TMap<float> FDynamicResolutionHeuristicProxy::GetResolutionFractionsApproximation_GameThread() const
```

AST · строки 34–38

```
36 Вызывает check(IsInGameThread())
37 Возвращает QueryCurrentFrameResolutionFractions_Internal()
```

<a id="sym-1369384"></a>

## FDynamicResolutionHeuristicProxy::GetResolutionFractionUpperBounds

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 41 · prototype

```
DynamicRenderScaling::TMap<float> FDynamicResolutionHeuristicProxy::GetResolutionFractionUpperBounds() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325920)

Комментарий исходника

```
Returns the view fraction upper bound.
```

<a id="sym-1369385"></a>

## FDynamicResolutionHeuristicProxy::CreateDefaultState

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 44 · prototype

```
TSharedPtr<class IDynamicResolutionState> FDynamicResolutionHeuristicProxy::CreateDefaultState()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325949)

Комментарий исходника

```
Creates a default dynamic resolution state using this proxy that queries GPU timing from the RHI.
```

<a id="sym-1369386"></a>

## FDynamicResolutionHeuristicProxy::SetTemporalUpscaler

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 47 · prototype

```
void FDynamicResolutionHeuristicProxy::SetTemporalUpscaler(const UE::Renderer::Private::ITemporalUpscaler * InTemporalUpscaler)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325917)

Комментарий исходника

```
Applies the minimum/maximum resolution fraction for a third-party temporal upscaler.
```

<a id="sym-1369387"></a>

## FDynamicResolutionHeuristicProxy::FrameHistoryEntry::FrameHistoryEntry

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 64 · function

```
FDynamicResolutionHeuristicProxy::FrameHistoryEntry::FrameHistoryEntry()
```

AST · строки 64–68

```
66 Вызывает ResolutionFractions.SetAll(1.0f)
67 Вызывает BudgetTimingMs.SetAll(-1.0f)
```

<a id="sym-1369388"></a>

## FDynamicResolutionHeuristicProxy::FrameHistoryEntry::HasGPUTimings

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 71 · function

```
bool FDynamicResolutionHeuristicProxy::FrameHistoryEntry::HasGPUTimings() const
```

Результат определяет оператор >= для левого операнда TotalFrameGPUBusyTimeMs и правого операнда 0.0f.

AST · строки 71–74

```
73 Возвращает TotalFrameGPUBusyTimeMs >= 0.0f
```

<a id="sym-1369389"></a>

## FDynamicResolutionHeuristicProxy::GetPreviousFrameEntry

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 98 · function

```
const FrameHistoryEntry & FDynamicResolutionHeuristicProxy::GetPreviousFrameEntry(int32 BrowsingFrameId) const
```

Границы Ctags · строки 98–106

```
100 Если (BrowsingFrameId < 0 || BrowsingFrameId >= HistorySize)
102   Объявляет — static const FrameHistoryEntry InvalidEntry;
103   Возвращает InvalidEntry
105 Возвращает History[(History.Num() + PreviousFrameIndex - BrowsingFrameId) % History.Num()]
```

<a id="sym-1369390"></a>

## FDynamicResolutionHeuristicProxy::QueryCurrentFrameResolutionFractions_Internal

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 108 · prototype

```
DynamicRenderScaling::TMap<float> FDynamicResolutionHeuristicProxy::QueryCurrentFrameResolutionFractions_Internal() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325921)

<a id="sym-1369391"></a>

## FDynamicResolutionHeuristicProxy::RefreshCurrentFrameResolutionFractionUpperBound_RenderThread

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 110 · prototype

```
void FDynamicResolutionHeuristicProxy::RefreshCurrentFrameResolutionFractionUpperBound_RenderThread()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325918)

<a id="sym-1369392"></a>

## FDynamicResolutionHeuristicProxy::RefreshHeuristicStats_RenderThread

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 112 · prototype

```
void FDynamicResolutionHeuristicProxy::RefreshHeuristicStats_RenderThread()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325919)

<a id="sym-1369393"></a>

## FDynamicResolutionHeuristicProxy::ResetInternal

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 114 · prototype

```
void FDynamicResolutionHeuristicProxy::ResetInternal()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325914)

<a id="sym-1369394"></a>

## FDynamicResolutionHeuristicProxy::ResizeHistoryIfNeeded

Source/Runtime/Engine/Public/DynamicResolutionProxy.h, строка 116 · prototype

```
void FDynamicResolutionHeuristicProxy::ResizeHistoryIfNeeded()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325922)

<a id="sym-1369395"></a>

## IDynamicResolutionState::~IDynamicResolutionState

Source/Runtime/Engine/Public/DynamicResolutionState.h, строка 34 · prototype

```
IDynamicResolutionState::~IDynamicResolutionState()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369396"></a>

## IDynamicResolutionState::ResetHistory

Source/Runtime/Engine/Public/DynamicResolutionState.h, строка 37 · prototype

```
void IDynamicResolutionState::ResetHistory()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369397"></a>

## IDynamicResolutionState::IsSupported

Source/Runtime/Engine/Public/DynamicResolutionState.h, строка 44 · prototype

```
bool IDynamicResolutionState::IsSupported() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369398"></a>

## IDynamicResolutionState::SetupMainViewFamily

Source/Runtime/Engine/Public/DynamicResolutionState.h, строка 47 · prototype

```
void IDynamicResolutionState::SetupMainViewFamily(class FSceneViewFamily & ViewFamily)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369399"></a>

## IDynamicResolutionState::SetTemporalUpscaler

Source/Runtime/Engine/Public/DynamicResolutionState.h, строка 50 · prototype

```
void IDynamicResolutionState::SetTemporalUpscaler(const UE::Renderer::Private::ITemporalUpscaler * InTemporalUpscaler)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369400"></a>

## IDynamicResolutionState::GetResolutionFractionsApproximation

Source/Runtime/Engine/Public/DynamicResolutionState.h, строка 55 · prototype

```
DynamicRenderScaling::TMap<float> IDynamicResolutionState::GetResolutionFractionsApproximation() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369401"></a>

## IDynamicResolutionState::GetResolutionFractionsUpperBound

Source/Runtime/Engine/Public/DynamicResolutionState.h, строка 58 · prototype

```
DynamicRenderScaling::TMap<float> IDynamicResolutionState::GetResolutionFractionsUpperBound() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369402"></a>

## IDynamicResolutionState::GetResolutionFractionsUpperBoundBudgetValue

Source/Runtime/Engine/Public/DynamicResolutionState.h, строка 61 · function

```
DynamicRenderScaling::TMap<float> IDynamicResolutionState::GetResolutionFractionsUpperBoundBudgetValue() const
```

Возвращает результат GetResolutionFractionsUpperBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает GetResolutionFractionsUpperBound()
```

<a id="sym-1369403"></a>

## IDynamicResolutionState::SetEnabled

Source/Runtime/Engine/Public/DynamicResolutionState.h, строка 67 · prototype

```
void IDynamicResolutionState::SetEnabled(bool bEnable)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369404"></a>

## IDynamicResolutionState::IsEnabled

Source/Runtime/Engine/Public/DynamicResolutionState.h, строка 70 · prototype

```
bool IDynamicResolutionState::IsEnabled() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369405"></a>

## IDynamicResolutionState::ProcessEvent

Source/Runtime/Engine/Public/DynamicResolutionState.h, строка 73 · prototype

```
void IDynamicResolutionState::ProcessEvent(EDynamicResolutionStateEvent Event)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369406"></a>

## FNodeTextCache::FNodeTextCache

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 22 · function

```
FNodeTextCache::FNodeTextCache()
```

AST · строки 22–24

```
22 Инициализирует — : CacheRefreshID(0)
24 Пустое тело функции.
```

<a id="sym-1369407"></a>

## FNodeTextCache::IsOutOfDate

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 31 · function

```
bool FNodeTextCache::IsOutOfDate(const UEdGraphNode * InOwningNode) const
```

AST · строки 31–35

```
33 Объявляет — const UEdGraphSchema* Schema = (InOwningNode && InOwningNode->GetGraph()) ? InOwningNode->GetSchema() : nullptr;
34 Возвращает IsOutOfDate(Schema)
```

<a id="sym-1369408"></a>

## FNodeTextCache::IsOutOfDate

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 42 · function

```
bool FNodeTextCache::IsOutOfDate(const UEdGraphSchema * InSchema) const
```

AST · строки 42–45

```
44 Возвращает CachedText.IsEmpty() || (InSchema && InSchema->IsCacheVisualizationOutOfDate(CacheRefreshID))
```

<a id="sym-1369409"></a>

## FNodeTextCache::SetCachedText

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 53 · function

```
void FNodeTextCache::SetCachedText(FText const & InText,const UEdGraphNode * InOwningNode) const
```

AST · строки 53–57

```
55 Объявляет — const UEdGraphSchema* Schema = (InOwningNode && InOwningNode->GetGraph()) ? InOwningNode->GetSchema() : nullptr;
56 Вызывает SetCachedText(InText, Schema)
```

<a id="sym-1369410"></a>

## FNodeTextCache::SetCachedText

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 65 · function

```
void FNodeTextCache::SetCachedText(FText const & InText,const UEdGraphSchema * InSchema) const
```

AST · строки 65–74

```
67 Вызывает UpdateCacheIternal(InText)
69 Если (InSchema)
72   Записывает в CacheRefreshID значение InSchema->GetCurrentVisualizationCacheID()
```

<a id="sym-1369411"></a>

## FNodeTextCache::GetCachedText

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 77 · function

```
FText & FNodeTextCache::GetCachedText() const
```

Границы Ctags · строки 77–80

```
79 Возвращает CachedText
```

<a id="sym-1369412"></a>

## FNodeTextCache::MarkDirty

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 83 · function

```
void FNodeTextCache::MarkDirty() const
```

AST · строки 83–87

```
85 Вызывает Clear()
86 Записывает в CacheRefreshID значение 0
```

<a id="sym-1369413"></a>

## FNodeTextCache::Clear

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 90 · function

```
void FNodeTextCache::Clear() const
```

AST · строки 90–93

```
92 Записывает в CachedText значение FText::GetEmpty()
```

<a id="sym-1369414"></a>

## FNodeTextCache::operator FText&

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 96 · function

```
FNodeTextCache::operator FText&() const
```

Возвращает результат GetCachedText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–99

```
98 Возвращает GetCachedText()
```

<a id="sym-1369415"></a>

## FNodeTextCache::UpdateCacheIternal

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 104 · function

```
void FNodeTextCache::UpdateCacheIternal(FText const & InText) const
```

AST · строки 104–117

```
106 Объявляет — bool bShouldUseLocalizedNodeAndPinNames = false;
107 Вызывает GConfig->GetBool( TEXT("Internationalization"), TEXT("ShouldUseLocalizedNodeAndPinNames"), bShouldUseLocalizedNodeAndPinNames, GEditorSettingsIni )
109 Если (bShouldUseLocalizedNodeAndPinNames)
111   Записывает в CachedText значение InText
113 Иначе
115   Записывает в CachedText значение FText::FromString(InText.BuildSourceString())
```

<a id="sym-1369416"></a>

## FNodeTitleTextTable::IsTitleCached

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 140 · function

```
bool FNodeTitleTextTable::IsTitleCached(ENodeTitleType::Type InTitleType,const UEdGraphNode * InOwningNode) const
```

AST · строки 140–143

```
142 Возвращает !CachedNodeTitles[InTitleType].IsOutOfDate(InOwningNode)
```

<a id="sym-1369417"></a>

## FNodeTitleTextTable::SetCachedTitle

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 152 · function

```
void FNodeTitleTextTable::SetCachedTitle(ENodeTitleType::Type InTitleType,FText const & InText,const UEdGraphNode * InOwningNode) const
```

AST · строки 152–155

```
154 Вызывает CachedNodeTitles[InTitleType].SetCachedText(InText, InOwningNode)
```

<a id="sym-1369418"></a>

## FNodeTitleTextTable::GetCachedTitle

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 158 · function

```
FText & FNodeTitleTextTable::GetCachedTitle(ENodeTitleType::Type TitleType) const
```

Границы Ctags · строки 158–161

```
160 Возвращает CachedNodeTitles[TitleType].GetCachedText()
```

<a id="sym-1369419"></a>

## FNodeTitleTextTable::MarkDirty

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 164 · function

```
void FNodeTitleTextTable::MarkDirty() const
```

AST · строки 164–170

```
166 Цикл — for (uint32 TitleIndex = 0; TitleIndex < ENodeTitleType::MAX_TitleTypes; ++TitleIndex)
168   Вызывает CachedNodeTitles[TitleIndex].MarkDirty()
```

<a id="sym-1369420"></a>

## FNodeTitleTextTable::operator []

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 173 · function

```
FText & FNodeTitleTextTable::operator [](ENodeTitleType::Type TitleIndex) const
```

Возвращает результат GetCachedTitle с аргументами TitleIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173–176

```
175 Возвращает GetCachedTitle(TitleIndex)
```

<a id="sym-1369421"></a>

## FNodeTextTable::IsTooltipCached

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 195 · function

```
bool FNodeTextTable::IsTooltipCached(const UEdGraphNode * InOwningNode) const
```

AST · строки 195–199

```
197 Объявляет — const UEdGraphSchema* NullSchema = nullptr;
198 Возвращает !CachedTooltip.IsOutOfDate(NullSchema)
```

<a id="sym-1369422"></a>

## FNodeTextTable::SetCachedTooltip

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 207 · function

```
void FNodeTextTable::SetCachedTooltip(FText const & InText,const UEdGraphNode * InOwningNode) const
```

AST · строки 207–211

```
209 Объявляет — const UEdGraphSchema* NullSchema = nullptr;
210 Вызывает CachedTooltip.SetCachedText(InText, NullSchema)
```

<a id="sym-1369423"></a>

## FNodeTextTable::GetCachedTooltip

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 214 · function

```
FText FNodeTextTable::GetCachedTooltip() const
```

Возвращает результат CachedTooltip.GetCachedText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает CachedTooltip.GetCachedText()
```

<a id="sym-1369424"></a>

## FNodeTextTable::MarkDirty

Source/Runtime/Engine/Public/EdGraph/EdGraphNodeUtils.h, строка 220 · function

```
void FNodeTextTable::MarkDirty() const
```

AST · строки 220–224

```
222 Вызывает FNodeTitleTextTable::MarkDirty()
223 Вызывает CachedTooltip.MarkDirty()
```

<a id="sym-1369425"></a>

## FEditorSupportDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/EditorSupportDelegates.h, строка 26 · prototype

```
FEditorSupportDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FPrepareToCleanseEditorObject,UObject *)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FPrepareToCleanseEditorObject,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1369426"></a>

## FEditorSupportDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/EditorSupportDelegates.h, строка 28 · prototype

```
FEditorSupportDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnForcePropertyWindowRebuild,UObject *)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnForcePropertyWindowRebuild,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1369427"></a>

## FEditorSupportDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/EditorSupportDelegates.h, строка 30 · prototype

```
FEditorSupportDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMaterialTextureSettingsChanged,class UMaterialInterface *)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMaterialTextureSettingsChanged,class UMaterialInterface *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1369428"></a>

## FEditorSupportDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/EditorSupportDelegates.h, строка 32 · prototype

```
FEditorSupportDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnWindowsMessage,class FViewport *,uint32)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWindowsMessage,class FViewport *,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1369429"></a>

## FEditorSupportDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/EditorSupportDelegates.h, строка 34 · prototype

```
FEditorSupportDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMaterialUsageFlagsChanged,class UMaterial *,int32)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMaterialUsageFlagsChanged,class UMaterial *,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1369430"></a>

## FEditorSupportDelegates::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Engine/Public/EditorSupportDelegates.h, строка 36 · prototype

```
FEditorSupportDelegates::DECLARE_MULTICAST_DELEGATE_FourParams(FOnNumericParameterDefaultChanged,class UMaterialExpression *,EMaterialParameterType,FName,const UE::Shader::FValue &)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNumericParameterDefaultChanged,class UMaterialExpression *,EMaterialParameterType,FName,const UE::Shader::FValue &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1369431"></a>

## UActorElementAssetDataInterface::GetAssetData

Source/Runtime/Engine/Public/Elements/Actor/ActorElementAssetDataInterface.h, строка 15 · prototype

```
FAssetData UActorElementAssetDataInterface::GetAssetData(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326278)

<a id="sym-1369432"></a>

## UActorElementCounterInterface::IncrementCountersForElement

Source/Runtime/Engine/Public/Elements/Actor/ActorElementCounterInterface.h, строка 14 · prototype

```
void UActorElementCounterInterface::IncrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326279)

<a id="sym-1369433"></a>

## UActorElementCounterInterface::DecrementCountersForElement

Source/Runtime/Engine/Public/Elements/Actor/ActorElementCounterInterface.h, строка 15 · prototype

```
void UActorElementCounterInterface::DecrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326280)

<a id="sym-1369434"></a>

## FActorElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI

Source/Runtime/Engine/Public/Elements/Actor/ActorElementData.h, строка 17 · prototype

```
FActorElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI(FActorElementData)
```

[Одноимённые определения макроса](macros.md#macro-1926)

<a id="sym-1369435"></a>

## FActorElementData::FActorElementData

Source/Runtime/Engine/Public/Elements/Actor/ActorElementData.h, строка 19 · prototype

```
FActorElementData::FActorElementData()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326284)

<a id="sym-1369436"></a>

## FActorElementData::~FActorElementData

Source/Runtime/Engine/Public/Elements/Actor/ActorElementData.h, строка 20 · prototype

```
FActorElementData::~FActorElementData()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326285)

<a id="sym-1369437"></a>

## FActorElementData::FActorElementData

Source/Runtime/Engine/Public/Elements/Actor/ActorElementData.h, строка 21 · prototype

```
FActorElementData::FActorElementData(const FActorElementData & Other)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326286)

<a id="sym-1369438"></a>

## FActorElementData::FActorElementData

Source/Runtime/Engine/Public/Elements/Actor/ActorElementData.h, строка 22 · prototype

```
FActorElementData::FActorElementData(FActorElementData && Other)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326287)

<a id="sym-1369439"></a>

## FActorElementData::operator =

Source/Runtime/Engine/Public/Elements/Actor/ActorElementData.h, строка 23 · prototype

```
FActorElementData & FActorElementData::operator =(const FActorElementData & Other)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326288)

<a id="sym-1369440"></a>

## FActorElementData::operator =

Source/Runtime/Engine/Public/Elements/Actor/ActorElementData.h, строка 24 · prototype

```
FActorElementData & FActorElementData::operator =(FActorElementData && Other)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326289)

<a id="sym-1369441"></a>

## GetTypedElementDebugId

Source/Runtime/Engine/Public/Elements/Actor/ActorElementData.h, строка 32 · prototype

```
FString GetTypedElementDebugId(const FActorElementData & InElementData)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326290)

<a id="sym-1369442"></a>

## ActorElementDataUtil::GetActorFromHandle

Source/Runtime/Engine/Public/Elements/Actor/ActorElementData.h, строка 42 · prototype

```
AActor * ActorElementDataUtil::GetActorFromHandle(const FTypedElementHandle & InHandle,const bool bSilent=false)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326282)

Комментарий исходника

```
Attempt to get the actor from the given element handle.
@note This is not typically something you'd want to use outside of data access within an interface implementation.
@return The actor if the element handle contains FActorElementData, otherwise null.
```

<a id="sym-1369443"></a>

## ActorElementDataUtil::GetActorFromHandleChecked

Source/Runtime/Engine/Public/Elements/Actor/ActorElementData.h, строка 49 · prototype

```
AActor * ActorElementDataUtil::GetActorFromHandleChecked(const FTypedElementHandle & InHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326283)

Комментарий исходника

```
Attempt to get the actor from the given element handle, asserting if the element handle doesn't contain FActorElementData.
@note This is not typically something you'd want to use outside of data access within an interface implementation.
@return The actor.
```

<a id="sym-1369444"></a>

## ActorElementDataUtil::GetActorsFromHandles

Source/Runtime/Engine/Public/Elements/Actor/ActorElementData.h, строка 57 · function

```
TArray<AActor * > ActorElementDataUtil::GetActorsFromHandles(TArrayView<const ElementHandleType> InHandles,const bool bSilent=false)
```

AST · строки 57–71

```
59 Объявляет — TArray<AActor*> Actors;
60 Вызывает Actors.Reserve(InHandles.Num())
62 Перебор — for (const FTypedElementHandle& Handle : InHandles)
64   Если (AActor* Actor = GetActorFromHandle(Handle, bSilent))
66     Вызывает Actors.Add(Actor)
70 Возвращает Actors
```

<a id="sym-1369445"></a>

## ActorElementDataUtil::GetActorsFromHandlesChecked

Source/Runtime/Engine/Public/Elements/Actor/ActorElementData.h, строка 79 · function

```
TArray<AActor * > ActorElementDataUtil::GetActorsFromHandlesChecked(TArrayView<const ElementHandleType> InHandles)
```

AST · строки 79–90

```
81 Объявляет — TArray<AActor*> Actors;
82 Вызывает Actors.Reserve(InHandles.Num())
84 Перебор — for (const FTypedElementHandle& Handle : InHandles)
86   Вызывает Actors.Add(GetActorFromHandleChecked(Handle))
89 Возвращает Actors
```

<a id="sym-1369446"></a>

## UActorElementHierarchyInterface::GetChildElements

Source/Runtime/Engine/Public/Elements/Actor/ActorElementHierarchyInterface.h, строка 14 · prototype

```
void UActorElementHierarchyInterface::GetChildElements(const FTypedElementHandle & InElementHandle,TArray<FTypedElementHandle> & OutElementHandles,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326291)

<a id="sym-1369447"></a>

## UActorElementObjectInterface::GetObject

Source/Runtime/Engine/Public/Elements/Actor/ActorElementObjectInterface.h, строка 14 · prototype

```
UObject * UActorElementObjectInterface::GetObject(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326292)

<a id="sym-1369448"></a>

## UActorElementTedsTypedElementBridgeInterface::GetRowHandle

Source/Runtime/Engine/Public/Elements/Actor/ActorElementTedsTypedElementBridgeInterface.h, строка 14 · prototype

```
FTedsRowHandle UActorElementTedsTypedElementBridgeInterface::GetRowHandle(const FTypedElementHandle & InElementHandle) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326293)

<a id="sym-1369449"></a>

## UActorElementWorldInterface::IsTemplateElement

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 16 · prototype

```
bool UActorElementWorldInterface::IsTemplateElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326294)

<a id="sym-1369450"></a>

## UActorElementWorldInterface::GetOwnerLevel

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 17 · prototype

```
ULevel * UActorElementWorldInterface::GetOwnerLevel(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326295)

<a id="sym-1369451"></a>

## UActorElementWorldInterface::GetOwnerWorld

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 18 · prototype

```
UWorld * UActorElementWorldInterface::GetOwnerWorld(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326296)

<a id="sym-1369452"></a>

## UActorElementWorldInterface::GetBounds

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 19 · prototype

```
bool UActorElementWorldInterface::GetBounds(const FTypedElementHandle & InElementHandle,FBoxSphereBounds & OutBounds)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326297)

<a id="sym-1369453"></a>

## UActorElementWorldInterface::CanMoveElement

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 20 · prototype

```
bool UActorElementWorldInterface::CanMoveElement(const FTypedElementHandle & InElementHandle,const ETypedElementWorldType InWorldType)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326298)

<a id="sym-1369454"></a>

## UActorElementWorldInterface::CanScaleElement

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 21 · prototype

```
bool UActorElementWorldInterface::CanScaleElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326299)

<a id="sym-1369455"></a>

## UActorElementWorldInterface::GetWorldTransform

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 22 · prototype

```
bool UActorElementWorldInterface::GetWorldTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326300)

<a id="sym-1369456"></a>

## UActorElementWorldInterface::SetWorldTransform

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 23 · prototype

```
bool UActorElementWorldInterface::SetWorldTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326301)

<a id="sym-1369457"></a>

## UActorElementWorldInterface::GetRelativeTransform

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 24 · prototype

```
bool UActorElementWorldInterface::GetRelativeTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326302)

<a id="sym-1369458"></a>

## UActorElementWorldInterface::SetRelativeTransform

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 25 · prototype

```
bool UActorElementWorldInterface::SetRelativeTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326303)

<a id="sym-1369459"></a>

## UActorElementWorldInterface::FindSuitableTransformAtPoint

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 26 · prototype

```
bool UActorElementWorldInterface::FindSuitableTransformAtPoint(const FTypedElementHandle & InElementHandle,const FTransform & InPotentialTransform,FTransform & OutSuitableTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326304)

<a id="sym-1369460"></a>

## UActorElementWorldInterface::FindSuitableTransformAlongPath

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 27 · prototype

```
bool UActorElementWorldInterface::FindSuitableTransformAlongPath(const FTypedElementHandle & InElementHandle,const FVector & InPathStart,const FVector & InPathEnd,const FCollisionShape & InTestShape,TArrayView<const FTypedElementHandle> InElementsToIgnore,FTransform & OutSuitableTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326305)

<a id="sym-1369461"></a>

## UActorElementWorldInterface::GetSelectionElementsFromSelectionFunction

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 28 · prototype

```
TArray<FTypedElementHandle> UActorElementWorldInterface::GetSelectionElementsFromSelectionFunction(const FTypedElementHandle & InElementHandle,const FWorldSelectionElementArgs & SelectionArgs,const TFunction<bool (const FTypedElementHandle &,const FWorldSelectionElementArgs &)> & SelectionFunction)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326306)

<a id="sym-1369462"></a>

## UActorElementWorldInterface::AddIgnoredElementToCollisionQueryParams

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 29 · prototype

```
bool UActorElementWorldInterface::AddIgnoredElementToCollisionQueryParams(const FTypedElementHandle & InElementHandle,FCollisionQueryParams & InOutParams,bool bAlsoIgnoreSubElements=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326307)

<a id="sym-1369463"></a>

## UActorElementWorldInterface::FindSuitableTransformAlongPath_WorldSweep

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 31 · prototype

```
bool UActorElementWorldInterface::FindSuitableTransformAlongPath_WorldSweep(const UWorld * InWorld,const FVector & InPathStart,const FVector & InPathEnd,const FCollisionShape & InTestShape,TArrayView<const FTypedElementHandle> InElementsToIgnore,FCollisionQueryParams & InOutParams,FTransform & OutSuitableTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326308)

<a id="sym-1369464"></a>

## UActorElementWorldInterface::AddIgnoredCollisionQueryElement

Source/Runtime/Engine/Public/Elements/Actor/ActorElementWorldInterface.h, строка 33 · prototype

```
void UActorElementWorldInterface::AddIgnoredCollisionQueryElement(const FTypedElementHandle & InElementHandle,FCollisionQueryParams & InOutParams)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326309)

<a id="sym-1369465"></a>

## UComponentElementCounterInterface::IncrementCountersForElement

Source/Runtime/Engine/Public/Elements/Component/ComponentElementCounterInterface.h, строка 14 · prototype

```
void UComponentElementCounterInterface::IncrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326310)

<a id="sym-1369466"></a>

## UComponentElementCounterInterface::DecrementCountersForElement

Source/Runtime/Engine/Public/Elements/Component/ComponentElementCounterInterface.h, строка 15 · prototype

```
void UComponentElementCounterInterface::DecrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326311)

<a id="sym-1369467"></a>

## FComponentElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI

Source/Runtime/Engine/Public/Elements/Component/ComponentElementData.h, строка 17 · prototype

```
FComponentElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI(FComponentElementData)
```

[Одноимённые определения макроса](macros.md#macro-1926)

<a id="sym-1369468"></a>

## FComponentElementData::FComponentElementData

Source/Runtime/Engine/Public/Elements/Component/ComponentElementData.h, строка 19 · prototype

```
FComponentElementData::FComponentElementData()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326315)

<a id="sym-1369469"></a>

## FComponentElementData::~FComponentElementData

Source/Runtime/Engine/Public/Elements/Component/ComponentElementData.h, строка 20 · prototype

```
FComponentElementData::~FComponentElementData()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326316)

<a id="sym-1369470"></a>

## FComponentElementData::FComponentElementData

Source/Runtime/Engine/Public/Elements/Component/ComponentElementData.h, строка 21 · prototype

```
FComponentElementData::FComponentElementData(const FComponentElementData & Other)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326317)

<a id="sym-1369471"></a>

## FComponentElementData::FComponentElementData

Source/Runtime/Engine/Public/Elements/Component/ComponentElementData.h, строка 22 · prototype

```
FComponentElementData::FComponentElementData(FComponentElementData && Other)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326318)

<a id="sym-1369472"></a>

## FComponentElementData::operator =

Source/Runtime/Engine/Public/Elements/Component/ComponentElementData.h, строка 23 · prototype

```
FComponentElementData & FComponentElementData::operator =(const FComponentElementData & Other)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326319)

<a id="sym-1369473"></a>

## FComponentElementData::operator =

Source/Runtime/Engine/Public/Elements/Component/ComponentElementData.h, строка 24 · prototype

```
FComponentElementData & FComponentElementData::operator =(FComponentElementData && Other)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326320)

<a id="sym-1369474"></a>

## GetTypedElementDebugId

Source/Runtime/Engine/Public/Elements/Component/ComponentElementData.h, строка 36 · prototype

```
FString GetTypedElementDebugId(const FComponentElementData & InElementData)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326321)

<a id="sym-1369475"></a>

## ComponentElementDataUtil::GetComponentFromHandle

Source/Runtime/Engine/Public/Elements/Component/ComponentElementData.h, строка 46 · prototype

```
UActorComponent * ComponentElementDataUtil::GetComponentFromHandle(const FTypedElementHandle & InHandle,const bool bSilent=false)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326313)

Комментарий исходника

```
Attempt to get the actor component from the given element handle.
@note This is not typically something you'd want to use outside of data access within an interface implementation.
@return The actor component if the element handle contains FComponentElementData, otherwise null.
```

<a id="sym-1369476"></a>

## ComponentElementDataUtil::GetComponentFromHandleChecked

Source/Runtime/Engine/Public/Elements/Component/ComponentElementData.h, строка 53 · prototype

```
UActorComponent * ComponentElementDataUtil::GetComponentFromHandleChecked(const FTypedElementHandle & InHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326314)

Комментарий исходника

```
Attempt to get the actor component from the given element handle, asserting if the element handle doesn't contain FComponentElementData.
@note This is not typically something you'd want to use outside of data access within an interface implementation.
@return The actor.
```

<a id="sym-1369477"></a>

## ComponentElementDataUtil::GetComponentsFromHandles

Source/Runtime/Engine/Public/Elements/Component/ComponentElementData.h, строка 61 · function

```
TArray<UActorComponent * > ComponentElementDataUtil::GetComponentsFromHandles(TArrayView<const ElementHandleType> InHandles,const bool bSilent=false)
```

AST · строки 61–75

```
63 Объявляет — TArray<UActorComponent*> Components;
64 Вызывает Components.Reserve(InHandles.Num())
66 Перебор — for (const FTypedElementHandle& Handle : InHandles)
68   Если (UActorComponent* Component = GetComponentFromHandle(Handle, bSilent))
70     Вызывает Components.Add(Component)
74 Возвращает Components
```

<a id="sym-1369478"></a>

## ComponentElementDataUtil::GetComponentsFromHandlesChecked

Source/Runtime/Engine/Public/Elements/Component/ComponentElementData.h, строка 83 · function

```
TArray<UActorComponent * > ComponentElementDataUtil::GetComponentsFromHandlesChecked(TArrayView<const ElementHandleType> InHandles)
```

AST · строки 83–94

```
85 Объявляет — TArray<UActorComponent*> Components;
86 Вызывает Components.Reserve(InHandles.Num())
88 Перебор — for (const FTypedElementHandle& Handle : InHandles)
90   Вызывает Components.Add(GetComponentFromHandleChecked(Handle))
93 Возвращает Components
```

<a id="sym-1369479"></a>

## UComponentElementHierarchyInterface::GetParentElement

Source/Runtime/Engine/Public/Elements/Component/ComponentElementHierarchyInterface.h, строка 14 · prototype

```
FTypedElementHandle UComponentElementHierarchyInterface::GetParentElement(const FTypedElementHandle & InElementHandle,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326322)

<a id="sym-1369480"></a>

## UComponentElementHierarchyInterface::GetChildElements

Source/Runtime/Engine/Public/Elements/Component/ComponentElementHierarchyInterface.h, строка 15 · prototype

```
void UComponentElementHierarchyInterface::GetChildElements(const FTypedElementHandle & InElementHandle,TArray<FTypedElementHandle> & OutElementHandles,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326323)

<a id="sym-1369481"></a>

## UComponentElementObjectInterface::GetObject

Source/Runtime/Engine/Public/Elements/Component/ComponentElementObjectInterface.h, строка 14 · prototype

```
UObject * UComponentElementObjectInterface::GetObject(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326324)

<a id="sym-1369482"></a>

## UComponentElementWorldInterface::CanEditElement

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 14 · prototype

```
bool UComponentElementWorldInterface::CanEditElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326325)

<a id="sym-1369483"></a>

## UComponentElementWorldInterface::IsTemplateElement

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 15 · prototype

```
bool UComponentElementWorldInterface::IsTemplateElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326326)

<a id="sym-1369484"></a>

## UComponentElementWorldInterface::GetOwnerLevel

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 16 · prototype

```
ULevel * UComponentElementWorldInterface::GetOwnerLevel(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326327)

<a id="sym-1369485"></a>

## UComponentElementWorldInterface::GetOwnerWorld

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 17 · prototype

```
UWorld * UComponentElementWorldInterface::GetOwnerWorld(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326328)

<a id="sym-1369486"></a>

## UComponentElementWorldInterface::GetBounds

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 18 · prototype

```
bool UComponentElementWorldInterface::GetBounds(const FTypedElementHandle & InElementHandle,FBoxSphereBounds & OutBounds)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326329)

<a id="sym-1369487"></a>

## UComponentElementWorldInterface::CanMoveElement

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 19 · prototype

```
bool UComponentElementWorldInterface::CanMoveElement(const FTypedElementHandle & InElementHandle,const ETypedElementWorldType InWorldType)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326330)

<a id="sym-1369488"></a>

## UComponentElementWorldInterface::CanScaleElement

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 20 · prototype

```
bool UComponentElementWorldInterface::CanScaleElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326331)

<a id="sym-1369489"></a>

## UComponentElementWorldInterface::GetWorldTransform

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 21 · prototype

```
bool UComponentElementWorldInterface::GetWorldTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326332)

<a id="sym-1369490"></a>

## UComponentElementWorldInterface::SetWorldTransform

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 22 · prototype

```
bool UComponentElementWorldInterface::SetWorldTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326333)

<a id="sym-1369491"></a>

## UComponentElementWorldInterface::GetRelativeTransform

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 23 · prototype

```
bool UComponentElementWorldInterface::GetRelativeTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326334)

<a id="sym-1369492"></a>

## UComponentElementWorldInterface::SetRelativeTransform

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 24 · prototype

```
bool UComponentElementWorldInterface::SetRelativeTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326335)

<a id="sym-1369493"></a>

## UComponentElementWorldInterface::FindSuitableTransformAlongPath

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 25 · prototype

```
bool UComponentElementWorldInterface::FindSuitableTransformAlongPath(const FTypedElementHandle & InElementHandle,const FVector & InPathStart,const FVector & InPathEnd,const FCollisionShape & InTestShape,TArrayView<const FTypedElementHandle> InElementsToIgnore,FTransform & OutSuitableTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326336)

<a id="sym-1369494"></a>

## UComponentElementWorldInterface::AddIgnoredElementToCollisionQueryParams

Source/Runtime/Engine/Public/Elements/Component/ComponentElementWorldInterface.h, строка 26 · prototype

```
bool UComponentElementWorldInterface::AddIgnoredElementToCollisionQueryParams(const FTypedElementHandle & InElementHandle,FCollisionQueryParams & InOutParams,bool bAlsoIgnoreSubElements=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326337)

<a id="sym-1369495"></a>

## RegisterEngineElements

Source/Runtime/Engine/Public/Elements/Framework/EngineElements.h, строка 9 · prototype

```
void RegisterEngineElements()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326342)

<a id="sym-1369496"></a>

## UEngineElementsLibrary::UEngineElementsLibrary

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 30 · prototype

```
UEngineElementsLibrary::UEngineElementsLibrary()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326351)

<a id="sym-1369497"></a>

## UEngineElementsLibrary::CreateObjectElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 32 · prototype

```
TTypedElementOwner<FObjectElementData> UEngineElementsLibrary::CreateObjectElement(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326362)

<a id="sym-1369498"></a>

## UEngineElementsLibrary::DestroyObjectElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 33 · prototype

```
void UEngineElementsLibrary::DestroyObjectElement(const UObject * InObject,TTypedElementOwner<FObjectElementData> & InOutObjectElement)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326363)

<a id="sym-1369499"></a>

## UEngineElementsLibrary::CreateEditorObjectElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 35 · prototype

```
void UEngineElementsLibrary::CreateEditorObjectElement(const UObject * Object)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326364)

<a id="sym-1369500"></a>

## UEngineElementsLibrary::DestroyEditorObjectElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 36 · prototype

```
void UEngineElementsLibrary::DestroyEditorObjectElement(const UObject * Object)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326365)

<a id="sym-1369501"></a>

## UEngineElementsLibrary::AcquireEditorObjectElementHandle

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 37 · prototype

```
FTypedElementHandle UEngineElementsLibrary::AcquireEditorObjectElementHandle(const UObject * Object,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326369)

<a id="sym-1369502"></a>

## UEngineElementsLibrary::K2_AcquireEditorObjectElementHandle

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 39 · prototype

```
FScriptTypedElementHandle UEngineElementsLibrary::K2_AcquireEditorObjectElementHandle(const UObject * Object,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326370)

<a id="sym-1369503"></a>

## UEngineElementsLibrary::ReplaceEditorObjectElementHandles

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 40 · prototype

```
void UEngineElementsLibrary::ReplaceEditorObjectElementHandles(const TMap<const UObject *,const UObject * > & ReplacementObjects)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326371)

<a id="sym-1369504"></a>

## UEngineElementsLibrary::CreateActorElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 43 · prototype

```
TTypedElementOwner<FActorElementData> UEngineElementsLibrary::CreateActorElement(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326372)

<a id="sym-1369505"></a>

## UEngineElementsLibrary::DestroyActorElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 44 · prototype

```
void UEngineElementsLibrary::DestroyActorElement(const AActor * InActor,TTypedElementOwner<FActorElementData> & InOutActorElement)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326373)

<a id="sym-1369506"></a>

## UEngineElementsLibrary::RegisterActorElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 45 · prototype

```
void UEngineElementsLibrary::RegisterActorElement(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326374)

<a id="sym-1369507"></a>

## UEngineElementsLibrary::UnregisterActorElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 46 · prototype

```
void UEngineElementsLibrary::UnregisterActorElement(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326376)

<a id="sym-1369508"></a>

## UEngineElementsLibrary::CreateEditorActorElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 48 · prototype

```
void UEngineElementsLibrary::CreateEditorActorElement(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326377)

<a id="sym-1369509"></a>

## UEngineElementsLibrary::DestroyEditorActorElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 49 · prototype

```
void UEngineElementsLibrary::DestroyEditorActorElement(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326378)

<a id="sym-1369510"></a>

## UEngineElementsLibrary::AcquireEditorActorElementHandle

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 50 · prototype

```
FTypedElementHandle UEngineElementsLibrary::AcquireEditorActorElementHandle(const AActor * Actor,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326379)

<a id="sym-1369511"></a>

## UEngineElementsLibrary::K2_AcquireEditorActorElementHandle

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 52 · prototype

```
FScriptTypedElementHandle UEngineElementsLibrary::K2_AcquireEditorActorElementHandle(const AActor * Actor,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326380)

<a id="sym-1369512"></a>

## UEngineElementsLibrary::ReplaceEditorActorElementHandles

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 53 · prototype

```
void UEngineElementsLibrary::ReplaceEditorActorElementHandles(const TMap<const AActor *,const AActor * > & ReplacementActors)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326381)

<a id="sym-1369513"></a>

## UEngineElementsLibrary::CreateComponentElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 56 · prototype

```
TTypedElementOwner<FComponentElementData> UEngineElementsLibrary::CreateComponentElement(const UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326382)

<a id="sym-1369514"></a>

## UEngineElementsLibrary::DestroyComponentElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 57 · prototype

```
void UEngineElementsLibrary::DestroyComponentElement(const UActorComponent * InComponent,TTypedElementOwner<FComponentElementData> & InOutComponentElement)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326383)

<a id="sym-1369515"></a>

## UEngineElementsLibrary::CreateEditorComponentElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 59 · prototype

```
void UEngineElementsLibrary::CreateEditorComponentElement(const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326384)

<a id="sym-1369516"></a>

## UEngineElementsLibrary::DestroyEditorComponentElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 60 · prototype

```
void UEngineElementsLibrary::DestroyEditorComponentElement(const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326385)

<a id="sym-1369517"></a>

## UEngineElementsLibrary::AcquireEditorComponentElementHandle

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 61 · prototype

```
FTypedElementHandle UEngineElementsLibrary::AcquireEditorComponentElementHandle(const UActorComponent * Component,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326386)

<a id="sym-1369518"></a>

## UEngineElementsLibrary::K2_AcquireEditorComponentElementHandle

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 63 · prototype

```
FScriptTypedElementHandle UEngineElementsLibrary::K2_AcquireEditorComponentElementHandle(const UActorComponent * Component,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326387)

<a id="sym-1369519"></a>

## UEngineElementsLibrary::ReplaceEditorComponentElementHandles

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 64 · prototype

```
void UEngineElementsLibrary::ReplaceEditorComponentElementHandles(const TMap<const UActorComponent *,const UActorComponent * > & ReplacementComponents)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326388)

<a id="sym-1369520"></a>

## UEngineElementsLibrary::CreateSMInstanceElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 67 · prototype

```
TTypedElementOwner<FSMInstanceElementData> UEngineElementsLibrary::CreateSMInstanceElement(const FSMInstanceId & InSMInstanceId)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326389)

<a id="sym-1369521"></a>

## UEngineElementsLibrary::DestroySMInstanceElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 68 · prototype

```
void UEngineElementsLibrary::DestroySMInstanceElement(const FSMInstanceElementId & InSMInstanceElementId,TTypedElementOwner<FSMInstanceElementData> & InOutSMInstanceElement)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326391)

<a id="sym-1369522"></a>

## UEngineElementsLibrary::CreateEditorSMInstanceElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 70 · prototype

```
void UEngineElementsLibrary::CreateEditorSMInstanceElement(const FSMInstanceId & SMInstanceId)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326392)

<a id="sym-1369523"></a>

## UEngineElementsLibrary::DestroyEditorSMInstanceElement

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 71 · prototype

```
void UEngineElementsLibrary::DestroyEditorSMInstanceElement(const FSMInstanceElementId & SMInstanceElementId)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326393)

<a id="sym-1369524"></a>

## UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 72 · prototype

```
FTypedElementHandle UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(const UInstancedStaticMeshComponent * ISMComponent,const int32 InstanceIndex,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326394)

<a id="sym-1369525"></a>

## UEngineElementsLibrary::K2_AcquireEditorSMInstanceElementHandle

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 74 · prototype

```
FScriptTypedElementHandle UEngineElementsLibrary::K2_AcquireEditorSMInstanceElementHandle(const UInstancedStaticMeshComponent * ISMComponent,const int32 InstanceIndex,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326395)

<a id="sym-1369526"></a>

## UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 75 · prototype

```
FTypedElementHandle UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(const FSMInstanceId & SMInstanceId,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326396)

<a id="sym-1369527"></a>

## UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 76 · prototype

```
FTypedElementHandle UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(const FSMInstanceElementId & SMInstanceElementId)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326398)

<a id="sym-1369528"></a>

## UEngineElementsLibrary::ReplaceEditorSMInstanceElementHandles

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 77 · prototype

```
void UEngineElementsLibrary::ReplaceEditorSMInstanceElementHandles(const TMap<FSMInstanceId,FSMInstanceId> & ReplacementSMInstanceIds)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326399)

<a id="sym-1369529"></a>

## UEngineElementsLibrary::CreateSMInstanceElementImpl

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 81 · prototype

```
TTypedElementOwner<FSMInstanceElementData> UEngineElementsLibrary::CreateSMInstanceElementImpl(const FSMInstanceId & InSMInstanceId,const FSMInstanceElementId & InSMInstanceElementId)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326390)

<a id="sym-1369530"></a>

## UEngineElementsLibrary::DestroyUnreachableEditorObjectElements

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 83 · prototype

```
void UEngineElementsLibrary::DestroyUnreachableEditorObjectElements()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326366)

<a id="sym-1369531"></a>

## UEngineElementsLibrary::OnObjectsReplaced

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 84 · prototype

```
void UEngineElementsLibrary::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementObjects)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326353)

<a id="sym-1369532"></a>

## UEngineElementsLibrary::ReplaceEditorObjectElementHandlesImpl

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 85 · prototype

```
void UEngineElementsLibrary::ReplaceEditorObjectElementHandlesImpl(const TMap<const UObject *,const UObject * > & ReplacementObjects,TArray<FTypedElementHandle> & OutUpdatedElements)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326354)

<a id="sym-1369533"></a>

## UEngineElementsLibrary::ReplaceEditorActorElementHandlesImpl

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 86 · prototype

```
void UEngineElementsLibrary::ReplaceEditorActorElementHandlesImpl(const TMap<const AActor *,const AActor * > & ReplacementActors,TArray<FTypedElementHandle> & OutUpdatedElements)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326356)

<a id="sym-1369534"></a>

## UEngineElementsLibrary::ReplaceEditorComponentElementHandlesImpl

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 87 · prototype

```
void UEngineElementsLibrary::ReplaceEditorComponentElementHandlesImpl(const TMap<const UActorComponent *,const UActorComponent * > & ReplacementComponents,TArray<FTypedElementHandle> & OutUpdatedElements)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326358)

<a id="sym-1369535"></a>

## UEngineElementsLibrary::ReplaceEditorSMInstanceElementHandlesImpl

Source/Runtime/Engine/Public/Elements/Framework/EngineElementsLibrary.h, строка 88 · prototype

```
void UEngineElementsLibrary::ReplaceEditorSMInstanceElementHandlesImpl(const TMap<FSMInstanceElementId,FSMInstanceElementId> & ReplacementSMInstanceIds,TArray<FTypedElementHandle> & OutUpdatedElements)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326360)

<a id="sym-1369536"></a>

## FTypedElementCommonActionsCustomization::~FTypedElementCommonActionsCustomization

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 23 · prototype

```
FTypedElementCommonActionsCustomization::~FTypedElementCommonActionsCustomization()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369537"></a>

## FTypedElementCommonActionsCustomization::DeleteElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 26 · prototype

```
bool FTypedElementCommonActionsCustomization::DeleteElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326401)

Комментарий исходника

```
~ See UTypedElementCommonActions for API docs
```

<a id="sym-1369538"></a>

## FTypedElementCommonActionsCustomization::DuplicateElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 27 · prototype

```
void FTypedElementCommonActionsCustomization::DuplicateElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326402)

<a id="sym-1369539"></a>

## FTypedElementCommonActionsCustomization::IsCopyCapable

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 29 · prototype

```
bool FTypedElementCommonActionsCustomization::IsCopyCapable() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326403)

<a id="sym-1369540"></a>

## FTypedElementCommonActionsCustomization::CanCopyElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 30 · prototype

```
bool FTypedElementCommonActionsCustomization::CanCopyElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326404)

<a id="sym-1369541"></a>

## FTypedElementCommonActionsCustomization::CanDuplicateElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 31 · prototype

```
bool FTypedElementCommonActionsCustomization::CanDuplicateElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326405)

<a id="sym-1369542"></a>

## FTypedElementCommonActionsCustomization::CopyElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 32 · prototype

```
void FTypedElementCommonActionsCustomization::CopyElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,FOutputDevice & Out)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326406)

<a id="sym-1369543"></a>

## FTypedElementCommonActionsCustomization::CutElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 34 · prototype

```
void FTypedElementCommonActionsCustomization::CutElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions,FOutputDevice & Out)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326407)

Комментарий исходника

```
By default this just calls CopyElements followed by DeleteElements
```

<a id="sym-1369544"></a>

## FTypedElementCommonActionsCustomization::GetPasteImporter

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 38 · prototype

```
TSharedPtr<FWorldElementPasteImporter> FTypedElementCommonActionsCustomization::GetPasteImporter(ITypedElementWorldInterface * InWorldInterface,const FTypedElementListConstPtr & InSelectedHandles,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326408)

<a id="sym-1369545"></a>

## FTypedElementCommonActionsElement::FTypedElementCommonActionsElement

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 47 · prototype

```
FTypedElementCommonActionsElement::FTypedElementCommonActionsElement()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369546"></a>

## FTypedElementCommonActionsElement::FTypedElementCommonActionsElement

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 49 · function

```
FTypedElementCommonActionsElement::FTypedElementCommonActionsElement(TTypedElement<ITypedElementWorldInterface> InElementWorldHandle,FTypedElementCommonActionsCustomization * InCommonActionsCustomization)
```

AST · строки 49–53

```
50 Инициализирует — : ElementWorldHandle(MoveTemp(InElementWorldHandle)) , CommonActionsCustomization(InCommonActionsCustomization)
52 Пустое тело функции.
```

<a id="sym-1369547"></a>

## FTypedElementCommonActionsElement::FTypedElementCommonActionsElement

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 55 · prototype

```
FTypedElementCommonActionsElement::FTypedElementCommonActionsElement(const FTypedElementCommonActionsElement &)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369548"></a>

## FTypedElementCommonActionsElement::operator =

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 56 · prototype

```
FTypedElementCommonActionsElement & FTypedElementCommonActionsElement::operator =(const FTypedElementCommonActionsElement &)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1369549"></a>

## FTypedElementCommonActionsElement::FTypedElementCommonActionsElement

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 58 · prototype

```
FTypedElementCommonActionsElement::FTypedElementCommonActionsElement(FTypedElementCommonActionsElement &&)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369550"></a>

## FTypedElementCommonActionsElement::operator =

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 59 · prototype

```
FTypedElementCommonActionsElement & FTypedElementCommonActionsElement::operator =(FTypedElementCommonActionsElement &&)
```

Явное объявление · строки 59–59

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1369551"></a>

## FTypedElementCommonActionsElement::operator bool

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 61 · function

```
FTypedElementCommonActionsElement::operator bool() const
```

Возвращает результат IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–64

```
63 Возвращает IsSet()
```

<a id="sym-1369552"></a>

## FTypedElementCommonActionsElement::IsSet

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 66 · function

```
bool FTypedElementCommonActionsElement::IsSet() const
```

AST · строки 66–70

```
68 Возвращает ElementWorldHandle.IsSet() && CommonActionsCustomization
```

<a id="sym-1369553"></a>

## UTypedElementCommonActions::DeleteSelectedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 131 · prototype

```
bool UTypedElementCommonActions::DeleteSelectedElements(UTypedElementSelectionSet * SelectionSet,UWorld * World,const FTypedElementDeletionOptions & DeletionOptions)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326409)

Комментарий исходника

```
Delete any elements from the given selection set that can be deleted.
@note Internally this just calls DeleteNormalizedElements on the result of UTypedElementSelectionSet::GetNormalizedSelection.
```

<a id="sym-1369554"></a>

## UTypedElementCommonActions::DeleteNormalizedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 137 · prototype

```
bool UTypedElementCommonActions::DeleteNormalizedElements(const FTypedElementListConstPtr & ElementListPtr,UWorld * World,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & DeletionOptions)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326410)

Комментарий исходника

```
Delete any elements from the given list that can be deleted.
@note This list should have been pre-normalized via UTypedElementSelectionSet::GetNormalizedSelection or UTypedElementSelectionSet::GetNormalizedElementList.
```

<a id="sym-1369555"></a>

## UTypedElementCommonActions::DuplicateSelectedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 143 · prototype

```
TArray<FTypedElementHandle> UTypedElementCommonActions::DuplicateSelectedElements(const UTypedElementSelectionSet * SelectionSet,UWorld * World,const FVector & LocationOffset)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326411)

Комментарий исходника

```
Duplicate any elements from the given selection set that can be duplicated.
@note Internally this just calls DuplicateNormalizedElements on the result of UTypedElementSelectionSet::GetNormalizedSelection.
```

<a id="sym-1369556"></a>

## UTypedElementCommonActions::CanDuplicateSelectedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 144 · prototype

```
bool UTypedElementCommonActions::CanDuplicateSelectedElements(const UTypedElementSelectionSet * SelectionSet)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326412)

<a id="sym-1369557"></a>

## UTypedElementCommonActions::DuplicateNormalizedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 150 · prototype

```
TArray<FTypedElementHandle> UTypedElementCommonActions::DuplicateNormalizedElements(const FTypedElementListConstPtr & ElementListPtr,UWorld * World,const FVector & LocationOffset)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326413)

Комментарий исходника

```
Duplicate any elements from the given list that can be duplicated.
@note This list should have been pre-normalized via UTypedElementSelectionSet::GetNormalizedSelection or UTypedElementSelectionSet::GetNormalizedElementList.
```

<a id="sym-1369558"></a>

## UTypedElementCommonActions::CanCopySelectedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 156 · prototype

```
FTypedElementCommonActions_CopyPasteCapability UTypedElementCommonActions::CanCopySelectedElements(const UTypedElementSelectionSet * SelectionSet)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326414)

Комментарий исходника

```
Given elements within a selection set, determine if it is possible to copy them.
Editor and type specific customizations registered to the SelectionSet are given a chance to use auxillary state to make this decision.
```

<a id="sym-1369559"></a>

## UTypedElementCommonActions::CopySelectedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 163 · prototype

```
bool UTypedElementCommonActions::CopySelectedElements(UTypedElementSelectionSet * SelectionSet)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326415)

Комментарий исходника

```
Copy any elements from the given selection set that can be copied into the clipboard
@note Internally this just calls CopyNormalizedElements on the result of UTypedElementSelectionSet::GetNormalizedSelection.
```

<a id="sym-1369560"></a>

## UTypedElementCommonActions::CopySelectedElementsToString

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 170 · prototype

```
bool UTypedElementCommonActions::CopySelectedElementsToString(UTypedElementSelectionSet * SelectionSet,FString & OutputString)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326416)

Комментарий исходника

```
Copy any elements from the given selection set that can be copied into the string
@note Internally this just calls CopyNormalizedElements on the result of UTypedElementSelectionSet::GetNormalizedSelection.
```

<a id="sym-1369561"></a>

## UTypedElementCommonActions::CopyNormalizedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 176 · prototype

```
bool UTypedElementCommonActions::CopyNormalizedElements(const FTypedElementListConstPtr & ElementListPtr,FString * OptionalOutputString=nullptr)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326417)

Комментарий исходника

```
Copy any elements from the given selection set that can be copied into the clipboard.
@note This list should have been pre-normalized via UTypedElementSelectionSet::GetNormalizedSelection or UTypedElementSelectionSet::GetNormalizedElementList.
```

<a id="sym-1369562"></a>

## UTypedElementCommonActions::CutSelectedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 183 · prototype

```
bool UTypedElementCommonActions::CutSelectedElements(UTypedElementSelectionSet * SelectionSet,UWorld * World,const FTypedElementDeletionOptions & DeletionOptions,FString * OptionalOutputString=nullptr)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326420)

Комментарий исходника

```
Cut any elements from the given selection set. This typically amounts to copying any elements that can be copied
 into the clipboard and then deleting them, but it does go through a customization endpoint that may adjust the
 behavior (e.g. for actors, this fires a different delegate than copy/delete would).
```

<a id="sym-1369563"></a>

## UTypedElementCommonActions::CanPasteElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 189 · prototype

```
FTypedElementCommonActions_CopyPasteCapability UTypedElementCommonActions::CanPasteElements(const FTypedElementPasteOptions & PasteOption,const FString * OptionalInputString=nullptr)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326425)

Комментарий исходника

```
Given an input string (or use clipboard if null string), determine if it is possible to use the string to create elements.
Editor and type specific customizations registered to the SelectionSet are given a chance to use auxillary state to make this decision.
```

<a id="sym-1369564"></a>

## UTypedElementCommonActions::PasteElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 195 · prototype

```
TArray<FTypedElementHandle> UTypedElementCommonActions::PasteElements(UTypedElementSelectionSet * SelectionSet,UWorld * World,const FTypedElementPasteOptions & PasteOption,const FString * OptionalInputString=nullptr)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326426)

Комментарий исходника

```
Paste any elements from the given string or from the clipboard
@note Internally this just calls PasteNormalizedElements on the result of UTypedElementSelectionSet::GetNormalizedSelection.
```

<a id="sym-1369565"></a>

## UTypedElementCommonActions::PasteNormalizedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 201 · prototype

```
TArray<FTypedElementHandle> UTypedElementCommonActions::PasteNormalizedElements(const FTypedElementListConstPtr & ElementListPtr,UWorld * World,const FTypedElementPasteOptions & PasteOptions,const FString * OptionalInputString=nullptr)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326427)

Комментарий исходника

```
Paste any elements from the given string or from the clipboard
@note This list should have been pre-normalized via UTypedElementSelectionSet::GetNormalizedSelection or UTypedElementSelectionSet::GetNormalizedElementList.
```

<a id="sym-1369566"></a>

## UTypedElementCommonActions::DeleteNormalizedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 212 · prototype

```
bool UTypedElementCommonActions::DeleteNormalizedElements(const FScriptTypedElementListProxy ElementList,UWorld * World,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & DeletionOptions)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326428)

Комментарий исходника

```
Delete any elements from the given list that can be deleted.
@note This list should have been pre-normalized via UTypedElementSelectionSet::GetNormalizedSelection or UTypedElementSelectionSet::GetNormalizedElementList.
```

<a id="sym-1369567"></a>

## UTypedElementCommonActions::K2_DuplicateSelectedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 219 · prototype

```
TArray<FScriptTypedElementHandle> UTypedElementCommonActions::K2_DuplicateSelectedElements(const UTypedElementSelectionSet * SelectionSet,UWorld * World,const FVector & LocationOffset)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326429)

Комментарий исходника

```
Duplicate any elements from the given selection set that can be duplicated.
@note Internally this just calls DuplicateNormalizedElements on the result of UTypedElementSelectionSet::GetNormalizedSelection.
```

<a id="sym-1369568"></a>

## UTypedElementCommonActions::DuplicateNormalizedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 226 · prototype

```
TArray<FScriptTypedElementHandle> UTypedElementCommonActions::DuplicateNormalizedElements(const FScriptTypedElementListProxy ElementList,UWorld * World,const FVector & LocationOffset)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326430)

Комментарий исходника

```
Duplicate any elements from the given list that can be duplicated.
@note This list should have been pre-normalized via UTypedElementSelectionSet::GetNormalizedSelection or UTypedElementSelectionSet::GetNormalizedElementList.
```

<a id="sym-1369569"></a>

## UTypedElementCommonActions::CopyNormalizedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 233 · prototype

```
bool UTypedElementCommonActions::CopyNormalizedElements(const FScriptTypedElementListProxy & ElementList)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326431)

Комментарий исходника

```
Copy any elements from the given selection set that can be copied into the clipboard.
@note This list should have been pre-normalized via UTypedElementSelectionSet::GetNormalizedSelection or UTypedElementSelectionSet::GetNormalizedElementList.
```

<a id="sym-1369570"></a>

## UTypedElementCommonActions::CopyNormalizedElementsToString

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 240 · prototype

```
bool UTypedElementCommonActions::CopyNormalizedElementsToString(const FScriptTypedElementListProxy & ElementList,FString & OutputString)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326432)

Комментарий исходника

```
Copy any elements from the given selection set that can be copied into the clipboard.
@note This list should have been pre-normalized via UTypedElementSelectionSet::GetNormalizedSelection or UTypedElementSelectionSet::GetNormalizedElementList.
```

<a id="sym-1369571"></a>

## UTypedElementCommonActions::K2_PasteElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 247 · prototype

```
TArray<FScriptTypedElementHandle> UTypedElementCommonActions::K2_PasteElements(UTypedElementSelectionSet * SelectionSet,UWorld * World,const FTypedElementPasteOptions & PasteOption)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326433)

Комментарий исходника

```
Paste any elements from the clipboard
@note Internally this just calls PasteNormalizedElements on the result of UTypedElementSelectionSet::GetNormalizedSelection.
```

<a id="sym-1369572"></a>

## UTypedElementCommonActions::PasteElementsFromString

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 254 · prototype

```
TArray<FScriptTypedElementHandle> UTypedElementCommonActions::PasteElementsFromString(UTypedElementSelectionSet * SelectionSet,UWorld * World,const FTypedElementPasteOptions & PasteOption,const FString & InputString)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326434)

Комментарий исходника

```
Paste any elements from the given string
@note Internally this just calls PasteNormalizedElements on the result of UTypedElementSelectionSet::GetNormalizedSelection.
```

<a id="sym-1369573"></a>

## UTypedElementCommonActions::K2_PasteNormalizedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 261 · prototype

```
TArray<FScriptTypedElementHandle> UTypedElementCommonActions::K2_PasteNormalizedElements(const FScriptTypedElementListProxy & ElementList,UWorld * World,const FTypedElementPasteOptions & PasteOption)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326435)

Комментарий исходника

```
Paste any elements from the clipboard
@note This list should have been pre-normalized via UTypedElementSelectionSet::GetNormalizedSelection or UTypedElementSelectionSet::GetNormalizedElementList.
```

<a id="sym-1369574"></a>

## UTypedElementCommonActions::PasteNormalizedElementsFromString

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 268 · prototype

```
TArray<FScriptTypedElementHandle> UTypedElementCommonActions::PasteNormalizedElementsFromString(const FScriptTypedElementListProxy & ElementList,UWorld * World,const FTypedElementPasteOptions & PasteOption,const FString & InputString)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326436)

Комментарий исходника

```
Paste any elements from the given string
@note This list should have been pre-normalized via UTypedElementSelectionSet::GetNormalizedSelection or UTypedElementSelectionSet::GetNormalizedElementList.
```

<a id="sym-1369575"></a>

## UTypedElementCommonActions::ParsePasteTextAndCreateImporters

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 275 · prototype

```
TArray<TPair<TSharedRef<FWorldElementPasteImporter>,FStringView>> UTypedElementCommonActions::ParsePasteTextAndCreateImporters(const FTypedElementPasteOptions & PasteOptions,const FString & InputString,UTypedElementRegistry * Registry,const FTypedElementListConstPtr & ElementListPtr,UWorld * World)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326423)

Комментарий исходника

```
Helper function to parse paste text and create importers for each element type.
Used by both CanPasteElements and PasteNormalizedElements to avoid code duplication.
```

<a id="sym-1369576"></a>

## UTypedElementCommonActions::ResolveCommonActionsElement

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 285 · prototype

```
FTypedElementCommonActionsElement UTypedElementCommonActions::ResolveCommonActionsElement(const FTypedElementHandle & InElementHandle) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326437)

Комментарий исходника

```
Attempt to resolve the selection interface and common actions customization for the given element, if any.
```

<a id="sym-1369577"></a>

## UTypedElementCommonActions::CutOrCopyNormalizedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 288 · prototype

```
bool UTypedElementCommonActions::CutOrCopyNormalizedElements(const FTypedElementListConstPtr & ElementListPtr,FString * OptionalOutputString,TFunctionRef<void (FTypedElementCommonActionsCustomization & CommonActionsCustomization,ITypedElementWorldInterface & WorldInterface,const TArray<FTypedElementHandle> & ElementsIn,FStringOutputDevice & Output)> CutOrCopy)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326419)

Комментарий исходника

```
Helper to share code between copy and cut. The cut/copy operation is passed in as a lambda
```

<a id="sym-1369578"></a>

## UTypedElementCommonActions::CutNormalizedElements

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 293 · prototype

```
bool UTypedElementCommonActions::CutNormalizedElements(const FTypedElementListConstPtr & ElementListPtr,UWorld * World,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & DeletionOptions,FString * OptionalOutputString=nullptr)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326421)

Комментарий исходника

```
We might expose this as we do for copy/delete, but we can wait to do so until needed.
```

<a id="sym-1369579"></a>

## TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled

Source/Runtime/Engine/Public/Elements/Framework/TypedElementCommonActions.h, строка 302 · prototype

```
bool TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326400)

Комментарий исходника

```
Is the elements Copy and paste currently enabled?
```

<a id="sym-1369580"></a>

## ITedsTypedElementBridgeInterface::GetRowHandle

Source/Runtime/Engine/Public/Elements/Interfaces/TedsTypedElementBridgeInterface.h, строка 22 · function

```
FTedsRowHandle ITedsTypedElementBridgeInterface::GetRowHandle(const FTypedElementHandle & InElementHandle) const
```

Возвращает результат FTedsRowHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FTedsRowHandle()
```

<a id="sym-1369581"></a>

## TTypedElement::GetRowHandle

Source/Runtime/Engine/Public/Elements/Interfaces/TedsTypedElementBridgeInterface.h, строка 28 · function

```
FTedsRowHandle TTypedElement::GetRowHandle() const
```

Возвращает результат InterfacePtr->GetRowHandle с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает InterfacePtr->GetRowHandle(*this)
```

<a id="sym-1369582"></a>

## FTypedElementDeletionOptions::SetVerifyDeletionCanHappen

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 37 · function

```
FTypedElementDeletionOptions & FTypedElementDeletionOptions::SetVerifyDeletionCanHappen(const bool InVerifyDeletionCanHappen)
```

Границы Ctags · строки 37–37

```
37 Записывает в bVerifyDeletionCanHappen значение InVerifyDeletionCanHappen
37 Возвращает *this
```

<a id="sym-1369583"></a>

## FTypedElementDeletionOptions::VerifyDeletionCanHappen

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 38 · function

```
bool FTypedElementDeletionOptions::VerifyDeletionCanHappen() const
```

AST · строки 38–38

```
38 Возвращает bVerifyDeletionCanHappen
```

<a id="sym-1369584"></a>

## FTypedElementDeletionOptions::SetWarnAboutReferences

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 40 · function

```
FTypedElementDeletionOptions & FTypedElementDeletionOptions::SetWarnAboutReferences(const bool InWarnAboutReferences)
```

Границы Ctags · строки 40–40

```
40 Записывает в bWarnAboutReferences значение InWarnAboutReferences
40 Возвращает *this
```

<a id="sym-1369585"></a>

## FTypedElementDeletionOptions::WarnAboutReferences

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 41 · function

```
bool FTypedElementDeletionOptions::WarnAboutReferences() const
```

AST · строки 41–41

```
41 Возвращает bWarnAboutReferences
```

<a id="sym-1369586"></a>

## FTypedElementDeletionOptions::SetWarnAboutSoftReferences

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 43 · function

```
FTypedElementDeletionOptions & FTypedElementDeletionOptions::SetWarnAboutSoftReferences(const bool InWarnAboutSoftReferences)
```

Границы Ctags · строки 43–43

```
43 Записывает в bWarnAboutSoftReferences значение InWarnAboutSoftReferences
43 Возвращает *this
```

<a id="sym-1369587"></a>

## FTypedElementDeletionOptions::WarnAboutSoftReferences

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 44 · function

```
bool FTypedElementDeletionOptions::WarnAboutSoftReferences() const
```

AST · строки 44–44

```
44 Возвращает bWarnAboutSoftReferences
```

<a id="sym-1369588"></a>

## FWorldElementPasteImporter::~FWorldElementPasteImporter

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 59 · prototype

```
FWorldElementPasteImporter::~FWorldElementPasteImporter()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369589"></a>

## FWorldElementPasteImporter::Import

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 69 · function

```
void FWorldElementPasteImporter::Import(FContext & Context)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1369590"></a>

## FWorldElementPasteImporter::GetImportedElements

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 71 · function

```
TArray<FTypedElementHandle> FWorldElementPasteImporter::GetImportedElements()
```

AST · строки 71–71

```
71 Возвращает {}
```

<a id="sym-1369591"></a>

## ITypedElementWorldInterface::IsTemplateElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 88 · function

```
bool ITypedElementWorldInterface::IsTemplateElement(const FTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–88

```
88 Возвращает false
```

<a id="sym-1369592"></a>

## ITypedElementWorldInterface::CanEditElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 93 · function

```
bool ITypedElementWorldInterface::CanEditElement(const FTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–93

```
93 Возвращает true
```

<a id="sym-1369593"></a>

## ITypedElementWorldInterface::GetOwnerLevel

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 98 · function

```
ULevel * ITypedElementWorldInterface::GetOwnerLevel(const FTypedElementHandle & InElementHandle)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 98–98

```
98 Возвращает nullptr
```

<a id="sym-1369594"></a>

## ITypedElementWorldInterface::GetOwnerWorld

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 103 · function

```
UWorld * ITypedElementWorldInterface::GetOwnerWorld(const FTypedElementHandle & InElementHandle)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 103–103

```
103 Возвращает nullptr
```

<a id="sym-1369595"></a>

## ITypedElementWorldInterface::GetBounds

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 108 · function

```
bool ITypedElementWorldInterface::GetBounds(const FTypedElementHandle & InElementHandle,FBoxSphereBounds & OutBounds)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–108

```
108 Возвращает false
```

<a id="sym-1369596"></a>

## ITypedElementWorldInterface::CanMoveElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 113 · function

```
bool ITypedElementWorldInterface::CanMoveElement(const FTypedElementHandle & InElementHandle,const ETypedElementWorldType InWorldType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–113

```
113 Возвращает false
```

<a id="sym-1369597"></a>

## ITypedElementWorldInterface::CanScaleElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 118 · function

```
bool ITypedElementWorldInterface::CanScaleElement(const FTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–118

```
118 Возвращает true
```

<a id="sym-1369598"></a>

## ITypedElementWorldInterface::GetWorldTransform

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 123 · function

```
bool ITypedElementWorldInterface::GetWorldTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-1369599"></a>

## ITypedElementWorldInterface::SetWorldTransform

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 128 · function

```
bool ITypedElementWorldInterface::SetWorldTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-1369600"></a>

## ITypedElementWorldInterface::GetRelativeTransform

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 133 · function

```
bool ITypedElementWorldInterface::GetRelativeTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

Возвращает результат GetWorldTransform с аргументами InElementHandle, OutTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает GetWorldTransform(InElementHandle, OutTransform)
```

<a id="sym-1369601"></a>

## ITypedElementWorldInterface::SetRelativeTransform

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 138 · function

```
bool ITypedElementWorldInterface::SetRelativeTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

Возвращает результат SetWorldTransform с аргументами InElementHandle, InTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает SetWorldTransform(InElementHandle, InTransform)
```

<a id="sym-1369602"></a>

## ITypedElementWorldInterface::GetPivotOffset

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 143 · function

```
bool ITypedElementWorldInterface::GetPivotOffset(const FTypedElementHandle & InElementHandle,FVector & OutPivotOffset)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 143–143

```
143 Возвращает false
```

<a id="sym-1369603"></a>

## ITypedElementWorldInterface::SetPivotOffset

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 148 · function

```
bool ITypedElementWorldInterface::SetPivotOffset(const FTypedElementHandle & InElementHandle,const FVector & InPivotOffset)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 148–148

```
148 Возвращает false
```

<a id="sym-1369604"></a>

## ITypedElementWorldInterface::NotifyMovementStarted

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 153 · function

```
void ITypedElementWorldInterface::NotifyMovementStarted(const FTypedElementHandle & InElementHandle)
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1369605"></a>

## ITypedElementWorldInterface::NotifyMovementOngoing

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 158 · function

```
void ITypedElementWorldInterface::NotifyMovementOngoing(const FTypedElementHandle & InElementHandle)
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1369606"></a>

## ITypedElementWorldInterface::NotifyMovementEnded

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 163 · function

```
void ITypedElementWorldInterface::NotifyMovementEnded(const FTypedElementHandle & InElementHandle)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1369607"></a>

## ITypedElementWorldInterface::FindSuitableTransformAtPoint

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 168 · function

```
bool ITypedElementWorldInterface::FindSuitableTransformAtPoint(const FTypedElementHandle & InElementHandle,const FTransform & InPotentialTransform,FTransform & OutSuitableTransform)
```

AST · строки 168–172

```
170 Записывает в OutSuitableTransform значение InPotentialTransform
171 Возвращает true
```

<a id="sym-1369608"></a>

## ITypedElementWorldInterface::FindSuitableTransformAlongPath

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 177 · function

```
bool ITypedElementWorldInterface::FindSuitableTransformAlongPath(const FTypedElementHandle & InElementHandle,const FVector & InPathStart,const FVector & InPathEnd,const FCollisionShape & InTestShape,TArrayView<const FTypedElementHandle> InElementsToIgnore,FTransform & OutSuitableTransform)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–180

```
179 Возвращает false
```

<a id="sym-1369609"></a>

## ITypedElementWorldInterface::AddIgnoredElementToCollisionQueryParams

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 191 · function

```
bool ITypedElementWorldInterface::AddIgnoredElementToCollisionQueryParams(const FTypedElementHandle & InElementHandle,FCollisionQueryParams & InOutParams,bool bAlsoIgnoreSubElements=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 191–195

```
194 Возвращает false
```

<a id="sym-1369610"></a>

## ITypedElementWorldInterface::CanDeleteElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 200 · function

```
bool ITypedElementWorldInterface::CanDeleteElement(const FTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 200–200

```
200 Возвращает false
```

<a id="sym-1369611"></a>

## ITypedElementWorldInterface::DeleteElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 206 · function

```
bool ITypedElementWorldInterface::DeleteElement(const FTypedElementHandle & InElementHandle,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

AST · строки 206–209

```
208 Возвращает DeleteElements(MakeArrayView(&InElementHandle, 1), InWorld, InSelectionSet, InDeletionOptions)
```

<a id="sym-1369612"></a>

## ITypedElementWorldInterface::DeleteElements

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 215 · function

```
bool ITypedElementWorldInterface::DeleteElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–215

```
215 Возвращает false
```

<a id="sym-1369613"></a>

## ITypedElementWorldInterface::CanDuplicateElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 220 · function

```
bool ITypedElementWorldInterface::CanDuplicateElement(const FTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 220–220

```
220 Возвращает false
```

<a id="sym-1369614"></a>

## ITypedElementWorldInterface::DuplicateElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 226 · function

```
FTypedElementHandle ITypedElementWorldInterface::DuplicateElement(const FTypedElementHandle & InElementHandle,UWorld * InWorld,const FVector & InLocationOffset)
```

AST · строки 226–231

```
228 Объявляет — TArray<FTypedElementHandle> NewElements;
229 Вызывает DuplicateElements(MakeArrayView(&InElementHandle, 1), InWorld, InLocationOffset, NewElements)
230 Возвращает NewElements.Num() > 0 ? MoveTemp(NewElements[0]) : FTypedElementHandle()
```

<a id="sym-1369615"></a>

## ITypedElementWorldInterface::DuplicateElements

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 237 · function

```
void ITypedElementWorldInterface::DuplicateElements(TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

AST · строки 237–239

```
238 Пустое тело функции.
```

<a id="sym-1369616"></a>

## ITypedElementWorldInterface::CanCopyElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 241 · function

```
bool ITypedElementWorldInterface::CanCopyElement(const FTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 241–241

```
241 Возвращает false
```

<a id="sym-1369617"></a>

## ITypedElementWorldInterface::CopyElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 248 · function

```
void ITypedElementWorldInterface::CopyElement(const FTypedElementHandle & InElementHandle,FOutputDevice & Out)
```

AST · строки 248–251

```
250 Вызывает CopyElements(MakeArrayView(&InElementHandle, 1), Out)
```

<a id="sym-1369618"></a>

## ITypedElementWorldInterface::CopyElements

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 257 · function

```
void ITypedElementWorldInterface::CopyElements(TArrayView<const FTypedElementHandle> InElementHandles,FOutputDevice & Out)
```

AST · строки 257–259

```
258 Пустое тело функции.
```

<a id="sym-1369619"></a>

## ITypedElementWorldInterface::GetPasteImporter

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 261 · function

```
TSharedPtr<FWorldElementPasteImporter> ITypedElementWorldInterface::GetPasteImporter()
```

AST · строки 261–264

```
263 Возвращает {}
```

<a id="sym-1369620"></a>

## ITypedElementWorldInterface::CanPromoteElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 271 · function

```
bool ITypedElementWorldInterface::CanPromoteElement(const FTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 271–274

```
273 Возвращает false
```

<a id="sym-1369621"></a>

## ITypedElementWorldInterface::PromoteElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 283 · function

```
FTypedElementHandle ITypedElementWorldInterface::PromoteElement(const FTypedElementHandle & InElementHandle,UWorld * OverrideWorld=nullptr)
```

Возвращает результат FTypedElementHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает FTypedElementHandle()
```

<a id="sym-1369622"></a>

## ITypedElementWorldInterface::IsElementInConvexVolume

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 292 · prototype

```
bool ITypedElementWorldInterface::IsElementInConvexVolume(const FTypedElementHandle & Handle,const FConvexVolume & InVolume,bool bMustEncompassEntireElement=false)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326438)

Комментарий исходника

```
Return true if the element is in the volume
Note: This should only be use for editor tools since it doesn't use the physics system and the performance would probably be to slow for a runtime application.
```

<a id="sym-1369623"></a>

## ITypedElementWorldInterface::IsElementInBox

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 298 · prototype

```
bool ITypedElementWorldInterface::IsElementInBox(const FTypedElementHandle & Handle,const FBox & InBox,bool bMustEncompassEntireElement=false)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326439)

Комментарий исходника

```
Return true if the element is in the Box
Note: This should only be use for editor tools since it doesn't use the physics system and the performance would probably be to slow for a runtime application.
```

<a id="sym-1369624"></a>

## ITypedElementWorldInterface::GetSelectionElementsInConvexVolume

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 303 · prototype

```
TArray<FTypedElementHandle> ITypedElementWorldInterface::GetSelectionElementsInConvexVolume(const FTypedElementHandle & Handle,const FConvexVolume & InVolume,const FWorldSelectionElementArgs & SelectionArgs)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326440)

Комментарий исходника

```
Get the selectable elements from this element that are inside the the convex volume
```

<a id="sym-1369625"></a>

## ITypedElementWorldInterface::GetSelectionElementsInBox

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 308 · prototype

```
TArray<FTypedElementHandle> ITypedElementWorldInterface::GetSelectionElementsInBox(const FTypedElementHandle & Handle,const FBox & InBox,const FWorldSelectionElementArgs & SelectionArgs)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326442)

Комментарий исходника

```
Get the selectable elements from this element that are inside the the convex volume
```

<a id="sym-1369626"></a>

## ITypedElementWorldInterface::GetSelectionElementsFromSelectionFunction

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 310 · prototype

```
TArray<FTypedElementHandle> ITypedElementWorldInterface::GetSelectionElementsFromSelectionFunction(const FTypedElementHandle & Handle,const FWorldSelectionElementArgs & SelectionArgs,const TFunction<bool (const FTypedElementHandle &,const FWorldSelectionElementArgs &)> & SelectionFunction)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326444)

<a id="sym-1369627"></a>

## ITypedElementWorldInterface::IsTemplateElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 325 · prototype

```
bool ITypedElementWorldInterface::IsTemplateElement(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326445)

Комментарий исходника

```
Is this element considered a template within its world (eg, a CDO or archetype).
```

<a id="sym-1369628"></a>

## ITypedElementWorldInterface::CanEditElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 331 · prototype

```
bool ITypedElementWorldInterface::CanEditElement(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326446)

Комментарий исходника

```
Can this element actually be edited in the world?
```

<a id="sym-1369629"></a>

## ITypedElementWorldInterface::GetOwnerLevel

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 337 · prototype

```
ULevel * ITypedElementWorldInterface::GetOwnerLevel(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326447)

Комментарий исходника

```
Get the owner level associated with this element, if any.
```

<a id="sym-1369630"></a>

## ITypedElementWorldInterface::GetOwnerWorld

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 343 · prototype

```
UWorld * ITypedElementWorldInterface::GetOwnerWorld(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326448)

Комментарий исходника

```
Get the owner world associated with this element, if any.
```

<a id="sym-1369631"></a>

## ITypedElementWorldInterface::GetBounds

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 349 · prototype

```
bool ITypedElementWorldInterface::GetBounds(const FScriptTypedElementHandle & InElementHandle,FBoxSphereBounds & OutBounds)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326449)

Комментарий исходника

```
Get the bounds of this element, if any.
```

<a id="sym-1369632"></a>

## ITypedElementWorldInterface::CanMoveElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 355 · prototype

```
bool ITypedElementWorldInterface::CanMoveElement(const FScriptTypedElementHandle & InElementHandle,const ETypedElementWorldType InWorldType)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326450)

Комментарий исходника

```
Can the given element be moved within the world?
```

<a id="sym-1369633"></a>

## ITypedElementWorldInterface::CanScaleElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 361 · prototype

```
bool ITypedElementWorldInterface::CanScaleElement(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326451)

Комментарий исходника

```
Can the given element be scaled?
```

<a id="sym-1369634"></a>

## ITypedElementWorldInterface::GetWorldTransform

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 367 · prototype

```
bool ITypedElementWorldInterface::GetWorldTransform(const FScriptTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326452)

Комментарий исходника

```
Get the transform of this element within its owner world, if any.
```

<a id="sym-1369635"></a>

## ITypedElementWorldInterface::SetWorldTransform

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 373 · prototype

```
bool ITypedElementWorldInterface::SetWorldTransform(const FScriptTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326453)

Комментарий исходника

```
Attempt to set the transform of this element within its owner world.
```

<a id="sym-1369636"></a>

## ITypedElementWorldInterface::GetRelativeTransform

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 379 · prototype

```
bool ITypedElementWorldInterface::GetRelativeTransform(const FScriptTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326454)

Комментарий исходника

```
Get the transform of this element relative to its parent, if any.
```

<a id="sym-1369637"></a>

## ITypedElementWorldInterface::SetRelativeTransform

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 385 · prototype

```
bool ITypedElementWorldInterface::SetRelativeTransform(const FScriptTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326455)

Комментарий исходника

```
Attempt to set the transform of this element relative to its parent.
```

<a id="sym-1369638"></a>

## ITypedElementWorldInterface::GetPivotOffset

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 391 · prototype

```
bool ITypedElementWorldInterface::GetPivotOffset(const FScriptTypedElementHandle & InElementHandle,FVector & OutPivotOffset)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326456)

Комментарий исходника

```
Get the local space offset of this element that should be added to its pivot location, if any.
```

<a id="sym-1369639"></a>

## ITypedElementWorldInterface::SetPivotOffset

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 397 · prototype

```
bool ITypedElementWorldInterface::SetPivotOffset(const FScriptTypedElementHandle & InElementHandle,const FVector & InPivotOffset)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326457)

Комментарий исходника

```
Attempt to set the local space offset of this element that should be added to its pivot location.
```

<a id="sym-1369640"></a>

## ITypedElementWorldInterface::NotifyMovementStarted

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 403 · prototype

```
void ITypedElementWorldInterface::NotifyMovementStarted(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326458)

Комментарий исходника

```
Notify that this element is about to be moved.
```

<a id="sym-1369641"></a>

## ITypedElementWorldInterface::NotifyMovementOngoing

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 409 · prototype

```
void ITypedElementWorldInterface::NotifyMovementOngoing(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326459)

Комментарий исходника

```
Notify that this element is currently being moved.
```

<a id="sym-1369642"></a>

## ITypedElementWorldInterface::NotifyMovementEnded

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 415 · prototype

```
void ITypedElementWorldInterface::NotifyMovementEnded(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326460)

Комментарий исходника

```
Notify that this element is done being moved.
```

<a id="sym-1369643"></a>

## ITypedElementWorldInterface::CanDeleteElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 421 · prototype

```
bool ITypedElementWorldInterface::CanDeleteElement(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326461)

Комментарий исходника

```
Can the given element be deleted?
```

<a id="sym-1369644"></a>

## ITypedElementWorldInterface::DeleteElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 428 · prototype

```
bool ITypedElementWorldInterface::DeleteElement(const FScriptTypedElementHandle & InElementHandle,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326462)

Комментарий исходника

```
Delete the given element.
@note Default version calls DeleteElements with a single element.
```

<a id="sym-1369645"></a>

## ITypedElementWorldInterface::CanDuplicateElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 434 · prototype

```
bool ITypedElementWorldInterface::CanDuplicateElement(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326463)

Комментарий исходника

```
Can the given element be duplicated?
```

<a id="sym-1369646"></a>

## ITypedElementWorldInterface::DuplicateElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 441 · prototype

```
FScriptTypedElementHandle ITypedElementWorldInterface::DuplicateElement(const FScriptTypedElementHandle & InElementHandle,UWorld * InWorld,const FVector & InLocationOffset)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326464)

Комментарий исходника

```
Duplicate the given element.
@note Default version calls DuplicateElements with a single element.
```

<a id="sym-1369647"></a>

## ITypedElementWorldInterface::CanPromoteElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 449 · prototype

```
bool ITypedElementWorldInterface::CanPromoteElement(const FScriptTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326465)

Комментарий исходника

```
Can the element be promoted
Generally available when the element is a lighter representation of another element.
Like an instance for example.
```

<a id="sym-1369648"></a>

## ITypedElementWorldInterface::PromoteElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 459 · prototype

```
FScriptTypedElementHandle ITypedElementWorldInterface::PromoteElement(const FScriptTypedElementHandle & InElementHandle,UWorld * OverrideWorld=nullptr)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326466)

Комментарий исходника

```
Promote an element when possible
Generally available when the element is a lighter representation of another element.
Like an instance for example.

@param OverrideWorld Override the world in which the promotion might create new elements. Leave it to null to use the world from the handle.
```

<a id="sym-1369649"></a>

## ITypedElementWorldInterface::GetRegistry

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 465 · prototype

```
class:UTypedElementRegistry & ITypedElementWorldInterface::GetRegistry() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326467)

Комментарий исходника

```
Return the registry associated with this interface implementation
```

<a id="sym-1369650"></a>

## TTypedElement::IsTemplateElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 471 · function

```
bool TTypedElement::IsTemplateElement() const
```

Возвращает результат InterfacePtr->IsTemplateElement с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает InterfacePtr->IsTemplateElement(*this)
```

<a id="sym-1369651"></a>

## TTypedElement::CanEditElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 472 · function

```
bool TTypedElement::CanEditElement() const
```

Возвращает результат InterfacePtr->CanEditElement с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–472

```
472 Возвращает InterfacePtr->CanEditElement(*this)
```

<a id="sym-1369652"></a>

## TTypedElement::GetOwnerLevel

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 473 · function

```
ULevel * TTypedElement::GetOwnerLevel() const
```

Возвращает результат InterfacePtr->GetOwnerLevel с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–473

```
473 Возвращает InterfacePtr->GetOwnerLevel(*this)
```

<a id="sym-1369653"></a>

## TTypedElement::GetOwnerWorld

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 474 · function

```
UWorld * TTypedElement::GetOwnerWorld() const
```

Возвращает результат InterfacePtr->GetOwnerWorld с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–474

```
474 Возвращает InterfacePtr->GetOwnerWorld(*this)
```

<a id="sym-1369654"></a>

## TTypedElement::GetBounds

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 475 · function

```
bool TTypedElement::GetBounds(FBoxSphereBounds & OutBounds) const
```

Возвращает результат InterfacePtr->GetBounds с аргументами *this, OutBounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–475

```
475 Возвращает InterfacePtr->GetBounds(*this, OutBounds)
```

<a id="sym-1369655"></a>

## TTypedElement::CanMoveElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 476 · function

```
bool TTypedElement::CanMoveElement(const ETypedElementWorldType InWorldType) const
```

Возвращает результат InterfacePtr->CanMoveElement с аргументами *this, InWorldType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–476

```
476 Возвращает InterfacePtr->CanMoveElement(*this, InWorldType)
```

<a id="sym-1369656"></a>

## TTypedElement::CanScaleElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 477 · function

```
bool TTypedElement::CanScaleElement() const
```

Возвращает результат InterfacePtr->CanScaleElement с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–477

```
477 Возвращает InterfacePtr->CanScaleElement(*this)
```

<a id="sym-1369657"></a>

## TTypedElement::GetWorldTransform

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 478 · function

```
bool TTypedElement::GetWorldTransform(FTransform & OutTransform) const
```

Возвращает результат InterfacePtr->GetWorldTransform с аргументами *this, OutTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–478

```
478 Возвращает InterfacePtr->GetWorldTransform(*this, OutTransform)
```

<a id="sym-1369658"></a>

## TTypedElement::SetWorldTransform

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 479 · function

```
bool TTypedElement::SetWorldTransform(const FTransform & InTransform) const
```

Возвращает результат InterfacePtr->SetWorldTransform с аргументами *this, InTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–479

```
479 Возвращает InterfacePtr->SetWorldTransform(*this, InTransform)
```

<a id="sym-1369659"></a>

## TTypedElement::GetRelativeTransform

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 480 · function

```
bool TTypedElement::GetRelativeTransform(FTransform & OutTransform) const
```

Возвращает результат InterfacePtr->GetRelativeTransform с аргументами *this, OutTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–480

```
480 Возвращает InterfacePtr->GetRelativeTransform(*this, OutTransform)
```

<a id="sym-1369660"></a>

## TTypedElement::SetRelativeTransform

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 481 · function

```
bool TTypedElement::SetRelativeTransform(const FTransform & InTransform) const
```

Возвращает результат InterfacePtr->SetRelativeTransform с аргументами *this, InTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–481

```
481 Возвращает InterfacePtr->SetRelativeTransform(*this, InTransform)
```

<a id="sym-1369661"></a>

## TTypedElement::GetPivotOffset

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 482 · function

```
bool TTypedElement::GetPivotOffset(FVector & OutPivotOffset) const
```

Возвращает результат InterfacePtr->GetPivotOffset с аргументами *this, OutPivotOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–482

```
482 Возвращает InterfacePtr->GetPivotOffset(*this, OutPivotOffset)
```

<a id="sym-1369662"></a>

## TTypedElement::SetPivotOffset

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 483 · function

```
bool TTypedElement::SetPivotOffset(const FVector & InPivotOffset) const
```

Возвращает результат InterfacePtr->SetPivotOffset с аргументами *this, InPivotOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–483

```
483 Возвращает InterfacePtr->SetPivotOffset(*this, InPivotOffset)
```

<a id="sym-1369663"></a>

## TTypedElement::NotifyMovementStarted

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 484 · function

```
void TTypedElement::NotifyMovementStarted() const
```

Передаёт управление InterfacePtr->NotifyMovementStarted с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 484–484

```
484 Вызывает InterfacePtr->NotifyMovementStarted(*this)
```

<a id="sym-1369664"></a>

## TTypedElement::NotifyMovementOngoing

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 485 · function

```
void TTypedElement::NotifyMovementOngoing() const
```

Передаёт управление InterfacePtr->NotifyMovementOngoing с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 485–485

```
485 Вызывает InterfacePtr->NotifyMovementOngoing(*this)
```

<a id="sym-1369665"></a>

## TTypedElement::NotifyMovementEnded

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 486 · function

```
void TTypedElement::NotifyMovementEnded() const
```

Передаёт управление InterfacePtr->NotifyMovementEnded с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 486–486

```
486 Вызывает InterfacePtr->NotifyMovementEnded(*this)
```

<a id="sym-1369666"></a>

## TTypedElement::FindSuitableTransformAtPoint

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 487 · function

```
bool TTypedElement::FindSuitableTransformAtPoint(const FTransform & InPotentialTransform,FTransform & OutSuitableTransform) const
```

Возвращает результат InterfacePtr->FindSuitableTransformAtPoint с аргументами *this, InPotentialTransform, OutSuitableTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–487

```
487 Возвращает InterfacePtr->FindSuitableTransformAtPoint(*this, InPotentialTransform, OutSuitableTransform)
```

<a id="sym-1369667"></a>

## TTypedElement::FindSuitableTransformAlongPath

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 488 · function

```
bool TTypedElement::FindSuitableTransformAlongPath(const FVector & InPathStart,const FVector & InPathEnd,const FCollisionShape & InTestShape,TArrayView<const FTypedElementHandle> InElementsToIgnore,FTransform & OutSuitableTransform) const
```

Возвращает результат InterfacePtr->FindSuitableTransformAlongPath с аргументами *this, InPathStart, InPathEnd, InTestShape, InElementsToIgnore, OutSuitableTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–488

```
488 Возвращает InterfacePtr->FindSuitableTransformAlongPath(*this, InPathStart, InPathEnd, InTestShape, InElementsToIgnore, OutSuitableTransform)
```

<a id="sym-1369668"></a>

## TTypedElement::AddIgnoredElementToCollisionQueryParams

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 490 · function

```
bool TTypedElement::AddIgnoredElementToCollisionQueryParams(const FTypedElementHandle & InElementHandle,FCollisionQueryParams & InOutParams,bool bAlsoIgnoreSubElements=true) const
```

Возвращает результат AddIgnoredElementToCollisionQueryParams с аргументами InOutParams, bAlsoIgnoreSubElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–490

```
490 Возвращает AddIgnoredElementToCollisionQueryParams(InOutParams, bAlsoIgnoreSubElements)
```

<a id="sym-1369669"></a>

## TTypedElement::AddIgnoredElementToCollisionQueryParams

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 491 · function

```
bool TTypedElement::AddIgnoredElementToCollisionQueryParams(FCollisionQueryParams & InOutParams,bool bAlsoIgnoreSubElements=true) const
```

Возвращает результат InterfacePtr->AddIgnoredElementToCollisionQueryParams с аргументами *this, InOutParams, bAlsoIgnoreSubElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–491

```
491 Возвращает InterfacePtr->AddIgnoredElementToCollisionQueryParams(*this, InOutParams, bAlsoIgnoreSubElements)
```

<a id="sym-1369670"></a>

## TTypedElement::CanDeleteElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 492 · function

```
bool TTypedElement::CanDeleteElement() const
```

Возвращает результат InterfacePtr->CanDeleteElement с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–492

```
492 Возвращает InterfacePtr->CanDeleteElement(*this)
```

<a id="sym-1369671"></a>

## TTypedElement::DeleteElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 493 · function

```
bool TTypedElement::DeleteElement(UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions) const
```

Возвращает результат InterfacePtr->DeleteElement с аргументами *this, InWorld, InSelectionSet, InDeletionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–493

```
493 Возвращает InterfacePtr->DeleteElement(*this, InWorld, InSelectionSet, InDeletionOptions)
```

<a id="sym-1369672"></a>

## TTypedElement::CanDuplicateElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 494 · function

```
bool TTypedElement::CanDuplicateElement() const
```

Возвращает результат InterfacePtr->CanDuplicateElement с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–494

```
494 Возвращает InterfacePtr->CanDuplicateElement(*this)
```

<a id="sym-1369673"></a>

## TTypedElement::DuplicateElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 495 · function

```
FTypedElementHandle TTypedElement::DuplicateElement(UWorld * InWorld,const FVector & InLocationOffset) const
```

Возвращает результат InterfacePtr->DuplicateElement с аргументами *this, InWorld, InLocationOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–495

```
495 Возвращает InterfacePtr->DuplicateElement(*this, InWorld, InLocationOffset)
```

<a id="sym-1369674"></a>

## TTypedElement::CanCopyElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 496 · function

```
bool TTypedElement::CanCopyElement() const
```

Возвращает результат InterfacePtr->CanCopyElement с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–496

```
496 Возвращает InterfacePtr->CanCopyElement(*this)
```

<a id="sym-1369675"></a>

## TTypedElement::CopyElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 497 · function

```
void TTypedElement::CopyElement(FOutputDevice & Out) const
```

Передаёт управление InterfacePtr->CopyElement с аргументами *this, Out. Сам вызов записан как отдельная инструкция.

AST · строки 497–497

```
497 Вызывает InterfacePtr->CopyElement(*this, Out)
```

<a id="sym-1369676"></a>

## TTypedElement::CanPromoteElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 498 · function

```
bool TTypedElement::CanPromoteElement() const
```

Возвращает результат InterfacePtr->CanPromoteElement с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–498

```
498 Возвращает InterfacePtr->CanPromoteElement(*this)
```

<a id="sym-1369677"></a>

## TTypedElement::PromoteElement

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 499 · function

```
FTypedElementHandle TTypedElement::PromoteElement(UWorld * OverrideWorld=nullptr) const
```

Возвращает результат InterfacePtr->PromoteElement с аргументами *this, OverrideWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–499

```
499 Возвращает InterfacePtr->PromoteElement(*this, OverrideWorld)
```

<a id="sym-1369678"></a>

## TTypedElement::IsElementInConvexVolume

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 500 · function

```
bool TTypedElement::IsElementInConvexVolume(const FConvexVolume & InVolume,bool bMustEncompassEntireElement=false) const
```

Возвращает результат InterfacePtr->IsElementInConvexVolume с аргументами *this, InVolume, bMustEncompassEntireElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–500

```
500 Возвращает InterfacePtr->IsElementInConvexVolume(*this, InVolume, bMustEncompassEntireElement)
```

<a id="sym-1369679"></a>

## TTypedElement::IsElementInBox

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 501 · function

```
bool TTypedElement::IsElementInBox(const FBox & InBox,bool bMustEncompassEntireElement=false) const
```

Возвращает результат InterfacePtr->IsElementInBox с аргументами *this, InBox, bMustEncompassEntireElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–501

```
501 Возвращает InterfacePtr->IsElementInBox(*this, InBox, bMustEncompassEntireElement)
```

<a id="sym-1369680"></a>

## TTypedElement::GetSelectionElementsInConvexVolume

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 502 · function

```
TArray<FTypedElementHandle> TTypedElement::GetSelectionElementsInConvexVolume(const FConvexVolume & InVolume,const FWorldSelectionElementArgs & SelectionArgs) const
```

Возвращает результат InterfacePtr->GetSelectionElementsInConvexVolume с аргументами *this, InVolume, SelectionArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–502

```
502 Возвращает InterfacePtr->GetSelectionElementsInConvexVolume(*this, InVolume, SelectionArgs)
```

<a id="sym-1369681"></a>

## TTypedElement::GetSelectionElementsInBox

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 503 · function

```
TArray<FTypedElementHandle> TTypedElement::GetSelectionElementsInBox(const FBox & InBox,const FWorldSelectionElementArgs & SelectionArgs) const
```

Возвращает результат InterfacePtr->GetSelectionElementsInBox с аргументами *this, InBox, SelectionArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–503

```
503 Возвращает InterfacePtr->GetSelectionElementsInBox(*this, InBox, SelectionArgs)
```

<a id="sym-1369682"></a>

## TTypedElement::GetSelectionElementsFromSelectionFunction

Source/Runtime/Engine/Public/Elements/Interfaces/TypedElementWorldInterface.h, строка 504 · function

```
TArray<FTypedElementHandle> TTypedElement::GetSelectionElementsFromSelectionFunction(const FWorldSelectionElementArgs & SelectionArgs,const TFunction<bool (const FTypedElementHandle &,const FWorldSelectionElementArgs &)> & SelectionFunction) const
```

Возвращает результат InterfacePtr->GetSelectionElementsFromSelectionFunction с аргументами *this, SelectionArgs, SelectionFunction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает InterfacePtr->GetSelectionElementsFromSelectionFunction(*this, SelectionArgs, SelectionFunction)
```

<a id="sym-1369683"></a>

## UObjectElementAssetDataInterface::GetAssetData

Source/Runtime/Engine/Public/Elements/Object/ObjectElementAssetDataInterface.h, строка 15 · prototype

```
FAssetData UObjectElementAssetDataInterface::GetAssetData(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326468)

<a id="sym-1369684"></a>

## UObjectElementCounterInterface::IncrementCountersForElement

Source/Runtime/Engine/Public/Elements/Object/ObjectElementCounterInterface.h, строка 14 · prototype

```
void UObjectElementCounterInterface::IncrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326469)

<a id="sym-1369685"></a>

## UObjectElementCounterInterface::DecrementCountersForElement

Source/Runtime/Engine/Public/Elements/Object/ObjectElementCounterInterface.h, строка 15 · prototype

```
void UObjectElementCounterInterface::DecrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326470)

<a id="sym-1369686"></a>

## UObjectElementCounterInterface::IncrementCounterForObjectClass

Source/Runtime/Engine/Public/Elements/Object/ObjectElementCounterInterface.h, строка 17 · prototype

```
void UObjectElementCounterInterface::IncrementCounterForObjectClass(const UObject * InObject,FTypedElementCounter & InOutCounter)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326471)

<a id="sym-1369687"></a>

## UObjectElementCounterInterface::DecrementCounterForObjectClass

Source/Runtime/Engine/Public/Elements/Object/ObjectElementCounterInterface.h, строка 18 · prototype

```
void UObjectElementCounterInterface::DecrementCounterForObjectClass(const UObject * InObject,FTypedElementCounter & InOutCounter)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326472)

<a id="sym-1369688"></a>

## FObjectElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI

Source/Runtime/Engine/Public/Elements/Object/ObjectElementData.h, строка 15 · prototype

```
FObjectElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI(FObjectElementData)
```

[Одноимённые определения макроса](macros.md#macro-1926)

<a id="sym-1369689"></a>

## GetTypedElementDebugId

Source/Runtime/Engine/Public/Elements/Object/ObjectElementData.h, строка 21 · function

```
FString GetTypedElementDebugId(const FObjectElementData & InElementData)
```

AST · строки 21–27

```
23 Объявляет — UObject* Object = InElementData.Object;
24 Возвращает Object ? Object->GetFullName() : TEXT("null")
```

<a id="sym-1369690"></a>

## ObjectElementDataUtil::GetObjectFromHandle

Source/Runtime/Engine/Public/Elements/Object/ObjectElementData.h, строка 37 · prototype

```
UObject * ObjectElementDataUtil::GetObjectFromHandle(const FTypedElementHandle & InHandle,const bool bSilent=false)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326474)

Комментарий исходника

```
Attempt to get the object from the given element handle.
@note This is not typically something you'd want to use outside of data access within an interface implementation.
@return The object if the element handle contains FObjectElementData, otherwise null.
```

<a id="sym-1369691"></a>

## ObjectElementDataUtil::GetObjectFromHandleChecked

Source/Runtime/Engine/Public/Elements/Object/ObjectElementData.h, строка 44 · prototype

```
UObject * ObjectElementDataUtil::GetObjectFromHandleChecked(const FTypedElementHandle & InHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326475)

Комментарий исходника

```
Attempt to get the object from the given element handle, asserting if the element handle doesn't contain FObjectElementData.
@note This is not typically something you'd want to use outside of data access within an interface implementation.
@return The object.
```

<a id="sym-1369692"></a>

## ObjectElementDataUtil::GetObjectsFromHandles

Source/Runtime/Engine/Public/Elements/Object/ObjectElementData.h, строка 52 · function

```
TArray<UObject * > ObjectElementDataUtil::GetObjectsFromHandles(TArrayView<const ElementHandleType> InHandles,const bool bSilent=false)
```

AST · строки 52–66

```
54 Объявляет — TArray<UObject*> Objects;
55 Вызывает Objects.Reserve(InHandles.Num())
57 Перебор — for (const FTypedElementHandle& Handle : InHandles)
59   Если (UObject* Object = GetObjectFromHandle(Handle, bSilent))
61     Вызывает Objects.Add(Object)
65 Возвращает Objects
```

<a id="sym-1369693"></a>

## ObjectElementDataUtil::GetObjectsFromHandlesChecked

Source/Runtime/Engine/Public/Elements/Object/ObjectElementData.h, строка 74 · function

```
TArray<UObject * > ObjectElementDataUtil::GetObjectsFromHandlesChecked(TArrayView<const ElementHandleType> InHandles)
```

AST · строки 74–85

```
76 Объявляет — TArray<UObject*> Objects;
77 Вызывает Objects.Reserve(InHandles.Num())
79 Перебор — for (const FTypedElementHandle& Handle : InHandles)
81   Вызывает Objects.Add(GetObjectFromHandleChecked(Handle))
84 Возвращает Objects
```

<a id="sym-1369694"></a>

## UObjectElementObjectInterface::GetObject

Source/Runtime/Engine/Public/Elements/Object/ObjectElementObjectInterface.h, строка 14 · prototype

```
UObject * UObjectElementObjectInterface::GetObject(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326476)

<a id="sym-1369695"></a>

## USMInstanceElementAssetDataInterface::GetAssetData

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementAssetDataInterface.h, строка 15 · prototype

```
FAssetData USMInstanceElementAssetDataInterface::GetAssetData(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326477)

<a id="sym-1369696"></a>

## FSMInstanceElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementData.h, строка 16 · prototype

```
FSMInstanceElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI(FSMInstanceElementData)
```

[Одноимённые определения макроса](macros.md#macro-1926)

<a id="sym-1369697"></a>

## GetTypedElementDebugId

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementData.h, строка 22 · function

```
FString GetTypedElementDebugId(const FSMInstanceElementData & InElementData)
```

AST · строки 22–28

```
24 Объявляет — UObject* Object = (UObject*)InElementData.InstanceElementId.ISMComponent;
25 Возвращает Object ? Object->GetFullName() : TEXT("null")
```

<a id="sym-1369698"></a>

## SMInstanceElementDataUtil::SMInstanceElementsEnabled

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementData.h, строка 37 · prototype

```
bool SMInstanceElementDataUtil::SMInstanceElementsEnabled()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326481)

Комментарий исходника

```
Test whether static mesh instance elements are currently enabled?
@note Controlled by the CVar: "TypedElements.EnableSMInstanceElements".
```

<a id="sym-1369699"></a>

## SMInstanceElementDataUtil::OnSMInstanceElementsEnabledChanged

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementData.h, строка 39 · prototype

```
FSimpleMulticastDelegate & SMInstanceElementDataUtil::OnSMInstanceElementsEnabledChanged()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326480)

<a id="sym-1369700"></a>

## SMInstanceElementDataUtil::GetSMInstanceManager

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementData.h, строка 45 · prototype

```
ISMInstanceManager * SMInstanceElementDataUtil::GetSMInstanceManager(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326482)

Комментарий исходника

```
Get the static mesh instance manager for the given instance.
@return The static mesh instance manager, or null if this instance cannot be managed.
```

<a id="sym-1369701"></a>

## SMInstanceElementDataUtil::GetSMInstanceFromHandle

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementData.h, строка 52 · prototype

```
FSMInstanceManager SMInstanceElementDataUtil::GetSMInstanceFromHandle(const FTypedElementHandle & InHandle,const bool bSilent=false)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326483)

Комментарий исходника

```
Attempt to get the static mesh instance ID from the given element handle.
@note This is not typically something you'd want to use outside of data access within an interface implementation.
@return The static mesh instance ID if the element handle contains FSMInstanceElementData which resolved to a valid FSMInstanceManager, otherwise an invalid ID.
```

<a id="sym-1369702"></a>

## SMInstanceElementDataUtil::GetSMInstanceFromHandleChecked

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementData.h, строка 59 · prototype

```
FSMInstanceManager SMInstanceElementDataUtil::GetSMInstanceFromHandleChecked(const FTypedElementHandle & InHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326484)

Комментарий исходника

```
Attempt to get the static mesh instance ID from the given element handle, asserting if the element handle doesn't contain FSMInstanceElementData.
@note This is not typically something you'd want to use outside of data access within an interface implementation.
@return The static mesh instance ID, or an invalid ID if the FSMInstanceElementData didn't resolve to a valid FSMInstanceManager.
```

<a id="sym-1369703"></a>

## SMInstanceElementDataUtil::GetSMInstancesFromHandles

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementData.h, строка 67 · function

```
TArray<FSMInstanceManager> SMInstanceElementDataUtil::GetSMInstancesFromHandles(TArrayView<const ElementHandleType> InHandles,const bool bSilent=false)
```

AST · строки 67–81

```
69 Объявляет — TArray<FSMInstanceManager> SMInstanceIds;
70 Вызывает SMInstanceIds.Reserve(InHandles.Num())
72 Перебор — for (const FTypedElementHandle& Handle : InHandles)
74   Если (FSMInstanceManager SMInstanceId = GetSMInstanceFromHandle(Handle, bSilent))
76     Вызывает SMInstanceIds.Add(MoveTemp(SMInstanceId))
80 Возвращает SMInstanceIds
```

<a id="sym-1369704"></a>

## SMInstanceElementDataUtil::GetSMInstancesFromHandlesChecked

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementData.h, строка 89 · function

```
TArray<FSMInstanceManager> SMInstanceElementDataUtil::GetSMInstancesFromHandlesChecked(TArrayView<const ElementHandleType> InHandles)
```

AST · строки 89–103

```
91 Объявляет — TArray<FSMInstanceManager> SMInstanceIds;
92 Вызывает SMInstanceIds.Reserve(InHandles.Num())
94 Перебор — for (const FTypedElementHandle& Handle : InHandles)
96   Если (FSMInstanceManager SMInstanceId = GetSMInstanceFromHandleChecked(Handle))
98     Вызывает SMInstanceIds.Add(MoveTemp(SMInstanceId))
102 Возвращает SMInstanceIds
```

<a id="sym-1369705"></a>

## USMInstanceElementHierarchyInterface::GetParentElement

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementHierarchyInterface.h, строка 14 · prototype

```
FTypedElementHandle USMInstanceElementHierarchyInterface::GetParentElement(const FTypedElementHandle & InElementHandle,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326485)

<a id="sym-1369706"></a>

## FSMInstanceId::operator bool

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 21 · function

```
FSMInstanceId::operator bool() const
```

Границы Ctags · строки 21–25

```
23 Возвращает ISMComponent != nullptr && InstanceIndex != INDEX_NONE
```

<a id="sym-1369707"></a>

## FSMInstanceId::operator ==

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 27 · function

```
bool FSMInstanceId::operator ==(const FSMInstanceId & InRHS) const
```

AST · строки 27–31

```
29 Возвращает ISMComponent == InRHS.ISMComponent && InstanceIndex == InRHS.InstanceIndex
```

<a id="sym-1369708"></a>

## FSMInstanceId::operator !=

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 33 · function

```
bool FSMInstanceId::operator !=(const FSMInstanceId & InRHS) const
```

AST · строки 33–36

```
35 Возвращает !(*this == InRHS)
```

<a id="sym-1369709"></a>

## GetTypeHash

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 38 · function

```
uint32 GetTypeHash(const FSMInstanceId & InId)
```

AST · строки 38–41

```
40 Возвращает HashCombine(GetTypeHash(InId.InstanceIndex), GetTypeHash(InId.ISMComponent))
```

<a id="sym-1369710"></a>

## FSMInstanceElementId::operator bool

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 54 · function

```
FSMInstanceElementId::operator bool() const
```

Границы Ctags · строки 54–58

```
56 Возвращает ISMComponent != nullptr && InstanceId != 0
```

<a id="sym-1369711"></a>

## FSMInstanceElementId::operator ==

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 60 · function

```
bool FSMInstanceElementId::operator ==(const FSMInstanceElementId & InRHS) const
```

AST · строки 60–64

```
62 Возвращает ISMComponent == InRHS.ISMComponent && InstanceId == InRHS.InstanceId
```

<a id="sym-1369712"></a>

## FSMInstanceElementId::operator !=

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 66 · function

```
bool FSMInstanceElementId::operator !=(const FSMInstanceElementId & InRHS) const
```

AST · строки 66–69

```
68 Возвращает !(*this == InRHS)
```

<a id="sym-1369713"></a>

## GetTypeHash

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 71 · function

```
uint32 GetTypeHash(const FSMInstanceElementId & InId)
```

AST · строки 71–74

```
73 Возвращает HashCombine(GetTypeHash(InId.InstanceId), GetTypeHash(InId.ISMComponent))
```

<a id="sym-1369714"></a>

## FSMInstanceElementIdMapEntry::FSMInstanceElementIdMapEntry

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 85 · prototype

```
FSMInstanceElementIdMapEntry::FSMInstanceElementIdMapEntry(FSMInstanceElementIdMap * InOwner,UInstancedStaticMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326486)

<a id="sym-1369715"></a>

## FSMInstanceElementIdMapEntry::~FSMInstanceElementIdMapEntry

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 86 · prototype

```
FSMInstanceElementIdMapEntry::~FSMInstanceElementIdMapEntry()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326487)

<a id="sym-1369716"></a>

## FSMInstanceElementIdMap::Get

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 108 · prototype

```
FSMInstanceElementIdMap & FSMInstanceElementIdMap::Get()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326488)

<a id="sym-1369717"></a>

## FSMInstanceElementIdMap::~FSMInstanceElementIdMap

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 110 · prototype

```
FSMInstanceElementIdMap::~FSMInstanceElementIdMap()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326489)

<a id="sym-1369718"></a>

## FSMInstanceElementIdMap::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 116 · prototype

```
FSMInstanceElementIdMap::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnInstanceRemapped,const FSMInstanceElementId &,int32,int32)
```

Явное объявление · строки 116–116

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInstanceRemapped,const FSMInstanceElementId &,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1369719"></a>

## FSMInstanceElementIdMap::OnInstanceRemapped

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 117 · function

```
FOnInstanceRemapped & FSMInstanceElementIdMap::OnInstanceRemapped()
```

Границы Ctags · строки 117–120

```
119 Возвращает OnInstanceRemappedDelegate
```

<a id="sym-1369720"></a>

## FSMInstanceElementIdMap::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 125 · prototype

```
FSMInstanceElementIdMap::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnInstancePreRemoval,const FSMInstanceElementId &,int32)
```

Явное объявление · строки 125–125

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInstancePreRemoval,const FSMInstanceElementId &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1369721"></a>

## FSMInstanceElementIdMap::OnInstancePreRemoval

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 126 · function

```
FOnInstancePreRemoval & FSMInstanceElementIdMap::OnInstancePreRemoval()
```

Границы Ctags · строки 126–129

```
128 Возвращает OnInstancePreRemovalDelegate
```

<a id="sym-1369722"></a>

## FSMInstanceElementIdMap::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 134 · prototype

```
FSMInstanceElementIdMap::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnInstanceRemoved,const FSMInstanceElementId &,int32)
```

Явное объявление · строки 134–134

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInstanceRemoved,const FSMInstanceElementId &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1369723"></a>

## FSMInstanceElementIdMap::OnInstanceRemoved

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 135 · function

```
FOnInstanceRemoved & FSMInstanceElementIdMap::OnInstanceRemoved()
```

Границы Ctags · строки 135–138

```
137 Возвращает OnInstanceRemovedDelegate
```

<a id="sym-1369724"></a>

## FSMInstanceElementIdMap::GetSMInstanceIdFromSMInstanceElementId

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 143 · prototype

```
FSMInstanceId FSMInstanceElementIdMap::GetSMInstanceIdFromSMInstanceElementId(const FSMInstanceElementId & InSMInstanceElementId)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326490)

Комментарий исходника

```
Given a FSMInstanceElementId, attempt to convert it into a FSMInstanceId.
```

<a id="sym-1369725"></a>

## FSMInstanceElementIdMap::GetSMInstanceElementIdFromSMInstanceId

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 148 · prototype

```
FSMInstanceElementId FSMInstanceElementIdMap::GetSMInstanceElementIdFromSMInstanceId(const FSMInstanceId & InSMInstanceId,const bool bAllowCreate=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326491)

Комментарий исходника

```
Given a FSMInstanceId, attempt to convert it into a FSMInstanceElementId.
```

<a id="sym-1369726"></a>

## FSMInstanceElementIdMap::GetSMInstanceElementIdsForComponent

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 153 · prototype

```
TArray<FSMInstanceElementId> FSMInstanceElementIdMap::GetSMInstanceElementIdsForComponent(UInstancedStaticMeshComponent * InComponent) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326492)

Комментарий исходника

```
Given an ISM component, get all FSMInstanceElementId values that are currently mapped for it.
```

<a id="sym-1369727"></a>

## FSMInstanceElementIdMap::OnComponentReplaced

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 158 · prototype

```
void FSMInstanceElementIdMap::OnComponentReplaced(UInstancedStaticMeshComponent * InOldComponent,UInstancedStaticMeshComponent * InNewComponent)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326493)

Комментарий исходника

```
Called when one ISM component is replaced with another, and attempts to copy the ID mapping of the old component to the new.
```

<a id="sym-1369728"></a>

## FSMInstanceElementIdMap::AddReferencedObjects

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 162 · prototype

```
void FSMInstanceElementIdMap::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326500)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-1369729"></a>

## FSMInstanceElementIdMap::GetReferencerName

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 163 · function

```
FString FSMInstanceElementIdMap::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSMInstanceElementIdMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает TEXT("FSMInstanceElementIdMap")
```

<a id="sym-1369730"></a>

## FSMInstanceElementIdMap::SerializeIdMappings

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 169 · prototype

```
void FSMInstanceElementIdMap::SerializeIdMappings(FSMInstanceElementIdMapEntry * InEntry,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326494)

<a id="sym-1369731"></a>

## FSMInstanceElementIdMap::OnInstanceIndexUpdated

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 172 · prototype

```
void FSMInstanceElementIdMap::OnInstanceIndexUpdated(UInstancedStaticMeshComponent * InComponent,TArrayView<const FInstancedStaticMeshDelegates::FInstanceIndexUpdateData> InIndexUpdates)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326495)

<a id="sym-1369732"></a>

## FSMInstanceElementIdMap::ClearInstanceData_NoLock

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 174 · prototype

```
void FSMInstanceElementIdMap::ClearInstanceData_NoLock(UInstancedStaticMeshComponent * InComponent,FSMInstanceElementIdMapEntry & InEntry)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326496)

<a id="sym-1369733"></a>

## FSMInstanceElementIdMap::OnObjectModified

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 177 · prototype

```
void FSMInstanceElementIdMap::OnObjectModified(UObject * InObject)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326497)

<a id="sym-1369734"></a>

## FSMInstanceElementIdMap::RegisterCallbacks

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 180 · prototype

```
void FSMInstanceElementIdMap::RegisterCallbacks()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326498)

<a id="sym-1369735"></a>

## FSMInstanceElementIdMap::UnregisterCallbacks

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 182 · prototype

```
void FSMInstanceElementIdMap::UnregisterCallbacks()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326499)

<a id="sym-1369736"></a>

## USMInstanceElementIdMapTransactor::USMInstanceElementIdMapTransactor

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 208 · prototype

```
USMInstanceElementIdMapTransactor::USMInstanceElementIdMapTransactor()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326501)

<a id="sym-1369737"></a>

## USMInstanceElementIdMapTransactor::SetOwnerEntry

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 211 · function

```
void USMInstanceElementIdMapTransactor::SetOwnerEntry(FSMInstanceElementIdMapEntry * InOwnerEntry)
```

Выполняет присваивание OwnerEntry из InOwnerEntry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–214

```
213 Записывает в OwnerEntry значение InOwnerEntry
```

<a id="sym-1369738"></a>

## USMInstanceElementIdMapTransactor::Serialize

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementId.h, строка 217 · prototype

```
void USMInstanceElementIdMapTransactor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326503)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1369739"></a>

## USMInstanceElementPrimitiveCustomDataInterface::SetCustomData

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementPrimitiveCustomDataInterface.h, строка 14 · prototype

```
void USMInstanceElementPrimitiveCustomDataInterface::SetCustomData(const FTypedElementHandle & InElementHandle,TArrayView<const float> CustomDataFloats,bool bMarkRenderStateDirty)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326504)

<a id="sym-1369740"></a>

## USMInstanceElementPrimitiveCustomDataInterface::SetCustomDataValue

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementPrimitiveCustomDataInterface.h, строка 15 · prototype

```
void USMInstanceElementPrimitiveCustomDataInterface::SetCustomDataValue(const FTypedElementHandle & InElementHandle,int32 CustomDataIndex,float CustomDataValue,bool bMarkRenderStateDirty)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326505)

<a id="sym-1369741"></a>

## USMInstanceElementSelectionInterface::SelectElement

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementSelectionInterface.h, строка 14 · prototype

```
bool USMInstanceElementSelectionInterface::SelectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326506)

<a id="sym-1369742"></a>

## USMInstanceElementSelectionInterface::DeselectElement

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementSelectionInterface.h, строка 15 · prototype

```
bool USMInstanceElementSelectionInterface::DeselectElement(const FTypedElementHandle & InElementHandle,const FTypedElementListPtr & InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326507)

<a id="sym-1369743"></a>

## USMInstanceElementWorldInterface::CanEditElement

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 14 · prototype

```
bool USMInstanceElementWorldInterface::CanEditElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326508)

<a id="sym-1369744"></a>

## USMInstanceElementWorldInterface::IsTemplateElement

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 15 · prototype

```
bool USMInstanceElementWorldInterface::IsTemplateElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326509)

<a id="sym-1369745"></a>

## USMInstanceElementWorldInterface::GetOwnerLevel

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 16 · prototype

```
ULevel * USMInstanceElementWorldInterface::GetOwnerLevel(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326510)

<a id="sym-1369746"></a>

## USMInstanceElementWorldInterface::GetOwnerWorld

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 17 · prototype

```
UWorld * USMInstanceElementWorldInterface::GetOwnerWorld(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326511)

<a id="sym-1369747"></a>

## USMInstanceElementWorldInterface::GetBounds

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 18 · prototype

```
bool USMInstanceElementWorldInterface::GetBounds(const FTypedElementHandle & InElementHandle,FBoxSphereBounds & OutBounds)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326512)

<a id="sym-1369748"></a>

## USMInstanceElementWorldInterface::CanMoveElement

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 19 · prototype

```
bool USMInstanceElementWorldInterface::CanMoveElement(const FTypedElementHandle & InElementHandle,const ETypedElementWorldType InWorldType)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326513)

<a id="sym-1369749"></a>

## USMInstanceElementWorldInterface::GetWorldTransform

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 20 · prototype

```
bool USMInstanceElementWorldInterface::GetWorldTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326514)

<a id="sym-1369750"></a>

## USMInstanceElementWorldInterface::SetWorldTransform

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 21 · prototype

```
bool USMInstanceElementWorldInterface::SetWorldTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326515)

<a id="sym-1369751"></a>

## USMInstanceElementWorldInterface::GetRelativeTransform

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 22 · prototype

```
bool USMInstanceElementWorldInterface::GetRelativeTransform(const FTypedElementHandle & InElementHandle,FTransform & OutTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326516)

<a id="sym-1369752"></a>

## USMInstanceElementWorldInterface::SetRelativeTransform

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 23 · prototype

```
bool USMInstanceElementWorldInterface::SetRelativeTransform(const FTypedElementHandle & InElementHandle,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326517)

<a id="sym-1369753"></a>

## USMInstanceElementWorldInterface::NotifyMovementStarted

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 24 · prototype

```
void USMInstanceElementWorldInterface::NotifyMovementStarted(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326518)

<a id="sym-1369754"></a>

## USMInstanceElementWorldInterface::NotifyMovementOngoing

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 25 · prototype

```
void USMInstanceElementWorldInterface::NotifyMovementOngoing(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326519)

<a id="sym-1369755"></a>

## USMInstanceElementWorldInterface::NotifyMovementEnded

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 26 · prototype

```
void USMInstanceElementWorldInterface::NotifyMovementEnded(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326520)

<a id="sym-1369756"></a>

## USMInstanceElementWorldInterface::GetSelectionElementsFromSelectionFunction

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceElementWorldInterface.h, строка 27 · prototype

```
TArray<FTypedElementHandle> USMInstanceElementWorldInterface::GetSelectionElementsFromSelectionFunction(const FTypedElementHandle & InElementHandle,const FWorldSelectionElementArgs & SelectionArgs,const TFunction<bool (const FTypedElementHandle &,const FWorldSelectionElementArgs &)> & SelectionFunction)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326521)

<a id="sym-1369757"></a>

## ISMInstanceManager::GetSMInstanceDisplayName

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 33 · function

```
FText ISMInstanceManager::GetSMInstanceDisplayName(const FSMInstanceId & InstanceId) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FText()
```

<a id="sym-1369758"></a>

## ISMInstanceManager::GetSMInstanceTooltip

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 41 · function

```
FText ISMInstanceManager::GetSMInstanceTooltip(const FSMInstanceId & InstanceId) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FText()
```

<a id="sym-1369759"></a>

## ISMInstanceManager::CanEditSMInstance

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 50 · prototype

```
bool ISMInstanceManager::CanEditSMInstance(const FSMInstanceId & InstanceId) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369760"></a>

## ISMInstanceManager::CanMoveSMInstance

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 56 · prototype

```
bool ISMInstanceManager::CanMoveSMInstance(const FSMInstanceId & InstanceId,const ETypedElementWorldType WorldType) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369761"></a>

## ISMInstanceManager::GetSMInstanceTransform

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 63 · prototype

```
bool ISMInstanceManager::GetSMInstanceTransform(const FSMInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369762"></a>

## ISMInstanceManager::SetSMInstanceTransform

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 70 · prototype

```
bool ISMInstanceManager::SetSMInstanceTransform(const FSMInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369763"></a>

## ISMInstanceManager::NotifySMInstanceMovementStarted

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 76 · prototype

```
void ISMInstanceManager::NotifySMInstanceMovementStarted(const FSMInstanceId & InstanceId)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369764"></a>

## ISMInstanceManager::NotifySMInstanceMovementOngoing

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 82 · prototype

```
void ISMInstanceManager::NotifySMInstanceMovementOngoing(const FSMInstanceId & InstanceId)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369765"></a>

## ISMInstanceManager::NotifySMInstanceMovementEnded

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 88 · prototype

```
void ISMInstanceManager::NotifySMInstanceMovementEnded(const FSMInstanceId & InstanceId)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369766"></a>

## ISMInstanceManager::NotifySMInstanceSelectionChanged

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 94 · prototype

```
void ISMInstanceManager::NotifySMInstanceSelectionChanged(const FSMInstanceId & InstanceId,const bool bIsSelected)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369767"></a>

## ISMInstanceManager::ForEachSMInstanceInSelectionGroup

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 109 · function

```
void ISMInstanceManager::ForEachSMInstanceInSelectionGroup(const FSMInstanceId & InstanceId,TFunctionRef<bool (FSMInstanceId)> Callback)
```

Передаёт управление Callback с аргументами InstanceId. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает Callback(InstanceId)
```

<a id="sym-1369768"></a>

## ISMInstanceManager::CanDeleteSMInstance

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 118 · function

```
bool ISMInstanceManager::CanDeleteSMInstance(const FSMInstanceId & InstanceId) const
```

Возвращает результат CanEditSMInstance с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает CanEditSMInstance(InstanceId)
```

<a id="sym-1369769"></a>

## ISMInstanceManager::DeleteSMInstances

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 127 · prototype

```
bool ISMInstanceManager::DeleteSMInstances(TArrayView<const FSMInstanceId> InstanceIds)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369770"></a>

## ISMInstanceManager::CanDuplicateSMInstance

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 133 · function

```
bool ISMInstanceManager::CanDuplicateSMInstance(const FSMInstanceId & InstanceId) const
```

Возвращает результат CanEditSMInstance с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает CanEditSMInstance(InstanceId)
```

<a id="sym-1369771"></a>

## ISMInstanceManager::DuplicateSMInstances

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 142 · prototype

```
bool ISMInstanceManager::DuplicateSMInstances(TArrayView<const FSMInstanceId> InstanceIds,TArray<FSMInstanceId> & OutNewInstanceIds)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369772"></a>

## ISMInstanceManager::GetSMInstanceEditingProxyClass

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 148 · function

```
TSubclassOf<USMInstanceProxyEditingObject> ISMInstanceManager::GetSMInstanceEditingProxyClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 148–151

```
150 Возвращает nullptr
```

<a id="sym-1369773"></a>

## USMInstanceProxyEditingObject::Initialize

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 160 · function

```
void USMInstanceProxyEditingObject::Initialize(const FSMInstanceElementId & InSMInstanceElementId)
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1369774"></a>

## USMInstanceProxyEditingObject::Shutdown

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 161 · function

```
void USMInstanceProxyEditingObject::Shutdown()
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-1369775"></a>

## USMInstanceProxyEditingObject::SyncProxyStateFromInstance

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 163 · function

```
bool USMInstanceProxyEditingObject::SyncProxyStateFromInstance()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–163

```
163 Возвращает false
```

<a id="sym-1369776"></a>

## ISMInstanceManagerProvider::GetSMInstanceManager

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 185 · prototype

```
ISMInstanceManager * ISMInstanceManagerProvider::GetSMInstanceManager(const FSMInstanceId & InstanceId)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369777"></a>

## FSMInstanceManager::FSMInstanceManager

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 194 · prototype

```
FSMInstanceManager::FSMInstanceManager()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369778"></a>

## FSMInstanceManager::FSMInstanceManager

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 196 · function

```
FSMInstanceManager::FSMInstanceManager(const FSMInstanceId & InInstanceId,ISMInstanceManager * InInstanceManager)
```

AST · строки 196–200

```
197 Инициализирует — : InstanceId(InInstanceId) , InstanceManager(InInstanceManager)
199 Пустое тело функции.
```

<a id="sym-1369779"></a>

## FSMInstanceManager::operator bool

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 202 · function

```
FSMInstanceManager::operator bool() const
```

Границы Ctags · строки 202–206

```
204 Возвращает InstanceId && InstanceManager
```

<a id="sym-1369780"></a>

## FSMInstanceManager::operator ==

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 208 · function

```
bool FSMInstanceManager::operator ==(const FSMInstanceManager & InRHS) const
```

AST · строки 208–212

```
210 Возвращает InstanceId == InRHS.InstanceId && InstanceManager == InRHS.InstanceManager
```

<a id="sym-1369781"></a>

## FSMInstanceManager::operator !=

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 214 · function

```
bool FSMInstanceManager::operator !=(const FSMInstanceManager & InRHS) const
```

AST · строки 214–217

```
216 Возвращает !(*this == InRHS)
```

<a id="sym-1369782"></a>

## GetTypeHash

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 219 · function

```
uint32 GetTypeHash(const FSMInstanceManager & InId)
```

Возвращает результат GetTypeHash с аргументами InId.InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает GetTypeHash(InId.InstanceId)
```

<a id="sym-1369783"></a>

## FSMInstanceManager::GetInstanceId

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 224 · function

```
const FSMInstanceId & FSMInstanceManager::GetInstanceId() const
```

Границы Ctags · строки 224–224

```
224 Возвращает InstanceId
```

<a id="sym-1369784"></a>

## FSMInstanceManager::GetInstanceManager

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 225 · function

```
ISMInstanceManager * FSMInstanceManager::GetInstanceManager() const
```

AST · строки 225–225

```
225 Возвращает InstanceManager
```

<a id="sym-1369785"></a>

## FSMInstanceManager::GetISMComponent

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 227 · function

```
UInstancedStaticMeshComponent * FSMInstanceManager::GetISMComponent() const
```

AST · строки 227–227

```
227 Возвращает InstanceId.ISMComponent
```

<a id="sym-1369786"></a>

## FSMInstanceManager::GetISMInstanceIndex

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 228 · function

```
int32 FSMInstanceManager::GetISMInstanceIndex() const
```

AST · строки 228–228

```
228 Возвращает InstanceId.InstanceIndex
```

<a id="sym-1369787"></a>

## FSMInstanceManager::GetSMInstanceDisplayName

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 231 · function

```
FText FSMInstanceManager::GetSMInstanceDisplayName() const
```

Возвращает результат InstanceManager->GetSMInstanceDisplayName с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает InstanceManager->GetSMInstanceDisplayName(InstanceId)
```

<a id="sym-1369788"></a>

## FSMInstanceManager::GetSMInstanceTooltip

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 232 · function

```
FText FSMInstanceManager::GetSMInstanceTooltip() const
```

Возвращает результат InstanceManager->GetSMInstanceTooltip с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает InstanceManager->GetSMInstanceTooltip(InstanceId)
```

<a id="sym-1369789"></a>

## FSMInstanceManager::CanEditSMInstance

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 233 · function

```
bool FSMInstanceManager::CanEditSMInstance() const
```

Возвращает результат InstanceManager->CanEditSMInstance с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает InstanceManager->CanEditSMInstance(InstanceId)
```

<a id="sym-1369790"></a>

## FSMInstanceManager::CanMoveSMInstance

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 234 · function

```
bool FSMInstanceManager::CanMoveSMInstance(const ETypedElementWorldType WorldType) const
```

Возвращает результат InstanceManager->CanMoveSMInstance с аргументами InstanceId, WorldType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает InstanceManager->CanMoveSMInstance(InstanceId, WorldType)
```

<a id="sym-1369791"></a>

## FSMInstanceManager::GetSMInstanceTransform

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 235 · function

```
bool FSMInstanceManager::GetSMInstanceTransform(FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

Возвращает результат InstanceManager->GetSMInstanceTransform с аргументами InstanceId, OutInstanceTransform, bWorldSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает InstanceManager->GetSMInstanceTransform(InstanceId, OutInstanceTransform, bWorldSpace)
```

<a id="sym-1369792"></a>

## FSMInstanceManager::SetSMInstanceTransform

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 236 · function

```
bool FSMInstanceManager::SetSMInstanceTransform(const FTransform & InstanceTransform,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false) const
```

Возвращает результат InstanceManager->SetSMInstanceTransform с аргументами InstanceId, InstanceTransform, bWorldSpace, bMarkRenderStateDirty, bTeleport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает InstanceManager->SetSMInstanceTransform(InstanceId, InstanceTransform, bWorldSpace, bMarkRenderStateDirty, bTeleport)
```

<a id="sym-1369793"></a>

## FSMInstanceManager::NotifySMInstanceMovementStarted

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 237 · function

```
void FSMInstanceManager::NotifySMInstanceMovementStarted() const
```

Возвращает результат InstanceManager->NotifySMInstanceMovementStarted с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает InstanceManager->NotifySMInstanceMovementStarted(InstanceId)
```

<a id="sym-1369794"></a>

## FSMInstanceManager::NotifySMInstanceMovementOngoing

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 238 · function

```
void FSMInstanceManager::NotifySMInstanceMovementOngoing() const
```

Возвращает результат InstanceManager->NotifySMInstanceMovementOngoing с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает InstanceManager->NotifySMInstanceMovementOngoing(InstanceId)
```

<a id="sym-1369795"></a>

## FSMInstanceManager::NotifySMInstanceMovementEnded

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 239 · function

```
void FSMInstanceManager::NotifySMInstanceMovementEnded() const
```

Возвращает результат InstanceManager->NotifySMInstanceMovementEnded с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает InstanceManager->NotifySMInstanceMovementEnded(InstanceId)
```

<a id="sym-1369796"></a>

## FSMInstanceManager::NotifySMInstanceSelectionChanged

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 240 · function

```
void FSMInstanceManager::NotifySMInstanceSelectionChanged(const bool bIsSelected) const
```

Возвращает результат InstanceManager->NotifySMInstanceSelectionChanged с аргументами InstanceId, bIsSelected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает InstanceManager->NotifySMInstanceSelectionChanged(InstanceId, bIsSelected)
```

<a id="sym-1369797"></a>

## FSMInstanceManager::ForEachSMInstanceInSelectionGroup

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 241 · function

```
void FSMInstanceManager::ForEachSMInstanceInSelectionGroup(TFunctionRef<bool (FSMInstanceId)> Callback) const
```

Возвращает результат InstanceManager->ForEachSMInstanceInSelectionGroup с аргументами InstanceId, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает InstanceManager->ForEachSMInstanceInSelectionGroup(InstanceId, Callback)
```

<a id="sym-1369798"></a>

## FSMInstanceManager::CanDeleteSMInstance

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 242 · function

```
bool FSMInstanceManager::CanDeleteSMInstance() const
```

Возвращает результат InstanceManager->CanDeleteSMInstance с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает InstanceManager->CanDeleteSMInstance(InstanceId)
```

<a id="sym-1369799"></a>

## FSMInstanceManager::DeleteSMInstance

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 243 · function

```
bool FSMInstanceManager::DeleteSMInstance() const
```

AST · строки 243–243

```
243 Возвращает InstanceManager->DeleteSMInstances(MakeArrayView(&InstanceId, 1))
```

<a id="sym-1369800"></a>

## FSMInstanceManager::CanDuplicateSMInstance

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 244 · function

```
bool FSMInstanceManager::CanDuplicateSMInstance() const
```

Возвращает результат InstanceManager->CanDuplicateSMInstance с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает InstanceManager->CanDuplicateSMInstance(InstanceId)
```

<a id="sym-1369801"></a>

## FSMInstanceManager::DuplicateSMInstance

Source/Runtime/Engine/Public/Elements/SMInstance/SMInstanceManager.h, строка 245 · function

```
bool FSMInstanceManager::DuplicateSMInstance(FSMInstanceId & OutNewInstanceId) const
```

AST · строки 245–254

```
247 Объявляет — TArray<FSMInstanceId> NewInstanceIds;
248 Если (InstanceManager->DuplicateSMInstances(MakeArrayView(&InstanceId, 1), NewInstanceIds))
250   Записывает в OutNewInstanceId значение NewInstanceIds[0]
251   Возвращает true
253 Возвращает false
```

<a id="sym-1369802"></a>

## FMaterialOverlayHelper::AppendAllOverlayMaterial

Source/Runtime/Engine/Public/Engine/MaterialOverlayHelper.h, строка 15 · function

```
void FMaterialOverlayHelper::AppendAllOverlayMaterial(const TArray<TObjectPtr<UMaterialInterface>> & SourceMaterials,TArray<UMaterialInterface * > & OutMaterials,bool & bOutHaveNullEntry)
```

AST · строки 15–29

```
17 Записывает в bOutHaveNullEntry значение false
18 Перебор — for(const TObjectPtr<UMaterialInterface>& SourceMaterial : SourceMaterials)
20   Если (SourceMaterial)
22     Вызывает OutMaterials.Add(SourceMaterial)
24   Иначе
26     Записывает в bOutHaveNullEntry значение true
```

<a id="sym-1369803"></a>

## FMaterialOverlayHelper::AppendAllOverlayMaterial

Source/Runtime/Engine/Public/Engine/MaterialOverlayHelper.h, строка 31 · function

```
void FMaterialOverlayHelper::AppendAllOverlayMaterial(const TArray<TObjectPtr<UMaterialInterface>> & SourceMaterials,TArray<UMaterialInterface * > & OutMaterials)
```

AST · строки 31–35

```
33 Объявляет — bool bHaveNullEntry = false;
34 Вызывает AppendAllOverlayMaterial(SourceMaterials, OutMaterials, bHaveNullEntry)
```

<a id="sym-1369804"></a>

## FMaterialOverlayHelper::ForceMaterial

Source/Runtime/Engine/Public/Engine/MaterialOverlayHelper.h, строка 37 · function

```
void FMaterialOverlayHelper::ForceMaterial(TArray<TObjectPtr<UMaterialInterface>> & SourceMaterials,UMaterialInterface * ForceMaterial)
```

AST · строки 37–43

```
39 Цикл — for (int32 SlotIndex = 0; SlotIndex < SourceMaterials.Num(); ++SlotIndex)
41   Записывает в SourceMaterials[SlotIndex] значение ForceMaterial
```

<a id="sym-1369805"></a>

## FMaterialOverlayHelper::ForceMaterial

Source/Runtime/Engine/Public/Engine/MaterialOverlayHelper.h, строка 45 · function

```
bool FMaterialOverlayHelper::ForceMaterial(TArray<TObjectPtr<UMaterialInterface>> & SourceMaterials,const int32 SlotIndex,UMaterialInterface * ForceMaterial)
```

AST · строки 45–53

```
47 Если (SourceMaterials.IsValidIndex(SlotIndex))
49   Записывает в SourceMaterials[SlotIndex] значение ForceMaterial
50   Возвращает true
52 Возвращает false
```

<a id="sym-1369806"></a>

## FMaterialOverlayHelper::GetOverlayMaterial

Source/Runtime/Engine/Public/Engine/MaterialOverlayHelper.h, строка 55 · function

```
UMaterialInterface * FMaterialOverlayHelper::GetOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & SourceMaterials,const int32 SlotIndex)
```

AST · строки 55–58

```
57 Возвращает SourceMaterials.IsValidIndex(SlotIndex) ? SourceMaterials[SlotIndex] : nullptr
```

<a id="sym-1369807"></a>

## FOverlapInfo::FOverlapInfo

Source/Runtime/Engine/Public/Engine/OverlapInfo.h, строка 17 · function

```
FOverlapInfo::FOverlapInfo()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-1369808"></a>

## FOverlapInfo::FOverlapInfo

Source/Runtime/Engine/Public/Engine/OverlapInfo.h, строка 20 · function

```
FOverlapInfo::FOverlapInfo(const FHitResult & InSweepResult)
```

AST · строки 20–23

```
21 Инициализирует — : bFromSweep(true), OverlapInfo(InSweepResult)
22 Пустое тело функции.
```

<a id="sym-1369809"></a>

## FOverlapInfo::FOverlapInfo

Source/Runtime/Engine/Public/Engine/OverlapInfo.h, строка 25 · prototype

```
FOverlapInfo::FOverlapInfo(UPrimitiveComponent * InComponent,int32 InBodyIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1322.md#sym-1321537)

<a id="sym-1369810"></a>

## FOverlapInfo::GetBodyIndex

Source/Runtime/Engine/Public/Engine/OverlapInfo.h, строка 27 · function

```
int32 FOverlapInfo::GetBodyIndex() const
```

AST · строки 27–27

```
27 Возвращает OverlapInfo.Item
```

<a id="sym-1369811"></a>

## operator ==

Source/Runtime/Engine/Public/Engine/OverlapInfo.h, строка 30 · function

```
bool operator ==(const FOverlapInfo & LHS,const FOverlapInfo & RHS)
```

AST · строки 30–30

```
30 Возвращает LHS.OverlapInfo.Component == RHS.OverlapInfo.Component && LHS.OverlapInfo.Item == RHS.OverlapInfo.Item
```

<a id="sym-1369812"></a>

## FFastOverlapInfoCompare::FFastOverlapInfoCompare

Source/Runtime/Engine/Public/Engine/OverlapInfo.h, строка 48 · function

```
FFastOverlapInfoCompare::FFastOverlapInfoCompare(const FOverlapInfo & BaseInfo)
```

AST · строки 48–51

```
49 Инициализирует — : MyBaseInfo(BaseInfo)
50 Пустое тело функции.
```

<a id="sym-1369813"></a>

## FFastOverlapInfoCompare::operator () 

Source/Runtime/Engine/Public/Engine/OverlapInfo.h, строка 53 · function

```
bool FFastOverlapInfoCompare::operator () (const FOverlapInfo & Info)
```

AST · строки 53–57

```
55 Возвращает MyBaseInfo.OverlapInfo.Component.HasSameIndexAndSerialNumber(Info.OverlapInfo.Component) && MyBaseInfo.GetBodyIndex() == Info.GetBodyIndex()
```

<a id="sym-1369814"></a>

## FFastOverlapInfoCompare::operator () 

Source/Runtime/Engine/Public/Engine/OverlapInfo.h, строка 59 · function

```
bool FFastOverlapInfoCompare::operator () (const FOverlapInfo * Info)
```

AST · строки 59–63

```
61 Возвращает MyBaseInfo.OverlapInfo.Component.HasSameIndexAndSerialNumber(Info->OverlapInfo.Component) && MyBaseInfo.GetBodyIndex() == Info->GetBodyIndex()
```

<a id="sym-1369815"></a>

## FScopedMovementUpdate::FScopedMovementUpdate

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 57 · prototype

```
FScopedMovementUpdate::FScopedMovementUpdate(USceneComponent * Component,EScopedUpdate::Type ScopeBehavior=EScopedUpdate::DeferredUpdates,bool bRequireOverlapsEventFlagToQueueOverlaps=true)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326760)

<a id="sym-1369816"></a>

## FScopedMovementUpdate::~FScopedMovementUpdate

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 58 · prototype

```
FScopedMovementUpdate::~FScopedMovementUpdate()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326761)

<a id="sym-1369817"></a>

## FScopedMovementUpdate::GetOuterDeferredScope

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 75 · prototype

```
const FScopedMovementUpdate * FScopedMovementUpdate::GetOuterDeferredScope() const
```

[Разбор связанной реализации](symbols-1370.md#sym-1369846)

Комментарий исходника

```
Get the scope containing this scope. A scope only has an outer scope if they both defer updates.
```

<a id="sym-1369818"></a>

## FScopedMovementUpdate::IsDeferringUpdates

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 78 · prototype

```
bool FScopedMovementUpdate::IsDeferringUpdates() const
```

[Разбор связанной реализации](symbols-1370.md#sym-1369847)

Комментарий исходника

```
Return true if deferring updates, false if updates are applied immediately.
```

<a id="sym-1369819"></a>

## FScopedMovementUpdate::IsGroupUpdate

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 81 · prototype

```
bool FScopedMovementUpdate::IsGroupUpdate() const
```

[Разбор связанной реализации](symbols-1370.md#sym-1369848)

Комментарий исходника

```
Return true if this movement update should be deferred and applied later in the frame as part of a larger group of components.
```

<a id="sym-1369820"></a>

## FScopedMovementUpdate::RevertMove

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 84 · prototype

```
void FScopedMovementUpdate::RevertMove()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326763)

Комментарий исходника

```
Revert movement to the initial location of the Component at the start of the scoped update. Also clears pending overlaps and sets bHasMoved to false.
```

<a id="sym-1369821"></a>

## FScopedMovementUpdate::HasMoved

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 87 · prototype

```
bool FScopedMovementUpdate::HasMoved(EHasMovedTransformOption CheckTransform) const
```

[Разбор связанной реализации](symbols-1370.md#sym-1369849)

Комментарий исходника

```
Returns whether movement has occurred at all during this scope, optionally checking if the transform is different (since changing scale does not go through a move). RevertMove() sets this back to false.
```

<a id="sym-1369822"></a>

## FScopedMovementUpdate::IsTransformDirty

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 90 · prototype

```
bool FScopedMovementUpdate::IsTransformDirty() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326762)

Комментарий исходника

```
Returns true if the Component's transform differs from that at the start of the scoped update.
```

<a id="sym-1369823"></a>

## FScopedMovementUpdate::HasPendingOverlaps

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 93 · prototype

```
bool FScopedMovementUpdate::HasPendingOverlaps() const
```

[Разбор связанной реализации](symbols-1370.md#sym-1369850)

Комментарий исходника

```
Returns true if there are pending overlaps queued in this scope.
```

<a id="sym-1369824"></a>

## FScopedMovementUpdate::RequiresOverlapsEventFlag

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 99 · prototype

```
bool FScopedMovementUpdate::RequiresOverlapsEventFlag() const
```

[Разбор связанной реализации](symbols-1370.md#sym-1369851)

Комментарий исходника

```
Returns true if we require GetGenerateOverlapEvents() on both the moving object and the overlapped object to add them to the pending overlaps list.
These flags will still be required when dispatching calls to UpdateOverlaps(), but this allows some custom processing of queued overlaps that would be otherwise missed along the way.
```

<a id="sym-1369825"></a>

## FScopedMovementUpdate::GetPendingOverlaps

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 102 · prototype

```
const TScopedOverlapInfoArray & FScopedMovementUpdate::GetPendingOverlaps() const
```

Комментарий исходника

```
Returns the pending overlaps within this scope.
```

<a id="sym-1369826"></a>

## FScopedMovementUpdate::GetPendingBlockingHits

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 105 · prototype

```
const TScopedBlockingHitArray & FScopedMovementUpdate::GetPendingBlockingHits() const
```

Комментарий исходника

```
Returns the list of pending blocking hits, which will be used for notifications once the move is committed.
```

<a id="sym-1369827"></a>

## FScopedMovementUpdate::AppendOverlapsAfterMove

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 111 · prototype

```
void FScopedMovementUpdate::AppendOverlapsAfterMove(const TOverlapArrayView & NewPendingOverlaps,bool bSweep,bool bIncludesOverlapsAtEnd)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326764)

Комментарий исходника

```
Add overlaps to the queued overlaps array. This is intended for use only by SceneComponent and its derived classes whenever movement is performed.
```

<a id="sym-1369828"></a>

## FScopedMovementUpdate::KeepCurrentOverlapsAfterRotation

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 114 · prototype

```
void FScopedMovementUpdate::KeepCurrentOverlapsAfterRotation(bool bSweep)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369855)

Комментарий исходника

```
Keep current pending overlaps after a move but make note that there was movement (just a symmetric rotation).
```

<a id="sym-1369829"></a>

## FScopedMovementUpdate::AppendBlockingHitAfterMove

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 117 · prototype

```
void FScopedMovementUpdate::AppendBlockingHitAfterMove(const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369854)

Комментарий исходника

```
Add blocking hit that will get processed once the move is committed. This is intended for use only by SceneComponent and its derived classes.
```

<a id="sym-1369830"></a>

## FScopedMovementUpdate::InvalidateCurrentOverlaps

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 120 · prototype

```
void FScopedMovementUpdate::InvalidateCurrentOverlaps()
```

[Разбор связанной реализации](symbols-1370.md#sym-1369856)

Комментарий исходника

```
Clear overlap state at current location, we don't know what it is.
```

<a id="sym-1369831"></a>

## FScopedMovementUpdate::ForceOverlapUpdate

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 123 · prototype

```
void FScopedMovementUpdate::ForceOverlapUpdate()
```

[Разбор связанной реализации](symbols-1370.md#sym-1369857)

Комментарий исходника

```
Force full overlap update once this scope finishes.
```

<a id="sym-1369832"></a>

## FScopedMovementUpdate::SetHasTeleported

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 126 · prototype

```
void FScopedMovementUpdate::SetHasTeleported(ETeleportType InTeleportType)
```

[Разбор связанной реализации](symbols-1370.md#sym-1369858)

Комментарий исходника

```
Registers that this move is a teleport
```

<a id="sym-1369833"></a>

## FScopedMovementUpdate::GetTeleportType

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 129 · prototype

```
ETeleportType FScopedMovementUpdate::GetTeleportType() const
```

[Разбор связанной реализации](symbols-1370.md#sym-1369859)

Комментарий исходника

```
The type of teleport which this scoped move should use to determine overlaps.
```

<a id="sym-1369834"></a>

## FScopedMovementUpdate::GetHasMoved

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 132 · prototype

```
bool FScopedMovementUpdate::GetHasMoved() const
```

[Разбор связанной реализации](symbols-1370.md#sym-1369860)

Комментарий исходника

```
True if this scoped movement resulted in the component being moved
```

<a id="sym-1369835"></a>

## FScopedMovementUpdate::GetFinalOverlapCandidatesIndex

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 137 · prototype

```
int32 FScopedMovementUpdate::GetFinalOverlapCandidatesIndex() const
```

[Разбор связанной реализации](symbols-1370.md#sym-1369861)

Комментарий исходника

```
If not INDEX_NONE, overlaps at this index and beyond in PendingOverlaps are at the final destination
```

<a id="sym-1369836"></a>

## FScopedMovementUpdate::GetOverlapState

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 140 · prototype

```
EOverlapState FScopedMovementUpdate::GetOverlapState() const
```

[Разбор связанной реализации](symbols-1370.md#sym-1369862)

Комментарий исходника

```
The current overlap state of this scoped move.
```

<a id="sym-1369837"></a>

## FScopedMovementUpdate::GetInitialTransform

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 143 · prototype

```
const FTransform & FScopedMovementUpdate::GetInitialTransform() const
```

[Разбор связанной реализации](symbols-1370.md#sym-1369863)

Комментарий исходника

```
The initial transform when this scoped movement began.
```

<a id="sym-1369838"></a>

## FScopedMovementUpdate::GetOwner

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 146 · prototype

```
USceneComponent * FScopedMovementUpdate::GetOwner() const
```

[Разбор связанной реализации](symbols-1370.md#sym-1369864)

Комментарий исходника

```
The owning scene component this scoped movement is modifying.
```

<a id="sym-1369839"></a>

## FScopedMovementUpdate::GetOverlapsAtEnd

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 150 · prototype

```
TOptional<TOverlapArrayView> FScopedMovementUpdate::GetOverlapsAtEnd(class UPrimitiveComponent & PrimComponent,TInlineOverlapInfoArray & OutEndOverlaps,bool bTransformChanged) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326767)

Комментарий исходника

```
Fills in the list of overlaps at the end location (in EndOverlaps). Returns pointer to the list, or null if it can't be computed.
```

<a id="sym-1369840"></a>

## FScopedMovementUpdate::SetWorldLocationAndRotation

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 152 · prototype

```
bool FScopedMovementUpdate::SetWorldLocationAndRotation(FVector NewLocation,const FQuat & NewQuat,bool bNoPhysics,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326766)

<a id="sym-1369841"></a>

## FScopedMovementUpdate::OnInnerScopeComplete

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 156 · prototype

```
void FScopedMovementUpdate::OnInnerScopeComplete(const FScopedMovementUpdate & InnerScope)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326765)

Комментарий исходника

```
Notify this scope that the given inner scope completed its update (ie is going out of scope). Only occurs for deferred updates.
```

<a id="sym-1369842"></a>

## FScopedMovementUpdate::operator new

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 160 · prototype

```
void * FScopedMovementUpdate::operator new(size_t)
```

Явное объявление · строки 160–160

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1369843"></a>

## FScopedMovementUpdate::operator new[] 

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 161 · prototype

```
void * FScopedMovementUpdate::operator new[] (size_t)
```

Явное объявление · строки 161–161

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1369844"></a>

## FScopedMovementUpdate::operator delete

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 162 · prototype

```
void FScopedMovementUpdate::operator delete(void *)
```

Явное объявление · строки 162–162

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1369845"></a>

## FScopedMovementUpdate::operator delete[] 

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 163 · prototype

```
void FScopedMovementUpdate::operator delete[] (void *)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1369846"></a>

## FScopedMovementUpdate::GetOuterDeferredScope

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 196 · function

```
const FScopedMovementUpdate * FScopedMovementUpdate::GetOuterDeferredScope() const
```

AST · строки 196–199

```
198 Возвращает OuterDeferredScope
```

<a id="sym-1369847"></a>

## FScopedMovementUpdate::IsDeferringUpdates

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 201 · function

```
bool FScopedMovementUpdate::IsDeferringUpdates() const
```

AST · строки 201–204

```
203 Возвращает bDeferUpdates
```

<a id="sym-1369848"></a>

## FScopedMovementUpdate::IsGroupUpdate

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 206 · function

```
bool FScopedMovementUpdate::IsGroupUpdate() const
```

AST · строки 206–209

```
208 Возвращает bIsGroupDeferedUpdate
```

<a id="sym-1369849"></a>

## FScopedMovementUpdate::HasMoved

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 211 · function

```
bool FScopedMovementUpdate::HasMoved(EHasMovedTransformOption CheckTransform) const
```

AST · строки 211–214

```
213 Возвращает bHasMoved || (CheckTransform == EHasMovedTransformOption::eTestTransform && IsTransformDirty())
```

<a id="sym-1369850"></a>

## FScopedMovementUpdate::HasPendingOverlaps

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 216 · function

```
bool FScopedMovementUpdate::HasPendingOverlaps() const
```

AST · строки 216–219

```
218 Возвращает PendingOverlaps.Num() > 0
```

<a id="sym-1369851"></a>

## FScopedMovementUpdate::RequiresOverlapsEventFlag

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 221 · function

```
bool FScopedMovementUpdate::RequiresOverlapsEventFlag() const
```

AST · строки 221–224

```
223 Возвращает bRequireOverlapsEventFlag
```

<a id="sym-1369852"></a>

## FScopedMovementUpdate::GetPendingOverlaps

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 226 · function

```
const FScopedMovementUpdate::TScopedOverlapInfoArray & FScopedMovementUpdate::GetPendingOverlaps() const
```

Границы Ctags · строки 226–229

```
228 Возвращает PendingOverlaps
```

<a id="sym-1369853"></a>

## FScopedMovementUpdate::GetPendingBlockingHits

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 231 · function

```
const FScopedMovementUpdate::TScopedBlockingHitArray & FScopedMovementUpdate::GetPendingBlockingHits() const
```

Границы Ctags · строки 231–234

```
233 Возвращает BlockingHits
```

<a id="sym-1369854"></a>

## FScopedMovementUpdate::AppendBlockingHitAfterMove

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 236 · function

```
void FScopedMovementUpdate::AppendBlockingHitAfterMove(const FHitResult & Hit)
```

Передаёт управление BlockingHits.Add с аргументами Hit. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает BlockingHits.Add(Hit)
```

<a id="sym-1369855"></a>

## FScopedMovementUpdate::KeepCurrentOverlapsAfterRotation

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 241 · function

```
void FScopedMovementUpdate::KeepCurrentOverlapsAfterRotation(bool bSweep)
```

Выполняет присваивание bHasMoved из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 241–245

```
243 Записывает в bHasMoved значение true
```

<a id="sym-1369856"></a>

## FScopedMovementUpdate::InvalidateCurrentOverlaps

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 247 · function

```
void FScopedMovementUpdate::InvalidateCurrentOverlaps()
```

AST · строки 247–252

```
249 Записывает в bHasMoved значение true
250 Записывает в CurrentOverlapState значение EOverlapState::eUnknown
251 Записывает в FinalOverlapCandidatesIndex значение INDEX_NONE
```

<a id="sym-1369857"></a>

## FScopedMovementUpdate::ForceOverlapUpdate

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 254 · function

```
void FScopedMovementUpdate::ForceOverlapUpdate()
```

AST · строки 254–259

```
256 Записывает в bHasMoved значение true
257 Записывает в CurrentOverlapState значение EOverlapState::eForceUpdate
258 Записывает в FinalOverlapCandidatesIndex значение INDEX_NONE
```

<a id="sym-1369858"></a>

## FScopedMovementUpdate::SetHasTeleported

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 261 · function

```
void FScopedMovementUpdate::SetHasTeleported(ETeleportType InTeleportType)
```

AST · строки 261–265

```
264 Записывает в TeleportType значение ((InTeleportType > TeleportType) ? InTeleportType : TeleportType)
```

<a id="sym-1369859"></a>

## FScopedMovementUpdate::GetTeleportType

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 267 · function

```
ETeleportType FScopedMovementUpdate::GetTeleportType() const
```

AST · строки 267–270

```
269 Возвращает TeleportType
```

<a id="sym-1369860"></a>

## FScopedMovementUpdate::GetHasMoved

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 272 · function

```
bool FScopedMovementUpdate::GetHasMoved() const
```

AST · строки 272–275

```
274 Возвращает bHasMoved
```

<a id="sym-1369861"></a>

## FScopedMovementUpdate::GetFinalOverlapCandidatesIndex

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 277 · function

```
int32 FScopedMovementUpdate::GetFinalOverlapCandidatesIndex() const
```

AST · строки 277–280

```
279 Возвращает FinalOverlapCandidatesIndex
```

<a id="sym-1369862"></a>

## FScopedMovementUpdate::GetOverlapState

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 282 · function

```
FScopedMovementUpdate::EOverlapState FScopedMovementUpdate::GetOverlapState() const
```

AST · строки 282–285

```
284 Возвращает CurrentOverlapState
```

<a id="sym-1369863"></a>

## FScopedMovementUpdate::GetInitialTransform

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 287 · function

```
const FTransform & FScopedMovementUpdate::GetInitialTransform() const
```

Границы Ctags · строки 287–290

```
289 Возвращает InitialTransform
```

<a id="sym-1369864"></a>

## FScopedMovementUpdate::GetOwner

Source/Runtime/Engine/Public/Engine/ScopedMovementUpdate.h, строка 292 · function

```
USceneComponent * FScopedMovementUpdate::GetOwner() const
```

AST · строки 292–295

```
294 Возвращает Owner
```

<a id="sym-1369865"></a>

## FEngineAnalytics::GetProvider

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 33 · prototype

```
IAnalyticsProviderET & FEngineAnalytics::GetProvider()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326796)

Комментарий исходника

```
Return the provider instance. Not valid outside of Initialize/Shutdown calls.
Note: must check IsAvailable() first else this code will assert if the provider is not valid.
```

<a id="sym-1369866"></a>

## FEngineAnalytics::GetSummaryManager

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 37 · prototype

```
FAnalyticsSessionSummaryManager & FEngineAnalytics::GetSummaryManager()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326797)

Комментарий исходника

```
This is intended ONLY for use by Epic Games so that plugins can append to the session summary.
```

<a id="sym-1369867"></a>

## FEngineAnalytics::IsAvailable

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 41 · function

```
bool FEngineAnalytics::IsAvailable()
```

Возвращает результат Analytics.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает Analytics.IsValid()
```

<a id="sym-1369868"></a>

## FEngineAnalytics::Initialize

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 44 · prototype

```
void FEngineAnalytics::Initialize()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326798)

Комментарий исходника

```
Called to initialize the singleton.
```

<a id="sym-1369869"></a>

## FEngineAnalytics::Shutdown

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 51 · prototype

```
void FEngineAnalytics::Shutdown(bool bIsEngineShutdown=false)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326799)

Комментарий исходника

```
Called to shut down the singleton
```

<a id="sym-1369870"></a>

## FEngineAnalytics::Tick

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 57 · prototype

```
void FEngineAnalytics::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326800)

<a id="sym-1369871"></a>

## FEngineAnalytics::LowDriveSpaceDetected

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 59 · prototype

```
void FEngineAnalytics::LowDriveSpaceDetected()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326801)

<a id="sym-1369872"></a>

## FEngineAnalytics::CreateAnalyticsUserId

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 61 · prototype

```
FString FEngineAnalytics::CreateAnalyticsUserId(const FString & EpicAccountId)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326802)

<a id="sym-1369873"></a>

## FEngineAnalytics::AppendMachineStats

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 64 · prototype

```
void FEngineAnalytics::AppendMachineStats(TArray<FAnalyticsEventAttribute> & EventAttributes)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326803)

<a id="sym-1369874"></a>

## FEngineAnalytics::SendMachineInfoForAccount

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 65 · prototype

```
void FEngineAnalytics::SendMachineInfoForAccount(const FString & EpicAccountId)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326804)

<a id="sym-1369875"></a>

## FEngineAnalytics::OnEpicAccountIdChanged

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 66 · prototype

```
void FEngineAnalytics::OnEpicAccountIdChanged(const FString & EpicAccountId)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326805)

<a id="sym-1369876"></a>

## UE::Analytics::Private::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 75 · prototype

```
UE::Analytics::Private::DECLARE_DELEGATE_OneParam(FOnEpicAccountIdChanged,const FString &)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEpicAccountIdChanged,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1369877"></a>

## UE::Analytics::Private::IEngineAnalyticsConfigOverride::~IEngineAnalyticsConfigOverride

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 85 · prototype

```
UE::Analytics::Private::IEngineAnalyticsConfigOverride::~IEngineAnalyticsConfigOverride()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1369878"></a>

## UE::Analytics::Private::IEngineAnalyticsConfigOverride::ApplyConfiguration

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 86 · prototype

```
void UE::Analytics::Private::IEngineAnalyticsConfigOverride::ApplyConfiguration(FAnalyticsET::Config & Config)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369879"></a>

## UE::Analytics::Private::IEngineAnalyticsConfigOverride::OnInitialized

Source/Runtime/Engine/Public/EngineAnalytics.h, строка 87 · prototype

```
void UE::Analytics::Private::IEngineAnalyticsConfigOverride::OnInitialized(IAnalyticsProviderET & provider,const FOnEpicAccountIdChanged & OnEpicAccountIdChanged)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1369880"></a>

## FEngineFontServices::Create

Source/Runtime/Engine/Public/EngineFontServices.h, строка 18 · prototype

```
void FEngineFontServices::Create()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359587)

Комментарий исходника

```
Create the singular instance of this class - must be called from the game thread
```

<a id="sym-1369881"></a>

## FEngineFontServices::Destroy

Source/Runtime/Engine/Public/EngineFontServices.h, строка 21 · prototype

```
void FEngineFontServices::Destroy()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359588)

Комментарий исходника

```
Destroy the singular instance of this class - must be called from the game thread
```

<a id="sym-1369882"></a>

## FEngineFontServices::IsInitialized

Source/Runtime/Engine/Public/EngineFontServices.h, строка 24 · prototype

```
bool FEngineFontServices::IsInitialized()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359589)

Комментарий исходника

```
Check to see if the singular instance of this class is currently initialized and ready
```

<a id="sym-1369883"></a>

## FEngineFontServices::Get

Source/Runtime/Engine/Public/EngineFontServices.h, строка 27 · prototype

```
FEngineFontServices & FEngineFontServices::Get()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359590)

Комментарий исходника

```
Get the singular instance of this class
```

<a id="sym-1369884"></a>

## FEngineFontServices::GetFontCache

Source/Runtime/Engine/Public/EngineFontServices.h, строка 30 · prototype

```
TSharedPtr<FSlateFontCache> FEngineFontServices::GetFontCache()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359591)

Комментарий исходника

```
Get the font cache to use for the current thread
```

<a id="sym-1369885"></a>

## FEngineFontServices::GetFontMeasure

Source/Runtime/Engine/Public/EngineFontServices.h, строка 33 · prototype

```
TSharedPtr<FSlateFontMeasure> FEngineFontServices::GetFontMeasure()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359592)

Комментарий исходника

```
Get the font measure to use for the current thread
```

<a id="sym-1369886"></a>

## FEngineFontServices::UpdateCache

Source/Runtime/Engine/Public/EngineFontServices.h, строка 36 · prototype

```
void FEngineFontServices::UpdateCache()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359593)

Комментарий исходника

```
Update the cache for the current thread
```

<a id="sym-1369887"></a>

## FEngineFontServices::OnReleaseResources

Source/Runtime/Engine/Public/EngineFontServices.h, строка 39 · prototype

```
FOnReleaseFontResources & FEngineFontServices::OnReleaseResources()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359594)

Комментарий исходника

```
Delegate called after releasing the rendering resources used by this font service
```

<a id="sym-1369888"></a>

## FEngineFontServices::FEngineFontServices

Source/Runtime/Engine/Public/EngineFontServices.h, строка 43 · prototype

```
FEngineFontServices::FEngineFontServices()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359585)

Комментарий исходника

```
Constructor - must be called from the game thread
```

<a id="sym-1369889"></a>

## FEngineFontServices::~FEngineFontServices

Source/Runtime/Engine/Public/EngineFontServices.h, строка 46 · prototype

```
FEngineFontServices::~FEngineFontServices()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359586)

Комментарий исходника

```
Destructor - must be called from the game thread
```

<a id="sym-1369890"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPath,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369891"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogController,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369892"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPhysics,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369893"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBlueprint,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369894"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBlueprintUserMessages,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369895"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimation,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369896"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRootMotion,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369897"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLevel,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369898"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletalMesh,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369899"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStaticMesh,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369900"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369901"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetLifecycle,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369902"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetSubObject,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369903"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRep,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369904"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetPlayerMovement,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369905"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetTraffic,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369906"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 27 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRepTraffic,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369907"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetDormancy,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369908"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletalControl,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369909"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 30 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSubtitle,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369910"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 31 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTexture,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369911"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 32 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureUpload,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369912"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 33 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPlayerManagement,Error,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369913"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 34 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSecurity,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369914"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 35 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEngineSessionManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369915"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/EngineLogs.h, строка 36 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogViewport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1369916"></a>

## FEngineModule::StartupModule

Source/Runtime/Engine/Public/EngineModule.h, строка 18 · prototype

```
void FEngineModule::StartupModule()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358524)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-1369917"></a>

## FEngineModule::ShutdownModule

Source/Runtime/Engine/Public/EngineModule.h, строка 19 · prototype

```
void FEngineModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358532)

<a id="sym-1369918"></a>

## GetRendererModule

Source/Runtime/Engine/Public/EngineModule.h, строка 23 · prototype

```
IRendererModule & GetRendererModule()
```

Комментарий исходника

```
Accessor that gets the renderer module and caches the result.
```

<a id="sym-1369919"></a>

## FEngineService::FEngineService

Source/Runtime/Engine/Public/EngineService.h, строка 24 · prototype

```
FEngineService::FEngineService()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1369920"></a>

## FEngineService::SendNotification

Source/Runtime/Engine/Public/EngineService.h, строка 34 · prototype

```
void FEngineService::SendNotification(const TCHAR * NotificationText,const FMessageAddress & Recipient)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326817)

Комментарий исходника

```
Sends a notification to the specified recipient.

@param NotificationText The notification text.
@param Recipient The recipient's message address.
```

<a id="sym-1369921"></a>

## FEngineService::SendPong

Source/Runtime/Engine/Public/EngineService.h, строка 41 · prototype

```
void FEngineService::SendPong(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326818)

Комментарий исходника

```
Publishes a ping response.

@param Context The message context of the received Ping message.
```

<a id="sym-1369922"></a>

## FEngineService::HandleAuthGrantMessage

Source/Runtime/Engine/Public/EngineService.h, строка 46 · prototype

```
void FEngineService::HandleAuthGrantMessage(const FEngineServiceAuthGrant & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326819)

Комментарий исходника

```
Handles FEngineServiceAuthGrant messages.
```

<a id="sym-1369923"></a>

## FEngineService::HandleAuthDenyMessage

Source/Runtime/Engine/Public/EngineService.h, строка 49 · prototype

```
void FEngineService::HandleAuthDenyMessage(const FEngineServiceAuthDeny & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326820)

Комментарий исходника

```
Handles FEngineServiceAuthGrant messages.
```

<a id="sym-1369924"></a>

## FEngineService::HandleExecuteCommandMessage

Source/Runtime/Engine/Public/EngineService.h, строка 52 · prototype

```
void FEngineService::HandleExecuteCommandMessage(const FEngineServiceExecuteCommand & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326821)

Комментарий исходника

```
Handles FEngineServiceExecuteCommand messages.
```

<a id="sym-1369925"></a>

## FEngineService::HandlePingMessage

Source/Runtime/Engine/Public/EngineService.h, строка 55 · prototype

```
void FEngineService::HandlePingMessage(const FEngineServicePing & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326822)

Комментарий исходника

```
Handles FEngineServicePing messages.
```

<a id="sym-1369926"></a>

## FEngineService::HandleTerminateMessage

Source/Runtime/Engine/Public/EngineService.h, строка 58 · prototype

```
void FEngineService::HandleTerminateMessage(const FEngineServiceTerminate & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326823)

Комментарий исходника

```
Handles FEngineServiceTerminate messages.
```

<a id="sym-1369927"></a>

## HActor::DECLARE_HIT_PROXY

Source/Runtime/Engine/Public/EngineUtils.h, строка 40 · prototype

```
HActor::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1369928"></a>

## HActor::HActor

Source/Runtime/Engine/Public/EngineUtils.h, строка 46 · function

```
HActor::HActor(AActor * InActor,const UPrimitiveComponent * InPrimComponent)
```

AST · строки 46–51

```
47 Инициализирует — : Actor( InActor ) , PrimComponent( InPrimComponent ) , SectionIndex( -1 ) , MaterialIndex( -1 )
51 Пустое тело функции.
```

<a id="sym-1369929"></a>

## HActor::HActor

Source/Runtime/Engine/Public/EngineUtils.h, строка 53 · function

```
HActor::HActor(AActor * InActor,const UPrimitiveComponent * InPrimComponent,int32 InSectionIndex,int32 InMaterialIndex)
```

AST · строки 53–58

```
54 Инициализирует — : Actor( InActor ) , PrimComponent( InPrimComponent ) , SectionIndex(InSectionIndex) , MaterialIndex( InMaterialIndex )
58 Пустое тело функции.
```

<a id="sym-1369930"></a>

## HActor::HActor

Source/Runtime/Engine/Public/EngineUtils.h, строка 60 · function

```
HActor::HActor(AActor * InActor,const UPrimitiveComponent * InPrimComponent,EHitProxyPriority InPriority)
```

AST · строки 60–66

```
61 Инициализирует — : HHitProxy( InPriority ) , Actor( InActor ) , PrimComponent( InPrimComponent ) , SectionIndex( -1 ) , MaterialIndex( -1 )
66 Пустое тело функции.
```

<a id="sym-1369931"></a>

## HActor::HActor

Source/Runtime/Engine/Public/EngineUtils.h, строка 68 · function

```
HActor::HActor(AActor * InActor,const UPrimitiveComponent * InPrimComponent,EHitProxyPriority InPriority,int32 InSectionIndex,int32 InMaterialIndex)
```

AST · строки 68–74

```
69 Инициализирует — : HHitProxy(InPriority) , Actor(InActor) , PrimComponent(InPrimComponent) , SectionIndex(InSectionIndex) , MaterialIndex(InMaterialIndex)
74 Пустое тело функции.
```

<a id="sym-1369932"></a>

## HActor::AddReferencedObjects

Source/Runtime/Engine/Public/EngineUtils.h, строка 76 · prototype

```
void HActor::AddReferencedObjects(FReferenceCollector & Collector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1369933"></a>

## HActor::GetMouseCursor

Source/Runtime/Engine/Public/EngineUtils.h, строка 77 · prototype

```
EMouseCursor::Type HActor::GetMouseCursor()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326848)

<a id="sym-1369934"></a>

## HActor::GetElementHandle

Source/Runtime/Engine/Public/EngineUtils.h, строка 78 · prototype

```
FTypedElementHandle HActor::GetElementHandle() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326849)

<a id="sym-1369935"></a>

## HActor::AlwaysAllowsTranslucentPrimitives

Source/Runtime/Engine/Public/EngineUtils.h, строка 79 · prototype

```
bool HActor::AlwaysAllowsTranslucentPrimitives() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326850)

<a id="sym-1369936"></a>

## HBSPBrushVert::DECLARE_HIT_PROXY

Source/Runtime/Engine/Public/EngineUtils.h, строка 88 · prototype

```
HBSPBrushVert::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1369937"></a>

## HBSPBrushVert::HBSPBrushVert

Source/Runtime/Engine/Public/EngineUtils.h, строка 91 · function

```
HBSPBrushVert::HBSPBrushVert(ABrush * InBrush,FVector3f * InVertex)
```

AST · строки 91–95

```
91 Инициализирует — : HHitProxy(HPP_UI), Brush(InBrush), Vertex(InVertex)
95 Пустое тело функции.
```

<a id="sym-1369938"></a>

## HBSPBrushVert::AddReferencedObjects

Source/Runtime/Engine/Public/EngineUtils.h, строка 96 · function

```
void HBSPBrushVert::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 96–102

```
97 Пустое тело функции.
```

<a id="sym-1369939"></a>

## HStaticMeshVert::DECLARE_HIT_PROXY

Source/Runtime/Engine/Public/EngineUtils.h, строка 111 · prototype

```
HStaticMeshVert::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1369940"></a>

## HStaticMeshVert::HStaticMeshVert

Source/Runtime/Engine/Public/EngineUtils.h, строка 114 · function

```
HStaticMeshVert::HStaticMeshVert(AActor * InActor,FVector InVertex)
```

AST · строки 114–118

```
114 Инициализирует — : HHitProxy(HPP_UI), Actor(InActor), Vertex(InVertex)
118 Пустое тело функции.
```

<a id="sym-1369941"></a>

## HStaticMeshVert::AddReferencedObjects

Source/Runtime/Engine/Public/EngineUtils.h, строка 119 · function

```
void HStaticMeshVert::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  Actor . Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает Collector.AddReferencedObject( Actor )
```

<a id="sym-1369942"></a>

## HTranslucentActor::HTranslucentActor

Source/Runtime/Engine/Public/EngineUtils.h, строка 129 · function

```
DECLARE_HIT_PROXY () HTranslucentActor::HTranslucentActor(AActor * InActor,const UPrimitiveComponent * InPrimComponent)
```

AST · строки 129–131

```
130 Инициализирует — : HActor( InActor, InPrimComponent )
131 Пустое тело функции.
```

<a id="sym-1369943"></a>

## HTranslucentActor::HTranslucentActor

Source/Runtime/Engine/Public/EngineUtils.h, строка 133 · function

```
HTranslucentActor::HTranslucentActor(AActor * InActor,const UPrimitiveComponent * InPrimComponent,EHitProxyPriority InPriority)
```

AST · строки 133–135

```
134 Инициализирует — : HActor(InActor, InPrimComponent, InPriority)
135 Пустое тело функции.
```

<a id="sym-1369944"></a>

## HTranslucentActor::GetMouseCursor

Source/Runtime/Engine/Public/EngineUtils.h, строка 137 · prototype

```
EMouseCursor::Type HTranslucentActor::GetMouseCursor()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326851)

<a id="sym-1369945"></a>

## HTranslucentActor::AlwaysAllowsTranslucentPrimitives

Source/Runtime/Engine/Public/EngineUtils.h, строка 138 · prototype

```
bool HTranslucentActor::AlwaysAllowsTranslucentPrimitives() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326852)

<a id="sym-1369946"></a>

## FActorIteratorState::FActorIteratorState

Source/Runtime/Engine/Public/EngineUtils.h, строка 176 · function

```
FActorIteratorState::FActorIteratorState(const UWorld * InWorld,const TSubclassOf<AActor> InClass)
```

AST · строки 176–263

```
176 Инициализирует — : CurrentWorld( InWorld ), Index( -1 ), ReachedEnd( false ), ConsideredCount( 0 ), CurrentActor(nullptr), DesiredClass(InClass)
184 Вызывает check(IsInGameThread())
185 Вызывает check(CurrentWorld)
187 Ветка препроцессора — #if WITH_EDITOR
188   Объявляет — TArray<AActor*> LocalActorsOfClass;
189   Если (InClass != AActor::StaticClass())
191     Вызывает GetObjectsOfClass(InClass, reinterpret_cast<TArray<UObject*>&>(LocalActorsOfClass), true, RF_ClassDefaultObject, EInternalObjectFlags::Garbage)
192     Если (LocalActorsOfClass.IsEmpty())
194       Завершает вызов без значения
205   Объявляет — int32 MaxActors = InWorld->PersistentLevel ? InWorld->PersistentLevel->Actors.Num() : 0;
206   Перебор — for (ULevel* Level : InWorld->GetLevels())
208     Если (Level && Level != InWorld->PersistentLevel)
210       Обновляет MaxActors операцией += с Level->Actors.Num()
213   Объявляет — TArray<AActor*> LocalWorldActors;
214   Вызывает LocalWorldActors.Reserve(MaxActors)
218   Если (InWorld->PersistentLevel)
220     Вызывает LocalWorldActors.Append(InWorld->PersistentLevel->Actors)
224   Перебор — for (ULevel* Level : InWorld->GetLevels())
226     Если (Level && Level != InWorld->PersistentLevel)
228       Вызывает LocalWorldActors.Append(Level->Actors)
232   Если (InClass != AActor::StaticClass())
238     Вызывает ActorArray.Reserve(LocalActorsOfClass.Num())
240     Объявляет — const bool bLookUpInActorsOfClass = LocalActorsOfClass.Num() < LocalWorldActors.Num();
241     Объявляет — TSet<AActor*> LookUpSet(bLookUpInActorsOfClass ? LocalActorsOfClass : LocalWorldActors);
242     Объявляет — TArray<AActor*>& ArrayToIterate = bLookUpInActorsOfClass ? LocalWorldActors : LocalActorsOfClass;
243     Перебор — for (AActor* Actor : ArrayToIterate)
245       Если (LookUpSet.Contains(Actor))
247         Вызывает ActorArray.Add(Actor)
251   Иначе
254     Вызывает Swap(LocalWorldActors, ActorArray)
256   Ветка препроцессора — #else // WITH_EDITOR
257     Объявляет — constexpr EObjectFlags ExcludeFlags = RF_ClassDefaultObject;
258     Вызывает GetObjectsOfClass(InClass, reinterpret_cast<TArray<UObject*>&>(ActorArray), true, ExcludeFlags, EInternalObjectFlags::Garbage)
261 Объявляет — const auto ActorSpawnedDelegate = FOnActorSpawned::FDelegate::CreateRaw(this, &FActorIteratorState::OnActorSpawned);
262 Записывает в ActorSpawnedDelegateHandle значение CurrentWorld->AddOnActorSpawnedHandler(ActorSpawnedDelegate)
```

<a id="sym-1369947"></a>

## FActorIteratorState::~FActorIteratorState

Source/Runtime/Engine/Public/EngineUtils.h, строка 265 · function

```
FActorIteratorState::~FActorIteratorState()
```

Передаёт управление CurrentWorld->RemoveOnActorSpawnedHandler с аргументами ActorSpawnedDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает CurrentWorld->RemoveOnActorSpawnedHandler(ActorSpawnedDelegateHandle)
```

<a id="sym-1369948"></a>

## FActorIteratorState::GetActorChecked

Source/Runtime/Engine/Public/EngineUtils.h, строка 275 · function

```
AActor * FActorIteratorState::GetActorChecked() const
```

AST · строки 275–280

```
277 Вызывает check(CurrentActor)
278 Вызывает checkf(!CurrentActor->IsUnreachable(), TEXT("%s"), *CurrentActor->GetFullName())
279 Возвращает CurrentActor
```

<a id="sym-1369949"></a>

## FActorIteratorState::OnActorSpawned

Source/Runtime/Engine/Public/EngineUtils.h, строка 283 · function

```
void FActorIteratorState::OnActorSpawned(AActor * InActor)
```

AST с фрагментами · строки 283–295

```
285 Если (InActor->IsA(DesiredClass))
287   Ветка препроцессора — #if WITH_EDITOR
289     Если (ULevel* ActorLevel = InActor->GetLevel(); ActorLevel && (ActorLevel->GetWorld() == CurrentWorld))
289       Операция — 
292   Вызывает SpawnedActorArray.AddUnique(InActor)
```

<a id="sym-1369950"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/EngineUtils.h, строка 312 · prototype

```
ENUM_CLASS_FLAGS(EActorIteratorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1369951"></a>

## TActorIteratorBase::operator ++

Source/Runtime/Engine/Public/EngineUtils.h, строка 324 · function

```
void TActorIteratorBase::operator ++()
```

AST с фрагментами · строки 324–367

```
327 Объявляет — AActor* LocalCurrentActor = nullptr;
328 Объявляет — int32 LocalIndex = State->Index;
329 Объявляет — TArray<AActor*>& LocalActorArray = State->ActorArray;
330 Объявляет — TArray<AActor*>& LocalSpawnedActorArray = State->SpawnedActorArray;
331 Объявляет — const UWorld* LocalCurrentWorld = State->CurrentWorld;
333 Объявляет — const int32 LocalActorArrayNum = LocalActorArray.Num();
334 Цикл с условием — while(++LocalIndex < (LocalActorArrayNum + LocalSpawnedActorArray.Num()))
336   Если (LocalIndex < LocalActorArrayNum)
338     Записывает в LocalCurrentActor значение LocalActorArray[LocalIndex]
340   Иначе
342     Записывает в LocalCurrentActor значение LocalSpawnedActorArray[LocalIndex - LocalActorArrayNum]
344   Операция — State->ConsideredCount++
346   Объявляет — ULevel* ActorLevel = LocalCurrentActor ? LocalCurrentActor->GetLevel() : nullptr;
347   Если ( ActorLevel && static_cast<const Derived*>(this)->IsActorSuitable(LocalCurrentActor) && static_cast<const Derived*>(this)->CanIterateLevel(ActorLevel) #if !WITH_EDITOR // No need to perform the world test if ActorArray has already been pre-filtered, which is the case in editor : && (ActorLevel->GetWorld() == LocalCurrentWorld) #endif // !WITH_EDITOR )
357     Если (ActorLevel == LocalCurrentWorld->PersistentLevel || !LocalCurrentActor->IsA(AWorldSettings::StaticClass()))
359       Записывает в State->CurrentActor значение LocalCurrentActor
360       Записывает в State->Index значение LocalIndex
361       Завершает вызов без значения
365 Записывает в State->CurrentActor значение nullptr
366 Записывает в State->ReachedEnd значение true
```

<a id="sym-1369952"></a>

## TActorIteratorBase::operator *

Source/Runtime/Engine/Public/EngineUtils.h, строка 374 · function

```
AActor * TActorIteratorBase::operator *() const
```

Возвращает результат State->GetActorChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает State->GetActorChecked()
```

<a id="sym-1369953"></a>

## TActorIteratorBase::operator ->

Source/Runtime/Engine/Public/EngineUtils.h, строка 384 · function

```
AActor * TActorIteratorBase::operator ->() const
```

Возвращает результат State->GetActorChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает State->GetActorChecked()
```

<a id="sym-1369954"></a>

## TActorIteratorBase::operator bool

Source/Runtime/Engine/Public/EngineUtils.h, строка 394 · function

```
TActorIteratorBase::operator bool() const
```

Возвращает результат применения оператора ! к State->ReachedEnd.

Границы Ctags · строки 394–397

```
396 Возвращает !State->ReachedEnd
```

<a id="sym-1369955"></a>

## TActorIteratorBase::ClearCurrent

Source/Runtime/Engine/Public/EngineUtils.h, строка 402 · function

```
void TActorIteratorBase::ClearCurrent()
```

AST · строки 402–406

```
404 Вызывает check(!State->ReachedEnd)
405 Вызывает State->CurrentWorld->RemoveActor(State->CurrentActor, true)
```

<a id="sym-1369956"></a>

## TActorIteratorBase::GetProgressNumerator

Source/Runtime/Engine/Public/EngineUtils.h, строка 414 · function

```
int32 TActorIteratorBase::GetProgressNumerator() const
```

AST · строки 414–417

```
416 Возвращает State->ConsideredCount
```

<a id="sym-1369957"></a>

## TActorIteratorBase::TActorIteratorBase

Source/Runtime/Engine/Public/EngineUtils.h, строка 423 · function

```
TActorIteratorBase::TActorIteratorBase(EActorIteratorType)
```

AST · строки 423–426

```
424 Инициализирует — : Flags(EActorIteratorFlags::AllActors)
425 Пустое тело функции.
```

<a id="sym-1369958"></a>

## TActorIteratorBase::TActorIteratorBase

Source/Runtime/Engine/Public/EngineUtils.h, строка 428 · function

```
TActorIteratorBase::TActorIteratorBase(const UWorld * InWorld,TSubclassOf<AActor> InClass,const EActorIteratorFlags InFlags)
```

AST · строки 428–432

```
429 Инициализирует — : Flags(InFlags)
431 Вызывает State.Emplace(InWorld, InClass)
```

<a id="sym-1369959"></a>

## TActorIteratorBase::IsActorSuitable

Source/Runtime/Engine/Public/EngineUtils.h, строка 441 · function

```
bool TActorIteratorBase::IsActorSuitable(const AActor * Actor) const
```

AST · строки 441–454

```
443 Если (EnumHasAnyFlags(Flags, EActorIteratorFlags::SkipPendingKill) && !IsValid(Actor))
445   Возвращает false
448 Если (EnumHasAnyFlags(Flags, EActorIteratorFlags::OnlySelectedActors) && !Actor->IsSelected())
450   Возвращает false
453 Возвращает true
```

<a id="sym-1369960"></a>

## TActorIteratorBase::CanIterateLevel

Source/Runtime/Engine/Public/EngineUtils.h, строка 463 · function

```
bool TActorIteratorBase::CanIterateLevel(const ULevel * Level) const
```

AST · строки 463–484

```
465 Если (EnumHasAnyFlags(Flags, EActorIteratorFlags::OnlyActiveLevels))
467   Объявляет — const bool bIsLevelVisibleOrAssociating = (Level->bIsVisible && !Level->bIsBeingRemoved) || Level->bIsAssociatingLevel || Level->bIsDisassociatingLevel;
470   Объявляет — const FLevelCollection* const ActorLevelCollection = Level->GetCachedLevelCollection();
471   Объявляет — const FLevelCollection* const ActiveLevelCollection = Level->OwningWorld ? Level->OwningWorld->GetActiveLevelCollection() : nullptr;
475   Объявляет — const bool bIsCurrentLevelCollectionTicking = !ActiveLevelCollection || (ActorLevelCollection == ActiveLevelCollection);
477   Объявляет — const bool bIsLevelCollectionNullOrStatic = !ActorLevelCollection || ActorLevelCollection->GetType() == ELevelCollectionType::StaticLevels;
478   Объявляет — const bool bShouldIterateLevelCollection = bIsCurrentLevelCollectionTicking || bIsLevelCollectionNullOrStatic;
480   Возвращает bIsLevelVisibleOrAssociating && bShouldIterateLevelCollection
483 Возвращает true
```

<a id="sym-1369961"></a>

## operator ==

Source/Runtime/Engine/Public/EngineUtils.h, строка 490 · function

```
bool operator ==(const TActorIteratorBase & Lhs,const TActorIteratorBase & Rhs)
```

AST · строки 490–490

```
490 Вызывает check(!Rhs.State)
490 Возвращает !Lhs
```

<a id="sym-1369962"></a>

## operator !=

Source/Runtime/Engine/Public/EngineUtils.h, строка 491 · function

```
bool operator !=(const TActorIteratorBase & Lhs,const TActorIteratorBase & Rhs)
```

AST · строки 491–491

```
491 Вызывает check(!Rhs.State)
491 Возвращает !!Lhs
```

<a id="sym-1369963"></a>

## FActorIterator::FActorIterator

Source/Runtime/Engine/Public/EngineUtils.h, строка 510 · function

```
FActorIterator::FActorIterator(const UWorld * InWorld,const EActorIteratorFlags InFlags=EActorIteratorFlags::OnlyActiveLevels|EActorIteratorFlags::SkipPendingKill)
```

AST · строки 510–514

```
511 Инициализирует — : Super(InWorld, AActor::StaticClass(), InFlags)
513 Операция — ++(*this)
```

<a id="sym-1369964"></a>

## FActorIterator::FActorIterator

Source/Runtime/Engine/Public/EngineUtils.h, строка 523 · function

```
FActorIterator::FActorIterator(const UWorld * InWorld,const TSubclassOf<AActor> InClass,const EActorIteratorFlags InFlags=EActorIteratorFlags::OnlyActiveLevels|EActorIteratorFlags::SkipPendingKill)
```

AST · строки 523–527

```
524 Инициализирует — : Super(InWorld, InClass, InFlags)
526 Операция — ++(*this)
```

<a id="sym-1369965"></a>

## FActorIterator::FActorIterator

Source/Runtime/Engine/Public/EngineUtils.h, строка 532 · function

```
FActorIterator::FActorIterator(EActorIteratorType)
```

AST · строки 532–535

```
533 Инициализирует — : Super(EActorIteratorType::End)
534 Пустое тело функции.
```

<a id="sym-1369966"></a>

## FActorRange::FActorRange

Source/Runtime/Engine/Public/EngineUtils.h, строка 551 · function

```
FActorRange::FActorRange(const UWorld * InWorld,const EActorIteratorFlags InFlags=EActorIteratorFlags::OnlyActiveLevels|EActorIteratorFlags::SkipPendingKill)
```

AST · строки 551–555

```
552 Инициализирует — : Flags(InFlags) , World(InWorld)
554 Пустое тело функции.
```

<a id="sym-1369967"></a>

## begin

Source/Runtime/Engine/Public/EngineUtils.h, строка 561 · function

```
FActorIterator begin(const FActorRange & Range)
```

Возвращает результат FActorIterator с аргументами Range.World, Range.Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–561

```
561 Возвращает FActorIterator(Range.World, Range.Flags)
```

<a id="sym-1369968"></a>

## end

Source/Runtime/Engine/Public/EngineUtils.h, строка 562 · function

```
FActorIterator end(const FActorRange & Range)
```

Возвращает результат FActorIterator с аргументами EActorIteratorType::End. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 562–562

```
562 Возвращает FActorIterator(EActorIteratorType::End)
```

<a id="sym-1369969"></a>

## TActorIterator::TActorIterator

Source/Runtime/Engine/Public/EngineUtils.h, строка 582 · function

```
TActorIterator::TActorIterator(const UWorld * InWorld,TSubclassOf<ActorType> InClass=ActorType::StaticClass (),EActorIteratorFlags InFlags=EActorIteratorFlags::OnlyActiveLevels|EActorIteratorFlags::SkipPendingKill)
```

AST · строки 582–586

```
583 Инициализирует — : Super(InWorld, InClass, InFlags)
585 Операция — ++(*this)
```

<a id="sym-1369970"></a>

## TActorIterator::TActorIterator

Source/Runtime/Engine/Public/EngineUtils.h, строка 591 · function

```
TActorIterator::TActorIterator(EActorIteratorType)
```

AST · строки 591–594

```
592 Инициализирует — : Super(EActorIteratorType::End)
593 Пустое тело функции.
```

<a id="sym-1369971"></a>

## TActorIterator::operator *

Source/Runtime/Engine/Public/EngineUtils.h, строка 601 · function

```
ActorType * TActorIterator::operator *() const
```

AST · строки 601–604

```
603 Возвращает CastChecked<ActorType>(**static_cast<const Super*>(this))
```

<a id="sym-1369972"></a>

## TActorIterator::operator ->

Source/Runtime/Engine/Public/EngineUtils.h, строка 611 · function

```
ActorType * TActorIterator::operator ->() const
```

AST · строки 611–614

```
613 Возвращает **this
```

<a id="sym-1369973"></a>

## TActorRange::TActorRange

Source/Runtime/Engine/Public/EngineUtils.h, строка 631 · function

```
TActorRange::TActorRange(const UWorld * InWorld,TSubclassOf<ActorType> InClass=ActorType::StaticClass (),const EActorIteratorFlags InFlags=EActorIteratorFlags::OnlyActiveLevels|EActorIteratorFlags::SkipPendingKill)
```

AST · строки 631–636

```
632 Инициализирует — : Flags(InFlags) , World(InWorld) , Class(InClass)
635 Пустое тело функции.
```

<a id="sym-1369974"></a>

## begin

Source/Runtime/Engine/Public/EngineUtils.h, строка 643 · function

```
TActorIterator<ActorType> begin(const TActorRange & Range)
```

AST · строки 643–643

```
643 Возвращает TActorIterator<ActorType>(Range.World, Range.Class, Range.Flags)
```

<a id="sym-1369975"></a>

## end

Source/Runtime/Engine/Public/EngineUtils.h, строка 644 · function

```
TActorIterator<ActorType> end(const TActorRange & Range)
```

AST · строки 644–644

```
644 Возвращает TActorIterator<ActorType>(EActorIteratorType::End)
```

<a id="sym-1369976"></a>

## FSelectedActorIterator::FSelectedActorIterator

Source/Runtime/Engine/Public/EngineUtils.h, строка 661 · function

```
FSelectedActorIterator::FSelectedActorIterator(const UWorld * InWorld)
```

AST · строки 661–665

```
662 Инициализирует — : Super(InWorld, AActor::StaticClass(), EActorIteratorFlags::SkipPendingKill | EActorIteratorFlags::OnlySelectedActors)
664 Операция — ++(*this)
```

<a id="sym-1369977"></a>

## FSelectedActorIterator::FSelectedActorIterator

Source/Runtime/Engine/Public/EngineUtils.h, строка 673 · function

```
FSelectedActorIterator::FSelectedActorIterator(const UWorld * InWorld,const TSubclassOf<AActor> InClass)
```

AST · строки 673–677

```
674 Инициализирует — : Super(InWorld, InClass, EActorIteratorFlags::SkipPendingKill | EActorIteratorFlags::OnlySelectedActors)
676 Операция — ++(*this)
```

<a id="sym-1369978"></a>

## FSelectedActorIterator::FSelectedActorIterator

Source/Runtime/Engine/Public/EngineUtils.h, строка 682 · function

```
FSelectedActorIterator::FSelectedActorIterator(EActorIteratorType)
```

AST · строки 682–685

```
683 Инициализирует — : Super(EActorIteratorType::End)
684 Пустое тело функции.
```

<a id="sym-1369979"></a>

## FSelectedActorRange::FSelectedActorRange

Source/Runtime/Engine/Public/EngineUtils.h, строка 699 · function

```
FSelectedActorRange::FSelectedActorRange(const UWorld * InWorld)
```

AST · строки 699–702

```
700 Инициализирует — : World(InWorld)
701 Пустое тело функции.
```

<a id="sym-1369980"></a>

## begin

Source/Runtime/Engine/Public/EngineUtils.h, строка 707 · function

```
FSelectedActorIterator begin(const FSelectedActorRange & Range)
```

Возвращает результат FSelectedActorIterator с аргументами Range.World. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–707

```
707 Возвращает FSelectedActorIterator(Range.World)
```

<a id="sym-1369981"></a>

## end

Source/Runtime/Engine/Public/EngineUtils.h, строка 708 · function

```
FSelectedActorIterator end(const FSelectedActorRange & Range)
```

Возвращает результат FSelectedActorIterator с аргументами EActorIteratorType::End. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 708–708

```
708 Возвращает FSelectedActorIterator(EActorIteratorType::End)
```

<a id="sym-1369982"></a>

## FConsoleOutputDevice::FConsoleOutputDevice

Source/Runtime/Engine/Public/EngineUtils.h, строка 723 · function

```
FConsoleOutputDevice::FConsoleOutputDevice(class UConsole * InConsole)
```

AST · строки 723–726

```
723 Инициализирует — : Super(TEXT("")), Console(InConsole)
726 Пустое тело функции.
```

<a id="sym-1369983"></a>

## FConsoleOutputDevice::Serialize

Source/Runtime/Engine/Public/EngineUtils.h, строка 728 · prototype

```
void FConsoleOutputDevice::Serialize(const TCHAR * Text,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326865)

<a id="sym-1369984"></a>

## DrawStatsHUD

Source/Runtime/Engine/Public/EngineUtils.h, строка 748 · prototype

```
void DrawStatsHUD(UWorld * InWorld,FViewport * Viewport,FCanvas * Canvas,UCanvas * CanvasObject,TArray<struct FDebugDisplayProperty> & DebugProperties,const FVector & ViewLocation,const FRotator & ViewRotation)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358952)

Комментарий исходника

```
Renders stats

@param InWorld			The World to render stats
@param Viewport			The viewport to render to
@param Canvas			Canvas object to use for rendering
@param CanvasObject		Optional canvas object for visualizing properties
@param DebugProperties	List of properties to visualize (in/out)
@param ViewLocation		Location of camera
@param ViewRotation		Rotation of camera
```

<a id="sym-1369985"></a>

## FSubLevelActorDetails::FSubLevelActorDetails

Source/Runtime/Engine/Public/EngineUtils.h, строка 753 · function

```
FSubLevelActorDetails::FSubLevelActorDetails()
```

AST · строки 753–757

```
753 Инициализирует — : Count(0) , NativeClassName(NAME_None)
756 Пустое тело функции.
```

<a id="sym-1369986"></a>

## GetSubLevelsStatus

Source/Runtime/Engine/Public/EngineUtils.h, строка 781 · prototype

```
TArray<FSubLevelStatus> GetSubLevelsStatus(UWorld * InWorld,bool SortByActorCount=false)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326861)

Комментарий исходника

```
Gathers SubLevels status from a provided world
@param InWorld		World to gather sublevels stats from
@return				sublevels status (streaming state, LOD index, where player is)
```

<a id="sym-1369987"></a>

## FContentComparisonAssetInfo::FContentComparisonAssetInfo

Source/Runtime/Engine/Public/EngineUtils.h, строка 794 · function

```
FContentComparisonAssetInfo::FContentComparisonAssetInfo()
```

AST · строки 794–797

```
796 Вызывает FMemory::Memzero(this, sizeof(FContentComparisonAssetInfo))
```

<a id="sym-1369988"></a>

## FContentComparisonAssetInfo::operator ==

Source/Runtime/Engine/Public/EngineUtils.h, строка 800 · function

```
bool FContentComparisonAssetInfo::operator ==(const FContentComparisonAssetInfo & Other) const
```

AST · строки 800–806

```
802 Возвращает ( (AssetName == Other.AssetName) && (ResourceSize == Other.ResourceSize) )
```

<a id="sym-1369989"></a>

## FContentComparisonHelper::FContentComparisonHelper

Source/Runtime/Engine/Public/EngineUtils.h, строка 813 · prototype

```
FContentComparisonHelper::FContentComparisonHelper()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326853)

<a id="sym-1369990"></a>

## FContentComparisonHelper::~FContentComparisonHelper

Source/Runtime/Engine/Public/EngineUtils.h, строка 814 · prototype

```
FContentComparisonHelper::~FContentComparisonHelper()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326854)

<a id="sym-1369991"></a>

## FContentComparisonHelper::CompareClasses

Source/Runtime/Engine/Public/EngineUtils.h, строка 824 · prototype

```
bool FContentComparisonHelper::CompareClasses(const FString & InBaseClassName,int32 InRecursionDepth)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326855)

Комментарий исходника

```
Compare the classes derived from the given base class.

@param	InBaseClassName			The base class to perform the comparison on.
@param	InRecursionDepth		How deep to recurse when walking the object reference chain. (Max = 4)

@return	bool					true if successful, false if not
```

<a id="sym-1369992"></a>

## FContentComparisonHelper::CompareClasses

Source/Runtime/Engine/Public/EngineUtils.h, строка 835 · prototype

```
bool FContentComparisonHelper::CompareClasses(const FString & InBaseClassName,const TArray<FString> & InBaseClassesToIgnore,int32 InRecursionDepth)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326856)

Комментарий исходника

```
Compare the classes derived from the given base class, ignoring specified base classes.

@param	InBaseClassName			The base class to perform the comparison on.
@param	InBaseClassesToIgnore	The base classes to ignore when processing objects.
@param	InRecursionDepth		How deep to recurse when walking the object reference chain. (Max = 4)

@return	bool					true if successful, false if not
```

<a id="sym-1369993"></a>

## FContentComparisonHelper::RecursiveObjectCollection

Source/Runtime/Engine/Public/EngineUtils.h, строка 845 · prototype

```
void FContentComparisonHelper::RecursiveObjectCollection(UObject * InStartObject,int32 InCurrDepth,int32 InMaxDepth,TMap<UObject *,bool> & OutCollectedReferences)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326857)

Комментарий исходника

```
Recursive function for collecting objects referenced by the given object.

@param	InStartObject			The object to collect the references for
@param	InCurrDepth				The current depth being processed
@param	InMaxDepth				The maximum depth to traverse the reference chain
@param	OutCollectedReferences	The resulting referenced object list
```

<a id="sym-1369994"></a>

## EngineUtils::FindOrLoadAssetsByPath

Source/Runtime/Engine/Public/EngineUtils.h, строка 861 · prototype

```
bool EngineUtils::FindOrLoadAssetsByPath(const FString & Path,TArray<UObject * > & OutAssets,EAssetToLoad Type)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326858)

Комментарий исходника

```
Loads all the assets found in the specified path and subpaths
```

<a id="sym-1369995"></a>

## FStripDataFlags::FStripDataFlags

Source/Runtime/Engine/Public/EngineUtils.h, строка 906 · prototype

```
FStripDataFlags::FStripDataFlags(FArchive & Ar,uint8 InClassFlags=0,const FPackageFileVersion & InVersion=GOldestLoadablePackageFileUEVersion)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326866)

Комментарий исходника

```
Constructor.
Serializes strip data flags. Global (engine) flags are automatically generated from target platform
when saving. Class flags need to be defined by the user.

@param Ar - Archive to serialize with.
@param InClassFlags - User defined per class flags .
@param InVersion - Minimal strip version required to serialize strip flags
```

<a id="sym-1369996"></a>

## FStripDataFlags::FStripDataFlags

Source/Runtime/Engine/Public/EngineUtils.h, строка 918 · prototype

```
FStripDataFlags::FStripDataFlags(FArchive & Ar,uint8 InGlobalFlags,uint8 InClassFlags,const FPackageFileVersion & InVersion=GOldestLoadablePackageFileUEVersion)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326867)

Комментарий исходника

```
Constructor.
Serializes strip data flags. Global (engine) flags are user defined and will not be automatically generated
when saving. Class flags also need to be defined by the user.

@param Ar - Archive to serialize with.
@param InGlobalFlags Engine flags
@param InClassFlags - User defined per class flags.
@param InVersion - Minimal version required to serialize strip flags
```

<a id="sym-1369997"></a>

## FStripDataFlags::FStripDataFlags

Source/Runtime/Engine/Public/EngineUtils.h, строка 929 · prototype

```
FStripDataFlags::FStripDataFlags(FStructuredArchive::FSlot Slot,uint8 InClassFlags=0,const FPackageFileVersion & InVersion=GOldestLoadablePackageFileUEVersion)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326868)

Комментарий исходника

```
Constructor.
Serializes strip data flags. Global (engine) flags are automatically generated from target platform
when saving. Class flags need to be defined by the user.

@param Slot - Slot holding the archive to serialize with.
@param InClassFlags - User defined per class flags .
@param InVersion - Minimal strip version required to serialize strip flags
```

<a id="sym-1369998"></a>

## FStripDataFlags::FStripDataFlags

Source/Runtime/Engine/Public/EngineUtils.h, строка 941 · prototype

```
FStripDataFlags::FStripDataFlags(FStructuredArchive::FSlot Slot,uint8 InGlobalFlags,uint8 InClassFlags,const FPackageFileVersion & InVersion=GOldestLoadablePackageFileUEVersion)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326869)

Комментарий исходника

```
Constructor.
Serializes strip data flags. Global (engine) flags are user defined and will not be automatically generated
when saving. Class flags also need to be defined by the user.

@param Slot - Slot holding the archive to serialize with.
@param InGlobalFlags - Engine flags.
@param InClassFlags - User defined per class flags.
@param InVersion - Minimal version required to serialize strip flags
```

<a id="sym-1369999"></a>

## FStripDataFlags::IsEditorDataStripped

Source/Runtime/Engine/Public/EngineUtils.h, строка 948 · function

```
bool FStripDataFlags::IsEditorDataStripped() const
```

AST · строки 948–951

```
950 Возвращает (GlobalStripFlags & static_cast<uint8>(FStripDataFlags::EStrippedData::EditorOnly)) != 0
```

<a id="sym-1370000"></a>

## FStripDataFlags::IsAudioVisualDataStripped

Source/Runtime/Engine/Public/EngineUtils.h, строка 958 · function

```
bool FStripDataFlags::IsAudioVisualDataStripped() const
```

AST · строки 958–961

```
960 Возвращает (GlobalStripFlags & static_cast<uint8>(FStripDataFlags::EStrippedData::AudioVisual)) != 0
```

