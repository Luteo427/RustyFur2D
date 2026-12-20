# Записи 244001–245000

[По модулям](README.md) · [Предыдущий том](symbols-0244.md) · [Следующий том](symbols-0246.md)

<a id="sym-244001"></a>

## FFastGeoPrimitiveComponent::IsUnreachable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 547 · function

```
bool FFastGeoPrimitiveComponent::IsUnreachable() const
```

AST · строки 547–551

```
549 Объявляет — const UObject* OwnerPtr = GetOwnerContainer();
550 Возвращает !OwnerPtr || OwnerPtr->IsUnreachable()
```

<a id="sym-244002"></a>

## FFastGeoPrimitiveComponent::IsStaticMobility

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 553 · function

```
bool FFastGeoPrimitiveComponent::IsStaticMobility() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 553–556

```
555 Возвращает true
```

<a id="sym-244003"></a>

## FFastGeoPrimitiveComponent::IsMipStreamingForced

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 558 · function

```
bool FFastGeoPrimitiveComponent::IsMipStreamingForced() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 558–561

```
560 Возвращает false
```

<a id="sym-244004"></a>

## FFastGeoPrimitiveComponent::GetWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 563 · function

```
UWorld * FFastGeoPrimitiveComponent::GetWorld() const
```

Возвращает результат Super::GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–566

```
565 Возвращает Super::GetWorld()
```

<a id="sym-244005"></a>

## FFastGeoPrimitiveComponent::GetScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 568 · function

```
FSceneInterface * FFastGeoPrimitiveComponent::GetScene() const
```

Возвращает результат Super::GetScene без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает Super::GetScene()
```

<a id="sym-244006"></a>

## FFastGeoPrimitiveComponent::IsFirstPersonRelevant

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 573 · function

```
bool FFastGeoPrimitiveComponent::IsFirstPersonRelevant() const
```

AST · строки 573–576

```
575 Возвращает GetSceneProxyDesc().IsFirstPersonRelevant()
```

<a id="sym-244007"></a>

## FFastGeoPrimitiveComponent::IsCollisionEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 578 · function

```
bool FFastGeoPrimitiveComponent::IsCollisionEnabled() const
```

AST · строки 578–581

```
580 Возвращает GetSceneProxyDesc().bCollisionEnabled
```

<a id="sym-244008"></a>

## FFastGeoPrimitiveComponent::GetSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 583 · function

```
FPrimitiveSceneProxy * FFastGeoPrimitiveComponent::GetSceneProxy() const
```

AST · строки 583–586

```
585 Возвращает PrimitiveSceneData.SceneProxy
```

<a id="sym-244009"></a>

## FFastGeoPrimitiveComponent::MarkRenderStateDirty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 588 · function

```
void FFastGeoPrimitiveComponent::MarkRenderStateDirty()
```

Передаёт управление Super::MarkRenderStateDirty с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 588–591

```
590 Вызывает Super::MarkRenderStateDirty(false)
```

<a id="sym-244010"></a>

## FFastGeoPrimitiveComponent::DestroyRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 593 · function

```
void FFastGeoPrimitiveComponent::DestroyRenderState()
```

Передаёт управление DestroyRenderState с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 593–596

```
595 Вызывает DestroyRenderState(nullptr)
```

<a id="sym-244011"></a>

## FFastGeoPrimitiveComponent::GetTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 598 · function

```
FTransform FFastGeoPrimitiveComponent::GetTransform() const
```

AST · строки 598–601

```
600 Возвращает WorldTransform
```

<a id="sym-244012"></a>

## FFastGeoPrimitiveComponent::GetBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 603 · function

```
const FBoxSphereBounds & FFastGeoPrimitiveComponent::GetBounds() const
```

Границы Ctags · строки 603–606

```
605 Возвращает WorldBounds
```

<a id="sym-244013"></a>

## FFastGeoPrimitiveComponent::GetPrimitiveStats

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 608 · function

```
void FFastGeoPrimitiveComponent::GetPrimitiveStats(FPrimitiveStats & PrimitiveStats) const
```

AST · строки 608–610

```
609 Пустое тело функции.
```

<a id="sym-244014"></a>

## FFastGeoPrimitiveComponent::GetUObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 612 · function

```
UObject * FFastGeoPrimitiveComponent::GetUObject()
```

Возвращает результат GetOwnerContainer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает GetOwnerContainer()
```

<a id="sym-244015"></a>

## FFastGeoPrimitiveComponent::GetUObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 617 · function

```
const UObject * FFastGeoPrimitiveComponent::GetUObject() const
```

Возвращает результат GetOwnerContainer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает GetOwnerContainer()
```

<a id="sym-244016"></a>

## FFastGeoPrimitiveComponent::GetRenderMatrix

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 622 · function

```
FMatrix FFastGeoPrimitiveComponent::GetRenderMatrix() const
```

AST · строки 622–625

```
624 Возвращает GetTransform().ToMatrixWithScale()
```

<a id="sym-244017"></a>

## FFastGeoPrimitiveComponent::GetLastRenderTimeOnScreen

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 627 · function

```
float FFastGeoPrimitiveComponent::GetLastRenderTimeOnScreen() const
```

Возвращает результат PrimitiveSceneData.GetLastRenderTimeOnScreen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 627–630

```
629 Возвращает PrimitiveSceneData.GetLastRenderTimeOnScreen()
```

<a id="sym-244018"></a>

## FFastGeoPrimitiveComponent::SetCollisionEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 632 · function

```
void FFastGeoPrimitiveComponent::SetCollisionEnabled(bool bInCollisionEnabled)
```

AST · строки 632–636

```
634 Объявляет — FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
635 Записывает в SceneProxyDesc.bCollisionEnabled значение bInCollisionEnabled
```

<a id="sym-244019"></a>

## FFastGeoPrimitiveComponent::SetCustomPrimitiveData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 638 · function

```
void FFastGeoPrimitiveComponent::SetCustomPrimitiveData(TConstArrayView<float> InCustomPrimitiveData)
```

AST · строки 638–643

```
641 Записывает в CustomPrimitiveData.Data значение InCustomPrimitiveData.Left(FMath::Min(InCustomPrimitiveData.Num(), FCustomPrimitiveData::NumCustomPrimitiveDataFloats))
642 Вызывает MarkRenderStateDirty()
```

<a id="sym-244020"></a>

## FFastGeoPrimitiveComponent::InitializeDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 645 · function

```
void FFastGeoPrimitiveComponent::InitializeDynamicProperties()
```

AST · строки 645–652

```
647 Вызывает Super::InitializeDynamicProperties()
649 Ветка препроцессора — #if !WITH_EDITOR
650   Вызывает BodyInstance.FixupData(GetOwnerContainer())
```

<a id="sym-244021"></a>

## FFastGeoPrimitiveComponent::UsePSOPrecacheFallbackMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 654 · function

```
bool FFastGeoPrimitiveComponent::UsePSOPrecacheFallbackMaterial() const
```

AST · строки 654–666

```
656 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
658   Если (GetOwnerContainer()->GetWorldSubsystem()->IsWaitingForCompletion())
660     Возвращает false
662   Возвращает PSOPrecacheComponentData.IsPSOPrecaching() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::UseFallbackMaterialUntilPSOPrecached
663   Ветка препроцессора — #else
664     Возвращает false
```

<a id="sym-244022"></a>

## FFastGeoPrimitiveComponent::PrecachePSOs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 668 · function

```
void FFastGeoPrimitiveComponent::PrecachePSOs()
```

AST · строки 668–673

```
670 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
671   Вызывает PrecachePSOs_Concurrent()
```

<a id="sym-244023"></a>

## FFastGeoPrimitiveComponent::CheckPSOPrecachingAndBoostPriority

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 675 · function

```
bool FFastGeoPrimitiveComponent::CheckPSOPrecachingAndBoostPriority(EPSOPrecachePriority NewPSOPrecachePriority)
```

AST · строки 675–690

```
677 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
682   Если (GetOwnerContainer()->GetWorldSubsystem()->IsWaitingForCompletion())
684     Возвращает false
686   Возвращает PSOPrecacheComponentData.CheckPSOPrecachingAndBoostPriority(NewPSOPrecachePriority)
687   Ветка препроцессора — #else
688     Возвращает false
```

<a id="sym-244024"></a>

## FFastGeoPrimitiveComponent::SetupPrecachePSOParams

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 693 · function

```
void FFastGeoPrimitiveComponent::SetupPrecachePSOParams(FPSOPrecacheParams & Params)
```

AST · строки 693–720

```
695 Объявляет — const FPrimitiveSceneProxyDesc& SceneProxyDesc = GetSceneProxyDesc();
697 Записывает в Params.bRenderInMainPass значение SceneProxyDesc.bRenderInMainPass
698 Записывает в Params.bRenderInDepthPass значение SceneProxyDesc.bRenderInDepthPass
699 Записывает в Params.bStaticLighting значение SceneProxyDesc.bHasStaticLighting
700 Записывает в Params.bUsesIndirectLightingCache значение Params.bStaticLighting && SceneProxyDesc.IndirectLightingCacheQuality != ILCQ_Off
701 Записывает в Params.bAffectDynamicIndirectLighting значение SceneProxyDesc.bAffectDynamicIndirectLighting
702 Записывает в Params.bCastShadow значение SceneProxyDesc.CastShadow
705 Записывает в Params.bRenderCustomDepth значение SceneProxyDesc.bRenderInDepthPass
706 Записывает в Params.bCastShadowAsTwoSided значение SceneProxyDesc.bCastShadowAsTwoSided
707 Вызывает Params.SetMobility(SceneProxyDesc.Mobility)
708 Вызывает Params.SetStencilWriteMask(FRendererStencilMaskEvaluation::ToStencilMask(SceneProxyDesc.CustomDepthStencilWriteMask))
710 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
711 Вызывает GetUsedMaterials(UsedMaterials)
712 Перебор — for (const UMaterialInterface* MaterialInterface : UsedMaterials)
714   Если (MaterialInterface && MaterialInterface->IsUsingWorldPositionOffset_Concurrent(GMaxRHIShaderPlatform))
716     Записывает в Params.bAnyMaterialHasWorldPositionOffset значение true
717     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-244025"></a>

## FFastGeoPrimitiveComponent::PrecachePSOs_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 722 · function

```
void FFastGeoPrimitiveComponent::PrecachePSOs_Concurrent()
```

AST · строки 722–756

```
724 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFastGeoPrimitiveComponent::PrecachePSOs_Concurrent)
725 Если (!ShouldPrecachePSOs())
727   Завершает вызов без значения
731 Объявляет — FPSOPrecacheParams PSOPrecacheParams;
732 Вызывает SetupPrecachePSOParams(PSOPrecacheParams)
734 Объявляет — FMaterialInterfacePSOPrecacheParamsList PSOPrecacheDataArray;
735 Вызывает CollectPSOPrecacheData(PSOPrecacheParams, PSOPrecacheDataArray)
737 Объявляет — FGraphEventArray PSOPrecacheCompileEvents;
738 Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs;
739 Вызывает PrecacheMaterialPSOs(PSOPrecacheDataArray, MaterialPSOPrecacheRequestIDs, PSOPrecacheCompileEvents)
741 Объявляет — auto OnPrecacheFinishedGT = [WeakComponent = FWeakFastGeoComponent(this)]() { if (FFastGeoPrimitiveComponent* Component = WeakComponent.Get<FFastGeoPrimitiveComponent>()) { if (UFastGeoContainer* Container = Component->GetOwnerContainer()) { if (Container->GetWorld()) { Container->OnComponentPSOPrecacheCompleted(Component); } } } };
755 Вызывает PSOPrecacheComponentData.SetMaterialPSOPrecacheData(this, MaterialPSOPrecacheRequestIDs, PSOPrecacheCompileEvents, OnPrecacheFinishedGT)
```

<a id="sym-244026"></a>

## FFastGeoPrimitiveComponent::PrecachePSOs_Concurrent::__anonbb25de270102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 742 · function

```
FFastGeoPrimitiveComponent::PrecachePSOs_Concurrent::__anonbb25de270102()
```

Лямбда AST · строки 742–753

```
741 Захват лямбды — [WeakComponent = FWeakFastGeoComponent(this)]
743 Если (FFastGeoPrimitiveComponent* Component = WeakComponent.Get<FFastGeoPrimitiveComponent>())
745   Если (UFastGeoContainer* Container = Component->GetOwnerContainer())
747     Если (Container->GetWorld())
749       Вызывает Container->OnComponentPSOPrecacheCompleted(Component)
```

<a id="sym-244027"></a>

## FFastGeoPrimitiveComponent::GetOwner

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 759 · function

```
UObject * FFastGeoPrimitiveComponent::GetOwner() const
```

Возвращает результат GetOwnerContainer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает GetOwnerContainer()
```

<a id="sym-244028"></a>

## FFastGeoPrimitiveComponent::GetOwnerName

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 764 · function

```
FString FFastGeoPrimitiveComponent::GetOwnerName() const
```

AST · строки 764–767

```
766 Возвращает GetNameSafe(GetOwnerContainer())
```

<a id="sym-244029"></a>

## FFastGeoPrimitiveComponent::CreateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 769 · function

```
FPrimitiveSceneProxy * FFastGeoPrimitiveComponent::CreateSceneProxy()
```

Возвращает результат CreateSceneProxy с аргументами /*OutError*/nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает CreateSceneProxy(/*OutError*/nullptr)
```

<a id="sym-244030"></a>

## FFastGeoPrimitiveComponent::GetStreamingState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 777 · function

```
FRenderAssetOwnerStreamingState & FFastGeoPrimitiveComponent::GetStreamingState() const
```

Границы Ctags · строки 777–780

```
779 Возвращает GFastGeoStreamingStateStub
```

<a id="sym-244031"></a>

## FFastGeoPrimitiveComponent::GetComponentLevel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 782 · function

```
ULevel * FFastGeoPrimitiveComponent::GetComponentLevel() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 782–785

```
784 Возвращает nullptr
```

<a id="sym-244032"></a>

## FFastGeoPrimitiveComponent::GetLODParentPrimitive

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 787 · function

```
IPrimitiveComponent * FFastGeoPrimitiveComponent::GetLODParentPrimitive() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 787–790

```
789 Возвращает nullptr
```

<a id="sym-244033"></a>

## FFastGeoPrimitiveComponent::GetMinDrawDistance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 792 · function

```
float FFastGeoPrimitiveComponent::GetMinDrawDistance() const
```

AST · строки 792–795

```
794 Возвращает 0.0f
```

<a id="sym-244034"></a>

## FFastGeoPrimitiveComponent::GetStreamingScale

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 797 · function

```
float FFastGeoPrimitiveComponent::GetStreamingScale() const
```

AST · строки 797–800

```
799 Возвращает 1.0f
```

<a id="sym-244035"></a>

## FFastGeoPrimitiveComponent::OnRenderAssetFirstLodChange

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 802 · function

```
void FFastGeoPrimitiveComponent::OnRenderAssetFirstLodChange(const UStreamableRenderAsset * RenderAsset,int32 FirstLodIndex)
```

AST · строки 802–804

```
803 Пустое тело функции.
```

<a id="sym-244036"></a>

## FFastGeoPrimitiveComponent::GetStreamableNaniteAsset

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 806 · function

```
UStreamableRenderAsset * FFastGeoPrimitiveComponent::GetStreamableNaniteAsset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 806–809

```
808 Возвращает nullptr
```

<a id="sym-244037"></a>

## FFastGeoPrimitiveComponent::GetStreamingRenderAssetInfo

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 811 · function

```
void FFastGeoPrimitiveComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

AST · строки 811–813

```
812 Пустое тело функции.
```

<a id="sym-244038"></a>

## FFastGeoPrimitiveComponent::CreateMeshHitProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 816 · function

```
HHitProxy * FFastGeoPrimitiveComponent::CreateMeshHitProxy(int32 SectionIndex,int32 MaterialIndex)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 816–819

```
818 Возвращает nullptr
```

<a id="sym-244039"></a>

## FFastGeoPrimitiveComponent::CreatePrimitiveHitProxies

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 822 · function

```
HHitProxy * FFastGeoPrimitiveComponent::CreatePrimitiveHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 822–825

```
824 Возвращает nullptr
```

<a id="sym-244040"></a>

## FFastGeoPrimitiveComponent::IsNavigationRelevant

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 827 · function

```
bool FFastGeoPrimitiveComponent::IsNavigationRelevant() const
```

AST · строки 827–861

```
829 Если (!bCanEverAffectNavigation)
831   Возвращает false
834 Если (HasCustomNavigableGeometry() >= EHasCustomNavigableGeometry::EvenIfNotCollidable)
836   Возвращает true
839 Объявляет — auto GetCollisionEnabled = [this]() -> ECollisionEnabled::Type { if (!IsCollisionEnabled()) { return ECollisionEnabled::NoCollision; } return BodyInstance.GetCollisionEnabled(false); };
848 Объявляет — auto IsQueryCollisionEnabled = [&GetCollisionEnabled]() { return CollisionEnabledHasQuery(GetCollisionEnabled()); };
853 Объявляет — auto GetCollisionResponseToChannels = [this]() { return BodyInstance.GetResponseToChannels(); };
858 Объявляет — const FCollisionResponseContainer& ResponseToChannels = GetCollisionResponseToChannels();
859 Возвращает IsQueryCollisionEnabled() && (ResponseToChannels.GetResponse(ECC_Pawn) == ECR_Block || ResponseToChannels.GetResponse(ECC_Vehicle) == ECR_Block)
```

<a id="sym-244041"></a>

## FFastGeoPrimitiveComponent::IsNavigationRelevant::__anonbb25de270202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 840 · function

```
ECollisionEnabled::Type FFastGeoPrimitiveComponent::IsNavigationRelevant::__anonbb25de270202()
```

Лямбда AST · строки 840–846

```
839 Захват лямбды — [this]
841 Если (!IsCollisionEnabled())
843   Возвращает ECollisionEnabled::NoCollision
845 Возвращает BodyInstance.GetCollisionEnabled(false)
```

<a id="sym-244042"></a>

## FFastGeoPrimitiveComponent::IsNavigationRelevant::__anonbb25de270302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 849 · function

```
FFastGeoPrimitiveComponent::IsNavigationRelevant::__anonbb25de270302()
```

Лямбда AST · строки 849–851

```
848 Захват лямбды — [&GetCollisionEnabled]
850 Возвращает CollisionEnabledHasQuery(GetCollisionEnabled())
```

<a id="sym-244043"></a>

## FFastGeoPrimitiveComponent::IsNavigationRelevant::__anonbb25de270402

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 854 · function

```
FFastGeoPrimitiveComponent::IsNavigationRelevant::__anonbb25de270402()
```

Лямбда AST · строки 854–856

```
853 Захват лямбды — [this]
855 Возвращает BodyInstance.GetResponseToChannels()
```

<a id="sym-244044"></a>

## FFastGeoPrimitiveComponent::GetNavigationBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 863 · function

```
FBox FFastGeoPrimitiveComponent::GetNavigationBounds() const
```

AST · строки 863–866

```
865 Возвращает GetBounds().GetBox()
```

<a id="sym-244045"></a>

## FFastGeoPrimitiveComponent::GetNavigationData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 868 · function

```
void FFastGeoPrimitiveComponent::GetNavigationData(FNavigationRelevantData & OutData) const
```

Передаёт управление FPrimitiveComponentHelper::GetNavigationData с аргументами *this, OutData. Сам вызов записан как отдельная инструкция.

AST · строки 868–871

```
870 Вызывает FPrimitiveComponentHelper::GetNavigationData(*this, OutData)
```

<a id="sym-244046"></a>

## FFastGeoPrimitiveComponent::HasCustomNavigableGeometry

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 873 · function

```
EHasCustomNavigableGeometry::Type FFastGeoPrimitiveComponent::HasCustomNavigableGeometry() const
```

AST · строки 873–876

```
875 Возвращает bHasCustomNavigableGeometry
```

<a id="sym-244047"></a>

## FFastGeoPrimitiveComponent::IsStaticPhysics

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 878 · function

```
bool FFastGeoPrimitiveComponent::IsStaticPhysics() const
```

AST · строки 878–881

```
880 Возвращает GetSceneProxyDesc().Mobility != EComponentMobility::Movable && bStaticWhenNotMoveable
```

<a id="sym-244048"></a>

## FFastGeoPrimitiveComponent::IsMultiBodyOverlap

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 883 · function

```
bool FFastGeoPrimitiveComponent::IsMultiBodyOverlap() const
```

AST · строки 883–886

```
885 Возвращает bMultiBodyOverlap
```

<a id="sym-244049"></a>

## FFastGeoPrimitiveComponent::GetSourceObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 888 · function

```
UObject * FFastGeoPrimitiveComponent::GetSourceObject() const
```

Возвращает результат GetOwnerContainer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–891

```
890 Возвращает GetOwnerContainer()
```

<a id="sym-244050"></a>

## FFastGeoPrimitiveComponent::GetCollisionResponseToChannel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 893 · function

```
ECollisionResponse FFastGeoPrimitiveComponent::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

Возвращает результат BodyInstance.GetResponseToChannel с аргументами Channel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает BodyInstance.GetResponseToChannel(Channel)
```

<a id="sym-244051"></a>

## FFastGeoPrimitiveComponent::GetUsedMaterialPropertyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 899 · function

```
FPrimitiveMaterialPropertyDescriptor FFastGeoPrimitiveComponent::GetUsedMaterialPropertyDesc(ERHIFeatureLevel::Type FeatureLevel) const
```

AST · строки 899–902

```
901 Возвращает GetUsedMaterialPropertyDesc(GetFeatureLevelShaderPlatform_Checked(FeatureLevel))
```

<a id="sym-244052"></a>

## FFastGeoPrimitiveComponent::GetUsedMaterialPropertyDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 904 · function

```
FPrimitiveMaterialPropertyDescriptor FFastGeoPrimitiveComponent::GetUsedMaterialPropertyDesc(EShaderPlatform InShaderPlatform) const
```

Возвращает результат FPrimitiveComponentHelper::GetUsedMaterialPropertyDesc с аргументами *this, InShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–907

```
906 Возвращает FPrimitiveComponentHelper::GetUsedMaterialPropertyDesc(*this, InShaderPlatform)
```

<a id="sym-244053"></a>

## FFastGeoPrimitiveComponent::GetCollisionObjectType

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 909 · function

```
ECollisionChannel FFastGeoPrimitiveComponent::GetCollisionObjectType() const
```

AST · строки 909–912

```
911 Возвращает ECollisionChannel(BodyInstance.GetObjectType())
```

<a id="sym-244054"></a>

## FFastGeoPrimitiveComponent::GetCollisionEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 914 · function

```
ECollisionEnabled::Type FFastGeoPrimitiveComponent::GetCollisionEnabled() const
```

AST · строки 914–922

```
916 Если (!IsCollisionEnabled())
918   Возвращает ECollisionEnabled::NoCollision
921 Возвращает BodyInstance.GetCollisionEnabled(false)
```

<a id="sym-244055"></a>

## FFastGeoPrimitiveComponent::GetPhysicsObjectById

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 924 · function

```
Chaos::FPhysicsObject * FFastGeoPrimitiveComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

AST · строки 924–932

```
926 Если (!BodyInstance.IsValidBodyInstance())
928   Возвращает nullptr
931 Возвращает BodyInstance.GetPhysicsActor()->GetPhysicsObject()
```

<a id="sym-244056"></a>

## FFastGeoPrimitiveComponent::GetAllPhysicsObjects

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 934 · function

```
TArray<Chaos::FPhysicsObject * > FFastGeoPrimitiveComponent::GetAllPhysicsObjects() const
```

AST · строки 934–942

```
936 Объявляет — TArray<Chaos::FPhysicsObject*> Bodies;
937 Если (Chaos::FPhysicsObject* PhysicsObject = GetPhysicsObjectById(INDEX_NONE))
939   Вызывает Bodies.Add(PhysicsObject)
941 Возвращает Bodies
```

<a id="sym-244057"></a>

## FFastGeoPrimitiveComponent::GetPhysicsMaterialOverride

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 944 · function

```
UPhysicalMaterial * FFastGeoPrimitiveComponent::GetPhysicsMaterialOverride() const
```

Возвращает результат BodyInstance.GetPhysMaterialOverride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 944–947

```
946 Возвращает BodyInstance.GetPhysMaterialOverride()
```

<a id="sym-244058"></a>

## FFastGeoPrimitiveComponent::GetBodyInstance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 949 · function

```
FBodyInstance * FFastGeoPrimitiveComponent::GetBodyInstance(FName BoneName,bool bGetWelded,int32 Index) const
```

AST · строки 949–963

```
951 Если (Index != INDEX_NONE)
954   Если (UFastGeoSurrogateComponent* SurrogateComponent = GetSurrogateComponent())
956     Если (FFastGeoSurrogateBodyInstanceIndex::IsEncoded(Index))
958       Возвращает SurrogateComponent->GetBodyInstance(BoneName, bGetWelded, Index)
962 Возвращает const_cast<FBodyInstance*>(&BodyInstance)
```

<a id="sym-244059"></a>

## FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsStateBegin_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 965 · function

```
void FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsStateBegin_GameThread()
```

AST · строки 965–972

```
967 Вызывает BodyInstanceOwner.Initialize(this)
968 Вызывает BodyInstance.CachePhysicsCreationInputs(GetSurrogateComponent(), &BodyInstanceOwner)
969 Вызывает BodyInstanceOwner.Uninitialize()
971 Вызывает Super::OnAsyncCreatePhysicsStateBegin_GameThread()
```

<a id="sym-244060"></a>

## FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsStateEnd_GameThread

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 974 · function

```
void FFastGeoPrimitiveComponent::OnAsyncCreatePhysicsStateEnd_GameThread()
```

AST · строки 974–979

```
976 Вызывает BodyInstance.ClearCachedPhysicsCreationInputs()
978 Вызывает Super::OnAsyncCreatePhysicsStateEnd_GameThread()
```

<a id="sym-244061"></a>

## FFastGeoPrimitiveComponent::GetSurrogateComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 981 · function

```
UFastGeoSurrogateComponent * FFastGeoPrimitiveComponent::GetSurrogateComponent() const
```

AST · строки 981–1003

```
985 Если (SurrogateComponentDescriptorIndex == INDEX_NONE)
987   Возвращает nullptr
990 Если (UFastGeoContainer* Container = GetOwnerContainer(); ensure(Container))
992   Если (Container->IsUsingSurrogateComponents())
994     Если (const AFastGeoSurrogateActor* SurrogateActor = Container->GetSurrogateActor())
996       Объявляет — UFastGeoSurrogateComponent* Component = SurrogateActor->GetSurrogateComponent(SurrogateComponentDescriptorIndex);
997       Вызывает ensure(Component)
998       Возвращает Component
1002 Возвращает nullptr
```

<a id="sym-244062"></a>

## FFastGeoPrimitiveComponent::ReserveSurrogateInstanceBodyIndices

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoPrimitiveComponent.cpp, строка 1006 · function

```
void FFastGeoPrimitiveComponent::ReserveSurrogateInstanceBodyIndices(FFastGeoSurrogateBodyInstanceIndex & InOutNextAvailableInstanceBodyIndex)
```

AST · строки 1006–1013

```
1008 Вызывает check(BodyInstance.InstanceBodyIndex == INDEX_NONE)
1009 Записывает в BodyInstance.InstanceBodyIndex значение InOutNextAvailableInstanceBodyIndex.GetEncoded()
1010 Вызывает check(FFastGeoSurrogateBodyInstanceIndex::IsEncoded(BodyInstance.InstanceBodyIndex))
1012 Операция — ++InOutNextAvailableInstanceBodyIndex
```

<a id="sym-244063"></a>

## FFastGeoProceduralISMComponent::FFastGeoProceduralISMComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 16 · function

```
FFastGeoProceduralISMComponent::FFastGeoProceduralISMComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 16–19

```
17 Инициализирует — : Super(InComponentIndex, InType)
18 Пустое тело функции.
```

<a id="sym-244064"></a>

## FFastGeoProceduralISMComponent::InitializeFromComponentDescriptor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 21 · function

```
void FFastGeoProceduralISMComponent::InitializeFromComponentDescriptor(const FProceduralISMComponentDescriptor & InDescriptor)
```

AST · строки 21–62

```
23 Записывает в NumInstances значение InDescriptor.NumInstances
24 Записывает в NumCustomDataFloats значение InDescriptor.NumCustomFloats
25 Записывает в PrimitiveBoundsOverride значение InDescriptor.WorldBounds
26 Записывает в LocalBounds значение PrimitiveBoundsOverride.InverseTransformBy(WorldTransform)
27 Записывает в WorldBounds значение InDescriptor.WorldBounds
28 Записывает в OverrideMaterials значение InDescriptor.OverrideMaterials
29 Записывает в RuntimeVirtualTextures значение InDescriptor.RuntimeVirtualTextures
31 Записывает в SceneProxyDesc.StaticMesh значение InDescriptor.StaticMesh.Get()
32 Записывает в SceneProxyDesc.OverlayMaterial значение InDescriptor.OverlayMaterial
33 Записывает в SceneProxyDesc.MinDrawDistance значение InDescriptor.InstanceMinDrawDistance
34 Записывает в SceneProxyDesc.InstanceStartCullDistance значение InDescriptor.InstanceStartCullDistance
35 Записывает в SceneProxyDesc.InstanceEndCullDistance значение InDescriptor.InstanceEndCullDistance
36 Записывает в SceneProxyDesc.Mobility значение InDescriptor.Mobility
37 Записывает в SceneProxyDesc.VirtualTextureRenderPassType значение InDescriptor.VirtualTextureRenderPassType
38 Записывает в SceneProxyDesc.LightingChannels значение InDescriptor.LightingChannels
39 Записывает в SceneProxyDesc.CustomDepthStencilWriteMask значение InDescriptor.CustomDepthStencilWriteMask
40 Записывает в SceneProxyDesc.VirtualTextureCullMips значение InDescriptor.VirtualTextureCullMips
41 Записывает в SceneProxyDesc.TranslucencySortPriority значение InDescriptor.TranslucencySortPriority
42 Записывает в SceneProxyDesc.CustomDepthStencilValue значение InDescriptor.CustomDepthStencilValue
43 Записывает в SceneProxyDesc.bVisibleInRayTracing значение InDescriptor.bVisibleInRayTracing
44 Записывает в SceneProxyDesc.bVisibleInReflections значение InDescriptor.bVisibleInReflections
45 Записывает в SceneProxyDesc.RayTracingGroupId значение InDescriptor.RayTracingGroupId
46 Записывает в SceneProxyDesc.RayTracingGroupCullingPriority значение InDescriptor.RayTracingGroupCullingPriority
47 Записывает в SceneProxyDesc.CastShadow значение InDescriptor.bCastShadow
48 Записывает в SceneProxyDesc.bEmissiveLightSource значение InDescriptor.bEmissiveLightSource
49 Записывает в SceneProxyDesc.bCastDynamicShadow значение InDescriptor.bCastDynamicShadow
50 Записывает в SceneProxyDesc.bCastStaticShadow значение InDescriptor.bCastStaticShadow
51 Записывает в SceneProxyDesc.bCastContactShadow значение InDescriptor.bCastContactShadow
52 Записывает в SceneProxyDesc.bCastShadowAsTwoSided значение InDescriptor.bCastShadowAsTwoSided
53 Записывает в SceneProxyDesc.bCastHiddenShadow значение InDescriptor.bCastHiddenShadow
54 Записывает в SceneProxyDesc.bReceivesDecals значение InDescriptor.bReceivesDecals
55 Записывает в SceneProxyDesc.bUseAsOccluder значение InDescriptor.bUseAsOccluder
56 Записывает в SceneProxyDesc.bRenderCustomDepth значение InDescriptor.bRenderCustomDepth
57 Записывает в SceneProxyDesc.bEvaluateWorldPositionOffset значение InDescriptor.bEvaluateWorldPositionOffset
58 Записывает в SceneProxyDesc.bReverseCulling значение InDescriptor.bReverseCulling
59 Записывает в SceneProxyDesc.WorldPositionOffsetDisableDistance значение InDescriptor.WorldPositionOffsetDisableDistance
60 Записывает в SceneProxyDesc.ShadowCacheInvalidationBehavior значение InDescriptor.ShadowCacheInvalidationBehavior
61 Записывает в SceneProxyDesc.bIsInstancedStaticMesh значение true
```

<a id="sym-244065"></a>

## FFastGeoProceduralISMComponent::SetSpatialHashes

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 64 · function

```
void FFastGeoProceduralISMComponent::SetSpatialHashes(TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem> && InSpatialHashes)
```

AST · строки 64–71

```
66 Если (SpatialHashes != InSpatialHashes)
68   Записывает в SpatialHashes значение MoveTemp(InSpatialHashes)
69   Вызывает MarkRenderStateDirty()
```

<a id="sym-244066"></a>

## FFastGeoProceduralISMComponent::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 73 · function

```
void FFastGeoProceduralISMComponent::Serialize(FArchive & Ar)
```

AST · строки 73–88

```
75 Вызывает Super::Serialize(Ar)
78 Операция — Ar << NumInstances
79 Операция — Ar << NumCustomDataFloats
80 Операция — Ar << PrimitiveBoundsOverride
83 Операция — Ar << SceneProxyDesc.InstanceLODDistanceScale
84 Операция — Ar << SceneProxyDesc.InstanceMinDrawDistance
85 Операция — Ar << SceneProxyDesc.InstanceStartCullDistance
86 Операция — Ar << SceneProxyDesc.InstanceEndCullDistance
87 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bUseGpuLodSelection)
```

<a id="sym-244067"></a>

## FFastGeoProceduralISMComponent::BuildSceneDesc

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 90 · function

```
FPrimitiveSceneDesc FFastGeoProceduralISMComponent::BuildSceneDesc()
```

AST · строки 90–98

```
92 Объявляет — FPrimitiveSceneDesc SceneDesc = Super::BuildSceneDesc();
93 Ветка препроцессора — #if WITH_EDITOR
94   Записывает в SceneDesc.PrimitiveComponentInterface значение this
97 Возвращает SceneDesc
```

<a id="sym-244068"></a>

## FFastGeoProceduralISMComponent::SetHitProxyTargetActor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 101 · function

```
void FFastGeoProceduralISMComponent::SetHitProxyTargetActor(AActor * InActor)
```

AST · строки 101–105

```
103 Вызывает checkf(!IsRegistered(), TEXT("SetHitProxyTargetActor must be called before Register()"))
104 Записывает в HitProxyTargetActor значение InActor
```

<a id="sym-244069"></a>

## FFastGeoProceduralISMComponent::UpdateEditorSelectionState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 107 · function

```
void FFastGeoProceduralISMComponent::UpdateEditorSelectionState()
```

AST · строки 107–116

```
109 Если (AActor* Actor = HitProxyTargetActor.Get())
111   Если (FPrimitiveSceneProxy* Proxy = GetSceneProxy())
113     Вызывает Proxy->SetSelection_GameThread(Actor->IsSelected(), /*bInIndividuallySelected=*/false)
```

<a id="sym-244070"></a>

## FFastGeoProceduralISMComponent::CreateMeshHitProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 118 · function

```
HHitProxy * FFastGeoProceduralISMComponent::CreateMeshHitProxy(int32 SectionIndex,int32 MaterialIndex)
```

AST · строки 118–125

```
120 Если (AActor* Actor = HitProxyTargetActor.Get())
122   Возвращает new HActor(Actor, /*InPrimComponent=*/nullptr)
124 Возвращает nullptr
```

<a id="sym-244071"></a>

## FFastGeoProceduralISMComponent::ResetSceneProxyDescUnsupportedProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 127 · function

```
void FFastGeoProceduralISMComponent::ResetSceneProxyDescUnsupportedProperties()
```

AST · строки 127–136

```
129 Вызывает Super::ResetSceneProxyDescUnsupportedProperties()
131 Записывает в SceneProxyDesc.InstanceDataSceneProxy значение nullptr
132 Записывает в SceneProxyDesc.bHasSelectedInstances значение false
133 Записывает в SceneProxyDesc.bAffectDynamicIndirectLighting значение false
134 Записывает в SceneProxyDesc.bAffectDistanceFieldLighting значение false
135 Записывает в SceneProxyDesc.bCollisionEnabled значение false
```

<a id="sym-244072"></a>

## FFastGeoProceduralISMComponent::CreatePrimitiveHitProxies

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 139 · function

```
HHitProxy * FFastGeoProceduralISMComponent::CreatePrimitiveHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 139–150

```
141 Ветка препроцессора — #if WITH_EDITOR
142   Если (AActor* Actor = HitProxyTargetActor.Get())
144     Объявляет — HHitProxy* Proxy = new HActor(Actor, /*InPrimComponent=*/nullptr);
145     Вызывает OutHitProxies.Add(Proxy)
146     Возвращает Proxy
149 Возвращает nullptr
```

<a id="sym-244073"></a>

## FFastGeoProceduralISMComponent::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 152 · function

```
void FFastGeoProceduralISMComponent::InitializeSceneProxyDescDynamicProperties()
```

AST · строки 152–170

```
154 Вызывает Super::InitializeSceneProxyDescDynamicProperties()
156 Записывает в SceneProxyDesc.bAffectDynamicIndirectLighting значение false
157 Записывает в SceneProxyDesc.bAffectDistanceFieldLighting значение false
158 Записывает в SceneProxyDesc.bCollisionEnabled значение false
160 Ветка препроцессора — #if WITH_EDITOR
164   Если (HitProxyTargetActor.IsValid())
166     Записывает в SceneProxyDesc.bSelectable значение true
167     Записывает в SceneProxyDesc.bSelected значение HitProxyTargetActor->IsSelected()
```

<a id="sym-244074"></a>

## FFastGeoProceduralISMComponent::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 172 · function

```
void FFastGeoProceduralISMComponent::ApplyWorldTransform(const FTransform & InTransform)
```

AST · строки 172–179

```
176 Вызывает FFastGeoPrimitiveComponent::ApplyWorldTransform(InTransform)
178 Записывает в LocalBounds значение PrimitiveBoundsOverride.InverseTransformBy(WorldTransform)
```

<a id="sym-244075"></a>

## FFastGeoProceduralISMComponent::BuildInstanceData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 181 · function

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> & FFastGeoProceduralISMComponent::BuildInstanceData()
```

Границы Ctags · строки 181–215

```
183 Объявляет — FInstanceSceneDataBuffers InstanceSceneDataBuffers(/*InbInstanceDataIsGPUOnly=*/true);
184 Объявляет — FInstanceSceneDataBuffers::FAccessTag AccessTag(PointerHash(this));
185 Объявляет — auto View = InstanceSceneDataBuffers.BeginWriteAccess(AccessTag);
188 Вызывает InstanceSceneDataBuffers.SetPrimitiveLocalToWorld(GetRenderMatrix(), AccessTag)
191 Объявляет — const FPrimitiveMaterialPropertyDescriptor PrimitiveMaterialDesc = GetUsedMaterialPropertyDesc(GetScene()->GetShaderPlatform());
192 Объявляет — const float LocalAbsMaxDisplacement = FMath::Max(-PrimitiveMaterialDesc.MinMaxMaterialDisplacement.X, PrimitiveMaterialDesc.MinMaxMaterialDisplacement.Y) + PrimitiveMaterialDesc.MaxWorldPositionOffsetDisplacement;
193 Объявляет — const FVector3f PadExtent = FISMCInstanceDataSceneProxy::GetLocalBoundsPadExtent(View.PrimitiveToRelativeWorld, LocalAbsMaxDisplacement);
194 Объявляет — FRenderBounds InstanceLocalBounds = GetStaticMesh()->GetBounds();
195 Обновляет InstanceLocalBounds.Min операцией -= с PadExtent
196 Обновляет InstanceLocalBounds.Max операцией += с PadExtent
197 Вызывает check(!View.Flags.bHasPerInstanceLocalBounds)
198 Вызывает View.InstanceLocalBounds.Add(InstanceLocalBounds)
200 Записывает в View.NumInstancesGPUOnly значение NumInstances
201 Записывает в View.NumCustomDataFloats значение NumCustomDataFloats
202 Записывает в View.Flags.bHasPerInstanceCustomData значение NumCustomDataFloats > 0
203 Записывает в View.Flags.bHasPerInstanceRandom значение PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceRandom
205 Если (!SpatialHashes.IsEmpty())
207   Вызывает InstanceSceneDataBuffers.SetImmutable(FInstanceSceneDataImmutable(SpatialHashes), AccessTag)
210 Вызывает InstanceSceneDataBuffers.EndWriteAccess(AccessTag)
211 Вызывает InstanceSceneDataBuffers.ValidateData()
213 Записывает в DataProxy значение MakeShared<FInstanceDataSceneProxy, ESPMode::ThreadSafe>(MoveTemp(InstanceSceneDataBuffers))
214 Возвращает DataProxy
```

<a id="sym-244076"></a>

## FFastGeoProceduralISMComponent::CreateStaticMeshSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 217 · function

```
FPrimitiveSceneProxy * FFastGeoProceduralISMComponent::CreateStaticMeshSceneProxy(const Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

AST · строки 217–233

```
219 Вызывает check(GetWorld())
220 Вызывает check(SceneProxyDesc.Scene)
221 Вызывает check(NumInstances > 0)
223 Записывает в SceneProxyDesc.InstanceDataSceneProxy значение BuildInstanceData()
224 Если (bCreateNanite)
226   Записывает в PrimitiveSceneData.SceneProxy значение ::new Nanite::FSceneProxy(NaniteMaterials, SceneProxyDesc)
228 Иначе
230   Записывает в PrimitiveSceneData.SceneProxy значение ::new FInstancedStaticMeshSceneProxy(SceneProxyDesc, SceneProxyDesc.FeatureLevel)
232 Возвращает PrimitiveSceneData.SceneProxy
```

<a id="sym-244077"></a>

## FFastGeoProceduralISMComponent::CollectPSOPrecacheData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoProceduralISMComponent.cpp, строка 236 · function

```
void FFastGeoProceduralISMComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

Возвращает результат FInstancedStaticMeshComponentHelper::CollectPSOPrecacheData с аргументами *this, BasePrecachePSOParams, OutParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает FInstancedStaticMeshComponentHelper::CollectPSOPrecacheData(*this, BasePrecachePSOParams, OutParams)
```

<a id="sym-244078"></a>

## FFastGeoRectLightComponent::FFastGeoRectLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoRectLightComponent.cpp, строка 11 · function

```
FFastGeoRectLightComponent::FFastGeoRectLightComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 11–14

```
12 Инициализирует — : Super(InComponentIndex, InType)
13 Пустое тело функции.
```

<a id="sym-244079"></a>

## FFastGeoRectLightComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoRectLightComponent.cpp, строка 17 · function

```
void FFastGeoRectLightComponent::InitializeFromComponent(UActorComponent * Component)
```

AST · строки 17–24

```
19 Вызывает Super::InitializeFromComponent(Component)
21 Объявляет — URectLightComponent* RectLightComponent = CastChecked<URectLightComponent>(Component);
22 Записывает в SceneProxyDesc значение URectLightComponent::BuildSceneProxyDesc(*RectLightComponent)
23 Записывает в SceneProxyDesc.LightComponent значение nullptr
```

<a id="sym-244080"></a>

## FFastGeoRectLightComponent::CreateTypedSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoRectLightComponent.cpp, строка 27 · function

```
FLightSceneProxy * FFastGeoRectLightComponent::CreateTypedSceneProxy()
```

AST · строки 27–31

```
29 Вызывает check(SceneProxyDesc.SceneInterface == GetScene())
30 Возвращает new FRectLightSceneProxy(SceneProxyDesc)
```

<a id="sym-244081"></a>

## FFastGeoSkinnedMeshComponentBase::FFastGeoSkinnedMeshComponentBase

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 19 · function

```
FFastGeoSkinnedMeshComponentBase::FFastGeoSkinnedMeshComponentBase(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 19–22

```
20 Инициализирует — : Super(InComponentIndex, InType)
21 Пустое тело функции.
```

<a id="sym-244082"></a>

## FFastGeoSkinnedMeshComponentBase::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 24 · function

```
void FFastGeoSkinnedMeshComponentBase::Serialize(FArchive & Ar)
```

AST · строки 24–55

```
26 Вызывает Super::Serialize(Ar)
29 Операция — Ar << SkinCacheUsage
30 Вызывает FArchive_Serialize_BitfieldBool(Ar, bOverrideMinLod)
31 Вызывает FArchive_Serialize_BitfieldBool(Ar, bIncludeComponentLocationIntoBounds)
32 Вызывает FArchive_Serialize_BitfieldBool(Ar, bHideSkin)
33 Операция — Ar << MinLodModel
36 Объявляет — FSkinnedMeshSceneProxyDesc& SceneProxyDesc = GetSkinnedMeshSceneProxyDesc();
37 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bForceWireframe)
38 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCanHighlightSelectedSections)
39 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bRenderStatic)
40 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bPerBoneMotionBlur)
41 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCastCapsuleDirectShadow)
42 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCastCapsuleIndirectShadow)
43 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCPUSkinning)
44 Операция — Ar << SceneProxyDesc.StreamingDistanceMultiplier
45 Операция — Ar << SceneProxyDesc.NanitePixelProgrammableDistance
46 Операция — Ar << SceneProxyDesc.CapsuleIndirectShadowMinVisibility
47 Операция — Ar << SceneProxyDesc.OverlayMaterialMaxDrawDistance
48 Операция — Ar << SceneProxyDesc.PredictedLODLevel
49 Операция — Ar << SceneProxyDesc.ForceStreamedLOD
50 Операция — Ar << SceneProxyDesc.MaxDistanceFactor
51 Операция — Ar << SceneProxyDesc.ComponentScale
52 Операция — Ar << SceneProxyDesc.SkinnedAsset
53 Операция — Ar << SceneProxyDesc.OverlayMaterial
54 Операция — Ar << SceneProxyDesc.MaterialSlotsOverlayMaterial
```

<a id="sym-244083"></a>

## FFastGeoSkinnedMeshComponentBase::GetBodySetup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 57 · function

```
UBodySetup * FFastGeoSkinnedMeshComponentBase::GetBodySetup() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 57–60

```
59 Возвращает nullptr
```

<a id="sym-244084"></a>

## FFastGeoSkinnedMeshComponentBase::InitializeSceneProxyDescFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 63 · function

```
void FFastGeoSkinnedMeshComponentBase::InitializeSceneProxyDescFromComponent(UActorComponent * Component)
```

AST · строки 63–68

```
65 Объявляет — USkinnedMeshComponent* SkinnedMeshComponent = CastChecked<USkinnedMeshComponent>(Component);
66 Объявляет — FSkinnedMeshSceneProxyDesc& SceneProxyDesc = GetSkinnedMeshSceneProxyDesc();
67 Вызывает SceneProxyDesc.InitializeFromSkinnedMeshComponent(SkinnedMeshComponent)
```

<a id="sym-244085"></a>

## FFastGeoSkinnedMeshComponentBase::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 70 · function

```
void FFastGeoSkinnedMeshComponentBase::InitializeFromComponent(UActorComponent * Component)
```

AST · строки 70–83

```
72 Вызывает Super::InitializeFromComponent(Component)
74 Объявляет — USkinnedMeshComponent* SkinnedMeshComponent = CastChecked<USkinnedMeshComponent>(Component);
75 Записывает в SkinCacheUsage значение SkinnedMeshComponent->SkinCacheUsage
76 Записывает в bOverrideMinLod значение SkinnedMeshComponent->bOverrideMinLod
77 Записывает в bIncludeComponentLocationIntoBounds значение SkinnedMeshComponent->bIncludeComponentLocationIntoBounds
78 Записывает в bHideSkin значение SkinnedMeshComponent->bHideSkin
79 Записывает в MinLodModel значение SkinnedMeshComponent->MinLodModel
81 Записывает в LocalBounds значение SkinnedMeshComponent->CalcBounds(FTransform::Identity)
82 Записывает в WorldBounds значение SkinnedMeshComponent->CalcBounds(WorldTransform)
```

<a id="sym-244086"></a>

## FFastGeoSkinnedMeshComponentBase::ResetSceneProxyDescUnsupportedProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 85 · function

```
void FFastGeoSkinnedMeshComponentBase::ResetSceneProxyDescUnsupportedProperties()
```

AST · строки 85–105

```
87 Вызывает Super::ResetSceneProxyDescUnsupportedProperties()
90 Объявляет — FSkinnedMeshSceneProxyDesc& SceneProxyDesc = GetSkinnedMeshSceneProxyDesc();
91 Ветка препроцессора — #if WITH_EDITORONLY_DATA
92   Записывает в SceneProxyDesc.bClothPainting значение false
93   Вызывает check(SceneProxyDesc.GetSectionPreview() == INDEX_NONE)
94   Вызывает check(SceneProxyDesc.GetMaterialPreview() == INDEX_NONE)
95   Вызывает check(SceneProxyDesc.GetSelectedEditorSection() == INDEX_NONE)
96   Вызывает check(SceneProxyDesc.GetSelectedEditorMaterial() == INDEX_NONE)
98 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
99   Записывает в SceneProxyDesc.bDrawDebugSkeleton значение false
100   Вызывает SceneProxyDesc.DebugDrawColor.Reset()
104 Записывает в SceneProxyDesc.MaterialRelevance значение FMaterialRelevance()
```

<a id="sym-244087"></a>

## FFastGeoSkinnedMeshComponentBase::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 108 · function

```
void FFastGeoSkinnedMeshComponentBase::InitializeSceneProxyDescDynamicProperties()
```

AST · строки 108–125

```
110 Вызывает Super::InitializeSceneProxyDescDynamicProperties()
113 Вызывает DestroyMeshObject()
116 Записывает в MeshObject значение CreateMeshObject()
119 Объявляет — FSkinnedMeshSceneProxyDesc& SceneProxyDesc = GetSkinnedMeshSceneProxyDesc();
120 Записывает в SceneProxyDesc.OverrideMaterials значение OverrideMaterials
121 Записывает в SceneProxyDesc.SkinCacheUsage значение SkinCacheUsage
122 Записывает в SceneProxyDesc.MaterialRelevance значение GetMaterialRelevance(GetScene()->GetShaderPlatform())
123 Записывает в SceneProxyDesc.MeshObject значение MeshObject
124 Записывает в SceneProxyDesc.MinLODLevel значение FSkinnedMeshComponentHelper::ComputeMinLOD(*this)
```

<a id="sym-244088"></a>

## FFastGeoSkinnedMeshComponentBase::CreateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 127 · function

```
FPrimitiveSceneProxy * FFastGeoSkinnedMeshComponentBase::CreateSceneProxy(ESceneProxyCreationError * OutError)
```

AST · строки 127–176

```
129 Вызывает check(GetWorld())
130 Объявляет — FSceneInterface* Scene = GetScene();
131 Вызывает check(Scene)
133 Объявляет — USkinnedAsset* SkinnedAsset = GetSkinnedAsset();
134 Вызывает check(SkinnedAsset)
135 Вызывает check(!SkinnedAsset->IsCompiling())
137 Если (OutError)
139   Записывает в *OutError значение ESceneProxyCreationError::None
142 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
143   Если (CheckPSOPrecachingAndBoostPriority() && GetPSOPrecacheProxyCreationStrategy() == EPSOPrecacheProxyCreationStrategy::DelayUntilPSOPrecached)
145     Вызывает UE_LOGF(LogFastGeoStreaming, Verbose, "Skipping CreateSceneProxy for FastGeoSkinnedMeshComponent of %ls (component PSOs are still compiling)", *GetOwnerComponentCluster()->GetName())
146     Если (OutError)
148       Записывает в *OutError значение ESceneProxyCreationError::WaitingPSOs
150     Возвращает nullptr
154 Вызывает InitializeSceneProxyDescDynamicProperties()
156 Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = FSkinnedMeshComponentHelper::GetSkeletalMeshRenderData(*this);
157 Вызывает check(SkelMeshRenderData)
158 Вызывает check(SkelMeshRenderData->IsInitialized())
160 Объявляет — FSkinnedMeshSceneProxyDesc& SceneProxyDesc = GetSkinnedMeshSceneProxyDesc();
161 Вызывает check(SceneProxyDesc.Scene)
162 Вызывает check(SceneProxyDesc.Scene == Scene)
163 Вызывает check(SceneProxyDesc.World == Scene->GetWorld())
164 Вызывает check(SceneProxyDesc.FeatureLevel == Scene->GetFeatureLevel())
165 Вызывает check(SceneProxyDesc.ComponentId == GetPrimitiveSceneId())
166 Вызывает check(SceneProxyDesc.MeshObject)
168 Вызывает LLM_SCOPE(ELLMTag::SkeletalMesh)
169 Объявляет — ERHIFeatureLevel::Type SceneFeatureLevel = GetWorld()->GetFeatureLevel();
171 Записывает в PrimitiveSceneData.SceneProxy значение AllocateSceneProxy()
173 Вызывает UpdateSkinning()
175 Возвращает PrimitiveSceneData.SceneProxy
```

<a id="sym-244089"></a>

## FFastGeoSkinnedMeshComponentBase::DestroyMeshObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 178 · function

```
void FFastGeoSkinnedMeshComponentBase::DestroyMeshObject()
```

AST · строки 178–201

```
180 Если (MeshObject)
183   Вызывает MeshObject->ReleaseResources()
186   Если (IsInGameThread() || IsInParallelGameThread())
188     Вызывает BeginCleanup(MeshObject)
190   Иначе
192     Объявляет — FSkeletalMeshObject* MeshObjectToCleanup = MeshObject;
193     Вызывает AsyncTask(ENamedThreads::GameThread, [MeshObjectToCleanup]() { BeginCleanup(MeshObjectToCleanup); })
199   Записывает в MeshObject значение nullptr
```

<a id="sym-244090"></a>

## FFastGeoSkinnedMeshComponentBase::DestroyMeshObject::__anon3b0c2f270102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 194 · function

```
FFastGeoSkinnedMeshComponentBase::DestroyMeshObject::__anon3b0c2f270102()
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [MeshObjectToCleanup]
195 Вызывает BeginCleanup(MeshObjectToCleanup)
```

<a id="sym-244091"></a>

## FFastGeoSkinnedMeshComponentBase::DestroyRenderState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 203 · function

```
void FFastGeoSkinnedMeshComponentBase::DestroyRenderState(FFastGeoDestroyRenderStateContext * Context)
```

AST · строки 203–208

```
205 Вызывает DestroyMeshObject()
207 Вызывает Super::DestroyRenderState(Context)
```

<a id="sym-244092"></a>

## FFastGeoSkinnedMeshComponentBase::ForEachMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 210 · function

```
void FFastGeoSkinnedMeshComponentBase::ForEachMaterial(TFunctionRef<void (UMaterialInterface *,bool bIsNaniteOverride)> Func) const
```

AST · строки 210–259

```
212 Объявляет — auto AddMaterial = [&Func](UMaterialInterface* Mat) { Func(Mat, false); if (UMaterialInterface* NaniteOverride = Mat->GetNaniteOverride()) { Func(NaniteOverride, true); } };
221 Перебор — for (const TObjectPtr<UMaterialInterface>& Mat : OverrideMaterials)
223   Если (Mat)
225     Вызывает AddMaterial(Mat)
229 Если (USkinnedAsset* Asset = GetSkinnedAsset())
231   Перебор — for (const FSkeletalMaterial& SlotMat : Asset->GetMaterials())
233     Если (SlotMat.MaterialInterface)
235       Вызывает AddMaterial(SlotMat.MaterialInterface)
237     Если (SlotMat.OverlayMaterialInterface)
239       Вызывает AddMaterial(SlotMat.OverlayMaterialInterface)
245 Объявляет — const FSkinnedMeshSceneProxyDesc& Desc = GetSkinnedMeshSceneProxyDesc();
246 Если (Desc.OverlayMaterial)
248   Вызывает AddMaterial(Desc.OverlayMaterial)
252 Перебор — for (const TObjectPtr<UMaterialInterface>& Mat : Desc.MaterialSlotsOverlayMaterial)
254   Если (Mat)
256     Вызывает AddMaterial(Mat)
```

<a id="sym-244093"></a>

## FFastGeoSkinnedMeshComponentBase::ForEachMaterial::__anon3b0c2f270202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 213 · function

```
FFastGeoSkinnedMeshComponentBase::ForEachMaterial::__anon3b0c2f270202(UMaterialInterface* Mat)
```

Лямбда AST · строки 213–219

```
212 Захват лямбды — [&Func]
214 Вызывает Func(Mat, false)
215 Если (UMaterialInterface* NaniteOverride = Mat->GetNaniteOverride())
217   Вызывает Func(NaniteOverride, true)
```

<a id="sym-244094"></a>

## FFastGeoSkinnedMeshComponentBase::GetMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 261 · function

```
UMaterialInterface * FFastGeoSkinnedMeshComponentBase::GetMaterial(int32 MaterialIndex) const
```

Возвращает результат FSkinnedMeshComponentHelper::GetMaterial с аргументами *this, MaterialIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает FSkinnedMeshComponentHelper::GetMaterial(*this, MaterialIndex)
```

<a id="sym-244095"></a>

## FFastGeoSkinnedMeshComponentBase::GetNumMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 266 · function

```
int32 FFastGeoSkinnedMeshComponentBase::GetNumMaterials() const
```

AST · строки 266–273

```
268 Если (GetSkinnedAsset() && !GetSkinnedAsset()->IsCompiling())
270   Возвращает GetSkinnedAsset()->GetMaterials().Num()
272 Возвращает 0
```

<a id="sym-244096"></a>

## FFastGeoSkinnedMeshComponentBase::GetUsedMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 275 · function

```
void FFastGeoSkinnedMeshComponentBase::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

Передаёт управление FSkinnedMeshComponentHelper::GetUsedMaterials с аргументами *this, OutMaterials, bGetDebugMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает FSkinnedMeshComponentHelper::GetUsedMaterials(*this, OutMaterials, bGetDebugMaterials)
```

<a id="sym-244097"></a>

## FFastGeoSkinnedMeshComponentBase::GetOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 280 · function

```
UMaterialInterface * FFastGeoSkinnedMeshComponentBase::GetOverlayMaterial() const
```

AST · строки 280–283

```
282 Возвращает GetSkinnedMeshSceneProxyDesc().OverlayMaterial
```

<a id="sym-244098"></a>

## FFastGeoSkinnedMeshComponentBase::GetComponentMaterialSlotsOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 285 · function

```
const TArray<TObjectPtr<UMaterialInterface>> & FFastGeoSkinnedMeshComponentBase::GetComponentMaterialSlotsOverlayMaterial() const
```

Границы Ctags · строки 285–288

```
287 Возвращает GetSkinnedMeshSceneProxyDesc().MaterialSlotsOverlayMaterial
```

<a id="sym-244099"></a>

## FFastGeoSkinnedMeshComponentBase::GetDefaultMaterialSlotsOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 290 · function

```
void FFastGeoSkinnedMeshComponentBase::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & AssetMaterialSlotOverlayMaterials) const
```

Передаёт управление FSkinnedMeshComponentHelper::GetDefaultMaterialSlotsOverlayMaterial с аргументами *this, AssetMaterialSlotOverlayMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает FSkinnedMeshComponentHelper::GetDefaultMaterialSlotsOverlayMaterial(*this, AssetMaterialSlotOverlayMaterials)
```

<a id="sym-244100"></a>

## FFastGeoSkinnedMeshComponentBase::CalcMeshBound

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 295 · function

```
FBoxSphereBounds FFastGeoSkinnedMeshComponentBase::CalcMeshBound(const FVector3f & InRootOffset,bool bInUsePhysicsAsset,const FTransform & InLocalToWorld) const
```

AST · строки 295–316

```
297 Объявляет — FBoxSphereBounds MeshBounds;
299 Если (GetSkinnedAsset())
301   Объявляет — FBoxSphereBounds RootAdjustedBounds = GetSkinnedAsset()->GetBounds();
304   Обновляет RootAdjustedBounds.Origin операцией += с FVector(InRootOffset)
305   Записывает в MeshBounds значение RootAdjustedBounds.TransformBy(InLocalToWorld)
307 Иначе
309   Записывает в MeshBounds значение FBoxSphereBounds(InLocalToWorld.GetLocation(), FVector::ZeroVector, 0.f)
312 Обновляет MeshBounds.BoxExtent операцией *= с GetSceneProxyDesc().BoundsScale
313 Обновляет MeshBounds.SphereRadius операцией *= с GetSceneProxyDesc().BoundsScale
315 Возвращает MeshBounds
```

<a id="sym-244101"></a>

## FFastGeoSkinnedMeshComponentBase::CreateMeshObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 318 · function

```
FSkeletalMeshObject * FFastGeoSkinnedMeshComponentBase::CreateMeshObject()
```

AST · строки 318–321

```
320 Возвращает FSkinnedMeshSceneProxyDesc::CreateMeshObject(GetSkinnedMeshSceneProxyDesc())
```

<a id="sym-244102"></a>

## FFastGeoSkinnedMeshComponentBase::UpdateSkinning

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 323 · function

```
void FFastGeoSkinnedMeshComponentBase::UpdateSkinning()
```

AST · строки 323–337

```
328 Объявляет — TArray<FTransform> ComponentSpaceRefPose;
329 Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(GetSkinnedAsset()->GetRefSkeleton(), GetSkinnedAsset()->GetRefSkeleton().GetRefBonePose(), ComponentSpaceRefPose)
331 Объявляет — FSkinnedMeshSceneProxyDynamicData DynamicData;
332 Записывает в DynamicData.ComponentSpaceTransforms значение ComponentSpaceRefPose
333 Записывает в DynamicData.PreviousComponentSpaceTransforms значение ComponentSpaceRefPose
334 Записывает в DynamicData.bRenderStateRecreating значение true
336 Вызывает RunMeshObjectUpdate(DynamicData)
```

<a id="sym-244103"></a>

## FFastGeoSkinnedMeshComponentBase::RunMeshObjectUpdate

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 339 · function

```
void FFastGeoSkinnedMeshComponentBase::RunMeshObjectUpdate(FSkinnedMeshSceneProxyDynamicData & InOutDynamicData)
```

AST · строки 339–368

```
341 Объявляет — const int32 PredictedLOD = GetPredictedLODLevel();
342 Объявляет — const int32 MinLodIndex = FSkinnedMeshComponentHelper::ComputeMinLOD(*this);
343 Объявляет — const int32 MaxLODIndex = MeshObject->GetSkeletalMeshRenderData().LODRenderData.Num() - 1;
344 Объявляет — int32 UseLOD = FMath::Clamp(PredictedLOD, MinLodIndex, MaxLODIndex);
347 Если (GetSkinnedAsset()->IsStreamable() || !IStreamingManager::Get().IsRenderAssetStreamingEnabled(EStreamableRenderAssetType::SkeletalMesh))
349   Записывает в UseLOD значение FMath::Max<int32>(UseLOD, MeshObject->GetSkeletalMeshRenderData().PendingFirstLODIdx)
353 Если (!GetSkinnedAsset()->IsValidLODIndex(UseLOD))
355   Завершает вызов без значения
358 Вызывает MeshObject->Update( UseLOD, InOutDynamicData, PrimitiveSceneData.SceneProxy, GetSkinnedAsset(), FMorphTargetWeightMap(), TArray<float>(), EPreviousBoneTransformUpdateMode::UpdatePrevious, FExternalMorphWeightData() )
```

<a id="sym-244104"></a>

## FFastGeoSkinnedMeshComponent::FFastGeoSkinnedMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 372 · function

```
FFastGeoSkinnedMeshComponent::FFastGeoSkinnedMeshComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 372–375

```
373 Инициализирует — : Super(InComponentIndex, InType)
374 Пустое тело функции.
```

<a id="sym-244105"></a>

## FFastGeoSkinnedMeshComponent::AllocateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 377 · function

```
FPrimitiveSceneProxy * FFastGeoSkinnedMeshComponent::AllocateSceneProxy()
```

Возвращает результат FSkinnedMeshSceneProxyDesc::CreateSceneProxy с аргументами SceneProxyDesc, bHideSkin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает FSkinnedMeshSceneProxyDesc::CreateSceneProxy(SceneProxyDesc, bHideSkin)
```

<a id="sym-244106"></a>

## FFastGeoSkinnedMeshComponent::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSkinnedMeshComponent.cpp, строка 382 · function

```
void FFastGeoSkinnedMeshComponent::ApplyWorldTransform(const FTransform & InTransform)
```

AST · строки 382–386

```
384 Вызывает Super::ApplyWorldTransform(InTransform)
385 Записывает в WorldBounds значение LocalBounds.TransformBy(WorldTransform)
```

<a id="sym-244107"></a>

## FFastGeoSpotLightComponent::FFastGeoSpotLightComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSpotLightComponent.cpp, строка 10 · function

```
FFastGeoSpotLightComponent::FFastGeoSpotLightComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 10–13

```
11 Инициализирует — : Super(InComponentIndex, InType)
12 Пустое тело функции.
```

<a id="sym-244108"></a>

## FFastGeoSpotLightComponent::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSpotLightComponent.cpp, строка 16 · function

```
void FFastGeoSpotLightComponent::InitializeFromComponent(UActorComponent * Component)
```

AST · строки 16–23

```
18 Вызывает Super::InitializeFromComponent(Component)
20 Объявляет — USpotLightComponent* SpotLightComponent = CastChecked<USpotLightComponent>(Component);
21 Записывает в SceneProxyDesc значение USpotLightComponent::BuildSceneProxyDesc(*SpotLightComponent)
22 Записывает в SceneProxyDesc.LightComponent значение nullptr
```

<a id="sym-244109"></a>

## FFastGeoSpotLightComponent::CreateTypedSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSpotLightComponent.cpp, строка 26 · function

```
FLightSceneProxy * FFastGeoSpotLightComponent::CreateTypedSceneProxy()
```

AST · строки 26–30

```
28 Вызывает check(SceneProxyDesc.SceneInterface == GetScene())
29 Возвращает new FSpotLightSceneProxy(SceneProxyDesc)
```

<a id="sym-244110"></a>

## FFastGeoStaticMeshComponentBase::FFastGeoStaticMeshComponentBase

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 29 · function

```
FFastGeoStaticMeshComponentBase::FFastGeoStaticMeshComponentBase(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 29–32

```
30 Инициализирует — : Super(InComponentIndex, InType)
31 Пустое тело функции.
```

<a id="sym-244111"></a>

## FFastGeoStaticMeshComponentBase::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 34 · function

```
void FFastGeoStaticMeshComponentBase::Serialize(FArchive & Ar)
```

AST · строки 34–64

```
36 Вызывает Super::Serialize(Ar)
39 Объявляет — FStaticMeshSceneProxyDesc& SceneProxyDesc = GetStaticMeshSceneProxyDesc();
40 Операция — Ar << SceneProxyDesc.StaticMesh
41 Операция — Ar << SceneProxyDesc.MeshPaintTexture
42 Операция — Ar << SceneProxyDesc.OverlayMaterial
43 Операция — Ar << SceneProxyDesc.MaterialSlotsOverlayMaterial
44 Операция — Ar << SceneProxyDesc.OverlayMaterialMaxDrawDistance
45 Операция — Ar << SceneProxyDesc.ForcedLodModel
46 Операция — Ar << SceneProxyDesc.MinLOD
47 Операция — Ar << SceneProxyDesc.WorldPositionOffsetDisableDistance
48 Операция — Ar << SceneProxyDesc.NanitePixelProgrammableDistance
49 Операция — Ar << SceneProxyDesc.DistanceFieldSelfShadowBias
50 Операция — Ar << SceneProxyDesc.DistanceFieldIndirectShadowMinVisibility
51 Операция — Ar << SceneProxyDesc.StaticLightMapResolution
52 Операция — Ar << SceneProxyDesc.MeshPaintTextureCoordinateIndex
53 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bReverseCulling)
54 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bEvaluateWorldPositionOffset)
55 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bOverrideMinLOD)
56 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bCastDistanceFieldIndirectShadow)
57 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bOverrideDistanceFieldSelfShadowBias)
58 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bEvaluateWorldPositionOffsetInRayTracing)
59 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bSortTriangles)
60 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bDisallowNanite)
61 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bForceDisableNanite)
62 Вызывает FArchive_Serialize_BitfieldBool(Ar, SceneProxyDesc.bForceNaniteForMasked)
63 Операция — Ar << bUseDefaultCollision
```

<a id="sym-244112"></a>

## FFastGeoStaticMeshComponentBase::InitializeDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 66 · function

```
void FFastGeoStaticMeshComponentBase::InitializeDynamicProperties()
```

AST с фрагментами · строки 66–132

```
68 Ветка препроцессора — #if !WITH_EDITOR
70   Если (bUseDefaultCollision)
72     Если (UBodySetup* BodySetup = GetBodySetup())
74       Вызывает BodyInstance.UseExternalCollisionProfile(BodySetup)
79 Ветка препроцессора — #if WITH_EDITOR
80   Вызывает check(GetWorld())
81   Если (GetWorld()->IsGameWorld())
84     Объявляет — FStaticMeshSceneProxyDesc& SceneProxyDesc = GetStaticMeshSceneProxyDesc();
85     Если (UMeshPaintVirtualTexture* MeshPaintTexture = Cast<UMeshPaintVirtualTexture>(SceneProxyDesc.MeshPaintTexture))
89       Записывает в SceneProxyDesc.CachedMeshPaintTextureResource значение MeshPaintTexture->GetResource()
91       Объявляет — FWeakFastGeoComponent WeakComponent(this);
92       Вызывает MeshPaintTexture->GetOnResourceUpdated().Remove(OnResourceUpdated)
93       Записывает в OnResourceUpdated значение MeshPaintTexture->GetOnResourceUpdated().AddLambda([WeakComponent]() { if (FFastGeoStaticMeshComponentBase* Component = WeakComponent.Get<FFastGeoStaticMeshComponentBase>()) { FStaticMeshSceneProxyDesc& Desc = Component->GetStaticMeshSceneProxyDesc(); if (UMeshPaintVirtualTexture* Texture = Cast<UMeshPaintVirtualTexture>(Desc.MeshPaintTexture)) { Desc.CachedMeshPaintTextureResource = Texture->GetResource(); } Component->MarkRenderStateDirty(); } })
107       Объявляет — UFastGeoContainer* Container = GetOwnerContainer();
108       Вызывает Container->GetOnUnregistered().Remove(OnContainerUnregistered)
109       Записывает в OnContainerUnregistered значение Container->GetOnUnregistered().AddLambda([WeakComponent]() { if (FFastGeoStaticMeshComponentBase* Component = WeakComponent.Get<FFastGeoStaticMeshComponentBase>()) { if (Component->OnResourceUpdated.IsValid()) { UMeshPaintVirtualTexture* MeshPaintTexture = Cast<UMeshPaintVirtualTexture>(Component->GetStaticMeshSceneProxyDesc().MeshPaintTexture); if (ensure(MeshPaintTexture)) { MeshPaintTexture->GetOnResourceUpdated().Remove(Component->OnResourceUpdated); } Component->OnResourceUpdated.Reset(); } // Remove the component from the container unregistration event Component->GetOwnerContainer()->GetOnUnregistered().Remove(Component->OnContainerUnregistered); Component->OnContainerUnregistered.Reset(); } })
131   Вызывает Super::InitializeDynamicProperties()
```

<a id="sym-244113"></a>

## FFastGeoStaticMeshComponentBase::InitializeDynamicProperties::__anon703e26630102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 94 · function

```
FFastGeoStaticMeshComponentBase::InitializeDynamicProperties::__anon703e26630102()
```

Лямбда AST · строки 94–104

```
93 Захват лямбды — [WeakComponent]
95 Если (FFastGeoStaticMeshComponentBase* Component = WeakComponent.Get<FFastGeoStaticMeshComponentBase>())
97   Объявляет — FStaticMeshSceneProxyDesc& Desc = Component->GetStaticMeshSceneProxyDesc();
98   Если (UMeshPaintVirtualTexture* Texture = Cast<UMeshPaintVirtualTexture>(Desc.MeshPaintTexture))
100     Записывает в Desc.CachedMeshPaintTextureResource значение Texture->GetResource()
102   Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-244114"></a>

## FFastGeoStaticMeshComponentBase::InitializeDynamicProperties::__anon703e26630202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 110 · function

```
FFastGeoStaticMeshComponentBase::InitializeDynamicProperties::__anon703e26630202()
```

Лямбда AST · строки 110–127

```
109 Захват лямбды — [WeakComponent]
111 Если (FFastGeoStaticMeshComponentBase* Component = WeakComponent.Get<FFastGeoStaticMeshComponentBase>())
113   Если (Component->OnResourceUpdated.IsValid())
115     Объявляет — UMeshPaintVirtualTexture* MeshPaintTexture = Cast<UMeshPaintVirtualTexture>(Component->GetStaticMeshSceneProxyDesc().MeshPaintTexture);
116     Если (ensure(MeshPaintTexture))
118       Вызывает MeshPaintTexture->GetOnResourceUpdated().Remove(Component->OnResourceUpdated)
120     Вызывает Component->OnResourceUpdated.Reset()
124   Вызывает Component->GetOwnerContainer()->GetOnUnregistered().Remove(Component->OnContainerUnregistered)
125   Вызывает Component->OnContainerUnregistered.Reset()
```

<a id="sym-244115"></a>

## FFastGeoStaticMeshComponentBase::GetNaniteResources

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 134 · function

```
const Nanite::FResources * FFastGeoStaticMeshComponentBase::GetNaniteResources() const
```

AST · строки 134–141

```
136 Если (GetStaticMesh() && GetStaticMesh()->GetRenderData())
138   Возвращает GetStaticMesh()->GetRenderData()->NaniteResourcesPtr.Get()
140 Возвращает nullptr
```

<a id="sym-244116"></a>

## FFastGeoStaticMeshComponentBase::GetBodySetup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 143 · function

```
UBodySetup * FFastGeoStaticMeshComponentBase::GetBodySetup() const
```

AST · строки 143–151

```
145 Если (const FBodyInstancePhysicsCreationInputs* Cached = BodyInstance.GetAsyncPhysicsCreationInputs())
147   Возвращает Cached->ResolvedBodySetup
150 Возвращает GetStaticMesh() ? GetStaticMesh()->GetBodySetup() : nullptr
```

<a id="sym-244117"></a>

## FFastGeoStaticMeshComponentBase::NotifyRenderStateChanged

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 154 · function

```
void FFastGeoStaticMeshComponentBase::NotifyRenderStateChanged()
```

AST · строки 154–159

```
156 Вызывает Super::NotifyRenderStateChanged()
158 Вызывает FObjectCacheEventSink::NotifyStaticMeshChanged_Concurrent(this)
```

<a id="sym-244118"></a>

## FFastGeoStaticMeshComponentBase::IsNavigationRelevant

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 162 · function

```
bool FFastGeoStaticMeshComponentBase::IsNavigationRelevant() const
```

Возвращает результат FStaticMeshComponentHelper::IsNavigationRelevant с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает FStaticMeshComponentHelper::IsNavigationRelevant(*this)
```

<a id="sym-244119"></a>

## FFastGeoStaticMeshComponentBase::GetNavigationBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 167 · function

```
FBox FFastGeoStaticMeshComponentBase::GetNavigationBounds() const
```

Возвращает результат FStaticMeshComponentHelper::GetNavigationBounds с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает FStaticMeshComponentHelper::GetNavigationBounds(*this)
```

<a id="sym-244120"></a>

## FFastGeoStaticMeshComponentBase::GetNavigationData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 172 · function

```
void FFastGeoStaticMeshComponentBase::GetNavigationData(FNavigationRelevantData & Data) const
```

Передаёт управление FStaticMeshComponentHelper::GetNavigationData с аргументами *this, Data. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает FStaticMeshComponentHelper::GetNavigationData(*this, Data)
```

<a id="sym-244121"></a>

## FFastGeoStaticMeshComponentBase::DoCustomNavigableGeometryExport

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 177 · function

```
bool FFastGeoStaticMeshComponentBase::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

Возвращает результат FStaticMeshComponentHelper::DoCustomNavigableGeometryExport с аргументами *this, GeomExport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает FStaticMeshComponentHelper::DoCustomNavigableGeometryExport(*this, GeomExport)
```

<a id="sym-244122"></a>

## FFastGeoStaticMeshComponentBase::ShouldExportAsObstacle

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 182 · function

```
bool FFastGeoStaticMeshComponentBase::ShouldExportAsObstacle(const UNavCollisionBase & InNavCollision) const
```

Возвращает результат InNavCollision.IsDynamicObstacle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает InNavCollision.IsDynamicObstacle()
```

<a id="sym-244123"></a>

## FFastGeoStaticMeshComponentBase::GetNumMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 187 · function

```
int32 FFastGeoStaticMeshComponentBase::GetNumMaterials() const
```

AST · строки 187–190

```
189 Возвращает GetStaticMesh() ? GetStaticMesh()->GetStaticMaterials().Num() : 0
```

<a id="sym-244124"></a>

## FFastGeoStaticMeshComponentBase::GetMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 192 · function

```
UMaterialInterface * FFastGeoStaticMeshComponentBase::GetMaterial(int32 MaterialIndex) const
```

Возвращает результат GetMaterial с аргументами MaterialIndex, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает GetMaterial(MaterialIndex, false)
```

<a id="sym-244125"></a>

## FFastGeoStaticMeshComponentBase::GetNaniteAuditMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 197 · function

```
UMaterialInterface * FFastGeoStaticMeshComponentBase::GetNaniteAuditMaterial(int32 MaterialIndex) const
```

Возвращает результат GetMaterial с аргументами MaterialIndex, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает GetMaterial(MaterialIndex, true)
```

<a id="sym-244126"></a>

## FFastGeoStaticMeshComponentBase::ForEachMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 202 · function

```
void FFastGeoStaticMeshComponentBase::ForEachMaterial(TFunctionRef<void (UMaterialInterface *,bool bIsNaniteOverride)> Func) const
```

AST · строки 202–251

```
204 Объявляет — auto AddMaterial = [&Func](UMaterialInterface* Mat) { Func(Mat, false); if (UMaterialInterface* NaniteOverride = Mat->GetNaniteOverride()) { Func(NaniteOverride, true); } };
213 Перебор — for (const TObjectPtr<UMaterialInterface>& Mat : OverrideMaterials)
215   Если (Mat)
217     Вызывает AddMaterial(Mat)
221 Если (UStaticMesh* Mesh = GetStaticMesh())
223   Перебор — for (const FStaticMaterial& SlotMat : Mesh->GetStaticMaterials())
225     Если (SlotMat.MaterialInterface)
227       Вызывает AddMaterial(SlotMat.MaterialInterface)
229     Если (SlotMat.OverlayMaterialInterface)
231       Вызывает AddMaterial(SlotMat.OverlayMaterialInterface)
237 Объявляет — const FStaticMeshSceneProxyDesc& Desc = GetStaticMeshSceneProxyDesc();
238 Если (Desc.OverlayMaterial)
240   Вызывает AddMaterial(Desc.OverlayMaterial)
244 Перебор — for (const TObjectPtr<UMaterialInterface>& Mat : Desc.MaterialSlotsOverlayMaterial)
246   Если (Mat)
248     Вызывает AddMaterial(Mat)
```

<a id="sym-244127"></a>

## FFastGeoStaticMeshComponentBase::ForEachMaterial::__anon703e26630302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 205 · function

```
FFastGeoStaticMeshComponentBase::ForEachMaterial::__anon703e26630302(UMaterialInterface* Mat)
```

Лямбда AST · строки 205–211

```
204 Захват лямбды — [&Func]
206 Вызывает Func(Mat, false)
207 Если (UMaterialInterface* NaniteOverride = Mat->GetNaniteOverride())
209   Вызывает Func(NaniteOverride, true)
```

<a id="sym-244128"></a>

## FFastGeoStaticMeshComponentBase::UseNaniteOverrideMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 253 · function

```
bool FFastGeoStaticMeshComponentBase::UseNaniteOverrideMaterials(bool bDoingMaterialAudit) const
```

Возвращает результат Nanite::FNaniteResourcesHelper::UseNaniteOverrideMaterials с аргументами *this, bDoingMaterialAudit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает Nanite::FNaniteResourcesHelper::UseNaniteOverrideMaterials(*this, bDoingMaterialAudit)
```

<a id="sym-244129"></a>

## FFastGeoStaticMeshComponentBase::ShouldCreateNaniteProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 258 · function

```
bool FFastGeoStaticMeshComponentBase::ShouldCreateNaniteProxy(Nanite::FMaterialAudit * OutNaniteMaterials) const
```

AST · строки 258–261

```
260 Возвращает Nanite::FNaniteResourcesHelper::ShouldCreateNaniteProxy(GetStaticMeshSceneProxyDesc(), OutNaniteMaterials)
```

<a id="sym-244130"></a>

## FFastGeoStaticMeshComponentBase::GetMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 263 · function

```
UMaterialInterface * FFastGeoStaticMeshComponentBase::GetMaterial(int32 MaterialIndex,bool bDoingNaniteMaterialAudit) const
```

Возвращает результат FStaticMeshComponentHelper::GetMaterial с аргументами *this, MaterialIndex, bDoingNaniteMaterialAudit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает FStaticMeshComponentHelper::GetMaterial(*this, MaterialIndex, bDoingNaniteMaterialAudit)
```

<a id="sym-244131"></a>

## FFastGeoStaticMeshComponentBase::GetCollisionResponseToChannels

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 268 · function

```
const FCollisionResponseContainer & FFastGeoStaticMeshComponentBase::GetCollisionResponseToChannels() const
```

Возвращает результат BodyInstance.GetResponseToChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 268–271

```
270 Возвращает BodyInstance.GetResponseToChannels()
```

<a id="sym-244132"></a>

## FFastGeoStaticMeshComponentBase::HasValidNaniteData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 273 · function

```
bool FFastGeoStaticMeshComponentBase::HasValidNaniteData() const
```

Возвращает результат Nanite::FNaniteResourcesHelper::HasValidNaniteData с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает Nanite::FNaniteResourcesHelper::HasValidNaniteData(*this)
```

<a id="sym-244133"></a>

## FFastGeoStaticMeshComponentBase::InitializeSceneProxyDescFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 279 · function

```
void FFastGeoStaticMeshComponentBase::InitializeSceneProxyDescFromComponent(UActorComponent * Component)
```

AST · строки 279–300

```
281 Объявляет — UStaticMeshComponent* StaticMeshComponent = CastChecked<UStaticMeshComponent>(Component);
282 Объявляет — FStaticMeshSceneProxyDesc& SceneProxyDesc = GetStaticMeshSceneProxyDesc();
283 Вызывает SceneProxyDesc.InitializeFromStaticMeshComponent(StaticMeshComponent)
285 Записывает в SceneProxyDesc.MeshPaintTexture значение nullptr
286 Записывает в SceneProxyDesc.MeshPaintTextureCoordinateIndex значение 0
287 Если (UTexture* Texture = StaticMeshComponent->GetMeshPaintTexture())
289   Объявляет — FImage Image;
290   Если (Texture->Source.GetMipImage(Image, 0))
292     Объявляет — UMeshPaintVirtualTexture* NewTexture = NewObject<UMeshPaintVirtualTexture>(GetOwnerContainer());
293     Вызывает NewTexture->Source.Init(Image)
294     Вызывает NewTexture->UpdateResource()
296     Записывает в SceneProxyDesc.MeshPaintTexture значение NewTexture
297     Записывает в SceneProxyDesc.MeshPaintTextureCoordinateIndex значение StaticMeshComponent->GetMeshPaintTextureCoordinateIndex()
```

<a id="sym-244134"></a>

## FFastGeoStaticMeshComponentBase::InitializeFromComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 302 · function

```
void FFastGeoStaticMeshComponentBase::InitializeFromComponent(UActorComponent * Component)
```

AST · строки 302–310

```
304 Вызывает Super::InitializeFromComponent(Component)
306 Объявляет — UStaticMeshComponent* StaticMeshComponent = CastChecked<UStaticMeshComponent>(Component);
307 Записывает в bUseDefaultCollision значение StaticMeshComponent->bUseDefaultCollision
308 Записывает в LocalBounds значение GetStaticMesh()->GetBounds()
309 Записывает в WorldBounds значение LocalBounds.TransformBy(WorldTransform)
```

<a id="sym-244135"></a>

## FFastGeoStaticMeshComponentBase::ResetSceneProxyDescUnsupportedProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 312 · function

```
void FFastGeoStaticMeshComponentBase::ResetSceneProxyDescUnsupportedProperties()
```

AST · строки 312–339

```
314 Вызывает Super::ResetSceneProxyDescUnsupportedProperties()
317 Объявляет — FStaticMeshSceneProxyDesc& SceneProxyDesc = GetStaticMeshSceneProxyDesc();
318 Записывает в SceneProxyDesc.LODData значение TArrayView<struct FStaticMeshComponentLODInfo>()
319 Записывает в SceneProxyDesc.LODParentPrimitive значение nullptr
320 Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
321   Записывает в SceneProxyDesc.bDrawMeshCollisionIfComplex значение false
322   Записывает в SceneProxyDesc.bDrawMeshCollisionIfSimple значение false
324 Записывает в SceneProxyDesc.bDisplayNaniteFallbackMesh значение false
325 Записывает в SceneProxyDesc.SectionIndexPreview значение INDEX_NONE
326 Записывает в SceneProxyDesc.MaterialIndexPreview значение INDEX_NONE
327 Записывает в SceneProxyDesc.SelectedEditorMaterial значение INDEX_NONE
328 Записывает в SceneProxyDesc.SelectedEditorSection значение INDEX_NONE
330 Ветка препроцессора — #if WITH_EDITORONLY_DATA
331   Записывает в SceneProxyDesc.MaterialStreamingRelativeBoxes значение TArrayView<uint32>()
335 Записывает в SceneProxyDesc.NaniteResources значение nullptr
336 Записывает в SceneProxyDesc.BodySetup значение nullptr
337 Записывает в SceneProxyDesc.MaterialRelevance значение FMaterialRelevance()
338 Записывает в SceneProxyDesc.bUseProvidedMaterialRelevance значение false
```

<a id="sym-244136"></a>

## FFastGeoStaticMeshComponentBase::ApplyWorldTransform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 342 · function

```
void FFastGeoStaticMeshComponentBase::ApplyWorldTransform(const FTransform & InTransform)
```

AST · строки 342–347

```
344 Вызывает Super::ApplyWorldTransform(InTransform)
346 Записывает в WorldBounds значение LocalBounds.TransformBy(WorldTransform)
```

<a id="sym-244137"></a>

## FFastGeoStaticMeshComponentBase::InitializeSceneProxyDescDynamicProperties

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 349 · function

```
void FFastGeoStaticMeshComponentBase::InitializeSceneProxyDescDynamicProperties()
```

AST · строки 349–363

```
351 Вызывает Super::InitializeSceneProxyDescDynamicProperties()
354 Объявляет — FStaticMeshSceneProxyDesc& SceneProxyDesc = GetStaticMeshSceneProxyDesc();
355 Записывает в SceneProxyDesc.OverrideMaterials значение OverrideMaterials
356 Записывает в SceneProxyDesc.NaniteResources значение GetNaniteResources()
357 Записывает в SceneProxyDesc.BodySetup значение GetBodySetup()
358 Вызывает SceneProxyDesc.SetMaterialRelevance(GetMaterialRelevance(GetScene()->GetShaderPlatform()))
359 Вызывает SceneProxyDesc.SetCollisionResponseToChannels(GetCollisionResponseToChannels())
```

<a id="sym-244138"></a>

## FFastGeoStaticMeshComponentBase::CreateSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 365 · function

```
FPrimitiveSceneProxy * FFastGeoStaticMeshComponentBase::CreateSceneProxy(ESceneProxyCreationError * OutError)
```

AST · строки 365–413

```
367 Вызывает check(GetWorld())
368 Объявляет — FSceneInterface* Scene = GetScene();
369 Объявляет — UStaticMesh* StaticMesh = GetStaticMesh();
370 Вызывает check(Scene)
371 Вызывает check(StaticMesh)
372 Вызывает check(StaticMesh->GetRenderData())
373 Вызывает check(StaticMesh->GetRenderData()->IsInitialized())
379 Вызывает check(!StaticMesh->IsCompiling())
381 Если (OutError)
383   Записывает в *OutError значение ESceneProxyCreationError::None
386 Вызывает InitializeSceneProxyDescDynamicProperties()
388 Объявляет — const FStaticMeshSceneProxyDesc& SceneProxyDesc = GetStaticMeshSceneProxyDesc();
389 Вызывает check(SceneProxyDesc.Scene)
390 Вызывает check(SceneProxyDesc.Scene == Scene)
391 Вызывает check(SceneProxyDesc.World == Scene->GetWorld())
392 Вызывает check(SceneProxyDesc.FeatureLevel == Scene->GetFeatureLevel())
393 Вызывает check(SceneProxyDesc.ComponentId == GetPrimitiveSceneId())
395 Объявляет — FStaticMeshComponentHelper::ESceneProxyCreationError SceneProxyCreationError;
396 Объявляет — FPrimitiveSceneProxy* SceneProxy = FStaticMeshComponentHelper::CreateSceneProxy<FFastGeoStaticMeshComponentBase, /*bRenderDataReady=*/true>(*this, &SceneProxyCreationError);
398 Если (SceneProxy == nullptr && OutError)
400   Выбор ветви — switch (SceneProxyCreationError)
402     Ветка FStaticMeshComponentHelper::ESceneProxyCreationError::WaitingPSOs
403       Записывает в *OutError значение ESceneProxyCreationError::WaitingPSOs
404       Выходит из ближайшего цикла или switch — break;
406     Ветка default
407       Записывает в *OutError значение ESceneProxyCreationError::InvalidMesh
408       Выходит из ближайшего цикла или switch — break;
412 Возвращает SceneProxy
```

<a id="sym-244139"></a>

## FFastGeoStaticMeshComponentBase::CreateStaticMeshSceneProxy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 415 · function

```
FPrimitiveSceneProxy * FFastGeoStaticMeshComponentBase::CreateStaticMeshSceneProxy(const Nanite::FMaterialAudit & NaniteMaterials,bool bCreateNanite)
```

AST · строки 415–430

```
417 Вызывает check(GetWorld())
418 Объявляет — const FStaticMeshSceneProxyDesc& SceneProxyDesc = GetStaticMeshSceneProxyDesc();
419 Вызывает check(SceneProxyDesc.Scene)
421 Если (bCreateNanite)
423   Записывает в PrimitiveSceneData.SceneProxy значение ::new Nanite::FSceneProxy(NaniteMaterials, SceneProxyDesc)
425 Иначе
427   Записывает в PrimitiveSceneData.SceneProxy значение ::new FStaticMeshSceneProxy(SceneProxyDesc, false)
429 Возвращает PrimitiveSceneData.SceneProxy
```

<a id="sym-244140"></a>

## FFastGeoStaticMeshComponentBase::GetUsedMaterials

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 432 · function

```
void FFastGeoStaticMeshComponentBase::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

Передаёт управление FStaticMeshComponentHelper::GetUsedMaterials с аргументами *this, OutMaterials, bGetDebugMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 432–435

```
434 Вызывает FStaticMeshComponentHelper::GetUsedMaterials(*this, OutMaterials, bGetDebugMaterials)
```

<a id="sym-244141"></a>

## FFastGeoStaticMeshComponentBase::GetDefaultMaterialSlotsOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 437 · function

```
void FFastGeoStaticMeshComponentBase::GetDefaultMaterialSlotsOverlayMaterial(TArray<TObjectPtr<UMaterialInterface>> & OutMaterialSlotOverlayMaterials) const
```

AST · строки 437–449

```
440 Вызывает OutMaterialSlotOverlayMaterials.Reset()
441 Если (GetStaticMesh())
443   Объявляет — const TArray<FStaticMaterial>& StaticMaterials = GetStaticMesh()->GetStaticMaterials();
444   Перебор — for (const FStaticMaterial& StaticMaterial : StaticMaterials)
446     Вызывает OutMaterialSlotOverlayMaterials.Add(StaticMaterial.OverlayMaterialInterface)
```

<a id="sym-244142"></a>

## FFastGeoStaticMeshComponentBase::GetComponentMaterialSlotsOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 451 · function

```
const TArray<TObjectPtr<UMaterialInterface>> & FFastGeoStaticMeshComponentBase::GetComponentMaterialSlotsOverlayMaterial() const
```

Границы Ctags · строки 451–454

```
453 Возвращает GetStaticMeshSceneProxyDesc().MaterialSlotsOverlayMaterial
```

<a id="sym-244143"></a>

## FFastGeoStaticMeshComponentBase::GetStaticMesh

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 456 · function

```
UStaticMesh * FFastGeoStaticMeshComponentBase::GetStaticMesh() const
```

AST · строки 456–459

```
458 Возвращает GetStaticMeshSceneProxyDesc().StaticMesh
```

<a id="sym-244144"></a>

## FFastGeoStaticMeshComponentBase::GetPrimitiveComponentInterface

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 461 · function

```
IPrimitiveComponent * FFastGeoStaticMeshComponentBase::GetPrimitiveComponentInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 461–464

```
463 Возвращает this
```

<a id="sym-244145"></a>

## FFastGeoStaticMeshComponentBase::AdditionalStatObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 466 · function

```
UObject const * FFastGeoStaticMeshComponentBase::AdditionalStatObject() const
```

Возвращает результат GetStaticMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает GetStaticMesh()
```

<a id="sym-244146"></a>

## FFastGeoStaticMeshComponentBase::GetOverlayMaterial

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 471 · function

```
UMaterialInterface * FFastGeoStaticMeshComponentBase::GetOverlayMaterial() const
```

AST · строки 471–474

```
473 Возвращает GetStaticMeshSceneProxyDesc().OverlayMaterial
```

<a id="sym-244147"></a>

## FFastGeoStaticMeshComponentBase::IsReverseCulling

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 476 · function

```
bool FFastGeoStaticMeshComponentBase::IsReverseCulling() const
```

AST · строки 476–479

```
478 Возвращает GetStaticMeshSceneProxyDesc().IsReverseCulling()
```

<a id="sym-244148"></a>

## FFastGeoStaticMeshComponentBase::IsDisallowNanite

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 481 · function

```
bool FFastGeoStaticMeshComponentBase::IsDisallowNanite() const
```

AST · строки 481–484

```
483 Возвращает GetStaticMeshSceneProxyDesc().IsDisallowNanite()
```

<a id="sym-244149"></a>

## FFastGeoStaticMeshComponentBase::IsForceDisableNanite

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 486 · function

```
bool FFastGeoStaticMeshComponentBase::IsForceDisableNanite() const
```

AST · строки 486–489

```
488 Возвращает GetStaticMeshSceneProxyDesc().IsForceDisableNanite()
```

<a id="sym-244150"></a>

## FFastGeoStaticMeshComponentBase::IsForceNaniteForMasked

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 491 · function

```
bool FFastGeoStaticMeshComponentBase::IsForceNaniteForMasked() const
```

AST · строки 491–494

```
493 Возвращает GetStaticMeshSceneProxyDesc().IsForceNaniteForMasked()
```

<a id="sym-244151"></a>

## FFastGeoStaticMeshComponentBase::GetForcedLodModel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 496 · function

```
int32 FFastGeoStaticMeshComponentBase::GetForcedLodModel() const
```

AST · строки 496–499

```
498 Возвращает GetStaticMeshSceneProxyDesc().GetForcedLodModel()
```

<a id="sym-244152"></a>

## FFastGeoStaticMeshComponentBase::GetOverrideMinLOD

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 501 · function

```
bool FFastGeoStaticMeshComponentBase::GetOverrideMinLOD() const
```

AST · строки 501–504

```
503 Возвращает GetStaticMeshSceneProxyDesc().bOverrideMinLOD
```

<a id="sym-244153"></a>

## FFastGeoStaticMeshComponentBase::GetMinLOD

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 506 · function

```
int32 FFastGeoStaticMeshComponentBase::GetMinLOD() const
```

AST · строки 506–509

```
508 Возвращает GetStaticMeshSceneProxyDesc().MinLOD
```

<a id="sym-244154"></a>

## FFastGeoStaticMeshComponentBase::GetForceNaniteForMasked

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 511 · function

```
bool FFastGeoStaticMeshComponentBase::GetForceNaniteForMasked() const
```

AST · строки 511–514

```
513 Возвращает GetStaticMeshSceneProxyDesc().bForceNaniteForMasked
```

<a id="sym-244155"></a>

## FFastGeoStaticMeshComponentBase::GetWorldPositionOffsetDisableDistance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 516 · function

```
int32 FFastGeoStaticMeshComponentBase::GetWorldPositionOffsetDisableDistance() const
```

AST · строки 516–519

```
518 Возвращает GetStaticMeshSceneProxyDesc().GetWorldPositionOffsetDisableDistance()
```

<a id="sym-244156"></a>

## FFastGeoStaticMeshComponentBase::GetNanitePixelProgrammableDistance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 521 · function

```
float FFastGeoStaticMeshComponentBase::GetNanitePixelProgrammableDistance() const
```

AST · строки 521–524

```
523 Возвращает GetStaticMeshSceneProxyDesc().GetNanitePixelProgrammableDistance()
```

<a id="sym-244157"></a>

## FFastGeoStaticMeshComponentBase::EvaluateWorldPositionOffsetInRayTracing

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 526 · function

```
bool FFastGeoStaticMeshComponentBase::EvaluateWorldPositionOffsetInRayTracing() const
```

AST · строки 526–529

```
528 Возвращает GetStaticMeshSceneProxyDesc().EvaluateWorldPositionOffsetInRayTracing()
```

<a id="sym-244158"></a>

## FFastGeoStaticMeshComponentBase::IsDisplayNaniteFallbackMesh

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 532 · function

```
bool FFastGeoStaticMeshComponentBase::IsDisplayNaniteFallbackMesh() const
```

AST · строки 532–535

```
534 Возвращает GetStaticMeshSceneProxyDesc().IsDisplayNaniteFallbackMesh()
```

<a id="sym-244159"></a>

## FFastGeoStaticMeshComponentBase::CollectPSOPrecacheData

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 539 · function

```
void FFastGeoStaticMeshComponentBase::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

Передаёт управление FStaticMeshComponentHelper::CollectPSOPrecacheData с аргументами *this, BasePrecachePSOParams, OutParams. Сам вызов записан как отдельная инструкция.

AST · строки 539–542

```
541 Вызывает FStaticMeshComponentHelper::CollectPSOPrecacheData(*this, BasePrecachePSOParams, OutParams)
```

<a id="sym-244160"></a>

## FFastGeoStaticMeshComponent::FFastGeoStaticMeshComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 547 · function

```
FFastGeoStaticMeshComponent::FFastGeoStaticMeshComponent(int32 InComponentIndex,FFastGeoElementType InType)
```

AST · строки 547–550

```
548 Инициализирует — : Super(InComponentIndex, InType)
549 Пустое тело функции.
```

<a id="sym-244161"></a>

## FFastGeoStaticMeshComponent::GetBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStaticMeshComponent.cpp, строка 552 · function

```
void FFastGeoStaticMeshComponent::GetBodyInstances(TArray<FBodyInstance * > & OutBodyInstances)
```

Передаёт управление OutBodyInstances.Add с аргументами &BodyInstance. Сам вызов записан как отдельная инструкция.

AST · строки 552–555

```
554 Вызывает OutBodyInstances.Add(&BodyInstance)
```

<a id="sym-244162"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStreamingModule.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FFastGeoStreamingModule,FastGeoStreaming)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-244163"></a>

## FFastGeoStreamingModule::IsAsyncRenderWorkAllowed

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStreamingModule.cpp, строка 30 · function

```
bool FFastGeoStreamingModule::IsAsyncRenderWorkAllowed()
```

AST · строки 30–37

```
32 Ветка препроцессора — #if WITH_EDITOR
33   Возвращает false
34   Ветка препроцессора — #else
35     Возвращает bAllowAsyncRenderWork
```

<a id="sym-244164"></a>

## FFastGeoStreamingModule::StartupModule

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStreamingModule.cpp, строка 39 · function

```
void FFastGeoStreamingModule::StartupModule()
```

AST · строки 39–52

```
41 Вызывает IPrimitiveComponent::AddImplementer(TComponentInterfaceImplementation<IPrimitiveComponent>(UFastGeoContainer::StaticClass(), [](UObject* Obj) { return CastChecked<UFastGeoContainer>(Obj)->GetPrimitiveComponents(); }))
46 Вызывает IStaticMeshComponent::AddImplementer(TComponentInterfaceImplementation<IStaticMeshComponent>(UFastGeoContainer::StaticClass(), [](UObject* Obj) { return CastChecked<UFastGeoContainer>(Obj)->GetStaticMeshComponents(); }))
51 Записывает в Handle_OnWorldPreSendAllEndOfFrameUpdates значение FWorldDelegates::OnWorldPreSendAllEndOfFrameUpdates.AddRaw(this, &FFastGeoStreamingModule::OnWorldPreSendAllEndOfFrameUpdates)
```

<a id="sym-244165"></a>

## FFastGeoStreamingModule::StartupModule::__anon8cac258b0102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStreamingModule.cpp, строка 42 · function

```
FFastGeoStreamingModule::StartupModule::__anon8cac258b0102(UObject* Obj)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — []
43 Возвращает CastChecked<UFastGeoContainer>(Obj)->GetPrimitiveComponents()
```

<a id="sym-244166"></a>

## FFastGeoStreamingModule::StartupModule::__anon8cac258b0202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStreamingModule.cpp, строка 47 · function

```
FFastGeoStreamingModule::StartupModule::__anon8cac258b0202(UObject* Obj)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — []
48 Возвращает CastChecked<UFastGeoContainer>(Obj)->GetStaticMeshComponents()
```

<a id="sym-244167"></a>

## FFastGeoStreamingModule::ShutdownModule

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStreamingModule.cpp, строка 54 · function

```
void FFastGeoStreamingModule::ShutdownModule()
```

AST · строки 54–60

```
56 Вызывает IPrimitiveComponent::RemoveImplementer(UFastGeoContainer::StaticClass())
57 Вызывает IStaticMeshComponent::RemoveImplementer(UFastGeoContainer::StaticClass())
59 Вызывает FWorldDelegates::OnWorldPreSendAllEndOfFrameUpdates.Remove(Handle_OnWorldPreSendAllEndOfFrameUpdates)
```

<a id="sym-244168"></a>

## FFastGeoStreamingModule::IsFastGeoEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStreamingModule.cpp, строка 62 · function

```
bool FFastGeoStreamingModule::IsFastGeoEnabled()
```

AST · строки 62–65

```
64 Возвращает bIsFastGeoEnabled
```

<a id="sym-244169"></a>

## FFastGeoStreamingModule::OnWorldPreSendAllEndOfFrameUpdates

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoStreamingModule.cpp, строка 67 · function

```
void FFastGeoStreamingModule::OnWorldPreSendAllEndOfFrameUpdates(UWorld * InWorld)
```

AST · строки 67–73

```
69 Если (UFastGeoWorldSubsystem* WorldSubsystem = InWorld->GetSubsystem<UFastGeoWorldSubsystem>())
71   Вызывает WorldSubsystem->ProcessPendingRecreate()
```

<a id="sym-244170"></a>

## AFastGeoSurrogateActor::AFastGeoSurrogateActor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateActor.cpp, строка 11 · function

```
AFastGeoSurrogateActor::AFastGeoSurrogateActor()
```

AST · строки 11–18

```
13 Записывает в PrimaryActorTick.bCanEverTick значение false
14 Записывает в bReplicates значение false
15 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("FastGeoSurrogateRootComponent"))
16 Вызывает RootComponent->SetMobility(EComponentMobility::Static)
17 Вызывает SetRootComponent(RootComponent)
```

<a id="sym-244171"></a>

## AFastGeoSurrogateActor::PostInitializeComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateActor.cpp, строка 20 · function

```
void AFastGeoSurrogateActor::PostInitializeComponents()
```

AST · строки 20–56

```
22 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AFastGeoSurrogateActor::PostInitializeComponents)
23 Вызывает Super::PostInitializeComponents()
25 Если (!UFastGeoWorldSubsystem::ShouldAllowSurrogateComponents())
27   Завершает вызов без значения
30 Записывает в bIsActive значение true
33 Объявляет — TArray<UFastGeoSurrogateComponent*> Components;
34 Вызывает GetComponents<UFastGeoSurrogateComponent>(Components)
35 Вызывает SurrogateComponents.SetNumZeroed(Components.Num())
36 Перебор — for (UFastGeoSurrogateComponent* Component : Components)
39   Если (ensure(SurrogateComponents.IsValidIndex(Component->GetDescriptorIndex())))
41     Записывает в SurrogateComponents[Component->GetDescriptorIndex()] значение Component
46 Вызывает check(!bHasRegisteredWithFastGeo)
47 Если (!bHasRegisteredWithFastGeo && GetWorld() && GetWorld()->IsGameWorld())
49   Объявляет — ULevel* Level = GetLevel();
50   Если (UFastGeoContainer* FastGeo = Level ? Level->GetAssetUserData<UFastGeoContainer>() : nullptr; ensure(FastGeo))
52     Вызывает FastGeo->Register()
53     Записывает в bHasRegisteredWithFastGeo значение true
```

<a id="sym-244172"></a>

## AFastGeoSurrogateActor::PostUnregisterAllComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateActor.cpp, строка 58 · function

```
void AFastGeoSurrogateActor::PostUnregisterAllComponents()
```

AST · строки 58–63

```
60 Вызывает Super::PostUnregisterAllComponents()
62 Вызывает UnregisterFromFastGeo()
```

<a id="sym-244173"></a>

## AFastGeoSurrogateActor::EndPlay

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateActor.cpp, строка 65 · function

```
void AFastGeoSurrogateActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 65–81

```
70 Если (UnregisterFromFastGeo())
72   Объявляет — ULevel* Level = GetLevel();
73   Если (UFastGeoContainer* FastGeo = Level ? Level->GetAssetUserData<UFastGeoContainer>() : nullptr; ensure(FastGeo))
75     Объявляет — const bool bWaitForCompletion = true;
76     Вызывает FastGeo->Tick(bWaitForCompletion)
80 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-244174"></a>

## AFastGeoSurrogateActor::UnregisterFromFastGeo

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateActor.cpp, строка 83 · function

```
bool AFastGeoSurrogateActor::UnregisterFromFastGeo()
```

AST · строки 83–114

```
85 Если (!UFastGeoWorldSubsystem::ShouldAllowSurrogateComponents())
87   Возвращает false
90 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AFastGeoSurrogateActor::UnregisterFromFastGeo)
91 Записывает в bIsActive значение false
93 Если (bHasRegisteredWithFastGeo)
95   Объявляет — ULevel* Level = GetLevel();
96   Если (UFastGeoContainer* FastGeo = Level ? Level->GetAssetUserData<UFastGeoContainer>() : nullptr; ensure(FastGeo))
98     Вызывает check(FastGeo->GetSurrogateActor() == this)
102     Вызывает ForEachComponent<UFastGeoSurrogateComponent>(false, [](UFastGeoSurrogateComponent* SurrogateComponent) { SurrogateComponent->GetBodyInstance()->SetCollisionEnabled(ECollisionEnabled::NoCollision, false); SurrogateComponent->GetBodyInstance()->SetResponseToAllChannels(ECR_Ignore); })
108     Вызывает FastGeo->Unregister()
109     Записывает в bHasRegisteredWithFastGeo значение false
110     Возвращает true
113 Возвращает false
```

<a id="sym-244175"></a>

## AFastGeoSurrogateActor::UnregisterFromFastGeo::__anon7926e1900102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateActor.cpp, строка 103 · function

```
AFastGeoSurrogateActor::UnregisterFromFastGeo::__anon7926e1900102(UFastGeoSurrogateComponent* SurrogateComponent)
```

Лямбда AST · строки 103–106

```
102 Захват лямбды — []
104 Вызывает SurrogateComponent->GetBodyInstance()->SetCollisionEnabled(ECollisionEnabled::NoCollision, false)
105 Вызывает SurrogateComponent->GetBodyInstance()->SetResponseToAllChannels(ECR_Ignore)
```

<a id="sym-244176"></a>

## AFastGeoSurrogateActor::GetSurrogateComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateActor.cpp, строка 116 · function

```
UFastGeoSurrogateComponent * AFastGeoSurrogateActor::GetSurrogateComponent(int32 SurrogateComponentDescriptorIndex) const
```

AST · строки 116–127

```
118 Если (!UFastGeoWorldSubsystem::ShouldAllowSurrogateComponents())
120   Возвращает nullptr
122 Если (ensure(SurrogateComponents.IsValidIndex(SurrogateComponentDescriptorIndex)))
124   Возвращает SurrogateComponents[SurrogateComponentDescriptorIndex]
126 Возвращает nullptr
```

<a id="sym-244177"></a>

## AFastGeoSurrogateActor::GetSurrogateComponentDescriptor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateActor.cpp, строка 129 · function

```
const FFastGeoSurrogateComponentDescriptor * AFastGeoSurrogateActor::GetSurrogateComponentDescriptor(int32 SurrogateComponentDescriptorIndex) const
```

AST · строки 129–136

```
131 Если (ensure(SurrogateComponentDescriptors.IsValidIndex(SurrogateComponentDescriptorIndex)))
133   Возвращает &SurrogateComponentDescriptors[SurrogateComponentDescriptorIndex]
135 Возвращает nullptr
```

<a id="sym-244178"></a>

## UFastGeoSurrogateComponent::UFastGeoSurrogateComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 16 · function

```
UFastGeoSurrogateComponent::UFastGeoSurrogateComponent()
```

AST · строки 16–29

```
18 Записывает в PrimaryComponentTick.bCanEverTick значение false
19 Вызывает SetHiddenInGame(true)
20 Вызывает SetCollisionEnabled(ECollisionEnabled::QueryAndPhysics)
21 Вызывает SetCollisionObjectType(ECC_WorldStatic)
22 Вызывает SetCollisionResponseToAllChannels(ECR_Block)
23 Вызывает SetGenerateOverlapEvents(false)
24 Вызывает SetCanEverAffectNavigation(false)
25 Записывает в bAffectDynamicIndirectLighting значение false
26 Записывает в bAffectDistanceFieldLighting значение false
27 Записывает в bNeverNeedsRenderUpdate значение true
28 Вызывает SetMobility(EComponentMobility::Static)
```

<a id="sym-244179"></a>

## UFastGeoSurrogateComponent::OnRegister

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 31 · function

```
void UFastGeoSurrogateComponent::OnRegister()
```

AST · строки 31–42

```
33 Если (AFastGeoSurrogateActor* SurrogateActor = Cast<AFastGeoSurrogateActor>(GetOwner()); ensure(SurrogateActor))
35   Если (const FFastGeoSurrogateComponentDescriptor* ComponentDesc = SurrogateActor->GetSurrogateComponentDescriptor(DescriptorIndex); ensure(ComponentDesc))
37     Вызывает SetSurrogateComponentDescriptor(*ComponentDesc)
41 Вызывает Super::OnRegister()
```

<a id="sym-244180"></a>

## UFastGeoSurrogateComponent::SetSurrogateComponentDescriptor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 44 · function

```
void UFastGeoSurrogateComponent::SetSurrogateComponentDescriptor(const FFastGeoSurrogateComponentDescriptor & InComponentDesc)
```

AST · строки 44–52

```
46 Вызывает check(!IsPhysicsStateCreated())
47 Вызывает BodyInstance.SetCollisionEnabled(InComponentDesc.CollisionEnabled)
48 Вызывает BodyInstance.SetObjectType(InComponentDesc.ObjectType)
49 Вызывает BodyInstance.SetResponseToChannels(InComponentDesc.ResponseContainer)
50 Вызывает BodyInstance.SetWalkableSlopeOverride(InComponentDesc.WalkableSlopeOverride, true)
51 Записывает в CanCharacterStepUpOn значение InComponentDesc.CanCharacterStepUpOn
```

<a id="sym-244181"></a>

## UFastGeoSurrogateComponent::CalcBounds

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 54 · function

```
FBoxSphereBounds UFastGeoSurrogateComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 54–65

```
56 Объявляет — AActor* Owner = GetOwner();
57 Объявляет — ULevel* Level = Owner ? Owner->GetLevel() : nullptr;
58 Если (const IWorldPartitionCell* Cell = Level ? Level->GetWorldPartitionRuntimeCell() : nullptr)
60   Возвращает Cell->GetContentBounds()
63 Объявляет — const FVector Origin = LocalToWorld.GetLocation();
64 Возвращает FBoxSphereBounds(Origin, FVector(1.f), 1.f)
```

<a id="sym-244182"></a>

## UFastGeoSurrogateComponent::ShouldCreatePhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 67 · function

```
bool UFastGeoSurrogateComponent::ShouldCreatePhysicsState() const
```

AST · строки 67–80

```
69 Если (!UFastGeoWorldSubsystem::ShouldAllowSurrogateComponents())
71   Возвращает false
74 Если (!HasRegisteredBodyInstances())
76   Возвращает false
79 Возвращает Super::ShouldCreatePhysicsState()
```

<a id="sym-244183"></a>

## UFastGeoSurrogateComponent::OnCreatePhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 82 · function

```
void UFastGeoSurrogateComponent::OnCreatePhysicsState()
```

AST · строки 82–88

```
85 Вызывает USceneComponent::OnCreatePhysicsState()
87 Вызывает OnComponentPhysicsStateChanged.Broadcast(this, EComponentPhysicsStateChange::Created)
```

<a id="sym-244184"></a>

## UFastGeoSurrogateComponent::OnDestroyPhysicsState

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 90 · function

```
void UFastGeoSurrogateComponent::OnDestroyPhysicsState()
```

AST · строки 90–96

```
93 Вызывает USceneComponent::OnDestroyPhysicsState()
95 Вызывает OnComponentPhysicsStateChanged.Broadcast(this, EComponentPhysicsStateChange::Destroyed)
```

<a id="sym-244185"></a>

## UFastGeoSurrogateComponent::GetCollisionEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 98 · function

```
ECollisionEnabled::Type UFastGeoSurrogateComponent::GetCollisionEnabled() const
```

AST · строки 98–108

```
100 Если (AFastGeoSurrogateActor* SurrogateOwner = Cast<AFastGeoSurrogateActor>(GetOwner()))
102   Если (!SurrogateOwner->IsActive())
104     Возвращает ECollisionEnabled::NoCollision
107 Возвращает Super::GetCollisionEnabled()
```

<a id="sym-244186"></a>

## UFastGeoSurrogateComponent::GetCollisionResponseToChannel

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 110 · function

```
ECollisionResponse UFastGeoSurrogateComponent::GetCollisionResponseToChannel(ECollisionChannel Channel) const
```

AST · строки 110–120

```
112 Если (AFastGeoSurrogateActor* SurrogateOwner = Cast<AFastGeoSurrogateActor>(GetOwner()))
114   Если (!SurrogateOwner->IsActive())
116     Возвращает ECollisionResponse::ECR_Ignore
119 Возвращает Super::GetCollisionResponseToChannel(Channel)
```

<a id="sym-244187"></a>

## UFastGeoSurrogateComponent::GetCollisionResponseToChannels

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 122 · function

```
const FCollisionResponseContainer & UFastGeoSurrogateComponent::GetCollisionResponseToChannels() const
```

Границы Ctags · строки 122–139

```
124 Если (AFastGeoSurrogateActor* SurrogateOwner = Cast<AFastGeoSurrogateActor>(GetOwner()))
126   Если (!SurrogateOwner->IsActive())
128     Объявляет — static const FCollisionResponseContainer AllIgnoreContainer = []() { FCollisionResponseContainer Container; Container.SetAllChannels(ECollisionResponse::ECR_Ignore); return Container; }();
135     Возвращает AllIgnoreContainer
138 Возвращает Super::GetCollisionResponseToChannels()
```

<a id="sym-244188"></a>

## UFastGeoSurrogateComponent::GetCollisionResponseToChannels::__anon1f32966a0102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 129 · function

```
UFastGeoSurrogateComponent::GetCollisionResponseToChannels::__anon1f32966a0102()
```

Лямбда AST · строки 129–133

```
128 Захват лямбды — []
130 Объявляет — FCollisionResponseContainer Container;
131 Вызывает Container.SetAllChannels(ECollisionResponse::ECR_Ignore)
132 Возвращает Container
```

<a id="sym-244189"></a>

## UFastGeoSurrogateComponent::RegisterBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 141 · function

```
void UFastGeoSurrogateComponent::RegisterBodyInstances(const TArray<FBodyInstance * > & InBodyInstances)
```

AST · строки 141–163

```
143 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoSurrogateComponent::RegisterBodyInstances)
144 Вызывает check(IndexToBodyInstance.IsEmpty())
145 Вызывает check(!IsPhysicsStateCreated())
146 Вызывает IndexToBodyInstance.SetNumZeroed(InBodyInstances.Num())
147 Перебор — for (FBodyInstance* BodyInst : InBodyInstances)
149   Если (BodyInst)
151     Вызывает check(FFastGeoSurrogateBodyInstanceIndex::IsEncoded(BodyInst->InstanceBodyIndex))
152     Объявляет — const int32 ArrayIndex = FFastGeoSurrogateBodyInstanceIndex::Decode(BodyInst->InstanceBodyIndex);
153     Вызывает check(IndexToBodyInstance.IsValidIndex(ArrayIndex))
154     Вызывает check(!IndexToBodyInstance[ArrayIndex])
155     Записывает в IndexToBodyInstance[ArrayIndex] значение BodyInst
162 Вызывает CreatePhysicsState()
```

<a id="sym-244190"></a>

## UFastGeoSurrogateComponent::UnregisterBodyInstances

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 165 · function

```
void UFastGeoSurrogateComponent::UnregisterBodyInstances()
```

AST · строки 165–179

```
167 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoSurrogateComponent::UnregisterBodyInstances)
173 Если (IsPhysicsStateCreated())
175   Вызывает DestroyPhysicsState()
178 Вызывает IndexToBodyInstance.Reset()
```

<a id="sym-244191"></a>

## UFastGeoSurrogateComponent::GetBodyInstance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 181 · function

```
FBodyInstance * UFastGeoSurrogateComponent::GetBodyInstance(FName BoneName,bool bGetWelded,int32 Index) const
```

AST · строки 181–194

```
183 Если (Index != INDEX_NONE && FFastGeoSurrogateBodyInstanceIndex::IsEncoded(Index))
185   Объявляет — const int32 LocalIndex = FFastGeoSurrogateBodyInstanceIndex::Decode(Index);
186   Если (IndexToBodyInstance.IsValidIndex(LocalIndex))
188     Вызывает check(IndexToBodyInstance[LocalIndex])
189     Возвращает IndexToBodyInstance[LocalIndex]
191   Возвращает nullptr
193 Возвращает Super::GetBodyInstance(BoneName, bGetWelded, Index)
```

<a id="sym-244192"></a>

## UFastGeoSurrogateComponent::GetPhysicsObjectById

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 196 · function

```
Chaos::FPhysicsObject * UFastGeoSurrogateComponent::GetPhysicsObjectById(Chaos::FPhysicsObjectId Id) const
```

AST · строки 196–218

```
200 Если (!FFastGeoSurrogateBodyInstanceIndex::IsEncoded(Id))
202   Возвращает nullptr
205 Объявляет — const int32 LocalIndex = FFastGeoSurrogateBodyInstanceIndex::Decode(Id);
206 Если (!IndexToBodyInstance.IsValidIndex(LocalIndex))
208   Возвращает nullptr
211 Объявляет — const FBodyInstance* BI = IndexToBodyInstance[LocalIndex];
212 Если (!BI || !BI->IsValidBodyInstance())
214   Возвращает nullptr
217 Возвращает BI->GetPhysicsActor()->GetPhysicsObject()
```

<a id="sym-244193"></a>

## UFastGeoSurrogateComponent::GetAllPhysicsObjects

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoSurrogateComponent.cpp, строка 220 · function

```
TArray<Chaos::FPhysicsObject * > UFastGeoSurrogateComponent::GetAllPhysicsObjects() const
```

AST · строки 220–232

```
222 Объявляет — TArray<Chaos::FPhysicsObject*> Result;
223 Вызывает Result.Reserve(IndexToBodyInstance.Num())
224 Перебор — for (const FBodyInstance* BI : IndexToBodyInstance)
226   Если (BI && BI->IsValidBodyInstance())
228     Вызывает Result.Add(BI->GetPhysicsActor()->GetPhysicsObject())
231 Возвращает Result
```

<a id="sym-244194"></a>

## FastGeo::LogDebugSelectionMessage

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 77 · function

```
void FastGeo::LogDebugSelectionMessage(const TCHAR * Message)
```

AST · строки 77–82

```
79 Вызывает UE_LOGF(LogFastGeoStreaming, Log, "%ls", LogSeparatorOuter)
80 Вызывает UE_LOGF(LogFastGeoStreaming, Log, "FastGeo Debug Selection Mode: %ls", Message)
81 Вызывает UE_LOGF(LogFastGeoStreaming, Log, "%ls", LogSeparatorOuter)
```

<a id="sym-244195"></a>

## FastGeo::GetHLODObject

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 84 · function

```
const IWorldPartitionHLODObject * FastGeo::GetHLODObject(const AActor * Actor)
```

AST · строки 84–95

```
86 Если (const AWorldPartitionHLOD* HLODActor = Cast<AWorldPartitionHLOD>(Actor))
88   Возвращает HLODActor
90 Если (const AWorldPartitionCustomHLOD* CustomHLODActor = Cast<AWorldPartitionCustomHLOD>(Actor))
92   Возвращает CustomHLODActor
94 Возвращает nullptr
```

<a id="sym-244196"></a>

## FastGeo::IsHLODActor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 97 · function

```
bool FastGeo::IsHLODActor(const AActor * Actor)
```

AST · строки 97–100

```
99 Возвращает GetHLODObject(Actor) != nullptr
```

<a id="sym-244197"></a>

## FastGeo::IsCollisionEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 102 · function

```
bool FastGeo::IsCollisionEnabled(const UPrimitiveComponent * Component)
```

AST · строки 102–105

```
104 Возвращает Component->IsCollisionEnabled() && !IsHLODActor(Component->GetOwner())
```

<a id="sym-244198"></a>

## FastGeo::GetComponentShortName

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 107 · function

```
FString FastGeo::GetComponentShortName(const UActorComponent * InComponent)
```

AST · строки 107–114

```
109 Объявляет — TStringBuilder<256> Builder;
110 Обновляет Builder операцией += с InComponent->GetOwner()->GetName()
111 Обновляет Builder операцией += с TEXT(".")
112 Обновляет Builder операцией += с InComponent->GetName()
113 Возвращает *Builder
```

<a id="sym-244199"></a>

## FastGeo::FTransformationStats::DumpStats

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 124 · function

```
void FastGeo::FTransformationStats::DumpStats(const TCHAR * InPrefixString)
```

AST · строки 124–139

```
126 Если (TotalActorCount)
128   Объявляет — const float FullyTransformedActorPercentage = TotalActorCount > 0 ? (100.f * FullyTransformableActorCount) / TotalActorCount : 0.f;
129   Объявляет — const float PartiallyTransformedActorPercentage = TotalActorCount > 0 ? (100.f * PartiallyTransformableActorCount) / TotalActorCount : 0.f;
130   Объявляет — const float TransformedComponentPercentage = TotalComponentCount > 0 ? (100.f * TransformedComponentCount) / TotalComponentCount : 0.f;
131   Объявляет — const int32 NonTransformableActorCount = FMath::Max(0, TotalActorCount - FullyTransformableActorCount - PartiallyTransformableActorCount);
132   Объявляет — const float NonTransformableActorPercentage = NonTransformableActorCount > 0 ? (100.f * NonTransformableActorCount) / TotalActorCount : 0.f;
134   Вызывает UE_CLOGF(FullyTransformableActorCount, LogFastGeoStreaming, Log, "%ls Transformable Actors (Full)    = %d (%3.1f%%)", InPrefixString, FullyTransformableActorCount, FullyTransformedActorPercentage)
135   Вызывает UE_CLOGF(PartiallyTransformableActorCount,LogFastGeoStreaming, Log, "%ls Transformable Actors (Partial) = %d (%3.1f%%)", InPrefixString, PartiallyTransformableActorCount, PartiallyTransformedActorPercentage)
136   Вызывает UE_CLOGF(TransformedComponentCount, LogFastGeoStreaming, Log, "%ls Transformable Components       = %d (%3.1f%%)", InPrefixString, TransformedComponentCount, TransformedComponentPercentage)
137   Вызывает UE_CLOGF(NonTransformableActorCount, LogFastGeoStreaming, Log, "%ls Non-Transformable Actors       = %d (%3.1f%%)", InPrefixString, NonTransformableActorCount, NonTransformableActorPercentage)
```

<a id="sym-244200"></a>

## FastGeo::GetFastGeoComponentType

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 142 · function

```
FFastGeoElementType FastGeo::GetFastGeoComponentType(TSubclassOf<USceneComponent> InClass)
```

AST · строки 142–166

```
144 Объявляет — static const TMap<TSubclassOf<USceneComponent>, FFastGeoElementType> FastGeoComponentTypeMapping = { { UStaticMeshComponent::StaticClass(), FFastGeoStaticMeshComponent::Type }, { UInstancedStaticMeshComponent::StaticClass(), FFastGeoInstancedStaticMeshComponent::Type }, { USkinnedMeshComponent::StaticClass(), FFastGeoSkinnedMeshComponent::Type }, { UInstancedSkinnedMeshComponent::StaticClass(), FFastGeoInstancedSkinnedMeshComponent::Type }, { UDecalComponent::StaticClass(), FFastGeoDecalComponent::Type }, { UPointLightComponent::StaticClass(), FFastGeoPointLightComponent::Type }, { USpotLightComponent::StaticClass(), FFastGeoSpotLightComponent::Type }, { URectLightComponent::StaticClass(), FFastGeoRectLightComponent::Type }, };
157 Цикл — for (UClass* Class = InClass; Class; Class = Class->GetSuperClass())
159   Если (const FFastGeoElementType* Found = FastGeoComponentTypeMapping.Find(Class))
161     Возвращает *Found
165 Возвращает FFastGeoElementType::Invalid
```

<a id="sym-244201"></a>

## UFastGeoTransformerSettings::PostLoad

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 172 · function

```
void UFastGeoTransformerSettings::PostLoad()
```

AST · строки 172–183

```
174 Вызывает Super::PostLoad()
176 Ветка препроцессора — #if WITH_EDITOR
178   Если (!HasAnyFlags(RF_ClassDefaultObject | RF_Transactional))
180     Вызывает SetFlags(RF_Transactional)
```

<a id="sym-244202"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::UFastGeoWorldPartitionRuntimeCellTransformer

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 185 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::UFastGeoWorldPartitionRuntimeCellTransformer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 185–196

```
186 Инициализирует — : Super(ObjectInitializer)
188 Ветка препроцессора — #if WITH_EDITOR
189   Если (GIsEditor && !IsTemplate())
191     Вызывает USelection::SelectionChangedEvent.AddUObject(this, &UFastGeoWorldPartitionRuntimeCellTransformer::OnSelectionChanged)
194   Записывает в EmbeddedSettings значение CreateDefaultSubobject<UFastGeoTransformerSettings>(TEXT("EmbeddedSettings"))
```

<a id="sym-244203"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 198 · function

```
void UFastGeoWorldPartitionRuntimeCellTransformer::Serialize(FArchive & Ar)
```

AST · строки 198–228

```
200 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
202 Вызывает Super::Serialize(Ar)
204 Ветка препроцессора — #if WITH_EDITOR
205   Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
207     Операция — Ar << bDebugMode
210   Если (Ar.IsLoading())
213     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FastGeoTransformerSettingAssets)
215       Записывает в EmbeddedSettings->AllowedActorClasses значение AllowedActorClasses_DEPRECATED
216       Записывает в EmbeddedSettings->AllowedExactActorClasses значение AllowedExactActorClasses_DEPRECATED
217       Записывает в EmbeddedSettings->AllowedComponentClasses значение AllowedComponentClasses_DEPRECATED
218       Записывает в EmbeddedSettings->AllowedExactComponentClasses значение AllowedExactComponentClasses_DEPRECATED
219       Записывает в EmbeddedSettings->DisallowedActorClasses значение DisallowedActorClasses_DEPRECATED
220       Записывает в EmbeddedSettings->DisallowedExactActorClasses значение DisallowedExactActorClasses_DEPRECATED
221       Записывает в EmbeddedSettings->DisallowedComponentClasses значение DisallowedComponentClasses_DEPRECATED
222       Записывает в EmbeddedSettings->DisallowedExactComponentClasses значение DisallowedExactComponentClasses_DEPRECATED
223       Записывает в EmbeddedSettings->IgnoredRemainingComponentClasses значение IgnoredRemainingComponentClasses_DEPRECATED
224       Записывает в EmbeddedSettings->IgnoredRemainingExactComponentClasses значение IgnoredRemainingExactComponentClasses_DEPRECATED
```

<a id="sym-244204"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::BeginDestroy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 246 · function

```
void UFastGeoWorldPartitionRuntimeCellTransformer::BeginDestroy()
```

AST · строки 246–254

```
248 Вызывает Super::BeginDestroy()
250 Если (GIsEditor && !IsTemplate())
252   Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
```

<a id="sym-244205"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsDebugMode

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 256 · function

```
bool UFastGeoWorldPartitionRuntimeCellTransformer::IsDebugMode() const
```

AST · строки 256–259

```
258 Возвращает bDebugMode || UFastGeoWorldPartitionRuntimeCellTransformer::IsDebugModeEnabled
```

<a id="sym-244206"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::OnSelectionChanged

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 261 · function

```
void UFastGeoWorldPartitionRuntimeCellTransformer::OnSelectionChanged(UObject * Object)
```

AST · строки 261–334

```
263 Если (bDebugSelectionMode && IsEnabled())
265   Если (!FFastGeoStreamingModule::IsFastGeoEnabled())
267     Вызывает FastGeo::LogDebugSelectionMessage(TEXT("Skipped - FastGeo.Enable is false."))
268     Завершает вызов без значения
271   Если (!UFastGeoWorldPartitionRuntimeCellTransformer::IsFastGeoTransformerEnabled)
273     Вызывает FastGeo::LogDebugSelectionMessage(TEXT("Skipped - FastGeo.EnableTransformer is false."))
274     Завершает вызов без значения
277   Объявляет — TArray<AActor*> SelectedActors;
278   Объявляет — TArray<AActor*> IgnoredActors;
280   Объявляет — TFunction<void(AActor* InActor)> AddActorToSelection = [this, &SelectedActors, &IgnoredActors, &AddActorToSelection](AActor* InActor) { if (!CanAlwaysIgnoreActor(InActor)) { const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(InActor); if (LevelInstance && LevelInstance->GetDesiredRuntimeBehavior() == ELevelInstanceRuntimeBehavior::Partitioned && InActor->GetWorld()) { if (const ULevelInstanceSubsystem* LevelInstanceSubsystem = InActor->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>()) { LevelInstanceSubsystem->ForEachActorInLevelInstance(LevelInstance, [&AddActorToSelection](AActor* Actor) { AddActorToSelection(Actor); return true; }); } } else { SelectedActors.Add(InActor); } } else if (IsValid(InActor)) { IgnoredActors.Add(InActor); } };
307   Если (USelection* Selection = Cast<USelection>(Object))
309     Цикл — for (int32 Index = 0; Index < Selection->Num(); Index++)
311       Если (AActor* SelectedActor = Cast<AActor>(Selection->GetSelectedObject(Index)))
313         Вызывает AddActorToSelection(SelectedActor)
318   Если (!SelectedActors.IsEmpty() || !IgnoredActors.IsEmpty())
320     Объявляет — TGuardValue<bool> Guard(FFastGeoTransformResult::bShouldCollectReasons, true);
322     Объявляет — FTransformationStats Stats;
323     Объявляет — TArray<FActorReport> ActorReports;
324     Объявляет — TArray<TPair<AActor*, FTransformableActor>> TransformableActors;
326     Если (!SelectedActors.IsEmpty())
328       Вызывает GatherTransformableActors(SelectedActors, SelectedActors[0]->GetLevel(), TransformableActors, Stats, &ActorReports)
331     Вызывает DumpDebugReport(TEXT("FastGeo Debug Selection Mode"), IgnoredActors, ActorReports, Stats)
```

<a id="sym-244207"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::OnSelectionChanged::__anon3d894eb40102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 281 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::OnSelectionChanged::__anon3d894eb40102(AActor* InActor)
```

Лямбда AST · строки 281–305

```
280 Захват лямбды — [this, &SelectedActors, &IgnoredActors, &AddActorToSelection]
282 Если (!CanAlwaysIgnoreActor(InActor))
284   Объявляет — const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(InActor);
285   Если (LevelInstance && LevelInstance->GetDesiredRuntimeBehavior() == ELevelInstanceRuntimeBehavior::Partitioned && InActor->GetWorld())
287     Если (const ULevelInstanceSubsystem* LevelInstanceSubsystem = InActor->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
289       Вызывает LevelInstanceSubsystem->ForEachActorInLevelInstance(LevelInstance, [&AddActorToSelection](AActor* Actor) { AddActorToSelection(Actor); return true; })
296   Иначе
298     Вызывает SelectedActors.Add(InActor)
301 Иначе
301   Если (IsValid(InActor))
303     Вызывает IgnoredActors.Add(InActor)
```

<a id="sym-244208"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::OnSelectionChanged::__anon3d894eb40102::__anon3d894eb40202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 290 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::OnSelectionChanged::__anon3d894eb40102::__anon3d894eb40202(AActor* Actor)
```

Лямбда AST · строки 290–293

```
289 Захват лямбды — [&AddActorToSelection]
291 Вызывает AddActorToSelection(Actor)
292 Возвращает true
```

<a id="sym-244209"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanAlwaysIgnoreActor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 336 · function

```
bool UFastGeoWorldPartitionRuntimeCellTransformer::CanAlwaysIgnoreActor(AActor * InActor) const
```

AST · строки 336–343

```
338 Возвращает InActor->IsA<AWorldSettings>() || InActor->IsA<AWorldDataLayers>() || InActor->IsA<ALevelInstanceEditorInstanceActor>() || InActor->Implements<ULevelInstanceEditorPivotInterface>() || FActorEditorUtils::IsABuilderBrush(InActor)
```

<a id="sym-244210"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::Transform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 345 · function

```
void UFastGeoWorldPartitionRuntimeCellTransformer::Transform(ULevel * InLevel)
```

AST · строки 345–508

```
347 Объявляет — const bool bIsDebugMode = IsDebugMode();
348 Объявляет — TGuardValue<bool> Guard(FFastGeoTransformResult::bShouldCollectReasons, bIsDebugMode);
350 Если (!FFastGeoStreamingModule::IsFastGeoEnabled() || !UFastGeoWorldPartitionRuntimeCellTransformer::IsFastGeoTransformerEnabled)
352   Завершает вызов без значения
355 Если (!FPhysScene::SupportsAsyncPhysicsStateCreation() || !FPhysScene::SupportsAsyncPhysicsStateDestruction())
358   Вызывает UE_LOGF(LogFastGeoStreaming, Error, "FastGeoStreaming Cell Transformer requires 'p.Chaos.EnableAsyncInitBody' to be enabled.")
359   Завершает вызов без значения
362 Вызывает check(InLevel)
363 Вызывает check(!UFastGeoWorldPartitionRuntimeCellTransformer::CurrentTransformer)
364 Объявляет — TGuardValue<UFastGeoWorldPartitionRuntimeCellTransformer*> GuardCurrentTransformer(UFastGeoWorldPartitionRuntimeCellTransformer::CurrentTransformer, this);
366 Объявляет — FTransformationStats Stats;
367 Объявляет — TArray<TPair<AActor*, FTransformableActor>> TransformableActors;
368 Объявляет — TArray<FActorReport> ActorReports;
369 Вызывает GatherTransformableActors(InLevel->Actors, InLevel, TransformableActors, Stats, bIsDebugMode ? &ActorReports : nullptr)
371 Если (!TransformableActors.IsEmpty())
373   Объявляет — const FString CellName = InLevel->GetWorldPartitionRuntimeCell() ? Cast<UObject>(InLevel->GetWorldPartitionRuntimeCell())->GetName() : TEXT("Cell");
374   Объявляет — UFastGeoContainer* FastGeo = NewObject<UFastGeoContainer>(InLevel, *FString::Printf(TEXT("FastGeoContainer_%s"), *CellName));
375   Вызывает InLevel->AddAssetUserData(FastGeo)
377   Объявляет — TUniquePtr<FFastGeoComponentCluster> LevelComponentCluster(new FFastGeoComponentCluster(FastGeo, *FString::Printf(TEXT("FastGeoComponentCluster_%s"), *CellName)));
379   Объявляет — TMap<int32, FFastGeoSurrogateBodyInstanceIndex> LevelSurrogateComponentBodyInstanceCounter;
380   Объявляет — TArray<FFastGeoSurrogateComponentDescriptor> LevelSurrogateComponentDescriptors;
382   Перебор — for (const TPair<AActor*, FTransformableActor>& Entry : TransformableActors)
384     Объявляет — AActor* Actor = Entry.Key;
386     Объявляет — FFastGeoComponentCluster* CurrentComponentCluster = LevelComponentCluster.Get();
387     Объявляет — TUniquePtr<FFastGeoHLOD> FastGeoHLOD;
388     Объявляет — const IWorldPartitionHLODObject* HLODActor = FastGeo::GetHLODObject(Actor);
389     Если (HLODActor)
391       Вызывает FastGeoHLOD.Reset(new FFastGeoHLOD(FastGeo, *FString::Printf(TEXT("FastGeoHLOD_%s"), *Actor->GetName())))
392       Вызывает FastGeoHLOD->SetSourceCellGuid(HLODActor->GetSourceCellGuid())
393       Вызывает FastGeoHLOD->SetRequireWarmup(HLODActor->DoesRequireWarmup())
395       Если (HLODActor->IsStandalone())
397         Вызывает FastGeoHLOD->SetStandaloneHLODGuid(HLODActor->GetStandaloneHLODGuid())
399       Иначе
399         Если (HLODActor->IsCustomHLOD())
401           Вызывает FastGeoHLOD->SetCustomHLODGuid(HLODActor->GetCustomHLODGuid())
404       Записывает в CurrentComponentCluster значение FastGeoHLOD.Get()
407     Объявляет — const TArray<UActorComponent*>& Components = Entry.Value.TransformableComponents;
408     Вызывает check(!Components.IsEmpty())
409     Перебор — for (UActorComponent* Component : Components)
411       Объявляет — FFastGeoElementType FastGeoComponentType = FastGeo::GetFastGeoComponentType(Component->GetClass());
412       Вызывает check(FastGeoComponentType.IsValid())
414       Объявляет — FFastGeoComponent& FastGeoComponent = CurrentComponentCluster->AddComponent(FastGeoComponentType);
415       Вызывает FastGeoComponent.InitializeFromComponent(Component)
417       Если (GetSettings().bGenerateSurrogateComponents)
419         Если (FFastGeoPrimitiveComponent* FastGeoPrimitiveComponent = FastGeoComponent.CastTo<FFastGeoPrimitiveComponent>(); FastGeoPrimitiveComponent && FastGeoPrimitiveComponent->IsCollisionEnabled())
421           Объявляет — UPrimitiveComponent* PrimitiveComponent = CastChecked<UPrimitiveComponent>(Component);
422           Объявляет — FFastGeoSurrogateComponentDescriptor ComponentDesc(*PrimitiveComponent);
423           Записывает в FastGeoPrimitiveComponent->SurrogateComponentDescriptorIndex значение LevelSurrogateComponentDescriptors.AddUnique(ComponentDesc)
424           Объявляет — FFastGeoSurrogateBodyInstanceIndex& NextAvailableInstanceBodyIndex = LevelSurrogateComponentBodyInstanceCounter.FindOrAdd(FastGeoPrimitiveComponent->SurrogateComponentDescriptorIndex, FFastGeoSurrogateBodyInstanceIndex::Encode(0));
425           Вызывает FastGeoPrimitiveComponent->ReserveSurrogateInstanceBodyIndices(NextAvailableInstanceBodyIndex)
431     Перебор — for (UActorComponent* Component : Components)
433       Вызывает Actor->RemoveOwnedComponent(Component)
434       Вызывает Component->MarkAsGarbage()
437     Объявляет — const bool bIsActorFullyTransformed = Entry.Value.bIsActorFullyTransformable;
438     Если (bIsActorFullyTransformed)
440       Записывает в InLevel->Actors[Entry.Value.ActorIndex] значение nullptr
442     Иначе
442       Если (USceneComponent* OldRootComponent = Actor->GetRootComponent(); OldRootComponent && !IsValid(OldRootComponent))
445         Объявляет — USceneComponent* NewRootComponent = NewObject<USceneComponent>(Actor);
446         Вызывает NewRootComponent->SetRelativeTransform(OldRootComponent->GetRelativeTransform())
447         Вызывает NewRootComponent->SetMobility(OldRootComponent->GetMobility())
448         Вызывает Actor->SetRootComponent(NewRootComponent)
450         Вызывает Actor->ForEachComponent<USceneComponent>(false, [OldRootComponent, NewRootComponent](USceneComponent* Component) { if (Component->GetAttachParent() == OldRootComponent) { Component->SetupAttachment(NewRootComponent); } })
459     Если (FastGeoHLOD.IsValid())
461       Вызывает check(FastGeoHLOD->HasComponents())
462       Вызывает FastGeo->AddComponentCluster(FastGeoHLOD.Get())
467   Если (LevelComponentCluster->HasComponents())
469     Вызывает FastGeo->AddComponentCluster(LevelComponentCluster.Get())
472   Если (LevelSurrogateComponentDescriptors.Num() > 0)
474     Объявляет — AFastGeoSurrogateActor* SurrogateActor = NewObject<AFastGeoSurrogateActor>(InLevel, AFastGeoSurrogateActor::StaticClass());
475     Если (const IWorldPartitionCell* Cell = InLevel->GetWorldPartitionRuntimeCell())
477       Вызывает SurrogateActor->SetActorLocation(Cell->GetCellBounds().GetCenter())
479     Записывает в SurrogateActor->SurrogateComponentDescriptors значение MoveTemp(LevelSurrogateComponentDescriptors)
480     Вызывает InLevel->Actors.Add(SurrogateActor)
481     Вызывает check(SurrogateActor->GetLevel() == InLevel)
483     Цикл — for (int32 DescriptorIndex = 0; DescriptorIndex < SurrogateActor->SurrogateComponentDescriptors.Num(); ++DescriptorIndex)
485       Объявляет — const FFastGeoSurrogateComponentDescriptor& ComponentDesc = SurrogateActor->SurrogateComponentDescriptors[DescriptorIndex];
486       Объявляет — UFastGeoSurrogateComponent* SurrogateComp = NewObject<UFastGeoSurrogateComponent>(SurrogateActor);
487       Вызывает SurrogateActor->AddInstanceComponent(SurrogateComp)
488       Записывает в SurrogateComp->DescriptorIndex значение DescriptorIndex
489       Вызывает SurrogateComp->SetSurrogateComponentDescriptor(ComponentDesc)
490       Вызывает SurrogateComp->SetupAttachment(SurrogateActor->GetRootComponent())
493     Записывает в FastGeo->SurrogateActor значение SurrogateActor
497   Вызывает FastGeo->OnCreated()
500 Вызывает InLevel->Actors.Remove(nullptr)
502 Если (bIsDebugMode)
504   Объявляет — const FString Title = FString::Printf(TEXT("FastGeo Debug Mode: Level '%s'"), *InLevel->GetPathName());
505   Объявляет — TArray<AActor*> EmptyIgnored;
506   Вызывает DumpDebugReport(*Title, EmptyIgnored, ActorReports, Stats)
```

<a id="sym-244211"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::Transform::__anon3d894eb40302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 451 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::Transform::__anon3d894eb40302(USceneComponent* Component)
```

Лямбда AST · строки 451–456

```
450 Захват лямбды — [OldRootComponent, NewRootComponent]
452 Если (Component->GetAttachParent() == OldRootComponent)
454   Вызывает Component->SetupAttachment(NewRootComponent)
```

<a id="sym-244212"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::ForEachIgnoredComponentClass

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 510 · function

```
void UFastGeoWorldPartitionRuntimeCellTransformer::ForEachIgnoredComponentClass(TFunctionRef<bool (const TSubclassOf<UActorComponent> &)> Func) const
```

AST · строки 510–530

```
512 Вызывает Super::ForEachIgnoredComponentClass(Func)
514 Объявляет — const UFastGeoTransformerSettings& EffectiveSettings = GetSettings();
516 Перебор — for (const TSubclassOf<UActorComponent>& IgnoredRemainingComponentClass : EffectiveSettings.IgnoredRemainingComponentClasses)
518   Если (!Func(IgnoredRemainingComponentClass))
520     Завершает вызов без значения
523 Перебор — for (const TSubclassOf<UActorComponent>& BuiltinIgnoredRemainingComponentClass : BuiltinIgnoredRemainingComponentClasses)
525   Если (!Func(BuiltinIgnoredRemainingComponentClass))
527     Завершает вызов без значения
```

<a id="sym-244213"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::ForEachIgnoredExactComponentClass

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 532 · function

```
void UFastGeoWorldPartitionRuntimeCellTransformer::ForEachIgnoredExactComponentClass(TFunctionRef<bool (const TSubclassOf<UActorComponent> &)> Func) const
```

AST · строки 532–552

```
534 Вызывает Super::ForEachIgnoredExactComponentClass(Func)
536 Объявляет — const UFastGeoTransformerSettings& EffectiveSettings = GetSettings();
538 Перебор — for (const TSubclassOf<UActorComponent>& IgnoredRemainingExactComponentClass : EffectiveSettings.IgnoredRemainingExactComponentClasses)
540   Если (!Func(IgnoredRemainingExactComponentClass))
542     Завершает вызов без значения
545 Перебор — for (const TSubclassOf<UActorComponent>& BuiltinIgnoredRemainingExactComponentClass : BuiltinIgnoredRemainingExactComponentClasses)
547   Если (!Func(BuiltinIgnoredRemainingExactComponentClass))
549     Завершает вызов без значения
```

<a id="sym-244214"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::BuildActorsReferencesMap

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 554 · function

```
TMap<AActor *,TArray<AActor * >> UFastGeoWorldPartitionRuntimeCellTransformer::BuildActorsReferencesMap(const TArray<AActor * > & InActors)
```

AST · строки 554–631

```
556 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoWorldPartitionRuntimeCellTransformer::BuildActorsReferencesMap)
558 Объявляет — TMap<AActor*, TArray<AActor*>> ReferencedActors;
559 Объявляет — TSet<UObject*> VisitedObjects;
562 Перебор — for (AActor* ReferencingActor : InActors)
564   Если (!IsValid(ReferencingActor))
566     Переходит к следующей итерации — continue;
569   Если (CanAlwaysIgnoreActor(ReferencingActor))
571     Переходит к следующей итерации — continue;
575   Если (ReferencingActor->IsEditorOnly())
577     Переходит к следующей итерации — continue;
580   Вызывает VisitedObjects.Reset()
581   Вызывает VisitedObjects.Add(ReferencingActor)
583   Вызывает ReferencingActor->GetClass()->Visit(ReferencingActor, [&ReferencingActor, &ReferencedActors, &VisitedObjects](const FPropertyVisitorContext& Context) -> EPropertyVisitorControlFlow { const FPropertyVisitorPath& Path = Context.Path; const FPropertyVisitorData& Data = Context.Data; const FProperty* Property = Path.Top().Property; // Step over editor only properties if (Property->IsEditorOnlyProperty()) { return EPropertyVisitorControlFlow::StepOver; } if (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property)) { if (UObject* PropertyObject = ObjectProperty->GetObjectPropertyValue(Data.PropertyData)) { bool bWasAlreadyInSet; VisitedObjects.Add(PropertyObject, &bWasAlreadyInSet); if (bWasAlreadyInSet) { return EPropertyVisitorControlFlow::StepOver; } AActor* ReferencedActor = Cast<AActor>(PropertyObject); if (!ReferencedActor) { ReferencedActor = PropertyObject->GetTypedOuter<AActor>(); } if (ReferencedActor && !ReferencedActor->HasAnyFlags(RF_ClassDefaultObject) && ReferencedActor != ReferencingActor) { ReferencedActors.FindOrAdd(ReferencedActor).Add(ReferencingActor); } // Constrain visitor to properties of objects that have ReferencingActor in their outer chain if (!PropertyObject->IsIn(ReferencingActor)) { return EPropertyVisitorControlFlow::StepOver; } } } return EPropertyVisitorControlFlow::StepInto; }, FPropertyVisitorContext::EScope::ObjectRefs)
630 Возвращает ReferencedActors
```

<a id="sym-244215"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::BuildActorsReferencesMap::__anon3d894eb40402

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 584 · function

```
EPropertyVisitorControlFlow UFastGeoWorldPartitionRuntimeCellTransformer::BuildActorsReferencesMap::__anon3d894eb40402(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 584–627

```
583 Захват лямбды — [&ReferencingActor, &ReferencedActors, &VisitedObjects]
585 Объявляет — const FPropertyVisitorPath& Path = Context.Path;
586 Объявляет — const FPropertyVisitorData& Data = Context.Data;
587 Объявляет — const FProperty* Property = Path.Top().Property;
590 Если (Property->IsEditorOnlyProperty())
592   Возвращает EPropertyVisitorControlFlow::StepOver
595 Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
597   Если (UObject* PropertyObject = ObjectProperty->GetObjectPropertyValue(Data.PropertyData))
599     Объявляет — bool bWasAlreadyInSet;
600     Вызывает VisitedObjects.Add(PropertyObject, &bWasAlreadyInSet)
602     Если (bWasAlreadyInSet)
604       Возвращает EPropertyVisitorControlFlow::StepOver
607     Объявляет — AActor* ReferencedActor = Cast<AActor>(PropertyObject);
608     Если (!ReferencedActor)
610       Записывает в ReferencedActor значение PropertyObject->GetTypedOuter<AActor>()
613     Если (ReferencedActor && !ReferencedActor->HasAnyFlags(RF_ClassDefaultObject) && ReferencedActor != ReferencingActor)
615       Вызывает ReferencedActors.FindOrAdd(ReferencedActor).Add(ReferencingActor)
619     Если (!PropertyObject->IsIn(ReferencingActor))
621       Возвращает EPropertyVisitorControlFlow::StepOver
626 Возвращает EPropertyVisitorControlFlow::StepInto
```

<a id="sym-244216"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 633 · function

```
void UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors(const TArray<AActor * > & InActors,const ULevel * InLevel,TArray<TPair<AActor *,FTransformableActor>> & OutTransformableActors,FTransformationStats & OutStats,TArray<FActorReport> * OutReports)
```

AST · строки 633–786

```
635 Операция — struct FEvaluatedActor { bool bIsFullyTransformable = false; FFastGeoTransformResult Result = EFastGeoTransform::Allow; TOptional<FTransformableActor> TransformData; bool IsTransformable() const { return TransformData.IsSet(); } void RejectTransformation() { TransformData.Reset(); } }
645 Объявляет — TMap<AActor*, FEvaluatedActor> EvaluatedActors;
648 Объявляет — auto EvaluateActor = [this, &EvaluatedActors](AActor* InActor) -> FEvaluatedActor& { if (FEvaluatedActor* Cached = EvaluatedActors.Find(InActor)) { return *Cached; } FEvaluatedActor& Entry = EvaluatedActors.Add(InActor); TArray<UActorComponent*> TempComponents; Entry.Result = CanTransformActor(InActor, Entry.bIsFullyTransformable, TempComponents); if (Entry.Result.GetResult() != EFastGeoTransform::Allow) { Entry.bIsFullyTransformable = false; } return Entry; };
665 Объявляет — TMap<const AActor*, int32> ActorReportIndices;
666 Цикл — for (int32 ActorIndex = 0; ActorIndex < InActors.Num(); ++ActorIndex)
668   Объявляет — AActor* Actor = InActors[ActorIndex];
669   Если (IsValid(Actor) && !CanAlwaysIgnoreActor(Actor))
671     Операция — OutStats.TotalActorCount++
672     Обновляет OutStats.TotalComponentCount операцией += с Actor->GetComponents().Num()
674     Объявляет — TArray<FComponentReport>* ComponentReports = nullptr;
675     Если (OutReports)
677       Вызывает ActorReportIndices.Add(Actor, OutReports->Num())
678       Объявляет — FActorReport& ActorReport = OutReports->AddDefaulted_GetRef();
679       Записывает в ActorReport.Actor значение Actor
680       Записывает в ComponentReports значение &ActorReport.ComponentReports
683     Объявляет — bool bIsActorFullyTransformable;
684     Объявляет — TArray<UActorComponent*> TransformableComponents;
685     Объявляет — FFastGeoTransformResult ActorTransformResult = CanTransformActor(Actor, bIsActorFullyTransformable, TransformableComponents, ComponentReports);
687     Если (OutReports)
689       Объявляет — FActorReport& ActorReport = (*OutReports)[ActorReportIndices[Actor]];
690       Записывает в ActorReport.Result значение ActorTransformResult.GetResult()
691       Записывает в ActorReport.Reason значение ActorTransformResult.GetReason()
694     Объявляет — FEvaluatedActor& EvaluatedActor = EvaluatedActors.Add(Actor);
695     Записывает в EvaluatedActor.Result значение MoveTemp(ActorTransformResult)
697     Если (EvaluatedActor.Result.GetResult() == EFastGeoTransform::Allow)
699       Записывает в EvaluatedActor.bIsFullyTransformable значение bIsActorFullyTransformable
701       Вызывает TransformableComponents.Sort([](const UActorComponent& A, const UActorComponent& B) { return A.GetPathName() < B.GetPathName(); })
705       Вызывает EvaluatedActor.TransformData.Emplace(FTransformableActor{ ActorIndex, bIsActorFullyTransformable, MoveTemp(TransformableComponents) })
710 Объявляет — TMap<AActor*, TArray<AActor*>> ReferencedActors = BuildActorsReferencesMap(InLevel->Actors);
713 Перебор — for (const TPair<AActor*, TArray<AActor*>>& RefPair : ReferencedActors)
715   Перебор — for (AActor* Referencer : RefPair.Value)
717     Вызывает EvaluateActor(Referencer)
721 Перебор — for (TPair<AActor*, FEvaluatedActor>& Pair : EvaluatedActors)
723   Объявляет — AActor* Actor = Pair.Key;
724   Объявляет — FEvaluatedActor& EvaluatedActor = Pair.Value;
727   Если (!EvaluatedActor.IsTransformable())
729     Переходит к следующей итерации — continue;
735   Если (const TArray<AActor*>* Referencers = ReferencedActors.Find(Actor))
737     Объявляет — AActor* const* FailingReferencerPtr = Referencers->FindByPredicate([&EvaluatedActors](AActor* InReferencer) { return !EvaluatedActors.FindChecked(InReferencer).bIsFullyTransformable; });
742     Если (FailingReferencerPtr)
744       Объявляет — AActor* FailingReferencer = *FailingReferencerPtr;
745       Объявляет — const FEvaluatedActor& ReferencerEval = EvaluatedActors.FindChecked(FailingReferencer);
746       Объявляет — const bool bReferencerIsTransformable = ReferencerEval.Result.GetResult() == EFastGeoTransform::Allow;
747       Объявляет — const FString& ReferencerReason = ReferencerEval.Result.GetReason();
748       Объявляет — FFastGeoTransformResult RejectResult(EFastGeoTransform::Reject, [Actor, FailingReferencer, bReferencerIsTransformable, &ReferencerReason] { const TCHAR* ReferencerDesc = bReferencerIsTransformable ? TEXT("non-fully transformed") : TEXT("non-transformable"); return FString::Printf(TEXT("Actor '%s' is referenced by a %s actor ('%s'%s)"), *Actor->GetName(), ReferencerDesc, *FailingReferencer->GetName(), *(ReferencerReason.IsEmpty() ? FString() : FString::Printf(TEXT(": %s"), *ReferencerReason))); });
754       Если (OutReports)
756         Объявляет — FActorReport& Report = (*OutReports)[ActorReportIndices.FindChecked(Actor)];
757         Записывает в Report.Result значение RejectResult.GetResult()
758         Записывает в Report.Reason значение RejectResult.GetReason()
759         Вызывает Report.ComponentReports.Empty()
762       Вызывает EvaluatedActor.RejectTransformation()
763       Переходит к следующей итерации — continue;
767   Обновляет OutStats.FullyTransformableActorCount операцией += с EvaluatedActor.bIsFullyTransformable ? 1 : 0
768   Обновляет OutStats.PartiallyTransformableActorCount операцией += с !EvaluatedActor.bIsFullyTransformable ? 1 : 0
769   Обновляет OutStats.TransformedComponentCount операцией += с EvaluatedActor.TransformData->TransformableComponents.Num()
773 Перебор — for (TPair<AActor*, FEvaluatedActor>& Pair : EvaluatedActors)
775   Объявляет — AActor* Actor = Pair.Key;
776   Объявляет — FEvaluatedActor& EvaluatedActor = Pair.Value;
777   Если (EvaluatedActor.IsTransformable())
779     Вызывает OutTransformableActors.Emplace(Actor, MoveTemp(EvaluatedActor.TransformData.GetValue()))
782 Вызывает OutTransformableActors.Sort([](const TPair<AActor*, FTransformableActor>& A, const TPair<AActor*, FTransformableActor>& B) { return A.Key->GetPathName() < B.Key->GetPathName(); })
```

<a id="sym-244217"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::FEvaluatedActor::IsTransformable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 641 · function

```
bool UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::FEvaluatedActor::IsTransformable() const
```

Возвращает результат TransformData.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–641

```
641 Возвращает TransformData.IsSet()
```

<a id="sym-244218"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::FEvaluatedActor::RejectTransformation

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 642 · function

```
void UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::FEvaluatedActor::RejectTransformation()
```

Передаёт управление TransformData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 642–642

```
642 Вызывает TransformData.Reset()
```

<a id="sym-244219"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::__anon3d894eb40502

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 649 · function

```
FEvaluatedActor & UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::__anon3d894eb40502(AActor* InActor)
```

Лямбда AST · строки 649–662

```
648 Захват лямбды — [this, &EvaluatedActors]
650 Если (FEvaluatedActor* Cached = EvaluatedActors.Find(InActor))
652   Возвращает *Cached
654 Объявляет — FEvaluatedActor& Entry = EvaluatedActors.Add(InActor);
655 Объявляет — TArray<UActorComponent*> TempComponents;
656 Записывает в Entry.Result значение CanTransformActor(InActor, Entry.bIsFullyTransformable, TempComponents)
657 Если (Entry.Result.GetResult() != EFastGeoTransform::Allow)
659   Записывает в Entry.bIsFullyTransformable значение false
661 Возвращает Entry
```

<a id="sym-244220"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::__anon3d894eb40602

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 702 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::__anon3d894eb40602(const UActorComponent& A, const UActorComponent& B)
```

Лямбда AST · строки 702–704

```
701 Захват лямбды — []
703 Возвращает A.GetPathName() < B.GetPathName()
```

<a id="sym-244221"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::__anon3d894eb40702

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 738 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::__anon3d894eb40702(AActor* InReferencer)
```

Лямбда AST · строки 738–740

```
737 Захват лямбды — [&EvaluatedActors]
739 Возвращает !EvaluatedActors.FindChecked(InReferencer).bIsFullyTransformable
```

<a id="sym-244222"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::__anon3d894eb40802

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 749 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::__anon3d894eb40802
```

Лямбда AST · строки 749–752

```
748 Захват лямбды — [Actor, FailingReferencer, bReferencerIsTransformable, &ReferencerReason]
750 Объявляет — const TCHAR* ReferencerDesc = bReferencerIsTransformable ? TEXT("non-fully transformed") : TEXT("non-transformable");
751 Возвращает FString::Printf(TEXT("Actor '%s' is referenced by a %s actor ('%s'%s)"), *Actor->GetName(), ReferencerDesc, *FailingReferencer->GetName(), *(ReferencerReason.IsEmpty() ? FString() : FString::Printf(TEXT(": %s"), *ReferencerReason)))
```

<a id="sym-244223"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::__anon3d894eb40902

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 783 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors::__anon3d894eb40902(const TPair<AActor*, FTransformableActor>& A, const TPair<AActor*, FTransformableActor>& B)
```

Лямбда AST · строки 783–785

```
782 Захват лямбды — []
784 Возвращает A.Key->GetPathName() < B.Key->GetPathName()
```

<a id="sym-244224"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::DumpDebugReport

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 788 · function

```
void UFastGeoWorldPartitionRuntimeCellTransformer::DumpDebugReport(const TCHAR * Title,const TArray<AActor * > & IgnoredActors,const TArray<FActorReport> & ActorReports,const FTransformationStats & Stats)
```

AST · строки 788–907

```
790 Объявляет — const int32 TotalSelected = IgnoredActors.Num() + Stats.TotalActorCount;
792 Вызывает UE_LOGF(LogFastGeoStreaming, Log, "%ls", FastGeo::LogSeparatorOuter)
794 Если (IgnoredActors.Num() > 0 && Stats.TotalActorCount == 0)
796   Вызывает UE_LOGF(LogFastGeoStreaming, Log, "%ls: %d actors (all always ignored)", Title, IgnoredActors.Num())
798 Иначе
798   Если (IgnoredActors.Num() > 0)
800     Вызывает UE_LOGF(LogFastGeoStreaming, Log, "%ls: %d actors (%d always ignored)", Title, TotalSelected, IgnoredActors.Num())
802   Иначе
804     Вызывает UE_LOGF(LogFastGeoStreaming, Log, "%ls: %d actors", Title, TotalSelected)
807 Вызывает UE_LOGF(LogFastGeoStreaming, Log, "%ls", FastGeo::LogSeparator)
810 Объявляет — int32 NumRejected = 0;
811 Объявляет — int32 NumAllowed = 0;
812 Перебор — for (const FActorReport& Report : ActorReports)
814   Если (Report.Result == EFastGeoTransform::Allow)
816     Операция — NumAllowed++
818   Иначе
820     Операция — NumRejected++
824 Объявляет — auto LogSectionHeader = [](const TCHAR* Title, int32 Count) { UE_LOGF(LogFastGeoStreaming, Log, ""); UE_LOGF(LogFastGeoStreaming, Log, "%ls", FastGeo::LogSeparator); UE_LOGF(LogFastGeoStreaming, Log, "%ls (%d):", Title, Count); UE_LOGF(LogFastGeoStreaming, Log, "%ls", FastGeo::LogSeparator); };
833 Если (IgnoredActors.Num() > 0)
835   Вызывает LogSectionHeader(TEXT("Ignored"), IgnoredActors.Num())
836   Перебор — for (const AActor* Actor : IgnoredActors)
838     Вызывает UE_LOGF(LogFastGeoStreaming, Log, "    * '%ls' (%ls)", *Actor->GetActorNameOrLabel(), *Actor->GetClass()->GetName())
842 Объявляет — auto GetComponentResultPrefix = [](EFastGeoTransform Result) -> const TCHAR* { switch (Result) { case EFastGeoTransform::Allow: return TEXT("Allow"); case EFastGeoTransform::Reject: return TEXT("Reject"); case EFastGeoTransform::Discard: return TEXT("Discard"); default: return TEXT("Unknown"); } };
853 Объявляет — auto LogComponentReports = [&GetComponentResultPrefix](const TArray<FComponentReport>& ComponentReports) { // Allowed components first, then rejected/discarded for (const FComponentReport& Comp : ComponentReports) { UE_CLOGF(Comp.Result == EFastGeoTransform::Allow, LogFastGeoStreaming, Log, "        - Allow: '%ls'", *Comp.Component->GetName()); } for (const FComponentReport& Comp : ComponentReports) { UE_CLOGF(Comp.Result != EFastGeoTransform::Allow, LogFastGeoStreaming, Log, "        - %ls: '%ls'%ls", GetComponentResultPrefix(Comp.Result), *Comp.Component->GetName(), *FString(Comp.Reason.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(" - %s"), *Comp.Reason))); } };
867 Если (NumRejected > 0)
869   Вызывает LogSectionHeader(TEXT("Rejected"), NumRejected)
870   Перебор — for (const FActorReport& Report : ActorReports)
872     Если (Report.Result != EFastGeoTransform::Allow)
874       Вызывает UE_LOGF(LogFastGeoStreaming, Log, "    * '%ls' - %ls", *Report.Actor->GetActorNameOrLabel(), *Report.Reason)
875       Если (!Report.ComponentReports.IsEmpty())
877         Вызывает LogComponentReports(Report.ComponentReports)
884 Если (NumAllowed > 0)
886   Вызывает LogSectionHeader(TEXT("Allowed"), NumAllowed)
887   Перебор — for (const FActorReport& Report : ActorReports)
889     Если (Report.Result == EFastGeoTransform::Allow)
891       Вызывает UE_LOGF(LogFastGeoStreaming, Log, "    * '%ls' (%d components)", *Report.Actor->GetActorNameOrLabel(), Report.ComponentReports.Num())
892       Вызывает LogComponentReports(Report.ComponentReports)
897 Вызывает UE_LOGF(LogFastGeoStreaming, Log, "%ls", FastGeo::LogSeparator)
899 Вызывает Stats.DumpStats(TEXT("  -"))
901 Если (!FPhysScene::SupportsAsyncPhysicsStateCreation() || !FPhysScene::SupportsAsyncPhysicsStateDestruction())
903   Вызывает UE_LOGF(LogFastGeoStreaming, Warning, "  - NOTE: FastGeoStreaming requires 'p.Chaos.EnableAsyncInitBody' to be enabled.")
906 Вызывает UE_LOGF(LogFastGeoStreaming, Log, "%ls", FastGeo::LogSeparatorOuter)
```

<a id="sym-244225"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::DumpDebugReport::__anon3d894eb40a02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 825 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::DumpDebugReport::__anon3d894eb40a02(const TCHAR* Title, int32 Count)
```

Лямбда AST · строки 825–830

```
824 Захват лямбды — []
826 Вызывает UE_LOGF(LogFastGeoStreaming, Log, "")
827 Вызывает UE_LOGF(LogFastGeoStreaming, Log, "%ls", FastGeo::LogSeparator)
828 Вызывает UE_LOGF(LogFastGeoStreaming, Log, "%ls (%d):", Title, Count)
829 Вызывает UE_LOGF(LogFastGeoStreaming, Log, "%ls", FastGeo::LogSeparator)
```

<a id="sym-244226"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::DumpDebugReport::__anon3d894eb40b02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 843 · function

```
const TCHAR * UFastGeoWorldPartitionRuntimeCellTransformer::DumpDebugReport::__anon3d894eb40b02(EFastGeoTransform Result)
```

Лямбда AST · строки 843–851

```
842 Захват лямбды — []
844 Выбор ветви — switch (Result)
846   Ветка EFastGeoTransform::Allow
846     Возвращает TEXT("Allow")
847   Ветка EFastGeoTransform::Reject
847     Возвращает TEXT("Reject")
848   Ветка EFastGeoTransform::Discard
848     Возвращает TEXT("Discard")
849   Ветка default
849     Возвращает TEXT("Unknown")
```

<a id="sym-244227"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::DumpDebugReport::__anon3d894eb40c02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 854 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::DumpDebugReport::__anon3d894eb40c02(const TArray<FComponentReport>& ComponentReports)
```

Лямбда AST · строки 854–864

```
853 Захват лямбды — [&GetComponentResultPrefix]
856 Перебор — for (const FComponentReport& Comp : ComponentReports)
858   Вызывает UE_CLOGF(Comp.Result == EFastGeoTransform::Allow, LogFastGeoStreaming, Log, "        - Allow: '%ls'", *Comp.Component->GetName())
860 Перебор — for (const FComponentReport& Comp : ComponentReports)
862   Вызывает UE_CLOGF(Comp.Result != EFastGeoTransform::Allow, LogFastGeoStreaming, Log, "        - %ls: '%ls'%ls", GetComponentResultPrefix(Comp.Result), *Comp.Component->GetName(), *FString(Comp.Reason.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(" - %s"), *Comp.Reason)))
```

<a id="sym-244228"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::FTransformationStats::DumpStats

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 909 · function

```
void UFastGeoWorldPartitionRuntimeCellTransformer::FTransformationStats::DumpStats(const TCHAR * InPrefixString) const
```

Границы Ctags · строки 909–924

```
911 Если (TotalActorCount)
913   Объявляет — const float FullyTransformedActorPercentage = TotalActorCount > 0 ? (100.f * FullyTransformableActorCount) / TotalActorCount : 0.f;
914   Объявляет — const float PartiallyTransformedActorPercentage = TotalActorCount > 0 ? (100.f * PartiallyTransformableActorCount) / TotalActorCount : 0.f;
915   Объявляет — const float TransformedComponentPercentage = TotalComponentCount > 0 ? (100.f * TransformedComponentCount) / TotalComponentCount : 0.f;
916   Объявляет — const int32 NonTransformableActorCount = FMath::Max(0, TotalActorCount - FullyTransformableActorCount - PartiallyTransformableActorCount);
917   Объявляет — const float NonTransformableActorPercentage = NonTransformableActorCount > 0 ? (100.f * NonTransformableActorCount) / TotalActorCount : 0.f;
919   Вызывает UE_CLOGF(FullyTransformableActorCount, LogFastGeoStreaming, Log, "%ls Transformable Actors (Full)    = %d (%3.1f%%)", InPrefixString, FullyTransformableActorCount, FullyTransformedActorPercentage)
920   Вызывает UE_CLOGF(PartiallyTransformableActorCount, LogFastGeoStreaming, Log, "%ls Transformable Actors (Partial) = %d (%3.1f%%)", InPrefixString, PartiallyTransformableActorCount, PartiallyTransformedActorPercentage)
921   Вызывает UE_CLOGF(TransformedComponentCount, LogFastGeoStreaming, Log, "%ls Transformable Components       = %d (%3.1f%%)", InPrefixString, TransformedComponentCount, TransformedComponentPercentage)
922   Вызывает UE_CLOGF(NonTransformableActorCount, LogFastGeoStreaming, Log, "%ls Non-Transformable Actors       = %d (%3.1f%%)", InPrefixString, NonTransformableActorCount, NonTransformableActorPercentage)
```

<a id="sym-244229"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedActorClass

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 926 · function

```
FFastGeoTransformResult UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedActorClass(AActor * InActor) const
```

AST · строки 926–986

```
928 Объявляет — const UFastGeoTransformerSettings& EffectiveSettings = GetSettings();
929 Объявляет — UClass* ActorClass = InActor->GetClass();
931 Перебор — for (TSubclassOf<AActor> DisallowedActorClass : EffectiveSettings.DisallowedActorClasses)
933   Если (ActorClass->IsChildOf(DisallowedActorClass))
935     Возвращает { EFastGeoTransform::Reject, [InActor, DisallowedActorClass] { return FString::Printf(TEXT("Actor %s class is child of a disallowed class (%s)"), *InActor->GetName(), *DisallowedActorClass->GetName()); } }
939 Перебор — for (TSubclassOf<AActor> DisallowedActorClass : BuiltinDisallowedActorClasses)
941   Если (ActorClass->IsChildOf(DisallowedActorClass))
943     Возвращает { EFastGeoTransform::Reject, [InActor, DisallowedActorClass] { return FString::Printf(TEXT("Actor %s class is child of a built-in disallowed class (%s)"), *InActor->GetName(), *DisallowedActorClass->GetName()); } }
947 Перебор — for (TSubclassOf<AActor> DisallowedExactActorClass : EffectiveSettings.DisallowedExactActorClasses)
949   Если (ActorClass == DisallowedExactActorClass)
951     Возвращает { EFastGeoTransform::Reject, [InActor, DisallowedExactActorClass] { return FString::Printf(TEXT("Actor %s class is a disallowed exact class (%s)"), *InActor->GetName(), *DisallowedExactActorClass->GetName()); } }
955 Перебор — for (TSubclassOf<AActor> AllowedActorClass : EffectiveSettings.AllowedActorClasses)
957   Если (ActorClass->IsChildOf(AllowedActorClass))
959     Возвращает EFastGeoTransform::Allow
963 Перебор — for (TSubclassOf<AActor> BuiltinAllowedActorClass : BuiltinAllowedActorClasses)
965   Если (ActorClass->IsChildOf(BuiltinAllowedActorClass))
967     Возвращает EFastGeoTransform::Allow
971 Перебор — for (TSubclassOf<AActor> AllowedExactActorClass : EffectiveSettings.AllowedExactActorClasses)
973   Если (ActorClass == AllowedExactActorClass)
975     Возвращает EFastGeoTransform::Allow
980 Если (InActor->Tags.Contains(FastGeo::NAME_FastGeo))
982   Возвращает EFastGeoTransform::Allow
985 Возвращает { EFastGeoTransform::Reject, [InActor, ActorClass] { return FString::Printf(TEXT("Actor %s class is an unsupported class (%s)"), *InActor->GetName(), *ActorClass->GetName()); } }
```

<a id="sym-244230"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedActorClass::__anon3d894eb40d02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 935 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedActorClass::__anon3d894eb40d02
```

Лямбда AST · строки 935–935

```
935 Захват лямбды — [InActor, DisallowedActorClass]
935 Возвращает FString::Printf(TEXT("Actor %s class is child of a disallowed class (%s)"), *InActor->GetName(), *DisallowedActorClass->GetName())
```

<a id="sym-244231"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedActorClass::__anon3d894eb40e02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 943 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedActorClass::__anon3d894eb40e02
```

Лямбда AST · строки 943–943

```
943 Захват лямбды — [InActor, DisallowedActorClass]
943 Возвращает FString::Printf(TEXT("Actor %s class is child of a built-in disallowed class (%s)"), *InActor->GetName(), *DisallowedActorClass->GetName())
```

<a id="sym-244232"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedActorClass::__anon3d894eb40f02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 951 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedActorClass::__anon3d894eb40f02
```

Лямбда AST · строки 951–951

```
951 Захват лямбды — [InActor, DisallowedExactActorClass]
951 Возвращает FString::Printf(TEXT("Actor %s class is a disallowed exact class (%s)"), *InActor->GetName(), *DisallowedExactActorClass->GetName())
```

<a id="sym-244233"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedActorClass::__anon3d894eb41002

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 985 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedActorClass::__anon3d894eb41002
```

Лямбда AST · строки 985–985

```
985 Захват лямбды — [InActor, ActorClass]
985 Возвращает FString::Printf(TEXT("Actor %s class is an unsupported class (%s)"), *InActor->GetName(), *ActorClass->GetName())
```

<a id="sym-244234"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsComponentMobilitySupported

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 988 · function

```
bool UFastGeoWorldPartitionRuntimeCellTransformer::IsComponentMobilitySupported(USceneComponent * InComponent,FString & OutReason) const
```

AST · строки 988–1015

```
990 Объявляет — bool bIsSupported = false;
991 Вызывает check(InComponent)
993 Объявляет — const EComponentMobility::Type Mobility = InComponent->GetMobility();
994 Если (InComponent->IsA<UDecalComponent>())
997   Записывает в bIsSupported значение true
999 Иначе
999   Если (InComponent->IsA<UPointLightComponent>() || InComponent->IsA<URectLightComponent>() || InComponent->IsA<USpotLightComponent>())
1002     Записывает в bIsSupported значение (Mobility != EComponentMobility::Movable)
1004   Иначе
1006     Записывает в bIsSupported значение (Mobility == EComponentMobility::Static)
1009 Если (!bIsSupported)
1011   Записывает в OutReason значение FString::Printf(TEXT("(%s) has unsupported Mobility: %s"), *InComponent->GetClass()->GetName(), *StaticEnum<EComponentMobility::Type>()->GetNameStringByValue((int64)Mobility))
1014 Возвращает bIsSupported
```

<a id="sym-244235"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1017 · function

```
FFastGeoTransformResult UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor(AActor * InActor,bool & bOutIsActorFullyTransformable,TArray<UActorComponent * > & OutTransformableComponents,TArray<FComponentReport> * OutComponentReports) const
```

AST · строки 1017–1210

```
1019 Записывает в bOutIsActorFullyTransformable значение false
1021 Объявляет — FFastGeoTransformResult AllowedActorClassResult = IsAllowedActorClass(InActor);
1022 Если (AllowedActorClassResult.GetResult() != EFastGeoTransform::Allow)
1024   Возвращает AllowedActorClassResult
1029 Объявляет — const UFastGeoTransformerSettings& EffectiveSettings = GetSettings();
1030 Объявляет — TArray<UActorComponent*> ActorComponents;
1031 Вызывает InActor->GetComponents(ActorComponents)
1033 Перебор — for (const UActorComponent* ActorComponent : ActorComponents)
1035   Объявляет — const UClass* ComponentClass = ActorComponent->GetClass();
1037   Перебор — for (TSubclassOf<UActorComponent> DisallowedComponentClass : EffectiveSettings.DisallowedActorsContainingComponentClasses)
1039     Если (ComponentClass->IsChildOf(DisallowedComponentClass))
1041       Возвращает { EFastGeoTransform::Reject, [InActor, ActorComponent, DisallowedComponentClass] { return FString::Printf(TEXT("Actor %s contains a component %s of disallowed class (%s)"), *InActor->GetName(), *FastGeo::GetComponentShortName(ActorComponent), *DisallowedComponentClass->GetName()); } }
1045   Перебор — for (TSubclassOf<UActorComponent> DisallowedExactComponentClass : EffectiveSettings.DisallowedActorsContainingExactComponentClasses)
1047     Если (ComponentClass == DisallowedExactComponentClass)
1049       Возвращает { EFastGeoTransform::Reject, [InActor, ActorComponent, DisallowedExactComponentClass] { return FString::Printf(TEXT("Actor %s contains a component %s of disallowed exact class (%s)"), *InActor->GetName(), *FastGeo::GetComponentShortName(ActorComponent), *DisallowedExactComponentClass->GetName()); } }
1055 Объявляет — FString Reason;
1057 Если (InActor->ActorHasTag(NAME_CellTransformerIgnoreActor))
1059   Возвращает { EFastGeoTransform::Reject, [InActor] { return FString::Printf(TEXT("Actor %s is tagged '%s'"), *InActor->GetName(), *NAME_CellTransformerIgnoreActor.ToString()); } }
1062 Если (InActor->ActorHasTag(FastGeo::NAME_NoFastGeo))
1064   Возвращает { EFastGeoTransform::Reject, [InActor] { return FString::Printf(TEXT("Actor %s is tagged '%s'"), *InActor->GetName(), *FastGeo::NAME_NoFastGeo.ToString()); } }
1067 Если (!IsActorTransformable(InActor, Reason))
1069   Возвращает { EFastGeoTransform::Reject, [InActor, Reason] { return FString::Printf(TEXT("Actor %s [%s]"), *InActor->GetName(), *Reason); } }
1074 Если (!InActor->GetLevel()->GetWorldPartitionRuntimeCell())
1076   Если (!InActor->GetIsSpatiallyLoaded())
1078     Объявляет — bool bHasRuntimeDataLayers = Algo::AnyOf(InActor->GetDataLayerInstances(), [](const UDataLayerInstance* DataLayer) { return DataLayer->IsRuntime(); });
1079     Если (!bHasRuntimeDataLayers)
1081       Возвращает { EFastGeoTransform::Reject, [InActor] { return FString::Printf(TEXT("Actor %s is non-spatially loaded"), *InActor->GetName()); } }
1086 Если (InActor->GetIsReplicated())
1088   Возвращает { EFastGeoTransform::Reject, [InActor] { return FString::Printf(TEXT("Actor %s is replicated"), *InActor->GetName()); } }
1091 Если (!InActor->GetRootComponent())
1093   Возвращает { EFastGeoTransform::Reject, [InActor] { return FString::Printf(TEXT("Actor %s RootComponent is invalid"), *InActor->GetName()); } }
1096 Вызывает Reason.Reset()
1097 Если (!IsComponentMobilitySupported(InActor->GetRootComponent(), Reason))
1099   Возвращает { EFastGeoTransform::Reject, [InActor, Reason] { return FString::Printf(TEXT("Actor %s RootComponent %s"), *InActor->GetName(), *Reason); } }
1102 Если (InActor->IsEditorOnly())
1104   Возвращает { EFastGeoTransform::Reject, [InActor] { return FString::Printf(TEXT("Actor %s is editor-only"), *InActor->GetName()); } }
1107 Если (InActor->Children.Num())
1109   Возвращает { EFastGeoTransform::Reject, [InActor] { return FString::Printf(TEXT("Actor %s has children"), *InActor->GetName()); } }
1112 Если (InActor->IsChildActor())
1114   Возвращает { EFastGeoTransform::Reject, [InActor] { return FString::Printf(TEXT("Actor %s is a child actor"), *InActor->GetName()); } }
1117 Если (IsBlueprintActorWithLogic(InActor))
1119   Возвращает { EFastGeoTransform::Reject, [InActor] { return FString::Printf(TEXT("Actor %s is a Blueprint Actor with logic"), *InActor->GetName()); } }
1123 Объявляет — TArray<UActorComponent*> TransformResults[EnumToIndex(EFastGeoTransform::MAX)];
1124 Вызывает InActor->ForEachComponent<UActorComponent>(false, [this, &TransformResults, OutComponentReports](UActorComponent* Component) { FFastGeoTransformResult TransformComponentResult = CanTransformComponent(Component); TransformResults[TransformComponentResult.GetResultIndex()].Add(Component); if (OutComponentReports) { OutComponentReports->Add({ Component, TransformComponentResult.GetResult(), TransformComponentResult.GetReason() }); } })
1134 Если (TransformResults[EnumToIndex(EFastGeoTransform::Allow)].IsEmpty())
1136   Возвращает { EFastGeoTransform::Reject, [InActor] { return FString::Printf(TEXT("Actor %s has no transformable components"), *InActor->GetName()); } }
1140 Записывает в bOutIsActorFullyTransformable значение TransformResults[EnumToIndex(EFastGeoTransform::Reject)].IsEmpty()
1147 Если (!bOutIsActorFullyTransformable)
1149   Перебор — for (UActorComponent* Component : TransformResults[EnumToIndex(EFastGeoTransform::Allow)])
1151     Если (Component->HasAnyFlags(RF_DefaultSubObject))
1153       Возвращает { EFastGeoTransform::Reject, [InActor, Component] { return FString::Printf(TEXT("Actor %s cannot be partially transformed: component %s is a default subobject that would be recreated by the constructor at load time"), *InActor->GetName(), *FastGeo::GetComponentShortName(Component)); } }
1164 Объявляет — const int32 NonDiscardableCount = TransformResults[EnumToIndex(EFastGeoTransform::Allow)].Num() + TransformResults[EnumToIndex(EFastGeoTransform::Reject)].Num();
1165 Если (NonDiscardableCount > 1)
1167   Объявляет — auto HasDestroyAfterFadeDecal = [](const TArray<UActorComponent*>& Components, UActorComponent*& OutComponent) { for (UActorComponent* Component : Components) { if (UDecalComponent* DecalComp = Cast<UDecalComponent>(Component)) { if (DecalComp->bDestroyOwnerAfterFade && (DecalComp->GetFadeDuration() > 0.0f || DecalComp->GetFadeStartDelay() > 0.0f)) { OutComponent = Component; return true; } } } return false; };
1183   Объявляет — UActorComponent* FadingDecal = nullptr;
1184   Если (HasDestroyAfterFadeDecal(TransformResults[EnumToIndex(EFastGeoTransform::Allow)], FadingDecal) || HasDestroyAfterFadeDecal(TransformResults[EnumToIndex(EFastGeoTransform::Reject)], FadingDecal))
1186     Возвращает { EFastGeoTransform::Reject, [InActor, FadingDecal] { return FString::Printf(TEXT("Actor %s has component %s with bDestroyOwnerAfterFade which cannot cascade destruction to sibling components"), *InActor->GetName(), *FastGeo::GetComponentShortName(FadingDecal)); } }
1193 Если (UBlueprint::GetBlueprintFromClass(InActor->GetClass()) && !bOutIsActorFullyTransformable)
1195   Возвращает { EFastGeoTransform::Reject, [InActor] { return FString::Printf(TEXT("Blueprint actor %s has non-transformable components"), *InActor->GetName()); } }
1198 Вызывает Reason.Reset()
1199 Если (!IsFullyTransformedActorDeletable(InActor, Reason))
1201   Записывает в bOutIsActorFullyTransformable значение false
1202   Если (UBlueprint::GetBlueprintFromClass(InActor->GetClass()))
1204     Возвращает { EFastGeoTransform::Reject, [InActor, Reason] { return FString::Printf(TEXT("Blueprint actor %s can't be deleted [%s]"), *InActor->GetName(), *Reason); } }
1208 Записывает в OutTransformableComponents значение MoveTemp(TransformResults[EnumToIndex(EFastGeoTransform::Allow)])
1209 Возвращает EFastGeoTransform::Allow
```

<a id="sym-244236"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1041 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41102
```

Лямбда AST · строки 1041–1041

```
1041 Захват лямбды — [InActor, ActorComponent, DisallowedComponentClass]
1041 Возвращает FString::Printf(TEXT("Actor %s contains a component %s of disallowed class (%s)"), *InActor->GetName(), *FastGeo::GetComponentShortName(ActorComponent), *DisallowedComponentClass->GetName())
```

<a id="sym-244237"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1049 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41202
```

Лямбда AST · строки 1049–1049

```
1049 Захват лямбды — [InActor, ActorComponent, DisallowedExactComponentClass]
1049 Возвращает FString::Printf(TEXT("Actor %s contains a component %s of disallowed exact class (%s)"), *InActor->GetName(), *FastGeo::GetComponentShortName(ActorComponent), *DisallowedExactComponentClass->GetName())
```

<a id="sym-244238"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1059 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41302
```

Лямбда AST · строки 1059–1059

```
1059 Захват лямбды — [InActor]
1059 Возвращает FString::Printf(TEXT("Actor %s is tagged '%s'"), *InActor->GetName(), *NAME_CellTransformerIgnoreActor.ToString())
```

<a id="sym-244239"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41402

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1064 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41402
```

Лямбда AST · строки 1064–1064

```
1064 Захват лямбды — [InActor]
1064 Возвращает FString::Printf(TEXT("Actor %s is tagged '%s'"), *InActor->GetName(), *FastGeo::NAME_NoFastGeo.ToString())
```

<a id="sym-244240"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41502

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1069 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41502
```

Лямбда AST · строки 1069–1069

```
1069 Захват лямбды — [InActor, Reason]
1069 Возвращает FString::Printf(TEXT("Actor %s [%s]"), *InActor->GetName(), *Reason)
```

<a id="sym-244241"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41602

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1078 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41602(const UDataLayerInstance* DataLayer)
```

Лямбда AST · строки 1078–1078

```
1078 Захват лямбды — []
1078 Возвращает DataLayer->IsRuntime()
```

<a id="sym-244242"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41702

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1081 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41702
```

Лямбда AST · строки 1081–1081

```
1081 Захват лямбды — [InActor]
1081 Возвращает FString::Printf(TEXT("Actor %s is non-spatially loaded"), *InActor->GetName())
```

<a id="sym-244243"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41802

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1088 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41802
```

Лямбда AST · строки 1088–1088

```
1088 Захват лямбды — [InActor]
1088 Возвращает FString::Printf(TEXT("Actor %s is replicated"), *InActor->GetName())
```

<a id="sym-244244"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41902

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1093 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41902
```

Лямбда AST · строки 1093–1093

```
1093 Захват лямбды — [InActor]
1093 Возвращает FString::Printf(TEXT("Actor %s RootComponent is invalid"), *InActor->GetName())
```

<a id="sym-244245"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41a02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1099 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41a02
```

Лямбда AST · строки 1099–1099

```
1099 Захват лямбды — [InActor, Reason]
1099 Возвращает FString::Printf(TEXT("Actor %s RootComponent %s"), *InActor->GetName(), *Reason)
```

<a id="sym-244246"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41b02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1104 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41b02
```

Лямбда AST · строки 1104–1104

```
1104 Захват лямбды — [InActor]
1104 Возвращает FString::Printf(TEXT("Actor %s is editor-only"), *InActor->GetName())
```

<a id="sym-244247"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41c02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1109 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41c02
```

Лямбда AST · строки 1109–1109

```
1109 Захват лямбды — [InActor]
1109 Возвращает FString::Printf(TEXT("Actor %s has children"), *InActor->GetName())
```

<a id="sym-244248"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41d02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1114 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41d02
```

Лямбда AST · строки 1114–1114

```
1114 Захват лямбды — [InActor]
1114 Возвращает FString::Printf(TEXT("Actor %s is a child actor"), *InActor->GetName())
```

<a id="sym-244249"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41e02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1119 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41e02
```

Лямбда AST · строки 1119–1119

```
1119 Захват лямбды — [InActor]
1119 Возвращает FString::Printf(TEXT("Actor %s is a Blueprint Actor with logic"), *InActor->GetName())
```

<a id="sym-244250"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41f02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1125 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb41f02(UActorComponent* Component)
```

Лямбда AST · строки 1125–1132

```
1124 Захват лямбды — [this, &TransformResults, OutComponentReports]
1126 Объявляет — FFastGeoTransformResult TransformComponentResult = CanTransformComponent(Component);
1127 Вызывает TransformResults[TransformComponentResult.GetResultIndex()].Add(Component)
1128 Если (OutComponentReports)
1130   Вызывает OutComponentReports->Add({ Component, TransformComponentResult.GetResult(), TransformComponentResult.GetReason() })
```

<a id="sym-244251"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb42002

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1136 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb42002
```

Лямбда AST · строки 1136–1136

```
1136 Захват лямбды — [InActor]
1136 Возвращает FString::Printf(TEXT("Actor %s has no transformable components"), *InActor->GetName())
```

<a id="sym-244252"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb42102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1153 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb42102
```

Лямбда AST · строки 1153–1153

```
1153 Захват лямбды — [InActor, Component]
1153 Возвращает FString::Printf(TEXT("Actor %s cannot be partially transformed: component %s is a default subobject that would be recreated by the constructor at load time"), *InActor->GetName(), *FastGeo::GetComponentShortName(Component))
```

<a id="sym-244253"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb42202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1168 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb42202(const TArray<UActorComponent*>& Components, UActorComponent*& OutComponent)
```

Лямбда AST · строки 1168–1181

```
1167 Захват лямбды — []
1169 Перебор — for (UActorComponent* Component : Components)
1171   Если (UDecalComponent* DecalComp = Cast<UDecalComponent>(Component))
1173     Если (DecalComp->bDestroyOwnerAfterFade && (DecalComp->GetFadeDuration() > 0.0f || DecalComp->GetFadeStartDelay() > 0.0f))
1175       Записывает в OutComponent значение Component
1176       Возвращает true
1180 Возвращает false
```

<a id="sym-244254"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb42302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1186 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb42302
```

Лямбда AST · строки 1186–1186

```
1186 Захват лямбды — [InActor, FadingDecal]
1186 Возвращает FString::Printf(TEXT("Actor %s has component %s with bDestroyOwnerAfterFade which cannot cascade destruction to sibling components"), *InActor->GetName(), *FastGeo::GetComponentShortName(FadingDecal))
```

<a id="sym-244255"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb42402

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1195 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb42402
```

Лямбда AST · строки 1195–1195

```
1195 Захват лямбды — [InActor]
1195 Возвращает FString::Printf(TEXT("Blueprint actor %s has non-transformable components"), *InActor->GetName())
```

<a id="sym-244256"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb42502

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1204 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor::__anon3d894eb42502
```

Лямбда AST · строки 1204–1204

```
1204 Захват лямбды — [InActor, Reason]
1204 Возвращает FString::Printf(TEXT("Blueprint actor %s can't be deleted [%s]"), *InActor->GetName(), *Reason)
```

<a id="sym-244257"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1212 · function

```
FFastGeoTransformResult UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass(UActorComponent * InComponent) const
```

AST · строки 1212–1272

```
1214 Объявляет — const UFastGeoTransformerSettings& EffectiveSettings = GetSettings();
1216 Объявляет — FFastGeoElementType FastGeoComponentType = FastGeo::GetFastGeoComponentType(InComponent->GetClass());
1217 Если (!FastGeoComponentType.IsValid())
1219   Возвращает { EFastGeoTransform::Reject, [InComponent] { return FString::Printf(TEXT("Component %s class is unsupported (%s)"), *FastGeo::GetComponentShortName(InComponent), *InComponent->GetClass()->GetName()); } }
1222 Объявляет — UClass* ComponentClass = InComponent->GetClass();
1223 Перебор — for (TSubclassOf<UActorComponent> DisallowedComponentClass : EffectiveSettings.DisallowedComponentClasses)
1225   Если (ComponentClass->IsChildOf(DisallowedComponentClass))
1227     Возвращает { EFastGeoTransform::Reject, [InComponent, DisallowedComponentClass] { return FString::Printf(TEXT("Component %s class is child of a disallowed class (%s)"), *FastGeo::GetComponentShortName(InComponent), *DisallowedComponentClass->GetName()); } }
1231 Перебор — for (TSubclassOf<UActorComponent> BuiltinDisallowedComponentClass : BuiltinDisallowedComponentClasses)
1233   Если (ComponentClass->IsChildOf(BuiltinDisallowedComponentClass))
1235     Возвращает { EFastGeoTransform::Reject, [InComponent, BuiltinDisallowedComponentClass] { return FString::Printf(TEXT("Component %s class is child of a built-in disallowed class (%s)"), *FastGeo::GetComponentShortName(InComponent), *BuiltinDisallowedComponentClass->GetName()); } }
1239 Перебор — for (TSubclassOf<UActorComponent> DisallowedExactComponentClass : EffectiveSettings.DisallowedExactComponentClasses)
1241   Если (ComponentClass == DisallowedExactComponentClass)
1243     Возвращает { EFastGeoTransform::Reject, [InComponent, DisallowedExactComponentClass] { return FString::Printf(TEXT("Component %s class is a disallowed exact class (%s)"), *FastGeo::GetComponentShortName(InComponent), *DisallowedExactComponentClass->GetName()); } }
1247 Перебор — for (TSubclassOf<UActorComponent> AllowedComponentClass : EffectiveSettings.AllowedComponentClasses)
1249   Если (ComponentClass->IsChildOf(AllowedComponentClass))
1251     Возвращает EFastGeoTransform::Allow
1255 Перебор — for (TSubclassOf<UActorComponent> BuiltinAllowedComponentClass : BuiltinAllowedComponentClasses)
1257   Если (ComponentClass->IsChildOf(BuiltinAllowedComponentClass))
1259     Возвращает EFastGeoTransform::Allow
1263 Перебор — for (TSubclassOf<UActorComponent> AllowedExactComponentClass : EffectiveSettings.AllowedExactComponentClasses)
1265   Если (ComponentClass == AllowedExactComponentClass)
1267     Возвращает EFastGeoTransform::Allow
1271 Возвращает { EFastGeoTransform::Reject, [InComponent, ComponentClass] { return FString::Printf(TEXT("Component %s class is an unsupported class (%s)"), *FastGeo::GetComponentShortName(InComponent), *ComponentClass->GetName()); } }
```

<a id="sym-244258"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass::__anon3d894eb42602

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1219 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass::__anon3d894eb42602
```

Лямбда AST · строки 1219–1219

```
1219 Захват лямбды — [InComponent]
1219 Возвращает FString::Printf(TEXT("Component %s class is unsupported (%s)"), *FastGeo::GetComponentShortName(InComponent), *InComponent->GetClass()->GetName())
```

<a id="sym-244259"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass::__anon3d894eb42702

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1227 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass::__anon3d894eb42702
```

Лямбда AST · строки 1227–1227

```
1227 Захват лямбды — [InComponent, DisallowedComponentClass]
1227 Возвращает FString::Printf(TEXT("Component %s class is child of a disallowed class (%s)"), *FastGeo::GetComponentShortName(InComponent), *DisallowedComponentClass->GetName())
```

<a id="sym-244260"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass::__anon3d894eb42802

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1235 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass::__anon3d894eb42802
```

Лямбда AST · строки 1235–1235

```
1235 Захват лямбды — [InComponent, BuiltinDisallowedComponentClass]
1235 Возвращает FString::Printf(TEXT("Component %s class is child of a built-in disallowed class (%s)"), *FastGeo::GetComponentShortName(InComponent), *BuiltinDisallowedComponentClass->GetName())
```

<a id="sym-244261"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass::__anon3d894eb42902

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1243 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass::__anon3d894eb42902
```

Лямбда AST · строки 1243–1243

```
1243 Захват лямбды — [InComponent, DisallowedExactComponentClass]
1243 Возвращает FString::Printf(TEXT("Component %s class is a disallowed exact class (%s)"), *FastGeo::GetComponentShortName(InComponent), *DisallowedExactComponentClass->GetName())
```

<a id="sym-244262"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass::__anon3d894eb42a02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1271 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass::__anon3d894eb42a02
```

Лямбда AST · строки 1271–1271

```
1271 Захват лямбды — [InComponent, ComponentClass]
1271 Возвращает FString::Printf(TEXT("Component %s class is an unsupported class (%s)"), *FastGeo::GetComponentShortName(InComponent), *ComponentClass->GetName())
```

<a id="sym-244263"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1274 · function

```
FFastGeoTransformResult UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent(UActorComponent * InComponent) const
```

AST · строки 1274–1442

```
1276 Если (InComponent->IsEditorOnly())
1278   Возвращает { EFastGeoTransform::Discard, [InComponent] { return FString::Printf(TEXT("Component %s is editor-only"), *FastGeo::GetComponentShortName(InComponent)); } }
1281 Если (CanIgnoreComponent(InComponent))
1283   Возвращает { EFastGeoTransform::Discard, [InComponent] { return FString::Printf(TEXT("Component %s class is ignored (%s)"), *FastGeo::GetComponentShortName(InComponent), *InComponent->GetClass()->GetName()); } }
1286 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(InComponent);
1287 Если (!SceneComponent)
1289   Возвращает { EFastGeoTransform::Reject, [InComponent] { return FString::Printf(TEXT("Component %s class is not allowed (%s)"), *FastGeo::GetComponentShortName(InComponent), *InComponent->GetClass()->GetName()); } }
1292 Объявляет — const FFastGeoTransformResult AllowedComponentClassResult = IsAllowedComponentClass(InComponent);
1293 Если (AllowedComponentClassResult.GetResult() != EFastGeoTransform::Allow)
1295   Возвращает AllowedComponentClassResult
1298 Объявляет — FString Reason;
1299 Если (!IsComponentTransformable(SceneComponent, Reason))
1301   Возвращает { EFastGeoTransform::Reject, [SceneComponent, Reason] { return FString::Printf(TEXT("Component %s [%s]"), *FastGeo::GetComponentShortName(SceneComponent), *Reason); } }
1304 Вызывает Reason.Reset()
1305 Если (!IsComponentMobilitySupported(SceneComponent, Reason))
1307   Возвращает { EFastGeoTransform::Reject, [SceneComponent, Reason] { return FString::Printf(TEXT("Component %s %s"), *FastGeo::GetComponentShortName(SceneComponent), *Reason); } }
1310 Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(InComponent);
1311 Если (PrimitiveComponent && PrimitiveComponent->GetLODParentPrimitive())
1313   Возвращает { EFastGeoTransform::Reject, [PrimitiveComponent] { return FString::Printf(TEXT("Component %s has a valid LOD Parent Primitive"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1316 Если (PrimitiveComponent && PrimitiveComponent->BodyInstance.bNotifyRigidBodyCollision)
1318   Возвращает { EFastGeoTransform::Reject, [PrimitiveComponent] { return FString::Printf(TEXT("Component %s has the 'Simulation Generates Hit Events' flag set"), *FastGeo::GetComponentShortName(PrimitiveComponent)); }}
1321 Объявляет — bool bIsSceneComponentVisible = SceneComponent->IsVisible() && !SceneComponent->GetOwner()->IsHidden();
1322 Объявляет — bool bIsPrimitiveVisible = PrimitiveComponent && (PrimitiveComponent->bCastHiddenShadow || PrimitiveComponent->bAffectIndirectLightingWhileHidden || PrimitiveComponent->bRayTracingFarField);
1323 Объявляет — bool bShouldAddToRenderScene = bIsSceneComponentVisible || bIsPrimitiveVisible;
1325 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimitiveComponent))
1327   Если (!StaticMeshComponent->GetStaticMesh())
1329     Возвращает { EFastGeoTransform::Discard, [PrimitiveComponent] { return FString::Printf(TEXT("Component %s has an invalid static mesh"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1333   Вызывает StaticMeshComponent->UpdateCollisionFromStaticMesh()
1336 Если (UInstancedStaticMeshComponent* InstancedStaticMeshComponent = Cast<UInstancedStaticMeshComponent>(PrimitiveComponent))
1338   Если (InstancedStaticMeshComponent->GetNumInstances() == 0)
1340     Возвращает { EFastGeoTransform::Discard, [PrimitiveComponent] { return FString::Printf(TEXT("Component %s has no instances"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1344 Если (UHierarchicalInstancedStaticMeshComponent* HierarchicalInstancedStaticMeshComponent = Cast<UHierarchicalInstancedStaticMeshComponent>(PrimitiveComponent))
1349   Если (!HierarchicalInstancedStaticMeshComponent->GetStaticMesh()->IsNaniteEnabled() || HierarchicalInstancedStaticMeshComponent->IsForceDisableNanite())
1351     Если (HierarchicalInstancedStaticMeshComponent->GetStaticMesh()->GetNumLODs() > 1)
1353       Возвращает { EFastGeoTransform::Reject, [PrimitiveComponent] { return FString::Printf(TEXT("Hierarchical instanced static mesh component %s has multiple LODs"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1358 Если (USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(PrimitiveComponent))
1360   Если (!SkinnedMeshComponent->GetSkinnedAsset())
1362     Возвращает { EFastGeoTransform::Discard, [PrimitiveComponent] { return FString::Printf(TEXT("Skinned mesh component %s has an invalid skinned asset"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1365   Если (SkinnedMeshComponent->LeaderPoseComponent.IsValid())
1367     Возвращает { EFastGeoTransform::Reject, [PrimitiveComponent] { return FString::Printf(TEXT("Skinned mesh component %s has a leader pose component"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1370   Если (SkinnedMeshComponent->GetCollisionEnabled() != ECollisionEnabled::NoCollision)
1372     Возвращает { EFastGeoTransform::Reject, [PrimitiveComponent] { return FString::Printf(TEXT("Skinned mesh component %s has collisions enabled"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1375   Если (SkinnedMeshComponent->IsNavigationRelevant())
1377     Возвращает { EFastGeoTransform::Reject, [PrimitiveComponent] { return FString::Printf(TEXT("Skinned mesh component %s is navigation relevant"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1380   Обновляет bShouldAddToRenderScene операцией &= с !SkinnedMeshComponent->bHideSkin
1383 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(PrimitiveComponent))
1385   Если ((SkeletalMeshComponent->GetAnimationMode() == EAnimationMode::AnimationSingleNode && SkeletalMeshComponent->AnimationData.AnimToPlay != nullptr) || (SkeletalMeshComponent->GetAnimationMode() == EAnimationMode::AnimationBlueprint && SkeletalMeshComponent->AnimClass != nullptr) || (SkeletalMeshComponent->GetAnimationMode() == EAnimationMode::AnimationCustomMode))
1389     Возвращает { EFastGeoTransform::Reject, [PrimitiveComponent] { return FString::Printf(TEXT("Skeletal mesh component %s is animated"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1393 Если (UInstancedSkinnedMeshComponent* InstancedSkinnedMeshComponent = Cast<UInstancedSkinnedMeshComponent>(PrimitiveComponent))
1403   Если (InstancedSkinnedMeshComponent->GetInstanceCount() == 0)
1405     Возвращает { EFastGeoTransform::Discard, [PrimitiveComponent] { return FString::Printf(TEXT("Instanced skinned mesh component %s has no instances"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1408   Объявляет — const UTransformProviderData* TransformProvider = InstancedSkinnedMeshComponent->GetTransformProvider();
1409   Если (TransformProvider && TransformProvider->IsEnabled() && !TransformProvider->IsGpuOnly())
1411     Возвращает { EFastGeoTransform::Reject, [PrimitiveComponent] { return FString::Printf(TEXT("Instanced skinned mesh component %s uses a CPU-driven TransformProvider (only GPU-only providers are supported by FastGeo)"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1415 Если (PrimitiveComponent)
1417   Объявляет — const bool bIsCollisionEnabled = FastGeo::IsCollisionEnabled(PrimitiveComponent);
1420   Если (bIsCollisionEnabled && (!PrimitiveComponent->AllowsAsyncPhysicsStateCreation() || !PrimitiveComponent->AllowsAsyncPhysicsStateDestruction()))
1422     Возвращает { EFastGeoTransform::Reject, [PrimitiveComponent] { return FString::Printf(TEXT("Component %s has collision enabled but doesn't allow asynchronous physics state creation/destruction"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1426   Если (!bIsCollisionEnabled && !bShouldAddToRenderScene)
1428     Возвращает { EFastGeoTransform::Discard, [PrimitiveComponent] { return FString::Printf(TEXT("Component %s has no collision and is not visible"), *FastGeo::GetComponentShortName(PrimitiveComponent)); } }
1431 Иначе
1431   Если (!bIsSceneComponentVisible)
1433     Возвращает { EFastGeoTransform::Discard, [SceneComponent] { return FString::Printf(TEXT("Component %s is not visible"), *FastGeo::GetComponentShortName(SceneComponent)); } }
1436 Если (CanIgnoreComponent(InComponent))
1438   Возвращает { EFastGeoTransform::Discard, [InComponent] { return FString::Printf(TEXT("Component %s class is ignored (%s)"), *FastGeo::GetComponentShortName(InComponent), *InComponent->GetClass()->GetName()); } }
1441 Возвращает EFastGeoTransform::Allow
```

<a id="sym-244264"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb42b02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1278 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb42b02
```

Лямбда AST · строки 1278–1278

```
1278 Захват лямбды — [InComponent]
1278 Возвращает FString::Printf(TEXT("Component %s is editor-only"), *FastGeo::GetComponentShortName(InComponent))
```

<a id="sym-244265"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb42c02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1283 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb42c02
```

Лямбда AST · строки 1283–1283

```
1283 Захват лямбды — [InComponent]
1283 Возвращает FString::Printf(TEXT("Component %s class is ignored (%s)"), *FastGeo::GetComponentShortName(InComponent), *InComponent->GetClass()->GetName())
```

<a id="sym-244266"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb42d02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1289 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb42d02
```

Лямбда AST · строки 1289–1289

```
1289 Захват лямбды — [InComponent]
1289 Возвращает FString::Printf(TEXT("Component %s class is not allowed (%s)"), *FastGeo::GetComponentShortName(InComponent), *InComponent->GetClass()->GetName())
```

<a id="sym-244267"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb42e02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1301 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb42e02
```

Лямбда AST · строки 1301–1301

```
1301 Захват лямбды — [SceneComponent, Reason]
1301 Возвращает FString::Printf(TEXT("Component %s [%s]"), *FastGeo::GetComponentShortName(SceneComponent), *Reason)
```

<a id="sym-244268"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb42f02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1307 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb42f02
```

Лямбда AST · строки 1307–1307

```
1307 Захват лямбды — [SceneComponent, Reason]
1307 Возвращает FString::Printf(TEXT("Component %s %s"), *FastGeo::GetComponentShortName(SceneComponent), *Reason)
```

<a id="sym-244269"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43002

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1313 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43002
```

Лямбда AST · строки 1313–1313

```
1313 Захват лямбды — [PrimitiveComponent]
1313 Возвращает FString::Printf(TEXT("Component %s has a valid LOD Parent Primitive"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244270"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1318 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43102
```

Лямбда AST · строки 1318–1318

```
1318 Захват лямбды — [PrimitiveComponent]
1318 Возвращает FString::Printf(TEXT("Component %s has the 'Simulation Generates Hit Events' flag set"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244271"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1329 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43202
```

Лямбда AST · строки 1329–1329

```
1329 Захват лямбды — [PrimitiveComponent]
1329 Возвращает FString::Printf(TEXT("Component %s has an invalid static mesh"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244272"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1340 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43302
```

Лямбда AST · строки 1340–1340

```
1340 Захват лямбды — [PrimitiveComponent]
1340 Возвращает FString::Printf(TEXT("Component %s has no instances"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244273"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43402

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1353 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43402
```

Лямбда AST · строки 1353–1353

```
1353 Захват лямбды — [PrimitiveComponent]
1353 Возвращает FString::Printf(TEXT("Hierarchical instanced static mesh component %s has multiple LODs"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244274"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43502

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1362 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43502
```

Лямбда AST · строки 1362–1362

```
1362 Захват лямбды — [PrimitiveComponent]
1362 Возвращает FString::Printf(TEXT("Skinned mesh component %s has an invalid skinned asset"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244275"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43602

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1367 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43602
```

Лямбда AST · строки 1367–1367

```
1367 Захват лямбды — [PrimitiveComponent]
1367 Возвращает FString::Printf(TEXT("Skinned mesh component %s has a leader pose component"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244276"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43702

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1372 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43702
```

Лямбда AST · строки 1372–1372

```
1372 Захват лямбды — [PrimitiveComponent]
1372 Возвращает FString::Printf(TEXT("Skinned mesh component %s has collisions enabled"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244277"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43802

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1377 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43802
```

Лямбда AST · строки 1377–1377

```
1377 Захват лямбды — [PrimitiveComponent]
1377 Возвращает FString::Printf(TEXT("Skinned mesh component %s is navigation relevant"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244278"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43902

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1389 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43902
```

Лямбда AST · строки 1389–1389

```
1389 Захват лямбды — [PrimitiveComponent]
1389 Возвращает FString::Printf(TEXT("Skeletal mesh component %s is animated"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244279"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43a02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1405 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43a02
```

Лямбда AST · строки 1405–1405

```
1405 Захват лямбды — [PrimitiveComponent]
1405 Возвращает FString::Printf(TEXT("Instanced skinned mesh component %s has no instances"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244280"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43b02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1411 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43b02
```

Лямбда AST · строки 1411–1411

```
1411 Захват лямбды — [PrimitiveComponent]
1411 Возвращает FString::Printf(TEXT("Instanced skinned mesh component %s uses a CPU-driven TransformProvider (only GPU-only providers are supported by FastGeo)"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244281"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43c02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1422 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43c02
```

Лямбда AST · строки 1422–1422

```
1422 Захват лямбды — [PrimitiveComponent]
1422 Возвращает FString::Printf(TEXT("Component %s has collision enabled but doesn't allow asynchronous physics state creation/destruction"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244282"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43d02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1428 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43d02
```

Лямбда AST · строки 1428–1428

```
1428 Захват лямбды — [PrimitiveComponent]
1428 Возвращает FString::Printf(TEXT("Component %s has no collision and is not visible"), *FastGeo::GetComponentShortName(PrimitiveComponent))
```

<a id="sym-244283"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43e02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1433 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43e02
```

Лямбда AST · строки 1433–1433

```
1433 Захват лямбды — [SceneComponent]
1433 Возвращает FString::Printf(TEXT("Component %s is not visible"), *FastGeo::GetComponentShortName(SceneComponent))
```

<a id="sym-244284"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43f02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1438 · function

```
UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent::__anon3d894eb43f02
```

Лямбда AST · строки 1438–1438

```
1438 Захват лямбды — [InComponent]
1438 Возвращает FString::Printf(TEXT("Component %s class is ignored (%s)"), *FastGeo::GetComponentShortName(InComponent), *InComponent->GetClass()->GetName())
```

<a id="sym-244285"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::PreEditChange

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1444 · function

```
void UFastGeoWorldPartitionRuntimeCellTransformer::PreEditChange(FProperty * InPropertyAboutToChange)
```

AST · строки 1444–1448

```
1446 Записывает в FastGeo::GPackageWasDirty значение GetPackage()->IsDirty()
1447 Вызывает Super::PreEditChange(InPropertyAboutToChange)
```

<a id="sym-244286"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::PostEditChangeProperty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1450 · function

```
void UFastGeoWorldPartitionRuntimeCellTransformer::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1450–1458

```
1452 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetPropertyName();
1453 Если ((PropertyName == GET_MEMBER_NAME_CHECKED(UFastGeoWorldPartitionRuntimeCellTransformer, bDebugMode) || PropertyName == GET_MEMBER_NAME_CHECKED(UFastGeoWorldPartitionRuntimeCellTransformer, bDebugSelectionMode)) && !FastGeo::GPackageWasDirty)
1456   Вызывает GetPackage()->ClearDirtyFlag()
```

<a id="sym-244287"></a>

## FFastGeoTransformResult::FFastGeoTransformResult

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1462 · function

```
FFastGeoTransformResult::FFastGeoTransformResult(EFastGeoTransform InTransformResult,const TCHAR * InFailureReason)
```

AST · строки 1462–1469

```
1463 Инициализирует — : TransformResult(InTransformResult)
1465 Если (TransformResult != EFastGeoTransform::Allow && InFailureReason && bShouldCollectReasons)
1467   Записывает в Reason значение InFailureReason
```

<a id="sym-244288"></a>

## FFastGeoTransformResult::FFastGeoTransformResult

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldPartitionRuntimeCellTransformer.cpp, строка 1471 · function

```
FFastGeoTransformResult::FFastGeoTransformResult(EFastGeoTransform InTransformResult,TFunctionRef<FString ()> InFailureReasonFunc)
```

AST · строки 1471–1478

```
1472 Инициализирует — : TransformResult(InTransformResult)
1474 Если (TransformResult != EFastGeoTransform::Allow && bShouldCollectReasons)
1476   Записывает в Reason значение InFailureReasonFunc()
```

<a id="sym-244289"></a>

## FastGeo::FAtomicBoolGuard::FAtomicBoolGuard

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 81 · function

```
FastGeo::FAtomicBoolGuard::FAtomicBoolGuard(std::atomic<bool> & InTarget,bool InNewValue)
```

AST · строки 81–84

```
82 Инициализирует — : Target(InTarget) , OldValue(InTarget.exchange(InNewValue, std::memory_order_release))
84 Пустое тело функции.
```

<a id="sym-244290"></a>

## FastGeo::FAtomicBoolGuard::~FAtomicBoolGuard

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 86 · function

```
FastGeo::FAtomicBoolGuard::~FAtomicBoolGuard()
```

Передаёт управление Target.store с аргументами OldValue, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает Target.store(OldValue, std::memory_order_release)
```

<a id="sym-244291"></a>

## FastGeo::FAtomicBoolGuard::FAtomicBoolGuard

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 91 · prototype

```
FastGeo::FAtomicBoolGuard::FAtomicBoolGuard(const FAtomicBoolGuard &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-244292"></a>

## FastGeo::FAtomicBoolGuard::operator =

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 92 · prototype

```
FAtomicBoolGuard & FastGeo::FAtomicBoolGuard::operator =(const FAtomicBoolGuard &)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-244293"></a>

## FastGeo::__anon0042c5d20102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 105 · function

```
FastGeo::__anon0042c5d20102(const TArray<FString>& Args)
```

Лямбда AST · строки 105–118

```
104 Захват лямбды — []
106 Записывает в GShowFastGeo значение (Args.Num() != 1) || (Args[0] != TEXT("0"))
107 Цикл — for (TObjectIterator<UFastGeoContainer> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
109   Объявляет — UFastGeoContainer* FastGeo = *It;
110   Если (FastGeo->GetWorld())
112     Вызывает FastGeo->ForEachComponentCluster([](FFastGeoComponentCluster& ComponentCluster) { ComponentCluster.UpdateVisibility(); })
```

<a id="sym-244294"></a>

## FastGeo::__anon0042c5d20102::__anon0042c5d20202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 113 · function

```
FastGeo::__anon0042c5d20102::__anon0042c5d20202(FFastGeoComponentCluster& ComponentCluster)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — []
114 Вызывает ComponentCluster.UpdateVisibility()
```

<a id="sym-244295"></a>

## CSV_DEFINE_CATEGORY

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 131 · prototype

```
CSV_DEFINE_CATEGORY(FastGeo,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-244296"></a>

## UFastGeoWorldSubsystem::IsEnableDebugView

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 133 · function

```
bool UFastGeoWorldSubsystem::IsEnableDebugView()
```

AST · строки 133–136

```
135 Возвращает bEnableDebugView
```

<a id="sym-244297"></a>

## UFastGeoWorldSubsystem::IsFastGeoVisible

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 139 · function

```
bool UFastGeoWorldSubsystem::IsFastGeoVisible()
```

AST · строки 139–142

```
141 Возвращает FastGeo::GShowFastGeo
```

<a id="sym-244298"></a>

## UFastGeoWorldSubsystem::ShouldAllowSurrogateComponents

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 145 · function

```
bool UFastGeoWorldSubsystem::ShouldAllowSurrogateComponents()
```

AST · строки 145–148

```
147 Возвращает FastGeo::GAllowSurrogateComponents
```

<a id="sym-244299"></a>

## UFastGeoWorldSubsystem::UFastGeoWorldSubsystem

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 150 · function

```
UFastGeoWorldSubsystem::UFastGeoWorldSubsystem()
```

AST · строки 150–205

```
152 Если (!FFastGeoStreamingModule::IsFastGeoEnabled())
154   Завершает вызов без значения
157 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
159   Объявляет — auto UpdatePrimitivesColor = []() { for (TObjectIterator<UFastGeoContainer> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It) { UFastGeoContainer* FastGeo = *It; UWorld* World = FastGeo->GetWorld(); if (World && World->IsGameWorld()) { FastGeo->ForEachComponentCluster([](const FFastGeoComponentCluster& ComponentCluster) { ComponentCluster.ForEachComponent<FFastGeoPrimitiveComponent>([](const FFastGeoPrimitiveComponent& Component) { if (FPrimitiveSceneProxy* SceneProxy = Component.GetSceneProxy()) { SceneProxy->SetPrimitiveColor_GameThread(Component.GetDebugColor()); } }); }); } } };
181   Если (HasAnyFlags(RF_ClassDefaultObject) && ExactCast<UFastGeoWorldSubsystem>(this))
183     Объявляет — FActorPrimitiveColorHandler::FPrimitiveColorHandler FastGeoColorHandler;
184     Записывает в FastGeoColorHandler.HandlerName значение NAME_FastGeoColorHandler
185     Записывает в FastGeoColorHandler.HandlerText значение LOCTEXT("FastGeo", "FastGeo")
186     Записывает в FastGeoColorHandler.HandlerToolTipText значение LOCTEXT("FastGeoColor_ToopTip", "Colorize FastGeo primitives: FastGeo [Blue], Non-FastGeo [Red]")
187     Записывает в FastGeoColorHandler.bAvailalbleInEditor значение false
188     Записывает в FastGeoColorHandler.GetColorFunc значение [](const UPrimitiveComponent* InPrimitiveComponent) { return FLinearColor::Red; }
192     Записывает в FastGeoColorHandler.ActivateFunc значение [&UpdatePrimitivesColor]() { bEnableDebugView = true; UpdatePrimitivesColor(); }
197     Записывает в FastGeoColorHandler.DeactivateFunc значение [&UpdatePrimitivesColor]() { bEnableDebugView = false; UpdatePrimitivesColor(); }
202     Вызывает FActorPrimitiveColorHandler::Get().RegisterPrimitiveColorHandler(FastGeoColorHandler)
```

<a id="sym-244300"></a>

## UFastGeoWorldSubsystem::UFastGeoWorldSubsystem::__anon0042c5d20302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 160 · function

```
UFastGeoWorldSubsystem::UFastGeoWorldSubsystem::__anon0042c5d20302()
```

Лямбда AST · строки 160–179

```
159 Захват лямбды — []
161 Цикл — for (TObjectIterator<UFastGeoContainer> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
163   Объявляет — UFastGeoContainer* FastGeo = *It;
164   Объявляет — UWorld* World = FastGeo->GetWorld();
165   Если (World && World->IsGameWorld())
167     Вызывает FastGeo->ForEachComponentCluster([](const FFastGeoComponentCluster& ComponentCluster) { ComponentCluster.ForEachComponent<FFastGeoPrimitiveComponent>([](const FFastGeoPrimitiveComponent& Component) { if (FPrimitiveSceneProxy* SceneProxy = Component.GetSceneProxy()) { SceneProxy->SetPrimitiveColor_GameThread(Component.GetDebugColor()); } }); })
```

<a id="sym-244301"></a>

## UFastGeoWorldSubsystem::UFastGeoWorldSubsystem::__anon0042c5d20302::__anon0042c5d20402

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 168 · function

```
UFastGeoWorldSubsystem::UFastGeoWorldSubsystem::__anon0042c5d20302::__anon0042c5d20402(const FFastGeoComponentCluster& ComponentCluster)
```

Лямбда AST · строки 168–176

```
167 Захват лямбды — []
169 Вызывает ComponentCluster.ForEachComponent<FFastGeoPrimitiveComponent>([](const FFastGeoPrimitiveComponent& Component) { if (FPrimitiveSceneProxy* SceneProxy = Component.GetSceneProxy()) { SceneProxy->SetPrimitiveColor_GameThread(Component.GetDebugColor()); } })
```

<a id="sym-244302"></a>

## UFastGeoWorldSubsystem::UFastGeoWorldSubsystem::__anon0042c5d20302::__anon0042c5d20402::__anon0042c5d20502

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 170 · function

```
UFastGeoWorldSubsystem::UFastGeoWorldSubsystem::__anon0042c5d20302::__anon0042c5d20402::__anon0042c5d20502(const FFastGeoPrimitiveComponent& Component)
```

Лямбда AST · строки 170–175

```
169 Захват лямбды — []
171 Если (FPrimitiveSceneProxy* SceneProxy = Component.GetSceneProxy())
173   Вызывает SceneProxy->SetPrimitiveColor_GameThread(Component.GetDebugColor())
```

<a id="sym-244303"></a>

## UFastGeoWorldSubsystem::UFastGeoWorldSubsystem::__anon0042c5d20602

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 189 · function

```
UFastGeoWorldSubsystem::UFastGeoWorldSubsystem::__anon0042c5d20602(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — []
190 Возвращает FLinearColor::Red
```

<a id="sym-244304"></a>

## UFastGeoWorldSubsystem::UFastGeoWorldSubsystem::__anon0042c5d20702

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 193 · function

```
UFastGeoWorldSubsystem::UFastGeoWorldSubsystem::__anon0042c5d20702()
```

Лямбда AST · строки 193–196

```
192 Захват лямбды — [&UpdatePrimitivesColor]
194 Записывает в bEnableDebugView значение true
195 Вызывает UpdatePrimitivesColor()
```

<a id="sym-244305"></a>

## UFastGeoWorldSubsystem::UFastGeoWorldSubsystem::__anon0042c5d20802

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 198 · function

```
UFastGeoWorldSubsystem::UFastGeoWorldSubsystem::__anon0042c5d20802()
```

Лямбда AST · строки 198–201

```
197 Захват лямбды — [&UpdatePrimitivesColor]
199 Записывает в bEnableDebugView значение false
200 Вызывает UpdatePrimitivesColor()
```

<a id="sym-244306"></a>

## UFastGeoWorldSubsystem::~UFastGeoWorldSubsystem

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 207 · function

```
UFastGeoWorldSubsystem::~UFastGeoWorldSubsystem()
```

AST · строки 207–220

```
209 Если (!FFastGeoStreamingModule::IsFastGeoEnabled())
211   Завершает вызов без значения
214 Ветка препроцессора — #if ENABLE_ACTOR_PRIMITIVE_COLOR_HANDLER
215   Если (HasAnyFlags(RF_ClassDefaultObject) && ExactCast<UFastGeoWorldSubsystem>(this))
217     Вызывает FActorPrimitiveColorHandler::Get().UnregisterPrimitiveColorHandler(NAME_FastGeoColorHandler)
```

<a id="sym-244307"></a>

## UFastGeoWorldSubsystem::DoesSupportWorldType

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 222 · function

```
bool UFastGeoWorldSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

AST · строки 222–225

```
224 Возвращает FFastGeoStreamingModule::IsFastGeoEnabled() && Super::DoesSupportWorldType(WorldType)
```

<a id="sym-244308"></a>

## UFastGeoWorldSubsystem::PostInitialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 227 · function

```
void UFastGeoWorldSubsystem::PostInitialize()
```

AST · строки 227–263

```
229 Вызывает Super::PostInitialize()
231 Объявляет — UWorld* World = GetWorld();
233 Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &UFastGeoWorldSubsystem::OnWorldCleanup)
234 Вызывает FGlobalComponentReregisterContext::OnGlobalComponentReregisterContextCreated().AddUObject(this, &UFastGeoWorldSubsystem::OnGlobalComponentReregisterContextCreated)
235 Вызывает FGlobalComponentReregisterContext::OnGlobalComponentReregisterContextDestroyed().AddUObject(this, &UFastGeoWorldSubsystem::OnGlobalComponentReregisterContextDestroyed)
236 Ветка препроцессора — #if WITH_EDITOR
237   Вызывает FWorldDelegates::OnPreRecreateScene.AddUObject(this, &UFastGeoWorldSubsystem::OnPreRecreateScene)
243 Если (World->IsGameWorld())
245   Вызывает World->OnAllLevelsChanged().AddUObject(this, &UFastGeoWorldSubsystem::OnUpdateLevelStreaming)
246   Вызывает World->OnAddLevelToWorldExtension().AddUObject(this, &UFastGeoWorldSubsystem::OnAddLevelToWorldExtension)
247   Вызывает World->OnRemoveLevelFromWorldExtension().AddUObject(this, &UFastGeoWorldSubsystem::OnRemoveLevelFromWorldExtension)
248   Вызывает FWorldDelegates::LevelComponentsUpdated.AddUObject(this, &UFastGeoWorldSubsystem::OnLevelComponentsUpdated)
249   Вызывает FWorldDelegates::LevelComponentsCleared.AddUObject(this, &UFastGeoWorldSubsystem::OnLevelComponentsCleared)
250   Ветка препроцессора — #if DO_CHECK
251     Вызывает FWorldDelegates::LevelAddedToWorld.AddUObject(this, &UFastGeoWorldSubsystem::OnLevelAddedToWorld)
252     Вызывает FWorldDelegates::LevelRemovedFromWorld.AddUObject(this, &UFastGeoWorldSubsystem::OnLevelRemovedFromWorld)
254   Записывает в Handle_OnLevelStreamingStateChanged значение FLevelStreamingDelegates::OnLevelStreamingStateChanged.AddUObject(this, &UFastGeoWorldSubsystem::OnLevelStreamingStateChanged)
255   Записывает в Handle_OnLevelBeginAddToWorld значение FLevelStreamingDelegates::OnLevelBeginMakingVisible.AddUObject(this, &UFastGeoWorldSubsystem::OnLevelStartedAddToWorld)
256   Записывает в Handle_OnLevelBeginRemoveFromWorld значение FLevelStreamingDelegates::OnLevelBeginMakingInvisible.AddUObject(this, &UFastGeoWorldSubsystem::OnLevelStartedRemoveFromWorld)
258   Если (UWorldPartitionHLODRuntimeSubsystem* HLODSubsystem = World->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>())
260     Записывает в Handle_OnForEachHLODObjectInCell значение HLODSubsystem->GetForEachHLODObjectInCellEvent().AddUObject(this, &UFastGeoWorldSubsystem::ForEachHLODObjectInCell)
```

<a id="sym-244309"></a>

## UFastGeoWorldSubsystem::Deinitialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 265 · function

```
void UFastGeoWorldSubsystem::Deinitialize()
```

AST · строки 265–305

```
267 Объявляет — UWorld* World = GetWorld();
269 Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
270 Вызывает FGlobalComponentReregisterContext::OnGlobalComponentReregisterContextCreated().RemoveAll(this)
271 Вызывает FGlobalComponentReregisterContext::OnGlobalComponentReregisterContextDestroyed().RemoveAll(this)
272 Ветка препроцессора — #if WITH_EDITOR
273   Вызывает FWorldDelegates::OnPreRecreateScene.RemoveAll(this)
276 Если (World->IsGameWorld())
278   Вызывает World->OnAllLevelsChanged().RemoveAll(this)
279   Вызывает World->OnAddLevelToWorldExtension().RemoveAll(this)
280   Вызывает World->OnRemoveLevelFromWorldExtension().RemoveAll(this)
281   Вызывает FWorldDelegates::LevelComponentsUpdated.RemoveAll(this)
282   Вызывает FWorldDelegates::LevelComponentsCleared.RemoveAll(this)
283   Ветка препроцессора — #if DO_CHECK
284     Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
285     Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
287   Вызывает FLevelStreamingDelegates::OnLevelStreamingStateChanged.Remove(Handle_OnLevelStreamingStateChanged)
288   Вызывает FLevelStreamingDelegates::OnLevelBeginMakingVisible.Remove(Handle_OnLevelBeginAddToWorld)
289   Вызывает FLevelStreamingDelegates::OnLevelBeginMakingInvisible.Remove(Handle_OnLevelBeginRemoveFromWorld)
290   Вызывает Handle_OnLevelStreamingStateChanged.Reset()
291   Вызывает Handle_OnLevelBeginAddToWorld.Reset()
292   Вызывает Handle_OnLevelBeginRemoveFromWorld.Reset()
294   Если (Handle_OnForEachHLODObjectInCell.IsValid())
296     Если (UWorldPartitionHLODRuntimeSubsystem* HLODSubsystem = World->GetSubsystem<UWorldPartitionHLODRuntimeSubsystem>())
298       Вызывает HLODSubsystem->GetForEachHLODObjectInCellEvent().Remove(Handle_OnForEachHLODObjectInCell)
300     Вызывает Handle_OnForEachHLODObjectInCell.Reset()
304 Вызывает Super::Deinitialize()
```

<a id="sym-244310"></a>

## UFastGeoWorldSubsystem::OnLevelStreamingStateChanged

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 307 · function

```
void UFastGeoWorldSubsystem::OnLevelStreamingStateChanged(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * LevelIfLoaded,ELevelStreamingState PrevState,ELevelStreamingState NewState)
```

AST · строки 307–321

```
309 Если (World != GetWorld())
311   Завершает вызов без значения
314 Если (LevelIfLoaded && LevelIfLoaded->GetWorld() && ((NewState == ELevelStreamingState::LoadedNotVisible) || (NewState == ELevelStreamingState::LoadedVisible)))
316   Если (UFastGeoContainer* FastGeo = LevelIfLoaded->GetAssetUserData<UFastGeoContainer>())
318     Вызывает FastGeo->PrecachePSOs()
```

<a id="sym-244311"></a>

## UFastGeoWorldSubsystem::OnLevelStartedAddToWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 323 · function

```
void UFastGeoWorldSubsystem::OnLevelStartedAddToWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * Level)
```

AST · строки 323–340

```
325 Если (World != GetWorld())
327   Завершает вызов без значения
330 Если (UFastGeoContainer* FastGeo = Level->GetAssetUserData<UFastGeoContainer>())
333   Если (!FastGeo->IsUsingSurrogateComponents())
335     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoWorldSubsystem::OnLevelStartedAddToWorld)
337     Вызывает FastGeo->Register()
```

<a id="sym-244312"></a>

## UFastGeoWorldSubsystem::OnLevelStartedRemoveFromWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 342 · function

```
void UFastGeoWorldSubsystem::OnLevelStartedRemoveFromWorld(UWorld * World,const ULevelStreaming * StreamingLevel,ULevel * Level)
```

AST · строки 342–359

```
344 Если (World != GetWorld())
346   Завершает вызов без значения
349 Если (UFastGeoContainer* FastGeo = Level->GetAssetUserData<UFastGeoContainer>())
352   Если (!FastGeo->IsUsingSurrogateComponents())
354     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoWorldSubsystem::OnLevelStartedRemoveFromWorld)
356     Вызывает FastGeo->Unregister()
```

<a id="sym-244313"></a>

## UFastGeoWorldSubsystem::OnWorldCleanup

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 361 · function

```
void UFastGeoWorldSubsystem::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 361–367

```
363 Если (World == GetWorld())
365   Вызывает DrainPendingRuntimeContainers()
```

<a id="sym-244314"></a>

## UFastGeoWorldSubsystem::DrainPendingRuntimeContainers

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 369 · function

```
void UFastGeoWorldSubsystem::DrainPendingRuntimeContainers()
```

AST · строки 369–409

```
371 Вызывает check(IsInGameThread())
373 Объявляет — static constexpr bool bWaitForCompletion = true;
378 Цикл с условием — while (!PendingRuntimeRegisterContainers.IsEmpty())
380   Объявляет — TSet<TObjectPtr<UFastGeoContainer>> Containers = MoveTemp(PendingRuntimeRegisterContainers);
381   Перебор — for (const TObjectPtr<UFastGeoContainer>& Container : Containers)
383     Если (IsValid(Container))
385       Вызывает Container->Tick(bWaitForCompletion)
386       Вызывает Container->Unregister()
387       Вызывает Container->Tick(bWaitForCompletion)
388       Вызывает check(Container->IsFullyUnregistered())
394 Цикл с условием — while (!PendingRuntimeDestroyContainers.IsEmpty())
396   Объявляет — TSet<TObjectPtr<UFastGeoContainer>> Containers = MoveTemp(PendingRuntimeDestroyContainers);
397   Перебор — for (const TObjectPtr<UFastGeoContainer>& Container : Containers)
399     Если (IsValid(Container))
401       Вызывает Container->Tick(bWaitForCompletion)
402       Вызывает check(Container->IsFullyUnregistered())
407 Вызывает check(PendingRuntimeRegisterContainers.IsEmpty())
408 Вызывает check(PendingRuntimeDestroyContainers.IsEmpty())
```

<a id="sym-244315"></a>

## UFastGeoWorldSubsystem::OnGlobalComponentReregisterContextCreated

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 411 · function

```
void UFastGeoWorldSubsystem::OnGlobalComponentReregisterContextCreated()
```

AST · строки 411–431

```
413 Вызывает check(ReregisteringFastGeoContainers.IsEmpty())
415 Вызывает WaitForAllPendingWorkCompletion()
417 Объявляет — FastGeo::FAtomicBoolGuard GuardWaitingForCompletion(bWaitingForCompletion, true);
418 Объявляет — TGuardValue<bool> GuardIsReregistering(bIsReregistering, true);
419 Объявляет — UWorld* World = GetWorld();
420 Цикл — for (TObjectIterator<UFastGeoContainer> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
422   Объявляет — UFastGeoContainer* FastGeo = *It;
423   Если ((FastGeo->GetWorld() == World) && FastGeo->IsRegistered())
425     Вызывает FastGeo->Unregister()
426     Вызывает ReregisteringFastGeoContainers.Add(FastGeo)
430 Вызывает WaitForAllPendingWorkCompletion()
```

<a id="sym-244316"></a>

## UFastGeoWorldSubsystem::OnGlobalComponentReregisterContextDestroyed

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 433 · function

```
void UFastGeoWorldSubsystem::OnGlobalComponentReregisterContextDestroyed()
```

AST · строки 433–451

```
435 Вызывает WaitForAllPendingWorkCompletion()
437 Объявляет — FastGeo::FAtomicBoolGuard GuardWaitingForCompletion(bWaitingForCompletion, true);
438 Объявляет — TGuardValue<bool> GuardIsReregistering(bIsReregistering, true);
439 Перебор — for (const TWeakObjectPtr<UFastGeoContainer>& WeakFastGeo : ReregisteringFastGeoContainers)
441   Объявляет — UFastGeoContainer* FastGeo = WeakFastGeo.Get();
442   Если (FastGeo && !FastGeo->IsRegistered())
444     Вызывает FastGeo->Register()
448 Вызывает WaitForAllPendingWorkCompletion()
450 Вызывает ReregisteringFastGeoContainers.Empty()
```

<a id="sym-244317"></a>

## UFastGeoWorldSubsystem::OnPreRecreateScene

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 454 · function

```
void UFastGeoWorldSubsystem::OnPreRecreateScene(UWorld * World)
```

AST · строки 454–474

```
456 Если (World == GetWorld())
462   Вызывает WaitForAllPendingWorkCompletion()
463   Вызывает check(!AsyncRenderStateJobQueue.IsValid() || AsyncRenderStateJobQueue->IsCompleted())
467   Ветка препроцессора — #if DO_CHECK
468     Цикл — for (TObjectIterator<UFastGeoContainer> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
470       Вызывает ensureMsgf((*It)->GetWorld() != World || !(*It)->AsyncContext.IsInitialized(), TEXT("Container %s still has initialized AsyncContext in OnPreRecreateScene"), *GetNameSafe(*It))
```

<a id="sym-244318"></a>

## UFastGeoWorldSubsystem::OnLevelComponentsUpdated

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 477 · function

```
void UFastGeoWorldSubsystem::OnLevelComponentsUpdated(UWorld * World,ULevel * Level)
```

AST · строки 477–493

```
479 Если (World != GetWorld())
481   Завершает вызов без значения
484 Если (UFastGeoContainer* FastGeo = Level->GetAssetUserData<UFastGeoContainer>())
486   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoWorldSubsystem::OnLevelComponentsUpdated)
488   Вызывает FastGeo->Register()
490   Объявляет — static constexpr bool bWaitForCompletion = true;
491   Вызывает FastGeo->Tick(bWaitForCompletion)
```

<a id="sym-244319"></a>

## UFastGeoWorldSubsystem::OnLevelComponentsCleared

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 495 · function

```
void UFastGeoWorldSubsystem::OnLevelComponentsCleared(UWorld * World,ULevel * Level)
```

AST · строки 495–518

```
497 Если (World != GetWorld())
499   Завершает вызов без значения
502 Если (UFastGeoContainer* FastGeo = Level->GetAssetUserData<UFastGeoContainer>())
504   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoWorldSubsystem::OnLevelComponentsCleared)
506   Если (World->IsBeingCleanedUp())
508     Вызывает FastGeo->Unregister()
510     Объявляет — static constexpr bool bWaitForCompletion = true;
511     Вызывает FastGeo->Tick(bWaitForCompletion)
513   Иначе
515     Вызывает check(FastGeo->IsFullyUnregistered())
```

<a id="sym-244320"></a>

## UFastGeoWorldSubsystem::OnAddLevelToWorldExtension

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 520 · function

```
void UFastGeoWorldSubsystem::OnAddLevelToWorldExtension(ULevel * InLevel,const bool bInWaitForCompletion,bool & bOutHasCompleted)
```

AST · строки 520–538

```
522 Объявляет — FastGeo::FAtomicBoolGuard GuardValue(bWaitingForCompletion, bInWaitForCompletion);
524 Если (UFastGeoContainer* FastGeo = InLevel->GetAssetUserData<UFastGeoContainer>())
526   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoWorldSubsystem::OnAddLevelToWorldExtension)
528   Если (FastGeo->HasAnyPendingCreateTasks())
530     Вызывает FastGeo->Tick(bInWaitForCompletion)
533   Если (FastGeo->HasAnyPendingCreateTasks())
535     Записывает в bOutHasCompleted значение false
```

<a id="sym-244321"></a>

## UFastGeoWorldSubsystem::OnRemoveLevelFromWorldExtension

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 540 · function

```
void UFastGeoWorldSubsystem::OnRemoveLevelFromWorldExtension(ULevel * InLevel,const bool bInWaitForCompletion,bool & bOutHasCompleted)
```

AST · строки 540–560

```
542 Объявляет — FastGeo::FAtomicBoolGuard GuardValue(bWaitingForCompletion, bInWaitForCompletion);
544 Если (UFastGeoContainer* FastGeo = InLevel->GetAssetUserData<UFastGeoContainer>())
546   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoWorldSubsystem::OnRemoveLevelFromWorldExtension)
550   Если (FastGeo->HasAnyPendingTasks())
552     Вызывает FastGeo->Tick(bInWaitForCompletion)
555   Если (FastGeo->HasAnyPendingTasks())
557     Записывает в bOutHasCompleted значение false
```

<a id="sym-244322"></a>

## UFastGeoWorldSubsystem::OnUpdateLevelStreaming

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 562 · function

```
void UFastGeoWorldSubsystem::OnUpdateLevelStreaming()
```

AST · строки 562–569

```
564 Если (GetWorld()->GetShouldForceUnloadStreamingLevels())
566   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoWorldSubsystem::OnUpdateLevelStreaming)
567   Вызывает WaitForAllPendingWorkCompletion()
```

<a id="sym-244323"></a>

## UFastGeoWorldSubsystem::WaitForAllPendingWorkCompletion

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 571 · function

```
void UFastGeoWorldSubsystem::WaitForAllPendingWorkCompletion()
```

AST · строки 571–619

```
573 Вызывает check(IsInGameThread())
574 Объявляет — FastGeo::FAtomicBoolGuard GuardWaitingForCompletion(bWaitingForCompletion, true);
576 Объявляет — static constexpr bool bWaitForCompletion = true;
578 Ветка препроцессора — #if DO_CHECK
579   Объявляет — int32 SafetyMaxIteration = 0;
583 Объявляет — UWorld* World = GetWorld();
584 Цикл с условием — while (true)
586   Цикл — for (TObjectIterator<UFastGeoContainer> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
588     Объявляет — UFastGeoContainer* FastGeo = *It;
589     Если (FastGeo->GetWorld() == World)
591       Вызывает FastGeo->Tick(bWaitForCompletion)
596   Вызывает ProcessPendingRecreate()
597   Если (PendingRecreateManager.IsEmpty())
599     Выходит из ближайшего цикла или switch — break;
602   Ветка препроцессора — #if DO_CHECK
603     Вызывает checkf(++SafetyMaxIteration < 1000, TEXT("WaitForAllPendingWorkCompletion() not converging."))
610 Вызывает PendingRuntimeRegisterContainers.Empty()
611 Вызывает DrainPendingRuntimeContainers()
613 Объявляет — FPhysScene* PhysScene = World ? World->GetPhysicsScene() : nullptr;
614 Вызывает check(!PhysScene || !PhysScene->HasAsyncPhysicsStateJobs())
615 Вызывает check(!AsyncRenderStateJobQueue.IsValid() || AsyncRenderStateJobQueue->IsCompleted())
616 Вызывает check(PendingRecreateManager.IsEmpty())
617 Вызывает check(PendingRuntimeRegisterContainers.IsEmpty())
618 Вызывает check(PendingRuntimeDestroyContainers.IsEmpty())
```

<a id="sym-244324"></a>

## UFastGeoWorldSubsystem::AddToComponentsPendingRecreate

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 621 · function

```
void UFastGeoWorldSubsystem::AddToComponentsPendingRecreate(FFastGeoComponent * InComponent)
```

Передаёт управление PendingRecreateManager.Add с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 621–624

```
623 Вызывает PendingRecreateManager.Add(InComponent)
```

<a id="sym-244325"></a>

## UFastGeoWorldSubsystem::ProcessPendingRecreate

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 626 · function

```
void UFastGeoWorldSubsystem::ProcessPendingRecreate()
```

AST · строки 626–643

```
628 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UFastGeoWorldSubsystem::ProcessPendingRecreate)
630 Если (PendingRecreateManager.IsEmpty())
632   Завершает вызов без значения
635 Ветка препроцессора — #if WITH_EDITOR
636   Если (!PendingRecreateManager.GetComponents().IsEmpty())
638     Вызывает ComponentsPreRecreateEvent.Broadcast(PendingRecreateManager.GetComponents())
642 Вызывает PendingRecreateManager.Process(GetWorld())
```

<a id="sym-244326"></a>

## UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::IsEmpty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 645 · function

```
bool UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::IsEmpty() const
```

Границы Ctags · строки 645–658

```
647 Если (!Components.IsEmpty())
649   Возвращает false
651 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
652   Если (!PSORecreateBatch.IsCompleted())
654     Возвращает false
657 Возвращает true
```

<a id="sym-244327"></a>

## UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Reset

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 660 · function

```
void UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Reset()
```

Границы Ctags · строки 660–666

```
662 Вызывает Components.Reset()
663 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
664   Вызывает PSORecreateBatch.Reset()
```

<a id="sym-244328"></a>

## UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Add

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 668 · function

```
void UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Add(FFastGeoComponent * Component)
```

Передаёт управление Components.Emplace с аргументами Component. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 668–671

```
670 Вызывает Components.Emplace(Component)
```

<a id="sym-244329"></a>

## UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Process

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 673 · function

```
void UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Process(UWorld * World)
```

Границы Ctags · строки 673–747

```
675 Вызывает CSV_CUSTOM_STAT(FastGeo, PendingRecreate, Components.Num(), ECsvCustomStatOp::Set)
680 Цикл — for (int32 i = Components.Num() - 1; i >= 0; --i)
682   Если (FFastGeoComponent* Component = Components[i].TryGetRegistered<FFastGeoComponent>())
684     Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
685       Если (Component->NeedsPSORecreate())
687         Переходит к следующей итерации — continue;
690     Вызывает Component->DestroyRenderState(nullptr)
691     Вызывает Component->CreateRenderState(nullptr)
693   Иначе
693     Если (FFastGeoComponent* UnregisteringComponent = Components[i].Component.Get<FFastGeoComponent>())
702       Объявляет — UFastGeoContainer* Container = UnregisteringComponent->GetOwnerContainer();
703       Если (Container && Container->GetWorld() && Container->IsUnregistering() && (Container->RegistrationEpoch == Components[i].RegistrationEpoch))
705         Вызывает UnregisteringComponent->DestroyRenderState(nullptr)
708   Вызывает Components.RemoveAtSwap(i, EAllowShrinking::No)
711 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
716   Если (!Components.IsEmpty())
718     Вызывает PSORecreateBatch.ComponentsToProcess.Append(MoveTemp(Components))
719     Записывает в PSORecreateBatch.NumToProcess значение PSORecreateBatch.ComponentsToProcess.Num() - PSORecreateBatch.TotalNumProcessed
722   Если (!PSORecreateBatch.IsCompleted())
725     Объявляет — const bool bForceComplete = World && World->GetSubsystemChecked<UFastGeoWorldSubsystem>()->IsWaitingForCompletion();
726     Объявляет — const UE::FTimeout Timeout = (!bForceComplete && FastGeo::GSyncPSORecreateRenderStateTimeBudgetMS > 0.0f) ? UE::FTimeout(FastGeo::GSyncPSORecreateRenderStateTimeBudgetMS / 1000.0) : UE::FTimeout::Never();
728     Вызывает FastGeo::AdvanceRenderStateBudgeted(PSORecreateBatch, Timeout, [](FFastGeoRegisteredComponent& Ref) { if (FFastGeoComponent* Component = Ref.TryGetRegistered<FFastGeoComponent>()) { Component->DestroyRenderState(nullptr); Component->CreateRenderState(nullptr); } })
737     Вызывает CSV_CUSTOM_STAT(FastGeo, PSORecreateBatchRemaining, PSORecreateBatch.ComponentsToProcess.Num() - PSORecreateBatch.TotalNumProcessed, ECsvCustomStatOp::Set)
739     Если (PSORecreateBatch.IsCompleted())
742       Вызывает PSORecreateBatch.ComponentsToProcess.Empty()
743       Вызывает PSORecreateBatch.Reset()
```

<a id="sym-244330"></a>

## UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Process::__anon0042c5d20902

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 729 · function

```
UFastGeoWorldSubsystem::FFastGeoPendingRecreateManager::Process::__anon0042c5d20902(FFastGeoRegisteredComponent& Ref)
```

Лямбда AST · строки 729–735

```
728 Захват лямбды — []
730 Если (FFastGeoComponent* Component = Ref.TryGetRegistered<FFastGeoComponent>())
732   Вызывает Component->DestroyRenderState(nullptr)
733   Вызывает Component->CreateRenderState(nullptr)
```

<a id="sym-244331"></a>

## UFastGeoWorldSubsystem::ForEachHLODObjectInCell

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 749 · function

```
void UFastGeoWorldSubsystem::ForEachHLODObjectInCell(const UWorldPartitionRuntimeCell * InCell,TFunction<void (IWorldPartitionHLODObject *)> InFunc)
```

AST · строки 749–762

```
751 Вызывает check(InCell)
752 Вызывает check(InCell->GetLevel())
754 Если (UFastGeoContainer* FastGeo = InCell->GetLevel()->GetAssetUserData<UFastGeoContainer>())
757   Вызывает FastGeo->ForEachComponentCluster<FFastGeoHLOD>([&InFunc](FFastGeoHLOD& HLOD) { InFunc(&HLOD); })
```

<a id="sym-244332"></a>

## UFastGeoWorldSubsystem::ForEachHLODObjectInCell::__anon0042c5d20a02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 758 · function

```
UFastGeoWorldSubsystem::ForEachHLODObjectInCell::__anon0042c5d20a02(FFastGeoHLOD& HLOD)
```

Лямбда AST · строки 758–760

```
757 Захват лямбды — [&InFunc]
759 Вызывает InFunc(&HLOD)
```

<a id="sym-244333"></a>

## UFastGeoWorldSubsystem::CheckNoPendingTasks

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 765 · function

```
void UFastGeoWorldSubsystem::CheckNoPendingTasks(ULevel * Level,UWorld * World,bool bIncludeRecreateTasks)
```

AST · строки 765–780

```
767 Если (World != GetWorld())
769   Завершает вызов без значения
772 Если (UFastGeoContainer* FastGeo = Level->GetAssetUserData<UFastGeoContainer>())
777   Объявляет — const bool bHasPendingTasks = bIncludeRecreateTasks ? FastGeo->HasAnyPendingTasks() : FastGeo->HasAnyPendingRegistrationTasks();
778   Вызывает check(!bHasPendingTasks)
```

<a id="sym-244334"></a>

## UFastGeoWorldSubsystem::OnLevelAddedToWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 782 · function

```
void UFastGeoWorldSubsystem::OnLevelAddedToWorld(ULevel * Level,UWorld * World)
```

AST · строки 782–787

```
784 Вызывает check(Level)
786 Вызывает CheckNoPendingTasks(Level, World, /*bIncludeRecreateTasks=*/ false)
```

<a id="sym-244335"></a>

## UFastGeoWorldSubsystem::OnLevelRemovedFromWorld

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 789 · function

```
void UFastGeoWorldSubsystem::OnLevelRemovedFromWorld(ULevel * Level,UWorld * World)
```

AST · строки 789–804

```
792 Если (!Level)
794   Вызывает check(World)
795   Перебор — for (ULevel* SubLevel : World->GetLevels())
797     Вызывает CheckNoPendingTasks(SubLevel, World)
800 Иначе
802   Вызывает CheckNoPendingTasks(Level, World)
```

<a id="sym-244336"></a>

## UFastGeoWorldSubsystem::IsWaitingForCompletion

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 807 · function

```
bool UFastGeoWorldSubsystem::IsWaitingForCompletion() const
```

AST · строки 807–820

```
811 Если (bWaitingForCompletion.load(std::memory_order_acquire))
813   Возвращает true
816 Объявляет — const UWorld* World = GetWorld();
817 Возвращает World->GetIsInBlockTillLevelStreamingCompleted() || World->GetShouldForceUnloadStreamingLevels() || World->IsBeingCleanedUp()
```

<a id="sym-244337"></a>

## UFastGeoWorldSubsystem::IsTickableInEditor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 822 · function

```
bool UFastGeoWorldSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 822–825

```
824 Возвращает true
```

<a id="sym-244338"></a>

## UFastGeoWorldSubsystem::Tick

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 827 · function

```
void UFastGeoWorldSubsystem::Tick(float DeltaTime)
```

AST · строки 827–925

```
830 Объявляет — FWriteScopeLock ScopeLock(Lock);
831 Операция — ++TimeEpoch
832 Записывает в UsedAsyncRenderStateTasksTimeBudgetMS значение 0
833 Записывает в UsedNumComponentsToProcessBudget значение 0
837 Объявляет — auto TickAndDrainCompleted = [](TSet<TObjectPtr<UFastGeoContainer>>& Containers, auto IsCompletedFunc) { for (auto It = Containers.CreateIterator(); It; ++It) { UFastGeoContainer* Container = *It; bool bShouldRemove = !IsValid(Container) || IsCompletedFunc(Container); if (!bShouldRemove) { Container->Tick(); bShouldRemove = IsCompletedFunc(Container); } if (bShouldRemove) { It.RemoveCurrent(); } } };
862 Вызывает TickAndDrainCompleted(PendingRuntimeRegisterContainers, [](const UFastGeoContainer* Container) { bool bRegistrationComplete = Container->IsFullyRegistered(); #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING bRegistrationComplete = bRegistrationComplete && !Container->HasAnyPendingRecreateTasks(); #endif return bRegistrationComplete || Container->bIsBeingAsyncDestroyed; })
872 Вызывает TickAndDrainCompleted(PendingRuntimeDestroyContainers, [](const UFastGeoContainer* Container) { return Container->IsFullyUnregistered(); })
874 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
881   Цикл — for (auto It = ContainersWithPSODeferredWork.CreateIterator(); It; ++It)
883     Объявляет — UFastGeoContainer* Container = (*It).Get();
884     Если (!IsValid(Container) || !Container->HasPSODeferredComponents())
886       Вызывает It.RemoveCurrent()
888     Иначе
890       Вызывает Container->CheckPSODeferredReadiness(/*bPollPending=*/ true)
902   Если (!ContainersWithAsyncPSORecreateWork.IsEmpty())
904     Цикл — for (auto It = ContainersWithAsyncPSORecreateWork.CreateIterator(); It; ++It)
906       Если (!IsValid((*It).Get()) || !(*It)->HasAnyPendingRecreateTasks())
908         Вызывает It.RemoveCurrent()
912     Если (!ContainersWithAsyncPSORecreateWork.IsEmpty())
914       Вызывает ProcessAsyncRenderStateJobs()
919 Ветка препроцессора — #if !UE_BUILD_SHIPPING
920   Если (FastGeo::GDebugTraceHUD)
922     Вызывает TickDebugTraceHUD()
```

<a id="sym-244339"></a>

## UFastGeoWorldSubsystem::Tick::__anon0042c5d20b02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 838 · function

```
UFastGeoWorldSubsystem::Tick::__anon0042c5d20b02(TSet<TObjectPtr<UFastGeoContainer>>& Containers, auto IsCompletedFunc)
```

Лямбда AST · строки 838–853

```
837 Захват лямбды — []
839 Цикл — for (auto It = Containers.CreateIterator(); It; ++It)
841   Объявляет — UFastGeoContainer* Container = *It;
842   Объявляет — bool bShouldRemove = !IsValid(Container) || IsCompletedFunc(Container);
843   Если (!bShouldRemove)
845     Вызывает Container->Tick()
846     Записывает в bShouldRemove значение IsCompletedFunc(Container)
848   Если (bShouldRemove)
850     Вызывает It.RemoveCurrent()
```

<a id="sym-244340"></a>

## UFastGeoWorldSubsystem::Tick::__anon0042c5d20c02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 863 · function

```
UFastGeoWorldSubsystem::Tick::__anon0042c5d20c02(const UFastGeoContainer* Container)
```

Лямбда AST · строки 863–869

```
862 Захват лямбды — []
864 Объявляет — bool bRegistrationComplete = Container->IsFullyRegistered();
865 Ветка препроцессора — #if !WITH_EDITOR && UE_WITH_PSO_PRECACHING
866   Записывает в bRegistrationComplete значение bRegistrationComplete && !Container->HasAnyPendingRecreateTasks()
868 Возвращает bRegistrationComplete || Container->bIsBeingAsyncDestroyed
```

<a id="sym-244341"></a>

## UFastGeoWorldSubsystem::Tick::__anon0042c5d20d02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 872 · function

```
UFastGeoWorldSubsystem::Tick::__anon0042c5d20d02(const UFastGeoContainer* Container)
```

Лямбда AST · строки 872–872

```
872 Захват лямбды — []
872 Возвращает Container->IsFullyUnregistered()
```

<a id="sym-244342"></a>

## UFastGeoWorldSubsystem::GetStatId

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 927 · function

```
TStatId UFastGeoWorldSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UFastGeoWorldSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 927–930

```
929 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UFastGeoWorldSubsystem, STATGROUP_Tickables)
```

<a id="sym-244343"></a>

## UFastGeoWorldSubsystem::RequestAsyncRenderStateTasksBudget_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 932 · function

```
void UFastGeoWorldSubsystem::RequestAsyncRenderStateTasksBudget_Concurrent(float & OutAvailableTimeBudgetMS,int32 & OutAvailableComponentsBudget,int32 & OutTimeEpoch)
```

AST · строки 932–957

```
934 Объявляет — FWriteScopeLock ScopeLock(Lock);
936 Объявляет — bool bUnlimitedBudget = IsInGameThread() ? IsWaitingForCompletion() : false;
938 Если (bUnlimitedBudget || FastGeo::GAsyncRenderStateTaskTimeBudgetMS == 0)
940   Записывает в OutAvailableTimeBudgetMS значение FLT_MAX
942 Иначе
944   Записывает в OutAvailableTimeBudgetMS значение FMath::Max(FastGeo::GAsyncRenderStateTaskTimeBudgetMS - UsedAsyncRenderStateTasksTimeBudgetMS, 0)
947 Если (bUnlimitedBudget || FastGeo::GAsyncRenderStateTaskMaxNumComponentsToProcess == 0)
949   Записывает в OutAvailableComponentsBudget значение INT32_MAX
951 Иначе
953   Записывает в OutAvailableComponentsBudget значение FMath::Max(FastGeo::GAsyncRenderStateTaskMaxNumComponentsToProcess - UsedNumComponentsToProcessBudget, 0)
956 Записывает в OutTimeEpoch значение TimeEpoch
```

<a id="sym-244344"></a>

## UFastGeoWorldSubsystem::CommitAsyncRenderStateTasksBudget_Concurrent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 959 · function

```
void UFastGeoWorldSubsystem::CommitAsyncRenderStateTasksBudget_Concurrent(float InUsedTimeBudgetMS,int32 & InUsedComponentsBudget,int32 InTimeEpoch)
```

AST · строки 959–975

```
961 Объявляет — FWriteScopeLock ScopeLock(Lock);
963 Если (InTimeEpoch == TimeEpoch)
965   Если (FastGeo::GAsyncRenderStateTaskTimeBudgetMS != 0)
967     Обновляет UsedAsyncRenderStateTasksTimeBudgetMS операцией += с InUsedTimeBudgetMS
970   Если (FastGeo::GAsyncRenderStateTaskMaxNumComponentsToProcess != 0)
972     Обновляет UsedNumComponentsToProcessBudget операцией += с InUsedComponentsBudget
```

<a id="sym-244345"></a>

## UFastGeoWorldSubsystem::PushRuntimeContainerForRegistration

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 977 · function

```
void UFastGeoWorldSubsystem::PushRuntimeContainerForRegistration(UFastGeoContainer * FastGeo)
```

AST · строки 977–987

```
979 Вызывает check(IsInGameThread())
980 Вызывает check(FastGeo->IsRuntime())
981 Вызывает check(!FastGeo->bIsBeingAsyncDestroyed)
983 Если (!FastGeo->IsFullyRegistered())
985   Вызывает PendingRuntimeRegisterContainers.Add(FastGeo)
```

<a id="sym-244346"></a>

## UFastGeoWorldSubsystem::RegisterContainerWithPSODeferredWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 990 · function

```
void UFastGeoWorldSubsystem::RegisterContainerWithPSODeferredWork(UFastGeoContainer * FastGeo)
```

AST · строки 990–994

```
992 Вызывает check(IsInGameThread())
993 Вызывает ContainersWithPSODeferredWork.Add(FastGeo)
```

<a id="sym-244347"></a>

## UFastGeoWorldSubsystem::UnregisterContainerWithPSODeferredWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 996 · function

```
void UFastGeoWorldSubsystem::UnregisterContainerWithPSODeferredWork(UFastGeoContainer * FastGeo)
```

AST · строки 996–1000

```
998 Вызывает check(IsInGameThread())
999 Вызывает ContainersWithPSODeferredWork.Remove(FastGeo)
```

<a id="sym-244348"></a>

## UFastGeoWorldSubsystem::RegisterContainerWithAsyncPSORecreateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1002 · function

```
void UFastGeoWorldSubsystem::RegisterContainerWithAsyncPSORecreateWork(UFastGeoContainer * FastGeo)
```

AST · строки 1002–1006

```
1004 Вызывает check(IsInGameThread())
1005 Вызывает ContainersWithAsyncPSORecreateWork.Add(FastGeo)
```

<a id="sym-244349"></a>

## UFastGeoWorldSubsystem::UnregisterContainerWithAsyncPSORecreateWork

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1008 · function

```
void UFastGeoWorldSubsystem::UnregisterContainerWithAsyncPSORecreateWork(UFastGeoContainer * FastGeo)
```

AST · строки 1008–1012

```
1010 Вызывает check(IsInGameThread())
1011 Вызывает ContainersWithAsyncPSORecreateWork.Remove(FastGeo)
```

<a id="sym-244350"></a>

## UFastGeoWorldSubsystem::PushRuntimeContainerForDestruction

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1015 · function

```
void UFastGeoWorldSubsystem::PushRuntimeContainerForDestruction(UFastGeoContainer * FastGeo)
```

AST · строки 1015–1029

```
1017 Вызывает check(IsInGameThread())
1018 Вызывает check(FastGeo->IsRuntime())
1019 Вызывает check(FastGeo->bIsBeingAsyncDestroyed)
1025 Если (!FastGeo->IsFullyUnregistered())
1027   Вызывает PendingRuntimeDestroyContainers.Add(FastGeo)
```

<a id="sym-244351"></a>

## UFastGeoWorldSubsystem::GetOrCreateJobQueue

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1031 · function

```
FFastGeoAsyncRenderStateJobQueue * UFastGeoWorldSubsystem::GetOrCreateJobQueue()
```

AST · строки 1031–1038

```
1033 Если (!AsyncRenderStateJobQueue.IsValid())
1035   Записывает в AsyncRenderStateJobQueue значение MakeUnique<FFastGeoAsyncRenderStateJobQueue>(GetWorld()->Scene)
1037 Возвращает AsyncRenderStateJobQueue.Get()
```

<a id="sym-244352"></a>

## UFastGeoWorldSubsystem::PushAsyncPrecachePSOsJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1040 · function

```
void UFastGeoWorldSubsystem::PushAsyncPrecachePSOsJob(UFastGeoContainer * FastGeo)
```

AST · строки 1040–1045

```
1042 Вызывает check(IsInGameThread())
1043 Вызывает check(FastGeo->GetWorld() == GetWorld())
1044 Вызывает GetOrCreateJobQueue()->AddJob({FastGeo, FFastGeoAsyncRenderStateJobQueue::EJobType::PrecachePSOs})
```

<a id="sym-244353"></a>

## UFastGeoWorldSubsystem::PushAsyncCreateRenderStateJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1047 · function

```
void UFastGeoWorldSubsystem::PushAsyncCreateRenderStateJob(UFastGeoContainer * FastGeo)
```

AST · строки 1047–1060

```
1049 Вызывает check(IsInGameThread())
1050 Вызывает check(FastGeo->GetWorld() == GetWorld())
1052 Объявляет — static bool bHasWarnedAboutSSAM = false;
1053 Если (!bHasWarnedAboutSSAM && !FSimpleStreamableAssetManager::IsEnabled())
1055   Записывает в bHasWarnedAboutSSAM значение true
1056   Вызывает UE_LOGF(LogFastGeoStreaming, Warning, "FSimpleStreamableAssetManager must be enabled for FastGeo. Set s.StreamableAssets.UseSimpleStreamableAssetManager=1")
1059 Вызывает GetOrCreateJobQueue()->AddJob({ FastGeo, FFastGeoAsyncRenderStateJobQueue::EJobType::CreateRenderState })
```

<a id="sym-244354"></a>

## UFastGeoWorldSubsystem::PushAsyncDestroyRenderStateJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1062 · function

```
void UFastGeoWorldSubsystem::PushAsyncDestroyRenderStateJob(UFastGeoContainer * FastGeo)
```

AST · строки 1062–1067

```
1064 Вызывает check(IsInGameThread())
1065 Вызывает check(FastGeo->GetWorld() == GetWorld())
1066 Вызывает GetOrCreateJobQueue()->AddJob({ FastGeo, FFastGeoAsyncRenderStateJobQueue::EJobType::DestroyRenderState })
```

<a id="sym-244355"></a>

## UFastGeoWorldSubsystem::PushAsyncDeferredCreateJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1070 · function

```
void UFastGeoWorldSubsystem::PushAsyncDeferredCreateJob(UFastGeoContainer * FastGeo)
```

AST · строки 1070–1075

```
1072 Вызывает check(IsInGameThread())
1073 Вызывает check(FastGeo->GetWorld() == GetWorld())
1074 Вызывает GetOrCreateJobQueue()->AddJob({ FastGeo, FFastGeoAsyncRenderStateJobQueue::EJobType::DeferredCreateRenderState })
```

<a id="sym-244356"></a>

## UFastGeoWorldSubsystem::PushAsyncRecreateRenderStateJob

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1077 · function

```
void UFastGeoWorldSubsystem::PushAsyncRecreateRenderStateJob(UFastGeoContainer * FastGeo)
```

AST · строки 1077–1082

```
1079 Вызывает check(IsInGameThread())
1080 Вызывает check(FastGeo->GetWorld() == GetWorld())
1081 Вызывает GetOrCreateJobQueue()->AddJob({ FastGeo, FFastGeoAsyncRenderStateJobQueue::EJobType::RecreateRenderState })
```

<a id="sym-244357"></a>

## UFastGeoWorldSubsystem::ProcessAsyncRenderStateJobs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1085 · function

```
void UFastGeoWorldSubsystem::ProcessAsyncRenderStateJobs(bool bWaitForCompletion)
```

AST · строки 1085–1096

```
1087 Вызывает check(IsInGameThread())
1088 Если (AsyncRenderStateJobQueue.IsValid())
1090   Вызывает AsyncRenderStateJobQueue->Tick(bWaitForCompletion)
1091   Если (AsyncRenderStateJobQueue->IsCompleted())
1093     Вызывает AsyncRenderStateJobQueue.Reset()
```

<a id="sym-244358"></a>

## UFastGeoWorldSubsystem::PushAsyncCreatePhysicsStateJobs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1098 · function

```
void UFastGeoWorldSubsystem::PushAsyncCreatePhysicsStateJobs(UFastGeoContainer * FastGeo)
```

Передаёт управление FastGeo->OnCreatePhysicsStateBegin_GameThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1098–1101

```
1100 Вызывает FastGeo->OnCreatePhysicsStateBegin_GameThread()
```

<a id="sym-244359"></a>

## UFastGeoWorldSubsystem::PushAsyncDestroyPhysicsStateJobs

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1103 · function

```
void UFastGeoWorldSubsystem::PushAsyncDestroyPhysicsStateJobs(UFastGeoContainer * FastGeo)
```

Передаёт управление FastGeo->OnDestroyPhysicsStateBegin_GameThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1103–1106

```
1105 Вызывает FastGeo->OnDestroyPhysicsStateBegin_GameThread()
```

<a id="sym-244360"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1109 · function

```
void UFastGeoWorldSubsystem::TickDebugTraceHUD()
```

AST с фрагментами · строки 1109–1525

```
1111 Объявляет — UWorld* World = GetWorld();
1112 Объявляет — APlayerController* PC = World ? World->GetFirstPlayerController() : nullptr;
1113 Если (!PC || !GEngine)
1115   Завершает вызов без значения
1118 Объявляет — auto DebugPrint = [](const FColor& Color, const FString& Msg) { GEngine->AddOnScreenDebugMessage(-1, 0.0f, Color, Msg, false); };
1123 Объявляет — FVector ViewLocation;
1124 Объявляет — FRotator ViewRotation;
1125 Вызывает PC->GetPlayerViewPoint(ViewLocation, ViewRotation)
1126 Объявляет — constexpr float TraceDistance = 50000.0f;
1127 Объявляет — const FVector TraceEnd = ViewLocation + ViewRotation.Vector() * TraceDistance;
1129 Объявляет — FHitResult HitResult;
1130 Объявляет — FCollisionQueryParams QueryParams;
1131 Записывает в QueryParams.bTraceComplex значение true
1132 Записывает в QueryParams.bReturnPhysicalMaterial значение true
1133 Если (!World->LineTraceSingleByChannel(HitResult, ViewLocation, TraceEnd, ECC_Visibility, QueryParams))
1135   Вызывает DebugPrint(FColor::Yellow, TEXT("[FastGeo Trace] No hit"))
1136   Завершает вызов без значения
1139 Вызывает DrawDebugSphere(World, HitResult.ImpactPoint, 25.0f, 12, FColor::Green, false, 0.0f)
1141 Объявляет — const FFastGeoPhysicsBodyInstanceOwner* FastGeoOwner = FFastGeoPhysicsBodyInstanceOwner::FromHitResult(HitResult);
1142 Если (!FastGeoOwner)
1144   Объявляет — UPrimitiveComponent* HitComp = HitResult.GetComponent();
1145   Объявляет — AActor* HitActor = HitComp ? HitComp->GetOwner() : nullptr;
1146   Вызывает DebugPrint(FColor::Yellow, FString::Printf(TEXT("[FastGeo Trace] Not FastGeo -- Actor: %s  Component: %s"), *GetNameSafe(HitActor), *GetNameSafe(HitComp)))
1147   Завершает вызов без значения
1149 Объявляет — FFastGeoComponent* FastGeoComponent = FastGeoOwner->GetOwnerComponent();
1150 Если (!FastGeoComponent)
1152   Вызывает DebugPrint(FColor::Red, TEXT("[FastGeo Trace] Null FastGeo component"))
1153   Завершает вызов без значения
1156 Объявляет — UFastGeoContainer* FastGeoContainer = FastGeoOwner->GetOwnerContainer();
1157 Если (!FastGeoContainer)
1159   Вызывает DebugPrint(FColor::Red, TEXT("[FastGeo Trace] Null FastGeo container"))
1160   Завершает вызов без значения
1163 Объявляет — auto GetComponentType = [](FFastGeoComponent& Component) -> const TCHAR* { if (Component.IsA<FFastGeoInstancedStaticMeshComponent>()) { return TEXT("FastGeoInstancedStaticMesh"); } if (Component.IsA<FFastGeoStaticMeshComponentBase>()) { return TEXT("FastGeoStaticMesh"); } return TEXT("FastGeoComponent"); };
1176 Объявляет — auto GetComponentStaticMesh = [](FFastGeoComponent& Component) -> FString { if (FFastGeoStaticMeshComponentBase* SM = Component.CastTo<FFastGeoStaticMeshComponentBase>()) { if (UStaticMesh* Mesh = SM->GetStaticMesh()) { return Mesh->GetName(); } } return TEXT("None"); };
1188 Объявляет — auto GetComponentSurrogateName = [](FFastGeoComponent& Component) -> FString { if (FFastGeoPrimitiveComponent* PrimComp = Component.CastTo<FFastGeoPrimitiveComponent>()) { if (UFastGeoSurrogateComponent* Surrogate = PrimComp->GetSurrogateComponent()) { if (AActor* Owner = Surrogate->GetOwner()) { return FString::Printf(TEXT("%s.%s"), *Owner->GetName(), *Surrogate->GetName()); } return Surrogate->GetName(); } } return TEXT("None"); };
1205 Объявляет — auto FormatCollisionResponses = [](const FCollisionResponseContainer& Responses) -> FString { UEnum* ChannelEnum = StaticEnum<ECollisionChannel>(); FString BlockChannels, OverlapChannels; for (int32 i = 0; i < ECC_MAX; ++i) { ECollisionResponse Response = Responses.GetResponse((ECollisionChannel)i); if (Response == ECR_Block) { if (BlockChannels.Len() > 0) { BlockChannels += TEXT(", "); } BlockChannels += ChannelEnum->GetNameStringByValue(i); } else if (Response == ECR_Overlap) { if (OverlapChannels.Len() > 0) { OverlapChannels += TEXT(", "); } OverlapChannels += ChannelEnum->GetNameStringByValue(i); } } constexpr int32 MaxResponseLen = 200; if (BlockChannels.Len() > MaxResponseLen) { BlockChannels.LeftInline(MaxResponseLen); BlockChannels += TEXT("..."); } if (OverlapChannels.Len() > MaxResponseLen) { OverlapChannels.LeftInline(MaxResponseLen); OverlapChannels += TEXT("..."); } FString Result; if (BlockChannels.Len() > 0) { Result += FString::Printf(TEXT("Block: %s"), *BlockChannels); } if (OverlapChannels.Len() > 0) { if (Result.Len() > 0) { Result += TEXT(" | "); } Result += FString::Printf(TEXT("Overlap: %s"), *OverlapChannels); } return Result.Len() > 0 ? Result : TEXT("(all Ignore)"); };
1259 Объявляет — auto GetCollisionEnabledName = [](ECollisionEnabled::Type CollisionEnabled) -> FString { return StaticEnum<ECollisionEnabled::Type>()->GetNameStringByValue(static_cast<__underlying_type(ECollisionEnabled::Type)>(CollisionEnabled)); };
1265 Объявляет — auto GetCollisionChannelName = [](ECollisionChannel Channel) -> FString { return StaticEnum<ECollisionChannel>()->GetNameStringByValue(Channel); };
1280 Объявляет — const FColor LevelColor(255, 100, 180);
1281 Объявляет — const FColor SurrogateColor(0, 200, 120);
1283 Вызывает DebugPrint(FColor::White, TEXT("[FastGeo Trace]"))
1286 Вызывает DebugPrint(FColor::Purple, TEXT("  [HitResult]"))
1287 Вызывает DebugPrint(FColor::Purple, FString::Printf(TEXT("    ImpactPoint: %s"), *HitResult.ImpactPoint.ToString()))
1288 Вызывает DebugPrint(FColor::Purple, FString::Printf(TEXT("    ImpactNormal: %s"), *HitResult.ImpactNormal.ToString()))
1289 Вызывает DebugPrint(FColor::Purple, FString::Printf(TEXT("    PhysicalMaterial: %s"), HitResult.PhysMaterial.IsValid() ? *HitResult.PhysMaterial->GetName() : TEXT("None")))
1290 Вызывает DebugPrint(FColor::Purple, FString::Printf(TEXT("    Distance: %.1f"), HitResult.Distance))
1293 Объявляет — const ULevel* Level = FastGeoContainer->GetLevel();
1294 Если (Level)
1296   Вызывает DebugPrint(LevelColor, TEXT("  [Level]"))
1297   Объявляет — UWorld* LevelWorld = Level->GetWorld();
1298   Вызывает DebugPrint(LevelColor, FString::Printf(TEXT("    Name: %s.%s"), LevelWorld ? *LevelWorld->GetName() : TEXT("None"), *Level->GetName()))
1300   Если (const IWorldPartitionCell* Cell = Level->GetWorldPartitionRuntimeCell())
1302     Вызывает DebugPrint(LevelColor, FString::Printf(TEXT("    Cell: %s (%s)"), *Cell->GetDebugName(), *Cell->GetLevelPackageName().ToString()))
1307 Объявляет — bool bHasSurrogate = false;
1308 Объявляет — UBodySetup* SurrogateBodySetup = nullptr;
1309 Объявляет — ECollisionEnabled::Type SurrogateCollisionEnabled = ECollisionEnabled::NoCollision;
1310 Объявляет — ECollisionChannel SurrogateObjectType = ECC_WorldStatic;
1311 Объявляет — FName SurrogateCollisionProfile;
1312 Объявляет — FCollisionResponseContainer SurrogateResponses;
1313 Объявляет — Chaos::FPhysicsObject* SurrogatePhysicsObject = nullptr;
1314 Объявляет — FBodyInstance* SurrogateBodyInstance = nullptr;
1315 Объявляет — FWalkableSlopeOverride SurrogateWalkableSlope;
1318 Если (const UFastGeoSurrogateComponent* SurrogateComponent = Cast<UFastGeoSurrogateComponent>(HitResult.GetComponent()))
1320   Объявляет — FString SurrogateName = SurrogateComponent->GetName();
1321   Если (AActor* SurrogateActor = SurrogateComponent->GetOwner())
1323     Записывает в SurrogateName значение FString::Printf(TEXT("%s.%s"), *SurrogateActor->GetName(), *SurrogateName)
1325   Вызывает DebugPrint(SurrogateColor, TEXT("  [Surrogate]"))
1326   Вызывает DebugPrint(SurrogateColor, FString::Printf(TEXT("    Name: %s"), *SurrogateName))
1327   Вызывает DebugPrint(SurrogateColor, FString::Printf(TEXT("    Transform: %s"), *SurrogateComponent->GetComponentTransform().ToString()))
1328   Вызывает DebugPrint(SurrogateColor, FString::Printf(TEXT("    BodyCount: %d"), SurrogateComponent->GetAllPhysicsObjects().Num()))
1330   Если (FBodyInstance* BodyInstance = SurrogateComponent->GetBodyInstance(NAME_None, true, HitResult.Item))
1332     Объявляет — const char* DebugName = "None";
1333     Ветка препроцессора — #if USE_BODYINSTANCE_DEBUG_NAMES
1334       Если (BodyInstance->CharDebugName.IsValid())
1336         Записывает в DebugName значение BodyInstance->CharDebugName->GetData()
1339     Объявляет — const int32 DecodedIndex = FFastGeoSurrogateBodyInstanceIndex::Decode(HitResult.Item);
1340     Вызывает DebugPrint(SurrogateColor, FString::Printf(TEXT("    BodyInstance (0x%08X -> idx:%d): %hs"), HitResult.Item, DecodedIndex, DebugName))
1342     Записывает в bHasSurrogate значение true
1343     Записывает в SurrogateBodyInstance значение BodyInstance
1344     Записывает в SurrogateBodySetup значение BodyInstance->GetBodySetup()
1345     Записывает в SurrogateCollisionEnabled значение SurrogateComponent->GetCollisionEnabled()
1346     Записывает в SurrogateObjectType значение SurrogateComponent->GetCollisionObjectType()
1347     Записывает в SurrogateCollisionProfile значение BodyInstance->GetCollisionProfileName()
1348     Записывает в SurrogateResponses значение BodyInstance->GetResponseToChannels()
1349     Записывает в SurrogatePhysicsObject значение SurrogateComponent->GetPhysicsObjectById(HitResult.Item)
1350     Записывает в SurrogateWalkableSlope значение SurrogateComponent->GetWalkableSlopeOverride()
1353     Вызывает DebugPrint(FColor::Orange, TEXT("    [Physics]"))
1354     Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      BodySetup: %s (%p)"), SurrogateBodySetup ? *SurrogateBodySetup->GetName() : TEXT("None"), SurrogateBodySetup))
1355     Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      CollisionEnabled: %s"), *GetCollisionEnabledName(SurrogateCollisionEnabled)))
1356     Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      ObjectType: %s"), *GetCollisionChannelName(SurrogateObjectType)))
1357     Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      CollisionProfile: %s"), *SurrogateCollisionProfile.ToString()))
1358     Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      Responses: %s"), *FormatCollisionResponses(SurrogateResponses)))
1359     Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      PhysicsObject: %p"), SurrogatePhysicsObject))
1362     Объявляет — const TCHAR* StepUpStr = (SurrogateComponent->CanCharacterStepUpOn == ECB_Yes) ? TEXT("Yes") : (SurrogateComponent->CanCharacterStepUpOn == ECB_No) ? TEXT("No") : TEXT("Owner");
1363     Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      CanCharacterStepUpOn: %s"), StepUpStr))
1365     Объявляет — const FWalkableSlopeOverride& SlopeOverride = BodyInstance->GetWalkableSlopeOverride();
1366     Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      WalkableSlope: %s (Angle: %.1f)"), *StaticEnum<EWalkableSlopeBehavior>()->GetNameStringByValue(SlopeOverride.GetWalkableSlopeBehavior()), SlopeOverride.GetWalkableSlopeAngle()))
1371 Вызывает DebugPrint(FColor::Yellow, TEXT("  [BodyInstanceOwner]"))
1372 Вызывает DebugPrint(FColor::Yellow, FString::Printf(TEXT("    Transform: %s"), *FastGeoOwner->GetPhysicsOwnerTransform().ToString()))
1373 Вызывает DebugPrint(FColor::Yellow, FString::Printf(TEXT("    IsWorldGeometry: %s"), FastGeoOwner->IsPhysicsObjectWorldGeometry() ? TEXT("true") : TEXT("false")))
1374 Вызывает DebugPrint(FColor::Yellow, FString::Printf(TEXT("    IsStaticPhysics: %s"), FastGeoOwner->IsStaticPhysics() ? TEXT("true") : TEXT("false")))
1378 Вызывает DebugPrint(FColor::Orange, TEXT("    [Physics]"))
1379 Объявляет — UBodySetup* OwnerBodySetup = FastGeoOwner->GetPhysicsBodySetup();
1380 Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      BodySetup: %s (%p)"), OwnerBodySetup ? *OwnerBodySetup->GetName() : TEXT("None"), OwnerBodySetup))
1382 Объявляет — ECollisionEnabled::Type OwnerCollisionEnabled = FastGeoOwner->GetCollisionEnabled();
1383 Объявляет — ECollisionChannel OwnerObjectType = FastGeoOwner->GetCollisionObjectType();
1384 Объявляет — FBodyInstance* OwnerBodyInstance = FastGeoOwner->GetBodyInstance();
1386 Если (bHasSurrogate)
1390   Если (SurrogatePhysicsObject != HitResult.PhysicsObject)
1392     Вызывает DebugPrint(FColor::Red, FString::Printf(TEXT("      MISMATCH PhysicsObject: Surrogate=%p vs HitResult=%p"), SurrogatePhysicsObject, HitResult.PhysicsObject))
1397   Если (SurrogateBodyInstance)
1399     Объявляет — const FWalkableSlopeOverride& PerItemWalkableSlope = SurrogateBodyInstance->GetWalkableSlopeOverride();
1400     Если (SurrogateWalkableSlope.GetWalkableSlopeBehavior() != PerItemWalkableSlope.GetWalkableSlopeBehavior() || SurrogateWalkableSlope.GetWalkableSlopeAngle() != PerItemWalkableSlope.GetWalkableSlopeAngle())
1403       Объявляет — UEnum* BehaviorEnum = StaticEnum<EWalkableSlopeBehavior>();
1404       Вызывает DebugPrint(FColor::Red, FString::Printf(TEXT("      MISMATCH WalkableSlope: Surrogate=%s/%.1f vs PerItem=%s/%.1f"), *BehaviorEnum->GetNameStringByValue(SurrogateWalkableSlope.GetWalkableSlopeBehavior()), SurrogateWalkableSlope.GetWalkableSlopeAngle(), *BehaviorEnum->GetNameStringByValue(PerItemWalkableSlope.GetWalkableSlopeBehavior()), PerItemWalkableSlope.GetWalkableSlopeAngle()))
1411   Если (SurrogateBodySetup != OwnerBodySetup)
1413     Вызывает DebugPrint(FColor::Red, FString::Printf(TEXT("      MISMATCH BodySetup: Surrogate=%s (%p) vs Owner=%s (%p)"), SurrogateBodySetup ? *SurrogateBodySetup->GetName() : TEXT("None"), SurrogateBodySetup, OwnerBodySetup ? *OwnerBodySetup->GetName() : TEXT("None"), OwnerBodySetup))
1417   Если (SurrogateCollisionEnabled != OwnerCollisionEnabled)
1419     Вызывает DebugPrint(FColor::Red, FString::Printf(TEXT("      MISMATCH CollisionEnabled: Surrogate=%s vs Owner=%s"), *GetCollisionEnabledName(SurrogateCollisionEnabled), *GetCollisionEnabledName(OwnerCollisionEnabled)))
1421   Если (SurrogateObjectType != OwnerObjectType)
1423     Вызывает DebugPrint(FColor::Red, FString::Printf(TEXT("      MISMATCH ObjectType: Surrogate=%s vs Owner=%s"), *GetCollisionChannelName(SurrogateObjectType), *GetCollisionChannelName(OwnerObjectType)))
1425   Если (OwnerBodyInstance)
1427     Объявляет — const FName OwnerCollisionProfile = OwnerBodyInstance->GetCollisionProfileName();
1428     Если (SurrogateCollisionProfile != OwnerCollisionProfile)
1430       Вызывает DebugPrint(FColor::Red, FString::Printf(TEXT("      MISMATCH CollisionProfile: Surrogate=%s vs Owner=%s"), *SurrogateCollisionProfile.ToString(), *OwnerCollisionProfile.ToString()))
1433     Объявляет — const FCollisionResponseContainer& OwnerResponses = OwnerBodyInstance->GetResponseToChannels();
1434     Объявляет — UEnum* ChannelEnum = StaticEnum<ECollisionChannel>();
1435     Объявляет — UEnum* ResponseEnum = StaticEnum<ECollisionResponse>();
1436     Объявляет — TArray<FString> DivergentChannels;
1437     Цикл — for (int32 i = 0; i < ECC_MAX; ++i)
1441       Объявляет — const FString ChannelName = ChannelEnum->GetNameStringByValue(i);
1442       Если (ChannelName.IsEmpty() || ChannelName.Contains(TEXT("Deprecated")) #if WITH_EDITOR || ChannelEnum->HasMetaData(TEXT("Hidden"), ChannelEnum->GetIndexByValue(i)) #endif )
1448         Переходит к следующей итерации — continue;
1451       Объявляет — const ECollisionResponse S = SurrogateResponses.GetResponse((ECollisionChannel)i);
1452       Объявляет — const ECollisionResponse O = OwnerResponses.GetResponse((ECollisionChannel)i);
1453       Если (S != O)
1455         Вызывает DivergentChannels.Add(FString::Printf(TEXT("%s[S:%s,O:%s]"), *ChannelName, *ResponseEnum->GetNameStringByValue(S), *ResponseEnum->GetNameStringByValue(O)))
1461     Если (DivergentChannels.Num() > 0)
1463       Вызывает DebugPrint(FColor::Red, FString::Printf(TEXT("      MISMATCH Responses (%d channel%s): %s"), DivergentChannels.Num(), DivergentChannels.Num() == 1 ? TEXT("") : TEXT("s"), *FString::Join(DivergentChannels, TEXT(", "))))
1470 Иначе
1473   Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      CollisionEnabled: %s"), *GetCollisionEnabledName(OwnerCollisionEnabled)))
1474   Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      ObjectType: %s"), *GetCollisionChannelName(OwnerObjectType)))
1475   Если (OwnerBodyInstance)
1477     Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      CollisionProfile: %s"), *OwnerBodyInstance->GetCollisionProfileName().ToString()))
1478     Вызывает DebugPrint(FColor::Orange, FString::Printf(TEXT("      Responses: %s"), *FormatCollisionResponses(OwnerBodyInstance->GetResponseToChannels())))
1483 Объявляет — const FColor ContainerColor(100, 200, 255);
1484 Вызывает DebugPrint(ContainerColor, TEXT("  [Container]"))
1485 Вызывает DebugPrint(ContainerColor, FString::Printf(TEXT("    Name: %s (%p)"), *FastGeoContainer->GetName(), FastGeoContainer))
1486 Вызывает DebugPrint(ContainerColor, TEXT("    Hit Component:"))
1487 Вызывает DebugPrint(FColor::Cyan, FString::Printf(TEXT("      %s (%p) Index=%d StaticMesh=%s Surrogate=%s"), GetComponentType(*FastGeoComponent), FastGeoComponent, FastGeoComponent->GetComponentIndex(), *GetComponentStaticMesh(*FastGeoComponent), *GetComponentSurrogateName(*FastGeoComponent)))
1490 Объявляет — int32 OtherCount = 0;
1491 Вызывает FastGeoContainer->ForEachComponentCluster([&OtherCount, FastGeoComponent](const FFastGeoComponentCluster& Cluster) { Cluster.ForEachComponent<const FFastGeoComponent>([&OtherCount, FastGeoComponent](const FFastGeoComponent& Component) { if (Component.GetComponentIndex() != FastGeoComponent->GetComponentIndex()) { ++OtherCount; } }); })
1502 Если (OtherCount > 0)
1504   Вызывает DebugPrint(ContainerColor, FString::Printf(TEXT("    Other Components: (%d)"), OtherCount))
1506   Объявляет — constexpr int32 MaxOtherComponents = 50;
1507   Объявляет — int32 PrintedCount = 0;
1508   Вызывает FastGeoContainer->ForEachComponentCluster([&](FFastGeoComponentCluster& Cluster) { Cluster.ForEachComponent<FFastGeoComponent>([&](FFastGeoComponent& Component) { if (Component.GetComponentIndex() != FastGeoComponent->GetComponentIndex() && PrintedCount < MaxOtherComponents) { ++PrintedCount; DebugPrint(ContainerColor, FString::Printf(TEXT("      %s (%p) Index=%d StaticMesh=%s Surrogate=%s"), GetComponentType(Component), &Component, Component.GetComponentIndex(), *GetComponentStaticMesh(Component), *GetComponentSurrogateName(Component))); } }); })
1520   Если (OtherCount > MaxOtherComponents)
1522     Вызывает DebugPrint(ContainerColor, FString::Printf(TEXT("      ... %d more components not shown"), OtherCount - MaxOtherComponents))
```

<a id="sym-244361"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d20e02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1119 · function

```
UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d20e02(const FColor& Color, const FString& Msg)
```

Лямбда AST · строки 1119–1121

```
1118 Захват лямбды — []
1120 Вызывает GEngine->AddOnScreenDebugMessage(-1, 0.0f, Color, Msg, false)
```

<a id="sym-244362"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d20f02

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1164 · function

```
const TCHAR * UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d20f02(FFastGeoComponent& Component)
```

Лямбда AST · строки 1164–1174

```
1163 Захват лямбды — []
1165 Если (Component.IsA<FFastGeoInstancedStaticMeshComponent>())
1167   Возвращает TEXT("FastGeoInstancedStaticMesh")
1169 Если (Component.IsA<FFastGeoStaticMeshComponentBase>())
1171   Возвращает TEXT("FastGeoStaticMesh")
1173 Возвращает TEXT("FastGeoComponent")
```

<a id="sym-244363"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21002

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1177 · function

```
FString UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21002(FFastGeoComponent& Component)
```

Лямбда AST · строки 1177–1186

```
1176 Захват лямбды — []
1178 Если (FFastGeoStaticMeshComponentBase* SM = Component.CastTo<FFastGeoStaticMeshComponentBase>())
1180   Если (UStaticMesh* Mesh = SM->GetStaticMesh())
1182     Возвращает Mesh->GetName()
1185 Возвращает TEXT("None")
```

<a id="sym-244364"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1189 · function

```
FString UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21102(FFastGeoComponent& Component)
```

Лямбда AST · строки 1189–1202

```
1188 Захват лямбды — []
1190 Если (FFastGeoPrimitiveComponent* PrimComp = Component.CastTo<FFastGeoPrimitiveComponent>())
1192   Если (UFastGeoSurrogateComponent* Surrogate = PrimComp->GetSurrogateComponent())
1194     Если (AActor* Owner = Surrogate->GetOwner())
1196       Возвращает FString::Printf(TEXT("%s.%s"), *Owner->GetName(), *Surrogate->GetName())
1198     Возвращает Surrogate->GetName()
1201 Возвращает TEXT("None")
```

<a id="sym-244365"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1206 · function

```
FString UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21202(const FCollisionResponseContainer& Responses)
```

Лямбда AST · строки 1206–1256

```
1205 Захват лямбды — []
1207 Объявляет — UEnum* ChannelEnum = StaticEnum<ECollisionChannel>();
1208 Объявляет — FString BlockChannels, OverlapChannels;
1209 Цикл — for (int32 i = 0; i < ECC_MAX; ++i)
1211   Объявляет — ECollisionResponse Response = Responses.GetResponse((ECollisionChannel)i);
1212   Если (Response == ECR_Block)
1214     Если (BlockChannels.Len() > 0)
1216       Обновляет BlockChannels операцией += с TEXT(", ")
1218     Обновляет BlockChannels операцией += с ChannelEnum->GetNameStringByValue(i)
1220   Иначе
1220     Если (Response == ECR_Overlap)
1222       Если (OverlapChannels.Len() > 0)
1224         Обновляет OverlapChannels операцией += с TEXT(", ")
1226       Обновляет OverlapChannels операцией += с ChannelEnum->GetNameStringByValue(i)
1230 Объявляет — constexpr int32 MaxResponseLen = 200;
1231 Если (BlockChannels.Len() > MaxResponseLen)
1233   Вызывает BlockChannels.LeftInline(MaxResponseLen)
1234   Обновляет BlockChannels операцией += с TEXT("...")
1236 Если (OverlapChannels.Len() > MaxResponseLen)
1238   Вызывает OverlapChannels.LeftInline(MaxResponseLen)
1239   Обновляет OverlapChannels операцией += с TEXT("...")
1242 Объявляет — FString Result;
1243 Если (BlockChannels.Len() > 0)
1245   Обновляет Result операцией += с FString::Printf(TEXT("Block: %s"), *BlockChannels)
1247 Если (OverlapChannels.Len() > 0)
1249   Если (Result.Len() > 0)
1251     Обновляет Result операцией += с TEXT(" | ")
1253   Обновляет Result операцией += с FString::Printf(TEXT("Overlap: %s"), *OverlapChannels)
1255 Возвращает Result.Len() > 0 ? Result : TEXT("(all Ignore)")
```

<a id="sym-244366"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21302

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1260 · function

```
FString UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21302(ECollisionEnabled::Type CollisionEnabled)
```

Лямбда AST · строки 1260–1262

```
1259 Захват лямбды — []
1261 Возвращает StaticEnum<ECollisionEnabled::Type>()->GetNameStringByValue(static_cast<__underlying_type(ECollisionEnabled::Type)>(CollisionEnabled))
```

<a id="sym-244367"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21402

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1266 · function

```
FString UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21402(ECollisionChannel Channel)
```

Лямбда AST · строки 1266–1268

```
1265 Захват лямбды — []
1267 Возвращает StaticEnum<ECollisionChannel>()->GetNameStringByValue(Channel)
```

<a id="sym-244368"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21502

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1492 · function

```
UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21502(const FFastGeoComponentCluster& Cluster)
```

Лямбда AST · строки 1492–1500

```
1491 Захват лямбды — [&OtherCount, FastGeoComponent]
1493 Вызывает Cluster.ForEachComponent<const FFastGeoComponent>([&OtherCount, FastGeoComponent](const FFastGeoComponent& Component) { if (Component.GetComponentIndex() != FastGeoComponent->GetComponentIndex()) { ++OtherCount; } })
```

<a id="sym-244369"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21502::__anon0042c5d21602

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1494 · function

```
UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21502::__anon0042c5d21602(const FFastGeoComponent& Component)
```

Лямбда AST · строки 1494–1499

```
1493 Захват лямбды — [&OtherCount, FastGeoComponent]
1495 Если (Component.GetComponentIndex() != FastGeoComponent->GetComponentIndex())
1497   Операция — ++OtherCount
```

<a id="sym-244370"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21702

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1509 · function

```
UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21702(FFastGeoComponentCluster& Cluster)
```

Лямбда AST · строки 1509–1518

```
1508 Захват лямбды — [&]
1510 Вызывает Cluster.ForEachComponent<FFastGeoComponent>([&](FFastGeoComponent& Component) { if (Component.GetComponentIndex() != FastGeoComponent->GetComponentIndex() && PrintedCount < MaxOtherComponents) { ++PrintedCount; DebugPrint(ContainerColor, FString::Printf(TEXT("      %s (%p) Index=%d StaticMesh=%s Surrogate=%s"), GetComponentType(Component), &Component, Component.GetComponentIndex(), *GetComponentStaticMesh(Component), *GetComponentSurrogateName(Component))); } })
```

<a id="sym-244371"></a>

## UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21702::__anon0042c5d21802

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Private/FastGeoWorldSubsystem.cpp, строка 1511 · function

```
UFastGeoWorldSubsystem::TickDebugTraceHUD::__anon0042c5d21702::__anon0042c5d21802(FFastGeoComponent& Component)
```

Лямбда AST · строки 1511–1517

```
1510 Захват лямбды — [&]
1512 Если (Component.GetComponentIndex() != FastGeoComponent->GetComponentIndex() && PrintedCount < MaxOtherComponents)
1514   Операция — ++PrintedCount
1515   Вызывает DebugPrint(ContainerColor, FString::Printf(TEXT("      %s (%p) Index=%d StaticMesh=%s Surrogate=%s"), GetComponentType(Component), &Component, Component.GetComponentIndex(), *GetComponentStaticMesh(Component), *GetComponentSurrogateName(Component)))
```

<a id="sym-244372"></a>

## FFastGeoStreamingModule::Get

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoStreamingModule.h, строка 14 · prototype

```
FFastGeoStreamingModule & FFastGeoStreamingModule::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-244373"></a>

## FFastGeoStreamingModule::StartupModule

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoStreamingModule.h, строка 17 · prototype

```
void FFastGeoStreamingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0245.md#sym-244164)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-244374"></a>

## FFastGeoStreamingModule::ShutdownModule

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoStreamingModule.h, строка 18 · prototype

```
void FFastGeoStreamingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0245.md#sym-244167)

<a id="sym-244375"></a>

## FFastGeoStreamingModule::IsFastGeoEnabled

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoStreamingModule.h, строка 20 · prototype

```
bool FFastGeoStreamingModule::IsFastGeoEnabled()
```

[Разбор связанной реализации](symbols-0245.md#sym-244168)

<a id="sym-244376"></a>

## FFastGeoStreamingModule::IsAsyncRenderWorkAllowed

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoStreamingModule.h, строка 21 · prototype

```
bool FFastGeoStreamingModule::IsAsyncRenderWorkAllowed()
```

[Разбор связанной реализации](symbols-0245.md#sym-244163)

<a id="sym-244377"></a>

## FFastGeoStreamingModule::OnWorldPreSendAllEndOfFrameUpdates

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoStreamingModule.h, строка 24 · prototype

```
void FFastGeoStreamingModule::OnWorldPreSendAllEndOfFrameUpdates(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0245.md#sym-244169)

<a id="sym-244378"></a>

## EnumToIndex

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 23 · function

```
uint32 EnumToIndex(EFastGeoTransform Value)
```

AST · строки 23–26

```
25 Возвращает static_cast<uint32>(Value)
```

<a id="sym-244379"></a>

## FFastGeoTransformResult::FFastGeoTransformResult

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 32 · prototype

```
FFastGeoTransformResult::FFastGeoTransformResult(EFastGeoTransform InTransformResult,const TCHAR * FailureReason=nullptr)
```

[Разбор связанной реализации](symbols-0245.md#sym-244287)

<a id="sym-244380"></a>

## FFastGeoTransformResult::FFastGeoTransformResult

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 33 · prototype

```
FFastGeoTransformResult::FFastGeoTransformResult(EFastGeoTransform InTransformResult,TFunctionRef<FString ()> FailureReasonFunc)
```

[Разбор связанной реализации](symbols-0245.md#sym-244288)

<a id="sym-244381"></a>

## FFastGeoTransformResult::GetResult

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 35 · function

```
EFastGeoTransform FFastGeoTransformResult::GetResult() const
```

AST · строки 35–35

```
35 Возвращает TransformResult
```

<a id="sym-244382"></a>

## FFastGeoTransformResult::GetResultIndex

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 36 · function

```
uint32 FFastGeoTransformResult::GetResultIndex() const
```

Возвращает результат EnumToIndex с аргументами TransformResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает EnumToIndex(TransformResult)
```

<a id="sym-244383"></a>

## FFastGeoTransformResult::GetReason

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 37 · function

```
const FString & FFastGeoTransformResult::GetReason() const
```

Границы Ctags · строки 37–37

```
37 Возвращает Reason
```

<a id="sym-244384"></a>

## UFastGeoTransformerSettings::PostLoad

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 101 · prototype

```
void UFastGeoTransformerSettings::PostLoad()
```

[Разбор связанной реализации](symbols-0245.md#sym-244201)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-244385"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::Serialize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 179 · prototype

```
void UFastGeoWorldPartitionRuntimeCellTransformer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0245.md#sym-244203)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-244386"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::Transform

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 185 · prototype

```
void UFastGeoWorldPartitionRuntimeCellTransformer::Transform(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0245.md#sym-244210)

Комментарий исходника

```
~ Begin UWorldPartitionRuntimeCellTransformer Interface.
```

<a id="sym-244387"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::ForEachIgnoredComponentClass

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 186 · prototype

```
void UFastGeoWorldPartitionRuntimeCellTransformer::ForEachIgnoredComponentClass(TFunctionRef<bool (const TSubclassOf<UActorComponent> &)> Func) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244212)

<a id="sym-244388"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::ForEachIgnoredExactComponentClass

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 187 · prototype

```
void UFastGeoWorldPartitionRuntimeCellTransformer::ForEachIgnoredExactComponentClass(TFunctionRef<bool (const TSubclassOf<UActorComponent> &)> Func) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244213)

<a id="sym-244389"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::BeginDestroy

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 191 · prototype

```
void UFastGeoWorldPartitionRuntimeCellTransformer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0245.md#sym-244204)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-244390"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::PreEditChange

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 192 · prototype

```
void UFastGeoWorldPartitionRuntimeCellTransformer::PreEditChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0245.md#sym-244285)

<a id="sym-244391"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::PostEditChangeProperty

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 193 · prototype

```
void UFastGeoWorldPartitionRuntimeCellTransformer::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0245.md#sym-244286)

<a id="sym-244392"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::GetCurrentTransformer

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 197 · function

```
const UFastGeoWorldPartitionRuntimeCellTransformer * UFastGeoWorldPartitionRuntimeCellTransformer::GetCurrentTransformer()
```

AST · строки 197–197

```
197 Возвращает CurrentTransformer
```

<a id="sym-244393"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsActorTransformable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 201 · function

```
bool UFastGeoWorldPartitionRuntimeCellTransformer::IsActorTransformable(AActor * InActor,FString & OutReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 201–201

```
201 Возвращает true
```

<a id="sym-244394"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsComponentTransformable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 203 · function

```
bool UFastGeoWorldPartitionRuntimeCellTransformer::IsComponentTransformable(UActorComponent * InComponent,FString & OutReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 203–203

```
203 Возвращает true
```

<a id="sym-244395"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsFullyTransformedActorDeletable

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 205 · function

```
bool UFastGeoWorldPartitionRuntimeCellTransformer::IsFullyTransformedActorDeletable(AActor * InActor,FString & OutReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 205–205

```
205 Возвращает true
```

<a id="sym-244396"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsComponentMobilitySupported

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 207 · prototype

```
bool UFastGeoWorldPartitionRuntimeCellTransformer::IsComponentMobilitySupported(USceneComponent * InComponent,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244234)

Комментарий исходника

```
Whether component mobility is supported by the transformer.
```

<a id="sym-244397"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::FTransformationStats::DumpStats

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 224 · prototype

```
void UFastGeoWorldPartitionRuntimeCellTransformer::FTransformationStats::DumpStats(const TCHAR * InPrefixString) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244228)

<a id="sym-244398"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 242 · prototype

```
FFastGeoTransformResult UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformActor(AActor * InActor,bool & bOutIsActorFullyTransformable,TArray<UActorComponent * > & OutTransformableComponents,TArray<FComponentReport> * OutComponentReports=nullptr) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244235)

<a id="sym-244399"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedActorClass

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 243 · prototype

```
FFastGeoTransformResult UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedActorClass(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244229)

<a id="sym-244400"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 244 · prototype

```
FFastGeoTransformResult UFastGeoWorldPartitionRuntimeCellTransformer::CanTransformComponent(UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244263)

<a id="sym-244401"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 245 · prototype

```
FFastGeoTransformResult UFastGeoWorldPartitionRuntimeCellTransformer::IsAllowedComponentClass(UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244257)

<a id="sym-244402"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanRemoveActor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 246 · prototype

```
bool UFastGeoWorldPartitionRuntimeCellTransformer::CanRemoveActor(AActor * InActor,TSet<UActorComponent * > & InIgnoredComponents) const
```

Реализация для этой записи пока не установлена.

<a id="sym-244403"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::CanAlwaysIgnoreActor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 247 · prototype

```
bool UFastGeoWorldPartitionRuntimeCellTransformer::CanAlwaysIgnoreActor(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244209)

<a id="sym-244404"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::OnSelectionChanged

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 248 · prototype

```
void UFastGeoWorldPartitionRuntimeCellTransformer::OnSelectionChanged(UObject * Object)
```

[Разбор связанной реализации](symbols-0245.md#sym-244206)

<a id="sym-244405"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::IsDebugMode

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 249 · prototype

```
bool UFastGeoWorldPartitionRuntimeCellTransformer::IsDebugMode() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244205)

<a id="sym-244406"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::BuildActorsReferencesMap

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 251 · prototype

```
TMap<AActor *,TArray<AActor * >> UFastGeoWorldPartitionRuntimeCellTransformer::BuildActorsReferencesMap(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0245.md#sym-244214)

<a id="sym-244407"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 252 · prototype

```
void UFastGeoWorldPartitionRuntimeCellTransformer::GatherTransformableActors(const TArray<AActor * > & InActors,const ULevel * InLevel,TArray<TPair<AActor *,FTransformableActor>> & OutTransformableActors,FTransformationStats & OutStats,TArray<FActorReport> * OutReports=nullptr)
```

[Разбор связанной реализации](symbols-0245.md#sym-244216)

<a id="sym-244408"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::DumpDebugReport

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 253 · prototype

```
void UFastGeoWorldPartitionRuntimeCellTransformer::DumpDebugReport(const TCHAR * Title,const TArray<AActor * > & IgnoredActors,const TArray<FActorReport> & ActorReports,const FTransformationStats & Stats)
```

[Разбор связанной реализации](symbols-0245.md#sym-244224)

<a id="sym-244409"></a>

## UFastGeoWorldPartitionRuntimeCellTransformer::GetSettings

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/Public/FastGeoWorldPartitionRuntimeCellTransformer.h, строка 261 · function

```
const UFastGeoTransformerSettings & UFastGeoWorldPartitionRuntimeCellTransformer::GetSettings() const
```

Границы Ctags · строки 261–265

```
263 Вызывает check(EmbeddedSettings)
264 Возвращает (Settings != nullptr) ? *Settings : *EmbeddedSettings
```

<a id="sym-244410"></a>

## UAssetDefinition_FastGeoTransformerSettings::GetAssetDisplayName

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoAssetDefinitions.cpp, строка 10 · function

```
FText UAssetDefinition_FastGeoTransformerSettings::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_FastGeoTransformerSettings", "FastGeo Transformer Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_FastGeoTransformerSettings", "FastGeo Transformer Settings")
```

<a id="sym-244411"></a>

## UAssetDefinition_FastGeoTransformerSettings::GetAssetColor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoAssetDefinitions.cpp, строка 15 · function

```
FLinearColor UAssetDefinition_FastGeoTransformerSettings::GetAssetColor() const
```

AST · строки 15–18

```
17 Возвращает FLinearColor(FColor(12, 65, 12))
```

<a id="sym-244412"></a>

## UAssetDefinition_FastGeoTransformerSettings::GetAssetClass

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoAssetDefinitions.cpp, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_FastGeoTransformerSettings::GetAssetClass() const
```

Возвращает результат UFastGeoTransformerSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UFastGeoTransformerSettings::StaticClass()
```

<a id="sym-244413"></a>

## UAssetDefinition_FastGeoTransformerSettings::CanLocalize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoAssetDefinitions.cpp, строка 25 · function

```
FAssetSupportResponse UAssetDefinition_FastGeoTransformerSettings::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-244414"></a>

## UAssetDefinition_FastGeoTransformerSettings::GetAssetCategories

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoAssetDefinitions.cpp, строка 30 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_FastGeoTransformerSettings::GetAssetCategories() const
```

AST · строки 30–34

```
32 Объявляет — static const FAssetCategoryPath Categories[] = { EAssetCategoryPaths::World };
33 Возвращает Categories
```

<a id="sym-244415"></a>

## UAssetDefinition_FastGeoTransformerSettings::GetAssetDisplayName

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoAssetDefinitions.h, строка 17 · prototype

```
FText UAssetDefinition_FastGeoTransformerSettings::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244410)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-244416"></a>

## UAssetDefinition_FastGeoTransformerSettings::GetAssetColor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoAssetDefinitions.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_FastGeoTransformerSettings::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244411)

<a id="sym-244417"></a>

## UAssetDefinition_FastGeoTransformerSettings::GetAssetClass

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoAssetDefinitions.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_FastGeoTransformerSettings::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244412)

<a id="sym-244418"></a>

## UAssetDefinition_FastGeoTransformerSettings::CanLocalize

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoAssetDefinitions.h, строка 20 · prototype

```
FAssetSupportResponse UAssetDefinition_FastGeoTransformerSettings::CanLocalize(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244413)

<a id="sym-244419"></a>

## UAssetDefinition_FastGeoTransformerSettings::GetAssetCategories

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoAssetDefinitions.h, строка 21 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_FastGeoTransformerSettings::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244414)

<a id="sym-244420"></a>

## FConvertFastGeoSettingsAssetButtonCustomization::MakeInstance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoDetailsCustomization.cpp, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FConvertFastGeoSettingsAssetButtonCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FConvertFastGeoSettingsAssetButtonCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает MakeShareable(new FConvertFastGeoSettingsAssetButtonCustomization)
```

<a id="sym-244421"></a>

## FConvertFastGeoSettingsAssetButtonCustomization::CustomizeHeader

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoDetailsCustomization.cpp, строка 22 · function

```
void FConvertFastGeoSettingsAssetButtonCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 22–92

```
24 Объявляет — bool bCreateConvertButton = false;
28 Объявляет — TArray<UObject*> Objects;
29 Вызывает PropertyHandle->GetOuterObjects(Objects)
30 Объявляет — TWeakObjectPtr<UFastGeoTransformerSettings> TransformerSettings;
31 Объявляет — TWeakObjectPtr<UFastGeoWorldPartitionRuntimeCellTransformer> Transformer;
33 Если (Objects.Num() == 1)
36   Записывает в TransformerSettings значение Cast<UFastGeoTransformerSettings>(Objects[0])
37   Если (TransformerSettings != nullptr)
41     Записывает в Transformer значение Cast<UFastGeoWorldPartitionRuntimeCellTransformer>(TransformerSettings->GetOuter())
42     Если (Transformer != nullptr)
44       Записывает в bCreateConvertButton значение true
49 Если (!bCreateConvertButton)
52   Завершает вызов без значения
55 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked_Lambda([Transformer, TransformerSettings]() { if (!Transformer.IsValid() || !TransformerSettings.IsValid()) { return FReply::Handled(); } // Support undo const FScopedTransaction Transaction(LOCTEXT("ConvertFastGeoSettings", "Convert FastGeo Settings to standalone asset")); // Create a new settings asset, then populate it with the current settings, then install the new asset in the transformer to replace these embedded settings FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools"); UFastGeoFactory* Factory = NewObject<UFastGeoFactory>(); Factory->InitialSettings = TransformerSettings.Get(); // Set up the factory for a copy, since there are no AssetTools API to create an Asset with Dialog AND copy from an existing object UFastGeoTransformerSettings* SettingsAsset = Cast<UFastGeoTransformerSettings>(IAssetTools::Get().CreateAssetWithDialog(UFastGeoTransformerSettings::StaticClass(), Factory)); if (SettingsAsset) { // Install the new Asset in the Transformer Transformer->Settings = SettingsAsset; Transformer->GetPackage()->SetDirtyFlag(true); } return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("ConvertFastGeoSettingToAssetButton", "Convert to Asset")) .ToolTipText(LOCTEXT("ConvertFastGeoSettingToAsset_ToolTip", "Convert these settings to a separate reusable asset")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-244422"></a>

## FConvertFastGeoSettingsAssetButtonCustomization::CustomizeHeader::__anoneb6da1810102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoDetailsCustomization.cpp, строка 65 · function

```
FConvertFastGeoSettingsAssetButtonCustomization::CustomizeHeader::__anoneb6da1810102()
```

Лямбда AST · строки 65–84

```
64 Захват лямбды — [Transformer, TransformerSettings]
66 Если (!Transformer.IsValid() || !TransformerSettings.IsValid())
68   Возвращает FReply::Handled()
71 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConvertFastGeoSettings", "Convert FastGeo Settings to standalone asset"));
73 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
74 Объявляет — UFastGeoFactory* Factory = NewObject<UFastGeoFactory>();
75 Записывает в Factory->InitialSettings значение TransformerSettings.Get()
76 Объявляет — UFastGeoTransformerSettings* SettingsAsset = Cast<UFastGeoTransformerSettings>(IAssetTools::Get().CreateAssetWithDialog(UFastGeoTransformerSettings::StaticClass(), Factory));
77 Если (SettingsAsset)
80   Записывает в Transformer->Settings значение SettingsAsset
81   Вызывает Transformer->GetPackage()->SetDirtyFlag(true)
83 Возвращает FReply::Handled()
```

<a id="sym-244423"></a>

## FConvertFastGeoSettingsAssetButtonCustomization::MakeInstance

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoDetailsCustomization.h, строка 14 · prototype

```
TSharedRef<IPropertyTypeCustomization> FConvertFastGeoSettingsAssetButtonCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0245.md#sym-244420)

<a id="sym-244424"></a>

## FConvertFastGeoSettingsAssetButtonCustomization::CustomizeHeader

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoDetailsCustomization.h, строка 17 · prototype

```
void FConvertFastGeoSettingsAssetButtonCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0245.md#sym-244421)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-244425"></a>

## FConvertFastGeoSettingsAssetButtonCustomization::CustomizeChildren

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoDetailsCustomization.h, строка 18 · function

```
void FConvertFastGeoSettingsAssetButtonCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-244426"></a>

## UFastGeoFactory::UFastGeoFactory

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoFactory.cpp, строка 10 · function

```
UFastGeoFactory::UFastGeoFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в SupportedClass значение UFastGeoTransformerSettings::StaticClass()
14 Записывает в bCreateNew значение true
15 Записывает в bEditorImport значение false
16 Записывает в bEditAfterNew значение true
```

<a id="sym-244427"></a>

## UFastGeoFactory::FactoryCreateNew

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoFactory.cpp, строка 19 · function

```
UObject * UFastGeoFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–27

```
21 Если (InitialSettings != nullptr)
23   Возвращает NewObject<UFastGeoTransformerSettings>(InParent, InName, Flags, InitialSettings)
26 Возвращает NewObject<UFastGeoTransformerSettings>(InParent, InName, Flags)
```

<a id="sym-244428"></a>

## UFastGeoFactory::FactoryCreateNew

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoFactory.h, строка 21 · prototype

```
UObject * UFastGeoFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0245.md#sym-244427)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-244429"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoStreamingEditorModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FFastGeoStreamingEditorModule,FastGeoStreamingEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-244430"></a>

## FFastGeoStreamingEditorModule::StartupModule

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoStreamingEditorModule.cpp, строка 16 · function

```
void FFastGeoStreamingEditorModule::StartupModule()
```

AST · строки 16–25

```
19 Если (FPropertyEditorModule* const PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
21   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FFastGeoConversionButton::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FConvertFastGeoSettingsAssetButtonCustomization::MakeInstance))
24 Вызывает USelection::SelectionChangedEvent.AddRaw(this, &FFastGeoStreamingEditorModule::OnEditorSelectionChanged)
```

<a id="sym-244431"></a>

## FFastGeoStreamingEditorModule::ShutdownModule

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoStreamingEditorModule.cpp, строка 27 · function

```
void FFastGeoStreamingEditorModule::ShutdownModule()
```

AST · строки 27–38

```
29 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
31   Если (FPropertyEditorModule* const PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
33     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FFastGeoConversionButton::StaticStruct()->GetFName())
37 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
```

<a id="sym-244432"></a>

## FFastGeoStreamingEditorModule::OnEditorSelectionChanged

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoStreamingEditorModule.cpp, строка 40 · function

```
void FFastGeoStreamingEditorModule::OnEditorSelectionChanged(UObject *)
```

AST · строки 40–53

```
42 Цикл — for (TObjectIterator<UFastGeoContainer> It(RF_ClassDefaultObject, /*bIncludeDerivedClasses=*/true, EInternalObjectFlags::Garbage); It; ++It)
44   Вызывает It->ForEachComponentCluster([](FFastGeoComponentCluster& Cluster) { // Currently only Procedural ISM components support selection. Cluster.ForEachComponent<FFastGeoProceduralISMComponent>([](FFastGeoProceduralISMComponent& Component) { Component.UpdateEditorSelectionState(); }); })
```

<a id="sym-244433"></a>

## FFastGeoStreamingEditorModule::OnEditorSelectionChanged::__anon0ed876b90102

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoStreamingEditorModule.cpp, строка 45 · function

```
FFastGeoStreamingEditorModule::OnEditorSelectionChanged::__anon0ed876b90102(FFastGeoComponentCluster& Cluster)
```

Лямбда AST · строки 45–51

```
44 Захват лямбды — []
47 Вызывает Cluster.ForEachComponent<FFastGeoProceduralISMComponent>([](FFastGeoProceduralISMComponent& Component) { Component.UpdateEditorSelectionState(); })
```

<a id="sym-244434"></a>

## FFastGeoStreamingEditorModule::OnEditorSelectionChanged::__anon0ed876b90102::__anon0ed876b90202

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoStreamingEditorModule.cpp, строка 48 · function

```
FFastGeoStreamingEditorModule::OnEditorSelectionChanged::__anon0ed876b90102::__anon0ed876b90202(FFastGeoProceduralISMComponent& Component)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — []
49 Вызывает Component.UpdateEditorSelectionState()
```

<a id="sym-244435"></a>

## FFastGeoStreamingEditorModule::StartupModule

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoStreamingEditorModule.h, строка 11 · prototype

```
void FFastGeoStreamingEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0245.md#sym-244430)

<a id="sym-244436"></a>

## FFastGeoStreamingEditorModule::ShutdownModule

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoStreamingEditorModule.h, строка 12 · prototype

```
void FFastGeoStreamingEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0245.md#sym-244431)

<a id="sym-244437"></a>

## FFastGeoStreamingEditorModule::OnEditorSelectionChanged

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/Private/FastGeoStreamingEditorModule.h, строка 15 · prototype

```
void FFastGeoStreamingEditorModule::OnEditorSelectionChanged(UObject *)
```

[Разбор связанной реализации](symbols-0245.md#sym-244432)

<a id="sym-244438"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/ActorFactoryFieldSystem.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(AFFS_Log,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-244439"></a>

## UActorFactoryFieldSystem::UActorFactoryFieldSystem

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/ActorFactoryFieldSystem.cpp, строка 15 · function

```
UActorFactoryFieldSystem::UActorFactoryFieldSystem(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–20

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в DisplayName значение LOCTEXT("FieldSystemDisplayName", "FieldSystem")
19 Записывает в NewActorClass значение AFieldSystemActor::StaticClass()
```

<a id="sym-244440"></a>

## UActorFactoryFieldSystem::CanCreateActorFrom

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/ActorFactoryFieldSystem.cpp, строка 22 · function

```
bool UActorFactoryFieldSystem::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 22–31

```
24 Если (!AssetData.IsValid() || !AssetData.GetClass()->IsChildOf(UFieldSystem::StaticClass()))
26   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoFieldSystemSpecified", "No FieldSystem mesh was specified.")
27   Возвращает false
30 Возвращает true
```

<a id="sym-244441"></a>

## UActorFactoryFieldSystem::PostSpawnActor

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/ActorFactoryFieldSystem.cpp, строка 33 · function

```
void UActorFactoryFieldSystem::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 33–48

```
35 Вызывает Super::PostSpawnActor(Asset, NewActor)
37 Объявляет — UFieldSystem* FieldSystem = CastChecked<UFieldSystem>(Asset);
38 Объявляет — AFieldSystemActor* NewFieldSystemActor = CastChecked<AFieldSystemActor>(NewActor);
41 Вызывает NewFieldSystemActor->GetFieldSystemComponent()->UnregisterComponent()
44 Вызывает NewFieldSystemActor->GetFieldSystemComponent()->SetFieldSystem(FieldSystem)
47 Вызывает NewFieldSystemActor->GetFieldSystemComponent()->RegisterComponent()
```

<a id="sym-244442"></a>

## UActorFactoryFieldSystem::PostSpawnActor

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/ActorFactoryFieldSystem.h, строка 18 · prototype

```
void UActorFactoryFieldSystem::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0245.md#sym-244441)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-244443"></a>

## UActorFactoryFieldSystem::CanCreateActorFrom

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/ActorFactoryFieldSystem.h, строка 19 · prototype

```
bool UActorFactoryFieldSystem::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0245.md#sym-244440)

<a id="sym-244444"></a>

## FAssetTypeActions_FieldSystem::GetSupportedClass

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/AssetTypeActions_FieldSystem.cpp, строка 10 · function

```
UClass * FAssetTypeActions_FieldSystem::GetSupportedClass() const
```

Возвращает результат UFieldSystem::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UFieldSystem::StaticClass()
```

<a id="sym-244445"></a>

## FAssetTypeActions_FieldSystem::GetThumbnailInfo

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/AssetTypeActions_FieldSystem.cpp, строка 15 · function

```
UThumbnailInfo * FAssetTypeActions_FieldSystem::GetThumbnailInfo(UObject * Asset) const
```

AST · строки 15–19

```
17 Объявляет — UFieldSystem* FieldSystem = CastChecked<UFieldSystem>(Asset);
18 Возвращает NewObject<USceneThumbnailInfo>(FieldSystem, NAME_None, RF_Transactional)
```

<a id="sym-244446"></a>

## FAssetTypeActions_FieldSystem::GetActions

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/AssetTypeActions_FieldSystem.cpp, строка 21 · function

```
void FAssetTypeActions_FieldSystem::GetActions(const TArray<UObject * > & InObjects,FToolMenuSection & Section)
```

Передаёт управление FAssetTypeActions_Base::GetActions с аргументами InObjects, Section. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает FAssetTypeActions_Base::GetActions(InObjects, Section)
```

<a id="sym-244447"></a>

## FAssetTypeActions_FieldSystem::OpenAssetEditor

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/AssetTypeActions_FieldSystem.cpp, строка 26 · function

```
void FAssetTypeActions_FieldSystem::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-244448"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/FieldSystemEditorCommands.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(UFEC_Log,NoLogging,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-244449"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/FieldSystemEditorModule.cpp, строка 11 · function

```
IMPLEMENT_MODULE(IFieldSystemEditorModule,FieldSystemEditor)
```

Границы Ctags · строки 11–25

```
15 Вызывает FFieldSystemEditorStyle::Get()
17 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
18 Объявляет — IAssetTools& AssetTools = AssetToolsModule.Get();
19 Записывает в AssetTypeActions_FieldSystem значение new FAssetTypeActions_FieldSystem()
20 Вызывает AssetTools.RegisterAssetTypeActions(MakeShareable(AssetTypeActions_FieldSystem))
22 Если (GIsEditor && !IsRunningCommandlet())
```

<a id="sym-244450"></a>

## IFieldSystemEditorModule::ShutdownModule

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/FieldSystemEditorModule.cpp, строка 27 · function

```
void IFieldSystemEditorModule::ShutdownModule()
```

AST · строки 27–35

```
29 Если (UObjectInitialized())
31   Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
32   Объявляет — IAssetTools& AssetTools = AssetToolsModule.Get();
33   Вызывает AssetTools.UnregisterAssetTypeActions(AssetTypeActions_FieldSystem->AsShared())
```

<a id="sym-244451"></a>

## FFieldSystemEditorStyle::FFieldSystemEditorStyle

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/FieldSystemEditorStyle.h, строка 12 · function

```
FFieldSystemEditorStyle::FFieldSystemEditorStyle()
```

AST · строки 12–25

```
12 Инициализирует — : FSlateStyleSet("FieldSystemEditorStyle")
14 Объявляет — const FVector2D Icon16x16(16.f, 16.f);
15 Объявляет — const FVector2D Icon64x64(64.f, 64.f);
17 Ветка препроцессора — #if !IS_MONOLITHIC
18   Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/FieldSystemPlugin/Resources"))
21 Вызывает Set("ClassIcon.FieldSystem", new FSlateImageBrush(RootToContentDir(TEXT("FieldSystem_16x.png")), Icon16x16))
22 Вызывает Set("ClassThumbnail.FieldSystem", new FSlateImageBrush(RootToContentDir(TEXT("FieldSystem_64x.png")), Icon64x64))
24 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-244452"></a>

## FFieldSystemEditorStyle::~FFieldSystemEditorStyle

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/FieldSystemEditorStyle.h, строка 27 · function

```
FFieldSystemEditorStyle::~FFieldSystemEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-244453"></a>

## FFieldSystemEditorStyle::Get

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/FieldSystemEditorStyle.h, строка 34 · function

```
FFieldSystemEditorStyle & FFieldSystemEditorStyle::Get()
```

Границы Ctags · строки 34–41

```
36 Если (!Singleton.IsSet())
38   Вызывает Singleton.Emplace()
40 Возвращает Singleton.GetValue()
```

<a id="sym-244454"></a>

## FFieldSystemEditorStyle::Destroy

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/FieldSystemEditorStyle.h, строка 43 · function

```
void FFieldSystemEditorStyle::Destroy()
```

Передаёт управление Singleton.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Singleton.Reset()
```

<a id="sym-244455"></a>

## UFieldSystemFactory::UFieldSystemFactory

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/FieldSystemFactory.cpp, строка 12 · function

```
UFieldSystemFactory::UFieldSystemFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в bCreateNew значение true
16 Записывает в bEditAfterNew значение true
17 Записывает в SupportedClass значение UFieldSystem::StaticClass()
```

<a id="sym-244456"></a>

## UFieldSystemFactory::StaticFactoryCreateNew

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/FieldSystemFactory.cpp, строка 20 · function

```
UFieldSystem * UFieldSystemFactory::StaticFactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 20–25

```
22 Объявляет — UFieldSystem* System = static_cast<UFieldSystem*>(NewObject<UFieldSystem>(InParent, Class, Name, Flags | RF_Transactional | RF_Public | RF_Standalone));
23 Вызывает System->MarkPackageDirty()
24 Возвращает System
```

<a id="sym-244457"></a>

## UFieldSystemFactory::FactoryCreateNew

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Private/Field/FieldSystemFactory.cpp, строка 27 · function

```
UObject * UFieldSystemFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 27–33

```
30 Объявляет — UFieldSystem* NewFieldSystem = StaticFactoryCreateNew(Class, InParent, Name, Flags, Context, Warn);
31 Вызывает NewFieldSystem->MarkPackageDirty()
32 Возвращает NewFieldSystem
```

<a id="sym-244458"></a>

## FAssetTypeActions_FieldSystem::GetName

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/AssetTypeActions_FieldSystem.h, строка 13 · function

```
FText FAssetTypeActions_FieldSystem::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_FieldSystem", "Field System". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_FieldSystem", "Field System")
```

<a id="sym-244459"></a>

## FAssetTypeActions_FieldSystem::GetActions

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/AssetTypeActions_FieldSystem.h, строка 14 · prototype

```
void FAssetTypeActions_FieldSystem::GetActions(const TArray<UObject * > & InObjects,struct FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0245.md#sym-244446)

<a id="sym-244460"></a>

## FAssetTypeActions_FieldSystem::GetTypeColor

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/AssetTypeActions_FieldSystem.h, строка 15 · function

```
FColor FAssetTypeActions_FieldSystem::GetTypeColor() const
```

Возвращает результат FColor с аргументами 255, 192, 128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(255, 192, 128)
```

<a id="sym-244461"></a>

## FAssetTypeActions_FieldSystem::GetSupportedClass

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/AssetTypeActions_FieldSystem.h, строка 16 · prototype

```
UClass * FAssetTypeActions_FieldSystem::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244444)

<a id="sym-244462"></a>

## FAssetTypeActions_FieldSystem::OpenAssetEditor

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/AssetTypeActions_FieldSystem.h, строка 17 · prototype

```
void FAssetTypeActions_FieldSystem::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0245.md#sym-244447)

<a id="sym-244463"></a>

## FAssetTypeActions_FieldSystem::GetCategories

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/AssetTypeActions_FieldSystem.h, строка 18 · function

```
uint32 FAssetTypeActions_FieldSystem::GetCategories()
```

AST · строки 18–18

```
18 Возвращает EAssetTypeCategories::Physics
```

<a id="sym-244464"></a>

## FAssetTypeActions_FieldSystem::GetThumbnailInfo

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/AssetTypeActions_FieldSystem.h, строка 19 · prototype

```
UThumbnailInfo * FAssetTypeActions_FieldSystem::GetThumbnailInfo(UObject * Asset) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244445)

<a id="sym-244465"></a>

## IFieldSystemEditorModule::StartupModule

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/FieldSystemEditorModule.h, строка 18 · prototype

```
void IFieldSystemEditorModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-244466"></a>

## IFieldSystemEditorModule::ShutdownModule

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/FieldSystemEditorModule.h, строка 19 · prototype

```
void IFieldSystemEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0245.md#sym-244450)

<a id="sym-244467"></a>

## IFieldSystemEditorModule::Get

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/FieldSystemEditorModule.h, строка 28 · function

```
IFieldSystemEditorModule & IFieldSystemEditorModule::Get()
```

Границы Ctags · строки 28–31

```
30 Возвращает FModuleManager::LoadModuleChecked< IFieldSystemEditorModule >("FieldSystemEditorModule")
```

<a id="sym-244468"></a>

## IFieldSystemEditorModule::IsAvailable

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/FieldSystemEditorModule.h, строка 38 · function

```
bool IFieldSystemEditorModule::IsAvailable()
```

AST · строки 38–41

```
40 Возвращает FModuleManager::Get().IsModuleLoaded("FieldSystemEditorModule")
```

<a id="sym-244469"></a>

## UFieldSystemFactory::FactoryCreateNew

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/FieldSystemFactory.h, строка 26 · prototype

```
UObject * UFieldSystemFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0245.md#sym-244457)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-244470"></a>

## UFieldSystemFactory::StaticFactoryCreateNew

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/Public/Field/FieldSystemFactory.h, строка 29 · prototype

```
UFieldSystem * UFieldSystemFactory::StaticFactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0245.md#sym-244456)

<a id="sym-244471"></a>

## UE::FloatingProperties::CombineUpdateResult

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 12 · function

```
EFloatingPropertiesUpdateResult UE::FloatingProperties::CombineUpdateResult(EFloatingPropertiesUpdateResult InCurrentResult,EFloatingPropertiesUpdateResult InNewResult)
```

Границы Ctags · строки 12–32

```
15 Если (InNewResult == EFloatingPropertiesUpdateResult::Failed)
17   Возвращает EFloatingPropertiesUpdateResult::Failed
20 Выбор ветви — switch (InCurrentResult)
22   Ветка EFloatingPropertiesUpdateResult::Failed
23     Возвращает EFloatingPropertiesUpdateResult::Failed
25   Ветка EFloatingPropertiesUpdateResult::Updated
26     Возвращает EFloatingPropertiesUpdateResult::Updated
28   Ветка EFloatingPropertiesUpdateResult::AlreadyUpToDate
29   Ветка default
30     Возвращает InNewResult
```

<a id="sym-244472"></a>

## FFloatingPropertiesPropertyNode::FFloatingPropertiesPropertyNode

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 34 · function

```
FFloatingPropertiesPropertyNode::FFloatingPropertiesPropertyNode(FloatingPropertiesPropertyNodeContainer * InLinkedList,TSharedRef<SFloatingPropertiesPropertyWidget> InPropertyWidget,int32 InIndex)
```

AST · строки 34–46

```
36 Инициализирует — : LinkedList(InLinkedList) , MyIndex(InIndex) , ParentNodeIndex(INDEX_NONE) , ChildNodeIndex(INDEX_NONE) , PropertyWidget(InPropertyWidget) , PropertyAnchor(FFloatingPropertiesClassPropertyAnchor()) , PropertyPosition(FFloatingPropertiesClassPropertyPosition::DefaultStackPosition) , CachedPosition(FVector2f::ZeroVector) , bValidPosition(false)
45 Пустое тело функции.
```

<a id="sym-244473"></a>

## FFloatingPropertiesPropertyNode::SetChild

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 48 · function

```
void FFloatingPropertiesPropertyNode::SetChild(TSharedRef<FFloatingPropertiesPropertyNode> InChild)
```

AST · строки 48–77

```
50 Если (InChild->MyIndex == MyIndex || InChild->ParentNodeIndex == MyIndex || InChild->ChildNodeIndex == MyIndex || InChild->MyIndex == ParentNodeIndex || InChild->MyIndex == ChildNodeIndex)
56   Завершает вызов без значения
59 Если (TSharedPtr<FFloatingPropertiesPropertyNode> Child = GetChild())
61   Если (Child->MyIndex == InChild->MyIndex)
63     Завершает вызов без значения
66   Вызывает RemoveChild()
69 Вызывает InChild->RemoveParent()
71 Записывает в ChildNodeIndex значение InChild->MyIndex
72 Записывает в PropertyAnchor.ChildProperty значение InChild->PropertyWidget->GetClassProperty()
74 Записывает в InChild->ParentNodeIndex значение MyIndex
75 Записывает в InChild->PropertyAnchor.ParentProperty значение PropertyWidget->GetClassProperty()
76 Вызывает InChild->UpdateStackPositions(/* bInInvalidate */ true)
```

<a id="sym-244474"></a>

## FFloatingPropertiesPropertyNode::SetParent

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 79 · function

```
void FFloatingPropertiesPropertyNode::SetParent(TSharedPtr<FFloatingPropertiesPropertyNode> InParentNode)
```

AST · строки 79–82

```
81 Вызывает InParentNode->SetChild(SharedThis(this))
```

<a id="sym-244475"></a>

## FFloatingPropertiesPropertyNode::RemoveChild

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 84 · function

```
TSharedPtr<FFloatingPropertiesPropertyNode> FFloatingPropertiesPropertyNode::RemoveChild()
```

AST · строки 84–108

```
86 Объявляет — TSharedPtr<FFloatingPropertiesPropertyNode> Child = GetChild();
88 Если (!Child.IsValid())
90   Возвращает nullptr
93 Записывает в ChildNodeIndex значение INDEX_NONE
94 Вызывает PropertyAnchor.ChildProperty.Reset()
96 Записывает в Child->ParentNodeIndex значение INDEX_NONE
97 Вызывает Child->PropertyAnchor.ParentProperty.Reset()
99 Записывает в Child->PropertyPosition значение CalculatePropertyPosition( LinkedList->GetDraggableArea(), Child->GetPropertyWidget()->GetAbsolutePropertySize(), Child->GetCachedPosition() )
105 Вызывает Child->UpdateStackPositions(/* bInInvalidate */ true)
107 Возвращает Child
```

<a id="sym-244476"></a>

## FFloatingPropertiesPropertyNode::RemoveParent

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 110 · function

```
TSharedPtr<FFloatingPropertiesPropertyNode> FFloatingPropertiesPropertyNode::RemoveParent()
```

AST · строки 110–119

```
112 Если (TSharedPtr<FFloatingPropertiesPropertyNode> Parent = GetParent())
114   Вызывает Parent->RemoveChild()
115   Возвращает Parent
118 Возвращает nullptr
```

<a id="sym-244477"></a>

## FFloatingPropertiesPropertyNode::InsertAfter

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 121 · function

```
void FFloatingPropertiesPropertyNode::InsertAfter(TSharedRef<FFloatingPropertiesPropertyNode> InMiddle)
```

AST · строки 121–134

```
123 Вызывает RemoveFromStack()
125 Объявляет — TSharedPtr<FFloatingPropertiesPropertyNode> OldChild = InMiddle->RemoveChild();
127 Вызывает InMiddle->SetChild(SharedThis(this))
129 Если (OldChild.IsValid())
131   Объявляет — TSharedRef<FFloatingPropertiesPropertyNode> Leaf = GetStackLeafMostNode();
132   Вызывает Leaf->SetChild(OldChild.ToSharedRef())
```

<a id="sym-244478"></a>

## FFloatingPropertiesPropertyNode::RemoveFromStack

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 136 · function

```
void FFloatingPropertiesPropertyNode::RemoveFromStack()
```

AST · строки 136–145

```
138 Объявляет — TSharedPtr<FFloatingPropertiesPropertyNode> Child = RemoveChild();
139 Объявляет — TSharedPtr<FFloatingPropertiesPropertyNode> Parent = RemoveParent();
141 Если (Parent.IsValid() && Child.IsValid())
143   Вызывает Parent->SetChild(Child.ToSharedRef())
```

<a id="sym-244479"></a>

## FFloatingPropertiesPropertyNode::HasParent

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 147 · function

```
bool FFloatingPropertiesPropertyNode::HasParent() const
```

AST · строки 147–150

```
149 Возвращает ParentNodeIndex != MyIndex && LinkedList->GetNodes().IsValidIndex(ParentNodeIndex)
```

<a id="sym-244480"></a>

## FFloatingPropertiesPropertyNode::HasParent

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 152 · function

```
bool FFloatingPropertiesPropertyNode::HasParent(TSharedRef<FFloatingPropertiesPropertyNode> InParent) const
```

AST · строки 152–167

```
154 Объявляет — TSharedPtr<const FFloatingPropertiesPropertyNode> LoopNode = SharedThis(this);
156 Цикл с условием — while (LoopNode.IsValid())
158   Если (LoopNode == InParent)
160     Возвращает true
163   Записывает в LoopNode значение LoopNode->GetParent()
166 Возвращает false
```

<a id="sym-244481"></a>

## FFloatingPropertiesPropertyNode::GetParent

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 169 · function

```
TSharedPtr<FFloatingPropertiesPropertyNode> FFloatingPropertiesPropertyNode::GetParent() const
```

AST · строки 169–184

```
172 Если (ParentNodeIndex == MyIndex)
174   Вызывает UE_LOGF(LogFloatingProperties, Warning, "Invalid parent relationship detected in GetParent.")
175   Возвращает nullptr
178 Если (LinkedList->GetNodes().IsValidIndex(ParentNodeIndex))
180   Возвращает LinkedList->GetNodes()[ParentNodeIndex]
183 Возвращает nullptr
```

<a id="sym-244482"></a>

## FFloatingPropertiesPropertyNode::HasChild

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 186 · function

```
bool FFloatingPropertiesPropertyNode::HasChild() const
```

AST · строки 186–189

```
188 Возвращает ChildNodeIndex != MyIndex && LinkedList->GetNodes().IsValidIndex(ChildNodeIndex)
```

<a id="sym-244483"></a>

## FFloatingPropertiesPropertyNode::HasChild

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 191 · function

```
bool FFloatingPropertiesPropertyNode::HasChild(TSharedRef<FFloatingPropertiesPropertyNode> InChild) const
```

AST · строки 191–194

```
193 Возвращает InChild->HasParent(SharedThis(const_cast<FFloatingPropertiesPropertyNode*>(this)))
```

<a id="sym-244484"></a>

## FFloatingPropertiesPropertyNode::GetChild

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 196 · function

```
TSharedPtr<FFloatingPropertiesPropertyNode> FFloatingPropertiesPropertyNode::GetChild() const
```

AST · строки 196–211

```
199 Если (ChildNodeIndex == MyIndex)
201   Вызывает UE_LOGF(LogFloatingProperties, Warning, "Invalid parent relationship detected in GetChild.")
202   Возвращает nullptr
205 Если (LinkedList->GetNodes().IsValidIndex(ChildNodeIndex))
207   Возвращает LinkedList->GetNodes()[ChildNodeIndex]
210 Возвращает nullptr
```

<a id="sym-244485"></a>

## FFloatingPropertiesPropertyNode::HasSibling

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 213 · function

```
bool FFloatingPropertiesPropertyNode::HasSibling(TSharedRef<FFloatingPropertiesPropertyNode> InSibling) const
```

AST · строки 213–247

```
215 Объявляет — TSharedRef<FFloatingPropertiesPropertyNode> This = SharedThis(const_cast<FFloatingPropertiesPropertyNode*>(this));
217 Если (This == InSibling)
219   Возвращает true
222 Объявляет — TSharedPtr<FFloatingPropertiesPropertyNode> LoopNode = This;
224 Цикл с условием — while (TSharedPtr<FFloatingPropertiesPropertyNode> Parent = LoopNode->GetParent())
226   Записывает в LoopNode значение Parent.ToSharedRef()
228   Если (LoopNode == InSibling)
230     Возвращает true
234 Записывает в LoopNode значение This
236 Цикл с условием — while (TSharedPtr<FFloatingPropertiesPropertyNode> Child = LoopNode->GetChild())
238   Записывает в LoopNode значение Child.ToSharedRef()
240   Если (LoopNode == InSibling)
242     Возвращает true
246 Возвращает false
```

<a id="sym-244486"></a>

## FFloatingPropertiesPropertyNode::GetStackRootNode

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 249 · function

```
TSharedRef<FFloatingPropertiesPropertyNode> FFloatingPropertiesPropertyNode::GetStackRootNode() const
```

AST · строки 249–259

```
251 Объявляет — TSharedRef<FFloatingPropertiesPropertyNode> LoopNode = SharedThis(const_cast<FFloatingPropertiesPropertyNode*>(this));
253 Цикл с условием — while (TSharedPtr<FFloatingPropertiesPropertyNode> Parent = LoopNode->GetParent())
255   Записывает в LoopNode значение Parent.ToSharedRef()
258 Возвращает LoopNode
```

<a id="sym-244487"></a>

## FFloatingPropertiesPropertyNode::GetStackLeafMostNode

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 261 · function

```
TSharedRef<FFloatingPropertiesPropertyNode> FFloatingPropertiesPropertyNode::GetStackLeafMostNode() const
```

AST · строки 261–271

```
263 Объявляет — TSharedRef<FFloatingPropertiesPropertyNode> LoopNode = SharedThis(const_cast<FFloatingPropertiesPropertyNode*>(this));
265 Цикл с условием — while (TSharedPtr<FFloatingPropertiesPropertyNode> Child = LoopNode->GetChild())
267   Записывает в LoopNode значение Child.ToSharedRef()
270 Возвращает LoopNode
```

<a id="sym-244488"></a>

## FFloatingPropertiesPropertyNode::GetPropertyAnchor

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 273 · function

```
const FFloatingPropertiesClassPropertyAnchor & FFloatingPropertiesPropertyNode::GetPropertyAnchor() const
```

Границы Ctags · строки 273–276

```
275 Возвращает PropertyAnchor
```

<a id="sym-244489"></a>

## FFloatingPropertiesPropertyNode::GetPropertyPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 278 · function

```
const FFloatingPropertiesClassPropertyPosition & FFloatingPropertiesPropertyNode::GetPropertyPosition() const
```

Границы Ctags · строки 278–281

```
280 Возвращает PropertyPosition
```

<a id="sym-244490"></a>

## FFloatingPropertiesPropertyNode::CalculatePropertyPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 283 · function

```
FFloatingPropertiesClassPropertyPosition FFloatingPropertiesPropertyNode::CalculatePropertyPosition(const FVector2f & InDraggableArea,const FVector2f & InStackSize,const FVector2f & InPosition)
```

AST · строки 283–328

```
286 Объявляет — FFloatingPropertiesClassPropertyPosition OutPosition = FFloatingPropertiesClassPropertyPosition::DefaultStackPosition;
288 Объявляет — constexpr float OneThird = 1.f / 3.f;
289 Объявляет — constexpr float TwoThirds = 2.f / 3.f;
291 Объявляет — const FVector2f TopLeft = InDraggableArea * OneThird;
292 Объявляет — const FVector2f BottomRight = InDraggableArea * TwoThirds;
294 Если (InPosition.X < TopLeft.X)
296   Записывает в OutPosition.HorizontalAnchor значение EHorizontalAlignment::HAlign_Left
298 Иначе
298   Если (InPosition.X >= BottomRight.X)
300     Записывает в OutPosition.HorizontalAnchor значение EHorizontalAlignment::HAlign_Right
302   Иначе
304     Записывает в OutPosition.HorizontalAnchor значение EHorizontalAlignment::HAlign_Center
307 Если (InPosition.Y < TopLeft.Y)
309   Записывает в OutPosition.VerticalAnchor значение EVerticalAlignment::VAlign_Top
311 Иначе
311   Если (InPosition.Y >= BottomRight.Y)
313     Записывает в OutPosition.VerticalAnchor значение EVerticalAlignment::VAlign_Bottom
315   Иначе
317     Записывает в OutPosition.VerticalAnchor значение EVerticalAlignment::VAlign_Center
320 Объявляет — const FVector2f AnchorMultiplier = CalculateAnchorMultiplier(OutPosition);
321 Объявляет — const FVector2f AvailableDragArea = InDraggableArea - InStackSize;
322 Объявляет — const FVector2f AnchorOffset = InPosition - (AnchorMultiplier * AvailableDragArea);
324 Записывает в OutPosition.Offset.X значение FMath::RoundToInt(AnchorOffset.X)
325 Записывает в OutPosition.Offset.Y значение FMath::RoundToInt(AnchorOffset.Y)
327 Возвращает OutPosition
```

<a id="sym-244491"></a>

## FFloatingPropertiesPropertyNode::GetPropertyWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 330 · function

```
TSharedRef<SFloatingPropertiesPropertyWidget> FFloatingPropertiesPropertyNode::GetPropertyWidget() const
```

AST · строки 330–333

```
332 Возвращает PropertyWidget
```

<a id="sym-244492"></a>

## FFloatingPropertiesPropertyNode::UpdateStackPositions

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 335 · function

```
EFloatingPropertiesUpdateResult FFloatingPropertiesPropertyNode::UpdateStackPositions(bool bInInvalidate)
```

AST · строки 335–360

```
337 Объявляет — EFloatingPropertiesUpdateResult Result = EFloatingPropertiesUpdateResult::AlreadyUpToDate;
338 Объявляет — TSharedPtr<FFloatingPropertiesPropertyNode> LoopNode = SharedThis(this);
340 Объявляет — using namespace UE::FloatingProperties;
342 Цикл с условием — while (LoopNode.IsValid())
344   Если (bInInvalidate)
346     Записывает в LoopNode->bValidPosition значение false
349   Записывает в Result значение CombineUpdateResult(Result, LoopNode->UpdatePropertyNodePosition())
351   Если (Result == EFloatingPropertiesUpdateResult::Failed)
353     Возвращает EFloatingPropertiesUpdateResult::Failed
356   Записывает в LoopNode значение LoopNode->GetChild()
359 Возвращает Result
```

<a id="sym-244493"></a>

## FFloatingPropertiesPropertyNode::InvalidateCachedPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 362 · function

```
void FFloatingPropertiesPropertyNode::InvalidateCachedPosition()
```

Выполняет присваивание bValidPosition из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 362–365

```
364 Записывает в bValidPosition значение false
```

<a id="sym-244494"></a>

## FFloatingPropertiesPropertyNode::GetCachedPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 367 · function

```
const FVector2f & FFloatingPropertiesPropertyNode::GetCachedPosition() const
```

Границы Ctags · строки 367–370

```
369 Возвращает CachedPosition
```

<a id="sym-244495"></a>

## FFloatingPropertiesPropertyNode::SetPropertyPositionDirect

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 372 · function

```
void FFloatingPropertiesPropertyNode::SetPropertyPositionDirect(const FFloatingPropertiesClassPropertyPosition & InPropertyPosition)
```

Выполняет присваивание PropertyPosition из InPropertyPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–375

```
374 Записывает в PropertyPosition значение InPropertyPosition
```

<a id="sym-244496"></a>

## FFloatingPropertiesPropertyNode::SetCachedPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 377 · function

```
void FFloatingPropertiesPropertyNode::SetCachedPosition(const FVector2f & InPosition)
```

AST · строки 377–381

```
379 Записывает в CachedPosition значение InPosition
380 Записывает в bValidPosition значение true
```

<a id="sym-244497"></a>

## FFloatingPropertiesPropertyNode::SetPropertyPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 383 · function

```
void FFloatingPropertiesPropertyNode::SetPropertyPosition(const FVector2f & InDraggableArea,const FVector2f & InPosition)
```

AST · строки 383–388

```
385 Записывает в PropertyPosition значение CalculatePropertyPosition(InDraggableArea, GetStackSize(), InPosition)
387 Вызывает UpdateStackPositions(/* bInInvalidate */ true)
```

<a id="sym-244498"></a>

## FFloatingPropertiesPropertyNode::GetNodeStack

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 390 · function

```
TArray<TSharedRef<FFloatingPropertiesPropertyNode>> FFloatingPropertiesPropertyNode::GetNodeStack() const
```

AST · строки 390–404

```
392 Объявляет — TArray<TSharedRef<FFloatingPropertiesPropertyNode>> NodeStack;
393 Вызывает NodeStack.Reserve(LinkedList->GetNodes().Num())
395 Объявляет — TSharedPtr<FFloatingPropertiesPropertyNode> LoopNode = GetStackRootNode();
397 Цикл с условием — while (LoopNode.IsValid())
399   Вызывает NodeStack.Add(LoopNode.ToSharedRef())
400   Записывает в LoopNode значение LoopNode->GetChild()
403 Возвращает NodeStack
```

<a id="sym-244499"></a>

## FFloatingPropertiesPropertyNode::GetStackSize

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 406 · function

```
FVector2f FFloatingPropertiesPropertyNode::GetStackSize() const
```

AST · строки 406–418

```
408 Объявляет — FVector2f StackSize = FVector2f::ZeroVector;
410 Перебор — for (const TSharedRef<FFloatingPropertiesPropertyNode>& Node : GetNodeStack())
412   Объявляет — const FVector2f NodeWidgetSize = Node->GetPropertyWidget()->GetAbsolutePropertySize();
413   Записывает в StackSize.X значение FMath::Max(StackSize.X, NodeWidgetSize.X)
414   Обновляет StackSize.Y операцией += с NodeWidgetSize.Y
417 Возвращает StackSize
```

<a id="sym-244500"></a>

## FFloatingPropertiesPropertyNode::UpdatePropertyNodePosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 420 · function

```
EFloatingPropertiesUpdateResult FFloatingPropertiesPropertyNode::UpdatePropertyNodePosition()
```

AST · строки 420–502

```
422 Если (bValidPosition)
424   Возвращает EFloatingPropertiesUpdateResult::AlreadyUpToDate
427 Объявляет — const FVector2f DraggableArea = LinkedList->GetDraggableArea();
428 Объявляет — constexpr float MinAxisValue = UE_SMALL_NUMBER;
430 Если (DraggableArea.X < MinAxisValue || DraggableArea.Y < MinAxisValue)
432   Возвращает EFloatingPropertiesUpdateResult::Failed
435 Объявляет — UFloatingPropertiesSettings* FloatingPropertiesSettings = GetMutableDefault<UFloatingPropertiesSettings>();
436 Объявляет — const FFloatingPropertiesClassProperty ClassProperty = PropertyWidget->GetClassProperty();
439 Если (TSharedPtr<FFloatingPropertiesPropertyNode> ParentNode = GetParent())
441   Если (ParentNode->MyIndex != MyIndex)
443     Вызывает ParentNode->UpdatePropertyNodePosition()
446   Объявляет — const FVector2f& PreviousNodePosition = ParentNode->CachedPosition;
447   Объявляет — const FVector2f PreviousNodeSize = ParentNode->PropertyWidget->GetAbsolutePropertySize();
449   Вызывает SetCachedPosition({ PreviousNodePosition.X, PreviousNodePosition.Y + PreviousNodeSize.Y })
454   Если (GetStackRootNode()->GetPropertyPosition().OnDefaultStack())
456     Вызывает FloatingPropertiesSettings->PropertyAnchors.Remove(ClassProperty)
458   Иначе
460     Записывает в FloatingPropertiesSettings->PropertyAnchors.FindOrAdd(ClassProperty) значение PropertyAnchor
463   Вызывает FloatingPropertiesSettings->PropertyPositions.Remove(ClassProperty)
466 Иначе
468   Объявляет — const FVector2f StackSize = GetStackSize();
470   Если (FMath::IsNearlyZero(StackSize.X) || FMath::IsNearlyZero(StackSize.Y) || StackSize.X < 0 || StackSize.Y < 0)
473     Возвращает EFloatingPropertiesUpdateResult::Failed
476   Объявляет — const FVector2f AvailableDragArea = DraggableArea - StackSize;
477   Объявляет — const FVector2f AnchorMultiplier = CalculateAnchorMultiplier(PropertyPosition);
479   Объявляет — FVector2f Position = { (AvailableDragArea.X * AnchorMultiplier.X) + static_cast<float>(PropertyPosition.Offset.X), (AvailableDragArea.Y * AnchorMultiplier.Y) + static_cast<float>(PropertyPosition.Offset.Y) };
484   Записывает в Position.X значение FMath::Clamp(Position.X, 0.f, AvailableDragArea.X)
485   Записывает в Position.Y значение FMath::Clamp(Position.Y, 0.f, AvailableDragArea.Y)
487   Вызывает SetCachedPosition(Position)
489   Если (PropertyPosition.OnDefaultStack())
491     Вызывает FloatingPropertiesSettings->PropertyPositions.Remove(ClassProperty)
493   Иначе
495     Записывает в FloatingPropertiesSettings->PropertyPositions.FindOrAdd(ClassProperty) значение PropertyPosition
498   Вызывает FloatingPropertiesSettings->PropertyAnchors.Remove(ClassProperty)
501 Возвращает EFloatingPropertiesUpdateResult::Updated
```

<a id="sym-244501"></a>

## FFloatingPropertiesPropertyNode::CalculateAnchorMultiplier

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.cpp, строка 504 · function

```
FVector2f FFloatingPropertiesPropertyNode::CalculateAnchorMultiplier(const FFloatingPropertiesClassPropertyPosition & InPropertyPosition)
```

AST · строки 504–541

```
506 Объявляет — FVector2f AnchorMultiplier = FVector2f::ZeroVector;
508 Выбор ветви — switch (InPropertyPosition.HorizontalAnchor.GetValue())
510   Ветка EHorizontalAlignment::HAlign_Fill
511   Ветка EHorizontalAlignment::HAlign_Left
512     Записывает в AnchorMultiplier.X значение 0.0f
513     Выходит из ближайшего цикла или switch — break;
515   Ветка EHorizontalAlignment::HAlign_Center
516     Записывает в AnchorMultiplier.X значение 0.5f
517     Выходит из ближайшего цикла или switch — break;
519   Ветка EHorizontalAlignment::HAlign_Right
520     Записывает в AnchorMultiplier.X значение 1.0f
521     Выходит из ближайшего цикла или switch — break;
524 Выбор ветви — switch (InPropertyPosition.VerticalAnchor.GetValue())
526   Ветка EVerticalAlignment::VAlign_Fill
527   Ветка EVerticalAlignment::VAlign_Top
528     Записывает в AnchorMultiplier.Y значение 0.0f
529     Выходит из ближайшего цикла или switch — break;
531   Ветка EVerticalAlignment::VAlign_Center
532     Записывает в AnchorMultiplier.Y значение 0.5f
533     Выходит из ближайшего цикла или switch — break;
535   Ветка EVerticalAlignment::VAlign_Bottom
536     Записывает в AnchorMultiplier.Y значение 1.0f
537     Выходит из ближайшего цикла или switch — break;
540 Возвращает AnchorMultiplier
```

<a id="sym-244502"></a>

## UE::FloatingProperties::CombineUpdateResult

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 21 · prototype

```
EFloatingPropertiesUpdateResult UE::FloatingProperties::CombineUpdateResult(EFloatingPropertiesUpdateResult InCurrentResult,EFloatingPropertiesUpdateResult InNewResult)
```

[Разбор связанной реализации](symbols-0245.md#sym-244471)

<a id="sym-244503"></a>

## FFloatingPropertiesPropertyNode::FFloatingPropertiesPropertyNode

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 27 · prototype

```
FFloatingPropertiesPropertyNode::FFloatingPropertiesPropertyNode(FloatingPropertiesPropertyNodeContainer * InLinkedList,TSharedRef<SFloatingPropertiesPropertyWidget> InPropertyWidget,int32 InIndex)
```

[Разбор связанной реализации](symbols-0245.md#sym-244472)

<a id="sym-244504"></a>

## FFloatingPropertiesPropertyNode::operator ==

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 30 · function

```
bool FFloatingPropertiesPropertyNode::operator ==(const FFloatingPropertiesPropertyNode & InOther) const
```

Результат определяет оператор == для левого операнда MyIndex и правого операнда InOther.MyIndex.

AST · строки 30–33

```
32 Возвращает MyIndex == InOther.MyIndex
```

<a id="sym-244505"></a>

## FFloatingPropertiesPropertyNode::HasParent

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 35 · prototype

```
bool FFloatingPropertiesPropertyNode::HasParent() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244479)

<a id="sym-244506"></a>

## FFloatingPropertiesPropertyNode::HasParent

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 37 · prototype

```
bool FFloatingPropertiesPropertyNode::HasParent(TSharedRef<FFloatingPropertiesPropertyNode> InParent) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244480)

<a id="sym-244507"></a>

## FFloatingPropertiesPropertyNode::GetParent

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 39 · prototype

```
TSharedPtr<FFloatingPropertiesPropertyNode> FFloatingPropertiesPropertyNode::GetParent() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244481)

<a id="sym-244508"></a>

## FFloatingPropertiesPropertyNode::HasChild

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 41 · prototype

```
bool FFloatingPropertiesPropertyNode::HasChild() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244482)

<a id="sym-244509"></a>

## FFloatingPropertiesPropertyNode::HasChild

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 43 · prototype

```
bool FFloatingPropertiesPropertyNode::HasChild(TSharedRef<FFloatingPropertiesPropertyNode> InChild) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244483)

<a id="sym-244510"></a>

## FFloatingPropertiesPropertyNode::GetChild

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 45 · prototype

```
TSharedPtr<FFloatingPropertiesPropertyNode> FFloatingPropertiesPropertyNode::GetChild() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244484)

<a id="sym-244511"></a>

## FFloatingPropertiesPropertyNode::HasSibling

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 47 · prototype

```
bool FFloatingPropertiesPropertyNode::HasSibling(TSharedRef<FFloatingPropertiesPropertyNode> InSibling) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244485)

<a id="sym-244512"></a>

## FFloatingPropertiesPropertyNode::SetParent

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 50 · prototype

```
void FFloatingPropertiesPropertyNode::SetParent(TSharedPtr<FFloatingPropertiesPropertyNode> InParent)
```

[Разбор связанной реализации](symbols-0245.md#sym-244474)

Комментарий исходника

```
Add a parent relationship.
```

<a id="sym-244513"></a>

## FFloatingPropertiesPropertyNode::SetChild

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 53 · prototype

```
void FFloatingPropertiesPropertyNode::SetChild(TSharedRef<FFloatingPropertiesPropertyNode> InChild)
```

[Разбор связанной реализации](symbols-0245.md#sym-244473)

Комментарий исходника

```
Add child  relationship.
```

<a id="sym-244514"></a>

## FFloatingPropertiesPropertyNode::InsertAfter

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 56 · prototype

```
void FFloatingPropertiesPropertyNode::InsertAfter(TSharedRef<FFloatingPropertiesPropertyNode> InMiddle)
```

[Разбор связанной реализации](symbols-0245.md#sym-244477)

Комментарий исходника

```
Insert between this parent and its child.
```

<a id="sym-244515"></a>

## FFloatingPropertiesPropertyNode::RemoveParent

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 59 · prototype

```
TSharedPtr<FFloatingPropertiesPropertyNode> FFloatingPropertiesPropertyNode::RemoveParent()
```

[Разбор связанной реализации](symbols-0245.md#sym-244476)

Комментарий исходника

```
Remove parent and return it.
```

<a id="sym-244516"></a>

## FFloatingPropertiesPropertyNode::RemoveChild

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 62 · prototype

```
TSharedPtr<FFloatingPropertiesPropertyNode> FFloatingPropertiesPropertyNode::RemoveChild()
```

[Разбор связанной реализации](symbols-0245.md#sym-244475)

Комментарий исходника

```
Remove child and return it.
```

<a id="sym-244517"></a>

## FFloatingPropertiesPropertyNode::RemoveFromStack

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 64 · prototype

```
void FFloatingPropertiesPropertyNode::RemoveFromStack()
```

[Разбор связанной реализации](symbols-0245.md#sym-244478)

<a id="sym-244518"></a>

## FFloatingPropertiesPropertyNode::GetStackRootNode

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 66 · prototype

```
TSharedRef<FFloatingPropertiesPropertyNode> FFloatingPropertiesPropertyNode::GetStackRootNode() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244486)

<a id="sym-244519"></a>

## FFloatingPropertiesPropertyNode::GetStackLeafMostNode

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 68 · prototype

```
TSharedRef<FFloatingPropertiesPropertyNode> FFloatingPropertiesPropertyNode::GetStackLeafMostNode() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244487)

<a id="sym-244520"></a>

## FFloatingPropertiesPropertyNode::GetPropertyAnchor

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 70 · prototype

```
const FFloatingPropertiesClassPropertyAnchor & FFloatingPropertiesPropertyNode::GetPropertyAnchor() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244488)

<a id="sym-244521"></a>

## FFloatingPropertiesPropertyNode::GetPropertyPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 72 · prototype

```
const FFloatingPropertiesClassPropertyPosition & FFloatingPropertiesPropertyNode::GetPropertyPosition() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244489)

<a id="sym-244522"></a>

## FFloatingPropertiesPropertyNode::GetPropertyWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 74 · prototype

```
TSharedRef<SFloatingPropertiesPropertyWidget> FFloatingPropertiesPropertyNode::GetPropertyWidget() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244491)

<a id="sym-244523"></a>

## FFloatingPropertiesPropertyNode::UpdatePropertyNodePosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 77 · prototype

```
EFloatingPropertiesUpdateResult FFloatingPropertiesPropertyNode::UpdatePropertyNodePosition()
```

[Разбор связанной реализации](symbols-0245.md#sym-244500)

Комментарий исходника

```
Returns true if the node was able to update its position or if it already had a valid one.
```

<a id="sym-244524"></a>

## FFloatingPropertiesPropertyNode::UpdateStackPositions

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 80 · prototype

```
EFloatingPropertiesUpdateResult FFloatingPropertiesPropertyNode::UpdateStackPositions(bool bInInvalidate)
```

[Разбор связанной реализации](symbols-0245.md#sym-244492)

Комментарий исходника

```
Returns true if all nodes in the stack were able to update their positions.
```

<a id="sym-244525"></a>

## FFloatingPropertiesPropertyNode::InvalidateCachedPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 82 · prototype

```
void FFloatingPropertiesPropertyNode::InvalidateCachedPosition()
```

[Разбор связанной реализации](symbols-0245.md#sym-244493)

<a id="sym-244526"></a>

## FFloatingPropertiesPropertyNode::GetCachedPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 84 · prototype

```
const FVector2f & FFloatingPropertiesPropertyNode::GetCachedPosition() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244494)

<a id="sym-244527"></a>

## FFloatingPropertiesPropertyNode::SetPropertyPositionDirect

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 86 · prototype

```
void FFloatingPropertiesPropertyNode::SetPropertyPositionDirect(const FFloatingPropertiesClassPropertyPosition & InPropertyPosition)
```

[Разбор связанной реализации](symbols-0245.md#sym-244495)

<a id="sym-244528"></a>

## FFloatingPropertiesPropertyNode::SetPropertyPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 88 · prototype

```
void FFloatingPropertiesPropertyNode::SetPropertyPosition(const FVector2f & InDraggableArea,const FVector2f & InPosition)
```

[Разбор связанной реализации](symbols-0245.md#sym-244497)

<a id="sym-244529"></a>

## FFloatingPropertiesPropertyNode::GetNodeStack

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 90 · prototype

```
TArray<TSharedRef<FFloatingPropertiesPropertyNode>> FFloatingPropertiesPropertyNode::GetNodeStack() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244498)

<a id="sym-244530"></a>

## FFloatingPropertiesPropertyNode::GetStackSize

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 92 · prototype

```
FVector2f FFloatingPropertiesPropertyNode::GetStackSize() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244499)

<a id="sym-244531"></a>

## FFloatingPropertiesPropertyNode::CalculateAnchorMultiplier

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 95 · prototype

```
FVector2f FFloatingPropertiesPropertyNode::CalculateAnchorMultiplier(const FFloatingPropertiesClassPropertyPosition & InPropertyPosition)
```

[Разбор связанной реализации](symbols-0245.md#sym-244501)

<a id="sym-244532"></a>

## FFloatingPropertiesPropertyNode::CalculatePropertyPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 97 · prototype

```
FFloatingPropertiesClassPropertyPosition FFloatingPropertiesPropertyNode::CalculatePropertyPosition(const FVector2f & InDraggableArea,const FVector2f & InStackSize,const FVector2f & InPosition)
```

[Разбор связанной реализации](symbols-0245.md#sym-244490)

<a id="sym-244533"></a>

## FFloatingPropertiesPropertyNode::SetCachedPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNode.h, строка 118 · prototype

```
void FFloatingPropertiesPropertyNode::SetCachedPosition(const FVector2f & InPosition)
```

[Разбор связанной реализации](symbols-0245.md#sym-244496)

<a id="sym-244534"></a>

## FloatingPropertiesPropertyNodeContainer::FloatingPropertiesPropertyNodeContainer

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.cpp, строка 9 · function

```
FloatingPropertiesPropertyNodeContainer::FloatingPropertiesPropertyNodeContainer(TSharedRef<SFloatingPropertiesViewportWidget> InViewportWidget)
```

Выполняет присваивание ContainerWeak из InViewportWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–12

```
11 Записывает в ContainerWeak значение InViewportWidget
```

<a id="sym-244535"></a>

## FloatingPropertiesPropertyNodeContainer::GetDraggableArea

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.cpp, строка 14 · function

```
FVector2f FloatingPropertiesPropertyNodeContainer::GetDraggableArea() const
```

AST · строки 14–22

```
16 Если (TSharedPtr<SFloatingPropertiesViewportWidget> ContainerWidget = ContainerWeak.Pin())
18   Возвращает ContainerWidget->GetDraggableArea()
21 Возвращает FVector2f::ZeroVector
```

<a id="sym-244536"></a>

## FloatingPropertiesPropertyNodeContainer::FindNodeForWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.cpp, строка 24 · function

```
TSharedPtr<FFloatingPropertiesPropertyNode> FloatingPropertiesPropertyNodeContainer::FindNodeForWidget(TSharedRef<SFloatingPropertiesPropertyWidget> InWidget) const
```

AST · строки 24–35

```
27 Объявляет — const int32* NodeIndexPtr = WidgetToNode.Find(InWidget);
29 Если (NodeIndexPtr)
31   Возвращает PropertyNodes[*NodeIndexPtr]
34 Возвращает nullptr
```

<a id="sym-244537"></a>

## FloatingPropertiesPropertyNodeContainer::AddWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.cpp, строка 37 · function

```
TSharedRef<FFloatingPropertiesPropertyNode> FloatingPropertiesPropertyNodeContainer::AddWidget(TSharedRef<SFloatingPropertiesPropertyWidget> InWidget)
```

AST · строки 37–47

```
39 Объявляет — const int32 PropertyIndex = PropertyNodes.Num();
41 Объявляет — TSharedRef<FFloatingPropertiesPropertyNode> Node = MakeShared<FFloatingPropertiesPropertyNode>(this, InWidget, PropertyIndex);
43 Вызывает PropertyNodes.Add(Node)
44 Вызывает WidgetToNode.Add(InWidget, PropertyIndex)
46 Возвращает Node
```

<a id="sym-244538"></a>

## FloatingPropertiesPropertyNodeContainer::Reserve

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.cpp, строка 49 · function

```
void FloatingPropertiesPropertyNodeContainer::Reserve(int32 InAmount)
```

AST · строки 49–53

```
51 Вызывает WidgetToNode.Reserve(InAmount)
52 Вызывает PropertyNodes.Reserve(InAmount)
```

<a id="sym-244539"></a>

## FloatingPropertiesPropertyNodeContainer::Empty

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.cpp, строка 55 · function

```
void FloatingPropertiesPropertyNodeContainer::Empty()
```

AST · строки 55–59

```
57 Вызывает WidgetToNode.Empty()
58 Вызывает PropertyNodes.Empty()
```

<a id="sym-244540"></a>

## FloatingPropertiesPropertyNodeContainer::InvalidateAllPositions

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.cpp, строка 61 · function

```
void FloatingPropertiesPropertyNodeContainer::InvalidateAllPositions() const
```

AST · строки 61–67

```
63 Перебор — for (const TSharedRef<FFloatingPropertiesPropertyNode>& Node : PropertyNodes)
65   Вызывает Node->InvalidateCachedPosition()
```

<a id="sym-244541"></a>

## FloatingPropertiesPropertyNodeContainer::EnsureCachedPositions

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.cpp, строка 69 · function

```
EFloatingPropertiesUpdateResult FloatingPropertiesPropertyNodeContainer::EnsureCachedPositions() const
```

AST · строки 69–81

```
71 Объявляет — using namespace UE::FloatingProperties;
73 Объявляет — EFloatingPropertiesUpdateResult Result = EFloatingPropertiesUpdateResult::AlreadyUpToDate;
75 Перебор — for (const TSharedRef<FFloatingPropertiesPropertyNode>& Node : PropertyNodes)
77   Записывает в Result значение CombineUpdateResult(Result, Node->UpdatePropertyNodePosition())
80 Возвращает Result
```

<a id="sym-244542"></a>

## FloatingPropertiesPropertyNodeContainer::FloatingPropertiesPropertyNodeContainer

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.h, строка 20 · prototype

```
FloatingPropertiesPropertyNodeContainer::FloatingPropertiesPropertyNodeContainer(TSharedRef<SFloatingPropertiesViewportWidget> InViewportWidget)
```

[Разбор связанной реализации](symbols-0245.md#sym-244534)

<a id="sym-244543"></a>

## FloatingPropertiesPropertyNodeContainer::GetNodes

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.h, строка 22 · function

```
TConstArrayView<TSharedRef<FFloatingPropertiesPropertyNode>> FloatingPropertiesPropertyNodeContainer::GetNodes() const
```

AST · строки 22–22

```
22 Возвращает PropertyNodes
```

<a id="sym-244544"></a>

## FloatingPropertiesPropertyNodeContainer::Reserve

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.h, строка 24 · prototype

```
void FloatingPropertiesPropertyNodeContainer::Reserve(int32 InAmount)
```

[Разбор связанной реализации](symbols-0245.md#sym-244538)

<a id="sym-244545"></a>

## FloatingPropertiesPropertyNodeContainer::AddWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.h, строка 26 · prototype

```
TSharedRef<FFloatingPropertiesPropertyNode> FloatingPropertiesPropertyNodeContainer::AddWidget(TSharedRef<SFloatingPropertiesPropertyWidget> InWidget)
```

[Разбор связанной реализации](symbols-0245.md#sym-244537)

<a id="sym-244546"></a>

## FloatingPropertiesPropertyNodeContainer::FindNodeForWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.h, строка 28 · prototype

```
TSharedPtr<FFloatingPropertiesPropertyNode> FloatingPropertiesPropertyNodeContainer::FindNodeForWidget(TSharedRef<SFloatingPropertiesPropertyWidget> InWidget) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244536)

<a id="sym-244547"></a>

## FloatingPropertiesPropertyNodeContainer::Empty

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.h, строка 30 · prototype

```
void FloatingPropertiesPropertyNodeContainer::Empty()
```

[Разбор связанной реализации](symbols-0245.md#sym-244539)

<a id="sym-244548"></a>

## FloatingPropertiesPropertyNodeContainer::InvalidateAllPositions

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.h, строка 32 · prototype

```
void FloatingPropertiesPropertyNodeContainer::InvalidateAllPositions() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244540)

<a id="sym-244549"></a>

## FloatingPropertiesPropertyNodeContainer::EnsureCachedPositions

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.h, строка 34 · prototype

```
EFloatingPropertiesUpdateResult FloatingPropertiesPropertyNodeContainer::EnsureCachedPositions() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244541)

<a id="sym-244550"></a>

## FloatingPropertiesPropertyNodeContainer::GetDraggableArea

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesPropertyNodeContainer.h, строка 36 · prototype

```
FVector2f FloatingPropertiesPropertyNodeContainer::GetDraggableArea() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244535)

<a id="sym-244551"></a>

## FFloatingPropertiesSnapMetrics::Make

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesSnapMetrics.cpp, строка 7 · function

```
FFloatingPropertiesSnapMetrics FFloatingPropertiesSnapMetrics::Make(TSharedRef<FFloatingPropertiesPropertyNode> InNode,const FVector2f & InSnapPosition,EFloatingPropertiesSnapType InAttachType)
```

AST · строки 7–20

```
10 Объявляет — FFloatingPropertiesSnapMetrics Metrics = { InNode, GetSnapPosition(InNode, InAttachType), 0.f, InAttachType };
17 Записывает в Metrics.DistanceSq значение (Metrics.Position - InSnapPosition).SizeSquared()
19 Возвращает Metrics
```

<a id="sym-244552"></a>

## FFloatingPropertiesSnapMetrics::GetSnapPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesSnapMetrics.cpp, строка 22 · function

```
FVector2f FFloatingPropertiesSnapMetrics::GetSnapPosition(TSharedRef<FFloatingPropertiesPropertyNode> InNode,EFloatingPropertiesSnapType InAttachType)
```

AST · строки 22–32

```
24 Объявляет — FVector2f Position = InNode->GetPropertyWidget()->GetTickSpaceGeometry().GetAbsolutePosition();
26 Если (InAttachType == EFloatingPropertiesSnapType::AttachAsParent)
28   Обновляет Position.Y операцией += с InNode->GetPropertyWidget()->GetAbsolutePropertySize().Y
31 Возвращает Position
```

<a id="sym-244553"></a>

## FFloatingPropertiesSnapMetrics::SnapToDraggableArea

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesSnapMetrics.cpp, строка 34 · function

```
void FFloatingPropertiesSnapMetrics::SnapToDraggableArea(const FVector2f & InDraggableArea,FVector2f & InOutPosition)
```

AST · строки 34–53

```
36 Если (InOutPosition.X <= FFloatingPropertiesSnapMetrics::SnapDistance)
38   Записывает в InOutPosition.X значение 0.f
40 Иначе
40   Если (InOutPosition.X >= (InDraggableArea.X - FFloatingPropertiesSnapMetrics::SnapDistance))
42     Записывает в InOutPosition.X значение InDraggableArea.X
45 Если (InOutPosition.Y <= FFloatingPropertiesSnapMetrics::SnapDistance)
47   Записывает в InOutPosition.Y значение 0.f
49 Иначе
49   Если (InOutPosition.Y >= (InDraggableArea.Y - FFloatingPropertiesSnapMetrics::SnapDistance))
51     Записывает в InOutPosition.Y значение InDraggableArea.Y
```

<a id="sym-244554"></a>

## FFloatingPropertiesSnapMetrics::Make

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesSnapMetrics.h, строка 24 · prototype

```
FFloatingPropertiesSnapMetrics FFloatingPropertiesSnapMetrics::Make(TSharedRef<FFloatingPropertiesPropertyNode> InNode,const FVector2f & InSnapPosition,EFloatingPropertiesSnapType InAttachType)
```

[Разбор связанной реализации](symbols-0245.md#sym-244551)

<a id="sym-244555"></a>

## FFloatingPropertiesSnapMetrics::GetSnapPosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesSnapMetrics.h, строка 27 · prototype

```
FVector2f FFloatingPropertiesSnapMetrics::GetSnapPosition(TSharedRef<FFloatingPropertiesPropertyNode> InNode,EFloatingPropertiesSnapType InAttachType)
```

[Разбор связанной реализации](symbols-0245.md#sym-244552)

<a id="sym-244556"></a>

## FFloatingPropertiesSnapMetrics::SnapToDraggableArea

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesSnapMetrics.h, строка 29 · prototype

```
void FFloatingPropertiesSnapMetrics::SnapToDraggableArea(const FVector2f & InDraggableArea,FVector2f & InOutPosition)
```

[Разбор связанной реализации](symbols-0245.md#sym-244553)

<a id="sym-244557"></a>

## UE::FloatingFavorite::Private::IsValidPropertyType

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 34 · function

```
bool UE::FloatingFavorite::Private::IsValidPropertyType(const FProperty & InProperty)
```

AST · строки 34–52

```
36 Объявляет — FFieldClass* PropertyClass = InProperty.GetClass();
38 Цикл с условием — while (true)
40   Если (AllowedClasses.Contains(PropertyClass))
42     Возвращает true
45   Записывает в PropertyClass значение PropertyClass->GetSuperClass()
47   Если (!PropertyClass || PropertyClass == FProperty::StaticClass())
49     Возвращает false
```

<a id="sym-244558"></a>

## UE::FloatingFavorite::Private::IsFullPropertyStruct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 54 · function

```
bool UE::FloatingFavorite::Private::IsFullPropertyStruct(const FStructProperty & InProperty)
```

AST · строки 54–60

```
56 Объявляет — const FFloatingPropertiesModule::FCreateStructPropertyValueWidgetDelegate* Delegate = FFloatingPropertiesModule::Get().GetStructPropertyValueWidgetDelegate(InProperty.Struct);
59 Возвращает (Delegate && Delegate->IsBound())
```

<a id="sym-244559"></a>

## FFloatingPropertiesWidgetController::FFloatingPropertiesWidgetController

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 63 · function

```
FFloatingPropertiesWidgetController::FFloatingPropertiesWidgetController(TSharedRef<IFloatingPropertiesDataProvider> InDataProvider)
```

AST · строки 63–66

```
64 Инициализирует — : DataProvider(InDataProvider)
65 Пустое тело функции.
```

<a id="sym-244560"></a>

## FFloatingPropertiesWidgetController::~FFloatingPropertiesWidgetController

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 68 · function

```
FFloatingPropertiesWidgetController::~FFloatingPropertiesWidgetController()
```

AST · строки 68–72

```
70 Вызывает UnregisterSelectionChanged()
71 Вызывает RemoveWidgets()
```

<a id="sym-244561"></a>

## FFloatingPropertiesWidgetController::Init

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 74 · function

```
void FFloatingPropertiesWidgetController::Init()
```

AST · строки 74–78

```
76 Вызывает RegisterSelectionChanged()
77 Вызывает OnViewportChange()
```

<a id="sym-244562"></a>

## FFloatingPropertiesWidgetController::OnViewportChange

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 80 · function

```
void FFloatingPropertiesWidgetController::OnViewportChange()
```

AST · строки 80–108

```
82 Объявляет — const TArray<TSharedRef<IFloatingPropertiesWidgetContainer>>& Containers = DataProvider->GetWidgetContainers();
84 Объявляет — bool bCreatedWidget = false;
86 Перебор — for (const TSharedRef<IFloatingPropertiesWidgetContainer>& Container : Containers)
88   Если (Container->GetWidget().IsValid())
90     Переходит к следующей итерации — continue;
93   Вызывает Container->SetWidget(CreateWidget(FIsVisibleDelegate::CreateSPLambda(this, [this, Container]() { return DataProvider->IsWidgetVisibleInContainer(Container); })))
99   Записывает в bCreatedWidget значение true
102 Если (bCreatedWidget)
104   Вызывает SelectedActorWeak.Reset()
105   Вызывает SelectedComponentWeak.Reset()
106   Вызывает OnSelectionChange(nullptr)
```

<a id="sym-244563"></a>

## FFloatingPropertiesWidgetController::OnViewportChange::__anonb17261e00102

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 95 · function

```
FFloatingPropertiesWidgetController::OnViewportChange::__anonb17261e00102()
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [this, Container]
96 Возвращает DataProvider->IsWidgetVisibleInContainer(Container)
```

<a id="sym-244564"></a>

## FFloatingPropertiesWidgetController::RegisterSelectionChanged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 110 · function

```
void FFloatingPropertiesWidgetController::RegisterSelectionChanged()
```

AST · строки 110–127

```
112 Если (USelection* ActorSelection = DataProvider->GetActorSelection())
114   Если (UTypedElementSelectionSet* SelectionSet = ActorSelection->GetElementSelectionSet())
116     Вызывает SelectionSet->OnChanged().AddSP(this, &FFloatingPropertiesWidgetController::OnSelectionChange)
120 Если (USelection* ComponentSelection = DataProvider->GetComponentSelection())
122   Если (UTypedElementSelectionSet* SelectionSet = ComponentSelection->GetElementSelectionSet())
124     Вызывает SelectionSet->OnChanged().AddSP(this, &FFloatingPropertiesWidgetController::OnSelectionChange)
```

<a id="sym-244565"></a>

## FFloatingPropertiesWidgetController::UnregisterSelectionChanged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 129 · function

```
void FFloatingPropertiesWidgetController::UnregisterSelectionChanged()
```

AST · строки 129–149

```
131 Если (DataProvider.IsValid())
133   Если (USelection* ActorSelection = DataProvider->GetActorSelection())
135     Если (UTypedElementSelectionSet* SelectionSet = ActorSelection->GetElementSelectionSet())
137       Вызывает SelectionSet->OnChanged().RemoveAll(this)
141   Если (USelection* ComponentSelection = DataProvider->GetComponentSelection())
143     Если (UTypedElementSelectionSet* SelectionSet = ComponentSelection->GetElementSelectionSet())
145       Вызывает SelectionSet->OnChanged().RemoveAll(this)
```

<a id="sym-244566"></a>

## FFloatingPropertiesWidgetController::RemoveWidgets

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 151 · function

```
void FFloatingPropertiesWidgetController::RemoveWidgets()
```

AST · строки 151–157

```
153 Перебор — for (const TSharedRef<IFloatingPropertiesWidgetContainer>& Container : DataProvider->GetWidgetContainers())
155   Вызывает Container->RemoveWidget()
```

<a id="sym-244567"></a>

## FFloatingPropertiesWidgetController::OnSelectionChange

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 159 · function

```
void FFloatingPropertiesWidgetController::OnSelectionChange(const UTypedElementSelectionSet * InSelectionSet)
```

Передаёт управление OnSelectionChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает OnSelectionChange()
```

<a id="sym-244568"></a>

## FFloatingPropertiesWidgetController::OnSelectionChange

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 164 · function

```
void FFloatingPropertiesWidgetController::OnSelectionChange()
```

AST · строки 164–171

```
166 Вызывает OnSelectionChange( DataProvider->GetWorld(), DataProvider->GetActorSelection(), DataProvider->GetComponentSelection() )
```

<a id="sym-244569"></a>

## FFloatingPropertiesWidgetController::OnSelectionChange

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 173 · function

```
void FFloatingPropertiesWidgetController::OnSelectionChange(UWorld * InWorld,USelection * InActorSelection,USelection * InComponentSelection)
```

AST · строки 173–233

```
176 Если (!InWorld || !InActorSelection || !InComponentSelection)
178   Завершает вызов без значения
181 Объявляет — AActor* SelectedActor = nullptr;
182 Объявляет — UActorComponent* SelectedComponent = nullptr;
184 Объявляет — TArray<UActorComponent*> SelectedComponents;
185 Вызывает InComponentSelection->GetSelectedObjects(SelectedComponents)
187 Перебор — for (UActorComponent* Component : SelectedComponents)
189   Если (IsValid(Component) && Component->GetWorld() == InWorld)
191     Если (AActor* Owner = Component->GetOwner())
193       Если (Owner->GetRootComponent() != Component)
195         Записывает в SelectedComponent значение Component
196         Выходит из ближайшего цикла или switch — break;
202 Если (SelectedComponent == nullptr)
204   Объявляет — TArray<AActor*> SelectedActors;
205   Вызывает InActorSelection->GetSelectedObjects(SelectedActors)
207   Перебор — for (AActor* Actor : SelectedActors)
209     Если (IsValid(Actor) && Actor->GetWorld() == InWorld)
211       Записывает в SelectedActor значение Actor
212       Выходит из ближайшего цикла или switch — break;
217 Если (SelectedComponentWeak.Get() == SelectedComponent && SelectedActorWeak.Get() == SelectedActor)
219   Завершает вызов без значения
222 Записывает в SelectedActorWeak значение SelectedActor
223 Вызывает ActorProperties.Properties.Empty()
224 Вызывает ActorProperties.Generator.Reset()
225 Вызывает UpdatePropertiesForObject(SelectedActor, ActorProperties)
227 Записывает в SelectedComponentWeak значение SelectedComponent
228 Вызывает ComponentProperties.Properties.Empty()
229 Вызывает ComponentProperties.Generator.Reset()
230 Вызывает UpdatePropertiesForObject(SelectedComponent, ComponentProperties)
232 Вызывает RebuildWidgets(ActorProperties, ComponentProperties)
```

<a id="sym-244570"></a>

## FFloatingPropertiesWidgetController::UpdatePropertiesForObject

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 235 · function

```
void FFloatingPropertiesWidgetController::UpdatePropertiesForObject(UObject * InObject,FFloatingPropertiesPropertyList & OutPropertyList)
```

AST · строки 235–306

```
237 Вызывает OutPropertyList.Generator.Reset()
238 Вызывает OutPropertyList.Properties.Empty()
240 Если (!InObject)
242   Завершает вызов без значения
245 Объявляет — const bool bObjectIsActor = InObject->IsA<AActor>();
247 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
249 Объявляет — FPropertyRowGeneratorArgs Args;
250 Записывает в Args.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
251 Записывает в Args.bAllowEditingClassDefaultObjects значение false
252 Записывает в Args.bAllowMultipleTopLevelObjects значение false
253 Записывает в Args.bShouldShowHiddenProperties значение false
255 Объявляет — TSharedRef<IPropertyRowGenerator> PropertyRowGenerator = PropertyEditorModule.CreatePropertyRowGenerator(Args);
256 Вызывает PropertyRowGenerator->SetObjects({InObject})
258 Объявляет — const TArray<TSharedRef<IDetailTreeNode>>& RootNodes = PropertyRowGenerator->GetRootTreeNodes();
259 Объявляет — TArray<TSharedRef<IDetailTreeNode>> Stack(RootNodes);
261 Вызывает Algo::Reverse(Stack)
263 Вызывает Stack.Reserve(100)
265 Цикл с условием — while (!Stack.IsEmpty())
267   Объявляет — TSharedRef<IDetailTreeNode> Node = Stack.Pop(EAllowShrinking::No);
269   Если (Node->GetNodeType() == EDetailNodeType::Item)
271     Если (TSharedPtr<IPropertyHandle> PropertyHandle = Node->CreatePropertyHandle())
273       Объявляет — FProperty* Property = PropertyHandle->GetProperty();
275       Если (!Property)
277         Переходит к следующей итерации — continue;
280       Объявляет — using namespace UE::FloatingFavorite::Private;
282       Если (!IsValidPropertyType(*Property))
284         Переходит к следующей итерации — continue;
287       Если (PropertyHandle->IsFavorite())
289         Вызывает OutPropertyList.Properties.Add({PropertyHandle, Property, Node})
294   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
295   Вызывает Node->GetChildren(Children, true)
297   Вызывает Algo::Reverse(Children)
299   Вызывает Stack.Append(Children)
302 Если (!OutPropertyList.Properties.IsEmpty())
304   Записывает в OutPropertyList.Generator значение PropertyRowGenerator
```

<a id="sym-244571"></a>

## FFloatingPropertiesWidgetController::CreateWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 308 · function

```
TSharedRef<SFloatingPropertiesViewportWidget> FFloatingPropertiesWidgetController::CreateWidget(FIsVisibleDelegate InVisibilityCallback)
```

AST · строки 308–312

```
310 Возвращает SNew(SFloatingPropertiesViewportWidget) .IsVisible(InVisibilityCallback)
```

<a id="sym-244572"></a>

## FFloatingPropertiesWidgetController::RebuildWidgets

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Data/FloatingPropertiesWidgetController.cpp, строка 314 · function

```
void FFloatingPropertiesWidgetController::RebuildWidgets(const FFloatingPropertiesPropertyList & InActorProperties,const FFloatingPropertiesPropertyList & InComponentProperties)
```

AST · строки 314–329

```
317 Перебор — for (const TSharedRef<IFloatingPropertiesWidgetContainer>& Container : DataProvider->GetWidgetContainers())
319   Если (TSharedPtr<SFloatingPropertiesViewportWidget> Widget = Container->GetWidget())
321     Вызывает Widget->BuildWidget( SelectedActorWeak.Get(), InActorProperties, SelectedComponentWeak.Get(), InComponentProperties )
```

<a id="sym-244573"></a>

## FFloatingPropertiesCommands::FFloatingPropertiesCommands

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesCommands.cpp, строка 8 · function

```
FFloatingPropertiesCommands::FFloatingPropertiesCommands()
```

AST · строки 8–15

```
9 Инициализирует — : TCommands<FFloatingPropertiesCommands>(TEXT("FloatingProperties") , LOCTEXT("FloatingProperties", "FloatingProperties") , NAME_None , FAppStyle::GetAppStyleSetName() )
14 Пустое тело функции.
```

<a id="sym-244574"></a>

## FFloatingPropertiesCommands::RegisterCommands

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesCommands.cpp, строка 17 · function

```
void FFloatingPropertiesCommands::RegisterCommands()
```

AST · строки 17–24

```
19 Вызывает UI_COMMAND(ToggleEnabled , "Floating Properties" , "Toggle floating properties on and off." , EUserInterfaceActionType::ToggleButton , FInputChord())
```

<a id="sym-244575"></a>

## FFloatingPropertiesCommands::FFloatingPropertiesCommands

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesCommands.h, строка 10 · prototype

```
FFloatingPropertiesCommands::FFloatingPropertiesCommands()
```

[Разбор связанной реализации](symbols-0245.md#sym-244573)

<a id="sym-244576"></a>

## FFloatingPropertiesCommands::RegisterCommands

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesCommands.h, строка 13 · prototype

```
void FFloatingPropertiesCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0245.md#sym-244574)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-244577"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogFloatingProperties)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-244578"></a>

## FFloatingPropertiesModule::Get

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 16 · function

```
FFloatingPropertiesModule & FFloatingPropertiesModule::Get()
```

Границы Ctags · строки 16–19

```
18 Возвращает FModuleManager::GetModuleChecked<FFloatingPropertiesModule>("FloatingProperties")
```

<a id="sym-244579"></a>

## FFloatingPropertiesModule::StartupModule

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 21 · function

```
void FFloatingPropertiesModule::StartupModule()
```

AST · строки 21–33

```
23 Вызывает FFloatingPropertiesCommands::Register()
25 Вызывает UFloatingPropertiesSettings::OnChange.AddRaw(this, &FFloatingPropertiesModule::OnSettingsChanged)
27 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
28 Вызывает LevelEditorModule.OnLevelEditorCreated().AddRaw(this, &FFloatingPropertiesModule::OnLevelEditorCreated)
30 Вызывает AddDefaultStructPropertyValueWidgetDelegates()
32 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FFloatingPropertiesModule::OnEnginePreExit)
```

<a id="sym-244580"></a>

## FFloatingPropertiesModule::ShutdownModule

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 35 · function

```
void FFloatingPropertiesModule::ShutdownModule()
```

AST · строки 35–49

```
37 Вызывает FFloatingPropertiesCommands::Unregister()
39 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
41   Вызывает LevelEditorModule->OnLevelEditorCreated().RemoveAll(this)
44 Вызывает DestroyLevelEditorWidgetController()
46 Вызывает UFloatingPropertiesSettings::OnChange.RemoveAll(this)
48 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
```

<a id="sym-244581"></a>

## FFloatingPropertiesModule::RegiserStructPropertyValueWidgetDelegate

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 51 · function

```
void FFloatingPropertiesModule::RegiserStructPropertyValueWidgetDelegate(UScriptStruct * InStruct,FCreateStructPropertyValueWidgetDelegate InDelegate)
```

AST · строки 51–67

```
54 Если (!InStruct)
56   Завершает вызов без значения
59 Если (!InDelegate.IsBound())
61   Завершает вызов без значения
64 Объявляет — const FName StructName = InStruct->GetFName();
66 Вызывает PropertyValueWidgetDelegates.Add(StructName, InDelegate)
```

<a id="sym-244582"></a>

## FFloatingPropertiesModule::GetStructPropertyValueWidgetDelegate

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 69 · function

```
const FFloatingPropertiesModule::FCreateStructPropertyValueWidgetDelegate * FFloatingPropertiesModule::GetStructPropertyValueWidgetDelegate(UScriptStruct * InStruct) const
```

AST · строки 69–80

```
72 Если (!InStruct)
74   Возвращает nullptr
77 Объявляет — const FName StructName = InStruct->GetFName();
79 Возвращает PropertyValueWidgetDelegates.Find(StructName)
```

<a id="sym-244583"></a>

## FFloatingPropertiesModule::UnregiserStructPropertyValueWidgetDelegate

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 82 · function

```
void FFloatingPropertiesModule::UnregiserStructPropertyValueWidgetDelegate(UScriptStruct * InStruct)
```

AST · строки 82–92

```
84 Если (!InStruct)
86   Завершает вызов без значения
89 Объявляет — const FName StructName = InStruct->GetFName();
91 Вызывает PropertyValueWidgetDelegates.Remove(StructName)
```

<a id="sym-244584"></a>

## FFloatingPropertiesModule::OnLevelEditorCreated

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 94 · function

```
void FFloatingPropertiesModule::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

Передаёт управление CreateLevelEditorWidgetController с аргументами InLevelEditor. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает CreateLevelEditorWidgetController(InLevelEditor)
```

<a id="sym-244585"></a>

## FFloatingPropertiesModule::CreateLevelEditorWidgetController

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 99 · function

```
void FFloatingPropertiesModule::CreateLevelEditorWidgetController(TSharedPtr<ILevelEditor> InLevelEditor)
```

AST · строки 99–121

```
101 Если (LevelEditorWidgetController.IsValid())
103   Завершает вызов без значения
106 Если (!InLevelEditor.IsValid())
108   Завершает вызов без значения
111 Вызывает FFloatingPropertiesLevelEditorWidgetController::StaticInit()
113 Если (const UFloatingPropertiesSettings* FloatingPropertiesSettings = GetDefault<UFloatingPropertiesSettings>())
115   Если (FloatingPropertiesSettings->bEnabled)
117     Записывает в LevelEditorWidgetController значение MakeShared<FFloatingPropertiesLevelEditorWidgetController>(InLevelEditor.ToSharedRef())
118     Вызывает LevelEditorWidgetController->Init()
```

<a id="sym-244586"></a>

## FFloatingPropertiesModule::DestroyLevelEditorWidgetController

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 123 · function

```
void FFloatingPropertiesModule::DestroyLevelEditorWidgetController()
```

Передаёт управление LevelEditorWidgetController.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает LevelEditorWidgetController.Reset()
```

<a id="sym-244587"></a>

## FFloatingPropertiesModule::OnSettingsChanged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 128 · function

```
void FFloatingPropertiesModule::OnSettingsChanged(const UFloatingPropertiesSettings * InSettings,FName InSetting)
```

AST · строки 128–155

```
130 Объявляет — static const FName EnabledName = GET_MEMBER_NAME_CHECKED(UFloatingPropertiesSettings, bEnabled);
132 Если (InSetting == EnabledName)
134   Если (InSettings->bEnabled)
136     Если (!LevelEditorWidgetController.IsValid())
138       Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
139       Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
141       Если (LevelEditor.IsValid())
143         Вызывает CreateLevelEditorWidgetController(LevelEditor.ToSharedRef())
147   Иначе
149     Если (LevelEditorWidgetController.IsValid())
151       Вызывает DestroyLevelEditorWidgetController()
```

<a id="sym-244588"></a>

## FFloatingPropertiesModule::AddDefaultStructPropertyValueWidgetDelegates

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 157 · function

```
void FFloatingPropertiesModule::AddDefaultStructPropertyValueWidgetDelegates()
```

AST · строки 157–168

```
159 Вызывает RegiserStructPropertyValueWidgetDelegate( TBaseStructure<FColor>::Get(), FCreateStructPropertyValueWidgetDelegate::CreateStatic(&SFloatingPropertiesColorPropertyEditor::CreateWidget) )
164 Вызывает RegiserStructPropertyValueWidgetDelegate( TBaseStructure<FLinearColor>::Get(), FCreateStructPropertyValueWidgetDelegate::CreateStatic(&SFloatingPropertiesLinearColorPropertyEditor::CreateWidget) )
```

<a id="sym-244589"></a>

## FFloatingPropertiesModule::OnEnginePreExit

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesModule.cpp, строка 170 · function

```
void FFloatingPropertiesModule::OnEnginePreExit()
```

AST · строки 170–174

```
172 Вызывает PropertyValueWidgetDelegates.Empty()
173 Вызывает LevelEditorWidgetController.Reset()
```

<a id="sym-244590"></a>

## FFloatingPropertiesClassPropertyPosition::OnDefaultStack

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesSettings.cpp, строка 14 · function

```
bool FFloatingPropertiesClassPropertyPosition::OnDefaultStack() const
```

AST · строки 14–19

```
16 Возвращает HorizontalAnchor == DefaultStackPosition.HorizontalAnchor && VerticalAnchor == DefaultStackPosition.VerticalAnchor && Offset == DefaultStackPosition.Offset
```

<a id="sym-244591"></a>

## UFloatingPropertiesSettings::FindUniqueName

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesSettings.cpp, строка 21 · function

```
FString UFloatingPropertiesSettings::FindUniqueName(const FFloatingPropertiesClassProperties & InPropertyList,const FString & InDefault)
```

AST · строки 21–37

```
23 Если (!InPropertyList.Properties.Contains(InDefault))
25   Возвращает InDefault
28 Цикл — for (int32 Index = 1; true; ++Index)
30   Объявляет — FString UniqueTest = InDefault + "_" + FString::FromInt(Index);
32   Если (!InPropertyList.Properties.Contains(UniqueTest))
34     Возвращает UniqueTest
```

<a id="sym-244592"></a>

## UFloatingPropertiesSettings::UFloatingPropertiesSettings

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesSettings.cpp, строка 39 · function

```
UFloatingPropertiesSettings::UFloatingPropertiesSettings()
```

AST · строки 39–45

```
41 Записывает в CategoryName значение TEXT("Plugins")
42 Записывает в SectionName значение TEXT("Floating Properties")
44 Записывает в bEnabled значение true
```

<a id="sym-244593"></a>

## UFloatingPropertiesSettings::PostEditChangeProperty

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/FloatingPropertiesSettings.cpp, строка 47 · function

```
void UFloatingPropertiesSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 47–57

```
49 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
51 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
53 Если (MemberName != NAME_None)
55   Вызывает OnChange.Broadcast(this, MemberName)
```

<a id="sym-244594"></a>

## FFloatingPropertiesLevelEditorDataProvider::FFloatingPropertiesLevelEditorDataProvider

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorDataProvider.cpp, строка 9 · function

```
FFloatingPropertiesLevelEditorDataProvider::FFloatingPropertiesLevelEditorDataProvider(TSharedRef<ILevelEditor> InLevelEditor)
```

AST · строки 9–12

```
10 Инициализирует — : FFloatingPropertiesToolkitHostDataProvider(InLevelEditor)
11 Пустое тело функции.
```

<a id="sym-244595"></a>

## FFloatingPropertiesLevelEditorDataProvider::GetWidgetContainers

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorDataProvider.cpp, строка 14 · function

```
TArray<TSharedRef<IFloatingPropertiesWidgetContainer>> FFloatingPropertiesLevelEditorDataProvider::GetWidgetContainers()
```

AST · строки 14–48

```
16 Вызывает ClearExpiredViewports()
18 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = StaticCastSharedPtr<ILevelEditor>(ToolkitHostWeak.Pin());
20 Если (!LevelEditor.IsValid())
22   Возвращает {}
25 Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
27 Объявляет — TArray<TSharedRef<IFloatingPropertiesWidgetContainer>> Containers;
28 Вызывает Containers.Reserve(Viewports.Num())
30 Перебор — for (const TSharedPtr<SLevelViewport>& LevelViewport : Viewports)
32   Если (LevelViewport.IsValid())
34     Если (const TSharedRef<FFloatingPropertiesLevelEditorWidgetContainer>* Container = CachedContainers.Find(LevelViewport))
36       Вызывает Containers.Add(*Container)
38     Иначе
40       Объявляет — TSharedRef<FFloatingPropertiesLevelEditorWidgetContainer> NewContainer = MakeShared<FFloatingPropertiesLevelEditorWidgetContainer>(LevelViewport.ToSharedRef());
41       Вызывает CachedContainers.Add(LevelViewport, NewContainer)
42       Вызывает Containers.Add(NewContainer)
47 Возвращает Containers
```

<a id="sym-244596"></a>

## FFloatingPropertiesLevelEditorDataProvider::IsWidgetVisibleInContainer

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorDataProvider.cpp, строка 50 · function

```
bool FFloatingPropertiesLevelEditorDataProvider::IsWidgetVisibleInContainer(TSharedRef<IFloatingPropertiesWidgetContainer> InContainer) const
```

AST · строки 50–62

```
52 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = StaticCastSharedPtr<ILevelEditor>(ToolkitHostWeak.Pin());
54 Если (!LevelEditor.IsValid())
56   Возвращает false
59 Объявляет — TSharedRef<FFloatingPropertiesLevelEditorWidgetContainer> LevelEditorWidgetContainer = StaticCastSharedRef<FFloatingPropertiesLevelEditorWidgetContainer>(InContainer);
61 Возвращает LevelEditor->GetActiveViewportInterface() == LevelEditorWidgetContainer->GetLevelViewport()
```

<a id="sym-244597"></a>

## FFloatingPropertiesLevelEditorDataProvider::ClearExpiredViewports

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorDataProvider.cpp, строка 64 · function

```
void FFloatingPropertiesLevelEditorDataProvider::ClearExpiredViewports()
```

AST · строки 64–75

```
66 Цикл — for (auto Iter = CachedContainers.CreateIterator(); Iter; ++Iter)
68   Объявляет — const TWeakPtr<SLevelViewport>& Viewport = Iter.Key();
70   Если (!Viewport.IsValid())
72     Вызывает Iter.RemoveCurrent()
```

<a id="sym-244598"></a>

## FFloatingPropertiesLevelEditorDataProvider::FFloatingPropertiesLevelEditorDataProvider

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorDataProvider.h, строка 17 · prototype

```
FFloatingPropertiesLevelEditorDataProvider::FFloatingPropertiesLevelEditorDataProvider(TSharedRef<ILevelEditor> InLevelEditor)
```

[Разбор связанной реализации](symbols-0245.md#sym-244594)

<a id="sym-244599"></a>

## FFloatingPropertiesLevelEditorDataProvider::~FFloatingPropertiesLevelEditorDataProvider

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorDataProvider.h, строка 18 · prototype

```
FFloatingPropertiesLevelEditorDataProvider::~FFloatingPropertiesLevelEditorDataProvider()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-244600"></a>

## FFloatingPropertiesLevelEditorDataProvider::GetWidgetContainers

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorDataProvider.h, строка 21 · prototype

```
TArray<TSharedRef<IFloatingPropertiesWidgetContainer>> FFloatingPropertiesLevelEditorDataProvider::GetWidgetContainers()
```

[Разбор связанной реализации](symbols-0245.md#sym-244595)

Комментарий исходника

```
~ Begin IFloatingPropertiesDataProvider
```

<a id="sym-244601"></a>

## FFloatingPropertiesLevelEditorDataProvider::IsWidgetVisibleInContainer

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorDataProvider.h, строка 22 · prototype

```
bool FFloatingPropertiesLevelEditorDataProvider::IsWidgetVisibleInContainer(TSharedRef<IFloatingPropertiesWidgetContainer> InContainer) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244596)

<a id="sym-244602"></a>

## FFloatingPropertiesLevelEditorDataProvider::ClearExpiredViewports

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorDataProvider.h, строка 28 · prototype

```
void FFloatingPropertiesLevelEditorDataProvider::ClearExpiredViewports()
```

[Разбор связанной реализации](symbols-0245.md#sym-244597)

<a id="sym-244603"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::FFloatingPropertiesLevelEditorWidgetContainer

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.cpp, строка 7 · function

```
FFloatingPropertiesLevelEditorWidgetContainer::FFloatingPropertiesLevelEditorWidgetContainer(TSharedRef<SLevelViewport> InLevelViewport)
```

AST · строки 7–10

```
8 Инициализирует — : LevelViewportWeak(InLevelViewport)
9 Пустое тело функции.
```

<a id="sym-244604"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::~FFloatingPropertiesLevelEditorWidgetContainer

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.cpp, строка 12 · function

```
FFloatingPropertiesLevelEditorWidgetContainer::~FFloatingPropertiesLevelEditorWidgetContainer()
```

Передаёт управление RemoveWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает RemoveWidget()
```

<a id="sym-244605"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::SetWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.cpp, строка 17 · function

```
bool FFloatingPropertiesLevelEditorWidgetContainer::SetWidget(TSharedRef<SFloatingPropertiesViewportWidget> InWidget)
```

AST · строки 17–27

```
19 Если (TSharedPtr<SLevelViewport> LevelViewport = LevelViewportWeak.Pin())
21   Записывает в Widget значение InWidget
22   Вызывает LevelViewport->AddOverlayWidget(InWidget->AsWidget())
23   Возвращает true
26 Возвращает false
```

<a id="sym-244606"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::GetWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.cpp, строка 29 · function

```
TSharedPtr<SFloatingPropertiesViewportWidget> FFloatingPropertiesLevelEditorWidgetContainer::GetWidget() const
```

AST · строки 29–32

```
31 Возвращает Widget
```

<a id="sym-244607"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::RemoveWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.cpp, строка 34 · function

```
bool FFloatingPropertiesLevelEditorWidgetContainer::RemoveWidget()
```

AST · строки 34–47

```
36 Если (TSharedPtr<SLevelViewport> LevelViewport = LevelViewportWeak.Pin())
38   Если (Widget.IsValid())
40     Вызывает LevelViewport->RemoveOverlayWidget(Widget->AsWidget())
41     Вызывает Widget.Reset()
42     Возвращает true
46 Возвращает false
```

<a id="sym-244608"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::IsValid

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.cpp, строка 49 · function

```
bool FFloatingPropertiesLevelEditorWidgetContainer::IsValid() const
```

Возвращает результат LevelViewportWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает LevelViewportWeak.IsValid()
```

<a id="sym-244609"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::GetLevelViewport

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.cpp, строка 54 · function

```
TSharedPtr<SLevelViewport> FFloatingPropertiesLevelEditorWidgetContainer::GetLevelViewport() const
```

Возвращает результат LevelViewportWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает LevelViewportWeak.Pin()
```

<a id="sym-244610"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::FFloatingPropertiesLevelEditorWidgetContainer

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.h, строка 13 · prototype

```
FFloatingPropertiesLevelEditorWidgetContainer::FFloatingPropertiesLevelEditorWidgetContainer(TSharedRef<SLevelViewport> InLevelViewport)
```

[Разбор связанной реализации](symbols-0245.md#sym-244603)

<a id="sym-244611"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::~FFloatingPropertiesLevelEditorWidgetContainer

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.h, строка 14 · prototype

```
FFloatingPropertiesLevelEditorWidgetContainer::~FFloatingPropertiesLevelEditorWidgetContainer()
```

[Разбор связанной реализации](symbols-0245.md#sym-244604)

<a id="sym-244612"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::GetWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.h, строка 17 · prototype

```
TSharedPtr<SFloatingPropertiesViewportWidget> FFloatingPropertiesLevelEditorWidgetContainer::GetWidget() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244606)

Комментарий исходника

```
~ Begin IFloatingPropertiesWidgetContainer
```

<a id="sym-244613"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::SetWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.h, строка 18 · prototype

```
bool FFloatingPropertiesLevelEditorWidgetContainer::SetWidget(TSharedRef<SFloatingPropertiesViewportWidget> InWidget)
```

[Разбор связанной реализации](symbols-0245.md#sym-244605)

<a id="sym-244614"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::RemoveWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.h, строка 19 · prototype

```
bool FFloatingPropertiesLevelEditorWidgetContainer::RemoveWidget()
```

[Разбор связанной реализации](symbols-0245.md#sym-244607)

<a id="sym-244615"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::IsValid

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.h, строка 20 · prototype

```
bool FFloatingPropertiesLevelEditorWidgetContainer::IsValid() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244608)

<a id="sym-244616"></a>

## FFloatingPropertiesLevelEditorWidgetContainer::GetLevelViewport

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetContainer.h, строка 23 · prototype

```
TSharedPtr<SLevelViewport> FFloatingPropertiesLevelEditorWidgetContainer::GetLevelViewport() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244609)

<a id="sym-244617"></a>

## FFloatingPropertiesLevelEditorWidgetController::StaticInit

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.cpp, строка 13 · function

```
void FFloatingPropertiesLevelEditorWidgetController::StaticInit()
```

AST · строки 13–17

```
15 Вызывает RegisterLevelViewportMenuExtensions()
16 Вызывает RegisterLevelEditorCommands()
```

<a id="sym-244618"></a>

## FFloatingPropertiesLevelEditorWidgetController::FFloatingPropertiesLevelEditorWidgetController

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.cpp, строка 19 · function

```
FFloatingPropertiesLevelEditorWidgetController::FFloatingPropertiesLevelEditorWidgetController(TSharedRef<ILevelEditor> InLevelEditor)
```

AST · строки 19–22

```
20 Инициализирует — : FFloatingPropertiesWidgetController(MakeShared<FFloatingPropertiesLevelEditorDataProvider>(InLevelEditor))
21 Пустое тело функции.
```

<a id="sym-244619"></a>

## FFloatingPropertiesLevelEditorWidgetController::~FFloatingPropertiesLevelEditorWidgetController

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.cpp, строка 24 · function

```
FFloatingPropertiesLevelEditorWidgetController::~FFloatingPropertiesLevelEditorWidgetController()
```

AST · строки 24–33

```
26 Вызывает UnregisterLevelViewportClientsChanged()
28 Если (NextTickTimer.IsValid())
30   Вызывает FTSTicker::RemoveTicker(NextTickTimer)
31   Вызывает NextTickTimer.Reset()
```

<a id="sym-244620"></a>

## FFloatingPropertiesLevelEditorWidgetController::Init

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.cpp, строка 35 · function

```
void FFloatingPropertiesLevelEditorWidgetController::Init()
```

AST · строки 35–41

```
37 Вызывает FFloatingPropertiesWidgetController::Init()
39 Вызывает RegisterLevelViewportClientsChanged()
40 Вызывает OnLevelViewportClientsChanged()
```

<a id="sym-244621"></a>

## FFloatingPropertiesLevelEditorWidgetController::RegisterLevelViewportClientsChanged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.cpp, строка 43 · function

```
void FFloatingPropertiesLevelEditorWidgetController::RegisterLevelViewportClientsChanged()
```

AST · строки 43–49

```
45 Если (GEditor)
47   Вызывает GEditor->OnLevelViewportClientListChanged().AddRaw(this, &FFloatingPropertiesLevelEditorWidgetController::OnLevelViewportClientsChanged)
```

<a id="sym-244622"></a>

## FFloatingPropertiesLevelEditorWidgetController::UnregisterLevelViewportClientsChanged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.cpp, строка 51 · function

```
void FFloatingPropertiesLevelEditorWidgetController::UnregisterLevelViewportClientsChanged()
```

AST · строки 51–57

```
53 Если (GEditor)
55   Вызывает GEditor->OnLevelViewportClientListChanged().RemoveAll(this)
```

<a id="sym-244623"></a>

## FFloatingPropertiesLevelEditorWidgetController::OnLevelViewportClientsChanged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.cpp, строка 59 · function

```
void FFloatingPropertiesLevelEditorWidgetController::OnLevelViewportClientsChanged()
```

AST · строки 59–77

```
61 Если (NextTickTimer.IsValid())
63   Завершает вызов без значения
66 Записывает в NextTickTimer значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this](float) { OnViewportChange(); NextTickTimer.Reset(); // Do not run again return false; }), /* InDelay - Next frame */ 0.f )
```

<a id="sym-244624"></a>

## FFloatingPropertiesLevelEditorWidgetController::OnLevelViewportClientsChanged::__anonee6d37640102

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.cpp, строка 68 · function

```
FFloatingPropertiesLevelEditorWidgetController::OnLevelViewportClientsChanged::__anonee6d37640102(float)
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — [this]
69 Вызывает OnViewportChange()
70 Вызывает NextTickTimer.Reset()
73 Возвращает false
```

<a id="sym-244625"></a>

## FFloatingPropertiesLevelEditorWidgetController::RegisterLevelViewportMenuExtensions

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.cpp, строка 79 · function

```
void FFloatingPropertiesLevelEditorWidgetController::RegisterLevelViewportMenuExtensions()
```

AST · строки 79–113

```
81 Объявляет — static const FName OptionsMenuName("LevelEditor.LevelViewportToolBar.Options");
82 Объявляет — static const FName OptionsMenuSection("LevelViewportViewportOptions2");
84 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
86 Если (!ToolMenus)
88   Завершает вызов без значения
91 Объявляет — UToolMenu* const OptionsMenu = ToolMenus->ExtendMenu(OptionsMenuName);
93 Если (!OptionsMenu)
95   Завершает вызов без значения
98 Объявляет — FToolMenuSection* Section = OptionsMenu->FindSection(OptionsMenuSection);
100 Если (!Section)
102   Завершает вызов без значения
105 Объявляет — const FFloatingPropertiesCommands& Commands = FFloatingPropertiesCommands::Get();
107 Вызывает Section->AddEntry(FToolMenuEntry::InitMenuEntry( Commands.ToggleEnabled, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Server") ))
```

<a id="sym-244626"></a>

## FFloatingPropertiesLevelEditorWidgetController::RegisterLevelEditorCommands

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.cpp, строка 115 · function

```
void FFloatingPropertiesLevelEditorWidgetController::RegisterLevelEditorCommands()
```

AST · строки 115–152

```
117 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
118 Объявляет — const FFloatingPropertiesCommands& Commands = FFloatingPropertiesCommands::Get();
120 Вызывает LevelEditorModule.GetGlobalLevelEditorActions()->MapAction( Commands.ToggleEnabled, FExecuteAction::CreateLambda( []() { if (UFloatingPropertiesSettings* Settings = GetMutableDefault<UFloatingPropertiesSettings>()) { Settings->bEnabled = !Settings->bEnabled; Settings->SaveConfig(); FPropertyChangedEvent ChangeEvent( UFloatingPropertiesSettings::StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED(UFloatingPropertiesSettings, bEnabled) ), EPropertyChangeType::ValueSet ); Settings->PostEditChangeProperty(ChangeEvent); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda( []() { if (const UFloatingPropertiesSettings* Settings = GetDefault<UFloatingPropertiesSettings>()) { return Settings->bEnabled; } return false; }) )
```

<a id="sym-244627"></a>

## FFloatingPropertiesLevelEditorWidgetController::RegisterLevelEditorCommands::__anonee6d37640202

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.cpp, строка 124 · function

```
FFloatingPropertiesLevelEditorWidgetController::RegisterLevelEditorCommands::__anonee6d37640202()
```

Лямбда AST · строки 124–139

```
123 Захват лямбды — []
125 Если (UFloatingPropertiesSettings* Settings = GetMutableDefault<UFloatingPropertiesSettings>())
127   Записывает в Settings->bEnabled значение !Settings->bEnabled
128   Вызывает Settings->SaveConfig()
130   Объявляет — FPropertyChangedEvent ChangeEvent( UFloatingPropertiesSettings::StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED(UFloatingPropertiesSettings, bEnabled) ), EPropertyChangeType::ValueSet );
137   Вызывает Settings->PostEditChangeProperty(ChangeEvent)
```

<a id="sym-244628"></a>

## FFloatingPropertiesLevelEditorWidgetController::RegisterLevelEditorCommands::__anonee6d37640302

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.cpp, строка 143 · function

```
FFloatingPropertiesLevelEditorWidgetController::RegisterLevelEditorCommands::__anonee6d37640302()
```

Лямбда AST · строки 143–150

```
142 Захват лямбды — []
144 Если (const UFloatingPropertiesSettings* Settings = GetDefault<UFloatingPropertiesSettings>())
146   Возвращает Settings->bEnabled
149 Возвращает false
```

<a id="sym-244629"></a>

## FFloatingPropertiesLevelEditorWidgetController::StaticInit

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.h, строка 13 · prototype

```
void FFloatingPropertiesLevelEditorWidgetController::StaticInit()
```

[Разбор связанной реализации](symbols-0245.md#sym-244617)

<a id="sym-244630"></a>

## FFloatingPropertiesLevelEditorWidgetController::FFloatingPropertiesLevelEditorWidgetController

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.h, строка 15 · prototype

```
FFloatingPropertiesLevelEditorWidgetController::FFloatingPropertiesLevelEditorWidgetController(TSharedRef<ILevelEditor> InLevelEditor)
```

[Разбор связанной реализации](symbols-0245.md#sym-244618)

<a id="sym-244631"></a>

## FFloatingPropertiesLevelEditorWidgetController::~FFloatingPropertiesLevelEditorWidgetController

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.h, строка 16 · prototype

```
FFloatingPropertiesLevelEditorWidgetController::~FFloatingPropertiesLevelEditorWidgetController()
```

[Разбор связанной реализации](symbols-0245.md#sym-244619)

<a id="sym-244632"></a>

## FFloatingPropertiesLevelEditorWidgetController::Init

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.h, строка 19 · prototype

```
void FFloatingPropertiesLevelEditorWidgetController::Init()
```

[Разбор связанной реализации](symbols-0245.md#sym-244620)

Комментарий исходника

```
~ Begin FFloatingPropertiesWidgetController
```

<a id="sym-244633"></a>

## FFloatingPropertiesLevelEditorWidgetController::RegisterLevelViewportMenuExtensions

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.h, строка 23 · prototype

```
void FFloatingPropertiesLevelEditorWidgetController::RegisterLevelViewportMenuExtensions()
```

[Разбор связанной реализации](symbols-0245.md#sym-244625)

<a id="sym-244634"></a>

## FFloatingPropertiesLevelEditorWidgetController::RegisterLevelEditorCommands

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.h, строка 25 · prototype

```
void FFloatingPropertiesLevelEditorWidgetController::RegisterLevelEditorCommands()
```

[Разбор связанной реализации](symbols-0245.md#sym-244626)

<a id="sym-244635"></a>

## FFloatingPropertiesLevelEditorWidgetController::RegisterLevelViewportClientsChanged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.h, строка 29 · prototype

```
void FFloatingPropertiesLevelEditorWidgetController::RegisterLevelViewportClientsChanged()
```

[Разбор связанной реализации](symbols-0245.md#sym-244621)

<a id="sym-244636"></a>

## FFloatingPropertiesLevelEditorWidgetController::UnregisterLevelViewportClientsChanged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.h, строка 31 · prototype

```
void FFloatingPropertiesLevelEditorWidgetController::UnregisterLevelViewportClientsChanged()
```

[Разбор связанной реализации](symbols-0245.md#sym-244622)

<a id="sym-244637"></a>

## FFloatingPropertiesLevelEditorWidgetController::OnLevelViewportClientsChanged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/LevelEditor/FloatingPropertiesLevelEditorWidgetController.h, строка 33 · prototype

```
void FFloatingPropertiesLevelEditorWidgetController::OnLevelViewportClientsChanged()
```

[Разбор связанной реализации](symbols-0245.md#sym-244623)

<a id="sym-244638"></a>

## FFloatingPropertiesToolkitHostDataProvider::FFloatingPropertiesToolkitHostDataProvider

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/ToolkitHost/FloatingPropertiesToolkitHostDataProvider.cpp, строка 7 · function

```
FFloatingPropertiesToolkitHostDataProvider::FFloatingPropertiesToolkitHostDataProvider(TSharedRef<IToolkitHost> InToolkitHost)
```

Выполняет присваивание ToolkitHostWeak из InToolkitHost. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в ToolkitHostWeak значение InToolkitHost
```

<a id="sym-244639"></a>

## FFloatingPropertiesToolkitHostDataProvider::GetActorSelection

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/ToolkitHost/FloatingPropertiesToolkitHostDataProvider.cpp, строка 12 · function

```
USelection * FFloatingPropertiesToolkitHostDataProvider::GetActorSelection() const
```

AST · строки 12–20

```
14 Если (TSharedPtr<IToolkitHost> ToolkitHost = ToolkitHostWeak.Pin())
16   Возвращает ToolkitHost->GetEditorModeManager().GetSelectedActors()
19 Возвращает nullptr
```

<a id="sym-244640"></a>

## FFloatingPropertiesToolkitHostDataProvider::GetComponentSelection

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/ToolkitHost/FloatingPropertiesToolkitHostDataProvider.cpp, строка 22 · function

```
USelection * FFloatingPropertiesToolkitHostDataProvider::GetComponentSelection() const
```

AST · строки 22–30

```
24 Если (TSharedPtr<IToolkitHost> ToolkitHost = ToolkitHostWeak.Pin())
26   Возвращает ToolkitHost->GetEditorModeManager().GetSelectedComponents()
29 Возвращает nullptr
```

<a id="sym-244641"></a>

## FFloatingPropertiesToolkitHostDataProvider::GetWorld

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/ToolkitHost/FloatingPropertiesToolkitHostDataProvider.cpp, строка 32 · function

```
UWorld * FFloatingPropertiesToolkitHostDataProvider::GetWorld() const
```

AST · строки 32–40

```
34 Если (TSharedPtr<IToolkitHost> ToolkitHost = ToolkitHostWeak.Pin())
36   Возвращает ToolkitHost->GetWorld()
39 Возвращает nullptr
```

<a id="sym-244642"></a>

## FFloatingPropertiesToolkitHostDataProvider::FFloatingPropertiesToolkitHostDataProvider

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/ToolkitHost/FloatingPropertiesToolkitHostDataProvider.h, строка 13 · prototype

```
FFloatingPropertiesToolkitHostDataProvider::FFloatingPropertiesToolkitHostDataProvider(TSharedRef<IToolkitHost> InToolkitHost)
```

[Разбор связанной реализации](symbols-0245.md#sym-244638)

<a id="sym-244643"></a>

## FFloatingPropertiesToolkitHostDataProvider::~FFloatingPropertiesToolkitHostDataProvider

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/ToolkitHost/FloatingPropertiesToolkitHostDataProvider.h, строка 14 · prototype

```
FFloatingPropertiesToolkitHostDataProvider::~FFloatingPropertiesToolkitHostDataProvider()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-244644"></a>

## FFloatingPropertiesToolkitHostDataProvider::GetActorSelection

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/ToolkitHost/FloatingPropertiesToolkitHostDataProvider.h, строка 17 · prototype

```
USelection * FFloatingPropertiesToolkitHostDataProvider::GetActorSelection() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244639)

Комментарий исходника

```
~ Begin IFloatingPropertiesDataProvider
```

<a id="sym-244645"></a>

## FFloatingPropertiesToolkitHostDataProvider::GetComponentSelection

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/ToolkitHost/FloatingPropertiesToolkitHostDataProvider.h, строка 18 · prototype

```
USelection * FFloatingPropertiesToolkitHostDataProvider::GetComponentSelection() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244640)

<a id="sym-244646"></a>

## FFloatingPropertiesToolkitHostDataProvider::GetWorld

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/ToolkitHost/FloatingPropertiesToolkitHostDataProvider.h, строка 19 · prototype

```
UWorld * FFloatingPropertiesToolkitHostDataProvider::GetWorld() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244641)

<a id="sym-244647"></a>

## SFloatingPropertiesColorPropertyEditor::PrivateRegisterAttributes

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditor.cpp, строка 6 · function

```
void SFloatingPropertiesColorPropertyEditor::PrivateRegisterAttributes(FSlateAttributeInitializer & InInitializer)
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-244648"></a>

## SFloatingPropertiesColorPropertyEditor::CreateWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditor.cpp, строка 10 · function

```
TSharedPtr<SWidget> SFloatingPropertiesColorPropertyEditor::CreateWidget(TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 10–21

```
12 Если (FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyHandle->GetProperty()))
14   Если (StructProperty->Struct == TBaseStructure<FColor>::Get())
16     Возвращает SNew(SFloatingPropertiesColorPropertyEditor, InPropertyHandle)
20 Возвращает nullptr
```

<a id="sym-244649"></a>

## SFloatingPropertiesColorPropertyEditor::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditor.cpp, строка 23 · function

```
void SFloatingPropertiesColorPropertyEditor::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 23–29

```
25 Вызывает SFloatingPropertiesColorPropertyEditorBase::Construct( SFloatingPropertiesColorPropertyEditorBase::FArguments(), InPropertyHandle )
```

<a id="sym-244650"></a>

## SFloatingPropertiesColorPropertyEditor::GetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditor.cpp, строка 31 · function

```
FLinearColor SFloatingPropertiesColorPropertyEditor::GetColorValue(FProperty * InProperty,UObject * InObject) const
```

AST · строки 31–36

```
33 Объявляет — FColor Value;
34 Вызывает InProperty->GetValue_InContainer(InObject, &Value)
35 Возвращает Value.ReinterpretAsLinear()
```

<a id="sym-244651"></a>

## SFloatingPropertiesColorPropertyEditor::SetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditor.cpp, строка 38 · function

```
void SFloatingPropertiesColorPropertyEditor::SetColorValue(FProperty * InProperty,UObject * InObject,const FLinearColor & InNewValue)
```

AST · строки 38–42

```
40 Объявляет — FColor Value = InNewValue.ToFColor(false);
41 Вызывает InProperty->SetValue_InContainer(InObject, &Value)
```

<a id="sym-244652"></a>

## SFloatingPropertiesColorPropertyEditor::SLATE_DECLARE_WIDGET

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditor.h, строка 10 · function

```
SFloatingPropertiesColorPropertyEditor::SLATE_DECLARE_WIDGET(SFloatingPropertiesColorPropertyEditor,SFloatingPropertiesColorPropertyEditorBase)
```

Границы Ctags · строки 10–12

```
12 Пустое тело функции.
```

<a id="sym-244653"></a>

## SFloatingPropertiesColorPropertyEditor::SLATE_END_ARGS

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditor.h, строка 13 · prototype

```
SFloatingPropertiesColorPropertyEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-244654"></a>

## SFloatingPropertiesColorPropertyEditor::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditor.h, строка 17 · prototype

```
void SFloatingPropertiesColorPropertyEditor::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0245.md#sym-244649)

<a id="sym-244655"></a>

## SFloatingPropertiesColorPropertyEditor::GetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditor.h, строка 21 · prototype

```
FLinearColor SFloatingPropertiesColorPropertyEditor::GetColorValue(FProperty * InProperty,UObject * InObject) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244650)

Комментарий исходника

```
~ Begin SFloatingPropertiesColorPropertyEditorBase
```

<a id="sym-244656"></a>

## SFloatingPropertiesColorPropertyEditor::SetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditor.h, строка 22 · prototype

```
void SFloatingPropertiesColorPropertyEditor::SetColorValue(FProperty * InProperty,UObject * InObject,const FLinearColor & InNewValue)
```

[Разбор связанной реализации](symbols-0245.md#sym-244651)

<a id="sym-244657"></a>

## SFloatingPropertiesColorPropertyEditorBase::PrivateRegisterAttributes

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.cpp, строка 13 · function

```
void SFloatingPropertiesColorPropertyEditorBase::PrivateRegisterAttributes(FSlateAttributeInitializer & InInitializer)
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-244658"></a>

## SFloatingPropertiesColorPropertyEditorBase::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.cpp, строка 17 · function

```
void SFloatingPropertiesColorPropertyEditorBase::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 17–36

```
19 Записывает в PropertyHandleWeak значение InPropertyHandle
20 Записывает в bColorPickerOpen значение false
22 Операция — ChildSlot [ SNew(SBox) .WidthOverride(45.f) .HeightOverride(15.f) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(SColorBlock) .Color(this, &SFloatingPropertiesColorPropertyEditorBase::GetColorValue) .Size(FVector2D(45.f, 15.f)) .ShowBackgroundForAlpha(true) .OnMouseButtonDown(this, &SFloatingPropertiesColorPropertyEditorBase::OnClickColorBlock) ] ]
```

<a id="sym-244659"></a>

## SFloatingPropertiesColorPropertyEditorBase::GetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.cpp, строка 38 · function

```
FLinearColor SFloatingPropertiesColorPropertyEditorBase::GetColorValue() const
```

AST · строки 38–58

```
40 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
41 Объявляет — FLinearColor Value = FLinearColor::Black;
43 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
45   Если (FProperty* Property = PropertyHandle->GetProperty())
47     Объявляет — TArray<UObject*> Outers;
48     Вызывает PropertyHandle->GetOuterObjects(Outers)
50     Если (!Outers.IsEmpty() && IsValid(Outers[0]))
52       Записывает в Value значение GetColorValue(Property, Outers[0])
57 Возвращает Value
```

<a id="sym-244660"></a>

## SFloatingPropertiesColorPropertyEditorBase::SetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.cpp, строка 60 · function

```
void SFloatingPropertiesColorPropertyEditorBase::SetColorValue(const FLinearColor & InNewValue)
```

AST · строки 60–86

```
62 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
64 Если (!PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle())
66   Завершает вызов без значения
69 Объявляет — FProperty* Property = PropertyHandle->GetProperty();
71 Если (!Property)
73   Завершает вызов без значения
76 Объявляет — TArray<UObject*> Objects;
77 Вызывает PropertyHandle->GetOuterObjects(Objects)
79 Перебор — for (UObject* Object : Objects)
81   Если (IsValid(Object))
83     Вызывает SetColorValue(Property, Object, InNewValue)
```

<a id="sym-244661"></a>

## SFloatingPropertiesColorPropertyEditorBase::RestoreOriginalColors

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.cpp, строка 88 · function

```
void SFloatingPropertiesColorPropertyEditorBase::RestoreOriginalColors()
```

AST · строки 88–124

```
90 Если (OriginalValues.IsEmpty())
92   Завершает вызов без значения
95 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
97 Если (!PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle())
99   Завершает вызов без значения
102 Объявляет — FProperty* Property = PropertyHandle->GetProperty();
104 Если (!Property)
106   Завершает вызов без значения
109 Объявляет — TArray<UObject*> Objects;
110 Вызывает PropertyHandle->GetOuterObjects(Objects)
112 Перебор — for (UObject* Object : Objects)
114   Если (IsValid(Object))
116     Если (const FLinearColor* OriginalValue = OriginalValues.Find(Object))
118       Вызывает SetColorValue(Property, Object, *OriginalValue)
123 Вызывает OriginalValues.Empty()
```

<a id="sym-244662"></a>

## SFloatingPropertiesColorPropertyEditorBase::OnClickColorBlock

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.cpp, строка 126 · function

```
FReply SFloatingPropertiesColorPropertyEditorBase::OnClickColorBlock(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 126–205

```
128 Если (bColorPickerOpen)
130   Возвращает FReply::Unhandled()
133 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
135   Возвращает FReply::Unhandled()
139 Если (!GEngine)
141   Возвращает FReply::Unhandled()
144 Вызывает OriginalValues.Empty()
146 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
147 Объявляет — TArray<UObject*> Objects;
148 Объявляет — bool bValidProperty = false;
150 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
152   Если (FProperty* Property = PropertyHandle->GetProperty())
154     Вызывает PropertyHandle->GetOuterObjects(Objects)
156     Если (!Objects.IsEmpty())
158       Записывает в bValidProperty значение true
159       Объявляет — FLinearColor Value;
160       Вызывает OriginalValues.Reserve(Objects.Num())
162       Перебор — for (UObject* Object : Objects)
164         Если (IsValid(Object))
166           Записывает в Value значение GetColorValue(Property, Object)
167           Вызывает OriginalValues.Add(Object, Value)
174 Если (!bValidProperty)
176   Возвращает FReply::Unhandled()
179 Объявляет — FColorPickerArgs PickerArgs;
181 Записывает в PickerArgs.bOnlyRefreshOnOk значение true
182 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
183 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SFloatingPropertiesColorPropertyEditorBase::OnColorPickedCommitted)
184 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &SFloatingPropertiesColorPropertyEditorBase::OnColorPickerCancelled)
185 Записывает в PickerArgs.OnColorPickerWindowClosed значение FOnWindowClosed::CreateSP(this, &SFloatingPropertiesColorPropertyEditorBase::OnColorPickerClosed)
186 Записывает в PickerArgs.bUseAlpha значение true
187 Записывает в PickerArgs.InitialColor значение GetColorValue()
188 Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение false
189 Записывает в PickerArgs.bOnlyRefreshOnOk значение false
192 Записывает в bColorPickerOpen значение OpenColorPicker(PickerArgs)
194 Если (bColorPickerOpen)
196   Записывает в Transaction значение MakeShared<FScopedTransaction>(LOCTEXT("Transaction", "Set color value"))
198   Перебор — for (UObject* Object : Objects)
200     Вызывает Object->Modify()
204 Возвращает FReply::Handled()
```

<a id="sym-244663"></a>

## SFloatingPropertiesColorPropertyEditorBase::OnColorPickedCommitted

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.cpp, строка 207 · function

```
void SFloatingPropertiesColorPropertyEditorBase::OnColorPickedCommitted(FLinearColor InNewColor)
```

AST · строки 207–222

```
209 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
211 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
213   Вызывает PropertyHandle->NotifyPreChange()
216 Вызывает SetColorValue(InNewColor)
218 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
220   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::Interactive)
```

<a id="sym-244664"></a>

## SFloatingPropertiesColorPropertyEditorBase::OnColorPickerCancelled

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.cpp, строка 224 · function

```
void SFloatingPropertiesColorPropertyEditorBase::OnColorPickerCancelled(FLinearColor InOldColor)
```

AST · строки 224–239

```
226 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
228 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
230   Вызывает PropertyHandle->NotifyPreChange()
233 Вызывает RestoreOriginalColors()
235 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
237   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::Interactive)
```

<a id="sym-244665"></a>

## SFloatingPropertiesColorPropertyEditorBase::OnColorPickerClosed

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.cpp, строка 241 · function

```
void SFloatingPropertiesColorPropertyEditorBase::OnColorPickerClosed(const TSharedRef<SWindow> & InClosedWindow)
```

AST · строки 241–253

```
243 Вызывает Transaction.Reset()
244 Вызывает OriginalValues.Empty()
245 Записывает в bColorPickerOpen значение false
247 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
249 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
251   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-244666"></a>

## SFloatingPropertiesColorPropertyEditorBase::SLATE_DECLARE_WIDGET

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.h, строка 18 · function

```
SFloatingPropertiesColorPropertyEditorBase::SLATE_DECLARE_WIDGET(SFloatingPropertiesColorPropertyEditorBase,SCompoundWidget)
```

Границы Ctags · строки 18–20

```
20 Пустое тело функции.
```

<a id="sym-244667"></a>

## SFloatingPropertiesColorPropertyEditorBase::~SFloatingPropertiesColorPropertyEditorBase

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.h, строка 23 · prototype

```
SLATE_END_ARGS () SFloatingPropertiesColorPropertyEditorBase::~SFloatingPropertiesColorPropertyEditorBase()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-244668"></a>

## SFloatingPropertiesColorPropertyEditorBase::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.h, строка 25 · prototype

```
void SFloatingPropertiesColorPropertyEditorBase::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0245.md#sym-244658)

<a id="sym-244669"></a>

## SFloatingPropertiesColorPropertyEditorBase::GetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.h, строка 33 · prototype

```
FLinearColor SFloatingPropertiesColorPropertyEditorBase::GetColorValue(FProperty * InProperty,UObject * InObject) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-244670"></a>

## SFloatingPropertiesColorPropertyEditorBase::SetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.h, строка 35 · prototype

```
void SFloatingPropertiesColorPropertyEditorBase::SetColorValue(FProperty * InProperty,UObject * InObject,const FLinearColor & InNewValue)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-244671"></a>

## SFloatingPropertiesColorPropertyEditorBase::GetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.h, строка 37 · prototype

```
FLinearColor SFloatingPropertiesColorPropertyEditorBase::GetColorValue() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244659)

<a id="sym-244672"></a>

## SFloatingPropertiesColorPropertyEditorBase::SetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.h, строка 39 · prototype

```
void SFloatingPropertiesColorPropertyEditorBase::SetColorValue(const FLinearColor & InNewValue)
```

[Разбор связанной реализации](symbols-0245.md#sym-244660)

<a id="sym-244673"></a>

## SFloatingPropertiesColorPropertyEditorBase::RestoreOriginalColors

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.h, строка 41 · prototype

```
void SFloatingPropertiesColorPropertyEditorBase::RestoreOriginalColors()
```

[Разбор связанной реализации](symbols-0245.md#sym-244661)

<a id="sym-244674"></a>

## SFloatingPropertiesColorPropertyEditorBase::OnClickColorBlock

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.h, строка 43 · prototype

```
FReply SFloatingPropertiesColorPropertyEditorBase::OnClickColorBlock(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0245.md#sym-244662)

<a id="sym-244675"></a>

## SFloatingPropertiesColorPropertyEditorBase::OnColorPickedCommitted

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.h, строка 45 · prototype

```
void SFloatingPropertiesColorPropertyEditorBase::OnColorPickedCommitted(FLinearColor InNewColor)
```

[Разбор связанной реализации](symbols-0245.md#sym-244663)

<a id="sym-244676"></a>

## SFloatingPropertiesColorPropertyEditorBase::OnColorPickerCancelled

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.h, строка 47 · prototype

```
void SFloatingPropertiesColorPropertyEditorBase::OnColorPickerCancelled(FLinearColor InOldColor)
```

[Разбор связанной реализации](symbols-0245.md#sym-244664)

<a id="sym-244677"></a>

## SFloatingPropertiesColorPropertyEditorBase::OnColorPickerClosed

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesColorPropertyEditorBase.h, строка 49 · prototype

```
void SFloatingPropertiesColorPropertyEditorBase::OnColorPickerClosed(const TSharedRef<SWindow> & InClosedWindow)
```

[Разбор связанной реализации](symbols-0245.md#sym-244665)

<a id="sym-244678"></a>

## SFloatingPropertiesLinearColorPropertyEditor::PrivateRegisterAttributes

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesLinearColorPropertyEditor.cpp, строка 6 · function

```
void SFloatingPropertiesLinearColorPropertyEditor::PrivateRegisterAttributes(FSlateAttributeInitializer & InInitializer)
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-244679"></a>

## SFloatingPropertiesLinearColorPropertyEditor::CreateWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesLinearColorPropertyEditor.cpp, строка 10 · function

```
TSharedPtr<SWidget> SFloatingPropertiesLinearColorPropertyEditor::CreateWidget(TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 10–21

```
12 Если (FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyHandle->GetProperty()))
14   Если (StructProperty->Struct == TBaseStructure<FColor>::Get())
16     Возвращает SNew(SFloatingPropertiesLinearColorPropertyEditor, InPropertyHandle)
20 Возвращает nullptr
```

<a id="sym-244680"></a>

## SFloatingPropertiesLinearColorPropertyEditor::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesLinearColorPropertyEditor.cpp, строка 23 · function

```
void SFloatingPropertiesLinearColorPropertyEditor::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 23–29

```
25 Вызывает SFloatingPropertiesColorPropertyEditorBase::Construct( SFloatingPropertiesColorPropertyEditorBase::FArguments(), InPropertyHandle )
```

<a id="sym-244681"></a>

## SFloatingPropertiesLinearColorPropertyEditor::GetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesLinearColorPropertyEditor.cpp, строка 31 · function

```
FLinearColor SFloatingPropertiesLinearColorPropertyEditor::GetColorValue(FProperty * InProperty,UObject * InObject) const
```

AST · строки 31–36

```
33 Объявляет — FLinearColor Value;
34 Вызывает InProperty->GetValue_InContainer(InObject, &Value)
35 Возвращает Value
```

<a id="sym-244682"></a>

## SFloatingPropertiesLinearColorPropertyEditor::SetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesLinearColorPropertyEditor.cpp, строка 38 · function

```
void SFloatingPropertiesLinearColorPropertyEditor::SetColorValue(FProperty * InProperty,UObject * InObject,const FLinearColor & InNewValue)
```

Передаёт управление InProperty->SetValue_InContainer с аргументами InObject, &InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает InProperty->SetValue_InContainer(InObject, &InNewValue)
```

<a id="sym-244683"></a>

## SFloatingPropertiesLinearColorPropertyEditor::SLATE_DECLARE_WIDGET

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesLinearColorPropertyEditor.h, строка 10 · function

```
SFloatingPropertiesLinearColorPropertyEditor::SLATE_DECLARE_WIDGET(SFloatingPropertiesLinearColorPropertyEditor,SFloatingPropertiesColorPropertyEditorBase)
```

Границы Ctags · строки 10–12

```
12 Пустое тело функции.
```

<a id="sym-244684"></a>

## SFloatingPropertiesLinearColorPropertyEditor::SLATE_END_ARGS

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesLinearColorPropertyEditor.h, строка 13 · prototype

```
SFloatingPropertiesLinearColorPropertyEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-244685"></a>

## SFloatingPropertiesLinearColorPropertyEditor::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesLinearColorPropertyEditor.h, строка 17 · prototype

```
void SFloatingPropertiesLinearColorPropertyEditor::Construct(const FArguments & InArgs,TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0245.md#sym-244680)

<a id="sym-244686"></a>

## SFloatingPropertiesLinearColorPropertyEditor::GetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesLinearColorPropertyEditor.h, строка 21 · prototype

```
FLinearColor SFloatingPropertiesLinearColorPropertyEditor::GetColorValue(FProperty * InProperty,UObject * InObject) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244681)

Комментарий исходника

```
~ Begin SFloatingPropertiesColorPropertyEditorBase
```

<a id="sym-244687"></a>

## SFloatingPropertiesLinearColorPropertyEditor::SetColorValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/CustomPropertyWidgets/SFloatingPropertiesLinearColorPropertyEditor.h, строка 22 · prototype

```
void SFloatingPropertiesLinearColorPropertyEditor::SetColorValue(FProperty * InProperty,UObject * InObject,const FLinearColor & InNewValue)
```

[Разбор связанной реализации](symbols-0245.md#sym-244682)

<a id="sym-244688"></a>

## FFloatingPropertiesDragOperation::FFloatingPropertiesDragOperation

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/FloatingPropertiesDragOperation.cpp, строка 10 · function

```
FFloatingPropertiesDragOperation::FFloatingPropertiesDragOperation(TSharedPtr<SFloatingPropertiesPropertyWidget> InPropertyWidget)
```

AST · строки 10–15

```
12 Записывает в PropertyWidgetWeak значение InPropertyWidget
13 Записывает в MouseStartPosition значение FSlateApplication::Get().GetCursorPos()
14 Записывает в MouseToWidgetDelta значение MouseStartPosition - InPropertyWidget->GetTickSpaceGeometry().GetAbsolutePosition()
```

<a id="sym-244689"></a>

## FFloatingPropertiesDragOperation::~FFloatingPropertiesDragOperation

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/FloatingPropertiesDragOperation.cpp, строка 17 · function

```
FFloatingPropertiesDragOperation::~FFloatingPropertiesDragOperation()
```

AST · строки 17–34

```
19 Объявляет — TSharedPtr<SFloatingPropertiesPropertyWidget> PropertyWidget = PropertyWidgetWeak.Pin();
21 Если (!PropertyWidget.IsValid())
23   Завершает вызов без значения
26 Объявляет — TSharedPtr<SFloatingPropertiesViewportWidget> ViewportWidget = PropertyWidget->GetViewportWidget();
28 Если (!ViewportWidget.IsValid())
30   Завершает вызов без значения
33 Вызывает ViewportWidget->OnPropertyDragComplete(PropertyWidget.ToSharedRef())
```

<a id="sym-244690"></a>

## FFloatingPropertiesDragOperation::OnDragged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/FloatingPropertiesDragOperation.cpp, строка 36 · function

```
void FFloatingPropertiesDragOperation::OnDragged(const FDragDropEvent & DragDropEvent)
```

AST · строки 36–56

```
38 Вызывает FDragDropOperation::OnDragged(DragDropEvent)
40 Объявляет — TSharedPtr<SFloatingPropertiesPropertyWidget> PropertyWidget = PropertyWidgetWeak.Pin();
42 Если (!PropertyWidget.IsValid())
44   Завершает вызов без значения
47 Объявляет — TSharedPtr<SFloatingPropertiesViewportWidget> ViewportWidget = PropertyWidget->GetViewportWidget();
49 Если (!ViewportWidget.IsValid())
51   Завершает вызов без значения
54 Вызывает ViewportWidget->OnPropertyDragUpdate(PropertyWidget.ToSharedRef(), MouseToWidgetDelta, MouseStartPosition, FSlateApplication::Get().GetCursorPos())
```

<a id="sym-244691"></a>

## FFloatingPropertiesDragOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/FloatingPropertiesDragOperation.h, строка 14 · prototype

```
FFloatingPropertiesDragOperation::DRAG_DROP_OPERATOR_TYPE(FFloatingPropertiesDragOperation,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-244692"></a>

## FFloatingPropertiesDragOperation::OnDragged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/FloatingPropertiesDragOperation.h, строка 19 · prototype

```
void FFloatingPropertiesDragOperation::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0245.md#sym-244690)

<a id="sym-244693"></a>

## SFloatingPropertiesDragButton::PrivateRegisterAttributes

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragButton.cpp, строка 10 · function

```
void SFloatingPropertiesDragButton::PrivateRegisterAttributes(FSlateAttributeInitializer & InInitializer)
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-244694"></a>

## SFloatingPropertiesDragButton::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragButton.cpp, строка 14 · function

```
void SFloatingPropertiesDragButton::Construct(const FArguments & InArgs,TSharedRef<SFloatingPropertiesPropertyWidget> InPropertyWidget)
```

AST · строки 14–26

```
16 Записывает в PropertyWidgetWeak значение InPropertyWidget
18 Вызывает SButton::Construct( SButton::FArguments() .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(InArgs._OnClicked) [ InArgs._Content.Widget ] )
```

<a id="sym-244695"></a>

## SFloatingPropertiesDragButton::OnMouseButtonDown

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragButton.cpp, строка 28 · function

```
FReply SFloatingPropertiesDragButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 28–38

```
30 Объявляет — FReply Reply = SButton::OnMouseButtonDown(MyGeometry, MouseEvent);
32 Если (PropertyWidgetWeak.IsValid())
34   Возвращает Reply.DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
37 Возвращает Reply
```

<a id="sym-244696"></a>

## SFloatingPropertiesDragButton::OnDragDetected

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragButton.cpp, строка 40 · function

```
FReply SFloatingPropertiesDragButton::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 40–48

```
42 Если (TSharedPtr<SFloatingPropertiesPropertyWidget> PropertyWidget = PropertyWidgetWeak.Pin())
44   Возвращает FReply::Handled().BeginDragDrop(MakeShared<FFloatingPropertiesDragOperation>(PropertyWidget.ToSharedRef()))
47 Возвращает FReply::Unhandled()
```

<a id="sym-244697"></a>

## SFloatingPropertiesDragButton::SLATE_DECLARE_WIDGET

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragButton.h, строка 12 · function

```
SFloatingPropertiesDragButton::SLATE_DECLARE_WIDGET(SFloatingPropertiesDragButton,SButton)
```

Границы Ctags · строки 12–15

```
15 Пустое тело функции.
```

<a id="sym-244698"></a>

## SFloatingPropertiesDragButton::SLATE_DEFAULT_SLOT

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragButton.h, строка 16 · prototype

```
SFloatingPropertiesDragButton::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-244699"></a>

## SFloatingPropertiesDragButton::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragButton.h, строка 22 · prototype

```
void SFloatingPropertiesDragButton::Construct(const FArguments & InArgs,TSharedRef<SFloatingPropertiesPropertyWidget> InPropertyWidget)
```

[Разбор связанной реализации](symbols-0245.md#sym-244694)

<a id="sym-244700"></a>

## SFloatingPropertiesDragButton::OnMouseButtonDown

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragButton.h, строка 25 · prototype

```
FReply SFloatingPropertiesDragButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0245.md#sym-244695)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-244701"></a>

## SFloatingPropertiesDragButton::OnDragDetected

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragButton.h, строка 26 · prototype

```
FReply SFloatingPropertiesDragButton::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0245.md#sym-244696)

<a id="sym-244702"></a>

## SFloatingPropertiesDragContainer::PrivateRegisterAttributes

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragContainer.cpp, строка 8 · function

```
void SFloatingPropertiesDragContainer::PrivateRegisterAttributes(FSlateAttributeInitializer & InInitializer)
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-244703"></a>

## SFloatingPropertiesDragContainer::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragContainer.cpp, строка 12 · function

```
void SFloatingPropertiesDragContainer::Construct(const FArguments & InArgs,TSharedRef<SFloatingPropertiesPropertyWidget> InPropertyWidget)
```

AST · строки 12–20

```
14 Записывает в PropertyWidgetWeak значение InPropertyWidget
16 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-244704"></a>

## SFloatingPropertiesDragContainer::OnMouseButtonDown

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragContainer.cpp, строка 22 · function

```
FReply SFloatingPropertiesDragContainer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 22–30

```
24 Если (PropertyWidgetWeak.IsValid())
26   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
29 Возвращает FReply::Unhandled()
```

<a id="sym-244705"></a>

## SFloatingPropertiesDragContainer::OnDragDetected

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragContainer.cpp, строка 32 · function

```
FReply SFloatingPropertiesDragContainer::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 32–40

```
34 Если (TSharedPtr<SFloatingPropertiesPropertyWidget> PropertyWidget = PropertyWidgetWeak.Pin())
36   Возвращает FReply::Handled().BeginDragDrop(MakeShared<FFloatingPropertiesDragOperation>(PropertyWidget.ToSharedRef()))
39 Возвращает FReply::Unhandled()
```

<a id="sym-244706"></a>

## SFloatingPropertiesDragContainer::SLATE_DECLARE_WIDGET

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragContainer.h, строка 12 · function

```
SFloatingPropertiesDragContainer::SLATE_DECLARE_WIDGET(SFloatingPropertiesDragContainer,SCompoundWidget)
```

Границы Ctags · строки 12–15

```
15 Пустое тело функции.
```

<a id="sym-244707"></a>

## SFloatingPropertiesDragContainer::SLATE_DEFAULT_SLOT

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragContainer.h, строка 16 · prototype

```
SFloatingPropertiesDragContainer::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-244708"></a>

## SFloatingPropertiesDragContainer::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragContainer.h, строка 21 · prototype

```
void SFloatingPropertiesDragContainer::Construct(const FArguments & InArgs,TSharedRef<SFloatingPropertiesPropertyWidget> InPropertyWidget)
```

[Разбор связанной реализации](symbols-0245.md#sym-244703)

<a id="sym-244709"></a>

## SFloatingPropertiesDragContainer::OnMouseButtonDown

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragContainer.h, строка 24 · prototype

```
FReply SFloatingPropertiesDragContainer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0245.md#sym-244704)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-244710"></a>

## SFloatingPropertiesDragContainer::OnDragDetected

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesDragContainer.h, строка 25 · prototype

```
FReply SFloatingPropertiesDragContainer::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0245.md#sym-244705)

<a id="sym-244711"></a>

## SFloatingPropertiesPropertyWidget::PrivateRegisterAttributes

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 34 · function

```
void SFloatingPropertiesPropertyWidget::PrivateRegisterAttributes(FSlateAttributeInitializer & InInitializer)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-244712"></a>

## SFloatingPropertiesPropertyWidget::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 38 · function

```
void SFloatingPropertiesPropertyWidget::Construct(const FArguments & InArgs,TSharedRef<SFloatingPropertiesViewportWidget> InViewportWidget,const FFloatingPropertiesPropertyTypes & InPropertyTypes)
```

AST · строки 38–222

```
41 Записывает в ViewportWidgetWeak значение InViewportWidget
42 Записывает в PropertyHandleWeak значение InPropertyTypes.PropertyHandle
44 Вызывает SetVisibility(EVisibility::Visible)
46 Вызывает check(InPropertyTypes.PropertyHandle.IsValid())
47 Вызывает check(InPropertyTypes.Property)
48 Вызывает check(InPropertyTypes.TreeNode.IsValid())
51 Объявляет — TArray<UObject*> OuterObjects;
52 Вызывает InPropertyTypes.PropertyHandle->GetOuterObjects(OuterObjects)
53 Вызывает check(!OuterObjects.IsEmpty())
55 Объявляет — bool bAllowSaveValue = !InPropertyTypes.Property->IsA<FBoolProperty>();
57 Объявляет — const FSlateBrush* Icon = nullptr;
59 Если (AActor* Actor = Cast<AActor>(OuterObjects[0]))
61   Записывает в Icon значение FClassIconFinder::FindIconForActor(Actor)
63 Иначе
63   Если (UActorComponent* Component = Cast<UActorComponent>(OuterObjects[0]))
65     Записывает в Icon значение FSlateIconFinder::FindIconBrushForClass(Component->GetClass(), TEXT("SCS.NativeComponent"))
67   Иначе
69     Вызывает checkNoEntry()
73 Объявляет — TSharedPtr<IPropertyHandle> LoopHandle = InPropertyTypes.PropertyHandle;
74 Объявляет — UClass* OwningClass = nullptr;
75 Объявляет — FString PropertyPath = "";
76 Объявляет — TArray<FText> PropertyDisplayNames;
78 Тело цикла — do
80   Если (FProperty* Property = LoopHandle->GetProperty())
82     Записывает в PropertyPath значение Property->GetName() + (PropertyPath.Len() > 0 ? FString(TEXT(".")) : FString()) + PropertyPath
83     Вызывает PropertyDisplayNames.Add(Property->GetDisplayNameText())
84     Записывает в OwningClass значение Property->GetOwnerClass()
87   Записывает в LoopHandle значение LoopHandle->GetParentHandle()
78 Условие продолжения — (!OwningClass && LoopHandle.IsValid())
91 Записывает в ClassProperty значение {TSoftClassPtr<UObject>(OwningClass), PropertyPath}
93 Объявляет — const FSlateFontInfo DetailFont = IDetailLayoutBuilder::GetDetailFont();
95 Вызывает Algo::Reverse(PropertyDisplayNames)
97 Записывает в PropertyNameWidget значение SNew(STextBlock) .Font(DetailFont) .Text(FText::Join(INVTEXT("."), PropertyDisplayNames))
102 Если (FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyTypes.Property))
104   Объявляет — const FFloatingPropertiesModule::FCreateStructPropertyValueWidgetDelegate* Delegate = FFloatingPropertiesModule::Get().GetStructPropertyValueWidgetDelegate(StructProperty->Struct);
107   Если (Delegate && Delegate->IsBound())
109     Если (TSharedPtr<SWidget> Widget = Delegate->Execute(InPropertyTypes.PropertyHandle.ToSharedRef()))
111       Записывает в PropertyValueWidget значение Widget
115   Если (!PropertyValueWidget.IsValid())
117     Если (TSharedPtr<class IDetailPropertyRow> TreeRow = InPropertyTypes.TreeNode->GetRow())
119       Объявляет — TSharedPtr<SWidget> RowNameWidget;
120       Объявляет — TSharedPtr<SWidget> RowValueWidget;
121       Объявляет — FDetailWidgetRow Row;
123       Вызывает TreeRow->GetDefaultWidgets(RowNameWidget, RowValueWidget, Row, /* bAddWidgetDecoration */ false)
125       Если (RowValueWidget.IsValid())
127         Записывает в PropertyValueWidget значение RowValueWidget.ToSharedRef()
128         Записывает в bAllowSaveValue значение false
134 Если (!PropertyValueWidget.IsValid())
136   Записывает в PropertyValueWidget значение InPropertyTypes.PropertyHandle->CreatePropertyValueWidget(false)
139 Если (!PropertyValueWidget.IsValid())
141   Записывает в PropertyValueWidget значение SNullWidget::NullWidget
144 Объявляет — TSharedRef<SWidget> IconWidget = SNew(SImage) .DesiredSizeOverride(FVector2D(12.f, 12.f)) .Image(Icon);
148 Если (!bAllowSaveValue)
150   Записывает в IconWidget значение SNew(SFloatingPropertiesDragContainer, SharedThis(this)) [ IconWidget ]
155 Иначе
157   Записывает в IconWidget значение SNew(SFloatingPropertiesDragButton, SharedThis(this)) .OnClicked(this, &SFloatingPropertiesPropertyWidget::OnPropertyButtonClicked) [ SAssignNew(PropertyAnchor, SMenuAnchor) .OnGetMenuContent(this, &SFloatingPropertiesPropertyWidget::MakePropertyMenu) [ IconWidget ] ]
168 Операция — ChildSlot [ SNew(SBorder) .Padding(1.f, 1.f, 1.f, 1.f) .BorderImage(FAppStyle::GetBrush("ToolTip.Background")) .BorderBackgroundColor(FLinearColor(1.f, 1.f, 1.f, 0.75f)) .OnMouseButtonDown_Lambda([](const FGeometry&, const FPointerEvent&) { return FReply::Handled(); }) .OnMouseButtonUp_Lambda([](const FGeometry&, const FPointerEvent&) { return FReply::Handled(); }) .OnMouseDoubleClick_Lambda([](const FGeometry&, const FPointerEvent&) { return FReply::Handled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 0.f, 0.f) [ SNew(SBox) .WidthOverride(24.f) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ IconWidget ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(3.f, 1.f, 0.f, 0.f) [ SNew(SBox) .WidthOverride(this, &SFloatingPropertiesPropertyWidget::GetPropertyNameOverrideSize) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SFloatingPropertiesDragContainer, SharedThis(this)) [ PropertyNameWidget.ToSharedRef() ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(3.f, 1.f, 0.f, 0.f) [ SNew(SBox) .WidthOverride(this, &SFloatingPropertiesPropertyWidget::GetPropertyValueOverrideSize) .VAlign(EVerticalAlignment::VAlign_Center) [ PropertyValueWidget.ToSharedRef() ] ] ] ]
```

<a id="sym-244713"></a>

## SFloatingPropertiesPropertyWidget::Construct::__anonb2744f710102

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 174 · function

```
SFloatingPropertiesPropertyWidget::Construct::__anonb2744f710102(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — []
174 Возвращает FReply::Handled()
```

<a id="sym-244714"></a>

## SFloatingPropertiesPropertyWidget::Construct::__anonb2744f710202

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 175 · function

```
SFloatingPropertiesPropertyWidget::Construct::__anonb2744f710202(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — []
175 Возвращает FReply::Handled()
```

<a id="sym-244715"></a>

## SFloatingPropertiesPropertyWidget::Construct::__anonb2744f710302

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 176 · function

```
SFloatingPropertiesPropertyWidget::Construct::__anonb2744f710302(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — []
176 Возвращает FReply::Handled()
```

<a id="sym-244716"></a>

## SFloatingPropertiesPropertyWidget::GetPropertyNameWidgetWidth

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 224 · function

```
float SFloatingPropertiesPropertyWidget::GetPropertyNameWidgetWidth() const
```

AST · строки 224–232

```
226 Если (PropertyNameWidget.IsValid())
228   Возвращает PropertyNameWidget->GetDesiredSize().X
231 Возвращает -1.f
```

<a id="sym-244717"></a>

## SFloatingPropertiesPropertyWidget::GetPropertyValueWidgetWidth

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 234 · function

```
float SFloatingPropertiesPropertyWidget::GetPropertyValueWidgetWidth() const
```

AST · строки 234–242

```
236 Если (PropertyValueWidget.IsValid())
238   Возвращает PropertyValueWidget->GetDesiredSize().X
241 Возвращает -1.f
```

<a id="sym-244718"></a>

## SFloatingPropertiesPropertyWidget::GetSavedValues

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 244 · function

```
FFloatingPropertiesClassProperties * SFloatingPropertiesPropertyWidget::GetSavedValues(bool bInEnsure) const
```

AST · строки 244–260

```
246 Если (bInEnsure)
248   Возвращает &GetMutableDefault<UFloatingPropertiesSettings>()->SavedValues.FindOrAdd(ClassProperty)
251 Если (UFloatingPropertiesSettings* FloatingPropertiesSettings = GetMutableDefault<UFloatingPropertiesSettings>())
253   Если (FFloatingPropertiesClassProperties* ClassProperties = FloatingPropertiesSettings->SavedValues.Find(ClassProperty))
255     Возвращает ClassProperties
259 Возвращает nullptr
```

<a id="sym-244719"></a>

## SFloatingPropertiesPropertyWidget::GetAbsolutePropertySize

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 262 · function

```
FVector2f SFloatingPropertiesPropertyWidget::GetAbsolutePropertySize() const
```

AST · строки 262–273

```
264 Объявляет — const FGeometry& NodePropertyWidgetGeometry = GetTickSpaceGeometry();
265 Объявляет — const FVector2D LocalSize = NodePropertyWidgetGeometry.GetLocalSize();
267 Если (LocalSize.IsNearlyZero())
269   Возвращает FVector2f::ZeroVector
272 Возвращает GetDesiredSize() * NodePropertyWidgetGeometry.GetAbsoluteSize() / LocalSize
```

<a id="sym-244720"></a>

## SFloatingPropertiesPropertyWidget::SaveConfig

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 275 · function

```
void SFloatingPropertiesPropertyWidget::SaveConfig()
```

AST · строки 275–281

```
277 Если (UFloatingPropertiesSettings* FloatingPropertiesSettings = GetMutableDefault<UFloatingPropertiesSettings>())
279   Вызывает FloatingPropertiesSettings->SaveConfig()
```

<a id="sym-244721"></a>

## SFloatingPropertiesPropertyWidget::AddSavedValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 283 · function

```
void SFloatingPropertiesPropertyWidget::AddSavedValue()
```

AST · строки 283–335

```
285 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
287 Если (!PropertyHandle.IsValid())
289   Завершает вызов без значения
292 Объявляет — FString NewName = "Value";
294 Если (const FFloatingPropertiesClassProperties* SavedValues = GetSavedValues(/* bInEnsure */ false))
296   Объявляет — FString Value;
297   Вызывает PropertyHandle->GetValueAsFormattedString(Value)
299   Если (SavedValues->Properties.FindKey(Value))
301     Вызывает FMessageDialog::Open( EAppMsgCategory::Error, EAppMsgType::Ok, LOCTEXT("AlreadySavedErrorBody", "This value has already been saved."), LOCTEXT("AlreadySavedErrorTitle", "Already Saved") )
308     Завершает вызов без значения
311   Записывает в NewName значение UFloatingPropertiesSettings::FindUniqueName(*SavedValues, NewName)
314 Объявляет — TSharedRef<SEditableTextBox> NameInput = SNew(SEditableTextBox) .HintText(LOCTEXT("NewValueHint", "Saved Value Name")) .MinDesiredWidth(100.f) .Text(FText::FromString(NewName));
319 Вызывает SGenericDialogWidget::OpenDialog( LOCTEXT("NewValueTitle", "New Value Name"), NameInput, SGenericDialogWidget::FArguments(), /* Modal */ true )
326 Объявляет — const FString NewValueName = NameInput->GetText().ToString().TrimStartAndEnd();
328 Если (NewValueName.IsEmpty())
330   Вызывает UE_LOGF(LogFloatingProperties, Error, "Attempted to save a value with no name.")
331   Завершает вызов без значения
334 Вызывает AddSavedValue(NewValueName)
```

<a id="sym-244722"></a>

## SFloatingPropertiesPropertyWidget::AddSavedValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 337 · function

```
void SFloatingPropertiesPropertyWidget::AddSavedValue(const FString & InValueName)
```

AST · строки 337–367

```
339 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
341 Если (!PropertyHandle.IsValid())
343   Завершает вызов без значения
346 Объявляет — FProperty* Property = PropertyHandle->GetProperty();
348 Если (!Property)
350   Завершает вызов без значения
353 Объявляет — FFloatingPropertiesClassProperties* SavedValues = GetSavedValues(/* bInEnsure */ true);
355 Если (!SavedValues)
357   Завершает вызов без значения
360 Объявляет — const FString ValueName = UFloatingPropertiesSettings::FindUniqueName(*SavedValues, InValueName);
362 Объявляет — FString Value;
363 Вызывает PropertyHandle->GetValueAsFormattedString(Value)
365 Вызывает SavedValues->Properties.Add(ValueName, Value)
366 Вызывает SaveConfig()
```

<a id="sym-244723"></a>

## SFloatingPropertiesPropertyWidget::ApplySavedValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 369 · function

```
void SFloatingPropertiesPropertyWidget::ApplySavedValue(FString InValueName)
```

AST · строки 369–393

```
371 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
373 Если (!PropertyHandle.IsValid())
375   Завершает вызов без значения
378 Объявляет — const FFloatingPropertiesClassProperties* SavedValues = GetSavedValues(/* bInEnsure */ false);
380 Если (!SavedValues)
382   Завершает вызов без значения
385 Объявляет — const FString* SavedValuePtr = SavedValues->Properties.Find(InValueName);
387 Если (!SavedValuePtr)
389   Завершает вызов без значения
392 Вызывает PropertyHandle->SetValueFromFormattedString(*SavedValuePtr)
```

<a id="sym-244724"></a>

## SFloatingPropertiesPropertyWidget::IsValueActive

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 395 · function

```
bool SFloatingPropertiesPropertyWidget::IsValueActive(FString InValueName) const
```

AST · строки 395–422

```
397 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
399 Если (!PropertyHandle.IsValid())
401   Возвращает false
404 Объявляет — const FFloatingPropertiesClassProperties* SavedValues = GetSavedValues(/* bInEnsure */ false);
406 Если (!SavedValues)
408   Возвращает false
411 Объявляет — const FString* ValuePtr = SavedValues->Properties.Find(InValueName);
413 Если (!ValuePtr)
415   Возвращает false
418 Объявляет — FString Value;
419 Вызывает PropertyHandle->GetValueAsFormattedString(Value)
421 Возвращает ValuePtr->Equals(Value)
```

<a id="sym-244725"></a>

## SFloatingPropertiesPropertyWidget::RemoveAllValues

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 424 · function

```
void SFloatingPropertiesPropertyWidget::RemoveAllValues()
```

AST · строки 424–442

```
426 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
428 Если (!PropertyHandle.IsValid())
430   Завершает вызов без значения
433 Объявляет — FFloatingPropertiesClassProperties* SavedValues = GetSavedValues(/* bInEnsure */ false);
435 Если (!SavedValues)
437   Завершает вызов без значения
440 Вызывает SavedValues->Properties.Empty()
441 Вызывает SaveConfig()
```

<a id="sym-244726"></a>

## SFloatingPropertiesPropertyWidget::CanSaveValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 444 · function

```
bool SFloatingPropertiesPropertyWidget::CanSaveValue(FString InValue) const
```

AST · строки 444–461

```
446 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
448 Если (!PropertyHandle.IsValid())
450   Возвращает false
453 Объявляет — const FFloatingPropertiesClassProperties* SavedValues = GetSavedValues(/* bInEnsure */ false);
455 Если (!SavedValues)
457   Возвращает true
460 Возвращает !SavedValues->Properties.FindKey(InValue)
```

<a id="sym-244727"></a>

## SFloatingPropertiesPropertyWidget::OnPropertyButtonClicked

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 463 · function

```
FReply SFloatingPropertiesPropertyWidget::OnPropertyButtonClicked()
```

AST · строки 463–483

```
465 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
467 Если (!PropertyHandle.IsValid())
469   Возвращает FReply::Unhandled()
472 Если (!PropertyAnchor.IsValid())
474   Возвращает FReply::Unhandled()
477 Если (!PropertyAnchor->IsOpen())
479   Вызывает PropertyAnchor->SetIsOpen(/* bInIsOpen */ true, /* bFocusMenu */ true)
482 Возвращает FReply::Handled()
```

<a id="sym-244728"></a>

## SFloatingPropertiesPropertyWidget::MakePropertyMenu

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.cpp, строка 485 · function

```
TSharedRef<SWidget> SFloatingPropertiesPropertyWidget::MakePropertyMenu()
```

AST · строки 485–588

```
487 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWeak.Pin();
489 Если (!PropertyHandle.IsValid())
491   Возвращает SNullWidget::NullWidget
494 Объявляет — FProperty* Property = PropertyHandle->GetProperty();
496 Если (!Property)
498   Возвращает SNullWidget::NullWidget
501 Если (Property->IsA<FBoolProperty>())
503   Возвращает SNullWidget::NullWidget
506 Объявляет — FString Value;
507 Вызывает PropertyHandle->GetValueAsFormattedString(Value)
509 Объявляет — FUIAction ResetToDefaultAction ( FExecuteAction::CreateSP(PropertyHandle.Get(), &IPropertyHandle::ResetToDefault), FCanExecuteAction::CreateSP(PropertyHandle.Get(), &IPropertyHandle::CanResetToDefault) );
515 Объявляет — FUIAction AddSavedValueAction ( FExecuteAction::CreateSP(this, &SFloatingPropertiesPropertyWidget::AddSavedValue), FCanExecuteAction::CreateSP(this, &SFloatingPropertiesPropertyWidget::CanSaveValue, Value) );
521 Объявляет — FMenuBuilder MenuBuilder(/* bInShouldCloseWindowAfterMenuSelection */ true, nullptr, nullptr);
523 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("PropertyResetToDefaultLabel", "Reset To Default"), LOCTEXT("PropertyResetToDefaultToolTip", "Reset to the property to its default value."), FSlateIcon(), ResetToDefaultAction, NAME_None, EUserInterfaceActionType::Button )
533 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("PropertySaveValueLabel", "Save Value"), LOCTEXT("PropertySaveValueToolTip", "Save the current value."), FSlateIcon(), AddSavedValueAction, NAME_None, EUserInterfaceActionType::Button )
543 Объявляет — const FFloatingPropertiesClassProperties* SavedValues = GetSavedValues(/* bInEnsure */ false);
545 Если (SavedValues && !SavedValues->Properties.IsEmpty())
547   Вызывает MenuBuilder.AddMenuSeparator()
549   Перебор — for (const TPair<FString, FString>& Pair : SavedValues->Properties)
551     Объявляет — FUIAction SetSavedValue ( FExecuteAction::CreateSP(this, &SFloatingPropertiesPropertyWidget::ApplySavedValue, Pair.Key), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SFloatingPropertiesPropertyWidget::IsValueActive, Pair.Key) );
558     Вызывает MenuBuilder.AddMenuEntry ( FText::FromString(Pair.Key), FText::Format(LOCTEXT("ValueTooltip", "Value: {0}"), FText::FromString(Pair.Value)), FSlateIcon(), SetSavedValue, NAME_None, EUserInterfaceActionType::Check )
569   Вызывает MenuBuilder.AddMenuSeparator()
571   Объявляет — FUIAction RemoveAllValues ( FExecuteAction::CreateSP(this, &SFloatingPropertiesPropertyWidget::RemoveAllValues) );
576   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("PropertyRemoveAllValuesLabel", "Remove All Values"), LOCTEXT("PropertyRemoveAllValuesTooltio", "Remove all the saved values."), FSlateIcon(), RemoveAllValues, NAME_None, EUserInterfaceActionType::Button )
587 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-244729"></a>

## SFloatingPropertiesPropertyWidget::SLATE_DECLARE_WIDGET

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 20 · function

```
SFloatingPropertiesPropertyWidget::SLATE_DECLARE_WIDGET(SFloatingPropertiesPropertyWidget,SCompoundWidget)
```

Границы Ctags · строки 20–22

```
22 Пустое тело функции.
```

<a id="sym-244730"></a>

## SFloatingPropertiesPropertyWidget::~SFloatingPropertiesPropertyWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 25 · prototype

```
SLATE_END_ARGS () SFloatingPropertiesPropertyWidget::~SFloatingPropertiesPropertyWidget()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-244731"></a>

## SFloatingPropertiesPropertyWidget::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 27 · prototype

```
void SFloatingPropertiesPropertyWidget::Construct(const FArguments & InArgs,TSharedRef<SFloatingPropertiesViewportWidget> InViewportWidget,const FFloatingPropertiesPropertyTypes & InPropertyTypes)
```

[Разбор связанной реализации](symbols-0245.md#sym-244712)

<a id="sym-244732"></a>

## SFloatingPropertiesPropertyWidget::GetViewportWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 30 · function

```
TSharedPtr<SFloatingPropertiesViewportWidget> SFloatingPropertiesPropertyWidget::GetViewportWidget() const
```

Возвращает результат ViewportWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает ViewportWidgetWeak.Pin()
```

<a id="sym-244733"></a>

## SFloatingPropertiesPropertyWidget::GetPropertyHandle

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 32 · function

```
TSharedPtr<IPropertyHandle> SFloatingPropertiesPropertyWidget::GetPropertyHandle() const
```

Возвращает результат PropertyHandleWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает PropertyHandleWeak.Pin()
```

<a id="sym-244734"></a>

## SFloatingPropertiesPropertyWidget::GetClassProperty

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 34 · function

```
const FFloatingPropertiesClassProperty & SFloatingPropertiesPropertyWidget::GetClassProperty() const
```

Границы Ctags · строки 34–34

```
34 Возвращает ClassProperty
```

<a id="sym-244735"></a>

## SFloatingPropertiesPropertyWidget::GetPropertyNameWidgetWidth

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 36 · prototype

```
float SFloatingPropertiesPropertyWidget::GetPropertyNameWidgetWidth() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244716)

<a id="sym-244736"></a>

## SFloatingPropertiesPropertyWidget::GetPropertyValueWidgetWidth

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 38 · prototype

```
float SFloatingPropertiesPropertyWidget::GetPropertyValueWidgetWidth() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244717)

<a id="sym-244737"></a>

## SFloatingPropertiesPropertyWidget::SetPropertyNameOverrideSize

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 40 · function

```
void SFloatingPropertiesPropertyWidget::SetPropertyNameOverrideSize(FOptionalSize InSize)
```

Выполняет присваивание PropertyNameOverrideSize из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в PropertyNameOverrideSize значение InSize
```

<a id="sym-244738"></a>

## SFloatingPropertiesPropertyWidget::SetPropertyValueOverrideSize

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 42 · function

```
void SFloatingPropertiesPropertyWidget::SetPropertyValueOverrideSize(FOptionalSize InSize)
```

Выполняет присваивание PropertyValueOverrideSize из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в PropertyValueOverrideSize значение InSize
```

<a id="sym-244739"></a>

## SFloatingPropertiesPropertyWidget::GetAbsolutePropertySize

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 44 · prototype

```
FVector2f SFloatingPropertiesPropertyWidget::GetAbsolutePropertySize() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244719)

<a id="sym-244740"></a>

## SFloatingPropertiesPropertyWidget::SaveConfig

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 46 · prototype

```
void SFloatingPropertiesPropertyWidget::SaveConfig()
```

[Разбор связанной реализации](symbols-0245.md#sym-244720)

<a id="sym-244741"></a>

## SFloatingPropertiesPropertyWidget::GetSavedValues

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 65 · prototype

```
FFloatingPropertiesClassProperties * SFloatingPropertiesPropertyWidget::GetSavedValues(bool bInEnsure) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244718)

<a id="sym-244742"></a>

## SFloatingPropertiesPropertyWidget::GetPropertyNameOverrideSize

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 67 · function

```
FOptionalSize SFloatingPropertiesPropertyWidget::GetPropertyNameOverrideSize() const
```

AST · строки 67–67

```
67 Возвращает PropertyNameOverrideSize
```

<a id="sym-244743"></a>

## SFloatingPropertiesPropertyWidget::GetPropertyValueOverrideSize

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 69 · function

```
FOptionalSize SFloatingPropertiesPropertyWidget::GetPropertyValueOverrideSize() const
```

AST · строки 69–69

```
69 Возвращает PropertyValueOverrideSize
```

<a id="sym-244744"></a>

## SFloatingPropertiesPropertyWidget::AddSavedValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 71 · prototype

```
void SFloatingPropertiesPropertyWidget::AddSavedValue()
```

[Разбор связанной реализации](symbols-0245.md#sym-244721)

<a id="sym-244745"></a>

## SFloatingPropertiesPropertyWidget::AddSavedValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 73 · prototype

```
void SFloatingPropertiesPropertyWidget::AddSavedValue(const FString & InValueName)
```

[Разбор связанной реализации](symbols-0245.md#sym-244722)

<a id="sym-244746"></a>

## SFloatingPropertiesPropertyWidget::ApplySavedValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 75 · prototype

```
void SFloatingPropertiesPropertyWidget::ApplySavedValue(FString InValueName)
```

[Разбор связанной реализации](symbols-0245.md#sym-244723)

<a id="sym-244747"></a>

## SFloatingPropertiesPropertyWidget::IsValueActive

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 77 · prototype

```
bool SFloatingPropertiesPropertyWidget::IsValueActive(FString InValueName) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244724)

<a id="sym-244748"></a>

## SFloatingPropertiesPropertyWidget::CanSaveValue

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 79 · prototype

```
bool SFloatingPropertiesPropertyWidget::CanSaveValue(FString InValue) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244726)

<a id="sym-244749"></a>

## SFloatingPropertiesPropertyWidget::RemoveAllValues

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 81 · prototype

```
void SFloatingPropertiesPropertyWidget::RemoveAllValues()
```

[Разбор связанной реализации](symbols-0245.md#sym-244725)

<a id="sym-244750"></a>

## SFloatingPropertiesPropertyWidget::OnPropertyButtonClicked

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 83 · prototype

```
FReply SFloatingPropertiesPropertyWidget::OnPropertyButtonClicked()
```

[Разбор связанной реализации](symbols-0245.md#sym-244727)

<a id="sym-244751"></a>

## SFloatingPropertiesPropertyWidget::MakePropertyMenu

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesPropertyWidget.h, строка 85 · prototype

```
TSharedRef<SWidget> SFloatingPropertiesPropertyWidget::MakePropertyMenu()
```

[Разбор связанной реализации](symbols-0245.md#sym-244728)

<a id="sym-244752"></a>

## UE::FloatingProperties::Private::HomogenizeStackWidth

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 22 · function

```
void UE::FloatingProperties::Private::HomogenizeStackWidth(TSharedRef<FFloatingPropertiesPropertyNode> InNode)
```

AST · строки 22–90

```
24 Объявляет — TArray<TSharedRef<FFloatingPropertiesPropertyNode>> StackNodes = InNode->GetNodeStack();
26 Объявляет — float MaxNameWidth = -1.f;
28 Объявляет — float MaxValueWidth = -1.f;
30 Перебор — for (const TSharedRef<FFloatingPropertiesPropertyNode>& StackNode : StackNodes)
32   Объявляет — TSharedRef<SFloatingPropertiesPropertyWidget> AttachedWidget = StackNode->GetPropertyWidget();
33   Объявляет — bool bAllowNarrowWidget = false;
35   Если (TSharedPtr<IPropertyHandle> PropertyHandle = AttachedWidget->GetPropertyHandle())
37     Если (FProperty* Property = PropertyHandle->GetProperty())
45       Если (Property->IsA<FBoolProperty>())
47         Записывает в bAllowNarrowWidget значение true
51       Иначе
51         Если (Property->IsA<FStructProperty>())
53           Записывает в bAllowNarrowWidget значение true
58   Объявляет — const float NameWidth = AttachedWidget->GetPropertyNameWidgetWidth();
59   Объявляет — float ValueWidth = AttachedWidget->GetPropertyValueWidgetWidth();
61   Если (!bAllowNarrowWidget)
63     Записывает в ValueWidth значение FMath::Max(ValueWidth, MinPropertyValueWidth)
66   Записывает в MaxNameWidth значение FMath::Max(MaxNameWidth, NameWidth)
67   Записывает в MaxValueWidth значение FMath::Max(MaxValueWidth, ValueWidth)
70 Перебор — for (const TSharedRef<FFloatingPropertiesPropertyNode>& StackNode : StackNodes)
72   Если (MaxNameWidth > 0.f)
74     Вызывает StackNode->GetPropertyWidget()->SetPropertyNameOverrideSize(FOptionalSize(MaxNameWidth))
76   Иначе
78     Вызывает StackNode->GetPropertyWidget()->SetPropertyNameOverrideSize(FOptionalSize())
81   Если (MaxValueWidth > 0.f)
83     Вызывает StackNode->GetPropertyWidget()->SetPropertyValueOverrideSize(FOptionalSize(MaxValueWidth))
85   Иначе
87     Вызывает StackNode->GetPropertyWidget()->SetPropertyValueOverrideSize(FOptionalSize())
```

<a id="sym-244753"></a>

## SFloatingPropertiesViewportWidget::PrivateRegisterAttributes

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 93 · function

```
void SFloatingPropertiesViewportWidget::PrivateRegisterAttributes(FSlateAttributeInitializer & InInitializer)
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-244754"></a>

## SFloatingPropertiesViewportWidget::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 97 · function

```
void SFloatingPropertiesViewportWidget::Construct(const FArguments & InArgs)
```

AST · строки 97–122

```
99 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
101 Записывает в Properties значение MakeShared<FloatingPropertiesPropertyNodeContainer>(SharedThis(this))
103 Операция — ChildSlot [ SNew(SBox) .Padding(2.f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) .Visibility_Lambda([IsVisibleCallback = InArgs._IsVisible]() { const bool bIsVisible = IsVisibleCallback.IsBound() ? IsVisibleCallback.Execute() : true; return bIsVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; }) [ SAssignNew(FieldContainer, SCanvas) .Visibility(EVisibility::SelfHitTestInvisible) ] ]
121 Вызывает Reset()
```

<a id="sym-244755"></a>

## SFloatingPropertiesViewportWidget::Construct::__anonbb1fc80c0102

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 110 · function

```
SFloatingPropertiesViewportWidget::Construct::__anonbb1fc80c0102()
```

Лямбда AST · строки 110–114

```
109 Захват лямбды — [IsVisibleCallback = InArgs._IsVisible]
111 Объявляет — const bool bIsVisible = IsVisibleCallback.IsBound() ? IsVisibleCallback.Execute() : true;
113 Возвращает bIsVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-244756"></a>

## SFloatingPropertiesViewportWidget::BuildWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 124 · function

```
void SFloatingPropertiesViewportWidget::BuildWidget(AActor * InSelectedActor,const FFloatingPropertiesPropertyList & InActorProperties,UActorComponent * InSelectedComponent,const FFloatingPropertiesPropertyList & InComponentProperties)
```

AST · строки 124–245

```
127 Вызывает Reset()
129 Объявляет — const bool bValidActor = IsValid(InSelectedActor);
130 Объявляет — const bool bValidComponent = IsValid(InSelectedComponent);
132 Если (!bValidActor && !bValidComponent)
134   Завершает вызов без значения
138 Объявляет — TArray<FFloatingPropertiesPropertyTypes> PropertyList;
140 Если (bValidActor)
142   Вызывает PropertyList.Append(InActorProperties.Properties)
145 Если (bValidComponent)
147   Вызывает PropertyList.Append(InComponentProperties.Properties)
150 Вызывает Properties->Reserve(PropertyList.Num())
152 Объявляет — TMap<FFloatingPropertiesClassProperty, TSharedRef<FFloatingPropertiesPropertyNode>> ClassPropertyToNode;
153 Вызывает ClassPropertyToNode.Reserve(PropertyList.Num())
156 Перебор — for (const FFloatingPropertiesPropertyTypes& Property : PropertyList)
158   Если (!Property.Property || !Property.PropertyHandle.IsValid() || Property.PropertyHandle->GetNumOuterObjects() == 0)
160     Переходит к следующей итерации — continue;
163   Объявляет — TSharedRef<SFloatingPropertiesPropertyWidget> NewWidget = SNew(SFloatingPropertiesPropertyWidget, SharedThis(this), Property);
166   Объявляет — TSharedRef<FFloatingPropertiesPropertyNode> Node = Properties->AddWidget(NewWidget);
168   Объявляет — FFloatingPropertiesClassProperty ClassProperty = Node->GetPropertyWidget()->GetClassProperty();
170   Вызывает ClassPropertyToNode.Add(ClassProperty, Node)
172   Операция — FieldContainer->AddSlot() .Size(this, &SFloatingPropertiesViewportWidget::GetNodeSize, Node->GetPropertyWidget().ToWeakPtr()) .Position(this, &SFloatingPropertiesViewportWidget::GetNodePosition, Node.ToWeakPtr()) [ Node->GetPropertyWidget() ]
181 Объявляет — const UFloatingPropertiesSettings* FloatingPropertiesSettings = GetDefault<UFloatingPropertiesSettings>();
183 Перебор — for (const TSharedRef<FFloatingPropertiesPropertyNode>& Node : Properties->GetNodes())
185   Объявляет — FFloatingPropertiesClassProperty ClassProperty = Node->GetPropertyWidget()->GetClassProperty();
187   Если (const FFloatingPropertiesClassPropertyPosition* SavedPropertyPosition = FloatingPropertiesSettings->PropertyPositions.Find(ClassProperty))
189     Вызывает Node->SetPropertyPositionDirect(*SavedPropertyPosition)
192   Если (const FFloatingPropertiesClassPropertyAnchor* SavedPropertyAnchor = FloatingPropertiesSettings->PropertyAnchors.Find(ClassProperty))
194     Если (SavedPropertyAnchor->ParentProperty.IsValid())
196       Если (const TSharedRef<FFloatingPropertiesPropertyNode>* ParentNode = ClassPropertyToNode.Find(SavedPropertyAnchor->ParentProperty))
198         Если (!Node->HasSibling(*ParentNode))
200           Вызывает Node->SetParent((*ParentNode)->GetStackLeafMostNode())
204       Если (const TSharedRef<FFloatingPropertiesPropertyNode>* ChildNode = ClassPropertyToNode.Find(SavedPropertyAnchor->ChildProperty))
206         Если (!Node->HasSibling(*ChildNode))
208           Вызывает Node->SetChild((*ChildNode)->GetStackRootNode())
216 Объявляет — TArray<TSharedRef<FFloatingPropertiesPropertyNode>> UnpositionedProperties;
217 Вызывает UnpositionedProperties.Reserve(Properties->GetNodes().Num())
219 Перебор — for (const TSharedRef<FFloatingPropertiesPropertyNode>& Node : Properties->GetNodes())
221   Если (!Node->HasParent() && Node->GetPropertyPosition().OnDefaultStack())
223     Вызывает UnpositionedProperties.Add(Node)
227 Если (UnpositionedProperties.Num() > 1)
229   Объявляет — TSharedPtr<FFloatingPropertiesPropertyNode> PreviousNode;
231   Цикл — for (int32 Index = 0; Index < UnpositionedProperties.Num(); ++Index)
233     Объявляет — TSharedRef<FFloatingPropertiesPropertyNode> Node = UnpositionedProperties[Index];
235     Если (PreviousNode.IsValid())
237       Вызывает Node->SetParent(PreviousNode.ToSharedRef())
240     Записывает в PreviousNode значение Node
```

<a id="sym-244757"></a>

## SFloatingPropertiesViewportWidget::AsWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 247 · function

```
TSharedRef<SWidget> SFloatingPropertiesViewportWidget::AsWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает SharedThis(this)
```

<a id="sym-244758"></a>

## SFloatingPropertiesViewportWidget::GetDraggableArea

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 252 · function

```
FVector2f SFloatingPropertiesViewportWidget::GetDraggableArea() const
```

AST · строки 252–259

```
254 Объявляет — static const FVector2f BorderArea = FVector2f(4.f, 4.f);
256 Объявляет — const FGeometry& Geometry = GetTickSpaceGeometry();
258 Возвращает Geometry.GetAbsoluteSize() - BorderArea
```

<a id="sym-244759"></a>

## SFloatingPropertiesViewportWidget::OnArrangeChildren

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 261 · function

```
void SFloatingPropertiesViewportWidget::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 261–274

```
263 Вызывает SCompoundWidget::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
265 Если (!FMath::IsNearlyZero(GetTickSpaceGeometry().GetLocalSize().X))
267   Вызывает CheckForViewportSizeChange(AllottedGeometry.GetLocalSize())
269   Если (EnsurePositions(/* bInInvalidate */ !bInitialPositionsSet))
271     Записывает в bInitialPositionsSet значение true
```

<a id="sym-244760"></a>

## SFloatingPropertiesViewportWidget::OnPropertyDragUpdate

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 276 · function

```
void SFloatingPropertiesViewportWidget::OnPropertyDragUpdate(TSharedRef<SFloatingPropertiesPropertyWidget> InPropertyWidget,const FVector2f & InMouseToWidgetDelta,const FVector2f & InMouseStartPosition,const FVector2f & InMouseCurrentPosition)
```

AST · строки 276–475

```
279 Объявляет — TSharedPtr<FFloatingPropertiesPropertyNode> DraggedNodePtr = Properties->FindNodeForWidget(InPropertyWidget);
281 Если (!DraggedNodePtr.IsValid())
283   Завершает вызов без значения
286 Объявляет — TSharedRef<FFloatingPropertiesPropertyNode> DraggedNode = DraggedNodePtr.ToSharedRef();
288 Объявляет — const FVector2f DraggableArea = GetDraggableArea();
289 Объявляет — constexpr float MinAxisValue = UE_SMALL_NUMBER;
291 Если (DraggableArea.X < MinAxisValue || DraggableArea.Y < MinAxisValue)
293   Завершает вызов без значения
296 Объявляет — using namespace UE::FloatingProperties::Private;
299 Объявляет — const FVector2f DragAreaPosition = GetTickSpaceGeometry().GetAbsolutePosition();
300 Объявляет — const FVector2f DraggedToMousePosition = InMouseCurrentPosition - InMouseToWidgetDelta;
301 Объявляет — const FVector2f DraggedNodeStackSize = DraggedNode->GetStackSize();
303 Объявляет — FFloatingPropertiesSnapMetrics DraggedNodeMetrics[2] = { { DraggedNode, DraggedToMousePosition, 0.f, EFloatingPropertiesSnapType::AttachAsChild }, { DraggedNode, DraggedToMousePosition + FVector2f(0.f, DraggedNodeStackSize.Y), 0.f, EFloatingPropertiesSnapType::AttachAsParent } };
319 Объявляет — const bool bIsolateProperty = FSlateApplication::Get().GetModifierKeys().IsAltDown();
321 Если (bIsolateProperty)
323   Вызывает DraggedNode->RemoveFromStack()
324   Вызывает DraggedNode->SetPropertyPosition(DraggableArea, DraggedNodeMetrics[FFloatingPropertiesSnapMetrics::TopLeft].Position - DragAreaPosition)
325   Вызывает HomogenizeStackWidth(DraggedNode)
326   Завершает вызов без значения
329 Объявляет — TSharedPtr<FFloatingPropertiesPropertyNode> CurrentParent = DraggedNode->GetParent();
332 Если (CurrentParent.IsValid())
334   Объявляет — const FVector2f OriginalParentSnapPoint = FFloatingPropertiesSnapMetrics::GetSnapPosition( CurrentParent.ToSharedRef(), EFloatingPropertiesSnapType::AttachAsParent );
339   Объявляет — const float DistanceFromParentSq = (DraggedNodeMetrics[FFloatingPropertiesSnapMetrics::TopLeft].Position - OriginalParentSnapPoint).SizeSquared();
341   Если (DistanceFromParentSq < FFloatingPropertiesSnapMetrics::SnapBreakDistanceSq)
343     Завершает вызов без значения
347 Объявляет — TSet<TSharedRef<FFloatingPropertiesPropertyNode>> DraggedStackSet(DraggedNode->GetNodeStack());
349 Объявляет — TArray<FFloatingPropertiesSnapMetrics> SnapMetrics;
350 Вызывает SnapMetrics.Reserve((Properties->GetNodes().Num() - 1) * 2)
353 Перебор — for (const TSharedRef<FFloatingPropertiesPropertyNode>& Node : Properties->GetNodes())
356   Если (DraggedStackSet.Contains(Node))
358     Переходит к следующей итерации — continue;
362   Если (!Node->HasChild())
364     Вызывает SnapMetrics.Add(FFloatingPropertiesSnapMetrics::Make( Node, DraggedNodeMetrics[FFloatingPropertiesSnapMetrics::TopLeft].Position, EFloatingPropertiesSnapType::AttachAsParent ))
372   Если (!Node->HasParent())
374     Вызывает SnapMetrics.Add(FFloatingPropertiesSnapMetrics::Make( Node, DraggedNodeMetrics[FFloatingPropertiesSnapMetrics::BottomLeft].Position, EFloatingPropertiesSnapType::AttachAsChild ))
383 Объявляет — int32 ClosestMetricsIndex = INDEX_NONE;
385 Цикл — for (int32 Index = 0; Index < SnapMetrics.Num(); ++Index)
387   Объявляет — const FFloatingPropertiesSnapMetrics& SnapMetric = SnapMetrics[Index];
389   Если (SnapMetric.DistanceSq < FFloatingPropertiesSnapMetrics::SnapDistanceSq && (ClosestMetricsIndex == INDEX_NONE || SnapMetric.DistanceSq < SnapMetrics[ClosestMetricsIndex].DistanceSq))
392     Записывает в ClosestMetricsIndex значение Index
397 Объявляет — TSharedPtr<FFloatingPropertiesPropertyNode> NewParent;
398 Объявляет — TSharedPtr<FFloatingPropertiesPropertyNode> NewChild;
399 Объявляет — bool bNodeRelationshipChanged = false;
401 Если (ClosestMetricsIndex != INDEX_NONE)
403   Объявляет — FFloatingPropertiesSnapMetrics& SnapMetric = SnapMetrics[ClosestMetricsIndex];
405   Выбор ветви — switch (SnapMetric.AttachType)
407     Ветка EFloatingPropertiesSnapType::AttachAsParent
408       Записывает в NewParent значение SnapMetric.Node
409       Выходит из ближайшего цикла или switch — break;
411     Ветка EFloatingPropertiesSnapType::AttachAsChild
412       Записывает в NewChild значение SnapMetric.Node
413       Выходит из ближайшего цикла или switch — break;
418 Если (CurrentParent != NewParent)
420   Записывает в bNodeRelationshipChanged значение true
422   Если (CurrentParent.IsValid())
425     Вызывает DraggedNode->RemoveParent()
428     Вызывает HomogenizeStackWidth(CurrentParent.ToSharedRef())
431   Если (NewParent.IsValid())
434     Если (TSharedPtr<FFloatingPropertiesPropertyNode> NewParentOldChild = NewParent->RemoveChild())
436       Вызывает HomogenizeStackWidth(NewParentOldChild.ToSharedRef())
440     Вызывает DraggedNode->SetParent(NewParent.ToSharedRef())
445 Если (NewChild.IsValid())
447   Записывает в bNodeRelationshipChanged значение true
450   Если (TSharedPtr<FFloatingPropertiesPropertyNode> NewChildOldParent = NewChild->RemoveParent())
452     Вызывает HomogenizeStackWidth(NewChildOldParent.ToSharedRef())
455   Вызывает DraggedNode->GetStackLeafMostNode()->SetChild(NewChild.ToSharedRef())
459 Если (!DraggedNode->HasParent())
462   Объявляет — const FVector2f AvailableDraggableArea = DraggableArea - DraggedNode->GetStackSize();
463   Объявляет — FVector2f DraggedToPosition = DraggedNodeMetrics[FFloatingPropertiesSnapMetrics::TopLeft].Position - DragAreaPosition;
465   Вызывает FFloatingPropertiesSnapMetrics::SnapToDraggableArea(AvailableDraggableArea, DraggedToPosition)
467   Вызывает DraggedNode->SetPropertyPosition(DraggableArea, DraggedToPosition)
471 Если (bNodeRelationshipChanged)
473   Вызывает HomogenizeStackWidth(DraggedNode)
```

<a id="sym-244761"></a>

## SFloatingPropertiesViewportWidget::OnPropertyDragComplete

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 477 · function

```
void SFloatingPropertiesViewportWidget::OnPropertyDragComplete(TSharedRef<SFloatingPropertiesPropertyWidget> InPropertyWidget)
```

Передаёт управление InPropertyWidget->SaveConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 477–480

```
479 Вызывает InPropertyWidget->SaveConfig()
```

<a id="sym-244762"></a>

## SFloatingPropertiesViewportWidget::Reset

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 482 · function

```
void SFloatingPropertiesViewportWidget::Reset()
```

AST · строки 482–487

```
484 Записывает в bInitialPositionsSet значение false
485 Вызывает Properties->Empty()
486 Вызывает FieldContainer->ClearChildren()
```

<a id="sym-244763"></a>

## SFloatingPropertiesViewportWidget::CheckForViewportSizeChange

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 489 · function

```
void SFloatingPropertiesViewportWidget::CheckForViewportSizeChange(const FVector2f & InViewportSize) const
```

AST · строки 489–501

```
491 Объявляет — const FIntPoint CurrentRenderSize = { FMath::RoundToInt(InViewportSize.X), FMath::RoundToInt(InViewportSize.Y) };
496 Если (CurrentRenderSize != LastRenderSize)
498   Вызывает Properties->InvalidateAllPositions()
499   Записывает в LastRenderSize значение CurrentRenderSize
```

<a id="sym-244764"></a>

## SFloatingPropertiesViewportWidget::EnsurePositions

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 503 · function

```
bool SFloatingPropertiesViewportWidget::EnsurePositions(bool bInInvalidate) const
```

AST · строки 503–527

```
505 Объявляет — using namespace UE::FloatingProperties::Private;
507 Перебор — for (const TSharedRef<FFloatingPropertiesPropertyNode>& Node : Properties->GetNodes())
509   Если (!Node->HasParent())
511     Выбор ветви — switch (Node->UpdateStackPositions(bInInvalidate))
513       Ветка EFloatingPropertiesUpdateResult::Failed
514         Возвращает false
516       Ветка EFloatingPropertiesUpdateResult::AlreadyUpToDate
517         Выходит из ближайшего цикла или switch — break;
519       Ветка EFloatingPropertiesUpdateResult::Updated
520         Вызывает HomogenizeStackWidth(Node)
521         Выходит из ближайшего цикла или switch — break;
526 Возвращает true
```

<a id="sym-244765"></a>

## SFloatingPropertiesViewportWidget::GetNodeSize

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 529 · function

```
FVector2D SFloatingPropertiesViewportWidget::GetNodeSize(TWeakPtr<SFloatingPropertiesPropertyWidget> InNodeWidgetWeak) const
```

AST · строки 529–537

```
531 Если (TSharedPtr<SFloatingPropertiesPropertyWidget> Widget = InNodeWidgetWeak.Pin())
533   Возвращает Widget->GetDesiredSize()
536 Возвращает FVector2D::ZeroVector
```

<a id="sym-244766"></a>

## SFloatingPropertiesViewportWidget::GetNodePosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.cpp, строка 539 · function

```
FVector2D SFloatingPropertiesViewportWidget::GetNodePosition(TWeakPtr<FFloatingPropertiesPropertyNode> InNodeWeak) const
```

AST · строки 539–555

```
541 Если (TSharedPtr<FFloatingPropertiesPropertyNode> Node = InNodeWeak.Pin())
543   Объявляет — const FGeometry& TickSpaceGeometry = GetTickSpaceGeometry();
544   Объявляет — const FVector2f LocalSize = TickSpaceGeometry.GetAbsoluteSize();
546   Если (LocalSize.IsNearlyZero())
548     Возвращает FVector2D::ZeroVector
551   Возвращает static_cast<FVector2D>(Node->GetCachedPosition() * TickSpaceGeometry.GetLocalSize() / LocalSize)
554 Возвращает FVector2D::ZeroVector
```

<a id="sym-244767"></a>

## SFloatingPropertiesViewportWidget::SLATE_DECLARE_WIDGET

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 22 · function

```
SFloatingPropertiesViewportWidget::SLATE_DECLARE_WIDGET(SFloatingPropertiesViewportWidget,SCompoundWidget)
```

Границы Ctags · строки 22–25

```
25 Пустое тело функции.
```

<a id="sym-244768"></a>

## SFloatingPropertiesViewportWidget::SLATE_EVENT

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 26 · prototype

```
SFloatingPropertiesViewportWidget::SLATE_EVENT(FIsVisibleDelegate,IsVisible)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-244769"></a>

## SFloatingPropertiesViewportWidget::Construct

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 31 · prototype

```
void SFloatingPropertiesViewportWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0245.md#sym-244754)

<a id="sym-244770"></a>

## SFloatingPropertiesViewportWidget::OnArrangeChildren

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 34 · prototype

```
void SFloatingPropertiesViewportWidget::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244759)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-244771"></a>

## SFloatingPropertiesViewportWidget::BuildWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 37 · prototype

```
void SFloatingPropertiesViewportWidget::BuildWidget(AActor * InSelectedActor,const FFloatingPropertiesPropertyList & InActorProperties,UActorComponent * InSelectedComponent,const FFloatingPropertiesPropertyList & InComponentProperties)
```

[Разбор связанной реализации](symbols-0245.md#sym-244756)

<a id="sym-244772"></a>

## SFloatingPropertiesViewportWidget::AsWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 40 · prototype

```
TSharedRef<SWidget> SFloatingPropertiesViewportWidget::AsWidget()
```

[Разбор связанной реализации](symbols-0245.md#sym-244757)

<a id="sym-244773"></a>

## SFloatingPropertiesViewportWidget::GetDraggableArea

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 42 · prototype

```
FVector2f SFloatingPropertiesViewportWidget::GetDraggableArea() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244758)

<a id="sym-244774"></a>

## SFloatingPropertiesViewportWidget::OnPropertyDragUpdate

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 53 · prototype

```
void SFloatingPropertiesViewportWidget::OnPropertyDragUpdate(TSharedRef<SFloatingPropertiesPropertyWidget> InPropertyWidget,const FVector2f & InMouseToWidgetDelta,const FVector2f & InMouseStartPosition,const FVector2f & InMouseCurrentPosition)
```

[Разбор связанной реализации](symbols-0245.md#sym-244760)

Комментарий исходника

```
The bottom of the stack attaches to the top of the closest snap node if it's above the node.

The top of the stack attaches to the bottom of the closest snap node if it's below the node.

Attaching to the bottom of another stack is temporary. If the node continues to be dragged, after
SnapBreakDistanceSq from the snapped-to node, it will break off the stack it attached to and
continue to be dragged.
```

<a id="sym-244775"></a>

## SFloatingPropertiesViewportWidget::OnPropertyDragComplete

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 56 · prototype

```
void SFloatingPropertiesViewportWidget::OnPropertyDragComplete(TSharedRef<SFloatingPropertiesPropertyWidget> InPropertyWidget)
```

[Разбор связанной реализации](symbols-0245.md#sym-244761)

<a id="sym-244776"></a>

## SFloatingPropertiesViewportWidget::Reset

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 67 · prototype

```
void SFloatingPropertiesViewportWidget::Reset()
```

[Разбор связанной реализации](symbols-0245.md#sym-244762)

<a id="sym-244777"></a>

## SFloatingPropertiesViewportWidget::CheckForViewportSizeChange

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 69 · prototype

```
void SFloatingPropertiesViewportWidget::CheckForViewportSizeChange(const FVector2f & InViewportSize) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244763)

<a id="sym-244778"></a>

## SFloatingPropertiesViewportWidget::EnsurePositions

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 71 · prototype

```
bool SFloatingPropertiesViewportWidget::EnsurePositions(bool bInInvalidate) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244764)

<a id="sym-244779"></a>

## SFloatingPropertiesViewportWidget::GetNodeSize

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 73 · prototype

```
FVector2D SFloatingPropertiesViewportWidget::GetNodeSize(TWeakPtr<SFloatingPropertiesPropertyWidget> InNodeWidgetWeak) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244765)

<a id="sym-244780"></a>

## SFloatingPropertiesViewportWidget::GetNodePosition

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Private/Widgets/SFloatingPropertiesViewportWidget.h, строка 75 · prototype

```
FVector2D SFloatingPropertiesViewportWidget::GetNodePosition(TWeakPtr<FFloatingPropertiesPropertyNode> InNodeWeak) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244766)

<a id="sym-244781"></a>

## FFloatingPropertiesPropertyTypes::~FFloatingPropertiesPropertyTypes

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 28 · function

```
FFloatingPropertiesPropertyTypes::~FFloatingPropertiesPropertyTypes()
```

AST · строки 28–32

```
30 Вызывает PropertyHandle.Reset()
31 Вызывает TreeNode.Reset()
```

<a id="sym-244782"></a>

## FFloatingPropertiesPropertyList::~FFloatingPropertiesPropertyList

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 40 · function

```
FFloatingPropertiesPropertyList::~FFloatingPropertiesPropertyList()
```

AST · строки 40–44

```
42 Вызывает Properties.Empty()
43 Вызывает Generator.Reset()
```

<a id="sym-244783"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 47 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FIsVisibleDelegate)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsVisibleDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-244784"></a>

## FFloatingPropertiesWidgetController::FFloatingPropertiesWidgetController

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 52 · prototype

```
FFloatingPropertiesWidgetController::FFloatingPropertiesWidgetController(TSharedRef<IFloatingPropertiesDataProvider> InDataProvider)
```

[Разбор связанной реализации](symbols-0245.md#sym-244559)

<a id="sym-244785"></a>

## FFloatingPropertiesWidgetController::~FFloatingPropertiesWidgetController

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 54 · prototype

```
FFloatingPropertiesWidgetController::~FFloatingPropertiesWidgetController()
```

[Разбор связанной реализации](symbols-0245.md#sym-244560)

<a id="sym-244786"></a>

## FFloatingPropertiesWidgetController::Init

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 56 · prototype

```
void FFloatingPropertiesWidgetController::Init()
```

[Разбор связанной реализации](symbols-0245.md#sym-244561)

<a id="sym-244787"></a>

## FFloatingPropertiesWidgetController::CreateWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 69 · prototype

```
TSharedRef<SFloatingPropertiesViewportWidget> FFloatingPropertiesWidgetController::CreateWidget(FIsVisibleDelegate InVisibilityCallback)
```

[Разбор связанной реализации](symbols-0245.md#sym-244571)

<a id="sym-244788"></a>

## FFloatingPropertiesWidgetController::UpdatePropertiesForObject

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 71 · prototype

```
void FFloatingPropertiesWidgetController::UpdatePropertiesForObject(UObject * InObject,FFloatingPropertiesPropertyList & OutPropertyList)
```

[Разбор связанной реализации](symbols-0245.md#sym-244570)

<a id="sym-244789"></a>

## FFloatingPropertiesWidgetController::RebuildWidgets

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 73 · prototype

```
void FFloatingPropertiesWidgetController::RebuildWidgets(const FFloatingPropertiesPropertyList & InActorProperties,const FFloatingPropertiesPropertyList & InComponentProperties)
```

[Разбор связанной реализации](symbols-0245.md#sym-244572)

<a id="sym-244790"></a>

## FFloatingPropertiesWidgetController::RemoveWidgets

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 75 · prototype

```
void FFloatingPropertiesWidgetController::RemoveWidgets()
```

[Разбор связанной реализации](symbols-0245.md#sym-244566)

<a id="sym-244791"></a>

## FFloatingPropertiesWidgetController::OnViewportChange

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 77 · prototype

```
void FFloatingPropertiesWidgetController::OnViewportChange()
```

[Разбор связанной реализации](symbols-0245.md#sym-244562)

<a id="sym-244792"></a>

## FFloatingPropertiesWidgetController::RegisterSelectionChanged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 79 · prototype

```
void FFloatingPropertiesWidgetController::RegisterSelectionChanged()
```

[Разбор связанной реализации](symbols-0245.md#sym-244564)

<a id="sym-244793"></a>

## FFloatingPropertiesWidgetController::UnregisterSelectionChanged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 81 · prototype

```
void FFloatingPropertiesWidgetController::UnregisterSelectionChanged()
```

[Разбор связанной реализации](symbols-0245.md#sym-244565)

<a id="sym-244794"></a>

## FFloatingPropertiesWidgetController::OnSelectionChange

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 83 · prototype

```
void FFloatingPropertiesWidgetController::OnSelectionChange(const UTypedElementSelectionSet * InSelectionSet)
```

[Разбор связанной реализации](symbols-0245.md#sym-244567)

<a id="sym-244795"></a>

## FFloatingPropertiesWidgetController::OnSelectionChange

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 85 · prototype

```
void FFloatingPropertiesWidgetController::OnSelectionChange()
```

[Разбор связанной реализации](symbols-0245.md#sym-244568)

<a id="sym-244796"></a>

## FFloatingPropertiesWidgetController::OnSelectionChange

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/FloatingPropertiesWidgetController.h, строка 87 · prototype

```
void FFloatingPropertiesWidgetController::OnSelectionChange(UWorld * InWorld,USelection * InActorSelection,USelection * InComponentSelection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244569)

<a id="sym-244797"></a>

## IFloatingPropertiesDataProvider::GetWidgetContainers

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/IFloatingPropertiesDataProvider.h, строка 17 · prototype

```
TArray<TSharedRef<IFloatingPropertiesWidgetContainer>> IFloatingPropertiesDataProvider::GetWidgetContainers()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-244798"></a>

## IFloatingPropertiesDataProvider::GetActorSelection

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/IFloatingPropertiesDataProvider.h, строка 19 · prototype

```
USelection * IFloatingPropertiesDataProvider::GetActorSelection() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-244799"></a>

## IFloatingPropertiesDataProvider::GetComponentSelection

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/IFloatingPropertiesDataProvider.h, строка 21 · prototype

```
USelection * IFloatingPropertiesDataProvider::GetComponentSelection() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-244800"></a>

## IFloatingPropertiesDataProvider::GetWorld

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/IFloatingPropertiesDataProvider.h, строка 23 · prototype

```
UWorld * IFloatingPropertiesDataProvider::GetWorld() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-244801"></a>

## IFloatingPropertiesDataProvider::IsWidgetVisibleInContainer

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/IFloatingPropertiesDataProvider.h, строка 25 · prototype

```
bool IFloatingPropertiesDataProvider::IsWidgetVisibleInContainer(TSharedRef<IFloatingPropertiesWidgetContainer> InContainer) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-244802"></a>

## IFloatingPropertiesWidgetContainer::GetWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/IFloatingPropertiesWidgetContainer.h, строка 13 · function

```
TSharedPtr<SFloatingPropertiesViewportWidget> IFloatingPropertiesWidgetContainer::GetWidget() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 13–13

```
13 Возвращает nullptr
```

<a id="sym-244803"></a>

## IFloatingPropertiesWidgetContainer::SetWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/IFloatingPropertiesWidgetContainer.h, строка 16 · prototype

```
bool IFloatingPropertiesWidgetContainer::SetWidget(TSharedRef<SFloatingPropertiesViewportWidget> InWidget)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-244804"></a>

## IFloatingPropertiesWidgetContainer::RemoveWidget

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/IFloatingPropertiesWidgetContainer.h, строка 19 · prototype

```
bool IFloatingPropertiesWidgetContainer::RemoveWidget()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-244805"></a>

## IFloatingPropertiesWidgetContainer::IsValid

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/Data/IFloatingPropertiesWidgetContainer.h, строка 22 · prototype

```
bool IFloatingPropertiesWidgetContainer::IsValid() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-244806"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFloatingProperties,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-244807"></a>

## FFloatingPropertiesModule::Get

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 27 · prototype

```
FFloatingPropertiesModule & FFloatingPropertiesModule::Get()
```

[Разбор связанной реализации](symbols-0245.md#sym-244578)

<a id="sym-244808"></a>

## FFloatingPropertiesModule::StartupModule

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 30 · prototype

```
void FFloatingPropertiesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0245.md#sym-244579)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-244809"></a>

## FFloatingPropertiesModule::ShutdownModule

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 31 · prototype

```
void FFloatingPropertiesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0245.md#sym-244580)

<a id="sym-244810"></a>

## FFloatingPropertiesModule::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 34 · prototype

```
FFloatingPropertiesModule::DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<SWidget>,FCreateStructPropertyValueWidgetDelegate,TSharedRef<IPropertyHandle>)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FCreateStructPropertyValueWidgetDelegate,TSharedRef<IPropertyHandle>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-244811"></a>

## FFloatingPropertiesModule::RegiserStructPropertyValueWidgetDelegate

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 36 · prototype

```
void FFloatingPropertiesModule::RegiserStructPropertyValueWidgetDelegate(UScriptStruct * InStruct,FCreateStructPropertyValueWidgetDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0245.md#sym-244581)

<a id="sym-244812"></a>

## FFloatingPropertiesModule::GetStructPropertyValueWidgetDelegate

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 38 · prototype

```
const FCreateStructPropertyValueWidgetDelegate * FFloatingPropertiesModule::GetStructPropertyValueWidgetDelegate(UScriptStruct * InStruct) const
```

Реализация для этой записи пока не установлена.

<a id="sym-244813"></a>

## FFloatingPropertiesModule::UnregiserStructPropertyValueWidgetDelegate

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 40 · prototype

```
void FFloatingPropertiesModule::UnregiserStructPropertyValueWidgetDelegate(UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0245.md#sym-244583)

<a id="sym-244814"></a>

## FFloatingPropertiesModule::OnLevelEditorCreated

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 46 · prototype

```
void FFloatingPropertiesModule::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

[Разбор связанной реализации](symbols-0245.md#sym-244584)

<a id="sym-244815"></a>

## FFloatingPropertiesModule::CreateLevelEditorWidgetController

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 48 · prototype

```
void FFloatingPropertiesModule::CreateLevelEditorWidgetController(TSharedPtr<ILevelEditor> InLevelEditor)
```

[Разбор связанной реализации](symbols-0245.md#sym-244585)

<a id="sym-244816"></a>

## FFloatingPropertiesModule::DestroyLevelEditorWidgetController

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 50 · prototype

```
void FFloatingPropertiesModule::DestroyLevelEditorWidgetController()
```

[Разбор связанной реализации](symbols-0245.md#sym-244586)

<a id="sym-244817"></a>

## FFloatingPropertiesModule::OnSettingsChanged

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 52 · prototype

```
void FFloatingPropertiesModule::OnSettingsChanged(const UFloatingPropertiesSettings * InSettings,FName InSetting)
```

[Разбор связанной реализации](symbols-0245.md#sym-244587)

<a id="sym-244818"></a>

## FFloatingPropertiesModule::AddDefaultStructPropertyValueWidgetDelegates

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 54 · prototype

```
void FFloatingPropertiesModule::AddDefaultStructPropertyValueWidgetDelegates()
```

[Разбор связанной реализации](symbols-0245.md#sym-244588)

<a id="sym-244819"></a>

## FFloatingPropertiesModule::OnEnginePreExit

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesModule.h, строка 56 · prototype

```
void FFloatingPropertiesModule::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0245.md#sym-244589)

<a id="sym-244820"></a>

## FFloatingPropertiesClassProperty::operator ==

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesSettings.h, строка 28 · function

```
bool FFloatingPropertiesClassProperty::operator ==(const FFloatingPropertiesClassProperty & InOther) const
```

AST · строки 28–31

```
30 Возвращает Class == InOther.Class && PropertyPath.Equals(InOther.PropertyPath)
```

<a id="sym-244821"></a>

## FFloatingPropertiesClassProperty::IsValid

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesSettings.h, строка 33 · function

```
bool FFloatingPropertiesClassProperty::IsValid() const
```

AST · строки 33–36

```
35 Возвращает Class.IsValid() && !PropertyPath.IsEmpty()
```

<a id="sym-244822"></a>

## FFloatingPropertiesClassProperty::Reset

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesSettings.h, строка 38 · function

```
void FFloatingPropertiesClassProperty::Reset()
```

AST · строки 38–42

```
40 Записывает в Class значение nullptr
41 Записывает в PropertyPath значение ""
```

<a id="sym-244823"></a>

## GetTypeHash

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesSettings.h, строка 44 · function

```
uint32 GetTypeHash(const FFloatingPropertiesClassProperty & InClassProperty)
```

AST · строки 44–47

```
46 Возвращает HashCombineFast(GetTypeHash(InClassProperty.Class), GetTypeHash(InClassProperty.PropertyPath))
```

<a id="sym-244824"></a>

## FFloatingPropertiesClassPropertyPosition::OnDefaultStack

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesSettings.h, строка 76 · prototype

```
bool FFloatingPropertiesClassPropertyPosition::OnDefaultStack() const
```

[Разбор связанной реализации](symbols-0245.md#sym-244590)

<a id="sym-244825"></a>

## UFloatingPropertiesSettings::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesSettings.h, строка 97 · prototype

```
UFloatingPropertiesSettings::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnFloatingPropertiesSettingsChanged,const UFloatingPropertiesSettings *,FName)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFloatingPropertiesSettingsChanged,const UFloatingPropertiesSettings *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-244826"></a>

## UFloatingPropertiesSettings::FindUniqueName

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesSettings.h, строка 100 · prototype

```
FString UFloatingPropertiesSettings::FindUniqueName(const FFloatingPropertiesClassProperties & InPropertyList,const FString & InDefault)
```

[Разбор связанной реализации](symbols-0245.md#sym-244591)

<a id="sym-244827"></a>

## UFloatingPropertiesSettings::UFloatingPropertiesSettings

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesSettings.h, строка 102 · prototype

```
UFloatingPropertiesSettings::UFloatingPropertiesSettings()
```

[Разбор связанной реализации](symbols-0245.md#sym-244592)

<a id="sym-244828"></a>

## UFloatingPropertiesSettings::PostEditChangeProperty

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/Public/FloatingPropertiesSettings.h, строка 117 · prototype

```
void UFloatingPropertiesSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0245.md#sym-244593)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-244829"></a>

## UE::Private::ClusterMagnet::InitializeConnectivity

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 24 · prototype

```
TMap<int32,TSet<int32>> UE::Private::ClusterMagnet::InitializeConnectivity(const TSet<int32> & TopNodes,FGeometryCollection * GeometryCollection,int32 OperatingLevel)
```

[Разбор связанной реализации](symbols-0245.md#sym-244833)

<a id="sym-244830"></a>

## UE::Private::ClusterMagnet::CollectTopNodeConnections

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 25 · prototype

```
void UE::Private::ClusterMagnet::CollectTopNodeConnections(FGeometryCollection * GeometryCollection,int32 Index,int32 OperatingLevel,TSet<int32> & OutConnections)
```

[Разбор связанной реализации](symbols-0245.md#sym-244834)

<a id="sym-244831"></a>

## UE::Private::ClusterMagnet::SeparateClusterMagnets

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 26 · prototype

```
void UE::Private::ClusterMagnet::SeparateClusterMagnets(const TSet<int32> & TopNodes,const TArray<int32> & Selection,const TMap<int32,TSet<int32>> & TopNodeConnectivity,TArray<FClusterMagnet> & OutClusterMagnets,TSet<int32> & OutRemainingPool)
```

[Разбор связанной реализации](symbols-0245.md#sym-244835)

<a id="sym-244832"></a>

## UE::Private::ClusterMagnet::AbsorbClusterNeighbors

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 27 · prototype

```
bool UE::Private::ClusterMagnet::AbsorbClusterNeighbors(const TMap<int32,TSet<int32>> TopNodeConnectivity,FClusterMagnet & OutClusterMagnets,TSet<int32> & OutRemainingPool)
```

[Разбор связанной реализации](symbols-0245.md#sym-244836)

<a id="sym-244833"></a>

## UE::Private::ClusterMagnet::InitializeConnectivity

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 30 · function

```
TMap<int32,TSet<int32>> UE::Private::ClusterMagnet::InitializeConnectivity(const TSet<int32> & TopNodes,FGeometryCollection * GeometryCollection,int32 OperatingLevel)
```

AST · строки 30–50

```
32 Объявляет — FGeometryCollectionProximityUtility ProximityUtility(GeometryCollection);
33 Вызывает ProximityUtility.RequireProximity()
35 Объявляет — TMap<int32, TSet<int32>> ConnectivityMap;
36 Перебор — for (int32 Index : TopNodes)
41   Объявляет — TSet<int32> Connections;
42   Вызывает CollectTopNodeConnections(GeometryCollection, Index, OperatingLevel, Connections)
43   Вызывает Connections.Remove(Index)
46   Вызывает ConnectivityMap.Add(Index, Connections.Intersect(TopNodes))
49 Возвращает ConnectivityMap
```

<a id="sym-244834"></a>

## UE::Private::ClusterMagnet::CollectTopNodeConnections

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 52 · function

```
void UE::Private::ClusterMagnet::CollectTopNodeConnections(FGeometryCollection * GeometryCollection,int32 Index,int32 OperatingLevel,TSet<int32> & OutConnections)
```

AST · строки 52–76

```
54 Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = GeometryCollection->TransformToGeometryIndex;
55 Если (GeometryCollection->SimulationType[Index] == FGeometryCollection::ESimulationTypes::FST_Rigid && TransformToGeometryIndex[Index] != INDEX_NONE)
58   Объявляет — const TManagedArray<TSet<int32>>& Proximity = GeometryCollection->GetAttribute<TSet<int32>>("Proximity", FGeometryCollection::GeometryGroup);
59   Объявляет — const TManagedArray<int32>& GeometryToTransformIndex = GeometryCollection->TransformIndex;
62   Перебор — for (int32 Neighbor : Proximity[TransformToGeometryIndex[Index]])
64     Объявляет — int32 NeighborTransformIndex = GeometryToTransformIndex[Neighbor];
65     Вызывает OutConnections.Add(FGeometryCollectionClusteringUtility::GetParentOfBoneAtSpecifiedLevel(GeometryCollection, NeighborTransformIndex, OperatingLevel))
68 Иначе
70   Объявляет — const TManagedArray<TSet<int32>>& Children = GeometryCollection->Children;
71   Перебор — for (int32 ChildIndex : Children[Index])
73     Вызывает CollectTopNodeConnections(GeometryCollection, ChildIndex, OperatingLevel, OutConnections)
```

<a id="sym-244835"></a>

## UE::Private::ClusterMagnet::SeparateClusterMagnets

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 78 · function

```
void UE::Private::ClusterMagnet::SeparateClusterMagnets(const TSet<int32> & TopNodes,const TArray<int32> & Selection,const TMap<int32,TSet<int32>> & TopNodeConnectivity,TArray<FClusterMagnet> & OutClusterMagnets,TSet<int32> & OutRemainingPool)
```

AST · строки 78–102

```
85 Вызывает OutClusterMagnets.Reserve(TopNodes.Num())
86 Вызывает OutRemainingPool.Reserve(TopNodes.Num())
88 Перебор — for (int32 Index : TopNodes)
90   Если (Selection.Contains(Index))
92     Вызывает OutClusterMagnets.AddDefaulted()
93     Объявляет — FClusterMagnet& NewMagnet = OutClusterMagnets.Last();
94     Вызывает NewMagnet.ClusteredNodes.Add(Index)
95     Записывает в NewMagnet.Connections значение TopNodeConnectivity[Index]
97   Иначе
99     Вызывает OutRemainingPool.Add(Index)
```

<a id="sym-244836"></a>

## UE::Private::ClusterMagnet::AbsorbClusterNeighbors

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 104 · function

```
bool UE::Private::ClusterMagnet::AbsorbClusterNeighbors(const TMap<int32,TSet<int32>> TopNodeConnectivity,FClusterMagnet & OutClusterMagnet,TSet<int32> & OutRemainingPool)
```

AST · строки 104–124

```
107 Объявляет — bool bNeighborsAbsorbed = false;
109 Объявляет — TSet<int32> NewConnections;
110 Перебор — for (int32 NeighborIndex : OutClusterMagnet.Connections)
113   Если (OutRemainingPool.Contains(NeighborIndex))
115     Вызывает OutClusterMagnet.ClusteredNodes.Add(NeighborIndex)
116     Вызывает NewConnections.Append(TopNodeConnectivity[NeighborIndex])
117     Вызывает OutRemainingPool.Remove(NeighborIndex)
118     Записывает в bNeighborsAbsorbed значение true
121 Вызывает OutClusterMagnet.Connections.Append(NewConnections)
123 Возвращает bNeighborsAbsorbed
```

<a id="sym-244837"></a>

## FVoronoiPartitioner::FVoronoiPartitioner

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 128 · function

```
FVoronoiPartitioner::FVoronoiPartitioner(const FGeometryCollection * GeometryCollection,int32 ClusterIndex)
```

AST · строки 128–135

```
131 Объявляет — const TManagedArray<TSet<int32>>& Children = GeometryCollection->Children;
132 Записывает в TransformIndices значение Children[ClusterIndex].Array()
134 Вызывает GenerateCentroids(GeometryCollection)
```

<a id="sym-244838"></a>

## FVoronoiPartitioner::KMeansPartition

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 137 · function

```
void FVoronoiPartitioner::KMeansPartition(int32 InPartitionCount,int32 MaxIterations,TArrayView<const FVector> InitialCenters)
```

AST · строки 137–155

```
139 Записывает в PartitionCount значение InPartitionCount
140 Если (InitialCenters.Num())
142   Записывает в PartitionCount значение InitialCenters.Num()
145 Вызывает InitializePartitions(InitialCenters)
147 Цикл — for (int32 Iteration = 0; Iteration < MaxIterations + 1; Iteration++)
150   Если (!Refine())
152     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-244839"></a>

## FVoronoiPartitioner::MergeSingleElementPartitions

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 157 · function

```
void FVoronoiPartitioner::MergeSingleElementPartitions(FGeometryCollection * GeometryCollection)
```

AST · строки 157–194

```
159 Если (Connectivity.IsEmpty())
161   Вызывает GenerateConnectivity(GeometryCollection)
163 Цикл — for (int32 ElIdx = 0; ElIdx < TransformIndices.Num(); ElIdx++)
165   Объявляет — int32 Partition = Partitions[ElIdx];
166   Если (PartitionSize[Partition] == 1)
170     Объявляет — int32 SmallestNbrPartition = -1;
171     Объявляет — int32 SmallestNbrSize = TransformIndices.Num()+1;
172     Перебор — for (int32 NbrEl : Connectivity[ElIdx])
174       Объявляет — int32 NbrPartition = Partitions[NbrEl];
175       Если (NbrPartition == Partition)
177         Переходит к следующей итерации — continue;
179       Объявляет — int32 NbrSize = PartitionSize[NbrPartition];
180       Если (NbrSize > 0 && (SmallestNbrPartition == -1 || NbrSize < SmallestNbrSize))
182         Записывает в SmallestNbrPartition значение NbrPartition
183         Записывает в SmallestNbrSize значение NbrSize
186     Если (SmallestNbrPartition != -1)
188       Записывает в Partitions[ElIdx] значение SmallestNbrPartition
189       Операция — PartitionSize[Partition]--
190       Операция — PartitionSize[SmallestNbrPartition]++
```

<a id="sym-244840"></a>

## FVoronoiPartitioner::MergeSmallPartitions

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 196 · function

```
void FVoronoiPartitioner::MergeSmallPartitions(FGeometryCollection * GeometryCollection,float SizeThreshold)
```

AST · строки 196–279

```
198 Если (Connectivity.IsEmpty())
200   Вызывает GenerateConnectivity(GeometryCollection)
203 Вызывает FGeometryCollectionConvexUtility::SetVolumeAttributes(GeometryCollection)
204 Объявляет — const TManagedArray<float>& Volumes = GeometryCollection->GetAttribute<float>("Volume", FTransformCollection::TransformGroup);
206 Объявляет — float VolumeThreshold = SizeThreshold * SizeThreshold * SizeThreshold;
207 Объявляет — TArray<float> PartitionVolumes;
208 Вызывает PartitionVolumes.Init(0, PartitionSize.Num())
210 Объявляет — int32 NonEmptyPartitions = GetNonEmptyPartitionCount();
212 Цикл — for (int32 ElIdx = 0; ElIdx < TransformIndices.Num(); ElIdx++)
214   Объявляет — int32 Partition = Partitions[ElIdx];
215   Обновляет PartitionVolumes[Partition] операцией += с Volumes[TransformIndices[ElIdx]]
218 Объявляет — TArray<int32> ToConsider;
219 Вызывает ToConsider.Reserve(Partitions.Num())
220 Цикл — for (int32 Partition = 0; Partition < PartitionVolumes.Num(); ++Partition)
222   Если (PartitionVolumes[Partition] < VolumeThreshold)
224     Вызывает ToConsider.Emplace(Partition)
227 Цикл с условием — while (!ToConsider.IsEmpty())
229   Объявляет — int32 Partition = ToConsider.Pop(EAllowShrinking::No);
230   Если (NonEmptyPartitions < 3)
232     Выходит из ближайшего цикла или switch — break;
234   Если (PartitionVolumes[Partition] < VolumeThreshold)
236     Объявляет — int32 SmallestNbrPartition = INDEX_NONE;
237     Объявляет — float SmallestNbrVolume = FMathf::MaxReal;
238     Цикл — for (int32 ElIdx = 0; ElIdx < TransformIndices.Num(); ++ElIdx)
240       Если (Partitions[ElIdx] == Partition)
242         Перебор — for (int32 NbrEl : Connectivity[ElIdx])
244           Объявляет — int32 NbrPartition = Partitions[NbrEl];
245           Если (NbrPartition != Partition)
247             Если (SmallestNbrPartition == INDEX_NONE || PartitionVolumes[NbrPartition] < SmallestNbrVolume)
249               Записывает в SmallestNbrVolume значение PartitionVolumes[NbrPartition]
250               Записывает в SmallestNbrPartition значение NbrPartition
256     Если (SmallestNbrPartition != INDEX_NONE)
258       Обновляет PartitionVolumes[SmallestNbrPartition] операцией += с PartitionVolumes[Partition]
259       Записывает в PartitionVolumes[Partition] значение 0
260       Объявляет — float CombinedSize = PartitionSize[SmallestNbrPartition] + PartitionSize[Partition];
261       Записывает в PartitionSize[SmallestNbrPartition] значение CombinedSize
262       Если (CombinedSize < VolumeThreshold)
264         Вызывает ToConsider.Push(SmallestNbrPartition)
265         Вызывает Swap(ToConsider.Last(), ToConsider[0])
267       Записывает в PartitionSize[Partition] значение 0
268       Операция — NonEmptyPartitions--
269       Цикл — for (int32 ElIdx = 0; ElIdx < TransformIndices.Num(); ++ElIdx)
271         Если (Partitions[ElIdx] == Partition)
273           Записывает в Partitions[ElIdx] значение SmallestNbrPartition
```

<a id="sym-244841"></a>

## FVoronoiPartitioner::SplitDisconnectedPartitions

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 281 · function

```
void FVoronoiPartitioner::SplitDisconnectedPartitions(FGeometryCollection * GeometryCollection)
```

AST · строки 281–318

```
283 Вызывает Visited.Init(false, TransformIndices.Num())
284 Если (Connectivity.IsEmpty())
286   Вызывает GenerateConnectivity(GeometryCollection)
289 Цикл — for (int32 PartitionIndex = 0; PartitionIndex < PartitionCount; ++PartitionIndex)
291   Объявляет — int32 FirstElementInPartitionIndex = Partitions.Find(PartitionIndex);
292   Если (FirstElementInPartitionIndex > INDEX_NONE)
294     Вызывает MarkVisited(FirstElementInPartitionIndex, PartitionIndex)
297     Объявляет — bool bFoundUnattached = false;
298     Цикл — for (int32 Index = 0; Index < TransformIndices.Num(); ++Index)
300       Если (Partitions[Index] == PartitionIndex)
302         Если (!Visited[Index])
304           Если (!bFoundUnattached)
306             Записывает в bFoundUnattached значение true
307             Операция — PartitionCount++
308             Вызывает PartitionSize.Add(0)
310           Записывает в Partitions[Index] значение PartitionCount - 1
311           Операция — PartitionSize[PartitionCount - 1]++
312           Операция — PartitionSize[PartitionIndex]--
```

<a id="sym-244842"></a>

## FVoronoiPartitioner::MarkVisited

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 320 · function

```
void FVoronoiPartitioner::MarkVisited(int32 Index,int32 PartitionIndex)
```

AST · строки 320–330

```
322 Записывает в Visited[Index] значение true
323 Перебор — for (int32 Adjacent : Connectivity[Index])
325   Если (!Visited[Adjacent] && Partitions[Adjacent] == PartitionIndex)
327     Вызывает MarkVisited(Adjacent, PartitionIndex)
```

<a id="sym-244843"></a>

## FVoronoiPartitioner::GetPartition

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 332 · function

```
TArray<int32> FVoronoiPartitioner::GetPartition(int32 PartitionIndex) const
```

AST · строки 332–345

```
334 Объявляет — TArray<int32> PartitionContents;
335 Вызывает PartitionContents.Reserve(TransformIndices.Num())
336 Цикл — for (int32 Index = 0; Index < TransformIndices.Num(); ++Index)
338   Если (Partitions[Index] == PartitionIndex)
340     Вызывает PartitionContents.Add(TransformIndices[Index])
344 Возвращает PartitionContents
```

<a id="sym-244844"></a>

## FVoronoiPartitioner::GenerateConnectivity

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 347 · function

```
void FVoronoiPartitioner::GenerateConnectivity(const FGeometryCollection * GeometryCollection)
```

AST · строки 347–362

```
350 Вызывает Connectivity.SetNum(TransformIndices.Num())
352 Если (!ensure(GeometryCollection->HasAttribute("Level", FGeometryCollection::TransformGroup)))
354   Завершает вызов без значения
356 Объявляет — const TManagedArray<int32>& Levels = GeometryCollection->GetAttribute<int32>("Level", FGeometryCollection::TransformGroup);
358 Цикл — for (int32 Index = 0; Index < TransformIndices.Num(); ++Index)
360   Вызывает CollectConnections(GeometryCollection, TransformIndices[Index], Levels[TransformIndices[Index]], Connectivity[Index])
```

<a id="sym-244845"></a>

## FVoronoiPartitioner::CollectConnections

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 364 · function

```
void FVoronoiPartitioner::CollectConnections(const FGeometryCollection * GeometryCollection,int32 Index,int32 OperatingLevel,TSet<int32> & OutConnections) const
```

AST · строки 364–390

```
366 Объявляет — const TManagedArray<TSet<int32>>& Children = GeometryCollection->Children;
367 Если (GeometryCollection->IsRigid(Index))
369   Объявляет — const TManagedArray<TSet<int32>>& Proximity = GeometryCollection->GetAttribute<TSet<int32>>("Proximity", FGeometryCollection::GeometryGroup);
370   Объявляет — const TManagedArray<int32>& GeometryToTransformIndex = GeometryCollection->TransformIndex;
371   Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = GeometryCollection->TransformToGeometryIndex;
373   Перебор — for (int32 Neighbor : Proximity[TransformToGeometryIndex[Index]])
375     Объявляет — int32 NeighborTransformIndex = FGeometryCollectionClusteringUtility::GetParentOfBoneAtSpecifiedLevel(GeometryCollection, GeometryToTransformIndex[Neighbor], OperatingLevel);
376     Объявляет — int32 ContextIndex = TransformIndices.Find(NeighborTransformIndex);
377     Если (ContextIndex > INDEX_NONE)
379       Вызывает OutConnections.Add(ContextIndex)
383 Иначе
385   Перебор — for (int32 ChildIndex : Children[Index])
387     Вызывает CollectConnections(GeometryCollection, ChildIndex, OperatingLevel, OutConnections)
```

<a id="sym-244846"></a>

## FVoronoiPartitioner::GenerateCentroids

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 392 · function

```
void FVoronoiPartitioner::GenerateCentroids(const FGeometryCollection * GeometryCollection)
```

AST · строки 392–399

```
394 Вызывает Centroids.SetNum(TransformIndices.Num())
395 Вызывает ParallelFor(TransformIndices.Num(), [this, GeometryCollection](int32 Index) { Centroids[Index] = GenerateCentroid(GeometryCollection, TransformIndices[Index]); })
```

<a id="sym-244847"></a>

## FVoronoiPartitioner::GenerateCentroids::__anond7c7bacc0102

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 396 · function

```
FVoronoiPartitioner::GenerateCentroids::__anond7c7bacc0102(int32 Index)
```

Лямбда AST · строки 396–398

```
395 Захват лямбды — [this, GeometryCollection]
397 Записывает в Centroids[Index] значение GenerateCentroid(GeometryCollection, TransformIndices[Index])
```

<a id="sym-244848"></a>

## FVoronoiPartitioner::GenerateCentroid

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 401 · function

```
FVector FVoronoiPartitioner::GenerateCentroid(const FGeometryCollection * GeometryCollection,int32 TransformIndex) const
```

AST · строки 401–405

```
403 Объявляет — FBox Bounds = GenerateBounds(GeometryCollection, TransformIndex);
404 Возвращает Bounds.GetCenter()
```

<a id="sym-244849"></a>

## FVoronoiPartitioner::GenerateBounds

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 407 · function

```
FBox FVoronoiPartitioner::GenerateBounds(const FGeometryCollection * GeometryCollection,int32 TransformIndex)
```

AST · строки 407–451

```
409 Вызывает check(GeometryCollection->IsRigid(TransformIndex) || GeometryCollection->IsClustered(TransformIndex))
413 Если (GeometryCollection->IsRigid(TransformIndex))
415   Объявляет — const TManagedArray<FTransform3f>& Transforms = GeometryCollection->Transform;
416   Объявляет — const TManagedArray<int32>& Parents = GeometryCollection->Parent;
417   Объявляет — FTransform3f GlobalTransform = GeometryCollectionAlgo::GlobalMatrix3f(Transforms, Parents, TransformIndex);
419   Объявляет — int32 GeometryIndex = GeometryCollection->TransformToGeometryIndex[TransformIndex];
420   Объявляет — int32 VertexStart = GeometryCollection->VertexStart[GeometryIndex];
421   Объявляет — int32 VertexCount = GeometryCollection->VertexCount[GeometryIndex];
422   Объявляет — const TManagedArray<FVector3f>& GCVertices = GeometryCollection->Vertex;
424   Объявляет — TArray<FVector> Vertices;
425   Вызывает Vertices.SetNum(VertexCount)
426   Цикл — for (int32 VertexOffset = 0; VertexOffset < VertexCount; ++VertexOffset)
428     Записывает в Vertices[VertexOffset] значение FVector(GlobalTransform.TransformPosition(GCVertices[VertexStart + VertexOffset]))
431   Возвращает FBox(Vertices)
433 Иначе
435   Объявляет — const TArray<int32> Children = GeometryCollection->Children[TransformIndex].Array();
438   Если (Children.Num() == 0)
440     Возвращает FBox()
443   Объявляет — FBox Bounds = GenerateBounds(GeometryCollection, Children[0]);
444   Цикл — for (int32 ChildIndex = 1; ChildIndex < Children.Num(); ++ChildIndex)
446     Обновляет Bounds операцией += с GenerateBounds(GeometryCollection, Children[ChildIndex])
449   Возвращает Bounds
```

<a id="sym-244850"></a>

## FVoronoiPartitioner::InitializePartitions

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 453 · function

```
void FVoronoiPartitioner::InitializePartitions(TArrayView<const FVector> InitialCenters)
```

AST · строки 453–483

```
455 Вызывает check(PartitionCount > 0)
457 Если (InitialCenters.Num() > 0)
459   Вызывает PartitionCenters.Reset()
460   Вызывает PartitionCenters.Append(InitialCenters)
462 Иначе
464   Записывает в PartitionCount значение FMath::Min(PartitionCount, TransformIndices.Num())
467   Вызывает PartitionCenters.SetNum(PartitionCount)
468   Объявляет — int32 TransformStride = FMath::Max(1, FMath::FloorToInt(float(TransformIndices.Num()) / float(PartitionCount)));
469   Цикл — for (int32 PartitionIndex = 0; PartitionIndex < PartitionCount; ++PartitionIndex)
471     Записывает в PartitionCenters[PartitionIndex] значение Centroids[TransformStride * PartitionIndex]
476 Вызывает Partitions.Init(0, TransformIndices.Num())
477 Вызывает PartitionSize.Init(0, PartitionCount)
479 Если (PartitionCount > 0)
481   Записывает в PartitionSize[0] значение TransformIndices.Num()
```

<a id="sym-244851"></a>

## FVoronoiPartitioner::Refine

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 485 · function

```
bool FVoronoiPartitioner::Refine()
```

AST · строки 485–529

```
488 Объявляет — bool bUnchanged = true;
489 Цикл — for (int32 Index = 0; Index < Centroids.Num(); ++Index)
491   Объявляет — int32 ClosestPartition = FindClosestPartitionCenter(Centroids[Index]);
492   Если (ClosestPartition != Partitions[Index])
494     Записывает в bUnchanged значение false
495     Операция — PartitionSize[Partitions[Index]]--
496     Операция — PartitionSize[ClosestPartition]++
497     Записывает в Partitions[Index] значение ClosestPartition
501 Если (bUnchanged)
503   Возвращает false
507 Цикл — for (int32 PartitionIndex = 0; PartitionIndex < PartitionCount; ++PartitionIndex)
509   Если (PartitionSize[PartitionIndex] > 0)
511     Записывает в PartitionCenters[PartitionIndex] значение FVector(0.0f, 0.0f, 0.0f)
515 Цикл — for (int32 Index = 0; Index < Partitions.Num(); ++Index)
517   Обновляет PartitionCenters[Partitions[Index]] операцией += с Centroids[Index]
520 Цикл — for (int32 PartitionIndex = 0; PartitionIndex < PartitionCount; ++PartitionIndex)
522   Если (PartitionSize[PartitionIndex] > 0)
524     Обновляет PartitionCenters[PartitionIndex] операцией /= с float(PartitionSize[PartitionIndex])
528 Возвращает true
```

<a id="sym-244852"></a>

## FVoronoiPartitioner::FindClosestPartitionCenter

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 531 · function

```
int32 FVoronoiPartitioner::FindClosestPartitionCenter(const FVector & Location) const
```

AST · строки 531–548

```
533 Объявляет — int32 ClosestPartition = INDEX_NONE;
534 Объявляет — float SmallestDistSquared = TNumericLimits<float>::Max();
536 Цикл — for (int32 PartitionIndex = 0; PartitionIndex < PartitionCount; ++PartitionIndex)
538   Объявляет — float DistSquared = FVector::DistSquared(Location, PartitionCenters[PartitionIndex]);
539   Если (DistSquared < SmallestDistSquared)
541     Записывает в SmallestDistSquared значение DistSquared
542     Записывает в ClosestPartition значение PartitionIndex
546 Вызывает check(ClosestPartition > INDEX_NONE)
547 Возвращает ClosestPartition
```

<a id="sym-244853"></a>

## FFractureEngineBoneSelection::FFractureEngineBoneSelection

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 553 · function

```
FFractureEngineBoneSelection::FFractureEngineBoneSelection(const FGeometryCollection & InGeometryCollection,const TArray<int32> & InSelectedBones)
```

AST · строки 553–556

```
554 Инициализирует — : GeometryCollection(InGeometryCollection) , SelectedBones(InSelectedBones)
556 Пустое тело функции.
```

<a id="sym-244854"></a>

## FFractureEngineBoneSelection::GetSelectedBones

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 558 · function

```
const TArray<int32> & FFractureEngineBoneSelection::GetSelectedBones() const
```

Границы Ctags · строки 558–558

```
558 Возвращает SelectedBones
```

<a id="sym-244855"></a>

## FFractureEngineBoneSelection::ConvertSelectionToClusterNodes

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 559 · prototype

```
void FFractureEngineBoneSelection::ConvertSelectionToClusterNodes()
```

[Разбор связанной реализации](symbols-0245.md#sym-244864)

<a id="sym-244856"></a>

## FFractureEngineBoneSelection::IsValidBone

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 562 · prototype

```
bool FFractureEngineBoneSelection::IsValidBone(int32 Index) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244859)

<a id="sym-244857"></a>

## FFractureEngineBoneSelection::HasSelectedAncestor

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 563 · prototype

```
bool FFractureEngineBoneSelection::HasSelectedAncestor(int32 Index) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244860)

<a id="sym-244858"></a>

## FFractureEngineBoneSelection::Sanitize

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 564 · prototype

```
void FFractureEngineBoneSelection::Sanitize(bool bFavorParents=true)
```

[Разбор связанной реализации](symbols-0245.md#sym-244861)

<a id="sym-244859"></a>

## FFractureEngineBoneSelection::IsValidBone

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 571 · function

```
bool FFractureEngineBoneSelection::IsValidBone(int32 Index) const
```

AST · строки 571–574

```
573 Возвращает Index >= 0 && Index < GeometryCollection.Parent.Num()
```

<a id="sym-244860"></a>

## FFractureEngineBoneSelection::HasSelectedAncestor

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 576 · function

```
bool FFractureEngineBoneSelection::HasSelectedAncestor(int32 Index) const
```

AST · строки 576–597

```
578 Объявляет — const TManagedArray<int32>& Parents = GeometryCollection.GetAttribute<int32>("Parent", FGeometryCollection::TransformGroup);
580 Если (!ensureMsgf(Index >= 0 && Index < Parents.Num(), TEXT("Invalid index in selection: %d"), Index))
582   Возвращает false
585 Объявляет — int32 CurrIndex = Index;
586 Цикл с условием — while (Parents[CurrIndex] != INDEX_NONE)
588   Записывает в CurrIndex значение Parents[CurrIndex]
589   Если (SelectedBones.Contains(CurrIndex))
591     Возвращает true
596 Возвращает false
```

<a id="sym-244861"></a>

## FFractureEngineBoneSelection::Sanitize

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 599 · function

```
void FFractureEngineBoneSelection::Sanitize(bool bFavorParents)
```

AST · строки 599–616

```
602 Объявляет — int NumTransforms = GeometryCollection.NumElements(FGeometryCollection::TransformGroup);
603 Вызывает SelectedBones.RemoveAll([NumTransforms](int32 Index) { return Index == INDEX_NONE || !ensure(Index < NumTransforms); })
608 Если (bFavorParents)
610   Вызывает SelectedBones.RemoveAll([this](int32 Index) { return !IsValidBone(Index) || HasSelectedAncestor(Index); })
615 Вызывает SelectedBones.Sort()
```

<a id="sym-244862"></a>

## FFractureEngineBoneSelection::Sanitize::__anond7c7bacc0202

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 603 · function

```
FFractureEngineBoneSelection::Sanitize::__anond7c7bacc0202(int32 Index)
```

Лямбда AST · строки 603–605

```
603 Захват лямбды — [NumTransforms]
604 Возвращает Index == INDEX_NONE || !ensure(Index < NumTransforms)
```

<a id="sym-244863"></a>

## FFractureEngineBoneSelection::Sanitize::__anond7c7bacc0302

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 610 · function

```
FFractureEngineBoneSelection::Sanitize::__anond7c7bacc0302(int32 Index)
```

Лямбда AST · строки 610–612

```
610 Захват лямбды — [this]
611 Возвращает !IsValidBone(Index) || HasSelectedAncestor(Index)
```

<a id="sym-244864"></a>

## FFractureEngineBoneSelection::ConvertSelectionToClusterNodes

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 618 · function

```
void FFractureEngineBoneSelection::ConvertSelectionToClusterNodes()
```

AST · строки 618–647

```
621 Объявляет — const TManagedArray<TSet<int32>>& Children = GeometryCollection.Children;
622 Объявляет — const TManagedArray<int32>& Parents = GeometryCollection.Parent;
623 Объявляет — const TManagedArray<int32>& SimulationType = GeometryCollection.SimulationType;
625 Вызывает Sanitize()
627 Объявляет — TArray<int32> AddedClusterSelections;
628 Перебор — for (int32 Index : SelectedBones)
630   Объявляет — int32 AddParent = FGeometryCollection::Invalid;
631   Если (SimulationType[Index] == FGeometryCollection::ESimulationTypes::FST_Rigid)
633     Записывает в AddParent значение Parents[Index]
635   Иначе
635     Если (SimulationType[Index] == FGeometryCollection::ESimulationTypes::FST_None)
637       Записывает в AddParent значение Parents[Parents[Index]]
639   Если (AddParent != FGeometryCollection::Invalid)
641     Вызывает AddedClusterSelections.AddUnique(AddParent)
644 Вызывает SelectedBones.Append(AddedClusterSelections)
646 Вызывает Sanitize()
```

<a id="sym-244865"></a>

## FFractureEngineClustering::AutoCluster

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 649 · function

```
void FFractureEngineClustering::AutoCluster(FGeometryCollection & GeometryCollection,const TArray<int32> & BoneIndices,const EFractureEngineClusterSizeMethod ClusterSizeMethod,const uint32 SiteCount,const float SiteCountFraction,const float SiteSize,const bool bEnforceConnectivity,const bool bAvoidIsolated,const bool bEnforceSiteParameters,const int32 GridX,const int32 GridY,const int32 GridZ,const float MinimumClusterSize,const int32 KMeansIterations,const bool bPreferConvexity,const float ConcavityTolerance)
```

AST · строки 649–676

```
666 Объявляет — FFractureEngineBoneSelection Selection(GeometryCollection, BoneIndices);
668 Вызывает Selection.ConvertSelectionToClusterNodes()
670 Перебор — for (const int32 ClusterIndex : Selection.GetSelectedBones())
672   Вызывает AutoCluster(GeometryCollection, ClusterIndex, ClusterSizeMethod, SiteCount, SiteCountFraction, SiteSize, bEnforceConnectivity, bAvoidIsolated, bEnforceSiteParameters, GridX, GridY, GridZ, MinimumClusterSize, KMeansIterations, bPreferConvexity, ConcavityTolerance)
```

<a id="sym-244866"></a>

## FFractureEngineClustering::ConvexityBasedCluster

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 678 · function

```
void FFractureEngineClustering::ConvexityBasedCluster(FGeometryCollection & GeometryCollection,int32 ClusterIndex,uint32 SiteCount,bool bEnforceConnectivity,bool bAvoidIsolated,float ConcavityTolerance)
```

AST · строки 678–867

```
686 Объявляет — const bool bUseVolumesOfConvexHulls = true;
687 Если (bUseVolumesOfConvexHulls)
689   Вызывает FGeometryCollectionConvexUtility::SetVolumeAttributes(&GeometryCollection)
691 Объявляет — FGeometryCollectionProximityUtility ProximityUtility(&GeometryCollection);
692 Вызывает ProximityUtility.UpdateProximity()
693 Объявляет — const TManagedArray<float>& GeometryVolumes = GeometryCollection.GetAttribute<float>("Volume", FTransformCollection::TransformGroup);
696 Объявляет — UE::Geometry::FConvexDecomposition3 ConvexDecomp;
697 Объявляет — const TSet<int32>& ChildrenSet = GeometryCollection.Children[ClusterIndex];
698 Объявляет — const TArray<int32> Children = ChildrenSet.Array();
699 Объявляет — UE::Geometry::FSizedDisjointSet Components(Children.Num());
701 Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(GeometryCollection);
702 Вызывает HierarchyFacade.GenerateLevelAttribute()
703 Объявляет — const TManagedArray<int32>& Levels = GeometryCollection.GetAttribute<int32>("Level", FGeometryCollection::TransformGroup);
704 Объявляет — int32 Level = Levels[ClusterIndex];
707 Объявляет — TArray<int32> TransformVertexCounts;
708 Объявляет — TArray<int32> TransformVertexStarts;
709 Вызывает TransformVertexCounts.SetNumUninitialized(Children.Num())
710 Вызывает TransformVertexStarts.SetNumUninitialized(Children.Num())
711 Объявляет — TArray<double> Volumes;
712 Вызывает Volumes.SetNumZeroed(Children.Num())
713 Объявляет — TArray<FVector3d> GlobalVertices;
714 Объявляет — TArray<int32> ToProcess;
715 Объявляет — TArray<FTransform> GlobalTransforms;
717 Если (!bUseVolumesOfConvexHulls)
719   Цикл — for (int32 ChildIdx = 0; ChildIdx < Children.Num(); ++ChildIdx)
721     Записывает в Volumes[ChildIdx] значение GeometryVolumes[Children[ChildIdx]]
725 Вызывает GeometryCollectionAlgo::GlobalMatrices(GeometryCollection.Transform, GeometryCollection.Parent, GlobalTransforms)
726 Цикл — for (int32 ChildIdx = 0; ChildIdx < Children.Num(); ++ChildIdx)
728   Записывает в TransformVertexStarts[ChildIdx] значение GlobalVertices.Num()
729   Объявляет — int32 TransformIdx = Children[ChildIdx];
730   Вызывает ToProcess.Reset()
731   Вызывает ToProcess.Add(TransformIdx)
732   Объявляет — double Volume = 0;
733   Цикл с условием — while (!ToProcess.IsEmpty())
735     Объявляет — int32 ProcessTransformIdx = ToProcess.Pop(EAllowShrinking::No);
736     Объявляет — FGeometryCollection::ESimulationTypes SimType = (FGeometryCollection::ESimulationTypes)GeometryCollection.SimulationType[ProcessTransformIdx];
737     Если (SimType == FGeometryCollection::ESimulationTypes::FST_Clustered)
739       Перебор — for (int32 ProcChild : GeometryCollection.Children[ProcessTransformIdx])
741         Вызывает ToProcess.Add(ProcChild)
744     Иначе
744       Если (SimType == FGeometryCollection::ESimulationTypes::FST_Rigid)
746         Объявляет — int32 ProcessGeometryIdx = GeometryCollection.TransformToGeometryIndex[ProcessTransformIdx];
747         Если (ProcessGeometryIdx == INDEX_NONE)
749           Переходит к следующей итерации — continue;
751         Объявляет — int32 GCVStart = GeometryCollection.VertexStart[ProcessGeometryIdx];
752         Объявляет — int32 GCVEnd = GCVStart + GeometryCollection.VertexCount[ProcessGeometryIdx];
753         Объявляет — int32 GlobalStart = GlobalVertices.Num();
754         Цикл — for (int32 VIdx = GCVStart; VIdx < GCVEnd; ++VIdx)
756           Вызывает GlobalVertices.Add(GlobalTransforms[ProcessTransformIdx].TransformPosition((FVector3d)GeometryCollection.Vertex[VIdx]))
758         Если (bUseVolumesOfConvexHulls)
760           Объявляет — double HullVolume = UE::Geometry::FConvexHull3d::ComputeVolume(TArrayView<const FVector3d>(&GlobalVertices[GlobalStart], GlobalVertices.Num() - GlobalStart));
761           Обновляет Volumes[ChildIdx] операцией += с HullVolume
765   Записывает в TransformVertexCounts[ChildIdx] значение GlobalVertices.Num() - TransformVertexStarts[ChildIdx]
768 Объявляет — TArray<TPair<int32, int32>> ChildrenProximity;
769 Если (bEnforceConnectivity)
771   Объявляет — TMap<int32, TSet<int32>> Connectivity = UE::Private::ClusterMagnet::InitializeConnectivity(ChildrenSet, &GeometryCollection, Level + 1);
772   Объявляет — TMap<int32, int32> TransformIdxToChildrenIdx;
773   Цикл — for (int32 LocalIdx = 0; LocalIdx < Children.Num(); ++LocalIdx)
775     Вызывает TransformIdxToChildrenIdx.Add(Children[LocalIdx], LocalIdx)
777   Перебор — for (const TPair<int32, TSet<int32>>& ConnectionsA : Connectivity)
779     Объявляет — int32 ChildIdxA = TransformIdxToChildrenIdx[ConnectionsA.Key];
780     Объявляет — const TSet<int32>& ConnectedTo = ConnectionsA.Value;
781     Перебор — for (int32 TransformB : ConnectedTo)
783       Объявляет — int32 ChildIdxB = TransformIdxToChildrenIdx[TransformB];
784       Вызывает ChildrenProximity.Emplace(ChildIdxA, ChildIdxB)
789 Вызывает ConvexDecomp.InitializeFromHulls(Children.Num(), [&](int32 Idx)->double { return Volumes[Idx]; }, [&](int32 Idx)->int32 { return TransformVertexCounts[Idx]; }, [&](int32 Idx, int32 VertIdx) -> FVector3d { return GlobalVertices[TransformVertexStarts[Idx] + VertIdx]; }, ChildrenProximity)
795 Если (!bEnforceConnectivity)
798   Вызывает ConvexDecomp.InitializeProximityFromDecompositionBoundingBoxOverlaps(1, .5, 1)
801 Объявляет — UE::Geometry::FConvexDecomposition3::FMergeSettings MergeSettings;
802 Записывает в MergeSettings.TargetNumParts значение SiteCount
804 Объявляет — double TotalVolume = 0;
805 Перебор — for (double Volume : Volumes)
807   Обновляет TotalVolume операцией += с Volume
809 Записывает в MergeSettings.ErrorTolerance значение ConcavityTolerance
810 Записывает в MergeSettings.bErrorToleranceOverridesNumParts значение false
811 Объявляет — double MaxVolumeToMerge = TotalVolume / SiteCount;
812 Объявляет — double MinVolumeToSkip = .2 * TotalVolume / SiteCount;
813 Записывает в MergeSettings.CustomAllowMergeParts значение [MaxVolumeToMerge, MinVolumeToSkip](const UE::Geometry::FConvexDecomposition3::FConvexPart& PartA, const UE::Geometry::FConvexDecomposition3::FConvexPart& PartB) { if (PartA.bMustMerge || PartB.bMustMerge) { return true; } return ((PartA.SumHullsVolume < MaxVolumeToMerge && PartB.SumHullsVolume < MaxVolumeToMerge) || (PartA.SumHullsVolume < MinVolumeToSkip || PartB.SumHullsVolume < MinVolumeToSkip)); }
823 Записывает в MergeSettings.MergeCallback значение [&Components](int32 ChildA, int32 ChildB) { Components.Union(ChildA, ChildB); }
828 Вызывает ConvexDecomp.MergeBest(MergeSettings)
829 Объявляет — TArray<int32> CompactIdxToGroupID, GroupIDToCompactIdx;
830 Объявляет — int32 PartitionCount = Components.CompactedGroupIndexToGroupID(&CompactIdxToGroupID, &GroupIDToCompactIdx);
831 Объявляет — TArray<int32> NewCluster;
832 Объявляет — int32 NewClusterIndexStart = GeometryCollection.AddElements(PartitionCount, FGeometryCollection::TransformGroup);
833 Объявляет — bool bHasEmptyClusters = false;
834 Цикл — for (int32 Index = 0; Index < PartitionCount; ++Index)
836   Вызывает NewCluster.Reset()
837   Объявляет — int32 GroupID = CompactIdxToGroupID[Index];
838   Цикл — for (int32 ChildIdx = 0; ChildIdx < Children.Num(); ++ChildIdx)
840     Если (Components.Find(ChildIdx) == GroupID)
842       Вызывает NewCluster.Add(Children[ChildIdx])
845   Если (bAvoidIsolated && NewCluster.Num() == 1)
847     Записывает в bHasEmptyClusters значение true
848     Вызывает NewCluster.Reset()
851   Объявляет — int32 NewClusterIndex = NewClusterIndexStart + Index;
852   Записывает в GeometryCollection.Parent[NewClusterIndex] значение ClusterIndex
853   Вызывает GeometryCollection.Children[ClusterIndex].Add(NewClusterIndex)
854   Записывает в GeometryCollection.BoneName[NewClusterIndex] значение "ClusterBone"
855   Записывает в GeometryCollection.Children[NewClusterIndex] значение TSet<int32>(NewCluster)
856   Записывает в GeometryCollection.SimulationType[NewClusterIndex] значение FGeometryCollection::ESimulationTypes::FST_Clustered
857   Записывает в GeometryCollection.Transform[NewClusterIndex] значение FTransform3f::Identity
858   Вызывает GeometryCollectionAlgo::ParentTransforms(&GeometryCollection, NewClusterIndex, NewCluster)
860 Если (bHasEmptyClusters)
862   Вызывает FGeometryCollectionClusteringUtility::RemoveDanglingClusters(&GeometryCollection)
864 Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(&GeometryCollection, ClusterIndex)
865 Вызывает FGeometryCollectionClusteringUtility::RecursivelyUpdateChildBoneNames(ClusterIndex, GeometryCollection.Children, GeometryCollection.BoneName)
866 Вызывает FGeometryCollectionClusteringUtility::ValidateResults(&GeometryCollection)
```

<a id="sym-244867"></a>

## FFractureEngineClustering::ConvexityBasedCluster::__anond7c7bacc0402

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 790 · function

```
double FFractureEngineClustering::ConvexityBasedCluster::__anond7c7bacc0402(int32 Idx)
```

Лямбда AST · строки 790–790

```
790 Захват лямбды — [&]
790 Возвращает Volumes[Idx]
```

<a id="sym-244868"></a>

## FFractureEngineClustering::ConvexityBasedCluster::__anond7c7bacc0502

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 791 · function

```
int32 FFractureEngineClustering::ConvexityBasedCluster::__anond7c7bacc0502(int32 Idx)
```

Лямбда AST · строки 791–791

```
791 Захват лямбды — [&]
791 Возвращает TransformVertexCounts[Idx]
```

<a id="sym-244869"></a>

## FFractureEngineClustering::ConvexityBasedCluster::__anond7c7bacc0602

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 792 · function

```
FVector3d FFractureEngineClustering::ConvexityBasedCluster::__anond7c7bacc0602(int32 Idx, int32 VertIdx)
```

Лямбда AST · строки 792–792

```
792 Захват лямбды — [&]
792 Возвращает GlobalVertices[TransformVertexStarts[Idx] + VertIdx]
```

<a id="sym-244870"></a>

## FFractureEngineClustering::ConvexityBasedCluster::__anond7c7bacc0702

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 815 · function

```
FFractureEngineClustering::ConvexityBasedCluster::__anond7c7bacc0702(const UE::Geometry::FConvexDecomposition3::FConvexPart& PartA, const UE::Geometry::FConvexDecomposition3::FConvexPart& PartB)
```

Лямбда AST · строки 815–822

```
814 Захват лямбды — [MaxVolumeToMerge, MinVolumeToSkip]
816 Если (PartA.bMustMerge || PartB.bMustMerge)
818   Возвращает true
820 Возвращает ((PartA.SumHullsVolume < MaxVolumeToMerge && PartB.SumHullsVolume < MaxVolumeToMerge) || (PartA.SumHullsVolume < MinVolumeToSkip || PartB.SumHullsVolume < MinVolumeToSkip))
```

<a id="sym-244871"></a>

## FFractureEngineClustering::ConvexityBasedCluster::__anond7c7bacc0802

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 824 · function

```
FFractureEngineClustering::ConvexityBasedCluster::__anond7c7bacc0802(int32 ChildA, int32 ChildB)
```

Лямбда AST · строки 824–826

```
823 Захват лямбды — [&Components]
825 Вызывает Components.Union(ChildA, ChildB)
```

<a id="sym-244872"></a>

## FFractureEngineClustering::AutoCluster

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 869 · function

```
void FFractureEngineClustering::AutoCluster(FGeometryCollection & GeometryCollection,const int32 ClusterIndex,const EFractureEngineClusterSizeMethod ClusterSizeMethod,const uint32 SiteCount,const float SiteCountFraction,const float SiteSize,const bool bEnforceConnectivity,const bool bAvoidIsolated,const bool bEnforceSiteParameters,const int32 InGridX,const int32 InGridY,const int32 InGridZ,const float MinimumClusterSize,const int32 KMeansIterations,const bool bPreferConvexity,const float ConcavityTolerance)
```

AST · строки 869–1014

```
887 Объявляет — TArray<FVector> PartitionPositions;
889 Объявляет — int32 DesiredSiteCountToUse = 1;
890 Объявляет — int32 IterationsToUse = KMeansIterations;
891 Объявляет — int32 NumChildren = GeometryCollection.Children[ClusterIndex].Num();
892 Если (ClusterSizeMethod == EFractureEngineClusterSizeMethod::ByNumber)
894   Записывает в DesiredSiteCountToUse значение SiteCount
896 Иначе
896   Если (ClusterSizeMethod == EFractureEngineClusterSizeMethod::ByFractionOfInput)
898     Записывает в DesiredSiteCountToUse значение FMath::Max(2, NumChildren * SiteCountFraction)
900   Иначе
900     Если (ClusterSizeMethod == EFractureEngineClusterSizeMethod::BySize)
902       Объявляет — float TotalVolume = GeometryCollection.GetBoundingBox().GetBox().GetVolume();
903       Объявляет — float DesiredVolume = FMath::Pow(SiteSize, 3);
904       Записывает в DesiredSiteCountToUse значение FMath::Max(1, TotalVolume / DesiredVolume)
906     Иначе
906       Если (ClusterSizeMethod == EFractureEngineClusterSizeMethod::ByGrid)
908         Записывает в PartitionPositions значение GenerateGridSites(GeometryCollection, ClusterIndex, InGridX, InGridY, InGridZ)
909         Записывает в DesiredSiteCountToUse значение PartitionPositions.Num()
912 Если (bPreferConvexity)
914   Вызывает ConvexityBasedCluster(GeometryCollection, ClusterIndex, SiteCount, bEnforceConnectivity, bAvoidIsolated, ConcavityTolerance)
915   Завершает вызов без значения
918 Объявляет — FVoronoiPartitioner VoronoiPartition(&GeometryCollection, ClusterIndex);
921 Если (DesiredSiteCountToUse <= 1 || NumChildren <= 1)
923   Завершает вызов без значения
926 Объявляет — bool bNeedsVolume = MinimumClusterSize > 0;
927 Если (bNeedsVolume)
929   Вызывает FGeometryCollectionConvexUtility::SetVolumeAttributes(&GeometryCollection)
932 Объявляет — int32 SiteCountToUse = DesiredSiteCountToUse;
933 Объявляет — int32 PreviousPartitionCount = TNumericLimits<int32>::Max();
934 Объявляет — bool bIterate = false;
935 Тело цикла — do
937   Вызывает VoronoiPartition.KMeansPartition(SiteCountToUse, IterationsToUse, PartitionPositions)
938   Если (VoronoiPartition.GetPartitionCount() == 0)
940     Завершает вызов без значения
943   Объявляет — bool bNeedProximity = bEnforceConnectivity || bAvoidIsolated;
944   Если (bNeedProximity)
946     Объявляет — FGeometryCollectionProximityUtility ProximityUtility(&GeometryCollection);
947     Вызывает ProximityUtility.UpdateProximity()
950   Если (bEnforceConnectivity)
952     Вызывает VoronoiPartition.SplitDisconnectedPartitions(&GeometryCollection)
960   Если (MinimumClusterSize > 0)
963     Вызывает VoronoiPartition.MergeSmallPartitions(&GeometryCollection, MinimumClusterSize)
965   Объявляет — const int32 IsolatedPartitionToIgnore = bAvoidIsolated ? VoronoiPartition.GetIsolatedPartitionCount() : 0;
966   Объявляет — const int32 PartitionCount = VoronoiPartition.GetNonEmptyPartitionCount() - IsolatedPartitionToIgnore;
967   Записывает в bIterate значение bEnforceSiteParameters // Is the feature enabled? && PartitionPositions.IsEmpty() // Is the explicit position array empty? (otherwise, site count is ignored) && (PartitionCount > DesiredSiteCountToUse) // Have we reached the desired outcome && (SiteCountToUse > 1) // Is SiteCount large enough ? && (PartitionCount < PreviousPartitionCount)
972   Если (bIterate)
974     Операция — SiteCountToUse--
935 Условие продолжения — (bIterate)
978 Объявляет — int32 NonEmptyPartitionCount = VoronoiPartition.GetNonEmptyPartitionCount();
979 Объявляет — bool bHasEmptyClusters = NonEmptyPartitionCount > 0;
981 Если (bAvoidIsolated && NonEmptyPartitionCount == 1)
983   Завершает вызов без значения
986 Объявляет — int32 PartitionCount = VoronoiPartition.GetPartitionCount();
987 Объявляет — int32 NewClusterIndexStart = GeometryCollection.AddElements(PartitionCount, FGeometryCollection::TransformGroup);
989 Цикл — for (int32 Index = 0; Index < PartitionCount; ++Index)
991   Объявляет — TArray<int32> NewCluster = VoronoiPartition.GetPartition(Index);
992   Если (bAvoidIsolated && NewCluster.Num() == 1)
994     Записывает в bHasEmptyClusters значение true
995     Вызывает NewCluster.Reset()
998   Объявляет — int32 NewClusterIndex = NewClusterIndexStart + Index;
999   Записывает в GeometryCollection.Parent[NewClusterIndex] значение ClusterIndex
1000   Вызывает GeometryCollection.Children[ClusterIndex].Add(NewClusterIndex)
1001   Записывает в GeometryCollection.BoneName[NewClusterIndex] значение "ClusterBone"
1002   Записывает в GeometryCollection.Children[NewClusterIndex] значение TSet<int32>(NewCluster)
1003   Записывает в GeometryCollection.SimulationType[NewClusterIndex] значение FGeometryCollection::ESimulationTypes::FST_Clustered
1004   Записывает в GeometryCollection.Transform[NewClusterIndex] значение FTransform3f::Identity
1005   Вызывает GeometryCollectionAlgo::ParentTransforms(&GeometryCollection, NewClusterIndex, NewCluster)
1007 Если (bHasEmptyClusters)
1009   Вызывает FGeometryCollectionClusteringUtility::RemoveDanglingClusters(&GeometryCollection)
1011 Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(&GeometryCollection, ClusterIndex)
1012 Вызывает FGeometryCollectionClusteringUtility::RecursivelyUpdateChildBoneNames(ClusterIndex, GeometryCollection.Children, GeometryCollection.BoneName)
1013 Вызывает FGeometryCollectionClusteringUtility::ValidateResults(&GeometryCollection)
```

<a id="sym-244873"></a>

## FFractureEngineClustering::GenerateGridSites

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 1016 · function

```
TArray<FVector> FFractureEngineClustering::GenerateGridSites(const FGeometryCollection & GeometryCollection,const TArray<int32> & BoneIndices,const int32 GridX,const int32 GridY,const int32 GridZ)
```

AST · строки 1016–1033

```
1023 Объявляет — TArray<FVector> AllPoints;
1024 Объявляет — FFractureEngineBoneSelection Selection(GeometryCollection, BoneIndices);
1026 Вызывает Selection.ConvertSelectionToClusterNodes()
1028 Перебор — for (const int32 ClusterIndex : Selection.GetSelectedBones())
1030   Вызывает AllPoints.Append(GenerateGridSites(GeometryCollection, ClusterIndex, GridX, GridY, GridZ))
1032 Возвращает AllPoints
```

<a id="sym-244874"></a>

## FFractureEngineClustering::GenerateGridSites

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 1035 · function

```
TArray<FVector> FFractureEngineClustering::GenerateGridSites(const FGeometryCollection & GeometryCollection,const int32 ClusterIndex,const int32 InGridX,const int32 InGridY,const int32 InGridZ,FBox * OutBounds)
```

AST · строки 1035–1078

```
1043 Объявляет — TArray<FVector> PartitionPositions;
1045 Объявляет — FBox Bounds = FVoronoiPartitioner::GenerateBounds(&GeometryCollection, ClusterIndex);
1046 Если (OutBounds)
1048   Записывает в *OutBounds значение Bounds
1050 Объявляет — int32 GridX = FMath::Max(1, InGridX);
1051 Объявляет — int32 GridY = FMath::Max(1, InGridY);
1052 Объявляет — int32 GridZ = FMath::Max(1, InGridZ);
1053 Вызывает PartitionPositions.Reserve(GridX * GridY * GridZ)
1055 Объявляет — auto StepToParam = [](int32 Step, int32 NumSteps) -> double { return (double(Step) + .5) / double(NumSteps); };
1060 Цикл — for (int32 StepX = 0; StepX < GridX; ++StepX)
1062   Объявляет — double Xt = StepToParam(StepX, GridX);
1063   Объявляет — double X = FMath::Lerp(Bounds.Min.X, Bounds.Max.X, Xt);
1064   Цикл — for (int32 StepY = 0; StepY < GridY; ++StepY)
1066     Объявляет — double Yt = StepToParam(StepY, GridY);
1067     Объявляет — double Y = FMath::Lerp(Bounds.Min.Y, Bounds.Max.Y, Yt);
1068     Цикл — for (int32 StepZ = 0; StepZ < GridZ; ++StepZ)
1070       Объявляет — double Zt = StepToParam(StepZ, GridZ);
1071       Объявляет — double Z = FMath::Lerp(Bounds.Min.Z, Bounds.Max.Z, Zt);
1072       Вызывает PartitionPositions.Emplace(X, Y, Z)
1077 Возвращает PartitionPositions
```

<a id="sym-244875"></a>

## FFractureEngineClustering::GenerateGridSites::__anond7c7bacc0902

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 1056 · function

```
double FFractureEngineClustering::GenerateGridSites::__anond7c7bacc0902(int32 Step, int32 NumSteps)
```

Лямбда AST · строки 1056–1058

```
1055 Захват лямбды — []
1057 Возвращает (double(Step) + .5) / double(NumSteps)
```

<a id="sym-244876"></a>

## FFractureEngineClustering::ClusterSelected

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 1081 · function

```
bool FFractureEngineClustering::ClusterSelected(FGeometryCollection & GeometryCollection,TArray<int32> & Selection)
```

AST · строки 1081–1115

```
1085 Если (GeometryCollection.NumElements(FGeometryCollection::TransformGroup) == 0)
1087   Возвращает false
1090 Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade SelectionFacade(GeometryCollection);
1091 Вызывает SelectionFacade.RemoveRootNodes(Selection)
1092 Вызывает SelectionFacade.Sanitize(Selection)
1094 Если (Selection.Num() <= 1)
1097   Возвращает false
1100 Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(GeometryCollection);
1101 Объявляет — int32 StartTransformCount = GeometryCollection.NumElements(FGeometryCollection::TransformGroup);
1102 Объявляет — int32 LowestCommonAncestor = FGeometryCollectionClusteringUtility::FindLowestCommonAncestor(&GeometryCollection, Selection);
1104 Если (LowestCommonAncestor != INDEX_NONE)
1106   Вызывает FGeometryCollectionClusteringUtility::ClusterBonesUnderNewNodeWithParent(&GeometryCollection, LowestCommonAncestor, Selection, true)
1107   Вызывает GeometryCollection::GenerateTemporaryGuids(&GeometryCollection, StartTransformCount, true)
1108   Вызывает FGeometryCollectionClusteringUtility::RemoveDanglingClusters(&GeometryCollection)
1109   Вызывает HierarchyFacade.GenerateLevelAttribute()
1111   Возвращает true
1114 Возвращает false
```

<a id="sym-244877"></a>

## FFractureEngineClustering::MergeSelectedClusters

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 1117 · function

```
bool FFractureEngineClustering::MergeSelectedClusters(FGeometryCollection & GeometryCollection,TArray<int32> & Selection)
```

AST · строки 1117–1193

```
1119 Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(GeometryCollection);
1122 Если (Selection.Num() <= 1)
1124   Возвращает false
1127 Объявляет — const int32 NumTransforms = GeometryCollection.NumElements(FGeometryCollection::TransformGroup);
1128 Если (Selection.Num() > NumTransforms)
1130   Возвращает false
1133 Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade SelectionFacade(GeometryCollection);
1134 Вызывает SelectionFacade.ConvertEmbeddedSelectionToParents(Selection)
1137 Объявляет — TArray<int32> ChildBones;
1138 Объявляет — int32 StartTransformCount = GeometryCollection.NumElements(FGeometryCollection::TransformGroup);
1139 Вызывает ChildBones.Reserve(StartTransformCount)
1140 Объявляет — bool bHasClusters = false;
1141 Перебор — for (int32 Select : Selection)
1143   Если (GeometryCollection.SimulationType[Select] == FGeometryCollection::ESimulationTypes::FST_Clustered)
1145     Записывает в bHasClusters значение true
1146     Вызывает ChildBones.Append(HierarchyFacade.GetChildrenAsArray(Select))
1148   Иначе
1150     Вызывает ChildBones.Add(Select)
1155 Если (!bHasClusters)
1158   Объявляет — const int32 LowestCommonAncestor = FGeometryCollectionClusteringUtility::FindLowestCommonAncestor(&GeometryCollection, Selection);
1159   Если (LowestCommonAncestor != INDEX_NONE && HierarchyFacade.GetParent(LowestCommonAncestor) != INDEX_NONE)
1161     Вызывает FGeometryCollectionClusteringUtility::ClusterBonesUnderNewNodeWithParent(&GeometryCollection, LowestCommonAncestor, Selection, true)
1162     Вызывает GeometryCollection::GenerateTemporaryGuids(&GeometryCollection, StartTransformCount, true)
1163     Вызывает Selection.SetNum(1)
1164     Записывает в Selection[0] значение LowestCommonAncestor
1165     Если (FGeometryCollectionClusteringUtility::RemoveDanglingClusters(&GeometryCollection))
1168       Вызывает Selection.Empty()
1170     Вызывает HierarchyFacade.GenerateLevelAttribute()
1171     Возвращает true
1174 Иначе
1176   Объявляет — int32 MergeNode = FGeometryCollectionClusteringUtility::PickBestNodeToMergeTo(&GeometryCollection, Selection);
1177   Если (MergeNode >= 0)
1179     Вызывает FGeometryCollectionClusteringUtility::ClusterBonesUnderExistingNode(&GeometryCollection, MergeNode, ChildBones)
1180     Вызывает Selection.SetNum(1)
1181     Записывает в Selection[0] значение MergeNode
1182     Если (FGeometryCollectionClusteringUtility::RemoveDanglingClusters(&GeometryCollection))
1185       Вызывает Selection.Empty()
1187     Вызывает HierarchyFacade.GenerateLevelAttribute()
1188     Возвращает true
1192 Возвращает false
```

<a id="sym-244878"></a>

## FFractureEngineClustering::ClusterMagnet

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineClustering.cpp, строка 1196 · function

```
bool FFractureEngineClustering::ClusterMagnet(FGeometryCollection & GeometryCollection,TArray<int32> & InOutSelection,int32 Iterations)
```

AST · строки 1196–1265

```
1202 Объявляет — using namespace UE::Private::ClusterMagnet;
1204 Если (GeometryCollection.NumElements(FGeometryCollection::TransformGroup) == 0)
1206   Возвращает false
1209 Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(GeometryCollection);
1210 Вызывает HierarchyFacade.GenerateLevelAttribute()
1211 Объявляет — const TManagedArray<int32>& Levels = GeometryCollection.GetAttribute<int32>("Level", FGeometryCollection::TransformGroup);
1213 Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade SelectionFacade(GeometryCollection);
1214 Вызывает SelectionFacade.Sanitize(InOutSelection)
1215 Вызывает SelectionFacade.ConvertEmbeddedSelectionToParents(InOutSelection)
1217 Объявляет — const TManagedArray<TSet<int32>>& Children = GeometryCollection.Children;
1218 Объявляет — TMap<int32, TArray<int32>> ClusteredSelection = SelectionFacade.GetClusteredSelections(InOutSelection);
1220 Перебор — for (TPair<int32, TArray<int32>>& Group : ClusteredSelection)
1222   Если (Group.Key == INDEX_NONE)
1224     Переходит к следующей итерации — continue;
1228   Объявляет — TMap<int32, TSet<int32>> TopNodeConnectivity = InitializeConnectivity(Children[Group.Key], &GeometryCollection, Levels[Group.Key]+1);
1231   Объявляет — TArray<FClusterMagnet> ClusterMagnets;
1232   Объявляет — TSet<int32> RemainingPool;
1233   Вызывает SeparateClusterMagnets(Children[Group.Key], Group.Value, TopNodeConnectivity, ClusterMagnets, RemainingPool)
1235   Цикл — for (int32 Iteration = 0; Iteration < Iterations; ++Iteration)
1237     Объявляет — bool bNeighborsAbsorbed = false;
1240     Перебор — for (FClusterMagnet& ClusterMagnet : ClusterMagnets)
1242       Обновляет bNeighborsAbsorbed операцией |= с AbsorbClusterNeighbors(TopNodeConnectivity, ClusterMagnet, RemainingPool)
1246     Если (!bNeighborsAbsorbed)
1248       Выходит из ближайшего цикла или switch — break;
1253   Перебор — for (const FClusterMagnet& ClusterMagnet : ClusterMagnets)
1255     Если (ClusterMagnet.ClusteredNodes.Num() > 1)
1257       Объявляет — TArray<int32> NewChildren = ClusterMagnet.ClusteredNodes.Array();
1258       Вызывает NewChildren.Sort()
1259       Вызывает FGeometryCollectionClusteringUtility::ClusterBonesUnderNewNode(&GeometryCollection, NewChildren[0], NewChildren, false, false)
1264 Возвращает true
```

<a id="sym-244879"></a>

## __anon0faa9c1f0111::AppendConvexHullToCompactDynamicMesh

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 25 · function

```
void __anon0faa9c1f0111::AppendConvexHullToCompactDynamicMesh(const::Chaos::FConvex * InConvexHull,UE::Geometry::FDynamicMesh3 & Mesh,FTransform * OptionalTransform=nullptr,bool bFixNonmanifoldWithDuplicates=false,bool bInvertFaces=false,bool bRecompute=false)
```

AST · строки 25–90

```
28 Вызывает check(Mesh.IsCompact())
30 Объявляет — const int32 NumV = InConvexHull->NumVertices();
31 Объявляет — const int32 NumP = InConvexHull->NumPlanes();
32 Объявляет — int32 StartV = Mesh.MaxVertexID();
33 Цикл — for (int32 VIdx = 0; VIdx < NumV; ++VIdx)
35   Объявляет — FVector3d V = (FVector3d)InConvexHull->GetVertex(VIdx);
36   Если (OptionalTransform)
38     Записывает в V значение OptionalTransform->TransformPosition(V)
40   Объявляет — int32 MeshVIdx = Mesh.AppendVertex(V);
41   Вызывает checkSlow(MeshVIdx == VIdx + StartV)
45 Если (bRecompute)
47   Объявляет — UE::Geometry::FConvexHull3d Hull;
48   Вызывает Hull.Solve(NumV, [InConvexHull](int32 VID) { return (FVector)InConvexHull->GetVertex(VID); })
49   Объявляет — const TArray<UE::Geometry::FIndex3i>& Tris = Hull.GetTriangles();
50   Цикл — for (int32 TriIdx = 0; TriIdx < Tris.Num(); ++TriIdx)
52     Объявляет — UE::Geometry::FIndex3i OffsetTri = Tris[TriIdx].GetOffsetBy(StartV);
53     Если (!bInvertFaces)
55       Вызывает Swap(OffsetTri.B, OffsetTri.C)
57     Вызывает Mesh.AppendTriangle(OffsetTri)
59   Завершает вызов без значения
63 Объявляет — const ::Chaos::FConvexStructureData& ConvexStructure = InConvexHull->GetStructureData();
64 Цикл — for (int32 PIdx = 0; PIdx < NumP; ++PIdx)
66   Объявляет — const int32 NumFaceV = ConvexStructure.NumPlaneVertices(PIdx);
67   Объявляет — const int32 V0 = StartV + ConvexStructure.GetPlaneVertex(PIdx, 0);
68   Цикл — for (int32 SubIdx = 1; SubIdx + 1 < NumFaceV; ++SubIdx)
70     Объявляет — int32 V1 = StartV + ConvexStructure.GetPlaneVertex(PIdx, SubIdx);
71     Объявляет — int32 V2 = StartV + ConvexStructure.GetPlaneVertex(PIdx, SubIdx + 1);
72     Если (bInvertFaces)
74       Вызывает Swap(V1, V2)
76     Объявляет — int32 ResultTID = Mesh.AppendTriangle(UE::Geometry::FIndex3i(V0, V1, V2));
77     Если (bFixNonmanifoldWithDuplicates && ResultTID == UE::Geometry::FDynamicMesh3::NonManifoldID)
81       Объявляет — UE::Geometry::FIndex3i DuplicateVerts( Mesh.AppendVertex(Mesh.GetVertex(V0)), Mesh.AppendVertex(Mesh.GetVertex(V1)), Mesh.AppendVertex(Mesh.GetVertex(V2)) );
86       Вызывает Mesh.AppendTriangle(DuplicateVerts)
```

<a id="sym-244880"></a>

## __anon0faa9c1f0111::AppendConvexHullToCompactDynamicMesh::__anon0faa9c1f0202

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 48 · function

```
__anon0faa9c1f0111::AppendConvexHullToCompactDynamicMesh::__anon0faa9c1f0202(int32 VID)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — [InConvexHull]
48 Возвращает (FVector)InConvexHull->GetVertex(VID)
```

<a id="sym-244881"></a>

## __anon0faa9c1f0111::ConvexHullToDynamicMesh

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 92 · function

```
UE::Geometry::FDynamicMesh3 __anon0faa9c1f0111::ConvexHullToDynamicMesh(const::Chaos::FConvex * InConvexHull)
```

AST · строки 92–97

```
94 Объявляет — UE::Geometry::FDynamicMesh3 Mesh;
95 Вызывает AppendConvexHullToCompactDynamicMesh(InConvexHull, Mesh)
96 Возвращает Mesh
```

<a id="sym-244882"></a>

## UE::FractureEngine::Convex::GetConvexHullsAsDynamicMesh

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 102 · function

```
bool UE::FractureEngine::Convex::GetConvexHullsAsDynamicMesh(const FManagedArrayCollection & Collection,UE::Geometry::FDynamicMesh3 & OutMesh,bool bRestrictToSelection,const TArrayView<const int32> TransformSelection,bool bRecomputeHulls)
```

AST · строки 102–154

```
104 Вызывает OutMesh.Clear()
106 Если (!FGeometryCollectionConvexUtility::HasConvexHullData(&Collection))
109   Возвращает false
112 Объявляет — const TManagedArray<TSet<int32>>& TransformToConvexInds = Collection.GetAttribute<TSet<int32>>("TransformToConvexIndices", FTransformCollection::TransformGroup);
113 Объявляет — const TManagedArray<Chaos::FConvexPtr>& ConvexHulls = Collection.GetAttribute<Chaos::FConvexPtr>(FGeometryCollection::ConvexHullAttribute, FGeometryCollection::ConvexGroup);
115 Объявляет — GeometryCollection::Facades::FCollectionTransformFacade TransformFacade(Collection);
116 Объявляет — TArray<FTransform> GlobalTransformArray = TransformFacade.ComputeCollectionSpaceTransforms();
118 Объявляет — auto AppendBone = [&TransformToConvexInds, &ConvexHulls, &GlobalTransformArray, &OutMesh, bRecomputeHulls](int32 BoneIdx) -> bool { if (BoneIdx < 0 || BoneIdx >= TransformToConvexInds.Num()) { // invalid bone index return false; } for (int32 ConvexIdx : TransformToConvexInds[BoneIdx]) { constexpr bool bConvertNonManifold = true; // Add non-manifold faces so they are still included in the debug visualization constexpr bool bInvertFaces = true; // FConvex mesh data appears to have opposite default winding from what we expect for triangle meshes AppendConvexHullToCompactDynamicMesh(ConvexHulls[ConvexIdx].GetReference(), OutMesh, &GlobalTransformArray[BoneIdx], bConvertNonManifold, bInvertFaces, bRecomputeHulls); } return true; };
134 Объявляет — bool bNoFailures = true;
136 Если (bRestrictToSelection)
138   Перебор — for (int32 BoneIdx : TransformSelection)
140     Объявляет — bool bSuccess = AppendBone(BoneIdx);
141     Записывает в bNoFailures значение bNoFailures && bSuccess
144 Иначе
146   Цикл — for (int32 BoneIdx = 0; BoneIdx < Collection.NumElements(FGeometryCollection::TransformGroup); ++BoneIdx)
148     Объявляет — bool bSuccess = AppendBone(BoneIdx);
149     Записывает в bNoFailures значение bNoFailures && bSuccess
153 Возвращает bNoFailures
```

<a id="sym-244883"></a>

## UE::FractureEngine::Convex::GetConvexHullsAsDynamicMesh::__anon0faa9c1f0302

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 119 · function

```
bool UE::FractureEngine::Convex::GetConvexHullsAsDynamicMesh::__anon0faa9c1f0302(int32 BoneIdx)
```

Лямбда AST · строки 119–132

```
118 Захват лямбды — [&TransformToConvexInds, &ConvexHulls, &GlobalTransformArray, &OutMesh, bRecomputeHulls]
120 Если (BoneIdx < 0 || BoneIdx >= TransformToConvexInds.Num())
123   Возвращает false
125 Перебор — for (int32 ConvexIdx : TransformToConvexInds[BoneIdx])
127   Объявляет — constexpr bool bConvertNonManifold = true;
128   Объявляет — constexpr bool bInvertFaces = true;
129   Вызывает AppendConvexHullToCompactDynamicMesh(ConvexHulls[ConvexIdx].GetReference(), OutMesh, &GlobalTransformArray[BoneIdx], bConvertNonManifold, bInvertFaces, bRecomputeHulls)
131 Возвращает true
```

<a id="sym-244884"></a>

## UE::FractureEngine::Convex::GetConvexHullsAsDynamicMeshes

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 156 · function

```
bool UE::FractureEngine::Convex::GetConvexHullsAsDynamicMeshes(const FManagedArrayCollection & Collection,TArray<UE::Geometry::FDynamicMesh3> & OutMeshes,bool bRestrictToSelection,const TArrayView<const int32> TransformSelection,bool bRecomputeHulls)
```

AST · строки 156–209

```
158 Вызывает OutMeshes.Reset()
160 Если (!FGeometryCollectionConvexUtility::HasConvexHullData(&Collection))
163   Возвращает false
166 Объявляет — const TManagedArray<TSet<int32>>& TransformToConvexInds = Collection.GetAttribute<TSet<int32>>("TransformToConvexIndices", FTransformCollection::TransformGroup);
167 Объявляет — const TManagedArray<Chaos::FConvexPtr>& ConvexHulls = Collection.GetAttribute<Chaos::FConvexPtr>(FGeometryCollection::ConvexHullAttribute, FGeometryCollection::ConvexGroup);
169 Объявляет — GeometryCollection::Facades::FCollectionTransformFacade TransformFacade(Collection);
170 Объявляет — TArray<FTransform> GlobalTransformArray = TransformFacade.ComputeCollectionSpaceTransforms();
172 Объявляет — auto AppendBone = [&TransformToConvexInds, &ConvexHulls, &GlobalTransformArray, &OutMeshes, bRecomputeHulls](int32 BoneIdx) -> bool { if (BoneIdx < 0 || BoneIdx >= TransformToConvexInds.Num()) { // invalid bone index return false; } for (int32 ConvexIdx : TransformToConvexInds[BoneIdx]) { constexpr bool bConvertNonManifold = true; // Add non-manifold faces so they are still included in the debug visualization constexpr bool bInvertFaces = true; // FConvex mesh data appears to have opposite default winding from what we expect for triangle meshes UE::Geometry::FDynamicMesh3& DynamicMesh = OutMeshes.AddDefaulted_GetRef(); AppendConvexHullToCompactDynamicMesh(ConvexHulls[ConvexIdx].GetReference(), DynamicMesh, &GlobalTransformArray[BoneIdx], bConvertNonManifold, bInvertFaces, bRecomputeHulls); } return true; };
189 Объявляет — bool bNoFailures = true;
191 Если (bRestrictToSelection)
193   Перебор — for (int32 BoneIdx : TransformSelection)
195     Объявляет — bool bSuccess = AppendBone(BoneIdx);
196     Записывает в bNoFailures значение bNoFailures && bSuccess
199 Иначе
201   Цикл — for (int32 BoneIdx = 0; BoneIdx < Collection.NumElements(FGeometryCollection::TransformGroup); ++BoneIdx)
203     Объявляет — bool bSuccess = AppendBone(BoneIdx);
204     Записывает в bNoFailures значение bNoFailures && bSuccess
208 Возвращает bNoFailures
```

<a id="sym-244885"></a>

## UE::FractureEngine::Convex::GetConvexHullsAsDynamicMeshes::__anon0faa9c1f0402

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 173 · function

```
bool UE::FractureEngine::Convex::GetConvexHullsAsDynamicMeshes::__anon0faa9c1f0402(int32 BoneIdx)
```

Лямбда AST · строки 173–187

```
172 Захват лямбды — [&TransformToConvexInds, &ConvexHulls, &GlobalTransformArray, &OutMeshes, bRecomputeHulls]
174 Если (BoneIdx < 0 || BoneIdx >= TransformToConvexInds.Num())
177   Возвращает false
179 Перебор — for (int32 ConvexIdx : TransformToConvexInds[BoneIdx])
181   Объявляет — constexpr bool bConvertNonManifold = true;
182   Объявляет — constexpr bool bInvertFaces = true;
183   Объявляет — UE::Geometry::FDynamicMesh3& DynamicMesh = OutMeshes.AddDefaulted_GetRef();
184   Вызывает AppendConvexHullToCompactDynamicMesh(ConvexHulls[ConvexIdx].GetReference(), DynamicMesh, &GlobalTransformArray[BoneIdx], bConvertNonManifold, bInvertFaces, bRecomputeHulls)
186 Возвращает true
```

<a id="sym-244886"></a>

## UE::FractureEngine::Convex::SimplifyConvexHulls

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 212 · function

```
bool UE::FractureEngine::Convex::SimplifyConvexHulls(FManagedArrayCollection & Collection,const FSimplifyHullSettings & Settings,bool bRestrictToSelection,const TArrayView<const int32> TransformSelection)
```

AST · строки 212–263

```
214 Если (!FGeometryCollectionConvexUtility::HasConvexHullData(&Collection))
217   Возвращает false
220 Объявляет — TManagedArray<TSet<int32>>& TransformToConvexInds = Collection.ModifyAttribute<TSet<int32>>("TransformToConvexIndices", FTransformCollection::TransformGroup);
221 Объявляет — TManagedArray<Chaos::FConvexPtr>& ConvexHulls = Collection.ModifyAttribute<Chaos::FConvexPtr>(FGeometryCollection::ConvexHullAttribute, FGeometryCollection::ConvexGroup);
223 Объявляет — auto SimplifyBone = [&TransformToConvexInds, &ConvexHulls, &Settings](int32 BoneIdx) -> bool { if (BoneIdx < 0 || BoneIdx >= TransformToConvexInds.Num()) { // invalid bone index return false; } bool bNoFailures = true; for (int32 ConvexIdx : TransformToConvexInds[BoneIdx]) { // Note: We construct a new convex to hold the simplified result, rather than directly overwriting the old result // to make sure that cached collections holding the same FConvexPtr aren't accidentally updated w/ the simplfied version Chaos::FConvexPtr SimplifiedConvex(new Chaos::FConvex); bool bSuccess = SimplifyConvexHull(ConvexHulls[ConvexIdx].GetReference(), SimplifiedConvex.GetReference(), Settings); ConvexHulls[ConvexIdx] = SimplifiedConvex; bNoFailures = bNoFailures && bSuccess; } return bNoFailures; };
243 Объявляет — bool bNoFailures = true;
245 Если (bRestrictToSelection)
247   Перебор — for (int32 BoneIdx : TransformSelection)
249     Объявляет — bool bSuccess = SimplifyBone(BoneIdx);
250     Записывает в bNoFailures значение bNoFailures && bSuccess
253 Иначе
255   Цикл — for (int32 BoneIdx = 0; BoneIdx < Collection.NumElements(FGeometryCollection::TransformGroup); ++BoneIdx)
257     Объявляет — bool bSuccess = SimplifyBone(BoneIdx);
258     Записывает в bNoFailures значение bNoFailures && bSuccess
262 Возвращает bNoFailures
```

<a id="sym-244887"></a>

## UE::FractureEngine::Convex::SimplifyConvexHulls::__anon0faa9c1f0502

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 224 · function

```
bool UE::FractureEngine::Convex::SimplifyConvexHulls::__anon0faa9c1f0502(int32 BoneIdx)
```

Лямбда AST · строки 224–241

```
223 Захват лямбды — [&TransformToConvexInds, &ConvexHulls, &Settings]
225 Если (BoneIdx < 0 || BoneIdx >= TransformToConvexInds.Num())
228   Возвращает false
230 Объявляет — bool bNoFailures = true;
231 Перебор — for (int32 ConvexIdx : TransformToConvexInds[BoneIdx])
235   Объявляет — Chaos::FConvexPtr SimplifiedConvex(new Chaos::FConvex);
236   Объявляет — bool bSuccess = SimplifyConvexHull(ConvexHulls[ConvexIdx].GetReference(), SimplifiedConvex.GetReference(), Settings);
237   Записывает в ConvexHulls[ConvexIdx] значение SimplifiedConvex
238   Записывает в bNoFailures значение bNoFailures && bSuccess
240 Возвращает bNoFailures
```

<a id="sym-244888"></a>

## UE::FractureEngine::Convex::SimplifyConvexHull

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 265 · function

```
bool UE::FractureEngine::Convex::SimplifyConvexHull(const::Chaos::FConvex * InConvexHull,::Chaos::FConvex * OutConvexHull,const FSimplifyHullSettings & Settings)
```

AST · строки 265–458

```
267 Если (!InConvexHull || !OutConvexHull || !InConvexHull->HasStructureData())
269   Возвращает false
272 Объявляет — const ::Chaos::FConvexStructureData& ConvexStructure = InConvexHull->GetStructureData();
273 Объявляет — const int32 NumP = InConvexHull->NumPlanes();
276 Объявляет — int32 ExpectNumT = 0;
277 Цикл — for (int32 PIdx = 0; PIdx < NumP; ++PIdx)
279   Объявляет — const int32 NumFaceV = ConvexStructure.NumPlaneVertices(PIdx);
280   Обновляет ExpectNumT операцией += с FMath::Max(0, NumFaceV - 2)
282 Если (Settings.bUseTargetTriangleCount && ExpectNumT <= Settings.TargetTriangleCount)
284   Если (OutConvexHull != InConvexHull)
286     Записывает в *OutConvexHull значение MoveTemp(*InConvexHull->RawCopyAsConvex())
288   Возвращает true
291 Если (Settings.SimplifyMethod == EConvexHullSimplifyMethod::MeshQSlim)
294   Объявляет — UE::Geometry::FDynamicMesh3 Mesh = ConvexHullToDynamicMesh(InConvexHull);
297   Объявляет — UE::Geometry::FVolPresMeshSimplification Simplifier(&Mesh);
299   Записывает в Simplifier.CollapseMode значение Settings.bUseExistingVertexPositions ? UE::Geometry::FVolPresMeshSimplification::ESimplificationCollapseModes::MinimalExistingVertexError : UE::Geometry::FVolPresMeshSimplification::ESimplificationCollapseModes::MinimalQuadricPositionError
303   Если (Settings.bUseGeometricTolerance)
305     Записывает в Simplifier.GeometricErrorConstraint значение UE::Geometry::FVolPresMeshSimplification::EGeometricErrorCriteria::PredictedPointToProjectionTarget
306     Записывает в Simplifier.GeometricErrorTolerance значение Settings.ErrorTolerance
308   Если (Settings.bUseGeometricTolerance)
311     Объявляет — UE::Geometry::FDynamicMesh3 ProjectionTargetMesh(Mesh);
312     Объявляет — UE::Geometry::FDynamicMeshAABBTree3 ProjectionTargetSpatial(&ProjectionTargetMesh, true);
313     Объявляет — UE::Geometry::FMeshProjectionTarget ProjTarget(&ProjectionTargetMesh, &ProjectionTargetSpatial);
314     Вызывает Simplifier.SetProjectionTarget(&ProjTarget)
315     Объявляет — int32 TargetTriCount = Settings.bUseTargetTriangleCount ? Settings.TargetTriangleCount : 4;
316     Вызывает Simplifier.SimplifyToTriangleCount(TargetTriCount)
318   Иначе
318     Если (Settings.bUseTargetTriangleCount)
320       Вызывает Simplifier.SimplifyToTriangleCount(Settings.TargetTriangleCount)
322     Иначе
325       Вызывает Simplifier.SimplifyToMaxError(Settings.ErrorTolerance * Settings.ErrorTolerance)
328   Объявляет — TArray<::Chaos::FVec3f> NewConvexVerts;
329   Вызывает NewConvexVerts.Reserve(Mesh.VertexCount())
330   Перебор — for (int32 VIdx : Mesh.VertexIndicesItr())
332     Вызывает NewConvexVerts.Add((::Chaos::FVec3f)Mesh.GetVertex(VIdx))
334   Записывает в *OutConvexHull значение ::Chaos::FConvex(NewConvexVerts, InConvexHull->GetMargin(), ::Chaos::FConvexBuilder::EBuildMethod::Default)
336 Иначе
336   Если (Settings.SimplifyMethod == EConvexHullSimplifyMethod::AngleTolerance)
338     Объявляет — FDisjointSet PlaneGroups(NumP);
339     Объявляет — TArray<FVector> PlaneNormals;
339     Вызывает PlaneNormals.SetNumUninitialized(NumP)
340     Объявляет — TArray<double> PlaneAreas;
340     Вызывает PlaneAreas.SetNumUninitialized(NumP)
341     Цикл — for (int32 PlaneIdx = 0; PlaneIdx < NumP; ++PlaneIdx)
343       Объявляет — Chaos::FVec3 Pos, Normal;
344       Вызывает InConvexHull->GetPlaneNX(PlaneIdx, Normal, Pos)
345       Записывает в PlaneNormals[PlaneIdx] значение (FVector)Normal
346       Объявляет — Chaos::FVec3 V0 = InConvexHull->GetVertex(InConvexHull->GetPlaneVertex(PlaneIdx, 0));
347       Объявляет — double AreaSum = 0;
348       Цикл — for (int32 SubIdx = 1; SubIdx + 1 < InConvexHull->NumPlaneVertices(PlaneIdx); ++SubIdx)
350         Объявляет — Chaos::FVec3 V1 = InConvexHull->GetVertex(InConvexHull->GetPlaneVertex(PlaneIdx, SubIdx));
351         Объявляет — Chaos::FVec3 V2 = InConvexHull->GetVertex(InConvexHull->GetPlaneVertex(PlaneIdx, SubIdx+1));
352         Обновляет AreaSum операцией += с UE::Geometry::VectorUtil::Area(V0, V1, V2)
354       Записывает в PlaneAreas[PlaneIdx] значение AreaSum
357     Объявляет — int32 NumEdges = InConvexHull->NumEdges();
358     Объявляет — UE::Geometry::FIndexPriorityQueue EdgeQueue(NumEdges);
360     Объявляет — const double AreaThreshold = FMath::Max(UE_DOUBLE_KINDA_SMALL_NUMBER, Settings.SmallAreaThreshold);
361     Объявляет — auto GetMergeWeight = [&InConvexHull, &PlaneGroups, &PlaneAreas, &PlaneNormals, AreaThreshold](int32 EdgeIdx, bool bHasGroups) -> float { int32 P[2]{ InConvexHull->GetEdgePlane(EdgeIdx, 0), InConvexHull->GetEdgePlane(EdgeIdx, 1) }; if (bHasGroups) { P[0] = PlaneGroups.Find(P[0]); P[1] = PlaneGroups.Find(P[1]); if (P[0] == P[1]) { // return a value higher than the max possible angle threshold if the plane groups are already merged constexpr float CannotMergeValue = 4; return CannotMergeValue; } } // Planes with small area can be merged into any neighbor (e.g., to filter degenerate or less meaningful normals) if (PlaneAreas[P[0]] < AreaThreshold || PlaneAreas[P[1]] < AreaThreshold) { return 0; } float NormalAlignment = 1 - float(PlaneNormals[P[0]].Dot(PlaneNormals[P[1]])); return NormalAlignment; };
384     Объявляет — const float Threshold = 1 - FMath::Cos(FMath::DegreesToRadians(Settings.AngleThreshold));
385     Цикл — for (int32 EdgeIdx = 0; EdgeIdx < NumEdges; ++EdgeIdx)
387       Объявляет — float Wt = GetMergeWeight(EdgeIdx, false);
388       Если (Wt < Threshold)
390         Вызывает EdgeQueue.Insert(EdgeIdx, Wt)
394     Объявляет — int32 NumRemainingPlanes = NumP;
395     Цикл с условием — while (EdgeQueue.GetCount() > 0)
397       Объявляет — int32 EdgeIdx = EdgeQueue.Dequeue();
398       Объявляет — float Wt = GetMergeWeight(EdgeIdx, true);
399       Если (Wt < Threshold)
401         Объявляет — int32 P[2]{ PlaneGroups.Find(InConvexHull->GetEdgePlane(EdgeIdx, 0)), PlaneGroups.Find(InConvexHull->GetEdgePlane(EdgeIdx, 1)) };
402         Вызывает PlaneGroups.Union(P[0], P[1])
403         Объявляет — int32 Parent = PlaneGroups.Find(P[0]);
404         Объявляет — FVector Normal = PlaneNormals[P[0]] * PlaneAreas[P[0]] + PlaneNormals[P[1]] * PlaneAreas[P[1]];
405         Вызывает Normal.Normalize()
406         Объявляет — double AreaSum = PlaneAreas[P[0]] + PlaneAreas[P[1]];
407         Записывает в PlaneNormals[Parent] значение Normal
408         Записывает в PlaneAreas[Parent] значение AreaSum
409         Операция — NumRemainingPlanes--
411       Если (NumRemainingPlanes < Settings.TargetTriangleCount)
413         Выходит из ближайшего цикла или switch — break;
417     Объявляет — TArray<::Chaos::FVec3f> NewConvexVerts;
418     Объявляет — int32 NumV = InConvexHull->NumVertices();
419     Вызывает NewConvexVerts.Reserve(NumV)
423     Объявляет — TArray<FIntVector> VertPlaneGroups;
424     Вызывает VertPlaneGroups.Init(FIntVector(-1, -1, -1), NumV)
425     Цикл — for (int32 PIdx = 0; PIdx < NumP; ++PIdx)
427       Объявляет — int32 Group = PlaneGroups.Find(PIdx);
428       Объявляет — int32 NumFaceVert = InConvexHull->NumPlaneVertices(PIdx);
429       Цикл — for (int32 SubIdx = 0; SubIdx < NumFaceVert; ++SubIdx)
431         Объявляет — int32 VIdx = InConvexHull->GetPlaneVertex(PIdx, SubIdx);
432         Цикл — for (int32 Idx = 0; Idx < 3; ++Idx)
434           Если (VertPlaneGroups[VIdx][Idx] == -1)
436             Записывает в VertPlaneGroups[VIdx][Idx] значение Group
437             Выходит из ближайшего цикла или switch — break;
439           Иначе
439             Если (VertPlaneGroups[VIdx][Idx] == Group)
441               Выходит из ближайшего цикла или switch — break;
446     Цикл — for (int32 VIdx = 0; VIdx < NumV; ++VIdx)
448       Если (VertPlaneGroups[VIdx][2] > -1)
450         Вызывает NewConvexVerts.Add(InConvexHull->GetVertex(VIdx))
454     Записывает в *OutConvexHull значение ::Chaos::FConvex(NewConvexVerts, InConvexHull->GetMargin(), ::Chaos::FConvexBuilder::EBuildMethod::Default)
457 Возвращает true
```

<a id="sym-244889"></a>

## UE::FractureEngine::Convex::SimplifyConvexHull::__anon0faa9c1f0602

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 362 · function

```
float UE::FractureEngine::Convex::SimplifyConvexHull::__anon0faa9c1f0602(int32 EdgeIdx, bool bHasGroups)
```

Лямбда AST · строки 362–382

```
361 Захват лямбды — [&InConvexHull, &PlaneGroups, &PlaneAreas, &PlaneNormals, AreaThreshold]
363 Объявляет — int32 P[2]{ InConvexHull->GetEdgePlane(EdgeIdx, 0), InConvexHull->GetEdgePlane(EdgeIdx, 1) };
364 Если (bHasGroups)
366   Записывает в P[0] значение PlaneGroups.Find(P[0])
367   Записывает в P[1] значение PlaneGroups.Find(P[1])
368   Если (P[0] == P[1])
371     Объявляет — constexpr float CannotMergeValue = 4;
372     Возвращает CannotMergeValue
376 Если (PlaneAreas[P[0]] < AreaThreshold || PlaneAreas[P[1]] < AreaThreshold)
378   Возвращает 0
380 Объявляет — float NormalAlignment = 1 - float(PlaneNormals[P[0]].Dot(PlaneNormals[P[1]]));
381 Возвращает NormalAlignment
```

<a id="sym-244890"></a>

## UE::FractureEngine::Convex::ComputeConvexHullsNegativeSpace

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 460 · function

```
bool UE::FractureEngine::Convex::ComputeConvexHullsNegativeSpace(FManagedArrayCollection & Collection,UE::Geometry::FSphereCovering & OutNegativeSpace,const UE::Geometry::FNegativeSpaceSampleSettings & Settings,bool bRestrictToSelection,const TArrayView<const int32> TransformSelection,bool bFromRigidTransforms)
```

AST · строки 460–518

```
462 Если (!FGeometryCollectionConvexUtility::HasConvexHullData(&Collection))
464   Возвращает false
467 Объявляет — TManagedArray<TSet<int32>>& TransformToConvexInds = Collection.ModifyAttribute<TSet<int32>>("TransformToConvexIndices", FTransformCollection::TransformGroup);
468 Объявляет — TManagedArray<Chaos::FConvexPtr>& ConvexHulls = Collection.ModifyAttribute<Chaos::FConvexPtr>(FGeometryCollection::ConvexHullAttribute, FGeometryCollection::ConvexGroup);
470 Объявляет — UE::Geometry::FDynamicMesh3 CombinedMesh;
472 Объявляет — GeometryCollection::Facades::FCollectionTransformFacade TransformFacade(Collection);
473 Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade SelectionFacade(Collection);
474 Объявляет — TArray<int> UseSelection;
475 Если (!bRestrictToSelection)
477   Записывает в UseSelection значение bFromRigidTransforms ? SelectionFacade.SelectLeaf() : SelectionFacade.SelectAll()
479 Иначе
481   Вызывает UseSelection.Append(TransformSelection)
482   Если (bFromRigidTransforms)
484     Вызывает SelectionFacade.ConvertSelectionToRigidNodes(UseSelection)
488 Объявляет — TArray<FTransform> GlobalTransformArray = TransformFacade.ComputeCollectionSpaceTransforms();
490 Объявляет — auto ProcessBone = [&TransformToConvexInds, &ConvexHulls, &CombinedMesh, &GlobalTransformArray](int32 BoneIdx) -> bool { if (BoneIdx < 0 || BoneIdx >= TransformToConvexInds.Num()) { // invalid bone index return false; } bool bNoFailures = true; for (int32 ConvexIdx : TransformToConvexInds[BoneIdx]) { constexpr bool bConvertNonManifold = true; // Add non-manifold faces so we don't have holes messing up the sphere covering AppendConvexHullToCompactDynamicMesh(ConvexHulls[ConvexIdx].GetReference(), CombinedMesh, &GlobalTransformArray[BoneIdx], bConvertNonManifold); } return bNoFailures; };
506 Объявляет — bool bNoFailures = true;
507 Перебор — for (int32 BoneIdx : UseSelection)
509   Объявляет — bool bSuccess = ProcessBone(BoneIdx);
510   Записывает в bNoFailures значение bNoFailures && bSuccess
513 Объявляет — UE::Geometry::FDynamicMeshAABBTree3 Tree(&CombinedMesh, true);
514 Объявляет — UE::Geometry::TFastWindingTree<UE::Geometry::FDynamicMesh3> Winding(&Tree, true);
515 Вызывает OutNegativeSpace.AddNegativeSpace(Winding, Settings, true)
517 Возвращает bNoFailures
```

<a id="sym-244891"></a>

## UE::FractureEngine::Convex::ComputeConvexHullsNegativeSpace::__anon0faa9c1f0702

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineConvex.cpp, строка 491 · function

```
bool UE::FractureEngine::Convex::ComputeConvexHullsNegativeSpace::__anon0faa9c1f0702(int32 BoneIdx)
```

Лямбда AST · строки 491–504

```
490 Захват лямбды — [&TransformToConvexInds, &ConvexHulls, &CombinedMesh, &GlobalTransformArray]
492 Если (BoneIdx < 0 || BoneIdx >= TransformToConvexInds.Num())
495   Возвращает false
497 Объявляет — bool bNoFailures = true;
498 Перебор — for (int32 ConvexIdx : TransformToConvexInds[BoneIdx])
500   Объявляет — constexpr bool bConvertNonManifold = true;
501   Вызывает AppendConvexHullToCompactDynamicMesh(ConvexHulls[ConvexIdx].GetReference(), CombinedMesh, &GlobalTransformArray[BoneIdx], bConvertNonManifold)
503 Возвращает bNoFailures
```

<a id="sym-244892"></a>

## FFractureEngineEdit::DeleteBranch

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineEdit.cpp, строка 11 · function

```
void FFractureEngineEdit::DeleteBranch(FGeometryCollection & GeometryCollection,const TArray<int32> & InBoneSelection)
```

AST · строки 11–38

```
13 Объявляет — const FManagedArrayCollection& InCollection = (const FManagedArrayCollection&)GeometryCollection;
14 Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
16 Объявляет — TArray<int32> BoneIndicies = InBoneSelection;
17 Вызывает TransformSelectionFacade.RemoveRootNodes(BoneIndicies)
18 Вызывает TransformSelectionFacade.Sanitize(BoneIndicies)
20 Объявляет — TArray<int32> NodesForDeletion;
21 Объявляет — const TManagedArray<TSet<int32>>& Children = InCollection.GetAttribute<TSet<int32>>("Children", FGeometryCollection::TransformGroup);
23 Перебор — for (int32 BoneIdx : BoneIndicies)
25   Вызывает FGeometryCollectionClusteringUtility::RecursiveAddAllChildren(Children, BoneIdx, NodesForDeletion)
28 Вызывает NodesForDeletion.Sort()
29 Вызывает GeometryCollection.RemoveElements(FGeometryCollection::TransformGroup, NodesForDeletion)
31 Вызывает FGeometryCollectionClusteringUtility::RemoveDanglingClusters(&GeometryCollection)
34 Если (GeometryCollection.HasAttribute("Proximity", FGeometryCollection::GeometryGroup))
36   Вызывает GeometryCollection.RemoveAttribute("Proximity", FGeometryCollection::GeometryGroup)
```

<a id="sym-244893"></a>

## FFractureEngineEdit::SetVisibilityInCollectionFromTransformSelection

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineEdit.cpp, строка 41 · function

```
void FFractureEngineEdit::SetVisibilityInCollectionFromTransformSelection(FManagedArrayCollection & InCollection,const TArray<int32> & InTransformSelection,bool bVisible)
```

AST · строки 41–65

```
43 Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
45 Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = InCollection.GetAttribute<int32>("TransformToGeometryIndex", FGeometryCollection::TransformGroup);
46 Объявляет — const TManagedArray<int32>& FaceStart = InCollection.GetAttribute<int32>("FaceStart", FGeometryCollection::GeometryGroup);
47 Объявляет — const TManagedArray<int32>& FaceCount = InCollection.GetAttribute<int32>("FaceCount", FGeometryCollection::GeometryGroup);
48 Объявляет — TManagedArray<bool>& Visible = InCollection.ModifyAttribute<bool>("Visible", FGeometryCollection::FacesGroup);
50 Объявляет — TArray<int32> TransformIndicies = InTransformSelection;
51 Вызывает TransformSelectionFacade.ConvertSelectionToRigidNodes(TransformIndicies)
53 Перебор — for (int32 Index : TransformIndicies)
56   Если (TransformToGeometryIndex[Index] > INDEX_NONE)
58     Объявляет — int32 CurrFace = FaceStart[TransformToGeometryIndex[Index]];
59     Цикл — for (int32 FaceOffset = 0; FaceOffset < FaceCount[TransformToGeometryIndex[Index]]; ++FaceOffset)
61       Записывает в Visible[CurrFace + FaceOffset] значение bVisible
```

<a id="sym-244894"></a>

## FFractureEngineEdit::SetVisibilityInCollectionFromFaceSelection

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineEdit.cpp, строка 68 · function

```
void FFractureEngineEdit::SetVisibilityInCollectionFromFaceSelection(FManagedArrayCollection & InCollection,const TArray<int32> & InFaceSelection,bool bVisible)
```

AST · строки 68–78

```
70 Объявляет — TManagedArray<bool>& Visible = InCollection.ModifyAttribute<bool>("Visible", FGeometryCollection::FacesGroup);
72 Объявляет — int32 NumFaces = InCollection.NumElements(FGeometryCollection::FacesGroup);
74 Перебор — for (int32 FaceIdx : InFaceSelection)
76   Записывает в Visible[FaceIdx] значение bVisible
```

<a id="sym-244895"></a>

## FFractureEngineEdit::Merge

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineEdit.cpp, строка 81 · function

```
void FFractureEngineEdit::Merge(FGeometryCollection & GeometryCollection,const TArray<int32> & InBoneSelection)
```

AST · строки 81–99

```
83 Объявляет — const FManagedArrayCollection& InCollection = (const FManagedArrayCollection&)GeometryCollection;
84 Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
86 Объявляет — TArray<int32> BoneIndicies = InBoneSelection;
87 Вызывает TransformSelectionFacade.Sanitize(BoneIndicies)
89 Объявляет — const TArray<int32>& NodesForMerge = InBoneSelection;
91 Объявляет — constexpr bool bBooleanUnion = false;
92 Вызывает MergeAllSelectedBones(GeometryCollection, NodesForMerge, bBooleanUnion)
95 Если (GeometryCollection.HasAttribute("Proximity", FGeometryCollection::GeometryGroup))
97   Вызывает GeometryCollection.RemoveAttribute("Proximity", FGeometryCollection::GeometryGroup)
```

<a id="sym-244896"></a>

## UE::Private::FractureHelpers::GenerateVoronoiSites

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 22 · function

```
void UE::Private::FractureHelpers::GenerateVoronoiSites(const FBox & InBoundingBox,const int32 InMinVoronoiSites,const int32 InMaxVoronoiSites,const int32 InRandomSeed,TArray<FVector> & OutSites)
```

AST · строки 22–39

```
28 Объявляет — FRandomStream RandStream(InRandomSeed);
30 Объявляет — const FVector Extent(InBoundingBox.Max - InBoundingBox.Min);
32 Объявляет — const int32 SiteCount = RandStream.RandRange(InMinVoronoiSites, InMaxVoronoiSites);
34 Вызывает OutSites.Reserve(OutSites.Num() + SiteCount)
35 Цикл — for (int32 ii = 0; ii < SiteCount; ++ii)
37   Вызывает OutSites.Emplace(InBoundingBox.Min + FVector(RandStream.FRand(), RandStream.FRand(), RandStream.FRand()) * Extent)
```

<a id="sym-244897"></a>

## UE::Private::FractureHelpers::GetMaxVertexMovement

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 41 · function

```
float UE::Private::FractureHelpers::GetMaxVertexMovement(const float InGrout,const float InAmplitude,const int32 InOctaveNumber,const float InPersistence)
```

AST · строки 41–55

```
46 Объявляет — float MaxDisp = InGrout;
47 Объявляет — float AmplitudeScaled = InAmplitude;
49 Цикл — for (int32 OctaveIdx = 0; OctaveIdx < InOctaveNumber; OctaveIdx++, AmplitudeScaled *= InPersistence)
51   Обновляет MaxDisp операцией += с FMath::Abs(AmplitudeScaled)
54 Возвращает MaxDisp
```

<a id="sym-244898"></a>

## UE::Private::FractureHelpers::GetVoronoiBounds

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 57 · function

```
FBox UE::Private::FractureHelpers::GetVoronoiBounds(const FBox & InBoundingBox,const TArray<FVector> & Sites,const float InGrout,const float InAmplitude,const int32 InOctaveNumber,const float InPersistence)
```

AST · строки 57–71

```
64 Объявляет — FBox VoronoiBounds = InBoundingBox;
65 Если (Sites.Num() > 0)
67   Обновляет VoronoiBounds операцией += с FBox(Sites)
70 Возвращает VoronoiBounds.ExpandBy(GetMaxVertexMovement(InGrout, InAmplitude, InOctaveNumber, InPersistence) + KINDA_SMALL_NUMBER)
```

<a id="sym-244899"></a>

## UE::Private::FractureHelpers::GenerateTemporaryGuids

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 73 · function

```
void UE::Private::FractureHelpers::GenerateTemporaryGuids(FManagedArrayCollection & InCollection,int32 InStartIdx,bool InForceInit)
```

AST · строки 73–91

```
75 Объявляет — bool bNeedsInit = false;
76 Если (!InCollection.HasAttribute("GUID", FTransformCollection::TransformGroup))
78   Объявляет — FManagedArrayCollection::FConstructionParameters Params(FName(""), false);
79   Вызывает InCollection.AddAttribute<FGuid>("GUID", FTransformCollection::TransformGroup, Params)
80   Записывает в bNeedsInit значение true
83 Если (bNeedsInit || InForceInit)
85   Объявляет — TManagedArray<FGuid>& Guids = InCollection.ModifyAttribute<FGuid>("GUID", FTransformCollection::TransformGroup);
86   Цикл — for (int32 Idx = InStartIdx; Idx < Guids.Num(); ++Idx)
88     Записывает в Guids[Idx] значение FGuid::NewGuid()
```

<a id="sym-244900"></a>

## UE::Private::FractureHelpers::ProcessNewlyFracturedBones

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 93 · function

```
void UE::Private::FractureHelpers::ProcessNewlyFracturedBones(FGeometryCollection & OutGeomCollection,int32 FirstNewGeometryIndex,int32 NewInternalMaterialID=INDEX_NONE)
```

AST · строки 93–109

```
95 Если (FirstNewGeometryIndex == INDEX_NONE)
97   Завершает вызов без значения
101 Если (NewInternalMaterialID > INDEX_NONE)
103   Вызывает FFractureEngineMaterials::SetMaterialOnGeometryAfter(OutGeomCollection, FirstNewGeometryIndex, FFractureEngineMaterials::ETargetFaces::InternalFaces, NewInternalMaterialID)
104   Вызывает OutGeomCollection.ReindexMaterials()
108 Вызывает GenerateTemporaryGuids(OutGeomCollection, FirstNewGeometryIndex, true)
```

<a id="sym-244901"></a>

## UE::Private::FractureHelpers::UniformFractureProc

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 111 · function

```
int32 UE::Private::FractureHelpers::UniformFractureProc(TUniquePtr<FGeometryCollection> & OutGeomCollection,const TArray<int32> & InTransformSelectionArr,const FUniformFractureProcSettings & InUniformFractureProcSettings)
```

AST · строки 111–164

```
116 Объявляет — TArray<FVector> Sites;
117 Вызывает GenerateVoronoiSites(InUniformFractureProcSettings.BBox, InUniformFractureProcSettings.MinVoronoiSites, InUniformFractureProcSettings.MaxVoronoiSites, InUniformFractureProcSettings.RandomSeed, Sites)
123 Объявляет — FBox VoronoiBounds = GetVoronoiBounds(InUniformFractureProcSettings.BBox, Sites, InUniformFractureProcSettings.Grout, InUniformFractureProcSettings.NoiseSettings.Amplitude, InUniformFractureProcSettings.NoiseSettings.Octaves, InUniformFractureProcSettings.NoiseSettings.Persistence);
130 Объявляет — FVector Origin = InUniformFractureProcSettings.Transform.GetTranslation();
131 Перебор — for (FVector& Site : Sites)
133   Обновляет Site операцией -= с Origin
135 Обновляет VoronoiBounds.Min операцией -= с Origin
136 Обновляет VoronoiBounds.Max операцией -= с Origin
137 Объявляет — FVoronoiDiagram Voronoi(Sites, VoronoiBounds, .1f);
139 Объявляет — FPlanarCells VoronoiPlanarCells = FPlanarCells(Sites, Voronoi);
140 Записывает в VoronoiPlanarCells.InternalSurfaceMaterials.NoiseSettings значение InUniformFractureProcSettings.NoiseSettings
142 Объявляет — int32 FirstNewGeometryIndex = CutMultipleWithPlanarCells(VoronoiPlanarCells, *OutGeomCollection, InTransformSelectionArr, InUniformFractureProcSettings.Grout, InUniformFractureProcSettings.AddSamplesForCollision ? InUniformFractureProcSettings.CollisionSampleSpacing : 0.0f, InUniformFractureProcSettings.RandomSeed, InUniformFractureProcSettings.Transform, true, true, nullptr, Origin, FIslandSplitSettings(InUniformFractureProcSettings.SplitIslands, InUniformFractureProcSettings.CloseVertexDistance, InUniformFractureProcSettings.VertexToSurfaceBridgeDistance));
156 Если (FirstNewGeometryIndex == INDEX_NONE)
158   Возвращает INDEX_NONE
161 Вызывает ProcessNewlyFracturedBones(*OutGeomCollection, FirstNewGeometryIndex, InUniformFractureProcSettings.InternalMaterialID)
163 Возвращает FirstNewGeometryIndex
```

<a id="sym-244902"></a>

## UE::Private::FractureHelpers::SelectLeavesHelper

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 166 · function

```
void UE::Private::FractureHelpers::SelectLeavesHelper(const FGeometryCollection & GeometryCollection,FDataflowTransformSelection & InOutTransformSelection,int32 BoneIdx)
```

AST · строки 166–184

```
168 Если (!ensure(BoneIdx < InOutTransformSelection.Num() && GeometryCollection.SimulationType.IsValidIndex(BoneIdx)))
170   Завершает вызов без значения
172 Если (GeometryCollection.SimulationType[BoneIdx] != FGeometryCollection::ESimulationTypes::FST_Rigid)
174   Вызывает InOutTransformSelection.SetNotSelected(BoneIdx)
175   Перебор — for (int32 ChildIdx : GeometryCollection.Children[BoneIdx])
177     Вызывает SelectLeavesHelper(GeometryCollection, InOutTransformSelection, ChildIdx)
180 Иначе
182   Вызывает InOutTransformSelection.SetSelected(BoneIdx)
```

<a id="sym-244903"></a>

## UE::Private::FractureHelpers::ConvertToLeafSelection

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 186 · function

```
void UE::Private::FractureHelpers::ConvertToLeafSelection(const FGeometryCollection & GeometryCollection,FDataflowTransformSelection & InOutTransformSelection)
```

AST · строки 186–200

```
188 Если (!InOutTransformSelection.IsValidForCollection(GeometryCollection))
190   Объявляет — TArray<int32> ValidSelection = InOutTransformSelection.AsArrayValidated(GeometryCollection);
191   Вызывает InOutTransformSelection.InitFromArray(GeometryCollection, ValidSelection)
193 Цикл — for (int32 BoneIdx = 0; BoneIdx < InOutTransformSelection.Num(); ++BoneIdx)
195   Если (InOutTransformSelection.IsSelected(BoneIdx))
197     Вызывает SelectLeavesHelper(GeometryCollection, InOutTransformSelection, BoneIdx)
```

<a id="sym-244904"></a>

## AddAdditionalAttributesIfRequired

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 204 · function

```
void AddAdditionalAttributesIfRequired(FManagedArrayCollection & InOutCollection)
```

Передаёт управление FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren с аргументами InOutCollection, -1. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(InOutCollection, -1)
```

<a id="sym-244905"></a>

## GetValidGeoCenter

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 209 · function

```
bool GetValidGeoCenter(FManagedArrayCollection & InOutCollection,const TManagedArray<int32> & TransformToGeometryIndex,const TArray<FTransform> & Transforms,const TManagedArray<int32> & Parents,const TManagedArray<TSet<int32>> & Children,const TManagedArray<FBox> & BoundingBoxes,const TManagedArray<int32> & SimulationTypes,int32 TransformIndex,FVector & OutGeoCenter)
```

AST · строки 209–270

```
220 Если (SimulationTypes[TransformIndex] == FGeometryCollection::ESimulationTypes::FST_Rigid)
222   Записывает в OutGeoCenter значение Transforms[TransformIndex].TransformPosition(BoundingBoxes[TransformToGeometryIndex[TransformIndex]].GetCenter())
224   Возвращает true
226 Иначе
226   Если (SimulationTypes[TransformIndex] == FGeometryCollection::ESimulationTypes::FST_None)
228     Объявляет — int32 Parent = Parents[TransformIndex];
229     Объявляет — int32 ParentGeo = Parent != INDEX_NONE ? TransformToGeometryIndex[Parent] : INDEX_NONE;
230     Если (ensureMsgf(ParentGeo != INDEX_NONE, TEXT("Embedded geometry should always have a rigid geometry parent!  Geometry collection may be malformed.")))
232       Записывает в OutGeoCenter значение Transforms[Parents[TransformIndex]].TransformPosition(BoundingBoxes[ParentGeo].GetCenter())
234     Иначе
236       Возвращает false
239     Возвращает true
241   Иначе
243     Объявляет — FVector AverageCenter;
244     Объявляет — int32 ValidVectors = 0;
245     Перебор — for (int32 ChildIndex : Children[TransformIndex])
248       Если (GetValidGeoCenter(InOutCollection, TransformToGeometryIndex, Transforms, Parents, Children, BoundingBoxes, SimulationTypes, ChildIndex, OutGeoCenter))
250         Если (ValidVectors == 0)
252           Записывает в AverageCenter значение OutGeoCenter
254         Иначе
256           Обновляет AverageCenter операцией += с OutGeoCenter
258         Операция — ++ValidVectors
262     Если (ValidVectors > 0)
264       Записывает в OutGeoCenter значение AverageCenter / ValidVectors
265       Возвращает true
269 Возвращает false
```

<a id="sym-244906"></a>

## FFractureEngineFracturing::GenerateExplodedViewAttribute

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 275 · function

```
void FFractureEngineFracturing::GenerateExplodedViewAttribute(FManagedArrayCollection & InOutCollection,const FVector & InScale,const float InUniformScale,const int32 InViewFractureLevel,const int32 InMaxFractureLevel)
```

AST · строки 275–349

```
278 Если (InOutCollection.HasAttribute(FTransformCollection::TransformAttribute, FGeometryCollection::TransformGroup))
280   Вызывает InOutCollection.AddAttribute<FVector3f>("ExplodedVector", FGeometryCollection::TransformGroup, FManagedArrayCollection::FConstructionParameters(FName(), false))
281   Вызывает check(InOutCollection.HasAttribute("ExplodedVector", FGeometryCollection::TransformGroup))
283   Объявляет — TManagedArray<FVector3f>& ExplodedVectors = InOutCollection.ModifyAttribute<FVector3f>("ExplodedVector", FGeometryCollection::TransformGroup);
284   Объявляет — const TManagedArray<FTransform3f>& Transforms = InOutCollection.GetAttribute<FTransform3f>(FTransformCollection::TransformAttribute, FGeometryCollection::TransformGroup);
285   Объявляет — const TManagedArray<int32>& TransformToGeometryIndices = InOutCollection.GetAttribute<int32>(FGeometryCollection::TransformToGeometryIndexAttribute, FGeometryCollection::TransformGroup);
286   Объявляет — const TManagedArray<FBox>& BoundingBoxes = InOutCollection.GetAttribute<FBox>(FGeometryCollection::BoundingBoxAttribute, FGeometryCollection::GeometryGroup);
289   Вызывает AddAdditionalAttributesIfRequired(InOutCollection)
291   Объявляет — const TManagedArray<int32>& Levels = InOutCollection.GetAttribute<int32>(FTransformCollection::LevelAttribute, FTransformCollection::TransformGroup);
292   Объявляет — const TManagedArray<int32>& Parents = InOutCollection.GetAttribute<int32>(FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup);
293   Объявляет — const TManagedArray<TSet<int32>>& Children = InOutCollection.GetAttribute<TSet<int32>>(FTransformCollection::ChildrenAttribute, FGeometryCollection::TransformGroup);
294   Объявляет — const TManagedArray<int32>& SimulationTypes = InOutCollection.GetAttribute<int32>(FGeometryCollection::SimulationTypeAttribute, FGeometryCollection::TransformGroup);
296   Объявляет — int32 MaxFractureLevel = InMaxFractureLevel;
297   Цикл — for (int32 Idx = 0, ni = Transforms.Num(); Idx < ni; ++Idx)
299     Если (Levels[Idx] > MaxFractureLevel)
300       Записывает в MaxFractureLevel значение Levels[Idx]
303   Объявляет — TArray<FTransform> TransformArr;
304   Вызывает GeometryCollectionAlgo::GlobalMatrices(Transforms, Parents, TransformArr)
306   Объявляет — TArray<FVector> TransformedCenters;
307   Вызывает TransformedCenters.SetNumUninitialized(TransformArr.Num())
309   Объявляет — int32 TransformsCount = 0;
311   Объявляет — FVector Center(ForceInitToZero);
312   Цикл — for (int32 Idx = 0, ni = Transforms.Num(); Idx < ni; ++Idx)
314     Записывает в ExplodedVectors[Idx] значение FVector3f::ZeroVector
315     Объявляет — FVector GeoCenter;
317     Если (GetValidGeoCenter(InOutCollection, TransformToGeometryIndices, TransformArr, Parents, Children, BoundingBoxes, SimulationTypes, Idx, GeoCenter))
319       Записывает в TransformedCenters[Idx] значение GeoCenter
320       Если ((InViewFractureLevel < 0) || Levels[Idx] == InViewFractureLevel)
322         Обновляет Center операцией += с TransformedCenters[Idx]
323         Операция — ++TransformsCount
328   Обновляет Center операцией /= с TransformsCount
330   Цикл — for (int Level = 1; Level <= MaxFractureLevel; Level++)
332     Цикл — for (int32 Idx = 0, ni = TransformArr.Num(); Idx < ni; ++Idx)
334       Если ((InViewFractureLevel < 0) || Levels[Idx] == InViewFractureLevel)
336         Объявляет — FVector ScaleVec = InScale * InUniformScale;
337         Записывает в ExplodedVectors[Idx] значение (FVector3f)(TransformedCenters[Idx] - Center) * (FVector3f)ScaleVec
339       Иначе
341         Если (Parents[Idx] > -1)
343           Записывает в ExplodedVectors[Idx] значение ExplodedVectors[Parents[Idx]]
```

<a id="sym-244907"></a>

## GetMaxVertexMovement

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 352 · function

```
float GetMaxVertexMovement(float Grout,float Amplitude,int OctaveNumber,float Persistence)
```

AST · строки 352–363

```
354 Объявляет — float MaxDisp = Grout;
355 Объявляет — float AmplitudeScaled = Amplitude;
357 Цикл — for (int32 OctaveIdx = 0; OctaveIdx < OctaveNumber; OctaveIdx++, AmplitudeScaled *= Persistence)
359   Обновляет MaxDisp операцией += с FMath::Abs(AmplitudeScaled)
362 Возвращает MaxDisp
```

<a id="sym-244908"></a>

## RandomReduceSelection

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 366 · function

```
void RandomReduceSelection(FDataflowTransformSelection & InOutTransformSelection,int32 InRandomSeed,float InProbToKeep)
```

AST · строки 366–380

```
368 Объявляет — FRandomStream RandStream(InRandomSeed);
370 Цикл — for (int32 BoneIdx = 0; BoneIdx < InOutTransformSelection.Num(); ++BoneIdx)
372   Если (InOutTransformSelection.IsSelected(BoneIdx))
374     Если (RandStream.GetFraction() >= InProbToKeep)
376       Вызывает InOutTransformSelection.SetNotSelected(BoneIdx)
```

<a id="sym-244909"></a>

## FFractureEngineFracturing::VoronoiFracture

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 383 · function

```
int32 FFractureEngineFracturing::VoronoiFracture(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,TArray<FVector> InSites,const FTransform & InTransform,int32 InRandomSeed,float InChanceToFracture,FIslandSplitSettings IslandSplitSettings,float InGrout,float InAmplitude,float InFrequency,float InPersistence,float InLacunarity,int32 InOctaveNumber,float InPointSpacing,bool InAddSamplesForCollision,float InCollisionSampleSpacing)
```

AST · строки 383–483

```
400 Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InOutCollection.NewCopy<FGeometryCollection>()))
402   Если (InSites.Num() > 0)
407     Объявляет — FBox BoundingBox(ForceInit);
409     Если (InOutCollection.HasAttribute(FTransformCollection::TransformAttribute, FGeometryCollection::TransformGroup) && InOutCollection.HasAttribute(FTransformCollection::ParentAttribute, FGeometryCollection::TransformGroup) && InOutCollection.HasAttribute(FGeometryCollection::TransformIndexAttribute, FGeometryCollection::GeometryGroup) && InOutCollection.HasAttribute(FGeometryCollection::BoundingBoxAttribute, FGeometryCollection::GeometryGroup))
414       Объявляет — const TManagedArray<FTransform3f>& Transforms = InOutCollection.GetAttribute<FTransform3f>(FTransformCollection::TransformAttribute, FGeometryCollection::TransformGroup);
415       Объявляет — const TManagedArray<int32>& ParentIndices = InOutCollection.GetAttribute<int32>(FTransformCollection::ParentAttribute, FGeometryCollection::TransformGroup);
416       Объявляет — const TManagedArray<int32>& TransformIndices = InOutCollection.GetAttribute<int32>(FGeometryCollection::TransformIndexAttribute, FGeometryCollection::GeometryGroup);
417       Объявляет — const TManagedArray<FBox>& BoundingBoxes = InOutCollection.GetAttribute<FBox>(FGeometryCollection::BoundingBoxAttribute, FGeometryCollection::GeometryGroup);
419       Объявляет — TArray<FMatrix> TmpGlobalMatrices;
420       Вызывает GeometryCollectionAlgo::GlobalMatrices(Transforms, ParentIndices, TmpGlobalMatrices)
422       Если (TmpGlobalMatrices.Num() > 0)
424         Цикл — for (int32 BoxIdx = 0; BoxIdx < BoundingBoxes.Num(); ++BoxIdx)
426           Объявляет — const int32 TransformIndex = TransformIndices[BoxIdx];
427           Обновляет BoundingBox операцией += с BoundingBoxes[BoxIdx].TransformBy(TmpGlobalMatrices[TransformIndex])
431       Объявляет — FVector Origin = InTransform.GetTranslation();
432       Перебор — for (FVector& Site : InSites)
434         Обновляет Site операцией -= с Origin
440       Объявляет — FBox VoronoiBounds = BoundingBox;
441       Обновляет VoronoiBounds операцией += с FBox(InSites)
443       Записывает в VoronoiBounds значение VoronoiBounds.ExpandBy(GetMaxVertexMovement(InGrout, InAmplitude, InOctaveNumber, InPersistence) + KINDA_SMALL_NUMBER)
448       Объявляет — FNoiseSettings NoiseSettings;
449       Записывает в NoiseSettings.Amplitude значение InAmplitude
450       Записывает в NoiseSettings.Frequency значение InFrequency
451       Записывает в NoiseSettings.Octaves значение InOctaveNumber
452       Записывает в NoiseSettings.PointSpacing значение InPointSpacing
453       Записывает в NoiseSettings.Lacunarity значение InLacunarity
454       Записывает в NoiseSettings.Persistence значение InPersistence
456       Объявляет — FVoronoiDiagram Voronoi(InSites, VoronoiBounds, .1f);
458       Объявляет — FPlanarCells VoronoiPlanarCells = FPlanarCells(InSites, Voronoi);
459       Записывает в VoronoiPlanarCells.InternalSurfaceMaterials.NoiseSettings значение NoiseSettings
461       Вызывает RandomReduceSelection(InTransformSelection, InRandomSeed, InChanceToFracture)
463       Вызывает UE::Private::FractureHelpers::ConvertToLeafSelection(*GeomCollection, InTransformSelection)
464       Объявляет — TArray<int32> TransformSelectionArr = InTransformSelection.AsArrayValidated(*GeomCollection);
466       Если (!FFractureEngineSelection::IsBoneSelectionValid(InOutCollection, TransformSelectionArr))
468         Возвращает INDEX_NONE
471       Объявляет — int ResultGeometryIndex = CutMultipleWithPlanarCells(VoronoiPlanarCells, *GeomCollection, TransformSelectionArr, InGrout, InAddSamplesForCollision ? InCollisionSampleSpacing : 0.0f, InRandomSeed, InTransform, true, true, nullptr, Origin, IslandSplitSettings);
473       Вызывает UE::Private::FractureHelpers::ProcessNewlyFracturedBones(*GeomCollection, ResultGeometryIndex)
475       Записывает в InOutCollection значение (const FManagedArrayCollection&)(*GeomCollection)
477       Возвращает ResultGeometryIndex
482 Возвращает INDEX_NONE
```

<a id="sym-244910"></a>

## FFractureEngineFracturing::GenerateSliceTransforms

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 486 · function

```
void FFractureEngineFracturing::GenerateSliceTransforms(const FBox & InBoundingBox,const int32 InRandomSeed,const int32 InNumPlanes,TArray<FTransform> & OutCuttingPlaneTransforms)
```

AST · строки 486–502

```
491 Объявляет — FRandomStream RandStream(InRandomSeed);
493 Объявляет — FBox Bounds = InBoundingBox;
494 Объявляет — const FVector Extent(Bounds.Max - Bounds.Min);
496 Вызывает OutCuttingPlaneTransforms.Reserve(OutCuttingPlaneTransforms.Num() + InNumPlanes)
497 Цикл — for (int32 Idx = 0; Idx < InNumPlanes; ++Idx)
499   Объявляет — FVector Position(Bounds.Min + FVector(RandStream.FRand(), RandStream.FRand(), RandStream.FRand()) * Extent);
500   Вызывает OutCuttingPlaneTransforms.Emplace(FTransform(FRotator(RandStream.FRand() * 360.0f, RandStream.FRand() * 360.0f, 0.0f), Position))
```

<a id="sym-244911"></a>

## FFractureEngineFracturing::PlaneCutter

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 504 · function

```
int32 FFractureEngineFracturing::PlaneCutter(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const FBox & InBoundingBox,const FTransform & InTransform,int32 InNumPlanes,int32 InRandomSeed,float InChanceToFracture,FIslandSplitSettings IslandSplitSettings,float InGrout,float InAmplitude,float InFrequency,float InPersistence,float InLacunarity,int32 InOctaveNumber,float InPointSpacing,bool InAddSamplesForCollision,float InCollisionSampleSpacing,TConstArrayView<FTransform> InCutPlaneTransforms)
```

AST · строки 504–573

```
524 Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InOutCollection.NewCopy<FGeometryCollection>()))
526   Объявляет — TArray<FPlane> CuttingPlanes;
527   Объявляет — TArray<FTransform> CuttingPlaneTransforms(InCutPlaneTransforms);
529   Вызывает FFractureEngineFracturing::GenerateSliceTransforms(InBoundingBox, InRandomSeed, InNumPlanes, CuttingPlaneTransforms)
531   Перебор — for (const FTransform& Transform : CuttingPlaneTransforms)
533     Вызывает CuttingPlanes.Add(FPlane(Transform.GetLocation(), Transform.GetUnitAxis(EAxis::Z)))
536   Объявляет — FInternalSurfaceMaterials InternalSurfaceMaterials;
537   Объявляет — FNoiseSettings NoiseSettings;
539   Если (InAmplitude > 0.f)
541     Записывает в NoiseSettings.Amplitude значение InAmplitude
542     Записывает в NoiseSettings.Frequency значение InFrequency
543     Записывает в NoiseSettings.Lacunarity значение InLacunarity
544     Записывает в NoiseSettings.Persistence значение InPersistence
545     Записывает в NoiseSettings.Octaves значение InOctaveNumber
546     Записывает в NoiseSettings.PointSpacing значение InPointSpacing
548     Записывает в InternalSurfaceMaterials.NoiseSettings значение NoiseSettings
551   Объявляет — float CollisionSampleSpacingVal = InAddSamplesForCollision ? InCollisionSampleSpacing : 0.0f;
552   Объявляет — float GroutVal = InGrout;
554   Вызывает RandomReduceSelection(InTransformSelection, InRandomSeed, InChanceToFracture)
555   Вызывает UE::Private::FractureHelpers::ConvertToLeafSelection(*GeomCollection, InTransformSelection)
556   Объявляет — TArray<int32> TransformSelectionArr = InTransformSelection.AsArrayValidated(*GeomCollection);
558   Если (!FFractureEngineSelection::IsBoneSelectionValid(InOutCollection, TransformSelectionArr))
560     Возвращает INDEX_NONE
563   Объявляет — int ResultGeometryIndex = CutMultipleWithMultiplePlanes(CuttingPlanes, InternalSurfaceMaterials, *GeomCollection, TransformSelectionArr, GroutVal, CollisionSampleSpacingVal, InRandomSeed, InTransform, true, nullptr, IslandSplitSettings);
565   Вызывает UE::Private::FractureHelpers::ProcessNewlyFracturedBones(*GeomCollection, ResultGeometryIndex)
567   Записывает в InOutCollection значение (const FManagedArrayCollection&)(*GeomCollection)
569   Возвращает ResultGeometryIndex
572 Возвращает INDEX_NONE
```

<a id="sym-244912"></a>

## FFractureEngineFracturing::GenerateSliceTransforms

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 575 · function

```
void FFractureEngineFracturing::GenerateSliceTransforms(TArray<FTransform> & InOutCuttingPlaneTransforms,const FBox & InBoundingBox,int32 InSlicesX,int32 InSlicesY,int32 InSlicesZ,int32 InRandomSeed,float InSliceAngleVariation,float InSliceOffsetVariation)
```

AST · строки 575–637

```
584 Объявляет — const FBox& Bounds = InBoundingBox;
585 Объявляет — const FVector& Min = Bounds.Min;
586 Объявляет — const FVector& Max = Bounds.Max;
587 Объявляет — const FVector Center = Bounds.GetCenter();
588 Объявляет — const FVector Extents(Max - Min);
589 Объявляет — const FVector HalfExtents(Extents * 0.5f);
591 Объявляет — const FVector Step(Extents.X / (InSlicesX + 1), Extents.Y / (InSlicesY + 1), Extents.Z / (InSlicesZ + 1));
593 Вызывает InOutCuttingPlaneTransforms.Reserve(InSlicesX * InSlicesY * InSlicesZ)
595 Объявляет — FRandomStream RandomStream(InRandomSeed);
597 Объявляет — const float SliceAngleVariationInRadians = FMath::DegreesToRadians(InSliceAngleVariation);
599 Объявляет — const FVector XMin(-Bounds.GetExtent() * FVector(1.0f, 1.0f, 0.0f));
600 Объявляет — const FVector XMax(Bounds.GetExtent() * FVector(1.0f, 1.0f, 0.0f));
602 Цикл — for (int32 xx = 0; xx < InSlicesX; ++xx)
604   Объявляет — const FVector SlicePosition(FVector(Min.X, Center.Y, Center.Z) + FVector((Step.X * xx) + Step.X, 0.0f, 0.0f) + RandomStream.VRand() * RandomStream.GetFraction() * InSliceOffsetVariation);
605   Объявляет — FTransform Transform(FQuat(FVector::RightVector, FMath::DegreesToRadians(90)), SlicePosition);
606   Объявляет — const FQuat RotA(FVector::RightVector, RandomStream.FRandRange(0.0f, SliceAngleVariationInRadians));
607   Объявляет — const FQuat RotB(FVector::ForwardVector, RandomStream.FRandRange(0.0f, SliceAngleVariationInRadians));
608   Вызывает Transform.ConcatenateRotation(FQuat(RotA * RotB))
609   Вызывает InOutCuttingPlaneTransforms.Emplace(Transform)
612 Объявляет — const FVector YMin(-Bounds.GetExtent() * FVector(1.0f, 1.0f, 0.0f));
613 Объявляет — const FVector YMax(Bounds.GetExtent() * FVector(1.0f, 1.0f, 0.0f));
615 Цикл — for (int32 yy = 0; yy < InSlicesY; ++yy)
617   Объявляет — const FVector SlicePosition(FVector(Center.X, Min.Y, Center.Z) + FVector(0.0f, (Step.Y * yy) + Step.Y, 0.0f) + RandomStream.VRand() * RandomStream.GetFraction() * InSliceOffsetVariation);
618   Объявляет — FTransform Transform(FQuat(FVector::ForwardVector, FMath::DegreesToRadians(90)), SlicePosition);
619   Объявляет — const FQuat RotA(FVector::RightVector, RandomStream.FRandRange(0.0f, SliceAngleVariationInRadians));
620   Объявляет — const FQuat RotB(FVector::ForwardVector, RandomStream.FRandRange(0.0f, SliceAngleVariationInRadians));
621   Вызывает Transform.ConcatenateRotation(RotA * RotB)
622   Вызывает InOutCuttingPlaneTransforms.Emplace(Transform)
625 Объявляет — const FVector ZMin(-Bounds.GetExtent() * FVector(1.0f, 1.0f, 0.0f));
626 Объявляет — const FVector ZMax(Bounds.GetExtent() * FVector(1.0f, 1.0f, 0.0f));
628 Цикл — for (int32 zz = 0; zz < InSlicesZ; ++zz)
630   Объявляет — const FVector SlicePosition(FVector(Center.X, Center.Y, Min.Z) + FVector(0.0f, 0.0f, (Step.Z * zz) + Step.Z) + RandomStream.VRand() * RandomStream.GetFraction() * InSliceOffsetVariation);
631   Объявляет — FTransform Transform(SlicePosition);
632   Объявляет — const FQuat RotA(FVector::RightVector, RandomStream.FRandRange(0.0f, SliceAngleVariationInRadians));
633   Объявляет — const FQuat RotB(FVector::ForwardVector, RandomStream.FRandRange(0.0f, SliceAngleVariationInRadians));
634   Вызывает Transform.ConcatenateRotation(RotA * RotB)
635   Вызывает InOutCuttingPlaneTransforms.Emplace(Transform)
```

<a id="sym-244913"></a>

## ClearProximity

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 639 · function

```
void ClearProximity(FGeometryCollection * GeometryCollection)
```

AST · строки 639–645

```
641 Если (GeometryCollection->HasAttribute("Proximity", FGeometryCollection::GeometryGroup))
643   Вызывает GeometryCollection->RemoveAttribute("Proximity", FGeometryCollection::GeometryGroup)
```

<a id="sym-244914"></a>

## FFractureEngineFracturing::SliceCutter

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 647 · function

```
int32 FFractureEngineFracturing::SliceCutter(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const FBox & InBoundingBox,int32 InSlicesX,int32 InSlicesY,int32 InSlicesZ,float InSliceAngleVariation,float InSliceOffsetVariation,int32 InRandomSeed,float InChanceToFracture,FIslandSplitSettings IslandSplitSettings,float InGrout,float InAmplitude,float InFrequency,float InPersistence,float InLacunarity,int32 InOctaveNumber,float InPointSpacing,bool InAddSamplesForCollision,float InCollisionSampleSpacing)
```

AST · строки 647–728

```
668 Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InOutCollection.NewCopy<FGeometryCollection>()))
670   Объявляет — TArray<FTransform> LocalCuttingPlanesTransforms;
671   Вызывает GenerateSliceTransforms(LocalCuttingPlanesTransforms, InBoundingBox, InSlicesX, InSlicesY, InSlicesZ, InRandomSeed, InSliceAngleVariation, InSliceOffsetVariation)
680   Объявляет — TArray<FPlane> CuttingPlanes;
681   Вызывает CuttingPlanes.Reserve(LocalCuttingPlanesTransforms.Num())
683   Перебор — for (const FTransform& Transform : LocalCuttingPlanesTransforms)
685     Вызывает CuttingPlanes.Add(FPlane(Transform.GetLocation(), Transform.GetUnitAxis(EAxis::Z)))
688   Объявляет — FInternalSurfaceMaterials InternalSurfaceMaterials;
689   Объявляет — FNoiseSettings NoiseSettings;
691   Если (InAmplitude > 0.f)
693     Записывает в NoiseSettings.Amplitude значение InAmplitude
694     Записывает в NoiseSettings.Frequency значение InFrequency
695     Записывает в NoiseSettings.Lacunarity значение InLacunarity
696     Записывает в NoiseSettings.Persistence значение InPersistence
697     Записывает в NoiseSettings.Octaves значение InOctaveNumber
698     Записывает в NoiseSettings.PointSpacing значение InPointSpacing
700     Записывает в InternalSurfaceMaterials.NoiseSettings значение NoiseSettings
703   Объявляет — float CollisionSampleSpacingVal = InAddSamplesForCollision ? InCollisionSampleSpacing : 0.0f;
704   Объявляет — float GroutVal = InGrout;
706   Вызывает RandomReduceSelection(InTransformSelection, InRandomSeed, InChanceToFracture)
707   Вызывает UE::Private::FractureHelpers::ConvertToLeafSelection(*GeomCollection, InTransformSelection)
708   Объявляет — TArray<int32> TransformSelectionArr = InTransformSelection.AsArrayValidated(*GeomCollection);
710   Если (!FFractureEngineSelection::IsBoneSelectionValid(InOutCollection, TransformSelectionArr))
712     Возвращает INDEX_NONE
716   Вызывает ClearProximity(GeomCollection.Get())
718   Объявляет — int ResultGeometryIndex = CutMultipleWithMultiplePlanes(CuttingPlanes, InternalSurfaceMaterials, *GeomCollection, TransformSelectionArr, GroutVal, CollisionSampleSpacingVal, InRandomSeed, FTransform::Identity, true, nullptr, IslandSplitSettings);
720   Вызывает UE::Private::FractureHelpers::ProcessNewlyFracturedBones(*GeomCollection, ResultGeometryIndex)
722   Записывает в InOutCollection значение (const FManagedArrayCollection&)(*GeomCollection)
724   Возвращает ResultGeometryIndex
727 Возвращает INDEX_NONE
```

<a id="sym-244915"></a>

## FractureToolBrickLocals::CalculateNumBricks

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 740 · function

```
int64 FractureToolBrickLocals::CalculateNumBricks(const FVector & Dimensions,const FVector & Extents)
```

AST · строки 740–760

```
742 Если (Dimensions.GetMin() <= 0 || Extents.GetMin() <= 0)
744   Возвращает -1
747 Объявляет — const FVector NumBricksPerDim(ceil(Extents.X / Dimensions.X), ceil(Extents.Y / Dimensions.Y), ceil(Extents.Z / Dimensions.Z));
748 Если (NumBricksPerDim.ContainsNaN())
750   Возвращает -1
753 Объявляет — const double NumBricks = NumBricksPerDim.X * NumBricksPerDim.Y * NumBricksPerDim.Z;
754 Если (FMath::IsNaN(NumBricks))
756   Возвращает -1
759 Возвращает static_cast<int64>(NumBricks)
```

<a id="sym-244916"></a>

## FractureToolBrickLocals::GetBrickDimensions

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 762 · function

```
FVector FractureToolBrickLocals::GetBrickDimensions(const float InBrickLength,const float InBrickHeight,const float InBrickDepth,const FVector & InExtents)
```

AST · строки 762–823

```
768 Объявляет — const int64 NumBricksLimit = 8192;
770 Объявляет — FVector Dimensions(InBrickLength, InBrickDepth, InBrickHeight);
774 Объявляет — int64 NumBricks = CalculateNumBricks(Dimensions, InExtents);
775 Если (NumBricks < 0)
777   Возвращает FVector::ZeroVector
780 Если (NumBricks > NumBricksLimit)
782   Объявляет — const int64 InputNumBricks = NumBricks;
785   Объявляет — FVector SafeDimensions = Dimensions;
786   Объявляет — int64 SafeNumBricks;
787   Тело цикла — do
789     Обновляет SafeDimensions операцией *= с 2
790     Записывает в SafeNumBricks значение CalculateNumBricks(SafeDimensions, InExtents)
787   Условие продолжения — (SafeNumBricks > NumBricksLimit)
794   Объявляет — const int32 IterationsMax = 10;
795   Объявляет — int32 Iterations = 0;
796   Тело цикла — do
798     Объявляет — const FVector MidDimensions = (Dimensions + SafeDimensions) / 2;
799     Объявляет — const int64 MidNumBricks = CalculateNumBricks(MidDimensions, InExtents);
801     Если (MidNumBricks > NumBricksLimit)
803       Записывает в Dimensions значение MidDimensions
804       Записывает в NumBricks значение MidNumBricks
806     Иначе
808       Записывает в SafeDimensions значение MidDimensions
809       Записывает в SafeNumBricks значение MidNumBricks
796   Условие продолжения — (++Iterations < IterationsMax)
813   Записывает в Dimensions значение SafeDimensions
814   Записывает в NumBricks значение SafeNumBricks
822 Возвращает Dimensions
```

<a id="sym-244917"></a>

## FFractureEngineFracturing::AddBoxEdges

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 826 · function

```
void FFractureEngineFracturing::AddBoxEdges(TArray<TTuple<FVector,FVector>> & InOutEdges,const FVector & InMin,const FVector & InMax)
```

AST · строки 826–842

```
828 Вызывает InOutEdges.Emplace(MakeTuple(InMin, FVector(InMin.X, InMax.Y, InMin.Z)))
829 Вызывает InOutEdges.Emplace(MakeTuple(InMin, FVector(InMin.X, InMin.Y, InMax.Z)))
830 Вызывает InOutEdges.Emplace(MakeTuple(FVector(InMin.X, InMax.Y, InMax.Z), FVector(InMin.X, InMax.Y, InMin.Z)))
831 Вызывает InOutEdges.Emplace(MakeTuple(FVector(InMin.X, InMax.Y, InMax.Z), FVector(InMin.X, InMin.Y, InMax.Z)))
833 Вызывает InOutEdges.Emplace(MakeTuple(FVector(InMax.X, InMin.Y, InMin.Z), FVector(InMax.X, InMax.Y, InMin.Z)))
834 Вызывает InOutEdges.Emplace(MakeTuple(FVector(InMax.X, InMin.Y, InMin.Z), FVector(InMax.X, InMin.Y, InMax.Z)))
835 Вызывает InOutEdges.Emplace(MakeTuple(InMax, FVector(InMax.X, InMax.Y, InMin.Z)))
836 Вызывает InOutEdges.Emplace(MakeTuple(InMax, FVector(InMax.X, InMin.Y, InMax.Z)))
838 Вызывает InOutEdges.Emplace(MakeTuple(InMin, FVector(InMax.X, InMin.Y, InMin.Z)))
839 Вызывает InOutEdges.Emplace(MakeTuple(FVector(InMin.X, InMin.Y, InMax.Z), FVector(InMax.X, InMin.Y, InMax.Z)))
840 Вызывает InOutEdges.Emplace(MakeTuple(FVector(InMin.X, InMax.Y, InMin.Z), FVector(InMax.X, InMax.Y, InMin.Z)))
841 Вызывает InOutEdges.Emplace(MakeTuple(FVector(InMin.X, InMax.Y, InMax.Z), InMax))
```

<a id="sym-244918"></a>

## FFractureEngineFracturing::GenerateBrickTransforms

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 844 · function

```
void FFractureEngineFracturing::GenerateBrickTransforms(const FBox & InBounds,TArray<FTransform> & InOutBrickTransforms,const EFractureBrickBondEnum InBond,const float InBrickLength,const float InBrickHeight,const float InBrickDepth,TArray<TTuple<FVector,FVector>> & InOutEdges)
```

AST · строки 844–1011

```
854 Объявляет — const FVector BrickDimensions = FractureToolBrickLocals::GetBrickDimensions(InBrickLength, InBrickHeight, InBrickDepth, InBounds.Max - InBounds.Min);
855 Объявляет — const FVector BrickHalfDimensions(BrickDimensions * 0.5);
858 Объявляет — FVector ConservativeHalfBrick = BrickHalfDimensions;
859 Если (InBond != EFractureBrickBondEnum::Dataflow_FractureBrickBond_Stretcher && InBond != EFractureBrickBondEnum::Dataflow_FractureBrickBond_Stack)
861   Объявляет — double MaxXY = FMath::Max(ConservativeHalfBrick.X, ConservativeHalfBrick.Y);
862   Записывает в ConservativeHalfBrick.X значение MaxXY
863   Записывает в ConservativeHalfBrick.Y значение MaxXY
866 Объявляет — const FVector Min = InBounds.Min;
869 Объявляет — const FVector Max = InBounds.Max + ConservativeHalfBrick + FVector(UE_DOUBLE_KINDA_SMALL_NUMBER);
870 Объявляет — const FVector Extents(Max - Min);
873 Если (BrickDimensions == FVector::ZeroVector)
875   Завершает вызов без значения
879 Вызывает InOutBrickTransforms.Reserve(FractureToolBrickLocals::CalculateNumBricks(BrickDimensions, Extents))
881 Объявляет — const FQuat HeaderRotation(FVector::UpVector, UE_DOUBLE_HALF_PI);
883 Если (InBond == EFractureBrickBondEnum::Dataflow_FractureBrickBond_Stretcher)
885   Объявляет — bool OddY = false;
886   Цикл — for (float yy = 0.f; yy <= Extents.Y; yy += BrickDimensions.Y)
888     Объявляет — bool Oddline = false;
889     Цикл — for (float zz = BrickHalfDimensions.Z; zz <= Extents.Z; zz += BrickDimensions.Z)
891       Цикл — for (float xx = 0.f; xx <= Extents.X; xx += BrickDimensions.X)
893         Объявляет — FVector BrickPosition(Min + FVector(Oddline ^ OddY ? xx : xx + BrickHalfDimensions.X, yy, zz));
894         Вызывает InOutBrickTransforms.Emplace(FTransform(BrickPosition))
896       Записывает в Oddline значение !Oddline
898     Записывает в OddY значение !OddY
901 Иначе
901   Если (InBond == EFractureBrickBondEnum::Dataflow_FractureBrickBond_Stack)
903     Объявляет — bool OddY = false;
904     Цикл — for (float yy = 0.f; yy <= Extents.Y; yy += BrickDimensions.Y)
906       Цикл — for (float zz = BrickHalfDimensions.Z; zz <= Extents.Z; zz += BrickDimensions.Z)
908         Цикл — for (float xx = 0.f; xx <= Extents.X; xx += BrickDimensions.X)
910           Объявляет — FVector BrickPosition(Min + FVector(OddY ? xx : xx + BrickHalfDimensions.X, yy, zz));
911           Вызывает InOutBrickTransforms.Emplace(FTransform(BrickPosition))
914       Записывает в OddY значение !OddY
917   Иначе
917     Если (InBond == EFractureBrickBondEnum::Dataflow_FractureBrickBond_English)
919       Объявляет — float HalfLengthDepthDifference = BrickHalfDimensions.X - BrickHalfDimensions.Y - BrickHalfDimensions.Y;
920       Объявляет — bool OddY = false;
921       Цикл — for (float yy = 0.f; yy <= Extents.Y; yy += BrickDimensions.Y)
923         Объявляет — bool Oddline = false;
924         Цикл — for (float zz = BrickHalfDimensions.Z; zz <= Extents.Z; zz += BrickDimensions.Z)
926           Если (Oddline && !OddY)
928             Цикл — for (float xx = 0.f; xx <= Extents.X; xx += BrickDimensions.Y)
930               Объявляет — FVector BrickPosition(Min + FVector(Oddline ^ OddY ? xx : xx + BrickHalfDimensions.Y, yy + BrickHalfDimensions.Y, zz));
931               Вызывает InOutBrickTransforms.Emplace(FTransform(HeaderRotation, BrickPosition))
934           Иначе
934             Если (!Oddline)
936               Цикл — for (float xx = 0.f; xx <= Extents.X; xx += BrickDimensions.X)
938                 Объявляет — FVector BrickPosition(Min + FVector(Oddline ^ OddY ? xx : xx + BrickHalfDimensions.X, OddY ? yy + HalfLengthDepthDifference : yy - HalfLengthDepthDifference, zz));
939                 Вызывает InOutBrickTransforms.Emplace(FTransform(BrickPosition))
942           Записывает в Oddline значение !Oddline
944         Записывает в OddY значение !OddY
947     Иначе
947       Если (InBond == EFractureBrickBondEnum::Dataflow_FractureBrickBond_Header)
949         Объявляет — bool OddY = false;
950         Цикл — for (float yy = 0.f; yy <= Extents.Y; yy += BrickDimensions.X)
952           Объявляет — bool Oddline = false;
953           Цикл — for (float zz = BrickHalfDimensions.Z; zz <= Extents.Z; zz += BrickDimensions.Z)
955             Цикл — for (float xx = 0.f; xx <= Extents.X; xx += BrickDimensions.Y)
957               Объявляет — FVector BrickPosition(Min + FVector(Oddline ^ OddY ? xx : xx + BrickHalfDimensions.Y, yy, zz));
958               Вызывает InOutBrickTransforms.Emplace(FTransform(HeaderRotation, BrickPosition))
960             Записывает в Oddline значение !Oddline
962           Записывает в OddY значение !OddY
965       Иначе
965         Если (InBond == EFractureBrickBondEnum::Dataflow_FractureBrickBond_Flemish)
967           Объявляет — float HalfLengthDepthDifference = BrickHalfDimensions.X - BrickDimensions.Y;
968           Объявляет — bool OddY = false;
969           Объявляет — int32 RowY = 0;
970           Цикл — for (float yy = 0.f; yy <= Extents.Y; yy += BrickDimensions.Y)
972             Объявляет — bool OddZ = false;
973             Цикл — for (float zz = BrickHalfDimensions.Z; zz <= Extents.Z; zz += BrickDimensions.Z)
975               Объявляет — bool OddX = OddZ;
976               Цикл — for (float xx = 0.f; xx <= Extents.X; xx += BrickHalfDimensions.X + BrickHalfDimensions.Y)
978                 Объявляет — FVector BrickPosition(Min + FVector(xx, yy, zz));
979                 Если (OddX)
981                   Если (OddY)
983                     Вызывает InOutBrickTransforms.Emplace(FTransform(BrickPosition + FVector(0, HalfLengthDepthDifference, 0)))
985                   Иначе
987                     Вызывает InOutBrickTransforms.Emplace(FTransform(BrickPosition - FVector(0, HalfLengthDepthDifference, 0)))
991                 Иначе
991                   Если (!OddY)
993                     Вызывает InOutBrickTransforms.Emplace(FTransform(HeaderRotation, BrickPosition + FVector(0, BrickHalfDimensions.Y, 0)))
995                 Записывает в OddX значение !OddX
997               Записывает в OddZ значение !OddZ
999             Записывает в OddY значение !OddY
1000             Операция — ++RowY
1004 Объявляет — const FVector BrickMax(BrickHalfDimensions);
1005 Объявляет — const FVector BrickMin(-BrickHalfDimensions);
1007 Перебор — for (const auto& Transform : InOutBrickTransforms)
1009   Вызывает AddBoxEdges(InOutEdges, Transform.TransformPosition(BrickMin), Transform.TransformPosition(BrickMax))
```

<a id="sym-244919"></a>

## FFractureEngineFracturing::BrickCutter

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1013 · function

```
int32 FFractureEngineFracturing::BrickCutter(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const FBox & InBoundingBox,const FTransform & InTransform,EFractureBrickBondEnum InBond,float InBrickLength,float InBrickHeight,float InBrickDepth,int32 InRandomSeed,float InChanceToFracture,FIslandSplitSettings IslandSplitSettings,float InGrout,float InAmplitude,float InFrequency,float InPersistence,float InLacunarity,int32 InOctaveNumber,float InPointSpacing,bool InAddSamplesForCollision,float InCollisionSampleSpacing)
```

AST · строки 1013–1115

```
1034 Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InOutCollection.NewCopy<FGeometryCollection>()))
1036   Объявляет — TArray<FTransform> BrickTransforms;
1037   Объявляет — TArray<TTuple<FVector, FVector>> Edges;
1038   Объявляет — TArray<TTuple<FVector, FVector>> Boxes;
1040   Вызывает BrickTransforms.Empty()
1042   Объявляет — const FBox Bounds = InBoundingBox;
1043   Вызывает GenerateBrickTransforms(Bounds, BrickTransforms, InBond, InBrickLength, InBrickHeight, InBrickDepth, Edges)
1055   Объявляет — const FVector BrickDimensions = FractureToolBrickLocals::GetBrickDimensions(InBrickLength, InBrickHeight, InBrickDepth, Bounds.Max - Bounds.Min);
1056   Объявляет — const FVector BrickHalfDimensions(BrickDimensions * 0.5);
1058   Объявляет — TArray<FBox> BricksToCut;
1061   Объявляет — const float MinDim = FMath::Min3(BrickHalfDimensions.X, BrickHalfDimensions.Y, BrickHalfDimensions.Z);
1062   Объявляет — const float HalfGrout = FMath::Clamp(0.5f * InGrout, 0, MinDim * 0.98f);
1063   Объявляет — const FVector HalfBrick(BrickHalfDimensions - HalfGrout);
1064   Объявляет — const FBox BrickBox(-HalfBrick, HalfBrick);
1066   Объявляет — FTransform ContextTransform = InTransform;
1067   Объявляет — FVector Origin = ContextTransform.GetTranslation();
1069   Перебор — for (const FTransform& Trans : BrickTransforms)
1071     Объявляет — FTransform ToApply = Trans * FTransform(-Origin);
1072     Вызывает BricksToCut.Add(BrickBox.TransformBy(ToApply))
1075   Объявляет — FInternalSurfaceMaterials InternalSurfaceMaterials;
1076   Объявляет — FNoiseSettings NoiseSettings;
1078   Если (InAmplitude > 0.f)
1080     Записывает в NoiseSettings.Amplitude значение InAmplitude
1081     Записывает в NoiseSettings.Frequency значение InFrequency
1082     Записывает в NoiseSettings.Lacunarity значение InLacunarity
1083     Записывает в NoiseSettings.Persistence значение InPersistence
1084     Записывает в NoiseSettings.Octaves значение InOctaveNumber
1085     Записывает в NoiseSettings.PointSpacing значение InPointSpacing
1087     Записывает в InternalSurfaceMaterials.NoiseSettings значение NoiseSettings
1090   Объявляет — float CollisionSampleSpacingVal = InAddSamplesForCollision ? InCollisionSampleSpacing : 0.0f;
1092   Вызывает RandomReduceSelection(InTransformSelection, InRandomSeed, InChanceToFracture)
1093   Вызывает UE::Private::FractureHelpers::ConvertToLeafSelection(*GeomCollection, InTransformSelection)
1094   Объявляет — TArray<int32> TransformSelectionArr = InTransformSelection.AsArrayValidated(*GeomCollection);
1096   Если (!FFractureEngineSelection::IsBoneSelectionValid(InOutCollection, TransformSelectionArr))
1098     Возвращает INDEX_NONE
1101   Объявляет — float GroutVal = 0.f;
1102   Объявляет — const bool bBricksAreTouching = InGrout <= UE_KINDA_SMALL_NUMBER;
1103   Объявляет — FPlanarCells Cells = FPlanarCells(BricksToCut, bBricksAreTouching);
1105   Объявляет — int32 ResultGeometryIndex = CutMultipleWithPlanarCells(Cells, *GeomCollection, TransformSelectionArr, GroutVal, CollisionSampleSpacingVal, InRandomSeed, InTransform, true, true, nullptr, Origin, IslandSplitSettings);
1107   Вызывает UE::Private::FractureHelpers::ProcessNewlyFracturedBones(*GeomCollection, ResultGeometryIndex)
1109   Записывает в InOutCollection значение (const FManagedArrayCollection&)(*GeomCollection)
1111   Возвращает ResultGeometryIndex
1114 Возвращает INDEX_NONE
```

<a id="sym-244920"></a>

## FFractureEngineFracturing::GenerateMeshTransforms

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1117 · function

```
void FFractureEngineFracturing::GenerateMeshTransforms(TArray<FTransform> & MeshTransforms,const FBox & InBoundingBox,const int32 InRandomSeed,const EMeshCutterCutDistribution InCutDistribution,const int32 InNumberToScatter,const int32 InGridX,const int32 InGridY,const int32 InGridZ,const float InVariability,const float InMinScaleFactor,const float InMaxScaleFactor,const bool InRandomOrientation,const float InRollRange,const float InPitchRange,const float InYawRange)
```

AST · строки 1117–1189

```
1133 Объявляет — FRandomStream RandStream(InRandomSeed);
1135 Объявляет — FBox Bounds = InBoundingBox;
1136 Объявляет — const FVector Extent(Bounds.Max - Bounds.Min);
1138 Объявляет — TArray<FVector> Positions;
1139 Если (InCutDistribution == EMeshCutterCutDistribution::UniformRandom)
1141   Вызывает Positions.Reserve(InNumberToScatter)
1142   Цикл — for (int32 Idx = 0; Idx < InNumberToScatter; ++Idx)
1144     Вызывает Positions.Emplace(Bounds.Min + FVector(RandStream.FRand(), RandStream.FRand(), RandStream.FRand()) * Extent)
1147 Иначе
1147   Если (InCutDistribution == EMeshCutterCutDistribution::Grid)
1149     Вызывает Positions.Reserve(InGridX * InGridY * InGridZ)
1150     Объявляет — auto ToFrac = [](int32 Val, int32 NumVals) -> FVector::FReal { return (FVector::FReal(Val) + FVector::FReal(.5)) / FVector::FReal(NumVals); };
1154     Цикл — for (int32 X = 0; X < InGridX; ++X)
1156       Объявляет — FVector::FReal XFrac = ToFrac(X, InGridX);
1157       Цикл — for (int32 Y = 0; Y < InGridY; ++Y)
1159         Объявляет — FVector::FReal YFrac = ToFrac(Y, InGridY);
1160         Цикл — for (int32 Z = 0; Z < InGridZ; ++Z)
1162           Объявляет — FVector::FReal ZFrac = ToFrac(Z, InGridZ);
1163           Вызывает Positions.Emplace(Bounds.Min + FVector(XFrac, YFrac, ZFrac) * Extent)
1168     Перебор — for (FVector& Position : Positions)
1170       Обновляет Position операцией += с (RandStream.VRand() * RandStream.FRand() * InVariability)
1174 Вызывает MeshTransforms.Reserve(MeshTransforms.Num() + Positions.Num())
1175 Перебор — for (const FVector& Position : Positions)
1177   Объявляет — const FVector ScaleVec(RandStream.FRandRange(InMinScaleFactor, InMaxScaleFactor));
1178   Объявляет — FRotator Orientation = FRotator::ZeroRotator;
1179   Если (InRandomOrientation)
1181     Записывает в Orientation значение FRotator( RandStream.FRandRange(-InPitchRange, InPitchRange), RandStream.FRandRange(-InYawRange, InYawRange), RandStream.FRandRange(-InRollRange, InRollRange) )
1187   Вызывает MeshTransforms.Emplace(FTransform(Orientation, Position, ScaleVec))
```

<a id="sym-244921"></a>

## FFractureEngineFracturing::GenerateMeshTransforms::__anon84bb11210102

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1151 · function

```
FVector::FReal FFractureEngineFracturing::GenerateMeshTransforms::__anon84bb11210102(int32 Val, int32 NumVals)
```

Лямбда AST · строки 1151–1153

```
1150 Захват лямбды — []
1152 Возвращает (FVector::FReal(Val) + FVector::FReal(.5)) / FVector::FReal(NumVals)
```

<a id="sym-244922"></a>

## FFractureEngineFracturing::MeshArrayCutter

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1191 · function

```
int32 FFractureEngineFracturing::MeshArrayCutter(TArray<FTransform> & MeshTransforms,FManagedArrayCollection & InOutCollection,const FDataflowTransformSelection & InTransformSelectionConst,TArrayView<const UE::Geometry::FDynamicMesh3 * > InDynCuttingMeshes,const EMeshCutterPerCutMeshSelection PerCutMeshSelection,const int32 InRandomSeed,const float InChanceToFracture,const FIslandSplitSettings IslandSplitSettings,const float InCollisionSampleSpacing)
```

AST · строки 1191–1309

```
1202 Если (InOutCollection.NumElements(FTransformCollection::TransformGroup) == 0)
1205   Возвращает -1
1208 Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InOutCollection.NewCopy<FGeometryCollection>()))
1211   Объявляет — FInternalSurfaceMaterials InternalSurfaceMaterials;
1213   Объявляет — int32 ResultGeometryIndex = -1;
1215   Объявляет — const int32 OriginalNumTransforms = InOutCollection.NumElements(FGeometryCollection::TransformGroup);
1217   Объявляет — FRandomStream RandStream(InRandomSeed);
1219   Объявляет — FDataflowTransformSelection InTransformSelection = InTransformSelectionConst;
1220   Вызывает RandomReduceSelection(InTransformSelection, InRandomSeed, InChanceToFracture)
1221   Вызывает UE::Private::FractureHelpers::ConvertToLeafSelection(*GeomCollection, InTransformSelection)
1222   Объявляет — TArray<int32> TransformSelectionArr = InTransformSelection.AsArrayValidated(*GeomCollection);
1224   Объявляет — int32 SequentialMeshIndex = 0;
1225   Перебор — for (const FTransform& ScatterTransform : MeshTransforms)
1227     Объявляет — auto ApplyCut = [&ScatterTransform, &InternalSurfaceMaterials, &GeomCollection, &TransformSelectionArr, InCollisionSampleSpacing, IslandSplitSettings, &ResultGeometryIndex] (const UE::Geometry::FDynamicMesh3& CuttingMesh) { constexpr bool bSetDefaultInternalMaterialsFromCollection = true; int32 Index = CutWithMesh(CuttingMesh, ScatterTransform, InternalSurfaceMaterials, *GeomCollection, TransformSelectionArr, InCollisionSampleSpacing, FTransform::Identity, bSetDefaultInternalMaterialsFromCollection, nullptr, IslandSplitSettings); UE::Private::FractureHelpers::ProcessNewlyFracturedBones(*GeomCollection, Index); int32 NewLen = Algo::RemoveIf(TransformSelectionArr, [&GeomCollection](int32 Bone) { return !GeomCollection->IsVisible(Bone); // remove already-fractured pieces from the to-cut list }); TransformSelectionArr.SetNum(NewLen); if (ResultGeometryIndex == -1) { ResultGeometryIndex = Index; } if (Index > -1) { const int32 TransformIdx = GeomCollection->TransformIndex[Index]; // after a successful cut, also consider any new bones added by the cut for (int32 NewBoneIdx = TransformIdx; NewBoneIdx < GeomCollection->NumElements(FGeometryCollection::TransformGroup); NewBoneIdx++) { TransformSelectionArr.Add(NewBoneIdx); } } };
1256     Выбор ветви — switch (PerCutMeshSelection)
1258       Ветка EMeshCutterPerCutMeshSelection::All
1259         Перебор — for (const UE::Geometry::FDynamicMesh3* Mesh : InDynCuttingMeshes)
1261           Вызывает ApplyCut(*Mesh)
1263         Выходит из ближайшего цикла или switch — break;
1264       Ветка EMeshCutterPerCutMeshSelection::Random
1265         Вызывает ApplyCut(*InDynCuttingMeshes[RandStream.RandHelper(InDynCuttingMeshes.Num())])
1266         Выходит из ближайшего цикла или switch — break;
1267       Ветка EMeshCutterPerCutMeshSelection::Sequential
1268         Вызывает ApplyCut(*InDynCuttingMeshes[SequentialMeshIndex])
1269         Записывает в SequentialMeshIndex значение (SequentialMeshIndex + 1) % InDynCuttingMeshes.Num()
1270         Выходит из ближайшего цикла или switch — break;
1271       Ветка default
1272         Вызывает checkNoEntry()
1276   Если (ResultGeometryIndex > -1)
1278     Объявляет — TArray<int32> ToRemove;
1279     Цикл — for (int32 NewIdx = OriginalNumTransforms; NewIdx < GeomCollection->NumElements(FGeometryCollection::TransformGroup); ++NewIdx)
1281       Если (GeomCollection->IsRigid(NewIdx))
1283         Объявляет — int32 ParentIdx = GeomCollection->Parent[NewIdx];
1284         Если (ParentIdx >= OriginalNumTransforms)
1286           Тело цикла — do
1288             Записывает в ParentIdx значение GeomCollection->Parent[ParentIdx]
1286           Условие продолжения — (GeomCollection->Parent[ParentIdx] >= OriginalNumTransforms)
1290           Вызывает GeomCollection->ParentTransforms(ParentIdx, NewIdx)
1293       Иначе
1295         Вызывает ToRemove.Add(NewIdx)
1298     Объявляет — FManagedArrayCollection::FProcessingParameters ProcessingParams;
1299     Записывает в ProcessingParams.bDoValidation значение false
1300     Вызывает GeomCollection->RemoveElements(FGeometryCollection::TransformGroup, ToRemove, ProcessingParams)
1303   Записывает в InOutCollection значение (const FManagedArrayCollection&)(*GeomCollection)
1305   Возвращает ResultGeometryIndex
1308 Возвращает INDEX_NONE
```

<a id="sym-244923"></a>

## FFractureEngineFracturing::MeshArrayCutter::__anon84bb11210202

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1230 · function

```
FFractureEngineFracturing::MeshArrayCutter::__anon84bb11210202(const UE::Geometry::FDynamicMesh3& CuttingMesh)
```

Лямбда AST · строки 1230–1255

```
1228 Захват лямбды — [&ScatterTransform, &InternalSurfaceMaterials, &GeomCollection, &TransformSelectionArr, InCollisionSampleSpacing, IslandSplitSettings, &ResultGeometryIndex]
1231 Объявляет — constexpr bool bSetDefaultInternalMaterialsFromCollection = true;
1232 Объявляет — int32 Index = CutWithMesh(CuttingMesh, ScatterTransform, InternalSurfaceMaterials, *GeomCollection, TransformSelectionArr, InCollisionSampleSpacing, FTransform::Identity, bSetDefaultInternalMaterialsFromCollection, nullptr, IslandSplitSettings);
1234 Вызывает UE::Private::FractureHelpers::ProcessNewlyFracturedBones(*GeomCollection, Index)
1236 Объявляет — int32 NewLen = Algo::RemoveIf(TransformSelectionArr, [&GeomCollection](int32 Bone) { return !GeomCollection->IsVisible(Bone); // remove already-fractured pieces from the to-cut list });
1240 Вызывает TransformSelectionArr.SetNum(NewLen)
1242 Если (ResultGeometryIndex == -1)
1244   Записывает в ResultGeometryIndex значение Index
1246 Если (Index > -1)
1248   Объявляет — const int32 TransformIdx = GeomCollection->TransformIndex[Index];
1250   Цикл — for (int32 NewBoneIdx = TransformIdx; NewBoneIdx < GeomCollection->NumElements(FGeometryCollection::TransformGroup); NewBoneIdx++)
1252     Вызывает TransformSelectionArr.Add(NewBoneIdx)
```

<a id="sym-244924"></a>

## FFractureEngineFracturing::MeshArrayCutter::__anon84bb11210202::__anon84bb11210302

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1237 · function

```
FFractureEngineFracturing::MeshArrayCutter::__anon84bb11210202::__anon84bb11210302(int32 Bone)
```

Лямбда AST · строки 1237–1239

```
1236 Захват лямбды — [&GeomCollection]
1238 Возвращает !GeomCollection->IsVisible(Bone)
```

<a id="sym-244925"></a>

## FFractureEngineFracturing::MeshCutter

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1311 · function

```
int32 FFractureEngineFracturing::MeshCutter(TArray<FTransform> & MeshTransforms,FManagedArrayCollection & InOutCollection,const FDataflowTransformSelection & InTransformSelection,const UE::Geometry::FDynamicMesh3 & InDynCuttingMesh,const int32 InRandomSeed,const float InChanceToFracture,const FIslandSplitSettings IslandSplitSettings,const float InCollisionSampleSpacing)
```

AST · строки 1311–1324

```
1320 Объявляет — const UE::Geometry::FDynamicMesh3* LocalCutterPtr = &InDynCuttingMesh;
1321 Возвращает MeshArrayCutter(MeshTransforms, InOutCollection, InTransformSelection, TArrayView<const UE::Geometry::FDynamicMesh3*>(&LocalCutterPtr, 1), EMeshCutterPerCutMeshSelection::All, InRandomSeed, InChanceToFracture, IslandSplitSettings, InCollisionSampleSpacing)
```

<a id="sym-244926"></a>

## FFractureEngineFracturing::UniformFracture

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1326 · function

```
int32 FFractureEngineFracturing::UniformFracture(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const FUniformFractureSettings & InUniformFractureSettings)
```

AST · строки 1326–1445

```
1331 Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InOutCollection.NewCopy<FGeometryCollection>()))
1333   Вызывает RandomReduceSelection(InTransformSelection, InUniformFractureSettings.RandomSeed, InUniformFractureSettings.ChanceToFracture)
1334   Вызывает UE::Private::FractureHelpers::ConvertToLeafSelection(*GeomCollection, InTransformSelection)
1335   Объявляет — TArray<int32> TransformSelectionArr = InTransformSelection.AsArrayValidated(*GeomCollection);
1337   Если (!FFractureEngineSelection::IsBoneSelectionValid(InOutCollection, TransformSelectionArr))
1339     Возвращает INDEX_NONE
1343   Объявляет — const TManagedArray<FTransform3f>& Transform = GeomCollection->GetAttribute<FTransform3f>(FTransformCollection::TransformAttribute, FGeometryCollection::TransformGroup);
1344   Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = GeomCollection->GetAttribute<int32>(FGeometryCollection::TransformToGeometryIndexAttribute, FGeometryCollection::TransformGroup);
1345   Объявляет — const TManagedArray<FBox>& BoundingBoxes = GeomCollection->GetAttribute<FBox>(FGeometryCollection::BoundingBoxAttribute, FGeometryCollection::GeometryGroup);
1347   Объявляет — TArray<FTransform> Transforms;
1348   Вызывает GeometryCollectionAlgo::GlobalMatrices(Transform, GeomCollection->Parent, Transforms)
1350   Объявляет — int32 TransformCount = Transform.Num();
1351   Объявляет — TMap<int32, FBox> BoundsToBone;
1352   Цикл — for (int32 Index = 0; Index < TransformCount; ++Index)
1354     Если (TransformToGeometryIndex[Index] > INDEX_NONE)
1356       Вызывает BoundsToBone.Add(Index, BoundingBoxes[TransformToGeometryIndex[Index]].TransformBy(Transforms[Index]))
1360   Объявляет — FBox BoundingBox(ForceInit);
1362   Если (InUniformFractureSettings.GroupFracture)
1364     Объявляет — FBox Bounds(ForceInit);
1365     Перебор — for (int32 TransformIndex : TransformSelectionArr)
1367       Если (TransformToGeometryIndex[TransformIndex] > INDEX_NONE)
1369         Обновляет Bounds операцией += с BoundsToBone[TransformIndex]
1373     Записывает в BoundingBox значение Bounds
1376     Объявляет — FUniformFractureProcSettings UniformFractureProcSettings;
1377     Записывает в UniformFractureProcSettings.BBox значение BoundingBox
1378     Записывает в UniformFractureProcSettings.Transform значение InUniformFractureSettings.Transform
1379     Записывает в UniformFractureProcSettings.MinVoronoiSites значение InUniformFractureSettings.MinVoronoiSites
1380     Записывает в UniformFractureProcSettings.MaxVoronoiSites значение InUniformFractureSettings.MaxVoronoiSites
1381     Записывает в UniformFractureProcSettings.InternalMaterialID значение InUniformFractureSettings.InternalMaterialID
1382     Записывает в UniformFractureProcSettings.RandomSeed значение InUniformFractureSettings.RandomSeed
1383     Записывает в UniformFractureProcSettings.SplitIslands значение InUniformFractureSettings.SplitIslands
1384     Записывает в UniformFractureProcSettings.CloseVertexDistance значение InUniformFractureSettings.CloseVertexDistance
1385     Записывает в UniformFractureProcSettings.VertexToSurfaceBridgeDistance значение InUniformFractureSettings.VertexToSurfaceBridgeDistance
1386     Записывает в UniformFractureProcSettings.Grout значение InUniformFractureSettings.Grout
1387     Записывает в UniformFractureProcSettings.NoiseSettings значение InUniformFractureSettings.NoiseSettings
1388     Записывает в UniformFractureProcSettings.AddSamplesForCollision значение InUniformFractureSettings.AddSamplesForCollision
1389     Записывает в UniformFractureProcSettings.CollisionSampleSpacing значение InUniformFractureSettings.CollisionSampleSpacing
1391     Объявляет — int ResultGeometryIndex = UE::Private::FractureHelpers::UniformFractureProc( GeomCollection, TransformSelectionArr, UniformFractureProcSettings);
1396     Записывает в InOutCollection значение (const FManagedArrayCollection&)(*GeomCollection)
1398     Возвращает ResultGeometryIndex
1400   Иначе
1402     Объявляет — int ResultGeometryIndex = INDEX_NONE;
1404     Перебор — for (int32 TransformIndex : TransformSelectionArr)
1406       Объявляет — TArray<int32> TransformSelection;
1407       Объявляет — int32 Seed;
1409       Если (TransformToGeometryIndex[TransformIndex] > INDEX_NONE)
1411         Вызывает TransformSelection.Add(TransformIndex)
1412         Записывает в Seed значение InUniformFractureSettings.RandomSeed + TransformIndex
1413         Записывает в BoundingBox значение BoundsToBone[TransformIndex]
1416         Объявляет — FUniformFractureProcSettings UniformFractureProcSettings;
1417         Записывает в UniformFractureProcSettings.BBox значение BoundingBox
1418         Записывает в UniformFractureProcSettings.Transform значение InUniformFractureSettings.Transform
1419         Записывает в UniformFractureProcSettings.MinVoronoiSites значение InUniformFractureSettings.MinVoronoiSites
1420         Записывает в UniformFractureProcSettings.MaxVoronoiSites значение InUniformFractureSettings.MaxVoronoiSites
1421         Записывает в UniformFractureProcSettings.InternalMaterialID значение InUniformFractureSettings.InternalMaterialID
1422         Записывает в UniformFractureProcSettings.RandomSeed значение Seed
1423         Записывает в UniformFractureProcSettings.SplitIslands значение InUniformFractureSettings.SplitIslands
1424         Записывает в UniformFractureProcSettings.CloseVertexDistance значение InUniformFractureSettings.CloseVertexDistance
1425         Записывает в UniformFractureProcSettings.VertexToSurfaceBridgeDistance значение InUniformFractureSettings.VertexToSurfaceBridgeDistance
1426         Записывает в UniformFractureProcSettings.Grout значение InUniformFractureSettings.Grout
1427         Записывает в UniformFractureProcSettings.NoiseSettings значение InUniformFractureSettings.NoiseSettings
1428         Записывает в UniformFractureProcSettings.AddSamplesForCollision значение InUniformFractureSettings.AddSamplesForCollision
1429         Записывает в UniformFractureProcSettings.CollisionSampleSpacing значение InUniformFractureSettings.CollisionSampleSpacing
1431         Записывает в ResultGeometryIndex значение UE::Private::FractureHelpers::UniformFractureProc( GeomCollection, TransformSelection, UniformFractureProcSettings)
1438     Записывает в InOutCollection значение (const FManagedArrayCollection&)(*GeomCollection)
1440     Возвращает ResultGeometryIndex
1444 Возвращает INDEX_NONE
```

<a id="sym-244927"></a>

## UE::Dataflow::Private::SetBoneColor

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1449 · function

```
void UE::Dataflow::Private::SetBoneColor(FManagedArrayCollection & InCollection,const int32 InBoneIdx,const FLinearColor InBoneColor)
```

AST · строки 1449–1464

```
1451 Объявляет — const TManagedArray<TSet<int32>>& Children = InCollection.GetAttribute<TSet<int32>>(FTransformCollection::ChildrenAttribute, FGeometryCollection::TransformGroup);
1452 Объявляет — TManagedArray<FLinearColor>& BoneColors = InCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::BoneColorAttribute, FGeometryCollection::TransformGroup);
1454 Если (Children[InBoneIdx].Num() == 0)
1456   Записывает в BoneColors[InBoneIdx] значение InBoneColor
1457   Завершает вызов без значения
1460 Перебор — for (int32 Child : Children[InBoneIdx])
1462   Вызывает SetBoneColor(InCollection, Child, InBoneColor)
```

<a id="sym-244928"></a>

## UE::Dataflow::Private::GetRandomColor

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1466 · function

```
FLinearColor UE::Dataflow::Private::GetRandomColor(const FRandomStream & InRandomStream,const int32 InColorRangeMin,const int32 InColorRangeMax)
```

AST · строки 1466–1473

```
1468 Объявляет — const uint8 R = static_cast<uint8>(InRandomStream.FRandRange(InColorRangeMin, InColorRangeMax));
1469 Объявляет — const uint8 G = static_cast<uint8>(InRandomStream.FRandRange(InColorRangeMin, InColorRangeMax));
1470 Объявляет — const uint8 B = static_cast<uint8>(InRandomStream.FRandRange(InColorRangeMin, InColorRangeMax));
1472 Возвращает FLinearColor(FColor(R, G, B, 255))
```

<a id="sym-244929"></a>

## FFractureEngineFracturing::InitColors

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1476 · function

```
void FFractureEngineFracturing::InitColors(FManagedArrayCollection & InCollection)
```

AST · строки 1476–1493

```
1478 Объявляет — const UDataflowSettings* DataflowSettings = GetDefault<UDataflowSettings>();
1480 Объявляет — TManagedArray<FLinearColor>& BoneColors = InCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::BoneColorAttribute, FGeometryCollection::TransformGroup);
1481 Объявляет — const int32 NumBones = BoneColors.Num();
1482 Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
1484   Записывает в BoneColors[BoneIdx] значение DataflowSettings->TransformLevelColors.BlankColor
1487 Объявляет — TManagedArray<FLinearColor>& VertexColors = InCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::ColorAttribute, FGeometryCollection::VerticesGroup);
1488 Объявляет — const int32 NumVertices = VertexColors.Num();
1489 Цикл — for (int32 VertexIdx = 0; VertexIdx < NumVertices; ++VertexIdx)
1491   Записывает в VertexColors[VertexIdx] значение DataflowSettings->TransformLevelColors.BlankColor
1491   Операция — ;
```

<a id="sym-244930"></a>

## FFractureEngineFracturing::TransferBoneColorToVertexColor

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1495 · function

```
void FFractureEngineFracturing::TransferBoneColorToVertexColor(FManagedArrayCollection & InCollection)
```

AST · строки 1495–1521

```
1497 Объявляет — const int32 NumTransforms = InCollection.NumElements(FGeometryCollection::TransformGroup);
1499 Объявляет — TManagedArray<FLinearColor>& BoneColors = InCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::BoneColorAttribute, FGeometryCollection::TransformGroup);
1500 Объявляет — const TManagedArray<int32>& TransformToGeometryIndexArr = InCollection.GetAttribute<int32>(FGeometryCollection::TransformToGeometryIndexAttribute, FGeometryCollection::TransformGroup);
1501 Объявляет — const TManagedArray<int32>& VertexStartArr = InCollection.GetAttribute<int32>(FGeometryCollection::VertexStartAttribute, FGeometryCollection::GeometryGroup);
1502 Объявляет — const TManagedArray<int32>& VertexCountArr = InCollection.GetAttribute<int32>(FGeometryCollection::VertexCountAttribute, FGeometryCollection::GeometryGroup);
1504 Объявляет — TManagedArray<FLinearColor>& VertexColorArr = InCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::ColorAttribute, FGeometryCollection::VerticesGroup);
1506 Цикл — for (int32 TransformIdx = 0; TransformIdx < NumTransforms; ++TransformIdx)
1508   Объявляет — const int32 GeometryIndex = TransformToGeometryIndexArr[TransformIdx];
1510   Если (GeometryIndex != -1)
1512     Объявляет — const int32 VertexStart = VertexStartArr[GeometryIndex];
1513     Объявляет — const int32 VertexCount = VertexCountArr[GeometryIndex];
1515     Цикл — for (int32 VertexIdx = VertexStart; VertexIdx < VertexStart + VertexCount; ++VertexIdx)
1517       Записывает в VertexColorArr[VertexIdx] значение BoneColors[TransformIdx]
```

<a id="sym-244931"></a>

## FFractureEngineFracturing::SetBoneColorByParent

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1523 · function

```
void FFractureEngineFracturing::SetBoneColorByParent(FManagedArrayCollection & InCollection,const FRandomStream & InRandomStream,int32 InLevel,const int32 InColorRangeMin,const int32 InColorRangeMax)
```

AST · строки 1523–1559

```
1530 Объявляет — TManagedArray<FLinearColor>& BoneColors = InCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::BoneColorAttribute, FGeometryCollection::TransformGroup);
1531 Объявляет — const int32 NumBones = BoneColors.Num();
1532 Объявляет — const TManagedArray<int32>& Levels = InCollection.GetAttribute<int32>(FTransformCollection::LevelAttribute, FGeometryCollection::TransformGroup);
1533 Объявляет — const TManagedArray<TSet<int32>>& Children = InCollection.GetAttribute<TSet<int32>>(FTransformCollection::ChildrenAttribute, FGeometryCollection::TransformGroup);
1535 Если (InLevel == 0)
1537   Объявляет — FLinearColor Color = UE::Dataflow::Private::GetRandomColor(InRandomStream, InColorRangeMin, InColorRangeMax);
1539   Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
1541     Записывает в BoneColors[BoneIdx] значение Color
1544 Иначе
1544   Если (InLevel > 0)
1546     Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
1548       Если (Levels[BoneIdx] == InLevel - 1)
1550         Объявляет — FLinearColor Color = UE::Dataflow::Private::GetRandomColor(InRandomStream, InColorRangeMin, InColorRangeMax);
1552         Перебор — for (int32 ChildBoneIdx : Children[BoneIdx])
1554           Вызывает UE::Dataflow::Private::SetBoneColor(InCollection, ChildBoneIdx, Color)
```

<a id="sym-244932"></a>

## FFractureEngineFracturing::SetBoneColorByLevel

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1561 · function

```
void FFractureEngineFracturing::SetBoneColorByLevel(FManagedArrayCollection & InCollection,int32 InLevel)
```

AST · строки 1561–1584

```
1563 Объявляет — const UDataflowSettings* DataflowSettings = GetDefault<UDataflowSettings>();
1564 Объявляет — const int32 NumTransformLevelColors = DataflowSettings->TransformLevelColors.LevelColors.Num();
1566 Объявляет — TManagedArray<FLinearColor>& BoneColors = InCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::BoneColorAttribute, FGeometryCollection::TransformGroup);
1567 Объявляет — const int32 NumBones = BoneColors.Num();
1568 Объявляет — const TManagedArray<int32>& Levels = InCollection.GetAttribute<int32>(FTransformCollection::LevelAttribute, FGeometryCollection::TransformGroup);
1570 Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
1572   Если (InLevel >= 0)
1574     Если (Levels[BoneIdx] >= InLevel)
1576       Записывает в BoneColors[BoneIdx] значение DataflowSettings->TransformLevelColors.LevelColors[InLevel % NumTransformLevelColors]
1578     Иначе
1580       Записывает в BoneColors[BoneIdx] значение DataflowSettings->TransformLevelColors.BlankColor
```

<a id="sym-244933"></a>

## FFractureEngineFracturing::SetBoneColorByCluster

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1586 · function

```
void FFractureEngineFracturing::SetBoneColorByCluster(FManagedArrayCollection & InCollection,const FRandomStream & InRandomStream,int32 InLevel,const int32 InColorRangeMin,const int32 InColorRangeMax)
```

AST · строки 1586–1640

```
1593 Объявляет — const UDataflowSettings* DataflowSettings = GetDefault<UDataflowSettings>();
1595 Объявляет — TArray<FLinearColor> RandomColors;
1597 Объявляет — FRandomStream Random(1);
1598 Цикл — for (int i = 0; i < 100; i++)
1600   Объявляет — const uint8 R = static_cast<uint8>(Random.FRandRange(InColorRangeMin, InColorRangeMax));
1601   Объявляет — const uint8 G = static_cast<uint8>(Random.FRandRange(InColorRangeMin, InColorRangeMax));
1602   Объявляет — const uint8 B = static_cast<uint8>(Random.FRandRange(InColorRangeMin, InColorRangeMax));
1603   Вызывает RandomColors.Push(FLinearColor(FColor(R, G, B, 255)))
1606 Объявляет — const TManagedArray<int32>& Parents = InCollection.GetAttribute<int32>("Parent", FGeometryCollection::TransformGroup);
1608 Объявляет — const TManagedArray<int32>& Levels = InCollection.GetAttribute<int32>(FTransformCollection::LevelAttribute, FGeometryCollection::TransformGroup);
1609 Объявляет — TManagedArray<FLinearColor>& BoneColors = InCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::BoneColorAttribute, FGeometryCollection::TransformGroup);
1611 Объявляет — const int32 NumParents = Parents.Num();
1613 Цикл — for (int32 BoneIndex = 0, NumBones = NumParents; BoneIndex < NumBones; ++BoneIndex)
1615   Объявляет — FLinearColor BoneColor = FLinearColor(FColor::Black);
1617   Если (Levels[BoneIndex] >= InLevel)
1620     Объявляет — int32 Bone = BoneIndex;
1621     Цикл с условием — while (Bone != -1 && Levels[Bone] > InLevel)
1623       Записывает в Bone значение Parents[Bone]
1626     Объявляет — int32 ColorIndex = Bone + 1;
1627     Записывает в BoneColor значение RandomColors[ColorIndex % RandomColors.Num()]
1629     Записывает в BoneColor значение BoneColor.LinearRGBToHSV()
1630     Обновляет BoneColor.B операцией *= с .5
1631     Записывает в BoneColor значение BoneColor.HSVToLinearRGB()
1633   Иначе
1635     Записывает в BoneColor значение DataflowSettings->TransformLevelColors.BlankColor
1635     Операция — ;
1638   Записывает в BoneColors[BoneIndex] значение BoneColor
```

<a id="sym-244934"></a>

## FFractureEngineFracturing::SetBoneColorByLeafLevel

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1642 · function

```
void FFractureEngineFracturing::SetBoneColorByLeafLevel(FManagedArrayCollection & InCollection,int32 InLevel)
```

AST · строки 1642–1663

```
1644 Объявляет — const UDataflowSettings* DataflowSettings = GetDefault<UDataflowSettings>();
1645 Объявляет — const int32 NumTransformLevelColors = DataflowSettings->TransformLevelColors.LevelColors.Num();
1647 Объявляет — TManagedArray<FLinearColor>& BoneColors = InCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::BoneColorAttribute, FGeometryCollection::TransformGroup);
1648 Объявляет — const int32 NumBones = BoneColors.Num();
1649 Объявляет — const TManagedArray<int32>& Levels = InCollection.GetAttribute<int32>(FTransformCollection::LevelAttribute, FGeometryCollection::TransformGroup);
1650 Объявляет — const TManagedArray<TSet<int32>>& Children = InCollection.GetAttribute<TSet<int32>>(FTransformCollection::ChildrenAttribute, FGeometryCollection::TransformGroup);
1652 Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
1654   Если (Levels[BoneIdx] >= InLevel)
1656     Записывает в BoneColors[BoneIdx] значение Children[BoneIdx].Num() == 0 ? DataflowSettings->TransformLevelColors.LevelColors[Levels[BoneIdx] % NumTransformLevelColors] : FColor::Black
1658   Иначе
1660     Записывает в BoneColors[BoneIdx] значение DataflowSettings->TransformLevelColors.BlankColor
```

<a id="sym-244935"></a>

## FFractureEngineFracturing::SetBoneColorByLeaf

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1665 · function

```
void FFractureEngineFracturing::SetBoneColorByLeaf(FManagedArrayCollection & InCollection,const FRandomStream & InRandomStream,int32 InLevel,const int32 InColorRangeMin,const int32 InColorRangeMax)
```

AST · строки 1665–1688

```
1671 Объявляет — const UDataflowSettings* DataflowSettings = GetDefault<UDataflowSettings>();
1673 Объявляет — TManagedArray<FLinearColor>& BoneColors = InCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::BoneColorAttribute, FGeometryCollection::TransformGroup);
1674 Объявляет — const TManagedArray<int32>& Levels = InCollection.GetAttribute<int32>(FTransformCollection::LevelAttribute, FGeometryCollection::TransformGroup);
1675 Объявляет — const int32 NumBones = BoneColors.Num();
1677 Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
1679   Если (Levels[BoneIdx] >= InLevel)
1681     Записывает в BoneColors[BoneIdx] значение UE::Dataflow::Private::GetRandomColor(InRandomStream, InColorRangeMin, InColorRangeMax)
1683   Иначе
1685     Записывает в BoneColors[BoneIdx] значение DataflowSettings->TransformLevelColors.BlankColor
```

<a id="sym-244936"></a>

## FFractureEngineFracturing::SetBoneColorByAttr

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1690 · function

```
void FFractureEngineFracturing::SetBoneColorByAttr(FManagedArrayCollection & InCollection,const FString InAttribute,const float InMinAttrValue,float InMaxAttrValue,const FLinearColor InMinColor,const FLinearColor InMaxColor)
```

AST · строки 1690–1722

```
1698 Объявляет — const FName AttrName = FName(*InAttribute);
1699 Если (InCollection.HasAttribute(AttrName, FGeometryCollection::TransformGroup))
1701   Объявляет — const TManagedArray<float>& AttrValues = InCollection.GetAttribute<float>(AttrName, FGeometryCollection::TransformGroup);
1702   Объявляет — TManagedArray<FLinearColor>& BoneColors = InCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::BoneColorAttribute, FGeometryCollection::TransformGroup);
1704   Цикл — for (int32 Idx = 0; Idx < AttrValues.Num(); ++Idx)
1706     Объявляет — float AttrValue = AttrValues[Idx];
1709     Записывает в AttrValue значение FMath::Max(AttrValue, InMinAttrValue)
1710     Записывает в AttrValue значение FMath::Min(AttrValue, InMaxAttrValue)
1711     Если (InMaxAttrValue < InMinAttrValue)
1713       Записывает в InMaxAttrValue значение InMinAttrValue + 0.01f
1717     Объявляет — float Alpha = (AttrValue - InMinAttrValue) / (InMaxAttrValue - InMinAttrValue);
1718     Объявляет — FLinearColor NewColor = FLinearColor::LerpUsingHSV(InMinColor, InMaxColor, Alpha);
1719     Записывает в BoneColors[Idx] значение NewColor
```

<a id="sym-244937"></a>

## FFractureEngineFracturing::SetBoneColorRandom

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineFracturing.cpp, строка 1724 · function

```
void FFractureEngineFracturing::SetBoneColorRandom(FManagedArrayCollection & InCollection,const FRandomStream & InRandomStream)
```

AST · строки 1724–1739

```
1728 Объявляет — TManagedArray<FLinearColor>& BoneColors = InCollection.ModifyAttribute<FLinearColor>(FGeometryCollection::BoneColorAttribute, FGeometryCollection::TransformGroup);
1729 Объявляет — const int32 NumBones = BoneColors.Num();
1731 Цикл — for (int32 Idx = 0; Idx < NumBones; ++Idx)
1733   Объявляет — const uint8 R = static_cast<uint8>(InRandomStream.FRandRange(5, 105));
1734   Объявляет — const uint8 G = static_cast<uint8>(InRandomStream.FRandRange(5, 105));
1735   Объявляет — const uint8 B = static_cast<uint8>(InRandomStream.FRandRange(5, 105));
1737   Записывает в BoneColors[Idx] значение FLinearColor(FColor(R, G, B, 255))
```

<a id="sym-244938"></a>

## UE::FractureEngineMaterialHelpers::SetMaterialOnFaceRange

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineMaterials.cpp, строка 9 · function

```
void UE::FractureEngineMaterialHelpers::SetMaterialOnFaceRange(const TManagedArray<bool> & Internal,TManagedArray<int32> & Material,int32 Start,int32 End,FFractureEngineMaterials::ETargetFaces TargetFaces,int32 MaterialID)
```

AST · строки 9–20

```
11 Объявляет — bool bAllFaces = TargetFaces == FFractureEngineMaterials::ETargetFaces::AllFaces;
12 Объявляет — bool bInternalFaces = TargetFaces == FFractureEngineMaterials::ETargetFaces::InternalFaces;
13 Цикл — for (int32 FIdx = Start; FIdx < End; ++FIdx)
15   Если (bAllFaces || bInternalFaces == Internal[FIdx])
17     Записывает в Material[FIdx] значение MaterialID
```

<a id="sym-244939"></a>

## FFractureEngineMaterials::SetMaterial

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineMaterials.cpp, строка 24 · function

```
void FFractureEngineMaterials::SetMaterial(FManagedArrayCollection & InCollection,const TArray<int32> & InBoneSelection,ETargetFaces TargetFaces,int32 MaterialID)
```

AST · строки 24–54

```
26 Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(InCollection);
28 Если (!MeshFacade.IsValid())
30   Завершает вызов без значения
33 Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = MeshFacade.TransformToGeometryIndexAttribute.Get();
34 Объявляет — const TManagedArray<int32>& FaceStart = MeshFacade.FaceStartAttribute.Get();
35 Объявляет — const TManagedArray<int32>& FaceCount = MeshFacade.FaceCountAttribute.Get();
36 Объявляет — const TManagedArray<bool>& Internal = MeshFacade.InternalAttribute.Get();
37 Объявляет — TManagedArray<int32>& Material = MeshFacade.MaterialIDAttribute.Modify();
39 Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
40 Объявляет — TArray<int32> BoneIndices = InBoneSelection;
41 Вызывает TransformSelectionFacade.ConvertSelectionToRigidNodes(BoneIndices)
42 Вызывает TransformSelectionFacade.Sanitize(BoneIndices)
44 Перебор — for (int32 Index : BoneIndices)
46   Если (TransformToGeometryIndex[Index] > INDEX_NONE)
48     Объявляет — int32 Start = FaceStart[TransformToGeometryIndex[Index]];
49     Объявляет — int32 End = Start + FaceCount[TransformToGeometryIndex[Index]];
51     Вызывает UE::FractureEngineMaterialHelpers::SetMaterialOnFaceRange(Internal, Material, Start, End, TargetFaces, MaterialID)
```

<a id="sym-244940"></a>

## FFractureEngineMaterials::SetMaterialOnGeometryAfter

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineMaterials.cpp, строка 57 · function

```
void FFractureEngineMaterials::SetMaterialOnGeometryAfter(FManagedArrayCollection & InCollection,int32 FirstGeometryIndex,ETargetFaces TargetFaces,int32 MaterialID)
```

AST · строки 57–79

```
59 Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(InCollection);
61 Если (!MeshFacade.IsValid())
63   Завершает вызов без значения
66 Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = MeshFacade.TransformToGeometryIndexAttribute.Get();
67 Объявляет — const TManagedArray<int32>& FaceStart = MeshFacade.FaceStartAttribute.Get();
68 Объявляет — const TManagedArray<int32>& FaceCount = MeshFacade.FaceCountAttribute.Get();
69 Объявляет — const TManagedArray<bool>& Internal = MeshFacade.InternalAttribute.Get();
70 Объявляет — TManagedArray<int32>& Material = MeshFacade.MaterialIDAttribute.Modify();
72 Цикл — for (int32 GeoIdx = FirstGeometryIndex, NumGeometry = FaceStart.Num(); GeoIdx < NumGeometry; ++GeoIdx)
74   Объявляет — int32 Start = FaceStart[GeoIdx];
75   Объявляет — int32 End = Start + FaceCount[GeoIdx];
77   Вызывает UE::FractureEngineMaterialHelpers::SetMaterialOnFaceRange(Internal, Material, Start, End, TargetFaces, MaterialID)
```

<a id="sym-244941"></a>

## FFractureEnginePlugin::StartupModule

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEnginePlugin.cpp, строка 11 · prototype

```
void FFractureEnginePlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-244942"></a>

## FFractureEnginePlugin::ShutdownModule

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEnginePlugin.cpp, строка 12 · prototype

```
void FFractureEnginePlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0245.md#sym-244944)

<a id="sym-244943"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEnginePlugin.cpp, строка 15 · function

```
IMPLEMENT_MODULE(FFractureEnginePlugin,FractureEngine)
```

Границы Ctags · строки 15–22

```
20 Пустое тело функции.
```

<a id="sym-244944"></a>

## FFractureEnginePlugin::ShutdownModule

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEnginePlugin.cpp, строка 25 · function

```
void FFractureEnginePlugin::ShutdownModule()
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-244945"></a>

## FFractureEngineSampling::ComputeUniformPointSampling

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSampling.cpp, строка 20 · function

```
void FFractureEngineSampling::ComputeUniformPointSampling(const UE::Geometry::FDynamicMesh3 & InMesh,const float InSamplingRadius,const int32 InMaxNumSamples,const float InSubSampleDensity,const int32 InRandomSeed,TArray<FTransform> & OutSamples,TArray<int32> & OutTriangleIDs,TArray<FVector> & OutBarycentricCoords)
```

AST · строки 20–53

```
29 Если (InMesh.VertexCount())
31   Объявляет — UE::Geometry::FMeshSurfacePointSampling Sampler;
32   Записывает в Sampler.SampleRadius значение InSamplingRadius
33   Записывает в Sampler.MaxSamples значение InMaxNumSamples
34   Записывает в Sampler.RandomSeed значение InRandomSeed
35   Записывает в Sampler.SubSampleDensity значение InSubSampleDensity
36   Записывает в Sampler.bComputeBarycentrics значение true
38   Вызывает Sampler.ComputePoissonSampling(InMesh)
40   Объявляет — int32 NumSamples = Sampler.Samples.Num();
41   Вызывает OutSamples.SetNumUninitialized(NumSamples)
42   Вызывает OutTriangleIDs.SetNumUninitialized(NumSamples)
43   Вызывает OutBarycentricCoords.SetNumUninitialized(NumSamples)
45   Цикл — for (int32 Idx = 0; Idx < NumSamples; ++Idx)
47     Объявляет — const UE::Geometry::FFrame3d& Frame = Sampler.Samples[Idx];
48     Записывает в OutSamples[Idx] значение Frame.ToFTransform()
49     Записывает в OutTriangleIDs[Idx] значение Sampler.TriangleIDs[Idx]
50     Записывает в OutBarycentricCoords[Idx] значение Sampler.BarycentricCoords[Idx]
```

<a id="sym-244946"></a>

## FFractureEngineSampling::ComputeNonUniformPointSampling

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSampling.cpp, строка 55 · function

```
void FFractureEngineSampling::ComputeNonUniformPointSampling(const UE::Geometry::FDynamicMesh3 & InMesh,const float InSamplingRadius,const int32 InMaxNumSamples,const float InSubSampleDensity,const int32 InRandomSeed,const float InMaxSamplingRadius,const ENonUniformSamplingDistributionMode InSizeDistribution,const float InSizeDistributionPower,TArray<FTransform> & OutSamples,TArray<float> & OutSampleRadii,TArray<int32> & OutTriangleIDs,TArray<FVector> & OutBarycentricCoords)
```

AST · строки 55–101

```
68 Если (InMesh.VertexCount())
70   Объявляет — UE::Geometry::FMeshSurfacePointSampling Sampler;
71   Записывает в Sampler.SampleRadius значение InSamplingRadius
72   Записывает в Sampler.MaxSamples значение InMaxNumSamples
73   Записывает в Sampler.RandomSeed значение InRandomSeed
74   Записывает в Sampler.SubSampleDensity значение InSubSampleDensity
75   Записывает в Sampler.bComputeBarycentrics значение true
77   Если (InMaxSamplingRadius > InSamplingRadius)
79     Записывает в Sampler.MaxSampleRadius значение InMaxSamplingRadius
80     Записывает в Sampler.SizeDistribution значение (UE::Geometry::FMeshSurfacePointSampling::ESizeDistribution)(int)(InSizeDistribution)
81     Записывает в Sampler.SizeDistributionPower значение FMath::Clamp(InSizeDistributionPower, 1.f, 10.f)
84   Вызывает Sampler.ComputePoissonSampling(InMesh)
86   Объявляет — int32 NumSamples = Sampler.Samples.Num();
87   Вызывает OutSamples.SetNumUninitialized(NumSamples)
88   Вызывает OutSampleRadii.SetNumUninitialized(NumSamples)
89   Вызывает OutTriangleIDs.SetNumUninitialized(NumSamples)
90   Вызывает OutBarycentricCoords.SetNumUninitialized(NumSamples)
92   Цикл — for (int32 Idx = 0; Idx < NumSamples; ++Idx)
94     Объявляет — const UE::Geometry::FFrame3d& Frame = Sampler.Samples[Idx];
95     Записывает в OutSamples[Idx] значение Frame.ToFTransform()
96     Записывает в OutSampleRadii[Idx] значение Sampler.Radii[Idx]
97     Записывает в OutTriangleIDs[Idx] значение Sampler.TriangleIDs[Idx]
98     Записывает в OutBarycentricCoords[Idx] значение Sampler.BarycentricCoords[Idx]
```

<a id="sym-244947"></a>

## FFractureEngineSampling::ComputeVertexWeightedPointSampling

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSampling.cpp, строка 103 · function

```
void FFractureEngineSampling::ComputeVertexWeightedPointSampling(const UE::Geometry::FDynamicMesh3 & InMesh,const TArray<float> & InVertexWeights,const float InSamplingRadius,const int32 InMaxNumSamples,const float InSubSampleDensity,const int32 InRandomSeed,const float InMaxSamplingRadius,const ENonUniformSamplingDistributionMode InSizeDistribution,const float InSizeDistributionPower,const ENonUniformSamplingWeightMode InWeightMode,const bool InInvertWeights,TArray<FTransform> & OutSamples,TArray<float> & OutSampleRadii,TArray<int32> & OutTriangleIDs,TArray<FVector> & OutBarycentricCoords)
```

AST · строки 103–169

```
119 Если (InMesh.VertexCount())
121   Объявляет — UE::Geometry::FMeshSurfacePointSampling Sampler;
122   Записывает в Sampler.SampleRadius значение InSamplingRadius
123   Записывает в Sampler.MaxSamples значение InMaxNumSamples
124   Записывает в Sampler.RandomSeed значение InRandomSeed
125   Записывает в Sampler.SubSampleDensity значение InSubSampleDensity
126   Записывает в Sampler.bComputeBarycentrics значение true
128   Объявляет — bool bIsNonUniform = false;
130   Если (InMaxSamplingRadius > InSamplingRadius)
132     Записывает в bIsNonUniform значение true
134     Записывает в Sampler.MaxSampleRadius значение InMaxSamplingRadius
135     Записывает в Sampler.SizeDistribution значение (UE::Geometry::FMeshSurfacePointSampling::ESizeDistribution)(int)(InSizeDistribution)
136     Записывает в Sampler.SizeDistributionPower значение FMath::Clamp(InSizeDistributionPower, 1.f, 10.f)
139   Объявляет — const int32 NumVertices = InMesh.VertexCount();
141   Если (bIsNonUniform && InVertexWeights.Num() == NumVertices)
143     Объявляет — TArray<double> WeightArr;
143     Вызывает WeightArr.SetNumUninitialized(NumVertices)
144     Цикл — for (int32 Idx = 0; Idx < NumVertices; ++Idx)
144       Записывает в WeightArr[Idx] значение (double)InVertexWeights[Idx]
146     Записывает в Sampler.VertexWeights значение WeightArr
147     Записывает в Sampler.bUseVertexWeights значение true
148     Записывает в Sampler.InterpretWeightMode значение (UE::Geometry::FMeshSurfacePointSampling::EInterpretWeightMode)(int)(InWeightMode)
149     Записывает в Sampler.bInvertWeights значение InInvertWeights
152   Вызывает Sampler.ComputePoissonSampling(InMesh)
154   Объявляет — int32 NumSamples = Sampler.Samples.Num();
155   Вызывает OutSamples.SetNumUninitialized(NumSamples)
156   Вызывает OutSampleRadii.SetNumUninitialized(NumSamples)
157   Вызывает OutTriangleIDs.SetNumUninitialized(NumSamples)
158   Вызывает OutBarycentricCoords.SetNumUninitialized(NumSamples)
160   Цикл — for (int32 Idx = 0; Idx < NumSamples; ++Idx)
162     Объявляет — const UE::Geometry::FFrame3d& Frame = Sampler.Samples[Idx];
163     Записывает в OutSamples[Idx] значение Frame.ToFTransform()
164     Записывает в OutSampleRadii[Idx] значение Sampler.Radii[Idx]
165     Записывает в OutTriangleIDs[Idx] значение Sampler.TriangleIDs[Idx]
166     Записывает в OutBarycentricCoords[Idx] значение Sampler.BarycentricCoords[Idx]
```

<a id="sym-244948"></a>

## ConvertSelectionSetToSelectionArr

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 10 · function

```
void ConvertSelectionSetToSelectionArr(const TSet<int32> & SelectionSet,TArray<int32> & SelectionArr)
```

AST · строки 10–18

```
12 Вызывает SelectionArr.Empty(SelectionSet.Num())
14 Перебор — for (auto& BoneIdx : SelectionSet)
16   Вызывает SelectionArr.Add(BoneIdx)
```

<a id="sym-244949"></a>

## FFractureEngineSelection::IsBoneSelectionValid

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 21 · function

```
bool FFractureEngineSelection::IsBoneSelectionValid(const FManagedArrayCollection & Collection,const TArray<int32> & SelectedBones)
```

Возвращает результат IsSelectionValid с аргументами Collection, SelectedBones, FGeometryCollection::TransformGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает IsSelectionValid(Collection, SelectedBones, FGeometryCollection::TransformGroup)
```

<a id="sym-244950"></a>

## FFractureEngineSelection::IsSelectionValid

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 26 · function

```
bool FFractureEngineSelection::IsSelectionValid(const FManagedArrayCollection & Collection,const TArray<int32> & SelectedItems,const FName ItemGroup)
```

AST · строки 26–37

```
28 Объявляет — int32 NumItems = Collection.NumElements(ItemGroup);
29 Перебор — for (int32 Idx : SelectedItems)
31   Если (Idx < 0 || Idx >= NumItems)
33     Возвращает false
36 Возвращает true
```

<a id="sym-244951"></a>

## FFractureEngineSelection::GetRootBones

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 39 · function

```
void FFractureEngineSelection::GetRootBones(const FManagedArrayCollection & Collection,TArray<int32> & RootBonesOut)
```

AST · строки 39–54

```
41 Если (Collection.HasGroup(FGeometryCollection::TransformGroup) && Collection.HasAttribute("Parent", FGeometryCollection::TransformGroup))
44   Объявляет — const TManagedArray<int32>& Parents = Collection.GetAttribute<int32>("Parent", FGeometryCollection::TransformGroup);
46   Цикл — for (int32 Idx = 0; Idx < Parents.Num(); ++Idx)
48     Если (Parents[Idx] == FGeometryCollection::Invalid)
50       Вызывает RootBonesOut.Add(Idx)
```

<a id="sym-244952"></a>

## FFractureEngineSelection::GetRootBones

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 56 · function

```
void FFractureEngineSelection::GetRootBones(const FManagedArrayCollection & Collection,FDataflowTransformSelection & TransformSelection)
```

AST · строки 56–71

```
58 Если (Collection.HasGroup(FGeometryCollection::TransformGroup) && Collection.HasAttribute("Parent", FGeometryCollection::TransformGroup))
61   Объявляет — const TManagedArray<int32>& Parents = Collection.GetAttribute<int32>("Parent", FGeometryCollection::TransformGroup);
63   Цикл — for (int32 Idx = 0; Idx < Parents.Num(); ++Idx)
65     Если (Parents[Idx] == FGeometryCollection::Invalid)
67       Вызывает TransformSelection.SetSelected(Idx)
```

<a id="sym-244953"></a>

## FFractureEngineSelection::SelectParent

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 73 · function

```
void FFractureEngineSelection::SelectParent(const FManagedArrayCollection & Collection,TArray<int32> & SelectedBones)
```

AST · строки 73–92

```
75 Если (Collection.HasGroup(FGeometryCollection::TransformGroup) && Collection.HasAttribute("Parent", FGeometryCollection::TransformGroup))
78   Объявляет — const TManagedArray<int32>& Parents = Collection.GetAttribute<int32>("Parent", FGeometryCollection::TransformGroup);
80   Объявляет — TSet<int32> NewSelection;
81   Перебор — for (int32 Bone : SelectedBones)
83     Объявляет — int32 ParentBone = Parents[Bone];
84     Если (ParentBone != FGeometryCollection::Invalid)
86       Вызывает NewSelection.Add(ParentBone)
90   Вызывает ConvertSelectionSetToSelectionArr(NewSelection, SelectedBones)
```

<a id="sym-244954"></a>

## FFractureEngineSelection::SelectParent

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 94 · function

```
void FFractureEngineSelection::SelectParent(const FManagedArrayCollection & Collection,FDataflowTransformSelection & TransformSelection)
```

AST · строки 94–102

```
96 Объявляет — TArray<int32> SelectionArr;
97 Вызывает TransformSelection.AsArray(SelectionArr)
99 Вызывает SelectParent(Collection, SelectionArr)
101 Вызывает TransformSelection.SetFromArray(SelectionArr)
```

<a id="sym-244955"></a>

## FFractureEngineSelection::SelectChildren

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 104 · function

```
void FFractureEngineSelection::SelectChildren(const FManagedArrayCollection & Collection,TArray<int32> & SelectedBones)
```

AST · строки 104–127

```
106 Если (Collection.HasGroup(FGeometryCollection::TransformGroup) && Collection.HasAttribute("Children", FGeometryCollection::TransformGroup))
109   Объявляет — const TManagedArray<TSet<int32>>& Children = Collection.GetAttribute<TSet<int32>>("Children", FGeometryCollection::TransformGroup);
111   Объявляет — TSet<int32> NewSelection;
112   Перебор — for (int32 Bone : SelectedBones)
114     Если (Children[Bone].IsEmpty())
116       Вызывает NewSelection.Add(Bone)
117       Переходит к следующей итерации — continue;
119     Перебор — for (int32 Child : Children[Bone])
121       Вызывает NewSelection.Add(Child)
125   Вызывает ConvertSelectionSetToSelectionArr(NewSelection, SelectedBones)
```

<a id="sym-244956"></a>

## FFractureEngineSelection::SelectChildren

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 129 · function

```
void FFractureEngineSelection::SelectChildren(const FManagedArrayCollection & Collection,FDataflowTransformSelection & TransformSelection)
```

AST · строки 129–137

```
131 Объявляет — TArray<int32> SelectionArr;
132 Вызывает TransformSelection.AsArray(SelectionArr)
134 Вызывает SelectChildren(Collection, SelectionArr)
136 Вызывает TransformSelection.SetFromArray(SelectionArr)
```

<a id="sym-244957"></a>

## FFractureEngineSelection::SelectSiblings

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 139 · function

```
void FFractureEngineSelection::SelectSiblings(const FManagedArrayCollection & Collection,TArray<int32> & SelectedBones)
```

AST · строки 139–163

```
141 Если (Collection.HasGroup(FGeometryCollection::TransformGroup) && Collection.HasAttribute("Parent", FGeometryCollection::TransformGroup) && Collection.HasAttribute("Children", FGeometryCollection::TransformGroup))
145   Объявляет — const TManagedArray<int32>& Parents = Collection.GetAttribute<int32>("Parent", FGeometryCollection::TransformGroup);
146   Объявляет — const TManagedArray<TSet<int32>>& Children = Collection.GetAttribute<TSet<int32>>("Children", FGeometryCollection::TransformGroup);
148   Объявляет — TSet<int32> NewSelection;
149   Перебор — for (int32 Bone : SelectedBones)
151     Объявляет — int32 ParentBone = Parents[Bone];
152     Если (ParentBone != FGeometryCollection::Invalid)
154       Перебор — for (int32 Child : Children[ParentBone])
156         Вызывает NewSelection.Add(Child)
161   Вызывает ConvertSelectionSetToSelectionArr(NewSelection, SelectedBones)
```

<a id="sym-244958"></a>

## FFractureEngineSelection::SelectSiblings

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 165 · function

```
void FFractureEngineSelection::SelectSiblings(const FManagedArrayCollection & Collection,FDataflowTransformSelection & TransformSelection)
```

AST · строки 165–173

```
167 Объявляет — TArray<int32> SelectionArr;
168 Вызывает TransformSelection.AsArray(SelectionArr)
170 Вызывает SelectSiblings(Collection, SelectionArr)
172 Вызывает TransformSelection.SetFromArray(SelectionArr)
```

<a id="sym-244959"></a>

## FFractureEngineSelection::SelectLevel

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 175 · function

```
void FFractureEngineSelection::SelectLevel(const FManagedArrayCollection & Collection,TArray<int32> & SelectedBones)
```

AST · строки 175–197

```
177 Если (Collection.HasGroup(FGeometryCollection::TransformGroup) && Collection.HasAttribute("Level", FGeometryCollection::TransformGroup))
180   Объявляет — const TManagedArray<int32>& Levels = Collection.GetAttribute<int32>("Levels", FGeometryCollection::TransformGroup);
182   Объявляет — TSet<int32> NewSelection;
183   Перебор — for (int32 Bone : SelectedBones)
185     Объявляет — int32 Level = Levels[Bone];
186     Цикл — for (int32 TransformIdx = 0; TransformIdx < Collection.NumElements(FTransformCollection::TransformGroup); ++TransformIdx)
188       Если (Levels[TransformIdx] == Level)
190         Вызывает NewSelection.Add(TransformIdx)
195   Вызывает ConvertSelectionSetToSelectionArr(NewSelection, SelectedBones)
```

<a id="sym-244960"></a>

## FFractureEngineSelection::SelectLevel

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 199 · function

```
void FFractureEngineSelection::SelectLevel(const FManagedArrayCollection & Collection,FDataflowTransformSelection & TransformSelection)
```

AST · строки 199–207

```
201 Объявляет — TArray<int32> SelectionArr;
202 Вызывает TransformSelection.AsArray(SelectionArr)
204 Вызывает SelectLevel(Collection, SelectionArr)
206 Вызывает TransformSelection.SetFromArray(SelectionArr)
```

<a id="sym-244961"></a>

## FFractureEngineSelection::SelectContact

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 209 · function

```
void FFractureEngineSelection::SelectContact(FGeometryCollection & GeometryCollection,TArray<int32> & SelectedBones)
```

AST · строки 209–241

```
211 Если (GeometryCollection.HasGroup(FGeometryCollection::TransformGroup) && GeometryCollection.HasAttribute("TransformIndex", FGeometryCollection::GeometryGroup) && GeometryCollection.HasAttribute("TransformToGeometryIndex", FGeometryCollection::TransformGroup) && GeometryCollection.HasGroup(FGeometryCollection::GeometryGroup) && GeometryCollection.HasAttribute("Proximity", FGeometryCollection::GeometryGroup))
217   Объявляет — FGeometryCollectionProximityUtility ProximityUtility(&GeometryCollection);
218   Вызывает ProximityUtility.RequireProximity()
220   Объявляет — const TManagedArray<int32>& TransformIndex = GeometryCollection.GetAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
221   Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = GeometryCollection.GetAttribute<int32>("TransformToGeometryIndex", FGeometryCollection::TransformGroup);
222   Объявляет — const TManagedArray<TSet<int32>>& Proximity = GeometryCollection.GetAttribute<TSet<int32>>("Proximity", FGeometryCollection::GeometryGroup);
224   Объявляет — TSet<int32> NewSelection;
225   Перебор — for (int32 Bone : SelectedBones)
227     Вызывает NewSelection.Add(Bone)
228     Объявляет — int32 GeometryIdx = TransformToGeometryIndex[Bone];
229     Если (GeometryIdx != INDEX_NONE)
231       Объявляет — const TSet<int32>& Neighbors = Proximity[GeometryIdx];
232       Перебор — for (int32 NeighborGeometryIndex : Neighbors)
234         Вызывает NewSelection.Add(TransformIndex[NeighborGeometryIndex])
239   Вызывает ConvertSelectionSetToSelectionArr(NewSelection, SelectedBones)
```

<a id="sym-244962"></a>

## FFractureEngineSelection::SelectContact

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 243 · function

```
void FFractureEngineSelection::SelectContact(FGeometryCollection & GeometryCollection,FDataflowTransformSelection & TransformSelection)
```

AST · строки 243–251

```
245 Объявляет — TArray<int32> SelectionArr;
246 Вызывает TransformSelection.AsArray(SelectionArr)
248 Вызывает SelectContact(GeometryCollection, SelectionArr)
250 Вызывает TransformSelection.SetFromArray(SelectionArr)
```

<a id="sym-244963"></a>

## FFractureEngineSelection::SelectLeaf

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 253 · function

```
void FFractureEngineSelection::SelectLeaf(const FGeometryCollection & GeometryCollection,TArray<int32> & SelectedBones)
```

AST · строки 253–274

```
255 Если (GeometryCollection.HasGroup(FGeometryCollection::TransformGroup) && GeometryCollection.HasAttribute("Level", FGeometryCollection::TransformGroup) && GeometryCollection.HasAttribute("SimulationType", FGeometryCollection::TransformGroup))
259   Вызывает SelectedBones.Empty()
261   Объявляет — int32 ViewLevel = -1;
263   Вызывает FGeometryCollectionClusteringUtility::GetBonesToLevel(&GeometryCollection, ViewLevel, SelectedBones, true, true)
265   Объявляет — const TManagedArray<int32>& SimType = GeometryCollection.GetAttribute<int32>("SimulationType", FGeometryCollection::TransformGroup);
266   Объявляет — const TManagedArray<int32>* Levels = GeometryCollection.FindAttributeTyped<int32>("Level", FGeometryCollection::TransformGroup);
268   Вызывает SelectedBones.SetNum(Algo::RemoveIf(SelectedBones, [&](int32 BoneIdx) { return SimType[BoneIdx] != FGeometryCollection::ESimulationTypes::FST_Rigid || (ViewLevel != -1 && Levels && (*Levels)[BoneIdx] != ViewLevel); }))
```

<a id="sym-244964"></a>

## FFractureEngineSelection::SelectLeaf::__anon396b04d20102

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 269 · function

```
FFractureEngineSelection::SelectLeaf::__anon396b04d20102(int32 BoneIdx)
```

Лямбда AST · строки 269–272

```
268 Захват лямбды — [&]
270 Возвращает SimType[BoneIdx] != FGeometryCollection::ESimulationTypes::FST_Rigid || (ViewLevel != -1 && Levels && (*Levels)[BoneIdx] != ViewLevel)
```

<a id="sym-244965"></a>

## FFractureEngineSelection::SelectLeaf

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 276 · function

```
void FFractureEngineSelection::SelectLeaf(const FGeometryCollection & GeometryCollection,FDataflowTransformSelection & TransformSelection)
```

AST · строки 276–283

```
278 Объявляет — TArray<int32> SelectionArr;
280 Вызывает SelectLeaf(GeometryCollection, SelectionArr)
282 Вызывает TransformSelection.SetFromArray(SelectionArr)
```

<a id="sym-244966"></a>

## FFractureEngineSelection::SelectCluster

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 285 · function

```
void FFractureEngineSelection::SelectCluster(const FGeometryCollection & GeometryCollection,TArray<int32> & SelectedBones)
```

AST · строки 285–306

```
287 Если (GeometryCollection.HasGroup(FGeometryCollection::TransformGroup) && GeometryCollection.HasAttribute("Level", FGeometryCollection::TransformGroup) && GeometryCollection.HasAttribute("SimulationType", FGeometryCollection::TransformGroup))
291   Вызывает SelectedBones.Empty()
293   Объявляет — int32 ViewLevel = -1;
295   Вызывает FGeometryCollectionClusteringUtility::GetBonesToLevel(&GeometryCollection, ViewLevel, SelectedBones, true, true)
297   Объявляет — const TManagedArray<int32>& SimType = GeometryCollection.GetAttribute<int32>("SimulationType", FGeometryCollection::TransformGroup);
298   Объявляет — const TManagedArray<int32>* Levels = GeometryCollection.FindAttributeTyped<int32>("Level", FGeometryCollection::TransformGroup);
300   Вызывает SelectedBones.SetNum(Algo::RemoveIf(SelectedBones, [&](int32 BoneIdx) { return SimType[BoneIdx] != FGeometryCollection::ESimulationTypes::FST_Rigid || (ViewLevel != -1 && Levels && (*Levels)[BoneIdx] != ViewLevel); }))
```

<a id="sym-244967"></a>

## FFractureEngineSelection::SelectCluster::__anon396b04d20202

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 301 · function

```
FFractureEngineSelection::SelectCluster::__anon396b04d20202(int32 BoneIdx)
```

Лямбда AST · строки 301–304

```
300 Захват лямбды — [&]
302 Возвращает SimType[BoneIdx] != FGeometryCollection::ESimulationTypes::FST_Rigid || (ViewLevel != -1 && Levels && (*Levels)[BoneIdx] != ViewLevel)
```

<a id="sym-244968"></a>

## FFractureEngineSelection::SelectCluster

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 308 · function

```
void FFractureEngineSelection::SelectCluster(const FGeometryCollection & GeometryCollection,FDataflowTransformSelection & TransformSelection)
```

AST · строки 308–315

```
310 Объявляет — TArray<int32> SelectionArr;
312 Вызывает SelectCluster(GeometryCollection, SelectionArr)
314 Вызывает TransformSelection.SetFromArray(SelectionArr)
```

<a id="sym-244969"></a>

## RandomShuffleArray

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 317 · function

```
void RandomShuffleArray(TArray<int32> & InArray,const bool Deterministic,const float RandomSeed)
```

AST · строки 317–348

```
319 Объявляет — FRandomStream Stream(RandomSeed);
321 Объявляет — int32 LastIndex = InArray.Num() - 1;
323 Объявляет — static const int32 NumIterationsMin = 10;
324 Объявляет — static const int32 NumIterationsMax = 50;
326 Объявляет — int32 NumIterations = Deterministic ? Stream.RandRange(NumIterationsMin, NumIterationsMax) : FMath::RandRange(NumIterationsMin, NumIterationsMax);
328 Цикл — for (int32 IterIdx = 0; IterIdx < NumIterations; ++IterIdx)
330   Цикл — for (int32 Idx = 0; Idx <= LastIndex; ++Idx)
332     Объявляет — int32 Index;
333     Если (Deterministic)
335       Записывает в Index значение Stream.RandRange(Idx, LastIndex)
337     Иначе
339       Записывает в Index значение FMath::RandRange(Idx, LastIndex)
342     Если (Idx != Index)
344       Вызывает InArray.Swap(Idx, Index)
```

<a id="sym-244970"></a>

## FFractureEngineSelection::SelectByPercentage

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 350 · function

```
void FFractureEngineSelection::SelectByPercentage(TArray<int32> & SelectedBones,const int32 Percentage,const bool Deterministic,const float RandomSeed)
```

AST · строки 350–356

```
352 Вызывает RandomShuffleArray(SelectedBones, Deterministic, RandomSeed)
354 Объявляет — int32 NewNumElements = FMath::RoundToInt32(SelectedBones.Num() * Percentage * 0.01f);
355 Вызывает SelectedBones.SetNum(NewNumElements)
```

<a id="sym-244971"></a>

## FFractureEngineSelection::SelectByPercentage

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 358 · function

```
void FFractureEngineSelection::SelectByPercentage(FDataflowTransformSelection & TransformSelection,const int32 Percentage,const bool Deterministic,const float RandomSeed)
```

AST · строки 358–366

```
360 Объявляет — TArray<int32> SelectionArr;
361 Вызывает TransformSelection.AsArray(SelectionArr)
363 Вызывает SelectByPercentage(SelectionArr, Percentage, Deterministic, RandomSeed)
365 Вызывает TransformSelection.SetFromArray(SelectionArr)
```

<a id="sym-244972"></a>

## FFractureEngineSelection::SelectBySize

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 369 · function

```
void FFractureEngineSelection::SelectBySize(FGeometryCollection & GeometryCollection,TArray<int32> & SelectedBones,const float SizeMin,const float SizeMax)
```

AST · строки 369–388

```
371 Если (GeometryCollection.HasGroup(FGeometryCollection::TransformGroup) && GeometryCollection.HasAttribute("Size", FGeometryCollection::TransformGroup))
374   Вызывает SelectedBones.Empty()
376   Вызывает FGeometryCollectionConvexUtility::SetVolumeAttributes(&GeometryCollection)
378   Объявляет — const TManagedArray<float>& Sizes = GeometryCollection.GetAttribute<float>("Size", FTransformCollection::TransformGroup);
380   Цикл — for (int32 BoneIdx = 0; BoneIdx < Sizes.Num(); ++BoneIdx)
382     Если (Sizes[BoneIdx] >= SizeMin && Sizes[BoneIdx] <= SizeMax)
384       Вызывает SelectedBones.Add(BoneIdx)
```

<a id="sym-244973"></a>

## FFractureEngineSelection::SelectBySize

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 390 · function

```
void FFractureEngineSelection::SelectBySize(FGeometryCollection & GeometryCollection,FDataflowTransformSelection & TransformSelection,const float SizeMin,const float SizeMax)
```

AST · строки 390–397

```
392 Объявляет — TArray<int32> SelectionArr;
394 Вызывает SelectBySize(GeometryCollection, SelectionArr, SizeMin, SizeMax)
396 Вызывает TransformSelection.SetFromArray(SelectionArr)
```

<a id="sym-244974"></a>

## FFractureEngineSelection::SelectByVolume

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 399 · function

```
void FFractureEngineSelection::SelectByVolume(FGeometryCollection & GeometryCollection,TArray<int32> & SelectedBones,const float VolumeMin,const float VolumeMax)
```

AST · строки 399–418

```
401 Если (GeometryCollection.HasGroup(FGeometryCollection::TransformGroup) && GeometryCollection.HasAttribute("Volume", FGeometryCollection::TransformGroup))
404   Вызывает SelectedBones.Empty()
406   Вызывает FGeometryCollectionConvexUtility::SetVolumeAttributes(&GeometryCollection)
408   Объявляет — const TManagedArray<float>& Volumes = GeometryCollection.GetAttribute<float>("Volume", FTransformCollection::TransformGroup);
410   Цикл — for (int32 BoneIdx = 0; BoneIdx < Volumes.Num(); ++BoneIdx)
412     Если (Volumes[BoneIdx] >= VolumeMin && Volumes[BoneIdx] <= VolumeMax)
414       Вызывает SelectedBones.Add(BoneIdx)
```

<a id="sym-244975"></a>

## FFractureEngineSelection::SelectByVolume

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineSelection.cpp, строка 420 · function

```
void FFractureEngineSelection::SelectByVolume(FGeometryCollection & GeometryCollection,FDataflowTransformSelection & TransformSelection,const float VolumeMin,const float VolumeMax)
```

AST · строки 420–427

```
422 Объявляет — TArray<int32> SelectionArr;
424 Вызывает SelectByVolume(GeometryCollection, SelectionArr, VolumeMin, VolumeMax)
426 Вызывает TransformSelection.SetFromArray(SelectionArr)
```

<a id="sym-244976"></a>

## FFractureEngineUtility::ConvertBoxToVertexAndTriangleData

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 19 · function

```
void FFractureEngineUtility::ConvertBoxToVertexAndTriangleData(const FBox & InBox,TArray<FVector3f> & OutVertices,TArray<FIntVector> & OutTriangles)
```

AST · строки 19–47

```
21 Объявляет — const int32 NumVertices = 8;
22 Объявляет — const int32 NumTriangles = 12;
24 Вызывает OutVertices.AddUninitialized(NumVertices)
25 Вызывает OutTriangles.AddUninitialized(NumTriangles)
27 Объявляет — FVector Min = InBox.Min;
28 Объявляет — FVector Max = InBox.Max;
31 Записывает в OutVertices[0] значение FVector3f(Min)
32 Записывает в OutVertices[1] значение FVector3f(Max.X, Min.Y, Min.Z)
33 Записывает в OutVertices[2] значение FVector3f(Max.X, Max.Y, Min.Z)
34 Записывает в OutVertices[3] значение FVector3f(Min.X, Max.Y, Min.Z)
35 Записывает в OutVertices[4] значение FVector3f(Min.X, Min.Y, Max.Z)
36 Записывает в OutVertices[5] значение FVector3f(Max.X, Min.Y, Max.Z)
37 Записывает в OutVertices[6] значение FVector3f(Max)
38 Записывает в OutVertices[7] значение FVector3f(Min.X, Max.Y, Max.Z)
41 Записывает в OutTriangles[0] значение FIntVector(0, 1, 3)
41 Записывает в OutTriangles[1] значение FIntVector(1, 2, 3)
42 Записывает в OutTriangles[2] значение FIntVector(0, 4, 1)
42 Записывает в OutTriangles[3] значение FIntVector(4, 5, 1)
43 Записывает в OutTriangles[4] значение FIntVector(5, 2, 1)
43 Записывает в OutTriangles[5] значение FIntVector(5, 6, 2)
44 Записывает в OutTriangles[6] значение FIntVector(3, 2, 6)
44 Записывает в OutTriangles[7] значение FIntVector(7, 3, 6)
45 Записывает в OutTriangles[8] значение FIntVector(0, 3, 7)
45 Записывает в OutTriangles[9] значение FIntVector(4, 0, 7)
46 Записывает в OutTriangles[10] значение FIntVector(5, 4, 7)
46 Записывает в OutTriangles[11] значение FIntVector(5, 7, 6)
```

<a id="sym-244977"></a>

## FFractureEngineUtility::ConstructMesh

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 50 · function

```
void FFractureEngineUtility::ConstructMesh(UE::Geometry::FDynamicMesh3 & OutMesh,const TArray<FVector3f> & InVertices,const TArray<FIntVector> & InTriangles)
```

AST · строки 50–62

```
52 Цикл — for (int32 VertexIdx = 0; VertexIdx < InVertices.Num(); ++VertexIdx)
54   Вызывает OutMesh.AppendVertex(FVector(InVertices[VertexIdx]))
57 Объявляет — int GroupID = 0;
58 Цикл — for (int32 TriangleIdx = 0; TriangleIdx < InTriangles.Num(); ++TriangleIdx)
60   Вызывает OutMesh.AppendTriangle(InTriangles[TriangleIdx].X, InTriangles[TriangleIdx].Y, InTriangles[TriangleIdx].Z, GroupID)
```

<a id="sym-244978"></a>

## FFractureEngineUtility::DeconstructMesh

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 65 · function

```
void FFractureEngineUtility::DeconstructMesh(const UE::Geometry::FDynamicMesh3 & InMesh,TArray<FVector3f> & OutVertices,TArray<FIntVector> & OutTriangles)
```

AST · строки 65–91

```
67 Объявляет — const int32 NumVertices = InMesh.VertexCount();
68 Объявляет — const int32 NumTriangles = InMesh.TriangleCount();
70 Если (NumVertices > 0 && NumTriangles > 0)
73   Вызывает OutTriangles.Reserve(InMesh.TriangleCount())
76   Перебор — for (UE::Geometry::FIndex3i Tri : InMesh.TrianglesItr())
78     Вызывает OutTriangles.Add(FIntVector(Tri.A, Tri.B, Tri.C))
83   Вызывает OutVertices.AddZeroed(InMesh.MaxVertexID())
86   Перебор — for (int32 VertexID : InMesh.VertexIndicesItr())
88     Записывает в OutVertices[VertexID] значение (FVector3f)InMesh.GetVertex(VertexID)
```

<a id="sym-244979"></a>

## GetTotalVolume

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 98 · function

```
double GetTotalVolume(const FGeometryCollection & Collection,const TArray<double> & Volumes)
```

AST · строки 98–114

```
100 Объявляет — double Sum = 0.0;
101 Если (Volumes.Num() != Collection.Transform.Num())
103   Возвращает 0.0f
105 Цикл — for (int32 BoneIdx = 0, NumBones = Collection.Transform.Num(); BoneIdx < NumBones; ++BoneIdx)
107   Если (Collection.SimulationType[BoneIdx] == FGeometryCollection::ESimulationTypes::FST_Rigid)
109     Обновляет Sum операцией += с Volumes[BoneIdx]
113 Возвращает Sum
```

<a id="sym-244980"></a>

## GetMinVolume

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 116 · function

```
double GetMinVolume(double TotalVolume,const EFixTinyGeoGeometrySelectionMethod InSelectionMethod,const float InMinVolumeCubeRoot,const float InRelativeVolume)
```

AST · строки 116–134

```
121 Объявляет — double MinVolume = 0.0;
122 Если (InSelectionMethod == EFixTinyGeoGeometrySelectionMethod::VolumeCubeRoot)
124   Записывает в MinVolume значение InMinVolumeCubeRoot * UE::Dataflow::Private::VolDimScale
125   Записывает в MinVolume значение MinVolume * MinVolume * MinVolume
127 Иначе
129   Записывает в MinVolume значение FMath::Pow(TotalVolume, 1.0 / 3.0) * InRelativeVolume
130   Записывает в MinVolume значение MinVolume * MinVolume * MinVolume
133 Возвращает MinVolume
```

<a id="sym-244981"></a>

## CollectTargetBones

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 136 · function

```
bool CollectTargetBones(FGeometryCollection & Collection,const TArray<int32> & Selection,TArray<int32> & OutSmallIndices,TArray<double> & OutVolumes,double & OutMinVolume,const EFixTinyGeoMergeType InMergeType,const bool InOnFractureLevel,const EFixTinyGeoGeometrySelectionMethod InSelectionMethod,const float InMinVolumeCubeRoot,const float InRelativeVolume,const EFixTinyGeoUseBoneSelection InUseBoneSelection,const bool InOnlyClusters)
```

AST · строки 136–225

```
149 Объявляет — const bool bClusterMode = InMergeType == EFixTinyGeoMergeType::MergeClusters;
150 Объявляет — const bool bRestrictToLevel = bClusterMode && InOnFractureLevel;
151 Объявляет — int32 InFractureLevel = -1;
153 Вызывает FindBoneVolumes( Collection, TArrayView<int32>(), /*Empty array => use all transforms*/ OutVolumes, UE::Dataflow::Private::VolDimScale, bClusterMode )
161 Объявляет — double TotalVolume = GetTotalVolume(Collection, OutVolumes);
162 Записывает в OutMinVolume значение GetMinVolume(TotalVolume, InSelectionMethod, InMinVolumeCubeRoot, InRelativeVolume)
164 Объявляет — TArray<int32> FilteredSelection;
166 Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade SelectionFacade(Collection);
168 Если (InUseBoneSelection == EFixTinyGeoUseBoneSelection::OnlyMergeSelected)
170   Если (!bClusterMode)
172     Записывает в OutSmallIndices значение Selection
173     Вызывает SelectionFacade.ConvertSelectionToRigidNodes(OutSmallIndices)
175   Иначе
177     Записывает в OutSmallIndices значение Selection
179   Возвращает !OutSmallIndices.IsEmpty()
182 Вызывает FindSmallBones( Collection, TArrayView<int32>(), OutVolumes, OutMinVolume, OutSmallIndices, bClusterMode )
192 Объявляет — const int32 TargetLevel = InFractureLevel;
193 Объявляет — const TManagedArray<int32>* LevelAttrib = Collection.FindAttribute<int32>("Level", FGeometryCollection::TransformGroup);
194 Объявляет — bool bFilterByLevel = bRestrictToLevel && TargetLevel > -1 && LevelAttrib;
195 Если (bFilterByLevel)
197   Вызывает OutSmallIndices.SetNum(Algo::RemoveIf(OutSmallIndices, [&](int32 BoneIdx) { return (*LevelAttrib)[BoneIdx] != TargetLevel; }))
203 Если (bClusterMode && (!bFilterByLevel || InOnlyClusters))
205   Вызывает OutSmallIndices.SetNum(Algo::RemoveIf(OutSmallIndices, [&](int32 BoneIdx) { return Collection.SimulationType[BoneIdx] != FGeometryCollection::ESimulationTypes::FST_Clustered; }))
211 Если (InUseBoneSelection == EFixTinyGeoUseBoneSelection::AlsoMergeSelected)
213   Объявляет — TArray<int32> ProcessedSelection = Selection;
214   Если (!bClusterMode)
216     Вызывает SelectionFacade.ConvertSelectionToRigidNodes(ProcessedSelection)
218   Перебор — for (int32 Bone : ProcessedSelection)
220     Вызывает OutSmallIndices.AddUnique(Bone)
224 Возвращает !OutSmallIndices.IsEmpty()
```

<a id="sym-244982"></a>

## CollectTargetBones::__anon287b65c00102

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 198 · function

```
CollectTargetBones::__anon287b65c00102(int32 BoneIdx)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — [&]
199 Возвращает (*LevelAttrib)[BoneIdx] != TargetLevel
```

<a id="sym-244983"></a>

## CollectTargetBones::__anon287b65c00202

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 206 · function

```
CollectTargetBones::__anon287b65c00202(int32 BoneIdx)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [&]
207 Возвращает Collection.SimulationType[BoneIdx] != FGeometryCollection::ESimulationTypes::FST_Clustered
```

<a id="sym-244984"></a>

## FFractureEngineUtility::FixTinyGeo

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 227 · function

```
void FFractureEngineUtility::FixTinyGeo(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const EFixTinyGeoMergeType InMergeType,const bool InOnFractureLevel,const EFixTinyGeoGeometrySelectionMethod InSelectionMethod,const float InMinVolumeCubeRoot,const float InRelativeVolume,const EFixTinyGeoUseBoneSelection InUseBoneSelection,const bool InOnlyClusters,const EFixTinyGeoNeighborSelectionMethod InNeighborSelection,const bool InOnlyToConnected,const bool InOnlySameParent,const bool bUseCollectionProximity)
```

AST · строки 227–306

```
241 Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InOutCollection.NewCopy<FGeometryCollection>()))
243   Объявляет — const TArray<int32> TransformSelectionArr = InTransformSelection.AsArrayValidated(*GeomCollection);
245   Объявляет — TArray<int32> SmallIndices;
246   Объявляет — TArray<double> Volumes;
247   Объявляет — double MinVolume;
248   Если (CollectTargetBones(*GeomCollection, TransformSelectionArr, SmallIndices, Volumes, MinVolume, InMergeType, InOnFractureLevel, InSelectionMethod, InMinVolumeCubeRoot, InRelativeVolume, InUseBoneSelection, InOnlyClusters))
262     Объявляет — UE::PlanarCut::ENeighborSelectionMethod SelectionMethod = UE::PlanarCut::ENeighborSelectionMethod::LargestNeighbor;
263     Если (InNeighborSelection == EFixTinyGeoNeighborSelectionMethod::NearestCenter)
265       Записывает в SelectionMethod значение UE::PlanarCut::ENeighborSelectionMethod::NearestCenter
267     Иначе
267       Если (InNeighborSelection == EFixTinyGeoNeighborSelectionMethod::LargestContactArea)
269         Записывает в SelectionMethod значение UE::PlanarCut::ENeighborSelectionMethod::LargestContactArea
273     Если (bUseCollectionProximity)
275       Объявляет — FGeometryCollectionProximityUtility ProximityUtility(GeomCollection.Get());
276       Вызывает ProximityUtility.UpdateProximity()
279     Если (InMergeType == EFixTinyGeoMergeType::MergeGeometry)
281       Вызывает MergeBones(*GeomCollection, TArrayView<const int32>(), // empty view == consider all bones Volumes, MinVolume, SmallIndices, false, /*bUnionJoinedPieces*/ // Note: Union-ing the pieces is nicer in theory, but can leave cracks and non-manifold garbage SelectionMethod, bUseCollectionProximity, InOnlySameParent)
291     Иначе
293       Вызывает MergeClusters(*GeomCollection, Volumes, MinVolume, SmallIndices, SelectionMethod, InOnlyToConnected, InOnlySameParent, bUseCollectionProximity)
303     Записывает в InOutCollection значение (const FManagedArrayCollection&)(*GeomCollection)
```

<a id="sym-244985"></a>

## FFractureEngineUtility::RecomputeNormalsInGeometryCollection

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 308 · function

```
void FFractureEngineUtility::RecomputeNormalsInGeometryCollection(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const bool InOnlyTangents,const bool InRecomputeSharpEdges,const float InSharpEdgeAngleThreshold,const bool InOnlyInternalSurfaces)
```

AST · строки 308–323

```
315 Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InOutCollection.NewCopy<FGeometryCollection>()))
317   Объявляет — TArray<int32> TransformSelectionArr = InTransformSelection.AsArrayValidated(*GeomCollection);
319   Вызывает RecomputeNormalsAndTangents(InOnlyTangents, InRecomputeSharpEdges, InSharpEdgeAngleThreshold, *GeomCollection, TransformSelectionArr, InOnlyInternalSurfaces)
321   Записывает в InOutCollection значение (const FManagedArrayCollection&)(*GeomCollection)
```

<a id="sym-244986"></a>

## FFractureEngineUtility::ResampleGeometryCollection

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 325 · function

```
int32 FFractureEngineUtility::ResampleGeometryCollection(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const float InCollisionSampleSpacing)
```

AST · строки 325–339

```
329 Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InOutCollection.NewCopy<FGeometryCollection>()))
331   Объявляет — TArray<int32> TransformSelectionArr = InTransformSelection.AsArrayValidated(*GeomCollection);
333   Вызывает AddCollisionSampleVertices(InCollisionSampleSpacing, *GeomCollection, TransformSelectionArr)
335   Записывает в InOutCollection значение (const FManagedArrayCollection&)(*GeomCollection)
338 Возвращает INDEX_NONE
```

<a id="sym-244987"></a>

## AddSingleRootNodeIfRequired

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 341 · function

```
void AddSingleRootNodeIfRequired(TUniquePtr<FGeometryCollection> & InOutCollection)
```

AST · строки 341–350

```
343 Если (InOutCollection)
345   Если (FGeometryCollectionClusteringUtility::ContainsMultipleRootBones(InOutCollection.Get()))
347     Вызывает FGeometryCollectionClusteringUtility::ClusterAllBonesUnderNewRoot(InOutCollection.Get())
```

<a id="sym-244988"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 352 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFractureEngineUtility,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-244989"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 353 · prototype

```
DEFINE_LOG_CATEGORY(LogFractureEngineUtility)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-244990"></a>

## FFractureEngineUtility::ValidateGeometryCollection

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 355 · function

```
void FFractureEngineUtility::ValidateGeometryCollection(FManagedArrayCollection & InOutCollection,const bool InRemoveUnreferencedGeometry,const bool InRemoveClustersOfOne,const bool InRemoveDanglingClusters)
```

AST · строки 355–434

```
360 Если (TUniquePtr<FGeometryCollection> GeometryCollection = TUniquePtr<FGeometryCollection>(InOutCollection.NewCopy<FGeometryCollection>()))
362   Объявляет — bool bDirty = false;
364   Объявляет — TManagedArray<int32>& TransformToGeometry = GeometryCollection->TransformToGeometryIndex;
365   Объявляет — constexpr bool bClustersCanHaveGeometry = true;
366   Если (!bClustersCanHaveGeometry)
369     Объявляет — const int32 ElementCount = TransformToGeometry.Num();
370     Цикл — for (int32 Idx = 0; Idx < ElementCount; ++Idx)
372       Если (GeometryCollection->IsClustered(Idx) && TransformToGeometry[Idx] != INDEX_NONE)
374         Записывает в TransformToGeometry[Idx] значение INDEX_NONE
375         Вызывает UE_LOGF(LogFractureEngineUtility, Verbose, "Removed geometry index from cluster %d.", Idx)
376         Записывает в bDirty значение true
382   Если (InRemoveUnreferencedGeometry)
384     Объявляет — TManagedArray<int32>& TransformIndex = GeometryCollection->TransformIndex;
385     Объявляет — const int32 GeometryCount = TransformIndex.Num();
387     Объявляет — TArray<int32> RemoveGeometry;
388     Вызывает RemoveGeometry.Reserve(GeometryCount)
390     Цикл — for (int32 Idx = 0; Idx < GeometryCount; ++Idx)
392       Если ((TransformIndex[Idx] == INDEX_NONE) || (TransformToGeometry[TransformIndex[Idx]] != Idx))
394         Вызывает RemoveGeometry.Add(Idx)
395         Вызывает UE_LOGF(LogFractureEngineUtility, Verbose, "Removed dangling geometry at index %d.", Idx)
396         Записывает в bDirty значение true
400     Если (RemoveGeometry.Num() > 0)
402       Объявляет — FManagedArrayCollection::FProcessingParameters Params;
403       Записывает в Params.bDoValidation значение false
404       Вызывает GeometryCollection->RemoveElements(FGeometryCollection::GeometryGroup, RemoveGeometry)
408   Если (InRemoveClustersOfOne)
410     Если (FGeometryCollectionClusteringUtility::RemoveClustersOfOnlyOneChild(GeometryCollection.Get()))
412       Вызывает UE_LOGF(LogFractureEngineUtility, Verbose, "Removed one or more clusters of only one child.")
413       Записывает в bDirty значение true
417   Если (InRemoveDanglingClusters)
419     Если (FGeometryCollectionClusteringUtility::RemoveDanglingClusters(GeometryCollection.Get()))
421       Вызывает UE_LOGF(LogFractureEngineUtility, Verbose, "Removed one or more dangling clusters.")
422       Записывает в bDirty значение true
426   Если (bDirty)
428     Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(*GeometryCollection, -1)
429     Вызывает AddSingleRootNodeIfRequired(GeometryCollection)
432   Записывает в InOutCollection значение (const FManagedArrayCollection&)(*GeometryCollection)
```

<a id="sym-244991"></a>

## FFractureEngineUtility::SplitIslands

Plugins/Experimental/Fracture/Source/FractureEngine/Private/FractureEngineUtility.cpp, строка 436 · function

```
void FFractureEngineUtility::SplitIslands(FManagedArrayCollection & InOutCollection,FDataflowTransformSelection InTransformSelection,const float InCloseVertexDistance,const float InVertexToSurfaceBridgeDistance)
```

AST · строки 436–458

```
441 Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InOutCollection.NewCopy<FGeometryCollection>()))
443   Объявляет — TArray<int32> SelectionArray = InTransformSelection.AsArray();
444   Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade SelectionFacade(*GeomCollection);
445   Вызывает SelectionFacade.ConvertSelectionToRigidNodes(SelectionArray)
447   Объявляет — FIslandSplitSettings Settings(true, (double)InCloseVertexDistance, (double)InVertexToSurfaceBridgeDistance);
449   Вызывает ::SplitIslands( *GeomCollection, SelectionArray, 0.0, nullptr, Settings)
456   Записывает в InOutCollection значение (const FManagedArrayCollection&)(*GeomCollection)
```

<a id="sym-244992"></a>

## FVoronoiPartitioner::FVoronoiPartitioner

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 16 · prototype

```
UE_API FVoronoiPartitioner::FVoronoiPartitioner(const FGeometryCollection * GeometryCollection,int32 ClusterIndex)
```

[Разбор связанной реализации](symbols-0245.md#sym-244837)

<a id="sym-244993"></a>

## FVoronoiPartitioner::KMeansPartition

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 24 · prototype

```
UE_API void FVoronoiPartitioner::KMeansPartition(int32 InPartitionCount,int32 MaxIterations=500,TArrayView<const FVector> InitialCenters=TArrayView<const FVector> ())
```

[Разбор связанной реализации](symbols-0245.md#sym-244838)

Комментарий исходника

```
Cluster bodies into k partitions using K-Means. Connectivity is ignored: only spatial proximity is considered. 
@param InPartitionCount	Number of partitions to target, if InitialCenters is not provided
@param MaxIterations		Maximum iterations of refinement of partitions. In many cases, K-Means will converge and stop early if MaxIterations is large.
@param InitialCenters	If non-empty, these positions will be used to initialize the partition locations. The target partition count will then be the length of this array.
```

<a id="sym-244994"></a>

## FVoronoiPartitioner::SplitDisconnectedPartitions

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 27 · prototype

```
UE_API void FVoronoiPartitioner::SplitDisconnectedPartitions(FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244841)

Комментарий исходника

```
Split any partition islands into their own partition. This will possbily increase number of partitions to exceed desired count.
```

<a id="sym-244995"></a>

## FVoronoiPartitioner::MergeSingleElementPartitions

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 30 · prototype

```
UE_API void FVoronoiPartitioner::MergeSingleElementPartitions(FGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-0245.md#sym-244839)

Комментарий исходника

```
Merge any partitions w/ only 1 body into a connected, neighboring partition (if any).  This can decrease the number of partitions below the desired count.
```

<a id="sym-244996"></a>

## FVoronoiPartitioner::MergeSmallPartitions

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 33 · prototype

```
UE_API void FVoronoiPartitioner::MergeSmallPartitions(FGeometryCollection * GeometryCollection,float PartitionSizeThreshold)
```

[Разбор связанной реализации](symbols-0245.md#sym-244840)

Комментарий исходника

```
Merge any too-small partitions into a connected, neighboring partition (if any).  This can decrease the number of partitions below the desired count.
```

<a id="sym-244997"></a>

## FVoronoiPartitioner::GetPartitionCount

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 35 · function

```
int32 FVoronoiPartitioner::GetPartitionCount() const
```

AST · строки 35–35

```
35 Возвращает PartitionCount
```

<a id="sym-244998"></a>

## FVoronoiPartitioner::GetNonEmptyPartitionCount

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 37 · function

```
int32 FVoronoiPartitioner::GetNonEmptyPartitionCount() const
```

AST · строки 37–40

```
39 Возвращает PartitionSize.Num() - Algo::Count(PartitionSize, 0)
```

<a id="sym-244999"></a>

## FVoronoiPartitioner::GetIsolatedPartitionCount

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 42 · function

```
int32 FVoronoiPartitioner::GetIsolatedPartitionCount() const
```

Возвращает результат Algo::Count с аргументами PartitionSize, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Algo::Count(PartitionSize, 1)
```

<a id="sym-245000"></a>

## FVoronoiPartitioner::GetPartition

Plugins/Experimental/Fracture/Source/FractureEngine/Public/FractureEngineClustering.h, строка 48 · prototype

```
UE_API TArray<int32> FVoronoiPartitioner::GetPartition(int32 PartitionIndex) const
```

[Разбор связанной реализации](symbols-0245.md#sym-244843)

Комментарий исходника

```
return the GeometryCollection TranformIndices within the partition.
```

