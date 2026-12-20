# Записи 243001–244000

[По модулям](README.md) · [Предыдущий том](symbols-0243.md) · [Следующий том](symbols-0245.md)

<a id="sym-243001"></a>

## UFastGeoContainer::UnregisterBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 430 · prototype

```
void UFastGeoContainer::UnregisterBodyInstances()
```

[Разбор связанной реализации](symbols-0244.md#sym-243820)

<a id="sym-243002"></a>

## UFastGeoContainer::OnRegisterCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 431 · prototype

```
void UFastGeoContainer::OnRegisterCompleted()
```

[Разбор связанной реализации](symbols-0244.md#sym-243678)

<a id="sym-243003"></a>

## UFastGeoContainer::OnUnregisterCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 432 · prototype

```
void UFastGeoContainer::OnUnregisterCompleted()
```

[Разбор связанной реализации](symbols-0244.md#sym-243679)

<a id="sym-243004"></a>

## UFastGeoContainer::TryCompleteRegistration

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 433 · prototype

```
void UFastGeoContainer::TryCompleteRegistration()
```

[Разбор связанной реализации](symbols-0244.md#sym-243680)

<a id="sym-243005"></a>

## UFastGeoContainer::TryCompleteUnregistration

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 434 · prototype

```
void UFastGeoContainer::TryCompleteUnregistration()
```

[Разбор связанной реализации](symbols-0244.md#sym-243681)

<a id="sym-243006"></a>

## UFastGeoContainer::ApplyRegistrationTargetState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 435 · prototype

```
void UFastGeoContainer::ApplyRegistrationTargetState()
```

[Разбор связанной реализации](symbols-0244.md#sym-243667)

<a id="sym-243007"></a>

## UFastGeoContainer::StartRegisterTransition

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 436 · prototype

```
void UFastGeoContainer::StartRegisterTransition()
```

[Разбор связанной реализации](symbols-0244.md#sym-243669)

<a id="sym-243008"></a>

## UFastGeoContainer::StartUnregisterTransition

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 437 · prototype

```
void UFastGeoContainer::StartUnregisterTransition()
```

[Разбор связанной реализации](symbols-0244.md#sym-243687)

<a id="sym-243009"></a>

## UFastGeoContainer::ForEachComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 440 · function

```
void UFastGeoContainer::ForEachComponentCluster(ThisType * Self,TFunc && InFunc)
```

AST · строки 440–466

```
442 Объявляет — auto ForEachArray = [&InFunc](auto& InArray) { typedef typename TDecay<decltype(InArray)>::Type ArrayType; using TArrayComponentCluster = typename ArrayType::ElementType; if constexpr (std::is_same<TComponentCluster, FFastGeoComponentCluster>::value) { for (auto& ComponentCluster : InArray) { InFunc(ComponentCluster); } } else if (TArrayComponentCluster::Type.IsA(TComponentCluster::Type)) { for (auto& ComponentCluster : InArray) { checkSlow(ComponentCluster.template IsA<TComponentCluster>()); Forward<TFunc>(InFunc)(*StaticCast<TComponentCluster*>(&ComponentCluster)); } } };
464 Вызывает ForEachArray(Self->ComponentClusters)
465 Вызывает ForEachArray(Self->HLODs)
```

<a id="sym-243010"></a>

## UFastGeoContainer::ForEachComponentCluster::__anon9bb7b1050102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 443 · function

```
UFastGeoContainer::ForEachComponentCluster::__anon9bb7b1050102(auto& InArray)
```

Лямбда AST · строки 443–462

```
442 Захват лямбды — [&InFunc]
444 Операция — typedef typename TDecay<decltype(InArray)>::Type ArrayType;
445 Операция — using TArrayComponentCluster = typename ArrayType::ElementType;
447 Если (std::is_same<TComponentCluster, FFastGeoComponentCluster>::value)
449   Перебор — for (auto& ComponentCluster : InArray)
451     Вызывает InFunc(ComponentCluster)
454 Иначе
454   Если (TArrayComponentCluster::Type.IsA(TComponentCluster::Type))
456     Перебор — for (auto& ComponentCluster : InArray)
458       Вызывает checkSlow(ComponentCluster.template IsA<TComponentCluster>())
459       Вызывает Forward<TFunc>(InFunc)(*StaticCast<TComponentCluster*>(&ComponentCluster))
```

<a id="sym-243011"></a>

## UFastGeoContainer::ForEachComponentClusterBreakable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 469 · function

```
bool UFastGeoContainer::ForEachComponentClusterBreakable(ThisType * Self,TFunc && InFunc)
```

AST · строки 469–503

```
471 Объявляет — auto ForEachArray = [&InFunc](auto& InArray) -> bool { typedef typename TDecay<decltype(InArray)>::Type ArrayType; using TArrayComponentCluster = typename ArrayType::ElementType; if constexpr (std::is_same<TComponentCluster, FFastGeoComponentCluster>::value) { for (auto& ComponentCluster : InArray) { if (!InFunc(ComponentCluster)) { return false; } } } else if (TArrayComponentCluster::Type.IsA(TComponentCluster::Type)) { for (auto& ComponentCluster : InArray) { checkSlow(ComponentCluster.template IsA<TComponentCluster>()); if (!Forward<TFunc>(InFunc)(*StaticCast<TComponentCluster*>(&ComponentCluster))) { return false; } } } return true; };
501 Возвращает ForEachArray(Self->ComponentClusters) && ForEachArray(Self->HLODs)
```

<a id="sym-243012"></a>

## UFastGeoContainer::ForEachComponentClusterBreakable::__anon9bb7b1050202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoContainer.h, строка 472 · function

```
bool UFastGeoContainer::ForEachComponentClusterBreakable::__anon9bb7b1050202(auto& InArray)
```

Лямбда AST · строки 472–499

```
471 Захват лямбды — [&InFunc]
473 Операция — typedef typename TDecay<decltype(InArray)>::Type ArrayType;
474 Операция — using TArrayComponentCluster = typename ArrayType::ElementType;
476 Если (std::is_same<TComponentCluster, FFastGeoComponentCluster>::value)
478   Перебор — for (auto& ComponentCluster : InArray)
480     Если (!InFunc(ComponentCluster))
482       Возвращает false
486 Иначе
486   Если (TArrayComponentCluster::Type.IsA(TComponentCluster::Type))
488     Перебор — for (auto& ComponentCluster : InArray)
490       Вызывает checkSlow(ComponentCluster.template IsA<TComponentCluster>())
491       Если (!Forward<TFunc>(InFunc)(*StaticCast<TComponentCluster*>(&ComponentCluster)))
493         Возвращает false
498 Возвращает true
```

<a id="sym-243013"></a>

## FFastGeoDecalComponent::FFastGeoDecalComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 19 · prototype

```
FFastGeoDecalComponent::FFastGeoDecalComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0244.md#sym-243822)

<a id="sym-243014"></a>

## FFastGeoDecalComponent::FFastGeoDecalComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 20 · prototype

```
FFastGeoDecalComponent::FFastGeoDecalComponent(const FFastGeoDecalComponent & Other)
```

[Разбор связанной реализации](symbols-0244.md#sym-243823)

<a id="sym-243015"></a>

## FFastGeoDecalComponent::~FFastGeoDecalComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 21 · prototype

```
FFastGeoDecalComponent::~FFastGeoDecalComponent()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243016"></a>

## FFastGeoDecalComponent::ForEachMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 24 · prototype

```
void FFastGeoDecalComponent::ForEachMaterial(TFunctionRef<void (UMaterialInterface *,bool bIsNaniteOverride)> Func) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243825)

Комментарий исходника

```
~ Begin FFastGeoComponent interface
```

<a id="sym-243017"></a>

## FFastGeoDecalComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 25 · prototype

```
void FFastGeoDecalComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0244.md#sym-243826)

<a id="sym-243018"></a>

## FFastGeoDecalComponent::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 26 · prototype

```
void FFastGeoDecalComponent::ApplyWorldTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0244.md#sym-243827)

<a id="sym-243019"></a>

## FFastGeoDecalComponent::ShouldComponentAddToRenderScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 27 · prototype

```
bool FFastGeoDecalComponent::ShouldComponentAddToRenderScene() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243830)

<a id="sym-243020"></a>

## FFastGeoDecalComponent::CreateRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 28 · prototype

```
void FFastGeoDecalComponent::CreateRenderState(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-0244.md#sym-243831)

<a id="sym-243021"></a>

## FFastGeoDecalComponent::DestroyRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 29 · prototype

```
void FFastGeoDecalComponent::DestroyRenderState(FFastGeoDestroyRenderStateContext * Context)
```

[Разбор связанной реализации](symbols-0244.md#sym-243835)

<a id="sym-243022"></a>

## FFastGeoDecalComponent::UpdateVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 30 · prototype

```
void FFastGeoDecalComponent::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0244.md#sym-243828)

<a id="sym-243023"></a>

## FFastGeoDecalComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 32 · prototype

```
void FFastGeoDecalComponent::InitializeFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243824)

<a id="sym-243024"></a>

## FFastGeoDecalComponent::ShouldPrecachePSOs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 35 · prototype

```
bool FFastGeoDecalComponent::ShouldPrecachePSOs() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243840)

<a id="sym-243025"></a>

## FFastGeoDecalComponent::PrecachePSOs_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 36 · prototype

```
void FFastGeoDecalComponent::PrecachePSOs_Concurrent()
```

[Разбор связанной реализации](symbols-0244.md#sym-243841)

<a id="sym-243026"></a>

## FFastGeoDecalComponent::GetPSOPrecacheComponentData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 37 · function

```
FPSOPrecacheComponentData & FFastGeoDecalComponent::GetPSOPrecacheComponentData()
```

Границы Ctags · строки 37–37

```
37 Возвращает PSOPrecacheComponentData
```

<a id="sym-243027"></a>

## FFastGeoDecalComponent::GetPSOPrecacheComponentData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 38 · function

```
const FPSOPrecacheComponentData & FFastGeoDecalComponent::GetPSOPrecacheComponentData() const
```

Границы Ctags · строки 38–38

```
38 Возвращает PSOPrecacheComponentData
```

<a id="sym-243028"></a>

## FFastGeoDecalComponent::CalcBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 43 · prototype

```
FBoxSphereBounds FFastGeoDecalComponent::CalcBounds() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243836)

<a id="sym-243029"></a>

## FFastGeoDecalComponent::GetTransformIncludingDecalSize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 44 · prototype

```
FTransform FFastGeoDecalComponent::GetTransformIncludingDecalSize() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243837)

<a id="sym-243030"></a>

## FFastGeoDecalComponent::CreateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 45 · prototype

```
FDeferredDecalProxy * FFastGeoDecalComponent::CreateSceneProxy(ESceneProxyCreationError & OutError)
```

[Разбор связанной реализации](symbols-0244.md#sym-243833)

<a id="sym-243031"></a>

## FFastGeoDecalComponent::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 46 · prototype

```
void FFastGeoDecalComponent::InitializeSceneProxyDescDynamicProperties()
```

[Разбор связанной реализации](symbols-0244.md#sym-243834)

<a id="sym-243032"></a>

## FFastGeoDecalComponent::UpdateVisibilityInternal

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 47 · prototype

```
void FFastGeoDecalComponent::UpdateVisibilityInternal()
```

[Разбор связанной реализации](symbols-0244.md#sym-243829)

<a id="sym-243033"></a>

## FFastGeoDecalComponent::SetLifeSpan

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDecalComponent.h, строка 48 · prototype

```
void FFastGeoDecalComponent::SetLifeSpan(const float InLifeSpan)
```

[Разбор связанной реализации](symbols-0244.md#sym-243838)

<a id="sym-243034"></a>

## FFastGeoDestroyRenderStateContext::FFastGeoDestroyRenderStateContext

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDestroyRenderStateContext.h, строка 14 · prototype

```
FFastGeoDestroyRenderStateContext::FFastGeoDestroyRenderStateContext(FSceneInterface * InScene)
```

[Разбор связанной реализации](symbols-0244.md#sym-243843)

<a id="sym-243035"></a>

## FFastGeoDestroyRenderStateContext::~FFastGeoDestroyRenderStateContext

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDestroyRenderStateContext.h, строка 15 · prototype

```
FFastGeoDestroyRenderStateContext::~FFastGeoDestroyRenderStateContext()
```

[Разбор связанной реализации](symbols-0244.md#sym-243844)

<a id="sym-243036"></a>

## FFastGeoDestroyRenderStateContext::DestroyProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDestroyRenderStateContext.h, строка 17 · prototype

```
void FFastGeoDestroyRenderStateContext::DestroyProxy(FFastGeoDestroyRenderStateContext * InContext,FPrimitiveSceneProxy * InPrimitiveSceneProxy,FSceneInterface * InScene)
```

[Разбор связанной реализации](symbols-0244.md#sym-243845)

<a id="sym-243037"></a>

## FFastGeoDestroyRenderStateContext::DestroyProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoDestroyRenderStateContext.h, строка 18 · prototype

```
void FFastGeoDestroyRenderStateContext::DestroyProxy(FFastGeoDestroyRenderStateContext * InContext,FDeferredDecalProxy * InDeferredDecalProxy,FSceneInterface * InScene)
```

[Разбор связанной реализации](symbols-0244.md#sym-243846)

<a id="sym-243038"></a>

## FFastGeoElementType::FFastGeoElementType

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoElementType.h, строка 12 · function

```
FFastGeoElementType::FFastGeoElementType(const FFastGeoElementType * Parent=nullptr)
```

AST · строки 12–12

```
12 Инициализирует — : ID(++NextUniqueID), ParentType(Parent)
12 Пустое тело функции.
```

<a id="sym-243039"></a>

## FFastGeoElementType::operator ==

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoElementType.h, строка 14 · function

```
bool FFastGeoElementType::operator ==(const FFastGeoElementType & Other) const
```

Возвращает результат IsSameTypeID с аргументами Other.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает IsSameTypeID(Other.ID)
```

<a id="sym-243040"></a>

## FFastGeoElementType::IsA

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoElementType.h, строка 19 · function

```
bool FFastGeoElementType::IsA(const FFastGeoElementType & Other) const
```

AST · строки 19–22

```
21 Возвращает IsSameTypeID(Other.ID) || (ParentType && ParentType->IsA(Other))
```

<a id="sym-243041"></a>

## FFastGeoElementType::IsSameTypeID

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoElementType.h, строка 25 · function

```
bool FFastGeoElementType::IsSameTypeID(uint32 InID) const
```

Результат определяет оператор == для левого операнда ID и правого операнда InID.

AST · строки 25–28

```
27 Возвращает ID == InID
```

<a id="sym-243042"></a>

## FFastGeoElementType::IsValid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoElementType.h, строка 30 · function

```
bool FFastGeoElementType::IsValid() const
```

AST · строки 30–33

```
32 Возвращает !IsSameTypeID(Invalid.ID)
```

<a id="sym-243043"></a>

## FFastGeoElementType::FFastGeoElementType

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoElementType.h, строка 37 · function

```
FFastGeoElementType::FFastGeoElementType(EInitMode)
```

AST · строки 37–37

```
37 Инициализирует — : ID(0xFFFFFFFF), ParentType(nullptr)
37 Пустое тело функции.
```

<a id="sym-243044"></a>

## FFastGeoHLOD::FFastGeoHLOD

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 16 · prototype

```
FFastGeoHLOD::FFastGeoHLOD(UFastGeoContainer * InOwner=nullptr,FName InName=NAME_None,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0244.md#sym-243847)

<a id="sym-243045"></a>

## FFastGeoHLOD::~FFastGeoHLOD

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 17 · prototype

```
FFastGeoHLOD::~FFastGeoHLOD()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243046"></a>

## FFastGeoHLOD::IsVisible

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 19 · function

```
bool FFastGeoHLOD::IsVisible() const
```

AST · строки 19–19

```
19 Возвращает bIsVisible
```

<a id="sym-243047"></a>

## FFastGeoHLOD::OnRegister

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 22 · prototype

```
void FFastGeoHLOD::OnRegister()
```

[Разбор связанной реализации](symbols-0244.md#sym-243861)

Комментарий исходника

```
~Begin FFastGeoComponentCluster interface
```

<a id="sym-243048"></a>

## FFastGeoHLOD::OnUnregister

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 23 · prototype

```
void FFastGeoHLOD::OnUnregister()
```

[Разбор связанной реализации](symbols-0244.md#sym-243862)

<a id="sym-243049"></a>

## FFastGeoHLOD::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 24 · prototype

```
void FFastGeoHLOD::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0244.md#sym-243848)

<a id="sym-243050"></a>

## FFastGeoHLOD::GetUObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 28 · function

```
UObject * FFastGeoHLOD::GetUObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 28–28

```
28 Возвращает nullptr
```

<a id="sym-243051"></a>

## FFastGeoHLOD::GetHLODLevel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 29 · prototype

```
ULevel * FFastGeoHLOD::GetHLODLevel() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243849)

<a id="sym-243052"></a>

## FFastGeoHLOD::GetHLODNameOrLabel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 30 · prototype

```
FString FFastGeoHLOD::GetHLODNameOrLabel() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243850)

<a id="sym-243053"></a>

## FFastGeoHLOD::DoesRequireWarmup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 31 · prototype

```
bool FFastGeoHLOD::DoesRequireWarmup() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243852)

<a id="sym-243054"></a>

## FFastGeoHLOD::GetAssetsToWarmup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 32 · prototype

```
TSet<UObject * > FFastGeoHLOD::GetAssetsToWarmup() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243853)

<a id="sym-243055"></a>

## FFastGeoHLOD::SetVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 33 · prototype

```
void FFastGeoHLOD::SetVisibility(bool bIsVisible)
```

[Разбор связанной реализации](symbols-0244.md#sym-243851)

<a id="sym-243056"></a>

## FFastGeoHLOD::GetSourceCellGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 34 · prototype

```
const FGuid & FFastGeoHLOD::GetSourceCellGuid() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243855)

<a id="sym-243057"></a>

## FFastGeoHLOD::IsStandalone

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 35 · prototype

```
bool FFastGeoHLOD::IsStandalone() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243856)

<a id="sym-243058"></a>

## FFastGeoHLOD::GetStandaloneHLODGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 36 · prototype

```
const FGuid & FFastGeoHLOD::GetStandaloneHLODGuid() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243857)

<a id="sym-243059"></a>

## FFastGeoHLOD::IsCustomHLOD

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 37 · prototype

```
bool FFastGeoHLOD::IsCustomHLOD() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243858)

<a id="sym-243060"></a>

## FFastGeoHLOD::GetCustomHLODGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 38 · prototype

```
const FGuid & FFastGeoHLOD::GetCustomHLODGuid() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243859)

<a id="sym-243061"></a>

## FFastGeoHLOD::AddComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 43 · prototype

```
FFastGeoComponent & FFastGeoHLOD::AddComponent(FFastGeoElementType InComponentType)
```

[Разбор связанной реализации](symbols-0244.md#sym-243868)

Комментарий исходника

```
~Begin FFastGeoComponentCluster interface
```

<a id="sym-243062"></a>

## FFastGeoHLOD::PreSave

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 44 · prototype

```
void FFastGeoHLOD::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0244.md#sym-243869)

<a id="sym-243063"></a>

## FFastGeoHLOD::SetSourceCellGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 47 · prototype

```
void FFastGeoHLOD::SetSourceCellGuid(const FGuid & InSourceCellGuid)
```

[Разбор связанной реализации](symbols-0244.md#sym-243863)

<a id="sym-243064"></a>

## FFastGeoHLOD::SetRequireWarmup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 48 · prototype

```
void FFastGeoHLOD::SetRequireWarmup(bool bInRequireWarmup)
```

[Разбор связанной реализации](symbols-0244.md#sym-243864)

<a id="sym-243065"></a>

## FFastGeoHLOD::SetStandaloneHLODGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 49 · prototype

```
void FFastGeoHLOD::SetStandaloneHLODGuid(const FGuid & InStandaloneHLODGuid)
```

[Разбор связанной реализации](symbols-0244.md#sym-243865)

<a id="sym-243066"></a>

## FFastGeoHLOD::SetCustomHLODGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 50 · prototype

```
void FFastGeoHLOD::SetCustomHLODGuid(const FGuid & InCustomHLODGuid)
```

[Разбор связанной реализации](symbols-0244.md#sym-243866)

<a id="sym-243067"></a>

## FFastGeoHLOD::GetHLODGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 71 · prototype

```
const FGuid & FFastGeoHLOD::GetHLODGuid(EHLODGuidType InGuidType) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243860)

<a id="sym-243068"></a>

## FFastGeoHLOD::SetHLODGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoHLOD.h, строка 72 · prototype

```
void FFastGeoHLOD::SetHLODGuid(const FGuid & InGuid,EHLODGuidType InGuidType)
```

[Разбор связанной реализации](symbols-0244.md#sym-243867)

<a id="sym-243069"></a>

## FFastGeoInstancedSkinnedMeshComponent::FFastGeoInstancedSkinnedMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 18 · prototype

```
FFastGeoInstancedSkinnedMeshComponent::FFastGeoInstancedSkinnedMeshComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0244.md#sym-243871)

<a id="sym-243070"></a>

## FFastGeoInstancedSkinnedMeshComponent::~FFastGeoInstancedSkinnedMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 19 · prototype

```
FFastGeoInstancedSkinnedMeshComponent::~FFastGeoInstancedSkinnedMeshComponent()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243071"></a>

## FFastGeoInstancedSkinnedMeshComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 23 · prototype

```
void FFastGeoInstancedSkinnedMeshComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0244.md#sym-243872)

Комментарий исходника

```
~ Being FFastGeoComponent interface
```

<a id="sym-243072"></a>

## FFastGeoInstancedSkinnedMeshComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 25 · prototype

```
void FFastGeoInstancedSkinnedMeshComponent::InitializeFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243874)

<a id="sym-243073"></a>

## FFastGeoInstancedSkinnedMeshComponent::GetSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 30 · function

```
FPrimitiveSceneProxyDesc & FFastGeoInstancedSkinnedMeshComponent::GetSceneProxyDesc()
```

Границы Ctags · строки 30–30

```
30 Возвращает SceneProxyDesc
```

<a id="sym-243074"></a>

## FFastGeoInstancedSkinnedMeshComponent::GetSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 31 · function

```
const FPrimitiveSceneProxyDesc & FFastGeoInstancedSkinnedMeshComponent::GetSceneProxyDesc() const
```

Границы Ctags · строки 31–31

```
31 Возвращает SceneProxyDesc
```

<a id="sym-243075"></a>

## FFastGeoInstancedSkinnedMeshComponent::InitializeSceneProxyDescFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 33 · prototype

```
void FFastGeoInstancedSkinnedMeshComponent::InitializeSceneProxyDescFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243873)

<a id="sym-243076"></a>

## FFastGeoInstancedSkinnedMeshComponent::ResetSceneProxyDescUnsupportedProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 34 · prototype

```
void FFastGeoInstancedSkinnedMeshComponent::ResetSceneProxyDescUnsupportedProperties()
```

[Разбор связанной реализации](symbols-0244.md#sym-243875)

<a id="sym-243077"></a>

## FFastGeoInstancedSkinnedMeshComponent::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 36 · prototype

```
void FFastGeoInstancedSkinnedMeshComponent::InitializeSceneProxyDescDynamicProperties()
```

[Разбор связанной реализации](symbols-0244.md#sym-243876)

<a id="sym-243078"></a>

## FFastGeoInstancedSkinnedMeshComponent::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 37 · prototype

```
void FFastGeoInstancedSkinnedMeshComponent::ApplyWorldTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0244.md#sym-243877)

<a id="sym-243079"></a>

## FFastGeoInstancedSkinnedMeshComponent::GetSkinnedMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 41 · function

```
FSkinnedMeshSceneProxyDesc & FFastGeoInstancedSkinnedMeshComponent::GetSkinnedMeshSceneProxyDesc()
```

Границы Ctags · строки 41–41

```
41 Возвращает SceneProxyDesc
```

<a id="sym-243080"></a>

## FFastGeoInstancedSkinnedMeshComponent::GetSkinnedMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 42 · function

```
const FSkinnedMeshSceneProxyDesc & FFastGeoInstancedSkinnedMeshComponent::GetSkinnedMeshSceneProxyDesc() const
```

Границы Ctags · строки 42–42

```
42 Возвращает SceneProxyDesc
```

<a id="sym-243081"></a>

## FFastGeoInstancedSkinnedMeshComponent::CreateMeshObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 43 · prototype

```
FSkeletalMeshObject * FFastGeoInstancedSkinnedMeshComponent::CreateMeshObject()
```

[Разбор связанной реализации](symbols-0244.md#sym-243879)

<a id="sym-243082"></a>

## FFastGeoInstancedSkinnedMeshComponent::AllocateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 44 · prototype

```
FPrimitiveSceneProxy * FFastGeoInstancedSkinnedMeshComponent::AllocateSceneProxy()
```

[Разбор связанной реализации](symbols-0244.md#sym-243878)

<a id="sym-243083"></a>

## FFastGeoInstancedSkinnedMeshComponent::UpdateSkinning

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 47 · prototype

```
void FFastGeoInstancedSkinnedMeshComponent::UpdateSkinning()
```

[Разбор связанной реализации](symbols-0244.md#sym-243880)

Комментарий исходника

```
FInstancedSkeletalMeshObject::Update consumes only LODIndex; skinning runs GPU-side through
the AnimBank scene-extension proxy (or static-pose path), so we skip the ref-pose fill.
```

<a id="sym-243084"></a>

## FFastGeoInstancedSkinnedMeshComponent::GetInstanceCount

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 49 · function

```
int32 FFastGeoInstancedSkinnedMeshComponent::GetInstanceCount() const
```

Возвращает результат InstanceData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает InstanceData.Num()
```

<a id="sym-243085"></a>

## FFastGeoInstancedSkinnedMeshComponent::GetTransformProvider

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 54 · function

```
UTransformProviderData * FFastGeoInstancedSkinnedMeshComponent::GetTransformProvider() const
```

AST · строки 54–57

```
56 Возвращает SceneProxyDesc.TransformProvider
```

<a id="sym-243086"></a>

## FFastGeoInstancedSkinnedMeshComponent::GetInstancePrevTransforms

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedSkinnedMeshComponent.h, строка 60 · function

```
TConstArrayView<FTransform3f> FFastGeoInstancedSkinnedMeshComponent::GetInstancePrevTransforms() const
```

AST · строки 60–60

```
60 Возвращает {}
```

<a id="sym-243087"></a>

## FFastGeoInstancedStaticMeshComponent::FFastGeoInstancedStaticMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 16 · prototype

```
FFastGeoInstancedStaticMeshComponent::FFastGeoInstancedStaticMeshComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0244.md#sym-243881)

<a id="sym-243088"></a>

## FFastGeoInstancedStaticMeshComponent::~FFastGeoInstancedStaticMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 17 · prototype

```
FFastGeoInstancedStaticMeshComponent::~FFastGeoInstancedStaticMeshComponent()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243089"></a>

## FFastGeoInstancedStaticMeshComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 20 · prototype

```
void FFastGeoInstancedStaticMeshComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0244.md#sym-243882)

Комментарий исходника

```
~ Begin FFastGeoComponent Interface
```

<a id="sym-243090"></a>

## FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 22 · prototype

```
void FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateBegin_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243893)

<a id="sym-243091"></a>

## FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 24 · prototype

```
void FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsState()
```

[Разбор связанной реализации](symbols-0244.md#sym-243894)

<a id="sym-243092"></a>

## FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 25 · prototype

```
void FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243895)

<a id="sym-243093"></a>

## FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 26 · prototype

```
void FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-0244.md#sym-243898)

<a id="sym-243094"></a>

## FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 27 · prototype

```
void FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243896)

<a id="sym-243095"></a>

## FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 28 · prototype

```
void FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243897)

<a id="sym-243096"></a>

## FFastGeoInstancedStaticMeshComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 30 · prototype

```
void FFastGeoInstancedStaticMeshComponent::InitializeFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243884)

<a id="sym-243097"></a>

## FFastGeoInstancedStaticMeshComponent::GetNavigationData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 35 · prototype

```
void FFastGeoInstancedStaticMeshComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243907)

Комментарий исходника

```
~ Begin FFastGeoPrimitiveComponent interface
```

<a id="sym-243098"></a>

## FFastGeoInstancedStaticMeshComponent::GetNavigationBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 36 · prototype

```
FBox FFastGeoInstancedStaticMeshComponent::GetNavigationBounds() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243909)

<a id="sym-243099"></a>

## FFastGeoInstancedStaticMeshComponent::IsNavigationRelevant

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 37 · prototype

```
bool FFastGeoInstancedStaticMeshComponent::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243910)

<a id="sym-243100"></a>

## FFastGeoInstancedStaticMeshComponent::DoCustomNavigableGeometryExport

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 38 · prototype

```
bool FFastGeoInstancedStaticMeshComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243911)

<a id="sym-243101"></a>

## FFastGeoInstancedStaticMeshComponent::ShouldSkipNavigationDirtyAreaOnAddOrRemove

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 39 · function

```
bool FFastGeoInstancedStaticMeshComponent::ShouldSkipNavigationDirtyAreaOnAddOrRemove()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-243102"></a>

## FFastGeoInstancedStaticMeshComponent::GetPhysicsObjectById

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 40 · prototype

```
Chaos::FPhysicsObject * FFastGeoInstancedStaticMeshComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243899)

<a id="sym-243103"></a>

## FFastGeoInstancedStaticMeshComponent::GetAllPhysicsObjects

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 41 · prototype

```
TArray<Chaos::FPhysicsObject * > FFastGeoInstancedStaticMeshComponent::GetAllPhysicsObjects() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243900)

<a id="sym-243104"></a>

## FFastGeoInstancedStaticMeshComponent::GetBodyInstance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 42 · prototype

```
FBodyInstance * FFastGeoInstancedStaticMeshComponent::GetBodyInstance(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243902)

<a id="sym-243105"></a>

## FFastGeoInstancedStaticMeshComponent::ReserveSurrogateInstanceBodyIndices

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 44 · prototype

```
void FFastGeoInstancedStaticMeshComponent::ReserveSurrogateInstanceBodyIndices(FFastGeoSurrogateBodyInstanceIndex & InOutNextAvailableInstanceBodyIndex)
```

[Разбор связанной реализации](symbols-0244.md#sym-243915)

<a id="sym-243106"></a>

## FFastGeoInstancedStaticMeshComponent::ForEachInstanceMatrix

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 48 · prototype

```
void FFastGeoInstancedStaticMeshComponent::ForEachInstanceMatrix(TFunctionRef<void (const FMatrix &)> Func) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243889)

<a id="sym-243107"></a>

## FFastGeoInstancedStaticMeshComponent::GetInstanceCount

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 49 · prototype

```
int32 FFastGeoInstancedStaticMeshComponent::GetInstanceCount() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243890)

<a id="sym-243108"></a>

## FFastGeoInstancedStaticMeshComponent::GetSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 53 · function

```
FPrimitiveSceneProxyDesc & FFastGeoInstancedStaticMeshComponent::GetSceneProxyDesc()
```

Границы Ctags · строки 53–53

```
53 Возвращает SceneProxyDesc
```

<a id="sym-243109"></a>

## FFastGeoInstancedStaticMeshComponent::GetSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 54 · function

```
const FPrimitiveSceneProxyDesc & FFastGeoInstancedStaticMeshComponent::GetSceneProxyDesc() const
```

Границы Ctags · строки 54–54

```
54 Возвращает SceneProxyDesc
```

<a id="sym-243110"></a>

## FFastGeoInstancedStaticMeshComponent::InitializeSceneProxyDescFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 56 · prototype

```
void FFastGeoInstancedStaticMeshComponent::InitializeSceneProxyDescFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243883)

<a id="sym-243111"></a>

## FFastGeoInstancedStaticMeshComponent::ResetSceneProxyDescUnsupportedProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 57 · prototype

```
void FFastGeoInstancedStaticMeshComponent::ResetSceneProxyDescUnsupportedProperties()
```

[Разбор связанной реализации](symbols-0244.md#sym-243887)

<a id="sym-243112"></a>

## FFastGeoInstancedStaticMeshComponent::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 59 · prototype

```
void FFastGeoInstancedStaticMeshComponent::ApplyWorldTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0244.md#sym-243888)

<a id="sym-243113"></a>

## FFastGeoInstancedStaticMeshComponent::GetBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 60 · prototype

```
void FFastGeoInstancedStaticMeshComponent::GetBodyInstances(TArray<FBodyInstance * > & OutBodyInstances)
```

[Разбор связанной реализации](symbols-0244.md#sym-243914)

<a id="sym-243114"></a>

## FFastGeoInstancedStaticMeshComponent::GetStaticMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 64 · function

```
FStaticMeshSceneProxyDesc & FFastGeoInstancedStaticMeshComponent::GetStaticMeshSceneProxyDesc()
```

Границы Ctags · строки 64–64

```
64 Возвращает SceneProxyDesc
```

<a id="sym-243115"></a>

## FFastGeoInstancedStaticMeshComponent::GetStaticMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 65 · function

```
const FStaticMeshSceneProxyDesc & FFastGeoInstancedStaticMeshComponent::GetStaticMeshSceneProxyDesc() const
```

Границы Ctags · строки 65–65

```
65 Возвращает SceneProxyDesc
```

<a id="sym-243116"></a>

## FFastGeoInstancedStaticMeshComponent::CreateStaticMeshSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 66 · prototype

```
FPrimitiveSceneProxy * FFastGeoInstancedStaticMeshComponent::CreateStaticMeshSceneProxy(const Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

[Разбор связанной реализации](symbols-0244.md#sym-243892)

<a id="sym-243117"></a>

## FFastGeoInstancedStaticMeshComponent::CollectPSOPrecacheData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 68 · prototype

```
void FFastGeoInstancedStaticMeshComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-0244.md#sym-243913)

<a id="sym-243118"></a>

## FFastGeoInstancedStaticMeshComponent::CalculateBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 79 · prototype

```
FBoxSphereBounds FFastGeoInstancedStaticMeshComponent::CalculateBounds(EBoundsType BoundsType)
```

[Разбор связанной реализации](symbols-0244.md#sym-243905)

<a id="sym-243119"></a>

## FFastGeoInstancedStaticMeshComponent::BuildInstanceData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 80 · prototype

```
void FFastGeoInstancedStaticMeshComponent::BuildInstanceData()
```

[Разбор связанной реализации](symbols-0244.md#sym-243891)

<a id="sym-243120"></a>

## FFastGeoInstancedStaticMeshComponent::CreateAllInstanceBodies

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 81 · prototype

```
void FFastGeoInstancedStaticMeshComponent::CreateAllInstanceBodies()
```

[Разбор связанной реализации](symbols-0244.md#sym-243903)

<a id="sym-243121"></a>

## FFastGeoInstancedStaticMeshComponent::GetAllPhysicsObjects

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 82 · prototype

```
TArray<Chaos::FPhysicsObject * > FFastGeoInstancedStaticMeshComponent::GetAllPhysicsObjects(const TArray<FBodyInstance * > & InInstanceBodies)
```

[Разбор связанной реализации](symbols-0244.md#sym-243901)

<a id="sym-243122"></a>

## FFastGeoInstancedStaticMeshComponent::InitializePerInstanceSMData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoInstancedStaticMeshComponent.h, строка 84 · prototype

```
void FFastGeoInstancedStaticMeshComponent::InitializePerInstanceSMData(const TArray<FInstancedStaticMeshInstanceData> & InPerInstanceSMData)
```

[Разбор связанной реализации](symbols-0244.md#sym-243886)

<a id="sym-243123"></a>

## FFastGeoLocalLightComponent::FFastGeoLocalLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 18 · prototype

```
FFastGeoLocalLightComponent::FFastGeoLocalLightComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0244.md#sym-243916)

<a id="sym-243124"></a>

## FFastGeoLocalLightComponent::FFastGeoLocalLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 19 · prototype

```
FFastGeoLocalLightComponent::FFastGeoLocalLightComponent(const FFastGeoLocalLightComponent & Other)
```

[Разбор связанной реализации](symbols-0244.md#sym-243917)

<a id="sym-243125"></a>

## FFastGeoLocalLightComponent::~FFastGeoLocalLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 20 · prototype

```
FFastGeoLocalLightComponent::~FFastGeoLocalLightComponent()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243126"></a>

## FFastGeoLocalLightComponent::ForEachMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 23 · prototype

```
void FFastGeoLocalLightComponent::ForEachMaterial(TFunctionRef<void (UMaterialInterface *,bool bIsNaniteOverride)> Func) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243919)

Комментарий исходника

```
~ Begin FFastGeoComponent interface
```

<a id="sym-243127"></a>

## FFastGeoLocalLightComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 24 · prototype

```
void FFastGeoLocalLightComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0244.md#sym-243920)

<a id="sym-243128"></a>

## FFastGeoLocalLightComponent::ShouldComponentAddToRenderScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 25 · prototype

```
bool FFastGeoLocalLightComponent::ShouldComponentAddToRenderScene() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243921)

<a id="sym-243129"></a>

## FFastGeoLocalLightComponent::CreateRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 26 · prototype

```
void FFastGeoLocalLightComponent::CreateRenderState(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-0244.md#sym-243922)

<a id="sym-243130"></a>

## FFastGeoLocalLightComponent::DestroyRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 27 · prototype

```
void FFastGeoLocalLightComponent::DestroyRenderState(FFastGeoDestroyRenderStateContext * Context)
```

[Разбор связанной реализации](symbols-0244.md#sym-243924)

<a id="sym-243131"></a>

## FFastGeoLocalLightComponent::UpdateVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 28 · prototype

```
void FFastGeoLocalLightComponent::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0244.md#sym-243926)

<a id="sym-243132"></a>

## FFastGeoLocalLightComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 30 · prototype

```
void FFastGeoLocalLightComponent::InitializeFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243918)

<a id="sym-243133"></a>

## FFastGeoLocalLightComponent::ShouldPrecachePSOs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 35 · prototype

```
bool FFastGeoLocalLightComponent::ShouldPrecachePSOs() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243928)

<a id="sym-243134"></a>

## FFastGeoLocalLightComponent::PrecachePSOs_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 36 · prototype

```
void FFastGeoLocalLightComponent::PrecachePSOs_Concurrent()
```

[Разбор связанной реализации](symbols-0244.md#sym-243929)

<a id="sym-243135"></a>

## FFastGeoLocalLightComponent::GetPSOPrecacheComponentData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 37 · function

```
FPSOPrecacheComponentData & FFastGeoLocalLightComponent::GetPSOPrecacheComponentData()
```

Границы Ctags · строки 37–37

```
37 Возвращает PSOPrecacheComponentData
```

<a id="sym-243136"></a>

## FFastGeoLocalLightComponent::GetPSOPrecacheComponentData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 38 · function

```
const FPSOPrecacheComponentData & FFastGeoLocalLightComponent::GetPSOPrecacheComponentData() const
```

Границы Ctags · строки 38–38

```
38 Возвращает PSOPrecacheComponentData
```

<a id="sym-243137"></a>

## FFastGeoLocalLightComponent::GetLocalLightSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 42 · prototype

```
FLocalLightSceneProxyDesc & FFastGeoLocalLightComponent::GetLocalLightSceneProxyDesc()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243138"></a>

## FFastGeoLocalLightComponent::GetLocalLightSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 43 · prototype

```
const FLocalLightSceneProxyDesc & FFastGeoLocalLightComponent::GetLocalLightSceneProxyDesc() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243139"></a>

## FFastGeoLocalLightComponent::CreateTypedSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 44 · prototype

```
FLightSceneProxy * FFastGeoLocalLightComponent::CreateTypedSceneProxy()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243140"></a>

## FFastGeoLocalLightComponent::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 46 · prototype

```
void FFastGeoLocalLightComponent::InitializeSceneProxyDescDynamicProperties()
```

[Разбор связанной реализации](symbols-0244.md#sym-243925)

<a id="sym-243141"></a>

## FFastGeoLocalLightComponent::UpdateVisibilityInternal

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 47 · prototype

```
bool FFastGeoLocalLightComponent::UpdateVisibilityInternal()
```

[Разбор связанной реализации](symbols-0244.md#sym-243927)

<a id="sym-243142"></a>

## FFastGeoLocalLightComponent::CreateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoLocalLightComponent.h, строка 50 · prototype

```
FLightSceneProxy * FFastGeoLocalLightComponent::CreateSceneProxy(ESceneProxyCreationError & OutError)
```

[Разбор связанной реализации](symbols-0244.md#sym-243923)

<a id="sym-243143"></a>

## FFastGeoMeshComponent::FFastGeoMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoMeshComponent.h, строка 17 · prototype

```
FFastGeoMeshComponent::FFastGeoMeshComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0244.md#sym-243933)

<a id="sym-243144"></a>

## FFastGeoMeshComponent::~FFastGeoMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoMeshComponent.h, строка 18 · prototype

```
FFastGeoMeshComponent::~FFastGeoMeshComponent()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243145"></a>

## FFastGeoMeshComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoMeshComponent.h, строка 21 · prototype

```
void FFastGeoMeshComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0244.md#sym-243934)

Комментарий исходника

```
~ Begin FFastGeoComponent interface
```

<a id="sym-243146"></a>

## FFastGeoMeshComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoMeshComponent.h, строка 23 · prototype

```
void FFastGeoMeshComponent::InitializeFromComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0244.md#sym-243935)

<a id="sym-243147"></a>

## FFastGeoMeshComponent::GetMaterialRelevance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoMeshComponent.h, строка 27 · prototype

```
FMaterialRelevance FFastGeoMeshComponent::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243937)

<a id="sym-243148"></a>

## FFastGeoMeshComponent::GetMaterialSlotsOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoMeshComponent.h, строка 29 · prototype

```
void FFastGeoMeshComponent::GetMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243936)

<a id="sym-243149"></a>

## FFastGeoMeshComponent::GetDefaultMaterialSlotsOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoMeshComponent.h, строка 32 · prototype

```
void FFastGeoMeshComponent::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & AssetMaterialSlotOverlayMaterials) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243150"></a>

## FFastGeoMeshComponent::GetComponentMaterialSlotsOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoMeshComponent.h, строка 34 · prototype

```
const TArray<TObjectPtr<UMaterialInterface>> & FFastGeoMeshComponent::GetComponentMaterialSlotsOverlayMaterial() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243151"></a>

## FFastGeoMeshComponent::GetOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoMeshComponent.h, строка 35 · prototype

```
UMaterialInterface * FFastGeoMeshComponent::GetOverlayMaterial() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243152"></a>

## FFastGeoMeshComponent::GetOverrideMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoMeshComponent.h, строка 37 · function

```
TConstArrayView<TObjectPtr<UMaterialInterface>> FFastGeoMeshComponent::GetOverrideMaterials() const
```

AST · строки 37–40

```
39 Возвращает OverrideMaterials
```

<a id="sym-243153"></a>

## TPSOWeakPtrTraits::Make

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPSOWeakPtrTraits.h, строка 16 · function

```
WeakType TPSOWeakPtrTraits::Make(T * Ptr)
```

Возвращает результат WeakType с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает WeakType(Ptr)
```

<a id="sym-243154"></a>

## TPSOWeakPtrTraits::Get

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPSOWeakPtrTraits.h, строка 17 · function

```
T * TPSOWeakPtrTraits::Get(const WeakType & W)
```

AST · строки 17–17

```
17 Возвращает W.Get<T>()
```

<a id="sym-243155"></a>

## FFastGeoPhysicsBodyInstanceOwner::FFastGeoPhysicsBodyInstanceOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 16 · prototype

```
FFastGeoPhysicsBodyInstanceOwner::FFastGeoPhysicsBodyInstanceOwner()
```

[Разбор связанной реализации](symbols-0244.md#sym-243938)

<a id="sym-243156"></a>

## FFastGeoPhysicsBodyInstanceOwner::~FFastGeoPhysicsBodyInstanceOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 17 · prototype

```
FFastGeoPhysicsBodyInstanceOwner::~FFastGeoPhysicsBodyInstanceOwner()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243157"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 20 · prototype

```
IPhysicsBodyInstanceOwner * FFastGeoPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwner(FChaosUserDefinedEntity * InUserDefinedEntity)
```

[Разбор связанной реализации](symbols-0244.md#sym-243942)

Комментарий исходника

```
Returns the IPhysicsBodyInstanceOwner based on the provided FChaosUserDefinedEntity
```

<a id="sym-243158"></a>

## FFastGeoPhysicsBodyInstanceOwner::FromHitResult

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 23 · prototype

```
const FFastGeoPhysicsBodyInstanceOwner * FFastGeoPhysicsBodyInstanceOwner::FromHitResult(const FHitResult & HitResult)
```

[Разбор связанной реализации](symbols-0244.md#sym-243944)

Комментарий исходника

```
Returns the typed FFastGeoPhysicsBodyInstanceOwner from a hit result, or nullptr if the hit did not involve FastGeo geometry or the physics object/owner references are no longer valid.
```

<a id="sym-243159"></a>

## FFastGeoPhysicsBodyInstanceOwner::FromOverlapResult

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 26 · prototype

```
const FFastGeoPhysicsBodyInstanceOwner * FFastGeoPhysicsBodyInstanceOwner::FromOverlapResult(const FOverlapResult & OverlapResult)
```

[Разбор связанной реализации](symbols-0244.md#sym-243945)

Комментарий исходника

```
Returns the typed FFastGeoPhysicsBodyInstanceOwner from an overlap result, or nullptr if the overlap did not involve FastGeo geometry or the physics object/owner references are no longer valid.
```

<a id="sym-243160"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetOwnerObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 29 · prototype

```
TWeakObjectPtr<UObject> FFastGeoPhysicsBodyInstanceOwner::GetOwnerObject()
```

[Разбор связанной реализации](symbols-0244.md#sym-243941)

Комментарий исходника

```
~ Begin FChaosUserDefinedEntity interface
```

<a id="sym-243161"></a>

## FFastGeoPhysicsBodyInstanceOwner::IsStaticPhysics

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 34 · prototype

```
bool FFastGeoPhysicsBodyInstanceOwner::IsStaticPhysics() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243946)

<a id="sym-243162"></a>

## FFastGeoPhysicsBodyInstanceOwner::IsMultiBodyOverlap

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 35 · prototype

```
bool FFastGeoPhysicsBodyInstanceOwner::IsMultiBodyOverlap() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243947)

<a id="sym-243163"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetSourceObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 36 · prototype

```
UObject * FFastGeoPhysicsBodyInstanceOwner::GetSourceObject() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243948)

<a id="sym-243164"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 37 · prototype

```
FTransform FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerTransform() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243949)

<a id="sym-243165"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetCollisionObjectType

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 38 · prototype

```
ECollisionChannel FFastGeoPhysicsBodyInstanceOwner::GetCollisionObjectType() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243950)

<a id="sym-243166"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetCollisionEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 39 · prototype

```
ECollisionEnabled::Type FFastGeoPhysicsBodyInstanceOwner::GetCollisionEnabled() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243951)

<a id="sym-243167"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetCollisionResponseToChannel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 40 · prototype

```
ECollisionResponse FFastGeoPhysicsBodyInstanceOwner::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243952)

<a id="sym-243168"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsObjectById

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 41 · prototype

```
Chaos::FPhysicsObject * FFastGeoPhysicsBodyInstanceOwner::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243953)

<a id="sym-243169"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetAllPhysicsObjects

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 42 · prototype

```
TArray<Chaos::FPhysicsObject * > FFastGeoPhysicsBodyInstanceOwner::GetAllPhysicsObjects() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243954)

<a id="sym-243170"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetBodyInstance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 43 · prototype

```
FBodyInstance * FFastGeoPhysicsBodyInstanceOwner::GetBodyInstance(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243955)

<a id="sym-243171"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsMaterialOverride

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 44 · prototype

```
UPhysicalMaterial * FFastGeoPhysicsBodyInstanceOwner::GetPhysicsMaterialOverride() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243956)

<a id="sym-243172"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsMaterialBase

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 45 · prototype

```
UMaterialInterface * FFastGeoPhysicsBodyInstanceOwner::GetPhysicsMaterialBase() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243957)

<a id="sym-243173"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetNumMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 46 · prototype

```
int32 FFastGeoPhysicsBodyInstanceOwner::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243958)

<a id="sym-243174"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 47 · prototype

```
UMaterialInterface * FFastGeoPhysicsBodyInstanceOwner::GetMaterial(int32 Index) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243959)

<a id="sym-243175"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsBodySetup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 48 · prototype

```
UBodySetup * FFastGeoPhysicsBodyInstanceOwner::GetPhysicsBodySetup() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243960)

<a id="sym-243176"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetSourceObjectOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 49 · prototype

```
UObject * FFastGeoPhysicsBodyInstanceOwner::GetSourceObjectOwner() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243961)

<a id="sym-243177"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerSocketTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 50 · prototype

```
FTransform FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerSocketTransform(FName InSocketName) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243962)

<a id="sym-243178"></a>

## FFastGeoPhysicsBodyInstanceOwner::IsPhysicsOwnerMovable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 51 · prototype

```
bool FFastGeoPhysicsBodyInstanceOwner::IsPhysicsOwnerMovable() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243963)

<a id="sym-243179"></a>

## FFastGeoPhysicsBodyInstanceOwner::IsPhysicsOwnerSimulatingPhysics

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 52 · prototype

```
bool FFastGeoPhysicsBodyInstanceOwner::IsPhysicsOwnerSimulatingPhysics() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243964)

<a id="sym-243180"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerVelocity

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 53 · prototype

```
FVector FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerVelocity() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243965)

<a id="sym-243181"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerAttachmentRoot

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 54 · prototype

```
UObject * FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerAttachmentRoot() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243966)

<a id="sym-243182"></a>

## FFastGeoPhysicsBodyInstanceOwner::IsPhysicsObjectWorldGeometry

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 55 · prototype

```
bool FFastGeoPhysicsBodyInstanceOwner::IsPhysicsObjectWorldGeometry() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243967)

<a id="sym-243183"></a>

## FFastGeoPhysicsBodyInstanceOwner::DoesSocketExistOnPhysicsOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 56 · prototype

```
bool FFastGeoPhysicsBodyInstanceOwner::DoesSocketExistOnPhysicsOwner(FName InSocketName) const
```

[Разбор связанной реализации](symbols-0244.md#sym-243968)

<a id="sym-243184"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetWalkableSlopeOverride

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 57 · prototype

```
const FWalkableSlopeOverride & FFastGeoPhysicsBodyInstanceOwner::GetWalkableSlopeOverride() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243969)

<a id="sym-243185"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetOwnerComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 60 · function

```
FFastGeoPrimitiveComponent * FFastGeoPhysicsBodyInstanceOwner::GetOwnerComponent() const
```

AST · строки 60–60

```
60 Вызывает check(OwnerContainer.IsValid())
60 Возвращает OwnerComponent
```

<a id="sym-243186"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetOwnerContainer

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 61 · function

```
UFastGeoContainer * FFastGeoPhysicsBodyInstanceOwner::GetOwnerContainer() const
```

AST · строки 61–61

```
61 Вызывает check(OwnerContainer.IsValid())
61 Возвращает OwnerContainer.Get()
```

<a id="sym-243187"></a>

## FFastGeoPhysicsBodyInstanceOwner::FromPhysicsObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 64 · prototype

```
const FFastGeoPhysicsBodyInstanceOwner * FFastGeoPhysicsBodyInstanceOwner::FromPhysicsObject(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-0244.md#sym-243943)

<a id="sym-243188"></a>

## FFastGeoPhysicsBodyInstanceOwner::Uninitialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 66 · prototype

```
void FFastGeoPhysicsBodyInstanceOwner::Uninitialize()
```

[Разбор связанной реализации](symbols-0244.md#sym-243939)

<a id="sym-243189"></a>

## FFastGeoPhysicsBodyInstanceOwner::Initialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPhysicsBodyInstanceOwner.h, строка 67 · prototype

```
void FFastGeoPhysicsBodyInstanceOwner::Initialize(FFastGeoPrimitiveComponent * InOwner)
```

[Разбор связанной реализации](symbols-0244.md#sym-243940)

<a id="sym-243190"></a>

## FFastGeoPointLightComponentBase::FFastGeoPointLightComponentBase

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 18 · prototype

```
FFastGeoPointLightComponentBase::FFastGeoPointLightComponentBase(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0244.md#sym-243970)

<a id="sym-243191"></a>

## FFastGeoPointLightComponentBase::~FFastGeoPointLightComponentBase

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 19 · prototype

```
FFastGeoPointLightComponentBase::~FFastGeoPointLightComponentBase()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243192"></a>

## FFastGeoPointLightComponentBase::ShouldPrecachePSOs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 23 · prototype

```
bool FFastGeoPointLightComponentBase::ShouldPrecachePSOs() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243973)

<a id="sym-243193"></a>

## FFastGeoPointLightComponentBase::ShouldComponentAddToRenderScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 29 · prototype

```
bool FFastGeoPointLightComponentBase::ShouldComponentAddToRenderScene() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243971)

Комментарий исходника

```
~ Begin FFastGeoComponent interface
```

<a id="sym-243194"></a>

## FFastGeoPointLightComponentBase::GetLocalLightSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 33 · function

```
FLocalLightSceneProxyDesc & FFastGeoPointLightComponentBase::GetLocalLightSceneProxyDesc()
```

Возвращает результат GetPointLightSceneProxyDesc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33–33

```
33 Возвращает GetPointLightSceneProxyDesc()
```

<a id="sym-243195"></a>

## FFastGeoPointLightComponentBase::GetLocalLightSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 34 · function

```
const FLocalLightSceneProxyDesc & FFastGeoPointLightComponentBase::GetLocalLightSceneProxyDesc() const
```

Возвращает результат GetPointLightSceneProxyDesc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34–34

```
34 Возвращает GetPointLightSceneProxyDesc()
```

<a id="sym-243196"></a>

## FFastGeoPointLightComponentBase::GetPointLightSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 37 · prototype

```
FPointLightSceneProxyDesc & FFastGeoPointLightComponentBase::GetPointLightSceneProxyDesc()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243197"></a>

## FFastGeoPointLightComponentBase::GetPointLightSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 38 · prototype

```
const FPointLightSceneProxyDesc & FFastGeoPointLightComponentBase::GetPointLightSceneProxyDesc() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243198"></a>

## FFastGeoPointLightComponentBase::IsPointLightSupported

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 40 · prototype

```
bool FFastGeoPointLightComponentBase::IsPointLightSupported() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243972)

<a id="sym-243199"></a>

## FFastGeoPointLightComponent::FFastGeoPointLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 51 · prototype

```
FFastGeoPointLightComponent::FFastGeoPointLightComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0244.md#sym-243974)

<a id="sym-243200"></a>

## FFastGeoPointLightComponent::~FFastGeoPointLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 52 · prototype

```
FFastGeoPointLightComponent::~FFastGeoPointLightComponent()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243201"></a>

## FFastGeoPointLightComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 56 · prototype

```
void FFastGeoPointLightComponent::InitializeFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243975)

<a id="sym-243202"></a>

## FFastGeoPointLightComponent::CreateTypedSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 62 · prototype

```
FLightSceneProxy * FFastGeoPointLightComponent::CreateTypedSceneProxy()
```

[Разбор связанной реализации](symbols-0244.md#sym-243976)

Комментарий исходника

```
~ Begin FFastGeoLightComponent interface
```

<a id="sym-243203"></a>

## FFastGeoPointLightComponent::GetPointLightSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 66 · function

```
FPointLightSceneProxyDesc & FFastGeoPointLightComponent::GetPointLightSceneProxyDesc()
```

Границы Ctags · строки 66–66

```
66 Возвращает SceneProxyDesc
```

<a id="sym-243204"></a>

## FFastGeoPointLightComponent::GetPointLightSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPointLightComponent.h, строка 67 · function

```
const FPointLightSceneProxyDesc & FFastGeoPointLightComponent::GetPointLightSceneProxyDesc() const
```

Границы Ctags · строки 67–67

```
67 Возвращает SceneProxyDesc
```

<a id="sym-243205"></a>

## FFastGeoPrimitiveComponent::FFastGeoPrimitiveComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 37 · prototype

```
FFastGeoPrimitiveComponent::FFastGeoPrimitiveComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0244.md#sym-243977)

<a id="sym-243206"></a>

## FFastGeoPrimitiveComponent::~FFastGeoPrimitiveComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 38 · prototype

```
FFastGeoPrimitiveComponent::~FFastGeoPrimitiveComponent()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243207"></a>

## FFastGeoPrimitiveComponent::FFastGeoPrimitiveComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 39 · prototype

```
FFastGeoPrimitiveComponent::FFastGeoPrimitiveComponent(const FFastGeoPrimitiveComponent & Other)
```

[Разбор связанной реализации](symbols-0244.md#sym-243978)

<a id="sym-243208"></a>

## FFastGeoPrimitiveComponent::GetRuntimeVirtualTextures

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 41 · function

```
TArray<URuntimeVirtualTexture * > const & FFastGeoPrimitiveComponent::GetRuntimeVirtualTextures() const
```

Границы Ctags · строки 41–41

```
41 Возвращает RuntimeVirtualTextures
```

<a id="sym-243209"></a>

## FFastGeoPrimitiveComponent::IsFirstPersonRelevant

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 42 · prototype

```
bool FFastGeoPrimitiveComponent::IsFirstPersonRelevant() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244006)

<a id="sym-243210"></a>

## FFastGeoPrimitiveComponent::GetPrimitiveSceneId

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 44 · function

```
FPrimitiveComponentId FFastGeoPrimitiveComponent::GetPrimitiveSceneId() const
```

AST · строки 44–44

```
44 Возвращает PrimitiveSceneData.PrimitiveSceneId
```

<a id="sym-243211"></a>

## FFastGeoPrimitiveComponent::AdditionalStatObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 45 · function

```
UObject const * FFastGeoPrimitiveComponent::AdditionalStatObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 45–45

```
45 Возвращает nullptr
```

<a id="sym-243212"></a>

## FFastGeoPrimitiveComponent::GetRenderMatrix

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 47 · prototype

```
FMatrix FFastGeoPrimitiveComponent::GetRenderMatrix() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244016)

<a id="sym-243213"></a>

## FFastGeoPrimitiveComponent::GetComponentTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 50 · function

```
FTransform FFastGeoPrimitiveComponent::GetComponentTransform() const
```

Возвращает результат GetTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает GetTransform()
```

<a id="sym-243214"></a>

## FFastGeoPrimitiveComponent::NotifyRenderStateChanged

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 53 · prototype

```
void FFastGeoPrimitiveComponent::NotifyRenderStateChanged()
```

[Разбор связанной реализации](symbols-0244.md#sym-243991)

<a id="sym-243215"></a>

## FFastGeoPrimitiveComponent::IsDrawnInGame

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 55 · prototype

```
bool FFastGeoPrimitiveComponent::IsDrawnInGame() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243982)

<a id="sym-243216"></a>

## FFastGeoPrimitiveComponent::SetCollisionEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 56 · prototype

```
void FFastGeoPrimitiveComponent::SetCollisionEnabled(bool bInCollisionEnabled)
```

[Разбор связанной реализации](symbols-0245.md#sym-244018)

<a id="sym-243217"></a>

## FFastGeoPrimitiveComponent::SetCustomPrimitiveData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 57 · prototype

```
void FFastGeoPrimitiveComponent::SetCustomPrimitiveData(TConstArrayView<float> InCustomPrimitiveData)
```

[Разбор связанной реализации](symbols-0245.md#sym-244019)

<a id="sym-243218"></a>

## FFastGeoPrimitiveComponent::UpdateVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 58 · prototype

```
void FFastGeoPrimitiveComponent::UpdateVisibility()
```

[Разбор связанной реализации](symbols-0244.md#sym-243984)

<a id="sym-243219"></a>

## FFastGeoPrimitiveComponent::GetMobility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 59 · prototype

```
EComponentMobility::Type FFastGeoPrimitiveComponent::GetMobility() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243983)

<a id="sym-243220"></a>

## FFastGeoPrimitiveComponent::GetSurrogateComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 60 · prototype

```
UFastGeoSurrogateComponent * FFastGeoPrimitiveComponent::GetSurrogateComponent() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244061)

<a id="sym-243221"></a>

## FFastGeoPrimitiveComponent::IsRenderStateDirty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 63 · prototype

```
bool FFastGeoPrimitiveComponent::IsRenderStateDirty() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243996)

Комментарий исходника

```
~ Begin IPrimitiveComponent interface
```

<a id="sym-243222"></a>

## FFastGeoPrimitiveComponent::IsRenderStateCreated

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 64 · prototype

```
bool FFastGeoPrimitiveComponent::IsRenderStateCreated() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243997)

<a id="sym-243223"></a>

## FFastGeoPrimitiveComponent::ShouldCreateRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 65 · prototype

```
bool FFastGeoPrimitiveComponent::ShouldCreateRenderState() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243999)

<a id="sym-243224"></a>

## FFastGeoPrimitiveComponent::IsRegistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 66 · prototype

```
bool FFastGeoPrimitiveComponent::IsRegistered() const
```

[Разбор связанной реализации](symbols-0244.md#sym-244000)

<a id="sym-243225"></a>

## FFastGeoPrimitiveComponent::IsUnreachable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 67 · prototype

```
bool FFastGeoPrimitiveComponent::IsUnreachable() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244001)

<a id="sym-243226"></a>

## FFastGeoPrimitiveComponent::IsStaticMobility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 68 · prototype

```
bool FFastGeoPrimitiveComponent::IsStaticMobility() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244002)

<a id="sym-243227"></a>

## FFastGeoPrimitiveComponent::IsMipStreamingForced

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 69 · prototype

```
bool FFastGeoPrimitiveComponent::IsMipStreamingForced() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244003)

<a id="sym-243228"></a>

## FFastGeoPrimitiveComponent::GetWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 70 · prototype

```
UWorld * FFastGeoPrimitiveComponent::GetWorld() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244004)

<a id="sym-243229"></a>

## FFastGeoPrimitiveComponent::GetScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 71 · prototype

```
FSceneInterface * FFastGeoPrimitiveComponent::GetScene() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244005)

<a id="sym-243230"></a>

## FFastGeoPrimitiveComponent::GetSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 72 · prototype

```
FPrimitiveSceneProxy * FFastGeoPrimitiveComponent::GetSceneProxy() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244008)

<a id="sym-243231"></a>

## FFastGeoPrimitiveComponent::MarkRenderStateDirty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 73 · prototype

```
void FFastGeoPrimitiveComponent::MarkRenderStateDirty()
```

[Разбор связанной реализации](symbols-0245.md#sym-244009)

<a id="sym-243232"></a>

## FFastGeoPrimitiveComponent::DestroyRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 74 · prototype

```
void FFastGeoPrimitiveComponent::DestroyRenderState()
```

[Разбор связанной реализации](symbols-0245.md#sym-244010)

<a id="sym-243233"></a>

## FFastGeoPrimitiveComponent::CreateRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 75 · prototype

```
void FFastGeoPrimitiveComponent::CreateRenderState(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-0244.md#sym-243987)

<a id="sym-243234"></a>

## FFastGeoPrimitiveComponent::GetName

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 76 · prototype

```
FString FFastGeoPrimitiveComponent::GetName() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243988)

<a id="sym-243235"></a>

## FFastGeoPrimitiveComponent::GetFullName

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 77 · prototype

```
FString FFastGeoPrimitiveComponent::GetFullName() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243989)

<a id="sym-243236"></a>

## FFastGeoPrimitiveComponent::GetTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 78 · prototype

```
FTransform FFastGeoPrimitiveComponent::GetTransform() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244011)

<a id="sym-243237"></a>

## FFastGeoPrimitiveComponent::GetBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 79 · prototype

```
const FBoxSphereBounds & FFastGeoPrimitiveComponent::GetBounds() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244012)

<a id="sym-243238"></a>

## FFastGeoPrimitiveComponent::GetLastRenderTimeOnScreen

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 80 · prototype

```
float FFastGeoPrimitiveComponent::GetLastRenderTimeOnScreen() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244017)

<a id="sym-243239"></a>

## FFastGeoPrimitiveComponent::GetPrimitiveStats

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 81 · prototype

```
void FFastGeoPrimitiveComponent::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244013)

<a id="sym-243240"></a>

## FFastGeoPrimitiveComponent::GetUObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 82 · prototype

```
UObject * FFastGeoPrimitiveComponent::GetUObject()
```

[Разбор связанной реализации](symbols-0245.md#sym-244014)

<a id="sym-243241"></a>

## FFastGeoPrimitiveComponent::GetUObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 83 · prototype

```
const UObject * FFastGeoPrimitiveComponent::GetUObject() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244015)

<a id="sym-243242"></a>

## FFastGeoPrimitiveComponent::PrecachePSOs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 84 · prototype

```
void FFastGeoPrimitiveComponent::PrecachePSOs()
```

[Разбор связанной реализации](symbols-0245.md#sym-244022)

<a id="sym-243243"></a>

## FFastGeoPrimitiveComponent::GetOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 85 · prototype

```
UObject * FFastGeoPrimitiveComponent::GetOwner() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244027)

<a id="sym-243244"></a>

## FFastGeoPrimitiveComponent::GetOwnerName

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 86 · prototype

```
FString FFastGeoPrimitiveComponent::GetOwnerName() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244028)

<a id="sym-243245"></a>

## FFastGeoPrimitiveComponent::CreateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 87 · prototype

```
FPrimitiveSceneProxy * FFastGeoPrimitiveComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0245.md#sym-244029)

<a id="sym-243246"></a>

## FFastGeoPrimitiveComponent::GetStreamingState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 88 · prototype

```
FRenderAssetOwnerStreamingState & FFastGeoPrimitiveComponent::GetStreamingState() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244030)

<a id="sym-243247"></a>

## FFastGeoPrimitiveComponent::GetComponentLevel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 89 · prototype

```
ULevel * FFastGeoPrimitiveComponent::GetComponentLevel() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244031)

<a id="sym-243248"></a>

## FFastGeoPrimitiveComponent::GetLODParentPrimitive

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 90 · prototype

```
IPrimitiveComponent * FFastGeoPrimitiveComponent::GetLODParentPrimitive() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244032)

<a id="sym-243249"></a>

## FFastGeoPrimitiveComponent::GetMinDrawDistance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 91 · prototype

```
float FFastGeoPrimitiveComponent::GetMinDrawDistance() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244033)

<a id="sym-243250"></a>

## FFastGeoPrimitiveComponent::GetStreamingScale

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 92 · prototype

```
float FFastGeoPrimitiveComponent::GetStreamingScale() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244034)

<a id="sym-243251"></a>

## FFastGeoPrimitiveComponent::OnRenderAssetFirstLodChange

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 93 · prototype

```
void FFastGeoPrimitiveComponent::OnRenderAssetFirstLodChange(const UStreamableRenderAsset * RenderAsset,int32 FirstLodIndex)
```

[Разбор связанной реализации](symbols-0245.md#sym-244035)

<a id="sym-243252"></a>

## FFastGeoPrimitiveComponent::GetStreamableNaniteAsset

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 94 · prototype

```
UStreamableRenderAsset * FFastGeoPrimitiveComponent::GetStreamableNaniteAsset() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244036)

<a id="sym-243253"></a>

## FFastGeoPrimitiveComponent::GetStreamingRenderAssetInfo

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 95 · prototype

```
void FFastGeoPrimitiveComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244037)

<a id="sym-243254"></a>

## FFastGeoPrimitiveComponent::CreateMeshHitProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 97 · prototype

```
HHitProxy * FFastGeoPrimitiveComponent::CreateMeshHitProxy(int32 SectionIndex,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0245.md#sym-244038)

<a id="sym-243255"></a>

## FFastGeoPrimitiveComponent::CreatePrimitiveHitProxies

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 99 · prototype

```
HHitProxy * FFastGeoPrimitiveComponent::CreatePrimitiveHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-0245.md#sym-244039)

<a id="sym-243256"></a>

## FFastGeoPrimitiveComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 103 · prototype

```
void FFastGeoPrimitiveComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0244.md#sym-243979)

Комментарий исходника

```
~ Begin FFastGeoComponent interface
```

<a id="sym-243257"></a>

## FFastGeoPrimitiveComponent::InitializeDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 104 · prototype

```
void FFastGeoPrimitiveComponent::InitializeDynamicProperties()
```

[Разбор связанной реализации](symbols-0245.md#sym-244020)

<a id="sym-243258"></a>

## FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 105 · prototype

```
void FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsStateBegin_GameThread()
```

[Разбор связанной реализации](symbols-0245.md#sym-244059)

<a id="sym-243259"></a>

## FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 106 · prototype

```
void FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsState()
```

[Разбор связанной реализации](symbols-0244.md#sym-243992)

<a id="sym-243260"></a>

## FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 107 · prototype

```
void FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-0245.md#sym-244060)

<a id="sym-243261"></a>

## FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 108 · prototype

```
void FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsStateBegin_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243993)

<a id="sym-243262"></a>

## FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 109 · prototype

```
void FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

[Разбор связанной реализации](symbols-0244.md#sym-243994)

<a id="sym-243263"></a>

## FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 110 · prototype

```
void FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-0244.md#sym-243995)

<a id="sym-243264"></a>

## FFastGeoPrimitiveComponent::IsCollisionEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 111 · prototype

```
bool FFastGeoPrimitiveComponent::IsCollisionEnabled() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244007)

<a id="sym-243265"></a>

## FFastGeoPrimitiveComponent::ShouldComponentAddToRenderScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 112 · prototype

```
bool FFastGeoPrimitiveComponent::ShouldComponentAddToRenderScene() const
```

[Разбор связанной реализации](symbols-0244.md#sym-243998)

<a id="sym-243266"></a>

## FFastGeoPrimitiveComponent::DestroyRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 113 · prototype

```
void FFastGeoPrimitiveComponent::DestroyRenderState(FFastGeoDestroyRenderStateContext * Context)
```

[Разбор связанной реализации](symbols-0244.md#sym-243990)

<a id="sym-243267"></a>

## FFastGeoPrimitiveComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 115 · prototype

```
void FFastGeoPrimitiveComponent::InitializeFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0244.md#sym-243980)

<a id="sym-243268"></a>

## FFastGeoPrimitiveComponent::PrecachePSOs_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 118 · prototype

```
void FFastGeoPrimitiveComponent::PrecachePSOs_Concurrent()
```

[Разбор связанной реализации](symbols-0245.md#sym-244025)

<a id="sym-243269"></a>

## FFastGeoPrimitiveComponent::GetPSOPrecacheComponentData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 119 · function

```
FPSOPrecacheComponentData & FFastGeoPrimitiveComponent::GetPSOPrecacheComponentData()
```

Границы Ctags · строки 119–119

```
119 Возвращает PSOPrecacheComponentData
```

<a id="sym-243270"></a>

## FFastGeoPrimitiveComponent::GetPSOPrecacheComponentData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 120 · function

```
const FPSOPrecacheComponentData & FFastGeoPrimitiveComponent::GetPSOPrecacheComponentData() const
```

Границы Ctags · строки 120–120

```
120 Возвращает PSOPrecacheComponentData
```

<a id="sym-243271"></a>

## FFastGeoPrimitiveComponent::NeedsPSORecreate

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 121 · function

```
bool FFastGeoPrimitiveComponent::NeedsPSORecreate() const
```

AST · строки 121–121

```
121 Возвращает bCreatedWithPSOFallbackMaterial
```

<a id="sym-243272"></a>

## FFastGeoPrimitiveComponent::CheckPSOPrecachingAndBoostPriority

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 123 · prototype

```
bool FFastGeoPrimitiveComponent::CheckPSOPrecachingAndBoostPriority(EPSOPrecachePriority NewPSOPrecachePriority=EPSOPrecachePriority::High)
```

[Разбор связанной реализации](symbols-0245.md#sym-244023)

<a id="sym-243273"></a>

## FFastGeoPrimitiveComponent::GetMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 127 · prototype

```
UMaterialInterface * FFastGeoPrimitiveComponent::GetMaterial(int32 ElementIndex) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243274"></a>

## FFastGeoPrimitiveComponent::GetNumMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 128 · prototype

```
int32 FFastGeoPrimitiveComponent::GetNumMaterials() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243275"></a>

## FFastGeoPrimitiveComponent::GetUsedMaterialPropertyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 130 · prototype

```
FPrimitiveMaterialPropertyDescriptor FFastGeoPrimitiveComponent::GetUsedMaterialPropertyDesc(ERHIFeatureLevel::Type FeatureLevel) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244051)

<a id="sym-243276"></a>

## FFastGeoPrimitiveComponent::GetUsedMaterialPropertyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 131 · prototype

```
FPrimitiveMaterialPropertyDescriptor FFastGeoPrimitiveComponent::GetUsedMaterialPropertyDesc(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244052)

<a id="sym-243277"></a>

## FFastGeoPrimitiveComponent::IsNavigationRelevant

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 135 · prototype

```
bool FFastGeoPrimitiveComponent::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244040)

Комментарий исходника

```
~ Begin Navigation
```

<a id="sym-243278"></a>

## FFastGeoPrimitiveComponent::ShouldSkipNavigationDirtyAreaOnAddOrRemove

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 136 · function

```
bool FFastGeoPrimitiveComponent::ShouldSkipNavigationDirtyAreaOnAddOrRemove()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 136–136

```
136 Возвращает false
```

<a id="sym-243279"></a>

## FFastGeoPrimitiveComponent::GetNavigationBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 137 · prototype

```
FBox FFastGeoPrimitiveComponent::GetNavigationBounds() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244044)

<a id="sym-243280"></a>

## FFastGeoPrimitiveComponent::GetNavigationData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 138 · prototype

```
void FFastGeoPrimitiveComponent::GetNavigationData(FNavigationRelevantData & OutData) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244045)

<a id="sym-243281"></a>

## FFastGeoPrimitiveComponent::HasCustomNavigableGeometry

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 139 · prototype

```
EHasCustomNavigableGeometry::Type FFastGeoPrimitiveComponent::HasCustomNavigableGeometry() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244046)

<a id="sym-243282"></a>

## FFastGeoPrimitiveComponent::DoCustomNavigableGeometryExport

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 140 · function

```
bool FFastGeoPrimitiveComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 140–140

```
140 Возвращает true
```

<a id="sym-243283"></a>

## FFastGeoPrimitiveComponent::ReserveSurrogateInstanceBodyIndices

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 144 · prototype

```
void FFastGeoPrimitiveComponent::ReserveSurrogateInstanceBodyIndices(FFastGeoSurrogateBodyInstanceIndex & InOutNextAvailableInstanceBodyIndex)
```

[Разбор связанной реализации](symbols-0245.md#sym-244062)

<a id="sym-243284"></a>

## FFastGeoPrimitiveComponent::GetSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 148 · prototype

```
FPrimitiveSceneProxyDesc & FFastGeoPrimitiveComponent::GetSceneProxyDesc()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243285"></a>

## FFastGeoPrimitiveComponent::GetSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 149 · prototype

```
const FPrimitiveSceneProxyDesc & FFastGeoPrimitiveComponent::GetSceneProxyDesc() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243286"></a>

## FFastGeoPrimitiveComponent::InitializeSceneProxyDescFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 151 · prototype

```
void FFastGeoPrimitiveComponent::InitializeSceneProxyDescFromComponent(UActorComponent * Component)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243287"></a>

## FFastGeoPrimitiveComponent::ResetSceneProxyDescUnsupportedProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 152 · prototype

```
void FFastGeoPrimitiveComponent::ResetSceneProxyDescUnsupportedProperties()
```

[Разбор связанной реализации](symbols-0244.md#sym-243981)

<a id="sym-243288"></a>

## FFastGeoPrimitiveComponent::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 154 · prototype

```
void FFastGeoPrimitiveComponent::InitializeSceneProxyDescDynamicProperties()
```

[Разбор связанной реализации](symbols-0244.md#sym-243985)

<a id="sym-243289"></a>

## FFastGeoPrimitiveComponent::CreateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 155 · prototype

```
FPrimitiveSceneProxy * FFastGeoPrimitiveComponent::CreateSceneProxy(ESceneProxyCreationError * OutError)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243290"></a>

## FFastGeoPrimitiveComponent::BuildSceneDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 156 · prototype

```
FPrimitiveSceneDesc FFastGeoPrimitiveComponent::BuildSceneDesc()
```

[Разбор связанной реализации](symbols-0244.md#sym-243986)

<a id="sym-243291"></a>

## FFastGeoPrimitiveComponent::IsStaticPhysics

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 159 · prototype

```
bool FFastGeoPrimitiveComponent::IsStaticPhysics() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244047)

Комментарий исходника

```
~ Begin Physics
```

<a id="sym-243292"></a>

## FFastGeoPrimitiveComponent::IsMultiBodyOverlap

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 160 · prototype

```
bool FFastGeoPrimitiveComponent::IsMultiBodyOverlap() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244048)

<a id="sym-243293"></a>

## FFastGeoPrimitiveComponent::GetSourceObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 161 · prototype

```
UObject * FFastGeoPrimitiveComponent::GetSourceObject() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244049)

<a id="sym-243294"></a>

## FFastGeoPrimitiveComponent::GetCollisionObjectType

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 162 · prototype

```
ECollisionChannel FFastGeoPrimitiveComponent::GetCollisionObjectType() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244053)

<a id="sym-243295"></a>

## FFastGeoPrimitiveComponent::GetCollisionEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 163 · prototype

```
ECollisionEnabled::Type FFastGeoPrimitiveComponent::GetCollisionEnabled() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244054)

<a id="sym-243296"></a>

## FFastGeoPrimitiveComponent::GetPhysicsMaterialOverride

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 164 · prototype

```
UPhysicalMaterial * FFastGeoPrimitiveComponent::GetPhysicsMaterialOverride() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244057)

<a id="sym-243297"></a>

## FFastGeoPrimitiveComponent::GetCollisionResponseToChannel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 165 · prototype

```
ECollisionResponse FFastGeoPrimitiveComponent::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244050)

<a id="sym-243298"></a>

## FFastGeoPrimitiveComponent::GetPhysicsObjectById

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 166 · prototype

```
Chaos::FPhysicsObject * FFastGeoPrimitiveComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244055)

<a id="sym-243299"></a>

## FFastGeoPrimitiveComponent::GetAllPhysicsObjects

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 167 · prototype

```
TArray<Chaos::FPhysicsObject * > FFastGeoPrimitiveComponent::GetAllPhysicsObjects() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244056)

<a id="sym-243300"></a>

## FFastGeoPrimitiveComponent::GetBodyInstance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 168 · prototype

```
FBodyInstance * FFastGeoPrimitiveComponent::GetBodyInstance(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244058)

<a id="sym-243301"></a>

## FFastGeoPrimitiveComponent::GetPhysicalMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 171 · function

```
UPhysicalMaterial * FFastGeoPrimitiveComponent::GetPhysicalMaterial() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 171–171

```
171 Возвращает nullptr
```

<a id="sym-243302"></a>

## FFastGeoPrimitiveComponent::CollectPSOPrecacheData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 198 · function

```
void FFastGeoPrimitiveComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-243303"></a>

## FFastGeoPrimitiveComponent::SetupPrecachePSOParams

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 199 · prototype

```
void FFastGeoPrimitiveComponent::SetupPrecachePSOParams(FPSOPrecacheParams & Params)
```

[Разбор связанной реализации](symbols-0245.md#sym-244024)

<a id="sym-243304"></a>

## FFastGeoPrimitiveComponent::UsePSOPrecacheFallbackMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoPrimitiveComponent.h, строка 210 · prototype

```
bool FFastGeoPrimitiveComponent::UsePSOPrecacheFallbackMaterial() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244021)

<a id="sym-243305"></a>

## FFastGeoProceduralISMComponent::FFastGeoProceduralISMComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 21 · prototype

```
FFastGeoProceduralISMComponent::FFastGeoProceduralISMComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0245.md#sym-244063)

<a id="sym-243306"></a>

## FFastGeoProceduralISMComponent::~FFastGeoProceduralISMComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 22 · prototype

```
FFastGeoProceduralISMComponent::~FFastGeoProceduralISMComponent()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243307"></a>

## FFastGeoProceduralISMComponent::InitializeFromComponentDescriptor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 24 · prototype

```
void FFastGeoProceduralISMComponent::InitializeFromComponentDescriptor(const FProceduralISMComponentDescriptor & InDescriptor)
```

[Разбор связанной реализации](symbols-0245.md#sym-244064)

<a id="sym-243308"></a>

## FFastGeoProceduralISMComponent::SetSpatialHashes

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 27 · prototype

```
void FFastGeoProceduralISMComponent::SetSpatialHashes(TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem> && InSpatialHashes)
```

[Разбор связанной реализации](symbols-0245.md#sym-244065)

Комментарий исходника

```
Set spatial hashes which provide bounds for sub-ranges of instances within this primitive, enabling early CPU culling.
```

<a id="sym-243309"></a>

## FFastGeoProceduralISMComponent::SetHitProxyTargetActor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 34 · prototype

```
void FFastGeoProceduralISMComponent::SetHitProxyTargetActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0245.md#sym-244068)

Комментарий исходника

```
Sets an actor to use as the hit proxy target when this component is clicked in the editor.
 If set, clicking this primitive in the editor will select InActor instead of the container.
 Must be called before Register().
```

<a id="sym-243310"></a>

## FFastGeoProceduralISMComponent::UpdateEditorSelectionState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 36 · prototype

```
void FFastGeoProceduralISMComponent::UpdateEditorSelectionState()
```

[Разбор связанной реализации](symbols-0245.md#sym-244069)

<a id="sym-243311"></a>

## FFastGeoProceduralISMComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 40 · prototype

```
void FFastGeoProceduralISMComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0245.md#sym-244066)

Комментарий исходника

```
~ Begin FFastGeoComponent Interface
```

<a id="sym-243312"></a>

## FFastGeoProceduralISMComponent::GetSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 45 · function

```
FPrimitiveSceneProxyDesc & FFastGeoProceduralISMComponent::GetSceneProxyDesc()
```

Границы Ctags · строки 45–45

```
45 Возвращает SceneProxyDesc
```

<a id="sym-243313"></a>

## FFastGeoProceduralISMComponent::GetSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 46 · function

```
const FPrimitiveSceneProxyDesc & FFastGeoProceduralISMComponent::GetSceneProxyDesc() const
```

Границы Ctags · строки 46–46

```
46 Возвращает SceneProxyDesc
```

<a id="sym-243314"></a>

## FFastGeoProceduralISMComponent::BuildSceneDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 47 · prototype

```
FPrimitiveSceneDesc FFastGeoProceduralISMComponent::BuildSceneDesc()
```

[Разбор связанной реализации](symbols-0245.md#sym-244067)

<a id="sym-243315"></a>

## FFastGeoProceduralISMComponent::IsNavigationRelevant

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 48 · function

```
bool FFastGeoProceduralISMComponent::IsNavigationRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-243316"></a>

## FFastGeoProceduralISMComponent::ResetSceneProxyDescUnsupportedProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 50 · prototype

```
void FFastGeoProceduralISMComponent::ResetSceneProxyDescUnsupportedProperties()
```

[Разбор связанной реализации](symbols-0245.md#sym-244071)

<a id="sym-243317"></a>

## FFastGeoProceduralISMComponent::CreateMeshHitProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 51 · prototype

```
HHitProxy * FFastGeoProceduralISMComponent::CreateMeshHitProxy(int32 SectionIndex,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0245.md#sym-244070)

<a id="sym-243318"></a>

## FFastGeoProceduralISMComponent::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 53 · prototype

```
void FFastGeoProceduralISMComponent::InitializeSceneProxyDescDynamicProperties()
```

[Разбор связанной реализации](symbols-0245.md#sym-244073)

<a id="sym-243319"></a>

## FFastGeoProceduralISMComponent::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 54 · prototype

```
void FFastGeoProceduralISMComponent::ApplyWorldTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0245.md#sym-244074)

<a id="sym-243320"></a>

## FFastGeoProceduralISMComponent::CreatePrimitiveHitProxies

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 55 · prototype

```
HHitProxy * FFastGeoProceduralISMComponent::CreatePrimitiveHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-0245.md#sym-244072)

<a id="sym-243321"></a>

## FFastGeoProceduralISMComponent::GetStaticMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 59 · function

```
FStaticMeshSceneProxyDesc & FFastGeoProceduralISMComponent::GetStaticMeshSceneProxyDesc()
```

Границы Ctags · строки 59–59

```
59 Возвращает SceneProxyDesc
```

<a id="sym-243322"></a>

## FFastGeoProceduralISMComponent::GetStaticMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 60 · function

```
const FStaticMeshSceneProxyDesc & FFastGeoProceduralISMComponent::GetStaticMeshSceneProxyDesc() const
```

Границы Ctags · строки 60–60

```
60 Возвращает SceneProxyDesc
```

<a id="sym-243323"></a>

## FFastGeoProceduralISMComponent::CreateStaticMeshSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 61 · prototype

```
FPrimitiveSceneProxy * FFastGeoProceduralISMComponent::CreateStaticMeshSceneProxy(const Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

[Разбор связанной реализации](symbols-0245.md#sym-244076)

<a id="sym-243324"></a>

## FFastGeoProceduralISMComponent::CollectPSOPrecacheData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 63 · prototype

```
void FFastGeoProceduralISMComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-0245.md#sym-244077)

<a id="sym-243325"></a>

## FFastGeoProceduralISMComponent::BuildInstanceData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoProceduralISMComponent.h, строка 67 · prototype

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> & FFastGeoProceduralISMComponent::BuildInstanceData()
```

[Разбор связанной реализации](symbols-0245.md#sym-244075)

<a id="sym-243326"></a>

## FFastGeoRectLightComponent::FFastGeoRectLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRectLightComponent.h, строка 16 · prototype

```
FFastGeoRectLightComponent::FFastGeoRectLightComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0245.md#sym-244078)

<a id="sym-243327"></a>

## FFastGeoRectLightComponent::~FFastGeoRectLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRectLightComponent.h, строка 17 · prototype

```
FFastGeoRectLightComponent::~FFastGeoRectLightComponent()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243328"></a>

## FFastGeoRectLightComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRectLightComponent.h, строка 21 · prototype

```
void FFastGeoRectLightComponent::InitializeFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0245.md#sym-244079)

<a id="sym-243329"></a>

## FFastGeoRectLightComponent::CreateTypedSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRectLightComponent.h, строка 27 · prototype

```
FLightSceneProxy * FFastGeoRectLightComponent::CreateTypedSceneProxy()
```

[Разбор связанной реализации](symbols-0245.md#sym-244080)

Комментарий исходника

```
~ Begin FFastGeoLightComponent interface
```

<a id="sym-243330"></a>

## FFastGeoRectLightComponent::GetLocalLightSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRectLightComponent.h, строка 31 · function

```
FLocalLightSceneProxyDesc & FFastGeoRectLightComponent::GetLocalLightSceneProxyDesc()
```

Границы Ctags · строки 31–31

```
31 Возвращает SceneProxyDesc
```

<a id="sym-243331"></a>

## FFastGeoRectLightComponent::GetLocalLightSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRectLightComponent.h, строка 32 · function

```
const FLocalLightSceneProxyDesc & FFastGeoRectLightComponent::GetLocalLightSceneProxyDesc() const
```

Границы Ctags · строки 32–32

```
32 Возвращает SceneProxyDesc
```

<a id="sym-243332"></a>

## FFastGeoRegisteredComponent::FFastGeoRegisteredComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRegisteredComponent.h, строка 11 · function

```
FFastGeoRegisteredComponent::FFastGeoRegisteredComponent(FFastGeoComponent * InComponent)
```

AST · строки 11–17

```
12 Инициализирует — : Component(InComponent)
14 Вызывает check(InComponent)
15 Вызывает check(InComponent->GetOwnerContainer())
16 Записывает в RegistrationEpoch значение InComponent->GetOwnerContainer()->RegistrationEpoch
```

<a id="sym-243333"></a>

## FFastGeoRegisteredComponent::TryGetRegistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRegisteredComponent.h, строка 21 · function

```
T * FFastGeoRegisteredComponent::TryGetRegistered() const
```

AST · строки 21–35

```
23 Если (T* ComponentPtr = Component.Get<T>())
25   Объявляет — UFastGeoContainer* Container = ComponentPtr->GetOwnerContainer();
26   Если (Container && Container->GetWorld() && (Container->IsRegistered() || Container->IsRegistering()) && (Container->RegistrationEpoch == RegistrationEpoch))
31     Возвращает ComponentPtr
34 Возвращает nullptr
```

<a id="sym-243334"></a>

## FFastGeoRegisteredComponent::operator ==

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRegisteredComponent.h, строка 37 · function

```
bool FFastGeoRegisteredComponent::operator ==(const FFastGeoRegisteredComponent & Other) const
```

AST · строки 37–40

```
39 Возвращает Component == Other.Component && RegistrationEpoch == Other.RegistrationEpoch
```

<a id="sym-243335"></a>

## TFastGeoRenderStateBatch::TFastGeoRenderStateBatch

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRenderStateUtils.h, строка 20 · function

```
TFastGeoRenderStateBatch::TFastGeoRenderStateBatch()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Reset()
```

<a id="sym-243336"></a>

## TFastGeoRenderStateBatch::Reset

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRenderStateUtils.h, строка 25 · function

```
void TFastGeoRenderStateBatch::Reset()
```

AST · строки 25–32

```
27 Вызывает ComponentsToProcess.Reset()
28 Записывает в NumToProcess значение 0
29 Записывает в NumProcessed значение 0
30 Записывает в TotalNumProcessed значение 0
31 Записывает в bIsInBlockingWait значение false
```

<a id="sym-243337"></a>

## TFastGeoRenderStateBatch::IsCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRenderStateUtils.h, строка 34 · function

```
bool TFastGeoRenderStateBatch::IsCompleted() const
```

AST · строки 34–37

```
36 Возвращает TotalNumProcessed >= ComponentsToProcess.Num()
```

<a id="sym-243338"></a>

## FastGeo::AdvanceRenderStateBudgeted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRenderStateUtils.h, строка 56 · function

```
bool FastGeo::AdvanceRenderStateBudgeted(TFastGeoRenderStateBatch<T> & State,const UE::FTimeout & Timeout,FWorkFn && WorkFn)
```

AST · строки 56–105

```
58 Вызывает check(IsInGameThread())
60 Если (State.IsCompleted())
62   Возвращает true
65 Если (Timeout.IsExpired())
67   Возвращает false
70 Объявляет — std::atomic<int32> NextIndex{ 0 };
71 Объявляет — std::atomic<int32> NumProcessed{ 0 };
72 Объявляет — static constexpr int32 MinElementsPerTask = 8;
73 Объявляет — const int32 NumRemaining = State.NumToProcess;
74 Объявляет — const int32 StartIndex = State.TotalNumProcessed;
75 Объявляет — const int32 NumWorkers = FTaskGraphInterface::Get().GetNumWorkerThreads();
76 Объявляет — const int32 NumTasks = FMath::Clamp(FMath::DivideAndRoundUp(NumRemaining, MinElementsPerTask), 1, NumWorkers);
78 Вызывает ParallelFor(NumTasks, [&](int32 TaskIndex) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); while (true) { if (Timeout.IsExpired()) { return; } const int32 LocalIndex = NextIndex.fetch_add(1, std::memory_order_relaxed); if (LocalIndex >= NumRemaining) { return; } T& Component = State.ComponentsToProcess[StartIndex + LocalIndex]; WorkFn(Component); NumProcessed.fetch_add(1, std::memory_order_relaxed); } })
101 Записывает в State.NumProcessed значение NumProcessed.load(std::memory_order_relaxed)
102 Обновляет State.TotalNumProcessed операцией += с State.NumProcessed
103 Записывает в State.NumToProcess значение State.ComponentsToProcess.Num() - State.TotalNumProcessed
104 Возвращает State.IsCompleted()
```

<a id="sym-243339"></a>

## FastGeo::AdvanceRenderStateBudgeted::__anon5fa199b40102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoRenderStateUtils.h, строка 79 · function

```
FastGeo::AdvanceRenderStateBudgeted::__anon5fa199b40102(int32 TaskIndex)
```

Лямбда AST · строки 79–99

```
78 Захват лямбды — [&]
80 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
81 Цикл с условием — while (true)
83   Если (Timeout.IsExpired())
85     Завершает вызов без значения
88   Объявляет — const int32 LocalIndex = NextIndex.fetch_add(1, std::memory_order_relaxed);
89   Если (LocalIndex >= NumRemaining)
91     Завершает вызов без значения
94   Объявляет — T& Component = State.ComponentsToProcess[StartIndex + LocalIndex];
95   Вызывает WorkFn(Component)
97   Вызывает NumProcessed.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-243340"></a>

## FFastGeoSkinnedMeshComponentBase::FFastGeoSkinnedMeshComponentBase

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 23 · prototype

```
FFastGeoSkinnedMeshComponentBase::FFastGeoSkinnedMeshComponentBase(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0245.md#sym-244081)

<a id="sym-243341"></a>

## FFastGeoSkinnedMeshComponentBase::~FFastGeoSkinnedMeshComponentBase

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 24 · prototype

```
FFastGeoSkinnedMeshComponentBase::~FFastGeoSkinnedMeshComponentBase()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243342"></a>

## FFastGeoSkinnedMeshComponentBase::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 27 · prototype

```
void FFastGeoSkinnedMeshComponentBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0245.md#sym-244082)

Комментарий исходника

```
~ Begin FFastGeoComponent interface
```

<a id="sym-243343"></a>

## FFastGeoSkinnedMeshComponentBase::GetBodySetup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 28 · prototype

```
UBodySetup * FFastGeoSkinnedMeshComponentBase::GetBodySetup() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244083)

<a id="sym-243344"></a>

## FFastGeoSkinnedMeshComponentBase::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 30 · prototype

```
void FFastGeoSkinnedMeshComponentBase::InitializeFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0245.md#sym-244085)

<a id="sym-243345"></a>

## FFastGeoSkinnedMeshComponentBase::ForEachMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 35 · prototype

```
void FFastGeoSkinnedMeshComponentBase::ForEachMaterial(TFunctionRef<void (UMaterialInterface *,bool bIsNaniteOverride)> Func) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244092)

Комментарий исходника

```
~ Begin FFastGeoPrimitiveComponent interface
```

<a id="sym-243346"></a>

## FFastGeoSkinnedMeshComponentBase::GetMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 36 · prototype

```
UMaterialInterface * FFastGeoSkinnedMeshComponentBase::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244094)

<a id="sym-243347"></a>

## FFastGeoSkinnedMeshComponentBase::GetNumMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 37 · prototype

```
int32 FFastGeoSkinnedMeshComponentBase::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244095)

<a id="sym-243348"></a>

## FFastGeoSkinnedMeshComponentBase::GetUsedMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 38 · prototype

```
void FFastGeoSkinnedMeshComponentBase::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244096)

<a id="sym-243349"></a>

## FFastGeoSkinnedMeshComponentBase::InitializeSceneProxyDescFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 44 · prototype

```
void FFastGeoSkinnedMeshComponentBase::InitializeSceneProxyDescFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0245.md#sym-244084)

<a id="sym-243350"></a>

## FFastGeoSkinnedMeshComponentBase::ResetSceneProxyDescUnsupportedProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 45 · prototype

```
void FFastGeoSkinnedMeshComponentBase::ResetSceneProxyDescUnsupportedProperties()
```

[Разбор связанной реализации](symbols-0245.md#sym-244086)

<a id="sym-243351"></a>

## FFastGeoSkinnedMeshComponentBase::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 47 · prototype

```
void FFastGeoSkinnedMeshComponentBase::InitializeSceneProxyDescDynamicProperties()
```

[Разбор связанной реализации](symbols-0245.md#sym-244087)

<a id="sym-243352"></a>

## FFastGeoSkinnedMeshComponentBase::CreateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 48 · prototype

```
FPrimitiveSceneProxy * FFastGeoSkinnedMeshComponentBase::CreateSceneProxy(ESceneProxyCreationError * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0245.md#sym-244088)

<a id="sym-243353"></a>

## FFastGeoSkinnedMeshComponentBase::DestroyRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 49 · prototype

```
void FFastGeoSkinnedMeshComponentBase::DestroyRenderState(FFastGeoDestroyRenderStateContext * Context)
```

[Разбор связанной реализации](symbols-0245.md#sym-244091)

<a id="sym-243354"></a>

## FFastGeoSkinnedMeshComponentBase::GetOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 53 · prototype

```
UMaterialInterface * FFastGeoSkinnedMeshComponentBase::GetOverlayMaterial() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244097)

Комментарий исходника

```
~ Begin FastGeoMeshComponent interface
```

<a id="sym-243355"></a>

## FFastGeoSkinnedMeshComponentBase::GetComponentMaterialSlotsOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 54 · prototype

```
const TArray<TObjectPtr<UMaterialInterface>> & FFastGeoSkinnedMeshComponentBase::GetComponentMaterialSlotsOverlayMaterial() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244098)

<a id="sym-243356"></a>

## FFastGeoSkinnedMeshComponentBase::GetDefaultMaterialSlotsOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 55 · prototype

```
void FFastGeoSkinnedMeshComponentBase::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & AssetMaterialSlotOverlayMaterials) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244099)

<a id="sym-243357"></a>

## FFastGeoSkinnedMeshComponentBase::CreateMeshObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 59 · prototype

```
FSkeletalMeshObject * FFastGeoSkinnedMeshComponentBase::CreateMeshObject()
```

[Разбор связанной реализации](symbols-0245.md#sym-244101)

Комментарий исходника

```
~ Begin FastGeoSkinnedMeshComponent interface
```

<a id="sym-243358"></a>

## FFastGeoSkinnedMeshComponentBase::GetSkinnedMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 60 · prototype

```
FSkinnedMeshSceneProxyDesc & FFastGeoSkinnedMeshComponentBase::GetSkinnedMeshSceneProxyDesc()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243359"></a>

## FFastGeoSkinnedMeshComponentBase::GetSkinnedMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 61 · prototype

```
const FSkinnedMeshSceneProxyDesc & FFastGeoSkinnedMeshComponentBase::GetSkinnedMeshSceneProxyDesc() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243360"></a>

## FFastGeoSkinnedMeshComponentBase::AllocateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 62 · prototype

```
FPrimitiveSceneProxy * FFastGeoSkinnedMeshComponentBase::AllocateSceneProxy()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243361"></a>

## FFastGeoSkinnedMeshComponentBase::UpdateSkinning

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 66 · prototype

```
void FFastGeoSkinnedMeshComponentBase::UpdateSkinning()
```

[Разбор связанной реализации](symbols-0245.md#sym-244102)

Комментарий исходника

```
Default implementation builds ref-pose DynamicData and calls RunMeshObjectUpdate. Paths
 whose FSkeletalMeshObject consumes only LODIndex (e.g. the instanced path) override this
 to skip the ref-pose fill.
```

<a id="sym-243362"></a>

## FFastGeoSkinnedMeshComponentBase::RunMeshObjectUpdate

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 72 · prototype

```
void FFastGeoSkinnedMeshComponentBase::RunMeshObjectUpdate(FSkinnedMeshSceneProxyDynamicData & InOutDynamicData)
```

[Разбор связанной реализации](symbols-0245.md#sym-244103)

Комментарий исходника

```
Shared MeshObject->Update plumbing: LOD compute + clamp + asset/render-data validation +
 the Update call itself. Callers provide a pre-built DynamicData; this routine fills in
 the LOD index and does the safety guards.
```

<a id="sym-243363"></a>

## FFastGeoSkinnedMeshComponentBase::CalcMeshBound

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 74 · prototype

```
FBoxSphereBounds FFastGeoSkinnedMeshComponentBase::CalcMeshBound(const FVector3f & InRootOffset,bool bInUsePhysicsAsset,const FTransform & InLocalToWorld) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244100)

<a id="sym-243364"></a>

## FFastGeoSkinnedMeshComponentBase::GetSkinnedAsset

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 75 · function

```
USkinnedAsset * FFastGeoSkinnedMeshComponentBase::GetSkinnedAsset() const
```

AST · строки 75–75

```
75 Возвращает GetSkinnedMeshSceneProxyDesc().GetSkinnedAsset()
```

<a id="sym-243365"></a>

## FFastGeoSkinnedMeshComponentBase::GetMeshObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 76 · function

```
FSkeletalMeshObject * FFastGeoSkinnedMeshComponentBase::GetMeshObject()
```

AST · строки 76–76

```
76 Возвращает MeshObject
```

<a id="sym-243366"></a>

## FFastGeoSkinnedMeshComponentBase::GetMeshObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 77 · function

```
const FSkeletalMeshObject * FFastGeoSkinnedMeshComponentBase::GetMeshObject() const
```

AST · строки 77–77

```
77 Возвращает MeshObject
```

<a id="sym-243367"></a>

## FFastGeoSkinnedMeshComponentBase::DestroyMeshObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 78 · prototype

```
void FFastGeoSkinnedMeshComponentBase::DestroyMeshObject()
```

[Разбор связанной реализации](symbols-0245.md#sym-244089)

<a id="sym-243368"></a>

## FFastGeoSkinnedMeshComponentBase::IsDisallowNanite

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 80 · function

```
bool FFastGeoSkinnedMeshComponentBase::IsDisallowNanite() const
```

AST · строки 80–80

```
80 Возвращает GetSkinnedMeshSceneProxyDesc().IsDisallowNanite()
```

<a id="sym-243369"></a>

## FFastGeoSkinnedMeshComponentBase::IsForceDisableNanite

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 81 · function

```
bool FFastGeoSkinnedMeshComponentBase::IsForceDisableNanite() const
```

AST · строки 81–81

```
81 Возвращает GetSkinnedMeshSceneProxyDesc().IsForceDisableNanite()
```

<a id="sym-243370"></a>

## FFastGeoSkinnedMeshComponentBase::GetPhysicsAsset

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 84 · function

```
UPhysicsAsset * FFastGeoSkinnedMeshComponentBase::GetPhysicsAsset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 84–84

```
84 Возвращает nullptr
```

<a id="sym-243371"></a>

## FFastGeoSkinnedMeshComponentBase::GetPredictedLODLevel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 85 · function

```
int32 FFastGeoSkinnedMeshComponentBase::GetPredictedLODLevel() const
```

AST · строки 85–85

```
85 Возвращает 0
```

<a id="sym-243372"></a>

## FFastGeoSkinnedMeshComponent::FFastGeoSkinnedMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 111 · prototype

```
FFastGeoSkinnedMeshComponent::FFastGeoSkinnedMeshComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0245.md#sym-244104)

<a id="sym-243373"></a>

## FFastGeoSkinnedMeshComponent::~FFastGeoSkinnedMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 112 · prototype

```
FFastGeoSkinnedMeshComponent::~FFastGeoSkinnedMeshComponent()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243374"></a>

## FFastGeoSkinnedMeshComponent::GetSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 116 · function

```
FPrimitiveSceneProxyDesc & FFastGeoSkinnedMeshComponent::GetSceneProxyDesc()
```

Границы Ctags · строки 116–116

```
116 Возвращает SceneProxyDesc
```

<a id="sym-243375"></a>

## FFastGeoSkinnedMeshComponent::GetSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 117 · function

```
const FPrimitiveSceneProxyDesc & FFastGeoSkinnedMeshComponent::GetSceneProxyDesc() const
```

Границы Ctags · строки 117–117

```
117 Возвращает SceneProxyDesc
```

<a id="sym-243376"></a>

## FFastGeoSkinnedMeshComponent::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 118 · prototype

```
void FFastGeoSkinnedMeshComponent::ApplyWorldTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0245.md#sym-244106)

<a id="sym-243377"></a>

## FFastGeoSkinnedMeshComponent::GetSkinnedMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 122 · function

```
FSkinnedMeshSceneProxyDesc & FFastGeoSkinnedMeshComponent::GetSkinnedMeshSceneProxyDesc()
```

Границы Ctags · строки 122–122

```
122 Возвращает SceneProxyDesc
```

<a id="sym-243378"></a>

## FFastGeoSkinnedMeshComponent::GetSkinnedMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 123 · function

```
const FSkinnedMeshSceneProxyDesc & FFastGeoSkinnedMeshComponent::GetSkinnedMeshSceneProxyDesc() const
```

Границы Ctags · строки 123–123

```
123 Возвращает SceneProxyDesc
```

<a id="sym-243379"></a>

## FFastGeoSkinnedMeshComponent::AllocateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSkinnedMeshComponent.h, строка 124 · prototype

```
FPrimitiveSceneProxy * FFastGeoSkinnedMeshComponent::AllocateSceneProxy()
```

[Разбор связанной реализации](symbols-0245.md#sym-244105)

<a id="sym-243380"></a>

## FFastGeoSpotLightComponent::FFastGeoSpotLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSpotLightComponent.h, строка 16 · prototype

```
FFastGeoSpotLightComponent::FFastGeoSpotLightComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0245.md#sym-244107)

<a id="sym-243381"></a>

## FFastGeoSpotLightComponent::~FFastGeoSpotLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSpotLightComponent.h, строка 17 · prototype

```
FFastGeoSpotLightComponent::~FFastGeoSpotLightComponent()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243382"></a>

## FFastGeoSpotLightComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSpotLightComponent.h, строка 21 · prototype

```
void FFastGeoSpotLightComponent::InitializeFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0245.md#sym-244108)

<a id="sym-243383"></a>

## FFastGeoSpotLightComponent::CreateTypedSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSpotLightComponent.h, строка 27 · prototype

```
FLightSceneProxy * FFastGeoSpotLightComponent::CreateTypedSceneProxy()
```

[Разбор связанной реализации](symbols-0245.md#sym-244109)

Комментарий исходника

```
~ Begin FFastGeoLightComponent interface
```

<a id="sym-243384"></a>

## FFastGeoSpotLightComponent::GetPointLightSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSpotLightComponent.h, строка 31 · function

```
FPointLightSceneProxyDesc & FFastGeoSpotLightComponent::GetPointLightSceneProxyDesc()
```

Границы Ctags · строки 31–31

```
31 Возвращает SceneProxyDesc
```

<a id="sym-243385"></a>

## FFastGeoSpotLightComponent::GetPointLightSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSpotLightComponent.h, строка 32 · function

```
const FPointLightSceneProxyDesc & FFastGeoSpotLightComponent::GetPointLightSceneProxyDesc() const
```

Границы Ctags · строки 32–32

```
32 Возвращает SceneProxyDesc
```

<a id="sym-243386"></a>

## FFastGeoStaticMeshComponentBase::FFastGeoStaticMeshComponentBase

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 30 · prototype

```
FFastGeoStaticMeshComponentBase::FFastGeoStaticMeshComponentBase(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0245.md#sym-244110)

<a id="sym-243387"></a>

## FFastGeoStaticMeshComponentBase::~FFastGeoStaticMeshComponentBase

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 31 · prototype

```
FFastGeoStaticMeshComponentBase::~FFastGeoStaticMeshComponentBase()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243388"></a>

## FFastGeoStaticMeshComponentBase::GetCollisionResponseToChannels

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 33 · prototype

```
const FCollisionResponseContainer & FFastGeoStaticMeshComponentBase::GetCollisionResponseToChannels() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244131)

<a id="sym-243389"></a>

## FFastGeoStaticMeshComponentBase::GetNaniteAuditMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 34 · prototype

```
UMaterialInterface * FFastGeoStaticMeshComponentBase::GetNaniteAuditMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244125)

<a id="sym-243390"></a>

## FFastGeoStaticMeshComponentBase::GetNaniteResources

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 35 · prototype

```
const Nanite::FResources * FFastGeoStaticMeshComponentBase::GetNaniteResources() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244115)

<a id="sym-243391"></a>

## FFastGeoStaticMeshComponentBase::HasValidNaniteData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 36 · prototype

```
bool FFastGeoStaticMeshComponentBase::HasValidNaniteData() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244132)

<a id="sym-243392"></a>

## FFastGeoStaticMeshComponentBase::UseNaniteOverrideMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 37 · prototype

```
bool FFastGeoStaticMeshComponentBase::UseNaniteOverrideMaterials(bool bDoingMaterialAudit) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244128)

<a id="sym-243393"></a>

## FFastGeoStaticMeshComponentBase::ShouldCreateNaniteProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 38 · prototype

```
bool FFastGeoStaticMeshComponentBase::ShouldCreateNaniteProxy(Nanite::FMaterialAudit * OutNaniteMaterials) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244129)

<a id="sym-243394"></a>

## FFastGeoStaticMeshComponentBase::AdditionalStatObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 39 · prototype

```
UObject const * FFastGeoStaticMeshComponentBase::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244145)

<a id="sym-243395"></a>

## FFastGeoStaticMeshComponentBase::IsReverseCulling

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 40 · prototype

```
bool FFastGeoStaticMeshComponentBase::IsReverseCulling() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244147)

<a id="sym-243396"></a>

## FFastGeoStaticMeshComponentBase::IsDisallowNanite

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 41 · prototype

```
bool FFastGeoStaticMeshComponentBase::IsDisallowNanite() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244148)

<a id="sym-243397"></a>

## FFastGeoStaticMeshComponentBase::IsForceDisableNanite

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 42 · prototype

```
bool FFastGeoStaticMeshComponentBase::IsForceDisableNanite() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244149)

<a id="sym-243398"></a>

## FFastGeoStaticMeshComponentBase::IsForceNaniteForMasked

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 43 · prototype

```
bool FFastGeoStaticMeshComponentBase::IsForceNaniteForMasked() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244150)

<a id="sym-243399"></a>

## FFastGeoStaticMeshComponentBase::GetForcedLodModel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 44 · prototype

```
int32 FFastGeoStaticMeshComponentBase::GetForcedLodModel() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244151)

<a id="sym-243400"></a>

## FFastGeoStaticMeshComponentBase::GetOverrideMinLOD

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 45 · prototype

```
bool FFastGeoStaticMeshComponentBase::GetOverrideMinLOD() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244152)

<a id="sym-243401"></a>

## FFastGeoStaticMeshComponentBase::GetMinLOD

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 46 · prototype

```
int32 FFastGeoStaticMeshComponentBase::GetMinLOD() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244153)

<a id="sym-243402"></a>

## FFastGeoStaticMeshComponentBase::GetForceNaniteForMasked

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 47 · prototype

```
bool FFastGeoStaticMeshComponentBase::GetForceNaniteForMasked() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244154)

<a id="sym-243403"></a>

## FFastGeoStaticMeshComponentBase::GetWorldPositionOffsetDisableDistance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 48 · prototype

```
int32 FFastGeoStaticMeshComponentBase::GetWorldPositionOffsetDisableDistance() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244155)

<a id="sym-243404"></a>

## FFastGeoStaticMeshComponentBase::GetNanitePixelProgrammableDistance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 49 · prototype

```
float FFastGeoStaticMeshComponentBase::GetNanitePixelProgrammableDistance() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244156)

<a id="sym-243405"></a>

## FFastGeoStaticMeshComponentBase::EvaluateWorldPositionOffsetInRayTracing

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 50 · prototype

```
bool FFastGeoStaticMeshComponentBase::EvaluateWorldPositionOffsetInRayTracing() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244157)

<a id="sym-243406"></a>

## FFastGeoStaticMeshComponentBase::IsDisplayNaniteFallbackMesh

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 52 · prototype

```
bool FFastGeoStaticMeshComponentBase::IsDisplayNaniteFallbackMesh() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244158)

<a id="sym-243407"></a>

## FFastGeoStaticMeshComponentBase::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 56 · prototype

```
void FFastGeoStaticMeshComponentBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0245.md#sym-244111)

Комментарий исходника

```
~ Begin FFastGeoComponent interface
```

<a id="sym-243408"></a>

## FFastGeoStaticMeshComponentBase::InitializeDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 57 · prototype

```
void FFastGeoStaticMeshComponentBase::InitializeDynamicProperties()
```

[Разбор связанной реализации](symbols-0245.md#sym-244112)

<a id="sym-243409"></a>

## FFastGeoStaticMeshComponentBase::GetBodySetup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 58 · prototype

```
UBodySetup * FFastGeoStaticMeshComponentBase::GetBodySetup() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244116)

<a id="sym-243410"></a>

## FFastGeoStaticMeshComponentBase::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 60 · prototype

```
void FFastGeoStaticMeshComponentBase::InitializeFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0245.md#sym-244134)

<a id="sym-243411"></a>

## FFastGeoStaticMeshComponentBase::OnMeshRebuild

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 66 · function

```
void FFastGeoStaticMeshComponentBase::OnMeshRebuild(bool bRenderDataChanged)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-243412"></a>

## FFastGeoStaticMeshComponentBase::PreStaticMeshCompilation

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 67 · function

```
void FFastGeoStaticMeshComponentBase::PreStaticMeshCompilation()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-243413"></a>

## FFastGeoStaticMeshComponentBase::PostStaticMeshCompilation

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 68 · function

```
void FFastGeoStaticMeshComponentBase::PostStaticMeshCompilation()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-243414"></a>

## FFastGeoStaticMeshComponentBase::GetStaticMesh

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 70 · prototype

```
UStaticMesh * FFastGeoStaticMeshComponentBase::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244143)

<a id="sym-243415"></a>

## FFastGeoStaticMeshComponentBase::GetPrimitiveComponentInterface

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 71 · prototype

```
IPrimitiveComponent * FFastGeoStaticMeshComponentBase::GetPrimitiveComponentInterface()
```

[Разбор связанной реализации](symbols-0245.md#sym-244144)

<a id="sym-243416"></a>

## FFastGeoStaticMeshComponentBase::IsNavigationRelevant

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 75 · prototype

```
bool FFastGeoStaticMeshComponentBase::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244118)

Комментарий исходника

```
~ Begin FFastGeoPrimitiveComponent interface
```

<a id="sym-243417"></a>

## FFastGeoStaticMeshComponentBase::GetNavigationBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 76 · prototype

```
FBox FFastGeoStaticMeshComponentBase::GetNavigationBounds() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244119)

<a id="sym-243418"></a>

## FFastGeoStaticMeshComponentBase::GetNavigationData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 77 · prototype

```
void FFastGeoStaticMeshComponentBase::GetNavigationData(FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244120)

<a id="sym-243419"></a>

## FFastGeoStaticMeshComponentBase::DoCustomNavigableGeometryExport

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 78 · prototype

```
bool FFastGeoStaticMeshComponentBase::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244121)

<a id="sym-243420"></a>

## FFastGeoStaticMeshComponentBase::ForEachMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 79 · prototype

```
void FFastGeoStaticMeshComponentBase::ForEachMaterial(TFunctionRef<void (UMaterialInterface *,bool bIsNaniteOverride)> Func) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244126)

<a id="sym-243421"></a>

## FFastGeoStaticMeshComponentBase::GetMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 80 · prototype

```
UMaterialInterface * FFastGeoStaticMeshComponentBase::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244124)

<a id="sym-243422"></a>

## FFastGeoStaticMeshComponentBase::GetNumMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 81 · prototype

```
int32 FFastGeoStaticMeshComponentBase::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244123)

<a id="sym-243423"></a>

## FFastGeoStaticMeshComponentBase::GetUsedMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 82 · prototype

```
void FFastGeoStaticMeshComponentBase::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244140)

<a id="sym-243424"></a>

## FFastGeoStaticMeshComponentBase::NotifyRenderStateChanged

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 84 · prototype

```
void FFastGeoStaticMeshComponentBase::NotifyRenderStateChanged()
```

[Разбор связанной реализации](symbols-0245.md#sym-244117)

<a id="sym-243425"></a>

## FFastGeoStaticMeshComponentBase::InitializeSceneProxyDescFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 91 · prototype

```
void FFastGeoStaticMeshComponentBase::InitializeSceneProxyDescFromComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0245.md#sym-244133)

<a id="sym-243426"></a>

## FFastGeoStaticMeshComponentBase::ResetSceneProxyDescUnsupportedProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 92 · prototype

```
void FFastGeoStaticMeshComponentBase::ResetSceneProxyDescUnsupportedProperties()
```

[Разбор связанной реализации](symbols-0245.md#sym-244135)

<a id="sym-243427"></a>

## FFastGeoStaticMeshComponentBase::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 94 · prototype

```
void FFastGeoStaticMeshComponentBase::InitializeSceneProxyDescDynamicProperties()
```

[Разбор связанной реализации](symbols-0245.md#sym-244137)

<a id="sym-243428"></a>

## FFastGeoStaticMeshComponentBase::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 95 · prototype

```
void FFastGeoStaticMeshComponentBase::ApplyWorldTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0245.md#sym-244136)

<a id="sym-243429"></a>

## FFastGeoStaticMeshComponentBase::CreateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 96 · prototype

```
FPrimitiveSceneProxy * FFastGeoStaticMeshComponentBase::CreateSceneProxy(ESceneProxyCreationError * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0245.md#sym-244138)

<a id="sym-243430"></a>

## FFastGeoStaticMeshComponentBase::GetOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 100 · prototype

```
UMaterialInterface * FFastGeoStaticMeshComponentBase::GetOverlayMaterial() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244146)

Комментарий исходника

```
~ Begin FFastGeoMeshComponent interface
```

<a id="sym-243431"></a>

## FFastGeoStaticMeshComponentBase::GetComponentMaterialSlotsOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 101 · prototype

```
const TArray<TObjectPtr<UMaterialInterface>> & FFastGeoStaticMeshComponentBase::GetComponentMaterialSlotsOverlayMaterial() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244142)

<a id="sym-243432"></a>

## FFastGeoStaticMeshComponentBase::GetDefaultMaterialSlotsOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 102 · prototype

```
void FFastGeoStaticMeshComponentBase::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244141)

<a id="sym-243433"></a>

## FFastGeoStaticMeshComponentBase::GetStaticMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 105 · prototype

```
FStaticMeshSceneProxyDesc & FFastGeoStaticMeshComponentBase::GetStaticMeshSceneProxyDesc()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243434"></a>

## FFastGeoStaticMeshComponentBase::GetStaticMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 106 · prototype

```
const FStaticMeshSceneProxyDesc & FFastGeoStaticMeshComponentBase::GetStaticMeshSceneProxyDesc() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-243435"></a>

## FFastGeoStaticMeshComponentBase::CreateStaticMeshSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 107 · prototype

```
FPrimitiveSceneProxy * FFastGeoStaticMeshComponentBase::CreateStaticMeshSceneProxy(const Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

[Разбор связанной реализации](symbols-0245.md#sym-244139)

<a id="sym-243436"></a>

## FFastGeoStaticMeshComponentBase::GetMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 108 · prototype

```
UMaterialInterface * FFastGeoStaticMeshComponentBase::GetMaterial(int32 MaterialIndex,bool bDoingNaniteMaterialAudit) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244130)

<a id="sym-243437"></a>

## FFastGeoStaticMeshComponentBase::ShouldExportAsObstacle

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 109 · prototype

```
bool FFastGeoStaticMeshComponentBase::ShouldExportAsObstacle(const UNavCollisionBase & InNavCollision) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244122)

<a id="sym-243438"></a>

## FFastGeoStaticMeshComponentBase::CollectPSOPrecacheData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 111 · prototype

```
void FFastGeoStaticMeshComponentBase::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-0245.md#sym-244159)

<a id="sym-243439"></a>

## FFastGeoStaticMeshComponent::FFastGeoStaticMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 141 · prototype

```
FFastGeoStaticMeshComponent::FFastGeoStaticMeshComponent(int32 InComponentIndex=INDEX_NONE,FFastGeoElementType InType=Type)
```

[Разбор связанной реализации](symbols-0245.md#sym-244160)

<a id="sym-243440"></a>

## FFastGeoStaticMeshComponent::~FFastGeoStaticMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 142 · prototype

```
FFastGeoStaticMeshComponent::~FFastGeoStaticMeshComponent()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243441"></a>

## FFastGeoStaticMeshComponent::GetSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 146 · function

```
FPrimitiveSceneProxyDesc & FFastGeoStaticMeshComponent::GetSceneProxyDesc()
```

Границы Ctags · строки 146–146

```
146 Возвращает SceneProxyDesc
```

<a id="sym-243442"></a>

## FFastGeoStaticMeshComponent::GetSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 147 · function

```
const FPrimitiveSceneProxyDesc & FFastGeoStaticMeshComponent::GetSceneProxyDesc() const
```

Границы Ctags · строки 147–147

```
147 Возвращает SceneProxyDesc
```

<a id="sym-243443"></a>

## FFastGeoStaticMeshComponent::GetBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 148 · prototype

```
void FFastGeoStaticMeshComponent::GetBodyInstances(TArray<FBodyInstance * > & OutBodyInstances)
```

[Разбор связанной реализации](symbols-0245.md#sym-244161)

<a id="sym-243444"></a>

## FFastGeoStaticMeshComponent::GetStaticMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 152 · function

```
FStaticMeshSceneProxyDesc & FFastGeoStaticMeshComponent::GetStaticMeshSceneProxyDesc()
```

Границы Ctags · строки 152–152

```
152 Возвращает SceneProxyDesc
```

<a id="sym-243445"></a>

## FFastGeoStaticMeshComponent::GetStaticMeshSceneProxyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoStaticMeshComponent.h, строка 153 · function

```
const FStaticMeshSceneProxyDesc & FFastGeoStaticMeshComponent::GetStaticMeshSceneProxyDesc() const
```

Границы Ctags · строки 153–153

```
153 Возвращает SceneProxyDesc
```

<a id="sym-243446"></a>

## AFastGeoSurrogateActor::AFastGeoSurrogateActor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateActor.h, строка 18 · prototype

```
AFastGeoSurrogateActor::AFastGeoSurrogateActor()
```

[Разбор связанной реализации](symbols-0245.md#sym-244170)

<a id="sym-243447"></a>

## AFastGeoSurrogateActor::GetSurrogateComponentDescriptor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateActor.h, строка 20 · prototype

```
const FFastGeoSurrogateComponentDescriptor * AFastGeoSurrogateActor::GetSurrogateComponentDescriptor(int32 SurrogateComponentDescriptorIndex) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244177)

<a id="sym-243448"></a>

## AFastGeoSurrogateActor::GetSurrogateComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateActor.h, строка 21 · prototype

```
UFastGeoSurrogateComponent * AFastGeoSurrogateActor::GetSurrogateComponent(int32 SurrogateComponentDescriptorIndex) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244176)

<a id="sym-243449"></a>

## AFastGeoSurrogateActor::HasRegisteredWithFastGeo

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateActor.h, строка 22 · function

```
bool AFastGeoSurrogateActor::HasRegisteredWithFastGeo() const
```

AST · строки 22–22

```
22 Возвращает bHasRegisteredWithFastGeo
```

<a id="sym-243450"></a>

## AFastGeoSurrogateActor::IsActive

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateActor.h, строка 23 · function

```
bool AFastGeoSurrogateActor::IsActive() const
```

AST · строки 23–23

```
23 Возвращает bIsActive
```

<a id="sym-243451"></a>

## AFastGeoSurrogateActor::PostInitializeComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateActor.h, строка 28 · prototype

```
void AFastGeoSurrogateActor::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0245.md#sym-244171)

Комментарий исходника

```
~ Begin AActor interface
```

<a id="sym-243452"></a>

## AFastGeoSurrogateActor::PostUnregisterAllComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateActor.h, строка 29 · prototype

```
void AFastGeoSurrogateActor::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0245.md#sym-244172)

<a id="sym-243453"></a>

## AFastGeoSurrogateActor::EndPlay

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateActor.h, строка 30 · prototype

```
void AFastGeoSurrogateActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0245.md#sym-244173)

<a id="sym-243454"></a>

## AFastGeoSurrogateActor::UnregisterFromFastGeo

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateActor.h, строка 35 · prototype

```
bool AFastGeoSurrogateActor::UnregisterFromFastGeo()
```

[Разбор связанной реализации](symbols-0245.md#sym-244174)

<a id="sym-243455"></a>

## FFastGeoSurrogateBodyInstanceIndex::FromEncoded

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 9 · function

```
FFastGeoSurrogateBodyInstanceIndex FFastGeoSurrogateBodyInstanceIndex::FromEncoded(int32 InEncodedIndex)
```

AST · строки 9–13

```
11 Вызывает check(InEncodedIndex == INDEX_NONE || IsEncoded(InEncodedIndex))
12 Возвращает FFastGeoSurrogateBodyInstanceIndex(InEncodedIndex)
```

<a id="sym-243456"></a>

## FFastGeoSurrogateBodyInstanceIndex::Encode

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 15 · function

```
FFastGeoSurrogateBodyInstanceIndex FFastGeoSurrogateBodyInstanceIndex::Encode(int32 InRawIndex)
```

AST · строки 15–22

```
17 Вызывает check(InRawIndex == INDEX_NONE || InRawIndex >= 0)
18 Вызывает check(InRawIndex == INDEX_NONE || ((InRawIndex & BodyInstanceIndexEncodeBit) == 0))
19 Возвращает (InRawIndex == INDEX_NONE) ? FFastGeoSurrogateBodyInstanceIndex(INDEX_NONE) : FFastGeoSurrogateBodyInstanceIndex(InRawIndex | BodyInstanceIndexEncodeBit)
```

<a id="sym-243457"></a>

## FFastGeoSurrogateBodyInstanceIndex::Decode

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 24 · function

```
int32 FFastGeoSurrogateBodyInstanceIndex::Decode(int32 Index)
```

AST · строки 24–27

```
26 Возвращает (Index == INDEX_NONE) ? INDEX_NONE : (Index & ~BodyInstanceIndexEncodeBit)
```

<a id="sym-243458"></a>

## FFastGeoSurrogateBodyInstanceIndex::IsEncoded

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 29 · function

```
bool FFastGeoSurrogateBodyInstanceIndex::IsEncoded(int32 Index)
```

AST · строки 29–32

```
31 Возвращает (Index != INDEX_NONE) && (Index >= 0) && ((Index & BodyInstanceIndexEncodeBit) != 0)
```

<a id="sym-243459"></a>

## FFastGeoSurrogateBodyInstanceIndex::Decode

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 34 · function

```
int32 FFastGeoSurrogateBodyInstanceIndex::Decode() const
```

Возвращает результат Decode с аргументами EncodedIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает Decode(EncodedIndex)
```

<a id="sym-243460"></a>

## FFastGeoSurrogateBodyInstanceIndex::IsEncoded

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 39 · function

```
bool FFastGeoSurrogateBodyInstanceIndex::IsEncoded() const
```

Возвращает результат IsEncoded с аргументами EncodedIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает IsEncoded(EncodedIndex)
```

<a id="sym-243461"></a>

## FFastGeoSurrogateBodyInstanceIndex::GetEncoded

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 44 · function

```
int32 FFastGeoSurrogateBodyInstanceIndex::GetEncoded() const
```

AST · строки 44–47

```
46 Возвращает EncodedIndex
```

<a id="sym-243462"></a>

## FFastGeoSurrogateBodyInstanceIndex::operator int32

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 49 · function

```
FFastGeoSurrogateBodyInstanceIndex::operator int32() const
```

Границы Ctags · строки 49–52

```
51 Возвращает EncodedIndex
```

<a id="sym-243463"></a>

## FFastGeoSurrogateBodyInstanceIndex::operator ++

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 54 · function

```
FFastGeoSurrogateBodyInstanceIndex & FFastGeoSurrogateBodyInstanceIndex::operator ++()
```

Границы Ctags · строки 54–57

```
56 Возвращает (*this += 1)
```

<a id="sym-243464"></a>

## FFastGeoSurrogateBodyInstanceIndex::operator ++

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 59 · function

```
FFastGeoSurrogateBodyInstanceIndex FFastGeoSurrogateBodyInstanceIndex::operator ++(int)
```

AST · строки 59–64

```
61 Объявляет — FFastGeoSurrogateBodyInstanceIndex Temp = *this;
62 Операция — ++(*this)
63 Возвращает Temp
```

<a id="sym-243465"></a>

## FFastGeoSurrogateBodyInstanceIndex::operator +=

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 66 · function

```
FFastGeoSurrogateBodyInstanceIndex & FFastGeoSurrogateBodyInstanceIndex::operator +=(int32 Count)
```

Границы Ctags · строки 66–79

```
68 Вызывает check(Count >= 0)
69 Вызывает check(EncodedIndex != INDEX_NONE)
71 Объявляет — const int64 Raw = (int64)Decode();
72 Объявляет — const int64 NewRaw = Raw + (int64)Count;
74 Вызывает check(NewRaw >= 0)
75 Вызывает check(NewRaw < (int64)BodyInstanceIndexEncodeBit)
77 Записывает в EncodedIndex значение (int32)NewRaw | BodyInstanceIndexEncodeBit
78 Возвращает *this
```

<a id="sym-243466"></a>

## operator +

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 81 · function

```
FFastGeoSurrogateBodyInstanceIndex operator +(FFastGeoSurrogateBodyInstanceIndex Lhs,int32 Count)
```

AST · строки 81–85

```
83 Обновляет Lhs операцией += с Count
84 Возвращает Lhs
```

<a id="sym-243467"></a>

## FFastGeoSurrogateBodyInstanceIndex::FFastGeoSurrogateBodyInstanceIndex

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateBodyInstanceIndex.h, строка 88 · function

```
FFastGeoSurrogateBodyInstanceIndex::FFastGeoSurrogateBodyInstanceIndex(int32 InEncoded)
```

AST · строки 88–92

```
89 Инициализирует — : EncodedIndex(InEncoded)
91 Вызывает check(InEncoded == INDEX_NONE || IsEncoded(InEncoded))
```

<a id="sym-243468"></a>

## UFastGeoSurrogateComponent::UFastGeoSurrogateComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 19 · prototype

```
UFastGeoSurrogateComponent::UFastGeoSurrogateComponent()
```

[Разбор связанной реализации](symbols-0245.md#sym-244178)

<a id="sym-243469"></a>

## UFastGeoSurrogateComponent::OnRegister

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 22 · prototype

```
void UFastGeoSurrogateComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0245.md#sym-244179)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-243470"></a>

## UFastGeoSurrogateComponent::ShouldCreatePhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 23 · prototype

```
bool UFastGeoSurrogateComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244182)

<a id="sym-243471"></a>

## UFastGeoSurrogateComponent::OnCreatePhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 24 · prototype

```
void UFastGeoSurrogateComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-0245.md#sym-244183)

<a id="sym-243472"></a>

## UFastGeoSurrogateComponent::OnDestroyPhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 25 · prototype

```
void UFastGeoSurrogateComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-0245.md#sym-244184)

<a id="sym-243473"></a>

## UFastGeoSurrogateComponent::CreateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 32 · function

```
FPrimitiveSceneProxy * UFastGeoSurrogateComponent::CreateSceneProxy()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–32

```
32 Возвращает nullptr
```

<a id="sym-243474"></a>

## UFastGeoSurrogateComponent::CalcBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 33 · prototype

```
FBoxSphereBounds UFastGeoSurrogateComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244181)

<a id="sym-243475"></a>

## UFastGeoSurrogateComponent::GetBodyInstance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 34 · prototype

```
FBodyInstance * UFastGeoSurrogateComponent::GetBodyInstance(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244191)

<a id="sym-243476"></a>

## UFastGeoSurrogateComponent::IsGravityEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 35 · function

```
bool UFastGeoSurrogateComponent::IsGravityEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-243477"></a>

## UFastGeoSurrogateComponent::GetUpdateKinematicFromSimulation

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 36 · function

```
bool UFastGeoSurrogateComponent::GetUpdateKinematicFromSimulation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-243478"></a>

## UFastGeoSurrogateComponent::GetGyroscopicTorqueEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 37 · function

```
bool UFastGeoSurrogateComponent::GetGyroscopicTorqueEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-243479"></a>

## UFastGeoSurrogateComponent::ShouldDispatchWakeEvents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 38 · function

```
bool UFastGeoSurrogateComponent::ShouldDispatchWakeEvents(FName BoneName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-243480"></a>

## UFastGeoSurrogateComponent::GetLinearDamping

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 39 · function

```
float UFastGeoSurrogateComponent::GetLinearDamping() const
```

AST · строки 39–39

```
39 Возвращает 0.f
```

<a id="sym-243481"></a>

## UFastGeoSurrogateComponent::GetAngularDamping

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 40 · function

```
float UFastGeoSurrogateComponent::GetAngularDamping() const
```

AST · строки 40–40

```
40 Возвращает 0.f
```

<a id="sym-243482"></a>

## UFastGeoSurrogateComponent::GetInertiaTensor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 41 · function

```
FVector UFastGeoSurrogateComponent::GetInertiaTensor(FName BoneName=NAME_None) const
```

AST · строки 41–41

```
41 Возвращает FVector::ZeroVector
```

<a id="sym-243483"></a>

## UFastGeoSurrogateComponent::GetMaxDepenetrationVelocity

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 42 · function

```
float UFastGeoSurrogateComponent::GetMaxDepenetrationVelocity(FName BoneName=NAME_None)
```

AST · строки 42–42

```
42 Возвращает -1.f
```

<a id="sym-243484"></a>

## UFastGeoSurrogateComponent::IsAnyRigidBodyAwake

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 43 · function

```
bool UFastGeoSurrogateComponent::IsAnyRigidBodyAwake()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-243485"></a>

## UFastGeoSurrogateComponent::GetComponentVelocity

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 47 · function

```
FVector UFastGeoSurrogateComponent::GetComponentVelocity() const
```

AST · строки 47–47

```
47 Возвращает FVector::ZeroVector
```

<a id="sym-243486"></a>

## UFastGeoSurrogateComponent::IsSimulatingPhysics

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 48 · function

```
bool UFastGeoSurrogateComponent::IsSimulatingPhysics(FName BoneName=NAME_None) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-243487"></a>

## UFastGeoSurrogateComponent::GetCollisionEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 49 · prototype

```
ECollisionEnabled::Type UFastGeoSurrogateComponent::GetCollisionEnabled() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244185)

<a id="sym-243488"></a>

## UFastGeoSurrogateComponent::GetCollisionResponseToChannel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 50 · prototype

```
ECollisionResponse UFastGeoSurrogateComponent::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244186)

<a id="sym-243489"></a>

## UFastGeoSurrogateComponent::GetCollisionResponseToChannels

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 51 · prototype

```
const FCollisionResponseContainer & UFastGeoSurrogateComponent::GetCollisionResponseToChannels() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244187)

<a id="sym-243490"></a>

## UFastGeoSurrogateComponent::IsMultiBodyOverlap

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 55 · function

```
bool UFastGeoSurrogateComponent::IsMultiBodyOverlap() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-243491"></a>

## UFastGeoSurrogateComponent::GetPhysicsObjectById

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 59 · prototype

```
Chaos::FPhysicsObject * UFastGeoSurrogateComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244192)

Комментарий исходника

```
~ Begin IPhysicsComponent interface
```

<a id="sym-243492"></a>

## UFastGeoSurrogateComponent::GetAllPhysicsObjects

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 60 · prototype

```
TArray<Chaos::FPhysicsObject * > UFastGeoSurrogateComponent::GetAllPhysicsObjects() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244193)

<a id="sym-243493"></a>

## UFastGeoSurrogateComponent::RegisterBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 63 · prototype

```
void UFastGeoSurrogateComponent::RegisterBodyInstances(const TArray<FBodyInstance * > & InBodyInstances)
```

[Разбор связанной реализации](symbols-0245.md#sym-244189)

<a id="sym-243494"></a>

## UFastGeoSurrogateComponent::UnregisterBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 64 · prototype

```
void UFastGeoSurrogateComponent::UnregisterBodyInstances()
```

[Разбор связанной реализации](symbols-0245.md#sym-244190)

<a id="sym-243495"></a>

## UFastGeoSurrogateComponent::HasRegisteredBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 68 · function

```
bool UFastGeoSurrogateComponent::HasRegisteredBodyInstances() const
```

AST · строки 68–68

```
68 Возвращает !IndexToBodyInstance.IsEmpty()
```

<a id="sym-243496"></a>

## UFastGeoSurrogateComponent::SetSurrogateComponentDescriptor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 69 · prototype

```
void UFastGeoSurrogateComponent::SetSurrogateComponentDescriptor(const FFastGeoSurrogateComponentDescriptor & InComponentDesc)
```

[Разбор связанной реализации](symbols-0245.md#sym-244180)

<a id="sym-243497"></a>

## UFastGeoSurrogateComponent::GetDescriptorIndex

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponent.h, строка 70 · function

```
int32 UFastGeoSurrogateComponent::GetDescriptorIndex() const
```

AST · строки 70–70

```
70 Возвращает DescriptorIndex
```

<a id="sym-243498"></a>

## FFastGeoSurrogateComponentDescriptor::FFastGeoSurrogateComponentDescriptor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponentDescriptor.h, строка 30 · function

```
FFastGeoSurrogateComponentDescriptor::FFastGeoSurrogateComponentDescriptor()
```

AST · строки 30–35

```
31 Инициализирует — : CollisionEnabled(ECollisionEnabled::NoCollision) , ObjectType(ECollisionChannel::ECC_WorldStatic) , CanCharacterStepUpOn(ECanBeCharacterBase::ECB_No)
34 Пустое тело функции.
```

<a id="sym-243499"></a>

## FFastGeoSurrogateComponentDescriptor::FFastGeoSurrogateComponentDescriptor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponentDescriptor.h, строка 38 · function

```
FFastGeoSurrogateComponentDescriptor::FFastGeoSurrogateComponentDescriptor(const UPrimitiveComponent & InPrimitiveComponent)
```

AST · строки 38–45

```
39 Инициализирует — : CollisionEnabled(InPrimitiveComponent.BodyInstance.GetCollisionEnabled()) , ObjectType(InPrimitiveComponent.BodyInstance.GetObjectType()) , ResponseContainer(InPrimitiveComponent.BodyInstance.GetResponseToChannels()) , WalkableSlopeOverride(ResolveWalkableSlopeOverride(InPrimitiveComponent)) , CanCharacterStepUpOn(InPrimitiveComponent.CanCharacterStepUpOn)
44 Пустое тело функции.
```

<a id="sym-243500"></a>

## FFastGeoSurrogateComponentDescriptor::ResolveWalkableSlopeOverride

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponentDescriptor.h, строка 54 · function

```
FWalkableSlopeOverride FFastGeoSurrogateComponentDescriptor::ResolveWalkableSlopeOverride(const UPrimitiveComponent & InPrimitiveComponent)
```

AST · строки 54–66

```
56 Объявляет — const FBodyInstance& SrcBI = InPrimitiveComponent.BodyInstance;
57 Если (SrcBI.GetOverrideWalkableSlopeOnInstance())
59   Возвращает SrcBI.GetWalkableSlopeOverride()
61 Если (const UBodySetup* BodySetup = const_cast<UPrimitiveComponent&>(InPrimitiveComponent).GetBodySetup())
63   Возвращает BodySetup->WalkableSlopeOverride
65 Возвращает FWalkableSlopeOverride()
```

<a id="sym-243501"></a>

## FFastGeoSurrogateComponentDescriptor::operator ==

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoSurrogateComponentDescriptor.h, строка 71 · function

```
bool FFastGeoSurrogateComponentDescriptor::operator ==(const FFastGeoSurrogateComponentDescriptor & Other) const
```

AST · строки 71–79

```
73 Возвращает CollisionEnabled == Other.CollisionEnabled && ObjectType == Other.ObjectType && ResponseContainer == Other.ResponseContainer && WalkableSlopeOverride.WalkableSlopeBehavior == Other.WalkableSlopeOverride.WalkableSlopeBehavior && WalkableSlopeOverride.WalkableSlopeAngle == Other.WalkableSlopeOverride.WalkableSlopeAngle && CanCharacterStepUpOn == Other.CanCharacterStepUpOn
```

<a id="sym-243502"></a>

## FWeakFastGeoComponentCluster::FWeakFastGeoComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWeakElement.h, строка 13 · function

```
FWeakFastGeoComponentCluster::FWeakFastGeoComponentCluster(FFastGeoComponentCluster * InComponentCluster=nullptr)
```

AST · строки 13–21

```
15 Если (UFastGeoContainer* Container = InComponentCluster ? InComponentCluster->GetOwnerContainer() : nullptr)
17   Записывает в ContainerWeak значение Container
18   Записывает в ComponentClusterTypeID значение InComponentCluster->GetTypeID()
19   Записывает в ComponentClusterIndex значение InComponentCluster->GetComponentClusterIndex()
```

<a id="sym-243503"></a>

## FWeakFastGeoComponentCluster::operator ==

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWeakElement.h, строка 23 · function

```
bool FWeakFastGeoComponentCluster::operator ==(const FWeakFastGeoComponentCluster & Other) const
```

AST · строки 23–28

```
25 Возвращает ContainerWeak == Other.ContainerWeak && ComponentClusterTypeID == Other.ComponentClusterTypeID && ComponentClusterIndex == Other.ComponentClusterIndex
```

<a id="sym-243504"></a>

## FWeakFastGeoComponentCluster::Get

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWeakElement.h, строка 30 · function

```
FFastGeoComponentCluster * FWeakFastGeoComponentCluster::Get() const
```

AST · строки 30–37

```
32 Если (UFastGeoContainer* Container = ContainerWeak.Get())
34   Возвращает Container->GetComponentCluster(ComponentClusterTypeID, ComponentClusterIndex)
36 Возвращает nullptr
```

<a id="sym-243505"></a>

## FWeakFastGeoComponentCluster::Get

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWeakElement.h, строка 40 · function

```
T * FWeakFastGeoComponentCluster::Get() const
```

AST · строки 40–44

```
42 Объявляет — FFastGeoComponentCluster* ComponentCluster = Get();
43 Возвращает ComponentCluster ? ComponentCluster->CastTo<T>() : nullptr
```

<a id="sym-243506"></a>

## FWeakFastGeoComponent::FWeakFastGeoComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWeakElement.h, строка 55 · prototype

```
FWeakFastGeoComponent::FWeakFastGeoComponent()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243507"></a>

## FWeakFastGeoComponent::FWeakFastGeoComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWeakElement.h, строка 57 · function

```
FWeakFastGeoComponent::FWeakFastGeoComponent(FFastGeoComponent * InComponent)
```

AST · строки 57–69

```
59 Если (FFastGeoComponentCluster* ComponentCluster = InComponent ? InComponent->GetOwnerComponentCluster() : nullptr)
61   Записывает в ComponentClusterWeak значение ComponentCluster
62   Записывает в ComponentTypeID значение InComponent->GetTypeID()
63   Записывает в ComponentIndex значение InComponent->GetComponentIndex()
65 Иначе
67   Вызывает ensure(!InComponent)
```

<a id="sym-243508"></a>

## FWeakFastGeoComponent::operator ==

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWeakElement.h, строка 71 · function

```
bool FWeakFastGeoComponent::operator ==(const FWeakFastGeoComponent & Other) const
```

AST · строки 71–76

```
73 Возвращает ComponentClusterWeak == Other.ComponentClusterWeak && ComponentTypeID == Other.ComponentTypeID && ComponentIndex == Other.ComponentIndex
```

<a id="sym-243509"></a>

## FWeakFastGeoComponent::Get

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWeakElement.h, строка 78 · function

```
FFastGeoComponent * FWeakFastGeoComponent::Get() const
```

AST · строки 78–85

```
80 Если (FFastGeoComponentCluster* ComponentCluster = ComponentClusterWeak.Get())
82   Возвращает ComponentCluster->GetComponent(ComponentTypeID, ComponentIndex)
84 Возвращает nullptr
```

<a id="sym-243510"></a>

## FWeakFastGeoComponent::Get

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWeakElement.h, строка 88 · function

```
T * FWeakFastGeoComponent::Get() const
```

AST · строки 88–92

```
90 Объявляет — FFastGeoComponent* Component = Get();
91 Возвращает Component ? Component->CastTo<T>() : nullptr
```

<a id="sym-243511"></a>

## UFastGeoWorldSubsystem::UFastGeoWorldSubsystem

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 22 · prototype

```
UFastGeoWorldSubsystem::UFastGeoWorldSubsystem()
```

[Разбор связанной реализации](symbols-0245.md#sym-244299)

<a id="sym-243512"></a>

## UFastGeoWorldSubsystem::~UFastGeoWorldSubsystem

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 23 · prototype

```
UFastGeoWorldSubsystem::~UFastGeoWorldSubsystem()
```

[Разбор связанной реализации](symbols-0245.md#sym-244306)

<a id="sym-243513"></a>

## UFastGeoWorldSubsystem::Deinitialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 27 · prototype

```
void UFastGeoWorldSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0245.md#sym-244309)

Комментарий исходника

```
~Begin USubsystem interface
```

<a id="sym-243514"></a>

## UFastGeoWorldSubsystem::PostInitialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 31 · prototype

```
void UFastGeoWorldSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0245.md#sym-244308)

Комментарий исходника

```
~ Begin UWorldSubsystem interface.
```

<a id="sym-243515"></a>

## UFastGeoWorldSubsystem::DoesSupportWorldType

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 32 · prototype

```
bool UFastGeoWorldSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244307)

<a id="sym-243516"></a>

## UFastGeoWorldSubsystem::IsTickableInEditor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 36 · prototype

```
bool UFastGeoWorldSubsystem::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244337)

Комментарий исходника

```
~ Begin UTickableWorldSubsystem interface
```

<a id="sym-243517"></a>

## UFastGeoWorldSubsystem::Tick

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 37 · prototype

```
void UFastGeoWorldSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0245.md#sym-244338)

<a id="sym-243518"></a>

## UFastGeoWorldSubsystem::GetStatId

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 38 · prototype

```
TStatId UFastGeoWorldSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244342)

<a id="sym-243519"></a>

## UFastGeoWorldSubsystem::AddToComponentsPendingRecreate

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 41 · prototype

```
void UFastGeoWorldSubsystem::AddToComponentsPendingRecreate(FFastGeoComponent * InComponent)
```

[Разбор связанной реализации](symbols-0245.md#sym-244324)

<a id="sym-243520"></a>

## UFastGeoWorldSubsystem::ProcessPendingRecreate

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 42 · prototype

```
void UFastGeoWorldSubsystem::ProcessPendingRecreate()
```

[Разбор связанной реализации](symbols-0245.md#sym-244325)

<a id="sym-243521"></a>

## UFastGeoWorldSubsystem::PushAsyncPrecachePSOsJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 48 · prototype

```
void UFastGeoWorldSubsystem::PushAsyncPrecachePSOsJob(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244352)

Комментарий исходника

```
Start a job that will precache PSOs asynchronously for a specified FastGeo container.
@param FastGeo: FastGeo container.
```

<a id="sym-243522"></a>

## UFastGeoWorldSubsystem::PushAsyncCreateRenderStateJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 54 · prototype

```
void UFastGeoWorldSubsystem::PushAsyncCreateRenderStateJob(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244353)

Комментарий исходника

```
Start a job that will create render state asynchronously for a specified FastGeo container.
@param FastGeo: FastGeo container.
```

<a id="sym-243523"></a>

## UFastGeoWorldSubsystem::PushAsyncDestroyRenderStateJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 60 · prototype

```
void UFastGeoWorldSubsystem::PushAsyncDestroyRenderStateJob(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244354)

Комментарий исходника

```
Start a job that will destroy render state asynchronously for a specified FastGeo container.
@param FastGeo: FastGeo container.
```

<a id="sym-243524"></a>

## UFastGeoWorldSubsystem::PushAsyncDeferredCreateJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 64 · prototype

```
void UFastGeoWorldSubsystem::PushAsyncDeferredCreateJob(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244355)

Комментарий исходника

```
Start a job to create render state for PSO-deferred components (DelayUntilPSOPrecached).
```

<a id="sym-243525"></a>

## UFastGeoWorldSubsystem::PushAsyncRecreateRenderStateJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 67 · prototype

```
void UFastGeoWorldSubsystem::PushAsyncRecreateRenderStateJob(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244356)

Комментарий исходника

```
Start a job to recreate render state for components with fallback material (UseFallbackMaterialUntilPSOPrecached).
```

<a id="sym-243526"></a>

## UFastGeoWorldSubsystem::ProcessAsyncRenderStateJobs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 74 · prototype

```
void UFastGeoWorldSubsystem::ProcessAsyncRenderStateJobs(bool bWaitForCompletion=false)
```

[Разбор связанной реализации](symbols-0245.md#sym-244357)

Комментарий исходника

```
Update progress of asynchronous render state creation and destruction.
@param bWaitForCompletion : Whether to wait for pending asynchronous tasks to complete.
```

<a id="sym-243527"></a>

## UFastGeoWorldSubsystem::PushAsyncCreatePhysicsStateJobs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 80 · prototype

```
void UFastGeoWorldSubsystem::PushAsyncCreatePhysicsStateJobs(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244358)

Комментарий исходника

```
Start a job that will create physics state asynchronously for a specified FastGeo container.
@param FastGeo: FastGeo container.
```

<a id="sym-243528"></a>

## UFastGeoWorldSubsystem::PushAsyncDestroyPhysicsStateJobs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 86 · prototype

```
void UFastGeoWorldSubsystem::PushAsyncDestroyPhysicsStateJobs(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244359)

Комментарий исходника

```
Start a job that will destroy physics state asynchronously for a specified FastGeo container.
@param FastGeo: FastGeo container.
```

<a id="sym-243529"></a>

## UFastGeoWorldSubsystem::IsEnableDebugView

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 88 · prototype

```
bool UFastGeoWorldSubsystem::IsEnableDebugView()
```

[Разбор связанной реализации](symbols-0245.md#sym-244296)

<a id="sym-243530"></a>

## UFastGeoWorldSubsystem::ShouldAllowSurrogateComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 89 · prototype

```
bool UFastGeoWorldSubsystem::ShouldAllowSurrogateComponents()
```

[Разбор связанной реализации](symbols-0245.md#sym-244298)

<a id="sym-243531"></a>

## UFastGeoWorldSubsystem::IsFastGeoVisible

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 92 · prototype

```
bool UFastGeoWorldSubsystem::IsFastGeoVisible()
```

[Разбор связанной реализации](symbols-0245.md#sym-244297)

<a id="sym-243532"></a>

## UFastGeoWorldSubsystem::IsWaitingForCompletion

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 95 · prototype

```
bool UFastGeoWorldSubsystem::IsWaitingForCompletion() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244336)

<a id="sym-243533"></a>

## UFastGeoWorldSubsystem::IsReregistering

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 96 · function

```
bool UFastGeoWorldSubsystem::IsReregistering() const
```

AST · строки 96–96

```
96 Возвращает bIsReregistering
```

<a id="sym-243534"></a>

## UFastGeoWorldSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 100 · prototype

```
UFastGeoWorldSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnComponentsPreRecreate,const TArray<FFastGeoRegisteredComponent> &)
```

Явное объявление · строки 100–100

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnComponentsPreRecreate,const TArray<FFastGeoRegisteredComponent> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-243535"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 108 · prototype

```
void UFastGeoWorldSubsystem::TickDebugTraceHUD()
```

[Разбор связанной реализации](symbols-0245.md#sym-244360)

<a id="sym-243536"></a>

## UFastGeoWorldSubsystem::OnUpdateLevelStreaming

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 111 · prototype

```
void UFastGeoWorldSubsystem::OnUpdateLevelStreaming()
```

[Разбор связанной реализации](symbols-0245.md#sym-244322)

<a id="sym-243537"></a>

## UFastGeoWorldSubsystem::OnWorldCleanup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 112 · prototype

```
void UFastGeoWorldSubsystem::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0245.md#sym-244313)

<a id="sym-243538"></a>

## UFastGeoWorldSubsystem::OnLevelStreamingStateChanged

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 113 · prototype

```
void UFastGeoWorldSubsystem::OnLevelStreamingStateChanged(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LevelIfLoaded,ELevelStreamingState PrevState,ELevelStreamingState NewState)
```

[Разбор связанной реализации](symbols-0245.md#sym-244310)

<a id="sym-243539"></a>

## UFastGeoWorldSubsystem::OnLevelStartedAddToWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 114 · prototype

```
void UFastGeoWorldSubsystem::OnLevelStartedAddToWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * Level)
```

[Разбор связанной реализации](symbols-0245.md#sym-244311)

<a id="sym-243540"></a>

## UFastGeoWorldSubsystem::OnLevelStartedRemoveFromWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 115 · prototype

```
void UFastGeoWorldSubsystem::OnLevelStartedRemoveFromWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * Level)
```

[Разбор связанной реализации](symbols-0245.md#sym-244312)

<a id="sym-243541"></a>

## UFastGeoWorldSubsystem::OnLevelComponentsUpdated

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 116 · prototype

```
void UFastGeoWorldSubsystem::OnLevelComponentsUpdated(UWorld * World,ULevel * Level)
```

[Разбор связанной реализации](symbols-0245.md#sym-244318)

<a id="sym-243542"></a>

## UFastGeoWorldSubsystem::OnLevelComponentsCleared

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 117 · prototype

```
void UFastGeoWorldSubsystem::OnLevelComponentsCleared(UWorld * World,ULevel * Level)
```

[Разбор связанной реализации](symbols-0245.md#sym-244319)

<a id="sym-243543"></a>

## UFastGeoWorldSubsystem::OnAddLevelToWorldExtension

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 118 · prototype

```
void UFastGeoWorldSubsystem::OnAddLevelToWorldExtension(ULevel * Level,const bool bWaitForCompletion,bool & bOutHasCompleted)
```

[Разбор связанной реализации](symbols-0245.md#sym-244320)

<a id="sym-243544"></a>

## UFastGeoWorldSubsystem::OnRemoveLevelFromWorldExtension

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 119 · prototype

```
void UFastGeoWorldSubsystem::OnRemoveLevelFromWorldExtension(ULevel * Level,const bool bWaitForCompletion,bool & bOutHasCompleted)
```

[Разбор связанной реализации](symbols-0245.md#sym-244321)

<a id="sym-243545"></a>

## UFastGeoWorldSubsystem::OnGlobalComponentReregisterContextCreated

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 120 · prototype

```
void UFastGeoWorldSubsystem::OnGlobalComponentReregisterContextCreated()
```

[Разбор связанной реализации](symbols-0245.md#sym-244315)

<a id="sym-243546"></a>

## UFastGeoWorldSubsystem::OnGlobalComponentReregisterContextDestroyed

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 121 · prototype

```
void UFastGeoWorldSubsystem::OnGlobalComponentReregisterContextDestroyed()
```

[Разбор связанной реализации](symbols-0245.md#sym-244316)

<a id="sym-243547"></a>

## UFastGeoWorldSubsystem::OnLevelAddedToWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 123 · prototype

```
void UFastGeoWorldSubsystem::OnLevelAddedToWorld(ULevel * Level,UWorld * World)
```

[Разбор связанной реализации](symbols-0245.md#sym-244334)

<a id="sym-243548"></a>

## UFastGeoWorldSubsystem::OnLevelRemovedFromWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 124 · prototype

```
void UFastGeoWorldSubsystem::OnLevelRemovedFromWorld(ULevel * Level,UWorld * World)
```

[Разбор связанной реализации](symbols-0245.md#sym-244335)

<a id="sym-243549"></a>

## UFastGeoWorldSubsystem::CheckNoPendingTasks

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 125 · prototype

```
void UFastGeoWorldSubsystem::CheckNoPendingTasks(ULevel * Level,UWorld * World,bool bIncludeRecreateTasks=true)
```

[Разбор связанной реализации](symbols-0245.md#sym-244333)

<a id="sym-243550"></a>

## UFastGeoWorldSubsystem::OnPreRecreateScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 128 · prototype

```
void UFastGeoWorldSubsystem::OnPreRecreateScene(UWorld * World)
```

[Разбор связанной реализации](symbols-0245.md#sym-244317)

<a id="sym-243551"></a>

## UFastGeoWorldSubsystem::ForEachHLODObjectInCell

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 130 · prototype

```
void UFastGeoWorldSubsystem::ForEachHLODObjectInCell(const UWorldPartitionRuntimeCell *,TFunction<void (IWorldPartitionHLODObject *)>)
```

[Разбор связанной реализации](symbols-0245.md#sym-244331)

<a id="sym-243552"></a>

## UFastGeoWorldSubsystem::RequestAsyncRenderStateTasksBudget_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 131 · prototype

```
void UFastGeoWorldSubsystem::RequestAsyncRenderStateTasksBudget_Concurrent(float & OutAvailableTimeBudgetMS,int32 & OutAvaiableComponentsBudget,int32 & OutTimeEpoch)
```

[Разбор связанной реализации](symbols-0245.md#sym-244343)

<a id="sym-243553"></a>

## UFastGeoWorldSubsystem::CommitAsyncRenderStateTasksBudget_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 132 · prototype

```
void UFastGeoWorldSubsystem::CommitAsyncRenderStateTasksBudget_Concurrent(float InUsedTimeBudgetMS,int32 & InUsedComponentsBudget,int32 TimeEpoch)
```

[Разбор связанной реализации](symbols-0245.md#sym-244344)

<a id="sym-243554"></a>

## UFastGeoWorldSubsystem::GetOrCreateJobQueue

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 133 · prototype

```
FFastGeoAsyncRenderStateJobQueue * UFastGeoWorldSubsystem::GetOrCreateJobQueue()
```

[Разбор связанной реализации](symbols-0245.md#sym-244351)

<a id="sym-243555"></a>

## UFastGeoWorldSubsystem::WaitForAllPendingWorkCompletion

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 134 · prototype

```
void UFastGeoWorldSubsystem::WaitForAllPendingWorkCompletion()
```

[Разбор связанной реализации](symbols-0245.md#sym-244323)

<a id="sym-243556"></a>

## UFastGeoWorldSubsystem::PushRuntimeContainerForRegistration

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 135 · prototype

```
void UFastGeoWorldSubsystem::PushRuntimeContainerForRegistration(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244345)

<a id="sym-243557"></a>

## UFastGeoWorldSubsystem::PushRuntimeContainerForDestruction

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 136 · prototype

```
void UFastGeoWorldSubsystem::PushRuntimeContainerForDestruction(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244350)

<a id="sym-243558"></a>

## UFastGeoWorldSubsystem::DrainPendingRuntimeContainers

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 137 · prototype

```
void UFastGeoWorldSubsystem::DrainPendingRuntimeContainers()
```

[Разбор связанной реализации](symbols-0245.md#sym-244314)

<a id="sym-243559"></a>

## UFastGeoWorldSubsystem::RegisterContainerWithPSODeferredWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 139 · prototype

```
void UFastGeoWorldSubsystem::RegisterContainerWithPSODeferredWork(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244346)

<a id="sym-243560"></a>

## UFastGeoWorldSubsystem::UnregisterContainerWithPSODeferredWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 140 · prototype

```
void UFastGeoWorldSubsystem::UnregisterContainerWithPSODeferredWork(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244347)

<a id="sym-243561"></a>

## UFastGeoWorldSubsystem::RegisterContainerWithAsyncPSORecreateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 141 · prototype

```
void UFastGeoWorldSubsystem::RegisterContainerWithAsyncPSORecreateWork(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244348)

<a id="sym-243562"></a>

## UFastGeoWorldSubsystem::UnregisterContainerWithAsyncPSORecreateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 142 · prototype

```
void UFastGeoWorldSubsystem::UnregisterContainerWithAsyncPSORecreateWork(UFastGeoContainer * FastGeo)
```

[Разбор связанной реализации](symbols-0245.md#sym-244349)

<a id="sym-243563"></a>

## UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Add

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 162 · prototype

```
void UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Add(FFastGeoComponent * Component)
```

[Разбор связанной реализации](symbols-0245.md#sym-244328)

<a id="sym-243564"></a>

## UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Process

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 163 · prototype

```
void UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Process(UWorld * World)
```

[Разбор связанной реализации](symbols-0245.md#sym-244329)

<a id="sym-243565"></a>

## UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::IsEmpty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 164 · prototype

```
bool UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::IsEmpty() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244326)

<a id="sym-243566"></a>

## UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Reset

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 165 · prototype

```
void UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Reset()
```

[Разбор связанной реализации](symbols-0245.md#sym-244327)

<a id="sym-243567"></a>

## UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::GetComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/FastGeoWorldSubsystem.h, строка 168 · function

```
const TArray<FFastGeoRegisteredComponent> & UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::GetComponents() const
```

Границы Ctags · строки 168–168

```
168 Возвращает Components
```

<a id="sym-243568"></a>

## IFastGeoElement::IFastGeoElement

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/IFastGeoElement.h, строка 11 · function

```
IFastGeoElement::IFastGeoElement(FFastGeoElementType InType)
```

AST · строки 11–11

```
11 Инициализирует — : ElementType(InType)
11 Пустое тело функции.
```

<a id="sym-243569"></a>

## IFastGeoElement::~IFastGeoElement

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/IFastGeoElement.h, строка 12 · prototype

```
IFastGeoElement::~IFastGeoElement()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-243570"></a>

## IFastGeoElement::CastTo

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/IFastGeoElement.h, строка 16 · function

```
T * IFastGeoElement::CastTo()
```

AST · строки 16–19

```
18 Возвращает ElementType.IsA(T::Type) ? StaticCast<T*>(this) : nullptr
```

<a id="sym-243571"></a>

## IFastGeoElement::CastTo

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/IFastGeoElement.h, строка 22 · function

```
const T * IFastGeoElement::CastTo() const
```

AST · строки 22–25

```
24 Возвращает ElementType.IsA(T::Type) ? StaticCast<const T*>(this) : nullptr
```

<a id="sym-243572"></a>

## IFastGeoElement::CastToRef

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/IFastGeoElement.h, строка 28 · function

```
T & IFastGeoElement::CastToRef()
```

Границы Ctags · строки 28–32

```
30 Вызывает check(ElementType.IsA(T::Type))
31 Возвращает *StaticCast<T*>(this)
```

<a id="sym-243573"></a>

## IFastGeoElement::CastToRef

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/IFastGeoElement.h, строка 35 · function

```
const T & IFastGeoElement::CastToRef() const
```

Границы Ctags · строки 35–39

```
37 Вызывает check(ElementType.IsA(T::Type))
38 Возвращает *StaticCast<const T*>(this)
```

<a id="sym-243574"></a>

## IFastGeoElement::IsA

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/IFastGeoElement.h, строка 42 · function

```
bool IFastGeoElement::IsA() const
```

Возвращает результат ElementType.IsA с аргументами T::Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает ElementType.IsA(T::Type)
```

<a id="sym-243575"></a>

## IFastGeoElement::GetTypeID

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Internal/IFastGeoElement.h, строка 48 · function

```
uint32 IFastGeoElement::GetTypeID()
```

AST · строки 48–48

```
48 Возвращает ElementType.ID
```

<a id="sym-243576"></a>

## FFastGeoAsyncRenderStateJobQueue::FFastGeoAsyncRenderStateJobQueue

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 10 · function

```
FFastGeoAsyncRenderStateJobQueue::FFastGeoAsyncRenderStateJobQueue(FSceneInterface * InScene)
```

AST · строки 10–14

```
11 Инициализирует — : Scene(InScene)
13 Записывает в OnAllLevelsChangedHandle значение Scene->GetWorld()->OnAllLevelsChanged().AddLambda([this]() { OnUpdateLevelStreamingDone(); })
```

<a id="sym-243577"></a>

## FFastGeoAsyncRenderStateJobQueue::FFastGeoAsyncRenderStateJobQueue::__anon8714c39a0102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 13 · function

```
FFastGeoAsyncRenderStateJobQueue::FFastGeoAsyncRenderStateJobQueue::__anon8714c39a0102()
```

Лямбда AST · строки 13–13

```
13 Захват лямбды — [this]
13 Вызывает OnUpdateLevelStreamingDone()
```

<a id="sym-243578"></a>

## FFastGeoAsyncRenderStateJobQueue::~FFastGeoAsyncRenderStateJobQueue

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 16 · function

```
FFastGeoAsyncRenderStateJobQueue::~FFastGeoAsyncRenderStateJobQueue()
```

AST · строки 16–23

```
18 Вызывает Scene->GetWorld()->OnAllLevelsChanged().Remove(OnAllLevelsChangedHandle)
19 Вызывает Launch()
20 Вызывает WaitForAsyncTasksExecution()
21 Вызывает OnAsyncTasksExecuted()
22 Вызывает check(IsCompleted())
```

<a id="sym-243579"></a>

## FFastGeoAsyncRenderStateJobQueue::AddJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 25 · function

```
void FFastGeoAsyncRenderStateJobQueue::AddJob(const FJob & Job)
```

AST · строки 25–59

```
27 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoAsyncRenderStateJobQueue::AddJob)
28 Вызывает check(IsInGameThread())
30 Если (!PendingJobs.IsValid())
32   Записывает в PendingJobs значение MakeUnique<FJobSet>()
34 Вызывает PendingJobs->Add(Job)
36 Вызывает check(::IsValid(Job.FastGeo))
38 Выбор ветви — switch (Job.Type)
40   Ветка EJobType::PrecachePSOs
41     Вызывает Job.FastGeo->OnPrecachePSOsBegin_GameThread()
42     Выходит из ближайшего цикла или switch — break;
43   Ветка EJobType::CreateRenderState
44     Вызывает Job.FastGeo->OnCreateRenderStateBegin_GameThread()
45     Выходит из ближайшего цикла или switch — break;
46   Ветка EJobType::DestroyRenderState
47     Вызывает Job.FastGeo->OnDestroyRenderStateBegin_GameThread()
48     Выходит из ближайшего цикла или switch — break;
49   Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
50     Ветка EJobType::DeferredCreateRenderState
51       Вызывает Job.FastGeo->OnDeferredCreateRenderStateBegin_GameThread()
52       Выходит из ближайшего цикла или switch — break;
53     Ветка EJobType::RecreateRenderState
54       Вызывает Job.FastGeo->OnRecreateRenderStateBegin_GameThread()
55       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-243580"></a>

## FFastGeoAsyncRenderStateJobQueue::OnAsyncTasksExecuted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 61 · function

```
void FFastGeoAsyncRenderStateJobQueue::OnAsyncTasksExecuted()
```

AST · строки 61–71

```
63 Вызывает check(AreAsyncTasksExecuted())
64 Перебор — for (const FJobs& Jobs : PipedJobs)
66   Вызывает Jobs->OnPostExecute_GameThread()
68 Вызывает PipedJobs.Reset()
69 Вызывает PipeTasks.Reset()
70 Вызывает IsReadyToRunAsyncTasksEvent.Reset()
```

<a id="sym-243581"></a>

## FFastGeoAsyncRenderStateJobQueue::AreAsyncTasksExecuted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 73 · function

```
bool FFastGeoAsyncRenderStateJobQueue::AreAsyncTasksExecuted() const
```

AST · строки 73–76

```
75 Возвращает !PendingJobs.IsValid() && !Pipe.HasWork()
```

<a id="sym-243582"></a>

## FFastGeoAsyncRenderStateJobQueue::IsCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 78 · function

```
bool FFastGeoAsyncRenderStateJobQueue::IsCompleted() const
```

AST · строки 78–81

```
80 Возвращает AreAsyncTasksExecuted() && PipedJobs.IsEmpty() && PipeTasks.IsEmpty()
```

<a id="sym-243583"></a>

## FFastGeoAsyncRenderStateJobQueue::Launch

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 83 · function

```
void FFastGeoAsyncRenderStateJobQueue::Launch()
```

AST · строки 83–102

```
85 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoAsyncRenderStateJobQueue::Launch)
86 Вызывает check(IsInGameThread())
88 Если (!PendingJobs.IsValid() || PendingJobs->IsEmpty())
90   Завершает вызов без значения
94 Объявляет — FJobs& NewJobs = PipedJobs.Emplace_GetRef();
95 Записывает в NewJobs значение MoveTemp(PendingJobs)
96 Если (!IsReadyToRunAsyncTasksEvent)
98   Вызывает IsReadyToRunAsyncTasksEvent.Emplace(UE_SOURCE_LOCATION)
101 Вызывает PipeTasks.Emplace(Pipe.Launch(UE_SOURCE_LOCATION, [this, NewJobs = NewJobs.Get()]() { NewJobs->Execute(); }, *IsReadyToRunAsyncTasksEvent, UE::Tasks::ETaskPriority::BackgroundHigh))
```

<a id="sym-243584"></a>

## FFastGeoAsyncRenderStateJobQueue::Launch::__anon8714c39a0202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 101 · function

```
FFastGeoAsyncRenderStateJobQueue::Launch::__anon8714c39a0202()
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [this, NewJobs = NewJobs.Get()]
101 Вызывает NewJobs->Execute()
```

<a id="sym-243585"></a>

## FFastGeoAsyncRenderStateJobQueue::OnUpdateLevelStreamingDone

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 104 · function

```
void FFastGeoAsyncRenderStateJobQueue::OnUpdateLevelStreamingDone()
```

Передаёт управление TriggerIsReadyToRunAsyncTasksEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает TriggerIsReadyToRunAsyncTasksEvent()
```

<a id="sym-243586"></a>

## FFastGeoAsyncRenderStateJobQueue::TriggerIsReadyToRunAsyncTasksEvent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 109 · function

```
void FFastGeoAsyncRenderStateJobQueue::TriggerIsReadyToRunAsyncTasksEvent()
```

AST · строки 109–116

```
111 Если (IsReadyToRunAsyncTasksEvent)
113   Вызывает IsReadyToRunAsyncTasksEvent->Trigger()
114   Вызывает IsReadyToRunAsyncTasksEvent.Reset()
```

<a id="sym-243587"></a>

## FFastGeoAsyncRenderStateJobQueue::WaitForAsyncTasksExecution

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 118 · function

```
void FFastGeoAsyncRenderStateJobQueue::WaitForAsyncTasksExecution()
```

AST · строки 118–125

```
120 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoAsyncRenderStateJobQueue::WaitForAsyncTasksExecution)
121 Вызывает check(IsInGameThread())
123 Вызывает TriggerIsReadyToRunAsyncTasksEvent()
124 Вызывает UE::Tasks::Wait(PipeTasks)
```

<a id="sym-243588"></a>

## FFastGeoAsyncRenderStateJobQueue::Tick

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 127 · function

```
void FFastGeoAsyncRenderStateJobQueue::Tick(bool bForceWaitCompletion)
```

AST · строки 127–164

```
129 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoAsyncRenderStateJobQueue::Tick)
130 Вызывает check(IsInGameThread())
133 Вызывает Launch()
135 Ветка препроцессора — #if WITH_EDITOR
137   Если (!Scene->GetWorld()->IsGameWorld())
139     Вызывает TriggerIsReadyToRunAsyncTasksEvent()
144 Если (bForceWaitCompletion || Scene->GetWorld()->GetSubsystem<UFastGeoWorldSubsystem>()->IsWaitingForCompletion())
146   Вызывает WaitForAsyncTasksExecution()
150 Вызывает check(PipeTasks.Num() == PipedJobs.Num())
151 Цикл — for (int i = 0; i < PipeTasks.Num();)
153   Если (PipeTasks[i].IsCompleted())
155     Вызывает PipedJobs[i]->OnPostExecute_GameThread()
156     Вызывает PipeTasks.RemoveAt(i, EAllowShrinking::No)
157     Вызывает PipedJobs.RemoveAt(i, EAllowShrinking::No)
159   Иначе
161     Операция — ++i
```

<a id="sym-243589"></a>

## FFastGeoAsyncRenderStateJobQueue::FJobSet::Execute

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 166 · function

```
void FFastGeoAsyncRenderStateJobQueue::FJobSet::Execute() const
```

Границы Ctags · строки 166–173

```
168 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoAsyncRenderStateJobQueue::ExecuteJobs)
169 Перебор — for (const FJob& Job : Jobs)
171   Вызывает Job.Execute()
```

<a id="sym-243590"></a>

## FFastGeoAsyncRenderStateJobQueue::FJobSet::OnPostExecute_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 175 · function

```
void FFastGeoAsyncRenderStateJobQueue::FJobSet::OnPostExecute_GameThread() const
```

Границы Ctags · строки 175–182

```
177 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoAsyncRenderStateJobQueue::OnPostExecute_GameThread)
178 Перебор — for (const FJob& Job : Jobs)
180   Вызывает Job.OnPostExecute_GameThread()
```

<a id="sym-243591"></a>

## FFastGeoAsyncRenderStateJobQueue::FJob::Execute

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 184 · function

```
void FFastGeoAsyncRenderStateJobQueue::FJob::Execute() const
```

Границы Ctags · строки 184–224

```
186 Если (::IsValid(FastGeo))
188   Выбор ветви — switch (Type)
190     Ветка EJobType::PrecachePSOs
192       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoAsyncRenderStateJobQueue::PrecachePSOs)
193       Вызывает FastGeo->OnPrecachePSOs_Concurrent()
195       Выходит из ближайшего цикла или switch — break;
196     Ветка EJobType::CreateRenderState
198       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoAsyncRenderStateJobQueue::CreateRenderState)
199       Вызывает FastGeo->OnCreateRenderState_Concurrent()
201       Выходит из ближайшего цикла или switch — break;
202     Ветка EJobType::DestroyRenderState
204       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoAsyncRenderStateJobQueue::DestroyRenderState)
205       Вызывает FastGeo->OnDestroyRenderState_Concurrent()
207       Выходит из ближайшего цикла или switch — break;
208     Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
209       Ветка EJobType::DeferredCreateRenderState
211         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoAsyncRenderStateJobQueue::DeferredCreateRenderState)
212         Вызывает FastGeo->OnDeferredCreateRenderState_Concurrent()
214         Выходит из ближайшего цикла или switch — break;
215       Ветка EJobType::RecreateRenderState
217         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoAsyncRenderStateJobQueue::RecreateRenderState)
218         Вызывает FastGeo->OnRecreateRenderState_Concurrent()
220         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-243592"></a>

## FFastGeoAsyncRenderStateJobQueue::FJob::OnPostExecute_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoAsyncRenderStateJobQueue.cpp, строка 226 · function

```
void FFastGeoAsyncRenderStateJobQueue::FJob::OnPostExecute_GameThread() const
```

Границы Ctags · строки 226–251

```
228 Если (::IsValid(FastGeo))
230   Выбор ветви — switch (Type)
232     Ветка EJobType::PrecachePSOs
233       Вызывает FastGeo->OnPrecachePSOsEnd_GameThread()
234       Выходит из ближайшего цикла или switch — break;
235     Ветка EJobType::CreateRenderState
236       Вызывает FastGeo->OnCreateRenderStateEnd_GameThread()
237       Выходит из ближайшего цикла или switch — break;
238     Ветка EJobType::DestroyRenderState
239       Вызывает FastGeo->OnDestroyRenderStateEnd_GameThread()
240       Выходит из ближайшего цикла или switch — break;
241     Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
242       Ветка EJobType::DeferredCreateRenderState
243         Вызывает FastGeo->OnDeferredCreateRenderStateEnd_GameThread()
244         Выходит из ближайшего цикла или switch — break;
245       Ветка EJobType::RecreateRenderState
246         Вызывает FastGeo->OnRecreateRenderStateEnd_GameThread()
247         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-243593"></a>

## FFastGeoComponent::FFastGeoComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 14 · function

```
FFastGeoComponent::FFastGeoComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 14–20

```
15 Инициализирует — : Super(InType) , ComponentIndex(InComponentIndex) , Owner(nullptr) , Lock(MakeUnique<FRWLock>())
19 Пустое тело функции.
```

<a id="sym-243594"></a>

## FFastGeoComponent::FFastGeoComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 22 · function

```
FFastGeoComponent::FFastGeoComponent(const FFastGeoComponent & Other)
```

AST · строки 22–36

```
23 Инициализирует — : Super(Other) , ComponentIndex(Other.ComponentIndex) , LocalTransform(Other.LocalTransform) , WorldTransform(Other.WorldTransform) , DetailMode(Other.DetailMode) , Owner(Other.Owner) , Lock(MakeUnique<FRWLock>()) #ifdef FASTGEO_DEBUG_PHYSICS , PhysicsStateCreation(EPhysicsStateCreation::NotCreated) #endif , ProxyState(EProxyCreationState::None) , bRenderStateDirty(false)
35 Пустое тело функции.
```

<a id="sym-243595"></a>

## FFastGeoComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 39 · function

```
void FFastGeoComponent::InitializeFromComponent(UActorComponent * InComponent)
```

AST · строки 39–62

```
41 Объявляет — USceneComponent* SceneComponent = CastChecked<USceneComponent>(InComponent);
49 Объявляет — TArray<USceneComponent*, TInlineAllocator<8>> AttachChain;
50 Цикл — for (USceneComponent* ChainComponent = SceneComponent; ChainComponent != nullptr; ChainComponent = ChainComponent->GetAttachParent())
52   Вызывает AttachChain.Add(ChainComponent)
54 Цикл — for (int32 ChainIndex = AttachChain.Num() - 1; ChainIndex >= 0; --ChainIndex)
56   Вызывает AttachChain[ChainIndex]->UpdateComponentToWorld()
59 Записывает в LocalTransform значение SceneComponent->GetComponentToWorld()
60 Записывает в WorldTransform значение LocalTransform
61 Записывает в DetailMode значение SceneComponent->DetailMode
```

<a id="sym-243596"></a>

## operator <<

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 65 · function

```
FArchive & operator <<(FArchive & Ar,FFastGeoComponent & Component)
```

Границы Ctags · строки 65–69

```
67 Вызывает Component.Serialize(Ar)
68 Возвращает Ar
```

<a id="sym-243597"></a>

## FFastGeoComponent::SetOwnerComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 71 · function

```
void FFastGeoComponent::SetOwnerComponentCluster(FFastGeoComponentCluster * InOwner)
```

AST · строки 71–75

```
73 Вызывает check(InOwner)
74 Записывает в Owner значение InOwner
```

<a id="sym-243598"></a>

## FFastGeoComponent::GetOwnerComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 77 · function

```
FFastGeoComponentCluster * FFastGeoComponent::GetOwnerComponentCluster() const
```

AST · строки 77–80

```
79 Возвращает Owner
```

<a id="sym-243599"></a>

## FFastGeoComponent::GetOwnerContainer

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 82 · function

```
UFastGeoContainer * FFastGeoComponent::GetOwnerContainer() const
```

AST · строки 82–86

```
84 Вызывает check(GetOwnerComponentCluster())
85 Возвращает GetOwnerComponentCluster()->GetOwnerContainer()
```

<a id="sym-243600"></a>

## FFastGeoComponent::GetWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 88 · function

```
UWorld * FFastGeoComponent::GetWorld() const
```

AST · строки 88–91

```
90 Возвращает GetOwnerContainer()->GetWorld()
```

<a id="sym-243601"></a>

## FFastGeoComponent::GetScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 93 · function

```
FSceneInterface * FFastGeoComponent::GetScene() const
```

AST · строки 93–96

```
95 Возвращает GetOwnerContainer()->GetScene()
```

<a id="sym-243602"></a>

## FFastGeoComponent::GetPhysicsScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 98 · function

```
FPhysScene * FFastGeoComponent::GetPhysicsScene() const
```

AST · строки 98–101

```
100 Возвращает GetOwnerContainer()->GetPhysicsScene()
```

<a id="sym-243603"></a>

## FFastGeoComponent::GetWorldTimeSeconds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 103 · function

```
float FFastGeoComponent::GetWorldTimeSeconds() const
```

AST · строки 103–106

```
105 Возвращает GetOwnerContainer()->GetWorldTimeSeconds()
```

<a id="sym-243604"></a>

## FFastGeoComponent::GetDebugColor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 108 · function

```
FLinearColor FFastGeoComponent::GetDebugColor() const
```

AST · строки 108–111

```
110 Возвращает UFastGeoWorldSubsystem::IsEnableDebugView() ? FLinearColor::Blue : FLinearColor::White
```

<a id="sym-243605"></a>

## FFastGeoComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 113 · function

```
void FFastGeoComponent::Serialize(FArchive & Ar)
```

AST · строки 113–119

```
115 Операция — Ar << ComponentIndex
116 Операция — Ar << LocalTransform
117 Операция — Ar << WorldTransform
118 Операция — Ar << DetailMode
```

<a id="sym-243606"></a>

## FFastGeoComponent::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 121 · function

```
void FFastGeoComponent::ApplyWorldTransform(const FTransform & InTransform)
```

AST · строки 121–125

```
123 Вызывает check(!GetOwnerContainer()->IsRegistered())
124 Записывает в WorldTransform значение LocalTransform * InTransform
```

<a id="sym-243607"></a>

## FFastGeoComponent::OnAsyncCreatePhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 127 · function

```
void FFastGeoComponent::OnAsyncCreatePhysicsState()
```

AST · строки 127–134

```
129 Ветка препроцессора — #ifdef FASTGEO_DEBUG_PHYSICS
130   Вызывает check(IsCollisionEnabled())
131   Вызывает check(PhysicsStateCreation == EPhysicsStateCreation::NotCreated)
132   Записывает в PhysicsStateCreation значение EPhysicsStateCreation::Creating
```

<a id="sym-243608"></a>

## FFastGeoComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 136 · function

```
void FFastGeoComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

AST · строки 136–142

```
138 Ветка препроцессора — #ifdef FASTGEO_DEBUG_PHYSICS
139   Вызывает check(PhysicsStateCreation == EPhysicsStateCreation::Creating)
140   Записывает в PhysicsStateCreation значение EPhysicsStateCreation::Created
```

<a id="sym-243609"></a>

## FFastGeoComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 144 · function

```
void FFastGeoComponent::OnAsyncDestroyPhysicsStateBegin_GameThread()
```

AST · строки 144–150

```
146 Ветка препроцессора — #ifdef FASTGEO_DEBUG_PHYSICS
147   Вызывает check(PhysicsStateCreation == EPhysicsStateCreation::Created)
148   Записывает в PhysicsStateCreation значение EPhysicsStateCreation::Destroying
```

<a id="sym-243610"></a>

## FFastGeoComponent::OnAsyncDestroyPhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 152 · function

```
void FFastGeoComponent::OnAsyncDestroyPhysicsState()
```

AST · строки 152–157

```
154 Ветка препроцессора — #ifdef FASTGEO_DEBUG_PHYSICS
155   Вызывает check(IsCollisionEnabled())
```

<a id="sym-243611"></a>

## FFastGeoComponent::OnAsyncDestroyPhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 159 · function

```
void FFastGeoComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

AST · строки 159–165

```
161 Ветка препроцессора — #ifdef FASTGEO_DEBUG_PHYSICS
162   Вызывает check(PhysicsStateCreation == EPhysicsStateCreation::Destroying)
163   Записывает в PhysicsStateCreation значение EPhysicsStateCreation::NotCreated
```

<a id="sym-243612"></a>

## FFastGeoComponent::IsRenderStateCreated

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 167 · function

```
bool FFastGeoComponent::IsRenderStateCreated() const
```

Результат определяет оператор == для левого операнда ProxyState и правого операнда EProxyCreationState::Created.

AST · строки 167–170

```
169 Возвращает ProxyState == EProxyCreationState::Created
```

<a id="sym-243613"></a>

## FFastGeoComponent::IsRenderStateDelayed

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 172 · function

```
bool FFastGeoComponent::IsRenderStateDelayed() const
```

Результат определяет оператор == для левого операнда ProxyState и правого операнда EProxyCreationState::Delayed.

AST · строки 172–175

```
174 Возвращает ProxyState == EProxyCreationState::Delayed
```

<a id="sym-243614"></a>

## FFastGeoComponent::IsRenderStateDirty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 177 · function

```
bool FFastGeoComponent::IsRenderStateDirty() const
```

AST · строки 177–180

```
179 Возвращает bRenderStateDirty
```

<a id="sym-243615"></a>

## FFastGeoComponent::MarkRenderStateDirty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 182 · function

```
void FFastGeoComponent::MarkRenderStateDirty(bool bEvenIfNotCreated)
```

AST · строки 182–192

```
184 Вызывает check(IsInGameThread())
185 Если ((IsRenderStateCreated() || IsRenderStateDelayed() || bEvenIfNotCreated) && !IsRenderStateDirty())
187   Записывает в bRenderStateDirty значение true
189   Объявляет — UFastGeoWorldSubsystem* WorldSubsystem = GetWorld()->GetSubsystemChecked<UFastGeoWorldSubsystem>();
190   Вызывает WorldSubsystem->AddToComponentsPendingRecreate(this)
```

<a id="sym-243616"></a>

## FFastGeoComponent::ShouldComponentAddToRenderScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 194 · function

```
bool FFastGeoComponent::ShouldComponentAddToRenderScene() const
```

AST · строки 194–203

```
196 Если (!FApp::CanEverRender())
198   Возвращает false
202 Возвращает DetailMode <= GetCachedScalabilityCVars().DetailMode
```

<a id="sym-243617"></a>

## FFastGeoComponent::ShouldPrecachePSOs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponent.cpp, строка 206 · function

```
bool FFastGeoComponent::ShouldPrecachePSOs() const
```

AST · строки 206–209

```
208 Возвращает FApp::CanEverRender() && IsComponentPSOPrecachingEnabled() && !GetPSOPrecacheComponentData().IsPSOPrecacheCalled()
```

<a id="sym-243618"></a>

## FFastGeoComponentCluster::FFastGeoComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 12 · function

```
FFastGeoComponentCluster::FFastGeoComponentCluster(UFastGeoContainer * InOwner,FName InName,FFastGeoElementType InType)
```

AST · строки 12–18

```
13 Инициализирует — : Super(InType) , Owner(InOwner) , Name(InName.ToString()) , ComponentClusterIndex(INDEX_NONE)
17 Пустое тело функции.
```

<a id="sym-243619"></a>

## FFastGeoComponentCluster::FFastGeoComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 20 · function

```
FFastGeoComponentCluster::FFastGeoComponentCluster(const FFastGeoComponentCluster & InOther)
```

AST · строки 20–35

```
21 Инициализирует — : Super(InOther.ElementType)
23 Записывает в ComponentClusterIndex значение InOther.ComponentClusterIndex
24 Записывает в Owner значение InOther.Owner
25 Записывает в Name значение InOther.Name
26 Записывает в StaticMeshComponents значение InOther.StaticMeshComponents
27 Записывает в InstancedStaticMeshComponents значение InOther.InstancedStaticMeshComponents
28 Записывает в SkinnedMeshComponents значение InOther.SkinnedMeshComponents
29 Записывает в InstancedSkinnedMeshComponents значение InOther.InstancedSkinnedMeshComponents
30 Записывает в ProceduralISMComponents значение InOther.ProceduralISMComponents
31 Записывает в DecalComponents значение InOther.DecalComponents
32 Записывает в RectLightComponents значение InOther.RectLightComponents
33 Записывает в SpotLightComponents значение InOther.SpotLightComponents
34 Записывает в PointLightComponents значение InOther.PointLightComponents
```

<a id="sym-243620"></a>

## operator <<

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 37 · function

```
FArchive & operator <<(FArchive & Ar,FFastGeoComponentCluster & ComponentCluster)
```

Границы Ctags · строки 37–41

```
39 Вызывает ComponentCluster.Serialize(Ar)
40 Возвращает Ar
```

<a id="sym-243621"></a>

## FFastGeoComponentCluster::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 43 · function

```
void FFastGeoComponentCluster::Serialize(FArchive & Ar)
```

AST · строки 43–48

```
45 Операция — Ar << Name
46 Операция — Ar << ComponentClusterIndex
47 Вызывает ForEachComponentArray([&Ar](auto& Array) { Ar << Array; })
```

<a id="sym-243622"></a>

## FFastGeoComponentCluster::Serialize::__anon807685300102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 47 · function

```
FFastGeoComponentCluster::Serialize::__anon807685300102(auto& Array)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [&Ar]
47 Операция — Ar << Array
```

<a id="sym-243623"></a>

## FFastGeoComponentCluster::InitializeDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 50 · function

```
void FFastGeoComponentCluster::InitializeDynamicProperties()
```

AST · строки 50–57

```
52 Вызывает ForEachComponent([this](FFastGeoComponent& Component) { Component.SetOwnerComponentCluster(this); Component.InitializeDynamicProperties(); })
```

<a id="sym-243624"></a>

## FFastGeoComponentCluster::InitializeDynamicProperties::__anon807685300202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 53 · function

```
FFastGeoComponentCluster::InitializeDynamicProperties::__anon807685300202(FFastGeoComponent& Component)
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — [this]
54 Вызывает Component.SetOwnerComponentCluster(this)
55 Вызывает Component.InitializeDynamicProperties()
```

<a id="sym-243625"></a>

## FFastGeoComponentCluster::SetOwnerContainer

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 59 · function

```
void FFastGeoComponentCluster::SetOwnerContainer(UFastGeoContainer * InOwner)
```

AST · строки 59–63

```
61 Вызывает check(InOwner)
62 Записывает в Owner значение InOwner
```

<a id="sym-243626"></a>

## FFastGeoComponentCluster::SetComponentClusterIndex

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 65 · function

```
void FFastGeoComponentCluster::SetComponentClusterIndex(int32 InComponentClusterIndex)
```

Выполняет присваивание ComponentClusterIndex из InComponentClusterIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в ComponentClusterIndex значение InComponentClusterIndex
```

<a id="sym-243627"></a>

## FFastGeoComponentCluster::GetOwnerContainer

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 70 · function

```
UFastGeoContainer * FFastGeoComponentCluster::GetOwnerContainer() const
```

AST · строки 70–73

```
72 Возвращает Owner
```

<a id="sym-243628"></a>

## FFastGeoComponentCluster::GetComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 75 · function

```
FFastGeoComponent * FFastGeoComponentCluster::GetComponent(uint32 InComponentTypeID,int32 InComponentIndex)
```

AST · строки 75–115

```
77 Если (FFastGeoInstancedStaticMeshComponent::Type.IsSameTypeID(InComponentTypeID))
79   Возвращает InstancedStaticMeshComponents.IsValidIndex(InComponentIndex) ? &InstancedStaticMeshComponents[InComponentIndex] : nullptr
81 Иначе
81   Если (FFastGeoStaticMeshComponent::Type.IsSameTypeID(InComponentTypeID))
83     Возвращает StaticMeshComponents.IsValidIndex(InComponentIndex) ? &StaticMeshComponents[InComponentIndex] : nullptr
85   Иначе
85     Если (FFastGeoInstancedSkinnedMeshComponent::Type.IsSameTypeID(InComponentTypeID))
87       Возвращает InstancedSkinnedMeshComponents.IsValidIndex(InComponentIndex) ? &InstancedSkinnedMeshComponents[InComponentIndex] : nullptr
89     Иначе
89       Если (FFastGeoSkinnedMeshComponent::Type.IsSameTypeID(InComponentTypeID))
91         Возвращает SkinnedMeshComponents.IsValidIndex(InComponentIndex) ? &SkinnedMeshComponents[InComponentIndex] : nullptr
93       Иначе
93         Если (FFastGeoProceduralISMComponent::Type.IsSameTypeID(InComponentTypeID))
95           Возвращает ProceduralISMComponents.IsValidIndex(InComponentIndex) ? &ProceduralISMComponents[InComponentIndex] : nullptr
97         Иначе
97           Если (FFastGeoDecalComponent::Type.IsSameTypeID(InComponentTypeID))
99             Возвращает DecalComponents.IsValidIndex(InComponentIndex) ? &DecalComponents[InComponentIndex] : nullptr
101           Иначе
101             Если (FFastGeoRectLightComponent::Type.IsSameTypeID(InComponentTypeID))
103               Возвращает RectLightComponents.IsValidIndex(InComponentIndex) ? &RectLightComponents[InComponentIndex] : nullptr
105             Иначе
105               Если (FFastGeoSpotLightComponent::Type.IsSameTypeID(InComponentTypeID))
107                 Возвращает SpotLightComponents.IsValidIndex(InComponentIndex) ? &SpotLightComponents[InComponentIndex] : nullptr
109               Иначе
109                 Если (FFastGeoPointLightComponent::Type.IsSameTypeID(InComponentTypeID))
111                   Возвращает PointLightComponents.IsValidIndex(InComponentIndex) ? &PointLightComponents[InComponentIndex] : nullptr
113 Вызывает check(false)
114 Возвращает nullptr
```

<a id="sym-243629"></a>

## FFastGeoComponentCluster::GetLevel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 117 · function

```
ULevel * FFastGeoComponentCluster::GetLevel() const
```

AST · строки 117–120

```
119 Возвращает GetOwnerContainer()->GetLevel()
```

<a id="sym-243630"></a>

## FFastGeoComponentCluster::UpdateVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 122 · function

```
void FFastGeoComponentCluster::UpdateVisibility()
```

AST · строки 122–158

```
124 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoComponentCluster::UpdateVisibility)
126 Объявляет — TArray<FFastGeoPrimitiveComponent*> ShowComponents;
127 Объявляет — TArray<FFastGeoPrimitiveComponent*> HideComponents;
128 Вызывает ForEachComponent<FFastGeoComponent>([&ShowComponents, &HideComponents](FFastGeoComponent& Component) { if (FFastGeoPrimitiveComponent* PrimitiveComponent = Component.CastTo<FFastGeoPrimitiveComponent>()) { FWriteScopeLock WriteLock(*PrimitiveComponent->Lock.Get()); const bool bOldIsDrawnInGame = PrimitiveComponent->IsDrawnInGame(); PrimitiveComponent->UpdateVisibility(); const bool bIsDrawnInGame = PrimitiveComponent->IsDrawnInGame(); if (bIsDrawnInGame != bOldIsDrawnInGame) { if (FPrimitiveSceneProxy* SceneProxy = PrimitiveComponent->GetSceneProxy()) { if (bIsDrawnInGame) { ShowComponents.Add(PrimitiveComponent); } else { HideComponents.Add(PrimitiveComponent); } } } } else { Component.UpdateVisibility(); } })
157 Вызывает UpdateVisibility_Internal(MoveTemp(ShowComponents), MoveTemp(HideComponents))
```

<a id="sym-243631"></a>

## FFastGeoComponentCluster::UpdateVisibility::__anon807685300302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 129 · function

```
FFastGeoComponentCluster::UpdateVisibility::__anon807685300302(FFastGeoComponent& Component)
```

Лямбда AST · строки 129–155

```
128 Захват лямбды — [&ShowComponents, &HideComponents]
130 Если (FFastGeoPrimitiveComponent* PrimitiveComponent = Component.CastTo<FFastGeoPrimitiveComponent>())
132   Объявляет — FWriteScopeLock WriteLock(*PrimitiveComponent->Lock.Get());
133   Объявляет — const bool bOldIsDrawnInGame = PrimitiveComponent->IsDrawnInGame();
134   Вызывает PrimitiveComponent->UpdateVisibility()
135   Объявляет — const bool bIsDrawnInGame = PrimitiveComponent->IsDrawnInGame();
136   Если (bIsDrawnInGame != bOldIsDrawnInGame)
138     Если (FPrimitiveSceneProxy* SceneProxy = PrimitiveComponent->GetSceneProxy())
140       Если (bIsDrawnInGame)
142         Вызывает ShowComponents.Add(PrimitiveComponent)
144       Иначе
146         Вызывает HideComponents.Add(PrimitiveComponent)
151 Иначе
153   Вызывает Component.UpdateVisibility()
```

<a id="sym-243632"></a>

## FFastGeoComponentCluster::ForceUpdateVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 160 · function

```
void FFastGeoComponentCluster::ForceUpdateVisibility(const TArray<FFastGeoPrimitiveComponent * > & Components,int32 UpdateCounter)
```

AST · строки 160–185

```
162 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoComponentCluster::ForceUpdateVisibility)
164 Объявляет — TArray<FFastGeoPrimitiveComponent*> ShowComponents;
165 Объявляет — TArray<FFastGeoPrimitiveComponent*> HideComponents;
166 Перебор — for (FFastGeoPrimitiveComponent* Component : Components)
168   Объявляет — FWriteScopeLock WriteLock(*Component->Lock.Get());
169   Вызывает Component->UpdateVisibility()
170   Объявляет — const bool bIsDrawnInGame = Component->IsDrawnInGame();
171   Если (FPrimitiveSceneProxy* SceneProxy = Component->GetSceneProxy())
173     Если (bIsDrawnInGame)
175       Вызывает ShowComponents.Add(Component)
177     Иначе
179       Вызывает HideComponents.Add(Component)
184 Вызывает UpdateVisibility_Internal(MoveTemp(ShowComponents), MoveTemp(HideComponents), ++UpdateCounter)
```

<a id="sym-243633"></a>

## FFastGeoComponentCluster::ForceUpdateVisibilityOrDeferTask

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 187 · function

```
void FFastGeoComponentCluster::ForceUpdateVisibilityOrDeferTask(const TArray<FFastGeoPrimitiveComponent * > & Components,int32 UpdateCounter)
```

AST · строки 187–206

```
189 Если (UpdateCounter <= 1)
191   Вызывает ForceUpdateVisibility(Components, UpdateCounter)
192   Завершает вызов без значения
197 Объявляет — FWeakFastGeoComponentCluster ClusterWeak(this);
198 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([ClusterWeak, Components, UpdateCounter](float) -> bool { if (FFastGeoComponentCluster* Cluster = ClusterWeak.Get()) { Cluster->ForceUpdateVisibility(Components, UpdateCounter); } return false; }))
```

<a id="sym-243634"></a>

## FFastGeoComponentCluster::ForceUpdateVisibilityOrDeferTask::__anon807685300402

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 199 · function

```
bool FFastGeoComponentCluster::ForceUpdateVisibilityOrDeferTask::__anon807685300402(float)
```

Лямбда AST · строки 199–205

```
198 Захват лямбды — [ClusterWeak, Components, UpdateCounter]
200 Если (FFastGeoComponentCluster* Cluster = ClusterWeak.Get())
202   Вызывает Cluster->ForceUpdateVisibility(Components, UpdateCounter)
204 Возвращает false
```

<a id="sym-243635"></a>

## FFastGeoComponentCluster::UpdateVisibility_Internal

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 208 · function

```
void FFastGeoComponentCluster::UpdateVisibility_Internal(TArray<FFastGeoPrimitiveComponent * > && ShowComponents,TArray<FFastGeoPrimitiveComponent * > && HideComponents,int32 UpdateCounter)
```

AST · строки 208–259

```
210 Если (!ShowComponents.IsEmpty() || !HideComponents.IsEmpty())
212   Объявляет — FWeakFastGeoComponentCluster ClusterWeak(this);
213   Вызывает ENQUEUE_RENDER_COMMAND()([ClusterWeak, UpdateCounter, ShowComponents = MoveTemp(ShowComponents), HideComponents = MoveTemp(HideComponents)](FRHICommandListBase&) mutable { TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoComponentCluster::UpdateVisibility_RenderThread); if (!ClusterWeak.Get()) { return; } TArray<FFastGeoPrimitiveComponent*> NotReadyComponents; auto ProcessComponents = [&NotReadyComponents](TArray<FFastGeoPrimitiveComponent*>& InOutComponents, bool bShow) { for (FFastGeoPrimitiveComponent* Component : InOutComponents) { FReadScopeLock ReadLock(*Component->Lock.Get()); if (FPrimitiveSceneProxy* Proxy = Component->GetSceneProxy()) { // Test whether the primitive was added to the scene (or is pending) FPrimitiveSceneInfo* PrimitiveSceneInfo = Proxy->GetPrimitiveSceneInfo(); if (!PrimitiveSceneInfo->IsIndexValid()) { NotReadyComponents.Add(Component); } else { Proxy->GetScene().UpdatePrimitivesIsDrawn_RenderThread(MakeArrayView(&Proxy, 1), bShow); } } } }; ProcessComponents(ShowComponents, true); ProcessComponents(HideComponents, false); if (!NotReadyComponents.IsEmpty()) { UE::Tasks::Launch(TEXT("ForceUpdateVisibility"), [ClusterWeak, UpdateCounter, NotReadyComponents = MoveTemp(NotReadyComponents)]() { if (FFastGeoComponentCluster* Cluster = ClusterWeak.Get()) { Cluster->ForceUpdateVisibilityOrDeferTask(NotReadyComponents, UpdateCounter); } }, LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadNormalPri); } })
```

<a id="sym-243636"></a>

## FFastGeoComponentCluster::UpdateVisibility_Internal::__anon807685300502

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 214 · function

```
FFastGeoComponentCluster::UpdateVisibility_Internal::__anon807685300502(FRHICommandListBase&)
```

Лямбда AST · строки 214–257

```
213 Захват лямбды — [ClusterWeak, UpdateCounter, ShowComponents = MoveTemp(ShowComponents), HideComponents = MoveTemp(HideComponents)]
215 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoComponentCluster::UpdateVisibility_RenderThread)
217 Если (!ClusterWeak.Get())
219   Завершает вызов без значения
222 Объявляет — TArray<FFastGeoPrimitiveComponent*> NotReadyComponents;
223 Объявляет — auto ProcessComponents = [&NotReadyComponents](TArray<FFastGeoPrimitiveComponent*>& InOutComponents, bool bShow) { for (FFastGeoPrimitiveComponent* Component : InOutComponents) { FReadScopeLock ReadLock(*Component->Lock.Get()); if (FPrimitiveSceneProxy* Proxy = Component->GetSceneProxy()) { // Test whether the primitive was added to the scene (or is pending) FPrimitiveSceneInfo* PrimitiveSceneInfo = Proxy->GetPrimitiveSceneInfo(); if (!PrimitiveSceneInfo->IsIndexValid()) { NotReadyComponents.Add(Component); } else { Proxy->GetScene().UpdatePrimitivesIsDrawn_RenderThread(MakeArrayView(&Proxy, 1), bShow); } } } };
244 Вызывает ProcessComponents(ShowComponents, true)
245 Вызывает ProcessComponents(HideComponents, false)
247 Если (!NotReadyComponents.IsEmpty())
249   Вызывает UE::Tasks::Launch(TEXT("ForceUpdateVisibility"), [ClusterWeak, UpdateCounter, NotReadyComponents = MoveTemp(NotReadyComponents)]() { if (FFastGeoComponentCluster* Cluster = ClusterWeak.Get()) { Cluster->ForceUpdateVisibilityOrDeferTask(NotReadyComponents, UpdateCounter); } }, LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadNormalPri)
```

<a id="sym-243637"></a>

## FFastGeoComponentCluster::UpdateVisibility_Internal::__anon807685300502::__anon807685300602

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 224 · function

```
FFastGeoComponentCluster::UpdateVisibility_Internal::__anon807685300502::__anon807685300602(TArray<FFastGeoPrimitiveComponent*>& InOutComponents, bool bShow)
```

Лямбда AST · строки 224–242

```
223 Захват лямбды — [&NotReadyComponents]
225 Перебор — for (FFastGeoPrimitiveComponent* Component : InOutComponents)
227   Объявляет — FReadScopeLock ReadLock(*Component->Lock.Get());
228   Если (FPrimitiveSceneProxy* Proxy = Component->GetSceneProxy())
231     Объявляет — FPrimitiveSceneInfo* PrimitiveSceneInfo = Proxy->GetPrimitiveSceneInfo();
232     Если (!PrimitiveSceneInfo->IsIndexValid())
234       Вызывает NotReadyComponents.Add(Component)
236     Иначе
238       Вызывает Proxy->GetScene().UpdatePrimitivesIsDrawn_RenderThread(MakeArrayView(&Proxy, 1), bShow)
```

<a id="sym-243638"></a>

## FFastGeoComponentCluster::UpdateVisibility_Internal::__anon807685300502::__anon807685300702

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 250 · function

```
FFastGeoComponentCluster::UpdateVisibility_Internal::__anon807685300502::__anon807685300702()
```

Лямбда AST · строки 250–255

```
249 Захват лямбды — [ClusterWeak, UpdateCounter, NotReadyComponents = MoveTemp(NotReadyComponents)]
251 Если (FFastGeoComponentCluster* Cluster = ClusterWeak.Get())
253   Вызывает Cluster->ForceUpdateVisibilityOrDeferTask(NotReadyComponents, UpdateCounter)
```

<a id="sym-243639"></a>

## FFastGeoComponentCluster::AddComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 261 · function

```
FFastGeoComponent & FFastGeoComponentCluster::AddComponent(FFastGeoElementType InComponentType)
```

Границы Ctags · строки 261–312

```
263 Объявляет — FFastGeoComponent* NewComponent = nullptr;
265 Если (InComponentType == FFastGeoInstancedStaticMeshComponent::Type)
267   Записывает в NewComponent значение &InstancedStaticMeshComponents.Emplace_GetRef(InstancedStaticMeshComponents.Num())
269 Иначе
269   Если (InComponentType == FFastGeoStaticMeshComponent::Type)
271     Записывает в NewComponent значение &StaticMeshComponents.Emplace_GetRef(StaticMeshComponents.Num())
273   Иначе
273     Если (InComponentType == FFastGeoSkinnedMeshComponent::Type)
275       Записывает в NewComponent значение &SkinnedMeshComponents.Emplace_GetRef(SkinnedMeshComponents.Num())
277     Иначе
277       Если (InComponentType == FFastGeoInstancedSkinnedMeshComponent::Type)
279         Записывает в NewComponent значение &InstancedSkinnedMeshComponents.Emplace_GetRef(InstancedSkinnedMeshComponents.Num())
281       Иначе
281         Если (InComponentType == FFastGeoProceduralISMComponent::Type)
283           Записывает в NewComponent значение &ProceduralISMComponents.Emplace_GetRef(ProceduralISMComponents.Num())
285         Иначе
285           Если (InComponentType == FFastGeoDecalComponent::Type)
287             Записывает в NewComponent значение &DecalComponents.Emplace_GetRef(DecalComponents.Num())
289           Иначе
289             Если (InComponentType == FFastGeoRectLightComponent::Type)
291               Записывает в NewComponent значение &RectLightComponents.Emplace_GetRef(RectLightComponents.Num())
293             Иначе
293               Если (InComponentType == FFastGeoSpotLightComponent::Type)
295                 Записывает в NewComponent значение &SpotLightComponents.Emplace_GetRef(SpotLightComponents.Num())
297               Иначе
297                 Если (InComponentType == FFastGeoPointLightComponent::Type)
299                   Записывает в NewComponent значение &PointLightComponents.Emplace_GetRef(PointLightComponents.Num())
301                 Иначе
303                   Вызывает unimplemented()
306 Если (NewComponent)
308   Вызывает NewComponent->SetOwnerComponentCluster(this)
311 Возвращает *NewComponent
```

<a id="sym-243640"></a>

## FFastGeoComponentCluster::HasComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 314 · function

```
bool FFastGeoComponentCluster::HasComponents() const
```

AST · строки 314–323

```
316 Объявляет — bool bHasAny = false;
317 Вызывает ForEachComponentArray([&bHasAny](const auto& Array) -> bool { bHasAny = Array.Num() > 0; return !bHasAny; })
322 Возвращает bHasAny
```

<a id="sym-243641"></a>

## FFastGeoComponentCluster::HasComponents::__anon807685300802

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 318 · function

```
bool FFastGeoComponentCluster::HasComponents::__anon807685300802(const auto& Array)
```

Лямбда AST · строки 318–321

```
317 Захват лямбды — [&bHasAny]
319 Записывает в bHasAny значение Array.Num() > 0
320 Возвращает !bHasAny
```

<a id="sym-243642"></a>

## FFastGeoComponentCluster::SerializeWithComponentFilter

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 326 · function

```
void FFastGeoComponentCluster::SerializeWithComponentFilter(FArchive & Ar,TFunctionRef<bool (const FFastGeoComponent &)> ShouldSerializeComponent)
```

AST · строки 326–340

```
328 Операция — Ar << Name
329 Операция — Ar << ComponentClusterIndex
330 Вызывает ForEachComponentArray([&](auto& Array) { for (auto& Component : Array) { if (ShouldSerializeComponent(Component)) { Ar << Component; } } })
```

<a id="sym-243643"></a>

## FFastGeoComponentCluster::SerializeWithComponentFilter::__anon807685300902

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 331 · function

```
FFastGeoComponentCluster::SerializeWithComponentFilter::__anon807685300902(auto& Array)
```

Лямбда AST · строки 331–339

```
330 Захват лямбды — [&]
332 Перебор — for (auto& Component : Array)
334   Если (ShouldSerializeComponent(Component))
336     Операция — Ar << Component
```

<a id="sym-243644"></a>

## FFastGeoComponentCluster::StripRenderOnlyComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 344 · function

```
int32 FFastGeoComponentCluster::StripRenderOnlyComponents()
```

AST · строки 344–375

```
346 Вызывает check(!FApp::CanEverRender())
348 Объявляет — int32 NumStripped = 0;
351 Объявляет — auto StripAllComponents = [&NumStripped](auto& Array) { NumStripped += Array.Num(); Array.Empty(); };
356 Вызывает StripAllComponents(DecalComponents)
357 Вызывает StripAllComponents(PointLightComponents)
358 Вызывает StripAllComponents(SpotLightComponents)
359 Вызывает StripAllComponents(RectLightComponents)
363 Вызывает ForEachComponentArray([&NumStripped](auto& Array) { int32 NumBefore = Array.Num(); Array.RemoveAll([](const auto& Component) -> bool { const FFastGeoPrimitiveComponent* Primitive = Component.template CastTo<FFastGeoPrimitiveComponent>(); return !Primitive || (!Primitive->IsCollisionEnabled() && !Primitive->IsNavigationRelevant()); }); NumStripped += NumBefore - Array.Num(); })
374 Возвращает NumStripped
```

<a id="sym-243645"></a>

## FFastGeoComponentCluster::StripRenderOnlyComponents::__anon807685300a02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 352 · function

```
FFastGeoComponentCluster::StripRenderOnlyComponents::__anon807685300a02(auto& Array)
```

Лямбда AST · строки 352–355

```
351 Захват лямбды — [&NumStripped]
353 Обновляет NumStripped операцией += с Array.Num()
354 Вызывает Array.Empty()
```

<a id="sym-243646"></a>

## FFastGeoComponentCluster::StripRenderOnlyComponents::__anon807685300b02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 364 · function

```
FFastGeoComponentCluster::StripRenderOnlyComponents::__anon807685300b02(auto& Array)
```

Лямбда AST · строки 364–372

```
363 Захват лямбды — [&NumStripped]
365 Объявляет — int32 NumBefore = Array.Num();
366 Вызывает Array.RemoveAll([](const auto& Component) -> bool { const FFastGeoPrimitiveComponent* Primitive = Component.template CastTo<FFastGeoPrimitiveComponent>(); return !Primitive || (!Primitive->IsCollisionEnabled() && !Primitive->IsNavigationRelevant()); })
371 Обновляет NumStripped операцией += с NumBefore - Array.Num()
```

<a id="sym-243647"></a>

## FFastGeoComponentCluster::StripRenderOnlyComponents::__anon807685300b02::__anon807685300c02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoComponentCluster.cpp, строка 367 · function

```
bool FFastGeoComponentCluster::StripRenderOnlyComponents::__anon807685300b02::__anon807685300c02(const auto& Component)
```

Лямбда AST · строки 367–370

```
366 Захват лямбды — []
368 Объявляет — const FFastGeoPrimitiveComponent* Primitive = Component.template CastTo<FFastGeoPrimitiveComponent>();
369 Возвращает !Primitive || (!Primitive->IsCollisionEnabled() && !Primitive->IsNavigationRelevant())
```

<a id="sym-243648"></a>

## FastGeo::Private::FAssetRemapArchive::FAssetRemapArchive

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 68 · function

```
FastGeo::Private::FAssetRemapArchive::FAssetRemapArchive(FArchive & InArchive,TArray<TObjectPtr<UObject>> & InUniqueAssetsArray)
```

AST · строки 68–78

```
69 Инициализирует — : FArchiveProxy(InArchive) , UniqueAssetsArray(InUniqueAssetsArray)
73 Записывает в ArIsFilterEditorOnly значение InArchive.ArIsFilterEditorOnly
74 Цикл — for (int32 Index = 0, Num = UniqueAssetsArray.Num(); Index < Num; ++Index)
76   Вызывает UniqueAssets.Add(UniqueAssetsArray[Index], Index)
```

<a id="sym-243649"></a>

## FastGeo::Private::FAssetRemapArchive::operator <<

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 80 · function

```
FArchive & FastGeo::Private::FAssetRemapArchive::operator <<(UObject * & Obj)
```

Границы Ctags · строки 80–98

```
82 Если (IsLoading())
84   Объявляет — int32 Index;
85   Операция — *this << Index
86   Записывает в Obj значение UniqueAssetsArray.IsValidIndex(Index) ? UniqueAssetsArray[Index] : nullptr
88 Иначе
88   Если (IsSaving())
90     Объявляет — int32 Index = INDEX_NONE;
91     Если (int32* ExistingIndex = Obj ? UniqueAssets.Find(Obj) : nullptr)
93       Записывает в Index значение *ExistingIndex
95     Операция — *this << Index
97 Возвращает *this
```

<a id="sym-243650"></a>

## FastGeo::Private::FAssetRemapArchive::operator <<

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 100 · function

```
FArchive & FastGeo::Private::FAssetRemapArchive::operator <<(FObjectPtr & Obj)
```

Границы Ctags · строки 100–106

```
102 Объявляет — UObject* ObjPtr = Obj.Get();
103 Объявляет — FArchive& Result = operator<<(ObjPtr);
104 Записывает в Obj значение ObjPtr
105 Возвращает Result
```

<a id="sym-243651"></a>

## FastGeo::Private::FAssetRemapArchive::operator <<

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 108 · function

```
FArchive & FastGeo::Private::FAssetRemapArchive::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

Границы Ctags · строки 108–108

```
108 Вызывает unimplemented()
108 Возвращает *this
```

<a id="sym-243652"></a>

## FastGeo::Private::FAssetRemapArchive::operator <<

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 109 · function

```
FArchive & FastGeo::Private::FAssetRemapArchive::operator <<(FSoftObjectPtr & AssetPtr)
```

Границы Ctags · строки 109–109

```
109 Вызывает unimplemented()
109 Возвращает *this
```

<a id="sym-243653"></a>

## FastGeo::Private::FAssetRemapArchive::operator <<

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 110 · function

```
FArchive & FastGeo::Private::FAssetRemapArchive::operator <<(FSoftObjectPath & AssetPtr)
```

Границы Ctags · строки 110–110

```
110 Вызывает unimplemented()
110 Возвращает *this
```

<a id="sym-243654"></a>

## FastGeo::Private::FAssetRemapArchive::operator <<

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 111 · function

```
FArchive & FastGeo::Private::FAssetRemapArchive::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 111–111

```
111 Вызывает unimplemented()
111 Возвращает *this
```

<a id="sym-243655"></a>

## FastGeo::Private::FAsyncTaskAssetReferenceManager::Get

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 124 · function

```
FAsyncTaskAssetReferenceManager & FastGeo::Private::FAsyncTaskAssetReferenceManager::Get()
```

Границы Ctags · строки 124–128

```
126 Объявляет — static FAsyncTaskAssetReferenceManager Manager;
127 Возвращает Manager
```

<a id="sym-243656"></a>

## FastGeo::Private::FAsyncTaskAssetReferenceManager::RegisterTaskAssets

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 130 · function

```
void FastGeo::Private::FAsyncTaskAssetReferenceManager::RegisterTaskAssets(const FGuid & TaskId,const TArray<TObjectPtr<UObject>> & Assets)
```

Передаёт управление TasksAssets.Add с аргументами TaskId, Assets. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает TasksAssets.Add(TaskId, Assets)
```

<a id="sym-243657"></a>

## FastGeo::Private::FAsyncTaskAssetReferenceManager::UnregisterTask

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 135 · function

```
void FastGeo::Private::FAsyncTaskAssetReferenceManager::UnregisterTask(const FGuid & TaskId)
```

Передаёт управление TasksAssets.Remove с аргументами TaskId. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает TasksAssets.Remove(TaskId)
```

<a id="sym-243658"></a>

## FastGeo::Private::FAsyncTaskAssetReferenceManager::AddReferencedObjects

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 140 · function

```
void FastGeo::Private::FAsyncTaskAssetReferenceManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 140–146

```
142 Перебор — for (auto& Pair : TasksAssets)
144   Вызывает Collector.AddReferencedObjects(Pair.Value)
```

<a id="sym-243659"></a>

## FastGeo::Private::FAsyncTaskAssetReferenceManager::GetReferencerName

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 148 · function

```
FString FastGeo::Private::FAsyncTaskAssetReferenceManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAsyncTaskAssetReferenceManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает TEXT("FAsyncTaskAssetReferenceManager")
```

<a id="sym-243660"></a>

## FastGeo::Private::FAsyncTaskWithAssetRefs::FAsyncTaskWithAssetRefs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 156 · function

```
FastGeo::Private::FAsyncTaskWithAssetRefs::FAsyncTaskWithAssetRefs(const TArray<TObjectPtr<UObject>> & InAssets)
```

AST · строки 156–161

```
157 Инициализирует — : TaskId(FGuid::NewGuid()) , Assets(InAssets)
160 Вызывает FAsyncTaskAssetReferenceManager::Get().RegisterTaskAssets(TaskId, Assets)
```

<a id="sym-243661"></a>

## FastGeo::Private::FAsyncTaskWithAssetRefs::~FAsyncTaskWithAssetRefs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 163 · function

```
FastGeo::Private::FAsyncTaskWithAssetRefs::~FAsyncTaskWithAssetRefs()
```

AST · строки 163–170

```
166 Вызывает UE::Tasks::Launch(TEXT("UnregisterFastGeoTask"), [MyTaskId = TaskId]() { FAsyncTaskAssetReferenceManager::Get().UnregisterTask(MyTaskId); }, LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadNormalPri)
```

<a id="sym-243662"></a>

## FastGeo::Private::FAsyncTaskWithAssetRefs::~FAsyncTaskWithAssetRefs::__anone6aef25e0102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 167 · function

```
FastGeo::Private::FAsyncTaskWithAssetRefs::~FAsyncTaskWithAssetRefs::__anone6aef25e0102()
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [MyTaskId = TaskId]
168 Вызывает FAsyncTaskAssetReferenceManager::Get().UnregisterTask(MyTaskId)
```

<a id="sym-243663"></a>

## FastGeo::Private::FAsyncTaskWithAssetRefs::Launch

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 173 · function

```
UE::Tasks::TTask<TInvokeResult_T<TaskBodyType>> FastGeo::Private::FAsyncTaskWithAssetRefs::Launch(const TCHAR * TaskName,const TArray<TObjectPtr<UObject>> & AssetRefs,TaskBodyType && Work,LowLevelTasks::ETaskPriority Priority)
```

AST · строки 173–181

```
175 Объявляет — TSharedRef<FAsyncTaskWithAssetRefs> TaskData = MakeShared<FAsyncTaskWithAssetRefs>(AssetRefs);
177 Возвращает UE::Tasks::Launch(TaskName, [TaskData, Work = MoveTemp(Work)]() mutable { Work(); }, Priority)
```

<a id="sym-243664"></a>

## FastGeo::Private::FAsyncTaskWithAssetRefs::Launch::__anone6aef25e0202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 178 · function

```
FastGeo::Private::FAsyncTaskWithAssetRefs::Launch::__anone6aef25e0202()
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [TaskData, Work = MoveTemp(Work)]
179 Вызывает Work()
```

<a id="sym-243665"></a>

## FastGeo::Private::ResetBatchForSyncCompletion

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 191 · function

```
void FastGeo::Private::ResetBatchForSyncCompletion(FFastGeoRenderStateBatch & State)
```

AST · строки 191–195

```
193 Записывает в State.TotalNumProcessed значение 0
194 Записывает в State.NumProcessed значение State.ComponentsToProcess.Num()
```

<a id="sym-243666"></a>

## FastGeo::Private::RemoveDuplicatesInPendingRange

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 210 · function

```
void FastGeo::Private::RemoveDuplicatesInPendingRange(FFastGeoRenderStateBatch & State)
```

AST · строки 210–230

```
215 Вызывает check(State.NumToProcess == 0 && State.NumProcessed == 0)
218 Вызывает check(State.TotalNumProcessed >= 0 && State.TotalNumProcessed <= State.ComponentsToProcess.Num())
220 Объявляет — TArray<FFastGeoComponent*>& Components = State.ComponentsToProcess;
221 Объявляет — const int32 FirstPendingIndex = State.TotalNumProcessed;
222 Если ((Components.Num() - FirstPendingIndex) < 2)
224   Завершает вызов без значения
227 Объявляет — TArrayView<FFastGeoComponent*> PendingRange(Components.GetData() + FirstPendingIndex, Components.Num() - FirstPendingIndex);
228 Вызывает Algo::Sort(PendingRange)
229 Вызывает Components.SetNum(FirstPendingIndex + Algo::Unique(PendingRange), EAllowShrinking::No)
```

<a id="sym-243667"></a>

## UFastGeoContainer::ApplyRegistrationTargetState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 234 · function

```
void UFastGeoContainer::ApplyRegistrationTargetState()
```

AST · строки 234–261

```
236 Вызывает check(IsInGameThread())
238 Выбор ветви — switch (RegistrationState)
240   Ветка ERegistrationState::Unregistered
241     Если (RegistrationTargetState == ERegistrationTargetState::Registered)
243       Если (!bIsBeingAsyncDestroyed)
245         Вызывает StartRegisterTransition()
247       Вызывает UE_CLOGF(bIsBeingAsyncDestroyed, LogFastGeoStreaming, Warning, "Can't start registering FastGeoContainer because it's being destroyed.")
249     Выходит из ближайшего цикла или switch — break;
251   Ветка ERegistrationState::Registered
252     Если (RegistrationTargetState == ERegistrationTargetState::Unregistered)
254       Вызывает StartUnregisterTransition()
256     Выходит из ближайшего цикла или switch — break;
258   Ветка default
259     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-243668"></a>

## UFastGeoContainer::Register

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 263 · function

```
void UFastGeoContainer::Register()
```

AST · строки 263–293

```
265 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::Register)
266 Ветка препроцессора — #if WITH_EDITOR
267   Если (IsRunningCookCommandlet())
269     Завершает вызов без значения
273 Если (!FFastGeoStreamingModule::IsFastGeoEnabled())
275   Вызывает UE_LOGF(LogFastGeoStreaming, Warning, "UFastGeoContainer::Register() ignored because FastGeo is disabled.")
276   Завершает вызов без значения
279 Если (bIsBeingAsyncDestroyed)
281   Вызывает UE_LOGF(LogFastGeoStreaming, Warning, "UFastGeoContainer::Register() ignored because FastGeoContainer is being destroyed.")
282   Завершает вызов без значения
285 Записывает в RegistrationTargetState значение ERegistrationTargetState::Registered
286 Вызывает ApplyRegistrationTargetState()
289 Если (HasAnyPendingRegistrationTasks())
291   Вызывает Tick()
```

<a id="sym-243669"></a>

## UFastGeoContainer::StartRegisterTransition

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 295 · function

```
void UFastGeoContainer::StartRegisterTransition()
```

AST · строки 295–382

```
297 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::StartRegisterTransition)
299 Вызывает check(IsInGameThread())
300 Ветка препроцессора — #if WITH_EDITOR
301   Вызывает check(!IsRunningCookCommandlet())
303 Вызывает check(FFastGeoStreamingModule::IsFastGeoEnabled())
304 Вызывает check(!bIsBeingAsyncDestroyed)
305 Вызывает check(RegistrationTargetState == ERegistrationTargetState::Registered)
306 Вызывает check(RegistrationState == ERegistrationState::Unregistered)
308 Вызывает check(!IsUsingSurrogateComponents() || !SurrogateActor->HasRegisteredWithFastGeo() || GetWorldSubsystem()->IsReregistering())
311 Объявляет — constexpr bool bIncludePSOPrecaching = false;
312 Если (const bool bHasAnyPendingTasks = HasAnyPendingRegistrationTasks(bIncludePSOPrecaching))
314   Вызывает checkf(!bHasAnyPendingTasks, TEXT("UFastGeoContainer::StartRegisterTransition() was called while the container still has pending tasks. This will lead to invalid behavior."))
315   Завершает вызов без значения
318 Записывает в RegistrationState значение ERegistrationState::Registering
320 Операция — ++RegistrationEpoch
321 Вызывает PendingCreate.Reset()
323 Ветка препроцессора — #if WITH_EDITOR
325   Вызывает InitializeDynamicProperties(true)
327 Объявляет — UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(this);
328 Объявляет — const bool bApplyWorldTransform = WorldPartition && WorldPartition->HasInstanceTransform();
329 Объявляет — const FTransform& Transform = WorldPartition ? WorldPartition->GetInstanceTransform() : FTransform::Identity;
334 Вызывает ForEachComponentCluster([bApplyWorldTransform, &Transform, this](FFastGeoComponentCluster& ComponentCluster) { ComponentCluster.OnRegister(); ComponentCluster.ForEachComponent<FFastGeoComponent>([bApplyWorldTransform, &Transform, this](FFastGeoComponent& Component) { if (bApplyWorldTransform) { Component.ApplyWorldTransform(Transform); } if (Component.ShouldComponentAddToRenderScene()) { PendingCreate.RenderState.ComponentsToProcess.Add(&Component); } }); })
352 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
354   Вызывает PendingCreate.PrecachePSOState.Reset()
355   Если (!FFastGeoStreamingModule::IsAsyncRenderWorkAllowed() && !bPSOPrecachingInitiated)
357     Если (IsComponentPSOPrecachingEnabled())
359       Записывает в PendingCreate.PrecachePSOState.ComponentsToProcess значение PendingCreate.RenderState.ComponentsToProcess
360       Записывает в PendingCreate.PrecachePSOState.NumToProcess значение PendingCreate.PrecachePSOState.ComponentsToProcess.Num()
362     Записывает в bPSOPrecachingInitiated значение (PendingCreate.PrecachePSOState.ComponentsToProcess.Num() == 0)
366 Вызывает InitializePrerequisites()
367 Вызывает StartCreateRenderStateWork()
368 Вызывает StartCreatePhysicsStateWork()
371 Вызывает TryCompleteRegistration()
373 Объявляет — const UNavigationSystemBase* NavigationSystem = GetWorld()->GetNavigationSystem();
374 Если (NavigationSystem && NavigationSystem->IsWorldInitDone())
376   Вызывает RegisterToNavigationSystem()
378 Иначе
380   Вызывает UNavigationSystemBase::OnNavigationInitDoneStaticDelegate().AddUObject(this, &UFastGeoContainer::OnNavigationInitDone)
```

<a id="sym-243670"></a>

## UFastGeoContainer::StartRegisterTransition::__anone6aef25e0302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 335 · function

```
UFastGeoContainer::StartRegisterTransition::__anone6aef25e0302(FFastGeoComponentCluster& ComponentCluster)
```

Лямбда AST · строки 335–350

```
334 Захват лямбды — [bApplyWorldTransform, &Transform, this]
336 Вызывает ComponentCluster.OnRegister()
338 Вызывает ComponentCluster.ForEachComponent<FFastGeoComponent>([bApplyWorldTransform, &Transform, this](FFastGeoComponent& Component) { if (bApplyWorldTransform) { Component.ApplyWorldTransform(Transform); } if (Component.ShouldComponentAddToRenderScene()) { PendingCreate.RenderState.ComponentsToProcess.Add(&Component); } })
```

<a id="sym-243671"></a>

## UFastGeoContainer::StartRegisterTransition::__anone6aef25e0302::__anone6aef25e0402

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 339 · function

```
UFastGeoContainer::StartRegisterTransition::__anone6aef25e0302::__anone6aef25e0402(FFastGeoComponent& Component)
```

Лямбда AST · строки 339–349

```
338 Захват лямбды — [bApplyWorldTransform, &Transform, this]
340 Если (bApplyWorldTransform)
342   Вызывает Component.ApplyWorldTransform(Transform)
345 Если (Component.ShouldComponentAddToRenderScene())
347   Вызывает PendingCreate.RenderState.ComponentsToProcess.Add(&Component)
```

<a id="sym-243672"></a>

## UFastGeoContainer::IsRegistering

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 384 · function

```
bool UFastGeoContainer::IsRegistering() const
```

AST · строки 384–388

```
386 Вызывает check(IsInGameThread())
387 Возвращает RegistrationState == ERegistrationState::Registering
```

<a id="sym-243673"></a>

## UFastGeoContainer::IsRegistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 390 · function

```
bool UFastGeoContainer::IsRegistered() const
```

AST · строки 390–394

```
392 Вызывает check(IsInGameThread())
393 Возвращает RegistrationState == ERegistrationState::Registered
```

<a id="sym-243674"></a>

## UFastGeoContainer::IsFullyRegistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 396 · function

```
bool UFastGeoContainer::IsFullyRegistered() const
```

AST · строки 396–401

```
398 Вызывает check(IsInGameThread())
400 Возвращает (RegistrationState == ERegistrationState::Registered) && !HasAnyPendingRegistrationTasks()
```

<a id="sym-243675"></a>

## UFastGeoContainer::IsUnregistering

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 403 · function

```
bool UFastGeoContainer::IsUnregistering() const
```

AST · строки 403–407

```
405 Вызывает check(IsInGameThread())
406 Возвращает RegistrationState == ERegistrationState::Unregistering
```

<a id="sym-243676"></a>

## UFastGeoContainer::IsUnregistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 409 · function

```
bool UFastGeoContainer::IsUnregistered() const
```

AST · строки 409–413

```
411 Вызывает check(IsInGameThread())
412 Возвращает RegistrationState == ERegistrationState::Unregistered
```

<a id="sym-243677"></a>

## UFastGeoContainer::IsFullyUnregistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 415 · function

```
bool UFastGeoContainer::IsFullyUnregistered() const
```

AST · строки 415–419

```
417 Вызывает check(IsInGameThread())
418 Возвращает (RegistrationState == ERegistrationState::Unregistered) && !HasAnyPendingTasks()
```

<a id="sym-243678"></a>

## UFastGeoContainer::OnRegisterCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 421 · function

```
void UFastGeoContainer::OnRegisterCompleted()
```

AST · строки 421–436

```
423 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnRegisterCompleted)
425 Вызывает check(!HasAnyPendingCreateTasks())
426 Вызывает check(RegistrationState == ERegistrationState::Registering)
427 Записывает в RegistrationState значение ERegistrationState::Registered
430 Если (RegistrationTargetState == ERegistrationTargetState::Registered)
432   Вызывает OnRegistered.Broadcast()
435 Вызывает ApplyRegistrationTargetState()
```

<a id="sym-243679"></a>

## UFastGeoContainer::OnUnregisterCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 438 · function

```
void UFastGeoContainer::OnUnregisterCompleted()
```

AST · строки 438–454

```
440 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnUnregisterCompleted)
442 Вызывает check(!HasAnyPendingDestroyTasks())
443 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
444   Вызывает check(!HasAnyPendingRecreateTasks())
446 Вызывает check(RegistrationState == ERegistrationState::Unregistering)
447 Записывает в RegistrationState значение ERegistrationState::Unregistered
449 Вызывает AsyncContext.Reset()
451 Вызывает OnUnregistered.Broadcast()
453 Вызывает ApplyRegistrationTargetState()
```

<a id="sym-243680"></a>

## UFastGeoContainer::TryCompleteRegistration

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 456 · function

```
void UFastGeoContainer::TryCompleteRegistration()
```

AST · строки 456–462

```
458 Если (RegistrationState == ERegistrationState::Registering && !HasAnyPendingCreateTasks())
460   Вызывает OnRegisterCompleted()
```

<a id="sym-243681"></a>

## UFastGeoContainer::TryCompleteUnregistration

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 464 · function

```
void UFastGeoContainer::TryCompleteUnregistration()
```

AST с фрагментами · строки 464–475

```
466 Если (RegistrationState == ERegistrationState::Unregistering && !HasAnyPendingDestroyTasks() #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING && !HasAnyPendingRecreateTasks() #endif )
473   Вызывает OnUnregisterCompleted()
```

<a id="sym-243682"></a>

## UFastGeoContainer::CreateRuntime

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 477 · function

```
FFastGeoCreateRuntimeResult UFastGeoContainer::CreateRuntime(UWorld * InWorld,FName InDebugName,TFunctionRef<void (FFastGeoComponentCluster &)> InInitCluster,bool bInCollectReferences)
```

AST · строки 477–523

```
479 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::CreateRuntime)
480 Вызывает check(IsInGameThread())
482 Объявляет — FFastGeoCreateRuntimeResult Result;
484 Если (!FFastGeoStreamingModule::IsFastGeoEnabled())
486   Вызывает UE_LOGF(LogFastGeoStreaming, Warning, "UFastGeoContainer::CreateRuntime() ignored because FastGeo is disabled.")
487   Возвращает Result
490 Если (!IsValid(InWorld))
492   Вызывает UE_LOGF(LogFastGeoStreaming, Error, "UFastGeoContainer::CreateRuntime() called with an invalid world.")
493   Возвращает Result
496 Объявляет — ULevel* PersistentLevel = InWorld->PersistentLevel;
497 Вызывает check(PersistentLevel && PersistentLevel->IsPersistentLevel())
499 Объявляет — const FName UniqueName = MakeUniqueObjectName(PersistentLevel, UFastGeoContainer::StaticClass(), InDebugName);
500 Объявляет — UFastGeoContainer* Container = NewObject<UFastGeoContainer>(PersistentLevel, UniqueName, RF_Transient);
503 Объявляет — FFastGeoComponentCluster TempCluster(Container, *FString::Printf(TEXT("FastGeoComponentCluster_%s"), *InDebugName.ToString()));
504 Вызывает InInitCluster(TempCluster)
505 Вызывает Container->AddComponentCluster(&TempCluster)
507 Вызывает Container->OnCreated(bInCollectReferences)
508 Вызывает Container->PrecachePSOs()
509 Вызывает Container->Register()
510 Вызывает Container->GetWorldSubsystem()->PushRuntimeContainerForRegistration(Container)
513 Записывает в Result.Container значение Container
514 Вызывает Result.Container->ForEachComponentCluster([&Result](FFastGeoComponentCluster& InComponentCluster) { InComponentCluster.ForEachComponent([&Result](FFastGeoComponent& InComponent) { Result.Components.Add(&InComponent); }); })
522 Возвращает Result
```

<a id="sym-243683"></a>

## UFastGeoContainer::CreateRuntime::__anone6aef25e0502

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 515 · function

```
UFastGeoContainer::CreateRuntime::__anone6aef25e0502(FFastGeoComponentCluster& InComponentCluster)
```

Лямбда AST · строки 515–520

```
514 Захват лямбды — [&Result]
516 Вызывает InComponentCluster.ForEachComponent([&Result](FFastGeoComponent& InComponent) { Result.Components.Add(&InComponent); })
```

<a id="sym-243684"></a>

## UFastGeoContainer::CreateRuntime::__anone6aef25e0502::__anone6aef25e0602

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 517 · function

```
UFastGeoContainer::CreateRuntime::__anone6aef25e0502::__anone6aef25e0602(FFastGeoComponent& InComponent)
```

Лямбда AST · строки 517–519

```
516 Захват лямбды — [&Result]
518 Вызывает Result.Components.Add(&InComponent)
```

<a id="sym-243685"></a>

## UFastGeoContainer::DestroyRuntime

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 525 · function

```
void UFastGeoContainer::DestroyRuntime(UFastGeoContainer * InFastGeo)
```

AST · строки 525–563

```
527 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::DestroyRuntime)
528 Вызывает check(IsInGameThread())
530 Если (!IsValid(InFastGeo))
532   Вызывает UE_LOGF(LogFastGeoStreaming, Error, "UFastGeoContainer::DestroyRuntime() called on an invalid container.")
533   Завершает вызов без значения
536 Если (!InFastGeo->GetWorld())
538   Вызывает UE_LOGF(LogFastGeoStreaming, Error, "UFastGeoContainer::DestroyRuntime() called on a container with an invalid world.")
539   Завершает вызов без значения
542 Если (!InFastGeo->IsRuntime())
544   Вызывает UE_LOGF(LogFastGeoStreaming, Error, "UFastGeoContainer::DestroyRuntime() is meant to be called on a runtime container.")
545   Завершает вызов без значения
548 Если (!InFastGeo->GetLevel()->IsPersistentLevel())
550   Вызывает UE_LOGF(LogFastGeoStreaming, Error, "UFastGeoContainer::DestroyRuntime() expects the runtime container to be outered to the persistent level.")
551   Завершает вызов без значения
554 Если (InFastGeo->bIsBeingAsyncDestroyed)
556   Вызывает UE_LOGF(LogFastGeoStreaming, Error, "UFastGeoContainer::DestroyRuntime() called on a container that is already being destroyed.")
557   Завершает вызов без значения
560 Записывает в InFastGeo->bIsBeingAsyncDestroyed значение true
561 Вызывает InFastGeo->Unregister()
562 Вызывает InFastGeo->GetWorldSubsystem()->PushRuntimeContainerForDestruction(InFastGeo)
```

<a id="sym-243686"></a>

## UFastGeoContainer::Unregister

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 565 · function

```
void UFastGeoContainer::Unregister()
```

AST · строки 565–595

```
567 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::Unregister)
569 Ветка препроцессора — #if WITH_EDITOR
570   Если (IsRunningCookCommandlet())
572     Завершает вызов без значения
576 Если (!FFastGeoStreamingModule::IsFastGeoEnabled())
578   Вызывает UE_LOGF(LogFastGeoStreaming, Warning, "UFastGeoContainer::Unregister() ignored because FastGeo is disabled.")
579   Завершает вызов без значения
582 Записывает в RegistrationTargetState значение ERegistrationTargetState::Unregistered
583 Вызывает ApplyRegistrationTargetState()
591 Если (HasAnyPendingTasks())
593   Вызывает Tick()
```

<a id="sym-243687"></a>

## UFastGeoContainer::StartUnregisterTransition

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 597 · function

```
void UFastGeoContainer::StartUnregisterTransition()
```

AST · строки 597–665

```
599 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::StartUnregisterTransition)
601 Вызывает check(IsInGameThread())
602 Ветка препроцессора — #if WITH_EDITOR
603   Вызывает check(!IsRunningCookCommandlet())
605 Вызывает check(FFastGeoStreamingModule::IsFastGeoEnabled())
606 Вызывает check(RegistrationTargetState == ERegistrationTargetState::Unregistered)
607 Вызывает check(RegistrationState == ERegistrationState::Registered)
608 Вызывает check(!IsUsingSurrogateComponents() || SurrogateActor->HasRegisteredWithFastGeo())
610 Если (const bool bHasAnyPendingDestroyTasks = HasAnyPendingDestroyTasks())
612   Вызывает checkf(!bHasAnyPendingDestroyTasks, TEXT("UFastGeoContainer::StartUnregisterTransition() was called while the container still has pending destroy tasks. This will lead to invalid behavior."))
613   Завершает вызов без значения
616 Записывает в RegistrationState значение ERegistrationState::Unregistering
618 Вызывает PendingDestroy.Reset()
620 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
626   Вызывает check(PSODeferredPendingComponents.IsEmpty())
627   Вызывает check(PSODeferredReadyComponents.IsEmpty())
628   Вызывает check(PSODeferredCreateState.ComponentsToProcess.IsEmpty())
629   Вызывает PSODeferredPendingComponents.Reset()
630   Вызывает PSODeferredReadyComponents.Reset()
631   Вызывает PSODeferredCreateState.Reset()
632   Вызывает GetWorldSubsystem()->UnregisterContainerWithPSODeferredWork(this)
639   Если (!bIsProcessingPSORecreate)
641     Вызывает check(PSORecreateState.ComponentsToProcess.IsEmpty())
642     Вызывает PSORecreateState.Reset()
643     Вызывает GetWorldSubsystem()->UnregisterContainerWithAsyncPSORecreateWork(this)
645   Вызывает PSORecreateComponents.Reset()
648 Вызывает ForEachComponentCluster([this](FFastGeoComponentCluster& ComponentCluster) { ComponentCluster.OnUnregister(); ComponentCluster.ForEachComponent<FFastGeoComponent>([this](FFastGeoComponent& Component) { PendingDestroy.RenderState.ComponentsToProcess.Add(&Component); }); })
658 Вызывает UnregisterFromNavigationSystem()
660 Вызывает StartDestroyRenderStateWork()
661 Вызывает StartDestroyPhysicsStateWork()
664 Вызывает TryCompleteUnregistration()
```

<a id="sym-243688"></a>

## UFastGeoContainer::StartUnregisterTransition::__anone6aef25e0702

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 649 · function

```
UFastGeoContainer::StartUnregisterTransition::__anone6aef25e0702(FFastGeoComponentCluster& ComponentCluster)
```

Лямбда AST · строки 649–656

```
648 Захват лямбды — [this]
650 Вызывает ComponentCluster.OnUnregister()
652 Вызывает ComponentCluster.ForEachComponent<FFastGeoComponent>([this](FFastGeoComponent& Component) { PendingDestroy.RenderState.ComponentsToProcess.Add(&Component); })
```

<a id="sym-243689"></a>

## UFastGeoContainer::StartUnregisterTransition::__anone6aef25e0702::__anone6aef25e0802

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 653 · function

```
UFastGeoContainer::StartUnregisterTransition::__anone6aef25e0702::__anone6aef25e0802(FFastGeoComponent& Component)
```

Лямбда AST · строки 653–655

```
652 Захват лямбды — [this]
654 Вызывает PendingDestroy.RenderState.ComponentsToProcess.Add(&Component)
```

<a id="sym-243690"></a>

## UFastGeoContainer::TickPrecachePSO_Sync

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 667 · function

```
bool UFastGeoContainer::TickPrecachePSO_Sync(const UE::FTimeout & Timeout)
```

AST · строки 667–690

```
669 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
670   Если (!bPSOPrecachingInitiated)
672     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::TickPrecachePSO_Sync)
673     Вызывает check(!FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
675     Записывает в bPSOPrecachingInitiated значение FastGeo::AdvanceRenderStateBudgeted(PendingCreate.PrecachePSOState, Timeout, [](FFastGeoComponent* Component) { TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoComponent_PrecachePSOs); Component->PrecachePSOs_Concurrent(); })
681     Если (bPSOPrecachingInitiated)
683       Вызывает PendingCreate.PrecachePSOState.Reset()
686   Возвращает bPSOPrecachingInitiated
687   Ветка препроцессора — #else
688     Возвращает true
```

<a id="sym-243691"></a>

## UFastGeoContainer::TickPrecachePSO_Sync::__anone6aef25e0902

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 676 · function

```
UFastGeoContainer::TickPrecachePSO_Sync::__anone6aef25e0902(FFastGeoComponent* Component)
```

Лямбда AST · строки 676–679

```
675 Захват лямбды — []
677 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoComponent_PrecachePSOs)
678 Вызывает Component->PrecachePSOs_Concurrent()
```

<a id="sym-243692"></a>

## UFastGeoContainer::TickCreateRenderState_Sync

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 692 · function

```
bool UFastGeoContainer::TickCreateRenderState_Sync(const UE::FTimeout & Timeout)
```

AST · строки 692–716

```
694 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::TickCreateRenderState_Sync)
695 Вызывает check(IsInGameThread())
696 Вызывает check(!FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
698 Если (PendingCreate.RenderState.ComponentsToProcess.Num() > 0 && PendingCreate.RenderState.NumToProcess == 0)
700   Вызывает OnCreateRenderStateBegin_GameThread()
703 Объявляет — const bool bCompleted = FastGeo::AdvanceRenderStateBudgeted(PendingCreate.RenderState, Timeout, [](FFastGeoComponent* Component) { TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoComponent_CreateRenderState); Component->CreateRenderState(nullptr); });
709 Если (bCompleted)
711   Вызывает FastGeo::Private::ResetBatchForSyncCompletion(PendingCreate.RenderState)
712   Вызывает OnCreateRenderStateEnd_GameThread()
715 Возвращает bCompleted
```

<a id="sym-243693"></a>

## UFastGeoContainer::TickCreateRenderState_Sync::__anone6aef25e0a02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 704 · function

```
UFastGeoContainer::TickCreateRenderState_Sync::__anone6aef25e0a02(FFastGeoComponent* Component)
```

Лямбда AST · строки 704–707

```
703 Захват лямбды — []
705 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoComponent_CreateRenderState)
706 Вызывает Component->CreateRenderState(nullptr)
```

<a id="sym-243694"></a>

## UFastGeoContainer::TickDestroyRenderState_Sync

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 718 · function

```
bool UFastGeoContainer::TickDestroyRenderState_Sync(const UE::FTimeout & Timeout)
```

AST · строки 718–764

```
720 Если (Timeout.IsExpired())
722   Возвращает false
725 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::TickDestroyRenderState_Sync)
726 Вызывает check(IsInGameThread())
727 Вызывает check(!FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
729 Объявляет — FFastGeoRenderStateBatch& State = PendingDestroy.RenderState;
730 Если (State.ComponentsToProcess.Num() > 0 && State.NumToProcess == 0)
732   Вызывает OnDestroyRenderStateBegin_GameThread()
735 Объявляет — static constexpr int32 MaxComponentPerIteration = 16;
736 Объявляет — const TArray<FFastGeoComponent*>& Components = State.ComponentsToProcess;
737 Объявляет — const int32 ComponentsCount = Components.Num();
738 Цикл с условием — while (!IsDestroyRenderStateCompleted())
740   Если (Timeout.IsExpired())
742     Возвращает false
746   Объявляет — FFastGeoDestroyRenderStateContext Context(GetWorld()->Scene);
747   Объявляет — const int32 StartIndex = State.TotalNumProcessed;
748   Объявляет — const int32 EndIndex = FMath::Min<int32>(StartIndex + MaxComponentPerIteration, ComponentsCount);
749   Цикл — for (int Index = StartIndex; Index < EndIndex; ++Index)
751     Вызывает Components[Index]->DestroyRenderState(&Context)
753   Обновляет State.TotalNumProcessed операцией += с (EndIndex - StartIndex)
754   Записывает в State.NumProcessed значение State.TotalNumProcessed
755   Записывает в State.NumToProcess значение State.ComponentsToProcess.Num() - State.TotalNumProcessed
759 Вызывает check(IsDestroyRenderStateCompleted())
761 Записывает в State.NumProcessed значение 0
762 Вызывает OnDestroyRenderStateEnd_GameThread()
763 Возвращает true
```

<a id="sym-243695"></a>

## UFastGeoContainer::StartCreatePhysicsStateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 766 · function

```
void UFastGeoContainer::StartCreatePhysicsStateWork()
```

AST · строки 766–773

```
768 Если (const bool bHasPhysicsWork = !CollisionComponents.IsEmpty())
770   Объявляет — UFastGeoWorldSubsystem* WorldSubsystem = GetWorldSubsystem();
771   Вызывает WorldSubsystem->PushAsyncCreatePhysicsStateJobs(this)
```

<a id="sym-243696"></a>

## UFastGeoContainer::StartDestroyPhysicsStateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 775 · function

```
void UFastGeoContainer::StartDestroyPhysicsStateWork()
```

AST · строки 775–782

```
777 Если (const bool bHasPhysicsWork = !CollisionComponents.IsEmpty())
779   Объявляет — UFastGeoWorldSubsystem* WorldSubsystem = GetWorldSubsystem();
780   Вызывает WorldSubsystem->PushAsyncDestroyPhysicsStateJobs(this)
```

<a id="sym-243697"></a>

## UFastGeoContainer::TickPhysicsWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 784 · function

```
void UFastGeoContainer::TickPhysicsWork(bool bWaitForCompletion)
```

AST · строки 784–790

```
786 Если (FPhysScene* PhysScene = GetPhysicsScene())
788   Вызывает PhysScene->ProcessAsyncPhysicsStateJobs(bWaitForCompletion)
```

<a id="sym-243698"></a>

## UFastGeoContainer::StartPrecachePSOWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 792 · function

```
void UFastGeoContainer::StartPrecachePSOWork()
```

AST · строки 792–805

```
794 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
795   Если (FFastGeoStreamingModule::IsAsyncRenderWorkAllowed() && !bPSOPrecachingInitiated)
797     Записывает в bPSOPrecachingInitiated значение true
798     Если (IsComponentPSOPrecachingEnabled())
800       Объявляет — UFastGeoWorldSubsystem* WorldSubsystem = GetWorldSubsystem();
801       Вызывает WorldSubsystem->PushAsyncPrecachePSOsJob(this)
```

<a id="sym-243699"></a>

## UFastGeoContainer::StartCreateRenderStateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 807 · function

```
void UFastGeoContainer::StartCreateRenderStateWork()
```

AST · строки 807–822

```
809 Если (FFastGeoStreamingModule::IsAsyncRenderWorkAllowed() && !IsInitialCreateRenderStatePassCompleted())
811   Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
813     Если (!ensure(bPSOPrecachingInitiated))
815       Вызывает StartPrecachePSOWork()
816       Вызывает check(bPSOPrecachingInitiated)
819   Объявляет — UFastGeoWorldSubsystem* WorldSubsystem = GetWorldSubsystem();
820   Вызывает WorldSubsystem->PushAsyncCreateRenderStateJob(this)
```

<a id="sym-243700"></a>

## UFastGeoContainer::StartDestroyRenderStateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 824 · function

```
void UFastGeoContainer::StartDestroyRenderStateWork()
```

AST · строки 824–831

```
826 Если (FFastGeoStreamingModule::IsAsyncRenderWorkAllowed() && !IsDestroyRenderStateCompleted())
828   Объявляет — UFastGeoWorldSubsystem* WorldSubsystem = GetWorldSubsystem();
829   Вызывает WorldSubsystem->PushAsyncDestroyRenderStateJob(this)
```

<a id="sym-243701"></a>

## UFastGeoContainer::IsPrecachePSOCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 833 · function

```
bool UFastGeoContainer::IsPrecachePSOCompleted() const
```

AST · строки 833–840

```
835 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
836   Возвращает bPSOPrecachingInitiated && PendingCreate.PrecachePSOState.IsCompleted()
837   Ветка препроцессора — #else
838     Возвращает true
```

<a id="sym-243702"></a>

## UFastGeoContainer::IsInitialCreateRenderStatePassCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 842 · function

```
bool UFastGeoContainer::IsInitialCreateRenderStatePassCompleted() const
```

Возвращает результат PendingCreate.RenderState.IsCompleted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–845

```
844 Возвращает PendingCreate.RenderState.IsCompleted()
```

<a id="sym-243703"></a>

## UFastGeoContainer::IsCreateRenderStateFullyCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 847 · function

```
bool UFastGeoContainer::IsCreateRenderStateFullyCompleted() const
```

AST · строки 847–865

```
849 Если (!IsInitialCreateRenderStatePassCompleted())
851   Возвращает false
853 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
854   Если (HasPSODeferredComponents())
856     Возвращает false
858   Если (bIsProcessingPSODeferredCreate)
860     Возвращает false
862   Вызывает check(PSODeferredCreateState.IsCompleted())
864 Возвращает true
```

<a id="sym-243704"></a>

## UFastGeoContainer::IsDestroyRenderStateCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 867 · function

```
bool UFastGeoContainer::IsDestroyRenderStateCompleted() const
```

Возвращает результат PendingDestroy.RenderState.IsCompleted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 867–870

```
869 Возвращает PendingDestroy.RenderState.IsCompleted()
```

<a id="sym-243705"></a>

## UFastGeoContainer::TickRenderWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 872 · function

```
void UFastGeoContainer::TickRenderWork(bool bWaitForCompletion)
```

AST · строки 872–883

```
874 Если (FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
876   Объявляет — UFastGeoWorldSubsystem* WorldSubsystem = GetWorldSubsystem();
877   Вызывает WorldSubsystem->ProcessAsyncRenderStateJobs(bWaitForCompletion)
879 Иначе
881   Вызывает TickRenderWork_Sync(bWaitForCompletion)
```

<a id="sym-243706"></a>

## UFastGeoContainer::TickRenderWork_Sync

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 885 · function

```
void UFastGeoContainer::TickRenderWork_Sync(bool bWaitForCompletion)
```

AST · строки 885–942

```
887 Если (FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
889   Завершает вызов без значения
892 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::TickRenderWork_Sync)
893 Вызывает check(IsInGameThread())
895 Выбор ветви — switch (RegistrationState)
897   Ветка ERegistrationState::Registering
899     Если (!IsPrecachePSOCompleted() || !IsInitialCreateRenderStatePassCompleted())
901       Объявляет — const UE::FTimeout Timeout = bWaitForCompletion ? UE::FTimeout::Never() : GetWorld()->GetAddToWorldTimeout();
902       Если (TickPrecachePSO_Sync(Timeout))
904         Вызывает check(IsPrecachePSOCompleted())
905         Если (TickCreateRenderState_Sync(Timeout))
907           Вызывает check(IsInitialCreateRenderStatePassCompleted())
911     Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
914       Если (IsInitialCreateRenderStatePassCompleted() && !PSODeferredCreateState.ComponentsToProcess.IsEmpty())
916         Объявляет — const UE::FTimeout Timeout = bWaitForCompletion ? UE::FTimeout::Never() : GetWorld()->GetAddToWorldTimeout();
917         Вызывает TickDeferredCreate_Sync(Timeout)
921     Выходит из ближайшего цикла или switch — break;
922   Ветка ERegistrationState::Unregistering
924     Если (!IsDestroyRenderStateCompleted())
926       Объявляет — const UE::FTimeout Timeout = bWaitForCompletion ? UE::FTimeout::Never() : GetWorld()->GetRemoveFromWorldTimeout();
927       Если (TickDestroyRenderState_Sync(Timeout))
929         Вызывает check(IsDestroyRenderStateCompleted())
933     Выходит из ближайшего цикла или switch — break;
934   Ветка default
936     Вызывает check(!HasAnyPendingRegistrationTasks(/*bIncludePSOPrecaching=*/ false))
937     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-243707"></a>

## UFastGeoContainer::Tick

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 944 · function

```
void UFastGeoContainer::Tick(bool bWaitForCompletion)
```

AST · строки 944–982

```
946 Вызывает check(IsInGameThread())
947 Если (!ensureMsgf(GetWorld(), TEXT("UFastGeoContainer::Tick() skipped, world is not valid.")))
949   Завершает вызов без значения
954 Объявляет — const bool bShouldWaitForCompletion = bWaitForCompletion || GetWorld()->GetIsInBlockTillLevelStreamingCompleted();
956 Если (!HasAnyPendingTasks())
958   Вызывает ApplyRegistrationTargetState()
961 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
964   Если (bShouldWaitForCompletion && HasPSODeferredComponents())
967     Вызывает TickRenderWork(bShouldWaitForCompletion)
968     Вызывает ForceCreateDeferredComponents()
972 Тело цикла — do
974   Вызывает TickRenderWork(bShouldWaitForCompletion)
975   Вызывает TickPhysicsWork(bShouldWaitForCompletion)
977   Если (bShouldWaitForCompletion && !HasAnyPendingTasks())
979     Вызывает ApplyRegistrationTargetState()
972 Условие продолжения — (bShouldWaitForCompletion && HasAnyPendingTasks())
```

<a id="sym-243708"></a>

## UFastGeoContainer::HasAnyPendingTasks

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 984 · function

```
bool UFastGeoContainer::HasAnyPendingTasks(bool bIncludePSOPrecaching) const
```

AST с фрагментами · строки 984–991

```
986 Возвращает HasAnyPendingCreateTasks(bIncludePSOPrecaching) || HasAnyPendingDestroyTasks()
987 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
990 Операция — ;
```

<a id="sym-243709"></a>

## UFastGeoContainer::HasAnyPendingRegistrationTasks

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 993 · function

```
bool UFastGeoContainer::HasAnyPendingRegistrationTasks(bool bIncludePSOPrecaching) const
```

AST · строки 993–996

```
995 Возвращает HasAnyPendingCreateTasks(bIncludePSOPrecaching) || HasAnyPendingDestroyTasks()
```

<a id="sym-243710"></a>

## UFastGeoContainer::HasAnyPendingCreateTasks

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 998 · function

```
bool UFastGeoContainer::HasAnyPendingCreateTasks(bool bIncludePSOPrecaching) const
```

AST · строки 998–1002

```
1001 Возвращает (PhysicsState == EPhysicsState::Creating) || PendingCreate.HasAnyPendingState(bIncludePSOPrecaching) || !IsCreateRenderStateFullyCompleted()
```

<a id="sym-243711"></a>

## UFastGeoContainer::HasAnyPendingRecreateTasks

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1005 · function

```
bool UFastGeoContainer::HasAnyPendingRecreateTasks() const
```

AST · строки 1005–1008

```
1007 Возвращает bIsProcessingPSORecreate || !PSORecreateComponents.IsEmpty()
```

<a id="sym-243712"></a>

## UFastGeoContainer::HasAnyPendingDestroyTasks

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1011 · function

```
bool UFastGeoContainer::HasAnyPendingDestroyTasks() const
```

AST · строки 1011–1015

```
1014 Возвращает (PhysicsState == EPhysicsState::Destroying) || PendingDestroy.HasAnyPendingState()
```

<a id="sym-243713"></a>

## UFastGeoContainer::GetComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1017 · function

```
FFastGeoComponentCluster * UFastGeoContainer::GetComponentCluster(uint32 InComponentClusterTypeID,int32 InComponentClusterIndex)
```

AST · строки 1017–1029

```
1019 Если (FFastGeoHLOD::Type.IsSameTypeID(InComponentClusterTypeID))
1021   Возвращает HLODs.IsValidIndex(InComponentClusterIndex) ? &HLODs[InComponentClusterIndex] : nullptr
1023 Иначе
1023   Если (FFastGeoComponentCluster::Type.IsSameTypeID(InComponentClusterTypeID))
1025     Возвращает ComponentClusters.IsValidIndex(InComponentClusterIndex) ? &ComponentClusters[InComponentClusterIndex] : nullptr
1027 Вызывает check(false)
1028 Возвращает nullptr
```

<a id="sym-243714"></a>

## UFastGeoContainer::GetPrimitiveComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1031 · function

```
TArray<IPrimitiveComponent * > UFastGeoContainer::GetPrimitiveComponents() const
```

AST · строки 1031–1034

```
1033 Возвращает PrimitiveComponents
```

<a id="sym-243715"></a>

## UFastGeoContainer::GetStaticMeshComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1036 · function

```
TArray<IStaticMeshComponent * > UFastGeoContainer::GetStaticMeshComponents() const
```

AST · строки 1036–1039

```
1038 Возвращает StaticMeshComponents
```

<a id="sym-243716"></a>

## UFastGeoContainer::GetLevel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1041 · function

```
ULevel * UFastGeoContainer::GetLevel() const
```

Возвращает результат GetOuterULevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1041–1044

```
1043 Возвращает GetOuterULevel()
```

<a id="sym-243717"></a>

## UFastGeoContainer::GetWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1046 · function

```
UWorld * UFastGeoContainer::GetWorld() const
```

AST · строки 1046–1059

```
1048 Если (AsyncContext.IsInitialized())
1050   Возвращает AsyncContext.GetWorld()
1056 Вызывает check(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelGameThread())
1057 Объявляет — ULevel* Level = GetLevel();
1058 Возвращает Level ? Level->GetWorld() : nullptr
```

<a id="sym-243718"></a>

## UFastGeoContainer::GetWorldSubsystem

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1061 · function

```
UFastGeoWorldSubsystem * UFastGeoContainer::GetWorldSubsystem() const
```

AST · строки 1061–1072

```
1063 Если (AsyncContext.IsInitialized())
1065   Возвращает AsyncContext.GetWorldSubsystem()
1067 Если (UWorld* World = GetWorld())
1069   Возвращает World->GetSubsystemChecked<UFastGeoWorldSubsystem>()
1071 Возвращает nullptr
```

<a id="sym-243719"></a>

## UFastGeoContainer::GetScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1074 · function

```
FSceneInterface * UFastGeoContainer::GetScene() const
```

AST · строки 1074–1085

```
1076 Если (AsyncContext.IsInitialized())
1078   Возвращает AsyncContext.GetScene()
1080 Если (UWorld* World = GetWorld())
1082   Возвращает World->Scene
1084 Возвращает nullptr
```

<a id="sym-243720"></a>

## UFastGeoContainer::GetPhysicsScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1087 · function

```
FPhysScene * UFastGeoContainer::GetPhysicsScene() const
```

AST · строки 1087–1098

```
1089 Если (AsyncContext.IsInitialized())
1091   Возвращает AsyncContext.GetPhysicsScene()
1093 Если (UWorld* World = GetWorld())
1095   Возвращает World->GetPhysicsScene()
1097 Возвращает nullptr
```

<a id="sym-243721"></a>

## UFastGeoContainer::GetWorldTimeSeconds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1100 · function

```
float UFastGeoContainer::GetWorldTimeSeconds() const
```

AST · строки 1100–1111

```
1102 Если (AsyncContext.IsInitialized())
1104   Возвращает AsyncContext.GetTimeSeconds()
1109 Вызывает check(IsInGameThread() || IsInParallelGameThread())
1110 Возвращает GetWorld()->GetTimeSeconds()
```

<a id="sym-243722"></a>

## UFastGeoContainer::OnNavigationInitDone

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1113 · function

```
void UFastGeoContainer::OnNavigationInitDone(const UNavigationSystemBase & InNavigationSystem)
```

AST · строки 1113–1123

```
1115 Объявляет — const UWorld* World = GetWorld();
1116 Объявляет — const UNavigationSystemBase* NavigationSystem = World ? World->GetNavigationSystem() : nullptr;
1118 Если (NavigationSystem && (NavigationSystem == &InNavigationSystem))
1120   Вызывает UNavigationSystemBase::OnNavigationInitDoneStaticDelegate().RemoveAll(this)
1121   Вызывает RegisterToNavigationSystem()
```

<a id="sym-243723"></a>

## UFastGeoContainer::RegisterToNavigationSystem

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1125 · function

```
void UFastGeoContainer::RegisterToNavigationSystem()
```

AST · строки 1125–1170

```
1127 Объявляет — UWorld* World = GetWorld();
1129 Объявляет — const UNavigationSystemBase* NavigationSystem = World->GetNavigationSystem();
1130 Вызывает check(NavigationSystem)
1131 Вызывает check(NavigationSystem->IsWorldInitDone())
1132 Вызывает check(IsRegistered() || IsRegistering())
1134 Если (!FNavigationSystem::SupportsDynamicChanges(World))
1136   Завершает вызов без значения
1139 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::RegisterToNavigationSystem)
1140 Вызывает check(NavigationElementHandles.IsEmpty())
1142 Вызывает ForEachComponentCluster([this, World](FFastGeoComponentCluster& ComponentCluster) { ComponentCluster.ForEachComponent<FFastGeoPrimitiveComponent>([this, World](FFastGeoPrimitiveComponent& Component) { if (Component.IsNavigationRelevant()) { FNavigationElement Element(*this, reinterpret_cast<const uint64>(&Component)); Element.SetDirtyAreaOnRegistration(!Component.ShouldSkipNavigationDirtyAreaOnAddOrRemove()); Element.SetBounds(Component.GetNavigationBounds()); Element.SetBodySetup(Component.GetBodySetup()); Element.SetTransform(Component.GetTransform()); Element.SetGeometryExportType(Component.HasCustomNavigableGeometry()); Element.NavigationDataExportDelegate.BindWeakLambda(this, [&Component](const FNavigationElement& NavigationElement, FNavigationRelevantData& OutNavigationRelevantData) { Component.GetNavigationData(OutNavigationRelevantData); }); Element.CustomGeometryExportDelegate.BindWeakLambda(this, [&Component](const FNavigationElement& NavigationElement, FNavigableGeometryExport& OutGeometry, bool& bOutShouldExportDefaultGeometry) { bOutShouldExportDefaultGeometry = Component.DoCustomNavigableGeometryExport(OutGeometry); }); FNavigationElementHandle Handle = FNavigationSystem::AddNavigationElement(World, MoveTemp(Element)); if (ensure(Handle.IsValid())) { NavigationElementHandles.Add(Handle); } } }); })
```

<a id="sym-243724"></a>

## UFastGeoContainer::RegisterToNavigationSystem::__anone6aef25e0b02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1143 · function

```
UFastGeoContainer::RegisterToNavigationSystem::__anone6aef25e0b02(FFastGeoComponentCluster& ComponentCluster)
```

Лямбда AST · строки 1143–1169

```
1142 Захват лямбды — [this, World]
1144 Вызывает ComponentCluster.ForEachComponent<FFastGeoPrimitiveComponent>([this, World](FFastGeoPrimitiveComponent& Component) { if (Component.IsNavigationRelevant()) { FNavigationElement Element(*this, reinterpret_cast<const uint64>(&Component)); Element.SetDirtyAreaOnRegistration(!Component.ShouldSkipNavigationDirtyAreaOnAddOrRemove()); Element.SetBounds(Component.GetNavigationBounds()); Element.SetBodySetup(Component.GetBodySetup()); Element.SetTransform(Component.GetTransform()); Element.SetGeometryExportType(Component.HasCustomNavigableGeometry()); Element.NavigationDataExportDelegate.BindWeakLambda(this, [&Component](const FNavigationElement& NavigationElement, FNavigationRelevantData& OutNavigationRelevantData) { Component.GetNavigationData(OutNavigationRelevantData); }); Element.CustomGeometryExportDelegate.BindWeakLambda(this, [&Component](const FNavigationElement& NavigationElement, FNavigableGeometryExport& OutGeometry, bool& bOutShouldExportDefaultGeometry) { bOutShouldExportDefaultGeometry = Component.DoCustomNavigableGeometryExport(OutGeometry); }); FNavigationElementHandle Handle = FNavigationSystem::AddNavigationElement(World, MoveTemp(Element)); if (ensure(Handle.IsValid())) { NavigationElementHandles.Add(Handle); } } })
```

<a id="sym-243725"></a>

## UFastGeoContainer::RegisterToNavigationSystem::__anone6aef25e0b02::__anone6aef25e0c02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1145 · function

```
UFastGeoContainer::RegisterToNavigationSystem::__anone6aef25e0b02::__anone6aef25e0c02(FFastGeoPrimitiveComponent& Component)
```

Лямбда AST · строки 1145–1168

```
1144 Захват лямбды — [this, World]
1146 Если (Component.IsNavigationRelevant())
1148   Объявляет — FNavigationElement Element(*this, reinterpret_cast<const uint64>(&Component));
1149   Вызывает Element.SetDirtyAreaOnRegistration(!Component.ShouldSkipNavigationDirtyAreaOnAddOrRemove())
1150   Вызывает Element.SetBounds(Component.GetNavigationBounds())
1151   Вызывает Element.SetBodySetup(Component.GetBodySetup())
1152   Вызывает Element.SetTransform(Component.GetTransform())
1153   Вызывает Element.SetGeometryExportType(Component.HasCustomNavigableGeometry())
1154   Вызывает Element.NavigationDataExportDelegate.BindWeakLambda(this, [&Component](const FNavigationElement& NavigationElement, FNavigationRelevantData& OutNavigationRelevantData) { Component.GetNavigationData(OutNavigationRelevantData); })
1158   Вызывает Element.CustomGeometryExportDelegate.BindWeakLambda(this, [&Component](const FNavigationElement& NavigationElement, FNavigableGeometryExport& OutGeometry, bool& bOutShouldExportDefaultGeometry) { bOutShouldExportDefaultGeometry = Component.DoCustomNavigableGeometryExport(OutGeometry); })
1162   Объявляет — FNavigationElementHandle Handle = FNavigationSystem::AddNavigationElement(World, MoveTemp(Element));
1163   Если (ensure(Handle.IsValid()))
1165     Вызывает NavigationElementHandles.Add(Handle)
```

<a id="sym-243726"></a>

## UFastGeoContainer::RegisterToNavigationSystem::__anone6aef25e0b02::__anone6aef25e0c02::__anone6aef25e0d02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1155 · function

```
UFastGeoContainer::RegisterToNavigationSystem::__anone6aef25e0b02::__anone6aef25e0c02::__anone6aef25e0d02(const FNavigationElement& NavigationElement, FNavigationRelevantData& OutNavigationRelevantData)
```

Лямбда AST · строки 1155–1157

```
1154 Захват лямбды — [&Component]
1156 Вызывает Component.GetNavigationData(OutNavigationRelevantData)
```

<a id="sym-243727"></a>

## UFastGeoContainer::RegisterToNavigationSystem::__anone6aef25e0b02::__anone6aef25e0c02::__anone6aef25e0e02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1159 · function

```
UFastGeoContainer::RegisterToNavigationSystem::__anone6aef25e0b02::__anone6aef25e0c02::__anone6aef25e0e02(const FNavigationElement& NavigationElement, FNavigableGeometryExport& OutGeometry, bool& bOutShouldExportDefaultGeometry)
```

Лямбда AST · строки 1159–1161

```
1158 Захват лямбды — [&Component]
1160 Записывает в bOutShouldExportDefaultGeometry значение Component.DoCustomNavigableGeometryExport(OutGeometry)
```

<a id="sym-243728"></a>

## UFastGeoContainer::UnregisterFromNavigationSystem

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1172 · function

```
void UFastGeoContainer::UnregisterFromNavigationSystem()
```

AST · строки 1172–1187

```
1174 Вызывает UNavigationSystemBase::OnNavigationInitDoneStaticDelegate().RemoveAll(this)
1176 Если (!NavigationElementHandles.IsEmpty())
1178   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::UnregisterFromNavigationSystem)
1180   Перебор — for (FNavigationElementHandle& ElementHandle : NavigationElementHandles)
1182     Вызывает FNavigationSystem::RemoveNavigationElement(GetWorld(), ElementHandle)
1185   Вызывает NavigationElementHandles.Empty()
```

<a id="sym-243729"></a>

## UFastGeoContainer::OnCreateRenderStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1189 · function

```
void UFastGeoContainer::OnCreateRenderStateBegin_GameThread()
```

AST · строки 1189–1199

```
1191 Вызывает check(PendingCreate.RenderState.NumToProcess == 0)
1192 Вызывает check(PendingCreate.RenderState.TotalNumProcessed != PendingCreate.RenderState.ComponentsToProcess.Num())
1194 Записывает в PendingCreate.RenderState.bIsInBlockingWait значение GetWorldSubsystem()->IsWaitingForCompletion()
1195 Записывает в PendingCreate.RenderState.NumToProcess значение PendingCreate.RenderState.ComponentsToProcess.Num() - PendingCreate.RenderState.TotalNumProcessed
1198 Вызывает AsyncContext.UpdateTimeSeconds(GetWorld()->GetTimeSeconds())
```

<a id="sym-243730"></a>

## UFastGeoContainer::OnDestroyRenderStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1201 · function

```
void UFastGeoContainer::OnDestroyRenderStateBegin_GameThread()
```

AST · строки 1201–1210

```
1203 Вызывает check(PendingDestroy.RenderState.NumToProcess == 0)
1204 Вызывает check(PendingDestroy.RenderState.TotalNumProcessed != PendingDestroy.RenderState.ComponentsToProcess.Num())
1206 Записывает в PendingDestroy.RenderState.bIsInBlockingWait значение GetWorldSubsystem()->IsWaitingForCompletion()
1209 Записывает в PendingDestroy.RenderState.NumToProcess значение PendingDestroy.RenderState.ComponentsToProcess.Num()
```

<a id="sym-243731"></a>

## UFastGeoContainer::ExecuteCreateRenderState_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1213 · function

```
void UFastGeoContainer::ExecuteCreateRenderState_Concurrent(FFastGeoRenderStateBatch & State)
```

AST · строки 1213–1271

```
1215 Вызывает check(FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
1217 Объявляет — static constexpr int32 MinNumElementsToProcessPerThread = 8;
1218 Объявляет — const int32 NumComponentsToProcess = State.NumToProcess;
1219 Объявляет — const int32 MaxNumThreads = State.bIsInBlockingWait ? INT32_MAX : FastGeo::Private::GAsyncRenderStateTaskParallelWorkerCount;
1220 Объявляет — const int32 NumThreads = FMath::Clamp(NumComponentsToProcess / MinNumElementsToProcessPerThread, 1, MaxNumThreads);
1221 Объявляет — const bool bIsParallelForAllowed = NumThreads > 1 && FApp::ShouldUseThreadingForPerformance();
1223 Объявляет — float AvailableTimeBudgetMS;
1224 Объявляет — int32 AvailableComponentsBudget;
1225 Объявляет — int32 TimeEpoch;
1227 Объявляет — UFastGeoWorldSubsystem* WorldSubsystem = GetWorldSubsystem();
1228 Вызывает WorldSubsystem->RequestAsyncRenderStateTasksBudget_Concurrent(AvailableTimeBudgetMS, AvailableComponentsBudget, TimeEpoch)
1230 Объявляет — const int32 ComponentsBudget = FMath::Min(NumComponentsToProcess, AvailableComponentsBudget);
1231 Объявляет — const double TimeBudgetSeconds = AvailableTimeBudgetMS / 1000.0;
1232 Объявляет — UE::FTimeout Timeout = UE::FTimeout(TimeBudgetSeconds);
1234 Объявляет — std::atomic<int32> NextIndex{ 0 };
1235 Объявляет — std::atomic<int32> NumProcessed{ 0 };
1237 Если (ComponentsBudget > 0 && !Timeout.IsExpired())
1239   Вызывает ParallelFor(NumThreads, [&](int32 Index) { TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::ExecuteCreateRenderState_Concurrent); while(true) { // Time budget exceeded ? if (Timeout.IsExpired()) { return; } // All work completed ? const int32 LocalIndex = NextIndex.fetch_add(1, std::memory_order_relaxed); if (LocalIndex >= ComponentsBudget) { return; } FFastGeoComponent* ComponentToProcess = State.ComponentsToProcess[State.TotalNumProcessed + LocalIndex]; if constexpr (bDestroyFirst) { ComponentToProcess->DestroyRenderState(nullptr); } ComponentToProcess->CreateRenderState(nullptr); NumProcessed.fetch_add(1, std::memory_order_relaxed); } }, bIsParallelForAllowed ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
1269 Записывает в State.NumProcessed значение NumProcessed.load(std::memory_order_relaxed)
1270 Вызывает WorldSubsystem->CommitAsyncRenderStateTasksBudget_Concurrent(Timeout.GetElapsedSeconds() * 1000, State.NumProcessed, TimeEpoch)
```

<a id="sym-243732"></a>

## UFastGeoContainer::ExecuteCreateRenderState_Concurrent::__anone6aef25e0f02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1240 · function

```
UFastGeoContainer::ExecuteCreateRenderState_Concurrent::__anone6aef25e0f02(int32 Index)
```

Лямбда AST · строки 1240–1266

```
1239 Захват лямбды — [&]
1241 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::ExecuteCreateRenderState_Concurrent)
1242 Цикл с условием — while(true)
1245   Если (Timeout.IsExpired())
1247     Завершает вызов без значения
1251   Объявляет — const int32 LocalIndex = NextIndex.fetch_add(1, std::memory_order_relaxed);
1252   Если (LocalIndex >= ComponentsBudget)
1254     Завершает вызов без значения
1257   Объявляет — FFastGeoComponent* ComponentToProcess = State.ComponentsToProcess[State.TotalNumProcessed + LocalIndex];
1258   Если (bDestroyFirst)
1260     Вызывает ComponentToProcess->DestroyRenderState(nullptr)
1262   Вызывает ComponentToProcess->CreateRenderState(nullptr)
1264   Вызывает NumProcessed.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-243733"></a>

## UFastGeoContainer::ExecuteCreateRenderState_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1274 · prototype

```
void UFastGeoContainer::ExecuteCreateRenderState_Concurrent(FFastGeoRenderStateBatch &)
```

[Разбор связанной реализации](symbols-0244.md#sym-243731)

Комментарий исходника

```
Explicit template instantiations
```

<a id="sym-243734"></a>

## UFastGeoContainer::ExecuteCreateRenderState_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1276 · prototype

```
void UFastGeoContainer::ExecuteCreateRenderState_Concurrent(FFastGeoRenderStateBatch &)
```

[Разбор связанной реализации](symbols-0244.md#sym-243731)

<a id="sym-243735"></a>

## UFastGeoContainer::OnCreateRenderState_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1279 · function

```
void UFastGeoContainer::OnCreateRenderState_Concurrent()
```

AST · строки 1279–1283

```
1281 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnCreateRenderState_Concurrent)
1282 Вызывает ExecuteCreateRenderState_Concurrent<false>(PendingCreate.RenderState)
```

<a id="sym-243736"></a>

## UFastGeoContainer::OnDestroyRenderState_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1285 · function

```
void UFastGeoContainer::OnDestroyRenderState_Concurrent()
```

AST · строки 1285–1300

```
1287 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnDestroyRenderState_Concurrent)
1289 Вызывает check(PendingDestroy.RenderState.NumToProcess == PendingDestroy.RenderState.ComponentsToProcess.Num())
1291 Объявляет — FFastGeoDestroyRenderStateContext Context(GetScene());
1293 Перебор — for (FFastGeoComponent* Component : PendingDestroy.RenderState.ComponentsToProcess)
1295   Вызывает Component->DestroyRenderState(&Context)
1298 Записывает в PendingDestroy.RenderState.NumProcessed значение PendingDestroy.RenderState.NumToProcess
```

<a id="sym-243737"></a>

## UFastGeoContainer::OnCreateRenderStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1302 · function

```
void UFastGeoContainer::OnCreateRenderStateEnd_GameThread()
```

AST с фрагментами · строки 1302–1377

```
1304 Если (FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
1306   Вызывает check(PendingCreate.RenderState.NumToProcess != 0)
1307   Вызывает check(PendingCreate.RenderState.TotalNumProcessed != PendingCreate.RenderState.ComponentsToProcess.Num())
1310 Объявляет — const int32 BatchNumProcessed = PendingCreate.RenderState.NumProcessed;
1311 Объявляет — const int32 BatchStartIndex = PendingCreate.RenderState.TotalNumProcessed;
1313 Обновляет PendingCreate.RenderState.TotalNumProcessed операцией += с BatchNumProcessed
1314 Записывает в PendingCreate.RenderState.NumToProcess значение 0
1315 Записывает в PendingCreate.RenderState.NumProcessed значение 0
1316 Записывает в PendingCreate.RenderState.bIsInBlockingWait значение false
1318 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
1323   Если (GetPSOPrecacheProxyCreationStrategy() != EPSOPrecacheProxyCreationStrategy::AlwaysCreate)
1325     Цикл — for (int32 i = 0; i < BatchNumProcessed; ++i)
1327       Объявляет — FFastGeoComponent* Comp = PendingCreate.RenderState.ComponentsToProcess[BatchStartIndex + i];
1328       Если (Comp->IsRenderStateDelayed())
1330         Вызывает PSODeferredPendingComponents.Add(Comp)
1336       Иначе
1336         Если (Comp->NeedsPSORecreate() && !Comp->GetPSOPrecacheComponentData().IsPSOPrecaching())
1338           Вызывает RoutePSORecreateComponent(Comp)
1344 Если (!IsInitialCreateRenderStatePassCompleted())
1346   Вызывает check(FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
1347   Вызывает StartCreateRenderStateWork()
1349 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
1350   Вложенное определение — else if (HasPSODeferredComponents())
1372 Операция — else { // Render work complete - check if all registration systems are done TryCompleteRegistration(); }
```

<a id="sym-243738"></a>

## UFastGeoContainer::OnComponentPSOPrecacheCompleted

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1380 · function

```
void UFastGeoContainer::OnComponentPSOPrecacheCompleted(FFastGeoComponent * Component)
```

AST · строки 1380–1397

```
1382 Вызывает check(IsInGameThread())
1384 Если (PSODeferredPendingComponents.Contains(Component))
1387   Вызывает OnPSODeferredReady(Component)
1389 Иначе
1389   Если (Component->NeedsPSORecreate())
1392     Вызывает RoutePSORecreateComponent(Component)
```

<a id="sym-243739"></a>

## UFastGeoContainer::OnPSODeferredReady

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1399 · function

```
void UFastGeoContainer::OnPSODeferredReady(FFastGeoComponent * Component)
```

AST · строки 1399–1410

```
1401 Вызывает check(IsInGameThread())
1404 Вызывает PSODeferredPendingComponents.Remove(Component)
1405 Вызывает PSODeferredReadyComponents.Add(Component)
1409 Вызывает CheckPSODeferredReadiness()
```

<a id="sym-243740"></a>

## UFastGeoContainer::CheckPSODeferredReadiness

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1412 · function

```
void UFastGeoContainer::CheckPSODeferredReadiness(bool bPollPending)
```

AST · строки 1412–1469

```
1414 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::CheckPSODeferredReadiness)
1415 Вызывает check(IsInGameThread())
1417 Если (PSODeferredPendingComponents.IsEmpty() && PSODeferredReadyComponents.IsEmpty())
1419   Завершает вызов без значения
1422 Если (bPollPending)
1430   Цикл — for (auto It = PSODeferredPendingComponents.CreateIterator(); It; ++It)
1432     Объявляет — FFastGeoComponent* Comp = *It;
1433     Если (!Comp->GetPSOPrecacheComponentData().IsPSOPrecaching())
1435       Вызывает PSODeferredReadyComponents.Add(Comp)
1436       Вызывает It.RemoveCurrent()
1441 Если (PSODeferredReadyComponents.IsEmpty())
1444   Завершает вызов без значения
1447 Если (bIsProcessingPSODeferredCreate)
1451   Завершает вызов без значения
1457 Вызывает check(PSODeferredCreateState.ComponentsToProcess.IsEmpty())
1458 Вызывает PSODeferredCreateState.Reset()
1459 Записывает в PSODeferredCreateState.ComponentsToProcess значение MoveTemp(PSODeferredReadyComponents)
1465 Если (RegistrationState == ERegistrationState::Registering)
1467   Вызывает StartDeferredCreateRenderStateWork()
```

<a id="sym-243741"></a>

## UFastGeoContainer::ForceCreateDeferredComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1471 · function

```
void UFastGeoContainer::ForceCreateDeferredComponents()
```

AST · строки 1471–1505

```
1473 Вызывает check(IsInGameThread())
1478 Если (!HasPSODeferredComponents())
1480   Завершает вызов без значения
1487 Цикл с условием — while (bIsProcessingPSODeferredCreate)
1489   Вызывает TickRenderWork(/*bWaitForCompletion=*/ true)
1491 Вызывает check(PSODeferredCreateState.ComponentsToProcess.IsEmpty())
1498 Вызывает check(PSODeferredCreateState.ComponentsToProcess.IsEmpty())
1499 Вызывает PSODeferredCreateState.Reset()
1500 Записывает в PSODeferredCreateState.ComponentsToProcess значение MoveTemp(PSODeferredReadyComponents)
1501 Вызывает PSODeferredCreateState.ComponentsToProcess.Append(PSODeferredPendingComponents.Array())
1502 Вызывает PSODeferredPendingComponents.Reset()
1503 Вызывает GetWorldSubsystem()->UnregisterContainerWithPSODeferredWork(this)
1504 Вызывает StartDeferredCreateRenderStateWork()
```

<a id="sym-243742"></a>

## UFastGeoContainer::StartDeferredCreateRenderStateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1507 · function

```
void UFastGeoContainer::StartDeferredCreateRenderStateWork()
```

AST · строки 1507–1517

```
1509 Вызывает check(IsInGameThread())
1510 Записывает в bIsProcessingPSODeferredCreate значение true
1511 Если (FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
1513   Объявляет — UFastGeoWorldSubsystem* WorldSubsystem = GetWorldSubsystem();
1514   Вызывает WorldSubsystem->PushAsyncDeferredCreateJob(this)
```

<a id="sym-243743"></a>

## UFastGeoContainer::OnDeferredCreateRenderStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1519 · function

```
void UFastGeoContainer::OnDeferredCreateRenderStateBegin_GameThread()
```

AST · строки 1519–1525

```
1521 Вызывает check(IsInGameThread())
1522 Записывает в PSODeferredCreateState.NumToProcess значение PSODeferredCreateState.ComponentsToProcess.Num() - PSODeferredCreateState.TotalNumProcessed
1523 Записывает в PSODeferredCreateState.bIsInBlockingWait значение GetWorldSubsystem()->IsWaitingForCompletion()
1524 Вызывает AsyncContext.UpdateTimeSeconds(GetWorld()->GetTimeSeconds())
```

<a id="sym-243744"></a>

## UFastGeoContainer::OnDeferredCreateRenderState_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1527 · function

```
void UFastGeoContainer::OnDeferredCreateRenderState_Concurrent()
```

AST · строки 1527–1531

```
1529 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnDeferredCreateRenderState_Concurrent)
1530 Вызывает ExecuteCreateRenderState_Concurrent<false>(PSODeferredCreateState)
```

<a id="sym-243745"></a>

## UFastGeoContainer::OnDeferredCreateRenderStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1533 · function

```
void UFastGeoContainer::OnDeferredCreateRenderStateEnd_GameThread()
```

AST · строки 1533–1563

```
1535 Вызывает check(IsInGameThread())
1536 Обновляет PSODeferredCreateState.TotalNumProcessed операцией += с PSODeferredCreateState.NumProcessed
1537 Записывает в PSODeferredCreateState.NumToProcess значение 0
1538 Записывает в PSODeferredCreateState.NumProcessed значение 0
1539 Записывает в PSODeferredCreateState.bIsInBlockingWait значение false
1540 Записывает в bIsProcessingPSODeferredCreate значение false
1542 Если (!PSODeferredCreateState.IsCompleted())
1545   Вызывает StartDeferredCreateRenderStateWork()
1547 Иначе
1549   Вызывает PSODeferredCreateState.Reset()
1550   Если (HasPSODeferredComponents())
1556     Вызывает CheckPSODeferredReadiness(/*bPollPending=*/ true)
1558   Иначе
1560     Вызывает TryCompleteRegistration()
```

<a id="sym-243746"></a>

## UFastGeoContainer::TickDeferredCreate_Sync

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1565 · function

```
bool UFastGeoContainer::TickDeferredCreate_Sync(const UE::FTimeout & Timeout)
```

AST · строки 1565–1590

```
1567 Если (PSODeferredCreateState.ComponentsToProcess.IsEmpty())
1569   Возвращает true
1572 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::TickDeferredCreate_Sync)
1573 Если (PSODeferredCreateState.ComponentsToProcess.Num() > 0 && PSODeferredCreateState.NumToProcess == 0)
1575   Вызывает OnDeferredCreateRenderStateBegin_GameThread()
1578 Объявляет — const bool bCompleted = FastGeo::AdvanceRenderStateBudgeted(PSODeferredCreateState, Timeout, [](FFastGeoComponent* Component) { TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoComponent_CreateRenderState); Component->CreateRenderState(nullptr); });
1584 Если (bCompleted)
1586   Вызывает FastGeo::Private::ResetBatchForSyncCompletion(PSODeferredCreateState)
1587   Вызывает OnDeferredCreateRenderStateEnd_GameThread()
1589 Возвращает bCompleted
```

<a id="sym-243747"></a>

## UFastGeoContainer::TickDeferredCreate_Sync::__anone6aef25e1002

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1579 · function

```
UFastGeoContainer::TickDeferredCreate_Sync::__anone6aef25e1002(FFastGeoComponent* Component)
```

Лямбда AST · строки 1579–1582

```
1578 Захват лямбды — []
1580 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoComponent_CreateRenderState)
1581 Вызывает Component->CreateRenderState(nullptr)
```

<a id="sym-243748"></a>

## UFastGeoContainer::RoutePSORecreateComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1592 · function

```
void UFastGeoContainer::RoutePSORecreateComponent(FFastGeoComponent * Component)
```

AST · строки 1592–1605

```
1594 Вызывает check(Component->NeedsPSORecreate())
1595 Если (FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
1598   Вызывает PushPSORecreateComponent(Component)
1600 Иначе
1603   Вызывает Component->MarkRenderStateDirty(false)
```

<a id="sym-243749"></a>

## UFastGeoContainer::PushPSORecreateComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1607 · function

```
void UFastGeoContainer::PushPSORecreateComponent(FFastGeoComponent * Component)
```

AST · строки 1607–1624

```
1609 Вызывает check(IsInGameThread())
1611 Вызывает check(FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
1614 Если (RegistrationState == ERegistrationState::Unregistering)
1616   Завершает вызов без значения
1619 Вызывает PSORecreateComponents.Add(Component)
1620 Если (!bIsProcessingPSORecreate)
1622   Вызывает StartRecreateRenderStateWork()
```

<a id="sym-243750"></a>

## UFastGeoContainer::StartRecreateRenderStateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1626 · function

```
void UFastGeoContainer::StartRecreateRenderStateWork()
```

AST · строки 1626–1668

```
1628 Вызывает check(IsInGameThread())
1630 Объявляет — bool bBatchGrew = false;
1632 Если (!PSORecreateState.IsCompleted())
1636   Вызывает check(bIsProcessingPSORecreate)
1637   Если (!PSORecreateComponents.IsEmpty())
1639     Вызывает PSORecreateState.ComponentsToProcess.Append(PSORecreateComponents)
1640     Вызывает PSORecreateComponents.Reset()
1641     Записывает в bBatchGrew значение true
1644 Иначе
1647   Вызывает check(!bIsProcessingPSORecreate)
1648   Записывает в bIsProcessingPSORecreate значение true
1649   Вызывает PSORecreateState.Reset()
1650   Записывает в PSORecreateState.ComponentsToProcess значение MoveTemp(PSORecreateComponents)
1651   Записывает в bBatchGrew значение true
1656 Если (bBatchGrew)
1658   Вызывает FastGeo::Private::RemoveDuplicatesInPendingRange(PSORecreateState)
1661 Если (FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
1663   Объявляет — UFastGeoWorldSubsystem* WorldSubsystem = GetWorldSubsystem();
1664   Вызывает WorldSubsystem->RegisterContainerWithAsyncPSORecreateWork(this)
1665   Вызывает WorldSubsystem->PushAsyncRecreateRenderStateJob(this)
```

<a id="sym-243751"></a>

## UFastGeoContainer::OnRecreateRenderStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1670 · function

```
void UFastGeoContainer::OnRecreateRenderStateBegin_GameThread()
```

AST · строки 1670–1676

```
1672 Вызывает check(IsInGameThread())
1673 Записывает в PSORecreateState.NumToProcess значение PSORecreateState.ComponentsToProcess.Num() - PSORecreateState.TotalNumProcessed
1674 Записывает в PSORecreateState.bIsInBlockingWait значение GetWorldSubsystem()->IsWaitingForCompletion()
1675 Вызывает AsyncContext.UpdateTimeSeconds(GetWorld()->GetTimeSeconds())
```

<a id="sym-243752"></a>

## UFastGeoContainer::OnRecreateRenderState_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1678 · function

```
void UFastGeoContainer::OnRecreateRenderState_Concurrent()
```

AST · строки 1678–1682

```
1680 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnRecreateRenderState_Concurrent)
1681 Вызывает ExecuteCreateRenderState_Concurrent<true>(PSORecreateState)
```

<a id="sym-243753"></a>

## UFastGeoContainer::OnRecreateRenderStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1684 · function

```
void UFastGeoContainer::OnRecreateRenderStateEnd_GameThread()
```

AST · строки 1684–1724

```
1686 Вызывает check(IsInGameThread())
1687 Вызывает check(bIsProcessingPSORecreate)
1688 Обновляет PSORecreateState.TotalNumProcessed операцией += с PSORecreateState.NumProcessed
1689 Записывает в PSORecreateState.NumToProcess значение 0
1690 Записывает в PSORecreateState.NumProcessed значение 0
1691 Записывает в PSORecreateState.bIsInBlockingWait значение false
1695 Если (RegistrationState == ERegistrationState::Unregistering)
1697   Вызывает PSORecreateState.Reset()
1698   Вызывает PSORecreateComponents.Reset()
1699   Записывает в bIsProcessingPSORecreate значение false
1700   Вызывает GetWorldSubsystem()->UnregisterContainerWithAsyncPSORecreateWork(this)
1702   Вызывает TryCompleteUnregistration()
1703   Завершает вызов без значения
1706 Если (!PSORecreateState.IsCompleted())
1708   Вызывает StartRecreateRenderStateWork()
1710 Иначе
1712   Вызывает PSORecreateState.Reset()
1713   Записывает в bIsProcessingPSORecreate значение false
1715   Если (!PSORecreateComponents.IsEmpty())
1717     Вызывает StartRecreateRenderStateWork()
1719   Иначе
1721     Вызывает GetWorldSubsystem()->UnregisterContainerWithAsyncPSORecreateWork(this)
```

<a id="sym-243754"></a>

## UFastGeoContainer::OnDestroyRenderStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1727 · function

```
void UFastGeoContainer::OnDestroyRenderStateEnd_GameThread()
```

AST · строки 1727–1750

```
1729 Если (FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
1731   Вызывает check(PendingDestroy.RenderState.NumToProcess != 0)
1732   Вызывает check(PendingDestroy.RenderState.TotalNumProcessed != PendingDestroy.RenderState.ComponentsToProcess.Num())
1735 Обновляет PendingDestroy.RenderState.TotalNumProcessed операцией += с PendingDestroy.RenderState.NumProcessed
1736 Записывает в PendingDestroy.RenderState.NumToProcess значение 0
1737 Записывает в PendingDestroy.RenderState.NumProcessed значение 0
1738 Записывает в PendingDestroy.RenderState.bIsInBlockingWait значение false
1740 Если (!IsDestroyRenderStateCompleted())
1742   Вызывает check(FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
1743   Вызывает StartDestroyRenderStateWork()
1745 Иначе
1748   Вызывает TryCompleteUnregistration()
```

<a id="sym-243755"></a>

## UFastGeoContainer::BeginDestroy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1752 · function

```
void UFastGeoContainer::BeginDestroy()
```

AST · строки 1752–1769

```
1754 Вызывает Super::BeginDestroy()
1755 Вызывает DestroyFence.BeginFence()
1757 Ветка препроцессора — #if WITH_EDITOR
1758   Если (!IsTemplate())
1760     Вызывает ForEachComponentCluster([](FFastGeoComponentCluster& ComponentCluster) { ComponentCluster.ForEachComponent<FFastGeoPrimitiveComponent>([](FFastGeoPrimitiveComponent& Component) { Component.NotifyRenderStateChanged(); }); })
```

<a id="sym-243756"></a>

## UFastGeoContainer::BeginDestroy::__anone6aef25e1102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1761 · function

```
UFastGeoContainer::BeginDestroy::__anone6aef25e1102(FFastGeoComponentCluster& ComponentCluster)
```

Лямбда AST · строки 1761–1766

```
1760 Захват лямбды — []
1762 Вызывает ComponentCluster.ForEachComponent<FFastGeoPrimitiveComponent>([](FFastGeoPrimitiveComponent& Component) { Component.NotifyRenderStateChanged(); })
```

<a id="sym-243757"></a>

## UFastGeoContainer::BeginDestroy::__anone6aef25e1102::__anone6aef25e1202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1763 · function

```
UFastGeoContainer::BeginDestroy::__anone6aef25e1102::__anone6aef25e1202(FFastGeoPrimitiveComponent& Component)
```

Лямбда AST · строки 1763–1765

```
1762 Захват лямбды — []
1764 Вызывает Component.NotifyRenderStateChanged()
```

<a id="sym-243758"></a>

## UFastGeoContainer::IsReadyForFinishDestroy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1771 · function

```
bool UFastGeoContainer::IsReadyForFinishDestroy()
```

AST · строки 1771–1774

```
1773 Возвращает Super::IsReadyForFinishDestroy() && DestroyFence.IsFenceComplete()
```

<a id="sym-243759"></a>

## UFastGeoContainer::AddComponentCluster

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1776 · function

```
void UFastGeoContainer::AddComponentCluster(FFastGeoComponentCluster * ComponentCluster)
```

AST · строки 1776–1789

```
1778 Объявляет — FFastGeoComponentCluster* NewComponentCluster;
1779 Если (ComponentCluster->IsA<FFastGeoHLOD>())
1781   Записывает в NewComponentCluster значение &HLODs.Add_GetRef(*ComponentCluster->CastTo<FFastGeoHLOD>())
1782   Вызывает NewComponentCluster->SetComponentClusterIndex(HLODs.Num() - 1)
1784 Иначе
1786   Записывает в NewComponentCluster значение &ComponentClusters.Add_GetRef(*ComponentCluster)
1787   Вызывает NewComponentCluster->SetComponentClusterIndex(ComponentClusters.Num() - 1)
```

<a id="sym-243760"></a>

## FFastGeoGatherFastGeoContainerAssetRefsArchive::FFastGeoGatherFastGeoContainerAssetRefsArchive

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1794 · function

```
FFastGeoGatherFastGeoContainerAssetRefsArchive::FFastGeoGatherFastGeoContainerAssetRefsArchive(UFastGeoContainer & Container)
```

AST · строки 1794–1798

```
1795 Инициализирует — : FFastGeoGatherFastGeoContainerAssetRefsArchive()
1797 Вызывает Container.SerializeComponentClusters(*this)
```

<a id="sym-243761"></a>

## FFastGeoGatherFastGeoContainerAssetRefsArchive::FFastGeoGatherFastGeoContainerAssetRefsArchive

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1801 · function

```
FFastGeoGatherFastGeoContainerAssetRefsArchive::FFastGeoGatherFastGeoContainerAssetRefsArchive(UFastGeoContainer & Container,TFunctionRef<bool (const FFastGeoComponent &)> ShouldSerializeComponent)
```

AST · строки 1801–1805

```
1802 Инициализирует — : FFastGeoGatherFastGeoContainerAssetRefsArchive()
1804 Вызывает Container.SerializeComponentClustersWithFilter(*this, ShouldSerializeComponent)
```

<a id="sym-243762"></a>

## FFastGeoGatherFastGeoContainerAssetRefsArchive::operator <<

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1808 · function

```
FArchive & FFastGeoGatherFastGeoContainerAssetRefsArchive::operator <<(UObject * & Obj)
```

Границы Ctags · строки 1808–1819

```
1810 Если (Obj && !Obj->IsTemplate() && !Obj->HasAnyFlags(RF_Transient))
1812   Если (!UniqueAssets.Contains(Obj))
1814     Вызывает check(IsKnownClass(Obj->GetClass()))
1815     Вызывает UniqueAssets.Add(Obj)
1818 Возвращает *this
```

<a id="sym-243763"></a>

## FFastGeoGatherFastGeoContainerAssetRefsArchive::operator <<

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1821 · function

```
FArchive & FFastGeoGatherFastGeoContainerAssetRefsArchive::operator <<(FObjectPtr & Obj)
```

Границы Ctags · строки 1821–1827

```
1823 Объявляет — UObject* ObjPtr = Obj.Get();
1824 Объявляет — FArchive& Result = operator<<(ObjPtr);
1825 Записывает в Obj значение ObjPtr
1826 Возвращает Result
```

<a id="sym-243764"></a>

## FFastGeoGatherFastGeoContainerAssetRefsArchive::GetUniqueAssets

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1829 · function

```
const TSet<UObject * > & FFastGeoGatherFastGeoContainerAssetRefsArchive::GetUniqueAssets()
```

Границы Ctags · строки 1829–1829

```
1829 Возвращает UniqueAssets
```

<a id="sym-243765"></a>

## FFastGeoGatherFastGeoContainerAssetRefsArchive::FFastGeoGatherFastGeoContainerAssetRefsArchive

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1832 · function

```
FFastGeoGatherFastGeoContainerAssetRefsArchive::FFastGeoGatherFastGeoContainerAssetRefsArchive()
```

AST · строки 1832–1848

```
1834 Вызывает KnownClasses.Add(UTexture::StaticClass())
1835 Вызывает KnownClasses.Add(UTextureLightProfile::StaticClass())
1836 Вызывает KnownClasses.Add(URuntimeVirtualTexture::StaticClass())
1837 Вызывает KnownClasses.Add(UStaticMesh::StaticClass())
1838 Вызывает KnownClasses.Add(UMaterialInterface::StaticClass())
1839 Вызывает KnownClasses.Add(UPhysicalMaterial::StaticClass())
1840 Вызывает KnownClasses.Add(USkeletalMesh::StaticClass())
1841 Вызывает KnownClasses.Add(UTransformProviderData::StaticClass())
1843 Вызывает SetIsPersistent(true)
1844 Вызывает SetIsSaving(true)
1845 Записывает в ArIgnoreOuterRef значение true
1846 Записывает в ArIsObjectReferenceCollector значение true
1847 Записывает в ArShouldSkipBulkData значение true
```

<a id="sym-243766"></a>

## FFastGeoGatherFastGeoContainerAssetRefsArchive::IsKnownClass

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1850 · function

```
bool FFastGeoGatherFastGeoContainerAssetRefsArchive::IsKnownClass(UClass * Class)
```

AST · строки 1850–1860

```
1852 Перебор — for (UClass* KnownClass : KnownClasses)
1854   Если (Class->IsChildOf(KnownClass))
1856     Возвращает true
1859 Возвращает false
```

<a id="sym-243767"></a>

## UFastGeoContainer::PreSave

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1867 · function

```
void UFastGeoContainer::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1867–1943

```
1869 Вызывает Super::PreSave(ObjectSaveContext)
1871 Вызывает ForEachComponentCluster([&ObjectSaveContext](FFastGeoComponentCluster& ComponentCluster) { ComponentCluster.PreSave(ObjectSaveContext); })
1879 Если (ObjectSaveContext.IsCooking())
1881   Объявляет — TSet<UMaterialInterface*> BaseSet;
1882   Объявляет — TSet<UMaterialInterface*> NaniteOverrideSet;
1884   Вызывает ForEachComponentCluster([&BaseSet, &NaniteOverrideSet](const FFastGeoComponentCluster& Cluster) { Cluster.ForEachComponent<FFastGeoComponent>([&BaseSet, &NaniteOverrideSet](const FFastGeoComponent& Comp) { Comp.ForEachMaterial([&BaseSet, &NaniteOverrideSet](UMaterialInterface* Mat, bool bIsNaniteOverride) { if (bIsNaniteOverride) { NaniteOverrideSet.Add(Mat); } else { BaseSet.Add(Mat); } }); }); })
1903   Записывает в NaniteOverrideSet значение NaniteOverrideSet.Difference(BaseSet)
1905   Вызывает MaterialAssetHardRefs.Reset(BaseSet.Num())
1906   Перебор — for (UMaterialInterface* Mat : BaseSet)
1908     Вызывает MaterialAssetHardRefs.Add(Mat)
1911   Вызывает MaterialAssetNaniteOverrideSoftRefs.Reset(NaniteOverrideSet.Num())
1912   Перебор — for (UMaterialInterface* Mat : NaniteOverrideSet)
1914     Вызывает MaterialAssetNaniteOverrideSoftRefs.Emplace(Mat)
1918   Вызывает CachedMaterialAssets.Reset()
1919   Записывает в bMaterialAssetsCached значение false
1925   Объявляет — auto IsNonRenderOnly = [](const FFastGeoComponent& Comp) -> bool { const FFastGeoPrimitiveComponent* Primitive = Comp.CastTo<FFastGeoPrimitiveComponent>(); return Primitive && (Primitive->IsCollisionEnabled() || Primitive->IsNavigationRelevant()); };
1931   Объявляет — FFastGeoGatherFastGeoContainerAssetRefsArchive NonRenderOnlyGatherAr(*this, IsNonRenderOnly);
1932   Объявляет — const TSet<UObject*>& NonRenderOnlyAssetSet = NonRenderOnlyGatherAr.GetUniqueAssets();
1934   Вызывает NonRenderOnlyAssetMask.Init(false, Assets.Num())
1935   Цикл — for (int32 i = 0; i < Assets.Num(); ++i)
1937     Если (NonRenderOnlyAssetSet.Contains(Assets[i]))
1939       Записывает в NonRenderOnlyAssetMask[i] значение true
```

<a id="sym-243768"></a>

## UFastGeoContainer::PreSave::__anone6aef25e1302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1872 · function

```
UFastGeoContainer::PreSave::__anone6aef25e1302(FFastGeoComponentCluster& ComponentCluster)
```

Лямбда AST · строки 1872–1874

```
1871 Захват лямбды — [&ObjectSaveContext]
1873 Вызывает ComponentCluster.PreSave(ObjectSaveContext)
```

<a id="sym-243769"></a>

## UFastGeoContainer::PreSave::__anone6aef25e1402

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1885 · function

```
UFastGeoContainer::PreSave::__anone6aef25e1402(const FFastGeoComponentCluster& Cluster)
```

Лямбда AST · строки 1885–1900

```
1884 Захват лямбды — [&BaseSet, &NaniteOverrideSet]
1886 Вызывает Cluster.ForEachComponent<FFastGeoComponent>([&BaseSet, &NaniteOverrideSet](const FFastGeoComponent& Comp) { Comp.ForEachMaterial([&BaseSet, &NaniteOverrideSet](UMaterialInterface* Mat, bool bIsNaniteOverride) { if (bIsNaniteOverride) { NaniteOverrideSet.Add(Mat); } else { BaseSet.Add(Mat); } }); })
```

<a id="sym-243770"></a>

## UFastGeoContainer::PreSave::__anone6aef25e1402::__anone6aef25e1502

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1887 · function

```
UFastGeoContainer::PreSave::__anone6aef25e1402::__anone6aef25e1502(const FFastGeoComponent& Comp)
```

Лямбда AST · строки 1887–1899

```
1886 Захват лямбды — [&BaseSet, &NaniteOverrideSet]
1888 Вызывает Comp.ForEachMaterial([&BaseSet, &NaniteOverrideSet](UMaterialInterface* Mat, bool bIsNaniteOverride) { if (bIsNaniteOverride) { NaniteOverrideSet.Add(Mat); } else { BaseSet.Add(Mat); } })
```

<a id="sym-243771"></a>

## UFastGeoContainer::PreSave::__anone6aef25e1402::__anone6aef25e1502::__anone6aef25e1602

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1889 · function

```
UFastGeoContainer::PreSave::__anone6aef25e1402::__anone6aef25e1502::__anone6aef25e1602(UMaterialInterface* Mat, bool bIsNaniteOverride)
```

Лямбда AST · строки 1889–1898

```
1888 Захват лямбды — [&BaseSet, &NaniteOverrideSet]
1890 Если (bIsNaniteOverride)
1892   Вызывает NaniteOverrideSet.Add(Mat)
1894 Иначе
1896   Вызывает BaseSet.Add(Mat)
```

<a id="sym-243772"></a>

## UFastGeoContainer::PreSave::__anone6aef25e1702

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1926 · function

```
bool UFastGeoContainer::PreSave::__anone6aef25e1702(const FFastGeoComponent& Comp)
```

Лямбда AST · строки 1926–1929

```
1925 Захват лямбды — []
1927 Объявляет — const FFastGeoPrimitiveComponent* Primitive = Comp.CastTo<FFastGeoPrimitiveComponent>();
1928 Возвращает Primitive && (Primitive->IsCollisionEnabled() || Primitive->IsNavigationRelevant())
```

<a id="sym-243773"></a>

## UFastGeoContainer::CollectAssetReferences

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1946 · function

```
void UFastGeoContainer::CollectAssetReferences()
```

AST · строки 1946–1949

```
1948 Записывает в Assets значение FFastGeoGatherFastGeoContainerAssetRefsArchive(*this).GetUniqueAssets().Array()
```

<a id="sym-243774"></a>

## UFastGeoContainer::OnCreated

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1951 · function

```
void UFastGeoContainer::OnCreated(bool bCollectReferences)
```

AST · строки 1951–1965

```
1953 Объявляет — const bool bIsGameWorld = GetWorld()->IsGameWorld();
1956 Вызывает InitializeDynamicProperties(bIsGameWorld)
1959 Если (bCollectReferences || !bIsGameWorld)
1963   Вызывает CollectAssetReferences()
```

<a id="sym-243775"></a>

## UFastGeoContainer::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1967 · function

```
void UFastGeoContainer::Serialize(FArchive & Ar)
```

AST · строки 1967–1995

```
1969 Вызывает Super::Serialize(Ar)
1971 Объявляет — FastGeo::Private::FAssetRemapArchive AssetRemapAr(Ar, Assets);
1972 Вызывает SerializeComponentClusters(AssetRemapAr)
1973 Операция — Ar << NonRenderOnlyAssetMask
1977 Операция — Ar << MaterialAssetHardRefs
1979 Ветка препроцессора — #if !WITH_EDITOR
1980   Если (Ar.IsLoading())
1984     Вызывает ConditionalStripRenderOnlyComponentsAndAssets()
1987     Вызывает InitializeDynamicProperties(true)
1992     Вызывает CacheMaterialAssets()
```

<a id="sym-243776"></a>

## UFastGeoContainer::SerializeComponentClusters

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 1997 · function

```
void UFastGeoContainer::SerializeComponentClusters(FArchive & Ar)
```

AST · строки 1997–2001

```
1999 Операция — Ar << ComponentClusters
2000 Операция — Ar << HLODs
```

<a id="sym-243777"></a>

## UFastGeoContainer::SerializeComponentClustersWithFilter

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2004 · function

```
void UFastGeoContainer::SerializeComponentClustersWithFilter(FArchive & Ar,TFunctionRef<bool (const FFastGeoComponent &)> ShouldSerializeComponent)
```

AST · строки 2004–2014

```
2006 Перебор — for (auto& Cluster : ComponentClusters)
2008   Вызывает Cluster.SerializeWithComponentFilter(Ar, ShouldSerializeComponent)
2010 Перебор — for (auto& HLOD : HLODs)
2012   Вызывает HLOD.SerializeWithComponentFilter(Ar, ShouldSerializeComponent)
```

<a id="sym-243778"></a>

## UFastGeoContainer::ConditionalStripRenderOnlyComponentsAndAssets

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2018 · function

```
void UFastGeoContainer::ConditionalStripRenderOnlyComponentsAndAssets()
```

AST · строки 2018–2060

```
2020 Если (bHasStrippedRenderOnlyComponents)
2022   Завершает вызов без значения
2025 Записывает в bHasStrippedRenderOnlyComponents значение true
2027 Если (FApp::CanEverRender() || !FastGeo::Private::GStripRenderOnlyComponentsOnNonRenderingProcess)
2030   Вызывает NonRenderOnlyAssetMask.Empty()
2031   Завершает вызов без значения
2034 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::ConditionalStripRenderOnlyComponentsAndAssets)
2038 Вызывает check(NonRenderOnlyAssetMask.Num() == Assets.Num())
2039 Цикл — for (int32 i = 0; i < Assets.Num(); ++i)
2041   Если (!NonRenderOnlyAssetMask[i])
2043     Записывает в Assets[i] значение nullptr
2046 Вызывает NonRenderOnlyAssetMask.Empty()
2049 Вызывает MaterialAssetHardRefs.Empty()
2050 Вызывает MaterialAssetNaniteOverrideSoftRefs.Empty()
2053 Объявляет — int32 TotalStripped = 0;
2054 Вызывает ForEachComponentCluster([&TotalStripped](FFastGeoComponentCluster& ComponentCluster) { TotalStripped += ComponentCluster.StripRenderOnlyComponents(); })
2059 Вызывает UE_CLOGF(TotalStripped > 0, LogFastGeoStreaming, Verbose, "FastGeo: Stripped %d render-only components in '%ls'", TotalStripped, *GetName())
```

<a id="sym-243779"></a>

## UFastGeoContainer::ConditionalStripRenderOnlyComponentsAndAssets::__anone6aef25e1802

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2055 · function

```
UFastGeoContainer::ConditionalStripRenderOnlyComponentsAndAssets::__anone6aef25e1802(FFastGeoComponentCluster& ComponentCluster)
```

Лямбда AST · строки 2055–2057

```
2054 Захват лямбды — [&TotalStripped]
2056 Обновляет TotalStripped операцией += с ComponentCluster.StripRenderOnlyComponents()
```

<a id="sym-243780"></a>

## UFastGeoContainer::OnPrecachePSOsBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2063 · function

```
void UFastGeoContainer::OnPrecachePSOsBegin_GameThread()
```

AST · строки 2063–2079

```
2065 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
2066   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnPrecachePSOsBegin_GameThread)
2067   Вызывает check(FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
2068   Вызывает check(IsComponentPSOPrecachingEnabled())
2071   Вызывает InitializePrerequisites()
2077   Записывает в PendingCreate.PrecachePSOState.TotalNumProcessed значение -1
```

<a id="sym-243781"></a>

## UFastGeoContainer::OnPrecachePSOs_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2081 · function

```
void UFastGeoContainer::OnPrecachePSOs_Concurrent()
```

AST · строки 2081–2096

```
2083 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
2084   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnPrecachePSOs_Concurrent)
2085   Вызывает check(FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
2086   Вызывает check(IsComponentPSOPrecachingEnabled())
2088   Вызывает ForEachComponentCluster([](FFastGeoComponentCluster& ComponentCluster) { ComponentCluster.ForEachComponent<FFastGeoComponent>([](FFastGeoComponent& Component) { Component.PrecachePSOs_Concurrent(); }); })
```

<a id="sym-243782"></a>

## UFastGeoContainer::OnPrecachePSOs_Concurrent::__anone6aef25e1902

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2089 · function

```
UFastGeoContainer::OnPrecachePSOs_Concurrent::__anone6aef25e1902(FFastGeoComponentCluster& ComponentCluster)
```

Лямбда AST · строки 2089–2094

```
2088 Захват лямбды — []
2090 Вызывает ComponentCluster.ForEachComponent<FFastGeoComponent>([](FFastGeoComponent& Component) { Component.PrecachePSOs_Concurrent(); })
```

<a id="sym-243783"></a>

## UFastGeoContainer::OnPrecachePSOs_Concurrent::__anone6aef25e1902::__anone6aef25e1a02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2091 · function

```
UFastGeoContainer::OnPrecachePSOs_Concurrent::__anone6aef25e1902::__anone6aef25e1a02(FFastGeoComponent& Component)
```

Лямбда AST · строки 2091–2093

```
2090 Захват лямбды — []
2092 Вызывает Component.PrecachePSOs_Concurrent()
```

<a id="sym-243784"></a>

## UFastGeoContainer::OnPrecachePSOsEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2098 · function

```
void UFastGeoContainer::OnPrecachePSOsEnd_GameThread()
```

AST · строки 2098–2105

```
2100 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
2103   Вызывает PendingCreate.PrecachePSOState.Reset()
```

<a id="sym-243785"></a>

## UFastGeoContainer::PrecachePSOs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2107 · function

```
void UFastGeoContainer::PrecachePSOs()
```

AST · строки 2107–2121

```
2109 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
2111   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::PrecachePSOs_GameThread)
2112   Вызывает StartPrecachePSOWork()
2114   Если (HasAnyPendingRegistrationTasks())
2117     Объявляет — constexpr bool bWaitForCompletion = false;
2118     Вызывает TickRenderWork(bWaitForCompletion)
```

<a id="sym-243786"></a>

## UFastGeoContainer::ForEachMaterialAsset

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2123 · function

```
void UFastGeoContainer::ForEachMaterialAsset(TFunctionRef<void (UMaterialInterface *)> Func)
```

AST · строки 2123–2136

```
2127 Если (!bMaterialAssetsCached)
2129   Вызывает BuildMaterialAssets()
2132 Перебор — for (UMaterialInterface* Mat : CachedMaterialAssets)
2134   Вызывает Func(Mat)
```

<a id="sym-243787"></a>

## UFastGeoContainer::BuildMaterialAssets

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2138 · function

```
void UFastGeoContainer::BuildMaterialAssets()
```

AST · строки 2138–2157

```
2140 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::BuildMaterialAssets)
2142 Объявляет — TSet<UMaterialInterface*> UniqueSet;
2144 Вызывает ForEachComponentCluster([&UniqueSet](const FFastGeoComponentCluster& Cluster) { Cluster.ForEachComponent<FFastGeoComponent>([&UniqueSet](const FFastGeoComponent& Comp) { Comp.ForEachMaterial([&UniqueSet](UMaterialInterface* Mat, bool /*bIsNaniteOverride*/) { UniqueSet.Add(Mat); }); }); })
2155 Записывает в CachedMaterialAssets значение UniqueSet.Array()
2156 Записывает в bMaterialAssetsCached значение true
```

<a id="sym-243788"></a>

## UFastGeoContainer::BuildMaterialAssets::__anone6aef25e1b02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2145 · function

```
UFastGeoContainer::BuildMaterialAssets::__anone6aef25e1b02(const FFastGeoComponentCluster& Cluster)
```

Лямбда AST · строки 2145–2153

```
2144 Захват лямбды — [&UniqueSet]
2146 Вызывает Cluster.ForEachComponent<FFastGeoComponent>([&UniqueSet](const FFastGeoComponent& Comp) { Comp.ForEachMaterial([&UniqueSet](UMaterialInterface* Mat, bool /*bIsNaniteOverride*/) { UniqueSet.Add(Mat); }); })
```

<a id="sym-243789"></a>

## UFastGeoContainer::BuildMaterialAssets::__anone6aef25e1b02::__anone6aef25e1c02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2147 · function

```
UFastGeoContainer::BuildMaterialAssets::__anone6aef25e1b02::__anone6aef25e1c02(const FFastGeoComponent& Comp)
```

Лямбда AST · строки 2147–2152

```
2146 Захват лямбды — [&UniqueSet]
2148 Вызывает Comp.ForEachMaterial([&UniqueSet](UMaterialInterface* Mat, bool /*bIsNaniteOverride*/) { UniqueSet.Add(Mat); })
```

<a id="sym-243790"></a>

## UFastGeoContainer::BuildMaterialAssets::__anone6aef25e1b02::__anone6aef25e1c02::__anone6aef25e1d02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2149 · function

```
UFastGeoContainer::BuildMaterialAssets::__anone6aef25e1b02::__anone6aef25e1c02::__anone6aef25e1d02(UMaterialInterface* Mat, bool )
```

Лямбда AST · строки 2149–2151

```
2148 Захват лямбды — [&UniqueSet]
2150 Вызывает UniqueSet.Add(Mat)
```

<a id="sym-243791"></a>

## UFastGeoContainer::CacheMaterialAssets

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2160 · function

```
void UFastGeoContainer::CacheMaterialAssets()
```

AST · строки 2160–2177

```
2162 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::CacheMaterialAssets)
2164 Записывает в CachedMaterialAssets значение MaterialAssetHardRefs
2165 Вызывает CachedMaterialAssets.Reserve(CachedMaterialAssets.Num() + MaterialAssetNaniteOverrideSoftRefs.Num())
2168 Перебор — for (const TSoftObjectPtr<UMaterialInterface>& SoftRef : MaterialAssetNaniteOverrideSoftRefs)
2170   Если (UMaterialInterface* Mat = SoftRef.Get())
2172     Вызывает CachedMaterialAssets.Add(Mat)
2176 Записывает в bMaterialAssetsCached значение true
```

<a id="sym-243792"></a>

## FFastGeoAsyncContext::Initialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2185 · function

```
void FFastGeoAsyncContext::Initialize(UFastGeoContainer & Container)
```

AST · строки 2185–2203

```
2187 Если (bInitialized)
2189   Завершает вызов без значения
2192 Вызывает check(IsInGameThread())
2194 Записывает в World значение Container.GetWorld()
2195 Вызывает check(World)
2196 Записывает в Scene значение World->Scene
2197 Вызывает check(Scene)
2198 Записывает в PhysicsScene значение World->GetPhysicsScene()
2199 Вызывает check(PhysicsScene)
2200 Записывает в WorldSubsystem значение World->GetSubsystemChecked<UFastGeoWorldSubsystem>()
2201 Записывает в TimeSeconds значение World->GetTimeSeconds()
2202 Записывает в bInitialized значение true
```

<a id="sym-243793"></a>

## FFastGeoMaterialPostLoadInit::Initialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2216 · function

```
void FFastGeoMaterialPostLoadInit::Initialize(UFastGeoContainer & Container)
```

AST · строки 2216–2235

```
2218 Если (bInitialized)
2220   Завершает вызов без значения
2223 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoMaterialPostLoadInit::Initialize)
2224 Вызывает check(IsInGameThread())
2226 Вызывает Container.ForEachMaterialAsset([](UMaterialInterface* Mat) { if (Mat->HasAnyFlags(RF_NeedPostLoad)) { Mat->ConditionalPostLoad(); } })
2234 Записывает в bInitialized значение true
```

<a id="sym-243794"></a>

## FFastGeoMaterialPostLoadInit::Initialize::__anone6aef25e1e02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2227 · function

```
FFastGeoMaterialPostLoadInit::Initialize::__anone6aef25e1e02(UMaterialInterface* Mat)
```

Лямбда AST · строки 2227–2232

```
2226 Захват лямбды — []
2228 Если (Mat->HasAnyFlags(RF_NeedPostLoad))
2230   Вызывает Mat->ConditionalPostLoad()
```

<a id="sym-243795"></a>

## FFastGeoMaterialRelevanceInit::Initialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2244 · function

```
void FFastGeoMaterialRelevanceInit::Initialize(UFastGeoContainer & Container)
```

AST · строки 2244–2278

```
2246 Ветка препроцессора — #if !WITH_EDITOR
2247   Если (bInitialized || !FFastGeoStreamingModule::IsAsyncRenderWorkAllowed())
2249     Завершает вызов без значения
2252   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoMaterialRelevanceInit::Initialize)
2253   Вызывает check(IsInGameThread())
2255   Объявляет — const EShaderPlatform Platform = Container.GetWorld()->Scene->GetShaderPlatform();
2257   Вызывает Container.ForEachMaterialAsset([Platform](UMaterialInterface* Mat) { Mat->WarmRelevanceCache(Platform); })
2263   Если (UMaterialInterface* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface))
2265     Вызывает DefaultMaterial->WarmRelevanceCache(Platform)
2268   Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
2270     Если (UMaterialInterface* PSOFallbackMaterial = UPSOPrecacheSettingsManager::GetFallbackMaterial())
2272       Вызывает PSOFallbackMaterial->WarmRelevanceCache(Platform)
2276   Записывает в bInitialized значение true
```

<a id="sym-243796"></a>

## FFastGeoMaterialRelevanceInit::Initialize::__anone6aef25e1f02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2258 · function

```
FFastGeoMaterialRelevanceInit::Initialize::__anone6aef25e1f02(UMaterialInterface* Mat)
```

Лямбда AST · строки 2258–2260

```
2257 Захват лямбды — [Platform]
2259 Вызывает Mat->WarmRelevanceCache(Platform)
```

<a id="sym-243797"></a>

## UFastGeoContainer::InitializePrerequisites

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2280 · function

```
void UFastGeoContainer::InitializePrerequisites()
```

AST · строки 2280–2287

```
2282 Вызывает check(IsInGameThread())
2284 Вызывает AsyncContext.Initialize(*this)
2285 Вызывает MaterialPostLoadInit.Initialize(*this)
2286 Вызывает MaterialRelevanceInit.Initialize(*this)
```

<a id="sym-243798"></a>

## UFastGeoContainer::InitializeDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2289 · function

```
void UFastGeoContainer::InitializeDynamicProperties(bool bInitForPlay)
```

AST · строки 2289–2322

```
2291 Вызывает ForEachComponentCluster([this](FFastGeoComponentCluster& ComponentCluster) { ComponentCluster.SetOwnerContainer(this); ComponentCluster.InitializeDynamicProperties(); })
2297 Если (bInitForPlay)
2299   Вызывает PrimitiveComponents.Reset()
2300   Вызывает StaticMeshComponents.Reset()
2301   Вызывает CollisionComponents.Reset()
2302   Вызывает ForEachComponentCluster([this](FFastGeoComponentCluster& ComponentCluster) { ComponentCluster.ForEachComponent([this](FFastGeoComponent& Component) { if (Component.IsCollisionEnabled()) { CollisionComponents.Add(&Component); } if (FFastGeoPrimitiveComponent* PrimitiveComponent = Component.CastTo<FFastGeoPrimitiveComponent>()) { PrimitiveComponents.Add(PrimitiveComponent); } if (FFastGeoStaticMeshComponent* StaticMeshComponent = Component.CastTo<FFastGeoStaticMeshComponent>()) { StaticMeshComponents.Add(StaticMeshComponent); } }); })
```

<a id="sym-243799"></a>

## UFastGeoContainer::InitializeDynamicProperties::__anone6aef25e2002

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2292 · function

```
UFastGeoContainer::InitializeDynamicProperties::__anone6aef25e2002(FFastGeoComponentCluster& ComponentCluster)
```

Лямбда AST · строки 2292–2295

```
2291 Захват лямбды — [this]
2293 Вызывает ComponentCluster.SetOwnerContainer(this)
2294 Вызывает ComponentCluster.InitializeDynamicProperties()
```

<a id="sym-243800"></a>

## UFastGeoContainer::InitializeDynamicProperties::__anone6aef25e2102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2303 · function

```
UFastGeoContainer::InitializeDynamicProperties::__anone6aef25e2102(FFastGeoComponentCluster& ComponentCluster)
```

Лямбда AST · строки 2303–2320

```
2302 Захват лямбды — [this]
2304 Вызывает ComponentCluster.ForEachComponent([this](FFastGeoComponent& Component) { if (Component.IsCollisionEnabled()) { CollisionComponents.Add(&Component); } if (FFastGeoPrimitiveComponent* PrimitiveComponent = Component.CastTo<FFastGeoPrimitiveComponent>()) { PrimitiveComponents.Add(PrimitiveComponent); } if (FFastGeoStaticMeshComponent* StaticMeshComponent = Component.CastTo<FFastGeoStaticMeshComponent>()) { StaticMeshComponents.Add(StaticMeshComponent); } })
```

<a id="sym-243801"></a>

## UFastGeoContainer::InitializeDynamicProperties::__anone6aef25e2102::__anone6aef25e2202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2305 · function

```
UFastGeoContainer::InitializeDynamicProperties::__anone6aef25e2102::__anone6aef25e2202(FFastGeoComponent& Component)
```

Лямбда AST · строки 2305–2319

```
2304 Захват лямбды — [this]
2306 Если (Component.IsCollisionEnabled())
2308   Вызывает CollisionComponents.Add(&Component)
2311 Если (FFastGeoPrimitiveComponent* PrimitiveComponent = Component.CastTo<FFastGeoPrimitiveComponent>())
2313   Вызывает PrimitiveComponents.Add(PrimitiveComponent)
2315 Если (FFastGeoStaticMeshComponent* StaticMeshComponent = Component.CastTo<FFastGeoStaticMeshComponent>())
2317   Вызывает StaticMeshComponents.Add(StaticMeshComponent)
```

<a id="sym-243802"></a>

## UFastGeoContainer::OnCreatePhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2324 · function

```
void UFastGeoContainer::OnCreatePhysicsStateBegin_GameThread()
```

AST · строки 2324–2341

```
2326 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnCreatePhysicsStateBegin_GameThread)
2328 Если (!CollisionComponents.IsEmpty())
2330   Вызывает check(FPhysScene::SupportsAsyncPhysicsStateCreation())
2332   Записывает в PendingCreate.PhysicsState.ComponentsToProcess значение &CollisionComponents
2333   Вызывает check(PendingCreate.PhysicsState.TotalNumProcessed == 0)
2335   Объявляет — UWorld* World = GetWorld();
2336   Вызывает check(World)
2337   Объявляет — FPhysScene* PhysScene = GetPhysicsScene();
2338   Вызывает check(PhysScene)
2339   Вызывает PhysScene->PushAsyncCreatePhysicsStateJob(this)
```

<a id="sym-243803"></a>

## UFastGeoContainer::OnDestroyPhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2343 · function

```
void UFastGeoContainer::OnDestroyPhysicsStateBegin_GameThread()
```

AST · строки 2343–2360

```
2345 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnDestroyPhysicsStateBegin_GameThread)
2347 Если (!CollisionComponents.IsEmpty())
2349   Вызывает check(FPhysScene::SupportsAsyncPhysicsStateDestruction())
2351   Записывает в PendingDestroy.PhysicsState.ComponentsToProcess значение &CollisionComponents
2352   Вызывает check(PendingDestroy.PhysicsState.TotalNumProcessed == 0)
2354   Объявляет — UWorld* World = GetWorld();
2355   Вызывает check(World)
2356   Объявляет — FPhysScene* PhysScene = GetPhysicsScene();
2357   Вызывает check(PhysScene)
2358   Вызывает verify(PhysScene->PushAsyncDestroyPhysicsStateJob(this))
```

<a id="sym-243804"></a>

## UFastGeoContainer::AllowsAsyncPhysicsStateCreation

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2362 · function

```
bool UFastGeoContainer::AllowsAsyncPhysicsStateCreation() const
```

AST · строки 2362–2366

```
2364 Вызывает check(FPhysScene::SupportsAsyncPhysicsStateCreation())
2365 Возвращает true
```

<a id="sym-243805"></a>

## UFastGeoContainer::AllowsAsyncPhysicsStateDestruction

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2368 · function

```
bool UFastGeoContainer::AllowsAsyncPhysicsStateDestruction() const
```

AST · строки 2368–2372

```
2370 Вызывает check(FPhysScene::SupportsAsyncPhysicsStateDestruction())
2371 Возвращает true
```

<a id="sym-243806"></a>

## UFastGeoContainer::IsAsyncPhysicsStateCreated

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2374 · function

```
bool UFastGeoContainer::IsAsyncPhysicsStateCreated() const
```

Результат определяет оператор == для левого операнда PhysicsState и правого операнда EPhysicsState::Created.

AST · строки 2374–2377

```
2376 Возвращает PhysicsState == EPhysicsState::Created
```

<a id="sym-243807"></a>

## UFastGeoContainer::GetAsyncPhysicsStateObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2379 · function

```
UObject * UFastGeoContainer::GetAsyncPhysicsStateObject() const
```

AST · строки 2379–2382

```
2381 Возвращает const_cast<UFastGeoContainer*>(this)
```

<a id="sym-243808"></a>

## UFastGeoContainer::OnAsyncCreatePhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2384 · function

```
void UFastGeoContainer::OnAsyncCreatePhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

AST · строки 2384–2399

```
2386 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnAsyncCreatePhysicsStateBegin_GameThread)
2387 Вызывает check(PhysicsState == EPhysicsState::None)
2388 Вызывает check(PendingCreate.PhysicsState.ComponentsToProcess)
2389 Вызывает check(PendingCreate.PhysicsState.ComponentsToProcess->Num())
2390 Записывает в PhysicsState значение EPhysicsState::Creating
2393 Объявляет — bool bSingleThreaded = !FApp::ShouldUseThreadingForPerformance();
2394 Вызывает ParallelFor(CollisionComponents.Num(), [&](int32 Index) { FTaskTagScope Scope(ETaskTag::EParallelGameThread); CollisionComponents[Index]->OnAsyncCreatePhysicsStateBegin_GameThread(); }, bSingleThreaded)
```

<a id="sym-243809"></a>

## UFastGeoContainer::OnAsyncCreatePhysicsStateBegin_GameThread::__anone6aef25e2302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2395 · function

```
UFastGeoContainer::OnAsyncCreatePhysicsStateBegin_GameThread::__anone6aef25e2302(int32 Index)
```

Лямбда AST · строки 2395–2398

```
2394 Захват лямбды — [&]
2396 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelGameThread);
2397 Вызывает CollisionComponents[Index]->OnAsyncCreatePhysicsStateBegin_GameThread()
```

<a id="sym-243810"></a>

## UFastGeoContainer::OnAsyncCreatePhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2401 · function

```
bool UFastGeoContainer::OnAsyncCreatePhysicsState(const UE::FTimeout & Timeout)
```

AST · строки 2401–2418

```
2403 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnAsyncCreatePhysicsState)
2404 Вызывает check((PhysicsState == EPhysicsState::Creating) && !PendingCreate.PhysicsState.IsCompleted())
2406 Цикл — for (int Index = PendingCreate.PhysicsState.TotalNumProcessed; Index < PendingCreate.PhysicsState.ComponentsToProcess->Num(); ++Index)
2408   Объявляет — FFastGeoComponent* Component = (*PendingCreate.PhysicsState.ComponentsToProcess)[Index];
2409   Вызывает Component->OnAsyncCreatePhysicsState()
2410   Операция — ++PendingCreate.PhysicsState.TotalNumProcessed
2411   Если (!PendingCreate.PhysicsState.IsCompleted() && Timeout.IsExpired())
2413     Возвращает false
2417 Возвращает true
```

<a id="sym-243811"></a>

## UFastGeoContainer::OnAsyncCreatePhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2420 · function

```
void UFastGeoContainer::OnAsyncCreatePhysicsStateEnd_GameThread()
```

AST · строки 2420–2437

```
2422 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnAsyncCreatePhysicsStateEnd_GameThread)
2423 Вызывает check(PendingCreate.PhysicsState.ComponentsToProcess && PendingCreate.PhysicsState.IsCompleted())
2424 Вызывает PendingCreate.PhysicsState.Reset()
2425 Вызывает check(PhysicsState == EPhysicsState::Creating)
2426 Записывает в PhysicsState значение EPhysicsState::Created
2428 Перебор — for (FFastGeoComponent* Component : CollisionComponents)
2430   Вызывает Component->OnAsyncCreatePhysicsStateEnd_GameThread()
2433 Вызывает RegisterBodyInstances()
2436 Вызывает TryCompleteRegistration()
```

<a id="sym-243812"></a>

## UFastGeoContainer::OnAsyncDestroyPhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2439 · function

```
void UFastGeoContainer::OnAsyncDestroyPhysicsStateBegin_GameThread(TSet<UObject * > & OutRootedObjects)
```

AST · строки 2439–2453

```
2441 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnAsyncDestroyPhysicsStateBegin_GameThread)
2442 Вызывает check(PhysicsState == EPhysicsState::Created)
2443 Вызывает check(PendingDestroy.PhysicsState.ComponentsToProcess)
2444 Вызывает check(PendingDestroy.PhysicsState.ComponentsToProcess->Num())
2445 Записывает в PhysicsState значение EPhysicsState::Destroying
2447 Перебор — for (FFastGeoComponent* Component : CollisionComponents)
2449   Вызывает Component->OnAsyncDestroyPhysicsStateBegin_GameThread()
2452 Вызывает UnregisterBodyInstances()
```

<a id="sym-243813"></a>

## UFastGeoContainer::OnAsyncDestroyPhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2455 · function

```
bool UFastGeoContainer::OnAsyncDestroyPhysicsState(const UE::FTimeout & Timeout)
```

AST · строки 2455–2470

```
2457 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnAsyncDestroyPhysicsState)
2459 Цикл — for (int Index = PendingDestroy.PhysicsState.TotalNumProcessed; Index < PendingDestroy.PhysicsState.ComponentsToProcess->Num(); ++Index)
2461   Объявляет — FFastGeoComponent* Component = (*PendingDestroy.PhysicsState.ComponentsToProcess)[Index];
2462   Вызывает Component->OnAsyncDestroyPhysicsState()
2463   Операция — ++PendingDestroy.PhysicsState.TotalNumProcessed
2464   Если (!PendingDestroy.PhysicsState.IsCompleted() && Timeout.IsExpired())
2466     Возвращает false
2469 Возвращает true
```

<a id="sym-243814"></a>

## UFastGeoContainer::OnAsyncDestroyPhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2472 · function

```
void UFastGeoContainer::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

AST · строки 2472–2487

```
2474 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoContainer::OnAsyncDestroyPhysicsStateEnd_GameThread)
2475 Вызывает check(PendingDestroy.PhysicsState.ComponentsToProcess && PendingDestroy.PhysicsState.IsCompleted())
2476 Вызывает PendingDestroy.PhysicsState.Reset()
2477 Вызывает check(PhysicsState == EPhysicsState::Destroying)
2478 Записывает в PhysicsState значение EPhysicsState::None
2480 Перебор — for (FFastGeoComponent* Component : CollisionComponents)
2482   Вызывает Component->OnAsyncDestroyPhysicsStateEnd_GameThread()
2486 Вызывает TryCompleteUnregistration()
```

<a id="sym-243815"></a>

## UFastGeoContainer::CollectBodySetupsWithPhysicsMeshesToCreate

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2489 · function

```
void UFastGeoContainer::CollectBodySetupsWithPhysicsMeshesToCreate(TSet<UBodySetup * > & OutBodySetups) const
```

AST · строки 2489–2498

```
2491 Перебор — for (FFastGeoComponent* Component : CollisionComponents)
2493   Если (UBodySetup* BodySetup = const_cast<FFastGeoComponent*>(Component)->GetBodySetup(); BodySetup && !BodySetup->bCreatedPhysicsMeshes)
2495     Вызывает OutBodySetups.Add(BodySetup)
```

<a id="sym-243816"></a>

## UFastGeoContainer::ResolvePhysicsBodyInstanceOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2500 · function

```
IPhysicsBodyInstanceOwner * UFastGeoContainer::ResolvePhysicsBodyInstanceOwner(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

AST · строки 2500–2509

```
2502 Если (PhysicsObject)
2504   Объявляет — FLockedReadPhysicsObjectExternalInterface PhysicsObjectInterface = FPhysicsObjectExternalInterface::LockRead(PhysicsObject);
2505   Объявляет — FChaosUserDefinedEntity* UserDefinedEntity = PhysicsObjectInterface->GetUserDefinedEntity(PhysicsObject);
2506   Возвращает FFastGeoPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwner(UserDefinedEntity)
2508 Возвращает nullptr
```

<a id="sym-243817"></a>

## UFastGeoContainer::IsUsingSurrogateComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2511 · function

```
bool UFastGeoContainer::IsUsingSurrogateComponents() const
```

AST · строки 2511–2514

```
2513 Возвращает IsValid(SurrogateActor) && UFastGeoWorldSubsystem::ShouldAllowSurrogateComponents()
```

<a id="sym-243818"></a>

## UFastGeoContainer::GetSurrogateActor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2525 · function

```
AFastGeoSurrogateActor * UFastGeoContainer::GetSurrogateActor() const
```

AST · строки 2525–2528

```
2527 Возвращает SurrogateActor
```

<a id="sym-243819"></a>

## UFastGeoContainer::RegisterBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2530 · function

```
void UFastGeoContainer::RegisterBodyInstances()
```

AST · строки 2530–2552

```
2532 Если (IsUsingSurrogateComponents())
2534   Объявляет — TMap<UFastGeoSurrogateComponent*, TArray<FBodyInstance*>> SurrogateBatches;
2535   Перебор — for (FFastGeoComponent* Component : CollisionComponents)
2537     Если (FFastGeoPrimitiveComponent* PrimComp = Component->CastTo<FFastGeoPrimitiveComponent>())
2539       Если (UFastGeoSurrogateComponent* SurrogateComp = SurrogateActor->GetSurrogateComponent(PrimComp->SurrogateComponentDescriptorIndex))
2541         Объявляет — TArray<FBodyInstance*>& Batch = SurrogateBatches.FindOrAdd(SurrogateComp);
2542         Вызывает PrimComp->GetBodyInstances(Batch)
2546   Перебор — for (TPair<UFastGeoSurrogateComponent*, TArray<FBodyInstance*>>& Pair : SurrogateBatches)
2548     Объявляет — UFastGeoSurrogateComponent* SurrogateComponent = Pair.Key;
2549     Вызывает SurrogateComponent->RegisterBodyInstances(Pair.Value)
```

<a id="sym-243820"></a>

## UFastGeoContainer::UnregisterBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2554 · function

```
void UFastGeoContainer::UnregisterBodyInstances()
```

AST · строки 2554–2563

```
2556 Если (IsUsingSurrogateComponents())
2558   Вызывает SurrogateActor->ForEachComponent<UFastGeoSurrogateComponent>(false, [](UFastGeoSurrogateComponent* SurrogateComponent) { SurrogateComponent->UnregisterBodyInstances(); })
```

<a id="sym-243821"></a>

## UFastGeoContainer::UnregisterBodyInstances::__anone6aef25e2402

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoContainer.cpp, строка 2559 · function

```
UFastGeoContainer::UnregisterBodyInstances::__anone6aef25e2402(UFastGeoSurrogateComponent* SurrogateComponent)
```

Лямбда AST · строки 2559–2561

```
2558 Захват лямбды — []
2560 Вызывает SurrogateComponent->UnregisterBodyInstances()
```

<a id="sym-243822"></a>

## FFastGeoDecalComponent::FFastGeoDecalComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 18 · function

```
FFastGeoDecalComponent::FFastGeoDecalComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 18–24

```
19 Инициализирует — : Super(InComponentIndex, InType) , DecalSize(FVector::ZeroVector) , bIsVisible(true) , SceneProxy(nullptr)
23 Пустое тело функции.
```

<a id="sym-243823"></a>

## FFastGeoDecalComponent::FFastGeoDecalComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 26 · function

```
FFastGeoDecalComponent::FFastGeoDecalComponent(const FFastGeoDecalComponent & Other)
```

AST · строки 26–35

```
27 Инициализирует — : Super(Other) , DecalSize(Other.DecalSize) , SceneProxyDesc(Other.SceneProxyDesc) , bIsVisible(Other.bIsVisible) , bDestroyOwnerAfterFade(Other.bDestroyOwnerAfterFade) , bFadeCompleted(false) , SceneProxy(nullptr)
34 Пустое тело функции.
```

<a id="sym-243824"></a>

## FFastGeoDecalComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 38 · function

```
void FFastGeoDecalComponent::InitializeFromComponent(UActorComponent * Component)
```

AST · строки 38–48

```
40 Вызывает Super::InitializeFromComponent(Component)
42 Объявляет — UDecalComponent* DecalComponent = CastChecked<UDecalComponent>(Component);
43 Записывает в SceneProxyDesc значение FDeferredDecalSceneProxyDesc(DecalComponent)
44 Записывает в DecalSize значение DecalComponent->DecalSize
45 Записывает в bIsVisible значение SceneProxyDesc.bDrawInGame
46 Записывает в bDestroyOwnerAfterFade значение DecalComponent->bDestroyOwnerAfterFade
47 Вызывает check(SceneProxyDesc.Bounds == CalcBounds())
```

<a id="sym-243825"></a>

## FFastGeoDecalComponent::ForEachMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 51 · function

```
void FFastGeoDecalComponent::ForEachMaterial(TFunctionRef<void (UMaterialInterface *,bool bIsNaniteOverride)> Func) const
```

AST · строки 51–57

```
53 Если (SceneProxyDesc.DecalMaterial)
55   Вызывает Func(SceneProxyDesc.DecalMaterial, false)
```

<a id="sym-243826"></a>

## FFastGeoDecalComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 59 · function

```
void FFastGeoDecalComponent::Serialize(FArchive & Ar)
```

AST · строки 59–82

```
61 Вызывает Super::Serialize(Ar)
63 Операция — Ar << DecalSize
64 Вызывает FArchive_Serialize_BitfieldBool(Ar, bIsVisible)
65 Вызывает FArchive_Serialize_BitfieldBool(Ar, bDestroyOwnerAfterFade)
68 Операция — Ar << SceneProxyDesc.DecalMaterial
69 Операция — Ar << SceneProxyDesc.TransformWithDecalScale
70 Операция — Ar << SceneProxyDesc.Bounds
71 Операция — Ar << SceneProxyDesc.DecalColor
72 Операция — Ar << SceneProxyDesc.InitializationWorldTimeSeconds
73 Операция — Ar << SceneProxyDesc.FadeScreenSize
74 Операция — Ar << SceneProxyDesc.FadeDuration
75 Операция — Ar << SceneProxyDesc.FadeStartDelay
76 Операция — Ar << SceneProxyDesc.FadeInDuration
77 Операция — Ar << SceneProxyDesc.FadeInStartDelay
78 Операция — Ar << SceneProxyDesc.SortOrder
79 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bDrawInGame)
80 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bDrawInEditor)
81 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bShouldFade)
```

<a id="sym-243827"></a>

## FFastGeoDecalComponent::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 84 · function

```
void FFastGeoDecalComponent::ApplyWorldTransform(const FTransform & InTransform)
```

AST · строки 84–90

```
86 Вызывает Super::ApplyWorldTransform(InTransform)
88 Записывает в SceneProxyDesc.Bounds значение CalcBounds()
89 Записывает в SceneProxyDesc.TransformWithDecalScale значение GetTransformIncludingDecalSize()
```

<a id="sym-243828"></a>

## FFastGeoDecalComponent::UpdateVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 92 · function

```
void FFastGeoDecalComponent::UpdateVisibility()
```

AST · строки 92–96

```
94 Вызывает UpdateVisibilityInternal()
95 Вызывает MarkRenderStateDirty(true)
```

<a id="sym-243829"></a>

## FFastGeoDecalComponent::UpdateVisibilityInternal

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 98 · function

```
void FFastGeoDecalComponent::UpdateVisibilityInternal()
```

AST · строки 98–104

```
100 Записывает в SceneProxyDesc.bDrawInGame значение bIsVisible && GetOwnerComponentCluster()->IsVisible()
101 Ветка препроцессора — #if !UE_BUILD_SHIPPING
102   Записывает в SceneProxyDesc.bDrawInGame значение SceneProxyDesc.bDrawInGame && UFastGeoWorldSubsystem::IsFastGeoVisible()
```

<a id="sym-243830"></a>

## FFastGeoDecalComponent::ShouldComponentAddToRenderScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 106 · function

```
bool FFastGeoDecalComponent::ShouldComponentAddToRenderScene() const
```

AST · строки 106–109

```
108 Возвращает Super::ShouldComponentAddToRenderScene() && SceneProxyDesc.bDrawInGame && !bFadeCompleted
```

<a id="sym-243831"></a>

## FFastGeoDecalComponent::CreateRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 111 · function

```
void FFastGeoDecalComponent::CreateRenderState(FRegisterComponentContext * Context)
```

AST · строки 111–173

```
113 Если (!ShouldComponentAddToRenderScene())
115   Записывает в ProxyState значение EProxyCreationState::None
116   Завершает вызов без значения
119 Объявляет — FWriteScopeLock WriteLock(*Lock.Get());
120 Вызывает check(ProxyState == EProxyCreationState::None || ProxyState == EProxyCreationState::Delayed)
121 Вызывает check(!SceneProxy)
122 Записывает в ProxyState значение EProxyCreationState::Creating
123 Записывает в bRenderStateDirty значение false
125 Объявляет — FSceneInterface* Scene = GetScene();
126 Вызывает check(Scene)
128 Объявляет — ESceneProxyCreationError Error;
129 Записывает в SceneProxy значение CreateSceneProxy(Error)
130 Если (SceneProxy)
132   Объявляет — const float SpawnTime = GetWorldTimeSeconds();
133   Объявляет — TArray<FDeferredDecalUpdateParams> DecalsToAdd;
134   Вызывает DecalsToAdd.Add( { .Transform = SceneProxy->ComponentTrans, .DecalProxy = SceneProxy, .Bounds = SceneProxy->GetBounds(), .AbsSpawnTime = SpawnTime, .FadeDuration = SceneProxyDesc.FadeDuration, .FadeStartDelay = SceneProxyDesc.FadeStartDelay, .FadeInDuration = SceneProxyDesc.FadeInDuration, .FadeInStartDelay = SceneProxyDesc.FadeInStartDelay, .FadeScreenSize = SceneProxyDesc.FadeScreenSize, .SortOrder = SceneProxyDesc.SortOrder, .DecalColor = SceneProxyDesc.DecalColor, .OperationType = FDeferredDecalUpdateParams::EOperationType::AddToSceneAndUpdate, })
149   Вызывает Scene->BatchUpdateDecals(MoveTemp(DecalsToAdd))
151   Записывает в ProxyState значение EProxyCreationState::Created
153   Объявляет — const float LifeSpan = SceneProxyDesc.FadeStartDelay + SceneProxyDesc.FadeDuration;
154   Если (LifeSpan > 0)
156     Вызывает AsyncTask(ENamedThreads::GameThread, [Component = FFastGeoRegisteredComponent(this), LifeSpan]() { if (FFastGeoDecalComponent* DecalComponent = Component.TryGetRegistered<FFastGeoDecalComponent>()) { DecalComponent->SetLifeSpan(LifeSpan); } })
165 Иначе
165   Если (Error == ESceneProxyCreationError::WaitingPSOs)
167     Записывает в ProxyState значение EProxyCreationState::Delayed
169   Иначе
171     Записывает в ProxyState значение EProxyCreationState::None
```

<a id="sym-243832"></a>

## FFastGeoDecalComponent::CreateRenderState::__anonb2d38c670102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 157 · function

```
FFastGeoDecalComponent::CreateRenderState::__anonb2d38c670102()
```

Лямбда AST · строки 157–162

```
156 Захват лямбды — [Component = FFastGeoRegisteredComponent(this), LifeSpan]
158 Если (FFastGeoDecalComponent* DecalComponent = Component.TryGetRegistered<FFastGeoDecalComponent>())
160   Вызывает DecalComponent->SetLifeSpan(LifeSpan)
```

<a id="sym-243833"></a>

## FFastGeoDecalComponent::CreateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 175 · function

```
FDeferredDecalProxy * FFastGeoDecalComponent::CreateSceneProxy(ESceneProxyCreationError & OutError)
```

AST · строки 175–193

```
177 Вызывает check(!SceneProxy)
179 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
181   Объявляет — const bool bForceCreate = GetOwnerContainer()->GetWorldSubsystem()->IsWaitingForCompletion();
182   Если (PSOPrecacheComponentData.IsPSOPrecaching() && GetPSOPrecacheProxyCreationStrategy() != EPSOPrecacheProxyCreationStrategy::AlwaysCreate && !bForceCreate)
184     Записывает в OutError значение ESceneProxyCreationError::WaitingPSOs
185     Возвращает nullptr
189 Записывает в OutError значение ESceneProxyCreationError::None
190 Вызывает InitializeSceneProxyDescDynamicProperties()
191 Записывает в SceneProxy значение new FDeferredDecalProxy(SceneProxyDesc)
192 Возвращает SceneProxy
```

<a id="sym-243834"></a>

## FFastGeoDecalComponent::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 195 · function

```
void FFastGeoDecalComponent::InitializeSceneProxyDescDynamicProperties()
```

Передаёт управление UpdateVisibilityInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает UpdateVisibilityInternal()
```

<a id="sym-243835"></a>

## FFastGeoDecalComponent::DestroyRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 200 · function

```
void FFastGeoDecalComponent::DestroyRenderState(FFastGeoDestroyRenderStateContext * Context)
```

AST · строки 200–220

```
202 Объявляет — FWriteScopeLock WriteLock(*Lock.Get());
203 Если (SceneProxy)
205   Объявляет — FSceneInterface* Scene = GetScene();
206   Вызывает check(Scene)
207   Вызывает check(ProxyState == EProxyCreationState::Created)
209   Вызывает FFastGeoDestroyRenderStateContext::DestroyProxy(Context, SceneProxy, Scene)
211   Записывает в SceneProxy значение nullptr
212   Записывает в ProxyState значение EProxyCreationState::None
213   Записывает в bRenderStateDirty значение false
215 Иначе
217   Вызывает check(ProxyState == EProxyCreationState::None || ProxyState == EProxyCreationState::Delayed)
218   Записывает в ProxyState значение EProxyCreationState::None
```

<a id="sym-243836"></a>

## FFastGeoDecalComponent::CalcBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 222 · function

```
FBoxSphereBounds FFastGeoDecalComponent::CalcBounds() const
```

AST · строки 222–225

```
224 Возвращает FBoxSphereBounds(FVector(0, 0, 0), DecalSize, DecalSize.Size()).TransformBy(WorldTransform)
```

<a id="sym-243837"></a>

## FFastGeoDecalComponent::GetTransformIncludingDecalSize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 227 · function

```
FTransform FFastGeoDecalComponent::GetTransformIncludingDecalSize() const
```

AST · строки 227–232

```
229 Объявляет — FTransform Ret = WorldTransform;
230 Вызывает Ret.SetScale3D(Ret.GetScale3D() * DecalSize)
231 Возвращает Ret
```

<a id="sym-243838"></a>

## FFastGeoDecalComponent::SetLifeSpan

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 234 · function

```
void FFastGeoDecalComponent::SetLifeSpan(const float InLifeSpan)
```

AST · строки 234–256

```
236 Вызывает check(IsInGameThread())
237 Если (TimerHandle_DestroyDecalComponent.IsValid())
239   Вызывает GetWorld()->GetTimerManager().ClearTimer(TimerHandle_DestroyDecalComponent)
241 Если (InLifeSpan > 0.f)
243   Объявляет — FFastGeoRegisteredComponent Component(this);
244   Вызывает GetWorld()->GetTimerManager().SetTimer(TimerHandle_DestroyDecalComponent, FTimerDelegate::CreateLambda([Component]() { if (FFastGeoDecalComponent* DecalComponent = Component.TryGetRegistered<FFastGeoDecalComponent>()) { if (DecalComponent->bDestroyOwnerAfterFade) { DecalComponent->bFadeCompleted = true; } DecalComponent->DestroyRenderState(nullptr); } }), InLifeSpan, false)
```

<a id="sym-243839"></a>

## FFastGeoDecalComponent::SetLifeSpan::__anonb2d38c670202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 245 · function

```
FFastGeoDecalComponent::SetLifeSpan::__anonb2d38c670202()
```

Лямбда AST · строки 245–254

```
244 Захват лямбды — [Component]
246 Если (FFastGeoDecalComponent* DecalComponent = Component.TryGetRegistered<FFastGeoDecalComponent>())
248   Если (DecalComponent->bDestroyOwnerAfterFade)
250     Записывает в DecalComponent->bFadeCompleted значение true
252   Вызывает DecalComponent->DestroyRenderState(nullptr)
```

<a id="sym-243840"></a>

## FFastGeoDecalComponent::ShouldPrecachePSOs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 259 · function

```
bool FFastGeoDecalComponent::ShouldPrecachePSOs() const
```

AST · строки 259–262

```
261 Возвращает Super::ShouldPrecachePSOs() && SceneProxyDesc.DecalMaterial && !SceneProxyDesc.DecalMaterial->HasAnyFlags(RF_NeedPostLoad)
```

<a id="sym-243841"></a>

## FFastGeoDecalComponent::PrecachePSOs_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 264 · function

```
void FFastGeoDecalComponent::PrecachePSOs_Concurrent()
```

AST · строки 264–295

```
266 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoDecalComponent::PrecachePSOs_Concurrent)
267 Если (!ShouldPrecachePSOs())
269   Завершает вызов без значения
272 Объявляет — FPSOPrecacheParams PSOPrecacheParams;
273 Объявляет — FPSOPrecacheVertexFactoryDataList VertexFactoryDataList;
274 Вызывает VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FLocalVertexFactory::StaticType))
277 Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs;
278 Объявляет — FGraphEventArray PSOPrecacheCompileEvents = SceneProxyDesc.DecalMaterial->PrecachePSOs(VertexFactoryDataList, PSOPrecacheParams, EPSOPrecachePriority::High, MaterialPSOPrecacheRequestIDs);
280 Объявляет — auto OnPrecacheFinishedGT = [WeakComponent = FWeakFastGeoComponent(this)]() { if (FFastGeoDecalComponent* Component = WeakComponent.Get<FFastGeoDecalComponent>()) { if (UFastGeoContainer* Container = Component->GetOwnerContainer()) { if (Container->GetWorld()) { Container->OnComponentPSOPrecacheCompleted(Component); } } } };
294 Вызывает PSOPrecacheComponentData.SetMaterialPSOPrecacheData(this, MaterialPSOPrecacheRequestIDs, PSOPrecacheCompileEvents, OnPrecacheFinishedGT)
```

<a id="sym-243842"></a>

## FFastGeoDecalComponent::PrecachePSOs_Concurrent::__anonb2d38c670302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDecalComponent.cpp, строка 281 · function

```
FFastGeoDecalComponent::PrecachePSOs_Concurrent::__anonb2d38c670302()
```

Лямбда AST · строки 281–292

```
280 Захват лямбды — [WeakComponent = FWeakFastGeoComponent(this)]
282 Если (FFastGeoDecalComponent* Component = WeakComponent.Get<FFastGeoDecalComponent>())
284   Если (UFastGeoContainer* Container = Component->GetOwnerContainer())
286     Если (Container->GetWorld())
288       Вызывает Container->OnComponentPSOPrecacheCompleted(Component)
```

<a id="sym-243843"></a>

## FFastGeoDestroyRenderStateContext::FFastGeoDestroyRenderStateContext

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDestroyRenderStateContext.cpp, строка 8 · function

```
FFastGeoDestroyRenderStateContext::FFastGeoDestroyRenderStateContext(FSceneInterface * InScene)
```

AST · строки 8–11

```
9 Инициализирует — : Scene(InScene)
10 Пустое тело функции.
```

<a id="sym-243844"></a>

## FFastGeoDestroyRenderStateContext::~FFastGeoDestroyRenderStateContext

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDestroyRenderStateContext.cpp, строка 13 · function

```
FFastGeoDestroyRenderStateContext::~FFastGeoDestroyRenderStateContext()
```

AST · строки 13–33

```
15 Если (!PrimitiveSceneProxies.IsEmpty())
17   Вызывает Scene->BatchRemovePrimitives(MoveTemp(PrimitiveSceneProxies))
19 Если (!DeferredDecalProxies.IsEmpty())
21   Объявляет — TArray<FDeferredDecalUpdateParams> BatchParams;
22   Вызывает BatchParams.Reserve(DeferredDecalProxies.Num())
23   Перебор — for (FDeferredDecalProxy* Proxy : DeferredDecalProxies)
25     Вызывает BatchParams.Add( { .DecalProxy = Proxy, .OperationType = FDeferredDecalUpdateParams::EOperationType::RemoveFromSceneAndDelete })
31   Вызывает Scene->BatchUpdateDecals(MoveTemp(BatchParams))
```

<a id="sym-243845"></a>

## FFastGeoDestroyRenderStateContext::DestroyProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDestroyRenderStateContext.cpp, строка 35 · function

```
void FFastGeoDestroyRenderStateContext::DestroyProxy(FFastGeoDestroyRenderStateContext * InContext,FPrimitiveSceneProxy * InPrimitiveSceneProxy,FSceneInterface * InScene)
```

AST · строки 35–48

```
37 Вызывает check(InScene)
38 Вызывает check(InPrimitiveSceneProxy)
40 Если (InContext)
42   Вызывает InContext->PrimitiveSceneProxies.Add(InPrimitiveSceneProxy)
44 Иначе
46   Вызывает InScene->BatchRemovePrimitives({ InPrimitiveSceneProxy })
```

<a id="sym-243846"></a>

## FFastGeoDestroyRenderStateContext::DestroyProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoDestroyRenderStateContext.cpp, строка 50 · function

```
void FFastGeoDestroyRenderStateContext::DestroyProxy(FFastGeoDestroyRenderStateContext * InContext,FDeferredDecalProxy * InDeferredDecalProxy,FSceneInterface * InScene)
```

AST · строки 50–69

```
52 Вызывает check(InScene)
53 Вызывает check(InDeferredDecalProxy)
55 Если (InContext)
57   Вызывает InContext->DeferredDecalProxies.Add(InDeferredDecalProxy)
59 Иначе
61   Объявляет — TArray<FDeferredDecalUpdateParams> BatchParams;
62   Вызывает BatchParams.Add( { .DecalProxy = InDeferredDecalProxy, .OperationType = FDeferredDecalUpdateParams::EOperationType::RemoveFromSceneAndDelete })
67   Вызывает InScene->BatchUpdateDecals(MoveTemp(BatchParams))
```

<a id="sym-243847"></a>

## FFastGeoHLOD::FFastGeoHLOD

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 21 · function

```
FFastGeoHLOD::FFastGeoHLOD(UFastGeoContainer * InOwner,const FName InName,FFastGeoElementType InType)
```

AST · строки 21–26

```
22 Инициализирует — : Super(InOwner, InName, InType) , bIsVisible(true) , bRequireWarmup(false)
25 Пустое тело функции.
```

<a id="sym-243848"></a>

## FFastGeoHLOD::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 28 · function

```
void FFastGeoHLOD::Serialize(FArchive & Ar)
```

AST · строки 28–36

```
30 Вызывает Super::Serialize(Ar)
32 Операция — Ar << bRequireWarmup
33 Операция — Ar << SourceCellGuid
34 Операция — Ar << HLODGuid
35 Операция — Ar << HLODGuidType
```

<a id="sym-243849"></a>

## FFastGeoHLOD::GetHLODLevel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 38 · function

```
ULevel * FFastGeoHLOD::GetHLODLevel() const
```

Возвращает результат GetLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает GetLevel()
```

<a id="sym-243850"></a>

## FFastGeoHLOD::GetHLODNameOrLabel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 43 · function

```
FString FFastGeoHLOD::GetHLODNameOrLabel() const
```

AST · строки 43–46

```
45 Возвращает Name
```

<a id="sym-243851"></a>

## FFastGeoHLOD::SetVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 48 · function

```
void FFastGeoHLOD::SetVisibility(bool bInIsVisible)
```

AST · строки 48–55

```
50 Если (bIsVisible != bInIsVisible)
52   Записывает в bIsVisible значение bInIsVisible
53   Вызывает UpdateVisibility()
```

<a id="sym-243852"></a>

## FFastGeoHLOD::DoesRequireWarmup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 57 · function

```
bool FFastGeoHLOD::DoesRequireWarmup() const
```

AST · строки 57–60

```
59 Возвращает bRequireWarmup
```

<a id="sym-243853"></a>

## FFastGeoHLOD::GetAssetsToWarmup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 62 · function

```
TSet<UObject * > FFastGeoHLOD::GetAssetsToWarmup() const
```

AST · строки 62–89

```
64 Объявляет — TSet<UObject*> AssetsToWarmup;
66 Вызывает ForEachComponent<FFastGeoStaticMeshComponentBase>([&AssetsToWarmup](const FFastGeoStaticMeshComponentBase& SMC) { // Assume ISM HLOD don't need warmup, as they are actually found in the source level if (SMC.IsA<FFastGeoInstancedStaticMeshComponent>()) { return; } for (int32 iMaterialIndex = 0; iMaterialIndex < SMC.GetNumMaterials(); ++iMaterialIndex) { if (UMaterialInterface* Material = SMC.GetMaterial(iMaterialIndex)) { AssetsToWarmup.Add(Material); } } if (UStaticMesh* StaticMesh = SMC.GetStaticMesh()) { AssetsToWarmup.Add(StaticMesh); } })
88 Возвращает AssetsToWarmup
```

<a id="sym-243854"></a>

## FFastGeoHLOD::GetAssetsToWarmup::__anon0e3e88620102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 67 · function

```
FFastGeoHLOD::GetAssetsToWarmup::__anon0e3e88620102(const FFastGeoStaticMeshComponentBase& SMC)
```

Лямбда AST · строки 67–86

```
66 Захват лямбды — [&AssetsToWarmup]
69 Если (SMC.IsA<FFastGeoInstancedStaticMeshComponent>())
71   Завершает вызов без значения
74 Цикл — for (int32 iMaterialIndex = 0; iMaterialIndex < SMC.GetNumMaterials(); ++iMaterialIndex)
76   Если (UMaterialInterface* Material = SMC.GetMaterial(iMaterialIndex))
78     Вызывает AssetsToWarmup.Add(Material)
82 Если (UStaticMesh* StaticMesh = SMC.GetStaticMesh())
84   Вызывает AssetsToWarmup.Add(StaticMesh)
```

<a id="sym-243855"></a>

## FFastGeoHLOD::GetSourceCellGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 91 · function

```
const FGuid & FFastGeoHLOD::GetSourceCellGuid() const
```

Границы Ctags · строки 91–104

```
95 Если (!SourceCellGuid.IsValid())
97   Объявляет — const UWorldPartitionRuntimeCell* Cell = Cast<UWorldPartitionRuntimeCell>(GetLevel()->GetWorldPartitionRuntimeCell());
98   Если (Cell && Cell->GetIsHLOD())
100     Записывает в const_cast<FFastGeoHLOD*>(this)->SourceCellGuid значение Cell->GetSourceCellGuid()
103 Возвращает SourceCellGuid
```

<a id="sym-243856"></a>

## FFastGeoHLOD::IsStandalone

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 106 · function

```
bool FFastGeoHLOD::IsStandalone() const
```

AST · строки 106–109

```
108 Возвращает GetStandaloneHLODGuid().IsValid()
```

<a id="sym-243857"></a>

## FFastGeoHLOD::GetStandaloneHLODGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 111 · function

```
const FGuid & FFastGeoHLOD::GetStandaloneHLODGuid() const
```

Возвращает результат GetHLODGuid с аргументами EHLODGuidType::Standalone. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–114

```
113 Возвращает GetHLODGuid(EHLODGuidType::Standalone)
```

<a id="sym-243858"></a>

## FFastGeoHLOD::IsCustomHLOD

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 116 · function

```
bool FFastGeoHLOD::IsCustomHLOD() const
```

AST · строки 116–119

```
118 Возвращает GetCustomHLODGuid().IsValid()
```

<a id="sym-243859"></a>

## FFastGeoHLOD::GetCustomHLODGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 121 · function

```
const FGuid & FFastGeoHLOD::GetCustomHLODGuid() const
```

Возвращает результат GetHLODGuid с аргументами EHLODGuidType::Custom. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–124

```
123 Возвращает GetHLODGuid(EHLODGuidType::Custom)
```

<a id="sym-243860"></a>

## FFastGeoHLOD::GetHLODGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 126 · function

```
const FGuid & FFastGeoHLOD::GetHLODGuid(EHLODGuidType InGuidType) const
```

Границы Ctags · строки 126–137

```
128 Если (HLODGuidType == InGuidType)
130   Возвращает HLODGuid
132 Иначе
134   Объявляет — static const FGuid InvalidGuid;
135   Возвращает InvalidGuid
```

<a id="sym-243861"></a>

## FFastGeoHLOD::OnRegister

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 139 · function

```
void FFastGeoHLOD::OnRegister()
```

AST · строки 139–142

```
141 Вызывает GetLevel()->GetWorld()->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>()->RegisterHLODObject(this)
```

<a id="sym-243862"></a>

## FFastGeoHLOD::OnUnregister

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 144 · function

```
void FFastGeoHLOD::OnUnregister()
```

AST · строки 144–147

```
146 Вызывает GetLevel()->GetWorld()->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>()->UnregisterHLODObject(this)
```

<a id="sym-243863"></a>

## FFastGeoHLOD::SetSourceCellGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 150 · function

```
void FFastGeoHLOD::SetSourceCellGuid(const FGuid & InSourceCellGuid)
```

Выполняет присваивание SourceCellGuid из InSourceCellGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в SourceCellGuid значение InSourceCellGuid
```

<a id="sym-243864"></a>

## FFastGeoHLOD::SetRequireWarmup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 155 · function

```
void FFastGeoHLOD::SetRequireWarmup(bool bInRequireWarmup)
```

Выполняет присваивание bRequireWarmup из bInRequireWarmup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в bRequireWarmup значение bInRequireWarmup
```

<a id="sym-243865"></a>

## FFastGeoHLOD::SetStandaloneHLODGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 160 · function

```
void FFastGeoHLOD::SetStandaloneHLODGuid(const FGuid & InStandaloneHLODGuid)
```

Передаёт управление SetHLODGuid с аргументами InStandaloneHLODGuid, EHLODGuidType::Standalone. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает SetHLODGuid(InStandaloneHLODGuid, EHLODGuidType::Standalone)
```

<a id="sym-243866"></a>

## FFastGeoHLOD::SetCustomHLODGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 165 · function

```
void FFastGeoHLOD::SetCustomHLODGuid(const FGuid & InCustomHLODGuid)
```

Передаёт управление SetHLODGuid с аргументами InCustomHLODGuid, EHLODGuidType::Custom. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает SetHLODGuid(InCustomHLODGuid, EHLODGuidType::Custom)
```

<a id="sym-243867"></a>

## FFastGeoHLOD::SetHLODGuid

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 170 · function

```
void FFastGeoHLOD::SetHLODGuid(const FGuid & InGuid,EHLODGuidType InGuidType)
```

AST · строки 170–174

```
172 Записывает в HLODGuid значение InGuid
173 Записывает в HLODGuidType значение InGuidType
```

<a id="sym-243868"></a>

## FFastGeoHLOD::AddComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 176 · function

```
FFastGeoComponent & FFastGeoHLOD::AddComponent(FFastGeoElementType InComponentType)
```

Границы Ctags · строки 176–187

```
178 Объявляет — FFastGeoComponent& NewComponent = Super::AddComponent(InComponentType);
180 Если (FFastGeoPrimitiveComponent* PrimitiveComponent = NewComponent.CastTo<FFastGeoPrimitiveComponent>())
183   Вызывает PrimitiveComponent->SetCollisionEnabled(false)
186 Возвращает NewComponent
```

<a id="sym-243869"></a>

## FFastGeoHLOD::PreSave

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 189 · function

```
void FFastGeoHLOD::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 189–217

```
191 Вызывает Super::PreSave(ObjectSaveContext)
194 Если (ObjectSaveContext.IsCooking())
196   Вызывает ForEachComponent<FFastGeoStaticMeshComponentBase>([this](const FFastGeoStaticMeshComponentBase& StaticMeshComponent) { if (UStaticMesh* StaticMesh = StaticMeshComponent.GetStaticMesh()) { // If the HLOD process did create this static mesh if (StaticMesh->GetPackage() == GetOwnerContainer()->GetPackage()) { if (UBodySetup* BodySetup = StaticMesh->GetBodySetup()) { // To ensure a deterministic cook, save the current GUID and restore it below FGuid PreviousBodySetupGuid = BodySetup->BodySetupGuid; BodySetup->DefaultInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName); BodySetup->bNeverNeedsCookedCollisionData = true; BodySetup->bHasCookedCollisionData = false; BodySetup->InvalidatePhysicsData(); BodySetup->BodySetupGuid = PreviousBodySetupGuid; } } } })
```

<a id="sym-243870"></a>

## FFastGeoHLOD::PreSave::__anon0e3e88620202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoHLOD.cpp, строка 197 · function

```
FFastGeoHLOD::PreSave::__anon0e3e88620202(const FFastGeoStaticMeshComponentBase& StaticMeshComponent)
```

Лямбда AST · строки 197–215

```
196 Захват лямбды — [this]
198 Если (UStaticMesh* StaticMesh = StaticMeshComponent.GetStaticMesh())
201   Если (StaticMesh->GetPackage() == GetOwnerContainer()->GetPackage())
203     Если (UBodySetup* BodySetup = StaticMesh->GetBodySetup())
206       Объявляет — FGuid PreviousBodySetupGuid = BodySetup->BodySetupGuid;
207       Вызывает BodySetup->DefaultInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
208       Записывает в BodySetup->bNeverNeedsCookedCollisionData значение true
209       Записывает в BodySetup->bHasCookedCollisionData значение false
210       Вызывает BodySetup->InvalidatePhysicsData()
211       Записывает в BodySetup->BodySetupGuid значение PreviousBodySetupGuid
```

<a id="sym-243871"></a>

## FFastGeoInstancedSkinnedMeshComponent::FFastGeoInstancedSkinnedMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedSkinnedMeshComponent.cpp, строка 17 · function

```
FFastGeoInstancedSkinnedMeshComponent::FFastGeoInstancedSkinnedMeshComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 17–22

```
18 Инициализирует — : Super(InComponentIndex, InType)
20 Вызывает check(!InstanceDataManager.IsValid())
21 Записывает в InstanceDataManager значение MakeShared<FInstanceDataManager>(nullptr)
```

<a id="sym-243872"></a>

## FFastGeoInstancedSkinnedMeshComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedSkinnedMeshComponent.cpp, строка 24 · function

```
void FFastGeoInstancedSkinnedMeshComponent::Serialize(FArchive & Ar)
```

AST · строки 24–41

```
26 Вызывает Super::Serialize(Ar)
28 Операция — Ar << InstanceData
29 Операция — Ar << NumCustomDataFloats
30 Операция — Ar << InstanceCustomData
33 Операция — Ar << SceneProxyDesc.AnimationMinScreenSize
34 Операция — Ar << SceneProxyDesc.InstanceMinDrawDistance
35 Операция — Ar << SceneProxyDesc.InstanceStartCullDistance
36 Операция — Ar << SceneProxyDesc.InstanceEndCullDistance
37 Операция — Ar << SceneProxyDesc.TransformProvider
38 Операция — Ar << SceneProxyDesc.bUseGpuLodSelection
39 Операция — Ar << SceneProxyDesc.bForceAnimateSockets
40 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bAllowAlwaysVisible)
```

<a id="sym-243873"></a>

## FFastGeoInstancedSkinnedMeshComponent::InitializeSceneProxyDescFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedSkinnedMeshComponent.cpp, строка 44 · function

```
void FFastGeoInstancedSkinnedMeshComponent::InitializeSceneProxyDescFromComponent(UActorComponent * Component)
```

AST · строки 44–48

```
46 Объявляет — UInstancedSkinnedMeshComponent* InstancedSkinnedMeshComponent = CastChecked<UInstancedSkinnedMeshComponent>(Component);
47 Вызывает SceneProxyDesc.InitializeFromInstancedSkinnedMeshComponent(InstancedSkinnedMeshComponent)
```

<a id="sym-243874"></a>

## FFastGeoInstancedSkinnedMeshComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedSkinnedMeshComponent.cpp, строка 50 · function

```
void FFastGeoInstancedSkinnedMeshComponent::InitializeFromComponent(UActorComponent * Component)
```

AST · строки 50–65

```
52 Вызывает Super::InitializeFromComponent(Component)
54 Объявляет — UInstancedSkinnedMeshComponent* InstancedSkinnedMeshComponent = CastChecked<UInstancedSkinnedMeshComponent>(Component);
56 Записывает в InstanceData значение InstancedSkinnedMeshComponent->GetInstanceData()
57 Записывает в NumCustomDataFloats значение InstancedSkinnedMeshComponent->GetNumCustomDataFloats()
58 Записывает в InstanceCustomData значение InstancedSkinnedMeshComponent->GetInstanceCustomData()
60 Записывает в LocalBounds значение FInstancedSkinnedMeshComponentHelper::CalcBounds(*this, FTransform::Identity)
61 Записывает в WorldBounds значение FInstancedSkinnedMeshComponentHelper::CalcBounds(*this, WorldTransform)
64 Вызывает check(!InstanceData.IsEmpty())
```

<a id="sym-243875"></a>

## FFastGeoInstancedSkinnedMeshComponent::ResetSceneProxyDescUnsupportedProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedSkinnedMeshComponent.cpp, строка 67 · function

```
void FFastGeoInstancedSkinnedMeshComponent::ResetSceneProxyDescUnsupportedProperties()
```

Передаёт управление Super::ResetSceneProxyDescUnsupportedProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Super::ResetSceneProxyDescUnsupportedProperties()
```

<a id="sym-243876"></a>

## FFastGeoInstancedSkinnedMeshComponent::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedSkinnedMeshComponent.cpp, строка 73 · function

```
void FFastGeoInstancedSkinnedMeshComponent::InitializeSceneProxyDescDynamicProperties()
```

AST · строки 73–80

```
75 Вызывает Super::InitializeSceneProxyDescDynamicProperties()
77 Записывает в SceneProxyDesc.InstanceDataSceneProxy значение InstanceDataManager->GetOrCreateProxy()
79 Вызывает InstanceDataManager->FlushChanges(FInstancedSkinnedMeshComponentHelper::GetComponentDesc<FFastGeoInstancedSkinnedMeshComponent, /*bSupportHitProxies=*/false>(*this, GetScene()->GetShaderPlatform()))
```

<a id="sym-243877"></a>

## FFastGeoInstancedSkinnedMeshComponent::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedSkinnedMeshComponent.cpp, строка 82 · function

```
void FFastGeoInstancedSkinnedMeshComponent::ApplyWorldTransform(const FTransform & InTransform)
```

AST · строки 82–86

```
84 Вызывает Super::ApplyWorldTransform(InTransform)
85 Записывает в WorldBounds значение FInstancedSkinnedMeshComponentHelper::CalcBounds(*this, InTransform)
```

<a id="sym-243878"></a>

## FFastGeoInstancedSkinnedMeshComponent::AllocateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedSkinnedMeshComponent.cpp, строка 88 · function

```
FPrimitiveSceneProxy * FFastGeoInstancedSkinnedMeshComponent::AllocateSceneProxy()
```

Возвращает результат FInstancedSkinnedMeshComponentHelper::CreateSceneProxy с аргументами *this, SceneProxyDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает FInstancedSkinnedMeshComponentHelper::CreateSceneProxy(*this, SceneProxyDesc)
```

<a id="sym-243879"></a>

## FFastGeoInstancedSkinnedMeshComponent::CreateMeshObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedSkinnedMeshComponent.cpp, строка 93 · function

```
FSkeletalMeshObject * FFastGeoInstancedSkinnedMeshComponent::CreateMeshObject()
```

Возвращает результат FInstancedSkinnedMeshComponentHelper::CreateMeshObject с аргументами *this, SceneProxyDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FInstancedSkinnedMeshComponentHelper::CreateMeshObject(*this, SceneProxyDesc)
```

<a id="sym-243880"></a>

## FFastGeoInstancedSkinnedMeshComponent::UpdateSkinning

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedSkinnedMeshComponent.cpp, строка 98 · function

```
void FFastGeoInstancedSkinnedMeshComponent::UpdateSkinning()
```

AST · строки 98–105

```
102 Объявляет — FSkinnedMeshSceneProxyDynamicData DynamicData;
103 Записывает в DynamicData.bRenderStateRecreating значение true
104 Вызывает RunMeshObjectUpdate(DynamicData)
```

<a id="sym-243881"></a>

## FFastGeoInstancedStaticMeshComponent::FFastGeoInstancedStaticMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 28 · function

```
FFastGeoInstancedStaticMeshComponent::FFastGeoInstancedStaticMeshComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 28–31

```
29 Инициализирует — : Super(InComponentIndex, InType)
30 Пустое тело функции.
```

<a id="sym-243882"></a>

## FFastGeoInstancedStaticMeshComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 33 · function

```
void FFastGeoInstancedStaticMeshComponent::Serialize(FArchive & Ar)
```

AST · строки 33–63

```
35 Вызывает Super::Serialize(Ar)
38 Вызывает FArchive_Serialize_BitfieldBool(Ar, bUseHighPrecisionPerInstanceSMData)
39 Если (bUseHighPrecisionPerInstanceSMData)
41   Вызывает HighPrecisionPerInstanceSMData.BulkSerialize(Ar)
43 Иначе
45   Вызывает LowPrecisionPerInstanceSMData.BulkSerialize(Ar)
47 Операция — Ar << LastInstanceBodyIndex
48 Операция — Ar << InstancingRandomSeed
49 Вызывает PerInstanceSMCustomData.BulkSerialize(Ar)
50 Операция — Ar << AdditionalRandomSeeds
51 Операция — Ar << NavigationBounds
54 Операция — Ar << SceneProxyDesc.InstanceLODDistanceScale
55 Операция — Ar << SceneProxyDesc.InstanceMinDrawDistance
56 Операция — Ar << SceneProxyDesc.InstanceStartCullDistance
57 Операция — Ar << SceneProxyDesc.InstanceEndCullDistance
58 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bUseGpuLodSelection)
61 Вызывает SpatialHashes.BulkSerialize(Ar)
62 Вызывает PerInstanceRandomIDs.BulkSerialize(Ar)
```

<a id="sym-243883"></a>

## FFastGeoInstancedStaticMeshComponent::InitializeSceneProxyDescFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 66 · function

```
void FFastGeoInstancedStaticMeshComponent::InitializeSceneProxyDescFromComponent(UActorComponent * Component)
```

AST · строки 66–70

```
68 Объявляет — UInstancedStaticMeshComponent* InstancedStaticMeshComponent = CastChecked<UInstancedStaticMeshComponent>(Component);
69 Вызывает SceneProxyDesc.InitializeFromInstancedStaticMeshComponent(InstancedStaticMeshComponent)
```

<a id="sym-243884"></a>

## FFastGeoInstancedStaticMeshComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 72 · function

```
void FFastGeoInstancedStaticMeshComponent::InitializeFromComponent(UActorComponent * Component)
```

AST · строки 72–183

```
74 Вызывает Super::InitializeFromComponent(Component)
76 Объявляет — UInstancedStaticMeshComponent* ISMComponent = CastChecked<UInstancedStaticMeshComponent>(Component);
77 Записывает в SceneProxyDesc.bCollisionEnabled значение !!SceneProxyDesc.bCollisionEnabled && !ISMComponent->bDisableCollision
78 Записывает в AdditionalRandomSeeds значение ISMComponent->AdditionalRandomSeeds
79 Вызывает InitializePerInstanceSMData(ISMComponent->PerInstanceSMData)
80 Записывает в PerInstanceSMCustomData значение ISMComponent->PerInstanceSMCustomData
81 Записывает в InstancingRandomSeed значение ISMComponent->InstancingRandomSeed
84 Вызывает check(GetInstanceCount() > 0)
86 Записывает в LocalBounds значение CalculateBounds(EBoundsType::LocalBounds)
87 Записывает в WorldBounds значение CalculateBounds(EBoundsType::WorldBounds)
88 Записывает в NavigationBounds значение CalculateBounds(EBoundsType::NavigationBounds).GetBox()
94 Объявляет — const int32 InstanceCount = GetInstanceCount();
95 Объявляет — const FRenderBounds MeshBounds = GetStaticMesh()->GetBounds();
96 Объявляет — const FMatrix ComponentTransformMatrix = WorldTransform.ToMatrixWithScale();
99 Объявляет — const FVector3f PrimitiveWorldSpacePositionHigh = FDFVector3{ ComponentTransformMatrix.GetOrigin() }.High;
100 Объявляет — const FRenderTransform PrimitiveToRelativeWorld = FDFMatrix::MakeToRelativeWorldMatrix(PrimitiveWorldSpacePositionHigh, ComponentTransformMatrix).M;
101 Объявляет — const FVector PrimitiveWorldSpaceOffset(PrimitiveWorldSpacePositionHigh);
104 Объявляет — FInstanceDataHelpers::FSpatialHashResult SpatialHashResult = FInstanceDataHelpers::BuildSpatialHashData(InstanceCount, [&](int32 InstanceIndex) -> FSphere { FMatrix InstanceTransform; if (bUseHighPrecisionPerInstanceSMData) { InstanceTransform = HighPrecisionPerInstanceSMData[InstanceIndex].Transform; } else { InstanceTransform = FMatrix(LowPrecisionPerInstanceSMData[InstanceIndex].ToMatrixWithScale()); } const FSphere3f LocalSphere(MeshBounds.GetCenter(), MeshBounds.GetExtent().Size()); const FRenderTransform InstanceLocalToWorld = FRenderTransform(InstanceTransform) * PrimitiveToRelativeWorld; FSphere Result(LocalSphere.TransformBy(InstanceLocalToWorld.ToMatrix44f())); Result.Center += PrimitiveWorldSpaceOffset; return Result; });
122 Записывает в SpatialHashes значение MoveTemp(SpatialHashResult.SpatialHashes)
123 Объявляет — const TArray<int32>& ReorderTable = SpatialHashResult.ReorderTable;
124 Объявляет — const bool bNeedsReorder = ReorderTable.Num() > 0;
127 Если (bNeedsReorder)
129   Если (bUseHighPrecisionPerInstanceSMData)
131     Объявляет — TArray<FInstancedStaticMeshInstanceData> Reordered;
132     Вызывает Reordered.SetNumUninitialized(InstanceCount)
133     Цикл — for (int32 Index = 0; Index < InstanceCount; ++Index)
135       Записывает в Reordered[Index] значение HighPrecisionPerInstanceSMData[ReorderTable[Index]]
137     Записывает в HighPrecisionPerInstanceSMData значение MoveTemp(Reordered)
139   Иначе
141     Объявляет — TArray<FTransform3f> Reordered;
142     Вызывает Reordered.SetNumUninitialized(InstanceCount)
143     Цикл — for (int32 Index = 0; Index < InstanceCount; ++Index)
145       Записывает в Reordered[Index] значение LowPrecisionPerInstanceSMData[ReorderTable[Index]]
147     Записывает в LowPrecisionPerInstanceSMData значение MoveTemp(Reordered)
151   Объявляет — const int32 NumCustomDataFloats = PerInstanceSMCustomData.Num() / FMath::Max(InstanceCount, 1);
152   Если (NumCustomDataFloats > 0)
154     Объявляет — const SIZE_T CustomDataStride = NumCustomDataFloats * sizeof(float);
155     Объявляет — TArray<float> ReorderedCustomData;
156     Вызывает ReorderedCustomData.SetNumUninitialized(PerInstanceSMCustomData.Num())
157     Цикл — for (int32 Index = 0; Index < InstanceCount; ++Index)
159       Объявляет — const int32 OldIndex = ReorderTable[Index];
160       Вызывает FMemory::Memcpy(&ReorderedCustomData[Index * NumCustomDataFloats], &PerInstanceSMCustomData[OldIndex * NumCustomDataFloats], CustomDataStride)
162     Записывает в PerInstanceSMCustomData значение MoveTemp(ReorderedCustomData)
168 Объявляет — TArray<float> OriginalRandomIDs = FInstanceDataHelpers::GenerateInstanceRandomIDs(InstanceCount, InstancingRandomSeed, AdditionalRandomSeeds);
169 Если (bNeedsReorder)
171   Вызывает PerInstanceRandomIDs.SetNumUninitialized(InstanceCount)
172   Цикл — for (int32 Index = 0; Index < InstanceCount; ++Index)
174     Записывает в PerInstanceRandomIDs[Index] значение OriginalRandomIDs[ReorderTable[Index]]
177 Иначе
179   Записывает в PerInstanceRandomIDs значение MoveTemp(OriginalRandomIDs)
```

<a id="sym-243885"></a>

## FFastGeoInstancedStaticMeshComponent::InitializeFromComponent::__anon45eef03c0102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 105 · function

```
FSphere FFastGeoInstancedStaticMeshComponent::InitializeFromComponent::__anon45eef03c0102(int32 InstanceIndex)
```

Лямбда AST · строки 105–120

```
104 Захват лямбды — [&]
106 Объявляет — FMatrix InstanceTransform;
107 Если (bUseHighPrecisionPerInstanceSMData)
109   Записывает в InstanceTransform значение HighPrecisionPerInstanceSMData[InstanceIndex].Transform
111 Иначе
113   Записывает в InstanceTransform значение FMatrix(LowPrecisionPerInstanceSMData[InstanceIndex].ToMatrixWithScale())
115 Объявляет — const FSphere3f LocalSphere(MeshBounds.GetCenter(), MeshBounds.GetExtent().Size());
116 Объявляет — const FRenderTransform InstanceLocalToWorld = FRenderTransform(InstanceTransform) * PrimitiveToRelativeWorld;
117 Объявляет — FSphere Result(LocalSphere.TransformBy(InstanceLocalToWorld.ToMatrix44f()));
118 Обновляет Result.Center операцией += с PrimitiveWorldSpaceOffset
119 Возвращает Result
```

<a id="sym-243886"></a>

## FFastGeoInstancedStaticMeshComponent::InitializePerInstanceSMData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 185 · function

```
void FFastGeoInstancedStaticMeshComponent::InitializePerInstanceSMData(const TArray<FInstancedStaticMeshInstanceData> & InPerInstanceSMData)
```

AST · строки 185–235

```
187 Объявляет — const UFastGeoWorldPartitionRuntimeCellTransformer* Transformer = UFastGeoWorldPartitionRuntimeCellTransformer::GetCurrentTransformer();
188 Объявляет — const UFastGeoTransformerSettings& Settings = Transformer ? Transformer->GetSettings() : *GetDefault<UFastGeoTransformerSettings>();
189 Объявляет — const EFastGeoInstanceStorageMode InstanceStorageMode = Settings.InstanceStorageMode;
190 Объявляет — const float PositionThreshold = Settings.InstanceCompressionSettings.PositionEpsilon;
191 Объявляет — const float RotationThreshold = Settings.InstanceCompressionSettings.RotationEpsilon;
192 Объявляет — const float ScaleThreshold = Settings.InstanceCompressionSettings.ScaleEpsilon;
193 Объявляет — const bool bAutomatic = (InstanceStorageMode == EFastGeoInstanceStorageMode::Auto);
194 Записывает в bUseHighPrecisionPerInstanceSMData значение (InstanceStorageMode == EFastGeoInstanceStorageMode::Full)
195 Вызывает HighPrecisionPerInstanceSMData.Empty()
196 Вызывает LowPrecisionPerInstanceSMData.Empty()
198 Если (!bUseHighPrecisionPerInstanceSMData)
200   Вызывает LowPrecisionPerInstanceSMData.Reserve(InPerInstanceSMData.Num())
201   Перебор — for (const FInstancedStaticMeshInstanceData& InstanceData : InPerInstanceSMData)
203     Объявляет — const FTransform OrigTransform(InstanceData.Transform);
204     Объявляет — const FTransform3f CompressedTransform(OrigTransform);
206     Если (bAutomatic)
208       Объявляет — const FVector OrigLocation = OrigTransform.GetLocation();
209       Объявляет — const FQuat OrigRotation = OrigTransform.GetRotation();
210       Объявляет — const FVector OrigScale = OrigTransform.GetScale3D();
212       Объявляет — const FVector NewPos = (FVector)CompressedTransform.GetTranslation();
213       Объявляет — const FQuat NewRot = (FQuat)CompressedTransform.GetRotation();
214       Объявляет — const FVector NewScale = (FVector)CompressedTransform.GetScale3D();
216       Объявляет — const bool bPosOk = OrigLocation.Equals(NewPos, PositionThreshold);
217       Объявляет — const bool bRotOk = OrigRotation.Equals(NewRot, RotationThreshold);
218       Объявляет — const bool bScaleOk = OrigScale.Equals(NewScale, ScaleThreshold);
219       Если (!bPosOk || !bRotOk || !bScaleOk)
221         Записывает в bUseHighPrecisionPerInstanceSMData значение true
222         Выходит из ближайшего цикла или switch — break;
226     Вызывает LowPrecisionPerInstanceSMData.Emplace(CompressedTransform)
230 Если (bUseHighPrecisionPerInstanceSMData)
232   Вызывает LowPrecisionPerInstanceSMData.Empty()
233   Записывает в HighPrecisionPerInstanceSMData значение InPerInstanceSMData
```

<a id="sym-243887"></a>

## FFastGeoInstancedStaticMeshComponent::ResetSceneProxyDescUnsupportedProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 237 · function

```
void FFastGeoInstancedStaticMeshComponent::ResetSceneProxyDescUnsupportedProperties()
```

AST · строки 237–243

```
239 Вызывает Super::ResetSceneProxyDescUnsupportedProperties()
241 Записывает в SceneProxyDesc.InstanceDataSceneProxy значение nullptr
242 Записывает в SceneProxyDesc.bHasSelectedInstances значение false
```

<a id="sym-243888"></a>

## FFastGeoInstancedStaticMeshComponent::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 246 · function

```
void FFastGeoInstancedStaticMeshComponent::ApplyWorldTransform(const FTransform & InTransform)
```

AST · строки 246–253

```
248 Вызывает Super::ApplyWorldTransform(InTransform)
250 Записывает в bAppliedWorldTransform значение true
251 Записывает в WorldBounds значение CalculateBounds(EBoundsType::WorldBounds)
252 Записывает в NavigationBounds значение CalculateBounds(EBoundsType::NavigationBounds).GetBox()
```

<a id="sym-243889"></a>

## FFastGeoInstancedStaticMeshComponent::ForEachInstanceMatrix

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 255 · function

```
void FFastGeoInstancedStaticMeshComponent::ForEachInstanceMatrix(TFunctionRef<void (const FMatrix &)> Func) const
```

AST · строки 255–271

```
257 Если (bUseHighPrecisionPerInstanceSMData)
259   Перебор — for (const FInstancedStaticMeshInstanceData& InstanceData : HighPrecisionPerInstanceSMData)
261     Вызывает Func(InstanceData.Transform)
264 Иначе
266   Перебор — for (const FTransform3f& Transform: LowPrecisionPerInstanceSMData)
268     Вызывает Func(FMatrix(Transform.ToMatrixWithScale()))
```

<a id="sym-243890"></a>

## FFastGeoInstancedStaticMeshComponent::GetInstanceCount

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 273 · function

```
int32 FFastGeoInstancedStaticMeshComponent::GetInstanceCount() const
```

AST · строки 273–276

```
275 Возвращает bUseHighPrecisionPerInstanceSMData ? HighPrecisionPerInstanceSMData.Num() : LowPrecisionPerInstanceSMData.Num()
```

<a id="sym-243891"></a>

## FFastGeoInstancedStaticMeshComponent::BuildInstanceData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 278 · function

```
void FFastGeoInstancedStaticMeshComponent::BuildInstanceData()
```

AST · строки 278–349

```
280 Объявляет — FInstanceSceneDataBuffers InstanceSceneDataBuffers{};
281 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
282 Объявляет — FInstanceSceneDataBuffers::FWriteView View = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
285 Вызывает InstanceSceneDataBuffers.SetPrimitiveLocalToWorld(GetRenderMatrix(), AccessTag)
288 Объявляет — const FPrimitiveMaterialPropertyDescriptor PrimitiveMaterialDesc = GetUsedMaterialPropertyDesc(GetScene()->GetShaderPlatform());
289 Объявляет — const float LocalAbsMaxDisplacement = FMath::Max(-PrimitiveMaterialDesc.MinMaxMaterialDisplacement.X, PrimitiveMaterialDesc.MinMaxMaterialDisplacement.Y) + PrimitiveMaterialDesc.MaxWorldPositionOffsetDisplacement;
290 Объявляет — const FVector3f PadExtent = FISMCInstanceDataSceneProxy::GetLocalBoundsPadExtent(View.PrimitiveToRelativeWorld, LocalAbsMaxDisplacement);
291 Объявляет — FRenderBounds InstanceLocalBounds = GetStaticMesh()->GetBounds();
292 Обновляет InstanceLocalBounds.Min операцией -= с PadExtent
293 Обновляет InstanceLocalBounds.Max операцией += с PadExtent
294 Вызывает check(!View.Flags.bHasPerInstanceLocalBounds)
295 Вызывает View.InstanceLocalBounds.Add(InstanceLocalBounds)
298 Объявляет — const int32 InstanceCount = GetInstanceCount();
299 Вызывает View.InstanceToPrimitiveRelative.Reserve(InstanceCount)
300 Если (bUseHighPrecisionPerInstanceSMData)
302   Перебор — for (const FInstancedStaticMeshInstanceData& InstanceData : HighPrecisionPerInstanceSMData)
304     Объявляет — FRenderTransform LocalToPrimitiveRelativeWorld = FRenderTransform(InstanceData.Transform) * View.PrimitiveToRelativeWorld;
305     Вызывает LocalToPrimitiveRelativeWorld.Orthogonalize()
306     Вызывает View.InstanceToPrimitiveRelative.Add(LocalToPrimitiveRelativeWorld)
309 Иначе
311   Перебор — for (const FTransform3f& Transform : LowPrecisionPerInstanceSMData)
313     Объявляет — FRenderTransform LocalToPrimitiveRelativeWorld = FRenderTransform(Transform.ToMatrixWithScale()) * View.PrimitiveToRelativeWorld;
314     Вызывает LocalToPrimitiveRelativeWorld.Orthogonalize()
315     Вызывает View.InstanceToPrimitiveRelative.Add(LocalToPrimitiveRelativeWorld)
320 Объявляет — const int32 NumCustomDataFloats = (PerInstanceSMCustomData.Num() && InstanceCount) ? PerInstanceSMCustomData.Num() / InstanceCount : 0;
321 Записывает в View.InstanceCustomData значение PerInstanceSMCustomData
322 Записывает в View.NumCustomDataFloats значение NumCustomDataFloats
323 Записывает в View.Flags.bHasPerInstanceCustomData значение PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceCustomData && NumCustomDataFloats != 0
324 Если (!View.Flags.bHasPerInstanceCustomData)
326   Записывает в View.NumCustomDataFloats значение 0
327   Вызывает View.InstanceCustomData.Reset()
331 Записывает в View.Flags.bHasPerInstanceRandom значение PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceRandom && (InstanceCount > 0)
332 Если (View.Flags.bHasPerInstanceRandom)
334   Записывает в View.InstanceRandomIDs значение PerInstanceRandomIDs
340 Если (!SpatialHashes.IsEmpty() && !bAppliedWorldTransform)
342   Вызывает InstanceSceneDataBuffers.SetImmutable(FInstanceSceneDataImmutable(SpatialHashes), AccessTag)
345 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
346 Вызывает InstanceSceneDataBuffers.ValidateData()
348 Записывает в SceneProxyDesc.InstanceDataSceneProxy значение MakeShared<FInstanceDataSceneProxy, ESPMode::ThreadSafe>(MoveTemp(InstanceSceneDataBuffers))
```

<a id="sym-243892"></a>

## FFastGeoInstancedStaticMeshComponent::CreateStaticMeshSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 351 · function

```
FPrimitiveSceneProxy * FFastGeoInstancedStaticMeshComponent::CreateStaticMeshSceneProxy(const Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

AST · строки 351–373

```
353 Вызывает check(GetWorld())
354 Вызывает check(SceneProxyDesc.Scene)
355 Вызывает check(GetInstanceCount() > 0)
357 Вызывает BuildInstanceData()
359 Если (bCreateNanite)
361   Записывает в PrimitiveSceneData.SceneProxy значение ::new Nanite::FSceneProxy(NaniteMaterials, SceneProxyDesc)
363 Иначе
365   Записывает в PrimitiveSceneData.SceneProxy значение ::new FInstancedStaticMeshSceneProxy(SceneProxyDesc, SceneProxyDesc.FeatureLevel)
370 Вызывает SceneProxyDesc.InstanceDataSceneProxy.Reset()
372 Возвращает PrimitiveSceneData.SceneProxy
```

<a id="sym-243893"></a>

## FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 376 · function

```
void FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateBegin_GameThread()
```

AST · строки 376–390

```
381 Если (UBodySetup* BodySetup = GetBodySetup())
383   Если (!BodyInstance.GetOverrideWalkableSlopeOnInstance())
385     Вызывает BodyInstance.SetWalkableSlopeOverride(BodySetup->WalkableSlopeOverride, false)
389 Вызывает Super::OnAsyncCreatePhysicsStateBegin_GameThread()
```

<a id="sym-243894"></a>

## FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 393 · function

```
void FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsState()
```

AST · строки 393–409

```
395 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsState)
397 Вызывает check(InstanceBodies.Num() == 0)
399 Объявляет — FPhysScene* PhysScene = GetPhysicsScene();
400 Если (!PhysScene)
402   Завершает вызов без значения
406 Вызывает CreateAllInstanceBodies()
408 Вызывает FFastGeoComponent::OnAsyncCreatePhysicsState()
```

<a id="sym-243895"></a>

## FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 411 · function

```
void FFastGeoInstancedStaticMeshComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

AST · строки 411–422

```
413 Перебор — for (FBodyInstance* Body : InstanceBodies)
415   Если (Body)
417     Вызывает Body->ClearCachedPhysicsCreationInputs()
421 Вызывает Super::OnAsyncCreatePhysicsStateEnd_GameThread()
```

<a id="sym-243896"></a>

## FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 424 · function

```
void FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsStateBegin_GameThread()
```

AST · строки 424–444

```
426 Вызывает FFastGeoComponent::OnAsyncDestroyPhysicsStateBegin_GameThread()
430 Если (BodyInstance.bNotifyRigidBodyCollision)
432   Если (UFastGeoSurrogateComponent* SurrogateComponent = GetSurrogateComponent())
434     Если (FPhysScene* PhysScene = GetPhysicsScene())
436       Вызывает PhysScene->UnRegisterForCollisionEvents(SurrogateComponent)
442 Вызывает check(AsyncDestroyPhysicsStatePayload.IsEmpty())
443 Записывает в AsyncDestroyPhysicsStatePayload значение MoveTemp(InstanceBodies)
```

<a id="sym-243897"></a>

## FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 446 · function

```
void FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

AST · строки 446–452

```
448 Вызывает FFastGeoComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
451 Вызывает BodyInstanceOwner.Uninitialize()
```

<a id="sym-243898"></a>

## FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 454 · function

```
void FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsState()
```

AST · строки 454–474

```
456 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoInstancedStaticMeshComponent::OnAsyncDestroyPhysicsState)
458 Вызывает FFastGeoComponent::OnAsyncDestroyPhysicsState()
461 Объявляет — TArray<Chaos::FPhysicsObject*> PhysicsObjects = GetAllPhysicsObjects(AsyncDestroyPhysicsStatePayload);
462 Вызывает FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects)->SetUserDefinedEntity(PhysicsObjects, nullptr)
464 Вызывает check(InstanceBodies.IsEmpty())
465 Перебор — for (FBodyInstance*& Instance : AsyncDestroyPhysicsStatePayload)
467   Если (Instance)
469     Вызывает Instance->TermBody()
470     Операция — delete Instance
473 Вызывает AsyncDestroyPhysicsStatePayload.Empty()
```

<a id="sym-243899"></a>

## FFastGeoInstancedStaticMeshComponent::GetPhysicsObjectById

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 476 · function

```
Chaos::FPhysicsObject * FFastGeoInstancedStaticMeshComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

AST · строки 476–483

```
478 Если (!InstanceBodies.IsValidIndex(Id) || !InstanceBodies[Id] || !InstanceBodies[Id]->GetPhysicsActor())
480   Возвращает nullptr
482 Возвращает InstanceBodies[Id]->GetPhysicsActor()->GetPhysicsObject()
```

<a id="sym-243900"></a>

## FFastGeoInstancedStaticMeshComponent::GetAllPhysicsObjects

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 485 · function

```
TArray<Chaos::FPhysicsObject * > FFastGeoInstancedStaticMeshComponent::GetAllPhysicsObjects() const
```

Возвращает результат GetAllPhysicsObjects с аргументами InstanceBodies. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает GetAllPhysicsObjects(InstanceBodies)
```

<a id="sym-243901"></a>

## FFastGeoInstancedStaticMeshComponent::GetAllPhysicsObjects

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 490 · function

```
TArray<Chaos::FPhysicsObject * > FFastGeoInstancedStaticMeshComponent::GetAllPhysicsObjects(const TArray<FBodyInstance * > & InInstanceBodies)
```

AST · строки 490–502

```
492 Объявляет — TArray<Chaos::FPhysicsObject*> Objects;
493 Вызывает Objects.Reserve(InInstanceBodies.Num())
494 Перебор — for (FBodyInstance* InstancedBody : InInstanceBodies)
496   Если (Chaos::FPhysicsObject* PhysicsObject = InstancedBody && InstancedBody->GetPhysicsActor() ? InstancedBody->GetPhysicsActor()->GetPhysicsObject() : nullptr)
498     Вызывает Objects.Add(PhysicsObject)
501 Возвращает Objects
```

<a id="sym-243902"></a>

## FFastGeoInstancedStaticMeshComponent::GetBodyInstance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 504 · function

```
FBodyInstance * FFastGeoInstancedStaticMeshComponent::GetBodyInstance(FName BoneName,bool bGetWelded,int32 Index) const
```

AST · строки 504–526

```
506 Если (Index != INDEX_NONE)
509   Если (UFastGeoSurrogateComponent* SurrogateComponent = GetSurrogateComponent())
511     Если (FFastGeoSurrogateBodyInstanceIndex::IsEncoded(Index))
513       Возвращает SurrogateComponent->GetBodyInstance(BoneName, bGetWelded, Index)
516   Иначе
518     Вызывает check(BodyInstance.InstanceBodyIndex == INDEX_NONE)
519     Если (InstanceBodies.IsValidIndex(Index))
521       Возвращает const_cast<FBodyInstance*>(InstanceBodies[Index])
525 Возвращает const_cast<FBodyInstance*>(&BodyInstance)
```

<a id="sym-243903"></a>

## FFastGeoInstancedStaticMeshComponent::CreateAllInstanceBodies

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 528 · function

```
void FFastGeoInstancedStaticMeshComponent::CreateAllInstanceBodies()
```

AST · строки 528–608

```
530 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoInstancedStaticMeshComponent::CreateAllInstanceBodies)
532 Объявляет — const int32 NumBodies = GetInstanceCount();
533 Вызывает check(InstanceBodies.Num() == 0)
534 Вызывает check(SceneProxyDesc.Mobility != EComponentMobility::Movable)
536 Если (UBodySetup* BodySetup = GetBodySetup())
538   Объявляет — FPhysScene* PhysScene = GetPhysicsScene();
540   Ветка препроцессора — #if !WITH_EDITOR
544     Если (!BodyInstance.GetOverrideWalkableSlopeOnInstance())
546       Вызывает BodyInstance.SetWalkableSlopeOverride(BodySetup->WalkableSlopeOverride, false)
550   Вызывает InstanceBodies.SetNumUninitialized(NumBodies)
553   Объявляет — TArray<FBodyInstance*> InstanceBodiesSanitized;
554   Вызывает InstanceBodiesSanitized.Reserve(NumBodies)
556   Объявляет — UFastGeoSurrogateComponent* SurrogateComponent = GetSurrogateComponent();
557   Объявляет — const bool bUseSurrogateComponent = !!SurrogateComponent;
558   Вызывает check(!bUseSurrogateComponent || FFastGeoSurrogateBodyInstanceIndex::IsEncoded(BodyInstance.InstanceBodyIndex))
559   Объявляет — const int32 BaseOffset = bUseSurrogateComponent ? BodyInstance.InstanceBodyIndex : 0;
561   Объявляет — TArray<FTransform> Transforms;
562   Вызывает Transforms.Reserve(NumBodies)
563   Объявляет — int32 InstanceBodyIndex = 0;
564   Вызывает ForEachInstanceMatrix([this, BaseOffset, &InstanceBodyIndex, &Transforms, &InstanceBodiesSanitized](const FMatrix& InstanceTransform) { const FTransform InstanceTM = FTransform(InstanceTransform) * WorldTransform; if (InstanceTM.GetScale3D().IsNearlyZero()) { InstanceBodies[InstanceBodyIndex] = nullptr; } else { FBodyInstance* Instance = new FBodyInstance; InstanceBodiesSanitized.Add(Instance); InstanceBodies[InstanceBodyIndex] = Instance; // Struct-copy propagates the prototype's PhysicsCreationInputs cache for worker-side InitStaticBodies. Instance->CopyBodyInstancePropertiesFrom(&BodyInstance); Instance->InstanceBodyIndex = BaseOffset + InstanceBodyIndex; Instance->bAutoWeld = false; Instance->bSimulatePhysics = false; Transforms.Add(InstanceTM); } ++InstanceBodyIndex; })
586   Вызывает check(!bUseSurrogateComponent || InstanceBodiesSanitized.IsEmpty() || InstanceBodiesSanitized.Last()->InstanceBodyIndex <= LastInstanceBodyIndex)
588   Если (InstanceBodiesSanitized.Num() > 0)
591     Вызывает BodyInstanceOwner.Initialize(this)
594     Вызывает FBodyInstance::InitStaticBodies(MoveTemp(InstanceBodiesSanitized), MoveTemp(Transforms), BodySetup, SurrogateComponent, GetPhysicsScene(), &BodyInstanceOwner)
597     Объявляет — TArray<Chaos::FPhysicsObject*> PhysicsObjects = GetAllPhysicsObjects(InstanceBodies);
598     Вызывает FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects)->SetUserDefinedEntity(PhysicsObjects, &BodyInstanceOwner)
601 Иначе
605   Вызывает UE_LOGF(LogFastGeoStreaming, Warning, "Instance Static Mesh Component unable to create InstanceBodies!")
606   Вызывает InstanceBodies.AddZeroed(NumBodies)
```

<a id="sym-243904"></a>

## FFastGeoInstancedStaticMeshComponent::CreateAllInstanceBodies::__anon45eef03c0202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 565 · function

```
FFastGeoInstancedStaticMeshComponent::CreateAllInstanceBodies::__anon45eef03c0202(const FMatrix& InstanceTransform)
```

Лямбда AST · строки 565–584

```
564 Захват лямбды — [this, BaseOffset, &InstanceBodyIndex, &Transforms, &InstanceBodiesSanitized]
566 Объявляет — const FTransform InstanceTM = FTransform(InstanceTransform) * WorldTransform;
567 Если (InstanceTM.GetScale3D().IsNearlyZero())
569   Записывает в InstanceBodies[InstanceBodyIndex] значение nullptr
571 Иначе
573   Объявляет — FBodyInstance* Instance = new FBodyInstance;
574   Вызывает InstanceBodiesSanitized.Add(Instance)
575   Записывает в InstanceBodies[InstanceBodyIndex] значение Instance
577   Вызывает Instance->CopyBodyInstancePropertiesFrom(&BodyInstance)
578   Записывает в Instance->InstanceBodyIndex значение BaseOffset + InstanceBodyIndex
579   Записывает в Instance->bAutoWeld значение false
580   Записывает в Instance->bSimulatePhysics значение false
581   Вызывает Transforms.Add(InstanceTM)
583 Операция — ++InstanceBodyIndex
```

<a id="sym-243905"></a>

## FFastGeoInstancedStaticMeshComponent::CalculateBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 610 · function

```
FBoxSphereBounds FFastGeoInstancedStaticMeshComponent::CalculateBounds(EBoundsType BoundsType)
```

AST · строки 610–635

```
612 Если (GetStaticMesh() && GetInstanceCount() > 0)
614   Объявляет — const bool bWorldSpace = (BoundsType != EBoundsType::LocalBounds);
615   Объявляет — const FBox InstanceBounds = (BoundsType == EBoundsType::NavigationBounds) ? FInstancedStaticMeshComponentHelper::GetInstanceNavigationBounds(*this) : GetStaticMesh()->GetBounds().GetBox();
616   Объявляет — const FMatrix ComponentTransformMatrix = WorldTransform.ToMatrixWithScale();
617   Если (InstanceBounds.IsValid)
619     Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
620     Вызывает ForEachInstanceMatrix([bWorldSpace, &InstanceBounds, &ComponentTransformMatrix, &BoundsBuilder](const FMatrix& InstanceTransform) { if (bWorldSpace) { BoundsBuilder += InstanceBounds.TransformBy(InstanceTransform * ComponentTransformMatrix); } else { BoundsBuilder += InstanceBounds.TransformBy(InstanceTransform); } })
631     Возвращает BoundsBuilder
634 Возвращает FBoxSphereBounds(FVector::ZeroVector, FVector::ZeroVector, 0.f)
```

<a id="sym-243906"></a>

## FFastGeoInstancedStaticMeshComponent::CalculateBounds::__anon45eef03c0302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 621 · function

```
FFastGeoInstancedStaticMeshComponent::CalculateBounds::__anon45eef03c0302(const FMatrix& InstanceTransform)
```

Лямбда AST · строки 621–630

```
620 Захват лямбды — [bWorldSpace, &InstanceBounds, &ComponentTransformMatrix, &BoundsBuilder]
622 Если (bWorldSpace)
624   Обновляет BoundsBuilder операцией += с InstanceBounds.TransformBy(InstanceTransform * ComponentTransformMatrix)
626 Иначе
628   Обновляет BoundsBuilder операцией += с InstanceBounds.TransformBy(InstanceTransform)
```

<a id="sym-243907"></a>

## FFastGeoInstancedStaticMeshComponent::GetNavigationData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 637 · function

```
void FFastGeoInstancedStaticMeshComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

AST · строки 637–643

```
639 Вызывает FInstancedStaticMeshComponentHelper::GetNavigationData(*this, Data, FNavDataPerInstanceTransformDelegate::CreateWeakLambda(GetOwnerContainer(), [this](const FBox& AreaBox, TArray<FTransform>& InstanceData) { FInstancedStaticMeshComponentHelper::GetNavigationPerInstanceTransforms(*this, AreaBox, InstanceData); }))
```

<a id="sym-243908"></a>

## FFastGeoInstancedStaticMeshComponent::GetNavigationData::__anon45eef03c0402

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 640 · function

```
FFastGeoInstancedStaticMeshComponent::GetNavigationData::__anon45eef03c0402(const FBox& AreaBox, TArray<FTransform>& InstanceData)
```

Лямбда AST · строки 640–642

```
639 Захват лямбды — [this]
641 Вызывает FInstancedStaticMeshComponentHelper::GetNavigationPerInstanceTransforms(*this, AreaBox, InstanceData)
```

<a id="sym-243909"></a>

## FFastGeoInstancedStaticMeshComponent::GetNavigationBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 645 · function

```
FBox FFastGeoInstancedStaticMeshComponent::GetNavigationBounds() const
```

AST · строки 645–648

```
647 Возвращает NavigationBounds
```

<a id="sym-243910"></a>

## FFastGeoInstancedStaticMeshComponent::IsNavigationRelevant

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 650 · function

```
bool FFastGeoInstancedStaticMeshComponent::IsNavigationRelevant() const
```

AST · строки 650–653

```
652 Возвращает GetInstanceCount() > 0 && Super::IsNavigationRelevant()
```

<a id="sym-243911"></a>

## FFastGeoInstancedStaticMeshComponent::DoCustomNavigableGeometryExport

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 655 · function

```
bool FFastGeoInstancedStaticMeshComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

AST · строки 655–661

```
657 Возвращает FInstancedStaticMeshComponentHelper::DoCustomNavigableGeometryExport(*this, GeomExport, FNavDataPerInstanceTransformDelegate::CreateWeakLambda(GetOwnerContainer(), [this](const FBox& AreaBox, TArray<FTransform>& InstanceData) { FInstancedStaticMeshComponentHelper::GetNavigationPerInstanceTransforms(*this, AreaBox, InstanceData); }))
```

<a id="sym-243912"></a>

## FFastGeoInstancedStaticMeshComponent::DoCustomNavigableGeometryExport::__anon45eef03c0502

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 658 · function

```
FFastGeoInstancedStaticMeshComponent::DoCustomNavigableGeometryExport::__anon45eef03c0502(const FBox& AreaBox, TArray<FTransform>& InstanceData)
```

Лямбда AST · строки 658–660

```
657 Захват лямбды — [this]
659 Вызывает FInstancedStaticMeshComponentHelper::GetNavigationPerInstanceTransforms(*this, AreaBox, InstanceData)
```

<a id="sym-243913"></a>

## FFastGeoInstancedStaticMeshComponent::CollectPSOPrecacheData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 664 · function

```
void FFastGeoInstancedStaticMeshComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

Возвращает результат FInstancedStaticMeshComponentHelper::CollectPSOPrecacheData с аргументами *this, BasePrecachePSOParams, OutParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает FInstancedStaticMeshComponentHelper::CollectPSOPrecacheData(*this, BasePrecachePSOParams, OutParams)
```

<a id="sym-243914"></a>

## FFastGeoInstancedStaticMeshComponent::GetBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 670 · function

```
void FFastGeoInstancedStaticMeshComponent::GetBodyInstances(TArray<FBodyInstance * > & OutBodyInstances)
```

Передаёт управление OutBodyInstances.Append с аргументами InstanceBodies. Сам вызов записан как отдельная инструкция.

AST · строки 670–673

```
672 Вызывает OutBodyInstances.Append(InstanceBodies)
```

<a id="sym-243915"></a>

## FFastGeoInstancedStaticMeshComponent::ReserveSurrogateInstanceBodyIndices

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoInstancedStaticMeshComponent.cpp, строка 676 · function

```
void FFastGeoInstancedStaticMeshComponent::ReserveSurrogateInstanceBodyIndices(FFastGeoSurrogateBodyInstanceIndex & InOutNextAvailableInstanceBodyIndex)
```

AST · строки 676–692

```
678 Объявляет — const int32 InstanceCount = GetInstanceCount();
679 Если (InstanceCount > 0)
681   Объявляет — const int32 RangeOffset = InstanceCount - 1;
682   Вызывает Super::ReserveSurrogateInstanceBodyIndices(InOutNextAvailableInstanceBodyIndex)
683   Вызывает check(FFastGeoSurrogateBodyInstanceIndex::IsEncoded(BodyInstance.InstanceBodyIndex))
684   Записывает в LastInstanceBodyIndex значение (FFastGeoSurrogateBodyInstanceIndex::FromEncoded(BodyInstance.InstanceBodyIndex) + RangeOffset).GetEncoded()
685   Обновляет InOutNextAvailableInstanceBodyIndex операцией += с RangeOffset
687 Иначе
689   Вызывает check(BodyInstance.InstanceBodyIndex == INDEX_NONE)
690   Вызывает check(LastInstanceBodyIndex == INDEX_NONE)
```

<a id="sym-243916"></a>

## FFastGeoLocalLightComponent::FFastGeoLocalLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 16 · function

```
FFastGeoLocalLightComponent::FFastGeoLocalLightComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 16–23

```
17 Инициализирует — : Super(InComponentIndex, InType) , bAffectsWorld(true) , bSourceComponentIsVisible(true) , bIsVisible(true) , SceneProxy(nullptr)
22 Пустое тело функции.
```

<a id="sym-243917"></a>

## FFastGeoLocalLightComponent::FFastGeoLocalLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 25 · function

```
FFastGeoLocalLightComponent::FFastGeoLocalLightComponent(const FFastGeoLocalLightComponent & Other)
```

AST · строки 25–32

```
26 Инициализирует — : Super(Other) , bAffectsWorld(Other.bAffectsWorld) , bSourceComponentIsVisible(Other.bSourceComponentIsVisible) , bIsVisible(true) , SceneProxy(nullptr)
31 Пустое тело функции.
```

<a id="sym-243918"></a>

## FFastGeoLocalLightComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 35 · function

```
void FFastGeoLocalLightComponent::InitializeFromComponent(UActorComponent * Component)
```

AST · строки 35–42

```
37 Вызывает Super::InitializeFromComponent(Component)
39 Объявляет — ULocalLightComponent* LocalLightComponent = CastChecked<ULocalLightComponent>(Component);
40 Записывает в bAffectsWorld значение LocalLightComponent->bAffectsWorld
41 Записывает в bSourceComponentIsVisible значение LocalLightComponent->IsVisible() && LocalLightComponent->GetOwner() && !LocalLightComponent->GetOwner()->IsHidden()
```

<a id="sym-243919"></a>

## FFastGeoLocalLightComponent::ForEachMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 45 · function

```
void FFastGeoLocalLightComponent::ForEachMaterial(TFunctionRef<void (UMaterialInterface *,bool bIsNaniteOverride)> Func) const
```

AST · строки 45–52

```
47 Объявляет — const FLocalLightSceneProxyDesc& SceneProxyDesc = GetLocalLightSceneProxyDesc();
48 Если (SceneProxyDesc.LightFunctionMaterial)
50   Вызывает Func(SceneProxyDesc.LightFunctionMaterial, false)
```

<a id="sym-243920"></a>

## FFastGeoLocalLightComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 54 · function

```
void FFastGeoLocalLightComponent::Serialize(FArchive & Ar)
```

AST · строки 54–71

```
56 Вызывает Super::Serialize(Ar)
59 Операция — Ar << bAffectsWorld
60 Операция — Ar << bSourceComponentIsVisible
63 Объявляет — FLocalLightSceneProxyDesc& SceneProxyDesc = GetLocalLightSceneProxyDesc();
64 Вызывает SceneProxyDesc.Serialize(Ar)
66 Если (Ar.IsPersistent() && Ar.IsLoading())
69   Записывает в SceneProxyDesc.LightComponentId значение FLightComponentId::GetNextId()
```

<a id="sym-243921"></a>

## FFastGeoLocalLightComponent::ShouldComponentAddToRenderScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 73 · function

```
bool FFastGeoLocalLightComponent::ShouldComponentAddToRenderScene() const
```

AST · строки 73–76

```
75 Возвращает Super::ShouldComponentAddToRenderScene() && bAffectsWorld && bSourceComponentIsVisible && bIsVisible
```

<a id="sym-243922"></a>

## FFastGeoLocalLightComponent::CreateRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 78 · function

```
void FFastGeoLocalLightComponent::CreateRenderState(FRegisterComponentContext * Context)
```

AST · строки 78–115

```
80 Вызывает InitializeSceneProxyDescDynamicProperties()
81 Если (!ShouldComponentAddToRenderScene())
83   Записывает в ProxyState значение EProxyCreationState::None
84   Завершает вызов без значения
87 Объявляет — FWriteScopeLock WriteLock(*Lock.Get());
88 Вызывает check(ProxyState == EProxyCreationState::None || ProxyState == EProxyCreationState::Delayed)
89 Записывает в ProxyState значение EProxyCreationState::Creating
90 Записывает в bRenderStateDirty значение false
92 Вызывает check(!SceneProxy)
93 Объявляет — ESceneProxyCreationError Error;
94 Записывает в SceneProxy значение CreateSceneProxy(Error)
95 Если (SceneProxy)
97   Вызывает check(bIsVisible)
98   Объявляет — FLightSceneDesc LightSceneDesc{ .Transform = WorldTransform, .SceneProxy = SceneProxy};
99   Объявляет — FSceneInterface* Scene = GetScene();
100   Вызывает check(Scene)
102   Вызывает Scene->BatchAddLights(MakeArrayView(&LightSceneDesc, 1))
104   Вызывает check(LightSceneDesc.SceneProxy)
105   Записывает в ProxyState значение EProxyCreationState::Created
107 Иначе
107   Если (Error == ESceneProxyCreationError::WaitingPSOs)
109     Записывает в ProxyState значение EProxyCreationState::Delayed
111   Иначе
113     Записывает в ProxyState значение EProxyCreationState::None
```

<a id="sym-243923"></a>

## FFastGeoLocalLightComponent::CreateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 117 · function

```
FLightSceneProxy * FFastGeoLocalLightComponent::CreateSceneProxy(ESceneProxyCreationError & OutError)
```

AST · строки 117–137

```
119 Вызывает check(ShouldComponentAddToRenderScene())
121 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
123   Объявляет — const bool bForceCreate = GetOwnerContainer()->GetWorldSubsystem()->IsWaitingForCompletion();
124   Если (PSOPrecacheComponentData.IsPSOPrecaching() && GetPSOPrecacheProxyCreationStrategy() != EPSOPrecacheProxyCreationStrategy::AlwaysCreate && !bForceCreate)
126     Записывает в OutError значение ESceneProxyCreationError::WaitingPSOs
127     Возвращает nullptr
131 Записывает в OutError значение ESceneProxyCreationError::None
132 Объявляет — FSceneInterface* Scene = GetScene();
133 Вызывает check(Scene)
134 Объявляет — FLocalLightSceneProxyDesc& SceneProxyDesc = GetLocalLightSceneProxyDesc();
135 Записывает в SceneProxyDesc.SceneInterface значение Scene
136 Возвращает CreateTypedSceneProxy()
```

<a id="sym-243924"></a>

## FFastGeoLocalLightComponent::DestroyRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 139 · function

```
void FFastGeoLocalLightComponent::DestroyRenderState(FFastGeoDestroyRenderStateContext * Context)
```

AST · строки 139–158

```
141 Объявляет — FWriteScopeLock WriteLock(*Lock.Get());
142 Если (SceneProxy)
144   Вызывает check(ProxyState == EProxyCreationState::Created)
145   Объявляет — FLightSceneDesc LightSceneDesc{ .Transform = WorldTransform, .SceneProxy = SceneProxy };
146   Объявляет — FSceneInterface* Scene = GetScene();
147   Вызывает check(Scene)
148   Вызывает Scene->BatchRemoveLights(MakeArrayView(&LightSceneDesc, 1))
149   Записывает в SceneProxy значение nullptr
150   Записывает в ProxyState значение EProxyCreationState::None
151   Записывает в bRenderStateDirty значение false
153 Иначе
155   Вызывает check(ProxyState == EProxyCreationState::None || ProxyState == EProxyCreationState::Delayed)
156   Записывает в ProxyState значение EProxyCreationState::None
```

<a id="sym-243925"></a>

## FFastGeoLocalLightComponent::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 160 · function

```
void FFastGeoLocalLightComponent::InitializeSceneProxyDescDynamicProperties()
```

Передаёт управление UpdateVisibilityInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает UpdateVisibilityInternal()
```

<a id="sym-243926"></a>

## FFastGeoLocalLightComponent::UpdateVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 165 · function

```
void FFastGeoLocalLightComponent::UpdateVisibility()
```

AST · строки 165–171

```
167 Если (UpdateVisibilityInternal())
169   Вызывает MarkRenderStateDirty(true)
```

<a id="sym-243927"></a>

## FFastGeoLocalLightComponent::UpdateVisibilityInternal

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 173 · function

```
bool FFastGeoLocalLightComponent::UpdateVisibilityInternal()
```

AST · строки 173–182

```
175 Объявляет — bool bOldIsVisible = bIsVisible;
176 Ветка препроцессора — #if !UE_BUILD_SHIPPING
177   Записывает в bIsVisible значение UFastGeoWorldSubsystem::IsFastGeoVisible()
178   Ветка препроцессора — #else
179     Записывает в bIsVisible значение true
181 Возвращает bIsVisible != bOldIsVisible
```

<a id="sym-243928"></a>

## FFastGeoLocalLightComponent::ShouldPrecachePSOs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 185 · function

```
bool FFastGeoLocalLightComponent::ShouldPrecachePSOs() const
```

AST · строки 185–194

```
187 Если (!Super::ShouldPrecachePSOs())
189   Возвращает false
192 Объявляет — const FLocalLightSceneProxyDesc& SceneProxyDesc = GetLocalLightSceneProxyDesc();
193 Возвращает SceneProxyDesc.LightFunctionMaterial && !SceneProxyDesc.LightFunctionMaterial->HasAnyFlags(RF_NeedPostLoad)
```

<a id="sym-243929"></a>

## FFastGeoLocalLightComponent::PrecachePSOs_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 196 · function

```
void FFastGeoLocalLightComponent::PrecachePSOs_Concurrent()
```

AST · строки 196–228

```
198 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoLocalLightComponent::PrecachePSOs_Concurrent)
199 Если (!ShouldPrecachePSOs())
201   Завершает вызов без значения
204 Объявляет — FPSOPrecacheParams PSOPrecacheParams;
205 Объявляет — FPSOPrecacheVertexFactoryDataList VertexFactoryDataList;
206 Вызывает VertexFactoryDataList.Add(FPSOPrecacheVertexFactoryData(&FLocalVertexFactory::StaticType))
209 Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs;
210 Объявляет — FLocalLightSceneProxyDesc& SceneProxyDesc = GetLocalLightSceneProxyDesc();
211 Объявляет — FGraphEventArray PSOPrecacheCompileEvents = SceneProxyDesc.LightFunctionMaterial->PrecachePSOs(VertexFactoryDataList, PSOPrecacheParams, EPSOPrecachePriority::High, MaterialPSOPrecacheRequestIDs);
213 Объявляет — auto OnPrecacheFinishedGT = [WeakComponent = FWeakFastGeoComponent(this)]() { if (FFastGeoLocalLightComponent* Component = WeakComponent.Get<FFastGeoLocalLightComponent>()) { if (UFastGeoContainer* Container = Component->GetOwnerContainer()) { if (Container->GetWorld()) { Container->OnComponentPSOPrecacheCompleted(Component); } } } };
227 Вызывает PSOPrecacheComponentData.SetMaterialPSOPrecacheData(this, MaterialPSOPrecacheRequestIDs, PSOPrecacheCompileEvents, OnPrecacheFinishedGT)
```

<a id="sym-243930"></a>

## FFastGeoLocalLightComponent::PrecachePSOs_Concurrent::__anonce5cffb10102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLocalLightComponent.cpp, строка 214 · function

```
FFastGeoLocalLightComponent::PrecachePSOs_Concurrent::__anonce5cffb10102()
```

Лямбда AST · строки 214–225

```
213 Захват лямбды — [WeakComponent = FWeakFastGeoComponent(this)]
215 Если (FFastGeoLocalLightComponent* Component = WeakComponent.Get<FFastGeoLocalLightComponent>())
217   Если (UFastGeoContainer* Container = Component->GetOwnerContainer())
219     Если (Container->GetWorld())
221       Вызывает Container->OnComponentPSOPrecacheCompleted(Component)
```

<a id="sym-243931"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogFastGeoStreaming)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-243932"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFastGeoStreaming,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-243933"></a>

## FFastGeoMeshComponent::FFastGeoMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoMeshComponent.cpp, строка 7 · function

```
FFastGeoMeshComponent::FFastGeoMeshComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 7–10

```
8 Инициализирует — : Super(InComponentIndex, InType)
9 Пустое тело функции.
```

<a id="sym-243934"></a>

## FFastGeoMeshComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoMeshComponent.cpp, строка 12 · function

```
void FFastGeoMeshComponent::Serialize(FArchive & Ar)
```

AST · строки 12–18

```
14 Вызывает Super::Serialize(Ar)
17 Операция — Ar << OverrideMaterials
```

<a id="sym-243935"></a>

## FFastGeoMeshComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoMeshComponent.cpp, строка 21 · function

```
void FFastGeoMeshComponent::InitializeFromComponent(UActorComponent * Component)
```

AST · строки 21–27

```
23 Вызывает Super::InitializeFromComponent(Component)
25 Объявляет — UMeshComponent* MeshComponent = CastChecked<UMeshComponent>(Component);
26 Записывает в OverrideMaterials значение MeshComponent->OverrideMaterials
```

<a id="sym-243936"></a>

## FFastGeoMeshComponent::GetMaterialSlotsOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoMeshComponent.cpp, строка 30 · function

```
void FFastGeoMeshComponent::GetMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

Передаёт управление FMeshComponentHelper::GetMaterialSlotsOverlayMaterial с аргументами *this, OutMaterialSlotOverlayMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FMeshComponentHelper::GetMaterialSlotsOverlayMaterial(*this, OutMaterialSlotOverlayMaterials)
```

<a id="sym-243937"></a>

## FFastGeoMeshComponent::GetMaterialRelevance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoMeshComponent.cpp, строка 35 · function

```
FMaterialRelevance FFastGeoMeshComponent::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

Возвращает результат FMeshComponentHelper::GetMaterialRelevance с аргументами *this, InShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FMeshComponentHelper::GetMaterialRelevance(*this, InShaderPlatform)
```

<a id="sym-243938"></a>

## FFastGeoPhysicsBodyInstanceOwner::FFastGeoPhysicsBodyInstanceOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 12 · function

```
FFastGeoPhysicsBodyInstanceOwner::FFastGeoPhysicsBodyInstanceOwner()
```

AST · строки 12–16

```
13 Инициализирует — : FChaosUserDefinedEntity(FFastGeoPhysicsBodyInstanceOwner::NAME_FastGeoPhysicsBodyInstanceOwner) , OwnerComponent(nullptr)
15 Пустое тело функции.
```

<a id="sym-243939"></a>

## FFastGeoPhysicsBodyInstanceOwner::Uninitialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 18 · function

```
void FFastGeoPhysicsBodyInstanceOwner::Uninitialize()
```

Передаёт управление Initialize с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Initialize(nullptr)
```

<a id="sym-243940"></a>

## FFastGeoPhysicsBodyInstanceOwner::Initialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 23 · function

```
void FFastGeoPhysicsBodyInstanceOwner::Initialize(FFastGeoPrimitiveComponent * InOwnerComponent)
```

AST · строки 23–30

```
25 Записывает в OwnerComponent значение InOwnerComponent
26 Объявляет — UFastGeoContainer* NewContainer = OwnerComponent ? OwnerComponent->GetOwnerContainer() : nullptr;
27 Вызывает check(!OwnerComponent || NewContainer)
28 Вызывает check(OwnerContainer.IsExplicitlyNull() || !NewContainer || OwnerContainer == NewContainer)
29 Записывает в OwnerContainer значение NewContainer
```

<a id="sym-243941"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetOwnerObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 32 · function

```
TWeakObjectPtr<UObject> FFastGeoPhysicsBodyInstanceOwner::GetOwnerObject()
```

AST · строки 32–35

```
34 Возвращает OwnerContainer
```

<a id="sym-243942"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 37 · function

```
IPhysicsBodyInstanceOwner * FFastGeoPhysicsBodyInstanceOwner::GetPhysicsBodyInstanceOwner(FChaosUserDefinedEntity * InUserDefinedEntity)
```

AST · строки 37–46

```
39 Если (InUserDefinedEntity && InUserDefinedEntity->GetEntityTypeName() == NAME_FastGeoPhysicsBodyInstanceOwner)
41   Объявляет — FFastGeoPhysicsBodyInstanceOwner* FastGeoPhysicsBodyInstanceOwner = static_cast<FFastGeoPhysicsBodyInstanceOwner*>(InUserDefinedEntity);
42   Вызывает check(FastGeoPhysicsBodyInstanceOwner->GetOwnerObject().IsValid())
43   Возвращает FastGeoPhysicsBodyInstanceOwner
45 Возвращает nullptr
```

<a id="sym-243943"></a>

## FFastGeoPhysicsBodyInstanceOwner::FromPhysicsObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 48 · function

```
const FFastGeoPhysicsBodyInstanceOwner * FFastGeoPhysicsBodyInstanceOwner::FromPhysicsObject(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

AST · строки 48–61

```
50 Если (PhysicsObject)
52   Объявляет — FLockedReadPhysicsObjectExternalInterface PhysicsObjectInterface = FPhysicsObjectExternalInterface::LockRead(PhysicsObject);
53   Объявляет — FChaosUserDefinedEntity* UserDefinedEntity = PhysicsObjectInterface->GetUserDefinedEntity(PhysicsObject);
54   Если (UserDefinedEntity && UserDefinedEntity->GetEntityTypeName() == NAME_FastGeoPhysicsBodyInstanceOwner)
56     Вызывает check(UserDefinedEntity->GetOwnerObject().IsValid())
57     Возвращает static_cast<const FFastGeoPhysicsBodyInstanceOwner*>(UserDefinedEntity)
60 Возвращает nullptr
```

<a id="sym-243944"></a>

## FFastGeoPhysicsBodyInstanceOwner::FromHitResult

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 63 · function

```
const FFastGeoPhysicsBodyInstanceOwner * FFastGeoPhysicsBodyInstanceOwner::FromHitResult(const FHitResult & HitResult)
```

AST · строки 63–70

```
65 Если (HitResult.PhysicsObject && HitResult.PhysicsObjectOwner.IsValid())
67   Возвращает FromPhysicsObject(HitResult.PhysicsObject)
69 Возвращает nullptr
```

<a id="sym-243945"></a>

## FFastGeoPhysicsBodyInstanceOwner::FromOverlapResult

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 72 · function

```
const FFastGeoPhysicsBodyInstanceOwner * FFastGeoPhysicsBodyInstanceOwner::FromOverlapResult(const FOverlapResult & OverlapResult)
```

AST · строки 72–79

```
74 Если (OverlapResult.PhysicsObject && OverlapResult.PhysicsObjectOwner.IsValid())
76   Возвращает FromPhysicsObject(OverlapResult.PhysicsObject)
78 Возвращает nullptr
```

<a id="sym-243946"></a>

## FFastGeoPhysicsBodyInstanceOwner::IsStaticPhysics

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 81 · function

```
bool FFastGeoPhysicsBodyInstanceOwner::IsStaticPhysics() const
```

AST · строки 81–85

```
83 Вызывает check(OwnerContainer.IsValid())
84 Возвращает OwnerComponent->IsStaticPhysics()
```

<a id="sym-243947"></a>

## FFastGeoPhysicsBodyInstanceOwner::IsMultiBodyOverlap

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 87 · function

```
bool FFastGeoPhysicsBodyInstanceOwner::IsMultiBodyOverlap() const
```

AST · строки 87–91

```
89 Вызывает check(OwnerContainer.IsValid())
90 Возвращает OwnerComponent->IsMultiBodyOverlap()
```

<a id="sym-243948"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetSourceObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 93 · function

```
UObject * FFastGeoPhysicsBodyInstanceOwner::GetSourceObject() const
```

AST · строки 93–97

```
95 Вызывает check(OwnerContainer.IsValid())
96 Возвращает OwnerComponent->GetSourceObject()
```

<a id="sym-243949"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 99 · function

```
FTransform FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerTransform() const
```

AST · строки 99–103

```
101 Вызывает check(OwnerContainer.IsValid())
102 Возвращает OwnerComponent->GetComponentTransform()
```

<a id="sym-243950"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetCollisionObjectType

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 105 · function

```
ECollisionChannel FFastGeoPhysicsBodyInstanceOwner::GetCollisionObjectType() const
```

AST · строки 105–109

```
107 Вызывает check(OwnerContainer.IsValid())
108 Возвращает OwnerComponent->GetCollisionObjectType()
```

<a id="sym-243951"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetCollisionEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 111 · function

```
ECollisionEnabled::Type FFastGeoPhysicsBodyInstanceOwner::GetCollisionEnabled() const
```

AST · строки 111–115

```
113 Вызывает check(OwnerContainer.IsValid())
114 Возвращает OwnerComponent->GetCollisionEnabled()
```

<a id="sym-243952"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetCollisionResponseToChannel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 117 · function

```
ECollisionResponse FFastGeoPhysicsBodyInstanceOwner::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

AST · строки 117–121

```
119 Вызывает check(OwnerContainer.IsValid())
120 Возвращает OwnerComponent->GetCollisionResponseToChannel(Channel)
```

<a id="sym-243953"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsObjectById

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 123 · function

```
Chaos::FPhysicsObject * FFastGeoPhysicsBodyInstanceOwner::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

AST · строки 123–127

```
125 Вызывает check(OwnerContainer.IsValid())
126 Возвращает OwnerComponent->GetPhysicsObjectById(Id)
```

<a id="sym-243954"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetAllPhysicsObjects

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 129 · function

```
TArray<Chaos::FPhysicsObject * > FFastGeoPhysicsBodyInstanceOwner::GetAllPhysicsObjects() const
```

AST · строки 129–133

```
131 Вызывает check(OwnerContainer.IsValid())
132 Возвращает OwnerComponent->GetAllPhysicsObjects()
```

<a id="sym-243955"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetBodyInstance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 135 · function

```
FBodyInstance * FFastGeoPhysicsBodyInstanceOwner::GetBodyInstance(FName BoneName,bool bGetWelded,int32 Index) const
```

AST · строки 135–139

```
137 Вызывает check(OwnerContainer.IsValid())
138 Возвращает OwnerComponent->GetBodyInstance(BoneName, bGetWelded, Index)
```

<a id="sym-243956"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsMaterialOverride

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 141 · function

```
UPhysicalMaterial * FFastGeoPhysicsBodyInstanceOwner::GetPhysicsMaterialOverride() const
```

AST · строки 141–145

```
143 Вызывает check(OwnerContainer.IsValid())
144 Возвращает OwnerComponent->GetPhysicsMaterialOverride()
```

<a id="sym-243957"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsMaterialBase

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 147 · function

```
UMaterialInterface * FFastGeoPhysicsBodyInstanceOwner::GetPhysicsMaterialBase() const
```

AST · строки 147–155

```
149 Вызывает check(OwnerContainer.IsValid())
150 Если (FFastGeoMeshComponent* MeshComponent = OwnerComponent->CastTo<FFastGeoMeshComponent>())
152   Возвращает MeshComponent->GetMaterial(0)
154 Возвращает nullptr
```

<a id="sym-243958"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetNumMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 157 · function

```
int32 FFastGeoPhysicsBodyInstanceOwner::GetNumMaterials() const
```

AST · строки 157–161

```
159 Вызывает check(OwnerContainer.IsValid())
160 Возвращает OwnerComponent->GetNumMaterials()
```

<a id="sym-243959"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 163 · function

```
UMaterialInterface * FFastGeoPhysicsBodyInstanceOwner::GetMaterial(int32 Index) const
```

AST · строки 163–167

```
165 Вызывает check(OwnerContainer.IsValid())
166 Возвращает OwnerComponent->GetMaterial(Index)
```

<a id="sym-243960"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsBodySetup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 169 · function

```
UBodySetup * FFastGeoPhysicsBodyInstanceOwner::GetPhysicsBodySetup() const
```

AST · строки 169–173

```
171 Вызывает check(OwnerContainer.IsValid())
172 Возвращает OwnerComponent->GetBodySetup()
```

<a id="sym-243961"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetSourceObjectOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 175 · function

```
UObject * FFastGeoPhysicsBodyInstanceOwner::GetSourceObjectOwner() const
```

AST · строки 175–179

```
177 Вызывает check(OwnerContainer.IsValid())
178 Возвращает OwnerComponent->GetOwner()
```

<a id="sym-243962"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerSocketTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 181 · function

```
FTransform FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerSocketTransform(FName InSocketName) const
```

AST · строки 181–184

```
183 Возвращает FTransform::Identity
```

<a id="sym-243963"></a>

## FFastGeoPhysicsBodyInstanceOwner::IsPhysicsOwnerMovable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 186 · function

```
bool FFastGeoPhysicsBodyInstanceOwner::IsPhysicsOwnerMovable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–190

```
189 Возвращает false
```

<a id="sym-243964"></a>

## FFastGeoPhysicsBodyInstanceOwner::IsPhysicsOwnerSimulatingPhysics

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 192 · function

```
bool FFastGeoPhysicsBodyInstanceOwner::IsPhysicsOwnerSimulatingPhysics() const
```

AST · строки 192–196

```
194 Вызывает check(OwnerContainer.IsValid())
195 Возвращает OwnerComponent->BodyInstance.IsInstanceSimulatingPhysics()
```

<a id="sym-243965"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerVelocity

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 198 · function

```
FVector FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerVelocity() const
```

AST · строки 198–202

```
201 Возвращает FVector::ZeroVector
```

<a id="sym-243966"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerAttachmentRoot

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 204 · function

```
UObject * FFastGeoPhysicsBodyInstanceOwner::GetPhysicsOwnerAttachmentRoot() const
```

AST · строки 204–208

```
206 Вызывает check(OwnerContainer.IsValid())
207 Возвращает OwnerComponent->GetSourceObject()
```

<a id="sym-243967"></a>

## FFastGeoPhysicsBodyInstanceOwner::IsPhysicsObjectWorldGeometry

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 210 · function

```
bool FFastGeoPhysicsBodyInstanceOwner::IsPhysicsObjectWorldGeometry() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 210–213

```
212 Возвращает true
```

<a id="sym-243968"></a>

## FFastGeoPhysicsBodyInstanceOwner::DoesSocketExistOnPhysicsOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 215 · function

```
bool FFastGeoPhysicsBodyInstanceOwner::DoesSocketExistOnPhysicsOwner(FName InSocketName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–218

```
217 Возвращает false
```

<a id="sym-243969"></a>

## FFastGeoPhysicsBodyInstanceOwner::GetWalkableSlopeOverride

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPhysicsBodyInstanceOwner.cpp, строка 220 · function

```
const FWalkableSlopeOverride & FFastGeoPhysicsBodyInstanceOwner::GetWalkableSlopeOverride() const
```

Границы Ctags · строки 220–224

```
222 Вызывает check(OwnerContainer.IsValid())
223 Возвращает OwnerComponent->BodyInstance.GetWalkableSlopeOverride()
```

<a id="sym-243970"></a>

## FFastGeoPointLightComponentBase::FFastGeoPointLightComponentBase

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPointLightComponent.cpp, строка 12 · function

```
FFastGeoPointLightComponentBase::FFastGeoPointLightComponentBase(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 12–15

```
13 Инициализирует — : Super(InComponentIndex, InType)
14 Пустое тело функции.
```

<a id="sym-243971"></a>

## FFastGeoPointLightComponentBase::ShouldComponentAddToRenderScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPointLightComponent.cpp, строка 17 · function

```
bool FFastGeoPointLightComponentBase::ShouldComponentAddToRenderScene() const
```

AST · строки 17–20

```
19 Возвращает Super::ShouldComponentAddToRenderScene() && IsPointLightSupported()
```

<a id="sym-243972"></a>

## FFastGeoPointLightComponentBase::IsPointLightSupported

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPointLightComponent.cpp, строка 22 · function

```
bool FFastGeoPointLightComponentBase::IsPointLightSupported() const
```

AST · строки 22–34

```
24 Объявляет — const FPointLightSceneProxyDesc& SceneProxyDesc = GetPointLightSceneProxyDesc();
25 Если (GMaxRHIFeatureLevel <= ERHIFeatureLevel::ES3_1 && SceneProxyDesc.bMovable)
27   Если (!IsMobileDeferredShadingEnabled(GMaxRHIShaderPlatform))
30     Возвращает MobileForwardEnableLocalLights(GMaxRHIShaderPlatform)
33 Возвращает true
```

<a id="sym-243973"></a>

## FFastGeoPointLightComponentBase::ShouldPrecachePSOs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPointLightComponent.cpp, строка 37 · function

```
bool FFastGeoPointLightComponentBase::ShouldPrecachePSOs() const
```

AST · строки 37–40

```
39 Возвращает Super::ShouldPrecachePSOs() && IsPointLightSupported()
```

<a id="sym-243974"></a>

## FFastGeoPointLightComponent::FFastGeoPointLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPointLightComponent.cpp, строка 45 · function

```
FFastGeoPointLightComponent::FFastGeoPointLightComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 45–48

```
46 Инициализирует — : Super(InComponentIndex, InType)
47 Пустое тело функции.
```

<a id="sym-243975"></a>

## FFastGeoPointLightComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPointLightComponent.cpp, строка 51 · function

```
void FFastGeoPointLightComponent::InitializeFromComponent(UActorComponent * Component)
```

AST · строки 51–58

```
53 Вызывает Super::InitializeFromComponent(Component)
55 Объявляет — UPointLightComponent* PointLightComponent = CastChecked<UPointLightComponent>(Component);
56 Записывает в SceneProxyDesc значение UPointLightComponent::BuildSceneProxyDesc(*PointLightComponent)
57 Записывает в SceneProxyDesc.LightComponent значение nullptr
```

<a id="sym-243976"></a>

## FFastGeoPointLightComponent::CreateTypedSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPointLightComponent.cpp, строка 61 · function

```
FLightSceneProxy * FFastGeoPointLightComponent::CreateTypedSceneProxy()
```

AST · строки 61–65

```
63 Вызывает check(SceneProxyDesc.SceneInterface == GetScene())
64 Возвращает new FPointLightSceneProxy(SceneProxyDesc)
```

<a id="sym-243977"></a>

## FFastGeoPrimitiveComponent::FFastGeoPrimitiveComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 35 · function

```
FFastGeoPrimitiveComponent::FFastGeoPrimitiveComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 35–40

```
36 Инициализирует — : Super(InComponentIndex, InType) , LocalBounds(ForceInit) , WorldBounds(ForceInit)
39 Пустое тело функции.
```

<a id="sym-243978"></a>

## FFastGeoPrimitiveComponent::FFastGeoPrimitiveComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 42 · function

```
FFastGeoPrimitiveComponent::FFastGeoPrimitiveComponent(const FFastGeoPrimitiveComponent & Other)
```

AST · строки 42–61

```
43 Инициализирует — : Super(Other) , LocalBounds(Other.LocalBounds) , WorldBounds(Other.WorldBounds) , bIsVisible(Other.bIsVisible) , bStaticWhenNotMoveable(Other.bStaticWhenNotMoveable) , bFillCollisionUnderneathForNavmesh(Other.bFillCollisionUnderneathForNavmesh) , bRasterizeAsFilledConvexVolume(Other.bRasterizeAsFilledConvexVolume) , bCanEverAffectNavigation(Other.bCanEverAffectNavigation) , bMultiBodyOverlap(Other.bMultiBodyOverlap) , SurrogateComponentDescriptorIndex(Other.SurrogateComponentDescriptorIndex) , CustomPrimitiveData(Other.CustomPrimitiveData) , bHasCustomNavigableGeometry(Other.bHasCustomNavigableGeometry) , BodyInstance(Other.BodyInstance) , RuntimeVirtualTextures(Other.RuntimeVirtualTextures) , BodyInstanceOwner() , PrimitiveSceneData() , AsyncTermBodyPayload()
60 Пустое тело функции.
```

<a id="sym-243979"></a>

## FFastGeoPrimitiveComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 63 · function

```
void FFastGeoPrimitiveComponent::Serialize(FArchive & Ar)
```

AST · строки 63–175

```
65 Вызывает Super::Serialize(Ar)
68 Операция — Ar << LocalBounds
69 Операция — Ar << WorldBounds
70 Вызывает FArchive_Serialize_BitfieldBool(Ar, bIsVisible)
71 Вызывает FArchive_Serialize_BitfieldBool(Ar, bStaticWhenNotMoveable)
72 Вызывает FArchive_Serialize_BitfieldBool(Ar, bFillCollisionUnderneathForNavmesh)
73 Вызывает FArchive_Serialize_BitfieldBool(Ar, bRasterizeAsFilledConvexVolume)
74 Вызывает FArchive_Serialize_BitfieldBool(Ar, bCanEverAffectNavigation)
75 Вызывает FArchive_Serialize_BitfieldBool(Ar, bMultiBodyOverlap)
76 Операция — Ar << SurrogateComponentDescriptorIndex
77 Операция — Ar << CustomPrimitiveData.Data
78 Операция — Ar << bHasCustomNavigableGeometry
79 Операция — Ar << RuntimeVirtualTextures
82 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
83 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.CastShadow)
84 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bReceivesDecals)
85 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bOnlyOwnerSee)
86 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bOwnerNoSee)
87 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bUseViewOwnerDepthPriorityGroup)
88 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bVisibleInReflectionCaptures)
89 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bVisibleInRealTimeSkyCaptures)
90 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bVisibleInRayTracing)
91 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bVisibleInReflections)
92 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bRenderInDepthPass)
93 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bRenderInMainPass)
94 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bTreatAsBackgroundForOcclusion)
95 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCastDynamicShadow)
96 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCastStaticShadow)
97 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bEmissiveLightSource)
98 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bAffectDynamicIndirectLighting)
99 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bAffectIndirectLightingWhileHidden)
100 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bAffectDistanceFieldLighting)
101 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCastVolumetricTranslucentShadow)
102 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCastContactShadow)
103 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCastHiddenShadow)
104 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCastShadowAsTwoSided)
105 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bSelfShadowOnly)
106 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCastInsetShadow)
107 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCastCinematicShadow)
108 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCastFarShadow)
109 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bLightAttachmentsAsGroup)
110 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bSingleSampleShadowFromStationaryLights)
111 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bUseAsOccluder)
112 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bHasPerInstanceHitProxies)
113 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bReceiveMobileCSMShadows)
114 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bRenderCustomDepth)
115 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bVisibleInSceneCaptureOnly)
116 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bHiddenInSceneCapture)
117 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bForceMipStreaming)
118 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bRayTracingFarField)
119 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bHoldout)
120 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bIsFirstPerson)
121 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bIsFirstPersonWorldSpaceRepresentation)
122 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCollisionEnabled)
123 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bIsHidden)
124 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bSupportsWorldPositionOffsetVelocity)
125 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bIsInstancedStaticMesh)
126 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bHasStaticLighting)
127 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bHasValidSettingsForStaticLighting)
128 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bIsPrecomputedLightingValid)
129 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bShadowIndirectOnly)
130 Операция — Ar << SceneProxyDesc.Mobility
131 Операция — Ar << SceneProxyDesc.TranslucencySortPriority
132 Операция — Ar << SceneProxyDesc.TranslucencySortDistanceOffset
133 Операция — Ar << SceneProxyDesc.LightmapType
134 Операция — Ar << SceneProxyDesc.ViewOwnerDepthPriorityGroup
135 Операция — Ar << SceneProxyDesc.CustomDepthStencilValue
136 Операция — Ar << SceneProxyDesc.CustomDepthStencilWriteMask
137 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.LightingChannels.bChannel0)
138 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.LightingChannels.bChannel1)
139 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.LightingChannels.bChannel2)
140 Операция — Ar << SceneProxyDesc.RayTracingGroupCullingPriority
141 Операция — Ar << SceneProxyDesc.IndirectLightingCacheQuality
142 Операция — Ar << SceneProxyDesc.ShadowCacheInvalidationBehavior
143 Операция — Ar << SceneProxyDesc.DepthPriorityGroup
144 Операция — Ar << SceneProxyDesc.VirtualTextureLodBias
145 Операция — Ar << SceneProxyDesc.VirtualTextureCullMips
146 Операция — Ar << SceneProxyDesc.VirtualTextureMinCoverage
147 Операция — Ar << SceneProxyDesc.VisibilityId
148 Операция — Ar << SceneProxyDesc.CachedMaxDrawDistance
149 Операция — Ar << SceneProxyDesc.MinDrawDistance
150 Операция — Ar << SceneProxyDesc.BoundsScale
151 Операция — Ar << SceneProxyDesc.RayTracingGroupId
152 Операция — Ar << SceneProxyDesc.VirtualTextureRenderPassType
153 Операция — Ar << SceneProxyDesc.VirtualTextureMainPassMaxDrawDistance
157 Если (Ar.IsLoading())
159   Вызывает BodyInstance.~FBodyInstance()
160   Вызывает FMemory::Memzero(&BodyInstance, sizeof(FBodyInstance))
161   Операция — new (&BodyInstance) FBodyInstance()
165 Если (SceneProxyDesc.bCollisionEnabled)
167   Вызывает FBodyInstance::StaticStruct()->SerializeItem(Ar, &BodyInstance, nullptr)
168   Операция — Ar << BodyInstance.InstanceBodyIndex
171 Если (Ar.IsLoading() && !UFastGeoWorldSubsystem::ShouldAllowSurrogateComponents())
173   Записывает в BodyInstance.InstanceBodyIndex значение INDEX_NONE
```

<a id="sym-243980"></a>

## FFastGeoPrimitiveComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 179 · function

```
void FFastGeoPrimitiveComponent::InitializeFromComponent(UActorComponent * Component)
```

AST · строки 179–202

```
181 Вызывает Super::InitializeFromComponent(Component)
184 Объявляет — UPrimitiveComponent* PrimitiveComponent = CastChecked<UPrimitiveComponent>(Component);
185 Записывает в bIsVisible значение PrimitiveComponent->IsVisible()
186 Записывает в bStaticWhenNotMoveable значение PrimitiveComponent->GetStaticWhenNotMoveable()
187 Записывает в bFillCollisionUnderneathForNavmesh значение PrimitiveComponent->bFillCollisionUnderneathForNavmesh
188 Записывает в bRasterizeAsFilledConvexVolume значение PrimitiveComponent->bRasterizeAsFilledConvexVolume
189 Записывает в bCanEverAffectNavigation значение PrimitiveComponent->CanEverAffectNavigation()
190 Записывает в bMultiBodyOverlap значение PrimitiveComponent->bMultiBodyOverlap
191 Записывает в SurrogateComponentDescriptorIndex значение INDEX_NONE
192 Записывает в CustomPrimitiveData значение PrimitiveComponent->GetCustomPrimitiveData()
193 Записывает в bHasCustomNavigableGeometry значение PrimitiveComponent->bHasCustomNavigableGeometry
194 Вызывает BodyInstance.CopyBodyInstancePropertiesFrom(&PrimitiveComponent->BodyInstance)
195 Записывает в RuntimeVirtualTextures значение PrimitiveComponent->GetRuntimeVirtualTextures()
198 Вызывает InitializeSceneProxyDescFromComponent(Component)
201 Вызывает ResetSceneProxyDescUnsupportedProperties()
```

<a id="sym-243981"></a>

## FFastGeoPrimitiveComponent::ResetSceneProxyDescUnsupportedProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 204 · function

```
void FFastGeoPrimitiveComponent::ResetSceneProxyDescUnsupportedProperties()
```

AST · строки 204–238

```
207 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
208 Записывает в SceneProxyDesc.bLevelInstanceEditingState значение false
209 Записывает в SceneProxyDesc.bSelectable значение false
210 Записывает в SceneProxyDesc.bUseEditorCompositing значение false
211 Записывает в SceneProxyDesc.bIsBeingMovedByEditor значение false
212 Записывает в SceneProxyDesc.bSelected значение false
213 Записывает в SceneProxyDesc.bIndividuallySelected значение false
214 Записывает в SceneProxyDesc.bShouldRenderSelected значение false
215 Записывает в SceneProxyDesc.bWantsEditorEffects значение false
216 Записывает в SceneProxyDesc.bIsHiddenEd значение false
217 Записывает в SceneProxyDesc.bIsOwnerEditorOnly значение false
218 Записывает в SceneProxyDesc.bIsOwnedByFoliage значение false
219 Записывает в SceneProxyDesc.HiddenEditorViews значение 0
220 Записывает в SceneProxyDesc.OverlayColor значение FColor(EForceInit::ForceInitToZero)
221 Записывает в SceneProxyDesc.Component значение nullptr
224 Записывает в SceneProxyDesc.ComponentId значение FPrimitiveComponentId()
225 Записывает в SceneProxyDesc.StatId значение TStatId()
226 Записывает в SceneProxyDesc.Owner значение nullptr
227 Записывает в SceneProxyDesc.World значение nullptr
228 Записывает в SceneProxyDesc.CustomPrimitiveData значение nullptr
229 Записывает в SceneProxyDesc.Scene значение nullptr
230 Записывает в SceneProxyDesc.PrimitiveComponentInterface значение nullptr
231 Записывает в SceneProxyDesc.FeatureLevel значение ERHIFeatureLevel::Num
232 Записывает в SceneProxyDesc.RuntimeVirtualTextures значение TArrayView<URuntimeVirtualTexture*>()
233 Записывает в SceneProxyDesc.bIsVisible значение false
234 Записывает в SceneProxyDesc.bUsePSOPrecacheFallbackMaterial значение false
235 Ветка препроцессора — #if MESH_DRAW_COMMAND_STATS
236   Записывает в SceneProxyDesc.MeshDrawCommandStatsCategory значение NAME_None
```

<a id="sym-243982"></a>

## FFastGeoPrimitiveComponent::IsDrawnInGame

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 241 · function

```
bool FFastGeoPrimitiveComponent::IsDrawnInGame() const
```

AST · строки 241–246

```
245 Возвращает GetSceneProxyDesc().bIsVisible && !GetSceneProxyDesc().bIsHidden
```

<a id="sym-243983"></a>

## FFastGeoPrimitiveComponent::GetMobility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 248 · function

```
EComponentMobility::Type FFastGeoPrimitiveComponent::GetMobility() const
```

AST · строки 248–251

```
250 Возвращает GetSceneProxyDesc().Mobility
```

<a id="sym-243984"></a>

## FFastGeoPrimitiveComponent::UpdateVisibility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 253 · function

```
void FFastGeoPrimitiveComponent::UpdateVisibility()
```

AST · строки 253–262

```
256 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
257 Записывает в SceneProxyDesc.bIsVisible значение bIsVisible && GetOwnerComponentCluster()->IsVisible()
258 Ветка препроцессора — #if !UE_BUILD_SHIPPING
259   Записывает в SceneProxyDesc.bIsVisible значение SceneProxyDesc.bIsVisible && UFastGeoWorldSubsystem::IsFastGeoVisible()
261 Записывает в SceneProxyDesc.bIsVisibleEditor значение SceneProxyDesc.bIsVisible
```

<a id="sym-243985"></a>

## FFastGeoPrimitiveComponent::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 264 · function

```
void FFastGeoPrimitiveComponent::InitializeSceneProxyDescDynamicProperties()
```

AST · строки 264–301

```
266 Вызывает check(GetWorld())
267 Вызывает check(GetScene())
269 Ветка препроцессора — #if WITH_EDITOR
270   Вызывает ResetSceneProxyDescUnsupportedProperties()
274 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
275 Записывает в SceneProxyDesc.ComponentId значение GetPrimitiveSceneId()
276 Объявляет — UObject const* AdditionalStatObjectPtr = AdditionalStatObject();
277 Записывает в SceneProxyDesc.StatId значение AdditionalStatObjectPtr ? AdditionalStatObjectPtr->GetStatID(true) : TStatId()
278 Записывает в SceneProxyDesc.Owner значение GetOwnerContainer()
279 Ветка препроцессора — #if !WITH_STATE_STREAM
280   Записывает в SceneProxyDesc.World значение GetWorld()
282 Записывает в SceneProxyDesc.CustomPrimitiveData значение &CustomPrimitiveData
283 Записывает в SceneProxyDesc.Scene значение GetScene()
284 Ветка препроцессора — #if WITH_EDITOR
285   Записывает в SceneProxyDesc.PrimitiveComponentInterface значение this
287 Записывает в SceneProxyDesc.FeatureLevel значение SceneProxyDesc.Scene->GetFeatureLevel()
288 Объявляет — TArray<URuntimeVirtualTexture*> const& VirtualTextures = GetRuntimeVirtualTextures();
289 Записывает в SceneProxyDesc.RuntimeVirtualTextures значение MakeArrayView(const_cast<URuntimeVirtualTexture**>(VirtualTextures.GetData()), VirtualTextures.Num())
291 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
292   Вызывает SceneProxyDesc.SetPSOPrecacheComponentData(PSOPrecacheComponentData)
295 Ветка препроцессора — #if MESH_DRAW_COMMAND_STATS
296   Объявляет — static FName NAME_FastGeoPrimitiveComponent(TEXT("FastGeoPrimitiveComponent"));
297   Записывает в SceneProxyDesc.MeshDrawCommandStatsCategory значение NAME_FastGeoPrimitiveComponent
299 Вызывает check(SceneProxyDesc.bIsInstancedStaticMesh == (this->IsA<FFastGeoInstancedStaticMeshComponent>() || this->IsA<FFastGeoProceduralISMComponent>()))
300 Вызывает UpdateVisibility()
```

<a id="sym-243986"></a>

## FFastGeoPrimitiveComponent::BuildSceneDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 303 · function

```
FPrimitiveSceneDesc FFastGeoPrimitiveComponent::BuildSceneDesc()
```

AST · строки 303–319

```
305 Вызывает check(GetSceneProxy())
307 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
308 Объявляет — FPrimitiveSceneDesc SceneDesc;
309 Записывает в SceneDesc.SceneProxy значение GetSceneProxy()
310 Записывает в SceneDesc.ProxyDesc значение &SceneProxyDesc
311 Записывает в SceneDesc.PrimitiveSceneData значение &PrimitiveSceneData
312 Записывает в SceneDesc.RenderMatrix значение GetRenderMatrix()
313 Записывает в SceneDesc.AttachmentRootPosition значение GetTransform().GetTranslation()
314 Записывает в SceneDesc.LocalBounds значение LocalBounds
315 Записывает в SceneDesc.Bounds значение GetBounds()
316 Записывает в SceneDesc.Mobility значение SceneProxyDesc.Mobility
318 Возвращает SceneDesc
```

<a id="sym-243987"></a>

## FFastGeoPrimitiveComponent::CreateRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 321 · function

```
void FFastGeoPrimitiveComponent::CreateRenderState(FRegisterComponentContext * Context)
```

AST · строки 321–363

```
323 Если (!ShouldComponentAddToRenderScene())
325   Записывает в ProxyState значение EProxyCreationState::None
326   Завершает вызов без значения
329 Объявляет — FWriteScopeLock WriteLock(*Lock.Get());
331 Вызывает check(ProxyState == EProxyCreationState::None || ProxyState == EProxyCreationState::Delayed)
332 Записывает в ProxyState значение EProxyCreationState::Creating
333 Записывает в bRenderStateDirty значение false
335 Ветка препроцессора — #if WITH_EDITOR
336   Вызывает NotifyRenderStateChanged()
339 Объявляет — FSceneInterface* Scene = GetScene();
340 Вызывает check(Scene)
342 Объявляет — ESceneProxyCreationError Error;
343 Если (FPrimitiveSceneProxy* SceneProxy = CreateSceneProxy(&Error))
345   Вызывает SceneProxy->SetPrimitiveColor(GetDebugColor())
346   Вызывает check(GetSceneProxy())
347   Объявляет — FPrimitiveSceneDesc Desc = BuildSceneDesc();
348   Вызывает Scene->AddPrimitive(&Desc)
350   Записывает в ProxyState значение EProxyCreationState::Created
351   Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
352     Записывает в bCreatedWithPSOFallbackMaterial значение GetSceneProxyDesc().bUsePSOPrecacheFallbackMaterial
355 Иначе
355   Если (Error == ESceneProxyCreationError::WaitingPSOs)
357     Записывает в ProxyState значение EProxyCreationState::Delayed
359   Иначе
361     Записывает в ProxyState значение EProxyCreationState::None
```

<a id="sym-243988"></a>

## FFastGeoPrimitiveComponent::GetName

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 365 · function

```
FString FFastGeoPrimitiveComponent::GetName() const
```

AST · строки 365–368

```
367 Возвращает GetNameSafe(GetOwnerContainer())
```

<a id="sym-243989"></a>

## FFastGeoPrimitiveComponent::GetFullName

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 370 · function

```
FString FFastGeoPrimitiveComponent::GetFullName() const
```

AST · строки 370–373

```
372 Возвращает GetFullNameSafe(GetOwnerContainer())
```

<a id="sym-243990"></a>

## FFastGeoPrimitiveComponent::DestroyRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 375 · function

```
void FFastGeoPrimitiveComponent::DestroyRenderState(FFastGeoDestroyRenderStateContext * Context)
```

AST · строки 375–405

```
377 Объявляет — FWriteScopeLock WriteLock(*Lock.Get());
378 Если (GetSceneProxy())
380   Объявляет — FSceneInterface* Scene = GetScene();
381   Вызывает check(Scene)
383   Вызывает check(ProxyState == EProxyCreationState::Created)
385   Вызывает FFastGeoDestroyRenderStateContext::DestroyProxy(Context, GetSceneProxy(), Scene)
387   Записывает в PrimitiveSceneData.SceneProxy значение nullptr
389   Записывает в ProxyState значение EProxyCreationState::None
391   Записывает в bRenderStateDirty значение false
392   Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
393     Записывает в bCreatedWithPSOFallbackMaterial значение false
396   Ветка препроцессора — #if WITH_EDITOR
397     Вызывает NotifyRenderStateChanged()
400 Иначе
402   Вызывает check(ProxyState == EProxyCreationState::None || ProxyState == EProxyCreationState::Delayed)
403   Записывает в ProxyState значение EProxyCreationState::None
```

<a id="sym-243991"></a>

## FFastGeoPrimitiveComponent::NotifyRenderStateChanged

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 408 · function

```
void FFastGeoPrimitiveComponent::NotifyRenderStateChanged()
```

Передаёт управление FObjectCacheEventSink::NotifyRenderStateChanged_Concurrent с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает FObjectCacheEventSink::NotifyRenderStateChanged_Concurrent(this)
```

<a id="sym-243992"></a>

## FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 414 · function

```
void FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsState()
```

AST · строки 414–470

```
416 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsState)
418 Вызывает Super::OnAsyncCreatePhysicsState()
421 Если (!BodyInstance.IsValidBodyInstance())
423   Если (UBodySetup* BodySetup = GetBodySetup())
426     Объявляет — FTransform BodyTransform = WorldTransform;
430     Объявляет — const FVector BodyScale = BodyTransform.GetScale3D();
431     Если (BodyScale.IsNearlyZero())
433       Вызывает BodyTransform.SetScale3D(FVector(UE_KINDA_SMALL_NUMBER))
435     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
436       Если ((BodyInstance.GetCollisionEnabled() != ECollisionEnabled::NoCollision) && (FMath::IsNearlyZero(BodyScale.X) || FMath::IsNearlyZero(BodyScale.Y) || FMath::IsNearlyZero(BodyScale.Z)))
438         Вызывает UE_LOGF(LogFastGeoStreaming, Warning, "Scale for FastGeoPrimitiveComponent has a component set to zero, which will result in a bad body instance. Scale:%ls", *BodyScale.ToString())
441         Вызывает BodyTransform.SetScale3D(FVector( FMath::IsNearlyZero(BodyScale.X) ? UE_KINDA_SMALL_NUMBER : BodyScale.X, FMath::IsNearlyZero(BodyScale.Y) ? UE_KINDA_SMALL_NUMBER : BodyScale.Y, FMath::IsNearlyZero(BodyScale.Z) ? UE_KINDA_SMALL_NUMBER : BodyScale.Z ))
450     Вызывает BodyInstanceOwner.Initialize(this)
452     Объявляет — UFastGeoSurrogateComponent* SurrogateComponent = GetSurrogateComponent();
454     Вызывает check(!SurrogateComponent || FFastGeoSurrogateBodyInstanceIndex::IsEncoded(BodyInstance.InstanceBodyIndex))
457     Вызывает BodyInstance.InitBody(BodySetup, BodyTransform, SurrogateComponent, GetPhysicsScene(), FInitBodySpawnParams(IsStaticPhysics(), /*bPhysicsTypeDeterminesSimulation*/false), &BodyInstanceOwner)
460     Если (Chaos::FSingleParticlePhysicsProxy* ProxyHandle = BodyInstance.GetPhysicsActor())
462       Если (Chaos::FPhysicsObject* PhysicsObject = BodyInstance.IsValidBodyInstance() ? BodyInstance.GetPhysicsActor()->GetPhysicsObject() : nullptr)
464         Объявляет — TArrayView<Chaos::FPhysicsObject*> PhysicsObjects(&PhysicsObject, 1);
465         Вызывает FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects)->SetUserDefinedEntity(PhysicsObjects, &BodyInstanceOwner)
```

<a id="sym-243993"></a>

## FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 472 · function

```
void FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsStateBegin_GameThread()
```

AST · строки 472–479

```
474 Вызывает check(!AsyncTermBodyPayload.IsSet())
475 Записывает в AsyncTermBodyPayload значение BodyInstance.StartAsyncTermBody_GameThread()
476 Вызывает check(!BodyInstance.IsValidBodyInstance())
478 Вызывает Super::OnAsyncDestroyPhysicsStateBegin_GameThread()
```

<a id="sym-243994"></a>

## FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 481 · function

```
void FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsStateEnd_GameThread()
```

AST · строки 481–487

```
483 Вызывает Super::OnAsyncDestroyPhysicsStateEnd_GameThread()
486 Вызывает BodyInstanceOwner.Uninitialize()
```

<a id="sym-243995"></a>

## FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 489 · function

```
void FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsState()
```

AST · строки 489–508

```
491 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoPrimitiveComponent::OnAsyncDestroyPhysicsState)
494 Если (ensure(AsyncTermBodyPayload.IsSet()))
497   Если (Chaos::FPhysicsObject* PhysicsObject = AsyncTermBodyPayload->GetPhysicsActor() ? AsyncTermBodyPayload->GetPhysicsActor()->GetPhysicsObject() : nullptr)
499     Объявляет — TArrayView<Chaos::FPhysicsObject*> PhysicsObjects(&PhysicsObject, 1);
500     Вызывает FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects)->SetUserDefinedEntity(PhysicsObjects, nullptr)
503   Вызывает FBodyInstance::AsyncTermBody(AsyncTermBodyPayload.GetValue())
504   Вызывает AsyncTermBodyPayload.Reset()
507 Вызывает Super::OnAsyncDestroyPhysicsState()
```

<a id="sym-243996"></a>

## FFastGeoPrimitiveComponent::IsRenderStateDirty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 510 · function

```
bool FFastGeoPrimitiveComponent::IsRenderStateDirty() const
```

Возвращает результат Super::IsRenderStateDirty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–513

```
512 Возвращает Super::IsRenderStateDirty()
```

<a id="sym-243997"></a>

## FFastGeoPrimitiveComponent::IsRenderStateCreated

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 515 · function

```
bool FFastGeoPrimitiveComponent::IsRenderStateCreated() const
```

Возвращает результат Super::IsRenderStateCreated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает Super::IsRenderStateCreated()
```

<a id="sym-243998"></a>

## FFastGeoPrimitiveComponent::ShouldComponentAddToRenderScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 520 · function

```
bool FFastGeoPrimitiveComponent::ShouldComponentAddToRenderScene() const
```

AST · строки 520–530

```
522 Если (!Super::ShouldComponentAddToRenderScene())
524   Возвращает false
527 Объявляет — const FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
528 Объявляет — const bool bShouldCreateRenderState = (bIsVisible && !SceneProxyDesc.bIsHidden) || SceneProxyDesc.bCastHiddenShadow || SceneProxyDesc.bAffectIndirectLightingWhileHidden || SceneProxyDesc.bRayTracingFarField;
529 Возвращает bShouldCreateRenderState
```

<a id="sym-243999"></a>

## FFastGeoPrimitiveComponent::ShouldCreateRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 532 · function

```
bool FFastGeoPrimitiveComponent::ShouldCreateRenderState() const
```

Возвращает результат ShouldComponentAddToRenderScene без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает ShouldComponentAddToRenderScene()
```

<a id="sym-244000"></a>

## FFastGeoPrimitiveComponent::IsRegistered

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 537 · function

```
bool FFastGeoPrimitiveComponent::IsRegistered() const
```

AST · строки 537–545

```
540 Если (UFastGeoContainer* Container = GetOwnerContainer(); ensure(Container))
542   Возвращает Container->IsRegistered() || Container->IsRegistering()
544 Возвращает false
```

